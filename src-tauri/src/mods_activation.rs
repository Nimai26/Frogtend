//! M2c-prépa (03/12) : l'ACTIVATION d'un mod posé, sous les formes fermées du contrat 1.62 (`savoir.activation.format`) :
//! - `ini_liste {section, cle}` : une ligne `cle=valeur` dans la section (`[Engine.XComModOptions]` `ActiveMods=MonMod`) ;
//! - `liste_texte {prefixe_actif, encodage}` : une ligne `prefixe_actif + valeur` (un plugins.txt : `*MonMod.esp`) ;
//! - `aucun` : rien à écrire.
//! Un autre format est REFUSÉ (le mod entier ne se pose pas).
//!
//! Règles (Seb) : le fichier est COPIÉ avant d'être modifié ; Frogtend n'ajoute QUE sa ligne, au niveau des OCTETS (le
//! reste du fichier n'est jamais réécrit : encodage, BOM et fins de ligne conservés) ; la ligne ajoutée est notée dans
//! le manifeste du mod, pour ne retirer QU'elle. Au retrait : un fichier que personne n'a touché depuis est remis
//! depuis sa copie (octet par octet) ; sinon, seule la ligne de Frogtend est retirée ; introuvable, rien n'est touché.
//! Rien n'est encore branché (1.62 pas servi) : la forme JSON exacte de `format` sera revue sur l'exemple réel.

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Un fichier d'activation au plus (un .ini ou un plugins.txt font quelques Ko).
pub const FICHIER_MAX: u64 = 4 * 1024 * 1024;

/// Une valeur, une section ou une clé au plus.
const TEXTE_MAX: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encodage {
    #[serde(rename = "utf-8")]
    Utf8,
    #[serde(rename = "utf-8-bom")]
    Utf8Bom,
    #[serde(rename = "cp1252")]
    Cp1252,
    /// `ini_liste` : section, clé et valeur en ASCII seulement (identiques dans tous les encodages 8 bits).
    #[serde(rename = "ascii")]
    Ascii,
}

impl Encodage {
    fn depuis(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "utf-8" | "utf8" => Some(Encodage::Utf8),
            "utf-8-bom" | "utf8-bom" => Some(Encodage::Utf8Bom),
            "cp1252" | "windows-1252" => Some(Encodage::Cp1252),
            _ => None,
        }
    }
}

/// Le format d'activation d'un jeu (base FERMÉE).
#[derive(Debug, Clone, PartialEq)]
pub enum Format {
    IniListe { section: String, cle: String },
    ListeTexte { prefixe_actif: String, encodage: Encodage },
    Aucun,
}

fn refus_format() -> Erreur {
    Erreur::Refus("Ce jeu active ses mods d'une façon que Frogtend ne connaît pas encore : le mod n'est pas posé.".into())
}

/// Un texte sans fin de ligne, sans caractère de contrôle, pas démesuré.
fn texte_sur(s: &str) -> bool {
    s.len() <= TEXTE_MAX && !s.chars().any(|c| c.is_control())
}

/// ASCII imprimable seulement.
fn ascii_sur(s: &str) -> bool {
    s.len() <= TEXTE_MAX && s.bytes().all(|b| (0x20..0x7f).contains(&b))
}

impl Format {
    /// Depuis la forme 1.62 : `{"format": "ini_liste", "section", "cle"}`, `{"format": "liste_texte", "prefixe_actif",
    /// "encodage"}` ou `{"format": "aucun"}` (aussi `"aucun"` seul). Tout le reste : REFUSÉ (jamais deviné).
    pub fn depuis(v: &Value) -> Resultat<Self> {
        let nom = v.as_str().or_else(|| v["format"].as_str()).ok_or_else(refus_format)?;
        let texte = |k: &str| v[k].as_str().map(str::to_string);
        match nom.trim() {
            "aucun" => Ok(Format::Aucun),
            "ini_liste" => {
                let (section, cle) = (texte("section").ok_or_else(refus_format)?, texte("cle").ok_or_else(refus_format)?);
                let section_ok = ascii_sur(&section) && !section.trim().is_empty() && !section.contains(['[', ']']);
                let cle_ok = ascii_sur(&cle) && !cle.trim().is_empty() && !cle.contains(['=', '[', ']', ';']);
                if !section_ok || !cle_ok {
                    return Err(refus_format());
                }
                Ok(Format::IniListe { section: section.trim().into(), cle: cle.trim().into() })
            }
            "liste_texte" => {
                let prefixe_actif = texte("prefixe_actif").unwrap_or_default();
                let encodage = texte("encodage").as_deref().and_then(Encodage::depuis).ok_or_else(refus_format)?;
                if !texte_sur(&prefixe_actif) {
                    return Err(refus_format());
                }
                Ok(Format::ListeTexte { prefixe_actif, encodage })
            }
            _ => Err(refus_format()),
        }
    }

    pub fn nom(&self) -> &'static str {
        match self {
            Format::IniListe { .. } => "ini_liste",
            Format::ListeTexte { .. } => "liste_texte",
            Format::Aucun => "aucun",
        }
    }
}

/// Ce que Frogtend a écrit pour activer un mod (noté dans son manifeste).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivationPosee {
    /// La racine du fichier (`jeu` ou `documents_my_games`) et son chemin relatif à elle (séparateur `/`).
    pub racine: String,
    pub chemin: String,
    /// `ini_liste` ou `liste_texte`.
    pub format: String,
    #[serde(default)]
    pub section: Option<String>,
    pub encodage: Encodage,
    /// La ligne ajoutée, telle qu'écrite (sans fin de ligne).
    pub ligne: String,
    /// Faux : la ligne y était déjà (rien n'a été écrit, rien ne sera retiré).
    pub ajoutee: bool,
    /// La section `[…]` a été ajoutée avec la ligne.
    #[serde(default)]
    pub section_ajoutee: bool,
    /// Le fichier n'existait pas : Frogtend l'a créé.
    #[serde(default)]
    pub cree: bool,
    pub sha256_avant: Option<String>,
    pub sha256_apres: String,
}

/// Le résultat (pur) d'un ajout.
#[derive(Debug, Clone, PartialEq)]
pub struct Ajout {
    pub octets: Vec<u8>,
    pub ligne: String,
    pub ajoutee: bool,
    pub section_ajoutee: bool,
}

const BOM: &[u8] = b"\xef\xbb\xbf";

/// Windows-1252 : 0x80 à 0x9F (les cinq trous gardés tels quels, comme Windows).
const CP1252_80: [char; 32] = [
    '\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}', '\u{8f}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}', '\u{17e}', '\u{178}',
];

/// Une ligne de Frogtend encodée comme le fichier ; `None` : pas représentable (le mod est refusé).
fn encoder(ligne: &str, e: Encodage) -> Option<Vec<u8>> {
    match e {
        Encodage::Utf8 | Encodage::Utf8Bom => Some(ligne.as_bytes().to_vec()),
        Encodage::Ascii => ascii_sur(ligne).then(|| ligne.as_bytes().to_vec()),
        Encodage::Cp1252 => ligne
            .chars()
            .map(|c| match c as u32 {
                0..=0x7f | 0xa0..=0xff => Some(c as u32 as u8),
                _ => CP1252_80.iter().position(|x| *x == c).map(|i| 0x80 + i as u8),
            })
            .collect(),
    }
}

/// Le contenu sans son BOM UTF-8 (s'il en a un), et sa longueur.
fn sans_bom(o: &[u8]) -> (&[u8], usize) {
    if o.starts_with(BOM) {
        (&o[3..], 3)
    } else {
        (o, 0)
    }
}

/// Le fichier est-il lisible dans l'encodage annoncé ? (UTF-16 : jamais ; UTF-8 : valide ; cp1252/ASCII : tout octet.)
fn lisible(o: &[u8], e: Encodage) -> bool {
    if o.starts_with(b"\xff\xfe") || o.starts_with(b"\xfe\xff") {
        return false;
    }
    match e {
        Encodage::Utf8 | Encodage::Utf8Bom => std::str::from_utf8(sans_bom(o).0).is_ok(),
        Encodage::Cp1252 | Encodage::Ascii => true,
    }
}

/// La fin de ligne du fichier (la première rencontrée) ; un fichier sans ligne : CRLF (Windows).
fn fin_de_ligne(o: &[u8]) -> &'static [u8] {
    match o.iter().position(|b| *b == b'\n') {
        Some(i) if i > 0 && o[i - 1] == b'\r' => b"\r\n",
        Some(_) => b"\n",
        None => b"\r\n",
    }
}

/// Les lignes : (début, fin du texte, fin avec sa fin de ligne).
fn lignes(o: &[u8], debut: usize) -> Vec<(usize, usize, usize)> {
    let mut l = Vec::new();
    let mut i = debut;
    while i < o.len() {
        let fin_texte = o[i..].iter().position(|b| *b == b'\n').map(|k| i + k).unwrap_or(o.len());
        let suivante = if fin_texte < o.len() { fin_texte + 1 } else { fin_texte };
        let texte = if fin_texte > i && o[fin_texte - 1] == b'\r' && fin_texte < o.len() { fin_texte - 1 } else { fin_texte };
        l.push((i, texte, suivante));
        i = suivante;
    }
    l
}

fn egal(a: &[u8], b: &[u8]) -> bool {
    a.trim_ascii().eq_ignore_ascii_case(b.trim_ascii())
}

/// Une ligne `[section]` ?
fn est_section(t: &[u8]) -> bool {
    let t = t.trim_ascii();
    t.first() == Some(&b'[') && t.last() == Some(&b']')
}

/// L'étendue d'une section : (ligne d'en-tête, première ligne après la section).
fn trouver_section(o: &[u8], l: &[(usize, usize, usize)], section: &str) -> Option<(usize, usize)> {
    let entete = format!("[{section}]");
    let i = l.iter().position(|(d, f, _)| egal(&o[*d..*f], entete.as_bytes()))?;
    let fin = l.iter().skip(i + 1).position(|(d, f, _)| est_section(&o[*d..*f])).map(|k| i + 1 + k).unwrap_or(l.len());
    Some((i, fin))
}

/// Insère `morceau` (lignes complètes, chacune avec sa fin) à `pos` ; si `pos` suit une dernière ligne sans fin, une fin
/// est d'abord ajoutée.
fn inserer(o: &[u8], pos: usize, morceau: &[u8], eol: &[u8]) -> Vec<u8> {
    let mut r = Vec::with_capacity(o.len() + morceau.len() + 2);
    r.extend_from_slice(&o[..pos]);
    let (corps, debut) = sans_bom(&r);
    if !corps.is_empty() && pos == o.len() && !o.ends_with(b"\n") && r.len() > debut {
        r.extend_from_slice(eol);
    }
    r.extend_from_slice(morceau);
    r.extend_from_slice(&o[pos..]);
    r
}

/// Calcule le fichier avec la ligne de Frogtend (`avant` : `None` si le fichier n'existe pas). Pur : rien n'est écrit.
pub fn ajouter(avant: Option<&[u8]>, format: &Format, valeur: &str) -> Resultat<Ajout> {
    let refus_valeur = || Erreur::Refus("La valeur d'activation de ce mod n'est pas valable : le mod n'est pas posé.".into());
    let refus_encodage = || Erreur::Refus("Le fichier d'activation des mods de ce jeu n'a pas l'encodage attendu : le mod n'est pas posé.".into());
    if valeur.trim().is_empty() || !texte_sur(valeur) {
        return Err(refus_valeur());
    }
    let vide: &[u8] = b"";
    let o = avant.unwrap_or(vide);
    let nouveau = avant.is_none_or(|a| a.is_empty());
    let eol = fin_de_ligne(o);
    match format {
        Format::Aucun => Ok(Ajout { octets: o.to_vec(), ligne: String::new(), ajoutee: false, section_ajoutee: false }),
        Format::ListeTexte { prefixe_actif, encodage } => {
            if !lisible(o, *encodage) {
                return Err(refus_encodage());
            }
            let ligne = format!("{prefixe_actif}{valeur}");
            let octets_ligne = encoder(&ligne, *encodage).ok_or_else(refus_valeur)?;
            let debut = sans_bom(o).1;
            let l = lignes(o, debut);
            if l.iter().any(|(d, f, _)| egal(&o[*d..*f], &octets_ligne)) {
                return Ok(Ajout { octets: o.to_vec(), ligne, ajoutee: false, section_ajoutee: false });
            }
            let mut morceau = octets_ligne;
            morceau.extend_from_slice(eol);
            let mut base = o.to_vec();
            if nouveau && *encodage == Encodage::Utf8Bom && !o.starts_with(BOM) {
                base = [BOM, o].concat();
            }
            let pos = base.len();
            Ok(Ajout { octets: inserer(&base, pos, &morceau, eol), ligne, ajoutee: true, section_ajoutee: false })
        }
        Format::IniListe { section, cle } => {
            if !ascii_sur(valeur) || valeur.contains(['\r', '\n']) {
                return Err(refus_valeur());
            }
            if o.starts_with(b"\xff\xfe") || o.starts_with(b"\xfe\xff") {
                return Err(refus_encodage());
            }
            let ligne = format!("{cle}={valeur}");
            let debut = sans_bom(o).1;
            let l = lignes(o, debut);
            let mut morceau = ligne.as_bytes().to_vec();
            morceau.extend_from_slice(eol);
            match trouver_section(o, &l, section) {
                Some((entete, fin)) => {
                    let deja = l[entete + 1..fin].iter().any(|(d, f, _)| match o[*d..*f].iter().position(|b| *b == b'=') {
                        Some(k) => egal(&o[*d..*d + k], cle.as_bytes()) && egal(&o[*d + k + 1..*f], valeur.as_bytes()),
                        None => false,
                    });
                    if deja {
                        return Ok(Ajout { octets: o.to_vec(), ligne, ajoutee: false, section_ajoutee: false });
                    }
                    // Après la dernière ligne non vide de la section (ses lignes vides de fin restent après).
                    let derniere = (entete..fin).rev().find(|i| !o[l[*i].0..l[*i].1].trim_ascii().is_empty()).unwrap_or(entete);
                    let pos = l[derniere].2;
                    Ok(Ajout { octets: inserer(o, pos, &morceau, eol), ligne, ajoutee: true, section_ajoutee: false })
                }
                None => {
                    let mut bloc = format!("[{section}]").into_bytes();
                    bloc.extend_from_slice(eol);
                    bloc.extend_from_slice(&morceau);
                    Ok(Ajout { octets: inserer(o, o.len(), &bloc, eol), ligne, ajoutee: true, section_ajoutee: true })
                }
            }
        }
    }
}

/// Retire la ligne de Frogtend d'un fichier CHANGÉ depuis (pur) ; `None` : ligne introuvable (rien n'est touché).
pub fn retirer(o: &[u8], a: &ActivationPosee) -> Option<Vec<u8>> {
    if !a.ajoutee {
        return Some(o.to_vec());
    }
    let octets_ligne = encoder(&a.ligne, a.encodage)?;
    let l = lignes(o, sans_bom(o).1);
    let (de, a_) = match (&a.section, a.format.as_str()) {
        (Some(s), "ini_liste") => {
            let (e, f) = trouver_section(o, &l, s)?;
            (e + 1, f)
        }
        _ => (0, l.len()),
    };
    let i = (de..a_).find(|i| egal(&o[l[*i].0..l[*i].1], &octets_ligne))?;
    let (d, _, s) = l[i];
    let mut r = o.to_vec();
    if s == o.len() && !o.ends_with(b"\n") && i > 0 {
        // La dernière ligne, sans fin : la fin de la ligne d'avant part avec elle.
        r.drain(l[i - 1].1..s);
    } else {
        r.drain(d..s);
    }
    // La section ajoutée par Frogtend, redevenue vide : retirée aussi.
    if let (true, Some(s)) = (a.section_ajoutee, &a.section) {
        let l2 = lignes(&r, sans_bom(&r).1);
        if let Some((e, f)) = trouver_section(&r, &l2, s) {
            if l2[e + 1..f].iter().all(|(d, f, _)| r[*d..*f].trim_ascii().is_empty()) {
                let (d, _, s) = l2[e];
                let fin = l2.get(f.saturating_sub(1)).map(|x| x.2).filter(|_| f > e + 1).unwrap_or(s);
                r.drain(d..fin.max(s));
            }
        }
    }
    Some(r)
}

fn lire_plafonne(f: &Path) -> Resultat<Option<Vec<u8>>> {
    match std::fs::symlink_metadata(f) {
        Err(_) => Ok(None),
        Ok(m) if !m.is_file() => Err(Erreur::Refus("Le fichier d'activation des mods n'est pas un fichier ordinaire : rien n'est touché.".into())),
        Ok(m) if m.len() > FICHIER_MAX => Err(Erreur::Refus("Le fichier d'activation des mods est démesuré : rien n'est touché.".into())),
        Ok(m) if crate::nuage_steam::en_ligne_seulement(&m) => {
            Err(Erreur::Refus("Le fichier d'activation des mods est « en ligne seulement » (OneDrive) : Frogtend ne le télécharge pas. Rien n'est touché.".into()))
        }
        Ok(_) => Ok(Some(std::fs::read(f)?)),
    }
}

fn sha(o: &[u8]) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(o))
}

/// Écrit `o` seulement si le fichier est TOUJOURS tel qu'il a été lu (`sha256_avant` ; `None` : il n'existait pas) :
/// le jeu ou la personne a pu le changer entre la lecture et l'écriture. Sinon, refusé sans rien toucher.
pub fn ecrire_si_inchange(f: &Path, o: &[u8], sha256_avant: Option<&str>) -> Resultat<()> {
    let actuel = lire_plafonne(f)?.map(|x| sha(&x));
    if actuel.as_deref() != sha256_avant {
        return Err(Erreur::Refus("Le fichier d'activation des mods a changé pendant la pose (le jeu est-il ouvert ?) : rien n'y est écrit.".into()));
    }
    ecrire(f, o)
}

/// Écrit sous un nom provisoire puis renomme (jamais un fichier à moitié écrit). Refusé : un fichier à plusieurs liens
/// (lien dur : l'écrire changerait aussi l'autre) ou en lecture seule (son attribut ne survivrait pas au renommage).
/// Les autres attributs (caché, système) ne sont PAS reportés sur le nouveau fichier.
pub fn ecrire(f: &Path, o: &[u8]) -> Resultat<()> {
    if crate::mods_vortex::liens(f).is_some_and(|n| n >= 2) {
        return Err(Erreur::Refus("Le fichier d'activation des mods est partagé avec un autre dossier (lien dur) : Frogtend n'y touche pas.".into()));
    }
    if std::fs::metadata(f).is_ok_and(|m| m.permissions().readonly()) {
        return Err(Erreur::Refus("Le fichier d'activation des mods est en lecture seule : Frogtend n'y touche pas.".into()));
    }
    let tmp = std::path::PathBuf::from(format!("{}.frogtend-tmp", f.to_string_lossy()));
    std::fs::write(&tmp, o)?;
    std::fs::rename(&tmp, f).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(())
}

/// Active : copie le fichier dans `copie` (vérifiée) AVANT de le modifier, puis écrit la ligne. Le dossier du fichier
/// doit exister (jamais une arborescence inventée). `racine`/`chemin` : notés tels quels dans le manifeste.
pub fn appliquer(fichier: &Path, copie: &Path, racine: &str, chemin: &str, format: &Format, valeur: &str) -> Resultat<Option<ActivationPosee>> {
    match preparer(fichier, copie, racine, chemin, format, valeur)? {
        Some((p, octets)) => {
            if p.ajoutee {
                ecrire_si_inchange(fichier, &octets, p.sha256_avant.as_deref())?;
            }
            Ok(Some(p))
        }
        None => Ok(None),
    }
}

/// La première moitié d'`appliquer` (la pose d'un mod note l'activation dans son manifeste ENTRE les deux) : lit le
/// fichier, calcule la ligne, copie le fichier à l'abri (vérifiée) ; rend ce qui sera noté et les octets à écrire.
/// Rien n'est modifié.
pub fn preparer(fichier: &Path, copie: &Path, racine: &str, chemin: &str, format: &Format, valeur: &str) -> Resultat<Option<(ActivationPosee, Vec<u8>)>> {
    if *format == Format::Aucun {
        return Ok(None);
    }
    if !fichier.parent().is_some_and(Path::is_dir) {
        return Err(Erreur::Refus("Le dossier du fichier d'activation des mods n'existe pas encore (lance le jeu une fois) : le mod n'est pas posé.".into()));
    }
    let avant = lire_plafonne(fichier)?;
    let ajout = ajouter(avant.as_deref(), format, valeur)?;
    let (section, encodage) = match format {
        Format::IniListe { section, .. } => (Some(section.clone()), Encodage::Ascii),
        Format::ListeTexte { encodage, .. } => (None, *encodage),
        Format::Aucun => (None, Encodage::Ascii),
    };
    let posee = ActivationPosee {
        racine: racine.into(),
        chemin: chemin.into(),
        format: format.nom().into(),
        section,
        encodage,
        ligne: ajout.ligne.clone(),
        ajoutee: ajout.ajoutee,
        section_ajoutee: ajout.section_ajoutee,
        cree: avant.is_none() && ajout.ajoutee,
        sha256_avant: avant.as_deref().map(sha),
        sha256_apres: sha(&ajout.octets),
    };
    if !ajout.ajoutee {
        return Ok(Some((posee, ajout.octets)));
    }
    if let Some(a) = &avant {
        if let Some(p) = copie.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(copie, a)?;
        if std::fs::read(copie).map(|o| sha(&o)).ok() != posee.sha256_avant {
            return Err(Erreur::Disque("La copie du fichier d'activation a échoué : rien n'est touché.".into()));
        }
    }
    Ok(Some((posee, ajout.octets)))
}

/// Retire l'activation : fichier inchangé depuis → remis depuis la copie (ou retiré s'il avait été créé) ; changé →
/// seule la ligne de Frogtend part (reste du fichier intact). Rend `false` si la ligne est introuvable (rien touché).
pub fn defaire(fichier: &Path, copie: &Path, a: &ActivationPosee) -> Resultat<bool> {
    if !a.ajoutee {
        return Ok(true);
    }
    let Some(actuel) = lire_plafonne(fichier)? else { return Ok(false) };
    if sha(&actuel) == a.sha256_apres {
        if a.cree {
            std::fs::remove_file(fichier)?;
            return Ok(true);
        }
        let origine = std::fs::read(copie).map_err(|_| Erreur::Disque("La copie du fichier d'activation n'est plus là : rien n'est retiré.".into()))?;
        if Some(sha(&origine)) != a.sha256_avant {
            return Err(Erreur::Disque("La copie du fichier d'activation a changé : rien n'est retiré.".into()));
        }
        ecrire(fichier, &origine)?;
        return Ok(true);
    }
    match retirer(&actuel, a) {
        Some(o) => {
            ecrire(fichier, &o)?;
            Ok(true)
        }
        None => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ini(section: &str, cle: &str) -> Format {
        Format::IniListe { section: section.into(), cle: cle.into() }
    }

    #[test]
    fn les_formats_se_lisent_et_un_inconnu_est_refuse() {
        assert_eq!(Format::depuis(&json!({"format": "ini_liste", "section": "Engine.XComModOptions", "cle": "ActiveMods"})).unwrap(), ini("Engine.XComModOptions", "ActiveMods"));
        assert_eq!(
            Format::depuis(&json!({"format": "liste_texte", "prefixe_actif": "*", "encodage": "cp1252"})).unwrap(),
            Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Cp1252 }
        );
        assert_eq!(Format::depuis(&json!("aucun")).unwrap(), Format::Aucun);
        for faux in [json!({"format": "xml"}), json!({"format": "liste_texte", "encodage": "utf-16"}), json!({"format": "ini_liste", "section": "a]b", "cle": "k"}), json!({}), json!(3)] {
            assert!(matches!(Format::depuis(&faux), Err(Erreur::Refus(_))), "{faux}");
        }
    }

    #[test]
    fn une_ligne_ini_s_ajoute_dans_sa_section_en_gardant_les_fins_de_ligne() {
        let avant = b"[Engine.XComModOptions]\r\nActiveMods=Ancien\r\n\r\n[Autre]\r\nx=1\r\n";
        let a = ajouter(Some(avant), &ini("Engine.XComModOptions", "ActiveMods"), "MonMod").unwrap();
        assert_eq!(a.octets, b"[Engine.XComModOptions]\r\nActiveMods=Ancien\r\nActiveMods=MonMod\r\n\r\n[Autre]\r\nx=1\r\n");
        assert!(a.ajoutee && !a.section_ajoutee);
        // Déjà là (casse et espaces près) : rien n'est ajouté.
        let deja = ajouter(Some(&a.octets), &ini("engine.xcommodoptions", "activemods"), "monmod").unwrap();
        assert!(!deja.ajoutee && deja.octets == a.octets);
        // Section absente, fichier en LF sans fin à la dernière ligne : section ajoutée en LF.
        let b = ajouter(Some(b"[A]\nx=1"), &ini("Engine.XComModOptions", "ActiveMods"), "M").unwrap();
        assert_eq!(b.octets, b"[A]\nx=1\n[Engine.XComModOptions]\nActiveMods=M\n");
        assert!(b.section_ajoutee);
        // Une valeur non ASCII ou avec un saut de ligne : refusée.
        assert!(ajouter(Some(avant), &ini("S", "K"), "Modé").is_err());
        assert!(ajouter(Some(avant), &ini("S", "K"), "a\nb").is_err());
        // UTF-16 : refusé (jamais réécrit).
        assert!(ajouter(Some(b"\xff\xfe[\x00"), &ini("S", "K"), "v").is_err());
    }

    #[test]
    fn une_liste_texte_garde_son_encodage_et_son_bom() {
        let lt = |e| Format::ListeTexte { prefixe_actif: "*".into(), encodage: e };
        // cp1252 : « é » devient 0xE9, « € » 0x80 ; le reste du fichier intact.
        let avant = b"# Liste\r\n*Base.esm\r\n";
        let a = ajouter(Some(avant), &lt(Encodage::Cp1252), "Été €.esp").unwrap();
        assert_eq!(a.octets, b"# Liste\r\n*Base.esm\r\n*\xc9t\xe9 \x80.esp\r\n");
        // Un caractère hors de cp1252 : refusé.
        assert!(ajouter(Some(avant), &lt(Encodage::Cp1252), "日本.esp").is_err());
        // UTF-8 avec BOM : le BOM reste, la ligne en UTF-8.
        let b = ajouter(Some(b"\xef\xbb\xbf*A.esp"), &lt(Encodage::Utf8Bom), "É.esp").unwrap();
        assert_eq!(b.octets, "\u{feff}*A.esp\r\n*É.esp\r\n".as_bytes());
        // Fichier neuf en utf-8-bom : le BOM est écrit ; en utf-8 : pas de BOM.
        assert_eq!(ajouter(None, &lt(Encodage::Utf8Bom), "A.esp").unwrap().octets, b"\xef\xbb\xbf*A.esp\r\n");
        assert_eq!(ajouter(None, &lt(Encodage::Utf8), "A.esp").unwrap().octets, b"*A.esp\r\n");
        // Un fichier annoncé UTF-8 qui n'en est pas : refusé.
        assert!(ajouter(Some(b"*\xe9.esp\r\n"), &lt(Encodage::Utf8), "A.esp").is_err());
    }

    #[test]
    fn retirer_ne_retire_que_la_ligne_de_frogtend() {
        let f = ini("S", "K");
        let avant: &[u8] = b"[S]\r\nK=A\r\n[T]\r\nK=MonMod\r\n";
        let a = ajouter(Some(avant), &f, "MonMod").unwrap();
        let posee = ActivationPosee {
            racine: "jeu".into(),
            chemin: "x.ini".into(),
            format: "ini_liste".into(),
            section: Some("S".into()),
            encodage: Encodage::Ascii,
            ligne: a.ligne.clone(),
            ajoutee: true,
            section_ajoutee: false,
            cree: false,
            sha256_avant: None,
            sha256_apres: String::new(),
        };
        // La personne a ajouté une ligne ailleurs : seule celle de [S] part, celle de [T] (identique) reste.
        let mut change = a.octets.clone();
        change.extend_from_slice(b"Z=1\r\n");
        assert_eq!(retirer(&change, &posee).unwrap(), [avant, b"Z=1\r\n"].concat());
        // Introuvable : rien.
        assert_eq!(retirer(avant, &posee), None);
        // Une section ajoutée par Frogtend : retirée avec la ligne si elle est redevenue vide.
        let b = ajouter(Some(b"[A]\nx=1\n"), &f, "M").unwrap();
        let p2 = ActivationPosee { section_ajoutee: true, ligne: b.ligne.clone(), ..posee.clone() };
        let mut change = b.octets.clone();
        change.splice(0..0, b"; note\n".iter().copied());
        assert_eq!(retirer(&change, &p2).unwrap(), b"; note\n[A]\nx=1\n");
    }

    #[test]
    fn appliquer_puis_defaire_rend_le_fichier_octet_par_octet() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("plugins.txt");
        let copie = d.path().join("garde").join("activation.avant");
        let avant = b"# Liste\r\n*Base.esm".to_vec();
        std::fs::write(&f, &avant).unwrap();
        let fmt = Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Cp1252 };
        let p = appliquer(&f, &copie, "jeu", "plugins.txt", &fmt, "Mon.esp").unwrap().unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Base.esm\r\n*Mon.esp\r\n");
        assert_eq!(std::fs::read(&copie).unwrap(), avant, "copié AVANT");
        assert!(defaire(&f, &copie, &p).unwrap());
        assert_eq!(std::fs::read(&f).unwrap(), avant, "remis octet par octet (fin de ligne finale absente comprise)");
        // Changé depuis par la personne : seule la ligne part, son ajout reste.
        let p = appliquer(&f, &copie, "jeu", "plugins.txt", &fmt, "Mon.esp").unwrap().unwrap();
        let mut o = std::fs::read(&f).unwrap();
        o.extend_from_slice(b"*Autre.esp\r\n");
        std::fs::write(&f, &o).unwrap();
        assert!(defaire(&f, &copie, &p).unwrap());
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Base.esm\r\n*Autre.esp\r\n");
        // Fichier créé par Frogtend, inchangé : retiré.
        let neuf = d.path().join("neuf.txt");
        let p = appliquer(&neuf, &d.path().join("c2"), "jeu", "neuf.txt", &fmt, "A.esp").unwrap().unwrap();
        assert!(p.cree && neuf.exists());
        assert!(defaire(&neuf, &d.path().join("c2"), &p).unwrap());
        assert!(!neuf.exists());
        // Changé entre la lecture et l'écriture (le jeu, la personne) : refusé, rien n'est écrit.
        let (p, octets) = preparer(&f, &copie, "jeu", "plugins.txt", &fmt, "B.esp").unwrap().unwrap();
        std::fs::write(&f, b"change entre-temps").unwrap();
        assert!(ecrire_si_inchange(&f, &octets, p.sha256_avant.as_deref()).is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"change entre-temps");
        // Un lien dur : refusé (l'écrire changerait aussi l'autre fichier).
        let autre = d.path().join("autre.txt");
        std::fs::hard_link(&f, &autre).unwrap();
        assert!(appliquer(&f, &copie, "jeu", "plugins.txt", &fmt, "C.esp").is_err());
        assert_eq!(std::fs::read(&autre).unwrap(), b"change entre-temps");
        std::fs::remove_file(&autre).unwrap();
        // Dossier absent : refusé ; format « aucun » : rien.
        assert!(appliquer(&d.path().join("absent").join("x.ini"), &copie, "jeu", "absent/x.ini", &ini("S", "K"), "v").is_err());
        assert_eq!(appliquer(&f, &copie, "jeu", "plugins.txt", &Format::Aucun, "v").unwrap(), None);
    }
}
