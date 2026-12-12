//! Les annexes-FICHIERS d'un jeu (manuel, solution…) lues DANS Frogtend, jamais par un programme de Windows (✅ Seb
//! 12/12 : « il faut pouvoir ouvrir les pdf depuis Frogtend et, dans des cas comme celui-ci ou deux manuels dispo,
//! laisser choisir »). Cas réel : « 0 - Manuel de Dune.7z » (deux PDF et un Lisez-Moi en UTF-16).
//!
//! - Un PDF seul est UN document ; un .txt / .md seul aussi.
//! - Une archive (.zip, .7z) est décompressée UNE fois, à côté d'elle (`decompression::extraire_dans` : chemins sûrs,
//!   place libre, dossier provisoire puis renommé, jamais par-dessus) ; déjà là et complète, rien n'est réécrit.
//!   L'archive est GARDÉE. Plafond propre aux annexes : 1 Go décompressé.
//! - Ne sont montrés que les PDF et les textes ; une archive qui n'en contient aucun n'est pas décompressée.
//! - Le chemin d'un document ne vient JAMAIS de l'adresse demandée : seulement de la liste tirée de l'archive.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;

use crate::erreurs::{Erreur, Resultat};
use crate::noyau::Noyau;
use crate::source::Image;

/// Une annexe en archive ne se décompresse pas au-delà (un manuel fait quelques Mo, une solution quelques dizaines).
pub const PLAFOND_ARCHIVE: u64 = 1 << 30;

/// Un texte n'est montré que jusque-là (au-delà, la suite est annoncée, pas montrée).
pub const TEXTE_MAX: usize = 1 << 20;

/// Une annexe en archive n'a pas plus de fichiers (un manuel en a quelques-uns ; au-delà, ce n'est pas un document).
pub const FICHIERS_MAX: usize = 10_000;

/// Un document lisible d'une annexe.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocumentAnnexe {
    /// Son numéro dans la liste (classée par nom) : c'est lui que l'interface redemande, jamais un chemin.
    pub n: u32,
    /// Son chemin dans l'archive (ou son nom, pour un document seul).
    pub nom: String,
    /// Son nom sans dossier ni extension (« Dune (Manuel CD-ROM) »).
    pub titre: String,
    /// `pdf` ou `texte`.
    pub sorte: &'static str,
    pub taille: u64,
    /// Le nombre de pages d'un PDF (s'il se lit).
    pub pages: Option<u32>,
    /// Où il est sur le PC : jamais envoyé à l'interface.
    #[serde(skip)]
    pub chemin: PathBuf,
}

/// Le texte d'un document, prêt à lire.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TexteAnnexe {
    pub titre: String,
    pub texte: String,
}

/// La sorte d'un document d'après son nom : `pdf`, `texte`, ou rien (pas montré).
fn sorte_de(nom: &str) -> Option<&'static str> {
    match Path::new(nom).extension()?.to_string_lossy().to_lowercase().as_str() {
        "pdf" => Some("pdf"),
        "txt" | "md" => Some("texte"),
        _ => None,
    }
}

/// Ce qu'est le fichier d'une annexe.
enum Forme {
    /// Une archive : le dossier où elle se décompresse, et tous ses fichiers (chemin sûr, taille).
    Archive { dossier: PathBuf, fichiers: Vec<(String, u64)> },
    /// Un document seul : son dossier et lui.
    Seul { dossier: PathBuf, fichiers: Vec<(String, u64)> },
    /// Rien que Frogtend sache montrer.
    Autre,
}

fn forme(fichier: &Path) -> Resultat<Forme> {
    if !fichier.is_file() {
        return Err(Erreur::Introuvable("Ce document n'est pas sur le PC.".into()));
    }
    if crate::decompression::est_une_archive(fichier) {
        let fichiers = crate::decompression::fichiers_de(fichier)?;
        if fichiers.len() > FICHIERS_MAX {
            return Err(Erreur::Prevenir(format!(
                "Ce document contient bien trop de fichiers ({}, {FICHIERS_MAX} au plus) : Frogtend ne le décompresse pas. Rien n'a été écrit.",
                fichiers.len()
            )));
        }
        return Ok(Forme::Archive { dossier: crate::decompression::dossier_a_cote(fichier), fichiers });
    }
    let nom = fichier.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if sorte_de(&nom).is_none() {
        return Ok(Forme::Autre);
    }
    let taille = std::fs::metadata(fichier)?.len();
    Ok(Forme::Seul { dossier: fichier.parent().map(Path::to_path_buf).unwrap_or_default(), fichiers: vec![(nom, taille)] })
}

/// Les documents lisibles parmi ces fichiers, classés par nom et numérotés (sans leurs pages).
fn liste(dossier: &Path, fichiers: &[(String, u64)]) -> Vec<DocumentAnnexe> {
    let mut l: Vec<&(String, u64)> = fichiers.iter().filter(|(nom, _)| sorte_de(nom).is_some()).collect();
    l.sort_by_key(|(nom, _)| nom.to_lowercase());
    l.into_iter()
        .enumerate()
        .map(|(n, (nom, taille))| DocumentAnnexe {
            n: n as u32,
            nom: nom.clone(),
            titre: Path::new(nom).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| nom.clone()),
            sorte: sorte_de(nom).unwrap_or("texte"),
            taille: *taille,
            pages: None,
            chemin: dossier.join(nom),
        })
        .collect()
}

/// Les documents d'une annexe SANS rien écrire : `None` si c'est une archive pas encore décompressée (ou plus
/// complète) ; une liste vide si rien n'est lisible.
pub fn documents_presents(fichier: &Path) -> Resultat<Option<Vec<DocumentAnnexe>>> {
    Ok(match forme(fichier)? {
        Forme::Archive { dossier, fichiers } => crate::decompression::tous_presents(&dossier, &fichiers).then(|| liste(&dossier, &fichiers)),
        Forme::Seul { dossier, fichiers } => Some(liste(&dossier, &fichiers)),
        Forme::Autre => Some(vec![]),
    })
}

/// Les documents d'une annexe, son archive décompressée à côté d'elle si besoin (une fois). `libre` : la place libre
/// sur le disque (`None` : inconnue).
pub fn documents(fichier: &Path, libre: Option<u64>) -> Resultat<Vec<DocumentAnnexe>> {
    documents_plafond(fichier, libre, PLAFOND_ARCHIVE)
}

/// Un verrou par annexe (son chemin, en minuscules) : deux ouvertures en même temps (le menu et la fiche, deux appuis)
/// se suivent ; la seconde trouve l'archive décompressée et la lit telle quelle.
fn verrou_de_l_annexe(f: &Path) -> Arc<std::sync::Mutex<()>> {
    type Verrous = std::collections::HashMap<PathBuf, Arc<std::sync::Mutex<()>>>;
    static VERROUS: std::sync::Mutex<Option<Verrous>> = std::sync::Mutex::new(None);
    let mut v = VERROUS.lock().unwrap_or_else(|e| e.into_inner());
    v.get_or_insert_with(Default::default).entry(PathBuf::from(f.to_string_lossy().to_lowercase())).or_default().clone()
}

/// Le dossier ne contient-il QUE ce que l'archive liste (fichiers listés, à n'importe quelle taille, et dossiers) ? Un
/// lien, une jonction ou un fichier en plus (des notes de la personne) : non. Alors seulement il peut être refait.
fn seulement_l_archive(dossier: &Path, fichiers: &[(String, u64)]) -> bool {
    let attendus: std::collections::HashSet<String> = fichiers.iter().map(|(n, _)| n.to_lowercase()).collect();
    fn parcourir(d: &Path, base: &Path, attendus: &std::collections::HashSet<String>) -> bool {
        let Ok(l) = std::fs::read_dir(d) else { return false };
        for e in l {
            let Ok(e) = e else { return false };
            let p = e.path();
            let Ok(m) = std::fs::symlink_metadata(&p) else { return false };
            if m.file_type().is_symlink() || crate::garde::lien_entre(base, &p) {
                return false;
            }
            if m.is_dir() {
                if !parcourir(&p, base, attendus) {
                    return false;
                }
            } else {
                let rel = p.strip_prefix(base).map(|r| r.to_string_lossy().replace('\\', "/").to_lowercase()).unwrap_or_default();
                if !attendus.contains(&rel) {
                    return false;
                }
            }
        }
        true
    }
    parcourir(dossier, dossier, &attendus)
}

fn documents_plafond(fichier: &Path, libre: Option<u64>, plafond: u64) -> Resultat<Vec<DocumentAnnexe>> {
    let verrou = verrou_de_l_annexe(fichier);
    let _un_seul = verrou.lock().unwrap_or_else(|e| e.into_inner());
    match forme(fichier)? {
        Forme::Archive { dossier, fichiers } => {
            let l = liste(&dossier, &fichiers);
            // Rien de lisible dedans : rien n'est décompressé. Déjà là et complète (relu SOUS le verrou : une ouverture
            // qui vient de finir est vue) : rien n'est réécrit.
            if l.is_empty() || crate::decompression::tous_presents(&dossier, &fichiers) {
                return Ok(l);
            }
            let total: u64 = fichiers.iter().map(|(_, t)| *t).sum();
            if total > plafond {
                return Err(Erreur::Prevenir(format!(
                    "Ce document est trop gros une fois décompressé ({}, {} au plus pour un document) : Frogtend ne le décompresse pas. Rien n'a été écrit.",
                    lisible(total),
                    lisible(plafond)
                )));
            }
            // Une décompression d'avant restée incomplète (fichier effacé, disque plein…) : ce dossier est à Frogtend
            // (à côté de l'archive, de son nom) ; il est refait SEULEMENT s'il ne contient que ce que l'archive liste.
            if dossier.exists() {
                if !seulement_l_archive(&dossier, &fichiers) {
                    return Err(Erreur::Refus(format!(
                        "Le dossier « {} » ne contient pas que ce document (des fichiers en plus ?) : Frogtend n'y touche pas. Déplace-le ou vide-le toi-même, puis rouvre le document.",
                        dossier.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
                    )));
                }
                std::fs::remove_dir_all(&dossier)?;
            }
            // Les pages rendues de l'ancienne décompression ne se servent plus.
            crate::documents::oublier_pages_sous(&dossier);
            crate::decompression::extraire_dans(fichier, &dossier, libre, &mut |_, _| {})?;
            // Vérifier le résultat, pas le retour.
            if !crate::decompression::tous_presents(&dossier, &fichiers) {
                return Err(Erreur::Disque("Les fichiers du document ne sont pas tous là après la décompression.".into()));
            }
            Ok(l)
        }
        Forme::Seul { dossier, fichiers } => Ok(liste(&dossier, &fichiers)),
        Forme::Autre => Ok(vec![]),
    }
}

/// Une taille dite simplement (« 5 Mo », « 1 Go »).
fn lisible(octets: u64) -> String {
    if octets >= 1 << 30 {
        format!("{} Go", octets.div_ceil(1 << 30))
    } else {
        format!("{} Mo", octets.div_ceil(1 << 20).max(1))
    }
}

/// Ajoute le nombre de pages de chaque PDF (lu par Windows ; un PDF illisible reste listé, sans pages).
fn avec_pages(mut l: Vec<DocumentAnnexe>) -> Vec<DocumentAnnexe> {
    for d in l.iter_mut().filter(|d| d.sorte == "pdf") {
        d.pages = crate::livret::pages(&d.chemin).ok();
    }
    l
}

/// Les dernières listes lues (fichier de l'annexe, sa taille et sa date → documents) : tourner les pages ne relit pas
/// l'archive à chaque fois. 16 au plus ; la clé est le chemin du fichier, la visibilité du jeu est vérifiée avant.
type ListeGardee = (PathBuf, u64, Option<std::time::SystemTime>, Arc<Vec<DocumentAnnexe>>);
static LISTES: std::sync::Mutex<Vec<ListeGardee>> = std::sync::Mutex::new(Vec::new());
const LISTES_MAX: usize = 16;

fn signature(f: &Path) -> Option<(u64, Option<std::time::SystemTime>)> {
    std::fs::metadata(f).ok().map(|m| (m.len(), m.modified().ok()))
}

fn liste_gardee(f: &Path) -> Option<Arc<Vec<DocumentAnnexe>>> {
    let (taille, date) = signature(f)?;
    let l = LISTES.lock().unwrap_or_else(|e| e.into_inner());
    l.iter().find(|(c, t, d, _)| c == f && *t == taille && *d == date).map(|e| e.3.clone())
}

fn garder_liste(f: &Path, docs: &[DocumentAnnexe]) {
    let Some((taille, date)) = signature(f) else { return };
    let mut l = LISTES.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|(c, ..)| c != f);
    l.push((f.to_path_buf(), taille, date, Arc::new(docs.to_vec())));
    while l.len() > LISTES_MAX {
        l.remove(0);
    }
}

/// Le document `n` d'une annexe DÉJÀ prête (jamais de décompression ici), s'il est bien sur le PC.
fn document_n(fichier: &Path, n: u32) -> Resultat<Option<DocumentAnnexe>> {
    let l = match liste_gardee(fichier) {
        Some(l) => l,
        None => match documents_presents(fichier)? {
            Some(l) => {
                garder_liste(fichier, &l);
                Arc::new(l)
            }
            None => return Ok(None),
        },
    };
    Ok(l.iter().find(|d| d.n == n).filter(|d| d.chemin.is_file()).cloned())
}

/// Les fins de ligne Windows deviennent de simples retours à la ligne.
fn fins_de_ligne(t: String) -> String {
    if t.contains('\r') {
        t.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        t
    }
}

/// Windows-1252 : les caractères de 0x80 à 0x9F (le reste est l'ISO 8859-1, donc le même point de code).
const CP1252: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

/// Un texte dans le bon encodage : UTF-16 (marqué, comme le Lisez-Moi de Dune), UTF-8 (marqué ou non), sinon
/// Windows-1252 (les vieux .txt français).
pub fn decoder_texte(o: &[u8]) -> String {
    let utf16 = |r: &[u8], le: bool| {
        let unites: Vec<u16> = r.chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        String::from_utf16_lossy(&unites)
    };
    if let Some(r) = o.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(r).into_owned();
    }
    if let Some(r) = o.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(r, true);
    }
    if let Some(r) = o.strip_prefix(&[0xFE, 0xFF]) {
        return utf16(r, false);
    }
    if let Ok(s) = std::str::from_utf8(o) {
        return s.to_string();
    }
    o.iter().map(|&b| if (0x80..0xA0).contains(&b) { CP1252[(b - 0x80) as usize] } else { b as char }).collect()
}

/// Lit un texte, plafonné : au-delà de `max` octets, la suite est annoncée, pas montrée.
fn lire_texte(f: &Path, max: usize) -> Resultat<String> {
    use std::io::Read;
    let mut o = Vec::new();
    std::fs::File::open(f)?.take(max as u64 + 1).read_to_end(&mut o)?;
    let coupe = o.len() > max;
    if coupe {
        o.truncate(max);
        // Un texte UTF-16 se coupe sur une unité entière.
        if (o.starts_with(&[0xFF, 0xFE]) || o.starts_with(&[0xFE, 0xFF])) && o.len() % 2 == 1 {
            o.pop();
        }
    }
    let mut t = fins_de_ligne(decoder_texte(&o));
    if coupe {
        t.push_str(&format!("\n\n… (la suite n'est pas montrée : ce texte dépasse {}.)", lisible(max as u64)));
    }
    Ok(t)
}

/// La sorte d'une erreur, seule (« refus », « disque »…) : le journal ne garde ni chemin ni message.
pub(crate) fn sorte(e: &Erreur) -> String {
    serde_json::to_value(e).ok().and_then(|v| v["sorte"].as_str().map(String::from)).unwrap_or_else(|| "inconnue".into())
}

impl Noyau {
    /// Le fichier d'une annexe gardée avec le jeu, si le jeu est visible du profil ouvert (sinon « introuvable »).
    async fn fichier_annexe(&self, id: i64, i: u32) -> Resultat<PathBuf> {
        self.session_du_jeu(id).await?;
        self.annexe_fichier_locale(id, i)
            .ok_or_else(|| Erreur::Introuvable("Ce document n'est pas sur le PC : mets d'abord le jeu dans ta ludothèque.".into()))
    }

    /// Les documents lisibles d'une annexe-fichier (son archive décompressée à côté d'elle la première fois).
    pub async fn annexe_documents(&self, id: i64, i: u32) -> Resultat<Vec<DocumentAnnexe>> {
        let f = self.fichier_annexe(id, i).await?;
        // Le jeu est « occupé » pendant la préparation : son retrait du PC est refusé tant qu'elle écrit à côté de lui
        // (une partie en cours, elle, n'empêche jamais de lire le manuel).
        let _occupe = self.occuper(id);
        let r = tauri::async_runtime::spawn_blocking(move || {
            let libre = f.parent().and_then(crate::jeux_pc::place_libre);
            let l = documents(&f, libre)?;
            garder_liste(&f, &l);
            Ok(avec_pages(l))
        })
        .await
        .map_err(|_| Erreur::Disque("La lecture du document s'est arrêtée.".into()))?;
        if let Err(e) = &r {
            self.journaliser(&format!("annexe {id}/{i} : échec ({})", sorte(e)));
        }
        r
    }

    /// Le document `n` d'une annexe déjà prête (jamais de décompression ici).
    async fn document_annexe(&self, id: i64, i: u32, n: u32) -> Resultat<Option<DocumentAnnexe>> {
        let f = self.fichier_annexe(id, i).await?;
        tauri::async_runtime::spawn_blocking(move || document_n(&f, n))
            .await
            .map_err(|_| Erreur::Disque("La lecture du document s'est arrêtée.".into()))?
    }

    /// La page `page` du PDF `n` d'une annexe, en image (protocole `document`, forme `annexe/…`).
    pub async fn page_annexe(&self, id: i64, i: u32, n: u32, page: u32, largeur: u32) -> Resultat<Option<Image>> {
        let Some(d) = self.document_annexe(id, i, n).await? else { return Ok(None) };
        if d.sorte != "pdf" {
            return Ok(None);
        }
        // La clé porte la taille et la date du PDF : un PDF remplacé (annexe refaite) n'est jamais servi d'après l'ancien.
        let cle = crate::documents::cle_page(&d.chemin, page, largeur);
        if let Some(png) = cle.as_ref().and_then(crate::documents::page_gardee) {
            return Ok(Some(Image { octets: png.as_ref().clone(), type_contenu: Some("image/png".into()) }));
        }
        let pdf = d.chemin;
        let png = tauri::async_runtime::spawn_blocking(move || crate::livret::page_png(&pdf, page, largeur))
            .await
            .map_err(|_| Erreur::Disque("La lecture du document s'est arrêtée.".into()))??;
        if let Some(cle) = cle {
            crate::documents::garder_page(cle, Arc::new(png.clone()));
        }
        Ok(Some(Image { octets: png, type_contenu: Some("image/png".into()) }))
    }

    /// Le texte `n` d'une annexe (un .txt ou .md, seul ou tiré de son archive), dans le bon encodage, plafonné à 1 Mo.
    pub async fn annexe_texte_extrait(&self, id: i64, i: u32, n: u32) -> Resultat<TexteAnnexe> {
        let d = self
            .document_annexe(id, i, n)
            .await?
            .ok_or_else(|| Erreur::Introuvable("Ce document n'est plus sur le PC : rouvre-le depuis la liste.".into()))?;
        if d.sorte != "texte" {
            return Err(Erreur::Refus("Ce document n'est pas un texte.".into()));
        }
        let titre = d.titre.clone();
        let texte = tauri::async_runtime::spawn_blocking(move || lire_texte(&d.chemin, TEXTE_MAX))
            .await
            .map_err(|_| Erreur::Disque("La lecture du document s'est arrêtée.".into()))??;
        Ok(TexteAnnexe { titre, texte })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use crate::noyau::Connexion;
    use std::io::Write;

    fn zip(chemin: &Path, fichiers: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(chemin).unwrap());
        for (nom, contenu) in fichiers {
            z.start_file(*nom, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(contenu).unwrap();
        }
        z.finish().unwrap();
    }

    /// Un 7z comme le manuel de Dune : deux PDF, un Lisez-Moi, et un fichier qui n'est pas un document.
    fn sept_z_dune(dossier: &Path) -> PathBuf {
        let src = dossier.join("source");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("Dune (Manuel Hit Squad).pdf"), crate::livret::tests::pdf_de_test(3)).unwrap();
        std::fs::write(src.join("Dune (Manuel CD-ROM).pdf"), crate::livret::tests::pdf_de_test(2)).unwrap();
        std::fs::write(src.join("Lisez-Moi.txt"), b"Bons r\xe9tro-jeux !\r\n").unwrap();
        std::fs::write(src.join("image.bmp"), b"BM").unwrap();
        let annexes = dossier.join("annexes");
        std::fs::create_dir_all(&annexes).unwrap();
        let a = annexes.join("0 - Manuel de Dune.7z");
        sevenz_rust::compress_to_path(&src, &a).unwrap();
        a
    }

    #[test]
    fn un_7z_avec_deux_pdf_et_un_texte_donne_trois_documents_classes_puis_ne_se_reecrit_pas() {
        let d = tempfile::tempdir().unwrap();
        let a = sept_z_dune(d.path());
        // Avant : rien de prêt (l'archive n'est pas décompressée).
        assert_eq!(documents_presents(&a).unwrap(), None);
        let l = avec_pages(documents(&a, None).unwrap());
        let noms: Vec<(&str, &str, Option<u32>)> = l.iter().map(|d| (d.titre.as_str(), d.sorte, d.pages)).collect();
        assert_eq!(noms, [("Dune (Manuel CD-ROM)", "pdf", Some(2)), ("Dune (Manuel Hit Squad)", "pdf", Some(3)), ("Lisez-Moi", "texte", None)]);
        assert_eq!(l.iter().map(|d| d.n).collect::<Vec<_>>(), [0, 1, 2]);
        // À côté de l'archive, du nom de l'archive ; l'archive est GARDÉE ; le fichier qui n'est pas un document est
        // décompressé (toute l'archive) mais pas montré.
        let dossier = d.path().join("annexes").join("0 - Manuel de Dune");
        assert!(dossier.join("Lisez-Moi.txt").is_file() && dossier.join("image.bmp").is_file());
        assert!(a.is_file());
        assert_eq!(l[0].chemin, dossier.join("Dune (Manuel CD-ROM).pdf"));
        // Le 2e appel ne réécrit rien (même date ; un fichier étranger ajouté n'empêche rien : rien n'est décompressé).
        let date = std::fs::metadata(dossier.join("Lisez-Moi.txt")).unwrap().modified().unwrap();
        std::fs::write(dossier.join("mes notes.txt"), b"a moi").unwrap();
        let l2 = documents(&a, None).unwrap();
        assert_eq!(l2.len(), 3);
        assert_eq!(std::fs::metadata(dossier.join("Lisez-Moi.txt")).unwrap().modified().unwrap(), date);
        assert_eq!(std::fs::read(dossier.join("mes notes.txt")).unwrap(), b"a moi");
        assert_eq!(documents_presents(&a).unwrap().unwrap().len(), 3);
        // Aucun dossier provisoire laissé.
        assert_eq!(std::fs::read_dir(d.path().join("annexes")).unwrap().count(), 2);
    }

    #[test]
    fn un_chemin_dangereux_fait_refuser_l_archive_et_rien_n_est_ecrit() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("0 - Manuel.zip");
        zip(&a, &[("manuel.pdf", b"%PDF"), ("../x.pdf", b"%PDF")]);
        assert!(matches!(documents(&a, None), Err(Erreur::Refus(_))));
        assert!(!d.path().join("0 - Manuel").exists());
        assert!(!d.path().join("x.pdf").exists());
    }

    #[test]
    fn une_archive_sans_document_lisible_ni_un_fichier_inconnu_ne_s_ecrivent() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("0 - Cartes.zip");
        zip(&a, &[("carte.bmp", b"BM"), ("lisez.doc", b"DOC")]);
        assert_eq!(documents(&a, None).unwrap(), vec![]);
        assert!(!d.path().join("0 - Cartes").exists(), "rien de décompressé");
        let f = d.path().join("1 - Solution.doc");
        std::fs::write(&f, b"DOC").unwrap();
        assert_eq!(documents(&f, None).unwrap(), vec![]);
        // Un PDF seul (non archivé) : un document, lu là où il est.
        let p = d.path().join("2 - Manuel.pdf");
        std::fs::write(&p, crate::livret::tests::pdf_de_test(1)).unwrap();
        let l = avec_pages(documents(&p, None).unwrap());
        assert_eq!((l.len(), l[0].sorte, l[0].pages, l[0].chemin.clone()), (1, "pdf", Some(1), p));
    }

    #[test]
    fn le_plafond_et_la_place_libre_arretent_avant_d_ecrire() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("0 - Manuel.zip");
        zip(&a, &[("manuel.pdf", &[0u8; 4096])]);
        let e = documents_plafond(&a, None, 1000).unwrap_err();
        assert!(matches!(e, Erreur::Prevenir(_)) && e.to_string().contains("trop gros"), "{e}");
        assert!(matches!(documents(&a, Some(1 << 20)), Err(Erreur::Refus(_))), "pas assez de place");
        assert!(!d.path().join("0 - Manuel").exists());
    }

    #[test]
    fn une_destination_qui_contient_autre_chose_n_est_jamais_ecrasee() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("0 - Manuel.zip");
        zip(&a, &[("manuel.pdf", b"%PDF-1.4")]);
        let dest = d.path().join("0 - Manuel");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("autre.txt"), b"pas a Frogtend").unwrap();
        assert!(matches!(documents(&a, None), Err(Erreur::Refus(_))));
        assert_eq!(std::fs::read(dest.join("autre.txt")).unwrap(), b"pas a Frogtend");
        assert!(!dest.join("manuel.pdf").exists());
    }

    #[test]
    fn un_texte_se_lit_en_utf16_utf8_ou_windows_1252_et_reste_plafonne() {
        // UTF-16 marqué (le Lisez-Moi de Dune), UTF-8 marqué ou non, Windows-1252 (é = 0xE9, € = 0x80, ’ = 0x92).
        let mut u16 = vec![0xFF, 0xFE];
        u16.extend("Bons rétro-jeux █".encode_utf16().flat_map(|u| u.to_le_bytes()));
        assert_eq!(decoder_texte(&u16), "Bons rétro-jeux █");
        let mut be = vec![0xFE, 0xFF];
        be.extend("été".encode_utf16().flat_map(|u| u.to_be_bytes()));
        assert_eq!(decoder_texte(&be), "été");
        assert_eq!(decoder_texte("\u{FEFF}déjà".as_bytes()), "déjà");
        assert_eq!(decoder_texte("déjà".as_bytes()), "déjà");
        assert_eq!(decoder_texte(b"d\xe9j\xe0 \x80 l\x92eau"), "déjà € l\u{2019}eau");
        // Les fins de ligne Windows deviennent de simples retours ; au-delà du plafond, la suite est annoncée.
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("lisez.txt");
        std::fs::write(&f, b"un\r\ndeux\r\n").unwrap();
        assert_eq!(lire_texte(&f, TEXTE_MAX).unwrap(), "un\ndeux\n");
        std::fs::write(&f, vec![b'a'; 50]).unwrap();
        let t = lire_texte(&f, 10).unwrap();
        assert!(t.starts_with("aaaaaaaaaa\n\n…") && t.contains("pas montrée"), "{t}");
        // UTF-16 coupé sur une unité entière (jamais un demi-caractère).
        std::fs::write(&f, &u16).unwrap();
        assert!(lire_texte(&f, 7).unwrap().starts_with("Bo\n\n…"));
    }

    async fn noyau_simule() -> (tempfile::TempDir, Noyau) {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(&d.path().join("app"), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        (d, n)
    }

    #[tokio::test]
    async fn les_pages_et_le_texte_d_une_annexe_ne_se_servent_que_depuis_sa_liste() {
        let (_d, n) = noyau_simule().await;
        // Dune (110) est visible en mode simulé ; ses médias (pas sur le PC) sont à l'ancien emplacement.
        let medias = n.dossier_medias(110);
        let a = sept_z_dune(&medias);
        assert_eq!(n.annexe_fichier_locale(110, 0), Some(a.clone()));
        // Pas encore décompressée : aucune page, aucun texte (rien n'est décompressé par une adresse).
        assert!(n.page_annexe(110, 0, 0, 0, 400).await.unwrap().is_none());
        assert!(!medias.join("annexes").join("0 - Manuel de Dune").exists());
        let l = n.annexe_documents(110, 0).await.unwrap();
        assert_eq!(l.iter().map(|d| (d.sorte, d.pages)).collect::<Vec<_>>(), [("pdf", Some(2)), ("pdf", Some(3)), ("texte", None)]);
        // Le dossier décompressé, au même début de nom, n'est jamais pris pour l'annexe.
        assert_eq!(n.annexe_fichier_locale(110, 0), Some(a.clone()));
        // Une page du 2e PDF (3 pages) : une image ; deux fois la même : la même image.
        let p = n.page_annexe(110, 0, 1, 2, 400).await.unwrap().unwrap();
        assert!(p.octets.starts_with(b"\x89PNG"));
        assert_eq!(n.page_annexe(110, 0, 1, 2, 400).await.unwrap().unwrap().octets, p.octets);
        assert!(n.page_annexe(110, 0, 1, 3, 400).await.is_err(), "hors du document");
        // Un numéro hors de la liste, le texte demandé comme un PDF, une annexe absente, un jeu invisible : rien.
        assert!(n.page_annexe(110, 0, 3, 0, 400).await.unwrap().is_none());
        assert!(n.page_annexe(110, 0, 2, 0, 400).await.unwrap().is_none());
        assert!(matches!(n.page_annexe(110, 7, 0, 0, 400).await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.page_annexe(999_999, 0, 0, 0, 400).await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.annexe_documents(999_999, 0).await, Err(Erreur::Introuvable(_))));
        // Le texte : Windows-1252 relu, fins de ligne simples ; un PDF n'est pas un texte.
        let t = n.annexe_texte_extrait(110, 0, 2).await.unwrap();
        assert_eq!(t, TexteAnnexe { titre: "Lisez-Moi".into(), texte: "Bons rétro-jeux !\n".into() });
        assert!(matches!(n.annexe_texte_extrait(110, 0, 0).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.annexe_texte_extrait(110, 0, 9).await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.annexe_texte_extrait(999_999, 0, 2).await, Err(Erreur::Introuvable(_))));
    }

    #[tokio::test]
    async fn deux_ouvertures_en_meme_temps_donnent_toutes_deux_la_liste() {
        let (_d, n) = noyau_simule().await;
        sept_z_dune(&n.dossier_medias(110));
        let (a, b) = tokio::join!(n.annexe_documents(110, 0), n.annexe_documents(110, 0));
        assert_eq!(a.unwrap().len(), 3, "jamais « déjà en train d'être décompressé »");
        assert_eq!(b.unwrap().len(), 3, "jamais « contient déjà quelque chose »");
    }

    #[test]
    fn une_decompression_incomplete_est_refaite_seulement_si_le_dossier_n_a_que_l_archive() {
        let d = tempfile::tempdir().unwrap();
        let a = sept_z_dune(d.path());
        documents(&a, None).unwrap();
        let dossier = d.path().join("annexes").join("0 - Manuel de Dune");
        // Un fichier manquant, un autre tronqué : la liste revient complète, chaque fichier à sa taille.
        std::fs::remove_file(dossier.join("Lisez-Moi.txt")).unwrap();
        std::fs::write(dossier.join("image.bmp"), b"B").unwrap();
        assert_eq!(documents_presents(&a).unwrap(), None);
        assert_eq!(documents(&a, None).unwrap().len(), 3);
        assert_eq!(std::fs::read(dossier.join("Lisez-Moi.txt")).unwrap(), b"Bons r\xe9tro-jeux !\r\n");
        assert_eq!(std::fs::read(dossier.join("image.bmp")).unwrap(), b"BM");
        // Incomplet ET un fichier de la personne en plus : rien n'est touché, refus clair.
        std::fs::remove_file(dossier.join("Lisez-Moi.txt")).unwrap();
        std::fs::write(dossier.join("mes notes.txt"), b"a moi").unwrap();
        let e = documents(&a, None).unwrap_err();
        assert!(matches!(e, Erreur::Refus(_)) && e.to_string().contains("n'y touche pas"), "{e}");
        assert_eq!(std::fs::read(dossier.join("mes notes.txt")).unwrap(), b"a moi");
        assert!(dossier.join("Dune (Manuel CD-ROM).pdf").is_file());
    }

    #[test]
    fn une_archive_aux_trop_nombreux_fichiers_n_est_pas_decompressee() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("0 - Manuel.zip");
        let noms: Vec<String> = (0..=FICHIERS_MAX).map(|k| format!("p{k}.txt")).collect();
        let fichiers: Vec<(&str, &[u8])> = noms.iter().map(|n| (n.as_str(), &b""[..])).collect();
        zip(&a, &fichiers);
        let e = documents(&a, None).unwrap_err();
        assert!(matches!(e, Erreur::Prevenir(_)) && e.to_string().contains("trop de fichiers"), "{e}");
        assert!(!d.path().join("0 - Manuel").exists());
    }

    #[tokio::test]
    async fn un_pdf_remplace_n_est_jamais_servi_d_apres_l_ancien() {
        let (_d, n) = noyau_simule().await;
        let medias = n.dossier_medias(110);
        sept_z_dune(&medias);
        n.annexe_documents(110, 0).await.unwrap();
        // La 2e page du manuel CD-ROM (2 pages), gardée en mémoire.
        assert!(n.page_annexe(110, 0, 0, 1, 400).await.unwrap().is_some());
        // Le PDF remplacé par un autre d'une seule page (taille différente) : la page 2 n'existe plus.
        let pdf = medias.join("annexes").join("0 - Manuel de Dune").join("Dune (Manuel CD-ROM).pdf");
        std::fs::write(&pdf, crate::livret::tests::pdf_de_test(1)).unwrap();
        assert!(n.page_annexe(110, 0, 0, 1, 400).await.is_err(), "pas l'ancienne image");
        // Une largeur folle est ramenée aux bornes avant de faire la clé : la même image qu'au plafond.
        let grand = n.page_annexe(110, 0, 0, 0, 100_000).await.unwrap().unwrap();
        assert_eq!(n.page_annexe(110, 0, 0, 0, crate::livret::LARGEUR_MAX).await.unwrap().unwrap().octets, grand.octets);
        assert_eq!(crate::documents::cle_page(&pdf, 0, 100_000).unwrap().4, crate::livret::LARGEUR_MAX);
        assert_eq!(crate::documents::cle_page(&pdf, 0, 1).unwrap().4, crate::livret::LARGEUR_MIN);
    }

    #[tokio::test]
    async fn un_profil_a_qui_le_jeu_est_cache_ne_recoit_pas_une_page_deja_gardee() {
        use httpmock::prelude::*;
        let (_d, n) = noyau_simule().await;
        sept_z_dune(&n.dossier_medias(110));
        n.annexe_documents(110, 0).await.unwrap();
        assert!(n.page_annexe(110, 0, 1, 0, 400).await.unwrap().is_some());
        // Un 2e profil dont le catalogue n'a pas Dune (caché à son grade).
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(serde_json::json!({"ok": true, "plateformes": [{"nom": "Nintendo 64", "jeux": 1}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(serde_json::json!({"ok": true, "suivante": null, "jeux": [{"id": 111, "titre": "Zelda", "plateforme": "Nintendo 64"}]}));
        });
        let flip = n.creer_profil("Flip", None, Some("j2")).unwrap().id;
        n.ouvrir(&flip, None, &Connexion { adresse: s.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        assert!(matches!(n.page_annexe(110, 0, 1, 0, 400).await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.annexe_documents(110, 0).await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.annexe_texte_extrait(110, 0, 2).await, Err(Erreur::Introuvable(_))));
    }

    #[tokio::test]
    async fn un_jeu_utilise_ne_se_retire_pas_et_le_journal_ne_dit_que_la_sorte_d_erreur() {
        let (_d, n) = noyau_simule().await;
        // Occupé (une préparation de document, une partie) : le retrait est refusé proprement.
        let occupe = n.occuper(110);
        let e = n.retirer_du_pc(110).await.unwrap_err();
        assert!(matches!(e, Erreur::Refus(_)) && e.to_string().contains("utilisé en ce moment"), "{e}");
        drop(occupe);
        // Un échec de préparation : le journal dit le jeu, l'annexe et la sorte, jamais un chemin ni un nom de fichier.
        let medias = n.dossier_medias(110);
        let a = medias.join("annexes").join("0 - Secret.zip");
        std::fs::create_dir_all(a.parent().unwrap()).unwrap();
        zip(&a, &[("secret.pdf", b"%PDF"), ("../x.pdf", b"%PDF")]);
        assert!(n.annexe_documents(110, 0).await.is_err());
        let j = std::fs::read_to_string(n.dossier.join("journal.txt")).unwrap_or_default();
        assert!(j.contains("annexe 110/0 : échec (refus)"), "{j}");
        assert!(!j.contains("Secret") && !j.contains("secret.pdf") && !j.contains("x.pdf"), "{j}");
    }

    /// RÉEL, lecture seule : une COPIE du vrai « 0 - Manuel de Dune.7z » (jamais l'original), décompressée à côté de
    /// la copie ; la liste, les pages des PDF et le début du Lisez-Moi.
    /// `FROGTEND_ANNEXE=D:\temp-tests-frogtend\…\0 - Manuel de Dune.7z cargo test essai_annexe_reelle -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn essai_annexe_reelle() {
        let a = PathBuf::from(std::env::var("FROGTEND_ANNEXE").expect("FROGTEND_ANNEXE"));
        assert!(!a.to_string_lossy().to_lowercase().starts_with("e:"), "jamais l'original");
        let debut = std::time::Instant::now();
        let l = avec_pages(documents(&a, crate::jeux_pc::place_libre(a.parent().unwrap())).unwrap());
        println!("LISTE en {:?}", debut.elapsed());
        for d in &l {
            println!("  {} · {} · {} · {} o · pages {:?}", d.n, d.titre, d.sorte, d.taille, d.pages);
        }
        let debut = std::time::Instant::now();
        let l2 = documents(&a, None).unwrap();
        println!("2E APPEL en {:?} ({} documents)", debut.elapsed(), l2.len());
        for d in l.iter().filter(|d| d.sorte == "pdf") {
            let debut = std::time::Instant::now();
            let png = crate::livret::page_png(&d.chemin, 0, 1000).unwrap();
            std::fs::write(a.with_file_name(format!("{}-page0.png", d.titre)), &png).unwrap();
            println!("PAGE 0 de {} : {} o en {:?}", d.titre, png.len(), debut.elapsed());
        }
        for d in l.iter().filter(|d| d.sorte == "texte") {
            let t = lire_texte(&d.chemin, TEXTE_MAX).unwrap();
            println!("TEXTE {} : {} caractères ; extrait :\n{}", d.titre, t.chars().count(), t.lines().skip(30).take(12).collect::<Vec<_>>().join("\n"));
        }
    }
}
