//! SV6 (lot Serveurs, ✅ Seb 02/12) : INSTALLER Minecraft Hikari depuis la carte de son serveur, par l'installeur servi
//! par Firehouse (`GET|HEAD /serveurs/{cle}/installeur`, contrat 1.56, besoin 69). Cahier des charges : `docs/PLAN.md`,
//! « SV6 — avis des experts contrat, lancement, interface (02/12) » et « ✅ Choix de Seb (02/12) ».
//!
//! Le chemin, dans l'ordre (rien ne part sans le « oui » de la personne, donné dans l'interface) :
//! 1. l'état PROUVÉ « absent » (`serveurs_minecraft::prouver_absence` : la clé `{appid}_is1` lue et introuvable) ;
//!    prêt, déjà ouvert, Prism seul, abîmé, inconnu, une partie ou une installation en cours → refus ;
//! 2. le dossier : un emplacement des jeux PC « Windows » (`jeux_pc::proposer`, comme GOG) + le `dossier` servi
//!    (`serveurs/minecraft-hikari`), contrôlé AVANT tout téléchargement (`controler_dossier` : lecteur FIXE, aucun lien
//!    ni jonction, pas un dossier système, vide ou absent) et la place (`planifier`) ; il doit être celui que la
//!    personne a ACCEPTÉ, avec l'empreinte acceptée (`AccordHikari`), sinon l'accord est à redemander ;
//! 3. `HEAD` : `X-Sha256` et `Content-Length` doivent être ceux de la recette, sinon rien ne se télécharge ;
//! 4. le téléchargement (`Source::telecharger_plafonne_si`, reprise `Range` + `If-Range: "<sha256>"`, plafond = la
//!    taille exacte), dans `<emplacement>\Installeurs Frogtend\serveurs\<cle>\<16 premiers caractères du sha256>.exe` —
//!    un `.part` d'un autre installeur porte un autre nom : jamais repris ;
//! 5. le sha256 RECALCULÉ juste avant de lancer (faux : le fichier est effacé, jamais lancé, la recette relue UNE fois) ;
//!    puis l'état et le dossier REVUS (une installation apparue pendant le téléchargement : rien n'est lancé) ;
//! 6. l'installeur lancé par `PcInno::executer` : `CreateProcess` par `std::process::Command`, `raw_arg`, sans shell —
//!    Frogtend ne l'élève JAMAIS (ni « runas », ni ShellExecute, ni PowerShell). Hikari-Setup.exe est
//!    `PrivilegesRequired=lowest` sans `PrivilegesRequiredOverridesAllowed` (session Minecraft, 02/12 : son journal réel
//!    dit « User privileges: None », « Administrative install mode: No ») : /CURRENTUSER ne servirait à rien. Un
//!    installeur qui demanderait quand même les droits : 740 → refus ; s'il passait autrement, la preuve (HKCU, dossier
//!    choisi) le refuse. Paramètres `gog_installeur::parametres_inno` (/DIR et /LOG posés par Frogtend ; un /DIR
//!    explicite l'emporte sur `UsePreviousAppDir`, confirmé le 02/12). 10 min sans fin, ou une attente illisible :
//!    l'installeur n'est JAMAIS tué, une note « en cours » le fait rattraper au relevé suivant (`rattraper`) ;
//! 7. la PREUVE, jamais le code de sortie : le journal d'Inno dit « Installation process succeeded » (l'installeur crée
//!    `instances\Hikari\` AVANT cette ligne, confirmé le 02/12), la valeur `InstallLocation` de HKCU nomme le dossier
//!    choisi, et `hikari_existant` dit prêt. Alors seulement : la note PAR PC (`serveurs-installations.json` dans les
//!    données de Frogtend), le journal d'Inno gardé à côté, l'installeur effacé (le seul fichier noté, à sa taille
//!    exacte, dans son dossier exact). Sans preuve : un échec, rien d'effacé ; ce qui reste est noté (`restes`, SV7).
//!
//! Journal : la clé du serveur, des mots et des nombres — JAMAIS un chemin (il contient le nom du compte), ni l'adresse,
//! ni le contenu du journal d'Inno. Le dossier peut être MONTRÉ à la personne dans sa fenêtre d'accord.
//!
//! Tout ce qui touche au PC passe par `PcInno` (installeur, registre HKCU, processus) : les tests utilisent un FAUX PC
//! qui pose lui-même son journal, son programme et sa valeur de registre (modèle du faux PC GOG) — jamais le vrai
//! registre, jamais un vrai installeur.

use crate::erreurs::{Erreur, Resultat};
use crate::lancement::ProcessusVu;
use crate::noyau::Noyau;
use crate::serveurs::{cle_desinstallation, ProgrammeServeur, VALEUR_EXISTANT};
use crate::serveurs_minecraft::{detecter, hikari_existant, prouver_absence, EtatHikari};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Le dossier des installeurs reçus, dans l'emplacement des jeux (règle « pas de pieuvre »), puis `serveurs\<cle>`.
pub const DOSSIER_INSTALLEURS: &str = "Installeurs Frogtend";
pub const SOUS_DOSSIER_SERVEURS: &str = "serveurs";
/// La note PAR PC des installations faites par Frogtend (dans le dossier de données, jamais par profil).
pub const FICHIER_INSTALLATIONS: &str = "serveurs-installations.json";
/// La note d'une installation dont l'installeur a été lancé et pas encore prouvé (dossier de données).
pub const FICHIER_EN_COURS: &str = "serveurs-installations-en-cours.json";
/// SV7 : ce qu'une installation ratée a laissé (installeur, journal d'Inno), jamais effacé seul (dossier de données).
pub const FICHIER_RESTES: &str = "serveurs-installations-restes.json";
/// Les journaux d'Inno gardés après une installation prouvée (dossier de données).
pub const DOSSIER_JOURNAUX: &str = "serveurs-journaux";
/// Le temps laissé à l'installeur avant de cesser de l'attendre (il n'est JAMAIS tué : rattrapé ensuite).
pub const DELAI_INSTALLEUR: Duration = Duration::from_secs(10 * 60);
/// `ERROR_ELEVATION_REQUIRED` : Windows refuse de lancer sans élévation un programme qui la demande.
pub const ERREUR_ELEVATION: i32 = 740;
/// Une note plus grosse que ça n'est pas lue (jamais un fichier abîmé qui bloquerait Frogtend).
const PLAFOND_NOTES: u64 = 256 * 1024;

/// Les messages dits à la personne (le libellé exact du cahier des charges ; l'interface ajoute « ⚠ »).
pub const MESSAGE_ADMIN: &str = "Cet installeur demande les droits administrateur : Frogtend ne l’installe pas.";
pub const MESSAGE_ABIME: &str = "Le fichier reçu est abîmé : il a été effacé, rien n’est installé. Réessaie plus tard.";
pub const MESSAGE_RESEAU: &str = "La connexion a été coupée : rien n’est installé. Réessaie quand Internet revient.";
pub const MESSAGE_INTROUVABLE: &str = "Firehouse ne sert pas l’installeur de ce serveur pour l’instant : rien n’est téléchargé.";
pub const MESSAGE_DROITS: &str = "Ton compte n’a pas le droit d’installer le jeu de ce serveur.";
pub const MESSAGE_AUTRE_INSTALLEUR: &str = "Firehouse sert un autre installeur que celui annoncé : rien n’est téléchargé. La liste est relue : réessaie dans un instant.";
const MESSAGE_DOSSIER: &str = "Ce dossier ne peut pas recevoir Minecraft Hikari : règle un autre emplacement des jeux.";
const AUCUN_EMPLACEMENT: &str = "Aucun dossier de jeux n’est réglé sur ce PC pour les jeux Windows : règle-le dans ⚙ Réglages, « 📁 Emplacements des jeux », puis réessaie.";
const PAS_PRISE: &str = "Frogtend ne sait pas encore installer le jeu de ce serveur : la liste est relue.";

/// L'installeur n'a pas pu démarrer (rien n'a été installé).
pub fn message_demarrage(nom: &str) -> String {
    format!("L’installeur de {nom} n’a pas pu démarrer : rien n’a été installé. Réessaie ; si ça recommence, demande à un adulte.")
}

/// L'installeur s'est arrêté sans preuve (modèle `gog_installeur::message_inacheve`) : rien n'est effacé.
pub fn message_inacheve(nom: &str) -> String {
    format!("L’installeur de {nom} s’est arrêté sans finir. Frogtend n’a rien effacé ; une installation incomplète peut être restée : elle sera réparée avec la future réinstallation.")
}

/// Le nom montré : le nom du jeu servi (`jeu_nom`), suivi de « Hikari » (« Minecraft Hikari »).
pub fn nom_hikari(jeu_nom: &str) -> String {
    let j = jeu_nom.trim();
    format!("{} Hikari", if j.is_empty() { "Minecraft" } else { j })
}

/// La route de l'installeur d'un serveur (relative au préfixe de l'API), CONSTRUITE depuis la clé vérifiée.
pub fn route_installeur(cle: &str) -> String {
    format!("{}/{cle}/installeur", crate::serveurs::ROUTE)
}

/// `<emplacement>\Installeurs Frogtend\serveurs\<cle>`.
pub fn dossier_installeurs(racine: &Path, cle: &str) -> PathBuf {
    racine.join(DOSSIER_INSTALLEURS).join(SOUS_DOSSIER_SERVEURS).join(cle)
}

/// Le nom du fichier de l'installeur : les 16 premiers caractères de son sha256 (un autre installeur, un autre nom).
pub fn nom_installeur(sha256: &str) -> String {
    format!("{}.exe", sha256.get(..16).unwrap_or(sha256))
}

/// Le dossier d'installation : l'emplacement + le dossier RELATIF servi (déjà vérifié par `dossier_relatif_sur`).
pub fn destination(racine: &Path, relatif: &str) -> PathBuf {
    relatif.split(['/', '\\']).filter(|m| !m.is_empty()).fold(racine.to_path_buf(), |p, m| p.join(m))
}

// ───────────────────────────── Le PC (simulable) ─────────────────────────────

/// Comment l'installeur s'est fini.
#[derive(Clone, Debug, PartialEq)]
pub enum IssueExecution {
    /// Son code de sortie (Frogtend ne s'y fie jamais seul : la preuve suit).
    Code(u32),
    /// Windows refuse de le lancer sans élévation (740) : Frogtend ne l'élève jamais.
    Admin,
    /// Windows n'a pas pu le lancer (un code, sans chemin) : il n'a jamais tourné.
    Impossible(String),
    /// Toujours en cours après le délai, ou sa fin illisible : il continue peut-être (jamais tué), rattrapé plus tard.
    Delai,
}

/// Ce que l'installation demande au PC : abstrait pour que les tests ne lancent JAMAIS un vrai installeur, ne lisent ni
/// n'écrivent jamais le vrai registre, et ne relèvent pas les vrais processus.
pub(crate) trait PcInno: Send + Sync + 'static {
    /// Lance l'installeur SANS élévation (Frogtend ne l'élève jamais) et attend sa fin, `delai` au plus.
    fn executer(&self, exe: &Path, parametres: &str, travail: &Path, delai: Duration) -> IssueExecution;
    /// Une valeur texte sous HKCU (`registre::lire_texte_hkcu`).
    fn lire_hkcu(&self, cle: &str, valeur: &str) -> Option<String>;
    /// La clé existe-t-elle sous HKCU (`registre::cle_hkcu_existe`) ?
    fn cle_hkcu_existe(&self, cle: &str) -> Option<bool>;
    /// Un relevé des processus (`lancement::releve_complet`).
    fn releve(&self) -> Vec<ProcessusVu>;
}

/// Le vrai PC.
#[derive(Clone, Copy, Default)]
pub struct PcWindows;

impl PcInno for PcWindows {
    fn executer(&self, exe: &Path, parametres: &str, travail: &Path, delai: Duration) -> IssueExecution {
        executer_non_eleve(exe, parametres, travail, delai)
    }
    fn lire_hkcu(&self, cle: &str, valeur: &str) -> Option<String> {
        crate::registre::lire_texte_hkcu(cle, valeur)
    }
    fn cle_hkcu_existe(&self, cle: &str) -> Option<bool> {
        crate::registre::cle_hkcu_existe(cle)
    }
    fn releve(&self) -> Vec<ProcessusVu> {
        crate::lancement::releve_complet()
    }
}

/// L'issue d'un lancement refusé par Windows : 740 → `Admin` (jamais une nouvelle tentative élevée) ; sinon le code
/// seul (jamais le texte de l'erreur : il peut porter le chemin). Pur, testé.
pub fn issue_du_lancement(e: &std::io::Error) -> IssueExecution {
    match e.raw_os_error() {
        Some(ERREUR_ELEVATION) => IssueExecution::Admin,
        Some(c) => IssueExecution::Impossible(format!("code {c}")),
        None => IssueExecution::Impossible("erreur sans code".into()),
    }
}

/// Attend la fin d'un processus : `sonder` rend `Some(Some(code))` fini, `Some(None)` en cours, `None` illisible. Le
/// délai passé, ou une fin illisible : `Delai` — l'installeur tourne peut-être encore ; il n'est JAMAIS tué ici, et
/// `rattraper` tranchera. Testé avec une sonde simulée.
pub fn attendre_fin(mut sonder: impl FnMut() -> Option<Option<u32>>, delai: Duration, pause: Duration) -> IssueExecution {
    let debut = std::time::Instant::now();
    loop {
        match sonder() {
            None => return IssueExecution::Delai,
            Some(Some(c)) => return IssueExecution::Code(c),
            Some(None) if debut.elapsed() >= delai => return IssueExecution::Delai,
            Some(None) => std::thread::sleep(pause),
        }
    }
}

/// L'exécuteur réel : `CreateProcess` (par `std::process::Command`), SANS élévation, sans shell, les paramètres passés
/// tels quels (`raw_arg` : Inno lit `/DIR="…"` avec ses guillemets ; précédent `partie::demarrer_programme_gog`), le
/// dossier de travail = celui des installeurs. Au délai, le processus est lâché SANS être tué (Rust ne tue jamais un
/// processus lâché) : la note « en cours » le fera rattraper.
#[cfg(windows)]
fn executer_non_eleve(exe: &Path, parametres: &str, travail: &Path, delai: Duration) -> IssueExecution {
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    let mut c = std::process::Command::new(exe);
    c.raw_arg(parametres).current_dir(travail).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut enfant = match c.spawn() {
        Ok(e) => e,
        Err(e) => return issue_du_lancement(&e),
    };
    attendre_fin(
        || match enfant.try_wait() {
            Ok(Some(s)) => Some(Some(s.code().map_or(u32::MAX, |c| c as u32))),
            Ok(None) => Some(None),
            Err(_) => None,
        },
        delai,
        Duration::from_millis(500),
    )
}

#[cfg(not(windows))]
fn executer_non_eleve(_: &Path, _: &str, _: &Path, _: Duration) -> IssueExecution {
    IssueExecution::Impossible("Windows seulement".into())
}

// ───────────────────────────── Les notes (dossier de données, par PC) ─────────────────────────────

/// Une installation faite par Frogtend sur ce PC. Jamais l'adresse du pack ; le dossier n'est jamais au journal.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NoteInstallation {
    pub cle: String,
    pub version: String,
    pub sha256: String,
    pub taille: u64,
    pub date: String,
    pub version_frogtend: String,
    /// Le dossier choisi (✅ Seb 29/11 : noté, jamais redeviné).
    pub dossier: String,
}

/// Une installation dont l'installeur a été lancé, pas encore prouvée.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EnCours {
    pub cle: String,
    /// L'emplacement des jeux (l'installeur n'est effacé que s'il est EXACTEMENT dans son dossier d'installeurs).
    #[serde(default)]
    pub emplacement: String,
    pub dossier: String,
    pub installeur: String,
    pub journal: String,
    pub sha256: String,
    pub taille: u64,
    pub version: String,
    pub appid: String,
    pub programme: String,
    pub date: String,
}

/// SV7 : les fichiers laissés par une installation ratée (jamais effacés seuls).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Restes {
    pub fichiers: Vec<String>,
    pub date: String,
}

/// Le verrou des notes « en cours » et « restes » (lire, changer, réécrire : jamais deux à la fois).
static NOTES: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn verrou_notes() -> std::sync::MutexGuard<'static, ()> {
    NOTES.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn lire_carte<T: DeserializeOwned>(f: &Path) -> BTreeMap<String, T> {
    if std::fs::metadata(f).map(|m| !m.is_file() || m.len() > PLAFOND_NOTES).unwrap_or(true) {
        return BTreeMap::new();
    }
    std::fs::read(f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

/// Écrit une note par un fichier temporaire puis un renommage (jamais une note à moitié écrite).
pub(crate) fn ecrire_carte<T: Serialize>(f: &Path, c: &BTreeMap<String, T>) -> Resultat<()> {
    if let Some(p) = f.parent() {
        std::fs::create_dir_all(p)?;
    }
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(c).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, f)?;
    Ok(())
}

/// Les installations notées sur ce PC.
pub fn notes(donnees: &Path) -> BTreeMap<String, NoteInstallation> {
    lire_carte(&donnees.join(FICHIER_INSTALLATIONS))
}

/// Les installations lancées, pas encore prouvées.
pub fn en_cours(donnees: &Path) -> BTreeMap<String, EnCours> {
    lire_carte(&donnees.join(FICHIER_EN_COURS))
}

/// Les restes d'installations ratées (SV7).
pub fn restes(donnees: &Path) -> BTreeMap<String, Restes> {
    lire_carte(&donnees.join(FICHIER_RESTES))
}

fn noter_en_cours(donnees: &Path, e: &EnCours) -> Resultat<()> {
    let _v = verrou_notes();
    let mut c = en_cours(donnees);
    c.insert(e.cle.clone(), e.clone());
    ecrire_carte(&donnees.join(FICHIER_EN_COURS), &c)
}

fn oublier_en_cours_sous_verrou(donnees: &Path, cle: &str) {
    let mut c = en_cours(donnees);
    if c.remove(cle).is_some() {
        let f = donnees.join(FICHIER_EN_COURS);
        if c.is_empty() {
            let _ = std::fs::remove_file(f);
        } else {
            let _ = ecrire_carte(&f, &c);
        }
    }
}

/// SV7 : note les fichiers laissés par une installation ratée (ceux qui existent), sans rien effacer. Rend leur nombre.
pub(crate) fn noter_restes_sous_verrou(donnees: &Path, cle: &str, fichiers: &[&Path]) -> usize {
    let la: Vec<String> = fichiers.iter().filter(|f| f.is_file()).map(|f| f.display().to_string()).collect();
    if la.is_empty() {
        return 0;
    }
    let mut c = restes(donnees);
    let r = c.entry(cle.to_string()).or_default();
    for f in &la {
        if !r.fichiers.contains(f) {
            r.fichiers.push(f.clone());
        }
    }
    r.date = crate::noyau::maintenant();
    let _ = ecrire_carte(&donnees.join(FICHIER_RESTES), &c);
    la.len()
}

/// Une installation de ce serveur est-elle en cours sur ce PC (dans cette session de Frogtend, ou un installeur lancé
/// et pas encore prouvé) ? Ne prend rien.
pub fn installation_en_cours(donnees: &Path, cle: &str) -> bool {
    crate::partie::InstallationEnCours::occupee(donnees, crate::serveurs::id_partie_serveur(cle))
        || en_cours(donnees).contains_key(cle)
        || crate::serveurs_rangement::rangement_en_cours(donnees, cle)
}

// ───────────────────────────── Le dossier et la place ─────────────────────────────

/// L'emplacement « Windows » où installer : celui où l'installeur de CE serveur attend déjà (une reprise), sinon le
/// premier qui a assez de place, sinon le premier qui existe (la règle de GOG, `commandes::emplacement_gog`). Pur, testé.
pub fn choisir_emplacement<'a>(proposes: &'a [crate::jeux_pc::EmplacementPropose], cle: &str) -> Option<&'a crate::jeux_pc::EmplacementPropose> {
    let existants = || proposes.iter().filter(|e| e.libre.is_some());
    existants()
        .find(|e| dossier_installeurs(Path::new(&e.chemin), cle).is_dir())
        .or_else(|| existants().find(|e| e.assez))
        .or_else(|| existants().next())
}

/// Le dossier d'installation (et celui des installeurs) peut-il recevoir Minecraft Hikari ? Les règles de
/// `hikari_existant` : un chemin absolu sur une lettre de lecteur FIXE (vu AVANT tout accès au disque), rien d'autre
/// que des noms après la racine (ni « . » ni « .. »), le dossier d'installation jamais un dossier système (l'emplacement,
/// lui, peut être la racine d'un disque), aucun lien ni jonction de la racine du disque jusqu'à lui, et le dossier vide
/// ou absent. Rend (un mot pour le journal, le message pour la personne — qui peut montrer le dossier).
pub fn controler_dossier(_racine: &Path, dest: &Path, installeurs: &Path) -> Result<(), (&'static str, String)> {
    let t = dest.to_string_lossy();
    let o = t.as_bytes();
    if !(o.len() > 3 && o[0].is_ascii_alphabetic() && o[1] == b':' && o[2] == b'\\') || t.contains('"') {
        return Err(("chemin refusé", MESSAGE_DOSSIER.into()));
    }
    // Après le préfixe et la racine : des noms seulement (jamais « . » ni « .. »), pour les deux dossiers.
    let noms_seulement = |p: &Path| p.components().skip(2).all(|c| matches!(c, std::path::Component::Normal(_))) && !p.to_string_lossy().split(['\\', '/']).any(|m| m == "." || m == "..");
    if !noms_seulement(dest) || !noms_seulement(installeurs) {
        return Err(("chemin refusé", MESSAGE_DOSSIER.into()));
    }
    if !crate::serveurs_minecraft::lecteur_fixe(o[0] as char) {
        return Err(("lecteur pas fixe", "Le dossier des jeux n’est pas sur un disque fixe de ce PC : règle un autre emplacement des jeux.".into()));
    }
    if crate::garde::cle(dest).is_none() || crate::garde::dossier_systeme(dest) {
        return Err(("dossier système", MESSAGE_DOSSIER.into()));
    }
    let disque = PathBuf::from(&t[..3]);
    if crate::garde::lien_entre(&disque, dest) || crate::garde::lien_entre(&disque, installeurs) {
        return Err(("lien ou jonction", "Le dossier des jeux passe par un lien ou une jonction : Frogtend n’y installe rien. Règle un autre emplacement des jeux.".into()));
    }
    if !crate::gog_installeur::vide_ou_absent(dest) {
        return Err((
            "dossier pas vide",
            format!("Le dossier « {} » existe déjà et n’est pas vide : Frogtend n’y installe rien. Range-le, ou règle un autre emplacement des jeux.", dest.display()),
        ));
    }
    Ok(())
}

/// Le fichier existe-t-il, à cette taille exacte ?
pub(crate) fn a_la_taille(f: &Path, taille: u64) -> bool {
    std::fs::metadata(f).is_ok_and(|m| m.is_file() && m.len() == taille)
}

/// Ce qui est déjà reçu de cet installeur (le fichier entier, sinon son `.part`), jamais plus que sa taille.
fn deja_recu(exe: &Path, taille: u64) -> u64 {
    if a_la_taille(exe, taille) {
        return taille;
    }
    std::fs::metadata(exe.with_extension("part")).map(|m| m.len().min(taille)).unwrap_or(0)
}

/// Ce qui est décidé AVANT de rien télécharger.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub racine: PathBuf,
    pub dest: PathBuf,
    pub installeurs: PathBuf,
    pub exe: PathBuf,
    pub deja: u64,
    pub libre: Option<u64>,
}

/// Le plan d'une installation : l'emplacement, le dossier contrôlé, l'installeur, la place (l'installeur, moins ce qui
/// est déjà reçu, + la taille installée si elle est servie + la marge de Windows `jeux_pc::MARGE_LIBRE`). Rend (mot,
/// message) en cas de refus.
pub fn planifier(cle: &str, p: &ProgrammeServeur, emplacements: &crate::jeux_pc::Emplacements) -> Result<Plan, (&'static str, String)> {
    let plan = planifier_sans_dossier(cle, p, emplacements)?;
    controler_dossier(&plan.racine, &plan.dest, &plan.installeurs)?;
    let besoin = p.taille.saturating_sub(plan.deja).saturating_add(p.taille_installee.unwrap_or(0)).saturating_add(crate::jeux_pc::MARGE_LIBRE);
    if let Some(libre) = plan.libre.filter(|l| *l < besoin) {
        return Err((
            "pas assez de place",
            format!(
                "Pas assez de place sur le disque : il faut {} libres, il en reste {}. Libère de la place, ou règle un autre emplacement des jeux.",
                crate::erreurs::taille_lisible(besoin),
                crate::erreurs::taille_lisible(libre)
            ),
        ));
    }
    Ok(plan)
}

/// `planifier` sans contrôler le dossier ni la place (SV7 : le rangement les contrôle lui-même, avec sa propre mesure).
pub fn planifier_sans_dossier(cle: &str, p: &ProgrammeServeur, emplacements: &crate::jeux_pc::Emplacements) -> Result<Plan, (&'static str, String)> {
    let sha_ok = p.sha256.len() == 64 && p.sha256.bytes().all(|b| b.is_ascii_hexdigit());
    if !sha_ok || p.taille == 0 || p.dossier.is_empty() || !crate::serveurs::dossier_relatif_sur(&p.dossier) {
        return Err(("recette sans installeur", PAS_PRISE.into()));
    }
    let annonce = p.taille.saturating_add(p.taille_installee.unwrap_or(0));
    let proposes = crate::jeux_pc::proposer(emplacements, "Windows", annonce);
    let e = choisir_emplacement(&proposes, cle).ok_or(("aucun emplacement", AUCUN_EMPLACEMENT.to_string()))?;
    let racine = PathBuf::from(&e.chemin);
    let dest = destination(&racine, &p.dossier);
    let installeurs = dossier_installeurs(&racine, cle);
    let exe = installeurs.join(nom_installeur(&p.sha256));
    let deja = deja_recu(&exe, p.taille);
    Ok(Plan { racine, dest, installeurs, exe, deja, libre: e.libre })
}

// ───────────────────────────── La preuve, la fin, le rattrapage ─────────────────────────────

/// La PREUVE qu'une installation a réussi (jamais le code de sortie) : le journal d'Inno dit « Installation process
/// succeeded », `InstallLocation` (HKCU, clé construite depuis l'AppId) nomme le dossier choisi, et `hikari_existant`
/// dit prêt. Rend le dossier, ou la raison en mots (jamais un chemin).
pub fn prouver(lire: &dyn Fn(&str, &str) -> Option<String>, appid: &str, programme: &str, dest: &Path, journal_inno: &Path) -> Result<PathBuf, &'static str> {
    if !crate::gog_installeur::inno_a_reussi(journal_inno) {
        return Err("le journal de l'installeur ne dit pas qu'il a réussi");
    }
    if !crate::serveurs::appid_guid_sur(appid) {
        return Err("identifiant de l'installeur douteux");
    }
    let lu = lire(&cle_desinstallation(appid), VALEUR_EXISTANT).ok_or("aucun dossier noté au registre")?;
    if crate::boutiques::cle_chemin(Path::new(lu.trim())) != crate::boutiques::cle_chemin(dest) {
        return Err("le registre nomme un autre dossier");
    }
    match hikari_existant(Some(lu), programme) {
        EtatHikari::Pret(d) => Ok(d),
        _ => Err("l'installation ne se vérifie pas"),
    }
}

/// L'installeur est-il EXACTEMENT `<emplacement>\Installeurs Frogtend\serveurs\<cle>\<nom tiré du sha256>` ?
fn installeur_a_sa_place(e: &EnCours) -> bool {
    let exe = Path::new(&e.installeur);
    !e.emplacement.is_empty()
        && exe.file_name().is_some_and(|f| f.to_string_lossy() == nom_installeur(&e.sha256))
        && exe.parent().is_some_and(|d| crate::boutiques::cle_chemin(d) == crate::boutiques::cle_chemin(&dossier_installeurs(Path::new(&e.emplacement), &e.cle)))
}

/// Après la preuve (sous le verrou des notes) : la note PAR PC (une note existante n'est remplacée que parce qu'une
/// nouvelle installation est prouvée, et le journal le dit), le journal d'Inno gardé dans les données de Frogtend,
/// l'installeur effacé (le SEUL fichier noté, à son nom, sa taille et sa place exacts), ses dossiers vides retirés, la
/// note « en cours » oubliée. Rend le nombre de fichiers effacés.
fn finaliser_sous_verrou(donnees: &Path, e: &EnCours, journal: &dyn Fn(&str)) -> usize {
    let mut n = notes(donnees);
    if n.contains_key(&e.cle) {
        journal(&format!("serveurs : installation {} → note précédente remplacée (nouvelle installation prouvée)", e.cle));
    }
    n.insert(
        e.cle.clone(),
        NoteInstallation {
            cle: e.cle.clone(),
            version: e.version.clone(),
            sha256: e.sha256.clone(),
            taille: e.taille,
            date: crate::noyau::maintenant(),
            version_frogtend: env!("CARGO_PKG_VERSION").to_string(),
            dossier: e.dossier.clone(),
        },
    );
    if ecrire_carte(&donnees.join(FICHIER_INSTALLATIONS), &n).is_err() {
        journal(&format!("serveurs : installation {} → la note n'a pas pu s'écrire", e.cle));
    }
    let gardes = donnees.join(DOSSIER_JOURNAUX);
    if std::fs::create_dir_all(&gardes).is_ok() {
        crate::gog_installeur::garder_journal_inno(Path::new(&e.journal), &gardes.join(format!("{}-installation.log", e.cle)));
    }
    let exe = Path::new(&e.installeur);
    let mut effaces = 0;
    if installeur_a_sa_place(e) {
        if a_la_taille(exe, e.taille) && std::fs::remove_file(exe).is_ok() {
            effaces += 1;
        }
        // Les dossiers de Frogtend, seulement s'ils sont vides (`<cle>`, `serveurs`, `Installeurs Frogtend`).
        let mut d = exe.parent();
        for _ in 0..3 {
            let Some(x) = d else { break };
            if std::fs::remove_dir(x).is_err() {
                break;
            }
            d = x.parent();
        }
    } else {
        journal(&format!("serveurs : installation {} → installeur hors de son dossier : rien d'effacé", e.cle));
    }
    oublier_en_cours_sous_verrou(donnees, &e.cle);
    effaces
}

/// Ce que donne le rattrapage d'une installation lancée et pas encore prouvée.
#[derive(Clone, Debug, PartialEq)]
pub enum Rattrapage {
    /// Prouvée maintenant : notée, installeur effacé.
    Installe,
    /// L'installeur tourne encore (ou on ne peut pas savoir) : on attend.
    Attente,
    /// L'installeur s'est arrêté sans preuve : la note « en cours » est oubliée, rien d'effacé (restes notés).
    Echec,
}

/// L'installeur tourne-t-il peut-être encore ? Oui s'il est vu dans le relevé (par son chemin, ou par son nom quand le
/// chemin est illisible), et aussi quand le relevé est VIDE (illisible) : jamais « arrêté » sans l'avoir vu.
fn tourne_peut_etre(e: &EnCours, releve: &[ProcessusVu]) -> bool {
    if releve.is_empty() {
        return true;
    }
    let exe = crate::boutiques::cle_chemin(Path::new(&e.installeur));
    let nom = Path::new(&e.installeur).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    releve.iter().any(|x| match x.programme.as_deref() {
        Some(p) => crate::boutiques::cle_chemin(p) == exe,
        None => !nom.is_empty() && x.nom.eq_ignore_ascii_case(&nom),
    })
}

/// Rattrape l'installation de `cle` lancée et pas encore prouvée (délai de 10 min passé, attente illisible, ou Frogtend
/// fermé pendant l'installeur), sous le verrou des notes. Rien à rattraper : `None`.
pub(crate) fn rattraper(donnees: &Path, cle: &str, lire: &dyn Fn(&str, &str) -> Option<String>, releve: &dyn Fn() -> Vec<ProcessusVu>) -> Option<Rattrapage> {
    let _v = verrou_notes();
    // SV7 (mineur de SV6) : seulement une note de CE serveur, à la clé sûre (une note retouchée n'en décide jamais).
    let e = en_cours(donnees).remove(cle).filter(|e| crate::serveurs::cle_sure(&e.cle) && e.cle == cle)?;
    let journal = |m: &str| crate::noyau::journaliser_dans(donnees, m);
    match prouver(lire, &e.appid, &e.programme, Path::new(&e.dossier), Path::new(&e.journal)) {
        Ok(_) => {
            let n = finaliser_sous_verrou(donnees, &e, &journal);
            journal(&format!("serveurs : installation {cle} → finie pendant l'attente, prouvée et notée ; installeur effacé ({n} fichier)"));
            Some(Rattrapage::Installe)
        }
        Err(raison) => {
            if tourne_peut_etre(&e, &releve()) {
                return Some(Rattrapage::Attente);
            }
            oublier_en_cours_sous_verrou(donnees, cle);
            let n = noter_restes_sous_verrou(donnees, cle, &[Path::new(&e.installeur), Path::new(&e.journal)]);
            journal(&format!("serveurs : installation {cle} → l'installeur s'est arrêté sans preuve ({raison}) : rien d'effacé, {n} fichier(s) gardé(s)"));
            Some(Rattrapage::Echec)
        }
    }
}

/// L'état complet de Minecraft Hikari pour la carte : une installation en cours dans cette session → `Installation` ;
/// sinon le rattrapage d'une installation lancée (l'installeur tourne encore → `Installation`) ; sinon la détection de
/// SV5, l'absence PROUVÉE par la clé (`prouver_absence`). Ne prend aucune garde.
pub(crate) fn etat_complet(
    donnees: &Path,
    cle: &str,
    p: &ProgrammeServeur,
    lire: &dyn Fn(&str, &str) -> Option<String>,
    existe: &dyn Fn(&str) -> Option<bool>,
    releve: &dyn Fn() -> Vec<ProcessusVu>,
) -> EtatHikari {
    if crate::partie::InstallationEnCours::occupee(donnees, crate::serveurs::id_partie_serveur(cle)) {
        return EtatHikari::Installation;
    }
    etat_sans_garde(donnees, cle, p, lire, existe, releve)
}

/// `etat_complet`, sans regarder la garde de l'installation (celle qui la tient l'appelle). SV7 : un rangement noté et
/// pas fini (`serveurs_rangement::rangement_en_cours`) tient l'état à « installation » (« ▶ Jouer » et « ⬇ Installer »
/// fermés), même après un redémarrage.
fn etat_sans_garde(
    donnees: &Path,
    cle: &str,
    p: &ProgrammeServeur,
    lire: &dyn Fn(&str, &str) -> Option<String>,
    existe: &dyn Fn(&str) -> Option<bool>,
    releve: &dyn Fn() -> Vec<ProcessusVu>,
) -> EtatHikari {
    if crate::serveurs_rangement::rangement_en_cours(donnees, cle) {
        return EtatHikari::Installation;
    }
    etat_hors_rangement(donnees, cle, p, lire, existe, releve)
}

/// `etat_sans_garde`, sans regarder la note du rangement (celui qui range l'appelle).
pub(crate) fn etat_hors_rangement(
    donnees: &Path,
    cle: &str,
    p: &ProgrammeServeur,
    lire: &dyn Fn(&str, &str) -> Option<String>,
    existe: &dyn Fn(&str) -> Option<bool>,
    releve: &dyn Fn() -> Vec<ProcessusVu>,
) -> EtatHikari {
    if rattraper(donnees, cle, lire, releve) == Some(Rattrapage::Attente) {
        return EtatHikari::Installation;
    }
    prouver_absence(detecter(p, lire, releve), p, existe)
}

/// Le refus d'installer selon l'état (`None` : absent PROUVÉ, l'installation est permise).
pub fn refus_d_etat(etat: &EtatHikari, nom: &str) -> Option<String> {
    match etat {
        EtatHikari::Absent => None,
        EtatHikari::Installation => Some(format!("{nom} s’installe déjà : attends la fin.")),
        EtatHikari::Pret(_) | EtatHikari::DejaOuvert(_) | EtatHikari::PrismSeul(_) => Some(format!("{nom} est déjà sur ce PC : Frogtend ne le réinstalle pas.")),
        EtatHikari::Abime => Some(format!("{nom} est abîmé sur ce PC : Frogtend ne sait pas encore le réinstaller.")),
        EtatHikari::Inconnu => Some(format!("Frogtend ne peut pas vérifier si {nom} est déjà sur ce PC : il ne l’installe pas.")),
    }
}

/// SV6 : un installeur plus récent que celui de l'installation NOTÉE (sha256 ou version différents ; jamais sur la seule
/// révision de la recette, ni sur `installeur_display_version`). Sans note, ou une note d'un autre dossier : version
/// inconnue, jamais dite « ancienne ».
pub fn nouvelle_version(notes: &BTreeMap<String, NoteInstallation>, cle: &str, dossier: &Path, p: &ProgrammeServeur) -> bool {
    let Some(n) = notes.get(cle) else { return false };
    if crate::boutiques::cle_chemin(Path::new(&n.dossier)) != crate::boutiques::cle_chemin(dossier) || p.sha256.is_empty() {
        return false;
    }
    !n.sha256.eq_ignore_ascii_case(&p.sha256) || n.version != p.version_installeur
}

// ───────────────────────────── Le cœur (Noyau) ─────────────────────────────

/// La fenêtre d'accord : ce qui sera téléchargé, où, et la place. `refus` : pourquoi rien ne se fera (dit dans une
/// fenêtre ; rien ne se télécharge). `dossier` et `sha256` reviennent avec le « oui » (`AccordHikari`).
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct PreparationHikari {
    pub nom: String,
    pub taille: u64,
    pub taille_installee: Option<u64>,
    pub taille_typique: Option<String>,
    /// Le dossier choisi par le cœur (montré à la personne, jamais au journal).
    pub dossier: String,
    /// L'empreinte de l'installeur annoncé.
    pub sha256: String,
    pub libre: Option<u64>,
    pub deja_recus: u64,
    pub refus: Option<String>,
}

/// Ce que la personne a ACCEPTÉ dans la fenêtre d'accord : le dossier et l'installeur (son empreinte). Si ce qui
/// s'installerait n'est plus cela, l'accord est à redemander.
#[derive(Clone, Debug, PartialEq, Default, Deserialize)]
pub struct AccordHikari {
    pub dossier: String,
    pub sha256: String,
}

/// SV7 (mineur de SV6) : ce qui s'installerait est-il encore ce que la personne a accepté ? Un autre installeur (empreinte)
/// → `nouvel_installeur` ; le même installeur dans un autre dossier → `accord_a_redemander` ; sinon `None`. Pur, testé.
pub fn issue_accord(dest: &Path, sha256: &str, dossier_accepte: &str, sha_accepte: &str) -> Option<&'static str> {
    if !sha256.eq_ignore_ascii_case(sha_accepte.trim()) {
        return Some("nouvel_installeur");
    }
    (crate::boutiques::cle_chemin(dest) != crate::boutiques::cle_chemin(Path::new(dossier_accepte.trim()))).then_some("accord_a_redemander")
}

/// Ce qu'une installation a donné : `installe`, `en_attente` (l'installeur tourne encore après 10 min), `nouvel_installeur`
/// (autre installeur que celui accepté), `accord_a_redemander` (le même installeur, mais un autre dossier : SV7, mineur
/// de SV6), `simule` (mode simulé).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct BilanHikari {
    pub issue: &'static str,
}

/// L'état de l'installation pour la carte.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct EtatInstallationHikari {
    pub en_cours: bool,
    pub nouvelle_version: bool,
    /// SV7 : l'installation est HORS des emplacements des jeux « Windows » et la recette sait la ranger (jamais le
    /// chemin). Toujours faux quand l'interrupteur `serveurs_rangement::RANGEMENT_OUVERT` est fermé.
    pub hors_frogtend: bool,
    /// SV7 : un rangement noté (en cours, interrompu, fini avec sa copie de sécurité).
    pub rangement: Option<crate::serveurs_rangement::VueRangement>,
}

/// L'heure en secondes (le nom du journal d'Inno de CET essai : jamais un ancien journal relu).
pub(crate) fn secondes() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Un mot pour le journal d'une erreur de téléchargement (jamais « Firehouse en panne » pour un fichier refusé ici).
fn mot_telechargement(e: &Erreur, efface: bool) -> &'static str {
    match e {
        Erreur::Serveur(_) if efface => "fichier refusé : plus gros que prévu ou compressé",
        Erreur::Conflit(_) => "conflit",
        e => crate::serveurs::mot_erreur(e),
    }
}

impl Noyau {
    /// L'état de Minecraft Hikari lu par le PC (`garde` : regarder aussi la garde de l'installation de cette session).
    pub(crate) async fn etat_par_le_pc<P: PcInno + Clone>(&self, cle: &str, p: &ProgrammeServeur, pc: &P, garde: bool) -> Resultat<EtatHikari> {
        self.etat_par_le_pc_ou_rangement(cle, p, pc, garde, false).await
    }

    /// `etat_par_le_pc` ; `dans_rangement` : la note du rangement de SV7 n'est pas regardée (celui qui range l'appelle).
    pub(crate) async fn etat_par_le_pc_ou_rangement<P: PcInno + Clone>(&self, cle: &str, p: &ProgrammeServeur, pc: &P, garde: bool, dans_rangement: bool) -> Resultat<EtatHikari> {
        let (donnees, cle, p, pc) = (self.dossier.clone(), cle.to_string(), p.clone(), pc.clone());
        tokio::task::spawn_blocking(move || {
            let lire = |c: &str, v: &str| pc.lire_hkcu(c, v);
            let existe = |c: &str| pc.cle_hkcu_existe(c);
            let releve = || pc.releve();
            if garde {
                etat_complet(&donnees, &cle, &p, &lire, &existe, &releve)
            } else if dans_rangement {
                etat_hors_rangement(&donnees, &cle, &p, &lire, &existe, &releve)
            } else {
                etat_sans_garde(&donnees, &cle, &p, &lire, &existe, &releve)
            }
        })
        .await
        .map_err(|_| Erreur::Disque("La lecture de Minecraft sur ce PC s’est arrêtée brutalement.".into()))
    }

    /// Le plan, hors du fil de l'interface.
    async fn plan(&self, cle: &str, p: &ProgrammeServeur, emplacements: &crate::jeux_pc::Emplacements) -> Resultat<Result<Plan, (&'static str, String)>> {
        let (e, c, p2) = (emplacements.clone(), cle.to_string(), p.clone());
        tokio::task::spawn_blocking(move || planifier(&c, &p2, &e)).await.map_err(|_| Erreur::Disque("La lecture du dossier des jeux s’est arrêtée brutalement.".into()))
    }

    /// SV6 : la fenêtre d'accord — ce qui sera téléchargé (taille exacte), le dossier choisi, la place ; ou le refus.
    /// Lecture seule (rien n'est téléchargé ni écrit).
    pub(crate) async fn serveur_preparer_minecraft<P: PcInno + Clone>(&self, profil: &str, cle: &str, emplacements: &crate::jeux_pc::Emplacements, pc: &P) -> Resultat<PreparationHikari> {
        let (srv, p) = self.programme_du_serveur(profil, cle).await?;
        let nom = nom_hikari(&srv.jeu_nom);
        let mut prep = PreparationHikari {
            nom: nom.clone(),
            taille: p.taille,
            taille_installee: p.taille_installee,
            taille_typique: p.taille_typique.clone(),
            sha256: p.sha256.clone(),
            ..Default::default()
        };
        let etat = self.etat_par_le_pc(cle, &p, pc, true).await?;
        if let Some(m) = refus_d_etat(&etat, &nom) {
            prep.refus = Some(m);
            return Ok(prep);
        }
        match self.plan(cle, &p, emplacements).await? {
            Ok(plan) => {
                prep.dossier = plan.dest.display().to_string();
                prep.libre = plan.libre;
                prep.deja_recus = plan.deja;
            }
            Err((_, m)) => prep.refus = Some(m),
        }
        Ok(prep)
    }

    /// SV6 : l'état de l'installation pour la carte — en cours ? un installeur plus récent que celui noté ? SV7 : hors
    /// de Frogtend (rangeable) ? un rangement noté ? (`ouvert` : l'interrupteur `RANGEMENT_OUVERT`, forcé dans les tests.)
    pub(crate) async fn serveur_installation_minecraft<P: PcInno + Clone>(&self, profil: &str, cle: &str, emplacements: &crate::jeux_pc::Emplacements, pc: &P, ouvert: bool) -> Resultat<EtatInstallationHikari> {
        let (_, p) = self.programme_du_serveur(profil, cle).await?;
        let etat = self.etat_par_le_pc(cle, &p, pc, true).await?;
        let nouvelle = match &etat {
            EtatHikari::Pret(d) | EtatHikari::DejaOuvert(d) | EtatHikari::PrismSeul(d) => nouvelle_version(&notes(&self.dossier), cle, d, &p),
            _ => false,
        };
        let (hors_frogtend, rangement) = self.rangement_pour_la_carte(cle, &p, &etat, emplacements, ouvert);
        Ok(EtatInstallationHikari { en_cours: etat == EtatHikari::Installation, nouvelle_version: nouvelle, hors_frogtend, rangement })
    }

    /// SV6 : INSTALLE Minecraft Hikari (après le « oui » de la personne à `accord` ; voir le module). `partie_menu` : une
    /// partie est suivie par le menu en jeu. `progres(étape, faits, total)` : « telechargement » (octets), puis
    /// « installation ». Une seule installation à la fois (`InstallationEnCours`) ; jamais de nouvel essai seul.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn serveur_installer_minecraft<P: PcInno + Clone>(
        &self,
        profil: &str,
        cle: &str,
        accord: &AccordHikari,
        emplacements: &crate::jeux_pc::Emplacements,
        pc: P,
        partie_menu: bool,
        progres: &(dyn Fn(&'static str, u64, u64) + Sync),
    ) -> Resultat<BilanHikari> {
        let (srv, p) = self.programme_du_serveur(profil, cle).await?;
        let nom = nom_hikari(&srv.jeu_nom);
        let id = crate::serveurs::id_partie_serveur(cle);
        let _seule = crate::partie::InstallationEnCours::prendre(&self.dossier, id).map_err(|_| Erreur::Refus(format!("{nom} s’installe déjà : attends la fin.")))?;
        if partie_menu || crate::serveurs_minecraft::partie_en_cours(&self.dossier).is_some() {
            return Err(Erreur::Refus(format!("Une partie est en cours : installe {nom} quand elle sera finie.")));
        }
        // 1. L'état : absent PROUVÉ seulement.
        let etat = self.etat_par_le_pc(cle, &p, &pc, false).await?;
        if let Some(m) = refus_d_etat(&etat, &nom) {
            self.journaliser(&format!("serveurs : installation {cle} → refusée (état {})", etat.mot()));
            return Err(Erreur::Refus(m));
        }
        let Some(appid) = p.appid_existant.clone().filter(|a| crate::serveurs::appid_guid_sur(a)) else { return Err(Erreur::Refus(PAS_PRISE.into())) };
        // 2. Le dossier et la place, AVANT tout téléchargement.
        let plan = self.plan(cle, &p, emplacements).await?.map_err(|(mot, m)| {
            self.journaliser(&format!("serveurs : installation {cle} → refusée ({mot})"));
            Erreur::Refus(m)
        })?;
        // L'accord vaut pour CE dossier et CET installeur ; sinon il est à redemander (rien ne se télécharge). SV7
        // (mineur de SV6) : un autre installeur → « nouvel_installeur » ; le même, mais un autre dossier →
        // « accord_a_redemander » (le dossier des jeux a changé depuis le « oui »).
        if let Some(issue) = issue_accord(&plan.dest, &p.sha256, &accord.dossier, &accord.sha256) {
            self.journaliser(&format!("serveurs : installation {cle} → ce qui s'installerait n'est plus ce qui a été accepté : accord à redemander ({issue})"));
            return Ok(BilanHikari { issue });
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(crate::serveurs::session_perimee());
        }
        if s.source.est_simulee() {
            return Ok(self.simuler_installation(cle, &p, progres).await);
        }
        self.journaliser(&format!("serveurs : installation {cle} → départ (installeur de {} octets, version {})", p.taille, p.version_installeur));
        if let Some(issue) = self.recevoir_installeur(&s, cle, &p, &plan, progres).await? {
            return Ok(BilanHikari { issue });
        }
        let r = self.lancer_installeur(&s, cle, &p, &nom, &appid, &plan, &pc, progres, false).await;
        // Le profil a changé pendant ces minutes : le travail est fait (la note est par PC), rien n'est dit.
        if r.is_ok() && s.est_perimee() {
            return Err(crate::serveurs::session_perimee());
        }
        r
    }

    /// SV6, 3-4 (repris par le rangement de SV7) : l'installeur REÇU et vérifié, dans `plan.exe` — `HEAD` (empreinte et
    /// taille de la recette), puis le téléchargement plafonné avec reprise. `Some(issue)` : un autre installeur est servi
    /// (la recette relue l'a gardé : l'accord est à redemander), rien de lancé.
    pub(crate) async fn recevoir_installeur(
        &self,
        s: &crate::noyau::Session,
        cle: &str,
        p: &ProgrammeServeur,
        plan: &Plan,
        progres: &(dyn Fn(&'static str, u64, u64) + Sync),
    ) -> Resultat<Option<&'static str>> {
        // 3. HEAD : l'installeur servi doit être celui de la recette (empreinte ET taille), sinon rien.
        let t = s.source.tete_installeur_serveur(cle).await.map_err(|e| self.erreur_installeur(cle, e))?;
        if t.statut == 403 {
            self.journaliser(&format!("serveurs : installation {cle} → HEAD refusé (droits)"));
            return Err(Erreur::Refus(MESSAGE_DROITS.into()));
        }
        if !(200..300).contains(&t.statut) {
            return Err(self.erreur_installeur(cle, crate::firehouse::erreur_du_statut(t.statut, &t.octets)));
        }
        if t.sha256.as_deref() != Some(p.sha256.as_str()) || t.taille != Some(p.taille) {
            self.journaliser(&format!("serveurs : installation {cle} → l'installeur servi n'est pas celui de la recette : rien de téléchargé"));
            // La recette est relue UNE fois : un nouvel installeur annoncé est gardé (l'accord sera redemandé).
            return match self.relire_recette(s, cle, p).await? {
                Some(_) => Ok(Some("nouvel_installeur")),
                None => Err(Erreur::Serveur(MESSAGE_AUTRE_INSTALLEUR.into())),
            };
        }
        // 4. Le téléchargement (un installeur déjà reçu, à sa taille exacte, est repris tel quel : son empreinte est revue
        //    juste avant de lancer). Reprise avec `If-Range: "<sha256>"` (un autre fichier repartirait de zéro).
        std::fs::create_dir_all(&plan.installeurs)?;
        if !a_la_taille(&plan.exe, p.taille) {
            progres("telechargement", plan.deja, p.taille);
            let route = route_installeur(cle);
            let suivi = |recus: u64, _: Option<u64>| progres("telechargement", recus.min(p.taille), p.taille);
            let etag = format!("\"{}\"", p.sha256);
            match s.source.telecharger_plafonne_si(&route, &plan.exe, None, &[], Some(p.taille), Some(&etag), &suivi).await {
                Ok(recus) if recus == p.taille && a_la_taille(&plan.exe, p.taille) => {}
                Ok(recus) => {
                    let _ = std::fs::remove_file(&plan.exe);
                    self.journaliser(&format!("serveurs : installation {cle} → {recus} octets reçus au lieu de {} : fichier effacé", p.taille));
                    return Err(Erreur::Serveur(MESSAGE_ABIME.into()));
                }
                Err(e) => return Err(self.erreur_telechargement(cle, &plan.exe, e)),
            }
        }
        progres("telechargement", p.taille, p.taille);
        Ok(None)
    }

    /// SV6, 5-7 (repris par le rangement de SV7) : lance l'installeur REÇU (`plan.exe`) vers `plan.dest`. L'état
    /// (absent PROUVÉ) et le dossier sont REVUS juste avant ; la note « en cours » est écrite ; puis, DANS LE MÊME fil
    /// bloquant (SV7, mineur de SV6 : rien ne peut changer le fichier entre les deux), l'empreinte est RECALCULÉE et
    /// l'installeur lancé seulement si elle est juste — fausse : le fichier est effacé, jamais lancé, la recette relue
    /// UNE fois. Puis la PREUVE. `dans_rangement` : la note du rangement de SV7 (qui tient l'état à « installation »)
    /// n'empêche pas cette installation-ci.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn lancer_installeur<P: PcInno + Clone>(
        &self,
        s: &crate::noyau::Session,
        cle: &str,
        p: &ProgrammeServeur,
        nom: &str,
        appid: &str,
        plan: &Plan,
        pc: &P,
        progres: &(dyn Fn(&'static str, u64, u64) + Sync),
        dans_rangement: bool,
    ) -> Resultat<BilanHikari> {
        // 5 bis. L'état et le dossier REVUS juste avant de lancer (une installation a pu apparaître pendant le
        //        téléchargement, ou le dossier se remplir) : un refus, et rien n'est lancé.
        let etat = self.etat_par_le_pc_ou_rangement(cle, p, pc, false, dans_rangement).await?;
        if let Some(m) = refus_d_etat(&etat, nom) {
            self.journaliser(&format!("serveurs : installation {cle} → refusée juste avant de lancer (état {})", etat.mot()));
            return Err(Erreur::Refus(m));
        }
        let (r, d, i) = (plan.racine.clone(), plan.dest.clone(), plan.installeurs.clone());
        tokio::task::spawn_blocking(move || controler_dossier(&r, &d, &i))
            .await
            .map_err(|_| Erreur::Disque("La lecture du dossier des jeux s’est arrêtée brutalement.".into()))?
            .map_err(|(mot, m)| {
                self.journaliser(&format!("serveurs : installation {cle} → refusée juste avant de lancer ({mot})"));
                Erreur::Refus(m)
            })?;
        // 6. La note « en cours », puis l'empreinte et l'installeur dans le même fil, jamais élevé par Frogtend.
        progres("installation", 0, 0);
        let journal_inno = plan.installeurs.join(format!("installation-{}.log", secondes()));
        let parametres = crate::gog_installeur::parametres_inno(&plan.dest, &journal_inno).map_err(|_| Erreur::Refus(MESSAGE_DOSSIER.into()))?;
        let note = EnCours {
            cle: cle.to_string(),
            emplacement: plan.racine.display().to_string(),
            dossier: plan.dest.display().to_string(),
            installeur: plan.exe.display().to_string(),
            journal: journal_inno.display().to_string(),
            sha256: p.sha256.clone(),
            taille: p.taille,
            version: p.version_installeur.clone(),
            appid: appid.to_string(),
            programme: p.programme.clone(),
            date: crate::noyau::maintenant(),
        };
        noter_en_cours(&self.dossier, &note)?;
        let (pc2, exe, params, travail, attendu) = (pc.clone(), plan.exe.clone(), parametres.clone(), plan.installeurs.clone(), p.sha256.clone());
        let lance = tokio::task::spawn_blocking(move || match crate::sauvegarde::empreinte(&exe) {
            Ok(sha) if sha.eq_ignore_ascii_case(&attendu) => Some(pc2.executer(&exe, &params, &travail, DELAI_INSTALLEUR)),
            _ => None,
        })
        .await;
        let issue = match lance {
            Ok(Some(issue)) => issue,
            // 5. L'empreinte fausse (ou illisible) : effacé, jamais lancé, la recette relue UNE fois.
            Ok(None) => {
                {
                    let _v = verrou_notes();
                    oublier_en_cours_sous_verrou(&self.dossier, cle);
                }
                let _ = std::fs::remove_file(&plan.exe);
                self.journaliser(&format!("serveurs : installation {cle} → empreinte fausse : fichier effacé, jamais lancé"));
                return match self.relire_recette(s, cle, p).await? {
                    Some(_) => Ok(BilanHikari { issue: "nouvel_installeur" }),
                    None => {
                        self.journaliser(&format!("serveurs : installation {cle} → même installeur : fichier abîmé chez Firehouse, arrêt"));
                        Err(Erreur::Serveur(MESSAGE_ABIME.into()))
                    }
                };
            }
            // Le fil d'attente a cédé : l'installeur tourne peut-être, `rattraper` tranchera (jamais oublié).
            Err(_) => IssueExecution::Delai,
        };
        if !matches!(issue, IssueExecution::Admin | IssueExecution::Impossible(_)) {
            self.journaliser(&format!("serveurs : installation {cle} → installeur lancé (sans droits administrateur)"));
        }
        // Les fichiers laissés par un échec : notés (SV7), jamais effacés.
        let garder_restes = || {
            let _v = verrou_notes();
            oublier_en_cours_sous_verrou(&self.dossier, cle);
            noter_restes_sous_verrou(&self.dossier, cle, &[&plan.exe, &journal_inno])
        };
        match issue {
            IssueExecution::Admin => {
                let n = garder_restes();
                self.journaliser(&format!("serveurs : installation {cle} → refusée : l'installeur demande les droits administrateur (740), jamais élevé ; {n} fichier(s) gardé(s)"));
                Err(Erreur::Refus(MESSAGE_ADMIN.into()))
            }
            IssueExecution::Impossible(m) => {
                let n = garder_restes();
                self.journaliser(&format!("serveurs : installation {cle} → installeur pas lancé ({m}) ; rien d'effacé, {n} fichier(s) gardé(s)"));
                Err(Erreur::Serveur(message_demarrage(nom)))
            }
            IssueExecution::Delai => {
                self.journaliser(&format!("serveurs : installation {cle} → toujours en cours après {} min (ou fin illisible) : vérifiée plus tard", DELAI_INSTALLEUR.as_secs() / 60));
                Ok(BilanHikari { issue: "en_attente" })
            }
            IssueExecution::Code(c) => {
                let lire = |k: &str, v: &str| pc.lire_hkcu(k, v);
                match prouver(&lire, appid, &p.programme, &plan.dest, &journal_inno) {
                    Ok(_) => {
                        let journal = |m: &str| self.journaliser(m);
                        let n = {
                            let _v = verrou_notes();
                            finaliser_sous_verrou(&self.dossier, &note, &journal)
                        };
                        self.journaliser(&format!("serveurs : installation {cle} → installée et prouvée (code {c}) ; installeur effacé ({n} fichier)"));
                        Ok(BilanHikari { issue: "installe" })
                    }
                    Err(raison) => {
                        let n = garder_restes();
                        self.journaliser(&format!(
                            "serveurs : installation {cle} → échec : code {c} ({}), {raison} ; rien d'effacé, {n} fichier(s) gardé(s)",
                            crate::gog_installeur::sens_code_inno(c)
                        ));
                        Err(Erreur::Serveur(message_inacheve(nom)))
                    }
                }
            }
        }
    }

    /// Mode simulé : la progression est jouée, RIEN n'est téléchargé ni écrit (ni fichier, ni registre, ni note).
    async fn simuler_installation(&self, cle: &str, p: &ProgrammeServeur, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> BilanHikari {
        for i in 0..=10u64 {
            progres("telechargement", p.taille / 10 * i, p.taille);
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
        progres("installation", 0, 0);
        tokio::time::sleep(Duration::from_millis(600)).await;
        self.journaliser(&format!("serveurs : installation {cle} → mode simulé : rien de téléchargé ni d'installé"));
        BilanHikari { issue: "simule" }
    }

    /// Une erreur du HEAD (ou de sa réponse) : dite sans réessayer ; 404 dit « serveur », jamais « jeu ».
    pub(crate) fn erreur_installeur(&self, cle: &str, e: Erreur) -> Erreur {
        self.journaliser(&format!("serveurs : installation {cle} → HEAD refusé ({})", crate::serveurs::mot_erreur(&e)));
        match e {
            Erreur::Introuvable(_) => Erreur::Introuvable(MESSAGE_INTROUVABLE.into()),
            Erreur::Reseau(_) => Erreur::Reseau(MESSAGE_RESEAU.into()),
            e => e,
        }
    }

    /// Une erreur du téléchargement : une coupure garde le `.part` (⬇ Installer reprendra) ; un fichier refusé et effacé
    /// (plus gros que prévu, compressé) est « abîmé » ; 401, 404, 409 dits sans réessayer.
    fn erreur_telechargement(&self, cle: &str, exe: &Path, e: Erreur) -> Erreur {
        let efface = !exe.exists() && !exe.with_extension("part").exists();
        self.journaliser(&format!("serveurs : installation {cle} → téléchargement arrêté ({})", mot_telechargement(&e, efface)));
        match e {
            Erreur::Introuvable(_) => Erreur::Introuvable(MESSAGE_INTROUVABLE.into()),
            Erreur::Reseau(_) => Erreur::Reseau(MESSAGE_RESEAU.into()),
            Erreur::Serveur(_) if efface => Erreur::Serveur(MESSAGE_ABIME.into()),
            e => e,
        }
    }

    /// La recette relue UNE fois (empreinte fausse, ou HEAD différent) : un autre installeur servi → gardé dans la liste
    /// et les recettes de CE profil (le prochain « ⬇ Installer » le prendra, l'accord est à redemander) : `Some`. Le
    /// même installeur (ou une recette sans installeur) : `None`. 401 et coupure remontent tels quels ; jamais de boucle.
    async fn relire_recette(&self, s: &crate::noyau::Session, cle: &str, p: &ProgrammeServeur) -> Resultat<Option<ProgrammeServeur>> {
        let o = match s.source.recette_serveur(cle).await {
            Ok(o) => o,
            Err(e @ Erreur::JetonRefuse(_)) => return Err(e),
            Err(Erreur::Reseau(_)) => return Err(Erreur::Reseau(MESSAGE_RESEAU.into())),
            Err(e) => {
                self.journaliser(&format!("serveurs : installation {cle} → recette non relue ({})", crate::serveurs::mot_erreur(&e)));
                return Ok(None);
            }
        };
        match crate::serveurs::lire_recette(&o, cle) {
            crate::serveurs::RecetteLue::Programme(p2) if !p2.sha256.is_empty() && !p2.sha256.eq_ignore_ascii_case(&p.sha256) => {
                self.journaliser(&format!("serveurs : installation {cle} → un autre installeur est servi : gardé, accord à redemander"));
                if !s.est_perimee() {
                    crate::serveurs::garder_programme_relu(s, cle, p2.clone());
                }
                Ok(Some(p2))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use crate::jeux_pc::{EmplacementPropose, Emplacements};
    use crate::noyau::Connexion;
    use httpmock::prelude::*;
    use httpmock::Method::HEAD;
    use httpmock::Mock;
    use serde_json::{json, Value};
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    const APPID: &str = "{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}";
    const ROUTE: &str = "/api/jeux/v1/serveurs/minecraft-hikari/installeur";

    // ───────────── Le FAUX PC : il pose lui-même son journal, son programme et sa valeur de registre ─────────────

    #[derive(Default)]
    struct FauxIn {
        /// clé → InstallLocation.
        registre: Mutex<BTreeMap<String, String>>,
        /// Les clés qui existent (même sans valeur).
        cles: Mutex<BTreeSet<String>>,
        /// Le registre ne répond pas (`cle_hkcu_existe` → None).
        muet: AtomicBool,
        issues: Mutex<Vec<IssueExecution>>,
        lances: Mutex<Vec<(PathBuf, String, PathBuf)>>,
        /// L'installeur « pose » l'installation quand il rend un code.
        pose: AtomicBool,
        /// Son journal dit « Installation process succeeded ».
        journal_reussi: AtomicBool,
        /// Il note un AUTRE dossier au registre.
        autre_dossier: Mutex<Option<String>>,
        releve: Mutex<Vec<ProcessusVu>>,
        /// B1 : la clé `_is1` APPARAÎT (installée ailleurs, pendant le téléchargement) après ce nombre de lectures de
        /// son existence (0 : jamais).
        cle_apres: std::sync::atomic::AtomicUsize,
        lectures_cle: std::sync::atomic::AtomicUsize,
        /// B1 : un fichier apparaît dans ce dossier (rempli pendant le téléchargement) à la 2e lecture de la clé.
        remplir_au_2e: Mutex<Option<PathBuf>>,
    }

    #[derive(Clone, Default)]
    struct FauxPc(Arc<FauxIn>);

    impl FauxPc {
        /// Un PC où l'installeur réussit (pose tout, journal « succeeded »), avec ces issues dans l'ordre.
        fn reussi(issues: Vec<IssueExecution>) -> Self {
            let pc = FauxPc::default();
            pc.0.pose.store(true, Ordering::SeqCst);
            pc.0.journal_reussi.store(true, Ordering::SeqCst);
            *pc.0.issues.lock().unwrap() = issues;
            pc
        }

        /// Ce que fait un vrai Hikari-Setup.exe : le programme, l'instance, le journal, la valeur de registre.
        fn poser(&self, dir: &str, log: &str) {
            let d = Path::new(dir);
            std::fs::create_dir_all(d.join("instances").join("Hikari")).unwrap();
            std::fs::write(d.join("prismlauncher.exe"), b"MZ").unwrap();
            let texte = if self.0.journal_reussi.load(Ordering::SeqCst) { "Log opened.\nInstallation process succeeded.\nLog closed.\n" } else { "Log opened.\nFatal error.\n" };
            std::fs::write(log, texte).unwrap();
            let valeur = self.0.autre_dossier.lock().unwrap().clone().unwrap_or_else(|| format!("{dir}\\"));
            let cle = cle_desinstallation(APPID);
            self.0.registre.lock().unwrap().insert(cle.clone(), valeur);
            self.0.cles.lock().unwrap().insert(cle);
        }

        fn lances(&self) -> Vec<(PathBuf, String, PathBuf)> {
            self.0.lances.lock().unwrap().clone()
        }
    }

    /// `/DIR="…"` et `/LOG="…"` d'une ligne de paramètres.
    fn dir_et_journal(parametres: &str) -> (String, String) {
        let valeur = |nom: &str| parametres.split(&format!("{nom}=\"")).nth(1).and_then(|r| r.split('"').next()).unwrap().to_string();
        (valeur("/DIR"), valeur("/LOG"))
    }

    impl PcInno for FauxPc {
        fn executer(&self, exe: &Path, parametres: &str, travail: &Path, _delai: Duration) -> IssueExecution {
            self.0.lances.lock().unwrap().push((exe.to_path_buf(), parametres.to_string(), travail.to_path_buf()));
            let issue = {
                let mut l = self.0.issues.lock().unwrap();
                if l.is_empty() {
                    IssueExecution::Code(0)
                } else {
                    l.remove(0)
                }
            };
            if matches!(issue, IssueExecution::Code(_)) && self.0.pose.load(Ordering::SeqCst) {
                let (dir, log) = dir_et_journal(parametres);
                self.poser(&dir, &log);
            }
            issue
        }
        fn lire_hkcu(&self, cle: &str, valeur: &str) -> Option<String> {
            (valeur == VALEUR_EXISTANT).then(|| self.0.registre.lock().unwrap().get(cle).cloned()).flatten()
        }
        fn cle_hkcu_existe(&self, cle: &str) -> Option<bool> {
            let n = self.0.lectures_cle.fetch_add(1, Ordering::SeqCst) + 1;
            let apres = self.0.cle_apres.load(Ordering::SeqCst);
            if apres > 0 && n > apres {
                self.0.cles.lock().unwrap().insert(cle.to_string());
            }
            if n == 2 {
                if let Some(d) = self.0.remplir_au_2e.lock().unwrap().clone() {
                    std::fs::create_dir_all(&d).unwrap();
                    std::fs::write(d.join("monde.dat"), b"x").unwrap();
                }
            }
            (!self.0.muet.load(Ordering::SeqCst)).then(|| self.0.cles.lock().unwrap().contains(cle))
        }
        fn releve(&self) -> Vec<ProcessusVu> {
            self.0.releve.lock().unwrap().clone()
        }
    }

    // ───────────── Outils ─────────────

    fn octets(n: usize, graine: u8) -> Vec<u8> {
        (0..n).map(|i| (i as u32).wrapping_mul(2654435761).wrapping_add(graine as u32).to_le_bytes()[1]).collect()
    }

    fn sha(o: &[u8]) -> String {
        Sha256::digest(o).iter().map(|x| format!("{x:02x}")).collect()
    }

    /// La recette RÉELLE de Minecraft (relevé recopié), son installeur remplacé par celui du test (empreinte, taille).
    fn recette(sha256: &str, taille: usize) -> String {
        let mut v: Value = serde_json::from_str(crate::serveurs::RECETTE_SIMULEE_MINECRAFT).unwrap();
        v["actions"][0]["sha256"] = json!(sha256);
        v["actions"][0]["taille"] = json!(taille);
        v.to_string()
    }

    /// Un Noyau relié à un faux Firehouse : la liste simulée (Minecraft allumé) et `recette` pour Minecraft. Rend aussi
    /// la simulation de la recette (pour la remplacer pendant un test).
    async fn noyau<'a>(d: &Path, m: &'a MockServer, recette: &str) -> (Noyau, String, Mock<'a>) {
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(crate::serveurs::REPONSE_SIMULEE);
        });
        let r = recette.to_string();
        let client = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
            t.status(200).body(r);
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        let n = Noyau::nouveau(d, Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, Some("jeton-test")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        n.serveurs().await.unwrap();
        (n, id, client)
    }

    /// Une requête SANS `Range` (un téléchargement depuis le début).
    fn sans_range(r: &HttpMockRequest) -> bool {
        !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("range")))
    }

    /// Firehouse sert cet installeur : HEAD (en-têtes réels du besoin 69) et GET entier.
    fn servir<'a>(m: &'a MockServer, sha256: &str, taille: usize, corps: &[u8]) -> (Mock<'a>, Mock<'a>) {
        let s = sha256.to_string();
        let tete = m.mock(|w, t| {
            // Le HEAD demande `identity` (la taille annoncée est celle du fichier, jamais compressé).
            w.method(HEAD).path(ROUTE).header("authorization", "Bearer jeton-test").header("accept-encoding", "identity");
            t.status(200)
                .header("ETag", format!("\"{s}\""))
                .header("X-Sha256", s.clone())
                .header("content-length", taille.to_string())
                .header("Accept-Ranges", "bytes")
                .header("Content-Type", "application/vnd.microsoft.portable-executable");
        });
        let c = corps.to_vec();
        let get = m.mock(|w, t| {
            w.method(GET).path(ROUTE).header("authorization", "Bearer jeton-test").matches(sans_range);
            t.status(200).header("Content-Type", "application/vnd.microsoft.portable-executable").body(c);
        });
        (tete, get)
    }

    /// Un emplacement des jeux PC (un dossier temporaire au nom avec des espaces).
    fn emplacement(d: &Path) -> (PathBuf, Emplacements) {
        let racine = d.join("Mes Jeux PC");
        std::fs::create_dir_all(&racine).unwrap();
        (racine.clone(), Emplacements { defaut: vec![racine.display().to_string()], ..Default::default() })
    }

    type Etapes = Mutex<Vec<(&'static str, u64, u64)>>;

    /// Le « oui » de la personne à ce que la fenêtre d'accord annonce : le dossier choisi par le cœur pour cet
    /// emplacement, et l'empreinte de l'installeur de la liste vue par ce profil.
    async fn accord_vu(n: &Noyau, emp: &Emplacements) -> AccordHikari {
        let session = n.session().await.unwrap().dossier.clone();
        let p = n.liste_vue(&session).into_iter().find(|x| x.cle == "minecraft-hikari").and_then(|x| x.programme).unwrap_or_default();
        let racine = PathBuf::from(emp.pour("Windows").first().cloned().unwrap_or_default());
        AccordHikari { dossier: destination(&racine, if p.dossier.is_empty() { "serveurs/minecraft-hikari" } else { &p.dossier }).display().to_string(), sha256: p.sha256 }
    }

    /// Installer, avec l'accord donné à ce qui est annoncé.
    async fn installer(n: &Noyau, profil: &str, emp: &Emplacements, pc: FauxPc, partie: bool, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<BilanHikari> {
        let accord = accord_vu(n, emp).await;
        n.serveur_installer_minecraft(profil, "minecraft-hikari", &accord, emp, pc, partie, progres).await
    }

    /// L'état lu par la carte, par le FAUX PC (registre, existence de la clé, processus).
    async fn etat_par(n: &Noyau, profil: &str, pc: &FauxPc) -> EtatHikari {
        let (a, b, c) = (pc.clone(), pc.clone(), pc.clone());
        n.serveur_etat_minecraft(profil, "minecraft-hikari", move |k: &str, v: &str| a.lire_hkcu(k, v), move |k: &str| b.cle_hkcu_existe(k), move || c.releve()).await.unwrap()
    }

    fn journal(d: &Path) -> String {
        std::fs::read_to_string(d.join("journal.txt")).unwrap_or_default()
    }

    /// Le journal de l'installation : la clé, des mots, des nombres — jamais un chemin, le compte, l'adresse, le contenu
    /// du journal d'Inno (la liste interdite de `serveurs_minecraft`, et plus).
    fn journal_propre(j: &str, racine: &Path) {
        let mut interdits = vec!["Hikari no Sekai", "prismlauncher", "mc1.", "25565", "--launch", "InstallLocation", "temp-tests", "\\", "Mes Jeux", "Installation process", "Log opened", ".exe"];
        let r = racine.display().to_string();
        interdits.push(&r);
        let compte = std::env::var("USERNAME").unwrap_or_default();
        for l in j.lines().filter(|l| l.contains("serveurs : installation")) {
            for x in &interdits {
                assert!(!l.contains(x), "« {x} » au journal : {l}");
            }
            if compte.len() > 2 {
                assert!(!l.contains(&compte), "le nom du compte au journal : {l}");
            }
        }
    }

    // ───────────── Fonctions pures ─────────────

    #[test]
    fn les_noms_la_route_et_les_dossiers() {
        assert_eq!(nom_installeur("db323859e7c8b059a0123271de9b3fbc17bce922b6498a7b2616c9db2fa1ad4c"), "db323859e7c8b059.exe");
        assert_eq!(route_installeur("minecraft-hikari"), "/serveurs/minecraft-hikari/installeur");
        assert_eq!(format!("{}{}", crate::firehouse::PREFIXE, route_installeur("minecraft-hikari")), ROUTE);
        assert_eq!(destination(Path::new(r"D:\Jeux"), "serveurs/minecraft-hikari"), Path::new(r"D:\Jeux\serveurs\minecraft-hikari"));
        assert_eq!(dossier_installeurs(Path::new(r"D:\Jeux"), "minecraft-hikari"), Path::new(r"D:\Jeux\Installeurs Frogtend\serveurs\minecraft-hikari"));
        assert_eq!(nom_hikari("Minecraft"), "Minecraft Hikari");
        assert_eq!(nom_hikari(" "), "Minecraft Hikari");
    }

    /// 740 : un refus, JAMAIS une nouvelle tentative élevée ; un autre code : son numéro seul (jamais le texte).
    #[test]
    fn un_refus_740_est_un_refus_et_l_attente_ne_tue_jamais() {
        assert_eq!(issue_du_lancement(&std::io::Error::from_raw_os_error(740)), IssueExecution::Admin);
        assert_eq!(issue_du_lancement(&std::io::Error::from_raw_os_error(2)), IssueExecution::Impossible("code 2".into()));
        assert_eq!(issue_du_lancement(&std::io::Error::other("C:\\Users\\x")), IssueExecution::Impossible("erreur sans code".into()));
        let mut n = 0;
        assert_eq!(attendre_fin(|| { n += 1; if n < 3 { Some(None) } else { Some(Some(0xC000_041D)) } }, Duration::from_secs(5), Duration::from_millis(1)), IssueExecution::Code(0xC000_041D));
        assert_eq!(attendre_fin(|| Some(None), Duration::from_millis(20), Duration::from_millis(2)), IssueExecution::Delai, "le délai passé : rendu, sans rien tuer");
        // Une fin illisible (`try_wait` en erreur) : l'installeur tourne peut-être, comme un délai (jamais oublié).
        assert_eq!(attendre_fin(|| None, Duration::from_secs(1), Duration::from_millis(1)), IssueExecution::Delai);
    }

    /// Les paramètres bruts EXACTS (un dossier à espaces), et chaque argument dans la liste blanche de la recette.
    #[test]
    fn les_parametres_bruts_sont_exacts_et_dans_la_liste_blanche() {
        let dest = Path::new(r"D:\Mes Jeux PC\serveurs\minecraft-hikari");
        let log = Path::new(r"D:\Mes Jeux PC\Installeurs Frogtend\serveurs\minecraft-hikari\installation-1.log");
        let p = crate::gog_installeur::parametres_inno(dest, log).unwrap();
        assert_eq!(
            p,
            r#"/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCANCEL /DIR="D:\Mes Jeux PC\serveurs\minecraft-hikari" /LOG="D:\Mes Jeux PC\Installeurs Frogtend\serveurs\minecraft-hikari\installation-1.log""#
        );
        let avant = p.split(" /DIR=").next().unwrap();
        assert!(crate::serveurs::arguments_silencieux_surs(avant), "{avant}");
        // Un « \ » final retiré (il neutraliserait le guillemet), un « " » refusé.
        assert!(crate::gog_installeur::parametres_inno(Path::new(r"D:\Jeux\x\"), log).unwrap().contains(r#"/DIR="D:\Jeux\x" "#));
        assert!(crate::gog_installeur::parametres_inno(Path::new("D:\\Je\"ux"), log).is_err());
    }

    /// Le code de ce module ne prend JAMAIS les droits administrateur ni un shell (hors commentaires et tests).
    #[test]
    fn le_code_ne_passe_jamais_par_runas_ni_par_un_shell() {
        let source = include_str!("serveurs_installation.rs");
        let code: String = source.split("#[cfg(test)]").next().unwrap().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        for interdit in ["runas", "ShellExecute", "powershell", "\"cmd\"", "executer_et_attendre", ".kill(", "executer_eleve", "/C "] {
            assert!(!code.contains(interdit), "« {interdit} » dans le code de l'installation");
        }
        assert!(code.contains(".raw_arg(parametres)"));
    }

    #[test]
    fn l_emplacement_d_une_reprise_passe_avant_celui_qui_a_le_plus_de_place() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("A"), d.path().join("B"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(dossier_installeurs(&b, "minecraft-hikari")).unwrap();
        let e = |p: &Path, libre: Option<u64>, assez: bool| EmplacementPropose { chemin: p.display().to_string(), libre, assez };
        let l = vec![e(&d.path().join("absent"), None, false), e(&a, Some(10), true), e(&b, Some(1), false)];
        assert_eq!(choisir_emplacement(&l, "minecraft-hikari").unwrap().chemin, b.display().to_string(), "l'installeur déjà reçu");
        assert_eq!(choisir_emplacement(&l, "autre").unwrap().chemin, a.display().to_string(), "le premier qui a assez de place");
        let l = vec![e(&a, Some(1), false), e(&b, Some(1), false)];
        assert_eq!(choisir_emplacement(&l, "autre").unwrap().chemin, a.display().to_string(), "sinon le premier qui existe");
        assert!(choisir_emplacement(&[e(&d.path().join("absent"), None, false)], "x").is_none());
    }

    #[test]
    fn le_dossier_est_controle_avant_tout_telechargement() {
        let d = tempfile::tempdir().unwrap();
        let (racine, _) = emplacement(d.path());
        let dest = destination(&racine, "serveurs/minecraft-hikari");
        let inst = dossier_installeurs(&racine, "minecraft-hikari");
        assert_eq!(controler_dossier(&racine, &dest, &inst), Ok(()), "absent : permis");
        std::fs::create_dir_all(&dest).unwrap();
        assert_eq!(controler_dossier(&racine, &dest, &inst), Ok(()), "vide : permis");
        std::fs::write(dest.join("x.txt"), b"x").unwrap();
        let (mot, message) = controler_dossier(&racine, &dest, &inst).unwrap_err();
        assert_eq!(mot, "dossier pas vide");
        assert!(message.contains("n’est pas vide"), "{message}");
        std::fs::remove_file(dest.join("x.txt")).unwrap();
        std::fs::remove_dir(&dest).unwrap();
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(&dest, b"un fichier").unwrap();
        assert_eq!(controler_dossier(&racine, &dest, &inst).unwrap_err().0, "dossier pas vide", "un fichier à sa place");
        std::fs::remove_file(&dest).unwrap();
        // Un lecteur absent (ni fixe ni présent), un chemin relatif, un partage, un guillemet.
        let absente = ('D'..='Z').rev().find(|l| !Path::new(&format!("{l}:\\")).exists()).expect("une lettre libre");
        let ailleurs = PathBuf::from(format!(r"{absente}:\Jeux"));
        assert_eq!(controler_dossier(&ailleurs, &ailleurs.join("serveurs").join("x"), &ailleurs.join("i")).unwrap_err().0, "lecteur pas fixe");
        for mauvais in [r"Jeux\serveurs", r"\\serveur\partage\serveurs", "D:\\a\"b\\serveurs", r"D:serveurs"] {
            assert_eq!(controler_dossier(&racine, Path::new(mauvais), &inst).unwrap_err().0, "chemin refusé", "{mauvais}");
        }
        // « . » et « .. » après la racine : refusés (même s'ils retombent quelque part de permis).
        for mauvais in [r"D:\Jeux\..\serveurs\minecraft-hikari", r"D:\Jeux\.\serveurs"] {
            assert_eq!(controler_dossier(&racine, Path::new(mauvais), &inst).unwrap_err().0, "chemin refusé", "{mauvais}");
        }
        assert_eq!(controler_dossier(&racine, &dest, Path::new(r"D:\Jeux\..\Installeurs Frogtend")).unwrap_err().0, "chemin refusé");
        // Un dossier d'installation qui EST un dossier système (le dossier de l'utilisateur, Windows) : refusé.
        if let Some(u) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
            assert_eq!(controler_dossier(&u, &u, &u.join("i")).unwrap_err().0, "dossier système");
        }
        if let Some(w) = std::env::var_os("SystemRoot").map(PathBuf::from) {
            assert_eq!(controler_dossier(&w, &w.join("serveurs"), &w.join("i")).unwrap_err().0, "dossier système");
        }
        // L'emplacement peut être la RACINE d'un disque : seules les règles du dossier d'installation comptent (lecture
        // seule : ces dossiers n'existent pas et ne sont jamais créés ici).
        let lettre = d.path().to_string_lossy().chars().next().unwrap();
        let disque = PathBuf::from(format!("{lettre}:\\"));
        let dest = disque.join("frogtend-essai-sv6-jamais-cree").join("minecraft-hikari");
        assert!(!dest.exists());
        assert_eq!(controler_dossier(&disque, &dest, &disque.join("frogtend-essai-sv6-jamais-cree-i")), Ok(()));
    }

    /// Une JONCTION (sans droits administrateur, `cmd /C mklink /J` dans un dossier temporaire) sur l'emplacement, ou
    /// à la place du dossier des installeurs : refusée.
    #[cfg(windows)]
    #[test]
    fn une_jonction_sur_l_emplacement_ou_les_installeurs_est_refusee() {
        let jonction = |lien: &Path, cible: &Path| {
            crate::lancement::outil_sans_fenetre("cmd").args(["/C", "mklink", "/J"]).arg(lien).arg(cible).output().is_ok_and(|o| o.status.success())
        };
        let d = tempfile::tempdir().unwrap();
        let vrai = d.path().join("vrai");
        std::fs::create_dir_all(&vrai).unwrap();
        let lien = d.path().join("Jeux par jonction");
        assert!(jonction(&lien, &vrai), "jonction impossible ici");
        let dest = destination(&lien, "serveurs/minecraft-hikari");
        assert_eq!(controler_dossier(&lien, &dest, &dossier_installeurs(&lien, "minecraft-hikari")).unwrap_err().0, "lien ou jonction");
        std::fs::remove_dir(&lien).unwrap();
        // Le dossier des installeurs est une jonction (vers ailleurs) : refusé aussi.
        let (racine, _) = emplacement(d.path());
        let ailleurs = d.path().join("ailleurs");
        std::fs::create_dir_all(&ailleurs).unwrap();
        assert!(jonction(&racine.join(DOSSIER_INSTALLEURS), &ailleurs));
        let dest = destination(&racine, "serveurs/minecraft-hikari");
        assert_eq!(controler_dossier(&racine, &dest, &dossier_installeurs(&racine, "minecraft-hikari")).unwrap_err().0, "lien ou jonction");
        std::fs::remove_dir(racine.join(DOSSIER_INSTALLEURS)).unwrap();
        assert!(ailleurs.is_dir(), "la cible d'une jonction n'est jamais touchée");
    }

    fn programme(sha256: &str, taille: u64) -> ProgrammeServeur {
        ProgrammeServeur {
            programme: "prismlauncher.exe".into(),
            appid_existant: Some(APPID.into()),
            version_installeur: "20261202-1840".into(),
            sha256: sha256.into(),
            taille,
            arguments_silencieux: "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART".into(),
            dossier: "serveurs/minecraft-hikari".into(),
            argument_dossier: crate::serveurs::ARGUMENT_DOSSIER.into(),
            ..Default::default()
        }
    }

    /// La place : l'installeur + la taille installée si elle est servie (besoin 69) ; sinon rien ne bloque.
    #[test]
    fn la_place_compte_la_taille_installee_si_elle_est_servie() {
        let d = tempfile::tempdir().unwrap();
        let (racine, emp) = emplacement(d.path());
        let p = programme(&"ab".repeat(32), 1000);
        let plan = planifier("minecraft-hikari", &p, &emp).unwrap();
        assert_eq!(plan.dest, racine.join("serveurs").join("minecraft-hikari"));
        assert_eq!(plan.exe, dossier_installeurs(&racine, "minecraft-hikari").join("abababababababab.exe"));
        assert!(plan.libre.is_some());
        let enorme = ProgrammeServeur { taille_installee: Some(u64::MAX / 4), ..p.clone() };
        let (mot, m) = planifier("minecraft-hikari", &enorme, &emp).unwrap_err();
        assert_eq!(mot, "pas assez de place");
        assert!(m.starts_with("Pas assez de place sur le disque"), "{m}");
        // Une recette lue par le lecteur 2 (sans installeur) : jamais installée.
        assert_eq!(planifier("minecraft-hikari", &ProgrammeServeur { sha256: String::new(), ..p.clone() }, &emp).unwrap_err().0, "recette sans installeur");
        assert_eq!(planifier("minecraft-hikari", &p, &Emplacements::default()).unwrap_err().0, "aucun emplacement");
    }

    #[test]
    fn une_nouvelle_version_se_dit_sur_l_empreinte_ou_la_version_jamais_sur_la_revision() {
        let p = programme(&"ab".repeat(32), 1000);
        let dossier = Path::new(r"D:\Jeux\serveurs\minecraft-hikari");
        let note = |sha: &str, version: &str, dossier: &str| {
            BTreeMap::from([(
                "minecraft-hikari".to_string(),
                NoteInstallation { cle: "minecraft-hikari".into(), version: version.into(), sha256: sha.into(), taille: 1000, date: "x".into(), version_frogtend: "0".into(), dossier: dossier.into() },
            )])
        };
        assert!(!nouvelle_version(&BTreeMap::new(), "minecraft-hikari", dossier, &p), "sans note : version inconnue, jamais « ancienne »");
        assert!(!nouvelle_version(&note(&"AB".repeat(32), "20261202-1840", r"d:/jeux/serveurs/minecraft-hikari/"), "minecraft-hikari", dossier, &p), "même installeur");
        assert!(nouvelle_version(&note(&"cd".repeat(32), "20261202-1840", r"D:\Jeux\serveurs\minecraft-hikari"), "minecraft-hikari", dossier, &p));
        assert!(nouvelle_version(&note(&"ab".repeat(32), "20261124-1737", r"D:\Jeux\serveurs\minecraft-hikari"), "minecraft-hikari", dossier, &p));
        assert!(!nouvelle_version(&note(&"cd".repeat(32), "x", r"E:\Ailleurs"), "minecraft-hikari", dossier, &p), "la note d'une autre installation");
    }

    // ───────────── De bout en bout : Firehouse simulé, faux PC ─────────────

    #[tokio::test]
    async fn installer_de_bout_en_bout_prouve_note_par_pc_et_efface_l_installeur() {
        let m = MockServer::start_async().await;
        let corps = octets(300_000, 1);
        let s = sha(&corps);
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
        let (tete, get) = servir(&m, &s, corps.len(), &corps);
        let (racine, emp) = emplacement(d.path());
        let pc = FauxPc::reussi(vec![]);
        // L'état : absent PROUVÉ (clé lue et introuvable) ; la fenêtre d'accord dit la taille et le dossier.
        let lire = { let pc = pc.clone(); move |c: &str, v: &str| pc.lire_hkcu(c, v) };
        let existe = { let pc = pc.clone(); move |c: &str| pc.cle_hkcu_existe(c) };
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", lire.clone(), existe.clone(), Vec::new).await.unwrap(), EtatHikari::Absent);
        let prep = n.serveur_preparer_minecraft(&profil, "minecraft-hikari", &emp, &pc).await.unwrap();
        let dest = racine.join("serveurs").join("minecraft-hikari");
        assert_eq!((prep.nom.as_str(), prep.taille, prep.refus.as_deref(), prep.dossier.as_str()), ("Minecraft Hikari", 300_000, None, dest.display().to_string().as_str()));
        assert_eq!(prep.taille_typique.as_deref(), Some("≈ 1,9 Go"));
        assert_eq!(tete.hits() + get.hits(), 0, "la préparation ne télécharge rien");
        // Le « oui » : téléchargement, installeur non élevé, preuve.
        let etapes: Etapes = Mutex::new(vec![]);
        let progres = |e: &'static str, f: u64, t: u64| etapes.lock().unwrap().push((e, f, t));
        let b = installer(&n, &profil, &emp,pc.clone(), false, &progres).await.unwrap();
        assert_eq!(b.issue, "installe");
        tete.assert_hits(1);
        get.assert_hits(1);
        let installeurs = dossier_installeurs(&racine, "minecraft-hikari");
        let lances = pc.lances();
        assert_eq!(lances.len(), 1);
        let (exe, params, travail) = &lances[0];
        assert_eq!(exe, &installeurs.join(nom_installeur(&s)));
        assert_eq!(travail, &installeurs, "dossier de travail : celui des installeurs");
        let (_, log) = dir_et_journal(params);
        assert_eq!(params, &format!("/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCANCEL /DIR=\"{}\" /LOG=\"{log}\"", dest.display()));
        // La note PAR PC (données de Frogtend), jamais dans le dossier du profil ; jamais l'adresse du pack.
        let notes = notes(&donnees);
        let note = &notes["minecraft-hikari"];
        assert_eq!((note.version.as_str(), note.sha256.as_str(), note.taille), ("20261202-1840", s.as_str(), 300_000));
        assert_eq!((note.version_frogtend.as_str(), note.dossier.as_str()), (env!("CARGO_PKG_VERSION"), dest.display().to_string().as_str()));
        let dossier_profil = n.session().await.unwrap().dossier.clone();
        assert!(!dossier_profil.join(FICHIER_INSTALLATIONS).exists(), "jamais par profil");
        let texte_note = std::fs::read_to_string(donnees.join(FICHIER_INSTALLATIONS)).unwrap();
        assert!(!texte_note.contains("packwiz") && !texte_note.contains("mc1."), "{texte_note}");
        // Le journal d'Inno gardé dans les données ; l'installeur effacé, ses dossiers vides retirés ; plus de note « en cours ».
        assert!(std::fs::read_to_string(donnees.join(DOSSIER_JOURNAUX).join("minecraft-hikari-installation.log")).unwrap().contains("succeeded"));
        assert!(!racine.join(DOSSIER_INSTALLEURS).exists(), "installeur effacé, dossiers vides retirés");
        assert!(en_cours(&donnees).is_empty());
        // Progression : le téléchargement compté jusqu'à la taille, puis l'installation.
        let e = etapes.lock().unwrap().clone();
        assert!(e.contains(&("telechargement", 300_000, 300_000)), "{e:?}");
        assert_eq!(e.last(), Some(&("installation", 0, 0)));
        // L'état est maintenant prêt (lu par le faux registre), et aucune nouvelle version n'est dite.
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", lire.clone(), existe.clone(), Vec::new).await.unwrap(), EtatHikari::Pret(dest.clone()));
        assert_eq!(n.serveur_installation_minecraft(&profil, "minecraft-hikari", &Emplacements::default(), &pc, false).await.unwrap(), EtatInstallationHikari { en_cours: false, nouvelle_version: false, hors_frogtend: false, rangement: None });
        // Un 2e « Installer » : refusé (déjà sur ce PC), rien de relancé ni de téléchargé.
        assert!(matches!(installer(&n, &profil, &emp,pc.clone(), false, &progres).await, Err(Erreur::Refus(m)) if m.contains("déjà sur ce PC")));
        assert_eq!(pc.lances().len(), 1);
        tete.assert_hits(1);
        // Un installeur plus récent servi (empreinte différente) : dit comme une information.
        let mut l = n.liste_vue(&dossier_profil);
        for x in &mut l {
            if let Some(p) = &mut x.programme {
                p.sha256 = "cd".repeat(32);
            }
        }
        crate::serveurs::poser_liste_pour_test(&dossier_profil, l);
        assert!(n.serveur_installation_minecraft(&profil, "minecraft-hikari", &Emplacements::default(), &pc, false).await.unwrap().nouvelle_version);
        let j = journal(&donnees);
        assert!(j.contains("serveurs : installation minecraft-hikari → installée et prouvée (code 0)"), "{j}");
        journal_propre(&j, &racine);
    }

    /// Reprise : un `.part` déjà reçu repart par `Range` (206) ; un `.part` d'un AUTRE installeur n'est jamais repris ni
    /// touché.
    #[tokio::test]
    async fn la_reprise_suit_le_part_de_cet_installeur_seulement() {
        let m = MockServer::start_async().await;
        let corps = octets(200_000, 2);
        let s = sha(&corps);
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
        let (tete, entier) = servir(&m, &s, corps.len(), &corps);
        let reste = corps[120_000..].to_vec();
        let partiel = m.mock(|w, t| {
            // La reprise porte `If-Range: "<sha256>"` (l'ETag réel de Firehouse, guillemets compris).
            w.method(GET).path(ROUTE).header("range", "bytes=120000-").header("if-range", format!("\"{s}\""));
            t.status(206).header("content-range", format!("bytes 120000-{}/{}", corps.len() - 1, corps.len())).body(reste);
        });
        let (racine, emp) = emplacement(d.path());
        let inst = dossier_installeurs(&racine, "minecraft-hikari");
        std::fs::create_dir_all(&inst).unwrap();
        std::fs::write(inst.join(nom_installeur(&s)).with_extension("part"), &corps[..120_000]).unwrap();
        let autre = inst.join("0000000000000000.part");
        std::fs::write(&autre, b"un autre installeur").unwrap();
        let pc = FauxPc::reussi(vec![]);
        let b = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await.unwrap();
        assert_eq!(b.issue, "installe");
        tete.assert_hits(1);
        partiel.assert_hits(1);
        entier.assert_hits(0);
        assert_eq!(std::fs::read(&autre).unwrap(), b"un autre installeur", "jamais repris ni effacé");
        assert!(!inst.join(nom_installeur(&s)).exists(), "le seul installeur noté effacé");
    }

    /// `If-Range` : Firehouse a changé le fichier (ETag périmé) et répond 200 avec le fichier ENTIER pendant une
    /// reprise : le `.part` repart de zéro (jamais un morceau ajouté au bout d'un autre fichier).
    #[tokio::test]
    async fn un_200_pendant_une_reprise_repart_de_zero() {
        let m = MockServer::start_async().await;
        let corps = octets(150_000, 13);
        let s = sha(&corps);
        let d = tempfile::tempdir().unwrap();
        let (n, profil, _) = noyau(&d.path().join("donnees"), &m, &recette(&s, corps.len())).await;
        let (_, entier) = servir(&m, &s, corps.len(), &corps);
        let c = corps.clone();
        let reprise = m.mock(|w, t| {
            w.method(GET).path(ROUTE).header("range", "bytes=50000-").header("if-range", format!("\"{s}\""));
            t.status(200).body(c);
        });
        let (racine, emp) = emplacement(d.path());
        let inst = dossier_installeurs(&racine, "minecraft-hikari");
        std::fs::create_dir_all(&inst).unwrap();
        // Un `.part` d'un ancien fichier (50 000 octets qui ne sont pas le début de celui-ci).
        std::fs::write(inst.join(nom_installeur(&s)).with_extension("part"), octets(50_000, 99)).unwrap();
        let pc = FauxPc::reussi(vec![]);
        let b = installer(&n, &profil, &emp, pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await.unwrap();
        assert_eq!(b.issue, "installe", "le fichier entier reçu, son empreinte juste");
        reprise.assert_hits(1);
        entier.assert_hits(0);
        assert_eq!(pc.lances().len(), 1);
    }

    /// Un sha256 faux : le fichier effacé, JAMAIS lancé, la recette relue UNE fois — même installeur : « abîmé » ; un
    /// autre installeur servi : l'accord est à redemander. Jamais de boucle.
    #[tokio::test]
    async fn une_empreinte_fausse_efface_relit_une_fois_et_ne_lance_rien() {
        for autre_servi in [false, true] {
            let m = MockServer::start_async().await;
            let vrai = octets(100_000, 3);
            let s = sha(&vrai);
            let faux = octets(100_000, 4);
            let d = tempfile::tempdir().unwrap();
            let donnees = d.path().join("donnees");
            let (n, profil, mut client) = noyau(&donnees, &m, &recette(&s, vrai.len())).await;
            let (tete, get) = servir(&m, &s, vrai.len(), &faux);
            let relue = if autre_servi {
                client.delete();
                let r = recette(&"ee".repeat(32), vrai.len());
                m.mock(|w, t| {
                    w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
                    t.status(200).body(r);
                })
            } else {
                client
            };
            let avant = relue.hits();
            let (racine, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![]);
            let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            let session = n.session().await.unwrap().dossier.clone();
            let sha_vu = || n.liste_vue(&session).into_iter().find(|x| x.cle == "minecraft-hikari").and_then(|x| x.programme).unwrap().sha256;
            if autre_servi {
                assert_eq!(r.unwrap().issue, "nouvel_installeur");
                // La recette relue est GARDÉE : le prochain « ⬇ Installer » prend le nouvel installeur (jamais de boucle).
                assert_eq!(sha_vu(), "ee".repeat(32));
                assert_eq!(accord_vu(&n, &emp).await.sha256, "ee".repeat(32));
            } else {
                assert_eq!(r.unwrap_err(), Erreur::Serveur(MESSAGE_ABIME.into()));
                assert_eq!(sha_vu(), s);
            }
            assert_eq!(relue.hits() - avant, 1, "relue UNE fois");
            tete.assert_hits(1);
            get.assert_hits(1);
            assert!(pc.lances().is_empty(), "jamais lancé");
            let inst = dossier_installeurs(&racine, "minecraft-hikari");
            assert!(!inst.join(nom_installeur(&s)).exists() && !inst.join(nom_installeur(&s)).with_extension("part").exists(), "rien de gardé");
            assert!(notes(&donnees).is_empty() && en_cours(&donnees).is_empty());
            journal_propre(&journal(&donnees), &racine);
        }
    }

    /// La relecture après une empreinte fausse n'avale pas les erreurs : 401 et coupure remontent telles quelles.
    #[tokio::test]
    async fn la_relecture_fait_remonter_le_401_et_la_coupure() {
        for code in [401u16, 0] {
            let m = MockServer::start_async().await;
            let vrai = octets(20_000, 14);
            let s = sha(&vrai);
            let d = tempfile::tempdir().unwrap();
            let (n, profil, mut client) = noyau(&d.path().join("donnees"), &m, &recette(&s, vrai.len())).await;
            servir(&m, &s, vrai.len(), &octets(20_000, 15));
            client.delete();
            m.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
                // 0 : une réponse qui coupe la connexion (un délai bien plus long que celui du client n'est pas utile ici :
                // une réponse invalide suffit à faire échouer le réseau).
                if code == 0 {
                    t.status(200).header("content-length", "100").body("x");
                } else {
                    t.status(code);
                }
            });
            let (_, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![]);
            let r = installer(&n, &profil, &emp, pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            match (code, r) {
                (401, Err(Erreur::JetonRefuse(_))) => {}
                (0, Err(Erreur::Reseau(m))) => assert_eq!(m, MESSAGE_RESEAU),
                (c, autre) => panic!("{c} : {autre:?}"),
            }
            assert!(pc.lances().is_empty());
        }
    }

    /// Le sha256 RECALCULÉ juste avant de lancer : un installeur déjà là, à la bonne taille mais abîmé, n'est jamais
    /// lancé (et rien n'est retéléchargé en boucle).
    #[tokio::test]
    async fn un_installeur_abime_sur_le_disque_n_est_jamais_lance() {
        let m = MockServer::start_async().await;
        let vrai = octets(50_000, 5);
        let s = sha(&vrai);
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &recette(&s, vrai.len())).await;
        let (tete, get) = servir(&m, &s, vrai.len(), &vrai);
        let (racine, emp) = emplacement(d.path());
        let inst = dossier_installeurs(&racine, "minecraft-hikari");
        std::fs::create_dir_all(&inst).unwrap();
        std::fs::write(inst.join(nom_installeur(&s)), octets(50_000, 6)).unwrap();
        let pc = FauxPc::reussi(vec![]);
        let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
        assert_eq!(r.unwrap_err(), Erreur::Serveur(MESSAGE_ABIME.into()));
        tete.assert_hits(1);
        get.assert_hits(0);
        assert!(pc.lances().is_empty(), "jamais lancé");
        assert!(!inst.join(nom_installeur(&s)).exists(), "effacé");
    }

    /// HEAD : une autre empreinte ou une autre taille que la recette → rien ne se télécharge ; un fichier plus gros que
    /// la taille → refusé et effacé.
    #[tokio::test]
    async fn le_head_et_le_plafond_protegent_le_disque() {
        let corps = octets(40_000, 7);
        let s = sha(&corps);
        for (tete_sha, tete_taille) in [("aa".repeat(32), corps.len()), (s.clone(), corps.len() + 1)] {
            let m = MockServer::start_async().await;
            let d = tempfile::tempdir().unwrap();
            let (n, profil, _) = noyau(&d.path().join("donnees"), &m, &recette(&s, corps.len())).await;
            let (tete, get) = servir(&m, &tete_sha, tete_taille, &corps);
            let (racine, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![]);
            let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            assert_eq!(r.unwrap_err(), Erreur::Serveur(MESSAGE_AUTRE_INSTALLEUR.into()));
            tete.assert_hits(1);
            get.assert_hits(0);
            assert!(!racine.join(DOSSIER_INSTALLEURS).exists(), "rien de créé");
            assert!(pc.lances().is_empty());
        }
        // Plus gros que la taille (le HEAD disait vrai, le GET envoie plus) : effacé, jamais lancé.
        let m = MockServer::start_async().await;
        let d = tempfile::tempdir().unwrap();
        let (n, profil, _) = noyau(&d.path().join("donnees"), &m, &recette(&s, corps.len())).await;
        let mut gros = corps.clone();
        gros.extend_from_slice(&[0u8; 5000]);
        let (_, get) = servir(&m, &s, corps.len(), &gros);
        let (racine, emp) = emplacement(d.path());
        let pc = FauxPc::reussi(vec![]);
        let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
        assert_eq!(r.unwrap_err(), Erreur::Serveur(MESSAGE_ABIME.into()));
        get.assert_hits(1);
        let inst = dossier_installeurs(&racine, "minecraft-hikari");
        assert!(!inst.join(nom_installeur(&s)).exists() && !inst.join(nom_installeur(&s)).with_extension("part").exists());
        assert!(pc.lances().is_empty());
    }

    /// 401, 404 (texte « serveur », jamais « jeu »), 409 : dits une fois, jamais réessayés ; une coupure garde le `.part`.
    #[tokio::test]
    async fn les_refus_de_firehouse_sont_dits_sans_boucle() {
        let corps = octets(30_000, 8);
        let s = sha(&corps);
        for code in [401u16, 404, 409, 403] {
            let m = MockServer::start_async().await;
            let d = tempfile::tempdir().unwrap();
            let (n, profil, _) = noyau(&d.path().join("donnees"), &m, &recette(&s, corps.len())).await;
            let tete = m.mock(|w, t| {
                w.method(HEAD).path(ROUTE);
                t.status(code);
            });
            let (_, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![]);
            let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            match (code, r) {
                (401, Err(Erreur::JetonRefuse(_))) | (409, Err(Erreur::Conflit(_))) => {}
                (403, Err(Erreur::Refus(m))) => assert_eq!(m, MESSAGE_DROITS),
                (404, Err(Erreur::Introuvable(m))) => assert!(m.contains("serveur") && !m.contains("jeu"), "{m}"),
                (c, autre) => panic!("{c} : {autre:?}"),
            }
            tete.assert_hits(1);
            assert!(pc.lances().is_empty());
        }
        // Le GET refusé (404, 409) après un HEAD juste : dit une fois.
        for code in [404u16, 409] {
            let m = MockServer::start_async().await;
            let d = tempfile::tempdir().unwrap();
            let (n, profil, _) = noyau(&d.path().join("donnees"), &m, &recette(&s, corps.len())).await;
            let tete = m.mock(|w, t| {
                w.method(HEAD).path(ROUTE);
                t.status(200).header("X-Sha256", s.clone()).header("content-length", corps.len().to_string());
            });
            m.mock(|w, t| {
                w.method(GET).path(ROUTE);
                t.status(code).json_body(json!({"ok": false, "detail": "x"}));
            });
            let (_, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![]);
            let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            assert!(matches!((code, &r), (404, Err(Erreur::Introuvable(_))) | (409, Err(Erreur::Conflit(_)))), "{code} : {r:?}");
            tete.assert_hits(1);
        }
        // Firehouse injoignable (un port fermé) : « La connexion a été coupée ».
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(&d.path().join("donnees"), Box::new(CoffreMemoire::default())).unwrap();
        let profil = n.creer_profil("Seb", None, Some("jeton-test")).unwrap().id;
        n.ouvrir(&profil, None, &Connexion { adresse: "http://127.0.0.1:9".into(), simule: false }).await.unwrap();
        let crate::serveurs::RecetteLue::Programme(p) = crate::serveurs::lire_recette(recette(&s, corps.len()).as_bytes(), "minecraft-hikari") else { panic!("recette") };
        let mut l = crate::serveurs::lire_reponse(crate::serveurs::REPONSE_SIMULEE.as_bytes()).unwrap();
        for x in &mut l {
            if x.cle == "minecraft-hikari" {
                x.programme = Some(p.clone());
            }
        }
        crate::serveurs::poser_liste_pour_test(&n.session().await.unwrap().dossier, l);
        let (_, emp) = emplacement(d.path());
        let r = installer(&n, &profil, &emp,FauxPc::reussi(vec![]), false, &|_: &'static str, _: u64, _: u64| {}).await;
        assert_eq!(r.unwrap_err(), Erreur::Reseau(MESSAGE_RESEAU.into()));
    }

    /// L'exécution : 740 → refus (jamais élevé, jamais relancé) ; code 0 sans « succeeded » → échec ; code ≠ 0 mais les
    /// trois preuves → installé ; InstallLocation ≠ → échec. Sans preuve : rien d'effacé, aucune note.
    #[tokio::test]
    async fn l_installation_se_juge_sur_les_preuves_jamais_sur_le_code() {
        let corps = octets(20_000, 9);
        let s = sha(&corps);
        let pas_demarre = || Err(Erreur::Serveur(message_demarrage("Minecraft Hikari")));
        let inacheve = || Err(Erreur::Serveur(message_inacheve("Minecraft Hikari")));
        // (cas, faux PC, issue attendue, fichiers gardés dans la note « restes » : l'installeur, et son journal s'il existe)
        let cas: Vec<(&str, FauxPc, Result<&str, Erreur>, usize)> = vec![
            ("740", FauxPc::reussi(vec![IssueExecution::Admin]), Err(Erreur::Refus(MESSAGE_ADMIN.into())), 1),
            ("impossible", FauxPc::reussi(vec![IssueExecution::Impossible("code 2".into())]), pas_demarre(), 1),
            ("code 0 sans succeeded", { let p = FauxPc::reussi(vec![]); p.0.journal_reussi.store(false, Ordering::SeqCst); p }, inacheve(), 2),
            ("code 0 sans rien posé", { let p = FauxPc::reussi(vec![]); p.0.pose.store(false, Ordering::SeqCst); p }, inacheve(), 1),
            ("code 4 et les trois preuves", FauxPc::reussi(vec![IssueExecution::Code(4)]), Ok("installe"), 0),
            ("InstallLocation autre", { let p = FauxPc::reussi(vec![]); *p.0.autre_dossier.lock().unwrap() = Some("AUTRE".into()); p }, inacheve(), 2),
        ];
        assert_eq!(
            message_inacheve("Minecraft Hikari"),
            "L’installeur de Minecraft Hikari s’est arrêté sans finir. Frogtend n’a rien effacé ; une installation incomplète peut être restée : elle sera réparée avec la future réinstallation."
        );
        assert_eq!(message_demarrage("Minecraft Hikari"), "L’installeur de Minecraft Hikari n’a pas pu démarrer : rien n’a été installé. Réessaie ; si ça recommence, demande à un adulte.");
        for (nom, pc, attendu, gardes) in cas {
            let m = MockServer::start_async().await;
            let d = tempfile::tempdir().unwrap();
            // Le registre nomme une AUTRE installation, complète et valable : seule la comparaison au dossier choisi
            // la refuse.
            if pc.0.autre_dossier.lock().unwrap().is_some() {
                let autre = d.path().join("Autre Hikari");
                std::fs::create_dir_all(autre.join("instances").join("Hikari")).unwrap();
                std::fs::write(autre.join("prismlauncher.exe"), b"MZ").unwrap();
                *pc.0.autre_dossier.lock().unwrap() = Some(format!("{}\\", autre.display()));
            }
            let donnees = d.path().join("donnees");
            let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
            servir(&m, &s, corps.len(), &corps);
            let (racine, emp) = emplacement(d.path());
            let r = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            assert_eq!(r.map(|b| b.issue), attendu, "{nom}");
            assert_eq!(pc.lances().len(), 1, "{nom} : lancé UNE fois, jamais relancé (ni élevé)");
            let exe = dossier_installeurs(&racine, "minecraft-hikari").join(nom_installeur(&s));
            if attendu.is_ok() {
                assert!(!exe.exists() && notes(&donnees).contains_key("minecraft-hikari"), "{nom}");
            } else {
                assert!(exe.is_file(), "{nom} : installeur gardé (rien ne s'efface sans preuve)");
                assert!(notes(&donnees).is_empty() && en_cours(&donnees).is_empty(), "{nom} : aucune note");
                // Les restes notés pour SV7, et leur NOMBRE au journal.
                let r = restes(&donnees);
                assert_eq!(r.get("minecraft-hikari").map_or(0, |x| x.fichiers.len()), gardes, "{nom}");
                assert!(journal(&donnees).contains(&format!("{gardes} fichier(s) gardé(s)")), "{nom}");
            }
            journal_propre(&journal(&donnees), &racine);
        }
    }

    /// Le délai : l'installeur n'est PAS tué ; une note « en cours » ; la carte dit « installation » tant qu'il tourne,
    /// puis le relevé suivant rattrape (preuve exigée) — ou oublie la note s'il s'est arrêté sans preuve (rien d'effacé).
    #[tokio::test]
    async fn apres_le_delai_l_installation_est_rattrapee_au_releve_suivant() {
        for finit_bien in [true, false] {
            let corps = octets(20_000, 10);
            let s = sha(&corps);
            let m = MockServer::start_async().await;
            let d = tempfile::tempdir().unwrap();
            let donnees = d.path().join("donnees");
            let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
            servir(&m, &s, corps.len(), &corps);
            let (racine, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![IssueExecution::Delai]);
            let b = installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await.unwrap();
            assert_eq!(b.issue, "en_attente");
            let note = en_cours(&donnees).remove("minecraft-hikari").expect("note « en cours »");
            let exe = PathBuf::from(&note.installeur);
            assert!(exe.is_file());
            // L'installeur tourne encore : « installation » ; « ▶ Jouer » et un 2e « Installer » refusés.
            *pc.0.releve.lock().unwrap() = vec![ProcessusVu { pid: 77, parent: None, depart: 1, nom: "x.exe".into(), programme: Some(exe.clone()) }];
            assert_eq!(etat_par(&n, &profil, &pc).await, EtatHikari::Installation);
            assert!(n.serveur_installation_minecraft(&profil, "minecraft-hikari", &Emplacements::default(), &pc, false).await.unwrap().en_cours);
            assert!(matches!(installer(&n, &profil, &emp,pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await, Err(Erreur::Refus(m)) if m.contains("s’installe déjà")));
            assert!(installation_en_cours(&donnees, "minecraft-hikari"));
            assert_eq!(pc.lances().len(), 1);
            // Un relevé illisible (vide), ou l'installeur vu par son NOM sans chemin lisible : il tourne peut-être, on
            // attend (jamais « arrêté » sans l'avoir vu).
            pc.0.releve.lock().unwrap().clear();
            assert_eq!(etat_par(&n, &profil, &pc).await, EtatHikari::Installation, "relevé vide");
            let nom_exe = exe.file_name().unwrap().to_string_lossy().to_string();
            *pc.0.releve.lock().unwrap() = vec![ProcessusVu { pid: 78, parent: None, depart: 1, nom: nom_exe.to_uppercase(), programme: None }];
            assert_eq!(etat_par(&n, &profil, &pc).await, EtatHikari::Installation, "vu par son nom");
            assert!(!en_cours(&donnees).is_empty());
            // Il finit (ou s'arrête), puis le relevé suivant (d'autres programmes tournent, pas lui).
            pc.0.journal_reussi.store(finit_bien, Ordering::SeqCst);
            if finit_bien {
                pc.poser(&note.dossier, &note.journal);
            }
            *pc.0.releve.lock().unwrap() = vec![ProcessusVu { pid: 5, parent: None, depart: 1, nom: "explorer.exe".into(), programme: Some(PathBuf::from(r"C:\Windows\explorer.exe")) }];
            let apres = etat_par(&n, &profil, &pc).await;
            assert!(en_cours(&donnees).is_empty(), "note « en cours » oubliée");
            if finit_bien {
                assert_eq!(apres, EtatHikari::Pret(racine.join("serveurs").join("minecraft-hikari")));
                assert!(notes(&donnees).contains_key("minecraft-hikari") && !exe.exists());
            } else {
                assert_eq!(apres, EtatHikari::Absent, "rien n'est installé : « ⬇ Installer » revient");
                assert!(notes(&donnees).is_empty() && exe.is_file(), "rien d'effacé sans preuve");
                assert_eq!(restes(&donnees)["minecraft-hikari"].fichiers.len(), 1, "l'installeur noté pour SV7");
            }
            journal_propre(&journal(&donnees), &racine);
        }
    }

    /// Jamais d'installation hors de l'absence PROUVÉE : prêt, abîmé, déjà ouvert, registre muet, AppId non servi,
    /// une partie en cours, un dossier pas vide — rien de téléchargé, rien de lancé.
    #[tokio::test]
    async fn aucune_installation_hors_de_l_absence_prouvee() {
        let corps = octets(10_000, 11);
        let s = sha(&corps);
        let m = MockServer::start_async().await;
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
        let (tete, get) = servir(&m, &s, corps.len(), &corps);
        let (racine, emp) = emplacement(d.path());
        let rien = |_: &'static str, _: u64, _: u64| {};
        let essayer = |pc: FauxPc, partie: bool| {
            let (n, profil, emp) = (&n, profil.clone(), emp.clone());
            async move { installer(&n, &profil, &emp,pc, partie, &rien).await }
        };
        // Prêt (une installation existante, ailleurs).
        let existante = d.path().join("Existante");
        let pret = FauxPc::reussi(vec![]);
        pret.poser(&existante.display().to_string(), &d.path().join("x.log").display().to_string());
        assert!(matches!(essayer(pret.clone(), false).await, Err(Erreur::Refus(m)) if m.contains("déjà sur ce PC")));
        // Déjà ouvert (un Java de l'installation).
        *pret.0.releve.lock().unwrap() = vec![ProcessusVu { pid: 9, parent: None, depart: 1, nom: "javaw.exe".into(), programme: Some(existante.join("java").join("javaw.exe")) }];
        assert!(matches!(essayer(pret.clone(), false).await, Err(Erreur::Refus(m)) if m.contains("déjà sur ce PC")));
        // Abîmé : la clé existe, sans dossier.
        let abime = FauxPc::reussi(vec![]);
        abime.0.cles.lock().unwrap().insert(cle_desinstallation(APPID));
        assert!(matches!(essayer(abime.clone(), false).await, Err(Erreur::Refus(m)) if m.contains("abîmé")));
        // Le registre ne répond pas : inconnu.
        let muet = FauxPc::reussi(vec![]);
        muet.0.muet.store(true, Ordering::SeqCst);
        assert!(matches!(essayer(muet.clone(), false).await, Err(Erreur::Refus(m)) if m.contains("ne peut pas vérifier")));
        // Une partie en cours (suivie par le menu en jeu).
        let libre = FauxPc::reussi(vec![]);
        assert!(matches!(essayer(libre.clone(), true).await, Err(Erreur::Refus(m)) if m.contains("partie est en cours")));
        // Un dossier d'installation pas vide.
        std::fs::create_dir_all(racine.join("serveurs").join("minecraft-hikari")).unwrap();
        std::fs::write(racine.join("serveurs").join("minecraft-hikari").join("monde.dat"), b"x").unwrap();
        assert!(matches!(essayer(libre.clone(), false).await, Err(Erreur::Refus(m)) if m.contains("n’est pas vide")));
        assert_eq!(std::fs::read(racine.join("serveurs").join("minecraft-hikari").join("monde.dat")).unwrap(), b"x", "jamais touché");
        for pc in [&pret, &abime, &muet, &libre] {
            assert!(pc.lances().is_empty());
        }
        assert_eq!(tete.hits() + get.hits(), 0, "rien de demandé à Firehouse");
        // La fenêtre d'accord dit le même refus (rien ne se télécharge).
        assert!(n.serveur_preparer_minecraft(&profil, "minecraft-hikari", &emp, &pret).await.unwrap().refus.unwrap().contains("déjà sur ce PC"));
        // AppId non servi : inconnu, jamais installé.
        let session = n.session().await.unwrap().dossier.clone();
        let mut l = n.liste_vue(&session);
        for x in &mut l {
            if let Some(p) = &mut x.programme {
                p.appid_existant = None;
            }
        }
        crate::serveurs::poser_liste_pour_test(&session, l);
        assert!(matches!(essayer(libre.clone(), false).await, Err(Erreur::Refus(m)) if m.contains("ne peut pas vérifier")));
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", |_: &str, _: &str| None, |_: &str| Some(false), Vec::new).await.unwrap(), EtatHikari::Inconnu);
        assert!(libre.lances().is_empty());
        journal_propre(&journal(&donnees), &racine);
    }

    /// Une partie de Minecraft en cours (SV5) : l'installation est refusée ; et pendant une installation, « ▶ Jouer »
    /// est refusé.
    #[tokio::test]
    async fn partie_et_installation_ne_se_croisent_jamais() {
        let corps = octets(10_000, 12);
        let s = sha(&corps);
        let m = MockServer::start_async().await;
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
        let (_, emp) = emplacement(d.path());
        // Pendant une installation (la garde prise) : jouer refusé, l'état dit « installation ».
        let garde = crate::partie::InstallationEnCours::prendre(&donnees, crate::serveurs::id_partie_serveur("minecraft-hikari")).unwrap();
        let jouer = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, |_: &str, _: &str| None, Vec::new, |_: &crate::installation::Lanceur| -> Resultat<u32> { panic!("jamais lancé") }).await;
        assert!(matches!(jouer, Err(Erreur::Refus(m)) if m.contains("s’installe")));
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", |_: &str, _: &str| None, |_: &str| Some(false), Vec::new).await.unwrap(), EtatHikari::Installation);
        assert!(matches!(installer(&n, &profil, &emp,FauxPc::reussi(vec![]), false, &|_: &'static str, _: u64, _: u64| {}).await, Err(Erreur::Refus(m)) if m.contains("s’installe déjà")));
        drop(garde);
        // Une partie de Minecraft en cours : refusée.
        let installee = d.path().join("Hikari");
        let pc = FauxPc::reussi(vec![]);
        pc.poser(&installee.display().to_string(), &d.path().join("x.log").display().to_string());
        let valeur = format!("{}\\", installee.display());
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, move |_: &str, _: &str| Some(valeur.clone()), Vec::new, |_: &crate::installation::Lanceur| Ok(4_000_000_100)).await.unwrap();
        let libre = FauxPc::reussi(vec![]);
        assert!(matches!(installer(&n, &profil, &emp,libre.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await, Err(Erreur::Refus(m)) if m.contains("partie est en cours")));
        assert!(libre.lances().is_empty());
        // La partie finie (suivi simulé : rien ne tourne) : tout est rendu.
        n.mener_partie_minecraft(&partie, || std::future::ready(Ok((false, false))), Duration::from_millis(1), || 0, |_: &crate::serveurs_minecraft::FinMinecraft| {}).await;
        assert!(crate::serveurs_minecraft::partie_en_cours(&donnees).is_none());
    }

    /// B1 : juste avant de lancer, l'état et le dossier sont REVUS — une installation Hikari apparue pendant le
    /// téléchargement (clé `_is1` posée), ou le dossier rempli entre-temps : refus, rien n'est lancé.
    #[tokio::test]
    async fn l_etat_et_le_dossier_sont_revus_juste_avant_de_lancer() {
        let corps = octets(20_000, 16);
        let s = sha(&corps);
        for cas in ["clé apparue", "dossier rempli"] {
            let m = MockServer::start_async().await;
            let d = tempfile::tempdir().unwrap();
            let donnees = d.path().join("donnees");
            let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
            let (tete, get) = servir(&m, &s, corps.len(), &corps);
            let (racine, emp) = emplacement(d.path());
            let pc = FauxPc::reussi(vec![]);
            if cas == "clé apparue" {
                pc.0.cle_apres.store(1, Ordering::SeqCst);
            } else {
                *pc.0.remplir_au_2e.lock().unwrap() = Some(racine.join("serveurs").join("minecraft-hikari"));
            }
            let r = installer(&n, &profil, &emp, pc.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
            match (cas, &r) {
                ("clé apparue", Err(Erreur::Refus(m))) => assert!(m.contains("abîmé"), "{m}"),
                ("dossier rempli", Err(Erreur::Refus(m))) => assert!(m.contains("n’est pas vide"), "{m}"),
                _ => panic!("{cas} : {r:?}"),
            }
            tete.assert_hits(1);
            get.assert_hits(1);
            assert!(pc.lances().is_empty(), "{cas} : rien de lancé");
            assert!(en_cours(&donnees).is_empty() && notes(&donnees).is_empty(), "{cas}");
            assert!(journal(&donnees).contains("refusée juste avant de lancer"), "{cas}");
            journal_propre(&journal(&donnees), &racine);
        }
    }

    /// B2 : l'accord vaut pour CE dossier et CET installeur. Un autre dossier (emplacement changé) ou une autre empreinte
    /// (recette relue) : l'accord est à redemander, rien n'est demandé à Firehouse.
    #[tokio::test]
    async fn l_installation_suit_ce_qui_a_ete_accepte() {
        let corps = octets(20_000, 17);
        let s = sha(&corps);
        let m = MockServer::start_async().await;
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &recette(&s, corps.len())).await;
        let (tete, get) = servir(&m, &s, corps.len(), &corps);
        let (racine, emp) = emplacement(d.path());
        let pc = FauxPc::reussi(vec![]);
        let prep = n.serveur_preparer_minecraft(&profil, "minecraft-hikari", &emp, &pc).await.unwrap();
        assert_eq!(prep.sha256, s, "la fenêtre d'accord porte l'empreinte annoncée");
        let rien = |_: &'static str, _: u64, _: u64| {};
        for (accord, quoi) in [
            (AccordHikari { dossier: d.path().join("Ailleurs").join("serveurs").join("minecraft-hikari").display().to_string(), sha256: prep.sha256.clone() }, "autre dossier"),
            (AccordHikari { dossier: prep.dossier.clone(), sha256: "ab".repeat(32) }, "autre installeur"),
            (AccordHikari::default(), "rien d'accepté"),
        ] {
            let b = n.serveur_installer_minecraft(&profil, "minecraft-hikari", &accord, &emp, pc.clone(), false, &rien).await.unwrap();
            // SV7 (mineur de SV6) : seul le dossier a changé → « accord_a_redemander » ; un autre installeur → « nouvel_installeur ».
            assert_eq!(b.issue, if quoi == "autre dossier" { "accord_a_redemander" } else { "nouvel_installeur" }, "{quoi}");
        }
        assert_eq!(tete.hits() + get.hits(), 0, "rien demandé à Firehouse");
        assert!(pc.lances().is_empty());
        // L'accord exact (le dossier en autre casse, avec un « \ » final : le même dossier) : installé.
        let accord = AccordHikari { dossier: format!("{}\\", prep.dossier.to_uppercase()), sha256: prep.sha256.to_uppercase() };
        assert_eq!(n.serveur_installer_minecraft(&profil, "minecraft-hikari", &accord, &emp, pc.clone(), false, &rien).await.unwrap().issue, "installe");
        assert!(notes(&donnees).contains_key("minecraft-hikari"));
        journal_propre(&journal(&donnees), &racine);
    }

    /// Contrat (I1) : un installeur hors liste blanche (ici `admin: true`) ne coupe JAMAIS « ▶ Jouer » d'une installation
    /// existante ; seule l'installation est refusée (fenêtre d'accord comme installation).
    #[tokio::test]
    async fn un_installeur_hors_liste_blanche_laisse_jouer_et_refuse_d_installer() {
        let corps = octets(10_000, 18);
        let s = sha(&corps);
        let mut v: Value = serde_json::from_str(&recette(&s, corps.len())).unwrap();
        v["actions"][0]["admin"] = json!(true);
        let m = MockServer::start_async().await;
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil, _) = noyau(&donnees, &m, &v.to_string()).await;
        let (tete, get) = servir(&m, &s, corps.len(), &corps);
        let (_, emp) = emplacement(d.path());
        let libre = FauxPc::reussi(vec![]);
        let prep = n.serveur_preparer_minecraft(&profil, "minecraft-hikari", &emp, &libre).await.unwrap();
        assert_eq!(prep.refus.as_deref(), Some(PAS_PRISE));
        let accord = AccordHikari { dossier: prep.dossier.clone(), sha256: prep.sha256.clone() };
        let r = n.serveur_installer_minecraft(&profil, "minecraft-hikari", &accord, &emp, libre.clone(), false, &|_: &'static str, _: u64, _: u64| {}).await;
        assert_eq!(r.unwrap_err(), Erreur::Refus(PAS_PRISE.into()));
        assert_eq!(tete.hits() + get.hits(), 0);
        assert!(libre.lances().is_empty());
        // Une installation existante se joue comme en SV5.
        let installee = d.path().join("Hikari");
        let pc = FauxPc::reussi(vec![]);
        pc.poser(&installee.display().to_string(), &d.path().join("x.log").display().to_string());
        let valeur = format!("{}\\", installee.display());
        let partie = n
            .serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, move |_: &str, _: &str| Some(valeur.clone()), Vec::new, |_: &crate::installation::Lanceur| Ok(4_000_000_200))
            .await
            .expect("jouer reste possible");
        n.mener_partie_minecraft(&partie, || std::future::ready(Ok((false, false))), Duration::from_millis(1), || 0, |_: &crate::serveurs_minecraft::FinMinecraft| {}).await;
    }

    /// `finaliser` n'efface l'installeur que s'il est EXACTEMENT dans `<emplacement>\Installeurs Frogtend\serveurs\<cle>`.
    #[test]
    fn l_installeur_n_est_efface_que_dans_son_dossier_exact() {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let racine = d.path().join("Jeux");
        let sha256 = "ab".repeat(32);
        let note = |installeur: &Path, emplacement: &Path| EnCours {
            cle: "minecraft-hikari".into(),
            emplacement: emplacement.display().to_string(),
            dossier: racine.join("serveurs").join("minecraft-hikari").display().to_string(),
            installeur: installeur.display().to_string(),
            journal: d.path().join("absent.log").display().to_string(),
            sha256: sha256.clone(),
            taille: 3,
            version: "v".into(),
            appid: APPID.into(),
            programme: "prismlauncher.exe".into(),
            date: "x".into(),
        };
        let rien = |_: &str| {};
        // Ailleurs (même nom, même taille) : jamais effacé.
        let ailleurs = d.path().join("Telechargements").join(nom_installeur(&sha256));
        std::fs::create_dir_all(ailleurs.parent().unwrap()).unwrap();
        std::fs::write(&ailleurs, b"abc").unwrap();
        let _v = verrou_notes();
        assert_eq!(finaliser_sous_verrou(&donnees, &note(&ailleurs, &racine), &rien), 0);
        assert!(ailleurs.is_file());
        // Une note sans emplacement (ancienne forme) : jamais effacé non plus.
        let bon = dossier_installeurs(&racine, "minecraft-hikari").join(nom_installeur(&sha256));
        std::fs::create_dir_all(bon.parent().unwrap()).unwrap();
        std::fs::write(&bon, b"abc").unwrap();
        assert_eq!(finaliser_sous_verrou(&donnees, &note(&bon, Path::new("")), &rien), 0);
        assert!(bon.is_file());
        // À sa place exacte : effacé, et ses dossiers vides retirés.
        assert_eq!(finaliser_sous_verrou(&donnees, &note(&bon, &racine), &rien), 1);
        assert!(!bon.exists() && !racine.join(DOSSIER_INSTALLEURS).exists() && racine.is_dir());
    }

    /// SV7 (mineur de SV6) : `rattraper` n'accepte qu'une note de CE serveur, à la clé sûre — une note retouchée (autre
    /// clé dedans, clé douteuse) n'est jamais finalisée, et rien n'est effacé.
    #[test]
    fn sv7_rattraper_n_accepte_qu_une_note_de_ce_serveur() {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let exe = d.path().join("x.exe");
        std::fs::write(&exe, b"abc").unwrap();
        let note = |cle: &str| EnCours {
            cle: cle.into(),
            emplacement: d.path().display().to_string(),
            dossier: d.path().join("dest").display().to_string(),
            installeur: exe.display().to_string(),
            journal: d.path().join("j.log").display().to_string(),
            sha256: "ab".repeat(32),
            taille: 3,
            version: "v".into(),
            appid: APPID.into(),
            programme: "prismlauncher.exe".into(),
            date: "x".into(),
        };
        let carte = BTreeMap::from([("minecraft-hikari".to_string(), note("palworld")), ("../x".to_string(), note("../x"))]);
        ecrire_carte(&donnees.join(FICHIER_EN_COURS), &carte).unwrap();
        let rien = |_: &str, _: &str| None;
        let releve = || vec![ProcessusVu { pid: 5, parent: None, depart: 1, nom: "explorer.exe".into(), programme: None }];
        assert_eq!(rattraper(&donnees, "minecraft-hikari", &rien, &releve), None, "une note d'une autre clé");
        assert_eq!(rattraper(&donnees, "../x", &rien, &releve), None, "une clé douteuse");
        assert_eq!(en_cours(&donnees).len(), 2, "rien de réécrit");
        assert!(exe.is_file() && restes(&donnees).is_empty());
    }

    /// SV7 (mineur de SV6) : l'issue d'un accord — un autre installeur, ou seulement un autre dossier.
    #[test]
    fn sv7_l_issue_d_un_accord_distingue_l_installeur_et_le_dossier() {
        let dest = Path::new(r"D:\Jeux\serveurs\minecraft-hikari");
        let s = "ab".repeat(32);
        assert_eq!(issue_accord(dest, &s, r"d:\jeux\serveurs\minecraft-hikari\", &s.to_uppercase()), None);
        assert_eq!(issue_accord(dest, &s, r"E:\Jeux\serveurs\minecraft-hikari", &s), Some("accord_a_redemander"));
        assert_eq!(issue_accord(dest, &s, r"D:\Jeux\serveurs\minecraft-hikari", &"cd".repeat(32)), Some("nouvel_installeur"));
        assert_eq!(issue_accord(dest, &s, "", ""), Some("nouvel_installeur"), "rien d'accepté");
    }

    /// SV7 (mineur de SV6) : l'empreinte est recalculée DANS le fil qui lance l'installeur (rien ne peut changer le fichier
    /// entre les deux) — relu dans le code.
    #[test]
    fn sv7_l_empreinte_est_revue_dans_le_fil_qui_lance() {
        let source = include_str!("serveurs_installation.rs");
        let code = source.split("#[cfg(test)]").next().unwrap();
        let i = code.find("let lance = tokio::task::spawn_blocking(move || match crate::sauvegarde::empreinte(&exe) {").expect("l'empreinte dans le fil");
        let suite = &code[i..i + 300];
        assert!(suite.contains("Ok(sha) if sha.eq_ignore_ascii_case(&attendu) => Some(pc2.executer(&exe, &params, &travail, DELAI_INSTALLEUR))"), "{suite}");
        assert_eq!(code.matches("pc2.executer(").count(), 1, "un seul lancement de l'installeur");
    }

    /// Mode simulé : la progression est jouée, RIEN n'est écrit (ni fichier, ni note, ni registre).
    #[tokio::test]
    async fn le_mode_simule_joue_la_progression_sans_rien_ecrire() {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let n = Noyau::nouveau(&donnees, Box::new(CoffreMemoire::default())).unwrap();
        let profil = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&profil, None, &Connexion { adresse: "http://127.0.0.1:9".into(), simule: true }).await.unwrap();
        n.serveurs().await.unwrap();
        let (racine, emp) = emplacement(d.path());
        let pc = FauxPc::reussi(vec![]);
        let prep = n.serveur_preparer_minecraft(&profil, "minecraft-hikari", &emp, &pc).await.unwrap();
        assert_eq!((prep.taille, prep.refus.as_deref()), (30334063, None), "la recette simulée = le relevé réel");
        let etapes: Etapes = Mutex::new(vec![]);
        let progres = |e: &'static str, f: u64, t: u64| etapes.lock().unwrap().push((e, f, t));
        let b = installer(&n, &profil, &emp,pc.clone(), false, &progres).await.unwrap();
        assert_eq!(b.issue, "simule");
        assert!(pc.lances().is_empty());
        assert!(std::fs::read_dir(&racine).unwrap().next().is_none(), "rien d'écrit dans l'emplacement");
        assert!(notes(&donnees).is_empty() && en_cours(&donnees).is_empty());
        let e = etapes.lock().unwrap().clone();
        assert!(e.iter().any(|x| x.0 == "telechargement") && e.last() == Some(&("installation", 0, 0)), "{e:?}");
    }

    /// LECTURE SEULE, l'existence réelle de la clé de Hikari sur ce PC (jamais d'écriture) : à lancer SEUL, par son nom
    /// exact. Ne dit que l'état.
    #[test]
    #[ignore]
    fn essai_absence_reelle_en_lecture_seule() {
        println!("clé de Hikari : {:?}", crate::registre::cle_hkcu_existe(&cle_desinstallation(APPID)));
    }
}
