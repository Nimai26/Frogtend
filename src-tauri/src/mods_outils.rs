//! M3a (04/12) : les OUTILS de mods (contrat 1.63, lot 1 servi par Firehouse 4.44.0) — ce qui ne dépend pas du réseau.
//!
//! - `ini_cle` : UNE clé écrite dans un fichier de réglages (exemple réel : `LooseFileLoader_Enabled=true` dans
//!   `re2_fw_config.txt` de REFramework). Syntaxe réelle (D8) : une ligne `cle=valeur`, clé jusqu'au premier séparateur,
//!   valeur jusqu'à la fin de la ligne, aucun espace retiré. Frogtend note la valeur d'avant (ou « absente ») et la valeur
//!   posée ; au retrait, il ne remet la valeur d'avant QUE si la valeur actuelle est encore la sienne (sinon rien n'est
//!   touché, et c'est dit) ; il ne remet JAMAIS le fichier entier (REFramework le réécrit à chaque enregistrement).
//! - le manifeste d'un outil posé (clé, version, révision, empreinte de son archive) ;
//! - le contrôle des DLL « proxy » (un autre chargeur déjà là, pas posé par Frogtend : refus, jamais remplacé).
//!
//! Fonctions pures ou presque : la pose elle-même passe par le moteur de `mods.rs` (manifeste « en cours », copies,
//! défaite en cas d'échec).

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Un fichier de réglages plus gros que ceci n'est jamais lu (re2_fw_config.txt fait quelques Ko).
pub const FICHIER_INI_MAX: u64 = 4 * 1024 * 1024;

/// Un autre chargeur de mods (une DLL « proxy » qui n'est pas de Frogtend) est déjà dans le jeu.
pub const CHARGEUR_EN_CONFLIT: &str =
    "Un autre chargeur de mods est déjà dans le dossier du jeu (il n'a pas été posé par Frogtend) : Frogtend ne le remplace jamais. Rien n'est installé.";

/// La forme d'une action ou d'un outil que ce lot ne sait pas encore exécuter.
pub fn pas_encore_gere(quoi: &str) -> Erreur {
    Erreur::Refus(format!("Ce mod demande une étape pas encore gérée par Frogtend ({quoi}) : il n'est pas posé."))
}

fn illisible() -> Erreur {
    Erreur::Refus("Le plan de pose de ce mod est illisible : rien n'est installé.".into())
}

/// Une clé d'outil de forme sûre (contrat 1.63 : `reframework`, `fluffy`, `reshade`, `openkh`, M5a : `trainer_<n>`). La
/// vraie vérification : la clé est dans le registre servi par Firehouse. `trainer:<id>` (jamais servi, remplacé par
/// `trainer_<n>` au § J) n'est plus accepté.
pub fn cle_outil_sure(c: &str) -> bool {
    (1..=40).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// M5a (contrat 1.63 lot 4a, § J) : la clé d'un trainer, `^trainer_[0-9]+$` (`n` : le numéro Firehouse, 1 à 12 chiffres).
pub fn cle_trainer_sure(c: &str) -> bool {
    c.strip_prefix("trainer_").is_some_and(|n| (1..=12).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
}

/// La clé du manifeste d'un outil posé (16 hexadécimaux, stable ; jamais celle d'un mod de Nexus).
pub fn cle_manifeste_outil(cle: &str) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(format!("outil|{cle}").as_bytes());
    h.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// L'outil noté dans le manifeste de sa pose.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutilPose {
    pub cle: String,
    /// Le nom donné par Firehouse (« REFramework »).
    pub nom: String,
    pub version: String,
    pub revision: String,
    /// `fichier.sha256` du registre (l'archive de l'outil posée).
    pub sha256: String,
    /// M3b : `jeu` (dans le dossier d'un jeu ; un ancien manifeste sans ce champ) ou `pc` (une fois pour le PC, dans le
    /// dossier des outils de mods RÉGLÉ : Fluffy).
    #[serde(default = "portee_jeu")]
    pub portee: String,
    /// M3c (contrat 1.63 lot 3b, § H) : les outils dont celui-ci a besoin (`requiert` du registre) — son retrait n'est
    /// jamais exigé par eux, mais LEUR retrait est refusé tant qu'il est posé.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requiert: Vec<String>,
}

fn portee_jeu() -> String {
    "jeu".into()
}

/// L'action `ini_cle` du plan (contrat 1.63, forme de l'exemple réel D3).
#[derive(Debug, Clone, PartialEq)]
pub struct IniCle {
    pub racine: String,
    pub chemin: String,
    pub cle: String,
    pub valeur: String,
    pub separateur: String,
    /// `true` : le fichier absent est créé avec cette seule ligne (`si_absent: "creer"`) ; `false` : refus (`refuser`).
    pub creer_si_absent: bool,
    /// M3c (contrat 1.63 lot 3, ReShade.ini) : la section de la clé (`GENERAL`) ; `None` : aucune (re2_fw_config.txt).
    pub section: Option<String>,
    /// M3c : `encodage: "utf-8-bom"` — un fichier CRÉÉ commence par le BOM (un fichier existant garde ce qu'il a).
    pub bom: bool,
}

fn sans_fin_de_ligne(s: &str) -> bool {
    !s.contains(['\r', '\n', '\0'])
}

/// Un nom de section sûr : court, sans crochet ni fin de ligne, sans blanc autour.
fn section_sure(s: &str) -> bool {
    (1..=64).contains(&s.len()) && sans_fin_de_ligne(s) && !s.contains(['[', ']']) && s.trim() == s
}

impl IniCle {
    /// Lit et revérifie une action `ini_cle`. Seules les formes RÉELLES sont acceptées : `section: null` (D3) ou une
    /// section (M3c, `GENERAL` de ReShade.ini), `encodage: "utf-8"` ou `"utf-8-bom"` (M3c) ; un autre encodage = « pas
    /// encore géré » (mod refusé). Tous les champs sont exigés.
    pub fn depuis(a: &Value) -> Resultat<Self> {
        let texte = |k: &str| a.get(k).and_then(Value::as_str).ok_or_else(illisible);
        let racine = texte("racine")?;
        let chemin = texte("chemin")?;
        let cle = texte("cle")?;
        let valeur = texte("valeur")?;
        let separateur = texte("separateur")?;
        let encodage = texte("encodage")?;
        let si_absent = texte("si_absent")?;
        let section = match a.get("section") {
            Some(Value::Null) => None,
            Some(Value::String(s)) if section_sure(s) => Some(s.clone()),
            _ => return Err(illisible()),
        };
        let bom = if encodage.eq_ignore_ascii_case("utf-8") {
            false
        } else if encodage.eq_ignore_ascii_case("utf-8-bom") {
            true
        } else {
            return Err(pas_encore_gere("un fichier de réglages d'un autre encodage"));
        };
        let creer_si_absent = match si_absent {
            "creer" => true,
            "refuser" => false,
            _ => return Err(illisible()),
        };
        let racine_ok = !racine.is_empty() && racine.len() <= 64 && sans_fin_de_ligne(racine);
        let chemin_ok = !chemin.is_empty() && !chemin.ends_with('/') && crate::decompression::chemin_sur(chemin).as_deref() == Some(chemin);
        let sep_ok = (1..=8).contains(&separateur.len()) && sans_fin_de_ligne(separateur);
        // La clé va jusqu'au premier séparateur : elle ne le contient jamais ; elle n'est jamais une section.
        let cle_ok = (1..=128).contains(&cle.len()) && sans_fin_de_ligne(cle) && !cle.contains(separateur) && !cle.starts_with('[');
        let valeur_ok = valeur.len() <= 512 && sans_fin_de_ligne(valeur);
        if !(racine_ok && chemin_ok && sep_ok && cle_ok && valeur_ok) {
            return Err(illisible());
        }
        Ok(IniCle {
            racine: racine.into(),
            chemin: chemin.into(),
            cle: cle.into(),
            valeur: valeur.into(),
            separateur: separateur.into(),
            creer_si_absent,
            section,
            bom,
        })
    }

    fn debut(&self) -> String {
        format!("{}{}", self.cle, self.separateur)
    }
}

/// Une clé écrite par Frogtend (notée dans le manifeste du mod qui l'exige).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IniPosee {
    /// La BASE du fichier (`jeu` ou `documents_my_games`) et son chemin relatif à elle.
    pub racine: String,
    pub chemin: String,
    pub cle: String,
    pub separateur: String,
    /// La valeur avant Frogtend (`None` : la ligne était absente). Héritée du premier mod qui a posé la même clé.
    pub valeur_avant: Option<String>,
    pub valeur_posee: String,
    /// Le fichier n'existait pas : Frogtend l'a créé (avec cette seule ligne).
    #[serde(default)]
    pub cree: bool,
    /// M3c : la section de la clé (`None` : aucune ; un ancien manifeste).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// M3c : la section n'existait pas, Frogtend l'a ajoutée (dans cette pose) : vidée au retrait, son en-tête part aussi.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub section_ajoutee: bool,
    /// M3c : `encodage: "utf-8-bom"` noté à la pose (un fichier recréé l'est avec le BOM).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bom: bool,
    /// M3c : `si_absent` noté à la pose (`Some(false)` : `refuser` ; absent : `creer`, comme le lot 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creer_si_absent: Option<bool>,
}

/// M3c : deux noms de section désignent-ils la même (casse ignorée ; aucune des deux = même) ?
pub fn meme_section(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.eq_ignore_ascii_case(y),
        _ => false,
    }
}

/// Ce que la pose d'une clé changerait au fichier (pur ; rien n'est écrit).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IniCalcul {
    /// Les octets à écrire ; `None` : la valeur y est déjà, rien à écrire.
    pub octets: Option<Vec<u8>>,
    pub valeur_avant: Option<String>,
    pub cree: bool,
    /// M3c : la section a été ajoutée (fichier créé, ou section absente d'un fichier existant).
    pub section_ajoutee: bool,
}

const BOM: &[u8] = b"\xef\xbb\xbf";

/// Les lignes : (début, fin du texte sans fin de ligne, fin avec sa fin de ligne).
pub(crate) fn lignes(o: &[u8]) -> Vec<(usize, usize, usize)> {
    let debut = if o.starts_with(BOM) { 3 } else { 0 };
    let mut l = Vec::new();
    let mut i = debut;
    while i < o.len() {
        let fin_texte = o[i..].iter().position(|b| *b == b'\n').map(|k| i + k).unwrap_or(o.len());
        let suivante = if fin_texte < o.len() { fin_texte + 1 } else { fin_texte };
        let texte = if fin_texte > i && o[fin_texte - 1] == b'\r' { fin_texte - 1 } else { fin_texte };
        l.push((i, texte, suivante));
        i = suivante;
    }
    l
}

/// La fin de ligne du fichier (la première rencontrée) ; sans ligne : CRLF (Windows, comme `mods_activation`).
pub(crate) fn fin_de_ligne(o: &[u8]) -> &'static [u8] {
    match o.iter().position(|b| *b == b'\n') {
        Some(i) if i > 0 && o[i - 1] == b'\r' => b"\r\n",
        Some(_) => b"\n",
        None => b"\r\n",
    }
}

/// Les lignes de cette clé : (index de la ligne, valeur). Clé comparée À LA LETTRE (casse comprise), jusqu'au premier
/// séparateur ; aucun espace retiré.
fn trouver(o: &[u8], l: &[(usize, usize, usize)], cle: &str, separateur: &str) -> Vec<(usize, String)> {
    let debut = format!("{cle}{separateur}");
    l.iter()
        .enumerate()
        .filter_map(|(i, (d, f, _))| {
            let t = std::str::from_utf8(&o[*d..*f]).ok()?;
            // La clé va jusqu'au PREMIER séparateur : `cle=…` seulement si le premier séparateur suit la clé.
            (t.starts_with(&debut) && t.find(separateur) == Some(cle.len())).then(|| (i, t[debut.len()..].to_string()))
        })
        .collect()
}

fn lisible(o: &[u8]) -> bool {
    let corps = if o.starts_with(BOM) { &o[3..] } else { o };
    std::str::from_utf8(corps).is_ok()
}

/// Remplace la valeur de la ligne `i` (le reste du fichier, fins de ligne comprises, intact).
fn remplacer(o: &[u8], l: &[(usize, usize, usize)], i: usize, debut_ligne: &str, valeur: &str) -> Vec<u8> {
    let (d, f, _) = l[i];
    let mut r = Vec::with_capacity(o.len() + valeur.len());
    r.extend_from_slice(&o[..d]);
    r.extend_from_slice(debut_ligne.as_bytes());
    r.extend_from_slice(valeur.as_bytes());
    r.extend_from_slice(&o[f..]);
    r
}

/// M3c : l'en-tête de section d'une ligne (`[GENERAL]` → `GENERAL`, blancs autour ignorés), sinon `None`.
fn entete<'a>(o: &'a [u8], l: &(usize, usize, usize)) -> Option<&'a str> {
    let t = std::str::from_utf8(&o[l.0..l.1]).ok()?.trim();
    (t.len() >= 2 && t.starts_with('[') && t.ends_with(']')).then(|| &t[1..t.len() - 1])
}

/// M3c : une ligne vide (ou seulement des blancs).
fn vide(o: &[u8], l: &(usize, usize, usize)) -> bool {
    o[l.0..l.1].iter().all(|b| b.is_ascii_whitespace())
}

/// M3c : la section `s` (nom comparé SANS la casse, par prudence : `[General]` et `[GENERAL]` sont la même — deux en-têtes
/// qui ne diffèrent que par la casse font refuser) : (index de son en-tête, fin exclusive de ses lignes). `Ok(None)` :
/// absente ; `Err(())` : en double (Frogtend n'y touche pas).
#[allow(clippy::result_unit_err)]
fn plage_section(o: &[u8], l: &[(usize, usize, usize)], s: &str) -> Result<Option<(usize, usize)>, ()> {
    let entetes: Vec<usize> = (0..l.len()).filter(|i| entete(o, &l[*i]).is_some()).collect();
    let siennes: Vec<usize> = entetes.iter().copied().filter(|i| entete(o, &l[*i]).is_some_and(|e| e.eq_ignore_ascii_case(s))).collect();
    match siennes.as_slice() {
        [] => Ok(None),
        [e] => Ok(Some((*e, entetes.iter().copied().find(|i| i > e).unwrap_or(l.len())))),
        _ => Err(()),
    }
}

/// Les lignes de la clé qui comptent : toutes (sans section), ou celles de SA section seulement.
fn trouver_dans(o: &[u8], l: &[(usize, usize, usize)], cle: &str, separateur: &str, plage: Option<(usize, usize)>) -> Vec<(usize, String)> {
    trouver(o, l, cle, separateur).into_iter().filter(|(i, _)| plage.is_none_or(|(e, fin)| *i > e && *i < fin)).collect()
}

fn double() -> Erreur {
    Erreur::Refus("Le fichier de réglages de l'outil contient deux fois le même réglage : Frogtend n'y touche pas. Rien n'est installé.".into())
}

/// Calcule la pose d'une clé (`avant` : `None` si le fichier n'existe pas). Fichier absent : créé avec cette seule ligne
/// et une fin CRLF (`si_absent: creer`), sinon refusé. Ligne présente : sa valeur remplacée (le reste intact) ; déjà la
/// bonne valeur : rien à écrire. Ligne absente : ajoutée à la fin, avec la fin de ligne du fichier. Une clé en double, ou
/// un fichier qui n'est pas en UTF-8 : refusé (rien n'est touché).
///
/// M3c (ReShade.ini, format de setup/Utilities/IniFile.cs:80-102 d'après Firehouse) : avec une `section`, le fichier
/// créé vaut `[SECTION]`, la ligne `Cle=Valeur`, une ligne vide après la section et une ligne vide finale, en CRLF, avec
/// le BOM si `utf-8-bom` ; la clé n'est cherchée QUE dans sa section ; absente, elle est ajoutée après la dernière ligne
/// non vide de la section ; une section absente d'un fichier existant est ajoutée à la fin (en-tête, ligne, ligne vide).
/// Le BOM d'un fichier existant est gardé tel quel (jamais ajouté ni retiré).
pub fn ini_calculer(avant: Option<&[u8]>, ic: &IniCle) -> Resultat<IniCalcul> {
    let debut = ic.debut();
    let Some(o) = avant else {
        if !ic.creer_si_absent {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil n'existe pas encore (lance le jeu une fois) : rien n'est installé.".into()));
        }
        let mut r = if ic.bom { BOM.to_vec() } else { Vec::new() };
        if let Some(s) = &ic.section {
            r.extend_from_slice(format!("[{s}]\r\n{debut}{}\r\n\r\n\r\n", ic.valeur).as_bytes());
            return Ok(IniCalcul { octets: Some(r), valeur_avant: None, cree: true, section_ajoutee: true });
        }
        r.extend_from_slice(format!("{debut}{}", ic.valeur).as_bytes());
        r.extend_from_slice(b"\r\n");
        return Ok(IniCalcul { octets: Some(r), valeur_avant: None, cree: true, section_ajoutee: false });
    };
    if !lisible(o) {
        return Err(Erreur::Refus("Le fichier de réglages de l'outil n'est pas lisible : Frogtend n'y touche pas. Rien n'est installé.".into()));
    }
    let l = lignes(o);
    let eol = fin_de_ligne(o);
    let corps_vide = o.len() <= if o.starts_with(BOM) { 3 } else { 0 };
    let plage = match &ic.section {
        None => None,
        Some(s) => match plage_section(o, &l, s) {
            Err(()) => return Err(Erreur::Refus("Le fichier de réglages de l'outil contient deux fois la même section : Frogtend n'y touche pas. Rien n'est installé.".into())),
            Ok(Some(p)) => Some(p),
            // M3c : la section absente est ajoutée à la fin (en-tête, la ligne, une ligne vide).
            Ok(None) => {
                let mut r = o.to_vec();
                if !corps_vide && !r.ends_with(b"\n") {
                    r.extend_from_slice(eol);
                }
                for x in [format!("[{s}]"), format!("{debut}{}", ic.valeur), String::new()] {
                    r.extend_from_slice(x.as_bytes());
                    r.extend_from_slice(eol);
                }
                return Ok(IniCalcul { octets: Some(r), valeur_avant: None, cree: false, section_ajoutee: true });
            }
        },
    };
    let trouvees = trouver_dans(o, &l, &ic.cle, &ic.separateur, plage);
    match trouvees.as_slice() {
        [] => {
            let mut r = o.to_vec();
            if let Some((e, fin)) = plage {
                // M3c : après la dernière ligne non vide de la section (son en-tête s'il n'y en a pas).
                let k = (e..fin).rev().find(|i| !vide(o, &l[*i])).unwrap_or(e);
                let pos = l[k].2;
                let mut ins = Vec::new();
                if !o[..pos].ends_with(b"\n") {
                    ins.extend_from_slice(eol);
                }
                ins.extend_from_slice(format!("{debut}{}", ic.valeur).as_bytes());
                ins.extend_from_slice(eol);
                r.splice(pos..pos, ins);
                return Ok(IniCalcul { octets: Some(r), ..Default::default() });
            }
            if !corps_vide && !r.ends_with(b"\n") {
                r.extend_from_slice(eol);
            }
            r.extend_from_slice(format!("{debut}{}", ic.valeur).as_bytes());
            r.extend_from_slice(eol);
            Ok(IniCalcul { octets: Some(r), ..Default::default() })
        }
        [(i, actuelle)] => {
            if *actuelle == ic.valeur {
                return Ok(IniCalcul { octets: None, valeur_avant: Some(actuelle.clone()), ..Default::default() });
            }
            Ok(IniCalcul { octets: Some(remplacer(o, &l, *i, &debut, &ic.valeur)), valeur_avant: Some(actuelle.clone()), ..Default::default() })
        }
        _ => Err(double()),
    }
}

/// Ce que le retrait d'une clé fait au fichier (pur).
#[derive(Debug, Clone, PartialEq)]
pub enum IniRetrait {
    /// Écrire ces octets (valeur d'avant remise, ou ligne retirée).
    Ecrire(Vec<u8>),
    /// Le fichier, créé par Frogtend, ne contient plus rien : il est retiré.
    Supprimer,
    /// La valeur d'avant est celle posée : rien à faire.
    Rien,
    /// La ligne (ou le fichier) a disparu : rien n'est touché (code `ligne_disparue`).
    Disparue,
    /// La valeur a été changée depuis (par la personne ou l'outil), ou la clé est en double : rien n'est touché.
    Changee,
}

/// Calcule le retrait d'une clé posée par Frogtend : seulement si la valeur actuelle est ENCORE celle posée — alors la
/// valeur d'avant est remise (ou la ligne retirée si elle était absente ; un fichier créé par Frogtend et devenu vide est
/// retiré). Jamais le fichier entier. M3c : une clé de section n'est cherchée que dans sa section (section disparue :
/// `Disparue`) ; une section AJOUTÉE par Frogtend et restée sans ligne part avec son en-tête ; un fichier créé par
/// Frogtend qui ne garde que des en-têtes vides et des lignes vides est retiré.
pub fn ini_retirer(actuel: Option<&[u8]>, p: &IniPosee) -> IniRetrait {
    let Some(o) = actuel else { return IniRetrait::Disparue };
    if !lisible(o) {
        return IniRetrait::Changee;
    }
    let l = lignes(o);
    let plage = match &p.section {
        None => None,
        Some(s) => match plage_section(o, &l, s) {
            Ok(Some(x)) => Some(x),
            Ok(None) => return IniRetrait::Disparue,
            Err(()) => return IniRetrait::Changee,
        },
    };
    let trouvees = trouver_dans(o, &l, &p.cle, &p.separateur, plage);
    let (i, valeur) = match trouvees.as_slice() {
        [] => return IniRetrait::Disparue,
        [(i, v)] => (*i, v.clone()),
        _ => return IniRetrait::Changee,
    };
    if valeur != p.valeur_posee {
        return IniRetrait::Changee;
    }
    match &p.valeur_avant {
        Some(v) if *v == valeur => IniRetrait::Rien,
        Some(v) => IniRetrait::Ecrire(remplacer(o, &l, i, &format!("{}{}", p.cle, p.separateur), v)),
        None => {
            let (d, _, s) = l[i];
            let mut r = Vec::with_capacity(o.len());
            r.extend_from_slice(&o[..d]);
            r.extend_from_slice(&o[s..]);
            let Some(section) = &p.section else {
                let corps_vide = r.len() <= if r.starts_with(BOM) { 3 } else { 0 };
                return if p.cree && corps_vide { IniRetrait::Supprimer } else { IniRetrait::Ecrire(r) };
            };
            // M3c : la section ajoutée par Frogtend, restée sans ligne : son en-tête et ses lignes vides partent.
            if p.section_ajoutee {
                let l2 = lignes(&r);
                if let Ok(Some((e, fin))) = plage_section(&r, &l2, section) {
                    if (e + 1..fin).all(|k| vide(&r, &l2[k])) {
                        let jusqu_a = if fin < l2.len() { l2[fin].0 } else { r.len() };
                        r.drain(l2[e].0..jusqu_a);
                    }
                }
            }
            let l3 = lignes(&r);
            let rien_que_du_vide = l3.iter().all(|x| vide(&r, x) || entete(&r, x).is_some());
            if p.cree && rien_que_du_vide {
                IniRetrait::Supprimer
            } else {
                IniRetrait::Ecrire(r)
            }
        }
    }
}

/// Lit un fichier de réglages, plafonné ; absent : `None`. Jamais un lien, un dossier ni un fichier « en ligne
/// seulement » (OneDrive : le lire le téléchargerait).
pub fn lire_ini(f: &std::path::Path) -> Resultat<Option<Vec<u8>>> {
    match std::fs::symlink_metadata(f) {
        Err(_) => Ok(None),
        Ok(m) if !m.is_file() => Err(Erreur::Refus("Le fichier de réglages de l'outil n'est pas un fichier ordinaire : rien n'est touché.".into())),
        Ok(m) if m.len() > FICHIER_INI_MAX => Err(Erreur::Refus("Le fichier de réglages de l'outil est démesuré : rien n'est touché.".into())),
        Ok(m) if crate::nuage_steam::en_ligne_seulement(&m) => {
            Err(Erreur::Refus("Le fichier de réglages de l'outil est « en ligne seulement » (OneDrive) : Frogtend ne le télécharge pas. Rien n'est touché.".into()))
        }
        Ok(_) => Ok(Some(std::fs::read(f)?)),
    }
}

/// M3c : ce que dit l'en-tête PE d'un programme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bits {
    /// PE32+ pour x64 (machine 0x8664, magic 0x20B).
    Soixante4,
    /// Un autre programme Windows (32 bits, ARM…).
    Autre,
    /// Pas un programme lisible (absent, trop court, pas « MZ »/« PE »).
    Illisible,
}

/// M3c (contrat 1.63 lot 3, § G 1) : lit l'en-tête PE d'un programme SANS jamais l'exécuter — « MZ », `e_lfanew` (à
/// 0x3C), « PE\0\0 », la machine (0x8664) et le magic de l'en-tête optionnel (0x20B). Lecture plafonnée : 64 octets
/// puis 26 ; `e_lfanew` au-delà de 1 Mo ou du fichier : illisible. Jamais un lien ni un fichier « en ligne seulement ».
pub fn bits_du_programme(f: &std::path::Path) -> Bits {
    match entete_pe(f) {
        Some((0x8664, 0x20B)) => Bits::Soixante4,
        Some(_) => Bits::Autre,
        None => Bits::Illisible,
    }
}

/// M5a (contrat 1.63 lot 4a) : 64 (PE32+ x64 : machine 0x8664, magic 0x20B) ou 32 (PE32 x86 : machine 0x014C, magic
/// 0x10B) d'après l'en-tête PE, lu sans jamais exécuter le programme ; `None` : illisible ou une autre machine (ARM…).
pub fn bits_exacts(f: &std::path::Path) -> Option<u8> {
    match entete_pe(f)? {
        (0x8664, 0x20B) => Some(64),
        (0x014C, 0x10B) => Some(32),
        _ => None,
    }
}

/// La machine et le magic de l'en-tête optionnel d'un programme (lecture plafonnée, voir [`bits_du_programme`]).
fn entete_pe(f: &std::path::Path) -> Option<(u16, u16)> {
    use std::io::{Read, Seek, SeekFrom};
    let m = std::fs::symlink_metadata(f).ok()?;
    if !m.is_file() || crate::nuage_steam::en_ligne_seulement(&m) {
        return None;
    }
    let lire = || -> Option<(u16, u16)> {
        let mut h = std::fs::File::open(f).ok()?;
        let mut dos = [0u8; 64];
        h.read_exact(&mut dos).ok()?;
        if &dos[..2] != b"MZ" {
            return None;
        }
        let e = u64::from(u32::from_le_bytes(dos[0x3c..0x40].try_into().ok()?));
        if !(64..=1024 * 1024).contains(&e) || e + 26 > m.len() {
            return None;
        }
        h.seek(SeekFrom::Start(e)).ok()?;
        let mut pe = [0u8; 26];
        h.read_exact(&mut pe).ok()?;
        if &pe[..4] != b"PE\0\0" {
            return None;
        }
        let machine = u16::from_le_bytes([pe[4], pe[5]]);
        let magic = u16::from_le_bytes([pe[24], pe[25]]);
        Some((machine, magic))
    };
    lire()
}

/// Un nom de DLL « proxy » sûr : un nom de fichier seul (jamais un chemin), finissant par `.dll`.
pub fn nom_dll_sur(n: &str) -> bool {
    (5..=64).contains(&n.len())
        && n.to_ascii_lowercase().ends_with(".dll")
        && !n.contains(['/', '\\', ':'])
        && crate::decompression::chemin_sur(n).as_deref() == Some(n)
}

/// Les DLL « proxy » d'un outil : chacune absente du dossier du jeu, ou posée par Frogtend (listée dans un manifeste,
/// racine `jeu`, casse ignorée). Sinon : un autre chargeur est là — REFUS, jamais remplacé. Un nom illisible : refus.
pub fn verifier_dll_proxy(jeu: &std::path::Path, noms: &[String], de_frogtend: &[String]) -> Resultat<()> {
    for n in noms {
        if !nom_dll_sur(n) {
            return Err(Erreur::Refus("Firehouse décrit cet outil d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()));
        }
        let present = std::fs::symlink_metadata(jeu.join(n)).is_ok();
        if present && !de_frogtend.iter().any(|f| f.eq_ignore_ascii_case(n)) {
            return Err(crate::mods::code("chargeur_en_conflit", Erreur::Refus(CHARGEUR_EN_CONFLIT.into())));
        }
    }
    Ok(())
}

/// Une date ISO 8601 (UTC, `+00:00`) depuis des secondes Unix : `2026-12-04T06:00:00+00:00`.
pub fn iso_utc(s: u64) -> String {
    let jours = (s / 86_400) as i64;
    let reste = s % 86_400;
    // Algorithme « civil from days » (H. Hinnant).
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let doe = z - ere * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let jour = doy - (153 * mp + 2) / 5 + 1;
    let mois = if mp < 10 { mp + 3 } else { mp - 9 };
    let an = yoe + ere * 400 + if mois <= 2 { 1 } else { 0 };
    format!("{an:04}-{mois:02}-{jour:02}T{:02}:{:02}:{:02}+00:00", reste / 3600, (reste % 3600) / 60, reste % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// L'action `ini_cle` du plan RÉEL D3 (RE4 2023, Skip Intro Movies, Firehouse 4.44.0).
    fn ini_reelle() -> Value {
        let p: Value = serde_json::from_str(include_str!("../fixtures/nexus163/plan-re4-3169-17791-pret-outil-ini.json")).unwrap();
        p["actions"].as_array().unwrap().iter().find(|a| a["action"] == "ini_cle").unwrap().clone()
    }

    #[test]
    fn l_action_ini_cle_reelle_se_lit() {
        let ic = IniCle::depuis(&ini_reelle()).unwrap();
        assert_eq!(
            ic,
            IniCle {
                racine: "jeu".into(),
                chemin: "re2_fw_config.txt".into(),
                cle: "LooseFileLoader_Enabled".into(),
                valeur: "true".into(),
                separateur: "=".into(),
                creer_si_absent: true,
                section: None,
                bom: false,
            }
        );
    }

    #[test]
    fn une_forme_pas_encore_vue_est_refusee() {
        // M3c : une section sûre est lue ; une section dangereuse : illisible.
        let mut a = ini_reelle();
        a["section"] = "General".into();
        assert_eq!(IniCle::depuis(&a).unwrap().section.as_deref(), Some("General"));
        for s in ["", "[GENERAL]", "A]B", " GENERAL", "A\nB"] {
            let mut a = ini_reelle();
            a["section"] = s.into();
            assert!(IniCle::depuis(&a).is_err(), "section {s:?}");
        }
        let mut a = ini_reelle();
        a["encodage"] = "cp1252".into();
        assert!(IniCle::depuis(&a).unwrap_err().to_string().contains("pas encore gérée"));
        for (k, v) in [("si_absent", json!("peut-etre")), ("chemin", json!("../x.txt")), ("chemin", json!("C:/x.txt")), ("cle", json!("a=b")), ("valeur", json!("a\nb")), ("separateur", json!("")), ("cle", json!(""))] {
            let mut a = ini_reelle();
            a[k] = v.clone();
            assert!(IniCle::depuis(&a).is_err(), "{k} = {v}");
        }
        // Un champ absent (même `section`) : illisible.
        for k in ["section", "cle", "valeur", "separateur", "encodage", "si_absent", "racine", "chemin"] {
            let mut a = ini_reelle();
            a.as_object_mut().unwrap().remove(k);
            assert!(IniCle::depuis(&a).is_err(), "{k} absent");
        }
    }

    fn ic() -> IniCle {
        IniCle::depuis(&ini_reelle()).unwrap()
    }

    #[test]
    fn fichier_absent_cree_avec_cette_seule_ligne_en_crlf() {
        let c = ini_calculer(None, &ic()).unwrap();
        assert_eq!(c, IniCalcul { octets: Some(b"LooseFileLoader_Enabled=true\r\n".to_vec()), valeur_avant: None, cree: true, section_ajoutee: false });
        let mut refuser = ic();
        refuser.creer_si_absent = false;
        assert!(ini_calculer(None, &refuser).is_err());
    }

    #[test]
    fn la_ligne_est_ajoutee_avec_les_fins_de_ligne_du_fichier() {
        let lf = b"FirstTime=false\nMenuKey=45\n";
        assert_eq!(ini_calculer(Some(lf), &ic()).unwrap().octets.unwrap(), b"FirstTime=false\nMenuKey=45\nLooseFileLoader_Enabled=true\n");
        let crlf_sans_fin = b"FirstTime=false\r\nMenuKey=45";
        assert_eq!(ini_calculer(Some(crlf_sans_fin), &ic()).unwrap().octets.unwrap(), b"FirstTime=false\r\nMenuKey=45\r\nLooseFileLoader_Enabled=true\r\n");
        // Le BOM est gardé.
        let bom = b"\xef\xbb\xbfA=1\r\n";
        assert_eq!(ini_calculer(Some(bom), &ic()).unwrap().octets.unwrap(), b"\xef\xbb\xbfA=1\r\nLooseFileLoader_Enabled=true\r\n");
    }

    #[test]
    fn une_valeur_existante_est_remplacee_sans_toucher_au_reste() {
        let o = b"A= 1 \r\nLooseFileLoader_Enabled=false\r\nB=2\r\n";
        let c = ini_calculer(Some(o), &ic()).unwrap();
        assert_eq!(c.octets.unwrap(), b"A= 1 \r\nLooseFileLoader_Enabled=true\r\nB=2\r\n");
        assert_eq!(c.valeur_avant.as_deref(), Some("false"));
        // Déjà la bonne valeur : rien à écrire.
        let deja = b"LooseFileLoader_Enabled=true\n";
        assert_eq!(ini_calculer(Some(deja), &ic()).unwrap(), IniCalcul { octets: None, valeur_avant: Some("true".into()), ..Default::default() });
        // La clé à la lettre : un espace avant le séparateur, une autre casse, une clé plus longue : ce n'est pas elle.
        let autres = b"LooseFileLoader_Enabled =false\nlooseFileLoader_Enabled=false\nLooseFileLoader_EnabledX=false\n";
        let c = ini_calculer(Some(autres), &ic()).unwrap();
        assert!(c.valeur_avant.is_none() && c.octets.unwrap().ends_with(b"LooseFileLoader_EnabledX=false\nLooseFileLoader_Enabled=true\n"));
        // En double, ou pas en UTF-8 : refusé.
        assert!(ini_calculer(Some(b"LooseFileLoader_Enabled=false\nLooseFileLoader_Enabled=true\n"), &ic()).is_err());
        assert!(ini_calculer(Some(b"A=\xff\xfe\n"), &ic()).is_err());
    }

    fn posee(avant: Option<&str>, cree: bool) -> IniPosee {
        IniPosee {
            racine: "jeu".into(),
            chemin: "re2_fw_config.txt".into(),
            cle: "LooseFileLoader_Enabled".into(),
            separateur: "=".into(),
            valeur_avant: avant.map(String::from),
            valeur_posee: "true".into(),
            cree,
            ..Default::default()
        }
    }

    #[test]
    fn le_retrait_remet_la_valeur_d_avant_seulement_si_c_est_encore_la_notre() {
        let o = b"A=1\r\nLooseFileLoader_Enabled=true\r\nB=2\r\n";
        assert_eq!(ini_retirer(Some(o), &posee(Some("false"), false)), IniRetrait::Ecrire(b"A=1\r\nLooseFileLoader_Enabled=false\r\nB=2\r\n".to_vec()));
        assert_eq!(ini_retirer(Some(o), &posee(None, false)), IniRetrait::Ecrire(b"A=1\r\nB=2\r\n".to_vec()));
        assert_eq!(ini_retirer(Some(o), &posee(Some("true"), false)), IniRetrait::Rien);
        // Changée par la personne (ou REFramework) : rien n'est touché.
        assert_eq!(ini_retirer(Some(b"LooseFileLoader_Enabled=false\r\n"), &posee(None, false)), IniRetrait::Changee);
        // Ligne ou fichier disparus : rien n'est touché.
        assert_eq!(ini_retirer(Some(b"A=1\r\n"), &posee(None, false)), IniRetrait::Disparue);
        assert_eq!(ini_retirer(None, &posee(None, true)), IniRetrait::Disparue);
        // Créé par Frogtend et devenu vide : retiré ; créé mais REFramework y a écrit d'autres réglages : seulement la ligne.
        assert_eq!(ini_retirer(Some(b"LooseFileLoader_Enabled=true\r\n"), &posee(None, true)), IniRetrait::Supprimer);
        assert_eq!(ini_retirer(Some(b"X=1\nLooseFileLoader_Enabled=true\n"), &posee(None, true)), IniRetrait::Ecrire(b"X=1\n".to_vec()));
    }

    #[test]
    fn la_pose_puis_le_retrait_rendent_le_fichier_d_avant() {
        for avant in [&b"A=1\r\nB=2\r\n"[..], b"A=1\nLooseFileLoader_Enabled=false\nB=2", b"\xef\xbb\xbfA=1\r\n"] {
            let c = ini_calculer(Some(avant), &ic()).unwrap();
            let p = IniPosee { valeur_avant: c.valeur_avant.clone(), ..posee(None, false) };
            let IniRetrait::Ecrire(apres) = ini_retirer(Some(&c.octets.unwrap()), &p) else { panic!() };
            assert_eq!(apres, avant);
        }
    }

    #[test]
    fn les_cles_d_outil_et_les_dll() {
        assert!(cle_outil_sure("reframework") && cle_outil_sure("fluffy") && cle_outil_sure("trainer_242"));
        // M5a : `trainer:<id>` (jamais servi) n'est plus une clé ; `trainer_<n>` seulement, avec des chiffres.
        assert!(!cle_outil_sure("trainer:242") && !cle_outil_sure("trainer:") && !cle_outil_sure("../x") && !cle_outil_sure("ReFramework") && !cle_outil_sure(""));
        assert!(cle_trainer_sure("trainer_1") && cle_trainer_sure("trainer_2"));
        for douteux in ["trainer_", "trainer_x", "trainer_1a", "trainer:1", "Trainer_1", "trainer_1234567890123", "fluffy"] {
            assert!(!cle_trainer_sure(douteux), "{douteux}");
        }
        assert_eq!(cle_manifeste_outil("reframework").len(), 16);
        assert_ne!(cle_manifeste_outil("reframework"), crate::mods::cle_nexus("residentevil42023", 12, 0));
        assert!(nom_dll_sur("dinput8.dll") && nom_dll_sur("DBGHELP.dll"));
        assert!(!nom_dll_sur("../dinput8.dll") && !nom_dll_sur("bin/dinput8.dll") && !nom_dll_sur("dinput8.exe") && !nom_dll_sur("C:dinput8.dll"));
    }

    #[test]
    fn un_autre_chargeur_deja_la_fait_refuser() {
        let d = tempfile::tempdir().unwrap();
        let noms = vec!["dinput8.dll".to_string()];
        verifier_dll_proxy(d.path(), &noms, &[]).unwrap();
        std::fs::write(d.path().join("dinput8.dll"), b"ASI Loader").unwrap();
        assert_eq!(verifier_dll_proxy(d.path(), &noms, &[]).unwrap_err().to_string(), CHARGEUR_EN_CONFLIT);
        // Posée par Frogtend (un manifeste la liste) : ce n'est pas un autre chargeur.
        verifier_dll_proxy(d.path(), &noms, &["DINPUT8.dll".into()]).unwrap();
        assert!(verifier_dll_proxy(d.path(), &["../x.dll".into()], &[]).is_err());
    }

    /// M3c : la clé `PresetPath` du plan RÉEL « Sharp and Colorful » (section GENERAL, utf-8-bom).
    fn preset_path() -> IniCle {
        let p: Value = serde_json::from_str(include_str!("../fixtures/nexus163/plan-skyrimse-102004-447467-pret-3b.json")).unwrap();
        IniCle::depuis(p["actions"].as_array().unwrap().iter().find(|a| a["action"] == "ini_cle").unwrap()).unwrap()
    }

    /// M3c : les deux clés de l'installation RÉELLE de ReShade (D5a, liste `dxgi`).
    fn cles_reshade() -> Vec<IniCle> {
        let r: Value = serde_json::from_str(include_str!("../fixtures/nexus163/registre-d5a-reshade.json")).unwrap();
        r["outils"][0]["installation"][0]["installations"]["dxgi"].as_array().unwrap().iter().filter(|a| a["action"] == "ini_cle").map(|a| IniCle::depuis(a).unwrap()).collect()
    }

    /// Pose des clés à la suite, en mémoire (comme une seule pose) ; rend les octets et les notes de chaque clé.
    fn poser_a_la_suite(avant: Option<&[u8]>, cles: &[IniCle]) -> (Vec<u8>, Vec<IniPosee>) {
        let mut courant = avant.map(<[u8]>::to_vec);
        let mut notes: Vec<IniPosee> = Vec::new();
        for ic in cles {
            let c = ini_calculer(courant.as_deref(), ic).unwrap();
            let cree = c.cree || notes.iter().any(|n| n.cree);
            let section_ajoutee = c.section_ajoutee || notes.iter().any(|n| n.section_ajoutee && meme_section(n.section.as_deref(), ic.section.as_deref()));
            notes.push(IniPosee {
                racine: "jeu".into(),
                chemin: "ReShade.ini".into(),
                cle: ic.cle.clone(),
                separateur: ic.separateur.clone(),
                valeur_avant: c.valeur_avant.clone(),
                valeur_posee: ic.valeur.clone(),
                cree,
                section: ic.section.clone(),
                section_ajoutee,
                ..Default::default()
            });
            if let Some(o) = c.octets {
                courant = Some(o);
            }
        }
        (courant.unwrap(), notes)
    }

    fn retirer_a_la_suite(mut o: Vec<u8>, notes: &[IniPosee]) -> Option<Vec<u8>> {
        for n in notes {
            match ini_retirer(Some(&o), n) {
                IniRetrait::Ecrire(x) => o = x,
                IniRetrait::Supprimer => return None,
                autre => panic!("{autre:?}"),
            }
        }
        Some(o)
    }

    #[test]
    fn reshade_ini_est_cree_au_format_reel_et_ses_cles_s_ajoutent_dans_leur_section() {
        let pp = preset_path();
        assert_eq!((pp.section.as_deref(), pp.bom, pp.separateur.as_str()), (Some("GENERAL"), true, "="));
        let mut cles = cles_reshade();
        cles.push(pp);
        let (o, notes) = poser_a_la_suite(None, &cles);
        assert_eq!(
            o,
            b"\xef\xbb\xbf[GENERAL]\r\nEffectSearchPaths=.\\reshade-shaders\\Shaders\\**\r\nTextureSearchPaths=.\\reshade-shaders\\Textures\\**\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n\r\n\r\n"
        );
        assert!(notes.iter().all(|n| n.cree && n.section_ajoutee));
        // Retirées à la suite : le fichier créé ne garde rien, il est retiré.
        assert_eq!(retirer_a_la_suite(o, &notes), None);
        // `refuser` : un fichier absent n'est jamais créé.
        let mut r = preset_path();
        r.creer_si_absent = false;
        assert!(ini_calculer(None, &r).is_err());
    }

    #[test]
    fn une_cle_de_section_n_est_cherchee_que_dans_sa_section() {
        let pp = preset_path();
        // La même clé dans une AUTRE section (et hors section) : pas la nôtre ; ajoutée dans GENERAL, après sa dernière
        // ligne non vide.
        let o: &[u8] = b"PresetPath=hors\r\n[INPUT]\r\nPresetPath=input\r\n\r\n[GENERAL]\r\nA=1\r\n\r\n[OVERLAY]\r\nB=2\r\n";
        let c = ini_calculer(Some(o), &pp).unwrap();
        assert_eq!(c.valeur_avant, None);
        assert_eq!(
            c.octets.unwrap(),
            b"PresetPath=hors\r\n[INPUT]\r\nPresetPath=input\r\n\r\n[GENERAL]\r\nA=1\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n\r\n[OVERLAY]\r\nB=2\r\n"
        );
        // Présente dans sa section : remplacée là, le reste intact ; la valeur d'avant notée.
        let o: &[u8] = b"\xef\xbb\xbf[GENERAL]\r\nPresetPath=.\\ancien.ini\r\n[INPUT]\r\nPresetPath=x\r\n";
        let c = ini_calculer(Some(o), &pp).unwrap();
        assert_eq!(c.valeur_avant.as_deref(), Some(".\\ancien.ini"));
        assert_eq!(c.octets.unwrap(), b"\xef\xbb\xbf[GENERAL]\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n[INPUT]\r\nPresetPath=x\r\n");
        // Une section vide (en-tête seul, en fin sans fin de ligne) : la clé va juste après l'en-tête.
        let c = ini_calculer(Some(b"[GENERAL]"), &pp).unwrap();
        assert_eq!(c.octets.unwrap(), b"[GENERAL]\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n");
        // Deux fois la section, ou deux fois la clé dans la section : rien n'est touché.
        assert!(ini_calculer(Some(b"[GENERAL]\r\nA=1\r\n[GENERAL]\r\nB=2\r\n"), &pp).is_err());
        assert!(ini_calculer(Some(b"[GENERAL]\r\nPresetPath=a\r\nPresetPath=b\r\n"), &pp).is_err());
        // Prudence : [General] et [GENERAL] sont la même section (deux en-têtes : refus) ; la clé y est trouvée.
        assert!(ini_calculer(Some(b"[General]\r\nPresetPath=a\r\n[GENERAL]\r\nB=2\r\n"), &pp).is_err());
        assert_eq!(ini_calculer(Some(b"[General]\r\nPresetPath=a\r\n"), &pp).unwrap().valeur_avant.as_deref(), Some("a"));
        assert!(meme_section(Some("General"), Some("GENERAL")) && meme_section(None, None) && !meme_section(Some("A"), None));
        // Blancs autour de l'en-tête tolérés.
        let c = ini_calculer(Some(b"  [GENERAL]  \nA=1\n"), &pp).unwrap();
        assert_eq!(c.octets.unwrap(), b"  [GENERAL]  \nA=1\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\n");
    }

    #[test]
    fn une_section_absente_est_ajoutee_a_la_fin_et_le_bom_est_garde_tel_quel() {
        let mut cles = cles_reshade();
        cles.push(preset_path());
        for avant in [&b"\xef\xbb\xbf[INPUT]\r\nKeyOverlay=36,0,0,0\r\n\r\n"[..], b"[INPUT]\nKeyOverlay=36\n", b"[INPUT]\r\nKeyOverlay=36", b"", b"\xef\xbb\xbf"] {
            let (o, notes) = poser_a_la_suite(Some(avant), &cles);
            // Le BOM : celui du fichier (jamais ajouté ni retiré).
            assert_eq!(o.starts_with(b"\xef\xbb\xbf"), avant.starts_with(b"\xef\xbb\xbf"), "{avant:?}");
            assert!(String::from_utf8_lossy(&o).contains("[GENERAL]"));
            assert!(notes.iter().all(|n| !n.cree && n.section_ajoutee));
            // Retirées à la suite : la section ajoutée part avec son en-tête, le fichier redevient celui d'avant (une fin
            // de ligne ajoutée à un fichier qui n'en avait pas reste).
            let apres = retirer_a_la_suite(o, &notes).unwrap();
            if avant.ends_with(b"\n") || avant.is_empty() || avant == b"\xef\xbb\xbf" {
                assert_eq!(apres, avant, "{avant:?}");
            } else {
                assert_eq!(apres, [avant, b"\r\n"].concat());
            }
        }
        // Une section ajoutée à un fichier en LF : ses lignes en LF.
        let (o, _) = poser_a_la_suite(Some(b"[INPUT]\nK=1\n"), &[preset_path()]);
        assert_eq!(o, b"[INPUT]\nK=1\n[GENERAL]\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\n\n");
    }

    #[test]
    fn le_retrait_d_une_cle_de_section_respecte_les_regles_du_lot_1() {
        let pp = preset_path();
        let note = |avant: Option<&str>| IniPosee {
            racine: "jeu".into(),
            chemin: "ReShade.ini".into(),
            cle: "PresetPath".into(),
            separateur: "=".into(),
            valeur_avant: avant.map(String::from),
            valeur_posee: pp.valeur.clone(),
            section: Some("GENERAL".into()),
            ..Default::default()
        };
        let o = b"[GENERAL]\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\nA=1\r\n";
        // La valeur d'avant remise seulement si c'est encore la nôtre.
        assert_eq!(ini_retirer(Some(o), &note(Some(".\\ancien.ini"))), IniRetrait::Ecrire(b"[GENERAL]\r\nPresetPath=.\\ancien.ini\r\nA=1\r\n".to_vec()));
        assert_eq!(ini_retirer(Some(b"[GENERAL]\r\nPresetPath=.\\autre.ini\r\n"), &note(None)), IniRetrait::Changee);
        // Dans une autre section seulement, ou section disparue : la ligne a disparu, rien n'est touché.
        assert_eq!(ini_retirer(Some(b"[INPUT]\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n"), &note(None)), IniRetrait::Disparue);
        assert_eq!(ini_retirer(Some(b"[GENERAL]\r\nA=1\r\n"), &note(None)), IniRetrait::Disparue);
        // Une section en double : rien n'est touché.
        assert_eq!(ini_retirer(Some(b"[GENERAL]\r\n[GENERAL]\r\n"), &note(None)), IniRetrait::Changee);
        // Une section qui n'est pas « ajoutée par Frogtend » garde son en-tête même vide.
        assert_eq!(ini_retirer(Some(b"[GENERAL]\r\nPresetPath=.\\Sharp and Colorful ReShade for Azurite Weathers II.ini\r\n"), &note(None)), IniRetrait::Ecrire(b"[GENERAL]\r\n".to_vec()));
        // Créé par Frogtend mais ReShade y a écrit d'autres réglages : seulement nos lignes partent.
        let mut cles = cles_reshade();
        cles.push(preset_path());
        let (o, notes) = poser_a_la_suite(None, &cles);
        let mut avec = o.clone();
        avec.extend_from_slice(b"[INPUT]\r\nKeyOverlay=36,0,0,0\r\n\r\n");
        assert_eq!(retirer_a_la_suite(avec, &notes).unwrap(), b"\xef\xbb\xbf[INPUT]\r\nKeyOverlay=36,0,0,0\r\n\r\n");
    }

    #[test]
    fn l_en_tete_pe_dit_64_bits_sans_jamais_executer() {
        let d = tempfile::tempdir().unwrap();
        let pe = |machine: u16, magic: u16, e_lfanew: u32| {
            let mut v = vec![0u8; 0x200];
            v[..2].copy_from_slice(b"MZ");
            v[0x3c..0x40].copy_from_slice(&e_lfanew.to_le_bytes());
            let e = e_lfanew as usize;
            if e + 26 <= v.len() {
                v[e..e + 4].copy_from_slice(b"PE\0\0");
                v[e + 4..e + 6].copy_from_slice(&machine.to_le_bytes());
                v[e + 24..e + 26].copy_from_slice(&magic.to_le_bytes());
            }
            v
        };
        let f = d.path().join("jeu.exe");
        for (octets, attendu) in [
            (pe(0x8664, 0x20b, 0x80), Bits::Soixante4),
            (pe(0x8664, 0x20b, 0x100), Bits::Soixante4),
            (pe(0x014c, 0x10b, 0x80), Bits::Autre),
            (pe(0x8664, 0x10b, 0x80), Bits::Autre),
            (pe(0xaa64, 0x20b, 0x80), Bits::Autre),
            (pe(0x8664, 0x20b, 0x1f0), Bits::Illisible),
            (pe(0x8664, 0x20b, 0x10), Bits::Illisible),
            (pe(0x8664, 0x20b, 0x7fff_ffff), Bits::Illisible),
            (b"MZ".to_vec(), Bits::Illisible),
            (b"ZM\0\0".repeat(64), Bits::Illisible),
        ] {
            std::fs::write(&f, &octets).unwrap();
            assert_eq!(bits_du_programme(&f), attendu, "{:?}", &octets[..8.min(octets.len())]);
        }
        // M5a : 64 ou 32 bits exactement (x64 ou x86) ; une autre machine ou un en-tête mêlé : inconnu.
        for (octets, attendu) in [
            (pe(0x8664, 0x20b, 0x80), Some(64)),
            (pe(0x014c, 0x10b, 0x80), Some(32)),
            (pe(0x014c, 0x20b, 0x80), None),
            (pe(0xaa64, 0x20b, 0x80), None),
            (pe(0x8664, 0x20b, 0x1f0), None),
        ] {
            std::fs::write(&f, &octets).unwrap();
            assert_eq!(bits_exacts(&f), attendu);
        }
        // Un « PE » abîmé, un dossier, un fichier absent : illisible.
        let mut abime = pe(0x8664, 0x20b, 0x80);
        abime[0x81] = b'X';
        std::fs::write(&f, abime).unwrap();
        assert_eq!(bits_du_programme(&f), Bits::Illisible);
        assert_eq!(bits_du_programme(d.path()), Bits::Illisible);
        assert_eq!(bits_du_programme(&d.path().join("absent.exe")), Bits::Illisible);
    }

    #[test]
    fn les_cles_des_paquets_d_effets_sont_sures() {
        for c in ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx", "reshade_fx_pd80", "reshade_fx_gshadeshaders"] {
            assert!(cle_outil_sure(c), "{c}");
        }
        for c in ["reshade_fx:sweetfx", "reshade_fx_Sweet", "reshade_fx_a-b", "reshade_fx_a b", "reshade_fx_../x"] {
            assert!(!cle_outil_sure(c), "{c}");
        }
    }

    #[test]
    fn la_date_iso() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00+00:00");
        // Le 25/11/2026 à 16:00 (Paris, +01:00) = 15:00 UTC (horloge des tests du relais).
        assert_eq!(iso_utc(1_795_618_800), "2026-11-25T15:00:00+00:00");
        assert_eq!(crate::nexus_relais::iso_vers_unix(&iso_utc(1_795_618_800)), Some(1_795_618_800));
    }
}
