//! Contrat 1.79 § F.9 (besoin 96, Firehouse 4.159.0, accepté par Seb le 30/12) : les EMPREINTES des fichiers d'origine
//! de Kingdom Hearts, remontées à Firehouse et relues par un autre PC.
//!
//! - **Envoi** (`PUT /nexus/{domaine}/originaux`, idempotent) : après la copie des originaux d'un sous-jeu, les noms
//!   seuls (jamais un chemin), tailles et sha256 des fichiers gardés, la boutique, la FileVersion de l'exe du sous-jeu
//!   (4 entiers), la langue d'image (`en`/`dt`) et `apres_verification` — VRAI seulement après une vérification Steam
//!   vue en entier (bit « vérification » puis retour à « installé ») ; faux avec le repli manuel des 10 minutes ou la
//!   parole de la personne (Epic). Un envoi qui échoue ne bloque JAMAIS la pose : il est gardé dans le dossier du
//!   sous-jeu (`originaux_a_envoyer.json`) et renvoyé plus tard.
//! - **Lecture** (`GET` même route) : la référence n'est qu'un COMPLÉMENT. Si CHAQUE fichier voulu a l'état `sure`, et
//!   que sa taille et son sha256, recalculés à l'instant sur le disque, sont égaux, la confirmation d'intégrité peut être
//!   accordée sans repasser par Steam — liée à ces empreintes : chaque copie d'original les exige ensuite
//!   (`patchs_kh::garder_originaux`). `desaccord`, absence, 404, panne, un seul écart : le parcours d'aujourd'hui.
//! - `pc` : un identifiant opaque (32 hex) tiré au hasard une fois par installation de Frogtend, jamais le nom d'une
//!   machine ni d'un compte, jamais journalisé.

use crate::erreurs::{Erreur, Resultat};
use crate::patchs_kh as pk;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Au plus ce nombre de fichiers par envoi (contrat : 64, non vide).
pub const FICHIERS_MAX: usize = 64;

/// Le nom du fichier de l'identifiant du PC, dans les données de Frogtend.
pub const FICHIER_PC: &str = "pc-originaux-kh.txt";

/// Le nom de l'envoi en attente, dans le dossier du sous-jeu (`<jeu>/Frogtend/patchs_kh/<sous_jeu>/`).
pub const FICHIER_ENVOI: &str = "originaux_a_envoyer.json";

/// Ce que l'interface dit quand Firehouse a reconnu les fichiers d'origine.
pub const RECONNUS: &str = "Fichiers d'origine reconnus par Firehouse : pas besoin de vérifier l'intégrité.";

/// Le sous-jeu du contrat (`kh1`, `kh2`, `bbs`, `recom`) d'un domaine de la collection.
pub fn sous_jeu_contrat(domaine: &str) -> Option<&'static str> {
    match domaine {
        "kingdomheartsfinalmix" => Some("kh1"),
        "kingdomhearts2finalmix" => Some("kh2"),
        "kingdomheartsbirthbysleepfinalmix" => Some("bbs"),
        "kingdomheartsrechainofmemories" => Some("recom"),
        _ => None,
    }
}

/// Le sous-jeu d'un nom de fichier, d'après son préfixe (`kh2_first.pkg` → `kh2`, `Recom.hed` → `recom`).
pub fn sous_jeu_du_nom(nom: &str) -> Option<&'static str> {
    if !pk::fichier_cible_sur(nom) {
        return None;
    }
    let n = nom.to_ascii_lowercase();
    if n.starts_with("kh1_") {
        Some("kh1")
    } else if n.starts_with("kh2_") {
        Some("kh2")
    } else if n.starts_with("bbs_") {
        Some("bbs")
    } else if n == "recom.pkg" || n == "recom.hed" {
        Some("recom")
    } else {
        None
    }
}

/// Une FileVersion du contrat : 4 entiers (1 à 9 chiffres) séparés par des points.
pub fn version_sure(v: &str) -> bool {
    let p: Vec<&str> = v.split('.').collect();
    p.len() == 4 && p.iter().all(|x| (1..=9).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_digit()))
}

/// Un identifiant de PC : 32 hexadécimaux minuscules.
pub fn pc_sur(pc: &str) -> bool {
    pc.len() == 32 && pc.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Une boutique de l'envoi (celles qui ont un savoir KH : Steam, Epic).
pub fn boutique_sure(b: &str) -> bool {
    matches!(b, "steam" | "epic")
}

/// Le contenu d'un fichier d'identifiant valable : 32 hex, suivi d'un saut de ligne facultatif.
fn contenu_pc(o: &[u8]) -> Option<String> {
    let t = std::str::from_utf8(o).ok()?;
    let t = t.strip_suffix("\r\n").or_else(|| t.strip_suffix('\n')).unwrap_or(t);
    pc_sur(t).then(|| t.to_string())
}

/// L'identifiant de CE PC (tiré au hasard la première fois, gardé dans les données de Frogtend). Un fichier vide ou
/// abîmé (une écriture ratée) est retiré puis réécrit ; un lien, un dossier : `None`, rien n'est envoyé. L'écriture
/// passe par un provisoire puis un lien dur (jamais un fichier à moitié écrit, jamais l'identifiant d'un autre Frogtend
/// écrasé : s'il a gagné, le sien est relu) ; là où le lien dur n'existe pas (exFAT, FAT32…), par `create_new`.
pub fn identifiant_pc(donnees: &Path) -> Option<String> {
    identifiant_pc_avec(donnees, &|a, b| std::fs::hard_link(a, b))
}

/// La garde de la lecture et de la réparation de l'identifiant (deux appels en même temps dans ce Frogtend).
static PC: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Le lien dur n'est pas possible sur ce disque (exFAT, FAT32, dossier redirigé…) : on écrit alors directement.
fn lien_impossible(e: &std::io::Error) -> bool {
    // ERROR_INVALID_FUNCTION (1), ERROR_NOT_SUPPORTED (50), ERROR_NOT_SAME_DEVICE (17) : pas de lien dur ici.
    e.kind() == std::io::ErrorKind::Unsupported || matches!(e.raw_os_error(), Some(1 | 17 | 50))
}

/// [`identifiant_pc`], le lien dur injecté (les tests simulent un disque qui ne les prend pas).
fn identifiant_pc_avec(donnees: &Path, lier: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> Option<String> {
    let _g = PC.lock().unwrap_or_else(|x| x.into_inner());
    let f = donnees.join(FICHIER_PC);
    match std::fs::symlink_metadata(&f) {
        Ok(m) if m.is_file() && !crate::garde::est_un_lien(&f) => {
            let lire = || -> Option<Vec<u8>> {
                use std::io::Read;
                let mut o = Vec::new();
                std::fs::File::open(&f).ok()?.take(65).read_to_end(&mut o).ok()?;
                Some(o)
            };
            let lu = lire()?;
            if let Some(pc) = contenu_pc(&lu) {
                return Some(pc);
            }
            // Abîmé : retiré (c'est le fichier de Frogtend) seulement s'il vaut ENCORE ce qui a été lu — jamais un
            // identifiant écrit entre-temps par un autre Frogtend.
            let encore = lire()?;
            if encore != lu {
                return contenu_pc(&encore);
            }
            std::fs::remove_file(&f).ok()?;
        }
        Ok(_) => return None,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return None,
    }
    use rand::RngCore;
    let mut o = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut o);
    let pc: String = o.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::create_dir_all(donnees).ok()?;
    let ecrire = |p: &Path| -> std::io::Result<()> {
        use std::io::Write;
        let mut h = std::fs::OpenOptions::new().write(true).create_new(true).open(p)?;
        h.write_all(pc.as_bytes())?;
        h.sync_all()
    };
    let tmp = donnees.join(format!("{FICHIER_PC}.{pc}.tmp"));
    let lie = ecrire(&tmp).and_then(|_| lier(&tmp, &f));
    let _ = std::fs::remove_file(&tmp);
    let lie = match lie {
        // Pas de lien dur sur ce disque : `create_new` et l'écriture directe (jamais par-dessus un fichier là).
        Err(e) if lien_impossible(&e) => ecrire(&f),
        r => r,
    };
    match lie {
        Ok(()) => Some(pc),
        // Un autre Frogtend l'a écrit entre-temps : le sien vaut.
        Err(_) => std::fs::read(&f).ok().and_then(|o| contenu_pc(&o)),
    }
}

/// Un fichier d'origine tel que le contrat l'envoie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FichierOriginal {
    pub nom: String,
    pub taille_octets: u64,
    pub sha256: String,
}

/// Au plus ce nombre de réponses illisibles avant l'abandon définitif d'un envoi.
pub const ESSAIS_ILLISIBLES_MAX: u32 = 3;

/// L'envoi des empreintes d'un sous-jeu (sans `pc`, ajouté au départ). Gardé tel quel en attente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvoiOriginaux {
    /// Le domaine Nexus du sous-jeu (la route).
    pub domaine: String,
    pub boutique: String,
    /// Le buildid Steam de la ligne (Firehouse 4.160.1 : dans la clé) ; toujours là pour Steam.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buildid: Option<u64>,
    pub version_exe: String,
    pub langue: String,
    pub apres_verification: bool,
    pub fichiers: Vec<FichierOriginal>,
    /// Les réponses 2xx illisibles déjà reçues pour cette note (abandon à [`ESSAIS_ILLISIBLES_MAX`]).
    #[serde(default)]
    pub essais_illisibles: u32,
}

/// L'envoi est-il dans les règles du contrat (sinon : jamais envoyé, jamais gardé) ?
pub fn envoi_sain(e: &EnvoiOriginaux) -> bool {
    let Some(sj) = sous_jeu_contrat(&e.domaine) else { return false };
    boutique_sure(&e.boutique)
        && (e.boutique != "steam" || e.buildid.is_some())
        && e.essais_illisibles < ESSAIS_ILLISIBLES_MAX
        && version_sure(&e.version_exe)
        && matches!(e.langue.as_str(), "en" | "dt")
        && (1..=FICHIERS_MAX).contains(&e.fichiers.len())
        && e.fichiers.iter().all(|f| sous_jeu_du_nom(&f.nom) == Some(sj) && pk::sha_sur(&f.sha256) && f.taille_octets > 0)
        && e.fichiers.iter().enumerate().all(|(i, f)| !e.fichiers[..i].iter().any(|x| x.nom.eq_ignore_ascii_case(&f.nom)))
}

/// Un buildid Steam lisible (un entier ≥ 0, au plus 20 chiffres).
pub fn buildid_de(b: Option<&str>) -> Option<u64> {
    b.filter(|s| (1..=20).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit()))?.parse().ok()
}

/// Le code court d'une langue de la ligne (`Image/en` → `en`).
pub fn code_de(langue: &str) -> Option<&'static str> {
    match langue {
        "Image/en" => Some("en"),
        "Image/dt" => Some("dt"),
        _ => None,
    }
}

/// L'envoi d'après une ligne dont les originaux viennent d'être gardés : `None` si la ligne ne s'y prête pas (langue,
/// version de l'exe ou buildid illisible, nom hors du sous-jeu…). `version_fichier` : la FileVersion de l'exe lue au
/// moment de la copie ; le buildid est celui de la LIGNE (contrôlé par `etat_originaux`).
pub fn envoi_de_la_ligne(ligne: &pk::LigneKh, boutique: &str, version_fichier: Option<&str>, apres_verification: bool) -> Option<EnvoiOriginaux> {
    let e = EnvoiOriginaux {
        domaine: ligne.sous_jeu.clone(),
        boutique: boutique.to_string(),
        buildid: if boutique == "steam" { Some(buildid_de(ligne.steam_buildid.as_deref())?) } else { None },
        version_exe: version_fichier?.to_string(),
        langue: code_de(ligne.langue.as_deref()?)?.to_string(),
        apres_verification,
        fichiers: ligne.originaux.iter().map(|o| FichierOriginal { nom: o.fichier.clone(), taille_octets: o.taille, sha256: o.sha256.clone() }).collect(),
        essais_illisibles: 0,
    };
    envoi_sain(&e).then_some(e)
}

/// La FileVersion (4 entiers) de l'exe d'un sous-jeu, lue sans l'exécuter ; un lien, un fichier absent : `None`.
pub fn version_fichier_du_sous_jeu(jeu: &Path, sous_jeu: &str) -> Option<String> {
    let p = jeu.join(pk::exe_du_sous_jeu(sous_jeu)?);
    if crate::garde::lien_entre(jeu, &p) || !pk::fichier_ordinaire(&p) {
        return None;
    }
    crate::mods::version_fichier_fixe(&p).filter(|v| version_sure(v))
}

fn fichier_envoi(jeu: &Path, sous_jeu: &str) -> Resultat<std::path::PathBuf> {
    Ok(pk::dossier_sous_jeu(jeu, sous_jeu)?.join(FICHIER_ENVOI))
}

/// La garde commune de l'écriture et du retrait des notes d'envoi (la pose qui note, la tâche d'envoi qui retire) :
/// jamais une note plus récente retirée à la place de celle qui est partie.
static NOTES: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn octets_de(e: &EnvoiOriginaux) -> Resultat<Vec<u8>> {
    serde_json::to_vec_pretty(e).map_err(|x| Erreur::Disque(x.to_string()))
}

fn ecrire_note(f: &Path, e: &EnvoiOriginaux) -> Resultat<()> {
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    if crate::garde::est_un_lien(f) {
        return Err(Erreur::Refus("Envoi des empreintes hors des règles.".into()));
    }
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, octets_de(e)?)?;
    std::fs::rename(&tmp, f).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(())
}

/// Garde l'envoi en attente (remplace le précédent du sous-jeu : l'envoi est idempotent et vaut pour l'état gardé).
pub fn noter_envoi(jeu: &Path, e: &EnvoiOriginaux) -> Resultat<()> {
    if !envoi_sain(e) {
        return Err(Erreur::Refus("Envoi des empreintes hors des règles.".into()));
    }
    let f = fichier_envoi(jeu, &e.domaine)?;
    let _g = NOTES.lock().unwrap_or_else(|x| x.into_inner());
    ecrire_note(&f, e)
}

/// L'envoi en attente d'un sous-jeu (illisible, forgé, d'un autre sous-jeu : `None`).
pub fn envoi_en_attente(jeu: &Path, sous_jeu: &str) -> Option<EnvoiOriginaux> {
    let f = fichier_envoi(jeu, sous_jeu).ok()?;
    let m = std::fs::symlink_metadata(&f).ok()?;
    if !m.is_file() || m.len() > 256 * 1024 {
        return None;
    }
    let e: EnvoiOriginaux = serde_json::from_slice(&std::fs::read(&f).ok()?).ok()?;
    (envoi_sain(&e) && e.domaine == sous_jeu).then_some(e)
}

/// La note est-elle, OCTET POUR OCTET, celle qui est partie ? (sous [`NOTES`])
fn note_identique(f: &Path, e: &EnvoiOriginaux) -> bool {
    match (std::fs::read(f), octets_de(e)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// L'envoi est fait (ou refusé pour de bon) : la note est retirée — seulement si c'est ENCORE, octet pour octet, celle
/// qui est partie (une copie plus récente a pu la remplacer entre-temps ; elle ne s'efface jamais).
pub fn envoi_fait(jeu: &Path, e: &EnvoiOriginaux) {
    let Ok(f) = fichier_envoi(jeu, &e.domaine) else { return };
    let _g = NOTES.lock().unwrap_or_else(|x| x.into_inner());
    if note_identique(&f, e) {
        let _ = std::fs::remove_file(f);
    }
}

/// Une réponse 2xx illisible : compté dans la note (si c'est encore elle) ; au 3ᵉ, abandon définitif (retirée).
pub fn envoi_illisible(jeu: &Path, e: &EnvoiOriginaux) {
    let Ok(f) = fichier_envoi(jeu, &e.domaine) else { return };
    let _g = NOTES.lock().unwrap_or_else(|x| x.into_inner());
    if !note_identique(&f, e) {
        return;
    }
    let mut n = e.clone();
    n.essais_illisibles = n.essais_illisibles.saturating_add(1);
    if n.essais_illisibles >= ESSAIS_ILLISIBLES_MAX {
        let _ = std::fs::remove_file(f);
    } else {
        let _ = ecrire_note(&f, &n);
    }
}

/// Note l'envoi après une copie d'originaux. Ce que valent TOUS les originaux notés (`ligne.originaux_par`, la plus
/// faible confirmation des copies successives) décide : Steam vue (et les fichiers copiés inchangés depuis) →
/// `apres_verification` vrai ; la parole de la personne → faux ; reconnue par Firehouse ou inconnue → rien (ce n'est
/// pas une nouvelle vérification). Jamais une erreur : un envoi impossible ne bloque jamais la pose.
pub fn noter_apres_copie(jeu: &Path, ligne: &pk::LigneKh, boutique: Option<&str>) {
    let Some(par) = ligne.originaux_par else { return };
    noter_apres_copie_avec(jeu, ligne, par, boutique, &|| version_fichier_du_sous_jeu(jeu, &ligne.sous_jeu))
}

/// [`noter_apres_copie`], la FileVersion de l'exe lue par `version` (injectée dans les tests ; lue seulement si
/// l'envoi est à faire).
fn noter_apres_copie_avec(jeu: &Path, ligne: &pk::LigneKh, par: pk::ParIntegrite, boutique: Option<&str>, version: &dyn Fn() -> Option<String>) {
    let apres = match par {
        pk::ParIntegrite::Steam => true,
        pk::ParIntegrite::Personne => false,
        pk::ParIntegrite::Firehouse => return,
    };
    // Firehouse 4.159.0 : le savoir KH n'est servi que pour Steam (une autre boutique : 404 `savoir_inconnu`, abandon
    // définitif) — rien n'est même noté pour une autre boutique.
    let Some(b) = boutique.filter(|b| *b == "steam") else { return };
    let v = version();
    if let Some(e) = envoi_de_la_ligne(ligne, b, v.as_deref(), apres) {
        let _ = noter_envoi(jeu, &e);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le client (jamais par la garde des quotas de Nexus : 0 appel à Nexus).
// ---------------------------------------------------------------------------------------------------------------

/// La réponse d'un envoi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueEnvoi {
    /// Reçu (`nouvelle`, `confirmee`, `desaccord`, `aucune`).
    Recu(String),
    /// Refusé pour de bon (400, 404 `savoir_inconnu`) : la note est retirée, jamais renvoyée en boucle.
    Rejete(u16),
    /// 401 ou 403 : le jeton ne permet pas l'envoi — plus rien pour cette session (la note est gardée).
    Interdit(u16),
    /// Une réponse 2xx illisible : comptée dans la note (abandon au 3ᵉ).
    Illisible,
}

/// Les références d'un fichier lues chez Firehouse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub nom: String,
    /// `None` : `desaccord`.
    pub sure: Option<(u64, String)>,
}

fn illisible() -> Erreur {
    Erreur::Serveur("Firehouse a répondu aux empreintes d'origine d'une forme inattendue.".into())
}

/// Lit la réponse d'un envoi (stricte : `ok`, `recus` = le nombre envoyé, le bon `sous_jeu`, `reference` connue).
pub fn lire_reponse_envoi(v: &Value, e: &EnvoiOriginaux) -> Resultat<String> {
    let sj = sous_jeu_contrat(&e.domaine).ok_or_else(illisible)?;
    let r = v["reference"].as_str().unwrap_or("");
    if v["ok"].as_bool() != Some(true) || v["recus"].as_u64() != Some(e.fichiers.len() as u64) || v["sous_jeu"].as_str() != Some(sj) || !matches!(r, "nouvelle" | "confirmee" | "desaccord" | "aucune") {
        return Err(illisible());
    }
    Ok(r.to_string())
}

/// Le corps exact d'un envoi (`buildid` seulement s'il y en a un).
pub fn corps_envoi(pc: &str, e: &EnvoiOriginaux) -> Value {
    let mut c = serde_json::json!({
        "pc": pc, "boutique": e.boutique, "version_exe": e.version_exe, "langue": e.langue,
        "apres_verification": e.apres_verification, "fichiers": e.fichiers,
    });
    if let Some(b) = e.buildid {
        c["buildid"] = serde_json::json!(b);
    }
    c
}

/// `PUT /nexus/{domaine}/originaux`.
pub async fn envoyer(client: &crate::firehouse::Client, pc: &str, e: &EnvoiOriginaux) -> Resultat<IssueEnvoi> {
    if !pc_sur(pc) || !envoi_sain(e) {
        return Err(Erreur::Refus("Envoi des empreintes hors des règles.".into()));
    }
    let octets = serde_json::to_vec(&corps_envoi(pc, e)).map_err(|_| Erreur::Disque("Demande impossible à préparer.".into()))?;
    let b = client.brute(reqwest::Method::PUT, &format!("/nexus/{}/originaux", e.domaine), Some(octets), &[("content-type", "application/json".into())]).await?;
    match b.statut {
        200..=299 => match serde_json::from_slice::<Value>(&b.octets).ok().and_then(|v| lire_reponse_envoi(&v, e).ok()) {
            Some(r) => Ok(IssueEnvoi::Recu(r)),
            None => Ok(IssueEnvoi::Illisible),
        },
        400 | 404 => Ok(IssueEnvoi::Rejete(b.statut)),
        401 | 403 => Ok(IssueEnvoi::Interdit(b.statut)),
        st => Err(crate::firehouse::erreur_du_statut(st, &b.octets)),
    }
}

/// Lit la réponse d'une lecture (stricte : la même clé que demandée — `jeu` est le domaine normalisé, comparé sans
/// tenir compte des majuscules —, des noms du sous-jeu sans doublon, `sure` avec taille et sha, `desaccord` avec des
/// `null`). Une seule ligne de travers : toute la réponse est refusée.
pub fn lire_references(v: &Value, domaine: &str, boutique: &str, buildid: Option<u64>, version_exe: &str, langue: &str) -> Resultat<Vec<Reference>> {
    let sj = sous_jeu_contrat(domaine).ok_or_else(illisible)?;
    if v["ok"].as_bool() != Some(true)
        || !v["jeu"].as_str().is_some_and(|j| j.eq_ignore_ascii_case(domaine))
        || v["boutique"].as_str() != Some(boutique)
        || v["version_exe"].as_str() != Some(version_exe)
        || v["langue"].as_str() != Some(langue)
        // L'écho du `buildid` (Firehouse 4.160.1), s'il est là, doit être celui demandé.
        || (!v["buildid"].is_null() && v["buildid"].as_u64() != buildid)
    {
        return Err(illisible());
    }
    let l = v["references"].as_array().ok_or_else(illisible)?;
    if l.len() > FICHIERS_MAX * 4 {
        return Err(illisible());
    }
    let mut r: Vec<Reference> = Vec::with_capacity(l.len());
    for x in l {
        let nom = x["nom"].as_str().ok_or_else(illisible)?;
        if x["sous_jeu"].as_str() != Some(sj) || sous_jeu_du_nom(nom) != Some(sj) || r.iter().any(|y| y.nom.eq_ignore_ascii_case(nom)) {
            return Err(illisible());
        }
        let sure = match x["etat"].as_str() {
            Some("sure") => {
                let t = x["taille_octets"].as_u64().filter(|t| *t > 0).ok_or_else(illisible)?;
                let s = x["sha256"].as_str().filter(|s| pk::sha_sur(s)).ok_or_else(illisible)?;
                Some((t, s.to_string()))
            }
            Some("desaccord") if x["taille_octets"].is_null() && x["sha256"].is_null() => None,
            _ => return Err(illisible()),
        };
        r.push(Reference { nom: nom.to_string(), sure });
    }
    Ok(r)
}

/// `GET /nexus/{domaine}/originaux?boutique=&version_exe=&langue=&sous_jeu=[&buildid=]` ; 404 (`savoir_inconnu`, jeu
/// caché) : `None`. Steam : le buildid est exigé (la clé est exacte chez Firehouse 4.160.1).
pub async fn references(client: &crate::firehouse::Client, domaine: &str, boutique: &str, buildid: Option<u64>, version_exe: &str, langue: &str) -> Resultat<Option<Vec<Reference>>> {
    let sj = sous_jeu_contrat(domaine).ok_or_else(|| Erreur::Refus("Sous-jeu inconnu.".into()))?;
    if !boutique_sure(boutique) || (boutique == "steam" && buildid.is_none()) || !version_sure(version_exe) || !matches!(langue, "en" | "dt") {
        return Err(Erreur::Refus("Lecture des empreintes hors des règles.".into()));
    }
    // Chaque valeur est vérifiée ci-dessus (lettres, chiffres, points) : rien à échapper.
    let mut route = format!("/nexus/{domaine}/originaux?boutique={boutique}&version_exe={version_exe}&langue={langue}&sous_jeu={sj}");
    if let Some(b) = buildid {
        route.push_str(&format!("&buildid={b}"));
    }
    let b = client.brute(reqwest::Method::GET, &route, None, &[]).await?;
    match b.statut {
        200..=299 => {
            let v: Value = serde_json::from_slice(&b.octets).map_err(|_| illisible())?;
            lire_references(&v, domaine, boutique, buildid, version_exe, langue).map(Some)
        }
        404 => Ok(None),
        st => Err(crate::firehouse::erreur_du_statut(st, &b.octets)),
    }
}

/// Les empreintes de RÉFÉRENCE de chaque fichier voulu — seulement si CHACUN a une référence `sure` ; sinon `None`.
pub fn references_sures(refs: &[Reference], fichiers: &[String]) -> Option<Vec<pk::EmpreinteFichier>> {
    if fichiers.is_empty() {
        return None;
    }
    fichiers
        .iter()
        .map(|f| {
            let r = refs.iter().find(|r| r.nom.eq_ignore_ascii_case(f))?;
            let (taille, sha256) = r.sure.clone()?;
            Some(pk::EmpreinteFichier { fichier: f.clone(), taille, sha256 })
        })
        .collect()
}

/// Les fichiers du jeu (dans la langue choisie) valent-ils TOUS leur référence, taille d'abord (rien n'est haché pour
/// rien) puis sha256 recalculé à l'instant ? Un fichier absent, un lien, un écart : faux.
pub fn fichiers_conformes(jeu: &Path, langue: &str, refs: &[pk::EmpreinteFichier]) -> bool {
    if refs.is_empty() || !pk::LANGUES.contains(&langue) {
        return false;
    }
    let d = langue.split('/').fold(jeu.to_path_buf(), |p, c| p.join(c));
    if crate::garde::lien_entre(jeu, &d) {
        return false;
    }
    let chemin = |r: &pk::EmpreinteFichier| d.join(&r.fichier);
    let tailles_ok = refs.iter().all(|r| {
        let p = chemin(r);
        pk::fichier_ordinaire(&p) && std::fs::metadata(&p).is_ok_and(|m| m.len() == r.taille)
    });
    tailles_ok && refs.iter().all(|r| crate::sauvegarde::empreinte(&chemin(r)).is_ok_and(|s| s == r.sha256))
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;
    use serde_json::json;

    const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const PC: &str = "0f3a9c2e7b1d4e5f8a6b0c9d2e1f3a4b";

    fn envoi() -> EnvoiOriginaux {
        EnvoiOriginaux {
            domaine: "kingdomhearts2finalmix".into(),
            boutique: "steam".into(),
            buildid: Some(19_876_543),
            version_exe: "1.0.0.10".into(),
            langue: "en".into(),
            apres_verification: true,
            fichiers: vec![
                FichierOriginal { nom: "kh2_first.pkg".into(), taille_octets: 123, sha256: SHA_A.into() },
                FichierOriginal { nom: "kh2_first.hed".into(), taille_octets: 45, sha256: SHA_B.into() },
            ],
            essais_illisibles: 0,
        }
    }

    #[test]
    fn les_noms_et_formes_du_contrat() {
        assert_eq!(sous_jeu_du_nom("kh2_first.pkg"), Some("kh2"));
        assert_eq!(sous_jeu_du_nom("KH1_first.hed"), Some("kh1"));
        assert_eq!(sous_jeu_du_nom("bbs_first.pkg"), Some("bbs"));
        assert_eq!(sous_jeu_du_nom("Recom.pkg"), Some("recom"));
        assert_eq!(sous_jeu_du_nom("Recom2.pkg"), None);
        assert_eq!(sous_jeu_du_nom("kh2_first.exe"), None);
        assert_eq!(sous_jeu_du_nom("../kh2_first.pkg"), None);
        assert!(version_sure("1.0.0.10"));
        assert!(!version_sure("1.0.0"));
        assert!(!version_sure("1.0.0.10 "));
        assert!(!version_sure("1,0,0,10"));
        assert!(!version_sure("1.0.0.1234567890"));
        assert!(pc_sur(PC));
        assert!(!pc_sur(&PC.to_uppercase()));
        assert!(!pc_sur(&PC[..31]));
    }

    #[test]
    fn un_envoi_hors_des_regles_n_est_jamais_sain() {
        assert!(envoi_sain(&envoi()));
        let mut e = envoi();
        e.fichiers[0].nom = "kh1_first.pkg".into();
        assert!(!envoi_sain(&e), "un nom d'un autre sous-jeu");
        let mut e = envoi();
        e.fichiers[1].nom = "KH2_FIRST.PKG".into();
        assert!(!envoi_sain(&e), "un doublon à la casse près");
        let mut e = envoi();
        e.fichiers.clear();
        assert!(!envoi_sain(&e));
        let mut e = envoi();
        e.fichiers = (0..65).map(|i| FichierOriginal { nom: format!("kh2_f{i}.pkg"), taille_octets: 1, sha256: SHA_A.into() }).collect();
        assert!(!envoi_sain(&e), "65 fichiers");
        let mut e = envoi();
        e.boutique = "gog".into();
        assert!(!envoi_sain(&e));
        let mut e = envoi();
        e.langue = "Image/en".into();
        assert!(!envoi_sain(&e), "jamais un chemin");
        let mut e = envoi();
        e.buildid = None;
        assert!(!envoi_sain(&e), "Steam sans buildid");
        let mut e = envoi();
        e.essais_illisibles = ESSAIS_ILLISIBLES_MAX;
        assert!(!envoi_sain(&e));
    }

    #[test]
    fn l_identifiant_du_pc_est_tire_une_fois_et_un_fichier_abime_est_refait() {
        let d = tempfile::tempdir().unwrap();
        let a = identifiant_pc(d.path()).unwrap();
        assert!(pc_sur(&a));
        assert_eq!(identifiant_pc(d.path()).as_deref(), Some(a.as_str()));
        // Avec un saut de ligne : relu tel quel.
        std::fs::write(d.path().join(FICHIER_PC), format!("{a}\n")).unwrap();
        assert_eq!(identifiant_pc(d.path()).as_deref(), Some(a.as_str()));
        // Vide ou abîmé (écriture ratée) : retiré puis réécrit, un NOUVEL identifiant valable.
        for abime in ["", "0f3a9c2e7b1d", "MACHINE-DE-SEB", &format!("{a}x")] {
            std::fs::write(d.path().join(FICHIER_PC), abime).unwrap();
            let n = identifiant_pc(d.path()).unwrap();
            assert!(pc_sur(&n), "{abime:?}");
            assert_eq!(std::fs::read_to_string(d.path().join(FICHIER_PC)).unwrap(), n);
        }
        // Aucun provisoire ne reste.
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
        // Un dossier à sa place : rien (jamais effacé).
        let d2 = tempfile::tempdir().unwrap();
        std::fs::create_dir(d2.path().join(FICHIER_PC)).unwrap();
        assert_eq!(identifiant_pc(d2.path()), None);
        assert!(d2.path().join(FICHIER_PC).is_dir());
    }

    /// Un disque sans lien dur (exFAT, FAT32, dossier redirigé) : l'identifiant s'écrit quand même, directement, sans
    /// provisoire qui reste ; et un identifiant déjà là n'est JAMAIS écrasé (ni par le lien, ni par le repli).
    #[test]
    fn sans_lien_dur_l_identifiant_s_ecrit_directement_sans_jamais_ecraser() {
        let sans_lien = |_: &Path, _: &Path| -> std::io::Result<()> { Err(std::io::Error::from(std::io::ErrorKind::Unsupported)) };
        let d = tempfile::tempdir().unwrap();
        let a = identifiant_pc_avec(d.path(), &sans_lien).unwrap();
        assert!(pc_sur(&a));
        assert_eq!(std::fs::read_to_string(d.path().join(FICHIER_PC)).unwrap(), a);
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1, "aucun provisoire");
        // Code Windows ERROR_NOT_SUPPORTED (50) : même repli.
        let d3 = tempfile::tempdir().unwrap();
        let code_50 = |_: &Path, _: &Path| -> std::io::Result<()> { Err(std::io::Error::from_raw_os_error(50)) };
        assert!(identifiant_pc_avec(d3.path(), &code_50).is_some());
        // Un autre Frogtend a écrit le sien pendant qu'on tirait : le lieur le dépose AVANT le repli — le sien vaut,
        // jamais écrasé.
        let d2 = tempfile::tempdir().unwrap();
        let autre = "0123456789abcdef0123456789abcdef";
        let f2 = d2.path().join(FICHIER_PC);
        let gagne = |_: &Path, _: &Path| -> std::io::Result<()> {
            std::fs::write(&f2, autre)?;
            Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
        };
        assert_eq!(identifiant_pc_avec(d2.path(), &gagne).as_deref(), Some(autre));
        assert_eq!(std::fs::read_to_string(&f2).unwrap(), autre);
        // Une autre erreur du lien (le fichier est là) : relu, jamais écrasé.
        let d4 = tempfile::tempdir().unwrap();
        let f4 = d4.path().join(FICHIER_PC);
        let deja = |_: &Path, _: &Path| -> std::io::Result<()> {
            std::fs::write(&f4, autre)?;
            Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
        };
        assert_eq!(identifiant_pc_avec(d4.path(), &deja).as_deref(), Some(autre));
        // Un identifiant valable déjà là : rendu, le lieur n'est même pas appelé.
        let jamais = |_: &Path, _: &Path| -> std::io::Result<()> { panic!("rien ne s'écrit") };
        assert_eq!(identifiant_pc_avec(d2.path(), &jamais).as_deref(), Some(autre));
    }

    /// Deux appels en même temps sur un fichier abîmé : un SEUL identifiant en sort (la lecture et la réparation sont
    /// sérialisées), le second relit celui du premier.
    #[test]
    fn deux_reparations_en_meme_temps_donnent_le_meme_identifiant() {
        for _ in 0..20 {
            let d = tempfile::tempdir().unwrap();
            std::fs::write(d.path().join(FICHIER_PC), "abime").unwrap();
            let p = d.path().to_path_buf();
            let fils: Vec<_> = (0..4).map(|_| { let p = p.clone(); std::thread::spawn(move || identifiant_pc(&p)) }).collect();
            let r: Vec<_> = fils.into_iter().map(|f| f.join().unwrap().unwrap()).collect();
            assert!(r.iter().all(|x| x == &r[0]), "{r:?}");
            assert_eq!(std::fs::read_to_string(d.path().join(FICHIER_PC)).unwrap(), r[0]);
        }
    }

    #[tokio::test]
    async fn l_envoi_part_avec_le_corps_du_contrat_et_lit_la_reponse() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(PUT).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux").json_body(json!({
                "pc": PC, "boutique": "steam", "buildid": 19_876_543, "version_exe": "1.0.0.10", "langue": "en", "apres_verification": true,
                "fichiers": [{"nom": "kh2_first.pkg", "taille_octets": 123, "sha256": SHA_A}, {"nom": "kh2_first.hed", "taille_octets": 45, "sha256": SHA_B}]
            }));
            t.status(200).json_body(json!({"ok": true, "recus": 2, "sous_jeu": "kh2", "reference": "nouvelle"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        assert_eq!(envoyer(&c, PC, &envoi()).await.unwrap(), IssueEnvoi::Recu("nouvelle".into()));
        m.assert();
    }

    #[tokio::test]
    async fn un_400_ou_un_404_rejettent_l_envoi_pour_de_bon_une_panne_le_garde() {
        let s = MockServer::start();
        let _400 = s.mock(|w, t| {
            w.method(PUT).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux");
            t.status(400).json_body(json!({"ok": false, "code": "nom_inconnu"}));
        });
        let _404 = s.mock(|w, t| {
            w.method(PUT).path("/api/jeux/v1/nexus/kingdomheartsfinalmix/originaux");
            t.status(404).json_body(json!({"ok": false, "code": "savoir_inconnu"}));
        });
        let _500 = s.mock(|w, t| {
            w.method(PUT).path("/api/jeux/v1/nexus/kingdomheartsbirthbysleepfinalmix/originaux");
            t.status(500);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        assert_eq!(envoyer(&c, PC, &envoi()).await.unwrap(), IssueEnvoi::Rejete(400));
        let mut e = envoi();
        e.domaine = "kingdomheartsfinalmix".into();
        e.fichiers.iter_mut().for_each(|f| f.nom = f.nom.replace("kh2_", "kh1_"));
        assert_eq!(envoyer(&c, PC, &e).await.unwrap(), IssueEnvoi::Rejete(404));
        let mut e = envoi();
        e.domaine = "kingdomheartsbirthbysleepfinalmix".into();
        e.fichiers.iter_mut().for_each(|f| f.nom = f.nom.replace("kh2_", "bbs_"));
        assert!(envoyer(&c, PC, &e).await.is_err());
    }

    /// 401 et 403 : « interdit » (la note est gardée, plus rien pour la session) ; un 2xx illisible : compté.
    #[tokio::test]
    async fn un_401_un_403_et_une_reponse_illisible_ont_leur_issue() {
        let s = MockServer::start();
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        for (st, attendu) in [(401u16, IssueEnvoi::Interdit(401)), (403, IssueEnvoi::Interdit(403))] {
            let mut m = s.mock(|w, t| {
                w.method(PUT).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux");
                t.status(st);
            });
            assert_eq!(envoyer(&c, PC, &envoi()).await.unwrap(), attendu);
            m.delete();
        }
        let _m = s.mock(|w, t| {
            w.method(PUT).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux");
            t.status(200).body("pas du json");
        });
        assert_eq!(envoyer(&c, PC, &envoi()).await.unwrap(), IssueEnvoi::Illisible);
    }

    /// Une réponse illisible est comptée dans la note ; au 3ᵉ, la note est retirée (abandon définitif). Une note
    /// devenue différente entre-temps n'est ni comptée ni retirée.
    #[test]
    fn trois_reponses_illisibles_et_l_envoi_est_abandonne() {
        let d = tempfile::tempdir().unwrap();
        let e = envoi();
        noter_envoi(d.path(), &e).unwrap();
        envoi_illisible(d.path(), &e);
        let e1 = envoi_en_attente(d.path(), "kingdomhearts2finalmix").unwrap();
        assert_eq!(e1.essais_illisibles, 1);
        // L'ancienne version (0 essai) ne correspond plus : rien.
        envoi_illisible(d.path(), &e);
        assert_eq!(envoi_en_attente(d.path(), "kingdomhearts2finalmix").unwrap().essais_illisibles, 1);
        envoi_illisible(d.path(), &e1);
        let e2 = envoi_en_attente(d.path(), "kingdomhearts2finalmix").unwrap();
        assert_eq!(e2.essais_illisibles, 2);
        envoi_illisible(d.path(), &e2);
        assert_eq!(envoi_en_attente(d.path(), "kingdomhearts2finalmix"), None);
        assert!(!fichier_envoi(d.path(), "kingdomhearts2finalmix").unwrap().exists());
    }

    /// Le retrait compare OCTET POUR OCTET : une note réécrite à l'identique en contenu mais différente en octets
    /// (une autre mise en forme) n'est pas retirée.
    #[test]
    fn le_retrait_compare_la_note_octet_pour_octet() {
        let d = tempfile::tempdir().unwrap();
        let e = envoi();
        let f = fichier_envoi(d.path(), "kingdomhearts2finalmix").unwrap();
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, serde_json::to_vec(&e).unwrap()).unwrap();
        assert_eq!(envoi_en_attente(d.path(), "kingdomhearts2finalmix"), Some(e.clone()));
        envoi_fait(d.path(), &e);
        assert!(f.exists(), "autres octets : gardée");
        noter_envoi(d.path(), &e).unwrap();
        envoi_fait(d.path(), &e);
        assert!(!f.exists());
    }

    #[test]
    fn une_reponse_d_envoi_de_travers_est_refusee() {
        let e = envoi();
        assert_eq!(lire_reponse_envoi(&json!({"ok": true, "recus": 2, "sous_jeu": "kh2", "reference": "aucune"}), &e).unwrap(), "aucune");
        for v in [
            json!({"ok": true, "recus": 1, "sous_jeu": "kh2", "reference": "nouvelle"}),
            json!({"ok": true, "recus": 2, "sous_jeu": "kh1", "reference": "nouvelle"}),
            json!({"ok": true, "recus": 2, "sous_jeu": "kh2", "reference": "peut-etre"}),
            json!({"ok": false, "recus": 2, "sous_jeu": "kh2", "reference": "nouvelle"}),
        ] {
            assert!(lire_reponse_envoi(&v, &e).is_err(), "{v}");
        }
    }

    fn reponse_get(refs: Value) -> Value {
        json!({"ok": true, "jeu": "kingdomhearts2finalmix", "boutique": "steam", "version_exe": "1.0.0.10", "langue": "en", "references": refs})
    }

    #[tokio::test]
    async fn la_lecture_rend_les_references_ou_rien_sur_un_404() {
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux").query_param("boutique", "steam").query_param("version_exe", "1.0.0.10").query_param("langue", "en").query_param("sous_jeu", "kh2").query_param("buildid", "19876543");
            t.status(200).json_body(reponse_get(json!([
                {"sous_jeu": "kh2", "nom": "kh2_first.pkg", "taille_octets": 123, "sha256": SHA_A, "vu_par": 2, "premier_le": "2026-12-30T10:00:00+01:00", "etat": "sure"},
                {"sous_jeu": "kh2", "nom": "kh2_first.hed", "taille_octets": null, "sha256": null, "vu_par": 3, "premier_le": "2026-12-30T10:00:00+01:00", "etat": "desaccord"}
            ])));
        });
        let _404 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/kingdomheartsfinalmix/originaux");
            t.status(404).json_body(json!({"ok": false, "code": "savoir_inconnu"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let r = references(&c, "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").await.unwrap().unwrap();
        assert_eq!(r, vec![Reference { nom: "kh2_first.pkg".into(), sure: Some((123, SHA_A.into())) }, Reference { nom: "kh2_first.hed".into(), sure: None }]);
        m.assert();
        assert_eq!(references(&c, "kingdomheartsfinalmix", "steam", Some(1), "1.0.0.10", "en").await.unwrap(), None);
        // Une valeur hors des règles ne part jamais.
        assert!(references(&c, "kingdomhearts2finalmix", "steam", Some(1), "1.0.0.10&x=1", "en").await.is_err());
        // Steam sans buildid : rien ne part.
        assert!(references(&c, "kingdomhearts2finalmix", "steam", None, "1.0.0.10", "en").await.is_err());
    }

    /// Firehouse 4.160.1 renvoie le `buildid` en écho : un autre que celui demandé, et la réponse entière est refusée.
    #[tokio::test]
    async fn un_echo_du_buildid_different_est_refuse() {
        let s = MockServer::start();
        let ok = json!({"sous_jeu": "kh2", "nom": "kh2_first.pkg", "taille_octets": 123, "sha256": SHA_A, "vu_par": 1, "premier_le": "x", "etat": "sure"});
        let mut bon = reponse_get(json!([ok.clone()]));
        bon["buildid"] = json!(19_876_543u64);
        let mut mauvais = reponse_get(json!([ok]));
        mauvais["buildid"] = json!(19_876_544u64);
        let _b = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux").query_param("buildid", "19876543");
            t.status(200).json_body(bon.clone());
        });
        let _m = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux").query_param("buildid", "1");
            t.status(200).json_body(mauvais.clone());
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        assert_eq!(references(&c, "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").await.unwrap().unwrap().len(), 1);
        assert!(references(&c, "kingdomhearts2finalmix", "steam", Some(1), "1.0.0.10", "en").await.is_err());
        // Sans écho (Firehouse plus ancien) : lu ; un écho qui n'est pas un nombre : refusé.
        assert!(lire_references(&reponse_get(json!([])), "kingdomhearts2finalmix", "steam", Some(1), "1.0.0.10", "en").is_ok());
        let mut texte = reponse_get(json!([]));
        texte["buildid"] = json!("19876543");
        assert!(lire_references(&texte, "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").is_err());
        // Un écho alors qu'on n'en demandait pas : refusé.
        assert!(lire_references(&bon, "kingdomhearts2finalmix", "steam", None, "1.0.0.10", "en").is_err());
    }

    #[test]
    fn une_reponse_de_lecture_de_travers_est_refusee_en_entier() {
        let ok = json!({"sous_jeu": "kh2", "nom": "kh2_first.pkg", "taille_octets": 123, "sha256": SHA_A, "vu_par": 1, "premier_le": "x", "etat": "sure"});
        assert!(lire_references(&reponse_get(json!([ok.clone()])), "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").is_ok());
        let mut majuscules = reponse_get(json!([ok.clone()]));
        majuscules["jeu"] = json!("KingdomHearts2FinalMix");
        assert!(lire_references(&majuscules, "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").is_ok());
        let mut autre_jeu = reponse_get(json!([ok.clone()]));
        autre_jeu["jeu"] = json!("kingdomheartsfinalmix");
        assert!(lire_references(&autre_jeu, "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").is_err());
        let mut autre_cle = reponse_get(json!([ok.clone()]));
        autre_cle["version_exe"] = json!("1.0.0.11");
        let mut desaccord_avec_sha = ok.clone();
        desaccord_avec_sha["etat"] = json!("desaccord");
        let mut sure_sans_sha = ok.clone();
        sure_sans_sha["sha256"] = Value::Null;
        let mut autre_sous_jeu = ok.clone();
        autre_sous_jeu["nom"] = json!("kh1_first.pkg");
        let mut etat_inconnu = ok.clone();
        etat_inconnu["etat"] = json!("probable");
        for (v, quoi) in [
            (autre_cle, "autre version"),
            (reponse_get(json!([ok.clone(), ok.clone()])), "doublon"),
            (reponse_get(json!([desaccord_avec_sha])), "desaccord avec un sha"),
            (reponse_get(json!([sure_sans_sha])), "sure sans sha"),
            (reponse_get(json!([autre_sous_jeu])), "autre sous-jeu"),
            (reponse_get(json!([etat_inconnu])), "état inconnu"),
        ] {
            assert!(lire_references(&v, "kingdomhearts2finalmix", "steam", Some(19_876_543), "1.0.0.10", "en").is_err(), "{quoi}");
        }
    }

    #[test]
    fn il_faut_une_reference_sure_pour_chaque_fichier() {
        let refs = vec![Reference { nom: "kh2_first.pkg".into(), sure: Some((123, SHA_A.into())) }, Reference { nom: "KH2_FIRST.HED".into(), sure: Some((45, SHA_B.into())) }];
        let voulus = vec!["kh2_first.pkg".to_string(), "kh2_first.hed".to_string()];
        let r = references_sures(&refs, &voulus).unwrap();
        assert_eq!(r[1].fichier, "kh2_first.hed");
        assert_eq!(r[1].sha256, SHA_B);
        // Un fichier sans référence, ou en désaccord : rien.
        assert_eq!(references_sures(&refs[..1], &voulus), None);
        let mut d = refs.clone();
        d[1].sure = None;
        assert_eq!(references_sures(&d, &voulus), None);
        assert_eq!(references_sures(&refs, &[]), None);
    }

    #[test]
    fn un_seul_octet_d_ecart_et_les_fichiers_ne_sont_pas_conformes() {
        let d = tempfile::tempdir().unwrap();
        let img = d.path().join("Image").join("en");
        std::fs::create_dir_all(&img).unwrap();
        std::fs::write(img.join("kh2_first.pkg"), b"contenu d'origine").unwrap();
        std::fs::write(img.join("kh2_first.hed"), b"en-tete").unwrap();
        let sha = |p: &str| crate::sauvegarde::empreinte(&img.join(p)).unwrap();
        let refs = vec![
            pk::EmpreinteFichier { fichier: "kh2_first.pkg".into(), taille: 17, sha256: sha("kh2_first.pkg") },
            pk::EmpreinteFichier { fichier: "kh2_first.hed".into(), taille: 7, sha256: sha("kh2_first.hed") },
        ];
        assert!(fichiers_conformes(d.path(), "Image/en", &refs));
        // Même taille, un octet changé.
        std::fs::write(img.join("kh2_first.pkg"), b"contenu d'originE").unwrap();
        assert!(!fichiers_conformes(d.path(), "Image/en", &refs));
        std::fs::write(img.join("kh2_first.pkg"), b"contenu d'origine").unwrap();
        assert!(fichiers_conformes(d.path(), "Image/en", &refs));
        // Un fichier absent, une autre langue : non.
        assert!(!fichiers_conformes(d.path(), "Image/dt", &refs));
        std::fs::remove_file(img.join("kh2_first.hed")).unwrap();
        assert!(!fichiers_conformes(d.path(), "Image/en", &refs));
    }

    #[test]
    fn l_envoi_en_attente_se_garde_et_ne_se_retire_que_s_il_est_le_meme() {
        let d = tempfile::tempdir().unwrap();
        let e = envoi();
        noter_envoi(d.path(), &e).unwrap();
        assert_eq!(envoi_en_attente(d.path(), "kingdomhearts2finalmix"), Some(e.clone()));
        assert_eq!(envoi_en_attente(d.path(), "kingdomheartsfinalmix"), None);
        // Une copie plus récente l'a remplacé : l'ancien envoi réussi ne retire pas le nouveau.
        let mut neuf = e.clone();
        neuf.apres_verification = false;
        noter_envoi(d.path(), &neuf).unwrap();
        envoi_fait(d.path(), &e);
        assert_eq!(envoi_en_attente(d.path(), "kingdomhearts2finalmix"), Some(neuf.clone()));
        envoi_fait(d.path(), &neuf);
        assert_eq!(envoi_en_attente(d.path(), "kingdomhearts2finalmix"), None);
        // Un envoi hors des règles ne se garde pas.
        let mut faux = envoi();
        faux.version_exe = "1.0".into();
        assert!(noter_envoi(d.path(), &faux).is_err());
    }

    /// Firehouse 4.159.0 : le savoir KH n'est servi que pour Steam. Epic : rien n'est noté (jamais un envoi qui
    /// échouerait en boucle) ; reconnue par Firehouse : rien non plus ; le repli : noté avec `apres_verification` faux.
    #[test]
    fn seul_steam_note_un_envoi_et_jamais_une_reconnaissance() {
        let d = tempfile::tempdir().unwrap();
        let mut l = pk::nouvelle_ligne("kingdomhearts2finalmix");
        l.langue = Some("Image/en".into());
        l.steam_buildid = Some("42".into());
        l.originaux = vec![pk::EmpreinteFichier { fichier: "kh2_first.pkg".into(), taille: 123, sha256: SHA_A.into() }];
        let v = || Some("1.0.0.10".to_string());
        let attente = || envoi_en_attente(d.path(), "kingdomhearts2finalmix");
        // La ligne dit ce que valent les originaux : inconnu (ligne d'avant), rien.
        noter_apres_copie(d.path(), &l, Some("steam"));
        assert_eq!(attente(), None);
        noter_apres_copie_avec(d.path(), &l, pk::ParIntegrite::Steam, Some("epic"), &v);
        assert_eq!(attente(), None, "Epic");
        noter_apres_copie_avec(d.path(), &l, pk::ParIntegrite::Steam, None, &v);
        assert_eq!(attente(), None, "sans boutique");
        noter_apres_copie_avec(d.path(), &l, pk::ParIntegrite::Firehouse, Some("steam"), &v);
        assert_eq!(attente(), None, "reconnue par Firehouse");
        noter_apres_copie_avec(d.path(), &l, pk::ParIntegrite::Steam, Some("steam"), &|| None);
        assert_eq!(attente(), None, "version illisible");
        noter_apres_copie_avec(d.path(), &l, pk::ParIntegrite::Personne, Some("steam"), &v);
        assert_eq!(attente().map(|e| e.apres_verification), Some(false), "le repli");
        noter_apres_copie_avec(d.path(), &l, pk::ParIntegrite::Steam, Some("steam"), &v);
        assert_eq!(attente().map(|e| (e.apres_verification, e.boutique)), Some((true, "steam".to_string())), "vue en entier");
    }

    #[test]
    fn la_ligne_donne_l_envoi_seulement_avec_une_version_lisible() {
        let mut l = pk::nouvelle_ligne("kingdomhearts2finalmix");
        l.langue = Some("Image/en".into());
        l.steam_buildid = Some("19876543".into());
        l.originaux = vec![pk::EmpreinteFichier { fichier: "kh2_first.pkg".into(), taille: 123, sha256: SHA_A.into() }];
        let e = envoi_de_la_ligne(&l, "steam", Some("1.0.0.10"), true).unwrap();
        assert_eq!((e.langue.as_str(), e.fichiers.len(), e.apres_verification, e.buildid), ("en", 1, true, Some(19_876_543)));
        // Steam sans buildid lisible : rien.
        let mut sans = l.clone();
        sans.steam_buildid = Some("19876543 ".into());
        assert_eq!(envoi_de_la_ligne(&sans, "steam", Some("1.0.0.10"), true), None);
        assert_eq!(envoi_de_la_ligne(&l, "steam", None, true), None);
        assert_eq!(envoi_de_la_ligne(&l, "steam", Some("1.0.0"), true), None);
        l.langue = None;
        assert_eq!(envoi_de_la_ligne(&l, "steam", Some("1.0.0.10"), true), None);
    }
}
