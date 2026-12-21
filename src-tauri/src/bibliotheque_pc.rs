//! Contrat 1.65 — la bibliothèque PC de chaque profil (besoin 73 ; décision de Seb du 05/12 : « Firehouse peut avoir
//! accès à la liste des jeux de tous les users qui utilisent Frogtend, puisque c'est ainsi qu'il peut aider au
//! modding »). Chaque profil envoie SEUL, sans question, la liste de ses jeux de boutiques (possédés et installés sur CE
//! PC) : `PUT /api/jeux/v1/pc/bibliotheque` {pc, jeux} → 200 {ok, recus, ignores, nouveaux}. Remplacement complet par
//! jeton + pc, côté Firehouse.
//!
//! Rythme (contrat § 4) : au démarrage et après une relecture des boutiques, SEULEMENT si l'empreinte de la liste a
//! changé depuis le dernier envoi RÉUSSI de ce profil, au plus une fois par heure ; hors ligne, rien n'est mis en file.
//! Tout est silencieux (aucune fenêtre) ; le journal ne garde que des NOMBRES, jamais la liste, un titre ni le jeton.
//! Jamais envoyés : dossiers, temps de jeu, dernière partie, comptes, images.

use crate::boutiques::JeuBoutique;
use crate::erreurs::Erreur;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

/// La route (sous `/api/jeux/v1`).
pub const ROUTE: &str = "/pc/bibliotheque";

/// Contrat 1.69 : le drapeau (fichier au contenu unique, dans le dossier du profil) « relire tout le catalogue à la prochaine
/// synchronisation », posé après un envoi qui a ajouté des jeux (leurs `boutiques` ont pu changer sans `maj_le`).
pub const CATALOGUE_A_RELIRE: &str = "catalogue-a-relire";

/// Le contenu du drapeau `CATALOGUE_A_RELIRE` : l'heure en millisecondes et un compteur, différent à chaque pose.
fn contenu_unique() -> String {
    static COMPTEUR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("{ms}-{}", COMPTEUR.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}
/// Au plus 5000 jeux par envoi (contrat : au-delà, 400 `corps_invalide`).
pub const PLAFOND_JEUX: usize = 5000;
/// Longueurs maximales (en caractères) d'un identifiant, d'un titre et du nom du PC (contrat 1.65).
pub const PLAFOND_ID: usize = 200;
pub const PLAFOND_TITRE: usize = 300;
pub const PLAFOND_PC: usize = 60;
/// Une version de programme plus longue que ça n'en est pas une : elle n'est pas envoyée.
pub const PLAFOND_VERSION: usize = 100;
/// Au plus un envoi réussi par heure et par profil.
pub const DELAI_ENTRE_ENVOIS: u64 = 3600;
/// Une chute (source tombée à zéro…) n'est crue que constatée de nouveau au moins 10 minutes plus tard.
pub const DELAI_CONFIRMATION_CHUTE: u64 = 600;
/// Le petit fichier d'état, dans le dossier du PROFIL (jamais ailleurs).
pub const FICHIER_ETAT: &str = "bibliotheque-pc.json";

/// Un jeu tel que le contrat 1.65 le reçoit.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct JeuEnvoye {
    pub source: String,
    pub id: String,
    pub titre: String,
    pub installe: bool,
    pub version_exe: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epic_namespace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epic_item: Option<String>,
}

/// Le corps envoyé (jeux triés par source puis id : un ordre stable, donc une empreinte stable).
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Corps {
    pub pc: String,
    pub jeux: Vec<JeuEnvoye>,
}

/// Ce que Frogtend sait DÉJÀ en plus des cartes : identifiants Epic (AppName → (namespace, item)) et versions de
/// programme connues ((source, id) → version).
#[derive(Default, Clone, Debug)]
pub struct Complements {
    pub epic: BTreeMap<String, (String, String)>,
    pub versions: BTreeMap<(String, String), String>,
}

/// La liste construite, et ce qui n'a pas pu y entrer (des NOMBRES, pour le journal).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Liste {
    pub jeux: Vec<JeuEnvoye>,
    /// Entrées inutilisables (source hors liste, id vide ou trop long, titre vide).
    pub ecartes: usize,
    /// Entrées coupées au-delà de `PLAFOND_JEUX`.
    pub tronques: usize,
}

/// L'id d'une carte DANS sa boutique (Steam : l'appid ; les autres : « <boutique>_<clé> » → la clé).
pub fn cle_de(source: &str, id: &str) -> String {
    id.strip_prefix(&format!("{source}_")).unwrap_or(id).to_string()
}

/// Un texte sans caractère de contrôle, espaces resserrés, coupé à `plafond` caractères.
fn texte_propre(s: &str, plafond: usize) -> String {
    let t: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(plafond).collect::<String>().trim_end().to_string()
}

/// Construit la liste à envoyer depuis les cartes de chaque boutique du profil ouvert (pur, testé). Sources limitées à
/// la liste fermée du contrat ; `installe` vrai seulement si la carte dit le jeu installé sur CE PC ; un doublon
/// (même source + id) ne fait qu'une entrée, l'installée l'emporte ; au-delà de 5000, les installés passent d'abord.
pub fn construire_liste(cartes: &[(&str, Vec<JeuBoutique>)], c: &Complements) -> Liste {
    let mut ecartes = 0;
    let mut l: BTreeMap<(String, String), JeuEnvoye> = BTreeMap::new();
    for (b, jeux) in cartes {
        let source = b.to_ascii_lowercase();
        if !crate::boutiques_pc::BOUTIQUES_PC.contains(&source.as_str()) {
            ecartes += jeux.len();
            continue;
        }
        for j in jeux {
            let id = cle_de(&source, j.id.trim());
            let titre = texte_propre(&j.nom, PLAFOND_TITRE);
            if id.is_empty() || id.chars().count() > PLAFOND_ID || id.chars().any(char::is_control) || titre.is_empty() {
                ecartes += 1;
                continue;
            }
            let version_exe = if j.installe { c.versions.get(&(source.clone(), id.clone())).map(|v| texte_propre(v, PLAFOND_VERSION)).unwrap_or_default() } else { String::new() };
            let (epic_namespace, epic_item) = match c.epic.get(&id).filter(|_| source == "epic") {
                Some((n, i)) => (Some(n.clone()), Some(i.clone())),
                None => (None, None),
            };
            let e = JeuEnvoye { source: source.clone(), id: id.clone(), titre, installe: j.installe, version_exe, epic_namespace, epic_item };
            match l.get(&(source.clone(), id.clone())) {
                Some(deja) if deja.installe || !e.installe => {}
                _ => {
                    l.insert((source.clone(), id), e);
                }
            }
        }
    }
    let mut jeux: Vec<JeuEnvoye> = l.into_values().collect();
    let mut tronques = 0;
    if jeux.len() > PLAFOND_JEUX {
        tronques = jeux.len() - PLAFOND_JEUX;
        // Les installés d'abord (stable : l'ordre source + id est gardé dans chaque groupe), puis l'ordre rétabli.
        jeux.sort_by_key(|j| !j.installe);
        jeux.truncate(PLAFOND_JEUX);
        jeux.sort_by(|a, b| (&a.source, &a.id).cmp(&(&b.source, &b.id)));
    }
    Liste { jeux, ecartes, tronques }
}

/// Le nom du PC pour le contrat (lettres et chiffres ASCII, espace, « _ . - » ; 1 à 60 caractères) ; « PC » si rien
/// ne reste.
pub fn nom_pc(brut: Option<&str>) -> String {
    let garde: String = brut.unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric() || " _.-".contains(*c)).collect();
    let n = garde.split_whitespace().collect::<Vec<_>>().join(" ");
    let n: String = n.chars().take(PLAFOND_PC).collect::<String>().trim().to_string();
    if n.is_empty() {
        "PC".into()
    } else {
        n
    }
}

/// Le nom de CE PC (variable `COMPUTERNAME` de Windows), mis en forme par `nom_pc`.
pub fn nom_de_ce_pc() -> String {
    nom_pc(std::env::var("COMPUTERNAME").ok().as_deref())
}

/// L'empreinte (sha256 en hexadécimal) du corps tel qu'il part : même liste = même empreinte.
pub fn empreinte(corps: &Corps) -> String {
    let octets = serde_json::to_vec(corps).unwrap_or_default();
    Sha256::digest(&octets).iter().map(|o| format!("{o:02x}")).collect()
}

/// Ce que le profil garde de ses envois (`<dossier du profil>\bibliotheque-pc.json`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct EtatEnvoi {
    /// L'empreinte du dernier envoi RÉUSSI.
    #[serde(default)]
    pub empreinte: String,
    /// Sa date (secondes depuis 1970).
    #[serde(default)]
    pub envoye_le: u64,
    /// L'empreinte refusée par un 400 (jamais renvoyée telle quelle).
    #[serde(default)]
    pub empreinte_refusee: String,
    /// La date de la dernière TENTATIVE (réussie ou non) : au plus une par heure.
    #[serde(default)]
    pub tente_le: u64,
    /// Nombre de jeux par source du dernier envoi réussi.
    #[serde(default)]
    pub par_source: BTreeMap<String, usize>,
    /// Dont possédés pas installés, par source.
    #[serde(default)]
    pub possedes_par_source: BTreeMap<String, usize>,
    /// Les versions envoyées avec succès pour les jeux installés (source, id, version) : reprises quand rien de neuf
    /// n'est connu (sinon la version s'effacerait chez Firehouse à chaque démarrage).
    #[serde(default)]
    pub versions: Vec<(String, String, String)>,
    /// Une chute (source tombée à zéro, liste vidée, possédés devenus illisibles) constatée, pas encore confirmée.
    #[serde(default)]
    pub chute: String,
    #[serde(default)]
    pub chute_le: u64,
}

/// L'état gardé du profil ; absent ou illisible : rien d'envoyé encore.
pub fn lire_etat(dossier_profil: &Path) -> EtatEnvoi {
    let f = dossier_profil.join(FICHIER_ETAT);
    match std::fs::metadata(&f) {
        Ok(m) if m.is_file() && m.len() <= 4 * 1024 * 1024 => std::fs::read(&f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default(),
        _ => EtatEnvoi::default(),
    }
}

/// Écrit l'état (fichier provisoire puis renommage : jamais un fichier à moitié écrit).
pub fn ecrire_etat(dossier_profil: &Path, e: &EtatEnvoi) -> std::io::Result<()> {
    let f = dossier_profil.join(FICHIER_ETAT);
    let provisoire = dossier_profil.join(format!("{FICHIER_ETAT}.part"));
    std::fs::write(&provisoire, serde_json::to_vec_pretty(e).map_err(std::io::Error::other)?)?;
    std::fs::rename(&provisoire, &f)
}

/// Comment une boutique a été lue sur ce PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LectureSource {
    pub source: String,
    /// Son lanceur est présent.
    pub lanceur: bool,
    /// Ses jeux installés ont pu être lus.
    pub installes_lus: bool,
    /// Ses jeux possédés ont pu être lus (ou n'ont pas de cache sur ce PC) ; `false` : cache présent mais illisible ;
    /// `None` : sans objet (boutique sans cette lecture). Décision de Seb (05/12) : les possédés partent TOUJOURS,
    /// l'accord du profil ne règle que leur affichage.
    pub possedes_lus: Option<bool>,
}

/// La lecture d'une boutique (`possedes_lus` n'a de sens que pour Epic et Ubisoft) : des possédés non lus alors que
/// leur cache est présent sont « illisibles » ; sans cache, il n'y a simplement rien à lire.
pub fn lecture_source(source: &str, lanceur: bool, installes_lus: bool, possedes_lus: bool, cache_present: bool) -> LectureSource {
    let possedes = crate::boutiques_pc::BOUTIQUES_POSSEDES.contains(&source).then_some(possedes_lus || !cache_present);
    LectureSource { source: source.into(), lanceur, installes_lus, possedes_lus: possedes }
}

/// Les boutiques dont le lanceur est là mais dont les jeux installés, ou les possédés, n'ont pas pu être lus : la liste
/// serait fausse, rien ne part dans ce cycle.
pub fn sources_illisibles(lectures: &[LectureSource]) -> usize {
    lectures.iter().filter(|l| l.lanceur && (!l.installes_lus || l.possedes_lus == Some(false))).count()
}

/// Les nombres de jeux par source (total, et possédés pas installés).
pub fn comptes(jeux: &[JeuEnvoye]) -> (BTreeMap<String, usize>, BTreeMap<String, usize>) {
    let (mut tout, mut possedes) = (BTreeMap::new(), BTreeMap::new());
    for j in jeux {
        *tout.entry(j.source.clone()).or_insert(0) += 1;
        if !j.installe {
            *possedes.entry(j.source.clone()).or_insert(0) += 1;
        }
    }
    (tout, possedes)
}

/// En dessous de ce nombre de possédés au dernier envoi, une baisse n'est jamais une « chute » (petites listes).
pub const POSSEDES_MIN_BAISSE: usize = 20;

/// La « chute » de cette liste par rapport au dernier envoi réussi, vide s'il n'y en a pas : une source qui avait des
/// jeux et n'en a plus, une liste vidée, des possédés (pas installés) disparus ou illisibles alors qu'il y en avait, ou
/// une BAISSE FORTE des possédés d'une source (moins de la moitié du dernier envoi, qui en avait au moins
/// `POSSEDES_MIN_BAISSE` : un cache du lanceur à moitié rempli, par exemple au démarrage du nouveau lanceur Epic). Comme
/// toute chute, elle n'est crue que confirmée 10 minutes plus tard (`chute_confirmee`).
pub fn signature_chute(prec: &EtatEnvoi, jeux: &[JeuEnvoye], lectures: &[LectureSource]) -> String {
    let (tout, possedes) = comptes(jeux);
    let mut l: Vec<String> = prec.par_source.iter().filter(|(s, n)| **n > 0 && !tout.contains_key(*s)).map(|(s, _)| s.clone()).collect();
    for (s, n) in prec.possedes_par_source.iter().filter(|(_, n)| **n > 0) {
        let illisible = lectures.iter().any(|x| &x.source == s && x.possedes_lus == Some(false));
        let maintenant = possedes.get(s).copied().unwrap_or(0);
        if illisible || maintenant == 0 {
            l.push(format!("{s}:possedes"));
        } else if *n >= POSSEDES_MIN_BAISSE && maintenant * 2 < *n {
            l.push(format!("{s}:baisse"));
        }
    }
    if jeux.is_empty() && prec.par_source.values().any(|n| *n > 0) {
        l.push("*vide".into());
    }
    l.sort();
    l.join(",")
}

/// Note la chute constatée (la date du PREMIER constat reste) ou l'oublie ; rend vrai si l'état a changé.
pub fn noter_chute(e: &mut EtatEnvoi, signature: &str, maintenant: u64) -> bool {
    if e.chute == signature {
        return false;
    }
    e.chute = signature.to_string();
    e.chute_le = if signature.is_empty() { 0 } else { maintenant };
    true
}

/// Une chute n'est crue que constatée de nouveau au moins 10 minutes après la première fois.
pub fn chute_confirmee(e: &EtatEnvoi, signature: &str, maintenant: u64) -> bool {
    signature.is_empty() || (e.chute == signature && maintenant >= e.chute_le && maintenant - e.chute_le >= DELAI_CONFIRMATION_CHUTE)
}

/// Envoyer, ou pourquoi pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Envoyer,
    /// Même liste que le dernier envoi réussi.
    Inchangee,
    /// Cette liste a été refusée (400) : pas renvoyée telle quelle.
    Refusee,
    /// Une tentative (ou un envoi réussi) il y a moins d'une heure.
    TropTot,
    /// Firehouse a refusé CE jeton : rien jusqu'au prochain démarrage ou à un nouveau jeton.
    JetonRefuse,
    /// Une boutique présente n'a pas pu être lue : la liste serait fausse.
    Illisible,
    /// Liste vide et rien encore envoyé : rien à remplacer.
    Vide,
    /// Une chute vue pour la première fois (ou il y a moins de 10 minutes) : à confirmer à une relecture suivante.
    ChuteAConfirmer,
}

/// La dernière activité (envoi réussi ou tentative).
fn derniere_activite(e: &EtatEnvoi) -> u64 {
    e.envoye_le.max(e.tente_le)
}

/// Un envoi est-il permis maintenant, quelle que soit la liste (avant de relire le PC pour rien) ?
pub fn peut_tenter(e: &EtatEnvoi, maintenant: u64, jeton_refuse: bool) -> Option<Decision> {
    if jeton_refuse {
        return Some(Decision::JetonRefuse);
    }
    let d = derniere_activite(e);
    // Une horloge revenue en arrière (date dans le futur) ne bloque jamais les envois.
    if d > 0 && maintenant >= d && maintenant - d < DELAI_ENTRE_ENVOIS {
        return Some(Decision::TropTot);
    }
    None
}

/// La décision pour cette liste (empreinte calculée, chute déjà notée dans `e`), pure et testée.
pub fn decider(e: &EtatEnvoi, empreinte: &str, vide: bool, chute: &str, maintenant: u64, jeton_refuse: bool) -> Decision {
    if jeton_refuse {
        return Decision::JetonRefuse;
    }
    if !e.empreinte.is_empty() && e.empreinte == empreinte {
        return Decision::Inchangee;
    }
    if !e.empreinte_refusee.is_empty() && e.empreinte_refusee == empreinte {
        return Decision::Refusee;
    }
    if vide && e.empreinte.is_empty() {
        return Decision::Vide;
    }
    if let Some(d) = peut_tenter(e, maintenant, false) {
        return d;
    }
    if !chute_confirmee(e, chute, maintenant) {
        return Decision::ChuteAConfirmer;
    }
    Decision::Envoyer
}

/// La réponse 200 du contrat (un champ en plus est toléré).
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Recu {
    pub ok: bool,
    #[serde(default)]
    pub recus: u64,
    #[serde(default)]
    pub ignores: u64,
    #[serde(default)]
    pub nouveaux: u64,
}

/// Ce qu'a donné un envoi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    Recu(Recu),
    /// 400 : le code de Firehouse (lettres minuscules et « _ » seulement), ou « inconnu ».
    CorpsInvalide(String),
    /// 401 / 403.
    JetonRefuse,
    /// 404 : Firehouse trop ancien pour cette route (on se tait).
    ServeurAncien,
    /// Un autre code, ou une réponse illisible : on réessaiera au prochain déclencheur (au plus une fois par heure).
    Echec(u16),
    /// Firehouse injoignable (hors ligne, coupure).
    Reseau,
}

/// Lit la réponse de Firehouse (pur, testé sur la réponse RÉELLE du contrat).
pub fn lire_reponse(statut: u16, octets: &[u8]) -> Issue {
    match statut {
        200..=299 => match serde_json::from_slice::<Recu>(octets) {
            Ok(r) if r.ok => Issue::Recu(r),
            _ => Issue::Echec(statut),
        },
        400 => {
            let code = serde_json::from_slice::<serde_json::Value>(octets).ok().and_then(|v| v["code"].as_str().map(String::from));
            let code = code.filter(|c| !c.is_empty() && c.len() <= 40 && c.chars().all(|x| x.is_ascii_lowercase() || x == '_')).unwrap_or_else(|| "inconnu".into());
            Issue::CorpsInvalide(code)
        }
        401 | 403 => Issue::JetonRefuse,
        404 => Issue::ServeurAncien,
        autre => Issue::Echec(autre),
    }
}

/// Les jetons refusés depuis le démarrage de Frogtend : (dossier du profil, EMPREINTE du jeton — jamais le jeton). Un
/// nouveau jeton rangé pour le profil a une autre empreinte : il est essayé.
static JETONS_REFUSES: std::sync::Mutex<BTreeSet<(PathBuf, String)>> = std::sync::Mutex::new(BTreeSet::new());
/// Un envoi à la fois (deux relectures coup sur coup : la seconde voit l'état écrit par la première).
static UN_ENVOI: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn cle_jeton(dossier_profil: &Path, client: &crate::firehouse::Client) -> (PathBuf, String) {
    (dossier_profil.to_path_buf(), client.empreinte_jeton().unwrap_or_default())
}

/// Firehouse a-t-il refusé le jeton de CE client pour ce profil depuis le démarrage ?
pub fn jeton_refuse(dossier_profil: &Path, client: &crate::firehouse::Client) -> bool {
    JETONS_REFUSES.lock().unwrap_or_else(|e| e.into_inner()).contains(&cle_jeton(dossier_profil, client))
}

fn noter_jeton_refuse(dossier_profil: &Path, client: &crate::firehouse::Client) {
    JETONS_REFUSES.lock().unwrap_or_else(|e| e.into_inner()).insert(cle_jeton(dossier_profil, client));
}

pub fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Ce qu'une relecture des boutiques donne à envoyer.
#[derive(Clone, Debug, Default)]
pub struct Releve {
    pub pc: String,
    pub cartes: Vec<(&'static str, Vec<JeuBoutique>)>,
    pub complements: Complements,
    pub lectures: Vec<LectureSource>,
}

/// Construit la liste (versions déjà envoyées reprises), décide et envoie si la règle le permet, avec le client de la
/// session (SON jeton) ; rend la décision et, s'il y a eu envoi, son issue. `journal` ne reçoit que des nombres et
/// des codes.
pub async fn envoyer(client: &crate::firehouse::Client, dossier_profil: &Path, releve: Releve, maintenant: u64, journal: &(dyn Fn(&str) + Sync)) -> (Decision, Option<Issue>) {
    let _un = UN_ENVOI.lock().await;
    if jeton_refuse(dossier_profil, client) {
        return (Decision::JetonRefuse, None);
    }
    let illisibles = sources_illisibles(&releve.lectures);
    if illisibles > 0 {
        journal(&format!("bibliothèque PC : lecture_incomplete ({illisibles} boutique(s)), rien envoyé"));
        return (Decision::Illisible, None);
    }
    let mut etat = lire_etat(dossier_profil);
    let mut c = releve.complements;
    for (s, i, v) in &etat.versions {
        c.versions.entry((s.clone(), i.clone())).or_insert_with(|| v.clone());
    }
    let liste = construire_liste(&releve.cartes, &c);
    if liste.ecartes + liste.tronques > 0 {
        journal(&format!("bibliothèque PC : {} entrée(s) écartée(s), {} au-delà de {PLAFOND_JEUX}", liste.ecartes, liste.tronques));
    }
    let corps = Corps { pc: releve.pc, jeux: liste.jeux };
    let e = empreinte(&corps);
    let chute = signature_chute(&etat, &corps.jeux, &releve.lectures);
    if noter_chute(&mut etat, &chute, maintenant) && ecrire_etat(dossier_profil, &etat).is_err() {
        journal("bibliothèque PC : état de l'envoi pas enregistré");
    }
    let d = decider(&etat, &e, corps.jeux.is_empty(), &chute, maintenant, false);
    if d == Decision::ChuteAConfirmer {
        journal(&format!("bibliothèque PC : {} baisse(s) à confirmer, rien envoyé", chute.split(',').count()));
    }
    if d != Decision::Envoyer {
        return (d, None);
    }
    let octets = match serde_json::to_vec(&corps) {
        Ok(o) => o,
        Err(_) => return (d, Some(Issue::Echec(0))),
    };
    // La tentative est notée AVANT l'envoi : au plus une par heure, quoi qu'il arrive.
    etat.tente_le = maintenant;
    let _ = ecrire_etat(dossier_profil, &etat);
    let issue = match client.brute(reqwest::Method::PUT, ROUTE, Some(octets), &[("Content-Type", "application/json".into())]).await {
        Ok(b) => lire_reponse(b.statut, &b.octets),
        Err(Erreur::JetonRefuse(_)) => Issue::JetonRefuse,
        Err(_) => Issue::Reseau,
    };
    let n = corps.jeux.len();
    match &issue {
        Issue::Recu(r) => {
            let (par_source, possedes_par_source) = comptes(&corps.jeux);
            let versions = corps.jeux.iter().filter(|j| j.installe && !j.version_exe.is_empty()).map(|j| (j.source.clone(), j.id.clone(), j.version_exe.clone())).collect();
            let nouvel = EtatEnvoi { empreinte: e, envoye_le: maintenant, tente_le: maintenant, par_source, possedes_par_source, versions, ..Default::default() };
            if ecrire_etat(dossier_profil, &nouvel).is_err() {
                journal("bibliothèque PC : état de l'envoi pas enregistré");
            }
            journal(&format!("bibliothèque PC : {n} jeu(x) envoyé(s) ; reçus {}, ignorés {}, nouveaux {}", r.recus, r.ignores, r.nouveaux));
            // Contrat 1.69 : des jeux AJOUTÉS changent `boutiques` des fiches de ce profil sans toujours faire avancer
            // leur `maj_le` (besoin 90) : la synchronisation suivante relit tout le catalogue, une fois.
            // Un contenu unique à chaque pose : une relecture déjà en cours ne retire pas ce drapeau tout neuf.
            if r.nouveaux > 0 && std::fs::write(dossier_profil.join(CATALOGUE_A_RELIRE), contenu_unique()).is_err() {
                journal("bibliothèque PC : relecture du catalogue pas notée");
            }
        }
        Issue::CorpsInvalide(code) => {
            etat.empreinte_refusee = e;
            let _ = ecrire_etat(dossier_profil, &etat);
            journal(&format!("bibliothèque PC : refusée par Firehouse (400 {code}) pour {n} jeu(x)"));
        }
        Issue::JetonRefuse => {
            noter_jeton_refuse(dossier_profil, client);
            journal("bibliothèque PC : jeton refusé, plus d'envoi avec ce jeton avant le prochain démarrage");
        }
        Issue::ServeurAncien => {}
        Issue::Echec(code) => journal(&format!("bibliothèque PC : pas envoyée (code {code}), nouvel essai dans une heure au plus tôt")),
        Issue::Reseau => journal("bibliothèque PC : Firehouse injoignable, nouvel essai dans une heure au plus tôt"),
    }
    (d, Some(issue))
}

/// Le programme principal d'un jeu installé, d'après un chemin RELATIF connu (Epic : `LaunchExecutable`), s'il est sûr :
/// relatif, sans « .. », un `.exe` qui n'est pas l'amorce d'Epic (EOSBootstrapper : sa version n'est pas celle du jeu),
/// sans lien sous le dossier, et présent. Aucun parcours de disque.
pub fn programme_sur(dossier: &Path, exe: &str) -> Option<PathBuf> {
    let rel = Path::new(exe.trim());
    if exe.trim().is_empty() || rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let nom = rel.file_name()?.to_string_lossy().to_ascii_lowercase();
    if !nom.ends_with(".exe") || nom.starts_with("eosbootstrapper") {
        return None;
    }
    let p = dossier.join(rel);
    (!crate::garde::lien_entre(dossier, &p) && p.is_file()).then_some(p)
}

/// Ce que Frogtend sait déjà, lu sans recherche coûteuse (lecture seule) : manifestes Epic installés (identifiants et
/// version du programme du jeu), catalogue Epic (identifiants des jeux possédés), versions lues par les Mods PC
/// (`versions_mods` : id de jeu du PC → version, celles de CE profil). `exes` (ZR1-f1) : les programmes de jeu résolus
/// par les Mods PC pour CE profil (id du jeu du PC → racine et chemin RELATIFS), relus avant le lanceur d'Epic. Les
/// versions des Mods PC passent d'abord.
pub fn complements_du_pc(cartes: &[(&str, Vec<JeuBoutique>)], versions_mods: &BTreeMap<i64, String>, exes: &BTreeMap<i64, crate::commandes::mods_pc::ExeRetenu>) -> Complements {
    let epic_installe = cartes.iter().filter(|(b, _)| *b == "epic").flat_map(|(_, l)| l.iter()).any(|j| j.installe);
    let installes = if epic_installe { crate::boutiques::installes_epic_du_pc().unwrap_or_default() } else { vec![] };
    complements_avec(cartes, versions_mods, exes, &installes, crate::boutiques_pc::identifiants_catalogue_epic_du_pc, &crate::mods::version_produit, &crate::mods::Racines::du_systeme)
}

/// La version du programme d'un jeu Epic installé : d'abord l'`exe` du savoir rangé pour ce jeu (ZR1-f1 : pour Skyrim SE,
/// `SkyrimSE.exe` en 1.7.104.0), revérifié ; en repli seulement, le `launchExecutable` du manifeste (qui peut n'être
/// qu'un lanceur : `SkyrimSELauncher.exe` en 1.0.0.0).
fn version_epic(e: &crate::boutiques::JeuEpic, exes: &BTreeMap<i64, crate::commandes::mods_pc::ExeRetenu>, lire: &dyn Fn(&Path) -> Option<String>, racines: &dyn Fn(&Path) -> crate::mods::Racines) -> Option<String> {
    let par_savoir = exes.get(&crate::ludotheque::id_boutique("epic", &e.app)).and_then(|x| crate::mods::version_par_exe(&racines(&e.dossier), &x.racine, &x.chemin, lire));
    par_savoir.or_else(|| programme_sur(&e.dossier, &e.exe).and_then(|p| lire(&p)).filter(|v| !v.trim().is_empty()))
}

/// [`complements_du_pc`], ses lectures données (manifestes Epic, catalogue, lecteur de version, racines) : testable sans
/// toucher au vrai PC.
#[allow(clippy::too_many_arguments)]
pub fn complements_avec(
    cartes: &[(&str, Vec<JeuBoutique>)],
    versions_mods: &BTreeMap<i64, String>,
    exes: &BTreeMap<i64, crate::commandes::mods_pc::ExeRetenu>,
    installes_epic: &[crate::boutiques::JeuEpic],
    catalogue_epic: impl FnOnce() -> Option<BTreeMap<String, (String, String)>>,
    lire: &dyn Fn(&Path) -> Option<String>,
    racines: &dyn Fn(&Path) -> crate::mods::Racines,
) -> Complements {
    let mut c = Complements::default();
    let epic: Vec<&JeuBoutique> = cartes.iter().filter(|(b, _)| *b == "epic").flat_map(|(_, l)| l.iter()).collect();
    if epic.iter().any(|j| j.installe) {
        for e in installes_epic {
            c.epic.insert(e.app.clone(), (e.namespace.clone(), e.item.clone()));
            if let Some(v) = version_epic(e, exes, lire, racines) {
                c.versions.insert(("epic".into(), e.app.clone()), v);
            }
        }
    }
    if epic.iter().any(|j| !c.epic.contains_key(&cle_de("epic", &j.id))) {
        for (app, ids) in catalogue_epic().unwrap_or_default() {
            c.epic.entry(app).or_insert(ids);
        }
    }
    ajouter_versions_mods(&mut c, cartes, versions_mods);
    c
}

/// Les versions lues par les Mods PC (id du jeu du PC = `ludotheque::id_boutique(boutique, clé)`), pour les cartes
/// installées ; elles remplacent celle du manifeste (lue sur le programme que le savoir désigne).
pub fn ajouter_versions_mods(c: &mut Complements, cartes: &[(&str, Vec<JeuBoutique>)], versions_mods: &BTreeMap<i64, String>) {
    if versions_mods.is_empty() {
        return;
    }
    for (b, l) in cartes {
        for j in l.iter().filter(|j| j.installe) {
            let cle = cle_de(b, &j.id);
            if let Some(v) = versions_mods.get(&crate::ludotheque::id_boutique(b, &cle)).filter(|v| !v.trim().is_empty()) {
                c.versions.insert((b.to_string(), cle), v.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ZR1-f1 (défaut relevé par Firehouse le 21/12) : pour Skyrim SE chez Epic, le `launchExecutable` du manifeste est
    /// `SkyrimSELauncher.exe` (1.0.0.0) ; le programme du jeu, `SkyrimSE.exe`, est en 1.7.104.0. Un FAUX manifeste, de
    /// faux programmes et un faux lecteur de version (rien du vrai PC n'est lu) : la version envoyée est celle de l'exe
    /// du savoir rangé ; sans lui, celle du lanceur (repli d'avant).
    #[test]
    fn la_version_epic_est_lue_sur_l_exe_du_savoir_avant_le_lanceur() {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("SkyrimSE");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("SkyrimSELauncher.exe"), b"MZ").unwrap();
        std::fs::write(jeu.join("SkyrimSE.exe"), b"MZ").unwrap();
        let manifeste = serde_json::json!({"AppName": "ac82db5035584c7f8a2c548d98c86b2c", "DisplayName": "Skyrim Special Edition", "AppCategories": ["games"], "MainGameAppName": "ac82db5035584c7f8a2c548d98c86b2c",
            "bIsIncompleteInstall": false, "InstallLocation": jeu.to_string_lossy(), "LaunchExecutable": "SkyrimSELauncher.exe", "CatalogNamespace": "ns", "CatalogItemId": "it"});
        let e = crate::boutiques::lire_manifeste_epic(&manifeste.to_string()).expect("le faux manifeste se lit");
        assert_eq!(e.exe, "SkyrimSELauncher.exe");
        let lire = |p: &Path| -> Option<String> {
            match p.file_name()?.to_str()? {
                "SkyrimSELauncher.exe" => Some("1.0.0.0".into()),
                "SkyrimSE.exe" => Some("1.7.104.0".into()),
                _ => None,
            }
        };
        let racines = |j: &Path| crate::mods::Racines::seulement_jeu(j);
        let cartes = vec![("epic", vec![carte("epic_ac82db5035584c7f8a2c548d98c86b2c", "Skyrim Special Edition", true)])];
        let id = crate::ludotheque::id_boutique("epic", "ac82db5035584c7f8a2c548d98c86b2c");
        let exes = BTreeMap::from([(id, crate::commandes::mods_pc::ExeRetenu { racine: "jeu".into(), chemin: "SkyrimSE.exe".into() })]);
        let c = complements_avec(&cartes, &BTreeMap::new(), &exes, std::slice::from_ref(&e), || None, &lire, &racines);
        assert_eq!(c.versions.get(&("epic".to_string(), "ac82db5035584c7f8a2c548d98c86b2c".to_string())).map(String::as_str), Some("1.7.104.0"));
        // Sans exe rangé : le lanceur (repli).
        let c = complements_avec(&cartes, &BTreeMap::new(), &BTreeMap::new(), std::slice::from_ref(&e), || None, &lire, &racines);
        assert_eq!(c.versions.get(&("epic".to_string(), "ac82db5035584c7f8a2c548d98c86b2c".to_string())).map(String::as_str), Some("1.0.0.0"));
        // Un exe rangé douteux (hors du jeu, absent, pas un .exe) : jamais lu, repli sur le lanceur.
        for chemin in ["../SkyrimSE.exe", "Absent.exe", "SkyrimSE.dll", "C:/Windows/notepad.exe"] {
            let exes = BTreeMap::from([(id, crate::commandes::mods_pc::ExeRetenu { racine: "jeu".into(), chemin: chemin.into() })]);
            let c = complements_avec(&cartes, &BTreeMap::new(), &exes, std::slice::from_ref(&e), || None, &lire, &racines);
            assert_eq!(c.versions.values().next().map(String::as_str), Some("1.0.0.0"), "{chemin}");
        }
        let exes = BTreeMap::from([(id, crate::commandes::mods_pc::ExeRetenu { racine: "appdata_local".into(), chemin: "SkyrimSE.exe".into() })]);
        assert_eq!(complements_avec(&cartes, &BTreeMap::new(), &exes, std::slice::from_ref(&e), || None, &lire, &racines).versions.values().next().map(String::as_str), Some("1.0.0.0"));
    }

    fn carte(id: &str, nom: &str, installe: bool) -> JeuBoutique {
        JeuBoutique {
            id: id.into(),
            nom: nom.into(),
            minutes: 120,
            derniere: 1_700_000_000,
            installe,
            plateforme: String::new(),
            image: Some("https://cdn.example/x.jpg".into()),
            dossier: installe.then(|| r"D:\Jeux\X".into()),
            pret: None,
            succes: None,
            releases: vec![],
            titre_douteux: false,
        }
    }

    /// L'exemple du contrat 1.65 (Cyberpunk installé en 2.5, Elden Ring possédé, Fortnite possédé chez Epic).
    #[test]
    fn la_liste_de_l_exemple_du_contrat() {
        let cartes = vec![
            ("steam", vec![carte("1091500", "Cyberpunk 2077", true), carte("1245620", "ELDEN RING", false)]),
            ("epic", vec![carte("epic_Fortnite", "Fortnite", false)]),
        ];
        let mut c = Complements::default();
        c.epic.insert("Fortnite".into(), ("fn".into(), "4fe75bbc5a674f4f9b356b5c90567da5".into()));
        c.versions.insert(("steam".into(), "1091500".into()), "2.5".into());
        let l = construire_liste(&cartes, &c);
        assert_eq!((l.ecartes, l.tronques), (0, 0));
        let corps = Corps { pc: "Bureau".into(), jeux: l.jeux };
        let attendu = serde_json::json!({"pc": "Bureau", "jeux": [
            {"source": "epic", "id": "Fortnite", "titre": "Fortnite", "installe": false, "version_exe": "",
             "epic_namespace": "fn", "epic_item": "4fe75bbc5a674f4f9b356b5c90567da5"},
            {"source": "steam", "id": "1091500", "titre": "Cyberpunk 2077", "installe": true, "version_exe": "2.5"},
            {"source": "steam", "id": "1245620", "titre": "ELDEN RING", "installe": false, "version_exe": ""}
        ]});
        assert_eq!(serde_json::to_value(&corps).unwrap(), attendu);
        // Jamais : dossiers, temps de jeu, dernière partie, images.
        let texte = serde_json::to_string(&corps).unwrap();
        for interdit in ["dossier", "minutes", "derniere", "image", "Jeux", "cdn.example"] {
            assert!(!texte.contains(interdit), "{interdit} ne part jamais");
        }
    }

    #[test]
    fn sources_hors_liste_ids_et_titres_filtres() {
        let long_id = "1".repeat(PLAFOND_ID + 1);
        let long_titre = "é".repeat(PLAFOND_TITRE + 20);
        let cartes = vec![
            ("galaxy", vec![carte("gog_1", "Hors liste", true)]),
            ("gog", vec![carte("gog_", "Sans id", true), carte(&format!("gog_{long_id}"), "Id trop long", true), carte("gog_42", "  \t ", true), carte("gog_7", &long_titre, false)]),
            ("UPLAY", vec![carte("uplay_635", "Trackmania\u{0007}  Turbo", true)]),
        ];
        let l = construire_liste(&cartes, &Complements::default());
        assert_eq!(l.ecartes, 4, "hors liste, id vide, id trop long, titre vide");
        assert_eq!(l.jeux.len(), 2);
        assert_eq!(l.jeux[0].id, "7");
        assert_eq!(l.jeux[0].titre.chars().count(), PLAFOND_TITRE, "titre coupé à 300 caractères");
        assert_eq!((l.jeux[1].source.as_str(), l.jeux[1].id.as_str(), l.jeux[1].titre.as_str()), ("uplay", "635", "Trackmania Turbo"));
        // Un id d'exactement 200 caractères passe.
        let l = construire_liste(&[("steam", vec![carte(&"9".repeat(PLAFOND_ID), "Juste", false)])], &Complements::default());
        assert_eq!((l.jeux.len(), l.ecartes), (1, 0));
    }

    #[test]
    fn un_doublon_ne_fait_qu_une_entree_installee() {
        let cartes = vec![
            ("epic", vec![carte("epic_A", "Possédé", false), carte("epic_A", "Installé", true), carte("epic_A", "Encore possédé", false)]),
            ("steam", vec![carte("620", "Portal 2", true), carte("steam_620", "Portal 2 (Galaxy)", false)]),
        ];
        let mut c = Complements::default();
        c.versions.insert(("epic".into(), "A".into()), "1.0".into());
        let l = construire_liste(&cartes, &c);
        assert_eq!(l.jeux.len(), 2, "{:?}", l.jeux);
        assert!(l.jeux.iter().all(|j| j.installe));
        assert_eq!((l.jeux[0].titre.as_str(), l.jeux[0].version_exe.as_str()), ("Installé", "1.0"));
        assert_eq!(l.jeux[1].titre, "Portal 2");
    }

    #[test]
    fn version_et_identifiants_epic_seulement_ou_il_faut() {
        let cartes = vec![("steam", vec![carte("10", "Pas installé", false)]), ("gog", vec![carte("gog_A", "Pas Epic", true)])];
        let mut c = Complements::default();
        c.versions.insert(("steam".into(), "10".into()), "9.9".into());
        c.epic.insert("A".into(), ("ns".into(), "it".into()));
        let l = construire_liste(&cartes, &c);
        assert_eq!(l.jeux[0].epic_namespace, None, "identifiants Epic pour Epic seulement");
        assert_eq!(l.jeux[1].version_exe, "", "pas de version pour un jeu pas installé");
    }

    #[test]
    fn au_plus_5000_les_installes_d_abord() {
        let mut l: Vec<JeuBoutique> = (0..PLAFOND_JEUX + 10).map(|i| carte(&format!("{i:05}"), "Jeu", false)).collect();
        l.push(carte("99999", "Installé en dernier", true));
        let r = construire_liste(&[("steam", l)], &Complements::default());
        assert_eq!((r.jeux.len(), r.tronques), (PLAFOND_JEUX, 11));
        assert!(r.jeux.iter().any(|j| j.id == "99999" && j.installe), "l'installé est gardé");
        assert!(r.jeux.windows(2).all(|w| w[0].id < w[1].id), "trié");
    }

    #[test]
    fn le_nom_du_pc() {
        assert_eq!(nom_pc(Some("VENKMAN")), "VENKMAN");
        assert_eq!(nom_pc(Some("  PC de   Seb_2.0-é!  ")), "PC de Seb_2.0-");
        assert_eq!(nom_pc(Some("éèà!?")), "PC");
        assert_eq!(nom_pc(None), "PC");
        assert_eq!(nom_pc(Some(&"A".repeat(80))).len(), PLAFOND_PC);
        assert_eq!(nom_pc(Some(&format!("{} B", "A".repeat(59)))), "A".repeat(59), "jamais d'espace final");
    }

    #[test]
    fn l_empreinte_suit_la_liste() {
        let corps = |installe: bool| Corps { pc: "PC".into(), jeux: construire_liste(&[("steam", vec![carte("1", "Un", installe), carte("2", "Deux", false)])], &Complements::default()).jeux };
        assert_eq!(empreinte(&corps(true)), empreinte(&corps(true)));
        assert_ne!(empreinte(&corps(true)), empreinte(&corps(false)));
        assert_eq!(empreinte(&corps(true)).len(), 64);
        // L'ordre des cartes ne change pas l'empreinte (liste triée).
        let a = Corps { pc: "PC".into(), jeux: construire_liste(&[("steam", vec![carte("2", "Deux", false), carte("1", "Un", true)])], &Complements::default()).jeux };
        assert_eq!(empreinte(&a), empreinte(&corps(true)));
    }

    #[test]
    fn decider_selon_empreinte_heure_et_refus() {
        let t = 1_800_000_000;
        let vide = EtatEnvoi::default();
        assert_eq!(decider(&vide, "a", false, "", t, false), Decision::Envoyer);
        assert_eq!(decider(&vide, "a", false, "", t, true), Decision::JetonRefuse);
        assert_eq!(decider(&vide, "a", true, "", t, false), Decision::Vide, "jamais une liste vide au premier envoi");
        let e = EtatEnvoi { empreinte: "a".into(), envoye_le: t - 10, empreinte_refusee: "b".into(), ..Default::default() };
        assert_eq!(decider(&e, "a", false, "", t, false), Decision::Inchangee);
        assert_eq!(decider(&e, "b", false, "", t + 7200, false), Decision::Refusee);
        assert_eq!(decider(&e, "c", false, "", t, false), Decision::TropTot);
        assert_eq!(decider(&e, "c", true, "", t + 7200, false), Decision::Envoyer, "une liste vidée peut partir après un premier envoi (si la chute est confirmée)");
        assert_eq!(decider(&e, "c", false, "", t - 10 + DELAI_ENTRE_ENVOIS, false), Decision::Envoyer, "une heure après");
        assert_eq!(decider(&e, "c", false, "", t - 100, false), Decision::Envoyer, "horloge revenue en arrière : jamais bloqué");
        assert_eq!(peut_tenter(&e, t, false), Some(Decision::TropTot));
        assert_eq!(peut_tenter(&vide, t, false), None);
    }

    #[test]
    fn une_tentative_ratee_compte_dans_le_plafond_horaire() {
        let t = 1_800_000_000;
        let e = EtatEnvoi { tente_le: t - 60, ..Default::default() };
        assert_eq!(peut_tenter(&e, t, false), Some(Decision::TropTot));
        assert_eq!(decider(&e, "a", false, "", t, false), Decision::TropTot);
        assert_eq!(decider(&e, "a", false, "", t - 60 + DELAI_ENTRE_ENVOIS, false), Decision::Envoyer);
    }

    fn envoye(source: &str, id: &str, installe: bool) -> JeuEnvoye {
        JeuEnvoye { source: source.into(), id: id.into(), titre: id.into(), installe, version_exe: String::new(), epic_namespace: None, epic_item: None }
    }

    #[test]
    fn les_chutes_et_leur_confirmation() {
        let t = 1_800_000_000;
        let mut prec = EtatEnvoi { empreinte: "x".into(), envoye_le: t - 7200, ..Default::default() };
        prec.par_source.insert("steam".into(), 3);
        prec.par_source.insert("epic".into(), 2);
        let pas_de_lecture: Vec<LectureSource> = vec![];
        // Rien ne tombe.
        assert_eq!(signature_chute(&prec, &[envoye("steam", "1", true), envoye("epic", "A", true)], &pas_de_lecture), "");
        // Epic tombe à zéro.
        assert_eq!(signature_chute(&prec, &[envoye("steam", "1", true)], &pas_de_lecture), "epic");
        // Liste vidée.
        assert_eq!(signature_chute(&prec, &[], &pas_de_lecture), "*vide,epic,steam");
        // Possédés Epic disparus (le jeu installé reste) ou illisibles alors qu'il y en avait.
        prec.possedes_par_source.insert("epic".into(), 1);
        let possede_garde = [envoye("steam", "1", true), envoye("epic", "A", true), envoye("epic", "B", false)];
        assert_eq!(signature_chute(&prec, &possede_garde, &pas_de_lecture), "");
        assert_eq!(signature_chute(&prec, &possede_garde[..2], &pas_de_lecture), "epic:possedes");
        let illisible = vec![lecture_source("epic", false, false, false, true)];
        assert_eq!(signature_chute(&prec, &possede_garde, &illisible), "epic:possedes");
        // Cache absent : rien à lire, pas illisible ; Steam n'a pas cette lecture.
        assert_eq!(lecture_source("epic", true, true, false, false).possedes_lus, Some(true));
        assert_eq!(lecture_source("epic", true, true, false, true).possedes_lus, Some(false));
        assert_eq!(lecture_source("steam", true, true, false, true).possedes_lus, None, "Steam n'a pas cette lecture");

        // Premier constat : noté, pas envoyé ; même constat 5 min après : toujours pas ; 10 min après : envoyé.
        let mut e = prec.clone();
        assert!(noter_chute(&mut e, "epic", t));
        assert_eq!(decider(&e, "y", false, "epic", t, false), Decision::ChuteAConfirmer);
        assert!(!noter_chute(&mut e, "epic", t + 300), "la date du premier constat reste");
        assert_eq!(decider(&e, "y", false, "epic", t + 300, false), Decision::ChuteAConfirmer);
        assert_eq!(decider(&e, "y", false, "epic", t + DELAI_CONFIRMATION_CHUTE, false), Decision::Envoyer);
        // Un AUTRE constat recommence l'attente ; plus de chute : oubliée.
        assert!(noter_chute(&mut e, "steam", t + 900));
        assert_eq!(decider(&e, "y", false, "steam", t + 1000, false), Decision::ChuteAConfirmer);
        assert!(noter_chute(&mut e, "", t + 1000));
        assert_eq!((e.chute.as_str(), e.chute_le), ("", 0));
    }

    #[test]
    fn une_baisse_forte_des_possedes_est_une_chute_a_confirmer() {
        let t = 1_800_000_000;
        let mut prec = EtatEnvoi { empreinte: "x".into(), envoye_le: t - 7200, ..Default::default() };
        prec.par_source.insert("epic".into(), 501);
        prec.possedes_par_source.insert("epic".into(), 500);
        let rien: Vec<LectureSource> = vec![];
        let liste = |n: usize| {
            let mut l = vec![envoye("epic", "installe", true)];
            l.extend((0..n).map(|i| envoye("epic", &format!("p{i}"), false)));
            l
        };
        assert_eq!(signature_chute(&prec, &liste(250), &rien), "", "la moitié tout juste : pas une chute");
        assert_eq!(signature_chute(&prec, &liste(249), &rien), "epic:baisse");
        assert_eq!(signature_chute(&prec, &liste(10), &rien), "epic:baisse");
        assert_eq!(signature_chute(&prec, &liste(0), &rien), "epic:possedes", "à zéro : la chute d'avant");
        // Une petite liste (moins de 20 au dernier envoi) : une baisse n'est jamais une chute.
        prec.possedes_par_source.insert("epic".into(), 19);
        assert_eq!(signature_chute(&prec, &liste(1), &rien), "");
        prec.possedes_par_source.insert("epic".into(), POSSEDES_MIN_BAISSE);
        assert_eq!(signature_chute(&prec, &liste(9), &rien), "epic:baisse");
        // La même confirmation à 10 minutes que la chute à zéro.
        let mut e = prec.clone();
        assert!(noter_chute(&mut e, "epic:baisse", t));
        assert_eq!(decider(&e, "y", false, "epic:baisse", t + 300, false), Decision::ChuteAConfirmer);
        assert_eq!(decider(&e, "y", false, "epic:baisse", t + DELAI_CONFIRMATION_CHUTE, false), Decision::Envoyer);
    }

    #[test]
    fn une_boutique_presente_illisible_bloque_l_envoi() {
        assert_eq!(sources_illisibles(&[lecture_source("epic", true, false, false, false)]), 1);
        assert_eq!(sources_illisibles(&[lecture_source("epic", false, false, false, false)]), 0, "lanceur absent : pas illisible");
        assert_eq!(sources_illisibles(&[lecture_source("steam", true, true, false, false)]), 0);
        assert_eq!(sources_illisibles(&[lecture_source("epic", true, true, false, true)]), 1, "possédés présents mais illisibles");
        assert_eq!(sources_illisibles(&[lecture_source("uplay", true, true, false, false)]), 0, "pas de cache des possédés : rien d'illisible");
    }

    #[test]
    fn lire_la_reponse_reelle_et_les_erreurs() {
        // La réponse 200 RÉELLE du contrat 1.65.
        assert_eq!(lire_reponse(200, br#"{"ok": true, "recus": 2, "ignores": 0, "nouveaux": 2}"#), Issue::Recu(Recu { ok: true, recus: 2, ignores: 0, nouveaux: 2 }));
        assert!(matches!(lire_reponse(200, br#"{"ok": true, "recus": 1, "ignores": 0, "nouveaux": 0, "autre": [1]}"#), Issue::Recu(_)), "un champ en plus est toléré");
        assert_eq!(lire_reponse(200, b"pas du json"), Issue::Echec(200));
        assert_eq!(lire_reponse(200, br#"{"ok": false}"#), Issue::Echec(200));
        assert_eq!(lire_reponse(400, br#"{"ok": false, "code": "corps_invalide", "detail": "pc"}"#), Issue::CorpsInvalide("corps_invalide".into()));
        assert_eq!(lire_reponse(400, br#"{"ok": false, "code": "<script>"}"#), Issue::CorpsInvalide("inconnu".into()));
        assert_eq!(lire_reponse(401, b""), Issue::JetonRefuse);
        assert_eq!(lire_reponse(403, b""), Issue::JetonRefuse);
        assert_eq!(lire_reponse(404, b""), Issue::ServeurAncien);
        assert_eq!(lire_reponse(503, b""), Issue::Echec(503));
    }

    fn dossier_test(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join("frogtend-tests-bibliotheque-pc").join(nom);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn l_etat_se_relit_et_un_fichier_abime_vaut_rien() {
        let d = dossier_test("etat");
        assert_eq!(lire_etat(&d), EtatEnvoi::default());
        let mut e = EtatEnvoi { empreinte: "x".into(), envoye_le: 5, ..Default::default() };
        e.versions.push(("steam".into(), "1".into(), "2.5".into()));
        e.par_source.insert("steam".into(), 1);
        ecrire_etat(&d, &e).unwrap();
        assert_eq!(lire_etat(&d), e);
        assert!(!d.join(format!("{FICHIER_ETAT}.part")).exists());
        std::fs::write(d.join(FICHIER_ETAT), b"{abime").unwrap();
        assert_eq!(lire_etat(&d), EtatEnvoi::default());
    }

    #[test]
    fn le_programme_sur() {
        let d = dossier_test("programme");
        std::fs::create_dir_all(d.join("Binaries").join("Win64")).unwrap();
        std::fs::write(d.join("Binaries").join("Win64").join("Jeu.exe"), b"MZ").unwrap();
        std::fs::write(d.join("EOSBootstrapper.exe"), b"MZ").unwrap();
        assert_eq!(programme_sur(&d, "Binaries/Win64/Jeu.exe"), Some(d.join("Binaries/Win64/Jeu.exe")));
        assert!(programme_sur(&d, "EOSBootstrapper.exe").is_none(), "l'amorce d'Epic n'est pas le jeu");
        assert!(programme_sur(&d, "Absent.exe").is_none());
        assert!(programme_sur(&d, "../Jeu.exe").is_none());
        assert!(programme_sur(&d, "").is_none());
        assert!(programme_sur(&d, "Binaries").is_none(), "pas un .exe");
        let absolu = d.join("Binaries").join("Win64").join("Jeu.exe");
        assert!(programme_sur(&d, &absolu.to_string_lossy()).is_none(), "jamais un chemin absolu");
    }

    #[test]
    fn versions_des_mods_pour_les_installes() {
        let cartes = vec![("steam", vec![carte("1091500", "Cyberpunk 2077", true), carte("10", "Pas installé", false)]), ("epic", vec![carte("epic_A", "A", true)])];
        let mut v = BTreeMap::new();
        v.insert(crate::ludotheque::id_boutique("steam", "1091500"), "2.5".to_string());
        v.insert(crate::ludotheque::id_boutique("steam", "10"), "1.0".to_string());
        v.insert(crate::ludotheque::id_boutique("epic", "A"), "3.1".to_string());
        let mut c = Complements::default();
        c.versions.insert(("epic".into(), "A".into()), "manifeste".into());
        ajouter_versions_mods(&mut c, &cartes, &v);
        assert_eq!(c.versions.get(&("steam".into(), "1091500".into())).map(String::as_str), Some("2.5"));
        assert!(!c.versions.contains_key(&("steam".into(), "10".into())));
        assert_eq!(c.versions.get(&("epic".into(), "A".into())).map(String::as_str), Some("3.1"), "les Mods PC d'abord");
    }

    fn lu(source: &str) -> LectureSource {
        lecture_source(source, true, true, true, true)
    }

    fn releve(cartes: Vec<(&'static str, Vec<JeuBoutique>)>) -> Releve {
        let lectures = cartes.iter().map(|(b, _)| lu(b)).collect();
        Releve { pc: "Bureau".into(), cartes, complements: Complements::default(), lectures }
    }

    fn mock_200<'a>(s: &'a httpmock::MockServer) -> httpmock::Mock<'a> {
        s.mock(|w, t| {
            w.method(httpmock::Method::PUT).path("/api/jeux/v1/pc/bibliotheque");
            t.status(200).json_body(serde_json::json!({"ok": true, "recus": 1, "ignores": 0, "nouveaux": 1}));
        })
    }

    /// Bout à bout sur un serveur SIMULÉ : envoi, puis même liste = rien ; 400 retenu ; 401 = plus rien avec CE jeton.
    #[tokio::test]
    async fn envoyer_sur_un_serveur_simule() {
        use httpmock::prelude::*;
        let s = MockServer::start();
        let d = dossier_test("envoi");
        let r = || releve(vec![("steam", vec![carte("1091500", "Cyberpunk 2077", true)])]);
        let attendu = Corps { pc: "Bureau".into(), jeux: construire_liste(&r().cartes, &Complements::default()).jeux };
        let mut m = s.mock(|w, t| {
            w.method(httpmock::Method::PUT).path("/api/jeux/v1/pc/bibliotheque").header("authorization", "Bearer jeton-test").json_body(serde_json::to_value(&attendu).unwrap());
            t.status(200).json_body(serde_json::json!({"ok": true, "recus": 1, "ignores": 0, "nouveaux": 1}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "jeton-test").unwrap();
        let notes = std::sync::Mutex::new(Vec::<String>::new());
        let journal = |m: &str| notes.lock().unwrap().push(m.to_string());
        let t = 1_800_000_000;
        let (dec, issue) = envoyer(&c, &d, r(), t, &journal).await;
        assert_eq!(dec, Decision::Envoyer);
        assert!(matches!(issue, Some(Issue::Recu(Recu { recus: 1, nouveaux: 1, .. }))));
        m.assert_hits(1);
        // Contrat 1.69 : un jeu AJOUTÉ chez Firehouse → la synchronisation suivante relira tout le catalogue.
        assert!(d.join(CATALOGUE_A_RELIRE).is_file());
        // Un contenu unique à chaque pose (une relecture en cours ne retire que le drapeau qu'elle a lu).
        let pose = std::fs::read(d.join(CATALOGUE_A_RELIRE)).unwrap();
        assert!(!pose.is_empty());
        assert_ne!(contenu_unique().into_bytes(), pose);
        let etat = lire_etat(&d);
        assert_eq!((etat.envoye_le, etat.tente_le, etat.par_source.get("steam").copied()), (t, t, Some(1)));
        // Même liste, deux heures plus tard : rien ne part.
        assert_eq!(envoyer(&c, &d, r(), t + 7200, &journal).await.0, Decision::Inchangee);
        m.assert_hits(1);
        // Le journal : des nombres, jamais un titre ni le jeton.
        let n = notes.lock().unwrap().join("\n");
        assert!(n.contains("reçus 1") && !n.contains("Cyberpunk") && !n.contains("jeton-test"), "{n}");
        m.delete();

        // 400 : l'empreinte est retenue et pas renvoyée.
        let autre = || releve(vec![("steam", vec![carte("1091500", "Cyberpunk 2077", true), carte("1245620", "ELDEN RING", false)])]);
        let mut m400 = s.mock(|w, t| {
            w.method(httpmock::Method::PUT).path("/api/jeux/v1/pc/bibliotheque");
            t.status(400).json_body(serde_json::json!({"ok": false, "code": "corps_invalide", "detail": "x"}));
        });
        assert_eq!(envoyer(&c, &d, autre(), t + 7200, &journal).await.1, Some(Issue::CorpsInvalide("corps_invalide".into())));
        assert_eq!(envoyer(&c, &d, autre(), t + 20000, &journal).await.0, Decision::Refusee);
        m400.assert_hits(1);
        m400.delete();

        // 401 : plus aucun envoi avec CE jeton ; un NOUVEAU jeton du même profil est essayé.
        let m401 = s.mock(|w, t| {
            w.method(httpmock::Method::PUT).path("/api/jeux/v1/pc/bibliotheque").header("authorization", "Bearer jeton-test");
            t.status(401).json_body(serde_json::json!({"ok": false, "code": "jeton"}));
        });
        let troisieme = || releve(vec![("steam", vec![carte("1091500", "Cyberpunk 2077", true), carte("620", "Portal 2", true)])]);
        assert_eq!(envoyer(&c, &d, troisieme(), t + 30000, &journal).await.1, Some(Issue::JetonRefuse));
        assert_eq!(envoyer(&c, &d, troisieme(), t + 40000, &journal).await.0, Decision::JetonRefuse);
        m401.assert_hits(1);
        let m_neuf = s.mock(|w, t| {
            w.method(httpmock::Method::PUT).path("/api/jeux/v1/pc/bibliotheque").header("authorization", "Bearer jeton-neuf");
            t.status(200).json_body(serde_json::json!({"ok": true, "recus": 2, "ignores": 0, "nouveaux": 1}));
        });
        let neuf = crate::firehouse::Client::nouveau(&s.base_url(), "jeton-neuf").unwrap();
        assert!(matches!(envoyer(&neuf, &d, troisieme(), t + 50000, &journal).await.1, Some(Issue::Recu(_))));
        m_neuf.assert_hits(1);
    }

    /// Epic présent mais illisible : aucun PUT (la liste remplacerait celle de Firehouse en perdant Epic).
    #[tokio::test]
    async fn epic_illisible_aucun_envoi() {
        let s = httpmock::MockServer::start();
        let m = mock_200(&s);
        let d = dossier_test("epic-illisible");
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let mut r = releve(vec![("steam", vec![carte("620", "Portal 2", true)]), ("epic", vec![])]);
        r.lectures[1] = lecture_source("epic", true, false, true, true);
        assert_eq!(envoyer(&c, &d, r, 1_800_000_000, &|_| {}).await, (Decision::Illisible, None));
        m.assert_hits(0);
        assert_eq!(lire_etat(&d), EtatEnvoi::default(), "rien n'est noté (même pas une tentative)");
    }

    /// Une source qui tombe à zéro une fois : pas d'envoi ; la même chute 10 minutes plus tard (après l'heure) : envoi.
    #[tokio::test]
    async fn une_source_a_zero_doit_se_confirmer() {
        let s = httpmock::MockServer::start();
        let m = mock_200(&s);
        let d = dossier_test("chute");
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let t = 1_800_000_000;
        let complet = || releve(vec![("steam", vec![carte("620", "Portal 2", true)]), ("epic", vec![carte("epic_A", "Jeu A", true)])]);
        let sans_epic = || releve(vec![("steam", vec![carte("620", "Portal 2", true)]), ("epic", vec![])]);
        assert_eq!(envoyer(&c, &d, complet(), t, &|_| {}).await.0, Decision::Envoyer);
        m.assert_hits(1);
        assert_eq!(envoyer(&c, &d, sans_epic(), t + 7200, &|_| {}).await, (Decision::ChuteAConfirmer, None));
        m.assert_hits(1);
        assert_eq!(lire_etat(&d).chute, "epic");
        assert_eq!(envoyer(&c, &d, sans_epic(), t + 7200 + 300, &|_| {}).await.0, Decision::ChuteAConfirmer, "5 minutes : trop tôt");
        assert_eq!(envoyer(&c, &d, sans_epic(), t + 7200 + DELAI_CONFIRMATION_CHUTE, &|_| {}).await.0, Decision::Envoyer);
        m.assert_hits(2);
        let e = lire_etat(&d);
        assert_eq!((e.chute.as_str(), e.par_source.get("epic")), ("", None));
    }

    /// Epic présent, jeux installés lus, mais catalogue des possédés présent et illisible : aucun PUT non plus.
    #[tokio::test]
    async fn possedes_epic_illisibles_aucun_envoi() {
        let s = httpmock::MockServer::start();
        let m = mock_200(&s);
        let d = dossier_test("possedes-illisibles");
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let mut r = releve(vec![("steam", vec![carte("620", "Portal 2", true)]), ("epic", vec![carte("epic_A", "Jeu A", true)])]);
        r.lectures[1] = lecture_source("epic", true, true, false, true);
        assert_eq!(envoyer(&c, &d, r, 1_800_000_000, &|_| {}).await, (Decision::Illisible, None));
        m.assert_hits(0);
    }

    /// Jamais une liste vide au tout premier envoi.
    #[tokio::test]
    async fn jamais_vide_au_premier_envoi() {
        let s = httpmock::MockServer::start();
        let m = mock_200(&s);
        let d = dossier_test("vide");
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        assert_eq!(envoyer(&c, &d, releve(vec![("steam", vec![])]), 1_800_000_000, &|_| {}).await, (Decision::Vide, None));
        m.assert_hits(0);
    }

    /// Une version envoyée reste tant que le jeu est installé et que rien de neuf n'est connu ; oubliée sinon.
    #[tokio::test]
    async fn la_version_envoyee_est_reprise() {
        let s = httpmock::MockServer::start();
        let mut m = mock_200(&s);
        let d = dossier_test("versions");
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let t = 1_800_000_000;
        let mut avec = releve(vec![("steam", vec![carte("1091500", "Cyberpunk 2077", true), carte("620", "Portal 2", true)])]);
        avec.complements.versions.insert(("steam".into(), "1091500".into()), "2.5".into());
        assert_eq!(envoyer(&c, &d, avec, t, &|_| {}).await.0, Decision::Envoyer);
        assert_eq!(lire_etat(&d).versions, vec![("steam".to_string(), "1091500".to_string(), "2.5".to_string())]);
        // Au démarrage suivant, les Mods PC n'ont rien lu : même liste (version reprise), rien ne part.
        let sans = || releve(vec![("steam", vec![carte("1091500", "Cyberpunk 2077", true), carte("620", "Portal 2", true)])]);
        assert_eq!(envoyer(&c, &d, sans(), t + 7200, &|_| {}).await.0, Decision::Inchangee);
        m.assert_hits(1);
        m.delete();
        // Désinstallé : la version n'est plus envoyée, ni gardée.
        let m2 = s.mock(|w, t| {
            w.method(httpmock::Method::PUT).path("/api/jeux/v1/pc/bibliotheque").body_contains(r#""version_exe":"""#).body_contains(r#""installe":false"#);
            t.status(200).json_body(serde_json::json!({"ok": true, "recus": 2, "ignores": 0, "nouveaux": 0}));
        });
        let desinstalle = releve(vec![("steam", vec![carte("1091500", "Cyberpunk 2077", false), carte("620", "Portal 2", true)])]);
        let _ = std::fs::remove_file(d.join(CATALOGUE_A_RELIRE));
        assert_eq!(envoyer(&c, &d, desinstalle, t + 20000, &|_| {}).await.0, Decision::Envoyer);
        m2.assert_hits(1);
        assert!(!d.join(CATALOGUE_A_RELIRE).exists(), "aucun jeu ajouté (nouveaux: 0) : pas de relecture complète");
        assert!(lire_etat(&d).versions.is_empty());
    }

    /// Coupure simulée (un faux serveur à nous, sur un port pris par le test, qui ferme la connexion sans répondre) :
    /// une tentative notée (au plus une par heure), aucun envoi réussi retenu.
    #[tokio::test]
    async fn hors_ligne_rien_n_est_retenu() {
        let d = dossier_test("hors-ligne");
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = format!("http://{}", ecoute.local_addr().unwrap());
        let coupeur = std::thread::spawn(move || {
            // Accepte UNE connexion et la ferme aussitôt ; l'écoute se ferme ensuite (port libéré).
            let _ = ecoute.accept();
        });
        let c = crate::firehouse::Client::nouveau(&adresse, "j").unwrap();
        let t = 1_800_000_000;
        let r = || releve(vec![("steam", vec![carte("620", "Portal 2", true)])]);
        assert_eq!(envoyer(&c, &d, r(), t, &|_| {}).await, (Decision::Envoyer, Some(Issue::Reseau)));
        coupeur.join().unwrap();
        let e = lire_etat(&d);
        assert_eq!((e.empreinte.as_str(), e.envoye_le, e.tente_le), ("", 0, t));
        assert_eq!(envoyer(&c, &d, r(), t + 60, &|_| {}).await, (Decision::TropTot, None));
    }
}
