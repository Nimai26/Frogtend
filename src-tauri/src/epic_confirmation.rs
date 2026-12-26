//! 0.281.0 (Seb 26/12) : Epic « Confirmez votre compte ». La connexion « compte » d'Epic dure environ 8 h ; « Se souvenir
//! de moi » (`EPIC_SSO_RM`) mène ensuite à une page où il suffit, en général, de cliquer « Continuer ». Cette version
//! ne clique PAS (le clic automatique viendra en 0.282.0) : elle RELÈVE la vraie page, sans rien toucher, pour coder le
//! clic sur du vrai.
//!
//! Ce module garde la logique pure (testée) :
//! - « confirmable » : `EPIC_SSO_RM` présent alors que le compte n'est pas connecté (noms de cookies seulement) ;
//! - la preuve d'une connexion (vérification « connecté » ET `EPIC_SSO` présent) ;
//! - la tentative de relevé, UNE par déconnexion, notée sur le disque du profil AVANT d'ouvrir quoi que ce soit
//!   (fichier illisible = déjà fait ; remise à zéro seulement sur preuve ; jamais deux à moins de 6 h) ;
//! - la lecture du relevé rendu par le script (codes d'une liste FERMÉE et nombres, tout le reste est refusé) ;
//! - la ligne du journal et le petit fichier du relevé (identifiant de profil, codes, nombres : jamais une adresse, un
//!   libellé, un nom de compte ni une valeur de cookie).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::boutiques::{domaine_epic, se_souvenir_epic, SeSouvenirEpic};
use crate::erreurs::{Erreur, Resultat};
use crate::passages::{occupe_pour_un_passage, Occupation, Reperes};

/// Le cookie de la connexion « compte » d'Epic (sa présence, avec « connecté », prouve une connexion).
pub const COOKIE_EPIC_SESSION: &str = "EPIC_SSO";

/// Pas deux relevés à moins de 6 h d'écart, même après une preuve de connexion.
pub const ECART_MIN_S: u64 = 6 * 3600;

/// L'adresse ouverte pour le relevé : la même que la connexion de la personne (`gratuits_connexion_epic`).
pub const ADRESSE_CONNEXION_EPIC: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fstore.epicgames.com%2Fen-US%2F";

/// Le début du titre rendu par le script du relevé.
pub const PREFIXE_RELEVE: &str = "FROGTEND-RELEVE:";

/// Le script du relevé (constant : aucune donnée n'y est jamais ajoutée).
pub const SCRIPT_RELEVE: &str = include_str!("../ressources/gratuits/epic-releve.js");

/// « Confirmable » (pur, testé) : le compte est vu NON connecté et « Se souvenir de moi » est là (Epic se souvient du
/// compte : la page « Confirmez votre compte » est probable). Illisible ou connecté : faux.
pub fn confirmable(vu: Option<bool>, noms: &Option<Vec<(String, String)>>) -> bool {
    vu == Some(false) && noms.as_deref().is_some_and(|l| se_souvenir_epic(l) == SeSouvenirEpic::Present)
}

/// La preuve d'une connexion (pure, testée) : la boutique dit « connecté » ET le cookie `EPIC_SSO` est présent sur un
/// domaine d'Epic (nom exact). L'un sans l'autre ne prouve rien.
pub fn preuve_de_connexion(vu: Option<bool>, noms: &Option<Vec<(String, String)>>) -> bool {
    vu == Some(true) && noms.as_deref().is_some_and(|l| l.iter().any(|(n, d)| n == COOKIE_EPIC_SESSION && domaine_epic(d)))
}

// ───────────────────────────── La tentative, une par déconnexion ─────────────────────────────

/// Le fichier de la tentative (écrit par le cœur seulement, jamais dans les réglages restaurables).
pub fn fichier_tentative(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("epic-confirmation.json")
}

/// Ce que garde le fichier de la tentative : rien d'autre (ni compte, ni adresse, ni cookie).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tentative {
    /// Un relevé a déjà été tenté pour cette déconnexion.
    pub episode_tente: bool,
    /// La date (secondes) du dernier relevé tenté (0 : jamais).
    pub derniere: u64,
}

/// La plus grande taille acceptée du fichier de la tentative (il tient en une ligne) : au-delà, illisible.
pub const TAILLE_MAX_TENTATIVE: u64 = 4096;

/// Lit la tentative : absent = jamais tenté ; illisible, trop gros ou d'une forme inconnue = `None` (compté « déjà
/// fait »).
pub fn lire_tentative(dossier_profil: &Path) -> Option<Tentative> {
    let f = fichier_tentative(dossier_profil);
    match std::fs::metadata(&f) {
        Ok(m) if !m.is_file() || m.len() > TAILLE_MAX_TENTATIVE => return None,
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Tentative::default()),
        Err(_) => return None,
    }
    let o = std::fs::read(&f).ok()?;
    if o.len() as u64 > TAILLE_MAX_TENTATIVE {
        return None;
    }
    serde_json::from_slice(&o).ok()
}

/// Rien ne s'écrit dans le dossier d'un profil qui n'existe plus (supprimé pendant un relevé) : jamais recréé.
fn dossier_present(dossier_profil: &Path) -> Resultat<()> {
    if dossier_profil.is_dir() {
        Ok(())
    } else {
        Err(Erreur::Disque("Le dossier du profil n'existe plus.".into()))
    }
}

/// Note la tentative (fichier provisoire renommé) ; jamais dans un dossier de profil disparu.
pub fn ecrire_tentative(dossier_profil: &Path, t: &Tentative) -> Resultat<()> {
    dossier_present(dossier_profil)?;
    crate::gratuits::ecrire_json_atomique(&fichier_tentative(dossier_profil), t)
}

/// Pourquoi un relevé est (ou n'est pas) tenté.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Tenter,
    /// Déjà tenté pour cette déconnexion.
    DejaFait,
    /// Le dernier a moins de 6 h (une horloge reculée compte aussi : écart absolu).
    TropRecent,
    /// Le fichier est illisible : prudence, compté comme fait.
    Illisible,
}

/// La décision (pure, testée).
pub fn decider(lue: Option<Tentative>, maintenant: u64) -> Decision {
    let Some(t) = lue else { return Decision::Illisible };
    if t.episode_tente {
        return Decision::DejaFait;
    }
    if t.derniere != 0 && maintenant.abs_diff(t.derniere) < ECART_MIN_S {
        return Decision::TropRecent;
    }
    Decision::Tenter
}

/// La tentative notée AVANT toute fenêtre (pure) : l'épisode est pris, la date est celle de maintenant.
pub fn tentative_prise(maintenant: u64) -> Tentative {
    Tentative { episode_tente: true, derniere: maintenant }
}

/// Après une preuve de connexion, l'épisode est rendu (pure, testée) : `None` = rien à écrire. La date est gardée (les
/// 6 h comptent toujours) ; un fichier illisible est réécrit propre, daté de MAINTENANT (on ne sait pas quand était le
/// dernier relevé : les 6 h repartent, jamais un relevé tout de suite).
pub fn apres_preuve(lue: Option<Tentative>, maintenant: u64) -> Option<Tentative> {
    match lue {
        Some(t) if t.episode_tente => Some(Tentative { episode_tente: false, derniere: t.derniere }),
        Some(_) => None,
        None => Some(Tentative { episode_tente: false, derniere: maintenant }),
    }
}

/// Remet l'épisode à zéro si (et seulement si) la connexion est PROUVÉE ; rend vrai si le fichier a été réécrit.
pub fn remettre_a_zero_si_prouve(dossier_profil: &Path, vu: Option<bool>, noms: &Option<Vec<(String, String)>>, maintenant: u64) -> bool {
    if !preuve_de_connexion(vu, noms) || !fichier_tentative(dossier_profil).exists() {
        return false;
    }
    match apres_preuve(lire_tentative(dossier_profil), maintenant) {
        Some(t) => ecrire_tentative(dossier_profil, &t).is_ok(),
        None => false,
    }
}

/// Ce que la vérification du compte tire des NOMS des cookies (testée) : « confirmable », et l'épisode du relevé rendu
/// (vrai si le fichier a été réécrit) sur une connexion PROUVÉE seulement — jamais sur « pas connecté », même avec
/// `EPIC_SSO` présent.
pub fn apres_verification(dossier_profil: &Path, vu: Option<bool>, noms: &Option<Vec<(String, String)>>, maintenant: u64) -> (bool, bool) {
    (confirmable(vu, noms), remettre_a_zero_si_prouve(dossier_profil, vu, noms, maintenant))
}

// ───────────────────────────── Le relevé de la page ─────────────────────────────

/// Les codes possibles de chaque repère (listes fermées : la même chose que le script).
pub const HOTES: [&str; 4] = ["www", "store", "epic", "autre"];
pub const CHEMINS: [&str; 5] = ["id_login", "id_login_switch_account", "id_login_mfa", "id_autre", "autre"];
pub const REPERES_BOUTON: [&str; 4] = ["id", "testid", "submit", "desactive"];
pub const DEFIS: [&str; 6] = ["hcaptcha", "arkose", "cloudflare", "mdp", "code", "email"];
pub const LANGUES: [&str; 3] = ["fr", "en", "autre"];
/// Le plus de boutons « Continuer » comptés (le script plafonne aussi).
pub const BOUTONS_MAX: u8 = 9;

/// Ce que le script a vu (codes et nombres seulement).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelevePage {
    /// L'hôte (`HOTES`).
    pub h: String,
    /// La forme du chemin (`CHEMINS`).
    pub c: String,
    /// Un préfixe de langue dans le chemin (« /fr/… »).
    pub pl: bool,
    /// Une requête dans l'adresse (jamais son contenu).
    pub q: bool,
    /// Le nombre de boutons visibles dont le libellé vaut exactement « continue » ou « continuer ».
    pub b: u8,
    /// Les repères présents sur ces boutons (`REPERES_BOUTON`).
    pub r: Vec<String>,
    /// Les défis présents (`DEFIS`).
    pub d: Vec<String>,
    /// La langue du document (`LANGUES`).
    pub l: String,
    /// La page s'est stabilisée (faux : 20 s écoulées).
    pub s: bool,
}

fn dans(liste: &[&str], v: &str) -> bool {
    liste.contains(&v)
}

fn sans_doublon_dans(liste: &[&str], l: &[String]) -> bool {
    l.len() <= liste.len() && l.iter().all(|v| dans(liste, v)) && l.iter().enumerate().all(|(i, v)| !l[..i].contains(v))
}

/// Lit le titre rendu par le script (pur, testé) : `None` si ce n'est pas un relevé, ou si un seul code sort de sa
/// liste fermée (rien de la page ne passe jamais tel quel).
pub fn lire_titre_releve(titre: &str) -> Option<RelevePage> {
    let json = titre.strip_prefix(PREFIXE_RELEVE)?;
    if json.len() > 400 {
        return None;
    }
    let r: RelevePage = serde_json::from_str(json).ok()?;
    let ok = dans(&HOTES, &r.h) && dans(&CHEMINS, &r.c) && r.b <= BOUTONS_MAX && sans_doublon_dans(&REPERES_BOUTON, &r.r) && sans_doublon_dans(&DEFIS, &r.d) && dans(&LANGUES, &r.l);
    ok.then_some(r)
}

/// Une navigation permise dans la fenêtre du relevé (pure, testée) : `https` sur epicgames.com ou un de ses
/// sous-domaines (suffixe exact), ou `about:blank`. Tout le reste est refusé.
pub fn navigation_permise(u: &tauri::Url) -> bool {
    if u.as_str() == "about:blank" {
        return true;
    }
    page_epic(u)
}

/// Une page d'Epic (pure, testée) : `https` sur epicgames.com ou un de ses sous-domaines. Seule une page d'Epic reçoit
/// le script, et seul son titre est cru.
pub fn page_epic(u: &tauri::Url) -> bool {
    u.scheme() == "https" && u.host_str().is_some_and(domaine_epic)
}

/// L'attente la plus longue d'un relevé (le script rend au plus 20 s après chaque chargement).
pub const ATTENTE_MAX_S: u64 = 45;

/// L'issue d'un relevé (liste fermée).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Issue {
    /// Le script a rendu un relevé.
    Releve(RelevePage),
    /// Pas de navigateur pour ce profil (rien n'est ouvert : la fenêtre le CRÉERAIT).
    PasDeNavigateur,
    /// Non tenté : déjà fait, trop récent, fichier illisible.
    NonTente(Decision),
    /// La tentative n'a pas pu être notée : rien n'est ouvert.
    NonNote,
    /// La fenêtre ne s'est pas ouverte.
    FenetreImpossible,
    /// Une navigation hors d'Epic a été refusée : arrêt.
    HorsEpic,
    /// La personne a ouvert sa fenêtre d'Epic pendant le relevé : elle gagne.
    FenetreDeLaPersonne,
    /// La fenêtre a été fermée par Frogtend (changement de profil) avant la fin.
    Fermee,
    /// Rien de la page en 45 s.
    Muette,
    /// Avant toute visite : les cookies du navigateur du profil sont illisibles (Epic n'est pas contacté).
    CookiesIllisibles,
    /// Avant toute visite : « Se souvenir de moi » (`EPIC_SSO_RM`) est absent (pas de page de confirmation à relever).
    SansSouvenir,
    /// Avant toute visite : la connexion est là (`EPIC_SSO` et `EPIC_BEARER_TOKEN`) : rien à confirmer.
    DejaConnecte,
    /// La personne s'est mise à jouer (partie, Taodbox, plein écran…) pendant le relevé : arrêt.
    Occupe(Occupation),
    /// Le profil ouvert n'est plus celui du relevé (changé, fermé ou supprimé) : arrêt, rien n'est écrit chez lui.
    AutreProfil,
}

impl Issue {
    /// Le code (liste fermée), pour le fichier du relevé.
    pub fn code(&self) -> &'static str {
        match self {
            Issue::Releve(_) => "releve",
            Issue::PasDeNavigateur => "pas_de_navigateur",
            Issue::NonTente(Decision::DejaFait) => "deja_fait",
            Issue::NonTente(Decision::TropRecent) => "trop_recent",
            Issue::NonTente(Decision::Illisible) => "fichier_illisible",
            Issue::NonTente(Decision::Tenter) => "non_tente",
            Issue::NonNote => "non_note",
            Issue::FenetreImpossible => "fenetre_impossible",
            Issue::HorsEpic => "hors_epic",
            Issue::FenetreDeLaPersonne => "fenetre_de_la_personne",
            Issue::Fermee => "fermee",
            Issue::Muette => "muette",
            Issue::CookiesIllisibles => "cookies_illisibles",
            Issue::SansSouvenir => "sans_souvenir",
            Issue::DejaConnecte => "deja_connecte",
            Issue::Occupe(_) => "occupe",
            Issue::AutreProfil => "autre_profil",
        }
    }

    /// Un relevé a été TENTÉ (la tentative est notée, une page d'Epic a été demandée) : son issue va dans le fichier du
    /// relevé. Sans visite (rien de noté), ou pour un autre profil (jamais écrit chez lui) : non.
    pub fn ecrit_un_releve(&self) -> bool {
        !matches!(
            self,
            Issue::PasDeNavigateur | Issue::NonTente(_) | Issue::NonNote | Issue::CookiesIllisibles | Issue::SansSouvenir | Issue::DejaConnecte | Issue::AutreProfil
        )
    }
}

// ───────────────────────────── Avant la visite, et pendant ─────────────────────────────

/// Le cookie du jeton de la connexion d'Epic (avec `EPIC_SSO`, le compte est déjà connecté : rien à confirmer).
pub const COOKIE_EPIC_JETON: &str = "EPIC_BEARER_TOKEN";

fn present(l: &[(String, String)], nom: &str) -> bool {
    l.iter().any(|(n, d)| n == nom && domaine_epic(d))
}

/// Le cœur décide LUI-MÊME, sur les seuls NOMS des cookies lus avant toute visite (pur, testé), si Epic peut être
/// contacté pour le relevé : illisible → non ; sans « Se souvenir de moi » → non ; déjà connecté (`EPIC_SSO` ET
/// `EPIC_BEARER_TOKEN`) → non. `None` : la visite peut avoir lieu.
pub fn avant_visite(noms: &Option<Vec<(String, String)>>) -> Option<Issue> {
    let Some(l) = noms else { return Some(Issue::CookiesIllisibles) };
    if se_souvenir_epic(l) != SeSouvenirEpic::Present {
        return Some(Issue::SansSouvenir);
    }
    if present(l, COOKIE_EPIC_SESSION) && present(l, COOKIE_EPIC_JETON) {
        return Some(Issue::DejaConnecte);
    }
    None
}

/// Les cookies de connexion PRÉSENTS avant la visite (liste fermée, par leur nom ; pur, testé) : gardé dans le fichier
/// du relevé pour la preuve de 0.282.0 (absents avant, présents après un clic « Continuer »).
pub fn connexion_avant(noms: &Option<Vec<(String, String)>>) -> Vec<String> {
    let Some(l) = noms else { return Vec::new() };
    [COOKIE_EPIC_SESSION, COOKIE_EPIC_JETON].iter().filter(|n| present(l, n)).map(|n| n.to_string()).collect()
}

/// Ce qui interrompt une attente (relevé, vérification) : un autre profil, ou la personne qui joue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interruption {
    AutreProfil,
    Occupe(Occupation),
}

/// Relu à CHAQUE tour d'attente (pur, testé) : le profil ouvert doit rester celui qui a lancé ; en programmé, la garde
/// « occupé » est relue aussi (une partie qui démarre pendant l'attente l'arrête).
pub fn interruption(programme: bool, lanceur: &str, ouvert: Option<&str>, reperes: impl FnOnce() -> Reperes) -> Option<Interruption> {
    if ouvert != Some(lanceur) {
        return Some(Interruption::AutreProfil);
    }
    if !programme {
        return None;
    }
    occupe_pour_un_passage(reperes()).map(Interruption::Occupe)
}

impl From<Interruption> for Issue {
    fn from(i: Interruption) -> Self {
        match i {
            Interruption::AutreProfil => Issue::AutreProfil,
            Interruption::Occupe(o) => Issue::Occupe(o),
        }
    }
}

/// Avant toute fenêtre (testée) : pas de navigateur → rien ; puis la décision sur la tentative lue.
pub fn decider_releve(dossier_profil: &Path, maintenant: u64) -> Result<(), Issue> {
    if !crate::gratuits::dossier_navigateur(dossier_profil).is_dir() {
        return Err(Issue::PasDeNavigateur);
    }
    match decider(lire_tentative(dossier_profil), maintenant) {
        Decision::Tenter => Ok(()),
        d => Err(Issue::NonTente(d)),
    }
}

/// La tentative notée AVANT d'aller chez Epic (testée) : une écriture impossible → `NonNote`, et Epic n'est jamais
/// contacté (un plantage au milieu compte comme fait : jamais de boucle d'un lancement à l'autre).
pub fn noter_tentative(dossier_profil: &Path, maintenant: u64) -> Result<(), Issue> {
    ecrire_tentative(dossier_profil, &tentative_prise(maintenant)).map_err(|_| Issue::NonNote)
}

/// m-c / m-d : ce qui précède la visite (testé), la fenêtre cachée ouverte sur `about:blank`. Dans l'ordre : la décision
/// sur les noms des cookies, la fenêtre fermée par Frogtend, la fenêtre de la personne, la partie ou le profil ; un seul
/// de ces arrêts → `Err`, l'épisode N'EST PAS consommé (rien n'est noté) et aucun relevé ne s'écrit. Sinon la tentative
/// est notée (`NonNote` si impossible) et on rend les cookies de connexion présents avant la visite.
pub fn preparer_visite(
    dossier_profil: &Path,
    maintenant: u64,
    noms: &Option<Vec<(String, String)>>,
    fermee: bool,
    personne: bool,
    interruption: Option<Interruption>,
) -> Result<Vec<String>, Issue> {
    if let Some(i) = avant_visite(noms) {
        return Err(i);
    }
    if fermee {
        return Err(Issue::Fermee);
    }
    if personne {
        return Err(Issue::FenetreDeLaPersonne);
    }
    if let Some(i) = interruption {
        return Err(i.into());
    }
    noter_tentative(dossier_profil, maintenant)?;
    Ok(connexion_avant(noms))
}

/// La fenêtre du relevé n'injecte son script QUE sur une page d'Epic (pure, testée).
pub fn injecter_sur(url: Option<&tauri::Url>) -> bool {
    url.is_some_and(page_epic)
}

/// Le titre n'est cru QUE sur une page d'Epic (n'importe quelle page peut écrire ce titre ; pure, testée).
pub fn titre_crois(url: Option<&tauri::Url>, titre: &str) -> Option<RelevePage> {
    if !injecter_sur(url) {
        return None;
    }
    lire_titre_releve(titre)
}

/// Une navigation de la fenêtre du relevé (testée) : permise seulement chez Epic (ou `about:blank`) ; refusée, elle
/// lève le drapeau « hors d'Epic » (le relevé s'arrête).
pub fn naviguer(u: &tauri::Url, hors_epic: &std::sync::atomic::AtomicBool) -> bool {
    let ok = navigation_permise(u);
    if !ok {
        hors_epic.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    ok
}

/// Ce que l'attente du relevé regarde à chaque tour (un faux dans les tests, la vraie fenêtre dans `commandes.rs`).
pub(crate) trait SuiviReleve {
    /// Le relevé rendu par la page, s'il est arrivé.
    fn releve(&mut self) -> Option<RelevePage>;
    /// Une navigation hors d'Epic a été refusée.
    fn hors_epic(&self) -> bool;
    /// La fenêtre d'Epic de la personne (connexion, obtention) est ouverte.
    fn fenetre_de_la_personne(&self) -> bool;
    /// Le profil, et la garde « occupé », relus maintenant.
    async fn interruption(&self) -> Option<Interruption>;
    /// La fenêtre du relevé n'existe plus.
    fn fermee(&self) -> bool;
    /// Les 45 s sont passées.
    fn ecoulee(&self) -> bool;
    async fn attendre(&mut self);
}

/// L'attente du relevé (testée) : le relevé, sinon le premier arrêt vu — hors d'Epic, fenêtre de la personne, autre
/// profil ou partie (relus à chaque tour), fenêtre fermée, délai.
pub(crate) async fn suivre_releve<S: SuiviReleve>(s: &mut S) -> Issue {
    loop {
        if let Some(r) = s.releve() {
            return Issue::Releve(r);
        }
        if s.hors_epic() {
            return Issue::HorsEpic;
        }
        if s.fenetre_de_la_personne() {
            return Issue::FenetreDeLaPersonne;
        }
        if let Some(i) = s.interruption().await {
            return i.into();
        }
        if s.fermee() {
            return Issue::Fermee;
        }
        if s.ecoulee() {
            return Issue::Muette;
        }
        s.attendre().await;
    }
}

fn liste(l: &[String]) -> String {
    if l.is_empty() {
        "aucun".into()
    } else {
        l.join(",")
    }
}

fn oui(b: bool) -> &'static str {
    if b {
        "oui"
    } else {
        "non"
    }
}

/// La ligne du journal (pure, testée) : l'identifiant du profil, des codes d'une liste fermée et des nombres.
pub fn journal(profil: &str, issue: &Issue, duree_ms: u128) -> String {
    let debut = format!("relevé de la confirmation Epic (profil {profil})");
    match issue {
        Issue::Releve(r) => format!(
            "{debut} : hôte {}, chemin {}, préfixe de langue {}, requête {}, boutons « Continuer » {}, repères {}, défis {}, langue {}, page stable {}, en {duree_ms} ms",
            r.h,
            r.c,
            oui(r.pl),
            oui(r.q),
            r.b,
            liste(&r.r),
            liste(&r.d),
            r.l,
            oui(r.s)
        ),
        Issue::PasDeNavigateur => format!("{debut} : non tenté (pas de navigateur pour ce profil)"),
        Issue::NonTente(Decision::DejaFait) => format!("{debut} : non tenté (déjà fait pour cette déconnexion)"),
        Issue::NonTente(Decision::TropRecent) => format!("{debut} : non tenté (le dernier a moins de 6 h)"),
        Issue::NonTente(Decision::Illisible) => format!("{debut} : non tenté (fichier de la tentative illisible, compté comme fait)"),
        Issue::NonTente(Decision::Tenter) => format!("{debut} : non tenté"),
        Issue::NonNote => format!("{debut} : non tenté (la tentative n'a pas pu être notée)"),
        Issue::FenetreImpossible => format!("{debut} : arrêt (la fenêtre cachée ne s'ouvre pas)"),
        Issue::HorsEpic => format!("{debut} : arrêt (navigation hors d'Epic refusée)"),
        Issue::FenetreDeLaPersonne => format!("{debut} : arrêt (fenêtre d'Epic de la personne ouverte)"),
        Issue::Fermee => format!("{debut} : arrêt (fenêtre fermée par Frogtend)"),
        Issue::Muette => format!("{debut} : arrêt (page muette, délai dépassé, en {duree_ms} ms)"),
        Issue::CookiesIllisibles => format!("{debut} : non tenté (cookies du navigateur illisibles)"),
        Issue::SansSouvenir => format!("{debut} : non tenté (Se souvenir de moi : absent)"),
        Issue::DejaConnecte => format!("{debut} : non tenté (connexion déjà présente)"),
        Issue::Occupe(o) => format!("{debut} : arrêt (occupé : {})", o.code()),
        Issue::AutreProfil => format!("{debut} : arrêt (profil changé)"),
    }
}

/// Le fichier du relevé (diagnostic seulement : jamais montré ; remplacé à chaque relevé).
pub fn fichier_releve(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("epic-confirmation-releve.json")
}

/// Le contenu du fichier du relevé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FichierReleve {
    pub lu_le: u64,
    pub issue: String,
    pub duree_ms: u64,
    pub page: Option<RelevePage>,
    /// Les cookies de connexion présents AVANT la visite (`connexion_avant`, liste fermée de noms).
    pub avant: Vec<String>,
}

impl FichierReleve {
    pub fn depuis(issue: &Issue, lu_le: u64, duree_ms: u128, avant: Vec<String>) -> Self {
        let page = match issue {
            Issue::Releve(r) => Some(r.clone()),
            _ => None,
        };
        FichierReleve { lu_le, issue: issue.code().into(), duree_ms: u64::try_from(duree_ms).unwrap_or(u64::MAX), page, avant }
    }
}

/// Écrit le fichier du relevé ; jamais dans un dossier de profil disparu.
pub fn ecrire_releve(dossier_profil: &Path, f: &FichierReleve) -> Resultat<()> {
    dossier_present(dossier_profil)?;
    crate::gratuits::ecrire_json_atomique(&fichier_releve(dossier_profil), f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nd(l: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
        Some(l.iter().map(|(n, d)| (n.to_string(), d.to_string())).collect())
    }

    #[test]
    fn confirmable_seulement_deconnecte_avec_se_souvenir() {
        let rm = nd(&[("EPIC_SSO_RM", ".epicgames.com")]);
        assert!(confirmable(Some(false), &rm));
        assert!(!confirmable(Some(true), &rm), "connecté : rien à confirmer");
        assert!(!confirmable(None, &rm), "pas sûr : rien");
        assert!(!confirmable(Some(false), &None), "illisible : rien");
        assert!(!confirmable(Some(false), &nd(&[])));
        assert!(!confirmable(Some(false), &nd(&[("EPIC_SSO_RM", "evilepicgames.com")])), "domaine d'Epic exigé");
        assert!(!confirmable(Some(false), &nd(&[("EPIC_SSO_RM2", ".epicgames.com")])), "nom exact");
    }

    #[test]
    fn la_preuve_exige_connecte_et_epic_sso() {
        let sso = nd(&[("EPIC_SSO", ".epicgames.com")]);
        assert!(preuve_de_connexion(Some(true), &sso));
        assert!(!preuve_de_connexion(Some(false), &sso));
        assert!(!preuve_de_connexion(None, &sso));
        assert!(!preuve_de_connexion(Some(true), &None));
        assert!(!preuve_de_connexion(Some(true), &nd(&[("EPIC_SSO_RM", ".epicgames.com")])), "RM seul ne prouve rien");
        assert!(!preuve_de_connexion(Some(true), &nd(&[("EPIC_SSO", "epicgames.dev")])));
        assert!(!preuve_de_connexion(Some(true), &nd(&[("EPIC_SSO_SESSION", ".epicgames.com")])), "nom exact");
    }

    #[test]
    fn une_tentative_par_deconnexion_et_jamais_deux_en_6_h() {
        let t0 = 1_800_000_000;
        assert_eq!(decider(Some(Tentative::default()), t0), Decision::Tenter);
        assert_eq!(decider(None, t0), Decision::Illisible);
        assert_eq!(decider(Some(Tentative { episode_tente: true, derniere: 1 }), t0), Decision::DejaFait);
        assert_eq!(decider(Some(Tentative { episode_tente: false, derniere: t0 - ECART_MIN_S + 1 }), t0), Decision::TropRecent);
        assert_eq!(decider(Some(Tentative { episode_tente: false, derniere: t0 - ECART_MIN_S }), t0), Decision::Tenter);
        // Horloge reculée : l'écart absolu compte.
        assert_eq!(decider(Some(Tentative { episode_tente: false, derniere: t0 + 60 }), t0), Decision::TropRecent);
        assert_eq!(tentative_prise(t0), Tentative { episode_tente: true, derniere: t0 });
    }

    #[test]
    fn la_remise_a_zero_garde_la_date() {
        assert_eq!(apres_preuve(Some(Tentative { episode_tente: true, derniere: 7 }), 99), Some(Tentative { episode_tente: false, derniere: 7 }));
        assert_eq!(apres_preuve(Some(Tentative { episode_tente: false, derniere: 7 }), 99), None);
        // Illisible : réécrit propre, daté de maintenant (les 6 h repartent : jamais un relevé tout de suite).
        assert_eq!(apres_preuve(None, 99), Some(Tentative { episode_tente: false, derniere: 99 }));
        assert_eq!(decider(apres_preuve(None, 1_800_000_000), 1_800_000_001), Decision::TropRecent);
    }

    #[test]
    fn le_fichier_de_la_tentative_absent_illisible_ou_inconnu() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(lire_tentative(d.path()), Some(Tentative::default()), "absent : jamais tenté");
        ecrire_tentative(d.path(), &tentative_prise(42)).unwrap();
        assert_eq!(lire_tentative(d.path()), Some(Tentative { episode_tente: true, derniere: 42 }));
        assert!(!d.path().join("gratuits").join("epic-confirmation.json.provisoire").exists());
        std::fs::write(fichier_tentative(d.path()), b"{pas du json").unwrap();
        assert_eq!(lire_tentative(d.path()), None);
        std::fs::write(fichier_tentative(d.path()), br#"{"episode_tente":false,"derniere":0,"compte":"x"}"#).unwrap();
        assert_eq!(lire_tentative(d.path()), None, "une forme inconnue est illisible");
        // Un dossier à la place du fichier : illisible aussi (jamais « jamais tenté »).
        let e = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(fichier_tentative(e.path())).unwrap();
        assert_eq!(decider(lire_tentative(e.path()), 1), Decision::Illisible);
        // L8 : un fichier trop gros n'est même pas lu : illisible (compté comme fait).
        let g = tempfile::tempdir().unwrap();
        ecrire_tentative(g.path(), &Tentative::default()).unwrap();
        let mut gros = br#"{"episode_tente":false,"derniere":0}"#.to_vec();
        gros.resize(TAILLE_MAX_TENTATIVE as usize + 1, b' ');
        std::fs::write(fichier_tentative(g.path()), &gros).unwrap();
        assert_eq!(lire_tentative(g.path()), None);
        gros.truncate(TAILLE_MAX_TENTATIVE as usize);
        std::fs::write(fichier_tentative(g.path()), &gros).unwrap();
        assert_eq!(lire_tentative(g.path()), Some(Tentative::default()), "à la limite : lu");
    }

    /// L2 : rien ne s'écrit dans le dossier d'un profil disparu (jamais recréé).
    #[test]
    fn rien_ne_s_ecrit_chez_un_profil_disparu() {
        let d = tempfile::tempdir().unwrap();
        let parti = d.path().join("profils").join("p1");
        assert!(ecrire_tentative(&parti, &tentative_prise(1)).is_err());
        assert!(ecrire_releve(&parti, &FichierReleve::depuis(&Issue::Muette, 1, 1, Vec::new())).is_err());
        assert_eq!(noter_tentative(&parti, 1), Err(Issue::NonNote), "écriture impossible : NonNote, Epic jamais contacté");
        assert!(!parti.exists(), "le dossier n'est jamais recréé");
        std::fs::create_dir_all(&parti).unwrap();
        assert_eq!(noter_tentative(&parti, 5), Ok(()));
        assert_eq!(lire_tentative(&parti), Some(Tentative { episode_tente: true, derniere: 5 }));
    }

    #[test]
    fn la_remise_a_zero_seulement_sur_preuve() {
        let d = tempfile::tempdir().unwrap();
        let sso = nd(&[("EPIC_SSO", ".epicgames.com")]);
        // Pas de fichier : rien n'est créé.
        assert!(!remettre_a_zero_si_prouve(d.path(), Some(true), &sso, 9));
        assert!(!fichier_tentative(d.path()).exists());
        ecrire_tentative(d.path(), &tentative_prise(100)).unwrap();
        // « Connecté » sans EPIC_SSO, ou EPIC_SSO sans « connecté » : rien.
        assert!(!remettre_a_zero_si_prouve(d.path(), Some(true), &nd(&[("EPIC_SSO_RM", ".epicgames.com")]), 9));
        assert!(!remettre_a_zero_si_prouve(d.path(), Some(false), &sso, 9));
        assert_eq!(lire_tentative(d.path()), Some(Tentative { episode_tente: true, derniere: 100 }));
        assert!(remettre_a_zero_si_prouve(d.path(), Some(true), &sso, 9));
        assert_eq!(lire_tentative(d.path()), Some(Tentative { episode_tente: false, derniere: 100 }));
    }

    /// R7 : ce que la vérification tire des cookies — « pas connecté » avec `EPIC_SSO` présent ne rend JAMAIS l'épisode.
    #[test]
    fn la_verification_ne_rend_l_episode_que_sur_preuve() {
        let d = tempfile::tempdir().unwrap();
        ecrire_tentative(d.path(), &tentative_prise(100)).unwrap();
        let sso_rm = nd(&[("EPIC_SSO", ".epicgames.com"), ("EPIC_SSO_RM", ".epicgames.com")]);
        assert_eq!(apres_verification(d.path(), Some(false), &sso_rm, 9), (true, false));
        assert_eq!(apres_verification(d.path(), None, &sso_rm, 9), (false, false));
        assert_eq!(lire_tentative(d.path()), Some(Tentative { episode_tente: true, derniere: 100 }), "épisode gardé");
        assert_eq!(apres_verification(d.path(), Some(true), &sso_rm, 9), (false, true));
        assert_eq!(lire_tentative(d.path()), Some(Tentative { episode_tente: false, derniere: 100 }));
    }

    /// S-I1 : le cœur décide lui-même, sur les NOMS des cookies, avant d'aller chez Epic.
    #[test]
    fn avant_la_visite_le_coeur_decide() {
        assert_eq!(avant_visite(&None), Some(Issue::CookiesIllisibles));
        assert_eq!(avant_visite(&nd(&[])), Some(Issue::SansSouvenir));
        assert_eq!(avant_visite(&nd(&[("EPIC_SSO", ".epicgames.com")])), Some(Issue::SansSouvenir));
        assert_eq!(avant_visite(&nd(&[("EPIC_SSO_RM", "evilepicgames.com")])), Some(Issue::SansSouvenir), "domaine d'Epic exigé");
        let rm = ("EPIC_SSO_RM", ".epicgames.com");
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_SSO", ".epicgames.com"), ("EPIC_BEARER_TOKEN", "www.epicgames.com")])), Some(Issue::DejaConnecte));
        assert_eq!(avant_visite(&nd(&[rm])), None);
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_SSO", ".epicgames.com")])), None, "EPIC_SSO seul : pas la preuve d'une connexion");
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_BEARER_TOKEN", ".epicgames.com")])), None);
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_SSO", "evil.com"), ("EPIC_BEARER_TOKEN", "evil.com")])), None, "hors d'Epic : ne compte pas");
        // Ce qui est gardé pour la preuve de 0.282.0 : des noms d'une liste fermée seulement.
        assert_eq!(connexion_avant(&nd(&[rm])), Vec::<String>::new());
        assert_eq!(connexion_avant(&nd(&[rm, ("EPIC_SSO", ".epicgames.com"), ("autre", ".epicgames.com")])), ["EPIC_SSO"]);
        assert_eq!(connexion_avant(&None), Vec::<String>::new());
        for i in [Issue::CookiesIllisibles, Issue::SansSouvenir, Issue::DejaConnecte] {
            assert!(!i.ecrit_un_releve(), "aucune visite : rien d'écrit");
        }
    }

    #[test]
    fn l_attente_s_interrompt_sur_le_profil_et_la_partie() {
        let partie = || Reperes { partie: true, ..Reperes::default() };
        assert_eq!(interruption(true, "seb", Some("flip"), Reperes::default), Some(Interruption::AutreProfil));
        assert_eq!(interruption(false, "seb", None, Reperes::default), Some(Interruption::AutreProfil));
        assert_eq!(interruption(true, "seb", Some("seb"), partie), Some(Interruption::Occupe(Occupation::Partie)));
        assert_eq!(interruption(false, "seb", Some("seb"), partie), None, "un clic n'est pas gardé");
        assert_eq!(interruption(true, "seb", Some("seb"), Reperes::default), None);
        assert_eq!(Issue::from(Interruption::AutreProfil), Issue::AutreProfil);
        assert!(!Issue::AutreProfil.ecrit_un_releve(), "jamais écrit chez un autre profil");
        assert!(Issue::Occupe(Occupation::Taodbox).ecrit_un_releve());
    }

    /// m-c / m-d : un arrêt AVANT la tentative notée ne consomme pas l'épisode (le relevé reste possible ensuite).
    #[test]
    fn un_arret_avant_la_tentative_ne_consomme_pas_l_episode() {
        let rm = nd(&[("EPIC_SSO_RM", ".epicgames.com"), ("EPIC_SSO", ".epicgames.com")]);
        let partie = Some(Interruption::Occupe(Occupation::Partie));
        for (fermee, personne, inter, attendu) in [
            (true, false, None, Issue::Fermee),
            (false, true, None, Issue::FenetreDeLaPersonne),
            (false, false, partie, Issue::Occupe(Occupation::Partie)),
            (false, false, Some(Interruption::AutreProfil), Issue::AutreProfil),
            (true, true, partie, Issue::Fermee),
        ] {
            let d = tempfile::tempdir().unwrap();
            assert_eq!(preparer_visite(d.path(), 7, &rm, fermee, personne, inter), Err(attendu.clone()), "{attendu:?}");
            assert!(!fichier_tentative(d.path()).exists(), "{attendu:?} : rien de noté");
            assert_eq!(decider(lire_tentative(d.path()), 8), Decision::Tenter, "{attendu:?} : l'épisode reste à prendre");
        }
        // Fenêtre fermée avant noter_tentative, même avec des cookies illisibles : rien de noté non plus.
        let d = tempfile::tempdir().unwrap();
        assert!(preparer_visite(d.path(), 7, &None, true, false, None).is_err());
        assert!(!fichier_tentative(d.path()).exists());
        // Rien n'arrête : la tentative est notée, et les cookies de connexion d'avant sont rendus.
        assert_eq!(preparer_visite(d.path(), 7, &rm, false, false, None), Ok(vec!["EPIC_SSO".to_string()]));
        assert_eq!(lire_tentative(d.path()), Some(Tentative { episode_tente: true, derniere: 7 }));
        // Écriture impossible : NonNote.
        let parti = d.path().join("parti");
        assert_eq!(preparer_visite(&parti, 7, &rm, false, false, None), Err(Issue::NonNote));
    }

    #[test]
    fn avant_toute_fenetre_le_navigateur_puis_la_tentative() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::PasDeNavigateur));
        std::fs::create_dir_all(crate::gratuits::dossier_navigateur(d.path())).unwrap();
        assert_eq!(decider_releve(d.path(), 1), Ok(()));
        ecrire_tentative(d.path(), &tentative_prise(1)).unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::NonTente(Decision::DejaFait)));
        std::fs::write(fichier_tentative(d.path()), b"?").unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::NonTente(Decision::Illisible)));
    }

    /// S-I3 : script, titre et navigation de la fenêtre du relevé, chacun par sa fonction pure.
    #[test]
    fn script_titre_et_navigation_seulement_chez_epic() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        let ok = r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":1,"r":[],"d":[],"l":"fr","s":true}"#;
        let t = format!("{PREFIXE_RELEVE}{ok}");
        assert!(titre_crois(Some(&u("https://www.epicgames.com/id/login")), &t).is_some());
        for non in ["https://evil.com/", "http://www.epicgames.com/id/login", "about:blank", "https://evilepicgames.com/"] {
            assert_eq!(titre_crois(Some(&u(non)), &t), None, "{non}");
            assert!(!injecter_sur(Some(&u(non))), "{non}");
        }
        assert_eq!(titre_crois(None, &t), None);
        assert!(!injecter_sur(None));
        assert!(injecter_sur(Some(&u("https://store.epicgames.com/fr/"))));
        let drapeau = std::sync::atomic::AtomicBool::new(false);
        assert!(naviguer(&u("about:blank"), &drapeau) && naviguer(&u("https://www.epicgames.com/id/login"), &drapeau));
        assert!(!drapeau.load(std::sync::atomic::Ordering::SeqCst));
        assert!(!naviguer(&u("https://accounts.google.com/"), &drapeau));
        assert!(drapeau.load(std::sync::atomic::Ordering::SeqCst), "hors d'Epic : le drapeau est levé");
    }

    /// Le faux suivi d'un relevé : chaque repère devient vrai au tour donné (`None` : jamais).
    #[derive(Default)]
    struct Faux {
        tour: u32,
        releve: Option<u32>,
        hors: Option<u32>,
        personne: Option<u32>,
        inter: Option<(u32, Interruption)>,
        fermee: Option<u32>,
        ecoulee: Option<u32>,
        interrogee: std::cell::Cell<u32>,
    }

    fn au(t: u32, quand: Option<u32>) -> bool {
        quand.is_some_and(|q| t >= q)
    }

    impl SuiviReleve for Faux {
        fn releve(&mut self) -> Option<RelevePage> {
            au(self.tour, self.releve).then(|| RelevePage { h: "www".into(), c: "id_login".into(), pl: false, q: false, b: 1, r: vec![], d: vec![], l: "fr".into(), s: true })
        }
        fn hors_epic(&self) -> bool {
            au(self.tour, self.hors)
        }
        fn fenetre_de_la_personne(&self) -> bool {
            au(self.tour, self.personne)
        }
        async fn interruption(&self) -> Option<Interruption> {
            self.interrogee.set(self.interrogee.get() + 1);
            self.inter.filter(|(q, _)| self.tour >= *q).map(|(_, i)| i)
        }
        fn fermee(&self) -> bool {
            au(self.tour, self.fermee)
        }
        fn ecoulee(&self) -> bool {
            au(self.tour, self.ecoulee)
        }
        async fn attendre(&mut self) {
            self.tour += 1;
        }
    }

    fn suivre(f: &mut Faux) -> Issue {
        tauri::async_runtime::block_on(suivre_releve(f))
    }

    /// R4 / L1 : l'attente du relevé s'arrête au premier repère, relu à CHAQUE tour (profil et partie compris).
    #[test]
    fn l_attente_du_releve() {
        assert!(matches!(suivre(&mut Faux { releve: Some(2), ecoulee: Some(9), ..Faux::default() }), Issue::Releve(_)));
        assert_eq!(suivre(&mut Faux { hors: Some(1), ecoulee: Some(9), ..Faux::default() }), Issue::HorsEpic);
        assert_eq!(suivre(&mut Faux { personne: Some(3), ecoulee: Some(9), ..Faux::default() }), Issue::FenetreDeLaPersonne);
        assert_eq!(suivre(&mut Faux { fermee: Some(1), ecoulee: Some(9), ..Faux::default() }), Issue::Fermee);
        assert_eq!(suivre(&mut Faux { ecoulee: Some(4), ..Faux::default() }), Issue::Muette);
        // Une partie qui démarre au 5e tour arrête le relevé : la garde est relue à chaque tour.
        let mut f = Faux { inter: Some((5, Interruption::Occupe(Occupation::Partie))), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(suivre(&mut f), Issue::Occupe(Occupation::Partie));
        assert_eq!(f.interrogee.get(), 6);
        // Le profil changé (la fenêtre est fermée en même temps) : « autre profil », jamais « fermée ».
        let mut f = Faux { inter: Some((2, Interruption::AutreProfil)), fermee: Some(2), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(suivre(&mut f), Issue::AutreProfil);
        // La fenêtre de la personne gagne sur tout le reste, sauf un relevé déjà arrivé.
        assert_eq!(suivre(&mut Faux { personne: Some(0), fermee: Some(0), ecoulee: Some(0), ..Faux::default() }), Issue::FenetreDeLaPersonne);
        assert!(matches!(suivre(&mut Faux { releve: Some(0), personne: Some(0), ..Faux::default() }), Issue::Releve(_)));
    }

    fn titre(json: &str) -> String {
        format!("{PREFIXE_RELEVE}{json}")
    }

    #[test]
    fn le_releve_ne_passe_que_des_codes_de_la_liste() {
        let ok = r#"{"h":"www","c":"id_login_switch_account","pl":false,"q":true,"b":1,"r":["id","submit"],"d":[],"l":"fr","s":true}"#;
        let r = lire_titre_releve(&titre(ok)).expect("relevé valide");
        assert_eq!((r.h.as_str(), r.c.as_str(), r.b, r.l.as_str()), ("www", "id_login_switch_account", 1, "fr"));
        assert_eq!(r.r, ["id", "submit"]);
        for faux in [
            r#"{"h":"evil.com","c":"id_login","pl":false,"q":false,"b":0,"r":[],"d":[],"l":"fr","s":true}"#,
            r#"{"h":"www","c":"/id/login","pl":false,"q":false,"b":0,"r":[],"d":[],"l":"fr","s":true}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":10,"r":[],"d":[],"l":"fr","s":true}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":0,"r":["Continuer"],"d":[],"l":"fr","s":true}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":0,"r":[],"d":["seb@exemple.fr"],"l":"fr","s":true}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":0,"r":[],"d":["mdp","mdp"],"l":"fr","s":true}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":0,"r":[],"d":[],"l":"de","s":true}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":0,"r":[],"d":[],"l":"fr","s":true,"nom":"Seb"}"#,
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":-1,"r":[],"d":[],"l":"fr","s":true}"#,
            "pas du json",
        ] {
            assert_eq!(lire_titre_releve(&titre(faux)), None, "{faux}");
        }
        assert_eq!(lire_titre_releve(ok), None, "sans le préfixe");
        assert_eq!(lire_titre_releve(&format!("FROGTEND:{ok}")), None);
        assert_eq!(lire_titre_releve(&titre(&format!("{ok}{}", " ".repeat(400)))), None, "trop long");
    }

    #[test]
    fn la_navigation_reste_chez_epic() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        for ok in ["https://www.epicgames.com/id/login/switch-account", "https://store.epicgames.com/en-US/", "https://epicgames.com/", "about:blank"] {
            assert!(navigation_permise(&u(ok)), "{ok}");
        }
        for non in [
            "http://www.epicgames.com/id/login",
            "https://www.epicgames.com.evil.com/",
            "https://evilepicgames.com/",
            "https://www.unrealengine.com/",
            "https://accounts.google.com/",
            "javascript:alert(1)",
            "file:///C:/",
        ] {
            assert!(!navigation_permise(&u(non)), "{non}");
            assert!(!page_epic(&u(non)), "{non}");
        }
        assert!(!page_epic(&u("about:blank")), "le script ne va que sur une page d'Epic");
        assert!(page_epic(&u("https://www.epicgames.com/id/login")));
    }

    #[test]
    fn le_journal_ne_dit_que_des_codes_et_des_nombres() {
        let r = RelevePage { h: "www".into(), c: "id_login_switch_account".into(), pl: true, q: true, b: 1, r: vec!["id".into()], d: vec![], l: "fr".into(), s: true };
        assert_eq!(
            journal("p1", &Issue::Releve(r), 1234),
            "relevé de la confirmation Epic (profil p1) : hôte www, chemin id_login_switch_account, préfixe de langue oui, requête oui, boutons « Continuer » 1, repères id, défis aucun, langue fr, page stable oui, en 1234 ms"
        );
        assert_eq!(journal("p1", &Issue::NonTente(Decision::DejaFait), 0), "relevé de la confirmation Epic (profil p1) : non tenté (déjà fait pour cette déconnexion)");
        assert_eq!(journal("p1", &Issue::NonTente(Decision::Illisible), 0), "relevé de la confirmation Epic (profil p1) : non tenté (fichier de la tentative illisible, compté comme fait)");
        assert_eq!(journal("p1", &Issue::HorsEpic, 0), "relevé de la confirmation Epic (profil p1) : arrêt (navigation hors d'Epic refusée)");
        assert_eq!(journal("p1", &Issue::Muette, 45000), "relevé de la confirmation Epic (profil p1) : arrêt (page muette, délai dépassé, en 45000 ms)");
        assert_eq!(journal("p1", &Issue::Occupe(Occupation::Taodbox), 0), "relevé de la confirmation Epic (profil p1) : arrêt (occupé : taodbox)");
        assert_eq!(journal("p1", &Issue::SansSouvenir, 0), "relevé de la confirmation Epic (profil p1) : non tenté (Se souvenir de moi : absent)");
        let codes: Vec<&str> = [
            Issue::PasDeNavigateur,
            Issue::NonTente(Decision::DejaFait),
            Issue::NonTente(Decision::TropRecent),
            Issue::NonTente(Decision::Illisible),
            Issue::NonNote,
            Issue::FenetreImpossible,
            Issue::HorsEpic,
            Issue::FenetreDeLaPersonne,
            Issue::Fermee,
            Issue::Muette,
            Issue::CookiesIllisibles,
            Issue::SansSouvenir,
            Issue::DejaConnecte,
            Issue::Occupe(Occupation::Partie),
            Issue::AutreProfil,
        ]
        .iter()
        .map(Issue::code)
        .collect();
        assert!(codes.iter().all(|c| c.chars().all(|x| x.is_ascii_lowercase() || x == '_')));
        // Seule une tentative réelle écrit un fichier de relevé.
        assert!(!Issue::NonTente(Decision::DejaFait).ecrit_un_releve() && !Issue::PasDeNavigateur.ecrit_un_releve() && !Issue::NonNote.ecrit_un_releve());
        assert!(Issue::Muette.ecrit_un_releve() && Issue::HorsEpic.ecrit_un_releve() && Issue::FenetreImpossible.ecrit_un_releve());
    }

    #[test]
    fn le_fichier_du_releve() {
        let d = tempfile::tempdir().unwrap();
        let f = FichierReleve::depuis(&Issue::Muette, 5, 45_000, vec!["EPIC_SSO".into()]);
        ecrire_releve(d.path(), &f).unwrap();
        let lu: FichierReleve = serde_json::from_slice(&std::fs::read(fichier_releve(d.path())).unwrap()).unwrap();
        assert_eq!(lu, FichierReleve { lu_le: 5, issue: "muette".into(), duree_ms: 45_000, page: None, avant: vec!["EPIC_SSO".into()] });
        assert_eq!(fichier_releve(d.path()), d.path().join("gratuits").join("epic-confirmation-releve.json"));
    }

    /// Le script du relevé ne fait que REGARDER (exigence de Seb, 26/12) : aucune action, aucune lecture interdite.
    #[test]
    fn le_script_du_releve_ne_touche_a_rien() {
        let s = SCRIPT_RELEVE;
        for interdit in [
            "click",
            "dispatchEvent",
            ".focus",
            ".value",
            "document.cookie",
            "localStorage",
            "sessionStorage",
            "innerText",
            "innerHTML",
            "outerHTML",
            "fetch(",
            "XMLHttpRequest",
            "sendBeacon",
            "MouseEvent",
            "KeyboardEvent",
            "PointerEvent",
            "submit()",
            "location.href =",
            "location.assign",
            "location.replace",
            "window.open",
            "contentDocument",
            "getAttribute('value')",
            "getAttribute('aria-label')",
            "getAttribute('title')",
            ".alt",
        ] {
            assert!(!s.contains(interdit), "interdit dans le script du relevé : {interdit}");
        }
        // `textContent` : une seule fois, pour le libellé d'un bouton comparé à la liste.
        assert_eq!(s.matches("textContent").count(), 1);
        let ligne = s.lines().find(|l| l.contains("textContent")).unwrap();
        assert!(ligne.contains("const libelleAttendu = (b) => LIBELLES.includes("), "{ligne}");
        assert!(s.contains("const LIBELLES = ['continue', 'continuer'];"));
        // Le titre ne porte que le relevé (codes et nombres).
        assert_eq!(s.matches("document.title =").count(), 1);
        assert!(s.contains("document.title = 'FROGTEND-RELEVE:' + JSON.stringify(r);"));
        // Le libellé est comparé par égalité (jamais « contient ») et jamais rendu.
        assert!(!s.contains(".includes('continu") && !s.contains("indexOf(") && !s.contains("startsWith('continu"));
        // Document principal seulement, jamais un lien.
        assert!(s.contains("document.querySelectorAll('button, [role=\"button\"]')"));
        assert!(s.contains("b.tagName !== 'A'"));
        // Une seule fois par page, attente bornée.
        assert!(s.contains("if (window.__frogtendReleve) return;") && s.contains("setTimeout(() => finir(false), 20000);"));
        // Aucune autre porte de sortie ni d'action (J2, J4, J5) : ni code construit, ni envoi, ni image, ni message.
        for interdit in [
            "eval(",
            "Function(",
            "requestSubmit",
            "new Image",
            ".src",
            "postMessage",
            "setTimeout('",
            "setTimeout(\"",
            "setInterval",
            "import(",
            "globalThis",
            "Reflect",
            "prototype",
            "opener",
            "WebSocket",
            "EventSource",
            "Worker",
            "navigator",
            "`",
            "\\x",
            "\\u",
            "fromCharCode",
            "atob",
        ] {
            assert!(!s.contains(interdit), "interdit dans le script du relevé : {interdit}");
        }
        // J1, J3, J7 : jamais d'accès par crochets (`b['cli' + 'ck']`, `document['coo' + 'kie']`) : hors des chaînes et
        // des expressions régulières, un `[` n'ouvre qu'un tableau.
        assert_eq!(acces_par_crochets(&squelette(s)), Vec::<String>::new());
    }

    /// Le code sans ses commentaires, ses chaînes ni ses expressions régulières (remplacées par des marques vides).
    fn squelette(s: &str) -> String {
        let c: Vec<char> = s.chars().collect();
        let mut o = String::new();
        let mut i = 0;
        let precedent = |o: &str| o.trim_end().chars().last();
        while i < c.len() {
            let x = c[i];
            if x == '/' && c.get(i + 1) == Some(&'/') {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if x == '\'' || x == '"' || x == '`' {
                i += 1;
                while i < c.len() && c[i] != x {
                    if c[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
                o.push_str("''");
                continue;
            }
            if x == '/' && precedent(&o).is_none_or(|p| "=(,:!&|?;{}[".contains(p)) {
                i += 1;
                let mut classe = false;
                while i < c.len() && (classe || c[i] != '/') {
                    match c[i] {
                        '\\' => i += 1,
                        '[' => classe = true,
                        ']' => classe = false,
                        _ => {}
                    }
                    i += 1;
                }
                i += 1;
                while i < c.len() && c[i].is_ascii_alphabetic() {
                    i += 1;
                }
                o.push_str("/r/");
                continue;
            }
            o.push(x);
            i += 1;
        }
        o
    }

    /// Les `[` qui suivent un nom, un appel ou un crochet (un accès par crochets), avec leur contexte.
    fn acces_par_crochets(sq: &str) -> Vec<String> {
        let c: Vec<char> = sq.chars().collect();
        let mut fautes = Vec::new();
        for (i, &x) in c.iter().enumerate() {
            if x != '[' {
                continue;
            }
            let p = c[..i].iter().rev().find(|ch| !ch.is_whitespace());
            if p.is_some_and(|p| p.is_alphanumeric() || "_$)]'/".contains(*p)) {
                fautes.push(c[i.saturating_sub(20)..(i + 10).min(c.len())].iter().collect());
            }
        }
        fautes
    }

    #[test]
    fn le_squelette_voit_les_acces_par_crochets() {
        assert_eq!(acces_par_crochets(&squelette("const a = [1]; const b = [...x];")).len(), 0);
        assert_eq!(acces_par_crochets(&squelette("b['cli' + 'ck']();")).len(), 1);
        assert_eq!(acces_par_crochets(&squelette("document ['coo' + 'kie'];")).len(), 1);
        assert_eq!(acces_par_crochets(&squelette("f()[0]; l[i];")).len(), 2);
        assert_eq!(acces_par_crochets(&squelette("q('iframe[src*=\"x\"]'); const r = /^[a-z]/; // a[b]")).len(), 0);
        assert_eq!(acces_par_crochets(&squelette("x.replace(/\\s+/g, ' ')[0]")).len(), 1);
    }
}
