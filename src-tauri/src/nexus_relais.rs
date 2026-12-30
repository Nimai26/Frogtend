//! M2b (03/12) : le client du RELAIS NEXUS MODS de Firehouse (contrat 1.54, EN SERVICE).
//!
//! Firehouse garde la clé Nexus Premium de Seb (jamais servie à un PC) et répond à notre place, sous
//! `/api/jeux/v1/nexus/`, avec le jeton d'appareil du profil (le client HTTP de `firehouse.rs`, jamais `obtenir_absolu`).
//! M2b : LIRE l'état du relais, le jeu Nexus d'un jeu de la ludothèque, la recherche par md5 (par lots de 500 au plus),
//! la fiche d'un mod et la liste de ses fichiers. M2c-prépa (03/12) : `obtenir` (relu au rythme du `Retry-After`,
//! arrêt possible) puis le téléchargement de l'archive préparée par Firehouse (`telecharger_archive` : adresse
//! relative vérifiée, reprise, sha256) — écrit, PAS ENCORE BRANCHÉ (rien n'est montré tant que 1.62 n'est pas servi).
//! Aucun chemin du PC ne part : seulement des md5, des numéros, un domaine et, au besoin, un titre ou une version.
//!
//! Les erreurs du relais sont traduites par leur `code` (CONTRAT § 1.54 « Erreurs »), ici et nulle part ailleurs (les
//! textes génériques de `firehouse::erreur_du_statut` restent ceux des autres routes) :
//! - 429 `nexus_quota` / `plafond_maison` : plus AUCUNE question avant l'heure de reprise (`Retry-After`, `reprise_*`),
//!   refusée sur place par la garde, même à un nouveau geste ;
//! - 502 `nexus_cle_refusee` / `premium_requis`, 503 `nexus_coupe` : jamais rejoués seuls (l'opération s'arrête ; seul
//!   un nouveau geste de la personne redemande, en commençant par `GET /nexus/etat`) ;
//! - 504 `nexus_indisponible` : au plus une question toutes les 5 minutes ;
//! - 404 : inconnu (un mod adulte demandé par un non-admin aussi) — dit « non reconnu », rien d'autre ;
//! - 413 `trop` : un lot trop gros (jamais attendu : les lots sont coupés à 500).

use crate::erreurs::{Erreur, Resultat};
use crate::firehouse::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Au plus ce nombre de md5 par `POST /nexus/{jeu}/md5` (contrat 1.54 : `plafonds.md5` = 500).
pub const LOT_MD5: usize = 500;

/// Après un 504, pas de nouvelle question avant ce délai (contrat : « rejoué au plus une fois toutes les 5 min »).
pub const ATTENTE_504_S: u64 = 5 * 60;

/// Un 429 sans `Retry-After` ni heure de reprise lisible : on attend ce délai (prudence : jamais rejoué tout de suite).
pub const ATTENTE_429_PAR_DEFAUT_S: u64 = 30 * 60;

/// La clé Nexus de Firehouse n'est plus Premium (502 `premium_requis`, ou `premium: false` dans `/nexus/etat`).
pub const PREMIUM_REQUIS: &str =
    "La clé Nexus Mods de Firehouse n'est plus « Premium » : Seb doit la vérifier dans Firehouse. Frogtend ne réessaie pas seul.";

/// Dit quand un mod est inconnu de Nexus, ou caché à ce profil (un mod adulte pour un non-admin) : rien d'autre.
pub const NON_RECONNU: &str = "Ce mod n'est pas reconnu sur Nexus Mods.";

/// Le début de la phrase d'un 504 `nexus_indisponible` (Nexus muet) : seul cas où « réessaie plus tard » est vrai.
pub const NEXUS_MUET: &str = "Nexus Mods ne répond pas en ce moment";

/// MS3a : l'erreur est-elle un 504 `nexus_indisponible` (Nexus muet), reçu à l'instant ou retenu par la garde (ses
/// phrases sont fixées ici seulement) ?
pub fn est_nexus_muet(e: &Erreur) -> bool {
    matches!(e, Erreur::Serveur(m) if [NEXUS_MUET, "Nexus Mods ne répondait pas", "Nexus Mods n'a pas répondu"].iter().any(|d| m.starts_with(d)))
}

/// 502 `nexus_cle_refusee` : Seb doit agir dans Firehouse.
pub const CLE_REFUSEE: &str = "Nexus Mods refuse la clé de Firehouse : Seb doit la vérifier dans Firehouse. Frogtend ne réessaie pas seul.";
/// 503 `nexus_coupe` : un choix d'un admin.
pub const NEXUS_COUPE: &str = "Nexus Mods est coupé dans Firehouse pour l'instant (choix d'un admin). Frogtend ne réessaie pas seul.";
/// Une réponse 2xx du relais qui n'a pas la forme attendue.
pub const REPONSE_ILLISIBLE: &str = "Firehouse a envoyé une réponse illisible.";
/// Une page de mods reçue pour un autre jeu que celui demandé.
pub const AUTRE_JEU: &str = "Firehouse a répondu pour un autre jeu.";

/// Lot CL (18/12) : l'erreur est-elle une PANNE PASSAGÈRE (réseau coupé, Firehouse ou Nexus qui ne répondent pas :
/// 5xx) ? Seulement alors une liste gardée est montrée « hors ligne » et relue toute seule plus tard. Une réponse REÇUE
/// mais inutilisable (illisible, compressée abîmée ou trop grosse, pour un autre jeu) ou un refus que Frogtend ne doit
/// pas rejouer seul (clé refusée, Premium perdu, Nexus coupé par un admin) n'en est pas une ; un 401, un 404 ou un 429
/// (quota : `Refus`) non plus.
pub fn panne_passagere(e: &Erreur) -> bool {
    match e {
        Erreur::Reseau(_) => true,
        Erreur::Serveur(m) => {
            ![REPONSE_ILLISIBLE, AUTRE_JEU, CLE_REFUSEE, NEXUS_COUPE, PREMIUM_REQUIS, crate::firehouse::GZIP_ILLISIBLE, crate::firehouse::GZIP_TROP_GROS]
                .contains(&m.as_str())
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Les réponses (CONTRAT § 1.54, « Routes »). Un champ absent prend sa valeur par défaut : jamais un plantage.
// ---------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Quota {
    #[serde(default)]
    pub jour_restant: Option<u64>,
    #[serde(default)]
    pub heure_restant: Option<u64>,
    #[serde(default)]
    pub reprise_jour: Option<String>,
    #[serde(default)]
    pub reprise_heure: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Plafonds {
    #[serde(default)]
    pub lot_mods: Option<u64>,
    #[serde(default)]
    pub md5: Option<u64>,
    #[serde(default)]
    pub obtenir_par_heure: Option<u64>,
}

/// `GET /nexus/etat` (n'appelle jamais Nexus).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EtatRelais {
    #[serde(default)]
    pub actif: bool,
    #[serde(default)]
    pub premium: bool,
    #[serde(default)]
    pub quota: Quota,
    #[serde(default)]
    pub plafonds: Plafonds,
}

/// Un jeu de Nexus proposé pour un jeu de la ludothèque (`GET /nexus/jeux`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JeuNexus {
    pub domaine: String,
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub game_id: Option<u64>,
    /// `haute` ou `moyenne` (chaîne ouverte : une autre valeur ne vaut jamais « haute »).
    #[serde(default)]
    pub certitude: String,
    /// Contrat 1.66 : comment Firehouse l'a trouvé — `titre`, `titre_reduit`, `correspondance`, `fiche`, `cle` (chaîne
    /// ouverte ; absent toléré : un Firehouse d'avant 1.66).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub par: Option<String>,
    /// Contrat 1.66 : la boutique du critère (`epic`, `gog`, `steam`), quand le critère la dit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boutique: Option<String>,
    /// Contrat 1.79 : seulement sur un candidat qui fait partie d'une COLLECTION (plus d'une entrée), tel que reçu
    /// (relu par [`controler_jeux_nexus`]) — la seule source pour un jeu Steam ou Epic (numéro négatif) sans fiche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jeux_nexus: Option<Value>,
}

impl JeuNexus {
    /// Trouvé seulement par le TITRE (`titre`, `titre_reduit`) : la personne doit le savoir avant de choisir.
    pub fn par_le_titre(&self) -> bool {
        matches!(self.par.as_deref(), Some("titre" | "titre_reduit"))
    }
}

#[derive(Debug, Deserialize)]
struct ReponseJeux {
    #[serde(default)]
    jeux: Vec<JeuNexus>,
}

/// Un fichier de Nexus dont le md5 est celui demandé (`POST /nexus/{jeu}/md5`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultatMd5 {
    pub mod_id: u64,
    pub file_id: u64,
    #[serde(default)]
    pub nom_fichier: String,
    #[serde(default)]
    pub taille_octets: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ReponseMd5 {
    #[serde(default)]
    resultats: HashMap<String, Vec<ResultatMd5>>,
}

/// `GET /nexus/{jeu}/mod/{id}?prerequis=1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModNexus {
    pub mod_id: u64,
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub maj_le: Option<String>,
    #[serde(default)]
    pub disponible: Option<bool>,
    #[serde(default)]
    pub statut: Option<String>,
    #[serde(default)]
    pub adulte: bool,
    #[serde(default)]
    pub url: Option<String>,
    /// Lu tel quel (M2c s'en servira : prérequis d'abord).
    #[serde(default)]
    pub prerequis: Value,
}

/// Un fichier d'un mod (`GET /nexus/{jeu}/mod/{id}/fichiers`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FichierRelais {
    pub file_id: u64,
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub nom_fichier: String,
    #[serde(default)]
    pub version: Option<String>,
    /// `main`, `update`, `optional`, `old`, `misc`, `archived` (chaîne ouverte).
    #[serde(default)]
    pub categorie: Option<String>,
    #[serde(default)]
    pub taille_octets: Option<u64>,
    #[serde(default)]
    pub depose_le: Option<String>,
    #[serde(default)]
    pub principal: bool,
    /// Firehouse a déjà ce fichier.
    #[serde(default)]
    pub garde: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FichiersMod {
    #[serde(default)]
    pub fichiers: Vec<FichierRelais>,
    #[serde(default)]
    pub remplacements: Vec<Value>,
}

/// Ce qui désigne un jeu de la ludothèque pour `GET /nexus/jeux`.
#[derive(Debug, Clone, PartialEq)]
pub enum Critere {
    MediaId(i64),
    GogId(String),
    SteamAppid(String),
    Titre(String),
    /// Contrat 1.66 : un jeu Epic, UNE seule question (`epic_app` + `epic_namespace` + `epic_item` + `titre`, les absents
    /// omis) ; sans correspondance établie, Firehouse cherche lui-même par le titre (candidats « moyenne »).
    Epic { app: String, namespace: Option<String>, item: Option<String>, titre: Option<String> },
}

impl Critere {
    fn requete(&self) -> String {
        let e = crate::source::encoder;
        match self {
            Critere::MediaId(id) => format!("media_id={id}"),
            Critere::GogId(g) => format!("gog_id={}", e(g.trim())),
            Critere::SteamAppid(s) => format!("steam_appid={}", e(s.trim())),
            Critere::Titre(t) => format!("titre={}", e(t.trim())),
            Critere::Epic { app, namespace, item, titre } => {
                let mut p = vec![format!("epic_app={}", e(app.trim()))];
                for (nom, v) in [("epic_namespace", namespace), ("epic_item", item), ("titre", titre)] {
                    if let Some(v) = v.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                        p.push(format!("{nom}={}", e(v)));
                    }
                }
                p.join("&")
            }
        }
    }
}

/// Contrat 1.66 : la liste FERMÉE des boutiques (`?boutique=` du savoir et des plans, `POST /nexus/correspondances`).
pub fn boutique_du_contrat(b: &str) -> bool {
    crate::boutiques_pc::BOUTIQUES_PC.contains(&b)
}

/// Contrat 1.66 (C1) : une boutique demandée que la réponse ne reprend PAS vient d'un Firehouse plus ancien que 1.66 (il
/// ignore `?boutique=`). Sa réponse de 1.65 ne vaut que pour Steam et GOG (le savoir d'avant était celui de ces
/// versions) ; pour toute autre boutique, le savoir est tenu pour inconnu.
pub fn reponse_sans_boutique_acceptee(demandee: &str) -> bool {
    matches!(demandee, "steam" | "gog")
}

/// Contrat 1.66 (C1) : le motif d'un savoir ou d'un plan tenu pour inconnu parce que Firehouse ignore la boutique.
pub const MOTIF_TROP_ANCIEN: &str = "Firehouse est trop ancien pour la boutique de ce jeu";

/// Contrat 1.66 (U1) : NOTRE phrase pour un savoir `inconnu` dans la boutique du jeu — jamais le motif brut de
/// Firehouse (il ne va qu'au journal). `connues` : les boutiques dont le savoir est établi (`boutiques` de la réponse ;
/// vide : la parenthèse est omise).
pub fn phrase_savoir_boutique(boutique: &str, connues: &[String]) -> String {
    let nom = crate::boutiques_pc::nom_boutique(boutique);
    let autres: Vec<&str> = connues.iter().map(String::as_str).filter(|b| *b != boutique && boutique_du_contrat(b)).map(crate::boutiques_pc::nom_boutique).collect();
    let parenthese = match autres.as_slice() {
        [] => String::new(),
        [une] => format!(" (il le sait pour celle de {une})"),
        [debut @ .., derniere] => format!(" (il le sait pour celles de {} et de {derniere})", debut.join(", de ")),
    };
    format!("Firehouse ne sait pas encore poser les mods de la version {nom} de ce jeu{parenthese}.")
}

/// Le seul jeu de certitude HAUTE (contrat : Frogtend ne choisit jamais seul sans elle). Deux jeux « haute » de
/// domaines différents : aucun (on ne choisit pas).
pub fn choisir_jeu(jeux: &[JeuNexus]) -> Option<&JeuNexus> {
    let hautes: Vec<&JeuNexus> = jeux.iter().filter(|j| j.certitude.trim().eq_ignore_ascii_case("haute") && domaine_valable(&j.domaine)).collect();
    let premier = *hautes.first()?;
    hautes.iter().all(|j| j.domaine == premier.domaine).then_some(premier)
}

/// Un domaine Nexus (`cyberpunk2077`) : `[a-z0-9]+` (contrat 1.54), jamais vide, jamais long.
pub fn domaine_valable(d: &str) -> bool {
    !d.is_empty() && d.len() <= 64 && d.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

fn verifier_domaine(d: &str) -> Resultat<()> {
    if domaine_valable(d) {
        Ok(())
    } else {
        Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()))
    }
}

/// Un md5 tel que Nexus le connaît (32 chiffres hexadécimaux, en minuscules).
pub fn md5_valable(m: &str) -> bool {
    m.len() == 32 && m.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// ---------------------------------------------------------------------------------------------------------------
// Les dates de reprise (ISO 8601 AVEC décalage, heure de Paris : `2026-11-25T16:00:00+01:00`).
// ---------------------------------------------------------------------------------------------------------------

/// Les jours depuis le 1er janvier 1970 (algorithme « days_from_civil » de H. Hinnant).
fn jours_depuis_1970(an: i64, mois: i64, jour: i64) -> i64 {
    let a = if mois <= 2 { an - 1 } else { an };
    let ere = if a >= 0 { a } else { a - 399 } / 400;
    let ae = a - ere * 400;
    let mp = (mois + 9) % 12;
    let ja = (153 * mp + 2) / 5 + jour - 1;
    let je = ae * 365 + ae / 4 - ae / 100 + ja;
    ere * 146_097 + je - 719_468
}

/// Une date ISO 8601 avec son décalage (`+01:00`, `Z`) en secondes depuis 1970. Sans décalage : `None` (jamais devinée).
pub fn iso_vers_unix(s: &str) -> Option<u64> {
    let s = s.trim();
    let n = |de: usize, l: usize| s.get(de..de + l).filter(|x| x.bytes().all(|b| b.is_ascii_digit())).and_then(|x| x.parse::<i64>().ok());
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || !(b[10] == b'T' || b[10] == b' ') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (an, mois, jour, h, mi, se) = (n(0, 4)?, n(5, 2)?, n(8, 2)?, n(11, 2)?, n(14, 2)?, n(17, 2)?);
    if !(1..=12).contains(&mois) || !(1..=31).contains(&jour) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    let mut reste = &s[19..];
    if let Some(f) = reste.strip_prefix('.') {
        let k = f.find(|c: char| !c.is_ascii_digit()).unwrap_or(f.len());
        reste = &f[k..];
    }
    let decalage = match reste {
        "Z" | "z" => 0,
        r if r.len() == 6 && (r.starts_with('+') || r.starts_with('-')) && r.as_bytes()[3] == b':' => {
            let signe = if r.starts_with('-') { -1 } else { 1 };
            let hh: i64 = r[1..3].parse().ok()?;
            let mm: i64 = r[4..6].parse().ok()?;
            signe * (hh * 3600 + mm * 60)
        }
        _ => return None,
    };
    u64::try_from(jours_depuis_1970(an, mois, jour) * 86_400 + h * 3600 + mi * 60 + se - decalage).ok()
}

/// « vers 16:00 » (ou « le 26/11 vers 01:00 » si c'est loin), lu dans la date telle que Firehouse l'écrit (l'heure de
/// Paris, celle de la maison).
fn heure_lisible(iso: &str, loin: bool) -> Option<String> {
    let s = iso.trim();
    let hm = s.get(11..16)?;
    if loin {
        Some(format!("le {}/{} vers {hm}", s.get(8..10)?, s.get(5..7)?))
    } else {
        Some(format!("vers {hm}"))
    }
}

/// « vers 17:00 » pour une date de reprise de Firehouse (`None` : illisible).
pub fn texte_reprise(iso: &str, maintenant: u64) -> Option<String> {
    let t = iso_vers_unix(iso)?;
    heure_lisible(iso, t.saturating_sub(maintenant) > 20 * 3600)
}

fn duree_lisible(secondes: u64) -> String {
    let min = secondes.div_ceil(60).max(1);
    if min < 60 {
        format!("dans {min} min")
    } else {
        let h = min.div_ceil(60);
        format!("dans environ {h} h")
    }
}

pub fn maintenant_unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------
// La garde : ce qui ne doit JAMAIS être redemandé trop tôt (partagée par tout Frogtend : le quota est celui de Seb).
// ---------------------------------------------------------------------------------------------------------------

/// Un 429 reçu : rien avant `jusqua` (secondes depuis 1970).
#[derive(Debug, Clone, PartialEq)]
pub struct Quota429 {
    pub jusqua: u64,
    /// `nexus_quota` ou `plafond_maison` (ou autre).
    pub code: String,
    /// La date de reprise annoncée par Firehouse, pour la dire à l'heure près.
    pub reprise: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Garde {
    pub quota: Option<Quota429>,
    pub dernier_504: Option<u64>,
    /// 1.62 `liste=tous` : par page (jeu et paramètres), l'heure de la dernière lecture et si des vérifications y étaient
    /// encore en cours (relecture de la MÊME page au plus toutes les 30 s). En mémoire seulement.
    pub relectures: std::collections::BTreeMap<String, (u64, bool)>,
    /// 0.246.3 : les 504 reçus par une question « de lecture » (listes de mods, fiche, savoir), par question (sa route
    /// exacte, paramètres compris) : seule LA MÊME question attend 5 min ; les autres partent (une recherche en échec ne
    /// bloque plus la liste sans recherche). `obtenir` et l'archive gardent la garde commune (`dernier_504`). En mémoire.
    pub questions_504: std::collections::BTreeMap<String, u64>,
}

/// La garde de ce Frogtend (tous profils : le quota de Nexus est celui de la clé de Seb).
pub static GARDE: Mutex<Garde> = Mutex::new(Garde { quota: None, dernier_504: None, relectures: std::collections::BTreeMap::new(), questions_504: std::collections::BTreeMap::new() });

fn texte_quota(q: &Quota429, maintenant: u64) -> String {
    let reste = q.jusqua.saturating_sub(maintenant);
    let quand = q.reprise.as_deref().and_then(|r| heure_lisible(r, reste > 20 * 3600)).unwrap_or_else(|| duree_lisible(reste));
    if q.code == "plafond_maison" {
        format!("Firehouse a posé assez de questions à Nexus Mods pour l'instant : réessaie {quand}. Frogtend ne redemande rien avant.")
    } else {
        format!("Nexus Mods a atteint sa limite de questions : réessaie {quand}. Frogtend ne redemande rien avant.")
    }
}

impl Garde {
    /// Une question peut-elle partir maintenant ? Sinon, l'erreur à dire (rien n'est envoyé).
    pub fn verifier(&mut self, maintenant: u64) -> Resultat<()> {
        if let Some(q) = &self.quota {
            if q.jusqua > maintenant {
                return Err(Erreur::Refus(texte_quota(q, maintenant)));
            }
            self.quota = None;
        }
        if let Some(t) = self.dernier_504 {
            let depuis = maintenant.saturating_sub(t);
            if depuis < ATTENTE_504_S {
                return Err(Erreur::Serveur(format!(
                    "Nexus Mods ne répondait pas il y a peu : réessaie {}.",
                    duree_lisible(ATTENTE_504_S - depuis)
                )));
            }
            self.dernier_504 = None;
        }
        Ok(())
    }

    /// Comme [`Garde::verifier`], puis, pour une question de lecture (`question`, voir [`question_de_lecture`]), son
    /// propre 504 récent : seule cette même question est refusée sur place.
    pub fn verifier_question(&mut self, maintenant: u64, question: Option<&str>) -> Resultat<()> {
        self.verifier(maintenant)?;
        self.questions_504.retain(|_, t| maintenant.saturating_sub(*t) < ATTENTE_504_S);
        if let Some(t) = question.and_then(|q| self.questions_504.get(q)) {
            let depuis = maintenant.saturating_sub(*t);
            return Err(Erreur::Serveur(format!(
                "Nexus Mods n'a pas répondu à cette même demande il y a peu : réessaie {}. Le reste marche toujours.",
                duree_lisible(ATTENTE_504_S - depuis)
            )));
        }
        Ok(())
    }
}

/// 0.246.3 : la clé d'une question « de lecture » dont un 504 ne retient QUE elle-même (listes de mods, fiche, savoir :
/// `GET /{jeu}/mods?…`, `GET /{jeu}/mod/{id}/fiche`, `GET /{jeu}/savoir`) ; `None` : garde commune (obtenir, archive et
/// le reste).
pub fn question_de_lecture(methode: &reqwest::Method, route: &str) -> Option<String> {
    if *methode != reqwest::Method::GET {
        return None;
    }
    let chemin = route.split('?').next().unwrap_or("");
    let morceaux: Vec<&str> = chemin.trim_start_matches('/').split('/').collect();
    let lecture = match morceaux.as_slice() {
        [_, "mods"] | [_, "savoir"] => true,
        [_, "mod", id, "fiche"] => id.parse::<u64>().is_ok(),
        _ => false,
    };
    lecture.then(|| route.to_string())
}

/// Traduit une réponse d'erreur du relais (par son `code`, CONTRAT § 1.54) et met la garde à jour (429, 504).
pub fn erreur_relais(statut: u16, corps: &[u8], reessayer_apres: Option<u64>, garde: &mut Garde, maintenant: u64) -> Erreur {
    erreur_relais_question(statut, corps, reessayer_apres, garde, maintenant, None)
}

/// Comme [`erreur_relais`] ; un 504 d'une question de lecture (`question`) ne retient que cette question.
pub fn erreur_relais_question(statut: u16, corps: &[u8], reessayer_apres: Option<u64>, garde: &mut Garde, maintenant: u64, question: Option<&str>) -> Erreur {
    let v: Value = serde_json::from_slice(corps).unwrap_or(Value::Null);
    let code = v["code"].as_str().unwrap_or("").trim().to_ascii_lowercase();
    match statut {
        // Le jeton : la même phrase que partout (jamais rejoué).
        401 => crate::firehouse::erreur_du_statut(401, corps),
        404 => Erreur::Introuvable(NON_RECONNU.into()),
        400 => Erreur::Refus("Firehouse refuse cette demande à Nexus Mods (jeu ou demande pas valable).".into()),
        413 if v["plafond"].as_str() == Some("taille") => {
            let taille = v["valeur"].as_u64().map(|n| format!(" ({})", crate::erreurs::taille_lisible(n))).unwrap_or_default();
            Erreur::Refus(format!("Cette archive est au-delà du plafond de Firehouse{taille} : elle n'est pas téléchargée."))
        }
        413 => {
            let valeur = v["valeur"].as_u64().map(|n| format!(" (au plus {n})")).unwrap_or_default();
            Erreur::Refus(format!("Firehouse refuse une demande trop grosse d'un coup{valeur}."))
        }
        429 => {
            let annonces: Vec<(u64, String)> = ["reprise_heure", "reprise_jour"]
                .iter()
                .filter_map(|k| v[*k].as_str())
                .filter_map(|s| iso_vers_unix(s).map(|t| (t, s.to_string())))
                .filter(|(t, _)| *t > maintenant)
                .collect();
            let (jusqua, reprise) = match reessayer_apres {
                // `Retry-After` décide ; la date annoncée la plus proche de lui (à 5 min près) sert à dire l'heure.
                Some(s) => {
                    let jusqua = maintenant + s.max(1);
                    let r = annonces.iter().filter(|(t, _)| t.abs_diff(jusqua) <= 300).min_by_key(|(t, _)| t.abs_diff(jusqua)).map(|(_, s)| s.clone());
                    (jusqua, r)
                }
                // Sans `Retry-After` : la reprise la PLUS LOINTAINE dite (prudence : jamais trop tôt), sinon 30 min.
                None => match annonces.iter().max_by_key(|(t, _)| *t) {
                    Some((t, s)) => (*t, Some(s.clone())),
                    None => (maintenant + ATTENTE_429_PAR_DEFAUT_S, None),
                },
            };
            let q = Quota429 { jusqua, code: if code.is_empty() { "nexus_quota".into() } else { code }, reprise };
            let e = Erreur::Refus(texte_quota(&q, maintenant));
            // Jamais raccourcie par un 429 plus court : la reprise la plus lointaine l'emporte.
            if garde.quota.as_ref().is_none_or(|a| a.jusqua < q.jusqua) {
                garde.quota = Some(q);
            }
            e
        }
        502 if code == "nexus_cle_refusee" => Erreur::Serveur(CLE_REFUSEE.into()),
        502 if code == "premium_requis" => Erreur::Serveur(PREMIUM_REQUIS.into()),
        503 if code == "nexus_coupe" => Erreur::Serveur(NEXUS_COUPE.into()),
        504 => {
            match question {
                Some(q) => {
                    garde.questions_504.insert(q.to_string(), maintenant);
                }
                None => garde.dernier_504 = Some(maintenant),
            }
            Erreur::Serveur(format!("{NEXUS_MUET} : réessaie {}.", duree_lisible(ATTENTE_504_S)))
        }
        409 if code == "archive_changee" => Erreur::Conflit("L'archive a changé chez Firehouse : redemande-la.".into()),
        _ => crate::firehouse::erreur_du_statut(statut, corps),
    }
}

fn lire<T: serde::de::DeserializeOwned>(octets: &[u8]) -> Resultat<T> {
    serde_json::from_slice(octets).map_err(|_| Erreur::Serveur(REPONSE_ILLISIBLE.into()))
}

// ---------------------------------------------------------------------------------------------------------------
// ZR1-f2 (contrat 1.75) : ETag et 304 sur les listes de mods, les packs et le savoir (et le registre des outils, 1.63).
// Règles de Frogtend : un ETag fait au plus `ETAG_MAX` caractères visibles (sinon il est ignoré : ni rangé, ni renvoyé) ;
// `If-None-Match` ne part qu'avec un ETag rangé ; un 304 n'est accepté QUE si un ETag rangé est parti ET que la réponse
// porte le MÊME (un ETag faible `W/"…"` vaut le fort, contrat 1.75 § 2 ; un 304 sans ETag est refusé). Tout autre 304 : la même question
// repart UNE fois sans `If-None-Match` ; un second 304 est une réponse illisible (jamais de boucle).
// ---------------------------------------------------------------------------------------------------------------

/// Au plus ce nombre de caractères dans un ETag gardé (contrat 1.75 : 26 en usage, `"<24 hex>"`).
pub const ETAG_MAX: usize = 200;

/// Un ETag qu'on peut ranger et renvoyer : de 1 à [`ETAG_MAX`] caractères VISIBLES (ASCII 0x21 à 0x7E : ni espace, ni
/// caractère de contrôle, ni retour à la ligne).
pub fn etag_valable(e: &str) -> bool {
    !e.is_empty() && e.len() <= ETAG_MAX && e.bytes().all(|o| (0x21..=0x7e).contains(&o))
}

/// 0.293.0 : la version de Frogtend qui LIT les réponses gardées sur le disque avec leur ETag. Un ETag désigne la réponse
/// SERVIE, pas ce qu'une version de Frogtend en a retenu : une liste gardée par une version qui ne lisait pas encore un
/// champ (le `complete` des packs, besoin 97) serait confirmée par chaque 304 sans ce champ. Une réponse gardée par une
/// AUTRE version est donc relue en entier (jamais `If-None-Match`) ; hors ligne, elle reste montrée telle quelle.
pub const LU_PAR: &str = env!("CARGO_PKG_VERSION");

/// L'ETag gardé à renvoyer : valable ([`etag_valable`]) ET rangé par CETTE version ([`LU_PAR`]) ; sinon aucun.
pub fn etag_de_ce_programme(etag: Option<String>, lu_par: Option<&str>) -> Option<String> {
    etag.filter(|e| etag_valable(e)).filter(|_| lu_par == Some(LU_PAR))
}

/// Deux ETag désignent-ils la même réponse ? Comparés à la lettre, le préfixe faible `W/` mis à part (contrat 1.75 § 2 :
/// un intermédiaire qui compresse peut l'ajouter).
pub fn meme_etag(a: &str, b: &str) -> bool {
    let fort = |e: &str| e.strip_prefix("W/").unwrap_or(e).to_string();
    fort(a) == fort(b)
}

/// L'ETag d'une réponse, tel que Frogtend le juge. Jamais journalisé : son `Debug` le masque.
#[derive(Clone, PartialEq)]
pub enum EtagRecu {
    /// Aucun en-tête `ETag`.
    Absent,
    /// Un ETag valable ([`etag_valable`]), tel quel (guillemets compris).
    Valable(String),
    /// Un en-tête `ETag` présent mais écarté (vide, trop long, caractère de contrôle, illisible) : jamais rangé.
    Ecarte,
}

impl std::fmt::Debug for EtagRecu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EtagRecu::Absent => "Absent",
            EtagRecu::Valable(_) => "Valable(<masqué>)",
            EtagRecu::Ecarte => "Ecarte",
        })
    }
}

impl EtagRecu {
    /// L'ETag d'une réponse brute (pur).
    pub fn de(b: &crate::firehouse::Brute) -> Self {
        match b.etag.as_deref().map(str::trim) {
            Some(e) if etag_valable(e) => EtagRecu::Valable(e.to_string()),
            _ if b.etag_present => EtagRecu::Ecarte,
            _ => EtagRecu::Absent,
        }
    }

    /// L'ETag à ranger, s'il est valable.
    pub fn a_ranger(&self) -> Option<String> {
        match self {
            EtagRecu::Valable(e) => Some(e.clone()),
            _ => None,
        }
    }
}

/// Une réponse du relais : statut, corps, `Retry-After` et ETag (masqué dans son `Debug` : jamais journalisé).
#[derive(Debug, Clone, PartialEq)]
pub struct ReponseRelais {
    pub statut: u16,
    pub octets: Vec<u8>,
    pub reessayer_apres: Option<u64>,
    pub etag: EtagRecu,
}

impl ReponseRelais {
    fn de(b: crate::firehouse::Brute) -> Self {
        let etag = EtagRecu::de(&b);
        ReponseRelais { statut: b.statut, octets: b.octets, reessayer_apres: b.reessayer_apres, etag }
    }
}

/// Un 304 vaut-il « rien n'a changé » ? Règle stricte (contrat 1.75 § 2 : « 304 : corps vide, avec le même ETag ») :
/// seulement si l'ETag rangé `si` (déjà jugé valable) est parti ET que la réponse porte un ETag valable identique (au
/// `W/` près). Un 304 sans ETag, avec un ETag écarté ou un autre ETag : refusé. Pur.
pub fn accepter_304(si: Option<&str>, recu: &EtagRecu) -> bool {
    match (si, recu) {
        (Some(s), EtagRecu::Valable(e)) => meme_etag(s, e),
        _ => false,
    }
}

/// Le cœur de la revalidation : `envoyer(Some(etag))` avec l'ETag rangé `si` s'il est valable (sinon `envoyer(None)`).
/// Rend `None` quand le 304 est accepté ([`accepter_304`]) ; un 304 refusé fait repartir la question UNE fois sans
/// `If-None-Match`, et un second 304 est une réponse illisible. Toute autre réponse est rendue telle quelle.
pub async fn revalider<F, Fut>(si: Option<&str>, envoyer: F) -> Resultat<Option<ReponseRelais>>
where
    F: Fn(Option<String>) -> Fut,
    Fut: std::future::Future<Output = Resultat<ReponseRelais>>,
{
    let si = si.map(str::trim).filter(|e| etag_valable(e));
    let r = envoyer(si.map(String::from)).await?;
    if r.statut != 304 {
        return Ok(Some(r));
    }
    if accepter_304(si, &r.etag) {
        return Ok(None);
    }
    let r = envoyer(None).await?;
    if r.statut == 304 {
        return Err(Erreur::Serveur(REPONSE_ILLISIBLE.into()));
    }
    Ok(Some(r))
}

/// Ce que rend une lecture revalidée : la valeur (reçue, ou celle gardée quand le 304 est accepté), l'ETag à ranger avec
/// elle (`None` : rien à ranger, l'ETag gardé doit alors être oublié), et si c'est la valeur gardée. L'ETag n'est jamais
/// journalisé : le `Debug` le masque.
#[derive(Clone, PartialEq)]
pub struct Revalidee<T> {
    pub valeur: T,
    pub etag: Option<String>,
    pub inchangee: bool,
}

impl<T: std::fmt::Debug> std::fmt::Debug for Revalidee<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Revalidee").field("valeur", &self.valeur).field("etag", &self.etag.as_ref().map(|_| "<masqué>")).field("inchangee", &self.inchangee).finish()
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le client.
// ---------------------------------------------------------------------------------------------------------------

pub struct Relais<'a> {
    client: &'a Client,
    garde: &'a Mutex<Garde>,
    /// L'heure (secondes depuis 1970) : la vraie, ou une heure fixée dans les tests.
    horloge: fn() -> u64,
    /// La durée d'une « seconde » d'attente (`obtenir` en cours) : une vraie seconde, raccourcie dans les tests.
    seconde: std::time::Duration,
}

impl<'a> Relais<'a> {
    /// Le relais du client de Firehouse du profil, avec la garde de ce Frogtend.
    pub fn nouveau(client: &'a Client) -> Self {
        Relais { client, garde: &GARDE, horloge: maintenant_unix, seconde: std::time::Duration::from_secs(1) }
    }

    /// Avec une garde et une horloge à part (tests).
    pub fn avec(client: &'a Client, garde: &'a Mutex<Garde>, horloge: fn() -> u64) -> Self {
        Relais { client, garde, horloge, seconde: std::time::Duration::from_secs(1) }
    }

    /// Les attentes de `obtenir` raccourcies (tests : jamais une vraie attente de 10 s).
    #[cfg(test)]
    pub fn avec_seconde(mut self, seconde: std::time::Duration) -> Self {
        self.seconde = seconde;
        self
    }

    fn garde(&self) -> std::sync::MutexGuard<'_, Garde> {
        self.garde.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// C5 : la garde commune (quota 429, 504 récent) permet-elle d'envoyer une question qui n'est pas « de lecture » ?
    /// Rien ne part. L'erreur est celle que l'envoi aurait rendue sur place.
    pub fn garde_permet(&self) -> Resultat<()> {
        self.garde().verifier_question((self.horloge)(), None)
    }

    /// Une question au relais : refusée sur place si la garde le dit ; sinon envoyée UNE fois, jamais rejouée ici.
    async fn appeler(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>) -> Resultat<Vec<u8>> {
        Ok(self.appeler_sauf(methode, route, corps, &[]).await?.unwrap_or_default())
    }

    /// Comme `appeler`, mais un statut de `passer` rend `None` (ni erreur, ni garde touchée).
    async fn appeler_sauf(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, passer: &[u16]) -> Resultat<Option<Vec<u8>>> {
        Ok(self.appeler_entetes(methode, route, corps, passer).await?.map(|(o, _)| o))
    }

    /// Comme `appeler_sauf`, en rendant aussi le `Retry-After` d'une réponse réussie (`obtenir` en cours).
    async fn appeler_entetes(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, passer: &[u16]) -> Resultat<Option<(Vec<u8>, Option<u64>)>> {
        let (statut, o, ra) = self.appeler_brut_sauf(methode, route, corps, passer).await?;
        Ok((200..300).contains(&statut).then_some((o, ra)))
    }

    /// Le cœur des questions : rend (statut, corps, `Retry-After`) d'une réponse réussie OU d'un statut de `passer` (ni
    /// erreur, ni garde touchée : l'appelant le traite) ; tout autre statut est une erreur traduite.
    async fn appeler_brut_sauf(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, passer: &[u16]) -> Resultat<(u16, Vec<u8>, Option<u64>)> {
        let r = self.appeler_brut_entetes(methode, route, corps, passer, &[]).await?;
        Ok((r.statut, r.octets, r.reessayer_apres))
    }

    /// ZR1-f2 (contrat 1.75) : un `GET` du relais revalidé par l'ETag `si` ([`revalider`]) ; `None` : 304 accepté, ce
    /// qui est gardé vaut. Un statut de `passer` est rendu comme par [`Relais::appeler_brut_entetes`].
    pub(crate) async fn lire_revalide(&self, route: &str, passer: &[u16], si: Option<&str>) -> Resultat<Option<ReponseRelais>> {
        let mut avec_304 = passer.to_vec();
        avec_304.push(304);
        let avec_304 = &avec_304;
        revalider(si, |si: Option<String>| async move {
            let entetes: Vec<(&str, String)> = si.map(|e| vec![("if-none-match", e)]).unwrap_or_default();
            self.appeler_brut_entetes(reqwest::Method::GET, route, None, avec_304, &entetes).await
        })
        .await
    }

    /// M4a (contrat 1.64, packs) : une pause de `secondes` « secondes » du relais (raccourcies dans les tests).
    pub(crate) async fn pause(&self, secondes: u64) {
        for _ in 0..secondes {
            tokio::time::sleep(self.seconde).await;
        }
    }

    /// Comme `appeler_brut_sauf`, avec des en-têtes en plus (M4a : `If-Match` d'une modification de pack ; ZR1-f2 :
    /// `If-None-Match`), en rendant aussi l'ETag reçu (contrat 1.75, [`EtagRecu`]).
    pub(crate) async fn appeler_brut_entetes(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, passer: &[u16], en_plus: &[(&str, String)]) -> Resultat<ReponseRelais> {
        // `/etat` n'appelle jamais Nexus (contrat 1.54) : jamais retenu par la garde.
        let question = question_de_lecture(&methode, route);
        if route != "/etat" {
            self.garde().verifier_question((self.horloge)(), question.as_deref())?;
        }
        let (octets, mut entetes): (Option<Vec<u8>>, Vec<(&str, String)>) = match corps {
            Some(c) => (
                Some(serde_json::to_vec(c).map_err(|_| Erreur::Disque("Demande impossible à préparer.".into()))?),
                vec![("content-type", "application/json".into())],
            ),
            None => (None, vec![]),
        };
        entetes.extend(en_plus.iter().cloned());
        // CL-a (18/12) : les questions du relais rendent TOUTES du JSON (listes, savoir, packs, fiches, jeux, demandes…) :
        // la compression est demandée (Firehouse ne compresse que sur demande, besoin 58) et le canal brut la défait
        // (`degonfler`, plafonné). Le canal brut, lui, ne la demande JAMAIS de lui-même (`no_gzip`, test
        // `entetes_du_canal_brut`) : les archives, les flux et les reprises `Range` ne passent pas par ici.
        if !entetes.iter().any(|(n, _)| n.eq_ignore_ascii_case("accept-encoding")) {
            entetes.push(("accept-encoding", "gzip".into()));
        }
        let b = self.client.brute(methode, &format!("/nexus{route}"), octets, &entetes).await?;
        if (200..300).contains(&b.statut) || passer.contains(&b.statut) {
            return Ok(ReponseRelais::de(b));
        }
        let maintenant = (self.horloge)();
        Err(erreur_relais_question(b.statut, &b.octets, b.reessayer_apres, &mut self.garde(), maintenant, question.as_deref()))
    }

    /// `GET /nexus/etat` : le relais est-il en marche, et le quota restant (n'appelle jamais Nexus).
    pub async fn etat(&self) -> Resultat<EtatRelais> {
        lire(&self.appeler(reqwest::Method::GET, "/etat", None).await?)
    }

    /// `GET /nexus/jeux?…` : les jeux de Nexus qui pourraient être ce jeu (choisir avec [`choisir_jeu`]).
    pub async fn jeux(&self, critere: &Critere) -> Resultat<Vec<JeuNexus>> {
        Ok(self.jeux_si_valable(critere).await?.unwrap_or_default())
    }

    /// Comme [`Relais::jeux`], mais `None` quand Firehouse refuse CE critère (400) ou ne connaît pas ce jeu par lui
    /// (404) : on peut essayer le suivant. Tout autre refus (429, garde, 413…) remonte, avec son heure de reprise.
    pub async fn jeux_si_valable(&self, critere: &Critere) -> Resultat<Option<Vec<JeuNexus>>> {
        match self.appeler_sauf(reqwest::Method::GET, &format!("/jeux?{}", critere.requete()), None, &[400, 404]).await? {
            Some(o) => Ok(Some(lire::<ReponseJeux>(&o)?.jeux)),
            None => Ok(None),
        }
    }

    /// `POST /nexus/{jeu}/md5` par lots de `lot` (500 au plus) ; chaque md5 demandé reçoit sa liste (vide : inconnu, ou
    /// adulte pour un non-admin) dans `sortie`. Une erreur arrête là : les lots déjà reçus restent dans `sortie`.
    pub async fn md5_dans(&self, domaine: &str, liste: &[String], lot: usize, sortie: &mut HashMap<String, Vec<ResultatMd5>>) -> Resultat<()> {
        verifier_domaine(domaine)?;
        let lot = lot.clamp(1, LOT_MD5);
        let mut uniques: Vec<String> = Vec::new();
        for m in liste.iter().map(|m| m.trim().to_ascii_lowercase()).filter(|m| md5_valable(m)) {
            if !uniques.contains(&m) && !sortie.contains_key(&m) {
                uniques.push(m);
            }
        }
        for morceau in uniques.chunks(lot) {
            let r: ReponseMd5 = lire(&self.appeler(reqwest::Method::POST, &format!("/{domaine}/md5"), Some(&json!({ "md5": morceau }))).await?)?;
            let recus: HashMap<String, Vec<ResultatMd5>> = r.resultats.into_iter().map(|(k, v)| (k.trim().to_ascii_lowercase(), v)).collect();
            for m in morceau {
                sortie.insert(m.clone(), recus.get(m).cloned().unwrap_or_default());
            }
        }
        Ok(())
    }

    /// `GET /nexus/{jeu}/mod/{id}?prerequis=1` ; `None` : inconnu (404, aussi un mod adulte pour un non-admin).
    pub async fn mod_nexus(&self, domaine: &str, mod_id: u64) -> Resultat<Option<ModNexus>> {
        verifier_domaine(domaine)?;
        match self.appeler(reqwest::Method::GET, &format!("/{domaine}/mod/{mod_id}?prerequis=1"), None).await {
            Ok(o) => lire(&o).map(Some),
            Err(Erreur::Introuvable(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// `GET /nexus/{jeu}/mod/{id}/fichiers` ; `None` : inconnu (404).
    pub async fn fichiers(&self, domaine: &str, mod_id: u64) -> Resultat<Option<FichiersMod>> {
        verifier_domaine(domaine)?;
        match self.appeler(reqwest::Method::GET, &format!("/{domaine}/mod/{mod_id}/fichiers"), None).await {
            Ok(o) => lire(&o).map(Some),
            Err(Erreur::Introuvable(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// M2c : `POST /nexus/{jeu}/mod/{id}/fichier/{fid}/obtenir`, UNE fois (appelé APRÈS le oui de la personne, taille
    /// annoncée d'abord). Rend la réponse et son `Retry-After` (secondes). Un refus est toujours une erreur HTTP (404 :
    /// inconnu, aussi un mod adulte pour un non-admin).
    pub async fn obtenir(&self, domaine: &str, mod_id: u64, file_id: u64, version_affichee: Option<&str>) -> Resultat<(Obtenu, Option<u64>)> {
        match self.obtenir_etape(domaine, mod_id, file_id, version_affichee, false).await? {
            Etape::Reponse(o, ra) => Ok((o, ra)),
            // Jamais atteint (504 pas passé) : traduit comme partout.
            Etape::Indisponible { detail, .. } => Err(Erreur::Serveur(detail)),
        }
    }

    /// `obtenir`, avec le 504 `nexus_indisponible` (amendement 1.54, Firehouse 4.39.2 : un échec du téléchargement chez
    /// Firehouse, motif dans `detail`, `Retry-After: 300`) rendu tel quel quand `passer_504` (l'attente le traite).
    async fn obtenir_etape(&self, domaine: &str, mod_id: u64, file_id: u64, version_affichee: Option<&str>, passer_504: bool) -> Resultat<Etape> {
        verifier_domaine(domaine)?;
        let corps = match version_affichee.map(str::trim).filter(|v| !v.is_empty()) {
            Some(v) => json!({ "version_jeu": { "affichee": v } }),
            None => json!({}),
        };
        let passer: &[u16] = if passer_504 { &[504] } else { &[] };
        let (statut, o, ra) = self.appeler_brut_sauf(reqwest::Method::POST, &format!("/{domaine}/mod/{mod_id}/fichier/{file_id}/obtenir"), Some(&corps), passer).await?;
        if statut == 504 {
            let detail = crate::firehouse::motif_du_serveur(&o).unwrap_or_else(|| "Nexus Mods ne répond pas.".into());
            return Ok(Etape::Indisponible { detail, reessayer_apres: ra });
        }
        Ok(Etape::Reponse(lire(&o)?, ra))
    }

    /// M2c : `obtenir` jusqu'à `pret`. `en_cours` est relu au rythme du `Retry-After` (`OBTENIR_ATTENTE_DEFAUT_S` par
    /// défaut, jamais moins de `OBTENIR_ATTENTE_MIN_S` ni plus de `OBTENIR_ATTENTE_MAX_S` d'un coup) ; un 504
    /// `nexus_indisponible` attend son `Retry-After` (au moins `ATTENTE_504_S`) puis rappelle. L'attente est
    /// abandonnée après `OBTENIR_SANS_PROGRES_MAX_S` sans que `recus` avance (message clair, avec le `detail` de
    /// Firehouse s'il y en a un). `arret` l'interrompt (vu chaque seconde). Toute autre erreur (429, 502, 503…) arrête
    /// tout de suite, sans rejouer. Le fichier prêt est revérifié (adresse, taille, sha256).
    pub async fn attendre_pret(
        &self,
        domaine: &str,
        mod_id: u64,
        file_id: u64,
        version_affichee: Option<&str>,
        arret: &AtomicBool,
        progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    ) -> Resultat<FichierPret> {
        let (mut sans_progres, mut total) = (0u64, 0u64);
        let mut meilleur_recus: Option<u64> = None;
        loop {
            // Le motif du dernier 504 (dit à l'abandon).
            let dernier_detail: Option<String>;
            if arret.load(Ordering::Relaxed) {
                return Err(Erreur::Perimee(OBTENTION_ARRETEE.into()));
            }
            let pause = match self.obtenir_etape(domaine, mod_id, file_id, version_affichee, true).await? {
                Etape::Reponse(o, ra) => match o.etat.trim() {
                    "pret" => return FichierPret::depuis(&o),
                    "en_cours" => {
                        let recus = o.recus.unwrap_or(0);
                        progres("obtention", recus, o.total.unwrap_or(0));
                        // Un progrès remet le compteur à zéro.
                        if meilleur_recus.is_none_or(|m| recus > m) {
                            meilleur_recus = Some(recus);
                            sans_progres = 0;
                        }
                        dernier_detail = None;
                        ra.unwrap_or(OBTENIR_ATTENTE_DEFAUT_S).clamp(OBTENIR_ATTENTE_MIN_S, OBTENIR_ATTENTE_MAX_S)
                    }
                    _ => return Err(Erreur::Serveur("Firehouse a répondu d'une façon inattendue pour ce mod : rien n'est téléchargé.".into())),
                },
                Etape::Indisponible { detail, reessayer_apres } => {
                    dernier_detail = Some(detail);
                    reessayer_apres.unwrap_or(ATTENTE_504_S).clamp(ATTENTE_504_S, OBTENIR_SANS_PROGRES_MAX_S)
                }
            };
            if sans_progres + pause > OBTENIR_SANS_PROGRES_MAX_S || total + pause > OBTENIR_TOTAL_MAX_S {
                return Err(match dernier_detail {
                    Some(d) => {
                        // Le prochain geste respecte la règle « au plus une question toutes les 5 min ».
                        self.garde().dernier_504 = Some((self.horloge)());
                        Erreur::Serveur(format!("Firehouse n'arrive pas à obtenir ce mod de Nexus Mods depuis 30 minutes ({d}). Réessaie plus tard."))
                    }
                    None => Erreur::Serveur("Firehouse prépare ce mod sans avancer depuis 30 minutes : réessaie plus tard.".into()),
                });
            }
            for _ in 0..pause {
                if arret.load(Ordering::Relaxed) {
                    return Err(Erreur::Perimee(OBTENTION_ARRETEE.into()));
                }
                tokio::time::sleep(self.seconde).await;
            }
            sans_progres += pause;
            total += pause;
        }
    }

    /// M2c : obtient puis télécharge l'archive d'un fichier de mod préparée par Firehouse dans `dossier` (le dossier
    /// de travail RÉGLÉ de l'appelant, par exemple `<garde des mods>\telechargements`). Le `.part` est nommé par la clé
    /// de l'archive (`<clé>.part`), l'archive aussi (`<clé>.archive` : son format est lu sur ses octets, jamais sur un
    /// nom). L'ETag de la PREMIÈRE réponse est gardé à côté (`<clé>.etag`) et renvoyé TEL QUEL dans `If-Range` (relevé
    /// réel du 03/12 : servi entre guillemets, comparé à la lettre) ; un `.part` sans ETag gardé repart de zéro.
    /// `X-Sha256` (nu) doit valoir le sha256 annoncé par `obtenir`, dès la première réponse. Plafond = `taille_octets`,
    /// sha256 vérifié à la fin. Un 409 `archive_changee` retire le `.part` et relit `obtenir`, UNE fois. Une archive
    /// déjà complète et juste (une pose précédente qui a échoué) est reprise telle quelle. L'archive reste tant que la
    /// pose n'a pas réussi ([`ArchiveObtenue::retirer_apres_pose`]).
    #[allow(clippy::too_many_arguments)]
    pub async fn telecharger_archive(
        &self,
        source: &crate::source::Source,
        domaine: &str,
        mod_id: u64,
        file_id: u64,
        version_affichee: Option<&str>,
        dossier: &Path,
        arret: &AtomicBool,
        progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    ) -> Resultat<ArchiveObtenue> {
        self.telecharger_archive_cible(source, domaine, &Cible::Nexus { mod_id, file_id }, None, version_affichee, dossier, arret, progres).await
    }

    /// Contrat 1.79 partie D : comme [`Relais::telecharger_archive`], pour un fichier de Nexus OU un mod LOCAL. Un mod
    /// local n'a pas d'`obtenir` : son fichier est déjà chez Firehouse ; sa fiche est relue (`GET /nexus/{jeu}/local/{id}`)
    /// et son fichier n'est demandé que s'il est `pret`, de sorte `archive`, à SA route (`/nexus/local/{id}/archive`) ;
    /// même reprise (`.part` et ETag), même `X-Sha256`, même plafond (taille en u64), et le 409 `archive_changee` relit
    /// la fiche UNE fois. Les fichiers sur le PC sont nommés `local-<id>.*` (jamais confondus avec ceux de Nexus).
    /// `public_attendu` (un mod local) : le `public` de la liste sur laquelle la personne a dit oui (il a décidé du
    /// dossier de travail et du nom noté) ; la fiche RELUE en dit un autre : refus [`LOCAL_PUBLIC_CHANGE`], rien n'est
    /// demandé (jamais une archive devenue réservée dans un dossier commun).
    #[allow(clippy::too_many_arguments)]
    pub async fn telecharger_archive_cible(
        &self,
        source: &crate::source::Source,
        domaine: &str,
        cible: &Cible,
        public_attendu: Option<&str>,
        version_affichee: Option<&str>,
        dossier: &Path,
        arret: &AtomicBool,
        progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    ) -> Resultat<ArchiveObtenue> {
        self.telecharger_archive_de_sorte(source, domaine, cible, SORTE_POSABLE, public_attendu, version_affichee, dossier, arret, progres).await
    }

    /// Comme [`Relais::telecharger_archive_cible`], pour un mod local de la sorte `sorte_locale` (voie KH : `patch_kh`
    /// ou `script_lua`, seulement après le verrou du registre et un plan prêt ; la fiche relue doit porter cette sorte).
    #[allow(clippy::too_many_arguments)]
    pub async fn telecharger_archive_de_sorte(
        &self,
        source: &crate::source::Source,
        domaine: &str,
        cible: &Cible,
        sorte_locale: &str,
        public_attendu: Option<&str>,
        version_affichee: Option<&str>,
        dossier: &Path,
        arret: &AtomicBool,
        progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    ) -> Resultat<ArchiveObtenue> {
        cible.verifier()?;
        let mut deja_relu = false;
        loop {
            let pret = match cible {
                Cible::Nexus { mod_id, file_id } => self.attendre_pret(domaine, *mod_id, *file_id, version_affichee, arret, progres).await?,
                Cible::Local { mod_local } => {
                    let (pret, relu) = self.pret_local(domaine, mod_local, sorte_locale).await?;
                    if public_attendu.is_some_and(|p| p != relu.public) {
                        return Err(Erreur::Conflit(LOCAL_PUBLIC_CHANGE.into()));
                    }
                    pret
                }
            };
            let cible = dossier.join(format!("{}.archive", pret.cle));
            let part = dossier.join(format!("{}.part", pret.cle));
            let fichier_etag = dossier.join(format!("{}.etag", pret.cle));
            // M3b : le nom d'origine (Content-Disposition), gardé à côté ; un fichier vide = « Firehouse ne l'a pas dit ».
            let fichier_nom = dossier.join(format!("{}.nom", pret.cle));
            // Déjà là (une pose précédente n'a pas réussi) : gardée si son empreinte est la bonne (son nom d'origine relu
            // s'il est noté ; sinon inconnu — l'appelant la fait recevoir de nouveau SEULEMENT s'il doit la déposer).
            if std::fs::metadata(&cible).is_ok_and(|m| m.is_file() && m.len() == pret.taille) {
                let c = cible.clone();
                let sha = tokio::task::spawn_blocking(move || crate::sauvegarde::empreinte(&c))
                    .await
                    .map_err(|_| Erreur::Disque("Le contrôle de l'archive s'est arrêté.".into()))??;
                if sha.eq_ignore_ascii_case(&pret.sha256) {
                    let _ = std::fs::remove_file(&fichier_etag);
                    let nom_d_origine = lire_nom_garde(&fichier_nom);
                    return Ok(ArchiveObtenue { chemin: cible, taille: pret.taille, sha256: pret.sha256, cle: pret.cle, nom_d_origine });
                }
            }
            std::fs::create_dir_all(dossier)?;
            // L'ETag gardé de la première réponse ; sans lui, rien ne prouve que le `.part` vient du même fichier.
            let etag = std::fs::read_to_string(&fichier_etag).ok().map(|e| e.trim().to_string()).filter(|e| !e.is_empty() && e.len() <= 200);
            if etag.is_none() {
                let _ = std::fs::remove_file(&part);
            }
            // La place : ce qui reste à recevoir (le `.part` déjà là compte).
            let deja = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            if crate::jeux_pc::place_libre(dossier).is_some_and(|l| l < pret.taille.saturating_sub(deja)) {
                return Err(Erreur::Disque(format!("Pas assez de place pour télécharger ce mod ({} à recevoir).", crate::erreurs::taille_lisible(pret.taille.saturating_sub(deja)))));
            }
            let changee = AtomicBool::new(false);
            let horloge = self.horloge;
            let traduire = |statut: u16, corps: &[u8], ra: Option<u64>| {
                let v: Value = serde_json::from_slice(corps).unwrap_or(Value::Null);
                if statut == 409 && v["code"].as_str().is_some_and(|c| c.trim().eq_ignore_ascii_case("archive_changee")) {
                    changee.store(true, Ordering::Relaxed);
                }
                erreur_relais(statut, corps, ra, &mut self.garde(), horloge())
            };
            let sha_attendu = pret.sha256.clone();
            let etag_fichier = fichier_etag.clone();
            let nom_fichier = fichier_nom.clone();
            let entetes = move |h: &reqwest::header::HeaderMap, reprise: bool| -> Resultat<()> {
                // `X-Sha256` (nu) : l'archive servie doit être celle annoncée par `obtenir`, dès la première réponse.
                if let Some(x) = h.get("x-sha256").and_then(|v| v.to_str().ok()) {
                    if !x.trim().eq_ignore_ascii_case(&sha_attendu) {
                        return Err(Erreur::Conflit("Firehouse sert une autre archive que celle annoncée : rien n'est gardé. Réessaie plus tard.".into()));
                    }
                }
                // M3b : le nom d'origine (`Content-Disposition`), noté à chaque réponse qui le porte (200 ou 206) ; une
                // réponse entière sans lui : noté « inconnu » (fichier vide).
                let nom = h.get(reqwest::header::CONTENT_DISPOSITION).and_then(|v| v.to_str().ok()).and_then(nom_de_disposition).filter(|n| n.len() <= 600);
                match nom {
                    Some(n) => std::fs::write(&nom_fichier, n)?,
                    None if !reprise => std::fs::write(&nom_fichier, "")?,
                    None => {}
                }
                // Une réponse ENTIÈRE (200) : son ETag est gardé tel quel pour la prochaine reprise.
                if !reprise {
                    match h.get(reqwest::header::ETAG).and_then(|v| v.to_str().ok()).map(str::trim).filter(|e| !e.is_empty() && e.len() <= 200) {
                        Some(e) => std::fs::write(&etag_fichier, e)?,
                        None => {
                            let _ = std::fs::remove_file(&etag_fichier);
                        }
                    }
                }
                Ok(())
            };
            let o = crate::source::OptionsTelechargement {
                sha256: Some(&pret.sha256),
                plafond: Some(pret.taille),
                si: etag.as_deref(),
                part: Some(&part),
                arret: Some(arret),
                erreur: Some(&traduire),
                entetes: Some(&entetes),
                ..Default::default()
            };
            // La garde vaut aussi pour l'archive (un 429 reçu plus tôt : rien ne repart avant la reprise).
            self.garde().verifier((self.horloge)())?;
            let total = pret.taille;
            let r = source.telecharger_avec(&pret.route, &cible, &o, &|faits, _| progres("telechargement", faits.min(total), total)).await;
            match r {
                Ok(n) if n == pret.taille => {
                    let _ = std::fs::remove_file(&fichier_etag);
                    if !fichier_nom.is_file() {
                        let _ = std::fs::write(&fichier_nom, "");
                    }
                    let nom_d_origine = lire_nom_garde(&fichier_nom);
                    return Ok(ArchiveObtenue { chemin: cible, taille: n, sha256: pret.sha256, cle: pret.cle, nom_d_origine });
                }
                Ok(_) => {
                    let _ = std::fs::remove_file(&cible);
                    let _ = std::fs::remove_file(&fichier_etag);
                    let _ = std::fs::remove_file(&fichier_nom);
                    return Err(Erreur::Serveur("L'archive reçue n'a pas la taille annoncée : elle n'est pas gardée.".into()));
                }
                // L'archive a changé chez Firehouse : le début reçu ne vaut plus rien ; `obtenir` relu UNE fois.
                Err(Erreur::Conflit(_)) if changee.load(Ordering::Relaxed) && !deja_relu => {
                    let _ = std::fs::remove_file(&part);
                    let _ = std::fs::remove_file(&fichier_etag);
                    deja_relu = true;
                }
                Err(e) => {
                    if changee.load(Ordering::Relaxed) {
                        let _ = std::fs::remove_file(&part);
                    }
                    // Plus de `.part` (archive abîmée, trop grosse…) : son ETag (et son nom noté, M3b) ne servent plus à
                    // rien — sauf si l'archive complète d'avant est encore là.
                    if !part.exists() {
                        let _ = std::fs::remove_file(&fichier_etag);
                        if !cible.exists() {
                            let _ = std::fs::remove_file(&fichier_nom);
                        }
                    }
                    return Err(e);
                }
            }
        }
    }
}

/// Une réponse de `obtenir` (ou le 504 `nexus_indisponible` qu'une attente traite).
enum Etape {
    Reponse(Obtenu, Option<u64>),
    Indisponible { detail: String, reessayer_apres: Option<u64> },
}

/// Dit quand l'attente de Firehouse a été arrêtée à la demande.
pub const OBTENTION_ARRETEE: &str = "Préparation du mod arrêtée.";

/// `obtenir` en cours sans `Retry-After` : relu dans ce délai (contrat 1.54 : 10 s). Le RYTHME des rappels est tout
/// entier dans ces constantes (Firehouse, 03/12 : les rappels pendant `en_cours` ne comptent pas dans
/// `obtenir_par_heure`).
pub const OBTENIR_ATTENTE_DEFAUT_S: u64 = 10;
/// Jamais relu plus tôt (un `Retry-After: 0` ne fait pas une boucle serrée).
pub const OBTENIR_ATTENTE_MIN_S: u64 = 2;
/// Jamais attendu plus longtemps d'un coup (un `Retry-After` démesuré).
pub const OBTENIR_ATTENTE_MAX_S: u64 = 5 * 60;
/// Au plus ce temps d'attente en tout (une archive de 50 Go chez Firehouse prend du temps, mais jamais sans fin).
pub const OBTENIR_TOTAL_MAX_S: u64 = 6 * 3600;
/// Abandon après ce temps sans que `recus` avance (ni `en_cours` qui progresse, ni fin d'un 504).
pub const OBTENIR_SANS_PROGRES_MAX_S: u64 = 30 * 60;

/// La réponse de `obtenir` (contrat 1.54, route 5).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Obtenu {
    /// `pret` ou `en_cours` (chaîne ouverte : autre chose est refusé).
    #[serde(default)]
    pub etat: String,
    #[serde(default)]
    pub progression: Option<f64>,
    #[serde(default)]
    pub recus: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(default)]
    pub fichier: Option<FichierObtenu>,
    /// Une proposition seulement (jamais suivie seule).
    #[serde(default)]
    pub remplace_par: Option<Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FichierObtenu {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub taille_octets: Option<u64>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub md5: Option<String>,
}

/// Un fichier prêt chez Firehouse, revérifié : la route à demander au client (sans `/api/jeux/v1`), la clé de
/// l'archive, sa taille et son sha256 (minuscules).
#[derive(Debug, Clone, PartialEq)]
pub struct FichierPret {
    pub route: String,
    pub cle: String,
    pub taille: u64,
    pub sha256: String,
}

impl FichierPret {
    fn depuis(o: &Obtenu) -> Resultat<Self> {
        let refus = || Erreur::Serveur("Firehouse a donné une archive qu'on ne peut pas vérifier : rien n'est téléchargé.".into());
        let f = o.fichier.as_ref().ok_or_else(refus)?;
        let (route, cle) = route_archive(&f.url).ok_or_else(|| Erreur::Refus("Firehouse a donné une adresse d'archive non admise : rien n'est téléchargé.".into()))?;
        let taille = f.taille_octets.filter(|t| *t > 0).ok_or_else(refus)?;
        let sha256 = f.sha256.as_deref().map(|s| s.trim().to_ascii_lowercase()).filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or_else(refus)?;
        Ok(FichierPret { route, cle, taille, sha256 })
    }
}

/// Le préfixe ADMIS d'une adresse d'archive (contrat 1.54 : toujours relative, sous ce chemin).
pub const PREFIXE_ARCHIVE: &str = "/api/jeux/v1/nexus/fichier/";

/// Une adresse d'archive donnée par `obtenir` → (la route pour le client de Firehouse, la clé de l'archive). Refusée
/// (`None`) : une adresse absolue, `..`, `//`, `?`, `#`, `%`, `\`, `:`, une espace ou un caractère de contrôle, une
/// clé vide, démesurée ou faite d'autre chose que de lettres, de chiffres, `-`, `_` et `.`.
pub fn route_archive(url: &str) -> Option<(String, String)> {
    let reste = url.strip_prefix(PREFIXE_ARCHIVE)?;
    let interdit = |c: char| matches!(c, '?' | '#' | '%' | '\\' | ':') || c.is_whitespace() || c.is_control();
    if url.contains("..") || url.contains("//") || url.chars().any(interdit) || url.len() > 512 {
        return None;
    }
    let segments: Vec<&str> = reste.split('/').collect();
    let sur = |s: &str| !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.') && s != "." ;
    if segments.iter().any(|s| !sur(s)) {
        return None;
    }
    let cle = segments.first()?.to_string();
    // La clé nomme des fichiers sur le PC : jamais un nom réservé de Windows (« CON », « nul.x »…), jamais le préfixe des
    // archives des mods LOCAUX (`local-<id>`, contrat 1.79 partie D : deux archives ne partagent jamais un fichier).
    if crate::mods::nom_reserve(&cle) || cle.to_ascii_lowercase().starts_with("local-") {
        return None;
    }
    Some((url.strip_prefix(crate::firehouse::PREFIXE)?.to_string(), cle))
}

/// Une archive téléchargée et vérifiée (sha256), dans le dossier de travail de l'appelant.
#[derive(Debug, Clone, PartialEq)]
pub struct ArchiveObtenue {
    pub chemin: PathBuf,
    pub taille: u64,
    pub sha256: String,
    pub cle: String,
    /// M3b : le nom d'origine du fichier chez Nexus, lu dans `Content-Disposition` (`filename*=UTF-8''…`, relevé réel du
    /// 1.54) et gardé à côté de l'archive (`<clé>.nom`) ; `None` : Firehouse ne l'a pas dit. Revérifié avant tout usage
    /// (`nom_archive_sur`) : il ne sert qu'à déposer l'archive intacte chez un outil (Fluffy), jamais à autre chose.
    pub nom_d_origine: Option<String>,
}

impl ArchiveObtenue {
    /// Seb (03/12) : Firehouse garde les archives ; sur le PC, l'archive part APRÈS une pose réussie, et reste sinon
    /// (pour reprendre sans retélécharger). Son nom gardé à côté part avec elle.
    pub fn retirer_apres_pose(&self, pose_reussie: bool) -> Resultat<()> {
        if pose_reussie && self.chemin.is_file() {
            std::fs::remove_file(&self.chemin)?;
            let _ = std::fs::remove_file(self.chemin.with_extension("nom"));
        }
        Ok(())
    }
}

/// M3b : le nom de fichier d'un en-tête `Content-Disposition` : `filename*=UTF-8''<octets encodés>` d'abord (forme
/// réelle de Firehouse), sinon `filename="…"`. Rien d'autre n'est deviné ; `None` : absent ou illisible.
pub fn nom_de_disposition(v: &str) -> Option<String> {
    let parties: Vec<&str> = v.split(';').map(str::trim).collect();
    for p in &parties {
        if let Some((k, val)) = p.split_once('=') {
            if k.trim().eq_ignore_ascii_case("filename*") {
                let val = val.trim().trim_matches('"');
                let (charset, reste) = val.split_once('\'')?;
                if !charset.eq_ignore_ascii_case("utf-8") {
                    return None;
                }
                let (_, encode) = reste.split_once('\'')?;
                return decoder_pourcent(encode);
            }
        }
    }
    for p in &parties {
        if let Some((k, val)) = p.split_once('=') {
            if k.trim().eq_ignore_ascii_case("filename") {
                let val = val.trim();
                let val = val.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(val);
                return (!val.is_empty()).then(|| val.to_string());
            }
        }
    }
    None
}

/// M3b : le nom d'origine gardé à côté d'une archive (`<clé>.nom`), plafonné ; vide ou illisible : `None`.
fn lire_nom_garde(f: &Path) -> Option<String> {
    if std::fs::metadata(f).map(|m| m.len()).unwrap_or(u64::MAX) > 2048 {
        return None;
    }
    std::fs::read_to_string(f).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// `%XX` → octets, puis UTF-8 strict (un encodage faux : `None`).
fn decoder_pourcent(t: &str) -> Option<String> {
    let o = t.as_bytes();
    let mut r = Vec::with_capacity(o.len());
    let mut i = 0;
    while i < o.len() {
        if o[i] == b'%' {
            let h = std::str::from_utf8(o.get(i + 1..i + 3)?).ok()?;
            r.push(u8::from_str_radix(h, 16).ok()?);
            i += 3;
        } else {
            r.push(o[i]);
            i += 1;
        }
    }
    String::from_utf8(r).ok().filter(|s| !s.is_empty())
}

/// M3b : un nom d'archive qu'on peut poser tel quel sur le disque (le nom d'origine d'un mod déposé chez Fluffy) : un nom
/// de fichier SEUL (jamais un chemin, `..`, un lecteur, un caractère interdit par Windows ou de contrôle, un nom réservé),
/// court, finissant par `.zip`, `.7z` ou `.rar` (les archives que Fluffy lit).
pub fn nom_archive_sur(n: &str) -> bool {
    let bas = n.to_ascii_lowercase();
    (5..=200).contains(&n.chars().count())
        && n.trim() == n
        && !n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !n.chars().any(char::is_control)
        && !n.starts_with('.')
        && !crate::mods::nom_reserve(n)
        && crate::decompression::chemin_sur(n).as_deref() == Some(n)
        && (bas.ends_with(".zip") || bas.ends_with(".7z") || bas.ends_with(".rar"))
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.62 (lot M2c, cœur seulement) : les mods de TOUS les jeux PC. Les formes ci-dessous suivent les exemples
// RÉELS de Firehouse (04/12, `fixtures/nexus162/`) et rien d'autre : une forme jamais montrée est REFUSÉE, jamais
// devinée. Rien n'est encore branché à l'interface.
// ---------------------------------------------------------------------------------------------------------------

/// Un chargeur du savoir (`savoir.chargeurs[]`, ex. SKSE64 : hors Nexus, `mod_id` nul).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Chargeur {
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `GET /nexus/{jeu}/savoir` : `{etat: "inconnu"}` seul, ou la forme complète (`valide` / `a_confirmer`, même forme).
/// Seul `etat` est obligatoire. `activation` est lue À PLAT (`{fichier, format, section, cle, extensions}`) et gardée
/// brute : elle est revérifiée par `mods::verifier_savoir` ; `ne_jamais_ecraser` aussi (une entrée illisible fait refuser
/// le mod entier, jamais ignorée en silence).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavoirNexus {
    #[serde(default)]
    pub jeu: Option<String>,
    pub etat: String,
    #[serde(default)]
    pub revision: Option<String>,
    #[serde(default)]
    pub version_jeu_visee: Option<String>,
    #[serde(default)]
    pub racines: Vec<crate::mods::RacineSavoir>,
    #[serde(default)]
    pub bases_connues: Vec<String>,
    /// Lue telle quelle (Frogtend pose d'après le PLAN, jamais d'après la reconnaissance).
    #[serde(default)]
    pub reconnaissance: Vec<Value>,
    #[serde(default)]
    pub chargeurs: Vec<Chargeur>,
    #[serde(default)]
    pub activation: Option<Value>,
    #[serde(default)]
    pub arguments_lancement: Vec<Value>,
    #[serde(default)]
    pub ne_jamais_ecraser: Vec<Value>,
    #[serde(default)]
    pub sauvegardes: Option<String>,
    #[serde(default)]
    pub a_confirmer: Option<String>,
    /// Annoncé pour Firehouse 4.41.5 (pas encore servi : absent toléré) : `{racine, chemin}` du programme du jeu, pour
    /// lire sa version (`mods::version_exe_du_savoir`). Gardé brut : revérifié à la lecture.
    #[serde(default)]
    pub exe: Option<Value>,
    /// 4.42.3 (04/12) : une phrase à montrer TELLE QUELLE avant la pose et en tête des mods du jeu (ex. RE Engine : le
    /// « Loose File Loader » de REFramework), ou `null`. Toujours présent selon le contrat ; absent toléré (= rien à dire).
    #[serde(default)]
    pub avertissement_pose: Option<String>,
    /// Annoncé par Firehouse (04/12) : la « famille de moteurs » du jeu (ex. `re_engine`), FACULTATIVE. Tolérée (chaîne,
    /// ou toute autre forme : gardée brute), jamais affichée ni utilisée pour l'instant.
    #[serde(default)]
    pub famille: Option<Value>,
    /// M3a (contrat 1.63) : qui pose les mods de ce jeu — `frogtend` (absent ou `null` : comme avant), `fluffy`, `openkh`.
    /// Gardé brut : lu par `mods::verifier_gestionnaire` (autre que `frogtend` : Frogtend ne pose que des outils).
    #[serde(default)]
    pub gestionnaire: Option<Value>,
    /// M3a (contrat 1.63) : l'API graphique du jeu (pour ReShade, lot suivant). Tolérée, gardée brute, jamais utilisée.
    #[serde(default)]
    pub api_graphique: Option<Value>,
    /// Contrat 1.66 : la boutique de ce savoir (présente quand `?boutique=` est donné ; revérifiée par `Relais::savoir`).
    #[serde(default)]
    pub boutique: Option<String>,
    /// Contrat 1.66 : les boutiques pour lesquelles ce savoir est établi (information ; jamais utilisée pour choisir).
    #[serde(default)]
    pub boutiques: Vec<String>,
    /// Contrat 1.66 : où sont les sauvegardes, `{racine, chemin}` ou `null` (inconnu). Gardé brut : revérifié par
    /// `mods::chemin_parties_du_savoir` (une forme illisible = inconnu, jamais devinée).
    #[serde(default)]
    pub parties: Option<Value>,
    /// Contrat 1.66 : pourquoi un savoir est `inconnu` pour cette boutique (« savoir établi pour steam — pas encore pour
    /// gog »), dit tel quel à l'écran.
    #[serde(default)]
    pub motif: Option<String>,
    /// Contrat 1.67 : l'anti-triche du jeu (`aucun`, `present`, `inconnu`), lu de façon TOLÉRANTE ([`AntiTriche::lire`]) :
    /// absent (Firehouse d'avant 1.67) = `None` ; une forme hors des listes fermées = `inconnu`, jamais une erreur.
    #[serde(default, deserialize_with = "lire_anti_triche", skip_serializing_if = "Option::is_none")]
    pub anti_triche: Option<AntiTriche>,
}

/// Contrat 1.67 : l'état de l'anti-triche d'un jeu (liste fermée ; tout le reste = `Inconnu`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatAntiTriche {
    /// Aucun anti-triche (Firehouse : tranché par un admin, ou déduit de PCGamingWiki sans jeu en ligne).
    Aucun,
    /// Au moins un anti-triche connu.
    Present,
    /// On ne sait pas (ou une réponse que Frogtend ne comprend pas).
    #[default]
    Inconnu,
}

/// Contrat 1.67 : la clé `anti_triche` du savoir, NETTOYÉE (noms et phrase sans caractère de contrôle, bornés).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AntiTriche {
    pub etat: EtatAntiTriche,
    /// Les noms (« Easy Anti-Cheat ») : 10 au plus, 60 caractères chacun ; vide sauf pour `present`.
    pub liste: Vec<String>,
    /// `pcgamingwiki` ou `admin` (`None` : forme hors liste, l'état est alors `inconnu`).
    pub source: Option<String>,
    /// `lue` ou `deduite`.
    pub certitude: Option<String>,
    /// La phrase de Firehouse pour une personne novice, seulement pour `present` (300 caractères au plus).
    pub texte: Option<String>,
}

/// Le plafond de la phrase `texte` (contrat 1.67), en caractères.
pub const TEXTE_ANTI_TRICHE_MAX: usize = 300;

impl AntiTriche {
    /// Lit la clé reçue sans jamais échouer : un `etat`, une `source` ou une `certitude` hors des listes fermées, une
    /// `liste` qui n'en est pas une, ou un `aucun` qui nomme un anti-triche (contradictoire) = `inconnu`. `texte` n'est
    /// gardé que pour `present`.
    pub fn lire(v: &Value) -> AntiTriche {
        let inconnu = AntiTriche::default();
        let propre = |t: &str, max: usize| -> Option<String> {
            let t: String = t.chars().filter(|c| !c.is_control() && !format_invisible(*c)).collect::<String>().trim().chars().take(max).collect::<String>().trim().to_string();
            (!t.is_empty()).then_some(t)
        };
        let etat = match v["etat"].as_str() {
            Some("aucun") => EtatAntiTriche::Aucun,
            Some("present") => EtatAntiTriche::Present,
            _ => return inconnu,
        };
        let source = v["source"].as_str().filter(|s| matches!(*s, "pcgamingwiki" | "admin"));
        let certitude = v["certitude"].as_str().filter(|c| matches!(*c, "lue" | "deduite"));
        let (Some(source), Some(certitude)) = (source, certitude) else { return inconnu };
        let Some(brute) = v["liste"].as_array() else { return inconnu };
        let mut liste: Vec<String> = Vec::new();
        for n in brute.iter().filter_map(Value::as_str).filter_map(|n| propre(n, 60)) {
            if liste.len() < 10 && !liste.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
                liste.push(n);
            }
        }
        if etat == EtatAntiTriche::Aucun && !liste.is_empty() {
            return inconnu;
        }
        let texte = if etat == EtatAntiTriche::Present { v["texte"].as_str().and_then(|t| propre(t, TEXTE_ANTI_TRICHE_MAX)) } else { None };
        AntiTriche { etat, liste, source: Some(source.into()), certitude: Some(certitude.into()), texte }
    }
}

/// Les caractères de format Unicode qui ne se voient pas mais changent l'affichage : sens d'écriture (U+202A à U+202E,
/// U+2066 à U+2069), largeur nulle et marques (U+200B à U+200F), U+FEFF.
fn format_invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// `anti_triche` du savoir : absent ou `null` = `None` (Firehouse d'avant 1.67) ; toute autre forme est lue par
/// [`AntiTriche::lire`] (jamais une erreur : le savoir reste lisible).
fn lire_anti_triche<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<AntiTriche>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok((!v.is_null()).then(|| AntiTriche::lire(&v)))
}

/// Les états d'un savoir que Frogtend suit (même forme) : `valide` (relu par un admin), `verifie` (vérifié
/// automatiquement par Firehouse sur les mods populaires : servi EXACTEMENT comme `valide`), `a_confirmer` (préparé par
/// l'IA, pas encore relu : à dire).
pub const ETATS_SAVOIR_UTILISABLES: [&str; 3] = ["valide", "verifie", "a_confirmer"];

impl SavoirNexus {
    /// Un savoir utilisable : `valide`, `verifie` ou `a_confirmer` (même forme).
    pub fn utilisable(&self) -> bool {
        ETATS_SAVOIR_UTILISABLES.contains(&self.etat.as_str())
    }

    /// Contrat 1.67 : l'anti-triche dit par un savoir SERVI (`valide`, `verifie`, `a_confirmer`) ; un savoir `inconnu`
    /// ou un état hors liste ne dit rien (`None`), même s'il portait la clé.
    pub fn anti_triche_servi(&self) -> Option<&AntiTriche> {
        self.anti_triche.as_ref().filter(|_| self.utilisable())
    }

    /// L'avertissement de pose, sans les blancs autour (vide : `None`).
    pub fn avertissement(&self) -> Option<String> {
        self.avertissement_pose.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(String::from)
    }

    /// Contrat 1.66 : le motif d'un savoir `inconnu` (sans les blancs ; vide : `None`), coupé à 300 caractères.
    pub fn motif_inconnu(&self) -> Option<String> {
        let m = self.motif.as_deref().map(str::trim).filter(|t| !t.is_empty())?;
        Some(m.chars().filter(|c| !c.is_control()).take(300).collect())
    }

    /// Contrat 1.66 (U2) : le NOM COURT des chargeurs que Frogtend ne sait pas installer (hors Nexus : `mod_id` nul) et
    /// dont Firehouse dit une note (« SKSE64 (build Epic Games Store) » → « SKSE64 ») : dits dans l'accord de pose. La
    /// note brute (un site, un « build ») n'est jamais montrée.
    pub fn chargeurs_hors_frogtend(&self) -> Vec<String> {
        let mut r: Vec<String> = Vec::new();
        for c in self.chargeurs.iter().filter(|c| c.mod_id.is_none() && c.note.as_deref().is_some_and(|n| !n.trim().is_empty())) {
            let nom: String = c.nom.split('(').next().unwrap_or("").chars().filter(|c| !c.is_control()).take(60).collect::<String>().trim().to_string();
            if !nom.is_empty() && !r.contains(&nom) {
                r.push(nom);
            }
        }
        r.truncate(5);
        r
    }
}

/// Le verdict de compatibilité (route 7 de 1.54) porté par un plan ou une entrée de `liste=tous`. `en_cours` : verdict
/// pas encore calculé (JAMAIS « compatible »).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Compatibilite {
    #[serde(default)]
    pub compatible: Option<bool>,
    #[serde(default)]
    pub certitude: Option<String>,
    #[serde(default)]
    pub raison: Option<String>,
    #[serde(default)]
    pub en_cours: bool,
}

/// Un prérequis Nexus d'une fiche (`prerequis.nexus[]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PrerequisNexus {
    pub mod_id: u64,
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub essentiel: bool,
}

/// Les prérequis d'une fiche. `dlc` et `externes` : vides dans tous les exemples réels, gardés bruts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Prerequis {
    #[serde(default)]
    pub nexus: Vec<PrerequisNexus>,
    #[serde(default)]
    pub dlc: Vec<Value>,
    #[serde(default)]
    pub externes: Vec<Value>,
}

/// La fiche française d'un mod : `GET /nexus/{jeu}/mod/{id}/fiche` (`etat` : `pret` ou `a_ecrire`), et `fiche_fr` des
/// listes (le même objet sans ok/jeu/mod_id/etat). Seul `etat` est obligatoire pour la route ; pour `fiche_fr`, rien.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FicheNexus {
    #[serde(default)]
    pub jeu: Option<String>,
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub etat: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// `technique`, `contenu`, `cosmetique`, `triche`, `autre` (1.46 ; chaîne ouverte).
    #[serde(default, rename = "type")]
    pub type_: Option<String>,
    #[serde(default)]
    pub interet: Option<u8>,
    /// `tous`, `ado`, `adulte` (chaîne ouverte).
    #[serde(default)]
    pub public: Option<String>,
    #[serde(default)]
    pub prerequis: Option<Prerequis>,
    #[serde(default)]
    pub ce_que_ca_change: Option<String>,
    #[serde(default)]
    pub certitude: Option<String>,
    /// `a_confirmer` ou `valide`.
    #[serde(default)]
    pub relecture: Option<String>,
    /// Gardée seulement si servie par Firehouse pour ce mod ([`image_relais`]).
    #[serde(default)]
    pub image: Option<String>,
    /// Annoncé pour Firehouse 4.41.5 (absent toléré).
    #[serde(default)]
    pub image_empreinte: Option<String>,
}

/// Une entrée de `GET /nexus/{jeu}/mods?liste=tous`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModListe {
    pub mod_id: u64,
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub auteur: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub maj_le: Option<String>,
    /// Gardée seulement si servie par Firehouse pour ce mod ([`image_relais`]) : l'adresse du CDN de Nexus, jamais.
    #[serde(default)]
    pub image: Option<String>,
    /// Annoncé pour Firehouse 4.41.5 (absent toléré).
    #[serde(default)]
    pub image_empreinte: Option<String>,
    #[serde(default)]
    pub endorsements: Option<u64>,
    #[serde(default)]
    pub telechargements: Option<u64>,
    #[serde(default)]
    pub fiche_fr: Option<FicheNexus>,
    #[serde(default)]
    pub compatibilite: Option<Compatibilite>,
    /// Listes de recommandés seulement (`public` / `admin`), absents de `liste=tous` dans l'exemple réel.
    #[serde(default)]
    pub liste: Option<String>,
    #[serde(default)]
    pub essentiel: Option<bool>,
    #[serde(default)]
    pub adulte: Option<bool>,
    /// Contrat 1.70 § 1 : la catégorie du mod (une clé de [`CATEGORIES_MODS`]) ; absente d'un Firehouse d'avant 1.70.
    #[serde(default)]
    pub categorie: Option<String>,
    /// Contrat 1.70 § 1 : son nom en français (« Personnages et tenues »).
    #[serde(default)]
    pub categorie_nom: Option<String>,
}

/// Contrat 1.70 § 1 : une catégorie de mods (`cle` de [`CATEGORIES_MODS`], `nom` en français).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CategorieMod {
    pub cle: String,
    #[serde(default)]
    pub nom: String,
}

/// `GET /nexus/{jeu}/mods?liste=tous…`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ListeTous {
    #[serde(default)]
    pub jeu: Option<String>,
    #[serde(default)]
    pub liste: Option<String>,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub offset: u64,
    #[serde(default)]
    pub count: u64,
    /// `null` : « version du jeu non reconnue : compatibilité inconnue pour tous ».
    #[serde(default)]
    pub version_jeu_reconnue: Option<String>,
    /// Plus de 0 : relire la MÊME page, au plus toutes les 30 s.
    #[serde(default)]
    pub verifications_en_cours: u64,
    /// Contrat 1.70 § 1 : les 11 catégories (toujours toutes, même celles que le jeu n'a pas). `None` : un Firehouse
    /// d'avant 1.70 (pas de filtre à proposer).
    #[serde(default)]
    pub categories: Option<Vec<CategorieMod>>,
    /// Contrat 1.70 § 1 : la catégorie filtrée, quand le filtre est posé (`None` : aucun filtre appliqué).
    #[serde(default)]
    pub categorie: Option<String>,
    #[serde(default)]
    pub mods: Vec<ModListe>,
}

/// Une option d'une étape FOMOD (`choisi` : seulement quand des choix ont été envoyés).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChoixFomod {
    pub id: String,
    #[serde(default)]
    pub libelle_fr: String,
    #[serde(default)]
    pub description_fr: Option<String>,
    #[serde(default)]
    pub conseille: bool,
    #[serde(default)]
    pub choisi: Option<bool>,
}

/// Une étape FOMOD (`selection` : `une`, `au_plus_une`, `au_moins_une`, `plusieurs` ; chaîne ouverte).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EtapeFomod {
    #[serde(default)]
    pub titre_fr: String,
    #[serde(default)]
    pub selection: String,
    #[serde(default)]
    pub choix: Vec<ChoixFomod>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fomod {
    #[serde(default)]
    pub etapes: Vec<EtapeFomod>,
    #[serde(default)]
    pub complet: Option<bool>,
    #[serde(default)]
    pub traduction: Option<String>,
}

/// Absent → `None` ; `null` → `Some(None)` ; un objet → `Some(Some(…))` (« absente ≠ null »).
fn absent_ou_null<'de, D, T>(d: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

/// MS3a (contrat 1.70 § 2.1) : un prérequis connu AVANT le oui (`prerequis_attendus` du plan). `besoin` : `requis` ou
/// `facultatif` (une autre valeur : `requis`, le plus prudent) ; `etat` : `posable`, `refuse` ou `inconnu` (une autre
/// valeur, ou une entrée sans `mod_id` : `inconnu` — jamais écartée en silence). `nom` et `motif` : nettoyés et bornés.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PrerequisAttendu {
    pub mod_id: Option<u64>,
    pub nom: Option<String>,
    pub file_id: Option<u64>,
    pub taille_octets: Option<u64>,
    pub besoin: String,
    pub etat: String,
    pub motif: Option<String>,
}

impl PrerequisAttendu {
    pub fn requis(&self) -> bool {
        self.besoin == "requis"
    }
}

/// Un texte de Firehouse pour la personne : sans caractère de contrôle, borné, jamais vide.
fn texte_borne(v: &Value, max: usize) -> Option<String> {
    let t: String = v.as_str()?.trim().chars().filter(|c| !c.is_control()).take(max).collect();
    let t = t.trim().to_string();
    (!t.is_empty()).then_some(t)
}

/// MS3a : `prerequis_attendus` lus un à un (absent, ou pas une liste : `None` — « pas servi » ≠ liste vide).
pub fn prerequis_attendus_lus(v: &Value) -> Option<Vec<PrerequisAttendu>> {
    let l = v.get("prerequis_attendus")?.as_array()?;
    Some(
        l.iter()
            .take(50)
            .map(|x| {
                let mod_id = x["mod_id"].as_u64().filter(|m| *m > 0);
                let besoin = if x["besoin"].as_str() == Some("facultatif") { "facultatif" } else { "requis" };
                // Un refus reste un refus, même sans numéro ; seul un « posable » sans numéro (impossible à poser) est
                // « inconnu » (relecture des experts, 14/12).
                let etat = match x["etat"].as_str() {
                    Some("refuse") => "refuse",
                    Some("posable") if mod_id.is_some() => "posable",
                    _ => "inconnu",
                };
                PrerequisAttendu {
                    mod_id,
                    nom: texte_borne(&x["nom"], 120),
                    file_id: x["file_id"].as_u64(),
                    taille_octets: x["taille_octets"].as_u64(),
                    besoin: besoin.into(),
                    etat: etat.into(),
                    motif: texte_borne(&x["motif"], 400),
                }
            })
            .collect(),
    )
}

/// MS3a (contrat 1.70 § 4) : une durée `{min, max}` en secondes (les deux nombres, sinon `None` ; dans l'ordre).
pub fn duree_s_lue(v: &Value) -> Option<DureeEstimee> {
    let (a, b) = (v.get("min")?.as_u64()?, v.get("max")?.as_u64()?);
    Some(DureeEstimee { min: a.min(b), max: a.max(b) })
}

/// MS3a : les clés du contrat 1.70 portées par le plan d'un mod seul (dans chaque état). Toutes FACULTATIVES : absentes =
/// un Firehouse plus ancien, le comportement d'avant est gardé.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Plan170 {
    /// `None` : pas servi (≠ `Some(vec![])`, servi vide).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prerequis_attendus: Option<Vec<PrerequisAttendu>>,
    /// Absent → `None` ; `null` → `Some(None)` (on ne sait pas) ; sinon `Some(Some(b))`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touche_parties: Option<Option<bool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touche_parties_motif: Option<String>,
    /// En SECONDES (contrat 1.70 § 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duree_estimee_s: Option<DureeEstimee>,
    /// L'archive et les outils du plan (un outil déjà posé compté quand même : un « au plus »), SANS les prérequis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub octets_a_transferer: Option<u64>,
    /// Firehouse 4.100.1 (réponse Q4) : la somme des tailles connues des prérequis posables, 0 si aucun.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub octets_prerequis: Option<u64>,
}

impl Plan170 {
    /// Lu dans la réponse du plan (une forme inattendue d'une clé : comme absente).
    pub fn lu(v: &Value) -> Self {
        Plan170 {
            prerequis_attendus: prerequis_attendus_lus(v),
            touche_parties: match v.get("touche_parties") {
                None => None,
                Some(Value::Null) => Some(None),
                Some(x) => x.as_bool().map(Some),
            },
            touche_parties_motif: texte_borne(&v["touche_parties_motif"], 400),
            duree_estimee_s: duree_s_lue(&v["duree_estimee_s"]),
            octets_a_transferer: v["octets_a_transferer"].as_u64(),
            octets_prerequis: v["octets_prerequis"].as_u64(),
        }
    }

    /// Un prérequis REQUIS refusé (le mod est alors refusé, contrat 1.70 § 2.1) : son nom et son motif.
    pub fn requis_refuse(&self) -> Option<&PrerequisAttendu> {
        self.prerequis_attendus.as_ref()?.iter().find(|p| p.requis() && p.etat == "refuse")
    }
}

impl<'de> Deserialize<'de> for Plan170 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        Ok(Plan170::lu(&Value::deserialize(d)?))
    }
}

/// Un plan `pret` ou `a_choisir` (`GET /nexus/{jeu}/mod/{id}/fichier/{fid}/plan`). `actions` reste brute : analysée une
/// à une par [`analyser_actions`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanNexus {
    #[serde(default)]
    pub jeu: Option<String>,
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub file_id: Option<u64>,
    /// Contrat 1.79 partie D : le plan d'un mod LOCAL porte son identifiant (16 hexadécimaux), jamais `mod_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_local: Option<String>,
    pub etat: String,
    #[serde(default)]
    pub etat_savoir: Option<String>,
    #[serde(default)]
    pub revision_savoir: Option<String>,
    #[serde(default)]
    pub revision_plan: Option<String>,
    #[serde(default)]
    pub taille_decompressee: Option<u64>,
    #[serde(default)]
    pub actions: Vec<Value>,
    /// `null` (pas de FOMOD) ou l'objet.
    #[serde(default)]
    pub fomod: Option<Fomod>,
    #[serde(default)]
    pub fichiers: Option<u64>,
    #[serde(default)]
    pub fichiers_couverts: Option<u64>,
    /// Absente (plan demandé sans version du jeu) ≠ `null`.
    #[serde(default, deserialize_with = "absent_ou_null", skip_serializing_if = "Option::is_none")]
    pub compatibilite: Option<Option<Compatibilite>>,
    #[serde(default)]
    pub version_jeu_reconnue: Option<String>,
    /// Annoncé pour Firehouse 4.41.5 (pas encore servi : absent toléré) : le sha256 de l'archive gardée ; présent, il
    /// est comparé à l'archive téléchargée AVANT de poser (différent = refus).
    #[serde(default)]
    pub archive_sha256: Option<String>,
    /// M3a (contrat 1.63) : `[{sorte, quand, texte}]` pour la personne, gardés bruts (lus par [`avertissements_lus`]).
    #[serde(default)]
    pub avertissements: Vec<Value>,
    /// M3a (contrat 1.63) : les gestes à faire à la main APRÈS la pose (au plus 2 selon la réponse de Frogtend). Forme : un
    /// seul exemple réel, VIDE ; gardés bruts, lus par [`gestes_a_la_main`] (seul `geste_court` en chaîne est accepté).
    #[serde(default)]
    pub a_la_main: Vec<Value>,
    /// M3c (contrat 1.63 lot 3) : `{presets: [..]}` quand le mod est un PRESET ReShade (gardé brut ; seule sa présence
    /// compte : un autre preset déjà choisi se dit en français simple).
    #[serde(default)]
    pub preset_reshade: Option<Value>,
    /// MS3a (contrat 1.70) : prérequis attendus, « touche aux parties », durée en secondes, octets à transférer.
    #[serde(flatten)]
    pub p170: Plan170,
}

/// Ce que rend la route du plan.
#[derive(Debug, Clone, PartialEq)]
pub enum ReponsePlan {
    Pret(PlanNexus),
    /// Un FOMOD avec des choix à faire (redemander avec `?choix=`, cumulés).
    AChoisir(PlanNexus),
    /// Tout autre état (`a_obtenir`, `refuse`, `a_la_main`, `inconnu`…) : ARRÊT avant tout téléchargement sur le PC.
    /// Seuls `motif` et `texte` sont gardés, et seulement s'ils sont des chaînes (formes non montrées : rien d'autre).
    /// M3a (contrat 1.63, réponse de Firehouse du 04/12) : `avertissements` porté aussi par un plan arrêté (`a_obtenir`
    /// surtout : lu dès ce plan pour entrer dans le premier accord) ; absent = liste vide. Gardés bruts.
    /// M3b (lot 2 : « plan a_obtenir : avertissements (attendus) et a_la_main ») : les gestes à la main portés par un plan
    /// arrêté, lus dès ce plan pour entrer dans le premier accord ; absent = liste vide. Gardés bruts.
    /// M3c (contrat 1.63 lot 3, D5d) : `effets_absents` d'un preset refusé (les effets que personne ne fournit), lus un à
    /// un (chaînes courtes seulement) ; absent = liste vide.
    /// M3c : `outils_attendus` d'un plan `a_obtenir` — les clés des outils que le mod exigera, calculées sur l'aperçu
    /// (SERVI : contrat 1.63 et 1.64 (a), « servi aussi dans le plan `a_obtenir` d'un mod seul », docs/PROJET-CONTRAT-
    /// 1.64-RECU.md) ; `None` : absent (outils pas encore connus). Une clé douteuse est écartée.
    /// `preset` : le plan porte `preset_reshade`.
    Arret {
        etat: String,
        motif: Option<String>,
        texte: Option<String>,
        avertissements: Vec<Value>,
        a_la_main: Vec<Value>,
        effets_absents: Vec<String>,
        outils_attendus: Option<Vec<String>>,
        preset: bool,
        /// MS3a (contrat 1.70) : les clés portées par un plan dans CHAQUE état (`a_obtenir` surtout).
        p170: Plan170,
    },
    /// 400 `choix_invalide` : le `detail` de Firehouse, à montrer.
    ChoixInvalide(String),
    /// 409 `plan_change` (exemple réel du 04/12) : le `detail` de Firehouse et le NOUVEAU plan (porté à plat dans
    /// `plan`, de la forme d'un 200), déjà lu. Relire ce qui sera posé et redemander l'accord si les actions changent.
    PlanChange { detail: String, nouveau: Box<ReponsePlan> },
}

/// Le mod a changé chez Firehouse (409 `plan_change`) : relire le plan, redemander l'accord.
pub const PLAN_CHANGE: &str = "Le mod a changé chez Firehouse depuis ta dernière lecture : relis ce qui sera posé avant de dire oui.";

impl ReponsePlan {
    /// Le plan prêt, ou l'erreur à dire (un plan qui n'est pas prêt ne se pose jamais).
    pub fn pret(self) -> Resultat<PlanNexus> {
        match self {
            ReponsePlan::Pret(p) => Ok(p),
            ReponsePlan::AChoisir(_) => Err(Erreur::Refus("Ce mod demande des choix avant d'être posé.".into())),
            ReponsePlan::Arret { etat, motif, texte, effets_absents, .. } => Err(Erreur::Refus(message_arret(&etat, motif.as_deref(), texte.as_deref(), &effets_absents))),
            ReponsePlan::ChoixInvalide(d) => Err(Erreur::Refus(format!("Ces choix ne vont pas ensemble : {d}."))),
            ReponsePlan::PlanChange { .. } => Err(Erreur::Conflit(PLAN_CHANGE.into())),
        }
    }
}

/// M3c : ce qu'on dit d'un plan arrêté — un preset dont des effets manquent (`effets_absents`, D5d) : leur NOMBRE seul,
/// en français simple (jamais un nom de fichier) ; sinon [`texte_arret`].
pub fn message_arret(etat: &str, motif: Option<&str>, texte: Option<&str>, effets_absents: &[String]) -> String {
    match effets_absents.len() {
        0 => texte_arret(etat, motif, texte),
        1 => "Ce preset a besoin d'un effet d'image que Firehouse n'a pas encore : rien n'est téléchargé.".into(),
        n => format!("Ce preset a besoin de {n} effets d'image que Firehouse n'a pas encore : rien n'est téléchargé."),
    }
}

/// M3c : `outils_attendus` d'un plan (facultatif) : `None` s'il est absent (ou n'est pas une liste) ; sinon ses clés
/// d'outil de forme sûre, sans doublon (une autre : écartée).
pub fn outils_attendus_lus(v: &Value) -> Option<Vec<String>> {
    let l = v.get("outils_attendus")?.as_array()?;
    let mut r: Vec<String> = Vec::new();
    for c in l.iter().filter_map(Value::as_str) {
        if crate::mods_outils::cle_outil_sure(c) && !r.iter().any(|x| x == c) {
            r.push(c.to_string());
        }
    }
    Some(r)
}

/// M3c : `effets_absents` d'un plan, lus un à un : des noms courts sur une ligne (un autre : écarté), sans doublon.
pub fn effets_absents_lus(v: &Value) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    for e in v["effets_absents"].as_array().into_iter().flatten() {
        let Some(t) = e.as_str().map(str::trim) else { continue };
        if t.is_empty() || t.chars().count() > 120 || t.chars().any(char::is_control) || r.iter().any(|x| x == t) {
            continue;
        }
        r.push(t.to_string());
    }
    r
}

/// Contrat 1.66 (C7) : l'état interne d'un plan `inconnu` pour la BOUTIQUE du jeu (ou d'un Firehouse trop ancien pour
/// elle) : son `texte` est notre phrase, dite seule (jamais « ne connaît pas encore ce jeu »).
pub const ETAT_BOUTIQUE_INCONNUE: &str = "boutique_inconnue";

/// C7 : un arrêt `boutique_inconnue` qui dit `phrase` (rien d'autre n'est lu de la réponse).
pub fn arret_boutique(phrase: String) -> ReponsePlan {
    ReponsePlan::Arret {
        etat: ETAT_BOUTIQUE_INCONNUE.into(),
        motif: None,
        texte: Some(phrase),
        avertissements: Vec::new(),
        a_la_main: Vec::new(),
        effets_absents: Vec::new(),
        outils_attendus: None,
        preset: false,
        p170: Plan170::default(),
    }
}

/// Ce qu'on dit d'un plan arrêté (`motif`/`texte` de Firehouse quand il y en a).
pub fn texte_arret(etat: &str, motif: Option<&str>, texte: Option<&str>) -> String {
    if etat == ETAT_BOUTIQUE_INCONNUE {
        return texte.map(str::trim).filter(|t| !t.is_empty()).unwrap_or("Firehouse ne sait pas encore poser ce mod pour la version de ce jeu installée ici.").to_string();
    }
    let debut = match etat {
        "a_la_main" => "Ce mod s'installe à la main : Frogtend ne le pose pas.",
        "refuse" => "Firehouse refuse de poser ce mod.",
        "a_obtenir" => "Firehouse n'a pas encore ce fichier : il faut d'abord le lui faire obtenir.",
        // Firehouse 4.100.1 (14/12) : pas de savoir de pose pour ce jeu, ou pas encore pour cette boutique (jamais
        // « Nexus muet » : l'obtenir n'y changerait rien, donc jamais « réessaie plus tard »).
        "inconnu" => "Firehouse ne sait pas encore poser les mods de ce jeu sur cette copie.",
        _ => "Ce mod ne peut pas être posé pour l'instant.",
    };
    let net = |x: Option<&str>| x.map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    // `a_la_main` : le texte (ce qu'il faut faire) d'abord, le motif à côté ; `refuse` et le reste : le motif d'abord.
    let (premier, second) = if etat == "a_la_main" { (net(texte), net(motif)) } else { (net(motif), net(texte)) };
    let mut r = debut.to_string();
    for x in [premier, second].into_iter().flatten() {
        r.push(' ');
        r.push_str(&x);
    }
    r
}

/// Une action du plan que Frogtend sait exécuter. Liste FERMÉE de ce qui a été montré par un exemple réel.
#[derive(Debug, Clone, PartialEq)]
pub enum ActionPlan {
    /// Un prérequis à poser AVANT (exemple réel ArchiveXL 4198 → RED4ext 2380) ; `file_id` nul : le fichier principal
    /// le plus récent, choisi par l'orchestration (jamais par la pose).
    /// MS3a (contrat 1.70 § 2.3) : `facultatif` (un preset ReShade) : la personne peut le décocher, le plan reste valable
    /// sans lui ; absent (Firehouse plus ancien) : `false`.
    InstallerPrerequis { cle: String, mod_id: u64, file_id: Option<u64>, facultatif: bool },
    PoserMod(crate::mods::PoserMod),
    Activer(String),
    /// M3a (contrat 1.63) : un OUTIL du registre à installer AVANT le mod (clé de forme sûre ; sa présence dans le
    /// registre est vérifiée par l'appelant).
    InstallerOutil(String),
    /// M3a (contrat 1.63) : une clé écrite dans un fichier de réglages (forme réelle seulement).
    IniCle(crate::mods_outils::IniCle),
    /// M3b (contrat 1.63 lot 2, exemple réel D4c) : l'archive du mod copiée INTACTE dans un sous-dossier d'une racine du
    /// savoir de base `outil` (ex. `fluffy_mods`, `Mods/`). `vers` finit toujours par « / », jamais vide.
    DeposerArchive { vers_racine: String, vers: String },
    /// M5a (contrat 1.63 lot 4a, exemples réels `trainer_1`/`trainer_2`) : un programme d'un outil lancé À CÔTÉ du jeu
    /// (un trainer). Jamais exécuté par la pose d'un mod : seulement par le lancement « avec le trainer ».
    OutilACote(OutilACote),
    /// Lot 1.77 : lancer une COMMANDE d'un outil du plan (liste fermée du registre) après la pose du mod ; ses
    /// paramètres sont revérifiés contre la commande par la pose (et dès le plan, contre le registre).
    ExecuterOutil(crate::mods_outils::ExecuterOutil),
    /// Lot 1.77 : une valeur écrite dans un fichier XML d'outil (`Config.xml` de BodySlide).
    XmlValeur(crate::mods_xml::XmlValeur),
}

/// M5a : l'action `outil_a_cote` (forme RÉELLE du § J) : `programme {base: "outil", outil: <cle>, chemin}`,
/// `dossier_travail: "outil"`, `quand: "apres_jeu"`, `fermer_avec_le_jeu: true` — toute autre valeur : refus prudent.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OutilACote {
    pub cle: String,
    /// Le programme, relatif au dossier de l'outil.
    pub chemin: String,
    /// Les arguments du plan, et seulement eux (exemples réels : aucun).
    pub arguments: Vec<String>,
    /// Les secondes à attendre APRÈS la fenêtre visible du jeu (plafonnées à `DELAI_TRAINER_MAX_S`).
    pub delai_s: u64,
    pub admin: bool,
    /// Les versions du programme du jeu confirmées ou couvertes (pour le dire).
    pub version_exe: Vec<String>,
    pub touches: Vec<ToucheTrainer>,
}

/// M5a : le délai d'un trainer après la fenêtre du jeu, au plus (réponse de Frogtend au § J : plafond total 180 s).
pub const DELAI_TRAINER_MAX_S: u64 = 180;

impl OutilACote {
    /// Lit et revérifie une action `outil_a_cote` ; une forme non montrée par les exemples réels est refusée.
    pub fn depuis(a: &Value) -> Resultat<Self> {
        let illisible = || Erreur::Refus("Le plan de ce trainer est illisible : rien n'est lancé.".into());
        let cle = a["cle"].as_str().filter(|c| crate::mods_outils::cle_outil_sure(c)).ok_or_else(illisible)?;
        let p = &a["programme"];
        if p["base"].as_str() != Some("outil") || p["outil"].as_str() != Some(cle) {
            return Err(illisible());
        }
        let chemin = p["chemin"].as_str().filter(|c| programme_relatif_sur(c)).ok_or_else(illisible)?;
        if a["dossier_travail"].as_str() != Some("outil") || a["quand"].as_str() != Some("apres_jeu") || a["fermer_avec_le_jeu"].as_bool() != Some(true) {
            return Err(crate::mods_outils::pas_encore_gere("un programme lancé autrement qu'à côté du jeu"));
        }
        let arguments: Vec<String> = match a.get("arguments") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(l)) if l.len() <= 16 => {
                l.iter().map(|x| x.as_str().filter(|s| !s.is_empty() && s.len() <= 200 && !s.contains(['\r', '\n', '\0', '"', '\\'])).map(String::from).ok_or_else(illisible)).collect::<Resultat<_>>()?
            }
            _ => return Err(illisible()),
        };
        let delai_s = a["delai_s"].as_u64().ok_or_else(illisible)?.min(DELAI_TRAINER_MAX_S);
        let admin = a["admin"].as_bool().ok_or_else(illisible)?;
        let version_exe = a["version_exe"].as_array().map(|l| l.iter().filter_map(Value::as_str).filter(|v| v.len() <= 40 && !v.chars().any(char::is_control)).map(String::from).collect()).unwrap_or_default();
        let touches: Vec<ToucheTrainer> = match a.get("touches") {
            None | Some(Value::Null) => Vec::new(),
            Some(t) => serde_json::from_value(t.clone()).map_err(|_| illisible())?,
        };
        if touches.len() > TOUCHES_MAX || !touches.iter().all(ToucheTrainer::valable) {
            return Err(illisible());
        }
        Ok(OutilACote { cle: cle.into(), chemin: chemin.into(), arguments, delai_s, admin, version_exe, touches })
    }
}

/// Les actions d'un plan, analysées UNE À UNE : seules `installer_prerequis`, `poser_mod`, `activer`, (M3a, contrat
/// 1.63 lot 1) `installer_outil` et `ini_cle`, (M3b, lot 2) `deposer_archive` et (M5a, lot 4a) `outil_a_cote` (un
/// trainer : refusé dans la pose d'un mod, exécuté seulement par le lancement avec le trainer), (lot 1.77)
/// `executer_outil` et `xml_valeur` sont acceptées ; toute autre (`argument_lancement` : aucun savoir réel n'en porte ;
/// inconnue) fait refuser le mod (pas de forme supposée).
pub fn analyser_actions(actions: &[Value]) -> Resultat<Vec<ActionPlan>> {
    let illisible = || Erreur::Refus("Le plan de pose de ce mod est illisible : rien n'est installé.".into());
    let mut r = Vec::new();
    for a in actions {
        match a["action"].as_str() {
            Some("poser_mod") => r.push(ActionPlan::PoserMod(serde_json::from_value(a.clone()).map_err(|_| illisible())?)),
            Some("installer_prerequis") => {
                // `file_id` : présent, nombre ou `null` (forme réelle) ; `cle` : une chaîne courte.
                let cle = a["cle"].as_str().filter(|c| !c.trim().is_empty() && c.len() <= 128).ok_or_else(illisible)?;
                let mod_id = a["mod_id"].as_u64().ok_or_else(illisible)?;
                let file_id = match a.get("file_id") {
                    Some(Value::Null) => None,
                    Some(f) => Some(f.as_u64().ok_or_else(illisible)?),
                    None => return Err(illisible()),
                };
                let facultatif = a["facultatif"].as_bool().unwrap_or(false);
                r.push(ActionPlan::InstallerPrerequis { cle: cle.to_string(), mod_id, file_id, facultatif });
            }
            Some("activer") => {
                let v = a["valeur"].as_str().filter(|v| !v.trim().is_empty()).ok_or_else(illisible)?;
                r.push(ActionPlan::Activer(v.to_string()));
            }
            // M3a : `installer_outil {cle}` (forme réelle D3) ; une clé de forme non sûre : le mod est refusé.
            Some("installer_outil") => {
                let cle = a["cle"].as_str().filter(|c| crate::mods_outils::cle_outil_sure(c)).ok_or_else(illisible)?;
                r.push(ActionPlan::InstallerOutil(cle.to_string()));
            }
            Some("ini_cle") => r.push(ActionPlan::IniCle(crate::mods_outils::IniCle::depuis(a)?)),
            // M3b : `deposer_archive {vers_racine, vers}` (forme réelle D4c) ; `vers` : un dossier relatif sûr finissant
            // par « / » (jamais vide, jamais `..`, jamais absolu) ; toute autre forme : le mod est refusé.
            Some("deposer_archive") => {
                let vers_racine = a["vers_racine"].as_str().filter(|r| (1..=64).contains(&r.len()) && !r.contains(['\r', '\n', '\0'])).ok_or_else(illisible)?;
                let vers = a["vers"].as_str().ok_or_else(illisible)?;
                let sans = vers.strip_suffix('/').filter(|v| !v.is_empty()).ok_or_else(illisible)?;
                if crate::decompression::chemin_sur(sans).as_deref() != Some(sans) || sans.split('/').any(crate::mods::nom_reserve) {
                    return Err(illisible());
                }
                r.push(ActionPlan::DeposerArchive { vers_racine: vers_racine.to_string(), vers: vers.to_string() });
            }
            // M5a : `outil_a_cote` (forme réelle du § J) ; lu ici, exécuté seulement par le lancement avec le trainer.
            Some("outil_a_cote") => r.push(ActionPlan::OutilACote(OutilACote::depuis(a)?)),
            // Lot 1.77 : lues strictement ici ; revérifiées contre le registre par la pose.
            Some("executer_outil") => r.push(ActionPlan::ExecuterOutil(crate::mods_outils::ExecuterOutil::depuis(a)?)),
            Some("xml_valeur") => r.push(ActionPlan::XmlValeur(crate::mods_xml::XmlValeur::depuis(a)?)),
            // Contrat 1.79 B, étape 1 : lue STRICTEMENT (une forme hors règles fait refuser le plan entier), puis
            // refusée tant que le dialogue avec KHPCPatchManager (étape 2) n'existe pas — jamais exécutée.
            Some("patcher_collection") => {
                crate::patchs_kh::PatcherCollection::depuis(a)?;
                return Err(crate::patchs_kh::attend_la_suite());
            }
            // Contrat 1.79 C : lue STRICTEMENT (clés exactes), puis refusée tant que Seb n'a pas ouvert les scripts.
            Some("poser_fichier") => {
                crate::lua_kh::PoserFichierSeul::depuis(a, None)?;
                return Err(crate::lua_kh::attend_la_suite());
            }
            Some(autre) => {
                // Le nom de l'action seulement s'il est court et sûr (jamais un texte arbitraire).
                let nom = if autre.len() <= 40 && autre.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') { format!(" (« {autre} »)") } else { String::new() };
                return Err(Erreur::Refus(format!("Ce mod demande une étape pas encore gérée par Frogtend{nom} : il n'est pas posé.")));
            }
            None => return Err(illisible()),
        }
    }
    Ok(r)
}

/// Garde-fou d'adresse pour un id de choix FOMOD : des caractères sûrs seulement (lettres, chiffres, `_`, `-`), court.
/// La vraie vérification : l'id fait partie des choix REÇUS ([`ids_du_fomod`]).
pub fn id_choix_sur(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Les ids de tous les choix d'un FOMOD reçu.
pub fn ids_du_fomod(f: &Fomod) -> Vec<String> {
    f.etapes.iter().flat_map(|e| e.choix.iter().map(|c| c.id.clone())).collect()
}

/// 1.62 : l'image d'un mod n'est gardée que si elle est servie par Firehouse pour CE jeu et CE mod
/// (`/api/jeux/v1/nexus/{jeu}/mod/{id}/image…`) ; une adresse du CDN de Nexus (ou toute autre) : jamais.
pub fn image_relais(image: Option<String>, domaine: &str, mod_id: u64) -> Option<String> {
    let i = image?;
    let prefixe = format!("/api/jeux/v1/nexus/{domaine}/mod/{mod_id}/image");
    let reste = i.strip_prefix(&prefixe)?;
    let suite_sure = reste.is_empty() || reste.starts_with('/') || reste.starts_with('?') || reste.starts_with('.');
    let sure = !i.contains("..") && !i.contains("//") && !i.contains('\\') && !i.chars().any(|c| c.is_whitespace() || c.is_control()) && i.len() <= 512;
    (suite_sure && sure).then_some(i)
}

/// Une `image_empreinte` (4.41.5) : 24 chiffres hexadécimaux minuscules.
pub fn empreinte_valable(e: &str) -> bool {
    e.len() == 24 && e.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// 4.41.5 : l'image d'un mod et son empreinte vont ENSEMBLE (route relative de Firehouse pour ce mod, 24 hexa) ; sinon
/// ni l'une ni l'autre (rien à garder sous une empreinte douteuse).
pub fn image_et_empreinte(image: Option<String>, empreinte: Option<String>, domaine: &str, mod_id: u64) -> (Option<String>, Option<String>) {
    match (image_relais(image, domaine, mod_id), empreinte.filter(|e| empreinte_valable(e))) {
        (Some(i), Some(e)) => (Some(i), Some(e)),
        _ => (None, None),
    }
}

/// Le dossier (dans celui du profil) où sont gardées les vignettes des mods (oublié avec le compte, `Noyau::oublier`).
pub(crate) const DOSSIER_VIGNETTES: &str = "vignettes-mods";

/// Les largeurs de vignette servies par Firehouse (4.41.5).
pub const LARGEURS_VIGNETTE: [u32; 3] = [160, 320, 640];

/// Une vignette au plus (WebP de quelques Ko ; 640 px : bien moins).
const VIGNETTE_MAX: usize = 4 * 1024 * 1024;

/// Les listes de mods autres que `tous` (contrat 1.62, route 2 ; `tendances` : une `liste=`, les 10 mods du moment,
/// gardés 1 h chez Firehouse — contrat 1.70 § 1, jamais un `tri=`).
pub const LISTES: [&str; 5] = ["recommandes", "essentiels", "recherche", "populaires", "tendances"];

/// Contrat 1.70 § 1 : les 11 catégories de mods, liste FERMÉE (`?categorie=` de toutes les listes).
pub const CATEGORIES_MODS: [&str; 11] = ["correctifs", "visuels", "interface", "gameplay", "contenu", "apparence", "audio", "outils", "traductions", "triche", "autres"];

/// Contrat 1.70 § 1 : une catégorie hors de la liste fermée n'est jamais envoyée.
pub fn categorie_du_contrat(c: &str) -> bool {
    CATEGORIES_MODS.contains(&c)
}

/// Un filtre de catégorie refusé (sur place, ou par Firehouse : 400 `corps_invalide` sur la route des listes).
pub const FILTRE_INCONNU: &str = "Ce filtre n'est pas connu de Firehouse.";

/// Le paramètre `categorie=…` d'une liste de mods (vide ou blanc : aucun filtre) ; hors de la liste fermée : refusé sur
/// place, rien ne part.
fn parametre_categorie(categorie: Option<&str>) -> Resultat<Option<String>> {
    match categorie.map(str::trim).filter(|c| !c.is_empty()) {
        None => Ok(None),
        Some(c) if categorie_du_contrat(c) => Ok(Some(format!("categorie={}", crate::source::encoder(c)))),
        Some(_) => Err(Erreur::Refus(FILTRE_INCONNU.into())),
    }
}

/// Relire la MÊME page de `liste=tous` moins de 30 s après une lecture qui avait encore des vérifications en cours.
pub const RELECTURE_TROP_TOT: &str = "La compatibilité de ces mods est encore en cours de vérification chez Firehouse : relis la page dans quelques secondes.";

/// Le délai minimal entre deux lectures de la même page de `liste=tous` tant que des vérifications y sont en cours.
pub const RELECTURE_MIN_S: u64 = 30;

/// Une `revision_plan` (8 hexadécimaux dans les exemples ; jusqu'à 64 admis).
fn revision_valable(r: &str) -> bool {
    (1..=64).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_hexdigit())
}

/// La version du jeu envoyée au relais (au moins une des deux pour `liste=tous`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersionJeu {
    /// Contrat 1.66 : la boutique du jeu installé (liste fermée), envoyée avec le PLAN d'un mod ou d'un pack
    /// (`parametre_boutique`, à part : `parametres` ne la met pas, et les listes de MODS ne l'envoient pas) ; `None` : le
    /// plan de 1.65. MS3c (contrat 1.71) : la liste des PACKS, le pack et sa copie l'envoient aussi (`nexus_packs`).
    pub boutique: Option<String>,
    pub affichee: Option<String>,
    pub exe: Option<String>,
}

impl VersionJeu {
    /// Contrat 1.66 : `boutique=…` pour un plan (une boutique hors de la liste fermée n'est jamais envoyée).
    pub(crate) fn parametre_boutique(&self) -> Option<String> {
        self.boutique.as_deref().filter(|b| boutique_du_contrat(b)).map(|b| format!("boutique={b}"))
    }

    pub(crate) fn parametres(&self) -> Vec<String> {
        let mut p = Vec::new();
        if let Some(v) = self.affichee.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            p.push(format!("version_affichee={}", crate::source::encoder(v)));
        }
        if let Some(v) = self.exe.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            p.push(format!("version_exe={}", crate::source::encoder(v)));
        }
        p
    }
}

/// Au plus ce nombre d'entrées par page des listes de mods (contrat 1.62).
pub const COUNT_MAX: u64 = 50;

impl<'a> Relais<'a> {
    /// `GET /nexus/{jeu}/savoir[?boutique=…]`. Contrat 1.66 : `boutique` (liste fermée, sinon refusé sur place) demande le
    /// savoir de CETTE boutique ; absente, la réponse de 1.65. Une réponse pour une autre boutique : illisible.
    /// Toujours relu en entier (jamais `If-None-Match`) : c'est la lecture de la POSE, de Cheat Engine et des packs.
    pub async fn savoir(&self, domaine: &str, boutique: Option<&str>) -> Resultat<SavoirNexus> {
        Ok(self.savoir_si(domaine, boutique, None).await?.valeur)
    }

    /// ZR1-f2 (contrat 1.75) : comme [`Relais::savoir`], revalidé par l'ETag du savoir `gardee` (celui de l'ÉCRAN, gardé
    /// en mémoire seulement) : un 304 accepté ([`revalider`]) rend le savoir gardé tel quel.
    pub async fn savoir_si(&self, domaine: &str, boutique: Option<&str>, gardee: Option<(&str, &SavoirNexus)>) -> Resultat<Revalidee<SavoirNexus>> {
        verifier_domaine(domaine)?;
        let route = match boutique {
            Some(b) if !boutique_du_contrat(b) => return Err(Erreur::Refus("Cette boutique n'est pas connue de Firehouse.".into())),
            Some(b) => format!("/{domaine}/savoir?boutique={b}"),
            None => format!("/{domaine}/savoir"),
        };
        let Some(r) = self.lire_revalide(&route, &[], gardee.map(|(e, _)| e)).await? else {
            // Un 304 accepté : le savoir gardé repasse les MÊMES contrôles qu'un savoir reçu.
            let (e, s) = gardee.ok_or_else(|| Erreur::Serveur(REPONSE_ILLISIBLE.into()))?;
            return Ok(Revalidee { valeur: savoir_controle(domaine, boutique, s.clone())?, etag: Some(e.trim().to_string()), inchangee: true });
        };
        let etag = r.etag.a_ranger();
        let valeur = savoir_controle(domaine, boutique, lire(&r.octets)?)?;
        Ok(Revalidee { valeur, etag, inchangee: false })
    }
}

/// Le savoir reçu (200) ou gardé (304), revérifié : le bon jeu, la bonne boutique, un Firehouse d'avant 1.66 traité (C1).
fn savoir_controle(domaine: &str, boutique: Option<&str>, s: SavoirNexus) -> Resultat<SavoirNexus> {
    if s.jeu.as_deref().is_some_and(|j| j != domaine) {
        return Err(Erreur::Serveur(AUTRE_JEU.into()));
    }
    match (boutique, s.boutique.as_deref()) {
        (Some(demandee), Some(recue)) if demandee != recue => {
            return Err(Erreur::Serveur(REPONSE_ILLISIBLE.into()));
        }
        // C1 : un Firehouse d'avant 1.66 (boutique ignorée) : sa réponse ne vaut que pour Steam et GOG.
        (Some(demandee), None) if !reponse_sans_boutique_acceptee(demandee) => {
            return Ok(SavoirNexus {
                jeu: Some(domaine.to_string()),
                etat: "inconnu".into(),
                boutique: Some(demandee.to_string()),
                motif: Some(MOTIF_TROP_ANCIEN.into()),
                ..Default::default()
            });
        }
        _ => {}
    }
    Ok(s)
}

impl<'a> Relais<'a> {
    /// Une page de `GET /nexus/{jeu}/mods?…` (paramètres déjà vérifiés). Contrat 1.70 § 1 : un 400 `corps_invalide` sur
    /// cette route est un filtre refusé par Firehouse ([`FILTRE_INCONNU`], jamais rejoué) ; les autres 400 sont traduits
    /// comme partout. Une réponse pour un autre jeu, ou filtrée sur une AUTRE catégorie que celle demandée : illisible.
    /// La catégorie absente de la réponse alors qu'elle était demandée : un Firehouse d'avant 1.70 (filtre ignoré), rendu
    /// tel quel (`categorie: None` le dit à l'interface).
    ///
    /// ZR1-f2 (contrat 1.75) : `gardee` (l'ETag et la première page gardés pour ce profil) revalide la page ; un 304
    /// accepté ([`revalider`]) rend la page gardée (`inchangee`), après les MÊMES contrôles qu'une page reçue.
    async fn page_de_mods(&self, domaine: &str, p: &[String], categorie: Option<&str>, gardee: Option<(&str, &ListeTous)>) -> Resultat<Revalidee<ListeTous>> {
        let route = format!("/{domaine}/mods?{}", p.join("&"));
        let demandee = categorie.map(str::trim).filter(|c| !c.is_empty());
        let Some(r) = self.lire_revalide(&route, &[400], gardee.map(|(e, _)| e)).await? else {
            let (e, l) = gardee.ok_or_else(|| Erreur::Serveur(REPONSE_ILLISIBLE.into()))?;
            return Ok(Revalidee { valeur: page_controlee(domaine, demandee, l.clone())?, etag: Some(e.trim().to_string()), inchangee: true });
        };
        let (statut, octets, ra, etag) = (r.statut, r.octets, r.reessayer_apres, r.etag.a_ranger());
        if statut == 400 {
            let code = serde_json::from_slice::<Value>(&octets).ok().and_then(|v| v["code"].as_str().map(|c| c.trim().to_ascii_lowercase()));
            // Revue du contrat (15/12) : « filtre inconnu » seulement quand une catégorie est partie ; sinon le 400
            // concerne un autre paramètre et garde sa traduction habituelle (le motif de Firehouse n'est pas perdu).
            if demandee.is_some() && code.as_deref() == Some("corps_invalide") {
                return Err(Erreur::Refus(FILTRE_INCONNU.into()));
            }
            let maintenant = (self.horloge)();
            return Err(erreur_relais_question(statut, &octets, ra, &mut self.garde(), maintenant, question_de_lecture(&reqwest::Method::GET, &route).as_deref()));
        }
        Ok(Revalidee { valeur: page_controlee(domaine, demandee, lire(&octets)?)?, etag, inchangee: false })
    }

}

/// Une page reçue (200) ou gardée (304), revérifiée : le bon jeu, et la catégorie demandée si la réponse en dit une.
fn page_controlee(domaine: &str, demandee: Option<&str>, l: ListeTous) -> Resultat<ListeTous> {
    if l.jeu.as_deref().is_some_and(|j| j != domaine) {
        return Err(Erreur::Serveur(AUTRE_JEU.into()));
    }
    if let (Some(d), Some(r)) = (demandee, l.categorie.as_deref()) {
        if d != r {
            return Err(Erreur::Serveur(REPONSE_ILLISIBLE.into()));
        }
    }
    Ok(l)
}

impl<'a> Relais<'a> {
    /// `GET /nexus/{jeu}/mods?liste=tous&offset&count&version_affichee&version_exe&q&tri&categorie` (au moins une
    /// version ; `count` ramené à 1..=50 ; `tri` : `endorsements`, `downloads` ou `maj` ; `categorie` : une clé de
    /// [`CATEGORIES_MODS`], contrat 1.70 § 1, refusée sur place sinon).
    #[allow(clippy::too_many_arguments)]
    pub async fn mods_tous(&self, domaine: &str, offset: u64, count: u64, version: &VersionJeu, q: Option<&str>, tri: Option<&str>, categorie: Option<&str>) -> Resultat<ListeTous> {
        Ok(self.mods_tous_si(domaine, offset, count, version, q, tri, categorie, None).await?.valeur)
    }

    /// ZR1-f2 : comme [`Relais::mods_tous`], revalidée par `gardee` (ETag et page gardés : voir `page_de_mods`).
    #[allow(clippy::too_many_arguments)]
    pub async fn mods_tous_si(&self, domaine: &str, offset: u64, count: u64, version: &VersionJeu, q: Option<&str>, tri: Option<&str>, categorie: Option<&str>, gardee: Option<(&str, &ListeTous)>) -> Resultat<Revalidee<ListeTous>> {
        verifier_domaine(domaine)?;
        let mut p = vec!["liste=tous".to_string(), format!("offset={offset}"), format!("count={}", count.clamp(1, COUNT_MAX))];
        let v = version.parametres();
        if v.is_empty() {
            return Err(Erreur::Refus("La version du jeu est inconnue : Frogtend ne peut pas demander les mods compatibles.".into()));
        }
        p.extend(v);
        if let Some(q) = q.map(str::trim).filter(|q| !q.is_empty()) {
            p.push(format!("q={}", crate::source::encoder(q)));
        }
        if let Some(t) = tri {
            if !["endorsements", "downloads", "maj"].contains(&t) {
                return Err(Erreur::Refus("Ce tri des mods n'existe pas.".into()));
            }
            p.push(format!("tri={t}"));
        }
        // Dans `p`, donc dans la clé de la page : une page filtrée ne se confond jamais avec la même page sans filtre.
        p.extend(parametre_categorie(categorie)?);
        // La même page relue trop tôt alors que des vérifications y étaient en cours : refusée sur place (rien ne part).
        let page = format!("{domaine}?{}", p.join("&"));
        {
            let maintenant = (self.horloge)();
            let mut g = self.garde();
            g.relectures.retain(|_, (t, _)| maintenant.saturating_sub(*t) < 3600);
            if let Some((t, true)) = g.relectures.get(&page) {
                if maintenant.saturating_sub(*t) < RELECTURE_MIN_S {
                    return Err(Erreur::Refus(RELECTURE_TROP_TOT.into()));
                }
            }
        }
        let mut l = self.page_de_mods(domaine, &p, categorie, gardee).await?;
        let maintenant = (self.horloge)();
        self.garde().relectures.insert(page, (maintenant, l.valeur.verifications_en_cours > 0));
        // Une page gardée repasse le même nettoyage qu'une page reçue (une règle durcie vaut aussi pour la mémoire).
        nettoyer_images(&mut l.valeur, domaine);
        Ok(l)
    }

    /// `GET /nexus/{jeu}/mods?liste=recommandes|essentiels|tendances|recherche&q=|populaires&tri=&categorie=` (`offset`,
    /// `count` ≤ 50 ; `categorie` : contrat 1.70 § 1, refusée sur place hors de la liste fermée). Les entrées portent
    /// `liste` (`public` / `admin`) et `essentiel` ; images comme partout ([`image_et_empreinte`]).
    #[allow(clippy::too_many_arguments)]
    pub async fn mods_liste(&self, domaine: &str, liste: &str, offset: u64, count: u64, q: Option<&str>, tri: Option<&str>, categorie: Option<&str>) -> Resultat<ListeTous> {
        Ok(self.mods_liste_si(domaine, liste, offset, count, q, tri, categorie, None).await?.valeur)
    }

    /// ZR1-f2 : comme [`Relais::mods_liste`], revalidée par `gardee` (ETag et page gardés : voir `page_de_mods`).
    #[allow(clippy::too_many_arguments)]
    pub async fn mods_liste_si(&self, domaine: &str, liste: &str, offset: u64, count: u64, q: Option<&str>, tri: Option<&str>, categorie: Option<&str>, gardee: Option<(&str, &ListeTous)>) -> Resultat<Revalidee<ListeTous>> {
        verifier_domaine(domaine)?;
        if !LISTES.contains(&liste) {
            return Err(Erreur::Refus("Cette liste de mods n'existe pas.".into()));
        }
        let mut p = vec![format!("liste={liste}"), format!("offset={offset}"), format!("count={}", count.clamp(1, COUNT_MAX))];
        match q.map(str::trim).filter(|q| !q.is_empty()) {
            Some(q) => p.push(format!("q={}", crate::source::encoder(q))),
            None if liste == "recherche" => return Err(Erreur::Refus("Que faut-il chercher ?".into())),
            None => {}
        }
        if let Some(t) = tri {
            // Contrat 1.70 § 1 : `tendances` est une `liste=` (voir [`LISTES`]), jamais un `tri=`.
            if !["endorsements", "downloads"].contains(&t) {
                return Err(Erreur::Refus("Ce tri des mods n'existe pas.".into()));
            }
            p.push(format!("tri={t}"));
        }
        p.extend(parametre_categorie(categorie)?);
        let mut l = self.page_de_mods(domaine, &p, categorie, gardee).await?;
        nettoyer_images(&mut l.valeur, domaine);
        Ok(l)
    }

    /// 4.41.5 : la vignette d'un mod (`GET` de la route relative REÇUE, `?largeur=` 160, 320 ou 640), gardée PAR PROFIL
    /// sous `<dossier du profil>/vignettes-mods/<jeu>/<mod_id>-<largeur>-<empreinte>.webp`, sans revalidation (empreinte
    /// changée = image changée : l'ancienne de ce mod est alors effacée, dans ce dossier seulement). Écriture atomique ;
    /// `Content-Type: image/webp` exigé. Hors ligne : la même empreinte à une autre largeur, sinon rien. `None` : pas
    /// d'image (404 neutre : adulte pour ce profil, ou sans image).
    #[allow(clippy::too_many_arguments)]
    pub async fn image_mod(&self, domaine: &str, mod_id: u64, image: &str, empreinte: &str, largeur: u32, dossier_profil: &Path) -> Resultat<Option<PathBuf>> {
        verifier_domaine(domaine)?;
        if !LARGEURS_VIGNETTE.contains(&largeur) || !empreinte_valable(empreinte) {
            return Err(Erreur::Refus("Vignette demandée pas valable.".into()));
        }
        let route = image_relais(Some(image.to_string()), domaine, mod_id)
            .and_then(|i| i.strip_prefix(crate::firehouse::PREFIXE).map(String::from))
            .ok_or_else(|| Erreur::Refus("Cette image n'est pas servie par Firehouse : Frogtend ne la suit pas.".into()))?;
        let route = format!("{route}{}largeur={largeur}", if route.contains('?') { '&' } else { '?' });
        let dossier = dossier_profil.join(DOSSIER_VIGNETTES).join(domaine);
        let nom = |w: u32| format!("{mod_id}-{w}-{empreinte}.webp");
        let fichier = dossier.join(nom(largeur));
        if fichier.is_file() {
            return Ok(Some(fichier));
        }
        let b = match self.client.brute(reqwest::Method::GET, &route, None, &[]).await {
            Ok(b) => b,
            // Hors ligne : la même image (même empreinte) à une autre largeur, sinon rien.
            Err(Erreur::Reseau(_)) => return Ok(LARGEURS_VIGNETTE.iter().map(|w| dossier.join(nom(*w))).find(|f| f.is_file())),
            Err(e) => return Err(e),
        };
        if b.statut == 404 {
            return Ok(None);
        }
        if !(200..300).contains(&b.statut) {
            return Err(crate::firehouse::erreur_du_statut(b.statut, &b.octets));
        }
        let webp = b.octets.len() >= 12 && b.octets.starts_with(b"RIFF") && &b.octets[8..12] == b"WEBP";
        if b.type_contenu.as_deref() != Some("image/webp") || !webp || b.octets.len() > VIGNETTE_MAX {
            return Err(Erreur::Serveur("Firehouse a envoyé une vignette illisible.".into()));
        }
        std::fs::create_dir_all(&dossier)?;
        let tmp = dossier.join(format!("{}.tmp", nom(largeur)));
        std::fs::write(&tmp, &b.octets)?;
        std::fs::rename(&tmp, &fichier).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })?;
        // Les vignettes de CE mod sous une autre empreinte (l'image a changé) : effacées, dans ce dossier seulement.
        if let Ok(l) = std::fs::read_dir(&dossier) {
            for e in l.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                let Some(reste) = n.strip_prefix(&format!("{mod_id}-")).and_then(|r| r.strip_suffix(".webp")) else { continue };
                let Some((w, emp)) = reste.split_once('-') else { continue };
                if w.parse::<u32>().is_ok_and(|w| LARGEURS_VIGNETTE.contains(&w)) && empreinte_valable(emp) && emp != empreinte && e.file_type().is_ok_and(|t| t.is_file()) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        Ok(Some(fichier))
    }

    /// `GET /nexus/{jeu}/mod/{id}/fiche` : `etat` `pret` (la fiche) ou `a_ecrire` (rien d'autre). `None` : inconnu (404).
    pub async fn fiche(&self, domaine: &str, mod_id: u64) -> Resultat<Option<FicheNexus>> {
        verifier_domaine(domaine)?;
        let o = match self.appeler(reqwest::Method::GET, &format!("/{domaine}/mod/{mod_id}/fiche"), None).await {
            Ok(o) => o,
            Err(Erreur::Introuvable(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut f: FicheNexus = lire(&o)?;
        (f.image, f.image_empreinte) = image_et_empreinte(f.image.take(), f.image_empreinte.take(), domaine, mod_id);
        if f.etat.is_none() {
            return Err(Erreur::Serveur(REPONSE_ILLISIBLE.into()));
        }
        if f.jeu.as_deref().is_some_and(|j| j != domaine) || f.mod_id.is_some_and(|m| m != mod_id) {
            return Err(Erreur::Serveur("Firehouse a répondu pour un autre mod.".into()));
        }
        Ok(Some(f))
    }

    /// `GET /nexus/{jeu}/mod/{id}/fichier/{fid}/plan[?choix=…][&revision_plan=…][&version_affichee=…][&version_exe=…]`.
    /// `choix` : TOUS les choix faits jusqu'ici (cumulés), chacun pris parmi `ids_recus` (les choix du FOMOD déjà reçu,
    /// [`ids_du_fomod`]) puis encodé ; `None` : paramètre absent ; `Some(&[])` : `choix=` vide (« aucune option »).
    /// `revision_plan` (relevé réel du 04/12) : JAMAIS avec de nouveaux choix (celle d'un `a_choisir` ne vaut jamais celle
    /// d'un plan résolu → 409) ; seulement pour relire un plan déjà montré et accepté, avec exactement les mêmes choix. Le 400
    /// `choix_invalide` et le 409 `plan_change` sont LUS (variantes à part) ; toute autre erreur est traduite comme
    /// partout (garde 429/504 comprise). Le jeu, le mod et le fichier reçus doivent être ceux demandés.
    #[allow(clippy::too_many_arguments)]
    pub async fn plan(&self, domaine: &str, mod_id: u64, file_id: u64, choix: Option<&[String]>, ids_recus: &[String], revision_plan: Option<&str>, version: &VersionJeu) -> Resultat<ReponsePlan> {
        self.plan_cible(domaine, &Cible::Nexus { mod_id, file_id }, choix, ids_recus, revision_plan, version).await
    }

    /// Contrat 1.79 partie D : le plan d'un fichier de Nexus (comme [`Relais::plan`]) OU d'un mod LOCAL gardé par
    /// Firehouse (`GET /nexus/{jeu}/local/{mod_local}/plan[?choix=…][&revision_plan=…][&boutique=…]` : ni version du
    /// jeu, ni repli « Firehouse trop ancien » — la route est née après 1.66). Le `mod_local` est revérifié AVANT tout
    /// appel ; la réponse doit porter le même.
    #[allow(clippy::too_many_arguments)]
    pub async fn plan_cible(&self, domaine: &str, cible: &Cible, choix: Option<&[String]>, ids_recus: &[String], revision_plan: Option<&str>, version: &VersionJeu) -> Resultat<ReponsePlan> {
        verifier_domaine(domaine)?;
        cible.verifier()?;
        let mut p = Vec::new();
        if let Some(choix) = choix {
            if choix.iter().any(|c| !id_choix_sur(c) || !ids_recus.contains(c)) {
                return Err(Erreur::Refus("Un choix d'installation de ce mod n'est pas valable.".into()));
            }
            p.push(format!("choix={}", choix.iter().map(|c| crate::source::encoder(c)).collect::<Vec<_>>().join(",")));
        }
        if let Some(r) = revision_plan {
            if !revision_valable(r) {
                return Err(Erreur::Refus("La révision du plan de ce mod n'est pas valable.".into()));
            }
            p.push(format!("revision_plan={r}"));
        }
        if matches!(cible, Cible::Nexus { .. }) {
            p.extend(version.parametres());
        }
        p.extend(version.parametre_boutique());
        let parametres = if p.is_empty() { String::new() } else { format!("?{}", p.join("&")) };
        let route = match cible {
            Cible::Nexus { mod_id, file_id } => format!("/{domaine}/mod/{mod_id}/fichier/{file_id}/plan{parametres}"),
            Cible::Local { mod_local } => format!("/{domaine}/local/{mod_local}/plan{parametres}"),
        };
        let (statut, o, ra) = self.appeler_brut_sauf(reqwest::Method::GET, &route, None, &[400, 409]).await?;
        let v: Value = serde_json::from_slice(&o).unwrap_or(Value::Null);
        // Contrat 1.66 : un plan calculé pour une AUTRE boutique que celle demandée n'est jamais suivi.
        if let (Some(demandee), Some(recue)) = (version.boutique.as_deref(), v.get("boutique").and_then(Value::as_str)) {
            if demandee != recue {
                return Err(Erreur::Serveur(REPONSE_ILLISIBLE.into()));
            }
        }
        match (statut, v["code"].as_str()) {
            (400, Some("choix_invalide")) => {
                let d = v["detail"].as_str().map(str::trim).filter(|d| !d.is_empty()).unwrap_or("choix impossible");
                return Ok(ReponsePlan::ChoixInvalide(d.to_string()));
            }
            (409, Some("plan_change")) => {
                let detail = v["detail"].as_str().map(str::trim).filter(|d| !d.is_empty()).unwrap_or("le plan a changé").to_string();
                // Le nouveau plan, de la forme d'un 200 (jeu, mod et fichier revérifiés) ; absent : illisible.
                let nouveau = v.get("plan").filter(|p| p.is_object()).ok_or_else(|| Erreur::Serveur(REPONSE_ILLISIBLE.into()))?;
                let nouveau = lire_plan_cible(nouveau, domaine, cible)?;
                if matches!(nouveau, ReponsePlan::PlanChange { .. }) {
                    return Err(Erreur::Serveur(REPONSE_ILLISIBLE.into()));
                }
                return Ok(ReponsePlan::PlanChange { detail, nouveau: Box::new(nouveau) });
            }
            (400 | 409, _) => {
                let maintenant = (self.horloge)();
                return Err(erreur_relais(statut, &o, ra, &mut self.garde(), maintenant));
            }
            _ => {}
        }
        let mut r = lire_plan_cible(&v, domaine, cible)?;
        // Un mod local : le plan tel quel (son motif est montré tel quel, jamais remplacé par notre phrase).
        if let (Some(b), Cible::Nexus { .. }) = (version.boutique.as_deref(), cible) {
            let recue = v.get("boutique").and_then(Value::as_str).is_some();
            // C1 : un Firehouse d'avant 1.66 (boutique ignorée) : son plan ne vaut que pour Steam et GOG.
            if !recue && !reponse_sans_boutique_acceptee(b) {
                return Ok(arret_boutique(format!("{MOTIF_TROP_ANCIEN} : rien n'est installé.")));
            }
            // C7 + U1 : `inconnu` pour CETTE boutique : notre phrase (le motif brut de Firehouse n'est pas montré).
            if recue && matches!(&r, ReponsePlan::Arret { etat, .. } if etat == "inconnu") {
                r = arret_boutique(format!("Firehouse ne sait pas encore poser ce mod pour la version {} de ce jeu : rien n'est installé.", crate::boutiques_pc::nom_boutique(b)));
            }
        }
        Ok(r)
    }

    /// M2d : `POST /nexus/demandes` (amendement « à la demande » + § 4 quater, exemples RÉELS du 04/12) : demande à
    /// Firehouse de préparer les mods d'un jeu. Au moins une clé et un titre (sinon refusé sur place, rien ne part).
    /// 404 neutre : jeu réservé ou inconnu de Firehouse.
    ///
    /// Besoin 72 (accepté par Firehouse, 04/12) : `jeu` (le jeu de Nexus déjà retenu) part s'il y en a un ; un 400
    /// `jeu_invalide` fait renvoyer la demande SANS `jeu`, une seule fois.
    pub async fn demander(&self, corps: &CorpsDemande) -> Resultat<Demande> {
        corps.verifier()?;
        let mut corps = corps.clone();
        loop {
            let c = serde_json::to_value(&corps).map_err(|_| Erreur::Disque("Demande impossible à préparer.".into()))?;
            let (statut, o, ra) = self.appeler_brut_sauf(reqwest::Method::POST, "/demandes", Some(&c), &[400, 404]).await?;
            match statut {
                404 => return Err(Erreur::Introuvable(DEMANDE_INCONNUE.into())),
                400 => {
                    let v: Value = serde_json::from_slice(&o).unwrap_or(Value::Null);
                    if v["code"].as_str() == Some("jeu_invalide") && corps.jeu.is_some() {
                        corps.jeu = None;
                        continue;
                    }
                    let maintenant = (self.horloge)();
                    return Err(erreur_relais(400, &o, ra, &mut self.garde(), maintenant));
                }
                _ => return lire_demande(&o, None),
            }
        }
    }

    /// M2d : `GET /nexus/demandes/{demande_id}` (au plus une fois par minute : c'est l'appelant qui tient le rythme).
    /// 404 : la demande n'est plus visible pour ce profil.
    pub async fn demande(&self, demande_id: u64) -> Resultat<Demande> {
        let o = match self.appeler(reqwest::Method::GET, &format!("/demandes/{demande_id}"), None).await {
            Ok(o) => o,
            Err(Erreur::Introuvable(_)) => return Err(Erreur::Introuvable(DEMANDE_PERDUE.into())),
            Err(e) => return Err(e),
        };
        lire_demande(&o, Some(demande_id))
    }

    /// Contrat 1.66 : `POST /nexus/correspondances` — dit à Firehouse le jeu de Nexus que la personne a CHOISI pour un
    /// jeu de boutique (jamais envoyé seul : seulement après son choix parmi des candidats « moyenne »). Rend `proposee`
    /// ou `etablie` (un jeton admin établit d'emblée). Envoyé UNE fois : jamais rejoué ici. 404 : Nexus ne connaît pas ce
    /// jeu ; 409 `deja_etablie` : ce jeu est déjà relié à un autre ; 400 : traduit comme partout.
    pub async fn correspondance(&self, c: &CorpsCorrespondance) -> Resultat<String> {
        if !boutique_du_contrat(&c.boutique) || !crate::boutiques::id_epic_sur(&c.id) {
            return Err(Erreur::Refus("Ce jeu de boutique n'a pas un identifiant valable.".into()));
        }
        verifier_domaine(&c.domaine)?;
        let corps = serde_json::to_value(c).map_err(|_| Erreur::Disque("Demande impossible à préparer.".into()))?;
        let (statut, o, _) = self.appeler_brut_sauf(reqwest::Method::POST, "/correspondances", Some(&corps), &[400, 404, 409]).await?;
        let v: Value = serde_json::from_slice(&o).unwrap_or(Value::Null);
        match statut {
            404 => Err(Erreur::Introuvable(CORRESPONDANCE_INCONNUE.into())),
            // C5 : le `code` du 409 est lu : `deja_etablie` a sa phrase ; un autre, une phrase neutre.
            409 => Err(Erreur::Conflit(if v["code"].as_str() == Some("deja_etablie") { CORRESPONDANCE_DEJA_ETABLIE } else { CORRESPONDANCE_CONFLIT }.into())),
            // C5 : 400 : notre phrase (la garde n'a rien à retenir d'un corps refusé).
            400 => Err(Erreur::Refus(CORRESPONDANCE_INCOMPRISE.into())),
            _ => match v["etat"].as_str() {
                Some(e @ ("proposee" | "etablie")) => Ok(e.to_string()),
                _ => Err(Erreur::Serveur(REPONSE_ILLISIBLE.into())),
            },
        }
    }
}

/// Contrat 1.66 : 404 au `POST /nexus/correspondances`.
pub const CORRESPONDANCE_INCONNUE: &str = "Nexus Mods ne connaît pas ce jeu : ton choix n'a pas pu être dit à Firehouse.";
/// Contrat 1.66 : 409 `deja_etablie` au `POST /nexus/correspondances`.
pub const CORRESPONDANCE_DEJA_ETABLIE: &str = "Ce jeu est déjà relié à un autre jeu de Nexus Mods dans Firehouse ; un admin peut le changer dans Firehouse.";
/// C5 : un autre 409 au `POST /nexus/correspondances` (code inconnu ou absent).
pub const CORRESPONDANCE_CONFLIT: &str = "Firehouse n'a pas pu retenir ce choix pour l'instant.";
/// C5 : 400 au `POST /nexus/correspondances`.
pub const CORRESPONDANCE_INCOMPRISE: &str = "Firehouse n'a pas compris ce choix.";

/// Contrat 1.66 : le corps de `POST /nexus/correspondances` (`epic_namespace`, `epic_item` facultatifs : absents, ils ne
/// partent pas).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CorpsCorrespondance {
    pub boutique: String,
    pub id: String,
    pub domaine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epic_namespace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epic_item: Option<String>,
}

/// 404 neutre au `POST /nexus/demandes`.
pub const DEMANDE_INCONNUE: &str = "Firehouse ne connaît pas ce jeu (ou ne le montre pas à ce profil) : il ne peut pas en préparer les mods.";
/// 404 au `GET /nexus/demandes/{id}`.
/// Dit après « Firehouse n'a pas pu préparer les mods de ce jeu : » (sans redoubler « Firehouse »).
pub const DEMANDE_PERDUE: &str = "la demande n'est plus retrouvée (tu peux la refaire)";

/// La version du jeu envoyée avec une demande (`{exe}` seulement : c'est la seule que Frogtend lit de façon fiable).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VersionDemande {
    pub exe: String,
}

/// Le corps de `POST /nexus/demandes` : `{media_id?, gog_id?, steam_appid?, launchbox_id?, titre, version_jeu: null |
/// {exe}}`. Les clés absentes ne partent pas ; `version_jeu` part toujours (`null` si inconnue). Formes des clés tirées
/// des exemples réels : `steam_appid` et `launchbox_id` en CHAÎNES (`{steam_appid: "2050650"}`, `{launchbox_id:
/// "199527"}`), `gog_id` aussi (comme `/nexus/jeux`) ; `media_id` en nombre (le numéro de la fiche Firehouse).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CorpsDemande {
    /// Besoin 72 : le jeu de Nexus déjà retenu pour ce profil et ce jeu (FACULTATIF ; ignoré par Firehouse 4.42.x, plus
    /// tard prioritaire). `[a-z0-9]{1,60}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jeu: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gog_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steam_appid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launchbox_id: Option<String>,
    pub titre: String,
    pub version_jeu: Option<VersionDemande>,
}

impl CorpsDemande {
    /// Au moins une clé et un titre ; les clés de boutique et de LaunchBox : des chiffres seulement.
    pub fn verifier(&self) -> Resultat<()> {
        let chiffres = |c: &Option<String>| c.as_deref().is_none_or(|c| !c.is_empty() && c.len() <= 20 && c.bytes().all(|b| b.is_ascii_digit()));
        if self.titre.trim().is_empty() || self.titre.chars().count() > 300 {
            return Err(Erreur::Refus("Ce jeu n'a pas de titre : Frogtend ne peut pas le demander à Firehouse.".into()));
        }
        if self.media_id.is_none_or(|m| m <= 0) && self.gog_id.is_none() && self.steam_appid.is_none() && self.launchbox_id.is_none() {
            return Err(Erreur::Refus(
                "Frogtend ne sait pas assez de choses sur ce jeu (ni fiche Firehouse, ni boutique, ni base LaunchBox) pour le demander à Firehouse.".into(),
            ));
        }
        if !chiffres(&self.gog_id) || !chiffres(&self.steam_appid) || !chiffres(&self.launchbox_id) || self.media_id.is_some_and(|m| m <= 0) {
            return Err(Erreur::Refus("Les numéros de ce jeu ne sont pas valables : rien n'est demandé.".into()));
        }
        if self.jeu.as_deref().is_some_and(|j| !jeu_demande_valable(j)) {
            return Err(Erreur::Refus("Le jeu de Nexus retenu n'est pas valable : rien n'est demandé.".into()));
        }
        if self.version_jeu.as_ref().is_some_and(|v| v.exe.trim().is_empty() || v.exe.len() > 64) {
            return Err(Erreur::Refus("La version du jeu n'est pas valable : rien n'est demandé.".into()));
        }
        Ok(())
    }
}

/// Besoin 72 : un jeu de Nexus envoyé avec une demande, `[a-z0-9]{1,60}`.
pub fn jeu_demande_valable(j: &str) -> bool {
    (1..=60).contains(&j.len()) && j.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.79 (partie A) : `jeux_nexus` — une fiche peut porter PLUSIEURS jeux de Nexus (une collection : Kingdom
// Hearts HD 1.5+2.5 ReMIX = quatre jeux, chacun ses mods). Servi dans `GET /jeu/{id}`, les demandes (POST et GET) et
// `GET /nexus/jeux` (seulement sur un candidat de collection). Firehouse contrôle à l'écriture ; Frogtend RECONTRÔLE
// tout à la lecture (une seule fonction pure, [`controler_jeux_nexus`]) et ne devine jamais rien.
// ---------------------------------------------------------------------------------------------------------------

/// Contrat 1.79 : au plus 12 jeux par fiche (au-delà, Firehouse refuse l'ajout : `collection_pleine`).
pub const PLAFOND_JEUX_NEXUS: usize = 12;
/// Contrat 1.79 : `sous_titre_fr` a 80 caractères au plus.
pub const PLAFOND_SOUS_TITRE: usize = 80;

/// Le programme d'un jeu de la collection : TOUJOURS sous la racine `jeu`, chemin relatif sûr, fini par `.exe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExeCollection {
    pub racine: String,
    pub chemin: String,
}

/// Un jeu de Nexus d'une fiche, RECONTRÔLÉ par [`controler_jeux_nexus`] (jamais tel que reçu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntreeCollection {
    pub domaine: String,
    /// Texte simple de 80 caractères au plus ; `""` : pas nommé (l'écran prend alors le titre de la fiche et l'ordre).
    pub sous_titre_fr: String,
    pub exe: Option<ExeCollection>,
    pub principal: bool,
    /// Liste fermée [`ETATS_DEMANDE`] ; hors liste : `en_preparation`.
    pub etat: String,
}

/// La collection d'une fiche, contrôlée : les entrées gardées, dans l'ordre servi, et si Firehouse a servi quelque
/// chose hors du contrat (à journaliser, avec le numéro du jeu seul).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JeuxNexusControles {
    pub entrees: Vec<EntreeCollection>,
    pub contrat_non_tenu: bool,
}

impl JeuxNexusControles {
    /// Le jeu PRINCIPAL (`None` : aucun — Firehouse n'en a marqué aucun : aucun programme n'est alors rangé).
    pub fn principal(&self) -> Option<&EntreeCollection> {
        self.entrees.iter().find(|e| e.principal)
    }
    /// Une fiche à PLUSIEURS jeux : la personne choisit le sien (jamais deviné).
    pub fn multiple(&self) -> bool {
        self.entrees.len() > 1
    }
    pub fn contient(&self, domaine: &str) -> bool {
        self.entrees.iter().any(|e| e.domaine == domaine)
    }
}

/// Un sous-titre servi : texte simple (ni `<` ni `>`, ni caractère de contrôle), 80 caractères au plus, sans blancs
/// autour ; sinon `None` (l'entrée garde alors `""`).
fn sous_titre_sur(t: &str) -> Option<String> {
    let t = t.trim();
    (t.chars().count() <= PLAFOND_SOUS_TITRE && !t.chars().any(|c| c == '<' || c == '>' || c.is_control())).then(|| t.to_string())
}

/// Un programme servi : `null`, ou `{racine: "jeu", chemin}` relatif sûr (des `/`, ni `..` ni `:`, déjà sous sa forme
/// propre) fini par `.exe` — la même règle que les programmes rangés des Mods PC. `Err` : hors du contrat (l'entrée reste,
/// sans programme).
fn exe_sur(v: &Value) -> Result<Option<ExeCollection>, ()> {
    if v.is_null() {
        return Ok(None);
    }
    let (Some("jeu"), Some(c)) = (v["racine"].as_str(), v["chemin"].as_str()) else { return Err(()) };
    let propre = crate::decompression::chemin_sur(c).as_deref() == Some(c) && c.len() <= 260;
    if !propre || !c.to_ascii_lowercase().ends_with(".exe") {
        return Err(());
    }
    Ok(Some(ExeCollection { racine: "jeu".into(), chemin: c.to_string() }))
}

/// Contrat 1.79 : `jeux_nexus` tel que reçu (absent, `null` ou autre chose qu'une liste : aucune entrée) → la collection
/// RECONTRÔLÉE (pur). Une entrée sans domaine valable est écartée ; un domaine déjà vu : la première entrée gardée ; au
/// plus 12 entrées ; un sous-titre hors règle → `""` ; un programme hors règle → `null` (l'entrée reste) ; un état hors de
/// la liste fermée → `en_preparation` ; aucun principal → aucun (les jeux restent choisissables, aucun programme rangé) ;
/// plusieurs → le premier seul. Tout écart est signalé (`contrat_non_tenu`).
pub fn controler_jeux_nexus(v: Option<&Value>) -> JeuxNexusControles {
    let mut r = JeuxNexusControles::default();
    let Some(v) = v.filter(|v| !v.is_null()) else { return r };
    let Some(liste) = v.as_array() else {
        r.contrat_non_tenu = true;
        return r;
    };
    let mut principal_vu = false;
    for e in liste {
        let Some(domaine) = e["domaine"].as_str().filter(|d| domaine_valable(d)) else {
            r.contrat_non_tenu = true;
            continue;
        };
        if r.entrees.iter().any(|x| x.domaine == domaine) {
            r.contrat_non_tenu = true;
            continue;
        }
        if r.entrees.len() >= PLAFOND_JEUX_NEXUS {
            r.contrat_non_tenu = true;
            break;
        }
        let sous_titre_fr = match e.get("sous_titre_fr") {
            None | Some(Value::Null) => String::new(),
            Some(t) => match t.as_str().and_then(sous_titre_sur) {
                Some(t) => t,
                None => {
                    r.contrat_non_tenu = true;
                    String::new()
                }
            },
        };
        let exe = exe_sur(e.get("exe").unwrap_or(&Value::Null)).unwrap_or_else(|_| {
            r.contrat_non_tenu = true;
            None
        });
        let etat = match e["etat"].as_str() {
            Some(x) if ETATS_DEMANDE.contains(&x) => x.to_string(),
            _ => {
                r.contrat_non_tenu = true;
                "en_preparation".to_string()
            }
        };
        let marque = e["principal"].as_bool() == Some(true);
        if marque && principal_vu {
            r.contrat_non_tenu = true;
        }
        let principal = marque && !principal_vu;
        principal_vu |= principal;
        r.entrees.push(EntreeCollection { domaine: domaine.to_string(), sous_titre_fr, exe, principal, etat });
    }
    if !principal_vu && !r.entrees.is_empty() {
        r.contrat_non_tenu = true;
    }
    r
}

/// Les états d'une demande (contrat 1.62, amendement « à la demande »).
pub const ETATS_DEMANDE: [&str; 4] = ["en_preparation", "pret", "attente_accord", "echec"];

/// Une demande, telle que Firehouse la rend (POST : `pret` {demande_id, jeu, pose_automatique, pose_motif} ou
/// `en_preparation` {demande_id, estimation_min} ; GET : `{demande_id, etat, jeu, etape, estimation_min, motif}` +
/// `pose_automatique`, `pose_motif` si `pret`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Demande {
    pub demande_id: u64,
    pub etat: String,
    #[serde(default)]
    pub jeu: Option<String>,
    /// `en_attente`, `domaine`, `candidats`, `savoir`, `fiches` (chaîne ouverte : une autre est dite « en préparation »).
    #[serde(default)]
    pub etape: Option<String>,
    #[serde(default)]
    pub estimation_min: Option<u64>,
    #[serde(default)]
    pub motif: Option<String>,
    /// `false` : Frogtend ne pose pas seul les mods de ce jeu (`pose_motif` dit pourquoi) ; absent : rien n'est dit (le
    /// savoir décide, comme pour un jeu jamais demandé).
    #[serde(default)]
    pub pose_automatique: Option<bool>,
    #[serde(default)]
    pub pose_motif: Option<String>,
    /// Besoin 72 (facultatif, toléré) : le jeu de Nexus envoyé que Firehouse a écarté.
    #[serde(default)]
    pub jeu_demande_ecarte: Option<String>,
    /// Besoin 72 (facultatif, toléré) : pourquoi Firehouse a choisi `jeu` (montré tel quel dans la proposition).
    #[serde(default)]
    pub jeu_motif: Option<String>,
    /// Contrat 1.79 : les jeux de Nexus de la fiche, TELS QUE REÇUS (toujours relus par [`controler_jeux_nexus`] ; le
    /// cœur ne garde et ne montre que la forme contrôlée). Absent : un jeu simple, ou un Firehouse d'avant 1.79.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jeux_nexus: Option<Value>,
}

/// Une réponse de demande lue et revérifiée (pur) : état connu, `pret` avec un domaine valable, le bon numéro.
pub fn lire_demande(o: &[u8], attendu: Option<u64>) -> Resultat<Demande> {
    let illisible = || Erreur::Serveur(REPONSE_ILLISIBLE.into());
    let d: Demande = lire(o)?;
    if !ETATS_DEMANDE.contains(&d.etat.as_str()) || d.demande_id == 0 {
        return Err(illisible());
    }
    if attendu.is_some_and(|a| a != d.demande_id) {
        return Err(Erreur::Serveur("Firehouse a répondu pour une autre demande.".into()));
    }
    match d.jeu.as_deref() {
        Some(j) if !domaine_valable(j) => return Err(illisible()),
        None if d.etat == "pret" => return Err(illisible()),
        _ => {}
    }
    Ok(d)
}

/// Les images d'une page de mods : gardées seulement avec leur empreinte, servies par Firehouse pour CE mod.
fn nettoyer_images(l: &mut ListeTous, domaine: &str) {
    for m in &mut l.mods {
        (m.image, m.image_empreinte) = image_et_empreinte(m.image.take(), m.image_empreinte.take(), domaine, m.mod_id);
        if let Some(f) = &mut m.fiche_fr {
            (f.image, f.image_empreinte) = image_et_empreinte(f.image.take(), f.image_empreinte.take(), domaine, m.mod_id);
        }
    }
}

/// Une réponse 200 de la route du plan → sa variante (pur ; vérifie jeu, mod et fichier).
pub fn lire_plan(v: &Value, domaine: &str, mod_id: u64, file_id: u64) -> Resultat<ReponsePlan> {
    lire_plan_cible(v, domaine, &Cible::Nexus { mod_id, file_id })
}

/// Contrat 1.79 partie D : comme [`lire_plan`], pour un fichier de Nexus OU un mod local. Un plan de mod local porte
/// SON `mod_local` (absent : seulement pour un arrêt) et jamais de `mod_id` ni de `file_id` (un mod local n'en a pas).
pub fn lire_plan_cible(v: &Value, domaine: &str, cible: &Cible) -> Resultat<ReponsePlan> {
    let illisible = || Erreur::Serveur(REPONSE_ILLISIBLE.into());
    let autre = || Erreur::Serveur("Firehouse a répondu pour un autre mod.".into());
    let etat = v["etat"].as_str().ok_or_else(illisible)?;
    // Présents et différents : jamais. Absents : seulement pour un arrêt (forme non montrée).
    let jeu_ok = v.get("jeu").is_none_or(|j| j.as_str() == Some(domaine));
    let (mod_ok, fichier_ok, local_ok) = match cible {
        Cible::Nexus { mod_id, file_id } => (
            v.get("mod_id").is_none_or(|m| m.as_u64() == Some(*mod_id)),
            v.get("file_id").is_none_or(|f| f.as_u64() == Some(*file_id)),
            v.get("mod_local").is_none_or(Value::is_null),
        ),
        Cible::Local { mod_local } => (
            v.get("mod_id").is_none_or(Value::is_null),
            v.get("file_id").is_none_or(Value::is_null),
            v.get("mod_local").is_none_or(|m| m.as_str() == Some(mod_local.as_str())),
        ),
    };
    if !(jeu_ok && mod_ok && fichier_ok && local_ok) {
        return Err(autre());
    }
    match etat {
        "pret" | "a_choisir" => {
            let p: PlanNexus = serde_json::from_value(v.clone()).map_err(|_| illisible())?;
            let meme = match cible {
                Cible::Nexus { mod_id, file_id } => p.mod_id == Some(*mod_id) && p.file_id == Some(*file_id),
                Cible::Local { mod_local } => p.mod_local.as_deref() == Some(mod_local.as_str()) && p.mod_id.is_none() && p.file_id.is_none(),
            };
            if p.jeu.as_deref() != Some(domaine) || !meme {
                return Err(autre());
            }
            // Contrat 1.79 C : un `poser_fichier` ne prend que l'archive de CE mod local.
            if let Cible::Local { mod_local } = cible {
                crate::lua_kh::verifier_plan_local(&p.actions, mod_local)?;
            }
            Ok(if etat == "pret" { ReponsePlan::Pret(p) } else { ReponsePlan::AChoisir(p) })
        }
        _ => Ok(ReponsePlan::Arret {
            etat: etat.to_string(),
            motif: v["motif"].as_str().map(String::from),
            texte: v["texte"].as_str().map(String::from),
            avertissements: v["avertissements"].as_array().cloned().unwrap_or_default(),
            a_la_main: v["a_la_main"].as_array().cloned().unwrap_or_default(),
            effets_absents: effets_absents_lus(v),
            outils_attendus: outils_attendus_lus(v),
            preset: v.get("preset_reshade").is_some_and(|x| !x.is_null()),
            p170: Plan170::lu(v),
        }),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// M3a (04/12) : le contrat 1.63, LOT 1 (Firehouse 4.44.0) — le registre des OUTILS, le fichier d'un outil, les
// avertissements et gestes à la main d'un plan, le retour de pose. Formes des exemples RÉELS (EXEMPLES « 🧰 1.63 lot 1 »).
// ---------------------------------------------------------------------------------------------------------------

/// `fichier` d'un outil du registre.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FichierOutil {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub nom_d_origine: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub taille_octets: u64,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub sha256: String,
}

/// `source` d'un outil : `{sorte: "officiel", url_affichee}` ou `{sorte: "nexus", jeu, mod_id, file_id}`. Le PC ne
/// contacte JAMAIS l'éditeur ni Nexus pour un outil (tout passe par `/nexus/outils/{cle}/fichier`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SourceOutil {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub sorte: String,
    #[serde(default)]
    pub url_affichee: Option<String>,
    #[serde(default)]
    pub jeu: Option<String>,
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub file_id: Option<u64>,
}

/// Un mod de Nexus qui EST cet outil (la table `mod_id → cle` : un prérequis de fiche reconnu comme outil).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModDeLOutil {
    pub jeu: String,
    pub mod_id: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DureeEstimee {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub min: u64,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub max: u64,
}

/// Un avertissement pour la personne (outil ou plan). `sorte` : liste fermée commune (antivirus | administrateur |
/// verification_steam | place | registre | dll_deposee | exe_patche) — une sorte inconnue se dit par une phrase neutre,
/// jamais un refus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AvertissementFh {
    #[serde(default)]
    pub sorte: String,
    #[serde(default)]
    pub quand: String,
    #[serde(default)]
    pub texte: String,
}

/// Les sortes d'avertissement connues (contrat 1.63, choix validés par Frogtend le 04/12).
/// M5a (§ J bis) : `version` (« pas encore essayé avec ta version » / « fait pour une version plus ancienne »).
/// ZR1-f1 (contrat 1.63, Firehouse 4.115.1) : `apres_pose` (quand `installation`, « Après la pose, il faudra aussi : … »,
/// un geste à la main qui ne tient pas dans `a_la_main`) — répété par l'interface APRÈS la pose.
pub const SORTES_AVERTISSEMENT: [&str; 10] = ["antivirus", "administrateur", "verification_steam", "place", "registre", "dll_deposee", "exe_patche", "anti_triche", "version", "apres_pose"];

/// Un outil du registre (`GET /nexus/outils`, exemple réel D1). `installation` et `commandes` restent brutes (actions
/// analysées par [`analyser_actions`] ; commandes : lot suivant).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutilNexus {
    pub cle: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub nom: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub role: String,
    /// `jeu` (dans le dossier d'un jeu) ou `pc` (une fois pour le PC : pas encore géré).
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub portee: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub version: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub revision: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub fichier: FichierOutil,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub source: SourceOutil,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub mods_nexus: Vec<ModDeLOutil>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub place_disque_octets: u64,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub duree_estimee_min: DureeEstimee,
    /// MS3a (contrat 1.70 § 4) : la durée en SECONDES (`{min: 0, max: 5}` pour un petit outil) ; absente ou `null` (outil
    /// pas gardé, Firehouse plus ancien) : `None`, on se replie sur `duree_estimee_min`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duree_estimee_s: Option<DureeEstimee>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub dll_proxy: Vec<String>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub avertissements: Vec<Value>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub installation: Vec<Value>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub commandes: Vec<Value>,
    /// M3c (contrat 1.63 lot 3b, § H) : les clés des outils dont celui-ci a besoin (un paquet d'effets requiert
    /// `reshade_shaders`) ; absent ou `null` = aucun.
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub requiert: Vec<String>,
    /// M5a (contrat 1.63 lot 4a, § J) : la description d'un TRAINER (clé `trainer_<n>`) ; absent ou `null` : pas un
    /// trainer.
    #[serde(default, deserialize_with = "nul_par_defaut", skip_serializing_if = "Option::is_none")]
    pub trainer: Option<TrainerOutil>,
    /// Lot 1.77 : le DOSSIER de l'outil dans le jeu (`{racine, chemin}`, racine nommée du savoir de base `jeu`) —
    /// obligatoire pour un outil de portée `jeu` qui a des `commandes` ; `programme.chemin` et `journal.chemin` y sont
    /// relatifs.
    #[serde(default, deserialize_with = "nul_par_defaut", skip_serializing_if = "Option::is_none")]
    pub dossier: Option<LieuOutil>,
    /// Avenant UE4SS : les fichiers qui DOIVENT être dans l'archive de l'outil (sinon refus).
    #[serde(default, deserialize_with = "nul_par_defaut", skip_serializing_if = "Vec::is_empty")]
    pub requis: Vec<String>,
    /// Avenant UE4SS : un fichier ou dossier déjà là qui ne vient pas de Frogtend fait refuser la pose (« déjà un
    /// <nom> dans ce jeu »).
    #[serde(default, deserialize_with = "nul_par_defaut", skip_serializing_if = "Vec::is_empty")]
    pub refuser_si_present: Vec<LieuOutil>,
    /// Lot 1.79 (relecture) : `servi: false`, si Firehouse en publie un un jour, retire l'outil du registre lu
    /// ([`RegistreOutils::outil`]) — absent : servi.
    #[serde(default, deserialize_with = "nul_par_defaut", skip_serializing_if = "Option::is_none")]
    pub servi: Option<bool>,
}

/// Lot 1.77 : un `{racine, chemin}` d'un outil (racine nommée du savoir, chemin relatif sûr).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LieuOutil {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub racine: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub chemin: String,
}

impl LieuOutil {
    /// Une forme qu'on peut croire : un nom de racine court, un chemin relatif sûr (sans « .. », lecteur ni nom réservé).
    pub fn sain(&self) -> bool {
        (1..=64).contains(&self.racine.len())
            && self.racine.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && !self.chemin.is_empty()
            && !self.chemin.ends_with('/')
            && !self.chemin.contains(['\\', ':'])
            && crate::decompression::chemin_sur(&self.chemin).as_deref() == Some(self.chemin.as_str())
            && !self.chemin.split('/').any(|s| s == ".." || s == "." || crate::mods::nom_reserve(s))
    }
}

/// M5a : la plage de versions du jeu qu'un trainer couvre (`{texte: "v2.0-v2.5", min, max, ouverte}`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlageTrainer {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub texte: String,
    #[serde(default)]
    pub min: Option<String>,
    #[serde(default)]
    pub max: Option<String>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub ouverte: bool,
}

/// M5a : une touche d'un trainer et son effet, en français (`[{touche: "F1", effet_fr: "Santé infinie"}]`). Les deux
/// exemples réels du 04/12 ont une liste VIDE : la forme est celle du § J.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ToucheTrainer {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub touche: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub effet_fr: String,
}

impl ToucheTrainer {
    /// Une touche qu'on peut afficher : courte, sur une ligne, un effet dit.
    pub fn valable(&self) -> bool {
        let ligne = |t: &str, max: usize| !t.trim().is_empty() && t.chars().count() <= max && !t.chars().any(char::is_control);
        ligne(&self.touche, 32) && ligne(&self.effet_fr, 200)
    }
}

/// Au plus ce nombre de touches pour un trainer (FLiNG en sert une cinquantaine au plus).
pub const TOUCHES_MAX: usize = 120;

/// M5a (contrat 1.63 lot 4a, § J, exemples réels `trainer_1` et `trainer_2`) : l'objet `trainer` d'un outil du registre.
/// `admin`, `dotnet` et `bits` sont LUS par Firehouse dans le manifeste du programme ; Frogtend les revérifie sur le PC.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TrainerOutil {
    /// Le domaine Nexus du jeu du trainer.
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub jeu: String,
    /// Le programme du trainer, relatif au dossier de l'outil.
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub exe: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub admin: bool,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub dotnet: bool,
    /// 32 ou 64 (une autre valeur : trainer pas valable).
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub bits: u64,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub signe: bool,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub plage: PlageTrainer,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub touches: Vec<ToucheTrainer>,
    /// Le nombre d'options du trainer (exemples réels : 46, 35), pour le dire.
    #[serde(default)]
    pub options: Option<u64>,
}

/// M5a : un chemin de programme relatif sûr (`chemin_sur`, aucun `..`, un `.exe`, court).
pub fn programme_relatif_sur(p: &str) -> bool {
    (5..=260).contains(&p.len())
        && p.to_ascii_lowercase().ends_with(".exe")
        && !p.contains(['\\', ':'])
        && crate::decompression::chemin_sur(p).as_deref() == Some(p)
        && !p.split('/').any(|s| s == ".." || s == "." || crate::mods::nom_reserve(s))
}

impl TrainerOutil {
    /// Un trainer qu'on peut croire : jeu valable, programme relatif sûr, 32 ou 64 bits, touches lisibles.
    pub fn valable(&self) -> bool {
        domaine_valable(&self.jeu)
            && programme_relatif_sur(&self.exe)
            && (self.bits == 32 || self.bits == 64)
            && self.touches.len() <= TOUCHES_MAX
            && self.touches.iter().all(ToucheTrainer::valable)
    }
}

impl OutilNexus {
    /// L'outil de ce registre qui EST ce mod de Nexus (`mods_nexus`), s'il y en a un.
    pub fn du_mod<'a>(registre: &'a [OutilNexus], domaine: &str, mod_id: u64) -> Option<&'a OutilNexus> {
        registre.iter().find(|o| o.sain() && o.mods_nexus.iter().any(|m| m.jeu == domaine && m.mod_id == mod_id))
    }

    /// Un outil qu'on peut croire : clé de forme sûre, révision et empreinte lisibles.
    pub fn sain(&self) -> bool {
        crate::mods_outils::cle_outil_sure(&self.cle)
            && (1..=64).contains(&self.revision.len())
            && self.revision.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.' || b == b'_')
            && self.fichier.sha256.len() == 64
            && self.fichier.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            && self.fichier.taille_octets > 0
            && self.requiert.iter().all(|r| cle_requise_sure(r) && *r != self.cle)
            // M5a : un trainer (`trainer_<n>`) n'est sain qu'avec son objet `trainer` valable et sa portée `pc`.
            && (!self.cle.starts_with("trainer_") || (crate::mods_outils::cle_trainer_sure(&self.cle) && self.portee == "pc" && self.trainer.as_ref().is_some_and(TrainerOutil::valable)))
            // Lot 1.77 : chaque commande se lit strictement ; un outil de portée `jeu` qui en a dit son dossier.
            && self.commandes_lues().is_ok()
            && (self.commandes.is_empty() || self.portee != "jeu" || self.dossier.as_ref().is_some_and(LieuOutil::sain))
            && self.dossier.as_ref().is_none_or(LieuOutil::sain)
            // Avenant UE4SS : des fichiers requis et des lieux interdits de forme sûre.
            && self.requis.len() <= 32
            && self.requis.iter().all(|r| crate::mods_outils::fichier_relatif_sur(r))
            && self.refuser_si_present.len() <= 16
            && self.refuser_si_present.iter().all(LieuOutil::sain)
    }

    /// Lot 1.77 : les commandes de l'outil, lues strictement (une seule illisible : l'outil entier n'est pas sain).
    pub fn commandes_lues(&self) -> Resultat<Vec<crate::mods_outils::Commande>> {
        if self.commandes.len() > 16 {
            return Err(crate::mods_outils::commande_hors_regles());
        }
        let l: Vec<crate::mods_outils::Commande> = self.commandes.iter().map(crate::mods_outils::Commande::depuis).collect::<Resultat<_>>()?;
        for (i, c) in l.iter().enumerate() {
            if l[..i].iter().any(|d| d.nom == c.nom) {
                return Err(crate::mods_outils::commande_hors_regles());
            }
        }
        Ok(l)
    }

    /// Lot 1.77 : la commande `nom` de cet outil, lue strictement.
    pub fn commande(&self, nom: &str) -> Option<crate::mods_outils::Commande> {
        self.commandes_lues().ok()?.into_iter().find(|c| c.nom == nom)
    }

    /// M5a : ce trainer sain (clé `trainer_<n>`, objet valable), ou `None`.
    pub fn trainer_sain(&self) -> Option<&TrainerOutil> {
        (self.sain() && crate::mods_outils::cle_trainer_sure(&self.cle)).then_some(self.trainer.as_ref()).flatten()
    }
}

/// M3c : une clé de `requiert` : `[a-z0-9_]` seulement (jamais « : », ni un trainer), courte.
pub fn cle_requise_sure(c: &str) -> bool {
    (1..=40).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') && !c.starts_with("trainer_")
}

/// `GET /nexus/outils` → `{ok, outils}`. Lu ENTRÉE PAR ENTRÉE (0.246.1) : une entrée illisible est écartée (comptée
/// dans `ecartes`), les autres restent — un seul `null` inattendu ne prive plus de tous les outils. Le registre gardé
/// par profil s'écrit sous la même forme (`{outils}`, les seules entrées lues) et se relit par le même chemin.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "RegistreBrut")]
pub struct RegistreOutils {
    pub outils: Vec<OutilNexus>,
    /// Le nombre d'entrées illisibles écartées à la lecture (jamais écrit, jamais leur contenu).
    #[serde(skip)]
    pub ecartes: usize,
}

/// Le registre tel que reçu : `outils` en valeurs brutes, lues une à une par `From`.
#[derive(Deserialize)]
struct RegistreBrut {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    outils: Vec<Value>,
}

impl From<RegistreBrut> for RegistreOutils {
    fn from(b: RegistreBrut) -> Self {
        let total = b.outils.len();
        let outils: Vec<OutilNexus> = b.outils.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
        RegistreOutils { ecartes: total - outils.len(), outils }
    }
}

/// `null` (ou l'absence, avec `default`) → la valeur par défaut (une chaîne vide, 0, une liste vide…).
fn nul_par_defaut<'de, D, T>(d: D) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

impl RegistreOutils {
    /// L'outil de cette clé, s'il est sain.
    pub fn outil(&self, cle: &str) -> Option<&OutilNexus> {
        self.outils.iter().find(|o| o.cle == cle && o.sain() && o.servi != Some(false))
    }
}

/// Ce que rend la lecture du registre : nouveau (avec son ETag, tel quel), ou inchangé (304 : le registre gardé vaut).
#[derive(Debug, Clone, PartialEq)]
pub enum ReponseOutils {
    Nouveau(RegistreOutils, Option<String>),
    Inchange,
}

/// Les avertissements reçus (plan ou outil), lus un à un : un objet aux champs en chaîne ; une entrée illisible devient
/// une sorte vide (phrase neutre), jamais un refus. Textes plafonnés.
pub fn avertissements_lus(l: &[Value]) -> Vec<AvertissementFh> {
    let net = |v: Option<&Value>, max: usize| v.and_then(Value::as_str).map(|t| t.trim().chars().take(max).collect::<String>()).unwrap_or_default();
    l.iter()
        .map(|v| {
            let sorte = net(v.get("sorte"), 40);
            // La sorte seulement si elle est d'une forme sûre (jamais un texte arbitraire comme clé d'affichage).
            let sorte = if sorte.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') { sorte } else { String::new() };
            AvertissementFh { sorte, quand: net(v.get("quand"), 40), texte: net(v.get("texte"), 600) }
        })
        .collect()
}

/// Les gestes à la main d'un plan : chacun un objet `{geste_court: "<une ligne>"}` (forme proposée par Frogtend, pas
/// encore d'exemple réel non vide). Toute autre forme (une chaîne nue, un objet sans `geste_court`, un texte vide ou sur
/// plusieurs lignes) : REFUS prudent — le mod n'est pas posé.
pub fn gestes_a_la_main(l: &[Value]) -> Resultat<Vec<String>> {
    // Au plus 2 gestes (forme acceptée par Firehouse) : au-delà, refus prudent.
    if l.len() > GESTES_MAX {
        return Err(Erreur::Refus("Ce mod demande trop de gestes à faire à la main : Frogtend ne le pose pas.".into()));
    }
    l.iter()
        .map(|v| {
            v.get("geste_court")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|g| !g.is_empty() && g.chars().count() <= 300 && !g.contains(['\r', '\n']))
                .map(String::from)
                .ok_or_else(|| Erreur::Refus("Ce mod demande un geste à la main que Frogtend ne sait pas encore dire : il n'est pas posé.".into()))
        })
        .collect()
}

/// Au plus ce nombre de gestes à la main dans un plan (contrat 1.63).
pub const GESTES_MAX: usize = 2;

/// L'outil est encore en préparation chez Firehouse (202 sur son fichier) : marque interne, jamais montrée.
const OUTIL_EN_PREPARATION: &str = "outil en préparation";

/// Le fichier d'un outil a changé chez Firehouse depuis la lecture du registre (409 `archive_changee`).
pub const OUTIL_CHANGE: &str = "L'outil a changé chez Firehouse depuis ta dernière lecture : relance l'installation pour revoir ce qui sera posé.";

/// Un retour de pose (contrat 1.63, forme de Frogtend acceptée le 04/12 ; exemple réel `POST /nexus/retours`). Jamais un
/// chemin, un nom de fichier, un pseudo ni un texte libre : des identifiants, des révisions, un événement et un code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Retour {
    pub jeu: String,
    pub mod_id: Option<u64>,
    pub file_id: Option<u64>,
    /// Un outil : sa clé (`mod_id` et `file_id` nuls) ; un mod : `null`.
    #[serde(default)]
    pub outil: Option<String>,
    pub revision_plan: Option<String>,
    pub revision_savoir: Option<String>,
    pub version_exe: Option<String>,
    pub evenement: String,
    pub code: Option<String>,
    pub le: String,
}

/// La réponse de `POST /nexus/retours`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RetoursRecus {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub recus: u64,
    #[serde(default)]
    pub ignores: u64,
}

/// Au plus ce nombre de retours par envoi (contrat : lot > 50 → 400 `corps_invalide`).
pub const LOT_RETOURS: usize = 50;

/// Ce que rend un envoi de retours : reçus (avec les comptes), ou « attends » (429 `trop_de_retours` : secondes).
#[derive(Debug, Clone, PartialEq)]
pub enum EnvoiRetours {
    Recus(RetoursRecus),
    Attendre(u64),
    /// 400 (`corps_invalide`) : le lot est refusé tel quel — écarté, jamais renvoyé sans fin.
    Rejete,
}

impl<'a> Relais<'a> {
    /// M3a : `GET /nexus/outils` (0 appel à Nexus). `si` : l'ETag gardé, renvoyé TEL QUEL dans `If-None-Match` → 304 =
    /// le registre gardé vaut ([`ReponseOutils::Inchange`]). ZR1-f2 : même règle que les listes de mods ([`revalider`]) :
    /// un 304 n'est accepté qu'avec un ETag valable parti et sans autre ETag en retour ; sinon relu une fois en entier.
    pub async fn outils(&self, si: Option<&str>) -> Resultat<ReponseOutils> {
        let lu = revalider(si, |si: Option<String>| async move {
            let entetes: Vec<(&str, String)> = si.map(|e| vec![("if-none-match", e)]).unwrap_or_default();
            Ok(ReponseRelais::de(self.client.brute(reqwest::Method::GET, "/nexus/outils", None, &entetes).await?))
        })
        .await?;
        let Some(b) = lu else {
            return Ok(ReponseOutils::Inchange);
        };
        if !(200..300).contains(&b.statut) {
            let maintenant = (self.horloge)();
            return Err(match b.statut {
                404 => Erreur::Introuvable("Ce Firehouse ne sert pas encore d'outils de mods.".into()),
                _ => erreur_relais(b.statut, &b.octets, b.reessayer_apres, &mut self.garde(), maintenant),
            });
        }
        let r: RegistreOutils = lire(&b.octets)?;
        Ok(ReponseOutils::Nouveau(r, b.etag.a_ranger()))
    }

    /// M3a : télécharge l'archive d'un outil (`GET /nexus/outils/{cle}/fichier`) dans `dossier`, sous un nom tiré de son
    /// empreinte (`outil-<16 hexa>.archive` : jamais la clé ni le nom d'origine). N'est pris comme fichier QU'UN 200/206
    /// portant `X-Complet: 1` et un `ETag` ; `X-Sha256` (nu) doit valoir `fichier.sha256` du registre ; plafond =
    /// `taille_octets`, sha256 vérifié à la fin. 202 (`en_cours`, outil en préparation chez Firehouse) : attendu au rythme
    /// de `Retry-After` (comme `attendre_pret`, plafonné), jamais pris pour le fichier ; 404 : introuvable ; 409
    /// `archive_changee` : le `.part` est retiré et l'erreur [`OUTIL_CHANGE`] rendue (l'appelant relit le registre).
    /// Reprise `Range` + `If-Range` (l'ETag de la première réponse, gardé à côté, renvoyé tel quel et comparé à la
    /// lettre). Une archive déjà complète et juste est reprise telle quelle.
    pub async fn telecharger_outil(
        &self,
        source: &crate::source::Source,
        outil: &OutilNexus,
        dossier: &Path,
        arret: &AtomicBool,
        progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    ) -> Resultat<ArchiveObtenue> {
        if !outil.sain() {
            return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
        }
        let sha = outil.fichier.sha256.to_ascii_lowercase();
        let taille = outil.fichier.taille_octets;
        let nom = format!("outil-{}", &sha[..16]);
        let cible = dossier.join(format!("{nom}.archive"));
        let part = dossier.join(format!("{nom}.part"));
        let fichier_etag = dossier.join(format!("{nom}.etag"));
        let route = format!("/nexus/outils/{}/fichier", outil.cle);
        let (mut attente, mut total_attente) = (0u64, 0u64);
        loop {
            if arret.load(Ordering::Relaxed) {
                return Err(Erreur::Perimee(OBTENTION_ARRETEE.into()));
            }
            if std::fs::metadata(&cible).is_ok_and(|m| m.is_file() && m.len() == taille) {
                let c = cible.clone();
                let calcule = tokio::task::spawn_blocking(move || crate::sauvegarde::empreinte(&c))
                    .await
                    .map_err(|_| Erreur::Disque("Le contrôle de l'outil s'est arrêté.".into()))??;
                if calcule.eq_ignore_ascii_case(&sha) {
                    let _ = std::fs::remove_file(&fichier_etag);
                    return Ok(ArchiveObtenue { chemin: cible, taille, sha256: sha, cle: nom, nom_d_origine: None });
                }
                let _ = std::fs::remove_file(&cible);
            }
            std::fs::create_dir_all(dossier)?;
            let etag = std::fs::read_to_string(&fichier_etag).ok().map(|e| e.trim().to_string()).filter(|e| !e.is_empty() && e.len() <= 200);
            if etag.is_none() {
                let _ = std::fs::remove_file(&part);
            }
            let deja = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            if crate::jeux_pc::place_libre(dossier).is_some_and(|l| l < taille.saturating_sub(deja)) {
                return Err(Erreur::Disque(format!("Pas assez de place pour télécharger cet outil ({} à recevoir).", crate::erreurs::taille_lisible(taille.saturating_sub(deja)))));
            }
            let changee = AtomicBool::new(false);
            // Un 200/206 refusé (sans `X-Complet: 1` ou sans ETag) : le `.part` et son ETag ne valent plus rien.
            let refusee = AtomicBool::new(false);
            let en_cours: Mutex<Option<u64>> = Mutex::new(None);
            let horloge = self.horloge;
            let traduire = |statut: u16, corps: &[u8], ra: Option<u64>| {
                let v: Value = serde_json::from_slice(corps).unwrap_or(Value::Null);
                let code = v["code"].as_str().unwrap_or("").trim().to_ascii_lowercase();
                match statut {
                    409 if code == "archive_changee" => {
                        changee.store(true, Ordering::Relaxed);
                        Erreur::Conflit(OUTIL_CHANGE.into())
                    }
                    404 => Erreur::Introuvable("Firehouse ne sert plus cet outil : rien n'est installé.".into()),
                    _ => erreur_relais(statut, corps, ra, &mut self.garde(), horloge()),
                }
            };
            let statut = |st: u16, h: &reqwest::header::HeaderMap| -> Resultat<()> {
                let complet = h.get("x-complet").and_then(|v| v.to_str().ok()).is_some_and(|v| v.trim() == "1");
                let a_etag = h.get(reqwest::header::ETAG).and_then(|v| v.to_str().ok()).is_some_and(|e| !e.trim().is_empty());
                if (st == 200 || st == 206) && complet && a_etag {
                    return Ok(());
                }
                if st == 202 {
                    let ra = h.get(reqwest::header::RETRY_AFTER).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok());
                    *en_cours.lock().unwrap_or_else(|e| e.into_inner()) = Some(ra.unwrap_or(OBTENIR_ATTENTE_DEFAUT_S));
                    return Err(Erreur::Perimee(OUTIL_EN_PREPARATION.into()));
                }
                refusee.store(true, Ordering::Relaxed);
                Err(Erreur::Serveur("Firehouse a répondu d'une façon inattendue pour cet outil : rien n'est gardé.".into()))
            };
            let etag_fichier = fichier_etag.clone();
            let sha_attendu = sha.clone();
            let etag_garde = etag.clone();
            let entetes = move |h: &reqwest::header::HeaderMap, reprise: bool| -> Resultat<()> {
                if let Some(x) = h.get("x-sha256").and_then(|v| v.to_str().ok()) {
                    if !x.trim().eq_ignore_ascii_case(&sha_attendu) {
                        return Err(Erreur::Conflit("Firehouse sert un autre outil que celui annoncé : rien n'est gardé. Réessaie plus tard.".into()));
                    }
                }
                let e = h.get(reqwest::header::ETAG).and_then(|v| v.to_str().ok()).map(str::trim).filter(|e| !e.is_empty() && e.len() <= 200);
                if reprise {
                    // Une reprise (206) : le MÊME fichier (ETag comparé à la lettre), sinon rien n'est ajouté au `.part`.
                    if e != etag_garde.as_deref() {
                        return Err(Erreur::Conflit(OUTIL_CHANGE.into()));
                    }
                } else {
                    match e {
                        Some(e) => std::fs::write(&etag_fichier, e)?,
                        None => {
                            let _ = std::fs::remove_file(&etag_fichier);
                        }
                    }
                }
                Ok(())
            };
            let o = crate::source::OptionsTelechargement {
                sha256: Some(&sha),
                plafond: Some(taille),
                si: etag.as_deref(),
                part: Some(&part),
                arret: Some(arret),
                erreur: Some(&traduire),
                entetes: Some(&entetes),
                statut: Some(&statut),
                ..Default::default()
            };
            self.garde().verifier((self.horloge)())?;
            let r = source.telecharger_avec(&route, &cible, &o, &|faits, _| progres("telechargement", faits.min(taille), taille)).await;
            match r {
                Ok(n) if n == taille => {
                    let _ = std::fs::remove_file(&fichier_etag);
                    return Ok(ArchiveObtenue { chemin: cible, taille: n, sha256: sha, cle: nom, nom_d_origine: None });
                }
                Ok(_) => {
                    let _ = std::fs::remove_file(&cible);
                    let _ = std::fs::remove_file(&fichier_etag);
                    return Err(Erreur::Serveur("L'outil reçu n'a pas la taille annoncée : il n'est pas gardé.".into()));
                }
                Err(e) => {
                    let pause = en_cours.lock().unwrap_or_else(|e| e.into_inner()).take();
                    if let Some(pause) = pause {
                        // En préparation chez Firehouse : attendre au rythme de `Retry-After`, plafonné.
                        let pause = pause.clamp(OBTENIR_ATTENTE_MIN_S, OBTENIR_ATTENTE_MAX_S);
                        if attente + pause > OBTENIR_SANS_PROGRES_MAX_S || total_attente + pause > OBTENIR_TOTAL_MAX_S {
                            return Err(Erreur::Serveur("Firehouse prépare cet outil sans avancer depuis 30 minutes : réessaie plus tard.".into()));
                        }
                        progres("obtention", 0, taille);
                        for _ in 0..pause {
                            if arret.load(Ordering::Relaxed) {
                                return Err(Erreur::Perimee(OBTENTION_ARRETEE.into()));
                            }
                            tokio::time::sleep(self.seconde).await;
                        }
                        attente += pause;
                        total_attente += pause;
                        continue;
                    }
                    if refusee.load(Ordering::Relaxed) || changee.load(Ordering::Relaxed) || matches!(&e, Erreur::Conflit(m) if m == OUTIL_CHANGE) {
                        let _ = std::fs::remove_file(&part);
                        let _ = std::fs::remove_file(&fichier_etag);
                    }
                    if !part.exists() {
                        let _ = std::fs::remove_file(&fichier_etag);
                    }
                    return Err(e);
                }
            }
        }
    }

    /// M3a : `POST /nexus/retours` (un lot ≤ 50 ; 0 appel à Nexus, jamais retenu par la garde des quotas). 429
    /// `trop_de_retours` : rendu comme « attendre » (`Retry-After`, sinon 60 s), sans toucher à la garde de Nexus.
    pub async fn envoyer_retours(&self, lot: &[Retour]) -> Resultat<EnvoiRetours> {
        if lot.is_empty() || lot.len() > LOT_RETOURS {
            return Err(Erreur::Refus("Lot de retours de pose inattendu.".into()));
        }
        let corps = serde_json::to_vec(&json!({ "retours": lot })).map_err(|_| Erreur::Disque("Demande impossible à préparer.".into()))?;
        let b = self.client.brute(reqwest::Method::POST, "/nexus/retours", Some(corps), &[("content-type", "application/json".into())]).await?;
        match b.statut {
            200..=299 => Ok(EnvoiRetours::Recus(lire(&b.octets)?)),
            429 => Ok(EnvoiRetours::Attendre(b.reessayer_apres.unwrap_or(60).clamp(1, 3600))),
            400 => Ok(EnvoiRetours::Rejete),
            st => Err(crate::firehouse::erreur_du_statut(st, &b.octets)),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// M5a (04/12) : le contrat 1.63, LOT 4a — les TRAINERS (Firehouse 4.50.0, § J et § J bis). Formes des exemples RÉELS
// (EXEMPLES « 🎯 1.63 lot 4a » : `trainer_1` Cyberpunk 2077, `trainer_2` Elden Ring).
// ---------------------------------------------------------------------------------------------------------------

/// M5a : les verdicts d'un trainer pour la version du jeu (liste fermée du § J).
pub const VERDICTS_TRAINER: [&str; 4] = ["confirme", "plage_couvre", "non_confirme", "trop_ancien"];

/// M5a : un trainer de la liste `GET /nexus/{jeu}/trainers`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TrainerListe {
    pub cle: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub nom: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub version: String,
    /// Un verdict hors de la liste fermée devient `non_confirme` (prudent) à la lecture.
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub verdict: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub admin: bool,
    #[serde(default)]
    pub bits: Option<u64>,
}

/// M5a : `GET /nexus/{jeu}/trainers?version_affichee=&version_exe=` → `{ok, jeu, version_jeu_reconnue, choix, trainers}`.
/// `choix` : le trainer retenu par la règle de Seb (confirmé, sinon plage qui couvre, sinon le plus récent).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReponseTrainers {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub jeu: String,
    #[serde(default)]
    pub version_jeu_reconnue: Option<String>,
    #[serde(default)]
    pub choix: Option<String>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub trainers: Vec<Value>,
}

impl ReponseTrainers {
    /// Les trainers lus un à un : une entrée illisible ou d'une clé douteuse est écartée ; un verdict inconnu vaut
    /// `non_confirme`. Textes plafonnés.
    pub fn lus(&self) -> Vec<TrainerListe> {
        self.trainers
            .iter()
            .filter_map(|v| serde_json::from_value::<TrainerListe>(v.clone()).ok())
            .filter(|t| crate::mods_outils::cle_trainer_sure(&t.cle))
            .map(|mut t| {
                if !VERDICTS_TRAINER.contains(&t.verdict.as_str()) {
                    t.verdict = "non_confirme".into();
                }
                t.nom = t.nom.trim().chars().take(200).collect();
                t.version = t.version.trim().chars().take(100).collect();
                t
            })
            .collect()
    }

    /// Le trainer retenu par Firehouse, seulement s'il fait partie de la liste lue.
    pub fn choix_lu(&self) -> Option<String> {
        let c = self.choix.as_deref()?;
        self.lus().iter().any(|t| t.cle == c).then(|| c.to_string())
    }
}

/// M5a : `GET /nexus/{jeu}/trainer/{cle}/plan` (forme réelle : `pret` ou `refuse`, avec `verdict`, `anti_triche`,
/// `motif`). `actions`, `avertissements` et `a_la_main` restent bruts (lus par [`analyser_actions`],
/// [`avertissements_lus`], [`gestes_a_la_main`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanTrainer {
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub jeu: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub cle: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub etat: String,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub actions: Vec<Value>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub avertissements: Vec<Value>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub a_la_main: Vec<Value>,
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub verdict: String,
    /// Les anti-triche connus du jeu (PCGamingWiki). Un plan `pret` qui en porte : l'exception « hors ligne seulement »
    /// posée par un admin (exemple réel Elden Ring) ; un plan `refuse` : aucune exception.
    #[serde(default, deserialize_with = "nul_par_defaut")]
    pub anti_triche: Vec<String>,
    #[serde(default)]
    pub motif: Option<String>,
}

impl PlanTrainer {
    /// Les noms d'anti-triche, courts et sur une ligne (un autre : écarté).
    pub fn anti_triche_lus(&self) -> Vec<String> {
        self.anti_triche.iter().map(|a| a.trim()).filter(|a| !a.is_empty() && a.chars().count() <= 60 && !a.chars().any(char::is_control)).map(String::from).collect()
    }
}

impl<'a> Relais<'a> {
    /// M5a : `GET /nexus/{jeu}/trainers?version_affichee=&version_exe=` (0 appel à Nexus). Un 404 (jeu inconnu ou
    /// caché à ce profil) : aucune liste. Une réponse pour un autre jeu : refusée.
    pub async fn trainers(&self, domaine: &str, version: &VersionJeu) -> Resultat<ReponseTrainers> {
        verifier_domaine(domaine)?;
        let p = version.parametres();
        let route = format!("/{domaine}/trainers{}", if p.is_empty() { String::new() } else { format!("?{}", p.join("&")) });
        let Some(o) = self.appeler_sauf(reqwest::Method::GET, &route, None, &[404]).await? else {
            return Ok(ReponseTrainers { jeu: domaine.to_string(), ..Default::default() });
        };
        let r: ReponseTrainers = lire(&o)?;
        if r.jeu != domaine {
            return Err(Erreur::Serveur(AUTRE_JEU.into()));
        }
        Ok(r)
    }

    /// M5a : `GET /nexus/{jeu}/trainer/{cle}/plan?version_affichee=&version_exe=`. Une réponse pour un autre jeu ou un
    /// autre trainer : refusée. 404 : « ce trainer n'est plus servi ».
    pub async fn plan_trainer(&self, domaine: &str, cle: &str, version: &VersionJeu) -> Resultat<PlanTrainer> {
        verifier_domaine(domaine)?;
        if !crate::mods_outils::cle_trainer_sure(cle) {
            return Err(Erreur::Refus("Ce trainer n'a pas un nom valable.".into()));
        }
        let p = version.parametres();
        let route = format!("/{domaine}/trainer/{cle}/plan{}", if p.is_empty() { String::new() } else { format!("?{}", p.join("&")) });
        let Some(o) = self.appeler_sauf(reqwest::Method::GET, &route, None, &[404]).await? else {
            return Err(Erreur::Introuvable("Firehouse ne sert plus ce trainer (ou ne le montre pas à ce profil).".into()));
        };
        let plan: PlanTrainer = lire(&o)?;
        if plan.jeu != domaine || plan.cle != cle {
            return Err(Erreur::Serveur("Firehouse a répondu pour un autre trainer.".into()));
        }
        Ok(plan)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.79 partie D (30/12) : les mods LOCAUX — des fichiers gardés par Firehouse qui ne viennent pas (ou plus) de
// Nexus (d'abord le lot Kingdom Hearts de Seb). Même forme que les fichiers Nexus gardés, identifiant à part :
// `mod_local` = 16 hexadécimaux minuscules, JAMAIS dans `mod_id`. Formes des exemples RÉELS de Firehouse 4.157.0
// (`fixtures/nexus179/locaux-kh2fm.json`, `local-…json`, `plan-…json`). Un mod adulte = 404 pour un non-admin, partout.
// Seule la sorte `archive` se pose aujourd'hui (`patch_kh` et `script_lua` attendent les parties B et C du contrat).
// ---------------------------------------------------------------------------------------------------------------

/// Le préfixe ADMIS de l'archive d'un mod local (contrat 1.79 E5) : `/api/jeux/v1/nexus/local/{mod_local}/archive`.
pub const PREFIXE_ARCHIVE_LOCALE: &str = "/api/jeux/v1/nexus/local/";

/// La seule sorte de mod local que Frogtend pose par la voie ordinaire (par un plan `pret`).
pub const SORTE_POSABLE: &str = "archive";

/// Les sortes dont l'archive peut être téléchargée : `archive` (voie ordinaire), `patch_kh` et `script_lua` (voie KH,
/// seulement après le verrou du registre et un plan prêt).
pub const SORTES_TELECHARGEABLES: [&str; 3] = [SORTE_POSABLE, "patch_kh", "script_lua"];

/// Au plus ce nombre de mods locaux lus pour un jeu (le lot KH de Seb en compte 47).
pub const PLAFOND_LOCAUX: usize = 500;

/// Dit quand l'identifiant d'un mod local n'est pas valable (rien n'est demandé à Firehouse).
pub const MOD_LOCAL_INVALIDE: &str = "Ce mod gardé par Firehouse n'a pas un identifiant valable : rien n'est demandé.";

/// Un identifiant de mod local : exactement 16 hexadécimaux MINUSCULES (rien d'autre n'entre dans une route ni un nom
/// de fichier).
pub fn mod_local_valable(m: &str) -> bool {
    m.len() == 16 && m.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Ce qu'un plan, une archive ou une pose désigne : un fichier de Nexus, ou un mod LOCAL gardé par Firehouse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cible {
    Nexus { mod_id: u64, file_id: u64 },
    Local { mod_local: String },
}

impl Cible {
    /// La cible d'une commande : `mod_local` donné → un mod local (revérifié) ; sinon le fichier de Nexus.
    pub fn de(mod_id: u64, file_id: u64, mod_local: Option<&str>) -> Resultat<Cible> {
        match mod_local {
            Some(l) => {
                let c = Cible::Local { mod_local: l.to_string() };
                c.verifier()?;
                Ok(c)
            }
            None => Ok(Cible::Nexus { mod_id, file_id }),
        }
    }

    /// Un mod local doit avoir un identifiant valable : vérifié AVANT tout appel.
    pub fn verifier(&self) -> Resultat<()> {
        match self {
            Cible::Local { mod_local } if !mod_local_valable(mod_local) => Err(Erreur::Refus(MOD_LOCAL_INVALIDE.into())),
            _ => Ok(()),
        }
    }

    pub fn mod_local(&self) -> Option<&str> {
        match self {
            Cible::Local { mod_local } => Some(mod_local),
            Cible::Nexus { .. } => None,
        }
    }

    /// Pour le journal : des identifiants seulement (`nexus kh2/12/34`, `local kh2/06bc…`).
    pub fn journal(&self, domaine: &str) -> String {
        match self {
            Cible::Nexus { mod_id, file_id } => format!("mod nexus {domaine}/{mod_id}/{file_id}"),
            Cible::Local { mod_local } => format!("mod local {domaine}/{mod_local}"),
        }
    }
}

/// Le fichier d'un mod local (`pret` seulement) : sa route, sa taille (u64 : la Texture HD de KH2 pèse 5 428 061 294
/// octets) et son sha256.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FichierLocal {
    pub url: String,
    pub taille_octets: u64,
    pub sha256: String,
}

/// Le fichier de Nexus qui remplace un mod local (proposé seulement : jamais suivi seul).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemplacePar {
    pub mod_id: u64,
    pub file_id: u64,
    #[serde(default)]
    pub raison: Option<String>,
}

/// Un mod local (`GET /nexus/{jeu}/locaux`, ou `/nexus/{jeu}/local/{id}`), RECONTRÔLÉ ([`lire_mod_local`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModLocal {
    pub mod_local: String,
    pub nom: String,
    #[serde(default)]
    pub version: Option<String>,
    /// `archive`, `patch_kh`, `script_lua`, `fichier` (chaîne ouverte : une autre sorte attend une version future).
    pub sorte: String,
    /// `tous` ou `reserve` (adulte : servi aux seuls admins) ; autre chose est lu `reserve` (au plus prudent).
    pub public: String,
    /// `pret` ou `en_preparation` (une autre valeur est lue `en_preparation`).
    pub etat: String,
    #[serde(default)]
    pub fichier: Option<FichierLocal>,
    #[serde(default)]
    pub remplace_par: Option<RemplacePar>,
}

impl ModLocal {
    /// Servi aux seuls admins : jamais dans un cache commun, et son nom n'entre jamais dans le manifeste commun du PC.
    pub fn reserve(&self) -> bool {
        self.public != "tous"
    }

    /// Une sorte que Frogtend sait poser aujourd'hui (par un plan `pret`).
    pub fn sorte_posable(&self) -> bool {
        self.sorte == SORTE_POSABLE
    }

    /// Le fichier est prêt chez Firehouse (empreinte calculée).
    pub fn fichier_pret(&self) -> bool {
        self.etat == "pret" && self.fichier.is_some()
    }
}

/// Un texte court d'une réponse : sans caractère de contrôle ni balise, borné (`None` : absent, vide ou douteux).
fn texte_local(v: &Value, max: usize) -> Option<String> {
    let t = v.as_str()?.trim();
    (!t.is_empty() && t.chars().count() <= max && !t.chars().any(|c| c.is_control() || c == '<' || c == '>')).then(|| t.to_string())
}

/// Un élément de la liste (ou la fiche) d'un mod local, recontrôlé : identifiant valable, pour CE jeu, un nom ; un
/// fichier seulement s'il est complet (adresse, taille en u64 > 0, sha256) ; un `remplace_par` seulement s'il a ses deux
/// numéros. `None` : l'élément n'est pas pris (forme non tenue).
pub fn lire_mod_local(v: &Value, domaine: &str) -> Option<ModLocal> {
    let mod_local = v["mod_local"].as_str().filter(|m| mod_local_valable(m))?.to_string();
    if v.get("jeu").is_some_and(|j| j.as_str() != Some(domaine)) {
        return None;
    }
    let nom = texte_local(&v["nom"], 200)?;
    let sorte = v["sorte"].as_str().map(str::trim).filter(|s| !s.is_empty() && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))?.to_string();
    let public = if v["public"].as_str() == Some("tous") { "tous" } else { "reserve" }.to_string();
    let fichier = v.get("fichier").filter(|f| !f.is_null()).and_then(|f| serde_json::from_value::<FichierLocal>(f.clone()).ok()).filter(|f| {
        f.taille_octets > 0 && f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit()) && f.url.len() <= 512
    });
    let etat = if v["etat"].as_str() == Some("pret") && fichier.is_some() { "pret" } else { "en_preparation" }.to_string();
    let remplace_par = v.get("remplace_par").filter(|r| !r.is_null()).and_then(|r| {
        let (m, f) = (r["mod_id"].as_u64().filter(|m| *m > 0)?, r["file_id"].as_u64().filter(|f| *f > 0)?);
        Some(RemplacePar { mod_id: m, file_id: f, raison: texte_local(&r["raison"], 300) })
    });
    Some(ModLocal { mod_local, nom, version: texte_local(&v["version"], 40), sorte, public, etat, fichier: if etat_pret(&v["etat"]) { fichier } else { None }, remplace_par })
}

fn etat_pret(e: &Value) -> bool {
    e.as_str() == Some("pret")
}

/// La liste servie (`{ok, jeu, mods: [...]}`) → les mods locaux recontrôlés (au plus [`PLAFOND_LOCAUX`], sans doublon
/// d'identifiant : deux mods du même NOM restent deux mods). Une liste pour un autre jeu : refusée.
pub fn lire_locaux(v: &Value, domaine: &str) -> Resultat<Vec<ModLocal>> {
    if v.get("jeu").is_some_and(|j| j.as_str() != Some(domaine)) {
        return Err(Erreur::Serveur(AUTRE_JEU.into()));
    }
    let l = v["mods"].as_array().ok_or_else(|| Erreur::Serveur(REPONSE_ILLISIBLE.into()))?;
    let mut r: Vec<ModLocal> = Vec::new();
    for m in l.iter().filter_map(|x| lire_mod_local(x, domaine)) {
        if r.len() >= PLAFOND_LOCAUX {
            break;
        }
        if !r.iter().any(|x| x.mod_local == m.mod_local) {
            r.push(m);
        }
    }
    Ok(r)
}

impl FichierPret {
    /// Le fichier d'un mod local prêt, revérifié : sorte `archive`, adresse EXACTEMENT `/api/jeux/v1/nexus/local/<son
    /// id>/archive`, taille et sha256 ; clé des fichiers sur le PC : `local-<id>`.
    pub fn du_local(m: &ModLocal) -> Resultat<FichierPret> {
        Self::du_local_de_sorte(m, SORTE_POSABLE)
    }

    /// Comme [`FichierPret::du_local`], pour la sorte ATTENDUE par l'appelant (`archive`, ou `patch_kh` / `script_lua`
    /// pour la voie KH, qui a déjà vérifié que le registre ouvre la sorte) : la fiche RELUE doit porter exactement cette
    /// sorte (une sorte changée chez Firehouse depuis l'accord : refus, rien n'est téléchargé).
    pub fn du_local_de_sorte(m: &ModLocal, sorte_attendue: &str) -> Resultat<FichierPret> {
        if !mod_local_valable(&m.mod_local) {
            return Err(Erreur::Refus(MOD_LOCAL_INVALIDE.into()));
        }
        if !SORTES_TELECHARGEABLES.contains(&sorte_attendue) || m.sorte != sorte_attendue {
            return Err(Erreur::Refus(LOCAL_PLUS_TARD.into()));
        }
        let f = m.fichier.as_ref().filter(|_| m.etat == "pret").ok_or_else(|| Erreur::Refus(LOCAL_EN_PREPARATION.into()))?;
        if f.url != format!("{PREFIXE_ARCHIVE_LOCALE}{}/archive", m.mod_local) {
            return Err(Erreur::Refus("Firehouse a donné une adresse d'archive non admise : rien n'est téléchargé.".into()));
        }
        let sha256 = f.sha256.trim().to_ascii_lowercase();
        if f.taille_octets == 0 || sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Erreur::Serveur("Firehouse a donné une archive qu'on ne peut pas vérifier : rien n'est téléchargé.".into()));
        }
        let route = f.url.strip_prefix(crate::firehouse::PREFIXE).ok_or_else(|| Erreur::Refus("Firehouse a donné une adresse d'archive non admise : rien n'est téléchargé.".into()))?.to_string();
        Ok(FichierPret { route, cle: format!("local-{}", m.mod_local), taille: f.taille_octets, sha256 })
    }
}

/// Une sorte que Frogtend ne pose pas encore (`patch_kh`, `script_lua`, toute autre).
pub const LOCAL_PLUS_TARD: &str = "🕓 Ce mod s'installera dans une prochaine version de Frogtend.";

/// Le fichier n'est pas encore prêt chez Firehouse (`en_preparation`, ou `fichier` null).
pub const LOCAL_EN_PREPARATION: &str = "⏳ Firehouse prépare ce fichier, réessaie plus tard.";

/// Le `public` relu d'un mod local n'est plus celui de la liste montrée (passé à `reserve`, ou l'inverse).
pub const LOCAL_PUBLIC_CHANGE: &str = "Ce mod a changé chez Firehouse depuis l'affichage : relis la page. Rien n'est téléchargé.";

/// Un mod local que Firehouse ne sert plus (404 : retiré, ou caché à ce profil).
pub const LOCAL_INTROUVABLE: &str = "Firehouse ne garde plus ce mod (ou ne le montre pas à ce profil) : rien n'est téléchargé.";

impl<'a> Relais<'a> {
    /// `GET /nexus/{jeu}/locaux` : les mods locaux que CE jeton voit. `None` : 404 (jeu inconnu ou caché à ce profil).
    pub async fn locaux(&self, domaine: &str) -> Resultat<Option<Vec<ModLocal>>> {
        verifier_domaine(domaine)?;
        match self.appeler_sauf(reqwest::Method::GET, &format!("/{domaine}/locaux"), None, &[404]).await? {
            Some(o) => lire_locaux(&lire::<Value>(&o)?, domaine).map(Some),
            None => Ok(None),
        }
    }

    /// `GET /nexus/{jeu}/local/{mod_local}` (identifiant vérifié AVANT tout appel). `None` : 404 (retiré, ou caché).
    pub async fn mod_local(&self, domaine: &str, mod_local: &str) -> Resultat<Option<ModLocal>> {
        verifier_domaine(domaine)?;
        if !mod_local_valable(mod_local) {
            return Err(Erreur::Refus(MOD_LOCAL_INVALIDE.into()));
        }
        let Some(o) = self.appeler_sauf(reqwest::Method::GET, &format!("/{domaine}/local/{mod_local}"), None, &[404]).await? else { return Ok(None) };
        let m = lire_mod_local(&lire::<Value>(&o)?, domaine).ok_or_else(|| Erreur::Serveur(REPONSE_ILLISIBLE.into()))?;
        if m.mod_local != mod_local {
            return Err(Erreur::Serveur("Firehouse a répondu pour un autre mod.".into()));
        }
        Ok(Some(m))
    }

    /// Le fichier prêt d'un mod local, relu chez Firehouse (pour le téléchargement : jamais d'après une liste gardée), et
    /// la fiche relue (son `public` est comparé à celui de l'accord).
    async fn pret_local(&self, domaine: &str, mod_local: &str, sorte: &str) -> Resultat<(FichierPret, ModLocal)> {
        let m = self.mod_local(domaine, mod_local).await?.ok_or_else(|| Erreur::Introuvable(LOCAL_INTROUVABLE.into()))?;
        Ok((FichierPret::du_local_de_sorte(&m, sorte)?, m))
    }
}

/// Les réponses simulées des tests, tirées du CONTRAT § 1.54 (relevés RÉELS de Firehouse du 25/11 : `cyberpunk2077` =
/// game_id 3333 ; Cyber Engine Tweaks = mod 107, version 1.38.1, fichier 168615 « CET 1.38.1 - Game version 2.5 »,
/// 34 868 963 octets, sha256 2e52be4e…, md5 1f1eb9b2…). Le contrat ne donne que le DÉBUT du md5 : la suite ici est
/// inventée. L'exemple de XCOM 2 (`xcom2`, mod 345 « A Better ADVENT ») est INVENTÉ à partir d'un nom d'archive de
/// Vortex (numéro de mod tiré du nom) : son md5, son fichier et sa taille ne sont pas relevés.
#[cfg(test)]
pub(crate) mod exemples {
    pub const MD5_CET: &str = "1f1eb9b2000000000000000000000107";
    pub const TAILLE_CET: u64 = 34_868_963;
    pub const MD5_XCOM: &str = "abcdef00000000000000000000000345";
    pub const TAILLE_XCOM: u64 = 1_234_567;

    pub fn jeux_cyberpunk() -> serde_json::Value {
        serde_json::json!({"jeux": [{"domaine": "cyberpunk2077", "nom": "Cyberpunk 2077", "game_id": 3333, "certitude": "haute"}]})
    }
    pub fn mod_cet() -> serde_json::Value {
        serde_json::json!({"mod_id": 107, "nom": "Cyber Engine Tweaks", "version": "1.38.1", "maj_le": "2026-10-23T10:00:00+02:00",
            "disponible": true, "statut": "published", "adulte": false, "url": "https://www.nexusmods.com/cyberpunk2077/mods/107",
            "prerequis": {"nexus": [], "dlc": [], "externes": []}})
    }
    pub fn fichiers_cet() -> serde_json::Value {
        serde_json::json!({"fichiers": [{"file_id": 168615, "nom": "CET 1.38.1 - Game version 2.5", "nom_fichier": "CET 1.38.1 - Game version 2.5.zip",
            "version": "1.38.1", "categorie": "main", "taille_octets": TAILLE_CET, "depose_le": "2026-10-23T10:00:00+02:00", "principal": true, "garde": true}],
            "remplacements": []})
    }
    pub fn mod_xcom() -> serde_json::Value {
        serde_json::json!({"mod_id": 345, "nom": "A Better ADVENT", "version": "1.07", "adulte": false, "prerequis": {}})
    }
    pub fn fichiers_xcom() -> serde_json::Value {
        serde_json::json!({"fichiers": [{"file_id": 9001, "nom": "A Better ADVENT Full Release", "nom_fichier": "A Better ADVENT Full Release 1.07.rar",
            "version": "1.07", "categorie": "main", "taille_octets": TAILLE_XCOM, "principal": true, "garde": false}]})
    }
}

#[cfg(test)]
mod tests {
    use super::exemples::*;
    use super::*;
    use httpmock::prelude::*;

    /// Une heure fixe des tests : le 25/11/2026 à 16:00 (Paris, +01:00).
    const T0: u64 = 1_795_618_800;
    fn horloge() -> u64 {
        T0
    }

    fn relais<'a>(c: &'a Client, g: &'a Mutex<Garde>) -> Relais<'a> {
        Relais::avec(c, g, horloge)
    }

    #[test]
    fn les_dates_iso_avec_decalage_se_lisent() {
        assert_eq!(iso_vers_unix("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(iso_vers_unix("2026-11-25T16:00:00+01:00"), Some(T0));
        assert_eq!(iso_vers_unix("2026-11-25T15:00:00Z"), Some(T0));
        assert_eq!(iso_vers_unix("2026-11-25T17:00:00.123+02:00"), Some(T0));
        // Sans décalage : jamais devinée.
        assert_eq!(iso_vers_unix("2026-11-25T16:00:00"), None);
        assert_eq!(iso_vers_unix("demain"), None);
        assert_eq!(iso_vers_unix("2026-13-25T16:00:00Z"), None);
    }

    #[test]
    fn seul_un_jeu_de_certitude_haute_est_choisi() {
        let j = |d: &str, c: &str| JeuNexus { domaine: d.into(), nom: d.into(), game_id: None, certitude: c.into(), par: None, boutique: None, jeux_nexus: None };
        assert_eq!(choisir_jeu(&[j("cyberpunk2077", "haute")]).map(|x| x.domaine.as_str()), Some("cyberpunk2077"));
        assert_eq!(choisir_jeu(&[j("xcom2", "moyenne"), j("xcom2wotc", "haute")]).map(|x| x.domaine.as_str()), Some("xcom2wotc"));
        // Seulement « moyenne », deux « haute » différents, un domaine pas valable : on ne choisit pas.
        assert_eq!(choisir_jeu(&[j("xcom2", "moyenne")]), None);
        assert_eq!(choisir_jeu(&[j("xcom2", "haute"), j("xcom2wotc", "haute")]), None);
        assert_eq!(choisir_jeu(&[j("xcom2-wotc", "haute")]), None);
        assert_eq!(choisir_jeu(&[]), None);
    }

    /// CL-a (18/12) : une question du relais (ici la liste des recommandés) DEMANDE la compression, et sa réponse gzip est
    /// lue comme du JSON ordinaire ; une réponse non compressée (Firehouse d'avant) se lit toujours.
    #[tokio::test]
    async fn les_questions_du_relais_demandent_et_lisent_le_gzip() {
        use std::io::Write;
        let corps = json!({"jeu": "cyberpunk2077", "total": 1, "offset": 0, "count": 1, "verifications_en_cours": 0,
            "mods": [{"mod_id": 107, "nom": "Cyber Engine Tweaks"}]});
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&serde_json::to_vec(&corps).unwrap()).unwrap();
        let compresse = gz.finish().unwrap();
        let s = MockServer::start();
        let compressee = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "recommandes").header("accept-encoding", "gzip");
            t.status(200).header("content-encoding", "gzip").header("content-type", "application/json").body(&compresse);
        });
        let claire = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "essentiels").header("accept-encoding", "gzip");
            t.status(200).json_body(corps.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = relais(&c, &g);
        let l = r.mods_liste("cyberpunk2077", "recommandes", 0, 25, None, None, None).await.unwrap();
        assert_eq!((l.total, l.mods.len(), l.mods[0].mod_id), (1, 1, 107));
        let l = r.mods_liste("cyberpunk2077", "essentiels", 0, 25, None, None, None).await.unwrap();
        assert_eq!(l.mods[0].mod_id, 107);
        compressee.assert();
        claire.assert();
    }

    /// Lot CL (18/12) : ce qu'une vraie réponse du relais rend pour une liste de mods, et si c'est une PANNE PASSAGÈRE
    /// (seul cas « hors ligne », relu tout seul) : 500, 502 et 504 oui ; réseau coupé oui ; 200 illisible, gzip abîmé,
    /// 503 `nexus_coupe`, 502 `nexus_cle_refusee`, 401, 404 et 429 (quota) non.
    #[tokio::test]
    async fn seule_une_vraie_panne_est_passagere() {
        let cas: [(u64, u16, Option<serde_json::Value>, Option<Vec<u8>>, bool); 10] = [
            (0, 500, None, None, true),
            (1, 502, None, None, true),
            (2, 504, Some(json!({"ok": false, "code": "nexus_indisponible"})), None, true),
            (3, 200, Some(json!("pas une liste")), None, false),
            (4, 200, None, Some(vec![0x1f, 0x8b, 0, 1, 2]), false),
            (5, 503, Some(json!({"ok": false, "code": "nexus_coupe"})), None, false),
            (6, 502, Some(json!({"ok": false, "code": "nexus_cle_refusee"})), None, false),
            (7, 401, None, None, false),
            (8, 404, None, None, false),
            (9, 429, Some(json!({"ok": false, "code": "nexus_quota"})), None, false),
        ];
        let s = MockServer::start();
        for (liste, statut, json, brut, _) in &cas {
            s.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "recommandes").query_param("offset", liste.to_string());
                let t = t.status(*statut);
                match (json, brut) {
                    (Some(j), _) => {
                        t.json_body(j.clone());
                    }
                    (None, Some(b)) => {
                        t.header("content-encoding", "gzip").body(b);
                    }
                    _ => {}
                }
            });
        }
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        for (liste, statut, _, _, passagere) in &cas {
            // Une garde neuve à chaque question : un 504 ou un 429 précédent ne refuse pas la suivante sur place.
            let g = Mutex::new(Garde::default());
            let e = relais(&c, &g).mods_liste("cyberpunk2077", "recommandes", *liste, 25, None, None, None).await.unwrap_err();
            assert_eq!(panne_passagere(&e), *passagere, "cas {liste} ({statut}) : {e:?}");
        }
        // Réseau coupé (rien n'écoute) : passagère.
        let c = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let g = Mutex::new(Garde::default());
        let e = relais(&c, &g).mods_liste("cyberpunk2077", "recommandes", 0, 25, None, None, None).await.unwrap_err();
        assert!(panne_passagere(&e), "{e:?}");
    }

    #[tokio::test]
    async fn etat_et_jeux_sont_lus_avec_le_jeton() {
        let s = MockServer::start();
        let etat = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/etat").header("authorization", "Bearer j");
            t.status(200).header("X-Api-Jeux-Version", "1.54").json_body(json!({"ok": true, "actif": true, "premium": true,
                "quota": {"jour_restant": 19000, "heure_restant": 1990, "reprise_jour": "2026-11-26T01:00:00+01:00", "reprise_heure": "2026-11-25T17:00:00+01:00"},
                "plafonds": {"lot_mods": 300, "md5": 500, "obtenir_par_heure": 60}}));
        });
        let jeux = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/jeux").query_param("media_id", "4242");
            t.status(200).json_body(jeux_cyberpunk());
        });
        let titre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/jeux").query_param("titre", "XCOM 2 & co");
            t.status(200).json_body(json!({"jeux": [{"domaine": "xcom2", "nom": "XCOM 2", "game_id": 1, "certitude": "moyenne"}]}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = relais(&c, &g);
        let e = r.etat().await.unwrap();
        assert!(e.actif && e.premium);
        assert_eq!((e.quota.heure_restant, e.plafonds.md5), (Some(1990), Some(500)));
        let l = r.jeux(&Critere::MediaId(4242)).await.unwrap();
        assert_eq!((l[0].domaine.as_str(), l[0].game_id), ("cyberpunk2077", Some(3333)));
        let l = r.jeux(&Critere::Titre("XCOM 2 & co".into())).await.unwrap();
        assert_eq!(choisir_jeu(&l), None);
        etat.assert();
        jeux.assert();
        titre.assert();
    }

    /// Le découpage : 1 001 md5 → 3 lots (500, 500, 1), chacun envoyé une fois ; les doublons et les md5 pas valables
    /// ne partent pas ; chaque md5 a sa réponse (vide = inconnu).
    #[tokio::test]
    async fn les_md5_partent_par_lots_de_500() {
        let s = MockServer::start();
        let gros = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5").header("content-type", "application/json").matches(|r| {
                let v: Value = serde_json::from_slice(r.body.as_deref().unwrap_or_default()).unwrap_or_default();
                v["md5"].as_array().is_some_and(|l| l.len() == 500)
            });
            t.status(200).json_body(json!({"resultats": {}}));
        });
        let petit = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5").json_body(json!({"md5": [MD5_CET]}));
            t.status(200).json_body(json!({"resultats": {MD5_CET.to_uppercase(): [{"mod_id": 107, "file_id": 168615,
                "nom_fichier": "CET 1.38.1 - Game version 2.5.zip", "taille_octets": TAILLE_CET}]}}));
        });
        let mut liste: Vec<String> = (0..1000u32).map(|i| format!("{i:032x}")).collect();
        liste.push(format!("{:032x}", 3)); // un doublon
        liste.push("pas-un-md5".into());
        liste.push(MD5_CET.to_uppercase());
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let mut sortie = HashMap::new();
        relais(&c, &g).md5_dans("cyberpunk2077", &liste, LOT_MD5, &mut sortie).await.unwrap();
        gros.assert_hits(2);
        petit.assert_hits(1);
        assert_eq!(sortie.len(), 1001);
        assert_eq!(sortie[MD5_CET][0].file_id, 168615);
        assert!(sortie[&format!("{:032x}", 7)].is_empty());
        // Un lot plus grand que 500 demandé : ramené à 500.
        let mut s2 = HashMap::new();
        relais(&c, &g).md5_dans("cyberpunk2077", &liste[..1000], 9999, &mut s2).await.unwrap();
        gros.assert_hits(4);
        // Un domaine pas valable : rien ne part.
        assert!(relais(&c, &g).md5_dans("xcom2-wotc", &liste, 500, &mut s2).await.is_err());
    }

    #[tokio::test]
    async fn fiche_et_fichiers_d_un_mod_et_404_inconnu() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107").query_param("prerequis", "1");
            t.status(200).json_body(mod_cet());
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichiers");
            t.status(200).json_body(fichiers_cet());
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/345").query_param("prerequis", "1");
            t.status(200).json_body(mod_xcom());
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/345/fichiers");
            t.status(200).json_body(fichiers_xcom());
        });
        // Un mod adulte demandé par un non-admin : 404, exactement comme un mod inconnu.
        let adulte = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/666");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable", "detail": "mod inconnu"}));
        });
        let adulte_fichiers = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/666/fichiers");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable", "detail": "mod inconnu"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = relais(&c, &g);
        let m = r.mod_nexus("cyberpunk2077", 107).await.unwrap().unwrap();
        assert_eq!((m.nom.as_str(), m.version.as_deref()), ("Cyber Engine Tweaks", Some("1.38.1")));
        let f = r.fichiers("cyberpunk2077", 107).await.unwrap().unwrap();
        assert_eq!((f.fichiers[0].file_id, f.fichiers[0].taille_octets), (168615, Some(TAILLE_CET)));
        assert_eq!(r.mod_nexus("xcom2", 345).await.unwrap().unwrap().nom, "A Better ADVENT");
        assert_eq!(r.fichiers("xcom2", 345).await.unwrap().unwrap().fichiers[0].version.as_deref(), Some("1.07"));
        assert_eq!(r.mod_nexus("cyberpunk2077", 666).await.unwrap(), None);
        assert_eq!(r.fichiers("cyberpunk2077", 666).await.unwrap(), None);
        adulte.assert_hits(1);
        adulte_fichiers.assert_hits(1);
        // Un 404 n'arme pas la garde : la question suivante part.
        assert_eq!(*g.lock().unwrap(), Garde::default());
    }

    /// 429 `nexus_quota` : l'heure de reprise est dite, et RIEN ne repart avant (refusé sur place, le serveur n'est pas
    /// rappelé) — même par un autre geste. Après l'heure : ça repart.
    #[tokio::test]
    async fn un_429_n_est_jamais_rejoue_avant_la_reprise() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/etat");
            t.status(429).header("Retry-After", "3600").json_body(json!({"ok": false, "code": "nexus_quota", "detail": "quota",
                "reprise_heure": "2026-11-25T17:00:00+01:00", "reprise_jour": "2026-11-26T01:00:00+01:00"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let e = relais(&c, &g).etat().await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("vers 17:00") && t.contains("limite")), "{e:?}");
        let e = relais(&c, &g).md5_dans("cyberpunk2077", &[MD5_CET.into()], 500, &mut HashMap::new()).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("vers 17:00")), "{e:?}");
        // `/etat` n'appelle jamais Nexus : il part quand même (ici, il répond encore 429).
        let _ = relais(&c, &g).etat().await;
        m.assert_hits(2);
        // Une heure plus tard : la question repart.
        let md5 = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5");
            t.status(200).json_body(json!({"resultats": {}}));
        });
        let _ = relais(&c, &g).md5_dans("cyberpunk2077", &[MD5_CET.into()], 500, &mut HashMap::new()).await;
        md5.assert_hits(0);
        let apres = Relais::avec(&c, &g, || T0 + 3601);
        apres.md5_dans("cyberpunk2077", &[MD5_CET.into()], 500, &mut HashMap::new()).await.unwrap();
        md5.assert_hits(1);
    }

    #[test]
    fn un_429_sans_retry_after_prend_la_reprise_ou_trente_minutes() {
        // Les deux reprises dites, sans `Retry-After` : la plus lointaine.
        let mut g = Garde::default();
        let e = erreur_relais(429, br#"{"code":"nexus_quota","reprise_heure":"2026-11-25T16:20:00+01:00","reprise_jour":"2026-11-25T23:00:00+01:00"}"#, None, &mut g, T0);
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("vers 23:00")), "{e:?}");
        assert_eq!(g.quota.as_ref().unwrap().jusqua, T0 + 7 * 3600);
        assert_eq!(texte_reprise("2026-11-25T17:00:00+01:00", T0).as_deref(), Some("vers 17:00"));
        let mut g = Garde::default();
        let e = erreur_relais(429, br#"{"ok":false,"code":"plafond_maison","reprise_heure":"2026-11-25T16:20:00+01:00"}"#, None, &mut g, T0);
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("Firehouse") && t.contains("vers 16:20")), "{e:?}");
        assert_eq!(g.quota.as_ref().unwrap().jusqua, T0 + 20 * 60);
        // Plus court ensuite : jamais raccourci.
        let _ = erreur_relais(429, br#"{"code":"nexus_quota"}"#, Some(5), &mut g, T0);
        assert_eq!(g.quota.as_ref().unwrap().jusqua, T0 + 30 * 60 - 10 * 60);
        // Rien de lisible : 30 min, dites en minutes.
        let mut g = Garde::default();
        let e = erreur_relais(429, b"", None, &mut g, T0);
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("dans 30 min")), "{e:?}");
        assert_eq!(g.quota.unwrap().jusqua, T0 + ATTENTE_429_PAR_DEFAUT_S);
        // Le quota du jour (Retry-After de 9 h) : la date et l'heure du lendemain.
        let mut g = Garde::default();
        let e = erreur_relais(429, br#"{"code":"nexus_quota","reprise_heure":"2026-11-25T17:00:00+01:00","reprise_jour":"2026-11-26T01:00:00+01:00"}"#, Some(9 * 3600), &mut g, T0);
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("vers 01:00")), "{e:?}");
    }

    /// 502 (clé refusée, Premium requis) et 503 (Nexus coupé) : dits en clair, jamais rejoués seuls (une seule question
    /// part ; l'opération s'arrête). La garde n'est pas armée : un NOUVEAU geste de la personne redemande.
    #[tokio::test]
    async fn les_502_et_503_ne_sont_jamais_rejoues() {
        for (statut, code, mot) in [(502, "nexus_cle_refusee", "refuse la clé"), (502, "premium_requis", "Premium"), (503, "nexus_coupe", "coupé")] {
            let s = MockServer::start();
            let m = s.mock(|w, t| {
                w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5");
                t.status(statut).json_body(json!({"ok": false, "code": code, "detail": "x"}));
            });
            let c = Client::nouveau(&s.base_url(), "j").unwrap();
            let g = Mutex::new(Garde::default());
            let liste: Vec<String> = (0..1200u32).map(|i| format!("{i:032x}")).collect();
            let mut sortie = HashMap::new();
            let e = relais(&c, &g).md5_dans("cyberpunk2077", &liste, 500, &mut sortie).await.unwrap_err();
            assert!(matches!(&e, Erreur::Serveur(t) if t.contains(mot) && t.contains("ne réessaie pas seul")), "{code} : {e:?}");
            m.assert_hits(1);
            assert!(sortie.is_empty());
            assert_eq!(*g.lock().unwrap(), Garde::default());
        }
        // Un 503 SANS ce code (Firehouse en maintenance) : le texte ordinaire de Firehouse.
        assert!(matches!(erreur_relais(503, b"", None, &mut Garde::default(), T0), Erreur::Serveur(t) if t.contains("maintenance")));
    }

    /// 504 : au plus une question toutes les 5 minutes (la suivante, trop tôt, est refusée sur place).
    #[tokio::test]
    async fn un_504_attend_cinq_minutes() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107");
            t.status(504).json_body(json!({"ok": false, "code": "nexus_indisponible"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let e = relais(&c, &g).mod_nexus("cyberpunk2077", 107).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("dans 5 min")), "{e:?}");
        let e = Relais::avec(&c, &g, || T0 + 120).mod_nexus("cyberpunk2077", 107).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("dans 3 min")), "{e:?}");
        m.assert_hits(1);
        let _ = Relais::avec(&c, &g, || T0 + 301).mod_nexus("cyberpunk2077", 107).await;
        m.assert_hits(2);
    }

    #[test]
    fn les_autres_codes_sont_traduits() {
        let mut g = Garde::default();
        assert!(matches!(erreur_relais(404, br#"{"code":"introuvable"}"#, None, &mut g, T0), Erreur::Introuvable(t) if t == NON_RECONNU));
        assert!(matches!(erreur_relais(413, br#"{"code":"trop","plafond":"lot","valeur":500}"#, None, &mut g, T0), Erreur::Refus(t) if t.contains("au plus 500")));
        assert!(matches!(erreur_relais(400, br#"{"code":"jeu_invalide"}"#, None, &mut g, T0), Erreur::Refus(_)));
        assert!(matches!(erreur_relais(401, b"", None, &mut g, T0), Erreur::JetonRefuse(_)));
        assert!(matches!(erreur_relais(409, br#"{"code":"archive_changee"}"#, None, &mut g, T0), Erreur::Conflit(_)));
        // Un 502 sans code du relais : le texte de Firehouse (sans chemin d'API).
        assert!(matches!(erreur_relais(502, br#"{"detail":"la source ne repond pas"}"#, None, &mut g, T0), Erreur::Serveur(t) if t == "la source ne repond pas"));
        assert_eq!(g, Garde::default());
    }

    // --- M2c-prépa : obtenir + archive (contrat 1.54, routes 5) ---

    const CLE_XCOM: &str = "xcom2-345-9001";

    fn contenu_archive() -> Vec<u8> {
        b"PK\x03\x04 une archive de test de 40 octets !!".to_vec()
    }

    fn sha_de(o: &[u8]) -> String {
        use sha2::Digest;
        format!("{:x}", sha2::Sha256::digest(o))
    }

    fn pret(url: &str, o: &[u8]) -> Value {
        json!({"ok": true, "etat": "pret", "progression": 1.0, "recus": o.len(), "total": o.len(),
            "fichier": {"url": url, "taille_octets": o.len(), "sha256": sha_de(o), "md5": "00"}, "remplace_par": null})
    }

    fn url_xcom() -> String {
        format!("{PREFIXE_ARCHIVE}{CLE_XCOM}/archive")
    }

    fn avec_range(r: &httpmock::prelude::HttpMockRequest) -> bool {
        r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("range")))
    }

    fn sans_range(r: &httpmock::prelude::HttpMockRequest) -> bool {
        !avec_range(r)
    }

    #[test]
    fn seule_une_adresse_relative_sous_nexus_fichier_est_admise() {
        assert_eq!(route_archive(&url_xcom()), Some((format!("/nexus/fichier/{CLE_XCOM}/archive"), CLE_XCOM.to_string())));
        assert_eq!(route_archive("/api/jeux/v1/nexus/fichier/cyberpunk2077-107-168615/archive").map(|x| x.1), Some("cyberpunk2077-107-168615".into()));
        for faux in [
            "https://jeux.example/api/jeux/v1/nexus/fichier/a/archive",
            "//evil.example/api/jeux/v1/nexus/fichier/a/archive",
            "/api/jeux/v1/nexus/fichier/../../jeu/1",
            "/api/jeux/v1/nexus/fichier/a//archive",
            "/api/jeux/v1/nexus/fichier/a/archive?x=1",
            "/api/jeux/v1/nexus/fichier/a/archive#x",
            "/api/jeux/v1/nexus/fichier/%2e%2e/archive",
            "/api/jeux/v1/nexus/fichier/a\\b/archive",
            "/api/jeux/v1/nexus/fichier/C:/archive",
            "/api/jeux/v1/nexus/fichier/",
            "/api/jeux/v1/nexus/fichier/CON/archive",
            "/api/jeux/v1/fichier/1/1/0",
            "api/jeux/v1/nexus/fichier/a/archive",
            "/api/jeux/v1/nexus/fichier/a b/archive",
        ] {
            assert_eq!(route_archive(faux), None, "{faux}");
        }
    }

    #[tokio::test]
    async fn une_archive_prete_se_telecharge_verifiee_et_part_apres_la_pose() {
        let s = MockServer::start();
        let o = contenu_archive();
        let obtenir = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir").json_body(json!({"version_jeu": {"affichee": "1.2"}}));
            t.status(200).json_body(pret(&url_xcom(), &o));
        });
        let archive = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive")).header("authorization", "Bearer j");
            // M3b : le nom d'origine, forme réelle (`filename*` UTF-8 encodé, relevé du 1.54).
            t.status(200)
                .header("ETag", format!("\"{}\"", sha_de(&o)))
                .header("X-Sha256", sha_de(&o))
                .header("X-Complet", "1")
                .header("Content-Disposition", "attachment; filename*=UTF-8''Mon%20mod%20%C3%A9t%C3%A9-345-1-0.zip")
                .body(o.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        let travail = d.path().join("telechargements");
        let arret = AtomicBool::new(false);
        let vus = Mutex::new(Vec::new());
        let a = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, Some("1.2"), &travail, &arret, &|e, f, t| vus.lock().unwrap().push((e, f, t))).await.unwrap();
        assert_eq!(a.chemin, travail.join(format!("{CLE_XCOM}.archive")));
        assert_eq!((a.taille, a.sha256.as_str(), a.cle.as_str()), (o.len() as u64, sha_de(&o).as_str(), CLE_XCOM));
        assert_eq!(std::fs::read(&a.chemin).unwrap(), o, "les octets reçus, comptés");
        assert!(!travail.join(format!("{CLE_XCOM}.part")).exists());
        assert_eq!(vus.lock().unwrap().last(), Some(&("telechargement", o.len() as u64, o.len() as u64)));
        obtenir.assert_hits(1);
        archive.assert_hits(1);
        // M3b : le nom d'origine, décodé et gardé à côté (`<clé>.nom`).
        assert_eq!(a.nom_d_origine.as_deref(), Some("Mon mod été-345-1-0.zip"));
        // Déjà là et juste (une pose ratée) : pas retéléchargée ; son nom relu.
        let b = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, Some("1.2"), &travail, &arret, &|_, _, _| {}).await.unwrap();
        archive.assert_hits(1);
        assert_eq!(b.nom_d_origine, a.nom_d_origine);
        // Une archive d'avant 0.246 (sans nom noté) : reprise telle quelle, nom inconnu (l'appelant décide).
        std::fs::remove_file(travail.join(format!("{CLE_XCOM}.nom"))).unwrap();
        let b = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, Some("1.2"), &travail, &arret, &|_, _, _| {}).await.unwrap();
        archive.assert_hits(1);
        assert_eq!(b.nom_d_origine, None);
        // Gardée tant que la pose n'a pas réussi ; retirée après (son nom avec elle).
        a.retirer_apres_pose(false).unwrap();
        assert!(a.chemin.exists());
        a.retirer_apres_pose(true).unwrap();
        assert!(!a.chemin.exists() && !travail.join(format!("{CLE_XCOM}.nom")).exists());
    }

    /// Un téléchargement COUPÉ (arrêté au premier morceau) reprend : l'ETag de la première réponse est gardé à côté du
    /// `.part` nommé par la clé, puis renvoyé TEL QUEL dans `If-Range` avec `Range` ; le sha256 du tout est vérifié.
    #[tokio::test]
    async fn un_telechargement_coupe_reprend_avec_l_etag_garde() {
        let s = MockServer::start();
        // Assez gros pour arriver en plusieurs morceaux.
        let o: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
        let sha = sha_de(&o);
        let etag = format!("\"{sha}\"");
        s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(pret(&url_xcom(), &o));
        });
        let premier = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive")).matches(sans_range);
            t.status(200).header("ETag", etag.clone()).header("X-Sha256", sha.clone()).header("X-Complet", "1").body(o.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        // La coupure : un arrêt demandé dès le premier morceau écrit.
        let arret = AtomicBool::new(false);
        let e = relais(&c, &g)
            .telecharger_archive(&src, "xcom2", 345, 9001, None, d.path(), &arret, &|etape, _, _| {
                if etape == "telechargement" {
                    arret.store(true, Ordering::Relaxed);
                }
            })
            .await
            .unwrap_err();
        assert!(matches!(e, Erreur::Perimee(_)), "{e:?}");
        premier.assert_hits(1);
        let part = d.path().join(format!("{CLE_XCOM}.part"));
        let n = std::fs::metadata(&part).unwrap().len() as usize;
        assert!(n > 0 && n < o.len(), "un début reçu ({n})");
        assert_eq!(std::fs::read_to_string(d.path().join(format!("{CLE_XCOM}.etag"))).unwrap(), etag, "l'ETag gardé TEL QUEL (guillemets compris)");
        let suite = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive")).header("range", format!("bytes={n}-")).header("if-range", etag.clone());
            t.status(206).header("content-range", format!("bytes {n}-{}/{}", o.len() - 1, o.len())).header("X-Sha256", sha.clone()).body(&o[n..]);
        });
        arret.store(false, Ordering::Relaxed);
        let a = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, None, d.path(), &arret, &|_, _, _| {}).await.unwrap();
        suite.assert_hits(1);
        premier.assert_hits(1);
        assert_eq!(std::fs::read(&a.chemin).unwrap(), o);
        assert!(!part.exists() && !d.path().join(format!("{CLE_XCOM}.etag")).exists());
        // Un `.part` SANS ETag gardé : rien ne prouve d'où il vient, il repart de zéro (pas de `Range`).
        let d4 = tempfile::tempdir().unwrap();
        std::fs::write(d4.path().join(format!("{CLE_XCOM}.part")), b"VIEUX").unwrap();
        relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, None, d4.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap();
        premier.assert_hits(2);
        // Une empreinte fausse : rien n'est gardé (ni archive, ni `.part`).
        let s2 = MockServer::start();
        s2.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(json!({"etat": "pret", "fichier": {"url": url_xcom(), "taille_octets": o.len(), "sha256": "0".repeat(64)}}));
        });
        s2.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive"));
            t.status(200).body(o.clone());
        });
        let src2 = crate::source::Source::Firehouse(Client::nouveau(&s2.base_url(), "j").unwrap());
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let d2 = tempfile::tempdir().unwrap();
        assert!(relais(&c2, &g).telecharger_archive(&src2, "xcom2", 345, 9001, None, d2.path(), &AtomicBool::new(false), &|_, _, _| {}).await.is_err());
        assert_eq!(std::fs::read_dir(d2.path()).unwrap().count(), 0);
        // Plus gros que la taille annoncée : refusé, rien gardé.
        let s3 = MockServer::start();
        s3.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(json!({"etat": "pret", "fichier": {"url": url_xcom(), "taille_octets": 5, "sha256": sha_de(&o)}}));
        });
        s3.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive"));
            t.status(200).body(o.clone());
        });
        let src3 = crate::source::Source::Firehouse(Client::nouveau(&s3.base_url(), "j").unwrap());
        let c3 = Client::nouveau(&s3.base_url(), "j").unwrap();
        let d3 = tempfile::tempdir().unwrap();
        assert!(relais(&c3, &g).telecharger_archive(&src3, "xcom2", 345, 9001, None, d3.path(), &AtomicBool::new(false), &|_, _, _| {}).await.is_err());
        assert_eq!(std::fs::read_dir(d3.path()).unwrap().count(), 0);
    }

    /// 409 `archive_changee` : le `.part` est retiré, `obtenir` relu UNE fois, puis le fichier entier repart de zéro.
    #[tokio::test]
    async fn un_409_archive_changee_retire_le_part_et_relit_obtenir() {
        let s = MockServer::start();
        let o = contenu_archive();
        let obtenir = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(pret(&url_xcom(), &o));
        });
        let change = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive")).matches(avec_range);
            t.status(409).json_body(json!({"ok": false, "code": "archive_changee", "detail": "x"}));
        });
        let entier = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive")).matches(sans_range);
            t.status(200).body(o.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(format!("{CLE_XCOM}.part")), b"ANCIENNE").unwrap();
        std::fs::write(d.path().join(format!("{CLE_XCOM}.etag")), "\"ancien\"").unwrap();
        let a = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap();
        assert_eq!(std::fs::read(&a.chemin).unwrap(), o);
        change.assert_hits(1);
        entier.assert_hits(1);
        obtenir.assert_hits(2);
        // Toujours 409 : relu une seule fois, puis l'erreur est dite (jamais une boucle), le `.part` retiré.
        let s2 = MockServer::start();
        let ob2 = s2.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(pret(&url_xcom(), &o));
        });
        let toujours = s2.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive"));
            t.status(409).json_body(json!({"ok": false, "code": "archive_changee"}));
        });
        let src2 = crate::source::Source::Firehouse(Client::nouveau(&s2.base_url(), "j").unwrap());
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let d2 = tempfile::tempdir().unwrap();
        std::fs::write(d2.path().join(format!("{CLE_XCOM}.part")), b"ANCIENNE").unwrap();
        std::fs::write(d2.path().join(format!("{CLE_XCOM}.etag")), "\"ancien\"").unwrap();
        let e = relais(&c2, &g).telecharger_archive(&src2, "xcom2", 345, 9001, None, d2.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Conflit(m) if m.contains("archive a changé")), "{e:?}");
        ob2.assert_hits(2);
        toujours.assert_hits(2);
        assert!(!d2.path().join(format!("{CLE_XCOM}.part")).exists());
        // Un 404 sur l'archive (mod caché) : le `.part` déjà reçu reste.
        let s3 = MockServer::start();
        s3.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(pret(&url_xcom(), &o));
        });
        s3.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{CLE_XCOM}/archive"));
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        let src3 = crate::source::Source::Firehouse(Client::nouveau(&s3.base_url(), "j").unwrap());
        let c3 = Client::nouveau(&s3.base_url(), "j").unwrap();
        let d3 = tempfile::tempdir().unwrap();
        std::fs::write(d3.path().join(format!("{CLE_XCOM}.part")), &o[..4]).unwrap();
        std::fs::write(d3.path().join(format!("{CLE_XCOM}.etag")), format!("\"{}\"", sha_de(&o))).unwrap();
        assert!(matches!(relais(&c3, &g).telecharger_archive(&src3, "xcom2", 345, 9001, None, d3.path(), &AtomicBool::new(false), &|_, _, _| {}).await, Err(Erreur::Introuvable(_))));
        assert!(d3.path().join(format!("{CLE_XCOM}.part")).exists());
    }

    /// Une adresse absolue (ou hors de `/nexus/fichier/`) : refusée, RIEN n'est téléchargé.
    #[tokio::test]
    async fn une_adresse_absolue_est_refusee_sans_rien_telecharger() {
        for url in ["https://evil.example/api/jeux/v1/nexus/fichier/a/archive", "/api/jeux/v1/nexus/fichier/../../x", "/api/jeux/v1/jeu/1"] {
            let s = MockServer::start();
            s.mock(|w, t| {
                w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
                t.status(200).json_body(pret(url, &contenu_archive()));
            });
            let c = Client::nouveau(&s.base_url(), "j").unwrap();
            let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
            let g = Mutex::new(Garde::default());
            let d = tempfile::tempdir().unwrap();
            let e = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
            assert!(matches!(&e, Erreur::Refus(m) if m.contains("non admise")), "{url} : {e:?}");
            assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0, "{url}");
        }
        // Sans taille ni sha256 : refusé aussi (on ne pourrait pas vérifier).
        let o = Obtenu { etat: "pret".into(), fichier: Some(FichierObtenu { url: url_xcom(), ..Default::default() }), ..Default::default() };
        assert!(FichierPret::depuis(&o).is_err());
    }

    /// `en_cours` : relu au rythme du `Retry-After` (jamais moins de 2 « secondes »), puis `pret` ; un arrêt demandé
    /// interrompt l'attente (et, demandé avant, rien ne part).
    #[tokio::test]
    async fn obtenir_en_cours_est_relu_au_rythme_du_retry_after_et_s_arrete() {
        let s = MockServer::start();
        let mut en_cours = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).header("Retry-After", "0").json_body(json!({"etat": "en_cours", "progression": 0.5, "recus": 5, "total": 10}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = relais(&c, &g).avec_seconde(std::time::Duration::from_millis(40));
        let arret = AtomicBool::new(false);
        let debut = std::time::Instant::now();
        let (res, ()) = tokio::join!(r.attendre_pret("xcom2", 345, 9001, None, &arret, &|_, _, _| {}), async {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            en_cours.delete();
            s.mock(|w, t| {
                w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
                t.status(200).json_body(pret(&url_xcom(), &contenu_archive()));
            });
        });
        let p = res.unwrap();
        assert_eq!(p.cle, CLE_XCOM);
        // Retry-After: 0 → 2 « secondes » de 40 ms au moins entre deux questions : jamais une boucle serrée.
        assert!(debut.elapsed() >= std::time::Duration::from_millis(500));
        // Un arrêt pendant l'attente.
        let s2 = MockServer::start();
        let m2 = s2.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).header("Retry-After", "10").json_body(json!({"etat": "en_cours"}));
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let r2 = relais(&c2, &g).avec_seconde(std::time::Duration::from_millis(20));
        let arret2 = AtomicBool::new(false);
        let (res, ()) = tokio::join!(r2.attendre_pret("xcom2", 345, 9001, None, &arret2, &|_, _, _| {}), async {
            tokio::time::sleep(std::time::Duration::from_millis(60)).await;
            arret2.store(true, Ordering::Relaxed);
        });
        assert!(matches!(res, Err(Erreur::Perimee(_))));
        m2.assert_hits(1);
        // Arrêt demandé avant : rien ne part.
        assert!(matches!(r2.attendre_pret("xcom2", 345, 9001, None, &arret2, &|_, _, _| {}).await, Err(Erreur::Perimee(_))));
        m2.assert_hits(1);
        // Un état inconnu : refusé (jamais deviné).
        let s3 = MockServer::start();
        s3.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).json_body(json!({"etat": "bizarre"}));
        });
        let c3 = Client::nouveau(&s3.base_url(), "j").unwrap();
        assert!(matches!(relais(&c3, &g).attendre_pret("xcom2", 345, 9001, None, &AtomicBool::new(false), &|_, _, _| {}).await, Err(Erreur::Serveur(_))));
    }

    /// Un 429 pendant `obtenir` : l'attente s'arrête, la garde le retient (l'archive non plus ne part pas avant).
    #[tokio::test]
    async fn un_429_pendant_obtenir_arrete_tout() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(429).header("Retry-After", "600").json_body(json!({"ok": false, "code": "plafond_maison"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        let e = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("Firehouse")), "{e:?}");
        let _ = relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await;
        m.assert_hits(1);
    }

    /// Le relevé RÉEL de Firehouse (03/12, CET 107, fichier 168615) : ETag ENTRE GUILLEMETS, `X-Sha256` nu, `X-Complet:
    /// 1`, `Accept-Ranges: bytes`, 34 868 963 octets ; `Range: bytes=1000-…` avec `If-Range: "<sha>"` → 206. Ici : la
    /// reprise envoie l'ETag gardé à la lettre (le faux serveur ne répond QUE s'il est exact) ; et une archive dont le
    /// `X-Sha256` n'est pas celui annoncé par `obtenir` est arrêtée DÈS la première réponse, sans rien écrire.
    #[tokio::test]
    async fn le_releve_reel_etag_entre_guillemets_et_x_sha256_nu() {
        const SHA_REEL: &str = "2e52be4ed431fad787e64ecbf75db346b4224577d2b89894912bc3f159020e73";
        const TAILLE_REELLE: u64 = 34_868_963;
        let etag_reel = format!("\"{SHA_REEL}\"");
        let cle = "cyberpunk2077-107-168615";
        let url = format!("{PREFIXE_ARCHIVE}{cle}/archive");
        let s = MockServer::start();
        // `obtenir` annonce un AUTRE sha256 que celui servi.
        s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichier/168615/obtenir");
            t.status(200).json_body(json!({"etat": "pret", "fichier": {"url": url, "taille_octets": TAILLE_REELLE, "sha256": "1".repeat(64)}}));
        });
        let reprise = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{cle}/archive")).header("range", "bytes=1000-").header("if-range", etag_reel.clone());
            t.status(206)
                .header("ETag", etag_reel.clone())
                .header("X-Sha256", SHA_REEL)
                .header("X-Complet", "1")
                .header("Accept-Ranges", "bytes")
                .header("content-range", format!("bytes 1000-1999/{TAILLE_REELLE}"))
                .body(vec![0u8; 1000]);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        let debut = vec![7u8; 1000];
        std::fs::write(d.path().join(format!("{cle}.part")), &debut).unwrap();
        std::fs::write(d.path().join(format!("{cle}.etag")), &etag_reel).unwrap();
        let e = relais(&c, &g).telecharger_archive(&src, "cyberpunk2077", 107, 168615, None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        reprise.assert_hits(1);
        assert!(matches!(&e, Erreur::Conflit(m) if m.contains("autre archive")), "{e:?}");
        assert_eq!(std::fs::read(d.path().join(format!("{cle}.part"))).unwrap(), debut, "rien n'a été écrit");
    }

    /// Amendement 1.54 (Firehouse 4.39.2) : un échec du téléchargement chez Firehouse = 504 `nexus_indisponible`
    /// (`detail`, `Retry-After: 300`). L'attente CONTINUE (au moins 5 min entre deux questions), puis abandonne après
    /// 30 min sans progrès en montrant le `detail` ; un 504 suivi de `pret` passe ; 502 et 503 arrêtent tout de suite.
    #[tokio::test]
    async fn un_504_pendant_obtenir_attend_cinq_minutes_puis_abandonne_avec_le_motif() {
        let route = "/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir";
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(POST).path(route);
            t.status(504).header("Retry-After", "300").json_body(json!({"ok": false, "code": "nexus_indisponible", "detail": "Nexus a refusé le lien de téléchargement"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = relais(&c, &g).avec_seconde(std::time::Duration::from_millis(1));
        let e = r.attendre_pret("xcom2", 345, 9001, None, &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("Nexus a refusé le lien de téléchargement") && t.contains("30 minutes")), "{e:?}");
        // 30 min / 5 min : 6 attentes, donc 7 questions, jamais plus.
        m.assert_hits(7);
        assert_eq!(g.lock().unwrap().dernier_504, Some(T0), "le prochain geste attendra 5 min");
        // Un 504, puis prêt : l'attente continue et aboutit.
        let s2 = MockServer::start();
        let mut indispo = s2.mock(|w, t| {
            w.method(POST).path(route);
            t.status(504).header("Retry-After", "300").json_body(json!({"ok": false, "code": "nexus_indisponible", "detail": "x"}));
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let g2 = Mutex::new(Garde::default());
        let r2 = relais(&c2, &g2).avec_seconde(std::time::Duration::from_millis(2));
        let jamais = AtomicBool::new(false);
        let (res, ()) = tokio::join!(r2.attendre_pret("xcom2", 345, 9001, None, &jamais, &|_, _, _| {}), async {
            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            indispo.delete();
            s2.mock(|w, t| {
                w.method(POST).path(route);
                t.status(200).json_body(pret(&url_xcom(), &contenu_archive()));
            });
        });
        assert_eq!(res.unwrap().cle, CLE_XCOM);
        // 502 et 503 : arrêt tout de suite, une seule question.
        for (statut, code) in [(502, "premium_requis"), (503, "nexus_coupe")] {
            let s3 = MockServer::start();
            let m3 = s3.mock(|w, t| {
                w.method(POST).path(route);
                t.status(statut).json_body(json!({"ok": false, "code": code}));
            });
            let c3 = Client::nouveau(&s3.base_url(), "j").unwrap();
            let g3 = Mutex::new(Garde::default());
            assert!(relais(&c3, &g3).avec_seconde(std::time::Duration::from_millis(1)).attendre_pret("xcom2", 345, 9001, None, &AtomicBool::new(false), &|_, _, _| {}).await.is_err());
            m3.assert_hits(1);
        }
    }

    /// `en_cours` sans que `recus` avance : abandon après 30 min, message clair (ici, `Retry-After` 300 : 7 questions).
    #[tokio::test]
    async fn obtenir_sans_progres_abandonne_apres_trente_minutes() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/345/fichier/9001/obtenir");
            t.status(200).header("Retry-After", "300").json_body(json!({"etat": "en_cours", "recus": 10, "total": 100}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let e = relais(&c, &g).avec_seconde(std::time::Duration::from_millis(1)).attendre_pret("xcom2", 345, 9001, None, &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("sans avancer depuis 30 minutes")), "{e:?}");
        m.assert_hits(7);
        // Un 413 `plafond: "taille"` : dit avec la taille lisible.
        let e = erreur_relais(413, br#"{"ok":false,"code":"trop","plafond":"taille","valeur":53687091200}"#, None, &mut Garde::default(), T0);
        assert!(matches!(&e, Erreur::Refus(t) if t.contains("au-delà du plafond de Firehouse") && t.contains("Go")), "{e:?}");
    }

    /// Firehouse injoignable : une erreur réseau (« Firehouse »), jamais confondue avec Nexus.
    #[tokio::test]
    async fn firehouse_injoignable_est_une_erreur_reseau() {
        let c = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let g = Mutex::new(Garde::default());
        assert!(matches!(relais(&c, &g).etat().await, Err(Erreur::Reseau(_))));
    }
}

/// Contrat 1.62 : les réponses RÉELLES de Firehouse (04/12), recopiées telles quelles dans `fixtures/nexus162/`.
#[cfg(test)]
pub(crate) mod exemples_162 {
    pub const SAVOIR_XCOM2: &str = include_str!("../fixtures/nexus162/savoir-xcom2.json");
    pub const PLAN_XCOM2: &str = include_str!("../fixtures/nexus162/plan-xcom2-78-2256-pret.json");
    pub const SAVOIR_SKYRIM: &str = include_str!("../fixtures/nexus162/savoir-skyrimse.json");
    pub const PLAN_SKYRIM_A_CHOISIR: &str = include_str!("../fixtures/nexus162/plan-skyrimse-173-292849-a-choisir.json");
    pub const PLAN_SKYRIM_PRET: &str = include_str!("../fixtures/nexus162/plan-skyrimse-173-292849-pret-choix.json");
    pub const CHOIX_INVALIDE: &str = include_str!("../fixtures/nexus162/erreur-400-choix-invalide.json");
    pub const PLAN_CET: &str = include_str!("../fixtures/nexus162/plan-cyberpunk-107-168615-pret.json");
    pub const TOUS_LECTURE1: &str = include_str!("../fixtures/nexus162/mods-cyberpunk-tous-lecture1.json");
    pub const TOUS_RELUE: &str = include_str!("../fixtures/nexus162/mods-cyberpunk-tous-relue-compatibilites.json");
    pub const FICHE_PRETE: &str = include_str!("../fixtures/nexus162/fiche-cyberpunk-4198-pret.json");
    pub const FICHE_A_ECRIRE: &str = include_str!("../fixtures/nexus162/fiche-cyberpunk-40313-a-ecrire.json");
    pub const PLAN_CHANGE_409: &str = include_str!("../fixtures/nexus162/erreur-409-plan-change-xcom2.json");
    pub const PLAN_PREREQUIS: &str = include_str!("../fixtures/nexus162/plan-cyberpunk-4198-184341-prerequis.json");
    // Firehouse 4.41.5 (04/12) : vignettes, archive_sha256, exe du savoir.
    pub const RECOMMANDES_4415: &str = include_str!("../fixtures/nexus162/mods-cyberpunk-recommandes-4415.json");
    pub const FICHE_IMAGE_4415: &str = include_str!("../fixtures/nexus162/fiche-cyberpunk-4198-pret-image-4415.json");
    pub const SAVOIR_CYBERPUNK_4415: &str = include_str!("../fixtures/nexus162/savoir-cyberpunk-4415.json");
    pub const PLAN_SKYRIM_4415: &str = include_str!("../fixtures/nexus162/plan-skyrimse-173-292849-pret-archive-sha-4415.json");

    pub fn v(s: &str) -> serde_json::Value {
        serde_json::from_str(s).unwrap()
    }
}

#[cfg(test)]
mod tests_m3b {
    use super::*;

    #[test]
    fn le_nom_d_origine_se_lit_dans_content_disposition() {
        // Forme réelle (1.54, CET 107) : `filename*` UTF-8 encodé.
        let reel = "attachment; filename*=UTF-8''CET%201.38.1%20-%20Game%20version%202.5%20107%201.38.1%202026-10-26T01-28Z%20ozVyzbb0n.zip";
        assert_eq!(nom_de_disposition(reel).as_deref(), Some("CET 1.38.1 - Game version 2.5 107 1.38.1 2026-10-26T01-28Z ozVyzbb0n.zip"));
        assert_eq!(nom_de_disposition("attachment; filename*=UTF-8''REFramework.zip").as_deref(), Some("REFramework.zip"));
        assert_eq!(nom_de_disposition("attachment; filename=\"BGM.bars\"").as_deref(), Some("BGM.bars"));
        // `filename*` d'abord ; un autre jeu de caractères, un encodage faux, ou rien : inconnu.
        assert_eq!(nom_de_disposition("attachment; filename=\"a.zip\"; filename*=UTF-8''b.zip").as_deref(), Some("b.zip"));
        for faux in ["attachment", "attachment; filename*=ISO-8859-1''a.zip", "attachment; filename*=UTF-8''%E9.zip", "attachment; filename*=UTF-8''%Z1.zip", "attachment; filename*=UTF-8''"] {
            assert_eq!(nom_de_disposition(faux), None, "{faux}");
        }
    }

    #[test]
    fn seul_un_nom_d_archive_sur_se_depose() {
        for ok in ["Skip Intro Movies for RE4R-3169-1-0-1680000000.zip", "mod.7z", "Mon mod été.RAR"] {
            assert!(nom_archive_sur(ok), "{ok}");
        }
        for faux in ["../a.zip", "a/b.zip", "a\\b.zip", "C:a.zip", "CON.zip", "nul.7z", "a.exe", "a.zip ", " a.zip", ".zip", "a?.zip", "a\u{7}.zip", "a.zip.", "x.zi"] {
            assert!(!nom_archive_sur(faux), "{faux:?}");
        }
        assert!(!nom_archive_sur(&format!("{}.zip", "a".repeat(200))));
    }
}

/// M3a : les exemples RÉELS du contrat 1.63, lot 1 (Firehouse 4.44.0, 04/12), recopiés TELS QUELS.
#[cfg(test)]
pub(crate) mod exemples_163 {
    pub const REGISTRE_D1: &str = include_str!("../fixtures/nexus163/outils-registre-d1.json");
    /// D5a (Firehouse 4.47.0) : reshade et reshade_shaders, `"version": null` compris (recopié TEL QUEL).
    pub const REGISTRE_D5A: &str = include_str!("../fixtures/nexus163/registre-d5a-reshade.json");
    pub const FICHIER_404: &str = include_str!("../fixtures/nexus163/outil-fichier-404-introuvable.json");
    pub const PLAN_RE4_D3: &str = include_str!("../fixtures/nexus163/plan-re4-3169-17791-pret-outil-ini.json");
    pub const SAVOIR_RE4: &str = include_str!("../fixtures/nexus163/savoir-re4-2026-12-04.10.json");
    /// L'ETag réel du registre D1 (servi entre guillemets).
    pub const ETAG_D1: &str = "\"8f528f2e01b5dced6fac1682c4135fa3b4f83525ef220e13ecfce44909945014\"";
    // M3b : le lot 2 (Firehouse 4.45.0, 04/12) — EXEMPLES « 🧰 1.63 lot 2 », tels quels.
    /// D4a : l'entrée `fluffy` du registre (portée « pc », installation dans son dossier).
    pub const OUTIL_FLUFFY_D4A: &str = include_str!("../fixtures/nexus163/outil-fluffy-d4a.json");
    /// D4b : le savoir RE4 2023 confié à Fluffy (racine `fluffy_mods` de base `outil`).
    pub const SAVOIR_RE4_FLUFFY_D4B: &str = include_str!("../fixtures/nexus163/savoir-re4-fluffy-2026-12-04.11-d4b.json");
    /// D4c : le plan « Skip Intro Movies » sous Fluffy (`installer_outil fluffy`, `deposer_archive`, un geste à la main).
    pub const PLAN_RE4_FLUFFY_D4C: &str = include_str!("../fixtures/nexus163/plan-re4-3169-17791-fluffy-d4c.json");
    /// D3 bis : le même plan, jeu rendu à Frogtend (remplace le D3 du lot 1).
    pub const PLAN_RE4_D3_BIS: &str = include_str!("../fixtures/nexus163/plan-re4-3169-17791-pret-d3bis.json");
    /// Le plan `a_obtenir` 5138/19410 complet (avertissements attendus, `a_la_main` vide).
    pub const PLAN_A_OBTENIR_5138: &str = include_str!("../fixtures/nexus163/plan-re4-5138-19410-a-obtenir.json");
    // M3c : les lots 3 et 3b (Firehouse 4.47.0 et 4.48.0, 04/12) — EXEMPLES « 🎨 1.63 lot 3 » et « lot 3b », tels quels.
    /// D5c : le savoir de Skyrim SE (révision 2026-12-04.5 : `exe`, `api_graphique: "dxgi"`).
    pub const SAVOIR_SKYRIM_D5C: &str = include_str!("../fixtures/nexus163/savoir-skyrimse-2026-12-04.5-d5c.json");
    /// D5d : « Sharp and Colorful » REFUSÉ (effets absents).
    pub const PLAN_SHARP_REFUSE_D5D: &str = include_str!("../fixtures/nexus163/plan-skyrimse-102004-447467-refuse-d5d.json");
    /// D5e : « Ubermut » REFUSÉ (ancien format, avant le lot 3b).
    pub const PLAN_UBERMUT_REFUSE_D5E: &str = include_str!("../fixtures/nexus163/plan-skyrimse-36860-143850-refuse-d5e.json");
    /// Lot 3b : l'extrait réel du registre (un TABLEAU : reshade_shaders, reshade_fx_sweetfx, reshade_fx_astrayfx).
    pub const REGISTRE_3B_EXTRAIT: &str = include_str!("../fixtures/nexus163/registre-3b-extrait.json");
    /// Lot 3b : « Sharp and Colorful » PRÊT (3 prérequis Nexus, reshade, effets standards, sweetfx, astrayfx).
    pub const PLAN_SHARP_PRET_3B: &str = include_str!("../fixtures/nexus163/plan-skyrimse-102004-447467-pret-3b.json");
    /// Lot 3b : « Ubermut » PRÊT (ancien format résolu par ses propres effets ; copies des effets standards ignorées).
    pub const PLAN_UBERMUT_PRET_3B: &str = include_str!("../fixtures/nexus163/plan-skyrimse-36860-143850-pret-3b.json");

    /// Le registre des lots 3 et 3b : l'entrée réelle `reshade` de D5a (4.47.0) et l'extrait réel du lot 3b.
    pub fn registre_reshade() -> super::RegistreOutils {
        let mut l: Vec<serde_json::Value> = serde_json::from_str(REGISTRE_3B_EXTRAIT).unwrap();
        let d5a: serde_json::Value = serde_json::from_str(REGISTRE_D5A).unwrap();
        l.insert(0, d5a["outils"][0].clone());
        serde_json::from_value(serde_json::json!({ "outils": l })).unwrap()
    }
}

#[cfg(test)]
mod tests_162 {
    use super::exemples_162::*;
    use super::*;
    use httpmock::prelude::*;

    const T0: u64 = 1_795_618_800;
    fn horloge() -> u64 {
        T0
    }

    #[test]
    fn les_savoirs_reels_se_lisent() {
        let x: SavoirNexus = serde_json::from_str(SAVOIR_XCOM2).unwrap();
        assert_eq!((x.jeu.as_deref(), x.etat.as_str(), x.revision.as_deref()), (Some("xcom2"), "a_confirmer", Some("2026-12-04.1")));
        assert!(x.utilisable());
        assert_eq!(x.racines.iter().map(|r| (r.nom.as_str(), r.base.as_str())).collect::<Vec<_>>(), [("mods_wotc", "jeu"), ("config_wotc", "documents_my_games")]);
        assert_eq!(x.bases_connues, ["jeu", "documents_my_games", "appdata_local"]);
        let a = x.activation.as_ref().unwrap();
        // À PLAT : `format` est une chaîne, `section`/`cle`/`extensions` à côté.
        assert_eq!((a["format"].as_str(), a["section"].as_str(), a["extensions"][0].as_str()), (Some("ini_liste"), Some("Engine.XComModOptions"), Some(".xcommod")));
        assert_eq!(x.ne_jamais_ecraser.len(), 1);
        assert!(x.sauvegardes.as_deref().unwrap().contains("sauvegardes") && x.exe.is_none());
        let s: SavoirNexus = serde_json::from_str(SAVOIR_SKYRIM).unwrap();
        assert_eq!(s.racines[1].base, "appdata_local");
        assert_eq!(s.chargeurs, [Chargeur { nom: "SKSE64".into(), mod_id: None, note: s.chargeurs[0].note.clone() }]);
        assert_eq!(s.activation.as_ref().unwrap()["prefixe_actif"].as_str(), Some("*"));
        assert_eq!((s.reconnaissance.len(), s.ne_jamais_ecraser.len()), (12, 6));
        // `{etat: "inconnu"}` seul : lisible, pas utilisable.
        let i: SavoirNexus = serde_json::from_str(r#"{"ok": true, "etat": "inconnu"}"#).unwrap();
        assert!(!i.utilisable() && i.racines.is_empty());
        // Sans `etat` : illisible.
        assert!(serde_json::from_str::<SavoirNexus>(r#"{"ok": true}"#).is_err());
    }

    #[test]
    fn les_plans_reels_se_lisent_et_leurs_actions_s_analysent() {
        let x = match lire_plan(&v(PLAN_XCOM2), "xcom2", 78, 2256).unwrap() {
            ReponsePlan::Pret(p) => p,
            autre => panic!("{autre:?}"),
        };
        assert_eq!((x.revision_plan.as_deref(), x.taille_decompressee, x.fichiers, x.fichiers_couverts), (Some("1f02b106"), Some(99640), Some(10), Some(10)));
        assert_eq!((x.fomod.is_none(), x.compatibilite.is_none(), x.archive_sha256.is_none()), (true, true, true), "fomod null, compatibilite ABSENTE");
        let a = analyser_actions(&x.actions).unwrap();
        assert_eq!(a.len(), 2);
        assert!(matches!(&a[0], ActionPlan::PoserMod(p) if p.regles[0].vers == "Extra_WeaponSlot_WotC/" && p.regles[0].vers_racine == "mods_wotc"));
        assert_eq!(a[1], ActionPlan::Activer("Extra_WeaponSlot_WotC".into()));
        // FOMOD sans choix : a_choisir, pas d'actions, `choisi` absent.
        let c = match lire_plan(&v(PLAN_SKYRIM_A_CHOISIR), "skyrimspecialedition", 173, 292849).unwrap() {
            ReponsePlan::AChoisir(p) => p,
            autre => panic!("{autre:?}"),
        };
        let f = c.fomod.as_ref().unwrap();
        assert_eq!((f.etapes.len(), f.etapes[2].selection.as_str(), f.etapes[0].choix[0].id.as_str(), f.etapes[0].choix[0].choisi), (4, "au_plus_une", "c81dad3db", None));
        assert!(c.actions.is_empty() && f.complet == Some(true));
        // Avec les choix : prêt, deux activations, `choisi` dit.
        let p = match lire_plan(&v(PLAN_SKYRIM_PRET), "skyrimspecialedition", 173, 292849).unwrap() {
            ReponsePlan::Pret(p) => p,
            autre => panic!("{autre:?}"),
        };
        assert_eq!(p.fomod.as_ref().unwrap().etapes[3].choix[0].choisi, Some(true));
        let a = analyser_actions(&p.actions).unwrap();
        assert_eq!(a[1..], [ActionPlan::Activer("Immersive Citizens - AI Overhaul.esp".into()), ActionPlan::Activer("Immersive Citizens - ELE patch.esp".into())]);
        assert!(matches!(&a[0], ActionPlan::PoserMod(pm) if pm.regles.len() == 3 && pm.ignorer.len() == 5));
        // CET : compatibilité PRÉSENTE.
        let cet = lire_plan(&v(PLAN_CET), "cyberpunk2077", 107, 168615).unwrap().pret().unwrap();
        assert_eq!(cet.compatibilite, Some(Some(Compatibilite { compatible: Some(true), certitude: Some("haute".into()), raison: Some("le fichier cite la version 2.5 du jeu".into()), en_cours: false })));
        assert_eq!(cet.version_jeu_reconnue.as_deref(), Some("2.5"));
        // `compatibilite: null` ≠ absente.
        let mut nul = v(PLAN_CET);
        nul["compatibilite"] = Value::Null;
        assert_eq!(lire_plan(&nul, "cyberpunk2077", 107, 168615).unwrap().pret().unwrap().compatibilite, Some(None));
        // Prérequis réel (ArchiveXL → RED4ext), `file_id` nul.
        let pr = lire_plan(&v(PLAN_PREREQUIS), "cyberpunk2077", 4198, 184341).unwrap().pret().unwrap();
        let a = analyser_actions(&pr.actions).unwrap();
        assert_eq!(a[0], ActionPlan::InstallerPrerequis { cle: "nexus:2380".into(), mod_id: 2380, file_id: None, facultatif: false });
        assert_eq!(pr.compatibilite.unwrap().unwrap().certitude.as_deref(), Some("basse"));
        // Un plan pour un autre mod, un autre fichier ou un autre jeu : refusé.
        assert!(lire_plan(&v(PLAN_XCOM2), "xcom2", 78, 9999).is_err());
        assert!(lire_plan(&v(PLAN_XCOM2), "xcom2", 79, 2256).is_err());
        assert!(lire_plan(&v(PLAN_XCOM2), "cyberpunk2077", 78, 2256).is_err());
        let mut sans = v(PLAN_XCOM2);
        sans.as_object_mut().unwrap().remove("mod_id");
        assert!(lire_plan(&sans, "xcom2", 78, 2256).is_err(), "un plan prêt sans son mod_id : refusé");
    }

    #[test]
    fn seules_les_actions_montrees_sont_acceptees() {
        use serde_json::json;
        let poser = json!({"action": "poser_mod", "regles": [{"depuis": "bin/", "vers_racine": "jeu", "vers": "bin/"}], "ignorer": []});
        assert!(analyser_actions(std::slice::from_ref(&poser)).is_ok());
        for faux in [
            json!({"action": "argument_lancement", "valeur": "-skipintro"}),
            json!({"action": "supprimer", "chemin": "x"}),
            json!({"action": "installer_prerequis", "cle": "nexus:1", "mod_id": 1}),
            json!({"action": "installer_prerequis", "cle": "nexus:1", "mod_id": 1, "file_id": "x"}),
            json!({"action": "activer", "valeur": ""}),
            json!({"action": "activer"}),
            json!({"action": "poser_mod"}),
            json!({"pas_d_action": 1}),
        ] {
            assert!(matches!(analyser_actions(&[poser.clone(), faux.clone()]), Err(Erreur::Refus(_))), "{faux}");
        }
        let e = analyser_actions(&[json!({"action": "argument_lancement", "valeur": "-x"})]).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("pas encore gérée par Frogtend") && m.contains("argument_lancement")), "{e:?}");
        assert!(id_choix_sur("c81dad3db") && id_choix_sur("C_1-x") && !id_choix_sur("") && !id_choix_sur("c1&x=1") && !id_choix_sur("c 1") && !id_choix_sur(&"c".repeat(65)));
        // `a_la_main` : le texte d'abord, le motif à côté ; `refuse` : le motif d'abord.
        assert_eq!(texte_arret("a_la_main", Some("M"), Some("T")), "Ce mod s'installe à la main : Frogtend ne le pose pas. T M");
        assert_eq!(texte_arret("refuse", Some("M"), Some("T")), "Firehouse refuse de poser ce mod. M T");
        assert_eq!(texte_arret("refuse", None, Some(" ")), "Firehouse refuse de poser ce mod.");
        // Un arrêt garde motif et texte seulement s'ils sont des chaînes.
        let a = lire_plan(&json!({"ok": true, "etat": "a_la_main", "texte": "Lance l'installeur.", "motif": {"x": 1}}), "xcom2", 78, 2256).unwrap();
        assert_eq!(
            a,
            ReponsePlan::Arret { etat: "a_la_main".into(), motif: None, texte: Some("Lance l'installeur.".into()), avertissements: vec![], a_la_main: vec![], effets_absents: vec![], outils_attendus: None, preset: false, p170: Plan170::default() }
        );
        assert!(matches!(a.pret(), Err(Erreur::Refus(m)) if m.contains("à la main") && m.contains("installeur")));
        for etat in ["a_obtenir", "refuse", "inconnu", "nouveau_jamais_vu"] {
            assert!(matches!(lire_plan(&json!({"ok": true, "etat": etat}), "xcom2", 78, 2256).unwrap(), ReponsePlan::Arret { .. }), "{etat}");
        }
    }

    #[test]
    fn la_liste_tous_et_les_fiches_reelles_se_lisent() {
        // L'image : seulement servie par Firehouse pour CE jeu et CE mod ; le CDN de Nexus (exemple réel), jamais.
        assert_eq!(image_relais(Some("https://staticdelivery.nexusmods.com/mods/3333/images/thumbnails/107/x.png".into()), "cyberpunk2077", 107), None);
        assert_eq!(image_relais(Some("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image".into()), "cyberpunk2077", 107).as_deref(), Some("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image"));
        assert!(image_relais(Some("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image?v=ab12".into()), "cyberpunk2077", 107).is_some());
        for faux in ["/api/jeux/v1/nexus/cyberpunk2077/mod/1070/image", "/api/jeux/v1/nexus/xcom2/mod/107/image", "/api/jeux/v1/nexus/cyberpunk2077/mod/107/image/../../x", "/api/jeux/v1/nexus/cyberpunk2077/mod/107/imagex"] {
            assert_eq!(image_relais(Some(faux.into()), "cyberpunk2077", 107), None, "{faux}");
        }
        let l: ListeTous = serde_json::from_str(TOUS_LECTURE1).unwrap();
        assert_eq!((l.total, l.count, l.verifications_en_cours, l.version_jeu_reconnue.as_deref()), (24713, 3, 3, Some("2.5")));
        assert!(l.mods.iter().all(|m| m.compatibilite.as_ref().is_some_and(|c| c.en_cours && c.compatible.is_none())), "en_cours ne veut jamais dire compatible");
        assert_eq!(l.mods[0].fiche_fr.as_ref().unwrap().type_.as_deref(), Some("technique"));
        assert!(l.mods[1].fiche_fr.is_none());
        // Relue : plus de clé `en_cours` (défaut faux).
        let r: HashMap<String, Compatibilite> = serde_json::from_str(TOUS_RELUE).unwrap();
        assert!(r.values().all(|c| !c.en_cours && c.compatible == Some(true)));
        let f: FicheNexus = serde_json::from_str(FICHE_PRETE).unwrap();
        assert_eq!((f.etat.as_deref(), f.interet, f.relecture.as_deref()), (Some("pret"), Some(4), Some("a_confirmer")));
        assert_eq!(f.prerequis.unwrap().nexus, [PrerequisNexus { mod_id: 2380, nom: "RED4ext".into(), essentiel: true }]);
        let e: FicheNexus = serde_json::from_str(FICHE_A_ECRIRE).unwrap();
        assert_eq!((e.etat.as_deref(), e.description.is_none()), (Some("a_ecrire"), true));
    }

    #[tokio::test]
    async fn les_routes_1_62_partent_avec_les_bons_parametres() {
        let s = MockServer::start();
        let savoir = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir");
            t.status(200).body(SAVOIR_XCOM2);
        });
        let tous = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").query_param("version_affichee", "2.50").query_param("count", "50").query_param("offset", "0").query_param("q", "cyber engine").query_param("tri", "maj");
            t.status(200).body(TOUS_LECTURE1);
        });
        let fiche = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fiche");
            t.status(200).body(FICHE_PRETE);
        });
        let a_ecrire = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/40313/fiche");
            t.status(200).body(FICHE_A_ECRIRE);
        });
        let inconnu = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/666/fiche");
            t.status(404).json_body(serde_json::json!({"ok": false, "code": "introuvable"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        assert_eq!(r.savoir("xcom2", None).await.unwrap().revision.as_deref(), Some("2026-12-04.1"));
        // Le savoir d'un autre jeu : refusé.
        assert!(r.savoir("xcom", None).await.is_err());
        let v = VersionJeu { boutique: None, affichee: Some("2.50".into()), exe: None };
        let l = r.mods_tous("cyberpunk2077", 0, 999, &v, Some("cyber engine"), Some("maj"), None).await.unwrap();
        assert_eq!(l.mods.len(), 3);
        assert!(l.mods.iter().all(|m| m.image.is_none()), "les images du CDN de Nexus ne sont jamais gardées");
        // Sans version, ou un tri inconnu : rien ne part.
        assert!(r.mods_tous("cyberpunk2077", 0, 3, &VersionJeu::default(), None, None, None).await.is_err());
        assert!(r.mods_tous("cyberpunk2077", 0, 3, &v, None, Some("hasard"), None).await.is_err());
        assert!(r.fiche("cyberpunk2077", 4198).await.unwrap().unwrap().ce_que_ca_change.is_some());
        assert_eq!(r.fiche("cyberpunk2077", 40313).await.unwrap().unwrap().etat.as_deref(), Some("a_ecrire"));
        assert_eq!(r.fiche("cyberpunk2077", 666).await.unwrap(), None);
        // La fiche d'un autre mod (4198 demandée sous 4199) : refusée.
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4199/fiche");
            t.status(200).body(FICHE_PRETE);
        });
        assert!(r.fiche("cyberpunk2077", 4199).await.is_err());
        savoir.assert_hits(1);
        tous.assert_hits(1);
        fiche.assert_hits(1);
        a_ecrire.assert_hits(1);
        inconnu.assert_hits(1);
    }

    #[test]
    fn les_exemples_reels_de_la_4_41_5_se_lisent() {
        let s: SavoirNexus = serde_json::from_str(SAVOIR_CYBERPUNK_4415).unwrap();
        assert_eq!((s.revision.as_deref(), s.a_confirmer.as_deref()), (Some("2026-12-04.4"), Some("")));
        assert_eq!(s.exe, Some(serde_json::json!({"racine": "jeu", "chemin": "bin/x64/Cyberpunk2077.exe"})));
        assert_eq!(s.activation.as_ref().unwrap()["format"].as_str(), Some("aucun"));
        assert_eq!((s.racines.len(), s.chargeurs.len()), (6, 5));
        let p = lire_plan(&v(PLAN_SKYRIM_4415), "skyrimspecialedition", 173, 292849).unwrap().pret().unwrap();
        assert_eq!((p.revision_savoir.as_deref(), p.revision_plan.as_deref()), (Some("2026-12-04.2"), Some("6db013ae")));
        assert_eq!(p.archive_sha256.as_deref(), Some("e9ad95ec93111da7ede575dc44908ea07b3c80afc9d5fb15068461273337818a"));
        let f: FicheNexus = serde_json::from_str(FICHE_IMAGE_4415).unwrap();
        assert_eq!((f.image.as_deref(), f.image_empreinte.as_deref()), (Some("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image"), Some("a0449998e82dea0698c92b8c")));
        let l: ListeTous = serde_json::from_str(RECOMMANDES_4415).unwrap();
        let m = &l.mods[0];
        assert_eq!((m.liste.as_deref(), m.essentiel, m.image_empreinte.as_deref()), (Some("public"), Some(true), Some("addfb73fd4a47fbbfdc036c0")));
        // Image et empreinte : ensemble, ou ni l'une ni l'autre.
        let i = |x: &str| Some(x.to_string());
        assert_eq!(image_et_empreinte(i("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image"), i("addfb73fd4a47fbbfdc036c0"), "cyberpunk2077", 107).1.as_deref(), Some("addfb73fd4a47fbbfdc036c0"));
        assert_eq!(image_et_empreinte(i("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image"), i("ADDFB73FD4A47FBBFDC036C0"), "cyberpunk2077", 107), (None, None));
        assert_eq!(image_et_empreinte(i("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image"), None, "cyberpunk2077", 107), (None, None));
        assert_eq!(image_et_empreinte(i("https://staticdelivery.nexusmods.com/x.png"), i("addfb73fd4a47fbbfdc036c0"), "cyberpunk2077", 107), (None, None));
    }

    #[tokio::test]
    async fn les_listes_recommandees_gardent_liste_essentiel_et_images() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "recommandes").query_param("count", "2");
            t.status(200).body(RECOMMANDES_4415);
        });
        let f = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fiche");
            t.status(200).body(FICHE_IMAGE_4415);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let l = r.mods_liste("cyberpunk2077", "recommandes", 0, 2, None, None, None).await.unwrap();
        assert_eq!((l.mods[0].image.as_deref(), l.mods[0].essentiel), (Some("/api/jeux/v1/nexus/cyberpunk2077/mod/107/image"), Some(true)));
        let fi = r.fiche("cyberpunk2077", 4198).await.unwrap().unwrap();
        assert_eq!(fi.image_empreinte.as_deref(), Some("a0449998e82dea0698c92b8c"));
        // Une liste inconnue, une recherche sans texte, un tri inconnu : rien ne part.
        assert!(r.mods_liste("cyberpunk2077", "tout", 0, 2, None, None, None).await.is_err());
        assert!(r.mods_liste("cyberpunk2077", "recherche", 0, 2, Some(" "), None, None).await.is_err());
        assert!(r.mods_liste("cyberpunk2077", "populaires", 0, 2, None, Some("maj"), None).await.is_err());
        m.assert_hits(1);
        f.assert_hits(1);
    }

    /// Une fausse vignette WebP (en-tête RIFF/WEBP, contenu inventé).
    fn webp(n: u8) -> Vec<u8> {
        let mut o = b"RIFF\x10\x00\x00\x00WEBPVP8 ".to_vec();
        o.extend([n; 8]);
        o
    }

    #[tokio::test]
    async fn la_vignette_d_un_mod_est_gardee_par_profil_sous_son_empreinte() {
        let s = MockServer::start();
        const E1: &str = "a0449998e82dea0698c92b8c";
        const E2: &str = "b0449998e82dea0698c92b8c";
        let w320 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image").query_param("largeur", "320");
            t.status(200).header("Content-Type", "image/webp").header("ETag", "\"a0449998e82dea0698c92b8c-320\"").body(webp(1));
        });
        let w640 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image").query_param("largeur", "640");
            t.status(200).header("Content-Type", "image/png").body(webp(2));
        });
        let w160 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image").query_param("largeur", "160");
            t.status(404).json_body(serde_json::json!({"ok": false, "code": "introuvable"}));
        });
        let d = tempfile::tempdir().unwrap();
        let profil = d.path().join("profil-test");
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let route = "/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image";
        let f = r.image_mod("cyberpunk2077", 4198, route, E1, 320, &profil).await.unwrap().unwrap();
        assert_eq!(f, profil.join("vignettes-mods").join("cyberpunk2077").join(format!("4198-320-{E1}.webp")));
        assert_eq!(std::fs::read(&f).unwrap(), webp(1));
        // Gardée sous son empreinte : pas redemandée.
        r.image_mod("cyberpunk2077", 4198, route, E1, 320, &profil).await.unwrap().unwrap();
        w320.assert_hits(1);
        // Pas du WebP annoncé : refusée, rien n'est écrit.
        assert!(r.image_mod("cyberpunk2077", 4198, route, E1, 640, &profil).await.is_err());
        assert!(!profil.join("vignettes-mods/cyberpunk2077").join(format!("4198-640-{E1}.webp")).exists());
        // 404 neutre : pas d'image.
        assert_eq!(r.image_mod("cyberpunk2077", 4198, route, E1, 160, &profil).await.unwrap(), None);
        // Une adresse du CDN, un autre mod, une largeur ou une empreinte douteuses : rien ne part.
        for (img, emp, w) in [("https://staticdelivery.nexusmods.com/x.png", E1, 320), ("/api/jeux/v1/nexus/cyberpunk2077/mod/4199/image", E1, 320), (route, E1, 300), (route, "zz", 320)] {
            assert!(r.image_mod("cyberpunk2077", 4198, img, emp, w, &profil).await.is_err(), "{img} {emp} {w}");
        }
        w640.assert_hits(1);
        w160.assert_hits(1);
        // Un autre fichier du dossier (pas une vignette de ce mod) n'est jamais touché ; l'empreinte change : l'ancienne
        // vignette de CE mod est effacée.
        let dossier = profil.join("vignettes-mods/cyberpunk2077");
        std::fs::write(dossier.join(format!("4199-320-{E1}.webp")), b"autre mod").unwrap();
        std::fs::write(dossier.join("note.txt"), b"x").unwrap();
        // Un second faux serveur sert la nouvelle image (nouvelle empreinte).
        let s2 = MockServer::start();
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image").query_param("largeur", "320");
            t.status(200).header("Content-Type", "image/webp; charset=binary").body(webp(4));
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let r2 = Relais::avec(&c2, &g, horloge);
        let f2 = r2.image_mod("cyberpunk2077", 4198, route, E2, 320, &profil).await.unwrap().unwrap();
        assert_eq!(std::fs::read(&f2).unwrap(), webp(4));
        assert!(!f.exists(), "l'ancienne empreinte est effacée");
        assert!(dossier.join(format!("4199-320-{E1}.webp")).exists() && dossier.join("note.txt").exists());
        // Hors ligne : la même empreinte à une autre largeur, sinon rien.
        let hors = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let r3 = Relais::avec(&hors, &g, horloge);
        assert_eq!(r3.image_mod("cyberpunk2077", 4198, route, E2, 640, &profil).await.unwrap(), Some(f2.clone()));
        assert_eq!(r3.image_mod("cyberpunk2077", 4198, route, E1, 640, &profil).await.unwrap(), None);
    }

    static HEURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(T0);
    fn horloge_mobile() -> u64 {
        HEURE.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// `liste=tous` : la même page, des vérifications en cours, relue avant 30 s : refusée sur place (rien ne part) ;
    /// après 30 s, ou une autre page, ou une page sans vérifications en cours : relue.
    #[tokio::test]
    async fn la_meme_page_n_est_pas_relue_avant_trente_secondes() {
        let s = MockServer::start();
        let p0 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("offset", "0");
            t.status(200).body(TOUS_LECTURE1);
        });
        let mut relue = v(TOUS_LECTURE1);
        relue["verifications_en_cours"] = 0.into();
        let p3 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("offset", "3");
            t.status(200).json_body(relue.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge_mobile);
        let ver = VersionJeu { boutique: None, affichee: Some("2.50".into()), exe: None };
        r.mods_tous("cyberpunk2077", 0, 3, &ver, None, None, None).await.unwrap();
        HEURE.store(T0 + 29, std::sync::atomic::Ordering::SeqCst);
        assert!(matches!(r.mods_tous("cyberpunk2077", 0, 3, &ver, None, None, None).await, Err(Erreur::Refus(m)) if m == RELECTURE_TROP_TOT));
        p0.assert_hits(1);
        // Une autre page part ; sans vérifications en cours, elle se relit tout de suite.
        r.mods_tous("cyberpunk2077", 3, 3, &ver, None, None, None).await.unwrap();
        r.mods_tous("cyberpunk2077", 3, 3, &ver, None, None, None).await.unwrap();
        p3.assert_hits(2);
        HEURE.store(T0 + 30, std::sync::atomic::Ordering::SeqCst);
        r.mods_tous("cyberpunk2077", 0, 3, &ver, None, None, None).await.unwrap();
        p0.assert_hits(2);
    }

    static HEURE_504: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(T0);
    fn horloge_504() -> u64 {
        HEURE_504.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// 0.246.3 (défaut vu par Seb) : un 504 sur une RECHERCHE ne retient que cette recherche 5 min (rien ne part) ; la
    /// liste sans recherche, un autre tri, la fiche, le savoir et `liste=populaires` partent toujours. `obtenir` garde la
    /// garde commune : après son 504, plus rien ne part pendant 5 min.
    #[tokio::test]
    async fn un_504_sur_une_recherche_ne_retient_que_cette_recherche() {
        fn sans_q(r: &httpmock::prelude::HttpMockRequest) -> bool {
            !r.query_params.as_ref().is_some_and(|q| q.iter().any(|(k, _)| k == "q"))
        }
        let s = MockServer::start();
        let rech = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("q", "archives");
            t.status(504).json_body(json!({"ok": false, "code": "nexus_indisponible", "detail": "GraphQL"}));
        });
        let liste = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").matches(sans_q);
            t.status(200).body(TOUS_LECTURE1);
        });
        let autre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("q", "archive");
            t.status(200).body(TOUS_LECTURE1);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge_504);
        let ver = VersionJeu { boutique: None, affichee: Some("2.50".into()), exe: None };
        let e = r.mods_tous("cyberpunk2077", 0, 3, &ver, Some("archives"), None, None).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("dans 5 min")), "{e:?}");
        rech.assert_hits(1);
        {
            let g = g.lock().unwrap();
            assert_eq!(g.dernier_504, None, "la garde commune n'est pas touchée");
            assert_eq!(g.questions_504.len(), 1);
        }
        // La liste sans recherche part toujours (deux tris), une autre recherche aussi.
        HEURE_504.store(T0 + 60, std::sync::atomic::Ordering::SeqCst);
        r.mods_tous("cyberpunk2077", 0, 3, &ver, None, None, None).await.unwrap();
        r.mods_tous("cyberpunk2077", 0, 3, &ver, None, Some("downloads"), None).await.unwrap();
        liste.assert_hits(2);
        r.mods_tous("cyberpunk2077", 0, 3, &ver, Some("archive"), None, None).await.unwrap();
        autre.assert_hits(1);
        // La MÊME recherche : refusée sur place pendant 5 min, rien n'est envoyé.
        HEURE_504.store(T0 + 120, std::sync::atomic::Ordering::SeqCst);
        let e = r.mods_tous("cyberpunk2077", 0, 3, &ver, Some("archives"), None, None).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("même demande") && t.contains("dans 3 min")), "{e:?}");
        rech.assert_hits(1);
        HEURE_504.store(T0 + 299, std::sync::atomic::Ordering::SeqCst);
        assert!(r.mods_tous("cyberpunk2077", 0, 3, &ver, Some("archives"), None, None).await.is_err());
        rech.assert_hits(1);
        // Après 5 min : elle repart.
        HEURE_504.store(T0 + 300, std::sync::atomic::Ordering::SeqCst);
        assert!(r.mods_tous("cyberpunk2077", 0, 3, &ver, Some("archives"), None, None).await.is_err());
        rech.assert_hits(2);
    }

    /// 0.246.3 : quelles questions sont « de lecture » (504 par question) et lesquelles gardent la garde commune.
    #[test]
    fn les_questions_de_lecture_sont_reconnues() {
        let get = reqwest::Method::GET;
        for r in ["/cyberpunk2077/mods?liste=tous&offset=0", "/xcom2/mods?liste=recherche&q=x", "/xcom2/savoir", "/xcom2/mod/78/fiche"] {
            assert_eq!(question_de_lecture(&get, r).as_deref(), Some(r), "{r}");
        }
        for r in ["/etat", "/jeux?nom=x", "/xcom2/mod/78?prerequis=1", "/xcom2/mod/78/fichiers", "/xcom2/mod/78/fichier/2256/plan", "/demandes", "/xcom2/mod/x/fiche"] {
            assert_eq!(question_de_lecture(&get, r), None, "{r}");
        }
        assert_eq!(question_de_lecture(&reqwest::Method::POST, "/xcom2/mod/78/fichier/2256/obtenir"), None);
        assert_eq!(question_de_lecture(&reqwest::Method::POST, "/xcom2/mods?liste=tous"), None);
    }

    /// 0.246.3 : un 504 de la fiche ne retient que cette fiche ; un 504 de `obtenir` retient TOUT 5 min (contrat 1.54).
    #[tokio::test]
    async fn un_504_de_la_fiche_reste_a_elle_et_celui_d_obtenir_retient_tout() {
        let s = MockServer::start();
        let fiche = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/78/fiche");
            t.status(504).json_body(json!({"ok": false, "code": "nexus_indisponible"}));
        });
        let savoir = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir");
            t.status(200).body(SAVOIR_XCOM2);
        });
        let obtenir = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/mod/78/fichier/2256/obtenir");
            t.status(504).json_body(json!({"ok": false, "code": "nexus_indisponible"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        assert!(r.fiche("xcom2", 78).await.is_err());
        assert!(r.fiche("xcom2", 78).await.is_err());
        fiche.assert_hits(1);
        r.savoir("xcom2", None).await.unwrap();
        savoir.assert_hits(1);
        // `obtenir` : la garde commune, comme avant.
        let e = r.obtenir("xcom2", 78, 2256, None).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(t) if t.contains("dans 5 min")), "{e:?}");
        assert_eq!(g.lock().unwrap().dernier_504, Some(T0));
        assert!(r.savoir("xcom2", None).await.is_err());
        assert!(r.obtenir("xcom2", 78, 2256, None).await.is_err());
        savoir.assert_hits(1);
        obtenir.assert_hits(1);
    }

    #[tokio::test]
    async fn le_plan_lit_les_choix_le_400_et_le_409() {
        let s = MockServer::start();
        let sans_choix = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan").matches(|r| r.query_params.as_ref().is_none_or(|q| q.is_empty()));
            t.status(200).body(PLAN_SKYRIM_A_CHOISIR);
        });
        let aucune = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan").query_param("choix", "");
            t.status(200).body(PLAN_SKYRIM_A_CHOISIR);
        });
        let avec_choix = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan").query_param("choix", "c81dad3db,c8087aa56").query_param("revision_plan", "251c53bd");
            t.status(200).body(PLAN_SKYRIM_PRET);
        });
        let invalide = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan").query_param("choix", "c974f6391,ce7394fc6");
            t.status(400).body(CHOIX_INVALIDE);
        });
        let change = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/78/fichier/2256/plan").query_param("revision_plan", "00000000");
            t.status(409).body(PLAN_CHANGE_409);
        });
        let cet = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichier/168615/plan").query_param("version_affichee", "2.50").query_param("version_exe", "3.0.88.46235");
            t.status(200).body(PLAN_CET);
        });
        let autre_400 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/1/fichier/1/plan");
            t.status(400).json_body(serde_json::json!({"ok": false, "code": "jeu_invalide", "detail": "x"}));
        });
        let quota = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/2/fichier/2/plan");
            t.status(429).header("Retry-After", "600").json_body(serde_json::json!({"ok": false, "code": "nexus_quota"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let v0 = VersionJeu::default();
        let recus = match r.plan("skyrimspecialedition", 173, 292849, None, &[], None, &v0).await.unwrap() {
            ReponsePlan::AChoisir(p) => ids_du_fomod(p.fomod.as_ref().unwrap()),
            autre => panic!("{autre:?}"),
        };
        assert_eq!(recus, ["c81dad3db", "c7e75abe4", "c974f6391", "ce7394fc6", "c8087aa56"]);
        let choix = vec!["c81dad3db".to_string(), "c8087aa56".to_string()];
        assert!(matches!(r.plan("skyrimspecialedition", 173, 292849, Some(&choix), &recus, Some("251c53bd"), &v0).await.unwrap(), ReponsePlan::Pret(p) if p.revision_plan.as_deref() == Some("46c4574d")));
        let mauvais = vec!["c974f6391".to_string(), "ce7394fc6".to_string()];
        assert_eq!(r.plan("skyrimspecialedition", 173, 292849, Some(&mauvais), &recus, None, &v0).await.unwrap(), ReponsePlan::ChoixInvalide("une seule option pour « Enhanced Lights and FX »".into()));
        // « Aucune option » : `choix=` vide est envoyé.
        assert!(matches!(r.plan("skyrimspecialedition", 173, 292849, Some(&[]), &recus, None, &v0).await.unwrap(), ReponsePlan::AChoisir(_)));
        // Un id jamais reçu (même de bonne forme) : rien ne part.
        assert!(r.plan("skyrimspecialedition", 173, 292849, Some(&["c00000000".to_string()]), &recus, None, &v0).await.is_err());
        // 409 plan_change : le detail et le NOUVEAU plan, typé ; jamais posé tel quel (`pret()` le refuse).
        let rep = r.plan("xcom2", 78, 2256, None, &[], Some("00000000"), &v0).await.unwrap();
        match &rep {
            ReponsePlan::PlanChange { detail, nouveau } => {
                assert!(detail.starts_with("le plan a changé"));
                assert!(matches!(nouveau.as_ref(), ReponsePlan::Pret(p) if p.revision_plan.as_deref() == Some("1f02b106") && p.actions.len() == 2));
            }
            autre => panic!("{autre:?}"),
        }
        assert!(matches!(rep.pret(), Err(Erreur::Conflit(m)) if m == PLAN_CHANGE));
        let v = VersionJeu { boutique: None, affichee: Some("2.50".into()), exe: Some("3.0.88.46235".into()) };
        assert!(matches!(r.plan("cyberpunk2077", 107, 168615, None, &[], None, &v).await.unwrap(), ReponsePlan::Pret(_)));
        // Un 400 d'un autre code : l'erreur habituelle.
        assert!(matches!(r.plan("xcom2", 1, 1, None, &[], None, &v0).await, Err(Erreur::Refus(_))));
        // Un id de choix aux caractères douteux (même « reçu »), une révision douteuse : rien ne part.
        let piege = vec!["c1&x=1".to_string()];
        assert!(r.plan("xcom2", 78, 2256, Some(&piege), &piege, None, &v0).await.is_err());
        assert!(r.plan("xcom2", 78, 2256, None, &[], Some("../x"), &v0).await.is_err());
        // 429 : la garde est armée, la question suivante ne part pas.
        assert!(r.plan("xcom2", 2, 2, None, &[], None, &v0).await.is_err());
        assert!(r.plan("skyrimspecialedition", 173, 292849, None, &[], None, &v0).await.is_err());
        sans_choix.assert_hits(1);
        aucune.assert_hits(1);
        avec_choix.assert_hits(1);
        invalide.assert_hits(1);
        change.assert_hits(1);
        cet.assert_hits(1);
        autre_400.assert_hits(1);
        quota.assert_hits(1);
    }
}

/// M2d (04/12) : les exemples RÉELS des demandes (Firehouse 4.42.2, § 4 quater, JSON exacts de EXEMPLES-API-JEUX-V1.md)
/// et de l'avertissement de pose (4.42.3).
#[cfg(test)]
pub(crate) mod exemples_m2d {
    pub const DEMANDE_RE4_PRET: &str = include_str!("../fixtures/nexus162/demande-post-re4-pret.json");
    pub const DEMANDE_KH2_SANS_POSE: &str = include_str!("../fixtures/nexus162/demande-post-kh2-pret-sans-pose.json");
    pub const DEMANDE_RE2_POST: &str = include_str!("../fixtures/nexus162/demande-post-re2-en-preparation.json");
    pub const DEMANDE_RE2_EN_ATTENTE: &str = include_str!("../fixtures/nexus162/demande-get-re2-en-attente.json");
    pub const DEMANDE_RE2_PRET: &str = include_str!("../fixtures/nexus162/demande-get-re2-pret.json");
    pub const DEMANDE_SURVIVOR_POST: &str = include_str!("../fixtures/nexus162/demande-post-survivor-en-preparation.json");
    pub const DEMANDE_SURVIVOR_ECHEC: &str = include_str!("../fixtures/nexus162/demande-get-survivor-echec.json");
    pub const PLAN_RE4_SKIP_INTRO: &str = include_str!("../fixtures/nexus162/plan-re4-3169-17791-pret-prerequis-fluffy.json");
    pub const PLAN_FLUFFY_A_OBTENIR: &str = include_str!("../fixtures/nexus162/plan-re4-14-6737-a-obtenir-fluffy.json");
    /// ⚠ Aucun savoir RE Engine COMPLET n'a été reçu : c'est le savoir RÉEL de Cyberpunk (4.41.5) auquel SEUL le champ
    /// `avertissement_pose` a été ajouté, avec la valeur RÉELLE servie pour residentevil42023 / residentevil22019 (4.42.3).
    pub const SAVOIR_AVEC_AVERTISSEMENT: &str = include_str!("../fixtures/nexus162/savoir-cyberpunk-4415-avertissement-re.json");
    /// La phrase réelle de 4.42.3 (contrat, puce « 4.42.3 SERVIE »).
    pub const AVERTISSEMENT_RE: &str = "Les mods de ce jeu qui remplacent des fichiers (dossier natives/) n'ont d'effet que si REFramework est installé et que son « Loose File Loader » est activé (menu de REFramework, touche Inser). Sans cela, le mod est posé mais le jeu ne le voit pas.";
}

#[cfg(test)]
mod tests_m2d {
    use super::exemples_162::{v, SAVOIR_CYBERPUNK_4415};
    use super::exemples_m2d::*;
    use super::*;
    use httpmock::prelude::*;

    fn horloge() -> u64 {
        1_795_618_800
    }

    #[test]
    fn avertissement_pose_et_famille_se_lisent() {
        let s: SavoirNexus = serde_json::from_str(SAVOIR_AVEC_AVERTISSEMENT).unwrap();
        assert_eq!(s.avertissement().as_deref(), Some(AVERTISSEMENT_RE));
        assert!(s.utilisable() && s.famille.is_none());
        // Le savoir d'avant 4.42.3 (sans le champ) : rien à dire ; `null` : rien non plus.
        let s: SavoirNexus = serde_json::from_str(SAVOIR_CYBERPUNK_4415).unwrap();
        assert_eq!(s.avertissement(), None);
        let mut x = v(SAVOIR_CYBERPUNK_4415);
        x["avertissement_pose"] = Value::Null;
        x["famille"] = json!("re_engine");
        let s: SavoirNexus = serde_json::from_value(x).unwrap();
        assert_eq!((s.avertissement(), s.famille.as_ref().and_then(Value::as_str)), (None, Some("re_engine")));
        // Que des blancs : rien.
        let mut x = v(SAVOIR_CYBERPUNK_4415);
        x["avertissement_pose"] = json!("   ");
        assert_eq!(serde_json::from_value::<SavoirNexus>(x).unwrap().avertissement(), None);
    }

    /// `verifie` (annoncé par Firehouse le 04/12) : servi EXACTEMENT comme `valide`. Savoir RÉEL de Cyberpunk dont SEUL
    /// `etat` est changé (aucun savoir `verifie` réel reçu).
    #[test]
    fn un_savoir_verifie_est_utilisable_comme_valide() {
        let mut x = v(SAVOIR_CYBERPUNK_4415);
        for (etat, ok) in [("verifie", true), ("valide", true), ("a_confirmer", true), ("inconnu", false), ("autre", false)] {
            x["etat"] = json!(etat);
            let s: SavoirNexus = serde_json::from_value(x.clone()).unwrap();
            assert_eq!(s.utilisable(), ok, "{etat}");
            if ok {
                assert!(crate::mods::verifier_savoir(&s).is_ok(), "{etat}");
            }
        }
    }

    #[test]
    fn les_demandes_reelles_se_lisent() {
        let d = lire_demande(DEMANDE_RE4_PRET.as_bytes(), None).unwrap();
        assert_eq!((d.demande_id, d.etat.as_str(), d.jeu.as_deref(), d.pose_automatique, d.pose_motif.as_deref()), (1, "pret", Some("residentevil42023"), Some(true), None));
        let d = lire_demande(DEMANDE_KH2_SANS_POSE.as_bytes(), None).unwrap();
        assert_eq!((d.jeu.as_deref(), d.pose_automatique), (Some("kingdomhearts2finalmix"), Some(false)));
        assert!(d.pose_motif.as_deref().unwrap().starts_with("Frogtend ne sait pas encore poser seul"));
        let d = lire_demande(DEMANDE_RE2_POST.as_bytes(), None).unwrap();
        assert_eq!((d.demande_id, d.etat.as_str(), d.estimation_min, d.jeu.as_deref()), (3, "en_preparation", Some(15), None));
        let d = lire_demande(DEMANDE_RE2_EN_ATTENTE.as_bytes(), Some(3)).unwrap();
        assert_eq!((d.etape.as_deref(), d.estimation_min), (Some("en_attente"), Some(15)));
        let d = lire_demande(DEMANDE_RE2_PRET.as_bytes(), Some(3)).unwrap();
        assert_eq!((d.etat.as_str(), d.jeu.as_deref(), d.pose_automatique), ("pret", Some("residentevil22019"), Some(true)));
        let d = lire_demande(DEMANDE_SURVIVOR_POST.as_bytes(), None).unwrap();
        assert_eq!((d.demande_id, d.etat.as_str()), (4, "en_preparation"));
        let d = lire_demande(DEMANDE_SURVIVOR_ECHEC.as_bytes(), Some(4)).unwrap();
        assert_eq!((d.etat.as_str(), d.motif.as_deref()), ("echec", Some("jeu absent de Nexus (aucun jeu de ce nom)")));
        // `attente_accord` : aucun cas réel, forme du § 0 (motif sans montant).
        let d = lire_demande(
            br#"{"ok":true,"demande_id":5,"etat":"attente_accord","jeu":null,"etape":null,"estimation_min":null,"motif":"en attente de l'accord de Seb (budget)"}"#,
            Some(5),
        )
        .unwrap();
        assert_eq!(d.etat, "attente_accord");
        // Refusés : un autre numéro, un état inconnu, `pret` sans jeu, un domaine pas valable, un numéro nul.
        assert!(lire_demande(DEMANDE_RE2_PRET.as_bytes(), Some(4)).is_err());
        assert!(lire_demande(br#"{"demande_id":3,"etat":"fini"}"#, None).is_err());
        assert!(lire_demande(br#"{"demande_id":3,"etat":"pret","jeu":null}"#, None).is_err());
        assert!(lire_demande(br#"{"demande_id":3,"etat":"pret","jeu":"../x"}"#, None).is_err());
        assert!(lire_demande(br#"{"demande_id":0,"etat":"echec"}"#, None).is_err());
    }

    #[test]
    fn le_corps_d_une_demande_est_verifie() {
        let ok = CorpsDemande { steam_appid: Some("883710".into()), titre: "Resident Evil 2".into(), ..Default::default() };
        assert!(ok.verifier().is_ok());
        // Forme envoyée : clés absentes omises, `version_jeu` toujours là (null).
        assert_eq!(serde_json::to_value(&ok).unwrap(), json!({"steam_appid": "883710", "titre": "Resident Evil 2", "version_jeu": null}));
        let lb = CorpsDemande { launchbox_id: Some("199527".into()), titre: "Kingdom Hearts".into(), version_jeu: Some(VersionDemande { exe: "1.0.0.10".into() }), ..Default::default() };
        assert_eq!(serde_json::to_value(&lb).unwrap(), json!({"launchbox_id": "199527", "titre": "Kingdom Hearts", "version_jeu": {"exe": "1.0.0.10"}}));
        assert!(CorpsDemande { titre: "Sans clé".into(), ..Default::default() }.verifier().is_err());
        assert!(CorpsDemande { media_id: Some(110), titre: " ".into(), ..Default::default() }.verifier().is_err());
        assert!(CorpsDemande { media_id: Some(-3), titre: "Local".into(), ..Default::default() }.verifier().is_err());
        assert!(CorpsDemande { gog_id: Some("12&x=1".into()), titre: "Piège".into(), ..Default::default() }.verifier().is_err());
        assert!(CorpsDemande { media_id: Some(110), titre: "Dune".into(), version_jeu: Some(VersionDemande { exe: "".into() }), ..Default::default() }.verifier().is_err());
    }

    #[tokio::test]
    async fn demander_puis_suivre_avec_les_reponses_reelles() {
        let s = MockServer::start();
        let post = s.mock(|w, t| {
            w.method(POST)
                .path("/api/jeux/v1/nexus/demandes")
                .header("authorization", "Bearer j")
                .json_body(json!({"steam_appid": "883710", "titre": "Resident Evil 2", "version_jeu": null}));
            t.status(200).body(DEMANDE_RE2_POST);
        });
        let get = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/demandes/3");
            t.status(200).body(DEMANDE_RE2_PRET);
        });
        let perdue = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/demandes/9");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable", "detail": "inconnu"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let d = r.demander(&CorpsDemande { steam_appid: Some("883710".into()), titre: "Resident Evil 2".into(), ..Default::default() }).await.unwrap();
        assert_eq!((d.demande_id, d.etat.as_str()), (3, "en_preparation"));
        let d = r.demande(3).await.unwrap();
        assert_eq!(d.jeu.as_deref(), Some("residentevil22019"));
        assert!(matches!(r.demande(9).await, Err(Erreur::Introuvable(m)) if m == DEMANDE_PERDUE));
        // Un corps sans clé : rien ne part.
        assert!(r.demander(&CorpsDemande { titre: "x".into(), ..Default::default() }).await.is_err());
        post.assert_hits(1);
        get.assert_hits(1);
        perdue.assert_hits(1);
    }

    /// Le plan réel du prérequis Fluffy (`a_obtenir` + `apercu`) : un ARRÊT, sans rien de l'aperçu (jamais utilisé pour
    /// poser) ; le plan réel de RE4 « Skip Intro » demande ce prérequis (nexus:14, fichier principal).
    #[test]
    fn le_plan_fluffy_a_obtenir_est_un_arret_et_l_apercu_n_est_jamais_lu() {
        match lire_plan(&v(PLAN_FLUFFY_A_OBTENIR), "residentevil42023", 14, 6737).unwrap() {
            ReponsePlan::Arret { etat, motif, texte, avertissements, .. } => assert_eq!((etat.as_str(), motif, texte, avertissements.len()), ("a_obtenir", None, None, 0)),
            autre => panic!("{autre:?}"),
        }
        let p = match lire_plan(&v(PLAN_RE4_SKIP_INTRO), "residentevil42023", 3169, 17791).unwrap() {
            ReponsePlan::Pret(p) => p,
            autre => panic!("{autre:?}"),
        };
        let a = analyser_actions(&p.actions).unwrap();
        assert_eq!(a[0], ActionPlan::InstallerPrerequis { cle: "nexus:14".into(), mod_id: 14, file_id: None, facultatif: false });
        assert!(matches!(&a[1], ActionPlan::PoserMod(m) if m.regles[0].vers == "natives/"));
    }
    /// Besoin 72 : `jeu` part s'il est connu ; 400 `jeu_invalide` → renvoyée SANS `jeu`, une seule fois ; un autre 400
    /// n'est pas renvoyé ; `jeu_demande_ecarte` et `jeu_motif` sont lus (facultatifs).
    #[tokio::test]
    async fn le_jeu_retenu_part_et_un_jeu_invalide_fait_renvoyer_sans_lui_une_fois() {
        let s = MockServer::start();
        let avec = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/demandes").json_body(json!({"jeu": "residentevil2", "steam_appid": "883710", "titre": "Resident Evil 2", "version_jeu": null}));
            t.status(400).json_body(json!({"ok": false, "code": "jeu_invalide", "detail": "jeu inconnu"}));
        });
        let sans = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/demandes").json_body(json!({"steam_appid": "883710", "titre": "Resident Evil 2", "version_jeu": null}));
            t.status(200).body(r#"{"ok":true,"demande_id":3,"etat":"pret","jeu":"residentevil22019","pose_automatique":true,"pose_motif":null,"jeu_demande_ecarte":"residentevil2","jeu_motif":"L'année 2019 désigne le remake."}"#);
        });
        let autre = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/demandes").json_body(json!({"jeu": "xcom2", "media_id": 7, "titre": "X", "version_jeu": null}));
            t.status(400).json_body(json!({"ok": false, "code": "corps_invalide", "detail": "x"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let corps = CorpsDemande { jeu: Some("residentevil2".into()), steam_appid: Some("883710".into()), titre: "Resident Evil 2".into(), ..Default::default() };
        let d = r.demander(&corps).await.unwrap();
        assert_eq!((d.jeu.as_deref(), d.jeu_demande_ecarte.as_deref(), d.jeu_motif.as_deref()), (Some("residentevil22019"), Some("residentevil2"), Some("L'année 2019 désigne le remake.")));
        assert!(r.demander(&CorpsDemande { jeu: Some("xcom2".into()), media_id: Some(7), titre: "X".into(), ..Default::default() }).await.is_err());
        avec.assert_hits(1);
        sans.assert_hits(1);
        autre.assert_hits(1);
        // Les champs du besoin 72 sont facultatifs (réponses réelles sans eux : lues).
        assert_eq!(lire_demande(DEMANDE_RE4_PRET.as_bytes(), None).unwrap().jeu_motif, None);
        // Un `jeu` pas valable ne part jamais.
        for j in ["", "Resident", "re-4", &"a".repeat(61)] {
            assert!(CorpsDemande { jeu: Some(j.to_string()), media_id: Some(1), titre: "x".into(), ..Default::default() }.verifier().is_err(), "{j}");
        }
        assert!(jeu_demande_valable(&"a".repeat(60)));
    }
}

#[cfg(test)]
mod tests_163 {
    use super::exemples_163::*;
    use super::*;
    use httpmock::prelude::*;

    fn horloge() -> u64 {
        1_795_618_800
    }

    #[test]
    fn un_preset_refuse_d5d_dit_ses_effets_absents_et_d5e_son_motif() {
        let v: Value = serde_json::from_str(PLAN_SHARP_REFUSE_D5D).unwrap();
        let r = lire_plan(&v, "skyrimspecialedition", 102004, 447467).unwrap();
        let ReponsePlan::Arret { etat, effets_absents, .. } = r.clone() else { panic!("{r:?}") };
        assert_eq!((etat.as_str(), effets_absents.clone()), ("refuse", vec!["CAS.fx".to_string(), "Clarity.fx".into(), "Curves.fx".into(), "Tonemap.fx".into()]));
        let e = r.pret().unwrap_err().to_string();
        assert_eq!(e, "Ce preset a besoin de 4 effets d'image que Firehouse n'a pas encore : rien n'est téléchargé.");
        assert!(!e.contains(".fx"), "jamais un nom de fichier à l'écran");
        // D5e (ancien format, avant le lot 3b) : pas d'effets absents, le motif de Firehouse.
        let v: Value = serde_json::from_str(PLAN_UBERMUT_REFUSE_D5E).unwrap();
        let ReponsePlan::Arret { etat, motif, texte, effets_absents, .. } = lire_plan(&v, "skyrimspecialedition", 36860, 143850).unwrap() else { panic!() };
        assert!(effets_absents.is_empty());
        let m = message_arret(&etat, motif.as_deref(), texte.as_deref(), &effets_absents);
        assert!(m.starts_with("Firehouse refuse de poser ce mod. preset d'un ancien format"), "{m}");
        // Lus un à un : chaînes courtes sur une ligne, sans doublon ; au-delà de 20, le nombre des autres.
        let l = effets_absents_lus(&serde_json::json!({"effets_absents": ["A.fx", 3, "A.fx", "", "B\n.fx", "x".repeat(200), " C.fx "]}));
        assert_eq!(l, ["A.fx", "C.fx"]);
        assert!(message_arret("refuse", None, None, &["A.fx".to_string()]).starts_with("Ce preset a besoin d'un effet d'image"));
        // `outils_attendus` (facultatif) : absent = inconnu ; présent : ses clés sûres, sans doublon.
        let ReponsePlan::Arret { outils_attendus, preset, .. } = lire_plan(&v, "skyrimspecialedition", 36860, 143850).unwrap() else { panic!() };
        assert_eq!((outils_attendus, preset), (None, true));
        let mut v2 = v.clone();
        v2["etat"] = "a_obtenir".into();
        v2["outils_attendus"] = serde_json::json!(["reshade", "reshade_shaders", "reshade", "a:b", 3, "reshade_fx_sweetfx"]);
        let ReponsePlan::Arret { outils_attendus, .. } = lire_plan(&v2, "skyrimspecialedition", 36860, 143850).unwrap() else { panic!() };
        assert_eq!(outils_attendus.unwrap(), ["reshade", "reshade_shaders", "reshade_fx_sweetfx"]);
        v2["outils_attendus"] = serde_json::json!([]);
        assert!(matches!(lire_plan(&v2, "skyrimspecialedition", 36860, 143850).unwrap(), ReponsePlan::Arret { outils_attendus: Some(l), .. } if l.is_empty()));
        v2["outils_attendus"] = Value::Null;
        assert!(matches!(lire_plan(&v2, "skyrimspecialedition", 36860, 143850).unwrap(), ReponsePlan::Arret { outils_attendus: None, .. }));
    }

    #[test]
    fn requiert_se_lit_et_une_cle_douteuse_rend_l_outil_douteux() {
        let r = exemples_163::registre_reshade();
        assert_eq!(r.outil("reshade_fx_astrayfx").unwrap().requiert, ["reshade_shaders"]);
        let mut o = r.outil("reshade_fx_sweetfx").unwrap().clone();
        for douteux in [vec!["reshade_fx_sweetfx".to_string()], vec!["Reshade".into()], vec!["a:b".into()], vec!["trainer:12".into()]] {
            o.requiert = douteux.clone();
            assert!(!o.sain(), "{douteux:?}");
        }
        // `requiert: null` : aucun.
        let mut v: Vec<Value> = serde_json::from_str(REGISTRE_3B_EXTRAIT).unwrap();
        v[1]["requiert"] = Value::Null;
        let reg: RegistreOutils = serde_json::from_value(serde_json::json!({"outils": v})).unwrap();
        assert!(reg.outil("reshade_fx_sweetfx").unwrap().requiert.is_empty());
        assert!(SORTES_AVERTISSEMENT.contains(&"anti_triche"));
    }

    fn sha_de(o: &[u8]) -> String {
        use sha2::Digest;
        format!("{:x}", sha2::Sha256::digest(o))
    }

    fn a_entete(r: &HttpMockRequest, nom: &str) -> bool {
        r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case(nom)))
    }

    /// L'outil REFramework du registre RÉEL, pour ce contenu (empreinte et taille remplacées : la vraie archive de
    /// 13 Mo n'est pas dans le dépôt).
    fn outil_pour(o: &[u8]) -> OutilNexus {
        let r: RegistreOutils = serde_json::from_str(REGISTRE_D1).unwrap();
        let mut x = r.outil("reframework").unwrap().clone();
        x.fichier.sha256 = sha_de(o);
        x.fichier.taille_octets = o.len() as u64;
        x
    }

    fn archives(d: &Path) -> usize {
        std::fs::read_dir(d).map(|l| l.filter_map(|e| e.ok()).filter(|e| e.path().extension().is_some_and(|x| x == "archive")).count()).unwrap_or(0)
    }

    /// 0.246.1 : le registre RÉEL D5a (`reshade_shaders.version` à null) se lit en entier.
    #[test]
    fn le_registre_reel_d5a_avec_une_version_nulle_se_lit() {
        let r: RegistreOutils = serde_json::from_str(exemples_163::REGISTRE_D5A).unwrap();
        assert_eq!(r.ecartes, 0);
        assert_eq!(r.outils.iter().map(|o| o.cle.as_str()).collect::<Vec<_>>(), ["reshade", "reshade_shaders"]);
        let sh = r.outil("reshade_shaders").expect("reshade_shaders présent et sain");
        assert_eq!((sh.version.as_str(), sh.revision.as_str(), sh.fichier.taille_octets), ("", "0726711922a9", 56723));
        assert_eq!(r.outil("reshade").unwrap().version, "6.8.0");
    }

    /// 0.246.1 : une entrée illisible est écartée (et comptée), les autres restent ; `null` vaut la valeur par défaut ;
    /// un outil sans fichier n'est jamais sain ; les champs inconnus restent ignorés.
    #[test]
    fn une_entree_illisible_est_ecartee_et_les_autres_restent() {
        let mut v: Value = serde_json::from_str(exemples_163::REGISTRE_D5A).unwrap();
        let l = v["outils"].as_array_mut().unwrap();
        let mut sans_fichier = l[1].clone();
        sans_fichier["cle"] = json!("sans_fichier");
        sans_fichier["fichier"] = Value::Null;
        let mut tout_nul = l[1].clone();
        tout_nul["cle"] = json!("tout_nul");
        for c in ["nom", "role", "portee", "version", "place_disque_octets", "duree_estimee_min", "source", "mods_nexus", "dll_proxy", "avertissements", "installation", "commandes"] {
            tout_nul[c] = Value::Null;
        }
        tout_nul["champ_inconnu"] = json!({"x": [1, 2]});
        let mut sans_revision = l[1].clone();
        sans_revision["cle"] = json!("sans_revision");
        sans_revision["revision"] = Value::Null;
        let mut cle_nombre = l[1].clone();
        cle_nombre["cle"] = json!(42);
        l.extend([sans_fichier, tout_nul, sans_revision, cle_nombre, json!("pas un objet")]);
        let r: RegistreOutils = serde_json::from_value(v).unwrap();
        assert_eq!(r.ecartes, 2, "la clé en nombre et la chaîne nue");
        assert_eq!(r.outils.iter().map(|o| o.cle.as_str()).collect::<Vec<_>>(), ["reshade", "reshade_shaders", "sans_fichier", "tout_nul", "sans_revision"]);
        assert!(r.outil("reshade").is_some() && r.outil("reshade_shaders").is_some());
        // Sans fichier ni révision : lus, mais jamais proposés.
        let sf = r.outils.iter().find(|o| o.cle == "sans_fichier").unwrap();
        assert_eq!(sf.fichier, FichierOutil::default());
        assert!(!sf.sain() && r.outil("sans_fichier").is_none());
        assert!(r.outil("sans_revision").is_none());
        // Tout à null : valeurs par défaut, et toujours sain (fichier et révision complets).
        let tn = r.outil("tout_nul").unwrap();
        assert_eq!((tn.nom.as_str(), tn.portee.as_str(), tn.place_disque_octets), ("", "", 0));
        assert_eq!((tn.duree_estimee_min.clone(), tn.source.clone()), (DureeEstimee::default(), SourceOutil::default()));
        assert!(tn.mods_nexus.is_empty() && tn.dll_proxy.is_empty() && tn.installation.is_empty());
        // Un fichier aux champs nuls : lu, pas sain.
        let mut f: Value = serde_json::from_str(exemples_163::REGISTRE_D5A).unwrap();
        f["outils"][0]["fichier"] = json!({"nom_d_origine": null, "taille_octets": null, "sha256": null});
        let r: RegistreOutils = serde_json::from_value(f).unwrap();
        assert_eq!((r.ecartes, r.outils.len()), (0, 2));
        assert!(r.outil("reshade").is_none() && r.outil("reshade_shaders").is_some());
        // `outils` null ou absent : un registre vide, rien d'écarté.
        for corps in [r#"{"ok":true,"outils":null}"#, r#"{"ok":true}"#] {
            assert_eq!(serde_json::from_str::<RegistreOutils>(corps).unwrap(), RegistreOutils::default());
        }
    }

    /// 0.246.1 : le registre D1 se lit à l'identique (mêmes outils, même forme réécrite, rien d'écarté).
    #[test]
    fn le_registre_d1_se_lit_toujours_a_l_identique() {
        let r: RegistreOutils = serde_json::from_str(exemples_163::REGISTRE_D1).unwrap();
        assert_eq!(r.ecartes, 0);
        assert_eq!(r.outils.iter().map(|o| o.cle.as_str()).collect::<Vec<_>>(), ["reframework", "fluffy"]);
        assert!(r.outils.iter().all(OutilNexus::sain));
        let brut: Value = serde_json::from_str(exemples_163::REGISTRE_D1).unwrap();
        for (o, b) in r.outils.iter().zip(brut["outils"].as_array().unwrap()) {
            assert_eq!(o.version, b["version"].as_str().unwrap());
            assert_eq!(o.revision, b["revision"].as_str().unwrap());
            assert_eq!(o.fichier.sha256, b["fichier"]["sha256"].as_str().unwrap());
            assert_eq!(o.fichier.taille_octets, b["fichier"]["taille_octets"].as_u64().unwrap());
            assert_eq!(o.place_disque_octets, b["place_disque_octets"].as_u64().unwrap());
            assert_eq!(&o.installation, b["installation"].as_array().unwrap());
        }
        // Réécrit (forme du registre gardé) puis relu : identique, sans champ `ecartes`.
        let j = serde_json::to_value(&r).unwrap();
        assert!(j.get("ecartes").is_none());
        assert_eq!(serde_json::from_value::<RegistreOutils>(j).unwrap(), r);
    }

    #[tokio::test]
    async fn le_registre_reel_se_lit_puis_un_304_le_garde() {
        let s = MockServer::start();
        let premier = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").header("authorization", "Bearer j").matches(|r| !a_entete(r, "if-none-match"));
            t.status(200).header("ETag", ETAG_D1).header("X-Api-Jeux-Version", "1.63").header("Content-Type", "application/json").body(REGISTRE_D1);
        });
        let ensuite = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").header("if-none-match", ETAG_D1);
            t.status(304).header("ETag", ETAG_D1);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let ReponseOutils::Nouveau(reg, etag) = r.outils(None).await.unwrap() else { panic!("200 attendu") };
        assert_eq!(etag.as_deref(), Some(ETAG_D1), "l'ETag gardé TEL QUEL, guillemets compris");
        assert_eq!(reg.outils.iter().map(|o| o.cle.as_str()).collect::<Vec<_>>(), ["reframework", "fluffy"]);
        assert!(reg.outils.iter().all(OutilNexus::sain));
        assert_eq!(r.outils(etag.as_deref()).await.unwrap(), ReponseOutils::Inchange);
        premier.assert_hits(1);
        ensuite.assert_hits(1);
        // 0 appel à Nexus : la garde des quotas n'est jamais touchée.
        assert_eq!(*g.lock().unwrap(), Garde::default());
    }

    /// Un serveur qui sert le fichier de l'outil en 200, avec ou sans `X-Complet: 1` et `ETag`.
    fn serveur_fichier(o: &[u8], complet: bool, avec_etag: bool) -> MockServer {
        let s = MockServer::start();
        let (sha, o) = (sha_de(o), o.to_vec());
        s.mock(move |w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier").header("authorization", "Bearer j");
            let mut t = t.status(200).header("X-Sha256", sha.clone()).header("Content-Type", "application/octet-stream");
            if complet {
                t = t.header("X-Complet", "1");
            }
            if avec_etag {
                t = t.header("ETag", format!("\"{sha}\""));
            }
            t.body(o.clone());
        });
        s
    }

    #[tokio::test]
    async fn le_fichier_d_un_outil_n_est_pris_qu_avec_x_complet_et_etag() {
        let o: Vec<u8> = b"PK\x03\x04 REFramework de test".to_vec();
        let sha = sha_de(&o);
        let outil = outil_pour(&o);
        let g = Mutex::new(Garde::default());
        let arret = AtomicBool::new(false);
        for (complet, avec_etag) in [(false, true), (true, false)] {
            let s = serveur_fichier(&o, complet, avec_etag);
            let c = Client::nouveau(&s.base_url(), "j").unwrap();
            let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
            let d = tempfile::tempdir().unwrap();
            // Un `.part` et son ETag d'une réponse d'avant : retirés avec le refus.
            let nom = format!("outil-{}", &sha[..16]);
            std::fs::write(d.path().join(format!("{nom}.part")), b"PK").unwrap();
            std::fs::write(d.path().join(format!("{nom}.etag")), format!("\"{sha}\"")).unwrap();
            let e = Relais::avec(&c, &g, horloge).telecharger_outil(&src, &outil, d.path(), &arret, &|_, _, _| {}).await.unwrap_err();
            assert!(matches!(e, Erreur::Serveur(_)), "{e:?}");
            assert_eq!(archives(d.path()), 0, "rien n'est gardé");
            assert!(!d.path().join(format!("{nom}.part")).exists() && !d.path().join(format!("{nom}.etag")).exists(), "ni le .part ni son ETag");
        }
        let s = serveur_fichier(&o, true, true);
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let d = tempfile::tempdir().unwrap();
        let a = Relais::avec(&c, &g, horloge).telecharger_outil(&src, &outil, d.path(), &arret, &|_, _, _| {}).await.unwrap();
        assert_eq!(std::fs::read(&a.chemin).unwrap(), o, "les octets reçus, comptés");
        assert_eq!(a.chemin, d.path().join(format!("outil-{}.archive", &sha[..16])), "nommée par son empreinte, jamais par la clé");
        // Déjà là et juste : reprise telle quelle (aucune question).
        let s_vide = MockServer::start();
        let c2 = Client::nouveau(&s_vide.base_url(), "j").unwrap();
        let src2 = crate::source::Source::Firehouse(Client::nouveau(&s_vide.base_url(), "j").unwrap());
        Relais::avec(&c2, &g, horloge).telecharger_outil(&src2, &outil, d.path(), &arret, &|_, _, _| {}).await.unwrap();
        // L'empreinte du registre n'est pas celle servie : rien n'est gardé.
        let mut faux = outil.clone();
        faux.fichier.sha256 = "1".repeat(64);
        let d2 = tempfile::tempdir().unwrap();
        assert!(Relais::avec(&c, &g, horloge).telecharger_outil(&src, &faux, d2.path(), &arret, &|_, _, _| {}).await.is_err());
        assert_eq!(archives(d2.path()), 0);
    }

    #[tokio::test]
    async fn un_outil_en_preparation_202_est_attendu_puis_recu() {
        let o: Vec<u8> = b"PK\x03\x04 REFramework en preparation".to_vec();
        let sha = sha_de(&o);
        let s = MockServer::start();
        let mut prep = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier");
            t.status(202).header("Retry-After", "3").json_body(json!({"ok": true, "etat": "en_cours"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        let arret = AtomicBool::new(false);
        let attendu = AtomicBool::new(false);
        let outil = outil_pour(&o);
        // Une « seconde » de 50 ms : l'attente de 3 s en dure 150.
        let r = Relais::avec(&c, &g, horloge).avec_seconde(std::time::Duration::from_millis(50));
        let suivi = |e: &'static str, _: u64, _: u64| {
            if e == "obtention" {
                attendu.store(true, Ordering::SeqCst);
            }
        };
        let telechargement = r.telecharger_outil(&src, &outil, d.path(), &arret, &suivi);
        // Pendant l'attente, Firehouse finit de préparer : le fichier complet est servi.
        let bascule = async {
            while !attendu.load(Ordering::SeqCst) {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            assert_eq!(archives(d.path()), 0, "un 202 n'est jamais pris pour le fichier");
            prep.assert_hits(1);
            prep.delete();
            let (sha, o) = (sha.clone(), o.clone());
            s.mock(move |w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier");
                t.status(200).header("X-Sha256", sha.clone()).header("X-Complet", "1").header("ETag", format!("\"{sha}\"")).body(o.clone());
            });
        };
        let (a, _) = tokio::join!(telechargement, bascule);
        let a = a.unwrap();
        assert_eq!(crate::sauvegarde::empreinte(&a.chemin).unwrap(), sha);
    }

    #[tokio::test]
    async fn introuvable_et_archive_changee() {
        let o: Vec<u8> = b"PK\x03\x04 REFramework".to_vec();
        let outil = outil_pour(&o);
        let g = Mutex::new(Garde::default());
        let arret = AtomicBool::new(false);
        // 404 réel (D2) : introuvable, dit comme tel (jamais « mod non reconnu »).
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier");
            t.status(404).header("Content-Type", "application/json").body(FICHIER_404);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let d = tempfile::tempdir().unwrap();
        let e = Relais::avec(&c, &g, horloge).telecharger_outil(&src, &outil, d.path(), &arret, &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Introuvable(m) if m.contains("outil")), "{e:?}");
        // 409 `archive_changee` sur une reprise : le `.part` et son ETag partent, l'erreur dit de relire.
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier");
            t.status(409).json_body(json!({"ok": false, "code": "archive_changee", "detail": "archive changée"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let nom = format!("outil-{}", &outil.fichier.sha256[..16]);
        std::fs::write(d.path().join(format!("{nom}.part")), b"PK").unwrap();
        std::fs::write(d.path().join(format!("{nom}.etag")), "\"ancien\"").unwrap();
        let e = Relais::avec(&c, &g, horloge).telecharger_outil(&src, &outil, d.path(), &arret, &|_, _, _| {}).await.unwrap_err();
        assert_eq!(e.to_string(), OUTIL_CHANGE);
        assert!(!d.path().join(format!("{nom}.part")).exists() && !d.path().join(format!("{nom}.etag")).exists());
    }

    #[tokio::test]
    async fn un_telechargement_d_outil_coupe_reprend_avec_if_range() {
        let o: Vec<u8> = (0..3_000_000u32).map(|i| (i % 253) as u8).collect();
        let sha = sha_de(&o);
        let etag = format!("\"{sha}\"");
        let outil = outil_pour(&o);
        let s = MockServer::start();
        let premier = {
            let (sha, etag, o) = (sha.clone(), etag.clone(), o.clone());
            s.mock(move |w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier").matches(|r| !a_entete(r, "range"));
                t.status(200).header("ETag", etag.clone()).header("X-Sha256", sha.clone()).header("X-Complet", "1").body(o.clone());
            })
        };
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        let arret = AtomicBool::new(false);
        let e = Relais::avec(&c, &g, horloge)
            .telecharger_outil(&src, &outil, d.path(), &arret, &|etape, _, _| {
                if etape == "telechargement" {
                    arret.store(true, Ordering::Relaxed);
                }
            })
            .await
            .unwrap_err();
        assert!(matches!(e, Erreur::Perimee(_)), "{e:?}");
        premier.assert_hits(1);
        let nom = format!("outil-{}", &sha[..16]);
        let n = std::fs::metadata(d.path().join(format!("{nom}.part"))).unwrap().len() as usize;
        assert!(n > 0 && n < o.len());
        assert_eq!(std::fs::read_to_string(d.path().join(format!("{nom}.etag"))).unwrap(), etag);
        let suite = {
            let (sha, etag, o) = (sha.clone(), etag.clone(), o.clone());
            s.mock(move |w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/outils/reframework/fichier").header("range", format!("bytes={n}-")).header("if-range", etag.clone());
                t.status(206)
                    .header("content-range", format!("bytes {n}-{}/{}", o.len() - 1, o.len()))
                    .header("ETag", etag.clone())
                    .header("X-Sha256", sha.clone())
                    .header("X-Complet", "1")
                    .body(&o[n..]);
            })
        };
        arret.store(false, Ordering::Relaxed);
        let a = Relais::avec(&c, &g, horloge).telecharger_outil(&src, &outil, d.path(), &arret, &|_, _, _| {}).await.unwrap();
        suite.assert_hits(1);
        premier.assert_hits(1);
        assert_eq!(std::fs::read(&a.chemin).unwrap(), o);
        assert!(!d.path().join(format!("{nom}.part")).exists() && !d.path().join(format!("{nom}.etag")).exists());
    }

    #[test]
    fn avertissements_et_gestes() {
        let l = avertissements_lus(&[json!({"sorte": "dll_deposee", "quand": "installation", "texte": "  Un texte.  "}), json!("pas un objet"), json!({"sorte": "Une Sorte !"})]);
        assert_eq!(l[0], AvertissementFh { sorte: "dll_deposee".into(), quand: "installation".into(), texte: "Un texte.".into() });
        assert_eq!((l[1].sorte.as_str(), l[2].sorte.as_str()), ("", ""), "illisible : phrase neutre, jamais un refus");
        assert!(SORTES_AVERTISSEMENT.contains(&"exe_patche"));
        assert_eq!(gestes_a_la_main(&[]).unwrap(), Vec::<String>::new());
        let g = |n: usize| (0..n).map(|i| json!({"geste_court": format!("Geste {i}")})).collect::<Vec<_>>();
        assert_eq!(gestes_a_la_main(&g(GESTES_MAX)).unwrap().len(), 2);
        assert!(gestes_a_la_main(&g(GESTES_MAX + 1)).is_err(), "au plus 2 (contrat)");
        assert_eq!(gestes_a_la_main(&[json!({"geste_court": "Dans Fluffy, coche le mod puis clique Install"})]).unwrap(), ["Dans Fluffy, coche le mod puis clique Install"]);
        for faux in [json!("texte nu"), json!({"geste": "x"}), json!({"geste_court": ""}), json!({"geste_court": "a\nb"}), json!({"geste_court": 3})] {
            assert!(gestes_a_la_main(std::slice::from_ref(&faux)).is_err(), "{faux}");
        }
    }
}

#[cfg(test)]
mod tests_163_avertissements_a_obtenir {
    use super::*;

    #[test]
    fn un_plan_a_obtenir_porte_ses_avertissements_absents_vides() {
        let v = json!({"ok": true, "jeu": "residentevil42023", "mod_id": 3169, "file_id": 17791, "etat": "a_obtenir", "apercu": {},
            "avertissements": [{"sorte": "dll_deposee", "quand": "installation", "texte": "Un texte."}]});
        let ReponsePlan::Arret { avertissements, .. } = lire_plan(&v, "residentevil42023", 3169, 17791).unwrap() else { panic!() };
        assert_eq!(avertissements_lus(&avertissements)[0].sorte, "dll_deposee");
        let sans = json!({"ok": true, "etat": "a_obtenir"});
        let ReponsePlan::Arret { avertissements, .. } = lire_plan(&sans, "residentevil42023", 3169, 17791).unwrap() else { panic!() };
        assert!(avertissements.is_empty(), "absent = liste vide");
    }
}

/// M5a : les exemples RÉELS du contrat 1.63, lot 4a (Firehouse 4.50.0, 04/12), recopiés TELS QUELS.
#[cfg(test)]
pub(crate) mod exemples_trainers {
    /// Les entrées `trainer_1` (Cyberpunk 2077) et `trainer_2` (Elden Ring) du registre (un extrait : la liste seule).
    pub const REGISTRE: &str = include_str!("../fixtures/nexus163/trainers/registre-trainers-extrait.json");
    pub const TRAINERS_CYBERPUNK: &str = include_str!("../fixtures/nexus163/trainers/trainers-cyberpunk2077-200.json");
    pub const TRAINERS_ELDEN: &str = include_str!("../fixtures/nexus163/trainers/trainers-eldenring-200.json");
    pub const PLAN_CYBERPUNK_PRET: &str = include_str!("../fixtures/nexus163/trainers/plan-trainer_1-cyberpunk2077-pret.json");
    pub const PLAN_ELDEN_REFUSE: &str = include_str!("../fixtures/nexus163/trainers/plan-trainer_2-eldenring-refuse.json");
    pub const PLAN_ELDEN_EXCEPTION: &str = include_str!("../fixtures/nexus163/trainers/plan-trainer_2-eldenring-pret-exception.json");

    /// Le registre de la forme servie (`{ok, outils}`) avec les deux entrées réelles.
    pub fn registre() -> super::RegistreOutils {
        let l: serde_json::Value = serde_json::from_str(REGISTRE).unwrap();
        serde_json::from_value(serde_json::json!({"ok": true, "outils": l})).unwrap()
    }
}

#[cfg(test)]
mod tests_trainers {
    use super::exemples_trainers::*;
    use super::*;
    use httpmock::prelude::*;

    fn horloge() -> u64 {
        1_795_618_800
    }

    #[test]
    fn les_deux_trainers_reels_du_registre_sont_sains() {
        let r = registre();
        assert_eq!(r.ecartes, 0);
        let c = r.outil("trainer_1").expect("trainer_1 sain");
        assert_eq!((c.portee.as_str(), c.source.sorte.as_str()), ("pc", "depot"));
        assert_eq!(c.source.url_affichee.as_deref(), Some("https://flingtrainer.com/trainer/cyberpunk-2077-trainer-16095388215/"));
        let t = c.trainer_sain().unwrap();
        assert_eq!((t.jeu.as_str(), t.admin, t.dotnet, t.bits, t.signe), ("cyberpunk2077", true, false, 64, false));
        assert_eq!(t.exe, "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe");
        assert_eq!((t.plage.min.as_deref(), t.plage.max.as_deref(), t.plage.ouverte, t.plage.texte.as_str()), (Some("2.0"), Some("2.5"), false, "v2.0-v2.5"));
        assert_eq!((t.options, t.touches.len()), (Some(46), 0));
        let e = r.outil("trainer_2").unwrap().trainer_sain().unwrap();
        assert_eq!((e.jeu.as_str(), e.plage.max.as_deref(), e.options), ("eldenring", Some("1.16.1"), Some(35)));
        // Les avertissements réels : `antivirus`, `anti_triche`, `administrateur` — tous des sortes connues.
        for a in avertissements_lus(&c.avertissements) {
            assert!(SORTES_AVERTISSEMENT.contains(&a.sorte.as_str()), "{}", a.sorte);
        }
        assert!(SORTES_AVERTISSEMENT.contains(&"version"));
        assert!(SORTES_AVERTISSEMENT.contains(&"apres_pose"), "ZR1-f1 : contrat 1.63, Firehouse 4.115.1");
    }

    #[test]
    fn un_trainer_douteux_n_est_jamais_sain() {
        let l: Value = serde_json::from_str(REGISTRE).unwrap();
        let base = l[0].clone();
        let mut cas: Vec<Value> = Vec::new();
        for (champ, valeur) in [
            ("exe", json!("../x.exe")),
            ("exe", json!("C:\\x.exe")),
            ("exe", json!("dossier\\x.exe")),
            ("exe", json!("trainer.dll")),
            ("exe", json!("CON.exe")),
            ("bits", json!(16)),
            ("jeu", json!("Cyber Punk")),
            ("touches", json!([{"touche": "F1\nF2", "effet_fr": "x"}])),
            ("touches", json!([{"touche": "F1", "effet_fr": ""}])),
        ] {
            let mut v = base.clone();
            v["trainer"][champ] = valeur;
            cas.push(v);
        }
        let mut sans = base.clone();
        sans["trainer"] = Value::Null;
        cas.push(sans);
        let mut portee = base.clone();
        portee["portee"] = json!("jeu");
        cas.push(portee);
        let mut ancienne_cle = base.clone();
        ancienne_cle["cle"] = json!("trainer:1");
        cas.push(ancienne_cle);
        for v in cas {
            let o: OutilNexus = serde_json::from_value(v.clone()).unwrap();
            assert!(!o.sain() && o.trainer_sain().is_none(), "{v}");
        }
        // Un trainer avec des touches lisibles reste sain.
        let mut bon = base.clone();
        bon["trainer"]["touches"] = json!([{"touche": "F1", "effet_fr": "Santé infinie"}]);
        let o: OutilNexus = serde_json::from_value(bon).unwrap();
        assert_eq!(o.trainer_sain().unwrap().touches[0].effet_fr, "Santé infinie");
        // `requiert` ne contient jamais un trainer.
        assert!(!cle_requise_sure("trainer_1") && cle_requise_sure("reshade_shaders"));
    }

    #[test]
    fn la_liste_reelle_et_le_choix_se_lisent() {
        let r: ReponseTrainers = serde_json::from_str(TRAINERS_CYBERPUNK).unwrap();
        assert_eq!((r.jeu.as_str(), r.version_jeu_reconnue.as_deref(), r.choix_lu().as_deref()), ("cyberpunk2077", Some("2.50"), Some("trainer_1")));
        let l = r.lus();
        assert_eq!((l[0].verdict.as_str(), l[0].admin, l[0].bits, l[0].version.as_str()), ("plage_couvre", true, Some(64), "v2.0-v2.5"));
        let e: ReponseTrainers = serde_json::from_str(TRAINERS_ELDEN).unwrap();
        assert_eq!((e.version_jeu_reconnue.clone(), e.choix_lu(), e.lus()[0].verdict.clone()), (None, Some("trainer_2".to_string()), "non_confirme".to_string()));
        // Un verdict inconnu : prudent ; une clé douteuse : écartée, et le choix qui la désigne aussi.
        let v = json!({"ok": true, "jeu": "x", "choix": "trainer:3", "trainers": [{"cle": "trainer:3"}, {"cle": "trainer_4", "verdict": "genial"}, "pas un objet"]});
        let r: ReponseTrainers = serde_json::from_value(v).unwrap();
        assert_eq!(r.lus().len(), 1);
        assert_eq!(r.lus()[0].verdict, "non_confirme");
        assert_eq!(r.choix_lu(), None);
    }

    #[test]
    fn l_action_outil_a_cote_reelle_est_acceptee() {
        let p: PlanTrainer = serde_json::from_str(PLAN_CYBERPUNK_PRET).unwrap();
        let a = analyser_actions(&p.actions).unwrap();
        assert_eq!(a[0], ActionPlan::InstallerOutil("trainer_1".into()));
        let ActionPlan::OutilACote(o) = &a[1] else { panic!() };
        assert_eq!(o.chemin, "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe");
        assert_eq!((o.cle.as_str(), o.delai_s, o.admin, o.arguments.len()), ("trainer_1", 20, true, 0));
        assert_eq!(o.version_exe, ["2.5"]);
        assert!(gestes_a_la_main(&p.a_la_main).unwrap()[0].contains("menu 🎯"));
        let x: PlanTrainer = serde_json::from_str(PLAN_ELDEN_EXCEPTION).unwrap();
        assert_eq!((x.etat.as_str(), x.anti_triche_lus(), x.verdict.as_str()), ("pret", vec!["Easy Anti-Cheat".to_string()], "non_confirme"));
        assert!(avertissements_lus(&x.avertissements).iter().any(|a| a.sorte == "version"));
        assert!(matches!(&analyser_actions(&x.actions).unwrap()[1], ActionPlan::OutilACote(o) if o.version_exe.is_empty()));
        let r: PlanTrainer = serde_json::from_str(PLAN_ELDEN_REFUSE).unwrap();
        assert_eq!((r.etat.as_str(), r.actions.len(), r.anti_triche_lus().len()), ("refuse", 0, 1));
        assert!(r.motif.unwrap().contains("Easy Anti-Cheat"));
    }

    #[test]
    fn une_action_outil_a_cote_d_une_autre_forme_est_refusee() {
        let p: Value = serde_json::from_str(PLAN_CYBERPUNK_PRET).unwrap();
        let base = p["actions"][1].clone();
        let changer = |f: &dyn Fn(&mut Value)| {
            let mut v = base.clone();
            f(&mut v);
            analyser_actions(&[v])
        };
        assert!(changer(&|v| v["programme"]["base"] = json!("jeu")).is_err());
        assert!(changer(&|v| v["programme"]["outil"] = json!("trainer_2")).is_err());
        assert!(changer(&|v| v["programme"]["chemin"] = json!("../cmd.exe")).is_err());
        assert!(changer(&|v| v["programme"]["chemin"] = json!("C:/Windows/System32/cmd.exe")).is_err());
        assert!(changer(&|v| v["programme"]["chemin"] = json!("x.bat")).is_err());
        assert!(changer(&|v| v["dossier_travail"] = json!("jeu")).is_err());
        assert!(changer(&|v| v["quand"] = json!("avant_jeu")).is_err());
        assert!(changer(&|v| v["fermer_avec_le_jeu"] = json!(false)).is_err());
        assert!(changer(&|v| v["arguments"] = json!(["a\"b"])).is_err());
        // Une barre oblique inverse (elle neutraliserait le guillemet posé autour de l'argument) : refusée.
        assert!(changer(&|v| v["arguments"] = json!(["fin\\"])).is_err());
        assert!(changer(&|v| v["arguments"] = json!([1])).is_err());
        assert!(changer(&|v| v["admin"] = json!("oui")).is_err());
        assert!(changer(&|v| v["delai_s"] = json!(-1)).is_err());
        // Un délai trop long : plafonné, jamais refusé ; des arguments simples : gardés tels quels.
        let a = changer(&|v| {
            v["delai_s"] = json!(9999);
            v["arguments"] = json!(["-x", "--y=1"]);
        })
        .unwrap();
        assert!(matches!(&a[0], ActionPlan::OutilACote(o) if o.delai_s == DELAI_TRAINER_MAX_S && o.arguments == ["-x", "--y=1"]));
    }

    #[tokio::test]
    async fn les_routes_des_trainers_sont_lues_et_reverifiees() {
        let s = MockServer::start();
        let liste = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/trainers").query_param("version_exe", "2.5");
            t.status(200).header("content-type", "application/json").body(TRAINERS_CYBERPUNK);
        });
        let plan = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/trainer/trainer_1/plan").query_param("version_exe", "2.5");
            t.status(200).header("content-type", "application/json").body(PLAN_CYBERPUNK_PRET);
        });
        let refuse = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/eldenring/trainer/trainer_2/plan");
            t.status(200).header("content-type", "application/json").body(PLAN_ELDEN_REFUSE);
        });
        let absent = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/inconnu/trainers");
            t.status(404).json_body(json!({"ok": false}));
        });
        let autre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/eldenring/trainers");
            t.status(200).header("content-type", "application/json").body(TRAINERS_CYBERPUNK);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let v = VersionJeu { boutique: None, affichee: None, exe: Some("2.5".into()) };
        assert_eq!(r.trainers("cyberpunk2077", &v).await.unwrap().choix_lu().as_deref(), Some("trainer_1"));
        assert_eq!(r.plan_trainer("cyberpunk2077", "trainer_1", &v).await.unwrap().etat, "pret");
        let sans = VersionJeu { boutique: None, affichee: None, exe: None };
        assert_eq!(r.plan_trainer("eldenring", "trainer_2", &sans).await.unwrap().etat, "refuse");
        assert!(r.trainers("inconnu", &sans).await.unwrap().lus().is_empty(), "404 : aucune liste");
        assert!(matches!(r.trainers("eldenring", &sans).await, Err(Erreur::Serveur(_))), "réponse d'un autre jeu");
        // Une clé douteuse ne part jamais.
        assert!(r.plan_trainer("eldenring", "../x", &sans).await.is_err());
        liste.assert();
        plan.assert();
        refuse.assert();
        absent.assert();
        autre.assert();
    }
}

/// Contrat 1.66 (figé le 06/12, Firehouse 4.59.0) : les formes servies relevées par Firehouse, dans `fixtures/nexus166/`.
#[cfg(test)]
pub(crate) mod exemples_166 {
    pub const JEUX_EPIC_APP: &str = include_str!("../fixtures/nexus166/jeux-epic-app.json");
    pub const JEUX_TITRE_REDUIT: &str = include_str!("../fixtures/nexus166/jeux-titre-reduit.json");
    pub const SAVOIR_SKYRIM_EPIC: &str = include_str!("../fixtures/nexus166/savoir-skyrimse-epic.json");
    pub const SAVOIR_SKYRIM_SANS_BOUTIQUE: &str = include_str!("../fixtures/nexus166/savoir-skyrimse-sans-boutique.json");
    pub const SAVOIR_GOG_INCONNU: &str = include_str!("../fixtures/nexus166/savoir-gog-inconnu.json");
    pub const PLAN_BOUTIQUE_INCONNU: &str = include_str!("../fixtures/nexus166/plan-boutique-inconnu.json");
    pub const PACK_PLAN_INCONNU: &str = include_str!("../fixtures/nexus166/pack-plan-inconnu.json");
    pub const CORRESPONDANCE_PROPOSEE: &str = include_str!("../fixtures/nexus166/correspondances-proposee.json");
    pub const CORRESPONDANCE_ETABLIE: &str = include_str!("../fixtures/nexus166/correspondances-etablie.json");
    pub const CORRESPONDANCE_409: &str = include_str!("../fixtures/nexus166/correspondances-409.json");
    /// L'AppName Epic de Skyrim SE (relevé réel chez Seb, amorce de Firehouse).
    pub const APP_SKYRIM: &str = "ac82db5035584c7f8a2c548d98c86b2c";
}

/// Contrat 1.67 (figé le 07/12, Firehouse 4.61.0) : la clé `anti_triche` du savoir, relevée chez Firehouse et ajoutée
/// aux savoirs réels déjà gardés (`fixtures/nexus167/`). Eldenring « présent » est un savoir FICTIF (le vrai n'est pas
/// encore servi) portant la valeur rangée par Firehouse.
#[cfg(test)]
pub(crate) mod exemples_167 {
    pub const SAVOIR_CYBERPUNK_AUCUN: &str = include_str!("../fixtures/nexus167/savoir-cyberpunk-aucun.json");
    pub const SAVOIR_SKYRIM_SANS_BOUTIQUE_AUCUN: &str = include_str!("../fixtures/nexus167/savoir-skyrimse-sans-boutique-aucun.json");
    pub const SAVOIR_SKYRIM_EPIC_AUCUN: &str = include_str!("../fixtures/nexus167/savoir-skyrimse-epic-aucun.json");
    pub const SAVOIR_RE4_AUCUN: &str = include_str!("../fixtures/nexus167/savoir-re4-aucun.json");
    pub const SAVOIR_XCOM2_INCONNU: &str = include_str!("../fixtures/nexus167/savoir-xcom2-inconnu.json");
    pub const SAVOIR_ELDENRING_PRESENT: &str = include_str!("../fixtures/nexus167/savoir-fictif-eldenring-present.json");
    pub const SAVOIR_ELDENRING_NON_SERVI: &str = include_str!("../fixtures/nexus167/savoir-eldenring-non-servi.json");
}

#[cfg(test)]
mod tests_167 {
    use super::exemples_167::*;
    use super::*;

    fn lu(s: &str) -> SavoirNexus {
        serde_json::from_str(s).unwrap()
    }

    #[test]
    fn les_releves_reels_se_lisent() {
        for s in [SAVOIR_CYBERPUNK_AUCUN, SAVOIR_SKYRIM_SANS_BOUTIQUE_AUCUN, SAVOIR_SKYRIM_EPIC_AUCUN, SAVOIR_RE4_AUCUN] {
            let a = lu(s).anti_triche_servi().cloned().unwrap();
            assert_eq!((a.etat, a.liste.len(), a.texte, a.source.as_deref(), a.certitude.as_deref()), (EtatAntiTriche::Aucun, 0, None, Some("pcgamingwiki"), Some("deduite")));
        }
        assert_eq!(lu(SAVOIR_CYBERPUNK_AUCUN).etat, "verifie");
        assert_eq!(lu(SAVOIR_XCOM2_INCONNU).anti_triche_servi().map(|a| a.etat), Some(EtatAntiTriche::Inconnu));
        let p = lu(SAVOIR_ELDENRING_PRESENT).anti_triche_servi().cloned().unwrap();
        assert_eq!((p.etat, p.liste, p.certitude.as_deref()), (EtatAntiTriche::Present, vec!["Easy Anti-Cheat".to_string()], Some("lue")));
        assert_eq!(p.texte.as_deref(), Some("Ce jeu a un anti-triche (Easy Anti-Cheat) : les mods sont à réserver au jeu hors ligne."));
        // Pas servi : pas de clé ; un Firehouse d'avant 1.67 : pas de clé non plus.
        assert!(lu(SAVOIR_ELDENRING_NON_SERVI).anti_triche.is_none());
        assert!(lu(exemples_166::SAVOIR_SKYRIM_SANS_BOUTIQUE).anti_triche.is_none());
    }

    #[test]
    fn la_cle_d_un_savoir_non_servi_ne_compte_pas() {
        let mut v: Value = serde_json::from_str(SAVOIR_ELDENRING_NON_SERVI).unwrap();
        v["anti_triche"] = json!({"etat": "aucun", "liste": [], "source": "admin", "certitude": "lue", "texte": null, "lu_le": null});
        let s: SavoirNexus = serde_json::from_value(v).unwrap();
        assert!(s.anti_triche.is_some() && s.anti_triche_servi().is_none());
    }

    #[test]
    fn la_cle_se_lit_de_facon_tolerante() {
        let etat = |v: Value| AntiTriche::lire(&v).etat;
        let base = json!({"etat": "aucun", "liste": [], "source": "admin", "certitude": "lue", "texte": null, "lu_le": null});
        assert_eq!(etat(base.clone()), EtatAntiTriche::Aucun);
        for (cle, valeur) in [("etat", json!("absent")), ("etat", json!(null)), ("source", json!("ia")), ("certitude", json!("probable")), ("liste", json!("x")), ("liste", json!(["BattlEye"]))] {
            let mut v = base.clone();
            v[cle] = valeur.clone();
            assert_eq!(etat(v), EtatAntiTriche::Inconnu, "{cle} = {valeur}");
        }
        assert_eq!(etat(json!("aucun")), EtatAntiTriche::Inconnu);
        assert_eq!(etat(json!([])), EtatAntiTriche::Inconnu);
        // Un savoir dont la clé est illisible reste lisible (jamais une erreur).
        let mut v: Value = serde_json::from_str(SAVOIR_CYBERPUNK_AUCUN).unwrap();
        v["anti_triche"] = json!(12);
        let s: SavoirNexus = serde_json::from_value(v).unwrap();
        assert_eq!(s.anti_triche_servi().map(|a| a.etat), Some(EtatAntiTriche::Inconnu));
    }

    #[test]
    fn noms_et_phrase_sont_nettoyes_et_bornes() {
        let mut noms: Vec<Value> = (0..15).map(|i| json!(format!("Anti {i}"))).collect();
        noms.push(json!("anti 0"));
        noms.push(json!(" \u{7}  "));
        noms.push(json!(42));
        noms.insert(0, json!(format!("Easy\u{0}Anti-Cheat{}", "x".repeat(100))));
        let a = AntiTriche::lire(&json!({"etat": "present", "liste": noms, "source": "pcgamingwiki", "certitude": "lue", "texte": format!("Ligne\n{}", "é".repeat(400))}));
        assert_eq!(a.liste.len(), 10);
        assert!(a.liste[0].starts_with("EasyAnti-Cheat") && a.liste[0].chars().count() == 60);
        let t = a.texte.unwrap();
        assert!(t.starts_with("Ligneé") && t.chars().count() == TEXTE_ANTI_TRICHE_MAX && !t.chars().any(char::is_control));
        // `texte` n'est gardé que pour `present` ; un `present` à la phrase vide reste `present` (sans phrase).
        let aucun = AntiTriche::lire(&json!({"etat": "aucun", "liste": [], "source": "pcgamingwiki", "certitude": "deduite", "texte": "Rien"}));
        assert_eq!((aucun.etat, aucun.texte), (EtatAntiTriche::Aucun, None));
        // m1 : les caractères de format invisibles (sens d'écriture, largeur nulle, U+FEFF) sont retirés aussi.
        let bidi = AntiTriche::lire(&json!({"etat": "present", "liste": ["\u{202E}Battl\u{200B}Eye\u{2066}", "\u{FEFF}\u{200F}"], "source": "admin", "certitude": "lue", "texte": "\u{202A}Ce jeu\u{200D} a un\u{2069} anti-triche.\u{FEFF}"}));
        assert_eq!(bidi.liste, ["BattlEye"]);
        assert_eq!(bidi.texte.as_deref(), Some("Ce jeu a un anti-triche."));
        let vide = AntiTriche::lire(&json!({"etat": "present", "liste": ["BattlEye"], "source": "admin", "certitude": "lue", "texte": "  "}));
        assert_eq!((vide.etat, vide.texte), (EtatAntiTriche::Present, None));
    }
}

#[cfg(test)]
mod tests_166 {
    use super::exemples_166::*;
    use super::*;
    use httpmock::prelude::*;

    fn horloge() -> u64 {
        1_795_618_800
    }

    #[test]
    fn le_critere_epic_part_en_une_seule_question_encodee() {
        let c = Critere::Epic { app: APP_SKYRIM.into(), namespace: Some("ac82db50".into()), item: Some("item1".into()), titre: Some("The Elder Scrolls V: Skyrim Special Edition".into()) };
        let q = c.requete();
        assert!(q.starts_with(&format!("epic_app={APP_SKYRIM}&epic_namespace=ac82db50&epic_item=item1&titre=")), "{q}");
        assert!(!q.contains(' ') && !q.contains(": "), "titre encodé : {q}");
        // Les absents ne partent pas.
        let seul = Critere::Epic { app: APP_SKYRIM.into(), namespace: None, item: Some(" ".into()), titre: None };
        assert_eq!(seul.requete(), format!("epic_app={APP_SKYRIM}"));
        assert!(boutique_du_contrat("epic") && boutique_du_contrat("battlenet") && !boutique_du_contrat("origin") && !boutique_du_contrat("EPIC"));
    }

    #[test]
    fn les_jeux_1_66_disent_par_et_boutique() {
        let l: ReponseJeux = serde_json::from_str(JEUX_EPIC_APP).unwrap();
        assert_eq!((l.jeux[0].par.as_deref(), l.jeux[0].boutique.as_deref()), (Some("correspondance"), Some("epic")));
        assert_eq!(choisir_jeu(&l.jeux).map(|j| j.domaine.as_str()), Some("skyrimspecialedition"));
        assert!(!l.jeux[0].par_le_titre());
        let t: ReponseJeux = serde_json::from_str(JEUX_TITRE_REDUIT).unwrap();
        assert!(choisir_jeu(&t.jeux).is_none(), "une certitude moyenne ne choisit jamais");
        assert!(t.jeux.iter().all(JeuNexus::par_le_titre));
        assert_eq!(t.jeux.iter().map(|j| (j.domaine.as_str(), j.game_id)).collect::<Vec<_>>(), [("skyrimspecialedition", Some(1704)), ("skyrim", Some(110))]);
        // Une réponse d'avant 1.66 (sans `par`) se lit toujours.
        let ancien: JeuNexus = serde_json::from_value(json!({"domaine": "xcom2", "certitude": "haute"})).unwrap();
        assert_eq!((ancien.par, ancien.boutique), (None, None));
    }

    #[test]
    fn le_savoir_epic_se_lit_et_se_suit() {
        let s: SavoirNexus = serde_json::from_str(SAVOIR_SKYRIM_EPIC).unwrap();
        assert_eq!((s.boutique.as_deref(), s.etat.as_str(), s.version_jeu_visee.as_deref(), s.revision.as_deref()), (Some("epic"), "a_confirmer", Some("1.7"), Some("2026-12-06.1:epic")));
        assert_eq!(s.boutiques, ["steam"], "servi tel quel (sic)");
        assert!(s.utilisable());
        crate::mods::verifier_savoir(&s).expect("le savoir Epic est suivi par Frogtend");
        assert_eq!(crate::mods::chemin_parties_du_savoir(&s).as_deref(), Some(r"%USERPROFILE%\Documents\My Games\Skyrim Special Edition EPIC\Saves"));
        // U2 : le nom court du chargeur hors Nexus, jamais sa note (un site, un « build »).
        assert_eq!(s.chargeurs_hors_frogtend(), ["SKSE64"]);
        let mut avec_id = s.clone();
        avec_id.chargeurs[0].mod_id = Some(30379);
        assert!(avec_id.chargeurs_hors_frogtend().is_empty(), "un chargeur de Nexus n'est pas « hors Frogtend »");
        // Sans boutique : la réponse de 1.65, `parties` null = inconnu (jamais deviné).
        let sans: SavoirNexus = serde_json::from_str(SAVOIR_SKYRIM_SANS_BOUTIQUE).unwrap();
        assert_eq!((sans.boutique.clone(), sans.version_jeu_visee.as_deref(), sans.parties.clone()), (None, Some("1.6"), None));
        assert_eq!(crate::mods::chemin_parties_du_savoir(&sans), None);
        // Des `parties` illisibles (racine inconnue, chemin qui remonte, pas un objet) : inconnu.
        for faux in [json!({"racine": "nulle_part", "chemin": "Saves"}), json!({"racine": "mes_jeux", "chemin": "../x"}), json!("Saves"), json!({"racine": "mes_jeux"})] {
            let mut x = s.clone();
            x.parties = Some(faux.clone());
            assert_eq!(crate::mods::chemin_parties_du_savoir(&x), None, "{faux}");
        }
        // Le dossier du jeu et AppData\Local ont aussi leur jeton.
        let mut x = s.clone();
        x.parties = Some(json!({"racine": "jeu", "chemin": "Saves/Profil"}));
        assert_eq!(crate::mods::chemin_parties_du_savoir(&x).as_deref(), Some(r"<dossier du jeu>\Saves\Profil"));
        // L2 : sous le dossier du jeu, jamais un seul niveau, ni une racine de pose (Data) ou un dossier sous elle.
        for faux in [json!({"racine": "jeu", "chemin": "Saves"}), json!({"racine": "data", "chemin": "Saves"}), json!({"racine": "jeu", "chemin": "Data/Saves"}), json!({"racine": "jeu", "chemin": "data/x/y"}), json!({"racine": "jeu", "chemin": "Data"})] {
            x.parties = Some(faux.clone());
            assert_eq!(crate::mods::chemin_parties_du_savoir(&x), None, "{faux}");
        }
        x.parties = Some(json!({"racine": "appdata_jeu", "chemin": "Saves"}));
        assert_eq!(crate::mods::chemin_parties_du_savoir(&x).as_deref(), Some(r"%LOCALAPPDATA%\Skyrim Special Edition EPIC\Saves"));
        // GOG : inconnu, avec son motif (jamais le savoir d'une autre boutique).
        let g: SavoirNexus = serde_json::from_str(SAVOIR_GOG_INCONNU).unwrap();
        assert!(!g.utilisable());
        assert_eq!(g.motif_inconnu().as_deref(), Some("savoir établi pour steam — pas encore pour gog"));
    }

    #[tokio::test]
    async fn le_savoir_et_le_plan_partent_avec_la_boutique() {
        let s = MockServer::start();
        let epic = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir").query_param("boutique", "epic");
            t.status(200).header("content-type", "application/json").body(SAVOIR_SKYRIM_EPIC);
        });
        let gog = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir").query_param("boutique", "gog");
            t.status(200).header("content-type", "application/json").body(SAVOIR_GOG_INCONNU);
        });
        // Une réponse pour une AUTRE boutique que celle demandée.
        let steam = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir").query_param("boutique", "steam");
            t.status(200).header("content-type", "application/json").body(SAVOIR_SKYRIM_EPIC);
        });
        let plan_gog = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan").query_param("boutique", "gog").query_param("version_exe", "1.6.1170.0");
            t.status(200).header("content-type", "application/json").body(PLAN_BOUTIQUE_INCONNU);
        });
        let plan_autre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan").query_param("boutique", "epic");
            t.status(200).header("content-type", "application/json").body(PLAN_BOUTIQUE_INCONNU);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let lu = r.savoir("skyrimspecialedition", Some("epic")).await.unwrap();
        assert_eq!((lu.boutique.as_deref(), lu.version_jeu_visee.as_deref()), (Some("epic"), Some("1.7")));
        let inconnu = r.savoir("skyrimspecialedition", Some("gog")).await.unwrap();
        assert_eq!((inconnu.etat.as_str(), inconnu.motif_inconnu().is_some()), ("inconnu", true));
        assert!(matches!(r.savoir("skyrimspecialedition", Some("steam")).await, Err(Erreur::Serveur(_))), "réponse pour une autre boutique : illisible");
        // Hors de la liste fermée : refusé sur place, rien ne part.
        assert!(matches!(r.savoir("skyrimspecialedition", Some("origin")).await, Err(Erreur::Refus(_))));
        epic.assert_hits(1);
        gog.assert_hits(1);
        steam.assert_hits(1);
        // Le plan : `boutique=` à côté de la version ; `inconnu` est un arrêt (jamais un plan d'une autre boutique).
        let v = VersionJeu { boutique: Some("gog".into()), affichee: None, exe: Some("1.6.1170.0".into()) };
        match r.plan("skyrimspecialedition", 173, 292849, None, &[], None, &v).await.unwrap() {
            // C7 + U1 : un arrêt « boutique », avec NOTRE phrase (le motif brut n'est pas gardé).
            ReponsePlan::Arret { etat, motif, texte, .. } => {
                assert_eq!((etat.as_str(), motif.as_deref()), (ETAT_BOUTIQUE_INCONNUE, None));
                let dit = message_arret(&etat, None, texte.as_deref(), &[]);
                assert_eq!(dit, "Firehouse ne sait pas encore poser ce mod pour la version GOG de ce jeu : rien n'est installé.");
                assert!(!dit.contains("ne connaît pas encore ce jeu"));
            }
            autre => panic!("{autre:?}"),
        }
        plan_gog.assert_hits(1);
        let v2 = VersionJeu { boutique: Some("epic".into()), affichee: None, exe: None };
        assert!(matches!(r.plan("skyrimspecialedition", 173, 292849, None, &[], None, &v2).await, Err(Erreur::Serveur(_))), "plan d'une autre boutique");
        plan_autre.assert_hits(1);
        // Une boutique hors liste n'est jamais envoyée.
        assert_eq!(VersionJeu { boutique: Some("origin".into()), ..Default::default() }.parametre_boutique(), None);
        assert_eq!(v.parametres(), ["version_exe=1.6.1170.0"], "jamais dans les listes de mods");
    }

    #[tokio::test]
    async fn le_choix_de_la_personne_est_dit_une_fois() {
        let s = MockServer::start();
        let corps = |d: &str| json!({"boutique": "epic", "id": APP_SKYRIM, "domaine": d, "epic_namespace": "ns", "epic_item": "it"});
        let proposee = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/correspondances").json_body(corps("skyrimspecialedition"));
            t.status(200).header("content-type", "application/json").body(CORRESPONDANCE_PROPOSEE);
        });
        let etablie = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/correspondances").json_body(json!({"boutique": "epic", "id": APP_SKYRIM, "domaine": "skyrim"}));
            t.status(200).header("content-type", "application/json").body(CORRESPONDANCE_ETABLIE);
        });
        let deja = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/correspondances").json_body(corps("fallout4"));
            t.status(409).header("content-type", "application/json").body(CORRESPONDANCE_409);
        });
        let inconnu = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/correspondances").json_body(corps("zzz"));
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let avec = |d: &str| CorpsCorrespondance { boutique: "epic".into(), id: APP_SKYRIM.into(), domaine: d.into(), epic_namespace: Some("ns".into()), epic_item: Some("it".into()) };
        assert_eq!(r.correspondance(&avec("skyrimspecialedition")).await.unwrap(), "proposee");
        let sans_ids = CorpsCorrespondance { boutique: "epic".into(), id: APP_SKYRIM.into(), domaine: "skyrim".into(), ..Default::default() };
        assert_eq!(r.correspondance(&sans_ids).await.unwrap(), "etablie", "les identifiants absents ne partent pas");
        assert!(matches!(r.correspondance(&avec("fallout4")).await, Err(Erreur::Conflit(m)) if m == CORRESPONDANCE_DEJA_ETABLIE));
        assert!(matches!(r.correspondance(&avec("zzz")).await, Err(Erreur::Introuvable(m)) if m == CORRESPONDANCE_INCONNUE));
        // Un identifiant douteux, une boutique hors liste : rien ne part.
        assert!(r.correspondance(&CorpsCorrespondance { id: "a/b".into(), ..avec("skyrim") }).await.is_err());
        assert!(r.correspondance(&CorpsCorrespondance { boutique: "origin".into(), ..avec("skyrim") }).await.is_err());
        proposee.assert_hits(1);
        etablie.assert_hits(1);
        deja.assert_hits(1);
        inconnu.assert_hits(1);
    }

    /// C5 : un 409 d'un AUTRE code a une phrase neutre ; un 400, « Firehouse n'a pas compris ce choix » ; la garde
    /// (quota) se consulte sans rien envoyer.
    #[tokio::test]
    async fn les_refus_d_un_choix_sont_lus_par_leur_code() {
        let s = MockServer::start();
        let autre_409 = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/correspondances").json_body_partial(r#"{"domaine": "fallout4"}"#);
            t.status(409).json_body(json!({"ok": false, "code": "autre_chose", "detail": "texte brut de Firehouse"}));
        });
        let incompris = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/correspondances").json_body_partial(r#"{"domaine": "skyrim"}"#);
            t.status(400).json_body(json!({"ok": false, "code": "domaine_invalide", "detail": "texte brut"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let avec = |d: &str| CorpsCorrespondance { boutique: "epic".into(), id: APP_SKYRIM.into(), domaine: d.into(), ..Default::default() };
        assert!(matches!(r.correspondance(&avec("fallout4")).await, Err(Erreur::Conflit(m)) if m == CORRESPONDANCE_CONFLIT));
        assert!(matches!(r.correspondance(&avec("skyrim")).await, Err(Erreur::Refus(m)) if m == "Firehouse n'a pas compris ce choix."));
        autre_409.assert_hits(1);
        incompris.assert_hits(1);
        assert!(r.garde_permet().is_ok());
        g.lock().unwrap().quota = Some(Quota429 { jusqua: horloge() + 600, code: "nexus_quota".into(), reprise: None });
        assert!(r.garde_permet().is_err(), "quota atteint : refusé sur place");
    }

    /// C1 : un Firehouse d'avant 1.66 ignore `?boutique=` (réponse SANS `boutique`) : savoir et plan valent pour Steam et
    /// GOG ; pour une autre boutique, ils sont tenus pour inconnus (« trop ancien »).
    #[tokio::test]
    async fn un_firehouse_trop_ancien_ne_vaut_que_pour_steam_et_gog() {
        let s = MockServer::start();
        let savoir = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir");
            t.status(200).header("content-type", "application/json").body(SAVOIR_SKYRIM_SANS_BOUTIQUE);
        });
        let plan = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/mod/173/fichier/292849/plan");
            t.status(200).json_body(json!({"ok": true, "etat": "a_obtenir", "jeu": "skyrimspecialedition", "mod_id": 173, "file_id": 292849}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let epic = r.savoir("skyrimspecialedition", Some("epic")).await.unwrap();
        assert_eq!((epic.etat.as_str(), epic.boutique.as_deref(), epic.motif.as_deref()), ("inconnu", Some("epic"), Some(MOTIF_TROP_ANCIEN)));
        assert!(!epic.utilisable() && epic.racines.is_empty(), "rien du savoir d'une autre boutique n'est gardé");
        for b in ["steam", "gog"] {
            assert!(r.savoir("skyrimspecialedition", Some(b)).await.unwrap().utilisable(), "{b} : la réponse de 1.65 vaut");
        }
        assert!(r.savoir("skyrimspecialedition", None).await.unwrap().utilisable());
        savoir.assert_hits(4);
        let v = |b: &str| VersionJeu { boutique: Some(b.into()), ..Default::default() };
        match r.plan("skyrimspecialedition", 173, 292849, None, &[], None, &v("uplay")).await.unwrap() {
            ReponsePlan::Arret { etat, texte, .. } => {
                assert_eq!(etat, ETAT_BOUTIQUE_INCONNUE);
                assert_eq!(texte_arret(&etat, None, texte.as_deref()), "Firehouse est trop ancien pour la boutique de ce jeu : rien n'est installé.");
            }
            autre => panic!("{autre:?}"),
        }
        assert!(matches!(r.plan("skyrimspecialedition", 173, 292849, None, &[], None, &v("steam")).await.unwrap(), ReponsePlan::Arret { etat, .. } if etat == "a_obtenir"));
        plan.assert_hits(2);
    }

    /// U1 : notre phrase pour un savoir inconnu dans la boutique du jeu (jamais le motif brut).
    #[test]
    fn la_phrase_d_une_boutique_pas_encore_connue() {
        assert_eq!(phrase_savoir_boutique("gog", &["steam".into()]), "Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu (il le sait pour celle de Steam).");
        assert_eq!(phrase_savoir_boutique("gog", &[]), "Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu.");
        assert_eq!(
            phrase_savoir_boutique("uplay", &["steam".into(), "gog".into(), "uplay".into(), "nimporte".into()]),
            "Firehouse ne sait pas encore poser les mods de la version Ubisoft Connect de ce jeu (il le sait pour celles de Steam et de GOG)."
        );
        assert_eq!(
            phrase_savoir_boutique("epic", &["steam".into(), "gog".into(), "xboxone".into()]),
            "Firehouse ne sait pas encore poser les mods de la version Epic Games de ce jeu (il le sait pour celles de Steam, de GOG et de Xbox)."
        );
    }
}

/// MS3a : le contrat 1.70 (besoins 86-89). Les plans `pret` et `a_obtenir` sont des réponses RÉELLES (14/12/2026,
/// Firehouse 4.100.1, copie Epic de Skyrim SE), recopiées telles quelles ; le plan `refuse` est l'exemple du contrat
/// 1.70 § 5 (Firehouse n'a pas relevé de plan refusé réel : sa clé `_origine` le dit).
#[cfg(test)]
pub(crate) mod exemples_170 {
    /// Contrat 1.70 § 5, 1er exemple : un mod pas encore gardé, sur Epic, qui demande SkyUI (qui demande SKSE) : `refuse`.
    pub const PLAN_REFUSE_SKYUI_EPIC: &str = include_str!("../fixtures/nexus170/plan-skyrimse-epic-refuse-skyui.json");
    /// RÉEL : le preset « Sharp and Colorful » (102004/447467) prêt : Azurite et Lux facultatifs posables (en actions
    /// `installer_prerequis` avec `facultatif: true`), Community Shaders facultatif refusé (dans `prerequis_attendus`
    /// seulement), `touche_parties: false`, la durée en secondes, les octets à transférer et ceux des prérequis.
    pub const PLAN_PRESET_PRET_EPIC: &str = include_str!("../fixtures/nexus170/plan-skyrimse-102004-447467-pret-170-preset-epic.json");
    /// RÉEL : le mod 272 (fichier 850671) `a_obtenir`, avec un prérequis REQUIS posable (USSEP) et `touche_parties: true`.
    pub const PLAN_A_OBTENIR_USSEP_EPIC: &str = include_str!("../fixtures/nexus170/plan-skyrimse-272-850671-a_obtenir-170-epic.json");
}

#[cfg(test)]
mod tests_170 {
    use super::exemples_170 as ex;
    use super::*;

    fn v(t: &str) -> Value {
        serde_json::from_str(t).unwrap()
    }

    #[test]
    fn les_cles_1_70_d_un_plan_pret_se_lisent() {
        let ReponsePlan::Pret(p) = lire_plan(&v(ex::PLAN_PRESET_PRET_EPIC), "skyrimspecialedition", 102004, 447467).unwrap() else { panic!() };
        let a = p.p170.prerequis_attendus.as_ref().unwrap();
        assert_eq!(a.len(), 3);
        assert_eq!((a[0].mod_id, a[0].nom.as_deref(), a[0].file_id, a[0].taille_octets, a[0].besoin.as_str(), a[0].etat.as_str()), (Some(42731), Some("Azurite Weathers and Seasons"), Some(734909), Some(99_023_345), "facultatif", "posable"));
        assert_eq!((a[1].mod_id, a[1].nom.as_deref(), a[1].file_id, a[1].besoin.as_str(), a[1].etat.as_str()), (Some(86492), Some("Community Shaders"), None, "facultatif", "refuse"));
        assert!(a[1].motif.as_deref().is_some_and(|m| m.contains("SKSE")));
        assert_eq!((a[2].mod_id, a[2].taille_octets, a[2].etat.as_str(), a[2].motif.as_deref()), (Some(43158), Some(300_794_224), "posable", None));
        assert_eq!(p.p170.touche_parties, Some(Some(false)));
        assert!(p.p170.touche_parties_motif.as_deref().is_some_and(|m| m.contains("ne change que l'image")));
        assert_eq!(p.p170.duree_estimee_s, Some(DureeEstimee { min: 1, max: 33 }));
        assert_eq!((p.p170.octets_a_transferer, p.p170.octets_prerequis), (Some(4_447_098), Some(399_817_569)));
        // Aucun prérequis requis refusé : le preset n'est jamais refusé par un facultatif.
        assert!(p.p170.requis_refuse().is_none());
        // Les actions `installer_prerequis` portent `facultatif` (§ 2.3) ; le refusé (Community Shaders) n'en est
        // jamais une (Q5).
        let actions = analyser_actions(&p.actions).unwrap();
        assert_eq!(actions[0], ActionPlan::InstallerPrerequis { cle: "nexus:42731".into(), mod_id: 42731, file_id: None, facultatif: true });
        assert_eq!(actions[1], ActionPlan::InstallerPrerequis { cle: "nexus:43158".into(), mod_id: 43158, file_id: None, facultatif: true });
        assert!(!actions.iter().any(|x| matches!(x, ActionPlan::InstallerPrerequis { mod_id: 86492, .. })));
        // Le plan relu par serde (les tests de pose) porte les mêmes clés.
        let q: PlanNexus = serde_json::from_value(v(ex::PLAN_PRESET_PRET_EPIC)).unwrap();
        assert_eq!(q.p170, p.p170);
        // Et l'aller-retour garde « null » ≠ absent.
        let mut w = v(ex::PLAN_PRESET_PRET_EPIC);
        w["touche_parties"] = Value::Null;
        let q: PlanNexus = serde_json::from_value(w).unwrap();
        let r: PlanNexus = serde_json::from_value(serde_json::to_value(&q).unwrap()).unwrap();
        assert_eq!((q.p170.touche_parties, r.p170.touche_parties), (Some(None), Some(None)));
    }

    /// RÉEL (Firehouse 4.100.1) : un plan `a_obtenir` porte ses clés 1.70, dont un prérequis requis posable (USSEP).
    #[test]
    fn un_plan_a_obtenir_reel_porte_ses_cles_1_70() {
        let r = lire_plan(&v(ex::PLAN_A_OBTENIR_USSEP_EPIC), "skyrimspecialedition", 272, 850671).unwrap();
        let ReponsePlan::Arret { etat, p170, .. } = &r else { panic!("{r:?}") };
        assert_eq!(etat, "a_obtenir");
        let a = p170.prerequis_attendus.as_ref().unwrap();
        assert_eq!(a.len(), 1);
        assert_eq!((a[0].mod_id, a[0].file_id, a[0].taille_octets, a[0].requis(), a[0].etat.as_str()), (Some(266), Some(850248), Some(184_202_573), true, "posable"));
        assert_eq!(a[0].nom.as_deref(), Some("Unofficial Skyrim Special Edition Patch - USSEP"));
        assert_eq!((p170.touche_parties, p170.duree_estimee_s.clone()), (Some(Some(true)), Some(DureeEstimee { min: 1, max: 13 })));
        assert!(p170.touche_parties_motif.as_deref().is_some_and(|m| m.contains(".esp")));
        assert_eq!((p170.octets_a_transferer, p170.octets_prerequis), (Some(5_942_670), Some(184_202_573)));
        assert!(p170.requis_refuse().is_none());
    }

    #[test]
    fn un_plan_refuse_porte_ses_cles_1_70_et_un_ancien_plan_aucune() {
        let ReponsePlan::Arret { etat, p170, .. } = lire_plan(&v(ex::PLAN_REFUSE_SKYUI_EPIC), "skyrimspecialedition", 1, 2).unwrap() else { panic!() };
        assert_eq!(etat, "refuse");
        assert_eq!(p170.touche_parties, Some(None), "null : on ne sait pas (≠ absent)");
        assert!(p170.touche_parties_motif.is_some());
        assert!(p170.prerequis_attendus.is_none() && p170.duree_estimee_s.is_none() && p170.octets_a_transferer.is_none());
        // Un plan d'avant 1.70 : aucune clé (comportement d'avant).
        let ReponsePlan::Pret(p) = lire_plan(&v(exemples_162::PLAN_PREREQUIS), "cyberpunk2077", 4198, 184341).unwrap() else { panic!() };
        assert_eq!(p.p170, Plan170::default());
        assert_eq!(analyser_actions(&p.actions).unwrap()[0], ActionPlan::InstallerPrerequis { cle: "nexus:2380".into(), mod_id: 2380, file_id: None, facultatif: false });
    }

    #[test]
    fn les_prerequis_attendus_se_lisent_un_a_un_sans_rien_ecarter() {
        let lu = |x: Value| Plan170::lu(&json!({ "prerequis_attendus": x }));
        assert_eq!(lu(json!([])).prerequis_attendus, Some(vec![]), "servi vide ≠ absent");
        assert_eq!(Plan170::lu(&json!({})).prerequis_attendus, None);
        assert_eq!(lu(json!("pas une liste")).prerequis_attendus, None);
        let mut l = lu(json!([
            {"nom": "Sans numéro", "besoin": "requis", "etat": "posable"},
            {"nom": "Refusé sans numéro", "besoin": "requis", "etat": "refuse", "motif": "Pas sur Epic."},
            {"mod_id": 5, "nom": "  Nom\u{7}  trop\n", "besoin": "bizarre", "etat": "posable"},
            {"mod_id": 6, "nom": null, "besoin": "facultatif", "etat": "drôle", "motif": "  "},
            {"mod_id": 7, "nom": "x".repeat(500), "etat": "refuse", "motif": "m".repeat(900)}
        ]))
        .prerequis_attendus
        .unwrap();
        assert_eq!(l.len(), 5, "jamais écartée en silence");
        assert_eq!((l[0].mod_id, l[0].etat.as_str()), (None, "inconnu"), "posable sans numéro : inconnu");
        let refuse = l.remove(1);
        assert_eq!((refuse.mod_id, refuse.etat.as_str()), (None, "refuse"), "un refus sans numéro reste un refus");
        assert_eq!((l[1].nom.as_deref(), l[1].besoin.as_str()), (Some("Nom  trop"), "requis"), "nettoyé ; besoin inconnu : requis");
        assert_eq!((l[2].nom.as_deref(), l[2].besoin.as_str(), l[2].etat.as_str(), l[2].motif.as_deref()), (None, "facultatif", "inconnu", None));
        assert_eq!((l[3].nom.as_ref().map(|n| n.chars().count()), l[3].motif.as_ref().map(|m| m.chars().count()), l[3].besoin.as_str()), (Some(120), Some(400), "requis"));
        // Un requis refusé (§ 2.1) se trouve ; un facultatif refusé, jamais.
        let p = lu(json!([{"mod_id": 9, "nom": "SkyUI", "besoin": "requis", "etat": "refuse", "motif": "SKSE."}]));
        assert_eq!(p.requis_refuse().and_then(|x| x.nom.as_deref()), Some("SkyUI"));
        assert!(lu(json!([{"mod_id": 9, "besoin": "facultatif", "etat": "refuse"}])).requis_refuse().is_none());
        // La durée : les deux nombres, dans l'ordre ; sinon absente.
        assert_eq!(duree_s_lue(&json!({"min": 25, "max": 3})), Some(DureeEstimee { min: 3, max: 25 }));
        assert_eq!(duree_s_lue(&json!({"min": 3})), None);
        assert_eq!(duree_s_lue(&Value::Null), None);
        assert_eq!(Plan170::lu(&json!({"touche_parties": "oui"})).touche_parties, None, "une forme inattendue : comme absente");
        assert_eq!(Plan170::lu(&json!({"touche_parties": true})).touche_parties, Some(Some(true)));
    }

    #[test]
    fn la_duree_d_un_outil_en_secondes_est_facultative() {
        let o: OutilNexus = serde_json::from_value(json!({"cle": "reshade", "duree_estimee_min": {"min": 1, "max": 1}, "duree_estimee_s": {"min": 0, "max": 5}})).unwrap();
        assert_eq!(o.duree_estimee_s, Some(DureeEstimee { min: 0, max: 5 }));
        let o: OutilNexus = serde_json::from_value(json!({"cle": "reshade", "duree_estimee_s": null})).unwrap();
        assert_eq!(o.duree_estimee_s, None);
        let o: OutilNexus = serde_json::from_value(json!({"cle": "reshade"})).unwrap();
        assert_eq!(o.duree_estimee_s, None);
    }
}

/// MS3b : les catégories de mods du contrat 1.70 § 1, relevés RÉELS (15/12/2026, Firehouse 4.101.0, Cyberpunk 2077)
/// recopiés tels quels.
#[cfg(test)]
pub(crate) mod exemples_170_categories {
    pub const RECOMMANDES: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-recommandes-200.json");
    pub const RECOMMANDES_VISUELS: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-recommandes-visuels-200.json");
    pub const TENDANCES: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-tendances-200.json");
    pub const TOUS_INCONNUE_400: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-tous-categorie-inconnue-400.json");
    pub const TOUS_Q_ARCHIVE: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-tous-q-archive-200.json");
    pub const TOUS_Q_ARCHIVE_APPARENCE: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-tous-q-archive-apparence-200.json");
    pub const TOUS_Q_ARCHIVE_CORRECTIFS: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-tous-q-archive-correctifs-200.json");
    pub const TOUS_TRADUCTIONS: &str = include_str!("../fixtures/nexus170/mods-cyberpunk-tous-traductions-200.json");
}

#[cfg(test)]
mod tests_170_categories {
    use super::exemples_170_categories::*;
    use super::*;
    use httpmock::prelude::*;

    const T0: u64 = 1_795_618_800;
    fn horloge() -> u64 {
        T0
    }

    fn lu(t: &str) -> ListeTous {
        serde_json::from_str(t).unwrap()
    }

    /// Aucune requête ne porte `categorie=`.
    fn sans_categorie(r: &httpmock::prelude::HttpMockRequest) -> bool {
        !r.query_params.as_ref().is_some_and(|q| q.iter().any(|(k, _)| k == "categorie"))
    }

    fn version() -> VersionJeu {
        VersionJeu { boutique: None, affichee: Some("2.5".into()), exe: None }
    }

    #[test]
    fn les_releves_reels_1_70_se_lisent() {
        let noms = [
            ("correctifs", "Correctifs"),
            ("visuels", "Graphismes"),
            ("interface", "Interface"),
            ("gameplay", "Façon de jouer"),
            ("contenu", "Nouveau contenu"),
            ("apparence", "Personnages et tenues"),
            ("audio", "Sons et musiques"),
            ("outils", "Outils pour les mods"),
            ("traductions", "Traductions"),
            ("triche", "Triche"),
            ("autres", "Autres"),
        ];
        // (relevé, liste, total, catégorie à la racine, mods lus)
        let attendus = [
            (RECOMMANDES, "recommandes", 3, None, 2),
            (RECOMMANDES_VISUELS, "recommandes", 0, Some("visuels"), 0),
            (TENDANCES, "tendances", 10, None, 2),
            (TOUS_Q_ARCHIVE, "tous", 2349, None, 2),
            (TOUS_Q_ARCHIVE_APPARENCE, "tous", 2229, Some("apparence"), 2),
            (TOUS_Q_ARCHIVE_CORRECTIFS, "tous", 0, Some("correctifs"), 0),
            (TOUS_TRADUCTIONS, "tous", 0, Some("traductions"), 0),
        ];
        for (texte, liste, total, categorie, n) in attendus {
            let l = lu(texte);
            assert_eq!((l.liste.as_deref(), l.total, l.categorie.as_deref(), l.mods.len()), (Some(liste), total, categorie, n), "{liste} {categorie:?}");
            // Les 11, toujours, dans l'ordre de la liste fermée, même celles que le jeu n'a pas.
            let c = l.categories.as_ref().unwrap();
            assert_eq!(c.iter().map(|x| (x.cle.as_str(), x.nom.as_str())).collect::<Vec<_>>(), noms);
            assert!(c.iter().all(|x| categorie_du_contrat(&x.cle)));
        }
        // Chaque mod porte sa clé et son nom français.
        let r = lu(RECOMMANDES);
        assert_eq!((r.mods[0].mod_id, r.mods[0].categorie.as_deref(), r.mods[0].categorie_nom.as_deref()), (107, Some("outils"), Some("Outils pour les mods")));
        let a = lu(TOUS_Q_ARCHIVE_APPARENCE);
        assert!(a.mods.iter().all(|m| m.categorie.as_deref() == Some("apparence") && m.categorie_nom.as_deref() == Some("Personnages et tenues")));
        let t = lu(TOUS_Q_ARCHIVE);
        assert_eq!(t.mods.iter().map(|m| m.categorie.as_deref()).collect::<Vec<_>>(), [Some("outils"), Some("apparence")]);
        // Ce que reçoit l'interface (sérialisation de la commande) : les mêmes clés.
        let j = serde_json::to_value(&a).unwrap();
        assert_eq!(j["categorie"], "apparence");
        assert_eq!(j["categories"].as_array().unwrap().len(), 11);
        assert_eq!(j["categories"][5], json!({"cle": "apparence", "nom": "Personnages et tenues"}));
        assert_eq!((j["mods"][0]["categorie"].as_str(), j["mods"][0]["categorie_nom"].as_str()), (Some("apparence"), Some("Personnages et tenues")));
        let j = serde_json::to_value(&t).unwrap();
        assert!(j["categorie"].is_null(), "sans filtre : null");
        // Le 400 réel : un refus `corps_invalide`.
        let e: Value = serde_json::from_str(TOUS_INCONNUE_400).unwrap();
        assert_eq!((e["ok"].as_bool(), e["code"].as_str()), (Some(false), Some("corps_invalide")));
    }

    #[test]
    fn un_firehouse_d_avant_1_70_n_a_pas_de_categories() {
        for texte in [exemples_162::RECOMMANDES_4415, exemples_162::TOUS_LECTURE1] {
            let l = lu(texte);
            assert_eq!((l.categories.as_ref(), l.categorie.as_ref()), (None, None));
            assert!(l.mods.iter().all(|m| m.categorie.is_none() && m.categorie_nom.is_none()));
            let j = serde_json::to_value(&l).unwrap();
            assert!(j["categories"].is_null() && j["categorie"].is_null());
        }
    }

    #[tokio::test]
    async fn une_categorie_hors_de_la_liste_fermee_ne_part_jamais() {
        let s = MockServer::start();
        let tout = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods");
            t.status(200).body(TOUS_Q_ARCHIVE);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        for faux in ["hasard", "Visuels", "visuels&tri=maj", "graphismes", "tendances"] {
            assert!(matches!(r.mods_tous("cyberpunk2077", 0, 2, &version(), Some("archive"), None, Some(faux)).await, Err(Erreur::Refus(m)) if m == FILTRE_INCONNU), "{faux}");
            for liste in LISTES {
                assert!(matches!(r.mods_liste("cyberpunk2077", liste, 0, 2, Some("x"), None, Some(faux)).await, Err(Erreur::Refus(m)) if m == FILTRE_INCONNU), "{liste} {faux}");
            }
        }
        tout.assert_hits(0);
        assert!(g.lock().unwrap().relectures.is_empty(), "rien de retenu");
        assert!(CATEGORIES_MODS.iter().all(|c| categorie_du_contrat(c)) && !categorie_du_contrat("") && !categorie_du_contrat("tendances"));
    }

    #[tokio::test]
    async fn la_categorie_part_et_revient_pour_toutes_les_listes() {
        let s = MockServer::start();
        let tous = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").query_param("q", "archive").query_param("categorie", "apparence");
            t.status(200).body(TOUS_Q_ARCHIVE_APPARENCE);
        });
        let reco = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "recommandes").query_param("categorie", "visuels");
            t.status(200).body(RECOMMANDES_VISUELS);
        });
        let trad = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").query_param("categorie", "traductions");
            t.status(200).body(TOUS_TRADUCTIONS);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let l = r.mods_tous("cyberpunk2077", 0, 2, &version(), Some("archive"), None, Some("apparence")).await.unwrap();
        assert_eq!((l.total, l.categorie.as_deref(), l.mods.len()), (2229, Some("apparence"), 2));
        // Les images servies par Firehouse restent (nettoyage habituel).
        assert!(l.mods[0].image.is_some());
        let l = r.mods_liste("cyberpunk2077", "recommandes", 0, 2, None, None, Some("visuels")).await.unwrap();
        assert_eq!((l.total, l.categorie.as_deref(), l.mods.len()), (0, Some("visuels"), 0));
        // Un blanc autour de la clé est enlevé.
        let l = r.mods_tous("cyberpunk2077", 0, 2, &version(), None, None, Some(" traductions ")).await.unwrap();
        assert_eq!(l.categorie.as_deref(), Some("traductions"));
        tous.assert_hits(1);
        reco.assert_hits(1);
        trad.assert_hits(1);
    }

    /// Une page filtrée et la même page sans filtre ne se confondent jamais dans la garde des relectures (30 s).
    #[tokio::test]
    async fn la_garde_des_relectures_distingue_la_categorie() {
        let s = MockServer::start();
        let sans = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").matches(sans_categorie);
            t.status(200).body(TOUS_Q_ARCHIVE);
        });
        let avec = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").query_param("categorie", "apparence");
            t.status(200).body(TOUS_Q_ARCHIVE_APPARENCE);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        // Des vérifications en cours dans les deux (2 et 1) : chacune retenue sous sa propre clé.
        r.mods_tous("cyberpunk2077", 0, 2, &version(), Some("archive"), None, None).await.unwrap();
        r.mods_tous("cyberpunk2077", 0, 2, &version(), Some("archive"), None, Some("apparence")).await.unwrap();
        sans.assert_hits(1);
        avec.assert_hits(1);
        {
            let g = g.lock().unwrap();
            assert_eq!(g.relectures.len(), 2);
            assert_eq!(g.relectures.keys().filter(|k| k.contains("categorie=apparence")).count(), 1);
        }
        // Relues trop tôt : chacune refusée sur place, rien ne part.
        for categorie in [None, Some("apparence")] {
            assert!(matches!(r.mods_tous("cyberpunk2077", 0, 2, &version(), Some("archive"), None, categorie).await, Err(Erreur::Refus(m)) if m == RELECTURE_TROP_TOT));
        }
        sans.assert_hits(1);
        avec.assert_hits(1);
    }

    #[tokio::test]
    async fn tendances_est_une_liste_jamais_un_tri() {
        let s = MockServer::start();
        let tendances = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tendances").matches(sans_categorie);
            t.status(200).body(TENDANCES);
        });
        let tri = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("tri", "tendances");
            t.status(200).body(TENDANCES);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let l = r.mods_liste("cyberpunk2077", "tendances", 0, 10, None, None, None).await.unwrap();
        assert_eq!((l.liste.as_deref(), l.total, l.mods.len()), (Some("tendances"), 10, 2));
        assert_eq!(l.mods[0].categorie.as_deref(), Some("outils"));
        for liste in ["populaires", "recommandes", "essentiels"] {
            assert!(matches!(r.mods_liste("cyberpunk2077", liste, 0, 2, None, Some("tendances"), None).await, Err(Erreur::Refus(m)) if m.contains("tri")), "{liste}");
        }
        assert!(r.mods_tous("cyberpunk2077", 0, 2, &version(), None, Some("tendances"), None).await.is_err());
        tendances.assert_hits(1);
        tri.assert_hits(0);
    }

    /// Le 400 `corps_invalide` RÉEL : « Ce filtre n'est pas connu de Firehouse. », une seule requête, garde intacte ;
    /// un autre 400 garde la phrase de toujours.
    #[tokio::test]
    async fn le_400_corps_invalide_dit_que_le_filtre_n_est_pas_connu() {
        let s = MockServer::start();
        let refus = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("categorie", "triche");
            t.status(400).header("content-type", "application/json").body(TOUS_INCONNUE_400);
        });
        let autre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("categorie", "audio");
            t.status(400).json_body(json!({"ok": false, "code": "jeu_inconnu", "detail": "x"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let e = r.mods_tous("cyberpunk2077", 0, 2, &version(), None, None, Some("triche")).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == FILTRE_INCONNU), "{e:?}");
        refus.assert_hits(1);
        let e = r.mods_liste("cyberpunk2077", "recommandes", 0, 2, None, None, Some("triche")).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == FILTRE_INCONNU), "{e:?}");
        refus.assert_hits(2);
        let e = r.mods_liste("cyberpunk2077", "populaires", 0, 2, None, None, Some("audio")).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.starts_with("Firehouse refuse cette demande")), "{e:?}");
        autre.assert_hits(1);
        // Revue du contrat (15/12) : un `corps_invalide` SANS catégorie envoyée n'est pas « un filtre inconnu ».
        let sans = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "essentiels");
            t.status(400).json_body(json!({"ok": false, "code": "corps_invalide", "detail": "count vaut 1 à 50"}));
        });
        let e = r.mods_liste("cyberpunk2077", "essentiels", 0, 2, None, None, None).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m != FILTRE_INCONNU), "{e:?}");
        sans.assert_hits(1);
        let g = g.lock().unwrap();
        assert!(g.quota.is_none() && g.dernier_504.is_none() && g.questions_504.is_empty() && g.relectures.is_empty());
    }

    #[tokio::test]
    async fn un_firehouse_d_avant_1_70_ignore_le_filtre_sans_erreur() {
        let s = MockServer::start();
        let ancien = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "recommandes").query_param("categorie", "visuels");
            t.status(200).body(exemples_162::RECOMMANDES_4415);
        });
        // Une réponse filtrée sur une AUTRE catégorie que celle demandée : illisible.
        let melange = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mods").query_param("liste", "tous").query_param("categorie", "correctifs");
            t.status(200).body(TOUS_Q_ARCHIVE_APPARENCE);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let l = r.mods_liste("cyberpunk2077", "recommandes", 0, 2, None, None, Some("visuels")).await.unwrap();
        assert_eq!((l.categories.as_ref(), l.categorie.as_ref()), (None, None), "le filtre n'a pas été appliqué : l'interface le voit");
        assert!(!l.mods.is_empty());
        assert!(matches!(r.mods_tous("cyberpunk2077", 0, 2, &version(), None, None, Some("correctifs")).await, Err(Erreur::Serveur(_))));
        ancien.assert_hits(1);
        melange.assert_hits(1);
    }
}

#[cfg(test)]
mod tests_175 {
    //! ZR1-f2 (contrat 1.75) : ETag et 304 des listes de mods, du savoir, des packs et du registre des outils. Les corps
    //! sont des exemples réels déjà relevés (`fixtures/`) ; l'ETag a la forme du contrat (`"<24 hex>"`).
    use super::exemples_170_categories::RECOMMANDES;
    use super::*;
    use httpmock::prelude::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const T0: u64 = 1_795_618_800;
    fn horloge() -> u64 {
        T0
    }
    const ETAG: &str = "\"0123456789abcdef01234567\"";
    const AUTRE: &str = "\"fedcba9876543210fedcba98\"";
    const ROUTE_RECO: &str = "/api/jeux/v1/nexus/cyberpunk2077/mods";

    fn sans_inm(r: &HttpMockRequest) -> bool {
        !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("if-none-match")))
    }

    fn reponse(statut: u16, etag: EtagRecu) -> ReponseRelais {
        ReponseRelais { statut, octets: b"{}".to_vec(), reessayer_apres: None, etag }
    }

    fn brute(etag: Option<&str>, present: bool) -> crate::firehouse::Brute {
        crate::firehouse::Brute {
            statut: 200,
            recu: None,
            complet: false,
            sha256: None,
            modifie: None,
            taille: None,
            version_jeu: None,
            code: None,
            reessayer_apres: None,
            type_contenu: None,
            etag: etag.map(String::from),
            etag_present: present,
            octets: vec![],
        }
    }

    #[test]
    fn un_etag_fait_au_plus_200_caracteres_visibles() {
        assert!(etag_valable(ETAG));
        assert!(etag_valable("W/\"abc\""));
        assert!(etag_valable(&"a".repeat(ETAG_MAX)), "200 caractères : permis");
        assert!(!etag_valable(&"a".repeat(ETAG_MAX + 1)), "201 caractères : ignoré");
        assert!(!etag_valable(""));
        for e in ["\"a\tb\"", "\"a\nb\"", "\"a\u{7f}\"", "\"a b\"", "\"é\""] {
            assert!(!etag_valable(e), "{e:?}");
        }
    }

    #[test]
    fn un_etag_faible_vaut_le_fort() {
        assert!(meme_etag(ETAG, ETAG));
        assert!(meme_etag(&format!("W/{ETAG}"), ETAG));
        assert!(meme_etag(ETAG, &format!("W/{ETAG}")));
        assert!(!meme_etag(ETAG, AUTRE));
        assert!(!meme_etag(ETAG, "0123456789abcdef01234567"), "comparés à la lettre, guillemets compris");
    }

    #[test]
    fn l_etag_recu_est_juge() {
        assert_eq!(EtagRecu::de(&brute(Some(ETAG), true)), EtagRecu::Valable(ETAG.into()));
        assert_eq!(EtagRecu::de(&brute(None, false)), EtagRecu::Absent);
        // Présent mais écarté par le canal (vide, plus de 200 octets, illisible), ou pas valable ici.
        assert_eq!(EtagRecu::de(&brute(None, true)), EtagRecu::Ecarte);
        assert_eq!(EtagRecu::de(&brute(Some("\"a\tb\""), true)), EtagRecu::Ecarte);
        assert_eq!(EtagRecu::Ecarte.a_ranger(), None);
        assert_eq!(EtagRecu::Valable(ETAG.into()).a_ranger().as_deref(), Some(ETAG));
    }

    #[test]
    fn un_304_n_est_accepte_qu_avec_un_etag_range_identique() {
        assert!(!accepter_304(Some(ETAG), &EtagRecu::Absent), "règle stricte : un 304 sans ETag est refusé");
        assert!(accepter_304(Some(ETAG), &EtagRecu::Valable(ETAG.into())));
        assert!(accepter_304(Some(ETAG), &EtagRecu::Valable(format!("W/{ETAG}"))));
        assert!(!accepter_304(Some(ETAG), &EtagRecu::Valable(AUTRE.into())), "un autre ETag");
        assert!(!accepter_304(Some(ETAG), &EtagRecu::Ecarte), "un ETag écarté");
        assert!(!accepter_304(None, &EtagRecu::Absent), "aucun ETag rangé");
        assert!(!accepter_304(None, &EtagRecu::Valable(ETAG.into())));
    }

    /// Le cœur, sur des réponses écrites d'avance : ce qui part (`If-None-Match` ou non), combien de fois, ce qui revient.
    async fn derouler(si: Option<&str>, reponses: Vec<ReponseRelais>) -> (Resultat<Option<ReponseRelais>>, Vec<Option<String>>) {
        let envoyes = std::sync::Mutex::new(Vec::new());
        let n = AtomicUsize::new(0);
        let r = revalider(si, |si| {
            envoyes.lock().unwrap().push(si);
            let i = n.fetch_add(1, Ordering::SeqCst);
            let rep = reponses.get(i).cloned();
            async move { rep.ok_or_else(|| Erreur::Serveur("question en trop".into())) }
        })
        .await;
        (r, envoyes.into_inner().unwrap())
    }

    #[tokio::test]
    async fn revalider_suit_la_regle_du_contrat() {
        // 200 : pris tel quel, l'ETag rangé est parti.
        let (r, e) = derouler(Some(ETAG), vec![reponse(200, EtagRecu::Valable(AUTRE.into()))]).await;
        assert_eq!((r.unwrap().unwrap().statut, e), (200, vec![Some(ETAG.to_string())]));
        // 304 au même ETag : accepté, une seule question.
        let (r, e) = derouler(Some(ETAG), vec![reponse(304, EtagRecu::Valable(ETAG.into()))]).await;
        assert_eq!((r.unwrap(), e.len()), (None, 1));
        // 304 SANS ETag alors qu'un ETag rangé est parti : refusé (règle stricte), relu une fois sans If-None-Match.
        let (r, e) = derouler(Some(ETAG), vec![reponse(304, EtagRecu::Absent), reponse(200, EtagRecu::Absent)]).await;
        assert_eq!((r.unwrap().unwrap().statut, e), (200, vec![Some(ETAG.to_string()), None]));
        // 304 sans ETag rangé : refusé, relu UNE fois sans If-None-Match.
        let (r, e) = derouler(None, vec![reponse(304, EtagRecu::Absent), reponse(200, EtagRecu::Absent)]).await;
        assert_eq!((r.unwrap().unwrap().statut, e), (200, vec![None, None]));
        // 304 avec un autre ETag : relu sans If-None-Match.
        let (r, e) = derouler(Some(ETAG), vec![reponse(304, EtagRecu::Valable(AUTRE.into())), reponse(200, EtagRecu::Valable(AUTRE.into()))]).await;
        assert_eq!((r.unwrap().unwrap().statut, e), (200, vec![Some(ETAG.to_string()), None]));
        // 304 avec un ETag écarté : relu aussi.
        let (r, e) = derouler(Some(ETAG), vec![reponse(304, EtagRecu::Ecarte), reponse(200, EtagRecu::Absent)]).await;
        assert_eq!((r.unwrap().unwrap().statut, e.len()), (200, 2));
        // Deux 304 de suite : une réponse illisible, jamais une troisième question.
        let (r, e) = derouler(None, vec![reponse(304, EtagRecu::Absent), reponse(304, EtagRecu::Absent), reponse(200, EtagRecu::Absent)]).await;
        assert!(matches!(r, Err(Erreur::Serveur(m)) if m == REPONSE_ILLISIBLE));
        assert_eq!(e.len(), 2);
        // Un ETag rangé trop long (ou avec un caractère de contrôle) ne part jamais.
        let long = format!("\"{}\"", "a".repeat(ETAG_MAX));
        let (_, e) = derouler(Some(&long), vec![reponse(200, EtagRecu::Absent)]).await;
        assert_eq!(e, vec![None]);
        let (_, e) = derouler(Some("\"a\u{1}b\""), vec![reponse(200, EtagRecu::Absent)]).await;
        assert_eq!(e, vec![None]);
    }

    fn page_gardee() -> ListeTous {
        let mut l: ListeTous = serde_json::from_str(RECOMMANDES).unwrap();
        l.total = 4242;
        l
    }

    /// 200 avec ETag : rangé ; 304 au même ETag : la page gardée, telle quelle ; un ETag faible vaut le fort.
    #[tokio::test]
    async fn la_premiere_page_des_mods_se_revalide_par_son_etag() {
        let s = MockServer::start();
        let entiere = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).query_param("liste", "recommandes").matches(sans_inm);
            t.status(200).header("ETag", ETAG).header("Cache-Control", "private, no-cache").body(RECOMMANDES);
        });
        let inchangee = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).query_param("liste", "recommandes").header("if-none-match", ETAG);
            t.status(304).header("ETag", format!("W/{ETAG}"));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let lu = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, None).await.unwrap();
        assert_eq!((lu.etag.as_deref(), lu.inchangee), (Some(ETAG), false));
        assert!(!lu.valeur.mods.is_empty());
        let gardee = page_gardee();
        let lu = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((ETAG, &gardee))).await.unwrap();
        assert_eq!(lu, Revalidee { valeur: gardee.clone(), etag: Some(ETAG.into()), inchangee: true });
        entiere.assert_hits(1);
        inchangee.assert_hits(1);
        // La lecture sans revalidation (celle d'aujourd'hui) n'envoie jamais If-None-Match.
        r.mods_liste("cyberpunk2077", "recommandes", 0, 25, None, None, None).await.unwrap();
        entiere.assert_hits(2);
    }

    /// Un 304 à un AUTRE ETag : la page gardée n'est pas prise ; relue une fois en entier, avec le nouvel ETag.
    #[tokio::test]
    async fn un_304_a_un_autre_etag_fait_relire_la_page() {
        let s = MockServer::start();
        let entiere = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).matches(sans_inm);
            t.status(200).header("ETag", AUTRE).body(RECOMMANDES);
        });
        let autre = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).header("if-none-match", ETAG);
            t.status(304).header("ETag", AUTRE);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let gardee = page_gardee();
        let lu = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((ETAG, &gardee))).await.unwrap();
        assert!(!lu.inchangee && lu.valeur != gardee);
        assert_eq!(lu.etag.as_deref(), Some(AUTRE));
        autre.assert_hits(1);
        entiere.assert_hits(1);
    }

    /// Un 304 sans ETag rangé (aucun If-None-Match parti) : refusé, relu une fois, puis illisible — jamais en boucle.
    #[tokio::test]
    async fn un_304_sans_etag_range_est_refuse_et_relu_une_seule_fois() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).matches(sans_inm);
            t.status(304).header("ETag", ETAG);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let e = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, None).await.unwrap_err();
        assert!(matches!(e, Erreur::Serveur(ref x) if x == REPONSE_ILLISIBLE), "{e:?}");
        m.assert_hits(2);
    }

    /// Un ETag de plus de 200 caractères : ni rendu à ranger, ni renvoyé.
    #[tokio::test]
    async fn un_etag_trop_long_n_est_ni_range_ni_renvoye() {
        let long = format!("\"{}\"", "a".repeat(ETAG_MAX));
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).matches(sans_inm);
            t.status(200).header("ETag", long.clone()).body(RECOMMANDES);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let lu = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, None).await.unwrap();
        assert_eq!(lu.etag, None);
        let gardee = page_gardee();
        let lu = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((&long, &gardee))).await.unwrap();
        assert!(!lu.inchangee);
        m.assert_hits(2);
        // Un 304 qui porte un ETag trop long (écarté par le canal) n'est jamais pris pour « inchangé » : relu.
        let s2 = MockServer::start();
        let entiere = s2.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).matches(sans_inm);
            t.status(200).body(RECOMMANDES);
        });
        let ecarte = s2.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).header("if-none-match", ETAG);
            t.status(304).header("ETag", format!("\"{}\"", "c".repeat(ETAG_MAX + 50)));
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let lu = Relais::avec(&c2, &g, horloge).mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((ETAG, &gardee))).await.unwrap();
        assert!(!lu.inchangee && lu.etag.is_none());
        assert_eq!((ecarte.hits(), entiere.hits()), (1, 1));
    }

    /// « Tous » : la page gardée revalidée garde la règle des relectures (vérifications en cours) et n'est pas renettoyée.
    #[tokio::test]
    async fn la_page_tous_se_revalide_aussi() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).query_param("liste", "tous").header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let v = VersionJeu { boutique: None, affichee: None, exe: Some("2.31".into()) };
        let mut gardee = page_gardee();
        gardee.verifications_en_cours = 2;
        let lu = r.mods_tous_si("cyberpunk2077", 0, 25, &v, None, None, None, Some((ETAG, &gardee))).await.unwrap();
        assert_eq!(lu.valeur, gardee);
        assert!(lu.inchangee);
        m.assert_hits(1);
        // Des vérifications en cours dans la page gardée : la même page relue tout de suite est refusée sur place.
        assert!(matches!(r.mods_tous_si("cyberpunk2077", 0, 25, &v, None, None, None, Some((ETAG, &gardee))).await, Err(Erreur::Refus(x)) if x == RELECTURE_TROP_TOT));
        m.assert_hits(1);
    }

    /// Le savoir : 304 au même ETag → le savoir gardé ; la lecture de la pose (`savoir`) n'envoie jamais If-None-Match.
    #[tokio::test]
    async fn le_savoir_se_revalide_seulement_quand_on_le_demande() {
        let s = MockServer::start();
        let entier = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").matches(sans_inm);
            t.status(200).header("ETag", ETAG).body(super::exemples_162::SAVOIR_XCOM2);
        });
        let inchange = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let lu = r.savoir_si("xcom2", None, None).await.unwrap();
        assert_eq!((lu.etag.as_deref(), lu.inchangee), (Some(ETAG), false));
        let mut garde = lu.valeur.clone();
        garde.etat = "marque du savoir gardé".into();
        let lu = r.savoir_si("xcom2", None, Some((ETAG, &garde))).await.unwrap();
        assert_eq!((lu.valeur.etat.as_str(), lu.inchangee), ("marque du savoir gardé", true));
        r.savoir("xcom2", None).await.unwrap();
        entier.assert_hits(2);
        inchange.assert_hits(1);
    }

    /// Un 304 sans ETag, alors qu'un ETag rangé est parti : refusé, la page relue en entier une fois.
    #[tokio::test]
    async fn un_304_sans_etag_apres_if_none_match_fait_relire() {
        let s = MockServer::start();
        let nu = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).header("if-none-match", ETAG);
            t.status(304);
        });
        let entiere = s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).matches(sans_inm);
            t.status(200).header("ETag", ETAG).body(RECOMMANDES);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let gardee = page_gardee();
        let lu = Relais::avec(&c, &g, horloge).mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((ETAG, &gardee))).await.unwrap();
        assert!(!lu.inchangee && lu.valeur != gardee);
        assert_eq!((nu.hits(), entiere.hits()), (1, 1));
    }

    /// Sur un 304, la page gardée repasse les MÊMES contrôles qu'une page reçue : le jeu, la catégorie, le nettoyage des
    /// images (une image qui n'est pas servie par Firehouse pour ce mod est retirée).
    #[tokio::test]
    async fn un_304_recontrole_la_page_gardee() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(ROUTE_RECO).header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let mut autre_jeu = page_gardee();
        autre_jeu.jeu = Some("skyrimspecialedition".into());
        assert!(matches!(r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((ETAG, &autre_jeu))).await, Err(Erreur::Serveur(m)) if m == AUTRE_JEU));
        let mut autre_categorie = page_gardee();
        autre_categorie.categorie = Some("audio".into());
        assert!(matches!(r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, Some("visuels"), Some((ETAG, &autre_categorie))).await, Err(Erreur::Serveur(m)) if m == REPONSE_ILLISIBLE));
        let mut image = page_gardee();
        image.mods[0].image = Some("https://cdn.exemple/image.webp".into());
        image.mods[0].image_empreinte = Some("0123456789abcdef01234567".into());
        let lu = r.mods_liste_si("cyberpunk2077", "recommandes", 0, 25, None, None, None, Some((ETAG, &image))).await.unwrap();
        assert!(lu.inchangee);
        assert_eq!((lu.valeur.mods[0].image.as_deref(), lu.valeur.mods[0].image_empreinte.as_deref()), (None, None));
    }

    /// Le savoir : un 304 refusé (sans ETag) fait relire ; un savoir gardé pour un autre jeu est refusé au 304.
    #[tokio::test]
    async fn le_savoir_recontrole_et_refuse_un_304_sans_etag() {
        let s = MockServer::start();
        let nu = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").header("if-none-match", ETAG);
            t.status(304);
        });
        let entier = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").matches(sans_inm);
            t.status(200).body(super::exemples_162::SAVOIR_XCOM2);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let garde = SavoirNexus { jeu: Some("xcom2".into()), etat: "marque du savoir gardé".into(), ..Default::default() };
        let lu = r.savoir_si("xcom2", None, Some((ETAG, &garde))).await.unwrap();
        assert!(!lu.inchangee && lu.valeur.etat != "marque du savoir gardé");
        assert_eq!(lu.etag, None);
        assert_eq!((nu.hits(), entier.hits()), (1, 1));
        let s2 = MockServer::start();
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let autre = SavoirNexus { jeu: Some("skyrimspecialedition".into()), ..Default::default() };
        assert!(matches!(Relais::avec(&c2, &g, horloge).savoir_si("xcom2", None, Some((ETAG, &autre))).await, Err(Erreur::Serveur(m)) if m == AUTRE_JEU));
    }

    /// Le `Debug` d'une réponse ou d'une valeur revalidée ne montre jamais l'ETag (rien de lui ne finit au journal).
    #[test]
    fn le_debug_masque_l_etag() {
        let r = reponse(200, EtagRecu::Valable(ETAG.into()));
        let v = Revalidee { valeur: 1, etag: Some(ETAG.into()), inchangee: false };
        for d in [format!("{r:?}"), format!("{v:?}")] {
            assert!(!d.contains("0123456789abcdef") && d.contains("masqué"), "{d}");
        }
    }

    /// `outils()` suit la même règle : un 304 à un autre ETag n'est plus pris pour « inchangé », un 304 sans ETag parti
    /// non plus ; un ETag reçu trop long n'est pas rendu.
    #[tokio::test]
    async fn le_registre_des_outils_suit_la_meme_regle() {
        let s = MockServer::start();
        let entier = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").matches(sans_inm);
            t.status(200).header("ETag", AUTRE).body(super::exemples_163::REGISTRE_D1);
        });
        let autre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").header("if-none-match", ETAG);
            t.status(304).header("ETag", AUTRE);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        assert!(matches!(r.outils(Some(ETAG)).await.unwrap(), ReponseOutils::Nouveau(_, Some(ref e)) if e == AUTRE));
        autre.assert_hits(1);
        entier.assert_hits(1);
        // Le même 304, cette fois au bon ETag : accepté.
        let s2 = MockServer::start();
        let bon = s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").header("if-none-match", AUTRE);
            t.status(304).header("ETag", AUTRE);
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        assert_eq!(Relais::avec(&c2, &g, horloge).outils(Some(AUTRE)).await.unwrap(), ReponseOutils::Inchange);
        bon.assert_hits(1);
        // Un 304 alors qu'aucun ETag n'est parti : relu une fois, puis illisible.
        let s3 = MockServer::start();
        let nu = s3.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils");
            t.status(304);
        });
        let c3 = Client::nouveau(&s3.base_url(), "j").unwrap();
        assert!(Relais::avec(&c3, &g, horloge).outils(None).await.is_err());
        nu.assert_hits(2);
        // Un ETag reçu trop long : le registre est pris, l'ETag n'est pas rendu.
        let s4 = MockServer::start();
        s4.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils");
            t.status(200).header("ETag", format!("\"{}\"", "b".repeat(ETAG_MAX))).body(super::exemples_163::REGISTRE_D1);
        });
        let c4 = Client::nouveau(&s4.base_url(), "j").unwrap();
        assert!(matches!(Relais::avec(&c4, &g, horloge).outils(None).await.unwrap(), ReponseOutils::Nouveau(_, None)));
    }
}

/// Contrat 1.79 (partie A) : `jeux_nexus` recontrôlé à la lecture, sur les exemples RÉELS du contrat (fiche 31851,
/// Kingdom Hearts HD 1.5+2.5 ReMIX ; jeu 151930, Batman: Arkham Knight) et sur chaque écart possible.
#[cfg(test)]
mod tests_179 {
    use super::*;

    const KH: &str = include_str!("../fixtures/nexus179/jeux-nexus-kh-31851.json");
    const ARKHAM: &str = include_str!("../fixtures/nexus179/jeux-nexus-arkham-knight-151930.json");

    fn controle(v: Value) -> JeuxNexusControles {
        controler_jeux_nexus(Some(&v))
    }

    fn entree(domaine: &str, principal: bool) -> Value {
        json!({"domaine": domaine, "sous_titre_fr": "", "exe": null, "principal": principal, "etat": "pret"})
    }

    #[test]
    fn jeux_nexus_la_collection_reelle_de_kingdom_hearts_passe_telle_quelle() {
        let v: Value = serde_json::from_str(KH).unwrap();
        let c = controle(v["jeux_nexus"].clone());
        assert!(!c.contrat_non_tenu && c.multiple());
        let d: Vec<&str> = c.entrees.iter().map(|e| e.domaine.as_str()).collect();
        assert_eq!(d, ["kingdomhearts2finalmix", "kingdomheartsfinalmix", "kingdomheartsrechainofmemories", "kingdomheartsbirthbysleepfinalmix"]);
        assert_eq!(c.principal().map(|e| e.domaine.as_str()), Some("kingdomhearts2finalmix"));
        assert_eq!(c.entrees[2].sous_titre_fr, "Kingdom Hearts Re:Chain of Memories");
        assert_eq!(c.entrees[2].exe, Some(ExeCollection { racine: "jeu".into(), chemin: "KINGDOM HEARTS Re_Chain of Memories.exe".into() }));
        assert!(c.entrees.iter().all(|e| e.etat == "pret"));
        assert!(c.contient("kingdomheartsfinalmix") && !c.contient("kingdomhearts3"));
    }

    #[test]
    fn jeux_nexus_un_jeu_simple_reel_n_est_pas_une_collection() {
        let v: Value = serde_json::from_str(ARKHAM).unwrap();
        let c = controle(v["jeux_nexus"].clone());
        assert!(!c.contrat_non_tenu && !c.multiple());
        assert_eq!(c.entrees, vec![EntreeCollection { domaine: "batmanarkhamknight".into(), sous_titre_fr: String::new(), exe: None, principal: true, etat: "pret".into() }]);
        // Absent ou `null` : rien, sans écart (un Firehouse d'avant 1.79) ; autre chose qu'une liste : rien, écart dit.
        assert_eq!(controler_jeux_nexus(None), JeuxNexusControles::default());
        assert_eq!(controle(Value::Null), JeuxNexusControles::default());
        assert!(controle(json!({"domaine": "x"})).contrat_non_tenu);
    }

    #[test]
    fn jeux_nexus_au_plus_douze_entrees_la_premiere_d_un_domaine_gardee() {
        let mut l: Vec<Value> = (0..14).map(|i| entree(&format!("jeu{i}"), i == 0)).collect();
        l.insert(3, json!({"domaine": "jeu1", "sous_titre_fr": "Doublon", "exe": null, "principal": false, "etat": "pret"}));
        let c = controle(Value::Array(l));
        assert!(c.contrat_non_tenu);
        assert_eq!(c.entrees.len(), PLAFOND_JEUX_NEXUS);
        assert_eq!(c.entrees.iter().filter(|e| e.domaine == "jeu1").count(), 1);
        assert_eq!(c.entrees[1].sous_titre_fr, "", "le premier jeu1 gardé, pas le doublon");
        // Un domaine qui n'est pas `[a-z0-9]` : l'entrée est écartée.
        let c = controle(json!([entree("bon", true), entree("Mauvais-Domaine", false), {"sous_titre_fr": "sans domaine"}]));
        assert!(c.contrat_non_tenu);
        assert_eq!(c.entrees.len(), 1);
    }

    #[test]
    fn jeux_nexus_le_sous_titre_est_un_texte_simple_de_80_caracteres_au_plus() {
        let st = |t: Value| {
            let c = controle(json!([{"domaine": "a", "sous_titre_fr": t, "exe": null, "principal": true, "etat": "pret"}]));
            (c.entrees[0].sous_titre_fr.clone(), c.contrat_non_tenu)
        };
        assert_eq!(st(json!("  Kingdom Hearts II  ")), ("Kingdom Hearts II".into(), false));
        assert_eq!(st(json!("é".repeat(80))), ("é".repeat(80), false), "80 caractères (pas octets) : gardé");
        assert_eq!(st(json!("é".repeat(81))), (String::new(), true));
        assert_eq!(st(json!("<b>KH</b>")), (String::new(), true));
        assert_eq!(st(json!("KH\u{0007}2")), (String::new(), true));
        assert_eq!(st(json!("KH\nII")), (String::new(), true));
        assert_eq!(st(json!(12)), (String::new(), true));
        assert_eq!(st(Value::Null), (String::new(), false));
    }

    #[test]
    fn jeux_nexus_un_programme_douteux_devient_null_mais_l_entree_reste() {
        let exe = |x: Value| {
            let c = controle(json!([{"domaine": "a", "sous_titre_fr": "", "exe": x, "principal": true, "etat": "pret"}]));
            assert_eq!(c.entrees.len(), 1, "l'entrée reste");
            (c.entrees[0].exe.clone(), c.contrat_non_tenu)
        };
        assert_eq!(exe(json!({"racine": "jeu", "chemin": "bin/KH.EXE"})), (Some(ExeCollection { racine: "jeu".into(), chemin: "bin/KH.EXE".into() }), false));
        for douteux in [
            json!({"racine": "jeu", "chemin": "../hors.exe"}),
            json!({"racine": "jeu", "chemin": "C:/Windows/x.exe"}),
            json!({"racine": "jeu", "chemin": "/racine.exe"}),
            json!({"racine": "jeu", "chemin": "bin//x.exe"}),
            json!({"racine": "jeu", "chemin": "x.bat"}),
            json!({"racine": "jeu", "chemin": ""}),
            json!({"racine": "documents_my_games", "chemin": "x.exe"}),
            json!({"chemin": "x.exe"}),
            json!("x.exe"),
        ] {
            assert_eq!(exe(douteux.clone()), (None, true), "{douteux}");
        }
        assert_eq!(exe(Value::Null), (None, false));
    }

    #[test]
    fn jeux_nexus_un_etat_hors_liste_vaut_en_preparation() {
        let c = controle(json!([
            {"domaine": "a", "principal": true, "etat": "pret"},
            {"domaine": "b", "principal": false, "etat": "en_constitution"},
            {"domaine": "c", "principal": false},
            {"domaine": "d", "principal": false, "etat": "attente_accord"}
        ]));
        assert!(c.contrat_non_tenu);
        let e: Vec<&str> = c.entrees.iter().map(|e| e.etat.as_str()).collect();
        assert_eq!(e, ["pret", "en_preparation", "en_preparation", "attente_accord"]);
    }

    #[test]
    fn jeux_nexus_aucun_principal_ou_plusieurs_le_premier_seul() {
        let c = controle(json!([entree("a", false), entree("b", false)]));
        assert!(c.contrat_non_tenu && c.multiple());
        assert!(c.principal().is_none(), "aucun principal : aucun programme ne sera rangé");
        let c = controle(json!([entree("a", false), entree("b", true), entree("c", true)]));
        assert!(c.contrat_non_tenu);
        assert_eq!(c.entrees.iter().filter(|e| e.principal).map(|e| e.domaine.as_str()).collect::<Vec<_>>(), ["b"]);
    }

    #[test]
    fn jeux_nexus_lu_dans_une_demande_et_un_candidat_sans_rien_refuser() {
        let d = lire_demande(
            &serde_json::to_vec(&json!({"demande_id": 7, "etat": "pret", "jeu": "kingdomhearts2finalmix", "jeux_nexus": serde_json::from_str::<Value>(KH).unwrap()["jeux_nexus"]})).unwrap(),
            Some(7),
        )
        .unwrap();
        assert_eq!(controler_jeux_nexus(d.jeux_nexus.as_ref()).entrees.len(), 4);
        // Une forme abîmée ne rend jamais la demande illisible : elle donne seulement une collection vide.
        let d = lire_demande(br#"{"demande_id": 7, "etat": "pret", "jeu": "kh", "jeux_nexus": {"x": 1}}"#, Some(7)).unwrap();
        assert!(controler_jeux_nexus(d.jeux_nexus.as_ref()).entrees.is_empty());
        let l: ReponseJeux = serde_json::from_str(r#"{"jeux": [{"domaine": "kingdomhearts2finalmix", "certitude": "haute", "jeux_nexus": [{"domaine": "kingdomhearts2finalmix", "principal": true, "etat": "pret"}, {"domaine": "kingdomheartsfinalmix", "principal": false, "etat": "pret"}]}, {"domaine": "autre", "certitude": "moyenne"}]}"#).unwrap();
        assert_eq!(controler_jeux_nexus(l.jeux[0].jeux_nexus.as_ref()).entrees.len(), 2);
        assert!(l.jeux[1].jeux_nexus.is_none(), "un jeu simple ne porte pas le champ");
    }
}

/// Contrat 1.79 partie D : les mods LOCAUX, sur les JSON RÉELS de Firehouse 4.157.0 (30/12, profil non admin) et un faux
/// serveur (jamais le vrai).
#[cfg(test)]
mod tests_179d {
    use super::*;
    use httpmock::prelude::*;

    const LOCAUX: &str = include_str!("../fixtures/nexus179/locaux-kh2fm.json");
    const LOCAL_MP: &str = include_str!("../fixtures/nexus179/local-06bc9a0f9e9c331c.json");
    const PLAN_MP: &str = include_str!("../fixtures/nexus179/plan-06bc9a0f9e9c331c.json");
    const KH2: &str = "kingdomhearts2finalmix";
    const MP: &str = "06bc9a0f9e9c331c";

    fn horloge() -> u64 {
        1_795_618_800
    }

    fn v(t: &str) -> Value {
        serde_json::from_str(t).unwrap()
    }

    fn sha_de(o: &[u8]) -> String {
        use sha2::Digest;
        format!("{:x}", sha2::Sha256::digest(o))
    }

    /// La fiche réelle de MP Cost Reduction, avec le fichier de test à la place du vrai (351 o).
    fn fiche_mp(o: &[u8]) -> Value {
        let mut f = v(LOCAL_MP);
        f["fichier"]["taille_octets"] = json!(o.len());
        f["fichier"]["sha256"] = json!(sha_de(o));
        f
    }

    #[test]
    fn la_liste_reelle_de_kh2_se_lit_telle_quelle_deux_mods_du_meme_nom_restent_deux() {
        let l = lire_locaux(&v(LOCAUX), KH2).unwrap();
        assert_eq!(l.len(), 18);
        let mp: Vec<&ModLocal> = l.iter().filter(|m| m.nom == "MP Cost Reduction").collect();
        assert_eq!(mp.len(), 2, "deux mods du même nom : deux lignes (l'identité est mod_local)");
        assert_ne!(mp[0].mod_local, mp[1].mod_local);
        let posables: Vec<&str> = l.iter().filter(|m| m.sorte_posable()).map(|m| m.nom.as_str()).collect();
        assert_eq!(posables, ["MP Cost Reduction", "Videos en Francais (STEAM)"]);
        assert!(l.iter().all(|m| m.fichier_pret() && !m.reserve()));
        // La taille en u64 : la Texture HD de KH2 dépasse 2³² octets.
        let hd = l.iter().find(|m| m.nom == "Texture HD KH2").unwrap();
        assert_eq!(hd.fichier.as_ref().unwrap().taille_octets, 5_428_061_294);
        assert!(hd.fichier.as_ref().unwrap().taille_octets > u64::from(u32::MAX));
        assert_eq!(hd.sorte, "patch_kh");
        // `remplace_par` : la proposition d'un admin, lue telle quelle (jamais suivie seule).
        let m = l.iter().find(|m| m.mod_local == MP).unwrap();
        assert_eq!(m.remplace_par, Some(RemplacePar { mod_id: 269, file_id: 1109, raison: Some("une version plus récente de ce mod chez Nexus le remplace (choisie par un administrateur)".into()) }));
        assert_eq!(lire_mod_local(&v(LOCAL_MP), KH2).as_ref(), Some(m), "la fiche seule a la forme d'un élément de la liste");
        // Pour un autre jeu : refusée.
        assert!(lire_locaux(&v(LOCAUX), "kingdomheartsfinalmix").is_err());
    }

    #[test]
    fn un_element_douteux_est_ecarte_ou_ramene_au_plus_prudent() {
        let base = || v(LOCAL_MP);
        for (cle, val) in [("mod_local", json!("06BC9A0F9E9C331C")), ("mod_local", json!("06bc9a0f9e9c331")), ("mod_local", json!("../../etc/passwd00")), ("nom", json!("")), ("nom", json!("<b>x</b>")), ("jeu", json!("autre")), ("sorte", json!("Archive"))] {
            let mut x = base();
            x[cle] = val.clone();
            assert!(lire_mod_local(&x, KH2).is_none(), "{cle} = {val}");
        }
        // En préparation, ou fichier abîmé : jamais de fichier (rien ne sera demandé).
        let mut x = base();
        x["etat"] = json!("en_preparation");
        let m = lire_mod_local(&x, KH2).unwrap();
        assert!(!m.fichier_pret() && m.fichier.is_none());
        let mut x = base();
        x["fichier"] = Value::Null;
        assert_eq!(lire_mod_local(&x, KH2).unwrap().etat, "en_preparation");
        let mut x = base();
        x["fichier"]["sha256"] = json!("abc");
        assert!(!lire_mod_local(&x, KH2).unwrap().fichier_pret());
        // Un public inconnu vaut « réservé » ; un remplace_par incomplet n'est pas pris.
        let mut x = base();
        x["public"] = json!("autre");
        x["remplace_par"] = json!({"mod_id": 269});
        let m = lire_mod_local(&x, KH2).unwrap();
        assert!(m.reserve() && m.remplace_par.is_none());
    }

    #[test]
    fn le_fichier_d_un_local_n_est_admis_qu_a_sa_propre_route() {
        let m = lire_mod_local(&v(LOCAL_MP), KH2).unwrap();
        let p = FichierPret::du_local(&m).unwrap();
        assert_eq!(p, FichierPret { route: format!("/nexus/local/{MP}/archive"), cle: format!("local-{MP}"), taille: 351, sha256: "18ca120f502872c8962725f03cd6ec8cba6a9ef8ce73162c727eed9a0c8b855e".into() });
        let avec = |url: &str| {
            let mut x = v(LOCAL_MP);
            x["fichier"]["url"] = json!(url);
            FichierPret::du_local(&lire_mod_local(&x, KH2).unwrap())
        };
        for faux in [
            "/api/jeux/v1/nexus/local/0e3bb6ad0c159c72/archive".to_string(),
            format!("/api/jeux/v1/nexus/fichier/{MP}/archive"),
            format!("https://ailleurs.example/api/jeux/v1/nexus/local/{MP}/archive"),
            format!("/api/jeux/v1/nexus/local/{MP}/archive?x=1"),
            format!("/api/jeux/v1/nexus/local/{MP}/../archive"),
        ] {
            assert!(avec(&faux).is_err(), "{faux}");
        }
        // Une sorte qui attend une version future, un fichier en préparation : refusés.
        let mut x = v(LOCAL_MP);
        x["sorte"] = json!("patch_kh");
        assert!(matches!(FichierPret::du_local(&lire_mod_local(&x, KH2).unwrap()), Err(Erreur::Refus(m)) if m == LOCAL_PLUS_TARD));
        let mut x = v(LOCAL_MP);
        x["etat"] = json!("en_preparation");
        assert!(matches!(FichierPret::du_local(&lire_mod_local(&x, KH2).unwrap()), Err(Erreur::Refus(m)) if m == LOCAL_EN_PREPARATION));
        // Au-delà de 2³² octets : la taille reste exacte (jamais tronquée).
        let mut x = v(LOCAL_MP);
        x["fichier"]["taille_octets"] = json!(5_428_061_294u64);
        assert_eq!(FichierPret::du_local(&lire_mod_local(&x, KH2).unwrap()).unwrap().taille, 5_428_061_294);
    }

    #[tokio::test]
    async fn un_identifiant_invalide_est_refuse_avant_tout_appel() {
        let s = MockServer::start();
        let tout = s.mock(|w, t| {
            w.path_contains("/api/jeux/v1/");
            t.status(200).json_body(json!({"ok": true}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let d = tempfile::tempdir().unwrap();
        for faux in ["06BC9A0F9E9C331C", "06bc9a0f9e9c331", "06bc9a0f9e9c331c0", "06bc9a0f9e9c331g", "../06bc9a0f9e9c3", ""] {
            assert!(matches!(r.mod_local(KH2, faux).await, Err(Erreur::Refus(m)) if m == MOD_LOCAL_INVALIDE), "{faux}");
            let cible = Cible::Local { mod_local: faux.into() };
            assert!(matches!(r.plan_cible(KH2, &cible, None, &[], None, &VersionJeu::default()).await, Err(Erreur::Refus(_))), "{faux}");
            assert!(matches!(r.telecharger_archive_cible(&src, KH2, &cible, None, None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await, Err(Erreur::Refus(_))), "{faux}");
            assert!(Cible::de(1, 2, Some(faux)).is_err());
        }
        tout.assert_hits(0);
        assert_eq!(Cible::de(1, 2, None).unwrap(), Cible::Nexus { mod_id: 1, file_id: 2 });
        assert_eq!(Cible::de(1, 2, Some(MP)).unwrap().journal(KH2), format!("mod local {KH2}/{MP}"));
        assert!(std::fs::read_dir(d.path()).unwrap().next().is_none(), "rien n'est écrit sur le PC");
    }

    #[tokio::test]
    async fn la_liste_un_404_rend_rien_et_le_plan_reel_inconnu_est_un_arret() {
        let s = MockServer::start();
        let liste = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/locaux"));
            t.status(200).json_body(v(LOCAUX));
        });
        let cache = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/kingdomheartsfinalmix/locaux");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        let plan = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/local/{MP}/plan")).query_param("boutique", "steam");
            t.status(200).json_body(v(PLAN_MP));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        assert_eq!(r.locaux(KH2).await.unwrap().map(|l| l.len()), Some(18));
        assert_eq!(r.locaux("kingdomheartsfinalmix").await.unwrap(), None);
        let version = VersionJeu { boutique: Some("steam".into()), affichee: Some("1.0".into()), exe: Some("1.0.0.9".into()) };
        let p = r.plan_cible(KH2, &Cible::Local { mod_local: MP.into() }, None, &[], None, &version).await.unwrap();
        // Ni version du jeu (route sans elle), ni repli « Firehouse trop ancien » : le plan tel quel.
        let ReponsePlan::Arret { etat, motif, p170, .. } = p else { panic!("{p:?}") };
        assert_eq!((etat.as_str(), motif), ("inconnu", None));
        assert_eq!(p170.touche_parties_motif.as_deref(), Some("Impossible de le dire avant d'avoir vu les fichiers du mod."));
        liste.assert_hits(1);
        cache.assert_hits(1);
        plan.assert_hits(1);
    }

    #[test]
    fn un_plan_de_local_doit_porter_le_meme_mod_local_et_jamais_un_mod_id() {
        let cible = Cible::Local { mod_local: MP.into() };
        let mut autre = v(PLAN_MP);
        autre["mod_local"] = json!("0e3bb6ad0c159c72");
        assert!(lire_plan_cible(&autre, KH2, &cible).is_err());
        let mut avec_id = v(PLAN_MP);
        avec_id["mod_id"] = json!(269);
        assert!(lire_plan_cible(&avec_id, KH2, &cible).is_err());
        // Un plan prêt sans son mod_local : refusé ; avec : lu.
        let pret = json!({"jeu": KH2, "etat": "pret", "revision_plan": "r1", "actions": []});
        assert!(lire_plan_cible(&pret, KH2, &cible).is_err());
        let mut pret_local = pret.clone();
        pret_local["mod_local"] = json!(MP);
        assert!(matches!(lire_plan_cible(&pret_local, KH2, &cible).unwrap(), ReponsePlan::Pret(p) if p.mod_local.as_deref() == Some(MP) && p.mod_id.is_none()));
        // Un plan de Nexus qui porterait un mod_local : refusé aussi.
        let mut nexus = pret.clone();
        nexus["mod_id"] = json!(269);
        nexus["file_id"] = json!(1109);
        nexus["mod_local"] = json!(MP);
        assert!(lire_plan(&nexus, KH2, 269, 1109).is_err());
    }

    #[test]
    fn une_cle_nexus_au_prefixe_des_mods_locaux_est_refusee() {
        for faux in [format!("/api/jeux/v1/nexus/fichier/local-{MP}/archive"), format!("/api/jeux/v1/nexus/fichier/LOCAL-{MP}/archive")] {
            assert_eq!(route_archive(&faux), None, "{faux}");
        }
        assert!(route_archive("/api/jeux/v1/nexus/fichier/localisation-12-1/archive").is_some(), "seul le préfixe exact `local-`");
    }

    #[tokio::test]
    async fn un_public_relu_autre_que_celui_de_l_accord_refuse_sans_rien_telecharger() {
        let o = b"PK\x03\x04 MP Cost Reduction, archive de test".to_vec();
        let s = MockServer::start();
        let mut f = fiche_mp(&o);
        f["public"] = json!("reserve");
        let fiche = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/local/{MP}"));
            t.status(200).json_body(f.clone());
        });
        let jamais = s.mock(|w, t| {
            w.path_contains("/archive");
            t.status(200).header("ETag", format!("\"{}\"", sha_de(&o))).header("X-Sha256", sha_de(&o)).header("X-Complet", "1").body(o.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let d = tempfile::tempdir().unwrap();
        let e = Relais::avec(&c, &g, horloge).telecharger_archive_cible(&src, KH2, &Cible::Local { mod_local: MP.into() }, Some("tous"), None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Conflit(m) if m == LOCAL_PUBLIC_CHANGE), "{e:?}");
        fiche.assert_hits(1);
        jamais.assert_hits(0);
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0, "rien d'écrit");
        // Le même public des deux côtés : reçu.
        let a = Relais::avec(&c, &g, horloge).telecharger_archive_cible(&src, KH2, &Cible::Local { mod_local: MP.into() }, Some("reserve"), None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await;
        assert_eq!(std::fs::read(&a.unwrap().chemin).unwrap(), o);
        jamais.assert_hits(1);
    }

    /// Essai KH de Seb (30/12, 0.292.0) : un script (`script_lua`) ou un patch (`patch_kh`) ouvert passait l'accord,
    /// puis son téléchargement refusait toute sorte autre qu'`archive` (« prochaine version »). La voie KH demande la
    /// sorte ATTENDUE : reçue si la fiche relue porte exactement cette sorte ; une autre sorte relue, ou une sorte
    /// inconnue : refus, l'archive jamais demandée.
    #[tokio::test]
    async fn la_voie_kh_telecharge_un_script_ou_un_patch_de_la_sorte_attendue_seulement() {
        let o = b"-- 100% Drop Rate, script de test".to_vec();
        for sorte in ["script_lua", "patch_kh"] {
            let s = MockServer::start();
            let mut f = fiche_mp(&o);
            f["sorte"] = json!(sorte);
            let fiche = s.mock(|w, t| {
                w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/local/{MP}"));
                t.status(200).json_body(f.clone());
            });
            let archive = s.mock(|w, t| {
                w.method(GET).path(format!("/api/jeux/v1/nexus/local/{MP}/archive"));
                t.status(200).header("ETag", format!("\"{}\"", sha_de(&o))).header("X-Sha256", sha_de(&o)).header("X-Complet", "1").body(o.clone());
            });
            let c = Client::nouveau(&s.base_url(), "j").unwrap();
            let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
            let g = Mutex::new(Garde::default());
            let r = Relais::avec(&c, &g, horloge);
            let cible = Cible::Local { mod_local: MP.into() };
            let rien = |_: &'static str, _: u64, _: u64| {};
            // La voie ordinaire (archive) refuse toujours une sorte KH.
            let d = tempfile::tempdir().unwrap();
            let e = r.telecharger_archive_cible(&src, KH2, &cible, Some("tous"), None, d.path(), &AtomicBool::new(false), &rien).await.unwrap_err();
            assert!(matches!(&e, Erreur::Refus(m) if m == LOCAL_PLUS_TARD), "{sorte} : {e:?}");
            // Une autre sorte attendue que celle relue, ou une sorte hors liste : refus.
            let autre = if sorte == "patch_kh" { "script_lua" } else { "patch_kh" };
            for attendue in [autre, "outil", ""] {
                let e = r.telecharger_archive_de_sorte(&src, KH2, &cible, attendue, Some("tous"), None, d.path(), &AtomicBool::new(false), &rien).await.unwrap_err();
                assert!(matches!(&e, Erreur::Refus(m) if m == LOCAL_PLUS_TARD), "{sorte}/{attendue} : {e:?}");
            }
            archive.assert_hits(0);
            assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0, "rien d'écrit");
            // La sorte attendue : reçue, vérifiée.
            let a = r.telecharger_archive_de_sorte(&src, KH2, &cible, sorte, Some("tous"), None, d.path(), &AtomicBool::new(false), &rien).await.unwrap();
            assert_eq!(std::fs::read(&a.chemin).unwrap(), o, "{sorte}");
            assert_eq!((a.taille, a.sha256.clone()), (o.len() as u64, sha_de(&o)));
            archive.assert_hits(1);
            fiche.assert_hits(5);
        }
    }

    #[tokio::test]
    async fn l_archive_d_un_local_se_telecharge_verifiee_et_un_409_relit_la_fiche_une_fois() {
        let o = b"PK\x03\x04 MP Cost Reduction, archive de test".to_vec();
        let s = MockServer::start();
        let fiche = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/local/{MP}"));
            t.status(200).json_body(fiche_mp(&o));
        });
        let change = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/local/{MP}/archive")).matches(|r| r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("range"))));
            t.status(409).json_body(json!({"ok": false, "code": "archive_changee"}));
        });
        let entier = s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/local/{MP}/archive")).matches(|r| !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("range"))));
            t.status(200).header("ETag", format!("\"{}\"", sha_de(&o))).header("X-Sha256", sha_de(&o)).header("X-Complet", "1").body(o.clone());
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(Client::nouveau(&s.base_url(), "j").unwrap());
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, horloge);
        let d = tempfile::tempdir().unwrap();
        // Un début reçu d'une archive qui a changé chez Firehouse : 409, la fiche relue UNE fois, l'archive reçue entière.
        std::fs::write(d.path().join(format!("local-{MP}.part")), b"ANCIEN").unwrap();
        std::fs::write(d.path().join(format!("local-{MP}.etag")), "\"ancien\"").unwrap();
        let a = r.telecharger_archive_cible(&src, KH2, &Cible::Local { mod_local: MP.into() }, Some("tous"), None, d.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap();
        assert_eq!(a.chemin, d.path().join(format!("local-{MP}.archive")));
        assert_eq!(std::fs::read(&a.chemin).unwrap(), o, "les octets reçus, comptés");
        assert_eq!((a.taille, a.sha256.clone()), (o.len() as u64, sha_de(&o)));
        fiche.assert_hits(2);
        change.assert_hits(1);
        entier.assert_hits(1);
        // Un mod qui n'est pas une archive (patch_kh) : la fiche est lue, l'archive jamais demandée.
        let s2 = MockServer::start();
        let mut f2 = fiche_mp(&o);
        f2["sorte"] = json!("patch_kh");
        s2.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/local/{MP}"));
            t.status(200).json_body(f2.clone());
        });
        let jamais = s2.mock(|w, t| {
            w.path_contains("/archive");
            t.status(200).body(o.clone());
        });
        let c2 = Client::nouveau(&s2.base_url(), "j").unwrap();
        let src2 = crate::source::Source::Firehouse(Client::nouveau(&s2.base_url(), "j").unwrap());
        let d2 = tempfile::tempdir().unwrap();
        let e = Relais::avec(&c2, &g, horloge).telecharger_archive_cible(&src2, KH2, &Cible::Local { mod_local: MP.into() }, Some("tous"), None, d2.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == LOCAL_PLUS_TARD), "{e:?}");
        jamais.assert_hits(0);
        // Un mod qui n'est plus servi (404) : dit, rien n'est demandé.
        let s3 = MockServer::start();
        s3.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/{KH2}/local/{MP}"));
            t.status(404).json_body(json!({"ok": false}));
        });
        let c3 = Client::nouveau(&s3.base_url(), "j").unwrap();
        let src3 = crate::source::Source::Firehouse(Client::nouveau(&s3.base_url(), "j").unwrap());
        let e = Relais::avec(&c3, &g, horloge).telecharger_archive_cible(&src3, KH2, &Cible::Local { mod_local: MP.into() }, Some("tous"), None, d2.path(), &AtomicBool::new(false), &|_, _, _| {}).await.unwrap_err();
        assert!(matches!(&e, Erreur::Introuvable(m) if m == LOCAL_INTROUVABLE), "{e:?}");
    }
}
