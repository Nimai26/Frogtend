//! M2c, partie visible (04/12) : parcourir et installer les mods de N'IMPORTE QUEL jeu PC servis par Firehouse (contrat
//! 1.62), branchés au cœur du commit « M2c cœur » (`nexus_relais.rs`, `mods.rs`). Le jeu de Nexus, le savoir (et la
//! version du programme du jeu), les listes (recommandés, essentiels, tous), la fiche, la vignette, la préparation de
//! l'accord chiffré, l'obtention chez Firehouse, le plan (avec les choix d'un installateur), puis la pose.
//!
//! Règles : tout se fait sous le profil OUVERT (une session remplacée n'écrit plus rien) ; une préparation ou une pose à
//! la fois par (profil, jeu) ; rien n'est téléchargé sur le PC tant que le plan n'est pas prêt (un plan arrêté : refusé,
//! `a_la_main` affiché, jamais exécuté) ; le journal ne dit que des identifiants et des nombres (domaine, mod, fichier,
//! révisions, codes) — jamais un chemin, un titre, un texte de fiche ni un jeton. L'orchestration (prérequis d'abord,
//! accords, choix) est conduite par l'interface ; chaque étape est revérifiée ici.

use super::*;
use crate::nexus_relais as nr;

/// Le dossier, dans celui du profil, où est retenu le jeu de Nexus de chaque jeu (choisi par Firehouse ou la personne).
pub(crate) const DOSSIER_JEUX_NEXUS: &str = "mods-pc";

/// La liste de tous les mods compatibles demande la version du jeu : sans elle, dit simplement.
pub const SANS_VERSION: &str =
    "Frogtend n'a pas pu lire la version de ton jeu : la liste de tous les mods compatibles n'est pas disponible. Les recommandés et les essentiels restent là.";

/// Le jeu de Nexus retenu pour un jeu (pour ce profil).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct JeuNexusGarde {
    pub domaine: String,
    #[serde(default)]
    pub nom: Option<String>,
}

fn fichier_jeu_nexus(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join(format!("{id}.json"))
}

/// Le jeu de Nexus retenu pour ce jeu et ce profil (illisible ou pas valable : `None`).
pub fn lire_jeu_nexus(dossier_profil: &std::path::Path, id: i64) -> Option<JeuNexusGarde> {
    let o = std::fs::read(fichier_jeu_nexus(dossier_profil, id)).ok()?;
    serde_json::from_slice::<JeuNexusGarde>(&o).ok().filter(|g| nr::domaine_valable(&g.domaine))
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.79 (partie A) : une fiche à PLUSIEURS jeux de Nexus (une collection). La collection recontrôlée est gardée
// pour ce profil (`mods-pc/<id>-collection.json`) : elle vient de la fiche gardée (`GET /jeu/{id}`, hors ligne aussi),
// sinon d'une demande ou d'un candidat de `/nexus/jeux` (la seule source d'un jeu Steam ou Epic, numéro négatif). Le jeu
// CHOISI par la personne est gardé à part (`mods-pc/<id>-sous-jeu.json`) : jamais deviné ; tant qu'il ne l'est pas,
// l'écran ne montre que la question. Ce choix devient aussi le jeu de Nexus retenu (`mods-pc/<id>.json`) : tout ce qui
// se range déjà par domaine (mods posés, listes et packs gardés, manifestes) suit le jeu affiché.
// ---------------------------------------------------------------------------------------------------------------

fn fichier_collection(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join(format!("{id}-collection.json"))
}

fn fichier_sous_jeu(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join(format!("{id}-sous-jeu.json"))
}

/// Une note du journal des données de Frogtend depuis un dossier de profil (`<données>/profils/<id>` → `<données>`) :
/// des identifiants et des nombres seulement.
fn journaliser_du_profil(dossier_profil: &std::path::Path, texte: &str) {
    if let Some(donnees) = dossier_profil.parent().filter(|p| p.file_name().is_some_and(|n| n == "profils")).and_then(|p| p.parent()) {
        crate::noyau::journaliser_dans(donnees, texte);
    }
}

/// La collection gardée pour ce jeu et ce profil, RECONTRÔLÉE à chaque lecture (absente, illisible ou trop grosse :
/// aucune entrée).
pub(crate) fn collection_gardee(dossier_profil: &std::path::Path, id: i64) -> nr::JeuxNexusControles {
    let v = lire_borne(&fichier_collection(dossier_profil, id), PLAFOND_PETIT_FICHIER).and_then(|o| serde_json::from_slice::<serde_json::Value>(&o).ok());
    nr::controler_jeux_nexus(v.as_ref())
}

/// Garde la collection (déjà contrôlée) pour ce profil, seulement si elle change. Une liste vide ou d'un seul jeu
/// remplace l'ancienne (rien n'est effacé) : la fiche n'est plus une collection.
fn garder_collection(s: &crate::noyau::Session, id: i64, c: &nr::JeuxNexusControles) {
    let f = fichier_collection(&s.dossier, id);
    if collection_gardee(&s.dossier, id).entrees == c.entrees || (!f.exists() && c.entrees.is_empty()) {
        return;
    }
    let texte = serde_json::to_vec(&c.entrees).unwrap_or_else(|_| b"[]".to_vec());
    if s.garder_fichier(&f, &texte).is_err() {
        journaliser_du_profil(&s.dossier, &format!("jeu {id} : collection de jeux Nexus non gardée (écriture impossible)"));
    }
}

/// Contrôle `jeux_nexus` reçu pour ce jeu, le journalise s'il ne tient pas le contrat (le numéro du jeu seul), et le
/// garde pour ce profil quand Firehouse l'a servi (absent : rien ne change).
pub(crate) fn retenir_collection_recue(s: &crate::noyau::Session, id: i64, recu: Option<&serde_json::Value>) -> Option<nr::JeuxNexusControles> {
    let recu = recu.filter(|v| !v.is_null())?;
    let c = nr::controler_jeux_nexus(Some(recu));
    if c.contrat_non_tenu {
        journaliser_du_profil(&s.dossier, &format!("jeu {id} : jeux_nexus servi hors contrat (recontrôlé : {} jeu(x) gardé(s))", c.entrees.len()));
    }
    garder_collection(s, id, &c);
    Some(c)
}

/// La collection de ce jeu pour ce profil : celle de la fiche gardée (jeu de Firehouse, numéro positif ; hors ligne
/// aussi), sinon celle gardée (une demande, un candidat de `/nexus/jeux`). Une fiche qui la porte la regarde aussi.
pub(crate) fn collection_du_jeu(s: &crate::noyau::Session, id: i64) -> nr::JeuxNexusControles {
    if id > 0 {
        let fiche = s.verrou().fiche(id).ok().flatten();
        if let Some(c) = fiche.as_ref().and_then(|f| retenir_collection_recue(s, id, f.get("jeux_nexus"))) {
            return c;
        }
    }
    collection_gardee(&s.dossier, id)
}

/// Le jeu de la collection choisi par ce profil, seulement s'il en fait (encore) partie.
pub(crate) fn sous_jeu_choisi(dossier_profil: &std::path::Path, id: i64, c: &nr::JeuxNexusControles) -> Option<String> {
    let o = lire_borne(&fichier_sous_jeu(dossier_profil, id), PLAFOND_PETIT_FICHIER)?;
    let v: serde_json::Value = serde_json::from_slice(&o).ok()?;
    v["domaine"].as_str().filter(|d| nr::domaine_valable(d) && c.contient(d)).map(String::from)
}

/// Le jeu de Nexus que suivent les mods, les trainers et l'anti-triche pour ce jeu et ce profil : pour une collection,
/// le jeu CHOISI (aucun tant qu'il ne l'est pas : jamais deviné) ; sinon celui retenu.
pub(crate) fn domaine_retenu_du_profil(dossier_profil: &std::path::Path, id: i64) -> Option<String> {
    let c = collection_gardee(dossier_profil, id);
    if c.multiple() {
        return sous_jeu_choisi(dossier_profil, id, &c);
    }
    lire_jeu_nexus(dossier_profil, id).map(|g| g.domaine)
}

/// Comme [`domaine_retenu_du_profil`], d'après la collection de la FICHE gardée aussi ([`collection_du_jeu`]) : une
/// fiche servie avec ses jeux avant toute ouverture de la page des mods n'est jamais prise pour un jeu simple. À
/// appeler sans tenir le cache (la fiche y est lue).
pub(crate) fn domaine_suivi(s: &crate::noyau::Session, id: i64) -> Option<String> {
    let c = collection_du_jeu(s, id);
    if c.multiple() {
        return sous_jeu_choisi(&s.dossier, id, &c);
    }
    lire_jeu_nexus(&s.dossier, id).map(|g| g.domaine)
}

/// Contrat 1.79 : ce que lit ce domaine vaut-il pour le JEU entier (programme rangé, version envoyée à la
/// bibliothèque) ? Oui pour une fiche à un seul jeu ; pour une collection, seulement pour le jeu principal (aucun
/// principal : jamais).
pub(crate) fn vaut_pour_le_jeu(dossier_profil: &std::path::Path, id: i64, domaine: &str) -> bool {
    let c = collection_gardee(dossier_profil, id);
    !c.multiple() || c.principal().is_some_and(|p| p.domaine == domaine)
}

/// Un jeu de Nexus proposé à la personne (Firehouse n'en est pas sûr).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CandidatPc {
    pub domaine: String,
    pub nom: String,
    pub certitude: String,
    /// Contrat 1.66 : comment Firehouse l'a trouvé (`titre`, `titre_reduit`… ; `None` : pas dit).
    #[serde(default)]
    pub par: Option<String>,
    /// Contrat 1.79 : les jeux de la collection de ce candidat, DÉJÀ contrôlés (seulement à partir de deux).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jeux_nexus: Vec<nr::EntreeCollection>,
}

/// Le jeu de Nexus d'un jeu : `pret` (domaine connu), `a_choisir` (plusieurs possibles : la personne choisit),
/// `inconnu` (Firehouse ne trouve aucun jeu de Nexus).
#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct JeuNexusVu {
    pub etat: &'static str,
    pub domaine: Option<String>,
    pub nom: Option<String>,
    pub candidats: Vec<CandidatPc>,
    /// Contrat 1.66 : le choix de la personne (un jeu Epic, parmi des candidats « moyenne ») dit à Firehouse :
    /// `proposee` ou `etablie` ; `None` : rien n'a été dit (ou l'envoi a échoué : `correspondance_motif`).
    pub correspondance: Option<String>,
    /// Contrat 1.66 : pourquoi le choix n'a pas pu être dit à Firehouse (le choix reste retenu sur ce PC).
    pub correspondance_motif: Option<String>,
    /// Contrat 1.79 : les jeux de la collection (contrôlés), seulement pour une fiche à plusieurs jeux (sinon vide).
    pub collection: Vec<nr::EntreeCollection>,
    /// Contrat 1.79 : le jeu de la collection choisi par ce profil (`None` : pas encore choisi — `a_choisir_sous_jeu`).
    pub sous_jeu: Option<String>,
    /// Contrat 1.79 : le `jeux_nexus` reçu avec le jeu choisi par Firehouse (`/nexus/jeux`), tel quel, pour le cœur
    /// seulement (jamais envoyé à l'écran).
    #[serde(skip)]
    jeux_nexus_recu: Option<serde_json::Value>,
}

impl JeuNexusVu {
    fn pret(g: JeuNexusGarde) -> Self {
        JeuNexusVu { etat: "pret", domaine: Some(g.domaine), nom: g.nom.filter(|n| !n.trim().is_empty()), ..Default::default() }
    }

    /// Contrat 1.79 : une fiche à plusieurs jeux — le jeu choisi (`pret`), sinon la question seule (`a_choisir_sous_jeu`,
    /// aucun domaine : rien n'est lu ni deviné).
    fn de_collection(c: &nr::JeuxNexusControles, sous_jeu: Option<String>) -> Self {
        let nom = sous_jeu.as_deref().and_then(|d| c.entrees.iter().find(|e| e.domaine == d)).map(|e| e.sous_titre_fr.clone()).filter(|n| !n.is_empty());
        JeuNexusVu {
            etat: if sous_jeu.is_some() { "pret" } else { "a_choisir_sous_jeu" },
            domaine: sous_jeu.clone(),
            nom,
            collection: c.entrees.clone(),
            sous_jeu,
            ..Default::default()
        }
    }
}

/// Contrat 1.79 : retient le jeu de la collection choisi par la personne (il doit en faire partie et être prêt chez
/// Firehouse) : gardé à part, et devenu le jeu de Nexus retenu pour ce profil.
fn retenir_sous_jeu(s: &crate::noyau::Session, id: i64, c: &nr::JeuxNexusControles, domaine: &str) -> Resultat<JeuNexusVu> {
    let e = c.entrees.iter().find(|e| e.domaine == domaine).ok_or_else(|| Erreur::Refus("Ce jeu ne fait pas partie de la collection : rien n'est retenu.".into()))?;
    if e.etat != "pret" {
        return Err(Erreur::Refus("Firehouse prépare encore ce jeu : il ne peut pas encore être choisi.".into()));
    }
    let disque = || Erreur::Disque("Le choix n'a pas pu être gardé.".into());
    s.garder_fichier(&fichier_sous_jeu(&s.dossier, id), &serde_json::to_vec(&serde_json::json!({ "domaine": domaine })).map_err(|_| disque())?)?;
    let g = JeuNexusGarde { domaine: domaine.to_string(), nom: Some(e.sous_titre_fr.clone()).filter(|n| !n.is_empty()) };
    s.garder_fichier(&fichier_jeu_nexus(&s.dossier, id), &serde_json::to_vec(&g).map_err(|_| disque())?)?;
    Ok(JeuNexusVu::de_collection(c, Some(domaine.to_string())))
}

/// Contrat 1.66 : la boutique d'un jeu installé, telle que le contrat la nomme (liste fermée) ; `None` : un jeu de
/// Firehouse, importé, ou d'une boutique hors de la liste (alors les réponses de 1.65, inchangées).
pub(crate) fn boutique_nexus(j: &crate::jeux_pc::JeuPc) -> Option<String> {
    let b = j.installation.as_ref()?.boutique.as_ref()?.source.trim().to_ascii_lowercase();
    nr::boutique_du_contrat(&b).then_some(b)
}

/// Contrat 1.66 : les candidats « moyenne » proposés à la personne pour ce jeu (le dernier `a_choisir`), gardés dans le
/// dossier du profil : seul un domaine qui en fait partie est dit à Firehouse après son choix.
fn fichier_candidats(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join(format!("{id}-candidats.json"))
}

fn candidats_proposes(dossier_profil: &std::path::Path, id: i64) -> Vec<CandidatPc> {
    lire_borne(&fichier_candidats(dossier_profil, id), PLAFOND_PETIT_FICHIER).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

/// L1 : le plafond de lecture des petits fichiers 1.66 du profil (candidats, parties du savoir) : au-delà, rien n'est lu.
pub(crate) const PLAFOND_PETIT_FICHIER: u64 = 64 * 1024;

/// L1 : un fichier lu seulement s'il ne dépasse pas `plafond` octets (`None` : absent, illisible ou trop gros).
fn lire_borne(f: &std::path::Path, plafond: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut o = Vec::new();
    std::fs::File::open(f).ok()?.take(plafond + 1).read_to_end(&mut o).ok()?;
    (o.len() as u64 <= plafond).then_some(o)
}

/// Contrat 1.66 : le choix de la personne, à dire à Firehouse ? Seulement pour un jeu EPIC, et seulement si le domaine
/// choisi était l'un des candidats de certitude « moyenne » proposés (jamais une certitude haute, jamais un domaine venu
/// d'ailleurs). Rend le corps à envoyer.
pub fn correspondance_a_dire(j: &crate::jeux_pc::JeuPc, domaine: &str, proposes: &[CandidatPc], ids_epic: Option<(String, String)>) -> Option<nr::CorpsCorrespondance> {
    let b = j.installation.as_ref()?.boutique.as_ref()?;
    // C6 : la clé sans ses blancs, comme partout ailleurs.
    if !b.source.trim().eq_ignore_ascii_case("epic") || !crate::boutiques::id_epic_sur(b.cle.trim()) {
        return None;
    }
    proposes.iter().find(|c| c.domaine == domaine && c.certitude.trim().eq_ignore_ascii_case("moyenne"))?;
    let (epic_namespace, epic_item) = ids_epic.map_or((None, None), |(n, i)| (Some(n), Some(i)));
    Some(nr::CorpsCorrespondance { boutique: "epic".into(), id: b.cle.trim().to_string(), domaine: domaine.to_string(), epic_namespace, epic_item })
}

/// Contrat 1.66 : la réponse du choix dit à Firehouse, gardée dans le dossier du profil seulement (aucun cache commun).
fn fichier_correspondance(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join(format!("{id}-correspondance.json"))
}

/// Contrat 1.66 : le dossier des parties que dit le savoir de ce jeu (chemin à jetons), gardé pour ce profil.
fn fichier_parties_savoir(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join(format!("{id}-parties.json"))
}

/// Contrat 1.66 : retient (pour ce profil) le dossier des parties que dit le savoir lu ; un savoir qui n'en dit plus
/// rien remplace l'ancien par `null` (seulement s'il y en avait un). Lu par l'abri AVANT une pose ou un retrait de mod
/// (marche hors ligne). Un échec d'écriture ne bloque rien, mais il est journalisé (L4 : le jeu seul, jamais un chemin).
///
/// L5 : le chemin est écrit sur la racine `jeu` du savoir (`installation.dossier`) ; l'abri, lui, résout `<dossier du
/// jeu>` sur `dossier_des_parties` : [`aligner_sur_dossier_des_parties`] fait le pont à la lecture.
pub(crate) fn retenir_parties_du_savoir(noyau: &Noyau, s: &crate::noyau::Session, id: i64, savoir: &nr::SavoirNexus) {
    let f = fichier_parties_savoir(&s.dossier, id);
    let ecrit = match crate::mods::chemin_parties_du_savoir(savoir) {
        Some(c) => s.garder_fichier(&f, &serde_json::to_vec(&serde_json::json!({ "chemin": c })).unwrap_or_default()).is_ok(),
        None if f.exists() => s.garder_fichier(&f, b"null").is_ok(),
        None => true,
    };
    if !ecrit {
        noyau.journaliser(&format!("jeu {id} : dossier des parties du savoir non retenu"));
    }
}

/// L5 : `<dossier du jeu>` du savoir vaut `installation.dossier` (la racine `jeu` des mods) ; l'abri le résout sur
/// `dossier_des_parties`, qui peut être un sous-dossier « enveloppe » de l'installation. Le même endroit, réécrit pour
/// l'abri : le morceau d'enveloppe retiré du début du chemin (casse près). Un chemin qui n'est pas sous l'enveloppe, ou
/// un dossier des parties hors de l'installation : `None` (jamais deviné). Les autres jetons passent tels quels.
pub(crate) fn aligner_sur_dossier_des_parties(chemin: &str, installation: &std::path::Path, dossier_parties: &std::path::Path) -> Option<String> {
    const JEU: &str = "<dossier du jeu>\\";
    let Some(reste) = chemin.strip_prefix(JEU) else { return Some(chemin.to_string()) };
    let enveloppe = dossier_parties.strip_prefix(installation).ok()?;
    let mut morceaux: Vec<&str> = reste.split('\\').collect();
    for e in enveloppe.components() {
        let e = e.as_os_str().to_str()?;
        if morceaux.len() < 2 || !morceaux[0].eq_ignore_ascii_case(e) {
            return None;
        }
        morceaux.remove(0);
    }
    Some(format!("{JEU}{}", morceaux.join("\\")))
}

/// Contrat 1.66 : l'emplacement de parties que le savoir a dit pour ce jeu et ce profil (`None` : rien de retenu). L1 : le
/// fichier est relu avec un plafond, et le chemin revérifié (la seule forme que [`retenir_parties_du_savoir`] écrit).
pub(crate) fn parties_du_savoir_retenues(dossier_profil: &std::path::Path, id: i64) -> Option<crate::emplacements_parties::EmplacementPartie> {
    let o = lire_borne(&fichier_parties_savoir(dossier_profil, id), PLAFOND_PETIT_FICHIER)?;
    let v: serde_json::Value = serde_json::from_slice(&o).ok()?;
    let chemin = v["chemin"].as_str().filter(|c| crate::mods::chemin_parties_sur(c))?;
    Some(crate::emplacements_parties::EmplacementPartie {
        chemin: chemin.to_string(),
        nature: "dossier".into(),
        os: "Windows".into(),
        origine: "firehouse".into(),
        source: Some("savoir".into()),
        ..Default::default()
    })
}

/// Le jeu de Nexus d'un jeu, dans l'ordre : celui retenu pour ce profil (sauf `changer`), celui de la dernière
/// reconnaissance des anciens mods (M2b), sinon celui que Firehouse donne avec une certitude HAUTE ; sinon les jeux
/// proposés (la personne choisit, jamais Frogtend). Rend aussi ce qu'il faut retenir (`Some` : à écrire).
pub async fn trouver_jeu_nexus(
    relais: &nr::Relais<'_>,
    j: &crate::jeux_pc::JeuPc,
    retenu: Option<JeuNexusGarde>,
    anciens: Option<JeuNexusGarde>,
    changer: bool,
) -> Resultat<(JeuNexusVu, Option<JeuNexusGarde>)> {
    if !changer {
        if let Some(g) = retenu.filter(|g| nr::domaine_valable(&g.domaine)) {
            return Ok((JeuNexusVu::pret(g), None));
        }
        if let Some(g) = anciens.filter(|g| nr::domaine_valable(&g.domaine)) {
            return Ok((JeuNexusVu::pret(g.clone()), Some(g)));
        }
    }
    match jeu_nexus_de(relais, j).await? {
        (Some(x), _) => {
            let g = JeuNexusGarde { domaine: x.domaine, nom: Some(x.nom).filter(|n| !n.trim().is_empty()) };
            // Contrat 1.79 : un candidat de collection porte ses jeux ; le cœur les garde (`jeu_nexus_pour`).
            Ok((JeuNexusVu { jeux_nexus_recu: x.jeux_nexus, ..JeuNexusVu::pret(g.clone()) }, Some(g)))
        }
        (None, l) if l.is_empty() => Ok((JeuNexusVu { etat: "inconnu", ..Default::default() }, None)),
        (None, l) => Ok((
            JeuNexusVu {
                etat: "a_choisir",
                candidats: l
                    .into_iter()
                    .map(|c| {
                        // Contrat 1.79 : la collection d'un candidat, contrôlée tout de suite (gardée seulement à partir de deux).
                        let jn = nr::controler_jeux_nexus(c.jeux_nexus.as_ref());
                        CandidatPc { domaine: c.domaine, nom: c.nom, certitude: c.certitude, par: c.par, jeux_nexus: if jn.multiple() { jn.entrees } else { Vec::new() } }
                    })
                    .collect(),
                ..Default::default()
            },
            None,
        )),
    }
}

/// 🧩 Le jeu de Nexus Mods d'un jeu du PC, pour le profil ouvert. `domaine` : celui choisi par la personne parmi ceux
/// proposés (retenu pour ce profil) ; `changer` : redemandé à Firehouse.
#[tauri::command]
pub async fn mods_pc_jeu_nexus(noyau: State<'_, Noyau>, id: i64, domaine: Option<String>, nom: Option<String>, changer: Option<bool>, dire_a_firehouse: Option<bool>) -> Resultat<JeuNexusVu> {
    jeu_nexus_pour(&noyau, id, domaine, nom, changer, dire_a_firehouse.unwrap_or(false)).await
}

/// Le cœur de [`mods_pc_jeu_nexus`] (testé sans l'application). C4 : `dire_a_firehouse` — le domaine vient du CHOIX de la
/// personne parmi les candidats proposés (seul cas où il peut être dit à Firehouse) ; jamais pour un domaine proposé par
/// une demande ni retenu autrement.
pub(crate) async fn jeu_nexus_pour(noyau: &Noyau, id: i64, domaine: Option<String>, nom: Option<String>, changer: Option<bool>, dire_a_firehouse: bool) -> Resultat<JeuNexusVu> {
    jeu_nexus_pour_avec(noyau, id, domaine, nom, changer, dire_a_firehouse, &nr::GARDE).await
}

/// Comme [`jeu_nexus_pour`], avec la garde du relais donnée (tests : une garde à part, jamais la garde commune).
pub(crate) async fn jeu_nexus_pour_avec(
    noyau: &Noyau,
    id: i64,
    domaine: Option<String>,
    nom: Option<String>,
    changer: Option<bool>,
    dire_a_firehouse: bool,
    garde: &std::sync::Mutex<nr::Garde>,
) -> Resultat<JeuNexusVu> {
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    let fichier = fichier_jeu_nexus(&s.dossier, id);
    // Contrat 1.79 : la collection de la fiche (gardée, hors ligne aussi) ; pour une fiche à plusieurs jeux, ni les
    // anciens mods (rangés par jeu seul), ni Firehouse ne choisissent : la personne choisit le sien.
    let collection = collection_du_jeu(&s, id);
    if let Some(d) = domaine.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()) {
        if !nr::domaine_valable(&d) {
            return Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()));
        }
        // Un jeu de la collection : c'est le choix du jeu à modifier (jamais dit à Firehouse).
        if collection.multiple() {
            let vu = retenir_sous_jeu(&s, id, &collection, &d)?;
            noyau.journaliser(&format!("jeu {id} : jeu {d} de la collection choisi"));
            return Ok(vu);
        }
        let g = JeuNexusGarde { domaine: d, nom: nom.map(|n| n.trim().to_string()).filter(|n| !n.is_empty() && n.len() <= 200) };
        // Contrat 1.79 : un candidat de collection choisi parmi ceux proposés : sa collection est gardée, puis la
        // question du jeu à modifier est posée (rien deviné ; le choix du candidat est dit à Firehouse comme avant).
        let jeux_du_candidat = candidats_proposes(&s.dossier, id).into_iter().find(|c| c.domaine == g.domaine).map(|c| c.jeux_nexus).unwrap_or_default();
        let du_candidat = Some(nr::controler_jeux_nexus(serde_json::to_value(&jeux_du_candidat).ok().as_ref())).filter(|c| c.multiple());
        s.garder_fichier(&fichier, &serde_json::to_vec(&g).map_err(|_| Erreur::Disque("Le choix n'a pas pu être gardé.".into()))?)?;
        let mut vu = match &du_candidat {
            Some(c) => {
                garder_collection(&s, id, c);
                JeuNexusVu::de_collection(c, None)
            }
            None => JeuNexusVu::pret(g.clone()),
        };
        // Contrat 1.66 : un jeu Epic dont le jeu de Nexus a été CHOISI par la personne parmi des candidats « moyenne » :
        // son choix est dit à Firehouse, UNE fois (jamais rejoué ; un échec ne défait pas le choix gardé ici).
        let proposes = if dire_a_firehouse { candidats_proposes(&s.dossier, id) } else { Vec::new() };
        if let Some(mut corps) = correspondance_a_dire(&j, &g.domaine, &proposes, None) {
            let relais = nr::Relais::avec(client_relais(&s)?, garde, nr::maintenant_unix);
            // C5 : la garde (quota, 504 récent) refuse sur place : rien ne part, les candidats restent (un nouveau choix
            // pourra être dit plus tard).
            if let Err(e) = relais.garde_permet() {
                noyau.journaliser(&format!("jeu {id} : choix du jeu de Nexus {} non dit à Firehouse (garde)", g.domaine));
                vu.correspondance_motif = Some(e.to_string());
                return Ok(vu);
            }
            // L'espace et l'article Epic, lus sur ce PC seulement quand il y a quelque chose à dire.
            if let Some((n, i)) = super::ids_epic_du_pc(&corps.id).await {
                (corps.epic_namespace, corps.epic_item) = (Some(n), Some(i));
            }
            let r = relais.correspondance(&corps).await;
            // Ces candidats ont servi : un nouveau clic ne renvoie rien (il faudra un nouveau « à choisir »).
            let _ = s.garder_fichier(&fichier_candidats(&s.dossier, id), b"[]");
            match r {
                Ok(etat) => {
                    if s.est_perimee() {
                        return Err(Erreur::Perimee("Le profil a changé.".into()));
                    }
                    noyau.journaliser(&format!("jeu {id} : choix du jeu de Nexus {} dit à Firehouse ({etat})", g.domaine));
                    let _ = s.garder_fichier(&fichier_correspondance(&s.dossier, id), &serde_json::to_vec(&serde_json::json!({ "domaine": g.domaine, "etat": etat })).unwrap_or_default());
                    vu.correspondance = Some(etat);
                }
                // C3 : un jeton révoqué ne laisse pas l'écran sur « à choisir » : le choix est gardé ici (`pret`), la
                // phrase du jeton révoqué est dite à côté.
                Err(e @ Erreur::Perimee(_)) => return Err(e),
                Err(e) => {
                    noyau.journaliser(&format!("jeu {id} : choix du jeu de Nexus {} non dit à Firehouse", g.domaine));
                    vu.correspondance_motif = Some(e.to_string());
                }
            }
        }
        return Ok(vu);
    }
    if collection.multiple() {
        // Le choix gardé (s'il fait encore partie de la collection), sinon la question seule. Rien n'est demandé à
        // Firehouse : la collection suffit (hors ligne aussi).
        return Ok(JeuNexusVu::de_collection(&collection, sous_jeu_choisi(&s.dossier, id, &collection)));
    }
    let retenu = lire_jeu_nexus(&s.dossier, id);
    let anciens = crate::mods_anciens::lire_cache(&s.dossier, id).map(|a| JeuNexusGarde { domaine: a.domaine, nom: a.nom_jeu });
    let relais = nr::Relais::avec(client_relais(&s)?, garde, nr::maintenant_unix);
    let changer = changer.unwrap_or(false);
    // Contrat 1.79 : un jeu Steam ou Epic (sans fiche) dont le jeu de Nexus était déjà retenu avant 1.79, ou trouvé par
    // les anciens mods, n'aurait jamais demandé `/nexus/jeux` : Firehouse est interrogé UNE fois pour apprendre s'il
    // s'agit d'une collection (le fichier de collection, même vide, note que c'est fait). Une collection l'emporte
    // sur le retenu et les anciens (rien deviné : la question est posée). Un échec (hors ligne…) : réessayé plus tard.
    if id < 0 && !changer && !fichier_collection(&s.dossier, id).exists() && (retenu.is_some() || anciens.is_some()) {
        if let Ok((haute, candidats)) = jeu_nexus_de(&relais, &j).await {
            if s.est_perimee() {
                return Err(Erreur::Perimee("Le profil a changé.".into()));
            }
            let suivi = retenu.as_ref().or(anciens.as_ref()).map(|g| g.domaine.clone());
            let recu = match haute {
                Some(x) => x.jeux_nexus,
                // Plusieurs candidats : seulement la collection de celui qui était suivi.
                None => candidats.into_iter().find(|c| Some(&c.domaine) == suivi.as_ref()).and_then(|c| c.jeux_nexus),
            };
            if let Some(c) = retenir_collection_recue(&s, id, recu.as_ref()).filter(|c| c.multiple()) {
                noyau.journaliser(&format!("jeu {id} : collection de {} jeux Nexus apprise", c.entrees.len()));
                return Ok(JeuNexusVu::de_collection(&c, sous_jeu_choisi(&s.dossier, id, &c)));
            }
            if !fichier_collection(&s.dossier, id).exists() {
                let _ = s.garder_fichier(&fichier_collection(&s.dossier, id), b"[]");
            }
        }
    }
    let (mut vu, a_retenir) = trouver_jeu_nexus(&relais, &j, retenu, anciens, changer).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    if let Some(g) = a_retenir {
        s.garder_fichier(&fichier, &serde_json::to_vec(&g).map_err(|_| Erreur::Disque("Le choix n'a pas pu être gardé.".into()))?)?;
    }
    // Contrat 1.79 : le jeu choisi par Firehouse est un candidat de collection (jeu Steam ou Epic sans fiche) : sa
    // collection est gardée, et la question du jeu à modifier est posée (rien deviné).
    if let Some(c) = retenir_collection_recue(&s, id, vu.jeux_nexus_recu.take().as_ref()).filter(|c| c.multiple()) {
        return Ok(JeuNexusVu::de_collection(&c, sous_jeu_choisi(&s.dossier, id, &c)));
    }
    // Contrat 1.66 : les candidats proposés, gardés pour ce profil (seul un choix parmi eux est dit à Firehouse).
    let fc = fichier_candidats(&s.dossier, id);
    if vu.etat == "a_choisir" {
        let _ = s.garder_fichier(&fc, &serde_json::to_vec(&vu.candidats).unwrap_or_default());
    } else if fc.exists() {
        let _ = s.garder_fichier(&fc, b"[]");
    }
    Ok(vu)
}

/// Ce que l'écran sait du savoir d'un jeu.
#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct SavoirVu {
    /// `valide`, `verifie` (vérifié automatiquement par Firehouse : comme `valide`), `a_confirmer` (préparé par l'IA,
    /// pas encore relu : à dire), `inconnu` (Firehouse ne sait pas encore
    /// poser les mods de ce jeu), ou un autre état reçu (traité comme inconnu).
    pub etat: String,
    /// Le savoir est utilisable par Firehouse mais Frogtend ne sait pas le suivre (format d'activation inconnu…) : le
    /// motif, dit à l'écran ; aucun mod ne se pose.
    pub refus: Option<String>,
    /// La version du programme du jeu (`ProductVersion`, telle quelle), envoyée SEULE en `version_exe` ; `None` : pas de
    /// programme dans le savoir, ou illisible (la liste de tous les mods n'est alors pas demandée).
    pub version_exe: Option<String>,
    /// Ce que retirer un mod peut faire aux parties (dit avant chaque accord).
    pub sauvegardes: Option<String>,
    /// M2d (4.42.3) : la phrase de Firehouse à montrer TELLE QUELLE avant la pose et en tête des mods du jeu (`None` :
    /// rien à dire).
    pub avertissement_pose: Option<String>,
    /// M3b (contrat 1.63 § 6) : qui pose les mods de ce jeu — `frogtend` (absent ou `null`) ou `fluffy` (Frogtend les
    /// dépose chez Fluffy Mod Manager, la personne les y active) ; un autre : `refus`.
    pub gestionnaire: String,
    /// Contrat 1.66 : la boutique demandée (celle du jeu installé ; `None` : la réponse de 1.65).
    pub boutique: Option<String>,
    /// Contrat 1.66 : les boutiques dont Firehouse connaît déjà le savoir (`boutiques` de la réponse, liste fermée).
    pub boutiques: Vec<String>,
    /// Contrat 1.66 (U1) : le savoir est `inconnu` pour la BOUTIQUE de ce jeu (Firehouse a dit un motif) : l'écran le dit
    /// avec NOTRE phrase ([`nr::phrase_savoir_boutique`]) ; le motif brut de Firehouse n'est jamais envoyé à l'écran.
    pub boutique_inconnue: bool,
    /// Contrat 1.66 (C1) : Firehouse est trop ancien pour la boutique de ce jeu (il ignore `?boutique=`).
    pub trop_ancien: bool,
    /// Contrat 1.66 (U2) : le nom court des chargeurs que Frogtend ne sait pas installer (« SKSE64 »), dits dans
    /// l'accord de pose ; jamais leur note brute.
    pub chargeurs_hors_frogtend: Vec<String>,
    /// Contrat 1.67 : la phrase de Firehouse quand le jeu a un anti-triche (`present`), montrée en permanence en tête de
    /// la page Mods du jeu ; `None` : aucun, inconnu, clé absente ou savoir non servi.
    pub anti_triche_texte: Option<String>,
}

impl SavoirVu {
    pub fn utilisable(&self) -> bool {
        nr::ETATS_SAVOIR_UTILISABLES.contains(&self.etat.as_str()) && self.refus.is_none()
    }

    /// Pourquoi rien ne se pose : le refus de Frogtend, sinon « Firehouse ne sait pas encore… » (pour la version de la
    /// boutique de ce jeu, contrat 1.66 : notre phrase, jamais le motif brut).
    pub fn motif_sans_pose(&self) -> String {
        if let Some(r) = &self.refus {
            return r.clone();
        }
        match self.phrase_boutique() {
            Some(p) => format!("{p} Rien n'est installé."),
            None => "Firehouse ne sait pas encore poser les mods de ce jeu : rien n'est installé.".into(),
        }
    }

    /// Contrat 1.66 : la phrase d'un savoir inconnu POUR LA BOUTIQUE de ce jeu (Firehouse trop ancien, ou savoir pas
    /// encore établi pour elle) ; `None` : un autre cas.
    pub fn phrase_boutique(&self) -> Option<String> {
        let b = self.boutique.as_deref()?;
        if self.trop_ancien {
            return Some(format!("{}.", nr::MOTIF_TROP_ANCIEN));
        }
        self.boutique_inconnue.then(|| nr::phrase_savoir_boutique(b, &self.boutiques))
    }
}

/// Le savoir lu et revérifié, et la version du programme du jeu lue sur le disque (`racines` : `None` = jeu pas
/// installé ici, aucune version). Contrat 1.66 : `boutique` (celle du jeu installé, [`boutique_nexus`]) demande le savoir
/// de CETTE boutique ; `None` : la réponse de 1.65 (un jeu sans boutique, comme avant).
pub async fn lire_savoir(relais: &nr::Relais<'_>, domaine: &str, racines: Option<crate::mods::Racines>, boutique: Option<&str>) -> Resultat<(nr::SavoirNexus, SavoirVu)> {
    let s = relais.savoir(domaine, boutique).await?;
    vu_du_savoir(s, racines, boutique).await
}

/// Comme [`lire_savoir`], pour un savoir déjà reçu (CL-a : celui de la même ouverture, [`savoir_de_l_ouverture`]).
pub async fn vu_du_savoir(s: nr::SavoirNexus, racines: Option<crate::mods::Racines>, boutique: Option<&str>) -> Resultat<(nr::SavoirNexus, SavoirVu)> {
    let mut vu = SavoirVu {
        etat: s.etat.clone(),
        sauvegardes: s.sauvegardes.clone().filter(|t| !t.trim().is_empty()),
        avertissement_pose: s.avertissement(),
        gestionnaire: if matches!(crate::mods::gestionnaire_du_savoir(&s), Ok(crate::mods::Gestionnaire::Fluffy)) { "fluffy".into() } else { "frogtend".into() },
        boutique: boutique.map(String::from),
        boutiques: s.boutiques.iter().filter(|b| nr::boutique_du_contrat(b)).take(8).cloned().collect(),
        boutique_inconnue: boutique.is_some() && !s.utilisable() && s.motif_inconnu().is_some(),
        trop_ancien: boutique.is_some() && !s.utilisable() && s.motif.as_deref() == Some(nr::MOTIF_TROP_ANCIEN) && s.boutique.as_deref() == boutique,
        chargeurs_hors_frogtend: s.chargeurs_hors_frogtend(),
        anti_triche_texte: s.anti_triche_servi().filter(|a| a.etat == nr::EtatAntiTriche::Present).and_then(|a| a.texte.clone()),
        ..Default::default()
    };
    if !s.utilisable() {
        return Ok((s, vu));
    }
    // La version d'abord : même un savoir que Frogtend ne sait pas suivre laisse PARCOURIR tous les mods.
    if let Some(r) = racines {
        let s2 = s.clone();
        vu.version_exe = tauri::async_runtime::spawn_blocking(move || crate::mods::version_exe_du_savoir(&s2, &r)).await.ok().flatten();
    }
    if let Err(e) = crate::mods::verifier_savoir(&s) {
        vu.refus = Some(e.to_string());
    }
    // M3a + M3b (contrat 1.63) : un jeu dont les mods passent par un gestionnaire que Frogtend ne suit pas (OpenKH, ou
    // inconnu) : Frogtend ne les pose pas ; Fluffy est suivi (dépôt de l'archive, activation à la main).
    if vu.refus.is_none() {
        if let Err(e) = crate::mods::verifier_gestionnaire(&s, false) {
            vu.refus = Some(e.to_string());
        }
    }
    Ok((s, vu))
}

/// Contrat 1.67 : l'anti-triche du savoir `domaine` (de la boutique `boutique`, comme le reste du savoir), seulement
/// s'il est SERVI (`Ok(None)` sinon). Une erreur de lecture (hors ligne, jeton refusé, garde, réponse illisible) est
/// RENDUE : l'écran la traite comme « rien de su » (sauf 401), la pose la remonte telle quelle.
pub(crate) async fn anti_triche_lu(relais: &nr::Relais<'_>, domaine: &str, boutique: Option<&str>) -> Resultat<Option<nr::AntiTriche>> {
    Ok(relais.savoir(domaine, boutique).await?.anti_triche_servi().cloned())
}

/// Contrat 1.67 : l'anti-triche du jeu `id` d'après le savoir du jeu de Nexus RETENU pour ce profil (`Ok(None)` : aucun
/// jeu retenu, ou mode simulé). Jamais gardé (règle de Frogtend : un verdict d'anti-triche périmé pourrait laisser poser
/// un mod sur un jeu protégé) : relu à chaque fois, dans la session (le jeton) du profil actif.
pub(crate) async fn anti_triche_du_jeu(noyau: &Noyau, id: i64) -> Resultat<Option<nr::AntiTriche>> {
    anti_triche_du_domaine(noyau, id, None, false).await
}

/// CL-a (18/12) : le savoir d'un jeu de Nexus, gardé en MÉMOIRE seulement, [`SAVOIR_DUREE`] au plus, par profil et par
/// jeton — pour que l'ÉCRAN d'une même ouverture (« 📚 Trouver des mods » : `mods_pc_savoir` ; bandeau anti-triche :
/// `mods_risque`) ne le demande pas deux fois. ⚠ Règle de Frogtend (pas une clause du contrat ; voir « Jamais gardé »
/// d'[`anti_triche_du_jeu`]) : l'anti-triche du savoir ne se garde JAMAIS durablement. Cette mémoire n'est ni sur le
/// disque, ni longue (quelques secondes : la même ouverture), ni lue par la POSE, Cheat Engine ou les packs, qui relisent
/// toujours le savoir chez Firehouse. ZR1-f2 : au-delà de ces secondes, l'écran relit le savoir avec l'ETag de
/// [`SAVOIRS_ETAG`] (en mémoire, 1 h au plus) : le savoir gardé n'est rendu qu'après un 304 de Firehouse, c'est-à-dire
/// quand Firehouse vient de dire qu'il n'a pas changé.
static SAVOIRS_COURTS: crate::memoire_courte::MemoireCourte<nr::SavoirNexus> = crate::memoire_courte::MemoireCourte::nouvelle();
const SAVOIR_DUREE: std::time::Duration = std::time::Duration::from_secs(15);

/// Le savoir de `domaine` (de `boutique`) pour l'écran de cette ouverture : celui reçu il y a moins de [`SAVOIR_DUREE`]
/// par CETTE session, sinon relu.
///
/// ZR1-f2 (contrat 1.75) : relu avec l'ETag du dernier savoir reçu par l'ÉCRAN ([`SAVOIRS_ETAG`], en mémoire seulement) ;
/// un 304 accepté rend ce savoir-là (Firehouse vient de dire qu'il n'a pas changé).
pub(crate) async fn savoir_de_l_ouverture(s: &crate::noyau::Session, relais: &nr::Relais<'_>, domaine: &str, boutique: Option<&str>) -> Resultat<nr::SavoirNexus> {
    let cle = format!("savoir:{domaine}@{}", boutique.unwrap_or(""));
    let place = crate::memoire_courte::place_de_session(s);
    SAVOIRS_COURTS.obtenir(&place, &cle, SAVOIR_DUREE, || !s.est_perimee(), || savoir_revalide(&place, &cle, || s.est_perimee(), relais, domaine, boutique)).await
}

/// ZR1-f2 (contrat 1.75) : l'ETag du savoir lu par l'ÉCRAN et ce savoir, par profil et par jeton (`place_de_session`),
/// en MÉMOIRE seulement (jamais sur le disque, [`SAVOIR_ETAG_DUREE`] au plus). Ni la POSE, ni Cheat Engine, ni les packs
/// ne le lisent : ils relisent toujours le savoir en entier ([`nr::Relais::savoir`], jamais `If-None-Match`).
static SAVOIRS_ETAG: crate::memoire_courte::MemoireEtag<nr::SavoirNexus> = crate::memoire_courte::MemoireEtag::nouvelle();
const SAVOIR_ETAG_DUREE: std::time::Duration = std::time::Duration::from_secs(3600);

/// ZR1-f2 : oublie les ETag de savoir gardés pour ce dossier de profil (tous ses jetons). Appelé par le noyau quand la
/// session est remplacée (`installer_session` : ouverture, changement de jeton, reconnexion, fermeture).
pub(crate) fn oublier_savoirs_etag(dossier_profil: &std::path::Path) {
    SAVOIRS_ETAG.oublier_sous(dossier_profil);
}

/// Tests : un ETag de savoir est-il gardé pour cette place et cette clé ?
#[cfg(test)]
pub(crate) fn savoir_etag_garde(place: &std::path::Path, cle: &str) -> bool {
    SAVOIRS_ETAG.lire(place, cle, SAVOIR_ETAG_DUREE).is_some()
}

/// Tests : range un ETag de savoir (comme le ferait une lecture de l'écran).
#[cfg(test)]
pub(crate) fn ranger_savoir_etag(place: &std::path::Path, cle: &str, etag: &str) {
    SAVOIRS_ETAG.ranger(place, cle, etag, &nr::SavoirNexus::default());
}

/// Le savoir revalidé par l'ETag gardé pour `place`/`cle` ; l'ETag reçu est rangé (sauf session remplacée), ou l'ancien
/// oublié quand la réponse n'en porte pas de valable ou que la lecture échoue.
pub(crate) async fn savoir_revalide(place: &std::path::Path, cle: &str, perimee: impl Fn() -> bool, relais: &nr::Relais<'_>, domaine: &str, boutique: Option<&str>) -> Resultat<nr::SavoirNexus> {
    let gardee = SAVOIRS_ETAG.lire(place, cle, SAVOIR_ETAG_DUREE);
    match relais.savoir_si(domaine, boutique, gardee.as_ref().map(|(e, v)| (e.as_str(), v))).await {
        Ok(r) => {
            match (&r.etag, perimee()) {
                (Some(e), false) => SAVOIRS_ETAG.ranger(place, cle, e, &r.valeur),
                _ => SAVOIRS_ETAG.oublier(place, cle),
            }
            Ok(r.valeur)
        }
        Err(e) => {
            SAVOIRS_ETAG.oublier(place, cle);
            Err(e)
        }
    }
}

/// Comme [`anti_triche_du_jeu`], mais d'après le savoir du domaine `domaine` quand il est donné (celui qui sera POSÉ :
/// l'écran dit alors ce que la pose dira, Seb 08/12). `ecran` : pour l'écran seulement (`mods_risque`), le savoir de la
/// même ouverture est repris ([`savoir_de_l_ouverture`], quelques secondes) ; sinon il est toujours relu.
pub(crate) async fn anti_triche_du_domaine(noyau: &Noyau, id: i64, domaine: Option<&str>, ecran: bool) -> Resultat<Option<nr::AntiTriche>> {
    let s = noyau.session().await?;
    let domaine = match domaine {
        Some(d) => d.to_string(),
        // Contrat 1.79 : pour une collection, le jeu CHOISI (aucun tant qu'il ne l'est pas).
        None => match domaine_suivi(&s, id) {
            Some(d) => d,
            None => return Ok(None),
        },
    };
    let j = noyau.jeu_visible(id).await?;
    let Ok(client) = client_relais(&s) else { return Ok(None) };
    let relais = nr::Relais::nouveau(client);
    let boutique = boutique_nexus(&j);
    let a = if ecran {
        savoir_de_l_ouverture(&s, &relais, &domaine, boutique.as_deref()).await.map(|x| x.anti_triche_servi().cloned())
    } else {
        anti_triche_lu(&relais, &domaine, boutique.as_deref()).await
    };
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    a
}

/// La version du programme lue pour (profil, jeu, domaine) : la liste de TOUS les mods et le plan la reprennent sans
/// relire le savoir à chaque page. Remplie par `mods_pc_savoir`. Contrat 1.79 : rangée PAR DOMAINE (les jeux d'une
/// collection ont chacun leur programme). Celle du JEU (fiche à un seul jeu, ou jeu principal d'une collection) — la
/// seule envoyée à la bibliothèque — se décide À LA LECTURE ([`vaut_pour_le_jeu`] : la collection a pu changer depuis) ;
/// plusieurs candidates : la dernière lue (`ordre`).
#[derive(Debug, Clone)]
struct VersionLue {
    version: Option<String>,
    ordre: u64,
}

static ORDRE_VERSIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

type CleVersion = (std::path::PathBuf, i64, String);
static VERSIONS: std::sync::Mutex<std::collections::BTreeMap<CleVersion, VersionLue>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

pub(crate) fn retenir_version(dossier_profil: &std::path::Path, id: i64, domaine: &str, v: Option<String>) {
    // Une seule version « du jeu » : à la lecture, la dernière lue parmi celles qui valent alors pour le jeu (un autre
    // jeu de Nexus retenu depuis passe devant l'ancienne ; celles des autres jeux d'une collection restent à eux).
    let mut l = VERSIONS.lock().unwrap_or_else(|e| e.into_inner());
    let ordre = ORDRE_VERSIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    l.insert((dossier_profil.to_path_buf(), id, domaine.to_string()), VersionLue { version: v, ordre });
}

/// Les versions lues de CE profil qui valent pour le jeu, recalculées maintenant (la dernière lue par jeu). Le verrou
/// des versions est rendu avant de relire les collections.
fn versions_du_jeu(dossier_profil: &std::path::Path, seul: Option<i64>) -> std::collections::BTreeMap<i64, Option<String>> {
    let lues: Vec<(i64, String, VersionLue)> = VERSIONS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|((d, i, _), _)| d == dossier_profil && seul.is_none_or(|s| s == *i))
        .map(|((_, i, x), e)| (*i, x.clone(), e.clone()))
        .collect();
    let mut r: std::collections::BTreeMap<i64, (u64, Option<String>)> = Default::default();
    for (i, x, e) in lues {
        if vaut_pour_le_jeu(dossier_profil, i, &x) && r.get(&i).is_none_or(|(o, _)| *o < e.ordre) {
            r.insert(i, (e.ordre, e.version));
        }
    }
    r.into_iter().map(|(i, (_, v))| (i, v)).collect()
}

/// La version lue « du jeu » pour CE profil (fiche à un seul jeu, ou jeu principal d'une collection) : `None` si
/// aucune n'a été lue ; `Some(None)` : lue, mais illisible.
fn version_du_jeu_lue(dossier_profil: &std::path::Path, id: i64) -> Option<Option<String>> {
    versions_du_jeu(dossier_profil, Some(id)).remove(&id)
}

/// Contrat 1.65 (bibliothèque PC) : les versions de programme DÉJÀ lues pour les jeux de CE profil (id du jeu →
/// version), sans rien relire ; vide tant que les Mods PC n'ont rien lu depuis le démarrage. Contrat 1.79 : pour une
/// collection, seulement celle du jeu principal.
pub(crate) fn versions_retenues(dossier_profil: &std::path::Path) -> std::collections::BTreeMap<i64, String> {
    versions_du_jeu(dossier_profil, None).into_iter().filter_map(|(id, v)| v.map(|v| (id, v))).collect()
}

/// ZR1-f1 (version durable, corrige Skyrim SE) : le fichier, dans le dossier du PROFIL, des programmes de jeu résolus
/// par les Mods PC (`savoir.exe`) : id du jeu du PC → `{racine, chemin}` RELATIFS. Jamais la version (relue sur le
/// programme à chaque fois : elle change avec les mises à jour du jeu).
pub const FICHIER_EXES: &str = "programmes-des-jeux.json";
/// Au-delà, le fichier n'est pas le nôtre (jamais lu en entier).
const TAILLE_MAX_EXES: u64 = 1024 * 1024;

/// Un programme de jeu rangé : sa racine (`jeu`, `documents_my_games`) et son chemin sous elle.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExeRetenu {
    pub racine: String,
    pub chemin: String,
}

/// Les programmes rangés pour CE profil (absent, illisible ou trop gros : aucun).
pub fn exes_retenus(dossier_profil: &std::path::Path) -> std::collections::BTreeMap<i64, ExeRetenu> {
    let f = dossier_profil.join(FICHIER_EXES);
    if std::fs::metadata(&f).map(|m| !m.is_file() || m.len() > TAILLE_MAX_EXES).unwrap_or(true) {
        return Default::default();
    }
    std::fs::read(&f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

/// Range le programme résolu d'un jeu pour CE profil (réécrit seulement s'il change ; par un provisoire neuf, puis
/// renommé). Un chemin qui n'est pas sûr, ou sous `appdata_local`, n'est jamais rangé (`Ok(false)`). Rend vrai si le
/// fichier a été réécrit ; `Err` : l'écriture a échoué.
pub fn retenir_exe(dossier_profil: &std::path::Path, id: i64, racine: &str, chemin: &str) -> std::io::Result<bool> {
    if racine == crate::mods::RACINE_APPDATA_LOCAL || crate::decompression::chemin_sur(chemin).as_deref() != Some(chemin) || !chemin.to_ascii_lowercase().ends_with(".exe") {
        return Ok(false);
    }
    static VERROU: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _v = VERROU.lock().unwrap_or_else(|e| e.into_inner());
    let mut l = exes_retenus(dossier_profil);
    let e = ExeRetenu { racine: racine.into(), chemin: chemin.into() };
    if l.get(&id) == Some(&e) {
        return Ok(false);
    }
    l.insert(id, e);
    let texte = serde_json::to_vec_pretty(&l).map_err(std::io::Error::other)?;
    std::fs::create_dir_all(dossier_profil)?;
    crate::options_lancement::ecrire_par_provisoire(&dossier_profil.join(FICHIER_EXES), &texte)?;
    Ok(true)
}

/// Range le programme d'un savoir DÈS qu'il est lu (relecture lancement ZR1-f1, I1 : même si sa version n'a pas pu être
/// lue tout de suite ; elle sera relue sur lui plus tard). Un échec d'écriture est noté au journal des données de
/// Frogtend (`<données>/profils/<id>` → `<données>`), avec le numéro du jeu seulement. Contrat 1.79 : le programme d'UN
/// jeu par fiche — pour une collection, seulement celui du savoir du jeu principal (`domaine`, celui du savoir lu).
pub(crate) fn retenir_exe_du_savoir(dossier_profil: &std::path::Path, id: i64, domaine: &str, s: &nr::SavoirNexus) {
    if !vaut_pour_le_jeu(dossier_profil, id, domaine) {
        return;
    }
    let Some((racine, chemin)) = crate::mods::exe_relatif_du_savoir(s) else { return };
    if retenir_exe(dossier_profil, id, &racine, &chemin).is_err() {
        journaliser_du_profil(dossier_profil, &format!("jeu {id} : programme du jeu non rangé (écriture impossible)"));
    }
}

/// ZR1-f1 : la version du programme d'un jeu de CE profil, relue sur le programme rangé (chemin revérifié), sinon celle
/// lue par les Mods PC depuis le démarrage ; `None` : inconnue. Lit le disque : hors du fil de l'interface.
pub fn version_durable(dossier_profil: &std::path::Path, j: &crate::jeux_pc::JeuPc) -> Option<String> {
    let lue = exes_retenus(dossier_profil).get(&j.id).cloned().and_then(|e| {
        let r = racines_du_jeu(j)?;
        crate::mods::version_par_exe(&r, &e.racine, &e.chemin, &crate::mods::version_produit)
    });
    lue.or_else(|| version_du_jeu_lue(dossier_profil, j.id).flatten())
}

fn version_retenue(dossier_profil: &std::path::Path, id: i64, domaine: &str) -> Option<Option<String>> {
    VERSIONS.lock().unwrap_or_else(|e| e.into_inner()).get(&(dossier_profil.to_path_buf(), id, domaine.to_string())).map(|e| e.version.clone())
}

/// Les racines d'un jeu installé sur ce PC (pas un jeu d'émulateur), sinon `None`.
pub(crate) fn racines_du_jeu(j: &crate::jeux_pc::JeuPc) -> Option<crate::mods::Racines> {
    let i = j.installation.as_ref().filter(|i| i.fichier_du_jeu.is_none())?;
    let d = std::path::PathBuf::from(&i.dossier);
    d.is_dir().then(|| crate::mods::Racines::du_systeme(&d))
}

/// La version du jeu pour ce domaine : retenue, sinon relue (savoir + programme).
pub(crate) async fn version_du_jeu(s: &crate::noyau::Session, relais: &nr::Relais<'_>, j: &crate::jeux_pc::JeuPc, domaine: &str) -> Resultat<Option<String>> {
    if let Some(v) = version_retenue(&s.dossier, j.id, domaine) {
        return Ok(v);
    }
    let (savoir, vu) = lire_savoir(relais, domaine, racines_du_jeu(j), boutique_nexus(j).as_deref()).await?;
    retenir_version(&s.dossier, j.id, domaine, vu.version_exe.clone());
    retenir_exe_du_savoir(&s.dossier, j.id, domaine, &savoir);
    Ok(vu.version_exe)
}

pub(crate) fn verifier_domaine_pc(domaine: &str) -> Resultat<()> {
    if !nr::domaine_valable(domaine) {
        return Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()));
    }
    Ok(())
}

/// C2 : pourquoi la liste de TOUS les mods n'est pas disponible : la boutique du jeu pas encore connue de Firehouse (notre
/// phrase), sinon la version du jeu illisible ([`SANS_VERSION`]).
pub fn sans_version_pour(vu: &SavoirVu) -> String {
    match vu.phrase_boutique() {
        Some(p) => format!("{p} La liste de tous les mods compatibles n'est donc pas disponible ; les recommandés et les essentiels restent là."),
        None => SANS_VERSION.into(),
    }
}

/// 🧩 Ce que Firehouse sait des mods de ce jeu (savoir revérifié) et la version de son programme.
#[tauri::command]
pub async fn mods_pc_savoir(app: AppHandle, noyau: State<'_, Noyau>, id: i64, domaine: String) -> Resultat<SavoirVu> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    // CL-a : le savoir de la même ouverture (le bandeau anti-triche le lit aussi), jamais gardé au-delà de quelques
    // secondes ni sur le disque (voir `SAVOIRS_COURTS`).
    let boutique = boutique_nexus(&j);
    let lu = savoir_de_l_ouverture(&s, &relais, &domaine, boutique.as_deref()).await?;
    let (savoir_lu, vu) = vu_du_savoir(lu, racines_du_jeu(&j), boutique.as_deref()).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    retenir_version(&s.dossier, id, &domaine, vu.version_exe.clone());
    retenir_exe_du_savoir(&s.dossier, id, &domaine, &savoir_lu);
    // U1 : le motif brut de Firehouse n'est ni montré ni journalisé (le journal ne dit que des identifiants) : le jeu, le
    // domaine et la boutique seulement.
    if vu.boutique_inconnue {
        noyau.journaliser(&format!("jeu {id} : savoir {domaine} inconnu pour la boutique {}{}", vu.boutique.as_deref().unwrap_or("?"), if vu.trop_ancien { " (Firehouse trop ancien)" } else { "" }));
    }
    // Contrat 1.66 : le dossier des parties dit par le savoir, retenu pour l'abri avant une pose ou un retrait.
    retenir_parties_du_savoir(&noyau, &s, id, &savoir_lu);
    // M3a : les retours de pose restés dans la file (hors ligne) repartent, en fond.
    envoyer_retours_en_fond(&app, &s);
    Ok(vu)
}

/// 🧩 Une page d'une liste de mods : `recommandes`, `essentiels`, `populaires`, `tendances`, `recherche` (avec `q`), ou
/// `tous` (les mods pour la version du jeu, avec leur compatibilité ; `q` et `tri` permis). `count` ≤ 50. La même page de
/// `tous` relue trop tôt pendant des vérifications : refusée par le cœur (au plus une fois toutes les 30 s). `categorie`
/// (contrat 1.70 § 1, facultative, pour toutes les listes) : une clé de la liste fermée (`nr::CATEGORIES_MODS`), sinon
/// refusée sur place ; absente ou vide : aucun filtre.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_liste(noyau: State<'_, Noyau>, id: i64, domaine: String, liste: String, offset: u64, count: u64, q: Option<String>, tri: Option<String>, categorie: Option<String>) -> Resultat<nr::ListeTous> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let boutique = boutique_nexus(&j);
    // ZR1-f2 (contrat 1.75) : l'ETag et la première page gardés pour la MÊME clé que celle écrite plus bas
    // ([`cle_de_page`]), pour revalider la page (304).
    let gardee = |version: Option<&str>| -> Option<(String, nr::ListeTous)> {
        let cle = cle_de_page(&liste, offset, q.as_deref(), count, tri.as_deref(), categorie.as_deref(), boutique.as_deref(), version)?;
        lire_premiere_page_etag(&s.dossier, &domaine, &cle)
    };
    let lu = async {
        let (l, version) = if liste == "tous" {
            let v = match version_du_jeu(&s, &relais, &j, &domaine).await? {
                Some(v) => v,
                // C2 : sans version parce que le savoir est inconnu pour la boutique de ce jeu : on dit CELA, pas « version
                // illisible » (le savoir est relu seulement dans ce cas, pour la phrase).
                None if boutique_nexus(&j).is_some() => {
                    let (_, vu) = lire_savoir(&relais, &domaine, None, boutique_nexus(&j).as_deref()).await?;
                    return Err(Erreur::Refus(sans_version_pour(&vu)));
                }
                None => return Err(Erreur::Refus(SANS_VERSION.into())),
            };
            let g = gardee(Some(&v));
            let g = g.as_ref().map(|(e, l)| (e.as_str(), l));
            (relais.mods_tous_si(&domaine, offset, count, &nr::VersionJeu { boutique: None, affichee: None, exe: Some(v.clone()) }, q.as_deref(), tri.as_deref(), categorie.as_deref(), g).await?, Some(v))
        } else {
            let g = gardee(None);
            let g = g.as_ref().map(|(e, l)| (e.as_str(), l));
            (relais.mods_liste_si(&domaine, &liste, offset, count, q.as_deref(), tri.as_deref(), categorie.as_deref(), g).await?, None)
        };
        Ok::<_, Erreur>((l, version))
    }
    .await;
    // La version de la clé : celle de la page reçue, sinon (échec) celle déjà retenue ; « tous » sans version connue n'a
    // pas de clé (rien de gardé sous une version devinée).
    let version = match &lu {
        Ok((_, v)) => v.clone(),
        Err(_) if liste == "tous" => version_retenue(&s.dossier, id, &domaine).flatten(),
        Err(_) => None,
    };
    let cle = cle_de_page(&liste, offset, q.as_deref(), count, tri.as_deref(), categorie.as_deref(), boutique.as_deref(), version.as_deref());
    suite_de_la_page(&s, &domaine, cle.as_ref(), lu.map(|(l, _)| (l.valeur, l.etag)))
}

/// La clé d'une PREMIÈRE page (pur) : l'offset 0, jamais une recherche (`q`), et, pour « tous », une version connue
/// (rien n'est gardé sous une version devinée) ; sinon `None` (rien de gardé, rien de revalidé). La même fonction donne
/// la clé lue (revalidation, page montrée d'abord) et la clé écrite.
#[allow(clippy::too_many_arguments)]
pub(crate) fn cle_de_page<'a>(liste: &'a str, offset: u64, q: Option<&str>, count: u64, tri: Option<&'a str>, categorie: Option<&'a str>, boutique: Option<&'a str>, version: Option<&'a str>) -> Option<CleListe<'a>> {
    let premiere = offset == 0 && q.map(str::trim).unwrap_or("").is_empty() && (liste != "tous" || version.is_some());
    premiere.then_some(CleListe { liste, count, tri, categorie, boutique, version_exe: if liste == "tous" { version } else { None } })
}

/// Lot CL (18/12) : ce que devient une page lue. Reçue : jamais rendue à une session remplacée (un autre profil) ; la
/// PREMIÈRE page (`cle`, jamais une recherche) est gardée pour ce profil, pour s'afficher tout de suite à la prochaine
/// ouverture (un disque plein n'empêche pas de la rendre ; une session remplacée n'écrit rien : `garder_fichier`).
/// Refusée : un 401 (jeton refusé) ou un 404 (jeu inconnu ou caché à ce jeton) EFFACE la première page gardée — elle ne
/// sera plus jamais montrée ; une réponse reçue mais inutilisable (illisible, Nexus coupé…) devient
/// [`Erreur::Inutilisable`] : l'interface ne la prend jamais pour « hors ligne » ([`nr::panne_passagere`]). Le reste
/// (réseau, 5xx, quota 429…) est rendu tel quel et ne touche pas à la page gardée.
/// ZR1-f2 (contrat 1.75) : la page reçue vient avec l'ETag à ranger à côté d'elle (`None` : aucun, l'ancien ETag de
/// cette page est effacé avec elle).
pub(crate) fn suite_de_la_page(s: &crate::noyau::Session, domaine: &str, cle: Option<&CleListe>, lu: Resultat<(nr::ListeTous, Option<String>)>) -> Resultat<nr::ListeTous> {
    match lu {
        Ok((l, etag)) => {
            if s.est_perimee() {
                return Err(Erreur::Perimee("Le profil a changé.".into()));
            }
            if let Some(c) = cle {
                garder_premiere_page(s, domaine, c, &l, maintenant_ms(), etag.as_deref());
            }
            Ok(l)
        }
        Err(e) => {
            if let (Some(c), Erreur::JetonRefuse(_) | Erreur::Introuvable(_)) = (cle, &e) {
                let _ = std::fs::remove_file(fichier_liste_gardee(&s.dossier, domaine, c));
            }
            Err(match e {
                Erreur::Serveur(m) if !nr::panne_passagere(&Erreur::Serveur(m.clone())) => Erreur::Inutilisable(m),
                e => e,
            })
        }
    }
}

// --- CL-b (18/12) : les PREMIÈRES pages des listes de mods, gardées PAR PROFIL ---------------------------------------
// `<profil>/mods-pc/listes/<domaine>/<empreinte de la clé>.json` = `{garde_le_ms, liste}` (la page telle que l'interface
// l'a reçue). Seulement l'offset 0, jamais une recherche (`q`) ; la clé porte la liste, la taille de page, le tri, la
// catégorie, la boutique de la copie et, pour « tous », la version du programme (une autre version = une autre clé).
// Écrit seulement par la session qui a reçu la page (`garder_fichier` refuse une session remplacée), lu seulement par
// le profil ouvert (`meme_profil`) : jamais ce qu'une personne a reçu n'est montré à une autre (un jeton admin peut
// recevoir des mods adultes). Le SAVOIR (anti-triche compris) n'y est jamais : il est toujours relu.

/// Au-delà, une page gardée n'est ni écrite ni lue (une page de 50 mods pèse quelques dizaines de Ko).
const LISTE_GARDEE_MAX: usize = 4 * 1024 * 1024;

/// Ce qui distingue une première page d'une autre.
pub(crate) struct CleListe<'a> {
    pub liste: &'a str,
    pub count: u64,
    pub tri: Option<&'a str>,
    pub categorie: Option<&'a str>,
    pub boutique: Option<&'a str>,
    pub version_exe: Option<&'a str>,
}

pub(crate) fn maintenant_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Le fichier de la première page `cle` de `domaine` pour ce profil (le nom n'est qu'une empreinte : rien de ce qui
/// vient de l'interface n'entre dans le chemin, sauf le domaine déjà vérifié).
pub(crate) fn fichier_liste_gardee(dossier_profil: &std::path::Path, domaine: &str, cle: &CleListe) -> std::path::PathBuf {
    use sha2::Digest;
    let texte = serde_json::json!([cle.liste, cle.count, cle.tri, cle.categorie, cle.boutique, cle.version_exe]).to_string();
    let e: String = sha2::Sha256::digest(texte.as_bytes()).iter().take(16).map(|o| format!("{o:02x}")).collect();
    dossier_profil.join("mods-pc").join("listes").join(domaine).join(format!("{e}.json"))
}

/// Une première page gardée, telle que l'interface la reçoit.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ListeGardee {
    pub liste: serde_json::Value,
    /// Quand elle a été reçue (millisecondes depuis 1970) : l'écran dit « liste du JJ/MM à HHhMM ».
    pub garde_le_ms: u64,
}

/// ZR1-f2 (contrat 1.75) : la première page et son ETag (`{garde_le_ms, liste, etag}`) ; un ETag pas valable
/// ([`nr::etag_valable`]) n'est jamais écrit.
pub(crate) fn garder_premiere_page(s: &crate::noyau::Session, domaine: &str, cle: &CleListe, l: &nr::ListeTous, garde_le_ms: u64, etag: Option<&str>) {
    let Ok(liste) = serde_json::to_value(l) else { return };
    let etag = etag.filter(|e| nr::etag_valable(e));
    let Ok(octets) = serde_json::to_vec(&serde_json::json!({ "garde_le_ms": garde_le_ms, "liste": liste, "etag": etag, "lu_par": nr::LU_PAR })) else { return };
    if octets.len() > LISTE_GARDEE_MAX {
        return;
    }
    let _ = s.garder_fichier(&fichier_liste_gardee(&s.dossier, domaine, cle), &octets);
}

/// La première page gardée (absente, trop grosse ou illisible : `None`).
pub(crate) fn lire_premiere_page(dossier_profil: &std::path::Path, domaine: &str, cle: &CleListe) -> Option<ListeGardee> {
    lire_page_et_etag(dossier_profil, domaine, cle).map(|(g, _)| g)
}

/// Le fichier de la première page, lu UNE fois : la page (telle que l'interface la reçoit) et son ETag s'il est valable.
fn lire_page_et_etag(dossier_profil: &std::path::Path, domaine: &str, cle: &CleListe) -> Option<(ListeGardee, Option<String>)> {
    let f = fichier_liste_gardee(dossier_profil, domaine, cle);
    if std::fs::metadata(&f).ok()?.len() as usize > LISTE_GARDEE_MAX {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&f).ok()?).ok()?;
    let liste = v.get("liste")?.clone();
    // Seulement une page complète (des mods en liste) : jamais un morceau pris pour une liste.
    if !liste.get("mods").is_some_and(|m| m.is_array()) {
        return None;
    }
    // 0.293.0 : un ETag rangé par une autre version de Frogtend n'est pas renvoyé (la page est relue en entier).
    let etag = nr::etag_de_ce_programme(v.get("etag").and_then(|e| e.as_str()).map(String::from), v.get("lu_par").and_then(|e| e.as_str()));
    Some((ListeGardee { liste, garde_le_ms: v.get("garde_le_ms")?.as_u64()? }, etag))
}

/// ZR1-f2 (contrat 1.75) : l'ETag et la première page gardés, relue comme une page reçue, pour revalider la page. `None` :
/// rien de gardé, pas d'ETag (une page d'avant ZR1-f2), un ETag pas valable, ou une page illisible — alors la page est
/// relue en entier, sans `If-None-Match`.
pub(crate) fn lire_premiere_page_etag(dossier_profil: &std::path::Path, domaine: &str, cle: &CleListe) -> Option<(String, nr::ListeTous)> {
    let (g, etag) = lire_page_et_etag(dossier_profil, domaine, cle)?;
    Some((etag?, serde_json::from_value(g.liste).ok()?))
}

/// 🧩 CL-b : la PREMIÈRE page gardée pour ce profil (rien n'est demandé à Firehouse), à montrer tout de suite pendant
/// que `mods_pc_liste` la relit. `None` : rien de gardé, ou (« tous ») la version du programme pas encore lue depuis
/// le démarrage (le savoir la donne). `profil` : celui pour qui l'interface la demande (un autre profil ouvert : refusé).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_liste_gardee(noyau: State<'_, Noyau>, id: i64, domaine: String, liste: String, count: u64, tri: Option<String>, categorie: Option<String>, profil: Option<String>) -> Resultat<Option<ListeGardee>> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let version = if liste == "tous" {
        match version_retenue(&s.dossier, id, &domaine) {
            Some(Some(v)) => Some(v),
            _ => return Ok(None),
        }
    } else {
        None
    };
    let boutique = boutique_nexus(&j);
    let Some(cle) = cle_de_page(&liste, 0, None, count, tri.as_deref(), categorie.as_deref(), boutique.as_deref(), version.as_deref()) else { return Ok(None) };
    let g = lire_premiere_page(&s.dossier, &domaine, &cle);
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    Ok(g)
}

/// 🧩 La fiche française d'un mod (`None` : inconnu). `profil` : celui pour qui l'interface la demande (refusé si le
/// profil ouvert n'est plus celui-là : jamais une fiche rangée sous un autre profil).
#[tauri::command]
pub async fn mods_pc_fiche(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_id: u64, profil: Option<String>) -> Resultat<Option<nr::FicheNexus>> {
    verifier_domaine_pc(&domaine)?;
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    profil_attendu(&s, &profil)?;
    let f = nr::Relais::nouveau(client_relais(&s)?).fiche(&domaine, mod_id).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    Ok(f)
}

/// MS1 (Seb 13/12 : plus jamais « mod 42731 ») : le nom d'un mod tel que Firehouse le sert (route 2 du contrat 1.54) —
/// espaces resserrés, 200 caractères au plus ; `None` : mod inconnu ou caché à ce profil, ou nom vide.
pub fn nom_du_mod(m: Option<&nr::ModNexus>) -> Option<String> {
    let n = m?.nom.split_whitespace().collect::<Vec<_>>().join(" ");
    (!n.is_empty()).then(|| n.chars().take(200).collect())
}

/// 🧩 MS1 : le NOM d'un mod de Nexus (un prérequis que ni la fiche ni les listes n'ont nommé), par la route 2 du contrat
/// 1.54 (`GET /nexus/{jeu}/mod/{id}?prerequis=1`, déjà lue par la reconnaissance des anciens mods). `None` : inconnu ou
/// caché à ce profil (404, aussi un mod adulte pour un non-admin). Une simple lecture, sans accord ; l'interface garde
/// la réponse par profil et tolère une erreur (hors ligne : un repli sans numéro).
#[tauri::command]
pub async fn mods_pc_nom_mod(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_id: u64, profil: Option<String>) -> Resultat<Option<String>> {
    verifier_domaine_pc(&domaine)?;
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    profil_attendu(&s, &profil)?;
    let m = nr::Relais::nouveau(client_relais(&s)?).mod_nexus(&domaine, mod_id).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    Ok(nom_du_mod(m.as_ref()))
}

/// Une adresse de vignette (`/<domaine>/<mod_id>/<empreinte>`) → ses trois parties, revérifiées.
pub fn lire_chemin_vignette(chemin: &str) -> Option<(String, u64, String)> {
    let mut p = chemin.trim_matches('/').split('/');
    let (d, m, e) = (p.next()?, p.next()?, p.next()?);
    if p.next().is_some() || !nr::domaine_valable(d) || !nr::empreinte_valable(e) || m.is_empty() || m.len() > 12 || !m.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((d.to_string(), m.parse().ok()?, e.to_string()))
}

/// La largeur de vignette demandée, ramenée à une largeur servie (160, 320 ou 640).
pub fn largeur_vignette(l: Option<u32>) -> u32 {
    match l {
        Some(x) if x <= 160 => 160,
        Some(x) if x > 320 => 640,
        _ => 320,
    }
}

/// `vignette.localhost/<domaine>/<mod_id>/<empreinte>?largeur=N` : la vignette d'un mod pour le profil OUVERT, gardée
/// dans SON dossier sous l'empreinte (contrat 1.62 § 4 ter) ; jamais une adresse de Nexus. `None` : pas d'image (404
/// neutre, mode simulé, session remplacée).
pub async fn vignette(noyau: &Noyau, chemin: &str, largeur: Option<u32>) -> Resultat<Option<Vec<u8>>> {
    let Some((domaine, mod_id, empreinte)) = lire_chemin_vignette(chemin) else { return Ok(None) };
    let s = noyau.session().await?;
    let crate::source::Source::Firehouse(c) = &s.source else { return Ok(None) };
    let route = format!("{}/nexus/{domaine}/mod/{mod_id}/image", crate::firehouse::PREFIXE);
    let f = nr::Relais::nouveau(c).image_mod(&domaine, mod_id, &route, &empreinte, largeur_vignette(largeur), &s.dossier).await?;
    if s.est_perimee() {
        return Ok(None);
    }
    Ok(f.and_then(|f| std::fs::read(f).ok()))
}

/// Le fichier principal le plus récent d'un mod (route 1.54 `fichiers`) : `principal`, sinon la catégorie `main` ; le
/// plus récent déposé, puis le plus grand numéro.
pub fn fichier_principal(f: &nr::FichiersMod) -> Option<&nr::FichierRelais> {
    let principaux: Vec<&nr::FichierRelais> = f.fichiers.iter().filter(|x| x.principal).collect();
    let l = if principaux.is_empty() { f.fichiers.iter().filter(|x| x.categorie.as_deref() == Some("main")).collect() } else { principaux };
    l.into_iter().max_by_key(|x| (x.depose_le.as_deref().and_then(nr::iso_vers_unix).unwrap_or(0), x.file_id))
}

/// Un fichier de mod dit avant l'accord (jamais son nom de fichier technique : seulement le nom donné par l'auteur).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct FichierVu {
    pub file_id: u64,
    pub nom: String,
    pub version: Option<String>,
    /// En octets (`None` : inconnue).
    pub taille: Option<u64>,
}

impl FichierVu {
    pub(crate) fn de(f: &nr::FichierRelais) -> Self {
        FichierVu { file_id: f.file_id, nom: f.nom.clone(), version: f.version.clone(), taille: f.taille_octets }
    }
}

/// Un prérequis lu dans la fiche, dit avant l'accord.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PrerequisVu {
    pub mod_id: u64,
    pub nom: String,
    pub essentiel: bool,
    /// Déjà posé par Frogtend dans ce jeu : rien à ajouter.
    pub deja_pose: bool,
    /// Le fichier qui sera ajouté d'office (`None` : déjà posé, ou pas de fichier principal — dit).
    pub fichier: Option<FichierVu>,
}

/// Ce que dit l'accord chiffré, avant tout téléchargement.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Preparation {
    pub fichier: FichierVu,
    pub prerequis: Vec<PrerequisVu>,
    /// Les prérequis hors de Nexus (DLC, outils externes) : leurs noms, à installer par la personne.
    pub autres_prerequis: Vec<String>,
    /// Le savoir est préparé par l'IA, pas encore relu par un admin.
    pub a_confirmer: bool,
    pub sauvegardes: Option<String>,
    pub version_exe: Option<String>,
    /// M2d (4.42.3) : l'avertissement de pose du savoir, montré tel quel dans l'accord.
    pub avertissement_pose: Option<String>,
    /// Contrat 1.66 : les notes des chargeurs du savoir (ex. « prendre le build marqué Epic Games Store »), dites sobrement.
    pub chargeurs_hors_frogtend: Vec<String>,
    /// M3a (contrat 1.63) : les prérequis de la fiche qui sont des OUTILS du registre (portée `jeu`), ajoutés d'office
    /// (le plan dira s'ils sont vraiment exigés) ; ils ne sont plus dans `prerequis`.
    pub outils: Vec<OutilVu>,
    /// M3a (réponse de Firehouse du 04/12) : les avertissements du plan, lus dès le plan `a_obtenir` (avant toute
    /// préparation chez Firehouse) pour entrer dans ce premier accord ; vide si le plan n'en dit pas (ou n'est pas lu).
    pub avertissements: Vec<AvertissementVu>,
    /// M3b : les gestes à la main du plan (lus dès son état `a_obtenir`, comme ses avertissements) : dits AVANT le oui dans
    /// ce premier accord ; vide si le plan n'en dit pas (une forme inconnue : vide ici, l'arrêt viendra du plan prêt).
    pub a_la_main: Vec<String>,
    /// M3b : `frogtend` ou `fluffy` (le savoir du jeu).
    pub gestionnaire: String,
    /// M3c : le mod est un PRESET ReShade (plan prêt, ou `preset_reshade` d'un plan arrêté).
    pub preset: bool,
    /// M3c : tous les outils exigés sont connus dès ce premier accord (plan prêt, ou `outils_attendus` servi et tous
    /// dans le registre) ; sinon l'écran ne dit pas « En tout ».
    pub outils_connus: bool,
    /// M3c : la place du mod décompressé (plan prêt), en octets.
    pub place_mod: Option<u64>,
    /// MS3a : le plan lu avant le oui refuse le mod (`refuse`, `inconnu`, `boutique_inconnue`, `a_la_main`, un prérequis
    /// requis refusé, un plan illisible…) : la phrase à dire, SANS bouton d'accord (rien n'est préparé chez Firehouse).
    pub refus: Option<String>,
    /// MS3a (contrat 1.70) : ce que le plan lu dit en plus (prérequis attendus, parties, durée, octets).
    #[serde(flatten)]
    pub p170: Vu170,
}

/// MS3a : un prérequis attendu, tel que l'écran le lit (`deja_pose` : déjà posé par Frogtend dans ce jeu).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PrerequisAttenduVu {
    #[serde(flatten)]
    pub p: nr::PrerequisAttendu,
    pub deja_pose: bool,
}

/// MS3a : ce que l'écran lit des clés du contrat 1.70 d'un mod seul (toutes facultatives : absentes = comme avant).
#[derive(Serialize, Debug, Clone, Default, PartialEq)]
pub struct Vu170 {
    /// `None` : pas servi (la liste de la fiche vaut) ; sinon elle REMPLACE celle de la fiche.
    pub prerequis_attendus: Option<Vec<PrerequisAttenduVu>>,
    /// `None` : on ne sait pas (`null`) ou pas servi — l'écran garde alors sa phrase prudente.
    pub touche_parties: Option<bool>,
    pub touche_parties_motif: Option<String>,
    /// En secondes.
    pub duree_s: Option<nr::DureeEstimee>,
    pub octets_a_transferer: Option<u64>,
    pub octets_prerequis: Option<u64>,
}

impl Vu170 {
    /// D'après le plan lu (`poses` : les mods de ce domaine déjà posés par Frogtend dans ce jeu).
    pub fn de(p: &nr::Plan170, poses: &[u64]) -> Self {
        Vu170 {
            prerequis_attendus: p.prerequis_attendus.as_ref().map(|l| {
                l.iter().map(|x| PrerequisAttenduVu { deja_pose: x.mod_id.is_some_and(|m| poses.contains(&m)), p: x.clone() }).collect()
            }),
            touche_parties: p.touche_parties.flatten(),
            touche_parties_motif: p.touche_parties_motif.clone(),
            duree_s: p.duree_estimee_s.clone(),
            octets_a_transferer: p.octets_a_transferer,
            octets_prerequis: p.octets_prerequis,
        }
    }
}

/// MS3a : les clés 1.70 d'une réponse du plan (prête, à choisir ou arrêtée) ; une autre réponse : aucune.
pub fn plan170_de(r: &nr::ReponsePlan) -> Option<&nr::Plan170> {
    match r {
        nr::ReponsePlan::Pret(p) | nr::ReponsePlan::AChoisir(p) => Some(&p.p170),
        nr::ReponsePlan::Arret { p170, .. } => Some(p170),
        _ => None,
    }
}

/// MS3a : le plan lu AVANT le oui refuse-t-il le mod ? Une LISTE BLANCHE (relecture des experts, 14/12) : seuls passent
/// un plan prêt, un FOMOD à choisir (des choix, sans nouvel `obtenir`) et un `a_obtenir` (Firehouse n'a pas encore le
/// fichier). Tout autre arrêt, même d'un état encore inconnu de Frogtend, est dit avec sa phrase (`refuse`, `inconnu`,
/// `a_la_main` avec ses gestes, `boutique_inconnue`…) ; un 409 ou un choix invalide avant le oui : [`PLAN_NON_VERIFIE`].
/// Puis un prérequis REQUIS refusé (contrat 1.70 § 2.1, par son nom).
pub fn refus_avant_le_oui(r: &nr::ReponsePlan) -> Option<String> {
    match r {
        nr::ReponsePlan::Pret(_) | nr::ReponsePlan::AChoisir(_) => {}
        nr::ReponsePlan::Arret { etat, effets_absents, .. } if etat == "a_obtenir" && effets_absents.is_empty() => {}
        nr::ReponsePlan::Arret { etat, motif, texte, effets_absents, .. } => {
            return Some(nr::message_arret(etat, motif.as_deref(), texte.as_deref(), effets_absents));
        }
        nr::ReponsePlan::ChoixInvalide(_) | nr::ReponsePlan::PlanChange { .. } => return Some(PLAN_NON_VERIFIE.into()),
    }
    let x = plan170_de(r)?.requis_refuse()?;
    let nom = crate::mods::nom_ou_autre_mod(x.nom.as_deref());
    Some(match &x.motif {
        Some(m) => format!("Ce mod a besoin de {nom}, qui ne peut pas être posé : {m} Rien n'est téléchargé."),
        None => format!("Ce mod a besoin de {nom}, qui ne peut pas être posé : rien n'est téléchargé."),
    })
}

/// MS3a : la phrase d'un plan qui n'a pas pu être lu avant le oui (jamais un accord sans lui).
pub const PLAN_NON_VERIFIE: &str = "Firehouse n'a pas pu vérifier ce mod : rien n'est téléchargé. Réessaie dans un moment.";

/// MS3a (Firehouse 4.100.1) : le plan répond 504 `nexus_indisponible` : Nexus est muet, réessayer plus tard est vrai.
pub const PLAN_NEXUS_MUET: &str = "Firehouse n'a pas pu vérifier ce mod pour l'instant (Nexus Mods ne répond pas) : rien n'est téléchargé. Réessaie plus tard.";

/// MS3a : le plan répond 404 (mod inconnu, ou caché à ce profil) : réessayer ne sert à rien.
pub const PLAN_INTROUVABLE: &str = "Ce mod n'est pas reconnu par Firehouse (ou il n'est pas montré à ce profil) : rien n'est téléchargé.";

/// MS3a : la phrase d'un plan qui n'a pas pu être lu avant le oui, selon l'erreur ; un jeton refusé (401) remonte.
pub fn refus_plan_illisible(e: Erreur) -> Resultat<String> {
    match e {
        e @ Erreur::JetonRefuse(_) => Err(e),
        Erreur::Introuvable(_) => Ok(PLAN_INTROUVABLE.into()),
        e if nr::est_nexus_muet(&e) => Ok(PLAN_NEXUS_MUET.into()),
        _ => Ok(PLAN_NON_VERIFIE.into()),
    }
}

/// M3c : ce que le plan lu avant le premier accord dit des OUTILS : leurs clés (actions `installer_outil` d'un plan prêt,
/// `outils_attendus` d'un plan `a_obtenir`), s'ils sont tous connus, s'il s'agit d'un preset, la place du mod.
pub fn outils_du_plan_lu(r: &nr::ReponsePlan) -> (Vec<String>, bool, bool, Option<u64>) {
    match r {
        nr::ReponsePlan::Pret(p) | nr::ReponsePlan::AChoisir(p) => {
            let mut cles: Vec<String> = Vec::new();
            let lues = nr::analyser_actions(&p.actions);
            for a in lues.iter().flatten() {
                if let nr::ActionPlan::InstallerOutil(c) = a {
                    if !cles.contains(c) {
                        cles.push(c.clone());
                    }
                }
            }
            // À choisir : les outils dépendent des choix (inconnus ici).
            let connus = lues.is_ok() && matches!(r, nr::ReponsePlan::Pret(_));
            let place = if connus { p.taille_decompressee } else { None };
            (cles, connus, p.preset_reshade.as_ref().is_some_and(|x| !x.is_null()), place)
        }
        nr::ReponsePlan::Arret { outils_attendus, preset, .. } => (outils_attendus.clone().unwrap_or_default(), outils_attendus.is_some(), *preset, None),
        _ => (Vec::new(), false, false, None),
    }
}

/// M3b : les gestes à la main portés par une réponse du plan (prêt, à choisir, ou arrêté — `a_obtenir` compris) ; une
/// forme inconnue : aucun (le plan prêt l'arrêtera avant tout téléchargement).
pub fn gestes_du_plan(r: &nr::ReponsePlan) -> Vec<String> {
    let l = match r {
        nr::ReponsePlan::Pret(p) | nr::ReponsePlan::AChoisir(p) => &p.a_la_main,
        nr::ReponsePlan::Arret { a_la_main, .. } => a_la_main,
        _ => return Vec::new(),
    };
    nr::gestes_a_la_main(l).unwrap_or_default()
}

/// M3a : les avertissements portés par une réponse du plan (prêt, à choisir, ou arrêté — `a_obtenir` compris).
pub fn avertissements_du_plan(r: &nr::ReponsePlan) -> Vec<AvertissementVu> {
    match r {
        nr::ReponsePlan::Pret(p) | nr::ReponsePlan::AChoisir(p) => nr::avertissements_lus(&p.avertissements),
        nr::ReponsePlan::Arret { avertissements, .. } => nr::avertissements_lus(avertissements),
        _ => Vec::new(),
    }
}

/// M3a : un avertissement dit à la personne (sorte fermée ; inconnue : vide, phrase neutre à l'écran) et le texte de
/// Firehouse en complément.
pub type AvertissementVu = nr::AvertissementFh;

/// M3a : un outil dit avant l'accord.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OutilVu {
    pub cle: String,
    pub nom: String,
    pub role: String,
    pub version: String,
    pub revision: String,
    /// En octets : l'archive à télécharger, et la place prise dans le jeu.
    pub taille: u64,
    pub place: u64,
    pub duree_min: u64,
    pub duree_max: u64,
    /// MS3a (contrat 1.70 § 4) : la durée en SECONDES quand Firehouse la sert (sinon l'écran se replie sur les minutes).
    pub duree_s_min: Option<u64>,
    pub duree_s_max: Option<u64>,
    pub avertissements: Vec<AvertissementVu>,
    /// `a_poser`, `deja_pose` (même révision), `mise_a_jour` (une autre révision est posée : proposée, jamais imposée).
    pub etat: String,
    /// La version déjà posée (une mise à jour).
    pub version_posee: Option<String>,
    /// Un trainer (m2, Seb 08/12 : refusé dans un jeu à anti-triche ; l'accord d'un pack le dit).
    pub trainer: bool,
}

impl OutilVu {
    /// L'outil du registre, et son état dans ce jeu (`garde` : `None` = jeu pas installé ici, « à poser ») — pour un outil
    /// de portée `pc`, `garde` est celle des outils du PC.
    pub fn de(o: &nr::OutilNexus, garde: Option<&std::path::Path>) -> Self {
        let pose = garde.and_then(|g| crate::mods::outil_pose(g, &o.cle));
        let (etat, version_posee) = match pose.as_ref().and_then(|m| m.outil.as_ref()) {
            None => ("a_poser", None),
            Some(x) if x.revision == o.revision => ("deja_pose", Some(x.version.clone())),
            Some(x) => ("mise_a_jour", Some(x.version.clone())),
        };
        OutilVu {
            cle: o.cle.clone(),
            nom: o.nom.trim().chars().take(120).collect(),
            role: o.role.trim().chars().take(300).collect(),
            version: o.version.trim().chars().take(100).collect(),
            revision: o.revision.clone(),
            taille: o.fichier.taille_octets,
            place: o.place_disque_octets,
            duree_min: o.duree_estimee_min.min,
            duree_max: o.duree_estimee_min.max,
            duree_s_min: o.duree_estimee_s.as_ref().map(|d| d.min),
            duree_s_max: o.duree_estimee_s.as_ref().map(|d| d.max),
            avertissements: nr::avertissements_lus(&o.avertissements),
            etat: etat.into(),
            version_posee,
            trainer: o.trainer.is_some(),
        }
    }

    /// Ce que la personne accepte : `cle@revision` (revérifié à la pose : une autre révision = relire).
    pub fn accord(&self) -> String {
        format!("{}@{}", self.cle, self.revision)
    }
}

/// M3a : le registre des outils gardé pour un profil (`<profil>/mods-pc/outils.json`) avec son ETag.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct RegistreGarde {
    pub etag: Option<String>,
    pub registre: nr::RegistreOutils,
    /// 0.293.0 : la version de Frogtend qui a lu ce registre ([`nr::LU_PAR`]) ; une autre : l'ETag n'est pas renvoyé.
    #[serde(default)]
    pub lu_par: Option<String>,
}

fn fichier_registre(dossier_profil: &std::path::Path) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join("outils.json")
}

/// Le registre gardé pour ce profil (illisible ou absent : `None`).
pub fn registre_garde(dossier_profil: &std::path::Path) -> Option<RegistreGarde> {
    let f = fichier_registre(dossier_profil);
    if std::fs::metadata(&f).map(|m| m.len()).unwrap_or(u64::MAX) > 4 * 1024 * 1024 {
        return None;
    }
    serde_json::from_slice(&std::fs::read(f).ok()?).ok()
}

/// Oublie le registre gardé (le fichier d'un outil a changé chez Firehouse : 409 `archive_changee`).
pub fn oublier_registre(dossier_profil: &std::path::Path) {
    let _ = std::fs::remove_file(fichier_registre(dossier_profil));
}

/// Garde le registre reçu pour ce profil, avec son ETag (jamais pour une session remplacée).
pub fn garder_registre(dossier_profil: &std::path::Path, g: &RegistreGarde) {
    let f = fichier_registre(dossier_profil);
    if let Some(p) = f.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Ok(o) = serde_json::to_vec(g) {
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, o).is_ok() {
            let _ = std::fs::rename(&tmp, &f);
        }
    }
}

/// M3a : le registre des outils pour ce profil : relu chez Firehouse avec l'ETag gardé (`If-None-Match` → 304 : le
/// registre gardé vaut, rien n'est réécrit), sinon gardé avec son nouvel ETag. Jamais montré à un autre profil (une
/// session remplacée n'écrit rien).
pub async fn registre_outils(s: &crate::noyau::Session, relais: &nr::Relais<'_>) -> Resultat<nr::RegistreOutils> {
    let r = registre_du_profil(&s.dossier, || s.est_perimee(), relais).await?;
    // 0.246.1 : les entrées illisibles écartées se disent par leur NOMBRE seulement (jamais leur contenu).
    // Le journal du PC (`<données>/journal.txt`) : le dossier d'une session est `<données>/profils/<id>`.
    if let (true, Some(donnees)) = (r.ecartes > 0, s.dossier.parent().and_then(std::path::Path::parent)) {
        crate::noyau::journaliser_dans(donnees, &format!("Registre des outils : {} entrée(s) illisible(s) écartée(s).", r.ecartes));
    }
    Ok(r)
}

/// `registre_outils`, d'après le dossier du profil (tests : un dossier temporaire).
pub async fn registre_du_profil(dossier_profil: &std::path::Path, perimee: impl Fn() -> bool, relais: &nr::Relais<'_>) -> Resultat<nr::RegistreOutils> {
    let garde = registre_garde(dossier_profil);
    match relais.outils(garde.as_ref().and_then(|g| nr::etag_de_ce_programme(g.etag.clone(), g.lu_par.as_deref())).as_deref()).await? {
        nr::ReponseOutils::Inchange => match garde {
            Some(g) => Ok(g.registre),
            // Un 304 sans registre gardé (jamais attendu : l'ETag vient du fichier) : relu en entier.
            None => match relais.outils(None).await? {
                nr::ReponseOutils::Nouveau(r, _) => Ok(r),
                nr::ReponseOutils::Inchange => Err(Erreur::Serveur("Firehouse a répondu d'une façon inattendue pour ses outils.".into())),
            },
        },
        nr::ReponseOutils::Nouveau(r, etag) => {
            if !perimee() {
                garder_registre(dossier_profil, &RegistreGarde { etag, registre: r.clone(), lu_par: Some(nr::LU_PAR.into()) });
            }
            Ok(r)
        }
    }
}

/// Prépare l'accord : savoir utilisable (`a_confirmer` accepté mais dit), fichier du mod (`file_id` imposé par un plan,
/// sinon le principal le plus récent) et sa taille, prérequis de la fiche (déjà posés par Frogtend, ou ajoutés d'office
/// avec leur fichier principal ; un prérequis sans fichier à installer d'un clic : refusé dès ici). `poses` : les mods de
/// ce domaine déjà posés par Frogtend dans ce jeu.
pub async fn preparer_avec(relais: &nr::Relais<'_>, domaine: &str, mod_id: u64, file_id: Option<u64>, savoir: &SavoirVu, poses: &[u64]) -> Resultat<Preparation> {
    preparer_outils(relais, domaine, mod_id, file_id, savoir, poses, None, None, None).await
}

/// `preparer_avec` (M3a) : un prérequis de la fiche qui EST un outil du registre (`mods_nexus`) n'est pas un mod de
/// Nexus à ajouter : un outil de portée `jeu` est dit « ajouté d'office » (avec sa taille, sa place, sa durée et ses
/// avertissements) ; un outil de portée `pc` n'est pas dit (le plan décidera ; ce lot ne les pose pas).
#[allow(clippy::too_many_arguments)]
pub async fn preparer_outils(
    relais: &nr::Relais<'_>,
    domaine: &str,
    mod_id: u64,
    file_id: Option<u64>,
    savoir: &SavoirVu,
    poses: &[u64],
    registre: Option<&nr::RegistreOutils>,
    garde: Option<&std::path::Path>,
    garde_pc: Option<&std::path::Path>,
) -> Resultat<Preparation> {
    if !savoir.utilisable() {
        return Err(Erreur::Refus(
            savoir.motif_sans_pose(),
        ));
    }
    let principal = fichier_du_mod(relais, domaine, mod_id, file_id).await?;
    preparer_depuis(relais, domaine, mod_id, principal, savoir, poses, registre, garde, garde_pc, None).await
}

/// Le fichier du mod dit dans l'accord : `file_id` imposé (un prérequis), sinon le principal le plus récent.
pub async fn fichier_du_mod(relais: &nr::Relais<'_>, domaine: &str, mod_id: u64, file_id: Option<u64>) -> Resultat<FichierVu> {
    let fichiers = relais.fichiers(domaine, mod_id).await?.ok_or_else(|| Erreur::Introuvable("Ce mod n'est plus sur Nexus Mods.".into()))?;
    let principal = match file_id {
        Some(f) => fichiers.fichiers.iter().find(|x| x.file_id == f).ok_or_else(|| Erreur::Introuvable("Le fichier demandé pour ce mod n'est plus sur Nexus Mods : rien n'est fait.".into()))?,
        None => fichier_principal(&fichiers).ok_or_else(|| Erreur::Refus("Ce mod n'a pas de fichier principal à installer d'un clic : rien n'est fait.".into()))?,
    };
    Ok(FichierVu::de(principal))
}

/// `preparer_outils` d'après le fichier déjà choisi. MS3a : `attendus` (le `prerequis_attendus` servi par le plan, contrat
/// 1.70) REMPLACE la liste des mods prérequis de la fiche (qui n'est alors plus lue que pour ses outils, ses DLC et ses
/// prérequis externes) : `prerequis` reste vide, l'écran lit `prerequis_attendus`.
#[allow(clippy::too_many_arguments)]
pub async fn preparer_depuis(
    relais: &nr::Relais<'_>,
    domaine: &str,
    mod_id: u64,
    principal: FichierVu,
    savoir: &SavoirVu,
    poses: &[u64],
    registre: Option<&nr::RegistreOutils>,
    garde: Option<&std::path::Path>,
    garde_pc: Option<&std::path::Path>,
    attendus: Option<&[nr::PrerequisAttendu]>,
) -> Resultat<Preparation> {
    let fiche = relais.fiche(domaine, mod_id).await?;
    let p = fiche.as_ref().and_then(|f| f.prerequis.clone()).unwrap_or_default();
    let mut prerequis = Vec::new();
    let mut outils: Vec<OutilVu> = Vec::new();
    for x in p.nexus.iter().filter(|x| x.mod_id != mod_id) {
        if prerequis.iter().any(|y: &PrerequisVu| y.mod_id == x.mod_id) {
            continue;
        }
        if let Some(o) = registre.and_then(|r| nr::OutilNexus::du_mod(&r.outils, domaine, x.mod_id)) {
            // M3b : un outil de portée `pc` (Fluffy) n'est dit que si les mods de ce jeu passent par lui (sinon Firehouse
            // saute ce prérequis dans le plan) ; son état se lit dans la garde des outils du PC.
            let dit = o.portee == "jeu" || (o.portee == "pc" && savoir.gestionnaire == "fluffy");
            if dit && !outils.iter().any(|v: &OutilVu| v.cle == o.cle) {
                outils.push(OutilVu::de(o, if o.portee == "pc" { garde_pc } else { garde }));
            }
            continue;
        }
        // MS3a : les prérequis attendus du plan font foi (jamais la fiche en plus).
        if attendus.is_some() {
            continue;
        }
        let deja_pose = poses.contains(&x.mod_id);
        let fichier = if deja_pose {
            None
        } else {
            relais.fichiers(domaine, x.mod_id).await?.as_ref().and_then(fichier_principal).map(FichierVu::de)
        };
        if !deja_pose && fichier.is_none() {
            // MS1 : le nom seulement, jamais le numéro du mod.
            let nom = crate::mods::nom_ou_autre_mod(Some(&x.nom));
            return Err(Erreur::Refus(format!("Ce mod a besoin de {nom}, qui n'a pas de fichier à installer d'un clic : rien n'est fait.")));
        }
        prerequis.push(PrerequisVu { mod_id: x.mod_id, nom: x.nom.clone(), essentiel: x.essentiel, deja_pose, fichier });
    }
    let nom_de = |v: &serde_json::Value| v.get("nom").and_then(serde_json::Value::as_str).map(str::trim).filter(|n| !n.is_empty()).map(String::from);
    let autres_prerequis = p.dlc.iter().chain(p.externes.iter()).filter_map(nom_de).collect();
    Ok(Preparation {
        fichier: principal,
        prerequis,
        autres_prerequis,
        a_confirmer: savoir.etat == "a_confirmer",
        sauvegardes: savoir.sauvegardes.clone(),
        version_exe: savoir.version_exe.clone(),
        avertissement_pose: savoir.avertissement_pose.clone(),
        chargeurs_hors_frogtend: savoir.chargeurs_hors_frogtend.clone(),
        outils,
        avertissements: Vec::new(),
        a_la_main: Vec::new(),
        gestionnaire: savoir.gestionnaire.clone(),
        preset: false,
        outils_connus: false,
        place_mod: None,
        refus: None,
        p170: Vu170::default(),
    })
}

/// MS3a : une préparation REFUSÉE avant le oui : le fichier et la phrase, rien d'autre (l'écran ne montre aucun accord).
pub fn preparation_refusee(fichier: FichierVu, savoir: &SavoirVu, refus: String) -> Preparation {
    Preparation {
        fichier,
        prerequis: Vec::new(),
        autres_prerequis: Vec::new(),
        a_confirmer: savoir.etat == "a_confirmer",
        sauvegardes: None,
        version_exe: savoir.version_exe.clone(),
        avertissement_pose: None,
        chargeurs_hors_frogtend: Vec::new(),
        outils: Vec::new(),
        avertissements: Vec::new(),
        a_la_main: Vec::new(),
        gestionnaire: savoir.gestionnaire.clone(),
        preset: false,
        outils_connus: false,
        place_mod: None,
        refus: Some(refus),
        p170: Vu170::default(),
    }
}

/// MS3a : l'accord d'un mod, préparé d'après son plan lu AVANT le oui (une simple lecture : rien n'est préparé chez
/// Firehouse, aucun `obtenir` ne part). Un plan qui refuse le mod (ou un prérequis requis refusé), un plan illisible ou
/// injoignable (sauf un jeton refusé, qui remonte) : la préparation porte `refus`, et l'écran ne montre aucun accord.
/// Sinon : les prérequis attendus du plan (s'il les sert) remplacent ceux de la fiche, et ses avertissements, gestes,
/// outils et clés 1.70 entrent dans ce premier accord. Rend aussi le plan lu (pour les vérifications de l'appelant).
#[allow(clippy::too_many_arguments)]
pub async fn preparer_avant_le_oui(
    relais: &nr::Relais<'_>,
    domaine: &str,
    mod_id: u64,
    file_id: Option<u64>,
    savoir: &SavoirVu,
    poses: &[u64],
    registre: Option<&nr::RegistreOutils>,
    garde: Option<&std::path::Path>,
    garde_pc: Option<&std::path::Path>,
    version: &nr::VersionJeu,
) -> Resultat<(Preparation, Option<nr::ReponsePlan>)> {
    if !savoir.utilisable() {
        return Err(Erreur::Refus(savoir.motif_sans_pose()));
    }
    let principal = fichier_du_mod(relais, domaine, mod_id, file_id).await?;
    let r = match relais.plan(domaine, mod_id, principal.file_id, None, &[], None, version).await {
        Ok(r) => r,
        Err(e) => return Ok((preparation_refusee(principal, savoir, refus_plan_illisible(e)?), None)),
    };
    if let Some(m) = refus_avant_le_oui(&r) {
        return Ok((preparation_refusee(principal, savoir, m), None));
    }
    // M3c : un second preset : dit AVANT le oui.
    if let (nr::ReponsePlan::Pret(pl), Some(g)) = (&r, garde) {
        if crate::mods::preset_deja_choisi(g, pl) {
            return Ok((preparation_refusee(principal, savoir, crate::mods::PRESET_DEJA_CHOISI.into()), None));
        }
    }
    let attendus = plan170_de(&r).and_then(|x| x.prerequis_attendus.as_deref());
    let mut p = match preparer_depuis(relais, domaine, mod_id, principal.clone(), savoir, poses, registre, garde, garde_pc, attendus).await {
        Ok(p) => p,
        // Un refus (un prérequis de la fiche sans fichier à installer d'un clic) : dit comme les autres, sans accord.
        Err(Erreur::Refus(m)) => return Ok((preparation_refusee(principal, savoir, m), None)),
        Err(e) => return Err(e),
    };
    // M3a : les avertissements du plan, dès son état `a_obtenir` ; M3b : les gestes à la main aussi.
    p.avertissements = avertissements_du_plan(&r);
    p.a_la_main = gestes_du_plan(&r);
    p.p170 = plan170_de(&r).map(|x| Vu170::de(x, poses)).unwrap_or_default();
    completer_preparation(&mut p, &r, registre, garde, garde_pc);
    Ok((p, Some(r)))
}

/// Le profil ouvert est celui pour qui l'interface lit (`None` : pas d'attente) — une simple lecture, sans accord.
pub(crate) fn profil_attendu(s: &crate::noyau::Session, attendu: &Option<String>) -> Resultat<()> {
    match attendu {
        Some(p) if *p != s.profil.id => Err(Erreur::Perimee("Le profil a changé.".into())),
        _ => Ok(()),
    }
}

/// Le parcours a été accordé sous le profil `attendu` : une session d'un autre profil n'y touche jamais (ni jeton, ni
/// dossier de garde, ni accord d'un autre).
pub(crate) fn meme_profil(s: &crate::noyau::Session, attendu: &Option<String>) -> Resultat<()> {
    match attendu {
        Some(p) if *p != s.profil.id => Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into())),
        _ => Ok(()),
    }
}

/// 🧩 L'accord d'un mod, chiffré AVANT tout téléchargement (rien n'est demandé à Firehouse de télécharger). `file_id` :
/// le fichier imposé par un plan (un prérequis) ; sinon le principal le plus récent.
#[tauri::command]
pub async fn mods_pc_preparer(app: AppHandle, noyau: State<'_, Noyau>, id: i64, domaine: String, mod_id: u64, file_id: Option<u64>, profil: Option<String>) -> Resultat<Preparation> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    // M2d : Firehouse a dit que Frogtend ne pose pas seul les mods de ce jeu (`pose_automatique: false`) : refusé.
    refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let (savoir_brut, savoir) = lire_savoir(&relais, &domaine, racines_du_jeu(&j), boutique_nexus(&j).as_deref()).await?;
    retenir_version(&s.dossier, id, &domaine, savoir.version_exe.clone());
    retenir_exe_du_savoir(&s.dossier, id, &domaine, &savoir_brut);
    let garde = garde_mods(&j);
    // M3b : jamais deux poseurs — le gestionnaire a changé alors que des mods sont posés par l'autre voie : refusé AVANT
    // tout accord et tout téléchargement (la pose le revérifie, dernier filet).
    if let (Some(g), true) = (&garde, savoir.utilisable()) {
        let gestionnaire = if savoir.gestionnaire == "fluffy" { crate::mods::Gestionnaire::Fluffy } else { crate::mods::Gestionnaire::Frogtend };
        crate::mods::verifier_meme_voie(g, gestionnaire)?;
    }
    let poses = garde.as_ref().map(|g| crate::mods::mods_nexus_poses(g, &domaine)).unwrap_or_default();
    // M3a : le registre des outils (un échec n'empêche rien : les prérequis restent dits comme avant ; M3c : sauf un jeton
    // refusé, qui remonte).
    let registre = garder_401(registre_outils(&s, &relais).await)?;
    let garde_pc = outils_pc(&app).ok().map(|o| o.garde);
    // MS3a : le plan lu AVANT le oui (une lecture : rien n'est préparé chez Firehouse) ; un refus est rendu dans la
    // préparation (l'écran le dit sans bouton d'accord).
    let version = nr::VersionJeu { boutique: boutique_nexus(&j), affichee: None, exe: savoir.version_exe.clone() };
    let (mut p, r) = preparer_avant_le_oui(&relais, &domaine, mod_id, file_id, &savoir, &poses, registre.as_ref(), garde.as_deref(), garde_pc.as_deref(), &version).await?;
    // M3c : un outil posé selon le jeu (ReShade) qui ne peut pas l'être (64 bits, affichage) : dit AVANT le oui.
    if let (Some(_), Some(reg), Some(racines)) = (&r, registre.as_ref(), racines_du_jeu(&j)) {
        for o in p.outils.iter().filter(|o| o.etat != "deja_pose") {
            if let Some(x) = reg.outil(&o.cle) {
                if let Err(e) = crate::mods::installation_de_l_outil(x, &savoir_brut, &racines) {
                    match e {
                        Erreur::Refus(m) => {
                            p = preparation_refusee(p.fichier.clone(), &savoir, m);
                            break;
                        }
                        autre => return Err(autre),
                    }
                }
            }
        }
    }
    // Journal : des nombres seulement (jamais un nom, un motif ni une phrase).
    noyau.journaliser(&format!(
        "mod nexus {domaine}/{mod_id} : accord préparé ({}, {} prérequis attendu(s))",
        if p.refus.is_some() { "refusé avant le oui" } else { "à proposer" },
        p.p170.prerequis_attendus.as_ref().map_or(0, Vec::len)
    ));
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    Ok(p)
}

/// M3c : complète la préparation avec ce que le plan lu dit des outils (ajoutés d'après le registre s'ils n'y sont pas
/// déjà ; une clé absente du registre : outils pas tous connus), du preset et de la place du mod.
pub fn completer_preparation(p: &mut Preparation, r: &nr::ReponsePlan, registre: Option<&nr::RegistreOutils>, garde: Option<&std::path::Path>, garde_pc: Option<&std::path::Path>) {
    let (cles, mut connus, preset, place) = outils_du_plan_lu(r);
    for c in &cles {
        if p.outils.iter().any(|o| o.cle == *c) {
            continue;
        }
        match registre.and_then(|reg| reg.outil(c)) {
            Some(o) if o.portee == "jeu" => p.outils.push(OutilVu::de(o, garde)),
            Some(o) if o.portee == "pc" => p.outils.push(OutilVu::de(o, garde_pc)),
            _ => connus = false,
        }
    }
    p.preset = preset;
    p.outils_connus = connus;
    p.place_mod = place;
}

/// Une obtention ou une pose à la fois par (profil, jeu) — bureau et Taodbox compris. (Le verrou ne tient qu'une étape :
/// entre deux étapes, c'est l'occupation du jeu au moment de la pose qui le protège ; la préparation et le plan ne font
/// que lire.)
static EN_COURS: std::sync::Mutex<std::collections::BTreeSet<(std::path::PathBuf, i64)>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Tenu pendant une obtention, un téléchargement, une pose ou un retrait ; rendu à la fin, quoi qu'il arrive.
pub(crate) struct TravailPc((std::path::PathBuf, i64));

/// Le message quand on veut changer de profil pendant une pose ou un retrait de mod.
pub const MOD_EN_COURS: &str = "Un mod est en cours de téléchargement, d'installation ou de retrait : attends la fin avant de changer de profil.";

/// Refuse de changer de profil (ouvrir, fermer) tant qu'un mod est en cours pour un profil (son jeton, son dossier).
pub fn refuser_si_mod_en_cours() -> Resultat<()> {
    if EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        return Ok(());
    }
    Err(Erreur::Refus(MOD_EN_COURS.into()))
}

impl TravailPc {
    pub(crate) fn prendre(dossier_profil: &std::path::Path, id: i64) -> Resultat<Self> {
        let cle = (dossier_profil.to_path_buf(), id);
        if !EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).insert(cle.clone()) {
            return Err(Erreur::Refus("Un mod de ce jeu est déjà en cours de préparation ou d'installation : attends la fin.".into()));
        }
        Ok(TravailPc(cle))
    }
}

impl Drop for TravailPc {
    fn drop(&mut self) {
        EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

/// 🧩 Fait préparer le fichier chez Firehouse (APRÈS l'accord de la personne) : `obtenir` jusqu'à `pret`, progression
/// `mod-progres` (étape `obtention`, « Préparation chez Firehouse »). Rien n'est téléchargé sur le PC.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_obtenir(app: AppHandle, noyau: State<'_, Noyau>, id: i64, domaine: String, mod_id: u64, file_id: u64, suivi: u32, profil: Option<String>) -> Resultat<()> {
    verifier_domaine_pc(&domaine)?;
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let _travail = TravailPc::prendre(&s.dossier, id)?;
    refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let arret = std::sync::atomic::AtomicBool::new(false);
    let progres = suivi_mod(&app, suivi);
    let r = relais.attendre_pret(&domaine, mod_id, file_id, None, &arret, &progres).await;
    noyau.journaliser(&format!("mod nexus {domaine}/{mod_id}/{file_id} : préparation chez Firehouse {}", if r.is_ok() { "prête" } else { "pas prête" }));
    r.map(|_| ())
}

/// Un prérequis demandé par le plan (`file_id` nul : le fichier principal le plus récent).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct PrerequisPlan {
    pub mod_id: u64,
    pub file_id: Option<u64>,
    /// MS3a (contrat 1.70 § 2.3) : la personne peut le décocher (le plan reste valable sans lui).
    pub facultatif: bool,
}

/// Un plan, tel que l'écran le lit.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum PlanVu {
    /// Prêt à poser (une fois l'archive téléchargée). `signature` : l'empreinte des actions, comparée après un 409.
    Pret {
        revision_plan: String,
        taille_decompressee: Option<u64>,
        prerequis: Vec<PrerequisPlan>,
        /// `None` : compatibilité inconnue (absente ou nulle) ; sinon le verdict (jamais false/haute ici : arrêté).
        compatibilite: Option<nr::Compatibilite>,
        signature: String,
        /// M3a : les outils exigés (`installer_outil`), décrits d'après le registre (rempli par `mods_pc_plan`).
        outils: Vec<OutilVu>,
        /// M3a : les clés des outils exigés, dans l'ordre du plan.
        #[serde(skip)]
        outils_cles: Vec<String>,
        /// M3a : les avertissements du plan (sorte, moment, texte de Firehouse).
        avertissements: Vec<AvertissementVu>,
        /// M3a : les gestes à faire à la main après la pose (dits AVANT le oui) : le mod sera « posé, à activer ».
        a_la_main: Vec<String>,
        /// M3a : le nombre de réglages d'outil écrits (`ini_cle`).
        reglages: usize,
        /// M3c (contrat 1.63 lot 3) : le mod est un PRESET ReShade (`preset_reshade`) : Frogtend le choisit lui-même.
        preset: bool,
        /// MS3a (contrat 1.70) : prérequis attendus, parties, durée en secondes, octets à transférer (`poses` inconnus
        /// ici : `deja_pose` toujours faux).
        #[serde(flatten)]
        p170: Vu170,
        /// Lot 1.77 : l'outil lancé pendant la pose (BodySlide), dit dans l'accord ; `None` : aucun (rempli par
        /// `completer_outils`, la place des copies par `mods_pc_plan`).
        construction: Option<ConstructionVu>,
        /// Lot 1.77 : l'action `executer_outil` du plan (au plus une : sinon arrêt).
        #[serde(skip)]
        a_lancer: Option<crate::mods_outils::ExecuterOutil>,
        /// Lot 1.77 : les actions `xml_valeur` du plan.
        #[serde(skip)]
        xmls: Vec<crate::mods_xml::XmlValeur>,
    },
    /// Des choix à faire (installateur du mod) : `fomod` complet, à cocher, puis redemander avec TOUS les choix.
    AChoisir { fomod: nr::Fomod },
    /// Arrêt AVANT tout téléchargement sur le PC : le message (pour `a_la_main`, le texte de Firehouse, affiché).
    /// `cause` (M2d) : l'état du plan (`a_obtenir`, `refuse`, `a_la_main`, `inconnu`, `autre`) ou ce que Frogtend a
    /// refusé (`illisible`, `incompatible`) — l'écran dit autrement un PRÉREQUIS qui s'installe à la main.
    Arret { message: String, cause: String },
    /// 400 `choix_invalide` : le `detail`, dit dans la fenêtre des choix.
    ChoixInvalide { detail: String },
    /// 409 `plan_change` : le nouveau plan (relire, redemander l'accord si ses actions diffèrent).
    PlanChange { detail: String, nouveau: Box<PlanVu> },
}

/// Lot 1.77 : ce que l'accord dit de l'outil lancé pendant la pose.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ConstructionVu {
    /// Le nom de l'outil (« BodySlide and Outfit Studio »).
    pub outil: String,
    /// La durée maximale (secondes) : au-delà, l'outil est arrêté et ce qu'il a fait est défait.
    pub duree_max_s: u64,
    /// La place des copies des fichiers que l'outil peut réécrire (octets) ; `None` : pas encore estimée.
    pub copies_octets: Option<u64>,
    /// Les fichiers que l'outil peut réécrire (pour estimer la place des copies).
    #[serde(skip)]
    pub reecrit: Option<crate::mods_outils::ReecritCommande>,
}

/// Les états d'un plan arrêté que l'écran distingue (contrat 1.62, route 4).
pub const CAUSES_ARRET: [&str; 4] = ["a_obtenir", "refuse", "a_la_main", "inconnu"];

/// L'empreinte des actions d'un plan (16 hexadécimaux) : deux plans aux mêmes actions ont la même.
pub fn signature_actions(actions: &[serde_json::Value]) -> String {
    use sha2::Digest;
    let t = serde_json::to_string(actions).unwrap_or_default();
    sha2::Sha256::digest(t.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Un plan reçu → ce que l'écran lit (pur). Un plan prêt aux actions que Frogtend ne sait pas exécuter, ou une
/// compatibilité `false` de certitude haute : ARRÊT (rien n'est téléchargé).
pub fn vu_du_plan(r: nr::ReponsePlan) -> PlanVu {
    match r {
        nr::ReponsePlan::Pret(p) => {
            let actions = match nr::analyser_actions(&p.actions) {
                Ok(a) => a,
                Err(e) => return PlanVu::Arret { message: e.to_string(), cause: "illisible".into() },
            };
            let Some(revision_plan) = p.revision_plan.clone().filter(|r| !r.trim().is_empty()) else {
                return PlanVu::Arret { message: "Le plan de pose de ce mod est illisible : rien n'est installé.".into(), cause: "illisible".into() };
            };
            let compatibilite = p.compatibilite.clone().flatten().filter(|c| c.compatible.is_some() || c.en_cours);
            if let Some(c) = &compatibilite {
                if c.compatible == Some(false) && c.certitude.as_deref() == Some("haute") {
                    let raison = c.raison.as_deref().map(str::trim).filter(|r| !r.is_empty()).map(|r| format!(" ({r})")).unwrap_or_default();
                    return PlanVu::Arret { message: format!("Ce mod ne marche pas avec ta version du jeu{raison} : il n'est pas posé."), cause: "incompatible".into() };
                }
            }
            let prerequis = actions
                .iter()
                .filter_map(|a| match a {
                    nr::ActionPlan::InstallerPrerequis { mod_id, file_id, facultatif, .. } => Some(PrerequisPlan { mod_id: *mod_id, file_id: *file_id, facultatif: *facultatif }),
                    _ => None,
                })
                .collect();
            // M3a : les gestes à la main (une forme inconnue : arrêt prudent), les outils, les réglages.
            let a_la_main = match nr::gestes_a_la_main(&p.a_la_main) {
                Ok(g) => g,
                Err(e) => return PlanVu::Arret { message: e.to_string(), cause: "illisible".into() },
            };
            let mut outils_cles: Vec<String> = Vec::new();
            for a in &actions {
                if let nr::ActionPlan::InstallerOutil(c) = a {
                    if !outils_cles.contains(c) {
                        outils_cles.push(c.clone());
                    }
                }
            }
            let reglages = actions.iter().filter(|a| matches!(a, nr::ActionPlan::IniCle(_))).count();
            let lances: Vec<&crate::mods_outils::ExecuterOutil> = actions.iter().filter_map(|a| if let nr::ActionPlan::ExecuterOutil(x) = a { Some(x) } else { None }).collect();
            if lances.len() > 1 {
                return PlanVu::Arret { message: crate::mods_outils::pas_encore_gere("plusieurs outils à lancer pour un même mod").to_string(), cause: "refuse".into() };
            }
            let a_lancer = lances.first().map(|x| (*x).clone());
            let xmls: Vec<crate::mods_xml::XmlValeur> = actions.iter().filter_map(|a| if let nr::ActionPlan::XmlValeur(x) = a { Some(x.clone()) } else { None }).collect();
            PlanVu::Pret {
                revision_plan,
                taille_decompressee: p.taille_decompressee,
                prerequis,
                compatibilite,
                signature: signature_actions(&p.actions),
                outils: Vec::new(),
                outils_cles,
                avertissements: nr::avertissements_lus(&p.avertissements),
                a_la_main,
                reglages,
                preset: p.preset_reshade.as_ref().is_some_and(|x| !x.is_null()),
                p170: Vu170::de(&p.p170, &[]),
                construction: None,
                a_lancer,
                xmls,
            }
        }
        nr::ReponsePlan::AChoisir(p) => match p.fomod {
            Some(f) if !f.etapes.is_empty() && f.etapes.iter().all(|e| !e.choix.is_empty()) => PlanVu::AChoisir { fomod: f },
            _ => PlanVu::Arret { message: "Le plan de pose de ce mod est illisible : rien n'est installé.".into(), cause: "illisible".into() },
        },
        nr::ReponsePlan::Arret { etat, motif, texte, effets_absents, .. } => {
            // La cause dite à l'écran : un état connu du contrat, sinon « autre » (jamais une chaîne reçue telle quelle).
            let cause = if CAUSES_ARRET.contains(&etat.as_str()) { etat.clone() } else { "autre".into() };
            // M3c : un preset dont des effets manquent (D5d) : leur liste, en français simple.
            PlanVu::Arret { message: nr::message_arret(&etat, motif.as_deref(), texte.as_deref(), &effets_absents), cause }
        }
        nr::ReponsePlan::ChoixInvalide(d) => PlanVu::ChoixInvalide { detail: d },
        nr::ReponsePlan::PlanChange { detail, nouveau } => PlanVu::PlanChange { detail, nouveau: Box::new(vu_du_plan(*nouveau)) },
    }
}

/// Les choix sans doublon (chacun est revérifié parmi ceux reçus par `Relais::plan`).
fn choix_nets(choix: Option<Vec<String>>) -> Option<Vec<String>> {
    choix.map(|l| {
        let mut r: Vec<String> = Vec::new();
        for c in l {
            if !r.contains(&c) {
                r.push(c);
            }
        }
        r
    })
}

/// 🧩 Le plan d'un fichier de mod (après `obtenir`). `choix` : TOUS les choix faits jusqu'ici (cumulés), pris parmi
/// `ids_recus` ; `revision_plan` : JAMAIS avec de nouveaux choix (seulement pour relire un plan déjà accepté).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_plan(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    mod_id: u64,
    file_id: u64,
    choix: Option<Vec<String>>,
    ids_recus: Vec<String>,
    revision_plan: Option<String>,
    profil: Option<String>,
) -> Resultat<PlanVu> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let version = version_du_jeu(&s, &relais, &j, &domaine).await?;
    let choix = choix_nets(choix);
    let r = relais.plan(&domaine, mod_id, file_id, choix.as_deref(), &ids_recus, revision_plan.as_deref(), &nr::VersionJeu { boutique: boutique_nexus(&j), affichee: None, exe: version }).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    // M3c : un second PRESET (un autre déjà choisi dans ce jeu) : arrêt dès le plan, avant toute question et tout
    // téléchargement (la pose le revérifie, sans retour de pose).
    let garde = garde_mods(&j);
    let deja_choisi = matches!((&r, &garde), (nr::ReponsePlan::Pret(p), Some(g)) if crate::mods::preset_deja_choisi(g, p));
    // M3a : les outils exigés, décrits d'après le registre du profil (un outil inconnu : arrêt, rien n'est téléchargé).
    let vu = plan_complete(&s, &relais, vu_du_plan(r), garde.as_deref(), outils_pc(&app).ok().map(|o| o.garde).as_deref()).await;
    let vu = if deja_choisi { PlanVu::Arret { message: crate::mods::PRESET_DEJA_CHOISI.into(), cause: "refuse".into() } } else { vu };
    // M3c : un outil posé SELON le jeu (ReShade : sa façon d'afficher les images, 64 bits) qui ne peut pas l'être est dit
    // dès le plan, avant l'accord et tout téléchargement (la pose le revérifie). Un jeton refusé (401) remonte ; une autre
    // erreur de lecture laisse la pose revérifier.
    let vu = if outils_selon_le_jeu(&vu, None).is_empty() {
        vu
    } else {
        let registre = garder_401(registre_outils(&s, &relais).await)?;
        match (racines_du_jeu(&j), registre) {
            (Some(racines), Some(registre)) if !outils_selon_le_jeu(&vu, Some(&registre)).is_empty() => match garder_401(lire_savoir(&relais, &domaine, None, boutique_nexus(&j).as_deref()).await)? {
                Some((savoir, _)) => {
                    let r2 = racines.clone();
                    tauri::async_runtime::spawn_blocking(move || arret_si_outil_impossible(vu, &registre, &savoir, &r2)).await.map_err(|_| Erreur::Disque("La lecture du programme du jeu s'est arrêtée brutalement.".into()))?
                }
                None => vu,
            },
            _ => vu,
        }
    };
    // Lot 1.77 : un plan qui lance un outil (ou règle un XML) — résolu depuis le savoir et le registre (S10), puis la
    // place des copies estimée (lecture seule) ; un écart, ou trop à copier : arrêt, avant l'accord et tout téléchargement.
    let vu = if plan_construit(&vu) {
        match (racines_du_jeu(&j), garde.clone()) {
            (Some(racines), Some(g)) => {
                let registre = garder_401(registre_outils(&s, &relais).await)?;
                let savoir = garder_401(lire_savoir(&relais, &domaine, None, boutique_nexus(&j).as_deref()).await)?.map(|(x, _)| x);
                match (registre, savoir) {
                    (Some(registre), Some(savoir)) => tauri::async_runtime::spawn_blocking(move || construction_avant_l_accord(vu, &racines, &g, &savoir, &registre))
                        .await
                        .map_err(|_| Erreur::Disque("L'estimation de la place s'est arrêtée brutalement.".into()))?,
                    _ => PlanVu::Arret { message: "Firehouse ne répond pas assez pour vérifier l'outil que ce mod lance : réessaie plus tard. Rien n'est installé.".into(), cause: "autre".into() },
                }
            }
            _ => PlanVu::Arret { message: "Le dossier du jeu est introuvable : Frogtend ne peut pas vérifier l'outil que ce mod lance. Rien n'est installé.".into(), cause: "autre".into() },
        }
    } else {
        vu
    };
    noyau.journaliser(&format!("mod nexus {domaine}/{mod_id}/{file_id} : plan {}", journal_plan(&vu)));
    Ok(vu)
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.79 partie D (30/12) : les mods LOCAUX gardés par Firehouse (« 📦 Gardés par Firehouse »). La liste est
// gardée pour CE profil et CE jeu de Nexus (`mods-pc/locaux/<domaine>.json`, jamais dans un cache commun : un mod
// réservé n'y est vu que par le profil qui l'a reçu). Un 404 (jeu inconnu ou caché à ce profil) l'efface sans rien
// dire de plus ; Firehouse injoignable : la dernière liste gardée est montrée, marquée hors ligne (rien ne se pose
// depuis elle). Seule la sorte `archive` se pose, par un plan `pret` ; toute autre sorte (et un fichier pas encore
// prêt) est refusée ICI, sans aucun appel. Aucun retour de pose pour un mod local.
// ---------------------------------------------------------------------------------------------------------------

/// Au-delà, la liste gardée n'est ni écrite ni lue (47 mods KH : une dizaine de Ko).
const LOCAUX_GARDES_MAX: u64 = 1024 * 1024;

/// Le fichier de la liste des mods locaux de `domaine` (déjà vérifié) pour ce profil.
pub(crate) fn fichier_locaux(dossier_profil: &std::path::Path, domaine: &str) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join("locaux").join(format!("{domaine}.json"))
}

/// La liste gardée, RECONTRÔLÉE à chaque lecture (absente, trop grosse ou illisible : `None`).
pub(crate) fn lire_locaux_gardes(dossier_profil: &std::path::Path, domaine: &str) -> Option<(Vec<nr::ModLocal>, u64)> {
    let v: serde_json::Value = serde_json::from_slice(&lire_borne(&fichier_locaux(dossier_profil, domaine), LOCAUX_GARDES_MAX)?).ok()?;
    let le = v.get("garde_le_ms")?.as_u64()?;
    Some((nr::lire_locaux(&serde_json::json!({ "mods": v.get("mods")? }), domaine).ok()?, le))
}

fn garder_locaux(s: &crate::noyau::Session, domaine: &str, mods: &[nr::ModLocal], garde_le_ms: u64) {
    let Ok(o) = serde_json::to_vec(&serde_json::json!({ "garde_le_ms": garde_le_ms, "mods": mods })) else { return };
    if o.len() as u64 <= LOCAUX_GARDES_MAX {
        let _ = s.garder_fichier(&fichier_locaux(&s.dossier, domaine), &o);
    }
}

/// Un mod local, tel que l'écran le reçoit (`pose` : posé par Frogtend dans ce jeu).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ModLocalVu {
    #[serde(flatten)]
    pub m: nr::ModLocal,
    pub pose: bool,
}

/// La liste des mods locaux : reçue (`hors_ligne` faux), ou la dernière gardée quand Firehouse ne répond pas.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LocauxVus {
    pub mods: Vec<ModLocalVu>,
    /// Quand la liste montrée a été reçue (millisecondes depuis 1970).
    pub garde_le_ms: Option<u64>,
    pub hors_ligne: bool,
}

/// Ce que devient la lecture de la liste (pur, sauf le fichier du profil) : reçue → gardée ; 404 → effacée, liste vide ;
/// 401 → effacée, l'erreur remonte ; panne passagère → la dernière liste gardée (sinon l'erreur) ; autre refus → l'erreur.
pub(crate) fn resultat_locaux(s: &crate::noyau::Session, domaine: &str, r: Resultat<Option<Vec<nr::ModLocal>>>, maintenant: u64, poses: &[String]) -> Resultat<LocauxVus> {
    let vus = |mods: Vec<nr::ModLocal>| mods.into_iter().map(|m| ModLocalVu { pose: poses.contains(&m.mod_local), m }).collect::<Vec<_>>();
    match r {
        Ok(Some(mods)) => {
            garder_locaux(s, domaine, &mods, maintenant);
            Ok(LocauxVus { mods: vus(mods), garde_le_ms: Some(maintenant), hors_ligne: false })
        }
        Ok(None) => {
            let _ = std::fs::remove_file(fichier_locaux(&s.dossier, domaine));
            Ok(LocauxVus { mods: Vec::new(), garde_le_ms: None, hors_ligne: false })
        }
        Err(e @ Erreur::JetonRefuse(_)) => {
            let _ = std::fs::remove_file(fichier_locaux(&s.dossier, domaine));
            Err(e)
        }
        Err(e) if nr::panne_passagere(&e) => match lire_locaux_gardes(&s.dossier, domaine) {
            Some((mods, le)) => Ok(LocauxVus { mods: vus(mods), garde_le_ms: Some(le), hors_ligne: true }),
            None => Err(e),
        },
        Err(e) => Err(e),
    }
}

/// Les mods locaux de `domaine` posés par Frogtend dans ce dossier de garde (manifestes lus).
pub fn locaux_poses(garde: &std::path::Path, domaine: &str) -> Vec<String> {
    crate::mods::installes_dans(garde).into_iter().filter(|m| m.etat == "installe" && m.domaine.as_deref() == Some(domaine)).filter_map(|m| m.mod_local).collect()
}

/// 📦 Les mods locaux du jeu de Nexus `domaine` (le sous-jeu choisi d'une collection) que CE profil voit.
#[tauri::command]
pub async fn mods_pc_locaux(noyau: State<'_, Noyau>, id: i64, domaine: String, profil: Option<String>) -> Resultat<LocauxVus> {
    verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let r = relais.locaux(&domaine).await;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let (g, d2) = (garde_mods(&j), domaine.clone());
    // Contrat 1.79 B : un patch de Kingdom Hearts posé est dans la LIGNE du sous-jeu (dossier du jeu), pas un manifeste.
    let jeu = j.installation.as_ref().filter(|i| i.fichier_du_jeu.is_none()).map(|i| std::path::PathBuf::from(&i.dossier)).filter(|d| d.is_dir());
    let poses = tauri::async_runtime::spawn_blocking(move || {
        let mut p = g.map(|g| locaux_poses(&g, &d2)).unwrap_or_default();
        if let Some(l) = jeu.filter(|_| crate::patchs_kh::sous_jeu_connu(&d2)).and_then(|d| crate::patchs_kh::lire_ligne(&d, &d2).ok().flatten()) {
            p.extend(l.patchs.into_iter().map(|x| x.mod_local));
        }
        p
    })
    .await
    .unwrap_or_default();
    let v = resultat_locaux(&s, &domaine, r, maintenant_ms(), &poses);
    match &v {
        Ok(l) => noyau.journaliser(&format!("mods locaux {domaine} : {} lu(s){}", l.mods.len(), if l.hors_ligne { ", liste gardée (hors ligne)" } else { "" })),
        Err(_) => noyau.journaliser(&format!("mods locaux {domaine} : pas lus")),
    }
    v
}

/// Un retour de pose est-il à noter ? Jamais pour un mod LOCAL (Firehouse refuse un champ inconnu dans `POST
/// /nexus/retours`), ni pour un refus dû à un état de ce PC (`pas_de_retour`).
pub(crate) fn retour_de_pose_a_noter(cible: &nr::Cible, suivi: &crate::mods::SuiviPose) -> bool {
    !suivi.pas_de_retour && matches!(cible, nr::Cible::Nexus { .. })
}

/// Refusé un mod local dans un pack (jamais servi ainsi).
pub const LOCAL_DANS_UN_PACK: &str = "Un mod gardé par Firehouse ne s'installe pas dans un pack.";

/// Un mod qui n'est pas (ou plus) dans la liste gardée pour ce profil.
pub const LOCAL_A_RELIRE: &str = "Ce mod n'est pas dans la liste des mods gardés par Firehouse : relis la page.";

/// Le mod local de la liste gardée pour ce profil, s'il se pose AUJOURD'HUI (sorte `archive`, fichier prêt) ; sinon le
/// refus, sans AUCUN appel à Firehouse.
pub(crate) fn local_posable(dossier_profil: &std::path::Path, domaine: &str, mod_local: &str, pack: Option<bool>) -> Resultat<nr::ModLocal> {
    if !nr::mod_local_valable(mod_local) {
        return Err(Erreur::Refus(nr::MOD_LOCAL_INVALIDE.into()));
    }
    if pack == Some(true) {
        return Err(Erreur::Refus(LOCAL_DANS_UN_PACK.into()));
    }
    let m = lire_locaux_gardes(dossier_profil, domaine).and_then(|(l, _)| l.into_iter().find(|m| m.mod_local == mod_local)).ok_or_else(|| Erreur::Refus(LOCAL_A_RELIRE.into()))?;
    if !m.sorte_posable() {
        return Err(Erreur::Refus(nr::LOCAL_PLUS_TARD.into()));
    }
    if !m.fichier_pret() {
        return Err(Erreur::Refus(nr::LOCAL_EN_PREPARATION.into()));
    }
    Ok(m)
}

/// Le dossier de travail d'un téléchargement : celui du jeu (commun au PC), sauf pour un mod local RÉSERVÉ, gardé dans
/// le dossier du profil (jamais dans un cache commun).
pub(crate) fn dossier_de_travail(dossier_profil: &std::path::Path, garde: &std::path::Path, local: Option<&nr::ModLocal>) -> std::path::PathBuf {
    match local {
        Some(m) if m.reserve() => dossier_profil.join(DOSSIER_JEUX_NEXUS).join("telechargements"),
        _ => garde.join("telechargements"),
    }
}

/// Le nom et le fichier notés au manifeste COMMUN du PC : pour un mod local, le nom de la liste gardée (jamais celui
/// envoyé par l'écran) et son nom d'origine s'il est connu. Un libellé neutre et AUCUN nom de fichier (il dirait le nom
/// du mod) dans le doute, comme [`crate::mods::FicheCourte::de`] : un mod local réservé ; un mod de Nexus dont la fiche
/// n'est pas pour `tous` ; un mod de Nexus SANS fiche lisible posé par un profil ADMIN (lui seul peut recevoir un mod
/// adulte : un autre profil n'en voit jamais, Firehouse le garantit, et garde donc le nom).
pub(crate) fn noms_pour_le_manifeste(nom: &str, fichier: &str, nom_d_origine: Option<&str>, local: Option<&nr::ModLocal>, fiche: Option<&nr::FicheNexus>, admin: bool) -> (String, String) {
    let reserve_nexus = match fiche {
        Some(f) => f.public.as_deref() != Some("tous"),
        None => admin,
    };
    match local {
        Some(m) if m.reserve() => (crate::mods::NOM_RESERVE.into(), String::new()),
        Some(m) => (m.nom.clone(), nom_d_origine.unwrap_or_default().to_string()),
        None if reserve_nexus => (crate::mods::NOM_RESERVE.into(), String::new()),
        None => (nom.to_string(), fichier.to_string()),
    }
}

/// La fiche relue d'un mod local n'a plus le `public` de la liste gardée : la liste est effacée (relue à l'affichage
/// suivant ; jamais un nom ou un état d'avant pris pour vrai).
pub(crate) fn oublier_locaux_si_public_change(dossier_profil: &std::path::Path, domaine: &str, e: &Erreur) {
    if matches!(e, Erreur::Conflit(m) if m == nr::LOCAL_PUBLIC_CHANGE) {
        let _ = std::fs::remove_file(fichier_locaux(dossier_profil, domaine));
    }
}

/// Un plan de mod local arrêté : le motif de Firehouse TEL QUEL (sinon ce que le plan dit des parties, sinon notre
/// phrase) — aujourd'hui, tout plan KH est `inconnu` (« Impossible de le dire avant d'avoir vu les fichiers du mod. »).
pub fn vu_du_plan_local(r: nr::ReponsePlan) -> PlanVu {
    match r {
        nr::ReponsePlan::Arret { etat, motif, texte, p170, .. } => {
            let net = |x: Option<String>| x.map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
            let message = net(motif).or_else(|| net(p170.touche_parties_motif)).unwrap_or_else(|| nr::texte_arret(&etat, None, texte.as_deref()));
            let cause = if CAUSES_ARRET.contains(&etat.as_str()) { etat } else { "autre".into() };
            PlanVu::Arret { message, cause }
        }
        nr::ReponsePlan::PlanChange { detail, nouveau } => PlanVu::PlanChange { detail, nouveau: Box::new(vu_du_plan_local(*nouveau)) },
        autre => vu_du_plan(autre),
    }
}

/// 📦 Le plan d'un mod LOCAL (sorte `archive` et fichier prêt seulement : sinon refusé sans appel). `choix` : TOUS les
/// choix faits (cumulés) ; `revision_plan` : jamais avec de nouveaux choix.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_local_plan(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    mod_local: String,
    choix: Option<Vec<String>>,
    ids_recus: Vec<String>,
    revision_plan: Option<String>,
    profil: Option<String>,
) -> Resultat<PlanVu> {
    verifier_domaine_pc(&domaine)?;
    let cible = nr::Cible::de(0, 0, Some(&mod_local))?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    refuser_si_pose_manuelle(&s, id, &domaine)?;
    local_posable(&s.dossier, &domaine, &mod_local, None)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let choix = choix_nets(choix);
    let version = nr::VersionJeu { boutique: boutique_nexus(&j), affichee: None, exe: None };
    let r = relais.plan_cible(&domaine, &cible, choix.as_deref(), &ids_recus, revision_plan.as_deref(), &version).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let garde = garde_mods(&j);
    let vu = plan_complete(&s, &relais, vu_du_plan_local(r), garde.as_deref(), outils_pc(&app).ok().map(|o| o.garde).as_deref()).await;
    // Lot 1.77 (un outil lancé pendant la pose, un XML réglé) : pas pour un mod local.
    let vu = if plan_construit(&vu) {
        PlanVu::Arret { message: "Ce mod demande un outil pendant sa pose : Frogtend ne le fait pas encore pour un mod gardé par Firehouse. Rien n'est installé.".into(), cause: "autre".into() }
    } else {
        vu
    };
    noyau.journaliser(&format!("{} : plan {}", cible.journal(&domaine), journal_plan(&vu)));
    Ok(vu)
}

/// Lot 1.77 : un plan prêt (ou celui d'un 409) lance-t-il un outil ou règle-t-il un XML ?
fn plan_construit(vu: &PlanVu) -> bool {
    match vu {
        PlanVu::Pret { construction, a_lancer, xmls, .. } => construction.is_some() || a_lancer.is_some() || !xmls.is_empty(),
        PlanVu::PlanChange { nouveau, .. } => plan_construit(nouveau),
        _ => false,
    }
}

/// Lot 1.77 (S10) : la construction d'un plan vu, vérifiée avant l'accord (savoir, registre, manifestes), puis la place
/// des copies estimée ; un 409 imbriqué aussi.
pub fn construction_avant_l_accord(vu: PlanVu, racines: &crate::mods::Racines, garde: &std::path::Path, savoir: &nr::SavoirNexus, registre: &nr::RegistreOutils) -> PlanVu {
    match vu {
        PlanVu::PlanChange { detail, nouveau } => PlanVu::PlanChange { detail, nouveau: Box::new(construction_avant_l_accord(*nouveau, racines, garde, savoir, registre)) },
        PlanVu::Pret { ref outils_cles, ref a_lancer, ref xmls, .. } => {
            let decrits: Vec<&nr::OutilNexus> = outils_cles.iter().filter_map(|c| registre.outil(c)).collect();
            let mut actions: Vec<nr::ActionPlan> = outils_cles.iter().cloned().map(nr::ActionPlan::InstallerOutil).collect();
            actions.extend(a_lancer.iter().cloned().map(nr::ActionPlan::ExecuterOutil));
            actions.extend(xmls.iter().cloned().map(nr::ActionPlan::XmlValeur));
            if let Err(e) = crate::mods::verifier_construction_avant(racines, garde, savoir, &actions, &decrits) {
                return PlanVu::Arret { message: e.to_string(), cause: "illisible".into() };
            }
            estimer_construction(vu, &racines.jeu)
        }
        autre => autre,
    }
}

/// Lot 1.77 (S10) : `mods::verifier_construction_avant` sur le registre du profil (lu seulement si le plan lance un outil
/// ou règle un XML).
async fn verifier_construction_du_plan(s: &crate::noyau::Session, relais: &nr::Relais<'_>, plan: &nr::PlanNexus, racines: &crate::mods::Racines, garde: &std::path::Path, savoir: &nr::SavoirNexus) -> Resultat<()> {
    let actions = nr::analyser_actions(&plan.actions)?;
    if !actions.iter().any(|a| matches!(a, nr::ActionPlan::ExecuterOutil(_) | nr::ActionPlan::XmlValeur(_))) {
        return Ok(());
    }
    let registre = registre_outils(s, relais).await?;
    let decrits: Vec<&nr::OutilNexus> = cles_d_outils_du_plan(plan).iter().filter_map(|c| registre.outil(c)).collect();
    crate::mods::verifier_construction_avant(racines, garde, savoir, &actions, &decrits)
}

/// Lot 1.77 : la place des copies (octets) d'une construction annoncée ; au-delà du plafond : arrêt (rien n'est
/// téléchargé). Une lecture impossible (lien, trop de fichiers) : arrêt prudent.
pub fn estimer_construction(vu: PlanVu, jeu: &std::path::Path) -> PlanVu {
    let PlanVu::Pret { construction: Some(c), .. } = &vu else { return vu };
    let Some(r) = c.reecrit.clone() else { return vu };
    match crate::mods_construction::estimer_copies(jeu, &r) {
        Ok((o, _)) if o > crate::mods_construction::COPIES_MAX_OCTETS => {
            PlanVu::Arret { message: format!("{} Rien n'est installé.", crate::mods_construction::TROP_A_PROTEGER), cause: "refuse".into() }
        }
        Ok((o, _)) => match vu {
            PlanVu::Pret { construction: Some(mut c), revision_plan, taille_decompressee, prerequis, compatibilite, signature, outils, outils_cles, avertissements, a_la_main, reglages, preset, p170, a_lancer, xmls } => {
                c.copies_octets = Some(o);
                PlanVu::Pret { revision_plan, taille_decompressee, prerequis, compatibilite, signature, outils, outils_cles, avertissements, a_la_main, reglages, preset, p170, construction: Some(c), a_lancer, xmls }
            }
            autre => autre,
        },
        Err(e) => PlanVu::Arret { message: format!("{e} Rien n'est installé."), cause: "refuse".into() },
    }
}

/// M3c : une lecture facultative : son résultat, ou `None` sur une erreur — SAUF un jeton refusé (401), qui remonte
/// toujours (jamais avalé).
pub fn garder_401<T>(r: Resultat<T>) -> Resultat<Option<T>> {
    match r {
        Ok(x) => Ok(Some(x)),
        Err(e @ Erreur::JetonRefuse(_)) => Err(e),
        Err(_) => Ok(None),
    }
}

/// M3c : les outils d'un plan prêt, à poser ou à mettre à jour, dont l'installation dépend du jeu
/// (`installation_selon`) d'après le registre (`None` : tous ceux à poser, pour savoir s'il faut lire le registre).
pub fn outils_selon_le_jeu(vu: &PlanVu, registre: Option<&nr::RegistreOutils>) -> Vec<String> {
    let PlanVu::Pret { outils, .. } = vu else { return Vec::new() };
    outils
        .iter()
        .filter(|o| o.etat != "deja_pose")
        .filter(|o| registre.is_none_or(|r| r.outil(&o.cle).is_some_and(|x| x.installation.first().is_some_and(|a| a["action"] == "installation_selon"))))
        .map(|o| o.cle.clone())
        .collect()
}

/// M3c : un plan prêt dont un outil ne peut pas être posé dans CE jeu (API graphique inconnue, jeu 32 bits ou programme
/// illisible) devient un ARRÊT, avec la raison en français simple : rien n'est téléchargé. Lit l'en-tête du programme.
pub fn arret_si_outil_impossible(vu: PlanVu, registre: &nr::RegistreOutils, savoir: &nr::SavoirNexus, racines: &crate::mods::Racines) -> PlanVu {
    for c in outils_selon_le_jeu(&vu, Some(registre)) {
        let Some(o) = registre.outil(&c) else { continue };
        if let Err(e) = crate::mods::installation_de_l_outil(o, savoir, racines) {
            return PlanVu::Arret { message: e.to_string(), cause: "refuse".into() };
        }
    }
    vu
}

/// Ce que le journal dit d'un plan : son état et sa révision (jamais un texte).
fn journal_plan(p: &PlanVu) -> String {
    match p {
        PlanVu::Pret { revision_plan, prerequis, .. } => format!("prêt (révision {revision_plan}, {} prérequis)", prerequis.len()),
        PlanVu::AChoisir { fomod } => format!("à choisir ({} étape(s))", fomod.etapes.len()),
        PlanVu::Arret { .. } => "arrêté".into(),
        PlanVu::ChoixInvalide { .. } => "choix invalide (400)".into(),
        PlanVu::PlanChange { nouveau, .. } => format!("changé (409) → {}", journal_plan(nouveau)),
    }
}

/// Ce que rend une pose : posée (le bilan), ou le plan a changé depuis l'accord (409 : relire, l'archive reste).
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum ResultatPose {
    /// Lot 1.77 : `construction` — la construction par l'outil (BodySlide) n'a pas abouti : ce qu'il faut dire (le mod est
    /// posé, « à activer » ; tout ce que l'outil avait fait est défait). `None` : rien à dire.
    Pose { bilan: crate::mods::Bilan, construction: Option<String> },
    PlanChange { plan: Box<PlanVu> },
}

/// L'archive téléchargée et vérifiée, puis le plan relu AVEC la révision acceptée et les mêmes choix. `Err(plan)` : le
/// plan a changé (409) — l'archive reste pour la suite. Tout autre plan qu'un `pret` : refusé.
#[allow(clippy::too_many_arguments)]
pub async fn archive_puis_plan(
    relais: &nr::Relais<'_>,
    source: &crate::source::Source,
    domaine: &str,
    mod_id: u64,
    file_id: u64,
    choix: Option<&[String]>,
    ids_recus: &[String],
    revision_plan: &str,
    version: &nr::VersionJeu,
    dossier_travail: &std::path::Path,
    arret: &std::sync::atomic::AtomicBool,
    progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
) -> Resultat<std::result::Result<(nr::ArchiveObtenue, nr::PlanNexus), PlanVu>> {
    archive_puis_plan_cible(relais, source, domaine, &nr::Cible::Nexus { mod_id, file_id }, None, choix, ids_recus, revision_plan, version, dossier_travail, arret, progres).await
}

/// Contrat 1.79 partie D : comme [`archive_puis_plan`], pour un fichier de Nexus OU un mod LOCAL gardé par Firehouse
/// (`public_attendu` : celui de la liste de l'accord, revérifié sur la fiche relue).
#[allow(clippy::too_many_arguments)]
pub async fn archive_puis_plan_cible(
    relais: &nr::Relais<'_>,
    source: &crate::source::Source,
    domaine: &str,
    cible: &nr::Cible,
    public_attendu: Option<&str>,
    choix: Option<&[String]>,
    ids_recus: &[String],
    revision_plan: &str,
    version: &nr::VersionJeu,
    dossier_travail: &std::path::Path,
    arret: &std::sync::atomic::AtomicBool,
    progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
) -> Resultat<std::result::Result<(nr::ArchiveObtenue, nr::PlanNexus), PlanVu>> {
    let archive = relais.telecharger_archive_cible(source, domaine, cible, public_attendu, None, dossier_travail, arret, progres).await?;
    match relais.plan_cible(domaine, cible, choix, ids_recus, Some(revision_plan), version).await? {
        // M3b : une archive à DÉPOSER (Fluffy) dont le nom d'origine n'est pas connu (reçue avant 0.246, ou nom vide) :
        // reçue de nouveau, UNE fois, pour lire son nom (seulement dans ce cas).
        nr::ReponsePlan::Pret(p) if archive.nom_d_origine.is_none() && plan_depose(&p) => {
            oublier_archive(&archive);
            let archive = relais.telecharger_archive_cible(source, domaine, cible, public_attendu, None, dossier_travail, arret, progres).await?;
            Ok(Ok((archive, p)))
        }
        nr::ReponsePlan::Pret(p) => Ok(Ok((archive, p))),
        nr::ReponsePlan::PlanChange { nouveau, .. } => Ok(Err(vu_du_plan(*nouveau))),
        autre => Err(match vu_du_plan(autre) {
            PlanVu::Arret { message, .. } => Erreur::Refus(message),
            PlanVu::ChoixInvalide { detail } => Erreur::Refus(format!("Ces choix ne vont pas ensemble : {detail}.")),
            _ => Erreur::Conflit(nr::PLAN_CHANGE.into()),
        }),
    }
}

/// M3b : un outil pour tout le PC que cette pose installe ou met à jour (Fluffy) ne doit pas être ouvert (un programme
/// lancé depuis son dossier) : refus, rien n'est posé.
pub fn outils_pc_fermes(op: Option<&crate::mods::OutilsPc>, outils: &[crate::mods::OutilFourni]) -> Resultat<()> {
    let Some(op) = op else { return Ok(()) };
    for f in outils.iter().filter(|f| f.outil.portee == "pc" && f.archive.is_some()) {
        if op.dossier_de(&f.outil.cle).is_ok_and(|d| !crate::lancement::processus_du_dossier(&d).is_empty()) {
            return Err(Erreur::Refus(format!("Ferme {}, puis réessaie. Rien n'est installé.", f.outil.nom.trim())));
        }
    }
    Ok(())
}

/// M3b : le plan dépose-t-il l'archive chez un outil (`deposer_archive`) ?
pub fn plan_depose(p: &nr::PlanNexus) -> bool {
    nr::analyser_actions(&p.actions).is_ok_and(|a| a.iter().any(|x| matches!(x, nr::ActionPlan::DeposerArchive { .. })))
}

/// M3b : retire de la garde de téléchargement une archive (et son nom noté) pour la recevoir de nouveau — une copie de
/// Frogtend : Firehouse garde l'archive.
pub fn oublier_archive(a: &nr::ArchiveObtenue) {
    let _ = std::fs::remove_file(&a.chemin);
    let _ = std::fs::remove_file(a.chemin.with_extension("nom"));
}

/// Ce que rend le téléchargement d'une archive : prête sur le PC (et le plan relu inchangé), ou le plan a changé.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum ResultatTelechargement {
    Pret,
    PlanChange { plan: Box<PlanVu> },
}

/// 🧩 Télécharge l'archive d'un fichier de mod sur le PC (après l'accord, AVANT l'abri des parties et la pose) et relit
/// le plan accepté. Rien n'est écrit dans le jeu. Ainsi l'abri (et le choix « continuer sans abri », valable une minute)
/// vient juste avant la pose, jamais avant un long téléchargement : la pose reprend l'archive déjà là, vérifiée.
/// M3a : les archives des OUTILS exigés par le plan (à poser, ou mise à jour acceptée) sont téléchargées aussi, chacune
/// revérifiée contre l'accord (`outils_acceptes` : `cle@revision`).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_telecharger(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    mod_id: u64,
    file_id: u64,
    choix: Option<Vec<String>>,
    ids_recus: Vec<String>,
    revision_plan: String,
    suivi: u32,
    profil: Option<String>,
    outils_acceptes: Option<Vec<String>>,
    outils_maj: Option<Vec<String>>,
    pack: Option<bool>,
    mod_local: Option<String>,
) -> Resultat<ResultatTelechargement> {
    verifier_domaine_pc(&domaine)?;
    // Contrat 1.79 partie D : un mod local (identifiant revérifié AVANT tout appel), jamais dans un pack.
    let cible = nr::Cible::de(mod_id, file_id, mod_local.as_deref())?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let local = match &cible {
        nr::Cible::Local { mod_local } => Some(local_posable(&s.dossier, &domaine, mod_local, pack)?),
        nr::Cible::Nexus { .. } => None,
    };
    // M4a : pendant la pose d'un pack, le jeu est occupé par le pack lui-même (une seule occupation pour tout).
    let PourMod { j, garde, .. } = jeu_pour_un_mod_avec(&noyau, id, super::packs_pc::pack_exige(&noyau, &s, id, pack)?).await?;
    let _travail = TravailPc::prendre(&s.dossier, id)?;
    refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let version = nr::VersionJeu { boutique: boutique_nexus(&j), affichee: None, exe: version_du_jeu(&s, &relais, &j, &domaine).await? };
    let choix = choix_nets(choix);
    let arret = std::sync::atomic::AtomicBool::new(false);
    let progres = suivi_mod(&app, suivi);
    let travail = dossier_de_travail(&s.dossier, &garde, local.as_ref());
    let r = archive_puis_plan_cible(&relais, &s.source, &domaine, &cible, local.as_ref().map(|m| m.public.as_str()), choix.as_deref(), &ids_recus, &revision_plan, &version, &travail, &arret, &progres).await;
    if let Err(e) = &r {
        oublier_locaux_si_public_change(&s.dossier, &domaine, e);
    }
    let r = match r {
        Ok(Ok((_, plan))) => {
            let (acceptes, maj) = (outils_acceptes.unwrap_or_default(), outils_maj.unwrap_or_default());
            let op = outils_pc(&app).ok();
            // m1 : un trainer exigé par le plan dans un jeu à anti-triche est refusé dès ici (au mieux), sans être
            // téléchargé ; la pose (`mods_pc_poser`) refait le calcul et le refuse de toute façon.
            let cles = cles_d_outils_du_plan(&plan);
            let trainer_refuse = if !cles.is_empty() && super::packs_pc::demande_un_trainer(&s, &relais, &cles).await {
                super::trainer_refuse_au_mieux(&noyau, &relais, id, &domaine, boutique_nexus(&j).as_deref()).await
            } else {
                None
            };
            outils_pour_la_pose(&s, &relais, &plan, &garde, op.as_ref(), &acceptes, &maj, &arret, &progres, trainer_refuse.as_deref()).await.map(|_| Ok(()))
        }
        Ok(Err(plan)) => Ok(Err(plan)),
        Err(e) => Err(e),
    };
    noyau.journaliser(&format!(
        "{} : archive {}",
        cible.journal(&domaine),
        match &r {
            Ok(Ok(_)) => "reçue et vérifiée",
            Ok(Err(_)) => "reçue, plan changé (409)",
            Err(_) => "pas reçue",
        }
    ));
    match r? {
        Ok(()) => Ok(ResultatTelechargement::Pret),
        Err(plan) => {
            let plan = plan_complete(&s, &relais, plan, Some(&garde), outils_pc(&app).ok().map(|o| o.garde).as_deref()).await;
            Ok(ResultatTelechargement::PlanChange { plan: Box::new(plan) })
        }
    }
}

/// Les clés des outils que le plan installe (sans doublon ; un plan illisible : aucune, `analyser_actions` le refuse).
fn cles_d_outils_du_plan(plan: &nr::PlanNexus) -> Vec<String> {
    let mut cles: Vec<String> = Vec::new();
    for a in nr::analyser_actions(&plan.actions).unwrap_or_default() {
        if let nr::ActionPlan::InstallerOutil(c) = a {
            if !cles.contains(&c) {
                cles.push(c);
            }
        }
    }
    cles
}

/// M3a : les outils exigés par un plan prêt (`installer_outil`), d'après le registre du profil : chacun dans le registre
/// (sinon refus), de portée `jeu`, et — s'il faut le poser ou le mettre à jour — accepté par la personne à CETTE
/// révision (`cle@revision` ; une autre : relire et redire oui), puis son archive téléchargée et vérifiée. Rend les
/// outils fournis à la pose et les archives (retirées après une pose réussie). Un 409 `archive_changee` : le registre
/// gardé est oublié (relu à la prochaine lecture).
#[allow(clippy::too_many_arguments)]
pub async fn outils_pour_la_pose(
    s: &crate::noyau::Session,
    relais: &nr::Relais<'_>,
    plan: &nr::PlanNexus,
    garde: &std::path::Path,
    outils_pc: Option<&crate::mods::OutilsPc>,
    acceptes: &[String],
    maj: &[String],
    arret: &std::sync::atomic::AtomicBool,
    progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
    trainer_refuse: Option<&str>,
) -> Resultat<(Vec<crate::mods::OutilFourni>, Vec<nr::ArchiveObtenue>)> {
    nr::analyser_actions(&plan.actions)?;
    let cles = cles_d_outils_du_plan(plan);
    if cles.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let registre = registre_outils(s, relais).await?;
    // Lot 1.77 : l'outil à lancer revérifié contre le registre du moment, AVANT tout téléchargement.
    let decrits: Vec<&nr::OutilNexus> = cles.iter().filter_map(|c| registre.outil(c)).collect();
    crate::mods::construction_annoncee(&nr::analyser_actions(&plan.actions)?, &decrits)?;
    let (mut fournis, mut archives) = (Vec::new(), Vec::new());
    for c in &cles {
        let o = registre.outil(c).ok_or_else(|| Erreur::Refus("Ce mod demande un outil que Firehouse ne décrit pas (ou plus) : rien n'est installé.".into()))?;
        // Seb, 08/12 : un trainer dans un jeu à anti-triche reste refusé (`trainer_refuse` : son message), avant tout
        // téléchargement.
        if let (Some(m), Some(_)) = (trainer_refuse, o.trainer.as_ref()) {
            return Err(Erreur::Refus(m.to_string()));
        }
        let g = crate::mods::garde_de_l_outil(o, garde, outils_pc)?;
        let besoin = crate::mods::besoin_outil(g, o, maj.contains(c))?;
        if besoin == crate::mods::BesoinOutil::Rien {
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
                    oublier_registre(&s.dossier);
                }
                return Err(e);
            }
        };
        fournis.push(crate::mods::OutilFourni { outil: o.clone(), archive: Some(a.chemin.clone()) });
        archives.push(a);
    }
    Ok((fournis, archives))
}

/// M3a : un plan vu, complété des outils qu'il exige (d'après le registre du profil ; un 409 imbriqué aussi). Un outil
/// inconnu du registre, ou de portée `pc` (pas encore géré) : ARRÊT, rien n'est téléchargé.
pub fn completer_outils(vu: PlanVu, registre: Option<&nr::RegistreOutils>, garde: Option<&std::path::Path>, garde_pc: Option<&std::path::Path>) -> PlanVu {
    match vu {
        PlanVu::Pret { revision_plan, taille_decompressee, prerequis, compatibilite, signature, outils_cles, avertissements, a_la_main, reglages, preset, p170, a_lancer, xmls, .. } => {
            if a_lancer.is_some() && outils_cles.is_empty() {
                return PlanVu::Arret { message: crate::mods_outils::commande_hors_regles().to_string(), cause: "illisible".into() };
            }
            let mut outils = Vec::new();
            let mut construction = None;
            if !outils_cles.is_empty() {
                let Some(r) = registre else {
                    return PlanVu::Arret {
                        message: "Firehouse ne dit pas quels outils il sert en ce moment : réessaie plus tard. Rien n'est installé.".into(),
                        cause: "autre".into(),
                    };
                };
                for c in &outils_cles {
                    match r.outil(c) {
                        None => return PlanVu::Arret { message: "Ce mod demande un outil que Firehouse ne décrit pas : rien n'est installé.".into(), cause: "illisible".into() },
                        // M3b : un outil de portée `pc` (Fluffy) : son état dans la garde des outils du PC ; une portée
                        // inconnue : arrêt.
                        Some(o) if o.portee == "pc" => outils.push(OutilVu::de(o, garde_pc)),
                        Some(o) if o.portee != "jeu" => {
                            return PlanVu::Arret { message: crate::mods_outils::pas_encore_gere("un outil d'une portée inconnue").to_string(), cause: "refuse".into() }
                        }
                        Some(o) => outils.push(OutilVu::de(o, garde)),
                    }
                }
                // Lot 1.77 : l'outil à lancer, revérifié contre le registre (commande, paramètres de sa liste) AVANT tout
                // téléchargement ; un écart : arrêt.
                let decrits: Vec<&nr::OutilNexus> = outils_cles.iter().filter_map(|c| r.outil(c)).collect();
                let mut vues: Vec<nr::ActionPlan> = outils_cles.iter().cloned().map(nr::ActionPlan::InstallerOutil).collect();
                vues.extend(a_lancer.iter().cloned().map(nr::ActionPlan::ExecuterOutil));
                match crate::mods::construction_annoncee(&vues, &decrits) {
                    Ok(Some((nom, c))) => construction = Some(ConstructionVu { outil: nom, duree_max_s: c.delai_max_s, copies_octets: None, reecrit: c.reecrit.clone() }),
                    Ok(None) => {}
                    Err(e) => return PlanVu::Arret { message: e.to_string(), cause: "illisible".into() },
                }
            }
            PlanVu::Pret { revision_plan, taille_decompressee, prerequis, compatibilite, signature, outils, outils_cles, avertissements, a_la_main, reglages, preset, p170, construction, a_lancer, xmls }
        }
        PlanVu::PlanChange { detail, nouveau } => PlanVu::PlanChange { detail, nouveau: Box::new(completer_outils(*nouveau, registre, garde, garde_pc)) },
        autre => autre,
    }
}

/// Un plan vu (ou celui d'un 409 imbriqué) exige-t-il des outils ?
fn exige_des_outils(vu: &PlanVu) -> bool {
    match vu {
        PlanVu::Pret { outils_cles, .. } => !outils_cles.is_empty(),
        PlanVu::PlanChange { nouveau, .. } => exige_des_outils(nouveau),
        _ => false,
    }
}

/// `completer_outils`, le registre lu seulement si le plan exige des outils.
async fn plan_complete(s: &crate::noyau::Session, relais: &nr::Relais<'_>, vu: PlanVu, garde: Option<&std::path::Path>, garde_pc: Option<&std::path::Path>) -> PlanVu {
    if !exige_des_outils(&vu) {
        return vu;
    }
    let registre = registre_outils(s, relais).await.ok();
    completer_outils(vu, registre.as_ref(), garde, garde_pc)
}

/// M3a : note les retours de pose d'une opération (outils posés ou en échec, puis le mod) dans la file du profil, puis
/// les envoie en fond (hors ligne : gardés, renvoyés plus tard). Jamais un chemin ni un texte : des codes.
#[allow(clippy::too_many_arguments)]
fn noter_retours_pose(app: &AppHandle, s: &std::sync::Arc<crate::noyau::Session>, domaine: &str, mod_id: u64, file_id: u64, plan: &nr::PlanNexus, version_exe: Option<String>, r: &Resultat<crate::mods::Bilan>, suivi: &crate::mods::SuiviPose) {
    let le = crate::mods_outils::iso_utc(nr::maintenant_unix());
    let base = nr::Retour {
        jeu: domaine.to_string(),
        mod_id: None,
        file_id: None,
        outil: None,
        revision_plan: plan.revision_plan.clone(),
        revision_savoir: plan.revision_savoir.clone(),
        version_exe,
        evenement: String::new(),
        code: None,
        le,
    };
    // Le code noté là où le refus s'est produit ; à défaut, le repli (`inconnu`).
    // Lot 1.77 : une pose réussie dont la construction par l'outil n'a pas abouti : `pose_ok` avec le code de l'outil.
    let code = match r {
        Err(e) => Some(suivi.code.unwrap_or_else(|| crate::retours_pose::code_de(e)).to_string()),
        Ok(_) => suivi.code_outil.map(String::from),
    };
    for c in &suivi.outils_poses {
        let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { outil: Some(c.clone()), evenement: "outil_pose_ok".into(), ..base.clone() });
    }
    if let Some(c) = &suivi.outil_en_echec {
        let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { outil: Some(c.clone()), evenement: "outil_pose_echec".into(), code: code.clone().filter(|_| r.is_err()), ..base.clone() });
    }
    let evenement = if r.is_ok() { "pose_ok" } else { "pose_echec" };
    let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { mod_id: Some(mod_id), file_id: Some(file_id), evenement: evenement.into(), code, ..base });
    envoyer_retours_en_fond(app, s);
}

/// Le jeu est libre À L'INSTANT (aucun programme lancé depuis son dossier, aucune partie suivie) ; vérifié avant et
/// APRÈS l'abri des parties (qui a pu durer).
pub(crate) async fn jeu_libre_maintenant(app: &AppHandle, dossier: &std::path::Path, id: i64) -> Resultat<()> {
    let partie = app.state::<crate::menu_jeu::MenuJeu>().partie().is_some_and(|p| p.jeu == id);
    let d2 = dossier.to_path_buf();
    tauri::async_runtime::spawn_blocking(move || crate::mods::jeu_libre_pour_une_pose(&d2, partie))
        .await
        .map_err(|_| Erreur::Disque("La vérification du jeu s'est arrêtée brutalement.".into()))?
}

/// Lot LO (Seb, 15/12) : le lanceur de la boutique DE CE JEU (Steam, Epic Games Launcher, GOG Galaxy) est-il ouvert ?
/// Son nom affiché, ou `None` (jeu sans boutique, pas installé, lanceur fermé). Seulement pour le DIRE dans l'accord
/// d'une pose : jamais un refus, jamais une fermeture. Seul le relevé des processus décide (le registre n'est pas lu).
#[tauri::command]
pub async fn lanceur_du_jeu_ouvert(noyau: State<'_, Noyau>, id: i64) -> Resultat<Option<String>> {
    let j = noyau.jeu_visible(id).await?;
    let Some(i) = j.installation.as_ref() else { return Ok(None) };
    let Some(b) = i.boutique.as_ref() else { return Ok(None) };
    let (source, dossier) = (b.source.clone(), std::path::PathBuf::from(&i.dossier));
    tauri::async_runtime::spawn_blocking(move || crate::lancement::lanceur_ouvert(&source, &dossier).map(String::from))
        .await
        .map_err(|_| Erreur::Disque("La lecture des programmes ouverts s'est arrêtée brutalement.".into()))
}

/// M3a : envoie la file des retours du profil, en fond (jamais pour une session remplacée).
pub fn envoyer_retours_en_fond(app: &AppHandle, s: &std::sync::Arc<crate::noyau::Session>) {
    let (app, s) = (app.clone(), s.clone());
    tauri::async_runtime::spawn(async move {
        if s.est_perimee() {
            return;
        }
        if let Ok(c) = client_relais(&s) {
            let relais = nr::Relais::nouveau(c);
            // Le journal : des nombres seulement (« retours : n reçus, m ignorés »).
            if let Ok(b) = crate::retours_pose::envoyer(&relais, &s.dossier, nr::maintenant_unix()).await {
                if let Some(t) = b.ligne_journal() {
                    app.state::<Noyau>().journaliser(&t);
                }
            }
        }
    });
}

/// 🧩 Pose un fichier de mod (la personne a dit oui, au plan accepté `revision_plan` avec ces `choix`). Dans l'ordre :
/// jeu prêt à recevoir un mod (risque d'un jeu de boutique en ligne, anti-triche), savoir revérifié, archive téléchargée
/// et vérifiée (progression `mod-progres`), plan relu avec la révision acceptée (409 → rendu à l'écran, l'archive
/// reste), M3a : outils du plan revérifiés contre l'accord et leurs archives là ; puis jeu occupé d'un seul tenant, libre
/// (aucun programme ouvert, aucune partie), parties à l'abri (« continuer sans abri » reste un choix de la personne),
/// revérifié chez sa boutique — UNE occupation et UN abri pour tout —, puis outils, réglages (`ini_cle`), fichiers du mod
/// et activation (tout échec défait ce qui vient d'être posé), les archives retirées après une pose réussie, et le
/// retour de pose noté. Les prérequis du plan doivent déjà être posés par Frogtend (l'écran les pose d'abord).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_poser(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    mod_id: u64,
    file_id: u64,
    mod_nom: String,
    fichier: String,
    choix: Option<Vec<String>>,
    ids_recus: Vec<String>,
    revision_plan: String,
    avertissement_accepte: Option<bool>,
    risque_accepte: Option<bool>,
    suivi: u32,
    profil: Option<String>,
    outils_acceptes: Option<Vec<String>>,
    outils_maj: Option<Vec<String>>,
    pack: Option<bool>,
    mod_local: Option<String>,
) -> Resultat<ResultatPose> {
    verifier_domaine_pc(&domaine)?;
    // Contrat 1.79 partie D : un mod local (identifiant revérifié AVANT tout appel), jamais dans un pack.
    let cible = nr::Cible::de(mod_id, file_id, mod_local.as_deref())?;
    let jr = cible.journal(&domaine);
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let local = match &cible {
        nr::Cible::Local { mod_local } => Some(local_posable(&s.dossier, &domaine, mod_local, pack)?),
        nr::Cible::Nexus { .. } => None,
    };
    // M4a : la pose d'un élément de PACK — le jeu est déjà occupé par le pack (`mods_pc_pack_debut`) et ses parties déjà
    // à l'abri : ni une seconde occupation, ni un second abri. Sans pack tenu par ce profil : refusé.
    let dans_un_pack = super::packs_pc::pack_exige(&noyau, &s, id, pack)?;
    let PourMod { j, dossier, garde, steam, epic, .. } = jeu_pour_un_mod_avec(&noyau, id, dans_un_pack).await?;
    let _travail = TravailPc::prendre(&s.dossier, id)?;
    refuser_si_pose_manuelle(&s, id, &domaine)?;
    // Contrat 1.67 : le savoir du DOMAINE POSÉ, lu UNE fois (une erreur de lecture remonte telle quelle), décide aussi
    // du risque.
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let racines = crate::mods::Racines::du_systeme(&dossier);
    let (savoir, vu) = lire_savoir(&relais, &domaine, Some(racines.clone()), boutique_nexus(&j).as_deref()).await?;
    retenir_exe_du_savoir(&s.dossier, id, &domaine, &savoir);
    // Tout jeu PC (Seb, 08/12) : anti-triche connu = accord exigé ; jeu de boutique en ligne ou inconnu = accord aussi.
    // Un élément de pack reprend le risque calculé UNE fois par `mods_pc_pack_debut` (même domaine ; le jeu est tenu
    // par le pack depuis) : ni le dossier du jeu ni `/triche` ne sont relus pour chaque élément.
    let accepte = risque_accepte.unwrap_or(false);
    // B1 : le risque gardé ne vaut que s'il connaît déjà un anti-triche, ou si le savoir relu ne dit pas `present`.
    let du_pack = if dans_un_pack {
        super::reprendre_risque_du_pack(super::packs_pc::risque_du_pack(&noyau, &s.profil.id, id, &domaine), savoir.anti_triche_servi())
    } else {
        None
    };
    let risque = match du_pack {
        Some(rp) => {
            refus_mod(&rp.r, rp.boutique, accepte)?;
            rp.r
        }
        None => {
            let (r, _) = risque_mod_avec_savoir(&noyau, id, Ok(savoir.anti_triche_servi().cloned()), accepte).await?;
            r
        }
    };
    if !vu.utilisable() {
        return Err(Erreur::Refus(vu.motif_sans_pose()));
    }
    retenir_version(&s.dossier, id, &domaine, vu.version_exe.clone());
    retenir_parties_du_savoir(&noyau, &s, id, &savoir);
    let version = nr::VersionJeu { boutique: boutique_nexus(&j), affichee: None, exe: vu.version_exe.clone() };
    let choix = choix_nets(choix);
    let arret = std::sync::atomic::AtomicBool::new(false);
    let progres = suivi_mod(&app, suivi);
    let travail = dossier_de_travail(&s.dossier, &garde, local.as_ref());
    let r = archive_puis_plan_cible(&relais, &s.source, &domaine, &cible, local.as_ref().map(|m| m.public.as_str()), choix.as_deref(), &ids_recus, &revision_plan, &version, &travail, &arret, &progres).await;
    if let Err(e) = &r {
        oublier_locaux_si_public_change(&s.dossier, &domaine, e);
    }
    let (archive, plan) = match r {
        Ok(Ok(x)) => x,
        Ok(Err(nouveau)) => {
            noyau.journaliser(&format!("{jr} : plan changé depuis l'accord (409), rien n'est posé"));
            let plan = plan_complete(&s, &relais, nouveau, Some(&garde), outils_pc(&app).ok().map(|o| o.garde).as_deref()).await;
            return Ok(ResultatPose::PlanChange { plan: Box::new(plan) });
        }
        Err(e) => {
            noyau.journaliser(&format!("{jr} non posé, jeu {id} (avant la pose)"));
            return Err(e);
        }
    };
    // M3a : les outils du plan, revérifiés contre l'accord, leurs archives sur le PC (déjà là : reprises telles quelles).
    let maj = outils_maj.unwrap_or_default();
    // M3b : le dossier des outils de mods réglé (sinon proposé) et la garde des outils du PC.
    let op = outils_pc(&app).ok();
    // Un trainer exigé par le plan, dans un jeu à anti-triche : refusé (Seb, 08/12), dit tel quel, rien n'est posé.
    let trainer_refuse = refus_trainer(&risque);
    // Lot 1.77 (S10) : la construction et les réglages XML résolus depuis le savoir et le registre AVANT de télécharger
    // le moindre outil.
    if let Err(e) = verifier_construction_du_plan(&s, &relais, &plan, &racines, &garde, &savoir).await {
        noyau.journaliser(&format!("{jr} non posé, jeu {id} (outil à lancer hors règles)"));
        return Err(e);
    }
    let (outils, archives_outils) = match outils_pour_la_pose(&s, &relais, &plan, &garde, op.as_ref(), &outils_acceptes.unwrap_or_default(), &maj, &arret, &progres, trainer_refuse.as_deref()).await {
        Ok(x) => x,
        Err(e) => {
            noyau.journaliser(&format!("{jr} non posé, jeu {id} (outils pas prêts)"));
            return Err(e);
        }
    };
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    // M3b : un outil pour tout le PC à poser ou mettre à jour (Fluffy) ne doit pas être ouvert.
    if let Err(e) = outils_pc_fermes(op.as_ref(), &outils) {
        noyau.journaliser(&format!("{jr} non posé, jeu {id} (outil du PC ouvert)"));
        return Err(e);
    }
    // La fiche française du mod, lue une fois : les noms des prérequis, et son court résumé noté au manifeste (montré
    // dans « Mes mods », même hors ligne). Une fiche illisible ou absente n'empêche jamais la pose.
    // Contrat 1.79 partie D : un mod local n'a pas de fiche de Nexus (rien n'est demandé).
    let fiche = if local.is_some() { None } else { relais.fiche(&domaine, mod_id).await.ok().flatten() };
    let fiche_fr = fiche.as_ref().and_then(crate::mods::FicheCourte::de);
    // Le manifeste est COMMUN à tous les profils du PC : le nom d'un mod réservé (mod local `reserve`, ou mod de Nexus
    // dont la fiche dit `adulte`) y est remplacé par un libellé neutre.
    let admin = noyau.est_admin().await;
    let (mod_nom, fichier) = noms_pour_le_manifeste(&mod_nom, &fichier, archive.nom_d_origine.as_deref(), local.as_ref(), fiche.as_ref(), admin);
    let noms_prerequis = fiche.and_then(|f| f.prerequis).map(|p| p.nexus.into_iter().map(|x| (x.mod_id, x.nom)).collect()).unwrap_or_default();
    // Lot 1.77 : le nom de l'outil lancé pendant la pose (pour dire une construction qui n'aboutit pas).
    let decrits: Vec<&nr::OutilNexus> = outils.iter().map(|f| &f.outil).collect();
    let nom_construction = crate::mods::construction_annoncee(&nr::analyser_actions(&plan.actions).unwrap_or_default(), &decrits).ok().flatten().map(|(n, _)| n).unwrap_or_else(|| "l'outil".into());
    drop(decrits);
    // À partir d'ici, tout échec est un retour de pose (`pose_echec` avec son code).
    let mut suivi_pose = crate::mods::SuiviPose::default();
    // Le code d'un refus noté ICI (occupation, jeu ouvert, abri), avant la pose elle-même.
    let mut code_ici: Option<&'static str> = None;
    let r: Resultat<crate::mods::Bilan> = async {
        // Course jeu/mod : occupé d'un seul tenant, puis libre (l'archive a pu mettre longtemps à venir). M4a : dans un
        // pack, l'occupation et l'abri sont ceux du pack (faits une fois, à son début) ; le jeu est revérifié libre.
        // Dans un pack, une occupation EN PLUS de celle du pack (compteur à 2), tenue jusqu'à la fin de l'écriture : même
        // si le pack est rendu entre-temps (profil changé, délai), le jeu reste occupé pendant que ce mod s'écrit.
        let _occupe = if dans_un_pack {
            noyau.occuper(id)
        } else {
            noyau.occuper_si_libre(id).ok_or_else(|| {
                code_ici = Some("jeu_occupe");
                Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into())
            })?
        };
        jeu_libre_maintenant(&app, &dossier, id).await.inspect_err(|_| code_ici = Some("jeu_occupe"))?;
        if !dans_un_pack {
            abriter_tout_avant_mod(&noyau, id, steam.is_some()).await.inspect_err(|_| code_ici = Some("abri_impossible"))?;
            // L'abri a pu durer : le jeu est toujours libre (revérifié APRÈS l'abri).
            jeu_libre_maintenant(&app, &dossier, id).await.inspect_err(|_| code_ici = Some("jeu_occupe"))?;
        } else {
            super::packs_pc::pack_exige(&noyau, &s, id, Some(true)).inspect_err(|_| code_ici = Some("jeu_occupe"))?;
        }
        // L'abri a pu durer : la session est toujours celle de l'accord (sinon rien n'est posé).
        if s.est_perimee() {
            return Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into()));
        }
        boutique_inchangee(&j, &dossier, &steam, &epic)?;
        let demande = crate::mods::DemandeNexus {
            domaine: domaine.clone(),
            mod_id,
            file_id,
            mod_local: cible.mod_local().map(String::from),
            mod_nom: mod_nom.trim().chars().take(200).collect(),
            fichier: fichier.trim().chars().take(260).collect(),
            sha256_archive: archive.sha256.clone(),
            quand: crate::noyau::maintenant(),
            steam_buildid: steam.clone().flatten(),
            version_epic: epic.clone().flatten(),
            version_jeu: vu.version_exe.clone(),
            avertissement_accepte: avertissement_accepte.unwrap_or(false),
            prerequis_poses: crate::mods::mods_nexus_poses(&garde, &domaine),
            noms_prerequis,
            revision_plan_acceptee: Some(revision_plan.clone()),
            outils,
            outils_maj: maj,
            outils_pc: op.clone(),
            nom_archive: archive.nom_d_origine.clone(),
            // M4a : les choix FOMOD de cette pose, notés au manifeste (« Garder ma sélection comme pack »).
            choix: choix.clone(),
            fiche_fr: fiche_fr.clone(),
        };
        let (g, a, sv, pl) = (garde.clone(), archive.chemin.clone(), savoir.clone(), plan.clone());
        let p2 = progres.clone();
        // Juste avant d'écrire : toujours la session de l'accord.
        if s.est_perimee() {
            return Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into()));
        }
        // M3b : revérifié juste avant d'écrire (l'abri a pu durer).
        outils_pc_fermes(demande.outils_pc.as_ref(), &demande.outils)?;
        let racines2 = racines.clone();
        let (r, suivi) = tauri::async_runtime::spawn_blocking(move || {
            let mut suivi = crate::mods::SuiviPose::default();
            let r = crate::mods::installer_plan_nexus_complet(&racines2, &g, &a, &sv, &pl, &demande, &mut suivi, &p2);
            (r, suivi)
        })
        .await
        .map_err(|_| Erreur::Disque("L'installation du mod s'est arrêtée brutalement.".into()))?;
        suivi_pose = suivi;
        r
    }
    .await;
    // Les archives partent après une pose réussie (Firehouse les garde) ; sinon elles restent pour reprendre sans
    // retélécharger.
    let _ = archive.retirer_apres_pose(r.is_ok());
    // M3b : un dépôt refusé faute de nom d'origine : le nom vide noté est oublié (l'archive sera reçue de nouveau).
    if r.is_err() && archive.nom_d_origine.is_none() && plan_depose(&plan) {
        let _ = std::fs::remove_file(archive.chemin.with_extension("nom"));
    }
    for a in &archives_outils {
        let _ = a.retirer_apres_pose(r.is_ok());
    }
    match &r {
        Ok(b) => noyau.journaliser(&format!(
            "{jr} posé, jeu {id}, révision {revision_plan} ({} ajouté(s), {} remplacé(s) — originaux à l'abri ; {} outil(s) posé(s){})",
            b.ajoutes,
            b.remplaces,
            suivi_pose.outils_poses.len(),
            suivi_pose.code_outil.map(|c| format!(" ; construction : {c}{}, {} laissé(s)", suivi_pose.detail_outil.map(|d| format!(" ({d})")).unwrap_or_default(), suivi_pose.laisses_outil)).unwrap_or_default()
        )),
        Err(e) => noyau.journaliser(&format!(
            "{jr} non posé, jeu {id} (code {})",
            code_ici.or(suivi_pose.code).unwrap_or_else(|| crate::retours_pose::code_de(e))
        )),
    }
    // Ce qui n'a pas pu être défait (clés d'outil et étape) : dit au journal, jamais en silence.
    if !suivi_pose.echecs_defaite.is_empty() {
        noyau.journaliser(&format!("{jr} : défaite incomplète ({})", suivi_pose.echecs_defaite.join(", ")));
    }
    if suivi_pose.code.is_none() {
        suivi_pose.code = code_ici;
    }
    // M3c : un refus dû à un état de ce PC (un autre preset déjà choisi) n'est pas un retour de pose.
    if retour_de_pose_a_noter(&cible, &suivi_pose) {
        noter_retours_pose(&app, &s, &domaine, mod_id, file_id, &plan, vu.version_exe.clone(), &r, &suivi_pose);
    }
    let construction = suivi_pose.code_outil.map(|c| message_construction(c, &nom_construction, suivi_pose.detail_outil, suivi_pose.laisses_outil));
    r.map(|bilan| ResultatPose::Pose { bilan, construction })
}

/// Lot 1.77 : la construction par l'outil n'a pas abouti — dit en français simple (jamais un code ni un chemin).
/// `detail` : `eleve`, `jeu_ouvert`, `trop_de_fichiers`, `outil_modifie` ; `laisses` : les écarts que la défaite n'a pas
/// pu remettre (S5 : jamais « tout est défait » alors).
pub fn message_construction(code: &str, outil: &str, detail: Option<&str>, laisses: usize) -> String {
    let fin = format!("Le mod est posé, mais il reste à lancer « {outil} » et à construire ses fichiers.");
    let pas_lance = |pourquoi: String| format!("{pourquoi} {fin}");
    match (code, detail) {
        (_, Some("eleve")) => return pas_lance(format!("Frogtend tourne en administrateur : par prudence, il ne lance pas « {outil} » (qui aurait les mêmes droits). Relance Frogtend normalement pour la prochaine fois.")),
        (_, Some("outil_modifie")) => return pas_lance(format!("« {outil} » a changé depuis que Frogtend l'a posé (ou un autre programme est à côté de lui) : Frogtend ne le lance pas.")),
        (_, Some("jeu_ouvert")) => {
            return format!("Le jeu a été ouvert pendant que « {outil} » travaillait : Frogtend ne touche à rien tant qu'il tourne. Ferme le jeu : ce que « {outil} » a fait sera défait à la prochaine visite des mods de ce jeu. {fin}")
        }
        ("outil_version", _) => return pas_lance(format!("La version de « {outil} » posée dans ce jeu est trop ancienne : Frogtend ne la lance pas.")),
        _ => {}
    }
    let pourquoi = match (code, detail) {
        (_, Some("trop_de_fichiers")) => format!("« {outil} » a construit beaucoup trop de fichiers."),
        ("outil_delai", _) => format!("« {outil} » a mis trop de temps : Frogtend l'a arrêté."),
        ("outil_hors_liste", _) => format!("« {outil} » a touché à des fichiers qu'il ne devait pas toucher."),
        _ => format!("« {outil} » n'a pas réussi à construire les fichiers du mod."),
    };
    let defait = if laisses == 0 {
        "Tout ce qu'il avait fait est défait.".to_string()
    } else {
        format!("Frogtend a défait ce qu'il pouvait, mais certains fichiers ({laisses}) n'ont pas pu être remis comme avant : leurs copies sont gardées, et ce mod ne pourra être retiré qu'une fois remis.")
    };
    format!("{pourquoi} {defait} {fin}")
}

// ---------------------------------------------------------------------------------------------------------------
// M2d (04/12) : les DEMANDES (contrat 1.62, amendement « à la demande » et § 4 quater, exemples réels). Un jeu dont
// Firehouse n'a pas encore préparé les mods : la personne le demande (accord simple, rien n'est téléchargé sur le PC),
// Firehouse le prépare en fond. La demande est gardée PAR PROFIL et par jeu (`<profil>/mods-pc/demandes/<id>.json`),
// relue au plus une fois par minute (le rythme est tenu ICI, même après un redémarrage), jamais après `pret` ou
// `echec`. À `pret`, le jeu de Nexus est retenu pour ce profil et ce jeu, comme `mods_pc_jeu_nexus` le fait.
// ---------------------------------------------------------------------------------------------------------------

/// Au plus une relecture d'une demande par minute (contrat).
pub const RELECTURE_DEMANDE_S: u64 = 60;

/// Une demande gardée pour (profil, jeu) : la dernière réponse de Firehouse et l'heure où elle a été lue.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DemandeGardee {
    pub demande: nr::Demande,
    /// Secondes depuis 1970.
    pub lue_le: u64,
}

/// L'ANCIEN fichier d'une demande (avant 1.79 : une par jeu seul). Jamais effacé : relu tant qu'aucune demande n'a été
/// gardée pour son jeu de Nexus ([`lire_demande_pour`]).
fn fichier_demande(dossier_profil: &std::path::Path, id: i64) -> std::path::PathBuf {
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join("demandes").join(format!("{id}.json"))
}

/// Contrat 1.79 : la demande gardée par (profil, jeu, DOMAINE) — `<id>-<domaine>.json` ; sans jeu de Nexus connu,
/// `<id>-_.json` (« _ » n'est jamais dans un domaine).
fn fichier_demande_de(dossier_profil: &std::path::Path, id: i64, domaine: Option<&str>) -> std::path::PathBuf {
    let cle = domaine.filter(|d| nr::domaine_valable(d)).unwrap_or("_");
    dossier_profil.join(DOSSIER_JEUX_NEXUS).join("demandes").join(format!("{id}-{cle}.json"))
}

/// Une demande gardée relue (illisible ou pas valable : `None`).
fn lire_fichier_demande(f: &std::path::Path) -> Option<DemandeGardee> {
    let o = lire_borne(f, PLAFOND_PETIT_FICHIER)?;
    let g: DemandeGardee = serde_json::from_slice(&o).ok()?;
    let ok = g.demande.demande_id > 0
        && nr::ETATS_DEMANDE.contains(&g.demande.etat.as_str())
        && g.demande.jeu.as_deref().is_none_or(nr::domaine_valable)
        && (g.demande.etat != "pret" || g.demande.jeu.is_some());
    ok.then_some(g)
}

/// Contrat 1.79 : la demande gardée pour ce jeu, ce profil et ce jeu de Nexus (`None` : sans jeu de Nexus connu).
/// Migration douce : sans fichier pour ce domaine, l'ANCIEN `<id>.json` vaut pour le domaine qu'il visait — son `jeu`,
/// sinon le jeu de Nexus retenu (seulement pour une fiche à un seul jeu : dans une collection, rien n'est deviné). Rien
/// n'est effacé.
pub fn lire_demande_pour(dossier_profil: &std::path::Path, id: i64, domaine: Option<&str>) -> Option<DemandeGardee> {
    let f = fichier_demande_de(dossier_profil, id, domaine);
    if f.exists() {
        return lire_fichier_demande(&f);
    }
    let collection = collection_gardee(dossier_profil, id);
    let multiple = collection.multiple();
    // Une demande partie SANS jeu de Nexus connu (`<id>-_.json`), avant que ce jeu ne soit retenu : elle vaut pour ce
    // domaine si elle n'en vise aucun ou celui-ci (pour une collection : seulement celui-ci, jamais deviné). Sinon la
    // demande « disparaîtrait » (une 2e partirait, et la garde `pose_automatique: false` laisserait poser).
    if let Some(d) = domaine {
        if let Some(sans) = lire_fichier_demande(&fichier_demande_de(dossier_profil, id, None)) {
            let vise = sans.demande.jeu.as_deref();
            // Pour une collection, seulement un de SES jeux (jamais un jeu hors d'elle).
            if (vise == Some(d) && (!multiple || collection.contient(d))) || (vise.is_none() && !multiple) {
                return Some(sans);
            }
        }
    }
    let ancienne = lire_fichier_demande(&fichier_demande(dossier_profil, id))?;
    let origine = ancienne.demande.jeu.clone().or_else(|| (!multiple).then(|| lire_jeu_nexus(dossier_profil, id).map(|g| g.domaine)).flatten());
    (origine.as_deref() == domaine).then_some(ancienne)
}

/// La demande gardée pour ce jeu et ce profil, pour le jeu de Nexus qu'il suit ([`domaine_retenu_du_profil`]).
pub fn lire_demande_gardee(dossier_profil: &std::path::Path, id: i64) -> Option<DemandeGardee> {
    lire_demande_pour(dossier_profil, id, domaine_retenu_du_profil(dossier_profil, id).as_deref())
}

/// Une demande encore suivie (relue au plus une fois par minute) : ni `pret`, ni `echec`.
pub fn demande_suivie(d: &nr::Demande) -> bool {
    d.etat == "en_preparation" || d.etat == "attente_accord"
}

/// Faut-il relire cette demande chez Firehouse maintenant ? (suivie, et lue il y a une minute au moins ; une heure
/// gardée « dans le futur » — horloge reculée — vaut une lecture d'il y a longtemps, jamais un blocage.)
pub fn relire_demande_maintenant(g: &DemandeGardee, maintenant: u64) -> bool {
    demande_suivie(&g.demande) && (g.lue_le > maintenant || maintenant - g.lue_le >= RELECTURE_DEMANDE_S)
}

/// Le corps d'une demande pour un jeu (pur) : la fiche Firehouse (`media_id`, numéro positif), la boutique (GOG,
/// Steam), la base LaunchBox (`launchbox`), le titre, la version du programme si Frogtend l'a lue.
pub fn corps_demande(j: &crate::jeux_pc::JeuPc, launchbox: Option<i64>, version_exe: Option<String>) -> nr::CorpsDemande {
    let boutique = j.installation.as_ref().and_then(|i| i.boutique.as_ref());
    // Une clé de boutique qui n'est pas un numéro est omise (jamais toute la demande refusée pour elle).
    let cle = |source: &str| {
        boutique.filter(|b| b.source == source).map(|b| b.cle.trim().to_string()).filter(|c| !c.is_empty() && c.len() <= 20 && c.bytes().all(|b| b.is_ascii_digit()))
    };
    nr::CorpsDemande {
        jeu: None,
        media_id: (j.id > 0).then_some(j.id),
        gog_id: cle("gog"),
        steam_appid: cle("steam"),
        launchbox_id: launchbox.filter(|l| *l > 0).map(|l| l.to_string()),
        titre: j.titre.trim().chars().take(300).collect(),
        version_jeu: version_exe.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).map(|exe| nr::VersionDemande { exe }),
    }
}

/// Le numéro LaunchBox connu d'un jeu : celui de sa fiche Firehouse gardée (jeu de Firehouse), sinon celui de son
/// identification (jeu importé : seulement « exact » ou choisi par la personne).
fn launchbox_du_jeu(s: &crate::noyau::Session, id: i64) -> Option<i64> {
    let c = s.verrou();
    if id > 0 {
        if let Some(l) = c.fiche(id).ok().flatten().and_then(|f| f["launchbox_id"].as_i64()) {
            return Some(l);
        }
    }
    c.identification(id).ok().flatten().and_then(|(statut, lb, ..)| if statut == "exact" || statut == "choisi" { lb } else { None })
}

/// Une version du programme déjà lue pour ce jeu : celle de ce jeu de Nexus, sinon celle « du jeu » (fiche à un seul
/// jeu, ou jeu principal d'une collection — jamais celle d'un AUTRE jeu de la collection), sinon `None`.
fn version_connue(dossier_profil: &std::path::Path, id: i64, domaine: Option<&str>) -> Option<String> {
    if let Some(v) = domaine.and_then(|d| version_retenue(dossier_profil, id, d)).flatten() {
        return Some(v);
    }
    if domaine.is_some_and(|d| !vaut_pour_le_jeu(dossier_profil, id, d)) {
        return None;
    }
    version_du_jeu_lue(dossier_profil, id).flatten()
}

/// Garde la demande pour le jeu de Nexus qu'elle suit ([`domaine_retenu_du_profil`]) : voir [`garder_demande_pour`].
#[cfg(test)]
fn garder_demande(s: &crate::noyau::Session, id: i64, d: &nr::Demande, maintenant: u64) -> Resultat<nr::Demande> {
    garder_demande_pour(s, id, domaine_suivi(s, id).as_deref(), d, maintenant)
}

/// Garde la demande pour (profil, jeu, `domaine`) et rend la demande telle qu'elle est gardée (`jeux_nexus`
/// recontrôlé : jamais la forme brute). Contrat 1.79 : son `jeux_nexus` devient la collection gardée de ce jeu. À
/// `pret` :
/// - une COLLECTION : la demande est aussi notée pour son `jeu` s'il en fait partie (rien n'est retenu ni proposé :
///   le jeu se choisit dans le sélecteur) ; un `jeu` hors de la collection : rien de retenu ;
/// - une fiche à un seul jeu (besoin 72) : le jeu de Nexus est retenu seulement si AUCUN ne l'est pour ce profil et ce
///   jeu, ou si c'est le même (son nom est alors gardé) — un autre choix n'est JAMAIS écrasé en silence : l'écran propose
///   de l'utiliser ; la demande est aussi notée pour son `jeu` (relue quand il est retenu).
fn garder_demande_pour(s: &crate::noyau::Session, id: i64, domaine: Option<&str>, d: &nr::Demande, maintenant: u64) -> Resultat<nr::Demande> {
    let mut d = d.clone();
    if let Some(c) = retenir_collection_recue(s, id, d.jeux_nexus.as_ref()) {
        d.jeux_nexus = serde_json::to_value(&c.entrees).ok();
    }
    let g = DemandeGardee { demande: d.clone(), lue_le: maintenant };
    let octets = serde_json::to_vec(&g).map_err(|_| Erreur::Disque("La demande n'a pas pu être gardée.".into()))?;
    s.garder_fichier(&fichier_demande_de(&s.dossier, id, domaine), &octets)?;
    if let (true, Some(jeu)) = (d.etat == "pret", d.jeu.as_deref()) {
        let c = collection_gardee(&s.dossier, id);
        if c.multiple() {
            if c.contient(jeu) && domaine != Some(jeu) {
                s.garder_fichier(&fichier_demande_de(&s.dossier, id, Some(jeu)), &octets)?;
            }
            return Ok(d);
        }
        match lire_jeu_nexus(&s.dossier, id) {
            Some(g) if g.domaine != jeu => {}
            retenu => {
                let jg = JeuNexusGarde { domaine: jeu.to_string(), nom: retenu.and_then(|g| g.nom) };
                s.garder_fichier(&fichier_jeu_nexus(&s.dossier, id), &serde_json::to_vec(&jg).map_err(|_| Erreur::Disque("Le choix n'a pas pu être gardé.".into()))?)?;
            }
        }
        if domaine != Some(jeu) {
            s.garder_fichier(&fichier_demande_de(&s.dossier, id, Some(jeu)), &octets)?;
        }
    }
    Ok(d)
}

/// La pose est-elle refusée par la demande gardée pour ce jeu de Nexus (`pret` avec `pose_automatique: false`) ? Le
/// motif de Firehouse, tel quel.
pub fn pose_refusee_par_demande(g: Option<&DemandeGardee>, domaine: &str) -> Option<String> {
    let d = &g?.demande;
    if d.etat != "pret" || d.jeu.as_deref() != Some(domaine) || d.pose_automatique != Some(false) {
        return None;
    }
    Some(
        d.pose_motif
            .as_deref()
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .unwrap_or("Frogtend ne sait pas encore poser seul les mods de ce jeu : l'installation se fait à la main pour l'instant.")
            .to_string(),
    )
}

/// La garde des étapes d'un mod (accord, obtention, plan, téléchargement, pose) : refusée quand Firehouse a dit que
/// Frogtend ne pose pas seul les mods de ce jeu de Nexus (`pose_automatique: false`), avec son motif tel quel.
pub(crate) fn refuser_si_pose_manuelle(s: &crate::noyau::Session, id: i64, domaine: &str) -> Resultat<()> {
    // Contrat 1.79 : la demande de CE jeu de Nexus (une collection en a une par jeu).
    match pose_refusee_par_demande(lire_demande_pour(&s.dossier, id, Some(domaine)).as_ref(), domaine) {
        Some(m) => Err(Erreur::Refus(m)),
        None => Ok(()),
    }
}

/// Contrat 1.79 : le jeu de Nexus d'une demande — celui donné par l'écran (valable ; pour une collection, l'un de ses
/// jeux), sinon celui que suit ce jeu pour ce profil ([`domaine_retenu_du_profil`] : pour une collection, le jeu choisi).
fn domaine_de_la_demande(s: &crate::noyau::Session, id: i64, domaine: Option<String>) -> Resultat<Option<String>> {
    let Some(d) = domaine.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()) else { return Ok(domaine_suivi(s, id)) };
    if !nr::domaine_valable(&d) {
        return Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()));
    }
    let c = collection_du_jeu(s, id);
    if c.multiple() && !c.contient(&d) {
        return Err(Erreur::Refus("Ce jeu ne fait pas partie de la collection : rien n'est demandé.".into()));
    }
    Ok(Some(d))
}

/// 📨 Demande à Firehouse de préparer les mods de ce jeu (après l'accord simple de la personne ; rien n'est téléchargé
/// sur le PC). Une demande déjà suivie pour ce jeu et ce profil n'est jamais refaite : elle est rendue telle quelle.
/// Contrat 1.79 : par jeu de Nexus (`domaine` ; absent : celui que suit ce jeu) — une collection a une demande par jeu.
#[tauri::command]
pub async fn mods_pc_demander(noyau: State<'_, Noyau>, id: i64, profil: Option<String>, domaine: Option<String>) -> Resultat<nr::Demande> {
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let domaine = domaine_de_la_demande(&s, id, domaine)?;
    if let Some(g) = lire_demande_pour(&s.dossier, id, domaine.as_deref()).filter(|g| demande_suivie(&g.demande)) {
        return Ok(g.demande);
    }
    let mut corps = corps_demande(&j, launchbox_du_jeu(&s, id), version_connue(&s.dossier, id, domaine.as_deref()));
    // Besoin 72 : le jeu de Nexus de la demande, s'il y en a un (valable).
    corps.jeu = domaine.clone().filter(|d| nr::jeu_demande_valable(d));
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let r = relais.demander(&corps).await;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let d = match r {
        Ok(d) => d,
        Err(e) => {
            noyau.journaliser(&format!("mods nexus du jeu {id} : demande pas envoyée ou refusée"));
            return Err(e);
        }
    };
    let d = garder_demande_pour(&s, id, domaine.as_deref(), &d, nr::maintenant_unix())?;
    noyau.journaliser(&format!("mods nexus du jeu {id} : demande {} envoyée, état {}", d.demande_id, d.etat));
    Ok(d)
}

/// Ce que rend le suivi d'une demande : la demande (gardée), et son état d'avant quand il a changé (pour le journal).
pub struct Suivi {
    pub demande: Option<nr::Demande>,
    pub avant: Option<String>,
}

/// Le suivi d'une demande gardée (`None` : aucune) : relue chez Firehouse seulement si elle est suivie et que la
/// dernière TENTATIVE date d'une minute au moins. L'heure de la tentative est notée même en échec (une 500, une 400…
/// n'est jamais relue avant une minute), sauf réseau absent (rien n'est parti). 404 : la demande devient un échec dit
/// (la personne peut la refaire). 401 (jeton refusé) : l'erreur remonte (l'écran arrête de suivre). Toute autre
/// erreur : la dernière réponse gardée.
pub async fn suivre_demande(s: &crate::noyau::Session, relais: &nr::Relais<'_>, id: i64, maintenant: u64) -> Resultat<Suivi> {
    let domaine = domaine_suivi(s, id);
    suivre_demande_pour(s, relais, id, domaine.as_deref(), maintenant).await
}

/// Comme [`suivre_demande`], pour la demande de CE jeu de Nexus (contrat 1.79 : une par jeu d'une collection).
pub async fn suivre_demande_pour(s: &crate::noyau::Session, relais: &nr::Relais<'_>, id: i64, domaine: Option<&str>, maintenant: u64) -> Resultat<Suivi> {
    let garder_demande = |s: &crate::noyau::Session, id: i64, d: &nr::Demande, t: u64| garder_demande_pour(s, id, domaine, d, t);
    let Some(g) = lire_demande_pour(&s.dossier, id, domaine) else { return Ok(Suivi { demande: None, avant: None }) };
    if !relire_demande_maintenant(&g, maintenant) {
        return Ok(Suivi { demande: Some(g.demande), avant: None });
    }
    let r = relais.demande(g.demande.demande_id).await;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let d = match r {
        Ok(d) => d,
        Err(Erreur::Introuvable(m)) => nr::Demande { etat: "echec".into(), motif: Some(m), etape: None, estimation_min: None, ..g.demande.clone() },
        // Rien n'est parti : relu à l'appel suivant.
        Err(Erreur::Reseau(_)) => return Ok(Suivi { demande: Some(g.demande), avant: None }),
        Err(e) => {
            // La tentative est notée (même demande, nouvelle heure) : pas de nouvelle question avant une minute.
            garder_demande(s, id, &g.demande, maintenant)?;
            return match e {
                Erreur::JetonRefuse(_) => Err(e),
                _ => Ok(Suivi { demande: Some(g.demande), avant: None }),
            };
        }
    };
    let d = garder_demande(s, id, &d, maintenant)?;
    let avant = (d.etat != g.demande.etat).then(|| g.demande.etat.clone());
    Ok(Suivi { demande: Some(d), avant })
}

/// 📨 La demande gardée pour ce jeu et ce profil (`None` : aucune), relue chez Firehouse au plus une fois par minute
/// ([`suivre_demande`]). Sans client vers Firehouse (mode simulé) : la dernière réponse gardée. Contrat 1.79 : celle du
/// jeu de Nexus `domaine` (absent : celui que suit ce jeu).
#[tauri::command]
pub async fn mods_pc_demande(noyau: State<'_, Noyau>, id: i64, profil: Option<String>, domaine: Option<String>) -> Resultat<Option<nr::Demande>> {
    noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    meme_profil(&s, &profil)?;
    let domaine = domaine_de_la_demande(&s, id, domaine)?;
    let Ok(client) = client_relais(&s) else { return Ok(lire_demande_pour(&s.dossier, id, domaine.as_deref()).map(|g| g.demande)) };
    let r = suivre_demande_pour(&s, &nr::Relais::nouveau(client), id, domaine.as_deref(), nr::maintenant_unix()).await?;
    if let (Some(d), Some(_)) = (&r.demande, &r.avant) {
        noyau.journaliser(&format!("mods nexus du jeu {id} : demande {} → {}", d.demande_id, d.etat));
    }
    Ok(r.demande)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus_relais::exemples_162 as ex;
    use httpmock::prelude::*;

    /// ZR1-f1 : le programme d'un jeu se range par profil, RELATIF (jamais la version), et se relit ; un chemin douteux
    /// n'est jamais rangé ; un fichier abîmé ne donne rien.
    #[test]
    fn le_programme_du_jeu_se_range_par_profil_jamais_sa_version() {
        let d = tempfile::tempdir().unwrap();
        let (seb, lea) = (d.path().join("seb"), d.path().join("lea"));
        assert!(exes_retenus(&seb).is_empty());
        assert!(retenir_exe(&seb, -5, "jeu", "bin/x64/SkyrimSE.exe").unwrap());
        assert!(!retenir_exe(&seb, -5, "jeu", "bin/x64/SkyrimSE.exe").unwrap(), "inchangé : pas réécrit");
        for (racine, chemin) in [("jeu", "../hors.exe"), ("appdata_local", "x.exe"), ("jeu", "x.dll"), ("jeu", "C:/Windows/x.exe"), ("jeu", "jeu.bat"), ("jeu", "jeu.lnk")] {
            assert!(!retenir_exe(&seb, -6, racine, chemin).unwrap(), "{racine} {chemin}");
        }
        let l = exes_retenus(&seb);
        assert_eq!(l.len(), 1);
        assert_eq!(l[&-5], ExeRetenu { racine: "jeu".into(), chemin: "bin/x64/SkyrimSE.exe".into() });
        assert!(exes_retenus(&lea).is_empty(), "par profil");
        let texte = std::fs::read_to_string(seb.join(FICHIER_EXES)).unwrap();
        assert!(!texte.contains("1.") && !texte.contains("version"), "jamais la version : {texte}");
        assert!(!seb.join("programmes-des-jeux.json.tmp").exists());
        std::fs::write(seb.join(FICHIER_EXES), b"abime").unwrap();
        assert!(exes_retenus(&seb).is_empty());
    }

    /// ZR1-f1 (relecture lancement I1) : le programme du savoir est rangé DÈS sa lecture, même quand sa version n'a pas pu
    /// être lue (programme absent à ce moment) ; un échec d'écriture est noté au journal (le numéro du jeu seulement).
    #[test]
    fn le_programme_du_savoir_est_range_des_sa_lecture_meme_sans_version() {
        let d = tempfile::tempdir().unwrap();
        let profil = d.path().join("profils").join("seb-1");
        let savoir: nr::SavoirNexus = serde_json::from_str(ex::SAVOIR_CYBERPUNK_4415).unwrap();
        // Aucun programme sur le disque : aucune version lisible, mais le chemin est rangé.
        retenir_exe_du_savoir(&profil, -31613, "cyberpunk2077", &savoir);
        assert_eq!(exes_retenus(&profil)[&-31613], ExeRetenu { racine: "jeu".into(), chemin: "bin/x64/Cyberpunk2077.exe".into() });
        // Une écriture impossible (le provisoire est un dossier) : rien de rangé, une ligne au journal des données.
        std::fs::create_dir_all(profil.join("programmes-des-jeux.json.tmp")).unwrap();
        retenir_exe_du_savoir(&profil, -42, "cyberpunk2077", &savoir);
        assert!(!exes_retenus(&profil).contains_key(&-42));
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("jeu -42 : programme du jeu non rangé (écriture impossible)"), "{journal}");
        assert!(!journal.contains("Cyberpunk"), "jamais un chemin : {journal}");
    }

    /// ZR1-f1 : la version durable se relit sur le programme rangé (une DLL de Windows COPIÉE : seule lecture du dossier
    /// système), sans rien de gardé en mémoire.
    #[cfg(windows)]
    #[test]
    fn la_version_durable_se_relit_sur_le_programme_range() {
        let d = tempfile::tempdir().unwrap();
        let profil = d.path().join("profil");
        let dossier = d.path().join("Jeux").join("Skyrim");
        std::fs::create_dir_all(&dossier).unwrap();
        let systeme = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32").join("kernel32.dll");
        std::fs::copy(&systeme, dossier.join("SkyrimSE.exe")).unwrap();
        let j = crate::jeux_pc::JeuPc {
            id: -424242,
            version: 0,
            titre: "Skyrim".into(),
            plateforme: "Windows".into(),
            dossier: dossier.to_string_lossy().into(),
            etat: crate::jeux_pc::Etat::Telecharge,
            total: 0,
            fichiers: vec![],
            message: None,
            ajoute_le: "1".into(),
            ajoute_par: "seb".into(),
            installation: Some(crate::jeux_pc::Installation {
                dossier: dossier.to_string_lossy().into(),
                methode: crate::installation::Methode::Aucune,
                lanceur: None,
                fichier_du_jeu: None,
                installe_le: "1".into(),
                versions: vec![],
                boutique: Some(crate::jeux_pc::LancementBoutique { source: "epic".into(), cle: "ac82".into() }),
                extraits: vec![],
            }),
            temps_jeu: 0,
            derniere_partie: None,
        };
        assert_eq!(version_durable(&profil, &j), None, "rien de rangé : inconnue");
        retenir_exe(&profil, j.id, "jeu", "SkyrimSE.exe").unwrap();
        let v = version_durable(&profil, &j).expect("relue sur le programme");
        // Comparée à la copie elle-même (l'original de System32 peut annoncer une autre révision par ses ressources MUI).
        assert_eq!(Some(v), crate::mods::version_produit(&dossier.join("SkyrimSE.exe")));
    }

    fn relais<'a>(c: &'a crate::firehouse::Client, g: &'a std::sync::Mutex<nr::Garde>) -> nr::Relais<'a> {
        nr::Relais::avec(c, g, || 1_795_618_800)
    }

    /// MS1 : le nom d'un mod par la route 2 (forme du contrat 1.54, CET 107) ; inconnu, caché ou sans nom : `None`.
    #[test]
    fn ms1_le_nom_d_un_mod_par_la_route_2() {
        let m: nr::ModNexus = serde_json::from_value(crate::nexus_relais::exemples::mod_cet()).unwrap();
        assert_eq!(nom_du_mod(Some(&m)), Some("Cyber Engine Tweaks".to_string()));
        assert_eq!(nom_du_mod(None), None);
        let vide: nr::ModNexus = serde_json::from_value(serde_json::json!({"mod_id": 42731, "nom": "  \n "})).unwrap();
        assert_eq!(nom_du_mod(Some(&vide)), None);
        let long: nr::ModNexus = serde_json::from_value(serde_json::json!({"mod_id": 1, "nom": format!("  A   B {}", "x".repeat(300))})).unwrap();
        let n = nom_du_mod(Some(&long)).unwrap();
        assert!(n.starts_with("A B x") && n.chars().count() == 200);
    }

    /// MS1 : la commande lit la route 2 (`?prerequis=1`) ; un 404 (inconnu, ou adulte pour ce profil) rend `None`.
    #[tokio::test]
    async fn ms1_la_route_2_donne_le_nom_ou_rien() {
        let s = MockServer::start_async().await;
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107").query_param("prerequis", "1");
            t.status(200).json_body(crate::nexus_relais::exemples::mod_cet());
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/666");
            t.status(404).json_body(serde_json::json!({"ok": false, "code": "introuvable", "detail": "mod inconnu"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        assert_eq!(nom_du_mod(r.mod_nexus("cyberpunk2077", 107).await.unwrap().as_ref()), Some("Cyber Engine Tweaks".to_string()));
        assert_eq!(nom_du_mod(r.mod_nexus("cyberpunk2077", 666).await.unwrap().as_ref()), None);
    }

    /// Contrat 1.65 : seulement les versions CONNUES de CE profil (jamais celles d'un autre profil).
    #[test]
    fn versions_retenues_du_seul_profil() {
        let (a, b) = (std::path::PathBuf::from("profil-test-165-a"), std::path::PathBuf::from("profil-test-165-b"));
        retenir_version(&a, -11, "cyberpunk2077", Some("2.5".into()));
        retenir_version(&a, -12, "eldenring", None);
        retenir_version(&b, -13, "skyrim", Some("1.6".into()));
        let v = versions_retenues(&a);
        assert_eq!(v.into_iter().collect::<Vec<_>>(), vec![(-11, "2.5".to_string())]);
    }

    fn plan_de(t: &str) -> nr::ReponsePlan {
        let v = ex::v(t);
        let (d, m, f) = (v["jeu"].as_str().unwrap().to_string(), v["mod_id"].as_u64().unwrap(), v["file_id"].as_u64().unwrap());
        nr::lire_plan(&v, &d, m, f).unwrap()
    }

    #[test]
    fn un_plan_pret_se_lit_avec_ses_prerequis_et_sa_signature() {
        match vu_du_plan(plan_de(ex::PLAN_PREREQUIS)) {
            PlanVu::Pret { revision_plan, prerequis, compatibilite, signature, taille_decompressee, outils, outils_cles, avertissements, a_la_main, reglages, preset, p170, construction, a_lancer, xmls } => {
                assert_eq!(revision_plan, "7d73287e");
                assert!(construction.is_none() && a_lancer.is_none() && xmls.is_empty());
                // M3a : un plan 1.62 n'a ni outil, ni avertissement, ni geste à la main, ni réglage (ni preset : M3c).
                assert!(outils.is_empty() && outils_cles.is_empty() && avertissements.is_empty() && a_la_main.is_empty() && reglages == 0 && !preset);
                // MS3a : un plan d'avant 1.70 : aucune de ses clés (comportement d'avant gardé).
                assert_eq!(p170, Vu170::default());
                assert_eq!(prerequis, vec![PrerequisPlan { mod_id: 2380, file_id: None, facultatif: false }]);
                assert_eq!(compatibilite.and_then(|c| c.compatible), Some(true));
                assert_eq!((signature.len(), taille_decompressee), (16, Some(3_587_470)));
            }
            autre => panic!("{autre:?}"),
        }
        // Même actions → même signature ; d'autres → une autre.
        let s = |t: &str| match vu_du_plan(plan_de(t)) {
            PlanVu::Pret { signature, .. } => signature,
            autre => panic!("{autre:?}"),
        };
        assert_eq!(s(ex::PLAN_SKYRIM_PRET), s(ex::PLAN_SKYRIM_4415));
        assert_ne!(s(ex::PLAN_SKYRIM_PRET), s(ex::PLAN_CET));
    }

    #[test]
    fn un_plan_a_choisir_garde_ses_etapes_et_un_plan_arrete_le_dit() {
        match vu_du_plan(plan_de(ex::PLAN_SKYRIM_A_CHOISIR)) {
            PlanVu::AChoisir { fomod } => {
                assert_eq!(fomod.etapes.len(), 4);
                assert_eq!(fomod.etapes[2].selection, "au_plus_une");
            }
            autre => panic!("{autre:?}"),
        }
        // `a_la_main` : son texte affiché (jamais exécuté).
        let v = serde_json::json!({"etat": "a_la_main", "texte": "Copier le dossier à la main."});
        match vu_du_plan(nr::lire_plan(&v, "cyberpunk2077", 1, 2).unwrap()) {
            PlanVu::Arret { message, .. } => assert!(message.contains("à la main") && message.contains("Copier le dossier"), "{message}"),
            autre => panic!("{autre:?}"),
        }
        // Une action pas encore gérée (argument de lancement) : arrêt, rien n'est téléchargé.
        let mut v = ex::v(ex::PLAN_CET);
        v["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "argument_lancement", "valeur": "-skipStartScreen"}));
        assert!(matches!(vu_du_plan(nr::lire_plan(&v, "cyberpunk2077", 107, 168615).unwrap()), PlanVu::Arret { message, .. } if message.contains("argument_lancement")));
        // Compatibilité false/haute : arrêt avec la raison ; false/moyenne : prêt (l'écran avertit) ; nulle : inconnue.
        let mut v = ex::v(ex::PLAN_CET);
        v["compatibilite"] = serde_json::json!({"compatible": false, "certitude": "haute", "raison": "vise la 2.1"});
        assert!(matches!(vu_du_plan(nr::lire_plan(&v, "cyberpunk2077", 107, 168615).unwrap()), PlanVu::Arret { message, .. } if message.contains("vise la 2.1")));
        v["compatibilite"] = serde_json::json!({"compatible": false, "certitude": "moyenne", "raison": "fondation"});
        assert!(matches!(vu_du_plan(nr::lire_plan(&v, "cyberpunk2077", 107, 168615).unwrap()), PlanVu::Pret { compatibilite: Some(c), .. } if c.certitude.as_deref() == Some("moyenne")));
        v["compatibilite"] = serde_json::json!({"compatible": null, "certitude": null, "raison": "inconnue"});
        assert!(matches!(vu_du_plan(nr::lire_plan(&v, "cyberpunk2077", 107, 168615).unwrap()), PlanVu::Pret { compatibilite: None, .. }));
        // Un a_choisir sans étapes : illisible.
        let mut v = ex::v(ex::PLAN_SKYRIM_A_CHOISIR);
        v["fomod"]["etapes"] = serde_json::json!([]);
        assert!(matches!(vu_du_plan(nr::lire_plan(&v, "skyrimspecialedition", 173, 292849).unwrap()), PlanVu::Arret { .. }));
        // Les variantes à part : 400 et 409.
        assert_eq!(vu_du_plan(nr::ReponsePlan::ChoixInvalide("une seule".into())), PlanVu::ChoixInvalide { detail: "une seule".into() });
        let n = vu_du_plan(nr::ReponsePlan::PlanChange { detail: "changé".into(), nouveau: Box::new(plan_de(ex::PLAN_CET)) });
        assert!(matches!(n, PlanVu::PlanChange { nouveau, .. } if matches!(*nouveau, PlanVu::Pret { .. })));
        // Sérialisé pour l'écran : `etat` en snake_case.
        let t = serde_json::to_value(vu_du_plan(plan_de(ex::PLAN_SKYRIM_A_CHOISIR))).unwrap();
        assert_eq!(t["etat"], "a_choisir");
    }

    #[test]
    fn le_fichier_principal_est_le_plus_recent() {
        let f: nr::FichiersMod = serde_json::from_value(serde_json::json!({"fichiers": [
            {"file_id": 1, "nom": "Ancien", "nom_fichier": "a.zip", "categorie": "main", "taille_octets": 10, "depose_le": "2026-01-01T00:00:00+01:00", "principal": true},
            {"file_id": 3, "nom": "Option", "nom_fichier": "o.zip", "categorie": "optional", "taille_octets": 5, "depose_le": "2026-12-01T00:00:00+01:00", "principal": false},
            {"file_id": 2, "nom": "Récent", "nom_fichier": "b.zip", "categorie": "main", "taille_octets": 20, "depose_le": "2026-11-01T00:00:00+01:00", "principal": true}
        ]})).unwrap();
        assert_eq!(fichier_principal(&f).map(|x| x.file_id), Some(2));
        // Aucun « principal » : la catégorie main ; rien : aucun.
        let f: nr::FichiersMod = serde_json::from_value(serde_json::json!({"fichiers": [
            {"file_id": 7, "nom": "M", "nom_fichier": "m.zip", "categorie": "main"}, {"file_id": 9, "nom": "O", "nom_fichier": "o.zip", "categorie": "optional"}]})).unwrap();
        assert_eq!(fichier_principal(&f).map(|x| x.file_id), Some(7));
        let f: nr::FichiersMod = serde_json::from_value(serde_json::json!({"fichiers": [{"file_id": 9, "nom": "O", "nom_fichier": "o.zip", "categorie": "optional"}]})).unwrap();
        assert!(fichier_principal(&f).is_none());
    }

    #[test]
    fn une_adresse_de_vignette_est_reverifiee() {
        assert_eq!(lire_chemin_vignette("/cyberpunk2077/4198/a0449998e82dea0698c92b8c"), Some(("cyberpunk2077".into(), 4198, "a0449998e82dea0698c92b8c".into())));
        for faux in ["/cyberpunk2077/4198", "/cyber-punk/1/a0449998e82dea0698c92b8c", "/cyberpunk2077/x/a0449998e82dea0698c92b8c", "/cyberpunk2077/1/a04", "/cyberpunk2077/1/a0449998e82dea0698c92b8c/plus", "/../1/a0449998e82dea0698c92b8c"] {
            assert_eq!(lire_chemin_vignette(faux), None, "{faux}");
        }
        assert_eq!((largeur_vignette(None), largeur_vignette(Some(100)), largeur_vignette(Some(320)), largeur_vignette(Some(500))), (320, 160, 320, 640));
    }

    /// Un parcours accordé sous un profil : une session d'un autre profil est refusée (rien n'est installé).
    #[test]
    fn un_autre_profil_ne_poursuit_jamais_un_parcours() {
        let s = crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: "seb".into(), nom: "Seb".into(), protege: false },
            std::path::PathBuf::from("x"),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        );
        assert!(meme_profil(&s, &None).is_ok());
        assert!(meme_profil(&s, &Some("seb".into())).is_ok());
        assert!(matches!(meme_profil(&s, &Some("lea".into())), Err(Erreur::Perimee(_))));
        // Une fiche lue pour un profil : refusée si le profil ouvert n'est plus celui-là (jamais rangée sous un autre).
        assert!(profil_attendu(&s, &None).is_ok());
        assert!(profil_attendu(&s, &Some("seb".into())).is_ok());
        assert!(matches!(profil_attendu(&s, &Some("lea".into())), Err(Erreur::Perimee(_))));
    }

    /// Changer de profil pendant une pose ou un retrait de mod : refusé (le travail se fait au nom du profil ouvert).
    #[test]
    fn pas_de_changement_de_profil_pendant_un_mod() {
        let d = tempfile::tempdir().unwrap();
        let t = TravailPc::prendre(d.path(), 41).unwrap();
        assert!(matches!(refuser_si_mod_en_cours(), Err(Erreur::Refus(m)) if m == MOD_EN_COURS));
        assert!(TravailPc::prendre(d.path(), 41).is_err(), "un seul travail par (profil, jeu)");
        drop(t);
        assert!(refuser_si_mod_en_cours().is_ok());
        assert!(TravailPc::prendre(d.path(), 41).is_ok());
    }

    #[test]
    fn les_choix_sont_dedoublonnes() {
        assert_eq!(choix_nets(Some(vec!["a".into(), "b".into(), "a".into()])), Some(vec!["a".to_string(), "b".to_string()]));
        assert_eq!(choix_nets(Some(vec![])), Some(vec![]));
        assert_eq!(choix_nets(None), None);
    }

    #[test]
    fn le_jeu_de_nexus_retenu_se_relit_par_profil() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 5), None);
        let f = fichier_jeu_nexus(d.path(), 5);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, br#"{"domaine": "cyberpunk2077", "nom": "Cyberpunk 2077"}"#).unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 5).map(|g| g.domaine), Some("cyberpunk2077".into()));
        std::fs::write(&f, br#"{"domaine": "pas valable!"}"#).unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 5), None);
    }

    fn jeu(id: i64, titre: &str) -> crate::jeux_pc::JeuPc {
        crate::jeux_pc::JeuPc {
            id,
            version: 0,
            titre: titre.into(),
            plateforme: "Windows".into(),
            dossier: String::new(),
            etat: crate::jeux_pc::Etat::Telecharge,
            total: 0,
            fichiers: vec![],
            message: None,
            ajoute_le: "1".into(),
            ajoute_par: "x".into(),
            installation: None,
            temps_jeu: 0,
            derniere_partie: None,
        }
    }

    #[tokio::test]
    async fn le_jeu_de_nexus_vient_du_retenu_puis_de_firehouse() {
        let s = MockServer::start();
        let jeux = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/jeux").query_param("media_id", "110");
            t.status(200).json_body(nr::exemples::jeux_cyberpunk());
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let retenu = JeuNexusGarde { domaine: "xcom2".into(), nom: None };
        // Retenu : rien n'est demandé.
        let (vu, ecrire) = trouver_jeu_nexus(&r, &jeu(110, "Cyberpunk 2077"), Some(retenu.clone()), None, false).await.unwrap();
        assert_eq!((vu.etat, vu.domaine.as_deref(), ecrire), ("pret", Some("xcom2"), None));
        jeux.assert_hits(0);
        // Celui des anciens mods : repris et retenu.
        let (vu, ecrire) = trouver_jeu_nexus(&r, &jeu(110, "Cyberpunk 2077"), None, Some(retenu.clone()), false).await.unwrap();
        assert_eq!((vu.domaine.as_deref(), ecrire.map(|g| g.domaine)), (Some("xcom2"), Some("xcom2".into())));
        // Changer : demandé à Firehouse (certitude haute : choisi et retenu).
        let (vu, ecrire) = trouver_jeu_nexus(&r, &jeu(110, "Cyberpunk 2077"), Some(retenu), None, true).await.unwrap();
        assert_eq!((vu.etat, vu.domaine.as_deref(), ecrire.map(|g| g.domaine)), ("pret", Some("cyberpunk2077"), Some("cyberpunk2077".into())));
        jeux.assert_hits(1);
    }

    #[tokio::test]
    async fn sans_certitude_haute_la_personne_choisit() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/jeux").query_param("titre", "XCOM 2");
            t.status(200).json_body(serde_json::json!({"jeux": [{"domaine": "xcom2", "nom": "XCOM 2", "game_id": 1, "certitude": "moyenne"}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/jeux").query_param("titre", "Inconnu");
            t.status(200).json_body(serde_json::json!({"jeux": []}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let (vu, ecrire) = trouver_jeu_nexus(&r, &jeu(-3, "XCOM 2"), None, None, false).await.unwrap();
        assert_eq!((vu.etat, vu.candidats.len(), ecrire), ("a_choisir", 1, None));
        let (vu, _) = trouver_jeu_nexus(&r, &jeu(-4, "Inconnu"), None, None, false).await.unwrap();
        assert_eq!(vu.etat, "inconnu");
    }

    /// Le savoir réel de Cyberpunk (4.41.5) : `a_confirmer`, son programme lu sur le disque (ici sans ressource de version :
    /// aucune version, la liste de tous les mods n'est pas demandée) ; un savoir inconnu : rien.
    #[tokio::test]
    async fn le_savoir_se_lit_et_la_version_vient_du_programme() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/savoir");
            t.status(200).json_body(ex::v(ex::SAVOIR_CYBERPUNK_4415));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir");
            t.status(200).json_body(serde_json::json!({"ok": true, "etat": "inconnu"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("bin/x64")).unwrap();
        std::fs::write(d.path().join("bin/x64/Cyberpunk2077.exe"), b"MZ pas une vraie ressource").unwrap();
        let (savoir, vu) = lire_savoir(&r, "cyberpunk2077", Some(crate::mods::Racines::seulement_jeu(d.path())), None).await.unwrap();
        assert_eq!((vu.etat.as_str(), vu.refus.as_deref(), vu.version_exe.as_deref()), ("a_confirmer", None, None));
        assert!(vu.utilisable() && vu.sauvegardes.as_deref().is_some_and(|t| t.contains("sauvegardes")));
        assert!(savoir.utilisable());
        let (_, vu) = lire_savoir(&r, "xcom2", None, None).await.unwrap();
        assert!(!vu.utilisable() && vu.etat == "inconnu");
        // Un format d'activation inconnu : refusé, dit.
        let s2 = MockServer::start();
        let mut v = ex::v(ex::SAVOIR_SKYRIM);
        v["activation"] = serde_json::json!({"format": "xml", "fichier": {"racine": "jeu", "chemin": "a.xml"}});
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir");
            t.status(200).json_body(v.clone());
        });
        let c2 = crate::firehouse::Client::nouveau(&s2.base_url(), "j").unwrap();
        let (_, vu) = lire_savoir(&relais(&c2, &g), "skyrimspecialedition", None, None).await.unwrap();
        assert!(!vu.utilisable() && vu.refus.is_some());
    }

    /// Contrat 1.67 : l'anti-triche lu dans le savoir servi (de la boutique du jeu) ; non servi, ancien Firehouse ou
    /// erreur : rien (le risque d'avant). La phrase d'un « présent » va à l'écran (`anti_triche_texte`).
    #[tokio::test]
    async fn l_anti_triche_se_lit_dans_le_savoir_servi() {
        use crate::nexus_relais::exemples_166::SAVOIR_SKYRIM_SANS_BOUTIQUE;
        use crate::nexus_relais::exemples_167::*;
        use crate::nexus_relais::EtatAntiTriche;
        let s = MockServer::start();
        let route = |jeu: &str, corps: &'static str| {
            let chemin = format!("/api/jeux/v1/nexus/{jeu}/savoir");
            s.mock(move |w, t| {
                w.method(GET).path(chemin);
                t.status(200).header("content-type", "application/json").body(corps);
            })
        };
        route("cyberpunk2077", SAVOIR_CYBERPUNK_AUCUN);
        route("xcom2", SAVOIR_XCOM2_INCONNU);
        route("eldenring", SAVOIR_ELDENRING_NON_SERVI);
        let epic = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir").query_param("boutique", "epic");
            t.status(200).header("content-type", "application/json").body(SAVOIR_SKYRIM_EPIC_AUCUN);
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/fallout4/savoir");
            t.status(500);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let etat = |a: Resultat<Option<nr::AntiTriche>>| a.unwrap().map(|a| a.etat);
        assert_eq!(etat(anti_triche_lu(&r, "cyberpunk2077", None).await), Some(EtatAntiTriche::Aucun));
        assert_eq!(etat(anti_triche_lu(&r, "skyrimspecialedition", Some("epic")).await), Some(EtatAntiTriche::Aucun));
        epic.assert();
        assert_eq!(etat(anti_triche_lu(&r, "xcom2", None).await), Some(EtatAntiTriche::Inconnu));
        assert_eq!(etat(anti_triche_lu(&r, "eldenring", None).await), None, "savoir non servi : rien");
        // Une erreur est RENDUE (l'écran en fait « rien de su », la pose la remonte telle quelle).
        assert!(matches!(anti_triche_lu(&r, "fallout4", None).await, Err(Erreur::Serveur(_))));
        // Le jeu (fictif) à anti-triche : sa phrase va en tête de la page Mods ; « aucun » : rien à dire.
        let s2 = MockServer::start();
        let mut v: serde_json::Value = serde_json::from_str(SAVOIR_ELDENRING_PRESENT).unwrap();
        v["jeu"] = serde_json::json!("residentevil42023");
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/residentevil42023/savoir");
            t.status(200).json_body(v.clone());
        });
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/savoir");
            t.status(200).header("content-type", "application/json").body(SAVOIR_CYBERPUNK_AUCUN);
        });
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir");
            t.status(200).header("content-type", "application/json").body(SAVOIR_SKYRIM_SANS_BOUTIQUE);
        });
        let c2 = crate::firehouse::Client::nouveau(&s2.base_url(), "j").unwrap();
        assert_eq!(etat(anti_triche_lu(&relais(&c2, &g), "skyrimspecialedition", None).await), None, "Firehouse d'avant 1.67 : rien");
        let (_, vu) = lire_savoir(&relais(&c2, &g), "residentevil42023", None, None).await.unwrap();
        assert_eq!(vu.anti_triche_texte.as_deref(), Some("Ce jeu a un anti-triche (Easy Anti-Cheat) : les mods sont à réserver au jeu hors ligne."));
        let (_, vu) = lire_savoir(&relais(&c2, &g), "cyberpunk2077", None, None).await.unwrap();
        assert_eq!(vu.anti_triche_texte, None);
    }

    /// Contrat 1.66 : le savoir de la BOUTIQUE du jeu — Epic : suivi, avec la note de son chargeur ; GOG : inconnu, son
    /// motif dit tel quel (jamais les chemins de Steam à sa place).
    #[tokio::test]
    async fn le_savoir_selon_la_boutique_dit_son_motif_et_son_chargeur() {
        use crate::nexus_relais::exemples_166::{SAVOIR_GOG_INCONNU, SAVOIR_SKYRIM_EPIC};
        let s = MockServer::start();
        let epic = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir").query_param("boutique", "epic");
            t.status(200).header("content-type", "application/json").body(SAVOIR_SKYRIM_EPIC);
        });
        let gog = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/savoir").query_param("boutique", "gog");
            t.status(200).header("content-type", "application/json").body(SAVOIR_GOG_INCONNU);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let (_, vu) = lire_savoir(&r, "skyrimspecialedition", None, Some("epic")).await.unwrap();
        assert!(vu.utilisable(), "{vu:?}");
        assert_eq!((vu.etat.as_str(), vu.boutique.as_deref(), vu.boutique_inconnue), ("a_confirmer", Some("epic"), false));
        // U2 : le nom court du chargeur, jamais sa note.
        assert_eq!(vu.chargeurs_hors_frogtend, ["SKSE64"]);
        let (_, vu) = lire_savoir(&r, "skyrimspecialedition", None, Some("gog")).await.unwrap();
        assert!(!vu.utilisable());
        assert!(vu.boutique_inconnue && !vu.trop_ancien);
        // U1 : notre phrase ; le motif brut de Firehouse n'est jamais envoyé à l'écran.
        assert_eq!(vu.motif_sans_pose(), "Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu. Rien n'est installé.");
        assert!(!serde_json::to_string(&vu).unwrap().contains("savoir établi"), "{vu:?}");
        // C2 : « Tous les mods » dit la boutique, pas « version illisible ».
        assert!(sans_version_pour(&vu).starts_with("Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu. La liste de tous les mods"));
        assert_eq!(sans_version_pour(&SavoirVu::default()), SANS_VERSION);
        let connue = SavoirVu { boutiques: vec!["steam".into()], ..vu.clone() };
        assert_eq!(connue.motif_sans_pose(), "Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu (il le sait pour celle de Steam). Rien n'est installé.");
        let ancien = SavoirVu { trop_ancien: true, ..vu.clone() };
        assert_eq!(ancien.motif_sans_pose(), "Firehouse est trop ancien pour la boutique de ce jeu. Rien n'est installé.");
        assert_eq!(SavoirVu { etat: "inconnu".into(), ..Default::default() }.motif_sans_pose(), "Firehouse ne sait pas encore poser les mods de ce jeu : rien n'est installé.");
        assert_eq!(SavoirVu { etat: "valide".into(), refus: Some("R".into()), boutique_inconnue: true, ..Default::default() }.motif_sans_pose(), "R");
        epic.assert_hits(1);
        gog.assert_hits(1);
    }

    /// Contrat 1.66 : la boutique d'un jeu (liste fermée) ; le choix à dire à Firehouse seulement pour un jeu Epic et un
    /// domaine pris parmi les candidats « moyenne ».
    #[test]
    fn la_boutique_et_le_choix_a_dire() {
        use crate::nexus_relais::exemples_166::APP_SKYRIM;
        let jeu = |source: &str, cle: &str| {
            let mut j = jeu(-9, "Skyrim Special Edition");
            j.installation = Some(serde_json::from_value(serde_json::json!({"dossier": "", "methode": {"sorte": "aucune"}, "lanceur": null, "installe_le": "1", "boutique": {"source": source, "cle": cle}})).unwrap());
            j
        };
        assert_eq!(boutique_nexus(&jeu("epic", APP_SKYRIM)).as_deref(), Some("epic"));
        assert_eq!(boutique_nexus(&jeu("galaxy", "1")), None, "hors de la liste fermée : la réponse de 1.65");
        let mut sans = jeu("gog", "1");
        sans.installation.as_mut().unwrap().boutique = None;
        assert_eq!(boutique_nexus(&sans), None);
        let c = |d: &str, cert: &str| CandidatPc { domaine: d.into(), nom: d.into(), certitude: cert.into(), par: Some("titre_reduit".into()), jeux_nexus: Vec::new() };
        let proposes = [c("skyrimspecialedition", "moyenne"), c("skyrim", "haute")];
        let corps = correspondance_a_dire(&jeu("epic", APP_SKYRIM), "skyrimspecialedition", &proposes, Some(("ns".into(), "it".into()))).unwrap();
        assert_eq!((corps.boutique.as_str(), corps.id.as_str(), corps.epic_namespace.as_deref(), corps.epic_item.as_deref()), ("epic", APP_SKYRIM, Some("ns"), Some("it")));
        assert!(correspondance_a_dire(&jeu("epic", APP_SKYRIM), "skyrim", &proposes, None).is_none(), "une certitude haute : jamais");
        assert!(correspondance_a_dire(&jeu("epic", APP_SKYRIM), "fallout4", &proposes, None).is_none(), "pas un candidat proposé");
        assert!(correspondance_a_dire(&jeu("gog", "1423049311"), "skyrimspecialedition", &proposes, None).is_none(), "seulement un jeu Epic");
        assert!(correspondance_a_dire(&jeu("epic", "a/b"), "skyrimspecialedition", &proposes, None).is_none());
        // C6 : la clé sans ses blancs (et la boutique sans sa casse).
        let corps = correspondance_a_dire(&jeu(" Epic ", &format!(" {APP_SKYRIM} ")), "skyrimspecialedition", &proposes, None).unwrap();
        assert_eq!(corps.id, APP_SKYRIM);
    }

    /// L1 : les petits fichiers 1.66 du profil sont relus avec un plafond, et le chemin des parties revérifié.
    #[test]
    fn les_fichiers_du_profil_sont_relus_avec_prudence() {
        let d = tempfile::tempdir().unwrap();
        let f = fichier_parties_savoir(d.path(), 7);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        let ecrire = |c: &str| std::fs::write(&f, serde_json::to_vec(&serde_json::json!({ "chemin": c })).unwrap()).unwrap();
        for bon in [r"%USERPROFILE%\Documents\My Games\Skyrim\Saves", r"%LOCALAPPDATA%\Jeu", r"<dossier du jeu>\Saves\Profil"] {
            ecrire(bon);
            assert_eq!(parties_du_savoir_retenues(d.path(), 7).map(|e| e.chemin).as_deref(), Some(bon));
        }
        for faux in [
            r"C:\Windows",
            r"%APPDATA%\Jeu",
            r"%USERPROFILE%\Documents\My Games",
            r"%USERPROFILE%\Documents\My Games\",
            r"%LOCALAPPDATA%\..\Roaming",
            r"%LOCALAPPDATA%\Jeu\%TEMP%",
            r"%LOCALAPPDATA%\<identifiant Steam>",
            r"<dossier du jeu>\Saves",
            r"<dossier du jeu>\..\Autre\Saves",
            r"%LOCALAPPDATA%\Jeu/../x",
            r"%LOCALAPPDATA%\C:x",
        ] {
            ecrire(faux);
            assert!(parties_du_savoir_retenues(d.path(), 7).is_none(), "{faux}");
        }
        // Trop gros : rien n'est lu (ni les parties, ni les candidats).
        std::fs::write(&f, vec![b' '; (PLAFOND_PETIT_FICHIER + 1) as usize]).unwrap();
        assert!(parties_du_savoir_retenues(d.path(), 7).is_none());
        let c = fichier_candidats(d.path(), 7);
        let un = serde_json::json!([{"domaine": "skyrim", "nom": "Skyrim", "certitude": "moyenne"}]);
        std::fs::write(&c, serde_json::to_vec(&un).unwrap()).unwrap();
        assert_eq!(candidats_proposes(d.path(), 7).len(), 1);
        let mut gros = serde_json::to_vec(&un).unwrap();
        gros.extend(vec![b' '; PLAFOND_PETIT_FICHIER as usize]);
        std::fs::write(&c, gros).unwrap();
        assert!(candidats_proposes(d.path(), 7).is_empty());
    }

    /// L5 : `<dossier du jeu>` du savoir (racine `jeu` = l'installation) réécrit sur le dossier des parties de l'abri.
    #[test]
    fn le_dossier_du_jeu_du_savoir_suit_le_dossier_des_parties() {
        let i = std::path::Path::new(r"D:\Jeux\X");
        let a = |c: &str, p: &str| aligner_sur_dossier_des_parties(c, i, std::path::Path::new(p));
        assert_eq!(a(r"<dossier du jeu>\Saves\P", r"D:\Jeux\X").as_deref(), Some(r"<dossier du jeu>\Saves\P"));
        assert_eq!(a(r"<dossier du jeu>\Jeu\Saves\P", r"D:\Jeux\X\Jeu").as_deref(), Some(r"<dossier du jeu>\Saves\P"));
        assert_eq!(a(r"<dossier du jeu>\jeu\Saves", r"D:\Jeux\X\Jeu").as_deref(), Some(r"<dossier du jeu>\Saves"), "casse près");
        assert_eq!(a(r"<dossier du jeu>\Saves\P", r"D:\Jeux\X\bin"), None, "hors de l'enveloppe : jamais deviné");
        assert_eq!(a(r"<dossier du jeu>\Jeu", r"D:\Jeux\X\Jeu"), None, "le dossier des parties lui-même : jamais");
        assert_eq!(a(r"<dossier du jeu>\Saves\P", r"E:\Ailleurs"), None);
        assert_eq!(a(r"%LOCALAPPDATA%\Jeu", r"E:\Ailleurs").as_deref(), Some(r"%LOCALAPPDATA%\Jeu"), "les autres jetons passent");
    }

    /// L'accord d'ArchiveXL (fiche réelle) : son fichier principal, et RED4ext ajouté d'office (son fichier principal) —
    /// sauf s'il est déjà posé par Frogtend.
    #[tokio::test]
    async fn la_preparation_chiffre_le_mod_et_ses_prerequis() {
        let s = MockServer::start();
        let fichiers = |mod_id: u64, file_id: u64, taille: u64| {
            serde_json::json!({"fichiers": [{"file_id": file_id, "nom": format!("Fichier {mod_id}"), "nom_fichier": "x.zip", "version": "1.0", "categorie": "main",
                "taille_octets": taille, "depose_le": "2026-11-01T00:00:00+01:00", "principal": true, "garde": true}], "remplacements": []})
        };
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fichiers");
            t.status(200).json_body(fichiers(4198, 184341, 1_000));
        });
        let red4ext = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/2380/fichiers");
            t.status(200).json_body(fichiers(2380, 176919, 2_000));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fiche");
            t.status(200).json_body(ex::v(ex::FICHE_IMAGE_4415));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let savoir = SavoirVu {
            etat: "a_confirmer".into(),
            sauvegardes: Some("Attention aux parties.".into()),
            version_exe: Some("3.0.76.64179".into()),
            avertissement_pose: Some(crate::nexus_relais::exemples_m2d::AVERTISSEMENT_RE.into()),
            chargeurs_hors_frogtend: vec!["SKSE64 (build Epic Games Store) : prendre le build marqué Epic Games Store".into()],
            ..Default::default()
        };
        let p = preparer_avec(&r, "cyberpunk2077", 4198, None, &savoir, &[]).await.unwrap();
        assert_eq!((p.fichier.file_id, p.fichier.taille), (184341, Some(1_000)));
        assert_eq!(p.prerequis.len(), 1);
        assert_eq!((p.prerequis[0].mod_id, p.prerequis[0].nom.as_str(), p.prerequis[0].deja_pose), (2380, "RED4ext", false));
        assert_eq!(p.prerequis[0].fichier.as_ref().map(|f| (f.file_id, f.taille)), Some((176919, Some(2_000))));
        assert!(p.a_confirmer && p.sauvegardes.is_some() && p.version_exe.is_some());
        assert_eq!(p.avertissement_pose.as_deref(), Some(crate::nexus_relais::exemples_m2d::AVERTISSEMENT_RE), "tel quel dans l'accord");
        assert_eq!(p.chargeurs_hors_frogtend, savoir.chargeurs_hors_frogtend, "contrat 1.66 : la note du chargeur dans l'accord");
        red4ext.assert_hits(1);
        // RED4ext déjà posé : rien à demander pour lui.
        let p = preparer_avec(&r, "cyberpunk2077", 4198, None, &savoir, &[2380]).await.unwrap();
        assert!(p.prerequis[0].deja_pose && p.prerequis[0].fichier.is_none());
        red4ext.assert_hits(1);
        // Un fichier imposé par un plan : celui-là (inconnu : refusé).
        let p = preparer_avec(&r, "cyberpunk2077", 4198, Some(184341), &savoir, &[2380]).await.unwrap();
        assert_eq!(p.fichier.file_id, 184341);
        assert!(matches!(preparer_avec(&r, "cyberpunk2077", 4198, Some(1), &savoir, &[2380]).await, Err(Erreur::Introuvable(_))));
        // Un prérequis non posé sans fichier à installer d'un clic : refusé dès l'accord (jamais après un oui).
        let s2 = MockServer::start();
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fichiers");
            t.status(200).json_body(fichiers(4198, 184341, 1_000));
        });
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/2380/fichiers");
            t.status(200).json_body(serde_json::json!({"fichiers": [{"file_id": 1, "nom": "Option", "nom_fichier": "o.zip", "categorie": "optional"}]}));
        });
        s2.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fiche");
            t.status(200).json_body(ex::v(ex::FICHE_IMAGE_4415));
        });
        let c2 = crate::firehouse::Client::nouveau(&s2.base_url(), "j").unwrap();
        let e = preparer_avec(&relais(&c2, &g), "cyberpunk2077", 4198, None, &savoir, &[]).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.contains("« RED4ext »")), "{e:?}");
        // Un savoir inconnu : refusé avant toute question.
        let e = preparer_avec(&r, "cyberpunk2077", 4198, None, &SavoirVu { etat: "inconnu".into(), ..Default::default() }, &[]).await.unwrap_err();
        assert!(matches!(e, Erreur::Refus(_)));
    }

    /// L'archive téléchargée et vérifiée, puis le plan relu AVEC la révision acceptée : prêt, ou changé (409 : rendu à
    /// l'écran, l'archive reste) ; un plan arrêté : refusé.
    #[tokio::test]
    async fn l_archive_puis_le_plan_relu_avec_sa_revision() {
        use sha2::Digest;
        let s = MockServer::start();
        let octets = b"PK une archive de test".to_vec();
        let sha = format!("{:x}", sha2::Sha256::digest(&octets));
        let cle = "cyberpunk2077-107-168615";
        s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichier/168615/obtenir");
            t.status(200).json_body(serde_json::json!({"etat": "pret", "progression": 1.0, "recus": octets.len(), "total": octets.len(),
                "fichier": {"url": format!("/api/jeux/v1/nexus/fichier/{cle}/archive"), "taille_octets": octets.len(), "sha256": sha, "md5": null}, "remplace_par": null}));
        });
        s.mock(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/nexus/fichier/{cle}/archive"));
            t.status(200).header("ETag", format!("\"{sha}\"")).header("X-Sha256", sha.clone()).header("X-Complet", "1").body(octets.clone());
        });
        let pret = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichier/168615/plan").query_param("revision_plan", "8df12a08").query_param("version_exe", "3.0");
            t.status(200).json_body(ex::v(ex::PLAN_CET));
        });
        let mut change = ex::v(ex::PLAN_CET);
        change["revision_plan"] = serde_json::json!("aaaa1111");
        let change409 = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/107/fichier/168615/plan").query_param("revision_plan", "01d00000");
            t.status(409).json_body(serde_json::json!({"ok": false, "code": "plan_change", "detail": "changé", "plan": change}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let src = crate::source::Source::Firehouse(crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap());
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let d = tempfile::tempdir().unwrap();
        let travail = d.path().join("telechargements");
        let arret = std::sync::atomic::AtomicBool::new(false);
        let v = nr::VersionJeu { boutique: None, affichee: None, exe: Some("3.0".into()) };
        let (a, p) = archive_puis_plan(&r, &src, "cyberpunk2077", 107, 168615, None, &[], "8df12a08", &v, &travail, &arret, &|_, _, _| {}).await.unwrap().unwrap();
        assert_eq!(std::fs::read(&a.chemin).unwrap(), octets, "les octets reçus, comptés");
        assert_eq!(p.revision_plan.as_deref(), Some("8df12a08"));
        pret.assert_hits(1);
        // 409 : le nouveau plan rendu, l'archive gardée (déjà là : pas retéléchargée).
        let n = archive_puis_plan(&r, &src, "cyberpunk2077", 107, 168615, None, &[], "01d00000", &v, &travail, &arret, &|_, _, _| {}).await.unwrap().unwrap_err();
        assert!(matches!(n, PlanVu::Pret { ref revision_plan, .. } if revision_plan == "aaaa1111"), "{n:?}");
        assert!(a.chemin.is_file());
        change409.assert_hits(1);
    }

    // ---- M2d : les demandes (exemples réels du 04/12) ----

    fn session(dossier: &std::path::Path, profil: &str) -> std::sync::Arc<crate::noyau::Session> {
        crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: profil.into(), nom: profil.into(), protege: false },
            dossier.to_path_buf(),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        )
    }

    fn demande(t: &str) -> nr::Demande {
        nr::lire_demande(t.as_bytes(), None).unwrap()
    }

    // ---- CL-b : les premières pages gardées par profil ----

    fn cle<'a>(liste: &'a str, version: Option<&'a str>) -> CleListe<'a> {
        CleListe { liste, count: 50, tri: None, categorie: None, boutique: Some("epic"), version_exe: version }
    }

    /// Une page RÉELLE (recommandés de Cyberpunk, 04/12) gardée puis relue telle quelle, avec sa date.
    #[test]
    fn une_premiere_page_gardee_se_relit_telle_quelle() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path(), "seb");
        let l: nr::ListeTous = serde_json::from_str(include_str!("../../fixtures/nexus162/mods-cyberpunk-recommandes-4415.json")).unwrap();
        assert!(!l.mods.is_empty());
        garder_premiere_page(&s, "cyberpunk2077", &cle("recommandes", None), &l, 1_797_000_000_000, None);
        let g = lire_premiere_page(d.path(), "cyberpunk2077", &cle("recommandes", None)).unwrap();
        assert_eq!(g.garde_le_ms, 1_797_000_000_000);
        assert_eq!(g.liste, serde_json::to_value(&l).unwrap(), "la page telle que l'interface l'avait reçue");
        // Rangée dans le dossier du profil, sous le domaine.
        let f = fichier_liste_gardee(d.path(), "cyberpunk2077", &cle("recommandes", None));
        assert!(f.starts_with(d.path().join("mods-pc").join("listes").join("cyberpunk2077")) && f.is_file());
    }

    /// Lot CL : un 401 ou un 404 sur la PREMIÈRE page efface la page gardée ; une panne passagère (réseau, 5xx) ou un
    /// quota (429 : `Refus`) la laisse ; une réponse inutilisable devient `Inutilisable` (jamais « hors ligne ») ; une
    /// page suivante (sans clé) ne touche à rien.
    #[test]
    fn un_refus_definitif_efface_la_premiere_page_gardee_et_rien_d_autre() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path(), "seb");
        let l: nr::ListeTous = serde_json::from_str(include_str!("../../fixtures/nexus162/mods-cyberpunk-recommandes-4415.json")).unwrap();
        let c = cle("recommandes", None);
        let gardee = || lire_premiere_page(d.path(), "cyberpunk2077", &cle("recommandes", None)).is_some();
        assert!(suite_de_la_page(&s, "cyberpunk2077", Some(&c), Ok((l.clone(), None))).is_ok());
        assert!(gardee(), "la première page reçue est gardée");
        for e in [Erreur::Reseau("coupé".into()), Erreur::Serveur("Firehouse est occupé".into()), Erreur::Refus("quota".into())] {
            assert_eq!(suite_de_la_page(&s, "cyberpunk2077", Some(&c), Err(e.clone())), Err(e));
            assert!(gardee(), "une panne passagère ou un quota laisse la page gardée");
        }
        let r = suite_de_la_page(&s, "cyberpunk2077", Some(&c), Err(Erreur::Serveur(nr::REPONSE_ILLISIBLE.into())));
        assert_eq!(r, Err(Erreur::Inutilisable(nr::REPONSE_ILLISIBLE.into())));
        assert!(gardee());
        // Une page suivante refusée (sans clé) : rien n'est effacé.
        assert!(suite_de_la_page(&s, "cyberpunk2077", None, Err(Erreur::JetonRefuse("refusé".into()))).is_err());
        assert!(gardee());
        assert!(matches!(suite_de_la_page(&s, "cyberpunk2077", Some(&c), Err(Erreur::JetonRefuse("refusé".into()))), Err(Erreur::JetonRefuse(_))));
        assert!(!gardee(), "un jeton refusé efface la première page gardée");
        suite_de_la_page(&s, "cyberpunk2077", Some(&c), Ok((l, None))).unwrap();
        assert!(matches!(suite_de_la_page(&s, "cyberpunk2077", Some(&c), Err(Erreur::Introuvable("absent".into()))), Err(Erreur::Introuvable(_))));
        assert!(!gardee(), "un jeu inconnu ou caché efface la première page gardée");
    }

    /// Chaque morceau de la clé compte : une autre liste, taille, tri, catégorie, boutique ou version → un autre fichier.
    #[test]
    fn chaque_morceau_de_la_cle_change_le_fichier() {
        let d = std::path::Path::new("p");
        let base = fichier_liste_gardee(d, "x", &cle("tous", Some("2.31")));
        let variantes = [
            CleListe { liste: "essentiels", ..cle("tous", Some("2.31")) },
            CleListe { count: 25, ..cle("tous", Some("2.31")) },
            CleListe { tri: Some("maj"), ..cle("tous", Some("2.31")) },
            CleListe { categorie: Some("visuels"), ..cle("tous", Some("2.31")) },
            CleListe { boutique: Some("steam"), ..cle("tous", Some("2.31")) },
            cle("tous", Some("2.3")),
            cle("tous", None),
        ];
        for v in &variantes {
            assert_ne!(fichier_liste_gardee(d, "x", v), base);
        }
        assert_ne!(fichier_liste_gardee(d, "y", &cle("tous", Some("2.31"))), base);
        assert_eq!(fichier_liste_gardee(d, "x", &cle("tous", Some("2.31"))), base);
    }

    /// Jamais lue depuis un autre profil (un autre dossier) ; jamais écrite par une session remplacée ; un fichier abîmé
    /// ou sans liste de mods : rien.
    #[test]
    fn une_page_gardee_reste_au_profil_qui_l_a_recue() {
        let d = tempfile::tempdir().unwrap();
        let (admin, mineur) = (d.path().join("admin"), d.path().join("mineur"));
        let l: nr::ListeTous = serde_json::from_str(include_str!("../../fixtures/nexus162/mods-cyberpunk-recommandes-4415.json")).unwrap();
        garder_premiere_page(&session(&admin, "admin"), "x", &cle("recommandes", None), &l, 1, None);
        assert!(lire_premiere_page(&admin, "x", &cle("recommandes", None)).is_some());
        assert!(lire_premiere_page(&mineur, "x", &cle("recommandes", None)).is_none());
        // Session remplacée : rien n'est écrit.
        let s = session(&mineur, "mineur");
        s.perimer();
        garder_premiere_page(&s, "x", &cle("recommandes", None), &l, 1, None);
        assert!(lire_premiere_page(&mineur, "x", &cle("recommandes", None)).is_none());
        // Abîmé, ou sans `mods` : rien.
        let f = fichier_liste_gardee(&admin, "x", &cle("essentiels", None));
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, b"{pas du json").unwrap();
        assert!(lire_premiere_page(&admin, "x", &cle("essentiels", None)).is_none());
        std::fs::write(&f, br#"{"garde_le_ms": 1, "liste": {"total": 3}}"#).unwrap();
        assert!(lire_premiere_page(&admin, "x", &cle("essentiels", None)).is_none());
    }

    #[test]
    fn le_corps_d_une_demande_vient_de_ce_que_frogtend_sait_du_jeu() {
        use crate::nexus_relais::exemples_m2d as m;
        let _ = m::DEMANDE_RE4_PRET;
        // Un jeu de Firehouse (numéro positif) : sa fiche ; la version du programme si elle est connue.
        let c = corps_demande(&jeu(110, " Dune "), Some(14133), Some("1.0.0.1".into()));
        assert_eq!(
            serde_json::to_value(&c).unwrap(),
            serde_json::json!({"media_id": 110, "launchbox_id": "14133", "titre": "Dune", "version_jeu": {"exe": "1.0.0.1"}})
        );
        // Un jeu de boutique (numéro négatif) : sa clé Steam (comme l'exemple réel de RE2), jamais un media_id.
        let mut j = jeu(-7, "Resident Evil 2");
        j.installation = Some(crate::jeux_pc::Installation {
            dossier: String::new(),
            methode: crate::installation::Methode::Aucune,
            lanceur: None,
            fichier_du_jeu: None,
            installe_le: String::new(),
            versions: vec![],
            boutique: Some(crate::jeux_pc::LancementBoutique { source: "steam".into(), cle: "883710".into() }),
            extraits: vec![],
        });
        let c = corps_demande(&j, None, Some("  ".into()));
        assert_eq!(serde_json::to_value(&c).unwrap(), serde_json::json!({"steam_appid": "883710", "titre": "Resident Evil 2", "version_jeu": null}));
        assert!(c.verifier().is_ok());
        // GOG.
        j.installation.as_mut().unwrap().boutique = Some(crate::jeux_pc::LancementBoutique { source: "gog".into(), cle: "1423049311".into() });
        assert_eq!(corps_demande(&j, None, None).gog_id.as_deref(), Some("1423049311"));
        // Rien de connu : le corps est refusé avant de partir.
        assert!(corps_demande(&jeu(-3, "Jeu importé"), None, None).verifier().is_err());
    }

    #[test]
    fn le_numero_launchbox_vient_de_la_fiche_ou_de_l_identification() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path(), "seb");
        assert_eq!(launchbox_du_jeu(&s, 110), None);
        s.verrou().garder_fiche(110, &serde_json::json!({"id": 110, "launchbox_id": 14133}), "1").unwrap();
        assert_eq!(launchbox_du_jeu(&s, 110), Some(14133));
        s.verrou().noter_identification(-5, "exact", Some(199527), Some("titre"), &serde_json::json!([]), None, "1").unwrap();
        assert_eq!(launchbox_du_jeu(&s, -5), Some(199527));
        // Seulement probable : jamais envoyé.
        s.verrou().noter_identification(-6, "probable", Some(1), Some("titre"), &serde_json::json!([]), None, "1").unwrap();
        assert_eq!(launchbox_du_jeu(&s, -6), None);
    }

    #[test]
    fn une_demande_est_gardee_par_profil_et_par_jeu_et_pret_retient_le_jeu_de_nexus() {
        use crate::nexus_relais::exemples_m2d as m;
        let d = tempfile::tempdir().unwrap();
        let (p1, p2) = (d.path().join("p1"), d.path().join("p2"));
        let s1 = session(&p1, "p1");
        // En préparation : gardée, pas encore de jeu de Nexus retenu.
        garder_demande(&s1, 30, &demande(m::DEMANDE_RE2_POST), 1000).unwrap();
        let g = lire_demande_gardee(&p1, 30).unwrap();
        assert_eq!((g.demande.demande_id, g.demande.etat.as_str(), g.lue_le), (3, "en_preparation", 1000));
        assert_eq!(lire_jeu_nexus(&p1, 30), None);
        // Jamais vue d'un autre profil ni d'un autre jeu.
        assert_eq!(lire_demande_gardee(&p2, 30), None);
        assert_eq!(lire_demande_gardee(&p1, 31), None);
        // Prête : le jeu de Nexus est retenu pour ce profil et ce jeu.
        garder_demande(&s1, 30, &demande(m::DEMANDE_RE2_PRET), 1100).unwrap();
        assert_eq!(lire_jeu_nexus(&p1, 30).map(|g| g.domaine), Some("residentevil22019".into()));
        assert_eq!(lire_jeu_nexus(&p2, 30), None);
        // Une session remplacée n'écrit plus rien.
        s1.perimer();
        assert!(garder_demande(&s1, 31, &demande(m::DEMANDE_RE4_PRET), 1).is_err());
        assert_eq!(lire_demande_gardee(&p1, 31), None);
        // Un fichier abîmé ou pas valable : ignoré.
        let f = fichier_demande(&p1, 32);
        std::fs::write(&f, br#"{"demande": {"demande_id": 1, "etat": "pret", "jeu": null}, "lue_le": 1}"#).unwrap();
        assert_eq!(lire_demande_gardee(&p1, 32), None);
        std::fs::write(&f, b"pas du json").unwrap();
        assert_eq!(lire_demande_gardee(&p1, 32), None);
    }

    #[test]
    fn une_demande_est_relue_au_plus_une_fois_par_minute_et_jamais_apres_pret_ou_echec() {
        use crate::nexus_relais::exemples_m2d as m;
        let g = |t: &str, lue_le: u64| DemandeGardee { demande: demande(t), lue_le };
        assert!(!relire_demande_maintenant(&g(m::DEMANDE_RE2_EN_ATTENTE, 1000), 1059));
        assert!(relire_demande_maintenant(&g(m::DEMANDE_RE2_EN_ATTENTE, 1000), 1060));
        // Une heure gardée dans le futur (horloge reculée) : relue, jamais bloquée.
        assert!(relire_demande_maintenant(&g(m::DEMANDE_RE2_EN_ATTENTE, 5000), 1000));
        // En attente de l'accord de Seb : toujours suivie.
        let mut a = g(m::DEMANDE_RE2_EN_ATTENTE, 0);
        a.demande.etat = "attente_accord".into();
        assert!(relire_demande_maintenant(&a, 100));
        // Prête ou en échec : plus jamais relue.
        assert!(!relire_demande_maintenant(&g(m::DEMANDE_RE2_PRET, 0), 10_000));
        assert!(!relire_demande_maintenant(&g(m::DEMANDE_SURVIVOR_ECHEC, 0), 10_000));
    }

    #[test]
    fn pose_automatique_false_refuse_la_pose_avec_le_motif_de_firehouse() {
        use crate::nexus_relais::exemples_m2d as m;
        let kh = DemandeGardee { demande: demande(m::DEMANDE_KH2_SANS_POSE), lue_le: 0 };
        let motif = pose_refusee_par_demande(Some(&kh), "kingdomhearts2finalmix").unwrap();
        assert_eq!(motif, kh.demande.pose_motif.clone().unwrap(), "tel quel");
        // Un autre jeu de Nexus, une demande qui pose, aucune demande : rien.
        assert_eq!(pose_refusee_par_demande(Some(&kh), "residentevil42023"), None);
        let re4 = DemandeGardee { demande: demande(m::DEMANDE_RE4_PRET), lue_le: 0 };
        assert_eq!(pose_refusee_par_demande(Some(&re4), "residentevil42023"), None);
        assert_eq!(pose_refusee_par_demande(None, "residentevil42023"), None);
    }

    /// Le savoir `verifie` (savoir réel de Cyberpunk dont SEUL `etat` est changé) : utilisable comme `valide`, sans la
    /// mention « préparé par l'IA » dans l'accord ; l'avertissement de pose passe dans l'accord tel quel.
    #[test]
    fn verifie_et_avertissement_passent_dans_ce_que_l_ecran_lit() {
        assert!(SavoirVu { etat: "verifie".into(), ..Default::default() }.utilisable());
        assert!(!SavoirVu { etat: "verifie".into(), refus: Some("x".into()), ..Default::default() }.utilisable());
        assert!(!SavoirVu { etat: "inconnu".into(), ..Default::default() }.utilisable());
    }

    #[test]
    fn un_plan_arrete_dit_sa_cause() {
        use crate::nexus_relais::exemples_m2d as m;
        match vu_du_plan(plan_de(m::PLAN_FLUFFY_A_OBTENIR)) {
            PlanVu::Arret { cause, message } => assert_eq!((cause.as_str(), message.contains("Firehouse n'a pas encore ce fichier")), ("a_obtenir", true)),
            autre => panic!("{autre:?}"),
        }
        for (etat, cause) in [("refuse", "refuse"), ("a_la_main", "a_la_main"), ("inconnu", "inconnu"), ("<script>", "autre")] {
            let v = serde_json::json!({"etat": etat});
            assert!(matches!(vu_du_plan(nr::lire_plan(&v, "residentevil42023", 14, 6737).unwrap()), PlanVu::Arret { cause: c, .. } if c == cause), "{etat}");
        }
        // Le plan réel de RE4 « Skip Intro » : prêt, il demande Fluffy (nexus:14, fichier principal).
        assert!(matches!(vu_du_plan(plan_de(m::PLAN_RE4_SKIP_INTRO)), PlanVu::Pret { prerequis, .. } if prerequis == vec![PrerequisPlan { mod_id: 14, file_id: None, facultatif: false }]));
    }
    // ---- M2d, corrections après revue ----

    #[test]
    fn pose_automatique_false_garde_chaque_etape() {
        use crate::nexus_relais::exemples_m2d as m;
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path(), "seb");
        assert!(refuser_si_pose_manuelle(&s, 40, "kingdomhearts2finalmix").is_ok());
        garder_demande(&s, 40, &demande(m::DEMANDE_KH2_SANS_POSE), 1).unwrap();
        assert!(matches!(refuser_si_pose_manuelle(&s, 40, "kingdomhearts2finalmix"), Err(Erreur::Refus(t)) if t.starts_with("Frogtend ne sait pas encore poser seul")));
        // Un autre jeu (PC) ou un autre jeu de Nexus : rien.
        assert!(refuser_si_pose_manuelle(&s, 41, "kingdomhearts2finalmix").is_ok());
        assert!(refuser_si_pose_manuelle(&s, 40, "residentevil42023").is_ok());
        // Les six commandes appellent la garde (accord, obtention, plan, téléchargement, pose ; contrat 1.79 partie D :
        // le plan d'un mod local).
        let src = include_str!("mods_pc.rs");
        let appel = format!("    refuser_si_pose_manuelle(&s, id, &domaine){};", "?");
        assert_eq!(src.matches(appel.as_str()).count(), 6);
    }

    #[test]
    fn pret_ne_remplace_jamais_en_silence_un_autre_jeu_de_nexus_retenu() {
        use crate::nexus_relais::exemples_m2d as m;
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path(), "seb");
        let ecrire = |id: i64, g: &JeuNexusGarde| s.garder_fichier(&fichier_jeu_nexus(d.path(), id), &serde_json::to_vec(g).unwrap()).unwrap();
        // Un autre jeu de Nexus retenu (choisi par la personne) : gardé ; la demande prête est gardée à côté.
        ecrire(30, &JeuNexusGarde { domaine: "residentevil2".into(), nom: Some("Resident Evil 2 (1998)".into()) });
        garder_demande(&s, 30, &demande(m::DEMANDE_RE2_PRET), 1).unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 30).map(|g| g.domaine), Some("residentevil2".into()));
        assert_eq!(lire_demande_gardee(d.path(), 30).and_then(|g| g.demande.jeu), Some("residentevil22019".into()));
        // Le même : son nom est gardé.
        ecrire(31, &JeuNexusGarde { domaine: "residentevil22019".into(), nom: Some("Resident Evil 2".into()) });
        garder_demande(&s, 31, &demande(m::DEMANDE_RE2_PRET), 1).unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 31), Some(JeuNexusGarde { domaine: "residentevil22019".into(), nom: Some("Resident Evil 2".into()) }));
    }

    #[test]
    fn une_cle_de_boutique_pas_numerique_est_omise_et_le_titre_compte_en_caracteres() {
        let mut j = jeu(-7, &"é".repeat(300));
        j.installation = Some(crate::jeux_pc::Installation {
            dossier: String::new(),
            methode: crate::installation::Methode::Aucune,
            lanceur: None,
            fichier_du_jeu: None,
            installe_le: String::new(),
            versions: vec![],
            boutique: Some(crate::jeux_pc::LancementBoutique { source: "steam".into(), cle: "abc-12".into() }),
            extraits: vec![],
        });
        let c = corps_demande(&j, Some(199527), None);
        assert_eq!((c.steam_appid.as_deref(), c.launchbox_id.as_deref()), (None, Some("199527")));
        // 300 caractères accentués (600 octets) : accepté.
        assert!(c.verifier().is_ok());
    }

    /// Le suivi d'une demande avec un faux Firehouse : la demande RE2 en préparation gardée (lue à 1000), le serveur et
    /// sa réponse au GET.
    fn suivi_avec(statut: u16, corps: serde_json::Value) -> (tempfile::TempDir, httpmock::MockServer, usize) {
        let d = tempfile::tempdir().unwrap();
        let srv = MockServer::start();
        let id = srv
            .mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/demandes/3");
                t.status(statut).json_body(corps);
            })
            .id;
        let s = session(d.path(), "seb");
        garder_demande(&s, 30, &demande(crate::nexus_relais::exemples_m2d::DEMANDE_RE2_EN_ATTENTE), 1000).unwrap();
        (d, srv, id)
    }

    fn hits(srv: &httpmock::MockServer, id: usize) -> usize {
        httpmock::Mock::new(id, srv).hits()
    }

    #[tokio::test]
    async fn une_500_n_est_pas_relue_avant_une_minute() {
        let (d, srv, m) = suivi_avec(500, serde_json::json!({"ok": false}));
        let s = session(d.path(), "seb");
        let c = crate::firehouse::Client::nouveau(&srv.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = relais(&c, &g);
        let x = suivre_demande(&s, &r, 30, 2000).await.unwrap();
        assert_eq!(x.demande.map(|d| d.etat), Some("en_preparation".into()));
        assert_eq!(hits(&srv, m), 1);
        // Rappel immédiat (puis à +59 s) : AUCUNE requête de plus.
        suivre_demande(&s, &r, 30, 2000).await.unwrap();
        suivre_demande(&s, &r, 30, 2059).await.unwrap();
        assert_eq!(hits(&srv, m), 1);
        assert_eq!(lire_demande_gardee(d.path(), 30).unwrap().lue_le, 2000, "la tentative est notée");
        // Une minute après : relue.
        suivre_demande(&s, &r, 30, 2060).await.unwrap();
        assert_eq!(hits(&srv, m), 2);
    }

    #[tokio::test]
    async fn un_jeton_refuse_remonte_et_la_tentative_est_notee() {
        let (d, srv, _m) = suivi_avec(401, serde_json::json!({"ok": false}));
        let s = session(d.path(), "seb");
        let c = crate::firehouse::Client::nouveau(&srv.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        assert!(matches!(suivre_demande(&s, &relais(&c, &g), 30, 2000).await, Err(Erreur::JetonRefuse(_))));
        assert_eq!(lire_demande_gardee(d.path(), 30).unwrap().lue_le, 2000);
    }

    #[tokio::test]
    async fn un_404_devient_un_echec_et_pret_est_garde() {
        let (d, srv, m) = suivi_avec(404, serde_json::json!({"ok": false, "code": "introuvable", "detail": "x"}));
        let s = session(d.path(), "seb");
        let c = crate::firehouse::Client::nouveau(&srv.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let x = suivre_demande(&s, &relais(&c, &g), 30, 2000).await.unwrap();
        let dm = x.demande.unwrap();
        assert_eq!((dm.etat.as_str(), dm.motif.as_deref(), x.avant.as_deref()), ("echec", Some(nr::DEMANDE_PERDUE), Some("en_preparation")));
        // Plus jamais relue.
        suivre_demande(&s, &relais(&c, &g), 30, 99_000).await.unwrap();
        assert_eq!(hits(&srv, m), 1);
        // Prête : gardée, et le jeu de Nexus retenu.
        let (d, srv, _m) = suivi_avec(200, ex::v(crate::nexus_relais::exemples_m2d::DEMANDE_RE2_PRET));
        let s = session(d.path(), "seb");
        let c = crate::firehouse::Client::nouveau(&srv.base_url(), "j").unwrap();
        let x = suivre_demande(&s, &relais(&c, &g), 30, 2000).await.unwrap();
        assert_eq!(x.demande.and_then(|d| d.jeu), Some("residentevil22019".into()));
        assert_eq!(lire_jeu_nexus(d.path(), 30).map(|g| g.domaine), Some("residentevil22019".into()));
    }

    #[tokio::test]
    async fn sans_reseau_rien_n_est_note() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path(), "seb");
        garder_demande(&s, 30, &demande(crate::nexus_relais::exemples_m2d::DEMANDE_RE2_EN_ATTENTE), 1000).unwrap();
        // Un port fermé : la connexion échoue (aucun vrai serveur touché).
        let c = crate::firehouse::Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let x = suivre_demande(&s, &relais(&c, &g), 30, 2000).await.unwrap();
        assert_eq!(x.demande.map(|d| d.etat), Some("en_preparation".into()));
        assert_eq!(lire_demande_gardee(d.path(), 30).unwrap().lue_le, 1000);
    }

    // --- M3a (04/12) : le contrat 1.63, lot 1 (exemples RÉELS D1, D3). ---

    use crate::nexus_relais::exemples_163 as ex3;

    fn registre_d1() -> nr::RegistreOutils {
        serde_json::from_str(ex3::REGISTRE_D1).unwrap()
    }

    fn plan_d3() -> nr::ReponsePlan {
        let v = ex::v(ex3::PLAN_RE4_D3);
        nr::lire_plan(&v, "residentevil42023", 3169, 17791).unwrap()
    }

    #[test]
    fn le_plan_reel_d3_se_lit_avec_son_outil_son_reglage_et_son_avertissement() {
        let vu = completer_outils(vu_du_plan(plan_d3()), Some(&registre_d1()), None, None);
        let PlanVu::Pret { outils, outils_cles, avertissements, a_la_main, reglages, revision_plan, .. } = &vu else { panic!("{vu:?}") };
        assert_eq!((revision_plan.as_str(), outils_cles.as_slice(), *reglages), ("9a5c84bd", &["reframework".to_string()][..], 1));
        assert_eq!(avertissements[0].sorte, "dll_deposee");
        assert!(a_la_main.is_empty());
        let o = &outils[0];
        assert_eq!((o.nom.as_str(), o.taille, o.place, o.duree_min, o.duree_max, o.etat.as_str()), ("REFramework", 13_159_999, 22_421_504, 1, 2, "a_poser"));
        assert_eq!(o.avertissements[0].sorte, "antivirus");
        assert_eq!(o.accord(), "reframework@5c8f3cc7a805");
        // Sérialisé pour l'écran : les clés internes (`outils_cles`) ne partent pas.
        let j = serde_json::to_value(&vu).unwrap();
        assert!(j.get("outils_cles").is_none() && j["outils"][0]["cle"] == "reframework" && j["reglages"] == 1);
        // Sans registre : arrêt (rien n'est téléchargé) ; un outil inconnu du registre ou d'une portée inconnue : arrêt.
        assert!(matches!(completer_outils(vu_du_plan(plan_d3()), None, None, None), PlanVu::Arret { .. }));
        let vide = nr::RegistreOutils::default();
        assert!(matches!(completer_outils(vu_du_plan(plan_d3()), Some(&vide), None, None), PlanVu::Arret { cause, .. } if cause == "illisible"));
        let mut autre = registre_d1();
        autre.outils[0].portee = "galaxie".into();
        assert!(matches!(completer_outils(vu_du_plan(plan_d3()), Some(&autre), None, None), PlanVu::Arret { message, .. } if message.contains("pas encore gérée")));
        // M3b : un outil de portée « pc » est accepté (son état lu dans la garde des outils du PC).
        let mut pc = registre_d1();
        pc.outils[0].portee = "pc".into();
        assert!(matches!(completer_outils(vu_du_plan(plan_d3()), Some(&pc), None, None), PlanVu::Pret { ref outils, .. } if outils[0].etat == "a_poser"));
        // Un 409 imbriqué est complété aussi.
        let change = PlanVu::PlanChange { detail: "x".into(), nouveau: Box::new(vu_du_plan(plan_d3())) };
        let PlanVu::PlanChange { nouveau, .. } = completer_outils(change, Some(&registre_d1()), None, None) else { panic!() };
        assert!(matches!(*nouveau, PlanVu::Pret { ref outils, .. } if outils.len() == 1));
    }

    #[test]
    fn un_geste_a_la_main_illisible_arrete_le_plan() {
        let mut v = ex::v(ex3::PLAN_RE4_D3);
        v["a_la_main"] = serde_json::json!(["texte nu"]);
        let vu = vu_du_plan(nr::lire_plan(&v, "residentevil42023", 3169, 17791).unwrap());
        assert!(matches!(vu, PlanVu::Arret { .. }));
        v["a_la_main"] = serde_json::json!([{"geste_court": "Lance le jeu une fois."}]);
        let vu = vu_du_plan(nr::lire_plan(&v, "residentevil42023", 3169, 17791).unwrap());
        assert!(matches!(vu, PlanVu::Pret { ref a_la_main, .. } if a_la_main == &["Lance le jeu une fois."]));
    }

    #[tokio::test]
    async fn le_registre_est_garde_par_profil_avec_son_etag() {
        let s = MockServer::start();
        let premier = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").matches(|r| !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("if-none-match"))));
            t.status(200).header("ETag", ex3::ETAG_D1).body(ex3::REGISTRE_D1);
        });
        let ensuite = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils").header("if-none-match", ex3::ETAG_D1);
            t.status(304).header("ETag", ex3::ETAG_D1);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("profil-a"), d.path().join("profil-b"));
        let r1 = registre_du_profil(&a, || false, &r).await.unwrap();
        assert_eq!(registre_garde(&a).unwrap().etag.as_deref(), Some(ex3::ETAG_D1));
        // Relu : 304, le registre gardé vaut.
        assert_eq!(registre_du_profil(&a, || false, &r).await.unwrap(), r1);
        premier.assert_hits(1);
        ensuite.assert_hits(1);
        // Un autre profil ne lit jamais celui du premier.
        assert!(registre_garde(&b).is_none());
        registre_du_profil(&b, || false, &r).await.unwrap();
        premier.assert_hits(2);
        // Une session remplacée n'écrit rien.
        let c2 = d.path().join("profil-c");
        registre_du_profil(&c2, || true, &r).await.unwrap();
        assert!(registre_garde(&c2).is_none());
        // Oublié (409 `archive_changee`) : relu en entier.
        oublier_registre(&a);
        registre_du_profil(&a, || false, &r).await.unwrap();
        premier.assert_hits(4);
        // 0.293.0 : un registre gardé par une autre version de Frogtend est relu en entier (jamais `If-None-Match`).
        let mut g = registre_garde(&a).unwrap();
        assert_eq!(g.lu_par.as_deref(), Some(nr::LU_PAR));
        g.lu_par = Some("0.0.1".into());
        garder_registre(&a, &g);
        registre_du_profil(&a, || false, &r).await.unwrap();
        assert_eq!((premier.hits(), ensuite.hits()), (5, 1), "relu en entier");
    }

    /// 0.246.1 : le registre gardé (`outils.json`) garde sa forme ; un ancien fichier portant une entrée illisible reste
    /// lisible (l'entrée écartée, les autres gardées) ; le registre D5a (version nulle) se garde et se relit.
    #[test]
    fn le_registre_garde_reste_lisible_avec_une_entree_illisible() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("profil-a");
        let r5: nr::RegistreOutils = serde_json::from_str(ex3::REGISTRE_D5A).unwrap();
        garder_registre(&a, &RegistreGarde { etag: Some("\"e\"".into()), registre: r5.clone(), lu_par: Some(nr::LU_PAR.into()) });
        let brut: serde_json::Value = serde_json::from_slice(&std::fs::read(fichier_registre(&a)).unwrap()).unwrap();
        assert_eq!(brut["etag"], "\"e\"");
        assert_eq!(brut["registre"]["outils"].as_array().unwrap().len(), 2);
        assert!(brut["registre"].get("ecartes").is_none());
        assert_eq!(registre_garde(&a).unwrap().registre, r5);
        // Un ancien fichier gardé avec une entrée illisible (version en nombre, clé nulle) : les autres restent.
        let mut vieux = brut.clone();
        let l = vieux["registre"]["outils"].as_array_mut().unwrap();
        let mut abime = l[0].clone();
        abime["version"] = serde_json::json!(3);
        l.push(abime);
        l.push(serde_json::json!({"cle": null}));
        std::fs::write(fichier_registre(&a), serde_json::to_vec(&vieux).unwrap()).unwrap();
        let g = registre_garde(&a).expect("toujours lisible");
        assert_eq!(g.registre.ecartes, 2);
        assert_eq!(g.registre.outils, r5.outils);
        assert!(g.registre.outil("reshade_shaders").is_some());
    }

    #[test]
    fn l_etat_d_un_outil_dans_un_jeu() {
        let d = tempfile::tempdir().unwrap();
        let o = registre_d1().outil("reframework").unwrap().clone();
        assert_eq!(OutilVu::de(&o, Some(d.path())).etat, "a_poser");
        // Un manifeste d'outil posé (même révision, puis une autre).
        let mut m = serde_json::json!({"cle": crate::mods_outils::cle_manifeste_outil("reframework"), "mod_nom": "REFramework", "fichier": "", "depot": "", "tag": "",
            "sha256_archive": "", "pose_le": "", "etat": "installe", "fichiers": [], "dossiers": [],
            "outil": {"cle": "reframework", "nom": "REFramework", "version": "nightly-01466 (03/12/2026)", "revision": "5c8f3cc7a805", "sha256": ""}});
        let f = d.path().join(format!("{}.json", crate::mods_outils::cle_manifeste_outil("reframework")));
        std::fs::write(&f, m.to_string()).unwrap();
        assert_eq!(OutilVu::de(&o, Some(d.path())).etat, "deja_pose");
        m["outil"]["revision"] = "ancienne".into();
        m["outil"]["version"] = "v1".into();
        std::fs::write(&f, m.to_string()).unwrap();
        let v = OutilVu::de(&o, Some(d.path()));
        assert_eq!((v.etat.as_str(), v.version_posee.as_deref()), ("mise_a_jour", Some("v1")));
    }

    #[test]
    fn les_avertissements_du_plan_se_lisent_des_a_obtenir() {
        let a = nr::ReponsePlan::Arret { etat: "a_obtenir".into(), motif: None, texte: None, avertissements: vec![serde_json::json!({"sorte": "antivirus", "quand": "installation", "texte": "T."})], a_la_main: vec![], effets_absents: vec![], outils_attendus: None, preset: false, p170: nr::Plan170::default() };
        assert_eq!(avertissements_du_plan(&a)[0].sorte, "antivirus");
        assert_eq!(avertissements_du_plan(&plan_d3())[0].sorte, "dll_deposee");
        assert!(avertissements_du_plan(&nr::ReponsePlan::ChoixInvalide("x".into())).is_empty());
    }
}

#[cfg(test)]
mod tests_m3b {
    use super::*;
    use crate::nexus_relais::exemples_162 as ex;
    use crate::nexus_relais::exemples_163 as ex3;

    /// Le registre réel D1 dont l'entrée `fluffy` est celle du lot 2 (D4a).
    fn registre_lot2() -> nr::RegistreOutils {
        let mut r: nr::RegistreOutils = serde_json::from_str(ex3::REGISTRE_D1).unwrap();
        let f: nr::OutilNexus = serde_json::from_str(ex3::OUTIL_FLUFFY_D4A).unwrap();
        r.outils.retain(|o| o.cle != "fluffy");
        r.outils.push(f);
        r
    }

    #[test]
    fn le_plan_reel_sous_fluffy_se_lit_avec_fluffy_son_geste_et_ses_avertissements() {
        let p = nr::lire_plan(&ex::v(ex3::PLAN_RE4_FLUFFY_D4C), "residentevil42023", 3169, 17791).unwrap();
        assert_eq!(gestes_du_plan(&p), vec!["Ouvrir Fluffy Mod Manager et activer « Skip Intro Movies for RE4R »".to_string()]);
        let d = tempfile::tempdir().unwrap();
        let vu = completer_outils(vu_du_plan(p), Some(&registre_lot2()), None, Some(d.path()));
        let PlanVu::Pret { outils, outils_cles, avertissements, a_la_main, reglages, revision_plan, .. } = &vu else { panic!("{vu:?}") };
        assert_eq!((revision_plan.as_str(), outils_cles.as_slice(), *reglages), ("40245d1a", &["fluffy".to_string()][..], 0));
        assert_eq!(a_la_main.len(), 1);
        assert_eq!(avertissements.iter().map(|a| a.sorte.as_str()).collect::<Vec<_>>(), vec!["administrateur", "verification_steam", "verification_steam"]);
        let o = &outils[0];
        assert_eq!((o.nom.as_str(), o.place, o.etat.as_str()), ("Fluffy Mod Manager", 24_832_671, "a_poser"));
        assert_eq!(o.accord(), "fluffy@216c0d7b4356");
        // Le plan a_obtenir complet : ses gestes (aucun) et ses avertissements attendus lus dès cet état.
        let a = nr::lire_plan(&ex::v(ex3::PLAN_A_OBTENIR_5138), "residentevil42023", 5138, 19410).unwrap();
        assert!(gestes_du_plan(&a).is_empty());
        assert_eq!(avertissements_du_plan(&a)[0].sorte, "dll_deposee");
        // Une forme inconnue de geste : aucun dit ici (le plan prêt l'arrêtera).
        let mut v = ex::v(ex3::PLAN_RE4_FLUFFY_D4C);
        v["a_la_main"] = serde_json::json!(["texte nu"]);
        assert!(gestes_du_plan(&nr::lire_plan(&v, "residentevil42023", 3169, 17791).unwrap()).is_empty());
    }

    #[test]
    fn seul_un_plan_qui_depose_exige_le_nom_d_origine_et_un_fluffy_ferme_laisse_poser() {
        let d4c: nr::PlanNexus = serde_json::from_str(ex3::PLAN_RE4_FLUFFY_D4C).unwrap();
        let d3bis: nr::PlanNexus = serde_json::from_str(ex3::PLAN_RE4_D3_BIS).unwrap();
        assert!(plan_depose(&d4c) && !plan_depose(&d3bis));
        // Aucun programme lancé depuis le dossier de Fluffy (un bac à sable) : la pose passe ; sans dossier des outils, ou
        // sans outil du PC à poser, rien n'est vérifié.
        let d = tempfile::tempdir().unwrap();
        let op = crate::mods::OutilsPc { dossier: d.path().join("outils-mods"), garde: d.path().join("garde") };
        let f: nr::OutilNexus = serde_json::from_str(ex3::OUTIL_FLUFFY_D4A).unwrap();
        let fourni = vec![crate::mods::OutilFourni { outil: f.clone(), archive: Some(d.path().join("a.zip")) }];
        outils_pc_fermes(Some(&op), &fourni).unwrap();
        outils_pc_fermes(None, &fourni).unwrap();
        outils_pc_fermes(Some(&op), &[crate::mods::OutilFourni { outil: f, archive: None }]).unwrap();
        // Une archive oubliée part avec son nom noté.
        let a = d.path().join("cle.archive");
        std::fs::write(&a, b"x").unwrap();
        std::fs::write(d.path().join("cle.nom"), b"").unwrap();
        oublier_archive(&nr::ArchiveObtenue { chemin: a.clone(), taille: 1, sha256: String::new(), cle: "cle".into(), nom_d_origine: None });
        assert!(!a.exists() && !d.path().join("cle.nom").exists());
    }

    #[test]
    fn le_savoir_confie_a_fluffy_est_suivi_openkh_ne_l_est_pas() {
        let s: nr::SavoirNexus = serde_json::from_str(ex3::SAVOIR_RE4_FLUFFY_D4B).unwrap();
        assert_eq!(crate::mods::gestionnaire_du_savoir(&s).unwrap(), crate::mods::Gestionnaire::Fluffy);
        crate::mods::verifier_gestionnaire(&s, false).unwrap();
        let mut o = ex::v(ex3::SAVOIR_RE4_FLUFFY_D4B);
        o["gestionnaire"] = "openkh".into();
        let o: nr::SavoirNexus = serde_json::from_value(o).unwrap();
        assert!(crate::mods::verifier_gestionnaire(&o, false).unwrap_err().to_string().contains("OpenKH"));
        assert!(crate::mods::verifier_gestionnaire(&o, true).is_ok(), "un plan fait d'outils seulement");
    }

    // --- M3c : un preset ReShade (contrat 1.63 lots 3 et 3b), sur les exemples RÉELS.

    fn plan_texte(t: &str, jeu: &str, mod_id: u64, file_id: u64) -> nr::ReponsePlan {
        nr::lire_plan(&serde_json::from_str(t).unwrap(), jeu, mod_id, file_id).unwrap()
    }

    #[test]
    fn un_preset_pret_se_lit_et_un_preset_refuse_dit_ses_effets_absents() {
        use crate::nexus_relais::exemples_163 as ex3;
        let vu = vu_du_plan(plan_texte(ex3::PLAN_SHARP_PRET_3B, "skyrimspecialedition", 102004, 447467));
        let PlanVu::Pret { prerequis, outils_cles, reglages, preset, avertissements, .. } = &vu else { panic!("{vu:?}") };
        assert_eq!(prerequis.iter().map(|p| p.mod_id).collect::<Vec<_>>(), [42731, 86492, 43158]);
        assert_eq!(outils_cles, &["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"]);
        assert_eq!((*reglages, *preset), (1, true));
        assert_eq!(avertissements.iter().map(|a| a.sorte.as_str()).collect::<Vec<_>>(), ["dll_deposee", "anti_triche"]);
        // Les outils décrits d'après le registre réel : tous à poser, avec leur taille et leur place.
        let vu = completer_outils(vu, Some(&ex3::registre_reshade()), None, None);
        let PlanVu::Pret { outils, .. } = &vu else { panic!("{vu:?}") };
        assert_eq!(outils.iter().map(|o| (o.cle.as_str(), o.etat.as_str())).collect::<Vec<_>>(), [("reshade", "a_poser"), ("reshade_shaders", "a_poser"), ("reshade_fx_sweetfx", "a_poser"), ("reshade_fx_astrayfx", "a_poser")]);
        assert_eq!((outils[0].taille, outils[0].place), (3_914_528, 9_169_976));
        assert_eq!(outils_selon_le_jeu(&vu, Some(&ex3::registre_reshade())), ["reshade"]);
        // D5d : arrêt AVANT tout téléchargement, avec la liste des effets manquants.
        match vu_du_plan(plan_texte(ex3::PLAN_SHARP_REFUSE_D5D, "skyrimspecialedition", 102004, 447467)) {
            PlanVu::Arret { message, cause } => {
                assert_eq!(cause, "refuse");
                assert_eq!(message, "Ce preset a besoin de 4 effets d'image que Firehouse n'a pas encore : rien n'est téléchargé.");
            }
            autre => panic!("{autre:?}"),
        }
    }

    fn preparation_vide() -> Preparation {
        Preparation {
            fichier: FichierVu { file_id: 1, nom: "f".into(), version: None, taille: Some(1356) },
            prerequis: vec![],
            autres_prerequis: vec![],
            a_confirmer: false,
            sauvegardes: None,
            version_exe: None,
            avertissement_pose: None,
            chargeurs_hors_frogtend: Vec::new(),
            outils: vec![],
            avertissements: vec![],
            a_la_main: vec![],
            gestionnaire: "frogtend".into(),
            preset: false,
            outils_connus: false,
            place_mod: None,
            refus: None,
            p170: Vu170::default(),
        }
    }

    #[test]
    fn le_premier_accord_d_un_preset_connait_ses_outils_et_sa_place() {
        use crate::nexus_relais::exemples_163 as ex3;
        let registre = ex3::registre_reshade();
        // Plan prêt : les 4 outils, preset, place du mod, tous connus.
        let mut p = preparation_vide();
        completer_preparation(&mut p, &plan_texte(ex3::PLAN_SHARP_PRET_3B, "skyrimspecialedition", 102004, 447467), Some(&registre), None, None);
        assert_eq!(p.outils.iter().map(|o| o.cle.as_str()).collect::<Vec<_>>(), ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"]);
        assert_eq!((p.preset, p.outils_connus, p.place_mod), (true, true, Some(1356)));
        // `a_obtenir` sans `outils_attendus` (forme actuelle) : outils inconnus, pas de « En tout ».
        let mut v: serde_json::Value = serde_json::from_str(ex3::PLAN_SHARP_REFUSE_D5D).unwrap();
        v["etat"] = "a_obtenir".into();
        v.as_object_mut().unwrap().remove("effets_absents");
        let mut p = preparation_vide();
        completer_preparation(&mut p, &nr::lire_plan(&v, "skyrimspecialedition", 102004, 447467).unwrap(), Some(&registre), None, None);
        assert!(p.outils.is_empty() && !p.outils_connus && p.preset);
        // `outils_attendus` servi : les outils annoncés dès le premier accord ; une clé hors du registre : pas tous connus.
        v["outils_attendus"] = serde_json::json!(["reshade", "reshade_shaders", "reshade_fx_sweetfx"]);
        let mut p = preparation_vide();
        completer_preparation(&mut p, &nr::lire_plan(&v, "skyrimspecialedition", 102004, 447467).unwrap(), Some(&registre), None, None);
        assert_eq!((p.outils.len(), p.outils_connus), (3, true));
        v["outils_attendus"] = serde_json::json!(["reshade", "reshade_fx_inconnu"]);
        let mut p = preparation_vide();
        completer_preparation(&mut p, &nr::lire_plan(&v, "skyrimspecialedition", 102004, 447467).unwrap(), Some(&registre), None, None);
        assert_eq!((p.outils.len(), p.outils_connus), (1, false));
    }

    #[test]
    fn un_jeton_refuse_n_est_jamais_avale() {
        assert!(matches!(garder_401::<u8>(Err(Erreur::JetonRefuse("x".into()))), Err(Erreur::JetonRefuse(_))));
        assert_eq!(garder_401::<u8>(Err(Erreur::Reseau("x".into()))).unwrap(), None);
        assert_eq!(garder_401(Ok(3u8)).unwrap(), Some(3));
    }

    #[test]
    fn un_jeu_32_bits_arrete_le_plan_avant_tout_telechargement() {
        use crate::nexus_relais::exemples_163 as ex3;
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("Skyrim Special Edition");
        std::fs::create_dir_all(&jeu).unwrap();
        let racines = crate::mods::Racines::seulement_jeu(&jeu);
        let registre = ex3::registre_reshade();
        let savoir: nr::SavoirNexus = serde_json::from_str(ex3::SAVOIR_SKYRIM_D5C).unwrap();
        let vu = || completer_outils(vu_du_plan(plan_texte(ex3::PLAN_SHARP_PRET_3B, "skyrimspecialedition", 102004, 447467)), Some(&registre), None, None);
        let mut pe = vec![0u8; 0x200];
        pe[..2].copy_from_slice(b"MZ");
        pe[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        pe[0x84..0x86].copy_from_slice(&0x014cu16.to_le_bytes());
        pe[0x98..0x9a].copy_from_slice(&0x10bu16.to_le_bytes());
        std::fs::write(jeu.join("SkyrimSE.exe"), &pe).unwrap();
        match arret_si_outil_impossible(vu(), &registre, &savoir, &racines) {
            PlanVu::Arret { message, cause } => assert_eq!((message.starts_with("ReShade n'est proposé que pour les jeux 64 bits"), cause.as_str()), (true, "refuse"), "{message}"),
            autre => panic!("{autre:?}"),
        }
        // 64 bits : le plan reste prêt.
        pe[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        pe[0x98..0x9a].copy_from_slice(&0x20bu16.to_le_bytes());
        std::fs::write(jeu.join("SkyrimSE.exe"), &pe).unwrap();
        assert!(matches!(arret_si_outil_impossible(vu(), &registre, &savoir, &racines), PlanVu::Pret { .. }));
        // Un plan sans outil posé selon le jeu : rien n'est lu.
        let ordinaire = nr::ReponsePlan::Pret(serde_json::from_str(crate::nexus_relais::exemples_162::PLAN_PREREQUIS).unwrap());
        assert!(outils_selon_le_jeu(&vu_du_plan(ordinaire), None).is_empty());
    }
}

/// MS3a : le contrat 1.70 avant le oui (prérequis attendus, refus dit avant tout `obtenir`, parties, durée en secondes).
#[cfg(test)]
mod tests_170 {
    use super::*;
    use crate::nexus_relais::exemples_162 as ex;
    use crate::nexus_relais::exemples_170 as ex7;
    use httpmock::prelude::*;

    fn relais<'a>(c: &'a crate::firehouse::Client, g: &'a std::sync::Mutex<nr::Garde>) -> nr::Relais<'a> {
        nr::Relais::avec(c, g, || 1_795_618_800)
    }

    fn fichiers(file_id: u64, taille: u64) -> serde_json::Value {
        serde_json::json!({"fichiers": [{"file_id": file_id, "nom": "Principal", "nom_fichier": "x.zip", "version": "1.0", "categorie": "main",
            "taille_octets": taille, "depose_le": "2026-11-01T00:00:00+01:00", "principal": true, "garde": true}], "remplacements": []})
    }

    fn savoir() -> SavoirVu {
        SavoirVu { etat: "verifie".into(), version_exe: Some("3.0".into()), ..Default::default() }
    }

    fn epic() -> nr::VersionJeu {
        nr::VersionJeu { boutique: Some("epic".into()), affichee: None, exe: Some("3.0".into()) }
    }

    /// Le serveur d'un mod (cyberpunk2077/4198, fichier 184341) dont le plan lu avant le oui est `plan` ; rend les
    /// compteurs de la fiche et de l'obtention (qui ne doivent jamais être appelées sur un refus).
    fn serveur(s: &MockServer, plan: serde_json::Value) -> (httpmock::Mock<'_>, httpmock::Mock<'_>) {
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fichiers");
            t.status(200).json_body(fichiers(184341, 1_000));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fichier/184341/plan");
            t.status(200).json_body(plan);
        });
        // RED4ext (prérequis de la fiche) sans fichier à installer d'un clic : refusé par la fiche, jamais par le plan.
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/2380/fichiers");
            t.status(200).json_body(serde_json::json!({"fichiers": [{"file_id": 1, "nom": "Option", "nom_fichier": "o.zip", "categorie": "optional"}]}));
        });
        let fiche = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fiche");
            t.status(200).json_body(ex::v(ex::FICHE_IMAGE_4415));
        });
        let obtenir = s.mock(|w, t| {
            w.method(POST).path_contains("/obtenir");
            t.status(200).json_body(serde_json::json!({"ok": true}));
        });
        (fiche, obtenir)
    }

    /// Un plan `refuse` (§ 5, SkyUI sur Epic) : dit AVANT le oui, rien n'est lu de plus ni préparé chez Firehouse.
    #[tokio::test]
    async fn un_mod_refuse_est_dit_avant_le_oui_sans_rien_preparer() {
        let s = MockServer::start();
        let mut plan = ex::v(ex7::PLAN_REFUSE_SKYUI_EPIC);
        plan["jeu"] = "cyberpunk2077".into();
        let (fiche, obtenir) = serveur(&s, plan);
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let (p, r) = preparer_avant_le_oui(&relais(&c, &g), "cyberpunk2077", 4198, None, &savoir(), &[], None, None, None, &epic()).await.unwrap();
        assert!(r.is_none());
        let refus = p.refus.expect("refusé avant le oui");
        assert!(refus.starts_with("Firehouse refuse de poser ce mod.") && refus.contains("« SkyUI »"), "{refus}");
        assert_eq!(p.fichier.file_id, 184341);
        obtenir.assert_hits(0);
        fiche.assert_hits(0);
    }

    /// Un plan `a_obtenir` dont un prérequis REQUIS est refusé (un Firehouse qui n'aurait pas refusé le mod lui-même) :
    /// refusé quand même avant le oui, par le NOM du prérequis ; aucun `obtenir`.
    #[tokio::test]
    async fn un_prerequis_requis_refuse_refuse_le_mod_avant_le_oui() {
        let s = MockServer::start();
        let plan = serde_json::json!({"etat": "a_obtenir", "jeu": "cyberpunk2077", "mod_id": 4198, "file_id": 184341, "boutique": "epic",
            "prerequis_attendus": [{"mod_id": 12604, "nom": "SkyUI", "file_id": null, "taille_octets": null, "besoin": "requis", "etat": "refuse", "motif": "Ce mod a besoin de SKSE."}]});
        let (fiche, obtenir) = serveur(&s, plan);
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let (p, _) = preparer_avant_le_oui(&relais(&c, &g), "cyberpunk2077", 4198, None, &savoir(), &[], None, None, None, &epic()).await.unwrap();
        assert_eq!(p.refus.as_deref(), Some("Ce mod a besoin de « SkyUI », qui ne peut pas être posé : Ce mod a besoin de SKSE. Rien n'est téléchargé."));
        obtenir.assert_hits(0);
        fiche.assert_hits(0);
    }

    /// Un plan qui ne se lit pas (500) : pas d'accord (« Firehouse n'a pas pu vérifier ce mod ») ; un jeton refusé (401)
    /// remonte, jamais avalé.
    #[tokio::test]
    async fn un_plan_illisible_ne_laisse_pas_partir_l_accord_sauf_le_401_qui_remonte() {
        for (statut, attendu) in [(500, Some(PLAN_NON_VERIFIE)), (504, Some(PLAN_NEXUS_MUET)), (404, Some(PLAN_INTROUVABLE)), (401, None)] {
            let s = MockServer::start();
            s.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fichiers");
                t.status(200).json_body(fichiers(184341, 1_000));
            });
            s.mock(|w, t| {
                w.method(GET).path("/api/jeux/v1/nexus/cyberpunk2077/mod/4198/fichier/184341/plan");
                let code = if statut == 504 { "nexus_indisponible" } else { "x" };
                t.status(statut).json_body(serde_json::json!({"ok": false, "code": code, "detail": "x"}));
            });
            let obtenir = s.mock(|w, t| {
                w.method(POST).path_contains("/obtenir");
                t.status(200);
            });
            let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
            let g = std::sync::Mutex::new(nr::Garde::default());
            let r = preparer_avant_le_oui(&relais(&c, &g), "cyberpunk2077", 4198, None, &savoir(), &[], None, None, None, &epic()).await;
            match attendu {
                None => assert!(matches!(r, Err(Erreur::JetonRefuse(_))), "{r:?}"),
                Some(m) => assert_eq!(r.unwrap().0.refus.as_deref(), Some(m), "{statut}"),
            }
            obtenir.assert_hits(0);
        }
    }

    /// `prerequis_attendus` servi : il REMPLACE la liste de la fiche (dont RED4ext, sans fichier, aurait tout refusé) ;
    /// un prérequis déjà posé le dit ; parties, durée et octets sont portés dans la préparation.
    #[tokio::test]
    async fn les_prerequis_attendus_remplacent_ceux_de_la_fiche() {
        let s = MockServer::start();
        let plan = serde_json::json!({"etat": "a_obtenir", "jeu": "cyberpunk2077", "mod_id": 4198, "file_id": 184341, "boutique": "epic",
            "prerequis_attendus": [
                {"mod_id": 12604, "nom": "SkyUI", "file_id": 35407, "taille_octets": 5402133, "besoin": "requis", "etat": "posable", "motif": null},
                {"mod_id": 31001, "nom": "Ciel joli", "file_id": 9, "taille_octets": 1234, "besoin": "facultatif", "etat": "posable", "motif": null},
                {"mod_id": 77, "nom": "Déjà là", "file_id": 1, "taille_octets": 1, "besoin": "requis", "etat": "posable", "motif": null}],
            "touche_parties": true, "touche_parties_motif": "Les mods de contenu laissent des traces dans les sauvegardes.",
            "duree_estimee_s": {"min": 2, "max": 9}, "octets_a_transferer": 5_403_367});
        let (fiche, obtenir) = serveur(&s, plan);
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let (p, r) = preparer_avant_le_oui(&relais(&c, &g), "cyberpunk2077", 4198, None, &savoir(), &[77], None, None, None, &epic()).await.unwrap();
        assert!(r.is_some() && p.refus.is_none(), "{:?}", p.refus);
        assert!(p.prerequis.is_empty(), "la fiche ne compte plus pour les mods prérequis");
        let a = p.p170.prerequis_attendus.as_ref().unwrap();
        assert_eq!(a.iter().map(|x| (x.p.mod_id, x.deja_pose)).collect::<Vec<_>>(), [(Some(12604), false), (Some(31001), false), (Some(77), true)]);
        assert_eq!((p.p170.touche_parties, p.p170.duree_s.clone(), p.p170.octets_a_transferer), (Some(true), Some(nr::DureeEstimee { min: 2, max: 9 }), Some(5_403_367)));
        fiche.assert_hits(1);
        obtenir.assert_hits(0);
        // Ce que l'écran lit : les clés 1.70 à plat dans la préparation.
        let j = serde_json::to_value(&p).unwrap();
        assert_eq!((j["touche_parties"].as_bool(), j["duree_s"]["max"].as_u64(), j["prerequis_attendus"][2]["deja_pose"].as_bool()), (Some(true), Some(9), Some(true)));
        assert_eq!(j["prerequis_attendus"][1]["besoin"], "facultatif");
        assert!(j["refus"].is_null());
    }

    /// Le plan prêt d'un preset (§ 5) vu par l'écran : le facultatif dans ses prérequis, les clés 1.70 à plat.
    #[test]
    fn le_plan_pret_d_un_preset_dit_son_facultatif_et_ses_cles_1_70() {
        let v = ex::v(ex7::PLAN_PRESET_PRET_EPIC);
        let vu = vu_du_plan(nr::lire_plan(&v, "skyrimspecialedition", 102004, 447467).unwrap());
        let PlanVu::Pret { prerequis, p170, .. } = &vu else { panic!("{vu:?}") };
        assert_eq!(prerequis, &vec![PrerequisPlan { mod_id: 42731, file_id: None, facultatif: true }, PrerequisPlan { mod_id: 43158, file_id: None, facultatif: true }]);
        assert_eq!((p170.touche_parties, p170.octets_a_transferer, p170.octets_prerequis), (Some(false), Some(4_447_098), Some(399_817_569)));
        let j = serde_json::to_value(&vu).unwrap();
        assert_eq!((j["etat"].as_str(), j["touche_parties"].as_bool(), j["duree_s"]["max"].as_u64()), (Some("pret"), Some(false), Some(33)));
        assert_eq!(j["prerequis_attendus"][1]["etat"], "refuse");
        assert_eq!(j["prerequis"][0]["facultatif"], true);
        // Un preset n'est jamais refusé avant le oui par un facultatif refusé.
        assert_eq!(refus_avant_le_oui(&nr::lire_plan(&v, "skyrimspecialedition", 102004, 447467).unwrap()), None);
    }

    #[test]
    fn ce_qui_refuse_avant_le_oui_et_ce_qui_ne_refuse_pas() {
        let lu = |x: serde_json::Value| nr::lire_plan(&x, "cyberpunk2077", 1, 2).unwrap();
        // Une liste BLANCHE : tout état autre que prêt, à choisir ou a_obtenir est un refus, même un état nouveau.
        for etat in ["refuse", "inconnu", "a_la_main", "un_etat_tout_neuf"] {
            assert!(refus_avant_le_oui(&lu(serde_json::json!({"etat": etat}))).is_some(), "{etat}");
        }
        assert_eq!(refus_avant_le_oui(&lu(serde_json::json!({"etat": "un_etat_tout_neuf"}))).as_deref(), Some("Ce mod ne peut pas être posé pour l'instant."));
        // `inconnu` (Firehouse 4.100.1) : pas de savoir pour cette copie, avec son motif ; jamais « réessaie ».
        let r = refus_avant_le_oui(&lu(serde_json::json!({"etat": "inconnu", "motif": "savoir établi pour steam — pas encore pour epic"}))).unwrap();
        assert_eq!(r, "Firehouse ne sait pas encore poser les mods de ce jeu sur cette copie. savoir établi pour steam — pas encore pour epic");
        assert!(!r.contains("essaie"));
        // `a_la_main` : ses gestes (le texte) sont dits.
        assert!(refus_avant_le_oui(&lu(serde_json::json!({"etat": "a_la_main", "texte": "Copie le dossier Data."}))).unwrap().contains("Copie le dossier Data."));
        // Un 409 ou un choix invalide avant le oui : « pas pu vérifier ».
        assert_eq!(refus_avant_le_oui(&nr::ReponsePlan::ChoixInvalide("x".into())).as_deref(), Some(PLAN_NON_VERIFIE));
        let pc = nr::ReponsePlan::PlanChange { detail: "x".into(), nouveau: Box::new(lu(serde_json::json!({"etat": "a_obtenir"}))) };
        assert_eq!(refus_avant_le_oui(&pc).as_deref(), Some(PLAN_NON_VERIFIE));
        // Un FOMOD à choisir (réel) n'est PAS un arrêt : il passe (des choix, sans nouvel `obtenir`).
        let choisir = nr::lire_plan(&ex::v(ex::PLAN_SKYRIM_A_CHOISIR), "skyrimspecialedition", 173, 292849).unwrap();
        assert!(matches!(choisir, nr::ReponsePlan::AChoisir(_)));
        assert_eq!(refus_avant_le_oui(&choisir), None);
        assert!(refus_avant_le_oui(&nr::arret_boutique("Pas pour Epic.".into())).is_some());
        // `a_obtenir` : Firehouse le préparera après le oui (jamais un refus).
        assert_eq!(refus_avant_le_oui(&lu(serde_json::json!({"etat": "a_obtenir"}))), None);
        // Un prérequis requis seulement « pas vérifié » : jamais un refus.
        assert_eq!(refus_avant_le_oui(&lu(serde_json::json!({"etat": "a_obtenir", "prerequis_attendus": [{"mod_id": 3, "besoin": "requis", "etat": "inconnu"}]}))), None);
        // Sans nom : jamais un numéro.
        let r = refus_avant_le_oui(&lu(serde_json::json!({"etat": "a_obtenir", "prerequis_attendus": [{"mod_id": 3, "besoin": "requis", "etat": "refuse"}]}))).unwrap();
        assert!(!r.contains('3') && r.contains("un autre mod"), "{r}");
    }

    /// Un outil du registre avec sa durée en secondes : portée dans ce que l'écran lit (absente : `None`).
    #[test]
    fn la_duree_d_un_outil_en_secondes_est_portee() {
        let o: nr::OutilNexus = serde_json::from_value(serde_json::json!({"cle": "reshade", "nom": "ReShade", "duree_estimee_min": {"min": 1, "max": 1}, "duree_estimee_s": {"min": 0, "max": 5}})).unwrap();
        let v = OutilVu::de(&o, None);
        assert_eq!((v.duree_min, v.duree_max, v.duree_s_min, v.duree_s_max), (1, 1, Some(0), Some(5)));
        let o: nr::OutilNexus = serde_json::from_value(serde_json::json!({"cle": "reshade"})).unwrap();
        assert_eq!(OutilVu::de(&o, None).duree_s_max, None);
    }
}

#[cfg(test)]
mod tests_175 {
    //! ZR1-f2 (contrat 1.75) : l'ETag rangé avec la première page des mods, et celui du savoir de l'écran (en mémoire).
    use super::*;
    use httpmock::prelude::*;

    const ETAG: &str = "\"0123456789abcdef01234567\"";

    fn session(dossier: &std::path::Path) -> std::sync::Arc<crate::noyau::Session> {
        crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: "seb".into(), nom: "seb".into(), protege: false },
            dossier.to_path_buf(),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        )
    }

    fn cle(liste: &str) -> CleListe<'_> {
        CleListe { liste, count: 25, tri: None, categorie: None, boutique: Some("gog"), version_exe: None }
    }

    fn page() -> nr::ListeTous {
        serde_json::from_str(include_str!("../../fixtures/nexus162/mods-cyberpunk-recommandes-4415.json")).unwrap()
    }

    fn sans_inm(r: &HttpMockRequest) -> bool {
        !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("if-none-match")))
    }

    /// La page reçue avec son ETag se range et se relit TELLE QUELLE (la page d'un 304 est celle que l'écran avait).
    #[test]
    fn la_premiere_page_se_range_avec_son_etag() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        suite_de_la_page(&s, "cyberpunk2077", Some(&cle("recommandes")), Ok((page(), Some(ETAG.into())))).unwrap();
        assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &cle("recommandes")), Some((ETAG.to_string(), page())));
        // L'écran relit toujours la même page (sans l'ETag, qui ne lui est jamais montré).
        let g = lire_premiere_page(d.path(), "cyberpunk2077", &cle("recommandes")).unwrap();
        assert_eq!(g.liste, serde_json::to_value(page()).unwrap());
        assert!(serde_json::to_value(&g).unwrap().get("etag").is_none());
        // Une page reçue sans ETag efface l'ancien.
        suite_de_la_page(&s, "cyberpunk2077", Some(&cle("recommandes")), Ok((page(), None))).unwrap();
        assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &cle("recommandes")), None);
        assert!(lire_premiere_page(d.path(), "cyberpunk2077", &cle("recommandes")).is_some());
    }

    #[test]
    fn un_etag_pas_valable_n_est_jamais_range_avec_la_page() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        let long = format!("\"{}\"", "a".repeat(nr::ETAG_MAX));
        garder_premiere_page(&s, "cyberpunk2077", &cle("recommandes"), &page(), 1, Some(&long));
        let f = fichier_liste_gardee(d.path(), "cyberpunk2077", &cle("recommandes"));
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert!(v["etag"].is_null());
        // Écrit à la main avec un caractère de contrôle : jamais relu comme ETag.
        std::fs::write(&f, serde_json::to_vec(&serde_json::json!({"garde_le_ms": 1, "liste": page(), "etag": "\"a\u{1}b\""})).unwrap()).unwrap();
        assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &cle("recommandes")), None);
        // Une page d'avant ZR1-f2 (sans champ `etag`) : relue en entier, jamais revalidée.
        std::fs::write(&f, serde_json::to_vec(&serde_json::json!({"garde_le_ms": 1, "liste": page()})).unwrap()).unwrap();
        assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &cle("recommandes")), None);
        // 0.293.0 : un ETag rangé par une autre version de Frogtend (ou sans version) n'est jamais renvoyé ; la page reste
        // montrée hors ligne.
        for lu_par in [serde_json::Value::Null, serde_json::json!("0.0.1")] {
            std::fs::write(&f, serde_json::to_vec(&serde_json::json!({"garde_le_ms": 1, "liste": page(), "etag": ETAG, "lu_par": lu_par})).unwrap()).unwrap();
            assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &cle("recommandes")), None, "{lu_par}");
            assert!(lire_premiere_page(d.path(), "cyberpunk2077", &cle("recommandes")).is_some());
        }
        std::fs::write(&f, serde_json::to_vec(&serde_json::json!({"garde_le_ms": 1, "liste": page(), "etag": ETAG, "lu_par": nr::LU_PAR})).unwrap()).unwrap();
        assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &cle("recommandes")), Some((ETAG.to_string(), page())));
        assert!(lire_premiere_page(d.path(), "cyberpunk2077", &cle("recommandes")).is_some());
    }

    /// Le savoir de l'écran : la 1re lecture range son ETag EN MÉMOIRE, la 2e l'envoie et le 304 rend le même savoir ;
    /// une session remplacée ne range rien ; une erreur oublie l'ETag. Rien n'est écrit dans le dossier du profil.
    #[tokio::test]
    async fn le_savoir_de_l_ecran_se_revalide_en_memoire() {
        let d = tempfile::tempdir().unwrap();
        let s = MockServer::start();
        let entier = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").matches(sans_inm);
            t.status(200).header("ETag", ETAG).body(include_str!("../../fixtures/nexus162/savoir-xcom2.json"));
        });
        let inchange = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir").header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let place = d.path().join("#jeton-test-175");
        let a = savoir_revalide(&place, "savoir:xcom2@", || false, &r, "xcom2", None).await.unwrap();
        let b = savoir_revalide(&place, "savoir:xcom2@", || false, &r, "xcom2", None).await.unwrap();
        assert_eq!(a, b);
        assert_eq!((entier.hits(), inchange.hits()), (1, 1));
        // Une session remplacée : l'ETag reçu est oublié, la lecture suivante repart en entier.
        let place2 = d.path().join("#jeton-test-175-perimee");
        savoir_revalide(&place2, "savoir:xcom2@", || true, &r, "xcom2", None).await.unwrap();
        savoir_revalide(&place2, "savoir:xcom2@", || false, &r, "xcom2", None).await.unwrap();
        assert_eq!((entier.hits(), inchange.hits()), (3, 1));
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0, "rien sur le disque");
    }
    /// `savoir_revalide` : une lecture en échec OUBLIE l'ETag gardé ; un 200 sans ETag aussi.
    #[tokio::test]
    async fn le_savoir_oublie_son_etag_sur_une_erreur_ou_un_200_sans_etag() {
        let d = tempfile::tempdir().unwrap();
        let place = d.path().join("#jeton-test-175-oubli");
        let c_err = MockServer::start();
        c_err.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir");
            t.status(503);
        });
        let c = crate::firehouse::Client::nouveau(&c_err.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        ranger_savoir_etag(&place, "savoir:xcom2@", ETAG);
        assert!(savoir_etag_garde(&place, "savoir:xcom2@"));
        assert!(savoir_revalide(&place, "savoir:xcom2@", || false, &r, "xcom2", None).await.is_err());
        assert!(!savoir_etag_garde(&place, "savoir:xcom2@"), "une erreur oublie l'ETag");
        // Un 200 sans ETag (Firehouse d'avant 1.75) : l'ETag gardé est oublié.
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/xcom2/savoir");
            t.status(200).body(include_str!("../../fixtures/nexus162/savoir-xcom2.json"));
        });
        let c2 = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g2 = std::sync::Mutex::new(nr::Garde::default());
        let r2 = nr::Relais::avec(&c2, &g2, || 1_795_618_800);
        ranger_savoir_etag(&place, "savoir:xcom2@", ETAG);
        savoir_revalide(&place, "savoir:xcom2@", || false, &r2, "xcom2", None).await.unwrap();
        assert!(!savoir_etag_garde(&place, "savoir:xcom2@"), "un 200 sans ETag oublie l'ancien");
    }

    /// La clé LUE par `mods_pc_liste` (revalidation) et `mods_pc_liste_gardee` est la clé ÉCRITE : même fonction, même
    /// fichier, y compris « tous » avec sa version ; jamais de clé pour une page suivante, une recherche, ou « tous » sans
    /// version.
    #[test]
    fn la_cle_lue_est_la_cle_ecrite() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        let ecrite = cle_de_page("tous", 0, None, 25, Some("maj"), Some("visuels"), Some("gog"), Some("2.31")).unwrap();
        assert_eq!((ecrite.liste, ecrite.version_exe, ecrite.boutique, ecrite.tri, ecrite.categorie), ("tous", Some("2.31"), Some("gog"), Some("maj"), Some("visuels")));
        suite_de_la_page(&s, "cyberpunk2077", Some(&ecrite), Ok((page(), Some(ETAG.into())))).unwrap();
        // La lecture de `mods_pc_liste` (offset 0, `q` vide ou blanc) et celle de `mods_pc_liste_gardee` (offset 0, sans q).
        for lue in [cle_de_page("tous", 0, Some("  "), 25, Some("maj"), Some("visuels"), Some("gog"), Some("2.31")), cle_de_page("tous", 0, None, 25, Some("maj"), Some("visuels"), Some("gog"), Some("2.31"))] {
            let lue = lue.unwrap();
            assert_eq!(fichier_liste_gardee(d.path(), "cyberpunk2077", &lue), fichier_liste_gardee(d.path(), "cyberpunk2077", &ecrite));
            assert_eq!(lire_premiere_page_etag(d.path(), "cyberpunk2077", &lue), Some((ETAG.to_string(), page())));
        }
        // Une autre version : une autre clé.
        let autre = cle_de_page("tous", 0, None, 25, Some("maj"), Some("visuels"), Some("gog"), Some("2.4")).unwrap();
        assert_ne!(fichier_liste_gardee(d.path(), "cyberpunk2077", &autre), fichier_liste_gardee(d.path(), "cyberpunk2077", &ecrite));
        // Pas de clé : page suivante, recherche, « tous » sans version.
        assert!(cle_de_page("tous", 25, None, 25, None, None, None, Some("2.31")).is_none());
        assert!(cle_de_page("recommandes", 0, Some("cyber"), 25, None, None, None, None).is_none());
        assert!(cle_de_page("tous", 0, None, 25, None, None, None, None).is_none());
        // Une autre liste n'a jamais de version dans sa clé (lue comme écrite).
        assert_eq!(cle_de_page("recommandes", 0, None, 25, None, None, Some("gog"), Some("2.31")).unwrap().version_exe, None);
    }

    /// Lot 1.77 : le registre RÉEL 4.157.0 (BodySlide), ses listes de valeurs remplies ou non.
    fn registre_177(valeurs: bool) -> nr::RegistreOutils {
        let mut v: serde_json::Value = serde_json::from_str(include_str!("../../fixtures/nexus177/registre-outils-4.157.0.json")).unwrap();
        if valeurs {
            v["bodyslide"]["commandes"][0]["arguments"][1]["valeurs"] = serde_json::json!(["CBBE,CBBE Bodies"]);
            v["bodyslide"]["commandes"][0]["arguments"][5]["valeurs"] = serde_json::json!(["CBBE Curvy"]);
        }
        nr::RegistreOutils { outils: vec![serde_json::from_value(v["bodyslide"].clone()).unwrap(), serde_json::from_value(v["ue4ss_palworld"].clone()).unwrap()], ecartes: 0 }
    }

    fn plan_177() -> nr::ReponsePlan {
        let v = serde_json::json!({
            "ok": true, "jeu": "skyrimspecialedition", "mod_id": 1000, "file_id": 1, "etat": "pret", "etat_savoir": "verifie",
            "revision_savoir": "t", "revision_plan": "p177", "taille_decompressee": 10, "fomod": null, "fichiers": 1, "fichiers_couverts": 1,
            "avertissements": [{"sorte": "apres_pose", "quand": "installation", "texte": "Une fenêtre BodySlide va s'ouvrir quelques instants."}], "a_la_main": [],
            "actions": [
                {"action": "installer_outil", "cle": "bodyslide"},
                {"action": "xml_valeur", "racine": "outil", "chemin": "Config.xml", "element": "Config/TargetGame", "valeur": "4", "si_absent": "refuser"},
                {"action": "poser_mod", "regles": [{"depuis": "CalienteTools/", "vers_racine": "data", "vers": "CalienteTools/"}], "ignorer": []},
                {"action": "executer_outil", "cle": "bodyslide", "commande": "bodyslide_build", "parametres": {"groupes": "CBBE,CBBE Bodies", "preset": "CBBE Curvy"}}
            ]
        });
        nr::lire_plan(&v, "skyrimspecialedition", 1000, 1).unwrap()
    }

    #[test]
    fn l_outil_lance_pendant_la_pose_est_dit_dans_l_accord_et_reverifie_contre_le_registre() {
        let vu = completer_outils(vu_du_plan(plan_177()), Some(&registre_177(true)), None, None);
        let PlanVu::Pret { construction: Some(c), .. } = &vu else { panic!("{vu:?}") };
        assert_eq!((c.outil.as_str(), c.duree_max_s, c.copies_octets), ("BodySlide and Outfit Studio", 600, None));
        let j = serde_json::to_value(&vu).unwrap();
        assert_eq!(j["construction"], serde_json::json!({"outil": "BodySlide and Outfit Studio", "duree_max_s": 600, "copies_octets": null}));
        // L'estimation des copies (lecture seule, bac à sable).
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Data/meshes/a")).unwrap();
        std::fs::write(d.path().join("Data/meshes/a/corps.nif"), b"12345").unwrap();
        std::fs::write(d.path().join("Data/meshes/a/corps.dds"), b"ignore").unwrap();
        let PlanVu::Pret { construction: Some(c), .. } = estimer_construction(vu, d.path()) else { panic!() };
        assert_eq!(c.copies_octets, Some(5));
        // Le registre réel d'aujourd'hui (listes VIDES) : la valeur demandée n'y est pas — arrêt avant tout téléchargement.
        let vu = completer_outils(vu_du_plan(plan_177()), Some(&registre_177(false)), None, None);
        assert!(matches!(&vu, PlanVu::Arret { cause, .. } if cause == "illisible"), "{vu:?}");
        // Un message simple quand la construction n'aboutit pas (jamais un code).
        for c in crate::retours_pose::CODES.iter().filter(|c| c.starts_with("outil_")) {
            let m = message_construction(c, "BodySlide", None, 0);
            assert!(m.contains("« BodySlide »") && m.contains("Le mod est posé") && !m.contains("outil_"), "{m}");
        }
        // S5 : une défaite incomplète n'est jamais dite « défaite » ; le jeu ouvert non plus.
        let m = message_construction("outil_echec", "BodySlide", None, 2);
        assert!(m.contains("certains fichiers (2) n'ont pas pu être remis") && !m.contains("Tout ce qu'il avait fait est défait"), "{m}");
        let m = message_construction("outil_echec", "BodySlide", Some("jeu_ouvert"), 0);
        assert!(m.contains("Le jeu a été ouvert") && !m.contains("est défait."), "{m}");
        // S11 : Frogtend en administrateur.
        assert!(message_construction("outil_echec", "BodySlide", Some("eleve"), 0).contains("administrateur"));
        assert!(message_construction("outil_echec", "BodySlide", Some("outil_modifie"), 0).contains("a changé depuis"));
    }

    /// Le savoir de Skyrim SE pour BodySlide (racine `data`), sur un bac à sable.
    fn savoir_skyrim(avec_data: bool) -> nr::SavoirNexus {
        let racines = if avec_data { serde_json::json!([{"nom": "data", "base": "jeu", "chemin": "Data"}]) } else { serde_json::json!([]) };
        serde_json::from_value(serde_json::json!({
            "ok": true, "jeu": "skyrimspecialedition", "etat": "verifie", "revision": "t", "exe": {"racine": "jeu", "chemin": "SkyrimSE.exe"},
            "gestionnaire": "frogtend", "api_graphique": null, "racines": racines, "bases_connues": ["jeu"], "activation": {"format": "aucun"},
            "arguments_lancement": [], "ne_jamais_ecraser": [], "sauvegardes": ""
        }))
        .unwrap()
    }

    #[test]
    fn la_construction_est_resolue_depuis_le_savoir_avant_l_accord_meme_apres_un_409() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Data/meshes")).unwrap();
        std::fs::write(d.path().join("SkyrimSE.exe"), b"MZ").unwrap();
        std::fs::write(d.path().join("Data/meshes/corps.nif"), b"1234").unwrap();
        let racines = crate::mods::Racines::seulement_jeu(d.path());
        let garde = d.path().join("Frogtend/mods");
        let reg = registre_177(true);
        let vu = || completer_outils(vu_du_plan(plan_177()), Some(&reg), None, None);
        // Le savoir dit où est le dossier des données : la construction passe, la place des copies est estimée.
        let ok = construction_avant_l_accord(vu(), &racines, &garde, &savoir_skyrim(true), &reg);
        assert!(matches!(&ok, PlanVu::Pret { construction: Some(c), .. } if c.copies_octets == Some(4)), "{ok:?}");
        // S10 : sans la racine `data` (dossier de l'outil introuvable) : arrêt avant tout téléchargement.
        let ko = construction_avant_l_accord(vu(), &racines, &garde, &savoir_skyrim(false), &reg);
        assert!(matches!(&ko, PlanVu::Arret { cause, .. } if cause == "illisible"), "{ko:?}");
        // Le programme du jeu absent n'empêche pas BodySlide (il ne le demande pas) ; un 409 imbriqué est vérifié aussi.
        let change = PlanVu::PlanChange { detail: "x".into(), nouveau: Box::new(vu()) };
        let r = construction_avant_l_accord(change, &racines, &garde, &savoir_skyrim(false), &reg);
        assert!(matches!(&r, PlanVu::PlanChange { nouveau, .. } if matches!(**nouveau, PlanVu::Arret { .. })), "{r:?}");
        let change = PlanVu::PlanChange { detail: "x".into(), nouveau: Box::new(vu()) };
        let r = construction_avant_l_accord(change, &racines, &garde, &savoir_skyrim(true), &reg);
        assert!(matches!(&r, PlanVu::PlanChange { nouveau, .. } if matches!(&**nouveau, PlanVu::Pret { construction: Some(c), .. } if c.copies_octets == Some(4))), "{r:?}");
    }
}

/// Contrat 1.79 (partie A) : tout ce qui se rangeait par jeu seul se range par (profil, jeu, DOMAINE) — demandes (avec la
/// migration douce de l'ancien fichier, jamais effacé), programme rangé, version « du jeu ».
#[cfg(test)]
mod tests_179 {
    use super::*;
    use crate::nexus_relais::exemples_162 as ex;

    const KH: &str = include_str!("../../fixtures/nexus179/jeux-nexus-kh-31851.json");

    fn session(dossier: &std::path::Path) -> std::sync::Arc<crate::noyau::Session> {
        crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: "seb".into(), nom: "seb".into(), protege: false },
            dossier.to_path_buf(),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        )
    }

    fn collection_kh() -> nr::JeuxNexusControles {
        let v: serde_json::Value = serde_json::from_str(KH).unwrap();
        nr::controler_jeux_nexus(Some(&v["jeux_nexus"]))
    }

    fn pret(jeu: &str, pose: Option<bool>) -> nr::Demande {
        nr::lire_demande(serde_json::json!({"demande_id": 9, "etat": "pret", "jeu": jeu, "pose_automatique": pose, "pose_motif": null}).to_string().as_bytes(), None).unwrap()
    }

    #[test]
    fn une_collection_a_une_demande_par_jeu_et_l_ancienne_vaut_pour_son_domaine() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        garder_collection(&s, 40, &collection_kh());
        // Une demande d'avant 1.79 (`<id>.json`, par jeu seul) : relue pour SON domaine seulement, jamais effacée.
        let ancienne = fichier_demande(d.path(), 40);
        std::fs::create_dir_all(ancienne.parent().unwrap()).unwrap();
        std::fs::write(&ancienne, serde_json::to_vec(&DemandeGardee { demande: pret("kingdomheartsfinalmix", Some(false)), lue_le: 1 }).unwrap()).unwrap();
        assert_eq!(lire_demande_pour(d.path(), 40, Some("kingdomheartsfinalmix")).map(|g| g.lue_le), Some(1));
        assert_eq!(lire_demande_pour(d.path(), 40, Some("kingdomhearts2finalmix")), None);
        assert_eq!(lire_demande_pour(d.path(), 40, None), None);
        assert!(matches!(refuser_si_pose_manuelle(&s, 40, "kingdomheartsfinalmix"), Err(Erreur::Refus(_))));
        assert!(refuser_si_pose_manuelle(&s, 40, "kingdomhearts2finalmix").is_ok(), "la demande d'un jeu ne vaut pas pour un autre");
        // Une demande pour KH2 : gardée sous son domaine ; dans une collection, aucun jeu de Nexus n'est retenu en silence.
        garder_demande_pour(&s, 40, Some("kingdomhearts2finalmix"), &pret("kingdomhearts2finalmix", Some(false)), 5).unwrap();
        assert!(matches!(refuser_si_pose_manuelle(&s, 40, "kingdomhearts2finalmix"), Err(Erreur::Refus(_))));
        assert_eq!(lire_jeu_nexus(d.path(), 40), None);
        // Prête pour un AUTRE jeu de la collection : notée pour ce jeu-là (rien retenu, rien proposé).
        garder_demande_pour(&s, 40, None, &pret("kingdomheartsrechainofmemories", None), 6).unwrap();
        assert_eq!(lire_demande_pour(d.path(), 40, Some("kingdomheartsrechainofmemories")).map(|g| g.lue_le), Some(6));
        assert_eq!(lire_jeu_nexus(d.path(), 40), None);
        // Prête pour un jeu HORS de la collection : rien de retenu, rien de noté pour lui.
        garder_demande_pour(&s, 40, None, &pret("kingdomhearts3", None), 7).unwrap();
        assert_eq!(lire_demande_pour(d.path(), 40, Some("kingdomhearts3")), None);
        assert_eq!(lire_jeu_nexus(d.path(), 40), None);
        assert!(ancienne.is_file(), "l'ancien fichier n'est jamais effacé");
        // Le nouveau fichier passe devant l'ancien pour son domaine.
        garder_demande_pour(&s, 40, Some("kingdomheartsfinalmix"), &pret("kingdomheartsfinalmix", Some(true)), 8).unwrap();
        assert!(refuser_si_pose_manuelle(&s, 40, "kingdomheartsfinalmix").is_ok());
    }

    #[test]
    fn un_jeu_simple_garde_le_besoin_72_et_sa_demande_d_avant() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        // Une demande d'avant 1.79 sans jeu (en préparation) : elle vaut pour le jeu de Nexus retenu.
        let ancienne = fichier_demande(d.path(), 41);
        std::fs::create_dir_all(ancienne.parent().unwrap()).unwrap();
        let en_prep = nr::lire_demande(br#"{"demande_id": 3, "etat": "en_preparation", "estimation_min": 4}"#, None).unwrap();
        std::fs::write(&ancienne, serde_json::to_vec(&DemandeGardee { demande: en_prep, lue_le: 2 }).unwrap()).unwrap();
        assert_eq!(lire_demande_gardee(d.path(), 41).map(|g| g.lue_le), Some(2), "aucun jeu retenu : la demande sans jeu");
        s.garder_fichier(&fichier_jeu_nexus(d.path(), 41), br#"{"domaine": "batmanarkhamknight"}"#).unwrap();
        assert_eq!(lire_demande_gardee(d.path(), 41).map(|g| g.lue_le), Some(2), "le jeu retenu : la même demande");
        // Prête sous un AUTRE jeu de Nexus : le retenu n'est jamais écrasé (l'écran propose), la demande se lit des deux.
        garder_demande_pour(&s, 41, Some("batmanarkhamknight"), &pret("batmanarkhamknightgoty", None), 9).unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 41).map(|g| g.domaine).as_deref(), Some("batmanarkhamknight"));
        assert_eq!(lire_demande_gardee(d.path(), 41).and_then(|g| g.demande.jeu).as_deref(), Some("batmanarkhamknightgoty"));
        assert!(lire_demande_pour(d.path(), 41, Some("batmanarkhamknightgoty")).is_some());
        // Sans jeu retenu, une demande prête le retient (comme avant 1.79).
        garder_demande_pour(&s, 43, None, &pret("batmanarkhamknight", None), 9).unwrap();
        assert_eq!(lire_jeu_nexus(d.path(), 43).map(|g| g.domaine).as_deref(), Some("batmanarkhamknight"));
        assert!(lire_demande_gardee(d.path(), 43).is_some());
    }

    #[test]
    fn une_demande_partie_sans_jeu_connu_vaut_encore_une_fois_le_jeu_retenu() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        // Jeu inconnu : la demande part sans domaine (`<id>-_.json`), puis Firehouse la sert prête SANS pose automatique.
        garder_demande_pour(&s, 44, None, &nr::lire_demande(br#"{"demande_id": 3, "etat": "en_preparation"}"#, None).unwrap(), 1).unwrap();
        // Plus tard, `/nexus/jeux` retient le jeu : la demande sans domaine se relit toujours (jamais une 2e demande).
        s.garder_fichier(&fichier_jeu_nexus(d.path(), 44), br#"{"domaine": "batmanarkhamknight"}"#).unwrap();
        assert_eq!(lire_demande_gardee(d.path(), 44).map(|g| g.lue_le), Some(1));
        // Prête pour ce jeu, sans pose automatique, gardée sans domaine : la garde refuse toujours la pose.
        let f = fichier_demande_de(d.path(), 44, None);
        std::fs::write(&f, serde_json::to_vec(&DemandeGardee { demande: pret("batmanarkhamknight", Some(false)), lue_le: 2 }).unwrap()).unwrap();
        assert!(matches!(refuser_si_pose_manuelle(&s, 44, "batmanarkhamknight"), Err(Erreur::Refus(_))));
        // Elle visait un AUTRE jeu : elle ne vaut pas pour celui-ci.
        std::fs::write(&f, serde_json::to_vec(&DemandeGardee { demande: pret("batmanarkhamknightgoty", Some(false)), lue_le: 3 }).unwrap()).unwrap();
        assert!(refuser_si_pose_manuelle(&s, 44, "batmanarkhamknight").is_ok());
        // Collection : seulement si elle vise CE jeu (une demande sans jeu ne vaut pour aucun : rien deviné).
        garder_collection(&s, 45, &collection_kh());
        let f = fichier_demande_de(d.path(), 45, None);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        let en_prep = nr::lire_demande(br#"{"demande_id": 4, "etat": "en_preparation"}"#, None).unwrap();
        std::fs::write(&f, serde_json::to_vec(&DemandeGardee { demande: en_prep, lue_le: 4 }).unwrap()).unwrap();
        assert_eq!(lire_demande_pour(d.path(), 45, Some("kingdomheartsfinalmix")), None);
        std::fs::write(&f, serde_json::to_vec(&DemandeGardee { demande: pret("kingdomheartsfinalmix", Some(false)), lue_le: 5 }).unwrap()).unwrap();
        assert_eq!(lire_demande_pour(d.path(), 45, Some("kingdomheartsfinalmix")).map(|g| g.lue_le), Some(5));
        assert_eq!(lire_demande_pour(d.path(), 45, Some("kingdomhearts2finalmix")), None);
    }

    /// Relecture 1.79 (défaut 4) : le jeu suivi regarde la collection de la FICHE gardée, même avant toute ouverture de
    /// la page des mods (aucun fichier de collection encore) : jamais le retenu d'avant pris pour un jeu simple.
    #[test]
    fn le_jeu_suivi_regarde_la_collection_de_la_fiche_gardee() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        let v: serde_json::Value = serde_json::from_str(KH).unwrap();
        s.verrou().garder_fiche(31851, &serde_json::json!({"id": 31851, "titre": "KH", "jeux_nexus": v["jeux_nexus"]}), "2026-12-29").unwrap();
        s.garder_fichier(&fichier_jeu_nexus(d.path(), 31851), br#"{"domaine": "kingdomhearts2finalmix"}"#).unwrap();
        assert_eq!(domaine_suivi(&s, 31851), None, "rien deviné : la question est posée");
        std::fs::write(fichier_sous_jeu(d.path(), 31851), br#"{"domaine": "kingdomheartsfinalmix"}"#).unwrap();
        assert_eq!(domaine_suivi(&s, 31851).as_deref(), Some("kingdomheartsfinalmix"));
        // Un jeu simple : le retenu, comme avant.
        s.garder_fichier(&fichier_jeu_nexus(d.path(), 46), br#"{"domaine": "batmanarkhamknight"}"#).unwrap();
        assert_eq!(domaine_suivi(&s, 46).as_deref(), Some("batmanarkhamknight"));
    }

    /// Relecture 1.79 (défaut 6) : la version « du jeu » se décide à la LECTURE (la collection a pu changer depuis).
    #[test]
    fn la_version_du_jeu_suit_la_collection_d_aujourd_hui() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        // Lue quand le jeu était simple, puis la fiche devient une collection dont ce n'est pas le principal : plus envoyée.
        retenir_version(d.path(), 47, "kingdomheartsfinalmix", Some("1.1".into()));
        assert_eq!(versions_retenues(d.path()).get(&47).map(String::as_str), Some("1.1"));
        garder_collection(&s, 47, &collection_kh());
        assert_eq!(versions_retenues(d.path()).get(&47), None);
        assert_eq!(version_du_jeu_lue(d.path(), 47), None);
        // Lue dans la collection pour un autre jeu, puis la fiche n'a plus qu'un jeu : c'est la version du jeu.
        garder_collection(&s, 48, &collection_kh());
        retenir_version(d.path(), 48, "kingdomheartsfinalmix", Some("1.2".into()));
        assert_eq!(versions_retenues(d.path()).get(&48), None);
        garder_collection(&s, 48, &nr::controler_jeux_nexus(Some(&serde_json::json!([]))));
        assert_eq!(versions_retenues(d.path()).get(&48).map(String::as_str), Some("1.2"));
        // Deux candidates : la dernière lue.
        retenir_version(d.path(), 48, "kingdomhearts2finalmix", Some("2.0".into()));
        assert_eq!(versions_retenues(d.path()).get(&48).map(String::as_str), Some("2.0"));
        assert_eq!(version_retenue(d.path(), 48, "kingdomheartsfinalmix"), Some(Some("1.2".into())), "celle de chaque jeu reste à lui");
    }

    #[test]
    fn la_collection_d_une_demande_est_gardee_recontrolee() {
        let d = tempfile::tempdir().unwrap();
        let profil = d.path().join("profils").join("seb-1");
        let s = session(&profil);
        let v: serde_json::Value = serde_json::from_str(KH).unwrap();
        let mut liste = v["jeux_nexus"].as_array().unwrap().clone();
        liste.push(serde_json::json!({"domaine": "<script>", "principal": false, "etat": "pret"}));
        liste[1]["sous_titre_fr"] = serde_json::json!("<b>KH</b>");
        let recue = nr::lire_demande(serde_json::json!({"demande_id": 9, "etat": "pret", "jeu": "kingdomhearts2finalmix", "jeux_nexus": liste}).to_string().as_bytes(), None).unwrap();
        let gardee = garder_demande_pour(&s, -77, Some("kingdomhearts2finalmix"), &recue, 1).unwrap();
        let c = collection_gardee(&profil, -77);
        assert_eq!(c.entrees.len(), 4, "l'entrée sans domaine valable est écartée");
        assert_eq!(c.entrees[1].sous_titre_fr, "", "un sous-titre avec balise devient vide");
        assert_eq!(nr::controler_jeux_nexus(gardee.jeux_nexus.as_ref()).entrees, c.entrees, "seule la forme contrôlée est rendue et gardée");
        assert_eq!(lire_demande_pour(&profil, -77, Some("kingdomhearts2finalmix")).unwrap().demande, gardee);
        let journal = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(journal.contains("jeu -77 : jeux_nexus servi hors contrat"), "{journal}");
        assert!(!journal.contains("script") && !journal.contains("KH"), "jamais un texte de Firehouse au journal : {journal}");
    }

    #[test]
    fn le_programme_d_une_collection_est_celui_du_jeu_principal() {
        let d = tempfile::tempdir().unwrap();
        let profil = d.path().join("profils").join("seb-1");
        let s = session(&profil);
        garder_collection(&s, -31, &collection_kh());
        let savoir: nr::SavoirNexus = serde_json::from_str(ex::SAVOIR_CYBERPUNK_4415).unwrap();
        retenir_exe_du_savoir(&profil, -31, "kingdomheartsfinalmix", &savoir);
        assert!(!exes_retenus(&profil).contains_key(&-31), "un autre jeu de la collection ne range rien");
        retenir_exe_du_savoir(&profil, -31, "kingdomhearts2finalmix", &savoir);
        assert!(exes_retenus(&profil).contains_key(&-31), "le principal range le programme du jeu");
        // Aucun principal servi : aucun programme rangé.
        garder_collection(&s, -32, &nr::controler_jeux_nexus(Some(&serde_json::json!([{"domaine": "a", "principal": false, "etat": "pret"}, {"domaine": "b", "principal": false, "etat": "pret"}]))));
        retenir_exe_du_savoir(&profil, -32, "a", &savoir);
        assert!(!exes_retenus(&profil).contains_key(&-32));
        // Une version d'un autre jeu de la collection n'est jamais envoyée comme celle du jeu (ni pour une demande d'un autre).
        retenir_version(&profil, -31, "kingdomheartsfinalmix", Some("1.1".into()));
        assert_eq!(version_connue(&profil, -31, Some("kingdomheartsfinalmix")).as_deref(), Some("1.1"));
        assert_eq!(version_connue(&profil, -31, Some("kingdomheartsbirthbysleepfinalmix")), None);
        assert_eq!(version_connue(&profil, -31, None), None);
        retenir_version(&profil, -31, "kingdomhearts2finalmix", Some("2.2".into()));
        assert_eq!(version_connue(&profil, -31, None).as_deref(), Some("2.2"));
        assert_eq!(versions_retenues(&profil).get(&-31).map(String::as_str), Some("2.2"));
    }
}

/// Contrat 1.79 partie D : la liste des mods locaux gardée par profil et par jeu, les sortes posables (refusées sans
/// appel), le plan réel `inconnu`, le nom du manifeste commun. Sur les JSON RÉELS de Firehouse 4.157.0.
#[cfg(test)]
mod tests_179d {
    use super::*;

    const LOCAUX: &str = include_str!("../../fixtures/nexus179/locaux-kh2fm.json");
    const PLAN_MP: &str = include_str!("../../fixtures/nexus179/plan-06bc9a0f9e9c331c.json");
    const KH2: &str = "kingdomhearts2finalmix";
    const MP: &str = "06bc9a0f9e9c331c";
    /// « 2.5 Characters-portraits » (patch_kh) et « 100% Drop Rate » (script_lua) de la liste réelle.
    const PATCH: &str = "0789a0b83107cb6e";
    const SCRIPT: &str = "0e3bb6ad0c159c72";

    fn session(dossier: &std::path::Path) -> std::sync::Arc<crate::noyau::Session> {
        crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: "seb".into(), nom: "seb".into(), protege: false },
            dossier.to_path_buf(),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        )
    }

    fn reelle() -> Vec<nr::ModLocal> {
        nr::lire_locaux(&serde_json::from_str(LOCAUX).unwrap(), KH2).unwrap()
    }

    #[test]
    fn la_liste_est_gardee_par_profil_et_par_jeu_hors_ligne_relue_un_404_l_efface() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        let l = resultat_locaux(&s, KH2, Ok(Some(reelle())), 1_000, &[MP.to_string()]).unwrap();
        assert_eq!((l.mods.len(), l.hors_ligne, l.garde_le_ms), (18, false, Some(1_000)));
        assert!(l.mods.iter().find(|m| m.m.mod_local == MP).unwrap().pose);
        assert_eq!(l.mods.iter().filter(|m| m.pose).count(), 1);
        let f = fichier_locaux(d.path(), KH2);
        assert!(f.starts_with(d.path()), "dans le dossier du PROFIL, jamais dans un cache commun");
        // Firehouse injoignable : la dernière liste gardée, marquée hors ligne.
        let h = resultat_locaux(&s, KH2, Err(Erreur::Reseau("coupé".into())), 2_000, &[]).unwrap();
        assert_eq!((h.mods.len(), h.hors_ligne, h.garde_le_ms), (18, true, Some(1_000)));
        // Un autre jeu de la collection n'a rien de gardé : l'erreur remonte.
        assert!(resultat_locaux(&s, "kingdomheartsfinalmix", Err(Erreur::Reseau("coupé".into())), 2_000, &[]).is_err());
        // Un refus qui n'est pas une panne (réponse illisible) : jamais « hors ligne ».
        assert!(resultat_locaux(&s, KH2, Err(Erreur::Serveur(nr::REPONSE_ILLISIBLE.into())), 2_000, &[]).is_err());
        // 404 (jeu inconnu ou caché à ce profil) : la liste est effacée, sans rien dire de plus.
        let vide = resultat_locaux(&s, KH2, Ok(None), 3_000, &[]).unwrap();
        assert!(vide.mods.is_empty() && !vide.hors_ligne);
        assert!(!f.exists());
        assert!(resultat_locaux(&s, KH2, Err(Erreur::Reseau("coupé".into())), 4_000, &[]).is_err(), "plus rien de gardé");
        // 401 : effacée aussi, l'erreur remonte.
        resultat_locaux(&s, KH2, Ok(Some(reelle())), 5_000, &[]).unwrap();
        assert!(matches!(resultat_locaux(&s, KH2, Err(Erreur::JetonRefuse("x".into())), 6_000, &[]), Err(Erreur::JetonRefuse(_))));
        assert!(!f.exists());
    }

    #[test]
    fn seule_une_archive_prete_se_pose_les_autres_sortes_sont_refusees_sans_appel() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        // Rien de gardé : à relire (aucun appel ici : la fonction ne parle jamais à Firehouse).
        assert!(matches!(local_posable(d.path(), KH2, MP, None), Err(Erreur::Refus(m)) if m == LOCAL_A_RELIRE));
        let mut l = reelle();
        let texture = l.iter().position(|m| m.nom == "Texture HD KH2").unwrap();
        l[texture].sorte = "archive".into();
        l[texture].etat = "en_preparation".into();
        l[texture].fichier = None;
        resultat_locaux(&s, KH2, Ok(Some(l.clone())), 1_000, &[]).unwrap();
        assert_eq!(local_posable(d.path(), KH2, MP, None).unwrap().nom, "MP Cost Reduction");
        assert!(matches!(local_posable(d.path(), KH2, PATCH, None), Err(Erreur::Refus(m)) if m == nr::LOCAL_PLUS_TARD));
        assert!(matches!(local_posable(d.path(), KH2, SCRIPT, None), Err(Erreur::Refus(m)) if m == nr::LOCAL_PLUS_TARD));
        assert!(matches!(local_posable(d.path(), KH2, &l[texture].mod_local, None), Err(Erreur::Refus(m)) if m == nr::LOCAL_EN_PREPARATION));
        assert!(matches!(local_posable(d.path(), KH2, MP, Some(true)), Err(Erreur::Refus(m)) if m == LOCAL_DANS_UN_PACK));
        assert!(matches!(local_posable(d.path(), KH2, "06BC9A0F9E9C331C", None), Err(Erreur::Refus(m)) if m == nr::MOD_LOCAL_INVALIDE));
        // Gardée pour un AUTRE jeu de la collection : pas pour celui-ci.
        assert!(matches!(local_posable(d.path(), "kingdomheartsfinalmix", MP, None), Err(Erreur::Refus(m)) if m == LOCAL_A_RELIRE));
    }

    #[test]
    fn le_plan_reel_inconnu_dit_le_motif_de_firehouse_tel_quel() {
        let v: serde_json::Value = serde_json::from_str(PLAN_MP).unwrap();
        let r = nr::lire_plan_cible(&v, KH2, &nr::Cible::Local { mod_local: MP.into() }).unwrap();
        assert_eq!(vu_du_plan_local(r), PlanVu::Arret { message: "Impossible de le dire avant d'avoir vu les fichiers du mod.".into(), cause: "inconnu".into() });
        // Un motif servi passe d'abord, tel quel ; rien du tout : notre phrase.
        let mut m = v.clone();
        m["motif"] = "Pas de savoir de pose pour ce jeu.".into();
        let r = nr::lire_plan_cible(&m, KH2, &nr::Cible::Local { mod_local: MP.into() }).unwrap();
        assert!(matches!(vu_du_plan_local(r), PlanVu::Arret { message, .. } if message == "Pas de savoir de pose pour ce jeu."));
        let r = nr::lire_plan_cible(&serde_json::json!({"etat": "refuse"}), KH2, &nr::Cible::Local { mod_local: MP.into() }).unwrap();
        assert!(matches!(vu_du_plan_local(r), PlanVu::Arret { cause, .. } if cause == "refuse"));
    }

    #[test]
    fn dans_le_doute_un_mod_de_nexus_est_note_sous_le_libelle_neutre() {
        let fiche = |p: Option<&str>| nr::FicheNexus { public: p.map(String::from), ..Default::default() };
        let neutre = (crate::mods::NOM_RESERVE.to_string(), String::new());
        let nom = ("Un mod".to_string(), "Un mod-12-1.zip".to_string());
        let n = |f: Option<&nr::FicheNexus>, admin: bool| noms_pour_le_manifeste("Un mod", "Un mod-12-1.zip", None, None, f, admin);
        // Comme FicheCourte::de : tout ce qui n'est pas `tous` (ado, public absent, casse différente) est réservé.
        for p in [Some("ado"), Some("Tous"), Some("reserve"), None] {
            assert_eq!(n(Some(&fiche(p)), false), neutre, "{p:?}");
        }
        // Sans fiche lisible : réservé pour un profil admin, son nom pour un autre profil (jamais d'adulte chez lui).
        assert_eq!(n(None, true), neutre);
        assert_eq!(n(None, false), nom);
        assert_eq!(n(Some(&fiche(Some("tous"))), true), nom);
    }

    #[test]
    fn un_public_relu_different_efface_la_liste_gardee() {
        let d = tempfile::tempdir().unwrap();
        let s = session(d.path());
        resultat_locaux(&s, KH2, Ok(Some(reelle())), 1_000, &[]).unwrap();
        let f = fichier_locaux(d.path(), KH2);
        oublier_locaux_si_public_change(d.path(), KH2, &Erreur::Conflit("autre chose".into()));
        oublier_locaux_si_public_change(d.path(), KH2, &Erreur::Reseau(nr::LOCAL_PUBLIC_CHANGE.into()));
        assert!(f.exists(), "une autre erreur ne touche pas la liste");
        oublier_locaux_si_public_change(d.path(), KH2, &Erreur::Conflit(nr::LOCAL_PUBLIC_CHANGE.into()));
        assert!(!f.exists());
        assert!(matches!(local_posable(d.path(), KH2, MP, None), Err(Erreur::Refus(m)) if m == LOCAL_A_RELIRE), "relis la page");
    }

    #[test]
    fn aucun_retour_de_pose_pour_un_mod_local() {
        let local = nr::Cible::Local { mod_local: MP.into() };
        let nexus = nr::Cible::Nexus { mod_id: 269, file_id: 1109 };
        let echec = crate::mods::SuiviPose { code: Some("inconnu"), ..Default::default() };
        assert!(!retour_de_pose_a_noter(&local, &echec));
        assert!(!retour_de_pose_a_noter(&local, &crate::mods::SuiviPose::default()));
        assert!(retour_de_pose_a_noter(&nexus, &echec));
        assert!(!retour_de_pose_a_noter(&nexus, &crate::mods::SuiviPose { pas_de_retour: true, ..Default::default() }));
    }

    #[test]
    fn un_mod_reserve_n_entre_jamais_dans_le_cache_commun_ni_sous_son_nom() {
        let d = tempfile::tempdir().unwrap();
        let garde = d.path().join("jeu/Frogtend/mods");
        let mut m = reelle().into_iter().find(|m| m.mod_local == MP).unwrap();
        assert_eq!(dossier_de_travail(d.path(), &garde, Some(&m)), garde.join("telechargements"));
        assert_eq!(noms_pour_le_manifeste("Nom venu de l'écran", "x.zip", Some("MP Cost Reduction 1.1.zip"), Some(&m), None, true), ("MP Cost Reduction".into(), "MP Cost Reduction 1.1.zip".into()), "le nom de la liste, jamais celui de l'écran");
        m.public = "reserve".into();
        let travail = dossier_de_travail(d.path(), &garde, Some(&m));
        assert!(travail.starts_with(d.path().join(DOSSIER_JEUX_NEXUS)) && !travail.starts_with(&garde), "dans le dossier du profil");
        assert_eq!(noms_pour_le_manifeste("MP Cost Reduction", "MP.zip", Some("MP.zip"), Some(&m), None, false), (crate::mods::NOM_RESERVE.into(), String::new()));
        // Un mod de Nexus dont la fiche dit `adulte` : libellé neutre aussi ; `tous` ou sans fiche : son nom.
        let fiche = |p: Option<&str>| nr::FicheNexus { public: p.map(String::from), ..Default::default() };
        let n = |f: Option<&nr::FicheNexus>| noms_pour_le_manifeste("Un mod", "Un mod-12-1.zip", None, None, f, false);
        assert_eq!(n(Some(&fiche(Some("adulte")))), (crate::mods::NOM_RESERVE.into(), String::new()));
        assert_eq!(n(Some(&fiche(Some("tous")))), ("Un mod".into(), "Un mod-12-1.zip".into()));
        assert_eq!(n(None), ("Un mod".into(), "Un mod-12-1.zip".into()), "un profil non admin sans fiche : son nom");
        assert_eq!(dossier_de_travail(d.path(), &garde, None), garde.join("telechargements"));
    }
}
