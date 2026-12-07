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
//! M2c (04/12) : forme confirmée par les exemples réels (`activation` À PLAT, plusieurs valeurs par mod) ; pas encore
//! branché à l'interface.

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
    /// M2c (contrat 1.62 : une action `activer` par valeur) : les lignes AJOUTÉES par Frogtend, telles qu'écrites (sans
    /// fin de ligne), dans l'ordre ; une valeur déjà présente n'y est pas (elle ne sera jamais retirée). Un manifeste
    /// écrit avant (une seule `ligne`, en chaîne) se relit aussi.
    #[serde(alias = "ligne", deserialize_with = "une_ou_plusieurs")]
    pub lignes: Vec<String>,
    /// Faux : toutes les lignes y étaient déjà (rien n'a été écrit, rien ne sera retiré).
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

/// `lignes` : une liste, ou une seule chaîne (l'ancienne forme `ligne` ; vide : aucune).
fn une_ou_plusieurs<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Forme {
        Une(String),
        Plusieurs(Vec<String>),
    }
    Ok(match Forme::deserialize(d)? {
        Forme::Une(s) if s.is_empty() => Vec::new(),
        Forme::Une(s) => vec![s],
        Forme::Plusieurs(l) => l,
    })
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
            // M2c : l'encodage UTF-8 d'un plugins.txt n'est pas confirmé (savoir `a_confirmer`) : une valeur non ASCII
            // n'y est jamais écrite.
            if *encodage == Encodage::Utf8 && !valeur.is_ascii() {
                return Err(Erreur::Refus("Le nom de ce mod n'est pas en caractères simples, et l'encodage de la liste des mods du jeu n'est pas confirmé : le mod n'est pas posé.".into()));
            }
            let ligne = format!("{prefixe_actif}{valeur}");
            let octets_ligne = encoder(&ligne, *encodage).ok_or_else(refus_valeur)?;
            let debut = sans_bom(o).1;
            let l = lignes(o, debut);
            if l.iter().any(|(d, f, _)| egal(&o[*d..*f], &octets_ligne)) {
                return Ok(Ajout { octets: o.to_vec(), ligne, ajoutee: false, section_ajoutee: false });
            }
            // M2c : la valeur déjà là SANS le préfixe actif = désactivée par la personne (ou un autre outil). Sa ligne
            // n'est jamais réécrite : refusé, et dit.
            if !prefixe_actif.is_empty() {
                let nue = encoder(valeur, *encodage).ok_or_else(refus_valeur)?;
                if l.iter().any(|(d, f, _)| egal(&o[*d..*f], &nue)) {
                    return Err(Erreur::Refus(format!(
                        "« {valeur} » est déjà dans la liste des mods du jeu, mais désactivé (par toi ou un autre outil) : Frogtend ne réécrit pas ta ligne. Réactive-le toi-même si tu le veux ; le mod n'est pas posé."
                    )));
                }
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
                    // M2c : `;cle=valeur` (ou `#`) dans la section = désactivé par la personne : jamais réécrit, refusé.
                    let commentee = l[entete + 1..fin].iter().any(|(d, f, _)| {
                        let t = o[*d..*f].trim_ascii();
                        let Some(reste) = t.strip_prefix(b";").or_else(|| t.strip_prefix(b"#")) else { return false };
                        let reste = reste.trim_ascii_start();
                        let reste = reste.strip_prefix(b";").unwrap_or(reste);
                        match reste.iter().position(|b| *b == b'=') {
                            Some(k) => egal(&reste[..k], cle.as_bytes()) && egal(&reste[k + 1..], valeur.as_bytes()),
                            None => false,
                        }
                    });
                    if commentee {
                        return Err(Erreur::Refus(format!(
                            "« {valeur} » est déjà dans la liste des mods du jeu, mais désactivé (ligne mise en commentaire) : Frogtend ne réécrit pas ta ligne. Le mod n'est pas posé."
                        )));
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

/// Retire les lignes de Frogtend d'un fichier CHANGÉ depuis (pur), une à une, en mémoire : celles ENCORE présentes
/// partent ; rend le contenu et les lignes introuvables (retirées par la personne ou le jeu : rien d'autre n'est touché).
pub fn retirer(o: &[u8], a: &ActivationPosee) -> (Vec<u8>, Vec<String>) {
    let mut r = o.to_vec();
    let mut absentes = Vec::new();
    if !a.ajoutee {
        return (r, absentes);
    }
    for ligne in &a.lignes {
        match retirer_ligne(&r, a, ligne) {
            Some(x) => r = x,
            None => absentes.push(ligne.clone()),
        }
    }
    (r, absentes)
}

/// Retire UNE ligne de Frogtend (et la section qu'il avait ajoutée, redevenue vide).
fn retirer_ligne(o: &[u8], a: &ActivationPosee, ligne: &str) -> Option<Vec<u8>> {
    let octets_ligne = encoder(ligne, a.encodage)?;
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

/// Le chemin du fichier tel qu'il existe dans son dossier (même nom sans tenir compte des majuscules, comme Windows) ;
/// absent, ou plusieurs candidats : `f` tel quel.
pub fn nom_reel(f: &Path) -> std::path::PathBuf {
    let (Some(dossier), Some(nom)) = (f.parent(), f.file_name().map(|n| n.to_string_lossy().to_lowercase())) else { return f.to_path_buf() };
    let memes: Vec<std::path::PathBuf> = std::fs::read_dir(dossier)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().to_lowercase() == nom)
        .map(|e| e.path())
        .collect();
    match memes.as_slice() {
        [un] => un.clone(),
        _ => f.to_path_buf(),
    }
}

/// Écrit sous un nom provisoire puis renomme (jamais un fichier à moitié écrit). Refusé : un fichier à plusieurs liens
/// (lien dur : l'écrire changerait aussi l'autre) ou en lecture seule (son attribut ne survivrait pas au renommage).
/// Les autres attributs (caché, système) ne sont PAS reportés sur le nouveau fichier.
pub fn ecrire(f: &Path, o: &[u8]) -> Resultat<()> {
    // Contrat 1.66 (relevé réel : `Plugins.txt` chez Skyrim SE Epic, le savoir dit `plugins.txt`) : le fichier garde
    // son NOM RÉEL, majuscules comprises — jamais renommé par l'écriture.
    let reel = nom_reel(f);
    let f = reel.as_path();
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
pub fn appliquer<S: AsRef<str>>(fichier: &Path, copie: &Path, racine: &str, chemin: &str, format: &Format, valeurs: &[S]) -> Resultat<Option<ActivationPosee>> {
    match preparer(fichier, copie, racine, chemin, format, valeurs)? {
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
/// fichier, calcule les lignes (M2c : plusieurs valeurs, `ajouter` enchaîné EN MÉMOIRE), copie le fichier à l'abri
/// UNE fois (vérifiée) ; rend ce qui sera noté et les octets à écrire (en UNE écriture). Rien n'est modifié.
pub fn preparer<S: AsRef<str>>(fichier: &Path, copie: &Path, racine: &str, chemin: &str, format: &Format, valeurs: &[S]) -> Resultat<Option<(ActivationPosee, Vec<u8>)>> {
    if *format == Format::Aucun {
        return Ok(None);
    }
    if valeurs.is_empty() {
        return Err(Erreur::Refus("La valeur d'activation de ce mod n'est pas valable : le mod n'est pas posé.".into()));
    }
    if !fichier.parent().is_some_and(Path::is_dir) {
        return Err(Erreur::Refus("Le dossier du fichier d'activation des mods n'existe pas encore (lance le jeu une fois) : le mod n'est pas posé.".into()));
    }
    let avant = lire_plafonne(fichier)?;
    let mut courant: Option<Vec<u8>> = avant.clone();
    let mut lignes_ajoutees = Vec::new();
    let mut section_ajoutee = false;
    for v in valeurs {
        let a = ajouter(courant.as_deref(), format, v.as_ref())?;
        if a.ajoutee {
            lignes_ajoutees.push(a.ligne);
            section_ajoutee |= a.section_ajoutee;
        }
        courant = Some(a.octets);
    }
    let ajout = Ajout { octets: courant.unwrap_or_default(), ligne: String::new(), ajoutee: !lignes_ajoutees.is_empty(), section_ajoutee };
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
        lignes: lignes_ajoutees,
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
/// seules les lignes de Frogtend ENCORE présentes partent (reste du fichier intact). Rend les lignes de Frogtend
/// introuvables (vide : tout est retiré) ; le fichier absent : toutes, rien n'est touché.
pub fn defaire(fichier: &Path, copie: &Path, a: &ActivationPosee) -> Resultat<Vec<String>> {
    if !a.ajoutee {
        return Ok(Vec::new());
    }
    let Some(actuel) = lire_plafonne(fichier)? else { return Ok(a.lignes.clone()) };
    if sha(&actuel) == a.sha256_apres {
        if a.cree {
            std::fs::remove_file(fichier)?;
            return Ok(Vec::new());
        }
        let origine = std::fs::read(copie).map_err(|_| Erreur::Disque("La copie du fichier d'activation n'est plus là : rien n'est retiré.".into()))?;
        if Some(sha(&origine)) != a.sha256_avant {
            return Err(Erreur::Disque("La copie du fichier d'activation a changé : rien n'est retiré.".into()));
        }
        ecrire(fichier, &origine)?;
        return Ok(Vec::new());
    }
    let (o, absentes) = retirer(&actuel, a);
    if o != actuel {
        // Comme à la pose : écrit seulement si le fichier n'a pas changé depuis sa lecture (le jeu ouvert entre-temps).
        ecrire_si_inchange(fichier, &o, Some(&sha(&actuel)))?;
    }
    Ok(absentes)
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

    /// Contrat 1.66 (relevé réel : `AppData\Local\Skyrim Special Edition EPIC\Plugins.txt`, le savoir dit `plugins.txt`) :
    /// l'activation écrit dans le fichier existant et lui garde son NOM RÉEL, majuscule comprise.
    #[test]
    fn le_fichier_d_activation_garde_son_nom_reel() {
        let d = tempfile::tempdir().unwrap();
        let reel = d.path().join("Plugins.txt");
        std::fs::write(&reel, b"# This file is used by the game to keep track of your downloaded content.\n# Please do not modify this file.\n").unwrap();
        let fmt = Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Utf8 };
        let p = appliquer(&d.path().join("plugins.txt"), &d.path().join("copie.txt"), "appdata_jeu", "plugins.txt", &fmt, &["MonMod.esp"]).unwrap().unwrap();
        assert!(p.ajoutee);
        let noms: Vec<String> = std::fs::read_dir(d.path()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.to_lowercase() == "plugins.txt").collect();
        assert_eq!(noms, ["Plugins.txt"], "jamais renommé en minuscules");
        let texte = std::fs::read_to_string(&reel).unwrap();
        assert!(texte.ends_with("*MonMod.esp\n") && texte.starts_with("# This file"), "{texte:?}");
        assert!(!std::fs::read_dir(d.path()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("frogtend-tmp")));
        // Absent : le nom demandé, tel quel.
        assert_eq!(nom_reel(&d.path().join("loadorder.txt")), d.path().join("loadorder.txt"));
        assert_eq!(nom_reel(&d.path().join("PLUGINS.TXT")), reel);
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
            lignes: vec![a.ligne.clone()],
            ajoutee: true,
            section_ajoutee: false,
            cree: false,
            sha256_avant: None,
            sha256_apres: String::new(),
        };
        // La personne a ajouté une ligne ailleurs : seule celle de [S] part, celle de [T] (identique) reste.
        let mut change = a.octets.clone();
        change.extend_from_slice(b"Z=1\r\n");
        assert_eq!(retirer(&change, &posee), ([avant, b"Z=1\r\n"].concat(), vec![]));
        // Introuvable : rien.
        assert_eq!(retirer(avant, &posee), (avant.to_vec(), vec!["K=MonMod".to_string()]));
        // Une section ajoutée par Frogtend : retirée avec la ligne si elle est redevenue vide.
        let b = ajouter(Some(b"[A]\nx=1\n"), &f, "M").unwrap();
        let p2 = ActivationPosee { section_ajoutee: true, lignes: vec![b.ligne.clone()], ..posee.clone() };
        let mut change = b.octets.clone();
        change.splice(0..0, b"; note\n".iter().copied());
        assert_eq!(retirer(&change, &p2).0, b"; note\n[A]\nx=1\n");
    }

    #[test]
    fn appliquer_puis_defaire_rend_le_fichier_octet_par_octet() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("plugins.txt");
        let copie = d.path().join("garde").join("activation.avant");
        let avant = b"# Liste\r\n*Base.esm".to_vec();
        std::fs::write(&f, &avant).unwrap();
        let fmt = Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Cp1252 };
        let p = appliquer(&f, &copie, "jeu", "plugins.txt", &fmt, &["Mon.esp"]).unwrap().unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Base.esm\r\n*Mon.esp\r\n");
        assert_eq!(std::fs::read(&copie).unwrap(), avant, "copié AVANT");
        assert!(defaire(&f, &copie, &p).unwrap().is_empty());
        assert_eq!(std::fs::read(&f).unwrap(), avant, "remis octet par octet (fin de ligne finale absente comprise)");
        // Changé depuis par la personne : seule la ligne part, son ajout reste.
        let p = appliquer(&f, &copie, "jeu", "plugins.txt", &fmt, &["Mon.esp"]).unwrap().unwrap();
        let mut o = std::fs::read(&f).unwrap();
        o.extend_from_slice(b"*Autre.esp\r\n");
        std::fs::write(&f, &o).unwrap();
        assert!(defaire(&f, &copie, &p).unwrap().is_empty());
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Base.esm\r\n*Autre.esp\r\n");
        // Fichier créé par Frogtend, inchangé : retiré.
        let neuf = d.path().join("neuf.txt");
        let p = appliquer(&neuf, &d.path().join("c2"), "jeu", "neuf.txt", &fmt, &["A.esp"]).unwrap().unwrap();
        assert!(p.cree && neuf.exists());
        assert!(defaire(&neuf, &d.path().join("c2"), &p).unwrap().is_empty());
        assert!(!neuf.exists());
        // Changé entre la lecture et l'écriture (le jeu, la personne) : refusé, rien n'est écrit.
        let (p, octets) = preparer(&f, &copie, "jeu", "plugins.txt", &fmt, &["B.esp"]).unwrap().unwrap();
        std::fs::write(&f, b"change entre-temps").unwrap();
        assert!(ecrire_si_inchange(&f, &octets, p.sha256_avant.as_deref()).is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"change entre-temps");
        // Un lien dur : refusé (l'écrire changerait aussi l'autre fichier).
        let autre = d.path().join("autre.txt");
        std::fs::hard_link(&f, &autre).unwrap();
        assert!(appliquer(&f, &copie, "jeu", "plugins.txt", &fmt, &["C.esp"]).is_err());
        assert_eq!(std::fs::read(&autre).unwrap(), b"change entre-temps");
        std::fs::remove_file(&autre).unwrap();
        // Dossier absent : refusé ; format « aucun » : rien.
        assert!(appliquer(&d.path().join("absent").join("x.ini"), &copie, "jeu", "absent/x.ini", &ini("S", "K"), &["v"]).is_err());
        assert_eq!(appliquer(&f, &copie, "jeu", "plugins.txt", &Format::Aucun, &["v"]).unwrap(), None);
    }

    /// M2c (contrat 1.62 : une action `activer` par valeur) : plusieurs valeurs écrites en UNE fois (une seule copie
    /// avant), seules les lignes ajoutées sont notées ; au retrait, les lignes de Frogtend encore présentes partent et les
    /// absentes sont nommées (rien d'autre n'est touché).
    #[test]
    fn plusieurs_valeurs_s_ecrivent_d_un_coup_et_se_retirent_toutes() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("plugins.txt");
        let copie = d.path().join("garde").join("avant");
        let avant = b"# Liste\r\n*Deja.esp\r\n".to_vec();
        std::fs::write(&f, &avant).unwrap();
        let fmt = Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Utf8 };
        let p = appliquer(&f, &copie, "appdata_local", "Skyrim Special Edition/plugins.txt", &fmt, &["A.esp", "Deja.esp", "B.esp"]).unwrap().unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Deja.esp\r\n*A.esp\r\n*B.esp\r\n");
        assert_eq!(p.lignes, ["*A.esp", "*B.esp"], "la valeur déjà là n'est pas notée (jamais retirée)");
        assert_eq!(std::fs::read(&copie).unwrap(), avant);
        // Changé depuis par la personne : les deux lignes de Frogtend partent, la sienne reste.
        let mut o = std::fs::read(&f).unwrap();
        o.extend_from_slice(b"*Autre.esp\r\n");
        std::fs::write(&f, &o).unwrap();
        assert!(defaire(&f, &copie, &p).unwrap().is_empty());
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Deja.esp\r\n*Autre.esp\r\n");
        // Une des lignes retirée par la personne : celle qui reste part, la manquante est dite ; rien d'autre n'est touché.
        let p = appliquer(&f, &copie, "appdata_local", "x/plugins.txt", &fmt, &["A.esp", "B.esp"]).unwrap().unwrap();
        let sans_b = b"# Liste\r\n*Deja.esp\r\n*Autre.esp\r\n*A.esp\r\nmanuel\r\n".to_vec();
        std::fs::write(&f, &sans_b).unwrap();
        assert_eq!(defaire(&f, &copie, &p).unwrap(), ["*B.esp"]);
        assert_eq!(std::fs::read(&f).unwrap(), b"# Liste\r\n*Deja.esp\r\n*Autre.esp\r\nmanuel\r\n");
        // Plus aucune : rien n'est écrit, toutes sont dites.
        let avant_rien = std::fs::read(&f).unwrap();
        assert_eq!(defaire(&f, &copie, &p).unwrap(), ["*A.esp", "*B.esp"]);
        assert_eq!(std::fs::read(&f).unwrap(), avant_rien);
        // L'ancienne forme du manifeste (une seule `ligne`) se relit.
        let mut v = serde_json::to_value(&p).unwrap();
        let o = v.as_object_mut().unwrap();
        o.remove("lignes");
        o.insert("ligne".into(), json!("*A.esp"));
        assert_eq!(serde_json::from_value::<ActivationPosee>(v).unwrap().lignes, ["*A.esp"]);
        // ini_liste : deux valeurs dans la même section ajoutée, retirée avec la dernière ligne.
        let ini_f = d.path().join("XComModOptions.ini");
        std::fs::write(&ini_f, b"[Autre]\r\nx=1\r\n").unwrap();
        let p = appliquer(&ini_f, &d.path().join("c3"), "documents_my_games", "X/XComModOptions.ini", &ini("Engine.XComModOptions", "ActiveMods"), &["M1", "M2"]).unwrap().unwrap();
        assert_eq!(std::fs::read(&ini_f).unwrap(), b"[Autre]\r\nx=1\r\n[Engine.XComModOptions]\r\nActiveMods=M1\r\nActiveMods=M2\r\n");
        assert!(p.section_ajoutee);
        let mut o = std::fs::read(&ini_f).unwrap();
        o.splice(0..0, b"; note\r\n".iter().copied());
        std::fs::write(&ini_f, &o).unwrap();
        assert!(defaire(&ini_f, &d.path().join("c3"), &p).unwrap().is_empty());
        assert_eq!(std::fs::read(&ini_f).unwrap(), b"; note\r\n[Autre]\r\nx=1\r\n");
        // I3 côté ini : une ligne mise en commentaire par la personne = désactivée : refusé, jamais réécrite.
        let ix = ini("Engine.XComModOptions", "ActiveMods");
        for c in [&b"[Engine.XComModOptions]\r\n;ActiveMods=M1\r\n"[..], b"[Engine.XComModOptions]\r\n  ; activemods = m1\r\n", b"[Engine.XComModOptions]\r\n#ActiveMods=M1\r\n"] {
            assert!(matches!(ajouter(Some(c), &ix, "M1"), Err(Erreur::Refus(m)) if m.contains("désactivé")), "{:?}", String::from_utf8_lossy(c));
        }
        // Un autre mod commenté : sans effet.
        assert!(ajouter(Some(b"[Engine.XComModOptions]\r\n;ActiveMods=M2\r\n"), &ix, "M1").unwrap().ajoutee);
        // Aucune valeur : refusé.
        assert!(appliquer::<&str>(&f, &copie, "jeu", "plugins.txt", &fmt, &[]).is_err());
    }

    /// M2c (I3) : une valeur déjà présente SANS le préfixe (désactivée par la personne) n'est jamais réécrite ; une
    /// valeur non ASCII n'est jamais écrite dans une liste annoncée UTF-8 (encodage du jeu pas confirmé).
    #[test]
    fn une_ligne_desactivee_par_la_personne_n_est_jamais_reecrite() {
        let lt = Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Utf8 };
        let avant = b"*Base.esp\r\nImmersive Citizens - AI Overhaul.esp\r\n";
        let e = ajouter(Some(avant), &lt, "Immersive Citizens - AI Overhaul.esp").unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("désactivé")), "{e:?}");
        // La casse et les espaces n'y changent rien.
        assert!(ajouter(Some(b"  immersive citizens - ai overhaul.ESP \r\n"), &lt, "Immersive Citizens - AI Overhaul.esp").is_err());
        // Active (avec le préfixe) : rien à ajouter, pas d'erreur.
        assert!(!ajouter(Some(b"*Immersive Citizens - AI Overhaul.esp\r\n"), &lt, "Immersive Citizens - AI Overhaul.esp").unwrap().ajoutee);
        assert!(matches!(ajouter(Some(avant), &lt, "Caf\u{e9}.esp"), Err(Erreur::Refus(_))));
        // En cp1252 (encodage annoncé autre), un accent reste possible.
        assert!(ajouter(Some(avant), &Format::ListeTexte { prefixe_actif: "*".into(), encodage: Encodage::Cp1252 }, "Caf\u{e9}.esp").is_ok());
    }
}
