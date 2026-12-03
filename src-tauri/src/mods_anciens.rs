//! M2b (03/12) : reconnaître les ANCIENS mods d'un jeu PC à partir des archives qu'un ancien gestionnaire (Vortex) a
//! laissées sur le disque, pour N'IMPORTE QUEL jeu (✅ Seb 03/12 : les mods de tous les jeux PC ; Cyberpunk n'est
//! qu'un banc d'essai). LECTURE SEULE : rien n'est téléchargé, rien n'est écrit dans un jeu ni dans ce dossier.
//!
//! Le dossier des anciens téléchargements est un RÉGLAGE du PC (`pc.json` ▸ `dossierAnciensMods`, jamais en dur) ; il
//! contient un sous-dossier par jeu (en général le domaine Nexus : `cyberpunk2077`, `xcom2`… ; sinon la personne choisit
//! lequel). Frogtend le LISTE et LIT ses archives (.zip, .7z, .rar : reconnues par leur md5, aucune décompression), sans
//! jamais suivre un lien ni une jonction, et sans jamais lire un fichier « seulement sur OneDrive » (le lire le
//! téléchargerait). Le md5 est calculé ici ; seuls les md5 partent chez Firehouse (relais Nexus, contrat 1.54), jamais
//! un chemin ni un nom de fichier. Le résultat est gardé DANS LE DOSSIER DU PROFIL (jamais partagé entre profils : un
//! admin peut voir des mods adultes), et se relit hors ligne.

use crate::erreurs::{Erreur, Resultat};
use crate::nexus_relais::{Relais, ResultatMd5, LOT_MD5};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Le sous-dossier du profil où les reconnaissances sont gardées (une par jeu) : oublié avec le reste quand le jeton
/// change de compte (`noyau::oublier`).
pub const DOSSIER_CACHE: &str = "mods-anciens";

/// La clé du réglage du PC (`pc.json` ▸ `reglages`).
pub const REGLAGE: &str = "dossierAnciensMods";

/// Les archives lues (reconnues par leur md5, comme le fait Nexus).
const EXTENSIONS: [&str; 3] = ["zip", "7z", "rar"];

/// Le motif gardé quand la personne arrête la lecture.
pub const ARRETEE: &str = "Lecture arrêtée par toi : les empreintes déjà calculées sont gardées, rien n'a été demandé à Nexus.";

/// Le motif gardé quand la personne arrête pendant les questions à Nexus.
pub const ARRETEE_NEXUS: &str = "Arrêté par toi pendant les questions à Nexus Mods : ce qui est déjà su est gardé.";

/// Une archive trouvée dans le dossier du jeu (son chemin ne sort jamais d'ici).
#[derive(Debug, Clone, PartialEq)]
pub struct ArchiveLocale {
    pub nom: String,
    pub taille: u64,
    /// Sa date de modification (secondes depuis 1970) : avec le nom et la taille, dit si le md5 gardé vaut encore.
    pub modifie: u64,
    /// Seulement sur OneDrive (ou un autre nuage) : jamais lue, la lire la téléchargerait.
    pub en_ligne: bool,
    pub chemin: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatArchive {
    /// Un seul mod de Nexus a ce md5 (départagé par la taille au besoin).
    Reconnu,
    /// Nexus ne connaît pas ce md5 (ou le mod est caché à ce profil) : rien d'autre n'est dit.
    NonReconnu,
    /// Plusieurs mods différents ont exactement ce fichier : Frogtend ne choisit pas.
    Ambigu,
    /// Pas encore demandé (Firehouse ou Nexus n'a pas répondu, ou la lecture a été arrêtée).
    PasVerifie,
    /// L'archive n'a pas pu être lue sur ce PC.
    Illisible,
    /// Seulement sur OneDrive : pas lue (rien n'est téléchargé).
    EnLigne,
}

/// Une archive et ce que Nexus en dit. `nom` : le nom du fichier (jamais un chemin), la clé de la ligne.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchiveVue {
    pub nom: String,
    /// Le nom pour l'écran tant que Nexus n'a rien dit (« Immersive Flash »), sans numéro, version ni extension.
    pub nom_lisible: String,
    pub taille: u64,
    pub modifie: u64,
    #[serde(default)]
    pub md5: Option<String>,
    pub etat: EtatArchive,
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub file_id: Option<u64>,
    /// Le nom du fichier sur Nexus (gardé pour M2c ; jamais montré).
    #[serde(default)]
    pub nom_fichier: Option<String>,
    /// Le nom du mod sur Nexus.
    #[serde(default)]
    pub nom_mod: Option<String>,
    /// La version de CE fichier (M2c : la liste des fichiers n'est pas demandée en M2b, pour le quota).
    #[serde(default)]
    pub version: Option<String>,
    /// La dernière version du mod sur Nexus.
    #[serde(default)]
    pub version_mod: Option<String>,
    #[serde(default)]
    pub categorie: Option<String>,
    /// Le mod est réservé aux adultes (seul un admin le reçoit).
    #[serde(default)]
    pub adulte: bool,
    /// Ambigu : le nombre de mods différents qui ont ce md5.
    #[serde(default)]
    pub candidats: usize,
}

/// La reconnaissance des anciens mods d'un jeu, gardée pour le profil.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Reconnaissance {
    pub domaine: String,
    #[serde(default)]
    pub nom_jeu: Option<String>,
    /// Le sous-dossier lu, quand il ne porte pas le nom du domaine (choisi par la personne) ; `None` : le domaine.
    #[serde(default)]
    pub sous_dossier: Option<String>,
    /// Secondes depuis 1970.
    pub lu_le: String,
    pub archives: Vec<ArchiveVue>,
    /// Pourquoi elle n'est pas allée au bout (quota, Nexus coupé, Firehouse injoignable, arrêt) ; `None` : complète.
    #[serde(default)]
    pub incomplet: Option<String>,
}

/// Le fichier où la reconnaissance d'un jeu est gardée, dans le dossier de la session du profil.
pub fn fichier_cache(dossier_session: &Path, jeu: i64) -> PathBuf {
    dossier_session.join(DOSSIER_CACHE).join(format!("{jeu}.json"))
}

/// La reconnaissance gardée pour ce jeu (illisible ou absente : `None`).
pub fn lire_cache(dossier_session: &Path, jeu: i64) -> Option<Reconnaissance> {
    let o = std::fs::read(fichier_cache(dossier_session, jeu)).ok()?;
    serde_json::from_slice(&o).ok()
}

/// Au plus ce nombre de questions au relais pour `n` archives à identifier : les lots de md5, plus une fiche par mod
/// reconnu (au plus une par archive). Annoncé dans l'accord.
pub fn questions_max(n: usize) -> usize {
    n + n.div_ceil(LOT_MD5)
}

// ---------------------------------------------------------------------------------------------------------------
// Le dossier : lister et lire, jamais écrire, jamais suivre un lien, jamais lire ce qui n'est que sur OneDrive.
// ---------------------------------------------------------------------------------------------------------------

/// Ce qu'est un élément du dossier, vu sans le suivre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Nature {
    /// Lien symbolique ou jonction (point de réparation « substitut de nom ») : jamais suivi.
    Lien,
    /// Seulement en ligne, ou un autre point de réparation (en pratique : synchronisé par OneDrive) : jamais lu. Sans
    /// essai réel sur un fichier OneDrive présent, le refus prudent est gardé (avec un message vrai).
    Nuage,
    Ordinaire,
}

fn nature(m: &std::fs::Metadata) -> Nature {
    if m.file_type().is_symlink() {
        return Nature::Lien;
    }
    if crate::nuage_steam::en_ligne_seulement(m) {
        return Nature::Nuage;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Nature::Nuage;
        }
    }
    Nature::Ordinaire
}

const DOSSIER_NUAGE: &str = "Ce dossier est synchronisé par OneDrive : Frogtend ne le lit pas (rien n'est téléchargé). Choisis un dossier ordinaire.";

/// Le dossier réglé lui-même : là, un vrai dossier, pas un lien, une jonction ni un dossier OneDrive.
pub fn verifier_racine(racine: &Path) -> Resultat<()> {
    let m = std::fs::symlink_metadata(racine)
        .map_err(|_| Erreur::Reglage("Le dossier des anciens téléchargements de mods est introuvable : choisis-le de nouveau.".into()))?;
    match nature(&m) {
        Nature::Lien => return Err(Erreur::Refus("Le dossier des anciens téléchargements de mods est un lien : Frogtend ne le suit pas. Choisis le vrai dossier.".into())),
        Nature::Nuage => return Err(Erreur::Refus(DOSSIER_NUAGE.into())),
        Nature::Ordinaire => {}
    }
    if !m.is_dir() {
        return Err(Erreur::Reglage("Le dossier des anciens téléchargements de mods n'est pas un dossier : choisis-le de nouveau.".into()));
    }
    Ok(())
}

/// Un nom de sous-dossier sûr (un seul élément, jamais `..` ni un chemin).
fn nom_simple(nom: &str) -> bool {
    !nom.is_empty() && nom != "." && nom != ".." && !nom.contains(['/', '\\', ':'])
}

/// Le sous-dossier `nom` du dossier réglé (sans tenir compte des majuscules) ; `None` s'il n'y en a pas. Un lien ou une
/// jonction n'est jamais suivi.
pub fn sous_dossier(racine: &Path, nom: &str) -> Resultat<Option<PathBuf>> {
    verifier_racine(racine)?;
    if !nom_simple(nom) {
        return Ok(None);
    }
    let entrees = std::fs::read_dir(racine).map_err(|_| Erreur::Disque("Le dossier des anciens téléchargements de mods n'a pas pu être lu.".into()))?;
    for e in entrees.flatten() {
        if !e.file_name().to_string_lossy().eq_ignore_ascii_case(nom) {
            continue;
        }
        let p = e.path();
        let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
        match nature(&m) {
            Nature::Lien => return Err(Erreur::Refus("Le dossier des anciens téléchargements de ce jeu est un lien : Frogtend ne le suit pas.".into())),
            Nature::Nuage => return Err(Erreur::Refus(DOSSIER_NUAGE.into())),
            Nature::Ordinaire => {}
        }
        if m.is_dir() {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

/// Les sous-dossiers du dossier réglé (noms seulement, triés), avec leur nombre d'archives : pour que la personne
/// choisisse celui d'un jeu quand il ne porte pas le nom du domaine Nexus. Ni lien, ni jonction, ni dossier OneDrive.
pub fn sous_dossiers(racine: &Path) -> Resultat<Vec<(String, usize)>> {
    verifier_racine(racine)?;
    let entrees = std::fs::read_dir(racine).map_err(|_| Erreur::Disque("Le dossier des anciens téléchargements de mods n'a pas pu être lu.".into()))?;
    let mut l = Vec::new();
    for e in entrees.flatten() {
        let p = e.path();
        let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
        if nature(&m) != Nature::Ordinaire || !m.is_dir() {
            continue;
        }
        let n = lister(&p).map(|a| a.len()).unwrap_or(0);
        l.push((e.file_name().to_string_lossy().to_string(), n));
    }
    l.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    Ok(l)
}

/// Le nom pour l'écran d'une archive (« (4k) Immersive Bullet Holes-15309-4k-1718586866.rar » → « (4k) Immersive
/// Bullet Holes ») : la même règle que les mods rangés de Vortex.
pub fn nom_lisible(nom: &str) -> String {
    let sans_ext = Path::new(nom).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| nom.to_string());
    crate::mods_vortex::nom_du_mod(&sans_ext)
}

/// Les archives (.zip, .7z, .rar) du dossier, au premier niveau, triées par nom ; ni dossier, ni lien, ni jonction, ni
/// autre fichier. Une archive seulement sur OneDrive est listée (et marquée), jamais lue — testée AVANT le lien (un
/// fichier du nuage est aussi un point de réparation).
pub fn lister(dossier: &Path) -> Resultat<Vec<ArchiveLocale>> {
    let entrees = std::fs::read_dir(dossier).map_err(|_| Erreur::Disque("Le dossier des anciens téléchargements de ce jeu n'a pas pu être lu.".into()))?;
    let mut l = Vec::new();
    for e in entrees.flatten() {
        let p = e.path();
        let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
        let ext = p.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if !EXTENSIONS.contains(&ext.as_str()) || m.is_dir() {
            continue;
        }
        // Un lien n'est jamais suivi ; un fichier du nuage (OneDrive, même présent) est listé, jamais lu.
        let en_ligne = match nature(&m) {
            Nature::Lien => continue,
            Nature::Nuage => true,
            Nature::Ordinaire if m.is_file() => false,
            Nature::Ordinaire => continue,
        };
        let modifie = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        l.push(ArchiveLocale { nom: e.file_name().to_string_lossy().to_string(), taille: m.len(), modifie, en_ligne, chemin: p });
    }
    l.sort_by(|a, b| a.nom.to_lowercase().cmp(&b.nom.to_lowercase()).then_with(|| a.nom.cmp(&b.nom)));
    Ok(l)
}

/// La même archive (nom, taille, date) dans une reconnaissance gardée, avec son md5.
fn deja_lue<'a>(a: &ArchiveLocale, ancien: Option<&'a Reconnaissance>) -> Option<&'a ArchiveVue> {
    ancien?.archives.iter().find(|x| x.nom == a.nom && x.taille == a.taille && x.modifie == a.modifie && x.md5.is_some())
}

/// Les octets à lire (les archives dont le md5 n'est pas déjà gardé, hors OneDrive) : annoncés avant l'accord.
pub fn octets_a_lire(archives: &[ArchiveLocale], ancien: Option<&Reconnaissance>) -> u64 {
    archives.iter().filter(|a| !a.en_ligne && deja_lue(a, ancien).is_none()).map(|a| a.taille).sum()
}

/// Les archives seulement sur OneDrive dont le md5 n'est pas déjà connu : elles ne seront pas lues.
pub fn en_ligne_non_lues(archives: &[ArchiveLocale], ancien: Option<&Reconnaissance>) -> usize {
    archives.iter().filter(|a| a.en_ligne && deja_lue(a, ancien).is_none()).count()
}

/// Ouvre une archive SANS suivre un point de réparation (`FILE_FLAG_OPEN_REPARSE_POINT`) : si elle est devenue un lien,
/// une jonction ou un fichier du nuage entre la liste et l'ouverture, elle est refusée (jamais lue à travers).
fn ouvrir_sans_suivre(p: &Path) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.custom_flags(0x0020_0000);
    }
    let f = o.open(p)?;
    let m = f.metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 || crate::nuage_steam::en_ligne_seulement(&m) {
            return Err(std::io::Error::other("point de réparation"));
        }
    }
    if !m.is_file() {
        return Err(std::io::Error::other("pas un fichier"));
    }
    Ok(f)
}

/// Le md5 d'un fichier, lu par morceaux de 1 Mo ; `avance(n)` après chaque morceau (une archive de 2 Go fait bouger la
/// barre). `arret` levé : `ErrorKind::Interrupted` au morceau suivant.
fn md5_avec_avance(f: &Path, arret: &AtomicBool, avance: &mut dyn FnMut(u64)) -> std::io::Result<String> {
    use md5::{Digest, Md5};
    use std::io::Read;
    let mut h = Md5::new();
    let mut r = ouvrir_sans_suivre(f)?;
    let mut t = vec![0u8; 1024 * 1024];
    loop {
        if arret.load(Ordering::SeqCst) {
            return Err(std::io::Error::from(std::io::ErrorKind::Interrupted));
        }
        let n = r.read(&mut t)?;
        if n == 0 {
            break;
        }
        h.update(&t[..n]);
        avance(n as u64);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn vue_de(a: &ArchiveLocale) -> ArchiveVue {
    ArchiveVue {
        nom: a.nom.clone(),
        nom_lisible: nom_lisible(&a.nom),
        taille: a.taille,
        modifie: a.modifie,
        md5: None,
        etat: EtatArchive::PasVerifie,
        mod_id: None,
        file_id: None,
        nom_fichier: None,
        nom_mod: None,
        version: None,
        version_mod: None,
        categorie: None,
        adulte: false,
        candidats: 0,
    }
}

/// Lit le md5 de chaque archive (celui déjà gardé pour la même archive est repris : rien n'est relu ; une archive
/// seulement sur OneDrive n'est jamais lue). Progression : étape `lecture`, en octets. Une archive illisible est notée
/// telle, sans arrêter les autres. `arret` levé : la lecture s'arrête au morceau suivant ; les md5 déjà calculés sont
/// rendus, les autres archives restent « pas vérifiées ». Rend aussi `true` si elle a été arrêtée.
pub fn lire_md5(archives: &[ArchiveLocale], ancien: Option<&Reconnaissance>, arret: &AtomicBool, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> (Vec<ArchiveVue>, bool) {
    let total = octets_a_lire(archives, ancien);
    let mut faits = 0u64;
    let mut arretee = false;
    progres("lecture", 0, total);
    let mut l = Vec::with_capacity(archives.len());
    for a in archives {
        let mut v = vue_de(a);
        if let Some(x) = deja_lue(a, ancien) {
            v.md5 = x.md5.clone();
        } else if a.en_ligne {
            v.etat = EtatArchive::EnLigne;
        } else if !arretee {
            let depart = faits;
            let mut avance = |n: u64| {
                faits = (faits + n).min(total);
                progres("lecture", faits, total);
            };
            match md5_avec_avance(&a.chemin, arret, &mut avance) {
                Ok(m) => v.md5 = Some(m),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => arretee = true,
                Err(_) => v.etat = EtatArchive::Illisible,
            }
            if !arretee {
                // Ce qui n'a pas été lu (archive illisible, ou qui a changé de taille) compte quand même comme fait.
                faits = (depart + a.taille).min(total);
                progres("lecture", faits, total);
            }
        }
        l.push(v);
    }
    (l, arretee)
}

// ---------------------------------------------------------------------------------------------------------------
// Nexus (par Firehouse).
// ---------------------------------------------------------------------------------------------------------------

/// Ce que dit la liste des fichiers de Nexus qui ont le md5 d'une archive.
#[derive(Debug, Clone, PartialEq)]
pub enum Choix {
    Aucun,
    Un(ResultatMd5),
    /// Plusieurs mods différents : leur nombre.
    Plusieurs(usize),
}

/// Départage les fichiers de Nexus qui ont le md5 d'une archive : ceux de la MÊME taille d'abord (contrat : « plusieurs
/// résultats : départager par la taille ») ; s'il reste un seul mod, c'est lui — le fichier qui porte le nom de
/// l'archive s'il y en a un, sinon le plus ancien ; plusieurs mods : on ne choisit pas.
pub fn departager(candidats: &[ResultatMd5], taille: u64, nom_archive: &str) -> Choix {
    if candidats.is_empty() {
        return Choix::Aucun;
    }
    let memes: Vec<&ResultatMd5> = candidats.iter().filter(|r| r.taille_octets == Some(taille)).collect();
    let liste: Vec<&ResultatMd5> = if memes.is_empty() { candidats.iter().collect() } else { memes };
    let mods: BTreeSet<u64> = liste.iter().map(|r| r.mod_id).collect();
    if mods.len() != 1 {
        return Choix::Plusieurs(mods.len());
    }
    if let Some(r) = liste.iter().find(|r| !r.nom_fichier.is_empty() && r.nom_fichier.eq_ignore_ascii_case(nom_archive)) {
        return Choix::Un((*r).clone());
    }
    let mut l = liste;
    l.sort_by_key(|r| r.file_id);
    Choix::Un(l[0].clone())
}

/// Reprend ce que la reconnaissance gardée disait d'une archive pas redemandée cette fois (Firehouse ou Nexus n'a pas
/// répondu) : l'écran ne perd jamais ce qu'il savait.
fn reprendre_ancien(v: &mut ArchiveVue, ancien: Option<&Reconnaissance>) {
    let Some(a) = ancien.and_then(|r| r.archives.iter().find(|x| x.nom == v.nom && x.taille == v.taille && x.md5 == v.md5 && x.md5.is_some())) else { return };
    if !matches!(a.etat, EtatArchive::PasVerifie | EtatArchive::Illisible | EtatArchive::EnLigne) {
        let (nom, nom_lisible, md5) = (v.nom.clone(), v.nom_lisible.clone(), v.md5.clone());
        *v = a.clone();
        v.nom = nom;
        v.nom_lisible = nom_lisible;
        v.md5 = md5;
    }
}

/// Le quota de questions qui reste au relais (`/nexus/etat`) : le plus petit de l'heure et du jour, et l'heure de
/// reprise à dire.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuotaRestant {
    pub questions: Option<u64>,
    pub reprise: Option<String>,
}

/// Demande à Nexus (par Firehouse) ce que sont les archives : md5 par lots de `lot`, départage, puis la fiche de chaque
/// mod reconnu (nom, dernière version ; reprise de la reconnaissance gardée quand c'est le même mod). La liste des
/// fichiers n'est PAS demandée (quota : M2c). Si le quota restant ne suffit pas pour les fiches, rien n'est demandé et
/// c'est dit. Une erreur arrête les questions (jamais rejouées ici) : ce qui est su est gardé, et le motif est rendu.
/// Progression : étape `reconnaissance`, en mods.
pub async fn identifier(
    relais: &Relais<'_>,
    domaine: &str,
    mut archives: Vec<ArchiveVue>,
    ancien: Option<&Reconnaissance>,
    lot: usize,
    quota: &QuotaRestant,
    arret: &AtomicBool,
    progres: &(dyn Fn(&'static str, u64, u64) + Sync),
) -> (Vec<ArchiveVue>, Option<String>) {
    let mut incomplet: Option<String> = None;
    let lot = lot.clamp(1, LOT_MD5);
    let mut liste: Vec<String> = archives.iter().filter_map(|a| a.md5.clone()).collect();
    liste.sort();
    liste.dedup();
    let lots = liste.len().div_ceil(lot) as u64;
    let manque = |besoin: u64| -> Option<String> {
        let reste = quota.questions.filter(|r| *r < besoin)?;
        let quand = quota.reprise.as_deref().map(|h| format!(" Réessaie {h}.")).unwrap_or_default();
        Some(format!("Le quota de questions de Nexus Mods ne suffit pas pour l'instant ({besoin} questions nécessaires, {reste} restantes) : rien de plus n'a été demandé.{quand}"))
    };
    // Les lots de md5 consomment aussi le quota : vérifié AVANT eux.
    if let Some(m) = manque(lots) {
        for a in archives.iter_mut().filter(|a| a.md5.is_some()) {
            reprendre_ancien(a, ancien);
        }
        return (archives, Some(m));
    }
    let mut reponses: HashMap<String, Vec<ResultatMd5>> = HashMap::new();
    for morceau in liste.chunks(lot) {
        if arret.load(Ordering::SeqCst) {
            incomplet = Some(ARRETEE_NEXUS.into());
            break;
        }
        if let Err(e) = relais.md5_dans(domaine, morceau, lot, &mut reponses).await {
            incomplet = Some(e.to_string());
            break;
        }
    }
    for a in archives.iter_mut().filter(|a| a.md5.is_some()) {
        let Some(c) = a.md5.as_ref().and_then(|m| reponses.get(m)) else {
            reprendre_ancien(a, ancien);
            continue;
        };
        match departager(c, a.taille, &a.nom) {
            Choix::Aucun => a.etat = EtatArchive::NonReconnu,
            Choix::Plusieurs(n) => {
                a.etat = EtatArchive::Ambigu;
                a.candidats = n;
            }
            Choix::Un(r) => {
                a.etat = EtatArchive::Reconnu;
                a.mod_id = Some(r.mod_id);
                a.file_id = Some(r.file_id);
                a.nom_fichier = Some(r.nom_fichier.clone()).filter(|n| !n.is_empty());
            }
        }
    }
    // La fiche de chaque mod reconnu (une fois par mod), reprise de la reconnaissance gardée quand elle la connaît.
    let gardes: HashMap<u64, ArchiveVue> = ancien
        .map(|r| r.archives.iter().filter(|x| x.nom_mod.is_some()).filter_map(|x| x.mod_id.map(|m| (m, x.clone()))).collect())
        .unwrap_or_default();
    for a in archives.iter_mut().filter(|a| a.etat == EtatArchive::Reconnu && a.nom_mod.is_none()) {
        if let Some(x) = a.mod_id.and_then(|m| gardes.get(&m)) {
            a.nom_mod = x.nom_mod.clone();
            a.version_mod = x.version_mod.clone();
            a.adulte = x.adulte;
        }
    }
    let mods: BTreeSet<u64> = archives.iter().filter(|a| a.etat == EtatArchive::Reconnu && a.nom_mod.is_none()).filter_map(|a| a.mod_id).collect();
    let total = mods.len() as u64;
    if incomplet.is_none() && total > 0 {
        // Le quota relu avant les lots : les lots déjà posés comptent.
        if let Some(m) = manque(lots + total) {
            return (archives, Some(m));
        }
    }
    progres("reconnaissance", 0, total);
    for (i, mod_id) in mods.into_iter().enumerate() {
        if incomplet.is_some() {
            break;
        }
        if arret.load(Ordering::SeqCst) {
            incomplet = Some(ARRETEE_NEXUS.into());
            break;
        }
        match relais.mod_nexus(domaine, mod_id).await {
            // Inconnu ou caché à ce profil : « non reconnu », rien d'autre.
            Ok(None) => {
                for a in archives.iter_mut().filter(|a| a.mod_id == Some(mod_id)) {
                    a.etat = EtatArchive::NonReconnu;
                    a.mod_id = None;
                    a.file_id = None;
                    a.nom_fichier = None;
                }
            }
            Ok(Some(m)) => {
                let nom = Some(m.nom.trim().to_string()).filter(|n| !n.is_empty());
                for a in archives.iter_mut().filter(|a| a.mod_id == Some(mod_id)) {
                    a.nom_mod = nom.clone();
                    a.version_mod = m.version.clone();
                    a.adulte = m.adulte;
                }
            }
            Err(e) => incomplet = Some(e.to_string()),
        }
        progres("reconnaissance", i as u64 + 1, total);
    }
    (archives, incomplet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus_relais::exemples::*;
    use crate::nexus_relais::Garde;
    use httpmock::prelude::*;
    use serde_json::json;
    use std::sync::Mutex;

    fn rien(_: &'static str, _: u64, _: u64) {}
    fn sans_arret() -> AtomicBool {
        AtomicBool::new(false)
    }

    fn vue(nom: &str, taille: u64, md5: &str) -> ArchiveVue {
        ArchiveVue { md5: Some(md5.into()), modifie: 1, ..vue_de(&ArchiveLocale { nom: nom.into(), taille, modifie: 1, en_ligne: false, chemin: PathBuf::new() }) }
    }

    #[test]
    fn les_noms_d_archives_deviennent_lisibles() {
        assert_eq!(nom_lisible("(4k) Immersive Bullet Holes-15309-4k-1718586866.rar"), "(4k) Immersive Bullet Holes");
        assert_eq!(nom_lisible("00 Immersive Flash-8233-2-0-1705155439.zip"), "00 Immersive Flash");
        assert_eq!(nom_lisible("A Better ADVENT Full Release 1.07-345-FR1-07.rar"), "A Better ADVENT Full Release 1.07");
        assert_eq!(nom_lisible("Sans numero.7z"), "Sans numero");
        assert_eq!(questions_max(287), 288);
        assert_eq!(questions_max(1001), 1004);
    }

    #[test]
    fn le_depart_se_fait_par_la_taille_puis_le_nom() {
        let r = |m: u64, f: u64, t: Option<u64>| ResultatMd5 { mod_id: m, file_id: f, nom_fichier: String::new(), taille_octets: t };
        assert_eq!(departager(&[], 5, "a.zip"), Choix::Aucun);
        assert_eq!(departager(&[r(107, 168615, Some(TAILLE_CET))], TAILLE_CET, "a.zip"), Choix::Un(r(107, 168615, Some(TAILLE_CET))));
        // Deux mods, un seul de la bonne taille : lui.
        assert_eq!(departager(&[r(1, 10, Some(9)), r(107, 168615, Some(TAILLE_CET))], TAILLE_CET, "a.zip"), Choix::Un(r(107, 168615, Some(TAILLE_CET))));
        // Le même mod deux fois (fichier redéposé) : celui qui porte le nom de l'archive, sinon le plus ancien.
        assert_eq!(departager(&[r(7, 30, Some(5)), r(7, 20, Some(5))], 5, "a.zip"), Choix::Un(r(7, 20, Some(5))));
        let nomme = ResultatMd5 { nom_fichier: "Mon Mod-7-2.zip".into(), ..r(7, 30, Some(5)) };
        assert_eq!(departager(&[nomme.clone(), r(7, 20, Some(5))], 5, "mon mod-7-2.ZIP"), Choix::Un(nomme));
        // Deux mods de la même taille : on ne choisit pas.
        assert_eq!(departager(&[r(1, 10, Some(5)), r(2, 20, Some(5))], 5, "a.zip"), Choix::Plusieurs(2));
        // Aucune taille qui colle : tous comptent.
        assert_eq!(departager(&[r(1, 10, None), r(2, 20, Some(4))], 5, "a.zip"), Choix::Plusieurs(2));
    }

    #[test]
    fn le_dossier_est_liste_sans_rien_suivre_ni_ecrire() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("Telechargements");
        let jeu = racine.join("Cyberpunk2077");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::create_dir_all(racine.join("xcom2-wotc")).unwrap();
        std::fs::write(racine.join("xcom2-wotc").join("x.rar"), b"x").unwrap();
        std::fs::write(jeu.join("b.ZIP"), b"bb").unwrap();
        std::fs::write(jeu.join("a.rar"), b"a").unwrap();
        std::fs::write(jeu.join("c.7z"), b"ccc").unwrap();
        std::fs::write(jeu.join("notes.txt"), b"x").unwrap();
        std::fs::create_dir(jeu.join("dossier.zip")).unwrap();
        assert_eq!(sous_dossier(&racine, "cyberpunk2077").unwrap().as_deref(), Some(jeu.as_path()));
        assert_eq!(sous_dossier(&racine, "xcom2").unwrap(), None);
        // Un nom choisi par la personne, jamais un chemin.
        assert!(sous_dossier(&racine, "xcom2-wotc").unwrap().is_some());
        assert_eq!(sous_dossier(&racine, "..").unwrap(), None);
        assert_eq!(sous_dossier(&racine, "Cyberpunk2077/..").unwrap(), None);
        assert_eq!(sous_dossiers(&racine).unwrap(), vec![("Cyberpunk2077".to_string(), 3), ("xcom2-wotc".to_string(), 1)]);
        let l = lister(&jeu).unwrap();
        assert_eq!(l.iter().map(|a| (a.nom.as_str(), a.taille, a.en_ligne)).collect::<Vec<_>>(), vec![("a.rar", 1, false), ("b.ZIP", 2, false), ("c.7z", 3, false)]);
        // Racine absente, ou un fichier : un réglage à refaire.
        assert!(matches!(sous_dossier(&d.path().join("absent"), "x"), Err(Erreur::Reglage(_))));
        assert!(matches!(verifier_racine(&jeu.join("a.rar")), Err(Erreur::Reglage(_))));
        // Rien n'a été écrit : le dossier contient toujours la même chose.
        assert_eq!(std::fs::read_dir(&jeu).unwrap().count(), 5);
    }

    /// Une VRAIE jonction (`mklink /J`, sans droits administrateur) : jamais suivie, ni comme racine, ni comme
    /// sous-dossier ; un lien symbolique de fichier (si Windows permet d'en créer un ici) n'est jamais lu.
    #[cfg(windows)]
    #[test]
    fn une_jonction_n_est_jamais_suivie() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("Racine");
        let vrai = d.path().join("Vrai");
        std::fs::create_dir_all(&racine).unwrap();
        std::fs::create_dir_all(&vrai).unwrap();
        std::fs::write(vrai.join("a.zip"), b"a").unwrap();
        let jonction = racine.join("xcom2");
        let ok = crate::lancement::outil_sans_fenetre("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&jonction)
            .arg(&vrai)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        assert!(ok, "la jonction de test n'a pas pu être créée");
        assert!(crate::garde::est_un_lien(&jonction));
        assert!(matches!(sous_dossier(&racine, "xcom2"), Err(Erreur::Refus(_))));
        assert!(matches!(verifier_racine(&jonction), Err(Erreur::Refus(_))));
        assert!(sous_dossiers(&racine).unwrap().is_empty());
        let f = vrai.join("lien.zip");
        if std::os::windows::fs::symlink_file(vrai.join("a.zip"), &f).is_ok() {
            assert_eq!(lister(&vrai).unwrap().len(), 1);
            // Même ouvert directement : refusé (point de réparation).
            assert!(ouvrir_sans_suivre(&f).is_err());
            let _ = std::fs::remove_file(&f);
        }
        // La jonction retirée (elle seule : `remove_dir` ne touche pas la cible).
        std::fs::remove_dir(&jonction).unwrap();
        assert!(vrai.join("a.zip").is_file());
    }

    /// Le md5 lu sur le disque (« abc » = 900150983cd24fb0d6963f7d28e17f72) ; un md5 déjà gardé pour la même archive
    /// n'est pas relu ; la progression compte des octets ; un fichier creux de 64 Mo (64 morceaux de lecture) se lit par
    /// morceaux, la barre avançant à chacun.
    #[test]
    fn les_md5_sont_lus_une_seule_fois() {
        const GROS: u64 = 64 * 1024 * 1024;
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("abc.zip"), b"abc").unwrap();
        let gros = std::fs::File::create(d.path().join("gros.7z")).unwrap();
        gros.set_len(GROS).unwrap();
        drop(gros);
        let l = lister(d.path()).unwrap();
        assert_eq!(octets_a_lire(&l, None), 3 + GROS);
        let vus = std::sync::Mutex::new(Vec::new());
        let p = |e: &'static str, f: u64, t: u64| vus.lock().unwrap().push((e, f, t));
        let (v, arretee) = lire_md5(&l[..1], None, &sans_arret(), &p);
        assert!(!arretee);
        assert_eq!(v[0].md5.as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        assert_eq!(vus.lock().unwrap().last(), Some(&("lecture", 3, 3)));
        let ancien = Reconnaissance { archives: v.clone(), ..Default::default() };
        assert_eq!(octets_a_lire(&l[..1], Some(&ancien)), 0);
        // Un md5 gardé est repris tel quel (preuve : un faux md5 gardé n'est pas recalculé).
        let mut faux = ancien.clone();
        faux.archives[0].md5 = Some(MD5_CET.into());
        assert_eq!(lire_md5(&l[..1], Some(&faux), &sans_arret(), &rien).0[0].md5.as_deref(), Some(MD5_CET));
        // L'archive a changé de taille : relue.
        let mut change = faux.clone();
        change.archives[0].taille = 4;
        assert_eq!(lire_md5(&l[..1], Some(&change), &sans_arret(), &rien).0[0].md5.as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        // Le gros fichier creux : lu par morceaux, la progression avance à chacun.
        vus.lock().unwrap().clear();
        let (g, _) = lire_md5(&l[1..], None, &sans_arret(), &p);
        assert_eq!(g[0].md5.as_ref().map(|m| m.len()), Some(32));
        assert_eq!(g[0].etat, EtatArchive::PasVerifie);
        assert!(vus.lock().unwrap().len() >= 64);
        assert_eq!(vus.lock().unwrap().last(), Some(&("lecture", GROS, GROS)));
    }

    /// « ⏹ Arrêter » : la lecture s'arrête au morceau suivant ; ce qui était calculé est gardé, le reste n'est pas lu.
    #[test]
    fn la_lecture_s_arrete_au_morceau_suivant() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.zip"), b"abc").unwrap();
        let gros = std::fs::File::create(d.path().join("b.7z")).unwrap();
        gros.set_len(8 * 1024 * 1024).unwrap();
        drop(gros);
        std::fs::write(d.path().join("c.zip"), b"abc").unwrap();
        let l = lister(d.path()).unwrap();
        let arret = AtomicBool::new(false);
        let morceaux = std::sync::atomic::AtomicUsize::new(0);
        // Arrêt demandé pendant le gros fichier (après son 2e morceau).
        let p = |_: &'static str, f: u64, _: u64| {
            if f > 3 && morceaux.fetch_add(1, Ordering::SeqCst) == 1 {
                arret.store(true, Ordering::SeqCst);
            }
        };
        let (v, arretee) = lire_md5(&l, None, &arret, &p);
        assert!(arretee);
        assert_eq!(v[0].md5.as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        assert_eq!((v[1].md5.clone(), v[1].etat), (None, EtatArchive::PasVerifie));
        assert_eq!((v[2].md5.clone(), v[2].etat), (None, EtatArchive::PasVerifie));
    }

    /// Une archive seulement sur OneDrive : jamais lue (sa lecture la téléchargerait), hors des octets annoncés ; son md5
    /// déjà connu sert encore.
    #[test]
    fn une_archive_seulement_sur_onedrive_n_est_jamais_lue() {
        let locale = |nom: &str, en_ligne: bool| ArchiveLocale { nom: nom.into(), taille: 10, modifie: 1, en_ligne, chemin: PathBuf::from("Z:/n-existe-pas").join(nom) };
        let l = vec![locale("nuage.zip", true), locale("connu.zip", true)];
        let ancien = Reconnaissance { archives: vec![vue("connu.zip", 10, MD5_CET)], ..Default::default() };
        assert_eq!(octets_a_lire(&l, Some(&ancien)), 0);
        assert_eq!(en_ligne_non_lues(&l, Some(&ancien)), 1);
        let (v, _) = lire_md5(&l, Some(&ancien), &sans_arret(), &rien);
        assert_eq!((v[0].etat, v[0].md5.clone()), (EtatArchive::EnLigne, None));
        assert_eq!((v[1].etat, v[1].md5.as_deref()), (EtatArchive::PasVerifie, Some(MD5_CET)));
        // Sous Windows, l'attribut « seulement en ligne » se lit sur le fichier lui-même (nuage_steam).
        #[cfg(windows)]
        {
            let d = tempfile::tempdir().unwrap();
            std::fs::write(d.path().join("a.zip"), b"a").unwrap();
            assert!(!lister(d.path()).unwrap()[0].en_ligne);
        }
    }

    fn serveur_cyberpunk(s: &MockServer) {
        s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5");
            t.status(200).json_body(json!({"resultats": {
                MD5_CET: [{"mod_id": 107, "file_id": 168615, "nom_fichier": "CET 1.38.1 - Game version 2.5.zip", "taille_octets": TAILLE_CET}],
                "00000000000000000000000000000001": [],
                "00000000000000000000000000000002": [{"mod_id": 1, "file_id": 10, "taille_octets": 5}, {"mod_id": 2, "file_id": 20, "taille_octets": 5}],
                "00000000000000000000000000000003": [{"mod_id": 666, "file_id": 66, "taille_octets": 7}]
            }}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107");
            t.status(200).json_body(mod_cet());
        });
        // Caché à ce profil depuis le md5 (mod devenu adulte, par exemple) : 404 = non reconnu, rien d'autre.
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/666");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
    }

    #[tokio::test]
    async fn les_archives_sont_reconnues_par_firehouse_sans_demander_les_fichiers() {
        let s = MockServer::start();
        serveur_cyberpunk(&s);
        let fichiers = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichiers");
            t.status(200).json_body(fichiers_cet());
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let archives = vec![
            vue("Cyber Engine Tweaks-107-1-38-1-1761213600.zip", TAILLE_CET, MD5_CET),
            vue("Inconnu-1-1.zip", 9, "00000000000000000000000000000001"),
            vue("Double-2-1.zip", 5, "00000000000000000000000000000002"),
            vue("Cache-666-1.rar", 7, "00000000000000000000000000000003"),
        ];
        let (l, incomplet) = identifier(&r, "cyberpunk2077", archives, None, LOT_MD5, &QuotaRestant::default(), &sans_arret(), &rien).await;
        assert_eq!(incomplet, None);
        assert_eq!(l[0].etat, EtatArchive::Reconnu);
        assert_eq!((l[0].mod_id, l[0].file_id, l[0].nom_fichier.as_deref()), (Some(107), Some(168615), Some("CET 1.38.1 - Game version 2.5.zip")));
        assert_eq!((l[0].nom_mod.as_deref(), l[0].version_mod.as_deref()), (Some("Cyber Engine Tweaks"), Some("1.38.1")));
        assert_eq!(l[1].etat, EtatArchive::NonReconnu);
        assert_eq!((l[2].etat, l[2].candidats), (EtatArchive::Ambigu, 2));
        assert_eq!((l[3].etat, l[3].mod_id, l[3].nom_mod.clone()), (EtatArchive::NonReconnu, None, None));
        // M2b ne demande pas la liste des fichiers (quota : M2c).
        fichiers.assert_hits(0);
    }

    /// Le quota restant (d'après `/nexus/etat`) ne suffit pas pour les fiches : aucune n'est demandée, c'est dit.
    #[tokio::test]
    async fn sans_assez_de_quota_les_fiches_ne_sont_pas_demandees() {
        let s = MockServer::start();
        serveur_cyberpunk(&s);
        let fiche = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198");
            t.status(200).json_body(json!({"mod_id": 4198, "nom": "ArchiveXL"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let a = vec![vue("CET.zip", TAILLE_CET, MD5_CET), vue("Cache.rar", 7, "00000000000000000000000000000003")];
        let q = QuotaRestant { questions: Some(1), reprise: Some("vers 17:00".into()) };
        let (l, inc) = identifier(&r, "cyberpunk2077", a, None, LOT_MD5, &q, &sans_arret(), &rien).await;
        assert!(inc.as_deref().is_some_and(|m| m.contains("3 questions nécessaires, 1 restantes") && m.contains("vers 17:00")), "{inc:?}");
        assert_eq!((l[0].etat, l[0].mod_id, l[0].nom_mod.clone()), (EtatArchive::Reconnu, Some(107), None));
        fiche.assert_hits(0);
    }

    /// Le quota ne suffit même pas pour les lots de md5 : rien n'est demandé (les lots consomment aussi le quota).
    #[tokio::test]
    async fn sans_quota_pour_les_lots_rien_n_est_demande() {
        let s = MockServer::start();
        let md5 = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5");
            t.status(200).json_body(json!({"resultats": {}}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let a = vec![vue("CET.zip", TAILLE_CET, MD5_CET)];
        let (l, inc) = identifier(&r, "cyberpunk2077", a, None, LOT_MD5, &QuotaRestant { questions: Some(0), reprise: None }, &sans_arret(), &rien).await;
        assert!(inc.as_deref().is_some_and(|m| m.contains("1 questions nécessaires, 0 restantes")), "{inc:?}");
        assert_eq!(l[0].etat, EtatArchive::PasVerifie);
        md5.assert_hits(0);
    }

    /// « ⏹ Arrêter » pendant les questions à Nexus : entre deux lots, et entre deux fiches ; ce qui est su reste.
    #[tokio::test]
    async fn l_arret_vaut_aussi_pendant_les_questions_a_nexus() {
        let s = MockServer::start();
        serveur_cyberpunk(&s);
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        // Arrêt déjà demandé : aucun lot ne part.
        let arret = AtomicBool::new(true);
        let (l, inc) = identifier(&r, "cyberpunk2077", vec![vue("CET.zip", TAILLE_CET, MD5_CET)], None, LOT_MD5, &QuotaRestant::default(), &arret, &rien).await;
        assert_eq!(inc.as_deref(), Some(ARRETEE_NEXUS));
        assert_eq!(l[0].etat, EtatArchive::PasVerifie);
        // Arrêt demandé après les lots (au début des fiches) : les md5 sont reconnus, aucune fiche demandée.
        let arret = AtomicBool::new(false);
        let p = |e: &'static str, _: u64, _: u64| {
            if e == "reconnaissance" {
                arret.store(true, Ordering::SeqCst);
            }
        };
        let a = vec![vue("CET.zip", TAILLE_CET, MD5_CET), vue("Inconnu.zip", 9, "00000000000000000000000000000001")];
        let (l, inc) = identifier(&r, "cyberpunk2077", a, None, LOT_MD5, &QuotaRestant::default(), &arret, &p).await;
        assert_eq!(inc.as_deref(), Some(ARRETEE_NEXUS));
        assert_eq!((l[0].etat, l[0].mod_id, l[0].nom_mod.clone()), (EtatArchive::Reconnu, Some(107), None));
        assert_eq!(l[1].etat, EtatArchive::NonReconnu);
    }

    /// Un autre jeu (XCOM 2) : rien n'est propre à Cyberpunk. Et la fiche d'un mod déjà gardée n'est pas redemandée.
    #[tokio::test]
    async fn un_autre_jeu_et_la_fiche_gardee_n_est_pas_redemandee() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/xcom2/md5");
            t.status(200).json_body(json!({"resultats": {MD5_XCOM: [{"mod_id": 345, "file_id": 9001, "taille_octets": TAILLE_XCOM}]}}));
        });
        let fiche = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/mod/345");
            t.status(200).json_body(mod_xcom());
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let a = vec![vue("A Better ADVENT Full Release 1.07-345-FR1-07.rar", TAILLE_XCOM, MD5_XCOM)];
        let (l, inc) = identifier(&r, "xcom2", a.clone(), None, LOT_MD5, &QuotaRestant::default(), &sans_arret(), &rien).await;
        assert_eq!(inc, None);
        assert_eq!((l[0].nom_mod.as_deref(), l[0].version_mod.as_deref()), (Some("A Better ADVENT"), Some("1.07")));
        let ancien = Reconnaissance { domaine: "xcom2".into(), archives: l, ..Default::default() };
        let (l2, _) = identifier(&r, "xcom2", a, Some(&ancien), LOT_MD5, &QuotaRestant { questions: Some(0), reprise: None }, &sans_arret(), &rien).await;
        assert_eq!(l2[0].nom_mod.as_deref(), Some("A Better ADVENT"));
        fiche.assert_hits(1);
    }

    /// Le quota atteint pendant les fiches : les questions s'arrêtent (jamais rejouées), ce qui est su reste, et le
    /// motif (avec l'heure de reprise) est rendu. Firehouse injoignable dès le md5 : rien de perdu de ce qui était gardé.
    #[tokio::test]
    async fn une_erreur_arrete_les_questions_sans_rien_perdre() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/md5");
            t.status(200).json_body(json!({"resultats": {
                MD5_CET: [{"mod_id": 107, "file_id": 168615, "taille_octets": TAILLE_CET}],
                "00000000000000000000000000000004": [{"mod_id": 4198, "file_id": 1, "taille_octets": 3}]
            }}));
        });
        let quota = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107");
            t.status(429).header("Retry-After", "600").json_body(json!({"ok": false, "code": "nexus_quota", "reprise_heure": "2026-11-25T16:10:00+01:00"}));
        });
        let autre = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198");
            t.status(200).json_body(json!({"mod_id": 4198, "nom": "ArchiveXL"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let a = vec![vue("CET.zip", TAILLE_CET, MD5_CET), vue("ArchiveXL.zip", 3, "00000000000000000000000000000004")];
        let (l, inc) = identifier(&r, "cyberpunk2077", a.clone(), None, LOT_MD5, &QuotaRestant::default(), &sans_arret(), &rien).await;
        assert!(inc.as_deref().is_some_and(|m| m.contains("vers 16:10")), "{inc:?}");
        assert_eq!((l[0].etat, l[0].mod_id, l[0].nom_mod.clone()), (EtatArchive::Reconnu, Some(107), None));
        quota.assert_hits(1);
        autre.assert_hits(0);
        // Firehouse injoignable : ce que la reconnaissance gardée savait reste.
        let ancien = Reconnaissance { archives: vec![ArchiveVue { etat: EtatArchive::Reconnu, mod_id: Some(107), nom_mod: Some("Cyber Engine Tweaks".into()), ..a[0].clone() }], ..Default::default() };
        let loin = crate::firehouse::Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let g2 = Mutex::new(Garde::default());
        let (l, inc) = identifier(&Relais::avec(&loin, &g2, || 1_795_618_800), "cyberpunk2077", a, Some(&ancien), LOT_MD5, &QuotaRestant::default(), &sans_arret(), &rien).await;
        assert!(inc.is_some());
        assert_eq!((l[0].etat, l[0].nom_mod.as_deref()), (EtatArchive::Reconnu, Some("Cyber Engine Tweaks")));
        assert_eq!(l[1].etat, EtatArchive::PasVerifie);
    }

    #[test]
    fn le_cache_est_dans_le_dossier_du_profil() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(fichier_cache(d.path(), 42), d.path().join("mods-anciens").join("42.json"));
        assert_eq!(lire_cache(d.path(), 42), None);
        let r = Reconnaissance { domaine: "xcom2".into(), sous_dossier: Some("xcom2-wotc".into()), lu_le: "1".into(), archives: vec![vue("a.zip", 1, MD5_XCOM)], incomplet: None, nom_jeu: None };
        std::fs::create_dir_all(d.path().join("mods-anciens")).unwrap();
        std::fs::write(fichier_cache(d.path(), 42), serde_json::to_vec(&r).unwrap()).unwrap();
        assert_eq!(lire_cache(d.path(), 42), Some(r));
    }
}
