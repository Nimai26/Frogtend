//! Les mods servis par Firehouse avec un fichier GitHub (contrat 1.19 ; ✅ Seb 19/10). Frogtend télécharge lui-même
//! (exception au « jamais sur Internet », limitée aux mods) et installe dans le dossier du jeu, après le oui de la
//! personne. Avis des experts (19/10) :
//! - le téléchargement n'utilise JAMAIS le client de Firehouse (son jeton partirait chez GitHub) : HTTPS seulement, au
//!   départ `github.com/<dépôt>/releases/download/…`, redirections seulement vers `*.githubusercontent.com` (relevé
//!   réel du 19/10 : `release-assets.githubusercontent.com`) ; la taille annoncée est un plafond EXACT ; l'empreinte
//!   est vérifiée quand elle est donnée (sinon : avertissement avant le oui, ✅ Seb 19/10) ; reprise d'un fichier coupé ;
//!   jamais une adresse (signée) dans un message ;
//! - l'archive est refusée en entier au premier chemin dangereux (« .. », absolu, « : », nom réservé de Windows, deux
//!   noms qui ne diffèrent que par la casse, lien) ; la décompression est plafonnée ;
//! - tout ce que le mod remplace est d'abord copié dans `<jeu>\Frogtend\mods\<clé>\remplaces\` ; chaque fichier est
//!   posé sous un autre nom puis renommé ; un MANIFESTE par mod (`<jeu>\Frogtend\mods\<clé>.json`) dit ce qui a été
//!   ajouté ou remplacé, pour désinstaller avec preuve : un fichier n'est retiré (ou l'original remis) que s'il n'a pas
//!   changé depuis la pose ; sinon il est gardé, et copié à l'abri.

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Décompressé au plus (une archive qui annoncerait plus est refusée sans rien écrire).
pub const DECOMPRESSE_MAX: u64 = 2 * 1024 * 1024 * 1024;

/// Un fichier de mod décrit par Firehouse (contrat 1.19), avec ce qu'il faut pour le télécharger et le poser.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FichierMod {
    pub nom: String,
    pub taille: u64,
    pub sha256: Option<String>,
    pub url: String,
    pub depot: String,
    pub tag: String,
    pub a_confirmer: bool,
    /// Sous-dossier du jeu où poser (`cible.dossier`, relatif et vérifié) ; vide : la racine.
    pub dossier: String,
}

impl FichierMod {
    /// Depuis la réponse de Firehouse : seulement `methode: "extraire"`, `cible.base: "jeu"`, une archive zip ou 7z, une
    /// taille, une adresse ; sinon `None` (Frogtend ne sait pas le poser sans risque : la page reste).
    pub fn depuis(v: &Value) -> Option<Self> {
        let texte = |k: &str| v[k].as_str().map(str::to_string);
        if v["methode"].as_str() != Some("extraire") || v["cible"]["base"].as_str() != Some("jeu") {
            return None;
        }
        let nom = texte("nom")?;
        let bas = nom.to_ascii_lowercase();
        if !bas.ends_with(".zip") && !bas.ends_with(".7z") {
            return None;
        }
        let dossier = match v["cible"]["dossier"].as_str().unwrap_or("") {
            "" => String::new(),
            d => crate::decompression::chemin_sur(d)?,
        };
        let sha256 = texte("sha256").filter(|s| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())).map(|s| s.to_ascii_lowercase());
        Some(FichierMod {
            nom,
            taille: v["taille"].as_u64().filter(|t| *t > 0)?,
            sha256,
            url: texte("url")?,
            depot: texte("depot")?,
            tag: texte("tag").unwrap_or_default(),
            a_confirmer: v["a_confirmer"].as_bool().unwrap_or(true),
            dossier,
        })
    }

    /// La clé stable de ce fichier de mod (dépôt, version, nom) : son manifeste et ses dossiers dans le jeu.
    pub fn cle(&self) -> String {
        use sha2::Digest;
        let h = sha2::Sha256::digest(format!("{}|{}|{}", self.depot, self.tag, self.nom).as_bytes());
        h.iter().take(8).map(|b| format!("{b:02x}")).collect()
    }

    /// Le nom du fichier téléchargé : sa clé, sa taille et le début de son empreinte (un fichier remplacé par l'auteur
    /// sous la même version n'a jamais le même nom : un téléchargement coupé n'est jamais complété avec un autre).
    pub fn nom_telechargement(&self) -> String {
        let sha: String = self.sha256.as_deref().unwrap_or("sans-empreinte").chars().take(16).collect();
        let ext = if self.nom.to_ascii_lowercase().ends_with(".7z") { "7z" } else { "zip" };
        format!("{}-{}-{sha}.{ext}", self.cle(), self.taille)
    }
}

/// L'adresse de départ admise : HTTPS, `github.com`, une release du dépôt annoncé.
pub fn adresse_admise(f: &FichierMod) -> bool {
    let Ok(u) = reqwest::Url::parse(&f.url) else { return false };
    let depot_sur = !f.depot.is_empty() && f.depot.split('/').count() == 2 && f.depot.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c));
    // Le chemin EXACT de la release annoncée : dépôt, version (tag) et nom du fichier (`Url::parse` normalise le chemin).
    let attendu = format!("/{}/releases/download/{}/{}", f.depot, f.tag, f.nom);
    let chemin = percent_decode(u.path());
    u.scheme() == "https" && u.host_str() == Some("github.com") && u.port().is_none() && depot_sur && !f.tag.is_empty() && chemin.eq_ignore_ascii_case(&attendu)
}

/// Un chemin d'adresse décodé (`%20` → espace), pour le comparer au nom annoncé.
fn percent_decode(p: &str) -> String {
    let b = p.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&p[i + 1..i + 3], 16) {
                o.push(v);
                i += 3;
                continue;
            }
        }
        o.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&o).to_string()
}

/// Un hôte où GitHub peut rediriger un fichier de release.
pub fn hote_admis(h: &str) -> bool {
    h == "github.com" || h.ends_with(".githubusercontent.com")
}

/// Suivre une redirection ? Seulement en HTTPS, vers GitHub, et 5 sauts au plus.
pub fn suivre_redirection(deja: usize, url: &reqwest::Url) -> bool {
    deja < 5 && url.scheme() == "https" && url.host_str().is_some_and(hote_admis)
}

fn client() -> Resultat<reqwest::Client> {
    reqwest::Client::builder()
        // Un FICHIER téléchargé : jamais décompressé au passage (taille, reprise et empreinte restent exactes).
        .no_gzip()
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(90))
        .user_agent(concat!("Frogtend/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|a| if suivre_redirection(a.previous().len(), a.url()) { a.follow() } else { a.stop() }))
        .build()
        .map_err(|_| Erreur::Reseau("Impossible de préparer la connexion.".into()))
}

/// Une erreur réseau dite en français, SANS adresse (signée après la redirection : jamais dans un message ni le
/// journal).
fn reseau(e: reqwest::Error) -> Erreur {
    let quoi = if e.is_timeout() {
        "le site du mod ne répond pas assez vite"
    } else if e.is_connect() {
        "impossible de joindre le site du mod (connexion Internet ?)"
    } else {
        "le téléchargement du mod a été interrompu"
    };
    Erreur::Reseau(format!("{} : réessaie.", quoi[..1].to_uppercase() + &quoi[1..]))
}

/// Télécharge le fichier d'un mod dans `cible` (reprise d'un `.part` déjà là) : jamais plus que la taille annoncée,
/// empreinte vérifiée quand elle est donnée. Rend la taille reçue.
pub async fn telecharger(f: &FichierMod, cible: &Path, progres: &(dyn Fn(u64, u64) + Send + Sync)) -> Resultat<u64> {
    if !adresse_admise(f) {
        return Err(Erreur::Refus("L'adresse de ce mod n'est pas une page de GitHub : Frogtend ne le télécharge pas.".into()));
    }
    telecharger_depuis(&client()?, &f.url, f.taille, true, f.sha256.as_deref(), cible, progres).await
}

/// Télécharge un fichier de Nexus (adresse donnée par son API, client sans clé) : Nexus ne donne que la taille arrondie
/// en Ko, qui sert de PLAFOND ; jamais de reprise (pas d'empreinte). Rend la taille reçue.
pub async fn telecharger_plafonne(c: &reqwest::Client, url: &str, plafond: u64, cible: &Path, progres: &(dyn Fn(u64, u64) + Send + Sync)) -> Resultat<u64> {
    telecharger_depuis(c, url, plafond, false, None, cible, progres).await
}

/// Le cœur du téléchargement (l'adresse déjà admise ; séparé pour les tests). `exacte` : `taille` est la taille exacte
/// du fichier ; sinon c'est un plafond.
async fn telecharger_depuis(c: &reqwest::Client, url: &str, taille: u64, exacte: bool, sha256: Option<&str>, cible: &Path, progres: &(dyn Fn(u64, u64) + Send + Sync)) -> Resultat<u64> {
    if let Some(p) = cible.parent() {
        std::fs::create_dir_all(p)?;
    }
    let part = PathBuf::from(format!("{}.part", cible.to_string_lossy()));
    let mut debut = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    // Sans empreinte, rien ne prouverait qu'un début gardé vient du même fichier (l'auteur peut le remplacer sous la
    // même version) : jamais de reprise, on repart de zéro.
    if debut >= taille || sha256.is_none() || !exacte {
        let _ = std::fs::remove_file(&part);
        debut = 0;
    }
    let mut req = c.get(url);
    if debut > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={debut}-"));
    }
    let mut rep = req.send().await.map_err(reseau)?;
    let statut = rep.status().as_u16();
    let reprise = match statut {
        206 if debut > 0 => true,
        200 => false,
        416 => {
            let _ = std::fs::remove_file(&part);
            return Err(Erreur::Reseau("Le téléchargement du mod doit repartir de zéro : réessaie.".into()));
        }
        300..=399 => return Err(Erreur::Refus("Le site du mod renvoie vers une adresse non admise : Frogtend ne suit pas.".into())),
        _ => return Err(Erreur::Serveur(format!("Le site du mod a répondu {statut}."))),
    };
    // Une reprise doit continuer EXACTEMENT où on en était, sur un fichier de la taille annoncée.
    if reprise {
        let plage = rep.headers().get(reqwest::header::CONTENT_RANGE).and_then(|v| v.to_str().ok()).unwrap_or("");
        if !plage.starts_with(&format!("bytes {debut}-")) || !plage.ends_with(&format!("/{taille}")) {
            let _ = std::fs::remove_file(&part);
            return Err(Erreur::Reseau("Le téléchargement du mod doit repartir de zéro : réessaie.".into()));
        }
    }
    let deja = if reprise { debut } else { 0 };
    if rep.content_length().is_some_and(|n| if exacte { n + deja != taille } else { n > taille }) {
        return Err(Erreur::Serveur("Le fichier du mod n'a pas la taille annoncée : il n'est pas téléchargé.".into()));
    }
    let mut sortie = std::fs::OpenOptions::new().create(true).write(true).append(reprise).truncate(!reprise).open(&part)?;
    let mut recus = deja;
    while let Some(m) = rep.chunk().await.map_err(reseau)? {
        recus += m.len() as u64;
        if recus > taille {
            drop(sortie);
            let _ = std::fs::remove_file(&part);
            return Err(Erreur::Serveur("Le fichier du mod est plus gros qu'annoncé : il n'est pas gardé.".into()));
        }
        sortie.write_all(&m)?;
        progres(recus, taille);
    }
    sortie.flush()?;
    drop(sortie);
    if !exacte && recus == 0 {
        let _ = std::fs::remove_file(&part);
        return Err(Erreur::Serveur("Le fichier du mod est vide : il n'est pas gardé.".into()));
    }
    if exacte && recus != taille {
        return Err(Erreur::Reseau("Le téléchargement du mod s'est arrêté avant la fin : il reprendra où il en était.".into()));
    }
    if let Some(attendue) = sha256 {
        let calculee = crate::sauvegarde::empreinte(&part)?;
        if !calculee.eq_ignore_ascii_case(attendue) {
            let _ = std::fs::remove_file(&part);
            return Err(Erreur::Conflit("Le fichier du mod ne correspond pas à son empreinte : rien n'est installé. Firehouse relit la liste chaque jour : réessaie demain.".into()));
        }
    }
    std::fs::rename(&part, cible)?;
    Ok(recus)
}

/// Un fichier de l'archive : son chemin relatif sûr (séparateur `/`) et sa taille annoncée.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entree {
    pub chemin: String,
    pub taille: u64,
}

/// Un nom réservé de Windows (« CON », « nul.txt », « COM1 »…) ou terminé par un point ou une espace.
pub(crate) fn nom_reserve(partie: &str) -> bool {
    let base = partie.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let reserves = ["CON", "PRN", "AUX", "NUL"];
    reserves.contains(&base.as_str())
        || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.as_bytes()[3].is_ascii_digit())
        || partie.ends_with('.')
        || partie.ends_with(' ')
}

/// Entrées d'une archive au plus.
const ENTREES_MAX: usize = 100_000;

/// Un chemin (relatif au jeu) qui tombe dans le dossier de Frogtend du jeu.
fn dans_frogtend(chemin: &str) -> bool {
    chemin.split('/').next().is_some_and(|p| p.eq_ignore_ascii_case("frogtend"))
}

/// Le format d'une archive de mod, d'après ses premiers octets (jamais d'après son nom).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FormatMod {
    Zip,
    SeptZ,
    /// M2c-prépa : lu par UnRAR dans un Frogtend enfant (`lecteur_rar`).
    Rar,
}

pub fn format_mod(archive: &Path) -> Option<FormatMod> {
    let mut t = [0u8; 6];
    std::fs::File::open(archive).and_then(|mut f| f.read_exact(&mut t)).ok()?;
    if t[..4] == *b"PK\x03\x04" {
        Some(FormatMod::Zip)
    } else if t == [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C] {
        Some(FormatMod::SeptZ)
    } else if crate::lecteur_rar::est_un_rar(archive) {
        Some(FormatMod::Rar)
    } else {
        None
    }
}

/// Ce qu'on dit d'un fichier qui n'est ni un zip, ni un 7z, ni un .rar.
pub const FORMAT_INCONNU: &str = "Ce fichier n'est ni un .zip, ni un .7z, ni un .rar : Frogtend ne sait pas le poser. Choisis un autre fichier sur la page du mod s'il y en a un, ou installe-le à la main.";

/// Un .rar par l'ancienne voie (GitHub, lien nxm) : pas encore (M2c-prépa).
pub const RAR_PAS_PAR_CE_CHEMIN: &str = "Archive .rar : pas encore prise en charge par ce chemin.";

/// Une entrée brute d'une archive (zip, 7z ou rar), avant les règles de Frogtend.
struct Brute {
    nom: String,
    taille: u64,
    dossier: bool,
    lien: bool,
}

fn brutes(archive: &Path) -> Resultat<Vec<Brute>> {
    let trop = || Erreur::Refus("L'archive du mod contient bien trop de fichiers : rien n'est installé.".into());
    match format_mod(archive) {
        Some(FormatMod::Zip) => {
            let mut z = zip::ZipArchive::new(std::fs::File::open(archive)?).map_err(|e| Erreur::Disque(format!("Archive du mod illisible ({e}).")))?;
            if z.len() > ENTREES_MAX {
                return Err(trop());
            }
            (0..z.len())
                .map(|i| {
                    let e = z.by_index_raw(i).map_err(|e| Erreur::Disque(format!("Archive du mod abîmée ({e}).")))?;
                    Ok(Brute { nom: e.name().to_string(), taille: e.size(), dossier: e.is_dir(), lien: e.is_symlink() })
                })
                .collect()
        }
        Some(f @ (FormatMod::SeptZ | FormatMod::Rar)) => {
            // Lu par un Frogtend enfant (`sept_z`, `lecteur_rar` : une archive piégée ne peut pas fermer Frogtend).
            let l = if f == FormatMod::Rar { crate::lecteur_rar::lister(archive)? } else { crate::sept_z::lister(archive)? };
            if l.len() > ENTREES_MAX {
                return Err(trop());
            }
            let mut r = Vec::new();
            for e in l {
                // Une entrée « à supprimer » (7z de mise à jour) ne porte aucune donnée : ignorée, Frogtend ne supprime
                // jamais rien sur l'ordre d'une archive. (sevenz-rust 0.6.1 marque même ainsi, à tort, les dossiers
                // ET les fichiers vides qu'il écrit : `write_file_anti_items` inverse le drapeau. Un fichier vide
                // d'une telle archive est donc omis ; les archives de 7-Zip ne sont pas touchées.)
                if e.anti {
                    continue;
                }
                // Une entrée sans nom (le dossier racine de certains outils) est ignorée si elle ne porte rien.
                if e.nom.is_empty() && (e.dossier || !e.flux || e.taille == 0) {
                    continue;
                }
                r.push(Brute { lien: e.est_un_lien(), nom: e.nom, taille: e.taille, dossier: e.dossier });
            }
            Ok(r)
        }
        None => Err(Erreur::Refus(FORMAT_INCONNU.into())),
    }
}

/// Les fichiers d'une archive de mod (zip ou 7z), refusée EN ENTIER au premier chemin dangereux ; plafond de taille.
pub fn lister(archive: &Path) -> Resultat<Vec<Entree>> {
    lister_plafonne(archive, DECOMPRESSE_MAX)
}

/// `lister`, avec un plafond de taille décompressée choisi par l'appelant (un mod Switch : la taille annoncée par
/// Firehouse, son archive n'étant jamais compressée).
pub fn lister_plafonne(archive: &Path, plafond: u64) -> Resultat<Vec<Entree>> {
    let mut l: Vec<Entree> = Vec::new();
    let mut vus = std::collections::HashSet::new();
    let mut total = 0u64;
    for e in brutes(archive)? {
        let dangereux = || Erreur::Refus(format!("L'archive du mod contient un chemin dangereux ({}) : rien n'est installé.", e.nom));
        if e.lien {
            return Err(dangereux());
        }
        let chemin = crate::decompression::chemin_sur(&e.nom).ok_or_else(dangereux)?;
        // Jamais dans le dossier de Frogtend du jeu (ses manifestes et ses copies de sauvegarde).
        if chemin.split('/').any(nom_reserve) || dans_frogtend(&chemin) {
            return Err(dangereux());
        }
        if e.dossier {
            continue;
        }
        // Deux noms qui ne diffèrent que par la casse : un seul fichier sous Windows.
        if !vus.insert(chemin.to_lowercase()) {
            return Err(dangereux());
        }
        total = total.saturating_add(e.taille);
        if total > plafond {
            return Err(Erreur::Refus("L'archive du mod est démesurée une fois décompressée : rien n'est installé.".into()));
        }
        l.push(Entree { chemin, taille: e.taille });
    }
    if l.is_empty() {
        return Err(Erreur::Refus("L'archive du mod est vide.".into()));
    }
    // M2c : un fichier qui porte le nom d'un DOSSIER d'un autre fichier (« a » et « a/b ») : refusé (un lien glissé
    // sous ce nom ferait écrire ailleurs).
    for e in &l {
        let mut prefixe = String::new();
        for partie in e.chemin.split('/').collect::<Vec<_>>().iter().rev().skip(1).rev() {
            if !prefixe.is_empty() {
                prefixe.push('/');
            }
            prefixe.push_str(&partie.to_lowercase());
            if vus.contains(&prefixe) {
                return Err(Erreur::Refus(format!("L'archive du mod contient un chemin dangereux ({}) : rien n'est installé.", e.chemin)));
            }
        }
    }
    Ok(l)
}

/// Le seul dossier à la racine de l'archive, s'il contient tout (« MonMod/… »).
pub fn racine_unique(entrees: &[Entree]) -> Option<String> {
    let premiere = entrees.first()?.chemin.split_once('/')?.0.to_string();
    entrees.iter().all(|e| e.chemin.starts_with(&format!("{premiere}/"))).then_some(premiere)
}

/// M2c-prépa : la racine « dossier du jeu » (la seule avant M2c ; celle des anciens manifestes).
pub const RACINE_JEU: &str = "jeu";
/// M2c-prépa (accord de Seb, 03/12) : `Documents\My Games\`, résolu par Frogtend (dossier connu de Windows, OneDrive
/// compris) ; la seule écriture permise hors du dossier du jeu.
pub const RACINE_MY_GAMES: &str = "documents_my_games";

/// M2c (contrat 1.62 § 4 bis, décision de Seb du 04/12) : `AppData\Local\`, résolu par Frogtend (dossier connu de
/// Windows) ; SEULEMENT pour le fichier d'activation (ex. `Skyrim Special Edition/plugins.txt`), JAMAIS une destination
/// de pose.
pub const RACINE_APPDATA_LOCAL: &str = "appdata_local";

/// Une base FERMÉE (jeu, `Documents\My Games`, `AppData\Local`) ?
pub fn racine_connue(r: &str) -> bool {
    r == RACINE_JEU || r == RACINE_MY_GAMES || r == RACINE_APPDATA_LOCAL
}

/// Une base où un mod peut POSER des fichiers (jamais `AppData\Local`).
pub fn base_de_pose(r: &str) -> bool {
    r == RACINE_JEU || r == RACINE_MY_GAMES
}

/// Hors du dossier du jeu, un fichier est toujours dans un sous-dossier de la base (au moins deux composants), jamais à
/// la racine même de « My Games » ou d'« AppData\Local ».
fn profondeur_sure(racine: &str, c: &str) -> bool {
    racine == RACINE_JEU || c.split('/').count() >= 2
}

fn racine_jeu() -> String {
    RACINE_JEU.into()
}

/// Une ligne du manifeste : un fichier posé par le mod.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    /// Relatif à sa racine (le dossier du jeu, ou `Documents\My Games`), séparateur `/`.
    pub chemin: String,
    /// `ajoute` (n'existait pas) ou `remplace` (l'original est dans `remplaces\`).
    pub sorte: String,
    pub sha256_pose: String,
    /// L'empreinte de l'original remplacé (une désinstallation reprise après une coupure reconnaît un original déjà
    /// remis, au lieu de le croire modifié par la personne).
    #[serde(default)]
    pub sha256_origine: Option<String>,
    /// M2c-prépa : `jeu` ou `documents_my_games` (un ancien manifeste, sans ce champ : `jeu`).
    #[serde(default = "racine_jeu")]
    pub racine: String,
}

/// Un dossier créé par un mod hors du dossier du jeu (retiré s'il redevient vide).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DossierPose {
    pub racine: String,
    pub chemin: String,
}

/// Le manifeste d'un mod installé (`<jeu>\Frogtend\mods\<clé>.json`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Manifeste {
    pub cle: String,
    pub mod_nom: String,
    pub fichier: String,
    pub depot: String,
    pub tag: String,
    pub sha256_archive: String,
    pub pose_le: String,
    /// `en_cours` pendant la pose (une pose interrompue se défait), puis `installe`.
    pub etat: String,
    pub fichiers: Vec<Pose>,
    /// Les dossiers créés par le mod dans le dossier du jeu (retirés à la désinstallation s'ils sont vides).
    pub dossiers: Vec<String>,
    /// Un jeu Steam (lot B3) : la version du jeu (`buildid` de son appmanifest) quand le mod a été posé. Une autre
    /// version ensuite = Steam a mis le jeu à jour, et le mod a pu être défait.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_buildid: Option<String>,
    /// M2c-prépa : les dossiers créés hors du dossier du jeu (`Documents\My Games`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dossiers_hors_jeu: Vec<DossierPose>,
    /// M2c-prépa : la ligne d'activation écrite par Frogtend (la seule qu'il retirera).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activation: Option<crate::mods_activation::ActivationPosee>,
    /// M2c-prépa (contrat 1.62) : les révisions du savoir et du plan, et la version du jeu, notées à la pose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_savoir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_plan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_jeu: Option<String>,
    /// M2c-prépa : le chemin absolu RÉSOLU de chaque racine à la pose (`documents_my_games` : il ne doit pas avoir
    /// changé au retrait — une redirection OneDrive modifiée).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub bases: std::collections::BTreeMap<String, String>,
    /// M2c (contrat 1.62) : le mod de Nexus posé, en clair (domaine, mod, fichier) — les prérequis se reconnaissent par
    /// eux, jamais par le nom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domaine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<u64>,
    /// M2c : le texte `sauvegardes` du savoir à la pose (ce que le retrait peut faire aux parties en cours).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sauvegardes: Option<String>,
    /// M3a (contrat 1.63) : ce manifeste est celui d'un OUTIL posé par Frogtend (REFramework…), pas d'un mod.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outil: Option<crate::mods_outils::OutilPose>,
    /// M3a : les outils (clés du registre) que ce mod exige ; le retrait d'un outil est refusé tant qu'un mod l'exige.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outils_requis: Vec<String>,
    /// M3a : les clés écrites par `ini_cle` (valeur d'avant ou « absente », valeur posée) ; retirées une à une, jamais
    /// en remettant le fichier entier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ini: Vec<crate::mods_outils::IniPosee>,
    /// M3a : les gestes à faire à la main (`plan.a_la_main`) : le mod est « posé, à activer ».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub a_activer: Vec<String>,
}

/// Le dossier de Frogtend pour les mods d'un jeu (dans le jeu : « pas de pieuvre »). Un jeu de BOUTIQUE garde le sien
/// dans les données de Frogtend (`installes_dans`, `installer_dans`, `desinstaller_dans` : le paramètre `garde`).
pub fn dossier_mods(jeu: &Path) -> PathBuf {
    jeu.join("Frogtend").join("mods")
}

/// Un chemin relatif sûr, tel quel (jamais normalisé en silence) : sans `..`, lecteur, nom réservé ; jamais dans le
/// dossier de Frogtend du jeu pour la racine `jeu`.
fn chemin_relatif_sur(racine: &str, c: &str) -> bool {
    crate::decompression::chemin_sur(c).as_deref() == Some(c) && !c.split('/').any(nom_reserve) && !(racine == RACINE_JEU && dans_frogtend(c))
}

/// Un manifeste qu'on peut croire : sa clé (16 hexadécimaux) est celle de son nom de fichier, chaque chemin et chaque
/// dossier est un chemin relatif sûr (hors du dossier de Frogtend), chaque sorte et chaque racine est connue. Sinon il
/// n'existe pas pour Frogtend (un faux manifeste ne fera jamais effacer quoi que ce soit).
fn manifeste_sain(m: &Manifeste, nom_fichier: &str) -> bool {
    // Un FICHIER hors du jeu est toujours sous un sous-dossier de sa base (au moins deux composants), jamais à la racine
    // même de « My Games » ou d'« AppData\Local » (comme `verifier_racines`). Un DOSSIER créé peut être ce sous-dossier
    // lui-même. `appdata_local` (M2c) : SEULEMENT pour le fichier d'activation, jamais pour un fichier posé.
    let fichier_sur = |racine: &str, c: &str| racine_connue(racine) && chemin_relatif_sur(racine, c) && profondeur_sure(racine, c);
    let pose_sure = |racine: &str, c: &str| base_de_pose(racine) && fichier_sur(racine, c);
    let activation_saine = m.activation.as_ref().is_none_or(|a| {
        fichier_sur(&a.racine, &a.chemin) && (a.format == "ini_liste" || a.format == "liste_texte") && a.lignes.iter().all(|l| !l.is_empty() && !l.contains(['\r', '\n']))
    });
    m.cle.len() == 16
        && m.cle.chars().all(|c| c.is_ascii_hexdigit())
        && nom_fichier == format!("{}.json", m.cle)
        && m.bases.keys().all(|r| racine_connue(r))
        && m.fichiers.iter().all(|p| pose_sure(&p.racine, &p.chemin) && (p.sorte == "ajoute" || p.sorte == "remplace"))
        && m.dossiers.iter().all(|d| chemin_relatif_sur(RACINE_JEU, d))
        && m.dossiers_hors_jeu.iter().all(|d| base_de_pose(&d.racine) && d.racine != RACINE_JEU && chemin_relatif_sur(&d.racine, &d.chemin))
        && activation_saine
        // M3a : les clés écrites (un fichier sûr d'une base de pose, une clé et un séparateur sur une ligne), les outils.
        && m.ini.iter().all(|i| {
            let une_ligne = |t: &str| !t.contains(['\r', '\n']);
            pose_sure(&i.racine, &i.chemin)
                && !i.cle.is_empty()
                && !i.separateur.is_empty()
                && une_ligne(&i.cle)
                && une_ligne(&i.separateur)
                && une_ligne(&i.valeur_posee)
                && i.valeur_avant.as_deref().is_none_or(une_ligne)
        })
        && m.outils_requis.iter().all(|c| crate::mods_outils::cle_outil_sure(c))
        && m.outil.as_ref().is_none_or(|o| crate::mods_outils::cle_outil_sure(&o.cle) && m.cle == crate::mods_outils::cle_manifeste_outil(&o.cle))
}

/// Les mods installés dans ce jeu (manifestes lus, plafonnés, vérifiés ; un manifeste illisible ou douteux est ignoré).
pub fn installes(jeu: &Path) -> Vec<Manifeste> {
    installes_dans(&dossier_mods(jeu))
}

/// `installes`, d'après le dossier de garde des mods (`garde`).
pub fn installes_dans(garde: &Path) -> Vec<Manifeste> {
    let Ok(l) = std::fs::read_dir(garde) else { return Vec::new() };
    let mut r: Vec<Manifeste> = l
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter(|e| e.metadata().is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024))
        .filter_map(|e| {
            let m = serde_json::from_slice::<Manifeste>(&std::fs::read(e.path()).ok()?).ok()?;
            manifeste_sain(&m, &e.file_name().to_string_lossy()).then_some(m)
        })
        .collect();
    r.sort_by(|a, b| a.mod_nom.cmp(&b.mod_nom));
    r
}

fn ecrire_manifeste(garde: &Path, m: &Manifeste) -> Resultat<()> {
    let f = garde.join(format!("{}.json", m.cle));
    let tmp = garde.join(format!("{}.json.tmp", m.cle));
    std::fs::create_dir_all(garde)?;
    std::fs::write(&tmp, serde_json::to_vec_pretty(m).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

/// Copie un fichier sous un nom provisoire puis le renomme (jamais un fichier à moitié écrit à sa place).
fn poser_fichier(source: &Path, cible: &Path) -> Resultat<()> {
    let tmp = PathBuf::from(format!("{}.frogtend-tmp", cible.to_string_lossy()));
    std::fs::copy(source, &tmp)?;
    std::fs::rename(&tmp, cible).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(())
}

/// Où le mod va : le dossier du jeu (ou un sous-dossier vérifié), sans lien ni jonction sur le chemin.
fn dossier_cible(jeu: &Path, sous: &str) -> Resultat<(PathBuf, String)> {
    let sous = if sous.is_empty() { String::new() } else { crate::decompression::chemin_sur(sous).ok_or_else(|| Erreur::Refus("Dossier du mod inattendu.".into()))? };
    if dans_frogtend(&sous) {
        return Err(Erreur::Refus("Dossier du mod inattendu.".into()));
    }
    let cible = if sous.is_empty() { jeu.to_path_buf() } else { jeu.join(&sous) };
    if crate::garde::lien_entre(jeu, &cible) {
        return Err(Erreur::Refus("Le dossier du jeu passe par un lien : Frogtend n'y pose pas de mod.".into()));
    }
    Ok((cible, sous))
}

/// Retire le dossier de travail d'une installation tant qu'elle n'est pas engagée (aucun fichier du jeu touché).
struct Nettoyage {
    dossier: PathBuf,
    actif: bool,
}

impl Drop for Nettoyage {
    fn drop(&mut self) {
        if self.actif {
            let _ = std::fs::remove_dir_all(&self.dossier);
        }
    }
}

/// Le résumé d'une installation.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Bilan {
    pub ajoutes: usize,
    pub remplaces: usize,
    pub identiques: usize,
}

/// Où sont gardés les originaux remplacés d'une racine (`remplaces` pour le jeu, comme avant M2c).
fn dossier_remplaces(travail: &Path, racine: &str) -> PathBuf {
    if racine == RACINE_JEU {
        travail.join("remplaces")
    } else {
        travail.join(format!("remplaces-{racine}"))
    }
}

/// Où sont copiés les fichiers modifiés par la personne d'une racine (`gardes` pour le jeu, comme avant M2c).
fn dossier_gardes(travail: &Path, racine: &str) -> PathBuf {
    if racine == RACINE_JEU {
        travail.join("gardes")
    } else {
        travail.join(format!("gardes-{racine}"))
    }
}

/// La copie du fichier d'activation, prise AVANT de le modifier.
fn copie_activation(travail: &Path) -> PathBuf {
    travail.join("activation").join("avant")
}

/// Un dossier de mod qui garde quelque chose de précieux (originaux, fichiers de la personne, copie d'activation) :
/// jamais effacé.
fn a_garder(travail: &Path) -> bool {
    std::fs::read_dir(travail).is_ok_and(|l| {
        l.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("remplaces") || n.starts_with("gardes") || n == "activation"
        })
    })
}

/// Les restes d'une pose arrêtée net (Frogtend fermé pendant l'extraction : le nettoyage n'a pas pu passer) : dans
/// chaque dossier de mod SANS manifeste, seulement `brut` et `contenu` (des copies de l'archive, refaites à la pose).
/// Jamais `remplaces` ni `gardes`.
fn ranger_les_restes(garde: &Path) {
    let Ok(l) = std::fs::read_dir(garde) else { return };
    for e in l.flatten() {
        let nom = e.file_name().to_string_lossy().to_string();
        let cle_seule = nom.len() == 16 && nom.chars().all(|c| c.is_ascii_hexdigit());
        if !cle_seule || !e.file_type().is_ok_and(|t| t.is_dir()) || garde.join(format!("{nom}.json")).exists() {
            continue;
        }
        for reste in ["brut", "contenu"] {
            let _ = std::fs::remove_dir_all(e.path().join(reste));
        }
    }
}

/// D'où viennent les fichiers d'un mod pendant la pose.
enum SourceMod {
    Zip(Box<zip::ZipArchive<std::fs::File>>, std::collections::HashMap<String, usize>),
    /// Le dossier où le 7z ou le .rar a été décompressé par l'enfant.
    Dossier(PathBuf),
}

impl SourceMod {
    /// Range le fichier `e` en `vers` ; rend sa taille (au plus `e.taille + 1` : au-delà, c'est déjà faux).
    fn poser(&mut self, e: &Entree, vers: &Path) -> Resultat<u64> {
        match self {
            SourceMod::Zip(z, index) => {
                let i = *index.get(&e.chemin).ok_or_else(|| Erreur::Disque(format!("Fichier introuvable dans l'archive : {}.", e.chemin)))?;
                let mut entree = z.by_index(i).map_err(|_| Erreur::Disque(format!("Fichier illisible dans l'archive : {}.", e.chemin)))?;
                let mut sortie = std::fs::File::create(vers)?;
                Ok(std::io::copy(&mut (&mut entree).take(e.taille + 1), &mut sortie)?)
            }
            SourceMod::Dossier(brut) => {
                // Vérifier le résultat, pas le retour : un vrai fichier (jamais un lien), de la taille annoncée.
                let de = brut.join(&e.chemin);
                let m = std::fs::symlink_metadata(&de).map_err(|_| Erreur::Disque(format!("Fichier absent après la décompression : {}.", e.chemin)))?;
                if !m.is_file() || crate::garde::lien_entre(brut, &de) || crate::mods_vortex::liens(&de).is_some_and(|n| n >= 2) {
                    return Err(Erreur::Refus(format!("L'archive du mod contient un chemin dangereux ({}) : rien n'est installé.", e.chemin)));
                }
                std::fs::rename(&de, vers)?;
                Ok(m.len())
            }
        }
    }
}

/// Les racines où un mod peut écrire : le dossier du jeu, `Documents\My Games` quand Frogtend l'a trouvé, et (M2c,
/// fichier d'activation seulement) `AppData\Local`.
#[derive(Debug, Clone, PartialEq)]
pub struct Racines {
    pub jeu: PathBuf,
    pub documents_my_games: Option<PathBuf>,
    pub appdata_local: Option<PathBuf>,
}

impl Racines {
    /// Le dossier du jeu seulement (les poses d'avant M2c).
    pub fn seulement_jeu(jeu: &Path) -> Self {
        Racines { jeu: jeu.to_path_buf(), documents_my_games: None, appdata_local: None }
    }

    /// Le dossier du jeu, `Documents\My Games` et `AppData\Local` résolus par Windows (jamais dans un test).
    pub fn du_systeme(jeu: &Path) -> Self {
        Racines { jeu: jeu.to_path_buf(), documents_my_games: dossier_documents().map(|d| d.join("My Games")), appdata_local: dossier_appdata_local() }
    }

    /// Le dossier d'une racine ; une racine inconnue, ou introuvable sur ce PC : refusée.
    pub fn base(&self, racine: &str) -> Resultat<&Path> {
        match racine {
            RACINE_JEU => Ok(&self.jeu),
            RACINE_MY_GAMES => self
                .documents_my_games
                .as_deref()
                .ok_or_else(|| Erreur::Refus("Le dossier « Documents » de Windows est introuvable : Frogtend n'y touche pas.".into())),
            RACINE_APPDATA_LOCAL => self
                .appdata_local
                .as_deref()
                .ok_or_else(|| Erreur::Refus("Le dossier « AppData\\Local » de Windows est introuvable : Frogtend n'y touche pas.".into())),
            _ => Err(Erreur::Refus("Ce mod vise un dossier que Frogtend ne connaît pas : rien n'est fait.".into())),
        }
    }

    /// `base`, contrôlée : hors du dossier du jeu, ni la base (`My Games`, `AppData\Local`) ni son parent (`Documents`,
    /// `AppData`) ne sont un lien ou une jonction (`garde::lien_entre` ne regarde que ce qui est strictement EN DESSOUS).
    /// Le dossier du jeu garde la règle d'avant M2c (seulement en dessous), pour ne rien changer aux poses existantes.
    pub fn base_sure(&self, racine: &str) -> Resultat<&Path> {
        let b = self.base(racine)?;
        if racine != RACINE_JEU && (crate::garde::est_un_lien(b) || b.parent().is_some_and(crate::garde::est_un_lien)) {
            return Err(Erreur::Refus("Un dossier de Windows visé par ce mod (« Documents » ou « AppData ») passe par un lien ou une jonction : Frogtend n'y touche pas.".into()));
        }
        Ok(b)
    }
}

/// Le même dossier ? (casse et forme du chemin ignorées, comme Windows.)
fn meme_dossier(a: &Path, b: &Path) -> bool {
    match (crate::garde::cle(a), crate::garde::cle(b)) {
        (Some(x), Some(y)) => x.trim_end_matches('\\') == y.trim_end_matches('\\'),
        _ => false,
    }
}

/// Le dossier « Documents » de la personne, demandé à Windows (`SHGetKnownFolderPath(FOLDERID_Documents)` : suit une
/// redirection vers OneDrive) ; jamais un chemin écrit en dur. Jamais dans un test (les vrais Documents ne sont pas
/// touchés) : `None`.
pub fn dossier_documents() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
        // SAFETY: appel Win32 documenté ; la chaîne rendue est copiée puis libérée par CoTaskMemFree, une seule fois.
        unsafe {
            let p = SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).ok()?;
            let s = p.to_string().ok();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
            s.map(PathBuf::from).filter(|d| d.is_dir())
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// M2c : le dossier « AppData\Local » de la personne, demandé à Windows (`SHGetKnownFolderPath(FOLDERID_LocalAppData)`) ;
/// jamais un chemin écrit en dur. Jamais dans un test (le vrai AppData n'est pas touché) : `None`.
pub fn dossier_appdata_local() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
        // SAFETY: appel Win32 documenté ; la chaîne rendue est copiée puis libérée par CoTaskMemFree, une seule fois.
        unsafe {
            let p = SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None).ok()?;
            let s = p.to_string().ok();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
            s.map(PathBuf::from).filter(|d| d.is_dir())
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Un fichier de l'archive et où il va : sa racine et son chemin relatif à elle.
#[derive(Debug, Clone, PartialEq)]
pub struct Cible {
    pub entree: Entree,
    pub racine: String,
    pub chemin: String,
}

/// L'activation demandée pour une pose, déjà RÉSOLUE (racine de base et chemin relatif à elle). M2c : une valeur par
/// action `activer` du plan, toutes écrites en UNE fois dans le même fichier.
#[derive(Debug, Clone, PartialEq)]
pub struct ActivationCible {
    pub racine: String,
    pub chemin: String,
    pub format: crate::mods_activation::Format,
    pub valeurs: Vec<String>,
}

/// M3a : une clé `ini_cle` RÉSOLUE (base de pose et chemin relatif à elle, revérifiés).
#[derive(Debug, Clone, PartialEq)]
pub struct IniCible {
    pub racine: String,
    pub chemin: String,
    pub ic: crate::mods_outils::IniCle,
}

/// M3a : la même clé (même fichier, même clé) qu'une autre déjà notée ?
fn meme_cle(a: &crate::mods_outils::IniPosee, racine: &str, chemin: &str, cle: &str) -> bool {
    a.racine == racine && a.chemin.eq_ignore_ascii_case(chemin) && a.cle == cle
}

/// M3a : la clé `p` du manifeste `cle_mod` est-elle AUSSI exigée par un autre mod posé (elle part avec le dernier) ?
fn cle_ini_partagee(garde: &Path, cle_mod: &str, p: &crate::mods_outils::IniPosee) -> bool {
    installes_dans(garde).iter().any(|m| m.cle != cle_mod && m.ini.iter().any(|x| meme_cle(x, &p.racine, &p.chemin, &p.cle)))
}

/// M3a : le retrait des clés d'un manifeste, calculé À BLANC (rien n'est écrit) : par fichier, son empreinte lue et ce
/// qu'il deviendra (toutes ses clés retirées à la suite, en mémoire), et le nombre de clés laissées faute de pouvoir les
/// remettre (ligne disparue ou valeur changée : rien n'y sera touché). Une clé encore exigée par un autre mod est laissée
/// sans être comptée. Refusé (rien n'est touché) : un fichier qui passe par un lien, partagé (lien dur) ou en lecture
/// seule.
pub(crate) struct RetraitIni {
    fichiers: Vec<(PathBuf, Option<String>, FinIni)>,
    pub laissees: usize,
}

/// Ce que devient un fichier de réglages au retrait.
enum FinIni {
    Inchange,
    Ecrire(Vec<u8>),
    Supprimer,
}

impl RetraitIni {
    /// Un fichier créé par Frogtend sera retiré : sa copie est gardée.
    fn copie_gardee(&self) -> bool {
        self.fichiers.iter().any(|(_, _, f)| matches!(f, FinIni::Supprimer))
    }
}

fn sha_octets(o: &[u8]) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(o))
}

fn preparer_retrait_ini(racines: &Racines, garde: &Path, m: &Manifeste) -> Resultat<RetraitIni> {
    use crate::mods_outils::IniRetrait;
    let mut r = RetraitIni { fichiers: Vec::new(), laissees: 0 };
    // Par fichier : son chemin, son empreinte lue, son contenu en cours, « à retirer ».
    #[allow(clippy::type_complexity)]
    let mut courants: Vec<(PathBuf, Option<String>, Option<Vec<u8>>, bool)> = Vec::new();
    for p in &m.ini {
        if cle_ini_partagee(garde, &m.cle, p) {
            continue;
        }
        let b = racines.base_sure(&p.racine)?;
        let f = b.join(&p.chemin);
        if crate::garde::lien_entre(b, &f) || crate::garde::est_un_lien(&f) || crate::mods_vortex::liens(&f).is_some_and(|n| n >= 2) {
            return Err(code(
                "lecture_seule",
                Erreur::Refus("Le fichier de réglages de l'outil passe par un lien (ou est partagé avec un autre dossier) : Frogtend n'y touche pas. Rien n'est retiré.".into()),
            ));
        }
        if std::fs::metadata(&f).is_ok_and(|x| x.permissions().readonly()) {
            return Err(code("lecture_seule", Erreur::Refus("Le fichier de réglages de l'outil est en lecture seule : rien n'est retiré.".into())));
        }
        let k = match courants.iter().position(|(x, ..)| *x == f) {
            Some(k) => k,
            None => {
                let o = crate::mods_outils::lire_ini(&f)?;
                courants.push((f.clone(), o.as_deref().map(sha_octets), o, false));
                courants.len() - 1
            }
        };
        match crate::mods_outils::ini_retirer(courants[k].2.as_deref(), p) {
            IniRetrait::Ecrire(o) => courants[k].2 = Some(o),
            IniRetrait::Supprimer => courants[k].3 = true,
            IniRetrait::Rien => {}
            IniRetrait::Disparue | IniRetrait::Changee => r.laissees += 1,
        }
    }
    for (f, sha, o, supprimer) in courants {
        let fin = if supprimer {
            FinIni::Supprimer
        } else {
            match o {
                Some(o) if Some(sha_octets(&o)) != sha => FinIni::Ecrire(o),
                _ => FinIni::Inchange,
            }
        };
        r.fichiers.push((f, sha, fin));
    }
    Ok(r)
}

/// Applique un retrait des clés calculé à blanc : chaque fichier seulement s'il n'a pas changé depuis (sinon refusé) ;
/// un fichier créé par Frogtend et devenu vide est COPIÉ dans `<travail>/ini/` avant d'être retiré.
fn appliquer_retrait_ini(r: &RetraitIni, travail: &Path) -> Resultat<()> {
    for (n, (f, sha, fin)) in r.fichiers.iter().enumerate() {
        if matches!(fin, FinIni::Inchange) {
            continue;
        }
        let actuel = crate::mods_outils::lire_ini(f)?.as_deref().map(sha_octets);
        if actuel != *sha {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil a changé pendant le retrait (le jeu est-il ouvert ?) : il n'est pas touché.".into()));
        }
        match fin {
            FinIni::Ecrire(o) => crate::mods_activation::ecrire(f, o)?,
            FinIni::Supprimer => {
                let copie = travail.join("ini").join(format!("supprime-{n}"));
                if let Some(p) = copie.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::copy(f, &copie)?;
                std::fs::remove_file(f)?;
            }
            FinIni::Inchange => {}
        }
    }
    Ok(())
}

/// M3a : retire les clés posées par un manifeste (à blanc d'abord, puis appliqué) ; rend le nombre de clés laissées.
fn retirer_ini(racines: &Racines, garde: &Path, m: &Manifeste) -> Resultat<usize> {
    let r = preparer_retrait_ini(racines, garde, m)?;
    appliquer_retrait_ini(&r, &garde.join(&m.cle))?;
    Ok(r.laissees)
}

thread_local! {
    /// M3a : le code du PREMIER refus noté là où il se produit (retour de pose), pour l'opération en cours sur ce fil.
    static CODE_REFUS: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// M3a : note le code d'un refus (liste fermée du retour de pose) là où il se produit ; le premier noté gagne.
pub fn noter_code(c: &'static str) {
    CODE_REFUS.with(|x| {
        if x.get().is_none() {
            x.set(Some(c));
        }
    });
}

/// M3a : prend (et oublie) le code noté sur ce fil.
pub fn prendre_code() -> Option<&'static str> {
    CODE_REFUS.with(|x| x.take())
}

/// M3a : une erreur dont le code de retour est noté.
pub fn code(c: &'static str, e: Erreur) -> Erreur {
    noter_code(c);
    e
}

/// M3a : exécute `f` sur ce fil en recueillant le code du premier refus noté (rien de noté : `None`).
pub fn avec_code<T>(f: impl FnOnce() -> T) -> (T, Option<&'static str>) {
    let _ = prendre_code();
    let r = f();
    (r, prendre_code())
}

/// M3a : les clés `ini_cle` vérifiées À BLANC (rien n'est écrit) : chaque fichier sans lien, ni partagé (lien dur), ni
/// en lecture seule, son dossier existant, lisible, et sa nouvelle valeur calculable (clés d'un même fichier à la suite) ;
/// une même clé déjà posée par un AUTRE mod avec une autre valeur : refusé (jamais deux mods qui se la disputent).
pub(crate) fn verifier_ini_a_blanc(racines: &Racines, garde: &Path, ini: &[IniCible]) -> Resultat<()> {
    let deja = installes_dans(garde);
    let mut courants: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for i in ini {
        if deja.iter().flat_map(|m| m.ini.iter()).any(|x| meme_cle(x, &i.racine, &i.chemin, &i.ic.cle) && x.valeur_posee != i.ic.valeur) {
            return Err(code(
                "activation_refusee",
                Erreur::Refus("Un autre mod de ce jeu a déjà réglé l'outil autrement : les deux ne peuvent pas aller ensemble. Rien n'est installé.".into()),
            ));
        }
        let b = racines.base_sure(&i.racine)?;
        let f = b.join(&i.chemin);
        if crate::garde::lien_entre(b, &f) || crate::garde::est_un_lien(&f) || crate::mods_vortex::liens(&f).is_some_and(|n| n >= 2) {
            return Err(code(
                "lecture_seule",
                Erreur::Refus("Le fichier de réglages de l'outil passe par un lien (ou est partagé avec un autre dossier) : rien n'est installé.".into()),
            ));
        }
        if std::fs::metadata(&f).is_ok_and(|x| x.permissions().readonly()) {
            return Err(code("lecture_seule", Erreur::Refus("Le fichier de réglages de l'outil est en lecture seule : Frogtend n'y touche pas. Rien n'est installé.".into())));
        }
        if !f.parent().is_some_and(Path::is_dir) {
            return Err(code("activation_refusee", Erreur::Refus("Le dossier du fichier de réglages de l'outil n'existe pas : rien n'est installé.".into())));
        }
        let k = match courants.iter().position(|(x, _)| *x == f) {
            Some(k) => k,
            None => {
                courants.push((f.clone(), crate::mods_outils::lire_ini(&f)?));
                courants.len() - 1
            }
        };
        let c = crate::mods_outils::ini_calculer(courants[k].1.as_deref(), &i.ic).map_err(|e| code("activation_refusee", e))?;
        if let Some(o) = c.octets {
            courants[k].1 = Some(o);
        }
    }
    Ok(())
}

/// Le dossier existant le plus proche (pour mesurer la place d'un disque).
fn dossier_existant(p: &Path) -> Option<PathBuf> {
    p.ancestors().find(|a| a.is_dir()).map(Path::to_path_buf)
}

/// Installe l'archive (déjà téléchargée et vérifiée) dans le jeu, dans `sous` (relatif au jeu), sans son dossier
/// racine si `sans_racine`. Tout ce qui est remplacé est d'abord copié à l'abri ; une pose interrompue se défait.
#[allow(clippy::too_many_arguments)]
pub fn installer(jeu: &Path, archive: &Path, f: &FichierMod, mod_nom: &str, sha256_archive: &str, sous: &str, sans_racine: bool, quand: &str) -> Resultat<Bilan> {
    installer_avec(jeu, archive, f, mod_nom, sha256_archive, sous, sans_racine, quand, &|_, _, _| {})
}

/// `installer`, en disant où il en est : `progres(étape, faits, total)` — « decompression » (octets) puis « pose »
/// (fichiers).
#[allow(clippy::too_many_arguments)]
pub fn installer_avec(jeu: &Path, archive: &Path, f: &FichierMod, mod_nom: &str, sha256_archive: &str, sous: &str, sans_racine: bool, quand: &str, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<Bilan> {
    installer_dans(jeu, &dossier_mods(jeu), None, archive, f, mod_nom, sha256_archive, sous, sans_racine, quand, progres)
}

/// `installer_avec`, en gardant manifeste, travail et originaux dans `garde` (un jeu de boutique : hors de son dossier
/// chez la boutique) ; `steam_buildid` : la version du jeu Steam à cet instant.
#[allow(clippy::too_many_arguments)]
pub fn installer_dans(
    jeu: &Path,
    garde: &Path,
    steam_buildid: Option<String>,
    archive: &Path,
    f: &FichierMod,
    mod_nom: &str,
    sha256_archive: &str,
    sous: &str,
    sans_racine: bool,
    quand: &str,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    let cle = f.cle();
    if installes_dans(garde).iter().any(|m| m.cle == cle) {
        return Err(Erreur::Refus("Ce mod est déjà installé.".into()));
    }
    // M2c-prépa : le .rar n'est lu QUE par la pose par règles (`installer_regles`) tant qu'il n'est pas essayé en vrai.
    if format_mod(archive) == Some(FormatMod::Rar) {
        return Err(Erreur::Refus(RAR_PAS_PAR_CE_CHEMIN.into()));
    }
    let entrees = lister(archive)?;
    let racine = if sans_racine { racine_unique(&entrees) } else { None };
    // Le dossier visé est vérifié (pas de lien) ; il est créé avec les autres, et noté s'il est nouveau.
    let (_cible, sous) = dossier_cible(jeu, sous)?;
    let rel_de = |e: &Entree| match &racine {
        Some(r) => e.chemin.strip_prefix(&format!("{r}/")).unwrap_or(&e.chemin).to_string(),
        None => e.chemin.clone(),
    };
    let dans_le_jeu = |rel: &str| if sous.is_empty() { rel.to_string() } else { format!("{sous}/{rel}") };
    let cibles: Vec<Cible> = entrees.iter().map(|e| Cible { entree: e.clone(), racine: RACINE_JEU.into(), chemin: dans_le_jeu(&rel_de(e)) }).collect();
    let m = Manifeste {
        cle,
        mod_nom: mod_nom.into(),
        fichier: f.nom.clone(),
        depot: f.depot.clone(),
        tag: f.tag.clone(),
        sha256_archive: sha256_archive.into(),
        pose_le: quand.into(),
        etat: "en_cours".into(),
        steam_buildid,
        ..Default::default()
    };
    poser(&Racines::seulement_jeu(jeu), garde, archive, cibles, m, None, &[], progres)
}

/// Le cœur d'une pose (anciennes poses et poses par règles) : refus par-dessus un autre mod ou un fichier de Vortex,
/// contrôle de place, décompression à côté, originaux copiés à l'abri, manifeste « en cours » écrit AVANT de toucher au
/// jeu, puis les fichiers, puis l'activation ; un échec DÉFAIT ce qui a été fait.
#[allow(clippy::too_many_arguments)]
fn poser(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    cibles: Vec<Cible>,
    mut m: Manifeste,
    activation: Option<&ActivationCible>,
    ini: &[IniCible],
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    let cle = m.cle.clone();
    let jeu = racines.jeu.as_path();
    // Chaque racine visée doit être connue et exister (jamais un « My Games » inventé).
    let mut bases: std::collections::BTreeMap<String, PathBuf> = std::collections::BTreeMap::new();
    for r in cibles.iter().map(|c| c.racine.as_str()).chain(activation.map(|a| a.racine.as_str())).chain(ini.iter().map(|i| i.racine.as_str())) {
        if !bases.contains_key(r) {
            let b = racines.base_sure(r)?;
            if !b.is_dir() {
                return Err(Erreur::Refus("Un dossier visé par ce mod n'existe pas sur ce PC : rien n'est installé.".into()));
            }
            bases.insert(r.to_string(), b.to_path_buf());
        }
    }
    // Hors du jeu, le chemin RÉSOLU est noté (comparé au retrait).
    m.bases = bases.iter().filter(|(r, _)| r.as_str() != RACINE_JEU).map(|(r, b)| (r.clone(), b.to_string_lossy().to_string())).collect();
    let base = |r: &str| bases.get(r).cloned().unwrap_or_else(|| jeu.to_path_buf());
    // Le dossier du fichier d'activation doit exister AVANT toute décompression (un refus qui ne coûte rien).
    if let Some(a) = activation {
        if !base(&a.racine).join(&a.chemin).parent().is_some_and(Path::is_dir) {
            return Err(code("activation_refusee", Erreur::Refus("Le dossier du fichier d'activation des mods n'existe pas encore (lance le jeu une fois) : le mod n'est pas posé.".into())));
        }
    }
    // Un fichier qui appartient déjà à un autre mod : refusé (désinstaller l'autre d'abord).
    let autres: Vec<(String, String, String)> = installes_dans(garde)
        .into_iter()
        .flat_map(|m| m.fichiers.into_iter().map(move |p| (p.racine.clone(), p.chemin.to_lowercase(), m.mod_nom.clone())))
        .collect();
    for c in &cibles {
        let x = c.chemin.to_lowercase();
        if let Some((_, _, autre)) = autres.iter().find(|(r, ch, _)| *r == c.racine && *ch == x) {
            return Err(Erreur::Refus(format!("Ce mod remplacerait un fichier du mod « {autre} » : désinstalle-le d'abord.")));
        }
    }
    // Lot M1 (Seb, 25/11) : jamais par-dessus un fichier posé par Vortex — listé dans son manifeste, ou partagé avec un
    // autre dossier (plusieurs liens : son dépôt) — : ce n'est pas un « original » du jeu à garder de côté.
    let de_vortex = crate::mods_vortex::rels_listes(jeu);
    // 0.227.1 : ni par-dessus un mod de Vortex REMIS par Frogtend (sans le dépôt de Vortex, il n'a plus qu'un lien et
    // n'est plus listé par aucun manifeste).
    let remis = crate::mods_vortex::rels_remis(jeu);
    for c in &cibles {
        if c.racine == RACINE_JEU {
            if de_vortex.contains(&c.chemin.to_lowercase()) {
                return Err(Erreur::Refus("Ce mod remplacerait un fichier posé par Vortex : retire d'abord les mods de Vortex de ce jeu.".into()));
            }
            if remis.contains(&c.chemin.to_lowercase()) {
                return Err(Erreur::Refus("Ce mod remplacerait un mod de Vortex remis par Frogtend : retire-le d'abord (🧹).".into()));
            }
        }
        if crate::mods_vortex::liens(&base(&c.racine).join(&c.chemin)).is_some_and(|n| n >= 2) {
            return Err(Erreur::Refus("Ce mod remplacerait un fichier partagé avec un autre dossier (souvent un mod de Vortex) : Frogtend n'y touche pas.".into()));
        }
    }
    // Deux fichiers vers le même endroit, ou l'activation sur un fichier du mod : refusé.
    let mut vus = std::collections::HashSet::new();
    for c in &cibles {
        if !vus.insert((c.racine.clone(), c.chemin.to_lowercase())) {
            return Err(Erreur::Refus(format!("Deux fichiers de ce mod iraient au même endroit ({}) : rien n'est installé.", c.chemin)));
        }
    }
    if let Some(a) = activation {
        if vus.contains(&(a.racine.clone(), a.chemin.to_lowercase())) {
            return Err(Erreur::Refus("Le fichier d'activation serait remplacé par le mod : rien n'est installé.".into()));
        }
    }
    // M3a : un fichier de réglages (`ini_cle`) que le mod poserait aussi, ou dont le dossier n'existe pas : refusé.
    for i in ini {
        if vus.contains(&(i.racine.clone(), i.chemin.to_lowercase())) || activation.is_some_and(|a| a.racine == i.racine && a.chemin.eq_ignore_ascii_case(&i.chemin)) {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil serait remplacé par le mod : rien n'est installé.".into()));
        }
        if !base(&i.racine).join(&i.chemin).parent().is_some_and(Path::is_dir) {
            return Err(Erreur::Refus("Le dossier du fichier de réglages de l'outil n'existe pas : rien n'est installé.".into()));
        }
    }
    // La place, disque par disque : le mod décompressé et les originaux copiés dans `garde`, le mod posé dans chaque
    // racine.
    let mod_ = cibles.iter().map(|c| c.entree.taille).sum::<u64>();
    let originaux: u64 = cibles.iter().filter_map(|c| std::fs::metadata(base(&c.racine).join(&c.chemin)).ok()).filter(|m| m.is_file()).map(|m| m.len()).sum();
    std::fs::create_dir_all(garde)?;
    let disque = |p: &Path| p.components().next().map(|c| c.as_os_str().to_ascii_lowercase());
    let mut besoins: std::collections::HashMap<Option<std::ffi::OsString>, (u64, PathBuf)> = std::collections::HashMap::new();
    besoins.entry(disque(garde)).or_insert((0, garde.to_path_buf())).0 += mod_.saturating_add(originaux);
    for c in &cibles {
        let b = base(&c.racine);
        besoins.entry(disque(&b)).or_insert((0, b.clone())).0 += c.entree.taille;
    }
    for (besoin, ou) in besoins.values() {
        if dossier_existant(ou).and_then(|d| crate::jeux_pc::place_libre(&d)).is_some_and(|l| *besoin > l) {
            return Err(code("disque_plein", Erreur::Disque("Pas assez de place sur le disque pour ce mod.".into())));
        }
    }
    ranger_les_restes(garde);
    let travail = garde.join(&cle);
    let contenu = travail.join("contenu");
    if travail.exists() {
        // Un dossier de ce mod sans manifeste : une pose interrompue, ou un mod RETIRÉ dont la désinstallation a gardé
        // des originaux (`remplaces`) ou des fichiers modifiés par la personne (`gardes`). Ceux-là ne s'effacent
        // jamais : le dossier est mis de côté sous un autre nom ; sinon, ce ne sont que des restes.
        if a_garder(&travail) {
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            std::fs::rename(&travail, garde.join(format!("{cle}-ancien-{n}")))?;
        } else {
            std::fs::remove_dir_all(&travail)?;
        }
    }
    // Tant que le manifeste n'est pas écrit, rien du jeu n'est touché : une erreur efface tout le travail.
    let mut nettoyage = Nettoyage { dossier: travail.clone(), actif: true };
    // 1. Décompresser à côté, plafonné à la taille annoncée de chaque fichier.
    let mut source = match format_mod(archive) {
        Some(f @ (FormatMod::SeptZ | FormatMod::Rar)) => {
            // Un 7z ou un .rar : décompressé en UNE passe (un bloc compact se relirait depuis le début pour chaque
            // fichier) par un Frogtend enfant, dans `brut` ; chaque fichier y est ensuite vérifié avant d'être rangé.
            let brut = travail.join("brut");
            let total = mod_;
            let mut faits = 0u64;
            let mut suivre = |n: u64| {
                faits += n;
                progres("decompression", faits.min(total), total);
            };
            if f == FormatMod::Rar {
                crate::lecteur_rar::extraire(archive, &brut, &mut suivre)?;
            } else {
                crate::sept_z::extraire(archive, &brut, &mut suivre)?;
            }
            SourceMod::Dossier(brut)
        }
        Some(FormatMod::Zip) => {
            let mut z = zip::ZipArchive::new(std::fs::File::open(archive)?).map_err(|e| Erreur::Disque(format!("Archive du mod illisible ({e}).")))?;
            // Chaque chemin sûr → son numéro dans l'archive (les noms bruts peuvent avoir « \ » ou « ./ »).
            let mut index = std::collections::HashMap::new();
            for i in 0..z.len() {
                if let Ok(e) = z.by_index_raw(i) {
                    if let Some(c) = crate::decompression::chemin_sur(e.name()) {
                        index.insert(c, i);
                    }
                }
            }
            SourceMod::Zip(Box::new(z), index)
        }
        None => return Err(Erreur::Refus(FORMAT_INCONNU.into())),
    };
    let mut plan: Vec<(&Cible, PathBuf)> = Vec::new();
    let mut faits_zip = 0u64;
    for c in &cibles {
        let vers = contenu.join(&c.racine).join(&c.chemin);
        if let Some(p) = vers.parent() {
            std::fs::create_dir_all(p)?;
        }
        if source.poser(&c.entree, &vers)? != c.entree.taille {
            let _ = std::fs::remove_dir_all(&travail);
            return Err(Erreur::Refus("L'archive du mod ne correspond pas à ce qu'elle annonce : rien n'est installé.".into()));
        }
        plan.push((c, vers));
        // Un zip se décompresse fichier par fichier ici (un 7z ou un .rar l'a été d'un coup par l'enfant, plus haut).
        if let SourceMod::Zip(..) = source {
            faits_zip += c.entree.taille;
            progres("decompression", faits_zip, mod_);
        }
    }
    // Ce que l'enfant a laissé d'autre (dossiers vides, fichiers ignorés par les règles) : retiré, rien n'en sort.
    if let SourceMod::Dossier(brut) = &source {
        std::fs::remove_dir_all(brut)?;
    }
    drop(source);
    // 2. Comparer à chaque racine : ajouté, remplacé (l'original copié à l'abri, vérifié), ou identique.
    m.etat = "en_cours".into();
    m.fichiers = Vec::new();
    m.dossiers = Vec::new();
    m.dossiers_hors_jeu = Vec::new();
    m.activation = None;
    let mut bilan = Bilan::default();
    let mut a_poser: Vec<(PathBuf, PathBuf, Pose)> = Vec::new();
    for (c, source) in &plan {
        let b = base(&c.racine);
        let dest = b.join(&c.chemin);
        // Une jonction ou un lien SOUS la racine visée mènerait ailleurs : jamais.
        if crate::garde::lien_entre(&b, &dest) {
            return Err(Erreur::Refus("Un dossier du jeu passe par un lien : Frogtend n'y pose pas de mod.".into()));
        }
        let sha_nouveau = crate::sauvegarde::empreinte(source)?;
        let (sorte, origine) = if dest.is_file() {
            // Un fichier « en ligne seulement » (OneDrive) : le lire le téléchargerait. Jamais.
            if std::fs::metadata(&dest).is_ok_and(|x| crate::nuage_steam::en_ligne_seulement(&x)) {
                return Err(Erreur::Refus("Un fichier que ce mod remplacerait est « en ligne seulement » (OneDrive) : rien n'est installé.".into()));
            }
            let sha_origine = crate::sauvegarde::empreinte(&dest)?;
            if sha_origine == sha_nouveau {
                bilan.identiques += 1;
                continue;
            }
            // M2c : un fichier en lecture seule ne serait pas remplacé (ni remis au retrait) : refusé AVANT de rien toucher.
            if std::fs::metadata(&dest).is_ok_and(|x| x.permissions().readonly()) {
                return Err(code("lecture_seule", Erreur::Refus(format!("Un fichier que ce mod remplacerait est en lecture seule ({}) : Frogtend n'y touche pas. Rien n'est installé.", c.chemin))));
            }
            let copie = dossier_remplaces(&travail, &c.racine).join(&c.chemin);
            if let Some(p) = copie.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(&dest, &copie)?;
            if crate::sauvegarde::empreinte(&copie)? != sha_origine {
                return Err(Erreur::Disque("La copie de sauvegarde d'un fichier du jeu a échoué : rien n'est installé.".into()));
            }
            bilan.remplaces += 1;
            ("remplace", Some(sha_origine))
        } else if dest.exists() {
            return Err(Erreur::Refus(format!("Un dossier du jeu porte le nom d'un fichier du mod ({}) : rien n'est installé.", c.chemin)));
        } else {
            bilan.ajoutes += 1;
            ("ajoute", None)
        };
        a_poser.push((source.clone(), dest, Pose { chemin: c.chemin.clone(), sorte: sorte.into(), sha256_pose: sha_nouveau, sha256_origine: origine, racine: c.racine.clone() }));
    }
    // 3. Les dossiers à créer (notés pour être retirés s'ils redeviennent vides), y compris le dossier visé lui-même.
    let mut a_creer: Vec<PathBuf> = Vec::new();
    for (_, dest, p) in &a_poser {
        let b = base(&p.racine);
        let mut d = dest.parent().map(Path::to_path_buf);
        let mut nouveaux = Vec::new();
        while let Some(x) = d {
            if x == b || x.exists() || !x.starts_with(&b) {
                break;
            }
            nouveaux.push(x.clone());
            d = x.parent().map(Path::to_path_buf);
        }
        for x in nouveaux.into_iter().rev() {
            if let Ok(r) = x.strip_prefix(&b) {
                let r = r.to_string_lossy().replace('\\', "/");
                if p.racine == RACINE_JEU {
                    if !m.dossiers.contains(&r) {
                        m.dossiers.push(r);
                        a_creer.push(x);
                    }
                } else if !m.dossiers_hors_jeu.iter().any(|d| d.racine == p.racine && d.chemin == r) {
                    m.dossiers_hors_jeu.push(DossierPose { racine: p.racine.clone(), chemin: r });
                    a_creer.push(x);
                }
            }
        }
    }
    // L'activation préparée AVANT de toucher au jeu (le fichier copié à l'abri, la ligne calculée) : un refus ne coûte
    // rien.
    let activation_prete = match activation {
        Some(a) => {
            let b = base(&a.racine);
            let fichier = b.join(&a.chemin);
            if crate::garde::lien_entre(&b, &fichier) || crate::garde::est_un_lien(&fichier) {
                return Err(Erreur::Refus("Le fichier d'activation passe par un lien : rien n'est installé.".into()));
            }
            // M2c : en lecture seule, il ne serait pas écrit APRÈS la pose des fichiers (défaite) : refusé ici, avant.
            if std::fs::metadata(&fichier).is_ok_and(|x| x.permissions().readonly()) {
                return Err(code("lecture_seule", Erreur::Refus("Le fichier d'activation des mods est en lecture seule : Frogtend n'y touche pas. Rien n'est installé.".into())));
            }
            crate::mods_activation::preparer(&fichier, &copie_activation(&travail), &a.racine, &a.chemin, &a.format, &a.valeurs).map_err(|e| code("activation_refusee", e))?.map(|(p, o)| (fichier, p, o))
        }
        None => None,
    };
    // M3a : les clés `ini_cle` préparées AVANT de toucher au jeu : chaque fichier lu une fois (plusieurs clés d'un même
    // fichier calculées à la suite, en mémoire), copié à l'abri (jamais remis en entier : une trace), la valeur d'avant
    // notée — héritée du premier mod qui a posé la même clé (elle part avec le dernier).
    let deja_poses = installes_dans(garde);
    verifier_ini_a_blanc(racines, garde, ini)?;
    let mut ini_fichiers: Vec<(PathBuf, Option<String>, Option<Vec<u8>>)> = Vec::new();
    let mut ini_posees: Vec<crate::mods_outils::IniPosee> = Vec::new();
    for (n, i) in ini.iter().enumerate() {
        let b = base(&i.racine);
        let f = b.join(&i.chemin);
        if crate::garde::lien_entre(&b, &f) || crate::garde::est_un_lien(&f) {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil passe par un lien : rien n'est installé.".into()));
        }
        if std::fs::metadata(&f).is_ok_and(|x| x.permissions().readonly()) {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil est en lecture seule : Frogtend n'y touche pas. Rien n'est installé.".into()));
        }
        let k = match ini_fichiers.iter().position(|(p, _, _)| meme_dossier(p, &f) || p == &f) {
            Some(k) => k,
            None => {
                let avant = crate::mods_outils::lire_ini(&f)?;
                if let Some(a) = &avant {
                    let copie = travail.join("ini").join(format!("avant-{n}"));
                    if let Some(p) = copie.parent() {
                        std::fs::create_dir_all(p)?;
                    }
                    std::fs::write(&copie, a)?;
                }
                let sha = avant.as_deref().map(|o| {
                    use sha2::Digest;
                    format!("{:x}", sha2::Sha256::digest(o))
                });
                ini_fichiers.push((f.clone(), sha, avant));
                ini_fichiers.len() - 1
            }
        };
        let courant = ini_fichiers[k].2.clone();
        let calc = crate::mods_outils::ini_calculer(courant.as_deref(), &i.ic)?;
        // Héritées du premier mod qui a posé la même clé : la valeur d'avant ET « fichier créé par Frogtend ».
        let heritee = deja_poses.iter().flat_map(|x| x.ini.iter()).find(|x| meme_cle(x, &i.racine, &i.chemin, &i.ic.cle)).map(|x| (x.valeur_avant.clone(), x.cree));
        let cree = calc.cree || heritee.as_ref().is_some_and(|(_, c)| *c) || ini_posees.iter().any(|p| p.cree && p.racine == i.racine && p.chemin.eq_ignore_ascii_case(&i.chemin));
        let heritee = heritee.map(|(v, _)| v);
        if let Some(o) = calc.octets {
            ini_fichiers[k].2 = Some(o);
        }
        ini_posees.push(crate::mods_outils::IniPosee {
            racine: i.racine.clone(),
            chemin: i.chemin.clone(),
            cle: i.ic.cle.clone(),
            separateur: i.ic.separateur.clone(),
            valeur_avant: heritee.unwrap_or(calc.valeur_avant),
            valeur_posee: i.ic.valeur.clone(),
            cree,
        });
    }
    // 4. Le manifeste « en cours » AVANT de toucher au jeu (dossiers, réglages, fichiers, activation) ; à partir de là,
    // un échec DÉFAIT ce qui a été fait (les originaux sont remis depuis leur copie, qui n'est effacée que si tout est
    // remis).
    m.fichiers = a_poser.iter().map(|(_, _, p)| p.clone()).collect();
    m.activation = activation_prete.as_ref().map(|(_, p, _)| p.clone());
    m.ini = ini_posees;
    ecrire_manifeste(garde, &m)?;
    nettoyage.actif = false;
    // `activation_ecrite` : la ligne n'est retirée par une défaite que si Frogtend l'a VRAIMENT écrite ; `ini_ecrit` :
    // de même pour les clés (retirées seulement si la valeur est encore celle posée).
    let echec = |e: Erreur, n: usize, m: &Manifeste, activation_ecrite: bool, ini_ecrit: bool| -> Erreur {
        if defaire(racines, garde, m, n, activation_ecrite, ini_ecrit).is_ok() {
            let _ = std::fs::remove_dir_all(&travail);
        }
        e
    };
    for x in &a_creer {
        if let Err(e) = std::fs::create_dir_all(x) {
            return Err(echec(e.into(), 0, &m, false, false));
        }
    }
    // M3a : les réglages d'abord (contrat 1.63 : ini_cle avant poser_mod), chaque fichier écrit seulement s'il n'a pas
    // changé depuis sa lecture.
    let mut ini_ecrit = false;
    for (f, sha_avant, octets) in &ini_fichiers {
        let Some(o) = octets else { continue };
        let actuel = match crate::mods_outils::lire_ini(f) {
            Ok(a) => a,
            Err(e) => return Err(echec(e, 0, &m, false, ini_ecrit)),
        };
        let sha_actuel = actuel.as_deref().map(|x| {
            use sha2::Digest;
            format!("{:x}", sha2::Sha256::digest(x))
        });
        if sha_actuel != *sha_avant {
            return Err(echec(Erreur::Refus("Le fichier de réglages de l'outil a changé pendant la pose (le jeu est-il ouvert ?) : rien n'est installé.".into()), 0, &m, false, ini_ecrit));
        }
        // Rien à écrire (déjà la bonne valeur) : le fichier lu est gardé tel quel.
        if actuel.as_deref() == Some(o.as_slice()) {
            continue;
        }
        if let Err(e) = crate::mods_activation::ecrire(f, o) {
            return Err(echec(e, 0, &m, false, ini_ecrit));
        }
        ini_ecrit = true;
    }
    for (i, (source, dest, _)) in a_poser.iter().enumerate() {
        if let Err(e) = poser_fichier(source, dest) {
            return Err(echec(e, i, &m, false, ini_ecrit));
        }
        progres("pose", i as u64 + 1, a_poser.len() as u64);
    }
    let mut activation_ecrite = false;
    if let Some((fichier, p, octets)) = &activation_prete {
        if p.ajoutee {
            // M2c (interface) : l'étape « Allumage dans le jeu », comptée en lignes.
            progres("activation", 0, p.lignes.len() as u64);
            // Relu juste avant : changé depuis la préparation (le jeu, la personne) → refusé, la pose est défaite.
            if let Err(e) = crate::mods_activation::ecrire_si_inchange(fichier, octets, p.sha256_avant.as_deref()) {
                return Err(echec(code("activation_refusee", e), a_poser.len(), &m, false, ini_ecrit));
            }
            activation_ecrite = true;
            progres("activation", p.lignes.len() as u64, p.lignes.len() as u64);
        }
    }
    m.etat = "installe".into();
    if let Err(e) = ecrire_manifeste(garde, &m) {
        return Err(echec(e, a_poser.len(), &m, activation_ecrite, ini_ecrit));
    }
    let _ = std::fs::remove_dir_all(&contenu);
    Ok(bilan)
}

/// Défait les `n` premières poses d'un manifeste (installation interrompue), l'activation si Frogtend l'a écrite
/// (`activation_ecrite`), et retire les dossiers qu'il avait créés (s'ils sont vides). Une erreur sur l'activation
/// n'empêche pas de remettre les fichiers : ils sont remis, PUIS l'erreur est rendue. Un fichier « en ligne seulement »
/// n'est pas touché (son original reste à l'abri). Le manifeste n'est retiré que si TOUT a été remis.
fn defaire(racines: &Racines, garde: &Path, m: &Manifeste, n: usize, activation_ecrite: bool, ini_ecrit: bool) -> Resultat<()> {
    let travail = garde.join(&m.cle);
    let mut erreur: Option<Erreur> = None;
    // M3a : les clés écrites, retirées seulement si leur valeur est encore celle posée (jamais le fichier entier).
    if ini_ecrit {
        if let Err(e) = retirer_ini(racines, garde, m) {
            erreur = Some(e);
        }
    }
    if let (Some(a), true) = (&m.activation, activation_ecrite) {
        let r = racines.base_sure(&a.racine).and_then(|b| crate::mods_activation::defaire(&b.join(&a.chemin), &copie_activation(&travail), a));
        match r {
            Ok(absentes) if absentes.is_empty() => {}
            Ok(_) => erreur = Some(Erreur::Disque("Une ligne d'activation du mod n'a pas été retrouvée : seules celles de Frogtend encore présentes ont été retirées.".into())),
            Err(e) => erreur = Some(e),
        }
    }
    for p in m.fichiers.iter().take(n) {
        let dest = match racines.base_sure(&p.racine) {
            Ok(b) => b.join(&p.chemin),
            Err(e) => {
                erreur.get_or_insert(e);
                continue;
            }
        };
        if std::fs::metadata(&dest).is_ok_and(|x| crate::nuage_steam::en_ligne_seulement(&x)) {
            erreur.get_or_insert(Erreur::Refus("Un fichier du mod est « en ligne seulement » (OneDrive) : il est laissé, son original reste à l'abri.".into()));
            continue;
        }
        let r = if p.sorte == "remplace" {
            poser_fichier(&dossier_remplaces(&travail, &p.racine).join(&p.chemin), &dest)
        } else {
            let _ = std::fs::remove_file(&dest);
            Ok(())
        };
        if let Err(e) = r {
            erreur.get_or_insert(e);
        }
    }
    retirer_dossiers_vides(racines, m);
    if let Some(e) = erreur {
        return Err(e);
    }
    std::fs::remove_file(garde.join(format!("{}.json", m.cle)))?;
    Ok(())
}

/// Les dossiers créés par un mod, s'ils sont vides (les plus profonds d'abord).
fn retirer_dossiers_vides(racines: &Racines, m: &Manifeste) {
    let mut d: Vec<PathBuf> = m.dossiers.iter().map(|x| racines.jeu.join(x)).collect();
    for x in &m.dossiers_hors_jeu {
        if let Ok(b) = racines.base_sure(&x.racine) {
            d.push(b.join(&x.chemin));
        }
    }
    d.sort_by_key(|x| std::cmp::Reverse(x.components().count()));
    for x in d {
        let _ = std::fs::remove_dir(x);
    }
}

/// Désinstalle un mod : chaque fichier posé est retiré (ou son original remis) SEULEMENT s'il n'a pas changé ; un
/// fichier modifié depuis (un réglage de la personne) est gardé et copié à l'abri. L'original d'un fichier remplacé
/// n'est JAMAIS effacé tant qu'il n'a pas été remis (fichier modifié ou supprimé par la personne : sa copie reste dans
/// `<jeu>\Frogtend\mods\<clé>\remplaces\`). Rend les fichiers gardés.
pub fn desinstaller(jeu: &Path, cle: &str) -> Resultat<Vec<String>> {
    desinstaller_dans(jeu, &dossier_mods(jeu), cle, false).map(|r| r.gardes)
}

/// Ce que la désinstallation a laissé.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Retrait {
    /// Modifiés par la personne depuis la pose : gardés, et copiés à l'abri (chemins relatifs à leur racine ; la racine
    /// de chacun est dans `gardes_racines`).
    pub gardes: Vec<String>,
    /// M2c-prépa : les mêmes fichiers gardés, avec leur racine (`jeu` ou `documents_my_games`).
    #[serde(default)]
    pub gardes_racines: Vec<DossierPose>,
    /// Remplacés par la boutique depuis la pose (une mise à jour) : laissés tels quels, jamais pris pour ceux de la
    /// personne.
    pub laisses_a_la_boutique: Vec<String>,
    /// M2c-prépa : « en ligne seulement » (OneDrive) : jamais lus, laissés tels quels ; leur original reste à l'abri.
    #[serde(default)]
    pub laisses_en_ligne: Vec<DossierPose>,
    /// M2c : au moins une ligne d'activation de Frogtend n'a pas été retrouvée (retirée par la personne ou le jeu, ou le
    /// fichier retiré) : les lignes encore présentes ont été retirées, les absentes sont nommées dans `lignes_absentes`, et
    /// la copie du fichier d'avant est gardée.
    #[serde(default)]
    pub activation_laissee: bool,
    /// M2c : les lignes d'activation de Frogtend introuvables au retrait (retirées par la personne ou le jeu) ; celles
    /// encore présentes ont été retirées, rien d'autre n'a été touché, la copie du fichier d'avant est gardée.
    #[serde(default)]
    pub lignes_absentes: Vec<String>,
    /// M3a : les réglages écrits par Frogtend (`ini_cle`) qui n'ont pas pu être remis : la ligne a disparu, ou sa valeur
    /// a été changée depuis (par la personne ou l'outil) — rien n'y a été touché.
    #[serde(default)]
    pub ini_laissees: usize,
}

/// `desinstaller`, d'après le dossier de garde ; `apres_maj` : la boutique a mis le jeu à jour depuis la pose, donc un
/// fichier qui n'est plus celui du mod est celui de la boutique (laissé, sans copie). `Documents\My Games` est résolu
/// par Windows quand le manifeste y a posé quelque chose.
pub fn desinstaller_dans(jeu: &Path, garde: &Path, cle: &str, apres_maj: bool) -> Resultat<Retrait> {
    desinstaller_racines(&Racines::du_systeme(jeu), garde, cle, apres_maj)
}

/// `desinstaller_dans`, avec des racines données (les tests : jamais les vrais Documents). TOUT OU RIEN : toutes les
/// racines (trouvées, sans lien, au même endroit qu'à la pose) et tous les chemins (sans lien) sont vérifiés AVANT de
/// toucher à quoi que ce soit ; puis l'activation, puis les fichiers.
pub fn desinstaller_racines(racines: &Racines, garde: &Path, cle: &str, apres_maj: bool) -> Resultat<Retrait> {
    desinstaller_racines_avec(racines, garde, cle, apres_maj, false)
}

/// M3a : le retrait d'un outil est refusé tant qu'un mod posé l'exige.
pub const OUTIL_UTILISE: &str = "Cet outil sert encore à d'autres mods de ce jeu : retire-les d'abord. Rien n'est retiré.";

/// Les mods posés (manifestes de `garde`) qui exigent l'outil `cle_outil`.
pub fn mods_qui_exigent(garde: &Path, cle_outil: &str) -> Vec<Manifeste> {
    installes_dans(garde).into_iter().filter(|m| m.outil.is_none() && m.outils_requis.iter().any(|c| c == cle_outil)).collect()
}

/// M3a (prudence) : un manifeste que Frogtend ne peut pas croire (illisible ou douteux, donc ignoré ailleurs) mais qui
/// semble exiger cet outil compte comme « exige » : l'outil n'est pas retiré.
pub fn exige_par_un_illisible(garde: &Path, cle_outil: &str) -> bool {
    let Ok(l) = std::fs::read_dir(garde) else { return false };
    let lisibles: Vec<String> = installes_dans(garde).into_iter().map(|m| format!("{}.json", m.cle)).collect();
    let cle = format!("\"{cle_outil}\"");
    l.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json") && !lisibles.contains(&e.file_name().to_string_lossy().to_string()))
        .filter(|e| e.metadata().is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .any(|t| t.contains("outils_requis") && t.contains(&cle))
}

/// `desinstaller_racines` ; `outil_quand_meme` (M3a : défaire une pose d'outil de cette opération, ou le remplacer par sa
/// mise à jour acceptée) : le retrait d'un outil exigé par un mod passe.
fn desinstaller_racines_avec(racines: &Racines, garde: &Path, cle: &str, apres_maj: bool, outil_quand_meme: bool) -> Resultat<Retrait> {
    let m = installes_dans(garde).into_iter().find(|m| m.cle == cle).ok_or_else(|| Erreur::Introuvable("Ce mod n'est pas installé dans ce jeu.".into()))?;
    // M3a : un outil exigé par un mod posé ne part pas (le mod ne marcherait plus).
    if let Some(o) = &m.outil {
        if !outil_quand_meme && (!mods_qui_exigent(garde, &o.cle).is_empty() || exige_par_un_illisible(garde, &o.cle)) {
            return Err(Erreur::Refus(OUTIL_UTILISE.into()));
        }
    }
    // 1. Les racines : trouvées, sans lien ; hors du jeu, au MÊME endroit qu'à la pose (une redirection OneDrive
    // changée depuis ferait retirer ailleurs).
    let utilisees: std::collections::BTreeSet<&str> = m
        .fichiers
        .iter()
        .map(|p| p.racine.as_str())
        .chain(m.activation.iter().map(|a| a.racine.as_str()))
        .chain(m.dossiers_hors_jeu.iter().map(|d| d.racine.as_str()))
        .chain(m.ini.iter().map(|i| i.racine.as_str()))
        .collect();
    for r in &utilisees {
        let b = racines.base_sure(r)?;
        let deplace = || Erreur::Refus("Un dossier de Windows (« Documents » ou « AppData ») a changé de place depuis la pose de ce mod (OneDrive ?) : rien n'est retiré.".into());
        match m.bases.get(*r) {
            Some(notee) if !meme_dossier(Path::new(notee), b) => return Err(deplace()),
            Some(_) => {}
            // M2c : hors du jeu, la base résolue à la pose est TOUJOURS notée ; sans elle, rien ne prouve que c'est la même.
            None if *r != RACINE_JEU => return Err(deplace()),
            None => {}
        }
    }
    // 2. Les chemins : aucun lien ni jonction sous les racines (le fichier d'activation compris).
    for p in &m.fichiers {
        let b = racines.base_sure(&p.racine)?;
        if crate::garde::lien_entre(b, &b.join(&p.chemin)) {
            return Err(Erreur::Refus("Un dossier du jeu passe par un lien : Frogtend n'y touche pas.".into()));
        }
    }
    if let Some(a) = &m.activation {
        let b = racines.base_sure(&a.racine)?;
        let f = b.join(&a.chemin);
        if crate::garde::lien_entre(b, &f) || crate::garde::est_un_lien(&f) {
            return Err(Erreur::Refus("Le fichier d'activation passe par un lien : Frogtend n'y touche pas.".into()));
        }
        // M2c (tout ou rien) : en lecture seule, il ne serait pas réécrit : refusé AVANT de toucher à quoi que ce soit.
        if a.ajoutee && std::fs::metadata(&f).is_ok_and(|x| x.permissions().readonly()) {
            return Err(code("lecture_seule", Erreur::Refus("Le fichier d'activation des mods est en lecture seule : rien n'est retiré.".into())));
        }
    }
    // M3a (tout ou rien) : le retrait des clés `ini_cle` calculé À BLANC ici (fichiers lus, sans lien, ni partagés, ni en
    // lecture seule), AVANT de défaire l'activation ; il est appliqué plus bas, tel quel.
    let retrait_ini = preparer_retrait_ini(racines, garde, &m)?;
    // M2c (tout ou rien) : un fichier posé en lecture seule ne pourrait être ni retiré ni remplacé par son original : le
    // retrait est refusé ICI, avant de toucher à l'activation.
    for p in &m.fichiers {
        let dest = racines.base_sure(&p.racine)?.join(&p.chemin);
        if std::fs::symlink_metadata(&dest).is_ok_and(|x| x.is_file() && x.permissions().readonly()) {
            return Err(code("lecture_seule", Erreur::Refus(format!("Un fichier de ce mod est en lecture seule ({}) : rien n'est retiré. Retire la lecture seule, puis réessaie.", p.chemin))));
        }
    }
    let travail = garde.join(&m.cle);
    // Contre-relecture M2c (I3, tout ou rien) : l'empreinte de chaque fichier posé encore là (lue UNE fois, reprise
    // plus bas) ; un fichier qui sera remis à son original exige un original à l'abri ET lisible, vérifié ICI, avant
    // de toucher à l'activation.
    let mut empreintes: Vec<Option<String>> = Vec::with_capacity(m.fichiers.len());
    for p in &m.fichiers {
        let dest = racines.base_sure(&p.racine)?.join(&p.chemin);
        let lisible = dest.is_file() && !std::fs::metadata(&dest).is_ok_and(|x| crate::nuage_steam::en_ligne_seulement(&x));
        let actuel = if lisible { Some(crate::sauvegarde::empreinte(&dest)?) } else { None };
        if p.sorte == "remplace" {
            if let Some(a) = actuel.as_deref() {
                let deja_remis = p.sha256_origine.as_deref() == Some(a);
                if !deja_remis && a == p.sha256_pose {
                    let origine = dossier_remplaces(&travail, &p.racine).join(&p.chemin);
                    if !origine.is_file() || std::fs::File::open(&origine).is_err() {
                        return Err(Erreur::Disque(format!("L'original de {} n'est plus à l'abri (ou illisible) : rien n'est retiré.", p.chemin)));
                    }
                }
            }
        }
        empreintes.push(actuel);
    }
    let mut laisses = Vec::new();
    let mut laisses_en_ligne = Vec::new();
    let mut gardes = Vec::new();
    let mut gardes_racines = Vec::new();
    let mut activation_laissee = false;
    let mut lignes_absentes = Vec::new();
    // 3. L'activation : seule la ligne de Frogtend part (ou le fichier est remis tel qu'il était).
    if let Some(a) = &m.activation {
        let fichier = racines.base_sure(&a.racine)?.join(&a.chemin);
        lignes_absentes = crate::mods_activation::defaire(&fichier, &copie_activation(&travail), a)?;
        activation_laissee = !lignes_absentes.is_empty();
    }
    // M3a : les clés `ini_cle` (valeur d'avant remise seulement si la valeur actuelle est encore celle posée ; une clé
    // encore exigée par un autre mod reste). Une ligne disparue ou changée : rien n'y est touché, c'est dit.
    appliquer_retrait_ini(&retrait_ini, &garde.join(&m.cle))?;
    let ini_laissees = retrait_ini.laissees;
    // 4. Les fichiers. Les originaux remis (leur copie peut alors être effacée) ; tout autre original reste à l'abri.
    let mut remis: Vec<PathBuf> = Vec::new();
    let mut originaux_restants = false;
    for (p, deja_lue) in m.fichiers.iter().zip(empreintes) {
        let b = racines.base_sure(&p.racine)?;
        let dest = b.join(&p.chemin);
        let origine = dossier_remplaces(&travail, &p.racine).join(&p.chemin);
        if !dest.is_file() {
            // Supprimé par la personne : rien à retirer ; l'original (s'il y en avait un) reste à l'abri.
            originaux_restants |= p.sorte == "remplace" && origine.is_file();
            continue;
        }
        // « En ligne seulement » (OneDrive) : le lire le téléchargerait. Laissé ; l'original reste à l'abri.
        if std::fs::metadata(&dest).is_ok_and(|x| crate::nuage_steam::en_ligne_seulement(&x)) {
            laisses_en_ligne.push(DossierPose { racine: p.racine.clone(), chemin: p.chemin.clone() });
            originaux_restants |= p.sorte == "remplace" && origine.is_file();
            continue;
        }
        let actuel = match deja_lue {
            Some(a) => a,
            None => crate::sauvegarde::empreinte(&dest)?,
        };
        // Déjà remis (une désinstallation reprise après une coupure).
        if p.sorte == "remplace" && p.sha256_origine.as_deref() == Some(actuel.as_str()) {
            remis.push(origine);
            continue;
        }
        if actuel != p.sha256_pose && apres_maj && p.sorte == "remplace" {
            // La version de la boutique (elle ne connaît que SES fichiers : un fichier ajouté par le mod et changé est
            // celui de la personne, traité plus bas) : laissée telle quelle (l'original gardé reste à l'abri).
            laisses.push(p.chemin.clone());
            originaux_restants |= p.sorte == "remplace" && origine.is_file();
            continue;
        }
        if actuel != p.sha256_pose {
            let copie = dossier_gardes(&travail, &p.racine).join(&p.chemin);
            if let Some(d) = copie.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::copy(&dest, &copie)?;
            gardes.push(p.chemin.clone());
            gardes_racines.push(DossierPose { racine: p.racine.clone(), chemin: p.chemin.clone() });
            originaux_restants |= p.sorte == "remplace" && origine.is_file();
            continue;
        }
        if p.sorte == "remplace" {
            if !origine.is_file() {
                return Err(Erreur::Disque(format!("L'original de {} n'est plus à l'abri : rien n'est retiré.", p.chemin)));
            }
            poser_fichier(&origine, &dest)?;
            remis.push(origine);
        } else {
            std::fs::remove_file(&dest)?;
        }
    }
    retirer_dossiers_vides(racines, &m);
    std::fs::remove_file(garde.join(format!("{}.json", m.cle)))?;
    // Seules les copies des originaux REMIS s'effacent ; le reste (originaux non remis, fichiers gardés) demeure. La
    // copie du fichier d'activation part quand la ligne a été retirée.
    for o in remis {
        let _ = std::fs::remove_file(o);
    }
    if !activation_laissee {
        let _ = std::fs::remove_dir_all(travail.join("activation"));
    }
    // M3a : la copie d'avant des réglages (`ini/`) reste quand un réglage n'a pas pu être remis, ou quand un fichier
    // créé par Frogtend a été retiré (sa copie est gardée).
    let ini_garde = ini_laissees > 0 || retrait_ini.copie_gardee();
    if !ini_garde {
        let _ = std::fs::remove_dir_all(travail.join("ini"));
    }
    if !originaux_restants && gardes.is_empty() && !activation_laissee && !ini_garde {
        let _ = std::fs::remove_dir_all(&travail);
    }
    Ok(Retrait { gardes, gardes_racines, laisses_a_la_boutique: laisses, laisses_en_ligne, activation_laissee, lignes_absentes, ini_laissees })
}

// ---------------------------------------------------------------------------------------------------------------
// M2c-prépa (03/12) : la pose GÉNÉRIQUE par règles (forme du contrat 1.62, `poser_mod {regles, ignorer}`). Aucune règle
// propre à un jeu ici : tout vient du plan servi par Firehouse, REVÉRIFIÉ par Frogtend. Rien n'est encore branché.
// ---------------------------------------------------------------------------------------------------------------

/// Une racine du savoir d'un jeu (`savoir.racines[]`) : un nom, une base fermée, un chemin relatif à la base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RacineSavoir {
    pub nom: String,
    pub base: String,
    #[serde(default)]
    pub chemin: String,
}

/// Une règle de pose : `depuis` (un préfixe de dossier de l'archive qui finit par `/`, `""` pour toute l'archive, ou un
/// fichier exact), vers la racine `vers_racine` (un nom de racine du savoir OU un nom de base), au chemin `vers` (jamais
/// vide : un dossier qui finit par `/` ; pour un fichier exact, un chemin de fichier : renommage).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Regle {
    pub depuis: String,
    pub vers_racine: String,
    #[serde(default)]
    pub vers: String,
}

/// L'action `poser_mod` du plan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PoserMod {
    pub regles: Vec<Regle>,
    /// Ce qui n'est pas posé (même forme que `depuis`).
    #[serde(default)]
    pub ignorer: Vec<String>,
}

/// Ce que le manifeste retient d'une pose par règles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InfosPose {
    /// 16 hexadécimaux (`cle_nexus`).
    pub cle: String,
    pub mod_nom: String,
    pub fichier: String,
    pub depot: String,
    pub tag: String,
    pub sha256_archive: String,
    pub quand: String,
    pub steam_buildid: Option<String>,
    pub revision_savoir: Option<String>,
    pub revision_plan: Option<String>,
    pub version_jeu: Option<String>,
    /// M2c : le mod de Nexus en clair, et le texte `sauvegardes` du savoir.
    pub domaine: Option<String>,
    pub mod_id: Option<u64>,
    pub file_id: Option<u64>,
    pub sauvegardes: Option<String>,
    /// M3a (contrat 1.63) : l'outil posé (manifeste d'un OUTIL), les outils exigés par le mod, ses clés `ini_cle`
    /// résolues, ses gestes à la main.
    pub outil: Option<crate::mods_outils::OutilPose>,
    pub outils_requis: Vec<String>,
    pub ini: Vec<IniCible>,
    pub a_activer: Vec<String>,
}

/// La clé du manifeste d'un fichier de mod de Nexus (domaine, mod, fichier) : 16 hexadécimaux, stable.
pub fn cle_nexus(domaine: &str, mod_id: u64, file_id: u64) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(format!("nexus|{domaine}|{mod_id}|{file_id}").as_bytes());
    h.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn refus_regles(quoi: &str) -> Erreur {
    Erreur::Refus(format!("Le plan de pose de ce mod n'est pas valable ({quoi}) : rien n'est installé."))
}

fn refus_savoir(quoi: &str) -> Erreur {
    Erreur::Refus(format!("Ce que Firehouse sait des mods de ce jeu n'est pas valable ({quoi}) : rien n'est installé."))
}

/// `depuis` ou `ignorer` : `""` (toute l'archive), un préfixe sûr finissant par `/`, ou un fichier exact sûr.
fn motif_sur(m: &str) -> bool {
    m.is_empty() || crate::decompression::chemin_sur(m.strip_suffix('/').unwrap_or(m)).as_deref() == Some(m.strip_suffix('/').unwrap_or(m))
}

/// Le motif couvre-t-il ce chemin ? (casse ignorée, comme Windows) ; rend la longueur du motif (le plus long gagne) et
/// le reste du chemin sous un préfixe (`None` : fichier exact).
fn couvre(m: &str, chemin: &str) -> Option<(usize, Option<String>)> {
    if m.is_empty() {
        return Some((0, Some(chemin.to_string())));
    }
    if m.ends_with('/') {
        let n = m.len();
        (chemin.len() > n && chemin.is_char_boundary(n) && chemin[..n].eq_ignore_ascii_case(m)).then(|| (n, Some(chemin[n..].to_string())))
    } else {
        chemin.eq_ignore_ascii_case(m).then_some((usize::MAX, None))
    }
}

/// Le chemin relatif complet d'une racine du savoir et d'un `vers` (revérifié : sûr, jamais `..`, lecteur ni nom
/// réservé, jamais dans le dossier de Frogtend du jeu).
fn sous_racine(r: &RacineSavoir, vers: &str) -> Resultat<String> {
    let vers = vers.strip_suffix('/').unwrap_or(vers);
    let complet = match (r.chemin.is_empty(), vers.is_empty()) {
        (true, true) => String::new(),
        (true, false) => vers.to_string(),
        (false, true) => r.chemin.clone(),
        (false, false) => format!("{}/{vers}", r.chemin),
    };
    if !complet.is_empty() && !chemin_relatif_sur(&r.base, &complet) {
        return Err(refus_regles("un chemin de destination dangereux"));
    }
    Ok(complet)
}

/// Les racines du savoir, revérifiées : noms uniques, jamais le nom d'une base (B3, refusé aussi par Firehouse), base
/// fermée, chemin relatif sûr ; hors du jeu, jamais la base même (`documents_my_games`, `appdata_local` : le
/// sous-dossier du jeu est obligatoire).
fn verifier_racines(racines: &[RacineSavoir]) -> Resultat<()> {
    let mut noms = std::collections::HashSet::new();
    for r in racines {
        if r.nom.trim().is_empty() || !noms.insert(r.nom.as_str()) || !racine_connue(&r.base) {
            return Err(refus_regles("une racine inconnue"));
        }
        if racine_connue(&r.nom) {
            return Err(refus_regles("une racine qui porte le nom d'une base"));
        }
        if (r.base != RACINE_JEU && r.chemin.is_empty()) || (!r.chemin.is_empty() && !chemin_relatif_sur(&r.base, &r.chemin)) {
            return Err(refus_regles("une racine dangereuse"));
        }
    }
    Ok(())
}

/// B3 (règle générale confirmée par Firehouse le 04/12) : partout où une racine est attendue, la valeur est un nom de
/// racine du savoir OU un nom de base (`jeu` → le dossier du jeu, `documents_my_games`, `appdata_local` → le dossier de
/// la base même).
fn racine_nommee(racines: &[RacineSavoir], nom: &str) -> Resultat<RacineSavoir> {
    if racine_connue(nom) {
        return Ok(RacineSavoir { nom: nom.into(), base: nom.into(), chemin: String::new() });
    }
    racines.iter().find(|x| x.nom == nom).cloned().ok_or_else(|| refus_regles("une racine inconnue"))
}

/// Un `{racine, chemin}` (d'une entrée de `ne_jamais_ecraser`, du fichier d'activation, du programme du jeu) → (base,
/// chemin relatif à la base), revérifié ; `None` : illisible.
fn lieu_du_savoir(racines: &[RacineSavoir], v: &Value) -> Option<(String, String)> {
    let racine = v.get("racine")?.as_str()?;
    let chemin = v.get("chemin")?.as_str()?;
    if chemin.is_empty() || chemin.ends_with('/') || crate::decompression::chemin_sur(chemin).as_deref() != Some(chemin) {
        return None;
    }
    let r = racine_nommee(racines, racine).ok()?;
    let complet = sous_racine(&r, chemin).ok()?;
    (!complet.is_empty() && profondeur_sure(&r.base, &complet)).then_some((r.base, complet))
}

/// Le plan de pose (pur) : chaque fichier de l'archive → sa racine de base et son chemin. Un fichier couvert par
/// `ignorer` n'est pas posé ; un fichier couvert par AUCUNE règle fait refuser le mod entier. La règle la plus précise
/// gagne (fichier exact, puis le préfixe le plus long). M2c : `vers` vide refusé (jamais servi par Firehouse), une
/// règle qui mène dans `AppData\Local` refusée (jamais une destination de pose).
pub fn plan_regles(entrees: &[Entree], racines: &[RacineSavoir], p: &PoserMod) -> Resultat<Vec<Cible>> {
    verifier_racines(racines)?;
    if p.regles.is_empty() {
        return Err(refus_regles("aucune règle"));
    }
    // Deux règles pour le même `depuis` (casse près) : laquelle croire ? Aucune.
    let mut depuis_vus = std::collections::HashSet::new();
    if !p.regles.iter().all(|r| depuis_vus.insert(r.depuis.to_lowercase())) {
        return Err(refus_regles("deux règles pour les mêmes fichiers"));
    }
    for r in &p.regles {
        if !motif_sur(&r.depuis) {
            return Err(refus_regles("une règle dangereuse"));
        }
        let vers = r.vers.strip_suffix('/').unwrap_or(&r.vers);
        if vers.is_empty() {
            return Err(refus_regles("une destination vide"));
        }
        if crate::decompression::chemin_sur(vers).as_deref() != Some(vers) {
            return Err(refus_regles("un chemin de destination dangereux"));
        }
        if !base_de_pose(&racine_nommee(racines, &r.vers_racine)?.base) {
            return Err(Erreur::Refus("Ce mod voudrait poser des fichiers dans « AppData » : Frogtend ne le fait jamais. Rien n'est installé.".into()));
        }
    }
    if p.ignorer.iter().any(|m| !motif_sur(m)) {
        return Err(refus_regles("un motif à ignorer dangereux"));
    }
    let mut cibles = Vec::new();
    let mut non_couverts = 0usize;
    let mut premier: Option<String> = None;
    for e in entrees {
        if p.ignorer.iter().any(|m| couvre(m, &e.chemin).is_some()) {
            continue;
        }
        let Some((r, reste)) = p.regles.iter().filter_map(|r| couvre(&r.depuis, &e.chemin).map(|(n, reste)| (n, r, reste))).max_by_key(|(n, _, _)| *n).map(|(_, r, reste)| (r, reste)) else {
            non_couverts += 1;
            premier.get_or_insert_with(|| e.chemin.clone());
            continue;
        };
        let racine = racine_nommee(racines, &r.vers_racine)?;
        let dest_rel = match reste {
            // Un préfixe : le reste du chemin sous `vers`.
            Some(reste) => format!("{}/{reste}", r.vers.trim_end_matches('/')),
            // Un fichier exact : `vers` est un dossier (finit par `/`) ou le nouveau nom (renommage).
            None if r.vers.ends_with('/') => format!("{}/{}", r.vers.trim_end_matches('/'), e.chemin.rsplit('/').next().unwrap_or(&e.chemin)),
            None => r.vers.clone(),
        };
        let chemin = sous_racine(&racine, &dest_rel)?;
        if chemin.is_empty() {
            return Err(refus_regles("un fichier sans destination"));
        }
        if !profondeur_sure(&racine.base, &chemin) {
            return Err(refus_regles("un fichier à la racine même de « My Games »"));
        }
        cibles.push(Cible { entree: e.clone(), racine: racine.base.clone(), chemin });
    }
    if non_couverts > 0 {
        return Err(code(
            "non_couvert",
            Erreur::Refus(format!(
                "Le plan de pose de ce mod ne dit pas où mettre {non_couverts} de ses fichiers (dont « {} ») : rien n'est installé.",
                premier.unwrap_or_default()
            )),
        ));
    }
    if cibles.is_empty() {
        return Err(refus_regles("aucun fichier à poser"));
    }
    Ok(cibles)
}

/// L'activation du savoir résolue : `fichier.racine` (un nom de racine du savoir OU un nom de base, B3 ; `appdata_local`
/// admis ICI seulement) et son chemin → base et chemin relatif à elle, revérifiés ; `valeurs` : une par action
/// `activer`.
pub fn activation_resolue(racines: &[RacineSavoir], racine: &str, chemin: &str, format: crate::mods_activation::Format, valeurs: Vec<String>) -> Resultat<ActivationCible> {
    verifier_racines(racines)?;
    let r = racine_nommee(racines, racine).map_err(|_| refus_regles("une racine d'activation inconnue"))?;
    if chemin.is_empty() || crate::decompression::chemin_sur(chemin).as_deref() != Some(chemin) {
        return Err(refus_regles("un fichier d'activation dangereux"));
    }
    let complet = sous_racine(&r, chemin)?;
    if !profondeur_sure(&r.base, &complet) {
        return Err(refus_regles("un fichier d'activation dangereux"));
    }
    if valeurs.is_empty() {
        return Err(refus_regles("une activation sans valeur"));
    }
    Ok(ActivationCible { racine: r.base.clone(), chemin: complet, format, valeurs })
}

/// Les contrôles d'une pose par règles en plus des règles elles-mêmes (M2c).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Controles {
    /// `savoir.ne_jamais_ecraser`, déjà résolu : (base, chemin relatif à elle).
    pub ne_jamais_ecraser: Vec<(String, String)>,
    /// `savoir.activation.extensions` (minuscules, avec le point) ; `None` : pas de contrôle d'extension.
    pub extensions: Option<Vec<String>>,
    /// `plan.fichiers` : le nombre de fichiers de l'archive selon Firehouse.
    pub fichiers: Option<u64>,
    /// `plan.fichiers_couverts` (posés + ignorés).
    pub fichiers_couverts: Option<u64>,
    /// M3a : un OUTIL n'ajoute que des fichiers (un fichier déjà dans le jeu : refusé, jamais remplacé).
    pub seulement_des_ajouts: bool,
}

/// I1 : aucune cible n'est un fichier de `ne_jamais_ecraser` (casse ignorée) ; sinon le mod ENTIER est refusé.
pub fn verifier_ne_jamais_ecraser(cibles: &[Cible], interdits: &[(String, String)]) -> Resultat<()> {
    for c in cibles {
        let x = c.chemin.to_lowercase();
        if interdits.iter().any(|(b, ch)| *b == c.racine && ch.to_lowercase() == x) {
            return Err(code("ne_jamais_ecraser", Erreur::Refus(format!("Ce mod remplacerait un fichier d'origine du jeu qu'il ne faut jamais écraser ({}) : rien n'est installé.", c.chemin))));
        }
    }
    Ok(())
}

/// Une extension d'activation, mise en minuscules (comparaison sans casse, Firehouse 04/12) : avec le point, ASCII,
/// courte (`.esp`) ; `None` : illisible.
fn extension_minuscule(e: &str) -> Option<String> {
    let e = e.to_ascii_lowercase();
    let r = e.strip_prefix('.')?;
    ((1..=16).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())).then_some(e)
}

/// I2 : chaque valeur d'activation correspond à un fichier posé (ou identique déjà présent) par CE plan, et à
/// l'extension attendue. `liste_texte` (plugins.txt) : la valeur FINIT par une extension listée et un fichier de ce nom
/// est posé directement dans une racine visée par les règles ; `ini_liste` (XCOM 2) : la valeur NE finit PAS par une
/// extension listée et un fichier `<valeur><extension>` est posé (sans extensions : un fichier `<valeur>.<…>`).
/// Comparaisons sans casse (confirmé par Firehouse le 04/12).
pub fn verifier_valeurs_activation(cibles: &[Cible], racines: &[RacineSavoir], p: &PoserMod, a: &ActivationCible, extensions: Option<&[String]>) -> Resultat<()> {
    use crate::mods_activation::Format;
    let refus = |v: &str| Erreur::Refus(format!("Ce mod demande d'activer « {v} », mais ne pose aucun fichier de ce nom : rien n'est installé."));
    let extensions: Option<Vec<String>> = match extensions {
        None => None,
        Some(ex) => Some(ex.iter().map(|e| extension_minuscule(e)).collect::<Option<Vec<_>>>().filter(|e| !e.is_empty()).ok_or_else(|| refus_savoir("des extensions d'activation illisibles"))?),
    };
    let extensions = extensions.as_deref();
    let nom_de = |c: &Cible| c.chemin.rsplit('/').next().unwrap_or(&c.chemin).to_lowercase();
    for v in &a.valeurs {
        let bas = v.to_lowercase();
        let finit = |ex: &[String]| ex.iter().any(|e| bas.ends_with(e.as_str()));
        match &a.format {
            Format::ListeTexte { .. } => {
                if extensions.is_some_and(|ex| !finit(ex)) {
                    return Err(Erreur::Refus(format!("Ce mod demande d'activer « {v} », qui n'a pas l'extension attendue par ce jeu : rien n'est installé.")));
                }
                // Directement dans une racine visée par une règle (le dossier `Data` de Skyrim, par exemple).
                let mut trouve = false;
                for r in &p.regles {
                    let rs = racine_nommee(racines, &r.vers_racine)?;
                    let attendu = if rs.chemin.is_empty() { bas.clone() } else { format!("{}/{bas}", rs.chemin.to_lowercase()) };
                    trouve |= cibles.iter().any(|c| c.racine == rs.base && c.chemin.to_lowercase() == attendu);
                }
                if !trouve {
                    return Err(refus(v));
                }
            }
            Format::IniListe { .. } => {
                if extensions.is_some_and(finit) {
                    return Err(Erreur::Refus(format!("Ce mod demande d'activer « {v} », qui n'a pas la forme attendue par ce jeu : rien n'est installé.")));
                }
                let trouve = match extensions {
                    Some(ex) => cibles.iter().any(|c| ex.iter().any(|e| nom_de(c) == format!("{bas}{e}"))),
                    None => cibles.iter().any(|c| nom_de(c).rsplit_once('.').is_some_and(|(tige, _)| tige == bas)),
                };
                if !trouve {
                    return Err(refus(v));
                }
            }
            Format::Aucun => return Err(refus_savoir("une activation sans format")),
        }
    }
    Ok(())
}

/// Pose une archive par RÈGLES (contrat 1.62) dans une ou plusieurs racines, puis l'active ; tout l'existant est gardé
/// (copie des originaux, refus par-dessus un autre mod ou Vortex, manifeste « en cours » écrit avant, défaite en cas
/// d'échec, contrôle de place). `plafond` : la taille décompressée au plus (`taille_decompressee` du plan).
#[allow(clippy::too_many_arguments)]
pub fn installer_regles(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    plafond: u64,
    racines_savoir: &[RacineSavoir],
    regles: &PoserMod,
    activation: Option<&ActivationCible>,
    infos: &InfosPose,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    installer_regles_controlees(racines, garde, archive, plafond, racines_savoir, regles, activation, infos, &Controles::default(), progres)
}

/// `installer_regles`, avec les contrôles M2c (`ne_jamais_ecraser`, extensions, nombre de fichiers). Toujours : chaque
/// valeur d'activation doit correspondre à un fichier posé par ce plan.
#[allow(clippy::too_many_arguments)]
pub fn installer_regles_controlees(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    plafond: u64,
    racines_savoir: &[RacineSavoir],
    regles: &PoserMod,
    activation: Option<&ActivationCible>,
    infos: &InfosPose,
    controles: &Controles,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    if infos.cle.len() != 16 || !infos.cle.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Erreur::Refus("Clé de mod inattendue.".into()));
    }
    if installes_dans(garde).iter().any(|m| m.cle == infos.cle) {
        return Err(Erreur::Refus("Ce mod est déjà installé.".into()));
    }
    if let Some(a) = activation {
        if !racine_connue(&a.racine) || !chemin_relatif_sur(&a.racine, &a.chemin) || !profondeur_sure(&a.racine, &a.chemin) {
            return Err(refus_regles("un fichier d'activation dangereux"));
        }
    }
    let entrees = lister_plafonne(archive, plafond)?;
    // Le nombre de fichiers annoncé par Firehouse (`fichiers`) = celui de l'archive (dossiers non comptés) ; tous
    // couverts (posés ou ignorés).
    if let Some(n) = controles.fichiers {
        if n != entrees.len() as u64 {
            return Err(Erreur::Refus(format!(
                "L'archive du mod ne contient pas ce que Firehouse a lu ({} fichiers au lieu de {n}) : rien n'est installé.",
                entrees.len()
            )));
        }
        if controles.fichiers_couverts.is_some_and(|c| c != n) {
            return Err(refus_regles("des fichiers que le plan ne couvre pas"));
        }
    }
    let cibles = plan_regles(&entrees, racines_savoir, regles)?;
    verifier_ne_jamais_ecraser(&cibles, &controles.ne_jamais_ecraser)?;
    if controles.seulement_des_ajouts {
        for c in &cibles {
            if std::fs::symlink_metadata(racines.base_sure(&c.racine)?.join(&c.chemin)).is_ok() {
                return Err(code("ne_jamais_ecraser", Erreur::Refus(OUTIL_REMPLACERAIT.into())));
            }
        }
    }
    // M3a : un fichier de réglages protégé (`ne_jamais_ecraser`) n'est jamais écrit non plus.
    for i in &infos.ini {
        if controles.ne_jamais_ecraser.iter().any(|(b, c)| *b == i.racine && c.eq_ignore_ascii_case(&i.chemin)) {
            return Err(code("ne_jamais_ecraser", Erreur::Refus("Ce mod voudrait changer un fichier d'origine du jeu qu'il ne faut jamais écraser : rien n'est installé.".into())));
        }
    }
    if let Some(a) = activation {
        verifier_valeurs_activation(&cibles, racines_savoir, regles, a, controles.extensions.as_deref())?;
    }
    let m = Manifeste {
        cle: infos.cle.clone(),
        mod_nom: infos.mod_nom.clone(),
        fichier: infos.fichier.clone(),
        depot: infos.depot.clone(),
        tag: infos.tag.clone(),
        sha256_archive: infos.sha256_archive.clone(),
        pose_le: infos.quand.clone(),
        etat: "en_cours".into(),
        steam_buildid: infos.steam_buildid.clone(),
        revision_savoir: infos.revision_savoir.clone(),
        revision_plan: infos.revision_plan.clone(),
        version_jeu: infos.version_jeu.clone(),
        domaine: infos.domaine.clone(),
        mod_id: infos.mod_id,
        file_id: infos.file_id,
        sauvegardes: infos.sauvegardes.clone(),
        outil: infos.outil.clone(),
        outils_requis: infos.outils_requis.clone(),
        a_activer: infos.a_activer.clone(),
        ..Default::default()
    };
    poser(racines, garde, archive, cibles, m, activation, &infos.ini, progres)
}

// ---------------------------------------------------------------------------------------------------------------
// M2c (04/12) : la consommation du contrat 1.62 sur ses exemples RÉELS — savoir revérifié, plan prêt, pose, activation,
// manifeste. Rien n'est encore branché à l'interface.
// ---------------------------------------------------------------------------------------------------------------

/// L'activation du savoir, lue À PLAT (`{fichier: {racine, chemin}, format, section, cle | prefixe_actif, encodage,
/// extensions}`).
#[derive(Debug, Clone, PartialEq)]
pub struct ActivationSavoir {
    pub racine: String,
    pub chemin: String,
    pub format: crate::mods_activation::Format,
    pub extensions: Option<Vec<String>>,
}

/// Un savoir revérifié par Frogtend.
#[derive(Debug, Clone, PartialEq)]
pub struct SavoirVerifie {
    pub racines: Vec<RacineSavoir>,
    /// `None` : pas d'activation (absente, ou `aucun`).
    pub activation: Option<ActivationSavoir>,
    /// `ne_jamais_ecraser`, résolu : (base, chemin relatif à elle).
    pub ne_jamais_ecraser: Vec<(String, String)>,
}

/// Revérifie un savoir : utilisable (`valide`, `verifie` ou `a_confirmer`), racines sûres (B3), activation de format CONNU (sinon
/// mod refusé) et extensions lisibles, chaque entrée de `ne_jamais_ecraser` lisible (sinon mod ENTIER refusé).
pub fn verifier_savoir(s: &crate::nexus_relais::SavoirNexus) -> Resultat<SavoirVerifie> {
    if !s.utilisable() {
        return Err(Erreur::Refus("Firehouse ne sait pas encore comment poser les mods de ce jeu : rien n'est installé.".into()));
    }
    if s.revision.as_deref().is_none_or(|r| r.trim().is_empty()) {
        return Err(refus_savoir("sans révision"));
    }
    verifier_racines(&s.racines)?;
    let activation = match &s.activation {
        None | Some(Value::Null) => None,
        Some(v) => match crate::mods_activation::Format::depuis(v)? {
            crate::mods_activation::Format::Aucun => None,
            format => {
                let f = v.get("fichier").ok_or_else(|| refus_savoir("un fichier d'activation absent"))?;
                let racine = f.get("racine").and_then(Value::as_str).ok_or_else(|| refus_savoir("un fichier d'activation illisible"))?;
                let chemin = f.get("chemin").and_then(Value::as_str).ok_or_else(|| refus_savoir("un fichier d'activation illisible"))?;
                lieu_du_savoir(&s.racines, f).ok_or_else(|| refus_savoir("un fichier d'activation dangereux"))?;
                let extensions = match v.get("extensions") {
                    None | Some(Value::Null) => None,
                    Some(Value::Array(l)) => {
                        let ex: Option<Vec<String>> = l.iter().map(|e| e.as_str().and_then(extension_minuscule)).collect();
                        Some(ex.filter(|e| !e.is_empty()).ok_or_else(|| refus_savoir("des extensions d'activation illisibles"))?)
                    }
                    Some(_) => return Err(refus_savoir("des extensions d'activation illisibles")),
                };
                Some(ActivationSavoir { racine: racine.into(), chemin: chemin.into(), format, extensions })
            }
        },
    };
    // `exe` (4.41.5) : `{racine, chemin}` ou `null` ; jamais sous AppData, toujours un `.exe`.
    if s.exe.as_ref().is_some_and(|v| !v.is_null()) && exe_du_savoir(s).is_none() {
        return Err(refus_savoir("un programme du jeu illisible"));
    }
    let ne_jamais_ecraser = s
        .ne_jamais_ecraser
        .iter()
        .map(|v| lieu_du_savoir(&s.racines, v).ok_or_else(|| refus_savoir("une protection de fichier illisible")))
        .collect::<Resultat<Vec<_>>>()?;
    Ok(SavoirVerifie { racines: s.racines.clone(), activation, ne_jamais_ecraser })
}

/// Ce que l'orchestration sait d'une pose demandée (après le oui de la personne, l'archive téléchargée et vérifiée).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DemandeNexus {
    pub domaine: String,
    pub mod_id: u64,
    pub file_id: u64,
    pub mod_nom: String,
    /// Le nom d'origine du fichier chez Nexus.
    pub fichier: String,
    /// Le sha256 de l'archive annoncé par `obtenir` (recalculé ici sur le fichier).
    pub sha256_archive: String,
    pub quand: String,
    pub steam_buildid: Option<String>,
    /// La version du jeu notée à la pose.
    pub version_jeu: Option<String>,
    /// La personne a accepté l'avertissement d'une compatibilité `false` de certitude moyenne.
    pub avertissement_accepte: bool,
    /// Les `mod_id` (même domaine) déjà posés par Frogtend : les prérequis du plan doivent y être.
    pub prerequis_poses: Vec<u64>,
    /// Les noms des prérequis (lus dans la fiche), pour les dire ; un prérequis sans nom est dit « mod <id> ».
    pub noms_prerequis: std::collections::HashMap<u64, String>,
    /// La `revision_plan` du plan que la personne a VU quand elle a dit oui : le plan posé doit être le même.
    pub revision_plan_acceptee: Option<String>,
    /// M3a : les outils du registre (lu chez Firehouse par l'appelant), avec l'archive téléchargée et vérifiée de ceux
    /// qui sont à poser (ou à mettre à jour).
    pub outils: Vec<OutilFourni>,
    /// M3a : les outils dont la personne a accepté la mise à jour (une révision autre que celle posée).
    pub outils_maj: Vec<String>,
}

/// M3a : un outil du registre, et son archive (téléchargée et vérifiée) quand il est à poser.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OutilFourni {
    pub outil: crate::nexus_relais::OutilNexus,
    pub archive: Option<PathBuf>,
}

/// M3a : ce que la pose a fait des outils (pour le retour de pose) : posés dans cette opération, et celui qui a échoué.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SuiviPose {
    pub outils_poses: Vec<String>,
    pub outil_en_echec: Option<String>,
    /// Le code du refus (liste fermée du retour de pose), noté LÀ où il s'est produit ; `None` : inconnu.
    pub code: Option<&'static str>,
    /// Ce qui n'a pas pu être défait après un échec (clé d'outil et étape : `retrait`, `remise`) — journalisé.
    pub echecs_defaite: Vec<String>,
}

/// Les `mod_id` des mods de Nexus de ce domaine posés par Frogtend dans ce dossier de garde (manifestes lus).
pub fn mods_nexus_poses(garde: &Path, domaine: &str) -> Vec<u64> {
    installes_dans(garde).into_iter().filter(|m| m.etat == "installe" && m.domaine.as_deref() == Some(domaine)).filter_map(|m| m.mod_id).collect()
}

/// M3a : ce qu'il faut faire d'un outil exigé par un plan.
#[derive(Debug, Clone, PartialEq)]
pub enum BesoinOutil {
    /// Déjà posé par Frogtend dans ce jeu (même révision ; ou une autre, gardée faute d'accord pour la mise à jour).
    Rien,
    /// Absent : à poser.
    Poser,
    /// Posé avec une autre révision, mise à jour acceptée par la personne.
    MettreAJour,
}

/// M3a : le manifeste de l'outil `cle` posé dans ce dossier de garde, s'il y en a un.
pub fn outil_pose(garde: &Path, cle: &str) -> Option<Manifeste> {
    installes_dans(garde).into_iter().find(|m| m.outil.as_ref().is_some_and(|o| o.cle == cle))
}

/// M3a : un outil de portée `jeu` seulement (portée `pc` : pas encore géré) ; une pose d'outil interrompue se répare
/// d'abord (« Mes mods »). Une révision différente n'est JAMAIS remplacée sans l'accord de la personne (`maj_acceptee`).
pub fn besoin_outil(garde: &Path, o: &crate::nexus_relais::OutilNexus, maj_acceptee: bool) -> Resultat<BesoinOutil> {
    if o.portee != "jeu" {
        return Err(crate::mods_outils::pas_encore_gere(if o.portee == "pc" { "un outil installé pour tout le PC" } else { "un outil d'une portée inconnue" }));
    }
    match outil_pose(garde, &o.cle) {
        None => Ok(BesoinOutil::Poser),
        Some(m) if m.etat != "installe" => Err(Erreur::Refus(format!(
            "L'installation de « {} » a été interrompue : remets d'abord le jeu comme avant depuis « Mes mods ». Rien n'est installé.",
            o.nom
        ))),
        Some(m) if m.outil.as_ref().is_some_and(|x| x.revision == o.revision) => Ok(BesoinOutil::Rien),
        Some(_) if maj_acceptee => Ok(BesoinOutil::MettreAJour),
        Some(_) => Ok(BesoinOutil::Rien),
    }
}

/// M3a : le gestionnaire du savoir (`frogtend` par défaut : absent ou `null`). Un autre (`fluffy`, `openkh`, ou inconnu) :
/// Frogtend ne pose lui-même que des OUTILS (`installer_outil`) ; toute autre action fait refuser le mod.
pub fn verifier_gestionnaire(s: &crate::nexus_relais::SavoirNexus, seulement_des_outils: bool) -> Resultat<()> {
    let nom = match &s.gestionnaire {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::String(g)) if g == "frogtend" => return Ok(()),
        Some(Value::String(g)) if g == "fluffy" => "Fluffy Mod Manager",
        Some(Value::String(g)) if g == "openkh" => "OpenKH",
        Some(_) => "un autre gestionnaire de mods",
    };
    if seulement_des_outils {
        return Ok(());
    }
    Err(Erreur::Refus(format!("Les mods de ce jeu passent par {nom} : Frogtend ne les pose pas lui-même. Rien n'est installé.")))
}

/// M3a : une clé `ini_cle` résolue : `racine` est un nom de racine du savoir ou de base (B3), toujours une base de POSE
/// (jamais `AppData\Local`), le chemin revérifié.
pub fn ini_resolue(racines: &[RacineSavoir], ic: &crate::mods_outils::IniCle) -> Resultat<IniCible> {
    let r = racine_nommee(racines, &ic.racine).map_err(|_| refus_regles("un fichier de réglages dans un dossier inconnu"))?;
    if !base_de_pose(&r.base) {
        return Err(Erreur::Refus("Ce mod voudrait écrire un réglage dans « AppData » : Frogtend ne le fait pas. Rien n'est installé.".into()));
    }
    let complet = sous_racine(&r, &ic.chemin)?;
    if complet.is_empty() || !profondeur_sure(&r.base, &complet) || !chemin_relatif_sur(&r.base, &complet) {
        return Err(refus_regles("un fichier de réglages dangereux"));
    }
    Ok(IniCible { racine: r.base, chemin: complet, ic: ic.clone() })
}

/// M3a : un outil prêt à poser — son `installation` (une seule action `poser_mod`, toutes ses règles vers la base `jeu` :
/// contrat 1.63 lot 1), ses DLL « proxy » contrôlées, son archive vérifiée (sha256 recalculé = `fichier.sha256`).
fn preparer_outil(racines: &Racines, garde: &Path, f: &OutilFourni, interdits: &[(String, String)]) -> Resultat<(PoserMod, PathBuf)> {
    use crate::nexus_relais::ActionPlan;
    let o = &f.outil;
    if !o.sain() {
        return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
    }
    let actions = crate::nexus_relais::analyser_actions(&o.installation)?;
    let regles = match actions.as_slice() {
        [ActionPlan::PoserMod(p)] => p.clone(),
        [] => return Err(crate::mods_outils::pas_encore_gere("un outil sans installation décrite")),
        _ => return Err(crate::mods_outils::pas_encore_gere("une installation d'outil en plusieurs étapes")),
    };
    if regles.regles.iter().any(|r| r.vers_racine != RACINE_JEU) {
        return Err(crate::mods_outils::pas_encore_gere("un outil posé hors du dossier du jeu"));
    }
    let archive = f.archive.clone().ok_or_else(|| Erreur::Refus(format!("L'archive de « {} » n'est pas sur le PC : rien n'est installé.", o.nom)))?;
    let sha = empreinte_sure(&archive)?;
    if !sha.eq_ignore_ascii_case(&o.fichier.sha256) {
        return Err(code("sha_different", Erreur::Conflit("L'archive de l'outil n'est pas celle que Firehouse annonce : rien n'est installé. Réessaie.".into())));
    }
    let de_frogtend: Vec<String> = installes_dans(garde).into_iter().flat_map(|m| m.fichiers).filter(|p| p.racine == RACINE_JEU).map(|p| p.chemin).collect();
    crate::mods_outils::verifier_dll_proxy(&racines.jeu, &o.dll_proxy, &de_frogtend)?;
    // Un outil n'AJOUTE que des fichiers : jamais un fichier déjà dans le jeu (sauf ceux de sa version posée, retirés
    // avant par sa mise à jour), jamais un fichier protégé par le savoir.
    let cibles = plan_regles(&lister(&archive)?, &[], &regles)?;
    verifier_ne_jamais_ecraser(&cibles, interdits)?;
    let siens: Vec<String> = outil_pose(garde, &o.cle).map(|m| m.fichiers.into_iter().map(|p| p.chemin.to_lowercase()).collect()).unwrap_or_default();
    for c in &cibles {
        if std::fs::symlink_metadata(racines.jeu.join(&c.chemin)).is_ok() && !siens.contains(&c.chemin.to_lowercase()) {
            return Err(code("ne_jamais_ecraser", Erreur::Refus(OUTIL_REMPLACERAIT.into())));
        }
    }
    Ok((regles, archive))
}

/// M3a : un outil ne remplace jamais un fichier déjà dans le jeu.
pub const OUTIL_REMPLACERAIT: &str = "Cet outil remplacerait un fichier déjà dans le dossier du jeu : Frogtend ne pose un outil que s'il ne remplace rien. Rien n'est installé.";

fn empreinte_sure(p: &Path) -> Resultat<String> {
    crate::sauvegarde::empreinte(p)
}

/// M3a : pose un outil (après `preparer_outil`) par le même moteur qu'un mod : manifeste propre à l'outil (clé, version,
/// révision, sha256 de son archive), originaux gardés, défaite en cas d'échec.
#[allow(clippy::too_many_arguments)]
fn poser_outil(
    racines: &Racines,
    garde: &Path,
    o: &crate::nexus_relais::OutilNexus,
    regles: &PoserMod,
    archive: &Path,
    d: &DemandeNexus,
    interdits: &[(String, String)],
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    let infos = InfosPose {
        cle: crate::mods_outils::cle_manifeste_outil(&o.cle),
        mod_nom: o.nom.trim().chars().take(200).collect(),
        fichier: o.fichier.nom_d_origine.trim().chars().take(260).collect(),
        depot: format!("outil/{}", o.cle),
        tag: o.revision.clone(),
        sha256_archive: o.fichier.sha256.to_ascii_lowercase(),
        quand: d.quand.clone(),
        steam_buildid: d.steam_buildid.clone(),
        version_jeu: d.version_jeu.clone(),
        // Le jeu de Nexus (pour le retour de pose d'un retrait) ; jamais de `mod_id` : un outil n'est pas un mod posé.
        domaine: Some(d.domaine.clone()),
        outil: Some(crate::mods_outils::OutilPose {
            cle: o.cle.clone(),
            nom: o.nom.trim().chars().take(200).collect(),
            version: o.version.trim().chars().take(100).collect(),
            revision: o.revision.clone(),
            sha256: o.fichier.sha256.to_ascii_lowercase(),
        }),
        ..Default::default()
    };
    let controles = Controles { ne_jamais_ecraser: interdits.to_vec(), seulement_des_ajouts: true, ..Default::default() };
    installer_regles_controlees(racines, garde, archive, DECOMPRESSE_MAX, &[], regles, None, &infos, &controles, progres)
}

/// M3a : l'ancien outil retiré pour sa mise à jour : ses fichiers et son manifeste sont COPIÉS sur le disque, dans
/// `<garde>/<clé>-maj-<n>/` (`fichiers/…` et `manifeste.json`), AVANT le retrait — une coupure en route laisse de quoi
/// le remettre (`reprendre_mises_a_jour_abandonnees`).
struct AncienOutil {
    dossier: PathBuf,
}

/// Un manifeste lu sur le disque, plafonné (4 Mo) ; illisible : refus.
fn lire_manifeste_plafonne(f: &Path) -> Resultat<Manifeste> {
    let illisible = || Erreur::Disque("Le manifeste de l'outil est illisible : rien n'est touché.".into());
    if std::fs::metadata(f).map(|m| m.len()).unwrap_or(u64::MAX) > 4 * 1024 * 1024 {
        return Err(illisible());
    }
    serde_json::from_slice(&std::fs::read(f)?).map_err(|_| illisible())
}

/// M3a : copie l'outil posé dans sa garde de mise à jour, puis le retire (accord de la personne pour sa nouvelle
/// version). Seulement un outil dont tous les fichiers ont été AJOUTÉS par Frogtend dans le dossier du jeu et sont
/// intacts (sinon : refusé, rien n'est touché). Un retrait qui échoue en route : l'outil est remis depuis la garde.
fn retirer_pour_mise_a_jour(racines: &Racines, garde: &Path, m: &Manifeste) -> Resultat<AncienOutil> {
    let refus = || Erreur::Refus("L'outil déjà posé a été modifié depuis : Frogtend ne le met pas à jour. Rien n'est installé.".into());
    for p in &m.fichiers {
        if p.sorte != "ajoute" || p.racine != RACINE_JEU {
            return Err(crate::mods_outils::pas_encore_gere("la mise à jour d'un outil qui remplace des fichiers du jeu"));
        }
        let f = racines.jeu.join(&p.chemin);
        if !f.is_file() || crate::sauvegarde::empreinte(&f)? != p.sha256_pose {
            return Err(refus());
        }
    }
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let dossier = garde.join(format!("{}-maj-{n}", m.cle));
    let copier = || -> Resultat<()> {
        for p in &m.fichiers {
            let vers = dossier.join("fichiers").join(&p.chemin);
            if let Some(x) = vers.parent() {
                std::fs::create_dir_all(x)?;
            }
            std::fs::copy(racines.jeu.join(&p.chemin), &vers)?;
            if crate::sauvegarde::empreinte(&vers)? != p.sha256_pose {
                return Err(Erreur::Disque("La copie de l'outil déjà posé a échoué : rien n'est installé.".into()));
            }
        }
        // Le manifeste, relu plafonné, puis réécrit par le même chemin que tous les manifestes.
        let lu = lire_manifeste_plafonne(&garde.join(format!("{}.json", m.cle)))?;
        ecrire_manifeste_sous(&dossier, "manifeste", &lu)
    };
    if let Err(e) = copier() {
        let _ = std::fs::remove_dir_all(&dossier);
        return Err(e);
    }
    let ancien = AncienOutil { dossier };
    if let Err(e) = desinstaller_racines_avec(racines, garde, &m.cle, false, true) {
        // Un retrait refusé avant de rien toucher, ou arrêté en route : remis depuis la garde.
        remettre_ancien_outil(racines, garde, &ancien.dossier)?;
        return Err(e);
    }
    Ok(ancien)
}

/// Écrit un manifeste sous `<dossier>/<nom>.json` (nom provisoire puis renommage, comme `ecrire_manifeste`).
fn ecrire_manifeste_sous(dossier: &Path, nom: &str, m: &Manifeste) -> Resultat<()> {
    std::fs::create_dir_all(dossier)?;
    let f = dossier.join(format!("{nom}.json"));
    let tmp = dossier.join(format!("{nom}.json.tmp"));
    std::fs::write(&tmp, serde_json::to_vec_pretty(m).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

/// M3a : remet l'ancien outil depuis sa garde de mise à jour : chaque fichier là où il manque (vérifié par son
/// empreinte ; un fichier présent et différent : refus, rien n'est écrasé), puis son manifeste (`ecrire_manifeste`),
/// puis la garde est retirée. Toute erreur REMONTE (la garde reste alors sur le disque).
fn remettre_ancien_outil(racines: &Racines, garde: &Path, dossier: &Path) -> Resultat<()> {
    let m = lire_manifeste_plafonne(&dossier.join("manifeste.json"))?;
    if !manifeste_sain(&m, &format!("{}.json", m.cle)) || m.outil.is_none() {
        return Err(Erreur::Disque("La garde de mise à jour de l'outil est illisible : elle est laissée telle quelle.".into()));
    }
    for p in &m.fichiers {
        let dest = racines.jeu.join(&p.chemin);
        let src = dossier.join("fichiers").join(&p.chemin);
        if dest.exists() {
            if crate::sauvegarde::empreinte(&dest)? != p.sha256_pose {
                return Err(Erreur::Refus("Un fichier de l'ancien outil a été remplacé entre-temps : Frogtend ne l'écrase pas. La copie reste dans ses données.".into()));
            }
            continue;
        }
        if let Some(x) = dest.parent() {
            std::fs::create_dir_all(x)?;
        }
        poser_fichier(&src, &dest)?;
        if crate::sauvegarde::empreinte(&dest)? != p.sha256_pose {
            return Err(Erreur::Disque("La remise de l'ancien outil a échoué : sa copie reste dans les données de Frogtend.".into()));
        }
    }
    ecrire_manifeste(garde, &m)?;
    std::fs::remove_dir_all(dossier)?;
    Ok(())
}

/// M3a : les gardes de mise à jour d'outil laissées par une coupure (`<clé>-maj-<n>/`) : l'outil est remis quand aucun
/// manifeste de cette clé n'existe plus ; la garde est simplement retirée quand la nouvelle version est posée en entier
/// (`installe`) ; une pose de la nouvelle version interrompue (`en_cours`) : la garde est laissée (« Remettre le jeu
/// comme avant » d'abord). Rend les clés dont la remise a échoué (à journaliser).
pub fn reprendre_mises_a_jour_abandonnees(racines: &Racines, garde: &Path) -> Vec<String> {
    let Ok(l) = std::fs::read_dir(garde) else { return Vec::new() };
    let poses = installes_dans(garde);
    let mut echecs = Vec::new();
    for e in l.flatten() {
        let nom = e.file_name().to_string_lossy().to_string();
        let Some((cle, n)) = nom.split_once("-maj-") else { continue };
        let sure = cle.len() == 16 && cle.chars().all(|c| c.is_ascii_hexdigit()) && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
        if !sure || !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        match poses.iter().find(|m| m.cle == cle) {
            Some(m) if m.etat == "installe" => {
                let _ = std::fs::remove_dir_all(e.path());
            }
            Some(_) => {}
            None => {
                if remettre_ancien_outil(racines, garde, &e.path()).is_err() {
                    echecs.push(format!("{cle} remise"));
                }
            }
        }
    }
    echecs
}

/// M2c : la pose complète d'un fichier de mod de Nexus d'après le contrat 1.62, sur une archive DÉJÀ téléchargée.
pub fn installer_plan_nexus(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    savoir: &crate::nexus_relais::SavoirNexus,
    plan: &crate::nexus_relais::PlanNexus,
    d: &DemandeNexus,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    installer_plan_nexus_complet(racines, garde, archive, savoir, plan, d, &mut SuiviPose::default(), progres)
}

/// M2c + M3a : la pose complète d'un fichier de mod de Nexus (contrats 1.62 et 1.63 lot 1), sur une archive DÉJÀ
/// téléchargée : savoir revérifié (gestionnaire compris) → plan `pret` (le bon mod, la bonne révision du savoir,
/// compatibilité, empreinte de l'archive) → actions analysées (prérequis déjà posés par Frogtend ; outils du registre ;
/// clés `ini_cle` résolues ; gestes à la main lisibles) → tout ce qui se vérifie sans rien toucher → OUTILS (dans l'ordre
/// du plan, chacun avec son manifeste) → le mod (`ini_cle`, puis ses fichiers, puis son activation). Tout échec DÉFAIT
/// ce qui a été posé dans cette opération (outils compris ; un outil mis à jour est remis dans sa version d'avant). Le
/// jeu doit être libre (`jeu_libre_pour_une_pose`), vérifié par l'appelant juste avant. `suivi` : les outils posés, et
/// celui qui a échoué (le retour de pose).
#[allow(clippy::too_many_arguments)]
pub fn installer_plan_nexus_complet(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    savoir: &crate::nexus_relais::SavoirNexus,
    plan: &crate::nexus_relais::PlanNexus,
    d: &DemandeNexus,
    suivi: &mut SuiviPose,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    let (r, code) = avec_code(|| installer_plan_nexus_interne(racines, garde, archive, savoir, plan, d, suivi, progres));
    if r.is_err() {
        suivi.code = code;
    }
    r
}

#[allow(clippy::too_many_arguments)]
fn installer_plan_nexus_interne(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    savoir: &crate::nexus_relais::SavoirNexus,
    plan: &crate::nexus_relais::PlanNexus,
    d: &DemandeNexus,
    suivi: &mut SuiviPose,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    use crate::nexus_relais::ActionPlan;
    // Une mise à jour d'outil abandonnée par une coupure : remise d'abord (ses échecs sont dits au journal).
    suivi.echecs_defaite.extend(reprendre_mises_a_jour_abandonnees(racines, garde));
    if !crate::nexus_relais::domaine_valable(&d.domaine) {
        return Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()));
    }
    // 1. Le savoir, revérifié ; pour CE jeu (son `jeu` est exigé).
    let sv = verifier_savoir(savoir)?;
    if savoir.jeu.as_deref() != Some(d.domaine.as_str()) {
        return Err(refus_savoir("un autre jeu"));
    }
    // 2. Le plan : prêt, pour CE mod et CE fichier, calculé sur CE savoir.
    if plan.etat != "pret" {
        return Err(Erreur::Refus("Le plan de pose de ce mod n'est pas prêt : rien n'est installé.".into()));
    }
    if plan.jeu.as_deref() != Some(d.domaine.as_str()) || plan.mod_id != Some(d.mod_id) || plan.file_id != Some(d.file_id) {
        return Err(refus_regles("un plan pour un autre mod"));
    }
    if plan.revision_savoir.is_none() || plan.revision_savoir != savoir.revision {
        return Err(code("plan_change", Erreur::Conflit("Ce que Firehouse sait de ce jeu a changé depuis le plan : relis-le avant de poser.".into())));
    }
    if plan.revision_plan.as_deref().is_none_or(|r| r.trim().is_empty()) {
        return Err(refus_regles("sans révision"));
    }
    if d.revision_plan_acceptee.is_none() || d.revision_plan_acceptee != plan.revision_plan {
        return Err(code("plan_change", Erreur::Conflit("Le mod a changé chez Firehouse depuis ton accord : relis ce qui sera posé et redis oui.".into())));
    }
    // 3. La compatibilité (absente ou `null` : inconnue, jamais bloquante ; `en_cours` ne veut jamais dire compatible).
    if let Some(Some(c)) = &plan.compatibilite {
        if c.compatible == Some(false) {
            let raison = c.raison.as_deref().map(str::trim).filter(|r| !r.is_empty()).map(|r| format!(" ({r})")).unwrap_or_default();
            if c.certitude.as_deref() == Some("haute") {
                return Err(Erreur::Refus(format!("Ce mod n'est pas compatible avec ta version du jeu{raison} : il n'est pas posé.")));
            }
            if !d.avertissement_accepte {
                return Err(Erreur::Refus(format!("Ce mod n'est peut-être pas compatible avec ta version du jeu{raison} : confirme d'abord.")));
            }
        }
    }
    // 4. L'archive : celle annoncée (sha256 recalculé sur le fichier, jamais cru sur parole), et celle du plan.
    let sha = crate::sauvegarde::empreinte(archive)?;
    if !sha.eq_ignore_ascii_case(d.sha256_archive.trim()) || plan.archive_sha256.as_deref().is_some_and(|p| !sha.eq_ignore_ascii_case(p.trim())) {
        return Err(code("sha_different", Erreur::Conflit("L'archive du mod n'est pas celle que Firehouse a lue : rien n'est installé. Redemande-la.".into())));
    }
    // 5. Les actions, une à une (liste fermée).
    let actions = crate::nexus_relais::analyser_actions(&plan.actions)?;
    // M3a : le gestionnaire du jeu (autre que Frogtend : seulement des outils) ; les gestes à la main, lisibles.
    verifier_gestionnaire(savoir, actions.iter().all(|a| matches!(a, ActionPlan::InstallerOutil(_))))?;
    let a_activer = crate::nexus_relais::gestes_a_la_main(&plan.a_la_main)?;
    let mut poses: Vec<&PoserMod> = Vec::new();
    let mut valeurs: Vec<String> = Vec::new();
    let mut manquants: Vec<String> = Vec::new();
    let mut outils_requis: Vec<String> = Vec::new();
    let mut ini: Vec<IniCible> = Vec::new();
    for a in &actions {
        match a {
            ActionPlan::InstallerPrerequis { mod_id, .. } => {
                if !d.prerequis_poses.contains(mod_id) {
                    manquants.push(match d.noms_prerequis.get(mod_id).map(|n| n.trim()).filter(|n| !n.is_empty()) {
                        Some(n) => format!("« {n} » (mod {mod_id})"),
                        None => format!("mod {mod_id}"),
                    });
                }
            }
            ActionPlan::PoserMod(p) => poses.push(p),
            ActionPlan::Activer(v) => valeurs.push(v.clone()),
            ActionPlan::InstallerOutil(c) => {
                if !outils_requis.contains(c) {
                    outils_requis.push(c.clone());
                }
            }
            ActionPlan::IniCle(ic) => ini.push(ini_resolue(&sv.racines, ic)?),
        }
    }
    if !manquants.is_empty() {
        return Err(code("prerequis_refuse", Erreur::Refus(format!("Ce mod a besoin d'abord de : {}. Pose-le(s) avant : rien n'est installé.", manquants.join(", ")))));
    }
    let [regles] = poses.as_slice() else {
        return Err(refus_regles(if poses.is_empty() { "rien à poser" } else { "plusieurs poses" }));
    };
    // M3a : chaque outil exigé est dans le registre (clé inconnue : mod refusé) ; ce qu'il faut en faire.
    let mut a_faire: Vec<(&OutilFourni, BesoinOutil)> = Vec::new();
    for c in &outils_requis {
        let f = d
            .outils
            .iter()
            .find(|f| f.outil.cle == *c && f.outil.sain())
            .ok_or_else(|| Erreur::Refus("Ce mod demande un outil que Firehouse ne décrit pas (ou plus) : rien n'est installé.".into()))?;
        let b = besoin_outil(garde, &f.outil, d.outils_maj.contains(c))?;
        a_faire.push((f, b));
    }
    // 6. L'activation : seulement si le savoir en a une (une valeur sans fichier d'activation : refusée).
    let activation = match (&sv.activation, valeurs.is_empty()) {
        (_, true) => None,
        (None, false) => return Err(refus_savoir("une activation demandée sans fichier d'activation")),
        (Some(a), false) => Some(activation_resolue(&sv.racines, &a.racine, &a.chemin, a.format.clone(), valeurs)?),
    };
    let (Some(plafond), Some(fichiers), Some(couverts)) = (plan.taille_decompressee, plan.fichiers, plan.fichiers_couverts) else {
        return Err(refus_regles("des tailles absentes"));
    };
    let controles = Controles {
        ne_jamais_ecraser: sv.ne_jamais_ecraser.clone(),
        extensions: sv.activation.as_ref().and_then(|a| a.extensions.clone()),
        fichiers: Some(fichiers),
        fichiers_couverts: Some(couverts),
        seulement_des_ajouts: false,
    };
    let cle = cle_nexus(&d.domaine, d.mod_id, d.file_id);
    if installes_dans(garde).iter().any(|m| m.cle == cle) {
        return Err(Erreur::Refus("Ce mod est déjà installé.".into()));
    }
    // M3a : ce qui se vérifie sans rien toucher, AVANT le premier outil : les règles du mod sur ses vraies entrées, les
    // fichiers protégés, chaque outil (archive, DLL d'un autre chargeur, installation).
    if !a_faire.iter().all(|(_, b)| *b == BesoinOutil::Rien) {
        let entrees = lister_plafonne(archive, plafond)?;
        verifier_ne_jamais_ecraser(&plan_regles(&entrees, &sv.racines, regles)?, &controles.ne_jamais_ecraser)?;
    }
    // Les réglages (`ini_cle`) calculés À BLANC avant le premier outil (rien n'est écrit).
    verifier_ini_a_blanc(racines, garde, &ini)?;
    let mut prets: Vec<(&OutilFourni, BesoinOutil, PoserMod, PathBuf)> = Vec::new();
    for (f, b) in a_faire {
        if b == BesoinOutil::Rien {
            continue;
        }
        match preparer_outil(racines, garde, f, &sv.ne_jamais_ecraser) {
            Ok((r, a)) => prets.push((f, b, r, a)),
            Err(e) => {
                suivi.outil_en_echec = Some(f.outil.cle.clone());
                return Err(e);
            }
        }
    }
    // 7. Les outils, dans l'ordre du plan. Un échec défait ce qui a été posé dans cette opération.
    let mut poses_ici: Vec<String> = Vec::new();
    let mut anciens: Vec<AncienOutil> = Vec::new();
    // Rend ce qui n'a pas pu être défait (clé d'outil et étape), pour le journal.
    let defaire_tout = |poses_ici: &[String], anciens: &[AncienOutil]| -> Vec<String> {
        let mut echecs = Vec::new();
        for c in poses_ici.iter().rev() {
            if desinstaller_racines_avec(racines, garde, &crate::mods_outils::cle_manifeste_outil(c), false, true).is_err() {
                echecs.push(format!("{c} retrait"));
            }
        }
        for a in anciens.iter().rev() {
            if remettre_ancien_outil(racines, garde, &a.dossier).is_err() {
                echecs.push(format!("{} remise", a.dossier.file_name().map(|n| n.to_string_lossy().chars().take(16).collect::<String>()).unwrap_or_default()));
            }
        }
        echecs
    };
    for (f, b, r, a) in &prets {
        let o = &f.outil;
        if *b == BesoinOutil::MettreAJour {
            let Some(m) = outil_pose(garde, &o.cle) else { continue };
            match retirer_pour_mise_a_jour(racines, garde, &m) {
                Ok(x) => anciens.push(x),
                Err(e) => {
                    suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
                    suivi.outil_en_echec = Some(o.cle.clone());
                    return Err(e);
                }
            }
        }
        if let Err(e) = poser_outil(racines, garde, o, r, a, d, &sv.ne_jamais_ecraser, progres) {
            suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
            suivi.outil_en_echec = Some(o.cle.clone());
            return Err(e);
        }
        poses_ici.push(o.cle.clone());
    }
    // 8. Le mod : ses réglages (`ini_cle`), ses fichiers, son activation.
    let infos = InfosPose {
        cle,
        mod_nom: d.mod_nom.clone(),
        fichier: d.fichier.clone(),
        depot: format!("nexus/{}/{}", d.domaine, d.mod_id),
        tag: d.file_id.to_string(),
        sha256_archive: sha,
        quand: d.quand.clone(),
        steam_buildid: d.steam_buildid.clone(),
        revision_savoir: savoir.revision.clone(),
        revision_plan: plan.revision_plan.clone(),
        version_jeu: d.version_jeu.clone(),
        domaine: Some(d.domaine.clone()),
        mod_id: Some(d.mod_id),
        file_id: Some(d.file_id),
        sauvegardes: savoir.sauvegardes.clone(),
        outil: None,
        outils_requis,
        ini,
        a_activer,
    };
    match installer_regles_controlees(racines, garde, archive, plafond, &sv.racines, regles, activation.as_ref(), &infos, &controles, progres) {
        Ok(b) => {
            suivi.outils_poses = poses_ici;
            // La mise à jour a réussi : les gardes des anciennes versions partent.
            for a in &anciens {
                let _ = std::fs::remove_dir_all(&a.dossier);
            }
            Ok(b)
        }
        Err(e) => {
            suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
            Err(e)
        }
    }
}

/// Course jeu/mod : juste avant une pose (l'archive a pu mettre longtemps à venir), le jeu est toujours libre — aucun
/// programme lancé depuis son dossier (tous les jeux, pas seulement ceux des boutiques), aucune partie suivie par le menu
/// en jeu. À appeler APRÈS `Noyau::occuper_si_libre` (qui empêche un lancement pendant la pose).
pub fn jeu_libre_pour_une_pose(dossier_jeu: &Path, partie_en_cours: bool) -> Resultat<()> {
    if partie_en_cours || !crate::lancement::processus_du_dossier(dossier_jeu).is_empty() {
        return Err(code("jeu_occupe", Erreur::Refus("Le jeu est ouvert : ferme-le avant de poser un mod.".into())));
    }
    Ok(())
}

/// La version du programme du jeu d'après `savoir.exe` (`{racine, chemin}`, annoncé pour Firehouse 4.41.5 ; absent :
/// `None`, pas de `version_exe`). La racine est un nom de racine du savoir ou de base (B3), le chemin revérifié, sans
/// lien sous la base ; la version est la `ProductVersion` du programme, telle quelle (sinon sa `FileVersion`).
pub fn version_exe_du_savoir(s: &crate::nexus_relais::SavoirNexus, racines: &Racines) -> Option<String> {
    let (base, chemin) = exe_du_savoir(s)?;
    let b = racines.base_sure(&base).ok()?;
    let exe = b.join(&chemin);
    if crate::garde::lien_entre(b, &exe) || !exe.is_file() {
        return None;
    }
    version_produit(&exe)
}

/// `savoir.exe` résolu (base, chemin) : jamais sous `appdata_local`, toujours un `.exe` (casse ignorée) ; `None` : absent,
/// `null` ou illisible.
fn exe_du_savoir(s: &crate::nexus_relais::SavoirNexus) -> Option<(String, String)> {
    let v = s.exe.as_ref().filter(|v| v.is_object())?;
    let (base, chemin) = lieu_du_savoir(&s.racines, v)?;
    (base != RACINE_APPDATA_LOCAL && chemin.to_ascii_lowercase().ends_with(".exe")).then_some((base, chemin))
}

/// La `ProductVersion` d'un programme (`StringFileInfo`, première traduction déclarée), telle quelle ; vide : sa
/// `FileVersion`. `None` : pas de ressource de version.
#[cfg(windows)]
pub fn version_produit(p: &Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    let large: Vec<u16> = p.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let w = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    // SAFETY: tampon à nous, de la taille annoncée par Windows ; les pointeurs rendus par VerQueryValueW pointent dedans
    // (longueurs vérifiées avant lecture).
    unsafe {
        let n = GetFileVersionInfoSizeW(PCWSTR(large.as_ptr()), None);
        if n == 0 || n > 16 * 1024 * 1024 {
            return None;
        }
        let mut tampon = vec![0u8; n as usize];
        GetFileVersionInfoW(PCWSTR(large.as_ptr()), None, n, tampon.as_mut_ptr() as *mut _).ok()?;
        let lire = |cle: &str| -> Option<String> {
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut taille = 0u32;
            let c = w(cle);
            if !VerQueryValueW(tampon.as_ptr() as *const _, PCWSTR(c.as_ptr()), &mut ptr, &mut taille).as_bool() || ptr.is_null() || taille == 0 {
                return None;
            }
            let fin = tampon.as_ptr() as usize + tampon.len();
            if (ptr as usize) < tampon.as_ptr() as usize || ptr as usize + taille as usize * 2 > fin {
                return None;
            }
            let t = std::slice::from_raw_parts(ptr as *const u16, taille as usize);
            let t: Vec<u16> = t.iter().copied().take_while(|c| *c != 0).collect();
            Some(String::from_utf16_lossy(&t).trim().to_string()).filter(|s| !s.is_empty())
        };
        // Les traductions déclarées (langue, page de code) ; à défaut, les deux plus courantes.
        let mut codes: Vec<String> = Vec::new();
        let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut taille = 0u32;
        let t = w("\\VarFileInfo\\Translation");
        if VerQueryValueW(tampon.as_ptr() as *const _, PCWSTR(t.as_ptr()), &mut ptr, &mut taille).as_bool() && !ptr.is_null() {
            let fin = tampon.as_ptr() as usize + tampon.len();
            if ptr as usize >= tampon.as_ptr() as usize && ptr as usize + taille as usize <= fin {
                let l = std::slice::from_raw_parts(ptr as *const u16, taille as usize / 2);
                for paire in l.chunks_exact(2) {
                    codes.push(format!("{:04x}{:04x}", paire[0], paire[1]));
                }
            }
        }
        codes.extend(["040904b0".to_string(), "040904e4".to_string()]);
        for cle in ["ProductVersion", "FileVersion"] {
            for c in &codes {
                if let Some(v) = lire(&format!("\\StringFileInfo\\{c}\\{cle}")) {
                    return Some(v);
                }
            }
        }
        None
    }
}

#[cfg(not(windows))]
pub fn version_produit(_p: &Path) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Le vrai fichier « Fusion Fix » de Firehouse (relevé du 19/10).
    fn fusion() -> Value {
        let v: Value = serde_json::from_str(include_str!("../fixtures/simule/triche-ultimate-spider-man.json")).unwrap();
        v["mods"].as_array().unwrap().iter().find(|m| m["nom"] == "Fusion Fix").unwrap()["fichiers"][0].clone()
    }

    fn zip_de(f: &Path, fichiers: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(f).unwrap());
        for (nom, c) in fichiers {
            if nom.ends_with('/') {
                z.add_directory(*nom, zip::write::SimpleFileOptions::default()).unwrap();
            } else {
                z.start_file(*nom, zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(c).unwrap();
            }
        }
        z.finish().unwrap();
    }

    /// Un 7z sur mesure (noms bruts : les pièges s'y écrivent tels quels) ; `attributs` pour une entrée lien.
    fn sept_de(f: &Path, fichiers: &[(&str, &[u8])], lien: Option<&str>) {
        let mut w = sevenz_rust::SevenZWriter::create(f).unwrap();
        for (nom, c) in fichiers {
            let mut e = sevenz_rust::SevenZArchiveEntry::new();
            e.name = nom.to_string();
            if nom.ends_with('/') {
                e.name = nom.trim_end_matches('/').to_string();
                e.is_directory = true;
                w.push_archive_entry::<&[u8]>(e, None).unwrap();
                continue;
            }
            e.has_stream = true;
            if lien == Some(*nom) {
                e.has_windows_attributes = true;
                e.windows_attributes = 0x400;
            }
            w.push_archive_entry(e, Some(*c)).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn un_mod_en_7z_s_installe_et_se_retire_comme_un_zip() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("jeu.exe"), b"jeu").unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"original").unwrap();
        let a = d.path().join("mod.7z");
        sept_de(&a, &[("MonMod/", b""), ("MonMod/dsound.dll", b"du mod"), ("MonMod/scripts/Fix.asi", b"asi")], None);
        assert_eq!(format_mod(&a), Some(FormatMod::SeptZ));
        let f = FichierMod { nom: "mod.7z".into(), taille: 1, sha256: None, url: String::new(), depot: "nexus/jeu/1".into(), tag: "2".into(), a_confirmer: true, dossier: String::new() };
        let b = installer(&jeu, &a, &f, "Mon mod", "abc", "", true, "2026-10-20").unwrap();
        assert_eq!(b, Bilan { ajoutes: 1, remplaces: 1, identiques: 0 });
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"du mod");
        assert_eq!(std::fs::read(jeu.join("scripts/Fix.asi")).unwrap(), b"asi");
        assert!(!dossier_mods(&jeu).join(f.cle()).join("brut").exists(), "le dossier de travail du 7z est retiré");
        desinstaller(&jeu, &f.cle()).unwrap();
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"original");
        assert!(!jeu.join("scripts").exists());
    }

    #[test]
    fn l_installation_dit_ou_elle_en_est_pour_un_zip_comme_pour_un_7z() {
        for ext in ["zip", "7z"] {
            let d = tempfile::tempdir().unwrap();
            let jeu = d.path().join("Jeu");
            std::fs::create_dir_all(&jeu).unwrap();
            let a = d.path().join(format!("m.{ext}"));
            let fichiers: &[(&str, &[u8])] = &[("a.dll", b"12345"), ("b/c.ini", b"678")];
            if ext == "zip" { zip_de(&a, fichiers) } else { sept_de(&a, fichiers, None) }
            let vus = std::sync::Mutex::new(Vec::new());
            let f = FichierMod { nom: format!("m.{ext}"), taille: 1, sha256: None, url: String::new(), depot: "x/y".into(), tag: "1".into(), a_confirmer: true, dossier: String::new() };
            installer_avec(&jeu, &a, &f, "M", "abc", "", false, "1", &|e, faits, total| vus.lock().unwrap().push((e, faits, total))).unwrap();
            let vus = vus.into_inner().unwrap();
            assert_eq!(vus.iter().filter(|v| v.0 == "decompression").last(), Some(&("decompression", 8, 8)), "{ext}");
            assert_eq!(vus.last(), Some(&("pose", 2, 2)), "{ext}");
        }
    }

    #[test]
    fn reinstaller_un_mod_retire_ne_perd_ni_l_original_ni_les_fichiers_de_la_personne() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"original").unwrap();
        let a = d.path().join("mod.zip");
        zip_de(&a, &[("dsound.dll", b"du mod"), ("Fix.ini", b"ini")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        installer(&jeu, &a, &f, "Fusion Fix", "abc", "", false, "1").unwrap();
        // La personne change le fichier du mod qui avait remplacé l'original, et son .ini.
        std::fs::write(jeu.join("dsound.dll"), b"a moi").unwrap();
        std::fs::write(jeu.join("Fix.ini"), b"mes reglages").unwrap();
        desinstaller(&jeu, &f.cle()).unwrap();
        let travail = dossier_mods(&jeu).join(f.cle());
        assert!(travail.join("remplaces").join("dsound.dll").exists(), "l'original reste à l'abri");
        // Réinstaller le même mod : l'ancien dossier est mis de côté, jamais effacé.
        installer(&jeu, &a, &f, "Fusion Fix", "abc", "", false, "2").ok();
        let anciens: Vec<_> = std::fs::read_dir(dossier_mods(&jeu)).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains("-ancien-")).collect();
        assert_eq!(anciens.len(), 1);
        assert_eq!(std::fs::read(anciens[0].path().join("remplaces").join("dsound.dll")).unwrap(), b"original");
        // Des restes d'une pose arrêtée net (brut, contenu) partent ; jamais remplaces ni gardes.
        let reste = dossier_mods(&jeu).join("0123456789abcdef");
        for s in ["brut", "contenu", "remplaces", "gardes"] {
            std::fs::create_dir_all(reste.join(s)).unwrap();
            std::fs::write(reste.join(s).join("x"), b"x").unwrap();
        }
        ranger_les_restes(&dossier_mods(&jeu));
        assert!(!reste.join("brut").exists() && !reste.join("contenu").exists());
        assert!(reste.join("remplaces").join("x").exists() && reste.join("gardes").join("x").exists());
    }

    #[test]
    fn un_jeu_steam_garde_tout_hors_de_son_dossier_et_se_retire_proprement_apres_une_maj() {
        // Lot B3 : le jeu chez « Steam », la garde dans les données de Frogtend (un autre dossier, ici à côté).
        let d = tempfile::tempdir().unwrap();
        let (jeu, garde) = (d.path().join("steamapps/common/Jeu"), d.path().join("donnees/boutiques/42/mods"));
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"original").unwrap();
        std::fs::write(jeu.join("data.pak"), b"original pak").unwrap();
        let a = d.path().join("mod.zip");
        zip_de(&a, &[("dsound.dll", b"du mod"), ("data.pak", b"pak du mod"), ("Fix.asi", b"asi")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        let b = installer_dans(&jeu, &garde, Some("100".into()), &a, &f, "Fusion Fix", "abc", "", false, "1", &|_, _, _| {}).unwrap();
        assert_eq!((b.ajoutes, b.remplaces), (1, 2));
        assert!(!jeu.join("Frogtend").exists(), "rien d'autre que le mod chez Steam");
        assert_eq!(std::fs::read(garde.join(f.cle()).join("remplaces").join("dsound.dll")).unwrap(), b"original");
        let m = &installes_dans(&garde)[0];
        assert_eq!(m.steam_buildid.as_deref(), Some("100"));
        assert!(installes(&jeu).is_empty(), "le dossier du jeu n'a aucun manifeste");

        // Steam met le jeu à jour : il remplace data.pak par SA nouvelle version, laisse dsound.dll (fichier du mod) et
        // Fix.asi (inconnu de lui) ; la personne, elle, a changé Fix.asi (un fichier AJOUTÉ par le mod).
        std::fs::write(jeu.join("data.pak"), b"pak de la v2").unwrap();
        std::fs::write(jeu.join("Fix.asi"), b"mes reglages").unwrap();
        let r = desinstaller_dans(&jeu, &garde, &f.cle(), true).unwrap();
        assert_eq!(r.laisses_a_la_boutique, vec!["data.pak"], "le fichier de Steam est laissé, jamais pris pour celui de la personne");
        assert_eq!(r.gardes, vec!["Fix.asi"], "un ajout du mod changé est à la personne (Steam ne le connaît pas)");
        assert_eq!(std::fs::read(garde.join(f.cle()).join("gardes").join("Fix.asi")).unwrap(), b"mes reglages");
        assert_eq!(std::fs::read(jeu.join("data.pak")).unwrap(), b"pak de la v2");
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"original", "l'original remis (Steam le revérifiera)");
        assert!(!garde.join(f.cle()).join("gardes").join("data.pak").exists(), "le fichier de Steam n'est pas copié comme « modifié par la personne »");
        assert!(garde.join(f.cle()).join("remplaces").join("data.pak").exists(), "l'ancien original reste à l'abri");
        assert!(!jeu.join("Frogtend").exists());
    }

    #[test]
    fn un_7z_piege_est_refuse_en_entier_sans_rien_poser() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("m.7z");
        for piege in ["../evil.dll", "C:/x.dll", "scripts/CON.ini", "Frogtend/mods/x.json"] {
            sept_de(&a, &[("bon.txt", b"x"), (piege, b"y")], None);
            assert!(lister(&a).is_err(), "{piege}");
        }
        sept_de(&a, &[("Dsound.dll", b"x"), ("dsound.DLL", b"y")], None);
        assert!(lister(&a).is_err(), "deux noms qui ne diffèrent que par la casse");
        sept_de(&a, &[("bon.txt", b"x"), ("lien.dll", b"C:/Windows")], Some("lien.dll"));
        assert!(lister(&a).is_err(), "une entrée marquée lien (Windows)");
        let lien_unix = crate::sept_z::EntreeSeptZ { nom: "l".into(), taille: 1, dossier: false, anti: false, flux: true, attributs: Some(0x8000 | (0o120777 << 16)), crc: None };
        assert!(lien_unix.est_un_lien(), "un lien Unix (S_IFLNK dans les 16 bits hauts)");
        assert!(!crate::sept_z::EntreeSeptZ { attributs: Some(0x8000 | (0o100644 << 16)), ..lien_unix.clone() }.est_un_lien(), "un fichier Unix ordinaire");
        // M2c-prépa : un faux .rar (la signature seule) est reconnu comme .rar, puis écarté par le lecteur.
        std::fs::write(&a, b"Rar!\x1a\x07\x00reste").unwrap();
        assert_eq!(format_mod(&a), Some(FormatMod::Rar));
        assert!(lister(&a).is_err());
        // Ni zip, ni 7z, ni rar : refusé, sans rien ouvrir.
        std::fs::write(&a, b"MZ\x90\x00pas une archive").unwrap();
        assert_eq!(format_mod(&a), None);
        assert!(matches!(lister(&a), Err(Erreur::Refus(m)) if m == FORMAT_INCONNU));
        // Rien n'a été posé nulle part par ces refus.
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
    }

    #[test]
    fn le_vrai_fichier_de_firehouse_se_lit_et_son_adresse_est_admise() {
        let f = FichierMod::depuis(&fusion()).unwrap();
        assert_eq!((f.taille, f.a_confirmer, f.dossier.as_str()), (7115342, false, ""));
        assert_eq!(f.sha256.as_deref(), Some("d1dcb9c987229502e0586753924e012d01421a1221b2aa32233f83e9eb712892"));
        assert!(adresse_admise(&f));
        assert_eq!(f.cle().len(), 16);
        // Autre site, http, autre dépôt : refusés.
        for url in ["http://github.com/ThirteenAG/WidescreenFixesPack/releases/download/usm/x.zip", "https://evil.example/ThirteenAG/WidescreenFixesPack/releases/download/usm/x.zip", "https://github.com/autre/depot/releases/download/usm/x.zip"] {
            assert!(!adresse_admise(&FichierMod { url: url.into(), ..f.clone() }), "{url}");
        }
        assert!(hote_admis("release-assets.githubusercontent.com") && hote_admis("objects.githubusercontent.com") && !hote_admis("githubusercontent.com.evil.example"));
        // Une méthode ou une cible inconnue, ou un dossier dangereux : Frogtend ne sait pas le poser.
        let mut v = fusion();
        v["methode"] = json!("installeur");
        assert!(FichierMod::depuis(&v).is_none());
        let mut v = fusion();
        v["cible"]["dossier"] = json!("../Windows");
        assert!(FichierMod::depuis(&v).is_none());
        // Sans empreinte : permis (✅ Seb 19/10), la taille reste obligatoire.
        let mut v = fusion();
        v["sha256"] = Value::Null;
        assert_eq!(FichierMod::depuis(&v).unwrap().sha256, None);
        v["taille"] = Value::Null;
        assert!(FichierMod::depuis(&v).is_none());
    }

    #[test]
    fn une_archive_piegee_est_refusee_en_entier() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("m.zip");
        for piege in ["../evil.dll", "C:/x.dll", "a:b.txt", "scripts/CON.ini", "nul", "x./y"] {
            zip_de(&a, &[("bon.txt", b"x"), (piege, b"y")]);
            assert!(lister(&a).is_err(), "{piege}");
        }
        zip_de(&a, &[("Dsound.dll", b"x"), ("dsound.DLL", b"y")]);
        assert!(lister(&a).is_err(), "deux noms qui ne diffèrent que par la casse");
        zip_de(&a, &[("dsound.dll", b"x"), ("scripts/", b""), ("scripts/a.asi", b"yy")]);
        let l = lister(&a).unwrap();
        assert_eq!(l, [Entree { chemin: "dsound.dll".into(), taille: 1 }, Entree { chemin: "scripts/a.asi".into(), taille: 2 }]);
        assert_eq!(racine_unique(&l), None);
        zip_de(&a, &[("MonMod/dsound.dll", b"x"), ("MonMod/scripts/a.asi", b"y")]);
        assert_eq!(racine_unique(&lister(&a).unwrap()).as_deref(), Some("MonMod"));
    }

    #[test]
    fn installer_puis_desinstaller_rend_le_jeu_tel_qu_il_etait() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Ultimate Spider-Man");
        std::fs::create_dir_all(jeu.join("scripts")).unwrap();
        std::fs::write(jeu.join("USM.exe"), b"jeu").unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"original").unwrap();
        std::fs::write(jeu.join("scripts").join("autre.asi"), b"a moi").unwrap();
        let a = d.path().join("mod.zip");
        zip_de(&a, &[("dsound.dll", b"du mod"), ("scripts/", b""), ("scripts/Fix.asi", b"asi"), ("scripts/Fix.ini", b"ini"), ("docs/lisezmoi.txt", b"txt")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        let avant: Vec<(PathBuf, String)> = tous(&jeu);
        let b = installer(&jeu, &a, &f, "Fusion Fix", "abc", "", false, "2026-10-19").unwrap();
        assert_eq!(b, Bilan { ajoutes: 3, remplaces: 1, identiques: 0 });
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"du mod");
        assert_eq!(std::fs::read(dossier_mods(&jeu).join(f.cle()).join("remplaces").join("dsound.dll")).unwrap(), b"original");
        let m = &installes(&jeu)[0];
        assert_eq!((m.etat.as_str(), m.fichiers.len(), m.dossiers.clone()), ("installe", 4, vec!["docs".to_string()]));
        // Déjà installé : refusé.
        assert!(installer(&jeu, &a, &f, "Fusion Fix", "abc", "", false, "x").is_err());
        // La personne règle le .ini du mod : à la désinstallation il est GARDÉ (et copié à l'abri).
        std::fs::write(jeu.join("scripts").join("Fix.ini"), b"mes reglages").unwrap();
        let gardes = desinstaller(&jeu, &f.cle()).unwrap();
        assert_eq!(gardes, ["scripts/Fix.ini"]);
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"original");
        assert!(!jeu.join("scripts").join("Fix.asi").exists() && !jeu.join("docs").exists());
        assert_eq!(std::fs::read(jeu.join("scripts").join("autre.asi")).unwrap(), b"a moi");
        assert!(installes(&jeu).is_empty());
        std::fs::remove_file(jeu.join("scripts").join("Fix.ini")).unwrap();
        let apres: Vec<(PathBuf, String)> = tous(&jeu).into_iter().filter(|(p, _)| !p.starts_with("Frogtend")).collect();
        assert_eq!(apres, avant, "le jeu redevient identique (empreintes)");
    }

    #[test]
    fn deux_mods_ne_se_marchent_pas_dessus_et_le_dossier_racine_se_retire_sur_demande() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        let a = d.path().join("a.zip");
        zip_de(&a, &[("dsound.dll", b"A")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        installer(&jeu, &a, &f, "Mod A", "x", "", false, "t").unwrap();
        let g = FichierMod { tag: "autre".into(), ..f.clone() };
        zip_de(&a, &[("dsound.dll", b"B")]);
        assert!(installer(&jeu, &a, &g, "Mod B", "y", "", false, "t").unwrap_err().to_string().contains("Mod A"));
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"A");
        // Sans son dossier racine (« MonMod/ ») quand la personne le choisit.
        let h = FichierMod { tag: "h".into(), ..f.clone() };
        zip_de(&a, &[("MonMod/scripts/h.asi", b"h")]);
        installer(&jeu, &a, &h, "Mod H", "z", "", true, "t").unwrap();
        assert!(jeu.join("scripts").join("h.asi").is_file());
    }

    /// Lot M1 : un mod de Frogtend ne se pose jamais par-dessus un fichier de Vortex — listé dans son manifeste, ou lié
    /// ailleurs (au moins 2 liens) — : rien n'est installé, le fichier reste tel quel.
    #[test]
    fn un_mod_ne_se_pose_jamais_sur_un_fichier_de_vortex() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        let depot = d.path().join("Vortex").join("Jeu").join("Mod-1-1-1700000000");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::create_dir_all(&depot).unwrap();
        std::fs::write(depot.join("dsound.dll"), b"vortex").unwrap();
        std::fs::hard_link(depot.join("dsound.dll"), jeu.join("dsound.dll")).unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("dsound.dll", b"mod")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        // Lié ailleurs (2 liens), sans manifeste de Vortex.
        assert!(installer(&jeu, &a, &f, "M", "x", "", false, "t").unwrap_err().to_string().contains("partagé"));
        // Listé dans le manifeste de Vortex (même s'il n'a plus qu'un lien, et même s'il manque).
        std::fs::remove_file(jeu.join("dsound.dll")).unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"vortex").unwrap();
        let v = serde_json::json!({"deploymentMethod": "hardlink_activator", "stagingPath": "x", "targetPath": "y", "files": [{"relPath": "DSOUND.dll", "source": "Mod-1-1-1700000000"}]});
        std::fs::write(jeu.join(crate::mods_vortex::MANIFESTE_VORTEX), v.to_string()).unwrap();
        assert!(installer(&jeu, &a, &f, "M", "x", "", false, "t").unwrap_err().to_string().contains("Vortex"));
        std::fs::remove_file(jeu.join("dsound.dll")).unwrap();
        assert!(installer(&jeu, &a, &f, "M", "x", "", false, "t").is_err());
        assert!(!jeu.join("dsound.dll").exists() && installes(&jeu).is_empty(), "rien n'est installé");
        assert_eq!(std::fs::read(depot.join("dsound.dll")).unwrap(), b"vortex");
    }

    /// 0.227.1 : ni par-dessus un mod de Vortex REMIS par Frogtend, même avec un seul lien (dépôt de Vortex effacé) et
    /// sans aucun manifeste de Vortex dans le jeu ; un mod « tout remis » ne compte plus (Vortex a repris la main).
    #[test]
    fn un_mod_ne_se_pose_jamais_sur_un_mod_de_vortex_remis() {
        use crate::mods_vortex::{EtatFichier, EtatRetrait, FichierRetire, Retrait};
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"remis").unwrap();
        assert_eq!(crate::mods_vortex::liens(&jeu.join("dsound.dll")), Some(1));
        let retrait = crate::mods_vortex::dossier_retraits(&jeu).join("100");
        std::fs::create_dir_all(&retrait).unwrap();
        let ecrire = |etat: EtatRetrait| {
            let r = Retrait {
                version: 1,
                etat,
                commence_le: "100".into(),
                depot: d.path().join("Vortex efface").to_string_lossy().into(),
                fichiers: vec![FichierRetire { rel: "dsound.dll".into(), source: "Mod-1-1-1700000000".into(), taille: 5, volume: 1, index: 2, etat: EtatFichier::Remis, motif: None }],
                dossiers_retires: vec![],
                deploiement_range: true,
                sauvegardes_vortex: vec![],
            };
            std::fs::write(retrait.join("retrait.json"), serde_json::to_vec(&r).unwrap()).unwrap();
        };
        ecrire(EtatRetrait::Fini);
        assert!(crate::mods_vortex::rels_remis(&jeu).contains("dsound.dll"));
        let a = d.path().join("m.zip");
        zip_de(&a, &[("DSOUND.dll", b"mod")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        let x = installer(&jeu, &a, &f, "M", "x", "", false, "t").unwrap_err().to_string();
        assert!(x.contains("remis par Frogtend"), "{x}");
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"remis");
        assert!(installes(&jeu).is_empty());
        ecrire(EtatRetrait::ToutRemis);
        assert!(crate::mods_vortex::rels_remis(&jeu).is_empty());
    }

    #[test]
    fn l_original_d_un_fichier_remplace_n_est_jamais_perdu() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"original").unwrap();
        std::fs::write(jeu.join("autre.dll"), b"autre original").unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("dsound.dll", b"mod"), ("autre.dll", b"mod 2")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        installer(&jeu, &a, &f, "M", "x", "", false, "t").unwrap();
        // La personne modifie l'un et supprime l'autre : à la désinstallation, les DEUX originaux restent à l'abri.
        std::fs::write(jeu.join("dsound.dll"), b"modifie").unwrap();
        std::fs::remove_file(jeu.join("autre.dll")).unwrap();
        assert_eq!(desinstaller(&jeu, &f.cle()).unwrap(), ["dsound.dll"]);
        let remplaces = dossier_mods(&jeu).join(f.cle()).join("remplaces");
        assert_eq!(std::fs::read(remplaces.join("dsound.dll")).unwrap(), b"original");
        assert_eq!(std::fs::read(remplaces.join("autre.dll")).unwrap(), b"autre original");
    }

    #[test]
    fn une_desinstallation_reprise_reconnait_un_original_deja_remis() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("a.dll"), b"original").unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("a.dll", b"mod"), ("b.txt", b"ajout")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        installer(&jeu, &a, &f, "M", "x", "", false, "t").unwrap();
        // Coupure au milieu d'une 1re désinstallation : l'original est déjà revenu, le manifeste est resté.
        std::fs::write(jeu.join("a.dll"), b"original").unwrap();
        assert!(desinstaller(&jeu, &f.cle()).unwrap().is_empty(), "pas pris pour une modification de la personne");
        assert_eq!(std::fs::read(jeu.join("a.dll")).unwrap(), b"original");
        assert!(!jeu.join("b.txt").exists() && !dossier_mods(&jeu).join(f.cle()).exists());
    }

    #[test]
    fn un_faux_manifeste_ou_une_archive_qui_vise_frogtend_ne_font_rien() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("dsound.dll", b"x"), ("Frogtend/mods/0123456789abcdef.json", b"{}")]);
        assert!(lister(&a).is_err(), "une archive ne dépose jamais rien dans le dossier de Frogtend");
        assert!(dossier_cible(&jeu, "frogtend/mods").is_err());
        // Un manifeste fabriqué (clé qui sort du jeu, chemin « .. ») : ignoré, rien n'est effacé.
        std::fs::create_dir_all(dossier_mods(&jeu)).unwrap();
        std::fs::write(d.path().join("precieux.txt"), b"a moi").unwrap();
        let faux = Manifeste {
            cle: "../../../../x".into(),
            mod_nom: "Faux".into(),
            fichier: "f.zip".into(),
            depot: String::new(),
            tag: String::new(),
            sha256_archive: String::new(),
            pose_le: String::new(),
            etat: "installe".into(),
            fichiers: vec![Pose { chemin: "../precieux.txt".into(), sorte: "ajoute".into(), sha256_pose: String::new(), sha256_origine: None, racine: RACINE_JEU.into() }],
            dossiers: vec![],
            ..Default::default()
        };
        std::fs::write(dossier_mods(&jeu).join("faux.json"), serde_json::to_vec(&faux).unwrap()).unwrap();
        let vrai_nom = Manifeste { cle: "0123456789abcdef".into(), ..faux.clone() };
        std::fs::write(dossier_mods(&jeu).join("0123456789abcdef.json"), serde_json::to_vec(&vrai_nom).unwrap()).unwrap();
        assert!(installes(&jeu).is_empty());
        assert!(desinstaller(&jeu, "0123456789abcdef").is_err());
        assert_eq!(std::fs::read(d.path().join("precieux.txt")).unwrap(), b"a moi");
    }

    #[tokio::test]
    async fn le_telechargement_d_un_mod_reprend_verifie_et_ne_depasse_jamais() {
        use httpmock::prelude::*;
        use sha2::Digest;
        let m = MockServer::start();
        let contenu = b"0123456789".to_vec();
        let sha = format!("{:x}", sha2::Sha256::digest(&contenu));
        let mock = m.mock(|w, t| {
            w.method(GET).path("/mod.zip");
            t.status(200).body(contenu.clone());
        });
        let c = reqwest::Client::new();
        let d = tempfile::tempdir().unwrap();
        let cible = d.path().join("mod.zip");
        // Taille annoncée exacte, empreinte juste : reçu, sans jeton.
        assert_eq!(telecharger_depuis(&c, &m.url("/mod.zip"), 10, true, Some(&sha), &cible, &|_, _| {}).await.unwrap(), 10);
        mock.assert();
        // Plus gros qu'annoncé : refusé, rien ne reste.
        let autre = d.path().join("b.zip");
        assert!(telecharger_depuis(&c, &m.url("/mod.zip"), 5, true, None, &autre, &|_, _| {}).await.is_err());
        assert!(!autre.exists());
        // Empreinte fausse : rien gardé.
        assert!(matches!(telecharger_depuis(&c, &m.url("/mod.zip"), 10, true, Some(&"0".repeat(64)), &autre, &|_, _| {}).await, Err(Erreur::Conflit(_))));
        assert!(!autre.exists() && !PathBuf::from(format!("{}.part", autre.to_string_lossy())).exists());
        // Reprise : un .part de 4 octets, le serveur sert la suite (206).
        let m2 = MockServer::start();
        m2.mock(|w, t| {
            w.method(GET).path("/r.zip").header("range", "bytes=4-");
            t.status(206).header("content-range", "bytes 4-9/10").body(&contenu[4..]);
        });
        let r = d.path().join("r.zip");
        std::fs::write(format!("{}.part", r.to_string_lossy()), &contenu[..4]).unwrap();
        assert_eq!(telecharger_depuis(&c, &m2.url("/r.zip"), 10, true, Some(&sha), &r, &|_, _| {}).await.unwrap(), 10);
        assert_eq!(std::fs::read(&r).unwrap(), contenu);
        // Une reprise qui ne reprend pas où on en était (Content-Range faux) : on repart de zéro, rien de mélangé.
        let m3 = MockServer::start();
        m3.mock(|w, t| {
            w.method(GET).path("/x.zip");
            t.status(206).header("content-range", "bytes 0-5/10").body(&contenu[4..]);
        });
        let x = d.path().join("x.zip");
        let part_x = format!("{}.part", x.to_string_lossy());
        std::fs::write(&part_x, &contenu[..4]).unwrap();
        assert!(telecharger_depuis(&c, &m3.url("/x.zip"), 10, true, Some(&sha), &x, &|_, _| {}).await.is_err());
        assert!(!std::path::Path::new(&part_x).exists());
        // Sans empreinte, jamais de reprise : un début gardé n'est pas réutilisé.
        std::fs::write(&part_x, b"XXXX").unwrap();
        let m4 = MockServer::start();
        m4.mock(|w, t| {
            w.method(GET).path("/y.zip");
            t.status(200).body(contenu.clone());
        });
        assert_eq!(telecharger_depuis(&c, &m4.url("/y.zip"), 10, true, None, &x, &|_, _| {}).await.unwrap(), 10);
        assert_eq!(std::fs::read(&x).unwrap(), contenu);
        // 416 : le reste est retiré ; une redirection rendue telle quelle (hors GitHub) : refusée.
        let m5 = MockServer::start();
        m5.mock(|w, t| {
            w.method(GET).path("/z.zip");
            t.status(416);
        });
        m5.mock(|w, t| {
            w.method(GET).path("/r3.zip");
            t.status(302).header("location", "https://evil.example/x.zip");
        });
        let z = d.path().join("z.zip");
        std::fs::write(format!("{}.part", z.to_string_lossy()), b"ab").unwrap();
        assert!(telecharger_depuis(&c, &m5.url("/z.zip"), 10, true, Some(&sha), &z, &|_, _| {}).await.is_err());
        assert!(!std::path::Path::new(&format!("{}.part", z.to_string_lossy())).exists());
        let sans_suivre = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
        assert!(matches!(telecharger_depuis(&sans_suivre, &m5.url("/r3.zip"), 10, true, Some(&sha), &z, &|_, _| {}).await, Err(Erreur::Refus(_))));
        // Une taille annoncée différente de celle de Firehouse : refusée avant d'écrire.
        assert!(telecharger_depuis(&c, &m4.url("/y.zip"), 12, true, None, &d.path().join("w.zip"), &|_, _| {}).await.is_err());
        // Nexus : la taille est un PLAFOND (arrondie en Ko) ; au-delà, refusé et rien n'est gardé.
        assert_eq!(telecharger_plafonne(&c, &m4.url("/y.zip"), 12, &d.path().join("n.zip"), &|_, _| {}).await.unwrap(), 10);
        assert!(telecharger_plafonne(&c, &m4.url("/y.zip"), 9, &d.path().join("n2.zip"), &|_, _| {}).await.is_err());
        assert!(!d.path().join("n2.zip").exists() && !d.path().join("n2.zip.part").exists());
    }

    #[test]
    fn la_regle_de_redirection_ne_suit_que_github_en_https_et_5_fois() {
        let u = |s: &str| reqwest::Url::parse(s).unwrap();
        assert!(suivre_redirection(0, &u("https://release-assets.githubusercontent.com/x")));
        assert!(suivre_redirection(4, &u("https://github.com/a/b")));
        assert!(!suivre_redirection(5, &u("https://github.com/a/b")), "6e saut");
        assert!(!suivre_redirection(0, &u("http://release-assets.githubusercontent.com/x")), "http");
        assert!(!suivre_redirection(0, &u("https://evil.example/x")));
        assert!(!suivre_redirection(0, &u("https://githubusercontent.com.evil.example/x")));
        // L'adresse de départ : le chemin EXACT de la release (dépôt, version, nom).
        let f = FichierMod::depuis(&fusion()).unwrap();
        assert!(!adresse_admise(&FichierMod { tag: "autre".into(), ..f.clone() }));
        assert!(!adresse_admise(&FichierMod { nom: "autre.zip".into(), ..f.clone() }));
        assert!(f.nom_telechargement().starts_with(&f.cle()) && f.nom_telechargement().contains("7115342"));
    }

    /// RÉEL (✅ Seb 19/10) : le vrai « Fusion Fix » téléchargé depuis GitHub par le code de Frogtend (adresse admise,
    /// redirection suivie, taille et empreinte vérifiées), installé dans un FAUX dossier de jeu, puis désinstallé.
    /// `FROGTEND_ESSAI_MODS=<dossier d'essai> cargo test essai_fusion_fix -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_fusion_fix() {
        let d = PathBuf::from(std::env::var("FROGTEND_ESSAI_MODS").unwrap());
        let jeu = d.join("Faux Ultimate Spider-Man");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("USM.exe"), b"faux jeu").unwrap();
        std::fs::write(jeu.join("dsound.dll"), b"original").unwrap();
        let f = FichierMod::depuis(&fusion()).unwrap();
        let archive = dossier_mods(&jeu).join("telechargements").join(format!("{}.zip", f.cle()));
        let debut = std::time::Instant::now();
        let morceaux = std::sync::atomic::AtomicUsize::new(0);
        let n = telecharger(&f, &archive, &|faits, total| {
            assert!(faits <= total);
            morceaux.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        })
        .await
        .unwrap();
        println!("téléchargement : {} signes de progression", morceaux.load(std::sync::atomic::Ordering::Relaxed));
        assert!(morceaux.load(std::sync::atomic::Ordering::Relaxed) > 1, "la progression arrive pendant le téléchargement");
        println!("TÉLÉCHARGÉ {n} octets en {:?} ; empreinte {}", debut.elapsed(), crate::sauvegarde::empreinte(&archive).unwrap());
        println!("CONTENU {:?}", lister(&archive).unwrap());
        let etapes = std::sync::Mutex::new(Vec::new());
        let b = installer_avec(&jeu, &archive, &f, "Fusion Fix", f.sha256.as_deref().unwrap_or(""), "", false, "2026-10-19", &|e, faits, total| etapes.lock().unwrap().push((e, faits, total))).unwrap();
        let etapes = etapes.into_inner().unwrap();
        println!("pose : {:?} … {:?}", etapes.first(), etapes.last());
        assert!(matches!(etapes.last(), Some(("pose", a, b)) if a == b));
        println!("INSTALLÉ {b:?}");
        for p in ["dsound.dll", "scripts/UltimateSpiderMan.WidescreenFix.asi", "scripts/UltimateSpiderMan.WidescreenFix.ini"] {
            println!("  {p} : {:?} octets", std::fs::metadata(jeu.join(p)).map(|m| m.len()).ok());
        }
        let gardes = desinstaller(&jeu, &f.cle()).unwrap();
        println!("DÉSINSTALLÉ ; gardés {gardes:?} ; dsound.dll = {:?}", String::from_utf8_lossy(&std::fs::read(jeu.join("dsound.dll")).unwrap()));
        assert_eq!(std::fs::read(jeu.join("dsound.dll")).unwrap(), b"original");
        assert!(!jeu.join("scripts").exists());
    }

    // --- M2c-prépa : la pose générique par règles (aucun jeu réel : des dossiers FABRIQUÉS dans le temporaire) ---

    fn racine(nom: &str, base: &str, chemin: &str) -> RacineSavoir {
        RacineSavoir { nom: nom.into(), base: base.into(), chemin: chemin.into() }
    }

    fn regle(depuis: &str, vers_racine: &str, vers: &str) -> Regle {
        Regle { depuis: depuis.into(), vers_racine: vers_racine.into(), vers: vers.into() }
    }

    fn infos(cle: &str) -> InfosPose {
        InfosPose { cle: cle.into(), mod_nom: "Mod d'exemple".into(), fichier: "m.zip".into(), depot: "nexus/exemple/1".into(), tag: "2".into(), sha256_archive: "abc".into(), quand: "t".into(), version_jeu: Some("1.0".into()), ..Default::default() }
    }

    /// Un faux jeu, un faux « Documents\My Games » et un faux « AppData\Local » dans le temporaire (jamais les vrais).
    fn bac_a_sable(d: &Path) -> (PathBuf, PathBuf, Racines) {
        let jeu = d.join("Jeu Exemple");
        let my_games = d.join("Documents").join("My Games");
        let local = d.join("AppData").join("Local");
        std::fs::create_dir_all(jeu.join("bin")).unwrap();
        std::fs::create_dir_all(&my_games).unwrap();
        std::fs::create_dir_all(&local).unwrap();
        std::fs::write(jeu.join("jeu.exe"), b"jeu").unwrap();
        (jeu.clone(), my_games.clone(), Racines { jeu, documents_my_games: Some(my_games), appdata_local: Some(local) })
    }

    #[test]
    fn un_mod_a_plusieurs_racines_dont_my_games_se_pose_et_se_retire_a_l_identique() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, my_games, racines) = bac_a_sable(d.path());
        std::fs::write(jeu.join("bin").join("plugin.dll"), b"original du jeu").unwrap();
        std::fs::create_dir_all(my_games.join("Jeu Exemple").join("Config")).unwrap();
        std::fs::write(my_games.join("Jeu Exemple").join("Config").join("Autre.ini"), b"a moi").unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("Mod/bin/plugin.dll", b"dll du mod"), ("Mod/bin/x64/extra.dll", b"extra"), ("Mod/config/mod.ini", b"[Mod]\r\nx=1\r\n"), ("Mod/readme.txt", b"lis-moi"), ("Mod/Docs/a.pdf", b"pdf")]);
        let savoir = [racine("config", RACINE_MY_GAMES, "Jeu Exemple/Config")];
        let p = PoserMod { regles: vec![regle("Mod/bin/", "jeu", "bin"), regle("Mod/config/mod.ini", "config", "Mods/MonMod.ini")], ignorer: vec!["Mod/readme.txt".into(), "Mod/Docs/".into()] };
        let (avant_jeu, avant_docs) = (tous(&jeu), tous(&my_games));
        let garde = dossier_mods(&jeu);
        let i = infos(&cle_nexus("exemple", 1, 2));
        let b = installer_regles(&racines, &garde, &a, 1024, &savoir, &p, None, &i, &|_, _, _| {}).unwrap();
        assert_eq!(b, Bilan { ajoutes: 2, remplaces: 1, identiques: 0 });
        assert_eq!(std::fs::read(jeu.join("bin").join("plugin.dll")).unwrap(), b"dll du mod");
        assert_eq!(std::fs::read(jeu.join("bin").join("x64").join("extra.dll")).unwrap(), b"extra");
        // Renommé, dans My Games, dans un dossier créé (noté pour être retiré).
        assert_eq!(std::fs::read(my_games.join("Jeu Exemple/Config/Mods/MonMod.ini")).unwrap(), b"[Mod]\r\nx=1\r\n");
        assert!(!jeu.join("readme.txt").exists() && !jeu.join("Docs").exists(), "les fichiers ignorés ne sont pas posés");
        let m = &installes_dans(&garde)[0];
        assert_eq!(m.fichiers.iter().map(|p| (p.racine.as_str(), p.chemin.as_str())).collect::<Vec<_>>(), [("jeu", "bin/plugin.dll"), ("jeu", "bin/x64/extra.dll"), (RACINE_MY_GAMES, "Jeu Exemple/Config/Mods/MonMod.ini")]);
        assert_eq!(m.dossiers_hors_jeu, [DossierPose { racine: RACINE_MY_GAMES.into(), chemin: "Jeu Exemple/Config/Mods".into() }]);
        assert_eq!((m.version_jeu.as_deref(), m.etat.as_str()), (Some("1.0"), "installe"));
        // Déjà posé : refusé ; sans « My Games » trouvé, le retrait refuse AVANT de toucher à quoi que ce soit.
        assert!(installer_regles(&racines, &garde, &a, 1024, &savoir, &p, None, &i, &|_, _, _| {}).is_err());
        assert!(desinstaller_racines(&Racines::seulement_jeu(&jeu), &garde, &i.cle, false).is_err());
        assert_eq!(std::fs::read(jeu.join("bin").join("plugin.dll")).unwrap(), b"dll du mod");
        let r = desinstaller_racines(&racines, &garde, &i.cle, false).unwrap();
        assert_eq!(r, Retrait::default());
        let apres_jeu: Vec<_> = tous(&jeu).into_iter().filter(|(p, _)| !p.starts_with("Frogtend")).collect();
        assert_eq!(apres_jeu, avant_jeu, "le jeu redevient identique, octet par octet (empreintes)");
        assert_eq!(tous(&my_games), avant_docs, "My Games redevient identique");
        assert!(!my_games.join("Jeu Exemple/Config/Mods").exists() && !jeu.join("bin").join("x64").exists(), "les dossiers créés sont retirés");
    }

    #[test]
    fn un_mod_facon_xcom_s_active_dans_un_ini_et_le_retrait_remet_le_fichier_octet_par_octet() {
        use crate::mods_activation::Format;
        let d = tempfile::tempdir().unwrap();
        let (jeu, my_games, racines) = bac_a_sable(d.path());
        std::fs::create_dir_all(jeu.join("XComGame").join("Mods")).unwrap();
        let config = my_games.join("XCOM Exemple").join("XComGame").join("Config");
        std::fs::create_dir_all(&config).unwrap();
        let ini_avant = b"[Engine.XComModOptions]\r\nActiveMods=Ancien\r\n\r\n[Autre]\r\ny=2".to_vec();
        std::fs::write(config.join("XComModOptions.ini"), &ini_avant).unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("MonMod/MonMod.XComMod", b"[mod]"), ("MonMod/Script/MonMod.u", b"script")]);
        let savoir = [racine("mods", "jeu", "XComGame/Mods"), racine("config", RACINE_MY_GAMES, "XCOM Exemple/XComGame/Config")];
        let p = PoserMod { regles: vec![regle("MonMod/", "mods", "MonMod")], ignorer: vec![] };
        let act = activation_resolue(&savoir, "config", "XComModOptions.ini", Format::IniListe { section: "Engine.XComModOptions".into(), cle: "ActiveMods".into() }, vec!["MonMod".into()]).unwrap();
        assert_eq!((act.racine.as_str(), act.chemin.as_str()), (RACINE_MY_GAMES, "XCOM Exemple/XComGame/Config/XComModOptions.ini"));
        let (avant_jeu, avant_docs) = (tous(&jeu), tous(&my_games));
        let garde = dossier_mods(&jeu);
        let i = infos(&cle_nexus("xcom2", 345, 9001));
        installer_regles(&racines, &garde, &a, 1024, &savoir, &p, Some(&act), &i, &|_, _, _| {}).unwrap();
        assert_eq!(std::fs::read(jeu.join("XComGame/Mods/MonMod/Script/MonMod.u")).unwrap(), b"script");
        assert_eq!(std::fs::read(config.join("XComModOptions.ini")).unwrap(), b"[Engine.XComModOptions]\r\nActiveMods=Ancien\r\nActiveMods=MonMod\r\n\r\n[Autre]\r\ny=2");
        let m = &installes_dans(&garde)[0];
        let posee = m.activation.as_ref().unwrap();
        assert_eq!((posee.lignes.clone(), posee.ajoutee), (vec!["ActiveMods=MonMod".to_string()], true));
        assert_eq!(std::fs::read(garde.join(&i.cle).join("activation").join("avant")).unwrap(), ini_avant, "le fichier copié AVANT d'être modifié");
        desinstaller_racines(&racines, &garde, &i.cle, false).unwrap();
        assert_eq!(std::fs::read(config.join("XComModOptions.ini")).unwrap(), ini_avant, "ligne d'activation comprise, octet par octet");
        assert_eq!(tous(&jeu).into_iter().filter(|(p, _)| !p.starts_with("Frogtend")).collect::<Vec<_>>(), avant_jeu);
        assert_eq!(tous(&my_games), avant_docs);
        assert!(!garde.join(&i.cle).exists(), "plus rien à garder");
        // Le dossier du fichier d'activation absent : refusé AVANT de rien poser.
        std::fs::remove_dir_all(&config).unwrap();
        let avant_jeu = tous(&jeu);
        assert!(installer_regles(&racines, &garde, &a, 1024, &savoir, &p, Some(&act), &i, &|_, _, _| {}).is_err());
        assert_eq!(tous(&jeu).into_iter().filter(|(p, _)| !p.starts_with("Frogtend")).collect::<Vec<_>>(), avant_jeu.into_iter().filter(|(p, _)| !p.starts_with("Frogtend")).collect::<Vec<_>>());
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn une_liste_cp1252_facon_plugins_txt_ne_perd_que_la_ligne_de_frogtend() {
        use crate::mods_activation::{Encodage, Format};
        let d = tempfile::tempdir().unwrap();
        let (jeu, my_games, racines) = bac_a_sable(d.path());
        std::fs::create_dir_all(jeu.join("Data")).unwrap();
        std::fs::create_dir_all(my_games.join("Jeu Exemple")).unwrap();
        let liste = my_games.join("Jeu Exemple").join("plugins.txt");
        std::fs::write(&liste, b"# Plugins\r\n*Base.esm\r\n*Caf\xe9.esp\r\n").unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("\u{c9}t\u{e9}.esp", b"esp")]);
        let savoir = [racine("data", "jeu", "Data"), racine("profil", RACINE_MY_GAMES, "Jeu Exemple")];
        let p = PoserMod { regles: vec![regle("\u{c9}t\u{e9}.esp", "data", "\u{c9}t\u{e9}.esp")], ignorer: vec![] };
        let act = activation_resolue(&savoir, "profil", "plugins.txt", Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Cp1252 }, vec!["\u{c9}t\u{e9}.esp".into()]).unwrap();
        let garde = dossier_mods(&jeu);
        let i = infos(&cle_nexus("exemple", 7, 8));
        installer_regles(&racines, &garde, &a, 1024, &savoir, &p, Some(&act), &i, &|_, _, _| {}).unwrap();
        assert_eq!(std::fs::read(jeu.join("Data").join("\u{c9}t\u{e9}.esp")).unwrap(), b"esp");
        assert_eq!(std::fs::read(&liste).unwrap(), b"# Plugins\r\n*Base.esm\r\n*Caf\xe9.esp\r\n*\xc9t\xe9.esp\r\n");
        // La personne (ou le jeu) ajoute une ligne : au retrait, SEULE la ligne de Frogtend part.
        let mut o = std::fs::read(&liste).unwrap();
        o.extend_from_slice(b"*Autre.esp\r\n");
        std::fs::write(&liste, &o).unwrap();
        let r = desinstaller_racines(&racines, &garde, &i.cle, false).unwrap();
        assert!(!r.activation_laissee);
        assert_eq!(std::fs::read(&liste).unwrap(), b"# Plugins\r\n*Base.esm\r\n*Caf\xe9.esp\r\n*Autre.esp\r\n");
        assert!(!jeu.join("Data").join("\u{c9}t\u{e9}.esp").exists());
    }

    #[test]
    fn un_fichier_couvert_par_aucune_regle_fait_refuser_le_mod_entier() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, _my, racines) = bac_a_sable(d.path());
        let a = d.path().join("m.zip");
        zip_de(&a, &[("Mod/bin/a.dll", b"a"), ("Mod/autre/b.dll", b"b")]);
        let savoir: [RacineSavoir; 0] = [];
        let p = PoserMod { regles: vec![regle("Mod/bin/", "jeu", "bin")], ignorer: vec![] };
        let avant = tous(&jeu);
        let e = installer_regles(&racines, &dossier_mods(&jeu), &a, 1024, &savoir, &p, None, &infos(&cle_nexus("x", 1, 1)), &|_, _, _| {}).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("1 de ses fichiers") && m.contains("Mod/autre/b.dll")), "{e:?}");
        assert_eq!(tous(&jeu), avant, "rien n'est posé");
        assert!(installes_dans(&dossier_mods(&jeu)).is_empty());
        // Ignoré : alors le mod passe.
        let p2 = PoserMod { ignorer: vec!["Mod/autre/".into()], ..p.clone() };
        installer_regles(&racines, &dossier_mods(&jeu), &a, 1024, &savoir, &p2, None, &infos(&cle_nexus("x", 1, 1)), &|_, _, _| {}).unwrap();
        assert!(jeu.join("bin/a.dll").is_file() && !jeu.join("autre").exists());
        // Le plafond de taille décompressée (`taille_decompressee`) est un paramètre.
        assert!(installer_regles(&racines, &dossier_mods(&jeu), &a, 1, &savoir, &p2, None, &infos(&cle_nexus("x", 1, 2)), &|_, _, _| {}).is_err());
    }

    #[test]
    fn les_regles_sont_reverifiees_par_frogtend() {
        let e = |c: &str| Entree { chemin: c.into(), taille: 1 };
        let entrees = [e("Mod/a.dll"), e("Mod/sous/b.ini"), e("lisez.txt")];
        let savoir = [racine("docs", RACINE_MY_GAMES, "Jeu")];
        let ok = |regles: Vec<Regle>| plan_regles(&entrees, &savoir, &PoserMod { regles, ignorer: vec!["lisez.txt".into()] });
        // La règle la plus précise gagne : un fichier exact (renommé) avant le préfixe ; casse ignorée.
        let c = ok(vec![regle("mod/", "jeu", "bin"), regle("Mod/sous/b.ini", "docs", "Config/b2.ini")]).unwrap();
        assert_eq!(c.iter().map(|x| (x.racine.as_str(), x.chemin.as_str())).collect::<Vec<_>>(), [("jeu", "bin/a.dll"), (RACINE_MY_GAMES, "Jeu/Config/b2.ini")]);
        // Un fichier exact vers un dossier (« / » final) garde son nom.
        let c = ok(vec![regle("Mod/", "jeu", "autre/"), regle("Mod/a.dll", "jeu", "plugins/")]).unwrap();
        assert_eq!(c[0].chemin, "plugins/a.dll");
        // Dangereux : refusés.
        for r in [
            vec![regle("Mod/", "jeu", "../x")],
            vec![regle("Mod/", "jeu", "C:/Windows")],
            vec![regle("Mod/", "jeu", "bin/CON")],
            vec![regle("Mod/", "jeu", "Frogtend/mods")],
            vec![regle("Mod/", "jeu", "a//b")],
            vec![regle("Mod/", "inconnue", "x")],
            vec![regle("../Mod/", "jeu", "x")],
            vec![regle("Mod/a.dll", "jeu", "")],
            // M2c : `vers` vide (jamais servi par Firehouse), même « / » seul.
            vec![regle("Mod/", "jeu", "")],
            vec![regle("Mod/", "jeu", "/")],
            // M2c : jamais une destination dans AppData\Local, ni par la base ni par une racine posée sur elle.
            vec![regle("Mod/", RACINE_APPDATA_LOCAL, "Jeu/")],
            vec![],
        ] {
            assert!(ok(r.clone()).is_err(), "{r:?}");
        }
        // Des racines dangereuses : My Games sans sous-dossier, une base inconnue, un nom en double, un chemin « .. ».
        for s in [
            vec![racine("docs", RACINE_MY_GAMES, "")],
            vec![racine("x", "appdata", "Jeu")],
            vec![racine("bin", "jeu", "bin"), racine("bin", "jeu", "bin2")],
            vec![racine("x", "jeu", "../..")],
            // B3 : une racine qui porte le nom d'une base.
            vec![racine("jeu", "jeu", "bin")],
            vec![racine(RACINE_APPDATA_LOCAL, RACINE_APPDATA_LOCAL, "Jeu")],
            // AppData\Local même, sans sous-dossier.
            vec![racine("local", RACINE_APPDATA_LOCAL, "")],
        ] {
            assert!(plan_regles(&entrees, &s, &PoserMod { regles: vec![regle("", &s[0].nom, "x/")], ignorer: vec![] }).is_err(), "{s:?}");
        }
        // Une racine posée sur AppData\Local : refusée comme destination, admise pour l'activation.
        let local = [racine("local", RACINE_APPDATA_LOCAL, "Jeu")];
        assert!(matches!(plan_regles(&entrees, &local, &PoserMod { regles: vec![regle("", "local", "x/")], ignorer: vec![] }), Err(Erreur::Refus(m)) if m.contains("AppData")));
        let a = activation_resolue(&local, "local", "plugins.txt", crate::mods_activation::Format::Aucun, vec!["v".into()]).unwrap();
        assert_eq!((a.racine.as_str(), a.chemin.as_str()), (RACINE_APPDATA_LOCAL, "Jeu/plugins.txt"));
        // B3 : le nom d'une base en guise de racine : le dossier de la base même ; à la racine même de « My Games » ou
        // d'AppData, jamais un fichier.
        assert_eq!(activation_resolue(&[], RACINE_APPDATA_LOCAL, "Jeu/plugins.txt", crate::mods_activation::Format::Aucun, vec!["v".into()]).unwrap().chemin, "Jeu/plugins.txt");
        assert!(activation_resolue(&[], RACINE_APPDATA_LOCAL, "plugins.txt", crate::mods_activation::Format::Aucun, vec!["v".into()]).is_err());
        assert!(plan_regles(&entrees, &[], &PoserMod { regles: vec![regle("Mod/a.dll", RACINE_MY_GAMES, "a.dll")], ignorer: vec!["Mod/sous/".into(), "lisez.txt".into()] }).is_err());
        let c = plan_regles(&entrees, &[], &PoserMod { regles: vec![regle("Mod/", RACINE_MY_GAMES, "Jeu/")], ignorer: vec!["lisez.txt".into()] }).unwrap();
        assert_eq!(c[0].chemin, "Jeu/a.dll");
        // Deux fichiers vers le même endroit : refusés à la pose.
        let d = tempfile::tempdir().unwrap();
        let (jeu, _my, racines) = bac_a_sable(d.path());
        let a = d.path().join("m.zip");
        zip_de(&a, &[("A/x.dll", b"1"), ("B/X.dll", b"2")]);
        let p = PoserMod { regles: vec![regle("A/", "jeu", "y/"), regle("B/", "jeu", "y/")], ignorer: vec![] };
        assert!(installer_regles(&racines, &dossier_mods(&jeu), &a, 1024, &[], &p, None, &infos(&cle_nexus("x", 2, 2)), &|_, _, _| {}).is_err());
        assert!(!jeu.join("y").exists());
        // Une archive avec « a » ET « a/b » : refusée.
        zip_de(&a, &[("a", b"1"), ("a/b", b"2")]);
        assert!(lister(&a).is_err());
    }

    #[test]
    fn un_vrai_rar_se_pose_par_regle_avec_renommage_et_se_retire() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, _my, racines) = bac_a_sable(d.path());
        let a = crate::lecteur_rar::tests::rar_de_test(d.path(), "version.rar");
        assert_eq!(format_mod(&a), Some(FormatMod::Rar));
        assert_eq!(lister(&a).unwrap(), [Entree { chemin: "VERSION".into(), taille: 11 }]);
        let p = PoserMod { regles: vec![regle("VERSION", "jeu", "docs/VERSION.txt")], ignorer: vec![] };
        let garde = dossier_mods(&jeu);
        let i = infos(&cle_nexus("x", 3, 3));
        let vus = std::sync::Mutex::new(Vec::new());
        installer_regles(&racines, &garde, &a, 1024, &[], &p, None, &i, &|e, f, t| vus.lock().unwrap().push((e, f, t))).unwrap();
        assert_eq!(std::fs::read(jeu.join("docs").join("VERSION.txt")).unwrap(), b"unrar-0.4.0");
        assert_eq!(vus.into_inner().unwrap().last(), Some(&("pose", 1, 1)));
        assert!(!garde.join(&i.cle).join("brut").exists());
        desinstaller_racines(&racines, &garde, &i.cle, false).unwrap();
        assert!(!jeu.join("docs").exists());
        // Aucune redirection RAR5 dans ce .rar (lu dans l'en-tête par la couche C).
        assert_eq!(crate::lecteur_rar::redirections(&a), Ok(0));
    }

    /// Revue M2c-prépa : la base « My Games » (ou « Documents ») en jonction est refusée ; une base qui a changé de
    /// place depuis la pose (redirection OneDrive) fait refuser le retrait, sans rien toucher ; les fichiers gardés
    /// disent leur racine ; deux règles qui ne diffèrent que par la casse sont refusées ; un fichier de My Games à un
    /// seul composant rend le manifeste douteux ; un .rar ne passe pas par l'ancienne voie.
    #[cfg(windows)]
    #[test]
    fn les_racines_hors_du_jeu_sont_controlees_a_la_pose_et_au_retrait() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, my_games, racines) = bac_a_sable(d.path());
        std::fs::create_dir_all(my_games.join("Jeu Exemple")).unwrap();
        let a = d.path().join("m.zip");
        zip_de(&a, &[("cfg.ini", b"x=1")]);
        let savoir = [racine("cfg", RACINE_MY_GAMES, "Jeu Exemple")];
        let p = PoserMod { regles: vec![regle("cfg.ini", "cfg", "cfg.ini")], ignorer: vec![] };
        let garde = dossier_mods(&jeu);
        let i = infos(&cle_nexus("x", 9, 9));
        // « My Games » en jonction vers un autre dossier : refusé, rien n'est écrit.
        let ailleurs = d.path().join("Ailleurs");
        std::fs::create_dir_all(ailleurs.join("Jeu Exemple")).unwrap();
        let fausse = d.path().join("Docs2").join("My Games");
        std::fs::create_dir_all(fausse.parent().unwrap()).unwrap();
        let ok = crate::lancement::outil_sans_fenetre("cmd").args(["/C", "mklink", "/J"]).arg(&fausse).arg(&ailleurs).output().map(|o| o.status.success()).unwrap_or(false);
        assert!(ok, "la jonction de test n'a pas pu être créée");
        let piegee = Racines { jeu: jeu.clone(), documents_my_games: Some(fausse.clone()), appdata_local: None };
        assert!(matches!(installer_regles(&piegee, &garde, &a, 1024, &savoir, &p, None, &i, &|_, _, _| {}), Err(Erreur::Refus(_))));
        assert!(!ailleurs.join("Jeu Exemple").join("cfg.ini").exists());
        let _ = std::fs::remove_dir(&fausse);
        // La pose note le chemin résolu ; la personne change le fichier : gardé, avec sa racine.
        installer_regles(&racines, &garde, &a, 1024, &savoir, &p, None, &i, &|_, _, _| {}).unwrap();
        assert_eq!(installes_dans(&garde)[0].bases.get(RACINE_MY_GAMES).map(PathBuf::from), Some(my_games.clone()));
        std::fs::write(my_games.join("Jeu Exemple").join("cfg.ini"), b"x=2").unwrap();
        // « Documents » ailleurs depuis la pose (une autre redirection) : refusé AVANT de toucher à quoi que ce soit.
        let deplace = d.path().join("OneDrive").join("Documents").join("My Games");
        std::fs::create_dir_all(deplace.join("Jeu Exemple")).unwrap();
        let e = desinstaller_racines(&Racines { jeu: jeu.clone(), documents_my_games: Some(deplace), appdata_local: None }, &garde, &i.cle, false).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("changé de place")), "{e:?}");
        assert_eq!(installes_dans(&garde).len(), 1);
        let r = desinstaller_racines(&racines, &garde, &i.cle, false).unwrap();
        assert_eq!(r.gardes, ["Jeu Exemple/cfg.ini"]);
        assert_eq!(r.gardes_racines, [DossierPose { racine: RACINE_MY_GAMES.into(), chemin: "Jeu Exemple/cfg.ini".into() }]);
        assert_eq!(std::fs::read(garde.join(&i.cle).join(format!("gardes-{RACINE_MY_GAMES}")).join("Jeu Exemple/cfg.ini")).unwrap(), b"x=2");
        // Deux règles pour les mêmes fichiers (casse près) : refusées.
        let e2 = [Entree { chemin: "a/x".into(), taille: 1 }];
        assert!(plan_regles(&e2, &[], &PoserMod { regles: vec![regle("a/", "jeu", "b"), regle("A/", "jeu", "c")], ignorer: vec![] }).is_err());
        // Un fichier de My Games à la racine même de « My Games » : manifeste douteux (ignoré).
        let faux = serde_json::json!({"cle": "0123456789abcdee", "mod_nom": "F", "fichier": "", "depot": "", "tag": "", "sha256_archive": "", "pose_le": "", "etat": "installe",
            "fichiers": [{"chemin": "x.ini", "sorte": "ajoute", "sha256_pose": "", "racine": RACINE_MY_GAMES}], "dossiers": []});
        std::fs::write(garde.join("0123456789abcdee.json"), faux.to_string()).unwrap();
        assert!(installes_dans(&garde).is_empty());
        // Un .rar par l'ancienne voie (GitHub, lien nxm) : refusé, rien n'est posé.
        let rar = crate::lecteur_rar::tests::rar_de_test(d.path(), "version.rar");
        let f = FichierMod { nom: "v.zip".into(), taille: 1, sha256: None, url: String::new(), depot: "x/y".into(), tag: "1".into(), a_confirmer: true, dossier: String::new() };
        assert!(matches!(installer(&jeu, &rar, &f, "V", "abc", "", false, "t"), Err(Erreur::Refus(m)) if m == RAR_PAS_PAR_CE_CHEMIN));
        assert!(!jeu.join("VERSION").exists());
    }

    /// Un manifeste d'avant M2c (sans `racine`) reste lisible et se retire comme avant.
    #[test]
    fn un_ancien_manifeste_sans_racine_reste_lisible() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Jeu");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("ajout.txt"), b"du mod").unwrap();
        let sha = crate::sauvegarde::empreinte(&jeu.join("ajout.txt")).unwrap();
        let ancien = serde_json::json!({"cle": "0123456789abcdef", "mod_nom": "Ancien", "fichier": "a.zip", "depot": "x/y", "tag": "1", "sha256_archive": "",
            "pose_le": "t", "etat": "installe", "fichiers": [{"chemin": "ajout.txt", "sorte": "ajoute", "sha256_pose": sha}], "dossiers": []});
        std::fs::create_dir_all(dossier_mods(&jeu)).unwrap();
        std::fs::write(dossier_mods(&jeu).join("0123456789abcdef.json"), ancien.to_string()).unwrap();
        let m = &installes(&jeu)[0];
        assert_eq!((m.fichiers[0].racine.as_str(), m.activation.is_none()), (RACINE_JEU, true));
        desinstaller(&jeu, "0123456789abcdef").unwrap();
        assert!(!jeu.join("ajout.txt").exists());
        // Une racine inconnue dans un manifeste : il n'existe pas pour Frogtend.
        let faux = serde_json::json!({"cle": "0123456789abcdee", "mod_nom": "F", "fichier": "", "depot": "", "tag": "", "sha256_archive": "", "pose_le": "", "etat": "installe",
            "fichiers": [{"chemin": "x.txt", "sorte": "ajoute", "sha256_pose": "", "racine": "appdata"}], "dossiers": []});
        std::fs::write(dossier_mods(&jeu).join("0123456789abcdee.json"), faux.to_string()).unwrap();
        assert!(installes(&jeu).is_empty());
    }

    fn tous(d: &Path) -> Vec<(PathBuf, String)> {
        let mut r = Vec::new();
        let mut pile = vec![d.to_path_buf()];
        while let Some(x) = pile.pop() {
            for e in std::fs::read_dir(&x).unwrap().flatten() {
                if e.path().is_dir() {
                    pile.push(e.path());
                } else {
                    r.push((e.path().strip_prefix(d).unwrap().to_path_buf(), crate::sauvegarde::empreinte(&e.path()).unwrap()));
                }
            }
        }
        r.sort();
        r
    }

    // --- M2c (04/12) : le contrat 1.62 sur ses exemples RÉELS (savoirs et plans de `fixtures/nexus162/`). Les archives
    // sont FABRIQUÉES ici : arborescences des vrais mods (d'après les règles et `ignorer` des plans), contenus inventés.

    use crate::nexus_relais::exemples_162 as ex;
    use crate::nexus_relais::{PlanNexus, SavoirNexus};

    fn savoir_de(s: &str) -> SavoirNexus {
        serde_json::from_str(s).unwrap()
    }

    fn plan_de(s: &str) -> PlanNexus {
        serde_json::from_str(s).unwrap()
    }

    /// Un plan réel de Cyberpunk (4.41.3, calculé sur le savoir 2026-12-04.3) dont SEULE `revision_savoir` est portée à
    /// celle du savoir réel de la 4.41.5 (2026-12-04.4) : le plan d'origine, sur ce savoir, est REFUSÉ (vérifié à part).
    fn plan_cyberpunk_sur_savoir_4415(plan: &str) -> serde_json::Value {
        let mut p = ex::v(plan);
        p["revision_savoir"] = "2026-12-04.4".into();
        p
    }

    fn demande(domaine: &str, mod_id: u64, file_id: u64, archive: &Path) -> DemandeNexus {
        DemandeNexus {
            domaine: domaine.into(),
            mod_id,
            file_id,
            mod_nom: format!("Mod {mod_id}"),
            fichier: "archive.zip".into(),
            sha256_archive: crate::sauvegarde::empreinte(archive).unwrap(),
            quand: "2026-12-04T10:00:00+01:00".into(),
            version_jeu: Some("2.50".into()),
            ..Default::default()
        }
    }

    /// La demande, avec l'accord donné sur ce plan (sa `revision_plan`).
    fn demande_pour(domaine: &str, mod_id: u64, file_id: u64, archive: &Path, plan: &str) -> DemandeNexus {
        DemandeNexus { revision_plan_acceptee: ex::v(plan)["revision_plan"].as_str().map(String::from), ..demande(domaine, mod_id, file_id, archive) }
    }

    fn sans_frogtend(d: &Path) -> Vec<(PathBuf, String)> {
        tous(d).into_iter().filter(|(p, _)| !p.starts_with("Frogtend")).collect()
    }

    /// XCOM 2 (War of the Chosen) : le .XComMod de l'exemple, 10 fichiers.
    fn archive_xcom(a: &Path) {
        let r = "Extra_WeaponSlot_WotC/";
        let f = |x: &str| format!("{r}{x}");
        let noms = [
            f("Extra_WeaponSlot_WotC.XComMod"),
            f("Config/XComEngine.ini"),
            f("Config/XComGame.ini"),
            f("Config/XComWeaponSlot.ini"),
            f("Script/Extra_WeaponSlot_WotC.u"),
            f("Src/Extra_WeaponSlot_WotC/Classes/X2DownloadableContentInfo_Extra_WeaponSlot_WotC.uc"),
            f("Localization/Extra_WeaponSlot_WotC.int"),
            f("Content/Extra_WeaponSlot_WotC.upk"),
            f("ModPreview.jpg"),
            f("ReadMe.txt"),
        ];
        let mut l: Vec<(&str, &[u8])> = vec![(r, b"")];
        l.extend(noms.iter().map(|n| (n.as_str(), n.as_bytes())));
        zip_de(a, &l);
    }

    fn bac_xcom(d: &Path) -> (PathBuf, PathBuf, Racines) {
        let (jeu, my_games, racines) = bac_a_sable(d);
        std::fs::create_dir_all(jeu.join("XCom2-WarOfTheChosen/XComGame/Mods")).unwrap();
        std::fs::create_dir_all(jeu.join("XCom2-WarOfTheChosen/Binaries/Win64")).unwrap();
        std::fs::write(jeu.join("XCom2-WarOfTheChosen/Binaries/Win64/XCom2.exe"), b"exe").unwrap();
        let config = my_games.join("XCOM2 War of the Chosen/XComGame/Config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("XComModOptions.ini"), b"[Engine.XComModOptions]\r\nActiveMods=Autre\r\n").unwrap();
        (jeu, my_games, racines)
    }

    #[test]
    fn le_plan_reel_de_xcom2_se_pose_s_active_et_se_retire() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, my_games, racines) = bac_xcom(d.path());
        let a = d.path().join("78-2256.zip");
        archive_xcom(&a);
        let (savoir, plan) = (savoir_de(ex::SAVOIR_XCOM2), plan_de(ex::PLAN_XCOM2));
        let garde = dossier_mods(&jeu);
        let (avant_jeu, avant_docs) = (sans_frogtend(&jeu), tous(&my_games));
        let b = installer_plan_nexus(&racines, &garde, &a, &savoir, &plan, &demande_pour("xcom2", 78, 2256, &a, ex::PLAN_XCOM2), &|_, _, _| {}).unwrap();
        assert_eq!(b, Bilan { ajoutes: 10, remplaces: 0, identiques: 0 });
        let xcommod = jeu.join("XCom2-WarOfTheChosen/XComGame/Mods/Extra_WeaponSlot_WotC/Extra_WeaponSlot_WotC.XComMod");
        assert_eq!(std::fs::read(&xcommod).unwrap(), b"Extra_WeaponSlot_WotC/Extra_WeaponSlot_WotC.XComMod");
        let ini = my_games.join("XCOM2 War of the Chosen/XComGame/Config/XComModOptions.ini");
        assert_eq!(std::fs::read(&ini).unwrap(), b"[Engine.XComModOptions]\r\nActiveMods=Autre\r\nActiveMods=Extra_WeaponSlot_WotC\r\n");
        // Le manifeste : ids en clair, révisions, version du jeu, texte des sauvegardes, activation notée.
        let m = &installes_dans(&garde)[0];
        assert_eq!((m.domaine.as_deref(), m.mod_id, m.file_id), (Some("xcom2"), Some(78), Some(2256)));
        assert_eq!((m.revision_savoir.as_deref(), m.revision_plan.as_deref(), m.version_jeu.as_deref()), (Some("2026-12-04.1"), Some("1f02b106"), Some("2.50")));
        assert_eq!(m.sauvegardes, savoir.sauvegardes);
        assert_eq!((m.cle.as_str(), m.depot.as_str(), m.tag.as_str()), (cle_nexus("xcom2", 78, 2256).as_str(), "nexus/xcom2/78", "2256"));
        assert_eq!(m.activation.as_ref().unwrap().lignes, ["ActiveMods=Extra_WeaponSlot_WotC"]);
        assert_eq!(mods_nexus_poses(&garde, "xcom2"), [78]);
        assert!(mods_nexus_poses(&garde, "cyberpunk2077").is_empty());
        // I5 : un fichier xcommod passé en lecture seule : le retrait est refusé AVANT de toucher à l'activation.
        let mut p = std::fs::metadata(&xcommod).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&xcommod, p.clone()).unwrap();
        let e = desinstaller_racines(&racines, &garde, &m.cle, false).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(x) if x.contains("lecture seule")), "{e:?}");
        assert!(std::fs::read(&ini).unwrap().ends_with(b"ActiveMods=Extra_WeaponSlot_WotC\r\n"), "l'activation n'a pas été touchée");
        assert!(xcommod.is_file() && installes_dans(&garde).len() == 1);
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&xcommod, p).unwrap();
        desinstaller_racines(&racines, &garde, &m.cle, false).unwrap();
        assert_eq!(sans_frogtend(&jeu), avant_jeu, "le jeu redevient identique");
        assert_eq!(tous(&my_games), avant_docs, "l'ini redevient identique, octet par octet");
        // ini_liste : une valeur qui porte déjà l'extension (« .XComMod ») est refusée.
        let mut pv = serde_json::from_str::<serde_json::Value>(ex::PLAN_XCOM2).unwrap();
        pv["actions"][1]["valeur"] = "Extra_WeaponSlot_WotC.XComMod".into();
        let e = installer_plan_nexus(&racines, &garde, &a, &savoir, &serde_json::from_value(pv).unwrap(), &demande_pour("xcom2", 78, 2256, &a, ex::PLAN_XCOM2), &|_, _, _| {}).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(x) if x.contains("forme attendue")), "{e:?}");
        assert_eq!(tous(&my_games), avant_docs);
    }

    /// Skyrim SE : Immersive Citizens après les choix (Base + ELE), 10 fichiers dont 5 ignorés (préfixes et un fichier).
    fn archive_skyrim(a: &Path) {
        let r = "Installer SSE - Immersive Citizens - AI Overhaul/";
        let noms = [
            "10_Main_Full_Version/Immersive Citizens - AI Overhaul.bsa",
            "10_Main_Full_Version/Immersive Citizens - AI Overhaul.esp",
            "30_ELE/Immersive Citizens - ELE patch.esp",
            "40_ELFX_Enhancer/Immersive Citizens - ELFX Enhancer patch.esp",
            "41_ELFX_Hardcore/Immersive Citizens - ELFX Hardcore patch.esp",
            "50_Open_Cities_Skyrim/Immersive Citizens - OCS patch.esp",
            "Fomod/info.xml",
            "Fomod/ModuleConfig.xml",
            "Fomod/Images/01_Base/base.png",
            "Immersive Citizens - AI Overhaul.txt",
        ]
        .map(|n| format!("{r}{n}"));
        // Les DOSSIERS de l'archive (relevé réel du .7z : 10 fichiers + 10 dossiers, dont un vide) : jamais comptés,
        // jamais posés.
        let dossiers = ["", "10_Main_Full_Version/", "30_ELE/", "40_ELFX_Enhancer/", "41_ELFX_Hardcore/", "50_Open_Cities_Skyrim/", "Fomod/", "Fomod/Images/", "Fomod/Images/01_Base/", "Fomod/Images/02_Patches/"].map(|n| format!("{r}{n}"));
        let mut l: Vec<(&str, &[u8])> = dossiers.iter().map(|n| (n.as_str(), &b""[..])).collect();
        l.extend(noms.iter().map(|n| (n.as_str(), n.as_bytes())));
        zip_de(a, &l);
    }

    const PLUGINS_AVANT: &[u8] = b"# This file is used by Skyrim to keep track of your downloaded content.\r\n*Unofficial Skyrim Special Edition Patch.esp\r\n";

    fn bac_skyrim(d: &Path) -> (PathBuf, PathBuf, Racines) {
        let (jeu, _my, racines) = bac_a_sable(d);
        std::fs::create_dir_all(jeu.join("Data")).unwrap();
        for f in ["Skyrim.esm", "Update.esm", "Dawnguard.esm", "HearthFires.esm", "Dragonborn.esm"] {
            std::fs::write(jeu.join("Data").join(f), f.as_bytes()).unwrap();
        }
        std::fs::write(jeu.join("SkyrimSE.exe"), b"exe").unwrap();
        let local = racines.appdata_local.clone().unwrap();
        std::fs::create_dir_all(local.join("Skyrim Special Edition")).unwrap();
        let plugins = local.join("Skyrim Special Edition/plugins.txt");
        std::fs::write(&plugins, PLUGINS_AVANT).unwrap();
        (jeu, plugins, racines)
    }

    /// Contre-relecture M2c (I3) : un original à remettre qui n'est plus à l'abri fait refuser le retrait AVANT de toucher à
    /// l'activation (« rien n'est retiré » est vrai : les lignes de Frogtend sont toujours là, le mod aussi).
    #[test]
    fn un_original_perdu_refuse_le_retrait_avant_l_activation() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, plugins, racines) = bac_skyrim(d.path());
        std::fs::create_dir_all(jeu.join("Data")).unwrap();
        std::fs::write(jeu.join("Data/Immersive Citizens - AI Overhaul.bsa"), b"original").unwrap();
        let a = d.path().join("173-292849.zip");
        archive_skyrim(&a);
        let (savoir, plan): (SavoirNexus, PlanNexus) = (serde_json::from_value(ex::v(ex::SAVOIR_SKYRIM)).unwrap(), plan_de(ex::PLAN_SKYRIM_PRET));
        let garde = dossier_mods(&jeu);
        let b = installer_plan_nexus(&racines, &garde, &a, &savoir, &plan, &demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET), &|_, _, _| {}).unwrap();
        assert_eq!(b.remplaces, 1);
        let cle = installes_dans(&garde)[0].cle.clone();
        let active = std::fs::read(&plugins).unwrap();
        // L'original gardé disparaît.
        std::fs::remove_file(garde.join(&cle).join("remplaces/Data/Immersive Citizens - AI Overhaul.bsa")).unwrap();
        let e = desinstaller_racines(&racines, &garde, &cle, false).unwrap_err();
        assert!(matches!(&e, Erreur::Disque(m) if m.contains("rien n'est retiré")), "{e:?}");
        assert_eq!(std::fs::read(&plugins).unwrap(), active, "l'activation n'a pas été touchée");
        assert!(jeu.join("Data/Immersive Citizens - ELE patch.esp").is_file() && installes_dans(&garde).len() == 1, "rien n'est retiré");
        // Le fichier changé par la personne n'a pas besoin de son original (il est gardé) : le retrait passe.
        std::fs::write(jeu.join("Data/Immersive Citizens - AI Overhaul.bsa"), b"change par la personne").unwrap();
        let r = desinstaller_racines(&racines, &garde, &cle, false).unwrap();
        assert_eq!(r.gardes, ["Data/Immersive Citizens - AI Overhaul.bsa"]);
        assert_eq!(std::fs::read(&plugins).unwrap(), PLUGINS_AVANT);
    }

    #[test]
    fn le_plan_reel_de_skyrim_pose_dans_data_et_active_deux_plugins_dans_appdata() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, plugins, racines) = bac_skyrim(d.path());
        let a = d.path().join("173-292849.zip");
        archive_skyrim(&a);
        // Des extensions servies en majuscules : comparées sans casse (mises en minuscules).
        let mut sv = ex::v(ex::SAVOIR_SKYRIM);
        sv["activation"]["extensions"] = serde_json::json!([".ESP", ".esm", ".Esl"]);
        let (savoir, plan): (SavoirNexus, PlanNexus) = (serde_json::from_value(sv).unwrap(), plan_de(ex::PLAN_SKYRIM_PRET));
        let garde = dossier_mods(&jeu);
        let avant_jeu = sans_frogtend(&jeu);
        let b = installer_plan_nexus(&racines, &garde, &a, &savoir, &plan, &demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET), &|_, _, _| {}).unwrap();
        assert_eq!(b.ajoutes, 3);
        for f in ["Immersive Citizens - AI Overhaul.bsa", "Immersive Citizens - AI Overhaul.esp", "Immersive Citizens - ELE patch.esp"] {
            assert!(jeu.join("Data").join(f).is_file(), "{f}");
        }
        assert!(!jeu.join("Data/Immersive Citizens - ELFX Enhancer patch.esp").exists() && !jeu.join("Data/Fomod").exists() && !jeu.join("Fomod").exists());
        assert!(!jeu.join("Data/02_Patches").exists() && !jeu.join("Data/Images").exists() && !jeu.join("Installer SSE - Immersive Citizens - AI Overhaul").exists(), "aucun dossier de l'archive créé");
        assert_eq!(std::fs::read(&plugins).unwrap(), [PLUGINS_AVANT, b"*Immersive Citizens - AI Overhaul.esp\r\n*Immersive Citizens - ELE patch.esp\r\n"].concat());
        let m = &installes_dans(&garde)[0];
        let act = m.activation.as_ref().unwrap();
        assert_eq!((act.racine.as_str(), act.chemin.as_str()), (RACINE_APPDATA_LOCAL, "Skyrim Special Edition/plugins.txt"));
        assert_eq!(act.lignes, ["*Immersive Citizens - AI Overhaul.esp", "*Immersive Citizens - ELE patch.esp"]);
        assert_eq!(m.bases.get(RACINE_APPDATA_LOCAL).map(PathBuf::from), racines.appdata_local.clone(), "la base AppData notée");
        assert!(m.fichiers.iter().all(|p| p.racine == RACINE_JEU));
        assert_eq!(m.revision_plan.as_deref(), Some("46c4574d"));
        // Le jeu ajoute une ligne : au retrait, les DEUX lignes de Frogtend partent, la sienne reste.
        let mut o = std::fs::read(&plugins).unwrap();
        o.extend_from_slice(b"*Autre.esp\r\n");
        std::fs::write(&plugins, &o).unwrap();
        desinstaller_racines(&racines, &garde, &m.cle, false).unwrap();
        assert_eq!(std::fs::read(&plugins).unwrap(), [PLUGINS_AVANT, b"*Autre.esp\r\n"].concat());
        assert_eq!(sans_frogtend(&jeu), avant_jeu);
        // 11 : la personne a retiré UNE des deux lignes de Frogtend : l'autre part, la manquante est dite, la copie
        // d'avant est gardée, rien d'autre n'est touché.
        installer_plan_nexus(&racines, &garde, &a, &savoir, &plan, &demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET), &|_, _, _| {}).unwrap();
        let cle = installes_dans(&garde)[0].cle.clone();
        let o = std::fs::read(&plugins).unwrap();
        let sans_ele = String::from_utf8(o).unwrap().replace("*Immersive Citizens - ELE patch.esp\r\n", "");
        std::fs::write(&plugins, &sans_ele).unwrap();
        let r = desinstaller_racines(&racines, &garde, &cle, false).unwrap();
        assert_eq!((r.activation_laissee, r.lignes_absentes.clone()), (true, vec!["*Immersive Citizens - ELE patch.esp".to_string()]));
        assert_eq!(std::fs::read(&plugins).unwrap(), [PLUGINS_AVANT, b"*Autre.esp\r\n"].concat());
        assert!(garde.join(&cle).join("activation").join("avant").is_file(), "la copie d'avant est gardée");
        assert_eq!(sans_frogtend(&jeu), avant_jeu);
        // 13 : un manifeste hors du jeu SANS sa base notée : le retrait est refusé (rien ne prouve que c'est la même).
        installer_plan_nexus(&racines, &garde, &a, &savoir, &plan, &demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET), &|_, _, _| {}).unwrap();
        let mf = garde.join(format!("{cle}.json"));
        let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(&mf).unwrap()).unwrap();
        v.as_object_mut().unwrap().remove("bases");
        std::fs::write(&mf, v.to_string()).unwrap();
        let e = desinstaller_racines(&racines, &garde, &cle, false).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("AppData") && m.contains("changé de place")), "{e:?}");
        assert!(jeu.join("Data/Immersive Citizens - AI Overhaul.esp").is_file());
        std::fs::remove_file(&mf).unwrap();
        // Un manifeste qui dirait avoir POSÉ un fichier dans AppData : il n'existe pas pour Frogtend.
        let faux = serde_json::json!({"cle": "0123456789abcdee", "mod_nom": "F", "fichier": "", "depot": "", "tag": "", "sha256_archive": "", "pose_le": "", "etat": "installe",
            "fichiers": [{"chemin": "Skyrim Special Edition/x.esp", "sorte": "ajoute", "sha256_pose": "", "racine": RACINE_APPDATA_LOCAL}], "dossiers": []});
        std::fs::write(garde.join("0123456789abcdee.json"), faux.to_string()).unwrap();
        assert!(installes_dans(&garde).is_empty());
    }

    /// Les refus, chacun AVANT de toucher au jeu ou à plugins.txt.
    #[test]
    fn les_plans_douteux_sont_refuses_sans_rien_toucher() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, plugins, racines) = bac_skyrim(d.path());
        let a = d.path().join("173-292849.zip");
        archive_skyrim(&a);
        let garde = dossier_mods(&jeu);
        let avant_jeu = sans_frogtend(&jeu);
        let essai = |savoir: serde_json::Value, plan: serde_json::Value, dm: DemandeNexus| -> Erreur {
            let e = installer_plan_nexus(&racines, &garde, &a, &serde_json::from_value(savoir).unwrap(), &serde_json::from_value(plan).unwrap(), &dm, &|_, _, _| {}).unwrap_err();
            assert_eq!(sans_frogtend(&jeu), avant_jeu, "rien n'est xcommod ({e:?})");
            assert_eq!(std::fs::read(&plugins).unwrap(), PLUGINS_AVANT, "plugins.txt intact ({e:?})");
            assert!(installes_dans(&garde).is_empty());
            e
        };
        let (s0, p0) = (ex::v(ex::SAVOIR_SKYRIM), ex::v(ex::PLAN_SKYRIM_PRET));
        let d0 = demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET);
        let refus = |e: &Erreur, mot: &str| assert!(matches!(e, Erreur::Refus(m) if m.contains(mot)), "« {mot} » attendu : {e:?}");
        // B1 : une règle vers AppData\Local (par la racine du savoir ou par la base) : jamais.
        for r in ["sse_local", RACINE_APPDATA_LOCAL] {
            let mut p = p0.clone();
            p["actions"][0]["regles"][0]["vers_racine"] = r.into();
            refus(&essai(s0.clone(), p, d0.clone()), "AppData");
        }
        // I1 : `ne_jamais_ecraser` touché (casse ignorée) : le mod entier.
        let mut p = p0.clone();
        p["actions"][0]["regles"][0]["vers"] = "skyrim.ESM".into();
        refus(&essai(s0.clone(), p, d0.clone()), "jamais écraser");
        // I2 : une valeur sans fichier xcommod ; un fichier xcommod sans l'extension attendue.
        let mut p = p0.clone();
        p["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "activer", "valeur": "Absent.esp"}));
        refus(&essai(s0.clone(), p, d0.clone()), "aucun fichier");
        let mut p = p0.clone();
        p["actions"][1]["valeur"] = "Immersive Citizens - AI Overhaul.bsa".into();
        refus(&essai(s0.clone(), p, d0.clone()), "extension");
        // `vers` vide.
        let mut p = p0.clone();
        p["actions"][0]["regles"][0]["vers"] = "".into();
        refus(&essai(s0.clone(), p, d0.clone()), "destination vide");
        // Une action pas encore gérée.
        let mut p = p0.clone();
        p["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "argument_lancement", "valeur": "-x"}));
        refus(&essai(s0.clone(), p, d0.clone()), "pas encore gérée");
        // Le nombre de fichiers lu par Firehouse ≠ l'archive ; des fichiers non couverts.
        let mut p = p0.clone();
        p["fichiers"] = 11.into();
        refus(&essai(s0.clone(), p, d0.clone()), "11");
        let mut p = p0.clone();
        p["fichiers_couverts"] = 9.into();
        refus(&essai(s0.clone(), p, d0.clone()), "ne couvre pas");
        // Un plan calculé sur une autre révision du savoir.
        let mut p = p0.clone();
        p["revision_savoir"] = "2026-12-03.9".into();
        assert!(matches!(essai(s0.clone(), p, d0.clone()), Erreur::Conflit(_)));
        // Une archive qui n'est pas celle annoncée (par `obtenir`, ou par le plan : champ de 4.41.5).
        assert!(matches!(essai(s0.clone(), p0.clone(), DemandeNexus { sha256_archive: "0".repeat(64), ..d0.clone() }), Erreur::Conflit(_)));
        let mut p = p0.clone();
        p["archive_sha256"] = "1".repeat(64).into();
        assert!(matches!(essai(s0.clone(), p, d0.clone()), Erreur::Conflit(_)));
        // Un plan pour un autre mod ; un plan pas prêt.
        refus(&essai(s0.clone(), p0.clone(), DemandeNexus { mod_id: 174, ..d0.clone() }), "autre mod");
        refus(&essai(s0.clone(), ex::v(ex::PLAN_SKYRIM_A_CHOISIR), d0.clone()), "pas prêt");
        // Le savoir : inconnu ; une racine au nom d'une base (B3) ; une protection illisible ; un format inconnu.
        refus(&essai(serde_json::json!({"ok": true, "etat": "inconnu"}), p0.clone(), d0.clone()), "ne sait pas encore");
        let mut s = s0.clone();
        s["racines"].as_array_mut().unwrap().push(serde_json::json!({"nom": "jeu", "base": "jeu", "chemin": "Data"}));
        refus(&essai(s, p0.clone(), d0.clone()), "nom d'une base");
        for faux in [serde_json::json!({"racine": "inconnue", "chemin": "x.esm"}), serde_json::json!({"chemin": "x.esm"}), serde_json::json!({"racine": "data", "chemin": "../x"}), serde_json::json!("Skyrim.esm")] {
            let mut s = s0.clone();
            s["ne_jamais_ecraser"].as_array_mut().unwrap().push(faux);
            refus(&essai(s, p0.clone(), d0.clone()), "protection");
        }
        let mut s = s0.clone();
        s["activation"]["format"] = "xml".into();
        refus(&essai(s, p0.clone(), d0.clone()), "ne connaît pas");
        let mut s = s0.clone();
        s["activation"]["extensions"] = serde_json::json!(["ESP"]);
        refus(&essai(s, p0.clone(), d0.clone()), "extensions");
        // Le plan RÉEL de la 4.41.5 (savoir 2026-12-04.2, `archive_sha256` de la vraie archive) : sur le savoir réel de
        // la 4.41.3 (2026-12-04.1), refusé ; sur un savoir dont SEULE la révision est portée à .2, l'empreinte de la
        // vraie archive n'est pas celle de la fausse archive du test : refusé aussi.
        let d45 = demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_4415);
        assert!(matches!(essai(s0.clone(), ex::v(ex::PLAN_SKYRIM_4415), d45.clone()), Erreur::Conflit(m) if m.contains("a changé depuis le plan")));
        let mut s2 = s0.clone();
        s2["revision"] = "2026-12-04.2".into();
        assert!(matches!(essai(s2, ex::v(ex::PLAN_SKYRIM_4415), d45), Erreur::Conflit(m) if m.contains("pas celle que Firehouse a lue")));
        // Un accord donné sur une autre révision du plan, ou aucun : refusé (« redis oui »).
        assert!(matches!(essai(s0.clone(), p0.clone(), DemandeNexus { revision_plan_acceptee: Some("251c53bd".into()), ..d0.clone() }), Erreur::Conflit(m) if m.contains("redis oui")));
        assert!(matches!(essai(s0.clone(), p0.clone(), DemandeNexus { revision_plan_acceptee: None, ..d0.clone() }), Erreur::Conflit(_)));
        // Un savoir sans `jeu`, ou pour un autre jeu.
        let mut s = s0.clone();
        s.as_object_mut().unwrap().remove("jeu");
        refus(&essai(s, p0.clone(), d0.clone()), "autre jeu");
        // I5 / 12 : plugins.txt en lecture seule : refusé AVANT de poser les fichiers.
        let mut perm = std::fs::metadata(&plugins).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&plugins, perm.clone()).unwrap();
        refus(&essai(s0.clone(), p0.clone(), d0.clone()), "lecture seule");
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&plugins, perm).unwrap();
        // Une activation demandée sans fichier d'activation au savoir.
        let mut s = s0.clone();
        s["activation"] = serde_json::Value::Null;
        refus(&essai(s, p0.clone(), d0.clone()), "sans fichier d'activation");
        // I3 : plugins.txt où la personne a DÉSACTIVÉ ce plugin (ligne sans « * ») : refusé, sa ligne jamais réécrite.
        let desactive = [PLUGINS_AVANT, b"Immersive Citizens - AI Overhaul.esp\r\n"].concat();
        std::fs::write(&plugins, &desactive).unwrap();
        let e = installer_plan_nexus(&racines, &garde, &a, &serde_json::from_value(s0.clone()).unwrap(), &serde_json::from_value(p0.clone()).unwrap(), &d0, &|_, _, _| {}).unwrap_err();
        refus(&e, "désactivé");
        assert_eq!(std::fs::read(&plugins).unwrap(), desactive);
        assert_eq!(sans_frogtend(&jeu), avant_jeu);
        assert!(installes_dans(&garde).is_empty());
    }

    /// CET : 19 fichiers sous `bin/`, vers la base `jeu` ; compatibilité ; I5 à la pose ; ArchiveXL et son prérequis.
    fn archive_cet(a: &Path) {
        let mut noms: Vec<String> = vec!["bin/x64/version.dll".into(), "bin/x64/global.ini".into(), "bin/x64/LICENSE".into(), "bin/x64/plugins/cyber_engine_tweaks.asi".into()];
        for i in 0..15 {
            noms.push(format!("bin/x64/plugins/cyber_engine_tweaks/scripts/json/f{i}.lua"));
        }
        let l: Vec<(&str, &[u8])> = noms.iter().map(|n| (n.as_str(), n.as_bytes())).collect();
        zip_de(a, &l);
    }

    #[test]
    fn le_plan_reel_de_cet_et_celui_d_archivexl_avec_son_prerequis() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, _my, racines) = bac_a_sable(d.path());
        std::fs::create_dir_all(jeu.join("bin/x64")).unwrap();
        std::fs::write(jeu.join("bin/x64/Cyberpunk2077.exe"), b"exe").unwrap();
        std::fs::write(jeu.join("bin/x64/global.ini"), b"du jeu").unwrap();
        let a = d.path().join("107-168615.zip");
        archive_cet(&a);
        let savoir = savoir_de(ex::SAVOIR_CYBERPUNK_4415);
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let d0 = demande_pour("cyberpunk2077", 107, 168615, &a, ex::PLAN_CET);
        let pose = |p: &serde_json::Value, dm: &DemandeNexus| installer_plan_nexus(&racines, &garde, &a, &savoir, &serde_json::from_value(p.clone()).unwrap(), dm, &|_, _, _| {});
        // Le plan réel tel quel (savoir 2026-12-04.3) sur le savoir réel de la 4.41.5 (2026-12-04.4) : refusé.
        assert!(matches!(pose(&ex::v(ex::PLAN_CET), &d0), Err(Erreur::Conflit(m)) if m.contains("a changé depuis le plan")));
        assert_eq!(sans_frogtend(&jeu), avant);
        let p0 = plan_cyberpunk_sur_savoir_4415(ex::PLAN_CET);
        // Compatibilité false/haute : refusée ; false/moyenne : seulement après l'accord de la personne.
        let mut p = p0.clone();
        p["compatibilite"] = serde_json::json!({"compatible": false, "certitude": "haute", "raison": "vise la 2.1"});
        assert!(matches!(pose(&p, &d0), Err(Erreur::Refus(m)) if m.contains("pas compatible") && m.contains("vise la 2.1")));
        p["compatibilite"]["certitude"] = "moyenne".into();
        assert!(matches!(pose(&p, &d0), Err(Erreur::Refus(m)) if m.contains("confirme")));
        // I5 : une destination en lecture seule : refusée avant la pose, avec un message clair.
        let ini = jeu.join("bin/x64/global.ini");
        let mut perm = std::fs::metadata(&ini).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&ini, perm.clone()).unwrap();
        assert!(matches!(pose(&p0, &d0), Err(Erreur::Refus(m)) if m.contains("lecture seule")));
        assert_eq!(sans_frogtend(&jeu), avant);
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&ini, perm).unwrap();
        // L'empreinte annoncée par le plan (4.41.5), juste : xcommod ; l'original remplacé est gardé.
        let mut p = p0.clone();
        p["archive_sha256"] = d0.sha256_archive.to_uppercase().into();
        let b = pose(&p, &DemandeNexus { avertissement_accepte: true, ..d0.clone() }).unwrap();
        assert_eq!(b, Bilan { ajoutes: 18, remplaces: 1, identiques: 0 });
        assert_eq!(std::fs::read(jeu.join("bin/x64/global.ini")).unwrap(), b"bin/x64/global.ini");
        assert_eq!(std::fs::read(jeu.join("bin/x64/Cyberpunk2077.exe")).unwrap(), b"exe");
        assert!(installes_dans(&garde)[0].activation.is_none());
        assert_eq!(mods_nexus_poses(&garde, "cyberpunk2077"), [107]);
        // ArchiveXL (plan réel) : son prérequis RED4ext (2380) pas xcommod par Frogtend : refusé, en le disant.
        let ax = d.path().join("4198-184341.zip");
        let mut noms: Vec<String> = (0..20).map(|i| format!("r6/scripts/ArchiveXL/f{i}.reds")).collect();
        noms.extend((0..9).map(|i| format!("red4ext/plugins/ArchiveXL/f{i}.dll")));
        zip_de(&ax, &noms.iter().map(|n| (n.as_str(), n.as_bytes())).collect::<Vec<(&str, &[u8])>>());
        let pax: PlanNexus = serde_json::from_value(plan_cyberpunk_sur_savoir_4415(ex::PLAN_PREREQUIS)).unwrap();
        let dax = demande_pour("cyberpunk2077", 4198, 184341, &ax, ex::PLAN_PREREQUIS);
        let e = installer_plan_nexus(&racines, &garde, &ax, &savoir, &pax, &DemandeNexus { prerequis_poses: mods_nexus_poses(&garde, "cyberpunk2077"), ..dax.clone() }, &|_, _, _| {}).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("mod 2380")), "{e:?}");
        // Avec le nom lu dans la fiche : dit par son nom.
        let noms = std::collections::HashMap::from([(2380, "RED4ext".to_string())]);
        let e = installer_plan_nexus(&racines, &garde, &ax, &savoir, &pax, &DemandeNexus { noms_prerequis: noms, ..dax.clone() }, &|_, _, _| {}).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("« RED4ext » (mod 2380)")), "{e:?}");
        assert!(!jeu.join("r6").exists());
        // Posé par Frogtend avant (dit par l'orchestration) : ArchiveXL se pose.
        installer_plan_nexus(&racines, &garde, &ax, &savoir, &pax, &DemandeNexus { prerequis_poses: vec![107, 2380], ..dax }, &|_, _, _| {}).unwrap();
        assert!(jeu.join("r6/scripts/ArchiveXL/f0.reds").is_file() && jeu.join("red4ext/plugins/ArchiveXL/f8.dll").is_file());
        // Tout se retire : le jeu redevient identique.
        for m in installes_dans(&garde) {
            desinstaller_racines(&racines, &garde, &m.cle, false).unwrap();
        }
        assert_eq!(sans_frogtend(&jeu), avant);
    }

    /// `savoir.exe` (annoncé pour 4.41.5) : la version du programme lue par Windows. Aucun exe de jeu : une DLL de Windows
    /// COPIÉE dans le temporaire (seule lecture du dossier système).
    #[cfg(windows)]
    #[test]
    fn la_version_du_programme_du_jeu_se_lit_d_apres_le_savoir() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, _my, racines) = bac_a_sable(d.path());
        std::fs::create_dir_all(jeu.join("bin/x64")).unwrap();
        let systeme = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32").join("kernel32.dll");
        let exe = jeu.join("bin/x64/Cyberpunk2077.exe");
        std::fs::copy(&systeme, &exe).unwrap();
        let v = version_produit(&exe).expect("une version");
        let (fichier, _) = crate::mods_vortex::version_programme(&exe).unwrap();
        assert_eq!(v.split('.').next(), fichier.split('.').next(), "{v} / {fichier}");
        // Le savoir RÉEL de la 4.41.5 (`exe` : jeu, bin/x64/Cyberpunk2077.exe).
        let mut s = savoir_de(ex::SAVOIR_CYBERPUNK_4415);
        assert_eq!(version_exe_du_savoir(&s, &racines), Some(v));
        assert!(verifier_savoir(&s).is_ok());
        for vide in [None, Some(serde_json::Value::Null)] {
            s.exe = vide;
            assert_eq!(version_exe_du_savoir(&s, &racines), None, "absent ou null : pas de version_exe");
            assert!(verifier_savoir(&s).is_ok());
        }
        // Douteux : pas de version ; sous AppData ou pas un .exe : le savoir est refusé.
        std::fs::create_dir_all(racines.appdata_local.as_ref().unwrap().join("Jeu")).unwrap();
        std::fs::copy(&systeme, racines.appdata_local.as_ref().unwrap().join("Jeu/x.exe")).unwrap();
        std::fs::copy(&systeme, jeu.join("bin/x64/k.dll")).unwrap();
        for (faux, savoir_refuse) in [
            (serde_json::json!({"racine": "inconnue", "chemin": "bin/x64/Cyberpunk2077.exe"}), true),
            (serde_json::json!({"racine": "jeu", "chemin": "../x.exe"}), true),
            (serde_json::json!({"racine": "jeu", "chemin": "bin/x64/absent.exe"}), false),
            (serde_json::json!({"racine": "appdata_local", "chemin": "Jeu/x.exe"}), true),
            (serde_json::json!({"racine": "jeu", "chemin": "bin/x64/k.dll"}), true),
            (serde_json::json!("bin/x64/Cyberpunk2077.exe"), true),
        ] {
            s.exe = Some(faux.clone());
            assert_eq!(version_exe_du_savoir(&s, &racines), None, "{faux}");
            assert_eq!(verifier_savoir(&s).is_err(), savoir_refuse, "{faux}");
        }
        // La casse de « .EXE » ne compte pas.
        std::fs::copy(&systeme, jeu.join("bin/x64/MAJ.EXE")).unwrap();
        s.exe = Some(serde_json::json!({"racine": "jeu", "chemin": "bin/x64/MAJ.EXE"}));
        assert!(version_exe_du_savoir(&s, &racines).is_some());
        // Un fichier sans ressource de version.
        std::fs::write(jeu.join("bin/x64/vide.exe"), b"MZ").unwrap();
        assert_eq!(version_produit(&jeu.join("bin/x64/vide.exe")), None);
    }

    #[test]
    fn un_jeu_ouvert_n_est_jamais_modde() {
        let d = tempfile::tempdir().unwrap();
        assert!(jeu_libre_pour_une_pose(d.path(), false).is_ok());
        assert!(matches!(jeu_libre_pour_une_pose(d.path(), true), Err(Erreur::Refus(m)) if m.contains("ouvert")));
    }

    // --- M3a (04/12) : le contrat 1.63, lot 1, sur ses exemples RÉELS (registre D1, plan D3, savoir RE4 .10). Les
    // archives sont FABRIQUÉES ici (REFramework.zip : dinput8.dll + reframework_revision.txt, d'après `installation` ;
    // Skip Intro Movies : l'arborescence des règles du plan, contenus inventés). L'empreinte de l'outil du registre est
    // remplacée par celle de l'archive fabriquée (la vraie archive n'est pas dans le dépôt).

    use crate::nexus_relais::exemples_163 as ex3;

    fn registre_reel() -> crate::nexus_relais::RegistreOutils {
        serde_json::from_str(ex3::REGISTRE_D1).unwrap()
    }

    /// REFramework.zip fabriqué ; rend l'outil du registre RÉEL avec l'empreinte et la taille de cette archive.
    fn reframework(d: &Path, dll: &[u8]) -> (crate::nexus_relais::OutilNexus, PathBuf) {
        let a = d.join(format!("REFramework-{}.zip", dll.len()));
        zip_de(&a, &[("dinput8.dll", dll), ("reframework_revision.txt", b"nightly-01466")]);
        let mut o = registre_reel().outil("reframework").unwrap().clone();
        o.fichier.sha256 = crate::sauvegarde::empreinte(&a).unwrap();
        o.fichier.taille_octets = std::fs::metadata(&a).unwrap().len();
        (o, a)
    }

    /// Skip Intro Movies for RE4R (3169/17791) fabriqué : 5 fichiers, comme `fichiers: 5` du plan réel.
    fn archive_skip_intro(a: &Path) {
        let r = "Skip Intro Movies for RE4R/";
        zip_de(
            a,
            &[
                (r, b""),
                ("Skip Intro Movies for RE4R/modinfo.ini", b"name=Skip Intro"),
                ("Skip Intro Movies for RE4R/screenshot.jpg", b"jpg"),
                ("Skip Intro Movies for RE4R/natives/STM/_Chainsaw/Movie/Logo_Capcom.bk2", b"vide 1"),
                ("Skip Intro Movies for RE4R/natives/STM/_Chainsaw/Movie/Logo_REEngine.bk2", b"vide 2"),
                ("Skip Intro Movies for RE4R/natives/STM/_Chainsaw/Movie/Intro.bk2", b"vide 3"),
            ],
        );
    }

    /// Le jeu RE4 2023 d'un bac à sable (re4.exe seul) et ses racines (jamais les vrais Documents).
    fn bac_re4(d: &Path) -> (PathBuf, Racines) {
        let jeu = d.join("RESIDENT EVIL 4  BIOHAZARD RE4");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("re4.exe"), b"MZ re4").unwrap();
        (jeu.clone(), Racines::seulement_jeu(&jeu))
    }

    /// La demande d'une pose du plan réel D3, avec l'outil fourni.
    fn demande_re4(a: &Path, outils: Vec<OutilFourni>) -> DemandeNexus {
        DemandeNexus { outils, ..demande_pour("residentevil42023", 3169, 17791, a, ex3::PLAN_RE4_D3) }
    }

    /// Le plan RÉEL D3, SANS son `archive_sha256` (celle de la vraie archive : l'archive des tests est fabriquée).
    fn plan_re4_v() -> Value {
        let mut p = ex::v(ex3::PLAN_RE4_D3);
        p.as_object_mut().unwrap().remove("archive_sha256");
        p
    }

    fn plan_re4() -> crate::nexus_relais::PlanNexus {
        serde_json::from_value(plan_re4_v()).unwrap()
    }

    fn savoir_re4() -> crate::nexus_relais::SavoirNexus {
        savoir_de(ex3::SAVOIR_RE4)
    }

    #[test]
    fn le_registre_le_plan_et_le_savoir_reels_du_lot_1_se_lisent() {
        let r = registre_reel();
        let o = r.outil("reframework").unwrap();
        assert_eq!((o.portee.as_str(), o.revision.as_str(), o.fichier.taille_octets, o.place_disque_octets), ("jeu", "5c8f3cc7a805", 13_159_999, 22_421_504));
        assert_eq!((o.duree_estimee_min.min, o.duree_estimee_min.max, o.dll_proxy.clone()), (1, 2, vec!["dinput8.dll".to_string()]));
        assert_eq!(crate::nexus_relais::avertissements_lus(&o.avertissements)[0].sorte, "antivirus");
        assert_eq!(o.source.sorte, "officiel");
        assert_eq!(r.outil("fluffy").unwrap().portee, "pc");
        assert_eq!(crate::nexus_relais::OutilNexus::du_mod(&r.outils, "residentevil42023", 12).map(|o| o.cle.as_str()), Some("reframework"));
        assert_eq!(crate::nexus_relais::OutilNexus::du_mod(&r.outils, "residentevil42023", 14).map(|o| o.cle.as_str()), Some("fluffy"));
        let p = plan_re4();
        let a = crate::nexus_relais::analyser_actions(&p.actions).unwrap();
        assert!(matches!(&a[0], crate::nexus_relais::ActionPlan::InstallerOutil(c) if c == "reframework"));
        assert!(matches!(&a[1], crate::nexus_relais::ActionPlan::IniCle(i) if i.cle == "LooseFileLoader_Enabled" && i.valeur == "true"));
        assert!(matches!(&a[2], crate::nexus_relais::ActionPlan::PoserMod(_)));
        assert_eq!(crate::nexus_relais::avertissements_lus(&p.avertissements)[0].sorte, "dll_deposee");
        assert!(crate::nexus_relais::gestes_a_la_main(&p.a_la_main).unwrap().is_empty());
        let s = savoir_re4();
        assert_eq!((s.etat.as_str(), s.gestionnaire.as_ref().and_then(|g| g.as_str())), ("verifie", Some("frogtend")));
        assert!(s.api_graphique.is_none(), "`api_graphique: null` toléré");
        verifier_savoir(&s).unwrap();
        verifier_gestionnaire(&s, false).unwrap();
    }

    #[test]
    fn re4_skip_intro_pose_reframework_le_loose_file_loader_puis_le_mod_et_tout_se_retire() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL REFramework");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut suivi = SuiviPose::default();
        let dm = demande_re4(&a, vec![OutilFourni { outil: outil.clone(), archive: Some(ar.clone()) }]);
        let b = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &dm, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(b, Bilan { ajoutes: 3, remplaces: 0, identiques: 0 });
        assert_eq!(suivi, SuiviPose { outils_poses: vec!["reframework".into()], ..Default::default() });
        // L'outil : SEULEMENT dinput8.dll à la racine du jeu (le reste de l'archive ignoré).
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"DLL REFramework");
        assert!(!jeu.join("reframework_revision.txt").exists());
        // Le Loose File Loader : un fichier créé avec cette seule ligne, en CRLF.
        assert_eq!(std::fs::read(jeu.join("re2_fw_config.txt")).unwrap(), b"LooseFileLoader_Enabled=true\r\n");
        assert_eq!(std::fs::read(jeu.join("natives/STM/_Chainsaw/Movie/Intro.bk2")).unwrap(), b"vide 3");
        assert!(!jeu.join("modinfo.ini").exists() && !jeu.join("screenshot.jpg").exists());
        // Deux manifestes : l'outil (clé, version, révision, empreinte) et le mod (outils exigés, réglage noté).
        let ms = installes_dans(&garde);
        let mo = ms.iter().find(|m| m.outil.is_some()).unwrap();
        let o = mo.outil.as_ref().unwrap();
        assert_eq!((o.cle.as_str(), o.revision.as_str(), o.sha256.as_str()), ("reframework", "5c8f3cc7a805", outil.fichier.sha256.as_str()));
        assert_eq!((mo.cle.clone(), mo.mod_id, mo.domaine.as_deref()), (crate::mods_outils::cle_manifeste_outil("reframework"), None, Some("residentevil42023")));
        let mm = ms.iter().find(|m| m.mod_id == Some(3169)).unwrap();
        assert_eq!(mm.outils_requis, ["reframework"]);
        assert_eq!(mm.ini.len(), 1);
        assert_eq!((mm.ini[0].valeur_avant.clone(), mm.ini[0].valeur_posee.as_str(), mm.ini[0].cree), (None, "true", true));
        assert_eq!(mods_nexus_poses(&garde, "residentevil42023"), [3169], "l'outil n'est pas un mod posé");
        // L'outil exigé par un mod posé : son retrait est REFUSÉ, rien n'est touché.
        let e = desinstaller_racines(&racines, &garde, &mo.cle, false).unwrap_err();
        assert_eq!(e.to_string(), OUTIL_UTILISE);
        assert!(jeu.join("dinput8.dll").exists());
        // Le mod retiré : ses fichiers et SA ligne (le fichier créé par Frogtend, redevenu vide, retiré) ; l'outil reste.
        let r = desinstaller_racines(&racines, &garde, &mm.cle, false).unwrap();
        assert_eq!(r.ini_laissees, 0);
        assert!(!jeu.join("natives").exists() && !jeu.join("re2_fw_config.txt").exists());
        assert!(jeu.join("dinput8.dll").exists(), "retirer le dernier mod ne retire pas l'outil");
        // Plus aucun mod ne l'exige : l'outil se retire, le jeu redevient celui d'avant.
        desinstaller_racines(&racines, &garde, &mo.cle, false).unwrap();
        assert_eq!(sans_frogtend(&jeu), avant);
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn le_reglage_rend_la_valeur_d_avant_meme_si_reframework_a_reecrit_le_fichier() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        std::fs::write(jeu.join("re2_fw_config.txt"), b"FirstTime=false\nLooseFileLoader_Enabled=false\nMenuKey=45\n").unwrap();
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let dm = demande_re4(&a, vec![OutilFourni { outil, archive: Some(ar) }]);
        installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &dm, &|_, _, _| {}).unwrap();
        assert_eq!(std::fs::read(jeu.join("re2_fw_config.txt")).unwrap(), b"FirstTime=false\nLooseFileLoader_Enabled=true\nMenuKey=45\n");
        // Une copie d'avant est gardée (jamais remise en entier).
        let cle = cle_nexus("residentevil42023", 3169, 17791);
        assert!(garde.join(&cle).join("ini").join("avant-0").is_file());
        // REFramework réécrit le fichier ENTIER à son enregistrement (autre ordre, un réglage en plus).
        std::fs::write(jeu.join("re2_fw_config.txt"), b"MenuKey=45\nLooseFileLoader_Enabled=true\nFirstTime=false\nFontSize=16\n").unwrap();
        let r = desinstaller_racines(&racines, &garde, &cle, false).unwrap();
        assert_eq!(r.ini_laissees, 0);
        assert_eq!(std::fs::read(jeu.join("re2_fw_config.txt")).unwrap(), b"MenuKey=45\nLooseFileLoader_Enabled=false\nFirstTime=false\nFontSize=16\n");
    }

    #[test]
    fn une_ligne_disparue_ou_changee_n_est_jamais_touchee_au_retrait() {
        for apres in [&b"FontSize=16\n"[..], b"LooseFileLoader_Enabled=false\nFontSize=16\n"] {
            let d = tempfile::tempdir().unwrap();
            let (jeu, racines) = bac_re4(d.path());
            let garde = dossier_mods(&jeu);
            let (outil, ar) = reframework(d.path(), b"DLL");
            let a = d.path().join("3169-17791.zip");
            archive_skip_intro(&a);
            installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
            std::fs::write(jeu.join("re2_fw_config.txt"), apres).unwrap();
            let r = desinstaller_racines(&racines, &garde, &cle_nexus("residentevil42023", 3169, 17791), false).unwrap();
            assert_eq!(r.ini_laissees, 1);
            assert_eq!(std::fs::read(jeu.join("re2_fw_config.txt")).unwrap(), apres, "rien n'est touché");
        }
    }

    #[test]
    fn un_autre_chargeur_deja_dans_le_jeu_fait_tout_refuser_sans_rien_toucher() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        std::fs::write(jeu.join("dinput8.dll"), b"ASI Loader").unwrap();
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut suivi = SuiviPose::default();
        let e = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil, archive: Some(ar) }]), &mut suivi, &|_, _, _| {})
            .unwrap_err();
        assert_eq!(e.to_string(), crate::mods_outils::CHARGEUR_EN_CONFLIT);
        assert_eq!(suivi.code, Some("chargeur_en_conflit"), "noté là où le refus se produit");
        assert_eq!(suivi.outil_en_echec.as_deref(), Some("reframework"));
        assert_eq!(sans_frogtend(&jeu), avant, "jamais remplacé");
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn un_echec_du_mod_defait_l_outil_pose_dans_la_meme_operation() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        // Un fichier du jeu que le mod remplacerait, en lecture seule : la pose du mod échoue APRÈS celle de l'outil.
        let f = jeu.join("natives/STM/_Chainsaw/Movie/Intro.bk2");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, b"original").unwrap();
        let mut p = std::fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&f, p.clone()).unwrap();
        let avant = sans_frogtend(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut suivi = SuiviPose::default();
        let e = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil, archive: Some(ar) }]), &mut suivi, &|_, _, _| {})
            .unwrap_err();
        assert_eq!(suivi.code, Some("lecture_seule"), "{e}");
        assert!(suivi.outils_poses.is_empty() && suivi.echecs_defaite.is_empty(), "l'outil a été défait : rien n'est compté posé");
        assert!(!jeu.join("dinput8.dll").exists() && !jeu.join("re2_fw_config.txt").exists());
        assert!(installes_dans(&garde).is_empty());
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&f, p).unwrap();
        assert_eq!(sans_frogtend(&jeu), avant);
    }

    #[test]
    fn un_outil_deja_pose_n_est_ni_repose_ni_remplace_sans_accord() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL v1");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: outil.clone(), archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        assert_eq!(besoin_outil(&garde, &outil, false).unwrap(), BesoinOutil::Rien);
        // Un deuxième mod qui exige le même outil et la même clé (même plan, autre fichier) : rien n'est reposé (pas
        // d'archive fournie), la valeur d'avant est héritée.
        let mut p2 = plan_re4_v();
        p2["file_id"] = 17792.into();
        p2["actions"][2]["regles"][0]["vers"] = "natives2/".into();
        let plan2: crate::nexus_relais::PlanNexus = serde_json::from_value(p2).unwrap();
        let dm2 = DemandeNexus { file_id: 17792, ..demande_re4(&a, vec![OutilFourni { outil: outil.clone(), archive: None }]) };
        let mut suivi = SuiviPose::default();
        installer_plan_nexus_complet(&racines, &garde, &a, &savoir_re4(), &plan2, &dm2, &mut suivi, &|_, _, _| {}).unwrap();
        assert!(suivi.outils_poses.is_empty());
        assert_eq!(installes_dans(&garde).iter().filter(|m| m.outil.is_some()).count(), 1);
        // Le premier mod retiré : la clé reste (le second l'exige) ; le second retiré : elle part.
        desinstaller_racines(&racines, &garde, &cle_nexus("residentevil42023", 3169, 17791), false).unwrap();
        assert_eq!(std::fs::read(jeu.join("re2_fw_config.txt")).unwrap(), b"LooseFileLoader_Enabled=true\r\n");
        desinstaller_racines(&racines, &garde, &cle_nexus("residentevil42023", 3169, 17792), false).unwrap();
        assert!(!jeu.join("re2_fw_config.txt").exists());
        // Une autre révision chez Firehouse : sans accord, l'outil posé est GARDÉ (jamais remplacé seul).
        let (mut v2, ar2) = reframework(d.path(), b"DLL v2 plus longue");
        v2.revision = "6d9f00000000".into();
        assert_eq!(besoin_outil(&garde, &v2, false).unwrap(), BesoinOutil::Rien);
        assert_eq!(besoin_outil(&garde, &v2, true).unwrap(), BesoinOutil::MettreAJour);
        // Avec l'accord : mis à jour dans la même opération que le mod.
        let mut suivi = SuiviPose::default();
        let dm3 = DemandeNexus { outils_maj: vec!["reframework".into()], ..demande_re4(&a, vec![OutilFourni { outil: v2.clone(), archive: Some(ar2) }]) };
        installer_plan_nexus_complet(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &dm3, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, ["reframework"]);
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"DLL v2 plus longue");
        assert_eq!(outil_pose(&garde, "reframework").unwrap().outil.unwrap().revision, "6d9f00000000");
    }

    #[test]
    fn une_mise_a_jour_qui_echoue_remet_l_ancien_outil() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL v1");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        desinstaller_racines(&racines, &garde, &cle_nexus("residentevil42023", 3169, 17791), false).unwrap();
        // La nouvelle version accepte, mais le mod échoue (un fichier en lecture seule) : l'ancien outil revient.
        let f = jeu.join("natives/STM/_Chainsaw/Movie/Intro.bk2");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, b"original").unwrap();
        let mut p = std::fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&f, p.clone()).unwrap();
        let (mut v2, ar2) = reframework(d.path(), b"DLL v2 plus longue");
        v2.revision = "6d9f00000000".into();
        let dm = DemandeNexus { outils_maj: vec!["reframework".into()], ..demande_re4(&a, vec![OutilFourni { outil: v2, archive: Some(ar2) }]) };
        assert!(installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &dm, &|_, _, _| {}).is_err());
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"DLL v1");
        assert_eq!(outil_pose(&garde, "reframework").unwrap().outil.unwrap().revision, "5c8f3cc7a805");
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&f, p).unwrap();
    }

    #[test]
    fn les_refus_du_lot_1() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let avant = sans_frogtend(&jeu);
        let pose = |s: &crate::nexus_relais::SavoirNexus, p: &crate::nexus_relais::PlanNexus, dm: &DemandeNexus| installer_plan_nexus(&racines, &garde, &a, s, p, dm, &|_, _, _| {});
        let fourni = || vec![OutilFourni { outil: outil.clone(), archive: Some(ar.clone()) }];
        // Un outil que le registre ne décrit pas.
        assert!(pose(&savoir_re4(), &plan_re4(), &demande_re4(&a, vec![])).unwrap_err().to_string().contains("ne décrit pas"));
        // Un outil de portée « pc » (Fluffy) : pas encore géré.
        let mut pc = outil.clone();
        pc.portee = "pc".into();
        assert!(pose(&savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: pc, archive: Some(ar.clone()) }])).unwrap_err().to_string().contains("pas encore gérée"));
        // L'archive de l'outil n'est pas celle du registre.
        let mut autre = outil.clone();
        autre.fichier.sha256 = "0".repeat(64);
        assert!(matches!(pose(&savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: autre, archive: Some(ar.clone()) }])), Err(Erreur::Conflit(_))));
        // Un gestionnaire autre que Frogtend : les mods passent par lui.
        let mut fluffy = ex::v(ex3::SAVOIR_RE4);
        fluffy["gestionnaire"] = "fluffy".into();
        let e = pose(&serde_json::from_value(fluffy).unwrap(), &plan_re4(), &demande_re4(&a, fourni())).unwrap_err();
        assert!(e.to_string().contains("Fluffy Mod Manager"), "{e}");
        // Un geste à la main d'une forme inconnue : refus prudent.
        let mut p = plan_re4_v();
        p["a_la_main"] = serde_json::json!(["Dans Fluffy, coche le mod"]);
        assert!(pose(&savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, fourni())).unwrap_err().to_string().contains("geste"));
        // Une action du 1.63 pas encore servie (deposer_archive) : pas encore gérée.
        let mut p = plan_re4_v();
        p["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "deposer_archive", "vers_racine": "jeu", "vers": "x/"}));
        assert!(pose(&savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, fourni())).unwrap_err().to_string().contains("pas encore gérée"));
        // Une clé d'outil de forme non sûre.
        let mut p = plan_re4_v();
        p["actions"][0]["cle"] = "../reframework".into();
        assert!(pose(&savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, fourni())).is_err());
        // Rien n'a été touché.
        assert_eq!(sans_frogtend(&jeu), avant);
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn un_geste_a_la_main_bien_forme_est_note_le_mod_est_pose_a_activer() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut p = plan_re4_v();
        p["a_la_main"] = serde_json::json!([{"geste_court": "Lance le jeu une fois, puis reviens."}]);
        installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, vec![OutilFourni { outil, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        let m = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(3169)).unwrap();
        assert_eq!(m.a_activer, ["Lance le jeu une fois, puis reviens."]);
    }

    // --- M3a, corrections après revue (04/12) ---

    /// Une pose du plan réel D3 avec ce plan (en JSON) et ces outils ; rend le résultat et le suivi.
    fn poser_d3(racines: &Racines, garde: &Path, a: &Path, plan: &Value, outils: Vec<OutilFourni>, maj: Vec<String>) -> (Resultat<Bilan>, SuiviPose) {
        let mut suivi = SuiviPose::default();
        let dm = DemandeNexus { outils_maj: maj, ..demande_re4(a, outils) };
        let r = installer_plan_nexus_complet(racines, garde, a, &savoir_re4(), &serde_json::from_value(plan.clone()).unwrap(), &dm, &mut suivi, &|_, _, _| {});
        (r, suivi)
    }

    #[test]
    fn chaque_code_de_retour_est_note_la_ou_le_refus_se_produit() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let fourni = || vec![OutilFourni { outil: outil.clone(), archive: Some(ar.clone()) }];
        let code_de = |p: Value, o: Vec<OutilFourni>| poser_d3(&racines, &garde, &a, &p, o, vec![]).1.code;
        // Le plan accepté n'est pas celui posé : plan_change.
        let mut p = plan_re4_v();
        p["revision_plan"] = "autre".into();
        assert_eq!(code_de(p, fourni()), Some("plan_change"));
        // L'archive du mod n'est pas celle du plan : sha_different.
        let mut p = plan_re4_v();
        p["archive_sha256"] = "0".repeat(64).into();
        assert_eq!(code_de(p, fourni()), Some("sha_different"));
        // L'archive de l'outil n'est pas celle du registre : sha_different.
        let mut faux = outil.clone();
        faux.fichier.sha256 = "1".repeat(64);
        assert_eq!(code_de(plan_re4_v(), vec![OutilFourni { outil: faux, archive: Some(ar.clone()) }]), Some("sha_different"));
        // Un prérequis pas encore posé : prerequis_refuse.
        let mut p = plan_re4_v();
        p["actions"].as_array_mut().unwrap().insert(0, serde_json::json!({"action": "installer_prerequis", "cle": "nexus:14", "mod_id": 14, "file_id": null}));
        assert_eq!(code_de(p, fourni()), Some("prerequis_refuse"));
        // Des fichiers que les règles ne couvrent pas : non_couvert.
        let mut p = plan_re4_v();
        p["actions"][2]["ignorer"] = serde_json::json!([]);
        p["fichiers_couverts"] = 5.into();
        assert_eq!(code_de(p, fourni()), Some("non_couvert"));
        // Un fichier protégé par le savoir : ne_jamais_ecraser.
        let mut p = plan_re4_v();
        p["actions"][2]["regles"] = serde_json::json!([{"depuis": "Skip Intro Movies for RE4R/natives/STM/_Chainsaw/Movie/Intro.bk2", "vers_racine": "jeu", "vers": "re4.exe"}, {"depuis": "Skip Intro Movies for RE4R/natives/", "vers_racine": "jeu", "vers": "natives/"}]);
        assert_eq!(code_de(p, fourni()), Some("ne_jamais_ecraser"));
        // Le fichier de réglages en lecture seule : lecture_seule.
        std::fs::write(jeu.join("re2_fw_config.txt"), b"A=1\r\n").unwrap();
        let mut pr = std::fs::metadata(jeu.join("re2_fw_config.txt")).unwrap().permissions();
        pr.set_readonly(true);
        std::fs::set_permissions(jeu.join("re2_fw_config.txt"), pr.clone()).unwrap();
        assert_eq!(code_de(plan_re4_v(), fourni()), Some("lecture_seule"));
        #[allow(clippy::permissions_set_readonly_false)]
        pr.set_readonly(false);
        std::fs::set_permissions(jeu.join("re2_fw_config.txt"), pr).unwrap();
        // Un autre chargeur déjà là : chargeur_en_conflit (testé à part) ; un jeu ouvert : jeu_occupe.
        let (_, c) = avec_code(|| jeu_libre_pour_une_pose(d.path(), true));
        assert_eq!(c, Some("jeu_occupe"));
        // Rien n'a été posé par ces refus.
        assert!(installes_dans(&garde).is_empty() && !jeu.join("dinput8.dll").exists());
    }

    #[test]
    fn un_outil_ne_remplace_jamais_un_fichier_deja_dans_le_jeu() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        // Un fichier de l'outil déjà là (pas une DLL proxy : un fichier quelconque) : refus, jamais remplacé.
        let (mut outil, ar) = reframework(d.path(), b"DLL");
        outil.dll_proxy = vec![];
        std::fs::write(jeu.join("dinput8.dll"), b"autre chose").unwrap();
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let (r, suivi) = poser_d3(&racines, &garde, &a, &plan_re4_v(), vec![OutilFourni { outil, archive: Some(ar) }], vec![]);
        assert_eq!(r.unwrap_err().to_string(), OUTIL_REMPLACERAIT);
        assert_eq!(suivi.code, Some("ne_jamais_ecraser"));
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"autre chose");
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn la_meme_cle_reglee_autrement_par_un_autre_mod_est_refusee() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        poser_d3(&racines, &garde, &a, &plan_re4_v(), vec![OutilFourni { outil: outil.clone(), archive: Some(ar) }], vec![]).0.unwrap();
        let mut p = plan_re4_v();
        p["file_id"] = 17792.into();
        p["actions"][1]["valeur"] = "false".into();
        p["actions"][2]["regles"][0]["vers"] = "natives2/".into();
        let mut suivi = SuiviPose::default();
        let dm = DemandeNexus { file_id: 17792, ..demande_re4(&a, vec![OutilFourni { outil, archive: None }]) };
        let e = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_re4(), &serde_json::from_value(p).unwrap(), &dm, &mut suivi, &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("autrement"), "{e}");
        assert_eq!(suivi.code, Some("activation_refusee"));
        assert_eq!(std::fs::read(jeu.join("re2_fw_config.txt")).unwrap(), b"LooseFileLoader_Enabled=true\r\n");
    }

    #[test]
    fn plus_de_deux_gestes_a_la_main_sont_refuses() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut p = plan_re4_v();
        p["a_la_main"] = serde_json::json!([{"geste_court": "Un."}, {"geste_court": "Deux."}, {"geste_court": "Trois."}]);
        assert!(poser_d3(&racines, &garde, &a, &p, vec![OutilFourni { outil, archive: Some(ar) }], vec![]).0.unwrap_err().to_string().contains("trop de gestes"));
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn le_retrait_des_reglages_est_verifie_a_blanc_avant_de_toucher_a_quoi_que_ce_soit() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        poser_d3(&racines, &garde, &a, &plan_re4_v(), vec![OutilFourni { outil, archive: Some(ar) }], vec![]).0.unwrap();
        let cle = cle_nexus("residentevil42023", 3169, 17791);
        let f = jeu.join("re2_fw_config.txt");
        // Partagé par un lien dur : refusé AVANT de rien retirer (les fichiers du mod restent).
        let lien = d.path().join("lien.txt");
        std::fs::hard_link(&f, &lien).unwrap();
        let (e, c) = avec_code(|| desinstaller_racines(&racines, &garde, &cle, false));
        assert!(e.is_err());
        assert_eq!(c, Some("lecture_seule"));
        assert!(jeu.join("natives/STM/_Chainsaw/Movie/Intro.bk2").exists(), "rien n'a été retiré");
        std::fs::remove_file(&lien).unwrap();
        // En lecture seule : de même.
        let mut pr = std::fs::metadata(&f).unwrap().permissions();
        pr.set_readonly(true);
        std::fs::set_permissions(&f, pr.clone()).unwrap();
        assert!(desinstaller_racines(&racines, &garde, &cle, false).is_err());
        assert!(jeu.join("natives/STM/_Chainsaw/Movie/Intro.bk2").exists());
        #[allow(clippy::permissions_set_readonly_false)]
        pr.set_readonly(false);
        std::fs::set_permissions(&f, pr).unwrap();
        // Libre : retiré ; le fichier créé par Frogtend et devenu vide est COPIÉ avant d'être retiré.
        desinstaller_racines(&racines, &garde, &cle, false).unwrap();
        assert!(!f.exists());
        assert_eq!(std::fs::read(garde.join(&cle).join("ini").join("supprime-0")).unwrap(), b"LooseFileLoader_Enabled=true\r\n");
    }

    #[test]
    fn la_copie_d_avant_des_reglages_reste_quand_un_reglage_n_a_pas_pu_etre_remis() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        std::fs::write(jeu.join("re2_fw_config.txt"), b"A=1\r\n").unwrap();
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        poser_d3(&racines, &garde, &a, &plan_re4_v(), vec![OutilFourni { outil, archive: Some(ar) }], vec![]).0.unwrap();
        std::fs::write(jeu.join("re2_fw_config.txt"), b"A=1\r\nLooseFileLoader_Enabled=false\r\n").unwrap();
        let cle = cle_nexus("residentevil42023", 3169, 17791);
        assert_eq!(desinstaller_racines(&racines, &garde, &cle, false).unwrap().ini_laissees, 1);
        assert_eq!(std::fs::read(garde.join(&cle).join("ini").join("avant-0")).unwrap(), b"A=1\r\n");
    }

    #[test]
    fn la_mise_a_jour_garde_l_ancien_outil_sur_le_disque_et_une_garde_abandonnee_est_remise() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL v1");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        poser_d3(&racines, &garde, &a, &plan_re4_v(), vec![OutilFourni { outil, archive: Some(ar) }], vec![]).0.unwrap();
        desinstaller_racines(&racines, &garde, &cle_nexus("residentevil42023", 3169, 17791), false).unwrap();
        let m = outil_pose(&garde, "reframework").unwrap();
        // Une coupure juste après le retrait de l'ancienne version : sa garde est sur le disque.
        let ancien = retirer_pour_mise_a_jour(&racines, &garde, &m).unwrap();
        assert!(ancien.dossier.join("manifeste.json").is_file());
        assert_eq!(std::fs::read(ancien.dossier.join("fichiers/dinput8.dll")).unwrap(), b"DLL v1");
        assert!(!jeu.join("dinput8.dll").exists() && outil_pose(&garde, "reframework").is_none());
        // Au démarrage (ouverture des mods, pose, retrait) : remise.
        assert!(reprendre_mises_a_jour_abandonnees(&racines, &garde).is_empty());
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"DLL v1");
        assert_eq!(outil_pose(&garde, "reframework").unwrap().outil.unwrap().revision, "5c8f3cc7a805");
        assert!(!ancien.dossier.exists());
        // Une garde dont l'ancien fichier a été remplacé entre-temps : rien n'est écrasé, l'échec est rendu.
        let m = outil_pose(&garde, "reframework").unwrap();
        let ancien = retirer_pour_mise_a_jour(&racines, &garde, &m).unwrap();
        std::fs::write(jeu.join("dinput8.dll"), b"un autre").unwrap();
        assert_eq!(reprendre_mises_a_jour_abandonnees(&racines, &garde).len(), 1);
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"un autre");
        assert!(ancien.dossier.exists(), "la garde reste");
    }

    #[test]
    fn un_manifeste_illisible_qui_exige_l_outil_l_empeche_de_partir() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let (outil, ar) = reframework(d.path(), b"DLL");
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        poser_d3(&racines, &garde, &a, &plan_re4_v(), vec![OutilFourni { outil, archive: Some(ar) }], vec![]).0.unwrap();
        let cle_mod = cle_nexus("residentevil42023", 3169, 17791);
        // Le manifeste du mod abîmé (illisible pour Frogtend) mais qui exige encore l'outil.
        let f = garde.join(format!("{cle_mod}.json"));
        let t = std::fs::read_to_string(&f).unwrap();
        std::fs::write(&f, format!("{t} abîmé")).unwrap();
        assert!(mods_qui_exigent(&garde, "reframework").is_empty());
        assert!(exige_par_un_illisible(&garde, "reframework"));
        let e = desinstaller_racines(&racines, &garde, &crate::mods_outils::cle_manifeste_outil("reframework"), false).unwrap_err();
        assert_eq!(e.to_string(), OUTIL_UTILISE);
    }
}
