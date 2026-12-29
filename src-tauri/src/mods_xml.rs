//! Lot 1.77 (29/12, forme définitive envoyée à Firehouse) : l'action de plan `xml_valeur` — UNE valeur écrite dans un
//! fichier XML d'outil (exemple : `Config/TargetGame` = `4` dans `Config.xml` de BodySlide, livré avec `-1`).
//!
//! Modèle : `ini_cle` (mods_outils.rs). Frogtend note le texte d'avant (tel quel, octet pour octet) ou « absent » ; au
//! retrait, il ne le remet QUE si la valeur actuelle est encore la sienne. Il ne remet JAMAIS le fichier entier.
//!
//! L'analyse est STRICTE et écrite à la main (aucune dépendance nouvelle ; précédent `cemu.rs`) : refus d'un DOCTYPE,
//! d'une section CDATA, d'un encodage autre que UTF-8 (le BOM est permis et gardé), d'une entité inconnue, d'un élément
//! visé trouvé plusieurs fois (lui ou un de ses parents), d'un élément visé qui contient des sous-éléments ou un
//! commentaire, d'un fichier de plus de 4 Mo ou illisible. Commentaires et attributs ailleurs : tolérés et gardés à
//! l'octet près — seul le texte de l'élément visé est réécrit, ou les éléments manquants insérés.
//!
//! Fonctions pures : la pose et le retrait (copie avant, écriture seulement si le fichier n'a pas changé) passent par
//! `mods.rs`.

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Un fichier XML plus gros que ceci n'est jamais lu.
pub const FICHIER_XML_MAX: u64 = 4 * 1024 * 1024;

/// Au plus ce nombre de niveaux dans `element`.
pub const NIVEAUX_MAX: usize = 8;

const BOM: &[u8] = b"\xef\xbb\xbf";

fn illisible() -> Erreur {
    Erreur::Refus("Le plan de pose de ce mod est illisible : rien n'est installé.".into())
}

fn refus_fichier(quoi: &str) -> Erreur {
    Erreur::Refus(format!("Le fichier de réglages de l'outil {quoi} : Frogtend n'y touche pas. Rien n'est installé."))
}

/// Un nom d'élément sûr : `[A-Za-z_][A-Za-z0-9_.-]{0,63}` (jamais d'espace de noms « : »).
pub fn nom_element_sur(n: &str) -> bool {
    let b = n.as_bytes();
    (1..=64).contains(&b.len()) && (b[0].is_ascii_alphabetic() || b[0] == b'_') && b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-'))
}

/// Une valeur sûre : une ligne, au plus 256 caractères, sans caractère de contrôle.
pub fn valeur_sure(v: &str) -> bool {
    v.chars().count() <= 256 && !v.chars().any(char::is_control)
}

/// L'action `xml_valeur {racine, chemin, element, valeur, si_absent}`.
#[derive(Debug, Clone, PartialEq)]
pub struct XmlValeur {
    /// `outil` (le dossier de l'outil) ou `jeu` (la racine du jeu).
    pub racine: String,
    /// Relatif à la racine, extension `.xml`.
    pub chemin: String,
    /// Les noms des éléments, de la racine du document à l'élément visé.
    pub element: Vec<String>,
    pub valeur: String,
    /// `si_absent: "creer"` (les éléments manquants sont créés ; fichier absent : fichier minimal) ou `"refuser"`.
    pub creer_si_absent: bool,
}

impl XmlValeur {
    /// Lit et revérifie l'action ; tout écart (champ inconnu ou manquant, chemin dangereux, autre extension, nom
    /// d'élément non sûr, XPath, attribut, espace de noms, valeur sur plusieurs lignes) : refus du plan entier.
    pub fn depuis(a: &Value) -> Resultat<Self> {
        let o = a.as_object().ok_or_else(illisible)?;
        if o.keys().any(|k| !["action", "racine", "chemin", "element", "valeur", "si_absent"].contains(&k.as_str())) {
            return Err(illisible());
        }
        let texte = |k: &str| o.get(k).and_then(Value::as_str).ok_or_else(illisible);
        let racine = texte("racine")?;
        if racine != "outil" && racine != "jeu" {
            return Err(illisible());
        }
        let chemin = texte("chemin")?;
        if !crate::mods_outils::fichier_relatif_sur(chemin) || !chemin.to_ascii_lowercase().ends_with(".xml") {
            return Err(illisible());
        }
        let element: Vec<String> = texte("element")?.split('/').map(String::from).collect();
        if element.is_empty() || element.len() > NIVEAUX_MAX || !element.iter().all(|n| nom_element_sur(n)) {
            return Err(illisible());
        }
        let valeur = texte("valeur")?;
        if !valeur_sure(valeur) {
            return Err(illisible());
        }
        let creer_si_absent = match texte("si_absent")? {
            "creer" => true,
            "refuser" => false,
            _ => return Err(illisible()),
        };
        Ok(XmlValeur { racine: racine.into(), chemin: chemin.into(), element, valeur: valeur.into(), creer_si_absent })
    }
}

/// Une valeur XML écrite par Frogtend (notée au manifeste du mod qui l'exige).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct XmlPosee {
    /// La BASE du fichier (`jeu`) et son chemin relatif à elle.
    pub racine: String,
    pub chemin: String,
    /// `Config/TargetGame`.
    pub element: String,
    pub valeur_posee: String,
    /// Le texte d'avant, TEL QUEL (entités comprises) ; `None` : l'élément n'existait pas (créé par Frogtend).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brut_avant: Option<String>,
    /// L'élément visé était vide et auto-fermant (`<X a="1"/>`) : sa balise d'origine, gardée pour la remettre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_fermant: Option<String>,
    /// L'élément était absent : le premier niveau créé par Frogtend (`0` : le fichier entier a été créé).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub niveau_cree: Option<usize>,
}

impl XmlPosee {
    pub fn noms(&self) -> Vec<String> {
        self.element.split('/').map(String::from).collect()
    }

    /// Une note qu'on peut croire (relue d'un manifeste).
    pub fn saine(&self) -> bool {
        let noms = self.noms();
        self.chemin.to_ascii_lowercase().ends_with(".xml")
            && !noms.is_empty()
            && noms.len() <= NIVEAUX_MAX
            && noms.iter().all(|n| nom_element_sur(n))
            && valeur_sure(&self.valeur_posee)
            && self.brut_avant.as_deref().is_none_or(|b| !b.contains('<') && b.len() <= 64 * 1024)
            && self.auto_fermant.as_deref().is_none_or(|t| t.starts_with('<') && t.ends_with("/>") && t.len() <= 64 * 1024)
            && self.niveau_cree.is_none_or(|k| k < noms.len())
            && (self.niveau_cree.is_some() != self.brut_avant.is_some())
    }
}

/// Échappe une valeur pour du texte XML (`&`, `<`, `>`, `"`, `'`).
pub fn echapper(v: &str) -> String {
    let mut r = String::with_capacity(v.len());
    for c in v.chars() {
        match c {
            '&' => r.push_str("&amp;"),
            '<' => r.push_str("&lt;"),
            '>' => r.push_str("&gt;"),
            '"' => r.push_str("&quot;"),
            '\'' => r.push_str("&apos;"),
            c => r.push(c),
        }
    }
    r
}

/// Décode le texte d'un élément (les 5 entités prédéfinies et les références numériques) ; une autre entité : `None`.
fn decoder(t: &str) -> Option<String> {
    let mut r = String::with_capacity(t.len());
    let mut reste = t;
    while let Some(i) = reste.find('&') {
        r.push_str(&reste[..i]);
        let apres = &reste[i + 1..];
        let fin = apres.find(';')?;
        let ent = &apres[..fin];
        let c = match ent {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let n = if let Some(h) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")) {
                    (!h.is_empty() && h.len() <= 6).then(|| u32::from_str_radix(h, 16).ok()).flatten()?
                } else if let Some(d) = ent.strip_prefix('#') {
                    (!d.is_empty() && d.len() <= 7 && d.bytes().all(|b| b.is_ascii_digit())).then(|| d.parse().ok()).flatten()?
                } else {
                    return None;
                };
                char::from_u32(n)?
            }
        };
        r.push(c);
        reste = &apres[fin + 1..];
    }
    r.push_str(reste);
    Some(r)
}

/// Un élément du document (positions en octets dans le texte sans BOM).
#[derive(Debug, Clone)]
struct Elem {
    nom: String,
    /// Le « < » de la balise ouvrante.
    debut: usize,
    /// Juste après le « > » de la balise ouvrante.
    fin_ouvrante: usize,
    /// Le « </ » de la balise fermante (auto-fermant : la position du « / » de « /> »).
    debut_fermante: usize,
    /// Juste après le dernier « > ».
    fin: usize,
    auto: bool,
    enfants: Vec<usize>,
    /// Un commentaire ou une instruction directement dedans.
    autre: bool,
    /// Du texte non blanc directement dedans.
    texte: bool,
}

/// Analyse stricte ; rend les éléments (le premier est la racine du document).
fn analyser(t: &str) -> Resultat<Vec<Elem>> {
    let mal = || refus_fichier("n'a pas la forme attendue");
    let b = t.as_bytes();
    let mut i = 0usize;
    let mut elems: Vec<Elem> = Vec::new();
    let mut pile: Vec<usize> = Vec::new();
    // La déclaration, seulement tout au début : encodage absent ou UTF-8.
    if t.starts_with("<?xml") && b.get(5).is_some_and(|c| c.is_ascii_whitespace() || *c == b'?') {
        let fin = t.find("?>").ok_or_else(mal)?;
        let decl = &t[5..fin];
        if let Some(k) = decl.find("encoding") {
            let r = decl[k + 8..].trim_start().strip_prefix('=').ok_or_else(mal)?.trim_start();
            let q = r.chars().next().filter(|q| *q == '"' || *q == '\'').ok_or_else(mal)?;
            let v = &r[1..r[1..].find(q).ok_or_else(mal)? + 1];
            if !v.eq_ignore_ascii_case("utf-8") {
                return Err(refus_fichier("n'est pas en UTF-8"));
            }
        }
        i = fin + 2;
    }
    let mut racine_vue = false;
    while i < b.len() {
        if b[i] != b'<' {
            // Du texte : jamais hors de la racine (sauf des blancs) ; entités valables.
            let fin = t[i..].find('<').map(|k| i + k).unwrap_or(b.len());
            let morceau = &t[i..fin];
            if decoder(morceau).is_none() {
                return Err(mal());
            }
            match pile.last() {
                Some(&p) => elems[p].texte |= !morceau.trim().is_empty(),
                None if !morceau.trim().is_empty() => return Err(mal()),
                None => {}
            }
            i = fin;
            continue;
        }
        let reste = &t[i..];
        if reste.starts_with("<!--") {
            let fin = reste[4..].find("-->").ok_or_else(mal)? + 4 + 3;
            if let Some(&p) = pile.last() {
                elems[p].autre = true;
            }
            i += fin;
        } else if reste.starts_with("<![CDATA[") {
            return Err(refus_fichier("contient une section CDATA"));
        } else if reste.starts_with("<!") {
            return Err(refus_fichier("contient une déclaration de document (DOCTYPE)"));
        } else if reste.starts_with("<?") {
            let fin = reste.find("?>").ok_or_else(mal)? + 2;
            let cible: String = reste[2..].chars().take_while(|c| !c.is_whitespace() && *c != '?').collect();
            if cible.eq_ignore_ascii_case("xml") {
                return Err(mal());
            }
            if let Some(&p) = pile.last() {
                elems[p].autre = true;
            }
            i += fin;
        } else if let Some(r) = reste.strip_prefix("</") {
            let fin = r.find('>').ok_or_else(mal)?;
            let nom = r[..fin].trim_end();
            let p = pile.pop().ok_or_else(mal)?;
            if elems[p].nom != nom || nom.is_empty() {
                return Err(mal());
            }
            elems[p].debut_fermante = i;
            elems[p].fin = i + 2 + fin + 1;
            i = elems[p].fin;
        } else {
            // Une balise ouvrante : nom, attributs entre guillemets, « > » ou « /> ».
            if pile.is_empty() && racine_vue {
                return Err(mal());
            }
            let nom: String = reste[1..].chars().take_while(|c| !c.is_whitespace() && *c != '/' && *c != '>').collect();
            if nom.is_empty() || nom.contains(['<', '&', '"', '\'', '=']) {
                return Err(mal());
            }
            let mut k = i + 1 + nom.len();
            let auto;
            let slash;
            loop {
                while k < b.len() && b[k].is_ascii_whitespace() {
                    k += 1;
                }
                match b.get(k) {
                    Some(b'>') => {
                        auto = false;
                        slash = k;
                        k += 1;
                        break;
                    }
                    Some(b'/') if b.get(k + 1) == Some(&b'>') => {
                        auto = true;
                        slash = k;
                        k += 2;
                        break;
                    }
                    Some(_) => {
                        // Un attribut : nom, « = », valeur entre guillemets (sans « < »).
                        let n0 = k;
                        while k < b.len() && !b[k].is_ascii_whitespace() && b[k] != b'=' && b[k] != b'>' && b[k] != b'/' {
                            k += 1;
                        }
                        if k == n0 {
                            return Err(mal());
                        }
                        while k < b.len() && b[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        if b.get(k) != Some(&b'=') {
                            return Err(mal());
                        }
                        k += 1;
                        while k < b.len() && b[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        let q = *b.get(k).filter(|q| **q == b'"' || **q == b'\'').ok_or_else(mal)?;
                        let fin = t[k + 1..].find(q as char).ok_or_else(mal)? + k + 1;
                        if t[k + 1..fin].contains('<') || decoder(&t[k + 1..fin]).is_none() {
                            return Err(mal());
                        }
                        k = fin + 1;
                    }
                    None => return Err(mal()),
                }
            }
            let n = elems.len();
            elems.push(Elem { nom, debut: i, fin_ouvrante: k, debut_fermante: if auto { slash } else { 0 }, fin: if auto { k } else { 0 }, auto, enfants: Vec::new(), autre: false, texte: false });
            if let Some(&p) = pile.last() {
                elems[p].enfants.push(n);
            }
            racine_vue = true;
            if !auto {
                pile.push(n);
            }
            i = k;
        }
    }
    if !pile.is_empty() || elems.is_empty() {
        return Err(mal());
    }
    Ok(elems)
}

/// Où en est le chemin d'éléments dans le document.
enum Trouve {
    /// L'élément visé (son index).
    Cible(usize),
    /// Il manque à partir du niveau `niveau` ; `parent` : l'élément du niveau d'avant.
    Manque { niveau: usize, parent: usize },
}

fn trouver(elems: &[Elem], noms: &[String]) -> Resultat<Trouve> {
    if elems[0].nom != noms[0] {
        return Err(refus_fichier("n'a pas l'élément racine attendu"));
    }
    let mut cur = 0usize;
    for (k, n) in noms.iter().enumerate().skip(1) {
        let siens: Vec<usize> = elems[cur].enfants.iter().copied().filter(|e| elems[*e].nom == *n).collect();
        match siens.as_slice() {
            [] => return Ok(Trouve::Manque { niveau: k, parent: cur }),
            [e] => cur = *e,
            _ => return Err(refus_fichier("contient plusieurs fois le réglage visé")),
        }
    }
    Ok(Trouve::Cible(cur))
}

/// La chaîne d'éléments `<B><C>valeur</C></B>` (sans aucun blanc : le retrait la retire à l'octet près).
fn chaine(noms: &[String], valeur: &str) -> String {
    let mut r = String::new();
    for n in noms {
        r.push('<');
        r.push_str(n);
        r.push('>');
    }
    r.push_str(&echapper(valeur));
    for n in noms.iter().rev() {
        r.push_str("</");
        r.push_str(n);
        r.push('>');
    }
    r
}

/// Le fichier minimal créé par Frogtend (UTF-8, sans BOM, CRLF).
pub fn document_minimal(noms: &[String], valeur: &str) -> Vec<u8> {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n{}\r\n", chaine(noms, valeur)).into_bytes()
}

/// Ce que la pose d'une valeur changerait (pur ; rien n'est écrit).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XmlCalcul {
    /// Les octets à écrire ; `None` : la valeur y est déjà.
    pub octets: Option<Vec<u8>>,
    pub brut_avant: Option<String>,
    pub auto_fermant: Option<String>,
    pub niveau_cree: Option<usize>,
}

/// Le texte d'un fichier : (BOM, corps) ; pas en UTF-8 : refus.
fn corps(o: &[u8]) -> Resultat<(&[u8], &str)> {
    let (bom, c) = if o.starts_with(BOM) { (&o[..3], &o[3..]) } else { (&o[..0], o) };
    let t = std::str::from_utf8(c).map_err(|_| refus_fichier("n'est pas lisible (pas en UTF-8)"))?;
    Ok((bom, t))
}

fn recoller(bom: &[u8], t: &str, de: usize, a: usize, par: &str) -> Vec<u8> {
    let mut r = Vec::with_capacity(bom.len() + t.len() + par.len());
    r.extend_from_slice(bom);
    r.extend_from_slice(t[..de].as_bytes());
    r.extend_from_slice(par.as_bytes());
    r.extend_from_slice(t[a..].as_bytes());
    r
}

/// Calcule la pose d'une valeur (`avant` : `None` si le fichier n'existe pas).
pub fn xml_calculer(avant: Option<&[u8]>, x: &XmlValeur) -> Resultat<XmlCalcul> {
    let Some(o) = avant else {
        if !x.creer_si_absent {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil n'existe pas encore (lance l'outil une fois) : rien n'est installé.".into()));
        }
        return Ok(XmlCalcul { octets: Some(document_minimal(&x.element, &x.valeur)), niveau_cree: Some(0), ..Default::default() });
    };
    if o.len() as u64 > FICHIER_XML_MAX {
        return Err(refus_fichier("est démesuré"));
    }
    let (bom, t) = corps(o)?;
    let elems = analyser(t)?;
    match trouver(&elems, &x.element)? {
        Trouve::Cible(c) => {
            let e = &elems[c];
            if !e.enfants.is_empty() || e.autre {
                return Err(refus_fichier("range ce réglage d'une façon inattendue"));
            }
            let esc = echapper(&x.valeur);
            if e.auto {
                if x.valeur.is_empty() {
                    return Ok(XmlCalcul { octets: None, brut_avant: Some(String::new()), ..Default::default() });
                }
                let ouvrante = &t[e.debut..e.debut_fermante];
                let par = format!("{ouvrante}>{esc}</{}>", e.nom);
                return Ok(XmlCalcul { octets: Some(recoller(bom, t, e.debut, e.fin, &par)), brut_avant: Some(String::new()), auto_fermant: Some(t[e.debut..e.fin].to_string()), niveau_cree: None });
            }
            let brut = &t[e.fin_ouvrante..e.debut_fermante];
            if decoder(brut).as_deref() == Some(x.valeur.as_str()) {
                return Ok(XmlCalcul { octets: None, brut_avant: Some(brut.to_string()), ..Default::default() });
            }
            Ok(XmlCalcul { octets: Some(recoller(bom, t, e.fin_ouvrante, e.debut_fermante, &esc)), brut_avant: Some(brut.to_string()), ..Default::default() })
        }
        Trouve::Manque { niveau, parent } => {
            if !x.creer_si_absent {
                return Err(Erreur::Refus("Le fichier de réglages de l'outil n'a pas encore ce réglage (lance l'outil une fois) : rien n'est installé.".into()));
            }
            let p = &elems[parent];
            if p.auto || p.texte {
                return Err(refus_fichier("range ce réglage d'une façon inattendue"));
            }
            let par = chaine(&x.element[niveau..], &x.valeur);
            Ok(XmlCalcul { octets: Some(recoller(bom, t, p.debut_fermante, p.debut_fermante, &par)), niveau_cree: Some(niveau), ..Default::default() })
        }
    }
}

/// Ce que le retrait d'une valeur fait au fichier (pur).
#[derive(Debug, Clone, PartialEq)]
pub enum XmlRetrait {
    Ecrire(Vec<u8>),
    /// Le fichier, créé par Frogtend, est encore exactement celui qu'il a écrit : il est retiré.
    Supprimer,
    /// Rien à faire (le texte d'avant est déjà là).
    Rien,
    /// L'élément (ou le fichier) a disparu : rien n'est touché (`ligne_disparue`).
    Disparue,
    /// La valeur a changé depuis, ou le fichier n'a plus la forme attendue : rien n'est touché.
    Changee,
}

/// Calcule le retrait : seulement si la valeur actuelle est ENCORE celle posée. Le texte d'avant est remis tel quel
/// (une balise auto-fermante d'origine : remise si la balise ouvrante n'a pas changé, sinon le texte est vidé) ; un
/// élément créé est retiré seulement s'il est encore EXACTEMENT celui écrit par Frogtend ; un fichier créé et inchangé
/// est retiré.
pub fn xml_retirer(actuel: Option<&[u8]>, p: &XmlPosee) -> XmlRetrait {
    let Some(o) = actuel else { return XmlRetrait::Disparue };
    let noms = p.noms();
    if p.niveau_cree == Some(0) && o == document_minimal(&noms, &p.valeur_posee).as_slice() {
        return XmlRetrait::Supprimer;
    }
    let Ok((bom, t)) = corps(o) else { return XmlRetrait::Changee };
    let Ok(elems) = analyser(t) else { return XmlRetrait::Changee };
    let c = match trouver(&elems, &noms) {
        Ok(Trouve::Cible(c)) => c,
        Ok(Trouve::Manque { .. }) => return XmlRetrait::Disparue,
        Err(_) => return XmlRetrait::Changee,
    };
    let e = &elems[c];
    if !e.enfants.is_empty() || e.autre {
        return XmlRetrait::Changee;
    }
    let actuelle = if e.auto { Some(String::new()) } else { decoder(&t[e.fin_ouvrante..e.debut_fermante]) };
    if actuelle.as_deref() != Some(p.valeur_posee.as_str()) {
        return XmlRetrait::Changee;
    }
    if let Some(avant) = &p.brut_avant {
        if let Some(balise) = &p.auto_fermant {
            // La balise ouvrante écrite par Frogtend : celle d'origine sans « /> », suivie de « > ».
            let slash = balise.rfind('/').unwrap_or(balise.len());
            let attendue = format!("{}>", &balise[..slash]);
            if !e.auto && t[e.debut..e.fin_ouvrante] == attendue {
                return XmlRetrait::Ecrire(recoller(bom, t, e.debut, e.fin, balise));
            }
            return if e.auto { XmlRetrait::Rien } else { XmlRetrait::Ecrire(recoller(bom, t, e.fin_ouvrante, e.debut_fermante, "")) };
        }
        if e.auto || t[e.fin_ouvrante..e.debut_fermante] == *avant {
            return XmlRetrait::Rien;
        }
        return XmlRetrait::Ecrire(recoller(bom, t, e.fin_ouvrante, e.debut_fermante, avant));
    }
    // Créé par Frogtend : l'élément du premier niveau créé (au moins le niveau 1), s'il est encore exactement le sien.
    let k = p.niveau_cree.unwrap_or(0).max(1);
    if k >= noms.len() {
        return XmlRetrait::Changee;
    }
    let mut cur = 0usize;
    for n in noms.iter().take(k + 1).skip(1) {
        match elems[cur].enfants.iter().copied().find(|x| elems[*x].nom == *n) {
            Some(x) => cur = x,
            None => return XmlRetrait::Changee,
        }
    }
    let e = &elems[cur];
    if t[e.debut..e.fin] != chaine(&noms[k..], &p.valeur_posee) {
        return XmlRetrait::Changee;
    }
    XmlRetrait::Ecrire(recoller(bom, t, e.debut, e.fin, ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn action(element: &str, valeur: &str) -> Value {
        json!({"action": "xml_valeur", "racine": "outil", "chemin": "Config.xml", "element": element, "valeur": valeur, "si_absent": "creer"})
    }

    fn xv(element: &str, valeur: &str) -> XmlValeur {
        XmlValeur::depuis(&action(element, valeur)).unwrap()
    }

    /// Le `Config.xml` livré avec BodySlide (forme réelle : `TargetGame` à -1 ; le reste abrégé).
    const CONFIG: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Config>\r\n    <!-- réglages -->\r\n    <TargetGame>-1</TargetGame>\r\n    <WarnMissingGamePath>true</WarnMissingGamePath>\r\n    <GameDataPath />\r\n    <Anim a=\"1\" b='x &amp; y'>\r\n        <DefaultSkeletonReference>res\\skeleton.nif</DefaultSkeletonReference>\r\n    </Anim>\r\n</Config>\r\n";

    fn note(x: &XmlValeur, c: &XmlCalcul) -> XmlPosee {
        XmlPosee {
            racine: "jeu".into(),
            chemin: "Data/CalienteTools/BodySlide/Config.xml".into(),
            element: x.element.join("/"),
            valeur_posee: x.valeur.clone(),
            brut_avant: c.brut_avant.clone(),
            auto_fermant: c.auto_fermant.clone(),
            niveau_cree: c.niveau_cree,
        }
    }

    #[test]
    fn l_action_se_lit_strictement() {
        let x = xv("Config/TargetGame", "4");
        assert_eq!((x.racine.as_str(), x.element.len(), x.creer_si_absent), ("outil", 2, true));
        for (k, v) in [
            ("racine", json!("documents")),
            ("chemin", json!("../Config.xml")),
            ("chemin", json!("C:/Config.xml")),
            ("chemin", json!("Config.ini")),
            ("chemin", json!("Config/")),
            ("element", json!("Config//TargetGame")),
            ("element", json!("Config/@TargetGame")),
            ("element", json!("ns:Config/TargetGame")),
            ("element", json!("Config/Target Game")),
            ("element", json!("1Config")),
            ("element", json!("a/b/c/d/e/f/g/h/i")),
            ("element", json!("//Config")),
            ("valeur", json!("a\nb")),
            ("valeur", json!("x".repeat(257))),
            ("si_absent", json!("peut-etre")),
            ("en_trop", json!(1)),
        ] {
            let mut a = action("Config/TargetGame", "4");
            a[k] = v.clone();
            assert!(XmlValeur::depuis(&a).is_err(), "{k} = {v}");
        }
        for k in ["racine", "chemin", "element", "valeur", "si_absent"] {
            let mut a = action("Config/TargetGame", "4");
            a.as_object_mut().unwrap().remove(k);
            assert!(XmlValeur::depuis(&a).is_err(), "{k} absent");
        }
    }

    #[test]
    fn le_texte_de_l_element_vise_seul_change_et_revient() {
        let x = xv("Config/TargetGame", "4");
        let c = xml_calculer(Some(CONFIG.as_bytes()), &x).unwrap();
        assert_eq!(c.brut_avant.as_deref(), Some("-1"));
        let apres = c.octets.clone().unwrap();
        assert_eq!(String::from_utf8(apres.clone()).unwrap(), CONFIG.replace("<TargetGame>-1<", "<TargetGame>4<"));
        // Déjà la bonne valeur : rien à écrire.
        assert_eq!(xml_calculer(Some(&apres), &x).unwrap().octets, None);
        // Le retrait rend le fichier d'avant, à l'octet près.
        assert_eq!(xml_retirer(Some(&apres), &note(&x, &c)), XmlRetrait::Ecrire(CONFIG.as_bytes().to_vec()));
        // Valeur changée depuis (par la personne ou l'outil) : rien n'est touché.
        let change = CONFIG.replace("<TargetGame>-1<", "<TargetGame>3<");
        assert_eq!(xml_retirer(Some(change.as_bytes()), &note(&x, &c)), XmlRetrait::Changee);
        // L'élément ou le fichier a disparu.
        assert_eq!(xml_retirer(Some(CONFIG.replace("<TargetGame>-1</TargetGame>", "").as_bytes()), &note(&x, &c)), XmlRetrait::Disparue);
        assert_eq!(xml_retirer(None, &note(&x, &c)), XmlRetrait::Disparue);
        // La valeur est échappée par Frogtend (jamais du XML).
        let x2 = xv("Config/TargetGame", "a<b>&\"'");
        let c2 = xml_calculer(Some(CONFIG.as_bytes()), &x2).unwrap();
        assert!(String::from_utf8(c2.octets.clone().unwrap()).unwrap().contains("<TargetGame>a&lt;b&gt;&amp;&quot;&apos;</TargetGame>"));
        assert_eq!(xml_retirer(c2.octets.as_deref(), &note(&x2, &c2)), XmlRetrait::Ecrire(CONFIG.as_bytes().to_vec()));
    }

    #[test]
    fn un_element_auto_fermant_et_un_element_cree() {
        // `<GameDataPath />` (vide, auto-fermant) : rempli, puis remis tel quel.
        let x = xv("Config/GameDataPath", r"D:\Jeux\Skyrim\Data\");
        let c = xml_calculer(Some(CONFIG.as_bytes()), &x).unwrap();
        let apres = c.octets.clone().unwrap();
        assert!(String::from_utf8(apres.clone()).unwrap().contains(r"<GameDataPath >D:\Jeux\Skyrim\Data\</GameDataPath>"));
        assert_eq!(c.auto_fermant.as_deref(), Some("<GameDataPath />"));
        assert!(note(&x, &c).saine());
        assert_eq!(xml_retirer(Some(&apres), &note(&x, &c)), XmlRetrait::Ecrire(CONFIG.as_bytes().to_vec()));
        // Un élément absent, créé (sous la racine), puis retiré à l'octet près.
        let x = xv("Config/Nouveau/Sous", "v");
        let c = xml_calculer(Some(CONFIG.as_bytes()), &x).unwrap();
        assert_eq!(c.niveau_cree, Some(1));
        let apres = c.octets.clone().unwrap();
        assert!(String::from_utf8(apres.clone()).unwrap().ends_with("</Anim>\r\n<Nouveau><Sous>v</Sous></Nouveau></Config>\r\n"));
        assert_eq!(xml_retirer(Some(&apres), &note(&x, &c)), XmlRetrait::Ecrire(CONFIG.as_bytes().to_vec()));
        // L'outil a ajouté quelque chose dans l'élément créé : il n'est plus le nôtre, rien n'est touché.
        let touche = String::from_utf8(apres).unwrap().replace("<Sous>v</Sous>", "<Sous>v</Sous><Autre/>");
        assert_eq!(xml_retirer(Some(touche.as_bytes()), &note(&x, &c)), XmlRetrait::Changee);
        // `refuser` : jamais créé.
        let mut r = xv("Config/Nouveau", "v");
        r.creer_si_absent = false;
        assert!(xml_calculer(Some(CONFIG.as_bytes()), &r).is_err());
        assert!(xml_calculer(None, &r).is_err());
    }

    #[test]
    fn un_fichier_absent_est_cree_minimal_et_retire_s_il_n_a_pas_change() {
        let x = xv("Config/TargetGame", "4");
        let c = xml_calculer(None, &x).unwrap();
        assert_eq!(c.octets.clone().unwrap(), b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Config><TargetGame>4</TargetGame></Config>\r\n");
        assert_eq!(c.niveau_cree, Some(0));
        assert_eq!(xml_retirer(c.octets.as_deref(), &note(&x, &c)), XmlRetrait::Supprimer);
        // L'outil y a écrit d'autres réglages : seul notre élément part.
        let plus = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Config><TargetGame>4</TargetGame><X>1</X></Config>\r\n";
        assert_eq!(xml_retirer(Some(plus), &note(&x, &c)), XmlRetrait::Ecrire(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Config><X>1</X></Config>\r\n".to_vec()));
    }

    #[test]
    fn les_formes_dangereuses_sont_refusees() {
        let x = xv("Config/TargetGame", "4");
        for (doc, quoi) in [
            ("<!DOCTYPE c [<!ENTITY e \"x\">]><Config><TargetGame>1</TargetGame></Config>", "doctype"),
            ("<Config><TargetGame><![CDATA[1]]></TargetGame></Config>", "cdata"),
            ("<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><Config><TargetGame>1</TargetGame></Config>", "encodage"),
            ("<Config><TargetGame>1</TargetGame><TargetGame>2</TargetGame></Config>", "en double"),
            ("<Config><TargetGame><A>1</A></TargetGame></Config>", "sous-élément"),
            ("<Config><TargetGame>1<!-- x --></TargetGame></Config>", "commentaire dedans"),
            ("<Config><TargetGame>&e;</TargetGame></Config>", "entité inconnue"),
            ("<Config><TargetGame>1</TargetGame>", "pas fermé"),
            ("<Config><TargetGame>1</Target></Config>", "mal fermé"),
            ("<Autre><TargetGame>1</TargetGame></Autre>", "autre racine"),
            ("<Config/><Config/>", "deux racines"),
            ("texte<Config/>", "texte hors racine"),
            ("<Config a=\"1><TargetGame>1</TargetGame></Config>", "attribut mal fermé"),
            ("<Config>x<TargetGame>1</TargetGame></Config>", "parent à texte (création impossible)"),
        ] {
            let mut y = x.clone();
            if quoi.starts_with("parent") {
                y = xv("Config/Absent", "4");
            }
            assert!(xml_calculer(Some(doc.as_bytes()), &y).is_err(), "{quoi}");
        }
        // Pas en UTF-8, ou démesuré : refus.
        assert!(xml_calculer(Some(b"<Config>\xff</Config>"), &x).is_err());
        assert!(xml_calculer(Some(&vec![b' '; (FICHIER_XML_MAX + 1) as usize]), &x).is_err());
        // Le BOM est permis et gardé ; une déclaration sans encodage, des attributs, des commentaires ailleurs : tolérés.
        let doc = "\u{feff}<?xml version='1.0'?><!-- a --><Config v=\"2\"><!-- b --><TargetGame>1</TargetGame></Config><!-- c -->";
        let c = xml_calculer(Some(doc.as_bytes()), &x).unwrap();
        assert_eq!(String::from_utf8(c.octets.unwrap()).unwrap(), doc.replace(">1<", ">4<"));
    }
}
