//! Cheat Engine (lot 8) : fourni en zip par Seb via Firehouse, sans option portable — ses réglages vont dans le
//! registre (`HKCU\Software\Cheat Engine`, relevé dans `Cheat Engine/ceregistry.pas`). Accord de Seb (02/10) :
//! Frogtend remet la clé du PROFIL avant de lancer Cheat Engine, et la range dans le dossier du profil à la fermeture.
//! Rien ne s'efface sans preuve : la clé n'est retirée du registre qu'après un export vérifié ; la toute première clé
//! trouvée (celle d'avant Frogtend) est gardée à part, une fois pour toutes.

use crate::erreurs::{Erreur, Resultat};
use std::path::{Path, PathBuf};

/// La clé de Cheat Engine.
pub const CLE: &str = r"HKCU\Software\Cheat Engine";

fn reg(args: &[&str]) -> Resultat<std::process::Output> {
    crate::lancement::outil_sans_fenetre("reg").args(args).output().map_err(|e| Erreur::Disque(format!("reg.exe ne répond pas ({e}).")))
}

pub fn cle_existe(cle: &str) -> bool {
    reg(&["query", cle]).is_ok_and(|o| o.status.success())
}

/// Exporte la clé dans un fichier .reg et vérifie qu'il est bien écrit.
pub fn exporter(cle: &str, fichier: &Path) -> Resultat<()> {
    if let Some(p) = fichier.parent() {
        std::fs::create_dir_all(p)?;
    }
    let provisoire = fichier.with_extension("reg.provisoire");
    let o = reg(&["export", cle, &provisoire.to_string_lossy(), "/y"])?;
    let ecrit = std::fs::metadata(&provisoire).map(|m| m.len()).unwrap_or(0);
    if !o.status.success() || ecrit < 16 {
        let _ = std::fs::remove_file(&provisoire);
        return Err(Erreur::Disque(format!("L'export de {cle} a échoué : rien n'est retiré du registre.")));
    }
    std::fs::rename(&provisoire, fichier)?;
    Ok(())
}

pub fn importer(fichier: &Path) -> Resultat<()> {
    let o = reg(&["import", &fichier.to_string_lossy()])?;
    if o.status.success() { Ok(()) } else { Err(Erreur::Disque(format!("Import de {} refusé par Windows.", fichier.display()))) }
}

/// Retire la clé, SEULEMENT si `preuve` (son export) existe.
fn retirer(cle: &str, preuve: &Path) -> Resultat<()> {
    if !preuve.is_file() {
        return Err(Erreur::Refus("Pas d'export de la clé : rien n'est retiré.".into()));
    }
    let o = reg(&["delete", cle, "/f"])?;
    if o.status.success() { Ok(()) } else { Err(Erreur::Disque(format!("Windows refuse de retirer {cle}."))) }
}

/// Le script de Frogtend pour Cheat Engine (`autorun\frogtend.lua`).
pub const SCRIPT_AUTORUN: &str = include_str!("../ressources/cheatengine/frogtend.lua");

/// Le fichier lu (puis effacé) par le script autorun.
pub const FICHIER_LANCEMENT: &str = "frogtend-lancement.txt";

/// Le fichier de lancement ne vaut que ce temps (secondes) : resté sur le disque (Cheat Engine pas démarré), un
/// lancement manuel plus tard ne se branche jamais sur un vieux numéro de processus (le script compare à `os.time()`).
pub const VALIDITE_LANCEMENT_S: u64 = 120;

/// Prépare le branchement automatique : pose (ou met à jour) `autorun\frogtend.lua`, et écrit le fichier qu'il lira
/// (processus du jeu, date d'expiration en secondes Unix, table éventuelle). `maintenant` : secondes Unix.
/// `script_accepte` : la personne a dit oui à la question en français d'une table à script — alors seulement
/// `script=1` est écrit, et l'autorun charge la table SANS la question de Cheat Engine ; sinon Cheat Engine garde sa
/// propre question (le côté sûr).
/// `canal` (lot 0.261.0) : le nom et le secret du canal que le script ouvre pour le menu en jeu (`canal_ce`), tirés au
/// hasard pour CE branchement ; ils ne vivent que dans ce fichier, effacé à la lecture (jamais dans un journal).
pub fn preparer_branchement(dossier_ce: &Path, pid: u32, table: Option<&Path>, script_accepte: bool, canal: Option<&crate::canal_ce::Canal>, maintenant: u64) -> Resultat<()> {
    let autorun = dossier_ce.join("autorun");
    std::fs::create_dir_all(&autorun)?;
    let script = autorun.join("frogtend.lua");
    if std::fs::read_to_string(&script).ok().as_deref() != Some(SCRIPT_AUTORUN) {
        std::fs::write(&script, SCRIPT_AUTORUN)?;
    }
    let mut contenu = format!("pid={pid}\nexpire={}\n", maintenant + VALIDITE_LANCEMENT_S);
    if let Some(t) = table {
        contenu.push_str(&format!("table={}\n", t.to_string_lossy()));
        if script_accepte {
            contenu.push_str("script=1\n");
        }
    }
    if let Some(c) = canal {
        contenu.push_str(&format!("canal={}\nsecret={}\n", c.nom(), c.secret()));
    }
    std::fs::write(dossier_ce.join(FICHIER_LANCEMENT), contenu)?;
    Ok(())
}

/// Le lancement a échoué : le fichier de lancement est retiré (jamais lu plus tard par un Cheat Engine ouvert à la main).
pub fn oublier_branchement(dossier_ce: &Path) {
    let _ = std::fs::remove_file(dossier_ce.join(FICHIER_LANCEMENT));
}

/// Le dossier des tables de Cheat Engine d'un jeu, à côté de ses mods (« pas de pieuvre » : les triches restent avec le
/// jeu) : `<garde du jeu>\tables`, la garde étant `<jeu>\Frogtend` pour un jeu installé par Frogtend, ou le dossier de
/// Frogtend pour ce jeu dans ses données pour un jeu Steam, GOG ou Epic (comme `garde_mods`).
pub fn dossier_tables(garde_du_jeu: &Path) -> PathBuf {
    garde_du_jeu.join("tables")
}

/// Un nom de table sûr : relatif, `.ct` seulement (jamais `.CETRAINER`), sans `\`, lecteur, `..` ni nom réservé.
pub fn nom_table_sur(nom: &str) -> bool {
    (4..=260).contains(&nom.len())
        && nom.to_ascii_lowercase().ends_with(".ct")
        && !nom.contains(['\\', ':'])
        && crate::decompression::chemin_sur(nom).as_deref() == Some(nom)
        && !nom.split('/').any(|s| s == ".." || s == "." || crate::mods::nom_reserve(s))
}

/// La table `nom`, STRICTEMENT dans le dossier des tables du jeu (la garde des trainers : chemin canonique dedans,
/// aucun lien). Toute autre table du disque est refusée.
pub fn table_dans(dossier: &Path, nom: &str) -> Resultat<PathBuf> {
    let refus = || Erreur::Refus("Cette table n'est pas là où Frogtend range les tables de ce jeu : elle n'est pas chargée.".into());
    if !nom_table_sur(nom) {
        return Err(refus());
    }
    crate::trainers::fichier_strictement_dans(dossier, nom).ok_or_else(refus)
}

/// L'erreur d'un lancement refusé par Windows : 740 → cette version de Cheat Engine exige les droits administrateur
/// (la 7.5 de LaunchBox : `requireAdministrator` ; la 7.7 servie par Firehouse : `asInvoker`, relevé du 07/12). Frogtend
/// ne demande JAMAIS l'élévation pour Cheat Engine. Un autre code : dit par son numéro, jamais un chemin.
pub fn erreur_de_lancement(code: Option<i32>) -> Erreur {
    match code {
        Some(crate::trainers_windows::CODE_ELEVATION_REQUISE) => Erreur::Refus(
            "Cette version de Cheat Engine demande les droits administrateur : Frogtend ne la lance pas ainsi. Installe celle de Firehouse depuis « 🎯 Triches et mods ▸ 🎯 Triches ».".into(),
        ),
        c => Erreur::Disque(format!("Windows n'a pas pu lancer Cheat Engine (code {}).", c.unwrap_or(0))),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// « Aucune sauvegarde à mettre à l'abri » : la réponse « brancher quand même » retenue pour un jeu (comme les trainers).
// ---------------------------------------------------------------------------------------------------------------

/// Aucune sauvegarde trouvée pour ce jeu (la question maison « brancher quand même ? » est posée par l'INTERFACE).
pub const QUESTION_SANS_SAUVEGARDE: &str = "Frogtend n'a trouvé aucune sauvegarde à mettre à l'abri pour ce jeu. Brancher Cheat Engine quand même ?";

/// Le refus du cœur quand aucune sauvegarde n'est à l'abri et qu'aucune réponse n'est retenue (revue 07/12, U4) : un
/// refus, jamais une question (l'erreur s'affiche en toast, sans bouton pour répondre).
pub const SANS_REPONSE: &str =
    "Aucune sauvegarde de ce jeu n'a été trouvée à mettre à l'abri, et tu n'as pas dit de brancher quand même : rien n'est lancé. Relance « 🧰 Cheat Engine » pour répondre.";

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Reglages {
    #[serde(default)]
    sans_sauvegarde: std::collections::BTreeMap<String, bool>,
}

fn fichier_reglages(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("cheatengine").join("reglages.json")
}

fn lire_reglages(dossier_profil: &Path) -> Reglages {
    let f = fichier_reglages(dossier_profil);
    std::fs::metadata(&f)
        .ok()
        .filter(|m| m.is_file() && m.len() <= 1024 * 1024)
        .and_then(|_| std::fs::read(&f).ok())
        .and_then(|o| serde_json::from_slice(&o).ok())
        .unwrap_or_default()
}

/// La réponse « brancher quand même sans sauvegarde à mettre à l'abri » est-elle retenue pour ce jeu ?
pub fn sans_sauvegarde_retenu(dossier_profil: &Path, id: i64) -> bool {
    lire_reglages(dossier_profil).sans_sauvegarde.get(&id.to_string()).copied().unwrap_or(false)
}

/// Retient (ou oublie) cette réponse pour ce jeu (écriture atomique ; « non » retire la ligne).
pub fn regler_sans_sauvegarde(dossier_profil: &Path, id: i64, oui: bool) -> Resultat<()> {
    let mut r = lire_reglages(dossier_profil);
    if oui {
        r.sans_sauvegarde.insert(id.to_string(), true);
    } else {
        r.sans_sauvegarde.remove(&id.to_string());
    }
    let f = fichier_reglages(dossier_profil);
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&r).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Le Cheat Engine BRANCHÉ sur une partie : retenu par son job Windows (qui tient aussi ce qu'il relance), jamais par
// son nom. Fin de partie (revue du 07/12) : fermeture POLIE d'abord (WM_CLOSE à ses fenêtres, comme la croix), puis
// 5 s ; encore là (il demande peut-être d'enregistrer la table) : il n'est PAS tué en silence — il est gardé dans les
// « restes », la personne est prévenue et choisit (« Fermer Cheat Engine » : `fermer_restes`, par le job). À la SORTIE
// de Frogtend seulement, le job est terminé de force (`fermer_tout`). Un job vivant n'est jamais lâché (le lâcher le
// fermerait : `KILL_ON_JOB_CLOSE`).
// ---------------------------------------------------------------------------------------------------------------

use std::sync::Mutex;
use std::time::Duration;

/// Cheat Engine lancé par Frogtend : par son job (jamais par son nom).
pub trait ProcessusCe: Send {
    fn pid(&self) -> u32;
    /// Les processus vivants de son job (le lanceur et la version 64 bits qu'il relance) : le serveur du canal du menu
    /// en jeu doit en être un (`canal_ce`).
    fn pids(&self) -> Vec<u32>;
    /// Un de ses processus vit encore.
    fn vivant(&mut self) -> bool;
    /// Demande poliment à ses fenêtres de se fermer (WM_CLOSE, comme la croix) ; rend leur nombre.
    fn demander_fermeture(&mut self) -> usize;
    /// Le ferme de force (tout son job) et attend au plus `attente` ; vrai s'il est fini.
    fn terminer(&mut self, attente: Duration) -> bool;
}

/// Le temps laissé à Cheat Engine pour se fermer de lui-même en fin de partie.
pub const ATTENTE_FERMETURE: Duration = Duration::from_secs(5);
/// Cheat Engine ne s'est pas fermé après la partie (dit dans une fenêtre maison avec « Fermer Cheat Engine »).
pub const RESTE_OUVERT: &str =
    "Cheat Engine est resté ouvert après la partie : il attend peut-être que tu enregistres ta table. Va le voir pour l'enregistrer, ou ferme-le ici : ce qui n'est pas enregistré sera perdu.";
/// Déjà branché sur cette partie.
pub const DEJA_OUVERT: &str = "Cheat Engine est déjà ouvert sur ce jeu.";
/// Un Cheat Engine lancé par Frogtend pour une partie précédente vit encore (jamais deux).
pub const ENCORE_OUVERT: &str = "Cheat Engine est encore ouvert depuis une partie précédente : ferme-le d'abord, puis réessaie.";

struct EnCours {
    numero: u64,
    processus: Box<dyn ProcessusCe>,
    /// Pour ranger les réglages du profil si Frogtend se ferme avant lui.
    dossier: PathBuf,
    profil: String,
}

struct Etat {
    en_cours: Option<EnCours>,
    /// Restés ouverts après leur partie : gardés (jamais lâchés vivants) jusqu'à leur fermeture.
    restes: Vec<EnCours>,
    /// Les parties déjà finies (un Cheat Engine qui s'inscrit pour l'une d'elles est refermé aussitôt).
    finies: std::collections::VecDeque<u64>,
}

static ETAT: Mutex<Etat> = Mutex::new(Etat { en_cours: None, restes: Vec::new(), finies: std::collections::VecDeque::new() });
const FINIES_MAX: usize = 64;

fn etat() -> std::sync::MutexGuard<'static, Etat> {
    let mut g = ETAT.lock().unwrap_or_else(|e| e.into_inner());
    // Ceux qui se sont fermés depuis : oubliés (leur job ne tient plus rien).
    g.restes.retain_mut(|e| e.processus.vivant());
    g
}

/// Demande poliment, puis attend au plus `attente` qu'il se ferme ; vrai s'il est fini.
fn fermer_poliment(p: &mut dyn ProcessusCe, attente: Duration) -> bool {
    if !p.vivant() {
        return true;
    }
    p.demander_fermeture();
    let debut = std::time::Instant::now();
    loop {
        if !p.vivant() {
            return true;
        }
        if debut.elapsed() >= attente {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Un Cheat Engine lancé par Frogtend est-il encore ouvert sur la partie `numero` ?
pub fn ouvert_sur(numero: u64) -> bool {
    etat().en_cours.as_mut().is_some_and(|e| e.numero == numero && e.processus.vivant())
}

/// Les processus du job du Cheat Engine lancé pour la partie `numero` (vide : aucun).
pub fn pids_de(numero: u64) -> Vec<u32> {
    etat().en_cours.as_ref().filter(|e| e.numero == numero).map(|e| e.processus.pids()).unwrap_or_default()
}

/// Un Cheat Engine lancé par Frogtend vit-il encore pour une AUTRE partie que `numero` (resté ouvert après elle) ?
pub fn ouvert_ailleurs(numero: u64) -> bool {
    let mut g = etat();
    !g.restes.is_empty() || g.en_cours.as_mut().is_some_and(|e| e.numero != numero && e.processus.vivant())
}

/// Ce que devient le Cheat Engine qu'on vient de lancer.
#[derive(Debug, Clone, PartialEq)]
pub enum Inscription {
    Inscrit,
    /// La partie a fini pendant le lancement : refermé poliment ; `reste_ouvert` : il a survécu (gardé, dit).
    PartieFinie { reste_ouvert: bool },
}

/// Retient le Cheat Engine lancé pour la partie `numero` (sous le verrou de la fin de partie). Un Cheat Engine d'une
/// autre partie encore retenu n'est jamais lâché vivant : il passe dans les restes.
pub fn inscrire(numero: u64, processus: Box<dyn ProcessusCe>, dossier: PathBuf, profil: String, attente: Duration) -> Inscription {
    let a_fermer = {
        let mut g = etat();
        if let Some(mut ancien) = g.en_cours.take() {
            if ancien.processus.vivant() {
                g.restes.push(ancien);
            }
        }
        let e = EnCours { numero, processus, dossier, profil };
        if g.finies.contains(&numero) {
            Some(e)
        } else {
            g.en_cours = Some(e);
            None
        }
    };
    match a_fermer {
        None => Inscription::Inscrit,
        Some(mut e) => {
            let ferme = fermer_poliment(e.processus.as_mut(), attente);
            if !ferme {
                etat().restes.push(e);
            }
            Inscription::PartieFinie { reste_ouvert: !ferme }
        }
    }
}

/// Ce que la fin de partie a fait de Cheat Engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FinCheatEngine {
    PasLance,
    /// Déjà fermé par la personne, ou fermé de lui-même à la demande polie.
    Ferme,
    /// Toujours là après la demande polie : gardé dans les restes (jamais tué en fin de partie).
    ResteOuvert,
}

/// À la fin de la partie `numero` : la partie est notée FINIE, puis son Cheat Engine est prié de se fermer (WM_CLOSE),
/// `attente` au plus ; encore là : `ResteOuvert` (rien n'est tué).
pub fn fermer(numero: u64, attente: Duration) -> FinCheatEngine {
    let pris = {
        let mut g = etat();
        if !g.finies.contains(&numero) {
            g.finies.push_back(numero);
            while g.finies.len() > FINIES_MAX {
                g.finies.pop_front();
            }
        }
        if g.en_cours.as_ref().is_some_and(|e| e.numero == numero) {
            g.en_cours.take()
        } else {
            None
        }
    };
    let Some(mut e) = pris else { return FinCheatEngine::PasLance };
    if fermer_poliment(e.processus.as_mut(), attente) {
        FinCheatEngine::Ferme
    } else {
        etat().restes.push(e);
        FinCheatEngine::ResteOuvert
    }
}

/// Lot 0.261.0 (relecture LANCEMENT, I3) : le lien du menu en jeu s'est coupé alors que Cheat Engine vit encore — la
/// personne le ferme depuis le menu, POLIMENT (WM_CLOSE, `attente` au plus ; jamais tué), pour le rouvrir ensuite sur
/// la MÊME partie (elle n'est pas notée finie). Encore là : il reste celui de la partie, rien n'est changé.
pub fn fermer_pour_rouvrir(numero: u64, attente: Duration) -> FinCheatEngine {
    let pris = {
        let mut g = etat();
        if g.en_cours.as_ref().is_some_and(|e| e.numero == numero) {
            g.en_cours.take()
        } else {
            None
        }
    };
    let Some(mut e) = pris else { return FinCheatEngine::PasLance };
    if fermer_poliment(e.processus.as_mut(), attente) {
        return FinCheatEngine::Ferme;
    }
    let mut g = etat();
    if g.en_cours.is_none() {
        g.en_cours = Some(e);
    } else {
        g.restes.push(e);
    }
    FinCheatEngine::ResteOuvert
}

/// « Fermer Cheat Engine » (le choix de la personne, après « resté ouvert ») : les Cheat Engine restés ouverts sont
/// fermés de force, par leur job. Rend vrai si plus aucun ne vit (un survivant reste gardé).
pub fn fermer_restes(attente: Duration) -> bool {
    let restes = std::mem::take(&mut etat().restes);
    let mut survivants = Vec::new();
    for mut e in restes {
        if !(!e.processus.vivant() || e.processus.terminer(attente)) {
            survivants.push(e);
        }
    }
    let tous = survivants.is_empty();
    etat().restes.extend(survivants);
    tous
}

/// Frogtend se ferme : le Cheat Engine en cours et les restes sont fermés de force (par leur job) ; rend leurs
/// (dossier, profil), sans doublon, pour ranger les réglages (le suivi qui s'en charge d'habitude s'arrête avec Frogtend).
pub fn fermer_tout(attente: Duration) -> Vec<(PathBuf, String)> {
    let tous: Vec<EnCours> = {
        let mut g = etat();
        let mut v: Vec<EnCours> = g.en_cours.take().into_iter().collect();
        v.append(&mut g.restes);
        v
    };
    let mut a_ranger: Vec<(PathBuf, String)> = Vec::new();
    for mut e in tous {
        let _ = !e.processus.vivant() || e.processus.terminer(attente);
        if !a_ranger.iter().any(|(d, p)| *d == e.dossier && *p == e.profil) {
            a_ranger.push((e.dossier.clone(), e.profil.clone()));
        }
    }
    a_ranger
}

/// Ce que l'attente du premier plan sait : Cheat Engine montre sa fenêtre, la partie est toujours en cours, le menu en
/// jeu est ouvert ou le jeu figé (la personne y revient elle-même), et rendre le premier plan au jeu.
pub struct VuePremierPlan<'a> {
    pub fenetre_ce: &'a dyn Fn() -> bool,
    pub en_cours: &'a dyn Fn() -> bool,
    pub menu_ou_fige: &'a dyn Fn() -> bool,
    pub rendre: &'a dyn Fn() -> bool,
}

/// L'attente de la fenêtre de Cheat Engine, au plus.
pub const ATTENTE_FENETRE: Duration = Duration::from_secs(20);
/// Après sa fenêtre, le temps que le script se branche (son délai est de 800 ms).
pub const APRES_FENETRE: Duration = Duration::from_millis(1500);

/// Ce que l'attente a fait du premier plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PremierPlan {
    Rendu,
    PasRendu,
    /// Menu en jeu ouvert ou jeu figé : laissé à la personne.
    Laisse,
    PartieFinie,
}

/// Après le branchement : attend la fenêtre de Cheat Engine (au plus `ATTENTE_FENETRE`), puis le temps du script, et
/// rend le premier plan au jeu — bureau comme canapé (✅ Seb 07/12, comme le trainer) ; jamais par-dessus le menu en
/// jeu ouvert ni un jeu figé, jamais pour une partie finie.
pub fn rendre_premier_plan(v: &VuePremierPlan, h: &dyn crate::trainers::Horloge) -> PremierPlan {
    while !(v.fenetre_ce)() && h.ecoule() < ATTENTE_FENETRE {
        if !(v.en_cours)() {
            return PremierPlan::PartieFinie;
        }
        h.dormir(Duration::from_millis(250));
    }
    h.dormir(APRES_FENETRE);
    if !(v.en_cours)() {
        return PremierPlan::PartieFinie;
    }
    if (v.menu_ou_fige)() {
        return PremierPlan::Laisse;
    }
    if (v.rendre)() {
        PremierPlan::Rendu
    } else {
        PremierPlan::PasRendu
    }
}

/// Ce que l'attente du branchement a vu (le script efface le fichier de lancement en le lisant).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Branchement {
    /// Fichier lu bien avant son expiration : le script s'est branché.
    Branche,
    /// Lu trop tard (ou jamais : Cheat Engine fermé, ou démarrage trop long) — Cheat Engine est ouvert SANS être branché.
    PasBranche,
    PartieFinie,
}

/// Ce que l'attente du branchement sait.
pub struct VueBranchement<'a> {
    pub fichier_present: &'a dyn Fn() -> bool,
    pub ce_vivant: &'a dyn Fn() -> bool,
    pub en_cours: &'a dyn Fn() -> bool,
}

/// Attend que le script lise le fichier de lancement (`horloge` partie juste APRÈS son écriture). Lu avant
/// `VALIDITE_LANCEMENT_S - 1` s : branché (le script compare `os.time()` à la date écrite, à la seconde près) ; plus
/// tard, ou pas lu à `VALIDITE_LANCEMENT_S + 2` s (le script le refuserait désormais) : pas branché — l'appelant retire
/// alors le fichier (`oublier_branchement`).
pub fn attendre_branchement(v: &VueBranchement, h: &dyn crate::trainers::Horloge) -> Branchement {
    let sur = Duration::from_secs(VALIDITE_LANCEMENT_S - 1);
    let abandon = Duration::from_secs(VALIDITE_LANCEMENT_S + 2);
    loop {
        if !(v.fichier_present)() {
            return if h.ecoule() < sur { Branchement::Branche } else { Branchement::PasBranche };
        }
        if !(v.en_cours)() {
            return Branchement::PartieFinie;
        }
        if !(v.ce_vivant)() || h.ecoule() >= abandon {
            return Branchement::PasBranche;
        }
        h.dormir(Duration::from_millis(250));
    }
}

/// Le message de Cheat Engine ouvert mais PAS branché (lancement trop long ou fermé avant).
pub const PAS_BRANCHE: &str =
    "Cheat Engine s'est ouvert, mais il ne s'est pas branché sur le jeu (il a mis trop de temps à démarrer). Ferme-le, puis relance « 🧰 Cheat Engine ».";

/// Lance Cheat Engine dans un JOB Windows (créé suspendu, mis dans le job, puis relancé) : ce qu'il relance (sa version
/// 64 bits) est tenu par le même job, et tout se ferme par CE job (jamais par un nom). Le job se ferme aussi si
/// Frogtend meurt (`KILL_ON_JOB_CLOSE`). Jamais d'élévation (740 : refus dit, `erreur_de_lancement`).
#[cfg(windows)]
pub fn lancer_dans_un_job(exe: &Path, dossier: &Path) -> Resultat<Box<dyn ProcessusCe>> {
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::*;
    const CREATE_SUSPENDED: u32 = 0x4;
    let mut enfant = std::process::Command::new(exe)
        .current_dir(dossier)
        .creation_flags(CREATE_SUSPENDED)
        .spawn()
        .map_err(|e| erreur_de_lancement(e.raw_os_error()))?;
    let abandon = |enfant: &mut std::process::Child| {
        let _ = enfant.kill();
        let _ = enfant.wait();
        Erreur::Disque("Frogtend n'a pas pu préparer Cheat Engine pour le fermer avec le jeu : il n'est pas lancé.".into())
    };
    // SAFETY: appels Win32 sur des handles valides (le job vient d'être créé ; l'enfant vit, suspendu) ; la structure est
    // initialisée à zéro puis remplie.
    let job = unsafe {
        let Ok(j) = CreateJobObjectW(None, None) else { return Err(abandon(&mut enfant)) };
        let job = Job(j);
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let regle = SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
        if regle.is_err() || AssignProcessToJobObject(job.0, HANDLE(enfant.as_raw_handle())).is_err() {
            return Err(abandon(&mut enfant));
        }
        job
    };
    if !relancer_fil_principal(enfant.id()) {
        return Err(abandon(&mut enfant));
    }
    Ok(Box::new(CeDansUnJob { enfant, job }))
}

/// Relance le fil (suspendu à la création) du processus `pid`, le seul qu'il ait.
#[cfg(windows)]
pub(crate) fn relancer_fil_principal(pid: u32) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32};
    use windows::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};
    let mut relance = false;
    // SAFETY: instantané des fils parcouru puis fermé ; chaque handle de fil ouvert est fermé.
    unsafe {
        let Ok(instantane) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else { return false };
        let mut e = THREADENTRY32 { dwSize: std::mem::size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut ok = Thread32First(instantane, &mut e).is_ok();
        while ok {
            if e.th32OwnerProcessID == pid {
                if let Ok(h) = OpenThread(THREAD_SUSPEND_RESUME, false, e.th32ThreadID) {
                    relance |= ResumeThread(h) != u32::MAX;
                    let _ = CloseHandle(h);
                }
            }
            ok = Thread32Next(instantane, &mut e).is_ok();
        }
        let _ = CloseHandle(instantane);
    }
    relance
}

#[cfg(windows)]
struct Job(windows::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: handle de CreateJobObjectW, fermé une seule fois (KILL_ON_JOB_CLOSE ferme ce qui vivrait encore).
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(self.0) };
    }
}

// SAFETY : le handle d'un job est utilisable depuis n'importe quel fil (il n'est jamais partagé, seulement déplacé).
#[cfg(windows)]
unsafe impl Send for Job {}

/// Cheat Engine lancé dans son job.
#[cfg(windows)]
struct CeDansUnJob {
    enfant: std::process::Child,
    job: Job,
}

/// La liste des processus d'un job (`JOBOBJECT_BASIC_PROCESS_ID_LIST`, 64 places : Cheat Engine en a 2 ou 3).
#[cfg(windows)]
#[repr(C)]
struct ListePid {
    assignes: u32,
    dans_la_liste: u32,
    pids: [usize; 64],
}

#[cfg(windows)]
impl CeDansUnJob {
    /// Les processus vivants du job.
    fn pids_du_job(&self) -> Vec<u32> {
        use windows::Win32::System::JobObjects::{JobObjectBasicProcessIdList, QueryInformationJobObject};
        let mut l = ListePid { assignes: 0, dans_la_liste: 0, pids: [0; 64] };
        // SAFETY: lecture dans une structure de la taille annoncée, sur le handle du job gardé.
        let lu = unsafe { QueryInformationJobObject(Some(self.job.0), JobObjectBasicProcessIdList, &mut l as *mut _ as *mut _, std::mem::size_of::<ListePid>() as u32, None) };
        if lu.is_err() {
            return Vec::new();
        }
        l.pids.iter().take((l.dans_la_liste as usize).min(64)).map(|p| *p as u32).filter(|p| *p != 0).collect()
    }
}

#[cfg(windows)]
impl ProcessusCe for CeDansUnJob {
    fn pid(&self) -> u32 {
        self.enfant.id()
    }
    fn pids(&self) -> Vec<u32> {
        self.pids_du_job()
    }
    /// Un processus au moins vit encore dans le job (le lanceur, ou la version 64 bits qu'il a relancée).
    fn vivant(&mut self) -> bool {
        use windows::Win32::System::JobObjects::{JobObjectBasicAccountingInformation, QueryInformationJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION};
        let _ = self.enfant.try_wait();
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: lecture dans une structure de la bonne taille, sur le handle du job gardé.
        let lu = unsafe {
            QueryInformationJobObject(Some(self.job.0), JobObjectBasicAccountingInformation, &mut info as *mut _ as *mut _, std::mem::size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32, None)
        };
        // Illisible : prudent, il vit (« resté ouvert » plutôt qu'un faux « fermé »).
        lu.is_err() || info.ActiveProcesses > 0
    }
    fn demander_fermeture(&mut self) -> usize {
        // Les fenêtres des processus DU JOB seulement (jamais celles de Frogtend), comme la croix.
        crate::menu_jeu::quitter(None, &self.pids_du_job()).unwrap_or(0)
    }
    fn terminer(&mut self, attente: Duration) -> bool {
        use windows::Win32::System::JobObjects::TerminateJobObject;
        // SAFETY: sur CE job seulement (ce que Frogtend a lancé et ce qu'il a relancé).
        let _ = unsafe { TerminateJobObject(self.job.0, 1) };
        let debut = std::time::Instant::now();
        loop {
            if !self.vivant() {
                return true;
            }
            if debut.elapsed() >= attente {
                return false;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(not(windows))]
pub fn lancer_dans_un_job(_exe: &Path, _dossier: &Path) -> Resultat<Box<dyn ProcessusCe>> {
    Err(Erreur::Refus("Windows seulement.".into()))
}

/// Un seul rangement (ou remise) des réglages du registre à la fois.
static RANGEMENT: Mutex<()> = Mutex::new(());

/// Range les réglages du profil (`ranger`) SEULEMENT quand plus aucun processus de Cheat Engine ne vit dans son
/// dossier, et un seul à la fois (le suivi de fin, la sortie de Frogtend). `Ok(false)` : il vit encore, rien n'est
/// rangé (le suivi le fera à sa fermeture).
pub fn ranger_si_ferme(cle: &str, dossier_ce: &Path, profil: &str) -> Resultat<bool> {
    let _seul = RANGEMENT.lock().unwrap_or_else(|e| e.into_inner());
    if !crate::lancement::processus_du_dossier(dossier_ce).is_empty() {
        return Ok(false);
    }
    ranger(cle, dossier_ce, profil).map(|()| true)
}

/// Le fichier des réglages Cheat Engine d'un profil.
pub fn fichier_du_profil(dossier_ce: &Path, profil: &str) -> PathBuf {
    crate::emulateurs_profils::dossier_du_profil(dossier_ce, profil).join("cheatengine.reg")
}

/// Avant de lancer Cheat Engine pour un profil : la clé d'origine est gardée une fois ; une clé restée là (Cheat
/// Engine ouvert hors de Frogtend) est exportée puis retirée ; enfin les réglages du profil sont remis.
pub fn preparer(cle: &str, dossier_ce: &Path, profil: &str) -> Resultat<()> {
    // Jamais en même temps qu'un rangement (`ranger_si_ferme`) : la clé ne va et ne vient qu'une fois à la fois.
    let _seul = RANGEMENT.lock().unwrap_or_else(|e| e.into_inner());
    let abri = dossier_ce.join(".frogtend-sauvegardes");
    if cle_existe(cle) {
        let origine = abri.join("registre-avant-frogtend.reg");
        let f = if origine.exists() { abri.join(format!("registre-{}.reg", crate::noyau::maintenant())) } else { origine };
        exporter(cle, &f)?;
        retirer(cle, &f)?;
    }
    let du_profil = fichier_du_profil(dossier_ce, profil);
    if du_profil.is_file() {
        importer(&du_profil)?;
    }
    // Un confort : un échec n'empêche jamais de lancer Cheat Engine (au pire, ses deux questions anglaises).
    poser_reponses_premier_lancement(cle, dossier_ce, profil);
    Ok(())
}

/// Le témoin (dans le dossier du profil) : les réponses de premier lancement sont déjà posées pour ce profil.
const TEMOIN_REPONSES: &str = "reponses-premier-lancement-1";

/// Seb, 08/12 : les deux questions anglaises du premier lancement de Cheat Engine ne s'affichent jamais — « Do you want
/// to try out the tutorial? » (valeur `First Time User` = 0) et « Enable the use of CEShare table lookups? » (`ceshare` ▸
/// `enabled` = "0", lu par autorun\ceshare.lua : la question n'est posée que si la valeur manque ; CEShare interroge le
/// site de Cheat Engine avec le jeu attaché). Ce sont les valeurs que Cheat Engine écrit lui-même après ses questions.
/// - « non » pour TOUT LE MONDE (décision de Seb, même pour un profil qui avait dit oui) : posé d'office une fois par
///   profil (témoin écrit seulement quand les deux valeurs sont posées) ;
/// - ensuite, seulement une valeur MANQUANTE est reposée (un lancement raté avant le rangement l'a perdue) : un choix fait
///   plus tard dans les réglages de Cheat Engine est respecté.
/// Un échec de reg.exe est ignoré : l'essai recommence au lancement suivant.
fn poser_reponses_premier_lancement(cle: &str, dossier_ce: &Path, profil: &str) {
    let temoin = crate::emulateurs_profils::dossier_du_profil(dossier_ce, profil).join(TEMOIN_REPONSES);
    let deja = temoin.is_file();
    let ceshare = format!(r"{cle}\ceshare");
    let presente = |c: &str, v: &str| reg(&["query", c, "/v", v]).is_ok_and(|o| o.status.success());
    let mut toutes = true;
    for (c, v, t, d) in [(cle, "First Time User", "REG_DWORD", "0"), (ceshare.as_str(), "enabled", "REG_SZ", "0")] {
        if deja && presente(c, v) {
            continue;
        }
        toutes &= reg(&["add", c, "/v", v, "/t", t, "/d", d, "/f"]).is_ok_and(|o| o.status.success());
    }
    if !deja && toutes {
        if let Some(p) = temoin.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&temoin, "Frogtend a répondu « non » au tutoriel et à CEShare pour ce profil (Seb, 08/12).
");
    }
}

/// À la fermeture de Cheat Engine : ses réglages vont dans le dossier du profil, puis la clé quitte le registre.
pub fn ranger(cle: &str, dossier_ce: &Path, profil: &str) -> Resultat<()> {
    if !cle_existe(cle) {
        return Ok(());
    }
    let f = fichier_du_profil(dossier_ce, profil);
    exporter(cle, &f)?;
    retirer(cle, &f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_branchement_pose_le_script_et_le_fichier_du_jeu() {
        let d = tempfile::tempdir().unwrap();
        preparer_branchement(d.path(), 4242, Some(Path::new("E:\\Tables\\Dune.CT")), false, None, 1_800_000_000).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("autorun/frogtend.lua")).unwrap(), SCRIPT_AUTORUN);
        assert_eq!(std::fs::read_to_string(d.path().join("frogtend-lancement.txt")).unwrap(), "pid=4242\nexpire=1800000120\ntable=E:\\Tables\\Dune.CT\n");
        assert!(SCRIPT_AUTORUN.contains("openProcess(pid)") && SCRIPT_AUTORUN.contains("os.remove(fichier)"));
        // Contrat 1.68 (Seb, 09/12) : la table se charge par FLUX, script exécuté sans la question anglaise de Cheat
        // Engine (Frogtend a posé la sienne) ; jamais l'ancien chargement par nom de fichier.
        assert!(SCRIPT_AUTORUN.contains("createMemoryStream()") && SCRIPT_AUTORUN.contains("ms.loadFromFileNoError(tableCT)"));
        assert!(SCRIPT_AUTORUN.contains("loadTable(ms, false, script == '1')") && SCRIPT_AUTORUN.contains("ms.destroy()"));
        assert!(!SCRIPT_AUTORUN.contains("loadTable(tableCT") && !SCRIPT_AUTORUN.contains("loadTable(ms, false, true)"));
        // `script=1` seulement après le oui à la question en français (sinon Cheat Engine garde la sienne).
        preparer_branchement(d.path(), 4242, Some(Path::new("E:\\Tables\\Dune.CT")), true, None, 1_800_000_000).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("frogtend-lancement.txt")).unwrap(), "pid=4242\nexpire=1800000120\ntable=E:\\Tables\\Dune.CT\nscript=1\n");
        preparer_branchement(d.path(), 7, None, true, None, 10).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("frogtend-lancement.txt")).unwrap(), "pid=7\nexpire=130\n", "pas de script sans table");
        preparer_branchement(d.path(), 7, None, false, None, 10).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("frogtend-lancement.txt")).unwrap(), "pid=7\nexpire=130\n");
        // Lot 0.261.0 : le nom et le secret du canal, tirés au hasard, passent par ce fichier seulement.
        let canal = crate::canal_ce::Canal::nouveau();
        preparer_branchement(d.path(), 7, None, false, Some(&canal), 10).unwrap();
        assert_eq!(
            std::fs::read_to_string(d.path().join("frogtend-lancement.txt")).unwrap(),
            format!("pid=7\nexpire=130\ncanal={}\nsecret={}\n", canal.nom(), canal.secret())
        );
        // Le lancement a échoué : le fichier ne reste pas.
        oublier_branchement(d.path());
        assert!(!d.path().join(FICHIER_LANCEMENT).exists());
        oublier_branchement(d.path());
    }

    /// Le script ne se branche que sur un fichier daté et pas périmé (un fichier sans date, d'un ancien Frogtend, est
    /// ignoré) ; il l'efface toujours.
    #[test]
    fn le_script_refuse_un_fichier_de_lancement_perime_ou_sans_date() {
        let s = SCRIPT_AUTORUN;
        assert!(s.contains("cle == 'expire'") && s.contains("expire = tonumber(valeur)"));
        assert!(s.contains("if pid and expire and os.time() <= expire then"));
        let efface = s.find("os.remove(fichier)").unwrap();
        assert!(efface < s.find("os.time()").unwrap(), "effacé avant la décision, même périmé");
        assert!(!s.contains('\r'), "fins de ligne LF");
    }

    /// Lot 0.261.0 : le canal du menu en jeu, relu dans le script (il ne peut pas tourner ici sans Cheat Engine).
    #[test]
    fn le_canal_du_script_ne_s_ouvre_que_sur_un_lancement_valide_et_n_execute_rien_de_recu() {
        let s = SCRIPT_AUTORUN;
        // Le serveur n'est lancé QUE dans le bloc du fichier valide (daté, pas périmé), après l'attache et la table.
        let valide = s.find("if pid and expire and os.time() <= expire then").unwrap();
        let appel = s.find("servir(canal, secret, chargee, pid)").unwrap();
        assert!(appel > valide && appel > s.find("openProcess(pid)").unwrap() && appel > s.find("loadTable(ms").unwrap());
        assert_eq!(s.matches("servir(canal, secret, chargee, pid)").count(), 1, "un seul appel");
        // L'attache au jeu protégée (une erreur ne casse pas le minuteur de Cheat Engine).
        assert!(s.contains("if not pcall(function() openProcess(pid) end) then"));
        assert!(s.contains("canal:match('^frogtend%-ce%-%x+$')") && s.contains("#secret >= 32") && s.contains("secret:match('^%x+$')"));
        // Un seul exemplaire du tube ; le secret d'abord ; un secret faux ferme le canal (aucune boucle de réessai).
        assert!(s.contains("createPipe(nomCanal, 4096, 262144, 1)"));
        let secret = s.find("if lireLigne(tube) ~= ('secret ' .. secret) then").unwrap();
        assert!(secret < s.find("while true do\n        local ligne = lireLigne(tube)").unwrap());
        assert_eq!(s.matches("acceptConnection()").count(), 1, "un seul client, jamais réaccepté");
        // Trois commandes fermées, comparées à des formes fixes ; le texte reçu n'est jamais exécuté.
        assert!(s.contains("ligne == 'liste'") && s.contains("ligne:match('^activer (%d+) ([01])$')") && s.contains("ligne:match('^valeur (%d+) (%-?%d+%.?%d*)$')"));
        for interdit in ["loadstring", "load(", "dofile", "loadfile", "require", "os.execute", "io.popen", "shellExecute", "autoAssemble("] {
            assert!(!s.contains(interdit), "{interdit}");
        }
        // La liste des entrées : par le fil principal, relue par ID, protégée.
        assert_eq!(s.matches("fil.synchronize(").count(), 3);
        assert!(s.matches("getMemoryRecordByID(id)").count() == 2 && s.contains("getOpenedProcessID()"));
        assert!(s.matches("pcall(").count() >= 15, "pcall partout");
        // Activer : l'échec d'activation est écouté (sans nouvel essai), puis Active et AsyncProcessing relus.
        assert!(s.contains("mr.OnActivationFailure = function(") && s.contains("return false -- jamais de nouvel essai en boucle"));
        assert!(s.contains("return mr.Active end") && s.contains("return mr.AsyncProcessing end"));
        // Une valeur : nombres seulement, d'après le type lu dans Cheat Engine, jamais une valeur montrée en hexadécimal.
        assert!(s.contains("not NOMBRES[vt]") && s.contains("vtDouble = true") && s.contains("n == nil or enHexa(mr) then"));
        // Relecture LANCEMENT (I1) : activer et régler seulement si le processus ouvert est le jeu, d'un seul bloc dans
        // le fil principal.
        assert!(s.contains("if not okP or ouvert ~= pid then
    return 'err processus'"));
        assert_eq!(s.matches("fil.synchronize(function() return surLeJeu(pid, function()").count(), 2);
        // Relecture LANCEMENT (I2) : figée avant, refigée après un réglage protégé (lot 0.261.2 : seulement si la valeur
        // relue est la demandée ou l'ancienne), puis relue.
        let regler = &s[s.find("local function regler(").unwrap()..s.find("local function surLeJeu(").unwrap()];
        let defige = regler.find("if fige then pcall(function() mr.Active = false end) end").unwrap();
        let essai = regler.find("pcall(function() mr.Value = texte end)").unwrap();
        let refige = regler.find("if fige and (bien or remise) then pcall(function() mr.Active = true end) end").unwrap();
        assert!(defige < essai && essai < refige && refige < regler.find("local okA, actif = pcall(function() return mr.Active end)").unwrap());
        // Aucune sortie entre le défigeage et le refigeage : chaque `return 'err …'` est avant l'un ou après l'autre.
        for (i, _) in regler.match_indices("return 'err") {
            assert!(i < defige || i > refige, "une sortie entre le défigeage et le refigeage");
        }
        assert!(!s.contains('\r'));
    }

    /// Lot 0.261.2 (essai de Seb, Batman Arkham Knight, entrée « 4 Bytes ») : `mr.NumericalValue = n` écrivait 0 sans
    /// erreur. Le script écrit par `Value` (la voie de la saisie dans Cheat Engine), un entier sans décimale pour un type
    /// entier, RELIT ; raté : l'ancienne valeur est remise PUIS relue ; la ligne n'est refigée que sur la demandée ou
    /// l'ancienne (sinon `err ecriture_perdue`, laissée libre) ; un entier hors des bornes : `err bornes`.
    #[test]
    fn le_script_ecrit_une_valeur_par_value_et_la_relit() {
        let s = SCRIPT_AUTORUN;
        let regler = &s[s.find("local function regler(").unwrap()..s.find("local function nombreSur(").unwrap()];
        assert!(!s.contains("function() mr.NumericalValue ="), "NumericalValue n'est jamais écrit");
        // Les types entiers : les noms exacts de celua.txt (firstScan) et de NOMBRES.
        assert!(s.contains("local ENTIERS = { vtByte = true, vtWord = true, vtDword = true, vtQword = true }"));
        assert!(s.contains("local BITS = { vtByte = 8, vtWord = 16, vtDword = 32, vtQword = 64 }"));
        assert!(regler.contains("if math.type(n) == 'integer' then\n        voulu = n\n      else\n        voulu = math.floor(n + 0.5)"));
        assert!(regler.contains("texte = string.format('%d', voulu)"));
        // Les bornes connues AVANT : refus avant toute lecture de l'ancienne valeur et tout défigeage.
        let bornes = regler.find("if not dansLesBornes(vt, voulu, signee(mr)) then\n        return 'err bornes'").unwrap();
        // L'ancienne valeur (texte ET nombre) lue AVANT de défiger ; relire après l'écriture ; un flottant réessaie à la
        // virgule ; la remise est RELUE ; refige conditionnel ; puis les réponses dans cet ordre.
        let avant = regler.find("local okV, avant = pcall(function() return mr.Value end)").unwrap();
        let avant_n = regler.find("local okN, avantNombre = pcall(function() return mr.NumericalValue end)").unwrap();
        let defige = regler.find("if fige then pcall(function() mr.Active = false end) end").unwrap();
        let ecrit = regler.find("pcall(function() mr.Value = texte end)").unwrap();
        let relu = regler.find("local bien = ecritBien(mr, vt, voulu)").unwrap();
        let virgule = regler.find("pcall(function() mr.Value = (texte:gsub('%.', ',')) end)").unwrap();
        let replie = regler.find("local horsBornes = not bien and ENTIERS[vt] and replie(mr, vt, voulu)").unwrap();
        let remise = regler.find("pcall(function() mr.Value = avant end)").unwrap();
        let relue = regler.find("remise = ecritBien(mr, vt, avantNombre)").unwrap();
        let texte = regler.find("remise = okR and relu == avant").unwrap();
        let refige = regler.find("if fige and (bien or remise) then pcall(function() mr.Active = true end) end").unwrap();
        let perdue = regler.find("if not bien and not remise then\n      return 'err ecriture_perdue'").unwrap();
        let hors = regler.find("if horsBornes then\n      return 'err bornes'").unwrap();
        let erreur = regler.find("if not bien then\n      return 'err ecriture'").unwrap();
        let ordre = [bornes, avant, avant_n, defige, ecrit, relu, virgule, replie, remise, relue, texte, refige, perdue, hors, erreur];
        assert!(ordre.windows(2).all(|w| w[0] < w[1]), "{ordre:?}");
        assert!(regler.contains("if not bien and not ENTIERS[vt] then") && regler.contains("if not bien and okV and type(avant) == 'string' then"));
        assert_eq!(regler.matches("mr.Active = true").count(), 1, "un seul refigeage, conditionnel");
        // La relecture : exacte pour un entier, à la précision du type pour un flottant ; illisible = raté.
        let relire = &s[s.find("local function ecritBien(").unwrap()..s.find("local function regler(").unwrap()];
        assert!(relire.contains("return mr.NumericalValue end") && relire.contains("if not ok or type(n) ~= 'number' then"));
        assert!(relire.contains("return n == voulu") && relire.contains("if vt == 'vtSingle' then"));
        // Les bornes : signé, non signé, ou prudent (signe illisible) ; le repli d'un multiple de 2^b.
        assert!(relire.contains("local ok, s = pcall(function() return mr.ShowAsSigned end)"));
        assert!(relire.contains("return signe ~= false or voulu >= 0") && relire.contains("local bas, haut = -(m // 2), m - 1"));
        assert!(relire.contains("return relu ~= nil and relu ~= voulu and (relu - voulu) % (1 << b) == 0"));
        // La trame `valeur` : les bornes de `canal_ce::nombre_sur` (15 chiffres, 6 décimales), plus de plafond à 32.
        assert!(s.contains("if idv and nombreSur(nombre) then") && !s.contains("#nombre <= 32"));
        assert!(s.contains("return ent ~= nil and #ent <= 15 and (dec == nil or #dec <= 6)"));
    }

    /// Lot 0.261.2 : le harnais `fixtures/cheatengine/harnais_regler.lua` rejoué sur le VRAI `frogtend.lua` avec le Lua
    /// 5.3 livré avec Cheat Engine (`lua53-64.dll`, chargée seule : Cheat Engine n'est PAS lancé, aucun jeu touché).
    /// Chemin : la variable `FROGTEND_LUA53_DLL`, sinon `C:\Program Files\Cheat Engine\lua53-64.dll` ; absente, le test
    /// le dit et s'arrête sans échouer. À lancer SEUL, par son nom exact :
    /// `cargo test --lib cheatengine::tests::le_harnais_lua_rejoue_regler_avec_le_lua_de_cheat_engine -- --ignored --exact`.
    #[cfg(windows)]
    #[test]
    #[ignore = "charge lua53-64.dll de Cheat Engine : à lancer seul, par son nom exact"]
    fn le_harnais_lua_rejoue_regler_avec_le_lua_de_cheat_engine() {
        use std::ffi::{c_char, c_int, c_void, CStr, CString};
        use windows::core::{PCSTR, PCWSTR};
        use windows::Win32::Foundation::FreeLibrary;
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        let chemin = std::env::var("FROGTEND_LUA53_DLL").unwrap_or_else(|_| r"C:\Program Files\Cheat Engine\lua53-64.dll".into());
        if !Path::new(&chemin).is_file() {
            eprintln!("lua53-64.dll absente ({chemin}) : harnais sauté");
            return;
        }
        let harnais = include_str!("../fixtures/cheatengine/harnais_regler.lua");
        let coupe = SCRIPT_AUTORUN.find("local fichier = getCheatEngineDir()").unwrap();
        let code = CString::new(format!("{}\n{harnais}", &SCRIPT_AUTORUN[..coupe])).unwrap();
        let entier = CString::new(SCRIPT_AUTORUN).unwrap();
        let large: Vec<u16> = chemin.encode_utf16().chain([0]).collect();
        // SAFETY : la DLL est le Lua 5.3 officiel (API C de Lua 5.3 : luaL_newstate, luaL_openlibs, luaL_loadstring,
        // lua_pcallk, lua_tolstring, lua_close) ; chaque adresse vient de GetProcAddress et est appelée avec la signature
        // documentée par lua.h / lauxlib.h ; l'état est fermé avant de libérer la DLL.
        unsafe {
            let h = LoadLibraryW(PCWSTR(large.as_ptr())).expect("LoadLibraryW");
            let f = |nom: &[u8]| GetProcAddress(h, PCSTR(nom.as_ptr())).unwrap_or_else(|| panic!("{}", String::from_utf8_lossy(nom)));
            let nouvel: extern "C" fn() -> *mut c_void = std::mem::transmute(f(b"luaL_newstate\0"));
            let libs: extern "C" fn(*mut c_void) = std::mem::transmute(f(b"luaL_openlibs\0"));
            let charger: extern "C" fn(*mut c_void, *const c_char) -> c_int = std::mem::transmute(f(b"luaL_loadstring\0"));
            let appeler: extern "C" fn(*mut c_void, c_int, c_int, c_int, isize, *const c_void) -> c_int = std::mem::transmute(f(b"lua_pcallk\0"));
            let texte: extern "C" fn(*mut c_void, c_int, *mut usize) -> *const c_char = std::mem::transmute(f(b"lua_tolstring\0"));
            let fermer: extern "C" fn(*mut c_void) = std::mem::transmute(f(b"lua_close\0"));
            let erreur = |l: *mut c_void| {
                let p = texte(l, -1, std::ptr::null_mut());
                if p.is_null() { "?".to_string() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
            };
            // 1. Le script entier compile (syntaxe Lua 5.3).
            let l = nouvel();
            let r = charger(l, entier.as_ptr());
            let message = if r != 0 { erreur(l) } else { String::new() };
            fermer(l);
            assert_eq!(r, 0, "syntaxe de frogtend.lua : {message}");
            // 2. Les fonctions du script + le harnais : chaque cas vérifié (une erreur Lua = un cas raté).
            let l = nouvel();
            libs(l);
            let mut r = charger(l, code.as_ptr());
            if r == 0 {
                r = appeler(l, 0, 0, 0, 0, std::ptr::null());
            }
            let message = if r != 0 { erreur(l) } else { String::new() };
            fermer(l);
            let _ = FreeLibrary(h);
            assert_eq!(r, 0, "harnais : {message}");
        }
    }

    /// Lot 0.261.1 (essai de Seb, KCD) : une valeur « ?? » est dite ILLISIBLE par le script lui-même (option « i »),
    /// jamais devinée par l'écran ; elle ne se règle pas ; et le drapeau n'entre jamais dans une trame par erreur.
    #[test]
    fn le_script_dit_une_valeur_illisible_par_un_drapeau() {
        let s = SCRIPT_AUTORUN;
        let valeur_de = &s[s.find("local function valeurDe(mr, vt)").unwrap()..s.find("-- Dans le fil principal : la liste des entrées").unwrap()];
        // « ?? » de Cheat Engine 7.7, NumericalValue nil (celua.txt), un nombre non fini, une lecture qui échoue.
        // Relecture LANCEMENT M1/M2 : un texte n'est illisible que s'il vaut « ?? » ; un nombre à virgule française reste
        // lisible (tonumber de la valeur avec un point, gsub entre parenthèses).
        assert!(valeur_de.contains("local numerique = NOMBRES[vt or ''] == true and not hexa"));
        assert!(valeur_de.contains("nu == '??' or (numerique and (nu:find('??', 1, true) ~= nil or tonumber((nu:gsub(',', '.'))) == nil))"));
        assert!(valeur_de.contains("local fini = n == n and n ~= math.huge and n ~= -math.huge"));
        assert!(valeur_de.contains("if not okV then return '', true end"));
        // La liste porte le drapeau dans les options (que le cœur accepte : a, d, h, x, i).
        assert!(s.contains("valeur, illisible = valeurDe(mr, vt)") && s.contains("options(mr) .. (illisible and 'i' or '')"));
        // Régler : refusé sur une valeur illisible, AVANT de défiger quoi que ce soit.
        let regler = &s[s.find("local function regler(").unwrap()..s.find("local function surLeJeu(").unwrap()];
        let refus = regler.find("if illisibleAvant then\n      return 'err illisible'").unwrap();
        assert!(refus < regler.find("local okF, fige").unwrap());
        // valeurDe rend deux valeurs : dans une trame, entre parenthèses (sinon le booléen casserait table.concat).
        assert!(regler.contains("(valeurDe(mr, vt)) }, '\\t')"));
        assert!(!s.contains("valeurDe(mr) }") && !s.contains("valeurDe(mr)\n"), "aucun appel à l'ancienne forme");
    }

    /// `luac -p` (syntaxe Lua). Ignoré par défaut : `luac` n'est pas installé sur ce PC ; lancé exprès
    /// (`--ignored`), il ÉCHOUE si aucun `luac` n'est trouvé (jamais un succès silencieux).
    #[test]
    #[ignore = "luac absent de ce PC : à lancer avec --ignored sur un PC où luac est installé"]
    fn le_script_autorun_a_une_syntaxe_lua_valide() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("frogtend.lua");
        std::fs::write(&f, SCRIPT_AUTORUN).unwrap();
        for outil in ["luac5.4", "luac54", "luac", "luac5.3"] {
            let Ok(o) = crate::lancement::outil_sans_fenetre(outil).arg("-p").arg(&f).output() else { continue };
            assert!(o.status.success(), "{outil} : {}", String::from_utf8_lossy(&o.stderr));
            return;
        }
        panic!("aucun luac trouvé : la syntaxe Lua n'est PAS vérifiée");
    }

    #[test]
    fn seule_une_table_du_dossier_des_tables_du_jeu_est_acceptee() {
        let d = tempfile::tempdir().unwrap();
        let tables = dossier_tables(&d.path().join("Frogtend"));
        assert!(tables.ends_with("Frogtend/tables"));
        std::fs::create_dir_all(tables.join("sous")).unwrap();
        std::fs::write(tables.join("Dune.CT"), b"<CheatTable/>").unwrap();
        std::fs::write(tables.join("sous/Autre.ct"), b"<CheatTable/>").unwrap();
        std::fs::write(tables.join("Dune.CETRAINER"), b"x").unwrap();
        std::fs::write(d.path().join("Dehors.CT"), b"<CheatTable/>").unwrap();
        assert_eq!(table_dans(&tables, "Dune.CT").unwrap(), tables.join("Dune.CT"));
        assert!(table_dans(&tables, "sous/Autre.ct").is_ok());
        for refuse in ["Dune.CETRAINER", "../Dehors.CT", "Absente.CT", "C:/Dehors.CT", "sous\\Autre.ct", "sous", ""] {
            assert!(table_dans(&tables, refuse).is_err(), "{refuse}");
        }
        let absolu = d.path().join("Dehors.CT").to_string_lossy().to_string();
        assert!(table_dans(&tables, &absolu).is_err(), "un chemin absolu");
        assert!(table_dans(Path::new("relatif"), "Dune.CT").is_err(), "dossier relatif");
        let e = table_dans(&tables, "../Dehors.CT").unwrap_err().to_string();
        assert!(e.contains("pas là où Frogtend range les tables") && !e.contains(&*d.path().to_string_lossy()), "{e}");
    }

    /// Un dossier de tables qui passe par une jonction : refusé (jamais suivi).
    #[cfg(windows)]
    #[test]
    fn une_table_derriere_une_jonction_est_refusee() {
        let d = tempfile::tempdir().unwrap();
        let vrai = d.path().join("vrai");
        std::fs::create_dir_all(&vrai).unwrap();
        std::fs::write(vrai.join("Dune.CT"), b"<CheatTable/>").unwrap();
        let tables = d.path().join("tables");
        let ok = crate::lancement::outil_sans_fenetre("cmd").args(["/C", "mklink", "/J"]).arg(&tables).arg(&vrai).output().is_ok_and(|o| o.status.success());
        if !ok {
            return; // pas de jonction possible ici : rien à vérifier
        }
        assert!(table_dans(&tables, "Dune.CT").is_err());
        let _ = std::fs::remove_dir(&tables);
    }

    #[test]
    fn un_cheat_engine_qui_exige_l_administrateur_se_dit_clairement() {
        let e = erreur_de_lancement(Some(740)).to_string();
        assert!(e.contains("Cette version de Cheat Engine demande les droits administrateur") && e.contains("ne la lance pas"), "{e}");
        assert!(e.contains("Installe celle de Firehouse depuis « 🎯 Triches et mods ▸ 🎯 Triches »") && !e.contains("Réinstalle"), "{e}");
        assert!(erreur_de_lancement(Some(2)).to_string().contains("code 2"));
        assert!(erreur_de_lancement(None).to_string().contains("code 0"));
    }

    #[test]
    fn la_reponse_sans_sauvegarde_est_retenue_par_jeu() {
        let d = tempfile::tempdir().unwrap();
        // Revue 07/12 (U4) : le refus du cœur n'est jamais une question (le toast n'a pas de bouton pour répondre).
        assert!(!SANS_REPONSE.contains('?') && SANS_REPONSE.contains("rien n'est lancé"));
        assert!(!sans_sauvegarde_retenu(d.path(), 110));
        regler_sans_sauvegarde(d.path(), 110, true).unwrap();
        assert!(sans_sauvegarde_retenu(d.path(), 110) && !sans_sauvegarde_retenu(d.path(), 111));
        // Jamais mêlée à celle des trainers.
        assert!(!crate::trainers::sans_sauvegarde_retenu(d.path(), 110));
        regler_sans_sauvegarde(d.path(), 110, false).unwrap();
        assert!(!sans_sauvegarde_retenu(d.path(), 110));
        std::fs::write(fichier_reglages(d.path()), b"pas du json").unwrap();
        assert!(!sans_sauvegarde_retenu(d.path(), 110), "illisible : non");
    }

    /// Le verrou des tests qui touchent au Cheat Engine en cours (un seul à la fois).
    static SEUL: Mutex<()> = Mutex::new(());

    /// Un faux Cheat Engine : `obeit` (se ferme à la demande polie), `survit` (même forcé).
    struct Faux {
        vivant: std::sync::Arc<std::sync::atomic::AtomicBool>,
        obeit: bool,
        survit: bool,
        polies: std::sync::Arc<std::sync::atomic::AtomicUsize>,
        forcees: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl ProcessusCe for Faux {
        fn pid(&self) -> u32 {
            4242
        }
        fn pids(&self) -> Vec<u32> {
            if self.vivant.load(std::sync::atomic::Ordering::SeqCst) { vec![4242, 4243] } else { vec![] }
        }
        fn vivant(&mut self) -> bool {
            self.vivant.load(std::sync::atomic::Ordering::SeqCst)
        }
        fn demander_fermeture(&mut self) -> usize {
            self.polies.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if self.obeit {
                self.vivant.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            1
        }
        fn terminer(&mut self, _attente: Duration) -> bool {
            self.forcees.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if !self.survit {
                self.vivant.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            !self.vivant.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    struct Temoin {
        vivant: std::sync::Arc<std::sync::atomic::AtomicBool>,
        polies: std::sync::Arc<std::sync::atomic::AtomicUsize>,
        forcees: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl Temoin {
        fn vit(&self) -> bool {
            self.vivant.load(std::sync::atomic::Ordering::SeqCst)
        }
        fn polies(&self) -> usize {
            self.polies.load(std::sync::atomic::Ordering::SeqCst)
        }
        fn forcees(&self) -> usize {
            self.forcees.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    fn faux(obeit: bool, survit: bool) -> (Box<dyn ProcessusCe>, Temoin) {
        let t = Temoin { vivant: std::sync::Arc::new(true.into()), polies: Default::default(), forcees: Default::default() };
        (Box::new(Faux { vivant: t.vivant.clone(), obeit, survit, polies: t.polies.clone(), forcees: t.forcees.clone() }), t)
    }

    /// Les tests n'attendent pas 5 s.
    const VITE: Duration = Duration::from_millis(150);

    /// Vide l'état laissé par un test précédent (jamais un vrai processus ici).
    fn vider() {
        let _ = fermer_tout(VITE);
    }

    #[test]
    fn cheat_engine_se_ferme_poliment_avec_sa_partie() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        vider();
        let n = 9_000_001;
        let (p, t) = faux(true, false);
        assert_eq!(inscrire(n, p, PathBuf::from("ce"), "Seb".into(), VITE), Inscription::Inscrit);
        assert!(ouvert_sur(n) && !ouvert_sur(n + 1) && !ouvert_ailleurs(n));
        assert!(ouvert_ailleurs(n + 1), "pour une autre partie, il est encore ouvert");
        // Une autre partie qui finit n'y touche pas.
        assert_eq!(fermer(n + 1, VITE), FinCheatEngine::PasLance);
        assert!(t.vit());
        // La fin de SA partie : la demande polie (WM_CLOSE) suffit, jamais forcé.
        assert_eq!(fermer(n, VITE), FinCheatEngine::Ferme);
        assert!(!t.vit() && (t.polies(), t.forcees()) == (1, 0) && !ouvert_sur(n));
        assert_eq!(fermer(n, VITE), FinCheatEngine::PasLance, "une seule fois");
        // Fermé par la personne avant la fin : « fermé », rien demandé.
        let (p, t) = faux(true, false);
        inscrire(n + 2, p, PathBuf::from("ce"), "Seb".into(), VITE);
        t.vivant.store(false, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(fermer(n + 2, VITE), FinCheatEngine::Ferme);
        assert_eq!(t.polies(), 0);
    }

    /// Relecture LANCEMENT (I3) : fermé depuis le menu pour être rouvert, la partie n'est PAS notée finie (un nouveau
    /// branchement reste possible) ; qui ne se ferme pas reste celui de la partie, jamais tué.
    #[test]
    fn fermer_pour_rouvrir_garde_la_partie_et_ne_tue_jamais() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        vider();
        let n = 9_000_301;
        let (p, t) = faux(true, false);
        assert_eq!(inscrire(n, p, PathBuf::from("ce"), "Seb".into(), VITE), Inscription::Inscrit);
        assert_eq!(fermer_pour_rouvrir(n + 1, VITE), FinCheatEngine::PasLance, "une autre partie");
        assert_eq!(fermer_pour_rouvrir(n, VITE), FinCheatEngine::Ferme);
        assert!(!t.vit() && (t.polies(), t.forcees()) == (1, 0) && !ouvert_sur(n));
        // La partie n'est pas finie : un nouveau Cheat Engine s'y inscrit.
        let (p, _t2) = faux(true, false);
        assert_eq!(inscrire(n, p, PathBuf::from("ce"), "Seb".into(), VITE), Inscription::Inscrit);
        vider();
        // Il ne se ferme pas : toujours celui de la partie, rien de tué.
        let (p, t) = faux(false, false);
        inscrire(n + 2, p, PathBuf::from("ce"), "Seb".into(), VITE);
        assert_eq!(fermer_pour_rouvrir(n + 2, VITE), FinCheatEngine::ResteOuvert);
        assert!(t.vit() && t.forcees() == 0 && ouvert_sur(n + 2));
        vider();
    }

    /// Revue du 07/12 (L3) : il ne se ferme pas à la demande polie (« enregistrer la table ? ») : JAMAIS tué en fin de
    /// partie ; gardé, dit ; fermé de force seulement par « Fermer Cheat Engine » ou la sortie de Frogtend.
    #[test]
    fn un_cheat_engine_qui_ne_se_ferme_pas_n_est_jamais_tue_en_fin_de_partie() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        vider();
        let n = 9_000_201;
        let (p, t) = faux(false, false);
        inscrire(n, p, PathBuf::from("ce"), "Seb".into(), VITE);
        assert_eq!(fermer(n, VITE), FinCheatEngine::ResteOuvert);
        assert!(t.vit() && t.polies() == 1 && t.forcees() == 0, "rien de tué");
        // Toujours tenu : un nouveau branchement est refusé tant qu'il vit (jamais deux).
        assert!(ouvert_ailleurs(n + 1));
        // « Fermer Cheat Engine » : forcé, par son job.
        assert!(fermer_restes(VITE));
        assert!(!t.vit() && t.forcees() == 1 && !ouvert_ailleurs(n + 1));
        // Un survivant même forcé : gardé (jamais lâché vivant), « pas fermé ».
        let (p, t) = faux(false, true);
        inscrire(n + 1, p, PathBuf::from("ce"), "Seb".into(), VITE);
        assert_eq!(fermer(n + 1, VITE), FinCheatEngine::ResteOuvert);
        assert!(!fermer_restes(VITE));
        assert!(t.vit() && ouvert_ailleurs(n + 2));
        // Fermé par la personne : oublié.
        t.vivant.store(false, std::sync::atomic::Ordering::SeqCst);
        assert!(!ouvert_ailleurs(n + 2));
        assert!(fermer_restes(VITE));
    }

    #[test]
    fn un_cheat_engine_d_une_partie_deja_finie_est_referme_aussitot() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        vider();
        let n = 9_000_101;
        assert_eq!(fermer(n, VITE), FinCheatEngine::PasLance);
        let (p, t) = faux(true, false);
        assert_eq!(inscrire(n, p, PathBuf::from("ce"), "Seb".into(), VITE), Inscription::PartieFinie { reste_ouvert: false });
        assert!(!t.vit() && !ouvert_sur(n));
        // Il refuse de se fermer : gardé (jamais lâché vivant), dit.
        let (p, t) = faux(false, false);
        assert_eq!(inscrire(n, p, PathBuf::from("ce"), "Seb".into(), VITE), Inscription::PartieFinie { reste_ouvert: true });
        assert!(t.vit() && t.forcees() == 0 && ouvert_ailleurs(n + 9));
        // Un ancien encore retenu n'est pas lâché par le suivant : il passe dans les restes.
        let (a, ta) = faux(false, false);
        inscrire(n + 1, a, PathBuf::from("ce"), "Seb".into(), VITE);
        let (b, tb) = faux(false, false);
        inscrire(n + 2, b, PathBuf::from("ce2"), "Léa".into(), VITE);
        assert!(ta.vit() && tb.vit() && ta.forcees() == 0);
        // Frogtend se ferme : tout est fermé de force, et de quoi ranger les réglages de chaque profil (sans doublon).
        let r = fermer_tout(VITE);
        assert_eq!(r, vec![(PathBuf::from("ce2"), "Léa".to_string()), (PathBuf::from("ce"), "Seb".to_string())]);
        assert!(!t.vit() && !ta.vit() && !tb.vit());
        assert!(fermer_tout(VITE).is_empty());
    }

    /// Revue du 07/12 (L4) : jamais rangé tant qu'un processus de Cheat Engine vit dans son dossier (relevé par le
    /// dossier, sur une clé d'ESSAI ; le programme est une copie de `ping`, sans fenêtre).
    #[cfg(windows)]
    #[test]
    fn les_reglages_ne_se_rangent_pas_tant_que_cheat_engine_vit() {
        use std::os::windows::process::CommandExt;
        let cle = format!(r"HKCU\Software\FrogtendEssaiRangement{}", std::process::id());
        let d = tempfile::tempdir().unwrap();
        assert!(reg(&["add", &cle, "/v", "Theme", "/t", "REG_SZ", "/d", "sombre", "/f"]).unwrap().status.success());
        let systeme = std::env::var("SystemRoot").unwrap_or_else(|_| "C:/Windows".into());
        let ping = d.path().join("cheatengine-essai.exe");
        std::fs::copy(Path::new(&systeme).join("System32").join("PING.EXE"), &ping).unwrap();
        let mut enfant = std::process::Command::new(&ping)
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .creation_flags(0x0800_0000)
            .spawn()
            .unwrap();
        // Il vit (le relevé du dossier le voit) : rien n'est rangé, la clé reste.
        let debut = std::time::Instant::now();
        while crate::lancement::processus_du_dossier(d.path()).is_empty() && debut.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!ranger_si_ferme(&cle, d.path(), "Seb").unwrap());
        assert!(cle_existe(&cle) && !fichier_du_profil(d.path(), "Seb").exists());
        let _ = enfant.kill();
        let _ = enfant.wait();
        let debut = std::time::Instant::now();
        while !crate::lancement::processus_du_dossier(d.path()).is_empty() && debut.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
        // Fermé : rangé dans le profil, la clé quitte le registre.
        assert!(ranger_si_ferme(&cle, d.path(), "Seb").unwrap());
        assert!(!cle_existe(&cle) && fichier_du_profil(d.path(), "Seb").is_file());
        let _ = reg(&["delete", &cle, "/f"]);
    }

    #[test]
    fn le_branchement_se_juge_a_la_lecture_du_fichier_avant_son_expiration() {
        use std::cell::Cell;
        let essai = |lu_a: Option<Duration>, ce_meurt_a: Option<Duration>, partie_finie_a: Option<Duration>| {
            let h = Horloge(Cell::new(Duration::ZERO));
            let present = || lu_a.is_none_or(|t| h.0.get() < t);
            let vivant = || ce_meurt_a.is_none_or(|t| h.0.get() < t);
            let en_cours = || partie_finie_a.is_none_or(|t| h.0.get() < t);
            let v = VueBranchement { fichier_present: &present, ce_vivant: &vivant, en_cours: &en_cours };
            (attendre_branchement(&v, &h), h.0.get())
        };
        assert_eq!(essai(Some(Duration::from_secs(2)), None, None).0, Branchement::Branche);
        assert_eq!(essai(Some(Duration::from_secs(VALIDITE_LANCEMENT_S - 3)), None, None).0, Branchement::Branche);
        // Lu au bord de l'expiration ou après : jamais annoncé branché.
        assert_eq!(essai(Some(Duration::from_secs(VALIDITE_LANCEMENT_S)), None, None).0, Branchement::PasBranche);
        // Jamais lu : abandon après l'expiration (le script le refuserait désormais).
        let (b, t) = essai(None, None, None);
        assert_eq!(b, Branchement::PasBranche);
        assert!(t >= Duration::from_secs(VALIDITE_LANCEMENT_S + 2) && t < Duration::from_secs(VALIDITE_LANCEMENT_S + 3), "{t:?}");
        // Cheat Engine fermé avant de lire : pas branché, sans attendre.
        let (b, t) = essai(None, Some(Duration::from_secs(1)), None);
        assert!(b == Branchement::PasBranche && t < Duration::from_secs(2));
        assert_eq!(essai(None, None, Some(Duration::from_secs(1))).0, Branchement::PartieFinie);
        assert!(PAS_BRANCHE.contains("ne s'est pas branché"));
    }

    /// Une horloge de test : elle avance seule.
    struct Horloge(std::cell::Cell<Duration>);

    impl crate::trainers::Horloge for Horloge {
        fn dormir(&self, d: Duration) {
            self.0.set(self.0.get() + d);
        }
        fn ecoule(&self) -> Duration {
            self.0.get()
        }
    }

    #[test]
    fn le_premier_plan_revient_au_jeu_sauf_menu_ouvert_ou_partie_finie() {
        use std::cell::Cell;
        let essai = |fenetre_apres: Option<Duration>, en_cours: bool, menu: bool| {
            let h = Horloge(Cell::new(Duration::ZERO));
            let rendu = Cell::new(0);
            let fenetre = || fenetre_apres.is_some_and(|t| h.0.get() >= t);
            let en = || en_cours;
            let m = || menu;
            let r = || {
                rendu.set(rendu.get() + 1);
                true
            };
            let v = VuePremierPlan { fenetre_ce: &fenetre, en_cours: &en, menu_ou_fige: &m, rendre: &r };
            let issue = rendre_premier_plan(&v, &h);
            (issue, rendu.get(), h.0.get())
        };
        let (i, n, t) = essai(Some(Duration::from_secs(2)), true, false);
        assert_eq!((i, n), (PremierPlan::Rendu, 1));
        assert!(t >= Duration::from_secs(2) + APRES_FENETRE && t < Duration::from_secs(5), "{t:?}");
        // Pas de fenêtre vue : rendu quand même après l'attente bornée (le jeu ne reste pas derrière).
        let (i, n, t) = essai(None, true, false);
        assert_eq!((i, n), (PremierPlan::Rendu, 1));
        assert!(t <= ATTENTE_FENETRE + APRES_FENETRE + Duration::from_millis(250));
        assert_eq!(essai(Some(Duration::ZERO), true, true).0, PremierPlan::Laisse);
        assert_eq!(essai(Some(Duration::ZERO), true, true).1, 0);
        assert_eq!(essai(Some(Duration::from_secs(1)), false, false), (PremierPlan::PartieFinie, 0, Duration::ZERO));
    }

    /// Sur une clé d'ESSAI (jamais celle de Cheat Engine), retirée à la fin.
    #[test]
    fn la_cle_va_et_vient_par_profil_sans_jamais_rien_perdre() {
        let cle = format!(r"HKCU\Software\FrogtendEssai{}", std::process::id());
        let d = tempfile::tempdir().unwrap();
        let ajouter = |nom: &str, v: &str| assert!(reg(&["add", &cle, "/v", nom, "/t", "REG_SZ", "/d", v, "/f"]).unwrap().status.success());
        let lire = |nom: &str| String::from_utf8_lossy(&reg(&["query", &cle, "/v", nom]).unwrap().stdout).to_string();

        // Une clé d'avant Frogtend : gardée à part, puis retirée.
        ajouter("Origine", "seb");
        preparer(&cle, d.path(), "Seb").unwrap();
        assert!(!lire("Origine").contains("seb"), "la clé d'avant est retirée (seules les réponses de premier lancement restent)");
        assert!(lire("First Time User").contains("0x0"));
        assert!(d.path().join(".frogtend-sauvegardes/registre-avant-frogtend.reg").is_file());

        // Seb règle Cheat Engine ; à la fermeture, ses réglages vont dans son profil.
        ajouter("Theme", "sombre");
        ranger(&cle, d.path(), "Seb").unwrap();
        assert!(!cle_existe(&cle));
        assert!(fichier_du_profil(d.path(), "Seb").is_file());

        // Léa : pas de réglages à elle → seulement les réponses de premier lancement ; ceux de Seb ne la suivent pas.
        preparer(&cle, d.path(), "Léa").unwrap();
        assert!(!lire("Theme").contains("sombre"));
        assert!(lire("First Time User").contains("0x0"));
        let ceshare = format!(r"{cle}\ceshare");
        let enabled = || String::from_utf8_lossy(&reg(&["query", &ceshare, "/v", "enabled"]).unwrap().stdout).to_string();
        assert!(enabled().contains("REG_SZ    0"), "{}", enabled());
        ranger(&cle, d.path(), "Léa").unwrap();
        // Seb revient : ses réglages reviennent.
        preparer(&cle, d.path(), "Seb").unwrap();
        assert!(lire("Theme").contains("sombre"));
        // Les réponses ne sont posées qu'UNE fois par profil : un choix fait ensuite est respecté.
        assert!(reg(&["add", &ceshare, "/v", "enabled", "/t", "REG_SZ", "/d", "1", "/f"]).unwrap().status.success());
        ranger(&cle, d.path(), "Seb").unwrap();
        preparer(&cle, d.path(), "Seb").unwrap();
        assert!(enabled().contains("REG_SZ    1"), "{}", enabled());
        // Une valeur perdue (lancement raté avant le rangement) est reposée, même avec le témoin.
        assert!(reg(&["delete", &ceshare, "/v", "enabled", "/f"]).unwrap().status.success());
        ranger(&cle, d.path(), "Seb").unwrap();
        preparer(&cle, d.path(), "Seb").unwrap();
        assert!(enabled().contains("REG_SZ    0"), "{}", enabled());
        ranger(&cle, d.path(), "Seb").unwrap();
        assert!(!cle_existe(&cle));

        // Retirer sans preuve est refusé.
        ajouter("X", "1");
        assert!(retirer(&cle, &d.path().join("absent.reg")).is_err());
        assert!(cle_existe(&cle));
        let _ = reg(&["delete", &cle, "/f"]);
    }
}
