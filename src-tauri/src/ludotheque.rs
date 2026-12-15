//! La ludothèque d'un profil : le catalogue reçu de Firehouse, gardé en cache sur ce PC (SQLite, un fichier par
//! profil), pour rester consultable hors ligne.
//!
//! Règle : rien de ce qui a été reçu pour un profil n'est lu pour un autre. Chaque profil a son propre fichier.
//!
//! La forme exacte de `/plateformes` et `/catalogue` n'est pas encore écrite dans le contrat : la lecture est
//! TOLÉRANTE (voir `lire_plateformes` et `lire_page`) et c'est le seul endroit à ajuster.

use crate::erreurs::Resultat;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Plateforme {
    /// Le nom LaunchBox : la CLÉ partout (caches, réglages par système, chemins, filtres).
    pub nom: String,
    pub jeux: u64,
    /// Le nom court choisi par Seb (contrat 1.27 : « Mega Drive ») — pour l'AFFICHAGE seulement ; absent : `nom`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nom_affiche: Option<String>,
    /// L'entrée reçue telle quelle (contrat 1.28 : images, fabricant, description…), gardée pour la fiche du système.
    #[serde(default, skip_serializing)]
    pub fiche: Option<Value>,
    /// L'empreinte de l'icône monochrome du système (contrat 1.28), s'il en a une : la colonne des plateformes la
    /// montre teintée par le thème (l'image vient par le protocole `systeme`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icone: Option<String>,
}

/// La version du schéma des résumés gardés : quand elle change, la synchronisation suivante relit TOUT le catalogue
/// une fois (les jeux déjà en cache n'auraient jamais les nouveaux champs : l'incrément ne relit que ce qui a changé).
/// « 2 » (18/10) : `images`, `medias_empreinte`, `documents`, `documents_empreinte` (contrats 1.6 et 1.7).
/// « 3 » (18/10, 0.67.1) : assainit les caches où le mode simulé avait rangé ses jeux d'exemple (avant qu'il ait son
/// dossier à part) — tout est relu, et les fiches gardées repartent de zéro (celle de Dune pouvait être l'exemple).
/// « 4 » (15/12, contrat 1.69) : `origine` et `boutiques` (les fiches des jeux de boutique).
pub const SCHEMA_CATALOGUE: &str = "4";

/// Un visuel mis en avant pour un type (contrat 1.6, `images` du catalogue) : ses dimensions d'ORIGINE et son
/// empreinte (le visuel gardé n'est relu que quand elle change).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ImageResume {
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub largeur: Option<u32>,
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub hauteur: Option<u32>,
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub empreinte: Option<String>,
}

/// Lecture TOLÉRANTE d'un champ facultatif : une valeur illisible devient `None`, jamais une erreur (sinon tout le
/// jeu serait écarté de la page, et sortirait du cache à la relecture complète).
fn tolerant<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(d: D) -> Result<Option<T>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(serde_json::from_value(v).ok())
}

/// `images` : chaque type lu à part (un type illisible est laissé, pas tous) ; `null` ou autre chose qu'un objet :
/// `None` (inconnu).
fn images_tolerantes<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<BTreeMap<String, ImageResume>>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(v.as_object().map(|m| {
        m.iter()
            .filter_map(|(k, x)| serde_json::from_value::<ImageResume>(x.clone()).ok().map(|i| (k.clone(), i)))
            .collect()
    }))
}

/// Une ligne de `boutiques` (contrat 1.69) : la boutique (`steam`, `epic`, `gog`…) et l'id du jeu DANS elle (appid
/// Steam, AppName Epic, id GOG).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LigneBoutique {
    pub source: String,
    pub id: String,
}

/// `boutiques` : chaque ligne lue à part (une ligne illisible ou vide est laissée, pas toutes) ; `null` ou autre
/// chose qu'un tableau : `None` (inconnu). Un id numérique (appid Steam envoyé en nombre) est lu comme texte.
fn boutiques_tolerantes<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<LigneBoutique>>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(v.as_array().map(|l| {
        l.iter()
            .filter_map(|x| {
                let source = x.get("source")?.as_str()?.trim().to_ascii_lowercase();
                let id = match x.get("id")? {
                    Value::String(s) => s.trim().to_string(),
                    Value::Number(n) => n.to_string(),
                    _ => return None,
                };
                (!source.is_empty() && !id.is_empty()).then_some(LigneBoutique { source, id })
            })
            .collect()
    }))
}

/// Contrat 1.69 : une fiche « de boutique » (possédée dans une boutique, sans version chez Firehouse). Seul `origine`
/// le dit, jamais `versions == 0` (un jeu en attente a aussi 0 version).
pub fn est_fiche_boutique(j: &JeuResume) -> bool {
    j.origine.as_deref() == Some("boutique")
}

/// Ce qu'une carte de la grille affiche d'un jeu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct JeuResume {
    pub id: i64,
    pub titre: String,
    #[serde(default)]
    pub annee: Option<i64>,
    #[serde(default)]
    pub plateforme: String,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub developpeur: Option<String>,
    #[serde(default)]
    pub editeur: Option<String>,
    #[serde(default)]
    pub statut: Option<String>,
    /// Firehouse a-t-il une jaquette pour ce jeu ? (`None` : inconnu, on essaie.)
    #[serde(default)]
    pub jaquette: Option<bool>,
    /// Change quand la jaquette change : la jaquette gardée n'est retéléchargée que dans ce cas.
    #[serde(default)]
    pub jaquette_empreinte: Option<String>,
    /// Nombre de versions rangées dans Firehouse.
    #[serde(default)]
    pub versions: Option<u32>,
    /// Dernière modification de la fiche dans Firehouse.
    #[serde(default)]
    pub maj_le: Option<String>,
    /// Les visuels mis en avant par type (contrat 1.6) : `None` = pas encore relu (on essaie), une liste vide = aucun
    /// visuel (rien à demander, comme tout MS-DOS au 16/10).
    #[serde(default, deserialize_with = "images_tolerantes", skip_serializing_if = "Option::is_none")]
    pub images: Option<BTreeMap<String, ImageResume>>,
    /// Change dès qu'UN visuel du jeu change (pour la galerie, `/jeu/{id}/medias`).
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub medias_empreinte: Option<String>,
    /// Les documents par type (contrat 1.7 : `{"livret": 1, "musique": 1}`).
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub documents: Option<BTreeMap<String, u32>>,
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub documents_empreinte: Option<String>,
    // --- Contrat 1.69 : les fiches des jeux PC de boutique ---
    /// `firehouse` (Firehouse a, ou aura, les fichiers du jeu) ou `boutique` (fiche possédée sans aucune version :
    /// rien à installer depuis Firehouse). `None` : serveur d'avant 1.69. Jamais déduit de `versions` (un jeu en
    /// attente a aussi 0 version) : voir `est_fiche_boutique`.
    #[serde(default, deserialize_with = "tolerant", skip_serializing_if = "Option::is_none")]
    pub origine: Option<String>,
    /// Les lignes de la bibliothèque de CE profil pour ce jeu (`source` et `id` de `PUT /pc/bibliotheque`) : de quoi
    /// relier la fiche aux cartes du PC (`id_boutique(source, id)`). `[]` si le profil ne possède pas le jeu.
    /// (Pas `boutique`/`source` : ces noms sont déjà ceux des cartes du PC.)
    #[serde(default, deserialize_with = "boutiques_tolerantes", skip_serializing_if = "Option::is_none")]
    pub boutiques: Option<Vec<LigneBoutique>>,
    // --- Jeux des boutiques de la personne (lot 9, id NÉGATIF ; jamais dans le catalogue de Firehouse) ---
    /// D'où vient la ligne : `steam` (API Steam) ou `galaxy` (GOG Galaxy) ; absent pour Firehouse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// La boutique (`steam`, `gog`, `epic`, `xboxone`, `uplay`, `origin`…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boutique: Option<String>,
    /// L'identifiant du jeu dans sa source (appid Steam, `releaseKey` de Galaxy).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cle_boutique: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installe: Option<bool>,
    /// La jaquette (adresse publique) d'un jeu de boutique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u64>,
    /// Succès (obtenus, total) d'un jeu de boutique, quand la source les donne (GOG Galaxy).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub succes: Option<(u32, u32)>,
    // --- A6c (Seb, 21/10) : un jeu possédé sur plusieurs boutiques = UNE carte ---
    /// Les copies du même jeu que GOG Galaxy relie (`allGameReleases` : « steam_620 », « gog_123 »…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub releases: Option<Vec<String>>,
    /// Ce jeu réunit plusieurs copies (seule la carte maîtresse est montrée) : toutes, la maîtresse d'abord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<Vec<CopieBoutique>>,
    /// `false` : une copie réunie sous une autre carte (toujours cachée ; un filtre par sa boutique trouve la carte maîtresse).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maitre: Option<bool>,
    /// Les valeurs propres de la copie (avant la réunion : la carte maîtresse montre le total).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub propre: Option<(Option<bool>, Option<u64>)>,
}

/// Une copie d'un jeu réuni (A6c).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CopieBoutique {
    pub id: i64,
    pub boutique: String,
    #[serde(default)]
    pub cle: String,
    #[serde(default)]
    pub installe: bool,
    #[serde(default)]
    pub minutes: u64,
}

/// Le rang d'une boutique pour choisir la carte maîtresse d'un jeu réuni : Steam, GOG, Epic, puis les autres.
fn rang_boutique(b: &str) -> u8 {
    match b {
        "steam" => 0,
        "gog" => 1,
        "epic" => 2,
        _ => 3,
    }
}

/// Réunit les copies d'un même jeu (A6c) : `jeux` = les jeux de boutique de la ludothèque, rendus avec leurs champs de
/// réunion recalculés (seuls les groupes d'au moins deux copies sont touchés). Galaxy fait foi pour « même jeu » (jamais
/// le titre : Seb, 21/10).
/// Une carte telle qu'avant toute réunion des copies (ses valeurs propres remises) : pour comparer deux rangements.
pub(crate) fn sans_reunion(mut j: JeuResume) -> JeuResume {
    if let Some((installe, minutes)) = j.propre.take() {
        j.installe = installe;
        j.minutes = minutes;
    }
    j.copies = None;
    j.maitre = None;
    j
}

pub fn regrouper(mut jeux: Vec<JeuResume>) -> Vec<JeuResume> {
    // Les valeurs propres d'abord (une réunion précédente est défaite).
    for j in &mut jeux {
        if let Some((installe, minutes)) = j.propre.take() {
            j.installe = installe;
            j.minutes = minutes;
        }
        j.copies = None;
        j.maitre = None;
    }
    let index: BTreeMap<i64, usize> = jeux.iter().enumerate().map(|(i, j)| (j.id, i)).collect();
    // Union-find sur les ids.
    let mut parent: Vec<usize> = (0..jeux.len()).collect();
    fn racine(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for (i, j) in jeux.iter().enumerate() {
        for r in j.releases.iter().flatten() {
            let Some((b, c)) = r.split_once('_') else { continue };
            if let Some(&k) = index.get(&id_boutique(b, c)) {
                let (a, z) = (racine(&mut parent, i), racine(&mut parent, k));
                if a != z {
                    parent[a] = z;
                }
            }
        }
    }
    let mut groupes: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..jeux.len() {
        let r = racine(&mut parent, i);
        groupes.entry(r).or_default().push(i);
    }
    for membres in groupes.into_values().filter(|m| m.len() > 1) {
        let mut ordre = membres.clone();
        ordre.sort_by_key(|&i| (rang_boutique(jeux[i].boutique.as_deref().unwrap_or("")), jeux[i].id));
        let copies: Vec<CopieBoutique> = ordre
            .iter()
            .map(|&i| CopieBoutique {
                id: jeux[i].id,
                boutique: jeux[i].boutique.clone().unwrap_or_default(),
                cle: jeux[i].cle_boutique.clone().unwrap_or_default(),
                installe: jeux[i].installe.unwrap_or(false),
                minutes: jeux[i].minutes.unwrap_or(0),
            })
            .collect();
        let maitre = ordre[0];
        for &i in &ordre {
            jeux[i].maitre = Some(i == maitre);
        }
        let m = &mut jeux[maitre];
        m.propre = Some((m.installe, m.minutes));
        m.installe = Some(copies.iter().any(|c| c.installe));
        m.minutes = Some(copies.iter().map(|c| c.minutes).sum());
        m.copies = Some(copies);
    }
    jeux
}

/// L'id (négatif, stable) d'un jeu de boutique : le même jeu vu par Steam ET par GOG Galaxy a le même id.
pub fn id_boutique(boutique: &str, cle: &str) -> i64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in format!("{boutique}:{cle}").bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    -(((h & 0x000F_FFFF_FFFF_FFFF) as i64) + 1)
}

/// La partie « quels jeux » d'une requête : le catalogue (`ids` absent) = les jeux de Firehouse seulement ; la
/// ludothèque du PC (`ids` = les jeux du PC) = ces jeux-là ET ceux des boutiques de la personne.
/// Dans la liste : un id POSITIF = un jeu de Firehouse à montrer ; un id NÉGATIF = une ligne locale (jeu importé)
/// à MASQUER, parce que la fiche de Firehouse à laquelle il est relié (contrat 1.21) est montrée à sa place.
fn restreindre(p: &str) -> String {
    // Une copie réunie sous une autre carte (A6c : `maitre` faux) n'est jamais une ligne de plus.
    format!(
        "(({p} IS NULL AND id > 0 AND {PAS_BOUTIQUE}) OR ({p} IS NOT NULL AND ((id < 0 AND id NOT IN (SELECT value FROM json_each({p})) AND COALESCE(json_extract(brut, '$.maitre'), 1) = 1) OR (id > 0 AND id IN (SELECT value FROM json_each({p}))))))"
    )
}

/// Contrat 1.69 (décision de Seb, 15/12) : les fiches `boutique` ne sont PAS mêlées au « Catalogue Firehouse »
/// (ni à ses plateformes, ses genres, son hasard, ses totaux) ; elles restent dans le cache du profil, pour relier les
/// cartes du PC (`Cache::fiches_par_carte`) et pour la recherche.
const PAS_BOUTIQUE: &str = "COALESCE(json_extract(brut, '$.origine'), '') <> 'boutique'";

/// Une fiche RÉUNIE à une autre chez Firehouse (contrat 1.14) : `ancien` → `nouveau`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fusion {
    pub ancien: i64,
    pub nouveau: i64,
    #[serde(default)]
    pub le: Option<String>,
}

/// Une page de catalogue lue, et s'il en reste après.
#[derive(Debug, PartialEq)]
pub struct Page {
    pub jeux: Vec<JeuResume>,
    pub encore: Option<bool>,
    /// Page 1 d'une synchronisation `depuis` : TOUS les ids encore visibles pour ce jeton.
    pub ids_visibles: Option<Vec<i64>>,
    /// Page 1 (contrat 1.14) : les fiches réunies (filtrées par `le >= depuis` si donné). `None` : serveur d'avant.
    pub fusions: Option<Vec<Fusion>>,
}

/// Le premier tableau trouvé : la valeur elle-même, ou l'un des champs usuels d'un objet.
fn tableau<'a>(v: &'a Value, champs: &[&str]) -> Option<&'a Vec<Value>> {
    v.as_array().or_else(|| champs.iter().find_map(|c| v.get(*c).and_then(Value::as_array)))
}

/// Lit la réponse de `/plateformes` : un tableau, ou un objet qui en contient un.
/// Chaque élément donne un nom (`nom`, `plateforme`, `name`) et un nombre de jeux (`jeux`, `nombre`, `total`…).
pub fn lire_plateformes(v: &Value) -> Vec<Plateforme> {
    let Some(liste) = tableau(v, &["plateformes", "items", "resultats"]) else { return vec![] };
    liste
        .iter()
        .filter_map(|p| {
            let nom = ["nom", "plateforme", "name"].iter().find_map(|c| p.get(*c)?.as_str())?;
            let jeux = ["jeux", "nombre", "nb_jeux", "total", "count"].iter().find_map(|c| p.get(*c)?.as_u64());
            let nom_affiche = p.get("nom_affiche").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).map(String::from);
            let icone = p["images"]["icone"]["empreinte"].as_str().map(String::from);
            Some(Plateforme { nom: nom.into(), jeux: jeux.unwrap_or(0), nom_affiche, fiche: p.is_object().then(|| p.clone()), icone })
        })
        .collect()
}

/// Lit une page de `/catalogue`.
pub fn lire_page(v: &Value, page: u32) -> Page {
    let jeux: Vec<JeuResume> = tableau(v, &["jeux", "items", "resultats", "catalogue"])
        .map(|l| l.iter().filter_map(|j| serde_json::from_value(j.clone()).ok()).collect())
        .unwrap_or_default();
    let encore = if let Some(pages) = v.get("pages").and_then(Value::as_u64) {
        Some(u64::from(page) < pages)
    } else if let Some(s) = v.get("suivante") {
        Some(!s.is_null() && s != &Value::Bool(false))
    } else {
        None // inconnu : on s'arrête à la première page vide
    };
    let ids_visibles = v
        .get("ids_visibles")
        .and_then(Value::as_array)
        .map(|l| l.iter().filter_map(Value::as_i64).collect());
    // Lecture tolérante, élément par élément : un élément illisible, ou qui se réunit à lui-même, est laissé.
    let fusions = v.get("fusions").and_then(Value::as_array).map(|l| {
        l.iter()
            .filter_map(|f| serde_json::from_value::<Fusion>(f.clone()).ok())
            .filter(|f| f.ancien > 0 && f.nouveau > 0 && f.ancien != f.nouveau)
            .collect()
    });
    Page { jeux, encore, ids_visibles, fusions }
}

/// Texte de tri et de recherche : minuscules, sans accents.
pub fn normaliser(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Filtre {
    #[serde(default)]
    pub plateforme: Option<String>,
    #[serde(default)]
    pub texte: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    /// `titre` (par défaut), `annee`, `annee_desc`.
    #[serde(default)]
    pub tri: Option<String>,
    #[serde(default)]
    pub limite: Option<u32>,
    #[serde(default)]
    pub decalage: Option<u32>,
    /// Vrai : seulement les jeux du PC (« Ma ludothèque ») ; faux : tout le catalogue Firehouse du profil.
    #[serde(default)]
    pub ludotheque: bool,
    /// Une boutique (`steam`, `gog`, `epic`…, ou `firehouse` pour les jeux de Firehouse).
    #[serde(default)]
    pub boutique: Option<String>,
    /// Installé sur ce PC (vrai) ou pas (faux).
    #[serde(default)]
    pub installe: Option<bool>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Liste {
    pub jeux: Vec<JeuResume>,
    /// Nombre de jeux qui correspondent au filtre (toutes pages).
    pub total: u64,
    /// Nombre de jeux de la ludothèque, sans filtre.
    pub total_ludotheque: u64,
}

pub struct Cache {
    db: Connection,
    /// Contrat 1.69 : la table carte du PC → fiche, calculée une fois (`fiches_par_carte`) et gardée tant que les
    /// fiches de ce profil ne changent pas (remise à zéro par `oublier_liens` à chaque écriture du catalogue).
    liens: std::sync::Mutex<Option<std::sync::Arc<BTreeMap<i64, i64>>>>,
}

impl Cache {
    pub fn ouvrir(fichier: &Path) -> Resultat<Self> {
        if let Some(d) = fichier.parent() {
            std::fs::create_dir_all(d)?;
        }
        let db = Connection::open(fichier)?;
        Self::preparer(db)
    }

    pub fn en_memoire() -> Resultat<Self> {
        Self::preparer(Connection::open_in_memory()?)
    }

    fn preparer(db: Connection) -> Resultat<Self> {
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS jeux (
               id INTEGER PRIMARY KEY, titre TEXT NOT NULL, titre_tri TEXT NOT NULL, annee INTEGER,
               plateforme TEXT NOT NULL, genres TEXT NOT NULL, brut TEXT NOT NULL);
             CREATE INDEX IF NOT EXISTS jeux_plateforme ON jeux(plateforme, titre_tri);
             CREATE TABLE IF NOT EXISTS plateformes (nom TEXT PRIMARY KEY, jeux INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS fiches (id INTEGER PRIMARY KEY, brut TEXT NOT NULL, lue_le TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS meta (cle TEXT PRIMARY KEY, valeur TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS fusions (ancien INTEGER PRIMARY KEY, nouveau INTEGER NOT NULL, le TEXT);
             CREATE TABLE IF NOT EXISTS identifications (
               local INTEGER PRIMARY KEY, statut TEXT NOT NULL, launchbox_id INTEGER, methode TEXT,
               candidats TEXT NOT NULL, confirme TEXT, le TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS fiches_base (launchbox_id INTEGER PRIMARY KEY, brut TEXT NOT NULL, lue_le TEXT NOT NULL);",
        )?;
        // Contrats 1.27/1.28 : ajoutées à un cache existant (jamais de relecture complète pour ça) ; vides jusqu'à la
        // synchronisation suivante, qui relit toujours `/plateformes`.
        for colonne in ["nom_affiche TEXT", "fiche TEXT"] {
            let nom = colonne.split(' ').next().unwrap();
            let existe: bool = db.prepare("SELECT 1 FROM pragma_table_info('plateformes') WHERE name = ?1")?.exists([nom])?;
            if !existe {
                db.execute(&format!("ALTER TABLE plateformes ADD COLUMN {colonne}"), [])?;
            }
        }
        Ok(Cache { db, liens: Default::default() })
    }

    /// Remplace TOUT le catalogue d'un coup (transaction) : un jeu devenu invisible pour ce profil disparaît.
    pub fn remplacer(&mut self, plateformes: &[Plateforme], jeux: &[JeuResume], quand: &str) -> Resultat<()> {
        self.oublier_liens();
        let tx = self.db.transaction()?;
        // Un cache d'un ancien schéma : ses fiches gardées aussi repartent de zéro (relues à la prochaine ouverture).
        let schema: Option<String> =
            tx.query_row("SELECT valeur FROM meta WHERE cle = 'schema_catalogue'", [], |r| r.get(0)).optional()?;
        // Seulement avant le schéma « 3 » (le mode simulé avait pu y ranger ses exemples) : la montée « 3 » → « 4 » (contrat
        // 1.69) relit le catalogue, mais garde les fiches (hors ligne, elles restent consultables).
        if schema.as_deref().and_then(|v| v.parse::<u32>().ok()).is_none_or(|v| v < 3) {
            tx.execute("DELETE FROM fiches", [])?;
        }
        tx.execute("DELETE FROM jeux WHERE id > 0", [])?;
        tx.execute("DELETE FROM plateformes", [])?;
        // Les fiches gardées pour des jeux qui ne sont plus visibles partent aussi.
        {
            let mut ins = tx.prepare(
                "INSERT OR REPLACE INTO jeux (id, titre, titre_tri, annee, plateforme, genres, brut)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for j in jeux {
                ins.execute(params![
                    j.id,
                    j.titre,
                    normaliser(&j.titre),
                    j.annee,
                    j.plateforme,
                    serde_json::to_string(&j.genres).unwrap(),
                    serde_json::to_string(j).unwrap(),
                ])?;
            }
            let mut ins = tx.prepare("INSERT OR REPLACE INTO plateformes (nom, jeux, nom_affiche, fiche) VALUES (?1, ?2, ?3, ?4)")?;
            for p in plateformes {
                ins.execute(params![p.nom, p.jeux as i64, p.nom_affiche, p.fiche.as_ref().map(|f| f.to_string())])?;
            }
        }
        tx.execute("DELETE FROM fiches WHERE id NOT IN (SELECT id FROM jeux)", [])?;
        tx.execute("INSERT OR REPLACE INTO meta (cle, valeur) VALUES ('synchronise_le', ?1)", [quand])?;
        // Seulement ici (une relecture COMPLÈTE réussie) : une relecture échouée sera refaite la fois suivante.
        tx.execute("INSERT OR REPLACE INTO meta (cle, valeur) VALUES ('schema_catalogue', ?1)", [SCHEMA_CATALOGUE])?;
        tx.commit()?;
        Ok(())
    }

    /// Applique une synchronisation INCRÉMENTALE : les jeux changés sont mis à jour, et tout jeu absent de
    /// `ids_visibles` sort du cache (il n'est plus visible pour ce profil). Rend (mis à jour, retirés).
    pub fn appliquer_increment(
        &mut self,
        plateformes: &[Plateforme],
        changes: &[JeuResume],
        ids_visibles: &[i64],
        quand: &str,
    ) -> Resultat<(usize, usize)> {
        self.oublier_liens();
        let tx = self.db.transaction()?;
        tx.execute_batch("CREATE TEMP TABLE IF NOT EXISTS visibles (id INTEGER PRIMARY KEY); DELETE FROM visibles;")?;
        {
            let mut ins = tx.prepare("INSERT OR IGNORE INTO visibles (id) VALUES (?1)")?;
            for id in ids_visibles {
                ins.execute([id])?;
            }
        }
        let retires = tx.execute("DELETE FROM jeux WHERE id > 0 AND id NOT IN (SELECT id FROM visibles)", [])?;
        {
            let mut ins = tx.prepare(
                "INSERT OR REPLACE INTO jeux (id, titre, titre_tri, annee, plateforme, genres, brut)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            let mut fiche = tx.prepare("DELETE FROM fiches WHERE id = ?1")?;
            for j in changes {
                ins.execute(params![
                    j.id,
                    j.titre,
                    normaliser(&j.titre),
                    j.annee,
                    j.plateforme,
                    serde_json::to_string(&j.genres).unwrap(),
                    serde_json::to_string(j).unwrap(),
                ])?;
                // La fiche gardée de ce jeu est périmée.
                fiche.execute([j.id])?;
            }
        }
        tx.execute("DELETE FROM plateformes", [])?;
        {
            let mut ins = tx.prepare("INSERT OR REPLACE INTO plateformes (nom, jeux, nom_affiche, fiche) VALUES (?1, ?2, ?3, ?4)")?;
            for p in plateformes {
                ins.execute(params![p.nom, p.jeux as i64, p.nom_affiche, p.fiche.as_ref().map(|f| f.to_string())])?;
            }
        }
        tx.execute("DELETE FROM fiches WHERE id NOT IN (SELECT id FROM jeux)", [])?;
        tx.execute("DROP TABLE visibles", [])?;
        tx.execute("INSERT OR REPLACE INTO meta (cle, valeur) VALUES ('synchronise_le', ?1)", [quand])?;
        tx.commit()?;
        Ok((changes.len(), retires))
    }

    /// La date de modification la plus récente connue (`maj_le` de Firehouse) : le point de départ d'une
    /// synchronisation incrémentale, écrit par l'horloge de Firehouse elle-même.
    pub fn derniere_modification(&self) -> Resultat<Option<String>> {
        Ok(self
            .db
            .query_row("SELECT MAX(json_extract(brut, '$.maj_le')) FROM jeux WHERE id > 0", [], |r| r.get::<_, Option<String>>(0))?)
    }

    /// Les numéros des jeux de Firehouse gardés (ceux des boutiques, négatifs, à part).
    pub fn ids_des_jeux(&self) -> Resultat<Vec<i64>> {
        let mut st = self.db.prepare("SELECT id FROM jeux WHERE id > 0")?;
        let l = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(l)
    }

    pub fn nombre_de_jeux(&self) -> Resultat<u64> {
        Ok(self.db.query_row("SELECT COUNT(*) FROM jeux WHERE id > 0", [], |r| r.get::<_, i64>(0))? as u64)
    }

    /// Le nombre de jeux du « Catalogue Firehouse » (sans les fiches `boutique`, contrat 1.69) : celui que dit le bilan
    /// d'une synchronisation.
    pub fn nombre_au_catalogue(&self) -> Resultat<u64> {
        Ok(self.db.query_row(&format!("SELECT COUNT(*) FROM jeux WHERE id > 0 AND {PAS_BOUTIQUE}"), [], |r| r.get::<_, i64>(0))? as u64)
    }

    pub fn synchronise_le(&self) -> Resultat<Option<String>> {
        Ok(self.meta("synchronise_le")?)
    }

    /// Oublie tout ce que Firehouse a envoyé à ce profil (catalogue, plateformes, fiches, fusions, repères de
    /// synchronisation) : le jeton appartient désormais à un AUTRE compte. Les jeux des boutiques (id < 0, importés par
    /// la personne elle-même) restent. Le nouveau `compte` est retenu dans la MÊME transaction (tout ou rien).
    pub fn vider_firehouse(&mut self, compte: &str) -> Resultat<()> {
        self.oublier_liens();
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM jeux WHERE id > 0", [])?;
        tx.execute("DELETE FROM plateformes", [])?;
        tx.execute("DELETE FROM fiches", [])?;
        tx.execute("DELETE FROM fusions", [])?;
        // Contrat 1.32 : ce que l'ancien jeton a reçu pour les jeux importés (identifications, fiches de base) ; leurs
        // cartes ne demandent plus de jaquette.
        tx.execute("UPDATE jeux SET brut = json_set(brut, '$.jaquette', json('false')) WHERE id IN (SELECT local FROM identifications)", [])?;
        tx.execute("DELETE FROM identifications", [])?;
        tx.execute("DELETE FROM fiches_base", [])?;
        tx.execute("DELETE FROM meta", [])?;
        tx.execute("INSERT INTO meta (cle, valeur) VALUES ('compte', ?1)", [compte])?;
        tx.commit()?;
        Ok(())
    }

    pub fn meta(&self, cle: &str) -> Resultat<Option<String>> {
        Ok(self.db.query_row("SELECT valeur FROM meta WHERE cle = ?1", [cle], |r| r.get(0)).optional()?)
    }

    pub fn ecrire_meta(&self, cle: &str, valeur: &str) -> Resultat<()> {
        self.db.execute("INSERT OR REPLACE INTO meta (cle, valeur) VALUES (?1, ?2)", [cle, valeur])?;
        Ok(())
    }

    /// `seulement` : restreint aux jeux dont l'id est dans cette liste (la ludothèque LOCALE : les jeux du PC).
    /// `None` : tout le catalogue du profil.
    fn liste_json(seulement: Option<&[i64]>) -> Option<String> {
        seulement.map(|ids| serde_json::to_string(ids).unwrap())
    }

    /// Les systèmes dont la fiche est gardée pour ce profil (contrat 1.28).
    pub fn systemes_gardes(&self) -> Resultat<Vec<String>> {
        let mut st = self.db.prepare("SELECT nom FROM plateformes WHERE fiche IS NOT NULL")?;
        let l = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(l)
    }

    /// La fiche d'un système (contrat 1.28) telle que Firehouse l'a donnée à CE profil, si elle est gardée.
    pub fn fiche_plateforme(&self, nom: &str) -> Resultat<Option<Value>> {
        let brut: Option<Option<String>> = self.db.query_row("SELECT fiche FROM plateformes WHERE nom = ?1", [nom], |r| r.get(0)).optional()?;
        Ok(brut.flatten().and_then(|b| serde_json::from_str(&b).ok()))
    }

    /// Les plateformes, avec le nombre de jeux présents dans le cache (plus fiable que celui annoncé).
    pub fn plateformes(&self, seulement: Option<&[i64]>) -> Resultat<Vec<Plateforme>> {
        let mut st = self.db.prepare(
            // Le nom court par une sous-requête (pas de jointure : `brut` et `jeux` existent dans les deux tables).
            &format!(
                "SELECT plateforme, COUNT(*), (SELECT p.nom_affiche FROM plateformes p WHERE p.nom = jeux.plateforme),
                   (SELECT json_extract(p.fiche, '$.images.icone.empreinte') FROM plateformes p WHERE p.nom = jeux.plateforme)
                 FROM jeux WHERE {} GROUP BY plateforme ORDER BY plateforme COLLATE NOCASE",
                restreindre("?1")
            ),
        )?;
        let liste = st
            .query_map([Self::liste_json(seulement)], |r| {
                Ok(Plateforme { nom: r.get(0)?, jeux: r.get::<_, i64>(1)? as u64, nom_affiche: r.get(2)?, fiche: None, icone: r.get(3)? })
            })?
            .collect::<Result<_, _>>()?;
        Ok(liste)
    }

    /// Les genres présents (pour le filtre), triés.
    pub fn genres(&self, plateforme: Option<&str>, seulement: Option<&[i64]>) -> Resultat<Vec<String>> {
        let mut st = self.db.prepare(
            &format!(
                "SELECT DISTINCT g.value FROM jeux, json_each(jeux.genres) g WHERE (?1 IS NULL OR plateforme = ?1) AND {} ORDER BY 1 COLLATE NOCASE",
                restreindre("?2").replace("(id", "(jeux.id").replace(" id ", " jeux.id ")
            ),
        )?;
        let liste = st
            .query_map(params![plateforme, Self::liste_json(seulement)], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(liste)
    }

/// `installes` : les jeux de Firehouse installés sur ce PC (pour le filtre « installé ou non »).
    pub fn lister(&self, f: &Filtre, seulement: Option<&[i64]>, installes: &[i64]) -> Resultat<Liste> {
        let texte = f.texte.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(|t| format!("%{}%", normaliser(t)));
        let genre = f.genre.as_deref().filter(|g| !g.is_empty()).map(|g| serde_json::to_string(g).unwrap());
        let ids = Self::liste_json(seulement);
        let restriction = restreindre("?4");
        let boutique = f.boutique.as_deref().filter(|b| !b.is_empty());
        let installe = f.installe.map(i64::from);
        let ids_installes = serde_json::to_string(installes).unwrap();
        // ?5 : la boutique (« firehouse » = les jeux de Firehouse) ; ?6 : installé (1) ou non (0) ; ?7 : les installés.
        let condition = format!(
            "(?1 IS NULL OR plateforme = ?1) AND (?2 IS NULL OR titre_tri LIKE ?2)
             AND (?3 IS NULL OR instr(genres, ?3) > 0) AND {restriction}
             AND (?5 IS NULL OR COALESCE(json_extract(brut, '$.boutique'), 'firehouse') = ?5
                  OR EXISTS (SELECT 1 FROM json_each(jeux.brut, '$.copies') c WHERE json_extract(c.value, '$.boutique') = ?5))
             AND (?6 IS NULL OR (CASE WHEN id < 0 THEN COALESCE(json_extract(brut, '$.installe'), 0)
                                     ELSE id IN (SELECT value FROM json_each(?7)) END) = ?6)"
        );
        let ordre = match f.tri.as_deref() {
            Some("annee") => "annee IS NULL, annee, titre_tri",
            Some("annee_desc") => "annee IS NULL, annee DESC, titre_tri",
            _ => "titre_tri",
        };
        let limite = f.limite.unwrap_or(200).min(1000);
        let decalage = f.decalage.unwrap_or(0);

        let total: i64 = self.db.query_row(
            &format!("SELECT COUNT(*) FROM jeux WHERE {condition}"),
            params![f.plateforme, texte, genre, ids, boutique, installe, ids_installes],
            |r| r.get(0),
        )?;
        let total_ludotheque: i64 = self.db.query_row(
            &format!("SELECT COUNT(*) FROM jeux WHERE {}", restriction.replace("?4", "?1")),
            params![ids],
            |r| r.get(0),
        )?;
        let mut st = self.db.prepare(&format!(
            "SELECT brut FROM jeux WHERE {condition} ORDER BY {ordre} LIMIT {limite} OFFSET {decalage}"
        ))?;
        let jeux = st
            .query_map(params![f.plateforme, texte, genre, ids, boutique, installe, ids_installes], |r| r.get::<_, String>(0))?
            .filter_map(|b| b.ok().and_then(|b| serde_json::from_str(&b).ok()))
            .collect();
        Ok(Liste { jeux, total: total as u64, total_ludotheque: total_ludotheque as u64 })
    }

    /// Un jeu tiré au hasard (dans la plateforme, si elle est donnée).
    pub fn au_hasard(&self, plateforme: Option<&str>, seulement: Option<&[i64]>) -> Resultat<Option<JeuResume>> {
        let brut: Option<String> = self
            .db
            .query_row(
                &format!("SELECT brut FROM jeux WHERE (?1 IS NULL OR plateforme = ?1) AND {} ORDER BY random() LIMIT 1", restreindre("?2")),
                params![plateforme, Self::liste_json(seulement)],
                |r| r.get(0),
            )
            .optional()?;
        Ok(brut.and_then(|b| serde_json::from_str(&b).ok()))
    }

    /// Les jeux réunis (A6c) : pour chaque carte, les ids de ses copies, la maîtresse d'abord.
    pub fn groupes(&self) -> Resultat<Vec<Vec<i64>>> {
        let mut st = self.db.prepare("SELECT brut FROM jeux WHERE id < 0 AND json_extract(brut, '$.copies') IS NOT NULL")?;
        let l = st
            .query_map([], |r| r.get::<_, String>(0))?
            .filter_map(|b| b.ok().and_then(|b| serde_json::from_str::<JeuResume>(&b).ok()))
            .filter_map(|j| j.copies.map(|c| c.into_iter().map(|x| x.id).collect::<Vec<_>>()))
            .filter(|g| g.len() > 1)
            .collect();
        Ok(l)
    }

    /// Remplace les jeux d'une source de boutique (`steam`, `galaxy`) dans la ludothèque, puis réunit les copies.
    pub fn remplacer_boutique(&mut self, source: &str, jeux: &[JeuResume]) -> Resultat<usize> {
        self.remplacer_boutique_sans_reunir(source, jeux)?;
        self.reunir_copies()?;
        Ok(jeux.len())
    }

    /// Remplace les cartes d'une source SANS réunir les copies (la relecture des boutiques les réunit UNE fois, à la
    /// fin). Rien n'est écrit si les cartes sont les mêmes qu'avant (une relecture sans nouveauté ne coûte qu'une
    /// lecture). Rend `true` si quelque chose a été écrit.
    pub fn remplacer_boutique_sans_reunir(&mut self, source: &str, jeux: &[JeuResume]) -> Resultat<bool> {
        self.oublier_liens();
        let comparable = |j: JeuResume| serde_json::to_value(sans_reunion(j)).unwrap_or_default();
        let avant: BTreeMap<i64, serde_json::Value> = self.jeux_de_source(source)?.into_iter().map(|j| (j.id, comparable(j))).collect();
        let apres: BTreeMap<i64, serde_json::Value> = jeux.iter().filter(|j| j.id < 0).map(|j| (j.id, comparable(j.clone()))).collect();
        if avant == apres {
            return Ok(false);
        }
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM jeux WHERE id < 0 AND json_extract(brut, '$.source') = ?1", [source])?;
        {
            let mut ins = tx.prepare(
                "INSERT OR REPLACE INTO jeux (id, titre, titre_tri, annee, plateforme, genres, brut)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for j in jeux.iter().filter(|j| j.id < 0) {
                ins.execute(params![
                    j.id,
                    j.titre,
                    normaliser(&j.titre),
                    j.annee,
                    j.plateforme,
                    serde_json::to_string(&j.genres).unwrap(),
                    serde_json::to_string(j).unwrap(),
                ])?;
            }
        }
        tx.commit()?;
        Ok(true)
    }

    /// A6c : les copies d'un même jeu (toutes sources de boutique confondues) sont réunies de nouveau. Seules les cartes
    /// qui changent sont réécrites. Rend leur nombre.
    pub fn reunir_copies(&mut self) -> Resultat<usize> {
        let tx = self.db.transaction()?;
        let mut ecrites = 0;
        {
            let lues: Vec<(String, JeuResume)> = tx
                .prepare("SELECT brut FROM jeux WHERE id < 0 AND json_extract(brut, '$.source') IN ('steam', 'galaxy', 'epic', 'gog', 'uplay', 'amazon', 'xboxone', 'battlenet')")?
                .query_map([], |r| r.get::<_, String>(0))?
                .filter_map(|b| b.ok().and_then(|b| serde_json::from_str::<JeuResume>(&b).ok().map(|j| (b, j))))
                .collect();
            let avant: BTreeMap<i64, String> = lues.iter().map(|(b, j)| (j.id, b.clone())).collect();
            let mut maj = tx.prepare("UPDATE jeux SET brut = ?2 WHERE id = ?1")?;
            for j in regrouper(lues.into_iter().map(|(_, j)| j).collect()) {
                let brut = serde_json::to_string(&j).unwrap();
                if avant.get(&j.id) != Some(&brut) {
                    maj.execute(params![j.id, brut])?;
                    ecrites += 1;
                }
            }
        }
        tx.commit()?;
        Ok(ecrites)
    }

    /// SV4 : ajoute des cartes de boutique (id négatif) SANS toucher aux autres cartes de leur source (jamais
    /// `remplacer_boutique`, qui efface et réécrit toute la source). Même écriture qu'`ajouter_locaux`.
    pub fn ajouter_cartes(&mut self, jeux: &[JeuResume]) -> Resultat<usize> {
        self.oublier_liens();
        self.ajouter_locaux(jeux)
    }

    /// Ajoute (ou met à jour) des jeux importés du disque (`source` = « local », id négatif), sans toucher aux autres.
    pub fn ajouter_locaux(&mut self, jeux: &[JeuResume]) -> Resultat<usize> {
        let tx = self.db.transaction()?;
        {
            let mut ins = tx.prepare(
                "INSERT OR REPLACE INTO jeux (id, titre, titre_tri, annee, plateforme, genres, brut)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for j in jeux.iter().filter(|j| j.id < 0) {
                ins.execute(params![
                    j.id,
                    j.titre,
                    normaliser(&j.titre),
                    j.annee,
                    j.plateforme,
                    serde_json::to_string(&j.genres).unwrap(),
                    serde_json::to_string(j).unwrap(),
                ])?;
            }
        }
        tx.commit()?;
        Ok(jeux.len())
    }

    /// Le nombre de lignes écrites depuis l'ouverture (tests : « une relecture sans nouveauté n'écrit rien »).
    #[cfg(test)]
    pub fn total_changements(&self) -> u64 {
        self.db.total_changes()
    }

    /// Retire des cartes de jeux POSSÉDÉS (Epic, Ubisoft ; Steam : ancien compte, C2) de la ludothèque seulement. Revérifié AU MOMENT de supprimer :
    /// la source, « pas installé », sans temps de jeu, non réunie (une carte qui a changé entre-temps reste). Rend le
    /// nombre retiré.
    pub fn retirer_possedes_non_installes(&mut self, ids: &[i64]) -> Resultat<usize> {
        let tx = self.db.transaction()?;
        let mut n = 0;
        {
            let mut st = tx.prepare(
                "DELETE FROM jeux WHERE id = ?1 AND id < 0 AND json_extract(brut, '$.source') IN ('epic', 'uplay', 'steam', 'gog')
                 AND COALESCE(json_extract(brut, '$.installe'), 0) = 0 AND COALESCE(json_extract(brut, '$.minutes'), 0) = 0
                 AND json_extract(brut, '$.copies') IS NULL AND json_extract(brut, '$.maitre') IS NULL",
            )?;
            for id in ids {
                n += st.execute([id])?;
            }
        }
        tx.commit()?;
        Ok(n)
    }

    /// Retire une ligne de jeu importé (id négatif) : la ludothèque seulement, jamais le disque.
    pub fn retirer_local(&self, id: i64) -> Resultat<()> {
        self.db.execute("DELETE FROM jeux WHERE id = ?1 AND id < 0 AND json_extract(brut, '$.source') = 'local'", [id])?;
        Ok(())
    }

    /// Les cartes de GOG Galaxy d'une boutique (`epic`) suivent l'état « installé » lu chez elle à l'instant (A6d : Galaxy
    /// garde celui de son dernier import). Rien d'autre n'est touché ; la réunion des copies est refaite ensuite.
    pub fn marquer_installes_galaxy(&mut self, boutique: &str, installes: &std::collections::BTreeSet<i64>) -> Resultat<()> {
        let tx = self.db.transaction()?;
        {
            let lignes: Vec<JeuResume> = tx
                .prepare("SELECT brut FROM jeux WHERE id < 0 AND json_extract(brut, '$.source') = 'galaxy' AND json_extract(brut, '$.boutique') = ?1")?
                .query_map([boutique], |r| r.get::<_, String>(0))?
                .filter_map(|b| b.ok().and_then(|b| serde_json::from_str(&b).ok()))
                .collect();
            let mut maj = tx.prepare("UPDATE jeux SET brut = ?2 WHERE id = ?1")?;
            for mut j in lignes {
                let oui = Some(installes.contains(&j.id));
                // Une carte réunie garde sa valeur propre à part (`regrouper` la reprend).
                let actuel = match j.propre.as_mut() {
                    Some(p) => &mut p.0,
                    None => &mut j.installe,
                };
                // Rien n'est réécrit si l'état n'a pas changé (une relecture sans nouveauté n'écrit rien).
                if *actuel == oui {
                    continue;
                }
                *actuel = oui;
                maj.execute(params![j.id, serde_json::to_string(&j).unwrap()])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Les ids des cartes d'une source de boutique.
    pub fn ids_de_source(&self, source: &str) -> Resultat<std::collections::BTreeSet<i64>> {
        let mut st = self.db.prepare("SELECT id FROM jeux WHERE id < 0 AND json_extract(brut, '$.source') = ?1")?;
        let l = st.query_map([source], |r| r.get::<_, i64>(0))?.flatten().collect();
        Ok(l)
    }

    /// Les cartes d'une source de boutique (import automatique : celles d'un jeu désinstallé restent, « pas installé »).
    pub fn jeux_de_source(&self, source: &str) -> Resultat<Vec<JeuResume>> {
        let mut st = self.db.prepare("SELECT brut FROM jeux WHERE id < 0 AND json_extract(brut, '$.source') = ?1")?;
        let l = st.query_map([source], |r| r.get::<_, String>(0))?.filter_map(|b| b.ok().and_then(|b| serde_json::from_str(&b).ok())).collect();
        Ok(l)
    }

    /// Les sources de boutique présentes (`steam`, `galaxy`).
    pub fn sources_boutiques(&self) -> Resultat<Vec<String>> {
        let mut st = self.db.prepare("SELECT DISTINCT json_extract(brut, '$.source') FROM jeux WHERE id < 0")?;
        let l = st.query_map([], |r| r.get::<_, Option<String>>(0))?.flatten().flatten().collect();
        Ok(l)
    }

    /// Contrat 1.69 : la fiche de Firehouse de chaque carte de boutique du PC, lue dans `boutiques` des fiches gardées
    /// pour CE profil (`id_boutique(source, id)` = l'id de la carte : Steam l'appid, Epic l'AppName, GOG l'id GOG).
    /// Plusieurs fiches pour une même carte : une fiche `firehouse` d'abord (elle a une copie), puis la plus petite
    /// (stable). Calculée UNE fois puis gardée en mémoire jusqu'à la prochaine écriture du catalogue. Jamais écrite.
    pub fn fiches_par_carte(&self) -> Resultat<std::sync::Arc<BTreeMap<i64, i64>>> {
        if let Some(l) = self.liens.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            return Ok(l);
        }
        let mut st = self.db.prepare(
            "SELECT jeux.id, json_extract(b.value, '$.source'), json_extract(b.value, '$.id')
             FROM jeux, json_each(jeux.brut, '$.boutiques') b
             WHERE jeux.id > 0 AND json_type(jeux.brut, '$.boutiques') = 'array'
             ORDER BY COALESCE(json_extract(jeux.brut, '$.origine'), '') = 'firehouse' DESC, jeux.id",
        )?;
        let mut l = BTreeMap::new();
        let lignes = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?)))?;
        for x in lignes {
            let (fiche, Some(source), Some(id)) = x? else { continue };
            l.entry(id_boutique(&source, &id)).or_insert(fiche);
        }
        let l = std::sync::Arc::new(l);
        *self.liens.lock().unwrap_or_else(|e| e.into_inner()) = Some(l.clone());
        Ok(l)
    }

    /// Oublie la table carte → fiche gardée (le catalogue de ce profil change) : elle sera recalculée au besoin.
    pub fn oublier_liens(&self) {
        *self.liens.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn jeu(&self, id: i64) -> Resultat<Option<JeuResume>> {
        let brut: Option<String> =
            self.db.query_row("SELECT brut FROM jeux WHERE id = ?1", [id], |r| r.get(0)).optional()?;
        Ok(brut.and_then(|b| serde_json::from_str(&b).ok()))
    }

    pub fn contient(&self, id: i64) -> Resultat<bool> {
        Ok(self.db.query_row("SELECT 1 FROM jeux WHERE id = ?1", [id], |_| Ok(())).optional()?.is_some())
    }

    /// Garde les fiches réunies reçues (contrat 1.14) pour CE profil ; une fusion déjà connue est mise à jour.
    /// `complete` : la liste entière (page 1 sans `depuis`) REMPLACE celle gardée — une fusion que Firehouse ne sert
    /// plus (ancien numéro rendu à une fiche vivante) ne survit pas.
    pub fn garder_fusions(&mut self, fusions: &[Fusion], complete: bool) -> Resultat<()> {
        let tx = self.db.transaction()?;
        if complete {
            tx.execute("DELETE FROM fusions", [])?;
        }
        {
            let mut ins = tx.prepare("INSERT OR REPLACE INTO fusions (ancien, nouveau, le) VALUES (?1, ?2, ?3)")?;
            for f in fusions {
                ins.execute(params![f.ancien, f.nouveau, f.le])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Firehouse vient de répondre 410 pour ce numéro (contrat 1.14) : ce n'est plus une fiche vivante pour ce profil,
    /// elle sort de son catalogue gardé (sa réunion, elle, est gardée à part par `garder_fusions`).
    pub fn retirer_reunie(&self, id: i64) -> Resultat<()> {
        self.oublier_liens();
        if id > 0 {
            self.db.execute("DELETE FROM jeux WHERE id = ?1", [id])?;
        }
        Ok(())
    }

    /// La fiche où un ancien numéro a été réuni, en suivant une chaîne A→B→C (gardée contre les boucles ; arrêtée sur
    /// la première fiche vivante de ce profil).
    pub fn reuni_vers(&self, id: i64) -> Resultat<Option<i64>> {
        // Un numéro porté par une fiche vivante de ce profil reste le sien (jamais redirigé).
        if self.contient(id)? {
            return Ok(None);
        }
        let mut courant = id;
        let mut vus = vec![id];
        loop {
            let n: Option<i64> = self.db.query_row("SELECT nouveau FROM fusions WHERE ancien = ?1", [courant], |r| r.get(0)).optional()?;
            match n {
                Some(n) if !vus.contains(&n) && vus.len() < 16 => {
                    vus.push(n);
                    courant = n;
                    if self.contient(n)? {
                        break;
                    }
                }
                _ => break,
            }
        }
        Ok((courant != id).then_some(courant))
    }

    /// Visible pour ce profil : le jeu lui-même, ou la fiche où il a été réuni (un jeu du PC pas encore rattaché
    /// reste ainsi lançable et ses parties continuent d'être sauvegardées).
    pub fn visible_ou_reuni(&self, id: i64) -> Resultat<bool> {
        if self.contient(id)? {
            return Ok(true);
        }
        match self.reuni_vers(id)? {
            Some(n) => self.contient(n),
            None => Ok(false),
        }
    }

    /// Toutes les fusions connues de ce profil : (ancien, fiche finale, date).
    pub fn fusions(&self) -> Resultat<Vec<(i64, i64, Option<String>)>> {
        let mut st = self.db.prepare("SELECT ancien, le FROM fusions ORDER BY ancien")?;
        let l: Vec<(i64, Option<String>)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
        let mut v = Vec::new();
        for (a, le) in l {
            if let Some(n) = self.reuni_vers(a)? {
                v.push((a, n, le));
            }
        }
        Ok(v)
    }

    /// Note ce que Firehouse a dit d'un jeu importé (contrat 1.32) : `statut` `exact|probable|inconnu`, le jeu de la
    /// base LaunchBox retenu (`launchbox_id`, seulement « exact » ou choisi par la personne), les candidats proposés.
    /// Dans le cache DU PROFIL : une réponse reçue par un jeton n'est jamais montrée à un autre profil.
    pub fn noter_identification(&self, local: i64, statut: &str, launchbox_id: Option<i64>, methode: Option<&str>, candidats: &Value, confirme: Option<&str>, quand: &str) -> Resultat<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO identifications VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![local, statut, launchbox_id, methode, candidats.to_string(), confirme, quand],
        )?;
        Ok(())
    }

    /// Ce que Firehouse a dit d'un jeu importé : (statut, launchbox_id, méthode, candidats, confirmé par).
    pub fn identification(&self, local: i64) -> Resultat<Option<(String, Option<i64>, Option<String>, Value, Option<String>)>> {
        Ok(self
            .db
            .query_row("SELECT statut, launchbox_id, methode, candidats, confirme FROM identifications WHERE local = ?1", params![local], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, String>(3)?, r.get(4)?))
            })
            .optional()?
            .map(|(s, l, m, c, k)| (s, l, m, serde_json::from_str(&c).unwrap_or(Value::Null), k)))
    }

    /// Les jeux importés déjà identifiés (quel que soit le statut) : jamais redemandés d'office.
    pub fn identifies(&self) -> Resultat<Vec<i64>> {
        let mut q = self.db.prepare("SELECT local FROM identifications")?;
        let l = q.query_map([], |r| r.get(0))?.collect::<Result<Vec<i64>, _>>()?;
        Ok(l)
    }

    /// La carte d'un jeu importé dit qu'il a (ou n'a plus) une jaquette : identifié, l'interface la demande ; sinon,
    /// jamais (des milliers de ROM ne font aucune requête).
    pub fn marquer_jaquette(&self, local: i64, a_une_jaquette: bool) -> Resultat<()> {
        self.db.execute(
            "UPDATE jeux SET brut = json_set(brut, '$.jaquette', json(?2)) WHERE id = ?1",
            params![local, if a_une_jaquette { "true" } else { "false" }],
        )?;
        Ok(())
    }

    pub fn oublier_identification(&self, local: i64) -> Resultat<()> {
        self.db.execute("DELETE FROM identifications WHERE local = ?1", params![local])?;
        Ok(())
    }

    /// Garde la fiche de base d'un jeu (contrat 1.32) pour ce profil (hors ligne).
    pub fn garder_fiche_base(&self, launchbox_id: i64, fiche: &Value, quand: &str) -> Resultat<()> {
        self.db.execute("INSERT OR REPLACE INTO fiches_base VALUES (?1, ?2, ?3)", params![launchbox_id, fiche.to_string(), quand])?;
        Ok(())
    }

    pub fn fiche_base(&self, launchbox_id: i64) -> Resultat<Option<Value>> {
        Ok(self
            .db
            .query_row("SELECT brut FROM fiches_base WHERE launchbox_id = ?1", params![launchbox_id], |r| r.get::<_, String>(0))
            .optional()?
            .and_then(|b| serde_json::from_str(&b).ok()))
    }

    /// Une fiche de base que Firehouse ne sert plus à ce jeton (404) : oubliée, avec les identifications qui la visent.
    pub fn oublier_fiche_base(&self, launchbox_id: i64) -> Resultat<()> {
        self.db.execute("DELETE FROM fiches_base WHERE launchbox_id = ?1", params![launchbox_id])?;
        self.db.execute(
            "UPDATE jeux SET brut = json_set(brut, '$.jaquette', json('false')) WHERE id IN (SELECT local FROM identifications WHERE launchbox_id = ?1)",
            params![launchbox_id],
        )?;
        self.db.execute("DELETE FROM identifications WHERE launchbox_id = ?1", params![launchbox_id])?;
        Ok(())
    }

    pub fn garder_fiche(&self, id: i64, fiche: &Value, quand: &str) -> Resultat<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO fiches (id, brut, lue_le) VALUES (?1, ?2, ?3)",
            params![id, fiche.to_string(), quand],
        )?;
        Ok(())
    }

    pub fn fiche(&self, id: i64) -> Resultat<Option<Value>> {
        let brut: Option<String> =
            self.db.query_row("SELECT brut FROM fiches WHERE id = ?1", [id], |r| r.get(0)).optional()?;
        Ok(brut.and_then(|b| serde_json::from_str(&b).ok()))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn un_jeu_importe_identifie_demande_sa_jaquette_et_plus_apres_un_oubli() {
        let mut c = Cache::en_memoire().unwrap();
        c.ajouter_locaux(&[JeuResume { id: -5, titre: "Abadox".into(), plateforme: "Nintendo Entertainment System".into(), jaquette: Some(false), ..Default::default() }]).unwrap();
        c.marquer_jaquette(-5, true).unwrap();
        assert_eq!(c.jeu(-5).unwrap().unwrap().jaquette, Some(true));
        assert_eq!(c.jeu(-5).unwrap().unwrap().titre, "Abadox", "le reste de la carte intact");
        // La fiche de base n'est plus servie à ce jeton (404) : identification et jaquette oubliées.
        c.noter_identification(-5, "exact", Some(1501), Some("titre"), &json!([]), Some("auto"), "x").unwrap();
        c.oublier_fiche_base(1501).unwrap();
        assert_eq!(c.jeu(-5).unwrap().unwrap().jaquette, Some(false));
        assert!(c.identification(-5).unwrap().is_none());
        // Un AUTRE compte sur ce profil : rien de ce que l'ancien jeton a reçu ne reste.
        c.noter_identification(-5, "exact", Some(1501), Some("titre"), &json!([]), Some("auto"), "x").unwrap();
        c.marquer_jaquette(-5, true).unwrap();
        c.garder_fiche_base(1501, &json!({"titre": "Abadox"}), "x").unwrap();
        c.vider_firehouse("autre").unwrap();
        assert!(c.identification(-5).unwrap().is_none());
        assert!(c.fiche_base(1501).unwrap().is_none());
        assert_eq!(c.jeu(-5).unwrap().unwrap().jaquette, Some(false), "la carte reste, sans jaquette");
    }

    #[test]
    fn un_jeu_aux_images_abimees_reste_dans_le_catalogue() {
        // Une donnée d'image illisible ne fait JAMAIS sortir le jeu du cache (relecture complète).
        let v = serde_json::json!({"jeux": [
            {"id": 1, "titre": "A", "plateforme": "SNES", "images": null, "documents": "beaucoup"},
            {"id": 2, "titre": "B", "plateforme": "SNES", "images": {"jaquette": {"largeur": null, "hauteur": "x"}, "boite_3d": 5}},
            {"id": 3, "titre": "C", "plateforme": "SNES", "images": {}, "medias_empreinte": 12, "documents": {"livret": 1}, "documents_empreinte": "d"}
        ]});
        let p = lire_page(&v, 1);
        assert_eq!(p.jeux.iter().map(|j| j.id).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(p.jeux[0].images, None, "inconnu");
        assert_eq!(p.jeux[0].documents, None);
        let i = p.jeux[1].images.as_ref().unwrap();
        assert!(i.contains_key("jaquette") && !i.contains_key("boite_3d"), "le type illisible seul est laissé");
        assert_eq!(i["jaquette"], ImageResume::default());
        assert_eq!(p.jeux[2].images, Some(BTreeMap::new()), "aucun visuel : connu, vide");
        assert_eq!(p.jeux[2].documents.as_ref().unwrap()["livret"], 1);
        // Un jeu de boutique : aucun champ vide écrit pour rien.
        let s = serde_json::to_string(&JeuResume { id: -5, titre: "Steam".into(), ..Default::default() }).unwrap();
        assert!(!s.contains("images") && !s.contains("documents"));
    }

    fn jeu(id: i64, titre: &str, plateforme: &str, annee: Option<i64>, genres: &[&str]) -> JeuResume {
        JeuResume {
            id,
            titre: titre.into(),
            plateforme: plateforme.into(),
            annee,
            genres: genres.iter().map(|g| g.to_string()).collect(),
            ..Default::default()
        }
    }

    fn cache_exemple() -> Cache {
        let mut c = Cache::en_memoire().unwrap();
        c.remplacer(
            &[Plateforme { nom: "MS-DOS".into(), jeux: 2, ..Default::default() }, Plateforme { nom: "Super Nintendo".into(), jeux: 1, ..Default::default() }],
            &[
                jeu(110, "Dune", "MS-DOS", Some(1992), &["Aventure", "Stratégie"]),
                jeu(111, "Écho du passé", "MS-DOS", Some(1995), &["Aventure"]),
                jeu(200, "Super Metroid", "Super Nintendo", Some(1994), &["Action"]),
            ],
            "2026-09-29T10:00:00Z",
        )
        .unwrap();
        c
    }

    fn jeu_de_boutique(source: &str, boutique: &str, cle: &str, titre: &str, installe: bool) -> JeuResume {
        JeuResume {
            id: id_boutique(boutique, cle),
            titre: titre.into(),
            plateforme: "Windows".into(),
            source: Some(source.into()),
            boutique: Some(boutique.into()),
            cle_boutique: Some(cle.into()),
            installe: Some(installe),
            ..Default::default()
        }
    }

    #[test]
    fn les_jeux_des_boutiques_vont_dans_la_ludotheque_jamais_dans_le_catalogue() {
        let mut c = cache_exemple();
        assert!(id_boutique("steam", "620") < 0);
        assert_eq!(id_boutique("steam", "620"), id_boutique("steam", "620"), "stable");
        assert_ne!(id_boutique("steam", "620"), id_boutique("gog", "620"));
        c.remplacer_boutique("steam", &[jeu_de_boutique("steam", "steam", "620", "Portal 2", true)]).unwrap();
        c.remplacer_boutique("galaxy", &[jeu_de_boutique("galaxy", "gog", "1423049311", "Cyberpunk 2077", false), jeu_de_boutique("galaxy", "epic", "Fortnite", "Fortnite", false)])
            .unwrap();
        // Ma ludothèque (le PC a Dune, installé) : Dune + les 3 jeux des boutiques.
        let pc: &[i64] = &[110];
        let l = c.lister(&Filtre { ludotheque: true, ..Default::default() }, Some(pc), &[110]).unwrap();
        assert_eq!(l.total, 4);
        // Le catalogue de Firehouse : jamais les jeux des boutiques.
        assert_eq!(c.lister(&Filtre::default(), None, &[]).unwrap().total, 3);
        // Filtres : boutique, installé.
        let par = |b: &str| c.lister(&Filtre { boutique: Some(b.into()), ..Default::default() }, Some(pc), &[110]).unwrap().total;
        assert_eq!((par("steam"), par("epic"), par("firehouse")), (1, 1, 1));
        let inst = |i: bool| c.lister(&Filtre { installe: Some(i), ..Default::default() }, Some(pc), &[110]).unwrap().jeux.iter().map(|j| j.titre.clone()).collect::<Vec<_>>();
        assert_eq!(inst(true), ["Dune", "Portal 2"]);
        assert_eq!(inst(false), ["Cyberpunk 2077", "Fortnite"]);
        // Plateformes de la ludothèque : Windows compte les jeux des boutiques.
        let p = c.plateformes(Some(pc)).unwrap();
        assert!(p.iter().any(|x| x.nom == "Windows" && x.jeux == 3));
        // Une synchronisation de Firehouse (complète ou incrémentale) ne retire pas les jeux des boutiques.
        c.remplacer(&[], &[jeu(110, "Dune", "MS-DOS", Some(1992), &[])], "x").unwrap();
        c.appliquer_increment(&[], &[], &[110], "y").unwrap();
        assert_eq!(c.lister(&Filtre::default(), Some(pc), &[]).unwrap().total, 4);
        assert_eq!(c.nombre_de_jeux().unwrap(), 1, "le compte de Firehouse ne mêle pas les boutiques");
        // Réimporter une source remplace seulement la sienne.
        c.remplacer_boutique("galaxy", &[]).unwrap();
        assert_eq!(c.lister(&Filtre::default(), Some(pc), &[]).unwrap().total, 2);
        assert_eq!(c.sources_boutiques().unwrap(), ["steam"]);
    }

    #[test]
    fn un_jeu_possede_sur_steam_et_gog_ne_fait_qu_une_carte() {
        // A6c : Galaxy relie la copie GOG à la copie Steam (relevé réel : `allGameReleases`).
        let mut c = cache_exemple();
        let pc: &[i64] = &[110];
        let mut steam = jeu_de_boutique("steam", "steam", "362960", "Jeu A", false);
        steam.minutes = Some(600);
        c.remplacer_boutique("steam", &[steam, jeu_de_boutique("steam", "steam", "620", "Portal 2", true)]).unwrap();
        let mut gog = jeu_de_boutique("galaxy", "gog", "1266051739", "Jeu A", true);
        gog.minutes = Some(120);
        gog.releases = Some(vec!["steam_362960".into(), "gog_1266051739".into(), "origin_x".into(), "epic_z".into()]);
        let mut homonyme = jeu_de_boutique("galaxy", "gog", "1", "Portal 2", false);
        homonyme.releases = Some(vec!["gog_1".into()]);
        c.remplacer_boutique("galaxy", &[gog, homonyme]).unwrap();
        let l = c.lister(&Filtre { ludotheque: true, ..Default::default() }, Some(pc), &[110]).unwrap();
        // Dune, Jeu A (une carte), Portal 2 Steam, et le « Portal 2 » GOG que Galaxy ne relie pas (jamais par le titre).
        assert_eq!(l.total, 4);
        let a = l.jeux.iter().find(|j| j.titre == "Jeu A").unwrap();
        assert_eq!(a.boutique.as_deref(), Some("steam"), "Steam d'abord");
        assert_eq!(a.installe, Some(true), "installé d'un côté au moins");
        assert_eq!(a.minutes, Some(720), "la somme des temps");
        let copies = a.copies.clone().unwrap();
        assert_eq!(copies.iter().map(|x| (x.boutique.as_str(), x.installe, x.minutes)).collect::<Vec<_>>(), [("steam", false, 600), ("gog", true, 120)]);
        // Le filtre GOG trouve la carte réunie ; les plateformes ne comptent qu'une carte.
        let par = |b: &str| c.lister(&Filtre { boutique: Some(b.into()), ..Default::default() }, Some(pc), &[110]).unwrap().jeux.iter().map(|j| j.titre.clone()).collect::<Vec<_>>();
        assert!(par("gog").contains(&"Jeu A".to_string()));
        assert!(c.plateformes(Some(pc)).unwrap().iter().any(|x| x.nom == "Windows" && x.jeux == 3));
        // Galaxy réimporté sans la copie GOG : la carte Steam retrouve ses propres valeurs.
        c.remplacer_boutique("galaxy", &[]).unwrap();
        let a = c.lister(&Filtre { ludotheque: true, ..Default::default() }, Some(pc), &[110]).unwrap().jeux.into_iter().find(|j| j.titre == "Jeu A").unwrap();
        assert_eq!((a.installe, a.minutes, a.copies), (Some(false), Some(600), None));
    }

    #[test]
    fn une_carte_galaxy_d_un_jeu_epic_suit_l_etat_lu_chez_epic() {
        let mut c = cache_exemple();
        c.remplacer_boutique("galaxy", &[jeu_de_boutique("galaxy", "epic", "Fangtooth", "Jeu E", false), jeu_de_boutique("galaxy", "gog", "1", "Jeu G", false)]).unwrap();
        let ids: std::collections::BTreeSet<i64> = [id_boutique("epic", "Fangtooth")].into();
        c.marquer_installes_galaxy("epic", &ids).unwrap();
        assert_eq!(c.jeu(id_boutique("epic", "Fangtooth")).unwrap().unwrap().installe, Some(true));
        assert_eq!(c.jeu(id_boutique("gog", "1")).unwrap().unwrap().installe, Some(false), "jamais une autre boutique");
        c.marquer_installes_galaxy("epic", &Default::default()).unwrap();
        assert_eq!(c.jeu(id_boutique("epic", "Fangtooth")).unwrap().unwrap().installe, Some(false), "désinstallé chez Epic");
    }

    #[test]
    fn les_cartes_d_une_source_se_relisent_et_les_nouvelles_sources_sont_reunies() {
        let mut c = cache_exemple();
        c.remplacer_boutique("uplay", &[jeu_de_boutique("uplay", "uplay", "46", "Far Cry 3", true)]).unwrap();
        c.remplacer_boutique("gog", &[jeu_de_boutique("gog", "gog", "1", "Jeu G", true)]).unwrap();
        let l = c.jeux_de_source("uplay").unwrap();
        assert_eq!(l.iter().map(|j| j.titre.as_str()).collect::<Vec<_>>(), ["Far Cry 3"]);
        assert!(c.jeux_de_source("amazon").unwrap().is_empty());
        // Une carte GOG lue sur le PC est réunie avec la copie Steam que Galaxy relie (A6c).
        let mut s = jeu_de_boutique("galaxy", "steam", "9", "Jeu G", false);
        s.releases = Some(vec!["steam_9".into(), "gog_1".into()]);
        c.remplacer_boutique("galaxy", &[s]).unwrap();
        let g = c.jeu(id_boutique("gog", "1")).unwrap().unwrap();
        assert!(g.maitre.is_some(), "la carte GOG du PC fait partie de la réunion");
    }

    /// Les plateformes sans l'entrée brute gardée (comparées champ par champ).
    fn sans_fiche(l: Vec<Plateforme>) -> Vec<Plateforme> {
        l.into_iter().map(|p| Plateforme { fiche: None, ..p }).collect()
    }

    #[test]
    fn le_nom_court_et_la_fiche_du_systeme_sont_lus_gardes_et_servis_sans_changer_la_cle() {
        // Le relevé RÉEL du 24/10 (contrats 1.27/1.28).
        let v: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/simule/plateformes-128.json")).unwrap()).unwrap();
        let l = lire_plateformes(&v);
        let md = l.iter().find(|p| p.nom == "Sega Genesis").unwrap();
        assert_eq!(md.nom_affiche.as_deref(), Some("Mega Drive"));
        assert_eq!(md.fiche.as_ref().unwrap()["nom_affiche"], "Mega Drive", "l'entrée entière est gardée (fiche du système)");
        // Gardé, puis servi avec le nombre de jeux du cache ; un système sans nom court (jeu importé) : rien.
        let d = tempfile::tempdir().unwrap();
        let mut c = Cache::ouvrir(&d.path().join("c.db")).unwrap();
        let jeu = |id: i64, p: &str| JeuResume { id, titre: format!("J{id}"), plateforme: p.into(), ..Default::default() };
        c.remplacer(&l, &[jeu(1, "Sega Genesis"), jeu(2, "Sega Genesis"), jeu(3, "Atari 2600")], "2026-10-24").unwrap();
        let p = c.plateformes(None).unwrap();
        let md = p.iter().find(|x| x.nom == "Sega Genesis").unwrap();
        assert_eq!((md.jeux, md.nom_affiche.as_deref()), (2, Some("Mega Drive")));
        // L'empreinte de l'icône (contrat 1.28) arrive avec la liste ; un système sans icône : rien.
        assert!(md.icone.as_deref().is_some_and(|e| e.len() >= 16), "{:?}", md.icone);
        assert_eq!(p.iter().find(|x| x.nom == "Atari 2600").unwrap().nom_affiche, None);
        // Jamais envoyée à l'interface avec la liste (lourde) : seulement par la fiche du système.
        assert!(!serde_json::to_string(&l[0]).unwrap().contains("description_fr"));
    }

    #[test]
    fn un_ancien_cache_recoit_les_colonnes_du_nom_court_sans_tout_relire() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("c.db");
        {
            let db = Connection::open(&f).unwrap();
            db.execute_batch("CREATE TABLE plateformes (nom TEXT PRIMARY KEY, jeux INTEGER NOT NULL); INSERT INTO plateformes VALUES ('MS-DOS', 3);").unwrap();
        }
        let c = Cache::ouvrir(&f).unwrap();
        let n: i64 = c.db.query_row("SELECT jeux FROM plateformes WHERE nom = 'MS-DOS'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 3, "rien de perdu");
        let vide: Option<String> = c.db.query_row("SELECT nom_affiche FROM plateformes", [], |r| r.get(0)).unwrap();
        assert_eq!(vide, None);
    }

    #[test]
    fn lit_les_plateformes_sous_plusieurs_formes() {
        let attendu = vec![Plateforme { nom: "MS-DOS".into(), jeux: 812, ..Default::default() }];
        assert_eq!(sans_fiche(lire_plateformes(&json!([{"nom": "MS-DOS", "jeux": 812}]))), attendu);
        assert_eq!(sans_fiche(lire_plateformes(&json!({"plateformes": [{"nom": "MS-DOS", "nombre": 812}]}))), attendu);
        assert_eq!(sans_fiche(lire_plateformes(&json!({"items": [{"name": "MS-DOS", "total": 812}]}))), attendu);
        assert!(lire_plateformes(&json!({"rien": 1})).is_empty());
    }

    #[test]
    fn lit_une_page_de_catalogue_et_sait_s_il_en_reste() {
        let v = json!({"page": 1, "pages": 3, "jeux": [{"id": 110, "titre": "Dune", "plateforme": "MS-DOS"}]});
        let p = lire_page(&v, 1);
        assert_eq!(p.jeux.len(), 1);
        assert_eq!(p.jeux[0].titre, "Dune");
        assert_eq!(p.encore, Some(true));
        assert_eq!(lire_page(&v, 3).encore, Some(false));
        assert_eq!(lire_page(&json!([{"id": 1, "titre": "X"}]), 1).encore, None);
        assert_eq!(lire_page(&json!({"jeux": [], "suivante": null}), 1).encore, Some(false));
    }

    /// Le bloc JSON qui suit un titre de docs/EXEMPLES-API-JEUX-V1.md (réponses RÉELLES de Firehouse).
    pub(crate) fn exemple_reel(titre: &str) -> Value {
        let doc = include_str!("../../docs/EXEMPLES-API-JEUX-V1.md");
        let apres = &doc[doc.find(titre).unwrap_or_else(|| panic!("exemple « {titre} » absent"))..];
        let debut = apres.find("```json").unwrap() + 7;
        let fin = debut + apres[debut..].find("```").unwrap();
        serde_json::from_str(&apres[debut..fin]).unwrap()
    }

    #[test]
    fn lit_les_vraies_reponses_de_firehouse() {
        let p = sans_fiche(lire_plateformes(&exemple_reel("## `GET /plateformes`")));
        assert_eq!(p, vec![Plateforme { nom: "MS-DOS".into(), jeux: 1, ..Default::default() }, Plateforme { nom: "Nintendo 64".into(), jeux: 1, ..Default::default() }]);

        let page = lire_page(&exemple_reel("## `GET /catalogue"), 1);
        assert_eq!(page.encore, Some(false)); // "suivante": null
        assert_eq!(page.jeux.len(), 2);
        let dune = &page.jeux[0];
        assert_eq!((dune.id, dune.titre.as_str(), dune.annee), (110, "Dune", Some(1992)));
        assert_eq!(dune.genres, vec!["Aventure", "Stratégie"]);
        assert_eq!((dune.jaquette, dune.versions), (Some(true), Some(1)));
        assert_eq!(page.jeux[1].statut.as_deref(), Some("recherche"));
    }

    #[test]
    fn une_page_suivante_numerotee_veut_dire_qu_il_en_reste() {
        assert_eq!(lire_page(&json!({"suivante": 2, "jeux": [{"id": 1, "titre": "A"}]}), 1).encore, Some(true));
    }

    #[test]
    fn la_page_1_d_une_synchro_depuis_donne_les_ids_visibles() {
        let v = json!({"suivante": null, "ids_visibles": [110, 111], "jeux": [{"id": 110, "titre": "Dune",
                       "jaquette_empreinte": "abc", "developpeur": "Cryo"}]});
        let p = lire_page(&v, 1);
        assert_eq!(p.ids_visibles, Some(vec![110, 111]));
        assert_eq!(p.jeux[0].jaquette_empreinte.as_deref(), Some("abc"));
        assert_eq!(p.jeux[0].developpeur.as_deref(), Some("Cryo"));
        assert_eq!(lire_page(&json!({"jeux": []}), 1).ids_visibles, None);
    }

    #[test]
    fn l_increment_met_a_jour_et_retire_ce_qui_n_est_plus_visible() {
        let mut c = cache_exemple(); // 110, 111, 200
        c.garder_fiche(110, &json!({"id": 110}), "t").unwrap();
        c.garder_fiche(111, &json!({"id": 111}), "t").unwrap();
        let dune2 = JeuResume { maj_le: Some("2026-09-30T10:00:00".into()), ..jeu(110, "Dune (CD)", "MS-DOS", Some(1992), &[]) };
        let (maj, retires) = c.appliquer_increment(&[], &[dune2], &[110, 111], "t2").unwrap();
        assert_eq!((maj, retires), (1, 1)); // 200 n'est plus visible
        assert!(!c.contient(200).unwrap());
        assert_eq!(c.jeu(110).unwrap().unwrap().titre, "Dune (CD)");
        assert_eq!(c.fiche(110).unwrap(), None, "la fiche d'un jeu changé est périmée");
        assert!(c.fiche(111).unwrap().is_some(), "la fiche d'un jeu inchangé reste");
        assert_eq!(c.derniere_modification().unwrap().as_deref(), Some("2026-09-30T10:00:00"));
        assert_eq!(c.nombre_de_jeux().unwrap(), 2);
    }

    /// Le relevé réel du contrat 1.69 (fixtures/contrat169) : la page 1 du catalogue.
    fn page_169() -> Page {
        let v: Value = serde_json::from_str(include_str!("../fixtures/contrat169/catalogue-page1.json")).unwrap();
        lire_page(&v, 1)
    }

    #[test]
    fn la_page_reelle_1_69_lit_origine_et_boutiques() {
        let p = page_169();
        assert_eq!(p.jeux.iter().map(|j| j.id).collect::<Vec<_>>(), [31850, 31613, 31495, 24304]);
        assert_eq!((p.encore, p.ids_visibles.as_ref().map(Vec::len)), (Some(true), Some(4)));
        let ligne = |s: &str, i: &str| Some(vec![LigneBoutique { source: s.into(), id: i.into() }]);
        assert_eq!(p.jeux[0].boutiques, ligne("epic", "Eel"));
        assert_eq!(p.jeux[1].boutiques, ligne("gog", "1423049311"));
        assert_eq!(p.jeux[2].boutiques, ligne("steam", "813780"));
        assert_eq!(p.jeux[3].boutiques, Some(vec![]));
        assert_eq!(p.jeux.iter().map(est_fiche_boutique).collect::<Vec<_>>(), [true, true, true, false]);
        assert_eq!(p.jeux[3].origine.as_deref(), Some("firehouse"));
        // Les champs déjà connus restent lus (jaquette : Firehouse n'en a pas encore pour ces fiches).
        assert_eq!((p.jeux[0].versions, p.jeux[0].jaquette, p.jeux[0].titre.as_str()), (Some(0), Some(false), "Kingdom Come: Deliverance"));
        // Gardé puis relu par le cache : les champs survivent (`brut`).
        let mut c = Cache::en_memoire().unwrap();
        c.remplacer(&[], &p.jeux, "t").unwrap();
        assert_eq!(c.jeu(31850).unwrap().unwrap().boutiques, ligne("epic", "Eel"));
    }

    #[test]
    fn origine_et_boutiques_se_lisent_avec_tolerance() {
        let v = json!({"jeux": [
            {"id": 1, "titre": "A", "origine": 5, "boutiques": "epic"},
            {"id": 2, "titre": "B", "origine": "boutique", "boutiques": [{"source": "Steam", "id": 620}, {"source": "epic"}, 7, {"source": "", "id": "x"}, {"source": "gog", "id": " 12 "}]},
            {"id": 3, "titre": "C"}
        ]});
        let p = lire_page(&v, 1);
        assert_eq!(p.jeux.len(), 3, "jamais un jeu écarté pour ces champs");
        assert_eq!((p.jeux[0].origine.clone(), p.jeux[0].boutiques.clone()), (None, None));
        assert_eq!(
            p.jeux[1].boutiques,
            Some(vec![LigneBoutique { source: "steam".into(), id: "620".into() }, LigneBoutique { source: "gog".into(), id: "12".into() }]),
            "ligne par ligne : les illisibles laissées"
        );
        assert_eq!((p.jeux[2].origine.clone(), p.jeux[2].boutiques.clone()), (None, None));
        // Jamais déduit de `versions: 0` (un jeu en attente a aussi 0 version).
        assert!(!est_fiche_boutique(&JeuResume { versions: Some(0), statut: Some("recherche".into()), ..Default::default() }));
    }

    #[test]
    fn les_fiches_boutique_ne_sont_pas_dans_le_catalogue_firehouse() {
        let mut c = Cache::en_memoire().unwrap();
        c.remplacer(&[], &page_169().jeux, "t").unwrap();
        // Le catalogue : la seule ligne `firehouse` (plateformes, genres, hasard et totaux compris).
        let l = c.lister(&Filtre::default(), None, &[]).unwrap();
        assert_eq!((l.jeux.iter().map(|j| j.id).collect::<Vec<_>>(), l.total, l.total_ludotheque), (vec![24304], 1, 1));
        assert_eq!(c.lister(&Filtre { boutique: Some("firehouse".into()), ..Default::default() }, None, &[]).unwrap().total, 1);
        assert_eq!(c.plateformes(None).unwrap().iter().map(|p| p.nom.as_str()).collect::<Vec<_>>(), ["MUGEN"]);
        assert!(!c.genres(None, None).unwrap().contains(&"Bac à sable".to_string()));
        for _ in 0..20 {
            assert_eq!(c.au_hasard(None, None).unwrap().map(|j| j.id), Some(24304));
        }
        // Elles restent dans le cache du profil (liens des cartes, recherche, synchronisation).
        assert!(c.contient(31850).unwrap());
        assert_eq!(c.nombre_de_jeux().unwrap(), 4);
    }

    #[test]
    fn chaque_carte_de_boutique_trouve_sa_fiche_par_id_boutique() {
        let mut c = Cache::en_memoire().unwrap();
        c.remplacer(&[], &page_169().jeux, "t").unwrap();
        let liens = c.fiches_par_carte().unwrap();
        // Les ids des cartes du PC (`noyau::carte_de_boutique` : `id_boutique(boutique, clé)`).
        assert_eq!(liens.get(&id_boutique("epic", "Eel")), Some(&31850));
        assert_eq!(liens.get(&id_boutique("gog", "1423049311")), Some(&31613));
        assert_eq!(liens.get(&id_boutique("steam", "813780")), Some(&31495));
        assert_eq!(liens.len(), 3, "la ligne `firehouse` sans boutique ne relie rien");
        // Un cache d'avant 1.69 (sans `boutiques`) : aucun lien, sans erreur.
        let mut ancien = cache_exemple();
        assert!(ancien.fiches_par_carte().unwrap().is_empty());
        ancien.remplacer_boutique("galaxy", &[jeu_de_boutique("galaxy", "epic", "Eel", "Kingdom Come", true)]).unwrap();
        assert!(ancien.fiches_par_carte().unwrap().is_empty(), "une carte du PC n'est jamais prise pour une fiche");
    }

    #[test]
    fn la_table_des_liens_est_gardee_puis_recalculee_quand_le_catalogue_change() {
        let mut c = Cache::en_memoire().unwrap();
        c.remplacer(&[], &page_169().jeux, "t").unwrap();
        let a = c.fiches_par_carte().unwrap();
        assert!(std::sync::Arc::ptr_eq(&a, &c.fiches_par_carte().unwrap()), "calculée une seule fois");
        // Une fiche `firehouse` (une copie rangée) qui vise la même carte que la fiche `boutique` 31850 l'emporte, même
        // avec un numéro plus grand ; l'incrément remet la table à jour.
        let mut copie = page_169().jeux[3].clone();
        copie.id = 40000;
        copie.boutiques = Some(vec![LigneBoutique { source: "epic".into(), id: "Eel".into() }]);
        c.appliquer_increment(&[], &[copie], &[31850, 31613, 31495, 24304, 40000], "t2").unwrap();
        let b = c.fiches_par_carte().unwrap();
        assert!(!std::sync::Arc::ptr_eq(&a, &b));
        assert_eq!(b.get(&id_boutique("epic", "Eel")), Some(&40000));
        // Un compte changé : plus aucun lien.
        c.vider_firehouse("autre").unwrap();
        assert!(c.fiches_par_carte().unwrap().is_empty());
    }

    #[test]
    fn la_montee_au_schema_4_relit_tout_et_un_increment_change_l_origine() {
        let mut c = Cache::en_memoire().unwrap();
        c.remplacer(&[], &page_169().jeux, "t").unwrap();
        assert_eq!(c.meta("schema_catalogue").unwrap().as_deref(), Some("4"));
        // Un cache du schéma « 3 » : la synchronisation suivante le relit en entier (noyau, `a_jour`) ; ses fiches gardées
        // restent (seul un schéma d'avant « 3 » les efface).
        c.ecrire_meta("schema_catalogue", "3").unwrap();
        c.garder_fiche(24304, &json!({"id": 24304}), "t").unwrap();
        assert_ne!(c.meta("schema_catalogue").unwrap().as_deref(), Some(SCHEMA_CATALOGUE));
        c.remplacer(&[], &page_169().jeux, "t2").unwrap();
        assert_eq!(c.meta("schema_catalogue").unwrap().as_deref(), Some(SCHEMA_CATALOGUE));
        assert!(c.fiche(24304).unwrap().is_some(), "3 → 4 garde les fiches");
        c.ecrire_meta("schema_catalogue", "2").unwrap();
        c.remplacer(&[], &page_169().jeux, "t2").unwrap();
        assert_eq!(c.fiche(24304).unwrap(), None, "2 → 4 les efface");
        // Firehouse range une copie de Kingdom Come : la fiche devient `firehouse` (son `maj_le` avance) et entre au
        // catalogue ; ses `boutiques` relient toujours la carte Epic.
        let mut kcd = page_169().jeux[0].clone();
        kcd.origine = Some("firehouse".into());
        kcd.versions = Some(1);
        kcd.maj_le = Some("2026-12-16T10:00:00".into());
        c.appliquer_increment(&[], &[kcd], &[31850, 31613, 31495, 24304], "t3").unwrap();
        let l = c.lister(&Filtre::default(), None, &[]).unwrap();
        assert_eq!(l.jeux.iter().map(|j| j.id).collect::<Vec<_>>(), [31850, 24304], "triés par titre");
        assert_eq!(c.fiches_par_carte().unwrap().get(&id_boutique("epic", "Eel")), Some(&31850));
    }

    #[test]
    fn un_jeu_mal_forme_est_ignore_sans_casser_la_page() {
        let v = json!({"jeux": [{"id": 1, "titre": "Bon"}, {"titre": "sans id"}, "n'importe quoi"]});
        assert_eq!(lire_page(&v, 1).jeux.len(), 1);
    }

    #[test]
    fn filtre_par_plateforme_texte_sans_accents_et_genre() {
        let c = cache_exemple();
        let tous = c.lister(&Filtre::default(), None, &[]).unwrap();
        assert_eq!((tous.total, tous.total_ludotheque), (3, 3));
        assert_eq!(c.lister(&Filtre { plateforme: Some("MS-DOS".into()), ..Default::default() }, None, &[]).unwrap().total, 2);
        let echo = c.lister(&Filtre { texte: Some("echo".into()), ..Default::default() }, None, &[]).unwrap();
        assert_eq!(echo.jeux[0].titre, "Écho du passé");
        let strat = c.lister(&Filtre { genre: Some("Stratégie".into()), ..Default::default() }, None, &[]).unwrap();
        assert_eq!(strat.jeux.iter().map(|j| j.id).collect::<Vec<_>>(), vec![110]);
    }

    #[test]
    fn trie_par_titre_ou_par_annee() {
        let c = cache_exemple();
        let titres = |tri: Option<&str>| {
            c.lister(&Filtre { tri: tri.map(String::from), ..Default::default() }, None, &[])
                .unwrap()
                .jeux
                .into_iter()
                .map(|j| j.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(titres(None), vec![110, 111, 200]);
        assert_eq!(titres(Some("annee")), vec![110, 200, 111]);
        assert_eq!(titres(Some("annee_desc")), vec![111, 200, 110]);
    }

    #[test]
    fn remplacer_retire_les_jeux_devenus_invisibles_et_leurs_fiches() {
        let mut c = cache_exemple();
        c.garder_fiche(200, &json!({"id": 200}), "t").unwrap();
        c.remplacer(&[], &[jeu(110, "Dune", "MS-DOS", None, &[])], "t2").unwrap();
        assert!(!c.contient(200).unwrap());
        assert_eq!(c.fiche(200).unwrap(), None);
        assert_eq!(c.synchronise_le().unwrap().as_deref(), Some("t2"));
    }

    #[test]
    fn les_plateformes_comptent_les_jeux_du_cache() {
        let c = cache_exemple();
        let p = c.plateformes(None).unwrap();
        assert_eq!(p.iter().map(|p| (p.nom.as_str(), p.jeux)).collect::<Vec<_>>(), vec![("MS-DOS", 2), ("Super Nintendo", 1)]);
        assert_eq!(c.genres(Some("MS-DOS"), None).unwrap(), vec!["Aventure", "Stratégie"]);
    }

    #[test]
    fn la_ludotheque_locale_ne_montre_que_les_jeux_du_pc() {
        let c = cache_exemple(); // 110, 111 (MS-DOS), 200 (Super Nintendo)
        let locale = Some(&[110i64, 999][..]); // 999 : sur le PC mais invisible pour ce profil
        let l = c.lister(&Filtre::default(), locale, &[]).unwrap();
        assert_eq!(l.jeux.iter().map(|j| j.id).collect::<Vec<_>>(), vec![110]);
        assert_eq!((l.total, l.total_ludotheque), (1, 1));
        assert_eq!(c.plateformes(locale).unwrap(), vec![Plateforme { nom: "MS-DOS".into(), jeux: 1, ..Default::default() }]);
        assert_eq!(c.genres(None, locale).unwrap(), vec!["Aventure", "Stratégie"]);
        assert_eq!(c.au_hasard(None, locale).unwrap().unwrap().id, 110);
        assert!(c.lister(&Filtre::default(), Some(&[]), &[]).unwrap().jeux.is_empty(), "PC vide : ludothèque vide");
    }

    #[test]
    fn un_jeu_au_hasard_reste_dans_la_plateforme() {
        let c = cache_exemple();
        for _ in 0..10 {
            assert_eq!(c.au_hasard(Some("Super Nintendo"), None).unwrap().unwrap().id, 200);
        }
    }

    #[test]
    fn le_cache_survit_a_la_fermeture() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("seb").join("ludotheque.db");
        {
            let mut c = Cache::ouvrir(&f).unwrap();
            c.remplacer(&[], &[jeu(1, "A", "PC", None, &[])], "t").unwrap();
        }
        assert_eq!(Cache::ouvrir(&f).unwrap().lister(&Filtre::default(), None, &[]).unwrap().total, 1);
    }
}
