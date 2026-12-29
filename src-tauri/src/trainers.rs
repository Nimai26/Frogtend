//! M5a (04/12) : les TRAINERS FLiNG (contrat 1.63, lot 4a, § J et § J bis ; Firehouse 4.50.0) — ce qui ne dépend ni du
//! réseau ni de Windows : le plan d'un trainer lu et revérifié, les vérifications sur le PC (bits du jeu, signature,
//! .NET Framework), le programme strictement dans le dossier de l'outil, l'attente de la fenêtre du jeu puis du délai,
//! le lancement (normal, ou élevé par Windows) PAR UN TRAIT (les tests ne lancent jamais rien), la fermeture en fin de
//! partie, et les retours `lancement_ok` / `lancement_plante`.
//!
//! Décisions de Seb (04/12, confirmées) : un trainer administrateur est demandé AVANT CHAQUE lancement (question maison,
//! puis l'invite de Windows) ; une exception anti-triche « hors ligne seulement » peut être posée par un admin de
//! Firehouse ; aucune sauvegarde trouvée à mettre à l'abri → « Lancer quand même avec le trainer ? » ; un trainer
//! administrateur est REFUSÉ au canapé (l'invite de Windows s'affiche sur le bureau sécurisé, pas à la manette).
//!
//! Règles : le jeu est toujours lancé normalement (jamais élevé) ; le trainer n'entre JAMAIS dans le suivi de la partie ;
//! il est fermé par son handle (jamais par son nom), jamais une seconde invite de Windows ; un retour n'est noté que si
//! le trainer a été lancé. « runas » n'apparaît que dans `trainers_windows.rs` (gardé par un test).

use crate::erreurs::{Erreur, Resultat};
use crate::nexus_relais::{self as nr, ActionPlan, PlanTrainer, ToucheTrainer, TrainerOutil};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// Au canapé (Taodbox), un trainer administrateur est refusé, dit AVANT (✅ Seb 04/12).
pub const REFUS_CANAPE: &str = "Ce trainer demande une autorisation de Windows qu'on ne donne pas à la manette : lance-le depuis le bureau.";
/// La question maison posée AVANT chaque lancement d'un trainer administrateur (✅ Seb 04/12).
pub const QUESTION_ADMIN: &str = "Ce trainer demande les droits administrateur : Windows va te demander une autorisation. Continuer ?";
/// Aucune sauvegarde trouvée à mettre à l'abri (✅ Seb 04/12).
pub const QUESTION_SANS_SAUVEGARDE: &str = "Frogtend n'a trouvé aucune sauvegarde à mettre à l'abri pour ce jeu. Lancer quand même avec le trainer ?";
/// La personne a répondu Non à Windows (code 1223) : le jeu continue sans le trainer.
pub const AUTORISATION_REFUSEE: &str = "Autorisation refusée : le jeu continue sans le trainer.";
/// Le trainer a survécu à sa fermeture en fin de partie.
pub const RESTE_OUVERT: &str = "Le trainer est resté ouvert : ferme-le.";
/// La fenêtre du jeu n'est jamais apparue dans le temps permis.
pub const FENETRE_JAMAIS_VUE: &str = "La fenêtre du jeu n'est pas apparue à temps : le trainer n'a pas été lancé.";

/// Le plafond TOTAL de l'attente (fenêtre du jeu puis délai), réponse de Frogtend au § J.
pub const ATTENTE_MAX: Duration = Duration::from_secs(nr::DELAI_TRAINER_MAX_S);
/// Le temps laissé au trainer pour se fermer en fin de partie.
pub const ATTENTE_FERMETURE: Duration = Duration::from_secs(5);
/// Au-delà, une partie avec le trainer « a marché » (`lancement_ok`) ; en deçà de `PLANTE_SOUS_S` : `lancement_plante`.
pub const OK_AU_DELA_S: u64 = 120;
pub const PLANTE_SOUS_S: u64 = 60;

/// Le verdict d'un trainer pour la version du jeu, en mots simples (liste fermée du § J ; un autre : prudent).
pub fn verdict_en_mots(v: &str) -> &'static str {
    match v {
        "confirme" => "Confirmé avec ta version du jeu",
        "plage_couvre" => "Sa plage de versions couvre ta version du jeu",
        "trop_ancien" => "Fait pour une version plus ancienne du jeu",
        _ => "Pas encore essayé avec ta version du jeu",
    }
}

/// Le refus d'un trainer dans un jeu à anti-triche (les noms connus ; aucun : sans parenthèses). Le même message pour
/// le trainer seul et pour un trainer fourni par un pack ou par le plan d'un mod (Seb, 08/12 : les trainers restent
/// refusés, même quand les mods sont permis).
pub fn message_anti_triche<S: AsRef<str>>(noms: &[S]) -> String {
    format!("Ce jeu a un anti-triche{} : le trainer n'est pas permis. Un admin de Firehouse peut l'autoriser si le jeu se joue hors ligne. Rien n'est installé ni lancé.", entre_parentheses(noms))
}

/// La variante pour un trainer fourni par un PACK ou par le plan d'un MOD : ce chemin n'honore pas l'exception d'un
/// admin (seul le trainer seul la lit), donc jamais « un admin peut l'autoriser » ; le reste du pack continue.
pub fn message_anti_triche_fourni<S: AsRef<str>>(noms: &[S]) -> String {
    format!("Ce jeu a un anti-triche{} : le trainer n'est pas permis, il n'est pas installé.", entre_parentheses(noms))
}

/// ` (BattlEye, Easy Anti-Cheat)` d'après les noms non vides ; aucun : rien.
fn entre_parentheses<S: AsRef<str>>(noms: &[S]) -> String {
    let noms: Vec<&str> = noms.iter().map(|n| n.as_ref().trim()).filter(|n| !n.is_empty()).collect();
    if noms.is_empty() {
        String::new()
    } else {
        format!(" ({})", noms.join(", "))
    }
}

/// Le refus d'un plan de trainer (`etat: refuse`), en français simple : l'anti-triche nommé (exemple réel Elden Ring),
/// sinon le motif de Firehouse.
pub fn message_refus(plan: &PlanTrainer) -> String {
    let at = plan.anti_triche_lus();
    if !at.is_empty() {
        return message_anti_triche(&at);
    }
    let motif = plan.motif.as_deref().map(str::trim).filter(|m| !m.is_empty() && m.chars().count() <= 300 && !m.contains(['\r', '\n']));
    match motif {
        Some(m) => format!("Firehouse refuse ce trainer : {m}. Rien n'est installé ni lancé."),
        None => "Firehouse refuse ce trainer pour ce jeu. Rien n'est installé ni lancé.".into(),
    }
}

/// Ce que Frogtend retient d'un plan de trainer PRÊT, revérifié.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PlanLu {
    pub cle: String,
    /// Le programme, relatif au dossier de l'outil.
    pub chemin: String,
    pub arguments: Vec<String>,
    pub delai_s: u64,
    pub admin: bool,
    pub touches: Vec<ToucheTrainer>,
    /// Une exception anti-triche « hors ligne seulement » posée par un admin (plan prêt qui porte `anti_triche`).
    pub hors_ligne: bool,
    pub anti_triche: Vec<String>,
    pub avertissements: Vec<nr::AvertissementFh>,
    pub gestes: Vec<String>,
    pub verdict: String,
    /// Le plan demande d'installer le trainer (`installer_outil`).
    pub installer: bool,
}

/// Lit un plan de trainer : `refuse` → le refus dit ; un autre état que `pret` → refus prudent ; prêt : ses actions
/// (seulement `installer_outil` de CE trainer et UN `outil_a_cote` de ce trainer), ses gestes à la main, son exception.
pub fn lire_plan(plan: &PlanTrainer, cle: &str) -> Resultat<PlanLu> {
    if plan.etat == "refuse" {
        return Err(Erreur::Refus(message_refus(plan)));
    }
    if plan.etat != "pret" {
        return Err(Erreur::Refus("Firehouse ne propose pas ce trainer pour l'instant : rien n'est installé ni lancé.".into()));
    }
    let illisible = || Erreur::Refus("Le plan de ce trainer est illisible : rien n'est installé ni lancé.".into());
    let mut installer = false;
    let mut a_cote: Option<nr::OutilACote> = None;
    for a in nr::analyser_actions(&plan.actions)? {
        match a {
            ActionPlan::InstallerOutil(c) if c == cle => installer = true,
            ActionPlan::OutilACote(o) if o.cle == cle && a_cote.is_none() => a_cote = Some(o),
            _ => return Err(illisible()),
        }
    }
    let o = a_cote.ok_or_else(illisible)?;
    let anti_triche = plan.anti_triche_lus();
    Ok(PlanLu {
        cle: cle.to_string(),
        chemin: o.chemin,
        arguments: o.arguments,
        delai_s: o.delai_s,
        admin: o.admin,
        touches: o.touches,
        hors_ligne: !anti_triche.is_empty(),
        anti_triche,
        avertissements: nr::avertissements_lus(&plan.avertissements),
        gestes: nr::gestes_a_la_main(&plan.a_la_main)?,
        verdict: plan.verdict.clone(),
        installer,
    })
}

/// Les touches à montrer : celles du plan, sinon celles du registre (exemples réels : aucune).
pub fn touches(plan: &PlanLu, t: Option<&TrainerOutil>) -> Vec<ToucheTrainer> {
    if !plan.touches.is_empty() {
        return plan.touches.clone();
    }
    t.map(|t| t.touches.clone()).unwrap_or_default()
}

/// Ce que le trainer demande au PC, vérifié par Frogtend (jamais seulement cru).
pub trait PcTrainer: Send + Sync {
    /// Le programme porte-t-il une signature Authenticode VALIDE (quel que soit le signataire) ?
    fn signature_valide(&self, exe: &Path) -> bool;
    /// .NET Framework 4 (4.5 ou plus récent) est-il présent ?
    fn dotnet_present(&self) -> bool;
    /// Lance le programme normalement (jamais par un shell), dans `dossier`, avec ces arguments seulement.
    fn lancer(&self, exe: &Path, dossier: &Path, arguments: &[String]) -> Resultat<Box<dyn ProcessusTrainer>>;
    /// Lance le programme avec les droits que Windows demande (son invite), handle GARDÉ.
    fn lancer_eleve(&self, exe: &Path, dossier: &Path, arguments: &[String]) -> LancementEleve;
}

/// Ce que rend un lancement élevé.
pub enum LancementEleve {
    Lance(Box<dyn ProcessusTrainer>),
    /// La personne a répondu Non à Windows (1223).
    Refuse,
    /// Windows n'a pas pu le lancer (un code, jamais un chemin).
    Impossible(String),
}

/// Le trainer lancé : par son handle (élevé) ou son processus enfant (normal) — jamais par son nom.
pub trait ProcessusTrainer: Send {
    fn pid(&self) -> u32;
    fn vivant(&mut self) -> bool;
    /// Le ferme (TerminateProcess, ou `kill` de l'enfant) et attend au plus `attente` ; vrai s'il est fini.
    fn terminer(&mut self, attente: Duration) -> bool;
}

/// Firehouse ne dit pas (encore) quel est le programme du jeu (`savoir.exe`), ou il n'est pas sur ce PC.
pub const PROGRAMME_INCONNU: &str =
    "Frogtend ne sait pas encore quel est le programme de ce jeu (Firehouse ne l'a pas dit, ou il n'est pas là où il devrait être) : il ne peut pas vérifier que ce trainer va avec lui. Rien n'est installé ni lancé.";

/// Le trainer est fait pour un AUTRE jeu que celui-ci.
pub const AUTRE_JEU: &str = "Ce trainer est fait pour un autre jeu : rien n'est installé ni lancé.";

/// Le trainer posé n'est pas à la révision servie par Firehouse.
pub const A_METTRE_A_JOUR: &str = "Une nouvelle version de ce trainer existe : mets à jour le trainer depuis « 🎯 Triches et mods ▸ 🎯 Triches » du jeu, puis relance.";

/// Vérifie que ce trainer va avec CE jeu sur CE PC : ses bits contre l'en-tête PE du programme du jeu (illisible :
/// refus), .NET Framework présent s'il en a besoin (jamais installé par Frogtend), et sa signature Authenticode valide
/// s'il est annoncé signé (`programme` : le trainer déjà posé ; `None` : vérifiée au lancement).
pub fn verifier_sur_le_pc(t: &TrainerOutil, exe_jeu: Option<&Path>, programme: Option<&Path>, pc: &dyn PcTrainer) -> Resultat<()> {
    let Some(exe_jeu) = exe_jeu else {
        return Err(Erreur::Refus(PROGRAMME_INCONNU.into()));
    };
    match crate::mods_outils::bits_exacts(exe_jeu) {
        None => {
            return Err(Erreur::Refus(
                "Frogtend n'a pas pu lire le programme du jeu pour vérifier qu'il va avec ce trainer (32 ou 64 bits) : rien n'est installé ni lancé.".into(),
            ))
        }
        Some(b) if u64::from(b) != t.bits => {
            return Err(Erreur::Refus(format!("Ce trainer est fait pour un jeu en {} bits, et ton jeu est en {b} bits : il ne marcherait pas. Rien n'est installé ni lancé.", t.bits)))
        }
        Some(_) => {}
    }
    if t.dotnet && !pc.dotnet_present() {
        return Err(Erreur::Refus(
            "Ce trainer a besoin de .NET Framework, qui n'est pas sur ce PC. Frogtend ne l'installe pas : installe-le depuis le site de Microsoft, puis réessaie.".into(),
        ));
    }
    if let (true, Some(p)) = (t.signe, programme) {
        if !pc.signature_valide(p) {
            return Err(Erreur::Refus("La signature de ce trainer n'est pas valable : Frogtend ne le lance pas.".into()));
        }
    }
    Ok(())
}

/// Le programme du trainer, STRICTEMENT dans le dossier de l'outil : chemin relatif sûr (jamais `..`, jamais absolu),
/// aucun lien sur le chemin, un vrai fichier, et (résolu par Windows) toujours sous le dossier de l'outil.
pub fn programme_dans(dossier_outil: &Path, chemin: &str) -> Resultat<PathBuf> {
    let refus = || Erreur::Refus("Le programme du trainer n'est pas là où Frogtend l'a posé : il n'est pas lancé. Réinstalle le trainer.".into());
    if !nr::programme_relatif_sur(chemin) {
        return Err(refus());
    }
    fichier_strictement_dans(dossier_outil, chemin).ok_or_else(refus)
}

/// Un fichier (chemin relatif DÉJÀ jugé sûr par l'appelant) STRICTEMENT dans `dossier` : dossier absolu, aucun lien sur
/// le chemin (ni le dossier lui-même), un vrai fichier, jamais « en ligne seulement », et (résolu par Windows) toujours
/// sous `dossier`. Aussi pour les tables de Cheat Engine (`cheatengine::table_dans`).
pub fn fichier_strictement_dans(dossier: &Path, chemin: &str) -> Option<PathBuf> {
    if !dossier.is_absolute() {
        return None;
    }
    let p = dossier.join(chemin);
    if crate::garde::lien_entre(dossier, &p) || crate::garde::est_un_lien(dossier) {
        return None;
    }
    let m = std::fs::symlink_metadata(&p).ok()?;
    if !m.is_file() || crate::nuage_steam::en_ligne_seulement(&m) {
        return None;
    }
    let (Ok(d), Ok(f)) = (std::fs::canonicalize(dossier), std::fs::canonicalize(&p)) else { return None };
    if !f.starts_with(&d) || f == d {
        return None;
    }
    Some(p)
}

/// Le temps qui s'écoule pendant l'attente (le vrai dort ; celui des tests avance seul).
pub trait Horloge {
    fn dormir(&self, d: Duration);
    fn ecoule(&self) -> Duration;
}

/// L'horloge réelle.
pub struct HorlogeReelle(pub std::time::Instant);

impl Horloge for HorlogeReelle {
    fn dormir(&self, d: Duration) {
        std::thread::sleep(d);
    }
    fn ecoule(&self) -> Duration {
        self.0.elapsed()
    }
}

/// Ce que l'attente sait de la partie : toujours LA MÊME partie en cours, sa fenêtre visible, et rendre le premier plan.
pub struct VuePartie<'a> {
    pub en_cours: &'a (dyn Fn() -> bool + Sync),
    pub fenetre_visible: &'a (dyn Fn() -> bool + Sync),
    pub premier_plan: &'a (dyn Fn() + Sync),
}

/// Ce qu'il faut pour lancer le trainer (préparé et revérifié avant le lancement du jeu).
#[derive(Debug, Clone, PartialEq)]
pub struct ALancer {
    pub numero: u64,
    pub jeu: i64,
    pub programme: PathBuf,
    pub dossier: PathBuf,
    pub arguments: Vec<String>,
    pub delai_s: u64,
    pub admin: bool,
    pub cle: String,
    pub domaine: String,
    pub version_exe: Option<String>,
    pub touches: Vec<ToucheTrainer>,
}

/// L'issue de l'attente et du lancement.
#[derive(Debug, Clone, PartialEq)]
pub enum Issue {
    Lance,
    /// La partie a fini (ou en est devenue une autre) avant le lancement : rien n'est lancé.
    PartieFinie,
    /// Le trainer s'est lancé alors que la partie venait de finir (l'invite de Windows attendait pendant que le jeu se
    /// fermait) : il a été fermé aussitôt ; `reste_ouvert` : il a survécu (« ferme-le »).
    LancePuisFerme { reste_ouvert: bool },
    FenetreJamaisVue,
    /// Non à l'invite de Windows (1223).
    Refuse,
    Impossible(String),
}

/// Le trainer en cours (une seule partie à la fois).
struct EnCours {
    numero: u64,
    processus: Box<dyn ProcessusTrainer>,
    lancement: ALancer,
    /// Quand il a été lancé, et (vu par la surveillance) quand il s'est fermé de lui-même.
    lance_a: std::time::Instant,
    mort_a: Option<std::time::Instant>,
}

/// L'état des trainers : celui en cours, et les numéros des parties déjà FINIES (`fermer` les note sous le même verrou :
/// un trainer qui s'inscrit pour une partie finie est fermé aussitôt, jamais laissé ouvert).
struct Etat {
    en_cours: Option<EnCours>,
    finies: std::collections::VecDeque<u64>,
}

static ETAT: Mutex<Etat> = Mutex::new(Etat { en_cours: None, finies: std::collections::VecDeque::new() });

fn etat() -> std::sync::MutexGuard<'static, Etat> {
    ETAT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Au plus ce nombre de numéros de parties finies retenus.
const FINIES_MAX: usize = 64;

/// La partie `numero` a-t-elle déjà été déclarée finie (sa fin de partie est passée) ?
pub fn partie_finie(numero: u64) -> bool {
    etat().finies.contains(&numero)
}

/// Ferme un trainer qu'on vient de retirer de l'état : `true` s'il est fermé.
fn fermer_processus(p: &mut Box<dyn ProcessusTrainer>, attente: Duration) -> bool {
    !p.vivant() || p.terminer(attente)
}

/// Attend la fenêtre visible du jeu, PUIS `delai_s` (le tout plafonné à 180 s), revérifie que c'est la même partie,
/// lance le trainer (normal, ou élevé si `admin`), le retient pour la fin de la partie, et rend le premier plan au jeu.
/// Une partie finie entre-temps (même PENDANT l'invite de Windows) : le trainer lancé quand même est fermé aussitôt.
pub fn lancer_quand_pret(l: &ALancer, partie: &VuePartie, pc: &dyn PcTrainer, h: &dyn Horloge) -> Issue {
    let en_cours = || (partie.en_cours)() && !partie_finie(l.numero);
    // 1. La fenêtre du jeu (serré au début, espacé ensuite, comme l'écran de lancement).
    loop {
        if !en_cours() {
            return Issue::PartieFinie;
        }
        if (partie.fenetre_visible)() {
            break;
        }
        if h.ecoule() >= ATTENTE_MAX {
            return Issue::FenetreJamaisVue;
        }
        h.dormir(if h.ecoule() < Duration::from_secs(10) { Duration::from_millis(250) } else { Duration::from_secs(1) });
    }
    // 2. Le délai du plan, dans ce qui reste des 180 s, la partie revérifiée chaque seconde.
    let fin = (h.ecoule() + Duration::from_secs(l.delai_s)).min(ATTENTE_MAX);
    while h.ecoule() < fin {
        if !en_cours() {
            return Issue::PartieFinie;
        }
        h.dormir((fin - h.ecoule()).min(Duration::from_secs(1)));
    }
    // 3. Toujours la même partie, juste avant de lancer.
    if !en_cours() {
        return Issue::PartieFinie;
    }
    let p = if l.admin {
        match pc.lancer_eleve(&l.programme, &l.dossier, &l.arguments) {
            LancementEleve::Lance(p) => p,
            LancementEleve::Refuse => return Issue::Refuse,
            LancementEleve::Impossible(c) => return Issue::Impossible(c),
        }
    } else {
        match pc.lancer(&l.programme, &l.dossier, &l.arguments) {
            Ok(p) => p,
            Err(e) => return Issue::Impossible(e.to_string()),
        }
    };
    // 4. Inscrit SOUS le verrou de la fin de partie : une partie déjà finie (l'invite a attendu pendant que le jeu se
    // fermait) → jamais inscrit, fermé tout de suite.
    let mut a_fermer: Vec<Box<dyn ProcessusTrainer>> = Vec::new();
    let mut le_mien: Option<Box<dyn ProcessusTrainer>> = None;
    {
        let mut g = etat();
        // Un trainer d'une partie précédente encore retenu : fermé (jamais deux).
        if let Some(ancien) = g.en_cours.take() {
            a_fermer.push(ancien.processus);
        }
        if g.finies.contains(&l.numero) {
            le_mien = Some(p);
        } else {
            g.en_cours = Some(EnCours { numero: l.numero, processus: p, lancement: l.clone(), lance_a: std::time::Instant::now(), mort_a: None });
        }
    }
    for mut a in a_fermer {
        fermer_processus(&mut a, ATTENTE_FERMETURE);
    }
    // La partie a fini pendant le lancement (vue par la partie elle-même) : le nôtre ressort de l'état, s'il y est encore
    // (sinon la fin de partie s'en est déjà chargée).
    if le_mien.is_none() && !en_cours() {
        let mut g = etat();
        if g.en_cours.as_ref().is_some_and(|e| e.numero == l.numero) {
            le_mien = g.en_cours.take().map(|e| e.processus);
        } else {
            return Issue::PartieFinie;
        }
    }
    if let Some(mut p) = le_mien {
        let ferme = fermer_processus(&mut p, ATTENTE_FERMETURE);
        return Issue::LancePuisFerme { reste_ouvert: !ferme };
    }
    // 5. Le premier plan rendu au jeu (le trainer vient de le prendre).
    (partie.premier_plan)();
    Issue::Lance
}

/// La surveillance du trainer de la partie `numero` (appelée régulièrement) : note l'instant où il s'est fermé de
/// lui-même. Rend `false` quand il n'y a plus rien à surveiller (fermé, ou plus le trainer de cette partie).
pub fn surveiller(numero: u64) -> bool {
    let mut g = etat();
    let Some(e) = g.en_cours.as_mut().filter(|e| e.numero == numero) else { return false };
    if e.mort_a.is_none() && !e.processus.vivant() {
        e.mort_a = Some(std::time::Instant::now());
    }
    e.mort_a.is_none()
}

/// Les touches du trainer de la partie `numero`, seulement s'il tourne encore (la page « 🎯 Trainer » du menu en jeu).
pub fn touches_si_tourne(numero: u64) -> Option<Vec<ToucheTrainer>> {
    let mut g = etat();
    let e = g.en_cours.as_mut().filter(|e| e.numero == numero)?;
    e.processus.vivant().then(|| e.lancement.touches.clone())
}

/// Ce que la fin de partie a fait du trainer.
#[derive(Debug, Clone, PartialEq)]
pub enum FinTrainer {
    /// Aucun trainer lancé pour cette partie.
    PasLance,
    /// Le trainer de la partie : combien de temps il a tourné (jusqu'à sa fermeture par la personne, ou jusqu'à la fin
    /// de la partie), s'il vivait encore à la fin, et s'il a survécu à sa fermeture (« ferme-le »).
    Fin { lancement: ALancer, a_tourne: Duration, vivait_a_la_fin: bool, reste_ouvert: bool },
}

/// À la fin de la partie `numero` (normale ou plantage) : la partie est notée FINIE (sous le verrou : un trainer qui
/// s'inscrirait après sera fermé aussitôt), puis son trainer est fermé par son handle, attente `attente`.
pub fn fermer(numero: u64, attente: Duration) -> FinTrainer {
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
    let Some(mut e) = pris else { return FinTrainer::PasLance };
    let vivait = e.mort_a.is_none() && e.processus.vivant();
    let fin = e.mort_a.unwrap_or_else(std::time::Instant::now);
    let a_tourne = fin.saturating_duration_since(e.lance_a);
    let ferme = !vivait || e.processus.terminer(attente);
    FinTrainer::Fin { lancement: e.lancement, a_tourne, vivait_a_la_fin: vivait, reste_ouvert: !ferme }
}

/// Frogtend se ferme : le trainer en cours est fermé (par son handle), sans rien noter.
pub fn fermer_tout() {
    let pris = etat().en_cours.take();
    if let Some(mut e) = pris {
        fermer_processus(&mut e.processus, ATTENTE_FERMETURE);
    }
}

/// Le retour d'une partie avec le trainer (§ J bis, corrigé par la relecture) : `lancement_ok` seulement si le TRAINER
/// a tourné plus de 120 s ET vivait encore à la fin ; `lancement_plante` s'il s'est fermé de lui-même avant 60 s ;
/// rien sinon. Jamais de retour si le trainer n'a pas été lancé.
pub fn evenement_retour(a_tourne_s: u64, vivait_a_la_fin: bool) -> Option<&'static str> {
    if vivait_a_la_fin && a_tourne_s > OK_AU_DELA_S {
        Some("lancement_ok")
    } else if !vivait_a_la_fin && a_tourne_s < PLANTE_SOUS_S {
        Some("lancement_plante")
    } else {
        None
    }
}

/// Le retour de pose d'une partie avec le trainer (`outil` = sa clé, `version_exe` exigée), ou `None`.
pub fn retour_de_partie(fin: &FinTrainer, le: String) -> Option<nr::Retour> {
    let FinTrainer::Fin { lancement: l, a_tourne, vivait_a_la_fin, .. } = fin else { return None };
    let evenement = evenement_retour(a_tourne.as_secs(), *vivait_a_la_fin)?;
    let version_exe = l.version_exe.clone().filter(|v| !v.trim().is_empty())?;
    Some(nr::Retour {
        jeu: l.domaine.clone(),
        mod_id: None,
        file_id: None,
        outil: Some(l.cle.clone()),
        revision_plan: None,
        revision_savoir: None,
        version_exe: Some(version_exe),
        evenement: evenement.into(),
        code: None,
        le,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Le réglage par jeu « lancer le trainer avec le jeu » (bureau ET canapé), dans les données du profil.
// ---------------------------------------------------------------------------------------------------------------

/// Les réglages des trainers d'un profil : `{"<id du jeu>": true}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Reglages {
    #[serde(default)]
    pub avec_le_jeu: std::collections::BTreeMap<String, bool>,
    /// ✅ Seb (05/12) : « aucune sauvegarde à mettre à l'abri » — la réponse « lancer quand même » RETENUE pour ce jeu
    /// (plus redemandée ; des sauvegardes trouvées un jour sont mises à l'abri normalement).
    #[serde(default)]
    pub sans_sauvegarde: std::collections::BTreeMap<String, bool>,
    /// Contrat 1.79 : le jeu de Nexus rangé avec « lancer avec le jeu » (`{"<id du jeu>": "<domaine>"}`) — pour une
    /// collection, le trainer du jeu choisi au moment du réglage. Absent (un réglage d'avant 1.79) : celui affiché.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub domaine_avec_le_jeu: std::collections::BTreeMap<String, String>,
}

fn fichier_reglages(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("trainers").join("reglages.json")
}

/// Le réglage « lancer le trainer avec le jeu » de ce jeu (absent ou illisible : non).
pub fn avec_le_jeu(dossier_profil: &Path, id: i64) -> bool {
    lire_reglages(dossier_profil).avec_le_jeu.get(&id.to_string()).copied().unwrap_or(false)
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

/// La réponse « lancer quand même sans sauvegarde à mettre à l'abri » est-elle retenue pour ce jeu ?
pub fn sans_sauvegarde_retenu(dossier_profil: &Path, id: i64) -> bool {
    lire_reglages(dossier_profil).sans_sauvegarde.get(&id.to_string()).copied().unwrap_or(false)
}

/// Retient (ou oublie) la réponse « lancer quand même sans sauvegarde » pour ce jeu.
pub fn regler_sans_sauvegarde(dossier_profil: &Path, id: i64, oui: bool) -> Resultat<()> {
    let mut r = lire_reglages(dossier_profil);
    if oui {
        r.sans_sauvegarde.insert(id.to_string(), true);
    } else {
        r.sans_sauvegarde.remove(&id.to_string());
    }
    ecrire_reglages(dossier_profil, &r)
}

/// Change le réglage de ce jeu (écriture atomique ; « non » retire la ligne).
pub fn regler_avec_le_jeu(dossier_profil: &Path, id: i64, oui: bool) -> Resultat<()> {
    regler_avec_le_jeu_pour(dossier_profil, id, oui, None)
}

/// Contrat 1.79 : comme [`regler_avec_le_jeu`], avec le jeu de Nexus affiché (`domaine`, valable) rangé avec « oui » ;
/// « non » retire les deux.
pub fn regler_avec_le_jeu_pour(dossier_profil: &Path, id: i64, oui: bool, domaine: Option<&str>) -> Resultat<()> {
    let mut r = lire_reglages(dossier_profil);
    if oui {
        r.avec_le_jeu.insert(id.to_string(), true);
        match domaine.filter(|d| crate::nexus_relais::domaine_valable(d)) {
            Some(d) => r.domaine_avec_le_jeu.insert(id.to_string(), d.to_string()),
            None => r.domaine_avec_le_jeu.remove(&id.to_string()),
        };
    } else {
        r.avec_le_jeu.remove(&id.to_string());
        r.domaine_avec_le_jeu.remove(&id.to_string());
    }
    ecrire_reglages(dossier_profil, &r)
}

/// Contrat 1.79 : le jeu de Nexus rangé avec « lancer avec le jeu » (`None` : réglage éteint, ou rangé avant 1.79).
pub fn domaine_avec_le_jeu(dossier_profil: &Path, id: i64) -> Option<String> {
    let r = lire_reglages(dossier_profil);
    if !r.avec_le_jeu.get(&id.to_string()).copied().unwrap_or(false) {
        return None;
    }
    r.domaine_avec_le_jeu.get(&id.to_string()).filter(|d| crate::nexus_relais::domaine_valable(d)).cloned()
}

/// Contrat 1.79 : le réglage « lancer avec le jeu » vaut-il pour CE jeu de Nexus ? Oui s'il est allumé et rangé pour lui
/// (ou rangé sans jeu de Nexus, avant 1.79).
pub fn avec_le_jeu_pour(dossier_profil: &Path, id: i64, domaine: &str) -> bool {
    avec_le_jeu(dossier_profil, id) && domaine_avec_le_jeu(dossier_profil, id).is_none_or(|d| d == domaine)
}

fn ecrire_reglages(dossier_profil: &Path, r: &Reglages) -> Resultat<()> {
    let f = fichier_reglages(dossier_profil);
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(r).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Le lancement PRÉPARÉ : le plan relu, les vérifications faites et les questions posées par l'interface, retenu
// quelques minutes pour `jeu_jouer` (qui le consomme ; jamais un trainer lancé sur un plan pas relu).
// ---------------------------------------------------------------------------------------------------------------

/// Un lancement avec le trainer préparé (pour un profil et un jeu).
#[derive(Debug, Clone, PartialEq)]
pub struct Prepare {
    pub plan: PlanLu,
    pub programme: PathBuf,
    pub dossier: PathBuf,
    pub domaine: String,
    pub version_exe: Option<String>,
    /// Annoncé signé par Firehouse : sa signature est revérifiée juste avant la partie.
    pub signe: bool,
}

/// Valable aussi longtemps (les questions de l'interface et l'abri des parties tiennent dedans).
pub const PREPARE_VALABLE: Duration = Duration::from_secs(15 * 60);

type ClePrepare = (PathBuf, i64);
static PREPARES: Mutex<Vec<(ClePrepare, std::time::Instant, Prepare)>> = Mutex::new(Vec::new());

/// Retient le lancement préparé (remplace celui d'avant pour ce profil et ce jeu).
pub fn retenir(dossier_profil: &Path, id: i64, p: Prepare) {
    let mut l = PREPARES.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|(k, quand, _)| !(k.0 == dossier_profil && k.1 == id) && quand.elapsed() < PREPARE_VALABLE);
    l.push(((dossier_profil.to_path_buf(), id), std::time::Instant::now(), p));
}

/// Le lancement préparé de ce profil pour ce jeu, s'il est encore valable (SANS le prendre : un lancement qui échoue
/// avant de démarrer le jeu ne le perd pas).
pub fn lire(dossier_profil: &Path, id: i64) -> Option<Prepare> {
    let l = PREPARES.lock().unwrap_or_else(|e| e.into_inner());
    l.iter().find(|(k, quand, _)| k.0 == dossier_profil && k.1 == id && quand.elapsed() < PREPARE_VALABLE).map(|(_, _, p)| p.clone())
}

/// Le jeu est parti avec le trainer : le lancement préparé est consommé (le suivant se prépare de nouveau).
pub fn consommer(dossier_profil: &Path, id: i64) {
    PREPARES.lock().unwrap_or_else(|e| e.into_inner()).retain(|(k, _, _)| !(k.0 == dossier_profil && k.1 == id));
}

/// Oublie les lancements préparés d'un profil (il se ferme).
pub fn oublier(dossier_profil: &Path) {
    PREPARES.lock().unwrap_or_else(|e| e.into_inner()).retain(|(k, _, _)| k.0 != dossier_profil);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus_relais::exemples_trainers as ex;
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Le verrou des tests qui touchent au trainer en cours (un seul à la fois).
    static SEUL: Mutex<()> = Mutex::new(());

    fn plan(f: &str) -> PlanTrainer {
        serde_json::from_str(f).unwrap()
    }

    #[test]
    fn les_verdicts_se_disent_en_mots_simples() {
        assert_eq!(verdict_en_mots("confirme"), "Confirmé avec ta version du jeu");
        assert!(verdict_en_mots("plage_couvre").contains("couvre ta version"));
        assert!(verdict_en_mots("non_confirme").contains("Pas encore essayé"));
        assert!(verdict_en_mots("trop_ancien").contains("plus ancienne"));
        assert_eq!(verdict_en_mots("inconnu"), verdict_en_mots("non_confirme"), "prudent");
    }

    #[test]
    fn le_plan_reel_de_cyberpunk_est_pret_sans_exception() {
        let p = lire_plan(&plan(ex::PLAN_CYBERPUNK_PRET), "trainer_1").unwrap();
        assert_eq!((p.chemin.as_str(), p.delai_s, p.admin, p.hors_ligne, p.installer), ("Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe", 20, true, false, true));
        assert_eq!(p.verdict, "plage_couvre");
        assert_eq!(p.gestes.len(), 1);
        // Le trainer d'un autre jeu (une autre clé) : refusé.
        assert!(lire_plan(&plan(ex::PLAN_CYBERPUNK_PRET), "trainer_2").is_err());
    }

    #[test]
    fn elden_ring_refuse_puis_pret_avec_l_exception_hors_ligne() {
        let e = lire_plan(&plan(ex::PLAN_ELDEN_REFUSE), "trainer_2").unwrap_err().to_string();
        assert!(e.contains("anti-triche (Easy Anti-Cheat)") && e.contains("hors ligne"), "{e}");
        let p = lire_plan(&plan(ex::PLAN_ELDEN_EXCEPTION), "trainer_2").unwrap();
        assert!(p.hors_ligne);
        assert_eq!(p.anti_triche, ["Easy Anti-Cheat"]);
        assert!(p.avertissements.iter().any(|a| a.sorte == "anti_triche" && a.texte.starts_with("Hors ligne seulement")));
        assert!(p.avertissements.iter().any(|a| a.sorte == "version"));
        // Un refus sans anti-triche : le motif de Firehouse ; un autre état : prudent.
        let mut r = plan(ex::PLAN_ELDEN_REFUSE);
        r.anti_triche.clear();
        r.motif = Some("trainer d'un autre jeu".into());
        assert!(message_refus(&r).contains("trainer d'un autre jeu"));
        r.etat = "a_obtenir".into();
        assert!(lire_plan(&r, "trainer_2").unwrap_err().to_string().contains("pour l'instant"));
    }

    #[test]
    fn un_plan_avec_une_autre_action_est_refuse() {
        let mut p = plan(ex::PLAN_CYBERPUNK_PRET);
        let a = p.actions[1].clone();
        p.actions.push(a);
        assert!(lire_plan(&p, "trainer_1").is_err(), "deux programmes");
        let mut p = plan(ex::PLAN_CYBERPUNK_PRET);
        p.actions.push(serde_json::json!({"action": "installer_outil", "cle": "fluffy"}));
        assert!(lire_plan(&p, "trainer_1").is_err(), "un autre outil");
        let mut p = plan(ex::PLAN_CYBERPUNK_PRET);
        p.actions.remove(1);
        assert!(lire_plan(&p, "trainer_1").is_err(), "aucun programme");
    }

    /// Un faux PC : rien n'est jamais lancé, il compte.
    #[derive(Default)]
    struct FauxPc {
        signe: bool,
        dotnet: bool,
        refuse: bool,
        normaux: AtomicUsize,
        eleves: AtomicUsize,
        vivant: Arc<AtomicBool>,
        survit: bool,
        /// La fin de la partie passe PENDANT l'invite de Windows (le numéro de cette partie).
        fin_pendant: Option<u64>,
    }

    struct FauxProcessus {
        vivant: Arc<AtomicBool>,
        survit: bool,
    }

    impl ProcessusTrainer for FauxProcessus {
        fn pid(&self) -> u32 {
            4242
        }
        fn vivant(&mut self) -> bool {
            self.vivant.load(Ordering::SeqCst)
        }
        fn terminer(&mut self, _attente: Duration) -> bool {
            if !self.survit {
                self.vivant.store(false, Ordering::SeqCst);
            }
            !self.vivant.load(Ordering::SeqCst)
        }
    }

    impl PcTrainer for FauxPc {
        fn signature_valide(&self, _exe: &Path) -> bool {
            self.signe
        }
        fn dotnet_present(&self) -> bool {
            self.dotnet
        }
        fn lancer(&self, _exe: &Path, _dossier: &Path, _arguments: &[String]) -> Resultat<Box<dyn ProcessusTrainer>> {
            self.normaux.fetch_add(1, Ordering::SeqCst);
            self.vivant.store(true, Ordering::SeqCst);
            Ok(Box::new(FauxProcessus { vivant: self.vivant.clone(), survit: self.survit }))
        }
        fn lancer_eleve(&self, _exe: &Path, _dossier: &Path, _arguments: &[String]) -> LancementEleve {
            self.eleves.fetch_add(1, Ordering::SeqCst);
            if let Some(n) = self.fin_pendant {
                assert_eq!(fermer(n, ATTENTE_FERMETURE), FinTrainer::PasLance);
            }
            if self.refuse {
                return LancementEleve::Refuse;
            }
            self.vivant.store(true, Ordering::SeqCst);
            LancementEleve::Lance(Box::new(FauxProcessus { vivant: self.vivant.clone(), survit: self.survit }))
        }
    }

    /// Une horloge qui avance seule (aucune vraie attente).
    #[derive(Default)]
    struct FausseHorloge(AtomicU64);
    impl Horloge for FausseHorloge {
        fn dormir(&self, d: Duration) {
            self.0.fetch_add(d.as_millis() as u64, Ordering::SeqCst);
        }
        fn ecoule(&self) -> Duration {
            Duration::from_millis(self.0.load(Ordering::SeqCst))
        }
    }

    fn pe(machine: u16, magic: u16) -> Vec<u8> {
        let mut v = vec![0u8; 0x200];
        v[..2].copy_from_slice(b"MZ");
        v[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        v[0x80..0x84].copy_from_slice(b"PE\0\0");
        v[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
        v[0x98..0x9a].copy_from_slice(&magic.to_le_bytes());
        v
    }

    fn trainer() -> TrainerOutil {
        ex::registre().outil("trainer_1").unwrap().trainer.clone().unwrap()
    }

    #[test]
    fn les_bits_dotnet_et_la_signature_sont_verifies_sur_le_pc() {
        let d = tempfile::tempdir().unwrap();
        let jeu64 = d.path().join("jeu64.exe");
        let jeu32 = d.path().join("jeu32.exe");
        std::fs::write(&jeu64, pe(0x8664, 0x20b)).unwrap();
        std::fs::write(&jeu32, pe(0x014c, 0x10b)).unwrap();
        let pc = FauxPc { dotnet: true, signe: true, ..Default::default() };
        let t = trainer();
        assert!(verifier_sur_le_pc(&t, Some(&jeu64), None, &pc).is_ok());
        assert!(verifier_sur_le_pc(&t, Some(&jeu32), None, &pc).unwrap_err().to_string().contains("64 bits, et ton jeu est en 32 bits"));
        assert_eq!(verifier_sur_le_pc(&t, None, None, &pc).unwrap_err().to_string(), PROGRAMME_INCONNU, "inconnu du savoir : dit autrement");
        std::fs::write(d.path().join("abime.exe"), b"pas un programme").unwrap();
        assert!(verifier_sur_le_pc(&t, Some(&d.path().join("abime.exe")), None, &pc).unwrap_err().to_string().contains("pas pu lire le programme du jeu"));
        assert!(verifier_sur_le_pc(&t, Some(&d.path().join("absent.exe")), None, &pc).is_err());
        let net = TrainerOutil { dotnet: true, ..t.clone() };
        let sans_net = FauxPc { dotnet: false, ..Default::default() };
        assert!(verifier_sur_le_pc(&net, Some(&jeu64), None, &sans_net).unwrap_err().to_string().contains("Frogtend ne l'installe pas"));
        let signe = TrainerOutil { signe: true, ..t.clone() };
        let mauvaise = FauxPc { dotnet: true, signe: false, ..Default::default() };
        assert!(verifier_sur_le_pc(&signe, Some(&jeu64), Some(&jeu64), &mauvaise).is_err());
        assert!(verifier_sur_le_pc(&signe, Some(&jeu64), Some(&jeu64), &pc).is_ok());
        // Les trainers réels (non signés) : la signature n'est pas exigée.
        assert!(verifier_sur_le_pc(&t, Some(&jeu64), Some(&jeu64), &mauvaise).is_ok());
    }

    #[test]
    fn le_programme_est_strictement_dans_le_dossier_de_l_outil() {
        let d = tempfile::tempdir().unwrap();
        let outil = d.path().join("trainer_1");
        std::fs::create_dir_all(outil.join("sous")).unwrap();
        std::fs::write(outil.join("T.exe"), b"x").unwrap();
        std::fs::write(outil.join("sous").join("U.exe"), b"x").unwrap();
        std::fs::write(d.path().join("dehors.exe"), b"x").unwrap();
        assert_eq!(programme_dans(&outil, "T.exe").unwrap(), outil.join("T.exe"));
        assert!(programme_dans(&outil, "sous/U.exe").is_ok());
        for douteux in ["../dehors.exe", "absent.exe", "sous", "T.bat", "C:/Windows/notepad.exe", "/T.exe"] {
            assert!(programme_dans(&outil, douteux).is_err(), "{douteux}");
        }
        assert!(programme_dans(Path::new("trainer_1"), "T.exe").is_err(), "un dossier relatif");
    }

    #[test]
    fn les_retours_suivent_la_vie_du_trainer() {
        // Le trainer a tourné plus de 120 s ET vivait à la fin : confirmé.
        assert_eq!(evenement_retour(121, true), Some("lancement_ok"));
        assert_eq!(evenement_retour(120, true), None);
        assert_eq!(evenement_retour(3000, false), None, "fermé de lui-même après longtemps : rien");
        // Fermé de lui-même avant 60 s : planté.
        assert_eq!(evenement_retour(59, false), Some("lancement_plante"));
        assert_eq!(evenement_retour(59, true), None, "encore vivant à la fin d'une partie courte : rien");
        assert_eq!(evenement_retour(90, false), None, "rien entre les deux");
        let fin = |s: u64, vivait: bool, version: Option<&str>| FinTrainer::Fin {
            lancement: ALancer { version_exe: version.map(String::from), ..a_lancer(9, true) },
            a_tourne: Duration::from_secs(s),
            vivait_a_la_fin: vivait,
            reste_ouvert: false,
        };
        let r = retour_de_partie(&fin(600, true, Some("2.5")), "2026-12-04T10:00:00+00:00".into()).unwrap();
        assert_eq!((r.jeu.as_str(), r.outil.as_deref(), r.version_exe.as_deref(), r.evenement.as_str()), ("cyberpunk2077", Some("trainer_1"), Some("2.5"), "lancement_ok"));
        assert_eq!((r.mod_id, r.file_id, r.code), (None, None, None));
        assert_eq!(retour_de_partie(&fin(10, false, Some("2.5")), String::new()).unwrap().evenement, "lancement_plante");
        assert!(retour_de_partie(&fin(90, true, Some("2.5")), String::new()).is_none());
        assert!(retour_de_partie(&fin(600, true, None), String::new()).is_none(), "sans version du jeu : jamais");
        assert!(retour_de_partie(&FinTrainer::PasLance, String::new()).is_none(), "jamais sans trainer lancé");
    }

    fn a_lancer(numero: u64, admin: bool) -> ALancer {
        ALancer {
            numero,
            jeu: 12,
            programme: PathBuf::from("C:/x/T.exe"),
            dossier: PathBuf::from("C:/x"),
            arguments: Vec::new(),
            delai_s: 20,
            admin,
            cle: "trainer_1".into(),
            domaine: "cyberpunk2077".into(),
            version_exe: Some("2.5".into()),
            touches: vec![ToucheTrainer { touche: "F1".into(), effet_fr: "Santé infinie".into() }],
        }
    }

    #[test]
    fn le_trainer_attend_la_fenetre_puis_le_delai_et_rend_le_premier_plan() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let h = FausseHorloge::default();
        // La fenêtre du jeu apparaît après 7 s.
        let visible = || h.ecoule() >= Duration::from_secs(7);
        let premier = AtomicUsize::new(0);
        let pp = || {
            premier.fetch_add(1, Ordering::SeqCst);
        };
        let oui = || true;
        let pc = FauxPc::default();
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &visible, premier_plan: &pp };
        let issue = lancer_quand_pret(&a_lancer(101, true), &partie, &pc, &h);
        assert_eq!(issue, Issue::Lance);
        assert!(h.ecoule() >= Duration::from_secs(27) && h.ecoule() < Duration::from_secs(29), "fenêtre (7 s) PUIS délai (20 s) : {:?}", h.ecoule());
        assert_eq!((pc.eleves.load(Ordering::SeqCst), pc.normaux.load(Ordering::SeqCst)), (1, 0), "admin : élevé seulement");
        assert_eq!(premier.load(Ordering::SeqCst), 1, "premier plan rendu au jeu");
        assert_eq!(touches_si_tourne(101).unwrap()[0].touche, "F1");
        assert_eq!(touches_si_tourne(100), None, "une autre partie");
        assert!(surveiller(101), "il tourne encore");
        assert!(matches!(fermer(101, ATTENTE_FERMETURE), FinTrainer::Fin { lancement, vivait_a_la_fin: true, reste_ouvert: false, .. } if lancement.cle == "trainer_1"));
        assert!(!pc.vivant.load(Ordering::SeqCst), "fermé avec la partie");
        assert_eq!(touches_si_tourne(101), None, "fermé : plus de page");
        assert_eq!(fermer(101, ATTENTE_FERMETURE), FinTrainer::PasLance);
    }

    #[test]
    fn le_plafond_de_180_s_vaut_pour_l_attente_entiere() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let h = FausseHorloge::default();
        let visible = || h.ecoule() >= Duration::from_secs(170);
        let oui = || true;
        let rien = || {};
        let pc = FauxPc::default();
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &visible, premier_plan: &rien };
        assert_eq!(lancer_quand_pret(&a_lancer(102, false), &partie, &pc, &h), Issue::Lance);
        assert!(h.ecoule() <= ATTENTE_MAX + Duration::from_secs(1), "{:?}", h.ecoule());
        assert_eq!((pc.normaux.load(Ordering::SeqCst), pc.eleves.load(Ordering::SeqCst)), (1, 0), "non admin : jamais élevé");
        assert!(matches!(fermer(102, ATTENTE_FERMETURE), FinTrainer::Fin { .. }));
        // Jamais de fenêtre : rien n'est lancé.
        let h2 = FausseHorloge::default();
        let jamais = || false;
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &jamais, premier_plan: &rien };
        let pc2 = FauxPc::default();
        assert_eq!(lancer_quand_pret(&a_lancer(103, false), &partie, &pc2, &h2), Issue::FenetreJamaisVue);
        assert_eq!(pc2.normaux.load(Ordering::SeqCst) + pc2.eleves.load(Ordering::SeqCst), 0);
        assert_eq!(fermer(103, ATTENTE_FERMETURE), FinTrainer::PasLance);
    }

    #[test]
    fn une_partie_finie_pendant_l_attente_ne_lance_rien() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let h = FausseHorloge::default();
        let visible = || true;
        // La partie finit pendant le délai.
        let en_cours = || h.ecoule() < Duration::from_secs(5);
        let rien = || {};
        let pc = FauxPc::default();
        let partie = VuePartie { en_cours: &en_cours, fenetre_visible: &visible, premier_plan: &rien };
        assert_eq!(lancer_quand_pret(&a_lancer(104, true), &partie, &pc, &h), Issue::PartieFinie);
        assert_eq!(pc.eleves.load(Ordering::SeqCst), 0);
        assert_eq!(fermer(104, ATTENTE_FERMETURE), FinTrainer::PasLance, "jamais de retour sans trainer lancé");
        // Une partie déjà notée finie (sa fin est passée) : rien n'est lancé, même si la vue dit « en cours ».
        let oui = || true;
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &visible, premier_plan: &rien };
        assert_eq!(lancer_quand_pret(&a_lancer(104, true), &partie, &pc, &FausseHorloge::default()), Issue::PartieFinie);
        assert_eq!(pc.eleves.load(Ordering::SeqCst), 0);
    }

    /// BLOQUANT de la relecture : l'invite de Windows attend pendant que le jeu se ferme ; la fin de partie passe
    /// PENDANT `lancer_eleve` — le trainer lancé ensuite est fermé aussitôt, jamais laissé ouvert.
    #[test]
    fn un_trainer_lance_pendant_la_fin_de_la_partie_est_ferme_aussitot() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let oui = || true;
        let rien = || {};
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &oui, premier_plan: &rien };
        let pc = FauxPc { fin_pendant: Some(110), ..Default::default() };
        assert_eq!(lancer_quand_pret(&a_lancer(110, true), &partie, &pc, &FausseHorloge::default()), Issue::LancePuisFerme { reste_ouvert: false });
        assert!(!pc.vivant.load(Ordering::SeqCst), "fermé");
        assert_eq!(touches_si_tourne(110), None);
        assert_eq!(fermer(110, ATTENTE_FERMETURE), FinTrainer::PasLance, "aucun retour");
        // Un trainer qui survit : dit « resté ouvert ».
        let pc = FauxPc { fin_pendant: Some(111), survit: true, ..Default::default() };
        assert_eq!(lancer_quand_pret(&a_lancer(111, true), &partie, &pc, &FausseHorloge::default()), Issue::LancePuisFerme { reste_ouvert: true });
        assert_eq!(pc.eleves.load(Ordering::SeqCst), 1, "jamais de seconde invite");
        // La partie vue finie juste après l'inscription (sans que sa fin soit encore passée) : fermé aussi.
        let pc = FauxPc::default();
        let appels = AtomicUsize::new(0);
        // Vraie aux deux premières questions (fenêtre, puis juste avant de lancer), fausse ensuite.
        let jusqu_au_lancement = || appels.fetch_add(1, Ordering::SeqCst) < 2;
        let partie = VuePartie { en_cours: &jusqu_au_lancement, fenetre_visible: &oui, premier_plan: &rien };
        let mut l = a_lancer(112, false);
        l.delai_s = 0;
        assert_eq!(lancer_quand_pret(&l, &partie, &pc, &FausseHorloge::default()), Issue::LancePuisFerme { reste_ouvert: false });
        assert!(!pc.vivant.load(Ordering::SeqCst));
        assert_eq!(fermer(112, ATTENTE_FERMETURE), FinTrainer::PasLance);
    }

    #[test]
    fn un_non_a_windows_laisse_le_jeu_continuer_sans_trainer() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let h = FausseHorloge::default();
        let oui = || true;
        let premier = AtomicUsize::new(0);
        let pp = || {
            premier.fetch_add(1, Ordering::SeqCst);
        };
        let pc = FauxPc { refuse: true, ..Default::default() };
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &oui, premier_plan: &pp };
        assert_eq!(lancer_quand_pret(&a_lancer(105, true), &partie, &pc, &h), Issue::Refuse);
        assert_eq!(pc.eleves.load(Ordering::SeqCst), 1, "une seule invite");
        assert_eq!(fermer(105, ATTENTE_FERMETURE), FinTrainer::PasLance);
        assert_eq!(premier.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn un_trainer_qui_survit_est_dit_reste_ouvert_et_frogtend_ferme_le_sien() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let h = FausseHorloge::default();
        let oui = || true;
        let rien = || {};
        let pc = FauxPc { survit: true, ..Default::default() };
        let partie = VuePartie { en_cours: &oui, fenetre_visible: &oui, premier_plan: &rien };
        assert_eq!(lancer_quand_pret(&a_lancer(106, true), &partie, &pc, &h), Issue::Lance);
        assert!(matches!(fermer(106, ATTENTE_FERMETURE), FinTrainer::Fin { reste_ouvert: true, .. }));
        assert_eq!(pc.eleves.load(Ordering::SeqCst), 1, "jamais de seconde invite pour le fermer");
        // Fermé par la personne avant la fin : vu par la surveillance, « ne vivait plus à la fin ».
        let pc2 = FauxPc::default();
        assert_eq!(lancer_quand_pret(&a_lancer(107, false), &partie, &pc2, &h), Issue::Lance);
        pc2.vivant.store(false, Ordering::SeqCst);
        assert!(!surveiller(107), "plus rien à surveiller");
        assert_eq!(touches_si_tourne(107), None, "plus de page « 🎯 Trainer » une fois fermé");
        let f = fermer(107, ATTENTE_FERMETURE);
        assert!(matches!(&f, FinTrainer::Fin { vivait_a_la_fin: false, reste_ouvert: false, .. }));
        assert_eq!(retour_de_partie(&f, "2026-12-04T10:00:00+00:00".into()).unwrap().evenement, "lancement_plante");
        // Frogtend qui se ferme : le trainer en cours est fermé.
        let pc3 = FauxPc::default();
        assert_eq!(lancer_quand_pret(&a_lancer(108, false), &partie, &pc3, &h), Issue::Lance);
        fermer_tout();
        assert!(!pc3.vivant.load(Ordering::SeqCst));
        assert_eq!(fermer(108, ATTENTE_FERMETURE), FinTrainer::PasLance);
    }

    #[test]
    fn le_reglage_par_jeu_se_garde_dans_le_profil() {
        let d = tempfile::tempdir().unwrap();
        assert!(!avec_le_jeu(d.path(), 12));
        regler_avec_le_jeu(d.path(), 12, true).unwrap();
        assert!(avec_le_jeu(d.path(), 12) && !avec_le_jeu(d.path(), 13));
        // ✅ Seb 05/12 : « lancer quand même sans sauvegarde » retenu par jeu, à côté.
        assert!(!sans_sauvegarde_retenu(d.path(), 12));
        regler_sans_sauvegarde(d.path(), 12, true).unwrap();
        assert!(sans_sauvegarde_retenu(d.path(), 12) && avec_le_jeu(d.path(), 12) && !sans_sauvegarde_retenu(d.path(), 13));
        regler_avec_le_jeu(d.path(), 12, false).unwrap();
        assert!(!avec_le_jeu(d.path(), 12) && sans_sauvegarde_retenu(d.path(), 12));
        // Contrat 1.79 : le jeu de Nexus rangé avec le réglage (une collection : le trainer de CE jeu seulement).
        regler_avec_le_jeu_pour(d.path(), 14, true, Some("kingdomheartsfinalmix")).unwrap();
        assert_eq!(domaine_avec_le_jeu(d.path(), 14).as_deref(), Some("kingdomheartsfinalmix"));
        assert!(avec_le_jeu_pour(d.path(), 14, "kingdomheartsfinalmix") && !avec_le_jeu_pour(d.path(), 14, "kingdomhearts2finalmix"));
        regler_avec_le_jeu_pour(d.path(), 14, false, Some("kingdomheartsfinalmix")).unwrap();
        assert_eq!(domaine_avec_le_jeu(d.path(), 14), None);
        assert!(!avec_le_jeu_pour(d.path(), 14, "kingdomheartsfinalmix"));
        // Un réglage d'avant 1.79 (sans domaine) vaut pour le jeu affiché, quel qu'il soit.
        regler_avec_le_jeu(d.path(), 15, true).unwrap();
        assert!(domaine_avec_le_jeu(d.path(), 15).is_none() && avec_le_jeu_pour(d.path(), 15, "nimportequel"));
        regler_sans_sauvegarde(d.path(), 12, false).unwrap();
        assert!(!sans_sauvegarde_retenu(d.path(), 12));
        std::fs::write(d.path().join("trainers").join("reglages.json"), b"abime").unwrap();
        assert!(!avec_le_jeu(d.path(), 12), "illisible : non");
    }

    #[test]
    fn un_lancement_prepare_se_lit_sans_se_perdre_puis_se_consomme() {
        let a = Path::new("C:/profils/a-test-trainers");
        let b = Path::new("C:/profils/b-test-trainers");
        let p = Prepare { plan: PlanLu { cle: "trainer_1".into(), ..Default::default() }, programme: PathBuf::new(), dossier: PathBuf::new(), domaine: "x".into(), version_exe: None, signe: false };
        retenir(a, 1, p.clone());
        assert!(lire(b, 1).is_none(), "jamais celui d'un autre profil");
        assert_eq!(lire(a, 1), Some(p.clone()));
        assert_eq!(lire(a, 1), Some(p.clone()), "un lancement raté ne le perd pas");
        consommer(a, 1);
        assert!(lire(a, 1).is_none(), "parti : consommé");
        retenir(a, 1, p);
        oublier(a);
        assert!(lire(a, 1).is_none());
    }

    /// « runas » (l'élévation par Windows) et ShellExecute n'apparaissent QUE dans le module dédié (et dans les deux
    /// installeurs qui élevaient déjà avant ce lot) — hors commentaires et tests, la casse ignorée.
    #[test]
    fn runas_n_apparait_que_dans_le_module_dedie() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut fichiers = Vec::new();
        let mut a_lire = vec![src.clone()];
        while let Some(d) = a_lire.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    a_lire.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    fichiers.push(p);
                }
            }
        }
        assert!(fichiers.len() > 50);
        // Les SEULS endroits qui demandent l'élévation à Windows : les trainers (module dédié), l'installeur hors ligne de
        // GOG (lot C4c-2) et l'installeur d'un repack (`installation.rs`, `Start-Process -Verb RunAs`, antérieur au lot).
        let permis = ["trainers_windows.rs", "gog_installeur.rs", "installation.rs"];
        let code_de = |source: &str| -> String { source.split("#[cfg(test)]").next().unwrap().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n").to_lowercase() };
        for f in fichiers {
            let nom = f.file_name().unwrap().to_string_lossy().to_string();
            let code = code_de(&std::fs::read_to_string(&f).unwrap());
            for interdit in ["runas", "shellexecute"] {
                if code.contains(interdit) {
                    assert!(permis.contains(&nom.as_str()), "« {interdit} » dans {nom}");
                }
            }
        }
        // Le module dédié lance bien par « runas », handle gardé, sans boîte d'erreur de Windows.
        let dedie = include_str!("trainers_windows.rs");
        assert!(dedie.contains("SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI") && dedie.contains("TerminateProcess"));
        // Le reste du lot ne lance jamais par un shell ni ne ferme par un nom.
        for (nom, source) in [("trainers.rs", include_str!("trainers.rs")), ("commandes/trainers_pc.rs", include_str!("commandes/trainers_pc.rs"))] {
            let code = code_de(source);
            for interdit in ["runas", "shellexecute", "powershell", "\"cmd\"", "taskkill", "/c "] {
                assert!(!code.contains(interdit), "« {interdit} » dans {nom}");
            }
        }
    }
}
