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
        if (200..300).contains(&b.statut) || passer.contains(&b.statut) {
            return Ok((b.statut, b.octets, b.reessayer_apres));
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
        let mut deja_relu = false;
        loop {
            let pret = self.attendre_pret(domaine, mod_id, file_id, version_affichee, arret, progres).await?;
            let cible = dossier.join(format!("{}.archive", pret.cle));
            let part = dossier.join(format!("{}.part", pret.cle));
            let fichier_etag = dossier.join(format!("{}.etag", pret.cle));
            // Déjà là (une pose précédente n'a pas réussi) : gardée si son empreinte est la bonne.
            if std::fs::metadata(&cible).is_ok_and(|m| m.is_file() && m.len() == pret.taille) {
                let c = cible.clone();
                let sha = tokio::task::spawn_blocking(move || crate::sauvegarde::empreinte(&c))
                    .await
                    .map_err(|_| Erreur::Disque("Le contrôle de l'archive s'est arrêté.".into()))??;
                if sha.eq_ignore_ascii_case(&pret.sha256) {
                    let _ = std::fs::remove_file(&fichier_etag);
                    return Ok(ArchiveObtenue { chemin: cible, taille: pret.taille, sha256: pret.sha256, cle: pret.cle });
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
            let entetes = move |h: &reqwest::header::HeaderMap, reprise: bool| -> Resultat<()> {
                // `X-Sha256` (nu) : l'archive servie doit être celle annoncée par `obtenir`, dès la première réponse.
                if let Some(x) = h.get("x-sha256").and_then(|v| v.to_str().ok()) {
                    if !x.trim().eq_ignore_ascii_case(&sha_attendu) {
                        return Err(Erreur::Conflit("Firehouse sert une autre archive que celle annoncée : rien n'est gardé. Réessaie plus tard.".into()));
                    }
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
                    return Ok(ArchiveObtenue { chemin: cible, taille: n, sha256: pret.sha256, cle: pret.cle });
                }
                Ok(_) => {
                    let _ = std::fs::remove_file(&cible);
                    let _ = std::fs::remove_file(&fichier_etag);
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
                    // Plus de `.part` (archive abîmée, trop grosse…) : son ETag ne sert plus à rien.
                    if !part.exists() {
                        let _ = std::fs::remove_file(&fichier_etag);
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
    // La clé nomme des fichiers sur le PC : jamais un nom réservé de Windows (« CON », « nul.x »…).
    if crate::mods::nom_reserve(&cle) {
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
}

impl ArchiveObtenue {
    /// Seb (03/12) : Firehouse garde les archives ; sur le PC, l'archive part APRÈS une pose réussie, et reste sinon
    /// (pour reprendre sans retélécharger).
    pub fn retirer_apres_pose(&self, pose_reussie: bool) -> Resultat<()> {
        if pose_reussie && self.chemin.is_file() {
            std::fs::remove_file(&self.chemin)?;
        }
        Ok(())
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
            t.status(200).header("ETag", format!("\"{}\"", sha_de(&o))).header("X-Sha256", sha_de(&o)).header("X-Complet", "1").body(o.clone());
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
        // Déjà là et juste (une pose ratée) : pas retéléchargée.
        relais(&c, &g).telecharger_archive(&src, "xcom2", 345, 9001, Some("1.2"), &travail, &arret, &|_, _, _| {}).await.unwrap();
        archive.assert_hits(1);
        // Gardée tant que la pose n'a pas réussi ; retirée après.
        a.retirer_apres_pose(false).unwrap();
        assert!(a.chemin.exists());
        a.retirer_apres_pose(true).unwrap();
        assert!(!a.chemin.exists());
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
