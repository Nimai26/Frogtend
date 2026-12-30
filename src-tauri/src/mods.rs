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
    // COM et LPT suivis d'UN chiffre, y compris les chiffres en exposant ¹ ² ³ (réservés eux aussi par Windows).
    let numero = |reste: &str| {
        let mut c = reste.chars();
        matches!((c.next(), c.next()), (Some(d), None) if d.is_ascii_digit() || matches!(d, '¹' | '²' | '³'))
    };
    reserves.contains(&base.as_str())
        || base.strip_prefix("COM").or_else(|| base.strip_prefix("LPT")).is_some_and(numero)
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

/// M3b (contrat 1.63 lot 2) : le dossier d'un OUTIL installé par Frogtend (Fluffy), résolu par Frogtend : seulement la
/// base d'une racine nommée du savoir (`{base: "outil", outil: "<clé>", chemin}`), et seulement pour `deposer_archive`.
pub const RACINE_OUTIL: &str = "outil";

/// M3b : une clé d'outil utilisable comme nom de dossier (`<dossier des outils>\<clé>`) : lettres minuscules, chiffres et
/// `_` seulement (jamais `trainer:<id>`, jamais un nom réservé de Windows).
pub fn cle_outil_dossier_sure(c: &str) -> bool {
    (1..=40).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') && !nom_reserve(c)
}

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
pub(crate) fn profondeur_sure(racine: &str, c: &str) -> bool {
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
    /// Un jeu Epic : sa version (`AppVersionString` de son manifeste Epic) quand le mod a été posé. Une autre version
    /// ensuite = Epic a mis le jeu à jour, et le mod a pu être défait (comme `steam_buildid`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_epic: Option<String>,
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
    /// Contrat 1.79 partie D : un mod LOCAL gardé par Firehouse (16 hexadécimaux) ; alors `mod_id` et `file_id` sont
    /// absents (un mod local n'en a jamais).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_local: Option<String>,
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
    /// M3b : un OUTIL de portée `pc` — le dossier où il a été installé (`<dossier des outils>\<clé>`, chemin absolu
    /// RÉSOLU à la pose) ; revérifié au retrait (le dossier des outils déplacé depuis : refus, rien n'est retiré).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dossier_outil: Option<String>,
    /// M3b : un mod DÉPOSÉ chez un outil (`deposer_archive`, Fluffy) : son archive intacte, et où elle est.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_deposee: Option<ArchiveDeposee>,
    /// M4a (contrat 1.64, packs) : les choix FOMOD faits à la pose (ids de Firehouse), pour « Garder ma sélection comme
    /// pack ». Absent : pas d'installateur à choix, ou mod posé avant la 0.248.0 (ses choix ne sont pas connus).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choix: Option<Vec<String>>,
    /// La fiche française du mod de Nexus (contrat 1.62, `GET /nexus/{jeu}/mod/{id}/fiche`) telle que Firehouse la
    /// servait à la pose, en court : « Ce qu'il fait », « Ce que ça change en jouant » (montrée dans « Mes mods »).
    /// Absente : mod posé avant la 0.253.0, fiche pas encore écrite, ou fiche qui n'est pas pour TOUS les publics
    /// (l'interface la relit alors chez Firehouse pour le profil ouvert, sans jamais réécrire ce manifeste). Le manifeste
    /// est commun à tous les profils du PC : seule une fiche de public `tous` y est notée (jamais celle d'un mod réservé,
    /// reçue avec le jeton d'un admin).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiche_fr: Option<FicheCourte>,
    /// Lot 1.77 : les valeurs écrites par `xml_valeur` (texte d'avant ou « absent », valeur posée) ; retirées une à une,
    /// jamais en remettant le fichier entier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub xml: Vec<crate::mods_xml::XmlPosee>,
    /// Lot 1.77 : les fichiers RÉÉCRITS par la construction d'un outil (BodySlide) pour ce mod : l'original est copié dans
    /// le travail du mod, remis au retrait seulement si le fichier vaut encore `sha_apres`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reecrits: Vec<crate::mods_construction::Reecrit>,
    /// Lot 1.77 : une construction en cours (la clé de l'outil), notée AVANT le lancement et retirée à la fin ; trouvée
    /// après une coupure : tout ce que l'outil a fait est défait depuis les copies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub construction_en_cours: Option<String>,
    /// Lot 1.77 (B1) : la défaite d'une construction est restée INCOMPLÈTE (des fichiers n'ont pas pu être remis) : son
    /// état est gardé (`construction/etat-laisse.json`, avec ses copies) et le retrait est refusé.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub construction_laissee: bool,
    /// Lot 1.77 (I4) : un OUTIL — ses fichiers qu'il réécrit lui-même à chaque lancement (journal, `ecrit_aussi` ;
    /// relatifs au jeu) : leur empreinte n'est jamais prise pour un changement de la personne.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fichiers_libres: Vec<String>,
}

/// Lot 1.77 (B1) : un mod dont la construction n'a pas pu être entièrement défaite.
pub const CONSTRUCTION_LAISSEE: &str = "Des fichiers construits par l'outil pour ce mod n'ont pas pu être remis comme avant : Frogtend ne retire pas ce mod (leurs copies sont gardées). Ferme ce qui les utilise, puis réessaie plus tard.";

/// Le plafond de chaque texte de [`FicheCourte`] (en caractères) : une fiche de Firehouse tient bien en dessous.
pub const PLAFOND_FICHE_COURTE: usize = 1500;

/// La fiche française d'un mod posé, en court (gardée dans son manifeste) : du texte simple seulement, jamais de HTML,
/// chaque texte plafonné à [`PLAFOND_FICHE_COURTE`] caractères. Les mêmes noms que la fiche de Firehouse : l'interface
/// la montre comme dans « Tous les mods ».
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FicheCourte {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ce_que_ca_change: Option<String>,
    /// Le public de la fiche servie par Firehouse (toujours `tous` ici : une autre fiche n'est jamais notée).
    /// L'interface ne montre d'office qu'une fiche notée `tous`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public: Option<String>,
}

/// Un texte de fiche rendu sûr à garder : balises retirées (un `<` suivi d'une lettre, de `/` ou de `!`, jusqu'au `>` ;
/// « FPS < 30 » reste), caractères de contrôle remplacés, espaces resserrés DANS chaque ligne (les sauts de ligne
/// restent, jamais plus d'une ligne vide de suite), coupé à `plafond` caractères (« … » s'il est coupé) ; vide → `None`.
/// La même règle que `texteDeFiche` côté interface (`modsPc.ts`).
pub fn texte_de_fiche(t: &str, plafond: usize) -> Option<String> {
    let mut sans = String::with_capacity(t.len());
    let mut dans_balise = false;
    let mut cs = t.chars().peekable();
    while let Some(c) = cs.next() {
        match c {
            '>' if dans_balise => {
                dans_balise = false;
                sans.push(' ');
            }
            _ if dans_balise => {}
            '<' if cs.peek().is_some_and(|n| n.is_ascii_alphabetic() || *n == '/' || *n == '!') => dans_balise = true,
            '\n' => sans.push('\n'),
            c if c.is_control() => sans.push(' '),
            c => sans.push(c),
        }
    }
    let mut lignes: Vec<String> = Vec::new();
    for l in sans.split('\n') {
        let l = l.split_whitespace().collect::<Vec<_>>().join(" ");
        if !l.is_empty() || lignes.last().is_some_and(|d| !d.is_empty()) {
            lignes.push(l);
        }
    }
    while lignes.last().is_some_and(|d| d.is_empty()) {
        lignes.pop();
    }
    let net = lignes.join("\n");
    if net.is_empty() {
        return None;
    }
    if net.chars().count() <= plafond {
        return Some(net);
    }
    let coupe: String = net.chars().take(plafond.saturating_sub(1)).collect();
    Some(format!("{}…", coupe.trim_end()))
}

impl FicheCourte {
    /// La fiche servie par Firehouse, en court, à noter au manifeste (`None` : rien à noter — fiche pas encore écrite,
    /// ou public autre que `tous`, public absent compris : le manifeste est lu par tous les profils du PC).
    pub fn de(f: &crate::nexus_relais::FicheNexus) -> Option<FicheCourte> {
        if f.public.as_deref() != Some("tous") {
            return None;
        }
        let t = |x: &Option<String>| x.as_deref().and_then(|x| texte_de_fiche(x, PLAFOND_FICHE_COURTE));
        let c = FicheCourte { description: t(&f.description), ce_que_ca_change: t(&f.ce_que_ca_change), public: Some("tous".into()) };
        (c.description.is_some() || c.ce_que_ca_change.is_some()).then_some(c)
    }
}

/// M3b (contrat 1.63 lot 2) : l'archive d'un mod déposée INTACTE chez un outil (Fluffy). Frogtend ne retire QUE ce
/// fichier, seulement s'il n'a pas changé, après le oui de la personne (« As-tu désactivé « X » dans Fluffy ? »).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArchiveDeposee {
    /// La clé de l'outil (`fluffy`).
    pub outil: String,
    /// Le dossier de l'outil RÉSOLU à la pose (absolu) : revérifié au retrait.
    pub dossier_outil: String,
    /// Le chemin de la racine du savoir dans l'outil (`Games/RE4R`), où Fluffy tient son `installed.ini` (lu, jamais écrit).
    pub racine: String,
    /// Le chemin de l'archive déposée, relatif au dossier de l'outil (`Games/RE4R/Mods/<nom d'origine>`), séparateur `/`.
    pub chemin: String,
    /// Le nom d'origine de l'archive (le dernier composant de `chemin`).
    pub nom: String,
    /// L'empreinte de l'archive déposée (`archive_sha256` du plan, recalculée sur le fichier posé).
    pub sha256: String,
}

/// Le dossier de Frogtend pour les mods d'un jeu (dans le jeu : « pas de pieuvre »). Un jeu de BOUTIQUE garde le sien
/// dans les données de Frogtend (`installes_dans`, `installer_dans`, `desinstaller_dans` : le paramètre `garde`).
pub fn dossier_mods(jeu: &Path) -> PathBuf {
    jeu.join("Frogtend").join("mods")
}

/// Un chemin relatif sûr, tel quel (jamais normalisé en silence) : sans `..`, lecteur, nom réservé ; jamais dans le
/// dossier de Frogtend du jeu pour la racine `jeu`.
pub(crate) fn chemin_relatif_sur(racine: &str, c: &str) -> bool {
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
        && m.fichiers.iter().all(|p| pose_sure(&p.racine, &p.chemin) && (p.sorte == "ajoute" || p.sorte == "remplace" || crate::lua_kh::adoption_saine(m.outil.as_ref().map(|o| o.cle.as_str()), p)))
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
        // M3b : un outil de portée `pc` porte son dossier résolu (absolu) ; un dépôt, une archive de forme sûre.
        && m.dossier_outil.as_deref().is_none_or(|d| std::path::Path::new(d).is_absolute())
        && m.archive_deposee.as_ref().is_none_or(depot_sain)
        // Lot 1.77 : les valeurs XML (fichier sûr d'une base de pose, forme saine), les fichiers réécrits (copie sous
        // `construction/copies/<n>`), la construction en cours (une clé d'outil sûre).
        && m.xml.iter().all(|x| pose_sure(&x.racine, &x.chemin) && x.saine())
        && m.reecrits.iter().all(|r| {
            let hexa = |h: &str| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit());
            pose_sure(&r.racine, &r.chemin) && hexa(&r.sha_avant) && hexa(&r.sha_apres) && r.copie.strip_prefix("construction/copies/").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        && m.construction_en_cours.as_deref().is_none_or(crate::mods_outils::cle_outil_sure)
        && m.fichiers_libres.len() <= 64
        && m.fichiers_libres.iter().all(|f| chemin_relatif_sur(RACINE_JEU, f) && profondeur_sure(RACINE_JEU, f))
        && (m.fichiers_libres.is_empty() || m.outil.is_some())
}

/// M3b : un dépôt noté qu'on peut croire : clé d'outil sûre, dossier absolu, racine et chemin relatifs sûrs (le chemin sous
/// la racine), nom d'archive sûr (le dernier composant du chemin), empreinte lisible. Sinon le manifeste n'existe pas.
fn depot_sain(a: &ArchiveDeposee) -> bool {
    let sur = |c: &str| !c.is_empty() && crate::decompression::chemin_sur(c).as_deref() == Some(c) && !c.split('/').any(nom_reserve);
    cle_outil_dossier_sure(&a.outil)
        && std::path::Path::new(&a.dossier_outil).is_absolute()
        && sur(&a.racine)
        && sur(&a.chemin)
        && a.chemin.to_lowercase().starts_with(&format!("{}/", a.racine.to_lowercase()))
        && crate::nexus_relais::nom_archive_sur(&a.nom)
        && a.chemin.rsplit('/').next() == Some(a.nom.as_str())
        && a.sha256.len() == 64
        && a.sha256.bytes().all(|b| b.is_ascii_hexdigit())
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

pub(crate) fn ecrire_manifeste(garde: &Path, m: &Manifeste) -> Resultat<()> {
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
            // Lot 1.77 : les copies d'une construction et celles des réglages XML laissés.
            n.starts_with("remplaces") || n.starts_with("gardes") || n == "activation" || n == "construction" || n == "xml"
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

/// M3a : la même clé (même fichier, même section — M3c —, même clé) qu'une autre déjà notée ?
fn meme_cle(a: &crate::mods_outils::IniPosee, racine: &str, chemin: &str, section: Option<&str>, cle: &str) -> bool {
    a.racine == racine && a.chemin.eq_ignore_ascii_case(chemin) && crate::mods_outils::meme_section(a.section.as_deref(), section) && a.cle == cle
}

/// M3a : la clé `p` du manifeste `cle_mod` est-elle AUSSI exigée par un autre mod posé (elle part avec le dernier) ?
fn cle_ini_partagee(garde: &Path, cle_mod: &str, p: &crate::mods_outils::IniPosee) -> bool {
    installes_dans(garde).iter().any(|m| m.cle != cle_mod && m.ini.iter().any(|x| meme_cle(x, &p.racine, &p.chemin, p.section.as_deref(), &p.cle)))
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
    // ZR2 (contrat 1.76) : les clés tenues par les RÉGLAGES CONSEILLÉS posés dans ce jeu (aucune avant ZR2 : rien ne
    // change pour une pose d'avant). Clé comparée sans la casse, comme le moteur des réglages conseillés.
    // Le fichier des réglages posés ABÎMÉ : on ne sait plus quelles clés sont tenues ; un mod qui écrit dans un fichier
    // de réglages est refusé (rien n'est écrasé sans le savoir).
    let reglages = match crate::reglages_conseilles::cles_tenues(garde) {
        Ok(r) => r,
        Err(()) if !ini.is_empty() => {
            return Err(code(
                "activation_refusee",
                Erreur::Refus("Le fichier des réglages conseillés appliqués à ce jeu est abîmé : mets-le de côté (⚙ Gérer ▸ 🔧 Réglages conseillés) pour poser ce mod. Rien n'est installé.".into()),
            ));
        }
        Err(()) => Vec::new(),
    };
    let mut courants: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for i in ini {
        if deja.iter().flat_map(|m| m.ini.iter()).any(|x| meme_cle(x, &i.racine, &i.chemin, i.ic.section.as_deref(), &i.ic.cle) && x.valeur_posee != i.ic.valeur) {
            return Err(code(
                "activation_refusee",
                Erreur::Refus("Un autre mod de ce jeu a déjà réglé l'outil autrement : les deux ne peuvent pas aller ensemble. Rien n'est installé.".into()),
            ));
        }
        if reglages.iter().any(|(b, c, s, k, v)| crate::reglages_conseilles::meme_cle(b, c, s.as_deref(), k, &i.racine, &i.chemin, i.ic.section.as_deref(), &i.ic.cle) && *v != i.ic.valeur) {
            return Err(code(
                "activation_refusee",
                Erreur::Refus("Un réglage conseillé posé par Frogtend règle déjà autrement ce fichier du jeu : remets-le comme avant (⚙ Gérer ▸ 🔧 Réglages conseillés) pour poser ce mod. Rien n'est installé.".into()),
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
    installer_dans(jeu, &dossier_mods(jeu), None, None, archive, f, mod_nom, sha256_archive, sous, sans_racine, quand, progres)
}

/// `installer_avec`, en gardant manifeste, travail et originaux dans `garde` (un jeu de boutique : hors de son dossier
/// chez la boutique) ; `steam_buildid` : la version du jeu Steam à cet instant ; `version_epic` : celle d'un jeu Epic.
#[allow(clippy::too_many_arguments)]
pub fn installer_dans(
    jeu: &Path,
    garde: &Path,
    steam_buildid: Option<String>,
    version_epic: Option<String>,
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
        version_epic,
        ..Default::default()
    };
    poser(&Racines::seulement_jeu(jeu), garde, archive, cibles, m, None, &[], &[], progres)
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
    ini_herite: &[crate::mods_outils::IniPosee],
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
        let heritee = deja_poses
            .iter()
            .flat_map(|x| x.ini.iter())
            .find(|x| meme_cle(x, &i.racine, &i.chemin, i.ic.section.as_deref(), &i.ic.cle))
            .map(|x| (x.valeur_avant.clone(), x.cree, x.section_ajoutee));
        let cree = calc.cree || heritee.as_ref().is_some_and(|(_, c, _)| *c) || ini_posees.iter().any(|p| p.cree && p.racine == i.racine && p.chemin.eq_ignore_ascii_case(&i.chemin));
        // M3c : la section ajoutée par cette pose (ou héritée de la même clé) : toutes ses clés de cette pose le notent.
        let section_ajoutee = i.ic.section.is_some()
            && (calc.section_ajoutee
                || heritee.as_ref().is_some_and(|(_, _, s)| *s)
                || ini_posees.iter().any(|p| {
                    p.section_ajoutee && p.racine == i.racine && p.chemin.eq_ignore_ascii_case(&i.chemin) && crate::mods_outils::meme_section(p.section.as_deref(), i.ic.section.as_deref())
                }));
        let mut heritee = heritee.map(|(v, _, _)| v);
        let (mut cree, mut section_ajoutee) = (cree, section_ajoutee);
        // M3c : la mise à jour d'un outil reprend les notes de SA version d'avant (même clé, même section) : la valeur
        // d'avant d'origine, « fichier créé », « section ajoutée ». Une valeur que la personne a changée depuis (ni la
        // valeur d'avant, ni celle posée) est GARDÉE : la clé n'est pas réécrite.
        if let Some(h) = ini_herite.iter().find(|x| meme_cle(x, &i.racine, &i.chemin, i.ic.section.as_deref(), &i.ic.cle)) {
            if calc.valeur_avant.is_some() && calc.valeur_avant != h.valeur_avant && calc.valeur_avant.as_deref() != Some(h.valeur_posee.as_str()) {
                continue;
            }
            heritee = heritee.or(Some(h.valeur_avant.clone()));
            cree |= h.cree;
            section_ajoutee |= h.section_ajoutee;
        }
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
            section: i.ic.section.clone(),
            section_ajoutee,
            bom: i.ic.bom,
            creer_si_absent: Some(i.ic.creer_si_absent),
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
    /// M3b : un mod déposé chez un outil — son archive avait changé depuis le dépôt : gardée telle quelle.
    #[serde(default)]
    pub archive_changee: bool,
    /// M3b : un mod déposé chez un outil — son archive n'y était déjà plus.
    #[serde(default)]
    pub archive_absente: bool,
    /// Lot 1.77 : des fichiers réécrits par l'outil (BodySlide) qui ont changé depuis : laissés tels quels, « à
    /// reconstruire » (leur original reste à l'abri dans le travail du mod).
    #[serde(default)]
    pub a_reconstruire: usize,
    /// Lot 1.77 : des valeurs XML écrites par Frogtend qui n'ont pas pu être remises (changées ou disparues).
    #[serde(default)]
    pub xml_laissees: usize,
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

/// M3c (contrat 1.63 lot 3b, § H) : le retrait d'un outil est refusé tant qu'un AUTRE outil posé le requiert — nommé
/// (un paquet d'effets ReShade : « les effets d'image d'un preset », jamais son nom anglais).
pub fn outil_requis(par: &[Manifeste]) -> String {
    let mut noms: Vec<String> = Vec::new();
    for m in par {
        let n = m.outil.as_ref().map(nom_affiche_outil).unwrap_or_default();
        if !n.is_empty() && !noms.contains(&n) {
            noms.push(n);
        }
    }
    let liste = noms.iter().map(|n| format!("« {n} »")).collect::<Vec<_>>().join(", ");
    let (a, le) = if par.len() > 1 { (format!("{} autres outils de ce jeu", par.len()), "les") } else { ("un autre outil de ce jeu".to_string(), "le") };
    format!("Cet outil sert encore à {a} ({liste}) : retire-{le} d'abord. Rien n'est retiré.")
}

/// M3c : le nom d'un outil posé tel qu'on le dit : son nom servi par Firehouse ; un paquet d'effets ReShade
/// (`reshade_fx_…`, nom anglais du dépôt) : « effets d'image d'un preset ».
pub fn nom_affiche_outil(o: &crate::mods_outils::OutilPose) -> String {
    if o.cle.starts_with("reshade_fx_") {
        return "effets d'image d'un preset".into();
    }
    o.nom.trim().to_string()
}

/// M3c : un AUTRE outil posé dont le manifeste est illisible semble requérir celui-ci : il n'est pas retiré.
pub const OUTIL_REQUIS_ILLISIBLE: &str =
    "Un autre outil posé dans ce jeu semble en avoir encore besoin (sa trace chez Frogtend est illisible) : rien n'est retiré.";

/// M3c : les outils posés (manifestes de `garde`) qui requièrent l'outil `cle_outil` (`requiert` noté à leur pose).
pub fn outils_qui_exigent(garde: &Path, cle_outil: &str) -> Vec<Manifeste> {
    installes_dans(garde).into_iter().filter(|m| m.outil.as_ref().is_some_and(|o| o.cle != cle_outil && o.requiert.iter().any(|c| c == cle_outil))).collect()
}

/// Les mods posés (manifestes de `garde`) qui exigent l'outil `cle_outil`.
pub fn mods_qui_exigent(garde: &Path, cle_outil: &str) -> Vec<Manifeste> {
    // Contrat 1.79 C : LuaBackend est PARTAGÉ par la collection — un script qui exige l'un des deux retient chacun.
    installes_dans(garde).into_iter().filter(|m| m.outil.is_none() && m.outils_requis.iter().any(|c| c == cle_outil || crate::lua_kh::meme_chargeur(c, cle_outil))).collect()
}

/// M3a (prudence) : un manifeste que Frogtend ne peut pas croire (illisible ou douteux, donc ignoré ailleurs) mais qui
/// semble exiger cet outil compte comme « exige » : l'outil n'est pas retiré.
pub fn exige_par_un_illisible(garde: &Path, cle_outil: &str) -> bool {
    let Ok(l) = std::fs::read_dir(garde) else { return false };
    let lisibles: Vec<String> = installes_dans(garde).into_iter().map(|m| format!("{}.json", m.cle)).collect();
    let cles: Vec<String> = if crate::lua_kh::est_luabackend(cle_outil) { crate::lua_kh::CLES_LUABACKEND.iter().map(|c| format!("\"{c}\"")).collect() } else { vec![format!("\"{cle_outil}\"")] };
    l.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json") && !lisibles.contains(&e.file_name().to_string_lossy().to_string()))
        .filter(|e| e.metadata().is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .any(|t| t.contains("outils_requis") && cles.iter().any(|c| t.contains(c)))
}

/// M3c (prudence) : un manifeste illisible d'OUTIL (`requiert`) qui semble requérir celui-ci.
pub fn requis_par_un_illisible(garde: &Path, cle_outil: &str) -> bool {
    let Ok(l) = std::fs::read_dir(garde) else { return false };
    let lisibles: Vec<String> = installes_dans(garde).into_iter().map(|m| format!("{}.json", m.cle)).collect();
    let cle = format!("\"{cle_outil}\"");
    l.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json") && !lisibles.contains(&e.file_name().to_string_lossy().to_string()))
        .filter(|e| e.metadata().is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .any(|t| t.contains("\"requiert\"") && t.contains(&cle))
}

/// `desinstaller_racines` ; `outil_quand_meme` (M3a : défaire une pose d'outil de cette opération, ou le remplacer par sa
/// mise à jour acceptée) : le retrait d'un outil exigé par un mod passe.
fn desinstaller_racines_avec(racines: &Racines, garde: &Path, cle: &str, apres_maj: bool, outil_quand_meme: bool) -> Resultat<Retrait> {
    let introuvable = || Erreur::Introuvable("Ce mod n'est pas installé dans ce jeu.".into());
    let mut m = installes_dans(garde).into_iter().find(|m| m.cle == cle).ok_or_else(introuvable)?;
    // Lot 1.77 : une construction interrompue de ce mod est défaite d'abord (depuis ses copies) ; illisible : rien n'est
    // retiré (on ne sait pas ce que l'outil a fait).
    if m.construction_en_cours.is_some() {
        let Some(etat) = crate::mods_construction::lire_etat(&garde.join(&m.cle)) else {
            return Err(Erreur::Refus("Une construction de l'outil a été interrompue pour ce mod, et Frogtend ne sait plus ce qu'elle a fait : rien n'est retiré.".into()));
        };
        let mut fin = FinConstruction::default();
        defaire_construction(racines, garde, &m.cle, &etat, &[], &mut fin);
        m = installes_dans(garde).into_iter().find(|m| m.cle == cle).ok_or_else(introuvable)?;
        if m.construction_en_cours.is_some() {
            return Err(Erreur::Disque("La construction interrompue de ce mod n'a pas pu être défaite : rien n'est retiré.".into()));
        }
    }
    // Lot 1.77 (B1) : une défaite restée incomplète — des fichiers construits n'ont pas pu être remis : jamais retiré
    // (le lien entre les copies et les fichiers est gardé).
    if m.construction_laissee {
        // N1 : un nouvel essai de la défaite d'abord (les fichiers ont pu être libérés depuis) ; toujours incomplète :
        // refus, copies gardées.
        let mut echecs = Vec::new();
        if !reessayer_construction_laissee(racines, garde, &m, &mut echecs) {
            return Err(Erreur::Refus(CONSTRUCTION_LAISSEE.into()));
        }
        m = installes_dans(garde).into_iter().find(|m| m.cle == cle).ok_or_else(introuvable)?;
    }
    // Lot 1.77 (règle de pile) : un fichier de ce mod que la construction d'un AUTRE mod a réécrit (et qui vaut encore ce
    // qu'elle a écrit), ou un fichier réécrit par ce mod qu'un AUTRE mod a reconstruit par-dessus : cet autre mod part
    // d'abord.
    for o in installes_dans(garde).into_iter().filter(|o| o.cle != m.cle) {
        for r in &o.reecrits {
            let a_nous = m.fichiers.iter().any(|p| p.racine == r.racine && p.chemin.eq_ignore_ascii_case(&r.chemin));
            let par_dessus = m.reecrits.iter().any(|q| q.racine == r.racine && q.chemin.eq_ignore_ascii_case(&r.chemin) && r.sha_avant == q.sha_apres);
            if a_nous || par_dessus {
                let f = racines.base_sure(&r.racine)?.join(&r.chemin);
                if f.is_file() && crate::sauvegarde::empreinte(&f).is_ok_and(|s| s == r.sha_apres) {
                    return Err(Erreur::Refus(format!("« {} » a reconstruit des fichiers de ce mod : retire-le d'abord. Rien n'est retiré.", o.mod_nom.trim())));
                }
            }
        }
    }
    // Lot 1.77 (I4) : un OUTIL — ses fichiers qu'il réécrit lui-même (journal, `ecrit_aussi`) ou qu'un mod a réglés
    // (`xml_valeur`) ne sont jamais pris pour des fichiers changés par la personne.
    if m.outil.is_some() {
        m = actualiser_fichiers_libres(racines, garde, &m)?;
    }
    // M3b : un mod DÉPOSÉ chez un outil (Fluffy) ne se retire que par `desinstaller_depot` (après le oui de la personne),
    // jamais par ce chemin (il oublierait l'archive déposée).
    if m.archive_deposee.is_some() {
        return Err(Erreur::Refus("Ce mod a été confié à un gestionnaire de mods : il se retire depuis la page des mods, après l’avoir désactivé dans ce gestionnaire. Rien n'est retiré.".into()));
    }
    // M3a : un outil exigé par un mod posé ne part pas (le mod ne marcherait plus).
    if let Some(o) = &m.outil {
        if !outil_quand_meme && (!mods_qui_exigent(garde, &o.cle).is_empty() || exige_par_un_illisible(garde, &o.cle)) {
            return Err(Erreur::Refus(OUTIL_UTILISE.into()));
        }
        // M3c : un outil requis par un autre outil posé (les effets standards par un paquet d'effets) ne part pas.
        let requerants = outils_qui_exigent(garde, &o.cle);
        if !outil_quand_meme && !requerants.is_empty() {
            return Err(Erreur::Refus(outil_requis(&requerants)));
        }
        if !outil_quand_meme && requis_par_un_illisible(garde, &o.cle) {
            return Err(Erreur::Refus(OUTIL_REQUIS_ILLISIBLE.into()));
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
    // 2. Les chemins : aucun lien ni jonction sous les racines (le fichier d'activation compris). Un fichier ADOPTÉ
    // (jamais touché) n'est pas regardé.
    for p in m.fichiers.iter().filter(|p| p.sorte != crate::lua_kh::SORTE_ADOPTE) {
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
    // Lot 1.77 (tout ou rien) : les réécrits et les valeurs XML calculés À BLANC ici, appliqués plus bas.
    let travail_m = garde.join(&m.cle);
    let mut reecrits_a_remettre: Vec<(PathBuf, PathBuf, crate::mods_construction::Reecrit)> = Vec::new();
    let mut a_reconstruire = 0usize;
    let mut laissees_note: Vec<crate::mods_construction::Reecrit> = Vec::new();
    for r in &m.reecrits {
        let b = racines.base_sure(&r.racine)?;
        let f = b.join(&r.chemin);
        if crate::garde::lien_entre(b, &f) || crate::garde::est_un_lien(&f) {
            return Err(Erreur::Refus("Un dossier du jeu passe par un lien : Frogtend n'y touche pas.".into()));
        }
        let copie = travail_m.join(&r.copie);
        let actuel = if f.is_file() { Some(crate::sauvegarde::empreinte(&f)?) } else { None };
        match actuel {
            Some(a) if a == r.sha_avant => {}
            Some(a) if a == r.sha_apres => {
                if crate::sauvegarde::empreinte(&copie).ok().as_deref() != Some(r.sha_avant.as_str()) {
                    return Err(Erreur::Disque(format!("L'original de {} n'est plus à l'abri : rien n'est retiré.", r.chemin)));
                }
                if std::fs::metadata(&f).is_ok_and(|x| x.permissions().readonly()) {
                    return Err(code("lecture_seule", Erreur::Refus(format!("Un fichier de ce mod est en lecture seule ({}) : rien n'est retiré. Retire la lecture seule, puis réessaie.", r.chemin))));
                }
                reecrits_a_remettre.push((copie, f, r.clone()));
            }
            _ => {
                a_reconstruire += 1;
                laissees_note.push(r.clone());
            }
        }
    }
    let (xml_a_ecrire, xml_laissees) = preparer_retrait_xml(racines, garde, &m)?;
    // M2c (tout ou rien) : un fichier posé en lecture seule ne pourrait être ni retiré ni remplacé par son original : le
    // retrait est refusé ICI, avant de toucher à l'activation. Un fichier ADOPTÉ (jamais retiré) n'est pas regardé.
    for p in m.fichiers.iter().filter(|p| p.sorte != crate::lua_kh::SORTE_ADOPTE) {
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
        // Contrat 1.79 C : un fichier ADOPTÉ n'est jamais lu ni retiré par Frogtend.
        if p.sorte == crate::lua_kh::SORTE_ADOPTE {
            empreintes.push(None);
            continue;
        }
        let dest = racines.base_sure(&p.racine)?.join(&p.chemin);
        let lisible = dest.is_file() && !std::fs::metadata(&dest).is_ok_and(|x| crate::nuage_steam::en_ligne_seulement(&x));
        // Lot 1.77 (I2) : un fichier du mod que sa construction a réécrit vaudra, une fois son original remis plus bas,
        // l'empreinte d'AVANT la construction (jamais celle lue maintenant).
        let remis_avant = reecrits_a_remettre.iter().find(|(_, _, r)| r.racine == p.racine && r.chemin.eq_ignore_ascii_case(&p.chemin)).map(|(_, _, r)| r.sha_avant.clone());
        let actuel = match remis_avant {
            Some(sha) => Some(sha),
            None if lisible => Some(crate::sauvegarde::empreinte(&dest)?),
            None => None,
        };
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
    // Lot 1.77 : les valeurs XML, puis les originaux des fichiers réécrits (AVANT les fichiers du mod : un fichier du mod
    // réécrit retrouve ainsi l'empreinte d'avant sa construction, déjà prise pour « actuelle » plus haut).
    for (f, o) in &xml_a_ecrire {
        match o {
            Some(o) => ecrire_a_la_place(f, o)?,
            None => std::fs::remove_file(f)?,
        }
    }
    for (copie, f, r) in &reecrits_a_remettre {
        poser_fichier(copie, f)?;
        if crate::sauvegarde::empreinte(f)? != r.sha_avant {
            return Err(Erreur::Disque(format!("L'original de {} n'a pas pu être remis : le retrait s'arrête.", r.chemin)));
        }
    }
    // I3 : les réécrits « à reconstruire » gardent leur note (chemin, copie, empreintes) à côté de leurs copies, AVANT que
    // le manifeste parte : jamais une copie orpheline.
    if !laissees_note.is_empty() {
        let dc = crate::mods_construction::dossier_construction(&travail_m);
        std::fs::create_dir_all(&dc)?;
        std::fs::write(dc.join("laissees.json"), serde_json::to_vec_pretty(&laissees_note).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    }
    // 4. Les fichiers. Les originaux remis (leur copie peut alors être effacée) ; tout autre original reste à l'abri.
    let mut remis: Vec<PathBuf> = Vec::new();
    let mut originaux_restants = false;
    for (p, deja_lue) in m.fichiers.iter().zip(empreintes) {
        // Contrat 1.79 C (F.6-3) : un fichier ADOPTÉ (déjà là avant Frogtend) n'est JAMAIS effacé.
        if p.sorte == crate::lua_kh::SORTE_ADOPTE {
            continue;
        }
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
    // Lot 1.77 : les copies d'avant des XML restent quand une valeur n'a pas pu être remise ; celles des réécrits
    // « à reconstruire » restent toujours.
    if xml_laissees == 0 {
        let _ = std::fs::remove_dir_all(travail.join("xml"));
    }
    if a_reconstruire == 0 {
        let _ = std::fs::remove_dir_all(crate::mods_construction::dossier_construction(&travail));
    }
    if !originaux_restants && gardes.is_empty() && !activation_laissee && !ini_garde && xml_laissees == 0 && a_reconstruire == 0 {
        let _ = std::fs::remove_dir_all(&travail);
    }
    // Contrat 1.79 C : les fichiers ADOPTÉS restés en place sont notés (un autre LuaBackend le dira clairement).
    if m.outil.as_ref().is_some_and(|o| crate::lua_kh::est_luabackend(&o.cle)) {
        crate::lua_kh::noter_adoptes_laisses(garde, &m.fichiers);
    }
    Ok(Retrait { gardes, gardes_racines, laisses_a_la_boutique: laisses, laisses_en_ligne, activation_laissee, lignes_absentes, ini_laissees, a_reconstruire, xml_laissees, ..Default::default() })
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
    /// M3b (contrat 1.63 lot 2, exemple réel D4b) : base `outil` seulement — la clé de l'outil dont le dossier est la base
    /// (`fluffy_mods` = `{base: "outil", outil: "fluffy", chemin: "Games/RE4R"}`). Résolu par Frogtend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outil: Option<String>,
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
    /// La version du jeu Epic à cet instant (`Manifeste::version_epic`).
    pub version_epic: Option<String>,
    pub revision_savoir: Option<String>,
    pub revision_plan: Option<String>,
    pub version_jeu: Option<String>,
    /// M2c : le mod de Nexus en clair, et le texte `sauvegardes` du savoir.
    pub domaine: Option<String>,
    pub mod_id: Option<u64>,
    pub file_id: Option<u64>,
    /// Contrat 1.79 partie D : un mod local (jamais avec `mod_id`).
    pub mod_local: Option<String>,
    pub sauvegardes: Option<String>,
    /// M3a (contrat 1.63) : l'outil posé (manifeste d'un OUTIL), les outils exigés par le mod, ses clés `ini_cle`
    /// résolues, ses gestes à la main.
    pub outil: Option<crate::mods_outils::OutilPose>,
    pub outils_requis: Vec<String>,
    pub ini: Vec<IniCible>,
    pub a_activer: Vec<String>,
    /// M3b : un outil de portée `pc` : son dossier résolu (noté au manifeste).
    pub dossier_outil: Option<String>,
    /// M3c : la mise à jour d'un outil — les clés notées par SA version d'avant (reprises à la pose).
    pub ini_herite: Vec<crate::mods_outils::IniPosee>,
    /// M4a : les choix FOMOD faits à la pose (notés au manifeste).
    pub choix: Option<Vec<String>>,
    /// La fiche française du mod, en court (notée au manifeste).
    pub fiche_fr: Option<FicheCourte>,
}

/// La clé du manifeste d'un fichier de mod de Nexus (domaine, mod, fichier) : 16 hexadécimaux, stable.
pub fn cle_nexus(domaine: &str, mod_id: u64, file_id: u64) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(format!("nexus|{domaine}|{mod_id}|{file_id}").as_bytes());
    h.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Contrat 1.79 partie D : la clé du manifeste d'un mod LOCAL (domaine, identifiant) : 16 hexadécimaux, stable, jamais
/// celle d'un fichier de Nexus.
pub fn cle_local(domaine: &str, mod_local: &str) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(format!("local|{domaine}|{mod_local}").as_bytes());
    h.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// La clé du manifeste de la pose demandée (mod local ou fichier de Nexus).
pub fn cle_de_la_demande(d: &DemandeNexus) -> String {
    match d.mod_local.as_deref() {
        Some(l) => cle_local(&d.domaine, l),
        None => cle_nexus(&d.domaine, d.mod_id, d.file_id),
    }
}

/// Le nom noté au manifeste COMMUN du PC à la place de celui d'un mod réservé (adulte) : jamais son vrai nom.
pub const NOM_RESERVE: &str = "Mod réservé";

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
pub(crate) fn sous_racine(r: &RacineSavoir, vers: &str) -> Resultat<String> {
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
        // M3b : la base `outil` (le dossier d'un outil installé par Frogtend) : une clé d'outil de forme sûre pour un nom de
        // dossier, et toujours un sous-dossier (jamais le dossier de l'outil lui-même).
        if r.base == RACINE_OUTIL {
            let cle_ok = r.outil.as_deref().is_some_and(cle_outil_dossier_sure);
            if r.nom.trim().is_empty() || !noms.insert(r.nom.as_str()) || !cle_ok || r.chemin.is_empty() || !chemin_relatif_sur(RACINE_OUTIL, &r.chemin) {
                return Err(refus_regles("une racine d'outil dangereuse"));
            }
            if racine_connue(&r.nom) || r.nom == RACINE_OUTIL {
                return Err(refus_regles("une racine qui porte le nom d'une base"));
            }
            continue;
        }
        if r.nom.trim().is_empty() || !noms.insert(r.nom.as_str()) || !racine_connue(&r.base) || r.outil.is_some() {
            return Err(refus_regles("une racine inconnue"));
        }
        if racine_connue(&r.nom) || r.nom == RACINE_OUTIL {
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
pub(crate) fn racine_nommee(racines: &[RacineSavoir], nom: &str) -> Resultat<RacineSavoir> {
    if racine_connue(nom) {
        return Ok(RacineSavoir { nom: nom.into(), base: nom.into(), chemin: String::new(), outil: None });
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
    // M3b : aucun exemple réel ne vise le dossier d'un outil ici (protection, activation, programme) : illisible.
    if r.base == RACINE_OUTIL {
        return None;
    }
    let complet = sous_racine(&r, chemin).ok()?;
    (!complet.is_empty() && profondeur_sure(&r.base, &complet)).then_some((r.base, complet))
}

/// Contrat 1.66 : le dossier des PARTIES que dit le savoir (`parties: {racine, chemin}`), écrit avec les jetons des
/// emplacements de parties (contrat 1.25 : `%USERPROFILE%\Documents\My Games\…`, `%LOCALAPPDATA%\…`, `<dossier du
/// jeu>\…`), pour l'abri avant une pose ou un retrait. `None` : `parties` absent, `null` ou illisible (jamais deviné).
pub fn chemin_parties_du_savoir(s: &crate::nexus_relais::SavoirNexus) -> Option<String> {
    let v = s.parties.as_ref().filter(|v| v.is_object())?;
    verifier_racines(&s.racines).ok()?;
    let (base, rel) = lieu_du_savoir(&s.racines, v)?;
    let debut = match base.as_str() {
        RACINE_JEU => "<dossier du jeu>",
        RACINE_MY_GAMES => r"%USERPROFILE%\Documents\My Games",
        RACINE_APPDATA_LOCAL => "%LOCALAPPDATA%",
        _ => return None,
    };
    // Un jeton ou un « % » dans le chemin relatif serait résolu à son tour : jamais.
    if rel.contains(['<', '>', '%', '\\']) {
        return None;
    }
    // L2 : sous le dossier du jeu, jamais une racine où se posent les mods (Data…) ni un dossier sous elle, et au moins
    // deux niveaux (jamais un dossier de premier niveau du jeu, qui pourrait être tout le jeu ou presque).
    if base == RACINE_JEU {
        let bas = rel.to_lowercase();
        let dans_une_racine = s
            .racines
            .iter()
            .filter(|r| r.base == RACINE_JEU)
            .map(|r| r.chemin.trim_matches('/').to_lowercase())
            .any(|r| !r.is_empty() && (bas == r || bas.starts_with(&format!("{r}/"))));
        if dans_une_racine || rel.split('/').filter(|x| !x.is_empty()).count() < 2 {
            return None;
        }
    }
    let c = format!(r"{debut}\{}", rel.replace('/', r"\"));
    chemin_parties_sur(&c).then_some(c)
}

/// L1 : un chemin de parties retenu (relu depuis le dossier du profil) est-il de la seule forme que
/// [`chemin_parties_du_savoir`] écrit ? Un des trois débuts à jetons, puis au moins un sous-dossier ; aucun autre jeton
/// (`%`, `<`, `>`), aucun « .. », aucun « : », aucun « / », aucun morceau vide ; deux niveaux sous le dossier du jeu.
pub fn chemin_parties_sur(c: &str) -> bool {
    const DEBUTS: [(&str, usize); 3] = [(r"<dossier du jeu>\", 2), (r"%USERPROFILE%\Documents\My Games\", 1), (r"%LOCALAPPDATA%\", 1)];
    if c.len() > 400 || c.chars().any(char::is_control) {
        return false;
    }
    DEBUTS.iter().any(|(debut, min)| {
        let Some(reste) = c.strip_prefix(debut) else { return false };
        let morceaux: Vec<&str> = reste.split('\\').collect();
        !reste.contains(['%', '<', '>', ':', '/'])
            && morceaux.len() >= *min
            && morceaux.iter().all(|m| !m.trim().is_empty() && *m != "." && *m != "..")
    })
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
        let base = racine_nommee(racines, &r.vers_racine)?.base;
        // M3b : dans le dossier d'un outil, une archive se DÉPOSE (`deposer_archive`), elle n'est jamais décompressée.
        if base == RACINE_OUTIL {
            return Err(refus_regles("une pose dans le dossier d'un outil"));
        }
        if !base_de_pose(&base) {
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
    if r.base == RACINE_OUTIL {
        return Err(refus_regles("une activation dans le dossier d'un outil"));
    }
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

/// Contrat 1.79 B (30/12) : `chemin` (relatif à la base `racine`, séparateur « / ») est-il protégé par une entrée de
/// `ne_jamais_ecraser` ? Une entrée protège le fichier qu'elle nomme ET, si elle nomme un DOSSIER (KH2 : `{docs_kh,
/// "Steam"}`, les parties), tout ce qui est dessous. Casse ignorée ; « Steam » ne protège pas « SteamX ». Les savoirs
/// existants ne nomment que des fichiers : leur sens ne change pas (rien ne peut être « sous » un fichier).
pub fn protege_par_ne_jamais_ecraser(interdits: &[(String, String)], racine: &str, chemin: &str) -> bool {
    let x = chemin.to_lowercase();
    interdits.iter().any(|(b, ch)| {
        let p = ch.to_lowercase();
        let p = p.trim_end_matches('/');
        b == racine && !p.is_empty() && (x == p || x.strip_prefix(p).is_some_and(|reste| reste.starts_with('/')))
    })
}

/// I1 : aucune cible n'est un fichier de `ne_jamais_ecraser`, ni sous un dossier de `ne_jamais_ecraser` (casse
/// ignorée) ; sinon le mod ENTIER est refusé.
pub fn verifier_ne_jamais_ecraser(cibles: &[Cible], interdits: &[(String, String)]) -> Resultat<()> {
    for c in cibles {
        if protege_par_ne_jamais_ecraser(interdits, &c.racine, &c.chemin) {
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
        if protege_par_ne_jamais_ecraser(&controles.ne_jamais_ecraser, &i.racine, &i.chemin) {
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
        version_epic: infos.version_epic.clone(),
        revision_savoir: infos.revision_savoir.clone(),
        revision_plan: infos.revision_plan.clone(),
        version_jeu: infos.version_jeu.clone(),
        domaine: infos.domaine.clone(),
        mod_id: infos.mod_id,
        file_id: infos.file_id,
        mod_local: infos.mod_local.clone(),
        sauvegardes: infos.sauvegardes.clone(),
        outil: infos.outil.clone(),
        outils_requis: infos.outils_requis.clone(),
        a_activer: infos.a_activer.clone(),
        dossier_outil: infos.dossier_outil.clone(),
        choix: infos.choix.clone(),
        fiche_fr: infos.fiche_fr.clone(),
        ..Default::default()
    };
    poser(racines, garde, archive, cibles, m, activation, &infos.ini, &infos.ini_herite, progres)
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
    /// Contrat 1.79 partie D : un mod LOCAL gardé par Firehouse (16 hexadécimaux) ; alors `mod_id` et `file_id` ne
    /// valent rien (0) et ne sont jamais notés.
    pub mod_local: Option<String>,
    pub mod_nom: String,
    /// Le nom d'origine du fichier chez Nexus.
    pub fichier: String,
    /// Le sha256 de l'archive annoncé par `obtenir` (recalculé ici sur le fichier).
    pub sha256_archive: String,
    pub quand: String,
    pub steam_buildid: Option<String>,
    /// La version du jeu Epic à cet instant (`Manifeste::version_epic`).
    pub version_epic: Option<String>,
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
    /// M3b : le dossier des outils de mods réglé et la garde des outils du PC (`None` : un outil de portée `pc` ou un
    /// dépôt est refusé).
    pub outils_pc: Option<OutilsPc>,
    /// M3b : le nom d'origine de l'archive du mod (`Content-Disposition`), pour la déposer intacte chez un outil.
    pub nom_archive: Option<String>,
    /// M4a : les choix FOMOD de cette pose (notés au manifeste, repris par « Garder ma sélection comme pack »).
    pub choix: Option<Vec<String>>,
    /// La fiche française du mod lue chez Firehouse juste avant la pose, en court (notée au manifeste).
    pub fiche_fr: Option<FicheCourte>,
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
    /// M3c : un refus dû à un état de ce PC (un autre preset déjà choisi), pas au plan : aucun retour de pose.
    pub pas_de_retour: bool,
    /// Lot 1.77 : la construction par l'outil (BodySlide) n'a pas abouti — le mod est posé, « à activer » : `outil_echec`,
    /// `outil_delai`, `outil_hors_liste` ou `outil_version` (retour de pose `pose_ok` avec ce code).
    pub code_outil: Option<&'static str>,
    /// Lot 1.77 : une précision sur la construction (`eleve`, `jeu_ouvert`, `trop_de_fichiers`, `outil_modifie`).
    pub detail_outil: Option<&'static str>,
    /// Lot 1.77 (S5) : les écarts que la défaite de la construction n'a pas pu remettre.
    pub laisses_outil: usize,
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

/// M3a + M3b : un outil de portée `jeu` (manifeste dans la garde du jeu) ou `pc` (manifeste dans la garde des outils du
/// PC : l'appelant passe la bonne garde, voir [`garde_de_l_outil`]) ; une portée inconnue : pas encore gérée. Une pose
/// d'outil interrompue se répare d'abord (« Mes mods »). Une révision différente n'est JAMAIS remplacée sans l'accord de
/// la personne (`maj_acceptee`).
pub fn besoin_outil(garde: &Path, o: &crate::nexus_relais::OutilNexus, maj_acceptee: bool) -> Resultat<BesoinOutil> {
    if o.portee != "jeu" && o.portee != "pc" {
        return Err(crate::mods_outils::pas_encore_gere("un outil d'une portée inconnue"));
    }
    if o.portee == "pc" && !cle_outil_dossier_sure(&o.cle) {
        return Err(crate::mods_outils::pas_encore_gere("un outil installé pour tout le PC sous ce nom"));
    }
    match outil_pose(garde, &o.cle) {
        None => Ok(BesoinOutil::Poser),
        Some(m) if m.etat != "installe" => Err(Erreur::Refus(format!(
            "L'installation de « {} » a été interrompue : remets d'abord le jeu comme avant depuis « 🧩 Installés ». Rien n'est installé.",
            o.nom
        ))),
        Some(m) if m.outil.as_ref().is_some_and(|x| x.revision == o.revision) => Ok(BesoinOutil::Rien),
        Some(_) if maj_acceptee => Ok(BesoinOutil::MettreAJour),
        Some(_) => Ok(BesoinOutil::Rien),
    }
}

/// M3b : la garde des manifestes d'un outil — celle du jeu (portée `jeu`) ou celle des outils du PC (portée `pc` ; pas de
/// dossier des outils réglé : refus).
pub fn garde_de_l_outil<'a>(o: &crate::nexus_relais::OutilNexus, garde_jeu: &'a Path, outils_pc: Option<&'a OutilsPc>) -> Resultat<&'a Path> {
    if o.portee == "pc" {
        return outils_pc.map(|p| p.garde.as_path()).ok_or_else(|| Erreur::Refus(SANS_DOSSIER_OUTILS.into()));
    }
    Ok(garde_jeu)
}

/// M3b : qui pose les mods d'un jeu (contrat 1.63 § 6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gestionnaire {
    /// Frogtend pose lui-même (absent ou `null` : comme avant).
    Frogtend,
    /// Fluffy Mod Manager : Frogtend DÉPOSE l'archive intacte chez lui, la personne l'active dans Fluffy.
    Fluffy,
}

/// M3b : le gestionnaire du savoir : `frogtend` (absent ou `null`) ou `fluffy` ; `openkh` ou un autre : refusé (pas encore
/// géré par Frogtend).
pub fn gestionnaire_du_savoir(s: &crate::nexus_relais::SavoirNexus) -> Resultat<Gestionnaire> {
    let nom = match &s.gestionnaire {
        None | Some(Value::Null) => return Ok(Gestionnaire::Frogtend),
        Some(Value::String(g)) if g == "frogtend" => return Ok(Gestionnaire::Frogtend),
        Some(Value::String(g)) if g == "fluffy" => return Ok(Gestionnaire::Fluffy),
        Some(Value::String(g)) if g == "openkh" => "OpenKH",
        Some(_) => "un autre gestionnaire de mods",
    };
    Err(Erreur::Refus(format!("Les mods de ce jeu passent par {nom} : Frogtend ne les pose pas lui-même. Rien n'est installé.")))
}

/// M3a + M3b : le gestionnaire du savoir est-il suivi par Frogtend ? `frogtend` et (M3b) `fluffy` : oui ; un autre
/// (`openkh`, inconnu) : seulement un plan fait d'OUTILS (`seulement_des_outils`), sinon refus.
pub fn verifier_gestionnaire(s: &crate::nexus_relais::SavoirNexus, seulement_des_outils: bool) -> Resultat<()> {
    match gestionnaire_du_savoir(s) {
        Ok(_) => Ok(()),
        Err(_) if seulement_des_outils => Ok(()),
        Err(e) => Err(e),
    }
}

/// M3b : le gestionnaire a changé (Firehouse) alors que des mods de ce jeu sont posés par l'AUTRE voie : refus, jamais de
/// mélange (« retire d'abord les mods posés »). Les outils (REFramework…) ne comptent pas.
pub fn verifier_meme_voie(garde: &Path, g: Gestionnaire) -> Resultat<()> {
    let fluffy = g == Gestionnaire::Fluffy;
    let autres = installes_dans(garde).into_iter().filter(|m| m.outil.is_none() && m.archive_deposee.is_some() != fluffy).count();
    if autres == 0 {
        return Ok(());
    }
    Err(Erreur::Refus(if fluffy {
        format!("Les mods de ce jeu passent maintenant par Fluffy Mod Manager, mais {autres} mod(s) posé(s) par Frogtend y sont encore : retire d'abord les mods posés. Rien n'est installé.")
    } else {
        format!("Frogtend pose maintenant lui-même les mods de ce jeu, mais {autres} mod(s) confié(s) à Fluffy y sont encore : retire d'abord les mods posés. Rien n'est installé.")
    }))
}

// ---------------------------------------------------------------------------------------------------------------
// M3b (04/12) : les outils de portée « pc » (Fluffy Mod Manager) et `deposer_archive` (contrat 1.63 lot 2, exemples
// réels D4a-D4c, « Règles Fluffy convenues »). Un outil de portée pc va dans le dossier des outils de mods RÉGLÉ (« pas
// de pieuvre »), son manifeste dans les données de Frogtend ; un mod confié à Fluffy y est DÉPOSÉ intact, la personne
// l'active elle-même dans Fluffy.
// ---------------------------------------------------------------------------------------------------------------

/// M3b : une seule opération à la fois sur les outils du PC et leurs dépôts (pose d'un mod, retrait d'un mod déposé,
/// retrait d'un outil), tous jeux confondus.
static VERROU_OUTILS_PC: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// M3b : un outil du PC dont des fichiers ont changé depuis sa pose (Fluffy qui s'est mis à jour lui-même par son
/// Updater.exe) : Frogtend ne peut plus ni le mettre à jour ni le réinstaller.
pub fn outil_pc_modifie(nom: &str) -> String {
    format!("« {nom} » s'est mis à jour tout seul : Frogtend ne peut plus le mettre à jour ni le réinstaller. Retire-le à la main (son dossier est dans ⚙ Réglages ▸ Emplacements). Rien n'est installé.")
}

/// M3b : un outil du PC posé dont un fichier a changé (ou disparu) depuis sa pose.
pub fn outil_pc_change(op: &OutilsPc, m: &Manifeste) -> bool {
    let Some(d) = m.dossier_outil.as_deref() else { return false };
    m.fichiers.iter().any(|p| {
        let f = Path::new(d).join(&p.chemin);
        !f.is_file() || crate::sauvegarde::empreinte(&f).map(|x| x != p.sha256_pose).unwrap_or(true)
    }) && op.dossier_de(m.outil.as_ref().map(|o| o.cle.as_str()).unwrap_or("")).is_ok()
}

/// M3b : le dossier des outils de mods n'est pas connu.
pub const SANS_DOSSIER_OUTILS: &str = "Le dossier des outils de mods n'est pas réglé (⚙ Réglages ▸ Emplacements) : rien n'est installé.";

/// M3b : un mod est encore déposé chez cet outil.
pub const OUTIL_PC_UTILISE: &str = "Des mods sont encore confiés à cet outil : retire-les d'abord (après les avoir désactivés dans l'outil). Rien n'est retiré.";

/// M3b : où vivent les outils de portée `pc`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OutilsPc {
    /// Le dossier des outils de mods RÉGLÉ (`pc.json` ▸ `dossierOutilsMods`, sinon le dossier proposé sous les données de
    /// Frogtend) : chaque outil dans `<dossier>\<clé>`.
    pub dossier: PathBuf,
    /// Les manifestes des outils de portée pc et le registre des dépôts (`depots/`), dans les données de Frogtend.
    pub garde: PathBuf,
}

impl OutilsPc {
    /// Le dossier des outils, revérifié : absolu, jamais un dossier de Windows ni la racine d'un disque, aucun lien ni
    /// jonction sur le chemin, jamais « en ligne seulement » (OneDrive).
    pub fn dossier_sur(&self) -> Resultat<&Path> {
        let d = self.dossier.as_path();
        let refus = |quoi: &str| Erreur::Refus(format!("Le dossier des outils de mods ne convient pas ({quoi}) : choisis-en un autre dans ⚙ Réglages ▸ Emplacements. Rien n'est installé."));
        if !d.is_absolute() || crate::garde::cle(d).is_none() {
            return Err(refus("ce n'est pas un chemin complet"));
        }
        if crate::garde::dossier_systeme(d) {
            return Err(refus("la racine d'un disque ou un dossier de Windows"));
        }
        if d.ancestors().any(crate::garde::est_un_lien) {
            return Err(refus("il passe par un lien ou une jonction"));
        }
        if let Ok(m) = std::fs::metadata(d) {
            if !m.is_dir() {
                return Err(refus("ce n'est pas un dossier"));
            }
            if crate::nuage_steam::en_ligne_seulement(&m) {
                return Err(refus("il est « en ligne seulement » (OneDrive)"));
            }
        }
        Ok(d)
    }

    /// Le dossier d'un outil : `<dossier des outils>\<clé>` (clé sûre), revérifié : jamais un lien, un dossier s'il existe,
    /// jamais « en ligne seulement ».
    pub fn dossier_de(&self, cle: &str) -> Resultat<PathBuf> {
        if !cle_outil_dossier_sure(cle) {
            return Err(crate::mods_outils::pas_encore_gere("un outil installé pour tout le PC sous ce nom"));
        }
        let p = self.dossier_sur()?.join(cle);
        match std::fs::symlink_metadata(&p) {
            Err(_) => Ok(p),
            Ok(_) if crate::garde::est_un_lien(&p) => Err(Erreur::Refus("Le dossier de l'outil passe par un lien : Frogtend n'y touche pas. Rien n'est installé.".into())),
            Ok(m) if !m.is_dir() => Err(Erreur::Refus("Le dossier de l'outil n'est pas un dossier : Frogtend n'y touche pas. Rien n'est installé.".into())),
            Ok(m) if crate::nuage_steam::en_ligne_seulement(&m) => Err(Erreur::Refus("Le dossier de l'outil est « en ligne seulement » (OneDrive) : Frogtend n'y touche pas.".into())),
            Ok(_) => Ok(p),
        }
    }

    /// Le registre des dépôts (`<garde>/depots/<clé du mod>.json`).
    pub fn depots(&self) -> PathBuf {
        self.garde.join("depots")
    }
}

/// M3b : un dépôt noté dans le registre des outils du PC (pour refuser le retrait d'un outil tant qu'un mod lui est
/// confié, quel que soit le jeu).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntreeDepot {
    pub outil: String,
    /// La garde du jeu où vit le manifeste du mod (absolue).
    pub garde: String,
    /// La clé du manifeste du mod.
    pub cle: String,
    /// L'archive déposée, relative au dossier de l'outil.
    pub chemin: String,
}

fn fichier_depot(op: &OutilsPc, cle: &str) -> PathBuf {
    op.depots().join(format!("{cle}.json"))
}

fn noter_depot(op: &OutilsPc, e: &EntreeDepot) -> Resultat<()> {
    let d = op.depots();
    std::fs::create_dir_all(&d)?;
    let f = fichier_depot(op, &e.cle);
    let tmp = d.join(format!("{}.json.tmp", e.cle));
    std::fs::write(&tmp, serde_json::to_vec_pretty(e).map_err(|x| Erreur::Disque(x.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

fn oublier_depot(op: &OutilsPc, cle: &str) {
    if cle.len() == 16 && cle.chars().all(|c| c.is_ascii_hexdigit()) {
        let _ = std::fs::remove_file(fichier_depot(op, cle));
    }
}

/// M3b : une entrée du registre des dépôts, lue (plafonnée) ; illisible : `None`.
fn lire_entree_depot(p: &Path) -> Option<EntreeDepot> {
    std::fs::metadata(p)
        .ok()
        .filter(|m| m.is_file() && m.len() <= 64 * 1024)
        .and_then(|_| std::fs::read(p).ok())
        .and_then(|o| serde_json::from_slice::<EntreeDepot>(&o).ok())
}

/// M3b : les entrées ILLISIBLES du registre des dépôts (un registre abîmé) : tant qu'il y en a, aucun outil du PC ne se
/// retire (prudence) ; la personne peut les écarter à l'abri ([`ecarter_depots_illisibles`]), jamais effacées.
pub fn depots_illisibles(op: &OutilsPc) -> Vec<PathBuf> {
    let Ok(l) = std::fs::read_dir(op.depots()) else { return Vec::new() };
    let mut r: Vec<PathBuf> = l.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json") && lire_entree_depot(p).is_none()).collect();
    r.sort();
    r
}

/// M3b : écarte (après l'accord de la personne) les entrées illisibles du registre des dépôts dans `depots/abimes/` —
/// jamais effacées. Rend leur nombre.
pub fn ecarter_depots_illisibles(op: &OutilsPc) -> Resultat<usize> {
    let _verrou = VERROU_OUTILS_PC.lock().unwrap_or_else(|e| e.into_inner());
    let l = depots_illisibles(op);
    let abri = op.depots().join("abimes");
    for p in &l {
        std::fs::create_dir_all(&abri)?;
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let nom = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        std::fs::rename(p, abri.join(format!("{n}-{nom}")))?;
    }
    Ok(l.len())
}

/// M3b : le registre des dépôts est abîmé.
pub const REGISTRE_ABIME: &str = "Le registre des mods confiés aux outils est abîmé : Frogtend ne sait plus si des mods sont encore confiés à cet outil. Écarte d'abord les entrées abîmées (elles sont gardées à l'abri). Rien n'est retiré.";

/// M3b : le nombre de mods encore confiés à l'outil `cle` (tous les jeux) : un dépôt compte tant que le manifeste de son
/// mod existe OU que l'archive déposée est encore dans le dossier de l'outil. Une entrée illisible n'est pas comptée ici :
/// elle est dite à part ([`depots_illisibles`]) et bloque le retrait tant qu'elle n'est pas écartée.
pub fn depots_actifs(op: &OutilsPc, cle: &str, dossier_outil: &Path) -> usize {
    let Ok(l) = std::fs::read_dir(op.depots()) else { return 0 };
    let mut n = 0;
    for e in l.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let Some(x) = lire_entree_depot(&p) else { continue };
        if x.outil != cle {
            continue;
        }
        let chemin_sur = crate::decompression::chemin_sur(&x.chemin).as_deref() == Some(x.chemin.as_str());
        let manifeste = x.cle.len() == 16 && x.cle.chars().all(|c| c.is_ascii_hexdigit()) && Path::new(&x.garde).join(format!("{}.json", x.cle)).exists();
        let archive = !chemin_sur || std::fs::symlink_metadata(dossier_outil.join(&x.chemin)).is_ok();
        if manifeste || archive {
            n += 1;
        }
    }
    n
}

/// M3b (règles Fluffy convenues) : les fichiers d'un outil que son installation, sa mise à jour et son retrait ne touchent
/// JAMAIS — Fluffy : tout `Games/` (archives déposées, `installed.ini`, ses sauvegardes) et son état dans `Data/`
/// (`config.cfg`, `GameInfo.bin`), casse indifférente. Rend `true` si ce chemin (relatif à l'outil) est protégé.
pub fn protege_par_l_outil(cle: &str, chemin: &str) -> bool {
    if cle != "fluffy" {
        return false;
    }
    let bas = chemin.to_ascii_lowercase();
    bas == "games" || bas.starts_with("games/") || bas == "data/config.cfg" || bas == "data/gameinfo.bin"
}

/// M3b : un outil de portée `pc` prêt à poser — son `installation` (une seule action `poser_mod`, toutes ses règles vers
/// la base `outil` = le dossier de l'outil EN COURS d'installation, D4a), aucune DLL « proxy » (pas de sens pour le PC),
/// son archive vérifiée, aucun fichier protégé (`Games/`, l'état de Fluffy), et rien qui remplacerait un fichier déjà là
/// (sauf ceux de sa version posée, remplacés par sa mise à jour). Rend les règles réécrites vers `jeu` (le dossier de
/// l'outil tient lieu de « jeu » pour le moteur de pose), l'archive et le dossier de l'outil.
fn preparer_outil_pc(op: &OutilsPc, f: &OutilFourni) -> Resultat<(PoserMod, PathBuf, PathBuf)> {
    use crate::nexus_relais::ActionPlan;
    let o = &f.outil;
    if !o.sain() {
        return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
    }
    let dossier = op.dossier_de(&o.cle)?;
    let actions = crate::nexus_relais::analyser_actions(&o.installation)?;
    let mut regles = match actions.as_slice() {
        [ActionPlan::PoserMod(p)] => p.clone(),
        [] => return Err(crate::mods_outils::pas_encore_gere("un outil sans installation décrite")),
        _ => return Err(crate::mods_outils::pas_encore_gere("une installation d'outil en plusieurs étapes")),
    };
    if regles.regles.iter().any(|r| r.vers_racine != RACINE_OUTIL) {
        return Err(crate::mods_outils::pas_encore_gere("un outil pour tout le PC posé ailleurs que dans son dossier"));
    }
    for r in &mut regles.regles {
        r.vers_racine = RACINE_JEU.into();
    }
    if !o.dll_proxy.is_empty() {
        return Err(crate::mods_outils::pas_encore_gere("un outil pour tout le PC qui ajoute une DLL de chargement"));
    }
    let archive = f.archive.clone().ok_or_else(|| Erreur::Refus(format!("L'archive de « {} » n'est pas sur le PC : rien n'est installé.", o.nom)))?;
    let sha = empreinte_sure(&archive)?;
    if !sha.eq_ignore_ascii_case(&o.fichier.sha256) {
        return Err(code("sha_different", Erreur::Conflit("L'archive de l'outil n'est pas celle que Firehouse annonce : rien n'est installé. Réessaie.".into())));
    }
    let cibles = plan_regles(&lister(&archive)?, &[], &regles)?;
    if cibles.iter().any(|c| protege_par_l_outil(&o.cle, &c.chemin)) {
        return Err(code("ne_jamais_ecraser", Erreur::Refus("L'installation de cet outil toucherait à ses réglages ou aux mods qu'on lui a confiés : Frogtend ne le fait jamais. Rien n'est installé.".into())));
    }
    let siens: Vec<String> = outil_pose(&op.garde, &o.cle).map(|m| m.fichiers.into_iter().map(|p| p.chemin.to_lowercase()).collect()).unwrap_or_default();
    for c in &cibles {
        let p = dossier.join(&c.chemin);
        if crate::garde::lien_entre(&dossier, &p) {
            return Err(Erreur::Refus("Le dossier de l'outil passe par un lien : Frogtend n'y touche pas. Rien n'est installé.".into()));
        }
        if std::fs::symlink_metadata(&p).is_ok() && !siens.contains(&c.chemin.to_lowercase()) {
            return Err(code("ne_jamais_ecraser", Erreur::Refus("Cet outil remplacerait un fichier déjà dans son dossier : Frogtend ne le fait pas. Rien n'est installé.".into())));
        }
    }
    Ok((regles, archive, dossier))
}

/// M3b : l'ancien outil de portée `pc` mis de côté pour sa mise à jour (copie de ses fichiers et de son manifeste dans
/// `<garde>/<clé>-maj-<n>/`, le manifeste retiré de la garde) ; ses fichiers RESTENT en place.
fn garder_pour_mise_a_jour_pc(racines: &Racines, garde: &Path, m: &Manifeste) -> Resultat<AncienOutil> {
    let refus = || Erreur::Refus(outil_pc_modifie(&m.mod_nom));
    for p in m.fichiers.iter().filter(|p| p.sorte != crate::lua_kh::SORTE_ADOPTE) {
        if p.sorte != "ajoute" || p.racine != RACINE_JEU {
            return Err(crate::mods_outils::pas_encore_gere("la mise à jour d'un outil qui remplace des fichiers"));
        }
        let f = racines.jeu.join(&p.chemin);
        if !f.is_file() || crate::sauvegarde::empreinte(&f)? != p.sha256_pose {
            return Err(refus());
        }
    }
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let dossier = garde.join(format!("{}-maj-{n}", m.cle));
    let copier = || -> Resultat<()> {
        for p in m.fichiers.iter().filter(|p| p.sorte != crate::lua_kh::SORTE_ADOPTE) {
            let vers = dossier.join("fichiers").join(&p.chemin);
            if let Some(x) = vers.parent() {
                std::fs::create_dir_all(x)?;
            }
            std::fs::copy(racines.jeu.join(&p.chemin), &vers)?;
            if crate::sauvegarde::empreinte(&vers)? != p.sha256_pose {
                return Err(Erreur::Disque("La copie de l'outil déjà posé a échoué : rien n'est installé.".into()));
            }
        }
        let lu = lire_manifeste_plafonne(&garde.join(format!("{}.json", m.cle)))?;
        ecrire_manifeste_sous(&dossier, "manifeste", &lu)
    };
    if let Err(e) = copier() {
        let _ = std::fs::remove_dir_all(&dossier);
        return Err(e);
    }
    std::fs::remove_file(garde.join(format!("{}.json", m.cle))).inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&dossier);
    })?;
    Ok(AncienOutil { dossier })
}

/// M3b : après la pose de la nouvelle version d'un outil de portée `pc` : ses fichiers qui remplaçaient l'ancienne version
/// redeviennent « ajoutés par Frogtend » (l'ancienne version n'est pas un original à remettre ; sa copie part) ; les
/// fichiers de l'ancienne version absents de la nouvelle RESTENT (jamais supprimés par une mise à jour) et restent
/// notés, pour partir avec l'outil.
fn fusionner_mise_a_jour_pc(garde: &Path, cle_manifeste: &str, ancien: &Manifeste) -> Resultat<()> {
    let f = garde.join(format!("{cle_manifeste}.json"));
    let mut m = lire_manifeste_plafonne(&f)?;
    let travail = garde.join(cle_manifeste);
    for p in &mut m.fichiers {
        let de_l_ancien = ancien.fichiers.iter().any(|a| a.chemin.eq_ignore_ascii_case(&p.chemin) && Some(&a.sha256_pose) == p.sha256_origine.as_ref());
        if p.sorte == "remplace" && de_l_ancien {
            let _ = std::fs::remove_file(dossier_remplaces(&travail, &p.racine).join(&p.chemin));
            p.sorte = "ajoute".into();
            p.sha256_origine = None;
        }
    }
    for a in &ancien.fichiers {
        if !m.fichiers.iter().any(|p| p.chemin.eq_ignore_ascii_case(&a.chemin)) {
            m.fichiers.push(a.clone());
        }
    }
    for d in &ancien.dossiers {
        if !m.dossiers.contains(d) {
            m.dossiers.push(d.clone());
        }
    }
    // Plus aucun original à remettre : leurs dossiers (vides) partent aussi.
    if !m.fichiers.iter().any(|p| p.sorte == "remplace") {
        let _ = std::fs::remove_dir_all(dossier_remplaces(&travail, RACINE_JEU));
    }
    ecrire_manifeste(garde, &m)?;
    if !a_garder(&travail) {
        let _ = std::fs::remove_dir_all(&travail);
    }
    Ok(())
}

/// M3b : pose (ou met à jour) un outil de portée `pc` dans son dossier, par le même moteur qu'un mod (manifeste « en
/// cours » d'abord, défaite en cas d'échec) ; le manifeste note la portée et le dossier résolu. Une mise à jour ne
/// remplace QUE les fichiers de ses règles et ne supprime rien ; un échec remet l'ancienne version.
#[allow(clippy::too_many_arguments)]
fn poser_outil_pc(
    op: &OutilsPc,
    o: &crate::nexus_relais::OutilNexus,
    regles: &PoserMod,
    archive: &Path,
    dossier: &Path,
    d: &DemandeNexus,
    mise_a_jour: bool,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    std::fs::create_dir_all(dossier)?;
    let racines = Racines::seulement_jeu(dossier);
    let cle_m = crate::mods_outils::cle_manifeste_outil(&o.cle);
    let ancien = if mise_a_jour {
        let m = outil_pose(&op.garde, &o.cle).ok_or_else(|| Erreur::Refus("L'outil à mettre à jour n'est plus posé : rien n'est installé.".into()))?;
        Some((garder_pour_mise_a_jour_pc(&racines, &op.garde, &m)?, m))
    } else {
        None
    };
    let infos = InfosPose {
        cle: cle_m.clone(),
        mod_nom: o.nom.trim().chars().take(200).collect(),
        fichier: o.fichier.nom_d_origine.trim().chars().take(260).collect(),
        depot: format!("outil/{}", o.cle),
        tag: o.revision.clone(),
        sha256_archive: o.fichier.sha256.to_ascii_lowercase(),
        quand: d.quand.clone(),
        domaine: Some(d.domaine.clone()),
        outil: Some(crate::mods_outils::OutilPose {
            cle: o.cle.clone(),
            nom: o.nom.trim().chars().take(200).collect(),
            version: o.version.trim().chars().take(100).collect(),
            revision: o.revision.clone(),
            sha256: o.fichier.sha256.to_ascii_lowercase(),
            portee: "pc".into(),
            requiert: o.requiert.clone(),
        }),
        dossier_outil: Some(dossier.to_string_lossy().to_string()),
        ..Default::default()
    };
    // Une mise à jour remplace les fichiers de l'ancienne version (contrôlés par `preparer_outil_pc`) : pas « seulement
    // des ajouts ».
    let controles = Controles { seulement_des_ajouts: !mise_a_jour, ..Default::default() };
    let r = installer_regles_controlees(&racines, &op.garde, archive, DECOMPRESSE_MAX, &[], regles, None, &infos, &controles, progres);
    match (&r, &ancien) {
        (Ok(_), Some((a, m))) => {
            fusionner_mise_a_jour_pc(&op.garde, &cle_m, m)?;
            let _ = std::fs::remove_dir_all(&a.dossier);
        }
        (Err(_), Some((a, _))) => {
            // La pose a été défaite (l'ancienne version remise depuis ses copies) : son manifeste revient.
            let _ = remettre_ancien_outil(&racines, &op.garde, &a.dossier);
        }
        _ => {}
    }
    r
}

/// M5a (contrat 1.63 lot 4a) : installe (ou met à jour, si la personne l'a accepté) UN outil de portée `pc` SEUL — un
/// trainer, ou l'élément `{sorte: "outil"}` d'un pack — dans `<dossier des outils>\<clé>`, par le même moteur qu'un outil
/// posé avec un mod (manifeste « en cours » d'abord, défaite sur échec, rien de remplacé hors de sa version posée). Sous
/// le verrou des outils du PC. `Ok(None)` : déjà posé à cette révision (ou mise à jour pas acceptée), rien n'est fait.
pub fn installer_outil_pc_seul(
    op: &OutilsPc,
    f: &OutilFourni,
    maj_acceptee: bool,
    domaine: &str,
    quand: &str,
    suivi: &mut SuiviPose,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Option<Bilan>> {
    let _verrou = VERROU_OUTILS_PC.lock().unwrap_or_else(|e| e.into_inner());
    let (r, c) = avec_code(|| installer_outil_pc_seul_interne(op, f, maj_acceptee, domaine, quand, progres));
    match &r {
        Ok(Some(_)) => suivi.outils_poses.push(f.outil.cle.clone()),
        Ok(None) => {}
        Err(_) => {
            suivi.outil_en_echec = Some(f.outil.cle.clone());
            suivi.code = c;
        }
    }
    r
}

fn installer_outil_pc_seul_interne(op: &OutilsPc, f: &OutilFourni, maj_acceptee: bool, domaine: &str, quand: &str, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<Option<Bilan>> {
    let o = &f.outil;
    if o.portee != "pc" {
        return Err(crate::mods_outils::pas_encore_gere("un outil installé seul qui n'est pas pour tout le PC"));
    }
    // Une mise à jour d'outil du PC interrompue par une coupure : remise d'abord (le verrou est déjà tenu).
    let _ = reprendre_mises_a_jour_pc_sans_verrou(op);
    let b = besoin_outil(&op.garde, o, maj_acceptee)?;
    if b == BesoinOutil::Rien {
        return Ok(None);
    }
    let (regles, archive, dossier) = preparer_outil_pc(op, f)?;
    let d = DemandeNexus { domaine: domaine.to_string(), quand: quand.to_string(), ..Default::default() };
    poser_outil_pc(op, o, &regles, &archive, &dossier, &d, b == BesoinOutil::MettreAJour, progres).map(Some)
}

/// M3b : un dépôt prêt (vérifié AVANT de rien toucher).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotPrepare {
    pub outil: String,
    pub dossier_outil: PathBuf,
    /// La racine du savoir dans l'outil (`Games/RE4R`).
    pub racine: String,
    /// Le dossier de dépôt relatif à l'outil (`Games/RE4R/Mods`).
    pub dossier: String,
    pub nom: String,
}

impl DepotPrepare {
    fn chemin(&self) -> String {
        format!("{}/{}", self.dossier, self.nom)
    }
}

/// M3b : `deposer_archive {vers_racine, vers}` préparé : la racine nommée est de base `outil`, son outil est installé par
/// CE plan (`installer_outil`) et de portée `pc` ; le dossier de dépôt est sous `Games/` pour Fluffy ; le nom d'origine de
/// l'archive est sûr et de la même sorte que ses octets (zip, 7z, rar) ; aucun fichier de ce nom n'est déjà là (jamais
/// écraser).
pub fn preparer_depot(
    sv: &SavoirVerifie,
    vers_racine: &str,
    vers: &str,
    outils_requis: &[String],
    d: &DemandeNexus,
    archive: &Path,
) -> Resultat<DepotPrepare> {
    let op = d.outils_pc.as_ref().ok_or_else(|| Erreur::Refus(SANS_DOSSIER_OUTILS.into()))?;
    let r = racine_nommee(&sv.racines, vers_racine)?;
    let cle = r.outil.clone().filter(|_| r.base == RACINE_OUTIL).ok_or_else(|| refus_regles("un dépôt hors du dossier d'un outil"))?;
    if !outils_requis.contains(&cle) {
        return Err(refus_regles("un dépôt chez un outil que le plan n'installe pas"));
    }
    let o = d.outils.iter().find(|f| f.outil.cle == cle && f.outil.sain()).ok_or_else(|| Erreur::Refus("Ce mod demande un outil que Firehouse ne décrit pas (ou plus) : rien n'est installé.".into()))?;
    if o.outil.portee != "pc" {
        return Err(refus_regles("un dépôt chez un outil qui n'est pas installé pour tout le PC"));
    }
    let dossier = sous_racine(&r, vers)?;
    if dossier.is_empty() || (cle == "fluffy" && !dossier.to_ascii_lowercase().starts_with("games/")) {
        return Err(refus_regles("un dépôt hors des dossiers de mods de l'outil"));
    }
    let nom = d.nom_archive.clone().filter(|n| crate::nexus_relais::nom_archive_sur(n)).ok_or_else(|| {
        Erreur::Refus("Le nom d'origine de l'archive de ce mod est inconnu ou inattendu : Frogtend ne la dépose pas. Rien n'est installé.".into())
    })?;
    let bas = nom.to_ascii_lowercase();
    let sorte_ok = match format_mod(archive) {
        Some(FormatMod::Zip) => bas.ends_with(".zip"),
        Some(FormatMod::SeptZ) => bas.ends_with(".7z"),
        Some(FormatMod::Rar) => bas.ends_with(".rar"),
        None => false,
    };
    if !sorte_ok {
        return Err(Erreur::Refus("L'archive de ce mod ne correspond pas à son nom d'origine : Frogtend ne la dépose pas. Rien n'est installé.".into()));
    }
    let dossier_outil = op.dossier_de(&cle)?;
    // Un outil DÉJÀ posé : son dossier est bien celui noté à sa pose (dossier des outils déplacé depuis : refus), et ses
    // fichiers sont là (supprimé à la main : refus, jamais un dépôt dans un outil absent).
    if let Some(m) = outil_pose(&op.garde, &cle) {
        let note = m.dossier_outil.as_deref().map(Path::new);
        if !note.is_some_and(|n| meme_dossier(n, &dossier_outil)) {
            return Err(Erreur::Refus("Le dossier des outils de mods a changé depuis l'installation de cet outil : Frogtend ne dépose rien. Rien n'est installé.".into()));
        }
        if m.fichiers.iter().any(|f| !dossier_outil.join(&f.chemin).is_file()) {
            return Err(Erreur::Refus(format!("Des fichiers de « {} » ont disparu de son dossier : retire-le puis réinstalle-le. Rien n'est installé.", m.mod_nom)));
        }
    }
    let p = DepotPrepare { outil: cle, dossier_outil, racine: r.chemin.clone(), dossier, nom };
    if std::fs::symlink_metadata(p.dossier_outil.join(p.chemin())).is_ok() {
        return Err(code("ne_jamais_ecraser", Erreur::Refus(format!("Une archive « {} » est déjà chez l'outil : Frogtend ne l'écrase jamais. Rien n'est installé.", p.nom))));
    }
    Ok(p)
}

/// M3b : dépose l'archive INTACTE (après l'outil) : manifeste « en cours » d'abord, copie sous un nom provisoire puis
/// renommage, empreinte recalculée sur le fichier posé (≠ celle du plan : retirée, refus), manifeste « installé », dépôt
/// noté au registre des outils du PC. Jamais par-dessus un fichier, jamais par un lien.
fn deposer(garde: &Path, op: &OutilsPc, p: &DepotPrepare, archive: &Path, sha: &str, mut m: Manifeste) -> Resultat<Bilan> {
    if !p.dossier_outil.is_dir() || crate::garde::est_un_lien(&p.dossier_outil) {
        return Err(Erreur::Refus("Le dossier de l'outil est introuvable : rien n'est déposé.".into()));
    }
    let dossier = p.dossier_outil.join(&p.dossier);
    let dest = p.dossier_outil.join(p.chemin());
    if crate::garde::lien_entre(&p.dossier_outil, &dest) {
        return Err(Erreur::Refus("Le dossier de l'outil passe par un lien : Frogtend n'y dépose rien.".into()));
    }
    if std::fs::symlink_metadata(&dest).is_ok() {
        return Err(code("ne_jamais_ecraser", Erreur::Refus(format!("Une archive « {} » est déjà chez l'outil : Frogtend ne l'écrase jamais. Rien n'est installé.", p.nom))));
    }
    let taille = std::fs::metadata(archive)?.len();
    if dossier_existant(&dossier).and_then(|x| crate::jeux_pc::place_libre(&x)).is_some_and(|l| taille > l) {
        return Err(code("disque_plein", Erreur::Disque("Pas assez de place sur le disque pour ce mod.".into())));
    }
    m.etat = "en_cours".into();
    m.archive_deposee = Some(ArchiveDeposee {
        outil: p.outil.clone(),
        dossier_outil: p.dossier_outil.to_string_lossy().to_string(),
        racine: p.racine.clone(),
        chemin: p.chemin(),
        nom: p.nom.clone(),
        sha256: sha.to_ascii_lowercase(),
    });
    ecrire_manifeste(garde, &m)?;
    let defaire = |posee: bool| {
        if posee && crate::sauvegarde::empreinte(&dest).is_ok_and(|x| x.eq_ignore_ascii_case(sha)) {
            let _ = std::fs::remove_file(&dest);
        }
        let _ = std::fs::remove_file(garde.join(format!("{}.json", m.cle)));
    };
    if let Err(e) = std::fs::create_dir_all(&dossier) {
        defaire(false);
        return Err(e.into());
    }
    // Écrit directement à sa place, créé NEUF (`create_new` : jamais par-dessus un fichier apparu entre-temps) ; un échec
    // ne retire que CE fichier, créé par Frogtend.
    let cree = match std::fs::OpenOptions::new().write(true).create_new(true).open(&dest) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            defaire(false);
            return Err(code("ne_jamais_ecraser", Erreur::Refus("Une archive du même nom est apparue chez l'outil : Frogtend ne l'écrase pas. Rien n'est installé.".into())));
        }
        Err(e) => {
            defaire(false);
            return Err(e.into());
        }
    };
    let copie = (|| -> std::io::Result<()> {
        let mut sortie = cree;
        std::io::copy(&mut std::fs::File::open(archive)?, &mut sortie)?;
        sortie.sync_all()
    })();
    if let Err(e) = copie {
        let _ = std::fs::remove_file(&dest);
        defaire(false);
        return Err(e.into());
    }
    // Vérifier le résultat, pas le retour : l'archive posée est bien celle du plan.
    match crate::sauvegarde::empreinte(&dest) {
        Ok(x) if x.eq_ignore_ascii_case(sha) => {}
        _ => {
            let _ = std::fs::remove_file(&dest);
            let _ = std::fs::remove_file(garde.join(format!("{}.json", m.cle)));
            return Err(code("sha_different", Erreur::Disque("L'archive déposée n'est pas identique à celle de Firehouse : elle est retirée. Rien n'est installé.".into())));
        }
    }
    m.etat = "installe".into();
    if let Err(e) = ecrire_manifeste(garde, &m) {
        defaire(true);
        return Err(e);
    }
    let entree = EntreeDepot { outil: p.outil.clone(), garde: garde.to_string_lossy().to_string(), cle: m.cle.clone(), chemin: p.chemin() };
    if let Err(e) = noter_depot(op, &entree) {
        defaire(true);
        return Err(e);
    }
    Ok(Bilan { ajoutes: 1, remplaces: 0, identiques: 0 })
}

/// M3b : ce que le retrait d'un mod déposé chez un outil a fait.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RetraitDepot {
    /// L'archive avait changé depuis le dépôt : GARDÉE telle quelle (rien n'y est touché).
    pub archive_changee: bool,
    /// L'archive n'était déjà plus là (retirée dans l'outil) : rien à retirer.
    pub archive_absente: bool,
}

/// M3b : retire un mod DÉPOSÉ chez un outil (Fluffy) — SEULEMENT après le oui de la personne à « As-tu désactivé « X »
/// dans Fluffy ? » (`desactive_confirme`), jamais seul. Le dossier de l'outil doit être celui de la pose (dossier des
/// outils déplacé depuis : refus) ; l'archive n'est retirée que si son empreinte est inchangée (changée : gardée, dit) ;
/// rien d'autre n'est touché chez l'outil (`installed.ini`, ses sauvegardes, les autres archives).
pub fn desinstaller_depot(garde: &Path, op: &OutilsPc, cle: &str, desactive_confirme: bool) -> Resultat<RetraitDepot> {
    let _verrou = VERROU_OUTILS_PC.lock().unwrap_or_else(|e| e.into_inner());
    let m = installes_dans(garde).into_iter().find(|m| m.cle == cle).ok_or_else(|| Erreur::Introuvable("Ce mod n'est pas installé dans ce jeu.".into()))?;
    let a = m.archive_deposee.clone().ok_or_else(|| Erreur::Refus("Ce mod n'a pas été confié à un gestionnaire de mods.".into()))?;
    if !desactive_confirme {
        return Err(Erreur::Refus("Désactive d'abord ce mod dans le gestionnaire de mods, puis confirme-le : rien n'est retiré.".into()));
    }
    let actuel = op.dossier_de(&a.outil)?;
    if !meme_dossier(Path::new(&a.dossier_outil), &actuel) {
        return Err(Erreur::Refus("Le dossier des outils de mods a changé depuis le dépôt de ce mod : Frogtend n'y touche pas. Rien n'est retiré.".into()));
    }
    let dest = actuel.join(&a.chemin);
    if crate::garde::lien_entre(&actuel, &dest) || crate::garde::est_un_lien(&dest) {
        return Err(Erreur::Refus("Le dossier de l'outil passe par un lien : Frogtend n'y touche pas. Rien n'est retiré.".into()));
    }
    let mut r = RetraitDepot::default();
    match std::fs::symlink_metadata(&dest) {
        Err(_) => r.archive_absente = true,
        Ok(x) if !x.is_file() || crate::nuage_steam::en_ligne_seulement(&x) => r.archive_changee = true,
        Ok(x) if x.permissions().readonly() => {
            return Err(code("lecture_seule", Erreur::Refus("L'archive déposée est en lecture seule : rien n'est retiré.".into())));
        }
        Ok(_) => {
            if crate::sauvegarde::empreinte(&dest)?.eq_ignore_ascii_case(&a.sha256) {
                std::fs::remove_file(&dest)?;
            } else {
                r.archive_changee = true;
            }
        }
    }
    std::fs::remove_file(garde.join(format!("{}.json", m.cle)))?;
    oublier_depot(op, &m.cle);
    Ok(r)
}

/// M3b : au plus ces octets lus d'un `installed.ini` de Fluffy (format non documenté : un INDICE seulement).
pub const INSTALLED_INI_MAX: u64 = 1024 * 1024;

/// M3b : « Fluffy semble encore l'avoir activé » — le nom de l'archive (ou son nom sans extension) apparaît dans un
/// `installed.ini` de Fluffy (`<racine>/installed.ini` ou `<racine>/Mods/installed.ini`, format NON documenté). Lecture
/// plafonnée, jamais une preuve, JAMAIS écrit. Un fichier absent, démesuré, en ligne seulement ou par un lien : pas
/// d'indice.
pub fn indice_encore_active(a: &ArchiveDeposee) -> bool {
    let dossier = Path::new(&a.dossier_outil);
    let tige = a.nom.rsplit_once('.').map(|(t, _)| t).unwrap_or(&a.nom).to_lowercase();
    let nom = a.nom.to_lowercase();
    for rel in [format!("{}/installed.ini", a.racine), format!("{}/Mods/installed.ini", a.racine)] {
        let f = dossier.join(&rel);
        if crate::garde::lien_entre(dossier, &f) {
            continue;
        }
        let Ok(m) = std::fs::symlink_metadata(&f) else { continue };
        if !m.is_file() || m.len() > INSTALLED_INI_MAX || crate::nuage_steam::en_ligne_seulement(&m) {
            continue;
        }
        let Ok(o) = std::fs::read(&f) else { continue };
        // UTF-16 (BOM) ou texte 8 bits : les deux lus, sans casse.
        let texte = if o.starts_with(&[0xff, 0xfe]) {
            String::from_utf16_lossy(&o[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())
        } else {
            String::from_utf8_lossy(&o).to_string()
        }
        .to_lowercase();
        if texte.contains(&nom) || (tige.len() >= 3 && texte.contains(&tige)) {
            return true;
        }
    }
    false
}

/// M3b : retire un outil de portée `pc` (Fluffy) — refusé tant qu'un mod lui est confié (tous les jeux) ; le dossier de
/// l'outil doit être celui de la pose (déplacé : refus). Seuls les fichiers de ses règles partent (ceux modifiés depuis
/// sont gardés et copiés à l'abri) ; jamais `Games/` ni son état (`config.cfg`, `GameInfo.bin`) : son dossier est laissé.
pub fn desinstaller_outil_pc(op: &OutilsPc, cle: &str) -> Resultat<Retrait> {
    let _verrou = VERROU_OUTILS_PC.lock().unwrap_or_else(|e| e.into_inner());
    let m = outil_pose(&op.garde, cle).ok_or_else(|| Erreur::Introuvable("Cet outil n'est pas installé sur ce PC.".into()))?;
    let actuel = op.dossier_de(cle)?;
    let note = m.dossier_outil.clone().ok_or_else(|| Erreur::Refus("Frogtend ne sait plus où cet outil a été installé : rien n'est retiré.".into()))?;
    if !meme_dossier(Path::new(&note), &actuel) {
        return Err(Erreur::Refus("Le dossier des outils de mods a changé depuis l'installation de cet outil : Frogtend n'y touche pas. Rien n'est retiré.".into()));
    }
    if !depots_illisibles(op).is_empty() {
        return Err(Erreur::Refus(REGISTRE_ABIME.into()));
    }
    if depots_actifs(op, cle, &actuel) > 0 {
        return Err(Erreur::Refus(OUTIL_PC_UTILISE.into()));
    }
    if m.fichiers.iter().any(|p| protege_par_l_outil(cle, &p.chemin)) {
        return Err(Erreur::Refus("Le manifeste de cet outil vise ses réglages ou ses mods : Frogtend ne le retire pas. Rien n'est retiré.".into()));
    }
    desinstaller_racines_avec(&Racines::seulement_jeu(&actuel), &op.garde, &m.cle, false, true)
}

/// M3b : les gardes de mise à jour d'outils de portée `pc` laissées par une coupure (`<clé>-maj-<n>/`), comme
/// `reprendre_mises_a_jour_abandonnees`, chacune remise dans le dossier de SON outil (lu dans son manifeste mis de côté).
/// Rend les clés dont la remise a échoué (à journaliser).
/// Prend le verrou des outils du PC s'il est libre ; pris (une pose ou un retrait en cours) : rien n'est fait cette fois.
pub fn reprendre_mises_a_jour_pc(op: &OutilsPc) -> Vec<String> {
    match VERROU_OUTILS_PC.try_lock() {
        Ok(_verrou) => reprendre_mises_a_jour_pc_sans_verrou(op),
        Err(std::sync::TryLockError::Poisoned(e)) => {
            let _verrou = e.into_inner();
            reprendre_mises_a_jour_pc_sans_verrou(op)
        }
        Err(std::sync::TryLockError::WouldBlock) => Vec::new(),
    }
}

/// `reprendre_mises_a_jour_pc`, pour qui TIENT déjà le verrou des outils du PC (la pose). Une nouvelle version posée en
/// entier dont la copie de l'ancienne est restée (coupure entre la pose et la fusion) : la fusion est refaite (elle ne
/// change rien si elle était faite) AVANT d'effacer la copie.
fn reprendre_mises_a_jour_pc_sans_verrou(op: &OutilsPc) -> Vec<String> {
    let Ok(l) = std::fs::read_dir(&op.garde) else { return Vec::new() };
    let poses = installes_dans(&op.garde);
    let mut echecs = Vec::new();
    for e in l.flatten() {
        let nom = e.file_name().to_string_lossy().to_string();
        let Some((cle, n)) = nom.split_once("-maj-") else { continue };
        let sure = cle.len() == 16 && cle.chars().all(|c| c.is_ascii_hexdigit()) && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
        if !sure || !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        match poses.iter().find(|m| m.cle == cle) {
            Some(m) if m.etat == "installe" => match lire_manifeste_plafonne(&e.path().join("manifeste.json")) {
                Ok(ancien) if fusionner_mise_a_jour_pc(&op.garde, &m.cle, &ancien).is_ok() => {
                    let _ = std::fs::remove_dir_all(e.path());
                }
                _ => echecs.push(format!("{cle} fusion")),
            },
            Some(_) => {}
            None => {
                let dossier = lire_manifeste_plafonne(&e.path().join("manifeste.json")).ok().and_then(|m| m.outil).and_then(|o| op.dossier_de(&o.cle).ok());
                let remis = dossier.is_some_and(|d| remettre_ancien_outil(&Racines::seulement_jeu(&d), &op.garde, &e.path()).is_ok());
                if !remis {
                    echecs.push(format!("{cle} remise"));
                }
            }
        }
    }
    echecs
}

/// M3a : une clé `ini_cle` résolue : `racine` est un nom de racine du savoir ou de base (B3), toujours une base de POSE
/// (jamais `AppData\Local`), le chemin revérifié.
pub fn ini_resolue(racines: &[RacineSavoir], ic: &crate::mods_outils::IniCle) -> Resultat<IniCible> {
    let r = racine_nommee(racines, &ic.racine).map_err(|_| refus_regles("un fichier de réglages dans un dossier inconnu"))?;
    if r.base == RACINE_OUTIL {
        return Err(refus_regles("un réglage dans le dossier d'un outil"));
    }
    if !base_de_pose(&r.base) {
        return Err(Erreur::Refus("Ce mod voudrait écrire un réglage dans « AppData » : Frogtend ne le fait pas. Rien n'est installé.".into()));
    }
    let complet = sous_racine(&r, &ic.chemin)?;
    if complet.is_empty() || !profondeur_sure(&r.base, &complet) || !chemin_relatif_sur(&r.base, &complet) {
        return Err(refus_regles("un fichier de réglages dangereux"));
    }
    Ok(IniCible { racine: r.base, chemin: complet, ic: ic.clone() })
}

/// M3c (contrat 1.63 lot 3, § G 2) : les API graphiques pour lesquelles un outil peut être posé selon le jeu
/// (`installation_selon {parametre: "api"}`) — jamais Vulkan ni OpenXR (couche dans le registre, administrateur).
pub const API_POSABLES: [&str; 3] = ["d3d9", "dxgi", "opengl"];

/// M3c : l'installation d'un outil pour CE jeu. Une installation ordinaire : telle quelle. `[installation_selon
/// {parametre: "api", installations: {d3d9|dxgi|opengl: [actions]}}]` (ReShade sans exécution) : la liste choisie par
/// `savoir.api_graphique` (absente, `null`, inconnue ou sans installation : refus clair), et seulement pour un jeu 64 bits
/// (en-tête PE de `savoir.exe` lu sans l'exécuter ; 32 bits ou illisible : refus clair).
pub fn installation_de_l_outil(o: &crate::nexus_relais::OutilNexus, savoir: &crate::nexus_relais::SavoirNexus, racines: &Racines) -> Resultat<Vec<Value>> {
    let [a] = o.installation.as_slice() else { return Ok(o.installation.clone()) };
    if a["action"].as_str() != Some("installation_selon") {
        return Ok(o.installation.clone());
    }
    let nom = o.nom.trim();
    if a["parametre"].as_str() != Some("api") {
        return Err(crate::mods_outils::pas_encore_gere("une installation d'outil selon un autre critère"));
    }
    let installations = a["installations"].as_object().ok_or_else(|| Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()))?;
    let api = match &savoir.api_graphique {
        Some(Value::String(x)) if !x.trim().is_empty() => x.trim(),
        _ => return Err(code("non_couvert", Erreur::Refus(format!("Firehouse ne sait pas encore comment ce jeu affiche ses images : « {nom} » ne peut pas y être ajouté. Rien n'est installé.")))),
    };
    let liste = installations
        .get(api)
        .filter(|_| API_POSABLES.contains(&api))
        .and_then(Value::as_array)
        .ok_or_else(|| code("non_couvert", Erreur::Refus(format!("« {nom} » ne sait pas encore s'ajouter à ce jeu (sa façon d'afficher les images n'est pas prise en charge). Rien n'est installé."))))?;
    // Le programme du jeu, lu sans l'exécuter : seulement un jeu 64 bits.
    let exe = exe_du_savoir(savoir).and_then(|(base, chemin)| {
        let b = racines.base_sure(&base).ok()?;
        let f = b.join(&chemin);
        (!crate::garde::lien_entre(b, &f)).then_some(f)
    });
    match exe.map(|f| crate::mods_outils::bits_du_programme(&f)) {
        Some(crate::mods_outils::Bits::Soixante4) => Ok(liste.clone()),
        Some(crate::mods_outils::Bits::Autre) => Err(code("non_couvert", Erreur::Refus(format!("{nom} n'est proposé que pour les jeux 64 bits : ce jeu ne l'est pas. Rien n'est installé.")))),
        _ => Err(code(
            "non_couvert",
            Erreur::Refus(format!("{nom} n'est proposé que pour les jeux 64 bits, et Frogtend n'a pas pu lire le programme du jeu pour le vérifier. Rien n'est installé.")),
        )),
    }
}

/// M3a : un outil prêt à poser — son `installation` (une action `poser_mod`, toutes ses règles vers la base `jeu` :
/// contrat 1.63 lot 1 ; M3c : suivie de clés `ini_cle`, résolues ici ; `installation_selon` choisie pour ce jeu), ses DLL
/// « proxy » contrôlées, son archive vérifiée (sha256 recalculé = `fichier.sha256`).
fn preparer_outil(racines: &Racines, garde: &Path, f: &OutilFourni, savoir: &crate::nexus_relais::SavoirNexus, sv: &SavoirVerifie) -> Resultat<(PoserMod, PathBuf, Vec<IniCible>, Vec<Pose>)> {
    use crate::nexus_relais::ActionPlan;
    let o = &f.outil;
    let interdits = &sv.ne_jamais_ecraser;
    if !o.sain() {
        return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
    }
    let installation = installation_de_l_outil(o, savoir, racines)?;
    let actions = crate::nexus_relais::analyser_actions(&installation)?;
    // Contrat 1.79 C : jamais les deux LuaBackend ensemble (changer de boutique = retirer l'un, installer l'autre).
    crate::lua_kh::verifier_un_seul_chargeur(garde, &o.cle)?;
    let (mut regles, ini) = match actions.split_first() {
        Some((ActionPlan::PoserMod(p), reste)) => {
            let mut ini = Vec::new();
            for a in reste {
                match a {
                    ActionPlan::IniCle(ic) => ini.push(ini_resolue(&sv.racines, ic)?),
                    _ => return Err(crate::mods_outils::pas_encore_gere("une installation d'outil en plusieurs étapes")),
                }
            }
            (p.clone(), ini)
        }
        None => return Err(crate::mods_outils::pas_encore_gere("un outil sans installation décrite")),
        _ => return Err(crate::mods_outils::pas_encore_gere("une installation d'outil en plusieurs étapes")),
    };
    // Avenant UE4SS (29/12) : une règle vers le dossier du jeu ou vers une racine NOMMÉE du savoir de base `jeu`
    // (`ue_binaires` = `{projet}/Binaries/Win64`) ; toute autre base : pas encore géré.
    if regles.regles.iter().any(|r| r.vers_racine != RACINE_JEU && racine_nommee(&sv.racines, &r.vers_racine).map(|x| x.base != RACINE_JEU).unwrap_or(true)) {
        return Err(crate::mods_outils::pas_encore_gere("un outil posé hors du dossier du jeu"));
    }
    let archive = f.archive.clone().ok_or_else(|| Erreur::Refus(format!("L'archive de « {} » n'est pas sur le PC : rien n'est installé.", o.nom)))?;
    let sha = empreinte_sure(&archive)?;
    if !sha.eq_ignore_ascii_case(&o.fichier.sha256) {
        return Err(code("sha_different", Erreur::Conflit("L'archive de l'outil n'est pas celle que Firehouse annonce : rien n'est installé. Réessaie.".into())));
    }
    let mut de_frogtend: Vec<String> = installes_dans(garde).into_iter().flat_map(|m| m.fichiers).filter(|p| p.racine == RACINE_JEU).map(|p| p.chemin).collect();
    // Un outil n'AJOUTE que des fichiers : jamais un fichier déjà dans le jeu (sauf ceux de sa version posée, retirés
    // avant par sa mise à jour), jamais un fichier protégé par le savoir.
    let entrees = lister(&archive)?;
    let cibles = plan_regles(&entrees, &sv.racines, &regles)?;
    // Avenant UE4SS : les fichiers que l'archive DOIT contenir (sinon : ce n'est pas l'outil annoncé).
    if o.requis.iter().any(|r| !entrees.iter().any(|e| e.chemin.eq_ignore_ascii_case(r))) {
        return Err(Erreur::Refus(format!("L'archive de « {} » ne contient pas ce que Firehouse annonce : rien n'est installé.", o.nom.trim())));
    }
    // Contrat 1.79 C (F.6-3) : un fichier de LuaBackend déjà là et IDENTIQUE à l'entrée de l'archive est ADOPTÉ (jamais
    // réécrit) — AVANT les contrôles des DLL « proxy » et du « fichier déjà là », qui le refuseraient sinon ; un autre
    // contenu fait refuser l'outil.
    // Les fichiers que CET outil a déjà adoptés (sa mise à jour) sont revus contre la nouvelle archive.
    let adoptes_siens: Vec<String> = outil_pose(garde, &o.cle).map(|m| m.fichiers.into_iter().filter(|p| p.sorte == crate::lua_kh::SORTE_ADOPTE).map(|p| p.chemin).collect()).unwrap_or_default();
    let adoption = crate::lua_kh::adopter(&o.cle, &racines.jeu, garde, &archive, &cibles, &de_frogtend, &adoptes_siens)?;
    let cibles: Vec<Cible> = cibles.into_iter().filter(|c| !adoption.adopte(c)).collect();
    de_frogtend.extend(adoption.chemins.iter().cloned());
    regles.ignorer.extend(adoption.ignorer.iter().cloned());
    // Avenant UE4SS : un autre exemplaire de l'outil déjà là (posé à la main ou par un autre gestionnaire) — jamais
    // remplacé ni doublé. Un lieu illisible : refus.
    for l in &o.refuser_si_present {
        let lieu = serde_json::json!({"racine": l.racine, "chemin": l.chemin});
        let Some((base, rel)) = lieu_du_savoir(&sv.racines, &lieu) else {
            return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
        };
        let racine = racines.base_sure(&base)?;
        let present = std::fs::symlink_metadata(racine.join(&rel)).is_ok();
        let prefixe = format!("{}/", rel.to_lowercase());
        // S9 : « de nous » = seulement les fichiers posés par CET outil (jamais ceux d'un autre mod ou outil).
        let siens_ici: Vec<String> = outil_pose(garde, &o.cle).map(|m| m.fichiers.into_iter().filter(|p| p.racine == RACINE_JEU).map(|p| p.chemin).collect()).unwrap_or_default();
        // Contrat 1.79 C : un fichier ADOPTÉ à l'instant (identique à celui de l'outil) est le sien aussi.
        let de_nous = base == RACINE_JEU && siens_ici.iter().chain(adoption.chemins.iter()).any(|f| f.eq_ignore_ascii_case(&rel) || f.to_lowercase().starts_with(&prefixe));
        if present && !de_nous {
            return Err(code("chargeur_en_conflit", Erreur::Refus(format!("Il y a déjà un « {} » dans ce jeu, installé sans Frogtend : Frogtend n'en pose pas un deuxième. Rien n'est installé.", o.nom.trim()))));
        }
    }
    let chemins_cibles: Vec<String> = cibles.iter().filter(|c| c.racine == RACINE_JEU).map(|c| c.chemin.clone()).collect();
    crate::mods_outils::verifier_dll_proxy_cibles(&racines.jeu, &o.dll_proxy, &chemins_cibles, &de_frogtend)?;
    verifier_ne_jamais_ecraser(&cibles, interdits)?;
    let siens: Vec<String> = outil_pose(garde, &o.cle).map(|m| m.fichiers.into_iter().map(|p| p.chemin.to_lowercase()).collect()).unwrap_or_default();
    for c in &cibles {
        if std::fs::symlink_metadata(racines.jeu.join(&c.chemin)).is_ok() && !siens.contains(&c.chemin.to_lowercase()) {
            return Err(code("ne_jamais_ecraser", Erreur::Refus(OUTIL_REMPLACERAIT.into())));
        }
    }
    Ok((regles, archive, ini, adoption.poses))
}

/// MS1 : un mod nécessaire dit à l'écran — « « Nom » », ou sans nom « un autre mod (son nom n'est pas connu) » : jamais
/// son numéro.
pub fn nom_ou_autre_mod(nom: Option<&str>) -> String {
    match nom.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => format!("« {n} »"),
        None => "un autre mod (son nom n'est pas connu)".into(),
    }
}

/// MS1 (k, Seb 13/12) : le texte `sauvegardes` du savoir à noter au manifeste d'un mod de Nexus — aucun pour un PRESET
/// ReShade (`preset_reshade` du plan), qui ne touche pas aux parties ; celui du savoir sinon. Un preset posé AVANT ce lot
/// garde le texte noté (son retrait le dit encore) : jamais deviné après coup, en attendant le besoin 88 de Firehouse.
pub fn sauvegardes_a_noter(savoir: &crate::nexus_relais::SavoirNexus, plan: &crate::nexus_relais::PlanNexus) -> Option<String> {
    if plan.preset_reshade.as_ref().is_some_and(|x| !x.is_null()) {
        return None;
    }
    savoir.sauvegardes.clone()
}

/// M3c : un autre preset ReShade est déjà choisi pour ce jeu (un seul à la fois).
pub const PRESET_DEJA_CHOISI: &str = "Un autre preset est déjà choisi pour ce jeu : retire-le d'abord. Rien n'est installé.";

/// M3c : un plan de PRESET dont une clé (`PresetPath`) est déjà posée dans ce jeu par un autre mod, avec une AUTRE valeur
/// (dit au plan, avant toute question et tout téléchargement ; la pose le revérifie). Racine comparée par son nom de base.
pub fn preset_deja_choisi(garde: &Path, plan: &crate::nexus_relais::PlanNexus) -> bool {
    if !plan.preset_reshade.as_ref().is_some_and(|x| !x.is_null()) {
        return false;
    }
    let Ok(actions) = crate::nexus_relais::analyser_actions(&plan.actions) else { return false };
    let deja = installes_dans(garde);
    actions.iter().any(|a| match a {
        crate::nexus_relais::ActionPlan::IniCle(ic) => {
            deja.iter().flat_map(|m| m.ini.iter()).any(|x| meme_cle(x, &ic.racine, &ic.chemin, ic.section.as_deref(), &ic.cle) && x.valeur_posee != ic.valeur)
        }
        _ => false,
    })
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
    ini: &[IniCible],
    ini_herite: &[crate::mods_outils::IniPosee],
    adoptes: &[Pose],
    d: &DemandeNexus,
    interdits: &[(String, String)],
    racines_savoir: &[RacineSavoir],
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    let infos = InfosPose {
        ini_herite: ini_herite.to_vec(),
        cle: crate::mods_outils::cle_manifeste_outil(&o.cle),
        mod_nom: o.nom.trim().chars().take(200).collect(),
        fichier: o.fichier.nom_d_origine.trim().chars().take(260).collect(),
        depot: format!("outil/{}", o.cle),
        tag: o.revision.clone(),
        sha256_archive: o.fichier.sha256.to_ascii_lowercase(),
        quand: d.quand.clone(),
        steam_buildid: d.steam_buildid.clone(),
        version_epic: d.version_epic.clone(),
        version_jeu: d.version_jeu.clone(),
        // Le jeu de Nexus (pour le retour de pose d'un retrait) ; jamais de `mod_id` : un outil n'est pas un mod posé.
        domaine: Some(d.domaine.clone()),
        outil: Some(crate::mods_outils::OutilPose {
            cle: o.cle.clone(),
            nom: o.nom.trim().chars().take(200).collect(),
            version: o.version.trim().chars().take(100).collect(),
            revision: o.revision.clone(),
            sha256: o.fichier.sha256.to_ascii_lowercase(),
            portee: "jeu".into(),
            requiert: o.requiert.clone(),
        }),
        // M3c : les réglages de l'outil (ReShade.ini), notés à SON manifeste (retirés avec lui).
        ini: ini.to_vec(),
        ..Default::default()
    };
    let controles = Controles { ne_jamais_ecraser: interdits.to_vec(), seulement_des_ajouts: true, ..Default::default() };
    if adoptes.is_empty() {
        return installer_regles_controlees(racines, garde, archive, DECOMPRESSE_MAX, racines_savoir, regles, None, &infos, &controles, progres);
    }
    // Contrat 1.79 C : des fichiers ADOPTÉS (déjà là, identiques) — notés `adopte` au manifeste, jamais écrits. Tout
    // adopté : le manifeste seul. Sinon les autres sont posés, puis les adoptés notés (un échec défait l'outil).
    let reste = lister(archive)?.iter().any(|e| !regles.ignorer.iter().any(|m| couvre(m, &e.chemin).is_some()));
    if !reste {
        // Tout adopté : un seul manifeste, ses fichiers adoptés dedans (relus juste avant).
        if installes_dans(garde).iter().any(|m| m.cle == infos.cle) {
            return Err(Erreur::Refus("Ce mod est déjà installé.".into()));
        }
        crate::lua_kh::adoptes_intacts(&racines.jeu, adoptes)?;
        let m = Manifeste {
            cle: infos.cle.clone(),
            mod_nom: infos.mod_nom.clone(),
            fichier: infos.fichier.clone(),
            depot: infos.depot.clone(),
            tag: infos.tag.clone(),
            sha256_archive: infos.sha256_archive.clone(),
            pose_le: infos.quand.clone(),
            etat: "installe".into(),
            steam_buildid: infos.steam_buildid.clone(),
            version_epic: infos.version_epic.clone(),
            version_jeu: infos.version_jeu.clone(),
            domaine: infos.domaine.clone(),
            outil: infos.outil.clone(),
            fichiers: adoptes.to_vec(),
            ..Default::default()
        };
        ecrire_manifeste(garde, &m)?;
        return Ok(Bilan::default());
    }
    let bilan = installer_regles_controlees(racines, garde, archive, DECOMPRESSE_MAX, racines_savoir, regles, None, &infos, &controles, progres)?;
    // Les adoptés relus JUSTE avant d'être notés : changés entre-temps, l'outil est défait.
    let notes = crate::lua_kh::adoptes_intacts(&racines.jeu, adoptes).and_then(|_| modifier_manifeste(garde, &infos.cle, |m| m.fichiers.extend(adoptes.iter().cloned())));
    if let Err(e) = notes {
        let _ = desinstaller_racines_avec(racines, garde, &infos.cle, false, true);
        return Err(e);
    }
    Ok(bilan)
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
    // Lot 1.77 (I4) : les fichiers que l'outil réécrit lui-même, ou qu'un mod a réglés, ne bloquent pas sa mise à jour.
    let m = &actualiser_fichiers_libres(racines, garde, m)?;
    let refus = || Erreur::Refus("L'outil déjà posé a été modifié depuis : Frogtend ne le met pas à jour. Rien n'est installé.".into());
    for p in &m.fichiers {
        // Contrat 1.79 C : un fichier ADOPTÉ n'est ni contrôlé, ni copié, ni retiré : il reste en place.
        if p.sorte == crate::lua_kh::SORTE_ADOPTE {
            continue;
        }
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
        for p in m.fichiers.iter().filter(|p| p.sorte != crate::lua_kh::SORTE_ADOPTE) {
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
fn remettre_ancien_outil(racines: &Racines, garde: &Path, dossier: &Path) -> Resultat<usize> {
    let m = lire_manifeste_plafonne(&dossier.join("manifeste.json"))?;
    if !manifeste_sain(&m, &format!("{}.json", m.cle)) || m.outil.is_none() {
        return Err(Erreur::Disque("La garde de mise à jour de l'outil est illisible : elle est laissée telle quelle.".into()));
    }
    // M3c : ses réglages (ReShade.ini), retirés avec lui, calculés À BLANC d'abord (liens, lecture seule : refus avant de
    // remettre le moindre fichier).
    let remise = preparer_remise_reglages(racines, &m.ini)?;
    for p in &m.fichiers {
        // Contrat 1.79 C : un fichier ADOPTÉ n'a jamais quitté le jeu ; jamais réécrit.
        if p.sorte == crate::lua_kh::SORTE_ADOPTE {
            continue;
        }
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
    appliquer_remise_reglages(&remise, &garde.join(&m.cle))?;
    ecrire_manifeste(garde, &m)?;
    std::fs::remove_dir_all(dossier)?;
    Ok(remise.laissees)
}

/// M3c : la remise des clés d'un outil, calculée à blanc : par fichier, son empreinte lue et ses nouveaux octets.
struct RemiseReglages {
    fichiers: Vec<(PathBuf, Option<String>, Vec<u8>)>,
    /// Les clés laissées telles quelles (changées par la personne depuis, ou fichier absent à ne pas créer).
    laissees: usize,
}

/// M3c : remet les clés posées par un outil (après un retrait pour sa mise à jour qui a échoué), calculé À BLANC. Une clé
/// n'est posée que si elle est absente ou vaut encore sa valeur d'avant ; une autre valeur (celle de la personne) est
/// laissée et comptée ; un fichier absent est recréé seulement si `si_absent` était `creer` (avec le BOM noté à la pose).
/// Jamais par un lien ; un fichier en lecture seule : refus (rien n'est remis).
fn preparer_remise_reglages(racines: &Racines, ini: &[crate::mods_outils::IniPosee]) -> Resultat<RemiseReglages> {
    let mut courants: Vec<(PathBuf, Option<String>, Option<Vec<u8>>, bool)> = Vec::new();
    let mut laissees = 0;
    for p in ini {
        let b = racines.base_sure(&p.racine)?;
        let f = b.join(&p.chemin);
        if crate::garde::lien_entre(b, &f) || crate::garde::est_un_lien(&f) || crate::mods_vortex::liens(&f).is_some_and(|n| n >= 2) {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil passe par un lien : Frogtend n'y touche pas.".into()));
        }
        if std::fs::metadata(&f).is_ok_and(|x| x.permissions().readonly()) {
            return Err(code("lecture_seule", Erreur::Refus("Le fichier de réglages de l'outil est en lecture seule : Frogtend n'y touche pas.".into())));
        }
        let k = match courants.iter().position(|(x, ..)| *x == f) {
            Some(k) => k,
            None => {
                let o = crate::mods_outils::lire_ini(&f)?;
                courants.push((f.clone(), o.as_deref().map(sha_octets), o, false));
                courants.len() - 1
            }
        };
        let ic = crate::mods_outils::IniCle {
            racine: p.racine.clone(),
            chemin: p.chemin.clone(),
            cle: p.cle.clone(),
            valeur: p.valeur_posee.clone(),
            separateur: p.separateur.clone(),
            creer_si_absent: p.creer_si_absent.unwrap_or(true),
            section: p.section.clone(),
            bom: p.bom,
        };
        let Ok(c) = crate::mods_outils::ini_calculer(courants[k].2.as_deref(), &ic) else {
            laissees += 1;
            continue;
        };
        // Présente avec une autre valeur que celle d'avant (la personne l'a changée) : laissée.
        if c.valeur_avant.is_some() && c.valeur_avant != p.valeur_avant && c.valeur_avant.as_deref() != Some(p.valeur_posee.as_str()) {
            laissees += 1;
            continue;
        }
        if let Some(o) = c.octets {
            courants[k].2 = Some(o);
            courants[k].3 = true;
        }
    }
    let fichiers = courants.into_iter().filter_map(|(f, sha, o, change)| if change { o.map(|o| (f, sha, o)) } else { None }).collect();
    Ok(RemiseReglages { fichiers, laissees })
}

/// M3c : applique une remise calculée à blanc : chaque fichier seulement s'il n'a pas changé depuis (sinon refus) ; une
/// copie de ce qu'il contenait est gardée AVANT d'écrire (`<travail>/ini/remise-<n>`).
fn appliquer_remise_reglages(r: &RemiseReglages, travail: &Path) -> Resultat<()> {
    for (n, (f, sha, o)) in r.fichiers.iter().enumerate() {
        let actuel = crate::mods_outils::lire_ini(f)?;
        if actuel.as_deref().map(sha_octets) != *sha {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil a changé pendant la remise (le jeu est-il ouvert ?) : il n'est pas touché.".into()));
        }
        if let Some(a) = &actuel {
            let copie = travail.join("ini").join(format!("remise-{n}"));
            if let Some(p) = copie.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::write(&copie, a)?;
        }
        crate::mods_activation::ecrire(f, o)?;
    }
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
    installer_plan_nexus_avec_lanceur(racines, garde, archive, savoir, plan, d, suivi, &crate::mods_construction::LanceurReel, progres)
}

/// Lot 1.77 : `installer_plan_nexus_complet`, avec le lanceur de l'outil à lancer (`executer_outil`) — simulé dans les
/// tests, jamais un vrai programme.
#[allow(clippy::too_many_arguments)]
pub fn installer_plan_nexus_avec_lanceur(
    racines: &Racines,
    garde: &Path,
    archive: &Path,
    savoir: &crate::nexus_relais::SavoirNexus,
    plan: &crate::nexus_relais::PlanNexus,
    d: &DemandeNexus,
    suivi: &mut SuiviPose,
    lanceur: &dyn crate::mods_construction::LanceurOutil,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    // M3b : une seule opération à la fois touche aux outils du PC (pose, dépôt, retrait), tous jeux confondus.
    let _verrou = VERROU_OUTILS_PC.lock().unwrap_or_else(|e| e.into_inner());
    let (r, code) = avec_code(|| installer_plan_nexus_interne(racines, garde, archive, savoir, plan, d, suivi, lanceur, progres));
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
    lanceur: &dyn crate::mods_construction::LanceurOutil,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<Bilan> {
    use crate::nexus_relais::ActionPlan;
    // Une mise à jour d'outil abandonnée par une coupure : remise d'abord (ses échecs sont dits au journal).
    suivi.echecs_defaite.extend(reprendre_mises_a_jour_abandonnees(racines, garde));
    // Lot 1.77 : une construction (BodySlide) interrompue par une coupure : défaite d'abord, depuis ses copies.
    suivi.echecs_defaite.extend(reprendre_constructions_abandonnees(racines, garde));
    // M3b : de même pour les outils installés pour tout le PC (Fluffy), chacun dans son dossier.
    if let Some(op) = &d.outils_pc {
        suivi.echecs_defaite.extend(reprendre_mises_a_jour_pc_sans_verrou(op));
    }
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
    let meme_mod = match d.mod_local.as_deref() {
        Some(l) => crate::nexus_relais::mod_local_valable(l) && plan.mod_local.as_deref() == Some(l) && plan.mod_id.is_none() && plan.file_id.is_none(),
        None => plan.mod_id == Some(d.mod_id) && plan.file_id == Some(d.file_id) && plan.mod_local.is_none(),
    };
    if plan.jeu.as_deref() != Some(d.domaine.as_str()) || !meme_mod {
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
    // M3a + M3b : le gestionnaire du jeu (`frogtend` ou `fluffy` ; un autre : seulement des outils) ; les gestes à la
    // main, lisibles.
    verifier_gestionnaire(savoir, actions.iter().all(|a| matches!(a, ActionPlan::InstallerOutil(_))))?;
    let gestionnaire = gestionnaire_du_savoir(savoir)?;
    let a_activer = crate::nexus_relais::gestes_a_la_main(&plan.a_la_main)?;
    let mut poses: Vec<&PoserMod> = Vec::new();
    let mut deposes: Vec<(&str, &str)> = Vec::new();
    let mut valeurs: Vec<String> = Vec::new();
    let mut manquants: Vec<String> = Vec::new();
    let mut outils_requis: Vec<String> = Vec::new();
    let mut ini: Vec<IniCible> = Vec::new();
    let mut a_lancer: Vec<&crate::mods_outils::ExecuterOutil> = Vec::new();
    let mut xmls: Vec<&crate::mods_xml::XmlValeur> = Vec::new();
    for a in &actions {
        match a {
            ActionPlan::InstallerPrerequis { mod_id, facultatif, .. } => {
                // MS3a (contrat 1.70 § 2.3) : un prérequis FACULTATIF que la personne n'a pas coché : le plan reste valable
                // sans lui (même révision) ; un REQUIS non posé refuse toujours la pose.
                if !*facultatif && !d.prerequis_poses.contains(mod_id) {
                    // MS1 : le NOM seulement (jamais « mod 2380 » à l'écran) ; sans nom : une tournure sans numéro.
                    manquants.push(nom_ou_autre_mod(d.noms_prerequis.get(mod_id).map(String::as_str)));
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
            ActionPlan::DeposerArchive { vers_racine, vers } => deposes.push((vers_racine.as_str(), vers.as_str())),
            // M5a : un trainer ne passe jamais par la pose d'un mod (son lancement est à part).
            ActionPlan::OutilACote(_) => return Err(crate::mods_outils::pas_encore_gere("un programme à lancer à côté du jeu dans un mod")),
            // Lot 1.77 : un outil à lancer pendant la pose (BodySlide), et ses réglages XML.
            ActionPlan::ExecuterOutil(x) => a_lancer.push(x),
            ActionPlan::XmlValeur(x) => xmls.push(x),
        }
    }
    if a_lancer.len() > 1 {
        return Err(crate::mods_outils::pas_encore_gere("plusieurs outils à lancer pour un même mod"));
    }
    if !manquants.is_empty() {
        return Err(code("prerequis_refuse", Erreur::Refus(format!("Ce mod a besoin d'abord de : {}. Pose-le{} avant : rien n'est installé.", manquants.join(", "), if manquants.len() > 1 { "s" } else { "" }))));
    }
    // M3b : jamais deux poseurs sur un même jeu. Sous Fluffy, Frogtend ne pose RIEN dans le jeu (seulement des outils et
    // le dépôt de l'archive) ; sous Frogtend, rien n'est déposé chez un outil.
    match gestionnaire {
        Gestionnaire::Fluffy => {
            if !poses.is_empty() || !ini.is_empty() || !valeurs.is_empty() || !a_lancer.is_empty() || !xmls.is_empty() {
                return Err(Erreur::Refus("Les mods de ce jeu passent par Fluffy Mod Manager : Frogtend ne pose rien lui-même dans le jeu. Rien n'est installé.".into()));
            }
            if deposes.len() != 1 {
                return Err(refus_regles(if deposes.is_empty() { "rien à déposer" } else { "plusieurs dépôts" }));
            }
            // FOMOD sous Fluffy : avec options → refusé (Firehouse le refuse déjà : refus prudent ici aussi).
            if plan.fomod.as_ref().is_some_and(|f| !f.etapes.is_empty()) {
                return Err(Erreur::Refus("Ce mod propose des options d'installation : confié à Fluffy, Frogtend ne sait pas les choisir. Rien n'est installé.".into()));
            }
        }
        Gestionnaire::Frogtend => {
            if !deposes.is_empty() {
                return Err(Erreur::Refus("Ce mod devrait être confié à un gestionnaire de mods, mais Frogtend pose lui-même les mods de ce jeu : rien n'est installé.".into()));
            }
        }
    }
    verifier_meme_voie(garde, gestionnaire)?;
    let regles: Option<&PoserMod> = match gestionnaire {
        Gestionnaire::Fluffy => None,
        Gestionnaire::Frogtend => match poses.as_slice() {
            [r] => Some(*r),
            _ => return Err(refus_regles(if poses.is_empty() { "rien à poser" } else { "plusieurs poses" })),
        },
    };
    // M3a + M3b : chaque outil exigé est dans le registre (clé inconnue : mod refusé) ; ce qu'il faut en faire (dans la
    // garde du jeu, ou dans celle des outils du PC).
    let mut a_faire: Vec<(&OutilFourni, BesoinOutil)> = Vec::new();
    for c in &outils_requis {
        let f = d
            .outils
            .iter()
            .find(|f| f.outil.cle == *c && f.outil.sain())
            .ok_or_else(|| Erreur::Refus("Ce mod demande un outil que Firehouse ne décrit pas (ou plus) : rien n'est installé.".into()))?;
        let g = garde_de_l_outil(&f.outil, garde, d.outils_pc.as_ref())?;
        let b = besoin_outil(g, &f.outil, d.outils_maj.contains(c))?;
        a_faire.push((f, b));
    }
    // M3c (contrat 1.63 lot 3b, § H) : un outil à poser n'arrive jamais sans ceux qu'il requiert — déjà posés par Frogtend,
    // ou posés AVANT lui par ce même plan (un paquet d'effets après les effets standards).
    for (k, (f, b)) in a_faire.iter().enumerate() {
        if *b == BesoinOutil::Rien {
            continue;
        }
        for r in &f.outil.requiert {
            let avant_lui = outils_requis[..k].contains(r);
            let deja = outil_pose(garde, r).is_some_and(|m| m.etat == "installe") || d.outils_pc.as_ref().is_some_and(|op| outil_pose(&op.garde, r).is_some_and(|m| m.etat == "installe"));
            if !avant_lui && !deja {
                suivi.outil_en_echec = Some(f.outil.cle.clone());
                return Err(code("non_couvert", Erreur::Refus(format!("« {} » a besoin d'un autre outil que ce mod n'installe pas : rien n'est installé.", f.outil.nom.trim()))));
            }
        }
    }
    // Lot 1.77 : l'outil à lancer et ses réglages XML, résolus AVANT de rien toucher (commande du registre, paramètres de
    // sa liste, dossier de l'outil, programme du jeu, dossier des données ; place des copies). Tout écart : plan refusé.
    let construction = match a_lancer.first() {
        Some(x) => Some(resoudre_construction(racines, garde, d, savoir, &sv, x, &outils_requis)?),
        None => None,
    };
    let xml_prevues = resoudre_xml(garde, &xmls, construction.as_ref(), d, &outils_requis, &sv)?;
    // S2 : un mod ne pose jamais de programme (`.dll`, `.exe`, `.asi`) dans le dossier d'un outil que Frogtend lance.
    if let Some(regles) = regles {
        let dossiers: Vec<String> = d
            .outils
            .iter()
            .filter(|f| !f.outil.commandes.is_empty())
            .filter_map(|f| f.outil.dossier.as_ref())
            .filter_map(|l| lieu_du_savoir(&sv.racines, &serde_json::json!({"racine": l.racine, "chemin": l.chemin})))
            .filter(|(b, _)| b == RACINE_JEU)
            .map(|(_, c)| format!("{}/", c.to_lowercase()))
            .collect();
        if !dossiers.is_empty() {
            let cibles = plan_regles(&lister_plafonne(archive, plafond_du_plan(plan))?, &sv.racines, regles)?;
            if cibles.iter().any(|c| c.racine == RACINE_JEU && est_un_programme(&c.chemin) && dossiers.iter().any(|p| c.chemin.to_lowercase().starts_with(p))) {
                return Err(Erreur::Refus("Ce mod voudrait poser un programme dans le dossier d'un outil que Frogtend lance : rien n'est installé.".into()));
            }
        }
    }
    if let Some(r) = construction.as_ref().and_then(|c| c.commande.reecrit.as_ref()) {
        let (mut octets, _) = crate::mods_construction::estimer_copies(&racines.jeu, r)?;
        // Les .nif/.tri que le mod lui-même va poser sous les dossiers réécrits seront copiés aussi.
        if let Some(regles) = regles {
            let cibles = plan_regles(&lister_plafonne(archive, plafond_du_plan(plan))?, &sv.racines, regles)?;
            octets = cibles.iter().filter(|c| c.racine == RACINE_JEU && r.couvre(&c.chemin)).fold(octets, |o, c| o.saturating_add(c.entree.taille));
        }
        if octets > crate::mods_construction::COPIES_MAX_OCTETS {
            return Err(Erreur::Refus(format!("{} Rien n'est installé.", crate::mods_construction::TROP_A_PROTEGER)));
        }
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
    let cle = cle_de_la_demande(d);
    if installes_dans(garde).iter().any(|m| m.cle == cle) {
        return Err(Erreur::Refus("Ce mod est déjà installé.".into()));
    }
    // M3b : le dépôt préparé AVANT le premier outil (racine, outil du plan, nom d'origine, rien du même nom déjà là).
    let depot = match deposes.first() {
        Some((vr, v)) => Some(preparer_depot(&sv, vr, v, &outils_requis, d, archive)?),
        None => None,
    };
    // M3a : ce qui se vérifie sans rien toucher, AVANT le premier outil : les règles du mod sur ses vraies entrées, les
    // fichiers protégés, chaque outil (archive, DLL d'un autre chargeur, installation).
    if let Some(regles) = regles {
        if !a_faire.iter().all(|(_, b)| *b == BesoinOutil::Rien) {
            let entrees = lister_plafonne(archive, plafond)?;
            verifier_ne_jamais_ecraser(&plan_regles(&entrees, &sv.racines, regles)?, &controles.ne_jamais_ecraser)?;
        }
    }
    // M3c : un PRESET ReShade quand un autre mod a déjà choisi un autre preset (même clé, autre valeur : règle du lot 1),
    // dit en français simple.
    if plan.preset_reshade.as_ref().is_some_and(|x| !x.is_null()) {
        let deja = installes_dans(garde);
        if ini.iter().any(|i| deja.iter().flat_map(|m| m.ini.iter()).any(|x| meme_cle(x, &i.racine, &i.chemin, i.ic.section.as_deref(), &i.ic.cle) && x.valeur_posee != i.ic.valeur)) {
            // Un état de CE PC (un autre preset choisi), pas un défaut du plan : aucun retour de pose.
            suivi.pas_de_retour = true;
            return Err(Erreur::Refus(PRESET_DEJA_CHOISI.into()));
        }
    }
    // Les réglages (`ini_cle`) calculés À BLANC avant le premier outil (rien n'est écrit).
    verifier_ini_a_blanc(racines, garde, &ini)?;
    // Les outils prêts : (outil, besoin, règles, archive, dossier de l'outil de portée `pc`, réglages de l'outil).
    #[allow(clippy::type_complexity)]
    let mut prets: Vec<(&OutilFourni, BesoinOutil, PoserMod, PathBuf, Option<PathBuf>, Vec<IniCible>, Vec<Pose>)> = Vec::new();
    for (f, b) in a_faire {
        if b == BesoinOutil::Rien {
            continue;
        }
        let pret = if f.outil.portee == "pc" {
            match d.outils_pc.as_ref() {
                Some(op) => preparer_outil_pc(op, f).map(|(r, a, dossier)| (r, a, Some(dossier), Vec::new(), Vec::new())),
                None => Err(Erreur::Refus(SANS_DOSSIER_OUTILS.into())),
            }
        } else {
            preparer_outil(racines, garde, f, savoir, &sv).map(|(r, a, ini, adoptes)| (r, a, None, ini, adoptes))
        };
        match pret {
            Ok((r, a, dossier, ini_outil, adoptes)) => prets.push((f, b, r, a, dossier, ini_outil, adoptes)),
            Err(e) => {
                suivi.outil_en_echec = Some(f.outil.cle.clone());
                return Err(e);
            }
        }
    }
    // M3c : les réglages des outils (ReShade.ini) PUIS ceux du mod, calculés à la suite, à blanc (rien n'est écrit).
    if prets.iter().any(|p| !p.5.is_empty()) {
        let tous: Vec<IniCible> = prets.iter().flat_map(|p| p.5.iter().cloned()).chain(ini.iter().cloned()).collect();
        verifier_ini_a_blanc(racines, garde, &tous)?;
    }
    // 7. Les outils, dans l'ordre du plan. Un échec défait ce qui a été posé dans cette opération.
    let mut poses_ici: Vec<(String, Option<PathBuf>)> = Vec::new();
    let mut anciens: Vec<AncienOutil> = Vec::new();
    // Rend ce qui n'a pas pu être défait (clé d'outil et étape), pour le journal. Un outil de portée `pc` posé ici est
    // retiré de son dossier ; une mise à jour d'outil pc réussie reste (acceptée par la personne).
    let defaire_tout = |poses_ici: &[(String, Option<PathBuf>)], anciens: &[AncienOutil]| -> Vec<String> {
        let mut echecs = Vec::new();
        for (c, dossier_pc) in poses_ici.iter().rev() {
            let cle_m = crate::mods_outils::cle_manifeste_outil(c);
            let r = match (dossier_pc, d.outils_pc.as_ref()) {
                (Some(dossier), Some(op)) => desinstaller_racines_avec(&Racines::seulement_jeu(dossier), &op.garde, &cle_m, false, true),
                _ => desinstaller_racines_avec(racines, garde, &cle_m, false, true),
            };
            if r.is_err() {
                echecs.push(format!("{c} retrait"));
            }
        }
        for a in anciens.iter().rev() {
            let nom = a.dossier.file_name().map(|n| n.to_string_lossy().chars().take(16).collect::<String>()).unwrap_or_default();
            match remettre_ancien_outil(racines, garde, &a.dossier) {
                Err(_) => echecs.push(format!("{nom} remise")),
                // M3c : des réglages laissés (changés par la personne) : dits au journal, par leur nombre.
                Ok(n) if n > 0 => echecs.push(format!("{nom} reglages laisses {n}")),
                Ok(_) => {}
            }
        }
        echecs
    };
    for (f, b, r, a, dossier_pc, ini_outil, adoptes) in &prets {
        let o = &f.outil;
        if let (Some(dossier), Some(op)) = (dossier_pc, d.outils_pc.as_ref()) {
            // M3b : un outil pour tout le PC (Fluffy), dans son dossier réglé ; sa mise à jour ne supprime rien.
            let maj = *b == BesoinOutil::MettreAJour;
            if let Err(e) = poser_outil_pc(op, o, r, a, dossier, d, maj, progres) {
                suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
                suivi.outil_en_echec = Some(o.cle.clone());
                return Err(e);
            }
            if !maj {
                poses_ici.push((o.cle.clone(), Some(dossier.clone())));
            } else {
                suivi.outils_poses.push(o.cle.clone());
            }
            continue;
        }
        // M3c : les clés notées par la version d'avant de l'outil (reprises par sa mise à jour).
        let mut ini_herite: Vec<crate::mods_outils::IniPosee> = Vec::new();
        // Contrat 1.79 C : les fichiers ADOPTÉS par la version d'avant restent adoptés (reportés, jamais réécrits).
        let mut adoptes = adoptes.clone();
        if *b == BesoinOutil::MettreAJour {
            let Some(m) = outil_pose(garde, &o.cle) else { continue };
            ini_herite = m.ini.clone();
            adoptes = crate::lua_kh::reporter_adoptes(&adoptes, &m.fichiers);
            match retirer_pour_mise_a_jour(racines, garde, &m) {
                Ok(x) => anciens.push(x),
                Err(e) => {
                    suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
                    suivi.outil_en_echec = Some(o.cle.clone());
                    return Err(e);
                }
            }
        }
        if let Err(e) = poser_outil(racines, garde, o, r, a, ini_outil, &ini_herite, &adoptes, d, &sv.ne_jamais_ecraser, &sv.racines, progres) {
            suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
            suivi.outil_en_echec = Some(o.cle.clone());
            return Err(e);
        }
        poses_ici.push((o.cle.clone(), None));
    }
    // 8. Le mod : ses réglages (`ini_cle`), ses fichiers, son activation — ou (M3b) son archive déposée chez l'outil.
    let infos = InfosPose {
        cle,
        mod_nom: d.mod_nom.clone(),
        fichier: d.fichier.clone(),
        depot: match d.mod_local.as_deref() {
            Some(l) => format!("local/{}/{l}", d.domaine),
            None => format!("nexus/{}/{}", d.domaine, d.mod_id),
        },
        tag: match d.mod_local.as_deref() {
            Some(l) => l.to_string(),
            None => d.file_id.to_string(),
        },
        sha256_archive: sha.clone(),
        quand: d.quand.clone(),
        steam_buildid: d.steam_buildid.clone(),
        version_epic: d.version_epic.clone(),
        revision_savoir: savoir.revision.clone(),
        revision_plan: plan.revision_plan.clone(),
        version_jeu: d.version_jeu.clone(),
        domaine: Some(d.domaine.clone()),
        mod_id: Some(d.mod_id).filter(|_| d.mod_local.is_none()),
        file_id: Some(d.file_id).filter(|_| d.mod_local.is_none()),
        mod_local: d.mod_local.clone(),
        // MS1 (k, Seb 13/12) : un PRESET ReShade ne touche pas aux parties : le texte des parties du jeu n'est pas noté
        // (son retrait ne le dira donc pas).
        sauvegardes: sauvegardes_a_noter(savoir, plan),
        outil: None,
        outils_requis,
        ini,
        a_activer: a_activer.clone(),
        dossier_outil: None,
        ini_herite: Vec::new(),
        choix: d.choix.clone().filter(|c| !c.is_empty()),
        fiche_fr: d.fiche_fr.clone(),
    };
    let r = match (&depot, regles, d.outils_pc.as_ref()) {
        (Some(p), _, Some(op)) => {
            let m = Manifeste {
                cle: infos.cle.clone(),
                mod_nom: infos.mod_nom.clone(),
                fichier: infos.fichier.clone(),
                depot: infos.depot.clone(),
                tag: infos.tag.clone(),
                sha256_archive: infos.sha256_archive.clone(),
                pose_le: infos.quand.clone(),
                steam_buildid: infos.steam_buildid.clone(),
                version_epic: infos.version_epic.clone(),
                revision_savoir: infos.revision_savoir.clone(),
                revision_plan: infos.revision_plan.clone(),
                version_jeu: infos.version_jeu.clone(),
                domaine: infos.domaine.clone(),
                mod_id: infos.mod_id,
                file_id: infos.file_id,
                mod_local: infos.mod_local.clone(),
                sauvegardes: infos.sauvegardes.clone(),
                outils_requis: infos.outils_requis.clone(),
                a_activer: infos.a_activer.clone(),
                choix: infos.choix.clone(),
                fiche_fr: infos.fiche_fr.clone(),
                ..Default::default()
            };
            progres("pose", 0, 1);
            let r = deposer(garde, op, p, archive, &sha, m);
            if r.is_ok() {
                progres("pose", 1, 1);
            }
            r
        }
        (None, Some(regles), _) => installer_regles_controlees(racines, garde, archive, plafond, &sv.racines, regles, activation.as_ref(), &infos, &controles, progres),
        _ => Err(Erreur::Refus(SANS_DOSSIER_OUTILS.into())),
    };
    // Lot 1.77 : les réglages XML (notés au manifeste AVANT d'être écrits) ; un échec : le mod retiré, tout défait.
    let r = r.and_then(|b| {
        if xml_prevues.is_empty() {
            return Ok(b);
        }
        match poser_xml(racines, garde, &infos.cle, &xml_prevues) {
            Ok(()) => Ok(b),
            Err(e) => {
                if desinstaller_racines_avec(racines, garde, &infos.cle, false, true).is_err() {
                    suivi.echecs_defaite.push("xml retrait".into());
                }
                Err(e)
            }
        }
    });
    match r {
        Ok(b) => {
            suivi.outils_poses.extend(poses_ici.into_iter().map(|(c, _)| c));
            // La mise à jour a réussi : les gardes des anciennes versions partent.
            for a in &anciens {
                let _ = std::fs::remove_dir_all(&a.dossier);
            }
            // Lot 1.77 : la construction, en dernier (le mod et ses outils sont posés). Elle n'aboutit pas : tout ce que
            // l'outil a fait est défait, le mod reste posé « à activer » (le geste dit à la personne), avec son code.
            if let Some(c) = &construction {
                progres("outil", 0, 1);
                let fin = construire(racines, garde, &infos.cle, c, &a_activer, lanceur);
                suivi.code_outil = fin.code;
                suivi.detail_outil = fin.detail;
                suivi.laisses_outil = fin.laisses;
                suivi.echecs_defaite.extend(fin.echecs);
                progres("outil", 1, 1);
            }
            Ok(b)
        }
        Err(e) => {
            suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
            Err(e)
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Lot 1.77 : l'outil lancé pendant la pose (BodySlide) et les réglages XML (`xml_valeur`). Tout est résolu AVANT de
// toucher à quoi que ce soit ; l'outil est lancé EN DERNIER, dans un Job Windows avec délai ; ce qu'il a fait est comparé
// à un instantané, et tout ce qui sort de la liste fait défaire sa construction depuis les copies.
// ---------------------------------------------------------------------------------------------------------------

/// Lot 1.77 : le retrait des valeurs XML d'un mod, calculé À BLANC (rien n'est écrit) : (fichier, octets à écrire —
/// `None` : le fichier, créé par Frogtend et inchangé, est retiré) et le nombre de valeurs laissées (changées depuis, ou
/// disparues). Une valeur posée telle quelle par un AUTRE mod encore là reste (sa note fait foi). Les notes d'un même
/// fichier sont défaites dans l'ordre inverse de leur pose.
fn preparer_retrait_xml(racines: &Racines, garde: &Path, m: &Manifeste) -> Resultat<(Vec<(PathBuf, Option<Vec<u8>>)>, usize)> {
    use crate::mods_xml::XmlRetrait;
    let autres: Vec<crate::mods_xml::XmlPosee> = installes_dans(garde).into_iter().filter(|o| o.cle != m.cle).flat_map(|o| o.xml).collect();
    let mut fichiers: Vec<(String, Option<Option<Vec<u8>>>)> = Vec::new();
    let mut laissees = 0usize;
    for p in m.xml.iter().rev() {
        if p.racine != RACINE_JEU {
            return Err(Erreur::Refus("Une valeur notée par ce mod est dans un dossier inconnu : rien n'est retiré.".into()));
        }
        if autres.iter().any(|q| q.chemin.eq_ignore_ascii_case(&p.chemin) && q.element == p.element && q.valeur_posee == p.valeur_posee) {
            continue;
        }
        let k = match fichiers.iter().position(|(c, _)| c.eq_ignore_ascii_case(&p.chemin)) {
            Some(k) => k,
            None => {
                let lu = lire_xml_cible(&racines.jeu, &p.chemin)?;
                fichiers.push((p.chemin.clone(), Some(lu)));
                fichiers.len() - 1
            }
        };
        // `Some(None)` : le fichier n'existe pas (ou sera retiré).
        let actuel: Option<Vec<u8>> = fichiers[k].1.clone().flatten();
        match crate::mods_xml::xml_retirer(actuel.as_deref(), p) {
            XmlRetrait::Ecrire(o) => fichiers[k].1 = Some(Some(o)),
            XmlRetrait::Supprimer => fichiers[k].1 = Some(None),
            XmlRetrait::Rien => {}
            XmlRetrait::Disparue | XmlRetrait::Changee => laissees += 1,
        }
    }
    let mut r = Vec::new();
    for (c, apres) in fichiers {
        let f = racines.jeu.join(&c);
        let avant = lire_xml_cible(&racines.jeu, &c)?;
        match apres.flatten() {
            Some(o) if avant.as_deref() != Some(o.as_slice()) => r.push((f, Some(o))),
            Some(_) => {}
            None if avant.is_some() => r.push((f, None)),
            None => {}
        }
    }
    Ok((r, laissees))
}

/// Lot 1.77 : ce que l'accord dit de la construction d'un plan (pur, AVANT tout téléchargement) : l'outil exigé par ce
/// plan qui porte la commande (clé de l'action si elle est dite), commande du registre, paramètres de SA liste. `None` :
/// le plan ne lance aucun outil. Tout écart : refus du plan entier (rien n'est téléchargé).
pub fn construction_annoncee(actions: &[crate::nexus_relais::ActionPlan], outils: &[&crate::nexus_relais::OutilNexus]) -> Resultat<Option<(String, crate::mods_outils::Commande)>> {
    use crate::nexus_relais::ActionPlan;
    let hors = crate::mods_outils::commande_hors_regles;
    let lances: Vec<&crate::mods_outils::ExecuterOutil> = actions.iter().filter_map(|a| if let ActionPlan::ExecuterOutil(x) = a { Some(x) } else { None }).collect();
    let x = match lances.as_slice() {
        [] => return Ok(None),
        [x] => *x,
        _ => return Err(crate::mods_outils::pas_encore_gere("plusieurs outils à lancer pour un même mod")),
    };
    let exiges: Vec<&String> = actions.iter().filter_map(|a| if let ActionPlan::InstallerOutil(c) = a { Some(c) } else { None }).collect();
    let candidats: Vec<&&crate::nexus_relais::OutilNexus> =
        outils.iter().filter(|o| exiges.contains(&&o.cle) && x.cle.as_ref().is_none_or(|c| *c == o.cle) && o.sain() && o.commande(&x.commande).is_some()).collect();
    let [o] = candidats.as_slice() else { return Err(hors()) };
    if o.portee != "jeu" || o.dossier.is_none() {
        return Err(crate::mods_outils::pas_encore_gere("un outil pour tout le PC lancé pendant la pose"));
    }
    let c = o.commande(&x.commande).ok_or_else(hors)?;
    crate::mods_outils::verifier_parametres(&c, x)?;
    Ok(Some((o.nom.trim().chars().take(200).collect(), c)))
}

/// Lot 1.77 (I4) : le manifeste d'un OUTIL dont les fichiers « libres » (ceux qu'il réécrit lui-même — `fichiers_libres`
/// — ou qu'un mod posé a réglés par `xml_valeur`) prennent leur empreinte ACTUELLE pour empreinte de pose (réécrit sur le
/// disque, puis rendu). Seulement des fichiers ajoutés, ordinaires, sans lien ; rien d'autre ne change.
fn actualiser_fichiers_libres(racines: &Racines, garde: &Path, m: &Manifeste) -> Resultat<Manifeste> {
    let regles: Vec<String> = installes_dans(garde).into_iter().filter(|o| o.cle != m.cle).flat_map(|o| o.xml).map(|x| x.chemin).collect();
    let libre = |c: &str| m.fichiers_libres.iter().chain(regles.iter()).any(|f| f.eq_ignore_ascii_case(c));
    let mut n = m.clone();
    let mut change = false;
    // N2 : jamais l'empreinte d'un programme adoptée (un programme changé reste un écart).
    for p in n.fichiers.iter_mut().filter(|p| p.sorte == "ajoute" && p.racine == RACINE_JEU && libre(&p.chemin) && !est_un_programme(&p.chemin)) {
        let f = racines.jeu.join(&p.chemin);
        if crate::garde::lien_entre(&racines.jeu, &f) || !std::fs::symlink_metadata(&f).is_ok_and(|x| x.is_file()) {
            continue;
        }
        let sha = crate::sauvegarde::empreinte(&f)?;
        if sha != p.sha256_pose {
            p.sha256_pose = sha;
            change = true;
        }
    }
    if change {
        ecrire_manifeste(garde, &n)?;
    }
    Ok(n)
}

/// Lot 1.77 : la construction résolue avant de rien toucher.
#[derive(Debug, Clone)]
pub(crate) struct ConstructionPrevue {
    pub cle_outil: String,
    pub nom_outil: String,
    pub commande: crate::mods_outils::Commande,
    pub action: crate::mods_outils::ExecuterOutil,
    /// Le dossier de l'outil, relatif au jeu (`Data/CalienteTools/BodySlide`).
    pub dossier_rel: String,
    pub exe_jeu: Option<PathBuf>,
    pub dossier_data: Option<PathBuf>,
    /// Contrat 1.79 B : les empreintes du programme de KHPCPatchManager installé par Frogtend — un outil dont le programme
    /// les vaut n'est jamais lancé par `executer_outil`, quelle que soit sa clé.
    pub empreintes_interdites: Vec<String>,
}

impl ConstructionPrevue {
    /// Le journal de l'outil, relatif au jeu.
    pub fn journal_rel(&self) -> String {
        format!("{}/{}", self.dossier_rel, self.commande.journal.chemin)
    }

    /// Le programme de l'outil, relatif au jeu.
    pub fn programme_rel(&self) -> String {
        format!("{}/{}", self.dossier_rel, self.commande.programme)
    }

    /// Ce que l'outil a le droit de toucher.
    pub fn permis(&self) -> crate::mods_construction::Permis {
        let mut fichiers = vec![self.journal_rel()];
        fichiers.extend(self.commande.ecrit_aussi.iter().map(|f| format!("{}/{f}", self.dossier_rel)));
        crate::mods_construction::Permis { dossier_outil: self.dossier_rel.clone(), fichiers_outil: fichiers, reecrit: self.commande.reecrit.clone() }
    }
}

/// Le nom de la racine du savoir qui désigne le dossier des données du jeu (`-t <dossier_data>` de BodySlide).
pub const RACINE_DATA: &str = "data";

/// Lot 1.77 : la construction d'un plan — l'outil EXIGÉ par ce plan (`installer_outil`) qui porte la commande nommée
/// (un seul : sinon refus), de portée `jeu`, avec un dossier dans le jeu ; paramètres de sa liste ; programme `.exe`
/// sûr ; arguments constructibles (programme du jeu, dossier des données). Tout écart : le plan entier est refusé.
pub(crate) fn resoudre_construction(
    racines: &Racines,
    garde: &Path,
    d: &DemandeNexus,
    savoir: &crate::nexus_relais::SavoirNexus,
    sv: &SavoirVerifie,
    x: &crate::mods_outils::ExecuterOutil,
    outils_requis: &[String],
) -> Resultat<ConstructionPrevue> {
    let hors = crate::mods_outils::commande_hors_regles;
    let candidats: Vec<&OutilFourni> = d
        .outils
        .iter()
        .filter(|f| outils_requis.contains(&f.outil.cle) && x.cle.as_ref().is_none_or(|c| *c == f.outil.cle) && f.outil.sain() && f.outil.commande(&x.commande).is_some())
        .collect();
    let [f] = candidats.as_slice() else { return Err(hors()) };
    let o = &f.outil;
    // Contrat 1.79 B : KHPCPatchManager (même sans `cle` dans l'action) n'est lancé que par `patcher_collection`.
    if o.cle.eq_ignore_ascii_case(crate::patchs_kh::CLE_OUTIL) {
        return Err(hors());
    }
    if o.portee != "jeu" {
        return Err(crate::mods_outils::pas_encore_gere("un outil pour tout le PC lancé pendant la pose"));
    }
    let c = o.commande(&x.commande).ok_or_else(hors)?;
    crate::mods_outils::verifier_parametres(&c, x)?;
    let l = o.dossier.as_ref().ok_or_else(hors)?;
    let (base, dossier_rel) = lieu_du_savoir(&sv.racines, &serde_json::json!({"racine": l.racine, "chemin": l.chemin})).ok_or_else(hors)?;
    if base != RACINE_JEU {
        return Err(hors());
    }
    let prevue = ConstructionPrevue {
        cle_outil: o.cle.clone(),
        nom_outil: o.nom.trim().chars().take(200).collect(),
        commande: c,
        action: x.clone(),
        dossier_rel,
        exe_jeu: programme_du_jeu(savoir, racines),
        dossier_data: racine_nommee(&sv.racines, RACINE_DATA).ok().filter(|r| r.base == RACINE_JEU).map(|r| racines.jeu.join(&r.chemin)),
        empreintes_interdites: crate::patchs_kh::empreintes_khpcpatchmanager(d.outils_pc.as_ref()),
    };
    // Contrat 1.79 B : un programme déjà là qui VAUT KHPCPatchManager (par son empreinte) : refus, quelle que soit la clé.
    if crate::patchs_kh::programme_de_khpcpatchmanager(&racines.jeu.join(prevue.programme_rel()), &prevue.empreintes_interdites) {
        return Err(hors());
    }
    let sur = |p: &str| chemin_relatif_sur(RACINE_JEU, p) && profondeur_sure(RACINE_JEU, p);
    if !prevue.programme_rel().to_ascii_lowercase().ends_with(".exe") || !sur(&prevue.programme_rel()) || !sur(&prevue.journal_rel()) || !prevue.permis().fichiers_outil.iter().all(|f| sur(f)) {
        return Err(hors());
    }
    // S1 : les fichiers que l'outil réécrit lui-même (journal, `ecrit_aussi`) ne sont jamais à un mod posé par Frogtend
    // (seulement à l'outil lui-même) ni protégés par le savoir.
    let cle_outil_m = crate::mods_outils::cle_manifeste_outil(&o.cle);
    let a_un_mod = |rel: &str| installes_dans(garde).into_iter().filter(|m| m.cle != cle_outil_m).any(|m| m.fichiers.iter().any(|p| p.racine == RACINE_JEU && p.chemin.eq_ignore_ascii_case(rel)));
    let protege = |rel: &str| protege_par_ne_jamais_ecraser(&sv.ne_jamais_ecraser, RACINE_JEU, rel);
    if prevue.permis().fichiers_outil.iter().any(|f| a_un_mod(f) || protege(f)) {
        return Err(hors());
    }
    crate::mods_outils::construire_arguments(&prevue.commande, &prevue.action, prevue.exe_jeu.as_deref(), prevue.dossier_data.as_deref())?;
    Ok(prevue)
}

/// Lot 1.77 (S10) : la construction et les réglages XML d'un plan, résolus depuis le savoir et le registre AVANT tout
/// téléchargement (dossier de l'outil, programme du jeu, dossier des données, outil des `xml_valeur`). Rien n'est lu
/// d'autre que le savoir, le registre et les manifestes ; rien n'est écrit.
pub fn verifier_construction_avant(racines: &Racines, garde: &Path, savoir: &crate::nexus_relais::SavoirNexus, actions: &[crate::nexus_relais::ActionPlan], outils: &[&crate::nexus_relais::OutilNexus]) -> Resultat<()> {
    use crate::nexus_relais::ActionPlan;
    let lances: Vec<&crate::mods_outils::ExecuterOutil> = actions.iter().filter_map(|a| if let ActionPlan::ExecuterOutil(x) = a { Some(x) } else { None }).collect();
    let xmls: Vec<&crate::mods_xml::XmlValeur> = actions.iter().filter_map(|a| if let ActionPlan::XmlValeur(x) = a { Some(x) } else { None }).collect();
    if lances.is_empty() && xmls.is_empty() {
        return Ok(());
    }
    if lances.len() > 1 {
        return Err(crate::mods_outils::pas_encore_gere("plusieurs outils à lancer pour un même mod"));
    }
    let sv = verifier_savoir(savoir)?;
    let requis: Vec<String> = actions.iter().filter_map(|a| if let ActionPlan::InstallerOutil(c) = a { Some(c.clone()) } else { None }).collect();
    let d = DemandeNexus { outils: outils.iter().map(|o| OutilFourni { outil: (*o).clone(), archive: None }).collect(), ..Default::default() };
    let c = match lances.first() {
        Some(x) => Some(resoudre_construction(racines, garde, &d, savoir, &sv, x, &requis)?),
        None => None,
    };
    resoudre_xml(garde, &xmls, c.as_ref(), &d, &requis, &sv)?;
    Ok(())
}

/// Le plafond de décompression d'un plan (sa taille annoncée, sinon celui de toujours).
fn plafond_du_plan(plan: &crate::nexus_relais::PlanNexus) -> u64 {
    plan.taille_decompressee.unwrap_or(DECOMPRESSE_MAX)
}

/// Lot 1.77 : une valeur XML à poser, son fichier résolu (relatif au jeu).
#[derive(Debug, Clone)]
pub(crate) struct XmlPrevue {
    pub x: crate::mods_xml::XmlValeur,
    pub rel: String,
}

/// Lot 1.77 : les cibles des `xml_valeur` d'un plan. Racine `outil` : le dossier du SEUL outil exigé par ce plan qui a
/// un dossier (aucun, ou plusieurs : refus ; règle de Firehouse 4.157.0) ; racine `jeu` : le dossier du jeu. Deux valeurs pour
/// un même élément, ou un autre mod qui y a posé une AUTRE valeur : refus.
pub(crate) fn resoudre_xml(
    garde: &Path,
    xs: &[&crate::mods_xml::XmlValeur],
    construction: Option<&ConstructionPrevue>,
    d: &DemandeNexus,
    outils_requis: &[String],
    sv: &SavoirVerifie,
) -> Resultat<Vec<XmlPrevue>> {
    let hors = crate::mods_outils::commande_hors_regles;
    let mut r: Vec<XmlPrevue> = Vec::new();
    let deja = installes_dans(garde);
    for x in xs {
        let rel = if x.racine == "jeu" {
            x.chemin.clone()
        } else {
            let avec: Vec<&OutilFourni> = d.outils.iter().filter(|f| outils_requis.contains(&f.outil.cle) && f.outil.dossier.is_some()).collect();
            let [f] = avec.as_slice() else { return Err(hors()) };
            if !f.outil.sain() || f.outil.portee != "jeu" || construction.is_some_and(|c| c.cle_outil != f.outil.cle) {
                return Err(hors());
            }
            let l = f.outil.dossier.as_ref().ok_or_else(hors)?;
            let dossier = match lieu_du_savoir(&sv.racines, &serde_json::json!({"racine": l.racine, "chemin": l.chemin})) {
                Some((b, c)) if b == RACINE_JEU => c,
                _ => return Err(hors()),
            };
            format!("{dossier}/{}", x.chemin)
        };
        if !chemin_relatif_sur(RACINE_JEU, &rel) || !profondeur_sure(RACINE_JEU, &rel) {
            return Err(hors());
        }
        let element = x.element.join("/");
        if r.iter().any(|p| p.rel.eq_ignore_ascii_case(&rel) && p.x.element.join("/") == element) {
            return Err(hors());
        }
        if deja.iter().flat_map(|m| m.xml.iter()).any(|q| q.chemin.eq_ignore_ascii_case(&rel) && q.element == element && q.valeur_posee != x.valeur) {
            return Err(Erreur::Refus("Un autre mod a déjà réglé l'outil autrement : retire-le d'abord. Rien n'est installé.".into()));
        }
        r.push(XmlPrevue { x: (*x).clone(), rel });
    }
    Ok(r)
}

/// Le fichier XML visé, lu (absent : `None`) ; jamais un lien, un fichier « en ligne seulement », démesuré ou en lecture
/// seule.
fn lire_xml_cible(jeu: &Path, rel: &str) -> Resultat<Option<Vec<u8>>> {
    let f = jeu.join(rel);
    if crate::garde::lien_entre(jeu, &f) || crate::garde::est_un_lien(&f) {
        return Err(Erreur::Refus("Le fichier de réglages de l'outil passe par un lien : Frogtend n'y touche pas.".into()));
    }
    match std::fs::symlink_metadata(&f) {
        Err(_) => Ok(None),
        Ok(m) if !m.is_file() || crate::nuage_steam::en_ligne_seulement(&m) || m.len() > crate::mods_xml::FICHIER_XML_MAX => {
            Err(Erreur::Refus("Le fichier de réglages de l'outil n'a pas la forme attendue : Frogtend n'y touche pas.".into()))
        }
        Ok(m) if m.permissions().readonly() => Err(code("lecture_seule", Erreur::Refus("Le fichier de réglages de l'outil est en lecture seule : Frogtend n'y touche pas.".into()))),
        Ok(_) => Ok(Some(std::fs::read(&f)?)),
    }
}

/// Écrit des octets à la place d'un fichier (nom provisoire puis renommé). Jamais un dossier créé (S6) : un dossier
/// parent absent est un refus.
fn ecrire_a_la_place(f: &Path, o: &[u8]) -> Resultat<()> {
    if !f.parent().is_some_and(Path::is_dir) {
        return Err(Erreur::Refus("Le dossier du fichier de réglages de l'outil n'existe pas : Frogtend n'y écrit rien.".into()));
    }
    let tmp = PathBuf::from(format!("{}.frogtend-tmp", f.to_string_lossy()));
    std::fs::write(&tmp, o)?;
    std::fs::rename(&tmp, f).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(())
}

/// Le fichier XML a changé depuis sa lecture : rien n'est écrit (comme pour `ini_cle`).
pub const XML_CHANGE: &str = "Le fichier de réglages de l'outil a changé pendant l'installation : Frogtend n'y écrit rien. Réessaie.";

/// Lot 1.77 : pose les valeurs XML d'un mod déjà posé (manifeste `cle`). Chaque valeur est NOTÉE au manifeste avant
/// d'être écrite (une coupure : le retrait la retrouve) ; le fichier d'avant est copié dans `<travail>/xml/avant-<n>`,
/// et relu juste avant l'écriture (changé depuis : refus). Une valeur déjà posée telle quelle par un autre mod : rien
/// n'est écrit, la note reprend celle de l'autre (le dernier retiré remet le texte d'origine).
pub(crate) fn poser_xml(racines: &Racines, garde: &Path, cle: &str, prevues: &[XmlPrevue]) -> Resultat<()> {
    let fm = garde.join(format!("{cle}.json"));
    let mut m = lire_manifeste_plafonne(&fm)?;
    let copies = garde.join(cle).join("xml");
    for (n, p) in prevues.iter().enumerate() {
        let element = p.x.element.join("/");
        let avant = lire_xml_cible(&racines.jeu, &p.rel)?;
        let autre = installes_dans(garde).into_iter().filter(|o| o.cle != cle).flat_map(|o| o.xml).find(|q| q.chemin.eq_ignore_ascii_case(&p.rel) && q.element == element && q.valeur_posee == p.x.valeur);
        let calc = crate::mods_xml::xml_calculer(avant.as_deref(), &p.x)?;
        let note = match (autre, &calc.octets) {
            // Déjà là, posée par un autre mod : sa note fait foi.
            (Some(q), None) => crate::mods_xml::XmlPosee { chemin: p.rel.clone(), ..q },
            _ => crate::mods_xml::XmlPosee {
                racine: RACINE_JEU.into(),
                chemin: p.rel.clone(),
                element,
                valeur_posee: p.x.valeur.clone(),
                brut_avant: calc.brut_avant.clone(),
                auto_fermant: calc.auto_fermant.clone(),
                niveau_cree: calc.niveau_cree,
            },
        };
        if let Some(a) = &avant {
            std::fs::create_dir_all(&copies)?;
            std::fs::write(copies.join(format!("avant-{n}")), a)?;
        }
        m.xml.push(note);
        ecrire_manifeste(garde, &m)?;
        if let Some(o) = &calc.octets {
            let f = racines.jeu.join(&p.rel);
            if lire_xml_cible(&racines.jeu, &p.rel)? != avant {
                return Err(Erreur::Conflit(XML_CHANGE.into()));
            }
            ecrire_a_la_place(&f, o)?;
            if std::fs::read(&f)? != *o {
                return Err(Erreur::Disque("Le réglage de l'outil n'a pas pu être écrit : rien n'est installé.".into()));
            }
        }
    }
    Ok(())
}

/// Ce que la construction a donné.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct FinConstruction {
    /// `None` : réussie.
    pub code: Option<&'static str>,
    /// Une précision pour le message : `eleve`, `jeu_ouvert`, `trop_de_fichiers`, `outil_modifie`.
    pub detail: Option<&'static str>,
    /// Les écarts que la défaite n'a pas pu remettre (0 : tout est défait).
    pub laisses: usize,
    /// Ce qui n'a pas pu être défait (journalisé : codes et nombres seulement).
    pub echecs: Vec<String>,
}

/// Le geste à la main quand la construction n'a pas abouti (le plan n'en dit pas).
pub fn geste_construire(nom: &str) -> String {
    format!("Lancer {nom} et construire les fichiers du mod")
}

/// Au plus ce nombre de fichiers construits notés au manifeste d'un mod : au-delà, la construction est défaite.
pub const CONSTRUITS_MAX: usize = 20_000;

/// Les extensions de programme jamais acceptées dans le dossier d'un outil lancé par Frogtend (hors celles de l'outil).
pub const EXTENSIONS_PROGRAMME: [&str; 3] = [".dll", ".exe", ".asi"];

pub(crate) fn est_un_programme(rel: &str) -> bool {
    let bas = rel.to_ascii_lowercase();
    EXTENSIONS_PROGRAMME.iter().any(|x| bas.ends_with(x))
}

/// Modifie le manifeste `cle` (relu, plafonné) et le réécrit.
fn modifier_manifeste(garde: &Path, cle: &str, f: impl FnOnce(&mut Manifeste)) -> Resultat<()> {
    let mut m = lire_manifeste_plafonne(&garde.join(format!("{cle}.json")))?;
    f(&mut m);
    ecrire_manifeste(garde, &m)
}

fn maintenant_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Lot 1.77 (S2) : l'outil à lancer est-il EXACTEMENT celui que Frogtend a posé ? Son programme noté au manifeste de
/// l'outil et inchangé ; aucun autre programme (`.dll`, `.exe`, `.asi`) dans son dossier (sous-dossiers compris) que
/// ceux de l'outil, inchangés.
fn outil_intact(racines: &Racines, garde: &Path, c: &ConstructionPrevue) -> bool {
    let jeu = &racines.jeu;
    let Some(m) = outil_pose(garde, &c.cle_outil).filter(|m| m.etat == "installe") else { return false };
    let a_lui = |rel: &str| m.fichiers.iter().find(|p| p.racine == RACINE_JEU && p.chemin.eq_ignore_ascii_case(rel));
    let intact = |rel: &str| a_lui(rel).is_some_and(|p| crate::sauvegarde::empreinte(&jeu.join(rel)).is_ok_and(|s| s == p.sha256_pose));
    if !intact(&c.programme_rel()) {
        return false;
    }
    let prefixe = format!("{}/", c.dossier_rel.to_lowercase());
    if !m.fichiers.iter().any(|p| p.chemin.to_lowercase().starts_with(&prefixe)) {
        return false;
    }
    let Ok(i) = crate::mods_construction::prendre_instantane(jeu, std::slice::from_ref(&c.dossier_rel)) else { return false };
    i.fichiers.keys().filter(|rel| est_un_programme(rel)).all(|rel| intact(rel))
}

/// Lot 1.77 : lance l'outil pour le mod `cle` (déjà posé, avec ses outils) et note ce qu'il a fait. Refus de lancer
/// (le mod reste posé, « à activer ») : Frogtend en administrateur, outil modifié ou accompagné d'un autre programme,
/// version trop ancienne. Sinon : instantané et copies (hors du jeu, dans le travail du mod), ancien journal mis de
/// côté, marque `construction_en_cours` ET gestes à la main dans la même écriture, lancement (Job Windows, délai) ; puis
/// le verdict (code de sortie ET ligne de réussite du journal) et le bilan. Réussie : les fichiers neufs et réécrits
/// notés au manifeste du mod, ceux de l'outil au sien. Sinon : tout ce que l'outil a fait est défait depuis les copies.
/// Le jeu ouvert juste après : rien n'est touché, la marque reste (défaite à la prochaine opération, jeu fermé).
pub(crate) fn construire(racines: &Racines, garde: &Path, cle: &str, c: &ConstructionPrevue, a_activer: &[String], lanceur: &dyn crate::mods_construction::LanceurOutil) -> FinConstruction {
    use crate::mods_construction as mc;
    let jeu = &racines.jeu;
    let travail = garde.join(cle);
    let mut fin = FinConstruction::default();
    let gestes = if a_activer.is_empty() { vec![geste_construire(&c.nom_outil)] } else { a_activer.to_vec() };
    // Pas lancé : le mod reste posé, à activer à la main.
    let pas_lance = |code: &'static str, detail: Option<&'static str>, fin: &mut FinConstruction| {
        if modifier_manifeste(garde, cle, |m| m.a_activer = gestes.clone()).is_err() {
            fin.echecs.push("outil manifeste".into());
        }
        fin.code = Some(code);
        fin.detail = detail;
    };
    if lanceur.frogtend_eleve() {
        pas_lance("outil_echec", Some("eleve"), &mut fin);
        return fin;
    }
    let programme = jeu.join(c.programme_rel());
    // Contrat 1.79 B : jamais KHPCPatchManager (reconnu par son empreinte), quelle que soit la clé de l'outil.
    let interdit = || crate::patchs_kh::programme_de_khpcpatchmanager(&programme, &c.empreintes_interdites);
    if crate::garde::lien_entre(jeu, &programme) || !programme.is_file() || !outil_intact(racines, garde, c) || interdit() {
        pas_lance("outil_echec", Some("outil_modifie"), &mut fin);
        return fin;
    }
    if let Some(min) = &c.commande.version_min {
        if !crate::mods_outils::version_suffisante(lanceur.version(&programme).as_deref(), min) {
            pas_lance("outil_version", None, &mut fin);
            return fin;
        }
    }
    let Ok(arguments) = crate::mods_outils::construire_arguments(&c.commande, &c.action, c.exe_jeu.as_deref(), c.dossier_data.as_deref()) else {
        pas_lance("outil_echec", None, &mut fin);
        return fin;
    };
    let journal = c.journal_rel();
    let dc = mc::dossier_construction(&travail);
    let mut etat = match mc::preparer(jeu, &travail, &c.cle_outil, c.permis(), c.commande.delai_max_s, maintenant_s()) {
        Ok(e) => e,
        Err(_) => {
            pas_lance("outil_echec", None, &mut fin);
            return fin;
        }
    };
    // N4 : l'état dit d'avance qu'un ancien journal sera mis de côté (une coupure pendant le déplacement : la reprise le
    // remet), puis la marque, les gestes et l'état AVANT de rien déplacer ni lancer.
    etat.journal_avant = std::fs::symlink_metadata(jeu.join(&journal)).is_ok();
    etat.debut_s = maintenant_s();
    let marque = mc::ecrire_etat(&travail, &etat).and_then(|_| {
        modifier_manifeste(garde, cle, |m| {
            m.construction_en_cours = Some(c.cle_outil.clone());
            m.a_activer = gestes.clone();
        })
    });
    if marque.is_err() {
        let mut f2 = FinConstruction::default();
        defaire_construction(racines, garde, cle, &etat, &gestes, &mut f2);
        fin.echecs.extend(f2.echecs);
        fin.laisses = f2.laisses;
        fin.code = Some("outil_echec");
        return fin;
    }
    // S1 : l'ancien journal mis de côté APRÈS les copies et la marque (remis si la construction est défaite).
    match mc::deplacer_journal(jeu, &travail, &journal) {
        Ok(x) if x == etat.journal_avant => {}
        Ok(x) => {
            etat.journal_avant = x;
            if mc::ecrire_etat(&travail, &etat).is_err() {
                fin.echecs.push("outil etat".into());
            }
        }
        Err(_) => {
            fin.code = Some("outil_echec");
            defaire_construction(racines, garde, cle, &etat, &gestes, &mut fin);
            return fin;
        }
    }
    // N3 : l'outil revérifié JUSTE avant le lancement (la préparation a pu durer des minutes).
    if crate::garde::lien_entre(jeu, &programme) || !programme.is_file() || !outil_intact(racines, garde, c) || interdit() {
        fin.code = Some("outil_echec");
        defaire_construction(racines, garde, cle, &etat, &gestes, &mut fin);
        fin.detail = Some("outil_modifie");
        return fin;
    }
    let dossier = jeu.join(&c.dossier_rel);
    let sortie = lanceur.lancer(&programme, &arguments, &dossier, std::time::Duration::from_secs(c.commande.delai_max_s));
    // S5 : la fenêtre se ferme à la fin RÉELLE du lancement (plus la marge).
    etat.fin_s = Some(maintenant_s().max(etat.debut_s));
    if mc::ecrire_etat(&travail, &etat).is_err() {
        fin.echecs.push("outil etat".into());
    }
    if lanceur.jeu_ouvert(jeu) {
        // Le jeu tourne : rien n'est touché maintenant (ni défait, ni noté).
        fin.code = Some("outil_echec");
        fin.detail = Some("jeu_ouvert");
        return fin;
    }
    let verdict = mc::lire_journal(jeu, &journal).map(|t| crate::mods_outils::verdict_journal(&t, &c.commande.journal)).unwrap_or(crate::mods_outils::VerdictJournal::Absent);
    let bilan = mc::bilan(jeu, &etat);
    let mut code = match (&sortie, &bilan) {
        (_, Err(_)) => Some("outil_echec"),
        (_, Ok(b)) if b.hors_liste > 0 => Some("outil_hors_liste"),
        (mc::FinOutil::Delai, _) => Some("outil_delai"),
        (mc::FinOutil::Code(x), _) if c.commande.codes_succes.contains(x) && verdict == crate::mods_outils::VerdictJournal::Reussi => None,
        _ => Some("outil_echec"),
    };
    if code.is_none() && bilan.as_ref().is_ok_and(|b| b.nouveaux.len() + b.reecrits.len() > CONSTRUITS_MAX) {
        code = Some("outil_hors_liste");
        fin.detail = Some("trop_de_fichiers");
    }
    match (code, bilan) {
        (None, Ok(b)) => {
            let ecrit = modifier_manifeste(garde, cle, |m| {
                for (rel, sha) in &b.nouveaux {
                    m.fichiers.push(Pose { chemin: rel.clone(), sorte: "ajoute".into(), sha256_pose: sha.clone(), sha256_origine: None, racine: RACINE_JEU.into() });
                }
                for d in &b.dossiers {
                    if !m.dossiers.iter().any(|x| x.eq_ignore_ascii_case(d)) {
                        m.dossiers.push(d.clone());
                    }
                }
                m.reecrits.extend(b.reecrits.iter().cloned());
                // Les gestes du plan servaient de repli si la construction n'aboutissait pas : elle a abouti.
                m.a_activer.clear();
                m.construction_en_cours = None;
            });
            if ecrit.is_err() {
                // Le manifeste ne dit pas ce que l'outil a fait : défait (rien de non noté ne reste).
                fin.code = Some("outil_echec");
                defaire_construction(racines, garde, cle, &etat, &gestes, &mut fin);
                return fin;
            }
            // I4 : les fichiers que l'outil a créés pour lui-même (journal, `ecrit_aussi`) sont notés à SON manifeste (ils
            // partent avec lui) ; tous ses fichiers de commande y sont « libres ».
            let libres = etat.permis.fichiers_outil.clone();
            let outil_note = modifier_manifeste(garde, &crate::mods_outils::cle_manifeste_outil(&c.cle_outil), |m| {
                for rel in &b.crees_outil {
                    if !m.fichiers.iter().any(|p| p.chemin.eq_ignore_ascii_case(rel)) {
                        if let Ok(sha) = crate::sauvegarde::empreinte(&jeu.join(rel)) {
                            m.fichiers.push(Pose { chemin: rel.clone(), sorte: "ajoute".into(), sha256_pose: sha, sha256_origine: None, racine: RACINE_JEU.into() });
                        }
                    }
                }
                for l in &libres {
                    if !m.fichiers_libres.iter().any(|x| x.eq_ignore_ascii_case(l)) {
                        m.fichiers_libres.push(l.clone());
                    }
                }
            });
            if outil_note.is_err() {
                fin.echecs.push("outil manifeste".into());
            }
            let _ = std::fs::remove_file(dc.join("etat.json"));
            let _ = std::fs::remove_file(dc.join("journal-avant"));
            // Les copies des fichiers NON réécrits partent (celles des réécrits servent au retrait).
            for k in etat.copies.iter().filter(|k| !b.reecrits.iter().any(|r| r.copie == format!("construction/{}", k.copie))) {
                let _ = std::fs::remove_file(dc.join(&k.copie));
            }
            if b.reecrits.is_empty() {
                let _ = std::fs::remove_dir_all(&dc);
            }
            fin
        }
        (code, _) => {
            fin.code = code.or(Some("outil_echec"));
            defaire_construction(racines, garde, cle, &etat, &gestes, &mut fin);
            fin
        }
    }
}

/// Défait une construction (depuis ses copies), puis retire la marque et note les gestes à la main. Incomplète (B1) :
/// l'état est GARDÉ sous `etat-laisse.json` avec toutes ses copies, le manifeste marqué `construction_laissee` (retrait
/// refusé) ; jamais une copie effacée.
fn defaire_construction(racines: &Racines, garde: &Path, cle: &str, etat: &crate::mods_construction::EtatConstruction, gestes: &[String], fin: &mut FinConstruction) {
    use crate::mods_construction as mc;
    let travail = garde.join(cle);
    let dc = mc::dossier_construction(&travail);
    let d = mc::defaire(&racines.jeu, &travail, etat);
    fin.laisses = d.laisses;
    let complete = d.complete();
    if !complete {
        fin.echecs.push(format!("{} construction laisses {}", etat.outil, d.laisses));
        // L'état gardé AVANT de toucher au manifeste (jamais le lien copie → fichier perdu).
        let garde_etat = mc::ecrire_etat(&travail, etat).and_then(|_| Ok(std::fs::rename(dc.join("etat.json"), dc.join(mc::ETAT_LAISSE))?));
        if garde_etat.is_err() {
            fin.echecs.push(format!("{} construction etat", etat.outil));
        }
    }
    if modifier_manifeste(garde, cle, |m| {
        m.construction_en_cours = None;
        m.construction_laissee |= !complete;
        if m.a_activer.is_empty() {
            m.a_activer = gestes.to_vec();
        }
    })
    .is_err()
    {
        fin.echecs.push("outil manifeste".into());
    }
    if complete {
        let _ = std::fs::remove_dir_all(&dc);
    }
}

/// Lot 1.77 : les constructions interrompues (coupure, jeu ouvert juste après) : défaites depuis leurs copies, la marque
/// retirée, le mod « à activer ». Un état illisible : rien n'est touché (la marque reste, c'est dit au journal).
pub fn reprendre_constructions_abandonnees(racines: &Racines, garde: &Path) -> Vec<String> {
    let mut echecs = Vec::new();
    for m in installes_dans(garde).into_iter().filter(|m| m.construction_en_cours.is_some()) {
        let outil = m.construction_en_cours.clone().unwrap_or_default();
        let Some(etat) = crate::mods_construction::lire_etat(&garde.join(&m.cle)) else {
            echecs.push(format!("{outil} construction illisible"));
            continue;
        };
        let nom = outil_pose(garde, &outil).map(|o| o.mod_nom).unwrap_or_else(|| outil.clone());
        let mut fin = FinConstruction::default();
        defaire_construction(racines, garde, &m.cle, &etat, &[geste_construire(&nom)], &mut fin);
        echecs.extend(fin.echecs);
    }
    // N1 : une défaite restée incomplète est réessayée (son état gardé, revalidé).
    for m in installes_dans(garde).into_iter().filter(|m| m.construction_laissee && m.construction_en_cours.is_none()) {
        reessayer_construction_laissee(racines, garde, &m, &mut echecs);
    }
    // N4 : une construction coupée AVANT sa marque (rien n'a été lancé) : ses copies seules, sans état ni note.
    for m in installes_dans(garde).into_iter().filter(|m| !m.construction_laissee && m.construction_en_cours.is_none()) {
        nettoyer_construction_sans_etat(garde, &m, &mut echecs);
    }
    echecs
}

/// N1 : relit l'état gardé d'une défaite incomplète (`etat-laisse.json`, revalidé par `etat_sain`), relance la défaite ;
/// COMPLÈTE : la marque `construction_laissee` retirée, le travail nettoyé (rend `true`). Sinon rien ne change (la
/// marque reste, les copies et l'état sont gardés).
fn reessayer_construction_laissee(racines: &Racines, garde: &Path, m: &Manifeste, echecs: &mut Vec<String>) -> bool {
    use crate::mods_construction as mc;
    let travail = garde.join(&m.cle);
    let Some(etat) = mc::lire_etat_laisse(&travail) else {
        echecs.push("construction laissee illisible".into());
        return false;
    };
    let d = mc::defaire(&racines.jeu, &travail, &etat);
    if !d.complete() {
        echecs.push(format!("{} construction laisses {}", etat.outil, d.laisses));
        return false;
    }
    if modifier_manifeste(garde, &m.cle, |x| x.construction_laissee = false).is_err() {
        echecs.push("outil manifeste".into());
        return false;
    }
    let _ = std::fs::remove_dir_all(mc::dossier_construction(&travail));
    true
}

/// N4 : le `construction/` d'un mod sans marque, sans état, sans ancien journal mis de côté, sans note de fichiers
/// laissés, et dont aucun fichier réécrit ne renvoie à une copie : une préparation coupée avant la marque (l'outil n'a
/// jamais été lancé, les copies sont celles de fichiers jamais touchés) — retiré, pour ne pas bloquer la suite.
fn nettoyer_construction_sans_etat(garde: &Path, m: &Manifeste, echecs: &mut Vec<String>) {
    use crate::mods_construction as mc;
    let dc = mc::dossier_construction(&garde.join(&m.cle));
    if crate::garde::lien_entre(garde, &dc) || !std::fs::symlink_metadata(&dc).is_ok_and(|x| x.is_dir()) || !m.reecrits.is_empty() {
        return;
    }
    if ["etat.json", mc::ETAT_LAISSE, "journal-avant", "laissees.json"].iter().any(|n| std::fs::symlink_metadata(dc.join(n)).is_ok()) {
        return;
    }
    if std::fs::remove_dir_all(&dc).is_err() {
        echecs.push("construction sans etat".into());
    }
}

/// M4a (contrat 1.64, packs) : pose des OUTILS SEULS — l'élément `{sorte: "outil", cle}` d'un pack, « posé même sans mod
/// qui l'exige » — dans l'ordre de `d.outils`, chacun avec son manifeste, comme la pose d'un plan les pose : savoir
/// revérifié pour CE jeu, outil sain et de portée `jeu` (un outil pour tout le PC posé seul : pas encore géré), ce qu'il
/// faut en faire (déjà posé à cette révision : rien ; mise à jour seulement si acceptée), ceux qu'il requiert déjà posés
/// ou posés avant lui ici, réglages calculés à blanc. Tout échec DÉFAIT ce qui a été posé dans cette opération (une mise
/// à jour : l'ancienne version remise). Le jeu doit être libre (vérifié par l'appelant juste avant).
pub fn installer_outils_seuls(
    racines: &Racines,
    garde: &Path,
    savoir: &crate::nexus_relais::SavoirNexus,
    d: &DemandeNexus,
    suivi: &mut SuiviPose,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<()> {
    let _verrou = VERROU_OUTILS_PC.lock().unwrap_or_else(|e| e.into_inner());
    let (r, code) = avec_code(|| installer_outils_seuls_interne(racines, garde, savoir, d, suivi, progres));
    if r.is_err() {
        suivi.code = code;
    }
    r
}

fn installer_outils_seuls_interne(
    racines: &Racines,
    garde: &Path,
    savoir: &crate::nexus_relais::SavoirNexus,
    d: &DemandeNexus,
    suivi: &mut SuiviPose,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> Resultat<()> {
    suivi.echecs_defaite.extend(reprendre_mises_a_jour_abandonnees(racines, garde));
    // Lot 1.77 (I1) : une construction interrompue est défaite avant de toucher aux outils.
    suivi.echecs_defaite.extend(reprendre_constructions_abandonnees(racines, garde));
    if !crate::nexus_relais::domaine_valable(&d.domaine) {
        return Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()));
    }
    let sv = verifier_savoir(savoir)?;
    if savoir.jeu.as_deref() != Some(d.domaine.as_str()) {
        return Err(refus_savoir("un autre jeu"));
    }
    let cles: Vec<&str> = d.outils.iter().map(|f| f.outil.cle.as_str()).collect();
    let mut a_faire: Vec<(&OutilFourni, BesoinOutil)> = Vec::new();
    let mut pc_a_faire: Vec<(&OutilFourni, BesoinOutil)> = Vec::new();
    for (k, f) in d.outils.iter().enumerate() {
        let o = &f.outil;
        if !o.sain() {
            suivi.outil_en_echec = Some(o.cle.clone());
            return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
        }
        if o.portee != "jeu" && o.portee != "pc" {
            suivi.outil_en_echec = Some(o.cle.clone());
            return Err(crate::mods_outils::pas_encore_gere("un outil d'une portée inconnue"));
        }
        // M5a : un outil pour tout le PC (un trainer) posé seul, dans le dossier des outils réglé.
        let g = match garde_de_l_outil(o, garde, d.outils_pc.as_ref()) {
            Ok(g) => g,
            Err(e) => {
                suivi.outil_en_echec = Some(o.cle.clone());
                return Err(e);
            }
        };
        let b = besoin_outil(g, o, d.outils_maj.contains(&o.cle))?;
        if b == BesoinOutil::Rien {
            continue;
        }
        if o.portee == "pc" {
            if !o.requiert.is_empty() {
                suivi.outil_en_echec = Some(o.cle.clone());
                return Err(crate::mods_outils::pas_encore_gere("un outil pour tout le PC qui a besoin d'un autre outil"));
            }
            pc_a_faire.push((f, b));
            continue;
        }
        for r in &o.requiert {
            let avant_lui = cles[..k].contains(&r.as_str());
            let deja = outil_pose(garde, r).is_some_and(|m| m.etat == "installe");
            if !avant_lui && !deja {
                suivi.outil_en_echec = Some(o.cle.clone());
                return Err(code("non_couvert", Erreur::Refus(format!("« {} » a besoin d'un autre outil que ce pack n'installe pas : rien n'est installé.", o.nom.trim()))));
            }
        }
        a_faire.push((f, b));
    }
    // Ce qui se vérifie sans rien toucher, AVANT le premier outil.
    let mut prets: Vec<(&OutilFourni, BesoinOutil, PoserMod, PathBuf, Vec<IniCible>, Vec<Pose>)> = Vec::new();
    for (f, b) in a_faire {
        match preparer_outil(racines, garde, f, savoir, &sv) {
            Ok((r, a, ini, adoptes)) => prets.push((f, b, r, a, ini, adoptes)),
            Err(e) => {
                suivi.outil_en_echec = Some(f.outil.cle.clone());
                return Err(e);
            }
        }
    }
    // M5a : les outils pour tout le PC, préparés aussi AVANT de rien toucher (archive, dossier, rien d'écrasé).
    let mut prets_pc: Vec<(&OutilFourni, BesoinOutil, PoserMod, PathBuf, PathBuf)> = Vec::new();
    for (f, b) in pc_a_faire {
        let r = match d.outils_pc.as_ref() {
            Some(op) => preparer_outil_pc(op, f),
            None => Err(Erreur::Refus(SANS_DOSSIER_OUTILS.into())),
        };
        match r {
            Ok((r, a, dossier)) => prets_pc.push((f, b, r, a, dossier)),
            Err(e) => {
                suivi.outil_en_echec = Some(f.outil.cle.clone());
                return Err(e);
            }
        }
    }
    let tous: Vec<IniCible> = prets.iter().flat_map(|p| p.4.iter().cloned()).collect();
    if !tous.is_empty() {
        verifier_ini_a_blanc(racines, garde, &tous)?;
    }
    let mut poses_ici: Vec<String> = Vec::new();
    let mut anciens: Vec<AncienOutil> = Vec::new();
    // M5a : les outils pour tout le PC posés ici (clé, dossier), retirés de leur dossier si la suite échoue.
    let mut poses_pc: Vec<(String, PathBuf)> = Vec::new();
    let defaire_pc = |poses_pc: &[(String, PathBuf)]| -> Vec<String> {
        let mut echecs = Vec::new();
        if let Some(op) = d.outils_pc.as_ref() {
            for (c, dossier) in poses_pc.iter().rev() {
                if desinstaller_racines_avec(&Racines::seulement_jeu(dossier), &op.garde, &crate::mods_outils::cle_manifeste_outil(c), false, true).is_err() {
                    echecs.push(format!("{c} retrait"));
                }
            }
        }
        echecs
    };
    for (f, b, r, a, dossier) in &prets_pc {
        let Some(op) = d.outils_pc.as_ref() else { break };
        let maj = *b == BesoinOutil::MettreAJour;
        if let Err(e) = poser_outil_pc(op, &f.outil, r, a, dossier, d, maj, progres) {
            suivi.echecs_defaite.extend(defaire_pc(&poses_pc));
            suivi.outil_en_echec = Some(f.outil.cle.clone());
            return Err(e);
        }
        if maj {
            // Une mise à jour acceptée et réussie reste (comme pour un mod).
            suivi.outils_poses.push(f.outil.cle.clone());
        } else {
            poses_pc.push((f.outil.cle.clone(), dossier.clone()));
        }
    }
    let defaire_tout = |poses_ici: &[String], anciens: &[AncienOutil]| -> Vec<String> {
        let mut echecs = defaire_pc(&poses_pc);
        for c in poses_ici.iter().rev() {
            if desinstaller_racines_avec(racines, garde, &crate::mods_outils::cle_manifeste_outil(c), false, true).is_err() {
                echecs.push(format!("{c} retrait"));
            }
        }
        for a in anciens.iter().rev() {
            let nom = a.dossier.file_name().map(|n| n.to_string_lossy().chars().take(16).collect::<String>()).unwrap_or_default();
            match remettre_ancien_outil(racines, garde, &a.dossier) {
                Err(_) => echecs.push(format!("{nom} remise")),
                Ok(n) if n > 0 => echecs.push(format!("{nom} reglages laisses {n}")),
                Ok(_) => {}
            }
        }
        echecs
    };
    for (f, b, r, a, ini_outil, adoptes) in &prets {
        let o = &f.outil;
        let mut ini_herite: Vec<crate::mods_outils::IniPosee> = Vec::new();
        // Contrat 1.79 C : les fichiers ADOPTÉS par la version d'avant restent adoptés (reportés, jamais réécrits).
        let mut adoptes = adoptes.clone();
        if *b == BesoinOutil::MettreAJour {
            // L'outil à mettre à jour n'est plus posé (retiré entre-temps) : jamais sauté en silence.
            let Some(m) = outil_pose(garde, &o.cle) else {
                suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
                suivi.outil_en_echec = Some(o.cle.clone());
                return Err(Erreur::Refus(format!("« {} » à mettre à jour n'est plus posé dans ce jeu : rien n'est installé. Relance l'installation du pack.", o.nom.trim())));
            };
            ini_herite = m.ini.clone();
            adoptes = crate::lua_kh::reporter_adoptes(&adoptes, &m.fichiers);
            match retirer_pour_mise_a_jour(racines, garde, &m) {
                Ok(x) => anciens.push(x),
                Err(e) => {
                    suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
                    suivi.outil_en_echec = Some(o.cle.clone());
                    return Err(e);
                }
            }
        }
        if let Err(e) = poser_outil(racines, garde, o, r, a, ini_outil, &ini_herite, &adoptes, d, &sv.ne_jamais_ecraser, &sv.racines, progres) {
            suivi.echecs_defaite.extend(defaire_tout(&poses_ici, &anciens));
            suivi.outil_en_echec = Some(o.cle.clone());
            return Err(e);
        }
        poses_ici.push(o.cle.clone());
    }
    suivi.outils_poses.extend(poses_pc.into_iter().map(|(c, _)| c));
    suivi.outils_poses.extend(poses_ici);
    for a in &anciens {
        let _ = std::fs::remove_dir_all(&a.dossier);
    }
    Ok(())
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

/// ZR1-f1 : `savoir.exe` résolu, RELATIF (nom de la racine, chemin sous elle), à ranger par profil pour relire plus tard
/// la version du programme du jeu (jamais la version elle-même : elle change avec les mises à jour). `None` : absent,
/// `null`, illisible.
pub fn exe_relatif_du_savoir(s: &crate::nexus_relais::SavoirNexus) -> Option<(String, String)> {
    exe_du_savoir(s)
}

/// ZR1-f1 : la version du programme du jeu d'après un `exe` RELATIF rangé (racine, chemin), chemin REVÉRIFIÉ : une racine
/// connue (jamais `appdata_local`), une base sûre, un chemin sûr (sans « .. » ni absolu), un `.exe`, aucun lien sous la
/// base, un fichier présent. `lire` : la lecture de la version (`version_produit` ; un faux dans les tests).
pub fn version_par_exe(racines: &Racines, base: &str, chemin: &str, lire: &dyn Fn(&Path) -> Option<String>) -> Option<String> {
    if base == RACINE_APPDATA_LOCAL || !chemin.to_ascii_lowercase().ends_with(".exe") || crate::decompression::chemin_sur(chemin).as_deref() != Some(chemin) {
        return None;
    }
    let b = racines.base_sure(base).ok()?;
    let exe = b.join(chemin);
    if crate::garde::lien_entre(b, &exe) || !exe.is_file() {
        return None;
    }
    lire(&exe).filter(|v| !v.trim().is_empty())
}

/// M5a : le programme du jeu d'après `savoir.exe` (base sûre, aucun lien sous elle), pour lire son en-tête PE (bits d'un
/// trainer) ; `None` : absent, illisible ou pas un fichier.
pub fn programme_du_jeu(s: &crate::nexus_relais::SavoirNexus, racines: &Racines) -> Option<PathBuf> {
    let (base, chemin) = exe_du_savoir(s)?;
    let b = racines.base_sure(&base).ok()?;
    let exe = b.join(&chemin);
    (!crate::garde::lien_entre(b, &exe) && exe.is_file()).then_some(exe)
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

/// Contrat 1.79 § F.9 (besoin 96) : la FileVersion d'un programme en 4 entiers (`1.0.0.10`), lue dans sa structure
/// FIXE (`VS_FIXEDFILEINFO`, jamais le texte libre de `StringFileInfo`). `None` : pas de ressource de version.
#[cfg(windows)]
pub fn version_fichier_fixe(p: &Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
    let large: Vec<u16> = p.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY : tampon à nous, de la taille annoncée par Windows ; le pointeur rendu par VerQueryValueW est vérifié DANS
    // le tampon, pour toute la taille de la structure, avant d'être lu.
    unsafe {
        let n = GetFileVersionInfoSizeW(PCWSTR(large.as_ptr()), None);
        if n == 0 || n > 16 * 1024 * 1024 {
            return None;
        }
        let mut tampon = vec![0u8; n as usize];
        GetFileVersionInfoW(PCWSTR(large.as_ptr()), None, n, tampon.as_mut_ptr() as *mut _).ok()?;
        let racine: Vec<u16> = "\\".encode_utf16().chain(std::iter::once(0)).collect();
        let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut taille = 0u32;
        if !VerQueryValueW(tampon.as_ptr() as *const _, PCWSTR(racine.as_ptr()), &mut ptr, &mut taille).as_bool() || ptr.is_null() {
            return None;
        }
        let t = std::mem::size_of::<VS_FIXEDFILEINFO>();
        let (debut, fin) = (tampon.as_ptr() as usize, tampon.as_ptr() as usize + tampon.len());
        if (taille as usize) < t || (ptr as usize) < debut || ptr as usize + t > fin {
            return None;
        }
        let f = std::ptr::read_unaligned(ptr as *const VS_FIXEDFILEINFO);
        if f.dwSignature != 0xFEEF_04BD {
            return None;
        }
        Some(format!("{}.{}.{}.{}", f.dwFileVersionMS >> 16, f.dwFileVersionMS & 0xFFFF, f.dwFileVersionLS >> 16, f.dwFileVersionLS & 0xFFFF))
    }
}

#[cfg(not(windows))]
pub fn version_fichier_fixe(_p: &Path) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Besoin 96 : la FileVersion fixe d'un programme de Windows se lit en 4 entiers ; un fichier sans ressource : rien.
    #[cfg(windows)]
    #[test]
    fn la_version_fixe_d_un_programme_se_lit_en_quatre_entiers() {
        let k = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join("kernel32.dll");
        let v = version_fichier_fixe(&k).expect("kernel32 a une version");
        assert!(crate::originaux_kh::version_sure(&v), "{v}");
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("faux.exe"), "MZ faux").unwrap();
        assert_eq!(version_fichier_fixe(&d.path().join("faux.exe")), None);
    }

    #[test]
    fn ne_jamais_ecraser_un_dossier_protege_tout_ce_qui_est_dessous() {
        // KH2 (contrat 1.79 F.1) : `{docs_kh, "Steam"}` résolu sur la base `documents_my_games`.
        let interdits = vec![(RACINE_MY_GAMES.to_string(), "KINGDOM HEARTS HD 1.5+2.5 ReMIX/Steam".to_string())];
        let p = |c: &str| protege_par_ne_jamais_ecraser(&interdits, RACINE_MY_GAMES, c);
        assert!(p("KINGDOM HEARTS HD 1.5+2.5 ReMIX/Steam"), "le dossier lui-même");
        assert!(p("KINGDOM HEARTS HD 1.5+2.5 ReMIX/Steam/76561198000000000/kh2fm.png"), "dessous");
        assert!(p("kingdom hearts hd 1.5+2.5 remix/STEAM/x.dat"), "casse ignorée");
        assert!(!p("KINGDOM HEARTS HD 1.5+2.5 ReMIX/SteamX/x.dat"), "un nom qui commence pareil");
        assert!(!p("KINGDOM HEARTS HD 1.5+2.5 ReMIX/scripts/kh2/a.lua"), "à côté");
        assert!(!p("KINGDOM HEARTS HD 1.5+2.5 ReMIX"), "le parent n'est pas protégé");
        assert!(!protege_par_ne_jamais_ecraser(&interdits, RACINE_JEU, "KINGDOM HEARTS HD 1.5+2.5 ReMIX/Steam/x"), "une autre base");
        // Les savoirs existants (des FICHIERS) gardent leur sens : le fichier exact, casse ignorée, rien d'autre.
        let skyrim = vec![(RACINE_JEU.to_string(), "SkyrimSE.exe".to_string()), ("data".to_string(), "Skyrim.esm".to_string())];
        assert!(protege_par_ne_jamais_ecraser(&skyrim, RACINE_JEU, "skyrimse.EXE"));
        assert!(protege_par_ne_jamais_ecraser(&skyrim, "data", "Skyrim.esm"));
        assert!(!protege_par_ne_jamais_ecraser(&skyrim, RACINE_JEU, "SkyrimSE.exe.bak"));
        assert!(!protege_par_ne_jamais_ecraser(&skyrim, "data", "Skyrim.esm2"));
        assert!(!protege_par_ne_jamais_ecraser(&skyrim, RACINE_JEU, "Data/Skyrim.esm"));
        // Par le chemin commun de la pose.
        let cible = |racine: &str, chemin: &str| Cible { entree: Entree { chemin: chemin.into(), taille: 1 }, racine: racine.into(), chemin: chemin.into() };
        assert!(verifier_ne_jamais_ecraser(&[cible(RACINE_MY_GAMES, "KINGDOM HEARTS HD 1.5+2.5 ReMIX/Steam/1/a.sav")], &interdits).is_err());
        assert!(verifier_ne_jamais_ecraser(&[cible(RACINE_MY_GAMES, "KINGDOM HEARTS HD 1.5+2.5 ReMIX/scripts/kh2/a.lua")], &interdits).is_ok());
    }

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
    fn un_jeu_epic_note_sa_version_et_un_ancien_manifeste_se_lit_toujours() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, garde) = (d.path().join("Epic Games/Games/SkyrimSE"), d.path().join("donnees/jeux/7/mods"));
        std::fs::create_dir_all(&jeu).unwrap();
        let a = d.path().join("mod.zip");
        zip_de(&a, &[("Fix.asi", b"asi")]);
        let f = FichierMod::depuis(&fusion()).unwrap();
        installer_dans(&jeu, &garde, None, Some("1.7.104.0".into()), &a, &f, "Fusion Fix", "abc", "", false, "1", &|_, _, _| {}).unwrap();
        let m = &installes_dans(&garde)[0];
        assert_eq!((m.version_epic.as_deref(), m.steam_buildid.as_deref()), (Some("1.7.104.0"), None));
        let ecrit = std::fs::read_to_string(garde.join(format!("{}.json", f.cle()))).unwrap();
        assert!(ecrit.contains("\"version_epic\"") && !ecrit.contains("steam_buildid"), "un champ vide n'est pas écrit");
        // Un manifeste écrit avant (sans `version_epic`) reste lisible, sans version Epic.
        let mut v: serde_json::Value = serde_json::from_str(&ecrit).unwrap();
        v.as_object_mut().unwrap().remove("version_epic");
        let ancien: Manifeste = serde_json::from_value(v).unwrap();
        assert_eq!(ancien.version_epic, None);
        assert_eq!(ancien.cle, f.cle());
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
        let b = installer_dans(&jeu, &garde, Some("100".into()), None, &a, &f, "Fusion Fix", "abc", "", false, "1", &|_, _, _| {}).unwrap();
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
        RacineSavoir { nom: nom.into(), base: base.into(), chemin: chemin.into(), outil: None }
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

    /// Contrat 1.79 partie D : un mod LOCAL posé par un plan prêt est noté au manifeste par `mod_local` (jamais dans
    /// `mod_id`), sous sa propre clé ; un mod réservé n'y laisse que le libellé neutre ; un plan pour un fichier de Nexus
    /// ne pose jamais un mod local (ni l'inverse).
    #[test]
    fn un_mod_local_est_note_par_mod_local_jamais_par_mod_id() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, _plugins, racines) = bac_skyrim(d.path());
        let a = d.path().join("local.zip");
        archive_skyrim(&a);
        let savoir: SavoirNexus = serde_json::from_value(ex::v(ex::SAVOIR_SKYRIM)).unwrap();
        let nexus = plan_de(ex::PLAN_SKYRIM_PRET);
        let local = PlanNexus { mod_id: None, file_id: None, mod_local: Some("06bc9a0f9e9c331c".into()), ..nexus.clone() };
        let garde = dossier_mods(&jeu);
        let choix: Vec<String> = local.fomod.as_ref().unwrap().etapes.iter().flat_map(|e| e.choix.iter().filter(|c| c.choisi == Some(true)).map(|c| c.id.clone())).collect();
        let dm = DemandeNexus { mod_local: Some("06bc9a0f9e9c331c".into()), mod_nom: NOM_RESERVE.into(), choix: Some(choix), ..demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET) };
        // Le plan d'un fichier de Nexus pour une demande de mod local : refusé, rien n'est posé.
        let e = installer_plan_nexus(&racines, &garde, &a, &savoir, &nexus, &dm, &|_, _, _| {}).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("autre mod")), "{e:?}");
        assert!(installes_dans(&garde).is_empty());
        // Le plan d'un mod local pour une demande de Nexus : refusé aussi.
        let dn = DemandeNexus { mod_local: None, ..dm.clone() };
        assert!(installer_plan_nexus(&racines, &garde, &a, &savoir, &local, &dn, &|_, _, _| {}).is_err());
        installer_plan_nexus(&racines, &garde, &a, &savoir, &local, &dm, &|_, _, _| {}).unwrap();
        let m = installes_dans(&garde).into_iter().next().unwrap();
        assert_eq!(m.cle, cle_local("skyrimspecialedition", "06bc9a0f9e9c331c"));
        assert_ne!(m.cle, cle_nexus("skyrimspecialedition", 173, 292849));
        assert_eq!((m.mod_id, m.file_id, m.mod_local.as_deref()), (None, None, Some("06bc9a0f9e9c331c")));
        assert_eq!((m.depot.as_str(), m.tag.as_str()), ("local/skyrimspecialedition/06bc9a0f9e9c331c", "06bc9a0f9e9c331c"));
        assert_eq!(m.mod_nom, NOM_RESERVE);
        // Les prérequis de Nexus ne le comptent jamais.
        assert!(mods_nexus_poses(&garde, "skyrimspecialedition").is_empty());
        // Le manifeste commun du PC ne contient aucun nom du mod.
        let brut = std::fs::read_to_string(garde.join(format!("{}.json", m.cle))).unwrap();
        assert!(!brut.contains("MP Cost") && !brut.contains("Mod 173"), "{brut}");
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
        // M4a : les choix FOMOD de la pose (ceux du plan réel prêt) sont notés au manifeste.
        let choix: Vec<String> = plan.fomod.as_ref().unwrap().etapes.iter().flat_map(|e| e.choix.iter().filter(|c| c.choisi == Some(true)).map(|c| c.id.clone())).collect();
        assert!(!choix.is_empty());
        // La fiche française du mod, en court, est notée au manifeste (montrée dans « Mes mods », même hors ligne).
        let fiche = FicheCourte { description: Some("Des habitants plus vivants.".into()), ce_que_ca_change: None, public: Some("tous".into()) };
        let dm = DemandeNexus { choix: Some(choix.clone()), fiche_fr: Some(fiche.clone()), ..demande_pour("skyrimspecialedition", 173, 292849, &a, ex::PLAN_SKYRIM_PRET) };
        let b = installer_plan_nexus(&racines, &garde, &a, &savoir, &plan, &dm, &|_, _, _| {}).unwrap();
        assert_eq!(b.remplaces, 1);
        assert_eq!(installes_dans(&garde)[0].choix.as_ref(), Some(&choix));
        assert_eq!(installes_dans(&garde)[0].fiche_fr.as_ref(), Some(&fiche));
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
        // MS1 : sans nom connu, une tournure — jamais le numéro (« mod 2380 »).
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("de : un autre mod (son nom n'est pas connu). Pose-le avant") && !m.contains("2380")), "{e:?}");
        // Avec le nom lu dans la fiche : dit par son nom.
        let noms = std::collections::HashMap::from([(2380, "RED4ext".to_string())]);
        let e = installer_plan_nexus(&racines, &garde, &ax, &savoir, &pax, &DemandeNexus { noms_prerequis: noms, ..dax.clone() }, &|_, _, _| {}).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("de : « RED4ext ». Pose-le avant") && !m.contains("2380")), "{e:?}");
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

    /// ZR1-f1 : la version relue sur un `exe` RELATIF rangé, chemin revérifié (faux lecteur : rien de Windows n'est lu).
    #[test]
    fn la_version_se_relit_sur_un_exe_range_reverifie() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, _my, racines) = bac_a_sable(d.path());
        std::fs::create_dir_all(jeu.join("bin")).unwrap();
        std::fs::write(jeu.join("bin/SkyrimSE.exe"), b"MZ").unwrap();
        std::fs::write(jeu.join("bin/x.dll"), b"MZ").unwrap();
        let lire = |_: &Path| Some("1.7.104.0".to_string());
        assert_eq!(version_par_exe(&racines, "jeu", "bin/SkyrimSE.exe", &lire).as_deref(), Some("1.7.104.0"));
        assert_eq!(version_par_exe(&racines, "jeu", "bin/SKYRIMSE.EXE", &lire).as_deref(), Some("1.7.104.0"), "casse de Windows");
        for (base, chemin) in [("jeu", "../x.exe"), ("jeu", "bin/absent.exe"), ("jeu", "bin/x.dll"), ("appdata_local", "bin/SkyrimSE.exe"), ("inconnue", "bin/SkyrimSE.exe"), ("jeu", "C:/bin/SkyrimSE.exe"), ("jeu", "bin\\SkyrimSE.exe")] {
            assert_eq!(version_par_exe(&racines, base, chemin, &lire), None, "{base} {chemin}");
        }
        assert_eq!(version_par_exe(&racines, "jeu", "bin/SkyrimSE.exe", &|_: &Path| Some("  ".into())), None, "version vide");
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
        // M3b : un outil de portée « pc » sans dossier des outils de mods connu : refusé (jamais posé ailleurs).
        let mut pc = outil.clone();
        pc.portee = "pc".into();
        assert_eq!(pose(&savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: pc, archive: Some(ar.clone()) }])).unwrap_err().to_string(), SANS_DOSSIER_OUTILS);
        // Une portée inconnue : pas encore gérée.
        let mut autre_portee = outil.clone();
        autre_portee.portee = "galaxie".into();
        assert!(pose(&savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: autre_portee, archive: Some(ar.clone()) }])).unwrap_err().to_string().contains("pas encore gérée"));
        // L'archive de l'outil n'est pas celle du registre.
        let mut autre = outil.clone();
        autre.fichier.sha256 = "0".repeat(64);
        assert!(matches!(pose(&savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: autre, archive: Some(ar.clone()) }])), Err(Erreur::Conflit(_))));
        // M3b : sous Fluffy, un plan qui poserait dans le jeu (poser_mod, ini_cle) : refusé, jamais de mélange.
        let mut fluffy = ex::v(ex3::SAVOIR_RE4);
        fluffy["gestionnaire"] = "fluffy".into();
        let e = pose(&serde_json::from_value(fluffy).unwrap(), &plan_re4(), &demande_re4(&a, fourni())).unwrap_err();
        assert!(e.to_string().contains("Fluffy Mod Manager") && e.to_string().contains("ne pose rien"), "{e}");
        // OpenKH (ou un gestionnaire inconnu) : pas suivi par Frogtend.
        let mut openkh = ex::v(ex3::SAVOIR_RE4);
        openkh["gestionnaire"] = "openkh".into();
        assert!(pose(&serde_json::from_value(openkh).unwrap(), &plan_re4(), &demande_re4(&a, fourni())).unwrap_err().to_string().contains("OpenKH"));
        // Un geste à la main d'une forme inconnue : refus prudent.
        let mut p = plan_re4_v();
        p["a_la_main"] = serde_json::json!(["Dans Fluffy, coche le mod"]);
        assert!(pose(&savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, fourni())).unwrap_err().to_string().contains("geste"));
        // M3b : un dépôt chez un outil alors que Frogtend pose lui-même les mods de ce jeu : refusé.
        let mut p = plan_re4_v();
        p["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "deposer_archive", "vers_racine": "jeu", "vers": "x/"}));
        assert!(pose(&savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, fourni())).unwrap_err().to_string().contains("confié à un gestionnaire"));
        // Lot 1.77 : une commande qu'aucun outil exigé ne porte (le registre ne la décrit pas) : refus, rien n'est installé.
        let mut p = plan_re4_v();
        p["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "executer_outil", "commande": "reshade_installer"}));
        assert_eq!(pose(&savoir_re4(), &serde_json::from_value(p).unwrap(), &demande_re4(&a, fourni())).unwrap_err().to_string(), crate::mods_outils::commande_hors_regles().to_string());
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

    // --- M3b (04/12) : le contrat 1.63, lot 2, sur ses exemples RÉELS (D4a fluffy, D4b savoir confié à Fluffy, D4c plan
    // sous Fluffy, D3 bis, plan a_obtenir complet). L'archive de Fluffy est FABRIQUÉE ici d'après son `installation`
    // (Data/, fmodex64.dll, Modmanager.exe, unrar.dll, Updater.exe, et ce qui est ignoré) ; l'empreinte et la taille de
    // l'outil du registre sont remplacées par celles de l'archive fabriquée. Tout se passe dans des dossiers temporaires.

    /// Le nom d'origine (fabriqué, forme de Nexus) de l'archive du mod 3169/17791.
    const NOM_SKIP_INTRO: &str = "Skip Intro Movies for RE4R-3169-1-0-1680000000.zip";

    /// Fluffy Mod Manager fabriqué (`modmanager` : le contenu de Modmanager.exe) ; rend l'outil RÉEL D4a avec l'empreinte et
    /// la taille de cette archive.
    fn fluffy(d: &Path, modmanager: &[u8], avec_updater: bool) -> (crate::nexus_relais::OutilNexus, PathBuf) {
        let a = d.join(format!("Fluffy-{}-{avec_updater}.zip", modmanager.len()));
        let mut l: Vec<(&str, &[u8])> = vec![
            ("Data/Data.pkg", b"pkg"),
            ("Data/MiniGames.pkg", b"mini"),
            ("Data/Wallpapers.pkg", b"wall"),
            ("Data/default.cfg", b"defaut"),
            ("Data/Version/modmanager.txt", b"3.020"),
            ("fmodex64.dll", b"fmod"),
            ("Modmanager.exe", modmanager),
            ("unrar.dll", b"unrar"),
            ("Legalese/licence.txt", b"legal"),
            ("change-log.txt", b"log"),
            ("readme.txt", b"lis-moi"),
        ];
        if avec_updater {
            l.push(("Updater.exe", b"maj"));
        }
        zip_de(&a, &l);
        let mut o: crate::nexus_relais::OutilNexus = serde_json::from_str(ex3::OUTIL_FLUFFY_D4A).unwrap();
        o.fichier.sha256 = crate::sauvegarde::empreinte(&a).unwrap();
        o.fichier.taille_octets = std::fs::metadata(&a).unwrap().len();
        if !avec_updater {
            // Une version sans Updater.exe : sa règle n'existe plus.
            let mut i = o.installation[0].clone();
            let r: Vec<Value> = i["regles"].as_array().unwrap().iter().filter(|r| r["depuis"] != "Updater.exe").cloned().collect();
            i["regles"] = Value::Array(r);
            o.installation = vec![i];
        }
        (o, a)
    }

    /// Le plan RÉEL D4c, sans son `archive_sha256` (l'archive des tests est fabriquée).
    fn plan_fluffy_v() -> Value {
        let mut p = ex::v(ex3::PLAN_RE4_FLUFFY_D4C);
        p.as_object_mut().unwrap().remove("archive_sha256");
        p
    }

    fn plan_fluffy() -> crate::nexus_relais::PlanNexus {
        serde_json::from_value(plan_fluffy_v()).unwrap()
    }

    fn savoir_fluffy() -> crate::nexus_relais::SavoirNexus {
        savoir_de(ex3::SAVOIR_RE4_FLUFFY_D4B)
    }

    /// Les dossiers des outils du PC d'un bac à sable (jamais les vraies données de Frogtend).
    fn outils_pc_bac(d: &Path) -> OutilsPc {
        OutilsPc { dossier: d.join("outils-mods"), garde: d.join("donnees").join("outils-pc") }
    }

    /// La demande d'une pose du plan D4c, avec Fluffy fourni et le nom d'origine de l'archive.
    fn demande_fluffy(a: &Path, op: &OutilsPc, outils: Vec<OutilFourni>) -> DemandeNexus {
        DemandeNexus { outils, outils_pc: Some(op.clone()), nom_archive: Some(NOM_SKIP_INTRO.into()), ..demande_pour("residentevil42023", 3169, 17791, a, ex3::PLAN_RE4_FLUFFY_D4C) }
    }

    #[test]
    fn les_exemples_reels_du_lot_2_se_lisent() {
        // D4a : Fluffy, portée « pc », installé dans SON dossier (base `outil`), ses avertissements typés.
        let o: crate::nexus_relais::OutilNexus = serde_json::from_str(ex3::OUTIL_FLUFFY_D4A).unwrap();
        assert!(o.sain());
        assert_eq!((o.cle.as_str(), o.portee.as_str(), o.revision.as_str(), o.place_disque_octets), ("fluffy", "pc", "216c0d7b4356", 24_832_671));
        let a = crate::nexus_relais::analyser_actions(&o.installation).unwrap();
        let [crate::nexus_relais::ActionPlan::PoserMod(p)] = a.as_slice() else { panic!() };
        assert!(p.regles.iter().all(|r| r.vers_racine == RACINE_OUTIL) && p.regles.len() == 5);
        let av = crate::nexus_relais::avertissements_lus(&o.avertissements);
        assert_eq!((av[0].sorte.as_str(), av[0].quand.as_str(), av[1].sorte.as_str(), av[1].quand.as_str()), ("administrateur", "lancement", "verification_steam", "installation"));
        // D4b : le savoir confié à Fluffy (racine `fluffy_mods` de base `outil`), revérifié.
        let s = savoir_fluffy();
        let sv = verifier_savoir(&s).unwrap();
        assert_eq!(gestionnaire_du_savoir(&s).unwrap(), Gestionnaire::Fluffy);
        let r = sv.racines.iter().find(|r| r.nom == "fluffy_mods").unwrap();
        assert_eq!((r.base.as_str(), r.outil.as_deref(), r.chemin.as_str()), ("outil", Some("fluffy"), "Games/RE4R"));
        verifier_gestionnaire(&s, false).unwrap();
        // D4c : installer_outil fluffy puis deposer_archive (fluffy_mods, Mods/), un geste, trois avertissements.
        let p = plan_fluffy();
        let a = crate::nexus_relais::analyser_actions(&p.actions).unwrap();
        assert!(matches!(&a[0], crate::nexus_relais::ActionPlan::InstallerOutil(c) if c == "fluffy"));
        assert!(matches!(&a[1], crate::nexus_relais::ActionPlan::DeposerArchive { vers_racine, vers } if vers_racine == "fluffy_mods" && vers == "Mods/"));
        assert_eq!(crate::nexus_relais::gestes_a_la_main(&p.a_la_main).unwrap(), vec!["Ouvrir Fluffy Mod Manager et activer « Skip Intro Movies for RE4R »".to_string()]);
        assert_eq!(crate::nexus_relais::avertissements_lus(&p.avertissements).len(), 3);
        // D3 bis : la forme du lot 1 (outil, réglage, pose) ; le savoir de Frogtend.
        let b: crate::nexus_relais::PlanNexus = plan_de(ex3::PLAN_RE4_D3_BIS);
        assert_eq!(crate::nexus_relais::analyser_actions(&b.actions).unwrap().len(), 3);
        assert_eq!(b.revision_plan.as_deref(), Some("ef0ca136"));
        // Le plan a_obtenir complet : un arrêt, avec ses avertissements attendus et ses gestes (vides).
        let v = ex::v(ex3::PLAN_A_OBTENIR_5138);
        let crate::nexus_relais::ReponsePlan::Arret { etat, avertissements, a_la_main, .. } = crate::nexus_relais::lire_plan(&v, "residentevil42023", 5138, 19410).unwrap() else { panic!() };
        assert_eq!((etat.as_str(), avertissements.len(), a_la_main.len()), ("a_obtenir", 1, 0));
    }

    #[test]
    fn deposer_archive_d_une_autre_forme_est_refuse() {
        let base = || serde_json::json!({"action": "deposer_archive", "vers_racine": "fluffy_mods", "vers": "Mods/"});
        crate::nexus_relais::analyser_actions(&[base()]).unwrap();
        for (k, v) in [
            ("vers", serde_json::json!("")),
            ("vers", serde_json::json!("/")),
            ("vers", serde_json::json!("Mods")),
            ("vers", serde_json::json!("../Mods/")),
            ("vers", serde_json::json!("C:/Mods/")),
            ("vers", serde_json::json!("/Mods/")),
            ("vers", serde_json::json!("CON/")),
            ("vers", serde_json::json!(3)),
            ("vers_racine", serde_json::json!("")),
            ("vers_racine", serde_json::json!("a\nb")),
        ] {
            let mut a = base();
            a[k] = v.clone();
            assert!(crate::nexus_relais::analyser_actions(&[a]).is_err(), "{k} = {v}");
        }
        let mut a = base();
        a.as_object_mut().unwrap().remove("vers");
        assert!(crate::nexus_relais::analyser_actions(&[a]).is_err());
    }

    #[test]
    fn une_racine_d_outil_mal_formee_fait_refuser_le_savoir() {
        let ok = RacineSavoir { nom: "fluffy_mods".into(), base: "outil".into(), chemin: "Games/RE4R".into(), outil: Some("fluffy".into()) };
        verifier_racines(std::slice::from_ref(&ok)).unwrap();
        for faux in [
            RacineSavoir { outil: None, ..ok.clone() },
            RacineSavoir { outil: Some("trainer:12".into()), ..ok.clone() },
            RacineSavoir { outil: Some("../x".into()), ..ok.clone() },
            RacineSavoir { chemin: String::new(), ..ok.clone() },
            RacineSavoir { chemin: "../Games".into(), ..ok.clone() },
            RacineSavoir { chemin: "C:/Games".into(), ..ok.clone() },
            RacineSavoir { nom: "outil".into(), ..ok.clone() },
            RacineSavoir { nom: "jeu".into(), ..ok.clone() },
            // Une clé d'outil sur une autre base : refusée.
            RacineSavoir { base: "jeu".into(), ..ok.clone() },
        ] {
            assert!(verifier_racines(std::slice::from_ref(&faux)).is_err(), "{faux:?}");
        }
        // « outil » nu n'est jamais une racine (il lui faut sa clé) ; une pose (poser_mod) dans un outil : refusée.
        assert!(racine_nommee(std::slice::from_ref(&ok), "outil").is_err());
        let p = PoserMod { regles: vec![Regle { depuis: String::new(), vers_racine: "fluffy_mods".into(), vers: "Mods/".into() }], ignorer: vec![] };
        let e = Entree { chemin: "a.pak".into(), taille: 1 };
        assert!(plan_regles(&[e], std::slice::from_ref(&ok), &p).unwrap_err().to_string().contains("outil"));
    }

    #[test]
    fn le_dossier_des_outils_est_reverifie() {
        let d = tempfile::tempdir().unwrap();
        let op = outils_pc_bac(d.path());
        assert!(op.dossier_de("fluffy").unwrap().ends_with("fluffy"));
        assert!(op.dossier_de("trainer:12").is_err() && op.dossier_de("CON").is_err() && op.dossier_de("Fluffy").is_err());
        assert!(OutilsPc { dossier: PathBuf::from("outils"), ..op.clone() }.dossier_sur().is_err(), "relatif");
        // Le dossier de l'outil occupé par un FICHIER : refus.
        std::fs::create_dir_all(&op.dossier).unwrap();
        std::fs::write(op.dossier.join("fluffy"), b"x").unwrap();
        assert!(op.dossier_de("fluffy").is_err());
        // Une jonction sur le chemin du dossier des outils : refus (jamais suivi).
        let vrai = d.path().join("vrai");
        std::fs::create_dir_all(&vrai).unwrap();
        let lien = d.path().join("lien");
        let ok = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&lien).arg(&vrai).output().is_ok_and(|o| o.status.success());
        if ok {
            let par_lien = OutilsPc { dossier: lien.join("outils-mods"), ..op.clone() };
            assert!(par_lien.dossier_sur().unwrap_err().to_string().contains("lien"));
            assert!(par_lien.dossier_de("fluffy").is_err());
            let _ = std::fs::remove_dir(&lien);
        } else {
            eprintln!("JONCTION impossible ici : partie du test sans objet");
        }
    }

    #[test]
    fn re4_sous_fluffy_installe_fluffy_puis_depose_l_archive_intacte_et_tout_se_retire_dans_l_ordre() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let avant_jeu = sans_frogtend(&jeu);
        let (outil, ar) = fluffy(d.path(), b"Fluffy 3.020", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut suivi = SuiviPose::default();
        let fiche = FicheCourte { description: Some("Passe les vidéos du début.".into()), ce_que_ca_change: Some("Le jeu démarre plus vite.".into()), public: Some("tous".into()) };
        let dm = DemandeNexus { fiche_fr: Some(fiche.clone()), ..demande_fluffy(&a, &op, vec![OutilFourni { outil: outil.clone(), archive: Some(ar.clone()) }]) };
        let b = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &dm, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(b, Bilan { ajoutes: 1, remplaces: 0, identiques: 0 });
        // Un mod confié à Fluffy garde aussi sa fiche française au manifeste.
        assert_eq!(installes_dans(&garde).iter().find(|m| m.outil.is_none()).and_then(|m| m.fiche_fr.clone()), Some(fiche));
        assert_eq!(suivi, SuiviPose { outils_poses: vec!["fluffy".into()], ..Default::default() });
        // Le jeu : RIEN n'y est posé (seulement le manifeste du mod dans la garde de Frogtend).
        assert_eq!(sans_frogtend(&jeu), avant_jeu);
        // Fluffy : SEULEMENT les fichiers de ses règles, dans son dossier réglé (Legalese, journal et lisez-moi ignorés).
        let dossier = op.dossier.join("fluffy");
        let fichiers: Vec<String> = tous(&dossier).into_iter().map(|(p, _)| p.to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(
            fichiers,
            vec![
                "Data/Data.pkg",
                "Data/MiniGames.pkg",
                "Data/Version/modmanager.txt",
                "Data/Wallpapers.pkg",
                "Data/default.cfg",
                format!("Games/RE4R/Mods/{NOM_SKIP_INTRO}").as_str(),
                "Modmanager.exe",
                "Updater.exe",
                "fmodex64.dll",
                "unrar.dll",
            ]
        );
        // L'archive du mod : INTACTE, sous son nom d'origine (octets comptés).
        let deposee = dossier.join("Games/RE4R/Mods").join(NOM_SKIP_INTRO);
        assert_eq!(std::fs::read(&deposee).unwrap(), std::fs::read(&a).unwrap());
        // Le manifeste de Fluffy : dans les données de Frogtend (jamais dans un jeu), portée « pc », dossier résolu noté.
        let mo = outil_pose(&op.garde, "fluffy").unwrap();
        assert_eq!(mo.outil.as_ref().unwrap().portee, "pc");
        assert_eq!(mo.dossier_outil.as_deref(), Some(dossier.to_string_lossy().as_ref()));
        assert!(outil_pose(&garde, "fluffy").is_none());
        // Le mod : « posé, à activer », son dépôt noté (outil, racine, chemin, empreinte), Fluffy exigé.
        let mm = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(3169)).unwrap();
        assert_eq!(mm.etat, "installe");
        assert!(mm.fichiers.is_empty() && mm.ini.is_empty() && mm.activation.is_none());
        assert_eq!(mm.outils_requis, vec!["fluffy".to_string()]);
        assert_eq!(mm.a_activer.len(), 1);
        let dep = mm.archive_deposee.clone().unwrap();
        assert_eq!((dep.outil.as_str(), dep.racine.as_str(), dep.chemin.as_str(), dep.nom.as_str()), ("fluffy", "Games/RE4R", format!("Games/RE4R/Mods/{NOM_SKIP_INTRO}").as_str(), NOM_SKIP_INTRO));
        assert_eq!(dep.sha256, crate::sauvegarde::empreinte(&a).unwrap());
        assert_eq!(depots_actifs(&op, "fluffy", &dossier), 1);
        // Fluffy écrit son état (config.cfg) : jamais touché ensuite.
        std::fs::write(dossier.join("Data/config.cfg"), b"etat de Fluffy").unwrap();
        // Fluffy ne se retire pas tant qu'un mod lui est confié.
        assert_eq!(desinstaller_outil_pc(&op, "fluffy").unwrap_err().to_string(), OUTIL_PC_UTILISE);
        // Le retrait par le chemin général : refusé (il oublierait l'archive déposée).
        assert!(desinstaller_racines(&racines, &garde, &mm.cle, false).is_err());
        // installed.ini de Fluffy : un INDICE seulement, lu, jamais écrit.
        assert!(!indice_encore_active(&dep));
        let ini = dossier.join("Games/RE4R/installed.ini");
        std::fs::write(&ini, format!("[mods]\r\n{NOM_SKIP_INTRO}=1\r\n")).unwrap();
        assert!(indice_encore_active(&dep));
        // Sans le oui de la personne (« As-tu désactivé… ? ») : rien n'est retiré.
        assert!(desinstaller_depot(&garde, &op, &mm.cle, false).is_err());
        assert!(deposee.exists());
        // Avec : seulement l'archive déposée ; installed.ini et le reste de Fluffy intacts.
        let ini_avant = std::fs::read(&ini).unwrap();
        let r = desinstaller_depot(&garde, &op, &mm.cle, true).unwrap();
        assert_eq!(r, RetraitDepot::default());
        assert!(!deposee.exists());
        assert_eq!(std::fs::read(&ini).unwrap(), ini_avant, "installed.ini jamais modifié");
        assert!(installes_dans(&garde).is_empty());
        assert_eq!(depots_actifs(&op, "fluffy", &dossier), 0);
        // Puis Fluffy : seuls les fichiers de ses règles partent ; Games/ et son état restent, son dossier aussi.
        let rf = desinstaller_outil_pc(&op, "fluffy").unwrap();
        assert!(rf.gardes.is_empty());
        let restes: Vec<String> = tous(&dossier).into_iter().map(|(p, _)| p.to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(restes, vec!["Data/config.cfg", "Games/RE4R/installed.ini"]);
        assert!(outil_pose(&op.garde, "fluffy").is_none());
        assert_eq!(sans_frogtend(&jeu), avant_jeu);
    }

    #[test]
    fn une_archive_deposee_changee_depuis_est_gardee_et_dite() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (outil, ar) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        let deposee = op.dossier.join("fluffy/Games/RE4R/Mods").join(NOM_SKIP_INTRO);
        std::fs::write(&deposee, b"changee par la personne").unwrap();
        let cle = cle_nexus("residentevil42023", 3169, 17791);
        let r = desinstaller_depot(&garde, &op, &cle, true).unwrap();
        assert!(r.archive_changee && !r.archive_absente);
        assert_eq!(std::fs::read(&deposee).unwrap(), b"changee par la personne");
        assert!(installes_dans(&garde).is_empty());
        // Le dépôt est oublié avec son manifeste : l'archive changée reste chez Fluffy, qui ne touche jamais Games/.
        assert_eq!(depots_actifs(&op, "fluffy", &op.dossier.join("fluffy")), 0, "le dépôt est oublié avec son manifeste");
    }

    #[test]
    fn un_depot_impossible_ne_pose_rien_meme_pas_fluffy() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (outil, ar) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let fourni = || vec![OutilFourni { outil: outil.clone(), archive: Some(ar.clone()) }];
        let pose = |dm: &DemandeNexus, p: &crate::nexus_relais::PlanNexus| installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), p, dm, &|_, _, _| {});
        let rien = || {
            assert!(installes_dans(&garde).is_empty());
            assert!(outil_pose(&op.garde, "fluffy").is_none());
            assert!(!op.dossier.join("fluffy").join("Modmanager.exe").exists());
        };
        // Sans nom d'origine, un nom dangereux, ou d'une autre sorte que l'archive (7z pour un zip) : refusé.
        for nom in [None, Some("../x.zip"), Some("a/b.zip"), Some("CON.zip"), Some("mod.exe"), Some("mod.7z"), Some(" x.zip")] {
            let dm = DemandeNexus { nom_archive: nom.map(String::from), ..demande_fluffy(&a, &op, fourni()) };
            assert!(pose(&dm, &plan_fluffy()).is_err(), "{nom:?}");
            rien();
        }
        // Sans dossier des outils connu : refusé.
        let dm = DemandeNexus { outils_pc: None, ..demande_fluffy(&a, &op, fourni()) };
        assert_eq!(pose(&dm, &plan_fluffy()).unwrap_err().to_string(), SANS_DOSSIER_OUTILS);
        rien();
        // Une archive du même nom déjà chez Fluffy : jamais écrasée.
        let mods = op.dossier.join("fluffy/Games/RE4R/Mods");
        std::fs::create_dir_all(&mods).unwrap();
        std::fs::write(mods.join(NOM_SKIP_INTRO), b"celle de la personne").unwrap();
        assert!(pose(&demande_fluffy(&a, &op, fourni()), &plan_fluffy()).unwrap_err().to_string().contains("écrase"));
        assert_eq!(std::fs::read(mods.join(NOM_SKIP_INTRO)).unwrap(), b"celle de la personne");
        rien();
        std::fs::remove_file(mods.join(NOM_SKIP_INTRO)).unwrap();
        // FOMOD avec options sous Fluffy : refus prudent.
        let mut p = plan_fluffy_v();
        p["fomod"] = serde_json::json!({"etapes": [{"titre_fr": "Options", "choix": [{"id": "a", "nom_fr": "A"}]}]});
        assert!(pose(&demande_fluffy(&a, &op, fourni()), &serde_json::from_value(p).unwrap()).unwrap_err().to_string().contains("options"));
        rien();
        // Sous Fluffy, un plan qui poserait aussi dans le jeu : refusé (jamais de mélange).
        let mut p = plan_fluffy_v();
        p["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "poser_mod", "regles": [{"depuis": "", "vers_racine": "jeu", "vers": "natives/"}], "ignorer": []}));
        assert!(pose(&demande_fluffy(&a, &op, fourni()), &serde_json::from_value(p).unwrap()).unwrap_err().to_string().contains("ne pose rien"));
        rien();
        // Un dépôt chez un outil que le plan n'installe pas, ou hors de Games/ : refusé.
        let mut p = plan_fluffy_v();
        p["actions"].as_array_mut().unwrap().remove(0);
        assert!(pose(&demande_fluffy(&a, &op, fourni()), &serde_json::from_value(p).unwrap()).is_err());
        rien();
        let mut s = ex::v(ex3::SAVOIR_RE4_FLUFFY_D4B);
        s["racines"][2]["chemin"] = "Data".into();
        assert!(installer_plan_nexus(&racines, &garde, &a, &serde_json::from_value(s).unwrap(), &plan_fluffy(), &demande_fluffy(&a, &op, fourni()), &|_, _, _| {}).is_err());
        rien();
    }

    #[test]
    fn changer_de_gestionnaire_avec_des_mods_poses_est_refuse() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        // Un mod posé par Frogtend (lot 1, D3), puis le jeu confié à Fluffy : refus, rien de déposé.
        let (rf, arf) = reframework(d.path(), b"DLL");
        installer_plan_nexus(&racines, &garde, &a, &savoir_re4(), &plan_re4(), &demande_re4(&a, vec![OutilFourni { outil: rf, archive: Some(arf) }]), &|_, _, _| {}).unwrap();
        let (outil, ar) = fluffy(d.path(), b"Fluffy", true);
        let a2 = d.path().join("autre.zip");
        archive_skip_intro(&a2);
        let mut p = plan_fluffy_v();
        p["mod_id"] = 4000.into();
        let mut dm = DemandeNexus { mod_id: 4000, ..demande_fluffy(&a2, &op, vec![OutilFourni { outil: outil.clone(), archive: Some(ar.clone()) }]) };
        dm.sha256_archive = crate::sauvegarde::empreinte(&a2).unwrap();
        let e = installer_plan_nexus(&racines, &garde, &a2, &savoir_fluffy(), &serde_json::from_value(p).unwrap(), &dm, &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("retire d'abord les mods posés"), "{e}");
        assert!(outil_pose(&op.garde, "fluffy").is_none());
        // À l'inverse : un mod déposé chez Fluffy, puis le jeu rendu à Frogtend (D3 bis) : refus.
        let d2 = tempfile::tempdir().unwrap();
        let (jeu2, racines2) = bac_re4(d2.path());
        let garde2 = dossier_mods(&jeu2);
        let op2 = outils_pc_bac(d2.path());
        installer_plan_nexus(&racines2, &garde2, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op2, vec![OutilFourni { outil, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        let mut bis = ex::v(ex3::PLAN_RE4_D3_BIS);
        bis.as_object_mut().unwrap().remove("archive_sha256");
        bis["mod_id"] = 4000.into();
        let mut s = ex::v(ex3::SAVOIR_RE4);
        s["revision"] = "2026-12-04.12".into();
        let (rf2, arf2) = reframework(d2.path(), b"DLL");
        let dm = DemandeNexus { mod_id: 4000, revision_plan_acceptee: Some("ef0ca136".into()), sha256_archive: crate::sauvegarde::empreinte(&a2).unwrap(), ..demande_re4(&a2, vec![OutilFourni { outil: rf2, archive: Some(arf2) }]) };
        let e = installer_plan_nexus(&racines2, &garde2, &a2, &serde_json::from_value(s).unwrap(), &serde_json::from_value(bis).unwrap(), &dm, &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("retire d'abord les mods posés"), "{e}");
        assert!(!jeu2.join("dinput8.dll").exists(), "REFramework n'est pas posé non plus");
    }

    #[test]
    fn sous_fluffy_reframework_reste_un_outil_pose_avant_fluffy() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (rf, arf) = reframework(d.path(), b"DLL REFramework");
        let (fl, arfl) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        let mut p = plan_fluffy_v();
        p["actions"].as_array_mut().unwrap().insert(0, serde_json::json!({"action": "installer_outil", "cle": "reframework"}));
        let dm = demande_fluffy(&a, &op, vec![OutilFourni { outil: rf, archive: Some(arf) }, OutilFourni { outil: fl, archive: Some(arfl) }]);
        let mut suivi = SuiviPose::default();
        installer_plan_nexus_complet(&racines, &garde, &a, &savoir_fluffy(), &serde_json::from_value(p).unwrap(), &dm, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, vec!["reframework".to_string(), "fluffy".to_string()]);
        assert_eq!(std::fs::read(jeu.join("dinput8.dll")).unwrap(), b"DLL REFramework");
        assert!(outil_pose(&garde, "reframework").is_some() && outil_pose(&op.garde, "fluffy").is_some());
    }

    #[test]
    fn un_depot_qui_echoue_defait_fluffy_pose_dans_la_meme_operation() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (fl, arfl) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        // Le dossier de dépôt occupé par un FICHIER (créé après la préparation, simulé dès le départ ici par un fichier
        // « Mods » sous Games/RE4R) : la copie échoue, Fluffy (posé dans cette opération) est retiré.
        let racine = op.dossier.join("fluffy/Games/RE4R");
        std::fs::create_dir_all(&racine).unwrap();
        std::fs::write(racine.join("Mods"), b"un fichier").unwrap();
        let mut suivi = SuiviPose::default();
        let dm = demande_fluffy(&a, &op, vec![OutilFourni { outil: fl, archive: Some(arfl) }]);
        assert!(installer_plan_nexus_complet(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &dm, &mut suivi, &|_, _, _| {}).is_err());
        assert!(suivi.outils_poses.is_empty() && suivi.echecs_defaite.is_empty(), "{suivi:?}");
        assert!(outil_pose(&op.garde, "fluffy").is_none());
        assert!(!op.dossier.join("fluffy/Modmanager.exe").exists());
        assert!(installes_dans(&garde).is_empty());
        assert_eq!(std::fs::read(racine.join("Mods")).unwrap(), b"un fichier", "Games/ jamais touché");
    }

    #[test]
    fn une_installation_de_fluffy_qui_toucherait_ses_reglages_ou_games_est_refusee() {
        let d = tempfile::tempdir().unwrap();
        let op = outils_pc_bac(d.path());
        assert!(protege_par_l_outil("fluffy", "Data/config.cfg") && protege_par_l_outil("fluffy", "data/GAMEINFO.bin") && protege_par_l_outil("fluffy", "Games/RE4R/installed.ini"));
        assert!(!protege_par_l_outil("fluffy", "Data/default.cfg") && !protege_par_l_outil("reframework", "Games/x"));
        for intrus in ["Data/config.cfg", "Data/GameInfo.bin", "Games/RE4R/installed.ini"] {
            let a = d.path().join(format!("intrus-{}.zip", intrus.len()));
            zip_de(&a, &[("Data/Data.pkg", b"pkg"), (intrus, b"x"), ("Modmanager.exe", b"exe")]);
            let mut o: crate::nexus_relais::OutilNexus = serde_json::from_str(ex3::OUTIL_FLUFFY_D4A).unwrap();
            o.fichier.sha256 = crate::sauvegarde::empreinte(&a).unwrap();
            o.installation = vec![serde_json::json!({"action": "poser_mod", "regles": [{"depuis": "Data/", "vers_racine": "outil", "vers": "Data/"}, {"depuis": "Games/", "vers_racine": "outil", "vers": "Games/"}, {"depuis": "Modmanager.exe", "vers_racine": "outil", "vers": "Modmanager.exe"}], "ignorer": []})];
            let e = preparer_outil_pc(&op, &OutilFourni { outil: o, archive: Some(a) }).unwrap_err();
            assert!(e.to_string().contains("réglages"), "{intrus} : {e}");
        }
        // Une règle vers une autre base que son dossier : pas encore gérée.
        let (mut o, a) = fluffy(d.path(), b"F", true);
        o.installation[0]["regles"][0]["vers_racine"] = "jeu".into();
        assert!(preparer_outil_pc(&op, &OutilFourni { outil: o, archive: Some(a) }).unwrap_err().to_string().contains("pas encore gérée"));
    }

    #[test]
    fn la_mise_a_jour_de_fluffy_ne_remplace_que_ses_fichiers_et_ne_supprime_rien() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (v1, a1) = fluffy(d.path(), b"Fluffy 3.020", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: v1, archive: Some(a1) }]), &|_, _, _| {}).unwrap();
        let dossier = op.dossier.join("fluffy");
        std::fs::write(dossier.join("Data/config.cfg"), b"etat").unwrap();
        // Une nouvelle version (sans Updater.exe), acceptée, avec un autre mod de ce jeu.
        let (mut v2, a2) = fluffy(d.path(), b"Fluffy 3.040 plus long", false);
        v2.revision = "aaaa00000000".into();
        let m2 = d.path().join("4000.zip");
        zip_de(&m2, &[("x/natives/a.pak", b"pak")]);
        let mut p = plan_fluffy_v();
        p["mod_id"] = 4000.into();
        p["fichiers"] = 1.into();
        p["fichiers_couverts"] = 1.into();
        let dm = DemandeNexus {
            mod_id: 4000,
            outils_maj: vec!["fluffy".into()],
            nom_archive: Some("Autre mod-4000.zip".into()),
            sha256_archive: crate::sauvegarde::empreinte(&m2).unwrap(),
            ..demande_fluffy(&m2, &op, vec![OutilFourni { outil: v2, archive: Some(a2) }])
        };
        let mut suivi = SuiviPose::default();
        installer_plan_nexus_complet(&racines, &garde, &m2, &savoir_fluffy(), &serde_json::from_value(p).unwrap(), &dm, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, vec!["fluffy".to_string()]);
        assert_eq!(std::fs::read(dossier.join("Modmanager.exe")).unwrap(), b"Fluffy 3.040 plus long");
        assert_eq!(std::fs::read(dossier.join("Updater.exe")).unwrap(), b"maj", "rien supprimé par une mise à jour");
        assert_eq!(std::fs::read(dossier.join("Data/config.cfg")).unwrap(), b"etat", "son état jamais touché");
        assert!(dossier.join("Games/RE4R/Mods").join(NOM_SKIP_INTRO).exists() && dossier.join("Games/RE4R/Mods/Autre mod-4000.zip").exists());
        let m = outil_pose(&op.garde, "fluffy").unwrap();
        assert_eq!(m.outil.as_ref().unwrap().revision, "aaaa00000000");
        assert!(m.fichiers.iter().all(|f| f.sorte == "ajoute"), "l'ancienne version n'est pas un original à remettre");
        assert!(m.fichiers.iter().any(|f| f.chemin == "Updater.exe"), "noté, pour partir avec l'outil");
        assert!(std::fs::read_dir(&op.garde).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().contains("-maj-")), "la garde de mise à jour est partie");
        // Les deux mods retirés, puis Fluffy : tout ce qu'il a posé part (Updater.exe compris), son état reste.
        for c in [cle_nexus("residentevil42023", 3169, 17791), cle_nexus("residentevil42023", 4000, 17791)] {
            desinstaller_depot(&garde, &op, &c, true).unwrap();
        }
        desinstaller_outil_pc(&op, "fluffy").unwrap();
        let restes: Vec<String> = tous(&dossier).into_iter().map(|(p, _)| p.to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(restes, vec!["Data/config.cfg"]);
    }

    #[test]
    fn le_retrait_de_fluffy_est_refuse_si_son_dossier_a_change() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (fl, ar) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: fl, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        let cle = cle_nexus("residentevil42023", 3169, 17791);
        // Le dossier des outils réglé ailleurs depuis : ni le dépôt ni l'outil ne sont retirés.
        let ailleurs = OutilsPc { dossier: d.path().join("autre-dossier"), ..op.clone() };
        assert!(desinstaller_depot(&garde, &ailleurs, &cle, true).unwrap_err().to_string().contains("a changé"));
        assert!(op.dossier.join("fluffy/Games/RE4R/Mods").join(NOM_SKIP_INTRO).exists());
        desinstaller_depot(&garde, &op, &cle, true).unwrap();
        assert!(desinstaller_outil_pc(&ailleurs, "fluffy").unwrap_err().to_string().contains("a changé"));
        assert!(op.dossier.join("fluffy/Modmanager.exe").exists());
    }

    #[test]
    fn une_mise_a_jour_de_fluffy_coupee_en_route_est_remise_au_prochain_passage() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (fl, ar) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: fl, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        let dossier = op.dossier.join("fluffy");
        // La coupure : l'ancienne version mise de côté (son manifeste retiré de la garde), un de ses fichiers perdu.
        let m = outil_pose(&op.garde, "fluffy").unwrap();
        garder_pour_mise_a_jour_pc(&Racines::seulement_jeu(&dossier), &op.garde, &m).unwrap();
        assert!(outil_pose(&op.garde, "fluffy").is_none());
        std::fs::remove_file(dossier.join("Modmanager.exe")).unwrap();
        // (Sans le verrou : les tests tournent en parallèle et d'autres poses le tiennent.)
        assert!(reprendre_mises_a_jour_pc_sans_verrou(&op).is_empty());
        assert_eq!(outil_pose(&op.garde, "fluffy").unwrap().outil.unwrap().revision, "216c0d7b4356");
        assert_eq!(std::fs::read(dossier.join("Modmanager.exe")).unwrap(), b"Fluffy");
        assert!(std::fs::read_dir(&op.garde).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().contains("-maj-")));
    }

    #[test]
    fn un_registre_abime_bloque_le_retrait_jusqu_a_ce_que_ses_entrees_soient_ecartees_a_l_abri() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (fl, ar) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: fl, archive: Some(ar) }]), &|_, _, _| {}).unwrap();
        desinstaller_depot(&garde, &op, &cle_nexus("residentevil42023", 3169, 17791), true).unwrap();
        // Une entrée illisible : pas comptée comme un mod confié, mais le retrait est refusé (dit), jamais pour toujours.
        let abimee = op.depots().join("0123456789abcdef.json");
        std::fs::write(&abimee, b"{pas du json").unwrap();
        assert_eq!(depots_actifs(&op, "fluffy", &op.dossier.join("fluffy")), 0);
        assert_eq!(depots_illisibles(&op), vec![abimee.clone()]);
        assert_eq!(desinstaller_outil_pc(&op, "fluffy").unwrap_err().to_string(), REGISTRE_ABIME);
        // Écartée à l'abri (jamais effacée) : le retrait passe.
        assert_eq!(ecarter_depots_illisibles(&op).unwrap(), 1);
        assert!(!abimee.exists());
        let abri: Vec<_> = std::fs::read_dir(op.depots().join("abimes")).unwrap().flatten().collect();
        assert_eq!(abri.len(), 1);
        assert_eq!(std::fs::read(abri[0].path()).unwrap(), b"{pas du json");
        desinstaller_outil_pc(&op, "fluffy").unwrap();
    }

    #[test]
    fn un_depot_chez_un_fluffy_deplace_ou_incomplet_est_refuse() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (fl, ar) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: fl.clone(), archive: Some(ar.clone()) }]), &|_, _, _| {}).unwrap();
        desinstaller_depot(&garde, &op, &cle_nexus("residentevil42023", 3169, 17791), true).unwrap();
        // Un fichier de Fluffy disparu : aucun dépôt dans un outil incomplet.
        std::fs::remove_file(op.dossier.join("fluffy/unrar.dll")).unwrap();
        let e = installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: fl.clone(), archive: Some(ar.clone()) }]), &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("ont disparu"), "{e}");
        // Le dossier des outils réglé ailleurs depuis : aucun dépôt.
        let ailleurs = OutilsPc { dossier: d.path().join("autre"), ..op.clone() };
        let e = installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &ailleurs, vec![OutilFourni { outil: fl, archive: Some(ar) }]), &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("a changé"), "{e}");
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn un_fluffy_mis_a_jour_tout_seul_est_dit_et_jamais_ecrase() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (v1, a1) = fluffy(d.path(), b"Fluffy 3.020", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: v1, archive: Some(a1) }]), &|_, _, _| {}).unwrap();
        assert!(!outil_pc_change(&op, &outil_pose(&op.garde, "fluffy").unwrap()));
        // Son Updater.exe l'a mis à jour : Frogtend le voit, et refuse sa propre mise à jour en le disant.
        std::fs::write(op.dossier.join("fluffy/Modmanager.exe"), b"Fluffy 3.050 par Updater").unwrap();
        assert!(outil_pc_change(&op, &outil_pose(&op.garde, "fluffy").unwrap()));
        let (mut v2, a2) = fluffy(d.path(), b"Fluffy 3.040 de Firehouse", true);
        v2.revision = "bbbb00000000".into();
        let m2 = d.path().join("4000.zip");
        zip_de(&m2, &[("x/a.pak", b"pak")]);
        let mut p = plan_fluffy_v();
        p["mod_id"] = 4000.into();
        let dm = DemandeNexus {
            mod_id: 4000,
            outils_maj: vec!["fluffy".into()],
            nom_archive: Some("Autre-4000.zip".into()),
            sha256_archive: crate::sauvegarde::empreinte(&m2).unwrap(),
            ..demande_fluffy(&m2, &op, vec![OutilFourni { outil: v2, archive: Some(a2) }])
        };
        let e = installer_plan_nexus(&racines, &garde, &m2, &savoir_fluffy(), &serde_json::from_value(p).unwrap(), &dm, &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("s'est mis à jour tout seul"), "{e}");
        assert_eq!(std::fs::read(op.dossier.join("fluffy/Modmanager.exe")).unwrap(), b"Fluffy 3.050 par Updater");
    }

    #[test]
    fn une_mise_a_jour_posee_dont_la_fusion_a_ete_coupee_est_fusionnee_avant_d_effacer_la_copie() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_re4(d.path());
        let garde = dossier_mods(&jeu);
        let op = outils_pc_bac(d.path());
        let (v1, a1) = fluffy(d.path(), b"Fluffy", true);
        let a = d.path().join("3169-17791.zip");
        archive_skip_intro(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_fluffy(), &plan_fluffy(), &demande_fluffy(&a, &op, vec![OutilFourni { outil: v1, archive: Some(a1) }]), &|_, _, _| {}).unwrap();
        let dossier = op.dossier.join("fluffy");
        let ancien = outil_pose(&op.garde, "fluffy").unwrap();
        // La coupure : l'ancienne mise de côté, la nouvelle posée par le moteur (sans Updater.exe), mais pas fusionnée.
        let racines_f = Racines::seulement_jeu(&dossier);
        let (mut v2, a2) = fluffy(d.path(), b"Fluffy v2 plus long", false);
        v2.revision = "cccc00000000".into();
        let (r, ar2, _) = preparer_outil_pc(&op, &OutilFourni { outil: v2.clone(), archive: Some(a2) }).unwrap();
        garder_pour_mise_a_jour_pc(&racines_f, &op.garde, &ancien).unwrap();
        let infos = InfosPose {
            cle: ancien.cle.clone(),
            mod_nom: "Fluffy Mod Manager".into(),
            outil: Some(crate::mods_outils::OutilPose { cle: "fluffy".into(), revision: v2.revision.clone(), portee: "pc".into(), ..Default::default() }),
            dossier_outil: Some(dossier.to_string_lossy().to_string()),
            ..Default::default()
        };
        installer_regles_controlees(&racines_f, &op.garde, &ar2, DECOMPRESSE_MAX, &[], &r, None, &infos, &Controles::default(), &|_, _, _| {}).unwrap();
        assert!(outil_pose(&op.garde, "fluffy").unwrap().fichiers.iter().any(|f| f.sorte == "remplace"));
        assert!(reprendre_mises_a_jour_pc_sans_verrou(&op).is_empty());
        let m = outil_pose(&op.garde, "fluffy").unwrap();
        assert!(m.fichiers.iter().all(|f| f.sorte == "ajoute"), "fusionnée : l'ancienne version n'est pas un original à remettre");
        assert!(m.fichiers.iter().any(|f| f.chemin == "Updater.exe"));
        assert!(std::fs::read_dir(&op.garde).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().contains("-maj-")));
    }

    // --- M3c (04/12) : un PRESET ReShade « prêt » (contrat 1.63 lots 3 et 3b), sur les exemples RÉELS : savoir D5c de
    // Skyrim SE, registre (reshade de D5a, extrait du lot 3b), plans prêts « Sharp and Colorful » et « Ubermut ». Les
    // archives sont FABRIQUÉES d'après les règles et `ignorer` réels ; le programme du jeu est un en-tête PE fabriqué.

    fn registre_3c() -> crate::nexus_relais::RegistreOutils {
        ex3::registre_reshade()
    }

    /// Un en-tête PE minimal (« MZ », e_lfanew = 0x80, « PE\0\0 », machine, magic).
    fn exe_pe(machine: u16, magic: u16) -> Vec<u8> {
        let mut v = vec![0u8; 0x200];
        v[..2].copy_from_slice(b"MZ");
        v[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        v[0x80..0x84].copy_from_slice(b"PE\0\0");
        v[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
        v[0x98..0x9a].copy_from_slice(&magic.to_le_bytes());
        v
    }

    /// Les fichiers d'une archive d'après une action `poser_mod` réelle : chaque fichier exact (règle ou `ignorer`), et
    /// un fichier dans chaque dossier (`…/`). Le contenu dit d'où il vient.
    fn fichiers_de_pose(p: &Value) -> Vec<(String, Vec<u8>)> {
        let mut r = Vec::new();
        for x in p["regles"].as_array().unwrap().iter().map(|r| &r["depuis"]).chain(p["ignorer"].as_array().unwrap().iter()) {
            let d = x.as_str().unwrap();
            let nom = if d.ends_with('/') { format!("{d}dedans.png") } else { d.to_string() };
            r.push((nom.clone(), format!("contenu de {nom}").into_bytes()));
        }
        r
    }

    fn zip_de_vec(a: &Path, f: &[(String, Vec<u8>)]) {
        let l: Vec<(&str, &[u8])> = f.iter().map(|(n, c)| (n.as_str(), c.as_slice())).collect();
        zip_de(a, &l);
    }

    /// Les effets standards fabriqués (dossier `reshade-shaders-slim/`) : ceux que l'archive d'Ubermut ignore.
    fn fichiers_slim() -> Vec<(String, Vec<u8>)> {
        let mut r: Vec<(String, Vec<u8>)> = ["Daltonize.fx", "Deband.fx", "DisplayDepth.fx", "DrawText.fxh", "LUT.fx", "Macros.fxh", "ReShade.fxh", "ReShadeUI.fxh", "UIMask.fx"]
            .iter()
            .map(|n| (format!("reshade-shaders-slim/Shaders/{n}"), format!("standard {n}").into_bytes()))
            .collect();
        for n in ["FontAtlas.png", "lut.png"] {
            r.push((format!("reshade-shaders-slim/Textures/{n}"), format!("standard {n}").into_bytes()));
        }
        for n in ["README.md", "REFERENCE.md"] {
            r.push((format!("reshade-shaders-slim/{n}"), b"doc".to_vec()));
        }
        r
    }

    /// L'outil `cle` du registre réel, avec l'archive fabriquée (empreinte et taille de CETTE archive).
    fn outil_3c(d: &Path, cle: &str) -> OutilFourni {
        let mut o = registre_3c().outil(cle).unwrap().clone();
        let fichiers = match cle {
            "reshade" => ["ReShade32.dll", "ReShade64.dll", "ReShade32.json", "ReShade32_XR.json", "ReShade64.json", "ReShade64_XR.json"]
                .iter()
                .map(|n| (n.to_string(), format!("{n} 6.8.0").into_bytes()))
                .collect(),
            "reshade_shaders" => fichiers_slim(),
            _ => fichiers_de_pose(&o.installation[0]),
        };
        let a = d.join(format!("outil-{cle}.zip"));
        zip_de_vec(&a, &fichiers);
        o.fichier.sha256 = crate::sauvegarde::empreinte(&a).unwrap();
        o.fichier.taille_octets = std::fs::metadata(&a).unwrap().len();
        OutilFourni { outil: o, archive: Some(a) }
    }

    /// Tous les outils de « Sharp and Colorful », dans l'ordre du plan.
    fn outils_sharp(d: &Path) -> Vec<OutilFourni> {
        ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"].iter().map(|c| outil_3c(d, c)).collect()
    }

    /// Skyrim SE en bac à sable, programme 64 bits (en-tête PE fabriqué).
    fn bac_skyrim_64(d: &Path) -> (PathBuf, Racines) {
        let (jeu, _, racines) = bac_skyrim(d);
        std::fs::write(jeu.join("SkyrimSE.exe"), exe_pe(0x8664, 0x20b)).unwrap();
        (jeu, racines)
    }

    fn savoir_d5c() -> SavoirNexus {
        savoir_de(ex3::SAVOIR_SKYRIM_D5C)
    }

    /// Un plan prêt réel SANS son `archive_sha256` (l'archive des tests est fabriquée).
    fn plan_3c(t: &str) -> PlanNexus {
        let mut p = ex::v(t);
        p.as_object_mut().unwrap().remove("archive_sha256");
        serde_json::from_value(p).unwrap()
    }

    const PRESET_SHARP: &str = "Sharp and Colorful ReShade for Azurite Weathers II.ini";

    fn archive_sharp(a: &Path) {
        zip_de(a, &[(PRESET_SHARP, b"[Sharp]\r\nTechniques=CAS@CAS.fx\r\n")]);
    }

    /// La demande de « Sharp and Colorful » : ses trois prérequis Nexus déjà posés, l'accord sur CE plan.
    fn demande_sharp(a: &Path, outils: Vec<OutilFourni>) -> DemandeNexus {
        DemandeNexus { outils, prerequis_poses: vec![42731, 86492, 43158], ..demande_pour("skyrimspecialedition", 102004, 447467, a, ex3::PLAN_SHARP_PRET_3B) }
    }

    fn archive_ubermut(a: &Path) {
        let p = ex::v(ex3::PLAN_UBERMUT_PRET_3B);
        let pose = p["actions"].as_array().unwrap().iter().find(|x| x["action"] == "poser_mod").unwrap().clone();
        zip_de_vec(a, &fichiers_de_pose(&pose));
    }

    const INI_SHARP: &[u8] = b"\xef\xbb\xbf[GENERAL]\r\nEffectSearchPaths=.\\reshade-shaders\\Shaders\\**\r\nTextureSearchPaths=.\\reshade-shaders\\Textures\\**\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n\r\n\r\n";

    #[test]
    fn les_exemples_reels_des_lots_3_et_3b_se_lisent() {
        let r = registre_3c();
        assert_eq!(r.ecartes, 0);
        for c in ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"] {
            assert!(r.outil(c).is_some(), "{c} sain");
        }
        assert_eq!(r.outil("reshade_fx_sweetfx").unwrap().requiert, ["reshade_shaders"]);
        assert!(r.outil("reshade").unwrap().requiert.is_empty() && r.outil("reshade_shaders").unwrap().requiert.is_empty());
        assert_eq!(r.outil("reshade_shaders").unwrap().version, "");
        // Le plan prêt de « Sharp and Colorful » : 3 prérequis, 4 outils dans l'ordre, la pose, PresetPath (section, BOM).
        let p = plan_3c(ex3::PLAN_SHARP_PRET_3B);
        let a = crate::nexus_relais::analyser_actions(&p.actions).unwrap();
        use crate::nexus_relais::ActionPlan as A;
        assert_eq!(a.iter().filter(|x| matches!(x, A::InstallerPrerequis { .. })).count(), 3);
        let outils: Vec<&str> = a.iter().filter_map(|x| if let A::InstallerOutil(c) = x { Some(c.as_str()) } else { None }).collect();
        assert_eq!(outils, ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"]);
        let A::IniCle(ic) = a.last().unwrap() else { panic!() };
        assert_eq!((ic.cle.as_str(), ic.section.as_deref(), ic.bom, ic.valeur.as_str()), ("PresetPath", Some("GENERAL"), true, ".\\Sharp and Colorful ReShade for Azurite Weathers II.ini"));
        assert!(p.preset_reshade.is_some());
        let u = plan_3c(ex3::PLAN_UBERMUT_PRET_3B);
        assert_eq!(crate::nexus_relais::analyser_actions(&u.actions).unwrap().len(), 4);
        // Le savoir D5c : utilisable, `exe` et `api_graphique` servis.
        let s = savoir_d5c();
        verifier_savoir(&s).unwrap();
        assert_eq!(s.api_graphique.as_ref().and_then(Value::as_str), Some("dxgi"));
    }

    #[test]
    fn l_installation_de_reshade_est_choisie_selon_le_jeu_et_seulement_en_64_bits() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let reshade = registre_3c().outil("reshade").unwrap().clone();
        let s = savoir_d5c();
        // dxgi : la DLL posée sous le nom dxgi.dll, puis les deux réglages.
        let l = installation_de_l_outil(&reshade, &s, &racines).unwrap();
        assert_eq!(l[0]["regles"][0]["vers"], "dxgi.dll");
        assert_eq!(l.len(), 3);
        for api in ["d3d9", "opengl"] {
            let mut s2 = s.clone();
            s2.api_graphique = Some(api.into());
            assert_eq!(installation_de_l_outil(&reshade, &s2, &racines).unwrap()[0]["regles"][0]["vers"], if api == "d3d9" { "d3d9.dll" } else { "opengl32.dll" });
        }
        // API absente, nulle, inconnue ou jamais posable (Vulkan) : refus clair.
        for api in [None, Some(Value::Null), Some(Value::from("d3d11")), Some(Value::from("vulkan")), Some(Value::from(""))] {
            let mut s2 = s.clone();
            s2.api_graphique = api.clone();
            let e = installation_de_l_outil(&reshade, &s2, &racines).unwrap_err().to_string();
            assert!(e.contains("Rien n'est installé") && !e.contains("dxgi"), "{api:?} : {e}");
        }
        let mut vulkan = reshade.clone();
        vulkan.installation[0]["installations"]["vulkan"] = serde_json::json!([]);
        let mut s2 = s.clone();
        s2.api_graphique = Some("vulkan".into());
        assert!(installation_de_l_outil(&vulkan, &s2, &racines).is_err(), "Vulkan jamais posé, même servi");
        // 32 bits, ARM, illisible ou absent : refus clair.
        for (octets, mot) in [(exe_pe(0x014c, 0x10b), "ne l'est pas"), (exe_pe(0xaa64, 0x20b), "ne l'est pas"), (b"MZ court".to_vec(), "pas pu lire"), (b"pas un programme".to_vec(), "pas pu lire")] {
            std::fs::write(jeu.join("SkyrimSE.exe"), &octets).unwrap();
            let e = installation_de_l_outil(&reshade, &s, &racines).unwrap_err().to_string();
            assert!(e.starts_with("ReShade n'est proposé que pour les jeux 64 bits") && e.contains(mot), "{e}");
        }
        std::fs::remove_file(jeu.join("SkyrimSE.exe")).unwrap();
        assert!(installation_de_l_outil(&reshade, &s, &racines).unwrap_err().to_string().contains("64 bits"));
        let mut sans_exe = s.clone();
        sans_exe.exe = None;
        assert!(installation_de_l_outil(&reshade, &sans_exe, &racines).is_err());
        // Un outil ordinaire (sans `installation_selon`) : tel quel, sans rien lire.
        let shaders = registre_3c().outil("reshade_shaders").unwrap().clone();
        assert_eq!(installation_de_l_outil(&shaders, &sans_exe, &racines).unwrap(), shaders.installation);
    }

    #[test]
    fn ms1_un_mod_necessaire_est_dit_par_son_nom_jamais_par_son_numero() {
        assert_eq!(nom_ou_autre_mod(Some(" RED4ext ")), "« RED4ext »");
        assert_eq!(nom_ou_autre_mod(Some("  ")), "un autre mod (son nom n'est pas connu)");
        assert_eq!(nom_ou_autre_mod(None), "un autre mod (son nom n'est pas connu)");
    }

    /// MS3a (contrat 1.70 § 2.3) : le preset réel (Firehouse 4.100.1) posé SANS ses prérequis facultatifs (la personne ne l'a pas coché) :
    /// posé, même révision du plan ; le même prérequis REQUIS et pas posé : toujours `prerequis_refuse`, rien n'est posé.
    #[test]
    fn ms3a_un_facultatif_non_coche_n_empeche_pas_la_pose_un_requis_si() {
        use crate::nexus_relais::exemples_170 as ex7;
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        let dm = || DemandeNexus { outils: outils_sharp(d.path()), prerequis_poses: vec![], ..demande_pour("skyrimspecialedition", 102004, 447467, &a, ex7::PLAN_PRESET_PRET_EPIC) };
        // Le plan réel (révision du savoir Epic du 06/12) posé sur le savoir des tests (04/12) : même révision, sinon
        // `plan_change` passerait avant ce qui est vérifié ici ; l'archive des tests est fabriquée (sans empreinte).
        let mut reel = ex::v(ex7::PLAN_PRESET_PRET_EPIC);
        reel.as_object_mut().unwrap().remove("archive_sha256");
        reel["revision_savoir"] = savoir_d5c().revision.clone().unwrap().into();
        // Requis : refusé avant d'écrire quoi que ce soit.
        let mut v = reel.clone();
        v["actions"][0]["facultatif"] = false.into();
        let requis: PlanNexus = serde_json::from_value(v).unwrap();
        let mut suivi = SuiviPose::default();
        let e = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_d5c(), &requis, &dm(), &mut suivi, &|_, _, _| {}).unwrap_err();
        assert_eq!(suivi.code, Some("prerequis_refuse"), "{e:?}");
        assert!(e.to_string().contains("« Azurite Weathers and Seasons »") || e.to_string().contains("un autre mod"), "{e}");
        assert_eq!(sans_frogtend(&jeu), avant, "rien n'est posé");
        // Facultatif non coché : posé (le plan reste valable sans lui).
        let mut suivi = SuiviPose::default();
        let facultatifs: PlanNexus = serde_json::from_value(reel).unwrap();
        let b = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_d5c(), &facultatifs, &dm(), &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(b.ajoutes, 1);
        assert!(jeu.join(PRESET_SHARP).is_file());
        assert_eq!(suivi.code, None);
        // Le retrait d'un preset posé SANS ses facultatifs (relecture des experts, 14/12) : le preset, puis ses outils
        // (les paquets d'effets avant ceux qu'ils requièrent) ; le jeu redevient celui d'avant, la garde est vide.
        let preset = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(102004)).unwrap();
        desinstaller_racines(&racines, &garde, &preset.cle, false).unwrap();
        for c in ["reshade_fx_sweetfx", "reshade_fx_astrayfx", "reshade", "reshade_shaders"] {
            let m = outil_pose(&garde, c).unwrap_or_else(|| panic!("{c} posé"));
            desinstaller_racines(&racines, &garde, &m.cle, false).unwrap_or_else(|e| panic!("{c} : {e}"));
        }
        assert_eq!(sans_frogtend(&jeu), avant, "le jeu d'avant");
        assert!(installes_dans(&garde).is_empty(), "la garde est vide");
    }

    #[test]
    fn ms1_le_texte_des_parties_n_est_pas_note_pour_un_preset_reshade() {
        let savoir = savoir_d5c();
        let preset = plan_3c(ex3::PLAN_SHARP_PRET_3B);
        assert!(preset.preset_reshade.as_ref().is_some_and(|x| !x.is_null()));
        assert_eq!(sauvegardes_a_noter(&savoir, &preset), None);
        // Un plan sans `preset_reshade` (XCOM 2, réel) : le texte du savoir, tel quel.
        let xcom = savoir_de(ex::SAVOIR_XCOM2);
        assert!(xcom.sauvegardes.is_some());
        assert_eq!(sauvegardes_a_noter(&xcom, &plan_de(ex::PLAN_XCOM2)), xcom.sauvegardes);
    }

    #[test]
    fn sharp_and_colorful_pose_reshade_les_effets_puis_le_preset_et_tout_se_retire_dans_l_ordre() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        let mut suivi = SuiviPose::default();
        let b = installer_plan_nexus_complet(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(b.ajoutes, 1);
        // Le retour de pose : chaque outil posé, dans l'ordre du plan.
        assert_eq!(suivi.outils_poses, ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"]);
        assert!(suivi.outil_en_echec.is_none());
        // ReShade : SEULEMENT ReShade64.dll, sous le nom dxgi.dll (le reste de l'archive ignoré).
        assert_eq!(std::fs::read(jeu.join("dxgi.dll")).unwrap(), b"ReShade64.dll 6.8.0");
        for n in ["ReShade32.dll", "ReShade64.dll", "ReShade64.json", "d3d9.dll", "opengl32.dll"] {
            assert!(!jeu.join(n).exists(), "{n}");
        }
        // ReShade.ini : le format réel (BOM, [GENERAL], CRLF, ligne vide après la section et en fin), trois clés à la suite.
        assert_eq!(std::fs::read(jeu.join("ReShade.ini")).unwrap(), INI_SHARP);
        // Les effets standards, puis les paquets (hors `ignorer`), puis le preset à la racine du jeu.
        assert_eq!(std::fs::read(jeu.join("reshade-shaders/Shaders/ReShade.fxh")).unwrap(), b"standard ReShade.fxh");
        assert!(jeu.join("reshade-shaders/Textures/lut.png").is_file());
        assert!(!jeu.join("reshade-shaders/README.md").exists() && !jeu.join("README.md").exists());
        assert!(jeu.join("reshade-shaders/Shaders/SweetFX/CAS.fx").is_file());
        assert!(!jeu.join("reshade-shaders/Shaders/SweetFX/Template.fx").exists(), "ignoré par Firehouse : jamais posé");
        assert!(jeu.join("reshade-shaders/Shaders/AstrayFX/Smart_Sharp.fx").is_file());
        assert!(jeu.join("reshade-shaders/Textures/AstrayFX/dedans.png").is_file());
        assert!(!jeu.join("reshade-shaders/Shaders/OneShot").exists() && !jeu.join("reshade-shaders/Shaders/AstrayFX/OneShot").exists());
        assert!(jeu.join(PRESET_SHARP).is_file());
        // Les manifestes : ReShade note ses deux réglages (fichier créé, section ajoutée), les paquets ce qu'ils requièrent.
        let ms = installes_dans(&garde);
        assert_eq!(ms.len(), 5);
        let rs = outil_pose(&garde, "reshade").unwrap();
        assert_eq!(rs.ini.iter().map(|i| (i.cle.as_str(), i.section.as_deref(), i.cree, i.section_ajoutee)).collect::<Vec<_>>(), [("EffectSearchPaths", Some("GENERAL"), true, true), ("TextureSearchPaths", Some("GENERAL"), true, true)]);
        assert_eq!(outil_pose(&garde, "reshade_fx_sweetfx").unwrap().outil.unwrap().requiert, ["reshade_shaders"]);
        let preset = ms.iter().find(|m| m.mod_id == Some(102004)).unwrap();
        assert_eq!(preset.outils_requis, ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"]);
        assert_eq!((preset.ini[0].cle.as_str(), preset.ini[0].cree, preset.ini[0].section_ajoutee), ("PresetPath", false, false));
        // MS1 (k) : un preset ne touche pas aux parties : le texte des parties du savoir (servi) n'est pas noté.
        assert!(savoir_d5c().sauvegardes.is_some());
        assert_eq!(preset.sauvegardes, None);
        // Retraits refusés : un outil exigé par le preset, puis les effets standards requis par un paquet.
        assert_eq!(desinstaller_racines(&racines, &garde, &rs.cle, false).unwrap_err().to_string(), OUTIL_UTILISE);
        desinstaller_racines(&racines, &garde, &preset.cle, false).unwrap();
        assert!(!jeu.join(PRESET_SHARP).exists());
        assert_eq!(
            std::fs::read(jeu.join("ReShade.ini")).unwrap(),
            b"\xef\xbb\xbf[GENERAL]\r\nEffectSearchPaths=.\\reshade-shaders\\Shaders\\**\r\nTextureSearchPaths=.\\reshade-shaders\\Textures\\**\r\n\r\n\r\n"
        );
        let shaders = outil_pose(&garde, "reshade_shaders").unwrap();
        assert_eq!(
            desinstaller_racines(&racines, &garde, &shaders.cle, false).unwrap_err().to_string(),
            "Cet outil sert encore à 2 autres outils de ce jeu (« effets d'image d'un preset ») : retire-les d'abord. Rien n'est retiré."
        );
        assert!(jeu.join("reshade-shaders/Shaders/ReShade.fxh").is_file(), "rien n'est retiré");
        for c in ["reshade_fx_sweetfx", "reshade_fx_astrayfx", "reshade", "reshade_shaders"] {
            let m = outil_pose(&garde, c).unwrap();
            desinstaller_racines(&racines, &garde, &m.cle, false).unwrap_or_else(|e| panic!("{c} : {e}"));
        }
        // Le jeu redevient celui d'avant : ReShade.ini (créé par Frogtend, vidé) et dxgi.dll partis.
        assert!(!jeu.join("ReShade.ini").exists() && !jeu.join("dxgi.dll").exists());
        assert_eq!(sans_frogtend(&jeu), avant);
        assert!(installes_dans(&garde).is_empty());
    }

    #[test]
    fn un_autre_preset_deja_choisi_est_refuse_puis_le_second_se_pose_sans_rien_refaire_de_reshade() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &|_, _, _| {}).unwrap();
        let reshade_avant = outil_pose(&garde, "reshade").unwrap();
        let photo = sans_frogtend(&jeu);
        // « Ubermut » : ReShade et les effets standards déjà posés (même révision : aucune archive fournie, rien refait).
        let u = d.path().join("36860-143850.zip");
        archive_ubermut(&u);
        let deja = || vec![OutilFourni { outil: registre_3c().outil("reshade").unwrap().clone(), archive: None }, OutilFourni { outil: registre_3c().outil("reshade_shaders").unwrap().clone(), archive: None }];
        let mut du = DemandeNexus { outils: deja(), ..demande_pour("skyrimspecialedition", 36860, 143850, &u, ex3::PLAN_UBERMUT_PRET_3B) };
        // Les outils déjà posés le sont avec les archives fabriquées : même révision que le registre réel.
        let mut suivi = SuiviPose::default();
        let e = installer_plan_nexus_complet(&racines, &garde, &u, &savoir_d5c(), &plan_3c(ex3::PLAN_UBERMUT_PRET_3B), &du, &mut suivi, &|_, _, _| {}).unwrap_err();
        assert_eq!(e.to_string(), PRESET_DEJA_CHOISI);
        assert_eq!((suivi.code, suivi.pas_de_retour), (None, true), "un état du PC : aucun retour de pose");
        assert!(preset_deja_choisi(&garde, &plan_3c(ex3::PLAN_UBERMUT_PRET_3B)), "dit dès le plan");
        assert!(!preset_deja_choisi(&garde, &plan_3c(ex3::PLAN_SHARP_PRET_3B)), "le même preset : même valeur");
        assert_eq!(sans_frogtend(&jeu), photo, "rien n'est touché");
        // Le premier preset retiré : le second se pose, sans rien refaire de ReShade.
        let sharp = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(102004)).unwrap();
        desinstaller_racines(&racines, &garde, &sharp.cle, false).unwrap();
        du.outils = deja();
        let mut suivi = SuiviPose::default();
        installer_plan_nexus_complet(&racines, &garde, &u, &savoir_d5c(), &plan_3c(ex3::PLAN_UBERMUT_PRET_3B), &du, &mut suivi, &|_, _, _| {}).unwrap();
        assert!(suivi.outils_poses.is_empty(), "ReShade déjà posé, même révision : rien n'est refait");
        assert_eq!(outil_pose(&garde, "reshade").unwrap(), reshade_avant);
        assert_eq!(
            std::fs::read(jeu.join("ReShade.ini")).unwrap(),
            b"\xef\xbb\xbf[GENERAL]\r\nEffectSearchPaths=.\\reshade-shaders\\Shaders\\**\r\nTextureSearchPaths=.\\reshade-shaders\\Textures\\**\r\nPresetPath=.\\Ubermut.ini\r\n\r\n\r\n"
        );
        // Les copies de l'archive qui doublonnent les effets standards sont ignorées : la copie de l'outil fait foi.
        assert_eq!(std::fs::read(jeu.join("reshade-shaders/Shaders/ReShade.fxh")).unwrap(), b"standard ReShade.fxh");
        assert!(jeu.join("reshade-shaders/Shaders/3DFX.fx").is_file() && jeu.join("Ubermut.ini").is_file());
    }

    #[test]
    fn un_reshade_ini_de_la_personne_est_complete_puis_rendu_a_l_octet_pres() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        // Un ReShade.ini laissé par un ancien ReShade (sans section GENERAL), en CRLF avec BOM.
        let ini_avant: &[u8] = b"\xef\xbb\xbf[INPUT]\r\nKeyOverlay=36,0,0,0\r\n\r\n";
        std::fs::write(jeu.join("ReShade.ini"), ini_avant).unwrap();
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &|_, _, _| {}).unwrap();
        let mut attendu = ini_avant.to_vec();
        attendu.extend_from_slice(b"[GENERAL]\r\nEffectSearchPaths=.\\reshade-shaders\\Shaders\\**\r\nTextureSearchPaths=.\\reshade-shaders\\Textures\\**\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n\r\n");
        assert_eq!(std::fs::read(jeu.join("ReShade.ini")).unwrap(), attendu, "section ajoutée à la fin, le reste intact");
        let preset = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(102004)).unwrap();
        desinstaller_racines(&racines, &garde, &preset.cle, false).unwrap();
        for c in ["reshade_fx_sweetfx", "reshade_fx_astrayfx", "reshade", "reshade_shaders"] {
            desinstaller_racines(&racines, &garde, &outil_pose(&garde, c).unwrap().cle, false).unwrap();
        }
        assert_eq!(std::fs::read(jeu.join("ReShade.ini")).unwrap(), ini_avant, "le fichier de la personne, à l'octet près");
    }

    /// Le plan réel d'« Ubermut » SANS son preset (ni `preset_reshade`, ni PresetPath) : un mod qui exige ReShade, pour
    /// mettre ReShade à jour pendant qu'un preset est posé (plan modifié pour ce test seulement).
    fn plan_ubermut_sans_preset() -> PlanNexus {
        let mut v = ex::v(ex3::PLAN_UBERMUT_PRET_3B);
        v.as_object_mut().unwrap().remove("archive_sha256");
        v.as_object_mut().unwrap().remove("preset_reshade");
        v["actions"].as_array_mut().unwrap().retain(|a| a["action"] != "ini_cle");
        serde_json::from_value(v).unwrap()
    }

    /// ReShade « version 2 » (révision différente, archive fabriquée) dans `d2`.
    fn reshade_v2(d2: &Path) -> OutilFourni {
        std::fs::create_dir_all(d2).unwrap();
        let mut v2 = outil_3c(d2, "reshade");
        let a2 = v2.archive.clone().unwrap();
        zip_de(&a2, &[("ReShade32.dll", b"v2"), ("ReShade64.dll", b"ReShade64 v2"), ("ReShade32.json", b"j"), ("ReShade32_XR.json", b"j"), ("ReShade64.json", b"j"), ("ReShade64_XR.json", b"j")]);
        v2.outil.fichier.sha256 = crate::sauvegarde::empreinte(&a2).unwrap();
        v2.outil.revision = "aaaa00000000".into();
        v2
    }

    #[test]
    fn une_mise_a_jour_reussie_de_reshade_avec_un_preset_pose_puis_tout_retirer_rend_le_jeu_d_avant() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &|_, _, _| {}).unwrap();
        // Les notes de la pose : BOM et `si_absent` notés (jamais devinés).
        let rs = outil_pose(&garde, "reshade").unwrap();
        assert!(rs.ini.iter().all(|i| i.bom && i.creer_si_absent == Some(true)));
        // ReShade mis à jour (accepté) par un autre mod qui l'exige, le preset restant posé.
        let u = d.path().join("36860-143850.zip");
        archive_ubermut(&u);
        let shaders = OutilFourni { outil: registre_3c().outil("reshade_shaders").unwrap().clone(), archive: None };
        let mut du = DemandeNexus { outils: vec![reshade_v2(&d.path().join("v2")), shaders], outils_maj: vec!["reshade".into()], ..demande_pour("skyrimspecialedition", 36860, 143850, &u, ex3::PLAN_UBERMUT_PRET_3B) };
        du.revision_plan_acceptee = plan_ubermut_sans_preset().revision_plan.clone();
        let mut suivi = SuiviPose::default();
        installer_plan_nexus_complet(&racines, &garde, &u, &savoir_d5c(), &plan_ubermut_sans_preset(), &du, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, ["reshade"]);
        assert_eq!(std::fs::read(jeu.join("dxgi.dll")).unwrap(), b"ReShade64 v2");
        // Les notes de la version d'avant sont reprises : fichier créé, section ajoutée, valeur d'avant d'origine.
        let rs2 = outil_pose(&garde, "reshade").unwrap();
        assert_eq!(rs2.ini.iter().map(|i| (i.cle.as_str(), i.cree, i.section_ajoutee, i.valeur_avant.clone())).collect::<Vec<_>>(), [("EffectSearchPaths", true, true, None), ("TextureSearchPaths", true, true, None)]);
        // Tout retirer, dans l'ordre : ReShade.ini disparaît, le jeu redevient celui d'avant.
        for m in installes_dans(&garde).into_iter().filter(|m| m.outil.is_none()) {
            desinstaller_racines(&racines, &garde, &m.cle, false).unwrap();
        }
        for c in ["reshade_fx_sweetfx", "reshade_fx_astrayfx", "reshade", "reshade_shaders"] {
            desinstaller_racines(&racines, &garde, &outil_pose(&garde, c).unwrap().cle, false).unwrap_or_else(|e| panic!("{c} : {e}"));
        }
        assert!(!jeu.join("ReShade.ini").exists());
        assert_eq!(sans_frogtend(&jeu), avant);
    }

    #[test]
    fn une_valeur_changee_par_la_personne_est_gardee_par_la_mise_a_jour_et_par_la_remise() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &|_, _, _| {}).unwrap();
        // La personne a changé le dossier des effets dans ReShade.
        let ini = std::fs::read(jeu.join("ReShade.ini")).unwrap();
        let change = String::from_utf8(ini).unwrap().replace("EffectSearchPaths=.\\reshade-shaders\\Shaders\\**", "EffectSearchPaths=D:\\mes effets\\**");
        std::fs::write(jeu.join("ReShade.ini"), &change).unwrap();
        let u = d.path().join("36860-143850.zip");
        archive_ubermut(&u);
        let shaders = || OutilFourni { outil: registre_3c().outil("reshade_shaders").unwrap().clone(), archive: None };
        // 1. Une mise à jour qui ÉCHOUE (un fichier en lecture seule) : l'ancien revient, la valeur de la personne reste.
        let f = jeu.join("reshade-shaders/Shaders/3DFX.fx");
        std::fs::write(&f, b"original").unwrap();
        let mut p = std::fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&f, p.clone()).unwrap();
        let mut du = DemandeNexus { outils: vec![reshade_v2(&d.path().join("v2")), shaders()], outils_maj: vec!["reshade".into()], ..demande_pour("skyrimspecialedition", 36860, 143850, &u, ex3::PLAN_UBERMUT_PRET_3B) };
        du.revision_plan_acceptee = plan_ubermut_sans_preset().revision_plan.clone();
        let mut suivi = SuiviPose::default();
        assert!(installer_plan_nexus_complet(&racines, &garde, &u, &savoir_d5c(), &plan_ubermut_sans_preset(), &du, &mut suivi, &|_, _, _| {}).is_err());
        assert_eq!(std::fs::read(jeu.join("dxgi.dll")).unwrap(), b"ReShade64.dll 6.8.0");
        let apres = String::from_utf8(std::fs::read(jeu.join("ReShade.ini")).unwrap()).unwrap();
        assert!(apres.contains("EffectSearchPaths=D:\\mes effets\\**") && !apres.contains("EffectSearchPaths=.\\"), "{apres}");
        assert!(apres.contains("TextureSearchPaths=.\\reshade-shaders\\Textures\\**"), "la clé inchangée est remise : {apres}");
        assert!(suivi.echecs_defaite.iter().any(|e| e.ends_with("reglages laisses 1")), "{:?}", suivi.echecs_defaite);
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&f, p).unwrap();
        std::fs::remove_file(&f).unwrap();
        // 2. Une mise à jour RÉUSSIE : la valeur de la personne n'est pas réécrite.
        let mut du = DemandeNexus { outils: vec![reshade_v2(&d.path().join("v2b")), shaders()], outils_maj: vec!["reshade".into()], ..demande_pour("skyrimspecialedition", 36860, 143850, &u, ex3::PLAN_UBERMUT_PRET_3B) };
        du.revision_plan_acceptee = plan_ubermut_sans_preset().revision_plan.clone();
        installer_plan_nexus(&racines, &garde, &u, &savoir_d5c(), &plan_ubermut_sans_preset(), &du, &|_, _, _| {}).unwrap();
        let apres = String::from_utf8(std::fs::read(jeu.join("ReShade.ini")).unwrap()).unwrap();
        assert!(apres.contains("EffectSearchPaths=D:\\mes effets\\**"), "{apres}");
        assert_eq!(outil_pose(&garde, "reshade").unwrap().ini.iter().map(|i| i.cle.as_str()).collect::<Vec<_>>(), ["TextureSearchPaths"]);
    }

    #[test]
    fn un_paquet_qui_en_requiert_un_autre_se_pose_apres_lui_et_se_retire_avant() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        // AstrayFX requiert aussi SweetFX (dépendance entre paquets annoncée par Firehouse ; ici fabriquée).
        let mut outils = outils_sharp(d.path());
        outils[3].outil.requiert = vec!["reshade_shaders".into(), "reshade_fx_sweetfx".into()];
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils.clone()), &|_, _, _| {}).unwrap();
        let preset = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(102004)).unwrap();
        desinstaller_racines(&racines, &garde, &preset.cle, false).unwrap();
        // SweetFX ne part pas avant AstrayFX, qui le requiert (nommé en français, jamais par son nom anglais).
        let e = desinstaller_racines(&racines, &garde, &outil_pose(&garde, "reshade_fx_sweetfx").unwrap().cle, false).unwrap_err().to_string();
        assert_eq!(e, "Cet outil sert encore à un autre outil de ce jeu (« effets d'image d'un preset ») : retire-le d'abord. Rien n'est retiré.");
        for c in ["reshade_fx_astrayfx", "reshade_fx_sweetfx", "reshade", "reshade_shaders"] {
            desinstaller_racines(&racines, &garde, &outil_pose(&garde, c).unwrap().cle, false).unwrap_or_else(|e| panic!("{c} : {e}"));
        }
        assert_eq!(sans_frogtend(&jeu), avant);
        // Un plan qui servirait AstrayFX AVANT SweetFX : refusé (code non_couvert), rien n'est posé.
        let mut v = ex::v(ex3::PLAN_SHARP_PRET_3B);
        v.as_object_mut().unwrap().remove("archive_sha256");
        let l = v["actions"].as_array_mut().unwrap();
        let (i, j) = (l.iter().position(|x| x["cle"] == "reshade_fx_sweetfx").unwrap(), l.iter().position(|x| x["cle"] == "reshade_fx_astrayfx").unwrap());
        l.swap(i, j);
        let mal_range: PlanNexus = serde_json::from_value(v).unwrap();
        let mut suivi = SuiviPose::default();
        assert!(installer_plan_nexus_complet(&racines, &garde, &a, &savoir_d5c(), &mal_range, &demande_sharp(&a, outils), &mut suivi, &|_, _, _| {}).is_err());
        assert_eq!((suivi.outil_en_echec.as_deref(), suivi.code), (Some("reshade_fx_astrayfx"), Some("non_couvert")));
        assert_eq!(sans_frogtend(&jeu), avant);
    }

    #[test]
    fn un_manifeste_d_outil_illisible_qui_requiert_le_dit_justement() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &|_, _, _| {}).unwrap();
        let preset = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(102004)).unwrap();
        desinstaller_racines(&racines, &garde, &preset.cle, false).unwrap();
        for c in ["reshade_fx_sweetfx", "reshade_fx_astrayfx"] {
            let m = outil_pose(&garde, c).unwrap();
            let f = garde.join(format!("{}.json", m.cle));
            let t = std::fs::read_to_string(&f).unwrap();
            std::fs::write(&f, t.replacen('{', "{ abîmé", 1)).unwrap();
        }
        let shaders = outil_pose(&garde, "reshade_shaders").unwrap();
        assert!(!exige_par_un_illisible(&garde, "reshade_shaders"), "pas un mod");
        assert_eq!(desinstaller_racines(&racines, &garde, &shaders.cle, false).unwrap_err().to_string(), OUTIL_REQUIS_ILLISIBLE);
    }

    #[test]
    fn une_mise_a_jour_de_reshade_qui_echoue_remet_l_ancien_et_ses_reglages() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        installer_plan_nexus(&racines, &garde, &a, &savoir_d5c(), &plan_3c(ex3::PLAN_SHARP_PRET_3B), &demande_sharp(&a, outils_sharp(d.path())), &|_, _, _| {}).unwrap();
        let sharp = installes_dans(&garde).into_iter().find(|m| m.mod_id == Some(102004)).unwrap();
        desinstaller_racines(&racines, &garde, &sharp.cle, false).unwrap();
        let ini_avant = std::fs::read(jeu.join("ReShade.ini")).unwrap();
        let reshade_avant = outil_pose(&garde, "reshade").unwrap();
        // Une nouvelle version de ReShade acceptée, mais le preset échoue (un fichier du jeu en lecture seule).
        let f = jeu.join("Ubermut.ini");
        std::fs::write(&f, b"original").unwrap();
        let mut p = std::fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&f, p.clone()).unwrap();
        let d2 = d.path().join("v2");
        std::fs::create_dir_all(&d2).unwrap();
        let mut v2 = outil_3c(&d2, "reshade");
        let a2 = v2.archive.clone().unwrap();
        zip_de(&a2, &[("ReShade32.dll", b"v2"), ("ReShade64.dll", b"ReShade64 v2"), ("ReShade32.json", b"j"), ("ReShade32_XR.json", b"j"), ("ReShade64.json", b"j"), ("ReShade64_XR.json", b"j")]);
        v2.outil.fichier.sha256 = crate::sauvegarde::empreinte(&a2).unwrap();
        v2.outil.revision = "aaaa00000000".into();
        let shaders = OutilFourni { outil: registre_3c().outil("reshade_shaders").unwrap().clone(), archive: None };
        let u = d.path().join("36860-143850.zip");
        archive_ubermut(&u);
        let du = DemandeNexus { outils: vec![v2, shaders], outils_maj: vec!["reshade".into()], ..demande_pour("skyrimspecialedition", 36860, 143850, &u, ex3::PLAN_UBERMUT_PRET_3B) };
        let mut suivi = SuiviPose::default();
        assert!(installer_plan_nexus_complet(&racines, &garde, &u, &savoir_d5c(), &plan_3c(ex3::PLAN_UBERMUT_PRET_3B), &du, &mut suivi, &|_, _, _| {}).is_err());
        assert!(suivi.echecs_defaite.is_empty(), "{:?}", suivi.echecs_defaite);
        // L'ancien ReShade revient, ses réglages aussi, à l'octet près.
        assert_eq!(std::fs::read(jeu.join("dxgi.dll")).unwrap(), b"ReShade64.dll 6.8.0");
        assert_eq!(std::fs::read(jeu.join("ReShade.ini")).unwrap(), ini_avant);
        assert_eq!(outil_pose(&garde, "reshade").unwrap(), reshade_avant);
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&f, p).unwrap();
    }

    #[test]
    fn les_refus_du_lot_3_ne_touchent_a_rien() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let a = d.path().join("102004-447467.zip");
        archive_sharp(&a);
        let poser = |dm: &DemandeNexus, plan: &PlanNexus, savoir: &SavoirNexus| {
            let mut suivi = SuiviPose::default();
            let r = installer_plan_nexus_complet(&racines, &garde, &a, savoir, plan, dm, &mut suivi, &|_, _, _| {});
            (r, suivi)
        };
        let plan = plan_3c(ex3::PLAN_SHARP_PRET_3B);
        // 1. Une DLL proxy d'un autre (dxgi.dll d'un ancien ReShade) : refus, jamais remplacée.
        std::fs::write(jeu.join("dxgi.dll"), b"un autre").unwrap();
        let photo = sans_frogtend(&jeu);
        let (r, s) = poser(&demande_sharp(&a, outils_sharp(d.path())), &plan, &savoir_d5c());
        assert_eq!(r.unwrap_err().to_string(), crate::mods_outils::CHARGEUR_EN_CONFLIT);
        assert_eq!((s.outil_en_echec.as_deref(), s.code), (Some("reshade"), Some("chargeur_en_conflit")));
        assert_eq!(sans_frogtend(&jeu), photo);
        std::fs::remove_file(jeu.join("dxgi.dll")).unwrap();
        // 2. Un jeu 32 bits : refus clair, rien posé.
        std::fs::write(jeu.join("SkyrimSE.exe"), exe_pe(0x014c, 0x10b)).unwrap();
        let photo = sans_frogtend(&jeu);
        let (r, s) = poser(&demande_sharp(&a, outils_sharp(d.path())), &plan, &savoir_d5c());
        assert!(r.unwrap_err().to_string().starts_with("ReShade n'est proposé que pour les jeux 64 bits"));
        assert_eq!((s.outil_en_echec.as_deref(), s.code), (Some("reshade"), Some("non_couvert")));
        assert_eq!(sans_frogtend(&jeu), photo);
        std::fs::write(jeu.join("SkyrimSE.exe"), exe_pe(0x8664, 0x20b)).unwrap();
        // 3. Un fichier d'un paquet déjà dans le jeu (posé à la main) : jamais remplacé, rien n'est posé.
        std::fs::create_dir_all(jeu.join("reshade-shaders/Shaders/SweetFX")).unwrap();
        std::fs::write(jeu.join("reshade-shaders/Shaders/SweetFX/CAS.fx"), b"le mien").unwrap();
        let photo = sans_frogtend(&jeu);
        let (r, s) = poser(&demande_sharp(&a, outils_sharp(d.path())), &plan, &savoir_d5c());
        assert_eq!(r.unwrap_err().to_string(), OUTIL_REMPLACERAIT);
        assert_eq!(s.outil_en_echec.as_deref(), Some("reshade_fx_sweetfx"));
        assert_eq!(sans_frogtend(&jeu), photo);
        assert!(installes_dans(&garde).is_empty());
        std::fs::remove_dir_all(jeu.join("reshade-shaders")).unwrap();
        // 4. Un paquet sans les effets standards qu'il requiert (ni posés, ni dans le plan) : refus.
        let mut v = ex::v(ex3::PLAN_SHARP_PRET_3B);
        v.as_object_mut().unwrap().remove("archive_sha256");
        v["actions"].as_array_mut().unwrap().retain(|x| x["cle"] != "reshade_shaders");
        let sans: PlanNexus = serde_json::from_value(v).unwrap();
        let outils: Vec<OutilFourni> = outils_sharp(d.path()).into_iter().filter(|o| o.outil.cle != "reshade_shaders").collect();
        let photo = sans_frogtend(&jeu);
        let (r, s) = poser(&demande_sharp(&a, outils), &sans, &savoir_d5c());
        assert!(r.unwrap_err().to_string().contains("a besoin d'un autre outil"));
        assert_eq!(s.outil_en_echec.as_deref(), Some("reshade_fx_sweetfx"));
        assert_eq!(sans_frogtend(&jeu), photo);
        // 5. Une archive de paquet qui n'est pas celle annoncée : refus avant de rien poser.
        let mut outils = outils_sharp(d.path());
        outils[3].outil.fichier.sha256 = "0".repeat(64);
        let photo = sans_frogtend(&jeu);
        let (r, s) = poser(&demande_sharp(&a, outils), &plan, &savoir_d5c());
        assert!(r.is_err());
        assert_eq!((s.outil_en_echec.as_deref(), s.code), (Some("reshade_fx_astrayfx"), Some("sha_different")));
        assert_eq!(sans_frogtend(&jeu), photo);
        assert!(installes_dans(&garde).is_empty());
        // 6. Sans API graphique dans le savoir : refus clair.
        let mut sv = savoir_d5c();
        sv.api_graphique = None;
        let (r, _) = poser(&demande_sharp(&a, outils_sharp(d.path())), &plan, &sv);
        assert!(r.unwrap_err().to_string().contains("comment ce jeu affiche ses images"));
        assert_eq!(sans_frogtend(&jeu), photo);
    }

    // --- M4a (04/12) : les OUTILS SEULS d'un pack (`{sorte: "outil", cle: "reshade"}` du pack réel de Skyrim SE), posés
    // par `installer_outils_seuls` avec l'entrée réelle du registre et une archive fabriquée.

    fn demande_outils(outils: Vec<OutilFourni>) -> DemandeNexus {
        DemandeNexus { domaine: "skyrimspecialedition".into(), quand: "2026-12-04T19:51:12+01:00".into(), version_jeu: Some("1.6.1170.0".into()), outils, ..Default::default() }
    }

    #[test]
    fn un_outil_du_pack_se_pose_seul_et_se_retire_comme_les_autres() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let avant = sans_frogtend(&jeu);
        let mut suivi = SuiviPose::default();
        installer_outils_seuls(&racines, &garde, &savoir_d5c(), &demande_outils(vec![outil_3c(d.path(), "reshade")]), &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, ["reshade"]);
        // Posé comme par un plan : la DLL sous le nom choisi selon le jeu, ses réglages, son manifeste d'outil.
        assert_eq!(std::fs::read(jeu.join("dxgi.dll")).unwrap(), b"ReShade64.dll 6.8.0");
        let m = outil_pose(&garde, "reshade").unwrap();
        assert_eq!((m.etat.as_str(), m.mod_id, m.outil.as_ref().map(|o| o.portee.as_str())), ("installe", None, Some("jeu")));
        assert!(m.ini.len() >= 2, "EffectSearchPaths et TextureSearchPaths notés");
        // Déjà posé à la même révision : rien n'est refait.
        let mut s2 = SuiviPose::default();
        installer_outils_seuls(&racines, &garde, &savoir_d5c(), &demande_outils(vec![outil_3c(d.path(), "reshade")]), &mut s2, &|_, _, _| {}).unwrap();
        assert!(s2.outils_poses.is_empty());
        // Il se retire comme tout outil : le jeu redevient comme avant.
        desinstaller_racines(&racines, &garde, &m.cle, false).unwrap();
        assert_eq!(sans_frogtend(&jeu), avant);
    }

    #[test]
    fn un_outil_seul_sans_ce_qu_il_requiert_ou_d_un_autre_jeu_est_refuse_sans_rien_poser() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let photo = sans_frogtend(&jeu);
        // Un paquet d'effets sans les effets standards qu'il requiert : refus, rien n'est posé.
        let mut suivi = SuiviPose::default();
        let e = installer_outils_seuls(&racines, &garde, &savoir_d5c(), &demande_outils(vec![outil_3c(d.path(), "reshade_fx_sweetfx")]), &mut suivi, &|_, _, _| {}).unwrap_err();
        assert!(e.to_string().contains("a besoin d'un autre outil"), "{e}");
        assert_eq!((suivi.outil_en_echec.as_deref(), suivi.code), (Some("reshade_fx_sweetfx"), Some("non_couvert")));
        // Avec eux, posés avant lui dans la même opération : posé.
        let mut suivi = SuiviPose::default();
        installer_outils_seuls(&racines, &garde, &savoir_d5c(), &demande_outils(vec![outil_3c(d.path(), "reshade_shaders"), outil_3c(d.path(), "reshade_fx_sweetfx")]), &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, ["reshade_shaders", "reshade_fx_sweetfx"]);
        for c in ["reshade_fx_sweetfx", "reshade_shaders"] {
            desinstaller_racines(&racines, &garde, &outil_pose(&garde, c).unwrap().cle, false).unwrap();
        }
        assert_eq!(sans_frogtend(&jeu), photo);
        // Le savoir d'un autre jeu : refus.
        let mut autre = demande_outils(vec![outil_3c(d.path(), "reshade")]);
        autre.domaine = "cyberpunk2077".into();
        assert!(installer_outils_seuls(&racines, &garde, &savoir_d5c(), &autre, &mut SuiviPose::default(), &|_, _, _| {}).is_err());
        // Un outil pour tout le PC, posé seul : pas encore géré.
        let mut pc = outil_3c(d.path(), "reshade");
        pc.outil.portee = "pc".into();
        let mut suivi = SuiviPose::default();
        assert!(installer_outils_seuls(&racines, &garde, &savoir_d5c(), &demande_outils(vec![pc]), &mut suivi, &|_, _, _| {}).is_err());
        assert_eq!(suivi.outil_en_echec.as_deref(), Some("reshade"));
        assert_eq!(sans_frogtend(&jeu), photo);
        assert!(installes_dans(&garde).is_empty());
    }

    // --- M5a (04/12) : un TRAINER (entrée réelle `trainer_1` du registre, archive fabriquée), installé pour tout le PC.

    fn trainer_fourni(d: &Path) -> OutilFourni {
        let mut o = crate::nexus_relais::exemples_trainers::registre().outil("trainer_1").unwrap().clone();
        let a = d.join("trainer_1.zip");
        // L'archive réelle ne contient que le programme (règle unique, `ignorer` vide).
        zip_de(&a, &[("Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe", &b"MZ trainer"[..])]);
        o.fichier.sha256 = crate::sauvegarde::empreinte(&a).unwrap();
        o.fichier.taille_octets = std::fs::metadata(&a).unwrap().len();
        OutilFourni { outil: o, archive: Some(a) }
    }

    #[test]
    fn un_trainer_s_installe_seul_dans_le_dossier_des_outils_et_se_retire() {
        let d = tempfile::tempdir().unwrap();
        let op = OutilsPc { dossier: d.path().join("outils"), garde: d.path().join("garde") };
        let f = trainer_fourni(d.path());
        let mut suivi = SuiviPose::default();
        let b = installer_outil_pc_seul(&op, &f, false, "cyberpunk2077", "2026-12-04T20:00:00+01:00", &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(b.map(|b| b.ajoutes), Some(1), "seul le programme de la règle est posé");
        assert_eq!(suivi.outils_poses, ["trainer_1"]);
        let exe = op.dossier.join("trainer_1").join("Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe");
        assert_eq!(std::fs::read(&exe).unwrap(), b"MZ trainer");
        let m = outil_pose(&op.garde, "trainer_1").unwrap();
        assert_eq!((m.etat.as_str(), m.outil.as_ref().map(|o| o.portee.as_str()), m.domaine.as_deref()), ("installe", Some("pc"), Some("cyberpunk2077")));
        // Déjà posé à cette révision : rien n'est refait.
        let mut s2 = SuiviPose::default();
        assert_eq!(installer_outil_pc_seul(&op, &f, true, "cyberpunk2077", "q", &mut s2, &|_, _, _| {}).unwrap(), None);
        assert!(s2.outils_poses.is_empty());
        // Le programme est trouvé strictement dans le dossier de l'outil.
        assert_eq!(crate::trainers::programme_dans(&op.dossier.join("trainer_1"), &f.outil.trainer.as_ref().unwrap().exe).unwrap(), exe);
        // Il se retire comme les autres outils du PC.
        desinstaller_outil_pc(&op, "trainer_1").unwrap();
        assert!(!exe.exists() && outil_pose(&op.garde, "trainer_1").is_none());
        // Une archive qui n'est pas celle annoncée : refus, rien n'est posé, l'échec noté.
        let mut faux = trainer_fourni(d.path());
        faux.outil.fichier.sha256 = "0".repeat(64);
        let mut s3 = SuiviPose::default();
        assert!(installer_outil_pc_seul(&op, &faux, false, "cyberpunk2077", "q", &mut s3, &|_, _, _| {}).is_err());
        assert_eq!((s3.outil_en_echec.as_deref(), s3.code), (Some("trainer_1"), Some("sha_different")));
        assert!(!exe.exists());
    }

    #[test]
    fn un_trainer_d_un_pack_s_installe_comme_un_outil_du_pc() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines) = bac_skyrim_64(d.path());
        let garde = dossier_mods(&jeu);
        let photo = sans_frogtend(&jeu);
        let op = OutilsPc { dossier: d.path().join("outils"), garde: d.path().join("garde") };
        let dm = DemandeNexus { outils_pc: Some(op.clone()), ..demande_outils(vec![outil_3c(d.path(), "reshade"), trainer_fourni(d.path())]) };
        let mut suivi = SuiviPose::default();
        installer_outils_seuls(&racines, &garde, &savoir_d5c(), &dm, &mut suivi, &|_, _, _| {}).unwrap();
        assert_eq!(suivi.outils_poses, ["trainer_1", "reshade"]);
        assert!(op.dossier.join("trainer_1").join("Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe").is_file());
        assert!(outil_pose(&garde, "trainer_1").is_none(), "jamais dans le jeu");
        assert_eq!(outil_pose(&op.garde, "trainer_1").unwrap().outil.unwrap().portee, "pc");
        // Un outil du jeu dont l'archive est fausse : refus AVANT de rien poser (le trainer non plus).
        desinstaller_outil_pc(&op, "trainer_1").unwrap();
        desinstaller_racines(&racines, &garde, &outil_pose(&garde, "reshade").unwrap().cle, false).unwrap();
        let mut faux = outil_3c(d.path(), "reshade");
        faux.outil.fichier.sha256 = "0".repeat(64);
        let dm = DemandeNexus { outils_pc: Some(op.clone()), ..demande_outils(vec![trainer_fourni(d.path()), faux]) };
        let mut suivi = SuiviPose::default();
        assert!(installer_outils_seuls(&racines, &garde, &savoir_d5c(), &dm, &mut suivi, &|_, _, _| {}).is_err());
        assert!(outil_pose(&op.garde, "trainer_1").is_none(), "le trainer posé ici est retiré");
        assert!(!op.dossier.join("trainer_1").join("Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe").exists());
        assert_eq!(sans_frogtend(&jeu), photo);
    }

    #[test]
    fn les_choix_fomod_de_la_pose_sont_notes_au_manifeste() {
        // Le manifeste d'avant la 0.248.0 (sans `choix`) se lit encore ; `choix` absent n'est pas écrit.
        let ancien: Manifeste = serde_json::from_value(serde_json::json!({"cle": "a", "mod_nom": "m", "fichier": "f", "depot": "d", "tag": "t", "sha256_archive": "s", "pose_le": "p", "etat": "installe", "fichiers": [], "dossiers": []})).unwrap();
        assert_eq!(ancien.choix, None);
        assert!(serde_json::to_value(&ancien).unwrap().get("choix").is_none());
        let avec = Manifeste { choix: Some(vec!["c81dad3db".into()]), ..ancien };
        assert_eq!(serde_json::to_value(&avec).unwrap()["choix"], serde_json::json!(["c81dad3db"]));
    }

    #[test]
    fn la_fiche_francaise_courte_se_lit_et_s_ecrit_sans_casser_les_anciens_manifestes() {
        // Un manifeste d'avant (sans `fiche_fr`, comme Cyber Engine Tweaks chez Seb) se lit ; rien n'est écrit pour lui.
        let ancien: Manifeste = serde_json::from_value(serde_json::json!({"cle": "a", "mod_nom": "Cyber Engine Tweaks", "fichier": "f", "depot": "d", "tag": "t", "sha256_archive": "s", "pose_le": "p", "etat": "installe", "fichiers": [], "dossiers": [], "domaine": "cyberpunk2077", "mod_id": 107, "file_id": 168615})).unwrap();
        assert_eq!(ancien.fiche_fr, None);
        assert!(serde_json::to_value(&ancien).unwrap().get("fiche_fr").is_none());
        // La fiche RÉELLE servie par Firehouse (contrat 1.62) : ses deux textes, tels quels.
        let f: crate::nexus_relais::FicheNexus = serde_json::from_str(crate::nexus_relais::exemples_162::FICHE_PRETE).unwrap();
        let c = FicheCourte::de(&f).unwrap();
        assert_eq!(c.description.as_deref(), f.description.as_deref());
        assert_eq!(c.ce_que_ca_change.as_deref(), f.ce_que_ca_change.as_deref());
        assert_eq!(c.public.as_deref(), Some("tous"));
        let avec = Manifeste { fiche_fr: Some(c.clone()), ..ancien };
        let relu: Manifeste = serde_json::from_value(serde_json::to_value(&avec).unwrap()).unwrap();
        assert_eq!(relu.fiche_fr, Some(c));
        // Une fiche pas encore écrite : rien à noter.
        let a: crate::nexus_relais::FicheNexus = serde_json::from_str(crate::nexus_relais::exemples_162::FICHE_A_ECRIRE).unwrap();
        assert_eq!(FicheCourte::de(&a), None);
        // Seulement ce que la fiche dit (un texte vide n'est pas noté).
        let tous = || crate::nexus_relais::FicheNexus { description: Some("  ".into()), ce_que_ca_change: Some("Plus de vie.".into()), public: Some("tous".into()), ..Default::default() };
        assert_eq!(FicheCourte::de(&tous()), Some(FicheCourte { description: None, ce_que_ca_change: Some("Plus de vie.".into()), public: Some("tous".into()) }));
        // Le manifeste est lu par TOUS les profils du PC : une fiche réservée (reçue avec le jeton d'un admin), ou sans
        // public dit, n'est jamais notée.
        for p in [Some("adulte"), Some("ado"), Some("Tous"), None] {
            let f = crate::nexus_relais::FicheNexus { public: p.map(String::from), ..tous() };
            assert_eq!(FicheCourte::de(&f), None, "{p:?}");
        }
    }

    #[test]
    fn un_texte_de_fiche_n_a_jamais_de_html_et_reste_court() {
        assert_eq!(texte_de_fiche("<p>Un <b>bon</b> mod</p>\n<script>x</script>", 100).as_deref(), Some("Un bon mod\nx"));
        assert_eq!(texte_de_fiche("a\u{0}\tb   c", 100).as_deref(), Some("a b c"));
        // Un « < » qui n'ouvre pas de balise reste (« FPS < 30 », « a<3 »).
        assert_eq!(texte_de_fiche("Si les FPS < 30, baisse les ombres ; a<3 et 2 <= 4.", 100).as_deref(), Some("Si les FPS < 30, baisse les ombres ; a<3 et 2 <= 4."));
        assert_eq!(texte_de_fiche("x <!-- note --> y", 100).as_deref(), Some("x y"));
        // Les sauts de ligne restent (espaces resserrés dans chaque ligne, une seule ligne vide de suite).
        assert_eq!(texte_de_fiche("  Un  \r\n\n\n\n deux\ttrois \n\n", 100).as_deref(), Some("Un\n\ndeux trois"));
        assert_eq!(texte_de_fiche(" <br/> ", 100), None);
        let long = "é".repeat(PLAFOND_FICHE_COURTE * 3);
        let t = texte_de_fiche(&long, PLAFOND_FICHE_COURTE).unwrap();
        assert_eq!(t.chars().count(), PLAFOND_FICHE_COURTE);
        assert!(t.ends_with('…'));
        assert_eq!(texte_de_fiche("court", 5).as_deref(), Some("court"));
    }
}

/// Lot 1.77 + avenant UE4SS : la pose avec un outil lancé (BodySlide, simulé) et les outils posés dans une racine nommée
/// (UE4SS). Tout se passe dans un bac à sable ; aucun vrai programme n'est lancé.
#[cfg(test)]
mod tests_177 {
    use super::*;
    use crate::mods_construction::tests::FauxOutil;
    use crate::mods_construction::FinOutil;
    use std::io::Write;

    const REGISTRE: &str = include_str!("../fixtures/nexus177/registre-outils-4.157.0.json");

    fn outil_reel(cle: &str) -> Value {
        serde_json::from_str::<Value>(REGISTRE).unwrap()[cle].clone()
    }

    fn zip_de(f: &Path, fichiers: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(f).unwrap());
        for (nom, c) in fichiers {
            z.start_file(*nom, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(c).unwrap();
        }
        z.finish().unwrap();
    }

    fn sept_de(f: &Path, fichiers: &[(&str, &[u8])]) {
        let mut w = sevenz_rust::SevenZWriter::create(f).unwrap();
        for (nom, c) in fichiers {
            let mut e = sevenz_rust::SevenZArchiveEntry::new();
            e.name = nom.to_string();
            e.has_stream = true;
            w.push_archive_entry(e, Some(*c)).unwrap();
        }
        w.finish().unwrap();
    }

    /// L'outil du registre réel, avec l'empreinte et la taille de l'archive fabriquée.
    fn fourni(mut v: Value, archive: &Path) -> OutilFourni {
        v["fichier"]["sha256"] = crate::sauvegarde::empreinte(archive).unwrap().into();
        v["fichier"]["taille_octets"] = std::fs::metadata(archive).unwrap().len().into();
        OutilFourni { outil: serde_json::from_value(v).unwrap(), archive: Some(archive.to_path_buf()) }
    }

    fn savoir(jeu: &str, exe: &str, racines: Value) -> crate::nexus_relais::SavoirNexus {
        serde_json::from_value(serde_json::json!({
            "ok": true, "jeu": jeu, "etat": "verifie", "revision": "t-177", "version_jeu_visee": null,
            "exe": {"racine": "jeu", "chemin": exe}, "gestionnaire": "frogtend", "api_graphique": null,
            "racines": racines, "bases_connues": ["jeu", "documents_my_games", "appdata_local"],
            "activation": {"format": "aucun"}, "arguments_lancement": [],
            "ne_jamais_ecraser": [{"racine": "jeu", "chemin": exe}], "sauvegardes": ""
        }))
        .unwrap()
    }

    fn plan(jeu: &str, mod_id: u64, actions: Value, fichiers: u64) -> crate::nexus_relais::PlanNexus {
        serde_json::from_value(serde_json::json!({
            "ok": true, "jeu": jeu, "mod_id": mod_id, "file_id": 1, "etat": "pret", "etat_savoir": "verifie",
            "revision_savoir": "t-177", "revision_plan": "p177", "taille_decompressee": 100000, "actions": actions,
            "fomod": null, "fichiers": fichiers, "fichiers_couverts": fichiers, "avertissements": [], "a_la_main": []
        }))
        .unwrap()
    }

    fn demande(jeu: &str, mod_id: u64, archive: &Path, outils: Vec<OutilFourni>) -> DemandeNexus {
        DemandeNexus {
            domaine: jeu.into(),
            mod_id,
            file_id: 1,
            mod_nom: "Tenue de test".into(),
            fichier: "mod.zip".into(),
            sha256_archive: crate::sauvegarde::empreinte(archive).unwrap(),
            quand: "2026-12-29T10:00:00+01:00".into(),
            revision_plan_acceptee: Some("p177".into()),
            outils,
            ..Default::default()
        }
    }

    const CONFIG: &[u8] = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Config>\r\n    <TargetGame>-1</TargetGame>\r\n</Config>\r\n";
    const JOURNAL_OK: &str = "[12:00:00][1]\tBodySlide started\r\n[12:00:09][1]\tAll command-line build sets processed successfully!\r\n";

    /// Skyrim SE dans un bac à sable, BodySlide (7z fabriqué) et un mod de tenue (zip) avec son plan réel.
    struct Bac {
        _d: tempfile::TempDir,
        jeu: PathBuf,
        racines: Racines,
        garde: PathBuf,
        archive: PathBuf,
        sv: crate::nexus_relais::SavoirNexus,
        outil: OutilFourni,
    }

    fn bac_skyrim(valeurs: bool) -> Bac {
        let d = tempfile::tempdir_in("D:/temp-tests-frogtend").unwrap_or_else(|_| tempfile::tempdir().unwrap());
        let jeu = d.path().join("Skyrim Special Edition");
        std::fs::create_dir_all(jeu.join("Data/meshes/actors/character")).unwrap();
        std::fs::write(jeu.join("SkyrimSE.exe"), b"MZ skyrim").unwrap();
        std::fs::write(jeu.join("Data/meshes/actors/character/body.nif"), b"corps d'origine").unwrap();
        let ta = d.path().join("BodySlide.7z");
        sept_de(
            &ta,
            &[
                ("CalienteTools/BodySlide/BodySlide.exe", b"MZ bodyslide"),
                ("CalienteTools/BodySlide/OutfitStudio.exe", b"MZ outfit"),
                ("CalienteTools/BodySlide/Config.xml", CONFIG),
                ("FOMod/info.xml", b"<fomod/>"),
            ],
        );
        let mut v = outil_reel("bodyslide");
        if valeurs {
            v["commandes"][0]["arguments"][1]["valeurs"] = serde_json::json!(["CBBE,CBBE Bodies"]);
            v["commandes"][0]["arguments"][5]["valeurs"] = serde_json::json!(["CBBE Curvy"]);
        }
        let outil = fourni(v, &ta);
        let archive = d.path().join("mod.zip");
        zip_de(&archive, &[("CalienteTools/BodySlide/SliderSets/Robe.osp", b"<SliderSetInfo/>")]);
        let racines = Racines::seulement_jeu(&jeu);
        let garde = dossier_mods(&jeu);
        let sv = savoir("skyrimspecialedition", "SkyrimSE.exe", serde_json::json!([{"nom": "data", "base": "jeu", "chemin": "Data"}]));
        Bac { _d: d, jeu, racines, garde, archive, sv, outil }
    }

    fn actions_bodyslide(groupes: &str) -> Value {
        serde_json::json!([
            {"action": "installer_outil", "cle": "bodyslide"},
            {"action": "xml_valeur", "racine": "outil", "chemin": "Config.xml", "element": "Config/TargetGame", "valeur": "4", "si_absent": "refuser"},
            {"action": "poser_mod", "regles": [{"depuis": "CalienteTools/", "vers_racine": "data", "vers": "CalienteTools/"}], "ignorer": []},
            {"action": "executer_outil", "cle": "bodyslide", "commande": "bodyslide_build", "parametres": {"groupes": groupes, "preset": "CBBE Curvy"}}
        ])
    }

    fn faux(jeu: &Path, journal: &str) -> FauxOutil {
        let mut f = FauxOutil::nouveau(jeu);
        f.ecrit = vec![
            ("Data/meshes/actors/character/body.nif".into(), b"corps construit".to_vec()),
            ("Data/meshes/armor/robe/robe_0.nif".into(), b"robe 0".to_vec()),
            ("Data/CalienteTools/BodySlide/BuildSelection.xml".into(), b"<x/>".to_vec()),
        ];
        f.journal = Some(("Data/CalienteTools/BodySlide/Log_BS.txt".into(), journal.into()));
        f
    }

    fn poser(b: &Bac, actions: Value, lanceur: &FauxOutil, suivi: &mut SuiviPose) -> Resultat<Bilan> {
        let p = plan("skyrimspecialedition", 1000, actions, 1);
        let dm = demande("skyrimspecialedition", 1000, &b.archive, vec![b.outil.clone()]);
        installer_plan_nexus_avec_lanceur(&b.racines, &b.garde, &b.archive, &b.sv, &p, &dm, suivi, lanceur, &|_, _, _| {})
    }

    #[test]
    fn le_registre_reel_4_157_0_se_lit_sans_refus() {
        for cle in ["bodyslide", "ue4ss_palworld"] {
            let o: crate::nexus_relais::OutilNexus = serde_json::from_value(outil_reel(cle)).unwrap();
            assert!(o.sain(), "{cle}");
            assert!(crate::mods_outils::cle_outil_sure(cle));
        }
        let o: crate::nexus_relais::OutilNexus = serde_json::from_value(outil_reel("bodyslide")).unwrap();
        let c = o.commande("bodyslide_build").unwrap();
        assert_eq!((c.delai_max_s, c.version_min.as_deref(), c.ecrit_aussi.len()), (600, Some("6.1.0"), 2));
        assert_eq!(o.dossier.as_ref().map(|l| (l.racine.as_str(), l.chemin.as_str())), Some(("data", "CalienteTools/BodySlide")));
        // Les listes de valeurs sont VIDES aujourd'hui : toute valeur demandée est refusée.
        let x = crate::mods_outils::ExecuterOutil::depuis(&serde_json::json!({"action": "executer_outil", "cle": "bodyslide", "commande": "bodyslide_build", "parametres": {"groupes": "CBBE", "preset": "CBBE Curvy"}})).unwrap();
        assert_eq!(x.cle.as_deref(), Some("bodyslide"));
        assert!(crate::mods_outils::verifier_parametres(&c, &x).is_err());
        let u: crate::nexus_relais::OutilNexus = serde_json::from_value(outil_reel("ue4ss_palworld")).unwrap();
        assert_eq!((u.requis.len(), u.refuser_si_present.len(), u.dll_proxy.clone()), (2, 1, vec!["dwmapi.dll".to_string()]));
        assert_eq!(crate::nexus_relais::avertissements_lus(&u.avertissements).len(), 2);
    }

    #[test]
    fn bodyslide_construit_le_mod_puis_tout_se_retire() {
        let b = bac_skyrim(true);
        let f = faux(&b.jeu, JOURNAL_OK);
        let mut suivi = SuiviPose::default();
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!(suivi.code_outil, None, "{suivi:?}");
        assert_eq!(suivi.outils_poses, ["bodyslide"]);
        // Le réglage XML posé avant le lancement ; l'outil lancé avec ses arguments, chacun tel quel.
        let config = b.jeu.join("Data/CalienteTools/BodySlide/Config.xml");
        assert!(String::from_utf8(std::fs::read(&config).unwrap()).unwrap().contains("<TargetGame>4</TargetGame>"));
        let recu = f.recu.lock().unwrap().clone();
        assert_eq!(recu.len(), 1);
        assert_eq!(recu[0].0, b.jeu.join("Data/CalienteTools/BodySlide/BodySlide.exe"));
        let data = b.jeu.join("Data");
        let attendu: Vec<std::ffi::OsString> = vec!["--groupbuild".into(), "CBBE,CBBE Bodies".into(), "-t".into(), data.into_os_string(), "-p".into(), "CBBE Curvy".into(), "-q".into()];
        assert_eq!(recu[0].1, attendu);
        assert_eq!(recu[0].2, b.jeu.join("Data/CalienteTools/BodySlide"));
        // Le manifeste dit ce que l'outil a fait.
        let cle = cle_nexus("skyrimspecialedition", 1000, 1);
        let m = installes_dans(&b.garde).into_iter().find(|m| m.cle == cle).unwrap();
        assert_eq!((m.reecrits.len(), m.xml.len(), m.construction_en_cours.clone()), (1, 1, None));
        assert!(m.fichiers.iter().any(|p| p.chemin == "Data/meshes/armor/robe/robe_0.nif"));
        assert!(m.a_activer.is_empty());
        assert_eq!(std::fs::read(b.jeu.join("Data/meshes/actors/character/body.nif")).unwrap(), b"corps construit");
        // Le retrait : l'original remis, la sortie neuve retirée, le réglage remis à l'octet près.
        let r = desinstaller_racines(&b.racines, &b.garde, &cle, false).unwrap();
        assert_eq!((r.a_reconstruire, r.xml_laissees), (0, 0));
        assert_eq!(std::fs::read(b.jeu.join("Data/meshes/actors/character/body.nif")).unwrap(), b"corps d'origine");
        assert!(!b.jeu.join("Data/meshes/armor").exists());
        assert_eq!(std::fs::read(&config).unwrap(), CONFIG);
        assert!(!b.garde.join(&cle).exists());
    }

    #[test]
    fn une_construction_qui_n_aboutit_pas_est_defaite_et_le_mod_reste_a_activer() {
        let cas: [(&str, FinOutil, Option<&str>, bool, &str); 4] = [
            ("journal d'échec", FinOutil::Code(0), Some("6.2.0"), false, "outil_echec"),
            ("délai", FinOutil::Delai, Some("6.2.0"), false, "outil_delai"),
            ("hors liste", FinOutil::Code(0), Some("6.2.0"), true, "outil_hors_liste"),
            ("version", FinOutil::Code(0), Some("6.0.0"), false, "outil_version"),
        ];
        for (nom, fin, version, hors, code) in cas {
            let b = bac_skyrim(true);
            let journal = if nom == "journal d'échec" { "[12:00:00][1]\tFailed to build 'Robe'\r\n[12:00:09][1]\tAll command-line build sets processed successfully!\r\n" } else { JOURNAL_OK };
            let mut f = faux(&b.jeu, journal);
            f.fin = fin;
            f.version = version.map(String::from);
            if hors {
                f.ecrit.push(("Data/meshes/armor/robe/robe.dds".into(), b"texture".to_vec()));
            }
            let mut suivi = SuiviPose::default();
            poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
            assert_eq!(suivi.code_outil, Some(code), "{nom}");
            assert_eq!(f.recu.lock().unwrap().is_empty(), nom == "version", "{nom}");
            assert_eq!(std::fs::read(b.jeu.join("Data/meshes/actors/character/body.nif")).unwrap(), b"corps d'origine", "{nom}");
            assert!(!b.jeu.join("Data/meshes/armor").exists(), "{nom}");
            let m = installes_dans(&b.garde).into_iter().find(|m| m.outil.is_none()).unwrap();
            assert_eq!(m.a_activer, [geste_construire("BodySlide and Outfit Studio")], "{nom}");
            assert!(m.construction_en_cours.is_none() && m.reecrits.is_empty(), "{nom}");
            // Le mod se retire ensuite proprement.
            desinstaller_racines(&b.racines, &b.garde, &m.cle, false).unwrap();
            assert_eq!(std::fs::read(b.jeu.join("Data/CalienteTools/BodySlide/Config.xml")).unwrap(), CONFIG, "{nom}");
        }
    }

    #[test]
    fn le_jeu_ouvert_apres_la_construction_laisse_la_marque_puis_la_reprise_defait() {
        let b = bac_skyrim(true);
        let mut f = faux(&b.jeu, JOURNAL_OK);
        f.jeu_ouvert_apres = true;
        let mut suivi = SuiviPose::default();
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!(suivi.code_outil, Some("outil_echec"));
        let m = installes_dans(&b.garde).into_iter().find(|m| m.outil.is_none()).unwrap();
        assert_eq!(m.construction_en_cours.as_deref(), Some("bodyslide"));
        // Rien n'est touché tant que le jeu tourne ; la reprise (jeu fermé) défait depuis les copies.
        assert_eq!(std::fs::read(b.jeu.join("Data/meshes/actors/character/body.nif")).unwrap(), b"corps construit");
        assert!(reprendre_constructions_abandonnees(&b.racines, &b.garde).is_empty());
        assert_eq!(std::fs::read(b.jeu.join("Data/meshes/actors/character/body.nif")).unwrap(), b"corps d'origine");
        assert!(!b.jeu.join("Data/meshes/armor").exists());
        let m = installes_dans(&b.garde).into_iter().find(|m| m.outil.is_none()).unwrap();
        assert!(m.construction_en_cours.is_none() && !m.a_activer.is_empty());
    }

    #[test]
    fn les_refus_avant_de_rien_toucher() {
        // Le registre réel (listes vides) : la valeur demandée n'est pas dans la liste — rien n'est installé.
        let b = bac_skyrim(false);
        let f = faux(&b.jeu, JOURNAL_OK);
        let e = poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut SuiviPose::default()).unwrap_err();
        assert_eq!(e.to_string(), crate::mods_outils::commande_hors_regles().to_string());
        assert!(f.recu.lock().unwrap().is_empty());
        assert!(installes_dans(&b.garde).is_empty());
        assert!(!b.jeu.join("Data/CalienteTools").exists());
        // Une valeur hors liste, une commande inconnue, un paramètre en trop, une autre clé d'outil : refus.
        let b = bac_skyrim(true);
        let mut autres = Vec::new();
        autres.push(actions_bodyslide("UUNP"));
        let mut a = actions_bodyslide("CBBE,CBBE Bodies");
        a[3]["commande"] = "bodyslide_autre".into();
        autres.push(a);
        let mut a = actions_bodyslide("CBBE,CBBE Bodies");
        a[3]["parametres"]["tri"] = "oui".into();
        autres.push(a);
        let mut a = actions_bodyslide("CBBE,CBBE Bodies");
        a[3]["cle"] = "reshade".into();
        autres.push(a);
        // Deux lancements dans un plan.
        let mut a = actions_bodyslide("CBBE,CBBE Bodies");
        let x = a[3].clone();
        a.as_array_mut().unwrap().push(x);
        autres.push(a);
        for a in autres {
            assert!(poser(&b, a.clone(), &f, &mut SuiviPose::default()).is_err(), "{a}");
        }
        assert!(f.recu.lock().unwrap().is_empty());
        assert!(installes_dans(&b.garde).is_empty());
        assert!(!b.jeu.join("Data/CalienteTools").exists());
        // Le réglage XML d'un élément absent avec `refuser` : le mod et l'outil sont défaits.
        let mut a = actions_bodyslide("CBBE,CBBE Bodies");
        a[1]["element"] = "Config/Absent".into();
        assert!(poser(&b, a, &f, &mut SuiviPose::default()).is_err());
        assert!(installes_dans(&b.garde).is_empty());
        assert!(f.recu.lock().unwrap().is_empty());
        assert!(!b.jeu.join("Data/CalienteTools/BodySlide/BodySlide.exe").exists());
    }

    /// Palworld dans un bac à sable, UE4SS (zip fabriqué, structure réelle) et un mod Lua.
    fn bac_palworld(d: &Path, requis_complets: bool) -> (PathBuf, Racines, PathBuf, crate::nexus_relais::SavoirNexus, OutilFourni) {
        let jeu = d.join("Palworld");
        std::fs::create_dir_all(jeu.join("Pal/Binaries/Win64")).unwrap();
        std::fs::write(jeu.join("Pal/Binaries/Win64/Palworld-Win64-Shipping.exe"), b"MZ pal").unwrap();
        let ta = d.join("UE4SS-Palworld.zip");
        let mut l: Vec<(&str, &[u8])> = vec![("dwmapi.dll", b"proxy"), ("ue4ss/UE4SS-settings.ini", b"[General]"), ("ue4ss/Mods/mods.txt", b"BPModLoaderMod : 1")];
        if requis_complets {
            l.push(("ue4ss/UE4SS.dll", b"ue4ss"));
        }
        zip_de(&ta, &l);
        let outil = fourni(outil_reel("ue4ss_palworld"), &ta);
        let archive = d.join("mod.zip");
        zip_de(&archive, &[("MonMod/Scripts/main.lua", b"print('ok')")]);
        let sv = savoir(
            "palworld",
            "Pal/Binaries/Win64/Palworld-Win64-Shipping.exe",
            serde_json::json!([
                {"nom": "ue_binaires", "base": "jeu", "chemin": "Pal/Binaries/Win64"},
                {"nom": "ue4ss_racine", "base": "jeu", "chemin": "Pal/Binaries/Win64/ue4ss"},
                {"nom": "ue4ss_mods", "base": "jeu", "chemin": "Pal/Binaries/Win64/ue4ss/Mods"}
            ]),
        );
        (jeu.clone(), Racines::seulement_jeu(&jeu), archive, sv, outil)
    }

    // ---- Contrat 1.79 C : LuaBackend (registre réel « ouvert », adoption, outil partagé) ----

    const REGISTRE_KH: &str = include_str!("../fixtures/nexus179/outils-kh-ouverts.json");
    const DBGHELP: &[u8] = b"MZ dbghelp luabackend";
    const LUA54: &[u8] = b"MZ lua54";
    const TOML_STEAM: &[u8] = b"[kh2]\r\ngame_docs = \"My Games/KINGDOM HEARTS HD 1.5+2.5 ReMIX\"\r\n";

    fn outil_kh(cle: &str) -> Value {
        serde_json::from_str::<Vec<Value>>(REGISTRE_KH).unwrap().into_iter().find(|o| o["cle"] == cle).unwrap()
    }

    /// KH (collection) dans un bac à sable, et l'archive de `cle` (zip fabriqué, mêmes noms que le registre réel).
    fn bac_kh(d: &Path, cle: &str) -> (PathBuf, Racines, crate::nexus_relais::SavoirNexus, OutilFourni) {
        bac_kh_avec(d, cle, TOML_STEAM, outil_kh(cle))
    }

    /// `bac_kh` avec le `LuaBackend.toml` de l'archive et l'entrée du registre choisis.
    fn bac_kh_avec(d: &Path, cle: &str, toml: &[u8], registre: Value) -> (PathBuf, Racines, crate::nexus_relais::SavoirNexus, OutilFourni) {
        let jeu = d.join("KINGDOM HEARTS -HD 1.5+2.5 ReMIX-");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("KINGDOM HEARTS II FINAL MIX.exe"), b"MZ kh2").unwrap();
        let ta = d.join(format!("{cle}-{}.zip", registre["revision"].as_str().unwrap_or("")));
        zip_de(&ta, &[("DBGHELP.dll", DBGHELP), ("lua54.dll", LUA54), ("LuaBackend.toml", toml)]);
        let outil = fourni(registre, &ta);
        let sv = savoir("kingdomhearts2finalmix", "KINGDOM HEARTS II FINAL MIX.exe", serde_json::json!([]));
        (jeu.clone(), Racines::seulement_jeu(&jeu), sv, outil)
    }

    /// Un plan qui exige `cle` et pose un petit fichier dans le jeu (`mod_id` : son numéro).
    fn poser_kh(jeu: &Path, racines: &Racines, sv: &crate::nexus_relais::SavoirNexus, outil: OutilFourni, cle: &str, mod_id: u64) -> Resultat<Bilan> {
        poser_kh_avec(jeu, racines, sv, outil, cle, mod_id, false, &|_, _, _| {})
    }

    /// `poser_kh` : `maj` (la mise à jour de l'outil acceptée) et le suivi de la pose (`progres`).
    #[allow(clippy::too_many_arguments)]
    fn poser_kh_avec(jeu: &Path, racines: &Racines, sv: &crate::nexus_relais::SavoirNexus, outil: OutilFourni, cle: &str, mod_id: u64, maj: bool, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<Bilan> {
        let archive = jeu.parent().unwrap().join(format!("mod-{mod_id}.zip"));
        zip_de(&archive, &[("lisez.txt", b"mod")]);
        let actions = serde_json::json!([
            {"action": "installer_outil", "cle": cle},
            {"action": "poser_mod", "regles": [{"depuis": "lisez.txt", "vers_racine": "jeu", "vers": format!("lisez-{mod_id}.txt")}], "ignorer": []}
        ]);
        let p = plan("kingdomhearts2finalmix", mod_id, actions, 1);
        let mut dm = demande("kingdomhearts2finalmix", mod_id, &archive, vec![outil]);
        if maj {
            dm.outils_maj = vec![cle.to_string()];
        }
        installer_plan_nexus_avec_lanceur(racines, &dossier_mods(jeu), &archive, sv, &p, &dm, &mut SuiviPose::default(), &FauxOutil::nouveau(jeu), progres)
    }

    #[test]
    fn luabackend_le_registre_reel_ouvert_est_accepte_tel_quel() {
        for cle in crate::lua_kh::CLES_LUABACKEND {
            let o: crate::nexus_relais::OutilNexus = serde_json::from_value(outil_kh(cle)).unwrap();
            assert!(o.sain(), "{cle}");
            assert_eq!((o.portee.as_str(), o.dll_proxy.as_slice(), o.dossier.is_none()), ("jeu", ["DBGHELP.dll".to_string()].as_slice(), true));
            let a = crate::nexus_relais::analyser_actions(&o.installation).unwrap();
            let [crate::nexus_relais::ActionPlan::PoserMod(p)] = a.as_slice() else { panic!("{cle}") };
            assert!(p.regles.iter().all(|r| r.vers_racine == RACINE_JEU) && p.regles.len() == 3);
        }
        // Posé par le code de la 1.77, sans assouplissement : ajouté à côté des exe, retiré avec l'outil.
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        assert_eq!(std::fs::read(jeu.join("DBGHELP.dll")).unwrap(), DBGHELP);
        assert!(jeu.join("lua54.dll").is_file() && jeu.join("LuaBackend.toml").is_file());
        let garde = dossier_mods(&jeu);
        let m = outil_pose(&garde, "luabackend_steam").unwrap();
        assert!(m.fichiers.iter().all(|p| p.sorte == "ajoute") && m.fichiers.len() == 3);
        desinstaller_racines(&racines, &garde, &cle_nexus("kingdomhearts2finalmix", 3000, 1), false).unwrap();
        desinstaller_racines(&racines, &garde, &crate::mods_outils::cle_manifeste_outil("luabackend_steam"), false).unwrap();
        assert!(!jeu.join("DBGHELP.dll").exists() && !jeu.join("lua54.dll").exists() && !jeu.join("LuaBackend.toml").exists());
    }

    #[test]
    fn luabackend_adopte_les_fichiers_identiques_et_ne_les_efface_jamais() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        // Posés à la main avant Frogtend, IDENTIQUES à l'archive.
        std::fs::write(jeu.join("DBGHELP.dll"), DBGHELP).unwrap();
        std::fs::write(jeu.join("lua54.dll"), LUA54).unwrap();
        let date = std::fs::metadata(jeu.join("DBGHELP.dll")).unwrap().modified().unwrap();
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        assert_eq!(std::fs::metadata(jeu.join("DBGHELP.dll")).unwrap().modified().unwrap(), date, "jamais réécrit");
        let garde = dossier_mods(&jeu);
        let m = outil_pose(&garde, "luabackend_steam").unwrap();
        let sorte = |n: &str| m.fichiers.iter().find(|p| p.chemin == n).map(|p| p.sorte.clone());
        assert_eq!((sorte("DBGHELP.dll"), sorte("lua54.dll"), sorte("LuaBackend.toml")), (Some("adopte".into()), Some("adopte".into()), Some("ajoute".into())));
        // Le retrait de l'outil SAUTE les adoptés : jamais effacés.
        desinstaller_racines(&racines, &garde, &cle_nexus("kingdomhearts2finalmix", 3000, 1), false).unwrap();
        desinstaller_racines(&racines, &garde, &crate::mods_outils::cle_manifeste_outil("luabackend_steam"), false).unwrap();
        assert_eq!(std::fs::read(jeu.join("DBGHELP.dll")).unwrap(), DBGHELP);
        assert_eq!(std::fs::read(jeu.join("lua54.dll")).unwrap(), LUA54);
        assert!(!jeu.join("LuaBackend.toml").exists(), "celui de Frogtend part");
        assert!(outil_pose(&garde, "luabackend_steam").is_none());
        // Les TROIS déjà là et identiques : le manifeste seul, rien n'est écrit ni retiré.
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        for (n, c) in [("DBGHELP.dll", DBGHELP), ("lua54.dll", LUA54), ("LuaBackend.toml", TOML_STEAM)] {
            std::fs::write(jeu.join(n), c).unwrap();
        }
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        let garde = dossier_mods(&jeu);
        assert!(outil_pose(&garde, "luabackend_steam").unwrap().fichiers.iter().all(|p| p.sorte == "adopte"));
        desinstaller_racines(&racines, &garde, &cle_nexus("kingdomhearts2finalmix", 3000, 1), false).unwrap();
        desinstaller_racines(&racines, &garde, &crate::mods_outils::cle_manifeste_outil("luabackend_steam"), false).unwrap();
        assert!(jeu.join("DBGHELP.dll").is_file() && jeu.join("lua54.dll").is_file() && jeu.join("LuaBackend.toml").is_file());
    }

    #[test]
    fn luabackend_un_fichier_different_fait_refuser_et_n_est_jamais_ecrase() {
        for (n, attendu) in [("DBGHELP.dll", crate::mods_outils::CHARGEUR_EN_CONFLIT), ("lua54.dll", crate::mods_outils::CHARGEUR_EN_CONFLIT), ("LuaBackend.toml", crate::lua_kh::TOML_DIFFERENT)] {
            let d = tempfile::tempdir().unwrap();
            let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
            std::fs::write(jeu.join(n), b"autre contenu").unwrap();
            let e = poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap_err();
            assert_eq!(e.to_string(), attendu, "{n}");
            assert_eq!(std::fs::read(jeu.join(n)).unwrap(), b"autre contenu", "{n} jamais écrasé");
            assert!(installes_dans(&dossier_mods(&jeu)).is_empty(), "{n}");
        }
    }

    #[test]
    fn luabackend_partage_par_la_collection_et_jamais_les_deux() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        let garde = dossier_mods(&jeu);
        // L'autre LuaBackend n'est jamais posé à côté.
        let (_, _, _, epic) = bac_kh(d.path(), "luabackend_epic");
        assert_eq!(poser_kh(&jeu, &racines, &sv, epic, "luabackend_epic", 3001).unwrap_err().to_string(), crate::lua_kh::AUTRE_LUABACKEND);
        assert!(outil_pose(&garde, "luabackend_epic").is_none());
        // Un script d'un autre sous-jeu, noté pour l'AUTRE clé : il retient aussi celui-ci.
        desinstaller_racines(&racines, &garde, &cle_nexus("kingdomhearts2finalmix", 3000, 1), false).unwrap();
        let script = Manifeste { cle: cle_local("kingdomheartsfinalmix", "2222222222222222"), etat: "installe".into(), outils_requis: vec!["luabackend_epic".into()], mod_local: Some("2222222222222222".into()), ..Default::default() };
        ecrire_manifeste(&garde, &script).unwrap();
        let cle_outil = crate::mods_outils::cle_manifeste_outil("luabackend_steam");
        assert_eq!(desinstaller_racines(&racines, &garde, &cle_outil, false).unwrap_err().to_string(), OUTIL_UTILISE);
        assert!(jeu.join("DBGHELP.dll").is_file());
        // Illisible mais qui semble l'exiger : retenu aussi.
        std::fs::remove_file(garde.join(format!("{}.json", script.cle))).unwrap();
        std::fs::write(garde.join("ffffffffffffffff.json"), br#"{"outils_requis": ["luabackend_epic"], "illisible": "#).unwrap();
        assert_eq!(desinstaller_racines(&racines, &garde, &cle_outil, false).unwrap_err().to_string(), OUTIL_UTILISE);
        std::fs::remove_file(garde.join("ffffffffffffffff.json")).unwrap();
        // Plus aucun script : il part.
        desinstaller_racines(&racines, &garde, &cle_outil, false).unwrap();
        assert!(!jeu.join("DBGHELP.dll").exists());
    }

    fn retirer_kh(racines: &Racines, jeu: &Path, mod_id: u64, cle: &str) {
        let garde = dossier_mods(jeu);
        desinstaller_racines(racines, &garde, &cle_nexus("kingdomhearts2finalmix", mod_id, 1), false).unwrap();
        desinstaller_racines(racines, &garde, &crate::mods_outils::cle_manifeste_outil(cle), false).unwrap();
    }

    #[test]
    fn luabackend_adopte_meme_avec_refuser_si_present() {
        // La fixture réelle, modifiée DANS CE TEST : Firehouse servirait `refuser_si_present: DBGHELP.dll`.
        let mut v = outil_kh("luabackend_steam");
        v["refuser_si_present"] = serde_json::json!([{"racine": "jeu", "chemin": "DBGHELP.dll"}]);
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh_avec(d.path(), "luabackend_steam", TOML_STEAM, v.clone());
        std::fs::write(jeu.join("DBGHELP.dll"), DBGHELP).unwrap();
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        assert_eq!(outil_pose(&dossier_mods(&jeu), "luabackend_steam").unwrap().fichiers.iter().find(|p| p.chemin == "DBGHELP.dll").unwrap().sorte, "adopte");
        // Un DBGHELP.dll étranger (Panacea) : toujours refusé.
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh_avec(d.path(), "luabackend_steam", TOML_STEAM, v);
        std::fs::write(jeu.join("DBGHELP.dll"), b"panacea").unwrap();
        assert!(poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).is_err());
        assert_eq!(std::fs::read(jeu.join("DBGHELP.dll")).unwrap(), b"panacea");
    }

    #[test]
    fn luabackend_mis_a_jour_garde_ses_adoptes_sans_les_toucher() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        std::fs::write(jeu.join("DBGHELP.dll"), DBGHELP).unwrap();
        let date = std::fs::metadata(jeu.join("DBGHELP.dll")).unwrap().modified().unwrap();
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        // Une nouvelle révision (réglage changé) : mise à jour acceptée.
        let mut v2 = outil_kh("luabackend_steam");
        v2["revision"] = serde_json::json!("f00000000002");
        let (_, _, _, outil2) = bac_kh_avec(d.path(), "luabackend_steam", b"[kh2]\r\n# v2\r\n", v2);
        poser_kh_avec(&jeu, &racines, &sv, outil2, "luabackend_steam", 3001, true, &|_, _, _| {}).unwrap();
        let m = outil_pose(&dossier_mods(&jeu), "luabackend_steam").unwrap();
        assert_eq!(m.outil.as_ref().unwrap().revision, "f00000000002");
        assert_eq!(m.fichiers.iter().find(|p| p.chemin == "DBGHELP.dll").unwrap().sorte, "adopte", "reporté");
        assert_eq!(std::fs::read(jeu.join("LuaBackend.toml")).unwrap(), b"[kh2]\r\n# v2\r\n");
        assert_eq!(std::fs::metadata(jeu.join("DBGHELP.dll")).unwrap().modified().unwrap(), date, "jamais réécrit");
        assert_eq!(std::fs::read(jeu.join("DBGHELP.dll")).unwrap(), DBGHELP);
    }

    #[test]
    fn luabackend_un_adopte_en_lecture_seule_ne_bloque_pas_le_retrait() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        std::fs::write(jeu.join("DBGHELP.dll"), DBGHELP).unwrap();
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        let f = jeu.join("DBGHELP.dll");
        let mut perm = std::fs::metadata(&f).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&f, perm.clone()).unwrap();
        let r = std::panic::catch_unwind(|| retirer_kh(&racines, &jeu, 3000, "luabackend_steam"));
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&f, perm).unwrap();
        assert!(r.is_ok(), "l'adopté n'est jamais retiré : sa lecture seule ne compte pas");
        assert_eq!(std::fs::read(&f).unwrap(), DBGHELP);
        assert!(!jeu.join("lua54.dll").exists());
    }

    #[test]
    fn luabackend_un_adopte_change_pendant_la_pose_fait_tout_defaire() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        let f = jeu.join("DBGHELP.dll");
        std::fs::write(&f, DBGHELP).unwrap();
        let change = |_: &'static str, _: u64, _: u64| {
            let _ = std::fs::write(jeu.join("DBGHELP.dll"), b"change entre-temps");
        };
        let e = poser_kh_avec(&jeu, &racines, &sv, outil, "luabackend_steam", 3000, false, &change).unwrap_err();
        assert_eq!(e.to_string(), crate::mods_outils::CHARGEUR_EN_CONFLIT);
        assert!(outil_pose(&dossier_mods(&jeu), "luabackend_steam").is_none(), "l'outil est défait");
        assert!(!jeu.join("lua54.dll").exists());
        assert_eq!(std::fs::read(&f).unwrap(), b"change entre-temps", "jamais effacé");
    }

    #[test]
    fn luabackend_changer_de_boutique_avec_un_reglage_adopte_le_dit_clairement() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, outil) = bac_kh(d.path(), "luabackend_steam");
        std::fs::write(jeu.join("LuaBackend.toml"), TOML_STEAM).unwrap();
        poser_kh(&jeu, &racines, &sv, outil, "luabackend_steam", 3000).unwrap();
        retirer_kh(&racines, &jeu, 3000, "luabackend_steam");
        assert_eq!(std::fs::read(jeu.join("LuaBackend.toml")).unwrap(), TOML_STEAM, "l'adopté reste");
        let (_, _, _, epic) = bac_kh_avec(d.path(), "luabackend_epic", b"[kh2]\r\n# epic\r\n", outil_kh("luabackend_epic"));
        let e = poser_kh(&jeu, &racines, &sv, epic, "luabackend_epic", 3001).unwrap_err();
        assert_eq!(e.to_string(), crate::lua_kh::TOML_AUTRE_BOUTIQUE);
        assert_eq!(std::fs::read(jeu.join("LuaBackend.toml")).unwrap(), TOML_STEAM, "jamais touché");
        // Un réglage étranger (jamais adopté) : le message ordinaire.
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, sv, _) = bac_kh(d.path(), "luabackend_steam");
        std::fs::write(jeu.join("LuaBackend.toml"), b"le sien").unwrap();
        let (_, _, _, epic) = bac_kh_avec(d.path(), "luabackend_epic", b"[kh2]\r\n# epic\r\n", outil_kh("luabackend_epic"));
        assert_eq!(poser_kh(&jeu, &racines, &sv, epic, "luabackend_epic", 3001).unwrap_err().to_string(), crate::lua_kh::TOML_DIFFERENT);
    }

    #[test]
    fn un_adopte_n_est_sain_que_pour_luabackend_et_ses_fichiers() {
        let d = tempfile::tempdir().unwrap();
        let garde = d.path().join("garde");
        let adopte = |chemin: &str| Pose { chemin: chemin.into(), sorte: "adopte".into(), sha256_pose: "a".repeat(64), sha256_origine: None, racine: RACINE_JEU.into() };
        let outil = |cle: &str, chemin: &str| Manifeste {
            cle: crate::mods_outils::cle_manifeste_outil(cle),
            etat: "installe".into(),
            outil: Some(crate::mods_outils::OutilPose { cle: cle.into(), nom: cle.into(), version: "1".into(), revision: "r".into(), sha256: "b".repeat(64), portee: "jeu".into(), requiert: vec![] }),
            fichiers: vec![adopte(chemin)],
            ..Default::default()
        };
        ecrire_manifeste(&garde, &outil("luabackend_steam", "DBGHELP.dll")).unwrap();
        ecrire_manifeste(&garde, &outil("luabackend_epic", "autre.dll")).unwrap();
        ecrire_manifeste(&garde, &outil("reshade", "dxgi.dll")).unwrap();
        let mut un_mod = outil("luabackend_steam", "lua54.dll");
        un_mod.cle = "0123456789abcdef".into();
        un_mod.outil = None;
        ecrire_manifeste(&garde, &un_mod).unwrap();
        let lus: Vec<String> = installes_dans(&garde).into_iter().map(|m| m.cle).collect();
        assert_eq!(lus, [crate::mods_outils::cle_manifeste_outil("luabackend_steam")]);
    }

    fn poser_palworld(jeu: &Path, racines: &Racines, archive: &Path, sv: &crate::nexus_relais::SavoirNexus, outil: OutilFourni) -> Resultat<Bilan> {
        let actions = serde_json::json!([
            {"action": "installer_outil", "cle": "ue4ss_palworld"},
            {"action": "poser_mod", "regles": [{"depuis": "MonMod/", "vers_racine": "ue4ss_mods", "vers": "MonMod/"}], "ignorer": []}
        ]);
        let p = plan("palworld", 2000, actions, 1);
        let dm = demande("palworld", 2000, archive, vec![outil]);
        let f = FauxOutil::nouveau(jeu);
        installer_plan_nexus_avec_lanceur(racines, &dossier_mods(jeu), archive, sv, &p, &dm, &mut SuiviPose::default(), &f, &|_, _, _| {})
    }

    #[test]
    fn ue4ss_se_pose_dans_ses_racines_nommees_et_se_retire() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, archive, sv, outil) = bac_palworld(d.path(), true);
        poser_palworld(&jeu, &racines, &archive, &sv, outil).unwrap();
        let w = jeu.join("Pal/Binaries/Win64");
        assert!(w.join("dwmapi.dll").is_file() && w.join("ue4ss/UE4SS.dll").is_file() && w.join("ue4ss/Mods/mods.txt").is_file());
        assert!(w.join("ue4ss/Mods/MonMod/Scripts/main.lua").is_file());
        assert!(!jeu.join("dwmapi.dll").exists());
        let garde = dossier_mods(&jeu);
        let cle = cle_nexus("palworld", 2000, 1);
        desinstaller_racines(&racines, &garde, &cle, false).unwrap();
        desinstaller_racines(&racines, &garde, &crate::mods_outils::cle_manifeste_outil("ue4ss_palworld"), false).unwrap();
        assert!(!w.join("dwmapi.dll").exists() && !w.join("ue4ss").exists());
        assert!(w.join("Palworld-Win64-Shipping.exe").is_file());
    }

    #[test]
    fn ue4ss_refuse_un_autre_exemplaire_une_dll_deja_la_ou_une_archive_incomplete() {
        // Un UE4SS posé à la main (Mods/NativeMods/UE4SS).
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, archive, sv, outil) = bac_palworld(d.path(), true);
        std::fs::create_dir_all(jeu.join("Mods/NativeMods/UE4SS")).unwrap();
        let e = poser_palworld(&jeu, &racines, &archive, &sv, outil).unwrap_err();
        assert!(e.to_string().contains("déjà un « UE4SS pour Palworld »"), "{e}");
        assert!(!jeu.join("Pal/Binaries/Win64/dwmapi.dll").exists());
        // Une dwmapi.dll déjà dans la racine CIBLE (un autre chargeur).
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, archive, sv, outil) = bac_palworld(d.path(), true);
        std::fs::write(jeu.join("Pal/Binaries/Win64/dwmapi.dll"), b"autre").unwrap();
        assert_eq!(poser_palworld(&jeu, &racines, &archive, &sv, outil).unwrap_err().to_string(), crate::mods_outils::CHARGEUR_EN_CONFLIT);
        assert_eq!(std::fs::read(jeu.join("Pal/Binaries/Win64/dwmapi.dll")).unwrap(), b"autre");
        // Une archive sans `ue4ss/UE4SS.dll` (requis).
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, archive, sv, outil) = bac_palworld(d.path(), false);
        assert!(poser_palworld(&jeu, &racines, &archive, &sv, outil).unwrap_err().to_string().contains("ne contient pas"));
        assert!(installes_dans(&dossier_mods(&jeu)).is_empty());
    }

    // ---- Relectures du lot 1.77 (B1, S1-S11, I1-I4) ----

    fn poser_autre(b: &Bac, mod_id: u64, archive: &Path, actions: Value, fichiers: u64, lanceur: &FauxOutil, suivi: &mut SuiviPose) -> Resultat<Bilan> {
        let p = plan("skyrimspecialedition", mod_id, actions, fichiers);
        let dm = demande("skyrimspecialedition", mod_id, archive, vec![b.outil.clone()]);
        installer_plan_nexus_avec_lanceur(&b.racines, &b.garde, archive, &b.sv, &p, &dm, suivi, lanceur, &|_, _, _| {})
    }

    fn manifeste(b: &Bac, mod_id: u64) -> Manifeste {
        let cle = cle_nexus("skyrimspecialedition", mod_id, 1);
        installes_dans(&b.garde).into_iter().find(|m| m.cle == cle).unwrap()
    }

    const BODY: &str = "Data/meshes/actors/character/body.nif";

    #[test]
    fn b1_une_defaite_incomplete_garde_son_etat_et_refuse_le_retrait() {
        let b = bac_skyrim(true);
        let mut f = faux(&b.jeu, JOURNAL_OK);
        // L'outil supprime un fichier sans copie : hors liste, et la défaite ne peut pas le remettre.
        f.supprime = vec!["Data/CalienteTools/BodySlide/OutfitStudio.exe".into()];
        let mut suivi = SuiviPose::default();
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!((suivi.code_outil, suivi.laisses_outil), (Some("outil_hors_liste"), 1));
        assert_eq!(std::fs::read(b.jeu.join(BODY)).unwrap(), b"corps d'origine", "ce qui a une copie est remis");
        let m = manifeste(&b, 1000);
        assert!(m.construction_laissee && m.construction_en_cours.is_none());
        let travail = b.garde.join(&m.cle);
        let dc = crate::mods_construction::dossier_construction(&travail);
        assert!(dc.join(crate::mods_construction::ETAT_LAISSE).is_file() && dc.join("copies").is_dir());
        assert!(crate::mods_construction::lire_etat_laisse(&travail).is_some());
        // S3 : le dossier du mod est précieux tant qu'une construction y garde quelque chose.
        assert!(a_garder(&travail));
        assert_eq!(desinstaller_racines(&b.racines, &b.garde, &m.cle, false).unwrap_err().to_string(), CONSTRUCTION_LAISSEE);
        assert!(dc.join("copies").is_dir(), "jamais une copie effacée");
    }

    #[test]
    fn s2_l_outil_modifie_ou_accompagne_n_est_jamais_lance() {
        let b = bac_skyrim(true);
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &faux(&b.jeu, JOURNAL_OK), &mut SuiviPose::default()).unwrap();
        let a2 = b.jeu.parent().unwrap().join("mod2.zip");
        zip_de(&a2, &[("CalienteTools/BodySlide/SliderSets/Robe2.osp", b"<x/>")]);
        // Un autre programme à côté de l'outil.
        std::fs::write(b.jeu.join("Data/CalienteTools/BodySlide/intrus.dll"), b"MZ").unwrap();
        let f = faux(&b.jeu, JOURNAL_OK);
        let mut suivi = SuiviPose::default();
        poser_autre(&b, 1001, &a2, actions_bodyslide("CBBE,CBBE Bodies"), 1, &f, &mut suivi).unwrap();
        assert_eq!((suivi.code_outil, suivi.detail_outil), (Some("outil_echec"), Some("outil_modifie")));
        assert!(f.recu.lock().unwrap().is_empty());
        assert!(!manifeste(&b, 1001).a_activer.is_empty());
        // Le programme de l'outil changé depuis sa pose.
        std::fs::remove_file(b.jeu.join("Data/CalienteTools/BodySlide/intrus.dll")).unwrap();
        desinstaller_racines(&b.racines, &b.garde, &manifeste(&b, 1001).cle, false).unwrap();
        std::fs::write(b.jeu.join("Data/CalienteTools/BodySlide/BodySlide.exe"), b"MZ autre").unwrap();
        let f = faux(&b.jeu, JOURNAL_OK);
        let mut suivi = SuiviPose::default();
        poser_autre(&b, 1001, &a2, actions_bodyslide("CBBE,CBBE Bodies"), 1, &f, &mut suivi).unwrap();
        assert_eq!(suivi.detail_outil, Some("outil_modifie"));
        assert!(f.recu.lock().unwrap().is_empty());
    }

    /// Des outils du PC où KHPCPatchManager est installé avec, pour programme, `programme` (son contenu).
    fn outils_pc_avec_kh(d: &Path, programme: &[u8]) -> OutilsPc {
        let op = OutilsPc { dossier: d.join("outils"), garde: d.join("garde-pc") };
        std::fs::write(d.join("kh.exe"), programme).unwrap();
        let m = Manifeste {
            cle: crate::mods_outils::cle_manifeste_outil(crate::patchs_kh::CLE_OUTIL),
            etat: "installe".into(),
            outil: Some(crate::mods_outils::OutilPose {
                cle: crate::patchs_kh::CLE_OUTIL.into(),
                nom: "KHPCPatchManager".into(),
                version: "1.2.1".into(),
                revision: "194f8fa19eb4".into(),
                sha256: "194f8fa19eb4c8f8011ce77ea585ab41b8e93cc70b7ec22e4d1c3cfb11787e13".into(),
                portee: "pc".into(),
                requiert: vec![],
            }),
            fichiers: vec![Pose { chemin: "KHPCPatchManager.exe".into(), sorte: "ajoute".into(), sha256_pose: crate::sauvegarde::empreinte(&d.join("kh.exe")).unwrap(), sha256_origine: None, racine: RACINE_JEU.into() }],
            ..Default::default()
        };
        ecrire_manifeste(&op.garde, &m).unwrap();
        assert_eq!(crate::patchs_kh::empreintes_khpcpatchmanager(Some(&op)).len(), 1);
        op
    }

    #[test]
    fn executer_outil_ne_lance_jamais_khpcpatchmanager_reconnu_par_son_empreinte() {
        // Le programme de l'outil (`BodySlide.exe`) VAUT KHPCPatchManager : au lancement (posé dans ce même plan).
        let b = bac_skyrim(true);
        let op = outils_pc_avec_kh(b._d.path(), b"MZ bodyslide");
        let p = plan("skyrimspecialedition", 1000, actions_bodyslide("CBBE,CBBE Bodies"), 1);
        let dm = DemandeNexus { outils_pc: Some(op.clone()), ..demande("skyrimspecialedition", 1000, &b.archive, vec![b.outil.clone()]) };
        let f = faux(&b.jeu, JOURNAL_OK);
        let mut suivi = SuiviPose::default();
        installer_plan_nexus_avec_lanceur(&b.racines, &b.garde, &b.archive, &b.sv, &p, &dm, &mut suivi, &f, &|_, _, _| {}).unwrap();
        assert_eq!((suivi.code_outil, suivi.detail_outil), (Some("outil_echec"), Some("outil_modifie")));
        assert!(f.recu.lock().unwrap().is_empty(), "jamais lancé");
        // Déjà là à la résolution : le plan entier est refusé.
        let a2 = b.jeu.parent().unwrap().join("mod2.zip");
        zip_de(&a2, &[("CalienteTools/BodySlide/SliderSets/Robe2.osp", b"<x/>")]);
        let p2 = plan("skyrimspecialedition", 1001, actions_bodyslide("CBBE,CBBE Bodies"), 1);
        let dm2 = DemandeNexus { outils_pc: Some(op), ..demande("skyrimspecialedition", 1001, &a2, vec![b.outil.clone()]) };
        let f2 = faux(&b.jeu, JOURNAL_OK);
        assert!(installer_plan_nexus_avec_lanceur(&b.racines, &b.garde, &a2, &b.sv, &p2, &dm2, &mut SuiviPose::default(), &f2, &|_, _, _| {}).is_err());
        assert!(f2.recu.lock().unwrap().is_empty());
        // Témoin : un autre KHPCPatchManager (autre empreinte) ne gêne pas BodySlide.
        let t = bac_skyrim(true);
        let op_t = outils_pc_avec_kh(t._d.path(), b"MZ autre programme");
        let dm_t = DemandeNexus { outils_pc: Some(op_t), ..demande("skyrimspecialedition", 1000, &t.archive, vec![t.outil.clone()]) };
        let ft = faux(&t.jeu, JOURNAL_OK);
        let mut st = SuiviPose::default();
        installer_plan_nexus_avec_lanceur(&t.racines, &t.garde, &t.archive, &t.sv, &plan("skyrimspecialedition", 1000, actions_bodyslide("CBBE,CBBE Bodies"), 1), &dm_t, &mut st, &ft, &|_, _, _| {}).unwrap();
        assert!(!ft.recu.lock().unwrap().is_empty(), "lancé : {:?}", st.detail_outil);
    }

    #[test]
    fn s2_un_mod_ne_pose_jamais_de_programme_dans_le_dossier_de_l_outil() {
        let b = bac_skyrim(true);
        let a2 = b.jeu.parent().unwrap().join("piege.zip");
        zip_de(&a2, &[("CalienteTools/BodySlide/version.dll", b"MZ piege")]);
        let f = faux(&b.jeu, JOURNAL_OK);
        let e = poser_autre(&b, 1002, &a2, actions_bodyslide("CBBE,CBBE Bodies"), 1, &f, &mut SuiviPose::default()).unwrap_err();
        assert!(e.to_string().contains("programme dans le dossier d'un outil"), "{e}");
        assert!(installes_dans(&b.garde).is_empty() && f.recu.lock().unwrap().is_empty());
    }

    #[test]
    fn s11_frogtend_en_administrateur_ne_lance_rien() {
        let b = bac_skyrim(true);
        let mut f = faux(&b.jeu, JOURNAL_OK);
        f.eleve = true;
        let mut suivi = SuiviPose::default();
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!((suivi.code_outil, suivi.detail_outil), (Some("outil_echec"), Some("eleve")));
        assert!(f.recu.lock().unwrap().is_empty());
        assert_eq!(std::fs::read(b.jeu.join(BODY)).unwrap(), b"corps d'origine");
        assert_eq!(manifeste(&b, 1000).a_activer, [geste_construire("BodySlide and Outfit Studio")]);
    }

    #[test]
    fn s1_le_journal_d_un_mod_est_refuse_et_l_ancien_journal_est_mis_de_cote() {
        // Un ancien journal de la personne : mis de côté pendant la construction (jamais effacé avant).
        let b = bac_skyrim(true);
        let j = "Data/CalienteTools/BodySlide/Log_BS.txt";
        let mut f = faux(&b.jeu, "[12:00:00][1]\tFailed to build 'Robe'\r\n");
        // Le journal ne peut être créé que si le dossier existe : il viendra de l'outil posé juste avant.
        let mut suivi = SuiviPose::default();
        // Une première pose sans journal ancien : l'échec garde le journal de la construction (pour comprendre).
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!(suivi.code_outil, Some("outil_echec"));
        assert!(std::fs::read_to_string(b.jeu.join(j)).unwrap().contains("Failed to build"));
        desinstaller_racines(&b.racines, &b.garde, &manifeste(&b, 1000).cle, false).unwrap();
        // Un ancien journal là : une construction défaite le REMET tel quel.
        std::fs::write(b.jeu.join(j), "ancien journal\r\n").unwrap();
        f.fin = crate::mods_construction::FinOutil::Delai;
        let mut suivi = SuiviPose::default();
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!(suivi.code_outil, Some("outil_delai"));
        assert_eq!(std::fs::read_to_string(b.jeu.join(j)).unwrap(), "ancien journal\r\n");
        desinstaller_racines(&b.racines, &b.garde, &manifeste(&b, 1000).cle, false).unwrap();
        // Un journal posé par un AUTRE mod : la construction est refusée avant de rien toucher.
        std::fs::remove_file(b.jeu.join(j)).unwrap();
        let a2 = b.jeu.parent().unwrap().join("journal.zip");
        zip_de(&a2, &[("CalienteTools/BodySlide/Log_BS.txt", b"d'un mod")]);
        let sans_lancer = serde_json::json!([
            {"action": "installer_outil", "cle": "bodyslide"},
            {"action": "poser_mod", "regles": [{"depuis": "CalienteTools/", "vers_racine": "data", "vers": "CalienteTools/"}], "ignorer": []}
        ]);
        poser_autre(&b, 1003, &a2, sans_lancer, 1, &f, &mut SuiviPose::default()).unwrap();
        let g = faux(&b.jeu, JOURNAL_OK);
        let e = poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &g, &mut SuiviPose::default()).unwrap_err();
        assert_eq!(e.to_string(), crate::mods_outils::commande_hors_regles().to_string());
        assert!(g.recu.lock().unwrap().is_empty());
        assert_eq!(std::fs::read(b.jeu.join(j)).unwrap(), b"d'un mod");
    }

    #[test]
    fn i2_un_fichier_du_mod_reecrit_par_l_outil_se_retire_proprement() {
        let b = bac_skyrim(true);
        let a2 = b.jeu.parent().unwrap().join("corps.zip");
        zip_de(&a2, &[("CalienteTools/BodySlide/SliderSets/Corps.osp", b"<x/>"), ("meshes/actors/character/body.nif", b"corps du mod"), ("meshes/armor/x.nif", b"x du mod")]);
        let mut actions = actions_bodyslide("CBBE,CBBE Bodies");
        actions[2]["regles"] = serde_json::json!([
            {"depuis": "CalienteTools/", "vers_racine": "data", "vers": "CalienteTools/"},
            {"depuis": "meshes/", "vers_racine": "data", "vers": "meshes/"}
        ]);
        let mut f = faux(&b.jeu, JOURNAL_OK);
        f.ecrit = vec![(BODY.into(), b"corps construit".to_vec()), ("Data/meshes/armor/x.nif".into(), b"x construit".to_vec())];
        let mut suivi = SuiviPose::default();
        poser_autre(&b, 1004, &a2, actions, 3, &f, &mut suivi).unwrap();
        assert_eq!(suivi.code_outil, None, "{suivi:?}");
        let m = manifeste(&b, 1004);
        assert_eq!(m.reecrits.len(), 2);
        assert!(m.fichiers.iter().any(|p| p.chemin == BODY && p.sorte == "remplace"));
        let r = desinstaller_racines(&b.racines, &b.garde, &m.cle, false).unwrap();
        assert!(r.gardes.is_empty() && r.a_reconstruire == 0, "{r:?}");
        assert_eq!(std::fs::read(b.jeu.join(BODY)).unwrap(), b"corps d'origine");
        assert!(!b.jeu.join("Data/meshes/armor/x.nif").exists());
    }

    #[test]
    fn i3_la_pile_des_constructions_et_les_reecrits_a_reconstruire() {
        let b = bac_skyrim(true);
        let mut fa = faux(&b.jeu, JOURNAL_OK);
        fa.ecrit = vec![(BODY.into(), b"corps A".to_vec())];
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &fa, &mut SuiviPose::default()).unwrap();
        let a2 = b.jeu.parent().unwrap().join("mod2.zip");
        zip_de(&a2, &[("CalienteTools/BodySlide/SliderSets/B.osp", b"<x/>")]);
        let mut fb = faux(&b.jeu, JOURNAL_OK);
        fb.ecrit = vec![(BODY.into(), b"corps B".to_vec())];
        let mut suivi = SuiviPose::default();
        poser_autre(&b, 1001, &a2, actions_bodyslide("CBBE,CBBE Bodies"), 1, &fb, &mut suivi).unwrap();
        assert_eq!(suivi.code_outil, None, "{suivi:?}");
        // B a reconstruit par-dessus A : A ne part pas avant B.
        let ka = manifeste(&b, 1000).cle;
        let e = desinstaller_racines(&b.racines, &b.garde, &ka, false).unwrap_err();
        assert!(e.to_string().contains("a reconstruit des fichiers de ce mod"), "{e}");
        desinstaller_racines(&b.racines, &b.garde, &manifeste(&b, 1001).cle, false).unwrap();
        assert_eq!(std::fs::read(b.jeu.join(BODY)).unwrap(), b"corps A");
        // La personne change le fichier construit : « à reconstruire », sa note gardée avec sa copie.
        std::fs::write(b.jeu.join(BODY), b"change par la personne").unwrap();
        let r = desinstaller_racines(&b.racines, &b.garde, &ka, false).unwrap();
        assert_eq!(r.a_reconstruire, 1);
        let dc = crate::mods_construction::dossier_construction(&b.garde.join(&ka));
        let note: Vec<crate::mods_construction::Reecrit> = serde_json::from_slice(&std::fs::read(dc.join("laissees.json")).unwrap()).unwrap();
        assert_eq!(note[0].chemin, BODY);
        assert_eq!(std::fs::read(b.garde.join(&ka).join(&note[0].copie)).unwrap(), b"corps d'origine");
        assert!(a_garder(&b.garde.join(&ka)));
        assert_eq!(std::fs::read(b.jeu.join(BODY)).unwrap(), b"change par la personne");
    }

    #[test]
    fn i4_les_fichiers_crees_par_l_outil_partent_avec_lui() {
        let b = bac_skyrim(true);
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &faux(&b.jeu, JOURNAL_OK), &mut SuiviPose::default()).unwrap();
        let cle_o = crate::mods_outils::cle_manifeste_outil("bodyslide");
        let o = installes_dans(&b.garde).into_iter().find(|m| m.cle == cle_o).unwrap();
        for f in ["Data/CalienteTools/BodySlide/Log_BS.txt", "Data/CalienteTools/BodySlide/BuildSelection.xml"] {
            assert!(o.fichiers.iter().any(|p| p.chemin == f), "{f}");
            assert!(o.fichiers_libres.iter().any(|p| p == f), "{f}");
        }
        desinstaller_racines(&b.racines, &b.garde, &manifeste(&b, 1000).cle, false).unwrap();
        // L'outil a réécrit son journal depuis : jamais pris pour un fichier de la personne.
        std::fs::write(b.jeu.join("Data/CalienteTools/BodySlide/Log_BS.txt"), "un autre passage").unwrap();
        let r = desinstaller_racines(&b.racines, &b.garde, &cle_o, false).unwrap();
        assert!(r.gardes.is_empty(), "{r:?}");
        assert!(!b.jeu.join("Data/CalienteTools").exists());
    }

    #[test]
    fn s6_jamais_un_dossier_cree_pour_un_reglage_xml() {
        let d = tempfile::tempdir().unwrap();
        let e = ecrire_a_la_place(&d.path().join("absent/Config.xml"), b"<x/>").unwrap_err();
        assert!(e.to_string().contains("n'existe pas"), "{e}");
        assert!(!d.path().join("absent").exists());
        ecrire_a_la_place(&d.path().join("Config.xml"), b"<x/>").unwrap();
        assert_eq!(std::fs::read(d.path().join("Config.xml")).unwrap(), b"<x/>");
    }

    #[test]
    fn s9_un_ue4ss_pose_par_un_autre_mod_n_est_jamais_pris_pour_le_notre() {
        let d = tempfile::tempdir().unwrap();
        let (jeu, racines, _archive, sv, outil) = bac_palworld(d.path(), true);
        // Un mod (sans outil) a posé des fichiers dans Mods/NativeMods/UE4SS.
        let a = d.path().join("natif.zip");
        zip_de(&a, &[("UE4SS/ue4ss.dll", b"autre ue4ss")]);
        let p = plan("palworld", 2001, serde_json::json!([{"action": "poser_mod", "regles": [{"depuis": "UE4SS/", "vers_racine": "jeu", "vers": "Mods/NativeMods/UE4SS/"}], "ignorer": []}]), 1);
        let dm = demande("palworld", 2001, &a, vec![]);
        installer_plan_nexus_avec_lanceur(&racines, &dossier_mods(&jeu), &a, &sv, &p, &dm, &mut SuiviPose::default(), &FauxOutil::nouveau(&jeu), &|_, _, _| {}).unwrap();
        let archive = d.path().join("mod.zip");
        let e = poser_palworld(&jeu, &racines, &archive, &sv, outil).unwrap_err();
        assert!(e.to_string().contains("déjà un « UE4SS pour Palworld »"), "{e}");
        assert!(!jeu.join("Pal/Binaries/Win64/dwmapi.dll").exists());
    }

    // ---- Contre-relecture (N1-N4) ----

    /// Remet un fichier tel qu'il était dans l'instantané d'un état (contenu ET date) : la personne l'a rapporté.
    fn rapporter(b: &Bac, etat: &crate::mods_construction::EtatConstruction, rel: &str, contenu: &[u8]) {
        let f = b.jeu.join(rel);
        std::fs::write(&f, contenu).unwrap();
        let date = etat.instantane.fichiers[rel].date;
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_nanos(u64::try_from(date).unwrap());
        std::fs::File::options().write(true).open(&f).unwrap().set_modified(t).unwrap();
    }

    const OUTFIT: &str = "Data/CalienteTools/BodySlide/OutfitStudio.exe";

    #[test]
    fn n1_une_construction_laissee_se_reessaie_puis_le_retrait_passe() {
        for par_la_reprise in [true, false] {
            let b = bac_skyrim(true);
            let contenu = {
                // Le contenu de l'outil posé, relu après une première pose réussie puis retirée.
                poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &faux(&b.jeu, JOURNAL_OK), &mut SuiviPose::default()).unwrap();
                let o = std::fs::read(b.jeu.join(OUTFIT)).unwrap();
                desinstaller_racines(&b.racines, &b.garde, &manifeste(&b, 1000).cle, false).unwrap();
                o
            };
            let mut f = faux(&b.jeu, JOURNAL_OK);
            f.supprime = vec![OUTFIT.into()];
            let mut suivi = SuiviPose::default();
            poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
            let cle = manifeste(&b, 1000).cle;
            let travail = b.garde.join(&cle);
            let etat = crate::mods_construction::lire_etat_laisse(&travail).unwrap();
            // Toujours absent : rien ne change (refus, état et copies gardés).
            assert!(!reprendre_constructions_abandonnees(&b.racines, &b.garde).is_empty());
            assert_eq!(desinstaller_racines(&b.racines, &b.garde, &cle, false).unwrap_err().to_string(), CONSTRUCTION_LAISSEE);
            assert!(manifeste(&b, 1000).construction_laissee && crate::mods_construction::lire_etat_laisse(&travail).is_some());
            // Rapporté tel qu'il était : la défaite devient complète, la marque part, le retrait passe.
            rapporter(&b, &etat, OUTFIT, &contenu);
            if par_la_reprise {
                assert!(reprendre_constructions_abandonnees(&b.racines, &b.garde).is_empty());
                assert!(!manifeste(&b, 1000).construction_laissee);
                assert!(!crate::mods_construction::dossier_construction(&travail).exists());
            }
            desinstaller_racines(&b.racines, &b.garde, &cle, false).unwrap();
            assert!(installes_dans(&b.garde).iter().all(|m| m.cle != cle));
        }
    }

    #[test]
    fn n2_jamais_l_empreinte_d_un_programme_adoptee() {
        let b = bac_skyrim(true);
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &faux(&b.jeu, JOURNAL_OK), &mut SuiviPose::default()).unwrap();
        let cle_o = crate::mods_outils::cle_manifeste_outil("bodyslide");
        let prog = "Data/CalienteTools/BodySlide/BodySlide.exe";
        modifier_manifeste(&b.garde, &cle_o, |m| m.fichiers_libres.push(prog.into())).unwrap();
        let o = installes_dans(&b.garde).into_iter().find(|m| m.cle == cle_o).unwrap();
        let avant = o.fichiers.iter().find(|p| p.chemin == prog).unwrap().sha256_pose.clone();
        std::fs::write(b.jeu.join(prog), b"MZ change").unwrap();
        std::fs::write(b.jeu.join("Data/CalienteTools/BodySlide/Log_BS.txt"), "autre passage").unwrap();
        let n = actualiser_fichiers_libres(&b.racines, &b.garde, &o).unwrap();
        assert_eq!(n.fichiers.iter().find(|p| p.chemin == prog).unwrap().sha256_pose, avant);
        let j = n.fichiers.iter().find(|p| p.chemin == "Data/CalienteTools/BodySlide/Log_BS.txt").unwrap();
        assert_eq!(j.sha256_pose, crate::sauvegarde::empreinte(&b.jeu.join(&j.chemin)).unwrap(), "le journal, lui, est libre");
    }

    #[test]
    fn n3_l_outil_est_reverifie_juste_avant_le_lancement() {
        let b = bac_skyrim(true);
        let mut f = faux(&b.jeu, JOURNAL_OK);
        // Un programme étranger apparaît APRÈS la première vérification (pendant la lecture de la version).
        f.pendant_version = vec![("Data/CalienteTools/BodySlide/intrus.dll".into(), b"MZ".to_vec())];
        std::fs::create_dir_all(b.jeu.join("Data/CalienteTools/BodySlide")).ok();
        std::fs::write(b.jeu.join("Data/CalienteTools/BodySlide/Log_BS.txt"), "ancien").ok();
        let mut suivi = SuiviPose::default();
        poser(&b, actions_bodyslide("CBBE,CBBE Bodies"), &f, &mut suivi).unwrap();
        assert_eq!((suivi.code_outil, suivi.detail_outil), (Some("outil_echec"), Some("outil_modifie")));
        assert!(f.recu.lock().unwrap().is_empty(), "jamais lancé");
        let m = manifeste(&b, 1000);
        assert!(m.construction_en_cours.is_none() && !m.construction_laissee && !m.a_activer.is_empty());
        assert!(!crate::mods_construction::dossier_construction(&b.garde.join(&m.cle)).exists());
        assert_eq!(std::fs::read(b.jeu.join(BODY)).unwrap(), b"corps d'origine");
    }

    #[test]
    fn n4_une_preparation_coupee_avant_sa_marque_ne_bloque_rien() {
        let b = bac_skyrim(true);
        let sans_lancer = serde_json::json!([
            {"action": "installer_outil", "cle": "bodyslide"},
            {"action": "poser_mod", "regles": [{"depuis": "CalienteTools/", "vers_racine": "data", "vers": "CalienteTools/"}], "ignorer": []}
        ]);
        poser(&b, sans_lancer, &faux(&b.jeu, JOURNAL_OK), &mut SuiviPose::default()).unwrap();
        let m = manifeste(&b, 1000);
        let dc = crate::mods_construction::dossier_construction(&b.garde.join(&m.cle));
        // Des copies seules (coupure entre la préparation et la marque) : retirées par la reprise.
        std::fs::create_dir_all(dc.join("copies")).unwrap();
        std::fs::write(dc.join("copies/0"), b"corps d'origine").unwrap();
        assert!(reprendre_constructions_abandonnees(&b.racines, &b.garde).is_empty());
        assert!(!dc.exists());
        // Avec un ancien journal mis de côté (ou toute note), jamais retiré.
        for n in ["journal-avant", "laissees.json", "etat.json"] {
            std::fs::create_dir_all(dc.join("copies")).unwrap();
            std::fs::write(dc.join(n), b"x").unwrap();
            reprendre_constructions_abandonnees(&b.racines, &b.garde);
            assert!(dc.join(n).is_file(), "{n}");
            std::fs::remove_dir_all(&dc).unwrap();
        }
    }
}
