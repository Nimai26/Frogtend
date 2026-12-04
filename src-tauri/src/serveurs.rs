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
/// Le début du chemin de toute adresse propre à un serveur (image, recette, installeur) : le même préfixe, nommé pour
/// construire l'adresse de l'installeur (SV5).
pub const PREFIXE_SERVEURS: &str = PREFIXE_IMAGE;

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
    /// 4.41.5 : l'empreinte de l'original de l'image (24 hexa), ou `null` sans image.
    image_empreinte: Value,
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
    /// SV4 : `{revision, url}` de la recette du client (`GET /serveurs/{cle}/client`).
    recette: Value,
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
pub(crate) fn cle_sure(c: &str) -> bool {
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

/// SV4 : la forme exacte du chemin de la recette d'un serveur (jamais l'adresse servie suivie telle quelle).
pub fn chemin_recette(cle: &str) -> String {
    format!("{PREFIXE_IMAGE}{cle}/client")
}

/// SV4 : la révision de `recette {revision, url}` servie dans la liste, SEULEMENT si `url` est exactement
/// `chemin_recette(cle)` et la révision un mot sûr (lettres, chiffres, « - », « _ », 64 au plus) ; sinon rien.
fn revision_recette_sure(v: &Value, cle: &str) -> Option<String> {
    let url = v["url"].as_str()?.trim();
    let rev = v["revision"].as_str()?.trim();
    let sure = !rev.is_empty() && rev.len() <= 64 && rev.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    (url == chemin_recette(cle) && sure).then(|| rev.to_string())
}

/// Un mot sûr de révision (lettres, chiffres, « - », « _ », 64 au plus).
fn mot_de_revision(v: &Value) -> Option<String> {
    let r = v.as_str()?.trim();
    (!r.is_empty() && r.len() <= 64 && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).then(|| r.to_string())
}

/// Besoin 67 (Firehouse 4.22.1) : `revision_textes` d'une recette (liste ou corps), si c'est un mot sûr ; absente
/// (Firehouse plus ancien) ou `null` (recette illisible) → `None`.
fn revision_textes_sure(v: &Value) -> Option<String> {
    mot_de_revision(&v["revision_textes"])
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
    /// 4.41.5 (règle de Seb sur les IMAGES) : l'empreinte de l'image servie (24 hexa vérifiés), SEULEMENT avec une
    /// `image` sûre ; l'image est alors gardée sur le PC, par profil, sous cette empreinte (sans revalidation). `None`
    /// (absente, `null`, douteuse) : rien n'est gardé, l'image est relue à chaque fois. Absente d'un cache ancien.
    #[serde(default)]
    pub image_empreinte: Option<String>,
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
    /// SV4 : la révision de la recette servie dans la liste, SEULEMENT si son adresse est la forme exacte
    /// `/api/jeux/v1/serveurs/{cle}/client` de CE serveur (sinon `None` : rien n'est lu).
    #[serde(default)]
    pub recette: Option<String>,
    /// Besoin 67 (Firehouse 4.22.1) : la révision des TEXTES de la recette (`recette.revision_textes`), aux mêmes
    /// conditions que `recette` ; `None` aussi pour une liste plus ancienne qui ne la sert pas.
    #[serde(default)]
    pub recette_textes: Option<String>,
    /// SV4 : de quoi jouer au jeu de ce serveur (recette de forme Palworld : Steam installe, Steam lance), sinon `None`.
    #[serde(default)]
    pub jouer: Option<JeuServeur>,
    /// SV5 : de quoi jouer par un programme déjà installé (forme Minecraft), sinon `None`. Absent d'un cache ancien.
    #[serde(default)]
    pub programme: Option<ProgrammeServeur>,
    /// SV4 : la recette servie sort du contrat connu (action ou boutique inconnue) : refusée EN ENTIER, aucun bouton.
    #[serde(default)]
    pub recette_hors_contrat: bool,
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
    let recette = revision_recette_sure(&r.recette, &cle);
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
        image_empreinte: image_sure(&r.image, &cle).and(r.image_empreinte.as_str()).filter(|e| crate::nexus_relais::empreinte_valable(e)).map(String::from),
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
        // Sans révision lisible, la recette est illisible : la révision des textes ne compte pas non plus.
        recette_textes: recette.as_ref().and_then(|_| revision_textes_sure(&r.recette)),
        recette,
        jouer: None,
        programme: None,
        recette_hors_contrat: false,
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
/// Besoin 67 (4.22.1) : `recette {revision, revision_textes, url}` recopié de l'extrait brut réel du 30/11 (17:38).
/// SV5 (02/12) : la `revision_textes` de Minecraft est alignée sur le corps relevé de sa recette — sinon le mode simulé
/// relisait cette recette à chaque relevé. SV7 : celles de la recette réelle du 02/12 au soir
/// (`782efe79603f6d8d`, `675525c4ebd6d912`, `RECETTE_SIMULEE_MINECRAFT`).
pub const REPONSE_SIMULEE: &str = r#"{"ok": true, "serveurs": [
 {"cle": "minecraft-hikari", "nom": "Hikari no Sekai", "jeu": "minecraft", "jeu_nom": "Minecraft", "description": "Le monde de la famille, en survie.",
  "image": "/static/serveurs/minecraft.png", "statut": "en_ligne", "depuis": "2026-11-29T08:00:00", "version": "26.3",
  "motd": "Bienvenue sur Hikari no Sekai", "caracteristiques": {"Version": "26.3 (Fabric)", "Mode": "survie",
  "Difficulté": "difficile", "Combats entre joueurs": "oui", "Accès": "sur liste blanche", "Places": "20", "Mémoire": "10G"},
  "mot_de_passe": "", "adresses": {"maison": "10.20.0.10:25565", "exterieur": "mc1.hikari-no-sekai.fr:25565"},
  "joueurs": {"nombre": 0, "max": 20}, "demande": null, "droits": {"voir": true, "demander": false, "valider": false, "piloter": false},
  "recette": {"revision": "782efe79603f6d8d", "revision_textes": "675525c4ebd6d912", "url": "/api/jeux/v1/serveurs/minecraft-hikari/client"}},
 {"cle": "palworld", "nom": "Palworld", "jeu": "palworld", "jeu_nom": "Palworld", "description": "Le serveur Palworld de la maison.",
  "image": "/static/serveurs/palworld.png", "statut": "arrete", "depuis": null, "version": "", "motd": "",
  "caracteristiques": {"Places": "32", "Difficulté": "normale"}, "mot_de_passe": "exemple",
  "adresses": {"maison": "10.20.0.10:8211", "exterieur": "pal-1.ecto1.me:8211"},
  "joueurs": {"nombre": null, "max": null}, "demande": {"id": 1, "cree_le": "2026-11-29T17:43:35+01:00", "mienne": true},
  "droits": {"voir": true, "demander": true, "valider": false, "piloter": false},
  "recette": {"revision": "62e415e3fcc2a073", "revision_textes": "c423868cf20b90ae", "url": "/api/jeux/v1/serveurs/palworld/client"}}
]}"#;

/// SV4 (mode simulé) : la recette de Palworld, corps BRUT réel de `GET /serveurs/palworld/client` (Firehouse, relevé
/// recopié dans `serveurs_exemple_reel.json`, clé « palworld »), recopié mot pour mot.
pub const RECETTE_SIMULEE_PALWORLD: &str = r#"{"ok":true,"cle":"palworld","revision":"62e415e3fcc2a073","revision_textes":"c423868cf20b90ae","actions":[{"action":"installer_jeu","jeu":"Palworld","boutiques":{"steam":"1623730"}},{"action":"lancer","boutique":"steam","steam_appid":"1623730","adresse":"{adresse}","a_la_main":"dans le jeu : « Rejoindre une partie multijoueur », puis saisir l'adresse"}],"infos":{},"adresses":{"maison":"10.20.0.10:8211","exterieur":"pal-1.ecto1.me:8211"}}"#;

/// SV7 (mineur de SV6) : la recette de Minecraft du mode simulé = le corps BRUT RÉEL actuel (02/12 au soir, Firehouse
/// 4.36.0, besoin 70 servi) de `GET /serveurs/minecraft-hikari/client` (`serveurs_recette_minecraft_20261202_soir.json`,
/// jamais modifié), lu tel quel.
pub const RECETTE_SIMULEE_MINECRAFT: &str = include_str!("serveurs_recette_minecraft_20261202_soir.json");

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
        // L'id local du jeu (01/12) : toujours recalculé, jamais pris dans le fichier (hors ligne aussi).
        if let Some(j) = &mut s.jouer {
            j.id_jeu = id_jeu_local(j);
        }
        // SV5 : de même pour l'id de la partie d'un programme.
        if let Some(p) = &mut s.programme {
            p.id_jeu = Some(id_partie_serveur(&s.cle));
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

/// Les tests : pose la dernière liste vue de ce dossier de session (un serveur éteint entre-temps…).
#[cfg(test)]
pub(crate) fn poser_liste_pour_test(dossier_session: &Path, l: Vec<Serveur>) {
    DERNIERE_LISTE.lock().unwrap_or_else(|e| e.into_inner()).insert(dossier_session.to_path_buf(), l);
}

/// SV6 : la recette relue pendant une installation (Firehouse sert un autre installeur) : son programme remplace celui de
/// la liste vue de CE profil et celui de la recette gardée (même révision), pour que le prochain « ⬇ Installer » le
/// prenne — jamais un HEAD refusé en boucle. Rien de secret (empreinte, taille, version).
pub(crate) fn garder_programme_relu(s: &crate::noyau::Session, cle: &str, mut p: ProgrammeServeur) {
    p.id_jeu = Some(id_partie_serveur(cle));
    if let Some(l) = DERNIERE_LISTE.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&s.dossier) {
        for x in l.iter_mut().filter(|x| x.cle == cle) {
            x.programme = Some(p.clone());
        }
    }
    let mut g = lire_recettes(&s.dossier);
    if let Some(r) = g.get_mut(cle) {
        r.programme = Some(p);
        if let Ok(o) = serde_json::to_vec(&g) {
            let _ = s.garder_fichier(&fichier_recettes(&s.dossier), &o);
        }
    }
}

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
                let mut l = lire_reponse(&octets).ok_or_else(|| Erreur::Refus("Firehouse a envoyé une liste de serveurs illisible : rien n'est montré.".into()))?;
                // SV4 : les recettes (relues seulement quand leur révision change), avant de garder la liste.
                self.relire_recettes(&s, &mut l).await?;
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
                let _ = std::fs::remove_file(fichier_recettes(&s.dossier));
                oublier_compte(&s.dossier);
                Err(e)
            }
            Err(e) => Err(e),
        }
    }

    /// L'image d'un serveur (protocole `serveur.localhost`), SEULEMENT si la dernière liste de ce profil la donne sous
    /// la forme de l'API (`/api/jeux/v1/serveurs/…`), à la largeur voulue (arrondie à la centaine au-dessus, 100 à
    /// 1 000). Sinon, ou en cas d'échec : rien (l'interface montre un bandeau).
    ///
    /// Règle de Seb sur les IMAGES (4.41.5) : avec une `image_empreinte`, l'image est GARDÉE dans le dossier de CE profil,
    /// `images-serveurs/<cle>-<largeur>-<empreinte>.img`, et relue de là sans réseau (pas de revalidation : une
    /// empreinte changée = une image changée). La nouvelle gardée, celles de CE serveur sous une autre empreinte sont
    /// effacées (dans ce dossier seulement). Hors ligne : la même empreinte à une autre largeur, sinon rien. Sans
    /// empreinte (Firehouse plus ancien, `null`, douteuse) : relue à chaque fois, rien n'est gardé.
    /// Pas de ménage des serveurs qui ont quitté la liste : leurs images restent dans ce dossier.
    pub async fn image_serveur(&self, cle: &str, largeur: u32) -> Resultat<Option<crate::source::Image>> {
        if !cle_sure(cle) {
            return Ok(None);
        }
        let s = self.session().await?;
        let Some(serveur) = lire_cache(&s.dossier).and_then(|c| c.serveurs.into_iter().find(|x| x.cle == cle)) else {
            return Ok(None);
        };
        let Some(chemin) = serveur.image else { return Ok(None) };
        // Revérifiée ici aussi : seule la forme exacte de CE serveur part chez Firehouse.
        if chemin != chemin_image(cle) {
            return Ok(None);
        }
        let Some(route) = chemin.strip_prefix(PREFIXE) else { return Ok(None) };
        let largeur = largeur.clamp(100, 1000).div_ceil(100) * 100;
        // Revérifiée aussi (elle entre dans un nom de fichier) : 24 hexa, sinon rien n'est gardé.
        let empreinte = serveur.image_empreinte.filter(|e| crate::nexus_relais::empreinte_valable(e));
        let dossier = s.dossier.join(DOSSIER_IMAGES);
        let fichier = empreinte.as_ref().map(|e| dossier.join(nom_image(cle, largeur, e)));
        if let Some(octets) = fichier.as_ref().and_then(|f| std::fs::read(f).ok()) {
            return Ok(Some(crate::source::Image { type_contenu: None, octets }));
        }
        let recue = match s.source.image_serveur(&format!("{route}?largeur={largeur}")).await {
            Ok(r) => r,
            // Hors ligne ou serveur en panne : la même image (même empreinte) gardée à une autre largeur, sinon l'erreur.
            Err(e @ (Erreur::Reseau(_) | Erreur::Serveur(_))) => {
                let autre = empreinte.as_ref().and_then(|emp| crate::medias::autre_largeur(&dossier, &format!("{cle}-"), emp, largeur));
                return match autre {
                    Some(octets) => Ok(Some(crate::source::Image { type_contenu: None, octets })),
                    None => Err(e),
                };
            }
            Err(e) => return Err(e),
        };
        if s.est_perimee() {
            return Ok(None);
        }
        let Some((img, etag)) = recue else { return Ok(None) };
        let (Some(fichier), Some(empreinte)) = (fichier, empreinte) else { return Ok(Some(img)) };
        // Un ETag d'une AUTRE empreinte (l'image a changé depuis la liste) : montrée, jamais gardée sous la mauvaise.
        if etag.as_deref().is_some_and(|t| empreinte_de_l_etag(t) != Some(empreinte.as_str())) {
            return Ok(Some(img));
        }
        // Garder est un plus : un disque plein n'empêche pas de montrer l'image ; une session remplacée, si.
        match s.garder_fichier(&fichier, &img.octets) {
            // Relue juste avant d'effacer : une liste plus récente lue entre-temps (autre empreinte) → rien n'est effacé.
            Ok(_) if empreinte_actuelle(&s.dossier, cle).as_deref() == Some(empreinte.as_str()) => effacer_autres_empreintes(&dossier, cle, &empreinte),
            Ok(_) => {}
            Err(e @ Erreur::Perimee(_)) => return Err(e),
            Err(_) => {}
        }
        Ok(Some(img))
    }
}

/// Le dossier (dans celui du profil) où sont gardées les images des serveurs (oublié avec le compte, `Noyau::oublier`).
pub(crate) const DOSSIER_IMAGES: &str = "images-serveurs";

/// Le nom du fichier gardé d'une image de serveur.
fn nom_image(cle: &str, largeur: u32, empreinte: &str) -> String {
    format!("{cle}-{largeur}-{empreinte}.img")
}

/// L'empreinte de l'image de CE serveur dans la dernière liste gardée de ce profil (24 hexa vérifiés), sinon `None`.
fn empreinte_actuelle(dossier_session: &Path, cle: &str) -> Option<String> {
    lire_cache(dossier_session)?
        .serveurs
        .into_iter()
        .find(|x| x.cle == cle && x.image.as_deref() == Some(chemin_image(cle).as_str()))?
        .image_empreinte
        .filter(|e| crate::nexus_relais::empreinte_valable(e))
}

/// L'empreinte lue dans un ETag de `/serveurs/{cle}/image` : `"<empreinte>-hd"` ou `"<empreinte>-<largeur>"`, entre
/// guillemets (`W/` accepté) ; toute autre forme → `None`.
fn empreinte_de_l_etag(etag: &str) -> Option<&str> {
    let t = etag.trim();
    let t = t.strip_prefix("W/").unwrap_or(t);
    let t = t.strip_prefix('"')?.strip_suffix('"')?;
    let (emp, suite) = t.split_once('-')?;
    (crate::nexus_relais::empreinte_valable(emp) && (suite == "hd" || suite.parse::<u32>().is_ok())).then_some(emp)
}

/// Les images gardées de CE serveur sous une AUTRE empreinte (l'image a changé) : effacées, dans `dossier` seulement, et
/// seulement les fichiers de la forme exacte `<cle>-<largeur>-<empreinte 24 hexa>.img` (une clé qui commence comme une
/// autre, `palworld` et `palworld-2`, n'est jamais confondue : la largeur doit suivre la clé).
fn effacer_autres_empreintes(dossier: &Path, cle: &str, empreinte: &str) {
    let Ok(liste) = std::fs::read_dir(dossier) else { return };
    for e in liste.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let Some(reste) = n.strip_prefix(&format!("{cle}-")).and_then(|r| r.strip_suffix(".img")) else { continue };
        let Some((l, emp)) = reste.split_once('-') else { continue };
        let forme = !l.is_empty() && l.bytes().all(|b| b.is_ascii_digit()) && crate::nexus_relais::empreinte_valable(emp);
        if forme && emp != empreinte && e.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::remove_file(e.path());
        }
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

pub(crate) fn session_perimee() -> Erreur {
    Erreur::Perimee("Le profil ou son jeton a changé : rien n'est montré (la liste est relue).".into())
}

impl Noyau {
    /// La dernière liste lue par CE profil (celle que la personne a vue), pour vérifier un geste AVANT de l'envoyer :
    /// celle gardée en mémoire (juste après la lecture, même si le fichier n'a pas pu s'écrire), sinon le fichier.
    pub(crate) fn liste_vue(&self, dossier_session: &Path) -> Vec<Serveur> {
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

// --- SV4 : jouer au jeu d'un serveur d'après sa RECETTE (contrat 1.56, `GET /serveurs/{cle}/client`) ---
//
// Seule la forme Palworld est prise en charge : `installer_jeu` par la boutique Steam, puis `lancer` par Steam avec un
// texte `a_la_main` (aucune connexion directe connue : Frogtend lance, puis guide). La liste des actions est FERMÉE et
// lue « tout ou rien » : une action inconnue (`poser_fichiers` et `lanceur` sont réservés, donc inconnus) ou une boutique
// autre que Steam → la recette est REFUSÉE en entier. SV5 : la forme « programme » (Minecraft : exactement
// `executer_installeur` + `lancer` d'un programme, lue par `lire_forme_programme`, l'installeur JAMAIS exécuté) donne
// `RecetteLue::Programme` (lancé en place : `serveurs_minecraft`). Une autre forme connue : aucun bouton, rien n'est dit.
// La recette est relue seulement quand sa révision, ou celle de ses textes (besoin 67), change dans la liste, depuis une adresse CONSTRUITE (`cle_sure`),
// jamais l'adresse servie suivie telle quelle. Gardée PAR PROFIL (dossier de la session, sous son verrou) ; elle ne
// contient aucun secret (jamais le mot de passe, qui n'y est d'ailleurs pas servi). Journal : la clé et des mots.

/// Le fichier des recettes lues, dans le dossier de la SESSION (propre au profil).
pub const FICHIER_RECETTES: &str = "serveurs-recettes.json";
/// Un nom de jeu servi : 80 caractères au plus (au-delà, le nom du jeu de la liste).
const NOM_JEU_MAX: usize = 80;

/// De quoi jouer au jeu d'un serveur (recette de forme Palworld). Rien de secret.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct JeuServeur {
    /// Le nom du jeu (`installer_jeu.jeu`, sinon le `jeu_nom` de la liste) — jamais écrit en dur.
    pub jeu: String,
    /// La boutique qui installe et lance (« steam », la seule de SV4).
    pub boutique: String,
    /// Le numéro du jeu chez Steam, lu dans la recette (chiffres seulement, 12 au plus).
    pub appid: String,
    /// L'adresse à saisir dans le jeu : `{adresse}` remplacée par `adresses.exterieur`, vérifiée « hôte:port ».
    pub adresse: String,
    /// Ce qu'il faut faire à la main dans le jeu (texte servi, borné), s'il est servi.
    pub a_la_main: Option<String>,
    /// L'id LOCAL du jeu dans la ludothèque de ce PC (`ludotheque::id_boutique`), CALCULÉ par Frogtend depuis la recette
    /// lue (jamais lu chez Firehouse) au moment de poser la recette sur le serveur (voir [`id_jeu_local`]) : la carte ne
    /// dit « ▶ En cours » que pendant la partie de CE jeu, d'où qu'elle ait été lancée (01/12). Absent d'un cache ancien.
    #[serde(default)]
    pub id_jeu: Option<i64>,
}

/// L'id local du jeu d'une recette (01/12) : seulement pour Steam et un numéro sûr ; sinon `None` (jamais deviné).
pub fn id_jeu_local(j: &JeuServeur) -> Option<i64> {
    (j.boutique == "steam" && appid_sur(&j.appid)).then(|| crate::ludotheque::id_boutique("steam", &j.appid))
}

/// SV5 : de quoi jouer au jeu d'un serveur par un PROGRAMME déjà installé sur ce PC (forme Minecraft : Prism Launcher
/// posé par Hikari-Setup.exe), lancé EN PLACE. Rien de secret : le nom du programme, ses arguments (l'adresse
/// EXTÉRIEURE, déjà montrée sur la carte), l'AppId de l'installeur (pour lire sa clé de désinstallation). Jamais un
/// dossier : il se lit EN DIRECT dans le registre (`serveurs_minecraft`), jamais gardé.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProgrammeServeur {
    /// Le nom simple du programme (`lancer.programme` = `executer_installeur.detecter_installe`), « prismlauncher.exe ».
    pub programme: String,
    /// Les arguments, `{adresse}` déjà remplacée par l'adresse extérieure vérifiée (jamais une autre accolade).
    pub arguments: Vec<String>,
    /// L'AppId (forme `{GUID}`) de l'installeur : la clé `HKCU\…\Uninstall\{appid}_is1` est CONSTRUITE depuis lui
    /// (`cle_desinstallation`). `None` : `detecter_existant` n'est pas servi — jouable, mais jamais détecté (jamais un
    /// dossier deviné).
    pub appid_existant: Option<String>,
    /// La version de l'installeur servie (SV6 : notée avec l'installation, jamais une décision sur la seule révision).
    pub version_installeur: String,
    /// L'id de la PARTIE (`ludotheque::id_boutique("serveur", cle)`), calculé par Frogtend à la pose sur le serveur
    /// (jamais lu dans un cache) : la carte ne dit « ▶ En cours » que pendant la partie de CE serveur.
    #[serde(default)]
    pub id_jeu: Option<i64>,
    /// SV6 : l'empreinte sha256 de l'installeur (64 chiffres hexadécimaux, en minuscules). Vide dans un cache ancien
    /// (lecteur 2, relu de toute façon : `LECTEUR_RECETTE`).
    #[serde(default)]
    pub sha256: String,
    /// SV6 : la taille EXACTE de l'installeur, en octets (le plafond du téléchargement).
    #[serde(default)]
    pub taille: u64,
    /// SV6 : les arguments silencieux servis, vérifiés en liste blanche (`arguments_silencieux_surs`) ; Frogtend lance
    /// ses propres paramètres (`gog_installeur::parametres_inno`), eux-mêmes dans cette liste.
    #[serde(default)]
    pub arguments_silencieux: String,
    /// SV6 : le dossier RELATIF de l'installation sous l'emplacement des jeux PC (`serveurs/minecraft-hikari`).
    #[serde(default)]
    pub dossier: String,
    /// SV6 : `/DIR="{dossier}"` exactement (sinon la recette est refusée).
    #[serde(default)]
    pub argument_dossier: String,
    /// SV6 (besoin 69) : la taille installée en OCTETS (`infos.taille_installee`), si Firehouse la sert.
    #[serde(default)]
    pub taille_installee: Option<u64>,
    /// SV6 : ce que Minecraft télécharge encore au 1er lancement (« ≈ 1,2 Go »), tiré du texte servi `taille_typique`.
    #[serde(default)]
    pub taille_typique: Option<String>,
    /// SV7 : le désinstalleur servi (`executer_installeur.desinstalleur`), seulement s'il a la forme `unins\d{3}.exe`
    /// (sinon vide : pas de rangement).
    #[serde(default)]
    pub desinstalleur: String,
    /// SV7 : ses arguments servis, chacun dans `ARGUMENTS_DESINSTALLATION_PERMIS` (sinon vide : pas de rangement) ;
    /// Frogtend pose les siens (`serveurs_rangement::parametres_desinstallation`).
    #[serde(default)]
    pub arguments_desinstallation: String,
    /// SV7 (besoin 70) : de quoi RANGER une installation existante (champs STRUCTURÉS de `infos.existant.deplacement`),
    /// seulement si TOUT est valide ; `None` sinon — jamais un refus de la recette (« ▶ Jouer » reste).
    #[serde(default)]
    pub rangement: Option<RecetteRangement>,
}

/// SV7 (besoin 70) : un élément à GARDER pendant un rangement (`deplacement.garder[]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ElementGarde {
    /// Chemin RELATIF à l'installation, séparé par « / » (`chemin_rangement_sur`).
    pub chemin: String,
    /// `sorte` = « dossier » (sinon « fichier »).
    pub dossier: bool,
    /// Un secret (`accounts.json`) : copié octet par octet, jamais lu comme texte, jamais au journal.
    pub secret: bool,
    /// `si_absent` = « refuser » : absent de l'installation, le rangement est refusé (sinon ignoré).
    pub refuser_si_absent: bool,
}

/// SV7 (besoin 70) : la méthode servie (`methode`, liste FERMÉE), ce qu'il faut garder et ce qu'il ne faut pas remettre.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RecetteRangement {
    pub garder: Vec<ElementGarde>,
    pub exclure: Vec<String>,
}

/// SV7 (besoin 70) : la seule méthode de rangement connue (liste fermée ; toute autre : pas de rangement).
pub const METHODE_RANGEMENT: &str = "sauvegarder_desinstaller_reinstaller_restaurer";

/// SV7 : les seuls arguments de désinstallation acceptés dans une recette (liste blanche).
pub(crate) const ARGUMENTS_DESINSTALLATION_PERMIS: [&str; 4] = ["/VERYSILENT", "/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

/// SV7 : un désinstalleur d'Inno Setup : `unins` + trois chiffres + `.exe` (sans casse), rien d'autre.
pub(crate) fn desinstalleur_sur(n: &str) -> bool {
    let b = n.to_ascii_lowercase();
    b.len() == 12 && b.starts_with("unins") && b.ends_with(".exe") && b.as_bytes()[5..8].iter().all(u8::is_ascii_digit)
}

/// SV7 : `arguments_desinstallation` découpé aux espaces, chaque élément dans la liste blanche, sans doublon, au moins un.
pub(crate) fn arguments_desinstallation_surs(t: &str) -> bool {
    let mut vus: Vec<&str> = Vec::new();
    for a in t.split_whitespace() {
        if !ARGUMENTS_DESINSTALLATION_PERMIS.contains(&a) || vus.contains(&a) {
            return false;
        }
        vus.push(a);
    }
    !vus.is_empty()
}

/// SV7 (besoin 70) : un chemin relatif servi dans `garder` ou `exclure` — séparé par « / » seulement (jamais « \ »), ni
/// absolu, ni « .. », ni « : » (`dossier_relatif_sur`), pas vide, pas de « / » au bout.
pub(crate) fn chemin_rangement_sur(c: &str) -> bool {
    !c.is_empty() && !c.contains('\\') && !c.ends_with('/') && dossier_relatif_sur(c)
}

/// SV7 : le fichier de Prism qui porte un chemin ABSOLU de Java (et l'adresse privée du pack) : jamais copié, jamais lu.
pub const INSTANCE_CFG: &str = "instances/Hikari/instance.cfg";

/// SV7 (besoin 70) : lit `infos.existant.deplacement` — `methode` EXACTEMENT `METHODE_RANGEMENT`, `garder` (1 à 64
/// éléments sûrs, sans doublon, jamais `instance.cfg` ni un dossier qui le contient), `exclure` (64 chemins sûrs au plus).
/// Tout écart : `None` (pas de rangement). JAMAIS les textes `a_garder` / `ne_pas_restaurer`.
fn rangement_servi(v: &Value) -> Option<RecetteRangement> {
    let d = &v["infos"]["existant"]["deplacement"];
    if d["methode"].as_str() != Some(METHODE_RANGEMENT) {
        return None;
    }
    let mut garder = Vec::new();
    for e in d["garder"].as_array().filter(|l| !l.is_empty() && l.len() <= 64)? {
        let chemin = e["chemin"].as_str().filter(|c| chemin_rangement_sur(c))?;
        let dossier = match e["sorte"].as_str()? {
            "dossier" => true,
            "fichier" => false,
            _ => return None,
        };
        let secret = match &e["secret"] {
            Value::Null => false,
            x => x.as_bool()?,
        };
        let refuser_si_absent = match e["si_absent"].as_str()? {
            "refuser" => true,
            "ignorer" => false,
            _ => return None,
        };
        let bas = chemin.to_ascii_lowercase();
        let cfg = INSTANCE_CFG.to_ascii_lowercase();
        if bas == cfg || cfg.starts_with(&format!("{bas}/")) || garder.iter().any(|g: &ElementGarde| g.chemin.eq_ignore_ascii_case(chemin)) {
            return None;
        }
        garder.push(ElementGarde { chemin: chemin.to_string(), dossier, secret, refuser_si_absent });
    }
    let exclure = d["exclure"].as_array().filter(|l| l.len() <= 64)?.iter().map(|x| x.as_str().filter(|c| chemin_rangement_sur(c)).map(String::from)).collect::<Option<Vec<_>>>()?;
    Some(RecetteRangement { garder, exclure })
}

/// SV5 : l'id local d'une partie jouée par le programme d'un serveur (jamais un id Steam, ni un id positif de Firehouse).
pub fn id_partie_serveur(cle: &str) -> i64 {
    crate::ludotheque::id_boutique("serveur", cle)
}

/// SV5 : la seule valeur lue dans une clé de désinstallation (liste blanche).
pub const VALEUR_EXISTANT: &str = "InstallLocation";

/// SV5 : la clé de désinstallation d'un installeur Inno pour CE compte Windows, SANS « HKCU\ » (forme lue par
/// `registre::lire_texte_hkcu`), CONSTRUITE depuis l'AppId (jamais une clé servie suivie telle quelle).
pub fn cle_desinstallation(appid: &str) -> String {
    format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{appid}_is1")
}

/// Ce que donne la lecture d'une recette.
#[derive(Debug, Clone, PartialEq)]
pub enum RecetteLue {
    /// La forme Palworld : de quoi installer et lancer.
    Jouable(JeuServeur),
    /// SV5 : la forme Minecraft (un programme installé par l'installeur de Firehouse), lancé en place.
    Programme(ProgrammeServeur),
    /// Des actions connues, mais pas d'une forme prise en charge : aucun bouton, rien n'est dit.
    NonPrise,
    /// Hors du contrat connu (action ou boutique inconnue, forme illisible) : refusée en entier.
    Refusee,
}

/// Un numéro Steam sûr (chiffres seulement, 12 au plus).
fn appid_sur(a: &str) -> bool {
    !a.is_empty() && a.len() <= 12 && a.bytes().all(|b| b.is_ascii_digit())
}

/// Une adresse « hôte:port » sûre : un nom (ou une IPv4) fait d'étiquettes de lettres, chiffres et « - » (jamais au bord),
/// 253 caractères au plus, et un port de 1 à 65535.
pub fn adresse_sure(a: &str) -> bool {
    let Some((hote, port)) = a.rsplit_once(':') else { return false };
    let port_ok = !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u32>().is_ok_and(|p| (1..=65535).contains(&p));
    let hote_ok = !hote.is_empty()
        && hote.len() <= 253
        && hote.split('.').all(|e| {
            !e.is_empty() && e.len() <= 63 && !e.starts_with('-') && !e.ends_with('-') && e.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    port_ok && hote_ok
}

/// SV5 : un nom SIMPLE de programme : « prismlauncher.exe » — ni « / », ni « \ », ni « : », ni « .. », pas de
/// caractère de contrôle, 64 caractères au plus, finit par « .exe ».
pub(crate) fn nom_programme_sur(n: &str) -> bool {
    !n.is_empty()
        && n.chars().count() <= 64
        && !n.starts_with('.')
        && !n.contains("..")
        && !n.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '%'))
        && n.to_ascii_lowercase().ends_with(".exe")
}

/// SV5 : un dossier RELATIF sûr servi par la recette (`serveurs/minecraft-hikari`, ou vide) : jamais absolu, jamais
/// « .. », ni « : », ni caractère de contrôle. SV6 (durci) : aucun morceau n'est un nom réservé de Windows (CON, NUL,
/// COM1…, même suivi d'une extension) ni ne finit par un point ou une espace (Windows les retire en silence).
pub(crate) fn dossier_relatif_sur(d: &str) -> bool {
    d.is_empty()
        || (d.chars().count() <= 200
            && !d.starts_with(['/', '\\'])
            && !d.chars().any(|c| c.is_control() || matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|' | '%'))
            && d.split(['/', '\\']).all(|s| !s.is_empty() && s != "." && s != ".." && !s.ends_with(['.', ' ']) && !nom_reserve_windows(s)))
}

/// SV6 : un nom réservé de Windows (« CON », « nul.txt », « COM1 », « lpt9.log »…), sans tenir compte de la casse.
pub(crate) fn nom_reserve_windows(morceau: &str) -> bool {
    let base = morceau.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ((base.starts_with("COM") || base.starts_with("LPT")) && base.len() == 4 && base.as_bytes()[3].is_ascii_digit())
}

/// SV6 : les seuls arguments silencieux d'Inno Setup acceptés dans une recette (liste blanche).
pub(crate) const ARGUMENTS_SILENCIEUX_PERMIS: [&str; 6] = ["/VERYSILENT", "/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/NOCANCEL"];

/// SV6 : `arguments_silencieux` découpé aux espaces, chaque élément dans la liste blanche, sans doublon, au moins un.
pub(crate) fn arguments_silencieux_surs(t: &str) -> bool {
    let mut vus: Vec<&str> = Vec::new();
    for a in t.split_whitespace() {
        if !ARGUMENTS_SILENCIEUX_PERMIS.contains(&a) || vus.contains(&a) {
            return false;
        }
        vus.push(a);
    }
    !vus.is_empty()
}

/// SV6 : le seul `argument_dossier` accepté.
pub(crate) const ARGUMENT_DOSSIER: &str = "/DIR=\"{dossier}\"";

/// SV6 : la taille au début d'un texte servi (« ≈ 1,2 Go pour une installation utilisée… » → « ≈ 1,2 Go ») ; `None`
/// si le texte ne commence pas par une taille (jamais un texte libre repris dans une phrase de Frogtend).
pub(crate) fn taille_du_texte(t: &str) -> Option<String> {
    let t = t.trim();
    let (prefixe, reste) = match t.strip_prefix('≈').or_else(|| t.strip_prefix('~')) {
        Some(r) => ("≈ ", r.trim_start()),
        None => ("", t),
    };
    let chiffres: String = reste.chars().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect();
    if chiffres.is_empty() || chiffres.len() > 8 || !chiffres.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let apres = reste[chiffres.len()..].trim_start();
    let unite = ["Ko", "Mo", "Go", "To"].into_iter().find(|u| apres.starts_with(u) && !apres[u.len()..].starts_with(|c: char| c.is_alphanumeric()))?;
    Some(format!("{prefixe}{} {unite}", chiffres.trim_end_matches(['.', ','])))
}

/// SV6 : ce qu'une installation utilisée pèse en plus (texte servi `infos.taille_typique`, sinon celui de
/// `infos.existant.deplacement`), réduit à sa taille.
fn taille_typique_servie(v: &Value) -> Option<String> {
    [&v["infos"]["taille_typique"], &v["infos"]["existant"]["deplacement"]["taille_typique"]]
        .into_iter()
        .filter_map(|x| x.as_str().filter(|t| t.chars().count() <= 300))
        .find_map(taille_du_texte)
}

/// SV5 : un AppId d'installeur Inno, forme `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` (chiffres hexadécimaux).
pub(crate) fn appid_guid_sur(a: &str) -> bool {
    let Some(dedans) = a.strip_prefix('{').and_then(|x| x.strip_suffix('}')) else { return false };
    let morceaux: Vec<&str> = dedans.split('-').collect();
    morceaux.len() == 5 && morceaux.iter().zip([8, 4, 4, 4, 12]).all(|(m, n)| m.len() == n && m.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Un champ facultatif : absent, `null`, ou conforme à `ok`.
fn facultatif(v: &Value, ok: impl Fn(&Value) -> bool) -> bool {
    v.is_null() || ok(v)
}

/// Ce que Frogtend garde de l'action `executer_installeur` validée.
struct InstalleurLu {
    detecter: String,
    version: String,
    /// SV6 : de quoi INSTALLER (sha256, taille, arguments, dossier), seulement si l'installeur passe la liste blanche ;
    /// sinon `None` — jouer reste possible (règles de SV5), seule l'installation est refusée.
    installable: Option<(String, u64, String, String)>,
}

/// SV5 : l'action `executer_installeur` a-t-elle la forme du contrat (complément du 29/11) ? Sinon `None` : la recette
/// ENTIÈRE est refusée (les règles de SV5, inchangées). SV6 (avis des experts, 02/12) : en plus, l'installation n'est
/// PRISE que si `arguments_silencieux` est en liste blanche, `argument_dossier` vaut EXACTEMENT `/DIR="{dossier}"` avec un
/// `dossier` relatif sûr et non vide, `admin` est faux et `signature` nulle (`installable`) — un écart ne coupe JAMAIS
/// « ▶ Jouer » (relecture de l'expert contrat, 02/12).
fn installeur_valide(a: &Value, cle: &str) -> Option<InstalleurLu> {
    let texte = |c: &str, max: usize| a[c].as_str().filter(|t| t.chars().count() <= max && !t.chars().any(char::is_control));
    if a["url"].as_str() != Some(format!("{PREFIXE_SERVEURS}{cle}/installeur").as_str()) {
        return None;
    }
    let version = texte("version", 64).filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)))?;
    let sha256 = a["sha256"].as_str().filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))?.to_ascii_lowercase();
    let taille = a["taille"].as_u64().filter(|t| *t > 0)?;
    let arguments = texte("arguments_silencieux", 300)?;
    let admin = a["admin"].as_bool()?;
    let detecter = a["detecter_installe"].as_str().filter(|n| nom_programme_sur(n))?;
    // Les règles de SV5 (forme seulement ; le dossier n'y est pas utilisé).
    let ok = facultatif(&a["signature"], |v| v.as_str().is_some())
        && facultatif(&a["dossier"], Value::is_string)
        && facultatif(&a["argument_dossier"], |v| v.as_str().is_some_and(|t| t.contains("{dossier}") && t.chars().count() <= 300 && !t.chars().any(char::is_control)))
        && facultatif(&a["desinstalleur"], |v| v.as_str().is_some_and(nom_programme_sur))
        && facultatif(&a["arguments_desinstallation"], |v| v.as_str().is_some_and(|t| t.chars().count() <= 300 && !t.chars().any(char::is_control)))
        && facultatif(&a["precautions"], |v| v.as_array().is_some_and(|l| l.iter().all(Value::is_string)))
        && facultatif(&a["a_confirmer"], Value::is_string);
    if !ok {
        return None;
    }
    // SV6 : l'installation, en liste blanche (jamais un installeur élevé, ni des arguments devinés).
    let dossier = a["dossier"].as_str().filter(|d| !d.is_empty() && dossier_relatif_sur(d));
    let installable = (arguments_silencieux_surs(arguments) && !admin && a["signature"].is_null() && a["argument_dossier"].as_str() == Some(ARGUMENT_DOSSIER))
        .then_some(dossier)
        .flatten()
        .map(|d| (sha256, taille, arguments.to_string(), d.to_string()));
    Some(InstalleurLu { detecter: detecter.to_string(), version: version.to_string(), installable })
}

/// SV5 : `infos.existant.detecter_existant` (réponses de la session Minecraft du 26/11). Absent : `Ok(None)` (jouable,
/// jamais détecté). Servi : la clé doit être EXACTEMENT `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\` +
/// appid + `_is1`, l'appid en forme `{GUID}`, la valeur `InstallLocation` ; sinon `Err` (recette refusée en entier).
fn detection_servie(v: &Value) -> Result<Option<String>, ()> {
    let d = &v["infos"]["existant"]["detecter_existant"];
    if d.is_null() {
        return Ok(None);
    }
    let appid = d["appid"].as_str().filter(|a| appid_guid_sur(a)).ok_or(())?;
    let attendue = format!(r"HKCU\{}", cle_desinstallation(appid));
    if d["cle_registre"].as_str() != Some(attendue.as_str()) || d["valeur"].as_str() != Some(VALEUR_EXISTANT) {
        return Err(());
    }
    Ok(Some(appid.to_string()))
}

/// SV5 : la forme « programme » — exactement `[executer_installeur, lancer {programme, arguments, dossier}]`. Tout
/// écart dans ces deux actions → `Refusee` (jamais deviné).
fn lire_forme_programme(v: &Value, cle: &str, installeur: &Value, l: &Value) -> RecetteLue {
    let Some(lu) = installeur_valide(installeur, cle) else { return RecetteLue::Refusee };
    let Some(programme) = l["programme"].as_str().filter(|p| nom_programme_sur(p) && p.eq_ignore_ascii_case(&lu.detecter)) else { return RecetteLue::Refusee };
    if !facultatif(&l["dossier"], |d| d.as_str().is_some_and(dossier_relatif_sur)) {
        return RecetteLue::Refusee;
    }
    let Some(modeles) = l["arguments"].as_array().filter(|a| a.len() <= 32) else { return RecetteLue::Refusee };
    let exterieur = v["adresses"]["exterieur"].as_str().map(str::trim).unwrap_or_default();
    let mut arguments = Vec::with_capacity(modeles.len());
    for m in modeles {
        let Some(m) = m.as_str().filter(|t| !t.is_empty() && t.chars().count() <= 256 && !t.chars().any(char::is_control)) else { return RecetteLue::Refusee };
        // Seul `{adresse}` est remplacé (TOUJOURS l'adresse extérieure, vérifiée « hôte:port ») ; toute autre accolade
        // est refusée (jamais un dossier, un compte ou une variable d'environnement).
        let a = if m.contains("{adresse}") {
            if !adresse_sure(exterieur) {
                return RecetteLue::Refusee;
            }
            m.replace("{adresse}", exterieur)
        } else {
            m.to_string()
        };
        if a.contains(['{', '}']) {
            return RecetteLue::Refusee;
        }
        arguments.push(a);
    }
    let Ok(appid_existant) = detection_servie(v) else { return RecetteLue::Refusee };
    // SV6 (besoin 69) : la taille installée, en octets, seulement si elle est servie (jamais devinée).
    // Les autres champs d'`infos` (`taille_installee_methode`, `installeur_display_version`…) ne sont pas lus : jamais un
    // refus à cause d'eux.
    let taille_installee = v["infos"]["taille_installee"].as_u64().filter(|t| *t > 0);
    // Un installeur hors liste blanche : jouable, mais les champs SV6 restent VIDES (`planifier` dit alors « pas prise »).
    // SV7 (besoin 70) : le désinstalleur et ses arguments, en liste blanche ; le rangement seulement si l'installation
    // est prise, la détection servie, le désinstalleur sûr et les champs structurés valides (sinon : jouer en place).
    let desinstalleur = installeur["desinstalleur"].as_str().filter(|n| desinstalleur_sur(n)).unwrap_or_default().to_string();
    let arguments_desinstallation = installeur["arguments_desinstallation"].as_str().filter(|t| arguments_desinstallation_surs(t)).unwrap_or_default().to_string();
    let rangement = (lu.installable.is_some() && appid_existant.is_some() && !desinstalleur.is_empty() && !arguments_desinstallation.is_empty()).then(|| rangement_servi(v)).flatten();
    let (sha256, taille, arguments_silencieux, dossier, argument_dossier) = match lu.installable {
        Some((s, t, a, d)) => (s, t, a, d, ARGUMENT_DOSSIER.to_string()),
        None => Default::default(),
    };
    RecetteLue::Programme(ProgrammeServeur {
        programme: programme.to_string(),
        arguments,
        appid_existant,
        version_installeur: lu.version,
        id_jeu: None,
        sha256,
        taille,
        arguments_silencieux,
        dossier,
        argument_dossier,
        taille_installee,
        taille_typique: taille_typique_servie(v),
        desinstalleur,
        arguments_desinstallation,
        rangement,
    })
}

/// Lit la recette BRUTE d'un serveur (`cle` : celle DEMANDÉE ; le corps doit porter la même). Tout ou rien.
pub fn lire_recette(octets: &[u8], cle: &str) -> RecetteLue {
    let Ok(v) = serde_json::from_slice::<Value>(octets) else { return RecetteLue::Refusee };
    if !v.is_object() || v["ok"].as_bool() != Some(true) || v["cle"].as_str() != Some(cle) {
        return RecetteLue::Refusee;
    }
    let Some(actions) = v["actions"].as_array() else { return RecetteLue::Refusee };
    // Ce qui est lu de chaque action connue (la forme Palworld : une installation Steam, un lancement Steam).
    let mut installer: Vec<(String, Option<String>)> = Vec::new();
    let mut lancer: Vec<&Value> = Vec::new();
    // SV5 : la forme « programme » (Minecraft) : l'installeur, et le lancement d'un programme.
    let mut installeurs: Vec<&Value> = Vec::new();
    let mut lancer_programme: Vec<&Value> = Vec::new();
    let mut autre_forme = false;
    for a in actions {
        let Some(sorte) = a.as_object().and_then(|o| o.get("action")).and_then(Value::as_str) else { return RecetteLue::Refusee };
        match sorte {
            "installer_jeu" => {
                let Some(boutiques) = a["boutiques"].as_object() else { return RecetteLue::Refusee };
                let mut steam = None;
                for (b, id) in boutiques {
                    // Une boutique autre que Steam : refusée en entier (jamais devinée).
                    let Some(id) = id.as_str().map(str::trim).filter(|i| b == "steam" && appid_sur(i)) else { return RecetteLue::Refusee };
                    steam = Some(id.to_string());
                }
                let jeu = en_texte(&a["jeu"]).filter(|j| j.chars().count() <= NOM_JEU_MAX);
                match steam {
                    Some(id) => installer.push((id, jeu)),
                    None => autre_forme = true,
                }
            }
            "lancer" => match (a.get("boutique").filter(|b| !b.is_null()), a.get("programme").filter(|p| !p.is_null())) {
                (Some(b), _) => {
                    if b.as_str() != Some("steam") || !a["steam_appid"].as_str().map(str::trim).is_some_and(appid_sur) {
                        return RecetteLue::Refusee;
                    }
                    lancer.push(a);
                }
                // SV5 : le lancement d'un programme (Minecraft).
                (None, Some(_)) => lancer_programme.push(a),
                (None, None) => return RecetteLue::Refusee,
            },
            // SV5 : l'installeur (Minecraft) — lu et validé, JAMAIS exécuté en SV5.
            "executer_installeur" => installeurs.push(a),
            // `poser_fichiers` et `lanceur` sont RÉSERVÉS (jamais produits) : refusés comme tout mot inconnu.
            _ => return RecetteLue::Refusee,
        }
    }
    // SV5 : la forme « programme ». Deux lancements, ou un mélange avec la forme Steam : incohérent, refusé.
    if !lancer_programme.is_empty() {
        if lancer_programme.len() > 1 || !lancer.is_empty() || !installer.is_empty() || autre_forme || installeurs.len() > 1 {
            return RecetteLue::Refusee;
        }
        return match installeurs.first() {
            Some(i) => lire_forme_programme(&v, cle, i, lancer_programme[0]),
            // Un programme sans son installeur : connu, pas d'une forme prise en charge.
            None => RecetteLue::NonPrise,
        };
    }
    if autre_forme || !installeurs.is_empty() || installer.len() != 1 || lancer.len() != 1 {
        return RecetteLue::NonPrise;
    }
    let (appid, jeu) = installer.remove(0);
    let l = lancer[0];
    // Deux numéros différents pour le même jeu : incohérent, refusé.
    if l["steam_appid"].as_str().map(str::trim) != Some(appid.as_str()) {
        return RecetteLue::Refusee;
    }
    // `{adresse}` = TOUJOURS l'adresse extérieure (complément du 29/11), vérifiée « hôte:port ».
    let exterieur = v["adresses"]["exterieur"].as_str().map(str::trim).unwrap_or_default();
    // Le champ `adresse` est servi (contrat, relevé réel) : absent, la recette est refusée (jamais devinée).
    let Some(modele) = l["adresse"].as_str().map(str::trim).filter(|m| !m.is_empty()) else { return RecetteLue::Refusee };
    let adresse = modele.replace("{adresse}", exterieur);
    if !adresse_sure(&adresse) {
        return RecetteLue::Refusee;
    }
    RecetteLue::Jouable(JeuServeur {
        jeu: jeu.unwrap_or_default(),
        boutique: "steam".into(),
        appid,
        adresse,
        a_la_main: l["a_la_main"].as_str().and_then(texte_servi_borne),
        // Calculé à la pose sur le serveur (`id_jeu_local`), jamais gardé comme une donnée lue.
        id_jeu: None,
    })
}

/// La version du lecteur de recettes : à AUGMENTER à chaque fois que `lire_recette` apprend une forme (SV5 : Minecraft).
/// Une recette lue par un lecteur plus ancien est relue (sinon « pas encore prise en charge » resterait figé tant que
/// Firehouse ne change pas sa révision). SV6 : 3 (l'installeur gardé : sha256, taille, arguments, dossier). SV7 : 4 (le
/// désinstalleur, ses arguments et les champs structurés du rangement, besoin 70).
pub(crate) const LECTEUR_RECETTE: u32 = 4;

/// Une recette gardée : sa révision (celle du corps reçu, sinon celle de la liste), le lecteur qui l'a lue, et ce qui
/// en a été lu.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct RecetteGardee {
    revision: String,
    /// Besoin 67 : la révision des textes de cette recette (celle du corps reçu, sinon celle de la liste) ; absente
    /// d'un cache plus ancien.
    #[serde(default)]
    revision_textes: Option<String>,
    #[serde(default)]
    lecteur: u32,
    jouer: Option<JeuServeur>,
    refusee: bool,
    /// SV5 : la forme « programme » (Minecraft) ; absente d'un cache plus ancien (lecteur 1, relu de toute façon).
    #[serde(default)]
    programme: Option<ProgrammeServeur>,
}

impl RecetteGardee {
    /// Ce qui est gardé quand rien n'est à lire pour cette révision (404, refus stable) : pas redemandé tant que la
    /// révision (ou celle des textes) ne change pas.
    fn vide(revision: &str, revision_textes: Option<&str>) -> RecetteGardee {
        RecetteGardee { revision: revision.to_string(), revision_textes: revision_textes.map(String::from), lecteur: LECTEUR_RECETTE, jouer: None, refusee: false, programme: None }
    }

    /// Cette recette gardée vaut-elle encore pour la liste servie ? Même révision, même lecteur, et — seulement si la
    /// liste sert `revision_textes` (Firehouse 4.22.1, besoin 67) — même révision des textes. Une liste plus ancienne,
    /// sans elle, garde la règle d'avant.
    fn a_jour(&self, revision: &str, revision_textes: Option<&str>) -> bool {
        self.revision == revision && self.lecteur == LECTEUR_RECETTE && revision_textes.is_none_or(|t| self.revision_textes.as_deref() == Some(t))
    }
}

/// Les recettes lues, dans le dossier de la SESSION (propre au profil, et à part en mode simulé).
pub fn fichier_recettes(dossier_session: &Path) -> PathBuf {
    dossier_session.join(FICHIER_RECETTES)
}

fn lire_recettes(dossier_session: &Path) -> std::collections::BTreeMap<String, RecetteGardee> {
    let f = fichier_recettes(dossier_session);
    if std::fs::metadata(&f).map(|m| m.len() > 1 << 20).unwrap_or(true) {
        return Default::default();
    }
    std::fs::read(f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

/// La révision servie dans le CORPS d'une recette, si c'est un mot sûr.
fn revision_du_corps(octets: &[u8]) -> Option<String> {
    let v: Value = serde_json::from_slice(octets).ok()?;
    mot_de_revision(&v["revision"])
}

/// Besoin 67 : la révision des textes servie dans le CORPS d'une recette, si c'est un mot sûr.
fn revision_textes_du_corps(octets: &[u8]) -> Option<String> {
    let v: Value = serde_json::from_slice(octets).ok()?;
    revision_textes_sure(&v)
}

/// Un mot pour le journal à la place d'une erreur (jamais le texte servi par Firehouse).
pub(crate) fn mot_erreur(e: &Erreur) -> &'static str {
    match e {
        Erreur::JetonRefuse(_) => "jeton refusé",
        Erreur::Introuvable(_) => "absente",
        Erreur::Reseau(_) => "réseau",
        Erreur::Serveur(_) => "Firehouse en panne",
        Erreur::Version(_) => "autre version",
        _ => "refus",
    }
}

/// Ce que le journal dit d'une recette lue.
fn mot_recette(r: &RecetteLue) -> &'static str {
    match r {
        RecetteLue::Jouable(_) => "jouable",
        RecetteLue::Programme(_) => "jouable sur place",
        RecetteLue::NonPrise => "pas encore prise en charge",
        RecetteLue::Refusee => "refusée",
    }
}

/// Le message quand le jeu d'un serveur ne peut pas être préparé par Frogtend.
const PAS_DE_RECETTE: &str = "Frogtend ne sait pas préparer le jeu de ce serveur : la liste est relue.";

/// Le message quand Steam n'est pas sur ce PC (rien ne se télécharge : ✅ Seb 30/11).
pub fn message_steam_absent(jeu: &str) -> String {
    format!("Il faut Steam pour jouer à {jeu} : demande à un adulte d'installer Steam et de s'y connecter.")
}

impl Noyau {
    /// SV4 : relit la recette de chaque serveur dont la révision, ou celle de ses textes (besoin 67), a changé (ou jamais lue), depuis l'adresse CONSTRUITE,
    /// puis pose sur chaque serveur ce qu'elle permet (`jouer`, `recette_hors_contrat`). Une panne (réseau, 5xx) garde la
    /// recette d'avant (réessayée au relevé suivant) ; un 404 ou un refus stable l'oublie pour cette révision ; un 401
    /// fait échouer la lecture de la liste (dit une fois, plus aucun relevé). Une version plus récente du lecteur
    /// (`LECTEUR_RECETTE`) relit tout. Rien de ce qui a été reçu n'est gardé ni rendu si la session a changé entre-temps.
    async fn relire_recettes(&self, s: &crate::noyau::Session, l: &mut [Serveur]) -> Resultat<()> {
        let avant = lire_recettes(&s.dossier);
        let mut gardees = avant.clone();
        gardees.retain(|cle, _| l.iter().any(|x| &x.cle == cle && x.recette.is_some()));
        for srv in l.iter() {
            let Some(rev) = &srv.recette else { continue };
            // Relue quand `revision` OU `revision_textes` change (besoin 67) ; une liste sans `revision_textes` : comme avant.
            let textes = srv.recette_textes.as_deref();
            if gardees.get(&srv.cle).is_some_and(|g| g.a_jour(rev, textes)) {
                continue;
            }
            let r = s.source.recette_serveur(&srv.cle).await;
            if s.est_perimee() {
                return Err(session_perimee());
            }
            match r {
                Ok(o) => {
                    let lu = lire_recette(&o, &srv.cle);
                    self.journaliser(&format!("serveurs : recette {} lue ({})", srv.cle, mot_recette(&lu)));
                    let (jouer, programme, refusee) = match lu {
                        RecetteLue::Jouable(j) => (Some(j), None, false),
                        RecetteLue::Programme(p) => (None, Some(p), false),
                        RecetteLue::NonPrise => (None, None, false),
                        RecetteLue::Refusee => (None, None, true),
                    };
                    // La révision du CORPS reçu (le cache de 20 s de Firehouse peut servir une liste en retard) : si
                    // elle diffère de celle de la liste, la recette sera relue au relevé suivant.
                    let revision = revision_du_corps(&o).unwrap_or_else(|| rev.clone());
                    // Besoin 67 : de même pour la révision des textes (celle du corps, sinon celle de la liste).
                    let revision_textes = revision_textes_du_corps(&o).or_else(|| srv.recette_textes.clone());
                    gardees.insert(srv.cle.clone(), RecetteGardee { revision, revision_textes, lecteur: LECTEUR_RECETTE, jouer, refusee, programme });
                }
                Err(e) => {
                    self.journaliser(&format!("serveurs : recette {} non lue ({})", srv.cle, mot_erreur(&e)));
                    match e {
                        // 401 : dit tout de suite (la liste s'arrête), jamais réessayé en boucle ; rien n'est gardé.
                        Erreur::JetonRefuse(_) => return Err(e),
                        // Panne passagère : la recette d'avant reste, réessayée au relevé suivant.
                        Erreur::Reseau(_) | Erreur::Serveur(_) => {}
                        // 404 (oubliée, comme la liste) ou refus stable (4xx, autre version) : rien à lire pour cette
                        // révision, et pas redemandé tant qu'elle ne change pas.
                        _ => {
                            gardees.insert(srv.cle.clone(), RecetteGardee::vide(rev, textes));
                        }
                    }
                }
            }
        }
        for srv in l.iter_mut() {
            if let Some(g) = gardees.get(&srv.cle) {
                srv.jouer = g.jouer.clone().map(|mut j| {
                    if j.jeu.trim().is_empty() {
                        j.jeu = srv.jeu_nom.clone();
                    }
                    // Toujours recalculé depuis la recette (un cache ancien ou abîmé n'en décide jamais).
                    j.id_jeu = id_jeu_local(&j);
                    j
                });
                // SV5 : l'id de la partie, toujours recalculé depuis la clé (jamais lu dans le cache).
                srv.programme = g.programme.clone().map(|mut p| {
                    p.id_jeu = Some(id_partie_serveur(&srv.cle));
                    p
                });
                srv.recette_hors_contrat = g.refusee;
            }
        }
        if gardees != avant {
            let o = serde_json::to_vec(&gardees).map_err(|e| Erreur::Disque(e.to_string()))?;
            if let Err(e) = s.garder_fichier(&fichier_recettes(&s.dossier), &o) {
                if matches!(e, Erreur::Perimee(_)) {
                    return Err(e);
                }
                self.journaliser(&format!("serveurs : recettes non gardées ({e})"));
            }
        }
        Ok(())
    }

    /// SV4 : le serveur `cle` et son jeu, tels que la dernière liste de CE profil les a montrés. Refusé si un autre
    /// profil est ouvert, ou si ce serveur n'a pas de jeu préparable.
    async fn jeu_du_serveur(&self, profil: &str, cle: &str) -> Resultat<(Serveur, JeuServeur)> {
        if !cle_sure(cle) {
            return Err(Erreur::Refus("Ce serveur n'est pas reconnu.".into()));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(session_perimee());
        }
        let srv = self.liste_vue(&s.dossier).into_iter().find(|x| x.cle == cle).ok_or_else(|| Erreur::Refus(PAS_DE_RECETTE.into()))?;
        let jeu = srv.jouer.clone().filter(|j| j.boutique == "steam" && appid_sur(&j.appid)).ok_or_else(|| Erreur::Refus(PAS_DE_RECETTE.into()))?;
        Ok((srv, jeu))
    }

    /// SV4 : l'état du jeu de ce serveur sur ce PC (Steam absent, pas installé, en téléchargement, mise à jour, prêt,
    /// déjà ouvert). `steam` : le dossier de Steam (`boutiques::dossier_steam`), lu par l'appelant. Lecture seule.
    pub async fn serveur_etat_jeu(&self, profil: &str, cle: &str, steam: Option<PathBuf>) -> Resultat<crate::boutiques::EtatAppSteam> {
        let (_, jeu) = self.jeu_du_serveur(profil, cle).await?;
        tokio::task::spawn_blocking(move || {
            crate::boutiques::etat_app_steam(steam.as_deref(), &jeu.appid, &|d: &Path| !crate::lancement::processus_du_dossier(d).is_empty())
        })
        .await
        // Jamais un état deviné (« pas installé » ferait proposer d'installer) : une erreur, l'état d'avant reste.
        .map_err(|_| Erreur::Disque("La lecture de Steam sur ce PC s'est arrêtée brutalement.".into()))
    }

    /// SV4 : prépare la partie — serveur allumé et jeu installé (`serveur_jeu_a_lancer`), puis la carte et la ligne du
    /// registre de CE jeu TOUJOURS revues (`serveur_ranger_jeu` : rien n'est écrit si rien n'a changé ; un jeu réinstallé
    /// ou déplacé par Steam retrouve son installation), puis son numéro LANÇABLE (`serveur_jeu_lancable`).
    pub async fn serveur_preparer_partie(&self, profil: &str, cle: &str, steam: Option<PathBuf>) -> Resultat<i64> {
        self.serveur_preparer_partie_ou_reprise(profil, cle, steam, false).await
    }

    /// Attente des boutiques (30/11) : comme `serveur_preparer_partie` ; `reprise` (« ▶ Reprendre la partie ») accepte un
    /// jeu déjà ouvert — `jeu_jouer` le rattrape ensuite (ou refuse s'il est déjà suivi).
    pub async fn serveur_preparer_partie_ou_reprise(&self, profil: &str, cle: &str, steam: Option<PathBuf>, reprise: bool) -> Resultat<i64> {
        let appid = self.serveur_jeu_a_lancer_ou_reprendre(profil, cle, steam.clone(), reprise).await?;
        self.serveur_ranger_jeu(profil, cle, &appid, steam).await?;
        self.serveur_jeu_lancable(profil, cle, &appid).await
    }

    /// SV4 : l'adresse `steam://install/<appid>` du jeu de ce serveur (Steam dit ensuite la taille et demande de
    /// confirmer). Refusé sans Steam, ou si le jeu est déjà installé ou en cours d'installation.
    pub async fn serveur_adresse_installation(&self, profil: &str, cle: &str, steam: Option<PathBuf>) -> Resultat<String> {
        use crate::boutiques::EtatAppSteam as E;
        let (_, jeu) = self.jeu_du_serveur(profil, cle).await?;
        let appid = jeu.appid.clone();
        let etat = tokio::task::spawn_blocking(move || crate::boutiques::etat_app_steam(steam.as_deref(), &appid, &|_: &Path| false)).await.unwrap_or(E::SteamAbsent);
        match etat {
            E::SteamAbsent => Err(Erreur::Refus(message_steam_absent(&jeu.jeu))),
            E::EnTelechargement => Err(Erreur::Refus(format!("Steam installe déjà {} : regarde sa fenêtre Téléchargements.", jeu.jeu))),
            E::PasInstalle => crate::boutiques_pc::adresse("steam", &jeu.appid, crate::boutiques_pc::Action::Installer, None)
                .ok_or_else(|| Erreur::Refus(PAS_DE_RECETTE.into())),
            _ => Err(Erreur::Refus(format!("{} est déjà installé sur ce PC.", jeu.jeu))),
        }
    }

    /// SV4 : avant de lancer — le serveur doit être allumé ou en train de démarrer (dans la dernière liste de ce profil)
    /// et le jeu installé (prêt, ou une mise à jour que Steam fera d'abord). Rend son numéro Steam.
    pub async fn serveur_jeu_a_lancer(&self, profil: &str, cle: &str, steam: Option<PathBuf>) -> Resultat<String> {
        self.serveur_jeu_a_lancer_ou_reprendre(profil, cle, steam, false).await
    }

    /// `serveur_jeu_a_lancer` ; `reprise` : un jeu déjà ouvert est accepté (il sera rattrapé, jamais relancé).
    pub async fn serveur_jeu_a_lancer_ou_reprendre(&self, profil: &str, cle: &str, steam: Option<PathBuf>, reprise: bool) -> Resultat<String> {
        use crate::boutiques::EtatAppSteam as E;
        let (srv, jeu) = self.jeu_du_serveur(profil, cle).await?;
        if !matches!(srv.statut.as_str(), "en_ligne" | "demarre") {
            return Err(Erreur::Refus("Le serveur n'est pas allumé : la liste est relue.".into()));
        }
        let appid = jeu.appid.clone();
        let etat = tokio::task::spawn_blocking(move || {
            crate::boutiques::etat_app_steam(steam.as_deref(), &appid, &|d: &Path| !crate::lancement::processus_du_dossier(d).is_empty())
        })
        .await
        .unwrap_or(E::PasInstalle);
        match etat {
            E::Pret | E::MiseAJour => Ok(jeu.appid),
            E::DejaOuvert if reprise => Ok(jeu.appid),
            E::SteamAbsent => Err(Erreur::Refus(message_steam_absent(&jeu.jeu))),
            E::DejaOuvert => Err(Erreur::Refus(format!("{} est déjà ouvert.", jeu.jeu))),
            E::EnTelechargement => Err(Erreur::Refus(format!("Steam installe encore {} : regarde sa fenêtre Téléchargements.", jeu.jeu))),
            E::PasInstalle => Err(Erreur::Refus(format!("{} n'est pas installé sur ce PC.", jeu.jeu))),
        }
    }

    /// SV4 (✅ Seb 30/11 : « Ajouter Palworld seul ») : à chaque partie, revoit la carte du jeu de ce serveur — UNE SEULE
    /// carte, `id_boutique("steam", appid)`, chez ce profil, même si son import automatique de Steam est décoché, sans
    /// toucher à ses autres jeux Steam. Le jeu est lu dans SON manifeste (`installes_steam_dossiers` : installé, dossier
    /// présent, `installdir` vérifié) ; sa ligne au registre du PC est remise à jour si son installation a changé
    /// (réinstallé, déplacé par Steam). Le profil est contrôlé avant ET après. Rend vrai si la carte a été ajoutée.
    pub async fn serveur_ranger_jeu(&self, profil: &str, cle: &str, appid: &str, steam: Option<PathBuf>) -> Resultat<bool> {
        let (_, jeu) = self.jeu_du_serveur(profil, cle).await?;
        if jeu.appid != appid {
            return Err(Erreur::Refus(PAS_DE_RECETTE.into()));
        }
        let Some(steam) = steam else { return Err(Erreur::Refus(message_steam_absent(&jeu.jeu))) };
        let a = appid.to_string();
        let lu = tokio::task::spawn_blocking(move || crate::boutiques::installes_steam_dossiers(&steam).remove(&a))
            .await
            .map_err(|_| Erreur::Disque("La lecture de Steam sur ce PC s'est arrêtée brutalement.".into()))?;
        let Some(i) = lu else {
            return Err(Erreur::Refus(format!("Frogtend ne trouve pas encore {} dans Steam sur ce PC : réessaie dans un instant.", jeu.jeu)));
        };
        let jb: crate::boutiques::JeuBoutique = serde_json::from_value(serde_json::json!({
            "id": appid, "nom": i.nom.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| jeu.jeu.clone()), "minutes": 0, "derniere": 0,
            "installe": true, "dossier": i.dossier.to_string_lossy(), "pret": i.pret,
        }))
        .map_err(|e| Erreur::Disque(e.to_string()))?;
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(session_perimee());
        }
        let ajoutee = self.ranger_un_jeu_steam(&s, &jb)?;
        if s.est_perimee() {
            return Err(session_perimee());
        }
        if ajoutee {
            self.journaliser(&format!("serveurs : jouer {cle} → carte du jeu {} ajoutée (elle seule)", crate::ludotheque::id_boutique("steam", appid)));
        }
        Ok(ajoutee)
    }

    /// SV4 : après le rangement de sa carte (`serveur_ranger_jeu`), le numéro dans la ludothèque du jeu de ce
    /// serveur, s'il est LANÇABLE par ce profil (`jeu_jouable` : le chemin normal d'un jeu Steam). Journal : la clé et
    /// le numéro.
    pub async fn serveur_jeu_lancable(&self, profil: &str, cle: &str, appid: &str) -> Resultat<i64> {
        let (_, jeu) = self.jeu_du_serveur(profil, cle).await?;
        if jeu.appid != appid {
            return Err(Erreur::Refus(PAS_DE_RECETTE.into()));
        }
        let id = crate::ludotheque::id_boutique("steam", appid);
        match self.jeu_jouable(id).await {
            Ok(_) => {
                self.journaliser(&format!("serveurs : jouer {cle} → jeu {id} prêt à lancer"));
                Ok(id)
            }
            Err(_) => {
                self.journaliser(&format!("serveurs : jouer {cle} → jeu pas trouvé sur ce PC"));
                Err(Erreur::Refus(format!("Frogtend ne trouve pas encore {} dans Steam sur ce PC : réessaie dans un instant.", jeu.jeu)))
            }
        }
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

    // --- Règle de Seb sur les IMAGES (4.41.5) : l'image d'un serveur gardée par profil sous son empreinte ---

    const EMP_A: &str = "e7c8145d8f58b8fe3e4b7628";
    const EMP_B: &str = "1c244503ffd731cf79211c3f";

    /// La liste réelle (`quoi`), avec `image_empreinte` posée sur Minecraft (la valeur JSON brute : `"…"`, `null`…).
    fn liste_avec_empreinte(quoi: &str, empreinte_json: &str) -> String {
        let image = "\"image\":\"/api/jeux/v1/serveurs/minecraft-hikari/image\"";
        let b = brut(quoi);
        assert!(b.contains(image));
        b.replacen(image, &format!("{image},\"image_empreinte\":{empreinte_json}"), 1)
    }

    fn fichiers_images(dossier_session: &Path) -> Vec<String> {
        let mut l: Vec<String> = std::fs::read_dir(dossier_session.join(DOSSIER_IMAGES))
            .map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
            .unwrap_or_default();
        l.sort();
        l
    }

    #[test]
    fn l_empreinte_n_est_lue_qu_avec_une_image_sure_et_sous_sa_forme_exacte() {
        let lire = |emp: &str| lire_reponse(liste_avec_empreinte("mineur", emp).as_bytes()).unwrap().into_iter().find(|s| s.cle == "minecraft-hikari").unwrap();
        assert_eq!(lire(&format!("\"{EMP_A}\"")).image_empreinte.as_deref(), Some(EMP_A));
        for douteuse in ["null", "\"\"", "\"E7C8145D8F58B8FE3E4B7628\"", "\"e7c8145d8f58b8fe3e4b762\"", "\"../../e7c8145d8f58b8fe3\"", "12"] {
            assert_eq!(lire(douteuse).image_empreinte, None, "{douteuse}");
        }
        // Sans image (forme vide historique `""`), l'empreinte n'est jamais gardée.
        let sans = liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")).replacen("\"image\":\"/api/jeux/v1/serveurs/minecraft-hikari/image\"", "\"image\":\"\"", 1);
        let s = lire_reponse(sans.as_bytes()).unwrap().into_iter().find(|s| s.cle == "minecraft-hikari").unwrap();
        assert_eq!((s.image, s.image_empreinte), (None, None));
        // Palworld n'en porte pas dans cette liste : rien.
        let l = lire_reponse(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")).as_bytes()).unwrap();
        assert_eq!(l.iter().find(|s| s.cle == "palworld").unwrap().image_empreinte, None);
    }

    #[test]
    fn l_empreinte_d_un_etag_se_lit_sous_ses_seules_formes_servies() {
        assert_eq!(empreinte_de_l_etag(&format!("\"{EMP_A}-hd\"")), Some(EMP_A));
        assert_eq!(empreinte_de_l_etag(&format!("W/\"{EMP_A}-640\"")), Some(EMP_A));
        for faux in [EMP_A.to_string(), format!("\"{EMP_A}\""), format!("\"{EMP_A}-x\""), "\"abc-640\"".into(), String::new()] {
            assert_eq!(empreinte_de_l_etag(&faux), None, "{faux}");
        }
    }

    #[tokio::test]
    async fn l_image_d_un_serveur_est_gardee_par_profil_et_relue_sans_reseau() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")));
        });
        let image = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image").query_param("largeur", "400");
            t.status(200).header("content-type", "image/webp").header("etag", format!("\"{EMP_A}-320\"")).body(b"RIFF0000WEBP-A");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, seb) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let dossier_seb = n.session().await.unwrap().dossier.clone();
        // 350 est arrondie à 400 : la même image, le même fichier.
        assert_eq!(n.image_serveur("minecraft-hikari", 350).await.unwrap().unwrap().octets, b"RIFF0000WEBP-A");
        assert_eq!(n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap().octets, b"RIFF0000WEBP-A");
        image.assert_hits(1);
        let attendu = format!("minecraft-hikari-400-{EMP_A}.img");
        assert_eq!(fichiers_images(&dossier_seb), [attendu.clone()]);
        assert_eq!(std::fs::read(dossier_seb.join(DOSSIER_IMAGES).join(&attendu)).unwrap(), b"RIFF0000WEBP-A");
        // Hors ligne (Firehouse injoignable) : relue depuis le disque.
        n.ouvrir(&seb, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        assert_eq!(n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap().octets, b"RIFF0000WEBP-A");
        // Un autre profil (même liste, même empreinte) ne lit jamais le fichier de Seb : il demande la sienne.
        let autre = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        n.ouvrir(&autre, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        n.serveurs().await.unwrap();
        let dossier_niece = n.session().await.unwrap().dossier.clone();
        assert_ne!(dossier_niece, dossier_seb);
        assert!(fichiers_images(&dossier_niece).is_empty());
        assert_eq!(n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap().octets, b"RIFF0000WEBP-A");
        image.assert_hits(2);
        assert_eq!(fichiers_images(&dossier_niece), [attendu.clone()]);
        // Hors ligne, un profil qui n'a pas gardé l'image n'emprunte jamais celle d'un autre.
        std::fs::remove_dir_all(dossier_niece.join(DOSSIER_IMAGES)).unwrap();
        n.ouvrir(&autre, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        assert!(matches!(n.image_serveur("minecraft-hikari", 400).await, Err(Erreur::Reseau(_))));
        assert!(dossier_seb.join(DOSSIER_IMAGES).join(&attendu).is_file(), "celle de Seb est restée");
    }

    #[tokio::test]
    async fn une_empreinte_changee_remplace_l_image_de_ce_serveur_seulement() {
        let m = MockServer::start();
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")));
        });
        let mut ancienne = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
            t.status(200).header("content-type", "image/webp").body(b"ANCIENNE");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let dossier = n.session().await.unwrap().dossier.clone();
        n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap();
        n.image_serveur("minecraft-hikari", 800).await.unwrap().unwrap();
        // Des fichiers voisins qui ne sont PAS des images de ce serveur : jamais touchés.
        let voisins = [format!("minecraft-hikari-2-400-{EMP_B}.img"), "minecraft-hikari-note.txt".to_string(), format!("palworld-400-{EMP_A}.img")];
        for v in &voisins {
            std::fs::write(dossier.join(DOSSIER_IMAGES).join(v), b"x").unwrap();
        }
        ancienne.delete();
        liste.delete();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_B}\"")));
        });
        let nouvelle = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image").query_param("largeur", "400");
            t.status(200).header("content-type", "image/webp").header("etag", format!("\"{EMP_B}-320\"")).body(b"NOUVELLE");
        });
        n.serveurs().await.unwrap();
        assert_eq!(n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap().octets, b"NOUVELLE");
        nouvelle.assert_hits(1);
        let mut attendu = vec![format!("minecraft-hikari-400-{EMP_B}.img")];
        attendu.extend(voisins.iter().cloned());
        attendu.sort();
        assert_eq!(fichiers_images(&dossier), attendu, "les deux largeurs de l'ancienne empreinte effacées, rien d'autre");
    }

    #[tokio::test]
    async fn hors_ligne_la_meme_empreinte_a_une_autre_largeur_sinon_rien() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")));
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
            t.status(200).header("content-type", "image/webp").body(b"IMAGE-600");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, seb) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        n.image_serveur("minecraft-hikari", 600).await.unwrap().unwrap();
        n.ouvrir(&seb, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        assert_eq!(n.image_serveur("minecraft-hikari", 300).await.unwrap().unwrap().octets, b"IMAGE-600");
        assert_eq!(n.image_serveur("minecraft-hikari", 1000).await.unwrap().unwrap().octets, b"IMAGE-600");
        // Palworld (sans empreinte, jamais gardée) : rien, l'interface montre le bandeau.
        assert!(matches!(n.image_serveur("palworld", 600).await, Err(Erreur::Reseau(_))));
        // Une image gardée sous une AUTRE empreinte n'est jamais prise pour celle-ci.
        let dossier = n.session().await.unwrap().dossier.clone();
        std::fs::remove_file(dossier.join(DOSSIER_IMAGES).join(format!("minecraft-hikari-600-{EMP_A}.img"))).unwrap();
        std::fs::write(dossier.join(DOSSIER_IMAGES).join(format!("minecraft-hikari-600-{EMP_B}.img")), b"AUTRE").unwrap();
        assert!(matches!(n.image_serveur("minecraft-hikari", 600).await, Err(Erreur::Reseau(_))));
    }

    #[tokio::test]
    async fn sans_empreinte_valable_rien_n_est_garde_et_l_image_est_relue() {
        for emp in ["null", "\"pas-une-empreinte\"", "\"E7C8145D8F58B8FE3E4B7628\""] {
            let m = MockServer::start();
            m.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/serveurs");
                t.status(200).body(liste_avec_empreinte("mineur", emp));
            });
            let image = m.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
                t.status(200).header("content-type", "image/webp").body(b"IMG");
            });
            let d = tempfile::tempdir().unwrap();
            let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
            n.serveurs().await.unwrap();
            n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap();
            n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap();
            image.assert_hits(2);
            assert!(!n.session().await.unwrap().dossier.join(DOSSIER_IMAGES).exists(), "{emp}");
        }
    }

    #[tokio::test]
    async fn une_image_d_une_autre_empreinte_est_montree_mais_jamais_gardee() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")));
        });
        // L'image a changé entre la liste et sa lecture : l'ETag porte une autre empreinte.
        let image = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
            t.status(200).header("content-type", "image/webp").header("etag", format!("\"{EMP_B}-640\"")).body(b"PLUS-RECENTE");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        assert_eq!(n.image_serveur("minecraft-hikari", 600).await.unwrap().unwrap().octets, b"PLUS-RECENTE");
        assert!(fichiers_images(&n.session().await.unwrap().dossier).is_empty());
        n.image_serveur("minecraft-hikari", 600).await.unwrap().unwrap();
        image.assert_hits(2);
    }

    #[test]
    fn la_liste_reelle_de_l_exemple_donne_les_deux_empreintes() {
        // docs/EXEMPLES-API-JEUX-V1.md, « GET /serveurs — champs d'image seulement » (04/12), recopié À LA LETTRE ; servi
        // dans `serveurs` comme toute liste.
        const EXEMPLE: &str = r#"[{"cle":"minecraft-hikari","nom":"Hikari no Sekai","jeu":"minecraft","image":"/api/jeux/v1/serveurs/minecraft-hikari/image","image_empreinte":"e7c8145d8f58b8fe3e4b7628","statut":"en_ligne"},{"cle":"palworld","nom":"Hikari no Sekai — Palworld","jeu":"palworld","image":"/api/jeux/v1/serveurs/palworld/image","image_empreinte":"1c244503ffd731cf79211c3f","statut":"en_ligne"}]"#;
        let l = lire_reponse(format!("{{\"ok\":true,\"serveurs\":{EXEMPLE}}}").as_bytes()).unwrap();
        let vu: Vec<(&str, Option<&str>, Option<&str>)> = l.iter().map(|s| (s.cle.as_str(), s.image.as_deref(), s.image_empreinte.as_deref())).collect();
        assert_eq!(
            vu,
            [
                ("minecraft-hikari", Some("/api/jeux/v1/serveurs/minecraft-hikari/image"), Some(EMP_A)),
                ("palworld", Some("/api/jeux/v1/serveurs/palworld/image"), Some(EMP_B)),
            ]
        );
    }

    #[tokio::test]
    async fn un_jeton_d_un_autre_compte_oublie_les_images_des_serveurs_et_les_vignettes_des_mods() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("admin", &format!("\"{EMP_A}\"")));
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
            t.status(200).header("content-type", "image/webp").body(b"IMG");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        n.image_serveur("minecraft-hikari", 400).await.unwrap().unwrap();
        let dossier = n.session().await.unwrap().dossier.clone();
        let vignettes = dossier.join(crate::nexus_relais::DOSSIER_VIGNETTES).join("cyberpunk2077");
        std::fs::create_dir_all(&vignettes).unwrap();
        std::fs::write(vignettes.join(format!("4198-320-{EMP_A}.webp")), b"RIFF0000WEBP").unwrap();
        assert!(dossier.join(DOSSIER_IMAGES).is_dir());
        // Le même compte retenu : rien ne part.
        assert!(!n.suivre_compte(&n.session().await.unwrap(), "seb#admin", false).unwrap());
        assert!(dossier.join(DOSSIER_IMAGES).is_dir() && vignettes.is_dir());
        // Un jeton d'un autre compte : les deux dossiers sont oubliés.
        assert!(n.suivre_compte(&n.session().await.unwrap(), "niece#mineur", false).unwrap());
        assert!(!dossier.join(DOSSIER_IMAGES).exists());
        assert!(!dossier.join(crate::nexus_relais::DOSSIER_VIGNETTES).exists());
    }

    #[tokio::test]
    async fn une_liste_plus_recente_lue_pendant_la_lecture_de_l_image_n_efface_rien() {
        let m = MockServer::start();
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")));
        });
        // L'image arrive lentement (sans ETag : rien ne dit qu'elle a changé).
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/image");
            t.status(200).delay(std::time::Duration::from_millis(800)).header("content-type", "image/webp").body(b"IMG-A");
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        let dossier = n.session().await.unwrap().dossier.clone();
        // Une image gardée sous une troisième empreinte : effacée seulement si l'empreinte écrite est encore l'actuelle.
        let emp_c = "0123456789abcdef01234567";
        let ancienne = dossier.join(DOSSIER_IMAGES).join(format!("minecraft-hikari-800-{emp_c}.img"));
        std::fs::create_dir_all(ancienne.parent().unwrap()).unwrap();
        std::fs::write(&ancienne, b"C").unwrap();
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_B}\"")));
        });
        let relire = async {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            n.serveurs().await.unwrap();
        };
        let (r, ()) = tokio::join!(n.image_serveur("minecraft-hikari", 400), relire);
        assert_eq!(r.unwrap().unwrap().octets, b"IMG-A");
        assert!(ancienne.is_file(), "la liste a changé entre-temps : rien n'est effacé");
        // Sans liste plus récente, le ménage se fait (l'empreinte écrite est l'actuelle).
        liste.delete();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_empreinte("mineur", &format!("\"{EMP_A}\"")));
        });
        n.serveurs().await.unwrap();
        n.image_serveur("minecraft-hikari", 600).await.unwrap().unwrap();
        assert!(!ancienne.exists());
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

    // --- SV4 : la recette du client, et jouer au jeu d'un serveur ---

    /// La recette réelle (corps BRUT de `GET /serveurs/{cle}/client`), modifiée par `f`, en octets.
    fn recette_modifiee(cle: &str, f: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut v: Value = serde_json::from_str(&brut(cle)).unwrap();
        f(&mut v);
        v.to_string().into_bytes()
    }

    /// SV5 : ce que donne la recette réelle de Minecraft (relevé du 30/11).
    fn programme_reel() -> ProgrammeServeur {
        ProgrammeServeur {
            programme: "prismlauncher.exe".into(),
            arguments: vec!["--launch".into(), "Hikari".into(), "--server".into(), "mc1.hikari-no-sekai.fr:25565".into()],
            appid_existant: Some("{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}".into()),
            version_installeur: "20261124-1737".into(),
            id_jeu: None,
            // SV6 : l'installeur gardé (relevé réel du 30/11, recopié tel quel).
            sha256: "cd9d346d9bb4a231990a455c2d946c72afacb09119501a05b4ac65194af2d428".into(),
            taille: 30334034,
            arguments_silencieux: "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART".into(),
            dossier: "serveurs/minecraft-hikari".into(),
            argument_dossier: ARGUMENT_DOSSIER.into(),
            taille_installee: None,
            taille_typique: Some("≈ 1,2 Go".into()),
            // SV7 : le désinstalleur gardé ; pas de champs structurés (besoin 70) dans ce relevé : pas de rangement.
            desinstalleur: "unins000.exe".into(),
            arguments_desinstallation: "/VERYSILENT".into(),
            rangement: None,
        }
    }

    #[test]
    fn une_forme_programme_hors_contrat_est_refusee_en_entier() {
        let mc = |f: fn(&mut Value)| lire_recette(&recette_modifiee("minecraft-hikari", f), "minecraft-hikari");
        // Un programme avec un chemin, ou différent de `detecter_installe`.
        for p in [r"..\prismlauncher.exe", "bin/prismlauncher.exe", r"C:\prismlauncher.exe", "prismlauncher.bat", "autre.exe", ""] {
            let o = recette_modifiee("minecraft-hikari", |v| v["actions"][1]["programme"] = json!(p));
            assert_eq!(lire_recette(&o, "minecraft-hikari"), RecetteLue::Refusee, "{p}");
        }
        assert_eq!(mc(|v| v["actions"][1]["programme"] = json!(12)), RecetteLue::Refusee);
        // Des arguments qui ne sont pas une liste de textes, ou une accolade autre que `{adresse}`.
        assert_eq!(mc(|v| v["actions"][1]["arguments"] = json!("--launch Hikari")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][1]["arguments"][1] = json!(5)), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][1]["arguments"][1] = Value::Null), RecetteLue::Refusee);
        for a in ["{dossier}", "{ADRESSE}", "--dir={appdata}", "{adresse}{x}", "x}", "{"] {
            let o = recette_modifiee("minecraft-hikari", |v| v["actions"][1]["arguments"][1] = json!(a));
            assert_eq!(lire_recette(&o, "minecraft-hikari"), RecetteLue::Refusee, "{a}");
        }
        // `{adresse}` remplacée par une adresse douteuse : refusée.
        assert_eq!(mc(|v| v["adresses"]["exterieur"] = json!("mc1;calc:25565")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["adresses"]["exterieur"] = Value::Null), RecetteLue::Refusee);
        // Un dossier de lancement absolu ou qui remonte.
        assert_eq!(mc(|v| v["actions"][1]["dossier"] = json!(r"C:\Jeux")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][1]["dossier"] = json!("../x")), RecetteLue::Refusee);
        // La clé de registre hors de la liste blanche, une autre valeur, un AppId qui n'est pas un GUID.
        assert_eq!(mc(|v| v["infos"]["existant"]["detecter_existant"]["cle_registre"] = json!(r"HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}_is1")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["infos"]["existant"]["detecter_existant"]["cle_registre"] = json!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["infos"]["existant"]["detecter_existant"]["cle_registre"] = json!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{AAAAAAAA-8A2D-4C3F-9B7E-48A1C9D0E2F1}_is1")), RecetteLue::Refusee, "pas l'AppId servi");
        assert_eq!(mc(|v| v["infos"]["existant"]["detecter_existant"]["valeur"] = json!("UninstallString")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["infos"]["existant"]["detecter_existant"]["appid"] = json!(r"x}_is1\..\..\Run\{")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["infos"]["existant"]["detecter_existant"] = json!("HKCU")), RecetteLue::Refusee);
        // Deux lancements, un lancement Steam en plus, deux installeurs, une action inconnue à côté.
        assert_eq!(mc(|v| { let l = v["actions"][1].clone(); v["actions"].as_array_mut().unwrap().push(l); }), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"].as_array_mut().unwrap().push(json!({"action": "lancer", "boutique": "steam", "steam_appid": "1", "adresse": "{adresse}"}))), RecetteLue::Refusee);
        assert_eq!(mc(|v| { let i = v["actions"][0].clone(); v["actions"].as_array_mut().unwrap().push(i); }), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"].as_array_mut().unwrap().push(json!({"action": "poser_fichiers"}))), RecetteLue::Refusee);
        // Un installeur qui n'a pas la forme du contrat (adresse d'un autre serveur, empreinte, taille, programme).
        assert_eq!(mc(|v| v["actions"][0]["url"] = json!("/api/jeux/v1/serveurs/palworld/installeur")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][0]["url"] = json!("https://ailleurs.example/Hikari-Setup.exe")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][0]["sha256"] = json!("abc")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][0]["taille"] = json!(0)), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][0]["admin"] = json!("non")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][0]["detecter_installe"] = json!(r"..\prismlauncher.exe")), RecetteLue::Refusee);
        // SV6 : un dossier d'installation douteux, ou un installeur qui demande les droits administrateur, ne coupe pas
        // « ▶ Jouer » : seule l'installation est refusée (champs d'installation vides).
        for r in [mc(|v| v["actions"][0]["dossier"] = json!(r"..\..\Windows")), mc(|v| v["actions"][0]["admin"] = json!(true))] {
            assert!(matches!(&r, RecetteLue::Programme(p) if p.sha256.is_empty() && p.dossier.is_empty()), "{r:?}");
        }
        assert_eq!(mc(|v| v["actions"][0]["desinstalleur"] = json!(r"C:\Windows\x.exe")), RecetteLue::Refusee);
        assert_eq!(mc(|v| v["actions"][0]["arguments_desinstallation"] = json!("/VERYSILENT\u{7}\r\nx")), RecetteLue::Refusee, "caractère de contrôle");
        // L'adresse de l'installeur est construite sur le préfixe des serveurs.
        assert_eq!(format!("{PREFIXE_SERVEURS}minecraft-hikari/installeur"), "/api/jeux/v1/serveurs/minecraft-hikari/installeur");
        // Un programme sans installeur : connu, pas d'une forme prise en charge (aucun bouton, rien de dit).
        assert_eq!(mc(|v| { v["actions"].as_array_mut().unwrap().remove(0); }), RecetteLue::NonPrise);
        // Un installeur seul : de même.
        assert_eq!(mc(|v| { v["actions"].as_array_mut().unwrap().remove(1); }), RecetteLue::NonPrise);
        // Sans `detecter_existant` : jouable, mais jamais détecté (aucun dossier deviné).
        let sans = mc(|v| { v["infos"]["existant"].as_object_mut().unwrap().remove("detecter_existant"); });
        assert_eq!(sans, RecetteLue::Programme(ProgrammeServeur { appid_existant: None, ..programme_reel() }));
        assert_eq!(mc(|v| v["infos"] = json!({})), RecetteLue::Programme(ProgrammeServeur { appid_existant: None, taille_typique: None, ..programme_reel() }));
        // Les champs facultatifs de l'installeur absents ou `null`, le dossier de lancement absent : jouable. (SV6 :
        // `dossier` et `argument_dossier` sont exigés : voir `sv6_la_recette_de_l_installeur_est_en_liste_blanche`.)
        let o = mc(|v| {
            for c in ["desinstalleur", "arguments_desinstallation", "precautions", "a_confirmer"] {
                v["actions"][0].as_object_mut().unwrap().remove(c);
            }
            v["actions"][1].as_object_mut().unwrap().remove("dossier");
        });
        // SV7 : sans désinstalleur servi, il n'est pas gardé (pas de rangement), le reste est identique.
        assert_eq!(o, RecetteLue::Programme(ProgrammeServeur { desinstalleur: String::new(), arguments_desinstallation: String::new(), ..programme_reel() }));
        // `{adresse}` au milieu d'un argument, et un argument sans accolade : seule l'adresse change.
        match mc(|v| v["actions"][1]["arguments"] = json!(["--server={adresse}", "--launch", "Hikari"])) {
            RecetteLue::Programme(p) => assert_eq!(p.arguments, ["--server=mc1.hikari-no-sekai.fr:25565", "--launch", "Hikari"]),
            autre => panic!("{autre:?}"),
        }
        // La clé de registre est CONSTRUITE depuis l'AppId (forme lue par `registre::lire_texte_hkcu`).
        assert_eq!(cle_desinstallation("{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}"), r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}_is1");
    }

    /// SV6 : l'installeur en liste blanche — arguments silencieux, `argument_dossier` exact, `admin` faux, `signature`
    /// nulle, `dossier` sûr. Un écart de L'INSTALLEUR ne coupe JAMAIS « ▶ Jouer » (règles de SV5) : la forme
    /// « programme » reste lue, seuls les champs d'installation restent vides (`planifier` refuse alors d'installer).
    /// La recette réelle relevée reste acceptée telle quelle.
    #[test]
    fn sv6_la_recette_de_l_installeur_est_en_liste_blanche() {
        let mc = |f: &dyn Fn(&mut Value)| lire_recette(&recette_modifiee("minecraft-hikari", |v| f(v)), "minecraft-hikari");
        // Jouable comme en SV5, mais rien à installer.
        let jouable_seulement = |r: RecetteLue| match r {
            RecetteLue::Programme(p) => {
                p.programme == "prismlauncher.exe"
                    && p.arguments == programme_reel().arguments
                    && p.appid_existant == programme_reel().appid_existant
                    && p.sha256.is_empty()
                    && p.taille == 0
                    && p.dossier.is_empty()
                    && p.argument_dossier.is_empty()
                    && p.arguments_silencieux.is_empty()
            }
            _ => false,
        };
        let installable = |r: RecetteLue| matches!(r, RecetteLue::Programme(p) if !p.sha256.is_empty() && p.taille > 0 && !p.dossier.is_empty());
        // La recette réelle (relevé recopié tel quel) : acceptée, avec tout ce que SV6 garde.
        let RecetteLue::Programme(p) = lire_recette(brut("minecraft-hikari").as_bytes(), "minecraft-hikari") else { panic!("la recette réelle doit rester acceptée") };
        assert_eq!(p, programme_reel());
        // Chaque argument permis est accepté seul ; chaque jeton interdit refuse l'INSTALLATION (jamais le jeu).
        for a in ARGUMENTS_SILENCIEUX_PERMIS {
            assert!(installable(mc(&|v| v["actions"][0]["arguments_silencieux"] = json!(a))), "{a}");
        }
        assert!(installable(mc(&|v| v["actions"][0]["arguments_silencieux"] = json!("/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCANCEL /SILENT"))));
        for a in [
            "/VERYSILENT /DIR=C:\\Windows",
            "/LOG=x",
            "/VERYSILENT /VERYSILENT",
            "/verysilent",
            "/VERYSILENT /TASKS=x",
            "/VERYSILENT /ALLUSERS",
            "/VERYSILENT /CURRENTUSER",
            "/VERYSILENT /LOADINF=x.inf",
            "/VERYSILENT /PASSWORD=x",
            "/VERYSILENT && calc",
            "/VERYSILENT \"x\"",
            "/NORESTART /SUPPRESSMSGBOXES /NORESTART",
            "",
            "   ",
        ] {
            assert!(jouable_seulement(mc(&|v| v["actions"][0]["arguments_silencieux"] = json!(a))), "{a}");
        }
        // Sans texte du tout : hors de la forme de SV5, refusée comme avant.
        assert_eq!(mc(&|v| v["actions"][0]["arguments_silencieux"] = json!(null)), RecetteLue::Refusee);
        // `argument_dossier` : EXACTEMENT `/DIR="{dossier}"` pour installer.
        for a in ["/DIR={dossier}", "/DIR=\"{dossier}\" /LOG=x", " /DIR=\"{dossier}\"", "/dir=\"{dossier}\"", "/DIR=\"C:\\{dossier}\""] {
            assert!(jouable_seulement(mc(&|v| v["actions"][0]["argument_dossier"] = json!(a))), "{a}");
        }
        assert!(jouable_seulement(mc(&|v| { v["actions"][0].as_object_mut().unwrap().remove("argument_dossier"); })));
        // `admin` vrai, `signature` servie : rien à installer, jouable.
        assert!(jouable_seulement(mc(&|v| v["actions"][0]["admin"] = json!(true))));
        assert!(jouable_seulement(mc(&|v| v["actions"][0]["signature"] = json!("CN=Hikari"))));
        // Hors de la forme de SV5 (inchangé) : refusée.
        assert_eq!(mc(&|v| { v["actions"][0].as_object_mut().unwrap().remove("admin"); }), RecetteLue::Refusee);
        assert_eq!(mc(&|v| v["actions"][0]["signature"] = json!({})), RecetteLue::Refusee);
        assert_eq!(mc(&|v| v["actions"][0]["argument_dossier"] = json!("")), RecetteLue::Refusee);
        // Le dossier : exigé pour installer, relatif, sans nom réservé ni morceau qui finit par un point ou une espace.
        for d in ["", "CON", "serveurs/NUL", "serveurs/nul.txt", "com1/x", "LPT9", "serveurs/minecraft.", "serveurs/minecraft ", "C:/x", "/x", "a//b", "a/../b", "CONIN$"] {
            assert!(jouable_seulement(mc(&|v| v["actions"][0]["dossier"] = json!(d))), "{d}");
        }
        assert!(jouable_seulement(mc(&|v| { v["actions"][0].as_object_mut().unwrap().remove("dossier"); })));
        for d in ["serveurs/minecraft-hikari", "Jeux Hikari/console", "COM", "COM10", "connexion", "nuls"] {
            assert!(installable(mc(&|v| v["actions"][0]["dossier"] = json!(d))), "{d}");
        }
        // Le dossier de LANCEMENT est durci (il n'est pas servi aujourd'hui : "").
        assert_eq!(mc(&|v| v["actions"][1]["dossier"] = json!("AUX")), RecetteLue::Refusee);
        // La taille installée (besoin 69) : lue si servie, en octets.
        match mc(&|v| v["infos"]["taille_installee"] = json!(1_288_490_189u64)) {
            RecetteLue::Programme(p) => assert_eq!(p.taille_installee, Some(1_288_490_189)),
            autre => panic!("{autre:?}"),
        }
        match mc(&|v| v["infos"]["taille_installee"] = json!("1,2 Go")) {
            RecetteLue::Programme(p) => assert_eq!(p.taille_installee, None, "jamais devinée d'un texte"),
            autre => panic!("{autre:?}"),
        }
        // L'empreinte gardée en minuscules.
        match mc(&|v| v["actions"][0]["sha256"] = json!("DB323859E7C8B059A0123271DE9B3FBC17BCE922B6498A7B2616C9DB2FA1AD4C")) {
            RecetteLue::Programme(p) => assert_eq!(p.sha256, "db323859e7c8b059a0123271de9b3fbc17bce922b6498a7b2616c9db2fa1ad4c"),
            autre => panic!("{autre:?}"),
        }
    }

    /// SV6 : la recette RÉELLE du 02/12 (corps brut envoyé par Firehouse, recopié mot pour mot, jamais modifié) se lit
    /// telle quelle : jouable, installation prise en charge, désinstalleur et précautions acceptés, taille installée et
    /// taille typique lues ; ses champs nouveaux (`taille_installee_methode`, `installeur_display_version`) ne la
    /// refusent pas.
    #[test]
    fn sv6_la_recette_reelle_du_2_decembre_est_jouable_et_installable() {
        let brut = include_str!("serveurs_recette_minecraft_20261202.json");
        let RecetteLue::Programme(p) = lire_recette(brut.as_bytes(), "minecraft-hikari") else { panic!("la recette réelle du 02/12 doit être lue") };
        assert_eq!(p.programme, "prismlauncher.exe");
        assert_eq!(p.arguments, ["--launch", "Hikari", "--server", "mc1.hikari-no-sekai.fr:25565"]);
        assert_eq!(p.appid_existant.as_deref(), Some("{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}"));
        assert_eq!(p.version_installeur, "20261202-1840");
        assert_eq!(p.sha256, "db323859e7c8b059a0123271de9b3fbc17bce922b6498a7b2616c9db2fa1ad4c");
        assert_eq!(p.taille, 30334063);
        assert_eq!(p.arguments_silencieux, "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART");
        assert_eq!((p.dossier.as_str(), p.argument_dossier.as_str()), ("serveurs/minecraft-hikari", ARGUMENT_DOSSIER));
        assert_eq!(p.taille_installee, Some(1_335_290_992));
        assert_eq!(p.taille_typique.as_deref(), Some("≈ 1,9 Go"));
        // Le corps porte bien ces champs (lus ailleurs ou ignorés), et le désinstalleur et les précautions.
        let v: Value = serde_json::from_str(brut).unwrap();
        assert_eq!(v["actions"][0]["desinstalleur"], json!("unins000.exe"));
        assert_eq!(v["actions"][0]["arguments_desinstallation"], json!("/VERYSILENT"));
        assert!(v["actions"][0]["precautions"].as_array().is_some_and(|l| !l.is_empty()));
        assert_eq!(v["infos"]["installeur_display_version"], json!("1.0.1"));
        assert!(v["infos"]["taille_installee_methode"].is_string());
        // Et l'installation se planifie (installeur + taille installée + la marge).
        assert!(!p.sha256.is_empty() && p.taille > 0 && !p.dossier.is_empty());
    }

    /// SV7 : la recette RÉELLE du 02/12 au soir (Firehouse 4.36.0, besoin 70 servi ; corps brut recopié mot pour mot,
    /// jamais modifié) : jouable, installable, et RANGEABLE (6 `garder`, 6 `exclure`, méthode connue, désinstalleur
    /// `unins000.exe` et ses arguments en liste blanche) ; `reporter_cles` et `preuve_de_fin_desinstallation` tolérés
    /// (jamais lus : ✅ Seb, le temps de jeu n'est pas recopié ; la règle de preuve est appliquée par le code).
    #[test]
    fn sv7_la_recette_reelle_du_soir_est_jouable_installable_et_rangeable() {
        let brut = include_str!("serveurs_recette_minecraft_20261202_soir.json");
        let RecetteLue::Programme(p) = lire_recette(brut.as_bytes(), "minecraft-hikari") else { panic!("la recette réelle du soir doit être lue") };
        assert_eq!(p.arguments, ["--launch", "Hikari", "--server", "mc1.hikari-no-sekai.fr:25565"]);
        assert_eq!((p.sha256.len(), p.taille, p.dossier.as_str()), (64, 30334063, "serveurs/minecraft-hikari"));
        assert_eq!((p.desinstalleur.as_str(), p.arguments_desinstallation.as_str()), ("unins000.exe", "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART"));
        let r = p.rangement.clone().expect("rangement pris en charge");
        assert_eq!(r.garder.len(), 6);
        assert_eq!(r.garder[0], ElementGarde { chemin: "accounts.json".into(), dossier: false, secret: true, refuser_si_absent: false });
        assert_eq!(r.garder[5], ElementGarde { chemin: "instances/Hikari/.minecraft".into(), dossier: true, secret: false, refuser_si_absent: true });
        assert!(r.garder[1..5].iter().all(|g| g.dossier && !g.secret && !g.refuser_si_absent));
        assert_eq!(r.exclure.len(), 6);
        assert!(r.exclure.contains(&"prismlauncher_update.cfg".to_string()) && r.exclure.contains(&INSTANCE_CFG.to_string()));
        let v: Value = serde_json::from_str(brut).unwrap();
        assert!(v["infos"]["existant"]["deplacement"]["reporter_cles"].is_object() && v["actions"][0]["preuve_de_fin_desinstallation"].is_string(), "champs tolérés");
        // Le cache relu (lecteur 4) garde le rangement ; un cache d'avant (sans ces champs) se lit encore.
        let relu: ProgrammeServeur = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(relu, p);
        let ancien: ProgrammeServeur = serde_json::from_str(r#"{"programme":"prismlauncher.exe","arguments":[],"appid_existant":null,"version_installeur":"x"}"#).unwrap();
        assert_eq!((ancien.rangement, ancien.desinstalleur.as_str()), (None, ""));
    }

    /// SV7 : la recette du 02/12 au matin (sans champs structurés) : pas de rangement, mais jouer et installer intacts.
    #[test]
    fn sv7_une_recette_sans_champs_de_rangement_joue_et_installe_sans_ranger() {
        let RecetteLue::Programme(p) = lire_recette(include_str!("serveurs_recette_minecraft_20261202.json").as_bytes(), "minecraft-hikari") else { panic!("lue") };
        assert_eq!(p.rangement, None);
        assert!(!p.sha256.is_empty() && !p.arguments.is_empty() && p.appid_existant.is_some());
    }

    /// SV7 : des champs structurés absents, invalides, ou une méthode inconnue → PAS de rangement, mais la recette n'est
    /// JAMAIS refusée pour autant (« ▶ Jouer » et « ⬇ Installer » restent).
    #[test]
    fn sv7_des_champs_de_rangement_douteux_ne_rangent_pas_et_laissent_jouer() {
        let soir = include_str!("serveurs_recette_minecraft_20261202_soir.json");
        let lu = |f: &dyn Fn(&mut Value)| {
            let mut v: Value = serde_json::from_str(soir).unwrap();
            f(&mut v);
            match lire_recette(v.to_string().as_bytes(), "minecraft-hikari") {
                RecetteLue::Programme(p) => p,
                autre => panic!("jouer doit rester possible : {autre:?}"),
            }
        };
        fn d(v: &mut Value) -> &mut Value {
            &mut v["infos"]["existant"]["deplacement"]
        }
        let cas: Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
            ("méthode inconnue", Box::new(|v| d(v)["methode"] = json!("deplacer"))),
            ("méthode absente", Box::new(|v| { d(v).as_object_mut().unwrap().remove("methode"); })),
            ("garder absent", Box::new(|v| { d(v).as_object_mut().unwrap().remove("garder"); })),
            ("exclure absent", Box::new(|v| { d(v).as_object_mut().unwrap().remove("exclure"); })),
            ("garder vide", Box::new(|v| d(v)["garder"] = json!([]))),
            ("chemin avec « \\ »", Box::new(|v| d(v)["garder"][5]["chemin"] = json!(r"instances\Hikari\.minecraft"))),
            ("chemin « .. »", Box::new(|v| d(v)["garder"][1]["chemin"] = json!("../java"))),
            ("chemin absolu", Box::new(|v| d(v)["garder"][1]["chemin"] = json!("C:/java"))),
            ("chemin « / » au début", Box::new(|v| d(v)["garder"][1]["chemin"] = json!("/java"))),
            ("sorte inconnue", Box::new(|v| d(v)["garder"][1]["sorte"] = json!("lien"))),
            ("si_absent inconnu", Box::new(|v| d(v)["garder"][1]["si_absent"] = json!("peut-etre"))),
            ("si_absent absent", Box::new(|v| { d(v)["garder"][1].as_object_mut().unwrap().remove("si_absent"); })),
            ("secret pas booléen", Box::new(|v| d(v)["garder"][0]["secret"] = json!("oui"))),
            ("instance.cfg gardé", Box::new(|v| d(v)["garder"][1]["chemin"] = json!("instances/Hikari/instance.cfg"))),
            ("dossier qui contient instance.cfg", Box::new(|v| d(v)["garder"][1]["chemin"] = json!("instances/Hikari"))),
            ("doublon", Box::new(|v| d(v)["garder"][2]["chemin"] = json!("JAVA"))),
            ("exclure douteux", Box::new(|v| d(v)["exclure"][0] = json!(r"..\x"))),
            ("désinstalleur autre", Box::new(|v| v["actions"][0]["desinstalleur"] = json!("setup.exe"))),
            ("désinstalleur unins00", Box::new(|v| v["actions"][0]["desinstalleur"] = json!("unins00.exe"))),
            ("arguments hors liste", Box::new(|v| v["actions"][0]["arguments_desinstallation"] = json!("/VERYSILENT /LOG=x"))),
            ("arguments en double", Box::new(|v| v["actions"][0]["arguments_desinstallation"] = json!("/VERYSILENT /VERYSILENT"))),
            ("installeur hors liste blanche", Box::new(|v| v["actions"][0]["admin"] = json!(true))),
            ("détection absente", Box::new(|v| { v["infos"]["existant"].as_object_mut().unwrap().remove("detecter_existant"); })),
        ];
        for (quoi, f) in &cas {
            let p = lu(f.as_ref());
            assert_eq!(p.rangement, None, "{quoi}");
            assert_eq!(p.programme, "prismlauncher.exe", "{quoi}");
        }
        // Le témoin : la recette telle quelle range.
        assert!(lu(&|_| {}).rangement.is_some());
    }

    #[test]
    fn sv7_les_formes_du_desinstalleur_et_des_chemins() {
        for n in ["unins000.exe", "UNINS001.EXE", "unins999.exe"] {
            assert!(desinstalleur_sur(n), "{n}");
        }
        for n in ["unins00.exe", "unins0000.exe", "unins00a.exe", "uninsXYZ.exe", r"..\unins000.exe", "unins000.bat", ""] {
            assert!(!desinstalleur_sur(n), "{n}");
        }
        assert!(arguments_desinstallation_surs("/VERYSILENT /SUPPRESSMSGBOXES /NORESTART") && arguments_desinstallation_surs("/SILENT"));
        for a in ["", "/VERYSILENT /SP-", "/DIR=x", "/VERYSILENT /verysilent2"] {
            assert!(!arguments_desinstallation_surs(a), "{a}");
        }
        for c in ["accounts.json", "instances/Hikari/.minecraft", "java"] {
            assert!(chemin_rangement_sur(c), "{c}");
        }
        for c in ["", "a\\b", "a/", "/a", "C:/a", "a/../b", "./a", "a/CON", "a:b"] {
            assert!(!chemin_rangement_sur(c), "{c}");
        }
    }

    #[test]
    fn sv6_la_taille_d_un_texte_servi_et_les_noms_reserves() {
        assert_eq!(taille_du_texte("≈ 1,2 Go pour une installation utilisée (dont ≈ 130 Mo de mods)").as_deref(), Some("≈ 1,2 Go"));
        assert_eq!(taille_du_texte("~800 Mo").as_deref(), Some("≈ 800 Mo"));
        assert_eq!(taille_du_texte("1,2 Go").as_deref(), Some("1,2 Go"));
        for t in ["environ 1,2 Go", "≈ Go", "≈ 1,2 Gox", "1,2", "", "≈ 123456789 Go", "Go 1,2"] {
            assert_eq!(taille_du_texte(t), None, "{t}");
        }
        for n in ["CON", "con", "Nul.txt", "AUX", "PRN.log", "COM1", "com9", "LPT1", "lpt5.x", "CONOUT$"] {
            assert!(nom_reserve_windows(n), "{n}");
        }
        for n in ["CONSOLE", "COM", "COM10", "LPTX", "minecraft-hikari", "serveurs"] {
            assert!(!nom_reserve_windows(n), "{n}");
        }
    }

    /// SV6 : un cache écrit par le lecteur 2 (SV5, sans l'installeur) se lit encore, et sa recette est relue.
    #[test]
    fn sv6_un_cache_du_lecteur_2_se_lit_et_n_est_plus_a_jour() {
        let lu: RecetteGardee = serde_json::from_str(r#"{"revision":"2f967dc55dfac85f","revision_textes":"facf392f9a2ea0c2","lecteur":2,"jouer":null,"refusee":false,"programme":{"programme":"prismlauncher.exe","arguments":["--launch"],"appid_existant":null,"version_installeur":"20261124-1737","id_jeu":null}}"#).unwrap();
        let p = lu.programme.clone().unwrap();
        assert_eq!((p.sha256.as_str(), p.taille, p.dossier.as_str()), ("", 0, ""));
        assert!(!lu.a_jour("2f967dc55dfac85f", Some("facf392f9a2ea0c2")), "relue par le lecteur 4");
    }

    /// SV5 : un cache écrit par le lecteur 1 (avant la forme « programme ») se lit encore, et sa recette est relue.
    #[test]
    fn un_cache_du_lecteur_1_se_lit_et_n_est_plus_a_jour() {
        let lu: RecetteGardee = serde_json::from_str(r#"{"revision":"2f967dc55dfac85f","revision_textes":"facf392f9a2ea0c2","lecteur":1,"jouer":null,"refusee":false}"#).unwrap();
        assert_eq!(lu.programme, None);
        assert!(!lu.a_jour("2f967dc55dfac85f", Some("facf392f9a2ea0c2")), "relue par le lecteur 4");
        assert_eq!(LECTEUR_RECETTE, 4);
        // Une liste gardée avant SV5 (sans `programme`) se lit encore.
        let s: Serveur = serde_json::from_str(r#"{"cle":"minecraft-hikari","nom":"Hikari no Sekai","jeu":"minecraft","description":"","image":null,"statut":"en_ligne","depuis":null,"version":null,"motd":null,"caracteristiques":[],"mot_de_passe":null,"adresse":null,"joueurs":{"nombre":null,"max":null,"noms":null},"demande":null,"droits":{"voir":true,"demander":false,"valider":false,"piloter":false}}"#).unwrap();
        assert_eq!(s.programme, None);
        // Hors ligne, l'id de la partie est recalculé, jamais lu dans le cache.
        let d = tempfile::tempdir().unwrap();
        let cache = Cache { vue_le: 1, serveurs: vec![Serveur { cle: "minecraft-hikari".into(), programme: Some(ProgrammeServeur { id_jeu: Some(7), ..programme_reel() }), ..Default::default() }] };
        std::fs::write(fichier_cache(d.path()), serde_json::to_vec(&cache).unwrap()).unwrap();
        assert_eq!(lire_cache(d.path()).unwrap().serveurs[0].programme.as_ref().unwrap().id_jeu, Some(id_partie_serveur("minecraft-hikari")));
    }

    #[test]
    fn la_recette_reelle_de_palworld_est_jouable_et_celle_de_minecraft_est_un_programme() {
        let attendu = JeuServeur {
            jeu: "Palworld".into(),
            boutique: "steam".into(),
            appid: "1623730".into(),
            adresse: "pal-1.ecto1.me:8211".into(),
            a_la_main: Some("dans le jeu : « Rejoindre une partie multijoueur », puis saisir l'adresse".into()),
            id_jeu: None,
        };
        assert_eq!(lire_recette(brut("palworld").as_bytes(), "palworld"), RecetteLue::Jouable(attendu.clone()));
        // SV5 : la forme « programme » (Prism Launcher lancé en place), l'installeur lu, jamais exécuté.
        assert_eq!(lire_recette(brut("minecraft-hikari").as_bytes(), "minecraft-hikari"), RecetteLue::Programme(programme_reel()));
        // SV7 (mineur de SV6) : le mode simulé sert la recette RÉELLE actuelle (02/12 au soir), mot pour mot (l'exemple du
        // 29/11 garde ses propres tests ci-dessus).
        assert_eq!(RECETTE_SIMULEE_MINECRAFT, include_str!("serveurs_recette_minecraft_20261202_soir.json"), "mot pour mot");
        assert!(matches!(lire_recette(RECETTE_SIMULEE_MINECRAFT.as_bytes(), "minecraft-hikari"), RecetteLue::Programme(p) if p.version_installeur == "20261202-1840"));
        // Le mode simulé sert le même corps, mot pour mot.
        let simule: Value = serde_json::from_str(RECETTE_SIMULEE_PALWORLD).unwrap();
        assert_eq!(simule, serde_json::from_str::<Value>(&brut("palworld")).unwrap());
        // La liste réelle donne la révision (l'adresse servie est la forme exacte).
        let l = reel("mineur");
        assert_eq!((l[0].recette.as_deref(), l[1].recette.as_deref()), (Some("2f967dc55dfac85f"), Some("62e415e3fcc2a073")));
        assert!(l.iter().all(|s| s.jouer.is_none() && !s.recette_hors_contrat), "rien avant d'avoir lu la recette");
    }

    #[test]
    fn l_id_local_du_jeu_d_un_serveur_est_celui_de_la_ludotheque() {
        // 01/12 : l'id vu au journal pour Palworld (jeu Steam 1623730).
        assert_eq!(crate::ludotheque::id_boutique("steam", "1623730"), -2525584267351084);
        let j = |boutique: &str, appid: &str| JeuServeur { boutique: boutique.into(), appid: appid.into(), ..Default::default() };
        assert_eq!(id_jeu_local(&j("steam", "1623730")), Some(-2525584267351084));
        // Jamais deviné : une autre boutique, un numéro vide ou pas sûr.
        assert_eq!(id_jeu_local(&j("epic", "1623730")), None);
        assert_eq!(id_jeu_local(&j("steam", "")), None);
        assert_eq!(id_jeu_local(&j("steam", "12a")), None);
        assert_eq!(id_jeu_local(&j("steam", "1234567890123")), None);
        // Un cache plus ancien, sans le champ, se relit (`#[serde(default)]`).
        let ancien: JeuServeur = serde_json::from_str(r#"{"jeu":"Palworld","boutique":"steam","appid":"1623730","adresse":"a:1","a_la_main":null}"#).unwrap();
        assert_eq!(ancien.id_jeu, None);
    }

    #[test]
    fn hors_ligne_l_id_local_du_jeu_est_recalcule_jamais_lu_dans_le_cache() {
        // 01/12 (relecture de l'expert lancement) : un cache modifié ne fait jamais dire « ▶ En cours » sur une autre carte.
        let d = tempfile::tempdir().unwrap();
        let jeu = |boutique: &str, appid: &str, id: i64| Some(JeuServeur { boutique: boutique.into(), appid: appid.into(), id_jeu: Some(id), ..Default::default() });
        let cache = Cache {
            vue_le: 1,
            serveurs: vec![
                Serveur { cle: "a".into(), jouer: jeu("epic", "1623730", 123), ..Default::default() },
                Serveur { cle: "b".into(), jouer: jeu("steam", "1623730", 7), ..Default::default() },
            ],
        };
        std::fs::write(fichier_cache(d.path()), serde_json::to_vec(&cache).unwrap()).unwrap();
        let relu = lire_cache(d.path()).unwrap();
        assert_eq!(relu.serveurs[0].jouer.as_ref().unwrap().id_jeu, None);
        assert_eq!(relu.serveurs[1].jouer.as_ref().unwrap().id_jeu, Some(-2525584267351084));
    }

    #[test]
    fn une_recette_hors_contrat_est_refusee_en_entier() {
        let refus = |f: fn(&mut Value)| lire_recette(&recette_modifiee("palworld", f), "palworld");
        // Une action inconnue, ou réservée (jamais produite), même à côté de la forme Palworld.
        for mot in ["poser_fichiers", "lanceur", "telecharger", ""] {
            let o = recette_modifiee("palworld", |v| v["actions"].as_array_mut().unwrap().push(json!({"action": mot})));
            assert_eq!(lire_recette(&o, "palworld"), RecetteLue::Refusee, "{mot}");
        }
        // `type` au lieu de `action` (la clé est `action`).
        assert_eq!(refus(|v| v["actions"][0] = json!({"type": "installer_jeu", "jeu": "Palworld", "boutiques": {"steam": "1623730"}})), RecetteLue::Refusee);
        // Une boutique autre que Steam, à l'installation ou au lancement.
        assert_eq!(refus(|v| v["actions"][0]["boutiques"]["epic"] = json!("Palworld")), RecetteLue::Refusee);
        assert_eq!(refus(|v| v["actions"][1]["boutique"] = json!("epic")), RecetteLue::Refusee);
        // Des numéros douteux ou différents.
        assert_eq!(refus(|v| v["actions"][0]["boutiques"]["steam"] = json!("16237x0")), RecetteLue::Refusee);
        assert_eq!(refus(|v| v["actions"][0]["boutiques"]["steam"] = json!(1623730)), RecetteLue::Refusee, "une chaîne, jamais un nombre");
        assert_eq!(refus(|v| v["actions"][1]["steam_appid"] = json!("1234567890123")), RecetteLue::Refusee);
        assert_eq!(refus(|v| v["actions"][1]["steam_appid"] = json!("620")), RecetteLue::Refusee);
        // Une adresse qui n'est pas « hôte:port ».
        assert_eq!(refus(|v| v["adresses"]["exterieur"] = json!("pal-1.ecto1.me")), RecetteLue::Refusee);
        assert_eq!(refus(|v| v["adresses"]["exterieur"] = json!("pal 1;rm:8211")), RecetteLue::Refusee);
        assert_eq!(refus(|v| v["adresses"]["exterieur"] = Value::Null), RecetteLue::Refusee);
        // Une autre clé, `ok: false`, une forme illisible.
        assert_eq!(lire_recette(brut("palworld").as_bytes(), "minecraft-hikari"), RecetteLue::Refusee);
        assert_eq!(refus(|v| v["ok"] = json!(false)), RecetteLue::Refusee);
        assert_eq!(refus(|v| { v.as_object_mut().unwrap().remove("ok"); }), RecetteLue::Refusee, "`ok: true` exigé");
        assert_eq!(refus(|v| { v["actions"][1].as_object_mut().unwrap().remove("adresse"); }), RecetteLue::Refusee, "jamais devinée");
        assert_eq!(refus(|v| v["actions"] = json!({})), RecetteLue::Refusee);
        assert_eq!(lire_recette(b"<html>", "palworld"), RecetteLue::Refusee);
        // Un lancement sans boutique ni programme.
        assert_eq!(refus(|v| v["actions"][1] = json!({"action": "lancer"})), RecetteLue::Refusee);
        // Connu mais pas de la forme Palworld : rien (ni bouton, ni message).
        assert_eq!(refus(|v| v["actions"].as_array_mut().unwrap().truncate(1)), RecetteLue::NonPrise);
        assert_eq!(refus(|v| v["actions"][0]["boutiques"] = json!({})), RecetteLue::NonPrise);
        // Sans nom de jeu ni texte : jouable quand même (le nom de la liste servira) ; un texte servi est borné.
        let o = recette_modifiee("palworld", |v| {
            v["actions"][0]["jeu"] = Value::Null;
            v["actions"][1]["a_la_main"] = json!(format!("{} /api/jeux/v1/secret", "x".repeat(400)));
        });
        match lire_recette(&o, "palworld") {
            RecetteLue::Jouable(j) => {
                assert_eq!(j.jeu, "");
                let t = j.a_la_main.unwrap();
                assert!(t.chars().count() == MOTIF_MAX + 1 && !t.contains("/api/"), "{t}");
            }
            autre => panic!("{autre:?}"),
        }
    }

    #[test]
    fn une_adresse_sure_est_hote_deux_points_port() {
        for bonne in ["pal-1.ecto1.me:8211", "10.20.0.10:8211", "mc1.hikari-no-sekai.fr:25565", "localhost:1", "a:65535"] {
            assert!(adresse_sure(bonne), "{bonne}");
        }
        for mauvaise in ["", "pal-1.ecto1.me", ":8211", "pal:0", "pal:65536", "pal:12a", "-pal.me:1", "pal-.me:1", "pal..me:1", "pal me:1", "pal/x:1", "[::1]:8211", "p\u{e9}:1"] {
            assert!(!adresse_sure(mauvaise), "{mauvaise}");
        }
        assert!(!adresse_sure(&format!("{}:1", "a".repeat(64))));
    }

    #[test]
    fn la_revision_n_est_lue_que_sous_l_adresse_exacte_de_ce_serveur() {
        let r = |url: &str, rev: Value| revision_recette_sure(&json!({"revision": rev, "url": url}), "palworld");
        assert_eq!(r("/api/jeux/v1/serveurs/palworld/client", json!("62e415e3fcc2a073")), Some("62e415e3fcc2a073".into()));
        for url in ["/api/jeux/v1/serveurs/minecraft-hikari/client", "/api/jeux/v1/serveurs/palworld/installeur", "https://ailleurs.example/api/jeux/v1/serveurs/palworld/client", "/api/jeux/v1/serveurs/palworld/client?x=1", "/api/jeux/v1/serveurs/../client"] {
            assert_eq!(r(url, json!("1")), None, "{url}");
        }
        for rev in [json!(""), json!(12), json!("a b"), json!("x".repeat(65))] {
            assert_eq!(r("/api/jeux/v1/serveurs/palworld/client", rev.clone()), None, "{rev}");
        }
        assert_eq!(revision_recette_sure(&Value::Null, "palworld"), None);
    }

    /// Besoin 67 : `revision_textes` lue dans l'extrait BRUT réel de la liste (30/11, 17:38) ; null ou absente → rien.
    #[test]
    fn la_revision_des_textes_se_lit_dans_l_extrait_reel() {
        let extrait: Value = serde_json::from_str(r#"{"cle":"palworld","statut":"arrete","recette":{"revision":"62e415e3fcc2a073","revision_textes":"c423868cf20b90ae","url":"/api/jeux/v1/serveurs/palworld/client"}}"#).unwrap();
        assert_eq!(revision_recette_sure(&extrait["recette"], "palworld").as_deref(), Some("62e415e3fcc2a073"));
        assert_eq!(revision_textes_sure(&extrait["recette"]).as_deref(), Some("c423868cf20b90ae"));
        assert_eq!(revision_textes_sure(&json!({"revision": null, "revision_textes": null, "url": "/api/jeux/v1/serveurs/palworld/client"})), None);
        assert_eq!(revision_textes_sure(&json!({"revision": "1", "url": "/api/jeux/v1/serveurs/palworld/client"})), None, "liste plus ancienne");
        // `revision` servie, `revision_textes` null : traitée comme une liste plus ancienne (la révision seule compte).
        let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
        v["serveurs"][1]["recette"]["revision_textes"] = Value::Null;
        let l = lire_reponse(v.to_string().as_bytes()).unwrap();
        let p = l.iter().find(|s| s.cle == "palworld").unwrap();
        assert_eq!((p.recette.as_deref(), p.recette_textes.as_deref()), (Some("62e415e3fcc2a073"), None));
        assert_eq!(revision_textes_sure(&json!({"revision_textes": "a b"})), None);
        // Le mode simulé sert la même forme.
        let l = lire_reponse(REPONSE_SIMULEE.as_bytes()).unwrap();
        assert_eq!(l.iter().map(|s| (s.recette.as_deref(), s.recette_textes.as_deref())).collect::<Vec<_>>(), vec![(Some("782efe79603f6d8d"), Some("675525c4ebd6d912")), (Some("62e415e3fcc2a073"), Some("c423868cf20b90ae"))]);
        // SV7 : la liste simulée et la recette simulée de Minecraft disent les mêmes révisions (jamais relue à chaque relevé).
        let r: Value = serde_json::from_str(RECETTE_SIMULEE_MINECRAFT).unwrap();
        assert_eq!((r["revision"].as_str(), r["revision_textes"].as_str()), (Some("782efe79603f6d8d"), Some("675525c4ebd6d912")));
        // Une liste plus ancienne (relevé réel sans `revision_textes`) : rien.
        assert!(reel("mineur").iter().all(|s| s.recette.is_some() && s.recette_textes.is_none()));
        // La règle : même révision, même lecteur, et la même révision des textes SEULEMENT si la liste la sert.
        let g = RecetteGardee { revision: "r".into(), revision_textes: Some("t".into()), lecteur: LECTEUR_RECETTE, jouer: None, refusee: false, programme: None };
        assert!(g.a_jour("r", Some("t")) && g.a_jour("r", None));
        assert!(!g.a_jour("r", Some("t2")) && !g.a_jour("r2", Some("t")));
        let ancien = RecetteGardee { revision_textes: None, ..g.clone() };
        assert!(ancien.a_jour("r", None) && !ancien.a_jour("r", Some("t")), "un cache d'avant le besoin 67 est relu une fois");
        // Un cache écrit avant le besoin 67 se lit encore.
        let lu: RecetteGardee = serde_json::from_str(r#"{"revision":"r","lecteur":1,"jouer":null,"refusee":false}"#).unwrap();
        assert_eq!(lu.revision_textes, None);
    }

    /// Besoin 67 : la recette est relue quand SEULE `revision_textes` change ; les deux révisions null → recette
    /// illisible (rien n'est lu) ; une liste sans `revision_textes` garde la règle d'avant.
    #[tokio::test]
    async fn la_recette_est_relue_quand_seuls_ses_textes_changent() {
        let m = MockServer::start();
        let avec = |textes: Value| {
            let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
            v["serveurs"][1]["recette"]["revision_textes"] = textes;
            v.to_string()
        };
        let corps = |textes: &str| {
            let mut v: Value = serde_json::from_str(&brut("palworld")).unwrap();
            v["revision_textes"] = json!(textes);
            v.to_string()
        };
        // 1. Une liste plus ancienne (sans `revision_textes`) : lue une fois, puis plus relue (règle d'avant).
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let mut pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(200).body(brut("palworld"));
        });
        let _mc = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
            t.status(200).body(brut("minecraft-hikari"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        n.serveurs().await.unwrap();
        pal.assert_hits(1);
        // La révision des textes du CORPS est gardée par profil.
        let dossier = n.session().await.unwrap().dossier.clone();
        assert_eq!(lire_recettes(&dossier)["palworld"].revision_textes.as_deref(), Some("c423868cf20b90ae"));
        // 2. La liste sert maintenant la même révision des textes : rien à relire.
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(avec(json!("c423868cf20b90ae")));
        });
        n.serveurs().await.unwrap();
        pal.assert_hits(1);
        // 3. Seule `revision_textes` change (même `revision`) : relue, une fois.
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(avec(json!("t2")));
        });
        pal.delete();
        pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(200).body(corps("t2"));
        });
        n.serveurs().await.unwrap();
        n.serveurs().await.unwrap();
        pal.assert_hits(1);
        assert_eq!(lire_recettes(&dossier)["palworld"].revision_textes.as_deref(), Some("t2"));
        // 4. Les deux révisions null (recette illisible chez Firehouse) : rien n'est lu, aucun bouton.
        liste.delete();
        let _liste = m.mock(|w, t| {
            let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
            v["serveurs"][1]["recette"]["revision"] = Value::Null;
            v["serveurs"][1]["recette"]["revision_textes"] = Value::Null;
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(v.to_string());
        });
        let l = n.serveurs().await.unwrap();
        let p = l.serveurs.iter().find(|s| s.cle == "palworld").unwrap();
        assert!(p.recette.is_none() && p.recette_textes.is_none() && p.jouer.is_none() && !p.recette_hors_contrat);
        pal.assert_hits(1);
        assert!(!lire_recettes(&dossier).contains_key("palworld"), "oubliée, comme une recette illisible");
    }

    /// Besoin 67 : un `serveurs-recettes.json` écrit AVANT le besoin 67 (sans `revision_textes`) sur le disque, puis une
    /// liste qui sert `revision_textes` : exactement UNE relecture de /client, puis plus aucune.
    #[tokio::test]
    async fn un_ancien_cache_est_relu_une_seule_fois_quand_la_liste_sert_les_textes() {
        let m = MockServer::start();
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(200).body(brut("palworld"));
        });
        let _mc = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
            t.status(200).body(brut("minecraft-hikari"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        pal.assert_hits(1);
        // Le cache tel qu'un Frogtend d'avant le besoin 67 l'écrivait : sans la clé `revision_textes`.
        let dossier = n.session().await.unwrap().dossier.clone();
        let mut ancien: Value = serde_json::from_slice(&std::fs::read(fichier_recettes(&dossier)).unwrap()).unwrap();
        for (_, g) in ancien.as_object_mut().unwrap().iter_mut() {
            g.as_object_mut().unwrap().remove("revision_textes");
        }
        std::fs::write(fichier_recettes(&dossier), serde_json::to_vec(&ancien).unwrap()).unwrap();
        assert!(!std::fs::read_to_string(fichier_recettes(&dossier)).unwrap().contains("revision_textes"));
        // Une liste ancienne : toujours rien à relire.
        n.serveurs().await.unwrap();
        pal.assert_hits(1);
        // La liste sert maintenant `revision_textes` : une relecture, une seule.
        liste.delete();
        let _liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(serde_json::to_string(&serde_json::from_str::<Value>(REPONSE_SIMULEE).unwrap()).unwrap());
        });
        n.serveurs().await.unwrap();
        n.serveurs().await.unwrap();
        n.serveurs().await.unwrap();
        pal.assert_hits(2);
        assert_eq!(lire_recettes(&dossier)["palworld"].revision_textes.as_deref(), Some("c423868cf20b90ae"));
    }

    /// La liste réelle (admin) avec la révision de la recette de Palworld changée en `rev`.
    fn liste_avec_revision(rev: &str) -> String {
        let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
        v["serveurs"][1]["recette"]["revision"] = json!(rev);
        v.to_string()
    }

    #[tokio::test]
    async fn la_recette_est_lue_une_fois_par_revision_gardee_par_profil_et_jamais_suivie_ailleurs() {
        let m = MockServer::start();
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client").header("authorization", "Bearer jeton-test");
            t.status(200).header("X-Api-Jeux-Version", "1.56").body(brut("palworld"));
        });
        let mc = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
            t.status(200).body(brut("minecraft-hikari"));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, id) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        let l = n.serveurs().await.unwrap();
        let p = l.serveurs.iter().find(|s| s.cle == "palworld").unwrap();
        let j = p.jouer.as_ref().expect("jouable");
        assert_eq!((j.jeu.as_str(), j.appid.as_str(), j.adresse.as_str()), ("Palworld", "1623730", "pal-1.ecto1.me:8211"));
        // 01/12 : l'id local du jeu, calculé par Frogtend (celui de la ludothèque, vu au journal).
        assert_eq!(j.id_jeu, Some(-2525584267351084));
        let mc_srv = l.serveurs.iter().find(|s| s.cle == "minecraft-hikari").unwrap();
        assert!(mc_srv.jouer.is_none() && !mc_srv.recette_hors_contrat, "Minecraft : jamais la forme Steam");
        // SV5 : la forme « programme », avec l'id de la partie calculé par Frogtend.
        let p = mc_srv.programme.as_ref().expect("programme");
        assert_eq!(p.id_jeu, Some(id_partie_serveur("minecraft-hikari")));
        assert_eq!(p.arguments, ["--launch", "Hikari", "--server", "mc1.hikari-no-sekai.fr:25565"]);
        // Gardée par profil, sans secret ; le journal ne dit ni l'adresse ni le numéro Steam.
        let dossier = n.session().await.unwrap().dossier.clone();
        let texte = std::fs::read_to_string(fichier_recettes(&dossier)).unwrap();
        assert!(texte.contains("1623730") && !texte.contains("…") && !texte.contains("mot_de_passe"), "{texte}");
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : recette palworld lue (jouable)") && journal.contains("serveurs : recette minecraft-hikari lue (jouable sur place)"), "{journal}");
        assert!(!journal.contains("ecto1") && !journal.contains("1623730") && !journal.contains("mc1.") && !journal.contains("prismlauncher"), "{journal}");
        // Relue seulement quand sa révision change.
        n.serveurs().await.unwrap();
        pal.assert_hits(1);
        mc.assert_hits(1);
        // … ou quand Frogtend sait lire plus de formes (un lecteur plus récent relit tout, Minecraft compris).
        let mut g = lire_recettes(&dossier);
        for x in g.values_mut() {
            x.lecteur = LECTEUR_RECETTE - 1;
        }
        std::fs::write(fichier_recettes(&dossier), serde_json::to_vec(&g).unwrap()).unwrap();
        n.serveurs().await.unwrap();
        pal.assert_hits(2);
        mc.assert_hits(2);
        n.serveurs().await.unwrap();
        pal.assert_hits(2);
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_revision("nouvelle"));
        });
        n.serveurs().await.unwrap();
        pal.assert_hits(3);
        mc.assert_hits(2);
        // Hors ligne : la dernière liste garde de quoi jouer (sans bouton : l'état est ancien).
        n.ouvrir(&id, None, &Connexion { adresse: INJOIGNABLE.into(), simule: false }).await.unwrap();
        let h = n.serveurs().await.unwrap();
        assert_eq!(h.etat, "hors_ligne");
        assert!(h.serveurs.iter().any(|s| s.jouer.is_some()));
        // Un autre profil ne voit jamais la recette lue pour Seb.
        let autre = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        n.ouvrir(&autre, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        assert!(!fichier_recettes(&n.session().await.unwrap().dossier).exists());
        liste.delete();
        // Une liste dont l'adresse de la recette pointe ailleurs : jamais suivie.
        let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
        v["serveurs"][1]["recette"] = json!({"revision": "autre", "url": "/api/jeux/v1/serveurs/minecraft-hikari/installeur"});
        let installeur = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/installeur");
            t.status(200).body("x");
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(v.to_string());
        });
        let l = n.serveurs().await.unwrap();
        assert!(l.serveurs.iter().find(|s| s.cle == "palworld").unwrap().jouer.is_none());
        installeur.assert_hits(0);
    }

    #[tokio::test]
    async fn une_recette_absente_refusee_ou_injoignable() {
        let m = MockServer::start();
        let mut liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let mut pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(200).body(recette_modifiee("palworld", |v| v["actions"][0]["boutiques"]["epic"] = json!("x")));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, _) = noyau_firehouse(d.path(), &m.base_url(), "Seb").await;
        let p = |l: &Lecture| l.serveurs.iter().find(|s| s.cle == "palworld").unwrap().clone();
        let l = n.serveurs().await.unwrap();
        assert!(p(&l).recette_hors_contrat && p(&l).jouer.is_none(), "une boutique inconnue : refusée en entier");
        // La recette devient jouable (nouvelle révision), puis Firehouse tombe pendant la relecture suivante : la
        // recette d'avant reste ; un 404 l'oublie, et n'est pas redemandé tant que la révision ne change pas.
        pal.delete();
        pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(200).body(brut("palworld"));
        });
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_revision("r2"));
        });
        assert!(p(&n.serveurs().await.unwrap()).jouer.is_some());
        pal.delete();
        pal = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(503).body("{}");
        });
        liste.delete();
        liste = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_revision("r3"));
        });
        assert!(p(&n.serveurs().await.unwrap()).jouer.is_some(), "panne : la recette d'avant reste");
        assert!(pal.hits() >= 1);
        pal.delete();
        let mut absente = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        assert!(p(&n.serveurs().await.unwrap()).jouer.is_none(), "404 : oubliée");
        assert!(p(&n.serveurs().await.unwrap()).jouer.is_none());
        absente.assert_hits(1);
        liste.delete();
        // Un refus stable (403) : rien à lire pour cette révision, pas redemandé.
        absente.delete();
        let refus403 = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(403).json_body(json!({"ok": false, "code": "droits", "detail": "non"}));
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(liste_avec_revision("r4"));
        });
        assert!(p(&n.serveurs().await.unwrap()).jouer.is_none());
        assert!(p(&n.serveurs().await.unwrap()).jouer.is_none());
        refus403.assert_hits(1);
        // Un 401 sur la recette : dit tout de suite (la liste échoue, l'interface s'arrête), une seule demande.
        let m2 = MockServer::start();
        m2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(brut("admin"));
        });
        let refus: Vec<_> = ["minecraft-hikari", "palworld"]
            .iter()
            .map(|cle| {
                m2.mock(|w, t| {
                    w.method(GET).path(format!("/api/jeux/v1/serveurs/{cle}/client"));
                    t.status(401).json_body(json!({"ok": false, "code": "connexion"}));
                })
            })
            .collect();
        let d2 = tempfile::tempdir().unwrap();
        let (n2, _) = noyau_firehouse(d2.path(), &m2.base_url(), "Seb").await;
        assert!(matches!(n2.serveurs().await, Err(Erreur::JetonRefuse(_))));
        assert_eq!(refus.iter().map(|r| r.hits()).sum::<usize>(), 1, "une seule demande, puis plus rien");
        assert!(!fichier_recettes(&n2.session().await.unwrap().dossier).exists(), "rien de gardé");
    }

    /// Mode simulé : la liste et les corps des recettes portent les mêmes révisions — chaque recette n'est lue qu'une fois.
    #[tokio::test]
    async fn le_mode_simule_ne_relit_pas_les_recettes_a_chaque_releve() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        n.serveurs().await.unwrap();
        n.serveurs().await.unwrap();
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert_eq!(journal.matches("recette minecraft-hikari lue").count(), 1, "{journal}");
        assert_eq!(journal.matches("recette palworld lue").count(), 1, "{journal}");
    }

    #[tokio::test]
    async fn le_mode_simule_donne_de_quoi_jouer_a_palworld() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        let l = n.serveurs().await.unwrap();
        let p = l.serveurs.iter().find(|s| s.cle == "palworld").unwrap();
        assert_eq!(p.jouer.as_ref().map(|j| j.appid.as_str()), Some("1623730"));
        let mc = l.serveurs.iter().find(|s| s.cle == "minecraft-hikari").unwrap();
        assert!(mc.jouer.is_none());
        // SV5 : la recette réelle de Minecraft, servie en mode simulé.
        assert_eq!(mc.programme.as_ref().map(|p| p.programme.as_str()), Some("prismlauncher.exe"));
    }

    /// Un dossier Steam de test (jamais la vraie bibliothèque) : Palworld dans l'état `etat` (`None` : aucun manifeste).
    fn steam_de_test(d: &Path, etat: Option<u64>) -> PathBuf {
        let steam = d.join("Steam");
        std::fs::create_dir_all(steam.join("steamapps/common/Palworld")).unwrap();
        let f = steam.join("steamapps/appmanifest_1623730.acf");
        match etat {
            Some(e) => std::fs::write(&f, format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"1623730\"\n\t\"name\"\t\t\"Palworld\"\n\t\"StateFlags\"\t\t\"{e}\"\n\t\"installdir\"\t\t\"Palworld\"\n}}\n")).unwrap(),
            None => {
                let _ = std::fs::remove_file(&f);
            }
        }
        steam
    }

    /// Un Frogtend dont la dernière liste (admin réelle, recette réelle) a Palworld au statut `statut`.
    async fn noyau_avec_palworld(d: &Path, statut: &str) -> (Noyau, String, MockServer) {
        let m = MockServer::start();
        let mut v: Value = serde_json::from_str(&brut("admin")).unwrap();
        v["serveurs"][1]["statut"] = json!(statut);
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(v.to_string());
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(200).body(brut("palworld"));
        });
        let (n, id) = noyau_firehouse(d, &m.base_url(), "Seb").await;
        n.serveurs().await.unwrap();
        (n, id, m)
    }

    #[tokio::test]
    async fn l_etat_et_l_installation_du_jeu_d_un_serveur() {
        use crate::boutiques::EtatAppSteam as E;
        let d = tempfile::tempdir().unwrap();
        let (n, id, _m) = noyau_avec_palworld(d.path(), "en_ligne").await;
        let steam = steam_de_test(d.path(), None);
        assert_eq!(n.serveur_etat_jeu(&id, "palworld", None).await.unwrap(), E::SteamAbsent);
        assert_eq!(n.serveur_etat_jeu(&id, "palworld", Some(steam.clone())).await.unwrap(), E::PasInstalle);
        // L'adresse d'installation vient de la recette (jamais de l'interface).
        assert_eq!(n.serveur_adresse_installation(&id, "palworld", Some(steam.clone())).await.unwrap(), "steam://install/1623730");
        match n.serveur_adresse_installation(&id, "palworld", None).await {
            Err(Erreur::Refus(m)) => assert!(m.starts_with("Il faut Steam pour jouer à Palworld"), "{m}"),
            autre => panic!("{autre:?}"),
        }
        steam_de_test(d.path(), Some(1026));
        assert_eq!(n.serveur_etat_jeu(&id, "palworld", Some(steam.clone())).await.unwrap(), E::EnTelechargement);
        assert!(matches!(n.serveur_adresse_installation(&id, "palworld", Some(steam.clone())).await, Err(Erreur::Refus(_))));
        steam_de_test(d.path(), Some(4));
        assert_eq!(n.serveur_etat_jeu(&id, "palworld", Some(steam.clone())).await.unwrap(), E::Pret);
        assert!(matches!(n.serveur_adresse_installation(&id, "palworld", Some(steam.clone())).await, Err(Erreur::Refus(_))), "déjà installé");
        // Minecraft (pas de SV4), une clé inconnue ou douteuse, un autre profil : refusés.
        for cle in ["minecraft-hikari", "inconnu", "../palworld"] {
            assert!(matches!(n.serveur_etat_jeu(&id, cle, Some(steam.clone())).await, Err(Erreur::Refus(_))), "{cle}");
        }
        assert!(matches!(n.serveur_etat_jeu("autre-profil", "palworld", Some(steam.clone())).await, Err(Erreur::Perimee(_))));
    }

    #[tokio::test]
    async fn jouer_seulement_serveur_allume_et_jeu_installe_puis_par_sa_carte_steam() {
        let d = tempfile::tempdir().unwrap();
        let (n, id, _m) = noyau_avec_palworld(d.path(), "arrete").await;
        let steam = steam_de_test(d.path(), Some(4));
        assert!(matches!(n.serveur_jeu_a_lancer(&id, "palworld", Some(steam.clone())).await, Err(Erreur::Refus(_))), "serveur éteint");
        let d2 = tempfile::tempdir().unwrap();
        let (n, id, _m2) = noyau_avec_palworld(d2.path(), "en_ligne").await;
        let steam = steam_de_test(d2.path(), None);
        assert!(matches!(n.serveur_jeu_a_lancer(&id, "palworld", Some(steam.clone())).await, Err(Erreur::Refus(_))), "pas installé");
        steam_de_test(d2.path(), Some(6));
        assert_eq!(n.serveur_jeu_a_lancer(&id, "palworld", Some(steam.clone())).await.unwrap(), "1623730", "Steam fera la mise à jour");
        steam_de_test(d2.path(), Some(4 | 64));
        assert!(matches!(n.serveur_jeu_a_lancer(&id, "palworld", Some(steam.clone())).await, Err(Erreur::Refus(_))), "déjà ouvert");
        // « ▶ Reprendre la partie » : le jeu déjà ouvert est accepté (jeu_jouer le rattrape).
        assert_eq!(n.serveur_jeu_a_lancer_ou_reprendre(&id, "palworld", Some(steam.clone()), true).await.unwrap(), "1623730");
        steam_de_test(d2.path(), Some(4));
        let appid = n.serveur_jeu_a_lancer(&id, "palworld", Some(steam.clone())).await.unwrap();
        // Sans sa carte Steam dans la ludothèque : dit, jamais lancé (sa carte sera rangée, elle seule).
        assert!(matches!(n.serveur_jeu_lancable(&id, "palworld", &appid).await, Err(Erreur::Refus(_))));
        let jid = n.serveur_preparer_partie(&id, "palworld", Some(steam.clone())).await.unwrap();
        assert_eq!(jid, crate::ludotheque::id_boutique("steam", "1623730"));
        assert!(n.jeu_jouable(jid).await.is_ok(), "le chemin normal d'un jeu Steam");
        // Une 2e partie : rien n'est réécrit, le même numéro.
        assert_eq!(n.serveur_preparer_partie(&id, "palworld", Some(steam.clone())).await.unwrap(), jid);
        // Un autre numéro que celui de la recette : refusé.
        assert!(matches!(n.serveur_jeu_lancable(&id, "palworld", "620").await, Err(Erreur::Refus(_))));
        let journal = std::fs::read_to_string(d2.path().join("journal.txt")).unwrap();
        assert!(journal.contains(&format!("serveurs : jouer palworld → jeu {jid} prêt à lancer")), "{journal}");
        assert!(!journal.contains("ecto1"), "{journal}");
    }

    #[tokio::test]
    async fn palworld_seul_est_range_jamais_les_autres_jeux_steam_ni_en_double_ni_chez_un_autre_profil() {
        use crate::boutiques::JeuBoutique;
        let d = tempfile::tempdir().unwrap();
        let (n, seb, m) = noyau_avec_palworld(d.path(), "en_ligne").await;
        // Le Steam de test : Palworld ET Portal 2 installés (import automatique décoché : aucun n'est rangé).
        let steam = steam_de_test(d.path(), Some(4));
        std::fs::create_dir_all(steam.join("steamapps/common/Portal 2")).unwrap();
        std::fs::write(steam.join("steamapps/appmanifest_620.acf"), "\"AppState\"\n{\n\t\"appid\"\t\t\"620\"\n\t\"name\"\t\t\"Portal 2\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"installdir\"\t\t\"Portal 2\"\n}\n").unwrap();
        // Une carte Steam déjà rangée chez Seb (pas installée) : elle ne doit pas bouger.
        let ancien: JeuBoutique = serde_json::from_value(json!({"id": "400", "nom": "Portal", "minutes": 12, "derniere": 0, "installe": false})).unwrap();
        let s = n.session().await.unwrap();
        n.ranger_installes_sans_reunir(&s, "steam", std::slice::from_ref(&ancien)).unwrap();
        let carte_400 = s.verrou().jeu(crate::ludotheque::id_boutique("steam", "400")).unwrap();
        assert!(carte_400.is_some());
        let (pal, portal2) = (crate::ludotheque::id_boutique("steam", "1623730"), crate::ludotheque::id_boutique("steam", "620"));
        // Un autre profil ouvert entre-temps : rien n'est rangé, ni chez lui ni chez Seb.
        let niece = n.creer_profil("Nièce", None, Some("jeton-autre")).unwrap().id;
        n.ouvrir(&niece, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        assert!(matches!(n.serveur_ranger_jeu(&seb, "palworld", "1623730", Some(steam.clone())).await, Err(Erreur::Perimee(_))));
        assert!(!n.session().await.unwrap().verrou().contient(pal).unwrap(), "rien chez la nièce");
        assert!(n.registre().jeu(pal).unwrap().is_none(), "ni au registre du PC");
        n.ouvrir(&seb, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        n.serveurs().await.unwrap();
        // Palworld seul : sa carte et sa ligne au registre.
        assert!(n.serveur_ranger_jeu(&seb, "palworld", "1623730", Some(steam.clone())).await.unwrap());
        let s = n.session().await.unwrap();
        let carte = s.verrou().jeu(pal).unwrap().expect("la carte de Palworld");
        assert_eq!((carte.titre.as_str(), carte.source.as_deref(), carte.boutique.as_deref(), carte.installe), ("Palworld", Some("steam"), Some("steam"), Some(true)));
        assert!(n.registre().jeu(pal).unwrap().is_some_and(|j| j.installation.and_then(|i| i.boutique).is_some_and(|b| b.source == "steam" && b.cle == "1623730")));
        assert!(n.jeu_jouable(pal).await.is_ok());
        // Les autres jeux Steam installés NON rangés ; la carte d'avant intacte.
        assert!(!s.verrou().contient(portal2).unwrap(), "Portal 2 n'est pas rangé");
        assert!(n.registre().jeu(portal2).unwrap().is_none());
        assert_eq!(s.verrou().jeu(crate::ludotheque::id_boutique("steam", "400")).unwrap(), carte_400, "intacte");
        assert_eq!(s.verrou().ids_de_source("steam").unwrap().len(), 2, "Portal (d'avant) et Palworld");
        // Rien en double si la carte existe déjà : rien n'est réécrit.
        assert!(!n.serveur_ranger_jeu(&seb, "palworld", "1623730", Some(steam.clone())).await.unwrap());
        assert_eq!(s.verrou().ids_de_source("steam").unwrap().len(), 2);
        // Un autre numéro que celui de la recette, Steam absent, jeu pas installé : refusés, rien de rangé.
        assert!(matches!(n.serveur_ranger_jeu(&seb, "palworld", "620", Some(steam.clone())).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.serveur_ranger_jeu(&seb, "palworld", "1623730", None).await, Err(Erreur::Refus(_))));
        // La nièce : jamais la carte rangée chez Seb.
        n.ouvrir(&niece, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        assert!(!n.session().await.unwrap().verrou().contient(pal).unwrap());
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert_eq!(journal.matches("carte du jeu").count(), 1, "{journal}");
    }

    /// L'installation notée au registre du PC pour Palworld (son dossier), s'il y en a une.
    fn dossier_au_registre(n: &Noyau) -> Option<String> {
        let id = crate::ludotheque::id_boutique("steam", "1623730");
        n.registre().jeu(id).unwrap().and_then(|j| j.installation).filter(|i| i.boutique.as_ref().is_some_and(|b| b.source == "steam" && b.cle == "1623730")).map(|i| i.dossier)
    }

    #[tokio::test]
    async fn desinstalle_hors_de_frogtend_puis_reinstalle_la_partie_redevient_lancable() {
        let d = tempfile::tempdir().unwrap();
        let (n, seb, _m) = noyau_avec_palworld(d.path(), "en_ligne").await;
        let steam = steam_de_test(d.path(), Some(4));
        let jid = n.serveur_preparer_partie(&seb, "palworld", Some(steam.clone())).await.unwrap();
        // Ce que fait la synchronisation de Steam quand le jeu a été désinstallé hors de Frogtend avec du temps de jeu :
        // la ligne reste, SANS installation (`synchroniser_boutique`).
        n.registre().changer_installation(jid, None).unwrap();
        assert_eq!(dossier_au_registre(&n), None);
        // Steam l'a réinstallé : la partie se prépare et l'installation est revenue (jamais « Installe d'abord le jeu »).
        assert_eq!(n.serveur_preparer_partie(&seb, "palworld", Some(steam.clone())).await.unwrap(), jid);
        assert_eq!(dossier_au_registre(&n).as_deref(), Some(steam.join("steamapps").join("common").join("Palworld").to_string_lossy().as_ref()));
        assert!(n.jeu_jouable(jid).await.is_ok());
        let s = n.session().await.unwrap();
        assert_eq!(s.verrou().ids_de_source("steam").unwrap().len(), 1, "jamais en double");
    }

    #[tokio::test]
    async fn deplace_dans_une_autre_bibliotheque_l_installation_suit() {
        let d = tempfile::tempdir().unwrap();
        let (n, seb, _m) = noyau_avec_palworld(d.path(), "en_ligne").await;
        let steam = steam_de_test(d.path(), Some(4));
        let jid = n.serveur_preparer_partie(&seb, "palworld", Some(steam.clone())).await.unwrap();
        assert_eq!(dossier_au_registre(&n).as_deref(), Some(steam.join("steamapps").join("common").join("Palworld").to_string_lossy().as_ref()));
        // Steam a déplacé Palworld dans une autre bibliothèque (de test).
        let autre = d.path().join("SteamLibrary");
        std::fs::create_dir_all(autre.join("steamapps/common/Palworld")).unwrap();
        std::fs::rename(steam.join("steamapps/appmanifest_1623730.acf"), autre.join("steamapps/appmanifest_1623730.acf")).unwrap();
        std::fs::remove_dir(steam.join("steamapps/common/Palworld")).unwrap();
        std::fs::write(
            steam.join("steamapps/libraryfolders.vdf"),
            format!("\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n", autre.display().to_string().replace('\\', "\\\\")),
        )
        .unwrap();
        assert_eq!(n.serveur_preparer_partie(&seb, "palworld", Some(steam.clone())).await.unwrap(), jid);
        assert_eq!(dossier_au_registre(&n).as_deref(), Some(autre.join("steamapps").join("common").join("Palworld").to_string_lossy().as_ref()), "le nouveau dossier est suivi");
    }

    #[tokio::test]
    async fn un_jeu_pas_installe_n_est_jamais_range() {
        let d = tempfile::tempdir().unwrap();
        let (n, seb, _m) = noyau_avec_palworld(d.path(), "en_ligne").await;
        let steam = steam_de_test(d.path(), Some(1026));
        assert!(matches!(n.serveur_ranger_jeu(&seb, "palworld", "1623730", Some(steam)).await, Err(Erreur::Refus(_))));
        assert!(!n.session().await.unwrap().verrou().contient(crate::ludotheque::id_boutique("steam", "1623730")).unwrap());
    }
}
