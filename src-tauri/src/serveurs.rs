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
//! demandeur, SANS le mot de passe, SANS la dernière demande traitée et son motif (jamais sur le disque, jamais au
//! journal). Le journal ne dit que la clé, le statut et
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
    /// 4.16.1 : le nom lisible du jeu (« Minecraft ») ; `jeu` reste la clé.
    jeu_nom: Value,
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
    /// 4.17.0 : la dernière demande TRAITÉE de moins de 24 h, à son auteur seul (sinon `null`).
    derniere_demande: Value,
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

/// Les états d'une demande traitée (contrat 1.56, 4.17.0 : liste FERMÉE ; un autre → la demande n'est pas lue).
pub const ETATS_TRAITES: [&str; 4] = ["refusee", "echec", "demarree", "annulee"];

/// 4.17.0 : la dernière demande traitée de la personne (moins de 24 h, à son auteur seul). JAMAIS gardée sur le disque
/// (le motif vient d'une autre personne), jamais au journal.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DerniereDemande {
    pub id: Option<i64>,
    /// `refusee`, `echec`, `demarree` ou `annulee`.
    pub etat: String,
    /// Le motif servi, borné (300 caractères, « … ») ; `None` si vide.
    pub motif: Option<String>,
    /// Secondes UTC.
    pub traite_le: Option<i64>,
}

/// Lecture tolérante de `derniere_demande` : `null`, autre chose qu'un objet, ou un état inconnu → rien.
fn lire_derniere_demande(v: &Value) -> Option<DerniereDemande> {
    let etat = v.as_object()?.get("etat")?.as_str()?.trim();
    if !ETATS_TRAITES.contains(&etat) {
        return None;
    }
    Some(DerniereDemande {
        id: v["id"].as_i64(),
        etat: etat.to_string(),
        motif: v["motif"].as_str().and_then(texte_servi_borne),
        traite_le: v["traite_le"].as_str().and_then(|d| date_firehouse(d, true)),
    })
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
    /// Le nom du jeu à MONTRER : `jeu_nom` servi (4.16.1), sinon la clé `jeu` avec sa majuscule (`nom_du_jeu`, la seule
    /// règle). `default` : une liste gardée avant la 4.16.1 n'a pas ce champ (complété à sa lecture, `lire_cache`).
    #[serde(default)]
    pub jeu_nom: String,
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
    /// 4.17.0 : la dernière demande traitée de la personne (auteur seul, moins de 24 h). Jamais gardée sur le disque.
    #[serde(default)]
    pub derniere_demande: Option<DerniereDemande>,
    pub droits: Droits,
}

impl Serveur {
    /// Ce qui peut être gardé sur le disque : ni noms des joueurs, ni demandeur, ni mot de passe, ni dernière demande
    /// traitée (son motif vient d'une autre personne ; hors ligne, elle n'est de toute façon pas montrée).
    fn sans_secrets(&self) -> Serveur {
        let mut s = self.clone();
        s.mot_de_passe = None;
        s.joueurs.noms = None;
        s.derniere_demande = None;
        if let Some(d) = &mut s.demande {
            d.demandeur = None;
        }
        s
    }
}

/// Le nom du jeu à montrer : celui servi s'il n'est pas vide, sinon la clé avec sa majuscule (« minecraft » →
/// « Minecraft », la même règle que Firehouse pour une clé inconnue) ; vide si rien.
pub fn nom_du_jeu(servi: Option<&str>, cle_jeu: &str) -> String {
    if let Some(n) = servi.map(str::trim).filter(|n| !n.is_empty()) {
        return n.to_string();
    }
    let c = cle_jeu.trim();
    let mut lettres = c.chars();
    match lettres.next() {
        Some(p) => p.to_uppercase().chain(lettres).collect(),
        None => String::new(),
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
    let jeu = en_texte(&r.jeu).unwrap_or_default();
    Some(Serveur {
        nom: en_texte(&r.nom).unwrap_or_else(|| cle.clone()),
        jeu_nom: nom_du_jeu(en_texte(&r.jeu_nom).as_deref(), &jeu),
        jeu,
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
        derniere_demande: lire_derniere_demande(&r.derniere_demande),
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
/// Minecraft vu par un mineur — l'« Exemple réel » du 1.56 ; SV2 : `jeu_nom` (4.16.1) et, sur Palworld arrêté, une
/// demande en attente faite par la personne elle-même, sous la forme réelle du besoin 64 — « Annuler ma demande »).
pub const REPONSE_SIMULEE: &str = r#"{"ok": true, "serveurs": [
 {"cle": "minecraft-hikari", "nom": "Hikari no Sekai", "jeu": "minecraft", "jeu_nom": "Minecraft", "description": "Le monde de la famille, en survie.",
  "image": "/static/serveurs/minecraft.png", "statut": "en_ligne", "depuis": "2026-11-29T08:00:00", "version": "26.3",
  "motd": "Bienvenue sur Hikari no Sekai", "caracteristiques": {"Version": "26.3 (Fabric)", "Mode": "survie",
  "Difficulté": "difficile", "Combats entre joueurs": "oui", "Accès": "sur liste blanche", "Places": "20", "Mémoire": "10G"},
  "mot_de_passe": "", "adresses": {"maison": "10.20.0.10:25565", "exterieur": "mc1.hikari-no-sekai.fr:25565"},
  "joueurs": {"nombre": 0, "max": 20}, "demande": null, "droits": {"voir": true, "demander": false, "valider": false, "piloter": false},
  "recette": {"revision": "8ba428124be54a04", "url": "/api/jeux/v1/serveurs/minecraft-hikari/client"}},
 {"cle": "palworld", "nom": "Palworld", "jeu": "palworld", "jeu_nom": "Palworld", "description": "Le serveur Palworld de la maison.",
  "image": "/static/serveurs/palworld.png", "statut": "arrete", "depuis": null, "version": "", "motd": "",
  "caracteristiques": {"Places": "32", "Difficulté": "normale"}, "mot_de_passe": "exemple",
  "adresses": {"maison": "10.20.0.10:8211", "exterieur": "pal-1.ecto1.me:8211"},
  "joueurs": {"nombre": null, "max": null}, "demande": {"id": 1, "cree_le": "2026-11-29T17:43:35+01:00", "mienne": true},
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
    let mut c: Cache = serde_json::from_slice(&std::fs::read(f).ok()?).ok()?;
    // Une liste gardée avant la 4.16.1 n'a pas de `jeu_nom` : la même règle qu'à la lecture.
    for s in &mut c.serveurs {
        if s.jeu_nom.trim().is_empty() {
            s.jeu_nom = nom_du_jeu(None, &s.jeu);
        }
    }
    Some(c)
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

/// SV2 : la dernière liste lue EN LIGNE, par dossier de session, SANS secrets (`sans_secrets`) : ce qui sert à vérifier
/// un geste (clé, droits, demande). Posée sous le verrou de la session vivante ; oubliée avec le compte (`oublier_compte`).
static DERNIERE_LISTE: std::sync::Mutex<std::collections::BTreeMap<PathBuf, Vec<Serveur>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// Oublie la liste gardée en mémoire pour ce dossier (le compte du jeton a changé : comme le fichier).
pub fn oublier_compte(dossier_session: &Path) {
    DERNIERE_LISTE.lock().unwrap_or_else(|e| e.into_inner()).remove(dossier_session);
}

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
                {
                    // Sous le verrou de la session VIVANTE (comme `garder_fichier`) : jamais pour un compte remplacé.
                    let _vivante = s.verrou_vivant()?;
                    DERNIERE_LISTE.lock().unwrap_or_else(|e| e.into_inner()).insert(s.dossier.clone(), cache.serveurs.clone());
                }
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
                oublier_compte(&s.dossier);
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

// --- SV2 : demander, valider, refuser, annuler un démarrage (contrat 1.56, réponse au besoin 64) ---
//
// Aucun état local : seulement « en cours » pendant le POST (côté interface), puis la liste est relue (Firehouse relit
// `demande` à chaque GET). Aucun réessai : une panne de réseau ou un délai dépassé = résultat INCONNU, jamais renvoyé.
// Le journal ne dit que la clé, le numéro de la demande, le geste et le code : jamais le demandeur ni un motif.

/// Le geste sur une demande en attente (liste FERMÉE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Geste {
    Valider,
    Refuser,
    Annuler,
}

impl Geste {
    /// Lu depuis l'interface : tout autre mot est refusé.
    pub fn lire(mot: &str) -> Option<Geste> {
        match mot {
            "valider" => Some(Geste::Valider),
            "refuser" => Some(Geste::Refuser),
            "annuler" => Some(Geste::Annuler),
            _ => None,
        }
    }

    /// Le mot de la route (et du journal).
    pub fn mot(self) -> &'static str {
        match self {
            Geste::Valider => "valider",
            Geste::Refuser => "refuser",
            Geste::Annuler => "annuler",
        }
    }
}

/// Le motif d'un refus : 300 caractères au plus (Firehouse coupe aussi, sans erreur).
pub const MOTIF_MAX: usize = 300;

/// Le message d'un résultat INCONNU (panne de réseau, délai dépassé, réponse illisible, 5xx) : jamais renvoyé seul.
pub const INCONNU: &str = "Je ne sais pas si c'est parti : la liste est relue.";
/// Un 404 sur ces routes.
pub const DISPARU: &str = "Ce serveur ou cette demande n'existe plus : la liste est relue.";

/// Le motif saisi, prêt à partir : sans espaces autour, coupé à 300 caractères ; vide → aucun (pas de clé `motif`).
pub fn motif_a_envoyer(motif: Option<&str>) -> Option<String> {
    let m: String = motif?.trim().chars().take(MOTIF_MAX).collect();
    let m = m.trim_end().to_string();
    (!m.is_empty()).then_some(m)
}

/// Un texte servi par Firehouse (motif, `detail`), borné pour l'écran : jamais un chemin d'API (`/api/…` retiré, comme
/// `motif_du_serveur`), 300 caractères au plus puis « … » ; vide → rien.
fn texte_servi_borne(t: &str) -> Option<String> {
    let propre: String = t.split_whitespace().filter(|m| !m.starts_with("/api/")).collect::<Vec<_>>().join(" ");
    if propre.is_empty() {
        return None;
    }
    if propre.chars().count() > MOTIF_MAX {
        let mut c: String = propre.chars().take(MOTIF_MAX).collect();
        c = c.trim_end().to_string();
        c.push('…');
        return Some(c);
    }
    Some(propre)
}

/// Ce que rend « demander » à l'interface.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ResultatDemande {
    /// Avancé ou admin : le démarrage est lancé tout de suite (pas de demande).
    pub demarre: bool,
    pub demande: Option<i64>,
    /// Une demande était déjà en attente (la sienne ou celle d'un autre) : `motif` le dit.
    pub deja: bool,
    pub motif: Option<String>,
}

/// Ce que rend un geste (`etat` : « demarree », « refusee » ; rien pour annuler).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ResultatGeste {
    pub etat: Option<String>,
}

/// Lit la réponse d'un POST de SV2 : l'objet servi si c'est un succès ; sinon l'erreur ET ce que le journal en dit
/// (« refus 400 », « résultat inconnu »…, jamais le texte servi).
fn lire_geste(r: Resultat<(u16, Vec<u8>)>) -> Result<Value, (Erreur, String)> {
    let inconnu = || (Erreur::Reseau(INCONNU.into()), "résultat inconnu".to_string());
    let (statut, octets) = match r {
        Ok(x) => x,
        // Panne de réseau ou délai dépassé : la demande a pu partir.
        Err(Erreur::Reseau(_) | Erreur::Serveur(_)) => return Err(inconnu()),
        // La version du contrat se lit dans la RÉPONSE : le POST a pu être exécuté par Firehouse.
        Err(Erreur::Version(m)) => return Err((Erreur::Version(format!("{m} La liste est relue.")), "résultat inconnu".into())),
        Err(e) => return Err((e, "refus".into())),
    };
    let detail = || crate::firehouse::motif_du_serveur(&octets).and_then(|d| texte_servi_borne(&d));
    if !(200..300).contains(&statut) {
        let e = match statut {
            401 => crate::firehouse::erreur_du_statut(401, &octets),
            404 => Erreur::Introuvable(DISPARU.into()),
            429 => Erreur::Refus("Firehouse reçoit beaucoup de demandes en ce moment : réessaie dans une minute.".into()),
            400..=499 => Erreur::Refus(detail().unwrap_or_else(|| format!("Firehouse a refusé (code {statut})."))),
            // 5xx (ou autre) : Firehouse a pu agir avant de tomber.
            _ => return Err(inconnu()),
        };
        return Err((e, format!("refus {statut}")));
    }
    let v: Value = match serde_json::from_slice::<Value>(&octets) {
        Ok(v) if v.is_object() => v,
        _ => return Err(inconnu()),
    };
    if v["ok"].as_bool() == Some(false) {
        return Err((Erreur::Refus(detail().unwrap_or_else(|| "Firehouse a refusé.".into())), format!("refus {statut}")));
    }
    Ok(v)
}

/// Le résultat d'un « demander » réussi. Une forme sans démarrage NI numéro de demande n'est pas du contrat : inconnu.
fn resultat_demande(v: &Value) -> Result<ResultatDemande, (Erreur, String)> {
    let r = ResultatDemande {
        demarre: v["demarre"].as_bool().unwrap_or(false),
        demande: v["demande"].as_i64().filter(|n| *n > 0),
        deja: v["deja"].as_bool().unwrap_or(false),
        motif: v["motif"].as_str().and_then(texte_servi_borne),
    };
    if !r.demarre && r.demande.is_none() {
        return Err((Erreur::Reseau(INCONNU.into()), "résultat inconnu".into()));
    }
    Ok(r)
}

/// Ce que le journal dit d'un « demander » réussi.
fn journal_demande(r: &ResultatDemande) -> String {
    match (r.demarre, r.deja, r.demande) {
        (true, _, _) => "démarré".into(),
        (false, true, Some(id)) => format!("déjà en attente {id}"),
        (false, _, Some(id)) => format!("demande {id}"),
        _ => "résultat inconnu".into(),
    }
}

/// Un `etat` servi n'est gardé (et journalisé) que s'il a la forme d'un mot du contrat (« demarree », « refusee »).
fn etat_sur(e: &str) -> bool {
    !e.is_empty() && e.len() <= 32 && e.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

fn session_perimee() -> Erreur {
    Erreur::Perimee("Le profil ou son jeton a changé : rien n'est montré (la liste est relue).".into())
}

impl Noyau {
    /// La dernière liste lue par CE profil (celle que la personne a vue), pour vérifier un geste AVANT de l'envoyer :
    /// celle gardée en mémoire (juste après la lecture, même si le fichier n'a pas pu s'écrire), sinon le fichier.
    fn liste_vue(&self, dossier_session: &Path) -> Vec<Serveur> {
        let memoire = DERNIERE_LISTE.lock().unwrap_or_else(|e| e.into_inner()).get(dossier_session).cloned();
        memoire.or_else(|| lire_cache(dossier_session).map(|c| c.serveurs)).unwrap_or_default()
    }

    /// « Demander à l'allumer » (ou « Allumer » pour un avancé/admin) : `POST /serveurs/{cle}/demander`. `profil` : celui
    /// qui a vu la liste — refusé sans rien envoyer si un autre profil est ouvert. Refusé aussi sans envoyer si la
    /// dernière liste de ce profil ne donne pas `droits.demander` à cette clé. Aucun réessai.
    pub async fn serveur_demander(&self, profil: &str, cle: &str) -> Resultat<ResultatDemande> {
        if !cle_sure(cle) {
            return Err(Erreur::Refus("Ce serveur n'est pas reconnu.".into()));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(session_perimee());
        }
        if !self.liste_vue(&s.dossier).iter().any(|x| x.cle == cle && x.droits.demander) {
            return Err(Erreur::Refus("Ce serveur ne peut pas être demandé maintenant : la liste est relue.".into()));
        }
        let lu = lire_geste(s.source.serveur_demander(cle).await).and_then(|v| resultat_demande(&v));
        // Le geste a eu lieu : il est écrit au journal même si la session a changé entre-temps.
        let issue = match &lu {
            Ok(r) => journal_demande(r),
            Err((_, j)) => j.clone(),
        };
        self.journaliser(&format!("serveurs : demander {cle} → {issue}"));
        if s.est_perimee() {
            return Err(session_perimee());
        }
        lu.map_err(|(e, _)| e)
    }

    /// Valider, refuser ou annuler la demande `id` : `POST /serveurs/demandes/{id}/{geste}`. Refusé sans rien envoyer si
    /// un autre profil est ouvert, ou si la dernière liste de ce profil n'a pas cette demande avec le droit voulu
    /// (`droits.valider` pour valider ou refuser ; `demande.mienne` pour annuler). `motif` : refuser seulement (coupé à
    /// 300 caractères ; vide → aucun). Aucun réessai.
    pub async fn serveur_demande_geste(&self, profil: &str, id: i64, geste: Geste, motif: Option<&str>) -> Resultat<ResultatGeste> {
        if id <= 0 {
            return Err(Erreur::Refus("Cette demande n'est pas reconnue.".into()));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(session_perimee());
        }
        let liste = self.liste_vue(&s.dossier);
        let Some((serveur, demande)) = liste.iter().find_map(|x| x.demande.as_ref().filter(|d| d.id == Some(id)).map(|d| (x, d))) else {
            return Err(Erreur::Refus("Cette demande n'est plus en attente : la liste est relue.".into()));
        };
        let permis = match geste {
            Geste::Valider | Geste::Refuser => serveur.droits.valider,
            Geste::Annuler => demande.mienne,
        };
        if !permis {
            return Err(Erreur::Refus("Tu ne peux pas faire ça pour cette demande.".into()));
        }
        let cle = serveur.cle.clone();
        let motif = if geste == Geste::Refuser { motif_a_envoyer(motif) } else { None };
        let lu = lire_geste(s.source.serveur_demande_geste(id, geste, motif.as_deref()).await)
            .map(|v| ResultatGeste { etat: v["etat"].as_str().map(str::trim).filter(|e| etat_sur(e)).map(String::from) });
        let issue = match &lu {
            Ok(r) => r.etat.clone().unwrap_or_else(|| "ok".into()),
            Err((_, j)) => j.clone(),
        };
        self.journaliser(&format!("serveurs : {} demande {id} ({cle}) → {issue}", geste.mot()));
        if s.est_perimee() {
            return Err(session_perimee());
        }
        lu.map_err(|(e, _)| e)
    }
}

// --- SV3 : éteindre, redémarrer un serveur (admin ; contrat 1.56, réponse au besoin 65) ---
//
// La réponse de Firehouse ATTEND la fin du geste (arrêt 10 à 40 s, plafonds 120 s de sauvegarde + 180 s d'arrêt ;
// redémarrage 15 à 50 s) : un délai à part (`DELAI_PILOTAGE`), jamais celui de `brute`. Pendant le geste, la liste sert
// encore l'état d'avant : l'interface montre « Il s'arrête… » en local. Arrêter un serveur arrêté répond 200 sans
// erreur : rien ne part si la dernière liste vue ne le dit pas `en_ligne` ou `demarre` avec `droits.piloter`. « Allumer »
// reste le `demander` de SV2 : `demarrer` n'est JAMAIS envoyé par Frogtend. Aucun réessai ; journal : clé et code.

/// Le délai d'un pilotage : le pire cas annoncé par Firehouse, un REDÉMARRAGE (120 s de sauvegarde + 180 s d'arrêt +
/// 90 s de démarrage = 390 s), et une marge de 30 s. Le proxy public garde la connexion 3600 s.
pub const DELAI_PILOTAGE: std::time::Duration = std::time::Duration::from_secs(420);

/// Un geste de pilotage (liste FERMÉE) : `demarrer` n'en fait pas partie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pilotage {
    Arreter,
    Redemarrer,
}

impl Pilotage {
    /// Lu depuis l'interface : tout autre mot (dont `demarrer`) est refusé.
    pub fn lire(mot: &str) -> Option<Pilotage> {
        match mot {
            "arreter" => Some(Pilotage::Arreter),
            "redemarrer" => Some(Pilotage::Redemarrer),
            _ => None,
        }
    }

    /// Le mot de la route, de la réponse (`geste`) et du journal.
    pub fn mot(self) -> &'static str {
        match self {
            Pilotage::Arreter => "arreter",
            Pilotage::Redemarrer => "redemarrer",
        }
    }

    /// Le résultat INCONNU propre à ce geste (panne, réponse illisible ou hors contrat, 5xx).
    pub fn inconnu(self) -> &'static str {
        match self {
            Pilotage::Arreter => "Je ne sais pas si le serveur s'est arrêté : la liste est relue.",
            Pilotage::Redemarrer => "Je ne sais pas si le serveur a redémarré : la liste est relue.",
        }
    }

    /// Le délai dépassé : Firehouse travaille peut-être encore.
    pub fn delai_depasse(self) -> &'static str {
        match self {
            Pilotage::Arreter => "Firehouse n'a pas encore répondu ; l'arrêt continue peut-être. La liste est relue.",
            Pilotage::Redemarrer => "Firehouse n'a pas encore répondu ; le redémarrage continue peut-être. La liste est relue.",
        }
    }
}

/// Un 404 « geste inconnu » servi par Firehouse : les deux versions ne s'entendent pas sur ce geste.
pub const GESTE_INCONNU: &str = "Cette version de Frogtend et Firehouse ne s'entendent pas sur ce geste.";

/// Ce que rend un pilotage réussi : le geste confirmé par Firehouse.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ResultatPilotage {
    pub geste: String,
}

/// Les statuts où un serveur peut être éteint ou redémarré.
fn pilotable(statut: &str) -> bool {
    matches!(statut, "en_ligne" | "demarre")
}

/// Lit la réponse d'un pilotage : `lire_geste` (mêmes erreurs que SV2), puis succès SEULEMENT si `geste` servi est le
/// mot envoyé ; sinon, ou pour un résultat inconnu, le texte propre au geste (et au délai dépassé).
fn lire_pilotage(r: Resultat<(u16, Vec<u8>)>, p: Pilotage) -> Result<ResultatPilotage, (Erreur, String)> {
    let inconnu = || (Erreur::Reseau(p.inconnu().into()), "résultat inconnu".to_string());
    match &r {
        // La connexion n'a pas pu s'établir : SÛR que rien n'est parti.
        Err(Erreur::Reseau(m)) if m == crate::firehouse::NON_ENVOYE => {
            return Err((Erreur::Reseau(crate::firehouse::NON_ENVOYE.into()), "non envoyé".into()));
        }
        Err(Erreur::Reseau(m)) if m == crate::firehouse::DELAI_DEPASSE => {
            return Err((Erreur::Reseau(p.delai_depasse().into()), "résultat inconnu".into()));
        }
        // Firehouse ne connaît pas le geste (une autre version) : jamais « ce serveur n'existe plus ».
        Ok((404, octets)) if crate::firehouse::motif_du_serveur(octets).is_some_and(|d| d.trim() == "geste inconnu") => {
            return Err((Erreur::Introuvable(GESTE_INCONNU.into()), "refus 404".into()));
        }
        _ => {}
    }
    let v = match lire_geste(r) {
        Ok(v) => v,
        Err((Erreur::Reseau(m), _)) if m == INCONNU => return Err(inconnu()),
        Err(e) => return Err(e),
    };
    if v["geste"].as_str() != Some(p.mot()) {
        return Err(inconnu());
    }
    Ok(ResultatPilotage { geste: p.mot().into() })
}

/// Les pilotages EN COURS, par (dossier de session, clé) : un 2e geste sur le même serveur est refusé tant que le
/// premier n'a pas eu sa réponse. Rangé par dossier de session (jamais un état commun à deux profils ou à deux tests).
static PILOTAGES_EN_COURS: std::sync::Mutex<std::collections::BTreeSet<(PathBuf, String)>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// La garde d'un pilotage en cours : libérée à sa destruction, quoi qu'il arrive (réponse, erreur, abandon).
struct GardePilotage((PathBuf, String));

impl GardePilotage {
    fn prendre(dossier: &Path, cle: &str) -> Option<GardePilotage> {
        let k = (dossier.to_path_buf(), cle.to_string());
        // Le verrou est RENDU avant de fabriquer la garde : une garde refusée (détruite aussitôt) reprendrait sinon le
        // verrou encore tenu (interblocage) et retirerait la clé du geste en cours.
        let pris = PILOTAGES_EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).insert(k.clone());
        if pris {
            Some(GardePilotage(k))
        } else {
            None
        }
    }
}

impl Drop for GardePilotage {
    fn drop(&mut self) {
        PILOTAGES_EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

impl Noyau {
    /// « Éteindre » ou « Redémarrer » (admin) : `POST /serveurs/{cle}/{arreter|redemarrer}`. Refusé SANS rien envoyer
    /// si un autre profil est ouvert, si la dernière liste de ce profil ne donne pas `droits.piloter` à cette clé avec un
    /// statut `en_ligne` ou `demarre`, ou si un geste est déjà en cours sur ce serveur. Attend la fin du geste
    /// (`DELAI_PILOTAGE`) ; journal toujours écrit (clé et code) ; aucun réessai.
    pub async fn serveur_piloter(&self, profil: &str, cle: &str, p: Pilotage) -> Resultat<ResultatPilotage> {
        if !cle_sure(cle) {
            return Err(Erreur::Refus("Ce serveur n'est pas reconnu.".into()));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(session_perimee());
        }
        if !self.liste_vue(&s.dossier).iter().any(|x| x.cle == cle && x.droits.piloter && pilotable(&x.statut)) {
            return Err(Erreur::Refus("Ce serveur ne peut pas être éteint ni redémarré maintenant : la liste est relue.".into()));
        }
        let Some(_garde) = GardePilotage::prendre(&s.dossier, cle) else {
            return Err(Erreur::Refus("Un geste est déjà en cours sur ce serveur.".into()));
        };
        let lu = lire_pilotage(s.source.serveur_piloter(cle, p).await, p);
        // Le geste a eu lieu : il est écrit au journal même si la session a changé entre-temps (jamais le `detail`).
        let issue = match &lu {
            Ok(_) => "fait".to_string(),
            Err((_, j)) => j.clone(),
        };
        self.journaliser(&format!("serveurs : {} {cle} → {issue}", p.mot()));
        if s.est_perimee() {
            return Err(session_perimee());
        }
        lu.map_err(|(e, _)| e)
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
        brut_de(REEL, quoi)
    }

    fn brut_de(source: &str, quoi: &str) -> String {
        // La clé suivie d'un objet (des espaces permis avant l'accolade) : `"valider":true` des droits ne compte pas.
        let motif = format!("\"{quoi}\":");
        let debut = source
            .match_indices(&motif)
            .map(|(i, _)| i + motif.len())
            .map(|i| i + (source.len() - i - source[i..].trim_start().len()))
            .find(|&i| source[i..].starts_with('{'))
            .expect("clé absente du fichier réel");
        let (mut niveau, mut chaine, mut echappe) = (0i32, false, false);
        for (i, c) in source[debut..].char_indices() {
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
                        return source[debut..=debut + i].to_string();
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
        assert_eq!((l.serveurs[0].jeu.as_str(), l.serveurs[0].jeu_nom.as_str()), ("minecraft", "Minecraft"));
        let p = &l.serveurs[1];
        assert_eq!(p.demande.as_ref().map(|d| (d.id, d.mienne)), Some((Some(1), true)), "une demande à soi : « Annuler ma demande »");
        // Les gestes du mode simulé, sous la forme réelle.
        let r = n.serveur_demander(&id, "palworld").await.unwrap();
        assert_eq!((r.demarre, r.demande, r.deja), (false, Some(1), false));
        assert_eq!(n.serveur_demande_geste(&id, 1, Geste::Annuler, None).await.unwrap(), ResultatGeste { etat: None });
        assert!(matches!(n.serveur_demande_geste(&id, 1, Geste::Valider, None).await, Err(Erreur::Refus(_))), "pas le droit de valider");
    }

    // --- SV2 : demander, valider, refuser, annuler ---

    /// Les corps BRUTS des vraies routes (Firehouse 4.16.1, besoin 64), recopiés mot pour mot.
    const DEMANDES: &str = include_str!("serveurs_demandes_exemple_reel.json");

    fn corps(quoi: &str) -> Vec<u8> {
        brut_de(DEMANDES, quoi).into_bytes()
    }

    /// La liste (`GET /serveurs`) du fichier réel : `liste_admin` telle quelle, ou avec la demande et les droits d'un
    /// autre grade (champs bruts du même fichier).
    fn liste(demande: Option<&str>, droits: Option<&str>) -> String {
        let mut s: Value = serde_json::from_str(&brut_de(DEMANDES, "liste_admin")).unwrap();
        if let Some(d) = demande {
            s["demande"] = serde_json::from_str(&brut_de(DEMANDES, d)).unwrap();
        }
        if let Some(d) = droits {
            s["droits"] = serde_json::from_str(&brut_de(DEMANDES, d)).unwrap();
        }
        json!({"ok": true, "serveurs": [s]}).to_string()
    }

    #[test]
    fn la_liste_reelle_avec_une_demande_selon_le_grade() {
        let l = lire_reponse(liste(None, None).as_bytes()).unwrap();
        let m = &l[0];
        assert_eq!((m.jeu.as_str(), m.jeu_nom.as_str(), m.statut.as_str()), ("minecraft", "Minecraft", "arrete"));
        assert_eq!(m.demande, Some(Demande { id: Some(1), cree_le: date_firehouse("2026-11-29T16:43:35Z", false), mienne: false, demandeur: Some("zoe".into()) }));
        assert_eq!(m.droits, Droits { voir: true, demander: true, valider: true, piloter: true });
        assert_eq!((m.version.clone(), m.motd.clone(), m.depuis), (None, None, None), "arrêté : vides servis");
        let auteur = &lire_reponse(liste(Some("demande_mineur_auteur"), Some("droits_mineur")).as_bytes()).unwrap()[0];
        assert_eq!(auteur.demande.as_ref().map(|d| (d.mienne, d.demandeur.clone())), Some((true, None)));
        assert!(!auteur.droits.valider && auteur.droits.demander);
        let autre = &lire_reponse(liste(Some("demande_autre_mineur"), Some("droits_mineur")).as_bytes()).unwrap()[0];
        assert_eq!(autre.demande.as_ref().map(|d| (d.mienne, d.demandeur.clone())), Some((false, None)));
    }

    #[test]
    fn la_derniere_demande_traitee_se_lit_avec_tolerance() {
        // L'extrait BRUT réel de la 4.17.0 : `null` sur les deux serveurs.
        let tout: Value = serde_json::from_str(DEMANDES).unwrap();
        let reel_4_17 = json!({"ok": true, "serveurs": tout["liste_4_17_0"]}).to_string();
        let l = lire_reponse(reel_4_17.as_bytes()).unwrap();
        assert_eq!(l.len(), 2);
        assert!(l.iter().all(|s| s.derniere_demande.is_none() && s.demande.is_none()));
        // La forme des tests de Firehouse.
        let d = lire_derniere_demande(&serde_json::from_str(&brut_de(DEMANDES, "derniere_demande_refusee")).unwrap()).unwrap();
        assert_eq!(d, DerniereDemande { id: Some(7), etat: "refusee".into(), motif: Some("pas ce soir".into()), traite_le: date_firehouse("2026-11-29T19:05:12Z", false) });
        // Motif vide : aucun ; état inconnu, null, pas un objet : rien.
        assert_eq!(lire_derniere_demande(&json!({"id": 8, "etat": "echec", "motif": "", "traite_le": null})).unwrap().motif, None);
        for v in [json!({"id": 9, "etat": "perdue", "motif": "x"}), json!(null), json!("refusee"), json!({"id": 1}), json!([1])] {
            assert_eq!(lire_derniere_demande(&v), None, "{v}");
        }
        // Un motif trop long est borné.
        let long = lire_derniere_demande(&json!({"id": 1, "etat": "echec", "motif": "x".repeat(400), "traite_le": ""})).unwrap();
        assert_eq!(long.motif.unwrap().chars().count(), MOTIF_MAX + 1);
    }

    #[tokio::test]
    async fn le_motif_de_la_derniere_demande_n_est_ni_sur_le_disque_ni_au_journal() {
        const MOTIF: &str = "Motif-Du-Refus-Reconnaissable";
        let mut v: Value = serde_json::from_str(&liste(None, Some("droits_mineur"))).unwrap();
        v["serveurs"][0]["demande"] = Value::Null;
        v["serveurs"][0]["derniere_demande"] = json!({"id": 7, "etat": "refusee", "motif": MOTIF, "traite_le": "2026-11-29T20:05:12+01:00"});
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(v.to_string());
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Zoé").await;
        let l = n.serveurs().await.unwrap();
        assert_eq!(l.serveurs[0].derniere_demande.as_ref().and_then(|x| x.motif.as_deref()), Some(MOTIF), "montré à l'écran");
        let fichier = fichier_cache(&n.session().await.unwrap().dossier);
        let texte = std::fs::read_to_string(&fichier).unwrap();
        assert!(!texte.contains(MOTIF) && !texte.contains("refusee"), "{texte}");
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap_or_default();
        assert!(!journal.contains(MOTIF), "{journal}");
        // Hors ligne : rien de la dernière demande.
        n.ouvrir(&id, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        let h = n.serveurs().await.unwrap();
        assert_eq!(h.etat, "hors_ligne");
        assert_eq!(h.serveurs[0].derniere_demande, None);
    }

    #[test]
    fn le_nom_du_jeu_servi_sinon_la_cle_avec_sa_majuscule() {
        assert_eq!(nom_du_jeu(Some("Minecraft"), "minecraft"), "Minecraft");
        assert_eq!(nom_du_jeu(Some("  "), "palworld"), "Palworld");
        assert_eq!(nom_du_jeu(None, "écho"), "Écho");
        assert_eq!(nom_du_jeu(None, " "), "");
        // Firehouse 4.16.0 (sans `jeu_nom`) : la clé avec sa majuscule.
        assert_eq!(reel("mineur")[0].jeu_nom, "Minecraft");
    }

    #[test]
    fn une_liste_gardee_avant_jeu_nom_reste_lisible() {
        let d = tempfile::tempdir().unwrap();
        // La forme exacte d'un serveurs.json écrit par la version SV1 (sans `jeu_nom`).
        let ancien = r#"{"vue_le": 1795898312, "serveurs": [{"cle": "palworld", "nom": "Palworld", "jeu": "palworld",
            "description": "", "image": null, "statut": "arrete", "depuis": null, "version": null, "motd": null,
            "caracteristiques": [["Places", "32"]], "mot_de_passe": null, "a_mot_de_passe": true, "adresse": "pal-1.ecto1.me:8211",
            "joueurs": {"nombre": null, "max": null, "noms": null}, "demande": null,
            "droits": {"voir": true, "demander": true, "valider": false, "piloter": false}}]}"#;
        std::fs::write(fichier_cache(d.path()), ancien).unwrap();
        let c = lire_cache(d.path()).expect("lisible");
        assert_eq!((c.serveurs[0].jeu.as_str(), c.serveurs[0].jeu_nom.as_str()), ("palworld", "Palworld"));
    }

    #[test]
    fn les_reponses_reelles_de_demander() {
        let d = |quoi: &str| lire_geste(Ok((200, corps(quoi)))).and_then(|v| resultat_demande(&v)).unwrap();
        let r = d("demander_premiere");
        assert_eq!(r, ResultatDemande { demarre: false, demande: Some(1), deja: false, motif: Some("demande envoyée".into()) });
        assert_eq!(journal_demande(&r), "demande 1");
        let r = d("demander_deja_mienne");
        assert_eq!((r.demarre, r.demande, r.deja, r.motif.as_deref()), (false, Some(1), true, Some("une demande est déjà en attente")));
        assert_eq!(journal_demande(&r), "déjà en attente 1");
        let r = d("demander_deja_autre");
        assert_eq!(r.motif.as_deref(), Some("une demande est déjà en attente (faite par quelqu'un d'autre)"));
        let r = d("demander_valideur");
        assert_eq!(r, ResultatDemande { demarre: true, demande: None, deja: false, motif: Some("démarrage lancé".into()) });
        assert_eq!(journal_demande(&r), "démarré");
        // Une forme hors contrat (ni démarrage ni demande) : inconnu, jamais « demande envoyée ».
        let e = lire_geste(Ok((200, br#"{"ok":true,"demarre":false}"#.to_vec()))).and_then(|v| resultat_demande(&v)).unwrap_err();
        assert_eq!(e, (Erreur::Reseau(INCONNU.into()), "résultat inconnu".into()));
    }

    #[test]
    fn les_reponses_reelles_des_gestes_et_des_erreurs() {
        assert_eq!(lire_geste(Ok((200, corps("valider")))).unwrap()["etat"], "demarree");
        assert_eq!(lire_geste(Ok((200, corps("refuser")))).unwrap()["etat"], "refusee");
        assert_eq!(lire_geste(Ok((200, corps("annuler")))).unwrap(), json!({"ok": true}));
        let err = |statut: u16, quoi: &str| lire_geste(Ok((statut, corps(quoi)))).unwrap_err();
        assert_eq!(err(400, "erreur_400"), (Erreur::Refus("le serveur tourne déjà".into()), "refus 400".into()));
        assert_eq!(err(400, "erreur_400_annuler_autre").0, Erreur::Refus("aucune demande en attente à ton nom".into()));
        assert_eq!(err(403, "erreur_403"), (Erreur::Refus("accès aux serveurs de jeux non autorisé".into()), "refus 403".into()));
        assert_eq!(err(404, "erreur_404"), (Erreur::Introuvable(DISPARU.into()), "refus 404".into()));
        assert!(matches!(err(401, "erreur_401"), (Erreur::JetonRefuse(_), j) if j == "refus 401"));
        // 200 avec ok:false : un refus, avec le detail servi.
        assert_eq!(err(200, "erreur_400"), (Erreur::Refus("le serveur tourne déjà".into()), "refus 200".into()));
        // 429 : un texte neutre (jamais celui de l'assistant).
        let (e, _) = err(429, "erreur_400");
        assert!(matches!(&e, Erreur::Refus(m) if !m.contains("question") && m.contains("réessaie")), "{e:?}");
        // Résultat INCONNU : panne, délai, 5xx, réponse illisible.
        for r in [
            Err(Erreur::Reseau("Firehouse ne répond pas (délai dépassé).".into())),
            Ok((500, b"<html>".to_vec())),
            Ok((503, Vec::new())),
            Ok((200, b"<html>".to_vec())),
            Ok((200, b"[1]".to_vec())),
        ] {
            assert_eq!(lire_geste(r).unwrap_err(), (Erreur::Reseau(INCONNU.into()), "résultat inconnu".into()));
        }
    }

    #[test]
    fn le_motif_envoye_et_le_motif_servi_sont_bornes() {
        assert_eq!(motif_a_envoyer(None), None);
        assert_eq!(motif_a_envoyer(Some("")), None);
        assert_eq!(motif_a_envoyer(Some("   ")), None);
        assert_eq!(motif_a_envoyer(Some("  Pas maintenant  ")).as_deref(), Some("Pas maintenant"));
        let long = "é".repeat(400);
        assert_eq!(motif_a_envoyer(Some(&long)).unwrap().chars().count(), MOTIF_MAX);
        let servi = texte_servi_borne(&"a".repeat(500)).unwrap();
        assert_eq!(servi.chars().count(), MOTIF_MAX + 1);
        assert!(servi.ends_with('…'));
        assert_eq!(texte_servi_borne("voir /api/jeux/v1/serveurs ici").as_deref(), Some("voir ici"));
        assert_eq!(texte_servi_borne("/api/x"), None);
    }

    #[tokio::test]
    async fn demander_puis_valider_refuser_annuler_par_le_vrai_chemin_sans_rien_au_journal_de_prive() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(None, None));
        });
        let demander = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/demander").header("authorization", "Bearer jeton-test").json_body(json!({}));
            t.status(200).body(corps("demander_valideur"));
        });
        let valider = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/demandes/1/valider").json_body(json!({}));
            t.status(200).body(corps("valider"));
        });
        const MOTIF: &str = "Motif-Tres-Reconnaissable";
        let refuser_motif = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/demandes/1/refuser").json_body(json!({"motif": MOTIF}));
            t.status(200).body(corps("refuser"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let r = n.serveur_demander(&id, "minecraft-hikari").await.unwrap();
        assert!(r.demarre);
        demander.assert_hits(1);
        assert_eq!(n.serveur_demande_geste(&id, 1, Geste::Valider, Some("ignoré")).await.unwrap().etat.as_deref(), Some("demarree"));
        valider.assert_hits(1);
        assert_eq!(n.serveur_demande_geste(&id, 1, Geste::Refuser, Some(&format!("  {MOTIF}  "))).await.unwrap().etat.as_deref(), Some("refusee"));
        refuser_motif.assert_hits(1);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : demander minecraft-hikari → démarré"), "{journal}");
        assert!(journal.contains("serveurs : valider demande 1 (minecraft-hikari) → demarree"), "{journal}");
        assert!(journal.contains("serveurs : refuser demande 1 (minecraft-hikari) → refusee"), "{journal}");
        for prive in [MOTIF, "zoe", "démarrage lancé", "ecto1", "hikari-no-sekai.fr", "10.20"] {
            assert!(!journal.contains(prive), "« {prive} » ne doit pas être au journal");
        }
    }

    #[tokio::test]
    async fn refuser_sans_motif_envoie_un_objet_vide_et_un_refus_servi_est_journalise_par_son_code() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(None, None));
        });
        let vide = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/demandes/1/refuser").json_body(json!({}));
            t.status(400).body(corps("erreur_400"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        for motif in [None, Some(""), Some("   ")] {
            let e = n.serveur_demande_geste(&id, 1, Geste::Refuser, motif).await.unwrap_err();
            assert_eq!(e, Erreur::Refus("le serveur tourne déjà".into()));
        }
        vide.assert_hits(3);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : refuser demande 1 (minecraft-hikari) → refus 400"), "{journal}");
        assert!(!journal.contains("tourne déjà"));
    }

    #[tokio::test]
    async fn rien_ne_part_sans_le_droit_vu_dans_la_liste_de_ce_profil() {
        let m = MockServer::start();
        let mut l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(Some("demande_autre_mineur"), Some("droits_mineur")));
        });
        let post = m.mock(|w, t| {
            w.method(POST);
            t.status(200).body(corps("valider"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Zoé").await;
        // Rien de lu encore : rien ne part.
        assert!(matches!(n.serveur_demander(&id, "minecraft-hikari").await, Err(Erreur::Refus(_))));
        n.serveurs().await.unwrap();
        // Un mineur : ni valider ni refuser ; annuler seulement SA demande.
        for g in [Geste::Valider, Geste::Refuser, Geste::Annuler] {
            assert!(matches!(n.serveur_demande_geste(&id, 1, g, None).await, Err(Erreur::Refus(_))), "{g:?}");
        }
        // Une demande inconnue, une clé inconnue, une clé pas sûre, un numéro impossible.
        assert!(matches!(n.serveur_demande_geste(&id, 2, Geste::Annuler, None).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.serveur_demande_geste(&id, 0, Geste::Annuler, None).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.serveur_demande_geste(&id, -1, Geste::Annuler, None).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.serveur_demander(&id, "palworld").await, Err(Erreur::Refus(_))));
        for cle in ["../jeu", "minecraft-hikari/../x", "a b", ""] {
            assert!(matches!(n.serveur_demander(&id, cle).await, Err(Erreur::Refus(_))), "{cle}");
        }
        // Un autre profil que celui qui a vu la liste : refusé avant d'envoyer.
        assert!(matches!(n.serveur_demander("autre-profil", "minecraft-hikari").await, Err(Erreur::Perimee(_))));
        post.assert_hits(0);
        // Serveur allumé : `demander` servi faux → rien ne part.
        l.delete();
        let mut allume: Value = serde_json::from_str(&liste(None, Some("droits_mineur"))).unwrap();
        allume["serveurs"][0]["statut"] = json!("en_ligne");
        allume["serveurs"][0]["droits"]["demander"] = json!(false);
        l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(allume.to_string());
        });
        n.serveurs().await.unwrap();
        assert!(matches!(n.serveur_demander(&id, "minecraft-hikari").await, Err(Erreur::Refus(_))));
        post.assert_hits(0);
        l.delete();
        // L'auteur mineur annule la sienne : parti.
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(Some("demande_mineur_auteur"), Some("droits_mineur")));
        });
        n.serveurs().await.unwrap();
        n.serveur_demande_geste(&id, 1, Geste::Annuler, None).await.unwrap();
        post.assert_hits(1);
    }

    #[tokio::test]
    async fn la_liste_fraiche_permet_le_geste_meme_si_son_fichier_n_a_pas_pu_s_ecrire() {
        let m = MockServer::start();
        let mut l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(None, Some("droits_mineur")));
        });
        let post = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/demandes/1/annuler");
            t.status(200).body(corps("annuler"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Zoé").await;
        // Une première liste (demande d'un autre), gardée sur le disque.
        n.serveurs().await.unwrap();
        let fichier = fichier_cache(&n.session().await.unwrap().dossier);
        assert!(fichier.is_file());
        // Le fichier ne peut plus s'écrire (un dossier à sa place) ; la liste fraîche dit : la demande est à moi.
        std::fs::remove_file(&fichier).unwrap();
        std::fs::create_dir(&fichier).unwrap();
        l.delete();
        l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(Some("demande_mineur_auteur"), Some("droits_mineur")));
        });
        let lu = n.serveurs().await.unwrap();
        assert!(lu.serveurs[0].demande.as_ref().unwrap().mienne, "montrée à l'écran");
        assert!(fichier.is_dir(), "le fichier n'a pas été écrit");
        n.serveur_demande_geste(&id, 1, Geste::Annuler, None).await.unwrap();
        post.assert_hits(1);
        l.delete();
    }

    #[tokio::test]
    async fn une_autre_version_du_contrat_dans_la_reponse_est_un_resultat_inconnu() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(None, None));
        });
        let post = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/demander");
            t.status(200).header("X-Api-Jeux-Version", "2.0").body(corps("demander_valideur"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        match n.serveur_demander(&id, "minecraft-hikari").await {
            Err(Erreur::Version(msg)) => {
                assert!(msg.contains("contrat 2.0"), "{msg}");
                assert!(msg.ends_with("La liste est relue."), "{msg}");
            }
            autre => panic!("{autre:?}"),
        }
        post.assert_hits(1);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : demander minecraft-hikari → résultat inconnu"), "{journal}");
    }

    #[tokio::test]
    async fn une_panne_pendant_l_envoi_donne_un_resultat_inconnu_jamais_renvoye() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(Some("demande_mineur_auteur"), Some("droits_mineur")));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Zoé").await;
        n.serveurs().await.unwrap();
        // Le même profil, Firehouse injoignable : la liste vue reste celle de ce profil.
        n.ouvrir(&id, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        assert_eq!(n.serveur_demander(&id, "minecraft-hikari").await.unwrap_err(), Erreur::Reseau(INCONNU.into()));
        assert_eq!(n.serveur_demande_geste(&id, 1, Geste::Annuler, None).await.unwrap_err(), Erreur::Reseau(INCONNU.into()));
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : demander minecraft-hikari → résultat inconnu"), "{journal}");
        assert!(journal.contains("serveurs : annuler demande 1 (minecraft-hikari) → résultat inconnu"), "{journal}");
    }

    #[tokio::test]
    async fn un_profil_change_pendant_l_envoi_ne_rend_rien_mais_le_geste_est_journalise() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(None, None));
        });
        let lent = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/demander");
            t.status(200).delay(std::time::Duration::from_millis(800)).body(corps("demander_valideur"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, seb) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let autre = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        let changer = async {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            n.ouvrir(&autre, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        };
        let (r, ()) = tokio::join!(n.serveur_demander(&seb, "minecraft-hikari"), changer);
        assert!(matches!(r, Err(Erreur::Perimee(_))), "{r:?}");
        lent.assert_hits(1);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : demander minecraft-hikari → démarré"), "{journal}");
    }

    // --- SV3 : éteindre, redémarrer ---

    /// Les corps BRUTS des vraies routes de pilotage (Firehouse 4.18.0, besoin 65), recopiés mot pour mot.
    const PILOTAGE: &str = include_str!("serveurs_pilotage_exemple_reel.json");

    fn corps_pilotage(quoi: &str) -> Vec<u8> {
        brut_de(PILOTAGE, quoi).into_bytes()
    }

    /// Le texte de l'erreur SSH servi (il peut contenir une adresse de machine : jamais au journal).
    const SSH: &str = "ssh: connect to host";

    #[test]
    fn les_gestes_de_pilotage_sont_une_liste_fermee_sans_demarrer() {
        assert_eq!(Pilotage::lire("arreter"), Some(Pilotage::Arreter));
        assert_eq!(Pilotage::lire("redemarrer"), Some(Pilotage::Redemarrer));
        for autre in ["demarrer", "demander", "Arreter", "", "arreter "] {
            assert_eq!(Pilotage::lire(autre), None, "{autre}");
        }
        assert_eq!((Pilotage::Arreter.mot(), Pilotage::Redemarrer.mot()), ("arreter", "redemarrer"));
        assert!(DELAI_PILOTAGE > std::time::Duration::from_secs(120 + 180 + 90), "pire cas d'un redémarrage : 120 s + 180 s + 90 s");
        assert!(DELAI_PILOTAGE < std::time::Duration::from_secs(3600), "sous le délai du proxy public");
    }

    #[test]
    fn les_reponses_reelles_du_pilotage() {
        let lire = |statut: u16, quoi: &str, p: Pilotage| lire_pilotage(Ok((statut, corps_pilotage(quoi))), p);
        assert_eq!(lire(200, "arreter", Pilotage::Arreter).unwrap(), ResultatPilotage { geste: "arreter".into() });
        assert_eq!(lire(200, "redemarrer", Pilotage::Redemarrer).unwrap(), ResultatPilotage { geste: "redemarrer".into() });
        // Un `geste` servi qui n'est pas celui envoyé (ou absent) : résultat INCONNU, jamais « fait ».
        let inconnu = |p: Pilotage| (Erreur::Reseau(p.inconnu().into()), "résultat inconnu".to_string());
        assert_eq!(lire(200, "redemarrer", Pilotage::Arreter).unwrap_err(), inconnu(Pilotage::Arreter));
        assert_eq!(lire(200, "demarrer", Pilotage::Redemarrer).unwrap_err(), inconnu(Pilotage::Redemarrer));
        assert_eq!(lire_pilotage(Ok((200, br#"{"ok":true}"#.to_vec())), Pilotage::Arreter).unwrap_err(), inconnu(Pilotage::Arreter));
        // Les erreurs réelles : le detail servi pour un refus (montré à l'écran), le code pour le journal.
        let (e, j) = lire(400, "erreur_400_arret", Pilotage::Arreter).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.starts_with("le serveur ne s'est pas arrêté")), "{e:?}");
        assert_eq!(j, "refus 400");
        assert!(!j.contains(SSH));
        assert_eq!(lire(403, "erreur_403", Pilotage::Redemarrer).unwrap_err(), (Erreur::Refus("accès aux serveurs de jeux non autorisé".into()), "refus 403".into()));
        assert_eq!(lire(404, "erreur_404_serveur", Pilotage::Arreter).unwrap_err(), (Erreur::Introuvable(DISPARU.into()), "refus 404".into()));
        // « geste inconnu » : une autre version de Firehouse, jamais « ce serveur n'existe plus ».
        assert_eq!(lire(404, "erreur_404_geste", Pilotage::Arreter).unwrap_err(), (Erreur::Introuvable(GESTE_INCONNU.into()), "refus 404".into()));
        // Connexion impossible : rien n'est parti, et c'est dit.
        let non = lire_pilotage(Err(Erreur::Reseau(crate::firehouse::NON_ENVOYE.into())), Pilotage::Arreter).unwrap_err();
        assert_eq!(non, (Erreur::Reseau("Firehouse ne répond pas : rien n'a été envoyé.".into()), "non envoyé".into()));
        // Délai dépassé : Firehouse travaille peut-être encore ; une autre panne, 5xx, illisible : inconnu.
        let delai = lire_pilotage(Err(Erreur::Reseau(crate::firehouse::DELAI_DEPASSE.into())), Pilotage::Arreter).unwrap_err();
        assert_eq!(delai, (Erreur::Reseau("Firehouse n'a pas encore répondu ; l'arrêt continue peut-être. La liste est relue.".into()), "résultat inconnu".into()));
        let delai = lire_pilotage(Err(Erreur::Reseau(crate::firehouse::DELAI_DEPASSE.into())), Pilotage::Redemarrer).unwrap_err();
        assert!(matches!(&delai.0, Erreur::Reseau(m) if m.contains("le redémarrage continue peut-être")));
        for r in [Err(Erreur::Reseau("Impossible de joindre Firehouse.".into())), Ok((502, b"<html>".to_vec())), Ok((200, b"<html>".to_vec()))] {
            assert_eq!(lire_pilotage(r, Pilotage::Arreter).unwrap_err(), inconnu(Pilotage::Arreter));
        }
    }

    #[tokio::test]
    async fn eteindre_et_redemarrer_par_le_vrai_chemin_sans_le_detail_au_journal() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let arreter = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/arreter").header("authorization", "Bearer jeton-test").json_body(json!({}));
            t.status(200).body(corps_pilotage("arreter"));
        });
        let redemarrer = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/palworld/redemarrer").json_body(json!({}));
            t.status(400).body(corps_pilotage("erreur_400_arret"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        assert_eq!(n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter).await.unwrap().geste, "arreter");
        arreter.assert_hits(1);
        let e = n.serveur_piloter(&id, "palworld", Pilotage::Redemarrer).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(t) if t.contains(SSH)), "le detail est montré : {e:?}");
        redemarrer.assert_hits(1);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : arreter minecraft-hikari → fait"), "{journal}");
        assert!(journal.contains("serveurs : redemarrer palworld → refus 400"), "{journal}");
        for prive in ["ssh", "No route", "ne s'est pas arrêté", "…", "ecto1", "hikari-no-sekai.fr"] {
            assert!(!journal.contains(prive), "« {prive} » ne doit pas être au journal");
        }
    }

    #[tokio::test]
    async fn un_403_et_un_404_du_pilotage() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/arreter");
            t.status(403).body(corps_pilotage("erreur_403"));
        });
        m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/palworld/arreter");
            t.status(404).body(corps_pilotage("erreur_404_serveur"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        assert_eq!(n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter).await.unwrap_err(), Erreur::Refus("accès aux serveurs de jeux non autorisé".into()));
        assert_eq!(n.serveur_piloter(&id, "palworld", Pilotage::Arreter).await.unwrap_err(), Erreur::Introuvable(DISPARU.into()));
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : arreter minecraft-hikari → refus 403"), "{journal}");
        assert!(journal.contains("serveurs : arreter palworld → refus 404"), "{journal}");
    }

    #[tokio::test]
    async fn rien_ne_part_sans_piloter_ni_sur_un_serveur_arrete() {
        let m = MockServer::start();
        let mut l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste(None, None));
        });
        let post = m.mock(|w, t| {
            w.method(POST);
            t.status(200).body(corps_pilotage("arreter"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        // Rien de lu encore : rien ne part.
        assert!(matches!(n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter).await, Err(Erreur::Refus(_))));
        // Arrêté (droits.piloter servi vrai) : arrêter un serveur arrêté répondrait 200 ; rien ne part.
        n.serveurs().await.unwrap();
        for p in [Pilotage::Arreter, Pilotage::Redemarrer] {
            assert!(matches!(n.serveur_piloter(&id, "minecraft-hikari", p).await, Err(Erreur::Refus(_))), "{p:?}");
        }
        // En ligne, mais sans `piloter` (un mineur) : rien ne part.
        l.delete();
        l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("mineur"));
        });
        n.serveurs().await.unwrap();
        assert!(matches!(n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter).await, Err(Erreur::Refus(_))));
        // Un statut injoignable ou inconnu, même avec `piloter` : rien ne part.
        l.delete();
        let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
        v["serveurs"][0]["statut"] = json!("injoignable");
        v["serveurs"][1]["statut"] = json!("en_maintenance");
        l = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(v.to_string());
        });
        n.serveurs().await.unwrap();
        for cle in ["minecraft-hikari", "palworld", "inconnu", "../x", ""] {
            assert!(matches!(n.serveur_piloter(&id, cle, Pilotage::Arreter).await, Err(Erreur::Refus(_))), "{cle}");
        }
        post.assert_hits(0);
        // `demarre` (droits.piloter) : permis.
        l.delete();
        v["serveurs"][0]["statut"] = json!("demarre");
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(v.to_string());
        });
        n.serveurs().await.unwrap();
        // Un autre profil que celui qui a vu la liste : refusé avant d'envoyer.
        assert!(matches!(n.serveur_piloter("autre-profil", "minecraft-hikari", Pilotage::Arreter).await, Err(Erreur::Perimee(_))));
        post.assert_hits(0);
        n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter).await.unwrap();
        post.assert_hits(1);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert_eq!(journal.matches("serveurs : arreter").count(), 1, "les refus d'avant l'envoi ne sont pas des gestes : {journal}");
    }

    #[tokio::test]
    async fn un_second_geste_sur_le_meme_serveur_est_refuse_pendant_le_premier() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let lent = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/arreter");
            t.status(200).delay(std::time::Duration::from_millis(800)).body(corps_pilotage("arreter"));
        });
        let autre = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/palworld/redemarrer");
            t.status(200).body(corps_pilotage("redemarrer"));
        });
        let redemarrer = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/redemarrer");
            t.status(200).body(corps_pilotage("redemarrer"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let ensuite = async {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            let deuxieme = n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Redemarrer).await;
            // Un AUTRE serveur n'est pas bloqué.
            let ailleurs = n.serveur_piloter(&id, "palworld", Pilotage::Redemarrer).await;
            (deuxieme, ailleurs)
        };
        let (premier, (deuxieme, ailleurs)) = tokio::join!(n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter), ensuite);
        assert_eq!(premier.unwrap().geste, "arreter");
        assert_eq!(deuxieme.unwrap_err(), Erreur::Refus("Un geste est déjà en cours sur ce serveur.".into()));
        assert_eq!(ailleurs.unwrap().geste, "redemarrer");
        lent.assert_hits(1);
        autre.assert_hits(1);
        redemarrer.assert_hits(0);
        // Libéré à la fin : un nouveau geste part.
        n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Redemarrer).await.unwrap();
        redemarrer.assert_hits(1);
        // Libéré aussi après une erreur (Firehouse injoignable, même profil : rien n'est parti, c'est dit).
        n.ouvrir(&id, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        for _ in 0..2 {
            assert_eq!(n.serveur_piloter(&id, "minecraft-hikari", Pilotage::Arreter).await.unwrap_err(), Erreur::Reseau(crate::firehouse::NON_ENVOYE.into()));
        }
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert_eq!(journal.matches("serveurs : arreter minecraft-hikari → non envoyé").count(), 2, "{journal}");
    }

    #[tokio::test]
    async fn un_profil_change_pendant_un_pilotage_ne_rend_rien_mais_le_geste_est_journalise() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let lent = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/serveurs/minecraft-hikari/redemarrer");
            t.status(200).delay(std::time::Duration::from_millis(800)).body(corps_pilotage("redemarrer"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, seb) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let autre = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        let changer = async {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            n.ouvrir(&autre, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        };
        let (r, ()) = tokio::join!(n.serveur_piloter(&seb, "minecraft-hikari", Pilotage::Redemarrer), changer);
        assert!(matches!(r, Err(Erreur::Perimee(_))), "{r:?}");
        lent.assert_hits(1);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : redemarrer minecraft-hikari → fait"), "{journal}");
    }

    #[tokio::test]
    async fn le_mode_simule_sert_la_forme_reelle_du_pilotage() {
        let s = crate::source::Source::Simulee;
        for p in [Pilotage::Arreter, Pilotage::Redemarrer] {
            let r = s.serveur_piloter("minecraft-hikari", p).await;
            assert_eq!(lire_pilotage(r, p).unwrap().geste, p.mot());
        }
    }
}
