//! M2c-prépa (03/12) : le lecteur de .rar INTÉGRÉ (choix de Seb : UnRAR officiel, gratuit pour décompresser mais pas
//! libre).
//!
//! La crate `unrar` 0.5.8 (code Rust MIT/Apache-2.0) compile le code C++ d'UnRAR (`unrar_sys`, licence UnRAR
//! d'Alexander Roshal : utilisable gratuitement dans tout logiciel pour LIRE des .rar, jamais pour refaire un
//! compresseur RAR ; distribution libre) DANS Frogtend, lié statiquement : aucune DLL, rien d'installé sur le PC.
//!
//! UnRAR est du code C++ qui croit l'archive : comme le 7z (`sept_z`), toute lecture passe par un Frogtend ENFANT
//! (`--frogtend-7z rar-lister|rar-extraire`), enfermé dans un job Windows (mémoire plafonnée, tué avec Frogtend). Les
//! règles de Frogtend (chemins sûrs, plafonds, liens refusés) restent chez le parent (`mods::lister_plafonne`), qui
//! revérifie ce qui est écrit. Refusés en entier : une archive chiffrée, en plusieurs morceaux, ou d'un format que
//! UnRAR ne lit pas.
//!
//! Dans l'enfant, chaque fichier est écrit à un chemin donné par Frogtend (`extract_to`, jamais le chemin de
//! l'archive) ; une entrée lien, chiffrée, dossier ou au chemin dangereux est sautée ; rien n'est écrit à travers un
//! lien ni par-dessus un fichier déjà écrit ; un résultat qui n'est pas un vrai fichier est refusé.

use crate::erreurs::{Erreur, Resultat};
use crate::sept_z::EntreeSeptZ;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::Path;

/// Entrées d'une archive au plus (comme `sept_z`).
const ENTREES_MAX: usize = 1_000_000;

/// Un nom d'entrée au plus (la limite des chemins longs de Windows).
const NOM_MAX: usize = 32_767;

/// Dit d'une archive .rar écartée.
const PIEGEE: &str = "L'archive .rar est abîmée ou piégée : Frogtend l'a écartée.";

/// Les signatures d'un .rar : RAR 1.5 à 4.x, puis RAR 5.
const SIGNATURE_RAR4: &[u8] = b"Rar!\x1a\x07\x00";
const SIGNATURE_RAR5: &[u8] = b"Rar!\x1a\x07\x01\x00";

/// Les premiers octets sont-ils ceux d'un .rar (jamais d'après le nom) ?
pub fn est_un_rar(archive: &Path) -> bool {
    let mut t = [0u8; 8];
    let lus = std::fs::File::open(archive).and_then(|mut f| {
        let mut n = 0;
        while n < t.len() {
            match f.read(&mut t[n..])? {
                0 => break,
                k => n += k,
            }
        }
        Ok(n)
    });
    let Ok(n) = lus else { return false };
    t[..n].starts_with(SIGNATURE_RAR4) || t[..n].starts_with(SIGNATURE_RAR5)
}

/// Un attribut de fichier RAR qui dit « lien » : point de reparse Windows (0x400), ou un mode Unix de lien symbolique
/// (S_IFLNK, dans les 16 bits bas ou hauts selon l'outil). Prudence : un doute vaut « lien » (l'archive est refusée).
pub fn attribut_lien(a: u32) -> bool {
    a & 0x400 != 0 || a & 0xF000 == 0xA000 || (a >> 16) & 0xF000 == 0xA000
}

/// Les entrées du .rar (rien n'est décompressé). Les attributs rendus valent `0x400` pour un lien, `0` sinon (lus
/// par `EntreeSeptZ::est_un_lien`, comme pour un 7z).
pub fn lister(archive: &Path) -> Resultat<Vec<EntreeSeptZ>> {
    if !est_un_rar(archive) {
        return Err(Erreur::Disque(PIEGEE.into()));
    }
    let mut l = Vec::new();
    crate::sept_z::executer(&[OsString::from("rar-lister"), archive.into()], &mut |v| {
        if l.len() > ENTREES_MAX {
            return;
        }
        if let Some(e) = v.get("e").and_then(|e| serde_json::from_value::<EntreeSeptZ>(e.clone()).ok()) {
            l.push(e);
        }
    })?;
    if l.len() > ENTREES_MAX {
        return Err(Erreur::Disque(PIEGEE.into()));
    }
    Ok(l)
}

/// Décompresse dans `dossier` chaque fichier au chemin sûr (le parent a d'abord refusé, d'après `lister`, une archive
/// aux chemins dangereux) ; rend le nombre de fichiers écrits ; `progres` reçoit les octets écrits.
pub fn extraire(archive: &Path, dossier: &Path, progres: &mut dyn FnMut(u64)) -> Resultat<usize> {
    if !est_un_rar(archive) {
        return Err(Erreur::Disque(PIEGEE.into()));
    }
    let fin = crate::sept_z::executer(&[OsString::from("rar-extraire"), archive.into(), dossier.into()], &mut |v| {
        if let Some(n) = v.get("p").and_then(Value::as_u64) {
            progres(n)
        }
    })?;
    Ok(fin["fichiers"].as_u64().unwrap_or(0) as usize)
}

// --- L'enfant (appelé par `sept_z::servir`) ---

fn message(e: &unrar::error::UnrarError) -> String {
    use unrar::error::Code;
    match e.code {
        Code::MissingPassword | Code::BadPassword => "Cette archive .rar est protégée par un mot de passe : Frogtend ne la pose pas.".into(),
        Code::UnknownFormat | Code::BadArchive => "Ce fichier n'est pas une archive .rar lisible : Frogtend l'a écartée.".into(),
        _ => format!("Archive .rar illisible ({:?}).", e.code),
    }
}

/// Le nom d'une entrée, séparateur `/` (le parent le juge).
fn nom_de(e: &unrar::FileHeader) -> String {
    e.filename.to_string_lossy().replace('\\', "/")
}

/// Dit d'une archive qui porte une REDIRECTION.
const REDIRECTION: &str = "L'archive .rar contient des liens, des jonctions ou des copies de fichiers : Frogtend ne la pose pas.";

/// Le nombre d'entrées RAR5 à REDIRECTION (`RedirType` ≠ 0 : lien Unix ou Windows, jonction, lien dur, copie de
/// fichier), lu dans l'en-tête par la couche C d'UnRAR (`RARReadHeaderEx`) : l'API de la crate `unrar` ne le montre
/// pas. Rien n'est décompressé (chaque entrée est sautée). Une seule suffit à faire écarter l'archive : une « copie de
/// fichier » ne peut ainsi jamais lire un fichier hors de l'archive.
#[cfg(windows)]
pub fn redirections(archive: &Path) -> Result<usize, String> {
    use std::os::windows::ffi::OsStrExt;
    let illisible = || "Ce fichier n'est pas une archive .rar lisible : Frogtend l'a écartée.".to_string();
    let nom: Vec<u16> = archive.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut data = unrar_sys::OpenArchiveDataEx::new(nom.as_ptr(), unrar_sys::RAR_OM_LIST);
    // SAFETY: `data` et `nom` vivent pendant tout l'appel ; la poignée rendue est fermée une seule fois, plus bas.
    let h = unsafe { unrar_sys::RAROpenArchiveEx(&mut data) };
    if h.is_null() {
        return Err(illisible());
    }
    let fermer = |h| {
        // SAFETY: poignée ouverte par RAROpenArchiveEx, fermée une seule fois.
        unsafe {
            unrar_sys::RARCloseArchive(h);
        }
    };
    if data.open_result != 0 {
        fermer(h);
        return Err(illisible());
    }
    let (mut n, mut vues) = (0usize, 0usize);
    loop {
        // Gros (plusieurs Ko) : sur le tas.
        let mut e = Box::new(unrar_sys::HeaderDataEx::default());
        // SAFETY: poignée valide, structure initialisée (pas de tampon de nom de redirection : `redir_name` nul).
        let r = unsafe { unrar_sys::RARReadHeaderEx(h, &mut *e) };
        if r == unrar_sys::ERAR_END_ARCHIVE {
            break;
        }
        if r != unrar_sys::ERAR_SUCCESS {
            fermer(h);
            return Err(if r == unrar_sys::ERAR_MISSING_PASSWORD || r == unrar_sys::ERAR_BAD_PASSWORD {
                "Cette archive .rar est protégée par un mot de passe : Frogtend ne la pose pas.".into()
            } else {
                illisible()
            });
        }
        if e.redir_type != 0 {
            n += 1;
        }
        vues += 1;
        // SAFETY: poignée valide ; RAR_SKIP n'écrit rien (chemins nuls).
        let r = unsafe { unrar_sys::RARProcessFile(h, unrar_sys::RAR_SKIP, std::ptr::null(), std::ptr::null()) };
        if r != unrar_sys::ERAR_SUCCESS || vues > ENTREES_MAX {
            fermer(h);
            return Err(illisible());
        }
    }
    fermer(h);
    Ok(n)
}

#[cfg(not(windows))]
pub fn redirections(_archive: &Path) -> Result<usize, String> {
    Err("Lecture des .rar réservée à Windows.".into())
}

pub fn servir_lister(archive: &Path, sortie: &mut dyn Write) -> Result<Value, String> {
    if redirections(archive)? > 0 {
        return Err(REDIRECTION.into());
    }
    let ouverte = unrar::Archive::new(archive).open_for_listing().map_err(|e| message(&e))?;
    if ouverte.has_encrypted_headers() {
        return Err("Cette archive .rar est protégée par un mot de passe : Frogtend ne la pose pas.".into());
    }
    if !matches!(ouverte.volume_info(), unrar::VolumeInfo::None) {
        return Err("Cette archive .rar est en plusieurs morceaux : Frogtend ne la pose pas.".into());
    }
    let mut n = 0usize;
    for e in ouverte {
        let e = e.map_err(|e| message(&e))?;
        n += 1;
        if n > ENTREES_MAX {
            return Err("L'archive .rar annonce bien trop de fichiers : Frogtend l'a écartée.".into());
        }
        if e.is_encrypted() {
            return Err("Cette archive .rar est protégée par un mot de passe : Frogtend ne la pose pas.".into());
        }
        if e.is_split() {
            return Err("Cette archive .rar est en plusieurs morceaux : Frogtend ne la pose pas.".into());
        }
        let nom = nom_de(&e);
        if nom.len() > NOM_MAX {
            return Err("L'archive .rar contient un nom démesuré : Frogtend l'a écartée.".into());
        }
        let d = EntreeSeptZ {
            nom,
            taille: e.unpacked_size,
            dossier: e.is_directory(),
            anti: false,
            flux: !e.is_directory(),
            attributs: Some(if attribut_lien(e.file_attr) { 0x400 } else { 0 }),
            crc: Some(e.file_crc),
        };
        writeln!(sortie, "{}", json!({ "e": d })).map_err(|e| e.to_string())?;
    }
    Ok(json!({}))
}

pub fn servir_extraire(archive: &Path, dossier: &Path, sortie: &mut dyn Write) -> Result<Value, String> {
    // Revérifié ici (l'archive a pu changer depuis la liste) : aucune redirection, jamais.
    if redirections(archive)? > 0 {
        return Err(REDIRECTION.into());
    }
    let mut a = unrar::Archive::new(archive).open_for_processing().map_err(|e| message(&e))?;
    if !matches!(a.volume_info(), unrar::VolumeInfo::None) {
        return Err("Cette archive .rar est en plusieurs morceaux : Frogtend ne la pose pas.".into());
    }
    std::fs::create_dir_all(dossier).map_err(|e| e.to_string())?;
    let mut n = 0usize;
    let mut a_dire = 0u64;
    while let Some(h) = a.read_header().map_err(|e| message(&e))? {
        let e = h.entry();
        let sur = crate::decompression::chemin_sur(&nom_de(e));
        let sauter = e.is_directory() || e.is_encrypted() || e.is_split() || attribut_lien(e.file_attr);
        let Some(rel) = sur.filter(|_| !sauter) else {
            a = h.skip().map_err(|e| message(&e))?;
            continue;
        };
        let cible = dossier.join(&rel);
        if let Some(p) = cible.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Jamais à travers un lien, jamais par-dessus un fichier déjà écrit (deux entrées au même nom).
        if crate::garde::lien_entre(dossier, &cible) || std::fs::symlink_metadata(&cible).is_ok() {
            return Err(PIEGEE.into());
        }
        let taille = e.unpacked_size;
        a = h.extract_to(&cible).map_err(|e| message(&e))?;
        // Vérifier le résultat, pas le retour : un vrai fichier, jamais un lien.
        let m = std::fs::symlink_metadata(&cible).map_err(|_| PIEGEE.to_string())?;
        if !m.is_file() {
            let _ = std::fs::remove_file(&cible);
            let _ = std::fs::remove_dir(&cible);
            return Err(PIEGEE.into());
        }
        // UnRAR remet les attributs de l'archive (lecture seule…) : retirés, sinon le retrait du mod échouerait.
        let mut droits = m.permissions();
        if droits.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            droits.set_readonly(false);
            std::fs::set_permissions(&cible, droits).map_err(|e| e.to_string())?;
        }
        n += 1;
        a_dire += taille;
        if a_dire >= 4 << 20 {
            let _ = writeln!(sortie, "{}", json!({ "p": a_dire }));
            let _ = sortie.flush();
            a_dire = 0;
        }
    }
    if a_dire > 0 {
        let _ = writeln!(sortie, "{}", json!({ "p": a_dire }));
        let _ = sortie.flush();
    }
    Ok(json!({ "fichiers": n }))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Les .rar de test viennent du dépôt de la crate `unrar` 0.5.8 (`data/version.rar` : un fichier « VERSION » de
    /// 11 octets, « unrar-0.4.0 » ; `data/crypted.rar` : un fichier chiffré, mot de passe « unrar »), sous licence
    /// MIT/Apache-2.0, recopiés tels quels dans `fixtures/rar/` (RAR ne peut pas être FABRIQUÉ : seul WinRAR compresse,
    /// et la licence d'UnRAR interdit d'en refaire le compresseur).
    pub(crate) fn rar_de_test(d: &Path, nom: &str) -> std::path::PathBuf {
        let octets: &[u8] = match nom {
            "version.rar" => include_bytes!("../fixtures/rar/version.rar"),
            "crypted.rar" => include_bytes!("../fixtures/rar/crypted.rar"),
            _ => panic!("rar de test inconnu"),
        };
        let p = d.join(nom);
        std::fs::write(&p, octets).unwrap();
        p
    }

    #[test]
    fn un_vrai_rar_se_liste_et_se_decompresse_par_le_protocole() {
        let d = tempfile::tempdir().unwrap();
        let a = rar_de_test(d.path(), "version.rar");
        assert!(est_un_rar(&a));
        let l = lister(&a).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].nom.as_str(), l[0].taille, l[0].dossier, l[0].est_un_lien()), ("VERSION", 11, false, false));
        let mut total = 0;
        assert_eq!(extraire(&a, &d.path().join("x"), &mut |n| total += n).unwrap(), 1);
        assert_eq!(total, 11);
        assert_eq!(std::fs::read(d.path().join("x").join("VERSION")).unwrap(), b"unrar-0.4.0");
        // Une 2e décompression au même endroit : refusée (jamais par-dessus un fichier déjà là).
        assert!(extraire(&a, &d.path().join("x"), &mut |_| {}).is_err());
    }

    #[test]
    fn un_rar_chiffre_ou_faux_est_refuse() {
        let d = tempfile::tempdir().unwrap();
        let c = rar_de_test(d.path(), "crypted.rar");
        let e = lister(&c).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("mot de passe")), "{e:?}");
        assert!(extraire(&c, &d.path().join("y"), &mut |_| {}).is_ok_and(|n| n == 0), "l'entrée chiffrée est sautée, rien n'est écrit");
        assert!(!d.path().join("y").join(".gitignore").exists());
        // La signature seule, puis du vide : écartée par UnRAR (dans l'enfant), sans planter.
        let f = d.path().join("faux.rar");
        std::fs::write(&f, b"Rar!\x1a\x07\x00 pas une vraie archive").unwrap();
        assert!(est_un_rar(&f));
        assert!(lister(&f).is_err());
        // Pas de signature : refusé sans rien lancer.
        std::fs::write(&f, b"PK\x03\x04").unwrap();
        assert!(!est_un_rar(&f));
        assert!(matches!(lister(&f), Err(Erreur::Disque(_))));
    }

    #[test]
    fn les_attributs_de_lien_sont_reconnus() {
        assert!(attribut_lien(0x400), "point de reparse Windows");
        assert!(attribut_lien(0o120777), "lien Unix dans les 16 bits bas");
        assert!(attribut_lien(0o120777 << 16), "lien Unix dans les 16 bits hauts");
        assert!(!attribut_lien(0x20), "fichier Windows ordinaire (archive)");
        assert!(!attribut_lien(0o100644), "fichier Unix ordinaire");
        assert!(!attribut_lien(0o040755), "dossier Unix");
    }
}
