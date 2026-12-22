//! ZR2 (contrat 1.76, besoin 93 ; ✅ Seb 22/12) : les RÉGLAGES CONSEILLÉS d'un jeu PC, servis par Firehouse dans
//! `/triche` (`reglages_conseilles[]`, à côté d'`options_lancement[]`). Un réglage = une ou plusieurs lignes `clé=valeur`
//! d'un fichier `.ini` (ou `.cfg`) du jeu, dans le dossier du jeu ou dans `Documents\My Games`.
//!
//! Règles (contrat 1.76 § 3, « Précisions de Frogtend ») :
//! - lecture STRICTE : un réglage dont un champ (ou une action) est hors règle est refusé EN ENTIER, jamais corrigé ;
//! - `boutiques` vaut PAR ACTION : seule l'action de la copie installée est faite (Skyrim : un dossier par boutique) ;
//! - Frogtend ne crée JAMAIS de dossier : dossier absent = « lance le jeu une fois » ; un fichier absent est créé (avec
//!   sa section et sa ligne) si `si_absent: creer` ;
//! - encodages `utf-8`, `utf-8-bom`, `cp1252` (section, clé, valeur et séparateur en ASCII seulement) ; tout est comparé
//!   en OCTETS, le reste du fichier est recopié à l'identique (un commentaire cp1252 reste tel quel), jamais de BOM ajouté ;
//! - une ligne existante est retrouvée avec ou sans espaces autour du « = », casse de la clé ignorée (Bethesda et
//!   REDengine l'ignorent) — à la pose ET au retrait : jamais une seconde ligne ;
//! - rien sans le oui de la personne ; au retrait, la valeur d'avant n'est remise QUE si la valeur est encore celle de
//!   Frogtend (sinon rien n'est touché, et c'est dit) ; un fichier créé par Frogtend et resté vide est retiré ;
//! - une copie de sécurité de chaque fichier est gardée avant de le modifier ; un fichier en lecture seule (souvent voulu
//!   par le joueur) n'est jamais touché, son attribut jamais retiré ;
//! - le journal ne dit que des identifiants et des nombres (ni chemin, ni clé, ni valeur).
//!
//! Ce moteur est PROPRE à ZR2 : le moteur `ini_cle` des outils de mods (contrat 1.63, `mods_outils`) n'est pas changé.
//! Les réglages posés sont rangés dans le dossier de garde des mods du jeu (`<garde>/reglages-conseilles/etat.json`) :
//! les mods y lisent les clés tenues (et réciproquement), jamais deux valeurs pour une même clé.

use crate::erreurs::{Erreur, Resultat};
use crate::jeux_pc::JeuPc;
use crate::mods::Racines;
use crate::mods_outils::IniRetrait;
use crate::options_lancement as ol;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Au plus ce nombre de réglages par jeu (contrat 1.76 § 1.1).
pub const REGLAGES_MAX: usize = 8;
/// Au plus ce nombre d'actions par réglage (une par boutique, quelques lignes chacune).
pub const ACTIONS_MAX: usize = 16;
/// Au plus ce nombre de réglages montrés dans un accord ; au-delà, la demande est refusée.
pub const PROPOSEES_MAX: usize = 2 * REGLAGES_MAX;
/// Un `cle_reglage` fait au plus ce nombre de caractères (il est opaque : jamais interprété).
const CLE_REGLAGE_MAX: usize = 64;
/// Au plus ce nombre d'effets par réglage (contrat 1.76 § 3.1) ; au-delà, le réglage est refusé.
pub const EFFETS_MAX: usize = 3;
const URL_MAX: usize = 500;
const VERIFIE_SUR_MAX: usize = 40;
const BOUTIQUES_MAX: usize = 16;
/// Un fichier de réglages plus gros n'est jamais lu (un Skyrim.ini fait quelques Ko).
pub const FICHIER_INI_MAX: u64 = 4 * 1024 * 1024;
/// Le dossier des réglages posés, dans la garde des mods du jeu.
pub const DOSSIER: &str = "reglages-conseilles";
/// Le fichier des réglages posés.
pub const FICHIER: &str = "etat.json";
/// Le motif d'une demande de pose qui ne correspond pas à un accord.
pub const MOTIF_POSE_DOUTEUSE: &str = "Ces réglages ne correspondent pas à ce qui a été proposé : rien n'est changé.";

const BOM: &[u8] = b"\xef\xbb\xbf";

// --- Lecture STRICTE de ce que sert Firehouse ---

/// L'encodage d'un fichier de réglages (contrat 1.76 § 3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encodage {
    #[serde(rename = "utf-8")]
    Utf8,
    #[serde(rename = "utf-8-bom")]
    Utf8Bom,
    #[serde(rename = "cp1252")]
    Cp1252,
}

impl Encodage {
    fn depuis(s: &str) -> Option<Self> {
        match s {
            "utf-8" => Some(Encodage::Utf8),
            "utf-8-bom" => Some(Encodage::Utf8Bom),
            "cp1252" => Some(Encodage::Cp1252),
            _ => None,
        }
    }

    /// Le fichier doit-il être de l'UTF-8 valide (sinon Frogtend n'y touche pas) ?
    fn exige_utf8(self) -> bool {
        self != Encodage::Cp1252
    }
}

/// Une action `ini_cle` servie, relue et revérifiée.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ActionIni {
    /// `jeu` ou `documents_my_games`.
    pub base: String,
    /// Relatif à la base, `/` (jamais `..`, jamais absolu).
    pub chemin: String,
    pub section: Option<String>,
    pub cle: String,
    pub valeur: String,
    pub separateur: String,
    pub encodage: Encodage,
    pub creer_si_absent: bool,
    /// Les clés des boutiques de CETTE action (minuscules) ; vide : toutes.
    pub boutiques: Vec<String>,
}

/// Un réglage servi par Firehouse, relu par la règle stricte.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReglageServi {
    pub cle_reglage: String,
    pub titre_fr: String,
    pub pourquoi_fr: String,
    pub effets_fr: Vec<String>,
    pub conseille: bool,
    pub version_jeu_min: Option<String>,
    pub version_jeu_max: Option<String>,
    /// Gardé seulement sous sa forme courte « boutique + version » (« GOG v1.04 »).
    pub verifie_sur: Option<String>,
    pub source_url: Option<String>,
    /// Le nom de la source, tiré de son adresse (« PCGamingWiki ») : jamais l'adresse brute à l'écran.
    pub source_nom: Option<String>,
    pub revision: u64,
    pub actions: Vec<ActionIni>,
    /// Les arguments de lancement d'un réglage MIXTE (ini + argument) : pas encore gérés.
    pub arguments: Vec<String>,
}

impl ReglageServi {
    /// Un réglage mixte (ini + argument de lancement) : lu, montré « pas encore géré ».
    pub fn mixte(&self) -> bool {
        !self.arguments.is_empty()
    }
}

/// Un caractère de FORMAT Unicode (catégorie Cf) : invisible, il change l'affichage ou la lecture d'un texte (sens
/// d'écriture U+202A à U+202E et U+2066 à U+2069, largeur nulle U+200B à U+200F, U+FEFF, trait d'union conditionnel…).
fn caractere_de_format(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0001}'
            | '\u{E0020}'..='\u{E007F}'
    )
}

/// Un texte d'une ligne de réglages sûr : ni caractère de contrôle (fins de ligne comprises), ni caractère de format
/// Unicode (un texte qui ne se lit pas comme il s'écrit).
fn texte_sur(s: &str) -> bool {
    !s.chars().any(|c| c.is_control() || caractere_de_format(c))
}

/// Un nom de section sûr : court, sans crochet, sans blanc autour, sans caractère de contrôle ni de format.
fn section_sure(s: &str) -> bool {
    (1..=64).contains(&s.len()) && texte_sur(s) && !s.contains(['[', ']']) && s.trim() == s
}

/// Le cœur du séparateur (« = » pour « = ») : ce qui est cherché dans une ligne existante.
fn coeur(separateur: &str) -> &str {
    separateur.trim_matches([' ', '\t'])
}

/// Un séparateur sûr : des blancs (espaces, tabulations) autour d'UN SEUL « = » ou « : ».
fn separateur_sur(s: &str) -> bool {
    (1..=8).contains(&s.len()) && matches!(coeur(s), "=" | ":") && s.chars().all(|c| matches!(c, ' ' | '\t' | '=' | ':'))
}

/// Une clé sûre : courte, sans aucun blanc, jamais une section ni un commentaire, sans le cœur de son séparateur.
fn cle_sure(cle: &str, separateur: &str) -> bool {
    (1..=128).contains(&cle.len())
        && texte_sur(cle)
        && !cle.chars().any(char::is_whitespace)
        && !cle.contains(['=', ':'])
        && !cle.contains(coeur(separateur))
        && !cle.starts_with(['[', ';', '#'])
}

/// Une valeur qui ressemble à un chemin ou à une adresse (`\\`, `C:`, `://`) : jamais écrite par un réglage conseillé
/// (un réglage règle une option, jamais l'endroit où le jeu va lire ou écrire).
fn ressemble_a_un_chemin(v: &str) -> bool {
    v.contains('\\') || v.contains("://") || v.as_bytes().windows(2).any(|w| w[0].is_ascii_alphabetic() && w[1] == b':')
}

/// Une valeur sûre : courte, sans blanc autour (une ligne existante est relue sans eux), sans caractère de contrôle ni
/// de format, jamais un chemin ni une adresse.
fn valeur_sure(v: &str) -> bool {
    v.len() <= 512 && texte_sur(v) && v.trim() == v && !ressemble_a_un_chemin(v)
}

/// Une ligne `section / clé / séparateur / valeur` sûre pour cet encodage (cp1252 : tout en ASCII).
fn ligne_sure(section: Option<&str>, cle: &str, separateur: &str, valeur: &str, encodage: Encodage) -> bool {
    section.is_none_or(section_sure)
        && separateur_sur(separateur)
        && cle_sure(cle, separateur)
        && valeur_sure(valeur)
        && (encodage != Encodage::Cp1252 || (cle.is_ascii() && valeur.is_ascii() && separateur.is_ascii() && section.is_none_or(str::is_ascii)))
}

/// Un composant de nom court Windows (8.3, `PROGRA~1`) : il désignerait un autre fichier que celui qu'il semble nommer.
fn nom_court(p: &str) -> bool {
    p.as_bytes().windows(2).any(|w| w[0] == b'~' && w[1].is_ascii_digit())
}

/// Un chemin de fichier de réglages sûr pour cette base : relatif, sans `..`, sans nom réservé, jamais dans le dossier de
/// Frogtend du jeu ; dans `My Games`, jamais à sa racine (au moins un dossier de jeu) ; un `.ini` ou un `.cfg` ; jamais
/// un dossier de parties (`Saves`, `Save`) ni un fichier de partie (`.ess`, `.skse`, `.sav`).
pub fn chemin_reglage_sur(base: &str, chemin: &str) -> bool {
    if chemin.is_empty() || chemin.ends_with('/') || !texte_sur(chemin) || chemin.contains(['\\', ':']) || nom_court(chemin) {
        return false;
    }
    if !crate::mods::chemin_relatif_sur(base, chemin) {
        return false;
    }
    let parties: Vec<&str> = chemin.split('/').collect();
    if base == crate::mods::RACINE_MY_GAMES && parties.len() < 2 {
        return false;
    }
    let nom = parties.last().map(|n| n.to_ascii_lowercase()).unwrap_or_default();
    if !(nom.ends_with(".ini") || nom.ends_with(".cfg")) || nom.len() <= 4 {
        return false;
    }
    !parties.iter().any(|p| {
        let p = p.to_ascii_lowercase();
        p == "saves" || p == "save" || [".ess", ".skse", ".sav"].iter().any(|x| p.ends_with(x))
    })
}

/// Les boutiques servies (`[]` : toutes) ; `None` : pas un tableau de clés sûres.
fn boutiques_servies(v: &Value) -> Option<Vec<String>> {
    let l = v.as_array()?;
    if l.len() > BOUTIQUES_MAX {
        return None;
    }
    let mut b = Vec::new();
    for e in l {
        let k = e.as_str()?.trim().to_ascii_lowercase();
        if k.is_empty() || k.len() > 32 || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        b.push(k);
    }
    Some(b)
}

/// Une action `ini_cle`, ou `None` si un champ manque ou est hors règle.
fn action_ini(o: &serde_json::Map<String, Value>) -> Option<ActionIni> {
    let texte = |k: &str| o.get(k)?.as_str();
    let base = texte("base")?;
    if base != crate::mods::RACINE_JEU && base != crate::mods::RACINE_MY_GAMES {
        return None;
    }
    let chemin = texte("chemin")?;
    if !chemin_reglage_sur(base, chemin) {
        return None;
    }
    let section = match o.get("section")? {
        Value::Null => None,
        Value::String(s) if section_sure(s) => Some(s.clone()),
        _ => return None,
    };
    let cle = texte("cle")?;
    let valeur = texte("valeur")?;
    let separateur = texte("separateur")?;
    let encodage = Encodage::depuis(texte("encodage")?)?;
    let creer_si_absent = match texte("si_absent")? {
        "creer" => true,
        "refuser" => false,
        _ => return None,
    };
    let boutiques = boutiques_servies(o.get("boutiques")?)?;
    // Une ligne d'un seul tenant : séparateur = blancs + un seul « = » ou « : », clé sans blanc, valeur jamais un chemin ni
    // une adresse, aucun caractère de contrôle ni de format (sécurité I4, relecture du 22/12) ; cp1252 : tout en ASCII.
    if !ligne_sure(section.as_deref(), cle, separateur, valeur, encodage) {
        return None;
    }
    Some(ActionIni {
        base: base.into(),
        chemin: chemin.into(),
        section,
        cle: cle.into(),
        valeur: valeur.into(),
        separateur: separateur.into(),
        encodage,
        creer_si_absent,
        boutiques,
    })
}

/// Le nom d'une source d'après son adresse (« https://www.pcgamingwiki.com/wiki/X » → « PCGamingWiki »).
pub fn nom_de_source(url: &str) -> Option<String> {
    let reste = url.strip_prefix("https://")?;
    let hote = reste.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    let hote = hote.strip_prefix("www.").unwrap_or(&hote).to_string();
    if hote.is_empty() {
        return None;
    }
    Some(match hote.as_str() {
        "pcgamingwiki.com" => "PCGamingWiki".into(),
        "steamcommunity.com" => "Steam".into(),
        "nexusmods.com" => "Nexus Mods".into(),
        _ => hote,
    })
}

/// `verifie_sur` sous sa forme courte « boutique + version » (« GOG v1.04 », « Steam 1.6.1170 ») ; sinon rien.
pub fn verifie_sur_court(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.chars().count() > VERIFIE_SUR_MAX {
        return None;
    }
    let (boutique, version) = s.split_once(' ')?;
    let connue = ["steam", "gog", "epic", "xbox", "amazon", "ubisoft", "ea"].contains(&boutique.to_ascii_lowercase().as_str());
    let v = version.trim().strip_prefix(['v', 'V']).unwrap_or(version.trim());
    let bonne = !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.') && v.starts_with(|c: char| c.is_ascii_digit());
    (connue && bonne).then(|| s.to_string())
}

/// Un `cle_reglage` sûr : opaque, court, sans blanc autour, sans caractère de contrôle ni de format.
pub fn cle_reglage_sure(c: &str) -> bool {
    !c.is_empty() && c.chars().count() <= CLE_REGLAGE_MAX && c.trim() == c && texte_sur(c)
}

/// Un réglage servi, ou `None` s'il est refusé en entier (un champ absent, mal typé, une action hors règle) ou s'il
/// n'est fait QUE d'arguments de lancement (doublon d'`options_lancement[]`, contrat 1.76 § 3.9).
fn reglage_servi(v: &Value) -> Option<ReglageServi> {
    let o = v.as_object()?;
    let cle_reglage = o.get("cle_reglage")?.as_str()?;
    if !cle_reglage_sure(cle_reglage) {
        return None;
    }
    let titre_fr = ol::texte_servi(o.get("titre_fr")?, ol::TITRE_MAX).ok().filter(|t| !t.is_empty())?;
    // Le pourquoi est obligatoire (contrat 1.76 § 3.1 : une chaîne, jamais `null`).
    let pourquoi_fr = ol::texte_servi(o.get("pourquoi_fr")?, ol::POURQUOI_MAX).ok()?;
    // Au plus EFFETS_MAX effets : au-delà, le réglage est refusé (jamais coupé : la personne doit tout lire).
    let liste_effets = o.get("effets_fr")?.as_array()?;
    if liste_effets.len() > EFFETS_MAX {
        return None;
    }
    let mut effets_fr = Vec::new();
    for e in liste_effets {
        let t = ol::texte_servi(e, ol::EFFET_MAX).ok()?;
        if !t.is_empty() {
            effets_fr.push(t);
        }
    }
    let conseille = o.get("conseille")?.as_bool()?;
    // L'union des boutiques des actions : relue (forme), jamais utilisée (chaque action porte les siennes, § 3.7).
    boutiques_servies(o.get("boutiques")?)?;
    let version_jeu_min = ol::borne_servie(Some(o.get("version_jeu_min")?)).ok()?;
    let version_jeu_max = ol::borne_servie(Some(o.get("version_jeu_max")?)).ok()?;
    let verifie_sur = match o.get("verifie_sur")? {
        Value::Null => None,
        Value::String(s) => verifie_sur_court(s),
        _ => return None,
    };
    // La source est obligatoire (une adresse https) : un réglage sans source n'est jamais montré.
    let source_url = match o.get("source")? {
        Value::String(u) => {
            if !u.starts_with("https://") || u.len() > URL_MAX || u.chars().any(|c| c.is_whitespace() || c.is_control() || caractere_de_format(c)) {
                return None;
            }
            Some(u.clone())
        }
        _ => return None,
    };
    let source_nom = source_url.as_deref().and_then(nom_de_source);
    let revision = o.get("revision")?.as_u64()?;
    let liste = o.get("actions")?.as_array()?;
    if liste.is_empty() || liste.len() > ACTIONS_MAX {
        return None;
    }
    let (mut actions, mut arguments) = (Vec::new(), Vec::new());
    for a in liste {
        let a = a.as_object()?;
        match a.get("type")?.as_str()? {
            "ini_cle" => actions.push(action_ini(a)?),
            "argument_lancement" => {
                let arg = a.get("argument")?.as_str()?;
                if !ol::argument_servi_valable(arg) {
                    return None;
                }
                if let Some(b) = a.get("boutiques") {
                    if !b.is_null() {
                        boutiques_servies(b)?;
                    }
                }
                arguments.push(arg.to_string());
            }
            // Une action inconnue fait refuser le réglage en entier (§ 1.3).
            _ => return None,
        }
    }
    if actions.is_empty() {
        return None;
    }
    Some(ReglageServi { cle_reglage: cle_reglage.into(), titre_fr, pourquoi_fr, effets_fr, conseille, version_jeu_min, version_jeu_max, verifie_sur, source_url, source_nom, revision, actions, arguments })
}

/// Les réglages SERVIS dans une réponse `/triche` (`reglages_conseilles[]` ; absent ou d'une autre forme : aucun). Un
/// réglage hors règle est refusé en entier ; un `cle_reglage` en double est laissé ; au plus [`REGLAGES_MAX`], dans
/// l'ordre servi.
pub fn reglages_servis(triche: &Value) -> Vec<ReglageServi> {
    let Some(l) = triche.get("reglages_conseilles").and_then(Value::as_array) else { return vec![] };
    let mut r: Vec<ReglageServi> = Vec::new();
    for v in l {
        if r.len() >= REGLAGES_MAX {
            break;
        }
        let Some(x) = reglage_servi(v) else { continue };
        // Un `cle_reglage` en double : le PREMIER servi est gardé (l'ordre de Firehouse fait foi), les suivants laissés.
        if r.iter().any(|y| y.cle_reglage == x.cle_reglage) {
            continue;
        }
        r.push(x);
    }
    r
}

/// Les actions d'un réglage qui valent pour cette copie (`copie` : clé de boutique, `None` : copie Firehouse) —
/// recalculées action par action (§ 3.7), jamais d'après l'union du réglage.
pub fn actions_de_la_copie<'a>(r: &'a ReglageServi, copie: Option<&str>) -> Vec<&'a ActionIni> {
    r.actions.iter().filter(|a| ol::copie_acceptee(&a.boutiques, copie)).collect()
}

/// L'anti-triche que `/triche` connaît (`en_ligne.anticheat` et `anticheats`), dit en une phrase dans l'accord ; rien :
/// `None`.
pub fn anti_triche_de(triche: &Value) -> Option<String> {
    let e = &triche["en_ligne"];
    let texte = |v: &Value| v.as_str().map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("false")).map(String::from);
    let mut noms: Vec<String> = texte(&e["anticheat"]).into_iter().collect();
    for a in e["anticheats"].as_array().into_iter().flatten().filter_map(texte) {
        if !noms.iter().any(|n| n.eq_ignore_ascii_case(&a)) {
            noms.push(a);
        }
    }
    if noms.is_empty() {
        return None;
    }
    Some(format!(
        "⚠ Ce jeu a un anti-triche ({}) : ces réglages ne changent qu'un fichier de réglages, mais réserve-les au jeu hors ligne en cas de doute.",
        noms.join(", ")
    ))
}

// --- Le moteur des fichiers de réglages (octets) ---

/// L'en-tête de section d'une ligne (`[General]` → `General`, blancs autour ignorés, un commentaire `;` ou `#` après le
/// crochet fermant permis : `[General] ; réglages`), en octets.
fn entete<'a>(o: &'a [u8], l: &(usize, usize, usize)) -> Option<&'a [u8]> {
    let t = o[l.0..l.1].trim_ascii();
    if t.first() != Some(&b'[') {
        return None;
    }
    let fin = t.iter().position(|c| *c == b']')?;
    let reste = t[fin + 1..].trim_ascii_start();
    (reste.is_empty() || reste[0] == b';' || reste[0] == b'#').then(|| &t[1..fin])
}

fn vide(o: &[u8], l: &(usize, usize, usize)) -> bool {
    o[l.0..l.1].iter().all(u8::is_ascii_whitespace)
}

/// Où vivent les lignes d'une section : (index de son en-tête s'il existe, première ligne du corps, fin exclusive).
type Plage = (Option<usize>, usize, usize);

/// Les lignes de la section `s` (casse ignorée). Sans section (`None`) : seulement les lignes AVANT le premier en-tête
/// (jamais celles d'une section : une clé sans section n'est pas celle d'une section). `Ok(None)` : section absente ;
/// `Err(())` : section en double.
fn plage_section(o: &[u8], l: &[(usize, usize, usize)], s: Option<&str>) -> Result<Option<Plage>, ()> {
    let entetes: Vec<usize> = (0..l.len()).filter(|i| entete(o, &l[*i]).is_some()).collect();
    let Some(s) = s else { return Ok(Some((None, 0, entetes.first().copied().unwrap_or(l.len())))) };
    let siennes: Vec<usize> = entetes.iter().copied().filter(|i| entete(o, &l[*i]).is_some_and(|e| e.trim_ascii().eq_ignore_ascii_case(s.as_bytes()))).collect();
    match siennes.as_slice() {
        [] => Ok(None),
        [e] => Ok(Some((Some(*e), e + 1, entetes.iter().copied().find(|i| i > e).unwrap_or(l.len())))),
        _ => Err(()),
    }
}

/// Le premier `aiguille` dans `botte` (octets).
fn chercher(botte: &[u8], aiguille: &[u8]) -> Option<usize> {
    if aiguille.is_empty() || aiguille.len() > botte.len() {
        return None;
    }
    botte.windows(aiguille.len()).position(|w| w == aiguille)
}

/// Une ligne de cette clé : (index, début de la valeur, fin de la valeur). La clé va jusqu'au premier cœur du séparateur,
/// blancs autour ignorés, casse ignorée ; la valeur sans ses blancs autour. Les en-têtes et les commentaires (`;`, `#`)
/// ne comptent jamais.
fn trouver(o: &[u8], l: &[(usize, usize, usize)], cle: &str, separateur: &str, plage: Plage) -> Vec<(usize, usize, usize)> {
    let c = coeur(separateur).as_bytes();
    l.iter()
        .enumerate()
        .filter(|(i, _)| *i >= plage.1 && *i < plage.2)
        .filter_map(|(i, x)| {
            let t = &o[x.0..x.1];
            let debut = t.trim_ascii_start();
            if debut.starts_with(b";") || debut.starts_with(b"#") || entete(o, x).is_some() {
                return None;
            }
            let k = chercher(t, c)?;
            if !t[..k].trim_ascii().eq_ignore_ascii_case(cle.as_bytes()) {
                return None;
            }
            let mut vd = k + c.len();
            while vd < t.len() && (t[vd] == b' ' || t[vd] == b'\t') {
                vd += 1;
            }
            let mut vf = t.len();
            while vf > vd && (t[vf - 1] == b' ' || t[vf - 1] == b'\t') {
                vf -= 1;
            }
            Some((i, x.0 + vd, x.0 + vf))
        })
        .collect()
}

/// Le corps est-il de l'UTF-8 valide (BOM retiré) ?
fn utf8_valide(o: &[u8]) -> bool {
    std::str::from_utf8(o.strip_prefix(BOM).unwrap_or(o)).is_ok()
}

/// Ce que la pose d'une action ferait au fichier (pur ; rien n'est écrit).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CalculPose {
    /// Les octets à écrire ; `None` : la valeur y est déjà.
    pub octets: Option<Vec<u8>>,
    pub valeur_avant: Option<String>,
    pub cree: bool,
    pub section_ajoutee: bool,
}

/// Les refus du moteur, en mots simples (jamais une clé, une valeur ni un chemin).
fn refus(m: &str) -> Erreur {
    Erreur::Refus(m.into())
}
const REFUS_ILLISIBLE: &str = "Un fichier de réglages de ce jeu n'est pas lisible dans l'encodage attendu : Frogtend n'y touche pas. Rien n'est changé.";
const REFUS_DOUBLE: &str = "Un fichier de réglages de ce jeu contient deux fois le même réglage : Frogtend n'y touche pas. Rien n'est changé.";
const REFUS_SECTION_DOUBLE: &str = "Un fichier de réglages de ce jeu contient deux fois la même section : Frogtend n'y touche pas. Rien n'est changé.";
const REFUS_ABSENT: &str = "Le fichier de réglages de ce jeu n'existe pas encore : lance le jeu une fois, puis réessaie. Rien n'est changé.";
const REFUS_VALEUR_ILLISIBLE: &str = "Une valeur actuelle d'un fichier de réglages n'est pas lisible : Frogtend n'y touche pas. Rien n'est changé.";

/// La valeur actuelle d'une action dans le fichier (`None` : ligne absente, ou fichier absent). `Err` : fichier
/// illisible dans son encodage, clé ou section en double, valeur actuelle qui n'est pas de l'UTF-8 (Frogtend ne la
/// remplacerait jamais sans pouvoir la remettre telle quelle).
pub fn valeur_actuelle(avant: Option<&[u8]>, a: &ActionIni) -> Resultat<Option<String>> {
    let Some(o) = avant else { return Ok(None) };
    if a.encodage.exige_utf8() && !utf8_valide(o) {
        return Err(refus(REFUS_ILLISIBLE));
    }
    let l = crate::mods_outils::lignes(o);
    let plage = match plage_section(o, &l, a.section.as_deref()) {
        Err(()) => return Err(refus(REFUS_SECTION_DOUBLE)),
        Ok(None) => return Ok(None),
        Ok(Some(p)) => p,
    };
    match trouver(o, &l, &a.cle, &a.separateur, plage).as_slice() {
        [] => Ok(None),
        [(_, d, f)] => std::str::from_utf8(&o[*d..*f]).map(|v| Some(v.to_string())).map_err(|_| refus(REFUS_VALEUR_ILLISIBLE)),
        _ => Err(refus(REFUS_DOUBLE)),
    }
}

/// Calcule la pose d'une action (`avant` : `None` si le fichier n'existe pas). Fichier absent : créé avec sa section et
/// sa ligne (CRLF, BOM seulement pour `utf-8-bom`) si `si_absent: creer`. Ligne présente (avec ou sans espaces autour du
/// séparateur, casse de la clé ignorée) : seule sa VALEUR est remplacée, le reste de la ligne et du fichier intact. Ligne
/// absente : ajoutée après la dernière ligne non vide de sa section (ou à la fin) ; section absente : ajoutée à la fin.
pub fn calculer_pose(avant: Option<&[u8]>, a: &ActionIni) -> Resultat<CalculPose> {
    let ligne = format!("{}{}{}", a.cle, a.separateur, a.valeur);
    let Some(o) = avant else {
        if !a.creer_si_absent {
            return Err(refus(REFUS_ABSENT));
        }
        let mut r = if a.encodage == Encodage::Utf8Bom { BOM.to_vec() } else { Vec::new() };
        if let Some(s) = &a.section {
            r.extend_from_slice(format!("[{s}]\r\n").as_bytes());
        }
        r.extend_from_slice(format!("{ligne}\r\n").as_bytes());
        return Ok(CalculPose { octets: Some(r), valeur_avant: None, cree: true, section_ajoutee: a.section.is_some() });
    };
    if a.encodage.exige_utf8() && !utf8_valide(o) {
        return Err(refus(REFUS_ILLISIBLE));
    }
    let l = crate::mods_outils::lignes(o);
    let eol = crate::mods_outils::fin_de_ligne(o);
    let corps_vide = o.len() <= if o.starts_with(BOM) { 3 } else { 0 };
    let plage = match plage_section(o, &l, a.section.as_deref()) {
        Err(()) => return Err(refus(REFUS_SECTION_DOUBLE)),
        Ok(Some(p)) => p,
        Ok(None) => {
            // Section absente : ajoutée à la fin, avec sa ligne.
            let s = a.section.as_deref().unwrap_or_default();
            let mut r = o.to_vec();
            if !corps_vide && !r.ends_with(b"\n") {
                r.extend_from_slice(eol);
            }
            for x in [format!("[{s}]"), ligne] {
                r.extend_from_slice(x.as_bytes());
                r.extend_from_slice(eol);
            }
            return Ok(CalculPose { octets: Some(r), valeur_avant: None, cree: false, section_ajoutee: true });
        }
    };
    match trouver(o, &l, &a.cle, &a.separateur, plage).as_slice() {
        [] => {
            // Ligne absente : après la dernière ligne non vide de sa plage (la section, ou le haut du fichier avant le
            // premier en-tête) ; plage vide : au début de la plage (juste après l'en-tête, ou en tête du fichier).
            let (e, debut, fin) = plage;
            let pos = match (debut..fin).rev().find(|i| !vide(o, &l[*i])) {
                Some(k) => l[k].2,
                None => match e {
                    Some(e) => l[e].2,
                    None if fin < l.len() => l[fin].0,
                    None => o.len(),
                },
            };
            let mut ins = Vec::new();
            if pos > 0 && !o[..pos].ends_with(b"\n") && !(pos == 3 && o.starts_with(BOM)) {
                ins.extend_from_slice(eol);
            }
            ins.extend_from_slice(ligne.as_bytes());
            ins.extend_from_slice(eol);
            let mut r = o.to_vec();
            r.splice(pos..pos, ins);
            Ok(CalculPose { octets: Some(r), ..Default::default() })
        }
        [(_, d, f)] => {
            let actuelle = std::str::from_utf8(&o[*d..*f]).map_err(|_| refus(REFUS_VALEUR_ILLISIBLE))?.to_string();
            if actuelle == a.valeur {
                return Ok(CalculPose { octets: None, valeur_avant: Some(actuelle), ..Default::default() });
            }
            let mut r = Vec::with_capacity(o.len() + a.valeur.len());
            r.extend_from_slice(&o[..*d]);
            r.extend_from_slice(a.valeur.as_bytes());
            r.extend_from_slice(&o[*f..]);
            Ok(CalculPose { octets: Some(r), valeur_avant: Some(actuelle), ..Default::default() })
        }
        _ => Err(refus(REFUS_DOUBLE)),
    }
}

/// Une ligne posée par Frogtend, notée dans le fichier des réglages posés.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionPosee {
    pub base: String,
    pub chemin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    pub cle: String,
    pub separateur: String,
    pub encodage: Encodage,
    /// La valeur avant Frogtend (`None` : ligne absente).
    pub valeur_avant: Option<String>,
    pub valeur_posee: String,
    /// Le fichier n'existait pas : créé par Frogtend.
    #[serde(default)]
    pub cree: bool,
    /// La section n'existait pas : ajoutée par Frogtend.
    #[serde(default)]
    pub section_ajoutee: bool,
}

impl ActionPosee {
    fn comme_action(&self) -> ActionIni {
        ActionIni {
            base: self.base.clone(),
            chemin: self.chemin.clone(),
            section: self.section.clone(),
            cle: self.cle.clone(),
            valeur: self.valeur_posee.clone(),
            separateur: self.separateur.clone(),
            encodage: self.encodage,
            creer_si_absent: false,
            boutiques: vec![],
        }
    }
}

/// Calcule le retrait d'une ligne posée : seulement si la valeur actuelle est ENCORE celle posée — alors la valeur
/// d'avant est remise (ou la ligne retirée si elle était absente ; une section ajoutée restée vide part avec son
/// en-tête ; un fichier créé par Frogtend qui ne garde que du vide est retiré). Jamais le fichier entier.
pub fn calculer_retrait(actuel: Option<&[u8]>, p: &ActionPosee) -> IniRetrait {
    let Some(o) = actuel else { return IniRetrait::Disparue };
    if p.encodage.exige_utf8() && !utf8_valide(o) {
        return IniRetrait::Changee;
    }
    let l = crate::mods_outils::lignes(o);
    let plage = match plage_section(o, &l, p.section.as_deref()) {
        Ok(Some(x)) => x,
        Ok(None) => return IniRetrait::Disparue,
        Err(()) => return IniRetrait::Changee,
    };
    let (i, d, f) = match trouver(o, &l, &p.cle, &p.separateur, plage).as_slice() {
        [] => return IniRetrait::Disparue,
        [x] => *x,
        _ => return IniRetrait::Changee,
    };
    if o[d..f] != *p.valeur_posee.as_bytes() {
        return IniRetrait::Changee;
    }
    match &p.valeur_avant {
        Some(v) if v == &p.valeur_posee => IniRetrait::Rien,
        Some(v) => {
            let mut r = Vec::with_capacity(o.len());
            r.extend_from_slice(&o[..d]);
            r.extend_from_slice(v.as_bytes());
            r.extend_from_slice(&o[f..]);
            IniRetrait::Ecrire(r)
        }
        None => {
            let (debut, _, suivante) = l[i];
            let mut r = Vec::with_capacity(o.len());
            r.extend_from_slice(&o[..debut]);
            r.extend_from_slice(&o[suivante..]);
            if let (Some(s), true) = (&p.section, p.section_ajoutee) {
                let l2 = crate::mods_outils::lignes(&r);
                if let Ok(Some((Some(e), debut, fin))) = plage_section(&r, &l2, Some(s)) {
                    if (debut..fin).all(|k| vide(&r, &l2[k])) {
                        let jusqu_a = if fin < l2.len() { l2[fin].0 } else { r.len() };
                        r.drain(l2[e].0..jusqu_a);
                    }
                }
            }
            let l3 = crate::mods_outils::lignes(&r);
            if p.cree && l3.iter().all(|x| vide(&r, x) || entete(&r, x).is_some()) {
                IniRetrait::Supprimer
            } else {
                IniRetrait::Ecrire(r)
            }
        }
    }
}

/// Lit un fichier de réglages, plafonné ; absent : `None`. Jamais un lien, un dossier ni un fichier « en ligne
/// seulement » (OneDrive : le lire le téléchargerait).
pub fn lire_fichier(f: &Path) -> Resultat<Option<Vec<u8>>> {
    match std::fs::symlink_metadata(f) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(refus("Un fichier de réglages de ce jeu ne peut pas être lu : rien n'est changé.")),
        Ok(m) if !m.is_file() => Err(refus("Un fichier de réglages de ce jeu n'est pas un fichier ordinaire (lien ou dossier) : rien n'est changé.")),
        Ok(m) if m.len() > FICHIER_INI_MAX => Err(refus("Un fichier de réglages de ce jeu est démesuré : rien n'est changé.")),
        Ok(m) if crate::nuage_steam::en_ligne_seulement(&m) => {
            Err(refus("Un fichier de réglages de ce jeu est « en ligne seulement » (OneDrive) : Frogtend ne le télécharge pas. Rien n'est changé."))
        }
        Ok(_) => Ok(Some(std::fs::read(f)?)),
    }
}

/// Le refus d'un fichier en lecture seule (souvent voulu par le joueur, pour qu'un jeu ne le réécrive pas).
pub const REFUS_LECTURE_SEULE: &str =
    "Un fichier de réglages de ce jeu est en lecture seule (souvent voulu, pour que le jeu ne le réécrive pas) : Frogtend n'y touche pas et ne retire jamais cet attribut. Rien n'est changé.";

/// Peut-on écrire dans ce fichier (sans rien écrire) : ni lien sous la base, ni lien dur, ni lecture seule, son dossier
/// existant (Frogtend ne crée jamais de dossier).
fn verifier_cible(base: &Path, f: &Path) -> Resultat<()> {
    if crate::garde::lien_entre(base, f) || crate::garde::est_un_lien(f) || crate::mods_vortex::liens(f).is_some_and(|n| n >= 2) {
        return Err(refus("Un fichier de réglages de ce jeu passe par un lien (ou est partagé avec un autre dossier) : rien n'est changé."));
    }
    if std::fs::metadata(f).is_ok_and(|m| m.permissions().readonly()) {
        return Err(refus(REFUS_LECTURE_SEULE));
    }
    if !f.parent().is_some_and(Path::is_dir) {
        return Err(refus("Le dossier de ce réglage n'existe pas encore : lance le jeu une fois, puis réessaie. Rien n'est changé."));
    }
    Ok(())
}

fn empreinte(o: &[u8]) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(o))
}

/// Écrit `o` dans `f` par un provisoire PROPRE à Frogtend (`<nom>.frogtend-<n>.tmp`, créé en `create_new` : jamais un
/// fichier qui existait déjà, jamais effacé s'il n'est pas de cette écriture), puis renommé par-dessus `f`.
fn ecrire_par_provisoire(f: &Path, octets: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let nom = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let dossier = f.parent().ok_or_else(|| std::io::Error::other("sans dossier"))?;
    for n in 0..16 {
        let provisoire = dossier.join(format!("{nom}.frogtend-{n}.tmp"));
        let mut o = match std::fs::OpenOptions::new().write(true).create_new(true).open(&provisoire) {
            Ok(o) => o,
            // Un fichier de ce nom existe déjà (pas le nôtre, ou laissé par une écriture coupée) : jamais touché.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let ecrit = o.write_all(octets).and_then(|_| o.sync_all());
        drop(o);
        // Le provisoire est celui de CETTE écriture (créé juste avant) : lui seul est effacé en cas d'échec.
        if let Err(e) = ecrit.and_then(|_| std::fs::rename(&provisoire, f)) {
            let _ = std::fs::remove_file(&provisoire);
            return Err(e);
        }
        return Ok(());
    }
    Err(std::io::Error::other("aucun nom de provisoire libre"))
}

/// Écrit `o` dans `f` (son nom réel gardé, majuscules comprises), après avoir revérifié la cible JUSTE AVANT (lien,
/// lecture seule, dossier) : entre le calcul et l'écriture, le fichier a pu devenir un lien ou passer en lecture seule.
fn ecrire_fichier(base: &Path, f: &Path, o: &[u8]) -> Resultat<()> {
    let reel = crate::mods_activation::nom_reel(f);
    verifier_cible(base, &reel)?;
    ecrire_par_provisoire(&reel, o).map_err(|_| Erreur::Disque("Un fichier de réglages de ce jeu n'a pas pu être écrit : rien n'est changé.".into()))
}

// --- Le rangement des réglages posés (dans la garde du jeu) ---

/// Un réglage posé par Frogtend (après le oui).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReglagePose {
    pub cle_reglage: String,
    /// Le titre montré au oui : le réglage reste listé (et retirable) même quand Firehouse ne le sert plus ou ne répond
    /// pas.
    #[serde(default)]
    pub titre_fr: String,
    #[serde(default)]
    pub pourquoi_fr: String,
    pub revision: u64,
    /// Le profil qui l'a posé.
    pub auteur: String,
    /// Secondes depuis 1970.
    pub date: String,
    /// `firehouse:<fiche>` ou `firehouse:recherche`.
    pub source: String,
    /// Les bases résolues au moment de la pose (base → dossier) : le retrait est refusé si l'une a changé (redirection de
    /// « Documents » vers OneDrive…).
    #[serde(default)]
    pub bases: BTreeMap<String, String>,
    pub actions: Vec<ActionPosee>,
}

/// Un réglage laissé de côté (décoché) ou remis comme avant, à cette révision : reproposé seulement si Firehouse en sert
/// une révision PLUS HAUTE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefusReglage {
    pub cle_reglage: String,
    pub revision: u64,
    pub date: String,
}

/// Tout le fichier des réglages posés d'un jeu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rangement {
    #[serde(default = "version_actuelle")]
    pub version: u32,
    #[serde(default)]
    pub poses: Vec<ReglagePose>,
    #[serde(default)]
    pub refus: Vec<RefusReglage>,
}

fn version_actuelle() -> u32 {
    1
}

impl Default for Rangement {
    fn default() -> Self {
        Rangement { version: version_actuelle(), poses: vec![], refus: vec![] }
    }
}

/// Ce qui a été lu du fichier des réglages posés.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lecture {
    pub rangement: Rangement,
    /// Le fichier existe mais ne peut pas servir : rien n'est posé ni retiré (il est gardé, jamais écrasé).
    pub abime: bool,
}

/// Le chemin du fichier des réglages posés d'un jeu.
pub fn fichier(garde: &Path) -> PathBuf {
    garde.join(DOSSIER).join(FICHIER)
}

/// Une ligne posée qu'on peut croire : une base connue (le jeu ou `My Games`), notée dans `bases`, un chemin sûr, une
/// ligne sûre, des valeurs d'une ligne. Sinon le fichier entier est ABÎMÉ (un `etat.json` déposé par une archive ne fera
/// jamais écrire ni effacer hors du jeu).
fn action_posee_saine(a: &ActionPosee, bases: &BTreeMap<String, String>) -> bool {
    let base_connue = a.base == crate::mods::RACINE_JEU || a.base == crate::mods::RACINE_MY_GAMES;
    // La valeur d'AVANT est celle que le joueur avait (tabulation, caractère de format… : permis) : seulement d'une ligne
    // et bornée. Toute la sévérité reste sur ce que Frogtend ÉCRIT (base, chemin, section, clé, séparateur, valeur posée).
    let une_ligne = |v: &str| v.len() <= VALEUR_AVANT_MAX && d_une_ligne(v);
    base_connue
        && bases.get(&a.base).is_some_and(|d| !d.is_empty() && Path::new(d).is_absolute())
        && chemin_reglage_sur(&a.base, &a.chemin)
        && ligne_sure(a.section.as_deref(), &a.cle, &a.separateur, &a.valeur_posee, a.encodage)
        && a.valeur_avant.as_deref().is_none_or(une_ligne)
        // Une ligne ajoutée dans une section ajoutée a forcément une section.
        && (!a.section_ajoutee || a.section.is_some())
}

/// La valeur d'avant la plus longue qu'on range (une ligne plus longue : le réglage n'est pas posé).
const VALEUR_AVANT_MAX: usize = 4096;

/// Un texte d'une seule ligne (ni `\r`, ni `\n`, ni `\0`).
fn d_une_ligne(t: &str) -> bool {
    !t.contains(['\r', '\n', '\0'])
}

/// Un réglage posé qu'on peut croire (sa clé, son titre, chacune de ses lignes, au plus [`ACTIONS_MAX`] lignes).
fn pose_saine(p: &ReglagePose) -> bool {
    let texte = |t: &str, max: usize| t.chars().count() <= max && !t.chars().any(|c| c.is_control() || caractere_de_format(c));
    // Le titre et le pourquoi viennent de Firehouse (`texte_servi`) : seulement montrés, jamais écrits dans le jeu.
    let montre = |t: &str, max: usize| t.chars().count() <= max && d_une_ligne(t);
    cle_reglage_sure(&p.cle_reglage)
        && montre(&p.titre_fr, ol::TITRE_MAX)
        && montre(&p.pourquoi_fr, ol::POURQUOI_MAX)
        && texte(&p.auteur, 64)
        && texte(&p.source, 64)
        && texte(&p.date, 32)
        && !p.actions.is_empty()
        && p.actions.len() <= ACTIONS_MAX
        && p.bases.keys().all(|b| b == crate::mods::RACINE_JEU || b == crate::mods::RACINE_MY_GAMES)
        && p.actions.iter().all(|a| action_posee_saine(a, &p.bases))
}

/// Le rangement lu peut-il servir ? Chaque réglage posé revérifié ([`pose_saine`]), aucune clé de réglage en double.
fn rangement_sain(r: &Rangement) -> bool {
    let mut cles: Vec<&str> = r.poses.iter().map(|p| p.cle_reglage.as_str()).collect();
    cles.sort_unstable();
    let n = cles.len();
    cles.dedup();
    cles.len() == n && r.poses.iter().all(pose_saine) && r.refus.iter().all(|x| cle_reglage_sure(&x.cle_reglage))
}

/// Lit les réglages posés d'un jeu (absent : aucun ; illisible, ou une ligne qu'on ne peut pas croire : `abime`).
pub fn lire(garde: &Path) -> Lecture {
    let d = garde.join(DOSSIER);
    let f = fichier(garde);
    match std::fs::symlink_metadata(&f) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !crate::garde::est_un_lien(&d) => return Lecture::default(),
        Err(_) => return Lecture { abime: true, ..Default::default() },
        Ok(m) if !m.is_file() || m.len() > 4 * 1024 * 1024 => return Lecture { abime: true, ..Default::default() },
        Ok(_) => {}
    }
    if crate::garde::est_un_lien(&d) {
        return Lecture { abime: true, ..Default::default() };
    }
    match std::fs::read(&f).ok().and_then(|o| serde_json::from_slice::<Rangement>(&o).ok()).filter(rangement_sain) {
        Some(rangement) => Lecture { rangement, abime: false },
        None => Lecture { abime: true, ..Default::default() },
    }
}

/// Une clé tenue par un réglage posé (pour le contrôle croisé avec les mods) : base, chemin, section, clé, valeur posée.
pub type CleTenue = (String, String, Option<String>, String, String);

/// Les clés tenues par les réglages posés de ce jeu ; `Err(())` : le fichier des réglages posés est abîmé (on ne sait
/// pas lesquelles : un mod qui écrit dans un fichier de réglages est alors refusé).
pub fn cles_tenues(garde: &Path) -> Result<Vec<CleTenue>, ()> {
    let lu = lire(garde);
    if lu.abime {
        return Err(());
    }
    Ok(lu.rangement.poses.iter().flat_map(|p| p.actions.iter().map(|a| (a.base.clone(), a.chemin.clone(), a.section.clone(), a.cle.clone(), a.valeur_posee.clone()))).collect())
}

/// La même clé (même base, même fichier sans la casse, même section, même clé sans la casse) ?
pub fn meme_cle(base_a: &str, chemin_a: &str, section_a: Option<&str>, cle_a: &str, base_b: &str, chemin_b: &str, section_b: Option<&str>, cle_b: &str) -> bool {
    base_a == base_b && chemin_a.eq_ignore_ascii_case(chemin_b) && crate::mods_outils::meme_section(section_a, section_b) && cle_a.eq_ignore_ascii_case(cle_b)
}

/// Un seul écrivain à la fois.
static ECRITURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Le dossier `sous` de la garde (créé au besoin), refusé s'il passe par un lien — vérifié AVANT de le créer et après.
fn dossier_de_garde(garde: &Path, sous: &Path) -> Resultat<PathBuf> {
    let d = garde.join(sous);
    let lien = || crate::garde::est_un_lien(garde) || crate::garde::lien_entre(garde, &d);
    if lien() {
        return Err(refus("Le dossier de Frogtend pour ce jeu passe par un lien : rien n'est changé."));
    }
    std::fs::create_dir_all(&d)?;
    if lien() {
        return Err(refus("Le dossier de Frogtend pour ce jeu passe par un lien : rien n'est changé."));
    }
    Ok(d)
}

fn ecrire_rangement(garde: &Path, r: &Rangement) -> Resultat<()> {
    let d = dossier_de_garde(garde, Path::new(DOSSIER))?;
    let texte = serde_json::to_vec_pretty(r).map_err(|_| Erreur::Disque("Les réglages posés n'ont pas pu être notés.".into()))?;
    ecrire_par_provisoire(&d.join(FICHIER), &texte).map_err(|_| Erreur::Disque("Les réglages posés n'ont pas pu être notés : rien n'est changé.".into()))
}

/// Note un « non » à cette révision (un « non » déjà là garde la plus haute des deux).
fn noter_refus(r: &mut Rangement, cle: &str, revision: u64, date: &str) {
    if let Some(x) = r.refus.iter_mut().find(|x| x.cle_reglage == cle) {
        x.revision = x.revision.max(revision);
        x.date = date.into();
        return;
    }
    r.refus.push(RefusReglage { cle_reglage: cle.into(), revision, date: date.into() });
}

/// Garde une copie de sécurité d'un fichier avant de le modifier (`<garde>/reglages-conseilles/copies/`, jamais
/// effacée), avec l'extension du fichier d'origine (`.ini`, `.cfg`).
fn copie_de_securite(garde: &Path, quand: &str, n: usize, origine: &Path, o: &[u8]) -> Resultat<()> {
    let d = dossier_de_garde(garde, &Path::new(DOSSIER).join("copies"))?;
    let ext = origine.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).filter(|x| x == "ini" || x == "cfg").unwrap_or_else(|| "ini".into());
    let mut k = 0;
    loop {
        let f = d.join(format!("{quand}-{n}-{k}.{ext}"));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&f) {
            Ok(mut x) => {
                use std::io::Write;
                x.write_all(o)?;
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && k < 100 => k += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

// --- Les états, pour l'interface ---

/// L'état d'un réglage pour ce jeu, sur ce PC. Les noms envoyés sont ceux du type `EtatReglage` de l'interface
/// (`src/lib/api.ts`, test croisé).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatReglage {
    /// À proposer dans l'accord.
    AProposer,
    /// Posé par Frogtend, toujours en place.
    Posee,
    /// Laissé de côté (ou remis comme avant) à cette révision : proposé décoché.
    Refusee,
    /// Aucune action pour cette copie (boutique, émulateur, pas installé) : `motif`.
    PasPourTaCopie,
    /// Hors des bornes de version (ou version inconnue) : `motif`.
    PasPourTaVersion,
    /// Le dossier du fichier n'existe pas encore : « lance le jeu une fois ».
    DossierAbsent,
    /// Le fichier a déjà ces valeurs (sans Frogtend).
    DejaAinsi,
    /// Posé par Frogtend, mais une valeur a été changée depuis : le retrait n'y touchera pas.
    ChangeDepuis,
    /// Un réglage mixte (ini + argument de lancement) : pas encore géré.
    PasEncoreGere,
    /// Ne peut pas être appliqué ici (fichier en lecture seule ou illisible, valeur actuelle illisible, section ou ligne
    /// en double, un mod ou un autre réglage qui règle autrement la même ligne…) : `motif`. Jamais coché, jamais posé.
    Impossible,
}

impl EtatReglage {
    /// Tous les états (le test croisé avec l'interface les parcourt ; un état ajouté sans être nommé ici ne compile pas,
    /// voir [`EtatReglage::nom`]).
    pub const TOUS: [EtatReglage; 10] = [
        EtatReglage::AProposer,
        EtatReglage::Posee,
        EtatReglage::Refusee,
        EtatReglage::PasPourTaCopie,
        EtatReglage::PasPourTaVersion,
        EtatReglage::DossierAbsent,
        EtatReglage::DejaAinsi,
        EtatReglage::ChangeDepuis,
        EtatReglage::PasEncoreGere,
        EtatReglage::Impossible,
    ];

    /// Le nom envoyé à l'interface (match exhaustif : un état ajouté doit être nommé ici, et dans `api.ts`).
    pub fn nom(self) -> &'static str {
        match self {
            EtatReglage::AProposer => "a_proposer",
            EtatReglage::Posee => "posee",
            EtatReglage::Refusee => "refusee",
            EtatReglage::PasPourTaCopie => "pas_pour_ta_copie",
            EtatReglage::PasPourTaVersion => "pas_pour_ta_version",
            EtatReglage::DossierAbsent => "dossier_absent",
            EtatReglage::DejaAinsi => "deja_ainsi",
            EtatReglage::ChangeDepuis => "change_depuis",
            EtatReglage::PasEncoreGere => "pas_encore_gere",
            EtatReglage::Impossible => "impossible",
        }
    }
}

/// Une ligne d'un réglage, telle que le détail de l'accord la montre (jamais un chemin `C:\`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DetailLigne {
    /// Le nom du fichier (« Skyrim.ini »).
    pub fichier: String,
    /// Où il est, en mots (« Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC »).
    pub lieu: String,
    pub section: Option<String>,
    pub cle: String,
    pub valeur: String,
    /// La valeur aujourd'hui (`None` : ligne absente, ou fichier absent).
    pub actuelle: Option<String>,
    pub fichier_present: bool,
    pub dossier_present: bool,
    /// Dans `Documents\My Games` : vaut pour tout ce compte Windows.
    pub documents: bool,
    /// Le fichier ne peut pas être changé (lecture seule, illisible…) : pourquoi.
    pub probleme: Option<String>,
}

/// Un réglage tel que l'interface le montre.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PropositionReglage {
    pub cle_reglage: String,
    pub titre_fr: String,
    pub pourquoi_fr: String,
    pub effets_fr: Vec<String>,
    pub conseille: bool,
    pub verifie_sur: Option<String>,
    pub source_nom: Option<String>,
    pub revision: u64,
    pub etat: EtatReglage,
    pub motif: Option<String>,
    /// Les lignes pour CETTE copie (vides si aucune ne vaut pour elle).
    pub lignes: Vec<DetailLigne>,
    /// Posé : la date (secondes depuis 1970).
    pub posee_le: Option<String>,
    /// Posé : le prénom de qui l'a posé (`None` : un profil qui n'est plus sur ce PC).
    pub auteur: Option<String>,
    /// Posé par le profil ouvert.
    pub de_moi: bool,
    /// Posé, mais Firehouse ne le sert pas (plus conseillé, ou Firehouse injoignable) : listé depuis le rangement, pour
    /// pouvoir toujours le remettre comme avant.
    pub plus_servi: bool,
    /// Posé, et Firehouse en sert une révision PLUS HAUTE : « remets-le comme avant puis réapplique-le ».
    pub mise_a_jour: bool,
}

/// Ce qu'une pose ou un retrait a fait.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Bilan {
    pub posees: usize,
    pub refusees: usize,
    pub ecartees: usize,
    /// Retrait : lignes remises comme avant.
    pub remises: usize,
    /// Retrait : lignes laissées (changées depuis, ou disparues) : rien n'y a été touché.
    pub laissees: usize,
    /// Pose : réglages cochés que Firehouse a changés entre l'accord et la pose (autre révision) : écartés, à relire.
    pub changees: usize,
    /// Pose : réglages cochés qui n'ont pas pu être appliqués (fichier devenu illisible, en lecture seule…) : écartés,
    /// les autres posés quand même.
    pub impossibles: usize,
    /// Retrait : lignes laissées parce qu'un mod installé en a besoin (même ligne, même valeur).
    pub gardees_mod: usize,
}

/// Les réglages conseillés d'un jeu pour l'interface.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Reglages {
    pub propositions: Vec<PropositionReglage>,
    /// La phrase anti-triche à dire dans l'accord (`None` : rien de connu).
    pub anti_triche: Option<String>,
    /// Le fichier des réglages posés de ce jeu est abîmé : rien n'est posé ni retiré.
    pub abime: bool,
    /// Après une pose ou un retrait : ce qui a été fait.
    pub bilan: Option<Bilan>,
    /// Firehouse n'a pas répondu (hors ligne, panne) : seuls les réglages POSÉS sont listés (depuis le rangement).
    pub injoignable: bool,
    /// Firehouse a refusé le jeton de ce profil (401) : seuls les réglages posés sont listés.
    pub jeton_refuse: bool,
    /// Pas de liste de Firehouse pour une autre raison qu'une panne du réseau (jeu inconnu de Firehouse pour ce profil,
    /// erreur sur ce PC) : pourquoi.
    pub motif_injoignable: Option<String>,
}

/// Le motif (pas pour ta copie) d'un jeu qui n'est pas installé.
pub const MOTIF_PAS_INSTALLE: &str = "Installe d'abord le jeu : ses réglages conseillés serviront ensuite.";

/// La copie de ce jeu peut-elle recevoir des réglages ? `Ok(clé de boutique)` (`None` : copie Firehouse) ; sinon
/// pourquoi : une PHRASE (finie par un point : pas installé, émulateur) ou le NOM d'une boutique (« Amazon »). Les mêmes
/// copies que les mods PC (Steam, GOG, Epic, Firehouse) : leurs réglages posés sont rangés dans la garde des mods du jeu.
pub fn copie_du_jeu(j: &JeuPc) -> Result<Option<String>, String> {
    let Some(i) = &j.installation else { return Err(MOTIF_PAS_INSTALLE.into()) };
    if i.fichier_du_jeu.is_some() || j.plateforme != "Windows" {
        return Err("Ce jeu se lance par un émulateur : les réglages conseillés ne valent que pour les jeux PC.".into());
    }
    match &i.boutique {
        None => Ok(None),
        Some(b) if matches!(b.source.as_str(), "steam" | "gog" | "epic") => Ok(Some(b.source.clone())),
        Some(b) => Err(crate::boutiques_pc::nom_boutique(&b.source).to_string()),
    }
}

/// Le lieu d'un fichier, en mots (jamais un chemin `C:\`).
fn lieu(base: &str, chemin: &str) -> String {
    let mut l: Vec<&str> = chemin.split('/').collect();
    l.pop();
    let tete = if base == crate::mods::RACINE_MY_GAMES { "Mes documents ▸ My Games" } else { "dossier du jeu" };
    std::iter::once(tete).chain(l).collect::<Vec<_>>().join(" ▸ ")
}

/// Un motif montré AVANT tout geste : sans la fin « Rien n'est changé » des refus (rien n'a encore été tenté).
fn avant_tout_geste(m: &str) -> String {
    let m = m.trim();
    for fin in [" Rien n'est changé.", " : rien n'est changé.", " Rien n'est installé."] {
        if let Some(debut) = m.strip_suffix(fin) {
            let debut = debut.trim_end();
            return if debut.ends_with(['.', '!', '?', ')']) { debut.to_string() } else { format!("{debut}.") };
        }
    }
    m.to_string()
}

/// Le dossier « Documents » introuvable, ou passant par un lien (redirection, jonction).
const MOTIF_DOCUMENTS: &str = "Le dossier « Mes documents » est introuvable ou passe par un lien (jonction) : Frogtend n'y touche pas.";
const MOTIF_DOSSIER_JEU: &str = "Le dossier du jeu est introuvable : Frogtend n'y touche pas.";
const MOTIF_DOSSIER_LIEN: &str = "Le dossier de ce fichier de réglages passe par un lien (jonction) : Frogtend n'y touche pas.";

/// Ce qu'on voit d'une action sur le disque, sans rien écrire. `probleme` : pourquoi la ligne ne peut pas être changée
/// (en mots, sans « Rien n'est changé ») ; dossier absent SANS problème : « lance le jeu une fois ».
fn sonder(racines: Option<&Racines>, a: &ActionIni) -> DetailLigne {
    let fichier = a.chemin.rsplit('/').next().unwrap_or(&a.chemin).to_string();
    let documents = a.base == crate::mods::RACINE_MY_GAMES;
    let mut d = DetailLigne {
        fichier,
        lieu: lieu(&a.base, &a.chemin),
        section: a.section.clone(),
        cle: a.cle.clone(),
        valeur: a.valeur.clone(),
        actuelle: None,
        fichier_present: false,
        dossier_present: false,
        documents,
        probleme: None,
    };
    let Some(b) = racines.and_then(|r| r.base_sure(&a.base).ok()) else {
        d.probleme = Some(if documents { MOTIF_DOCUMENTS } else { MOTIF_DOSSIER_JEU }.into());
        return d;
    };
    let f = b.join(&a.chemin);
    let parent = f.parent().unwrap_or(b);
    if parent.is_dir() && crate::garde::lien_entre(b, parent) {
        d.probleme = Some(MOTIF_DOSSIER_LIEN.into());
        return d;
    }
    d.dossier_present = parent.is_dir();
    if !d.dossier_present {
        return d;
    }
    let message = |e: Erreur| avant_tout_geste(&match e {
        Erreur::Refus(m) => m,
        _ => REFUS_ILLISIBLE.into(),
    });
    match lire_fichier(&f) {
        Ok(o) => {
            d.fichier_present = o.is_some();
            match valeur_actuelle(o.as_deref(), a) {
                Ok(v) => d.actuelle = v,
                Err(e) => d.probleme = Some(message(e)),
            }
        }
        Err(e) => d.probleme = Some(message(e)),
    }
    if d.probleme.is_none() && d.fichier_present {
        if let Err(e) = verifier_cible(b, &f) {
            d.probleme = Some(message(e));
        }
    }
    d
}

/// La valeur posée d'une ligne est-elle toujours en place ?
fn encore_en_place(d: &DetailLigne, p: &ActionPosee) -> bool {
    d.actuelle.as_deref() == Some(p.valeur_posee.as_str())
}

/// Les clés écrites par les mods installés de ce jeu (base, chemin, section, clé, valeur posée), lues de leurs
/// manifestes : le contrôle croisé avec les réglages (ni pose qui contredit un mod, ni retrait qui casse un mod).
pub fn cles_des_mods(garde: &Path) -> Vec<CleTenue> {
    crate::mods::installes_dans(garde)
        .iter()
        .flat_map(|m| m.ini.iter().map(|x| (x.racine.clone(), x.chemin.clone(), x.section.clone(), x.cle.clone(), x.valeur_posee.clone())))
        .collect()
}

/// Une clé de `tenues` est-elle la même ligne que `a`, avec une AUTRE valeur ?
fn contredit(tenues: &[CleTenue], a: &ActionIni) -> bool {
    tenues.iter().any(|(b, c, s, k, v)| meme_cle(b, c, s.as_deref(), k, &a.base, &a.chemin, a.section.as_deref(), &a.cle) && *v != a.valeur)
}

/// Ce qu'il faut pour calculer les états d'un jeu.
pub struct Contexte<'a> {
    pub copie: Result<Option<String>, String>,
    pub version: Option<&'a str>,
    pub racines: Option<&'a Racines>,
    pub moi: &'a str,
    pub noms: &'a dyn Fn(&str) -> Option<String>,
    /// Les clés écrites par les mods installés du jeu ([`cles_des_mods`]).
    pub mods: &'a [CleTenue],
}

const MOTIF_CONFLIT_MOD: &str = "Un mod installé règle autrement la même ligne : les deux ne peuvent pas aller ensemble.";
const MOTIF_CONFLIT_REGLAGE: &str = "Un autre réglage conseillé règle autrement la même ligne : un seul des deux peut être appliqué.";

/// Un réglage posé, listé depuis le rangement (servi ou non) : son état sur le disque.
fn proposition_posee(x: &ReglagePose, c: &Contexte<'_>) -> PropositionReglage {
    let lignes: Vec<DetailLigne> = x.actions.iter().map(|a| sonder(c.racines, &a.comme_action())).collect();
    let en_place = x.actions.iter().zip(&lignes).all(|(a, d)| encore_en_place(d, a));
    PropositionReglage {
        cle_reglage: x.cle_reglage.clone(),
        titre_fr: if x.titre_fr.is_empty() { "Réglage appliqué par Frogtend".into() } else { x.titre_fr.clone() },
        pourquoi_fr: x.pourquoi_fr.clone(),
        effets_fr: vec![],
        conseille: false,
        verifie_sur: None,
        source_nom: None,
        revision: x.revision,
        etat: if en_place { EtatReglage::Posee } else { EtatReglage::ChangeDepuis },
        motif: None,
        lignes,
        posee_le: Some(x.date.clone()),
        auteur: (c.noms)(&x.auteur),
        de_moi: x.auteur == c.moi,
        plus_servi: true,
        mise_a_jour: false,
    }
}

/// L'état de chaque réglage pour CE jeu, sur ce PC (rien n'est écrit, aucun dossier n'est créé) : les réglages SERVIS,
/// puis les réglages POSÉS que Firehouse ne sert pas (plus conseillés, ou Firehouse injoignable) — un réglage posé est
/// TOUJOURS listé, et donc toujours retirable. Un réglage qui ne peut pas être appliqué ici reçoit un état non
/// proposable (jamais coché) : un seul réglage à problème ne fait jamais échouer les autres.
pub fn propositions(servis: &[ReglageServi], lu: &Lecture, c: &Contexte<'_>) -> Vec<PropositionReglage> {
    let copie = c.copie.as_ref().ok().cloned().flatten();
    // Les lignes déjà tenues par un réglage posé (pour le conflit entre deux réglages).
    let tenues_poses: Vec<(String, CleTenue)> = lu
        .rangement
        .poses
        .iter()
        .flat_map(|p| p.actions.iter().map(|a| (p.cle_reglage.clone(), (a.base.clone(), a.chemin.clone(), a.section.clone(), a.cle.clone(), a.valeur_posee.clone()))))
        .collect();
    // Les lignes des réglages proposables déjà vus (le premier servi l'emporte).
    let mut tenues_proposees: Vec<CleTenue> = Vec::new();
    let mut r: Vec<PropositionReglage> = servis
        .iter()
        .map(|s| {
            if let Some(x) = lu.rangement.poses.iter().find(|x| x.cle_reglage == s.cle_reglage) {
                let mut p = proposition_posee(x, c);
                p.titre_fr = s.titre_fr.clone();
                p.pourquoi_fr = s.pourquoi_fr.clone();
                p.effets_fr = s.effets_fr.clone();
                p.conseille = s.conseille;
                p.verifie_sur = s.verifie_sur.clone();
                p.source_nom = s.source_nom.clone();
                p.plus_servi = false;
                p.mise_a_jour = s.revision > x.revision;
                return p;
            }
            let mut p = PropositionReglage {
                cle_reglage: s.cle_reglage.clone(),
                titre_fr: s.titre_fr.clone(),
                pourquoi_fr: s.pourquoi_fr.clone(),
                effets_fr: s.effets_fr.clone(),
                conseille: s.conseille,
                verifie_sur: s.verifie_sur.clone(),
                source_nom: s.source_nom.clone(),
                revision: s.revision,
                etat: EtatReglage::AProposer,
                motif: None,
                lignes: vec![],
                posee_le: None,
                auteur: None,
                de_moi: false,
                plus_servi: false,
                mise_a_jour: false,
            };
            if s.mixte() {
                p.etat = EtatReglage::PasEncoreGere;
                return p;
            }
            if let Err(m) = &c.copie {
                p.etat = EtatReglage::PasPourTaCopie;
                p.motif = Some(m.clone());
                return p;
            }
            let actions = actions_de_la_copie(s, copie.as_deref());
            if actions.is_empty() {
                p.etat = EtatReglage::PasPourTaCopie;
                p.motif = Some(ol::nom_copie(copie.as_deref()));
                return p;
            }
            if !ol::dans_les_bornes(c.version, s.version_jeu_min.as_deref(), s.version_jeu_max.as_deref()) {
                p.etat = EtatReglage::PasPourTaVersion;
                p.motif = Some(c.version.filter(|v| !v.trim().is_empty()).unwrap_or("inconnue").to_string());
                return p;
            }
            p.lignes = actions.iter().map(|a| sonder(c.racines, a)).collect();
            // Un problème (lecture seule, illisible, en double, dossier introuvable…) : jamais proposable.
            if let Some(m) = p.lignes.iter().find_map(|d| d.probleme.clone()) {
                p.etat = EtatReglage::Impossible;
                p.motif = Some(m);
                return p;
            }
            // Le dossier n'existe pas encore, ou le fichier est absent et ne peut pas être créé (`si_absent: refuser`) :
            // « lance le jeu une fois ».
            if p.lignes.iter().zip(&actions).any(|(d, a)| !d.dossier_present || (!d.fichier_present && !a.creer_si_absent)) {
                p.etat = EtatReglage::DossierAbsent;
                return p;
            }
            if p.lignes.iter().all(|d| d.actuelle.as_deref() == Some(d.valeur.as_str())) {
                p.etat = EtatReglage::DejaAinsi;
                return p;
            }
            if actions.iter().any(|a| contredit(c.mods, a)) {
                p.etat = EtatReglage::Impossible;
                p.motif = Some(MOTIF_CONFLIT_MOD.into());
                return p;
            }
            let autre_pose = actions.iter().any(|a| {
                tenues_poses.iter().any(|(k, (b, ch, se, cl, v))| *k != s.cle_reglage && meme_cle(b, ch, se.as_deref(), cl, &a.base, &a.chemin, a.section.as_deref(), &a.cle) && *v != a.valeur)
            });
            if autre_pose || actions.iter().any(|a| contredit(&tenues_proposees, a)) {
                p.etat = EtatReglage::Impossible;
                p.motif = Some(MOTIF_CONFLIT_REGLAGE.into());
                return p;
            }
            tenues_proposees.extend(actions.iter().map(|a| (a.base.clone(), a.chemin.clone(), a.section.clone(), a.cle.clone(), a.valeur.clone())));
            if lu.rangement.refus.iter().any(|x| x.cle_reglage == s.cle_reglage && s.revision <= x.revision) {
                p.etat = EtatReglage::Refusee;
            }
            p
        })
        .collect();
    // Les réglages posés que Firehouse ne sert pas : toujours listés (et retirables).
    for x in lu.rangement.poses.iter().filter(|x| !servis.iter().any(|s| s.cle_reglage == x.cle_reglage)) {
        r.push(proposition_posee(x, c));
    }
    r
}

// --- La pose et le retrait (après le oui) ---

/// Ce que l'accord a dit : les réglages MONTRÉS avec une case, chacun avec la révision montrée (le oui porte sur ce
/// contenu-là), et les cochés.
#[derive(Debug, Clone, Copy)]
pub struct DemandePose<'a> {
    pub source: &'a str,
    pub proposees: &'a [(String, u64)],
    pub choisies: &'a [String],
    pub auteur: &'a str,
    pub date: &'a str,
}

impl DemandePose<'_> {
    /// Une demande qui peut venir d'un accord : bornée, sans doublon, chaque coché montré.
    pub fn plausible(&self) -> bool {
        let mut cles: Vec<&str> = self.proposees.iter().map(|(c, _)| c.as_str()).collect();
        cles.sort_unstable();
        cles.dedup();
        self.proposees.len() <= PROPOSEES_MAX
            && cles.len() == self.proposees.len()
            && self.proposees.iter().all(|(c, _)| cle_reglage_sure(c))
            && self.choisies.len() <= self.proposees.len()
            && self.choisies.iter().all(|c| self.proposees.iter().any(|(k, _)| k == c))
    }

    fn revision_montree(&self, cle: &str) -> Option<u64> {
        self.proposees.iter().find(|(k, _)| k == cle).map(|(_, r)| *r)
    }
}

/// Un fichier à écrire pendant une pose : sa base, son chemin, ses octets d'avant (et leur empreinte), ses octets
/// nouveaux.
#[derive(Clone)]
struct FichierPose {
    base: PathBuf,
    f: PathBuf,
    avant: Option<Vec<u8>>,
    sha_avant: Option<String>,
    apres: Option<Vec<u8>>,
}

/// Remet un fichier écrit par cette opération s'il porte encore ce qu'elle y a écrit (jamais autre chose).
fn defaire(x: &FichierPose) {
    let Some(apres) = &x.apres else { return };
    if lire_fichier(&x.f).ok().flatten().as_deref() != Some(apres.as_slice()) {
        return;
    }
    match &x.avant {
        Some(o) => {
            let _ = ecrire_fichier(&x.base, &x.f, o);
        }
        None => {
            let _ = std::fs::remove_file(crate::mods_activation::nom_reel(&x.f));
        }
    }
}

/// Calcule (sans rien écrire) la pose d'UN réglage sur les fichiers déjà préparés ; un refus n'engage que lui.
fn preparer_un(s: &ReglageServi, copie: Option<&str>, racines: &Racines, mods: &[CleTenue], deja: &[ReglagePose], fichiers: &mut Vec<FichierPose>, pose: &mut ReglagePose) -> Resultat<()> {
    for a in actions_de_la_copie(s, copie) {
        // Contrôle croisé : une clé tenue par un mod, ou par un autre réglage de cette pose, avec une autre valeur.
        let tenues_ici: Vec<CleTenue> = deja.iter().chain(std::iter::once(&*pose)).flat_map(|x| x.actions.iter().map(|y| (y.base.clone(), y.chemin.clone(), y.section.clone(), y.cle.clone(), y.valeur_posee.clone()))).collect();
        if contredit(mods, a) || contredit(&tenues_ici, a) {
            return Err(refus(MOTIF_CONFLIT_MOD));
        }
        let base = racines.base_sure(&a.base).map_err(|_| refus(if a.base == crate::mods::RACINE_MY_GAMES { MOTIF_DOCUMENTS } else { MOTIF_DOSSIER_JEU }))?;
        pose.bases.insert(a.base.clone(), base.to_string_lossy().to_string());
        let f = base.join(&a.chemin);
        verifier_cible(base, &f)?;
        let k = match fichiers.iter().position(|x| crate::garde::meme(&x.f, &f) || x.f == f) {
            Some(k) => k,
            None => {
                let avant = lire_fichier(&f)?;
                let sha_avant = avant.as_deref().map(empreinte);
                fichiers.push(FichierPose { base: base.to_path_buf(), f: f.clone(), apres: avant.clone(), avant, sha_avant });
                fichiers.len() - 1
            }
        };
        let calc = calculer_pose(fichiers[k].apres.as_deref(), a)?;
        // Le fichier créé (ou la section ajoutée) par cette pose : toutes ses lignes de cette pose le notent.
        let cree = calc.cree || fichiers[k].avant.is_none();
        let section_ajoutee = calc.section_ajoutee
            || deja.iter().chain(std::iter::once(&*pose)).flat_map(|x| x.actions.iter()).any(|x| {
                x.section_ajoutee && x.base == a.base && x.chemin.eq_ignore_ascii_case(&a.chemin) && crate::mods_outils::meme_section(x.section.as_deref(), a.section.as_deref())
            });
        if let Some(o) = calc.octets {
            fichiers[k].apres = Some(o);
        }
        pose.actions.push(ActionPosee {
            base: a.base.clone(),
            chemin: a.chemin.clone(),
            section: a.section.clone(),
            cle: a.cle.clone(),
            separateur: a.separateur.clone(),
            encodage: a.encodage,
            valeur_avant: calc.valeur_avant,
            valeur_posee: a.valeur.clone(),
            cree,
            section_ajoutee,
        });
    }
    Ok(())
}

/// Pose, APRÈS le oui, les réglages cochés (`choisies`) parmi ceux montrés avec une case (`proposees`, avec la révision
/// montrée) ; tout est recalculé d'après `servis` et les états (`p`, calculés par [`propositions`] à l'instant) : seul un
/// réglage `a_proposer` ou `refusee`, montré, À LA MÊME RÉVISION, est touché (une autre révision : écarté, compté dans
/// `changees`) ; coché, il est posé ; décoché, noté refusé à sa révision. Un réglage qui ne peut pas être posé (fichier
/// devenu illisible, conflit…) est écarté seul (`impossibles`), les autres posés. Les fichiers sont écrits seulement
/// s'ils n'ont pas changé depuis leur lecture, une copie de sécurité gardée avant ; un échec d'écriture défait ce qui a
/// été écrit. Rien n'est écrit (ni fichier, ni rangement) si rien n'est posé ni laissé de côté.
pub fn poser(garde: &Path, racines: &Racines, servis: &[ReglageServi], p: &[PropositionReglage], copie: Option<&str>, d: &DemandePose<'_>) -> Resultat<Bilan> {
    if !d.plausible() {
        return Err(Erreur::Refus(MOTIF_POSE_DOUTEUSE.into()));
    }
    let _verrou = ECRITURE.lock().unwrap_or_else(|e| e.into_inner());
    let lu = lire(garde);
    if lu.abime {
        return Err(refus(REFUS_RANGEMENT_ABIME));
    }
    let proposable = |s: &ReglageServi| p.iter().any(|x| x.cle_reglage == s.cle_reglage && matches!(x.etat, EtatReglage::AProposer | EtatReglage::Refusee));
    let mut b = Bilan::default();
    let mut touchables: Vec<&ReglageServi> = Vec::new();
    for s in servis.iter().filter(|s| proposable(s)) {
        match d.revision_montree(&s.cle_reglage) {
            None => {}
            Some(r) if r == s.revision => touchables.push(s),
            // Firehouse l'a changé depuis l'accord : ni posé ni noté refusé (la personne ne l'a pas vu).
            Some(_) => b.changees += usize::from(d.choisies.contains(&s.cle_reglage)),
        }
    }
    b.ecartees = d.choisies.iter().filter(|c| !touchables.iter().any(|s| &&s.cle_reglage == c)).count() - b.changees;
    if touchables.is_empty() {
        return Ok(b);
    }
    let mut r = lu.rangement.clone();
    let mods = cles_des_mods(garde);
    let mut fichiers: Vec<FichierPose> = Vec::new();
    let mut nouvelles: Vec<ReglagePose> = Vec::new();
    for s in &touchables {
        if !d.choisies.contains(&s.cle_reglage) {
            noter_refus(&mut r, &s.cle_reglage, s.revision, d.date);
            b.refusees += 1;
            continue;
        }
        let mut pose = ReglagePose {
            cle_reglage: s.cle_reglage.clone(),
            titre_fr: s.titre_fr.clone(),
            pourquoi_fr: s.pourquoi_fr.clone(),
            revision: s.revision,
            auteur: d.auteur.into(),
            date: d.date.into(),
            source: d.source.into(),
            bases: BTreeMap::new(),
            actions: vec![],
        };
        // Un réglage à problème n'engage que lui : les fichiers reviennent à ce qu'ils étaient avant lui.
        let instantane = fichiers.clone();
        // Invariant : ce qui est rangé passe la MÊME vérification que la relecture (`pose_saine`) — jamais un rangement
        // qu'on déclarerait soi-même abîmé ensuite (le réglage ne serait plus retirable).
        if preparer_un(s, copie, racines, &mods, &nouvelles, &mut fichiers, &mut pose).is_err() || !pose_saine(&pose) {
            fichiers = instantane;
            b.impossibles += 1;
            continue;
        }
        r.refus.retain(|x| x.cle_reglage != s.cle_reglage);
        nouvelles.push(pose);
        b.posees += 1;
    }
    if b.posees == 0 && b.refusees == 0 {
        return Ok(b);
    }
    r.poses.retain(|x| !nouvelles.iter().any(|y| y.cle_reglage == x.cle_reglage));
    r.poses.extend(nouvelles);
    // Le rangement entier relu comme il le sera : sinon rien n'est écrit (jamais un fichier du jeu sans sa trace).
    if !rangement_sain(&r) {
        return Err(refus("Les réglages appliqués n'ont pas pu être notés correctement : rien n'est changé."));
    }
    let ecrits = ecrire_les_fichiers(garde, &fichiers, d.date)?;
    if let Err(e) = ecrire_rangement(garde, &r) {
        for k in ecrits.iter().rev() {
            defaire(&fichiers[*k]);
        }
        return Err(e);
    }
    Ok(b)
}

/// Écrit les fichiers d'une pose : chacun seulement s'il n'a pas changé depuis sa lecture (empreinte), une copie de
/// sécurité gardée avant. Au premier échec, ce qui a déjà été écrit est DÉFAIT (seulement s'il porte encore ce que la
/// pose y a mis). Rend les fichiers écrits.
fn ecrire_les_fichiers(garde: &Path, fichiers: &[FichierPose], date: &str) -> Resultat<Vec<usize>> {
    let mut ecrits: Vec<usize> = Vec::new();
    let echec = |e: Erreur, ecrits: &[usize]| {
        for k in ecrits.iter().rev() {
            defaire(&fichiers[*k]);
        }
        e
    };
    for (n, x) in fichiers.iter().enumerate() {
        if x.apres == x.avant {
            continue;
        }
        let actuel = lire_fichier(&x.f).map_err(|e| echec(e, &ecrits))?;
        if actuel.as_deref().map(empreinte) != x.sha_avant {
            return Err(echec(refus("Un fichier de réglages de ce jeu a changé pendant la pose (le jeu est-il ouvert ?) : rien n'est changé."), &ecrits));
        }
        if let Some(o) = &x.avant {
            copie_de_securite(garde, date, n, &x.f, o).map_err(|e| echec(e, &ecrits))?;
        }
        let Some(o) = &x.apres else { continue };
        ecrire_fichier(&x.base, &x.f, o).map_err(|e| echec(e, &ecrits))?;
        ecrits.push(n);
    }
    Ok(ecrits)
}

/// Le refus d'une pose ou d'un retrait quand le fichier des réglages posés est abîmé.
pub const REFUS_RANGEMENT_ABIME: &str =
    "Le fichier des réglages appliqués à ce jeu est abîmé : Frogtend n'applique ni ne remet plus rien. Mets-le de côté (🔧 Réglages conseillés), puis réessaie.";

/// Remet comme avant un réglage posé par Frogtend : chaque ligne seulement si sa valeur est ENCORE celle posée (sinon
/// rien n'y est touché, et c'est compté dans `laissees`) et si aucun mod installé n'en a besoin (même ligne, même
/// valeur : laissée, comptée dans `gardees_mod`) ; un fichier créé par Frogtend et resté vide est retiré. Le réglage
/// sort des réglages posés et est noté refusé à sa révision (reproposé seulement si Firehouse le change). Refusé si une
/// base a changé depuis la pose (redirection de « Documents »…) ou si un fichier ne peut pas être écrit.
pub fn retirer(garde: &Path, racines: &Racines, cle_reglage: &str, date: &str) -> Resultat<Bilan> {
    let _verrou = ECRITURE.lock().unwrap_or_else(|e| e.into_inner());
    let lu = lire(garde);
    if lu.abime {
        return Err(refus(REFUS_RANGEMENT_ABIME));
    }
    let mut r = lu.rangement;
    let Some(k) = r.poses.iter().position(|x| x.cle_reglage == cle_reglage) else {
        return Err(refus("Ce réglage n'est plus appliqué : la liste a été relue."));
    };
    let pose = r.poses[k].clone();
    for (base, dossier) in &pose.bases {
        let actuelle = racines.base_sure(base)?;
        if !crate::garde::meme(actuelle, Path::new(dossier)) {
            return Err(refus("Le dossier « Documents » (ou celui du jeu) a changé de place depuis ce réglage : Frogtend n'y touche pas."));
        }
    }
    let mods = cles_des_mods(garde);
    let mut b = Bilan::default();
    // (base, fichier, avant, après)
    let mut fichiers: Vec<(PathBuf, PathBuf, Option<Vec<u8>>, Option<Vec<u8>>)> = Vec::new();
    for a in pose.actions.iter().rev() {
        // Un mod installé a besoin de cette ligne telle quelle : elle reste.
        if mods.iter().any(|(mb, mc, ms, mk, mv)| meme_cle(mb, mc, ms.as_deref(), mk, &a.base, &a.chemin, a.section.as_deref(), &a.cle) && *mv == a.valeur_posee) {
            b.gardees_mod += 1;
            continue;
        }
        let base = racines.base_sure(&a.base)?;
        let f = base.join(&a.chemin);
        let k = match fichiers.iter().position(|(_, x, _, _)| crate::garde::meme(x, &f) || *x == f) {
            Some(k) => k,
            None => {
                let avant = lire_fichier(&f)?;
                if avant.is_some() {
                    verifier_cible(base, &f)?;
                }
                fichiers.push((base.to_path_buf(), f.clone(), avant.clone(), avant));
                fichiers.len() - 1
            }
        };
        match calculer_retrait(fichiers[k].3.as_deref(), a) {
            IniRetrait::Ecrire(o) => {
                fichiers[k].3 = Some(o);
                b.remises += 1;
            }
            IniRetrait::Supprimer => {
                fichiers[k].3 = None;
                b.remises += 1;
            }
            IniRetrait::Rien => b.remises += 1,
            IniRetrait::Disparue | IniRetrait::Changee => b.laissees += 1,
        }
    }
    for (n, (base, f, avant, apres)) in fichiers.iter().enumerate() {
        if apres == avant {
            continue;
        }
        let actuel = lire_fichier(f)?;
        if actuel != *avant {
            return Err(refus("Un fichier de réglages de ce jeu a changé pendant le retrait (le jeu est-il ouvert ?) : rien n'est changé."));
        }
        if let Some(o) = avant {
            copie_de_securite(garde, date, n, f, o)?;
        }
        match apres {
            Some(o) => ecrire_fichier(base, f, o)?,
            None => {
                let reel = crate::mods_activation::nom_reel(f);
                verifier_cible(base, &reel)?;
                std::fs::remove_file(reel)?
            }
        }
    }
    r.poses.remove(k);
    noter_refus(&mut r, cle_reglage, pose.revision, date);
    ecrire_rangement(garde, &r)?;
    Ok(b)
}

/// Met de côté le fichier ABÎMÉ des réglages posés (renommé `etat.abime-<quand>.json`, jamais effacé : rien ne s'efface
/// sans preuve). Les lignes déjà écrites restent dans les fichiers du jeu ; Frogtend ne pourra plus les remettre comme
/// avant (les copies de sécurité restent dans `copies/`). Refusé si le fichier n'est pas abîmé.
pub fn mettre_abime_de_cote(garde: &Path, quand: &str) -> Resultat<()> {
    let _verrou = ECRITURE.lock().unwrap_or_else(|e| e.into_inner());
    if !lire(garde).abime {
        return Err(refus("Le fichier des réglages appliqués n'est pas abîmé : rien n'est changé."));
    }
    let d = garde.join(DOSSIER);
    if crate::garde::est_un_lien(garde) || crate::garde::lien_entre(garde, &d) {
        return Err(refus("Le dossier de Frogtend pour ce jeu passe par un lien : rien n'est changé."));
    }
    let f = fichier(garde);
    if !std::fs::symlink_metadata(&f).is_ok_and(|m| m.is_file()) {
        return Err(refus("Le fichier des réglages appliqués ne peut pas être mis de côté (ce n'est pas un fichier ordinaire) : rien n'est changé."));
    }
    for k in 0..100 {
        let cote = d.join(if k == 0 { format!("etat.abime-{quand}.json") } else { format!("etat.abime-{quand}-{k}.json") });
        if std::fs::symlink_metadata(&cote).is_ok() {
            continue;
        }
        return std::fs::rename(&f, &cote).map_err(|_| Erreur::Disque("Le fichier abîmé n'a pas pu être mis de côté : réessaie dans un instant.".into()));
    }
    Err(Erreur::Disque("Le fichier abîmé n'a pas pu être mis de côté : réessaie dans un instant.".into()))
}

/// La ligne du journal après une pose : des nombres seulement (ni chemin, ni clé, ni valeur).
pub fn journal_pose(id: i64, b: &Bilan) -> String {
    format!(
        "jeu {id} : réglages conseillés de Firehouse, {} posé(s), {} laissé(s) de côté, {} écarté(s), {} changé(s) depuis l'accord, {} impossible(s)",
        b.posees, b.refusees, b.ecartees, b.changees, b.impossibles
    )
}

/// La ligne du journal après un retrait : des nombres seulement.
pub fn journal_retrait(id: i64, b: &Bilan) -> String {
    format!("jeu {id} : réglage conseillé remis comme avant ({} ligne(s) remise(s), {} laissée(s), {} gardée(s) pour un mod)", b.remises, b.laissees, b.gardees_mod)
}

/// La garde des mods d'un jeu, en lecture (sans rien créer) : celle de `jeu_pour_un_mod` (`<dossier Frogtend du
/// jeu>\mods` pour un jeu de boutique, `<jeu>\Frogtend\mods` pour une copie Firehouse) ; `None` : pas une copie qui
/// reçoit des réglages.
pub fn garde_en_lecture(j: &JeuPc) -> Option<PathBuf> {
    let i = j.installation.as_ref()?;
    match &i.boutique {
        Some(b) if matches!(b.source.as_str(), "steam" | "gog" | "epic") => Some(Path::new(&j.dossier).join("mods")),
        Some(_) => None,
        None => Some(crate::mods::dossier_mods(Path::new(&i.dossier))),
    }
}

/// Les réglages d'un jeu pour l'interface (rien n'est écrit). `triche` : la réponse `/triche` (`None` : Firehouse n'a
/// pas répondu — seuls les réglages POSÉS sont listés, depuis le rangement) ; `garde` : la garde de ses mods en lecture.
pub fn reglages_du_jeu(triche: Option<&Value>, garde: Option<&Path>, c: &Contexte<'_>) -> Reglages {
    let lu = garde.map(lire).unwrap_or_default();
    let servis = triche.map(reglages_servis).unwrap_or_default();
    let anti_triche = if servis.is_empty() { None } else { triche.and_then(anti_triche_de) };
    Reglages { anti_triche, abime: lu.abime, bilan: None, propositions: propositions(&servis, &lu, c), injoignable: triche.is_none(), jeton_refuse: false, motif_injoignable: None }
}

#[cfg(test)]
mod tests;
