//! 0.282.0 (Seb 27/12) : Epic « Ravis de vous retrouver » — la CONFIRMATION AUTOMATIQUE du compte. La connexion
//! « compte » d'Epic dure environ 8 h ; « Se souvenir de moi » (`EPIC_SSO_RM`) mène ensuite à une page de CHOIX DE
//! COMPTE (une carte du compte retenu, « Utiliser un autre compte », « Gérer les comptes ») où un clic sur la carte
//! reconnecte, sans mot de passe. Frogtend fait ce clic tout seul, SEULEMENT sur la page exacte vue chez Seb (hôte www,
//! chemin `/id/login`, titre « Ravis de vous retrouver » en liste fermée, exactement une carte, « Utiliser un autre
//! compte » une fois, aucun défi) ; au moindre doute, pas de clic et une issue fermée.
//!
//! Le cœur DÉCIDE, deux scripts CONSTANTS exécutent : le relevé (`epic-releve.js`, il regarde) puis, en phase « clic »
//! seulement, `epic-clic.js` (il revérifie dans le même document et fait un seul `element.click()`). Ni SendInput, ni
//! protocole DevTools, ni faux mouvements, ni usurpation d'empreinte. Aucun texte de la page n'est lu par les scripts
//! (libellés fixes reconnus par XPath constant) ; le texte de la carte n'est jamais lu, rendu ni journalisé.
//!
//! Ce module garde la logique pure (testée) :
//! - « confirmable » : `EPIC_SSO_RM` présent alors que le compte n'est pas connecté (noms de cookies seulement) ;
//! - avant la visite : `EPIC_SSO` et `EPIC_BEARER_TOKEN` tous deux ABSENTS (sinon la preuve serait impossible) ;
//! - la tentative, UNE par déconnexion, consommée au moment du CLIC seulement ; la visite, elle, est datée AVANT d'aller
//!   chez Epic (jamais deux à moins de 6 h) ; fichier illisible = déjà fait ; deux échecs de suite COUPENT le clic
//!   automatique jusqu'à une connexion prouvée (faite par la personne) ;
//! - la lecture du relevé et du retour du clic (codes d'une liste FERMÉE et nombres, tout le reste est refusé) ;
//! - la décision de cliquer, la pause naturelle (2,5 à 4,5 s, par tranches, arrêts relus), la preuve (les deux cookies
//!   apparus ET la boutique qui dit « connecté ») ;
//! - l'issue rendue à l'interface (liste fermée), la ligne du journal et le petit fichier du relevé (identifiant de
//!   profil, codes, nombres : jamais une adresse, un libellé, un nom de compte ni une valeur de cookie).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::boutiques::{domaine_epic, se_souvenir_epic, SeSouvenirEpic};
use crate::erreurs::{Erreur, Resultat};
use crate::passages::{occupe_pour_un_passage, Occupation, Reperes};

/// Le cookie de la connexion « compte » d'Epic (sa présence, avec « connecté », prouve une connexion).
pub const COOKIE_EPIC_SESSION: &str = "EPIC_SSO";

/// Pas deux visites à moins de 6 h d'écart, même après une preuve de connexion.
pub const ECART_MIN_S: u64 = 6 * 3600;

/// Deux échecs de suite coupent le clic automatique (Seb, 27/12) jusqu'à une connexion prouvée.
pub const ECHECS_MAX: u8 = 2;

/// L'adresse ouverte pour la confirmation : la même que la connexion de la personne (`gratuits_connexion_epic`).
pub const ADRESSE_CONNEXION_EPIC: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fstore.epicgames.com%2Fen-US%2F";

/// Le début du titre rendu par le script du relevé.
pub const PREFIXE_RELEVE: &str = "FROGTEND-RELEVE:";
/// Le début du titre rendu par le script du clic.
pub const PREFIXE_CLIC: &str = "FROGTEND-CLIC:";
/// 0.285.0 : le début du titre rendu par le script « Sign in » de la boutique.
pub const PREFIXE_CONNEXION: &str = "FROGTEND-CONNEXION:";

/// Le script du relevé : la reconnaissance commune puis le relevé, collés (constant : aucune donnée n'y est ajoutée).
pub const SCRIPT_RELEVE: &str = concat!(include_str!("../ressources/gratuits/epic-reconnaissance.js"), include_str!("../ressources/gratuits/epic-releve.js"));
/// Le script du clic : la MÊME reconnaissance puis le clic (constant, injecté une fois, en phase « clic » seulement).
pub const SCRIPT_CLIC: &str = concat!(include_str!("../ressources/gratuits/epic-reconnaissance.js"), include_str!("../ressources/gratuits/epic-clic.js"));
/// 0.285.0 (Seb 29/12) : le script « Sign in » de la boutique : la MÊME reconnaissance puis le clic sur « Sign in »
/// (constant, injecté au plus une fois par épisode, seulement après le clic sur la carte et une boutique « pas connecté »).
pub const SCRIPT_CONNEXION: &str = concat!(include_str!("../ressources/gratuits/epic-reconnaissance.js"), include_str!("../ressources/gratuits/epic-connexion.js"));

/// « Confirmable » (pur, testé) : le compte est vu NON connecté et « Se souvenir de moi » est là (Epic se souvient du
/// compte : la page de choix de compte est probable). Illisible ou connecté : faux.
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
    /// Le clic a déjà été tenté pour cette déconnexion (0.281.0 : le relevé ; 0.282.0 : le CLIC seulement).
    pub episode_tente: bool,
    /// La date (secondes) de la dernière visite chez Epic (0 : jamais).
    pub derniere: u64,
    /// 0.282.0 : les échecs de suite (deux coupent le clic automatique). Absent des fichiers de 0.281.0 : zéro.
    #[serde(default)]
    pub echecs: u8,
    /// 0.282.0 (relecture I5) : les pages muettes ou instables AVANT le clic pour cette déconnexion ; à la deuxième,
    /// l'épisode est pris (jamais compté comme un échec de la règle des deux). Absent des anciens fichiers : zéro.
    #[serde(default)]
    pub muettes: u8,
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

/// Rien ne s'écrit dans le dossier d'un profil qui n'existe plus (supprimé pendant une confirmation) : jamais recréé.
/// Relecture l4 : seul `<profil>/gratuits` peut être créé, par `create_dir` (jamais `create_dir_all`, qui recréerait
/// le dossier du profil lui-même).
fn dossier_gratuits(dossier_profil: &Path) -> Resultat<PathBuf> {
    if !dossier_profil.is_dir() {
        return Err(Erreur::Disque("Le dossier du profil n'existe plus.".into()));
    }
    let g = dossier_profil.join("gratuits");
    match std::fs::create_dir(&g) {
        Ok(()) => Ok(g),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && g.is_dir() => Ok(g),
        Err(e) => Err(e.into()),
    }
}

/// Écrit un petit fichier JSON dans `<profil>/gratuits` (provisoire posé sur le disque, puis renommé), sans jamais
/// créer d'autre dossier que `gratuits`.
fn ecrire_dans_gratuits<T: Serialize>(dossier_profil: &Path, nom: &str, valeur: &T) -> Resultat<()> {
    let g = dossier_gratuits(dossier_profil)?;
    let f = g.join(nom);
    let provisoire = g.join(format!("{nom}.provisoire"));
    let octets = serde_json::to_vec_pretty(valeur).map_err(|_| Erreur::Disque("Fichier impossible à écrire.".into()))?;
    {
        use std::io::Write;
        let mut fichier = std::fs::File::create(&provisoire)?;
        fichier.write_all(&octets)?;
        fichier.sync_all()?;
    }
    if let Err(e) = std::fs::rename(&provisoire, &f) {
        let _ = std::fs::remove_file(&provisoire);
        return Err(e.into());
    }
    Ok(())
}

/// Note la tentative (fichier provisoire renommé) ; jamais dans un dossier de profil disparu.
pub fn ecrire_tentative(dossier_profil: &Path, t: &Tentative) -> Resultat<()> {
    ecrire_dans_gratuits(dossier_profil, "epic-confirmation.json", t)
}

/// Pourquoi une confirmation est (ou n'est pas) tentée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Tenter,
    /// Déjà tenté (cliqué) pour cette déconnexion.
    DejaFait,
    /// La dernière visite a moins de 6 h (une horloge reculée compte aussi : écart absolu).
    TropRecent,
    /// Le fichier est illisible : prudence, compté comme fait.
    Illisible,
    /// 0.282.0 : deux échecs de suite ; le clic automatique est coupé jusqu'à une connexion prouvée.
    Coupe,
}

/// La décision (pure, testée).
pub fn decider(lue: Option<Tentative>, maintenant: u64) -> Decision {
    let Some(t) = lue else { return Decision::Illisible };
    if t.echecs >= ECHECS_MAX {
        return Decision::Coupe;
    }
    if t.episode_tente {
        return Decision::DejaFait;
    }
    if t.derniere != 0 && maintenant.abs_diff(t.derniere) < ECART_MIN_S {
        return Decision::TropRecent;
    }
    Decision::Tenter
}

/// La visite datée AVANT d'aller chez Epic (pure) : l'épisode n'est PAS pris (seul le clic le prend), le compteur reste.
pub fn visite_prise(t: Tentative, maintenant: u64) -> Tentative {
    Tentative { derniere: maintenant, ..t }
}

/// Le clic noté juste AVANT d'injecter le script du clic (pure) : l'épisode est pris.
pub fn clic_pris(t: Tentative) -> Tentative {
    Tentative { episode_tente: true, ..t }
}

/// Après une preuve de connexion, l'épisode est rendu et le compteur remis à zéro (pure, testée) : `None` = rien à
/// écrire. La date est gardée (les 6 h comptent toujours) ; un fichier illisible est réécrit propre, daté de MAINTENANT
/// (on ne sait pas quand était la dernière visite : les 6 h repartent, jamais une visite tout de suite).
pub fn apres_preuve(lue: Option<Tentative>, maintenant: u64) -> Option<Tentative> {
    match lue {
        Some(t) if t.episode_tente || t.echecs > 0 || t.muettes > 0 => Some(Tentative { derniere: t.derniere, ..Tentative::default() }),
        Some(_) => None,
        None => Some(Tentative { derniere: maintenant, ..Tentative::default() }),
    }
}

/// Remet l'épisode (et le compteur) à zéro si (et seulement si) la connexion est PROUVÉE ; rend vrai si le fichier a été
/// réécrit.
pub fn remettre_a_zero_si_prouve(dossier_profil: &Path, vu: Option<bool>, noms: &Option<Vec<(String, String)>>, maintenant: u64) -> bool {
    if !preuve_de_connexion(vu, noms) || !fichier_tentative(dossier_profil).exists() {
        return false;
    }
    match apres_preuve(lire_tentative(dossier_profil), maintenant) {
        Some(t) => ecrire_tentative(dossier_profil, &t).is_ok(),
        None => false,
    }
}

/// Ce que la vérification du compte tire des NOMS des cookies (testée) : « confirmable », et l'épisode rendu (vrai si le
/// fichier a été réécrit) sur une connexion PROUVÉE seulement — jamais sur « pas connecté », même avec `EPIC_SSO`
/// présent. C'est aussi ce qui lève la coupure des deux échecs (une connexion faite par la personne).
pub fn apres_verification(dossier_profil: &Path, vu: Option<bool>, noms: &Option<Vec<(String, String)>>, maintenant: u64) -> (bool, bool) {
    (confirmable(vu, noms), remettre_a_zero_si_prouve(dossier_profil, vu, noms, maintenant))
}

// ───────────────────────────── Le relevé de la page ─────────────────────────────

/// Les codes possibles de chaque repère (listes fermées : la même chose que les scripts).
pub const HOTES: [&str; 4] = ["www", "store", "epic", "autre"];
pub const CHEMINS: [&str; 5] = ["id_login", "id_login_switch_account", "id_login_mfa", "id_autre", "autre"];
pub const REPERES_BOUTON: [&str; 4] = ["id", "testid", "submit", "desactive"];
pub const DEFIS: [&str; 8] = ["hcaptcha", "arkose", "cloudflare", "mdp", "code", "email", "talon", "saisie"];
pub const LANGUES: [&str; 3] = ["fr", "en", "autre"];
/// 0.282.0 : la langue du titre reconnu (liste fermée : FR vu chez Seb, EN non vérifié).
pub const TITRES: [&str; 3] = ["fr", "en", "aucun"];
/// 0.282.0 : la balise de la carte (code), et ses repères (présence seulement).
pub const BALISES_CARTE: [&str; 4] = ["button", "a", "role", "aucune"];
pub const REPERES_CARTE: [&str; 5] = ["svg", "img", "id", "testid", "chevron"];
/// Le plus grand nombre compté (boutons « Continuer », cartes, « autre compte » ; les scripts plafonnent aussi).
pub const BOUTONS_MAX: u8 = 9;
/// La borne du titre rendu (au-delà : refusé). Le relevé le plus long (structure pleine comprise) tient dessous (testé).
pub const TITRE_MAX: usize = 2600;
/// 0.284.0 : la structure du conteneur (codes seulement) : les balises et les rôles (listes fermées, les mêmes que
/// epic-releve.js), le nombre de nœuds décrits, le plafond du compte, la profondeur la plus grande.
pub const BALISES_NOEUD: [&str; 17] = ["div", "span", "p", "button", "a", "img", "svg", "li", "ul", "section", "h1", "h2", "h3", "h4", "h5", "h6", "autre"];
pub const ROLES_NOEUD: [&str; 7] = ["button", "link", "listitem", "option", "menuitem", "autre", "-"];
pub const NOEUDS_MAX: usize = 40;
pub const NOEUDS_COMPTES_MAX: u8 = 99;
pub const PROFONDEUR_MAX: u8 = 8;
/// La borne d'un nœud (le plus long en compte 47 : testé).
pub const NOEUD_MAX: usize = 60;

/// Ce que le script a vu (codes et nombres seulement). Les champs de 0.282.0 sont `default` : un fichier de relevé de
/// 0.281.0 se relit encore (le titre, lui, les exige : chaque code est vérifié dans sa liste).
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
    /// Le nombre de boutons visibles « Continuer » (relevé seulement : jamais cliqué en 0.282.0).
    pub b: u8,
    /// Les repères présents sur ces boutons (`REPERES_BOUTON`).
    pub r: Vec<String>,
    /// Les défis présents (`DEFIS`).
    pub d: Vec<String>,
    /// La langue du document (`LANGUES`).
    pub l: String,
    /// La page s'est stabilisée (3 s, 1,5 s de calme, le titre présent ; faux : 25 s écoulées).
    pub s: bool,
    /// Le titre reconnu (`TITRES`).
    #[serde(default)]
    pub t: String,
    /// Le nombre de cartes de compte (plafonné à 9).
    #[serde(default)]
    pub k: u8,
    /// 0.285.0 : le nombre de CLIQUABLES visibles (toute forme) entre le titre et « autre compte », hors « autre compte »
    /// et « gérer » (plafonné à 9) : la carte n'est cliquée que si elle est le seul.
    #[serde(default)]
    pub u: u8,
    /// Le nombre de boutons « Utiliser un autre compte » (plafonné à 9).
    #[serde(default)]
    pub a: u8,
    /// « Gérer les comptes » présent.
    #[serde(default)]
    pub g: bool,
    /// Le conteneur (ancêtre commun du titre et de « autre compte ») trouvé.
    #[serde(default)]
    pub cn: bool,
    /// La balise de la carte (`BALISES_CARTE`).
    #[serde(default)]
    pub ct: String,
    /// Les repères de la carte (`REPERES_CARTE`).
    #[serde(default)]
    pub cr: Vec<String>,
    /// La page se dit visible (une fenêtre cachée l'est sans doute pas : relevé pour comprendre, jamais exigé).
    #[serde(default)]
    pub v: bool,
    /// Le document est complet.
    #[serde(default)]
    pub rs: bool,
    /// 0.284.0 : la STRUCTURE du conteneur entre le titre et « autre compte » (`noeud_valide` : codes seulement, 40 au
    /// plus).
    #[serde(default)]
    pub st: Vec<String>,
    /// 0.284.0 : le nombre de nœuds de cette structure (plafonné à 99 ; au-delà de 40, seuls les 40 premiers sont décrits).
    #[serde(default)]
    pub sn: u8,
}

fn dans(liste: &[&str], v: &str) -> bool {
    liste.contains(&v)
}

fn sans_doublon_dans(liste: &[&str], l: &[String]) -> bool {
    l.len() <= liste.len() && l.iter().all(|v| dans(liste, v)) && l.iter().enumerate().all(|(i, v)| !l[..i].contains(v))
}

/// 0.284.0 : un nœud de la structure est-il EXACTEMENT de la forme attendue (pur, testé) ?
/// « d<1-8>:<balise>,r<rôle>,t<0|1>,p<0|1>,s<0|1>,i<0|1>,e<0-9>,l<0|1>,x<0|1>,n<0|1>,o<0|1> », balise et rôle dans leurs
/// listes fermées. Tout le reste (un texte, une classe, un champ de plus ou de moins) est refusé.
pub fn noeud_valide(s: &str) -> bool {
    if s.len() > NOEUD_MAX {
        return false;
    }
    let Some((d, reste)) = s.split_once(':') else { return false };
    let profondeur_ok = d.strip_prefix('d').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=PROFONDEUR_MAX).contains(&n) && d.len() == 2);
    let champs: Vec<&str> = reste.split(',').collect();
    if !profondeur_ok || champs.len() != 11 || !dans(&BALISES_NOEUD, champs[0]) {
        return false;
    }
    if !champs[1].strip_prefix('r').is_some_and(|r| dans(&ROLES_NOEUD, r)) {
        return false;
    }
    let bit = |c: &str, l: char| c.len() == 2 && c.starts_with(l) && (c.ends_with('0') || c.ends_with('1'));
    let enfants = champs[6].len() == 2 && champs[6].starts_with('e') && champs[6].as_bytes()[1].is_ascii_digit();
    enfants && [(2, 't'), (3, 'p'), (4, 's'), (5, 'i'), (7, 'l'), (8, 'x'), (9, 'n'), (10, 'o')].iter().all(|&(i, l)| bit(champs[i], l))
}

/// 0.284.0 : la structure reçue est-elle saine (pure, testée) : 40 nœuds au plus, chacun valide, et un compte (99 au plus)
/// jamais plus petit que le nombre de nœuds décrits.
pub fn structure_valide(st: &[String], sn: u8) -> bool {
    st.len() <= NOEUDS_MAX && sn <= NOEUDS_COMPTES_MAX && usize::from(sn) >= st.len() && st.iter().all(|n| noeud_valide(n))
}

/// Lit le titre rendu par le relevé (pur, testé) : `None` si ce n'est pas un relevé, s'il dépasse la borne, ou si un
/// seul code sort de sa liste fermée (rien de la page ne passe jamais tel quel).
pub fn lire_titre_releve(titre: &str) -> Option<RelevePage> {
    let json = titre.strip_prefix(PREFIXE_RELEVE)?;
    if json.len() > TITRE_MAX {
        return None;
    }
    let r: RelevePage = serde_json::from_str(json).ok()?;
    let ok = dans(&HOTES, &r.h)
        && dans(&CHEMINS, &r.c)
        && r.b <= BOUTONS_MAX
        && sans_doublon_dans(&REPERES_BOUTON, &r.r)
        && sans_doublon_dans(&DEFIS, &r.d)
        && dans(&LANGUES, &r.l)
        && dans(&TITRES, &r.t)
        && r.k <= BOUTONS_MAX
        && r.u <= BOUTONS_MAX
        && r.a <= BOUTONS_MAX
        && dans(&BALISES_CARTE, &r.ct)
        && sans_doublon_dans(&REPERES_CARTE, &r.cr)
        && structure_valide(&r.st, r.sn);
    ok.then_some(r)
}

/// Ce que le script du clic rend (codes seulement).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetourClic {
    /// `CLICS` : cliqué, refusé (page pas sûre), changé (relevé absent ou signature changée), défi.
    pub k: String,
    /// Les défis vus (`DEFIS`).
    pub d: Vec<String>,
}

/// Les retours possibles du clic (liste fermée).
pub const CLICS: [&str; 4] = ["clique", "refus", "change", "defi"];

/// Lit le titre rendu par le clic (pur, testé) : tout code hors liste, ou un titre trop long, est refusé.
pub fn lire_titre_clic(titre: &str) -> Option<RetourClic> {
    let json = titre.strip_prefix(PREFIXE_CLIC)?;
    if json.len() > 200 {
        return None;
    }
    let r: RetourClic = serde_json::from_str(json).ok()?;
    (dans(&CLICS, &r.k) && sans_doublon_dans(&DEFIS, &r.d)).then_some(r)
}

/// 0.285.0 : ce que le script « Sign in » rend (codes et un nombre seulement).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetourConnexion {
    /// `CONNEXIONS` : cliqué, absent, plusieurs, hôte (pas la boutique), défi.
    pub k: String,
    /// Les défis vus (`DEFIS`).
    pub d: Vec<String>,
    /// Le nombre de « Sign in » visibles (plafonné à 9).
    pub n: u8,
    /// Relecture m1 : où les « Sign in » ont été trouvés (`OU_SIGN_IN` : le document, l'ombre ouverte d'un élément
    /// comme `<egs-navigation>`, les deux, ou aucun).
    pub o: String,
}

/// Les retours possibles du script « Sign in » (liste fermée).
pub const CONNEXIONS: [&str; 5] = ["clique", "absent", "plusieurs", "hote", "defi"];

/// Relecture m1 : les endroits où un « Sign in » peut avoir été trouvé (liste fermée).
pub const OU_SIGN_IN: [&str; 4] = ["doc", "shadow", "mixte", "absent"];

/// Lit le titre rendu par le script « Sign in » (pur, testé) : tout code hors liste, ou un titre trop long, est refusé.
pub fn lire_titre_connexion(titre: &str) -> Option<RetourConnexion> {
    let json = titre.strip_prefix(PREFIXE_CONNEXION)?;
    if json.len() > 200 {
        return None;
    }
    let r: RetourConnexion = serde_json::from_str(json).ok()?;
    (dans(&CONNEXIONS, &r.k) && sans_doublon_dans(&DEFIS, &r.d) && r.n <= BOUTONS_MAX && dans(&OU_SIGN_IN, &r.o)).then_some(r)
}

/// 0.285.0 : la fenêtre est sur la BOUTIQUE (pure, testée) : `https`, hôte `store.epicgames.com` en égalité stricte,
/// quel que soit le chemin (préfixe de langue compris). Le seul endroit où « Sign in » peut être cliqué.
pub fn adresse_boutique(u: &tauri::Url) -> bool {
    u.scheme() == "https" && u.host_str() == Some(HOTE_BOUTIQUE)
}

/// Les raisons de ne PAS cliquer (liste fermée, pour le journal et le fichier du relevé).
pub const PAS_DE_CLIC: [&str; 18] = [
    "hote",
    "chemin",
    "prefixe",
    "defi",
    "continuer",
    "titre",
    "langue",
    "instable",
    "autre_compte",
    "conteneur",
    "sans_carte",
    "plusieurs_comptes",
    "signature",
    "adresse",
    "page_changee",
    "sans_gerer",
    "plusieurs_cliquables",
    "structure",
];

/// 0.285.0 : la structure relevée confirme-t-elle la carte (pure, testée) ? Revérification par le cœur, sur des codes
/// déjà validés : la structure est COMPLÈTE (tous les nœuds décrits), elle porte exactement UN nœud cliquable (balise
/// bouton ou lien, rôle bouton ou lien, tabindex ≥ 0 ou gestionnaire écrit en attribut ; un lien sans adresse compte :
/// le doute refuse), et ce nœud a la forme relevée chez Seb le 29/12 : 3 enfants, une image ou un svg dedans.
pub fn structure_de_la_carte(st: &[String], sn: u8) -> bool {
    if !structure_valide(st, sn) || usize::from(sn) != st.len() {
        return false;
    }
    let champs = |n: &str| -> Vec<String> { n.split_once(':').map(|(_, r)| r.split(',').map(str::to_string).collect()).unwrap_or_default() };
    let cliquables: Vec<Vec<String>> = st
        .iter()
        .map(|n| champs(n))
        .filter(|c| c.len() == 11 && (["button", "a"].contains(&c[0].as_str()) || ["rbutton", "rlink"].contains(&c[1].as_str()) || c[2] == "t1" || c[10] == "o1"))
        .collect();
    cliquables.len() == 1 && cliquables[0][6] == "e3" && (cliquables[0][4] == "s1" || cliquables[0][5] == "i1")
}

/// La décision de cliquer (pure, testée), sur la page EXACTE vue chez Seb : hôte www, chemin `/id/login` (ou, 0.284.0,
/// `/id/login/switch-account` : la même page vue chez Seb le 27/12 au soir, mêmes gardes) sans préfixe de langue, aucun
/// défi, aucun « Continuer », le titre de la liste fermée dans la langue du document, une page stable et complète, un seul
/// « autre compte », « Gérer les comptes » reconnu (0.284.0, relecture I1 d), le conteneur, exactement UNE carte (deux
/// comptes retenus : Frogtend ne choisit pas), 0.285.0 : la carte SEUL cliquable de la zone (`u`), un bouton ou un rôle
/// bouton avec son chevron (`chevron`), et la structure relevée qui le confirme (`structure_de_la_carte`). `Err` : la
/// raison (`PAS_DE_CLIC`).
pub fn cliquable(r: &RelevePage) -> Result<(), &'static str> {
    if r.h != "www" {
        return Err("hote");
    }
    if r.c != "id_login" && r.c != "id_login_switch_account" {
        return Err("chemin");
    }
    if r.pl {
        return Err("prefixe");
    }
    if !r.d.is_empty() {
        return Err("defi");
    }
    // Relecture B1 : un bouton « Continuer » visible, et la page n'est pas celle vue chez Seb (jamais cliqué).
    if r.b != 0 {
        return Err("continuer");
    }
    if r.t != "fr" && r.t != "en" {
        return Err("titre");
    }
    if r.t != r.l {
        return Err("langue");
    }
    if !r.s || !r.rs {
        return Err("instable");
    }
    if r.a != 1 {
        return Err("autre_compte");
    }
    // Relecture I1 d : « Gérer les comptes » reconnu, comme chez Seb (un « Gérer vos comptes » à icône ne passe pas).
    if !r.g {
        return Err("sans_gerer");
    }
    if !r.cn {
        return Err("conteneur");
    }
    if r.k == 0 {
        return Err("sans_carte");
    }
    if r.k != 1 {
        return Err("plusieurs_comptes");
    }
    // 0.285.0 (unicité) : la carte est le SEUL cliquable entre le titre et « autre compte ».
    if r.u != 1 {
        return Err("plusieurs_cliquables");
    }
    // 0.285.0 : un bouton ou un rôle bouton (jamais un lien), avec son chevron au dernier enfant (image ou svg).
    if !dans(&["button", "role"], &r.ct) || !r.cr.iter().any(|c| c == "chevron") {
        return Err("signature");
    }
    if !structure_de_la_carte(&r.st, r.sn) {
        return Err("structure");
    }
    Ok(())
}

/// La pause naturelle avant le clic : entre 2,5 et 4,5 s (bornes incluses), attendue par tranches de 250 ms.
pub const DELAI_MIN_MS: u64 = 2500;
pub const DELAI_MAX_MS: u64 = 4500;
pub const TRANCHE_MS: u64 = 250;

/// La pause tirée d'un nombre au hasard (pure, testée), dans [2 500 ; 4 500] ms.
pub fn delai_humain_ms(alea: u64) -> u64 {
    DELAI_MIN_MS + alea % (DELAI_MAX_MS - DELAI_MIN_MS + 1)
}

/// Le nombre de tranches de 250 ms d'une pause (pure, testée ; arrondi au-dessus).
pub fn tranches(ms: u64) -> u32 {
    u32::try_from(ms.div_ceil(TRANCHE_MS)).unwrap_or(u32::MAX)
}

/// L'adresse où le clic est permis (pure, testée) : `https`, hôte `www.epicgames.com` exact, chemin `/id/login` ou
/// (0.284.0) `/id/login/switch-account` exact.
pub fn adresse_de_clic(u: &tauri::Url) -> bool {
    u.scheme() == "https" && u.host_str() == Some("www.epicgames.com") && (u.path() == "/id/login" || u.path() == "/id/login/switch-account")
}

/// Une navigation permise dans la fenêtre de la confirmation (pure, testée) : `https` sur epicgames.com ou un de ses
/// sous-domaines (suffixe exact), ou `about:blank`. Tout le reste est refusé.
pub fn navigation_permise(u: &tauri::Url) -> bool {
    if u.as_str() == "about:blank" {
        return true;
    }
    page_epic(u)
}

/// Une page d'Epic (pure, testée) : `https` sur epicgames.com ou un de ses sous-domaines. Seule une page d'Epic reçoit
/// un script, et seul son titre est cru.
pub fn page_epic(u: &tauri::Url) -> bool {
    u.scheme() == "https" && u.host_str().is_some_and(domaine_epic)
}

/// L'attente la plus longue du relevé (le script rend au plus 25 s après chaque chargement).
pub const ATTENTE_MAX_S: u64 = 45;
/// L'attente la plus longue après le clic (la boutique, ou un défi).
pub const APRES_CLIC_MAX_S: u64 = 30;
/// 0.285.0 : l'attente la plus longue après le clic « Sign in » (la boutique de nouveau, ou un défi).
pub const APRES_CONNEXION_MAX_S: u64 = 30;
/// Le plafond de la tentative entière (relevé, pause, clic, preuve ; 0.285.0 : pause et « Sign in » compris).
pub const TENTATIVE_MAX_S: u64 = 120;

/// La phase de la fenêtre de la confirmation, gardée par le cœur (jamais décidée par la page).
pub const PHASE_AVANT: u8 = 0;
pub const PHASE_APRES: u8 = 1;
/// 0.285.0 : après le clic « Sign in » (mêmes scripts au chargement qu'après le clic sur la carte).
pub const PHASE_CONNEXION: u8 = 2;

/// Le script qu'une page reçoit à son chargement (liste fermée) : JAMAIS celui du clic (le cœur l'injecte lui-même, une
/// fois).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Injection {
    Releve,
    Verification,
}

const HOTE_BOUTIQUE: &str = "store.epicgames.com";

/// Le script injecté au chargement d'une page (pur, testé) : rien hors d'Epic ; avant le clic, le relevé ; après le clic,
/// la vérification « connecté » sur la boutique seulement, et le relevé ailleurs chez Epic (ses défis comptent).
pub fn script_a_injecter(phase: u8, url: Option<&tauri::Url>) -> Option<Injection> {
    let u = url.filter(|u| page_epic(u))?;
    if (phase == PHASE_APRES || phase == PHASE_CONNEXION) && u.host_str() == Some(HOTE_BOUTIQUE) {
        return Some(Injection::Verification);
    }
    Some(Injection::Releve)
}

/// Ce qu'un titre de la fenêtre de la confirmation dit (liste fermée).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TitreConfirmation {
    Releve(RelevePage),
    Clic(RetourClic),
    /// La boutique (après le clic) : connecté ou pas.
    Boutique(bool),
    /// 0.285.0 : le retour du script « Sign in ».
    Connexion(RetourConnexion),
}

/// Le titre n'est cru QUE sur une page d'Epic, et « connecté » que sur la boutique après le clic (pur, testé).
pub fn titre_de_la_confirmation(url: Option<&tauri::Url>, titre: &str, phase: u8) -> Option<TitreConfirmation> {
    let u = url.filter(|u| page_epic(u))?;
    if let Some(r) = lire_titre_releve(titre) {
        return Some(TitreConfirmation::Releve(r));
    }
    if let Some(c) = lire_titre_clic(titre) {
        return Some(TitreConfirmation::Clic(c));
    }
    if let Some(c) = lire_titre_connexion(titre) {
        return Some(TitreConfirmation::Connexion(c));
    }
    if (phase == PHASE_APRES || phase == PHASE_CONNEXION) && u.host_str() == Some(HOTE_BOUTIQUE) {
        return crate::gratuits::lire_titre(titre).as_ref().and_then(crate::gratuits::compte_epic_vu).map(TitreConfirmation::Boutique);
    }
    None
}

/// L'issue d'une confirmation (liste fermée).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Issue {
    /// Le script a rendu un relevé (étape intermédiaire ; gardé dans le bilan).
    Releve(RelevePage),
    /// Pas de navigateur pour ce profil (rien n'est ouvert : la fenêtre le CRÉERAIT).
    PasDeNavigateur,
    /// Non tenté : déjà fait, trop récent, fichier illisible, clic coupé.
    NonTente(Decision),
    /// La visite (ou le clic) n'a pas pu être noté : rien n'est fait de plus.
    NonNote,
    /// La fenêtre ne s'est pas ouverte.
    FenetreImpossible,
    /// Une navigation hors d'Epic a été refusée : arrêt.
    HorsEpic,
    /// La personne a ouvert sa fenêtre d'Epic (ou « Me reconnecter ») : elle gagne.
    FenetreDeLaPersonne,
    /// La fenêtre a été fermée par Frogtend (changement de profil) avant la fin.
    Fermee,
    /// Rien de la page en 45 s.
    Muette,
    /// Avant toute visite : les cookies du navigateur du profil sont illisibles (Epic n'est pas contacté).
    CookiesIllisibles,
    /// Avant toute visite : « Se souvenir de moi » (`EPIC_SSO_RM`) est absent.
    SansSouvenir,
    /// Avant toute visite : la connexion est là (`EPIC_SSO` et `EPIC_BEARER_TOKEN`) : rien à confirmer.
    DejaConnecte,
    /// 0.282.0 : avant toute visite, un seul des deux cookies de connexion est là (la preuve serait impossible).
    ConnexionPartielle,
    /// La personne s'est mise à jouer (partie, Taodbox, plein écran…) : arrêt.
    Occupe(Occupation),
    /// Le profil ouvert n'est plus celui de la confirmation (changé, fermé ou supprimé) : arrêt.
    AutreProfil,
    /// 0.282.0 : la page n'est pas celle qu'il faut, ou elle a changé : PAS de clic (`PAS_DE_CLIC`).
    PasDeClic(&'static str),
    /// 0.282.0 : le script du clic a refusé dans la page (`refus` ou `change`) : aucun clic n'a eu lieu.
    ClicRefuse(String),
    /// 0.282.0 : clic fait, un défi est apparu (mot de passe, captcha, code) : fermeture, jamais un second clic.
    DefiApresClic(Vec<String>),
    /// 0.282.0 : clic fait, PAS de preuve (la boutique : connecté, pas connecté, ou muette ; les cookies apparus).
    SansPreuve { vu: Option<bool>, apparus: Vec<String> },
    /// 0.282.0 : clic fait, connexion PROUVÉE (les deux cookies apparus ET la boutique « connecté »).
    Confirme,
    /// Relecture L2 : clic fait, puis une navigation hors d'Epic refusée (sans les deux cookies apparus).
    HorsEpicApresClic,
    /// Relecture l1 : clic fait, puis la personne, la partie, le profil ou la fenêtre fermée ont arrêté l'attente (code
    /// fermé : `fenetre_de_la_personne`, `occupe`, `autre_profil`, `fermee`). Jamais compté ; l'épisode reste pris.
    InterrompuApresClic(&'static str),
    /// Relecture l5 : le script du clic n'a pas pu être injecté (aucun clic sûr ; l'épisode reste pris).
    ClicNonInjecte,
    /// 0.285.0 (Seb 29/12) : clic sur la carte fait, la boutique a dit « pas connecté » (sans les deux cookies apparus) :
    /// l'étape « Sign in » (au plus un clic). `boutons` : les « Sign in » vus (plafonné à 9) ; `ou` : où (`OU_SIGN_IN`,
    /// « - » si le script n'a rien dit) ; `clic` : le script a cliqué (`Some(true)`), n'a pas cliqué ou n'a pas été
    /// injecté (`Some(false)`), ou n'a rien rendu (`None`) ; `issue` : `ISSUES_CONNEXION` ; `defis` : les défis vus.
    ApresConnexion { boutons: u8, ou: &'static str, clic: Option<bool>, issue: &'static str, defis: Vec<String> },
    /// Relecture I2 : clic sur la carte fait, les DEUX cookies apparus mais la boutique a dit « pas connecté » : AUCUN
    /// « Sign in », une revérification courte de la boutique (`REVERIFICATIONS`).
    Reverifiee(&'static str),
}

/// Relecture I2 : les issues de la revérification (liste fermée). `fait` : la boutique « connecté » ET les deux cookies
/// apparus ; `pas_connecte` : toujours pas ; `sans_preuve` : « connecté » sans la preuve des cookies ; `muette` : rien à
/// temps ; `hors_epic` : navigation hors d'Epic refusée ; `autre_page` : une autre page d'Epic ; `non_rechargee` : la
/// boutique n'a pas pu être rechargée (la page n'y était plus).
pub const REVERIFICATIONS: [&str; 7] = ["fait", "pas_connecte", "sans_preuve", "muette", "hors_epic", "autre_page", "non_rechargee"];

/// Relecture m6 : ce que l'étape d'après la carte a fait de « Sign in » (liste fermée, pour le fichier du relevé) :
/// rien (« » : pas d'étape), cliqué, pas cliqué, inconnu (injecté sans retour), revérification sans clic.
pub const SIGN_IN: [&str; 5] = ["", "clique", "non_clique", "inconnu", "reverification"];

/// 0.285.0 : les issues de l'étape « Sign in » (liste fermée). `fait` : connexion PROUVÉE après le clic (la boutique
/// « connecté » ET les deux cookies apparus) ; `defi` : un défi (aucune saisie) ; `retour_carte` : de nouveau la page
/// « Ravis de vous retrouver » (JAMAIS un second clic sur la carte) ; `pas_connecte` : la boutique, toujours pas
/// connecté ; `sans_preuve` : la boutique « connecté » sans les deux cookies apparus ; `muette` : rien de sûr à temps ;
/// `hors_epic` : navigation hors d'Epic refusée ; `absent`, `plusieurs`, `hote` : pas de clic (aucun ou plusieurs
/// « Sign in », pas la boutique) ; `non_injecte` : le script n'a pas pu partir ; `page_changee`, `adresse` : la page a
/// changé pendant la pause (pas de clic).
pub const ISSUES_CONNEXION: [&str; 13] = [
    "fait",
    "defi",
    "retour_carte",
    "pas_connecte",
    "sans_preuve",
    "muette",
    "hors_epic",
    "absent",
    "plusieurs",
    "hote",
    "non_injecte",
    "page_changee",
    "adresse",
];

/// Les deux cookies de connexion sont-ils APPARUS (pur) ?
fn deux_apparus(apparus: &[String]) -> bool {
    [COOKIE_EPIC_SESSION, COOKIE_EPIC_JETON].iter().all(|n| apparus.iter().any(|a| a == n))
}

/// Relecture l1 : une interruption APRÈS le clic (pure, testée) devient `InterrompuApresClic` (code fermé).
pub fn interrompu_apres_clic(i: &Issue) -> Issue {
    Issue::InterrompuApresClic(match i {
        Issue::FenetreDeLaPersonne => "fenetre_de_la_personne",
        Issue::AutreProfil => "autre_profil",
        Issue::Occupe(_) => "occupe",
        _ => "fermee",
    })
}

/// Ce que l'interface reçoit (liste fermée, la même que `ISSUES_CONFIRMATION_EPIC` de gratuits.svelte.ts, testée).
pub const ISSUES_INTERFACE: [&str; 15] = [
    "confirme",
    "fait_apres_connexion",
    "defi",
    "page_inconnue",
    "plusieurs_comptes",
    "delai",
    "reporte",
    "non_tente",
    "coupe",
    "interrompu",
    "a_verifier",
    "sans_souvenir",
    "deja_connecte",
    "pas_reconnecte",
    "pas_reconnecte_sign_in",
];

impl Issue {
    /// Le code (liste fermée), pour le fichier du relevé.
    pub fn code(&self) -> &'static str {
        match self {
            Issue::Releve(_) => "releve",
            Issue::PasDeNavigateur => "pas_de_navigateur",
            Issue::NonTente(Decision::DejaFait) => "deja_fait",
            Issue::NonTente(Decision::TropRecent) => "trop_recent",
            Issue::NonTente(Decision::Illisible) => "fichier_illisible",
            Issue::NonTente(Decision::Coupe) => "coupe",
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
            Issue::ConnexionPartielle => "connexion_partielle",
            Issue::Occupe(_) => "occupe",
            Issue::AutreProfil => "autre_profil",
            Issue::PasDeClic(_) => "pas_de_clic",
            Issue::ClicRefuse(_) => "clic_refuse",
            Issue::DefiApresClic(_) => "defi_apres_clic",
            Issue::SansPreuve { .. } => "sans_preuve",
            Issue::Confirme => "confirme",
            Issue::HorsEpicApresClic => "hors_epic_apres_clic",
            Issue::InterrompuApresClic(_) => "interrompu_apres_clic",
            Issue::ClicNonInjecte => "clic_non_injecte",
            Issue::ApresConnexion { .. } => "apres_connexion",
            Issue::Reverifiee(_) => "reverifiee",
        }
    }

    /// 0.285.0 : une RÉUSSITE prouvée (pure) : la carte seule, ou la carte puis « Sign in ».
    pub fn reussie(&self) -> bool {
        matches!(self, Issue::Confirme | Issue::ApresConnexion { issue: "fait", .. } | Issue::Reverifiee("fait"))
    }

    /// La précision de l'issue (codes seulement) : la raison du « pas de clic », le refus de la page, les défis, ce que la
    /// boutique a dit.
    pub fn cause(&self) -> String {
        match self {
            Issue::PasDeClic(c) => (*c).to_string(),
            Issue::ClicRefuse(k) if dans(&CLICS, k) => k.clone(),
            Issue::DefiApresClic(d) => liste(d),
            Issue::SansPreuve { vu: Some(true), .. } => "connecte".into(),
            Issue::SansPreuve { vu: Some(false), .. } => "pas_connecte".into(),
            Issue::SansPreuve { vu: None, .. } => "muette".into(),
            Issue::HorsEpicApresClic => "hors_epic".into(),
            Issue::InterrompuApresClic(c) => (*c).to_string(),
            Issue::ApresConnexion { issue: "defi", defis, .. } => format!("connexion_defi,{}", liste(defis)),
            Issue::ApresConnexion { issue, .. } => format!("connexion_{issue}"),
            Issue::Reverifiee(r) => format!("reverification_{r}"),
            _ => String::new(),
        }
    }

    /// Ce que l'interface reçoit (pur, testé ; liste fermée `ISSUES_INTERFACE`) :
    /// - `confirme` : connexion prouvée (aucun message, une ligne discrète) ;
    /// - `defi`, `page_inconnue`, `plusieurs_comptes`, `delai` : un échec (un message au bureau) ;
    /// - `reporte` : la personne joue, ouvre sa fenêtre, ou le profil change (aucun message, réessai) ;
    /// - `non_tente` : rien à faire maintenant (déjà fait, trop récent, sans « Se souvenir de moi »…) ;
    /// - `coupe` : deux échecs de suite (le clic automatique attend une connexion faite par la personne) ;
    /// - `interrompu` : une interruption APRÈS le clic (l'interface la traite comme `non_tente`) ;
    /// - `a_verifier` : les deux cookies sont apparus mais la boutique s'est tue (jamais un échec : l'interface relance la
    ///   vérification avant de dire quoi que ce soit) ;
    /// - `sans_souvenir` : « Se souvenir de moi » absent (Epic demandera le mot de passe) ; `deja_connecte` : connecté ;
    /// - relecture : `pas_reconnecte` / `pas_reconnecte_sign_in` : la boutique ne t'a pas reconnecté après la carte (sans,
    ///   ou après, le clic « Sign in ») ; jamais « délai » ; l'interface revérifie avant de le dire.
    pub fn pour_interface(&self) -> &'static str {
        match self {
            Issue::Confirme => "confirme",
            // 0.285.0 : la carte puis « Sign in » : réussite prouvée, dite à part ; relecture I3 : la boutique « connecté »
            // avant tout clic « Sign in » (ou la revérification, I2) : la carte seule a suffi.
            Issue::ApresConnexion { issue: "fait", clic: Some(true), .. } => "fait_apres_connexion",
            Issue::ApresConnexion { issue: "fait", .. } | Issue::Reverifiee("fait") => "confirme",
            Issue::DefiApresClic(_) | Issue::PasDeClic("defi") | Issue::ApresConnexion { issue: "defi", .. } => "defi",
            // 0.285.0 (constat de Seb du 28/12) : la boutique atteinte mais PAS connecté, avec ou sans « Sign in » : jamais
            // une réussite. Relecture : une cause à part (jamais « délai »), « Sign in » cliqué ou non ; l'interface
            // revérifie la connexion avant de le dire.
            Issue::ApresConnexion { issue: "pas_connecte" | "retour_carte" | "absent" | "plusieurs" | "hote", clic: Some(true), .. } => "pas_reconnecte_sign_in",
            Issue::ApresConnexion { issue: "pas_connecte" | "retour_carte" | "absent" | "plusieurs" | "hote", .. } => "pas_reconnecte",
            Issue::SansPreuve { vu: Some(false), apparus } if !deux_apparus(apparus) => "pas_reconnecte",
            Issue::ApresConnexion { .. } | Issue::Reverifiee(_) | Issue::SansPreuve { vu: Some(false), .. } => "a_verifier",
            Issue::PasDeClic("plusieurs_comptes") => "plusieurs_comptes",
            Issue::SansPreuve { vu: None, apparus } if deux_apparus(apparus) => "a_verifier",
            Issue::PasDeClic("instable") | Issue::Muette | Issue::SansPreuve { .. } => "delai",
            Issue::PasDeClic(_) | Issue::ClicRefuse(_) | Issue::HorsEpic | Issue::HorsEpicApresClic => "page_inconnue",
            Issue::Occupe(_) | Issue::FenetreDeLaPersonne | Issue::AutreProfil | Issue::Fermee => "reporte",
            Issue::NonTente(Decision::Coupe) => "coupe",
            Issue::InterrompuApresClic(_) => "interrompu",
            Issue::SansSouvenir => "sans_souvenir",
            Issue::DejaConnecte => "deja_connecte",
            Issue::Releve(_)
            | Issue::PasDeNavigateur
            | Issue::NonTente(_)
            | Issue::NonNote
            | Issue::FenetreImpossible
            | Issue::ClicNonInjecte
            | Issue::CookiesIllisibles
            | Issue::ConnexionPartielle => "non_tente",
        }
    }

    /// Un échec compté pour la règle des deux (pur, testé) : défi, page inconnue, plusieurs comptes, et, après le clic,
    /// l'absence de preuve (délai compris). Un « délai » AVANT le clic (page muette ou instable) ne compte pas.
    pub fn echec_compte(&self) -> bool {
        matches!(self.pour_interface(), "defi" | "page_inconnue" | "plusieurs_comptes")
            || (matches!(self, Issue::SansPreuve { .. }) && self.pour_interface() == "delai")
            // 0.285.0 : la boutique a dit « pas connecté » : un échec compté, même rendu « à vérifier ».
            || matches!(self, Issue::SansPreuve { vu: Some(false), .. })
            || (matches!(self, Issue::ApresConnexion { .. }) && !self.reussie())
            // Relecture I2 : la revérification sans la preuve (sauf la boutique muette, comme `SansPreuve` muette).
            || (matches!(self, Issue::Reverifiee(_)) && !self.reussie() && *self != Issue::Reverifiee("muette"))
    }

    /// Une visite a eu lieu (la visite est datée, une page d'Epic a été demandée) : son issue va dans le fichier du
    /// relevé. Sans visite (rien de noté), ou pour un autre profil (jamais écrit chez lui) : non.
    pub fn ecrit_un_releve(&self) -> bool {
        !matches!(
            self,
            Issue::PasDeNavigateur
                | Issue::NonTente(_)
                | Issue::NonNote
                | Issue::CookiesIllisibles
                | Issue::SansSouvenir
                | Issue::DejaConnecte
                | Issue::ConnexionPartielle
                | Issue::AutreProfil
                | Issue::InterrompuApresClic("autre_profil")
        )
    }
}

/// Après la confirmation, la tentative (pure, testée) : connexion prouvée → épisode rendu, compteurs à zéro ; échec
/// compté → un échec de plus (plafonné à 9) ; relecture I4 : un défi vu AVANT le clic prend aussi l'épisode (pas de
/// nouvelle visite avant une connexion) ; relecture I5 : une page muette ou instable avant le clic compte une muette, et
/// la deuxième prend l'épisode (jamais un échec de la règle des deux) ; sinon rien à écrire.
pub fn tentative_apres(t: Tentative, issue: &Issue) -> Option<Tentative> {
    if issue.reussie() {
        return Some(Tentative { derniere: t.derniere, ..Tentative::default() });
    }
    if issue.echec_compte() {
        let episode_tente = t.episode_tente || *issue == Issue::PasDeClic("defi");
        return Some(Tentative { echecs: t.echecs.saturating_add(1).min(9), episode_tente, ..t });
    }
    if matches!(issue, Issue::Muette | Issue::PasDeClic("instable")) {
        let muettes = t.muettes.saturating_add(1).min(9);
        return Some(Tentative { muettes, episode_tente: t.episode_tente || muettes >= 2, ..t });
    }
    None
}

/// Écrit la tentative après la confirmation (testée) ; un fichier illisible n'est jamais réécrit ici (il reste « fait »).
pub fn noter_apres(dossier_profil: &Path, issue: &Issue) -> bool {
    let Some(t) = lire_tentative(dossier_profil) else { return false };
    match tentative_apres(t, issue) {
        Some(n) => ecrire_tentative(dossier_profil, &n).is_ok(),
        None => false,
    }
}

// ───────────────────────────── Avant la visite, et pendant ─────────────────────────────

/// Le cookie du jeton de la connexion d'Epic (avec `EPIC_SSO`, le compte est déjà connecté : rien à confirmer).
pub const COOKIE_EPIC_JETON: &str = "EPIC_BEARER_TOKEN";

fn present(l: &[(String, String)], nom: &str) -> bool {
    l.iter().any(|(n, d)| n == nom && domaine_epic(d))
}

/// Le cœur décide LUI-MÊME, sur les seuls NOMS des cookies lus avant toute visite (pur, testé), si Epic peut être
/// contacté : illisible → non ; sans « Se souvenir de moi » → non ; déjà connecté (`EPIC_SSO` ET `EPIC_BEARER_TOKEN`)
/// → non ; un seul des deux → non (`ConnexionPartielle` : sinon la preuve « apparus » serait impossible). `None` : la
/// visite peut avoir lieu.
pub fn avant_visite(noms: &Option<Vec<(String, String)>>) -> Option<Issue> {
    let Some(l) = noms else { return Some(Issue::CookiesIllisibles) };
    if se_souvenir_epic(l) != SeSouvenirEpic::Present {
        return Some(Issue::SansSouvenir);
    }
    match (present(l, COOKIE_EPIC_SESSION), present(l, COOKIE_EPIC_JETON)) {
        (true, true) => Some(Issue::DejaConnecte),
        (false, false) => None,
        _ => Some(Issue::ConnexionPartielle),
    }
}

/// Les cookies de connexion PRÉSENTS (liste fermée, par leur nom ; pur, testé) : avant la visite, et après le clic.
pub fn connexion_avant(noms: &Option<Vec<(String, String)>>) -> Vec<String> {
    let Some(l) = noms else { return Vec::new() };
    [COOKIE_EPIC_SESSION, COOKIE_EPIC_JETON].iter().filter(|n| present(l, n)).map(|n| n.to_string()).collect()
}

/// La preuve d'une confirmation (pure, testée) : la boutique dit « connecté » ET `EPIC_SSO` et `EPIC_BEARER_TOKEN` sont
/// APPARUS (absents avant la visite, présents après le clic). Un seul critère ne prouve rien.
pub fn preuve_confirmation(avant: &[String], apres: &Option<Vec<(String, String)>>, vu: Option<bool>) -> bool {
    let presents = connexion_avant(apres);
    vu == Some(true) && [COOKIE_EPIC_SESSION, COOKIE_EPIC_JETON].iter().all(|n| presents.iter().any(|p| p == n) && !avant.iter().any(|a| a == n))
}

/// Ce qui interrompt une attente (relevé, vérification, pause) : un autre profil, ou la personne qui joue.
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

/// La visite datée AVANT d'aller chez Epic (testée) : une écriture impossible (ou un fichier devenu illisible) →
/// `NonNote`, et Epic n'est jamais contacté. L'épisode n'est pas pris : seul le clic le prend.
pub fn noter_visite(dossier_profil: &Path, maintenant: u64) -> Result<(), Issue> {
    let t = lire_tentative(dossier_profil).ok_or(Issue::NonNote)?;
    ecrire_tentative(dossier_profil, &visite_prise(t, maintenant)).map_err(|_| Issue::NonNote)
}

/// Le clic noté AVANT d'injecter son script (testée) : impossible → `NonNote`, et rien n'est injecté (un plantage juste
/// après compte comme fait : jamais deux clics pour une déconnexion).
pub fn noter_clic(dossier_profil: &Path) -> Result<(), Issue> {
    let t = lire_tentative(dossier_profil).ok_or(Issue::NonNote)?;
    ecrire_tentative(dossier_profil, &clic_pris(t)).map_err(|_| Issue::NonNote)
}

/// Ce qui précède la visite (testé), la fenêtre cachée ouverte sur `about:blank`. Dans l'ordre : la décision sur les
/// noms des cookies, la fenêtre fermée par Frogtend, la fenêtre de la personne, la partie ou le profil ; un seul de ces
/// arrêts → `Err`, RIEN n'est noté (ni la visite, ni l'épisode) et aucun relevé ne s'écrit. Sinon la visite est datée
/// (`NonNote` si impossible) et on rend les cookies de connexion présents avant (vide : les deux sont exigés absents).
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
    noter_visite(dossier_profil, maintenant)?;
    Ok(connexion_avant(noms))
}

/// Une navigation de la fenêtre de la confirmation (testée) : permise seulement chez Epic (ou `about:blank`) ; refusée,
/// elle lève le drapeau « hors d'Epic » (la confirmation s'arrête).
pub fn naviguer(u: &tauri::Url, hors_epic: &std::sync::atomic::AtomicBool) -> bool {
    let ok = navigation_permise(u);
    if !ok {
        hors_epic.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    ok
}

/// Ce que les attentes de la confirmation regardent à chaque tour (un faux dans les tests, la vraie fenêtre dans
/// `commandes.rs`).
pub(crate) trait SuiviReleve {
    /// Le relevé rendu par la page, s'il est arrivé (un NOUVEAU relevé après la décision : la page a changé).
    fn releve(&mut self) -> Option<RelevePage>;
    /// Le retour du script du clic, s'il est arrivé.
    fn clic(&mut self) -> Option<RetourClic>;
    /// La boutique (après le clic) a dit connecté (vrai) ou pas (faux).
    fn boutique(&mut self) -> Option<bool>;
    /// Une navigation hors d'Epic a été refusée.
    fn hors_epic(&self) -> bool;
    /// La fenêtre d'Epic de la personne (connexion, obtention) est ouverte, ou « Me reconnecter » tourne.
    fn fenetre_de_la_personne(&self) -> bool;
    /// Le profil, et la garde « occupé », relus maintenant.
    async fn interruption(&self) -> Option<Interruption>;
    /// La fenêtre de la confirmation n'existe plus.
    fn fermee(&self) -> bool;
    /// La page est toujours à l'adresse du clic (`adresse_de_clic`).
    fn adresse_de_clic(&self) -> bool;
    /// L'échéance de l'attente en cours est passée.
    fn ecoulee(&self) -> bool;
    /// Une nouvelle échéance, dans `secondes` (jamais au-delà du plafond de la tentative).
    fn echeance(&mut self, secondes: u64);
    /// Une tranche de 250 ms.
    async fn attendre(&mut self);
    /// 0.285.0 : le retour du script « Sign in », s'il est arrivé.
    fn connexion(&mut self) -> Option<RetourConnexion>;
    /// 0.285.0 : la page est sur la boutique (`adresse_boutique`).
    fn adresse_boutique(&self) -> bool;
    /// 0.285.0 : passe en phase « connexion » puis injecte UNE fois le script « Sign in » ; faux s'il n'a pas pu partir.
    fn injecter_connexion(&mut self) -> bool;
    /// 0.285.0 : les noms (et domaines) des cookies d'Epic relus maintenant (jamais une valeur).
    async fn noms_cookies(&self) -> Option<Vec<(String, String)>>;
    /// Relecture I2 : recharge la boutique (la même adresse, seulement si la page y est encore) ; faux sinon.
    fn recharger_boutique(&mut self) -> bool;
}

/// 0.285.0 : ce qu'une pause précède (le clic sur la carte, ou le clic « Sign in ») : l'adresse exigée diffère.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cible {
    Carte,
    Connexion,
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

/// Les arrêts relus avant le clic (testés) : la personne (sa fenêtre, « Me reconnecter »), le profil et la partie, la
/// fenêtre fermée, une navigation hors d'Epic, un NOUVEAU relevé (un autre document), l'adresse.
pub(crate) async fn arrets_avant_clic<S: SuiviReleve>(s: &mut S, cible: Cible) -> Result<(), Issue> {
    if s.fenetre_de_la_personne() {
        return Err(Issue::FenetreDeLaPersonne);
    }
    if let Some(i) = s.interruption().await {
        return Err(i.into());
    }
    if s.fermee() {
        return Err(Issue::Fermee);
    }
    if s.hors_epic() {
        return Err(Issue::HorsEpic);
    }
    if s.releve().is_some() {
        return Err(Issue::PasDeClic("page_changee"));
    }
    let adresse = match cible {
        Cible::Carte => s.adresse_de_clic(),
        Cible::Connexion => s.adresse_boutique(),
    };
    if !adresse {
        // Relecture l3 : la fenêtre fermée (ou celle de la personne ouverte) entre deux lectures n'est pas une page
        // inconnue : relues avant de conclure.
        if s.fenetre_de_la_personne() {
            return Err(Issue::FenetreDeLaPersonne);
        }
        if s.fermee() {
            return Err(Issue::Fermee);
        }
        return Err(Issue::PasDeClic("adresse"));
    }
    Ok(())
}

/// La pause naturelle avant le clic (testée) : `n` tranches de 250 ms, les arrêts relus AVANT chaque tranche, puis une
/// dernière fois juste avant le clic (la fenêtre de la personne qui s'ouvre gagne tout de suite).
pub(crate) async fn attendre_le_delai<S: SuiviReleve>(s: &mut S, n: u32, cible: Cible) -> Result<(), Issue> {
    for _ in 0..n {
        arrets_avant_clic(s, cible).await?;
        s.attendre().await;
    }
    arrets_avant_clic(s, cible).await
}

/// Ce que l'attente après le clic a vu (liste fermée).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ApresClic {
    /// Un défi (le script du clic, ou le relevé d'une nouvelle page d'Epic) : fermeture tout de suite.
    Defi(Vec<String>),
    /// Le script du clic a refusé dans la page (`refus`, `change`) : aucun clic n'a eu lieu.
    Refuse(String),
    /// La boutique a parlé : connecté (vrai) ou pas (faux).
    Boutique(bool),
    /// Rien de sûr avant l'échéance.
    Muet,
    /// Relecture L2 : une navigation hors d'Epic refusée après le clic (jamais confondue avec le délai).
    HorsEpic,
    /// La personne, la partie, le profil ou la fenêtre fermée : arrêt.
    Interrompu(Issue),
}

/// L'attente après le clic (testée) : le premier défi l'arrête aussitôt (jamais un second clic) ; sinon la boutique, un
/// refus du script, une interruption, ou l'échéance.
pub(crate) async fn suivre_apres_clic<S: SuiviReleve>(s: &mut S) -> ApresClic {
    loop {
        if let Some(c) = s.clic() {
            match c.k.as_str() {
                "defi" => return ApresClic::Defi(c.d),
                "refus" | "change" => return ApresClic::Refuse(c.k),
                _ => {}
            }
        }
        if let Some(r) = s.releve() {
            if !r.d.is_empty() {
                return ApresClic::Defi(r.d);
            }
        }
        if let Some(v) = s.boutique() {
            return ApresClic::Boutique(v);
        }
        if s.fenetre_de_la_personne() {
            return ApresClic::Interrompu(Issue::FenetreDeLaPersonne);
        }
        if let Some(i) = s.interruption().await {
            return ApresClic::Interrompu(i.into());
        }
        if s.fermee() {
            return ApresClic::Interrompu(Issue::Fermee);
        }
        if s.hors_epic() {
            return ApresClic::HorsEpic;
        }
        if s.ecoulee() {
            return ApresClic::Muet;
        }
        s.attendre().await;
    }
}

/// L'issue finale après le clic (pure, testée), sur les noms des cookies relus et ce que la boutique a dit : la
/// PREUVE → `Confirme` ; relecture L1 : boutique muette (ou sortie d'Epic) mais les deux cookies APPARUS → `SansPreuve`
/// muette (`a_verifier` : jamais un échec, l'interface revérifie) ; relecture L2 : sortie d'Epic → `HorsEpicApresClic` ;
/// sinon `SansPreuve`.
pub fn issue_apres_clic(vu: Option<bool>, hors_epic: bool, avant: &[String], apres: &Option<Vec<(String, String)>>) -> Issue {
    if preuve_confirmation(avant, apres, vu) {
        return Issue::Confirme;
    }
    let apparus: Vec<String> = connexion_avant(apres).into_iter().filter(|n| !avant.contains(n)).collect();
    if hors_epic && !deux_apparus(&apparus) {
        return Issue::HorsEpicApresClic;
    }
    Issue::SansPreuve { vu: if hors_epic { None } else { vu }, apparus }
}

/// 0.285.0 (Seb 29/12) : l'étape « Sign in » est-elle à tenter (pure, testée) ? Seulement APRÈS le clic sur la carte,
/// quand la BOUTIQUE a dit « pas connecté » (vérification réelle) et que la preuve manque. Relecture I2 : JAMAIS si les
/// deux cookies de connexion sont apparus (Epic a reconnecté, la boutique est en retard : on la revérifie, sans clic).
/// Une seule fois : l'appelant ne l'appelle qu'une fois par visite, et la visite ne suit qu'un épisode (le clic sur la
/// carte le prend).
pub fn connexion_a_tenter(issue: &Issue) -> bool {
    matches!(issue, Issue::SansPreuve { vu: Some(false), apparus } if !deux_apparus(apparus))
}

/// Relecture I2 : la revérification de la boutique est-elle à tenter (pure, testée) ? Après le clic sur la carte, la
/// boutique « pas connecté » mais les DEUX cookies apparus.
pub fn reverification_a_tenter(issue: &Issue) -> bool {
    matches!(issue, Issue::SansPreuve { vu: Some(false), apparus } if deux_apparus(apparus))
}

/// Relecture I2 : l'attente la plus longue de la revérification (la boutique rechargée).
pub const REVERIFICATION_MAX_S: u64 = 20;

/// Relecture m6 : ce que l'étape d'après la carte rend : l'issue, les noms des cookies relus à sa fin (le diagnostic
/// `apres` ; `None` : non relus), et ce qu'elle a fait de « Sign in » (`SIGN_IN`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SecondeEtape {
    pub issue: Issue,
    pub apres: Option<Vec<(String, String)>>,
    pub sign_in: &'static str,
}

/// Les messages en attente vidés (un relevé, un retour ou un verdict de la boutique d'AVANT ne compte jamais).
fn vider<S: SuiviReleve>(s: &mut S) {
    for _ in 0..VIDAGE_MAX {
        if s.releve().is_none() && s.boutique().is_none() && s.connexion().is_none() && s.clic().is_none() {
            break;
        }
    }
}

/// Les noms des cookies relus à la fin de l'étape, sauf si la personne a ouvert sa fenêtre (on ne lit rien pendant
/// qu'elle se connecte) ou si une interruption l'a arrêtée.
async fn relire_apres<S: SuiviReleve>(s: &mut S, issue: Issue, deja: Option<Vec<(String, String)>>, sign_in: &'static str) -> SecondeEtape {
    let apres = match deja {
        Some(l) => Some(l),
        None if matches!(issue, Issue::InterrompuApresClic(_)) || s.fenetre_de_la_personne() => None,
        None => s.noms_cookies().await,
    };
    SecondeEtape { issue, apres, sign_in }
}

/// 0.285.0 : l'étape « Sign in » (testée avec un faux), après le clic sur la carte et une boutique « pas connecté » :
/// les messages en attente vidés, la pause naturelle (`n` tranches, arrêts relus, la boutique exigée ; relecture I3 : la
/// boutique relue AVANT chaque tranche et avant l'injection : « connecté » → la preuve, SANS injecter), UNE injection
/// du script « Sign in », puis l'attente (30 s au plus) : la boutique « connecté » → la preuve (les deux cookies
/// apparus) ; le script n'a pas cliqué → arrêt ; un défi → arrêt ; la page « Ravis de vous retrouver » de nouveau →
/// arrêt, JAMAIS un second clic sur la carte ; « pas connecté » → arrêt. Jamais un second « Sign in ».
pub(crate) async fn tenter_la_connexion<S: SuiviReleve>(s: &mut S, n: u32, avant: &[String]) -> SecondeEtape {
    let (mut boutons, mut ou, mut clic): (u8, &'static str, Option<bool>) = (0, "-", Some(false));
    let fin = |boutons: u8, ou: &'static str, clic: Option<bool>, issue: &'static str, defis: Vec<String>| Issue::ApresConnexion { boutons, ou, clic, issue, defis };
    let code = |clic: Option<bool>| match clic {
        Some(true) => "clique",
        Some(false) => "non_clique",
        None => "inconnu",
    };
    vider(s);
    for i in 0..=n {
        if s.boutique() == Some(true) {
            let (issue, apres) = preuve_de_la_boutique(s, avant).await;
            return relire_apres(s, fin(0, ou, clic, issue, vec![]), apres, code(clic)).await;
        }
        match arrets_avant_clic(s, Cible::Connexion).await {
            Ok(()) => {}
            Err(e) => {
                let issue = match e {
                    Issue::PasDeClic("adresse") => fin(0, ou, clic, "adresse", vec![]),
                    Issue::PasDeClic(_) => fin(0, ou, clic, "page_changee", vec![]),
                    Issue::HorsEpic => fin(0, ou, clic, "hors_epic", vec![]),
                    i => interrompu_apres_clic(&i),
                };
                return relire_apres(s, issue, None, code(clic)).await;
            }
        }
        if i < n {
            s.attendre().await;
        }
    }
    if !s.injecter_connexion() {
        return relire_apres(s, fin(0, ou, clic, "non_injecte", vec![]), None, code(clic)).await;
    }
    clic = None;
    s.echeance(APRES_CONNEXION_MAX_S);
    let mut refus: Option<(&'static str, Vec<String>)> = None;
    loop {
        if let Some(c) = s.connexion() {
            boutons = c.n.min(BOUTONS_MAX);
            ou = OU_SIGN_IN.iter().find(|x| **x == c.o).copied().unwrap_or("-");
            match c.k.as_str() {
                "clique" => clic = Some(true),
                k => {
                    clic = Some(false);
                    refus = Some((CONNEXIONS.iter().find(|x| **x == k).copied().filter(|x| *x != "clique").unwrap_or("hote"), c.d));
                }
            }
        }
        // Relecture I3 : la boutique « connecté » passe AVANT tout le reste (la preuve se lit, jamais un clic de plus).
        match s.boutique() {
            Some(true) => {
                let (issue, apres) = preuve_de_la_boutique(s, avant).await;
                return relire_apres(s, fin(boutons, ou, clic, issue, vec![]), apres, code(clic)).await;
            }
            Some(false) if refus.is_none() => return relire_apres(s, fin(boutons, ou, clic, "pas_connecte", vec![]), None, code(clic)).await,
            _ => {}
        }
        if let Some((issue, d)) = refus.take() {
            let d = if issue == "defi" { d } else { vec![] };
            return relire_apres(s, fin(boutons, ou, clic, issue, d), None, code(clic)).await;
        }
        if let Some(r) = s.releve() {
            if !r.d.is_empty() {
                return relire_apres(s, fin(boutons, ou, clic, "defi", r.d), None, code(clic)).await;
            }
            if r.t != "aucun" {
                return relire_apres(s, fin(boutons, ou, clic, "retour_carte", vec![]), None, code(clic)).await;
            }
        }
        if let Some(i) = interruption_apres(s).await {
            return relire_apres(s, i, None, code(clic)).await;
        }
        if s.hors_epic() {
            return relire_apres(s, fin(boutons, ou, clic, "hors_epic", vec![]), None, code(clic)).await;
        }
        if s.ecoulee() {
            return relire_apres(s, fin(boutons, ou, clic, "muette", vec![]), None, code(clic)).await;
        }
        s.attendre().await;
    }
}

/// La boutique a dit « connecté » : les noms des cookies relus (sauf si la personne a ouvert sa fenêtre), puis la
/// preuve (`fait`) ou non (`sans_preuve`).
async fn preuve_de_la_boutique<S: SuiviReleve>(s: &mut S, avant: &[String]) -> (&'static str, Option<Vec<(String, String)>>) {
    let apres = if s.fenetre_de_la_personne() { None } else { s.noms_cookies().await };
    (if preuve_confirmation(avant, &apres, Some(true)) { "fait" } else { "sans_preuve" }, apres)
}

/// Relecture I1 : les arrêts d'une attente APRÈS le clic (la personne, la partie, le profil, la fenêtre fermée) :
/// toujours `InterrompuApresClic`.
async fn interruption_apres<S: SuiviReleve>(s: &mut S) -> Option<Issue> {
    if s.fenetre_de_la_personne() {
        return Some(interrompu_apres_clic(&Issue::FenetreDeLaPersonne));
    }
    if let Some(i) = s.interruption().await {
        return Some(interrompu_apres_clic(&Issue::from(i)));
    }
    if s.fermee() {
        return Some(interrompu_apres_clic(&Issue::Fermee));
    }
    None
}

/// Relecture I2 : la revérification (testée avec un faux), quand les deux cookies sont apparus mais que la boutique a
/// dit « pas connecté » : les messages vidés, la boutique RECHARGÉE (sans aucun clic), puis l'attente (20 s au plus, dans
/// le plafond de la tentative) : « connecté » → la preuve ; « pas connecté », une autre page, la sortie d'Epic ou rien à
/// temps → à vérifier, sans clic.
pub(crate) async fn reverifier_la_boutique<S: SuiviReleve>(s: &mut S, avant: &[String]) -> SecondeEtape {
    const R: &str = "reverification";
    vider(s);
    if !s.recharger_boutique() {
        return relire_apres(s, Issue::Reverifiee("non_rechargee"), None, R).await;
    }
    s.echeance(REVERIFICATION_MAX_S);
    loop {
        match s.boutique() {
            Some(true) => {
                let (issue, apres) = preuve_de_la_boutique(s, avant).await;
                return relire_apres(s, Issue::Reverifiee(issue), apres, R).await;
            }
            Some(false) => return relire_apres(s, Issue::Reverifiee("pas_connecte"), None, R).await,
            None => {}
        }
        if s.releve().is_some() {
            return relire_apres(s, Issue::Reverifiee("autre_page"), None, R).await;
        }
        if let Some(i) = interruption_apres(s).await {
            return relire_apres(s, i, None, R).await;
        }
        if s.hors_epic() {
            return relire_apres(s, Issue::Reverifiee("hors_epic"), None, R).await;
        }
        if s.ecoulee() {
            return relire_apres(s, Issue::Reverifiee("muette"), None, R).await;
        }
        s.attendre().await;
    }
}

/// 0.285.0 : le plus de messages en attente vidés avant l'étape « Sign in » (jamais une boucle sans fin).
pub const VIDAGE_MAX: u32 = 50;

/// Le bilan d'une confirmation (ce que la commande journalise, range et rend).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bilan {
    pub issue: Issue,
    /// La visite a eu lieu (datée, une page d'Epic demandée) : seul cas qui écrit un fichier de relevé.
    pub visite: bool,
    /// Le relevé de la page, s'il est arrivé.
    pub releve: Option<RelevePage>,
    /// Le temps du relevé (depuis la demande de la page).
    pub duree_releve_ms: u128,
    /// Les cookies de connexion présents avant la visite.
    pub avant: Vec<String>,
    /// Le script du clic a été injecté.
    pub clic: bool,
    /// Les cookies de connexion présents après le clic (relecture m6 : après l'étape suivante, s'il y en a eu une).
    pub apres: Vec<String>,
    /// Relecture m6 : ce que l'étape d'après la carte a fait de « Sign in » (`SIGN_IN`).
    pub sign_in: &'static str,
}

impl Bilan {
    /// Un arrêt avant toute visite.
    pub fn sans_visite(issue: Issue) -> Self {
        Bilan { issue, visite: false, releve: None, duree_releve_ms: 0, avant: Vec::new(), clic: false, apres: Vec::new(), sign_in: "" }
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

fn boutique(vu: Option<bool>) -> &'static str {
    match vu {
        Some(true) => "connecté",
        Some(false) => "pas connecté",
        None => "muette",
    }
}

/// La ligne du journal (pure, testée) : l'identifiant du profil, des codes d'une liste fermée et des nombres. Jamais
/// l'adresse (sa requête peut porter un code d'échange), ni un titre de page, ni un libellé, ni une valeur.
pub fn journal(profil: &str, issue: &Issue, duree_ms: u128) -> String {
    if let Issue::Releve(r) = issue {
        return format!(
            "relevé de la confirmation Epic (profil {profil}) : hôte {}, chemin {}, préfixe de langue {}, requête {}, boutons « Continuer » {}, repères {}, défis {}, langue {}, page stable {}, titre {}, cartes {}, « autre compte » {}, « gérer » {}, conteneur {}, carte {}, repères de la carte {}, page visible {}, document complet {}, en {duree_ms} ms",
            r.h,
            r.c,
            oui(r.pl),
            oui(r.q),
            r.b,
            liste(&r.r),
            liste(&r.d),
            r.l,
            oui(r.s),
            r.t,
            r.k,
            r.a,
            oui(r.g),
            oui(r.cn),
            r.ct,
            liste(&r.cr),
            oui(r.v),
            oui(r.rs)
        );
    }
    let debut = format!("confirmation Epic (profil {profil})");
    match issue {
        Issue::Releve(_) => unreachable!("rendu plus haut"),
        Issue::Confirme => format!("{debut} : clic fait, connexion prouvée ({COOKIE_EPIC_SESSION}, {COOKIE_EPIC_JETON}), en {duree_ms} ms"),
        Issue::PasDeClic(c) => format!("{debut} : pas de clic ({c}), en {duree_ms} ms"),
        Issue::ClicRefuse(k) => format!("{debut} : pas de clic (refus de la page : {}), en {duree_ms} ms", if dans(&CLICS, k) { k.as_str() } else { "?" }),
        Issue::DefiApresClic(d) => format!("{debut} : clic fait, défi après le clic ({}), en {duree_ms} ms", liste(d)),
        Issue::SansPreuve { vu, apparus } => format!("{debut} : clic fait, PAS de preuve (boutique {}, apparus {}), en {duree_ms} ms", boutique(*vu), liste(apparus)),
        Issue::PasDeNavigateur => format!("{debut} : non tenté (pas de navigateur pour ce profil)"),
        Issue::NonTente(Decision::DejaFait) => format!("{debut} : non tenté (déjà fait pour cette déconnexion)"),
        Issue::NonTente(Decision::TropRecent) => format!("{debut} : non tenté (la dernière visite a moins de 6 h)"),
        Issue::NonTente(Decision::Illisible) => format!("{debut} : non tenté (fichier de la tentative illisible, compté comme fait)"),
        Issue::NonTente(Decision::Coupe) => format!("{debut} : non tenté (clic automatique coupé : deux échecs de suite)"),
        Issue::NonTente(Decision::Tenter) => format!("{debut} : non tenté"),
        Issue::NonNote => format!("{debut} : arrêt (la tentative n'a pas pu être notée)"),
        Issue::FenetreImpossible => format!("{debut} : arrêt (la fenêtre cachée ne s'ouvre pas)"),
        Issue::HorsEpic => format!("{debut} : arrêt (navigation hors d'Epic refusée)"),
        Issue::FenetreDeLaPersonne => format!("{debut} : arrêt (fenêtre d'Epic de la personne ouverte)"),
        Issue::Fermee => format!("{debut} : arrêt (fenêtre fermée par Frogtend)"),
        Issue::Muette => format!("{debut} : arrêt (page muette, délai dépassé, en {duree_ms} ms)"),
        Issue::CookiesIllisibles => format!("{debut} : non tenté (cookies du navigateur illisibles)"),
        Issue::SansSouvenir => format!("{debut} : non tenté (Se souvenir de moi : absent)"),
        Issue::DejaConnecte => format!("{debut} : non tenté (connexion déjà présente)"),
        Issue::ConnexionPartielle => format!("{debut} : pas de clic (connexion_partielle : un seul des deux cookies de connexion)"),
        Issue::Occupe(o) => format!("{debut} : arrêt (occupé : {})", o.code()),
        Issue::AutreProfil => format!("{debut} : arrêt (profil changé)"),
        Issue::HorsEpicApresClic => format!("{debut} : clic fait, puis navigation hors d'Epic refusée, en {duree_ms} ms"),
        Issue::InterrompuApresClic(c) => format!("{debut} : clic fait, puis arrêt ({c}), en {duree_ms} ms"),
        Issue::ClicNonInjecte => format!("{debut} : arrêt (le script du clic n'a pas pu être injecté)"),
        Issue::ApresConnexion { boutons, ou, clic, issue, defis } => format!(
            "{debut} : clic fait, boutique pas connectée ; « Sign in » vus {} (où {}), clic {}, résultat {}, défis {}, en {duree_ms} ms",
            boutons.min(&BOUTONS_MAX),
            if dans(&OU_SIGN_IN, ou) { ou } else { "-" },
            match clic {
                Some(c) => oui(*c),
                None => "inconnu",
            },
            if dans(&ISSUES_CONNEXION, issue) { issue } else { "?" },
            liste(defis)
        ),
        Issue::Reverifiee(r) => format!(
            "{debut} : clic fait, boutique pas connectée malgré les deux cookies apparus ; revérification sans clic : {}, en {duree_ms} ms",
            if dans(&REVERIFICATIONS, r) { r } else { "?" }
        ),
    }
}

/// 0.284.0 : la ligne DÉDIÉE du journal à la structure du conteneur (pure, testée), quand le conteneur a été trouvé :
/// l'identifiant du profil, le nombre de nœuds décrits et comptés, puis chaque nœud (codes revalidés : un nœud hors de
/// sa forme ne s'écrit jamais, remplacé par « ? »).
pub fn journal_structure(profil: &str, r: &RelevePage) -> Option<String> {
    if !r.cn {
        return None;
    }
    let noeuds: Vec<&str> = r.st.iter().take(NOEUDS_MAX).map(|n| if noeud_valide(n) { n.as_str() } else { "?" }).collect();
    Some(format!(
        "structure de la confirmation Epic (profil {profil}) : nœuds décrits {}, comptés {}, {}",
        noeuds.len(),
        r.sn.min(NOEUDS_COMPTES_MAX),
        if noeuds.is_empty() { "aucun".to_string() } else { noeuds.join(" ; ") }
    ))
}

/// Le fichier du relevé (diagnostic seulement : jamais montré ; remplacé à chaque visite).
pub fn fichier_releve(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("epic-confirmation-releve.json")
}

/// Le contenu du fichier du relevé (les champs de 0.282.0 sont `default` : un fichier de 0.281.0 se relit).
/// Relecture M5 : ce fichier ne garde que des MÉTADONNÉES de diagnostic (dates, codes de listes fermées, nombres, noms
/// des deux cookies de connexion) ; jamais une adresse, un titre ou un libellé de page, un nom de compte, une valeur de
/// cookie. Il n'est jamais montré ni envoyé, et il est remplacé à chaque visite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FichierReleve {
    pub lu_le: u64,
    pub issue: String,
    pub duree_ms: u64,
    pub page: Option<RelevePage>,
    /// Les cookies de connexion présents AVANT la visite (`connexion_avant`, liste fermée de noms).
    pub avant: Vec<String>,
    /// 0.282.0 : ce que l'interface a reçu (`ISSUES_INTERFACE`).
    #[serde(default)]
    pub interface: String,
    /// 0.282.0 : la précision de l'issue (codes : `PAS_DE_CLIC`, `CLICS`, défis, boutique).
    #[serde(default)]
    pub cause: String,
    /// 0.282.0 : le script du clic a été injecté.
    #[serde(default)]
    pub clic: bool,
    /// 0.282.0 : les cookies de connexion présents APRÈS le clic (liste fermée de noms).
    #[serde(default)]
    pub apres: Vec<String>,
    /// 0.282.0 : la connexion a été prouvée.
    #[serde(default)]
    pub preuve: bool,
    /// Relecture m6 : ce que l'étape d'après la carte a fait de « Sign in » (`SIGN_IN` ; vide : pas d'étape).
    #[serde(default)]
    pub sign_in: String,
}

impl FichierReleve {
    pub fn depuis(b: &Bilan, lu_le: u64, duree_ms: u128) -> Self {
        FichierReleve {
            lu_le,
            issue: b.issue.code().into(),
            duree_ms: u64::try_from(duree_ms).unwrap_or(u64::MAX),
            page: b.releve.clone(),
            avant: b.avant.clone(),
            interface: b.issue.pour_interface().into(),
            cause: b.issue.cause(),
            clic: b.clic,
            apres: b.apres.clone(),
            preuve: b.issue.reussie(),
            sign_in: if dans(&SIGN_IN, b.sign_in) { b.sign_in.into() } else { String::new() },
        }
    }
}

/// Écrit le fichier du relevé ; jamais dans un dossier de profil disparu.
pub fn ecrire_releve(dossier_profil: &Path, f: &FichierReleve) -> Resultat<()> {
    ecrire_dans_gratuits(dossier_profil, "epic-confirmation-releve.json", f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nd(l: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
        Some(l.iter().map(|(n, d)| (n.to_string(), d.to_string())).collect())
    }

    fn t(episode_tente: bool, derniere: u64, echecs: u8) -> Tentative {
        Tentative { episode_tente, derniere, echecs, muettes: 0 }
    }

    /// 0.285.0 : la STRUCTURE réelle relevée chez Seb le 29/12 (switch-account, codes seulement) : la carte est le div de
    /// rôle bouton (d2), son chevron une image (d4:img), puis une ligne de texte non cliquable.
    const STRUCTURE_REELLE: [&str; 12] = [
        "d1:ul,r-,t0,p0,s0,i1,e1,l0,x0,n0,o0",
        "d2:div,rbutton,t1,p1,s0,i1,e3,l1,x0,n1,o0",
        "d3:div,r-,t0,p1,s0,i0,e0,l0,x0,n0,o0",
        "d3:div,r-,t0,p1,s0,i0,e2,l0,x0,n0,o0",
        "d4:span,r-,t0,p1,s0,i0,e1,l0,x0,n0,o0",
        "d5:p,r-,t0,p1,s0,i0,e0,l0,x0,n0,o0",
        "d4:p,r-,t0,p1,s0,i0,e0,l0,x0,n0,o0",
        "d3:div,r-,t0,p1,s0,i1,e1,l0,x0,n0,o0",
        "d4:img,r-,t0,p1,s0,i0,e0,l0,x0,n0,o0",
        "d1:div,r-,t0,p0,s0,i0,e1,l0,x0,n0,o0",
        "d2:div,r-,t0,p0,s0,i0,e1,l0,x0,n0,o0",
        "d3:p,r-,t0,p0,s0,i0,e0,l0,x0,n1,o0",
    ];
    fn structure_reelle() -> Vec<String> {
        STRUCTURE_REELLE.iter().map(|n| n.to_string()).collect()
    }

    /// La page vue chez Seb, relevée (le cas où le clic part) : 0.285.0, les codes que la 0.285.0 rend sur la vraie
    /// page (carte de rôle bouton, chevron en image, seule cliquable, structure réelle).
    fn page() -> RelevePage {
        RelevePage {
            h: "www".into(),
            c: "id_login".into(),
            pl: false,
            q: true,
            b: 0,
            r: vec![],
            d: vec![],
            l: "fr".into(),
            s: true,
            t: "fr".into(),
            k: 1,
            u: 1,
            a: 1,
            g: true,
            cn: true,
            ct: "role".into(),
            cr: vec!["img".into(), "id".into(), "chevron".into()],
            v: false,
            rs: true,
            st: structure_reelle(),
            sn: 12,
        }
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
    fn une_tentative_par_deconnexion_jamais_deux_visites_en_6_h_et_deux_echecs_coupent() {
        let t0 = 1_800_000_000;
        assert_eq!(decider(Some(Tentative::default()), t0), Decision::Tenter);
        assert_eq!(decider(None, t0), Decision::Illisible);
        assert_eq!(decider(Some(t(true, 1, 0)), t0), Decision::DejaFait);
        assert_eq!(decider(Some(t(false, t0 - ECART_MIN_S + 1, 0)), t0), Decision::TropRecent);
        assert_eq!(decider(Some(t(false, t0 - ECART_MIN_S, 0)), t0), Decision::Tenter);
        // Horloge reculée : l'écart absolu compte.
        assert_eq!(decider(Some(t(false, t0 + 60, 0)), t0), Decision::TropRecent);
        // Seb (27/12) : deux échecs de suite coupent, avant tout le reste ; un seul ne coupe pas.
        assert_eq!(decider(Some(t(false, 0, 1)), t0), Decision::Tenter);
        assert_eq!(decider(Some(t(false, 0, 2)), t0), Decision::Coupe);
        assert_eq!(decider(Some(t(true, t0, 9)), t0), Decision::Coupe);
        assert_eq!(ECHECS_MAX, 2);
        // La visite date sans prendre l'épisode ; le clic prend l'épisode sans toucher la date.
        assert_eq!(visite_prise(t(false, 5, 1), t0), t(false, t0, 1));
        assert_eq!(clic_pris(t(false, t0, 1)), t(true, t0, 1));
    }

    #[test]
    fn la_remise_a_zero_garde_la_date_et_leve_la_coupure() {
        assert_eq!(apres_preuve(Some(t(true, 7, 0)), 99), Some(t(false, 7, 0)));
        assert_eq!(apres_preuve(Some(t(false, 7, 0)), 99), None);
        // Une connexion faite par la personne lève la coupure des deux échecs.
        assert_eq!(apres_preuve(Some(t(false, 7, 2)), 99), Some(t(false, 7, 0)));
        assert_eq!(apres_preuve(Some(t(true, 7, 1)), 99), Some(t(false, 7, 0)));
        // Illisible : réécrit propre, daté de maintenant (les 6 h repartent : jamais une visite tout de suite).
        assert_eq!(apres_preuve(None, 99), Some(t(false, 99, 0)));
        assert_eq!(decider(apres_preuve(None, 1_800_000_000), 1_800_000_001), Decision::TropRecent);
    }

    #[test]
    fn le_fichier_de_la_tentative_absent_illisible_inconnu_ou_de_0_281_0() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(lire_tentative(d.path()), Some(Tentative::default()), "absent : jamais tenté");
        ecrire_tentative(d.path(), &t(true, 42, 1)).unwrap();
        assert_eq!(lire_tentative(d.path()), Some(t(true, 42, 1)));
        assert!(!d.path().join("gratuits").join("epic-confirmation.json.provisoire").exists());
        // Le fichier de 0.281.0 (sans compteur) se relit : zéro échec.
        std::fs::write(fichier_tentative(d.path()), br#"{"episode_tente":true,"derniere":42}"#).unwrap();
        assert_eq!(lire_tentative(d.path()), Some(t(true, 42, 0)));
        std::fs::write(fichier_tentative(d.path()), b"{pas du json").unwrap();
        assert_eq!(lire_tentative(d.path()), None);
        std::fs::write(fichier_tentative(d.path()), br#"{"episode_tente":false,"derniere":0,"compte":"x"}"#).unwrap();
        assert_eq!(lire_tentative(d.path()), None, "une forme inconnue est illisible");
        // Relecture (R18) : une erreur de lecture autre que « absent » : illisible, jamais « jamais tenté ».
        assert_eq!(lire_tentative(Path::new("profil\0invalide")), None);
        // Relecture l4 : seul `gratuits` est créé, et seulement dans un profil qui existe.
        let n = tempfile::tempdir().unwrap();
        ecrire_tentative(n.path(), &Tentative::default()).unwrap();
        assert!(n.path().join("gratuits").is_dir());
        std::fs::remove_dir_all(n.path().join("gratuits")).unwrap();
        std::fs::write(n.path().join("gratuits"), b"x").unwrap();
        assert!(ecrire_tentative(n.path(), &Tentative::default()).is_err(), "un fichier à la place du dossier : refus");
        let parti = n.path().join("parti");
        assert!(ecrire_tentative(&parti, &Tentative::default()).is_err() && !parti.exists());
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
        assert!(ecrire_tentative(&parti, &clic_pris(Tentative::default())).is_err());
        assert!(ecrire_releve(&parti, &FichierReleve::depuis(&Bilan::sans_visite(Issue::Muette), 1, 1)).is_err());
        assert_eq!(noter_visite(&parti, 1), Err(Issue::NonNote), "écriture impossible : NonNote, Epic jamais contacté");
        assert_eq!(noter_clic(&parti), Err(Issue::NonNote), "écriture impossible : aucun clic");
        assert!(!noter_apres(&parti, &Issue::SansPreuve { vu: None, apparus: vec![] }));
        assert!(!parti.exists(), "le dossier n'est jamais recréé");
        std::fs::create_dir_all(&parti).unwrap();
        assert_eq!(noter_visite(&parti, 5), Ok(()));
        assert_eq!(lire_tentative(&parti), Some(t(false, 5, 0)), "la visite ne prend pas l'épisode");
        assert_eq!(noter_clic(&parti), Ok(()));
        assert_eq!(lire_tentative(&parti), Some(t(true, 5, 0)), "le clic le prend");
        // Un fichier devenu illisible : ni visite, ni clic (jamais réécrit propre ici).
        std::fs::write(fichier_tentative(&parti), b"?").unwrap();
        assert_eq!(noter_visite(&parti, 6), Err(Issue::NonNote));
        assert_eq!(noter_clic(&parti), Err(Issue::NonNote));
        assert!(!noter_apres(&parti, &Issue::Confirme));
        assert_eq!(std::fs::read(fichier_tentative(&parti)).unwrap(), b"?");
    }

    #[test]
    fn apres_la_confirmation_le_compteur() {
        let x = t(true, 7, 1);
        assert_eq!(tentative_apres(x, &Issue::Confirme), Some(t(false, 7, 0)), "réussite : épisode rendu, compteur à zéro");
        for echec in [
            Issue::DefiApresClic(vec!["mdp".into()]),
            Issue::PasDeClic("defi"),
            Issue::PasDeClic("sans_carte"),
            Issue::PasDeClic("plusieurs_comptes"),
            Issue::PasDeClic("page_changee"),
            Issue::ClicRefuse("refus".into()),
            Issue::HorsEpic,
            Issue::SansPreuve { vu: None, apparus: vec![] },
            Issue::SansPreuve { vu: Some(false), apparus: vec![] },
        ] {
            assert!(echec.echec_compte(), "{echec:?}");
            assert_eq!(tentative_apres(x, &echec), Some(t(true, 7, 2)), "{echec:?}");
        }
        assert_eq!(tentative_apres(t(true, 7, 9), &Issue::HorsEpic), Some(t(true, 7, 9)), "plafonné");
        // Relecture I4 : un défi vu AVANT le clic prend aussi l'épisode ; une page inconnue (sans défi) non.
        let libre = t(false, 7, 0);
        assert_eq!(tentative_apres(libre, &Issue::PasDeClic("defi")), Some(t(true, 7, 1)));
        assert_eq!(tentative_apres(libre, &Issue::PasDeClic("sans_carte")), Some(t(false, 7, 1)));
        assert_eq!(tentative_apres(libre, &Issue::PasDeClic("continuer")), Some(t(false, 7, 1)));
        assert_eq!(tentative_apres(libre, &Issue::HorsEpicApresClic), Some(t(false, 7, 1)));
        // Relecture I5 : une page muette ou instable avant le clic compte une muette (jamais un échec) ; la deuxième
        // prend l'épisode ; une réussite remet tout à zéro.
        for m in [Issue::Muette, Issue::PasDeClic("instable")] {
            assert!(!m.echec_compte(), "{m:?}");
            let une = tentative_apres(libre, &m).unwrap();
            assert_eq!(une, Tentative { muettes: 1, ..libre }, "{m:?}");
            assert_eq!(decider(Some(une), 7 + ECART_MIN_S), Decision::Tenter);
            let deux = tentative_apres(une, &m).unwrap();
            assert_eq!(deux, Tentative { muettes: 2, episode_tente: true, ..libre }, "{m:?}");
            assert_eq!(decider(Some(deux), 7 + ECART_MIN_S), Decision::DejaFait);
            assert_eq!(tentative_apres(Tentative { muettes: 9, ..libre }, &m).unwrap().muettes, 9, "plafonné");
            assert_eq!(tentative_apres(deux, &Issue::Confirme), Some(t(false, 7, 0)));
        }
        assert_eq!(apres_preuve(Some(Tentative { muettes: 1, ..libre }), 99), Some(libre), "une connexion prouvée oublie les muettes");
        // Relecture L1 : les deux cookies apparus avec une boutique muette : jamais un échec.
        let deux_cookies = vec!["EPIC_SSO".to_string(), "EPIC_BEARER_TOKEN".to_string()];
        let a_verifier = Issue::SansPreuve { vu: None, apparus: deux_cookies.clone() };
        assert!(!a_verifier.echec_compte());
        assert_eq!(tentative_apres(x, &a_verifier), None);
        assert!(Issue::SansPreuve { vu: Some(false), apparus: deux_cookies }.echec_compte(), "la boutique dit « pas connecté » : compté");
        for rien in [
            Issue::Fermee,
            Issue::InterrompuApresClic("occupe"),
            Issue::ClicNonInjecte,
            Issue::SansSouvenir,
            Issue::FenetreDeLaPersonne,
            Issue::AutreProfil,
            Issue::Occupe(Occupation::Partie),
            Issue::NonTente(Decision::Coupe),
            Issue::NonNote,
            Issue::ConnexionPartielle,
            Issue::DejaConnecte,
            Issue::FenetreImpossible,
        ] {
            assert!(!rien.echec_compte(), "{rien:?}");
            assert_eq!(tentative_apres(x, &rien), None, "{rien:?}");
        }
        let d = tempfile::tempdir().unwrap();
        ecrire_tentative(d.path(), &t(true, 7, 1)).unwrap();
        assert!(noter_apres(d.path(), &Issue::PasDeClic("plusieurs_comptes")));
        assert_eq!(decider(lire_tentative(d.path()), 7 + ECART_MIN_S), Decision::Coupe, "deux échecs de suite : coupé");
        assert!(!noter_apres(d.path(), &Issue::Fermee));
        assert!(noter_apres(d.path(), &Issue::Confirme));
        assert_eq!(decider(lire_tentative(d.path()), 7 + ECART_MIN_S), Decision::Tenter);
    }

    #[test]
    fn la_remise_a_zero_seulement_sur_preuve() {
        let d = tempfile::tempdir().unwrap();
        let sso = nd(&[("EPIC_SSO", ".epicgames.com")]);
        // Pas de fichier : rien n'est créé.
        assert!(!remettre_a_zero_si_prouve(d.path(), Some(true), &sso, 9));
        assert!(!fichier_tentative(d.path()).exists());
        ecrire_tentative(d.path(), &t(true, 100, 2)).unwrap();
        // « Connecté » sans EPIC_SSO, ou EPIC_SSO sans « connecté » : rien.
        assert!(!remettre_a_zero_si_prouve(d.path(), Some(true), &nd(&[("EPIC_SSO_RM", ".epicgames.com")]), 9));
        assert!(!remettre_a_zero_si_prouve(d.path(), Some(false), &sso, 9));
        assert_eq!(lire_tentative(d.path()), Some(t(true, 100, 2)));
        assert!(remettre_a_zero_si_prouve(d.path(), Some(true), &sso, 9));
        assert_eq!(lire_tentative(d.path()), Some(t(false, 100, 0)));
    }

    /// R7 : ce que la vérification tire des cookies — « pas connecté » avec `EPIC_SSO` présent ne rend JAMAIS l'épisode.
    #[test]
    fn la_verification_ne_rend_l_episode_que_sur_preuve() {
        let d = tempfile::tempdir().unwrap();
        ecrire_tentative(d.path(), &t(true, 100, 1)).unwrap();
        let sso_rm = nd(&[("EPIC_SSO", ".epicgames.com"), ("EPIC_SSO_RM", ".epicgames.com")]);
        assert_eq!(apres_verification(d.path(), Some(false), &sso_rm, 9), (true, false));
        assert_eq!(apres_verification(d.path(), None, &sso_rm, 9), (false, false));
        assert_eq!(lire_tentative(d.path()), Some(t(true, 100, 1)), "épisode gardé");
        assert_eq!(apres_verification(d.path(), Some(true), &sso_rm, 9), (false, true));
        assert_eq!(lire_tentative(d.path()), Some(t(false, 100, 0)));
    }

    /// S-I1 : le cœur décide lui-même, sur les NOMS des cookies, avant d'aller chez Epic ; 0.282.0 : les DEUX cookies de
    /// connexion doivent être absents (sinon « apparus » serait impossible à prouver).
    #[test]
    fn avant_la_visite_le_coeur_decide() {
        assert_eq!(avant_visite(&None), Some(Issue::CookiesIllisibles));
        assert_eq!(avant_visite(&nd(&[])), Some(Issue::SansSouvenir));
        assert_eq!(avant_visite(&nd(&[("EPIC_SSO", ".epicgames.com")])), Some(Issue::SansSouvenir));
        assert_eq!(avant_visite(&nd(&[("EPIC_SSO_RM", "evilepicgames.com")])), Some(Issue::SansSouvenir), "domaine d'Epic exigé");
        let rm = ("EPIC_SSO_RM", ".epicgames.com");
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_SSO", ".epicgames.com"), ("EPIC_BEARER_TOKEN", "www.epicgames.com")])), Some(Issue::DejaConnecte));
        assert_eq!(avant_visite(&nd(&[rm])), None);
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_SSO", ".epicgames.com")])), Some(Issue::ConnexionPartielle), "EPIC_SSO seul : pas de clic");
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_BEARER_TOKEN", ".epicgames.com")])), Some(Issue::ConnexionPartielle), "le jeton seul : pas de clic");
        assert_eq!(avant_visite(&nd(&[rm, ("EPIC_SSO", "evil.com"), ("EPIC_BEARER_TOKEN", "evil.com")])), None, "hors d'Epic : ne compte pas");
        assert_eq!(connexion_avant(&nd(&[rm])), Vec::<String>::new());
        assert_eq!(connexion_avant(&nd(&[rm, ("EPIC_SSO", ".epicgames.com"), ("autre", ".epicgames.com")])), ["EPIC_SSO"]);
        assert_eq!(connexion_avant(&None), Vec::<String>::new());
        for (i, code) in [
            (Issue::CookiesIllisibles, "non_tente"),
            (Issue::SansSouvenir, "sans_souvenir"),
            (Issue::DejaConnecte, "deja_connecte"),
            (Issue::ConnexionPartielle, "non_tente"),
        ] {
            assert!(!i.ecrit_un_releve(), "aucune visite : rien d'écrit");
            assert_eq!(i.pour_interface(), code);
        }
    }

    #[test]
    fn la_preuve_de_la_confirmation_exige_les_deux_cookies_apparus_et_connecte() {
        let deux = nd(&[("EPIC_SSO", ".epicgames.com"), ("EPIC_BEARER_TOKEN", ".epicgames.com")]);
        assert!(preuve_confirmation(&[], &deux, Some(true)));
        assert!(!preuve_confirmation(&[], &deux, Some(false)), "la boutique doit dire connecté");
        assert!(!preuve_confirmation(&[], &deux, None));
        assert!(!preuve_confirmation(&[], &nd(&[("EPIC_SSO", ".epicgames.com")]), Some(true)), "les deux cookies");
        assert!(!preuve_confirmation(&[], &nd(&[("EPIC_BEARER_TOKEN", ".epicgames.com")]), Some(true)));
        assert!(!preuve_confirmation(&[], &None, Some(true)));
        assert!(!preuve_confirmation(&["EPIC_SSO".into()], &deux, Some(true)), "APPARUS, pas seulement présents");
        assert!(!preuve_confirmation(&[], &nd(&[("EPIC_SSO", "evil.com"), ("EPIC_BEARER_TOKEN", "evil.com")]), Some(true)));
        assert_eq!(issue_apres_clic(Some(true), false, &[], &deux), Issue::Confirme);
        assert_eq!(issue_apres_clic(Some(true), false, &[], &nd(&[("EPIC_SSO", ".epicgames.com")])), Issue::SansPreuve { vu: Some(true), apparus: vec!["EPIC_SSO".into()] });
        assert_eq!(issue_apres_clic(None, false, &[], &None), Issue::SansPreuve { vu: None, apparus: vec![] });
        // Relecture L1 : boutique muette, deux cookies apparus : « à vérifier », jamais un échec ni un délai.
        let a_verifier = issue_apres_clic(None, false, &[], &deux);
        assert_eq!(a_verifier.pour_interface(), "a_verifier");
        assert!(!a_verifier.echec_compte());
        assert_eq!(issue_apres_clic(None, false, &["EPIC_SSO".into()], &deux).pour_interface(), "delai", "un seul APPARU : pas de doute levé");
        // Relecture L2 : sortie d'Epic après le clic : sa propre cause (page inconnue, comptée), jamais « délai » ; avec
        // les deux cookies apparus : à vérifier.
        let hors = issue_apres_clic(None, true, &[], &nd(&[("EPIC_SSO", ".epicgames.com")]));
        assert_eq!(hors, Issue::HorsEpicApresClic);
        assert_eq!((hors.pour_interface(), hors.cause().as_str(), hors.echec_compte()), ("page_inconnue", "hors_epic", true));
        assert_eq!(issue_apres_clic(Some(true), true, &[], &None), Issue::HorsEpicApresClic);
        assert_eq!(issue_apres_clic(Some(false), true, &[], &deux).pour_interface(), "a_verifier");
        assert_eq!(issue_apres_clic(Some(true), true, &[], &deux), Issue::Confirme);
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

    /// m-c / m-d : un arrêt AVANT la visite ne note rien ; la visite datée ne prend pas l'épisode.
    #[test]
    fn un_arret_avant_la_visite_ne_note_rien() {
        let rm = nd(&[("EPIC_SSO_RM", ".epicgames.com")]);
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
        let d = tempfile::tempdir().unwrap();
        assert!(preparer_visite(d.path(), 7, &None, true, false, None).is_err());
        assert!(!fichier_tentative(d.path()).exists());
        // Un seul cookie de connexion : pas de visite.
        assert_eq!(preparer_visite(d.path(), 7, &nd(&[("EPIC_SSO_RM", ".epicgames.com"), ("EPIC_SSO", ".epicgames.com")]), false, false, None), Err(Issue::ConnexionPartielle));
        assert!(!fichier_tentative(d.path()).exists());
        // Rien n'arrête : la visite est datée (les 6 h), l'épisode n'est PAS pris (seul le clic le prend).
        assert_eq!(preparer_visite(d.path(), 7, &rm, false, false, None), Ok(vec![]));
        assert_eq!(lire_tentative(d.path()), Some(t(false, 7, 0)));
        assert_eq!(decider(lire_tentative(d.path()), 8), Decision::TropRecent, "une interruption ensuite : pas de nouvelle visite avant 6 h");
        let parti = d.path().join("parti");
        assert_eq!(preparer_visite(&parti, 7, &rm, false, false, None), Err(Issue::NonNote));
    }

    #[test]
    fn avant_toute_fenetre_le_navigateur_puis_la_tentative() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::PasDeNavigateur));
        std::fs::create_dir_all(crate::gratuits::dossier_navigateur(d.path())).unwrap();
        assert_eq!(decider_releve(d.path(), 1), Ok(()));
        ecrire_tentative(d.path(), &clic_pris(Tentative::default())).unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::NonTente(Decision::DejaFait)));
        ecrire_tentative(d.path(), &t(false, 0, 2)).unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::NonTente(Decision::Coupe)));
        std::fs::write(fichier_tentative(d.path()), b"?").unwrap();
        assert_eq!(decider_releve(d.path(), 1), Err(Issue::NonTente(Decision::Illisible)));
    }

    /// S-I3 : scripts, titres et navigation de la fenêtre de la confirmation, chacun par sa fonction pure.

    // ───────────── 0.285.0 (Seb 29/12) : l'étape « Sign in » ─────────────

    fn rcoo(k: &str, d: &[&str], n: u8, o: &str) -> RetourConnexion {
        RetourConnexion { k: k.into(), d: d.iter().map(|x| x.to_string()).collect(), n, o: o.into() }
    }
    fn rco(k: &str, d: &[&str], n: u8) -> RetourConnexion {
        rcoo(k, d, n, "doc")
    }
    fn etape(f: &mut Faux) -> SecondeEtape {
        tauri::async_runtime::block_on(tenter_la_connexion(f, 4, &[]))
    }
    fn connexion(f: &mut Faux) -> Issue {
        etape(f).issue
    }
    fn reverifier(f: &mut Faux) -> SecondeEtape {
        tauri::async_runtime::block_on(reverifier_la_boutique(f, &[]))
    }
    fn apres_sign_in(boutons: u8, clic: bool, issue: &'static str, defis: &[&str]) -> Issue {
        Issue::ApresConnexion { boutons, ou: "doc", clic: Some(clic), issue, defis: defis.iter().map(|x| x.to_string()).collect() }
    }
    /// L'étape arrêtée AVANT l'injection (aucun « Sign in » vu ni cliqué).
    fn sans_sign_in(issue: &'static str) -> Issue {
        Issue::ApresConnexion { boutons: 0, ou: "-", clic: Some(false), issue, defis: vec![] }
    }
    fn deux_cookies() -> Option<Vec<(String, String)>> {
        nd(&[("EPIC_SSO", ".epicgames.com"), ("EPIC_BEARER_TOKEN", ".epicgames.com")])
    }

    /// Constat de Seb du 28/12 : le clic sur la carte a mené à la boutique NON connectée. La preuve repose sur la
    /// vérification réelle (la boutique « connecté » ET les deux cookies apparus), jamais sur l'arrivée à la boutique :
    /// ce cas n'est jamais une réussite, il est compté, et c'est lui SEUL qui ouvre l'étape « Sign in ».
    #[test]
    fn la_boutique_atteinte_mais_pas_connecte_n_est_jamais_une_reussite() {
        let i = issue_apres_clic(Some(false), false, &[], &None);
        assert_eq!(i, Issue::SansPreuve { vu: Some(false), apparus: vec![] });
        assert!(!i.reussie());
        assert_eq!(i.pour_interface(), "pas_reconnecte");
        assert!(i.echec_compte());
        assert!(connexion_a_tenter(&i) && !reverification_a_tenter(&i));
        // Un seul des deux cookies apparu : toujours l'étape « Sign in ».
        let un = issue_apres_clic(Some(false), false, &[], &nd(&[("EPIC_SSO", ".epicgames.com")]));
        assert!(connexion_a_tenter(&un) && !reverification_a_tenter(&un));
        // Relecture I2 : les deux cookies apparus, la boutique encore « pas connecté » : JAMAIS « Sign in », la boutique
        // revérifiée (sans clic) ; et jamais une réussite.
        let deux = issue_apres_clic(Some(false), false, &[], &deux_cookies());
        assert!(!deux.reussie() && !connexion_a_tenter(&deux) && reverification_a_tenter(&deux));
        assert_eq!(deux.pour_interface(), "a_verifier");
        // Rien d'autre n'ouvre l'une ou l'autre : connecté, muette, sortie d'Epic, défi, refus, la seconde étape elle-même.
        for non in [
            Issue::Confirme,
            issue_apres_clic(Some(true), false, &[], &None),
            issue_apres_clic(None, false, &[], &None),
            issue_apres_clic(None, false, &[], &deux_cookies()),
            issue_apres_clic(Some(false), true, &[], &None),
            issue_apres_clic(Some(false), true, &[], &deux_cookies()),
            Issue::DefiApresClic(vec!["mdp".into()]),
            Issue::ClicRefuse("refus".into()),
            Issue::PasDeClic("sans_carte"),
            apres_sign_in(1, true, "pas_connecte", &[]),
            Issue::Reverifiee("pas_connecte"),
        ] {
            assert!(!connexion_a_tenter(&non) && !reverification_a_tenter(&non), "{non:?}");
        }
    }

    #[test]
    fn le_retour_du_sign_in_ne_passe_que_des_codes_de_la_liste() {
        let c = |j: &str| lire_titre_connexion(&format!("{PREFIXE_CONNEXION}{j}"));
        assert_eq!(c(r#"{"k":"clique","d":[],"n":1,"o":"doc"}"#), Some(rco("clique", &[], 1)));
        assert_eq!(c(r#"{"k":"defi","d":["mdp"],"n":1,"o":"shadow"}"#), Some(rcoo("defi", &["mdp"], 1, "shadow")));
        for k in CONNEXIONS {
            for o in OU_SIGN_IN {
                assert!(c(&format!(r#"{{"k":"{k}","d":[],"n":0,"o":"{o}"}}"#)).is_some(), "{k} {o}");
            }
        }
        for faux in [
            r#"{"k":"cliqué","d":[],"n":1,"o":"doc"}"#,
            r#"{"k":"clique","d":["Seb"],"n":1,"o":"doc"}"#,
            r#"{"k":"clique","d":[],"n":10,"o":"doc"}"#,
            r#"{"k":"clique","d":[],"n":1,"o":"doc","nom":"x"}"#,
            r#"{"k":"clique","d":[]}"#,
            r#"{"k":"clique","d":[],"n":1}"#,
            r#"{"k":"clique","d":[],"n":1,"o":"ombre"}"#,
            r#"{"k":"clique","d":[],"n":1,"o":"-"}"#,
            r#"{"k":"clique","d":["mdp","mdp"],"n":1,"o":"doc"}"#,
            "x",
        ] {
            assert_eq!(c(faux), None, "{faux}");
        }
        assert_eq!(lire_titre_connexion(r#"{"k":"clique","d":[],"n":1,"o":"doc"}"#), None, "sans le préfixe");
        assert_eq!(c(&format!(r#"{{"k":"clique","d":[],"n":1,"o":"doc"{}}}"#, " ".repeat(200))), None, "trop long");
        // Le titre n'est cru que sur une page d'Epic ; la boutique, crue aussi après « Sign in ».
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        let boutique = u("https://store.epicgames.com/fr/");
        let t = r#"FROGTEND-CONNEXION:{"k":"clique","d":[],"n":1,"o":"doc"}"#;
        assert_eq!(titre_de_la_confirmation(Some(&boutique), t, PHASE_CONNEXION), Some(TitreConfirmation::Connexion(rco("clique", &[], 1))));
        assert_eq!(titre_de_la_confirmation(Some(&u("https://evil.com/")), t, PHASE_CONNEXION), None);
        assert_eq!(titre_de_la_confirmation(Some(&boutique), "FROGTEND:CONNECTE", PHASE_CONNEXION), Some(TitreConfirmation::Boutique(true)));
        assert_eq!(titre_de_la_confirmation(Some(&boutique), "FROGTEND:CONNEXION", PHASE_CONNEXION), Some(TitreConfirmation::Boutique(false)));
        assert_eq!(script_a_injecter(PHASE_CONNEXION, Some(&boutique)), Some(Injection::Verification));
        assert_eq!(script_a_injecter(PHASE_CONNEXION, Some(&u("https://www.epicgames.com/id/login"))), Some(Injection::Releve));
        assert_eq!(script_a_injecter(PHASE_CONNEXION, Some(&u("https://evil.com/"))), None);
    }

    /// « Sign in » seulement sur la boutique : hôte en égalité stricte, quel que soit le chemin ou la langue.
    #[test]
    fn l_adresse_de_la_boutique_est_exacte() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        for ok in ["https://store.epicgames.com/en-US/", "https://store.epicgames.com/fr/", "https://store.epicgames.com/", "https://store.epicgames.com/de/p/x?y=1"] {
            assert!(adresse_boutique(&u(ok)), "{ok}");
        }
        for non in [
            "http://store.epicgames.com/en-US/",
            "https://www.epicgames.com/id/login",
            "https://epicgames.com/store",
            "https://store.epicgames.com.evil.com/",
            "https://evilstore.epicgames.com/",
            "https://www.store.epicgames.com/",
            "https://STORE.epicgames.com.evil/",
            "about:blank",
        ] {
            assert!(!adresse_boutique(&u(non)), "{non}");
        }
    }

    /// Les cas de l'étape « Sign in », avec un faux (Seb 29/12).
    #[test]
    fn apres_sign_in_les_quatre_issues() {
        // Connecté → réussite à part (« fait »), la boutique ET les deux cookies.
        let mut f = Faux { connexion: Some((5, rco("clique", &[], 1))), boutique: Some((8, true)), cookies: deux_cookies(), ecoulee: Some(99), ..Faux::default() };
        let e = etape(&mut f);
        let i = e.issue.clone();
        assert_eq!(i, apres_sign_in(1, true, "fait", &[]));
        assert!(i.reussie());
        assert_eq!(i.pour_interface(), "fait_apres_connexion");
        assert!(!i.echec_compte());
        assert_eq!(tentative_apres(t(true, 7, 1), &i), Some(t(false, 7, 0)), "la réussite rend l'épisode et remet à zéro");
        assert_eq!(f.injections, 1);
        // Relecture m6 : les cookies d'APRÈS « Sign in », et le vrai clic.
        assert_eq!((e.apres, e.sign_in), (deux_cookies(), "clique"));
        // La boutique « connecté » sans les deux cookies apparus : pas une réussite.
        let mut f = Faux { connexion: Some((5, rco("clique", &[], 1))), boutique: Some((8, true)), cookies: nd(&[("EPIC_SSO", ".epicgames.com")]), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(connexion(&mut f), apres_sign_in(1, true, "sans_preuve", &[]));
        // La fenêtre de la personne ouverte au moment de relire : les cookies ne sont pas lus, rien n'est prouvé.
        let mut f = Faux { connexion: Some((5, rco("clique", &[], 1))), boutique: Some((8, true)), cookies: deux_cookies(), personne: Some(8), ecoulee: Some(99), ..Faux::default() };
        let e = etape(&mut f);
        assert!(!e.issue.reussie());
        assert_eq!(e.apres, None, "rien n'est lu pendant que la personne se connecte");
        // Un défi (mot de passe, code, captcha, adresse, saisie) sur la page suivante : arrêt, rien touché, un message.
        for d in ["mdp", "code", "hcaptcha", "email", "saisie"] {
            let mut f = Faux { connexion: Some((5, rco("clique", &[], 1))), releve: Some(9), releve_d: vec![d.into()], boutique: Some((12, true)), ecoulee: Some(99), ..Faux::default() };
            let i = connexion(&mut f);
            assert_eq!(i, apres_sign_in(1, true, "defi", &[d]), "{d}");
            assert_eq!((i.pour_interface(), i.echec_compte()), ("defi", true));
            assert_eq!(f.tour, 9, "arrêt tout de suite");
        }
        // De nouveau « Ravis de vous retrouver » : arrêt, AUCUN second clic sur la carte (aucune injection de plus).
        let mut f = Faux { connexion: Some((5, rco("clique", &[], 1))), releve: Some(9), boutique: Some((12, true)), ecoulee: Some(99), ..Faux::default() };
        let i = connexion(&mut f);
        assert_eq!(i, apres_sign_in(1, true, "retour_carte", &[]));
        assert_eq!((i.pour_interface(), i.echec_compte(), f.injections), ("pas_reconnecte_sign_in", true, 1));
        // Une page d'Epic inconnue (titre « aucun », sans défi) : on attend la suite.
        let mut f = Faux { connexion: Some((5, rco("clique", &[], 1))), releve: Some(9), releve_t: Some("aucun".into()), boutique: Some((12, false)), cookies: nd(&[]), ecoulee: Some(99), ..Faux::default() };
        // Toujours pas connecté : compté, une cause à part (jamais « délai ») ; jamais un second « Sign in ».
        let e = etape(&mut f);
        let i = e.issue.clone();
        assert_eq!(i, apres_sign_in(1, true, "pas_connecte", &[]));
        assert_eq!((i.pour_interface(), i.echec_compte(), i.reussie(), f.injections), ("pas_reconnecte_sign_in", true, false, 1));
        assert!(!connexion_a_tenter(&i) && !reverification_a_tenter(&i), "jamais une seconde étape");
        assert_eq!((e.apres, e.sign_in), (nd(&[]), "clique"), "les cookies relus après « Sign in », même sans la preuve");
        // Rien de sûr à temps : muette, à vérifier.
        assert_eq!(connexion(&mut Faux { connexion: Some((5, rco("clique", &[], 1))), ecoulee: Some(20), ..Faux::default() }), apres_sign_in(1, true, "muette", &[]));
        assert_eq!(connexion(&mut Faux { connexion: Some((5, rco("clique", &[], 1))), hors: Some(9), ecoulee: Some(20), ..Faux::default() }), apres_sign_in(1, true, "hors_epic", &[]));
        // Le script injecté n'a jamais répondu : le clic est inconnu (ni oui, ni non).
        let mut f = Faux { boutique: Some((9, false)), ecoulee: Some(99), ..Faux::default() };
        let e = etape(&mut f);
        assert_eq!(e.issue, Issue::ApresConnexion { boutons: 0, ou: "-", clic: None, issue: "pas_connecte", defis: vec![] });
        assert_eq!((e.issue.pour_interface(), e.sign_in), ("pas_reconnecte", "inconnu"));
        // Relecture m1 : l'endroit du « Sign in » (l'ombre ouverte) est gardé.
        let i = connexion(&mut Faux { connexion: Some((5, rcoo("clique", &[], 1, "shadow"))), ecoulee: Some(20), ..Faux::default() });
        assert_eq!(i, Issue::ApresConnexion { boutons: 1, ou: "shadow", clic: Some(true), issue: "muette", defis: vec![] });
    }

    /// Relecture I3 : la boutique dit « connecté » pendant la pause, ou juste avant l'injection : la preuve se lit, et
    /// « Sign in » n'est JAMAIS injecté ; après l'injection, son « connecté » passe avant le retour du script.
    #[test]
    fn la_boutique_connectee_avant_le_sign_in_conclut_sans_l_injecter() {
        // Tour 1 à 3 : pendant la pause ; tour 4 : juste avant l'injection (après la dernière tranche).
        for tour in [1, 2, 4] {
            let mut f = Faux { boutique: Some((tour, true)), cookies: deux_cookies(), ecoulee: Some(99), ..Faux::default() };
            let e = etape(&mut f);
            assert_eq!(e.issue, sans_sign_in("fait"), "tour {tour}");
            assert!(e.issue.reussie());
            assert_eq!(e.issue.pour_interface(), "confirme", "la carte seule a suffi");
            assert_eq!((f.injections, e.sign_in, e.apres), (0, "non_clique", deux_cookies()));
        }
        // « Connecté » sans la preuve : pas une réussite, et toujours aucune injection.
        let mut f = Faux { boutique: Some((2, true)), cookies: nd(&[("EPIC_SSO", ".epicgames.com")]), ecoulee: Some(99), ..Faux::default() };
        assert_eq!((connexion(&mut f), f.injections), (sans_sign_in("sans_preuve"), 0));
        // Un « pas connecté » pendant la pause n'arrête rien (la page le redit) : « Sign in » part.
        let mut f = Faux { boutique: Some((2, false)), connexion: Some((6, rco("clique", &[], 1))), ecoulee: Some(20), ..Faux::default() };
        assert_eq!((connexion(&mut f), f.injections), (apres_sign_in(1, true, "muette", &[]), 1));
        // Après l'injection : « connecté » au même tour qu'un refus du script : la preuve d'abord.
        let mut f = Faux { connexion: Some((6, rcoo("absent", &[], 0, "absent"))), boutique: Some((6, true)), cookies: deux_cookies(), ecoulee: Some(99), ..Faux::default() };
        let i = connexion(&mut f);
        assert_eq!(i, Issue::ApresConnexion { boutons: 0, ou: "absent", clic: Some(false), issue: "fait", defis: vec![] });
        assert_eq!(i.pour_interface(), "confirme");
        // Et au même tour que « cliqué » : la réussite après « Sign in ».
        let mut f = Faux { connexion: Some((6, rco("clique", &[], 1))), boutique: Some((6, true)), cookies: deux_cookies(), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(connexion(&mut f), apres_sign_in(1, true, "fait", &[]));
    }

    #[test]
    fn sign_in_pas_de_clic_au_moindre_doute() {
        // Deux « Sign in » visibles, aucun, un autre hôte, un défi sur la boutique : le script ne clique pas ; arrêt.
        for (r, attendu, interface) in [
            (rco("plusieurs", &[], 2), apres_sign_in(2, false, "plusieurs", &[]), "pas_reconnecte"),
            (rco("absent", &[], 0), apres_sign_in(0, false, "absent", &[]), "pas_reconnecte"),
            (rco("hote", &[], 1), apres_sign_in(1, false, "hote", &[]), "pas_reconnecte"),
            (rco("defi", &["mdp"], 1), apres_sign_in(1, false, "defi", &["mdp"]), "defi"),
        ] {
            let mut f = Faux { connexion: Some((5, r)), boutique: Some((8, true)), cookies: deux_cookies(), ecoulee: Some(99), ..Faux::default() };
            let e = etape(&mut f);
            assert_eq!(e.issue, attendu);
            assert!(!e.issue.reussie() && e.issue.echec_compte());
            assert_eq!((e.issue.pour_interface(), e.sign_in), (interface, "non_clique"));
            assert_eq!(f.tour, 5, "arrêt dès le refus du script (la boutique d'après n'est pas attendue)");
        }
        // Pendant la pause : la page quitte la boutique (« Sign in » sur un autre hôte : jamais injecté).
        let mut f = Faux { boutique_ko: Some(2), ..Faux::default() };
        assert_eq!(connexion(&mut f), sans_sign_in("adresse"));
        assert_eq!(f.injections, 0);
        let mut f = Faux { releve: Some(3), ..Faux::default() };
        assert_eq!(connexion(&mut f), sans_sign_in("page_changee"));
        assert_eq!(f.injections, 0);
        let mut f = Faux { hors: Some(1), ..Faux::default() };
        assert_eq!(connexion(&mut f), sans_sign_in("hors_epic"));
        assert_eq!(f.injections, 0);
        // La personne, la partie, le profil, la fenêtre : interruption après le clic (jamais compté), aucune injection.
        for (mut f, code) in [
            (Faux { personne: Some(2), ..Faux::default() }, "fenetre_de_la_personne"),
            (Faux { inter: Some((1, Interruption::Occupe(Occupation::Partie))), ..Faux::default() }, "occupe"),
            (Faux { inter: Some((1, Interruption::AutreProfil)), ..Faux::default() }, "autre_profil"),
            (Faux { fermee: Some(3), ..Faux::default() }, "fermee"),
        ] {
            let e = etape(&mut f);
            assert_eq!(e.issue, Issue::InterrompuApresClic(code));
            assert_eq!((f.injections, e.apres, e.sign_in), (0, None, "non_clique"), "{code}");
        }
        // Le script n'a pas pu partir.
        assert_eq!(connexion(&mut Faux { injection_ko: true, ..Faux::default() }), sans_sign_in("non_injecte"));
        // La pause dure : n tranches avant l'injection (le même délai humain que la carte), l'échéance après.
        let mut f = Faux { connexion: Some((1, rco("absent", &[], 0))), ecoulee: Some(99), ..Faux::default() };
        connexion(&mut f);
        assert_eq!(f.tour, 4);
        assert_eq!(f.echeances, vec![APRES_CONNEXION_MAX_S]);
        // Les messages d'AVANT l'étape (un verdict « connecté », un relevé, un retour du clic sur la carte) sont vidés :
        // jamais pris pour le résultat du « Sign in ».
        let mut f = Faux { boutique: Some((0, true)), cookies: deux_cookies(), connexion: Some((6, rco("clique", &[], 1))), ecoulee: Some(20), ..Faux::default() };
        assert_eq!(connexion(&mut f), apres_sign_in(1, true, "muette", &[]));
        let mut f = Faux { clic: Some((0, RetourClic { k: "clique".into(), d: vec![] })), ecoulee: Some(20), ..Faux::default() };
        connexion(&mut f);
        assert!(f.clic.is_none(), "relecture m7 : le canal du clic vidé aussi");
    }

    /// Relecture I1 : la personne, la partie, le profil ou la fenêtre fermée APRÈS le clic « Sign in » arrêtent
    /// l'attente : `InterrompuApresClic` (jamais compté), le clic gardé dans le diagnostic, aucun cookie lu.
    #[test]
    fn une_interruption_apres_le_sign_in_arrete_l_attente() {
        for (mut f, code) in [
            (Faux { connexion: Some((5, rco("clique", &[], 1))), personne: Some(7), ecoulee: Some(99), ..Faux::default() }, "fenetre_de_la_personne"),
            (Faux { connexion: Some((5, rco("clique", &[], 1))), inter: Some((7, Interruption::Occupe(Occupation::Partie))), ecoulee: Some(99), ..Faux::default() }, "occupe"),
            (Faux { connexion: Some((5, rco("clique", &[], 1))), inter: Some((7, Interruption::AutreProfil)), ecoulee: Some(99), ..Faux::default() }, "autre_profil"),
            (Faux { connexion: Some((5, rco("clique", &[], 1))), fermee: Some(7), ecoulee: Some(99), ..Faux::default() }, "fermee"),
        ] {
            let e = etape(&mut f);
            assert_eq!(e.issue, Issue::InterrompuApresClic(code), "{code}");
            assert_eq!(f.tour, 7, "{code} : arrêt tout de suite");
            assert_eq!((f.injections, e.apres, e.sign_in), (1, None, "clique"), "{code}");
            assert!(!e.issue.echec_compte() && !e.issue.reussie());
            assert_eq!(e.issue.pour_interface(), "interrompu");
        }
    }

    /// Relecture I2 : les deux cookies apparus mais la boutique « pas connecté » : la boutique rechargée et relue, SANS
    /// aucun clic ; « connecté » avec la preuve → réussite (la carte seule) ; sinon à vérifier.
    #[test]
    fn la_reverification_ne_clique_jamais() {
        let mut f = Faux { boutique: Some((3, true)), cookies: deux_cookies(), ecoulee: Some(99), ..Faux::default() };
        let e = reverifier(&mut f);
        assert_eq!(e, SecondeEtape { issue: Issue::Reverifiee("fait"), apres: deux_cookies(), sign_in: "reverification" });
        assert!(e.issue.reussie() && !e.issue.echec_compte());
        assert_eq!(e.issue.pour_interface(), "confirme");
        assert_eq!((f.injections, f.recharges, f.echeances.clone()), (0, 1, vec![REVERIFICATION_MAX_S]));
        for (mut f, attendu, compte) in [
            (Faux { boutique: Some((3, false)), ecoulee: Some(99), ..Faux::default() }, "pas_connecte", true),
            (Faux { boutique: Some((3, true)), cookies: nd(&[("EPIC_SSO", ".epicgames.com")]), ecoulee: Some(99), ..Faux::default() }, "sans_preuve", true),
            (Faux { ecoulee: Some(5), ..Faux::default() }, "muette", false),
            (Faux { hors: Some(2), ecoulee: Some(99), ..Faux::default() }, "hors_epic", true),
            (Faux { releve: Some(2), ecoulee: Some(99), ..Faux::default() }, "autre_page", true),
            (Faux { recharge_ko: true, ..Faux::default() }, "non_rechargee", true),
        ] {
            let e = reverifier(&mut f);
            assert_eq!(e.issue, Issue::Reverifiee(attendu));
            assert_eq!((e.issue.pour_interface(), e.issue.echec_compte(), e.issue.reussie()), ("a_verifier", compte, false), "{attendu}");
            assert_eq!((f.injections, e.sign_in), (0, "reverification"), "{attendu}");
        }
        // Les verdicts d'AVANT (le « pas connecté » qui a ouvert la revérification) sont vidés.
        let mut f = Faux { boutique: Some((0, false)), ecoulee: Some(4), ..Faux::default() };
        assert_eq!(reverifier(&mut f).issue, Issue::Reverifiee("muette"));
        // Les arrêts : toujours après le clic.
        for (mut f, code) in [
            (Faux { personne: Some(2), ecoulee: Some(99), ..Faux::default() }, "fenetre_de_la_personne"),
            (Faux { inter: Some((2, Interruption::Occupe(Occupation::Partie))), ecoulee: Some(99), ..Faux::default() }, "occupe"),
            (Faux { inter: Some((2, Interruption::AutreProfil)), ecoulee: Some(99), ..Faux::default() }, "autre_profil"),
            (Faux { fermee: Some(2), ecoulee: Some(99), ..Faux::default() }, "fermee"),
        ] {
            let e = reverifier(&mut f);
            assert_eq!((e.issue, e.apres), (Issue::InterrompuApresClic(code), None));
        }
        for r in REVERIFICATIONS {
            let i = Issue::Reverifiee(r);
            assert!(i.cause().chars().all(|x| x.is_ascii_lowercase() || x == '_' || x == ','), "{r}");
            assert_eq!(i.code(), "reverifiee");
            assert!(i.ecrit_un_releve());
            assert!(!journal("p1", &i, 3).contains('?'), "{r}");
        }
        assert_eq!(
            journal("p1", &Issue::Reverifiee("fait"), 9),
            "confirmation Epic (profil p1) : clic fait, boutique pas connectée malgré les deux cookies apparus ; revérification sans clic : fait, en 9 ms"
        );
        assert_eq!(Issue::Reverifiee("pas_connecte").cause(), "reverification_pas_connecte");
    }

    #[test]
    fn le_journal_du_sign_in_ne_dit_que_des_codes() {
        assert_eq!(
            journal("p1", &apres_sign_in(1, true, "fait", &[]), 20_000),
            "confirmation Epic (profil p1) : clic fait, boutique pas connectée ; « Sign in » vus 1 (où doc), clic oui, résultat fait, défis aucun, en 20000 ms"
        );
        assert_eq!(
            journal("p1", &apres_sign_in(2, false, "plusieurs", &[]), 5),
            "confirmation Epic (profil p1) : clic fait, boutique pas connectée ; « Sign in » vus 2 (où doc), clic non, résultat plusieurs, défis aucun, en 5 ms"
        );
        assert_eq!(
            journal("p1", &apres_sign_in(1, true, "defi", &["mdp", "code"]), 5),
            "confirmation Epic (profil p1) : clic fait, boutique pas connectée ; « Sign in » vus 1 (où doc), clic oui, résultat defi, défis mdp,code, en 5 ms"
        );
        assert_eq!(
            journal("p1", &Issue::ApresConnexion { boutons: 0, ou: "-", clic: None, issue: "muette", defis: vec![] }, 5),
            "confirmation Epic (profil p1) : clic fait, boutique pas connectée ; « Sign in » vus 0 (où -), clic inconnu, résultat muette, défis aucun, en 5 ms"
        );
        for c in ISSUES_CONNEXION {
            let i = apres_sign_in(1, true, c, &[]);
            assert!(i.cause().chars().all(|x| x.is_ascii_lowercase() || x == '_' || x == ','), "{c}");
            assert_eq!(i.code(), "apres_connexion");
            assert_eq!(i.reussie(), c == "fait", "{c}");
            assert_eq!(i.echec_compte(), c != "fait", "{c}");
            assert!(i.ecrit_un_releve());
            assert!(ISSUES_INTERFACE.contains(&i.pour_interface()));
        }
        assert_eq!(apres_sign_in(1, true, "defi", &["mdp"]).cause(), "connexion_defi,mdp");
        assert_eq!(journal("p1", &apres_sign_in(1, true, "inconnu", &[]), 1), "confirmation Epic (profil p1) : clic fait, boutique pas connectée ; « Sign in » vus 1 (où doc), clic oui, résultat ?, défis aucun, en 1 ms");
        let bizarre = Issue::ApresConnexion { boutons: 1, ou: "ailleurs", clic: Some(true), issue: "fait", defis: vec![] };
        assert!(journal("p1", &bizarre, 1).contains("(où -)"));
    }

    /// Relecture : une connexion qui n'a pas pris a sa cause à part (jamais « délai »), avec ou sans « Sign in ».
    #[test]
    fn une_connexion_qui_n_a_pas_pris_n_est_pas_un_delai() {
        for issue in ["pas_connecte", "retour_carte", "absent", "plusieurs", "hote"] {
            assert_eq!(apres_sign_in(1, true, issue, &[]).pour_interface(), "pas_reconnecte_sign_in", "{issue}");
            assert_eq!(apres_sign_in(1, false, issue, &[]).pour_interface(), "pas_reconnecte", "{issue}");
            assert_eq!(Issue::ApresConnexion { boutons: 0, ou: "-", clic: None, issue, defis: vec![] }.pour_interface(), "pas_reconnecte", "{issue}");
        }
        for issue in ["muette", "sans_preuve", "hors_epic", "non_injecte", "page_changee", "adresse"] {
            assert_eq!(apres_sign_in(1, true, issue, &[]).pour_interface(), "a_verifier", "{issue}");
        }
        for i in ISSUES_CONNEXION.iter().map(|c| apres_sign_in(1, true, c, &[])).chain(REVERIFICATIONS.iter().map(|r| Issue::Reverifiee(*r))) {
            assert_ne!(i.pour_interface(), "delai", "{i:?}");
        }
    }

    #[test]
    fn scripts_titres_et_navigation_seulement_chez_epic() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        let releve = format!("{PREFIXE_RELEVE}{}", serde_json::to_string(&page()).unwrap());
        let www = u("https://www.epicgames.com/id/login");
        let boutique = u("https://store.epicgames.com/en-US/");
        assert_eq!(titre_de_la_confirmation(Some(&www), &releve, PHASE_AVANT), Some(TitreConfirmation::Releve(page())));
        let clic = r#"FROGTEND-CLIC:{"k":"clique","d":[]}"#;
        assert_eq!(titre_de_la_confirmation(Some(&www), clic, PHASE_APRES), Some(TitreConfirmation::Clic(RetourClic { k: "clique".into(), d: vec![] })));
        // La boutique : « connecté » cru seulement APRÈS le clic, et seulement sur la boutique.
        assert_eq!(titre_de_la_confirmation(Some(&boutique), "FROGTEND:CONNECTE", PHASE_APRES), Some(TitreConfirmation::Boutique(true)));
        assert_eq!(titre_de_la_confirmation(Some(&boutique), "FROGTEND:CONNEXION", PHASE_APRES), Some(TitreConfirmation::Boutique(false)));
        assert_eq!(titre_de_la_confirmation(Some(&boutique), "FROGTEND:CONNECTE", PHASE_AVANT), None);
        assert_eq!(titre_de_la_confirmation(Some(&www), "FROGTEND:CONNECTE", PHASE_APRES), None);
        assert_eq!(titre_de_la_confirmation(Some(&boutique), "FROGTEND:OBTENU", PHASE_APRES), None);
        for non in ["https://evil.com/", "http://www.epicgames.com/id/login", "about:blank", "https://evilepicgames.com/", "https://store.epicgames.com.evil.com/"] {
            for titre in [releve.as_str(), clic, "FROGTEND:CONNECTE"] {
                assert_eq!(titre_de_la_confirmation(Some(&u(non)), titre, PHASE_APRES), None, "{non}");
            }
            assert_eq!(script_a_injecter(PHASE_APRES, Some(&u(non))), None, "{non}");
            assert_eq!(script_a_injecter(PHASE_AVANT, Some(&u(non))), None, "{non}");
        }
        assert_eq!(titre_de_la_confirmation(None, &releve, PHASE_AVANT), None);
        // Les scripts injectés au chargement : jamais le clic ; la vérification seulement sur la boutique, après.
        assert_eq!(script_a_injecter(PHASE_AVANT, Some(&www)), Some(Injection::Releve));
        assert_eq!(script_a_injecter(PHASE_AVANT, Some(&boutique)), Some(Injection::Releve));
        assert_eq!(script_a_injecter(PHASE_APRES, Some(&boutique)), Some(Injection::Verification));
        assert_eq!(script_a_injecter(PHASE_APRES, Some(&www)), Some(Injection::Releve));
        assert_eq!(script_a_injecter(PHASE_APRES, None), None);
        let drapeau = std::sync::atomic::AtomicBool::new(false);
        assert!(naviguer(&u("about:blank"), &drapeau) && naviguer(&www, &drapeau));
        assert!(!drapeau.load(std::sync::atomic::Ordering::SeqCst));
        assert!(!naviguer(&u("https://accounts.google.com/"), &drapeau));
        assert!(drapeau.load(std::sync::atomic::Ordering::SeqCst), "hors d'Epic : le drapeau est levé");
    }

    #[test]
    fn l_adresse_du_clic_est_exacte() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        assert!(adresse_de_clic(&u(ADRESSE_CONNEXION_EPIC)));
        assert!(adresse_de_clic(&u("https://www.epicgames.com/id/login")));
        // 0.284.0 : la page « switch-account » (vue chez Seb le 27/12 au soir).
        assert!(adresse_de_clic(&u("https://www.epicgames.com/id/login/switch-account")));
        assert!(adresse_de_clic(&u("https://www.epicgames.com/id/login/switch-account?redirectUrl=x")));
        for non in [
            "http://www.epicgames.com/id/login",
            "https://store.epicgames.com/id/login",
            "https://epicgames.com/id/login",
            "https://www.epicgames.com.evil.com/id/login",
            "https://www.epicgames.com/id/login/switch-account/",
            "https://www.epicgames.com/id/login/switch-accountx",
            "https://store.epicgames.com/id/login/switch-account",
            "http://www.epicgames.com/id/login/switch-account",
            "https://www.epicgames.com/fr/id/login/switch-account",
            "https://www.epicgames.com/fr/id/login",
            "https://www.epicgames.com/id/login/",
            "https://www.epicgames.com/id/loginx",
        ] {
            assert!(!adresse_de_clic(&u(non)), "{non}");
        }
    }

    #[test]
    fn la_decision_de_cliquer_seulement_sur_la_page_vue_chez_seb() {
        assert_eq!(cliquable(&page()), Ok(()));
        let en = RelevePage { t: "en".into(), l: "en".into(), ..page() };
        assert_eq!(cliquable(&en), Ok(()), "en anglais : la même forme (non vérifié chez Seb)");
        let id_login = RelevePage { c: "id_login".into(), ..page() };
        assert_eq!(cliquable(&id_login), Ok(()));
        // Une carte bouton (jamais vue chez Seb) avec chevron, seule cliquable, structure cohérente : permise.
        let bouton = RelevePage { ct: "button".into(), cr: vec!["svg".into(), "chevron".into()], st: vec!["d1:button,r-,t0,p1,s1,i0,e3,l0,x0,n0,o0".into()], sn: 1, ..page() };
        assert_eq!(cliquable(&bouton), Ok(()));
        let cas: Vec<(RelevePage, &str)> = vec![
            (RelevePage { h: "epic".into(), ..page() }, "hote"),
            (RelevePage { h: "store".into(), ..page() }, "hote"),
            (RelevePage { b: 1, ..page() }, "continuer"),
            (RelevePage { b: 1, r: vec!["submit".into()], k: 0, ct: "aucune".into(), cr: vec![], ..page() }, "continuer"),
            (RelevePage { pl: true, ..page() }, "prefixe"),
            (RelevePage { d: vec!["mdp".into()], ..page() }, "defi"),
            (RelevePage { d: vec!["talon".into()], ..page() }, "defi"),
            (RelevePage { d: vec!["saisie".into()], ..page() }, "defi"),
            (RelevePage { k: 0, ct: "aucune".into(), cr: vec![], ..page() }, "sans_carte"),
            (RelevePage { k: 0, ..page() }, "sans_carte"),
            (RelevePage { k: 2, ..page() }, "plusieurs_comptes"),
            (RelevePage { k: 9, ..page() }, "plusieurs_comptes"),
            (RelevePage { t: "aucun".into(), ..page() }, "titre"),
            (RelevePage { t: "aucun".into(), s: false, ..page() }, "titre"),
            (RelevePage { t: "en".into(), ..page() }, "langue"),
            (RelevePage { l: "autre".into(), ..page() }, "langue"),
            (RelevePage { s: false, ..page() }, "instable"),
            (RelevePage { rs: false, ..page() }, "instable"),
            (RelevePage { a: 0, ..page() }, "autre_compte"),
            (RelevePage { a: 2, ..page() }, "autre_compte"),
            (RelevePage { g: false, ..page() }, "sans_gerer"),
            (RelevePage { cn: false, ..page() }, "conteneur"),
            (RelevePage { c: "id_autre".into(), ..page() }, "chemin"),
            (RelevePage { c: "id_login_mfa".into(), ..page() }, "chemin"),
            (RelevePage { c: "autre".into(), ..page() }, "chemin"),
            // 0.285.0 (unicité) : un second cliquable, ou aucun compté.
            (RelevePage { u: 2, ..page() }, "plusieurs_cliquables"),
            (RelevePage { u: 9, ..page() }, "plusieurs_cliquables"),
            (RelevePage { u: 0, ..page() }, "plusieurs_cliquables"),
            // 0.285.0 : la carte doit être un bouton ou un rôle bouton, avec son chevron.
            (RelevePage { ct: "a".into(), ..page() }, "signature"),
            (RelevePage { ct: "aucune".into(), ..page() }, "signature"),
            (RelevePage { cr: vec![], ..page() }, "signature"),
            (RelevePage { cr: vec!["img".into(), "id".into()], ..page() }, "signature"),
            (RelevePage { cr: vec!["svg".into(), "id".into(), "testid".into()], ..page() }, "signature"),
            // 0.285.0 : la structure doit confirmer la carte (complète, un seul nœud cliquable, de la forme relevée).
            (RelevePage { st: vec![], sn: 0, ..page() }, "structure"),
            (RelevePage { sn: 13, ..page() }, "structure"),
            (RelevePage { st: STRUCTURE_REELLE[..11].iter().map(|n| n.to_string()).collect(), sn: 12, ..page() }, "structure"),
        ];
        for (r, attendu) in cas {
            assert_eq!(cliquable(&r), Err(attendu), "{r:?}");
            assert!(PAS_DE_CLIC.contains(&attendu));
        }
        // La visibilité de la page cachée ne décide pas (relevée seulement).
        assert_eq!(cliquable(&RelevePage { v: true, ..page() }), Ok(()));
        assert!(!PAS_DE_CLIC.contains(&"continuer_non_gere"));
        assert!(!PAS_DE_CLIC.contains(&"carte_non_verifiee"), "0.285.0 : la garde provisoire est levée");
        for c in ["sans_gerer", "plusieurs_cliquables", "structure"] {
            assert!(PAS_DE_CLIC.contains(&c));
            // Même message que « page inconnue » (rien n'a été touché ; renvoi au bouton « Confirmer mon compte Epic »).
            assert_eq!(Issue::PasDeClic(c).pour_interface(), "page_inconnue");
            assert_eq!(Issue::PasDeClic(c).cause(), c);
        }
    }

    /// 0.285.0 : la structure RÉELLE relevée chez Seb le 29/12, entrée telle quelle : valide, et elle confirme la carte ;
    /// le relevé complet de la vraie page (codes lus dans le titre) est cliquable.
    #[test]
    fn la_vraie_page_relevee_le_29_12_est_cliquable() {
        let st = structure_reelle();
        assert!(structure_valide(&st, 12));
        assert!(structure_de_la_carte(&st, 12));
        let json = format!(
            r#"{{"h":"www","c":"id_login_switch_account","pl":false,"q":true,"b":0,"r":[],"d":[],"l":"fr","s":true,"t":"fr","k":1,"u":1,"a":1,"g":true,"cn":true,"ct":"role","cr":["img","id","chevron"],"v":false,"rs":true,"st":{},"sn":12}}"#,
            serde_json::to_string(&st).unwrap()
        );
        let r = lire_titre_releve(&format!("{PREFIXE_RELEVE}{json}")).expect("le relevé de la vraie page");
        assert_eq!(r, RelevePage { c: "id_login_switch_account".into(), ..page() });
        assert_eq!(cliquable(&r), Ok(()));
        // Le relevé tel que la 0.284.0 l'a rendu chez Seb (sans carte : le chevron est une image) : jamais cliquable.
        assert_eq!(cliquable(&RelevePage { k: 0, u: 0, ct: "aucune".into(), cr: vec![], ..page() }), Err("sans_carte"));
    }

    /// 0.285.0 : la revérification de la carte par la structure, nœud par nœud.
    #[test]
    fn la_structure_confirme_une_seule_carte() {
        let avec = |remplace: &[(usize, &str)], ajoute: &[&str]| {
            let mut st = structure_reelle();
            for (i, n) in remplace {
                st[*i] = n.to_string();
            }
            st.extend(ajoute.iter().map(|n| n.to_string()));
            let sn = u8::try_from(st.len()).unwrap();
            structure_de_la_carte(&st, sn)
        };
        assert!(avec(&[], &[]));
        // Un second cliquable, sous toutes ses formes : refusé.
        for intrus in [
            "d1:a,r-,t0,p1,s1,i0,e2,l0,x0,n1,o0",
            "d1:button,r-,t0,p1,s1,i0,e1,l0,x0,n0,o0",
            "d1:div,rbutton,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:span,rlink,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,r-,t1,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o1",
        ] {
            assert!(!avec(&[], &[intrus]), "{intrus}");
        }
        // Un cliquable DANS la carte (le chevron devenu un bouton) : deux cliquables.
        assert!(!avec(&[(7, "d3:button,r-,t0,p1,s0,i1,e1,l0,x0,n0,o0")], &[]));
        // La carte : 2 ou 4 enfants, ou sans image ni svg : refusée.
        assert!(!avec(&[(1, "d2:div,rbutton,t1,p1,s0,i1,e2,l1,x0,n1,o0")], &[]));
        assert!(!avec(&[(1, "d2:div,rbutton,t1,p1,s0,i1,e4,l1,x0,n1,o0")], &[]));
        assert!(!avec(&[(1, "d2:div,rbutton,t1,p1,s0,i0,e3,l1,x0,n1,o0")], &[]));
        // Un chevron en svg : permis.
        assert!(avec(&[(1, "d2:div,rbutton,t1,p1,s1,i0,e3,l1,x0,n1,o0")], &[]));
        // Une structure incomplète (plus de nœuds comptés que décrits) ou invalide : refusée.
        assert!(!structure_de_la_carte(&structure_reelle(), 13));
        assert!(!structure_de_la_carte(&structure_reelle()[..2], 1));
        let mut faux = structure_reelle();
        faux[2] = "Seb".into();
        assert!(!structure_de_la_carte(&faux, 12));
        assert!(!structure_de_la_carte(&[], 0));
    }

    /// 0.284.0 (relecture de sécurité I1 e), repris en 0.285.0 : les scénarios S1 à S4, tels que le relevé les rend (codes
    /// repris du test jsdom « les scénarios S1 à S4 », epic-clic-script.test.ts), sur switch-account avec la VRAIE carte :
    /// S1 (« Retour » à icône, en lien) refusé par l'unicité, et seul (sans la vraie carte) par la forme ; S2 par « gérer » ;
    /// S3 et S4 par « Continuer ».
    #[test]
    fn les_scenarios_s1_a_s4_de_la_relecture() {
        let s1 = RelevePage { b: 0, k: 1, u: 2, g: true, ..page() };
        let s1_seul = RelevePage { k: 0, u: 1, ct: "aucune".into(), cr: vec![], ..page() };
        let s2 = RelevePage { k: 1, u: 2, g: false, ..page() };
        let s3 = RelevePage { b: 1, r: vec!["id".into(), "submit".into()], k: 1, u: 2, ..page() };
        let s4 = RelevePage { b: 1, r: vec!["id".into()], k: 1, u: 2, ..page() };
        assert_eq!(cliquable(&s1), Err("plusieurs_cliquables"));
        assert_eq!(cliquable(&s1_seul), Err("sans_carte"));
        assert_eq!(cliquable(&s2), Err("sans_gerer"));
        assert_eq!(cliquable(&s3), Err("continuer"));
        assert_eq!(cliquable(&s4), Err("continuer"));
    }

    #[test]
    fn la_pause_naturelle_entre_2_5_et_4_5_s_par_tranches() {
        assert_eq!(delai_humain_ms(0), 2500);
        assert_eq!(delai_humain_ms(2000), 4500);
        assert_eq!(delai_humain_ms(2001), 2500);
        assert_eq!(delai_humain_ms(u64::MAX), 2500 + u64::MAX % 2001);
        for a in [1u64, 77, 1999, 123_456_789, u64::MAX - 3] {
            assert!((2500..=4500).contains(&delai_humain_ms(a)), "{a}");
        }
        assert_eq!(tranches(2500), 10);
        assert_eq!(tranches(2501), 11);
        assert_eq!(tranches(4500), 18);
        assert_eq!(TRANCHE_MS, 250);
    }

    /// Le faux suivi : chaque repère devient vrai au tour donné (`None` : jamais) ; le relevé, le retour du clic et la
    /// boutique ne sont rendus qu'UNE fois (comme un canal).
    #[derive(Default)]
    struct Faux {
        tour: u32,
        releve: Option<u32>,
        releve_d: Vec<String>,
        clic: Option<(u32, RetourClic)>,
        boutique: Option<(u32, bool)>,
        hors: Option<u32>,
        personne: Option<u32>,
        inter: Option<(u32, Interruption)>,
        fermee: Option<u32>,
        adresse_ko: Option<u32>,
        ecoulee: Option<u32>,
        echeances: Vec<u64>,
        interrogee: std::cell::Cell<u32>,
        /// Relecture l3 : la fenêtre se dit fermée à partir du N-ième appel de `fermee()` (une course entre deux lectures).
        fermee_apres_appels: Option<u32>,
        appels_fermee: std::cell::Cell<u32>,
        /// 0.285.0 : le relevé rendu après « Sign in » porte ce titre (« aucun » : une page inconnue).
        releve_t: Option<String>,
        connexion: Option<(u32, RetourConnexion)>,
        boutique_ko: Option<u32>,
        injection_ko: bool,
        injections: u32,
        cookies: Option<Vec<(String, String)>>,
        /// Relecture I2 : le rechargement de la boutique échoue ; le nombre de rechargements.
        recharge_ko: bool,
        recharges: u32,
    }

    fn au(t: u32, quand: Option<u32>) -> bool {
        quand.is_some_and(|q| t >= q)
    }

    impl SuiviReleve for Faux {
        fn releve(&mut self) -> Option<RelevePage> {
            if !au(self.tour, self.releve) {
                return None;
            }
            self.releve = None;
            Some(RelevePage { d: self.releve_d.clone(), t: self.releve_t.clone().unwrap_or_else(|| "fr".into()), ..page() })
        }
        fn clic(&mut self) -> Option<RetourClic> {
            if !au(self.tour, self.clic.as_ref().map(|c| c.0)) {
                return None;
            }
            self.clic.take().map(|c| c.1)
        }
        fn boutique(&mut self) -> Option<bool> {
            if !au(self.tour, self.boutique.map(|b| b.0)) {
                return None;
            }
            self.boutique.take().map(|b| b.1)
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
            self.appels_fermee.set(self.appels_fermee.get() + 1);
            au(self.tour, self.fermee) || self.fermee_apres_appels.is_some_and(|n| self.appels_fermee.get() >= n)
        }
        fn adresse_de_clic(&self) -> bool {
            !au(self.tour, self.adresse_ko)
        }
        fn ecoulee(&self) -> bool {
            au(self.tour, self.ecoulee)
        }
        fn echeance(&mut self, secondes: u64) {
            self.echeances.push(secondes);
        }
        async fn attendre(&mut self) {
            self.tour += 1;
        }
        fn connexion(&mut self) -> Option<RetourConnexion> {
            if !au(self.tour, self.connexion.as_ref().map(|c| c.0)) {
                return None;
            }
            self.connexion.take().map(|c| c.1)
        }
        fn adresse_boutique(&self) -> bool {
            !au(self.tour, self.boutique_ko)
        }
        fn injecter_connexion(&mut self) -> bool {
            self.injections += 1;
            !self.injection_ko
        }
        async fn noms_cookies(&self) -> Option<Vec<(String, String)>> {
            self.cookies.clone()
        }
        fn recharger_boutique(&mut self) -> bool {
            self.recharges += 1;
            !self.recharge_ko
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
        let mut f = Faux { inter: Some((5, Interruption::Occupe(Occupation::Partie))), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(suivre(&mut f), Issue::Occupe(Occupation::Partie));
        assert_eq!(f.interrogee.get(), 6);
        let mut f = Faux { inter: Some((2, Interruption::AutreProfil)), fermee: Some(2), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(suivre(&mut f), Issue::AutreProfil);
        assert_eq!(suivre(&mut Faux { personne: Some(0), fermee: Some(0), ecoulee: Some(0), ..Faux::default() }), Issue::FenetreDeLaPersonne);
        assert!(matches!(suivre(&mut Faux { releve: Some(0), personne: Some(0), ..Faux::default() }), Issue::Releve(_)));
    }

    fn delai(f: &mut Faux, n: u32) -> Result<(), Issue> {
        tauri::async_runtime::block_on(attendre_le_delai(f, n, Cible::Carte))
    }

    /// La pause : n tranches, les arrêts relus AVANT CHAQUE tranche et juste avant le clic.
    /// Relecture l3 : la fenêtre fermée (ou celle de la personne ouverte) ENTRE deux lectures n'est pas une page inconnue.
    #[test]
    fn une_adresse_fausse_relit_la_fenetre_avant_de_conclure() {
        assert_eq!(delai(&mut Faux { adresse_ko: Some(0), fermee_apres_appels: Some(2), ..Faux::default() }, 3), Err(Issue::Fermee));
        assert_eq!(delai(&mut Faux { adresse_ko: Some(0), personne: Some(0), ..Faux::default() }, 3), Err(Issue::FenetreDeLaPersonne));
        assert_eq!(delai(&mut Faux { adresse_ko: Some(0), ..Faux::default() }, 3), Err(Issue::PasDeClic("adresse")), "vraiment ailleurs : pas de clic");
    }

    /// Relecture l3 : la personne qui ouvre sa fenêtre pendant la lecture de l'adresse gagne aussi.
    #[test]
    fn une_adresse_fausse_relit_la_fenetre_de_la_personne() {
        struct Course(std::cell::Cell<u32>);
        impl SuiviReleve for Course {
            fn releve(&mut self) -> Option<RelevePage> {
                None
            }
            fn clic(&mut self) -> Option<RetourClic> {
                None
            }
            fn boutique(&mut self) -> Option<bool> {
                None
            }
            fn hors_epic(&self) -> bool {
                false
            }
            fn fenetre_de_la_personne(&self) -> bool {
                self.0.set(self.0.get() + 1);
                self.0.get() >= 2
            }
            async fn interruption(&self) -> Option<Interruption> {
                None
            }
            fn fermee(&self) -> bool {
                false
            }
            fn adresse_de_clic(&self) -> bool {
                false
            }
            fn ecoulee(&self) -> bool {
                false
            }
            fn echeance(&mut self, _: u64) {}
            async fn attendre(&mut self) {}
            fn connexion(&mut self) -> Option<RetourConnexion> {
                None
            }
            fn adresse_boutique(&self) -> bool {
                false
            }
            fn injecter_connexion(&mut self) -> bool {
                false
            }
            async fn noms_cookies(&self) -> Option<Vec<(String, String)>> {
                None
            }
            fn recharger_boutique(&mut self) -> bool {
                false
            }
        }
        let mut c = Course(std::cell::Cell::new(0));
        assert_eq!(tauri::async_runtime::block_on(arrets_avant_clic(&mut c, Cible::Carte)), Err(Issue::FenetreDeLaPersonne));
    }

    /// Relecture l4 : hors des tests, ce module ne crée jamais de dossier en cascade (seul `gratuits`, par `create_dir`).
    #[test]
    fn aucune_creation_de_dossier_en_cascade() {
        let source = include_str!("epic_confirmation.rs").replace("\r\n", "\n");
        let code = &source[..source.find("#[cfg(test)]").unwrap()];
        assert!(!code.contains("create_dir_all(") && !code.contains("ecrire_json_atomique("));
        assert_eq!(code.matches("std::fs::create_dir(&g)").count(), 1);
    }

    /// Relecture I2 : les plafonds des attentes, épinglés.
    #[test]
    fn les_plafonds_des_attentes() {
        assert_eq!(ATTENTE_MAX_S, 45);
        assert_eq!(APRES_CLIC_MAX_S, 30);
        assert_eq!(APRES_CONNEXION_MAX_S, 30);
        assert_eq!(TENTATIVE_MAX_S, 120);
        // 0.285.0 : relevé, pause, clic sur la carte, pause, « Sign in » : tout tient sous le plafond.
        assert!(ATTENTE_MAX_S + APRES_CLIC_MAX_S + 2 * DELAI_MAX_MS.div_ceil(1000) + APRES_CONNEXION_MAX_S + 1 <= TENTATIVE_MAX_S);
        // Relecture I2 : relevé, pause, clic sur la carte, revérification : sous le plafond aussi.
        assert_eq!(REVERIFICATION_MAX_S, 20);
        assert!(ATTENTE_MAX_S + APRES_CLIC_MAX_S + DELAI_MAX_MS.div_ceil(1000) + REVERIFICATION_MAX_S + 1 <= TENTATIVE_MAX_S);
        assert_eq!(VIDAGE_MAX, 50);
    }

    #[test]
    fn la_pause_relit_les_arrets_a_chaque_tranche() {
        let mut f = Faux::default();
        assert_eq!(delai(&mut f, 14), Ok(()));
        assert_eq!(f.tour, 14, "14 tranches de 250 ms, pas un seul sommeil");
        assert_eq!(f.interrogee.get(), 15, "profil et partie relus avant chaque tranche ET juste avant le clic");
        for (mut f, attendu) in [
            (Faux { personne: Some(3), ..Faux::default() }, Issue::FenetreDeLaPersonne),
            (Faux { inter: Some((4, Interruption::Occupe(Occupation::Taodbox))), ..Faux::default() }, Issue::Occupe(Occupation::Taodbox)),
            (Faux { inter: Some((1, Interruption::AutreProfil)), ..Faux::default() }, Issue::AutreProfil),
            (Faux { fermee: Some(5), ..Faux::default() }, Issue::Fermee),
            (Faux { hors: Some(2), ..Faux::default() }, Issue::HorsEpic),
            (Faux { releve: Some(6), ..Faux::default() }, Issue::PasDeClic("page_changee")),
            (Faux { adresse_ko: Some(7), ..Faux::default() }, Issue::PasDeClic("adresse")),
        ] {
            assert_eq!(delai(&mut f, 10), Err(attendu.clone()), "{attendu:?}");
            assert!(f.tour < 10, "{attendu:?} : arrêté tout de suite");
        }
        // Juste avant le clic (après la dernière tranche) : un arrêt compte encore.
        assert_eq!(delai(&mut Faux { personne: Some(10), ..Faux::default() }, 10), Err(Issue::FenetreDeLaPersonne));
        assert_eq!(delai(&mut Faux { releve: Some(10), ..Faux::default() }, 10), Err(Issue::PasDeClic("page_changee")));
        // La personne gagne sur tout le reste.
        assert_eq!(delai(&mut Faux { personne: Some(0), releve: Some(0), adresse_ko: Some(0), ..Faux::default() }, 10), Err(Issue::FenetreDeLaPersonne));
    }

    fn apres(f: &mut Faux) -> ApresClic {
        tauri::async_runtime::block_on(suivre_apres_clic(f))
    }

    #[test]
    fn apres_le_clic_le_premier_defi_arrete_tout() {
        let rc = |k: &str, d: &[&str]| RetourClic { k: k.into(), d: d.iter().map(|x| x.to_string()).collect() };
        assert_eq!(apres(&mut Faux { clic: Some((0, rc("clique", &[]))), boutique: Some((3, true)), ecoulee: Some(99), ..Faux::default() }), ApresClic::Boutique(true));
        assert_eq!(apres(&mut Faux { boutique: Some((1, false)), ecoulee: Some(99), ..Faux::default() }), ApresClic::Boutique(false));
        assert_eq!(apres(&mut Faux { clic: Some((2, rc("defi", &["mdp"]))), boutique: Some((2, true)), ecoulee: Some(99), ..Faux::default() }), ApresClic::Defi(vec!["mdp".into()]), "le défi passe avant tout");
        let mut f = Faux { releve: Some(2), releve_d: vec!["hcaptcha".into()], boutique: Some((2, true)), ecoulee: Some(99), ..Faux::default() };
        assert_eq!(apres(&mut f), ApresClic::Defi(vec!["hcaptcha".into()]), "le relevé d'une nouvelle page : ses défis comptent");
        assert_eq!(f.tour, 2, "fermeture tout de suite, sans attendre l'échéance");
        assert_eq!(apres(&mut Faux { releve: Some(1), boutique: Some((3, true)), ecoulee: Some(99), ..Faux::default() }), ApresClic::Boutique(true), "une page d'Epic sans défi : on attend");
        assert_eq!(apres(&mut Faux { clic: Some((0, rc("refus", &[]))), ecoulee: Some(99), ..Faux::default() }), ApresClic::Refuse("refus".into()));
        assert_eq!(apres(&mut Faux { clic: Some((0, rc("change", &[]))), ecoulee: Some(99), ..Faux::default() }), ApresClic::Refuse("change".into()));
        assert_eq!(apres(&mut Faux { personne: Some(1), ecoulee: Some(99), ..Faux::default() }), ApresClic::Interrompu(Issue::FenetreDeLaPersonne));
        assert_eq!(apres(&mut Faux { inter: Some((1, Interruption::AutreProfil)), ecoulee: Some(99), ..Faux::default() }), ApresClic::Interrompu(Issue::AutreProfil));
        assert_eq!(apres(&mut Faux { fermee: Some(1), ecoulee: Some(99), ..Faux::default() }), ApresClic::Interrompu(Issue::Fermee));
        assert_eq!(apres(&mut Faux { hors: Some(1), ecoulee: Some(99), ..Faux::default() }), ApresClic::HorsEpic, "jamais confondu avec le délai");
        assert_eq!(apres(&mut Faux { hors: Some(3), ecoulee: Some(3), ..Faux::default() }), ApresClic::HorsEpic);
        assert_eq!(interrompu_apres_clic(&Issue::FenetreDeLaPersonne), Issue::InterrompuApresClic("fenetre_de_la_personne"));
        assert_eq!(interrompu_apres_clic(&Issue::AutreProfil), Issue::InterrompuApresClic("autre_profil"));
        assert_eq!(interrompu_apres_clic(&Issue::Occupe(Occupation::Partie)), Issue::InterrompuApresClic("occupe"));
        assert_eq!(interrompu_apres_clic(&Issue::Fermee), Issue::InterrompuApresClic("fermee"));
        assert!(!Issue::InterrompuApresClic("autre_profil").ecrit_un_releve(), "jamais chez un autre profil");
        assert!(Issue::InterrompuApresClic("occupe").ecrit_un_releve());
        assert_eq!(apres(&mut Faux { ecoulee: Some(5), ..Faux::default() }), ApresClic::Muet);
    }

    #[test]
    fn l_issue_rendue_a_l_interface_est_une_liste_fermee() {
        let cas = [
            (Issue::Confirme, "confirme"),
            (Issue::DefiApresClic(vec!["mdp".into()]), "defi"),
            (Issue::PasDeClic("defi"), "defi"),
            (Issue::PasDeClic("plusieurs_comptes"), "plusieurs_comptes"),
            (Issue::PasDeClic("instable"), "delai"),
            (Issue::Muette, "delai"),
            (Issue::SansPreuve { vu: None, apparus: vec![] }, "delai"),
            (Issue::SansPreuve { vu: Some(true), apparus: vec![] }, "delai"),
            (Issue::PasDeClic("sans_carte"), "page_inconnue"),
            (Issue::PasDeClic("titre"), "page_inconnue"),
            (Issue::PasDeClic("page_changee"), "page_inconnue"),
            (Issue::ClicRefuse("refus".into()), "page_inconnue"),
            (Issue::HorsEpic, "page_inconnue"),
            (Issue::Occupe(Occupation::Partie), "reporte"),
            (Issue::FenetreDeLaPersonne, "reporte"),
            (Issue::AutreProfil, "reporte"),
            (Issue::Fermee, "reporte"),
            (Issue::NonTente(Decision::Coupe), "coupe"),
            (Issue::NonTente(Decision::DejaFait), "non_tente"),
            (Issue::NonTente(Decision::TropRecent), "non_tente"),
            (Issue::NonTente(Decision::Illisible), "non_tente"),
            (Issue::SansSouvenir, "sans_souvenir"),
            (Issue::PasDeNavigateur, "non_tente"),
            (Issue::NonNote, "non_tente"),
            (Issue::FenetreImpossible, "non_tente"),
            (Issue::CookiesIllisibles, "non_tente"),
            (Issue::DejaConnecte, "deja_connecte"),
            (Issue::InterrompuApresClic("occupe"), "interrompu"),
            (Issue::SansPreuve { vu: None, apparus: vec!["EPIC_SSO".into(), "EPIC_BEARER_TOKEN".into()] }, "a_verifier"),
            (Issue::HorsEpicApresClic, "page_inconnue"),
            (Issue::PasDeClic("continuer"), "page_inconnue"),
            (Issue::ClicNonInjecte, "non_tente"),
            (Issue::ConnexionPartielle, "non_tente"),
            // 0.285.0 : l'étape « Sign in » : la réussite à part, un défi, le reste « à vérifier » (jamais une réussite).
            (apres_sign_in(1, true, "fait", &[]), "fait_apres_connexion"),
            (sans_sign_in("fait"), "confirme"),
            (Issue::Reverifiee("fait"), "confirme"),
            (apres_sign_in(1, true, "defi", &["mdp"]), "defi"),
            (apres_sign_in(1, true, "pas_connecte", &[]), "pas_reconnecte_sign_in"),
            (apres_sign_in(1, true, "retour_carte", &[]), "pas_reconnecte_sign_in"),
            (apres_sign_in(2, false, "plusieurs", &[]), "pas_reconnecte"),
            (apres_sign_in(1, true, "muette", &[]), "a_verifier"),
            (Issue::Reverifiee("pas_connecte"), "a_verifier"),
            (Issue::SansPreuve { vu: Some(false), apparus: vec![] }, "pas_reconnecte"),
            (Issue::SansPreuve { vu: Some(false), apparus: vec!["EPIC_SSO".into(), "EPIC_BEARER_TOKEN".into()] }, "a_verifier"),
        ];
        for (i, attendu) in &cas {
            assert_eq!(i.pour_interface(), *attendu, "{i:?}");
            assert!(ISSUES_INTERFACE.contains(attendu));
        }
        for code in ISSUES_INTERFACE {
            assert!(cas.iter().any(|(_, c)| *c == code), "{code} : jamais rendu ?");
        }
        // La MÊME liste fermée que l'interface (leçon du 21/12).
        let ts = include_str!("../../src/lib/boutiques/gratuits.svelte.ts").replace("\r\n", "\n");
        let debut = ts.find("export const ISSUES_CONFIRMATION_EPIC = [").expect("la liste de l'interface");
        let bloc = &ts[debut..debut + ts[debut..].find("] as const;").expect("fin de la liste")];
        let lus: Vec<String> = bloc["export const ISSUES_CONFIRMATION_EPIC = [".len()..]
            .split(',')
            .map(|c| c.trim().trim_matches('\'').to_string())
            .filter(|c| !c.is_empty())
            .collect();
        assert_eq!(lus, ISSUES_INTERFACE);
    }

    fn titre(json: &str) -> String {
        format!("{PREFIXE_RELEVE}{json}")
    }

    #[test]
    fn le_releve_ne_passe_que_des_codes_de_la_liste() {
        let ok = serde_json::to_string(&page()).unwrap();
        let r = lire_titre_releve(&titre(&ok)).expect("relevé valide");
        assert_eq!(r, page());
        let modifie = |cle: &str, valeur: serde_json::Value| {
            let mut v: serde_json::Value = serde_json::from_str(&ok).unwrap();
            v[cle] = valeur;
            v.to_string()
        };
        for faux in [
            modifie("h", "evil.com".into()),
            modifie("c", "/id/login".into()),
            modifie("b", 10.into()),
            modifie("r", serde_json::json!(["Continuer"])),
            modifie("d", serde_json::json!(["seb@exemple.fr"])),
            modifie("d", serde_json::json!(["mdp", "mdp"])),
            modifie("l", "de".into()),
            modifie("t", "Ravis de vous retrouver".into()),
            modifie("t", "".into()),
            modifie("k", 10.into()),
            modifie("u", 10.into()),
            modifie("cr", serde_json::json!(["chevron", "chevron"])),
            modifie("a", 10.into()),
            modifie("ct", "div".into()),
            modifie("cr", serde_json::json!(["Seb"])),
            modifie("cr", serde_json::json!(["svg", "svg"])),
            modifie("b", (-1).into()),
            modifie("nom", "Seb".into()),
            // 0.284.0 : la structure : jamais un texte, une classe, un champ de trop, un nœud trop profond, trop de nœuds.
            modifie("st", serde_json::json!(["Seb"])),
            modifie("st", serde_json::json!(["d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0,Seb"])),
            modifie("st", serde_json::json!(["d1:carte,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0"])),
            modifie("st", serde_json::json!(["d9:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0"])),
            modifie("st", serde_json::json!(vec!["d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0"; NOEUDS_MAX + 1])),
            modifie("st", serde_json::json!("d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0")),
            modifie("sn", 100.into()),
            r#"{"h":"www","c":"id_login","pl":false,"q":false,"b":0,"r":[],"d":[],"l":"fr","s":true}"#.to_string(),
            "pas du json".to_string(),
        ] {
            assert_eq!(lire_titre_releve(&titre(&faux)), None, "{faux}");
        }
        assert_eq!(lire_titre_releve(&ok), None, "sans le préfixe");
        assert_eq!(lire_titre_releve(&format!("FROGTEND:{ok}")), None);
        assert_eq!(lire_titre_releve(&titre(&format!("{ok}{}", " ".repeat(TITRE_MAX)))), None, "trop long");
    }

    /// Le relevé le PLUS LONG (toutes les listes pleines, compteurs à 9, codes les plus longs) tient sous la borne : un
    /// vrai relevé n'est jamais refusé en silence.
    #[test]
    fn le_releve_maximal_tient_sous_la_borne() {
        let plus_long = |l: &[&str]| l.iter().max_by_key(|c| c.len()).unwrap().to_string();
        let tout = |l: &[&str]| l.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let max = RelevePage {
            h: plus_long(&HOTES),
            c: plus_long(&CHEMINS),
            pl: false,
            q: false,
            b: BOUTONS_MAX,
            r: tout(&REPERES_BOUTON),
            d: tout(&DEFIS),
            l: plus_long(&LANGUES),
            s: false,
            t: plus_long(&TITRES),
            k: BOUTONS_MAX,
            u: BOUTONS_MAX,
            a: BOUTONS_MAX,
            g: false,
            cn: false,
            ct: plus_long(&BALISES_CARTE),
            cr: tout(&REPERES_CARTE),
            v: false,
            rs: false,
            st: vec![noeud_le_plus_long(); NOEUDS_MAX],
            sn: NOEUDS_COMPTES_MAX,
        };
        let json = serde_json::to_string(&max).unwrap();
        assert!(json.len() < TITRE_MAX, "{} caractères", json.len());
        assert_eq!(lire_titre_releve(&titre(&json)), Some(max));
        assert_eq!(TITRE_MAX, 2600);
    }

    /// Le nœud le plus long possible (balise et rôle les plus longs, profondeur 8, tous les bits à 1, 9 enfants).
    fn noeud_le_plus_long() -> String {
        let plus_long = |l: &[&str]| l.iter().max_by_key(|c| c.len()).unwrap().to_string();
        format!("d{PROFONDEUR_MAX}:{},r{},t1,p1,s1,i1,e9,l1,x1,n1,o1", plus_long(&BALISES_NOEUD), plus_long(&ROLES_NOEUD))
    }

    /// 0.284.0 : un nœud de la structure n'a qu'UNE forme : codes des listes fermées, bits, profondeur 1 à 8.
    #[test]
    fn un_noeud_de_la_structure_n_a_qu_une_forme() {
        let n = noeud_le_plus_long();
        assert!(noeud_valide(&n), "{n}");
        assert_eq!(n.len(), 47);
        assert!(n.len() <= NOEUD_MAX);
        for b in BALISES_NOEUD {
            for r in ROLES_NOEUD {
                let n = format!("d1:{b},r{r},t0,p1,s0,i1,e0,l1,x0,n1,o0");
                assert!(noeud_valide(&n), "{n}");
            }
        }
        for d in 1..=8 {
            assert!(noeud_valide(&format!("d{d}:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0")));
        }
        for e in 0..=9 {
            assert!(noeud_valide(&format!("d1:div,r-,t0,p0,s0,i0,e{e},l0,x0,n0,o0")));
        }
        for faux in [
            "",
            "d0:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d9:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d10:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d+1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "x1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:DIV,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:carte-compte,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,rbutton2,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,-,t0,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,r-,t2,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,r-,p0,t0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,r-,t0,p0,s0,i0,e10,l0,x0,n0,o0",
            "d1:div,r-,t0,p0,s0,i0,ex,l0,x0,n0,o0",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0,",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0,Seb",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,oSeb",
            // Relecture M1 : un bit qui commence par sa lettre et finit par 0 ou 1, mais porte autre chose entre les deux.
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,oSeb1",
            "d1:div,r-,t0,p0,s0,i0,e0,lSeb0,x0,n0,o0",
            "d1:div,r-,tSeb1,p0,s0,i0,e0,l0,x0,n0,o0",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0 ",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0:n0,o0",
            "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0é",
            "d1:div,r-,t0,p0,s0,i0,e٣,l0,x0,n0,o0",
        ] {
            assert!(!noeud_valide(faux), "{faux}");
        }
        assert!(!noeud_valide(&format!("d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0{}", "0".repeat(NOEUD_MAX))));
        // La structure : 40 nœuds au plus, chacun valide, un compte entre leur nombre et 99.
        let un = "d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0".to_string();
        assert!(structure_valide(&[], 0));
        assert!(structure_valide(&vec![un.clone(); NOEUDS_MAX], NOEUDS_COMPTES_MAX));
        assert!(structure_valide(&vec![un.clone(); 3], 3));
        assert!(!structure_valide(&vec![un.clone(); NOEUDS_MAX + 1], NOEUDS_COMPTES_MAX));
        assert!(!structure_valide(&vec![un.clone(); 3], 2), "un compte plus petit que les nœuds décrits");
        assert!(!structure_valide(&[], NOEUDS_COMPTES_MAX + 1));
        assert!(!structure_valide(&[un, "Seb".into()], 2));
    }

    /// 0.284.0 : la ligne dédiée à la structure (quand le conteneur existe) : profil, nombres, codes seulement.
    #[test]
    fn la_ligne_de_la_structure_ne_dit_que_des_codes() {
        let st = vec!["d1:div,r-,t0,p0,s1,i0,e1,l0,x0,n0,o0".to_string(), "d2:div,r-,t1,p1,s1,i1,e4,l0,x0,n0,o0".to_string()];
        let r = RelevePage { k: 0, ct: "aucune".into(), cr: vec![], st, sn: 2, ..page() };
        let sans = RelevePage { st: vec![], sn: 0, ..page() };
        assert_eq!(
            journal_structure("p1", &r).as_deref(),
            Some("structure de la confirmation Epic (profil p1) : nœuds décrits 2, comptés 2, d1:div,r-,t0,p0,s1,i0,e1,l0,x0,n0,o0 ; d2:div,r-,t1,p1,s1,i1,e4,l0,x0,n0,o0")
        );
        assert_eq!(journal_structure("p1", &sans).as_deref(), Some("structure de la confirmation Epic (profil p1) : nœuds décrits 0, comptés 0, aucun"));
        assert_eq!(journal_structure("p1", &RelevePage { cn: false, ..page() }), None, "sans conteneur : aucune ligne");
        // Un nœud hors de sa forme (jamais arrivé jusque-là : le titre est refusé) ne s'écrirait jamais.
        let r = RelevePage { st: vec!["Seb s***@exemple.fr".into()], sn: 1, ..page() };
        assert_eq!(journal_structure("p1", &r).as_deref(), Some("structure de la confirmation Epic (profil p1) : nœuds décrits 1, comptés 1, ?"));
        let r = RelevePage { st: vec!["d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0".into(); NOEUDS_MAX + 5], sn: 200, ..page() };
        let l = journal_structure("p1", &r).unwrap();
        assert!(l.starts_with(&format!("structure de la confirmation Epic (profil p1) : nœuds décrits {NOEUDS_MAX}, comptés {NOEUDS_COMPTES_MAX}, ")), "{l}");
    }

    #[test]
    fn le_retour_du_clic_ne_passe_que_des_codes_de_la_liste() {
        let c = |j: &str| lire_titre_clic(&format!("{PREFIXE_CLIC}{j}"));
        assert_eq!(c(r#"{"k":"clique","d":[]}"#), Some(RetourClic { k: "clique".into(), d: vec![] }));
        assert_eq!(c(r#"{"k":"defi","d":["mdp","talon"]}"#), Some(RetourClic { k: "defi".into(), d: vec!["mdp".into(), "talon".into()] }));
        for faux in [r#"{"k":"cliqué","d":[]}"#, r#"{"k":"clique","d":["Seb"]}"#, r#"{"k":"clique","d":[],"nom":"x"}"#, r#"{"k":"clique"}"#, "x"] {
            assert_eq!(c(faux), None, "{faux}");
        }
        assert_eq!(lire_titre_clic(r#"{"k":"clique","d":[]}"#), None, "sans le préfixe");
        assert_eq!(c(&format!(r#"{{"k":"clique","d":[]{}}}"#, " ".repeat(200))), None, "trop long");
    }

    #[test]
    fn le_journal_ne_dit_que_des_codes_et_des_nombres() {
        assert_eq!(
            journal("p1", &Issue::Releve(page()), 3600),
            "relevé de la confirmation Epic (profil p1) : hôte www, chemin id_login, préfixe de langue non, requête oui, boutons « Continuer » 0, repères aucun, défis aucun, langue fr, page stable oui, titre fr, cartes 1, « autre compte » 1, « gérer » oui, conteneur oui, carte role, repères de la carte img,id,chevron, page visible non, document complet oui, en 3600 ms"
        );
        assert_eq!(journal("p1", &Issue::Confirme, 9000), "confirmation Epic (profil p1) : clic fait, connexion prouvée (EPIC_SSO, EPIC_BEARER_TOKEN), en 9000 ms");
        assert_eq!(journal("p1", &Issue::PasDeClic("plusieurs_comptes"), 4000), "confirmation Epic (profil p1) : pas de clic (plusieurs_comptes), en 4000 ms");
        assert_eq!(journal("p1", &Issue::DefiApresClic(vec!["mdp".into()]), 1), "confirmation Epic (profil p1) : clic fait, défi après le clic (mdp), en 1 ms");
        assert_eq!(
            journal("p1", &Issue::SansPreuve { vu: None, apparus: vec!["EPIC_SSO".into()] }, 2),
            "confirmation Epic (profil p1) : clic fait, PAS de preuve (boutique muette, apparus EPIC_SSO), en 2 ms"
        );
        assert_eq!(journal("p1", &Issue::ClicRefuse("<b>Seb</b>".into()), 2), "confirmation Epic (profil p1) : pas de clic (refus de la page : ?), en 2 ms", "jamais une chaîne hors liste");
        assert_eq!(journal("p1", &Issue::NonTente(Decision::Coupe), 0), "confirmation Epic (profil p1) : non tenté (clic automatique coupé : deux échecs de suite)");
        assert_eq!(journal("p1", &Issue::NonTente(Decision::DejaFait), 0), "confirmation Epic (profil p1) : non tenté (déjà fait pour cette déconnexion)");
        assert_eq!(journal("p1", &Issue::HorsEpic, 0), "confirmation Epic (profil p1) : arrêt (navigation hors d'Epic refusée)");
        assert_eq!(journal("p1", &Issue::Muette, 45000), "confirmation Epic (profil p1) : arrêt (page muette, délai dépassé, en 45000 ms)");
        assert_eq!(journal("p1", &Issue::Occupe(Occupation::Taodbox), 0), "confirmation Epic (profil p1) : arrêt (occupé : taodbox)");
        assert_eq!(journal("p1", &Issue::ConnexionPartielle, 0), "confirmation Epic (profil p1) : pas de clic (connexion_partielle : un seul des deux cookies de connexion)");
        let tous = [
            Issue::PasDeNavigateur,
            Issue::NonTente(Decision::DejaFait),
            Issue::NonTente(Decision::TropRecent),
            Issue::NonTente(Decision::Illisible),
            Issue::NonTente(Decision::Coupe),
            Issue::NonNote,
            Issue::FenetreImpossible,
            Issue::HorsEpic,
            Issue::FenetreDeLaPersonne,
            Issue::Fermee,
            Issue::Muette,
            Issue::CookiesIllisibles,
            Issue::SansSouvenir,
            Issue::DejaConnecte,
            Issue::ConnexionPartielle,
            Issue::Occupe(Occupation::Partie),
            Issue::AutreProfil,
            Issue::PasDeClic("titre"),
            Issue::ClicRefuse("refus".into()),
            Issue::DefiApresClic(vec!["code".into()]),
            Issue::SansPreuve { vu: Some(false), apparus: vec![] },
            Issue::Confirme,
            Issue::HorsEpicApresClic,
            Issue::InterrompuApresClic("fenetre_de_la_personne"),
            Issue::ClicNonInjecte,
        ];
        for i in &tous {
            assert!(i.code().chars().all(|x| x.is_ascii_lowercase() || x == '_'), "{i:?}");
            assert!(i.cause().chars().all(|x| x.is_ascii_lowercase() || x == '_' || x == ','), "{i:?}");
        }
        assert!(!Issue::NonTente(Decision::DejaFait).ecrit_un_releve() && !Issue::PasDeNavigateur.ecrit_un_releve() && !Issue::NonNote.ecrit_un_releve());
        assert!(Issue::Muette.ecrit_un_releve() && Issue::HorsEpic.ecrit_un_releve() && Issue::Confirme.ecrit_un_releve() && Issue::PasDeClic("titre").ecrit_un_releve());
    }

    #[test]
    fn le_fichier_du_releve() {
        let d = tempfile::tempdir().unwrap();
        let structure = RelevePage { st: vec!["d1:div,r-,t1,p1,s1,i0,e3,l0,x0,n0,o0".into()], sn: 1, ..page() };
        let b = Bilan {
            issue: Issue::SansPreuve { vu: Some(false), apparus: vec![] },
            visite: true,
            releve: Some(structure.clone()),
            duree_releve_ms: 3600,
            avant: vec![],
            clic: true,
            apres: vec!["EPIC_SSO".into()],
            sign_in: "",
        };
        ecrire_releve(d.path(), &FichierReleve::depuis(&b, 5, 12_000)).unwrap();
        let lu: FichierReleve = serde_json::from_slice(&std::fs::read(fichier_releve(d.path())).unwrap()).unwrap();
        assert_eq!(
            lu,
            FichierReleve {
                lu_le: 5,
                issue: "sans_preuve".into(),
                duree_ms: 12_000,
                page: Some(structure),
                avant: vec![],
                // 0.285.0 (constat de Seb du 28/12) : la boutique « pas connecté » : jamais une réussite, sa cause à part.
                interface: "pas_reconnecte".into(),
                cause: "pas_connecte".into(),
                clic: true,
                apres: vec!["EPIC_SSO".into()],
                preuve: false,
                sign_in: String::new(),
            }
        );
        assert!(FichierReleve::depuis(&Bilan { issue: Issue::Confirme, ..b.clone() }, 1, 1).preuve);
        let fait = apres_sign_in(1, true, "fait", &[]);
        assert!(FichierReleve::depuis(&Bilan { issue: fait, ..b.clone() }, 1, 1).preuve);
        let pas = apres_sign_in(1, true, "pas_connecte", &[]);
        let f = FichierReleve::depuis(&Bilan { issue: pas, sign_in: "clique", ..b.clone() }, 1, 1);
        assert_eq!((f.preuve, f.issue.as_str(), f.interface.as_str(), f.cause.as_str()), (false, "apres_connexion", "pas_reconnecte_sign_in", "connexion_pas_connecte"));
        // Relecture m6 : le vrai clic « Sign in » a son champ (codes de `SIGN_IN` seulement).
        assert_eq!(f.sign_in, "clique");
        for c in SIGN_IN {
            assert_eq!(FichierReleve::depuis(&Bilan { sign_in: c, ..b.clone() }, 1, 1).sign_in, c);
        }
        assert_eq!(FichierReleve::depuis(&Bilan { sign_in: "Seb", ..b.clone() }, 1, 1).sign_in, "");
        // Le fichier de 0.281.0 se relit (champs nouveaux à leur valeur par défaut, page sans ses repères V2).
        let ancien = r#"{"lu_le":1,"issue":"releve","duree_ms":1688,"page":{"h":"www","c":"id_login","pl":false,"q":true,"b":0,"r":[],"d":[],"l":"fr","s":true},"avant":[]}"#;
        let lu: FichierReleve = serde_json::from_str(ancien).unwrap();
        let page_lue = lu.page.unwrap();
        assert_eq!((lu.interface.as_str(), lu.clic, page_lue.k, page_lue.st.len(), page_lue.sn), ("", false, 0, 0, 0));
        // Le fichier de 0.282.0 (sans la structure) se relit aussi.
        let v282 = r#"{"lu_le":1,"issue":"pas_de_clic","duree_ms":1688,"page":{"h":"www","c":"id_login_switch_account","pl":false,"q":true,"b":0,"r":[],"d":[],"l":"fr","s":true,"t":"fr","k":0,"a":1,"g":true,"cn":true,"ct":"aucune","cr":[],"v":true,"rs":true},"avant":[],"interface":"page_inconnue","cause":"continuer_non_gere"}"#;
        let lu: FichierReleve = serde_json::from_str(v282).unwrap();
        assert_eq!(lu.page.map(|p| (p.st, p.sn)), Some((vec![], 0)));
        assert_eq!(fichier_releve(d.path()), d.path().join("gratuits").join("epic-confirmation-releve.json"));
    }

    /// Le relevé ne fait que REGARDER, le clic ne fait qu'UN clic (exigences de Seb, 26/12 et 27/12) : aucune lecture de
    /// texte, aucune action fabriquée, aucune porte de sortie ; la reconnaissance est commune, mot pour mot.
    #[test]
    fn les_scripts_ne_lisent_aucun_texte_et_le_releve_ne_touche_a_rien() {
        let reco = include_str!("../ressources/gratuits/epic-reconnaissance.js");
        let releve = include_str!("../ressources/gratuits/epic-releve.js");
        let clic = include_str!("../ressources/gratuits/epic-clic.js");
        let connexion = include_str!("../ressources/gratuits/epic-connexion.js");
        // `concat!(include_str!…)` colle bien les fichiers, la reconnaissance la même des trois côtés.
        assert_eq!(SCRIPT_RELEVE, format!("{reco}{releve}"));
        assert_eq!(SCRIPT_CLIC, format!("{reco}{clic}"));
        assert_eq!(SCRIPT_CONNEXION, format!("{reco}{connexion}"));
        assert!(reco.contains("(function () {") && !reco.contains("})();"), "la reconnaissance OUVRE la fonction");
        assert!(releve.trim_end().ends_with("})();") && clic.trim_end().ends_with("})();") && connexion.trim_end().ends_with("})();"), "chaque suite la FERME");
        for s in [SCRIPT_RELEVE, SCRIPT_CLIC, SCRIPT_CONNEXION] {
            for interdit in [
                "textContent",
                "innerText",
                "innerHTML",
                "outerHTML",
                "dispatchEvent",
                ".focus",
                ".value",
                "document.cookie",
                "localStorage",
                "sessionStorage",
                "fetch(",
                "XMLHttpRequest",
                "sendBeacon",
                "MouseEvent",
                "KeyboardEvent",
                "PointerEvent",
                "submit(",
                "location.href",
                "location.assign",
                "location.replace",
                "window.open",
                "contentDocument",
                "getAttribute('value')",
                "getAttribute('aria-label')",
                "getAttribute('title')",
                "getAttribute('href')",
                ".alt",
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
                assert!(!s.contains(interdit), "interdit dans un script de la confirmation : {interdit}");
            }
            // J1, J3, J7 : jamais d'accès par crochets : hors des chaînes et des expressions régulières, un `[` n'ouvre
            // qu'un tableau.
            assert_eq!(acces_par_crochets(&squelette(s)), Vec::<String>::new());
            // Chaque XPath est une constante X_ du fichier, passée à `noeuds` (le seul `document.evaluate`).
            assert_eq!(s.matches("document.evaluate(").count(), 1);
            assert!(s.contains("const r = document.evaluate(x, contexte, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);"));
            assert!(s.contains("  const noeuds = (x, contexte = document) => {\n"));
            // Relecture m1 : un contexte autre que le document n'est donné qu'une fois, pour le XPath RELATIF de l'ombre.
            for (i, _) in s.match_indices("noeuds(") {
                let suite = &s[i..];
                let appel = &suite[..suite.find(')').unwrap() + 1];
                assert!(appel.ends_with("noeuds(X_SE_CONNECTER_OMBRE, c)") || !appel.contains(','), "{appel}");
            }
            for (i, _) in s.match_indices("noeuds(") {
                assert!(s[i + "noeuds(".len()..].starts_with("X_"), "noeuds() appelé sans constante X_ : {}", &s[i..(i + 30).min(s.len())]);
            }
            assert_eq!(s.matches("document.title =").count(), 1);
        }
        // Le relevé : aucun clic, son seul titre, une fois par page, ses plafonds. 0.284.0 : le mot n'y apparaît qu'UNE
        // fois, dans la présence de l'attribut « onclick » (0.285.0 : `ecouteEnAttribut` de la reconnaissance, jamais
        // un appel), reprise par la structure.
        assert_eq!(SCRIPT_RELEVE.matches("click").count(), 1);
        assert_eq!(reco.matches("click").count(), 1);
        assert!(reco.contains("  const ecouteEnAttribut = (e) => e.hasAttribute('onclick');\n"));
        assert!(releve.contains("    ',o' + bit(ecouteEnAttribut(e));\n"));
        assert!(SCRIPT_RELEVE.contains("document.title = 'FROGTEND-RELEVE:' + JSON.stringify(r);"));
        assert!(releve.contains("if (window.__frogtendReleve) return;") && releve.contains("const PLAFOND_MS = 25000;") && releve.contains("const CALME_MS = 1500;") && releve.contains("const DEBUT_MIN_MS = 3000;"));
        assert!(releve.contains("observateur.observe(document.documentElement, { childList: true, subtree: true });"), "les attributs ne comptent pas");
        // 0.284.0 : la structure, mêmes plafonds et mêmes listes fermées que le cœur, mot pour mot.
        assert!(releve.contains(&format!("  const NOEUDS_MAX = {NOEUDS_MAX};\n")));
        assert!(releve.contains(&format!("  const NOEUDS_COMPTES_MAX = {NOEUDS_COMPTES_MAX};\n")));
        assert!(releve.contains(&format!("  const PROFONDEUR_MAX = {PROFONDEUR_MAX};\n")));
        let liste_js = |l: &[&str]| l.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", ");
        assert!(releve.contains(&format!("  const BALISES = [{}];\n", liste_js(&BALISES_NOEUD[..BALISES_NOEUD.len() - 1]))));
        assert!(releve.contains(&format!("  const ROLES = [{}];\n", liste_js(&ROLES_NOEUD[..ROLES_NOEUD.len() - 2]))));
        assert!(releve.contains("      if (e.parentElement.closest('svg')) continue;\n"), "jamais l'intérieur d'un svg");
        assert!(releve.contains("      if (d > PROFONDEUR_MAX) continue;\n"));
        assert!(releve.contains("      if (st.length < NOEUDS_MAX) st.push(codeNoeud(e, d));\n"));
        // Le rôle comparé par des sélecteurs constants (jamais lu), et seules des PRÉSENCES d'attributs.
        assert!(releve.contains("    const r = ROLES.find((x) => e.matches('[role=\"' + x + '\"]'));\n"));
        for a in ["'aria-label'", "'data-testid'", "'id'", "'tabindex'", "'role'"] {
            assert!(releve.contains(&format!("e.hasAttribute({a})")), "{a}");
        }
        // Les titres en ÉGALITÉ, sans casse, FR et EN ; « autre compte » en égalité.
        assert!(reco.contains("const X_TITRE_FR = '//h1[' + NET + \"='ravis de vous retrouver']\";"));
        assert!(reco.contains("const X_TITRE_EN = '//h1[' + NET + \"='welcome back']\";"));
        assert!(reco.contains("='utiliser un autre compte' or ") && reco.contains("='use another account']"));
        assert!(reco.contains("translate(translate(., '\u{a0}', ' '), '\" + MAJ + \"', '\" + MIN + \"'))"));
        let xpath: Vec<&str> = reco.lines().filter(|l| ["const X_", "const NET", "const CLIQUABLE", "const MAJ", "const MIN"].iter().any(|d| l.trim_start().starts_with(d))).collect();
        assert!(xpath.len() >= 8, "{xpath:?}");
        assert!(xpath.iter().all(|l| !l.contains("contains(")), "jamais « contient » dans un XPath");
        // 0.284.0 (relecture I1 c) : « commence par » seulement pour « Continuer » (un refus de plus, jamais un clic).
        assert_eq!(xpath.iter().filter(|l| l.contains("starts-with(")).count(), 1);
        assert!(xpath.iter().any(|l| l.trim_start().starts_with("const X_CONTINUER") && l.contains("starts-with(")));
        // Le défi Talon et le champ de saisie.
        assert!(reco.contains("d.push('talon');") && reco.contains("d.push('saisie');"));
        // Le clic : un seul `.click(`, sur la seule `carte`, juste après sa seule affectation, après `if (!ok) {`.
        assert_eq!(SCRIPT_CLIC.matches(".click(").count(), 1);
        let lignes: Vec<&str> = SCRIPT_CLIC.lines().collect();
        let i = lignes.iter().position(|l| l.contains(".click(")).unwrap();
        assert_eq!(lignes[i], "  carte.click();");
        assert_eq!(lignes[i - 1], "  const carte = page.cartes.at(0);");
        assert_eq!(SCRIPT_CLIC.matches("const carte").count(), 1);
        assert!(SCRIPT_CLIC.find("  if (!ok) {").unwrap() < SCRIPT_CLIC.find("  carte.click();").unwrap());
        assert!(SCRIPT_CLIC.contains(
            "const ok = page.titre !== null && page.autres.length === 1 && page.gerer.length > 0 && page.cartes.length === 1 && page.cliquables.length === 1 && page.cliquables.at(0) === page.cartes.at(0) && page.defis.length === 0 && page.continuer.length === 0 && signatureIdentique && aPart(page.cartes.at(0));"
        ));
        assert!(clic.contains("if (window.__frogtendClic) return;") && clic.contains("if (!window.__frogtendReleve || typeof vue !== 'string') {"));
        assert!(clic.contains("document.title = 'FROGTEND-CLIC:' + JSON.stringify({ k: k, d: d });"));
        assert!(!clic.contains("location"), "le clic ne touche jamais à l'adresse");
        // Relecture M3 (J14) : un seul titre retenu, le seul visible.
        assert!(reco.contains("    const unSeul = fr.length + en.length === 1;\n"));
        assert!(reco.contains("    const titre = unSeul ? (fr.length ? fr : en).at(0) : null;\n"));
        // Relecture B1 et 0.285.0 : les cartes sont prises parmi les cliquables de la zone, « Continuer » exclu, la forme
        // relevée exigée (mot pour mot).
        assert!(reco.contains("      (e) => !mele(e, autre) && !gerer.some((g) => mele(e, g)) && !continuer.some((c) => mele(e, c)) && !e.matches('a[href*=\"privacy\" i]') && saine(e) && forme(e),\n"));
        assert!(reco.contains("    const retenues = cliquables.filter(\n"));
        assert!(reco.contains("        (e) => estCliquable(e) && visible(e) && !exclus.some((x) => x === e || x.contains(e)) && suit(titre, e) && suit(e, autre),\n"));
        assert!(reco.contains("  const estCliquable = (e) => e.matches(CLIQUABLES) || (e.hasAttribute('tabindex') && e.tabIndex >= 0) || ecouteEnAttribut(e);\n"));
        assert!(reco.contains("  const CLIQUABLES = 'button, a[href], [role=\"button\"], [role=\"link\"]';\n"));
        for l in [
            "  const ENFANTS_CARTE = 3;",
            "  const BLOC_MIN = 2;",
            "  const CHEVRON = 'img, svg';",
            "  const elementsDans = (n) => [...n.querySelectorAll('*')].filter((x) => !x.parentElement.closest('svg'));",
            "    const base = e.localName === 'button' || (e.matches('[role=\"button\"]') && e.hasAttribute('tabindex') && e.tabIndex >= 0);",
            "    if (!base || e.matches('[type=\"submit\" i]')) return false;",
            "    if (enfants.length !== ENFANTS_CARTE) return false;",
            "    if (!enfants.at(-1).querySelector(CHEVRON)) return false;",
            "    if (!enfants.slice(0, 2).some((n) => elementsDans(n).length >= BLOC_MIN)) return false;",
            "    return !e.querySelector(CHAMPS) && ![...e.querySelectorAll('*')].some(estCliquable);",
        ] {
            assert!(reco.lines().any(|x| x == l), "forme de la carte : {l}");
        }
        // 0.285.0 : le nombre de cliquables est dans la signature (le clic refuse s'il a changé).
        assert!(reco.contains("      u: Math.min(p.cliquables.length, 9),\n"));
        // Relecture M4 (J13) : la revérification de la carte dans le clic, mot pour mot, et exigée par `ok`.
        assert!(clic.lines().any(|l| l
            == "  const aPart = (c) => !!c && !!page.autre && !mele(c, page.autre) && !page.gerer.some((g) => mele(c, g)) && suit(c, page.autre);"));
        // Relecture I1 (J02) : chaque XPath épinglé mot pour mot ; aucune fonction XPath qui découperait un texte.
        let x_lignes: Vec<&str> = reco.lines().map(str::trim).filter(|l| l.starts_with("const X_")).collect();
        assert_eq!(
            x_lignes,
            [
                "const X_TITRE_FR = '//h1[' + NET + \"='ravis de vous retrouver']\";",
                "const X_TITRE_EN = '//h1[' + NET + \"='welcome back']\";",
                "const X_AUTRE = '//' + CLIQUABLE + '[' + NET + \"='utiliser un autre compte' or \" + NET + \"='use another account']\";",
                "const X_GERER = '//' + CLIQUABLE + '[' + NET + \"='gérer les comptes' or \" + NET + \"='manage accounts']\";",
                "const X_CONTINUER = '//' + CLIQUABLE + '[starts-with(' + NET + \", 'continu')]\";",
                "const X_SE_CONNECTER = '//' + CLIQUABLE + '[' + NET + \"='sign in' or \" + NET + \"='se connecter']\";",
                "const X_SE_CONNECTER_OMBRE = 'descendant-or-self::' + CLIQUABLE + '[' + NET + \"='sign in' or \" + NET + \"='se connecter']\";",
            ]
        );
        // 0.285.0 : le script « Sign in » : un seul `.click(`, sur le seul `bouton`, juste après sa seule affectation,
        // après la garde de l'hôte (la boutique) et celle du bouton UNIQUE ; une fois par document ; jamais l'adresse.
        assert_eq!(SCRIPT_CONNEXION.matches(".click(").count(), 1);
        let lc: Vec<&str> = SCRIPT_CONNEXION.lines().collect();
        let j = lc.iter().position(|l| l.contains(".click(")).unwrap();
        assert_eq!(lc[j], "  bouton.click();");
        assert_eq!(lc[j - 1], "  const bouton = boutons.at(0);");
        assert_eq!(SCRIPT_CONNEXION.matches("const bouton =").count(), 1);
        // Relecture m1 : le document ET les racines fantômes ouvertes des éléments visibles ; l'unicité sur l'ensemble.
        for l in [
            "  const dansLeDocument = noeuds(X_SE_CONNECTER).filter(visible);\n",
            "  const hotes = [...document.querySelectorAll('*')].filter((e) => e.shadowRoot && visible(e));\n",
            "  const dansLesOmbres = hotes.flatMap((e) => [...e.shadowRoot.children].flatMap((c) => noeuds(X_SE_CONNECTER_OMBRE, c))).filter(visible);\n",
            "  const boutons = [...dansLeDocument, ...dansLesOmbres];\n",
            "  const o = !boutons.length ? 'absent' : !dansLesOmbres.length ? 'doc' : !dansLeDocument.length ? 'shadow' : 'mixte';\n",
        ] {
            assert!(connexion.contains(l), "{l}");
        }
        assert_eq!(connexion.matches("noeuds(").count(), 2);
        for garde in ["  if (hote() !== 'store') {", "  if (d.length) {", "  if (boutons.length !== 1) {"] {
            assert!(SCRIPT_CONNEXION.find(garde).unwrap() < SCRIPT_CONNEXION.find("  bouton.click();").unwrap(), "{garde}");
        }
        assert!(connexion.contains("  const d = defis().filter((x) => x !== 'saisie');\n"));
        let debut: Vec<&str> = connexion.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).take(2).collect();
        assert_eq!(debut, ["if (window.__frogtendConnexion) return;", "window.__frogtendConnexion = true;"]);
        assert!(connexion.contains("    document.title = 'FROGTEND-CONNEXION:' + JSON.stringify({ k: k, d: d, n: n, o: o });\n"));
        assert!(!connexion.contains("location"), "le script « Sign in » ne touche jamais à l'adresse");
        assert_eq!(squelette(SCRIPT_CONNEXION).matches("click").count(), 1);
        assert!(reco.contains("  const CLIQUABLE = \"*[self::button or self::a or @role='button' or @role='link']\";"));
        for s in [SCRIPT_RELEVE, SCRIPT_CLIC, SCRIPT_CONNEXION] {
            for interdit in ["substring(", "string-length(", "string(", "concat(", "setAttribute", "getAttribute(\"", "getAttributeNames", "outerText", "nodeValue", "wholeText"] {
                assert!(!s.contains(interdit), "interdit : {interdit}");
            }
            // Seuls deux attributs sont LUS : la langue du document et « aria-disabled » (jamais un libellé ni une adresse).
            for (i, _) in s.match_indices("getAttribute(") {
                let suite = &s[i + "getAttribute(".len()..];
                assert!(suite.starts_with("'lang')") || suite.starts_with("'aria-disabled')"), "{}", &suite[..suite.len().min(30)]);
            }
            // Relecture I1 (J03, J04) : aucune propriété qui porte un texte ou une adresse, lue hors des chaînes et des
            // commentaires (`document.title =` seul permis : le canal de retour).
            let sq = squelette(s);
            let c: Vec<char> = sq.chars().collect();
            for i in 0..c.len() {
                if c[i] != '.' {
                    continue;
                }
                let mut j = i + 1;
                while j < c.len() && c[j].is_whitespace() {
                    j += 1;
                }
                let nom: String = c[j..].iter().take_while(|x| x.is_ascii_alphanumeric() || **x == '_').collect();
                let avant: String = c[..i].iter().rev().take_while(|x| x.is_ascii_alphanumeric() || **x == '_').collect::<String>().chars().rev().collect();
                let permis = nom == "title" && avant == "document";
                let interdits = [
                    "title", "href", "outerText", "nodeValue", "data", "wholeText", "text", "label", "ariaLabel", "dataset", "attributes", "innerText",
                    "textContent", "value", "alt", "src", "placeholder", "innerHTML", "outerHTML", "baseURI", "URL", "referrer", "cookie",
                ];
                assert!(permis || !interdits.contains(&nom.as_str()), "propriété interdite : .{nom}");
            }
        }
        // 0.284.0 (relecture de sécurité I2) : ni mise en page, ni texte CSS, ni navigation, ni envoi de formulaire, sous
        // aucune forme (les espaces retirés avant de chercher : « f.submit .call » est vu).
        for s in [SCRIPT_RELEVE, SCRIPT_CLIC, SCRIPT_CONNEXION] {
            assert_eq!(interdits_renforces(s), Vec::<String>::new());
        }
        assert!(reco.contains("    // Relecture I1 c : tout bouton d'envoi (attribut type=\"submit\" écrit) du conteneur compte comme un « Continuer », sauf\n"));
        assert!(reco.contains("      for (const e of conteneur.querySelectorAll('[type=\"submit\" i]')) {\n"));
        // Relecture I1 (J05) : « click » n'apparaît qu'UNE fois dans le code du clic (hors chaînes et commentaires), et
        // jamais dans celui du relevé ; un espace avant la parenthèse ne change rien.
        assert_eq!(squelette(SCRIPT_CLIC).matches("click").count(), 1);
        assert_eq!(squelette(SCRIPT_RELEVE).matches("click").count(), 0);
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

    /// 0.284.0 (relecture de sécurité I2) : les interdits renforcés d'un script de la confirmation (liste vide = sain) :
    /// - partout, espaces retirés : offset, clientWidth/Height/Top/Left, scroll, getBoundingClientRect, getClientRects,
    ///   getPropertyValue, .content, history, reload, .submit, submit(, location.assign, location.replace,
    ///   location.href= ;
    /// - « :: » seulement dans les constantes XPath (`self::…`), jamais ailleurs (un pseudo-élément CSS) ;
    /// - `getComputedStyle(` toujours avec UN seul argument, un nom simple (jamais un pseudo-élément).
    fn interdits_renforces(s: &str) -> Vec<String> {
        let mut fautes = Vec::new();
        let colle: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        for i in [
            "offset", "clientWidth", "clientHeight", "clientTop", "clientLeft", "scroll", "getBoundingClientRect", "getClientRects", "getPropertyValue", ".content",
            "history", "reload", ".submit", "submit(", "location.assign", "location.replace", "location.href=",
        ] {
            if colle.contains(i) {
                fautes.push(i.to_string());
            }
        }
        for l in s.lines() {
            let t = l.trim_start();
            if l.contains("::") && !(t.starts_with("const X_") || t.starts_with("const CLIQUABLE")) {
                fautes.push(format!("« :: » hors XPath : {t}"));
            }
        }
        for (i, _) in colle.match_indices("getComputedStyle(") {
            let suite = &colle[i + "getComputedStyle(".len()..];
            let nom: String = suite.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if nom.is_empty() || !suite[nom.len()..].starts_with(')') {
                fautes.push(format!("getComputedStyle à plusieurs arguments : {}", &suite[..suite.len().min(30)]));
            }
        }
        fautes
    }

    #[test]
    fn les_interdits_renforces_voient_les_canaux_de_la_relecture() {
        for (mutant, attendu) in [
            ("const x = e.offsetWidth > 180;", "offset"),
            ("const x = e.clientHeight;", "clientHeight"),
            ("e.scrollIntoView();", "scroll"),
            ("e.getBoundingClientRect();", "getBoundingClientRect"),
            ("e.getClientRects();", "getClientRects"),
            ("s.getPropertyValue('x');", "getPropertyValue"),
            ("window.getComputedStyle(e).content.length;", ".content"),
            ("if (f) f.submit .call(f);", ".submit"),
            ("f\n  .submit();", ".submit"),
            ("history.back();", "history"),
            ("location.reload();", "reload"),
            ("location.href = 'x';", "location.href="),
            ("location . assign('x');", "location.assign"),
        ] {
            assert!(interdits_renforces(mutant).contains(&attendu.to_string()), "{mutant}");
        }
        assert_eq!(interdits_renforces("const x = window.getComputedStyle(e, '::before');").len(), 2);
        assert_eq!(interdits_renforces("  const CLIQUABLE = \"*[self::button]\";\n  const s = window.getComputedStyle(n);"), Vec::<String>::new());
        assert_eq!(interdits_renforces("  r.push('submit'); b.matches('[type=\"submit\" i]');"), Vec::<String>::new());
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
