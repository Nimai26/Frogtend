//! Les TABLES Cheat Engine servies par Firehouse (contrat 1.68, lot « tables Cheat Engine », étape 1 — 09/12).
//!
//! Une table se POSE (après l'accord de la personne, taille annoncée) dans le dossier des tables du jeu
//! (`cheatengine::dossier_tables`), sous le nom `<cle>-r<revision>-<nom_fichier>` : téléchargée par
//! `Source::telecharger_avec` (reprise `Range` avec `If-Range` = l'ETag servi, empreinte sha256, plafond = taille
//! annoncée) dans un fichier provisoire, puis renommée seulement si sa taille et son empreinte sont celles annoncées.
//! Une nouvelle révision se pose À CÔTÉ : l'ancienne n'est jamais effacée. Ce que Frogtend a posé est noté dans
//! `frogtend-tables.json` (taille, empreinte, script, version minimale de Cheat Engine) : à l'ouverture, le fichier est
//! relu et comparé juste avant de le donner à Cheat Engine. Une table non notée (déposée à la main) ne s'ouvre jamais
//! par Frogtend. Un `<LuaScript` trouvé dans le fichier la note « à script », quoi que dise Firehouse.
//!
//! On ne code que contre la forme SERVIE (relevé réel du 08/12 : `fixtures/tables168/` ; corps des 404/409 et
//! en-têtes relevés par Firehouse 4.67.0 en réponse au besoin 80).

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// La taille maximale d'une table (contrat 1.68 : 20 Mo).
pub const TAILLE_MAX: u64 = 20 * 1024 * 1024;

/// Le fichier où Frogtend note les tables qu'il a posées (dans le dossier des tables du jeu).
pub const MANIFESTE: &str = "frogtend-tables.json";

/// Un champ lu SANS faire échouer la table : une forme inattendue vaut `None` (jamais une table entière perdue pour un
/// détail ; la sécurité absente se traite comme une table à script).
fn tolerant<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(d: D) -> Result<Option<T>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(serde_json::from_value(v).ok())
}

/// La plage de versions du jeu visée (`cible.plage`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Plage {
    #[serde(default, deserialize_with = "tolerant")]
    pub texte: Option<String>,
    #[serde(default, deserialize_with = "tolerant")]
    pub min: Option<String>,
    #[serde(default, deserialize_with = "tolerant")]
    pub max: Option<String>,
    #[serde(default, deserialize_with = "tolerant")]
    pub ouverte: Option<bool>,
}

/// La cible d'une table (`cible`) : chaque champ peut manquer ou valoir `null`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cible {
    #[serde(default, deserialize_with = "tolerant")]
    pub plage: Option<Plage>,
    #[serde(default, deserialize_with = "tolerant")]
    pub version_exe: Option<Vec<String>>,
    #[serde(default, deserialize_with = "tolerant")]
    pub processus: Option<String>,
    #[serde(default, deserialize_with = "tolerant")]
    pub bits: Option<u8>,
    /// Un jeu émulé (`{emulateur, coeur, serial, region, extension_memoire}`) ; `null` pour un jeu PC.
    #[serde(default)]
    pub emule: Option<Value>,
}

/// La relecture de la table par Firehouse (`securite`) : chaque champ peut manquer ou valoir `null`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Securite {
    #[serde(default, deserialize_with = "tolerant")]
    pub table_version: Option<i64>,
    #[serde(default, deserialize_with = "tolerant")]
    pub ce_min: Option<String>,
    /// `None` (absent, `null`, illisible) : inconnu — traité comme « oui » (la question est posée).
    #[serde(default, deserialize_with = "tolerant")]
    pub lua: Option<bool>,
    #[serde(default, deserialize_with = "tolerant")]
    pub lua_global: Option<bool>,
    #[serde(default, deserialize_with = "tolerant")]
    pub appels_sensibles: Option<Vec<String>>,
    #[serde(default, deserialize_with = "tolerant")]
    pub verdict: Option<String>,
    #[serde(default, deserialize_with = "tolerant")]
    pub motif: Option<String>,
}

/// Une table de `cheat_engine[]` (contrat 1.68) : seuls les champs dont le cœur a besoin pour la POSER ; l'interface lit
/// le reste (entrées, avertissements, origine). Une entrée d'une autre forme (contrat 13 : un lien) n'en est pas une.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableServie {
    pub cle: String,
    pub revision: u64,
    #[serde(default, deserialize_with = "tolerant")]
    pub nom: Option<String>,
    pub nom_fichier: String,
    pub taille: u64,
    pub sha256: String,
    #[serde(default, deserialize_with = "tolerant")]
    pub cible: Option<Cible>,
    /// Absente ou illisible : on ne sait pas ce qu'elle contient — traitée comme une table à script.
    #[serde(default, deserialize_with = "tolerant")]
    pub securite: Option<Securite>,
    /// `null`, ou un code de refus (`anti_triche`…) : ni posée ni ouverte.
    #[serde(default, deserialize_with = "tolerant")]
    pub refus: Option<String>,
}

impl TableServie {
    /// La table peut-elle exécuter un script à l'ouverture ? (Inconnu : oui, par prudence.)
    pub fn script(&self) -> bool {
        self.securite.as_ref().is_none_or(|s| s.lua != Some(false) || s.lua_global != Some(false))
    }

    pub fn ce_min(&self) -> Option<String> {
        self.securite.as_ref().and_then(|s| s.ce_min.clone()).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    }

    /// Le refus servi, s'il y en a un (vide = aucun).
    pub fn refus(&self) -> Option<&str> {
        self.refus.as_deref().map(str::trim).filter(|r| !r.is_empty())
    }
}

/// Les tables 1.68 d'une réponse de `/jeu/{id}/triche` ou `/triche/recherche` (les autres formes sont ignorées).
pub fn tables_servies(reponse: &Value) -> Vec<TableServie> {
    reponse["cheat_engine"].as_array().into_iter().flatten().filter_map(|t| serde_json::from_value::<TableServie>(t.clone()).ok()).collect()
}

/// La table `cle` d'une réponse : ABSENTE (retirée, ou pas visible pour ce profil) et ILLISIBLE (décrite de façon
/// inattendue) se disent différemment.
pub fn chercher_table(reponse: &Value, cle: &str) -> Resultat<TableServie> {
    let brute = reponse["cheat_engine"].as_array().into_iter().flatten().find(|t| t["cle"].as_str() == Some(cle));
    match brute {
        None => Err(Erreur::Introuvable(TABLE_ABSENTE.into())),
        Some(t) => serde_json::from_value::<TableServie>(t.clone()).map_err(|_| Erreur::Serveur(TABLE_ILLISIBLE.into())),
    }
}

/// Une table qui n'est plus dans la liste servie.
pub const TABLE_ABSENTE: &str = "Firehouse ne sert plus cette table (retirée, ou pas visible pour ton profil). Recharge la page.";

/// Une table servie dans une forme que Frogtend ne sait pas lire.
pub const TABLE_ILLISIBLE: &str = "Firehouse a décrit cette table de façon inattendue : elle n'est pas posée.";

/// Une clé de table sûre pour une route et un nom de fichier (`ce_12`) : lettres, chiffres, `_`, `-`.
pub fn cle_sure(cle: &str) -> bool {
    (1..=64).contains(&cle.len()) && cle.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Une empreinte sha256 telle que le contrat la sert : 64 caractères hexadécimaux minuscules.
pub fn sha_sur(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// Le nom de base servi (`nom_fichier`) : ni `\`, ni `/`, ni `:`, ni `..`, extension `.CT`, 200 caractères au plus.
fn nom_fichier_sur(n: &str) -> bool {
    !n.is_empty() && n.chars().count() <= 200 && !n.contains(['\\', '/', ':']) && !n.contains("..") && n.to_ascii_lowercase().ends_with(".ct")
}

/// Le texte d'un refus servi (`refus`), pour la personne (un code inconnu n'est jamais montré brut).
pub fn texte_refus(refus: &str) -> String {
    match refus.trim() {
        "anti_triche" => "Firehouse ne sert pas cette table : ce jeu a un anti-triche.".to_string(),
        _ => "Firehouse ne sert pas cette table.".to_string(),
    }
}

/// Le nom sous lequel la table se pose : `<cle>-r<revision>-<nom_fichier>`, vérifié comme tout nom de table
/// (`cheatengine::nom_table_sur`).
pub fn nom_pose(t: &TableServie) -> Resultat<String> {
    let illisible = || Erreur::Serveur(TABLE_ILLISIBLE.into());
    if !cle_sure(&t.cle) || t.revision == 0 || !nom_fichier_sur(&t.nom_fichier) {
        return Err(illisible());
    }
    let nom = format!("{}-r{}-{}", t.cle, t.revision, t.nom_fichier);
    if !crate::cheatengine::nom_table_sur(&nom) {
        return Err(illisible());
    }
    Ok(nom)
}

/// Ce qui empêche de poser une table servie, AVANT tout téléchargement.
pub fn verifier_avant_pose(t: &TableServie) -> Resultat<()> {
    if let Some(r) = t.refus() {
        return Err(Erreur::Refus(texte_refus(r)));
    }
    if t.securite.as_ref().and_then(|s| s.verdict.as_deref()) == Some("refusee") {
        return Err(Erreur::Refus("Firehouse a refusé le script de cette table : elle n'est pas posée.".into()));
    }
    if t.cible.as_ref().is_some_and(|c| c.emule.as_ref().is_some_and(|e| !e.is_null())) {
        return Err(Erreur::Refus("Les tables des jeux d'émulateur ne se posent pas encore : elles viendront plus tard.".into()));
    }
    if !sha_sur(&t.sha256) || t.taille == 0 || t.taille > TAILLE_MAX {
        return Err(Erreur::Serveur(TABLE_ILLISIBLE.into()));
    }
    nom_pose(t).map(|_| ())
}

/// La version de Cheat Engine `installee` est-elle au moins `min` ? Comparaison NUMÉRIQUE champ par champ, les champs
/// manquants valant 0 (« 7.5 » = 7.5.0.0 ≤ 7.7.0.10621 — contrat 1.68, précision c). `None` : une des deux illisible.
pub fn version_au_moins(installee: &str, min: &str) -> Option<bool> {
    let lire = |v: &str| -> Option<Vec<u64>> { v.trim().split('.').map(|p| p.trim().parse::<u64>().ok()).collect() };
    let (mut a, mut b) = (lire(installee)?, lire(min)?);
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    Some(a >= b)
}

/// Le refus d'ouvrir une table trop récente pour le Cheat Engine installé.
pub const CE_TROP_ANCIEN: &str = "Cette table demande une version plus récente de Cheat Engine : installe d'abord la mise à jour des outils, puis recommence.";

/// Le fichier contient-il un script de table (`<LuaScript`, sans tenir compte de la casse) ?
pub fn contient_script(octets: &[u8]) -> bool {
    const MOTIF: &[u8] = b"<luascript";
    // Un fichier qui ne commence pas par `<` (après un BOM UTF-8 et des espaces) n'est pas lisible ici (UTF-16…) : on
    // ne peut pas dire qu'il n'a pas de script — il en a un, par prudence (la question sera posée).
    let debut = octets.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(octets);
    if debut.iter().find(|o| !o.is_ascii_whitespace()) != Some(&b'<') {
        return true;
    }
    octets.windows(MOTIF.len()).any(|w| w.eq_ignore_ascii_case(MOTIF))
}

/// Une table posée par Frogtend, telle que notée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntreeManifeste {
    pub cle: String,
    pub revision: u64,
    pub taille: u64,
    pub sha256: String,
    /// La table peut exécuter un script : la question en français est exigée avant de l'ouvrir.
    pub script: bool,
    #[serde(default)]
    pub ce_min: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Manifeste {
    #[serde(default)]
    tables: std::collections::BTreeMap<String, EntreeManifeste>,
}

/// Le manifeste lu : absent (vide), lisible, ou présent mais ILLISIBLE — JSON invalide ou fichier trop gros (jamais
/// réécrit par-dessus : mis de côté).
enum Lu {
    Absent,
    Lisible(Manifeste),
    Illisible,
}

/// Lit le manifeste. Une erreur du disque (fichier verrouillé, droits…) ou autre chose qu'un fichier à sa place :
/// `Err(Disque)` — rien n'est renommé ni réécrit (la liste n'est pas abîmée, elle est seulement inaccessible).
fn lire(dossier: &Path) -> Resultat<Lu> {
    let f = dossier.join(MANIFESTE);
    let m = match std::fs::symlink_metadata(&f) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Lu::Absent),
        Err(e) => return Err(e.into()),
    };
    if !m.is_file() {
        return Err(Erreur::Disque("La liste des tables posées n'est pas un fichier : rien n'est touché.".into()));
    }
    if m.len() > 4 * 1024 * 1024 {
        return Ok(Lu::Illisible);
    }
    let octets = std::fs::read(&f)?;
    Ok(match serde_json::from_slice::<Manifeste>(&octets) {
        Ok(m) => Lu::Lisible(m),
        Err(_) => Lu::Illisible,
    })
}

/// Le manifeste (illisible : vide, il sera mis de côté à la prochaine pose) ; une erreur du disque remonte.
fn lire_manifeste(dossier: &Path) -> Resultat<Manifeste> {
    Ok(match lire(dossier)? {
        Lu::Lisible(m) => m,
        _ => Manifeste::default(),
    })
}

/// Un seul écrivain du manifeste à la fois (lire, modifier, écrire).
static ECRITURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Un nom libre à côté de `f` avec ce suffixe (`.abimee`, `.abimee2`…).
fn a_cote(f: &Path, suffixe: &str) -> PathBuf {
    let nom = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut c = f.with_file_name(format!("{nom}.{suffixe}"));
    let mut n = 1;
    while std::fs::symlink_metadata(&c).is_ok() {
        n += 1;
        c = f.with_file_name(format!("{nom}.{suffixe}{n}"));
    }
    c
}

/// Note la table `nom` dans le manifeste. Un manifeste ILLISIBLE est d'abord mis de côté (`.illisible`, jamais
/// effacé) ; `journal` le dit.
fn noter(dossier: &Path, nom: &str, e: EntreeManifeste, journal: &(dyn Fn(&str) + Send + Sync)) -> Resultat<()> {
    let _verrou = ECRITURE.lock().unwrap_or_else(|e| e.into_inner());
    let f = dossier.join(MANIFESTE);
    let mut m = match lire(dossier)? {
        Lu::Lisible(m) => m,
        Lu::Absent => Manifeste::default(),
        Lu::Illisible => {
            std::fs::rename(&f, a_cote(&f, "illisible"))?;
            journal("Tables Cheat Engine : la liste des tables posées était illisible, mise de côté (.illisible)");
            Manifeste::default()
        }
    };
    m.tables.insert(nom.to_string(), e);
    let tmp = dossier.join(format!("{MANIFESTE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&m).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

/// Une table posée (vue par l'interface).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TablePosee {
    pub cle: String,
    pub revision: u64,
    /// Le nom du fichier posé.
    pub nom: String,
    pub taille: u64,
    /// La table peut lancer un script (noté à la pose : Firehouse OU un `<LuaScript` trouvé dans le fichier).
    pub script: bool,
    pub ce_min: Option<String>,
    /// La taille puis l'empreinte du fichier sont encore celles notées.
    pub intacte: bool,
}

/// Les tables posées par Frogtend dans ce dossier (notées ET présentes), toutes révisions (l'ancienne reste), avec leur
/// état : la taille d'abord, l'empreinte seulement si la taille est bonne.
pub fn tables_posees(dossier: &Path) -> Resultat<Vec<TablePosee>> {
    Ok(lire_manifeste(dossier)?
        .tables
        .into_iter()
        .filter(|(nom, e)| crate::cheatengine::nom_table_sur(nom) && cle_sure(&e.cle))
        .filter_map(|(nom, e)| {
            let f = crate::trainers::fichier_strictement_dans(dossier, &nom)?;
            Some(TablePosee { intacte: fichier_conforme(&f, e.taille, &e.sha256), cle: e.cle, revision: e.revision, nom, taille: e.taille, script: e.script, ce_min: e.ce_min })
        })
        .collect())
}

/// La taille puis l'empreinte du fichier sont-elles celles attendues ?
pub fn fichier_conforme(f: &Path, taille: u64, sha256: &str) -> bool {
    std::fs::metadata(f).is_ok_and(|m| m.is_file() && m.len() == taille) && crate::sauvegarde::empreinte(f).is_ok_and(|s| s.eq_ignore_ascii_case(sha256))
}

/// La note d'une table posée `nom` (sans relire le fichier) : refusée si Frogtend ne l'a pas posée.
pub fn entree_posee(dossier: &Path, nom: &str) -> Resultat<EntreeManifeste> {
    lire_manifeste(dossier)?
        .tables
        .remove(nom)
        .filter(|e| sha_sur(&e.sha256))
        .ok_or_else(|| Erreur::Refus("Frogtend n'a pas posé cette table lui-même : elle n'est pas ouverte. Pose-la depuis 🎯 Triches et mods.".into()))
}

/// Juste avant de la donner à Cheat Engine : la table posée `chemin` a-t-elle encore la taille et l'empreinte notées ?
pub fn reverifier(chemin: &Path, e: &EntreeManifeste) -> Resultat<()> {
    if fichier_conforme(chemin, e.taille, &e.sha256) {
        Ok(())
    } else {
        Err(Erreur::Refus("Cette table a changé sur le disque depuis que Frogtend l'a posée : elle n'est pas ouverte. Pose-la de nouveau.".into()))
    }
}

/// Les poses en cours (fichier visé) : deux poses de la même table n'en font qu'une.
static EN_COURS: std::sync::Mutex<std::collections::BTreeSet<PathBuf>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

struct PoseEnCours(PathBuf);

impl PoseEnCours {
    fn prendre(f: &Path) -> Resultat<Self> {
        if EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).insert(f.to_path_buf()) {
            Ok(PoseEnCours(f.to_path_buf()))
        } else {
            Err(Erreur::Refus("Cette table est déjà en train d'être posée.".into()))
        }
    }
}

impl Drop for PoseEnCours {
    fn drop(&mut self) {
        EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

/// Les réponses d'erreur de `/triche/tables/{cle}/fichier`, dites pour une TABLE d'après leur `code` (Firehouse 4.67.0 :
/// `{"ok":false,"code":"introuvable"|"table_changee","detail":…}`), jamais le mot brut du serveur : `table_changee`
/// (fichier abîmé chez Firehouse) sans nouvel essai, `introuvable` (retirée, cachée ou refusée). Les autres (401, 429,
/// 503…) : la traduction habituelle.
pub fn erreur_table(code: u16, corps: &[u8]) -> Erreur {
    let lu = serde_json::from_slice::<Value>(corps).ok().and_then(|v| v["code"].as_str().map(String::from));
    match (lu.as_deref(), code) {
        (Some("table_changee"), _) | (None, 409) => Erreur::Conflit(
            "Firehouse a vu que cette table a changé sur son disque depuis son dépôt : il ne la sert pas tant qu'un administrateur ne l'a pas vérifiée. Réessaie plus tard.".into(),
        ),
        (Some("introuvable"), _) | (None, 404) => Erreur::Introuvable(TABLE_ABSENTE.into()),
        (_, 409) => Erreur::Conflit("Firehouse ne peut pas servir cette table pour le moment. Réessaie plus tard.".into()),
        (_, 404) => Erreur::Introuvable(TABLE_ABSENTE.into()),
        (_, c) => crate::firehouse::erreur_du_statut(c, corps),
    }
}

/// Ce que Firehouse annonce dans les en-têtes du fichier (`X-Sha256` sans guillemets, `ETag` = `"<sha256>"`,
/// `X-Revision`) doit être la table décrite : sinon elle a changé entre la liste et le fichier (rien n'est écrit).
fn verifier_entetes(h: &reqwest::header::HeaderMap, t: &TableServie) -> Resultat<()> {
    let lu = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).map(str::trim).filter(|v| !v.is_empty()).map(String::from);
    let autre = || Erreur::Conflit("Firehouse sert une autre version de cette table que celle affichée : recharge la page, puis recommence.".into());
    if lu("x-sha256").is_some_and(|s| !s.eq_ignore_ascii_case(&t.sha256)) {
        return Err(autre());
    }
    if lu("etag").is_some_and(|e| !e.trim_start_matches("W/").trim_matches('"').eq_ignore_ascii_case(&t.sha256)) {
        return Err(autre());
    }
    if lu("x-revision").is_some_and(|r| r.parse::<u64>().ok() != Some(t.revision)) {
        return Err(autre());
    }
    Ok(())
}

/// L'ETag attendu du fichier d'une table (Firehouse 4.67.0 : l'empreinte entre guillemets), envoyé en `If-Range` à la
/// reprise : un fichier changé chez Firehouse revient en entier, jamais mêlé au morceau déjà reçu.
pub fn etag_attendu(t: &TableServie) -> String {
    format!("\"{}\"", t.sha256.to_ascii_lowercase())
}

/// Un morceau du disque hors des fils du réseau.
async fn bloquant<T: Send + 'static>(f: impl FnOnce() -> Resultat<T> + Send + 'static) -> Resultat<T> {
    tokio::task::spawn_blocking(f).await.map_err(|_| Erreur::Disque("La pose de la table s'est arrêtée brutalement.".into()))?
}

/// Pose la table `t` dans `dossier` (le dossier des tables du jeu) : téléchargée avec reprise dans un fichier
/// provisoire, gardée seulement si sa taille et son empreinte sont celles annoncées, puis renommée et notée. Déjà posée
/// et intacte : rien n'est retéléchargé. Un fichier du même nom ABÎMÉ (ou apparu pendant le téléchargement) est mis de
/// côté (`.abimee`), jamais effacé. Le disque est touché hors des fils du réseau. `journal` : identifiants seulement.
pub async fn poser(source: &crate::source::Source, dossier: &Path, t: &TableServie, journal: std::sync::Arc<dyn Fn(&str) + Send + Sync>) -> Resultat<TablePosee> {
    verifier_avant_pose(t)?;
    let nom = nom_pose(t)?;
    let cible = dossier.join(&nom);
    let _pose = PoseEnCours::prendre(&cible)?;
    let note = EntreeManifeste { cle: t.cle.clone(), revision: t.revision, taille: t.taille, sha256: t.sha256.to_ascii_lowercase(), script: t.script(), ce_min: t.ce_min() };
    let posee = |e: &EntreeManifeste| TablePosee { cle: e.cle.clone(), revision: e.revision, nom: nom.clone(), taille: e.taille, script: e.script, ce_min: e.ce_min.clone(), intacte: true };

    // 1. Le dossier, et une table du même nom déjà là.
    let (d, c, n, j, nm) = (dossier.to_path_buf(), cible.clone(), note.clone(), journal.clone(), nom.clone());
    let deja = bloquant(move || -> Resultat<Option<EntreeManifeste>> {
        if crate::garde::est_un_lien(&d) || d.parent().is_some_and(crate::garde::est_un_lien) {
            return Err(Erreur::Refus("Le dossier des tables de ce jeu est un lien : Frogtend n'y pose rien.".into()));
        }
        std::fs::create_dir_all(&d)?;
        if std::fs::symlink_metadata(&c).is_err() {
            return Ok(None);
        }
        if fichier_conforme(&c, n.taille, &n.sha256) {
            let octets = std::fs::read(&c)?;
            let n = EntreeManifeste { script: n.script || contient_script(&octets), ..n };
            noter(&d, &nm, n.clone(), &*j)?;
            return Ok(Some(n));
        }
        std::fs::rename(&c, a_cote(&c, "abimee"))?;
        Ok(None)
    })
    .await?;
    if let Some(n) = deja {
        return Ok(posee(&n));
    }

    // 2. Le téléchargement (reprise `Range` + `If-Range`, empreinte, plafond = taille annoncée).
    let provisoire = dossier.join(format!("{nom}.provisoire"));
    let part = dossier.join(format!("{nom}.part"));
    let route = format!("/triche/tables/{}/fichier", t.cle);
    let etag = etag_attendu(t);
    let erreur = |code: u16, corps: &[u8], _: Option<u64>| erreur_table(code, corps);
    let entetes = |h: &reqwest::header::HeaderMap, _: bool| verifier_entetes(h, t);
    let o = crate::source::OptionsTelechargement {
        sha256: Some(&t.sha256),
        plafond: Some(t.taille),
        si: Some(&etag),
        part: Some(&part),
        erreur: Some(&erreur),
        entetes: Some(&entetes),
        ..Default::default()
    };
    let recus = source.telecharger_avec(&route, &provisoire, &o, &|_, _| {}).await?;

    // 3. Taille, script, place libre, renommage, note.
    let (d, c, taille, nm) = (dossier.to_path_buf(), cible.clone(), t.taille, nom.clone());
    bloquant(move || -> Resultat<EntreeManifeste> {
        let sur_disque = std::fs::metadata(&provisoire).map(|m| m.len()).unwrap_or(0);
        if recus != taille || sur_disque != taille {
            let _ = std::fs::remove_file(&provisoire);
            return Err(Erreur::Serveur("La table reçue n'a pas la taille annoncée par Firehouse : elle n'est pas gardée.".into()));
        }
        let octets = std::fs::read(&provisoire)?;
        let note = EntreeManifeste { script: note.script || contient_script(&octets), ..note };
        // Un fichier apparu à cette place pendant le téléchargement : mis de côté, jamais écrasé.
        if std::fs::symlink_metadata(&c).is_ok() {
            std::fs::rename(&c, a_cote(&c, "abimee"))?;
        }
        std::fs::rename(&provisoire, &c)?;
        noter(&d, &nm, note.clone(), &*journal)?;
        Ok(note)
    })
    .await
    .map(|n| posee(&n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const KCD: &str = include_str!("../fixtures/tables168/triche-recherche-kcd.json");
    const CT: &[u8] = include_bytes!("../fixtures/tables168/ce_1-KingdomCome.CT");
    const SHA: &str = "860480efe56966e8023faba6f0dc02c12aa56ddac6d62f2e735f419023800d59";

    fn kcd() -> TableServie {
        tables_servies(&serde_json::from_str(KCD).unwrap()).remove(0)
    }

    fn muet() -> std::sync::Arc<dyn Fn(&str) + Send + Sync> {
        std::sync::Arc::new(|_| {})
    }

    #[test]
    fn la_table_servie_de_kcd_se_lit_telle_quelle() {
        let v: Value = serde_json::from_str(KCD).unwrap();
        let l = tables_servies(&v);
        assert_eq!(l.len(), 1);
        let t = &l[0];
        assert_eq!((t.cle.as_str(), t.revision, t.nom_fichier.as_str(), t.taille, t.sha256.as_str()), ("ce_1", 1, "KingdomCome.CT", 92390, SHA));
        assert_eq!(t.ce_min().as_deref(), Some("7.5"));
        assert!(!t.script(), "aucun Lua dans la table de KCD");
        assert_eq!(t.refus(), None);
        assert_eq!(t.cible.as_ref().unwrap().plage.as_ref().unwrap().texte.as_deref(), Some("v1.9.6"));
        assert_eq!(CT.len() as u64, t.taille);
        assert!(!contient_script(CT), "la vraie table de KCD n'a pas de script");
        // Une entrée d'une autre forme (contrat 13 : un lien) n'est pas une table servie.
        assert!(tables_servies(&json!({"cheat_engine": [{"titre": "x", "page": "https://a"}]})).is_empty());
        assert!(tables_servies(&json!({})).is_empty());
    }

    #[test]
    fn les_champs_inattendus_ne_perdent_pas_la_table_et_une_table_absente_n_est_pas_une_table_illisible() {
        let mut v: Value = serde_json::from_str(KCD).unwrap();
        let t = &mut v["cheat_engine"][0];
        t["cible"]["version_exe"] = Value::Null;
        t["cible"]["bits"] = json!("64 bits");
        t["securite"]["lua"] = Value::Null;
        t["securite"]["appels_sensibles"] = Value::Null;
        t["refus"] = json!(3);
        let l = tables_servies(&v);
        assert_eq!(l.len(), 1);
        assert!(l[0].script(), "lua inconnu : traité comme une table à script");
        assert_eq!(l[0].refus(), None);
        // Une table illisible (taille en texte) n'est pas « retirée ».
        v["cheat_engine"][0]["taille"] = json!("92 Ko");
        assert!(matches!(chercher_table(&v, "ce_1"), Err(Erreur::Serveur(m)) if m == TABLE_ILLISIBLE));
        assert!(matches!(chercher_table(&v, "ce_9"), Err(Erreur::Introuvable(m)) if m == TABLE_ABSENTE));
        assert_eq!(chercher_table(&serde_json::from_str(KCD).unwrap(), "ce_1").unwrap(), kcd());
    }

    #[test]
    fn une_table_sans_relecture_est_traitee_comme_une_table_a_script() {
        let mut t = kcd();
        t.securite = None;
        assert!(t.script());
        t.securite = Some(Securite { lua: Some(false), lua_global: Some(true), ..Default::default() });
        assert!(t.script());
        t.securite = Some(Securite { lua: Some(false), lua_global: None, ..Default::default() });
        assert!(t.script());
        t.securite = Some(Securite { lua: Some(false), lua_global: Some(false), ce_min: Some("  ".into()), ..Default::default() });
        assert!(!t.script());
        assert_eq!(t.ce_min(), None);
        assert!(contient_script(b"<CheatTable><LUASCRIPT>print(1)</LUASCRIPT></CheatTable>"));
        assert!(contient_script(b"<luaScript>"));
        assert!(!contient_script(b"<CheatTable/>"));
        // L2 : un BOM UTF-8 et des espaces avant `<` : lu ; un fichier en UTF-16 (ou vide) : « à script », par prudence.
        assert!(!contient_script(b"\xEF\xBB\xBF \r\n<?xml version=\"1.0\"?><CheatTable/>"));
        assert!(contient_script(b"\xEF\xBB\xBF<CheatTable><LuaScript/></CheatTable>"));
        let utf16: Vec<u8> = "\u{FEFF}<CheatTable/>".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert!(contient_script(&utf16));
        assert!(contient_script(b""));
        assert!(contient_script(b"PK\x03\x04"));
    }

    #[test]
    fn le_nom_pose_est_cle_revision_nom_et_reste_sur() {
        let t = kcd();
        assert_eq!(nom_pose(&t).unwrap(), "ce_1-r1-KingdomCome.CT");
        for mauvais in ["..\\x.CT", "a/b.CT", "c:x.CT", "x.CETRAINER", "x.exe", "..CT", ""] {
            let t = TableServie { nom_fichier: mauvais.into(), ..kcd() };
            assert!(nom_pose(&t).is_err(), "{mauvais}");
        }
        let long = format!("{}.CT", "a".repeat(198));
        assert!(nom_pose(&TableServie { nom_fichier: long, ..kcd() }).is_err());
        assert!(nom_pose(&TableServie { cle: "ce 1".into(), ..kcd() }).is_err());
        assert!(nom_pose(&TableServie { cle: "../x".into(), ..kcd() }).is_err());
        assert!(nom_pose(&TableServie { revision: 0, ..kcd() }).is_err());
        assert!(cle_sure("ce_12") && cle_sure("ce-3") && !cle_sure("") && !cle_sure("é"));
        assert!(sha_sur(SHA) && !sha_sur(&SHA.to_uppercase()) && !sha_sur("abc"));
    }

    #[test]
    fn un_refus_un_jeu_emule_ou_une_description_douteuse_empechent_la_pose() {
        assert!(verifier_avant_pose(&kcd()).is_ok());
        let Err(Erreur::Refus(m)) = verifier_avant_pose(&TableServie { refus: Some("anti_triche".into()), ..kcd() }) else { panic!() };
        assert_eq!(m, "Firehouse ne sert pas cette table : ce jeu a un anti-triche.");
        assert_eq!(texte_refus("autre_chose"), "Firehouse ne sert pas cette table.", "un code inconnu n'est jamais dit brut");
        assert!(verifier_avant_pose(&TableServie { refus: Some("  ".into()), ..kcd() }).is_ok(), "un refus vide n'en est pas un");
        let mut emule = kcd();
        emule.cible.as_mut().unwrap().emule = Some(json!({"emulateur": "dolphin"}));
        assert!(matches!(verifier_avant_pose(&emule), Err(Erreur::Refus(_))));
        let mut refusee = kcd();
        refusee.securite.as_mut().unwrap().verdict = Some("refusee".into());
        assert!(matches!(verifier_avant_pose(&refusee), Err(Erreur::Refus(_))));
        assert!(verifier_avant_pose(&TableServie { sha256: "x".into(), ..kcd() }).is_err());
        assert!(verifier_avant_pose(&TableServie { taille: 0, ..kcd() }).is_err());
        assert!(verifier_avant_pose(&TableServie { taille: TAILLE_MAX + 1, ..kcd() }).is_err());
    }

    #[test]
    fn la_version_de_cheat_engine_se_compare_champ_par_champ() {
        assert_eq!(version_au_moins("7.7.0.10621", "7.5"), Some(true));
        assert_eq!(version_au_moins("7.7.0.10621", "7.7"), Some(true));
        assert_eq!(version_au_moins("7.7", "7.7.0.0"), Some(true), "champs manquants = 0");
        assert_eq!(version_au_moins("7.7", "7.7.0.1"), Some(false));
        assert_eq!(version_au_moins("7.7.0.10621", "7.8"), Some(false));
        assert_eq!(version_au_moins("7.10", "7.9"), Some(true), "numérique, pas alphabétique");
        assert_eq!(version_au_moins("7.7", "7.x"), None);
        assert_eq!(version_au_moins("", "7.5"), None);
    }

    #[test]
    fn les_erreurs_du_fichier_d_une_table_sont_dites_d_apres_leur_code() {
        // Formes relevées par Firehouse 4.67.0 (réponse au besoin 80).
        let e = erreur_table(409, br#"{"ok":false,"code":"table_changee","detail":"le fichier a change"}"#);
        assert!(matches!(e, Erreur::Conflit(_)));
        assert!(e.to_string().starts_with("Firehouse a vu que cette table a changé sur son disque"), "{e}");
        assert!(!e.to_string().contains("table_changee") && !e.to_string().contains("le fichier a change"));
        let e = erreur_table(404, br#"{"ok":false,"code":"introuvable","detail":"introuvable"}"#);
        assert!(matches!(&e, Erreur::Introuvable(m) if m == TABLE_ABSENTE), "{e}");
        // Sans corps lisible : d'après le statut.
        assert!(matches!(erreur_table(409, b""), Erreur::Conflit(_)));
        assert!(matches!(erreur_table(404, b""), Erreur::Introuvable(_)));
        // Un autre code sur un 409 : pas « a changé sur son disque ».
        assert!(!erreur_table(409, br#"{"code":"autre"}"#).to_string().contains("changé sur son disque"));
        assert!(matches!(erreur_table(401, b""), Erreur::JetonRefuse(_)));
    }

    fn source(m: &httpmock::MockServer) -> crate::source::Source {
        crate::source::Source::Firehouse(crate::firehouse::Client::nouveau(&m.base_url(), "jeton").unwrap())
    }

    #[tokio::test]
    async fn la_table_se_pose_verifiee_et_notee_puis_se_relit_avant_l_ouverture() {
        use httpmock::prelude::*;
        let m = MockServer::start();
        let fichier = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier").header("authorization", "Bearer jeton");
            t.status(200).header("x-sha256", SHA).header("etag", format!("\"{SHA}\"")).header("x-revision", "1").body(CT);
        });
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Frogtend").join("tables");
        let p = poser(&source(&m), &dossier, &kcd(), muet()).await.unwrap();
        let attendue = TablePosee { cle: "ce_1".into(), revision: 1, nom: "ce_1-r1-KingdomCome.CT".into(), taille: 92390, script: false, ce_min: Some("7.5".into()), intacte: true };
        assert_eq!(p, attendue);
        // Le résultat, pas le retour : le fichier posé a les octets servis, rien de provisoire ne traîne.
        assert_eq!(std::fs::read(dossier.join("ce_1-r1-KingdomCome.CT")).unwrap(), CT);
        assert!(!dossier.join("ce_1-r1-KingdomCome.CT.provisoire").exists() && !dossier.join("ce_1-r1-KingdomCome.CT.part").exists());
        fichier.assert_hits(1);
        assert_eq!(tables_posees(&dossier).unwrap(), vec![attendue.clone()]);
        let e = entree_posee(&dossier, &p.nom).unwrap();
        assert_eq!((e.script, e.ce_min.as_deref(), e.taille), (false, Some("7.5"), 92390));
        assert!(reverifier(&dossier.join(&p.nom), &e).is_ok());
        // Reposée, intacte : rien n'est retéléchargé.
        poser(&source(&m), &dossier, &kcd(), muet()).await.unwrap();
        fichier.assert_hits(1);
        // Modifiée sur le disque : l'ouverture la refuse, et la liste la dit abîmée (même taille : l'empreinte le voit).
        let mut autre = CT.to_vec();
        autre[10] ^= 1;
        std::fs::write(dossier.join(&p.nom), &autre).unwrap();
        assert!(matches!(reverifier(&dossier.join(&p.nom), &e), Err(Erreur::Refus(_))));
        assert!(!tables_posees(&dossier).unwrap()[0].intacte);
        std::fs::write(dossier.join(&p.nom), b"court").unwrap();
        assert!(!tables_posees(&dossier).unwrap()[0].intacte, "la taille d'abord");
        // Une table déposée à la main (non notée) ne s'ouvre pas par Frogtend.
        std::fs::write(dossier.join("ma-table.CT"), b"<CheatTable/>").unwrap();
        assert!(entree_posee(&dossier, "ma-table.CT").is_err());
        assert_eq!(tables_posees(&dossier).unwrap().len(), 1, "seules les tables notées sont dites posées");
    }

    #[tokio::test]
    async fn un_script_trouve_dans_le_fichier_la_note_a_script_quoi_que_dise_firehouse() {
        use httpmock::prelude::*;
        use sha2::Digest;
        let octets = b"<CheatTable CheatEngineTableVersion=\"45\"><LuaScript>print('x')</LuaScript></CheatTable>";
        let sha = format!("{:x}", sha2::Sha256::digest(octets));
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(octets);
        });
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("tables");
        let t = TableServie { taille: octets.len() as u64, sha256: sha, ..kcd() };
        assert!(!t.script(), "Firehouse dit : pas de script");
        let p = poser(&source(&m), &dossier, &t, muet()).await.unwrap();
        assert!(p.script);
        assert!(entree_posee(&dossier, &p.nom).unwrap().script);
        assert!(tables_posees(&dossier).unwrap()[0].script);
    }

    #[tokio::test]
    async fn une_table_abimee_est_mise_de_cote_jamais_effacee() {
        use httpmock::prelude::*;
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(CT);
        });
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("tables");
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(dossier.join("ce_1-r1-KingdomCome.CT"), b"abimee").unwrap();
        std::fs::write(dossier.join("ce_1-r1-KingdomCome.CT.abimee"), b"deja").unwrap();
        poser(&source(&m), &dossier, &kcd(), muet()).await.unwrap();
        assert_eq!(std::fs::read(dossier.join("ce_1-r1-KingdomCome.CT")).unwrap(), CT);
        assert_eq!(std::fs::read(dossier.join("ce_1-r1-KingdomCome.CT.abimee")).unwrap(), b"deja");
        assert_eq!(std::fs::read(dossier.join("ce_1-r1-KingdomCome.CT.abimee2")).unwrap(), b"abimee");
    }

    #[tokio::test]
    async fn un_manifeste_illisible_est_mis_de_cote_et_c_est_dit() {
        use httpmock::prelude::*;
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(CT);
        });
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("tables");
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(dossier.join(MANIFESTE), b"{pas du json").unwrap();
        let dit = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let d2 = dit.clone();
        poser(&source(&m), &dossier, &kcd(), std::sync::Arc::new(move |l: &str| d2.lock().unwrap().push(l.to_string()))).await.unwrap();
        assert_eq!(std::fs::read(dossier.join(format!("{MANIFESTE}.illisible"))).unwrap(), b"{pas du json");
        assert_eq!(tables_posees(&dossier).unwrap().len(), 1);
        assert_eq!(dit.lock().unwrap().len(), 1);
        assert!(dit.lock().unwrap()[0].contains(".illisible"));
    }

    /// L1 : une erreur du DISQUE à la lecture du manifeste (autre chose qu'un fichier à sa place, fichier verrouillé)
    /// n'est pas « illisible » : `Err(Disque)`, rien n'est renommé ni réécrit.
    #[test]
    fn une_erreur_du_disque_sur_le_manifeste_ne_renomme_rien() {
        let e = EntreeManifeste { cle: "ce_1".into(), revision: 1, taille: 1, sha256: SHA.into(), script: false, ce_min: None };
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join(MANIFESTE)).unwrap();
        let dit = std::sync::Mutex::new(0);
        let r = noter(d.path(), "ce_1-r1-x.CT", e.clone(), &|_| *dit.lock().unwrap() += 1);
        assert!(matches!(r, Err(Erreur::Disque(_))), "{r:?}");
        assert!(d.path().join(MANIFESTE).is_dir());
        assert!(!d.path().join(format!("{MANIFESTE}.illisible")).exists());
        assert_eq!(*dit.lock().unwrap(), 0);
        assert!(matches!(tables_posees(d.path()), Err(Erreur::Disque(_))));
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let d = tempfile::tempdir().unwrap();
            let f = d.path().join(MANIFESTE);
            std::fs::write(&f, b"{\"tables\":{}}").unwrap();
            // Ouvert sans partage : toute autre lecture échoue (comme un antivirus qui le tient).
            let verrou = std::fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
            let r = noter(d.path(), "ce_1-r1-x.CT", e, &|_| {});
            assert!(matches!(r, Err(Erreur::Disque(_))), "{r:?}");
            drop(verrou);
            assert_eq!(std::fs::read(&f).unwrap(), b"{\"tables\":{}}");
            assert!(!d.path().join(format!("{MANIFESTE}.illisible")).exists());
        }
    }

    #[test]
    fn deux_notes_en_meme_temps_ne_se_perdent_pas() {
        let d = tempfile::tempdir().unwrap();
        let fils: Vec<_> = (1..=8u64)
            .map(|i| {
                let dossier = d.path().to_path_buf();
                std::thread::spawn(move || {
                    let e = EntreeManifeste { cle: "ce_1".into(), revision: i, taille: 1, sha256: SHA.into(), script: false, ce_min: None };
                    noter(&dossier, &format!("ce_1-r{i}-x.CT"), e, &|_| {}).unwrap();
                })
            })
            .collect();
        for f in fils {
            f.join().unwrap();
        }
        assert_eq!(lire_manifeste(d.path()).unwrap().tables.len(), 8);
    }

    #[tokio::test]
    async fn une_nouvelle_revision_se_pose_a_cote_de_l_ancienne() {
        use httpmock::prelude::*;
        use sha2::Digest;
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(CT);
        });
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("tables");
        poser(&source(&m), &dossier, &kcd(), muet()).await.unwrap();
        let r2 = b"<CheatTable CheatEngineTableVersion=\"45\"/>";
        let sha2 = format!("{:x}", sha2::Sha256::digest(r2));
        let m2 = MockServer::start();
        m2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(r2);
        });
        let t2 = TableServie { revision: 2, taille: r2.len() as u64, sha256: sha2, ..kcd() };
        poser(&source(&m2), &dossier, &t2, muet()).await.unwrap();
        let mut l: Vec<(u64, bool)> = tables_posees(&dossier).unwrap().into_iter().map(|t| (t.revision, t.intacte)).collect();
        l.sort();
        assert_eq!(l, vec![(1, true), (2, true)], "l'ancienne révision reste, intacte");
        assert_eq!(std::fs::read(dossier.join("ce_1-r1-KingdomCome.CT")).unwrap(), CT);
    }

    #[tokio::test]
    async fn un_409_un_404_une_empreinte_ou_une_taille_fausses_ne_posent_rien() {
        use httpmock::prelude::*;
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("tables");
        // 409 : le texte propre, une seule demande (aucun nouvel essai).
        let m = MockServer::start();
        let refus = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(409).json_body(json!({"ok": false, "code": "table_changee", "detail": "abîmé"}));
        });
        let e = poser(&source(&m), &dossier, &kcd(), muet()).await.unwrap_err();
        assert!(matches!(e, Erreur::Conflit(_)) && e.to_string().contains("a changé sur son disque"), "{e}");
        refus.assert_hits(1);
        // 404.
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable", "detail": "introuvable"}));
        });
        assert!(matches!(poser(&source(&m), &dossier, &kcd(), muet()).await, Err(Erreur::Introuvable(_))));
        // Empreinte fausse : rien de gardé.
        let m = MockServer::start();
        let mut faux = CT.to_vec();
        faux[100] ^= 1;
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(faux.clone());
        });
        assert!(poser(&source(&m), &dossier, &kcd(), muet()).await.is_err());
        // Plus gros qu'annoncé : refusé (plafond = taille).
        let m = MockServer::start();
        let mut gros = CT.to_vec();
        gros.push(b' ');
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
            t.status(200).body(gros.clone());
        });
        assert!(poser(&source(&m), &dossier, &kcd(), muet()).await.is_err());
        // En-tête X-Sha256, ETag ou X-Revision d'une autre table : rien n'est écrit.
        for (nom, valeur) in [("x-sha256", "0".repeat(64)), ("etag", format!("\"{}\"", "0".repeat(64))), ("x-revision", "2".to_string())] {
            let m = MockServer::start();
            m.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier");
                t.status(200).header(nom, valeur.clone()).body(CT);
            });
            assert!(matches!(poser(&source(&m), &dossier, &kcd(), muet()).await, Err(Erreur::Conflit(_))), "{nom}");
        }
        assert!(!dossier.join("ce_1-r1-KingdomCome.CT").exists());
        assert!(tables_posees(&dossier).unwrap().is_empty());
        // Un refus servi : aucune demande du tout.
        let m = MockServer::start();
        let rien = m.mock(|w, t| {
            w.any_request();
            t.status(200).body(CT);
        });
        assert!(poser(&source(&m), &dossier, &TableServie { refus: Some("anti_triche".into()), ..kcd() }, muet()).await.is_err());
        rien.assert_hits(0);
    }

    #[tokio::test]
    async fn une_pose_interrompue_reprend_ou_elle_en_etait_avec_l_etag_servi() {
        use httpmock::prelude::*;
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("tables");
        std::fs::create_dir_all(&dossier).unwrap();
        // 1000 octets déjà reçus : la suite est demandée par Range, avec If-Range = l'ETag servi (guillemets compris).
        std::fs::write(dossier.join("ce_1-r1-KingdomCome.CT.part"), &CT[..1000]).unwrap();
        let m = MockServer::start();
        let suite = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/triche/tables/ce_1/fichier").header("range", "bytes=1000-").header("if-range", format!("\"{SHA}\""));
            t.status(206)
                .header("content-range", format!("bytes 1000-{}/{}", CT.len() - 1, CT.len()))
                .header("etag", format!("\"{SHA}\""))
                .header("x-sha256", SHA)
                .header("x-revision", "1")
                .body(&CT[1000..]);
        });
        poser(&source(&m), &dossier, &kcd(), muet()).await.unwrap();
        suite.assert_hits(1);
        assert_eq!(std::fs::read(dossier.join("ce_1-r1-KingdomCome.CT")).unwrap(), CT);
        assert_eq!(etag_attendu(&kcd()), format!("\"{SHA}\""));
    }
}
