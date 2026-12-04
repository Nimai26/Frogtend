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

/// Une clé d'outil de forme sûre (contrat 1.63 : `reframework`, `fluffy`, `reshade`, `openkh`, `trainer:<id>`). La vraie
/// vérification : la clé est dans le registre servi par Firehouse.
pub fn cle_outil_sure(c: &str) -> bool {
    if let Some(n) = c.strip_prefix("trainer:") {
        return (1..=12).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit());
    }
    (1..=40).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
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
}

fn sans_fin_de_ligne(s: &str) -> bool {
    !s.contains(['\r', '\n', '\0'])
}

impl IniCle {
    /// Lit et revérifie une action `ini_cle`. Seules les formes RÉELLES sont acceptées : `section: null`, `encodage:
    /// "utf-8"` ; une section ou un autre encodage = « pas encore géré » (mod refusé). Tous les champs sont exigés.
    pub fn depuis(a: &Value) -> Resultat<Self> {
        let texte = |k: &str| a.get(k).and_then(Value::as_str).ok_or_else(illisible);
        let racine = texte("racine")?;
        let chemin = texte("chemin")?;
        let cle = texte("cle")?;
        let valeur = texte("valeur")?;
        let separateur = texte("separateur")?;
        let encodage = texte("encodage")?;
        let si_absent = texte("si_absent")?;
        match a.get("section") {
            Some(Value::Null) => {}
            Some(Value::String(_)) => return Err(pas_encore_gere("un réglage rangé dans une section")),
            _ => return Err(illisible()),
        }
        if !encodage.eq_ignore_ascii_case("utf-8") {
            return Err(pas_encore_gere("un fichier de réglages d'un autre encodage"));
        }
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
        })
    }

    fn debut(&self) -> String {
        format!("{}{}", self.cle, self.separateur)
    }
}

/// Une clé écrite par Frogtend (notée dans le manifeste du mod qui l'exige).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
}

/// Ce que la pose d'une clé changerait au fichier (pur ; rien n'est écrit).
#[derive(Debug, Clone, PartialEq)]
pub struct IniCalcul {
    /// Les octets à écrire ; `None` : la valeur y est déjà, rien à écrire.
    pub octets: Option<Vec<u8>>,
    pub valeur_avant: Option<String>,
    pub cree: bool,
}

const BOM: &[u8] = b"\xef\xbb\xbf";

/// Les lignes : (début, fin du texte sans fin de ligne, fin avec sa fin de ligne).
fn lignes(o: &[u8]) -> Vec<(usize, usize, usize)> {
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
fn fin_de_ligne(o: &[u8]) -> &'static [u8] {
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

/// Calcule la pose d'une clé (`avant` : `None` si le fichier n'existe pas). Fichier absent : créé avec cette seule ligne
/// et une fin CRLF (`si_absent: creer`), sinon refusé. Ligne présente : sa valeur remplacée (le reste intact) ; déjà la
/// bonne valeur : rien à écrire. Ligne absente : ajoutée à la fin, avec la fin de ligne du fichier. Une clé en double, ou
/// un fichier qui n'est pas en UTF-8 : refusé (rien n'est touché).
pub fn ini_calculer(avant: Option<&[u8]>, ic: &IniCle) -> Resultat<IniCalcul> {
    let debut = ic.debut();
    let Some(o) = avant else {
        if !ic.creer_si_absent {
            return Err(Erreur::Refus("Le fichier de réglages de l'outil n'existe pas encore (lance le jeu une fois) : rien n'est installé.".into()));
        }
        let mut r = format!("{debut}{}", ic.valeur).into_bytes();
        r.extend_from_slice(b"\r\n");
        return Ok(IniCalcul { octets: Some(r), valeur_avant: None, cree: true });
    };
    if !lisible(o) {
        return Err(Erreur::Refus("Le fichier de réglages de l'outil n'est pas lisible : Frogtend n'y touche pas. Rien n'est installé.".into()));
    }
    let l = lignes(o);
    let trouvees = trouver(o, &l, &ic.cle, &ic.separateur);
    match trouvees.as_slice() {
        [] => {
            let eol = fin_de_ligne(o);
            let mut r = o.to_vec();
            let corps_vide = r.len() <= if o.starts_with(BOM) { 3 } else { 0 };
            if !corps_vide && !r.ends_with(b"\n") {
                r.extend_from_slice(eol);
            }
            r.extend_from_slice(format!("{debut}{}", ic.valeur).as_bytes());
            r.extend_from_slice(eol);
            Ok(IniCalcul { octets: Some(r), valeur_avant: None, cree: false })
        }
        [(i, actuelle)] => {
            if *actuelle == ic.valeur {
                return Ok(IniCalcul { octets: None, valeur_avant: Some(actuelle.clone()), cree: false });
            }
            Ok(IniCalcul { octets: Some(remplacer(o, &l, *i, &debut, &ic.valeur)), valeur_avant: Some(actuelle.clone()), cree: false })
        }
        _ => Err(Erreur::Refus("Le fichier de réglages de l'outil contient deux fois le même réglage : Frogtend n'y touche pas. Rien n'est installé.".into())),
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
/// retiré). Jamais le fichier entier.
pub fn ini_retirer(actuel: Option<&[u8]>, p: &IniPosee) -> IniRetrait {
    let Some(o) = actuel else { return IniRetrait::Disparue };
    if !lisible(o) {
        return IniRetrait::Changee;
    }
    let l = lignes(o);
    let trouvees = trouver(o, &l, &p.cle, &p.separateur);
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
            let corps_vide = r.len() <= if r.starts_with(BOM) { 3 } else { 0 };
            if p.cree && corps_vide {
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
                creer_si_absent: true
            }
        );
    }

    #[test]
    fn une_forme_pas_encore_vue_est_refusee() {
        let mut a = ini_reelle();
        a["section"] = "General".into();
        assert!(IniCle::depuis(&a).unwrap_err().to_string().contains("pas encore gérée"));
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
        assert_eq!(c, IniCalcul { octets: Some(b"LooseFileLoader_Enabled=true\r\n".to_vec()), valeur_avant: None, cree: true });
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
        assert_eq!(ini_calculer(Some(deja), &ic()).unwrap(), IniCalcul { octets: None, valeur_avant: Some("true".into()), cree: false });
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
        assert!(cle_outil_sure("reframework") && cle_outil_sure("fluffy") && cle_outil_sure("trainer:242"));
        assert!(!cle_outil_sure("trainer:") && !cle_outil_sure("trainer:x") && !cle_outil_sure("../x") && !cle_outil_sure("ReFramework") && !cle_outil_sure(""));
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

    #[test]
    fn la_date_iso() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00+00:00");
        // Le 25/11/2026 à 16:00 (Paris, +01:00) = 15:00 UTC (horloge des tests du relais).
        assert_eq!(iso_utc(1_795_618_800), "2026-11-25T15:00:00+00:00");
        assert_eq!(crate::nexus_relais::iso_vers_unix(&iso_utc(1_795_618_800)), Some(1_795_618_800));
    }
}
