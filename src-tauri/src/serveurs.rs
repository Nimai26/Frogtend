//! Les SERVEURS DE JEUX de la maison (contrat 1.56, lot Serveurs, sous-lot SV1 « Voir ») : Minecraft Hikari, Palworld…
//! Frogtend lit `GET /serveurs` et MONTRE ce que Firehouse sert à ce jeton — rien de plus : ce que chacun voit (noms des
//! joueurs, demandeur, droits) est décidé par Firehouse, jamais par le grade local (brief § 2).
//!
//! Lecture TOLÉRANTE : tout champ peut manquer ou valoir `null`, un champ inconnu est ignoré, un serveur illisible est
//! écarté sans faire tomber les autres, un `statut` hors de la liste fermée devient « inconnu » (jamais « allumé »).
//! Les `caracteristiques` gardent l'ORDRE servi par Firehouse (lues à la main : `serde_json::Value` trie ses clés).
//!
//! Confidentialité : la dernière liste est gardée PAR PROFIL (dossier de la session, écrit sous son verrou par
//! `Session::garder_fichier` : jamais après un changement de profil ou de jeton), SANS les noms des joueurs, SANS le
//! demandeur, SANS le mot de passe (jamais sur le disque, jamais au journal). Le journal ne dit que la clé, le statut et
//! des nombres.

use crate::erreurs::{Erreur, Resultat};
use crate::firehouse::PREFIXE;
use crate::noyau::Noyau;
use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// La route de la liste (contrat 1.56).
pub const ROUTE: &str = "/serveurs";
/// Le fichier de la dernière liste, dans le dossier de la SESSION (propre au profil).
pub const FICHIER_CACHE: &str = "serveurs.json";
/// Les statuts du contrat (liste FERMÉE, complément du 29/11). Tout autre → « inconnu ».
pub const STATUTS: [&str; 4] = ["en_ligne", "demarre", "arrete", "injoignable"];
/// Le début du chemin d'une image servie par l'API (annoncé en 4.16.0) : seule forme montrée (un chemin `/static` du
/// serveur est injoignable de dehors : un bandeau à la place, jamais une image cassée).
pub const PREFIXE_IMAGE: &str = "/api/jeux/v1/serveurs/";

// --- La réponse de Firehouse, lue avec tolérance ---

/// Les caractéristiques `{libellé: valeur}` DANS L'ORDRE servi ; une valeur qui n'est pas du texte est convertie en
/// texte ; autre chose qu'un objet → aucune.
#[derive(Debug, Default, Clone, PartialEq)]
struct Caracteristiques(Vec<(String, String)>);

impl<'de> Deserialize<'de> for Caracteristiques {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Caracteristiques;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("un objet {libellé: valeur}")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let mut l = Vec::new();
                while let Some((k, v)) = m.next_entry::<String, Value>()? {
                    let k = k.trim().to_string();
                    if let Some(v) = en_texte(&v).filter(|_| !k.is_empty()) {
                        l.push((k, v));
                    }
                }
                Ok(Caracteristiques(l))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<Self::Value, A::Error> {
                while s.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Caracteristiques::default())
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(Caracteristiques::default())
            }
        }
        d.deserialize_any(V)
    }
}

/// Un serveur tel que servi : tout est facultatif (les objets imbriqués restent des `Value`, lus ensuite).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct ServeurRecu {
    cle: Value,
    nom: Value,
    jeu: Value,
    description: Value,
    image: Value,
    statut: Value,
    depuis: Value,
    version: Value,
    motd: Value,
    caracteristiques: Caracteristiques,
    mot_de_passe: Value,
    adresses: Value,
    joueurs: Value,
    demande: Value,
    droits: Value,
}

/// Un élément de la liste : un serveur lisible, ou autre chose (écarté sans faire tomber la liste). `untagged` garde
/// l'ordre des clés de l'objet pendant l'essai (ce qui compte pour les caractéristiques).
#[derive(Deserialize)]
#[serde(untagged)]
enum Element {
    Serveur(ServeurRecu),
    #[allow(dead_code)]
    Autre(IgnoredAny),
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReponseRecue {
    serveurs: Option<Vec<Element>>,
}

/// Une valeur simple en texte (un nombre ou un booléen aussi) ; vide ou `null` → rien.
fn en_texte(v: &Value) -> Option<String> {
    let t = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => (if *b { "oui" } else { "non" }).to_string(),
        Value::Array(a) => a.iter().filter_map(en_texte).collect::<Vec<_>>().join(", "),
        Value::Object(_) => v.to_string(),
        Value::Null => String::new(),
    };
    (!t.is_empty()).then_some(t)
}

/// Un nombre positif (ou un texte de chiffres) ; sinon rien.
fn en_nombre(v: &Value) -> Option<u32> {
    match v {
        Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// Une clé de serveur sûre (elle sert d'identifiant à l'écran et dans l'adresse de l'image) : lettres, chiffres, « - »
/// et « _ », 64 au plus.
fn cle_sure(c: &str) -> bool {
    !c.is_empty() && c.len() <= 64 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Le chemin de l'image de CE serveur, sous la SEULE forme `/api/jeux/v1/serveurs/{cle}/image` (annoncée en 4.16.0) ;
/// une `?…` servie après est ignorée (Frogtend pose sa propre largeur). Tout autre chemin — `/static…`, l'installeur
/// (30 Mo à chaque carte), un autre serveur — → rien (un bandeau à la place).
fn image_sure(v: &Value, cle: &str) -> Option<String> {
    let chemin = v.as_str()?.trim().split('?').next().unwrap_or_default();
    (chemin == chemin_image(cle)).then(|| chemin.to_string())
}

/// La forme exacte du chemin de l'image d'un serveur.
fn chemin_image(cle: &str) -> String {
    format!("{PREFIXE_IMAGE}{cle}/image")
}

/// Plafond d'une image de serveur (au-delà, rien n'est lu).
pub const PLAFOND_IMAGE: usize = 5 << 20;

// --- Les dates (complément du 29/11) ---

/// Secondes UTC d'une date ISO de Firehouse. Avec un fuseau (« Z », « +01:00 », « -0500 ») : lue telle quelle. Sans
/// fuseau (Firehouse avant 4.16.0) : `paris` faux → UTC (`depuis`), vrai → heure de Paris (`cree_le`).
pub fn date_firehouse(d: &str, paris: bool) -> Option<i64> {
    let d = d.trim();
    let (date, heure) = d.split_once(['T', 't', ' ']).unwrap_or((d, "00:00:00"));
    let (heure, decalage) = if let Some(h) = heure.strip_suffix(['Z', 'z']) {
        (h, Some(0))
    } else if let Some(i) = heure.rfind(['+', '-']) {
        let (h, f) = heure.split_at(i);
        let signe = if f.starts_with('-') { -1 } else { 1 };
        let chiffres: String = f[1..].chars().filter(char::is_ascii_digit).collect();
        let (hh, mm) = match chiffres.len() {
            2 => (chiffres.parse::<i64>().ok()?, 0),
            4 => (chiffres[..2].parse::<i64>().ok()?, chiffres[2..].parse::<i64>().ok()?),
            _ => return None,
        };
        (h, Some(signe * (hh * 3600 + mm * 60)))
    } else {
        (heure, None)
    };
    // Les fractions de seconde ne comptent pas.
    let heure = heure.split('.').next().unwrap_or_default();
    let morceaux: Vec<&str> = date.split('-').collect();
    if morceaux.len() != 3 || morceaux.iter().any(|m| m.is_empty() || !m.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    if !heure.is_empty() && !heure.bytes().all(|b| b.is_ascii_digit() || b == b':') {
        return None;
    }
    // Une date impossible (mois 13, 25 h…) n'est jamais lue.
    let (mois, jour): (u32, u32) = (morceaux[1].parse().ok()?, morceaux[2].parse().ok()?);
    let hms: Vec<u32> = heure.split(':').filter(|x| !x.is_empty()).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let bornes = [23, 59, 59];
    if !(1..=12).contains(&mois) || !(1..=31).contains(&jour) || hms.len() > 3 || hms.iter().zip(bornes).any(|(v, b)| *v > b) {
        return None;
    }
    let naif = crate::boutiques::date_en_secondes(&format!("{date} {heure}"))? as i64;
    Some(match decalage {
        Some(o) => naif - o,
        None if paris => naif - decalage_paris(morceaux[0].parse().ok()?, naif),
        None => naif,
    })
}

/// Le dernier dimanche d'un mois (31 jours : mars, octobre) à 01:00 UTC, en secondes : l'heure où l'Europe change d'heure.
fn changement_d_heure(annee: i64, mois: u32) -> Option<i64> {
    let s = crate::boutiques::date_en_secondes(&format!("{annee}-{mois:02}-31 01:00:00"))? as i64;
    // 1970-01-01 était un jeudi (dimanche = 0).
    let jour_semaine = (s.div_euclid(86_400) + 4).rem_euclid(7);
    Some(s - jour_semaine * 86_400)
}

/// Le décalage de l'heure de Paris (en secondes) pour une heure LOCALE `naif` (lue comme si elle était UTC) : +2 h de
/// la fin mars à la fin octobre, +1 h sinon (règle européenne depuis 1996).
fn decalage_paris(annee: i64, naif: i64) -> i64 {
    let ete = naif - 7200;
    match (changement_d_heure(annee, 3), changement_d_heure(annee, 10)) {
        (Some(debut), Some(fin)) if ete >= debut && ete < fin => 7200,
        _ => 3600,
    }
}

// --- Ce que l'interface reçoit ---

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Joueurs {
    pub nombre: Option<u32>,
    pub max: Option<u32>,
    /// Seulement si Firehouse les a servis (admin) : la donnée décide, jamais le grade local. Jamais gardé sur le disque.
    pub noms: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Demande {
    pub id: Option<i64>,
    /// Secondes UTC.
    pub cree_le: Option<i64>,
    pub mienne: bool,
    /// Seulement si Firehouse l'a servi (avancé, admin). Jamais gardé sur le disque.
    pub demandeur: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Droits {
    pub voir: bool,
    pub demander: bool,
    pub valider: bool,
    pub piloter: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Serveur {
    pub cle: String,
    pub nom: String,
    pub jeu: String,
    pub description: String,
    /// Le chemin d'une image servie par l'API (sinon `None` : un bandeau au nom du jeu).
    pub image: Option<String>,
    /// `en_ligne`, `demarre`, `arrete`, `injoignable`, ou `inconnu`.
    pub statut: String,
    /// Secondes UTC.
    pub depuis: Option<i64>,
    pub version: Option<String>,
    pub motd: Option<String>,
    /// Dans l'ordre servi : `[[libellé, valeur], …]`.
    pub caracteristiques: Vec<(String, String)>,
    /// En clair, servi à tous (décision de Seb du 20/11) ; `None` s'il n'y en a pas. Jamais gardé sur le disque.
    pub mot_de_passe: Option<String>,
    /// Un mot de passe est-il servi ? Seul ce booléen est gardé sur le disque (hors ligne : « visible quand Firehouse
    /// répond »), jamais le secret.
    #[serde(default)]
    pub a_mot_de_passe: bool,
    /// TOUJOURS l'adresse extérieure (elle marche aussi à la maison, complément du 29/11).
    pub adresse: Option<String>,
    pub joueurs: Joueurs,
    pub demande: Option<Demande>,
    pub droits: Droits,
}

impl Serveur {
    /// Ce qui peut être gardé sur le disque : ni noms des joueurs, ni demandeur, ni mot de passe.
    fn sans_secrets(&self) -> Serveur {
        let mut s = self.clone();
        s.mot_de_passe = None;
        s.joueurs.noms = None;
        if let Some(d) = &mut s.demande {
            d.demandeur = None;
        }
        s
    }
}

fn lire_serveur(r: ServeurRecu) -> Option<Serveur> {
    let cle = en_texte(&r.cle).filter(|c| cle_sure(c))?;
    let statut = r.statut.as_str().map(str::trim).filter(|s| STATUTS.contains(s)).unwrap_or("inconnu").to_string();
    let noms = r.joueurs["noms"].as_array().map(|a| a.iter().filter_map(en_texte).collect());
    let demande = r.demande.is_object().then(|| Demande {
        id: r.demande["id"].as_i64(),
        cree_le: r.demande["cree_le"].as_str().and_then(|d| date_firehouse(d, true)),
        mienne: r.demande["mienne"].as_bool().unwrap_or(false),
        demandeur: en_texte(&r.demande["demandeur"]),
    });
    let droit = |n: &str| r.droits[n].as_bool().unwrap_or(false);
    Some(Serveur {
        nom: en_texte(&r.nom).unwrap_or_else(|| cle.clone()),
        jeu: en_texte(&r.jeu).unwrap_or_default(),
        description: en_texte(&r.description).unwrap_or_default(),
        image: image_sure(&r.image, &cle),
        statut,
        depuis: r.depuis.as_str().and_then(|d| date_firehouse(d, false)),
        version: en_texte(&r.version),
        motd: en_texte(&r.motd),
        caracteristiques: r.caracteristiques.0,
        a_mot_de_passe: r.mot_de_passe.as_str().is_some_and(|m| !m.is_empty()),
        mot_de_passe: r.mot_de_passe.as_str().filter(|m| !m.is_empty()).map(String::from),
        adresse: en_texte(&r.adresses["exterieur"]),
        joueurs: Joueurs { nombre: en_nombre(&r.joueurs["nombre"]), max: en_nombre(&r.joueurs["max"]), noms },
        demande,
        droits: Droits { voir: droit("voir"), demander: droit("demander"), valider: droit("valider"), piloter: droit("piloter") },
        cle,
    })
}

/// Lit la réponse BRUTE de `GET /serveurs` (les octets : l'ordre des caractéristiques compte). Une réponse qui n'a pas
/// de liste → `None` (illisible) ; un serveur illisible, sans clé sûre ou en double est écarté.
pub fn lire_reponse(octets: &[u8]) -> Option<Vec<Serveur>> {
    let r: ReponseRecue = serde_json::from_slice(octets).ok()?;
    let mut l: Vec<Serveur> = Vec::new();
    for e in r.serveurs? {
        if let Element::Serveur(s) = e {
            if let Some(s) = lire_serveur(s) {
                if !l.iter().any(|x| x.cle == s.cle) {
                    l.push(s);
                }
            }
        }
    }
    Some(l)
}

/// Une réponse simulée (mode simulé) : la FORME réelle du contrat, des valeurs d'exemple (Palworld vu par un admin,
/// Minecraft vu par un mineur — l'« Exemple réel » du 1.56).
pub const REPONSE_SIMULEE: &str = r#"{"ok": true, "serveurs": [
 {"cle": "minecraft-hikari", "nom": "Hikari no Sekai", "jeu": "Minecraft", "description": "Le monde de la famille, en survie.",
  "image": "/static/serveurs/minecraft.png", "statut": "en_ligne", "depuis": "2026-11-29T08:00:00", "version": "26.3",
  "motd": "Bienvenue sur Hikari no Sekai", "caracteristiques": {"Version": "26.3 (Fabric)", "Mode": "survie",
  "Difficulté": "difficile", "Combats entre joueurs": "oui", "Accès": "sur liste blanche", "Places": "20", "Mémoire": "10G"},
  "mot_de_passe": "", "adresses": {"maison": "10.20.0.10:25565", "exterieur": "mc1.hikari-no-sekai.fr:25565"},
  "joueurs": {"nombre": 0, "max": 20}, "demande": null, "droits": {"voir": true, "demander": false, "valider": false, "piloter": false},
  "recette": {"revision": "8ba428124be54a04", "url": "/api/jeux/v1/serveurs/minecraft-hikari/client"}},
 {"cle": "palworld", "nom": "Palworld", "jeu": "Palworld", "description": "Le serveur Palworld de la maison.",
  "image": "/static/serveurs/palworld.png", "statut": "arrete", "depuis": "2026-11-28T04:00:02", "version": null, "motd": null,
  "caracteristiques": {"Places": "32", "Difficulté": "normale"}, "mot_de_passe": "exemple",
  "adresses": {"maison": "10.20.0.10:8211", "exterieur": "pal-1.ecto1.me:8211"},
  "joueurs": {"nombre": null, "max": null, "noms": null}, "demande": null,
  "droits": {"voir": true, "demander": true, "valider": false, "piloter": false},
  "recette": {"revision": "0000000000000000", "url": "/api/jeux/v1/serveurs/palworld/client"}}
]}"#;

// --- Le cache par PROFIL (hors ligne) ---

#[derive(Debug, Serialize, Deserialize)]
struct Cache {
    /// Secondes UTC de la dernière lecture réussie.
    vue_le: i64,
    serveurs: Vec<Serveur>,
}

/// La dernière liste lue, dans le dossier de la SESSION (propre au profil, et à part en mode simulé).
pub fn fichier_cache(dossier_session: &Path) -> PathBuf {
    dossier_session.join(FICHIER_CACHE)
}

fn lire_cache(dossier_session: &Path) -> Option<Cache> {
    let f = fichier_cache(dossier_session);
    if std::fs::metadata(&f).ok()?.len() > 4 << 20 {
        return None;
    }
    serde_json::from_slice(&std::fs::read(f).ok()?).ok()
}

/// Ce que donne une lecture des serveurs.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Lecture {
    /// « ok » (lu à l'instant), « hors_ligne » (Firehouse injoignable : la dernière liste de CE profil, `vue_le`),
    /// « injoignable » (et rien de lu avant pour ce profil).
    pub etat: String,
    /// Secondes UTC de la liste montrée (hors ligne : quand elle a été vue).
    pub vue_le: Option<i64>,
    pub serveurs: Vec<Serveur>,
}

fn maintenant_secondes() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or_default()
}

/// Une ligne de journal : la clé, le statut et des NOMBRES, rien d'autre (jamais un nom, un mot de passe, une adresse).
pub fn resume_journal(l: &[Serveur]) -> String {
    let morceaux: Vec<String> = l
        .iter()
        .map(|s| {
            let j = match (s.joueurs.nombre, s.joueurs.max) {
                (Some(n), Some(m)) => format!(" {n}/{m}"),
                (Some(n), None) => format!(" {n}"),
                _ => String::new(),
            };
            format!("{} {}{j}{}", s.cle, s.statut, if s.demande.is_some() { " (demande en attente)" } else { "" })
        })
        .collect();
    format!("serveurs : {} lu(s){}{}", l.len(), if l.is_empty() { "" } else { " — " }, morceaux.join(", "))
}

/// Le dernier résumé écrit au journal : une relecture toutes les minutes n'écrit que ce qui change.
/// Par dossier de session (un profil, et à part son mode simulé) : jamais le résumé d'un profil comparé à celui d'un autre.
static DERNIER_RESUME: std::sync::Mutex<std::collections::BTreeMap<PathBuf, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

impl Noyau {
    /// Les serveurs de jeux vus par le profil ouvert (contrat 1.56). En ligne : la liste servie (gardée sans secrets pour
    /// le hors-ligne de CE profil). Panne de réseau ou 5xx : la dernière liste de ce profil (« hors_ligne », `vue_le`),
    /// sinon « injoignable ». 404 : « Firehouse ne propose pas encore de serveurs » (le cache part). 401 et tout autre
    /// refus remontent tels quels (l'interface arrête alors ses relevés).
    pub async fn serveurs(&self) -> Resultat<Lecture> {
        let s = self.session().await?;
        let r = s.source.serveurs().await;
        if s.est_perimee() {
            return Err(Erreur::Perimee("Le profil ou son jeton a changé pendant l'opération : rien de ce qui a été reçu n'est gardé.".into()));
        }
        match r {
            Ok(octets) => {
                let l = lire_reponse(&octets).ok_or_else(|| Erreur::Refus("Firehouse a envoyé une liste de serveurs illisible : rien n'est montré.".into()))?;
                let vue_le = maintenant_secondes();
                let cache = Cache { vue_le, serveurs: l.iter().map(Serveur::sans_secrets).collect() };
                let o = serde_json::to_vec(&cache).map_err(|e| Erreur::Disque(e.to_string()))?;
                // Garder est un plus (le hors-ligne) : un disque plein n'empêche pas de montrer ; une session remplacée, si.
                if let Err(e) = s.garder_fichier(&fichier_cache(&s.dossier), &o) {
                    if matches!(e, Erreur::Perimee(_)) {
                        return Err(e);
                    }
                    self.journaliser(&format!("serveurs : liste non gardée ({e})"));
                }
                let resume = resume_journal(&l);
                let mut derniers = DERNIER_RESUME.lock().unwrap_or_else(|e| e.into_inner());
                if derniers.get(&s.dossier) != Some(&resume) {
                    self.journaliser(&resume);
                    derniers.insert(s.dossier.clone(), resume);
                }
                Ok(Lecture { etat: "ok".into(), vue_le: Some(vue_le), serveurs: l })
            }
            Err(Erreur::Reseau(_) | Erreur::Serveur(_)) => Ok(match lire_cache(&s.dossier) {
                Some(c) => Lecture { etat: "hors_ligne".into(), vue_le: Some(c.vue_le), serveurs: c.serveurs },
                None => Lecture { etat: "injoignable".into(), vue_le: None, serveurs: Vec::new() },
            }),
            Err(e @ Erreur::Introuvable(_)) => {
                let _ = std::fs::remove_file(fichier_cache(&s.dossier));
                Err(e)
            }
            Err(e) => Err(e),
        }
    }

    /// L'image d'un serveur (protocole `serveur.localhost`), SEULEMENT si la dernière liste de ce profil la donne sous
    /// la forme de l'API (`/api/jeux/v1/serveurs/…`), à la largeur voulue. Sinon, ou en cas d'échec : rien (l'interface
    /// montre un bandeau).
    pub async fn image_serveur(&self, cle: &str, largeur: u32) -> Resultat<Option<crate::source::Image>> {
        if !cle_sure(cle) {
            return Ok(None);
        }
        let s = self.session().await?;
        let Some(chemin) = lire_cache(&s.dossier).and_then(|c| c.serveurs.into_iter().find(|x| x.cle == cle)).and_then(|x| x.image) else {
            return Ok(None);
        };
        // Revérifiée ici aussi : seule la forme exacte de CE serveur part chez Firehouse.
        if chemin != chemin_image(cle) {
            return Ok(None);
        }
        let Some(route) = chemin.strip_prefix(PREFIXE) else { return Ok(None) };
        let img = s.source.image_serveur(&format!("{route}?largeur={}", largeur.clamp(100, 1000))).await?;
        if s.est_perimee() {
            return Ok(None);
        }
        Ok(img)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use crate::noyau::Connexion;
    use httpmock::prelude::*;
    use serde_json::json;

    /// Les réponses RÉELLES de Firehouse 4.16.0 (29/11, 15:50), envoyées par Firehouse : `mineur` et `admin` = `GET
    /// /serveurs` ; mot de passe de Palworld et noms des joueurs masqués par Firehouse (« … »).
    const REEL: &str = include_str!("serveurs_exemple_reel.json");

    /// Le texte BRUT d'une réponse du fichier réel (`"mineur":{…}`), tel quel (l'ordre des clés compte) : l'objet est
    /// découpé à la main, en suivant les accolades hors des chaînes.
    fn brut(quoi: &str) -> String {
        let debut = REEL.find(&format!("\"{quoi}\":{{")).expect("clé absente du fichier réel") + quoi.len() + 3;
        let (mut niveau, mut chaine, mut echappe) = (0i32, false, false);
        for (i, c) in REEL[debut..].char_indices() {
            if chaine {
                match (echappe, c) {
                    (true, _) => echappe = false,
                    (false, '\\') => echappe = true,
                    (false, '"') => chaine = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => chaine = true,
                '{' => niveau += 1,
                '}' => {
                    niveau -= 1;
                    if niveau == 0 {
                        return REEL[debut..=debut + i].to_string();
                    }
                }
                _ => {}
            }
        }
        panic!("objet non fermé");
    }

    fn reel(quoi: &str) -> Vec<Serveur> {
        lire_reponse(brut(quoi).as_bytes()).unwrap()
    }

    /// Forme RECONSTRUITE (pas un extrait brut : le relevé réel n'a ni demande en attente ni serveur arrêté) : Palworld
    /// arrêté avec une demande d'un autre (demandeur servi : admin), dates SANS fuseau (Firehouse avant 4.16.0), un mot de
    /// passe reconnaissable et des champs inconnus.
    const AVEC_DEMANDE: &str = r#"{"ok": true, "nouveau_champ": 1, "serveurs": [
     {"cle": "palworld", "nom": "Palworld", "jeu": "palworld", "image": "/static/serveurs/palworld.png",
      "statut": "arrete", "depuis": "2026-11-28T04:00:02", "version": null, "motd": null,
      "caracteristiques": {"Places": "32", "Difficulté": "normale", "Combats": true, "Mémoire": 16},
      "mot_de_passe": "Pal-Secret-42", "adresses": {"maison": "10.20.0.10:8211", "exterieur": "pal-1.ecto1.me:8211"},
      "joueurs": {"nombre": null, "max": null, "noms": ["Joueuse Secrète"]},
      "demande": {"id": 4, "cree_le": "2026-11-29T10:15:00", "mienne": false, "demandeur": "Nièce Une"},
      "droits": {"voir": true, "demander": true, "valider": true, "piloter": true}, "champ_inconnu": {"x": 1}},
     {"cle": "minecraft-hikari", "statut": "en_ligne", "image": "/api/jeux/v1/serveurs/minecraft-hikari/installeur"},
     {"cle": "autre", "statut": "en_ligne", "image": "/api/jeux/v1/serveurs/minecraft-hikari/image"}
    ]}"#;

    #[test]
    fn la_reponse_reelle_du_mineur_se_lit_en_entier() {
        let l = reel("mineur");
        assert_eq!(l.iter().map(|s| s.cle.as_str()).collect::<Vec<_>>(), ["minecraft-hikari", "palworld"]);
        let m = &l[0];
        assert_eq!((m.nom.as_str(), m.jeu.as_str(), m.statut.as_str()), ("Hikari no Sekai", "minecraft", "en_ligne"));
        assert_eq!(m.depuis, date_firehouse("2026-11-28T20:38:32Z", false));
        assert_eq!(m.depuis, Some(1_795_898_312));
        assert_eq!(m.version.as_deref(), Some("26.3"));
        assert_eq!(m.motd.as_deref(), Some("✦ Hikari no Sekai ✦ Le monde de la famille"));
        assert_eq!(m.image.as_deref(), Some("/api/jeux/v1/serveurs/minecraft-hikari/image"), "la forme exacte de l'API");
        assert_eq!(m.adresse.as_deref(), Some("mc1.hikari-no-sekai.fr:25565"), "toujours l'adresse extérieure");
        assert_eq!((m.mot_de_passe.clone(), m.a_mot_de_passe), (None, false));
        assert_eq!(m.joueurs, Joueurs { nombre: Some(1), max: Some(20), noms: None }, "noms absents pour un mineur");
        assert_eq!(m.demande, None);
        assert_eq!(m.droits, Droits { voir: true, ..Default::default() });
        let libelles: Vec<&str> = m.caracteristiques.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(libelles, ["Version", "Mode", "Difficulté", "Combats entre joueurs", "Accès", "Places", "Mémoire"], "l'ordre servi");
        let p = &l[1];
        let libelles: Vec<&str> = p.caracteristiques.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(libelles, ["Places", "Combats entre joueurs", "Perdu à la mort", "Expérience", "Capture", "Raids", "Accès", "Mods"]);
        assert_eq!(p.caracteristiques[3].1, "×1.5");
        assert_eq!((p.mot_de_passe.as_deref(), p.a_mot_de_passe), (Some("…"), true), "servi à tous les grades");
        assert_eq!(p.adresse.as_deref(), Some("pal-1.ecto1.me:8211"));
        assert_eq!(p.image.as_deref(), Some("/api/jeux/v1/serveurs/palworld/image"));
    }

    #[test]
    fn la_reponse_reelle_de_l_admin_porte_les_noms_meme_vides() {
        let l = reel("admin");
        assert_eq!(l[0].joueurs.noms.as_deref(), Some(&["…".to_string()][..]));
        assert_eq!(l[1].joueurs.noms.as_deref(), Some(&[][..]), "[] servi : aucun nom, mais servi");
        assert_eq!(l[0].droits, Droits { voir: true, demander: false, valider: true, piloter: true });
        assert_eq!(l[1].caracteristiques, reel("mineur")[1].caracteristiques, "même ordre quel que soit le grade");
    }

    #[test]
    fn une_forme_reconstruite_avec_demande_et_dates_sans_fuseau() {
        let l = lire_reponse(AVEC_DEMANDE.as_bytes()).unwrap();
        let p = &l[0];
        assert_eq!(p.statut, "arrete");
        assert_eq!(p.depuis, date_firehouse("2026-11-28T04:00:02Z", false), "sans fuseau : UTC");
        assert_eq!((p.version.as_deref(), p.motd.as_deref()), (None, None));
        let d = p.demande.as_ref().unwrap();
        assert_eq!((d.id, d.mienne, d.demandeur.as_deref()), (Some(4), false, Some("Nièce Une")));
        // 10:15 heure de Paris en novembre = 09:15 UTC.
        assert_eq!(d.cree_le, date_firehouse("2026-11-29T09:15:00Z", false));
        assert_eq!(p.image, None, "un chemin /static n'est jamais montré (injoignable de dehors)");
        assert_eq!(
            p.caracteristiques,
            [("Places", "32"), ("Difficulté", "normale"), ("Combats", "oui"), ("Mémoire", "16")].map(|(a, b)| (a.to_string(), b.to_string()))
        );
        assert_eq!(l[1].image, None, "l'installeur n'est JAMAIS pris pour une image");
        assert_eq!(l[2].image, None, "l'image d'un autre serveur non plus");
        assert_eq!(l[1].description, "", "un champ absent : vide");
        assert_eq!(l[1].nom, "minecraft-hikari", "sans nom : la clé");
    }

    #[test]
    fn un_statut_inconnu_reste_neutre_et_un_serveur_illisible_n_emporte_pas_les_autres() {
        let o = br#"{"serveurs": [
            {"cle": "a", "statut": "en_maintenance", "caracteristiques": ["x"], "joueurs": {"nombre": "3", "max": -1}},
            "pas un objet", 12, {"cle": "../x", "statut": "en_ligne"}, {"nom": "sans cle"},
            {"cle": "b", "statut": null, "caracteristiques": "texte"}, {"cle": "a", "statut": "en_ligne"},
            {"cle": "c", "statut": "en_ligne", "image": "/api/jeux/v1/serveurs/../../jeu/1/fichier"},
            {"cle": "d", "statut": "en_ligne", "image": "/api/jeux/v1/serveurs/d/image?largeur=99999"}
        ]}"#;
        let l = lire_reponse(o).unwrap();
        assert_eq!(l.iter().map(|s| s.cle.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d"], "illisibles et doublons écartés");
        assert_eq!((l[0].statut.as_str(), l[1].statut.as_str()), ("inconnu", "inconnu"));
        assert_eq!((l[0].joueurs.nombre, l[0].joueurs.max), (Some(3), None));
        assert!(l[0].caracteristiques.is_empty() && l[1].caracteristiques.is_empty());
        assert_eq!(l[2].image, None, "« .. » refusé");
        assert_eq!(l[3].image.as_deref(), Some("/api/jeux/v1/serveurs/d/image"), "sa propre « ?… » est ignorée");
        assert_eq!(lire_reponse(br#"{"ok": true}"#), None, "pas de liste : illisible");
        assert_eq!(lire_reponse(b"<html>"), None);
        assert_eq!(lire_reponse(br#"{"serveurs": []}"#), Some(vec![]));
    }

    #[test]
    fn les_dates_avec_et_sans_fuseau() {
        let utc = |d: &str| date_firehouse(d, false).unwrap();
        // Sans fuseau : `depuis` = UTC (Firehouse avant 4.16.0) ; avec « Z » : la même chose.
        assert_eq!(utc("2026-11-28T04:00:02"), utc("2026-11-28T04:00:02Z"));
        assert_eq!(utc("2026-11-28T04:00:02Z"), 1_795_838_402);
        // Avec un décalage : tel quel.
        assert_eq!(date_firehouse("2026-11-29T10:15:00+01:00", true), Some(utc("2026-11-29T09:15:00Z")));
        assert_eq!(date_firehouse("2026-11-29T10:15:00+0100", false), Some(utc("2026-11-29T09:15:00Z")));
        assert_eq!(date_firehouse("2026-11-29T04:15:00-05:00", false), Some(utc("2026-11-29T09:15:00Z")));
        assert_eq!(date_firehouse("2026-11-29T09:15:00.123456Z", false), Some(utc("2026-11-29T09:15:00Z")));
        // Sans fuseau, `cree_le` = heure de Paris : +1 h l'hiver, +2 h l'été (fin mars → fin octobre).
        assert_eq!(date_firehouse("2026-11-29T10:15:00", true), Some(utc("2026-11-29T09:15:00Z")));
        assert_eq!(date_firehouse("2026-07-14T10:00:00", true), Some(utc("2026-07-14T08:00:00Z")));
        // 2026 : changement le dimanche 29 mars à 01:00 UTC et le dimanche 25 octobre à 01:00 UTC.
        assert_eq!(date_firehouse("2026-03-29T01:59:00", true), Some(utc("2026-03-29T00:59:00Z")));
        assert_eq!(date_firehouse("2026-03-29T03:30:00", true), Some(utc("2026-03-29T01:30:00Z")));
        assert_eq!(date_firehouse("2026-10-25T02:30:00", true), Some(utc("2026-10-25T00:30:00Z")));
        assert_eq!(date_firehouse("2026-10-25T03:30:00", true), Some(utc("2026-10-25T02:30:00Z")));
        for faux in ["", "hier", "2026-11", "2026-11-28T04:00:02+1", "2026-1a-28T04:00:02", "2026-11-28Tmidi"] {
            assert_eq!(date_firehouse(faux, false), None, "{faux}");
        }
        // Des dates impossibles ne sont jamais lues.
        for impossible in ["2026-13-01T00:00:00Z", "2026-00-10T00:00:00Z", "2026-11-32T00:00:00Z", "2026-11-00T00:00:00Z", "2026-11-28T24:00:00Z", "2026-11-28T23:60:00Z", "2026-11-28T23:59:60Z", "2026-11-28T01:02:03:04Z"] {
            assert_eq!(date_firehouse(impossible, false), None, "{impossible}");
        }
        assert!(date_firehouse("2026-11-28T23:59:59Z", false).is_some());
    }

    #[test]
    fn le_journal_ne_dit_que_la_cle_le_statut_et_des_nombres() {
        let r = resume_journal(&reel("admin"));
        assert_eq!(r, "serveurs : 2 lu(s) — minecraft-hikari en_ligne 1/20, palworld en_ligne 0/16");
        let r = resume_journal(&lire_reponse(AVEC_DEMANDE.as_bytes()).unwrap());
        assert!(r.contains("palworld arrete (demande en attente)"), "{r}");
        for secret in ["Pal-Secret-42", "Nièce", "Joueuse", "ecto1", "hikari-no-sekai.fr", "10.20", "…"] {
            assert!(!r.contains(secret), "{secret}");
        }
    }

    async fn noyau_firehouse(d: &Path, adresse: &str, nom: &str) -> (Noyau, String) {
        let n = Noyau::nouveau(d, Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil(nom, None, Some("jeton-test")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: adresse.into(), simule: false }).await.unwrap();
        (n, id)
    }

    /// Un port où rien n'écoute : Firehouse injoignable (jamais le vrai serveur).
    const INJOIGNABLE: &str = "http://127.0.0.1:9";

    #[tokio::test]
    async fn la_liste_gardee_par_profil_ne_contient_ni_noms_ni_demandeur_ni_mot_de_passe() {
        for (corps, secrets) in [(AVEC_DEMANDE.to_string(), vec!["Pal-Secret-42", "Nièce Une", "Joueuse Secrète"]), (brut("admin"), vec!["…"])] {
            let m = MockServer::start();
            let route = m.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/serveurs").header("authorization", "Bearer jeton-test");
                t.status(200).header("X-Api-Jeux-Version", "1.56").body(&corps);
            });
            let d = tempfile::tempdir().unwrap();
            let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
            let l = n.serveurs().await.unwrap();
            route.assert();
            assert_eq!(l.etat, "ok");
            assert!(l.serveurs.iter().any(|s| s.mot_de_passe.is_some()), "montré à l'écran");
            let fichier = fichier_cache(&n.session().await.unwrap().dossier);
            let texte = std::fs::read_to_string(&fichier).unwrap();
            for secret in &secrets {
                assert!(!texte.contains(secret), "« {secret} » ne doit pas être sur le disque");
            }
            assert!(texte.contains("palworld") && texte.contains("pal-1.ecto1.me:8211") && texte.contains("\"a_mot_de_passe\":true"));
            let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap_or_default();
            for secret in secrets.iter().chain(&["ecto1"]) {
                assert!(!journal.contains(secret), "« {secret} » ne doit pas être au journal");
            }
            // Hors ligne ensuite (même profil, Firehouse injoignable) : la dernière liste, sans les secrets, avec son heure.
            n.ouvrir(&id, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
            let h = n.serveurs().await.unwrap();
            assert_eq!(h.etat, "hors_ligne");
            assert_eq!(h.vue_le, l.vue_le);
            assert_eq!(h.serveurs.len(), l.serveurs.len());
            for s in &h.serveurs {
                assert_eq!((s.mot_de_passe.clone(), s.joueurs.noms.clone()), (None, None));
                assert_eq!(s.demande.as_ref().and_then(|d| d.demandeur.clone()), None);
            }
            let p = h.serveurs.iter().find(|s| s.cle == "palworld").unwrap();
            assert!(p.a_mot_de_passe, "seul le booléen reste");
        }
    }

    #[tokio::test]
    async fn la_liste_d_un_profil_n_est_jamais_montree_a_un_autre() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, seb) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        assert_eq!(n.serveurs().await.unwrap().etat, "ok");
        // Un autre profil, hors ligne : rien (jamais la liste de Seb).
        let autre = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        n.ouvrir(&autre, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        let l = n.serveurs().await.unwrap();
        assert_eq!((l.etat.as_str(), l.serveurs.len(), l.vue_le), ("injoignable", 0, None));
        // L'image d'un serveur non plus (elle se cherche dans la liste de CE profil).
        assert!(n.image_serveur("minecraft-hikari", 400).await.unwrap().is_none());
        // Le jeton de Seb remplacé par celui d'un autre compte : sa liste part avec le reste.
        n.ouvrir(&seb, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        let dossier = n.session().await.unwrap().dossier.clone();
        // Le compte de Seb retenu, puis un jeton d'un autre compte.
        assert!(!n.suivre_compte(&n.session().await.unwrap(), "seb#admin", false).unwrap());
        assert!(fichier_cache(&dossier).is_file());
        assert!(n.suivre_compte(&n.session().await.unwrap(), "niece#mineur", false).unwrap());
        assert!(!fichier_cache(&dossier).exists(), "oubliée avec le compte d'avant");
    }

    #[tokio::test]
    async fn le_journal_se_suit_par_profil() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("mineur"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        let lignes = || std::fs::read_to_string(d.path().join("journal.txt")).unwrap_or_default().matches("serveurs : 2 lu(s)").count();
        n.serveurs().await.unwrap();
        n.serveurs().await.unwrap();
        assert_eq!(lignes(), 1, "une relecture sans changement n'écrit rien");
        // Un autre profil qui voit la même chose : sa première lecture est écrite (jamais comparée à celle de Seb).
        let autre = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        n.ouvrir(&autre, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        n.serveurs().await.unwrap();
        assert_eq!(lignes(), 2);
    }

    #[tokio::test]
    async fn un_401_remonte_et_un_404_dit_que_firehouse_n_a_pas_encore_de_serveurs() {
        let m = MockServer::start();
        let mut refus = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(401).json_body(json!({"ok": false, "code": "connexion", "detail": "jeton inconnu"}));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        assert!(matches!(n.serveurs().await, Err(Erreur::JetonRefuse(_))));
        refus.delete();
        // Une liste gardée, puis la route absente (404) : le message dit ce qui manque, la liste gardée part.
        let mut ok = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("mineur"));
        });
        n.serveurs().await.unwrap();
        ok.delete();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        match n.serveurs().await {
            Err(Erreur::Introuvable(m)) => {
                assert_eq!(m, "Firehouse ne propose pas encore de serveurs.");
                assert!(!m.contains("jeu"));
            }
            autre => panic!("{autre:?}"),
        }
        assert!(!fichier_cache(&n.session().await.unwrap().dossier).exists());
        // Une réponse illisible n'est jamais « hors ligne ».
        let m2 = MockServer::start();
        m2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body("<html>");
        });
        let d2 = tempfile::tempdir().unwrap();
        let (n2, _) = noyau_firehouse(d2.path(), &m2.base_url(), "Seb").await;
        assert!(matches!(n2.serveurs().await, Err(Erreur::Refus(_))));
    }

    #[tokio::test]
    async fn l_image_n_est_demandee_que_sous_sa_forme_exacte_bornee_et_si_c_est_une_image() {
        let m = MockServer::start();
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let image = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image").query_param("largeur", "400");
            t.status(200).header("content-type", "image/webp").body(b"RIFF0000WEBP");
        });
        // Palworld répond autre chose qu'une image : rien n'est montré.
        let pas_image = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/image");
            t.status(200).header("content-type", "text/html").body("<html>");
        });
        let installeur = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/installeur");
            t.status(200).header("content-type", "image/png").body("x");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let img = n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap();
        assert_eq!(img.type_contenu.as_deref(), Some("image/webp"));
        image.assert_hits(1);
        assert!(n.image_serveur("palworld", 400).await.unwrap().is_none(), "pas une image");
        pas_image.assert_hits(1);
        for cle in ["inconnu", "../jeu"] {
            assert!(n.image_serveur(cle, 400).await.unwrap().is_none(), "{cle}");
        }
        // Une liste où l'image pointe vers l'INSTALLEUR (30 Mo) : jamais demandée.
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(AVEC_DEMANDE);
        });
        n.serveurs().await.unwrap();
        for cle in ["minecraft-hikari", "autre", "palworld"] {
            assert!(n.image_serveur(cle, 400).await.unwrap().is_none(), "{cle}");
        }
        installeur.assert_hits(0);
        image.assert_hits(1);
        liste.delete();
        // Une image trop grosse (plafond 5 Mo) : jamais lue en entier, une erreur (rien n'est montré).
        let m2 = MockServer::start();
        m2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("mineur"));
        });
        m2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
            t.status(200).header("content-type", "image/jpeg").body(vec![0u8; PLAFOND_IMAGE + 1]);
        });
        let d2 = tempfile::tempdir().unwrap();
        let (n2, _) = noyau_firehouse(d2.path(), &m2.base_url(), "Seb").await;
        n2.serveurs().await.unwrap();
        assert!(matches!(n2.image_serveur("minecraft-hikari", 400).await, Err(Erreur::Serveur(_))));
    }

    #[tokio::test]
    async fn le_mode_simule_sert_la_forme_du_contrat() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        let l = n.serveurs().await.unwrap();
        assert_eq!(l.serveurs.iter().map(|s| s.cle.as_str()).collect::<Vec<_>>(), ["minecraft-hikari", "palworld"]);
        assert_eq!(l.serveurs[0].caracteristiques[0].0, "Version");
    }
}
