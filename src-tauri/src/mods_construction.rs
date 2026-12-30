//! Lot 1.77 (29/12) : la CONSTRUCTION par un outil après la pose d'un mod (BodySlide d'abord) — ce qui ne touche pas
//! au manifeste : le lancement (derrière un trait simulable), l'instantané de la portée surveillée, les copies des
//! fichiers que l'outil a le droit de réécrire, le bilan avant/après et la défaite.
//!
//! Règles (forme définitive envoyée à Firehouse) :
//! - le programme est lancé SANS shell, sans élévation (jamais ShellExecute, runas ni start), créé suspendu, mis dans un
//!   Job Windows `KILL_ON_JOB_CLOSE`, puis relancé ; au-delà du délai, le Job est fermé (`TerminateJobObject`) ;
//! - la portée surveillée = le dossier de l'outil + chaque dossier `reecrit.sous` (tous sous le dossier du jeu) ; un
//!   lien ou une jonction dedans : refus avant tout lancement ;
//! - avant : chaque fichier EXISTANT que l'outil a le droit de réécrire est copié (plafond 4 Go) ;
//! - permis : sous `reecrit.sous` avec une extension permise (nouveau ou réécrit) ; le journal et `ecrit_aussi` dans le
//!   dossier de l'outil. Tout le reste est « hors liste ».
//! - une défaite ne remet un original que depuis une copie qui vaut encore l'empreinte notée, et ne retire que les
//!   fichiers prouvés nouveaux (absents de l'instantané) ET datés de la fenêtre de la construction.
//!
//! Les tests ne lancent JAMAIS un vrai programme : un faux lanceur écrit des fichiers et un journal dans un dossier
//! temporaire ; le lanceur réel refuse de lancer quoi que ce soit dans un test (`cfg!(test)`).

use crate::erreurs::{Erreur, Resultat};
use crate::mods_outils::ReecritCommande;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Les copies des fichiers à protéger, au plus (sinon « trop de fichiers à protéger », rien n'est lancé).
pub const COPIES_MAX_OCTETS: u64 = 4 * 1024 * 1024 * 1024;

/// Au plus ce nombre de fichiers dans la portée surveillée (au-delà : refus, rien n'est lancé).
pub const PORTEE_MAX_FICHIERS: usize = 400_000;

/// Le journal d'un outil n'est lu que sur son dernier Mo.
pub const JOURNAL_MAX: u64 = 1024 * 1024;

/// La marge (secondes) ajoutée à la fenêtre de la construction (début → début + délai + marge) pour la défaite.
pub const MARGE_FENETRE_S: u64 = 120;

/// Comment un outil s'est terminé.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FinOutil {
    /// Fini, avec ce code de sortie.
    Code(i64),
    /// Le délai est passé : le Job a été fermé.
    Delai,
    /// Windows demande l'élévation (740) : jamais faite.
    Eleve,
    /// Pas lancé (programme introuvable, Job impossible…).
    Impossible,
}

/// Le lancement d'un outil et l'état du jeu (simulés dans les tests).
pub trait LanceurOutil: Sync {
    /// Lance `programme` avec `arguments` (jamais par un shell), dossier de travail `dossier`, attend au plus `delai`.
    fn lancer(&self, programme: &Path, arguments: &[OsString], dossier: &Path, delai: Duration) -> FinOutil;
    /// Un programme lancé depuis le dossier du jeu (hors outils de Frogtend en cours) ?
    fn jeu_ouvert(&self, jeu: &Path) -> bool;
    /// La version (`ProductVersion`) du programme de l'outil, lue sans l'exécuter.
    fn version(&self, programme: &Path) -> Option<String>;
    /// Frogtend tourne-t-il en administrateur ? (L'outil hériterait de ces droits : jamais lancé alors.)
    fn frogtend_eleve(&self) -> bool;
}

/// Les PID des outils lancés par Frogtend en ce moment (jamais pris pour le jeu par `processus_du_dossier`).
static PIDS_OUTILS: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());

/// Les PID des outils de construction en cours.
pub fn pids_outils() -> Vec<u32> {
    PIDS_OUTILS.lock().map(|l| l.clone()).unwrap_or_default()
}

/// Tient un PID dans la liste tant qu'il vit (retiré quoi qu'il arrive).
struct PidTenu(u32);

impl PidTenu {
    fn tenir(pid: u32) -> Self {
        if let Ok(mut l) = PIDS_OUTILS.lock() {
            l.push(pid);
        }
        PidTenu(pid)
    }
}

impl Drop for PidTenu {
    fn drop(&mut self) {
        if let Ok(mut l) = PIDS_OUTILS.lock() {
            l.retain(|p| *p != self.0);
        }
    }
}

/// Le lanceur réel (Windows) : processus créé suspendu, Job `KILL_ON_JOB_CLOSE`, relancé, attendu avec délai.
pub struct LanceurReel;

impl LanceurOutil for LanceurReel {
    fn lancer(&self, programme: &Path, arguments: &[OsString], dossier: &Path, delai: Duration) -> FinOutil {
        // Jamais un vrai programme dans un test.
        if cfg!(test) {
            return FinOutil::Impossible;
        }
        lancer_dans_un_job(programme, arguments, dossier, delai)
    }

    fn jeu_ouvert(&self, jeu: &Path) -> bool {
        if cfg!(test) {
            return false;
        }
        !crate::lancement::processus_du_dossier(jeu).is_empty()
    }

    fn version(&self, programme: &Path) -> Option<String> {
        crate::mods::version_produit(programme)
    }

    fn frogtend_eleve(&self) -> bool {
        crate::clavier::frogtend_eleve()
    }
}

#[cfg(windows)]
fn lancer_dans_un_job(programme: &Path, arguments: &[OsString], dossier: &Path, delai: Duration) -> FinOutil {
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::JobObjects::*;
    const CREATE_SUSPENDED: u32 = 0x4;
    const ERREUR_ELEVATION: i32 = 740;
    // `Command` : CreateProcessW, sans shell, sans élévation ; chaque argument passé séparément (cité par Rust).
    let mut enfant = match std::process::Command::new(programme).args(arguments).current_dir(dossier).creation_flags(CREATE_SUSPENDED).spawn() {
        Ok(e) => e,
        Err(e) if e.raw_os_error() == Some(ERREUR_ELEVATION) => return FinOutil::Eleve,
        Err(_) => return FinOutil::Impossible,
    };
    let abandon = |enfant: &mut std::process::Child| {
        let _ = enfant.kill();
        let _ = enfant.wait();
        FinOutil::Impossible
    };
    // SAFETY: appels Win32 sur des handles valides (le job vient d'être créé ; l'enfant vit, suspendu) ; la structure est
    // initialisée à zéro puis remplie ; le handle du job est fermé une seule fois, plus bas.
    let job = unsafe {
        let Ok(j) = CreateJobObjectW(None, None) else { return abandon(&mut enfant) };
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let regle = SetInformationJobObject(j, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
        if regle.is_err() || AssignProcessToJobObject(j, HANDLE(enfant.as_raw_handle())).is_err() {
            let _ = CloseHandle(j);
            return abandon(&mut enfant);
        }
        j
    };
    let _tenu = PidTenu::tenir(enfant.id());
    let fin = if !crate::cheatengine::relancer_fil_principal(enfant.id()) {
        FinOutil::Impossible
    } else {
        let debut = std::time::Instant::now();
        loop {
            match enfant.try_wait() {
                Ok(Some(s)) => break s.code().map(|c| FinOutil::Code(i64::from(c as u32))).unwrap_or(FinOutil::Impossible),
                Ok(None) if debut.elapsed() >= delai => break FinOutil::Delai,
                Ok(None) => std::thread::sleep(Duration::from_millis(250)),
                Err(_) => break FinOutil::Impossible,
            }
        }
    };
    // SAFETY: handle du job valide, fermé une seule fois ; `TerminateJobObject` ferme TOUT ce que l'outil a lancé.
    unsafe {
        let _ = TerminateJobObject(job, 1);
        let _ = CloseHandle(job);
    }
    let _ = enfant.wait();
    fin
}

#[cfg(not(windows))]
fn lancer_dans_un_job(_programme: &Path, _arguments: &[OsString], _dossier: &Path, _delai: Duration) -> FinOutil {
    FinOutil::Impossible
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.79 partie B, étape 2 : le lanceur À DIALOGUE (KHPCPatchManager pose une question sur son entrée standard,
// puis attend une ligne vide à la fin). Même modèle que le lanceur ci-dessus : sans shell, sans élévation, créé suspendu
// ET sans fenêtre, dans un Job `KILL_ON_JOB_CLOSE`, PID tenu (jamais pris pour le jeu), délai fermé par
// `TerminateJobObject`. Sa sortie et ses erreurs sont lues chacune dans son fil, plafonnées ; l'entrée reste ouverte.
// ---------------------------------------------------------------------------------------------------------------

/// D'où vient un morceau de ce qu'écrit l'outil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flux {
    Sortie,
    Erreurs,
}

/// Ce que l'écoute demande au lanceur après un morceau reçu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reponse {
    /// Écrire ces octets sur l'entrée standard de l'outil.
    Ecrire(Vec<u8>),
    /// Arrêter l'outil tout de suite (le Job est fermé).
    Arreter,
}

/// Lit ce qu'écrit l'outil, morceau par morceau (une question peut arriver SANS fin de ligne).
pub trait Ecoute {
    fn recu(&mut self, flux: Flux, octets: &[u8]) -> Vec<Reponse>;
}

/// Comment un dialogue s'est terminé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinDialogue {
    /// Le programme s'est terminé de lui-même (son code de sortie n'est jamais lu : toujours 0 chez KHPCPatchManager).
    Fini,
    /// Le délai est passé : le Job a été fermé.
    Delai,
    /// L'écoute a demandé l'arrêt : le Job a été fermé.
    Arrete,
    /// Il a écrit plus que le plafond : le Job a été fermé.
    TropDeSortie,
    /// Windows demande l'élévation (740) : jamais faite.
    Eleve,
    /// Pas lancé (programme introuvable, Job impossible, test…).
    Impossible,
}

/// Ce qu'un outil écrit au plus, par flux (au-delà : arrêt).
pub const SORTIE_MAX_OCTETS: u64 = 16 * 1024 * 1024;

/// Le lancement d'un outil à dialogue et l'état du jeu (simulés dans les tests).
pub trait LanceurDialogue: Sync {
    /// Lance `programme` avec `arguments` (jamais par un shell), dossier courant `dossier`, attend au plus `delai` ;
    /// chaque morceau écrit par l'outil passe par `ecoute`, dont les réponses sont jouées aussitôt.
    fn lancer(&self, programme: &Path, arguments: &[OsString], dossier: &Path, delai: Duration, ecoute: &mut dyn Ecoute) -> FinDialogue;
    /// Un programme lancé depuis le dossier du jeu (hors outils de Frogtend en cours) ?
    fn jeu_ouvert(&self, jeu: &Path) -> bool;
    /// Frogtend tourne-t-il en administrateur ? (L'outil hériterait de ces droits : jamais lancé alors.)
    fn frogtend_eleve(&self) -> bool;
}

/// Le lanceur à dialogue réel (Windows).
pub struct LanceurDialogueReel;

impl LanceurDialogue for LanceurDialogueReel {
    fn lancer(&self, programme: &Path, arguments: &[OsString], dossier: &Path, delai: Duration, ecoute: &mut dyn Ecoute) -> FinDialogue {
        // Jamais un vrai programme dans un test.
        if cfg!(test) {
            return FinDialogue::Impossible;
        }
        dialoguer_dans_un_job(programme, arguments, dossier, delai, ecoute)
    }

    fn jeu_ouvert(&self, jeu: &Path) -> bool {
        if cfg!(test) {
            return false;
        }
        !crate::lancement::processus_du_dossier(jeu).is_empty()
    }

    fn frogtend_eleve(&self) -> bool {
        crate::clavier::frogtend_eleve()
    }
}

/// Un morceau lu par un fil de lecture.
enum Morceau {
    Octets(Flux, Vec<u8>),
    /// Le plafond du flux est dépassé.
    Trop,
}

/// Lit `r` par morceaux dans son propre fil (plafond [`SORTIE_MAX_OCTETS`]) et les envoie au fil principal.
fn lire_dans_un_fil(mut r: impl std::io::Read + Send + 'static, flux: Flux, tx: std::sync::mpsc::Sender<Morceau>) {
    std::thread::spawn(move || {
        let mut tampon = [0u8; 4096];
        let mut total = 0u64;
        loop {
            match r.read(&mut tampon) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    total = total.saturating_add(n as u64);
                    if total > SORTIE_MAX_OCTETS {
                        let _ = tx.send(Morceau::Trop);
                        break;
                    }
                    if tx.send(Morceau::Octets(flux, tampon[..n].to_vec())).is_err() {
                        break;
                    }
                }
            }
        }
    });
}

/// Joue les réponses de l'écoute ; `true` : arrêt demandé.
fn jouer(reponses: Vec<Reponse>, entree: &mut Option<std::process::ChildStdin>) -> bool {
    use std::io::Write;
    for r in reponses {
        match r {
            Reponse::Ecrire(o) => {
                if let Some(s) = entree.as_mut() {
                    if s.write_all(&o).and_then(|_| s.flush()).is_err() {
                        *entree = None;
                    }
                }
            }
            Reponse::Arreter => return true,
        }
    }
    false
}

/// L'attente d'un dialogue : à CHAQUE tour (un morceau reçu compris), le délai restant est recalculé — c'est lui qui
/// borne l'attente du prochain morceau — puis la fin du programme est demandée (`fini`). Un outil qui écrit sans arrêt
/// ne repousse donc jamais le délai.
fn attendre_la_fin(rx: &std::sync::mpsc::Receiver<Morceau>, delai: Duration, ecoute: &mut dyn Ecoute, entree: &mut Option<std::process::ChildStdin>, fini: &mut dyn FnMut() -> Option<FinDialogue>) -> FinDialogue {
    use std::sync::mpsc::RecvTimeoutError;
    let debut = std::time::Instant::now();
    loop {
        let reste = delai.saturating_sub(debut.elapsed());
        if reste.is_zero() {
            return FinDialogue::Delai;
        }
        let pas = reste.min(Duration::from_millis(100));
        match rx.recv_timeout(pas) {
            Ok(Morceau::Octets(f, o)) => {
                if jouer(ecoute.recu(f, &o), entree) {
                    return FinDialogue::Arrete;
                }
            }
            Ok(Morceau::Trop) => return FinDialogue::TropDeSortie,
            Err(RecvTimeoutError::Timeout) => {}
            // Les deux fils ont fini (tubes fermés) : on attend la fin du programme sans tourner à vide.
            Err(RecvTimeoutError::Disconnected) => std::thread::sleep(pas),
        }
        if let Some(f) = fini() {
            return f;
        }
    }
}

#[cfg(windows)]
fn dialoguer_dans_un_job(programme: &Path, arguments: &[OsString], dossier: &Path, delai: Duration, ecoute: &mut dyn Ecoute) -> FinDialogue {
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::JobObjects::*;
    const CREATE_SUSPENDED: u32 = 0x4;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const ERREUR_ELEVATION: i32 = 740;
    // `Command` : CreateProcessW, sans shell, sans élévation ; chaque argument passé séparément ; suspendu ET sans
    // fenêtre dans UN SEUL `creation_flags` (un second appel remplacerait le premier).
    let mut enfant = match std::process::Command::new(programme)
        .args(arguments)
        .current_dir(dossier)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW)
        .spawn()
    {
        Ok(e) => e,
        Err(e) if e.raw_os_error() == Some(ERREUR_ELEVATION) => return FinDialogue::Eleve,
        Err(_) => return FinDialogue::Impossible,
    };
    let abandon = |enfant: &mut std::process::Child| {
        let _ = enfant.kill();
        let _ = enfant.wait();
        FinDialogue::Impossible
    };
    // SAFETY: appels Win32 sur des handles valides (le job vient d'être créé ; l'enfant vit, suspendu) ; la structure est
    // initialisée à zéro puis remplie ; le handle du job est fermé une seule fois, plus bas.
    let job = unsafe {
        let Ok(j) = CreateJobObjectW(None, None) else { return abandon(&mut enfant) };
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let regle = SetInformationJobObject(j, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
        if regle.is_err() || AssignProcessToJobObject(j, HANDLE(enfant.as_raw_handle())).is_err() {
            let _ = CloseHandle(j);
            return abandon(&mut enfant);
        }
        j
    };
    let _tenu = PidTenu::tenir(enfant.id());
    let (tx, rx) = std::sync::mpsc::channel::<Morceau>();
    if let Some(s) = enfant.stdout.take() {
        lire_dans_un_fil(s, Flux::Sortie, tx.clone());
    }
    if let Some(s) = enfant.stderr.take() {
        lire_dans_un_fil(s, Flux::Erreurs, tx.clone());
    }
    drop(tx);
    let mut entree = enfant.stdin.take();
    let fin = if !crate::cheatengine::relancer_fil_principal(enfant.id()) {
        FinDialogue::Impossible
    } else {
        let mut fini = || match enfant.try_wait() {
            Ok(Some(_)) => Some(FinDialogue::Fini),
            Ok(None) => None,
            Err(_) => Some(FinDialogue::Impossible),
        };
        attendre_la_fin(&rx, delai, ecoute, &mut entree, &mut fini)
    };
    // SAFETY: handle du job valide, fermé une seule fois ; `TerminateJobObject` ferme TOUT ce que l'outil a lancé.
    unsafe {
        let _ = TerminateJobObject(job, 1);
        let _ = CloseHandle(job);
    }
    drop(entree);
    let _ = enfant.wait();
    // Ce qui restait dans les tubes (la dernière ligne écrite juste avant la fin) : lu, sans plus rien écrire.
    if fin == FinDialogue::Fini {
        let limite = std::time::Instant::now() + Duration::from_secs(2);
        while let Ok(Morceau::Octets(f, o)) = rx.recv_timeout(limite.saturating_duration_since(std::time::Instant::now())) {
            let _ = ecoute.recu(f, &o);
        }
    }
    fin
}

#[cfg(not(windows))]
fn dialoguer_dans_un_job(_programme: &Path, _arguments: &[OsString], _dossier: &Path, _delai: Duration, _ecoute: &mut dyn Ecoute) -> FinDialogue {
    FinDialogue::Impossible
}

/// Un fichier vu dans l'instantané : taille et date (nanosecondes depuis 1970).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vu {
    pub taille: u64,
    pub date: u128,
}

/// L'instantané de la portée surveillée : les fichiers (chemin relatif au jeu, séparateur « / ») et les dossiers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Instantane {
    pub fichiers: BTreeMap<String, Vu>,
    pub dossiers: BTreeSet<String>,
}

fn date_de(m: &std::fs::Metadata) -> u128 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0)
}

fn rel_de(jeu: &Path, p: &Path) -> Option<String> {
    let r = p.strip_prefix(jeu).ok()?.to_string_lossy().replace('\\', "/");
    (!r.is_empty()).then_some(r)
}

/// Prend l'instantané des dossiers `portees` (relatifs au jeu ; un dossier absent : rien). Un lien ou une jonction sur
/// le chemin ou dedans, un fichier « en ligne seulement », trop de fichiers : refus (rien n'est lancé).
pub fn prendre_instantane(jeu: &Path, portees: &[String]) -> Resultat<Instantane> {
    let refus = |quoi: &str| Erreur::Refus(format!("Le dossier où l'outil travaille {quoi} : Frogtend ne le lance pas."));
    let mut r = Instantane::default();
    for p in portees {
        let base = jeu.join(p);
        if crate::garde::lien_entre(jeu, &base) {
            return Err(refus("passe par un lien ou une jonction"));
        }
        if !base.is_dir() {
            continue;
        }
        let mut a_voir = vec![base];
        while let Some(d) = a_voir.pop() {
            if let Some(x) = rel_de(jeu, &d) {
                r.dossiers.insert(x);
            }
            for e in std::fs::read_dir(&d)?.flatten() {
                let chemin = e.path();
                let m = std::fs::symlink_metadata(&chemin)?;
                if crate::garde::est_un_lien(&chemin) {
                    return Err(refus("contient un lien ou une jonction"));
                }
                if m.is_dir() {
                    a_voir.push(chemin);
                } else if m.is_file() {
                    if crate::nuage_steam::en_ligne_seulement(&m) {
                        return Err(refus("contient des fichiers « en ligne seulement » (OneDrive)"));
                    }
                    let Some(x) = rel_de(jeu, &chemin) else { continue };
                    r.fichiers.insert(x, Vu { taille: m.len(), date: date_de(&m) });
                    if r.fichiers.len() > PORTEE_MAX_FICHIERS {
                        return Err(refus("contient trop de fichiers"));
                    }
                }
            }
        }
    }
    Ok(r)
}

/// Ce qui est permis à l'outil dans la portée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Permis {
    /// Le dossier de l'outil (relatif au jeu).
    pub dossier_outil: String,
    /// Les fichiers du dossier de l'outil que l'outil peut écrire (relatifs au jeu : journal et `ecrit_aussi`).
    pub fichiers_outil: Vec<String>,
    pub reecrit: Option<ReecritCommande>,
}

impl Permis {
    /// Les dossiers surveillés (relatifs au jeu).
    pub fn portees(&self) -> Vec<String> {
        let mut l = vec![self.dossier_outil.clone()];
        if let Some(r) = &self.reecrit {
            for s in &r.sous {
                let s = s.trim_end_matches('/').to_string();
                if !l.iter().any(|x| x.eq_ignore_ascii_case(&s)) {
                    l.push(s);
                }
            }
        }
        l
    }

    pub fn reecrit_couvre(&self, rel: &str) -> bool {
        self.reecrit.as_ref().is_some_and(|r| r.couvre(rel))
    }

    pub fn fichier_outil(&self, rel: &str) -> bool {
        self.fichiers_outil.iter().any(|f| f.eq_ignore_ascii_case(rel))
    }
}

/// Une copie prise avant le lancement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CopieAvant {
    /// Relatif au jeu.
    pub chemin: String,
    pub sha_avant: String,
    /// Relatif au dossier de la construction (`copies/<n>`).
    pub copie: String,
    pub taille: u64,
}

/// L'état d'une construction, écrit AVANT le lancement dans `<travail>/construction/etat.json` : de quoi tout défaire
/// après une coupure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EtatConstruction {
    pub outil: String,
    /// Secondes depuis 1970, noté JUSTE AVANT le lancement (le début de la fenêtre de la construction).
    pub debut_s: u64,
    pub delai_s: u64,
    /// La fin RÉELLE du lancement (secondes depuis 1970), notée dès qu'il est fini ; absente (coupure) : début + délai.
    #[serde(default)]
    pub fin_s: Option<u64>,
    pub permis: Permis,
    pub instantane: Instantane,
    pub copies: Vec<CopieAvant>,
    /// L'ancien journal de l'outil, DÉPLACÉ dans `construction/journal-avant` (remis en cas de défaite).
    #[serde(default)]
    pub journal_avant: bool,
}

impl EtatConstruction {
    /// La fin de la fenêtre (nanosecondes) : fin réelle (sinon début + délai) + marge.
    fn fin_fenetre_ns(&self) -> u128 {
        let fin = self.fin_s.unwrap_or_else(|| self.debut_s.saturating_add(self.delai_s));
        u128::from(fin.saturating_add(MARGE_FENETRE_S)) * 1_000_000_000
    }
    fn debut_ns(&self) -> u128 {
        u128::from(self.debut_s.saturating_sub(2)) * 1_000_000_000
    }
    /// Le journal de l'outil (relatif au jeu) : le premier des fichiers de l'outil.
    pub fn journal(&self) -> Option<&str> {
        self.permis.fichiers_outil.first().map(String::as_str)
    }
}

/// Le dossier de la construction dans le travail du mod.
pub fn dossier_construction(travail: &Path) -> PathBuf {
    travail.join("construction")
}

/// L'estimation des copies (pur sur le disque, lecture seule) : (octets, fichiers) existants que l'outil peut réécrire.
pub fn estimer_copies(jeu: &Path, reecrit: &ReecritCommande) -> Resultat<(u64, u64)> {
    let permis = Permis { dossier_outil: String::new(), fichiers_outil: Vec::new(), reecrit: Some(reecrit.clone()) };
    let portees: Vec<String> = reecrit.sous.iter().map(|s| s.trim_end_matches('/').to_string()).collect();
    let i = prendre_instantane(jeu, &portees)?;
    let (mut o, mut n) = (0u64, 0u64);
    for (rel, vu) in &i.fichiers {
        if permis.reecrit_couvre(rel) {
            o = o.saturating_add(vu.taille);
            n += 1;
        }
    }
    Ok((o, n))
}

/// Le refus des copies trop lourdes.
pub const TROP_A_PROTEGER: &str = "Il y a trop de fichiers à protéger avant de lancer l'outil (plus de 4 Go) : Frogtend ne le lance pas.";

/// Un fichier que l'outil pourrait réécrire est partagé (lien dur, Vortex) : jamais touché.
pub const FICHIER_PARTAGE: &str = "Un fichier que l'outil pourrait réécrire est partagé avec un autre programme (lien dur ou Vortex) : Frogtend ne lance pas l'outil.";

/// Une construction précédente a laissé des fichiers dans le travail de ce mod : jamais écrasés.
pub const CONSTRUCTION_DEJA_LA: &str = "Une construction précédente de ce mod a laissé des copies de fichiers : Frogtend ne relance pas l'outil.";

/// Prépare la construction : instantané, copies de chaque fichier existant que l'outil peut réécrire (empreinte
/// vérifiée) et des fichiers de l'outil qu'il réécrit (`ecrit_aussi`), dans `<travail>/construction/copies/`. Rien du
/// jeu n'est touché. Refus : plus de 4 Go, un dossier `construction/` déjà là et non vide (jamais une copie écrasée),
/// un fichier à copier qui a plus d'un lien dur (ou illisible) ou listé par Vortex.
pub fn preparer(jeu: &Path, travail: &Path, outil: &str, permis: Permis, delai_s: u64, debut_s: u64) -> Resultat<EtatConstruction> {
    let dc = dossier_construction(travail);
    if std::fs::read_dir(&dc).is_ok_and(|mut l| l.next().is_some()) || std::fs::symlink_metadata(&dc).is_ok_and(|m| !m.is_dir()) {
        return Err(Erreur::Refus(CONSTRUCTION_DEJA_LA.into()));
    }
    let instantane = prendre_instantane(jeu, &permis.portees())?;
    let journal = permis.fichiers_outil.first().cloned();
    let a_copier: Vec<(&String, &Vu)> = instantane
        .fichiers
        .iter()
        .filter(|(r, _)| permis.reecrit_couvre(r) || (permis.fichier_outil(r) && journal.as_deref().is_none_or(|j| !j.eq_ignore_ascii_case(r))))
        .collect();
    let total: u64 = a_copier.iter().map(|(_, v)| v.taille).sum();
    if total > COPIES_MAX_OCTETS {
        return Err(Erreur::Refus(TROP_A_PROTEGER.into()));
    }
    let de_vortex = crate::mods_vortex::rels_listes(jeu);
    for (rel, _) in &a_copier {
        let un_seul_lien = crate::mods_vortex::liens(&jeu.join(rel.as_str())) == Some(1);
        if !un_seul_lien || de_vortex.contains(&rel.to_lowercase()) {
            return Err(Erreur::Refus(FICHIER_PARTAGE.into()));
        }
    }
    std::fs::create_dir_all(dc.join("copies"))?;
    // Le dossier était vide ou absent : sur un échec, il repart (ses copies sont celles de fichiers encore intacts).
    let r = copier_avant(jeu, &dc, &a_copier, total);
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&dc);
    }
    let copies = r?;
    Ok(EtatConstruction { outil: outil.into(), debut_s, delai_s, fin_s: None, permis, instantane, copies, journal_avant: false })
}

fn copier_avant(jeu: &Path, dc: &Path, a_copier: &[(&String, &Vu)], total: u64) -> Resultat<Vec<CopieAvant>> {
    if dossier_existant(dc).and_then(|d| crate::jeux_pc::place_libre(&d)).is_some_and(|l| total.saturating_add(64 * 1024 * 1024) > l) {
        return Err(crate::mods::code("disque_plein", Erreur::Disque("Pas assez de place sur le disque pour protéger les fichiers avant de lancer l'outil.".into())));
    }
    let mut copies = Vec::with_capacity(a_copier.len());
    for (n, (rel, vu)) in a_copier.iter().enumerate() {
        let source = jeu.join(rel.as_str());
        let copie = format!("copies/{n}");
        let dest = dc.join(&copie);
        std::fs::copy(&source, &dest)?;
        let sha = crate::sauvegarde::empreinte(&source)?;
        if crate::sauvegarde::empreinte(&dest)? != sha {
            return Err(Erreur::Disque("La copie de sauvegarde d'un fichier du jeu a échoué : l'outil n'est pas lancé.".into()));
        }
        copies.push(CopieAvant { chemin: (*rel).clone(), sha_avant: sha, copie, taille: vu.taille });
    }
    Ok(copies)
}

fn dossier_existant(p: &Path) -> Option<PathBuf> {
    p.ancestors().find(|a| a.is_dir()).map(Path::to_path_buf)
}

/// Écrit l'état de la construction (sous un nom provisoire puis renommé).
pub fn ecrire_etat(travail: &Path, e: &EtatConstruction) -> Resultat<()> {
    let dc = dossier_construction(travail);
    std::fs::create_dir_all(&dc)?;
    let tmp = dc.join("etat.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(e).map_err(|x| Erreur::Disque(x.to_string()))?)?;
    std::fs::rename(&tmp, dc.join("etat.json"))?;
    Ok(())
}

/// Le nom de l'état d'une construction dont la défaite est restée incomplète (gardé : le lien copie → fichier).
pub const ETAT_LAISSE: &str = "etat-laisse.json";

/// Relit l'état d'une construction (`etat.json`, ou `etat-laisse.json` avec `laisse`), plafonné à 64 Mo ; illisible ou
/// douteux : `None` (rien n'est touché).
pub fn lire_etat(travail: &Path) -> Option<EtatConstruction> {
    lire_etat_nomme(travail, "etat.json")
}

/// L'état gardé d'une défaite incomplète.
pub fn lire_etat_laisse(travail: &Path) -> Option<EtatConstruction> {
    lire_etat_nomme(travail, ETAT_LAISSE)
}

fn lire_etat_nomme(travail: &Path, nom: &str) -> Option<EtatConstruction> {
    let f = dossier_construction(travail).join(nom);
    if std::fs::metadata(&f).ok()?.len() > 64 * 1024 * 1024 {
        return None;
    }
    let e: EtatConstruction = serde_json::from_slice(&std::fs::read(f).ok()?).ok()?;
    etat_sain(&e).then_some(e)
}

/// Borne basse d'un début de construction (01/01/2026) : un état plus ancien est trafiqué (jamais une fenêtre ouverte
/// depuis 1970). Pas de borne glissante : un état gardé (`etat-laisse.json`) doit rester lisible des mois après.
const DEBUT_MIN_S: u64 = 1_767_225_600;

/// Chaque champ relu est revérifié (un état trafiqué ne fera jamais écrire ailleurs, ni défaire hors de sa fenêtre).
pub fn etat_sain(e: &EtatConstruction) -> bool {
    let sur = |c: &str| crate::mods::chemin_relatif_sur(crate::mods::RACINE_JEU, c);
    let copie_sure = |c: &str| c.strip_prefix("copies/").is_some_and(|n| !n.is_empty() && n.len() <= 9 && n.bytes().all(|b| b.is_ascii_digit()));
    let maintenant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let reecrit_sain = e.permis.reecrit.as_ref().is_none_or(|r| {
        !r.sous.is_empty()
            && r.sous.iter().all(|s| s.ends_with('/') && s.len() > 1 && sur(s.trim_end_matches('/')))
            && !r.extensions.is_empty()
            && r.extensions.iter().all(|x| crate::mods_outils::EXTENSIONS_REECRIT.contains(&x.as_str()))
    });
    crate::mods_outils::cle_outil_sure(&e.outil)
        && sur(&e.permis.dossier_outil)
        && !e.permis.fichiers_outil.is_empty()
        && e.permis.fichiers_outil.iter().all(|f| sur(f))
        && reecrit_sain
        && (1..=crate::mods_outils::DELAI_COMMANDE_MAX_S).contains(&e.delai_s)
        && e.debut_s >= DEBUT_MIN_S
        && e.debut_s <= maintenant.saturating_add(60)
        && e.fin_s.is_none_or(|f| f >= e.debut_s && f <= maintenant.saturating_add(60))
        && e.instantane.fichiers.keys().all(|f| sur(f))
        && e.instantane.dossiers.iter().all(|f| sur(f))
        && e.copies.iter().all(|c| sur(&c.chemin) && copie_sure(&c.copie) && c.sha_avant.len() == 64 && c.sha_avant.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// L'ancien journal dans la construction.
fn journal_avant(travail: &Path) -> PathBuf {
    dossier_construction(travail).join("journal-avant")
}

/// L'ancien journal de l'outil (`efface_avant`), DÉPLACÉ dans la construction — seulement un fichier ordinaire, sans
/// lien ; il est remis si la construction est défaite. Rend `true` s'il y en avait un.
pub fn deplacer_journal(jeu: &Path, travail: &Path, rel: &str) -> Resultat<bool> {
    let f = jeu.join(rel);
    if crate::garde::lien_entre(jeu, &f) {
        return Err(Erreur::Refus("Le journal de l'outil passe par un lien : Frogtend ne le lance pas.".into()));
    }
    match std::fs::symlink_metadata(&f) {
        Err(_) => Ok(false),
        Ok(m) if m.is_file() && !crate::nuage_steam::en_ligne_seulement(&m) => {
            let dest = journal_avant(travail);
            if std::fs::symlink_metadata(&dest).is_ok() {
                return Err(Erreur::Refus(CONSTRUCTION_DEJA_LA.into()));
            }
            // Le même disque d'abord (renommage) ; sinon une copie vérifiée, puis le retrait de l'original.
            if std::fs::rename(&f, &dest).is_err() {
                std::fs::copy(&f, &dest)?;
                if std::fs::read(&f)? != std::fs::read(&dest)? {
                    let _ = std::fs::remove_file(&dest);
                    return Err(Erreur::Disque("Le journal de l'outil n'a pas pu être mis de côté : l'outil n'est pas lancé.".into()));
                }
                std::fs::remove_file(&f)?;
            }
            Ok(true)
        }
        Ok(_) => Err(Erreur::Refus("Le journal de l'outil n'est pas un fichier ordinaire : Frogtend ne le lance pas.".into())),
    }
}

/// Lit le journal (au plus 1 Mo), jamais un lien, une jonction ni un fichier « en ligne seulement ». Plus grand que
/// 1 Mo, absent ou illisible : `None` (jamais jugé sur sa fin seule).
pub fn lire_journal(jeu: &Path, rel: &str) -> Option<String> {
    let f = jeu.join(rel);
    if crate::garde::lien_entre(jeu, &f) {
        return None;
    }
    let m = std::fs::symlink_metadata(&f).ok()?;
    if !m.is_file() || crate::nuage_steam::en_ligne_seulement(&m) || m.len() > JOURNAL_MAX {
        return None;
    }
    let o = std::fs::read(&f).ok()?;
    (o.len() as u64 <= JOURNAL_MAX).then(|| String::from_utf8_lossy(&o).into_owned())
}

/// Un fichier réécrit par l'outil (noté au manifeste du mod demandeur).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reecrit {
    /// La base (`jeu`) et le chemin relatif à elle.
    pub racine: String,
    pub chemin: String,
    pub sha_avant: String,
    pub sha_apres: String,
    /// La copie de l'original, relative au dossier de travail du mod (`construction/copies/<n>`).
    pub copie: String,
}

/// Le bilan de ce que l'outil a fait (avant → après).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bilan {
    /// Nouveaux fichiers permis (sous `reecrit.sous`, extension permise) : (chemin relatif au jeu, empreinte).
    pub nouveaux: Vec<(String, String)>,
    /// Fichiers réécrits (permis).
    pub reecrits: Vec<Reecrit>,
    /// Les nouveaux dossiers qui contiennent des nouveaux fichiers permis (relatifs au jeu).
    pub dossiers: Vec<String>,
    /// Un changement hors liste (nouveau, modifié ou supprimé).
    pub hors_liste: usize,
    /// Les fichiers de l'outil (`ecrit_aussi`, journal) créés par lui (relatifs au jeu) : notés à l'outil.
    pub crees_outil: Vec<String>,
}

/// Compare l'après à l'instantané (lecture seule).
pub fn bilan(jeu: &Path, e: &EtatConstruction) -> Resultat<Bilan> {
    let apres = prendre_instantane(jeu, &e.permis.portees())?;
    let mut b = Bilan::default();
    for (rel, vu) in &apres.fichiers {
        match e.instantane.fichiers.get(rel) {
            None => {
                if e.permis.fichier_outil(rel) {
                    b.crees_outil.push(rel.clone());
                } else if e.permis.reecrit_couvre(rel) {
                    b.nouveaux.push((rel.clone(), crate::sauvegarde::empreinte(&jeu.join(rel))?));
                } else {
                    b.hors_liste += 1;
                }
            }
            Some(avant) => {
                if e.permis.fichier_outil(rel) {
                    // Un fichier de l'outil : il peut le réécrire (sa copie reste jusqu'au bout).
                } else if let Some(c) = e.copies.iter().find(|c| c.chemin == *rel) {
                    // L'empreinte fait foi (une date gardée par l'outil ne cache rien).
                    let sha = crate::sauvegarde::empreinte(&jeu.join(rel))?;
                    if sha != c.sha_avant {
                        b.reecrits.push(Reecrit { racine: crate::mods::RACINE_JEU.into(), chemin: rel.clone(), sha_avant: c.sha_avant.clone(), sha_apres: sha, copie: format!("construction/{}", c.copie) });
                    }
                } else if avant != vu {
                    b.hors_liste += 1;
                }
            }
        }
    }
    // Un fichier supprimé par l'outil : jamais permis (sauf le journal, déplacé avant par Frogtend).
    b.hors_liste += e.instantane.fichiers.keys().filter(|k| !apres.fichiers.contains_key(*k) && e.journal().is_none_or(|j| !j.eq_ignore_ascii_case(k))).count();
    for d in apres.dossiers.difference(&e.instantane.dossiers) {
        if b.nouveaux.iter().any(|(f, _)| f.to_lowercase().starts_with(&format!("{}/", d.to_lowercase()))) {
            b.dossiers.push(d.clone());
        }
    }
    b.dossiers.sort_by_key(|d| d.matches('/').count());
    Ok(b)
}

/// Ce que la défaite a laissé (journalisé).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Defaite {
    pub remis: usize,
    pub retires: usize,
    /// Les écarts qui RESTENT après la défaite (fichier changé ou supprimé sans copie, changé après la fenêtre, copie
    /// abîmée, nouveau fichier qui n'a pas pu être retiré) : laissés tels quels, leurs copies gardées.
    pub laisses: usize,
}

impl Defaite {
    pub fn complete(&self) -> bool {
        self.laisses == 0
    }
}

/// Un geste sur le disque, réessayé 3 fois (quelques centaines de ms) avant d'abandonner (un antivirus ou l'outil qui
/// lâche le fichier).
fn essayer(mut f: impl FnMut() -> bool) -> bool {
    for k in 0..3 {
        if f() {
            return true;
        }
        if k < 2 {
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    false
}

/// Défait la construction : chaque original remis depuis sa copie (copie revérifiée) quand le fichier a changé PENDANT
/// la fenêtre de la construction (ou a disparu) ; chaque fichier nouveau créé pendant la fenêtre retiré — sauf le
/// journal de l'outil quand il n'y en avait pas avant (gardé pour comprendre) ; l'ancien journal remis ; les nouveaux
/// dossiers vides retirés. Puis le CONTRÔLE : tout écart qui reste avec l'instantané compte dans `laisses`.
pub fn defaire(jeu: &Path, travail: &Path, e: &EtatConstruction) -> Defaite {
    let dc = dossier_construction(travail);
    let mut d = Defaite::default();
    let journal = e.journal().map(str::to_string);
    let est_journal = |rel: &str| journal.as_deref().is_some_and(|j| j.eq_ignore_ascii_case(rel));
    let dans_fenetre = |m: &std::fs::Metadata| {
        let t = date_de(m);
        t >= e.debut_ns() && t <= e.fin_fenetre_ns()
    };
    for c in &e.copies {
        let f = jeu.join(&c.chemin);
        if crate::garde::lien_entre(jeu, &f) {
            continue;
        }
        let m = std::fs::symlink_metadata(&f).ok();
        let deja = m.as_ref().is_some_and(|m| m.is_file()) && crate::sauvegarde::empreinte(&f).is_ok_and(|s| s == c.sha_avant);
        if deja {
            continue;
        }
        let remettre = match &m {
            None => true,
            Some(m) if !m.is_file() => false,
            Some(m) => dans_fenetre(m),
        };
        if !remettre || crate::sauvegarde::empreinte(&dc.join(&c.copie)).ok().as_deref() != Some(c.sha_avant.as_str()) {
            continue;
        }
        let tmp = PathBuf::from(format!("{}.frogtend-tmp", f.to_string_lossy()));
        let ok = essayer(|| f.parent().is_some_and(|p| std::fs::create_dir_all(p).is_ok()) && std::fs::copy(dc.join(&c.copie), &tmp).is_ok() && std::fs::rename(&tmp, &f).is_ok());
        if ok {
            d.remis += 1;
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    let Ok(apres) = prendre_instantane(jeu, &e.permis.portees()) else {
        d.laisses += 1;
        return d;
    };
    for rel in apres.fichiers.keys().filter(|k| !e.instantane.fichiers.contains_key(*k)) {
        if est_journal(rel) && !e.journal_avant {
            continue;
        }
        let f = jeu.join(rel);
        let neuf = std::fs::symlink_metadata(&f).is_ok_and(|m| m.is_file() && dans_fenetre(&m));
        if neuf && essayer(|| std::fs::remove_file(&f).is_ok()) {
            d.retires += 1;
        }
    }
    // L'ancien journal, remis à sa place.
    if e.journal_avant {
        if let Some(j) = &journal {
            let f = jeu.join(j);
            if !crate::garde::lien_entre(jeu, &f) && journal_avant(travail).is_file() {
                // Le journal de cette construction cède la place à l'ancien (seulement un fichier ordinaire).
                let libre = match std::fs::symlink_metadata(&f) {
                    Err(_) => true,
                    Ok(m) if m.is_file() => essayer(|| std::fs::remove_file(&f).is_ok()),
                    Ok(_) => false,
                };
                if libre {
                    let _ = essayer(|| std::fs::rename(journal_avant(travail), &f).is_ok());
                }
            }
        }
    }
    let mut nouveaux: Vec<&String> = apres.dossiers.difference(&e.instantane.dossiers).collect();
    nouveaux.sort_by_key(|x| std::cmp::Reverse(x.matches('/').count()));
    for x in nouveaux {
        let _ = std::fs::remove_dir(jeu.join(x));
    }
    // Le contrôle : ce qui reste différent de l'instantané (l'empreinte fait foi pour les fichiers copiés).
    let Ok(fin) = prendre_instantane(jeu, &e.permis.portees()) else {
        d.laisses += 1;
        return d;
    };
    for (rel, avant) in &e.instantane.fichiers {
        let ok = match (fin.fichiers.get(rel), e.copies.iter().find(|c| c.chemin == *rel)) {
            (None, _) => false,
            (Some(_), Some(c)) => crate::sauvegarde::empreinte(&jeu.join(rel)).is_ok_and(|s| s == c.sha_avant),
            (Some(vu), None) => vu == avant || (est_journal(rel) && vu.taille == avant.taille),
        };
        if !ok {
            d.laisses += 1;
        }
    }
    d.laisses += fin.fichiers.keys().filter(|k| !e.instantane.fichiers.contains_key(*k) && !(est_journal(k) && !e.journal_avant)).count();
    d
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Un faux outil : il écrit des fichiers et un journal dans le bac à sable (jamais un vrai programme).
    pub(crate) struct FauxOutil {
        /// (chemin relatif au jeu, contenu) écrits au « lancement ».
        pub ecrit: Vec<(String, Vec<u8>)>,
        /// Fichiers supprimés (relatifs au jeu).
        pub supprime: Vec<String>,
        pub journal: Option<(String, String)>,
        pub fin: FinOutil,
        pub jeu: PathBuf,
        pub jeu_ouvert_apres: bool,
        pub version: Option<String>,
        pub eleve: bool,
        /// (chemin relatif au jeu, contenu) écrits quand Frogtend lit la version (N3 : un changement APRÈS la première
        /// vérification de l'outil, avant son lancement).
        pub pendant_version: Vec<(String, Vec<u8>)>,
        /// Ce que l'outil a reçu (programme, arguments, dossier).
        pub recu: std::sync::Mutex<Vec<(PathBuf, Vec<OsString>, PathBuf)>>,
    }

    impl FauxOutil {
        pub(crate) fn nouveau(jeu: &Path) -> Self {
            FauxOutil { ecrit: Vec::new(), supprime: Vec::new(), journal: None, fin: FinOutil::Code(0), jeu: jeu.to_path_buf(), jeu_ouvert_apres: false, version: Some("6.2.0".into()), eleve: false, pendant_version: Vec::new(), recu: std::sync::Mutex::new(Vec::new()) }
        }
    }

    impl LanceurOutil for FauxOutil {
        fn lancer(&self, programme: &Path, arguments: &[OsString], dossier: &Path, _delai: Duration) -> FinOutil {
            self.recu.lock().unwrap().push((programme.to_path_buf(), arguments.to_vec(), dossier.to_path_buf()));
            for (rel, o) in &self.ecrit {
                let f = self.jeu.join(rel);
                std::fs::create_dir_all(f.parent().unwrap()).unwrap();
                std::fs::write(f, o).unwrap();
            }
            for rel in &self.supprime {
                let _ = std::fs::remove_file(self.jeu.join(rel));
            }
            if let Some((rel, t)) = &self.journal {
                std::fs::write(self.jeu.join(rel), t).unwrap();
            }
            self.fin
        }

        fn jeu_ouvert(&self, _jeu: &Path) -> bool {
            self.jeu_ouvert_apres
        }

        fn version(&self, _programme: &Path) -> Option<String> {
            for (rel, o) in &self.pendant_version {
                std::fs::write(self.jeu.join(rel), o).unwrap();
            }
            self.version.clone()
        }

        fn frogtend_eleve(&self) -> bool {
            self.eleve
        }
    }

    fn reecrit() -> ReecritCommande {
        ReecritCommande { sous: vec!["Data/meshes/".into()], extensions: vec![".nif".into(), ".tri".into()] }
    }

    fn permis() -> Permis {
        Permis {
            dossier_outil: "Data/CalienteTools/BodySlide".into(),
            fichiers_outil: vec!["Data/CalienteTools/BodySlide/Log_BS.txt".into(), "Data/CalienteTools/BodySlide/BuildSelection.xml".into()],
            reecrit: Some(reecrit()),
        }
    }

    fn bac() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Skyrim");
        std::fs::create_dir_all(jeu.join("Data/meshes/actors")).unwrap();
        std::fs::create_dir_all(jeu.join("Data/CalienteTools/BodySlide")).unwrap();
        std::fs::write(jeu.join("Data/meshes/actors/corps.nif"), b"corps d'origine").unwrap();
        std::fs::write(jeu.join("Data/meshes/actors/corps.dds"), b"texture").unwrap();
        std::fs::write(jeu.join("Data/CalienteTools/BodySlide/BodySlide.exe"), b"MZ").unwrap();
        let travail = d.path().join("travail");
        (d, jeu, travail)
    }

    fn maintenant() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    #[test]
    fn n4_une_coupure_juste_apres_la_mise_de_cote_du_journal_le_remet() {
        let (_d, jeu, travail) = bac();
        let j = "Data/CalienteTools/BodySlide/Log_BS.txt";
        std::fs::write(jeu.join(j), "ancien journal").unwrap();
        let mut e = preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap();
        // L'ordre de `construire` : l'état dit d'avance que le journal sera mis de côté, puis le déplacement, puis… coupure.
        e.journal_avant = true;
        ecrire_etat(&travail, &e).unwrap();
        assert!(deplacer_journal(&jeu, &travail, j).unwrap());
        assert!(!jeu.join(j).exists());
        let relu = lire_etat(&travail).unwrap();
        let d = defaire(&jeu, &travail, &relu);
        assert!(d.complete(), "{d:?}");
        assert_eq!(std::fs::read_to_string(jeu.join(j)).unwrap(), "ancien journal");
        // Coupé AVANT le déplacement : le journal est resté à sa place, rien n'est laissé.
        let travail2 = travail.with_file_name("travail2");
        let mut e = preparer(&jeu, &travail2, "bodyslide", permis(), 600, maintenant()).unwrap();
        e.journal_avant = true;
        ecrire_etat(&travail2, &e).unwrap();
        assert!(defaire(&jeu, &travail2, &lire_etat(&travail2).unwrap()).complete());
        assert_eq!(std::fs::read_to_string(jeu.join(j)).unwrap(), "ancien journal");
    }

    #[test]
    fn la_construction_se_compare_a_l_instantane() {
        let (_d, jeu, travail) = bac();
        std::fs::write(jeu.join("Data/CalienteTools/BodySlide/BuildSelection.xml"), b"<avant/>").unwrap();
        let e = preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap();
        // Le .nif existant et le fichier `ecrit_aussi` existant sont copiés (le .dds n'est pas permis).
        assert_eq!(e.copies.len(), 2);
        assert_eq!(estimer_copies(&jeu, &reecrit()).unwrap(), (15, 1));
        let mut f = FauxOutil::nouveau(&jeu);
        f.ecrit = vec![
            ("Data/meshes/actors/corps.nif".into(), b"corps construit".to_vec()),
            ("Data/meshes/tenues/neuve/robe_0.nif".into(), b"robe".to_vec()),
            ("Data/CalienteTools/BodySlide/BuildSelection.xml".into(), b"<x/>".to_vec()),
        ];
        f.journal = Some(("Data/CalienteTools/BodySlide/Log_BS.txt".into(), "ok".into()));
        f.lancer(Path::new("x"), &[], &jeu, Duration::from_secs(1));
        let b = bilan(&jeu, &e).unwrap();
        assert_eq!(b.hors_liste, 0);
        assert_eq!(b.nouveaux.iter().map(|(c, _)| c.as_str()).collect::<Vec<_>>(), ["Data/meshes/tenues/neuve/robe_0.nif"]);
        assert_eq!(b.reecrits.len(), 1, "un fichier de l'outil n'est jamais un « réécrit » du mod");
        assert_eq!(b.reecrits[0].chemin, "Data/meshes/actors/corps.nif");
        assert_eq!(b.dossiers, ["Data/meshes/tenues", "Data/meshes/tenues/neuve"]);
        assert_eq!(b.crees_outil, ["Data/CalienteTools/BodySlide/Log_BS.txt"]);
        // La défaite remet les originaux (le .nif ET le fichier de l'outil), retire le nouveau, garde le journal.
        let d = defaire(&jeu, &travail, &e);
        assert!(d.complete(), "{d:?}");
        assert_eq!(std::fs::read(jeu.join("Data/meshes/actors/corps.nif")).unwrap(), b"corps d'origine");
        assert_eq!(std::fs::read(jeu.join("Data/CalienteTools/BodySlide/BuildSelection.xml")).unwrap(), b"<avant/>");
        assert!(!jeu.join("Data/meshes/tenues").exists());
        assert!(jeu.join("Data/CalienteTools/BodySlide/Log_BS.txt").exists());
    }

    #[test]
    fn un_changement_hors_liste_est_vu_et_compte_comme_laisse() {
        let (_d, jeu, travail) = bac();
        let e = preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap();
        let mut f = FauxOutil::nouveau(&jeu);
        f.ecrit = vec![("Data/meshes/actors/corps.dds".into(), b"texture changee".to_vec()), ("Data/CalienteTools/BodySlide/Autre.ini".into(), b"x".to_vec())];
        f.supprime = vec!["Data/CalienteTools/BodySlide/BodySlide.exe".into()];
        f.lancer(Path::new("x"), &[], &jeu, Duration::from_secs(1));
        assert_eq!(bilan(&jeu, &e).unwrap().hors_liste, 3);
        // Autre.ini est retiré ; le .dds changé et l'exe supprimé n'ont pas de copie : laissés, et la défaite le DIT.
        let d = defaire(&jeu, &travail, &e);
        assert_eq!((d.retires, d.laisses, d.complete()), (1, 2, false), "{d:?}");
    }

    #[test]
    fn l_ancien_journal_est_mis_de_cote_puis_remis_par_la_defaite() {
        let (_d, jeu, travail) = bac();
        let j = "Data/CalienteTools/BodySlide/Log_BS.txt";
        std::fs::write(jeu.join(j), "ancien\n").unwrap();
        let mut e = preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap();
        e.journal_avant = deplacer_journal(&jeu, &travail, j).unwrap();
        assert!(e.journal_avant && !jeu.join(j).exists());
        // Une seconde mise de côté n'écrase jamais la première.
        std::fs::write(jeu.join(j), "x").unwrap();
        assert!(deplacer_journal(&jeu, &travail, j).is_err());
        std::fs::write(jeu.join(j), "[12:00:00][1]\tFailed to build 'Robe'\n").unwrap();
        let d = defaire(&jeu, &travail, &e);
        assert!(d.complete(), "{d:?}");
        assert_eq!(std::fs::read_to_string(jeu.join(j)).unwrap(), "ancien\n");
        // Un dossier à la place du journal : refus.
        std::fs::remove_file(jeu.join(j)).unwrap();
        std::fs::create_dir_all(jeu.join(j)).unwrap();
        assert!(deplacer_journal(&jeu, &d_vide(&travail), j).is_err());
    }

    fn d_vide(t: &Path) -> PathBuf {
        t.with_file_name("travail-vide")
    }

    #[test]
    fn un_journal_demesure_n_est_jamais_juge_sur_sa_fin() {
        let (_d, jeu, _travail) = bac();
        let j = "Data/CalienteTools/BodySlide/Log_BS.txt";
        std::fs::write(jeu.join(j), "ligne\n").unwrap();
        assert_eq!(lire_journal(&jeu, j).as_deref(), Some("ligne\n"));
        let mut gros = "x".repeat(JOURNAL_MAX as usize);
        gros.push_str("\nAll command-line build sets processed successfully!\n");
        std::fs::write(jeu.join(j), gros).unwrap();
        assert!(lire_journal(&jeu, j).is_none());
    }

    #[test]
    fn preparer_refuse_un_fichier_partage_ou_une_construction_deja_la() {
        // Un lien dur sur un fichier que l'outil pourrait réécrire.
        let (_d, jeu, travail) = bac();
        std::fs::hard_link(jeu.join("Data/meshes/actors/corps.nif"), jeu.join("Data/corps-lie.nif")).unwrap();
        assert_eq!(preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap_err().to_string(), FICHIER_PARTAGE);
        // Une construction précédente qui a laissé des copies : jamais écrasées.
        let (_d, jeu, travail) = bac();
        std::fs::create_dir_all(dossier_construction(&travail).join("copies")).unwrap();
        std::fs::write(dossier_construction(&travail).join("copies/0"), b"copie precieuse").unwrap();
        assert_eq!(preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap_err().to_string(), CONSTRUCTION_DEJA_LA);
        assert_eq!(std::fs::read(dossier_construction(&travail).join("copies/0")).unwrap(), b"copie precieuse");
    }

    #[test]
    fn un_etat_trafique_n_est_jamais_cru() {
        let (_d, jeu, travail) = bac();
        let e = preparer(&jeu, &travail, "bodyslide", permis(), 600, maintenant()).unwrap();
        ecrire_etat(&travail, &e).unwrap();
        assert_eq!(lire_etat(&travail).unwrap(), e);
        let mut cas: Vec<EtatConstruction> = Vec::new();
        let mut x = e.clone();
        x.copies[0].chemin = "../ailleurs.nif".into();
        cas.push(x);
        let mut x = e.clone();
        x.permis.reecrit.as_mut().unwrap().sous = vec!["../".into()];
        cas.push(x);
        let mut x = e.clone();
        x.permis.reecrit.as_mut().unwrap().sous = vec!["Data/meshes".into()];
        cas.push(x);
        let mut x = e.clone();
        x.permis.reecrit.as_mut().unwrap().extensions = vec![".dll".into()];
        cas.push(x);
        let mut x = e.clone();
        x.delai_s = 100_000;
        cas.push(x);
        let mut x = e.clone();
        x.debut_s = u64::MAX;
        cas.push(x);
        let mut x = e.clone();
        x.debut_s = 0;
        x.fin_s = None;
        cas.push(x);
        let mut x = e.clone();
        x.fin_s = Some(e.debut_s.saturating_sub(10));
        cas.push(x);
        for x in cas {
            ecrire_etat(&travail, &x).unwrap();
            assert!(lire_etat(&travail).is_none(), "{x:?}");
        }
        // Une fenêtre lointaine ne déborde jamais.
        let mut x = e.clone();
        x.debut_s = u64::MAX - 5;
        assert!(x.fin_fenetre_ns() > 0);
    }

    #[test]
    fn le_lanceur_reel_ne_lance_rien_dans_un_test() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(LanceurReel.lancer(&d.path().join("x.exe"), &[], d.path(), Duration::from_secs(1)), FinOutil::Impossible);
        assert!(!LanceurReel.jeu_ouvert(d.path()));
        let _t = PidTenu::tenir(123_456);
        assert!(pids_outils().contains(&123_456));
        drop(_t);
        assert!(!pids_outils().contains(&123_456));
    }

    #[test]
    fn lanceur_dialogue_reel_ne_lance_rien_dans_un_test() {
        struct Rien;
        impl Ecoute for Rien {
            fn recu(&mut self, _f: Flux, _o: &[u8]) -> Vec<Reponse> {
                panic!("rien ne doit être lu");
            }
        }
        let exe = std::env::current_exe().unwrap();
        let d = exe.parent().unwrap();
        assert_eq!(LanceurDialogueReel.lancer(&exe, &[], d, Duration::from_secs(1), &mut Rien), FinDialogue::Impossible);
        assert!(!LanceurDialogueReel.jeu_ouvert(d));
    }

    #[test]
    fn dialogue_un_outil_qui_ecrit_sans_arret_ne_repousse_pas_le_delai() {
        struct Compte(usize);
        impl Ecoute for Compte {
            fn recu(&mut self, _f: Flux, _o: &[u8]) -> Vec<Reponse> {
                self.0 += 1;
                Vec::new()
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        // Un faux outil bavard : un morceau toutes les 5 ms pendant 5 s (jamais fini de lui-même).
        let bavard = std::thread::spawn(move || {
            let debut = std::time::Instant::now();
            while debut.elapsed() < Duration::from_secs(5) {
                if tx.send(Morceau::Octets(Flux::Sortie, b"ligne\r\n".to_vec())).is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let mut e = Compte(0);
        let debut = std::time::Instant::now();
        let fin = attendre_la_fin(&rx, Duration::from_millis(300), &mut e, &mut None, &mut || None);
        let duree = debut.elapsed();
        drop(rx);
        let _ = bavard.join();
        assert_eq!(fin, FinDialogue::Delai);
        assert!(duree < Duration::from_secs(2), "délai repoussé : {duree:?}");
        assert!(e.0 > 0, "les morceaux sont lus pendant l'attente");
        // La fin du programme est vue même pendant un flot continu.
        let (tx, rx) = std::sync::mpsc::channel();
        for _ in 0..1000 {
            tx.send(Morceau::Octets(Flux::Sortie, b"x".to_vec())).unwrap();
        }
        let mut n = 0;
        let fin = attendre_la_fin(&rx, Duration::from_secs(30), &mut Compte(0), &mut None, &mut || {
            n += 1;
            (n == 3).then_some(FinDialogue::Fini)
        });
        assert_eq!(fin, FinDialogue::Fini);
    }

    /// La variable qui fait de l'exécutable des tests un faux outil à dialogue (test manuel ci-dessous seulement).
    const FAUX_DIALOGUE: &str = "FROGTEND_FAUX_OUTIL_DIALOGUE";

    /// L'ENFANT du test manuel : pose la question sans fin de ligne, relit la réponse, écrit « Done! » puis attend une
    /// ligne vide (comme KHPCPatchManager). Ne fait rien sans la variable.
    #[test]
    #[ignore]
    fn enfant_faux_outil_a_dialogue() {
        use std::io::{BufRead, Write};
        if std::env::var_os(FAUX_DIALOGUE).is_none() {
            return;
        }
        let mut o = std::io::stdout();
        write!(o, "please drag your ").unwrap();
        o.flush().unwrap();
        let mut l = String::new();
        std::io::stdin().lock().read_line(&mut l).unwrap();
        writeln!(o, "\nrecu [{}]", l.trim_end()).unwrap();
        eprintln!("sur les erreurs");
        writeln!(o, "Done!").unwrap();
        o.flush().unwrap();
        let mut fin = String::new();
        std::io::stdin().lock().read_line(&mut fin).unwrap();
    }

    /// Test MANUEL du vrai lanceur à dialogue (Job, tubes, entrée ouverte, délai) : l'exécutable des tests relancé en
    /// enfant (comme `sept_z`). Jamais dans la suite (`--ignored`, à la main, `--test-threads=1`).
    #[test]
    #[ignore]
    fn lanceur_dialogue_reel_sur_l_executable_des_tests() {
        if std::env::var_os(FAUX_DIALOGUE).is_some() {
            return;
        }
        struct E {
            lu: Vec<u8>,
            erreurs: bool,
            question: bool,
            done: bool,
        }
        impl Ecoute for E {
            fn recu(&mut self, f: Flux, o: &[u8]) -> Vec<Reponse> {
                if f == Flux::Erreurs {
                    self.erreurs = true;
                    return Vec::new();
                }
                self.lu.extend_from_slice(o);
                let t = String::from_utf8_lossy(&self.lu).into_owned();
                let mut r = Vec::new();
                if !self.question && t.contains("please drag your") {
                    self.question = true;
                    r.push(Reponse::Ecrire(b"C:\\Jeux\\KH\\Image\\en\r\n".to_vec()));
                }
                if !self.done && t.contains("Done!") {
                    self.done = true;
                    r.push(Reponse::Ecrire(b"\r\n".to_vec()));
                }
                r
            }
        }
        std::env::set_var(FAUX_DIALOGUE, "1");
        let exe = std::env::current_exe().unwrap();
        let args: Vec<OsString> = ["mods_construction::tests::enfant_faux_outil_a_dialogue", "--exact", "--ignored", "--nocapture"].iter().map(OsString::from).collect();
        let mut e = E { lu: Vec::new(), erreurs: false, question: false, done: false };
        let fin = dialoguer_dans_un_job(&exe, &args, exe.parent().unwrap(), Duration::from_secs(60), &mut e);
        std::env::remove_var(FAUX_DIALOGUE);
        assert_eq!(fin, FinDialogue::Fini);
        assert!(e.question && e.done && e.erreurs);
        assert!(String::from_utf8_lossy(&e.lu).contains("recu [C:\\Jeux\\KH\\Image\\en]"));
        // Sans réponse, le délai ferme le Job.
        std::env::set_var(FAUX_DIALOGUE, "1");
        struct Muet;
        impl Ecoute for Muet {
            fn recu(&mut self, _f: Flux, _o: &[u8]) -> Vec<Reponse> {
                Vec::new()
            }
        }
        let fin = dialoguer_dans_un_job(&exe, &args, exe.parent().unwrap(), Duration::from_secs(3), &mut Muet);
        std::env::remove_var(FAUX_DIALOGUE);
        assert_eq!(fin, FinDialogue::Delai);
    }
}
