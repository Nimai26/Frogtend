//! M2b (03/12) : le client du RELAIS NEXUS MODS de Firehouse (contrat 1.54, EN SERVICE).
//!
//! Firehouse garde la clé Nexus Premium de Seb (jamais servie à un PC) et répond à notre place, sous
//! `/api/jeux/v1/nexus/`, avec le jeton d'appareil du profil (le client HTTP de `firehouse.rs`, jamais `obtenir_absolu`).
//! Ce module ne fait que LIRE : l'état du relais, le jeu Nexus d'un jeu de la ludothèque, la recherche par md5 (par lots
//! de 500 au plus), la fiche d'un mod et la liste de ses fichiers. Rien n'est téléchargé (`obtenir` et `archive` sont
//! pour M2c). Aucun chemin du PC ne part : seulement des md5, des numéros, un domaine et, au besoin, un titre.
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
}

impl Critere {
    fn requete(&self) -> String {
        let e = crate::source::encoder;
        match self {
            Critere::MediaId(id) => format!("media_id={id}"),
            Critere::GogId(g) => format!("gog_id={}", e(g.trim())),
            Critere::SteamAppid(s) => format!("steam_appid={}", e(s.trim())),
            Critere::Titre(t) => format!("titre={}", e(t.trim())),
        }
    }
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
}

/// La garde de ce Frogtend (tous profils : le quota de Nexus est celui de la clé de Seb).
pub static GARDE: Mutex<Garde> = Mutex::new(Garde { quota: None, dernier_504: None });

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
}

/// Traduit une réponse d'erreur du relais (par son `code`, CONTRAT § 1.54) et met la garde à jour (429, 504).
pub fn erreur_relais(statut: u16, corps: &[u8], reessayer_apres: Option<u64>, garde: &mut Garde, maintenant: u64) -> Erreur {
    let v: Value = serde_json::from_slice(corps).unwrap_or(Value::Null);
    let code = v["code"].as_str().unwrap_or("").trim().to_ascii_lowercase();
    match statut {
        // Le jeton : la même phrase que partout (jamais rejoué).
        401 => crate::firehouse::erreur_du_statut(401, corps),
        404 => Erreur::Introuvable(NON_RECONNU.into()),
        400 => Erreur::Refus("Firehouse refuse cette demande à Nexus Mods (jeu ou demande pas valable).".into()),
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
        502 if code == "nexus_cle_refusee" => Erreur::Serveur(
            "Nexus Mods refuse la clé de Firehouse : Seb doit la vérifier dans Firehouse. Frogtend ne réessaie pas seul.".into(),
        ),
        502 if code == "premium_requis" => Erreur::Serveur(PREMIUM_REQUIS.into()),
        503 if code == "nexus_coupe" => Erreur::Serveur(
            "Nexus Mods est coupé dans Firehouse pour l'instant (choix d'un admin). Frogtend ne réessaie pas seul.".into(),
        ),
        504 => {
            garde.dernier_504 = Some(maintenant);
            Erreur::Serveur(format!("Nexus Mods ne répond pas en ce moment : réessaie {}.", duree_lisible(ATTENTE_504_S)))
        }
        409 if code == "archive_changee" => Erreur::Conflit("L'archive a changé chez Firehouse : redemande-la.".into()),
        _ => crate::firehouse::erreur_du_statut(statut, corps),
    }
}

fn lire<T: serde::de::DeserializeOwned>(octets: &[u8]) -> Resultat<T> {
    serde_json::from_slice(octets).map_err(|_| Erreur::Serveur("Firehouse a envoyé une réponse illisible.".into()))
}

// ---------------------------------------------------------------------------------------------------------------
// Le client.
// ---------------------------------------------------------------------------------------------------------------

pub struct Relais<'a> {
    client: &'a Client,
    garde: &'a Mutex<Garde>,
    /// L'heure (secondes depuis 1970) : la vraie, ou une heure fixée dans les tests.
    horloge: fn() -> u64,
}

impl<'a> Relais<'a> {
    /// Le relais du client de Firehouse du profil, avec la garde de ce Frogtend.
    pub fn nouveau(client: &'a Client) -> Self {
        Relais { client, garde: &GARDE, horloge: maintenant_unix }
    }

    /// Avec une garde et une horloge à part (tests).
    pub fn avec(client: &'a Client, garde: &'a Mutex<Garde>, horloge: fn() -> u64) -> Self {
        Relais { client, garde, horloge }
    }

    fn garde(&self) -> std::sync::MutexGuard<'_, Garde> {
        self.garde.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Une question au relais : refusée sur place si la garde le dit ; sinon envoyée UNE fois, jamais rejouée ici.
    async fn appeler(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>) -> Resultat<Vec<u8>> {
        Ok(self.appeler_sauf(methode, route, corps, &[]).await?.unwrap_or_default())
    }

    /// Comme `appeler`, mais un statut de `passer` rend `None` (ni erreur, ni garde touchée).
    async fn appeler_sauf(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, passer: &[u16]) -> Resultat<Option<Vec<u8>>> {
        // `/etat` n'appelle jamais Nexus (contrat 1.54) : jamais retenu par la garde.
        if route != "/etat" {
            self.garde().verifier((self.horloge)())?;
        }
        let (octets, entetes): (Option<Vec<u8>>, Vec<(&str, String)>) = match corps {
            Some(c) => (
                Some(serde_json::to_vec(c).map_err(|_| Erreur::Disque("Demande impossible à préparer.".into()))?),
                vec![("content-type", "application/json".into())],
            ),
            None => (None, vec![]),
        };
        let b = self.client.brute(methode, &format!("/nexus{route}"), octets, &entetes).await?;
        if (200..300).contains(&b.statut) {
            return Ok(Some(b.octets));
        }
        if passer.contains(&b.statut) {
            return Ok(None);
        }
        let maintenant = (self.horloge)();
        Err(erreur_relais(b.statut, &b.octets, b.reessayer_apres, &mut self.garde(), maintenant))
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
        let j = |d: &str, c: &str| JeuNexus { domaine: d.into(), nom: d.into(), game_id: None, certitude: c.into() };
        assert_eq!(choisir_jeu(&[j("cyberpunk2077", "haute")]).map(|x| x.domaine.as_str()), Some("cyberpunk2077"));
        assert_eq!(choisir_jeu(&[j("xcom2", "moyenne"), j("xcom2wotc", "haute")]).map(|x| x.domaine.as_str()), Some("xcom2wotc"));
        // Seulement « moyenne », deux « haute » différents, un domaine pas valable : on ne choisit pas.
        assert_eq!(choisir_jeu(&[j("xcom2", "moyenne")]), None);
        assert_eq!(choisir_jeu(&[j("xcom2", "haute"), j("xcom2wotc", "haute")]), None);
        assert_eq!(choisir_jeu(&[j("xcom2-wotc", "haute")]), None);
        assert_eq!(choisir_jeu(&[]), None);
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

    /// Firehouse injoignable : une erreur réseau (« Firehouse »), jamais confondue avec Nexus.
    #[tokio::test]
    async fn firehouse_injoignable_est_une_erreur_reseau() {
        let c = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let g = Mutex::new(Garde::default());
        assert!(matches!(relais(&c, &g).etat().await, Err(Erreur::Reseau(_))));
    }
}
