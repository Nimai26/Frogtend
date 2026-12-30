//! M4a (04/12) : les PACKS de mods d'un jeu PC (contrat 1.64), partie commandes. Les routes sont dans
//! `nexus_packs.rs` ; ici : la liste gardée PAR PROFIL (`<profil>/mods-pc/packs/<domaine>.json`, jamais montrée à un
//! autre profil, jamais écrite par une session remplacée), « Garder ma sélection comme pack », les gestes sur un pack
//! (renommer, partager, copier, supprimer, enregistrer des choix), le PLAN d'un pack complété pour l'accord unique
//! (outils décrits d'après le registre, éléments « déjà là », prérequis hors du pack chiffrés, version du pack), et la
//! POSE d'un pack en UNE occupation du jeu et UN abri des parties (`mods_pc_pack_debut` … `mods_pc_pack_fin`) : chaque
//! élément passe ensuite par les routes existantes (`mods_pc_telecharger`, `mods_pc_poser` avec `pack: true`), les
//! outils posés seuls par `mods_pc_pack_outils`.
//!
//! Le journal ne dit que des identifiants et des nombres (jeu, pack, révisions, comptes) : jamais un nom de pack ni un
//! pseudo.

use super::mods_pc::{boutique_nexus, garder_401, lire_savoir, meme_profil, racines_du_jeu, registre_outils, retenir_version, verifier_domaine_pc, FichierVu, OutilVu};
use super::*;
use crate::nexus_packs as np;
use crate::nexus_relais as nr;
use serde_json::json;

// ---------------------------------------------------------------------------------------------------------------
// La liste gardée par profil.
// ---------------------------------------------------------------------------------------------------------------

fn dossier_packs(dossier_profil: &std::path::Path) -> std::path::PathBuf {
    dossier_profil.join("mods-pc").join("packs")
}

/// MS3c : la liste gardée est propre à la BOUTIQUE de la copie (`<domaine>@<boutique>.json` : le pack conseillé y est
/// adapté) ; sans boutique, `<domaine>.json` comme avant. Une boutique hors de la liste fermée : celle sans boutique.
fn fichier_packs(dossier_profil: &std::path::Path, domaine: &str, boutique: Option<&str>) -> std::path::PathBuf {
    let nom = match np::boutique_sure(boutique) {
        Some(b) => format!("{domaine}@{b}.json"),
        None => format!("{domaine}.json"),
    };
    dossier_packs(dossier_profil).join(nom)
}

/// Toutes les listes gardées de ce profil pour ce jeu (sans boutique, et une par boutique déjà lue).
fn fichiers_packs_du_jeu(dossier_profil: &std::path::Path, domaine: &str) -> Vec<std::path::PathBuf> {
    let mut l = vec![fichier_packs(dossier_profil, domaine, None)];
    let prefixe = format!("{domaine}@");
    for e in std::fs::read_dir(dossier_packs(dossier_profil)).into_iter().flatten().flatten() {
        let nom = e.file_name().to_string_lossy().to_string();
        let Some(b) = nom.strip_prefix(&prefixe).and_then(|r| r.strip_suffix(".json")) else { continue };
        if nr::boutique_du_contrat(b) {
            l.push(e.path());
        }
    }
    l
}

/// ZR1-f2 (contrat 1.75) : la liste gardée et son ETag. Le fichier est `{etag, packs}` ; l'ancienne forme (la liste
/// nue, avant ZR1-f2) se relit toujours, sans ETag. Un ETag qui n'est pas valable ([`nr::etag_valable`]) est ignoré.
/// `ecartes` : le nombre d'entrées illisibles écartées à la réception (redit au journal quand un 304 la confirme).
/// L'ETag n'est jamais journalisé (le `Debug` le masque).
#[derive(Clone, PartialEq, Default)]
pub struct ListePacksGardee {
    pub etag: Option<String>,
    pub packs: Vec<np::PackResume>,
    pub ecartes: usize,
}

impl std::fmt::Debug for ListePacksGardee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListePacksGardee").field("etag", &self.etag.as_ref().map(|_| "<masqué>")).field("packs", &self.packs).field("ecartes", &self.ecartes).finish()
    }
}

#[derive(Serialize, Deserialize)]
struct FichierPacks {
    #[serde(default)]
    etag: Option<String>,
    packs: Vec<np::PackResume>,
    #[serde(default)]
    ecartes: usize,
    /// 0.293.0 : la version de Frogtend qui a lu cette liste ([`nr::LU_PAR`]) ; une autre (ou absente) : l'ETag n'est pas
    /// renvoyé, la liste est relue en entier (un champ appris depuis n'est jamais masqué par un 304).
    #[serde(default)]
    lu_par: Option<String>,
}

fn lire_liste_gardee_etag(f: &std::path::Path) -> Option<ListePacksGardee> {
    if std::fs::metadata(f).map(|m| m.len()).unwrap_or(u64::MAX) > 4 * 1024 * 1024 {
        return None;
    }
    let o = std::fs::read(f).ok()?;
    if let Ok(packs) = serde_json::from_slice::<Vec<np::PackResume>>(&o) {
        return Some(ListePacksGardee { etag: None, packs, ecartes: 0 });
    }
    let l: FichierPacks = serde_json::from_slice(&o).ok()?;
    Some(ListePacksGardee { etag: nr::etag_de_ce_programme(l.etag, l.lu_par.as_deref()), packs: l.packs, ecartes: l.ecartes })
}

fn lire_liste_gardee(f: &std::path::Path) -> Option<Vec<np::PackResume>> {
    lire_liste_gardee_etag(f).map(|l| l.packs)
}

/// Écrit `{etag, packs, ecartes}` par [`crate::noyau::Session::garder_fichier`] : sous le verrou de la session, refusé à
/// une session remplacée (jamais la liste reçue avec un jeton laissée pour un autre), écrit à côté sous un nom unique
/// puis renommé. Un ETag pas valable n'est jamais écrit. Un échec (disque plein, session remplacée) n'écrit rien.
fn ecrire_liste_gardee(s: &crate::noyau::Session, f: &std::path::Path, l: &ListePacksGardee) {
    let etag = l.etag.as_deref().filter(|e| nr::etag_valable(e)).map(String::from);
    if let Ok(o) = serde_json::to_vec(&FichierPacks { etag, packs: l.packs.clone(), ecartes: l.ecartes, lu_par: Some(nr::LU_PAR.into()) }) {
        let _ = s.garder_fichier(f, &o);
    }
}

/// Les packs gardés pour ce profil, ce jeu de Nexus et cette boutique (absents ou illisibles : `None`).
pub fn packs_gardes(dossier_profil: &std::path::Path, domaine: &str, boutique: Option<&str>) -> Option<Vec<np::PackResume>> {
    lire_liste_gardee(&fichier_packs(dossier_profil, domaine, boutique))
}

/// Garde la liste reçue pour ce profil et cette boutique, sans ETag (jamais pour une session remplacée).
pub fn garder_packs(s: &crate::noyau::Session, domaine: &str, boutique: Option<&str>, l: &[np::PackResume]) {
    garder_packs_etag(s, domaine, boutique, &ListePacksGardee { etag: None, packs: l.to_vec(), ecartes: 0 });
}

/// ZR1-f2 : comme [`garder_packs`], avec l'ETag de la réponse (`None` : aucun, l'ancien est effacé) et le nombre
/// d'entrées écartées.
pub fn garder_packs_etag(s: &crate::noyau::Session, domaine: &str, boutique: Option<&str>, l: &ListePacksGardee) {
    ecrire_liste_gardee(s, &fichier_packs(&s.dossier, domaine, boutique), l);
}

/// ZR1-f2 : la liste gardée pour ce profil, ce jeu et cette boutique, avec son ETag (absente ou illisible : `None`).
pub fn packs_gardes_etag(dossier_profil: &std::path::Path, domaine: &str, boutique: Option<&str>) -> Option<ListePacksGardee> {
    lire_liste_gardee_etag(&fichier_packs(dossier_profil, domaine, boutique))
}

/// Remplace (ou ajoute, ou retire avec `None`) un pack dans les listes gardées de ce profil pour ce jeu — celle sans
/// boutique et celle de chaque boutique (un pack personnel est le même partout). ZR1-f2 : la liste réécrite PERD son
/// ETag (elle n'est plus celle que Firehouse a servie : un 304 ne doit jamais la confirmer).
/// Écrit par la session (jamais pour une session remplacée, voir [`ecrire_liste_gardee`]).
pub fn majer_pack_garde(s: &crate::noyau::Session, domaine: &str, id: &str, p: Option<&np::PackResume>) {
    for f in fichiers_packs_du_jeu(&s.dossier, domaine) {
        let mut l = lire_liste_gardee(&f).unwrap_or_default();
        let place = l.iter().position(|x| x.id == id);
        match (place, p) {
            (Some(i), Some(p)) => l[i] = p.clone(),
            (None, Some(p)) => l.push(p.clone()),
            (Some(i), None) => {
                l.remove(i);
            }
            (None, None) => continue,
        }
        ecrire_liste_gardee(s, &f, &ListePacksGardee { etag: None, packs: l, ecartes: 0 });
    }
}

/// Un pack devenu invisible ou supprimé (404) : retiré de la liste gardée de ce profil (jamais pour une session
/// remplacée). Rend l'erreur telle quelle.
pub fn oublier_si_introuvable<T>(s: &crate::noyau::Session, domaine: &str, id: &str, r: Resultat<T>) -> Resultat<T> {
    if matches!(r, Err(Erreur::Introuvable(_))) && !s.est_perimee() {
        majer_pack_garde(s, domaine, id, None);
    }
    r
}

/// Le compte Firehouse du profil ouvert (`username#grade`), s'il est connu.
fn compte_du_profil(noyau: &Noyau, s: &crate::noyau::Session) -> Option<String> {
    noyau.profils.trouver(&s.profil.id).ok().and_then(|p| p.compte)
}

/// Un pack tel que l'écran le lit : `a_moi` (renommer, partager, supprimer proposés).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PackVu {
    #[serde(flatten)]
    pub pack: np::PackResume,
    pub a_moi: bool,
}

/// La liste des packs d'un jeu ; `hors_ligne` : Firehouse n'a pas répondu, c'est la liste gardée pour ce profil.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PacksVus {
    pub packs: Vec<PackVu>,
    pub hors_ligne: bool,
    /// MS3c : la boutique de la copie envoyée (`?boutique=`) ; `None` : aucune (jeu hors boutique connue).
    pub boutique: Option<String>,
    /// MS3c : le pack conseillé est `en_preparation` pour cette copie : relire la liste dans ce nombre de secondes
    /// (Retry-After borné). `None` : rien à relire (prêt, indisponible, hors ligne, ou attente plafonnée).
    pub relire_dans_s: Option<u64>,
    /// MS3c : la préparation dure depuis plus de `PREPARATION_PLAFOND_S` : on arrête de relire, le pack de base est
    /// montré (« pas encore prêt pour ta copie »).
    pub preparation_trop_longue: bool,
}

/// Un pack complet (ses éléments) et s'il est à moi.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PackCompletVu {
    #[serde(flatten)]
    pub pack: np::Pack,
    pub a_moi: bool,
    /// MS3c : comme pour la liste (seulement `mods_pc_pack` : absent ailleurs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relire_dans_s: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub preparation_trop_longue: bool,
}

impl PackCompletVu {
    pub fn de(pack: np::Pack, a_moi: bool) -> Self {
        PackCompletVu { pack, a_moi, relire_dans_s: None, preparation_trop_longue: false }
    }
}

fn vus(l: Vec<np::PackResume>, compte: Option<&str>) -> Vec<PackVu> {
    l.into_iter().map(|p| PackVu { a_moi: np::a_moi(&p, compte), pack: p }).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// MS3c : la préparation du pack conseillé pour la copie (`adapte.etat = en_preparation`).
// Choix : le cœur ne boucle PAS (l'écran n'est jamais bloqué) ; il rend tout de suite la réponse et `relire_dans_s`,
// et l'interface relance. Le PLAFOND est tenu ici, par profil, jeu et boutique : passé `PREPARATION_PLAFOND_S` depuis
// le premier `en_preparation` vu, plus de `relire_dans_s` (jamais de boucle sans fin) et `preparation_trop_longue`.
// ---------------------------------------------------------------------------------------------------------------

/// Au plus ce temps de relectures d'un pack en préparation (contrat 1.71 : « de quelques secondes à une minute »).
pub const PREPARATION_PLAFOND_S: u64 = 90;
/// Un `Retry-After` absent : relire après ce délai (contrat 1.71 § 2 : `Retry-After: 5` en usage).
pub const PREPARATION_RELIRE_DEFAUT_S: u64 = 5;
/// Plus aucune lecture depuis ce délai : la préparation suivie est oubliée (une nouvelle visite repart de zéro).
pub const PREPARATION_OUBLI_S: u64 = 120;

/// Les préparations suivies : (clé profil|jeu|boutique, premier `en_preparation` vu, dernière lecture).
static PREPARATIONS: std::sync::Mutex<Vec<(String, std::time::Instant, std::time::Instant)>> = std::sync::Mutex::new(Vec::new());

/// La clé d'une préparation suivie (dossier du profil, jeu, boutique).
pub fn cle_preparation(dossier_profil: &std::path::Path, domaine: &str, boutique: Option<&str>) -> String {
    format!("{}|{domaine}|{}", dossier_profil.display(), boutique.unwrap_or(""))
}

/// MS3c : après une lecture EN LIGNE, dans combien de secondes relire (`None` : ne plus relire) et si le plafond est
/// passé. `en_preparation` faux : la préparation suivie est oubliée.
pub fn suivre_preparation(cle: &str, en_preparation: bool, reessayer_apres: Option<u64>, maintenant: std::time::Instant) -> (Option<u64>, bool) {
    let mut l = PREPARATIONS.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|p| maintenant.saturating_duration_since(p.2).as_secs() < PREPARATION_OUBLI_S && (p.0 != cle || en_preparation));
    if !en_preparation {
        return (None, false);
    }
    let debut = match l.iter_mut().find(|p| p.0 == cle) {
        Some(p) => {
            p.2 = maintenant;
            p.1
        }
        None => {
            l.push((cle.to_string(), maintenant, maintenant));
            maintenant
        }
    };
    let ecoule = maintenant.saturating_duration_since(debut).as_secs();
    if ecoule >= PREPARATION_PLAFOND_S {
        return (None, true);
    }
    let pause = reessayer_apres.unwrap_or(PREPARATION_RELIRE_DEFAUT_S).clamp(nr::OBTENIR_ATTENTE_MIN_S, nr::OBTENIR_ATTENTE_MAX_S);
    // Jamais au-delà du plafond : la dernière relecture tombe dessus.
    (Some(pause.min(PREPARATION_PLAFOND_S - ecoule).max(nr::OBTENIR_ATTENTE_MIN_S)), false)
}

/// La liste lue chez Firehouse (avec la boutique de la copie), sinon (réseau coupé, Firehouse qui ne répond pas) celle
/// gardée pour CE profil et CETTE boutique. Rend aussi `relire_dans_s` et `preparation_trop_longue` (jamais hors ligne :
/// une liste gardée `en_preparation` reste telle quelle, jamais prise pour `pret`, et n'est pas relue en boucle).
///
/// ZR1-f2 : la liste reçue est écrite par la session (`garder_fichier` : sous son verrou, jamais pour une session
/// remplacée) ; un 304 accepté rend la liste gardée et son nombre d'entrées écartées à sa réception.
pub async fn packs_du_profil(s: &crate::noyau::Session, relais: &nr::Relais<'_>, domaine: &str, boutique: Option<&str>) -> Resultat<PacksDuProfil> {
    let (dossier_profil, perimee) = (&s.dossier, || s.est_perimee());
    let boutique = np::boutique_sure(boutique);
    let hors_ligne = |l| PacksDuProfil { packs: l, hors_ligne: true, ecartes: 0, relire_dans_s: None, preparation_trop_longue: false };
    // ZR1-f2 (contrat 1.75) : la liste gardée revalidée par son ETag (304 accepté : elle vaut, telle quelle).
    let gardee = packs_gardes_etag(dossier_profil, domaine, boutique);
    let si = gardee.as_ref().and_then(|g| Some((g.etag.as_deref()?, &g.packs[..])));
    match relais.packs_si(domaine, boutique, si).await {
        Ok(r) => {
            let mut lu = r.valeur;
            if r.inchangee {
                lu.ecartes = gardee.as_ref().map(|g| g.ecartes).unwrap_or(0);
            }
            // Une session remplacée en route : rien n'est gardé, rien n'est suivi (l'appelant refuse ensuite). L'écriture
            // elle-même refuse aussi une session remplacée entre-temps (`garder_fichier`, sous verrou).
            if perimee() {
                return Ok(PacksDuProfil { packs: lu.packs, hors_ligne: false, ecartes: lu.ecartes, relire_dans_s: None, preparation_trop_longue: false });
            }
            garder_packs_etag(s, domaine, boutique, &ListePacksGardee { etag: r.etag.clone(), packs: lu.packs.clone(), ecartes: lu.ecartes });
            let (relire_dans_s, preparation_trop_longue) = suivre_preparation(&cle_preparation(dossier_profil, domaine, boutique), lu.en_preparation(), lu.reessayer_apres, std::time::Instant::now());
            Ok(PacksDuProfil { packs: lu.packs, hors_ligne: false, ecartes: lu.ecartes, relire_dans_s, preparation_trop_longue })
        }
        // Seulement un réseau coupé ou un Firehouse qui ne répond pas (5xx) ; une réponse illisible n'est pas masquée, ni
        // un refus que Frogtend ne rejoue pas seul (Nexus coupé, clé refusée : lot CL, `nr::panne_passagere`).
        Err(e) if nr::panne_passagere(&e) && !matches!(&e, Erreur::Serveur(m) if m == np::ILLISIBLE) => match packs_gardes(dossier_profil, domaine, boutique) {
            Some(l) => Ok(hors_ligne(l)),
            None => Err(e),
        },
        // Lot CL (18/12) : un 401 (jeton refusé) ou un 404 (jeu inconnu ou caché à ce jeton) efface la liste gardée :
        // elle ne sera plus jamais montrée.
        Err(e @ (Erreur::JetonRefuse(_) | Erreur::Introuvable(_))) => {
            let _ = std::fs::remove_file(fichier_packs(dossier_profil, domaine, boutique));
            Err(e)
        }
        Err(e) => Err(e),
    }
}

/// Ce que rend [`packs_du_profil`].
#[derive(Debug, Clone, PartialEq)]
pub struct PacksDuProfil {
    pub packs: Vec<np::PackResume>,
    pub hors_ligne: bool,
    pub ecartes: usize,
    pub relire_dans_s: Option<u64>,
    pub preparation_trop_longue: bool,
}

/// 📦 Les packs de ce jeu visibles par ce profil : ⭐ de Firehouse, les miens, ceux de la famille. MS3c : avec la
/// boutique de la copie (le pack conseillé y est adapté ; `relire_dans_s` tant qu'il est en préparation).
#[tauri::command]
pub async fn mods_pc_packs(noyau: State<'_, Noyau>, id: i64, domaine: String, profil: Option<String>) -> Resultat<PacksVus> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let boutique = boutique_nexus(&j);
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let lu = packs_du_profil(&s, &relais, &domaine, boutique.as_deref()).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    if lu.ecartes > 0 {
        noyau.journaliser(&format!("packs de {domaine} : {} entrée(s) illisible(s) écartée(s)", lu.ecartes));
    }
    if lu.preparation_trop_longue {
        noyau.journaliser(&format!("packs de {domaine} : préparation pour la copie plus longue que {PREPARATION_PLAFOND_S} s, pack de base montré"));
    }
    let compte = compte_du_profil(&noyau, &s);
    Ok(PacksVus { packs: vus(lu.packs, compte.as_deref()), hors_ligne: lu.hors_ligne, boutique, relire_dans_s: lu.relire_dans_s, preparation_trop_longue: lu.preparation_trop_longue })
}

/// 📦 CL-b (18/12) : les packs GARDÉS pour ce profil et la boutique de la copie (rien n'est demandé à Firehouse), à
/// montrer tout de suite pendant que `mods_pc_packs` relit la liste. `None` : rien de gardé. Jamais ceux d'un autre
/// profil (`meme_profil`, dossier du profil ouvert). Aucune relecture programmée d'ici (`relire_dans_s: None`) : c'est
/// la vraie lecture qui la décide.
#[tauri::command]
pub async fn mods_pc_packs_gardes(noyau: State<'_, Noyau>, id: i64, domaine: String, profil: Option<String>) -> Resultat<Option<PacksVus>> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let boutique = boutique_nexus(&j);
    Ok(packs_gardes_vus(&noyau, &s, &domaine, boutique))
}

fn packs_gardes_vus(noyau: &Noyau, s: &crate::noyau::Session, domaine: &str, boutique: Option<String>) -> Option<PacksVus> {
    let l = packs_gardes(&s.dossier, domaine, np::boutique_sure(boutique.as_deref()))?;
    if s.est_perimee() {
        return None;
    }
    let compte = compte_du_profil(noyau, s);
    Some(PacksVus { packs: vus(l, compte.as_deref()), hors_ligne: false, boutique, relire_dans_s: None, preparation_trop_longue: false })
}

/// 📦 Un pack complet (ses éléments, dans l'ordre de pose). MS3c : avec la boutique de la copie (le pack conseillé prêt
/// y est adapté, remplaçants compris ; `relire_dans_s` tant qu'il est en préparation).
#[tauri::command]
pub async fn mods_pc_pack(noyau: State<'_, Noyau>, id: i64, domaine: String, pack_id: String, profil: Option<String>) -> Resultat<PackCompletVu> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let boutique = boutique_nexus(&j);
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let (p, ra) = oublier_si_introuvable(&s, &domaine, &pack_id, relais.pack_selon(&domaine, &pack_id, boutique.as_deref()).await)?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    // Seul un pack adapté (le conseillé) est suivi : ouvrir un pack personnel n'oublie jamais une préparation en cours.
    let (relire_dans_s, preparation_trop_longue) = match &p.resume.adapte {
        Some(a) => suivre_preparation(&cle_preparation(&s.dossier, &domaine, np::boutique_sure(boutique.as_deref())), a.en_preparation(), ra, std::time::Instant::now()),
        None => (None, false),
    };
    let a_moi = np::a_moi(&p.resume, compte_du_profil(&noyau, &s).as_deref());
    Ok(PackCompletVu { pack: p, a_moi, relire_dans_s, preparation_trop_longue })
}

/// Ce que rend « Garder ma sélection comme pack » : le pack créé, et le nombre de mods gardés sans leurs choix
/// d'installation (posés avant que Frogtend ne les note : le pack les demandera une fois).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SelectionGardee {
    pub pack: PackCompletVu,
    pub choix_inconnus: usize,
}

/// 💾 Garde comme pack les mods de Nexus posés par Frogtend dans ce jeu (ordre de pose, fichier « le plus récent
/// compatible », choix notés), et les outils posés seuls. `partage` : `prive` ou `famille`.
#[tauri::command]
pub async fn mods_pc_pack_garder_selection(noyau: State<'_, Noyau>, id: i64, domaine: String, nom: String, partage: String, profil: Option<String>) -> Resultat<SelectionGardee> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let garde = garde_mods(&j).ok_or_else(|| Erreur::Refus("Frogtend n'a posé aucun mod dans ce jeu : rien à garder comme pack.".into()))?;
    let g2 = garde.clone();
    let manifestes = tauri::async_runtime::spawn_blocking(move || crate::mods::installes_dans(&g2)).await.map_err(|_| Erreur::Disque("La lecture des mods posés s'est arrêtée brutalement.".into()))?;
    let elements = np::elements_de_la_selection(&manifestes, &domaine)?;
    let choix_inconnus = np::choix_inconnus(&manifestes, &domaine);
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    // La version pour laquelle le pack est composé : celle du programme du jeu, lue sur le disque (inconnue : aucune).
    let (_, savoir) = lire_savoir(&relais, &domaine, racines_du_jeu(&j), boutique_nexus(&j).as_deref()).await?;
    let version = np::VersionPack { affichee: None, exe: savoir.version_exe.clone() };
    let p = relais.pack_creer(&domaine, &nom, &partage, Some(&version), &elements).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    majer_pack_garde(&s, &domaine, &p.resume.id, Some(&p.resume));
    noyau.journaliser(&format!("pack {} de {domaine} créé ({} élément(s), {choix_inconnus} sans choix connus)", p.resume.id, elements.len()));
    let a_moi = np::a_moi(&p.resume, compte_du_profil(&noyau, &s).as_deref());
    Ok(SelectionGardee { pack: PackCompletVu::de(p, a_moi), choix_inconnus })
}

/// Après une modification : la liste gardée suit (le pack à jour, ou celui que Firehouse a rendu avec son 409).
fn suivre_modification(s: &crate::noyau::Session, domaine: &str, m: &np::Modification) {
    if s.est_perimee() {
        return;
    }
    let p = match m {
        np::Modification::Fait { pack } | np::Modification::PackChange { pack, .. } => pack,
    };
    majer_pack_garde(&s, domaine, &p.resume.id, Some(&p.resume));
}

/// ✏ Renomme un pack ou 👪 change son partage (réservé à l'auteur ou à un admin). `revision` : celle lue (If-Match) ;
/// un pack changé entre-temps rend `pack_change` et le pack actuel.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_pack_modifier(
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    pack_id: String,
    revision: String,
    nom: Option<String>,
    partage: Option<String>,
    profil: Option<String>,
) -> Resultat<np::Modification> {
    verifier_domaine_pc(&domaine)?;
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let mut champs = serde_json::Map::new();
    if let Some(n) = nom {
        let n = np::nom_net(&n).ok_or_else(|| Erreur::Refus(format!("Le nom d'un pack fait de 1 à {} caractères.", np::NOM_MAX)))?;
        champs.insert("nom".into(), n.into());
    }
    if let Some(p) = partage {
        if !np::partage_valable(&p) {
            return Err(Erreur::Refus("Partage inconnu.".into()));
        }
        champs.insert("partage".into(), p.into());
    }
    if champs.is_empty() {
        return Err(Erreur::Refus("Rien à changer.".into()));
    }
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let m = oublier_si_introuvable(&s, &domaine, &pack_id, relais.pack_modifier(&domaine, &pack_id, &revision, &Value::Object(champs)).await)?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    suivre_modification(&s, &domaine, &m);
    noyau.journaliser(&format!("pack {pack_id} de {domaine} : {}", if matches!(m, np::Modification::Fait { .. }) { "modifié" } else { "changé entre-temps (409)" }));
    Ok(m)
}

/// Les choix d'un élément, nets (ids sûrs, sans doublon) ; aucun : refusé.
pub fn choix_nets_pack(choix: &[String]) -> Resultat<Vec<String>> {
    let mut r: Vec<String> = Vec::new();
    for c in choix.iter().map(|c| c.trim()) {
        if !nr::id_choix_sur(c) {
            return Err(Erreur::Refus("Un de ces choix n'est pas valable.".into()));
        }
        if !r.iter().any(|x| x == c) {
            r.push(c.to_string());
        }
    }
    if r.is_empty() {
        return Err(Erreur::Refus("Aucun choix à garder.".into()));
    }
    Ok(r)
}

/// Les éléments d'un pack avec les choix d'UN élément (`index`, un mod `mod_id`) remplacés ; tous les autres renvoyés
/// TELS QUELS (un élément d'une sorte inconnue n'est jamais perdu).
pub fn elements_avec_choix(bruts: &[Value], index: usize, mod_id: u64, choix: &[String]) -> Resultat<Vec<Value>> {
    let e = bruts.get(index).ok_or_else(|| Erreur::Conflit(np::PACK_CHANGE.into()))?;
    if e["sorte"].as_str() != Some("mod") || e["mod_id"].as_u64() != Some(mod_id) {
        return Err(Erreur::Conflit(np::PACK_CHANGE.into()));
    }
    let mut l = bruts.to_vec();
    l[index]["choix"] = Value::String(choix.join(","));
    Ok(l)
}

/// 🧩 Enregistre dans le pack les choix d'installation faits une fois pour un élément (`index`, `mod_id`). Le pack est
/// relu : une autre révision que `revision` rend `pack_change` (rien n'est écrit). Réservé à l'auteur ou à un admin (un
/// pack d'un autre : 403, dit).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_pack_noter_choix(
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    pack_id: String,
    revision: String,
    index: usize,
    mod_id: u64,
    choix: Vec<String>,
    profil: Option<String>,
) -> Resultat<np::Modification> {
    verifier_domaine_pc(&domaine)?;
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let choix = choix_nets_pack(&choix)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let p = oublier_si_introuvable(&s, &domaine, &pack_id, relais.pack(&domaine, &pack_id).await)?;
    let m = if p.resume.revision != revision {
        np::Modification::PackChange { detail: np::PACK_CHANGE.into(), pack: p }
    } else {
        let elements = elements_avec_choix(&p.bruts, index, mod_id, &choix)?;
        oublier_si_introuvable(&s, &domaine, &pack_id, relais.pack_modifier(&domaine, &pack_id, &revision, &json!({ "elements": elements })).await)?
    };
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    suivre_modification(&s, &domaine, &m);
    noyau.journaliser(&format!(
        "pack {pack_id} de {domaine} : choix de l'élément {index} {}",
        if matches!(m, np::Modification::Fait { .. }) { "enregistrés" } else { "pas enregistrés (pack changé)" }
    ));
    Ok(m)
}

/// MS3c : la copie d'un pack pour la boutique de la copie du jeu ; avec un `preset`, le pack est d'abord relu (avec la
/// boutique) et le preset doit être l'une de SES propositions (sinon refusé sur place : la copie ne part pas).
pub async fn copier_pour_la_copie(relais: &nr::Relais<'_>, domaine: &str, pack_id: &str, boutique: Option<&str>, preset: Option<u64>) -> Resultat<np::Pack> {
    let boutique = np::boutique_sure(boutique);
    if let Some(n) = preset {
        if boutique.is_none() {
            return Err(Erreur::Refus(np::PRESET_SANS_BOUTIQUE.into()));
        }
        let (p, _) = relais.pack_selon(domaine, pack_id, boutique).await?;
        np::preset_propose(&p.resume, n)?;
    }
    relais.pack_copier(domaine, pack_id, boutique, preset).await
}

/// 📋 Copie un pack dans mes packs (privé, « <nom> (copie) »). MS3c (contrat 1.71 § 3) : avec la boutique de la copie
/// du jeu, le pack conseillé est copié DÉJÀ ADAPTÉ ; `preset` (l'un des `presets_au_choix` lus) y est ajouté.
#[tauri::command]
pub async fn mods_pc_pack_copier(noyau: State<'_, Noyau>, id: i64, domaine: String, pack_id: String, preset: Option<u64>, profil: Option<String>) -> Resultat<PackCompletVu> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let boutique = boutique_nexus(&j);
    let p = oublier_si_introuvable(&s, &domaine, &pack_id, copier_pour_la_copie(&relais, &domaine, &pack_id, boutique.as_deref(), preset).await)?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    majer_pack_garde(&s, &domaine, &p.resume.id, Some(&p.resume));
    noyau.journaliser(&format!("pack {pack_id} de {domaine} copié en pack {}{}", p.resume.id, if preset.is_some() { " (avec un preset)" } else { "" }));
    let a_moi = np::a_moi(&p.resume, compte_du_profil(&noyau, &s).as_deref());
    Ok(PackCompletVu::de(p, a_moi))
}

/// 🗑 Supprime un de mes packs (après l'accord de la personne ; un pack de Firehouse : refusé par Firehouse).
#[tauri::command]
pub async fn mods_pc_pack_supprimer(noyau: State<'_, Noyau>, id: i64, domaine: String, pack_id: String, profil: Option<String>) -> Resultat<()> {
    verifier_domaine_pc(&domaine)?;
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let r = relais.pack_supprimer(&domaine, &pack_id).await;
    // Supprimé, ou déjà introuvable : il ne reste pas dans la liste gardée de ce profil.
    if (r.is_ok() || matches!(r, Err(Erreur::Introuvable(_)))) && !s.est_perimee() {
        majer_pack_garde(&s, &domaine, &pack_id, None);
    }
    noyau.journaliser(&format!("pack {pack_id} de {domaine} : {}", if r.is_ok() { "supprimé" } else { "pas supprimé" }));
    r
}

// ---------------------------------------------------------------------------------------------------------------
// Le plan d'un pack, complété pour l'accord unique.
// ---------------------------------------------------------------------------------------------------------------

/// Un élément du plan, tel que l'écran le lit.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ElementPlanVu {
    #[serde(flatten)]
    pub e: np::ElementPlan,
    /// Déjà posé par Frogtend dans ce jeu (un mod : ce `mod_id` ; un outil : à cette révision) : pas reposé.
    pub deja_pose: bool,
    /// Les choix enregistrés dans le pack pour cet élément.
    pub choix: Option<Vec<String>>,
    /// Le fichier épinglé par l'auteur (`None` : « le plus récent compatible »).
    pub file_id_epingle: Option<u64>,
}

/// Un prérequis d'un élément qui n'est ni dans le pack, ni déjà posé : ajouté d'office (dit dans l'accord unique) —
/// sauf s'il est FACULTATIF pour tous les éléments qui le demandent (MS3c, réponse Q2) : une case DÉCOCHÉE d'abord,
/// posée seulement si la personne la coche (comme `PrerequisPlan.facultatif` d'un mod seul).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PrerequisAjoute {
    pub mod_id: u64,
    pub nom: String,
    /// Les index des éléments qui le demandent.
    pub pour: Vec<usize>,
    /// Son fichier principal (`None` : pas de fichier à installer d'un clic, ou inconnu).
    pub fichier: Option<FichierVu>,
    /// MS3c : facultatif pour TOUS les éléments qui le demandent (un seul qui l'exige : requis, ajouté d'office).
    pub facultatif: bool,
}

/// MS3c : un prérequis demandé par l'élément `index` (facultatif pour lui ou non) entre dans la liste des ajoutés : il
/// devient requis dès qu'UN élément l'exige.
pub fn noter_prerequis_ajoute(l: &mut [PrerequisAjoute], mod_id: u64, index: usize, facultatif: bool) -> bool {
    match l.iter_mut().find(|a| a.mod_id == mod_id) {
        Some(a) => {
            if !a.pour.contains(&index) {
                a.pour.push(index);
            }
            a.facultatif &= facultatif;
            true
        }
        None => false,
    }
}

/// Le plan d'un pack pour l'écran.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PlanPackVu {
    pub pack: PackCompletVu,
    pub pack_revision: String,
    /// MS3c (réponse Q6) : la révision du pack SANS le preset (celle du pack lu) ; `pack_revision` si Firehouse ne la
    /// sert pas.
    pub pack_revision_base: String,
    /// MS3c (contrat 1.71 § 3) : le preset choisi, repris par le plan (vérifié) ; `None` : sans preset.
    pub preset_choisi: Option<u64>,
    /// MS3c : la préparation du pack pour la copie (écho du plan) ; `None` : pas servie.
    pub adapte: Option<np::Adapte>,
    pub elements: Vec<ElementPlanVu>,
    /// Les outils exigés, décrits d'après le registre (état dans ce jeu : à poser, déjà là, nouvelle version).
    pub outils: Vec<OutilVu>,
    /// Des clés d'outil que le registre ne décrit pas : les éléments qui les exigent sont sautés.
    pub outils_inconnus: Vec<String>,
    pub prerequis_ajoutes: Vec<PrerequisAjoute>,
    pub prerequis_dans_le_pack: Vec<np::PrerequisDansLePack>,
    pub taille_totale_octets: Option<u64>,
    pub place_disque_octets: Option<u64>,
    pub duree_min: Option<u64>,
    pub duree_max: Option<u64>,
    /// MS3a (contrat 1.70 § 4) : la durée du pack entier en SECONDES et les octets à transférer (absents : repli).
    pub duree_s: Option<nr::DureeEstimee>,
    pub octets_a_transferer: Option<u64>,
    pub avertissements: Vec<nr::AvertissementFh>,
    pub a_la_main: Vec<String>,
    pub installable: bool,
    /// La version pour laquelle le pack a été composé, et celle de ce PC (« composé pour 2.50, tu as 2.51 »).
    pub version_pack: Option<String>,
    pub version_ici: Option<String>,
    pub version_reconnue: Option<String>,
    pub gestionnaire: String,
    pub a_confirmer: bool,
    pub sauvegardes: Option<String>,
    pub avertissement_pose: Option<String>,
    /// Contrat 1.66 : les notes des chargeurs du savoir (ex. « prendre le build marqué Epic Games Store »), dites sobrement.
    pub chargeurs_hors_frogtend: Vec<String>,
    /// Besoin 97 : le pack complété d'un plan commun (`None` : un plan simple).
    pub avec: Option<AvecVu>,
    /// Besoin 97 : les conflits entre les deux packs, à faire trancher par la personne (vide : aucun).
    pub conflits: Vec<ConflitVu>,
}

/// Besoin 97 : le pack complété d'un plan commun, tel que l'écran le dit.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AvecVu {
    pub pack_id: String,
    pub pack_revision: String,
    pub nom: String,
}

/// Besoin 97 : un conflit entre deux éléments (leurs numéros, leurs mods, leurs noms, la raison).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ConflitVu {
    pub elements: [usize; 2],
    pub mod_ids: [u64; 2],
    pub noms: [String; 2],
    pub raison: String,
}

/// Besoin 97 : les conflits du plan, nommés d'après ses éléments (un nom absent : vide, l'écran dit une tournure sans nom).
pub fn conflits_vus(plan: &np::PlanPack) -> Vec<ConflitVu> {
    let nom = |i: usize| plan.elements.iter().find(|e| e.index == i).map(|e| e.nom.clone()).unwrap_or_default();
    plan.conflits.iter().map(|c| ConflitVu { elements: c.elements, mod_ids: c.mod_ids, noms: [nom(c.elements[0]), nom(c.elements[1])], raison: c.raison.clone() }).collect()
}

/// Saute (`refuse`, avec `motif`) les éléments qui exigent l'outil `cle` (outils du plan prêt, attendus, ou l'outil lui-même).
pub fn sauter_ceux_qui_exigent(elements: &mut [ElementPlanVu], cle: &str, motif: &str) {
    for x in elements.iter_mut().filter(|x| x.e.a_poser() && !x.deja_pose) {
        if x.e.cle.as_deref() == Some(cle) || x.e.outils.iter().any(|c| c == cle) || x.e.outils_attendus.iter().any(|c| c == cle) {
            x.e.etat = "refuse".into();
            x.e.motif = Some(motif.into());
        }
    }
}

/// Les éléments du plan, complétés : « déjà là » (mods posés par Frogtend, outils posés à la même révision), choix et
/// fichier épinglé lus dans le pack.
pub fn elements_vus(plan: &np::PlanPack, pack: &np::Pack, poses: &[u64], outils: &[OutilVu]) -> Vec<ElementPlanVu> {
    elements_vus_avec(plan, pack, None, poses, outils)
}

/// Besoin 97 : comme [`elements_vus`], pour un plan COMMUN (`base` : le pack complété). Les numéros du plan commun ne
/// sont plus ceux d'un des deux packs : l'élément est retrouvé par sa sorte et son mod (ou sa clé d'outil) dans le pack
/// demandé, sinon dans le pack de base — jamais par sa position.
pub fn elements_vus_avec(plan: &np::PlanPack, pack: &np::Pack, base: Option<&np::Pack>, poses: &[u64], outils: &[OutilVu]) -> Vec<ElementPlanVu> {
    plan.elements
        .iter()
        .map(|e| {
            let meme = |x: &&np::ElementPack| x.sorte == e.sorte && x.mod_id == e.mod_id && x.cle == e.cle && (x.mod_id.is_some() || x.cle.is_some());
            let du_pack = match base {
                None => pack.elements.get(e.index).filter(|x| x.sorte == e.sorte && x.mod_id == e.mod_id && x.cle == e.cle),
                Some(b) => pack.elements.iter().find(meme).or_else(|| b.elements.iter().find(meme)),
            };
            let deja_pose = match e.sorte.as_str() {
                "mod" => e.mod_id.is_some_and(|m| poses.contains(&m)),
                "outil" => outils.iter().any(|o| Some(&o.cle) == e.cle.as_ref() && o.etat == "deja_pose"),
                _ => false,
            };
            ElementPlanVu { e: e.clone(), deja_pose, choix: du_pack.and_then(|x| x.choix.clone()), file_id_epingle: du_pack.and_then(|x| x.file_id) }
        })
        .collect()
}

/// MS1 : le nom d'un prérequis ajouté d'office — celui de la fiche de l'élément, sinon celui de Firehouse (route 2 du
/// contrat 1.54, `GET /nexus/{jeu}/mod/{id}?prerequis=1`), sinon une chaîne VIDE (l'interface dit alors une tournure
/// sans nom) : jamais un numéro (« mod 42731 »). Un jeton refusé remonte ; toute autre erreur de la route 2 : vide.
pub async fn nom_du_prerequis(relais: &nr::Relais<'_>, domaine: &str, mod_id: u64, noms_fiche: &[(u64, String)]) -> Resultat<String> {
    if let Some(n) = noms_fiche.iter().find(|(i, _)| *i == mod_id).map(|(_, n)| n.trim().to_string()).filter(|n| !n.is_empty()) {
        return Ok(n);
    }
    let m = garder_401(relais.mod_nexus(domaine, mod_id).await)?.flatten();
    Ok(super::mods_pc::nom_du_mod(m.as_ref()).unwrap_or_default())
}

/// Le pack et son plan, de la MÊME révision : un plan calculé pour une autre révision que le pack lu est relu une fois
/// (pack et plan) ; s'ils diffèrent encore, le pack change en ce moment : `Conflit(PACK_CHANGE)`. MS3c : le pack est lu
/// avec la boutique de la copie (`version.boutique`) ; un `preset` qui n'est pas l'une de SES propositions est refusé
/// sur place (aucun plan demandé) ; la révision comparée est `pack_revision_base` (réponse Q6 : `pack_revision` change
/// avec le preset), sinon `pack_revision`.
pub async fn pack_et_plan(relais: &nr::Relais<'_>, domaine: &str, pack_id: &str, version: &nr::VersionJeu, preset: Option<u64>, arret: &(dyn Fn() -> bool + Send + Sync)) -> Resultat<(np::Pack, np::PlanPack)> {
    pack_et_plan_avec(relais, domaine, pack_id, version, preset, None, &[], arret).await.map(|(p, _, pl)| (p, pl))
}

/// Besoin 97 (contrat 1.64 § 9) : comme [`pack_et_plan`], avec le pack COMPLÉTÉ (`avec`) : il doit être le `complete` du
/// pack lu (sinon refusé, aucun plan demandé) ; il est lu lui aussi, et le plan commun doit valoir pour les DEUX révisions
/// lues (relu une fois, sinon `Conflit(PACK_CHANGE)`). `garder` : les mods gardés après un conflit.
#[allow(clippy::too_many_arguments)]
pub async fn pack_et_plan_avec(
    relais: &nr::Relais<'_>,
    domaine: &str,
    pack_id: &str,
    version: &nr::VersionJeu,
    preset: Option<u64>,
    avec: Option<&str>,
    garder: &[u64],
    arret: &(dyn Fn() -> bool + Send + Sync),
) -> Resultat<(np::Pack, Option<np::Pack>, np::PlanPack)> {
    let boutique = np::boutique_sure(version.boutique.as_deref());
    for _ in 0..2 {
        let (pack, _) = relais.pack_selon(domaine, pack_id, boutique).await?;
        if let Some(n) = preset {
            np::preset_propose(&pack.resume, n)?;
        }
        let base = match avec {
            None => None,
            Some(a) => {
                if pack.resume.complete.as_deref() != Some(a) {
                    return Err(Erreur::Refus(np::AVEC_PAS_COMPLETE.into()));
                }
                Some(relais.pack_selon(domaine, a, boutique).await?.0)
            }
        };
        let plan = relais.pack_plan_avec(domaine, pack_id, version, preset, avec, garder, arret).await?;
        let base_a_jour = match (&base, &plan.avec) {
            (None, None) => true,
            (Some(b), Some(x)) => x.pack_revision == b.resume.revision,
            _ => false,
        };
        if plan.revision_du_pack() == pack.resume.revision && base_a_jour {
            return Ok((pack, base, plan));
        }
    }
    Err(Erreur::Conflit(np::PACK_CHANGE.into()))
}

/// 📦 Le plan d'un pack pour ce PC : l'accord UNIQUE (rien n'est demandé à Firehouse de préparer, rien n'est téléchargé).
/// MS3c : `preset` (l'un des `presets_au_choix` du pack conseillé lu) est posé en dernier élément ; `None` : sans preset.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_pack_plan(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    pack_id: String,
    preset: Option<u64>,
    profil: Option<String>,
    avec: Option<String>,
    garder: Option<Vec<u64>>,
) -> Resultat<PlanPackVu> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    super::mods_pc::refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let racines = racines_du_jeu(&j);
    let (savoir_brut, savoir) = lire_savoir(&relais, &domaine, racines.clone(), boutique_nexus(&j).as_deref()).await?;
    super::mods_pc::retenir_exe_du_savoir(&s.dossier, id, &domaine, &savoir_brut);
    if !savoir.utilisable() {
        return Err(Erreur::Refus(savoir.motif_sans_pose()));
    }
    retenir_version(&s.dossier, id, &domaine, savoir.version_exe.clone());
    // Contrat 1.66 : le dossier des parties dit par le savoir, pour l'abri au début du pack (`mods_pc_pack_debut`).
    super::mods_pc::retenir_parties_du_savoir(&noyau, &s, id, &savoir_brut);
    let version = nr::VersionJeu { boutique: boutique_nexus(&j), affichee: None, exe: savoir.version_exe.clone() };
    let perimee = || s.est_perimee();
    // Besoin 97 : le plan COMMUN avec le pack complété (`avec`), et les mods gardés après un conflit.
    let garder = garder.unwrap_or_default();
    let (pack, base, plan) = pack_et_plan_avec(&relais, &domaine, &pack_id, &version, preset, avec.as_deref(), &garder, &perimee).await.map_err(|e| {
        if matches!(e, Erreur::Introuvable(_)) && !s.est_perimee() {
            majer_pack_garde(&s, &domaine, &pack_id, None);
        }
        e
    })?;
    let garde = garde_mods(&j);
    let poses = garde.as_ref().map(|g| crate::mods::mods_nexus_poses(g, &domaine)).unwrap_or_default();
    let registre = garder_401(registre_outils(&s, &relais).await)?;
    let garde_pc = outils_pc(&app).ok().map(|o| o.garde);
    // Les outils : ceux du plan, puis les éléments « outil » qui n'y seraient pas.
    let mut cles = plan.outils.clone();
    for e in plan.elements.iter().filter(|e| e.a_poser()) {
        for c in e.cle.iter().chain(e.outils.iter()).chain(e.outils_attendus.iter()) {
            if !cles.contains(c) {
                cles.push(c.clone());
            }
        }
    }
    let (mut outils, mut outils_inconnus) = (Vec::new(), Vec::new());
    for c in &cles {
        match registre.as_ref().and_then(|r| r.outil(c)) {
            Some(o) if o.portee == "pc" => outils.push(OutilVu::de(o, garde_pc.as_deref())),
            Some(o) => outils.push(OutilVu::de(o, garde.as_deref())),
            None => outils_inconnus.push(c.clone()),
        }
    }
    let mut elements = elements_vus_avec(&plan, &pack, base.as_ref(), &poses, &outils);
    for c in &outils_inconnus {
        sauter_ceux_qui_exigent(&mut elements, c, "Firehouse ne décrit pas (ou plus) un outil dont il a besoin : il est sauté.");
    }
    // Un outil posé SELON le jeu (ReShade : sa façon d'afficher les images, 64 bits) qui ne peut pas l'être : les éléments
    // qui l'exigent sont sautés, avec la raison, AVANT l'accord.
    if let (Some(reg), Some(r)) = (registre.as_ref(), racines.as_ref()) {
        let a_verifier: Vec<String> = outils.iter().filter(|o| o.etat != "deja_pose").map(|o| o.cle.clone()).collect();
        for c in a_verifier {
            let Some(x) = reg.outil(&c).cloned() else { continue };
            let (sv, r2) = (savoir_brut.clone(), r.clone());
            let res = tauri::async_runtime::spawn_blocking(move || crate::mods::installation_de_l_outil(&x, &sv, &r2)).await.map_err(|_| Erreur::Disque("La lecture du programme du jeu s'est arrêtée brutalement.".into()))?;
            if let Err(e) = res {
                sauter_ceux_qui_exigent(&mut elements, &c, &e.to_string());
            }
        }
    }
    // Les prérequis hors du pack et pas encore posés : nommés et chiffrés ici (ajoutés d'office, dits dans l'accord).
    let dans_le_pack: Vec<u64> = plan.elements.iter().filter_map(|e| e.mod_id).collect();
    let mut prerequis_ajoutes: Vec<PrerequisAjoute> = Vec::new();
    for x in elements.iter().filter(|x| x.e.a_poser() && !x.deja_pose && x.e.sorte == "mod") {
        let pre: Vec<u64> = x.e.prerequis.iter().copied().filter(|m| !poses.contains(m) && !dans_le_pack.contains(m)).collect();
        if pre.is_empty() {
            continue;
        }
        let noms: Vec<(u64, String)> = match x.e.mod_id {
            Some(m) => garder_401(relais.fiche(&domaine, m).await)?.flatten().and_then(|f| f.prerequis).map(|p| p.nexus.into_iter().map(|n| (n.mod_id, n.nom)).collect()).unwrap_or_default(),
            None => Vec::new(),
        };
        for m in pre {
            // Un prérequis qui est un OUTIL du registre est posé comme outil par le plan de l'élément, jamais comme mod.
            if registre.as_ref().is_some_and(|r| nr::OutilNexus::du_mod(&r.outils, &domaine, m).is_some()) {
                continue;
            }
            // MS3c (Q2) : facultatif pour cet élément → une case décochée, jamais « ajouté d'office ».
            let facultatif = x.e.prerequis_facultatifs.contains(&m);
            if noter_prerequis_ajoute(&mut prerequis_ajoutes, m, x.e.index, facultatif) {
                continue;
            }
            let fichier = garder_401(relais.fichiers(&domaine, m).await)?.flatten().as_ref().and_then(super::mods_pc::fichier_principal).map(FichierVu::de);
            let nom = nom_du_prerequis(&relais, &domaine, m, &noms).await?;
            prerequis_ajoutes.push(PrerequisAjoute { mod_id: m, nom, pour: vec![x.e.index], fichier, facultatif });
        }
    }
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let a_poser = elements.iter().filter(|x| x.e.a_poser() && !x.deja_pose).count();
    noyau.journaliser(&format!(
        "pack {pack_id} de {domaine} : plan révision {}, {} élément(s), {a_poser} à poser{}",
        plan.pack_revision,
        elements.len(),
        if plan.preset_choisi.is_some() { ", avec un preset" } else { "" }
    ));
    let a_moi = np::a_moi(&pack.resume, compte_du_profil(&noyau, &s).as_deref());
    let avec_vu = base.as_ref().zip(plan.avec.as_ref()).map(|(b, x)| AvecVu { pack_id: x.pack_id.clone(), pack_revision: x.pack_revision.clone(), nom: b.resume.nom.clone() });
    let conflits = conflits_vus(&plan);
    Ok(PlanPackVu {
        avec: avec_vu,
        conflits,
        version_pack: pack.resume.version_jeu.as_ref().and_then(|v| v.dite()).map(String::from),
        pack: PackCompletVu::de(pack, a_moi),
        pack_revision: plan.pack_revision.clone(),
        pack_revision_base: plan.revision_du_pack().to_string(),
        preset_choisi: plan.preset_choisi,
        adapte: plan.adapte.clone(),
        installable: plan.installable && a_poser > 0,
        elements,
        outils,
        outils_inconnus,
        prerequis_ajoutes,
        prerequis_dans_le_pack: plan.prerequis_dans_le_pack.clone(),
        taille_totale_octets: plan.taille_totale_octets,
        place_disque_octets: plan.place_disque_octets,
        duree_min: plan.duree_min,
        duree_max: plan.duree_max,
        duree_s: plan.duree_s.clone(),
        octets_a_transferer: plan.octets_a_transferer,
        avertissements: plan.avertissements.clone(),
        a_la_main: plan.a_la_main.clone(),
        version_ici: savoir.version_exe.clone(),
        version_reconnue: plan.version_jeu_reconnue.clone(),
        gestionnaire: savoir.gestionnaire.clone(),
        a_confirmer: savoir.etat == "a_confirmer",
        sauvegardes: savoir.sauvegardes.clone(),
        avertissement_pose: savoir.avertissement_pose.clone(),
        chargeurs_hors_frogtend: savoir.chargeurs_hors_frogtend.clone(),
    })
}

// ---------------------------------------------------------------------------------------------------------------
// La pose d'un pack : UNE occupation du jeu et UN abri des parties pour tout le pack.
// ---------------------------------------------------------------------------------------------------------------

/// Une pose de pack sans aucun geste depuis ce délai (l'interface a disparu en route) ne tient plus le jeu. L'heure est
/// remise à zéro à chaque geste du pack (`pack_exige` réussi).
pub const PACK_DUREE_MAX: std::time::Duration = std::time::Duration::from_secs(3600);

/// Les poses de pack en cours : (dossier des données, profil, jeu, dernier geste). Le jeu y est OCCUPÉ (`garder`), rendu
/// par `mods_pc_pack_fin`, un changement de profil, ou au-delà de `PACK_DUREE_MAX` sans geste.
static PACKS_EN_POSE: std::sync::Mutex<Vec<(std::path::PathBuf, String, i64, std::time::Instant, RisquePack)>> = std::sync::Mutex::new(Vec::new());

/// Le risque d'un pack, calculé UNE fois par `mods_pc_pack_debut` (dossier du jeu, `/triche`, savoir du domaine du
/// pack, accord vérifié) et gardé avec sa pose : ses éléments (`pack = true`) le reprennent sans réinspecter le dossier
/// du jeu, tenu par le pack d'un bout à l'autre (aucune partie, aucune autre pose n'y écrit pendant ce temps).
#[derive(Debug, Clone, Default)]
pub(crate) struct RisquePack {
    /// Le domaine dont le savoir a été lu (`None` : aucun — les éléments recalculent alors leur risque).
    pub domaine: Option<String>,
    pub r: super::RisqueTriche,
    pub boutique: bool,
}

/// Le risque gardé par la pose du pack de CE profil sur ce jeu, s'il a été calculé avec le savoir de `domaine`.
pub(crate) fn risque_du_pack(noyau: &Noyau, profil: &str, id: i64, domaine: &str) -> Option<RisquePack> {
    PACKS_EN_POSE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|p| p.0 == noyau.dossier && p.1 == profil && p.2 == id)
        .map(|p| p.4.clone())
        .filter(|r| r.domaine.as_deref() == Some(domaine))
}

pub const PACK_PLUS_EN_COURS: &str = "La pose de ce pack n'est plus en cours (Frogtend a rendu le jeu) : relance l'installation du pack.";
/// Un lancement (ou une autre opération) pendant la pose d'un pack.
pub const POSE_D_UN_PACK_EN_COURS: &str = "La pose d'un pack de mods est en cours dans ce jeu : attends la fin de l'installation.";

/// Rend le jeu de chaque pose de pack de ce Frogtend sans geste depuis trop longtemps (ou de toutes, `tout`).
pub(crate) fn rendre_les_packs(noyau: &Noyau, tout: bool) {
    let rendus: Vec<i64> = {
        let mut l = PACKS_EN_POSE.lock().unwrap_or_else(|e| e.into_inner());
        let (partis, restes): (Vec<_>, Vec<_>) = l.drain(..).partition(|p| p.0 == noyau.dossier && (tout || p.3.elapsed() > PACK_DUREE_MAX));
        *l = restes;
        partis.into_iter().map(|p| p.2).collect()
    };
    for id in rendus {
        noyau.liberer(id);
        noyau.journaliser(&format!("jeu {id} : la pose d'un pack ne tient plus le jeu"));
    }
}

/// Un changement de profil : aucune pose de pack de l'autre profil ne tient plus le jeu.
pub(crate) fn liberer_les_packs(noyau: &Noyau) {
    rendre_les_packs(noyau, true);
}

/// Au lancement d'un jeu : les poses de pack oubliées sont rendues ; une pose EN COURS dans ce jeu : refusé (dit).
pub(crate) fn refuser_si_pack_en_cours(noyau: &Noyau, id: i64) -> Resultat<()> {
    rendre_les_packs(noyau, false);
    if PACKS_EN_POSE.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|p| p.0 == noyau.dossier && p.2 == id) {
        return Err(Erreur::Refus(POSE_D_UN_PACK_EN_COURS.into()));
    }
    Ok(())
}

/// La pose d'un pack de CE profil tient-elle ce jeu ? Oui : l'heure de son dernier geste est remise à maintenant.
pub fn pack_tenu(noyau: &Noyau, profil: &str, id: i64) -> bool {
    rendre_les_packs(noyau, false);
    let mut l = PACKS_EN_POSE.lock().unwrap_or_else(|e| e.into_inner());
    match l.iter_mut().find(|p| p.0 == noyau.dossier && p.1 == profil && p.2 == id) {
        Some(p) => {
            p.3 = std::time::Instant::now();
            true
        }
        None => false,
    }
}

/// `pack` demandé par l'interface (`Some(true)`) : la pose d'un pack de ce profil doit tenir le jeu (sinon refusé) ;
/// rend `true` alors (le jeu est occupé PAR le pack). Sans pack : `false`.
pub fn pack_exige(noyau: &Noyau, s: &crate::noyau::Session, id: i64, pack: Option<bool>) -> Resultat<bool> {
    if pack != Some(true) {
        return Ok(false);
    }
    if pack_tenu(noyau, &s.profil.id, id) {
        Ok(true)
    } else {
        Err(Erreur::Refus(PACK_PLUS_EN_COURS.into()))
    }
}

/// Tient le jeu pour la pose d'un pack de ce profil (après l'abri) : le jeu est déjà occupé par `occuper_si_libre`.
fn tenir_pour_le_pack(noyau: &Noyau, profil: &str, id: i64, occupe: crate::noyau::Occupe<'_>, risque: RisquePack) {
    occupe.garder();
    PACKS_EN_POSE.lock().unwrap_or_else(|e| e.into_inner()).push((noyau.dossier.clone(), profil.to_string(), id, std::time::Instant::now(), risque));
}

/// Rend le jeu tenu par la pose d'un pack de CE profil ; `false` : aucune ne le tenait.
fn rendre_le_pack(noyau: &Noyau, profil: &str, id: i64) -> bool {
    let rendu = {
        let mut l = PACKS_EN_POSE.lock().unwrap_or_else(|e| e.into_inner());
        let avant = l.len();
        l.retain(|p| !(p.0 == noyau.dossier && p.1 == profil && p.2 == id));
        avant != l.len()
    };
    if rendu {
        noyau.liberer(id);
    }
    rendu
}

/// 📦 Le début de la pose d'un pack (APRÈS l'accord unique et APRÈS le téléchargement de toutes ses archives) : le jeu
/// prêt à recevoir des mods (risque d'un jeu de boutique en ligne, anti-triche), occupé d'un seul tenant et libre, ses
/// parties mises à l'abri UNE fois, puis tenu jusqu'à `mods_pc_pack_fin`. Un abri impossible : l'erreur
/// `abri_impossible` (la personne choisit), rien n'est tenu.
#[tauri::command]
pub async fn mods_pc_pack_debut(app: AppHandle, noyau: State<'_, Noyau>, id: i64, profil: Option<String>, risque_accepte: Option<bool>, domaine: Option<String>) -> Resultat<()> {
    if let Some(d) = &domaine {
        verifier_domaine_pc(d)?;
    }
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    if pack_tenu(&noyau, &s.profil.id, id) {
        return Err(Erreur::Refus("Un pack est déjà en cours d'installation dans ce jeu : attends la fin.".into()));
    }
    let PourMod { j, dossier, steam, .. } = jeu_pour_un_mod(&noyau, id).await?;
    // Tout jeu PC (Seb, 08/12) : anti-triche connu = accord exigé ; jeu de boutique en ligne ou inconnu = accord aussi.
    let (r, boutique, lu) = match &domaine {
        // Contrat 1.67 : le savoir du DOMAINE du pack. Une erreur de lecture remonte telle quelle pour un jeu de
        // boutique (ses erreurs se voient déjà AVANT les téléchargements : `mods_pc_pack_plan` lit ce même savoir) ;
        // hors boutique, elle ne bloque jamais (sauf 401) : `risque_a_la_pose_selon`.
        Some(d) => {
            let savoir = async {
                let relais = nr::Relais::nouveau(client_relais(&s)?);
                let (savoir, _) = lire_savoir(&relais, d, None, boutique_nexus(&j).as_deref()).await?;
                Ok::<_, crate::erreurs::Erreur>(savoir.anti_triche_servi().cloned())
            }
            .await;
            // B1 : réellement lu ? Sinon (erreur avalée hors boutique), le risque n'est pas gardé pour les éléments.
            let lu = savoir.is_ok();
            let (r, boutique) = risque_mod_avec_savoir(&noyau, id, savoir, risque_accepte.unwrap_or(false)).await?;
            (r, boutique, lu)
        }
        None => {
            let (r, boutique) = risque_mod_steam(&noyau, id, risque_accepte.unwrap_or(false)).await?;
            (r, boutique, false)
        }
    };
    // Calculé UNE fois pour tout le pack : ses éléments le reprennent (`risque_du_pack`), seulement si le savoir du
    // domaine a été réellement lu (B1).
    let risque = super::risque_pack_a_garder(domaine.clone(), lu, r, boutique);
    let occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    abriter_tout_avant_mod(&noyau, id, steam.is_some()).await?;
    // L'abri a pu durer : le jeu est toujours libre, la session toujours celle de l'accord.
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into()));
    }
    tenir_pour_le_pack(&noyau, &s.profil.id, id, occupe, risque);
    noyau.journaliser(&format!("jeu {id} : pose d'un pack commencée (une occupation, un abri)"));
    Ok(())
}

/// 📦 La fin de la pose d'un pack (réussie ou non) : le jeu est rendu — seulement la pose de CE profil. `false` : aucune
/// pose de pack de ce profil ne le tenait.
#[tauri::command]
pub async fn mods_pc_pack_fin(noyau: State<'_, Noyau>, id: i64, profil: Option<String>) -> Resultat<bool> {
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let rendu = rendre_le_pack(&noyau, &s.profil.id, id);
    if rendu {
        noyau.journaliser(&format!("jeu {id} : pose d'un pack finie, jeu rendu"));
    }
    Ok(rendu)
}

/// Les outils seuls d'un pack (`{sorte: "outil"}`) d'après le registre du profil : chacun de portée `jeu`, accepté à
/// CETTE révision (`cle@revision`) s'il faut le poser ou le mettre à jour, son archive téléchargée et vérifiée (déjà
/// là : reprise telle quelle). Rend les outils fournis à la pose et les archives.
#[allow(clippy::too_many_arguments)]
async fn archives_outils_seuls(
    s: &crate::noyau::Session,
    relais: &nr::Relais<'_>,
    garde: &std::path::Path,
    outils_pc: Option<&crate::mods::OutilsPc>,
    domaine: &str,
    cles: &[String],
    acceptes: &[String],
    maj: &[String],
    arret: &std::sync::atomic::AtomicBool,
    progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    trainer_refuse: Option<&str>,
) -> Resultat<(Vec<crate::mods::OutilFourni>, Vec<nr::ArchiveObtenue>, Vec<OutilRefuse>)> {
    if cles.is_empty() || cles.len() > np::ELEMENTS_MAX || cles.iter().any(|c| !crate::mods_outils::cle_outil_sure(c)) {
        return Err(Erreur::Refus("Ces outils ne sont pas valables.".into()));
    }
    let registre = registre_outils(s, relais).await?;
    // Seb, 08/12 : un trainer dans un jeu à anti-triche est refusé (ni téléchargé, ni posé), et dit ; le reste continue.
    let (cles, refuses) = cles_sans_trainers(&registre, cles, trainer_refuse);
    let (mut fournis, mut archives) = (Vec::new(), Vec::new());
    for c in &cles {
        let o = registre.outil(c).ok_or_else(|| Erreur::Refus("Ce pack demande un outil que Firehouse ne décrit pas (ou plus) : il n'est pas installé.".into()))?;
        // M5a : un trainer d'un pack est celui de CE jeu (jamais celui d'un autre).
        if o.trainer.as_ref().is_some_and(|t| t.jeu != domaine) {
            return Err(Erreur::Refus(crate::trainers::AUTRE_JEU.into()));
        }
        // M5a : un outil pour tout le PC (un trainer `trainer_<n>`) : son état dans la garde des outils du PC.
        let g = crate::mods::garde_de_l_outil(o, garde, outils_pc)?;
        if crate::mods::besoin_outil(g, o, maj.contains(c))? == crate::mods::BesoinOutil::Rien {
            fournis.push(crate::mods::OutilFourni { outil: o.clone(), archive: None });
            continue;
        }
        if !acceptes.contains(&format!("{}@{}", o.cle, o.revision)) {
            return Err(Erreur::Conflit(format!("L'outil « {} » a changé chez Firehouse depuis ton accord : relis ce qui sera posé et redis oui.", o.nom.trim())));
        }
        let a = match relais.telecharger_outil(&s.source, o, &garde.join("telechargements"), arret, progres).await {
            Ok(a) => a,
            Err(e) => {
                if matches!(&e, Erreur::Conflit(m) if m == nr::OUTIL_CHANGE) {
                    super::mods_pc::oublier_registre(&s.dossier);
                }
                return Err(e);
            }
        };
        fournis.push(crate::mods::OutilFourni { outil: o.clone(), archive: Some(a.chemin.clone()) });
        archives.push(a);
    }
    Ok((fournis, archives, refuses))
}

/// Un outil seul d'un pack que Frogtend refuse de poser, et pourquoi (dit dans le bilan du pack, jamais tu).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OutilRefuse {
    pub cle: String,
    pub motif: String,
}

/// Ce que rend la pose des outils seuls d'un pack : les clés posées, et les outils refusés avec leur motif.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct OutilsPackPoses {
    pub poses: Vec<String>,
    pub refuses: Vec<OutilRefuse>,
}

/// Les clés d'outils à poser, sans les TRAINERS quand `trainer_refuse` est donné (le message des trainers d'un jeu à
/// anti-triche) : ceux-là sont rendus à part, avec ce motif. Une clé inconnue du registre reste (la pose la refuse).
pub(crate) fn cles_sans_trainers(registre: &nr::RegistreOutils, cles: &[String], trainer_refuse: Option<&str>) -> (Vec<String>, Vec<OutilRefuse>) {
    let Some(m) = trainer_refuse else { return (cles.to_vec(), Vec::new()) };
    let (mut gardees, mut refuses) = (Vec::new(), Vec::new());
    for c in cles {
        if registre.outil(c).is_some_and(|o| o.trainer.is_some()) {
            refuses.push(OutilRefuse { cle: c.clone(), motif: m.to_string() });
        } else {
            gardees.push(c.clone());
        }
    }
    (gardees, refuses)
}

/// m1 : l'une de ces clés est-elle un trainer (registre des outils, au mieux : une erreur dit « non ») ?
pub(crate) async fn demande_un_trainer(s: &crate::noyau::Session, relais: &nr::Relais<'_>, cles: &[String]) -> bool {
    match registre_outils(s, relais).await {
        Ok(registre) => cles.iter().any(|c| registre.outil(c).is_some_and(|o| o.trainer.is_some())),
        Err(_) => false,
    }
}

/// 🧰 Télécharge les archives des OUTILS SEULS d'un pack, AVANT le début de sa pose (le jeu n'est pas occupé : rien n'est
/// écrit dans le jeu). Les archives restent pour la pose (`mods_pc_pack_outils` les reprend telles quelles).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_pack_outils_telecharger(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    cles: Vec<String>,
    outils_acceptes: Option<Vec<String>>,
    outils_maj: Option<Vec<String>>,
    suivi: u32,
    profil: Option<String>,
) -> Resultat<()> {
    verifier_domaine_pc(&domaine)?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let PourMod { j, garde, .. } = jeu_pour_un_mod(&noyau, id).await?;
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    super::mods_pc::refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let arret = std::sync::atomic::AtomicBool::new(false);
    let progres = suivi_mod(&app, suivi);
    let op = outils_pc(&app).ok();
    // m1 : avant le début du pack, le risque n'est pas encore gardé ; s'il demande un trainer, son refus (jeu à
    // anti-triche) est calculé ici, au mieux, pour ne même pas le télécharger. Une erreur : téléchargé, mais sa pose
    // reste refusée par `mods_pc_pack_outils` (dit dans le bilan).
    let trainer_refuse = if demande_un_trainer(&s, &relais, &cles).await {
        trainer_refuse_au_mieux(&noyau, &relais, id, &domaine, boutique_nexus(&j).as_deref()).await
    } else {
        None
    };
    let r = archives_outils_seuls(&s, &relais, &garde, op.as_ref(), &domaine, &cles, &outils_acceptes.unwrap_or_default(), &outils_maj.unwrap_or_default(), &arret, &progres, trainer_refuse.as_deref()).await;
    noyau.journaliser(&format!("pack de {domaine}, jeu {id} : archives de {} outil(s) seul(s) {}", cles.len(), if r.is_ok() { "reçues et vérifiées" } else { "pas reçues" }));
    r.map(|_| ())
}

/// 🧰 Pose les OUTILS SEULS d'un pack (`{sorte: "outil"}`), pendant la pose du pack (le jeu tenu par lui) : leurs archives
/// (déjà téléchargées par `mods_pc_pack_outils_telecharger` : reprises telles quelles) revérifiées contre l'accord, puis
/// posées (tout échec défait ce qui vient d'être posé). Rend les clés posées, et les outils refusés avec leur motif (un
/// trainer dans un jeu à anti-triche, Seb 08/12). Les retours de pose de chaque outil sont notés comme ceux d'un mod.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_pack_outils(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    cles: Vec<String>,
    outils_acceptes: Option<Vec<String>>,
    outils_maj: Option<Vec<String>>,
    suivi: u32,
    profil: Option<String>,
) -> Resultat<OutilsPackPoses> {
    verifier_domaine_pc(&domaine)?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    pack_exige(&noyau, &s, id, Some(true))?;
    let PourMod { j, dossier, garde, steam, epic, .. } = jeu_pour_un_mod_avec(&noyau, id, true).await?;
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    super::mods_pc::refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let racines = crate::mods::Racines::du_systeme(&dossier);
    let (savoir, vu) = lire_savoir(&relais, &domaine, Some(racines.clone()), boutique_nexus(&j).as_deref()).await?;
    super::mods_pc::retenir_exe_du_savoir(&s.dossier, id, &domaine, &savoir);
    if !vu.utilisable() {
        return Err(Erreur::Refus(vu.motif_sans_pose()));
    }
    let maj = outils_maj.unwrap_or_default();
    let arret = std::sync::atomic::AtomicBool::new(false);
    let progres = suivi_mod(&app, suivi);
    let op = outils_pc(&app).ok();
    // Seb, 08/12 : un trainer du pack dans un jeu à anti-triche est refusé (les mods et les autres outils continuent).
    // Le risque est celui calculé au début du pack (même domaine) ; sinon il est calculé ici, sans accord à vérifier.
    // B1 : le risque gardé ne vaut que s'il connaît déjà un anti-triche, ou si le savoir relu ne dit pas `present`.
    let risque = match super::reprendre_risque_du_pack(risque_du_pack(&noyau, &s.profil.id, id, &domaine), savoir.anti_triche_servi()) {
        Some(rp) => rp.r,
        None => risque_mod_lu(&noyau, id, Ok(savoir.anti_triche_servi().cloned())).await?.0,
    };
    let trainer_refuse = refus_trainer(&risque);
    let (fournis, archives, refuses) =
        archives_outils_seuls(&s, &relais, &garde, op.as_ref(), &domaine, &cles, &outils_acceptes.unwrap_or_default(), &maj, &arret, &progres, trainer_refuse.as_deref()).await?;
    for o in &refuses {
        noyau.journaliser(&format!("pack de {domaine}, jeu {id} : outil {} refusé (trainer dans un jeu à anti-triche)", o.cle));
    }
    if fournis.is_empty() {
        return Ok(OutilsPackPoses { poses: Vec::new(), refuses });
    }
    // M5a : un trainer du pack vérifié sur CE PC (bits du jeu, .NET) avant de rien poser.
    let trainers: Vec<nr::TrainerOutil> = fournis.iter().filter(|f| f.archive.is_some()).filter_map(|f| f.outil.trainer_sain().cloned()).collect();
    if !trainers.is_empty() {
        let (sv, r2, pc) = (savoir.clone(), racines.clone(), crate::trainers_windows::PcWindows::default());
        tauri::async_runtime::spawn_blocking(move || -> Resultat<()> {
            let exe = crate::mods::programme_du_jeu(&sv, &r2);
            trainers.iter().try_for_each(|t| crate::trainers::verifier_sur_le_pc(t, exe.as_deref(), None, &pc))
        })
        .await
        .map_err(|_| Erreur::Disque("La vérification du trainer s'est arrêtée brutalement.".into()))??;
    }
    // Juste avant d'écrire : le pack tient toujours le jeu (revérifié), le jeu toujours libre, sa boutique inchangée, la
    // session celle de l'accord.
    pack_exige(&noyau, &s, id, Some(true))?;
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    boutique_inchangee(&j, &dossier, &steam, &epic)?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into()));
    }
    let demande = crate::mods::DemandeNexus {
        domaine: domaine.clone(),
        quand: crate::noyau::maintenant(),
        steam_buildid: steam.clone().flatten(),
        version_epic: epic.clone().flatten(),
        version_jeu: vu.version_exe.clone(),
        outils: fournis,
        outils_maj: maj,
        // M5a : le dossier des outils réglé, pour un trainer du pack (installé comme un outil du PC, jamais lancé ici).
        outils_pc: op,
        ..Default::default()
    };
    let (g, sv, p2) = (garde.clone(), savoir.clone(), progres.clone());
    // Une occupation EN PLUS de celle du pack, tenue jusqu'à la fin de l'écriture.
    let occupe = noyau.occuper(id);
    let (r, suivi_pose) = tauri::async_runtime::spawn_blocking(move || {
        let mut suivi = crate::mods::SuiviPose::default();
        let r = crate::mods::installer_outils_seuls(&racines, &g, &sv, &demande, &mut suivi, &p2);
        (r, suivi)
    })
    .await
    .map_err(|_| Erreur::Disque("L'installation des outils s'est arrêtée brutalement.".into()))?;
    drop(occupe);
    for a in &archives {
        let _ = a.retirer_apres_pose(r.is_ok());
    }
    noter_retours_outils(&app, &s, &domaine, vu.version_exe.clone(), &r, &suivi_pose);
    match &r {
        Ok(()) => noyau.journaliser(&format!("pack de {domaine}, jeu {id} : {} outil(s) posé(s) seul(s)", suivi_pose.outils_poses.len())),
        Err(e) => noyau.journaliser(&format!("pack de {domaine}, jeu {id} : outils pas posés (code {})", suivi_pose.code.unwrap_or_else(|| crate::retours_pose::code_de(e)))),
    }
    if !suivi_pose.echecs_defaite.is_empty() {
        noyau.journaliser(&format!("pack de {domaine}, jeu {id} : défaite incomplète ({})", suivi_pose.echecs_defaite.join(", ")));
    }
    r.map(|_| OutilsPackPoses { poses: suivi_pose.outils_poses, refuses })
}

/// Les retours de pose des outils posés seuls (`outil_pose_ok` / `outil_pose_echec`, comme ceux d'un plan), puis envoyés
/// en fond. Jamais un chemin ni un texte : des codes.
fn noter_retours_outils(app: &AppHandle, s: &std::sync::Arc<crate::noyau::Session>, domaine: &str, version_exe: Option<String>, r: &Resultat<()>, suivi: &crate::mods::SuiviPose) {
    let base = nr::Retour {
        jeu: domaine.to_string(),
        mod_id: None,
        file_id: None,
        outil: None,
        revision_plan: None,
        revision_savoir: None,
        version_exe,
        evenement: String::new(),
        code: None,
        le: crate::mods_outils::iso_utc(nr::maintenant_unix()),
    };
    for c in &suivi.outils_poses {
        let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { outil: Some(c.clone()), evenement: "outil_pose_ok".into(), ..base.clone() });
    }
    if let (Err(e), Some(c)) = (r, &suivi.outil_en_echec) {
        let code = suivi.code.unwrap_or_else(|| crate::retours_pose::code_de(e)).to_string();
        let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { outil: Some(c.clone()), evenement: "outil_pose_echec".into(), code: Some(code), ..base });
    }
    super::mods_pc::envoyer_retours_en_fond(app, s);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une session de test sur ce dossier de profil.
    pub(super) fn sess(dossier: &std::path::Path) -> std::sync::Arc<crate::noyau::Session> {
        crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: "seb".into(), nom: "seb".into(), protege: false },
            dossier.to_path_buf(),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        )
    }

    /// Une session de test déjà remplacée (elle n'écrit plus rien).
    pub(super) fn remplacee(dossier: &std::path::Path) -> std::sync::Arc<crate::noyau::Session> {
        let s = sess(dossier);
        s.perimer();
        s
    }
    use crate::nexus_packs::exemples_164::*;

    #[test]
    fn la_liste_gardee_est_celle_du_profil_et_suit_les_gestes() {
        let d = tempfile::tempdir().unwrap();
        let (seb, flip) = (d.path().join("profils/seb"), d.path().join("profils/flip"));
        let (l, _) = np::lire_packs(&v(PACKS)).unwrap();
        garder_packs(&sess(&seb), "skyrimspecialedition", None, &l);
        assert_eq!(packs_gardes(&seb, "skyrimspecialedition", None).unwrap(), l);
        // Jamais la liste d'un autre profil, ni celle d'un autre jeu.
        assert!(packs_gardes(&flip, "skyrimspecialedition", None).is_none());
        assert!(packs_gardes(&seb, "cyberpunk2077", None).is_none());
        // Renommé, ajouté, retiré.
        let m = np::lire_pack(&v(MODIFIER)["pack"]).unwrap();
        majer_pack_garde(&sess(&seb), "skyrimspecialedition", "1", Some(&m.resume));
        assert_eq!(packs_gardes(&seb, "skyrimspecialedition", None).unwrap()[1].nom, "Exemple Skyrim (renommé)");
        let k = np::lire_pack(&v(COPIER)["pack"]).unwrap();
        majer_pack_garde(&sess(&seb), "skyrimspecialedition", "3", Some(&k.resume));
        majer_pack_garde(&sess(&seb), "skyrimspecialedition", "2", None);
        let ids: Vec<String> = packs_gardes(&seb, "skyrimspecialedition", None).unwrap().into_iter().map(|p| p.id).collect();
        assert_eq!(ids, ["1", "3"]);
    }

    #[tokio::test]
    async fn hors_ligne_la_liste_gardee_du_profil_est_rendue_et_une_session_remplacee_n_ecrit_rien() {
        use httpmock::prelude::*;
        let d = tempfile::tempdir().unwrap();
        let s = MockServer::start();
        let mut liste = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(200).body(PACKS);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        // Une session remplacée en route : rien n'est gardé.
        let lu = packs_du_profil(&remplacee(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert!(!lu.hors_ligne && lu.packs.len() == 2 && packs_gardes(d.path(), "skyrimspecialedition", None).is_none());
        packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert_eq!(packs_gardes(d.path(), "skyrimspecialedition", None).unwrap().len(), 2);
        liste.delete();
        // Firehouse ne répond plus (503) : la liste gardée de CE profil.
        let mut panne = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(503);
        });
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert!(lu.hors_ligne && lu.packs.len() == 2 && lu.relire_dans_s.is_none());
        // Sans liste gardée : l'erreur.
        assert!(packs_du_profil(&sess(&d.path().join("autre")), &r, "skyrimspecialedition", None).await.is_err());
        panne.delete();
        // Une réponse 200 illisible n'est jamais masquée par la liste gardée.
        let mut illisible = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(200).body("{\"ok\": true}");
        });
        assert!(matches!(packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await, Err(Erreur::Serveur(m)) if m == np::ILLISIBLE));
        illisible.delete();
        // Un jeton refusé n'est jamais masqué par la liste gardée.
        let refus = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(401);
        });
        assert!(matches!(packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await, Err(Erreur::JetonRefuse(_))));
        refus.assert();
        // Lot CL : le 401 a effacé la liste gardée (elle n'est plus jamais montrée).
        assert!(packs_gardes(d.path(), "skyrimspecialedition", None).is_none(), "un jeton refusé efface la liste gardée");
    }

    /// Lot CL (18/12) : un 404 efface la liste gardée ; Nexus coupé par un admin (503 `nexus_coupe`) n'est pas une panne
    /// passagère : jamais « hors ligne », et la liste gardée reste.
    #[tokio::test]
    async fn un_404_efface_la_liste_gardee_et_nexus_coupe_n_est_pas_hors_ligne() {
        use httpmock::prelude::*;
        let d = tempfile::tempdir().unwrap();
        let s = MockServer::start();
        let mut liste = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(200).body(PACKS);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        liste.delete();
        let mut coupe = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(503).json_body(serde_json::json!({"ok": false, "code": "nexus_coupe"}));
        });
        assert!(matches!(packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await, Err(Erreur::Serveur(m)) if m == nr::NEXUS_COUPE));
        assert_eq!(packs_gardes(d.path(), "skyrimspecialedition", None).unwrap().len(), 2, "la liste gardée reste");
        coupe.delete();
        let absent = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs");
            t.status(404);
        });
        assert!(matches!(packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await, Err(Erreur::Introuvable(_))));
        absent.assert();
        assert!(packs_gardes(d.path(), "skyrimspecialedition", None).is_none(), "un 404 efface la liste gardée");
    }

    #[test]
    fn les_choix_d_un_element_sont_enregistres_sans_perdre_les_autres() {
        let mut p = v(PACK_1);
        p["pack"]["elements"].as_array_mut().unwrap().push(json!({"sorte": "trainer", "id": 9}));
        let pack = np::lire_pack(&p["pack"]).unwrap();
        let l = elements_avec_choix(&pack.bruts, 1, 173, &["c81dad3db".into(), "b2".into()]).unwrap();
        assert_eq!(l[1]["choix"], "c81dad3db,b2");
        assert_eq!(l[5], json!({"sorte": "trainer", "id": 9}), "l'élément inconnu renvoyé tel quel");
        assert_eq!((l[0].clone(), l.len()), (pack.bruts[0].clone(), 6));
        // Un autre mod à cette place (le pack a changé) : refusé.
        assert!(elements_avec_choix(&pack.bruts, 1, 12604, &["x".into()]).is_err());
        assert!(elements_avec_choix(&pack.bruts, 4, 173, &["x".into()]).is_err());
        assert!(elements_avec_choix(&pack.bruts, 40, 173, &["x".into()]).is_err());
        assert_eq!(choix_nets_pack(&[" a ".into(), "a".into(), "b".into()]).unwrap(), ["a", "b"]);
        assert!(choix_nets_pack(&[]).is_err() && choix_nets_pack(&["a b,c".into()]).is_err());
    }

    /// MS1 : un prérequis ajouté d'office que la fiche ne nomme pas : le nom de la route 2, sinon VIDE — jamais « mod N ».
    /// (Réponses simulées : la forme de la route 2 est celle du contrat 1.54, CET 107 ; 42731 inconnu : 404.)
    #[tokio::test]
    async fn ms1_un_prerequis_de_pack_n_est_jamais_nomme_par_son_numero() {
        use httpmock::prelude::*;
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        let route2 = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/mod/107")).query_param("prerequis", "1");
            t.status(200).json_body(crate::nexus_relais::exemples::mod_cet());
        });
        s.mock(|w, t| {
            w.method(GET).path(format!("{base}/mod/42731"));
            t.status(404).json_body(serde_json::json!({"ok": false, "code": "introuvable", "detail": "mod inconnu"}));
        });
        s.mock(|w, t| {
            w.method(GET).path(format!("{base}/mod/43158"));
            t.status(503).json_body(serde_json::json!({"ok": false, "code": "nexus_indisponible", "detail": "x"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let fiche = vec![(86492u64, "Community Shaders".to_string()), (107u64, "  ".to_string())];
        // La fiche d'abord (sans rien demander à Firehouse).
        assert_eq!(nom_du_prerequis(&r, "skyrimspecialedition", 86492, &fiche).await.unwrap(), "Community Shaders");
        // Un nom vide dans la fiche : la route 2.
        assert_eq!(nom_du_prerequis(&r, "skyrimspecialedition", 107, &fiche).await.unwrap(), "Cyber Engine Tweaks");
        route2.assert_hits(1);
        // Inconnu (404) : vide, jamais « mod 42731 ».
        assert_eq!(nom_du_prerequis(&r, "skyrimspecialedition", 42731, &fiche).await.unwrap(), "");
        // Firehouse indisponible : vide aussi (l'accord reste possible).
        let r2 = nr::Relais::avec(&c, &g, || 1_795_618_800 + 3600);
        assert_eq!(nom_du_prerequis(&r2, "skyrimspecialedition", 43158, &[]).await.unwrap(), "");
    }

    #[tokio::test]
    async fn le_pack_et_son_plan_doivent_avoir_la_meme_revision() {
        use httpmock::prelude::*;
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        // Le pack réel lu (révision be29c528f083) et le plan réel (calculé pour f019df4d8752) : relus une fois, puis refus.
        let pack = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/1"));
            t.status(200).body(PACK_1);
        });
        let mut plan = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/1/plan"));
            t.status(200).body(PLAN_1);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let v = nr::VersionJeu::default();
        let e = pack_et_plan(&r, "skyrimspecialedition", "1", &v, None, &|| false).await.unwrap_err();
        assert!(matches!(e, Erreur::Conflit(m) if m == np::PACK_CHANGE));
        assert_eq!((pack.hits(), plan.hits()), (2, 2));
        // Le plan de la même révision que le pack : accepté du premier coup.
        plan.delete();
        let mut meme = v_(PLAN_1);
        meme["pack_revision"] = "be29c528f083".into();
        let plan2 = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/1/plan"));
            t.status(200).json_body(meme.clone());
        });
        let (p, pl) = pack_et_plan(&r, "skyrimspecialedition", "1", &v, None, &|| false).await.unwrap();
        assert_eq!(p.resume.revision, pl.pack_revision);
        assert_eq!(plan2.hits(), 1);
    }

    /// B1 : un début de pack dont le savoir n'a pas été lu (erreur avalée hors boutique) ne garde aucun domaine : ses
    /// éléments ne reprennent rien et recalculent avec le savoir qu'ils relisent.
    #[test]
    fn un_debut_de_pack_sans_savoir_lu_n_est_pas_repris() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        let libre = super::super::RisqueTriche::default();
        tenir_pour_le_pack(&n, "seb", 71, n.occuper_si_libre(71).unwrap(), super::super::risque_pack_a_garder(Some("eldenring".into()), false, libre.clone(), false));
        assert!(risque_du_pack(&n, "seb", 71, "eldenring").is_none(), "pas lu : recalculé par l'élément");
        tenir_pour_le_pack(&n, "seb", 72, n.occuper_si_libre(72).unwrap(), super::super::risque_pack_a_garder(Some("eldenring".into()), true, libre, false));
        assert!(risque_du_pack(&n, "seb", 72, "eldenring").is_some(), "lu : repris");
        assert!(rendre_le_pack(&n, "seb", 71) && rendre_le_pack(&n, "seb", 72));
    }

    fn v_(s: &str) -> Value {
        v(s)
    }

    /// Seb, 08/12 (relecture) : le risque d'un pack est calculé UNE fois au début et gardé avec sa pose ; ses éléments
    /// le reprennent — seulement ce profil, ce jeu, ce domaine, et tant que la pose tient le jeu.
    #[test]
    fn le_risque_d_un_pack_est_garde_avec_sa_pose() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        let r = super::super::RisqueTriche { anti_triche: Some("BattlEye".into()), anti_triche_texte: Some("La phrase.".into()), ..Default::default() };
        tenir_pour_le_pack(&n, "seb", 41, n.occuper_si_libre(41).unwrap(), RisquePack { domaine: Some("eldenring".into()), r: r.clone(), boutique: false });
        let garde = risque_du_pack(&n, "seb", 41, "eldenring").expect("repris par les éléments");
        assert_eq!((garde.r, garde.boutique), (r.clone(), false));
        // Un élément d'un autre domaine, un autre profil, un autre jeu : recalculé (rien de repris).
        assert!(risque_du_pack(&n, "seb", 41, "skyrimspecialedition").is_none());
        assert!(risque_du_pack(&n, "flip", 41, "eldenring").is_none());
        assert!(risque_du_pack(&n, "seb", 42, "eldenring").is_none());
        // Un début sans domaine (risque lu sans le savoir du pack) : jamais repris.
        tenir_pour_le_pack(&n, "seb", 43, n.occuper_si_libre(43).unwrap(), RisquePack { domaine: None, r, boutique: true });
        assert!(risque_du_pack(&n, "seb", 43, "eldenring").is_none());
        // Le pack fini : plus rien de gardé.
        assert!(rendre_le_pack(&n, "seb", 41) && rendre_le_pack(&n, "seb", 43));
        assert!(risque_du_pack(&n, "seb", 41, "eldenring").is_none());
    }

    #[test]
    fn la_pose_d_un_pack_tient_le_jeu_pour_son_profil_seulement_et_refuse_le_lancement() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        let o = n.occuper_si_libre(31).unwrap();
        tenir_pour_le_pack(&n, "seb", 31, o, RisquePack::default());
        assert!(n.utilise(31) && n.seul_le_pack(31));
        // Le lancement du jeu est refusé, avec le message dit.
        assert!(matches!(refuser_si_pack_en_cours(&n, 31), Err(Erreur::Refus(m)) if m == POSE_D_UN_PACK_EN_COURS));
        assert!(refuser_si_pack_en_cours(&n, 32).is_ok());
        // Seul le profil qui l'a commencée la voit et peut la finir.
        assert!(pack_tenu(&n, "seb", 31) && !pack_tenu(&n, "flip", 31));
        assert!(!rendre_le_pack(&n, "flip", 31));
        assert!(n.utilise(31));
        // Un geste remet l'heure à zéro : une pose active n'est jamais rendue par le délai.
        // Un Instant ne remonte pas avant le démarrage du PC (coupure de courant du 15/12 : test rouge à 20 min de
        // marche) : sans assez de recul, ces deux vérifications sont sautées (dit dans la sortie), jamais une panique.
        let il_y_a = |d: std::time::Duration| std::time::Instant::now().checked_sub(d);
        if let Some(t) = il_y_a(PACK_DUREE_MAX / 2) {
            PACKS_EN_POSE.lock().unwrap().iter_mut().filter(|p| p.2 == 31).for_each(|p| p.3 = t);
            assert!(pack_tenu(&n, "seb", 31));
            assert!(PACKS_EN_POSE.lock().unwrap().iter().any(|p| p.2 == 31 && p.3.elapsed() < std::time::Duration::from_secs(60)));
        } else {
            eprintln!("PC démarré depuis moins de {} s : remise à zéro par un geste non vérifiée", (PACK_DUREE_MAX / 2).as_secs());
        }
        assert!(rendre_le_pack(&n, "seb", 31));
        assert!(!n.utilise(31) && refuser_si_pack_en_cours(&n, 31).is_ok());
        // Une pose oubliée (plus aucun geste depuis le délai) rend le jeu au lancement suivant.
        tenir_pour_le_pack(&n, "seb", 33, n.occuper_si_libre(33).unwrap(), RisquePack::default());
        if let Some(t) = il_y_a(PACK_DUREE_MAX + std::time::Duration::from_secs(1)) {
            PACKS_EN_POSE.lock().unwrap().iter_mut().filter(|p| p.2 == 33).for_each(|p| p.3 = t);
            assert!(refuser_si_pack_en_cours(&n, 33).is_ok());
            assert!(!n.utilise(33));
        } else {
            eprintln!("PC démarré depuis moins de {} s : pose oubliée non vérifiée", PACK_DUREE_MAX.as_secs() + 1);
            assert!(rendre_le_pack(&n, "seb", 33));
        }
        // Un changement de profil rend tout.
        tenir_pour_le_pack(&n, "seb", 34, n.occuper_si_libre(34).unwrap(), RisquePack::default());
        liberer_les_packs(&n);
        assert!(!n.utilise(34) && !pack_tenu(&n, "seb", 34));
    }

    fn outil_vu(cle: &str, etat: &str) -> OutilVu {
        OutilVu {
            cle: cle.into(),
            nom: cle.into(),
            role: String::new(),
            version: String::new(),
            revision: "r".into(),
            taille: 1,
            place: 1,
            duree_min: 1,
            duree_max: 1,
            duree_s_min: None,
            duree_s_max: None,
            avertissements: Vec::new(),
            etat: etat.into(),
            version_posee: None,
            trainer: false,
        }
    }

    #[test]
    fn le_plan_reel_est_complete_deja_la_choix_et_outils_impossibles() {
        let plan = np::lire_plan_pack(&v(PLAN_1), "1").unwrap();
        let mut pack = np::lire_pack(&v(MODIFIER)["pack"]).unwrap();
        pack.elements[1].choix = Some(vec!["c81dad3db".into()]);
        // SkyUI déjà posé par Frogtend ; ReShade déjà posé à la même révision.
        let outils = vec![outil_vu("reshade", "deja_pose"), outil_vu("reshade_shaders", "a_poser")];
        let mut l = elements_vus(&plan, &pack, &[12604], &outils);
        assert!(l[3].deja_pose && l[4].deja_pose && !l[0].deja_pose);
        assert_eq!((l[0].file_id_epingle, l[3].file_id_epingle), (Some(447467), None));
        assert_eq!(l[1].choix.as_deref(), Some(&["c81dad3db".to_string()][..]));
        // Un outil qui ne peut pas être posé dans ce jeu : ceux qui l'exigent sont sautés avec la raison, pas les autres.
        sauter_ceux_qui_exigent(&mut l, "reshade_shaders", "ReShade n'est proposé que pour les jeux 64 bits.");
        assert_eq!((l[0].e.etat.as_str(), l[0].e.motif.as_deref()), ("refuse", Some("ReShade n'est proposé que pour les jeux 64 bits.")));
        assert_eq!(l[1].e.etat, "a_choisir");
        assert_eq!(l[2].e.motif.as_deref(), Some("un seul preset par jeu (déjà l'élément n° 1)"), "déjà refusé : son motif reste");
    }

    // -----------------------------------------------------------------------------------------------------------
    // MS3c : le pack conseillé adapté à la copie (contrat 1.71), sur les relevés réels.
    // -----------------------------------------------------------------------------------------------------------

    use crate::nexus_packs::exemples_171 as r171;

    #[test]
    fn ms3c_la_liste_gardee_est_separee_par_boutique() {
        let d = tempfile::tempdir().unwrap();
        let seb = d.path().join("profils/seb");
        let (epic, _) = np::lire_packs(&v(r171::SK_EPIC_PACKS)).unwrap();
        let (base, _) = np::lire_packs(&v(PACKS)).unwrap();
        garder_packs(&sess(&seb), "skyrimspecialedition", Some("epic"), &epic);
        garder_packs(&sess(&seb), "skyrimspecialedition", None, &base);
        // Chaque boutique a sa liste (le conseillé adapté reste dans la sienne) ; une boutique jamais lue : rien.
        assert_eq!(packs_gardes(&seb, "skyrimspecialedition", Some("epic")).unwrap(), epic);
        assert_eq!(packs_gardes(&seb, "skyrimspecialedition", None).unwrap(), base);
        assert!(packs_gardes(&seb, "skyrimspecialedition", Some("gog")).is_none());
        assert!(seb.join("mods-pc/packs/skyrimspecialedition@epic.json").is_file());
        // Une boutique hors de la liste fermée : la liste sans boutique (jamais un nom de fichier choisi au-dehors).
        assert_eq!(packs_gardes(&seb, "skyrimspecialedition", Some("../x")).unwrap(), base);
        // Un pack personnel copié, puis supprimé : suivi dans TOUTES les listes du jeu (pas celles d'un autre jeu).
        let k = np::lire_pack(&v(COPIER)["pack"]).unwrap();
        majer_pack_garde(&sess(&seb), "skyrimspecialedition", "3", Some(&k.resume));
        assert!(packs_gardes(&seb, "skyrimspecialedition", Some("epic")).unwrap().iter().any(|p| p.id == "3"));
        assert!(packs_gardes(&seb, "skyrimspecialedition", None).unwrap().iter().any(|p| p.id == "3"));
        majer_pack_garde(&sess(&seb), "skyrimspecialedition", "3", None);
        assert!(!packs_gardes(&seb, "skyrimspecialedition", Some("epic")).unwrap().iter().any(|p| p.id == "3"));
        assert!(!packs_gardes(&seb, "skyrimspecialedition", None).unwrap().iter().any(|p| p.id == "3"));
        // `adapte` et les presets survivent à la garde (relus tels quels hors ligne).
        let relu = packs_gardes(&seb, "skyrimspecialedition", Some("epic")).unwrap();
        assert_eq!(relu[0].adapte.as_ref().map(|a| a.etat.as_str()), Some("pret"));
        assert_eq!(relu[0].presets_au_choix.as_ref().map(Vec::len), Some(3));
        // Une liste gardée AVANT 1.71 (sans ces clés) se relit toujours.
        let ancien = br#"[{"id":"1","nom":"N","jeu":"skyrimspecialedition","auteur":{"sorte":"personne"},"partage":"prive","revision":"abc"}]"#;
        std::fs::write(seb.join("mods-pc/packs/cyberpunk2077.json"), ancien).unwrap();
        assert!(packs_gardes(&seb, "cyberpunk2077", None).unwrap()[0].adapte.is_none());
    }

    #[test]
    fn ms3c_la_preparation_est_relue_au_rythme_de_retry_after_puis_plafonnee() {
        use std::time::{Duration, Instant};
        let t0 = Instant::now();
        let cle = cle_preparation(std::path::Path::new("Z:/essai-ms3c/seb"), "skyrimspecialedition", Some("gog"));
        // Retry-After: 5 (relevé réel) : relire dans 5 s.
        assert_eq!(suivre_preparation(&cle, true, Some(5), t0), (Some(5), false));
        // Absent : 5 s ; trop court : jamais moins que le plancher ; trop long : jamais au-delà du plafond restant.
        assert_eq!(suivre_preparation(&cle, true, None, t0 + Duration::from_secs(5)), (Some(PREPARATION_RELIRE_DEFAUT_S), false));
        assert_eq!(suivre_preparation(&cle, true, Some(0), t0 + Duration::from_secs(10)), (Some(nr::OBTENIR_ATTENTE_MIN_S), false));
        assert_eq!(suivre_preparation(&cle, true, Some(3600), t0 + Duration::from_secs(15)), (Some(PREPARATION_PLAFOND_S - 15), false));
        // Le plafond passé : plus aucune relecture, et c'est dit (le pack de base est montré).
        assert_eq!(suivre_preparation(&cle, true, Some(5), t0 + Duration::from_secs(PREPARATION_PLAFOND_S)), (None, true));
        assert_eq!(suivre_preparation(&cle, true, Some(5), t0 + Duration::from_secs(PREPARATION_PLAFOND_S + 30)), (None, true));
        // Un autre profil (ou une autre boutique) a sa propre attente.
        let autre = cle_preparation(std::path::Path::new("Z:/essai-ms3c/flip"), "skyrimspecialedition", Some("gog"));
        assert_eq!(suivre_preparation(&autre, true, Some(5), t0 + Duration::from_secs(PREPARATION_PLAFOND_S + 30)), (Some(5), false));
        // Prêt (ou indisponible) : rien à relire, l'attente est oubliée ; une nouvelle préparation repart de zéro.
        assert_eq!(suivre_preparation(&cle, false, Some(5), t0 + Duration::from_secs(200)), (None, false));
        assert_eq!(suivre_preparation(&cle, true, Some(5), t0 + Duration::from_secs(201)), (Some(5), false));
        // Plus aucune lecture depuis longtemps (l'écran fermé) : une visite plus tard repart de zéro.
        assert_eq!(suivre_preparation(&cle, true, Some(5), t0 + Duration::from_secs(201 + PREPARATION_OUBLI_S + 1)), (Some(5), false));
    }

    #[tokio::test]
    async fn ms3c_la_liste_en_preparation_puis_hors_ligne_n_est_jamais_prise_pour_prete() {
        use httpmock::prelude::*;
        let d = tempfile::tempdir().unwrap();
        let s = MockServer::start();
        let route = "/api/jeux/v1/nexus/skyrimspecialedition/packs";
        let mut prep = s.mock(|w, t| {
            w.method(GET).path(route).query_param("boutique", "gog");
            t.status(200).header("Retry-After", "5").body(r171::SK_GOG_PACKS_EN_PREPARATION);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
            let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", Some("gog")).await.unwrap();
        assert_eq!((lu.hors_ligne, lu.relire_dans_s, lu.preparation_trop_longue), (false, Some(5), false));
        prep.delete();
        // Indisponible : le motif, rien à relire.
        let mut ind = s.mock(|w, t| {
            w.method(GET).path(route).query_param("boutique", "gog");
            t.status(200).body(r171::SK_GOG_PACKS_INDISPONIBLE);
        });
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", Some("gog")).await.unwrap();
        assert_eq!(lu.relire_dans_s, None);
        assert_eq!(lu.packs[0].adapte.as_ref().and_then(|a| a.motif.as_deref()), Some("ce jeu ne sait pas encore poser de mods sur cette copie"));
        ind.delete();
        // On regarde la liste gardée `en_preparation`, puis Firehouse ne répond plus : rendue TELLE QUELLE, sans relecture.
        let (l, _) = np::lire_packs(&v(r171::SK_GOG_PACKS_EN_PREPARATION)).unwrap();
        garder_packs(&sess(d.path()), "skyrimspecialedition", Some("gog"), &l);
        let panne = s.mock(|w, t| {
            w.method(GET).path(route);
            t.status(503);
        });
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", Some("gog")).await.unwrap();
        assert!(lu.hors_ligne && lu.relire_dans_s.is_none() && !lu.preparation_trop_longue);
        assert_eq!(lu.packs[0].adapte.as_ref().map(|a| a.etat.as_str()), Some("en_preparation"));
        // La liste d'une autre boutique n'est jamais rendue à sa place.
        assert!(packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", Some("epic")).await.is_err());
        panne.assert_hits(2);
    }

    /// MS3c (relevés 4, 8, 12) : avec un preset, `pack_revision` change ; la révision comparée est `pack_revision_base` :
    /// le pack et son plan sont acceptés du premier coup (aucun faux « pack changé », aucune relecture).
    #[tokio::test]
    async fn ms3c_la_revision_avec_preset_n_est_jamais_un_faux_conflit() {
        use httpmock::prelude::*;
        for (domaine, boutique, pack, plan, preset) in [
            ("cyberpunk2077", "gog", r171::CP_PACK, r171::CP_PLAN_PRESET_11, 11u64),
            ("residentevil42023", "steam", r171::RE4_PACK, r171::RE4_PLAN_PRESET_159, 159),
            ("skyrimspecialedition", "epic", r171::SK_EPIC_PACK, r171::SK_EPIC_PLAN_PRESET_1730, 1730),
        ] {
            let s = MockServer::start();
            let base = format!("/api/jeux/v1/nexus/{domaine}");
            let lu = s.mock(|w, t| {
                w.method(GET).path(format!("{base}/pack/conseille")).query_param("boutique", boutique);
                t.status(200).body(pack);
            });
            let pl = s.mock(|w, t| {
                w.method(GET).path(format!("{base}/pack/conseille/plan")).query_param("boutique", boutique).query_param("preset", preset.to_string());
                t.status(200).body(plan);
            });
            let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
            let g = std::sync::Mutex::new(nr::Garde::default());
            let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
            let v = nr::VersionJeu { boutique: Some(boutique.into()), ..Default::default() };
            let (p, p2) = pack_et_plan(&r, domaine, "conseille", &v, Some(preset), &|| false).await.unwrap();
            assert_ne!(p2.pack_revision, p.resume.revision, "{domaine} : la révision avec preset diffère");
            assert_eq!((p2.revision_du_pack(), p2.preset_choisi), (p.resume.revision.as_str(), Some(preset)));
            lu.assert_hits(1);
            pl.assert_hits(1);
        }
    }

    /// MS3c : un preset qui n'est pas l'une des propositions LUES : refusé sur place (aucun plan, aucune copie demandés) ;
    /// le 400 `pack_invalide` réel (Firehouse ne le propose plus) : notre phrase, une seule question, jamais rejouée.
    #[tokio::test]
    async fn ms3c_un_preset_non_propose_est_refuse_sur_place_et_le_400_reel_est_dit() {
        use httpmock::prelude::*;
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        let pack = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/conseille")).query_param("boutique", "epic");
            t.status(200).body(r171::SK_EPIC_PACK);
        });
        let plan = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/conseille/plan"));
            t.status(400).body(r171::SK_EPIC_PRESET_REFUSE_400);
        });
        let copie = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/conseille/copier"));
            t.status(400).body(r171::SK_EPIC_PRESET_REFUSE_400);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
            let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
        let v = nr::VersionJeu { boutique: Some("epic".into()), ..Default::default() };
        let d = "skyrimspecialedition";
        // 999 : pas proposé par le pack lu → rien ne part (ni plan, ni copie).
        assert!(matches!(pack_et_plan(&r, d, "conseille", &v, Some(999), &|| false).await, Err(Erreur::Refus(m)) if m == np::PRESET_PAS_PROPOSE));
        assert!(matches!(copier_pour_la_copie(&r, d, "conseille", Some("epic"), Some(999)).await, Err(Erreur::Refus(m)) if m == np::PRESET_PAS_PROPOSE));
        assert_eq!((plan.hits(), copie.hits()), (0, 0));
        // Un preset sans boutique (jeu hors boutique connue) : rien ne part non plus.
        assert!(matches!(copier_pour_la_copie(&r, d, "conseille", None, Some(1730)).await, Err(Erreur::Refus(m)) if m == np::PRESET_SANS_BOUTIQUE));
        // 1730 : proposé, mais Firehouse ne le propose plus (400 réel) → notre phrase, UNE question chacun.
        assert!(matches!(pack_et_plan(&r, d, "conseille", &v, Some(1730), &|| false).await, Err(Erreur::Refus(m)) if m == np::PRESET_PAS_PROPOSE));
        assert!(matches!(copier_pour_la_copie(&r, d, "conseille", Some("epic"), Some(1730)).await, Err(Erreur::Refus(m)) if m == np::PRESET_PAS_PROPOSE));
        assert_eq!((plan.hits(), copie.hits()), (1, 1));
        assert_eq!(pack.hits(), 4);
    }

    /// MS3c (réponse Q2) : un prérequis hors du pack est FACULTATIF seulement s'il l'est pour tous les éléments qui le
    /// demandent ; un seul qui l'exige le rend requis (ajouté d'office).
    #[test]
    fn ms3c_un_prerequis_facultatif_n_est_pas_ajoute_d_office() {
        let ajoute = |m: u64, i: usize, f: bool| PrerequisAjoute { mod_id: m, nom: String::new(), pour: vec![i], fichier: None, facultatif: f };
        let mut l = vec![ajoute(42731, 0, true), ajoute(43158, 0, false)];
        // Un 2e élément le demande aussi en facultatif : reste facultatif.
        assert!(noter_prerequis_ajoute(&mut l, 42731, 3, true));
        assert_eq!((l[0].pour.clone(), l[0].facultatif), (vec![0, 3], true));
        // Un 3e l'exige : requis.
        assert!(noter_prerequis_ajoute(&mut l, 42731, 5, false));
        assert!(!l[0].facultatif);
        // Requis d'abord, facultatif ensuite : reste requis ; un index déjà noté n'est pas doublé.
        assert!(noter_prerequis_ajoute(&mut l, 43158, 0, true));
        assert_eq!((l[1].pour.clone(), l[1].facultatif), (vec![0], false));
        // Inconnu de la liste : à ajouter par l'appelant.
        assert!(!noter_prerequis_ajoute(&mut l, 1, 0, true));
        // Pour l'écran : la case.
        assert_eq!(serde_json::to_value(&l[1]).unwrap()["facultatif"], false);
        // Les éléments du plan réel portent leurs facultatifs, mis à plat pour l'écran.
        let plan = np::lire_plan_pack(&v(r171::SK_EPIC_PLAN_PRESET_1730), "conseille").unwrap();
        let pack = np::lire_pack(&v(r171::SK_EPIC_PACK)["pack"]).unwrap();
        let vus = elements_vus(&plan, &pack, &[], &[]);
        let j = serde_json::to_value(&vus[7]).unwrap();
        assert_eq!(j["prerequis_facultatifs"], serde_json::json!([]));
        assert_eq!(j["prerequis_attendus"][0]["mod_id"], 266);
        assert_eq!(serde_json::to_value(&vus[10]).unwrap()["preset_choisi"], true);
        assert_eq!(serde_json::to_value(&vus[2]).unwrap()["remplace"]["nom"], "SkyUI");
        // Le preset (dernier élément du plan) n'est pas un élément du pack : ni choix, ni fichier épinglé.
        assert_eq!((vus[10].choix.clone(), vus[10].file_id_epingle), (None, None));
    }
}

#[cfg(test)]
mod tests_175 {
    //! ZR1-f2 (contrat 1.75) : le fichier des packs `{etag, packs}` (l'ancienne forme se relit), son effacement par
    //! `majer_pack_garde`, et la revalidation par `packs_du_profil` (exemples réels de `fixtures/nexus164`).
    use super::tests::{remplacee, sess};
    use super::*;
    use crate::nexus_packs::exemples_164::*;
    use httpmock::prelude::*;

    const ETAG: &str = "\"0123456789abcdef01234567\"";
    const ROUTE: &str = "/api/jeux/v1/nexus/skyrimspecialedition/packs";

    fn liste() -> Vec<np::PackResume> {
        np::lire_packs(&serde_json::from_str(PACKS).unwrap()).unwrap().0
    }

    fn sans_inm(r: &HttpMockRequest) -> bool {
        !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("if-none-match")))
    }

    #[test]
    fn l_ancienne_forme_du_fichier_des_packs_se_relit_sans_etag() {
        let d = tempfile::tempdir().unwrap();
        let f = fichier_packs(d.path(), "skyrimspecialedition", None);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, serde_json::to_vec(&liste()).unwrap()).unwrap();
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None), Some(ListePacksGardee { etag: None, packs: liste(), ecartes: 0 }));
        assert_eq!(packs_gardes(d.path(), "skyrimspecialedition", None), Some(liste()));
    }

    #[test]
    fn la_nouvelle_forme_garde_l_etag_et_refuse_un_etag_pas_valable() {
        let d = tempfile::tempdir().unwrap();
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(fichier_packs(d.path(), "skyrimspecialedition", None)).unwrap()).unwrap();
        assert_eq!(v["etag"], ETAG);
        assert_eq!(v["packs"].as_array().unwrap().len(), 2);
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap(), ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        // Un ETag trop long n'est jamais écrit ; un ETag pas valable déjà dans le fichier n'est pas relu.
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(format!("\"{}\"", "a".repeat(nr::ETAG_MAX))), packs: liste(), ecartes: 0 });
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap().etag, None);
        let f = fichier_packs(d.path(), "skyrimspecialedition", None);
        let brut: serde_json::Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert!(brut["etag"].is_null(), "jamais écrit dans le fichier");
        std::fs::write(&f, serde_json::to_vec(&serde_json::json!({"etag": "\"a\tb\"", "packs": liste()})).unwrap()).unwrap();
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap(), ListePacksGardee { etag: None, packs: liste(), ecartes: 0 });
    }

    /// Un pack gardé modifié localement : la liste réécrite (sans boutique et par boutique) perd son ETag.
    #[test]
    fn majer_pack_garde_efface_l_etag() {
        let d = tempfile::tempdir().unwrap();
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", Some("epic"), &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        let m = np::lire_pack(&serde_json::from_str::<serde_json::Value>(MODIFIER).unwrap()["pack"]).unwrap();
        majer_pack_garde(&sess(d.path()), "skyrimspecialedition", "1", Some(&m.resume));
        for b in [None, Some("epic")] {
            let g = packs_gardes_etag(d.path(), "skyrimspecialedition", b).unwrap();
            assert_eq!(g.etag, None, "{b:?}");
            assert_eq!(g.packs[1].nom, "Exemple Skyrim (renommé)");
        }
        // Un retrait aussi.
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        majer_pack_garde(&sess(d.path()), "skyrimspecialedition", "2", None);
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap().etag, None);
    }

    /// `packs_du_profil` : la 1re lecture range l'ETag ; la 2e l'envoie, le 304 rend la liste gardée ; une liste
    /// modifiée localement (ETag effacé) est relue en entier.
    #[tokio::test]
    async fn packs_du_profil_revalide_la_liste_gardee() {
        let d = tempfile::tempdir().unwrap();
        let s = MockServer::start();
        let entiere = s.mock(|w, t| {
            w.method(GET).path(ROUTE).matches(sans_inm);
            t.status(200).header("ETag", ETAG).body(PACKS);
        });
        let inchangee = s.mock(|w, t| {
            w.method(GET).path(ROUTE).header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert_eq!((lu.packs.len(), lu.hors_ligne), (2, false));
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap().etag.as_deref(), Some(ETAG));
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert_eq!((lu.packs, lu.hors_ligne, lu.relire_dans_s), (liste(), false, None));
        assert_eq!((entiere.hits(), inchangee.hits()), (1, 1));
        majer_pack_garde(&sess(d.path()), "skyrimspecialedition", "2", None);
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert_eq!(lu.packs.len(), 2, "relue en entier");
        assert_eq!((entiere.hits(), inchangee.hits()), (2, 1));
        // Une session remplacée : l'ETag reçu n'est pas rangé (rien n'est écrit).
        let autre = d.path().join("autre");
        packs_du_profil(&remplacee(&autre), &r, "skyrimspecialedition", None).await.unwrap();
        assert!(packs_gardes_etag(&autre, "skyrimspecialedition", None).is_none());
    }
    /// Une session remplacée AVANT l'écriture ne laisse rien sur le disque : ni la liste reçue, ni une mise à jour locale
    /// (`majer_pack_garde`), ni fichier temporaire.
    #[test]
    fn une_session_remplacee_n_ecrit_jamais_le_fichier_des_packs() {
        let d = tempfile::tempdir().unwrap();
        garder_packs_etag(&remplacee(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        garder_packs(&remplacee(d.path()), "skyrimspecialedition", Some("epic"), &liste());
        assert!(!d.path().join("mods-pc").exists(), "rien d'écrit");
        // Une liste déjà gardée par la bonne session : une session remplacée ne la touche pas.
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 1 });
        let avant = std::fs::read(fichier_packs(d.path(), "skyrimspecialedition", None)).unwrap();
        majer_pack_garde(&remplacee(d.path()), "skyrimspecialedition", "2", None);
        assert_eq!(std::fs::read(fichier_packs(d.path(), "skyrimspecialedition", None)).unwrap(), avant);
        let noms: Vec<String> = std::fs::read_dir(d.path().join("mods-pc").join("packs")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        assert_eq!(noms, ["skyrimspecialedition.json"], "aucun fichier temporaire");
    }

    /// Un 304 confirmé rend le nombre d'entrées écartées à la réception (le journal reste le même).
    #[tokio::test]
    async fn un_304_rend_les_entrees_ecartees_gardees() {
        let d = tempfile::tempdir().unwrap();
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 3 });
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path(ROUTE).header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert_eq!((lu.packs, lu.ecartes, lu.hors_ligne), (liste(), 3, false));
        m.assert_hits(1);
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap().ecartes, 3);
    }

    /// Un 304 à un AUTRE ETag : la liste est relue en entier et rangée avec le nouvel ETag (jamais perdue).
    #[tokio::test]
    async fn packs_du_profil_relit_apres_un_304_a_un_autre_etag() {
        const AUTRE: &str = "\"fedcba9876543210fedcba98\"";
        let d = tempfile::tempdir().unwrap();
        let vieille = vec![liste()[0].clone()];
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: vieille, ecartes: 0 });
        let s = MockServer::start();
        let autre = s.mock(|w, t| {
            w.method(GET).path(ROUTE).header("if-none-match", ETAG);
            t.status(304).header("ETag", AUTRE);
        });
        let entiere = s.mock(|w, t| {
            w.method(GET).path(ROUTE).matches(sans_inm);
            t.status(200).header("ETag", AUTRE).body(PACKS);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let lu = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap();
        assert_eq!((lu.packs.clone(), lu.hors_ligne), (liste(), false));
        assert_eq!((autre.hits(), entiere.hits()), (1, 1));
        assert_eq!(packs_gardes_etag(d.path(), "skyrimspecialedition", None).unwrap(), ListePacksGardee { etag: Some(AUTRE.into()), packs: liste(), ecartes: 0 });
    }

    /// Deux 304 de suite (le 2e sans If-None-Match) : une erreur, jamais « hors ligne » ; la liste gardée reste telle quelle.
    #[tokio::test]
    async fn deux_304_de_suite_rendent_une_erreur_et_gardent_la_liste() {
        let d = tempfile::tempdir().unwrap();
        garder_packs_etag(&sess(d.path()), "skyrimspecialedition", None, &ListePacksGardee { etag: Some(ETAG.into()), packs: liste(), ecartes: 0 });
        let avant = std::fs::read(fichier_packs(d.path(), "skyrimspecialedition", None)).unwrap();
        let s = MockServer::start();
        let m = s.mock(|w, t| {
            w.method(GET).path(ROUTE);
            t.status(304);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let e = packs_du_profil(&sess(d.path()), &r, "skyrimspecialedition", None).await.unwrap_err();
        assert!(matches!(e, Erreur::Serveur(ref x) if x == nr::REPONSE_ILLISIBLE), "{e:?}");
        m.assert_hits(2);
        assert_eq!(std::fs::read(fichier_packs(d.path(), "skyrimspecialedition", None)).unwrap(), avant, "ni perdue ni écrasée");
    }
}

#[cfg(test)]
mod tests_197 {
    //! Besoin 97 (contrat 1.64 § 9, Firehouse 4.160.0) : « 📦 Installer les deux » — le plan COMMUN d'un pack et du pack
    //! qu'il complète, sur les exemples écrits d'après le texte (`fixtures/nexus197/`).
    use super::*;
    use crate::nexus_packs::tests_197::*;
    use httpmock::prelude::*;

    const BASE: &str = "/api/jeux/v1/nexus/kingdomhearts2finalmix";

    fn version() -> nr::VersionJeu {
        nr::VersionJeu { boutique: Some("steam".into()), ..Default::default() }
    }

    #[tokio::test]
    async fn le_plan_commun_lit_les_deux_packs_et_garde_le_choix_de_la_personne() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin"));
            t.status(200).body(PACK_ADMIN);
        });
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille"));
            t.status(200).body(PACK_CONSEILLE);
        });
        let garde = s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin/plan")).query_param("avec", "conseille").query_param("garder", "502");
            t.status(200).body(PLAN_GARDE);
        });
        let conflit = s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin/plan")).query_param("avec", "conseille").matches(|r| !r.query_params.as_ref().is_some_and(|q| q.iter().any(|(k, _)| k == "garder")));
            t.status(200).body(PLAN_CONFLIT);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
        let (pack, base, plan) = pack_et_plan_avec(&r, "kingdomhearts2finalmix", "conseille_admin", &version(), None, Some("conseille"), &[], &|| false).await.unwrap();
        assert_eq!(base.as_ref().map(|b| b.resume.id.as_str()), Some("conseille"));
        assert!(!plan.installable);
        let vus = conflits_vus(&plan);
        assert_eq!((vus[0].noms.clone(), vus[0].mod_ids), (["HD Textures".to_string(), "Mod réservé B".to_string()], [301, 502]));
        conflit.assert_hits(1);
        // La personne garde « Mod réservé B » : le plan est relu avec `garder=502`.
        let (_, _, plan2) = pack_et_plan_avec(&r, "kingdomhearts2finalmix", "conseille_admin", &version(), None, Some("conseille"), &[502], &|| false).await.unwrap();
        assert!(plan2.installable);
        garde.assert_hits(1);
        // Les choix enregistrés d'un élément sont retrouvés par son MOD dans le pack d'où il vient (n° 3 du plan commun,
        // n° 1 du pack admin) — jamais par sa position.
        let el = elements_vus_avec(&plan2, &pack, base.as_ref(), &[], &[]);
        assert_eq!(el[3].choix, Some(vec!["0-1".to_string(), "1-0".to_string()]));
        assert_eq!(el[0].choix, None);
        // Sans le pack de base, la position aurait désigné un autre élément (aucun choix pour le n° 3).
        assert_eq!(elements_vus(&plan2, &pack, &[], &[])[3].choix, None);
    }

    #[tokio::test]
    async fn un_pack_qui_ne_complete_pas_l_autre_est_refuse_sans_demander_de_plan() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin"));
            t.status(200).body(PACK_ADMIN);
        });
        let plan = s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin/plan"));
            t.status(200).body(PLAN_CONFLIT);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
        let e = pack_et_plan_avec(&r, "kingdomhearts2finalmix", "conseille_admin", &version(), None, Some("autre"), &[], &|| false).await.unwrap_err();
        assert!(matches!(e, Erreur::Refus(ref m) if m == np::AVEC_PAS_COMPLETE), "{e:?}");
        // `garder` sans pack de base : refusé aussi.
        let e = pack_et_plan_avec(&r, "kingdomhearts2finalmix", "conseille_admin", &version(), None, None, &[502], &|| false).await.unwrap_err();
        assert!(matches!(e, Erreur::Refus(_)), "{e:?}");
        plan.assert_hits(0);
    }

    #[tokio::test]
    async fn un_plan_pour_une_autre_revision_du_pack_de_base_est_relu_puis_refuse() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin"));
            t.status(200).body(PACK_ADMIN);
        });
        let mut base = serde_json::from_str::<Value>(PACK_CONSEILLE).unwrap();
        base["pack"]["revision"] = serde_json::json!("base2rev002");
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille"));
            t.status(200).json_body(base.clone());
        });
        let plan = s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin/plan"));
            t.status(200).body(PLAN_GARDE);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
        let e = pack_et_plan_avec(&r, "kingdomhearts2finalmix", "conseille_admin", &version(), None, Some("conseille"), &[], &|| false).await.unwrap_err();
        assert!(matches!(e, Erreur::Conflit(ref m) if m == np::PACK_CHANGE), "{e:?}");
        plan.assert_hits(2);
    }

    #[tokio::test]
    async fn un_plan_simple_rendu_a_la_place_du_plan_commun_n_est_jamais_suivi() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin"));
            t.status(200).body(PACK_ADMIN);
        });
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille"));
            t.status(200).body(PACK_CONSEILLE);
        });
        // Un Firehouse qui ignore `avec` : un plan sans `avec` (et donc sans conflit).
        let mut simple = serde_json::from_str::<Value>(PLAN_GARDE).unwrap();
        simple.as_object_mut().unwrap().remove("avec");
        s.mock(|w, t| {
            w.method(GET).path(format!("{BASE}/pack/conseille_admin/plan"));
            t.status(200).json_body(simple.clone());
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800).avec_seconde(std::time::Duration::from_millis(1));
        let e = pack_et_plan_avec(&r, "kingdomhearts2finalmix", "conseille_admin", &version(), None, Some("conseille"), &[], &|| false).await.unwrap_err();
        assert!(matches!(e, Erreur::Serveur(ref m) if m == np::AVEC_PAS_PRIS), "{e:?}");
    }

    /// 0.293.0, défaut vu chez Seb (30/12) : la liste des packs de KH II gardée par une version qui ne lisait pas encore
    /// `complete` (besoin 97), avec l'ETag de Firehouse. Chaque 304 la confirmait : `complete` restait nul et « 📦
    /// Installer les deux » n'apparaissait jamais. Une liste gardée par une AUTRE version est relue en entier (jamais
    /// `If-None-Match`), puis rangée avec `complete` ; la suivante, de cette version, est revalidée par un 304.
    #[tokio::test]
    async fn une_liste_gardee_par_une_autre_version_est_relue_et_complete_n_est_plus_perdu() {
        use super::tests::sess;
        const ETAG: &str = "\"e8d91c39d2a4e33cae08e9a9\"";
        let servie = serde_json::json!({"ok": true, "packs": [
            {"id": "conseille", "nom": "Conseillé par Firehouse", "jeu": "kingdomhearts2finalmix", "auteur": {"sorte": "firehouse"},
             "partage": "famille", "revision": "d2182c7f841f", "nb_elements": 15,
             "adapte": {"boutique": "steam", "etat": "pret", "motif": null, "retires": []}, "presets_au_choix": [], "complete": null},
            {"id": "conseille_admin", "nom": "Conseillé (admins)", "jeu": "kingdomhearts2finalmix", "auteur": {"sorte": "firehouse"},
             "partage": "famille", "adulte": true, "revision": "83dcbc4fcd01", "nb_elements": 2, "complete": "conseille"}]});
        let d = tempfile::tempdir().unwrap();
        // Le fichier tel que chez Seb : l'ETag de la réponse, `complete` nul, aucune version de lecture.
        let mut vieille = np::lire_packs(&servie).unwrap().0;
        vieille[1].complete = None;
        let f = fichier_packs(d.path(), "kingdomhearts2finalmix", Some("steam"));
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, serde_json::to_vec(&serde_json::json!({"etag": ETAG, "packs": vieille, "ecartes": 0})).unwrap()).unwrap();
        let s = MockServer::start();
        let route = format!("{BASE}/packs");
        let inm = s.mock(|w, t| {
            w.method(GET).path(&route).query_param("boutique", "steam").header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let entiere = s.mock(|w, t| {
            w.method(GET).path(&route).query_param("boutique", "steam").matches(|r| !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("if-none-match"))));
            t.status(200).header("ETag", ETAG).json_body(servie.clone());
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let complete_vue = |l: &[np::PackResume]| {
            let v = serde_json::to_value(vus(l.to_vec(), None)).unwrap();
            v[1]["complete"].clone()
        };
        let lu = packs_du_profil(&sess(d.path()), &r, "kingdomhearts2finalmix", Some("steam")).await.unwrap();
        assert_eq!((inm.hits(), entiere.hits()), (0, 1), "relue en entier, sans If-None-Match");
        assert_eq!(complete_vue(&lu.packs), "conseille", "la liste rendue à l'écran");
        let gardee = packs_gardes_etag(d.path(), "kingdomhearts2finalmix", Some("steam")).unwrap();
        assert_eq!((gardee.packs[1].complete.as_deref(), gardee.etag.as_deref()), (Some("conseille"), Some(ETAG)), "la liste gardée");
        let brut: serde_json::Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!(brut["lu_par"], nr::LU_PAR);
        // La suivante (gardée par cette version) : revalidée par un 304, `complete` toujours là.
        let lu = packs_du_profil(&sess(d.path()), &r, "kingdomhearts2finalmix", Some("steam")).await.unwrap();
        assert_eq!((inm.hits(), entiere.hits()), (1, 1));
        assert_eq!(complete_vue(&lu.packs), "conseille");
        // Une version de lecture différente : relue en entier aussi.
        let mut v = brut.clone();
        v["lu_par"] = serde_json::json!("0.292.0-autre");
        std::fs::write(&f, serde_json::to_vec(&v).unwrap()).unwrap();
        packs_du_profil(&sess(d.path()), &r, "kingdomhearts2finalmix", Some("steam")).await.unwrap();
        assert_eq!((inm.hits(), entiere.hits()), (1, 2));
    }
}
