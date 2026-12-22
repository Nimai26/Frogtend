//! ZR1-d et ZR1-e (✅ Seb 18/12) : les commandes des OPTIONS DE LANCEMENT d'un jeu PC. Minces : le travail (rangement
//! pour le PC, validation, mode avancé relu dans les réglages du profil) est dans `crate::options_lancement`.
//! Aucune ne journalise la valeur d'une option, et rien n'est envoyé à Firehouse.

use crate::erreurs::{Erreur, Resultat};
use crate::noyau::Noyau;
use crate::options_lancement::{ListeOptions, Propositions};
use tauri::State;

/// Les options d'un jeu, avec `applicable` (et son motif) et l'état du mode avancé du profil ouvert.
#[tauri::command]
pub async fn options_lancement_lister(noyau: State<'_, Noyau>, id: i64) -> Resultat<ListeOptions> {
    noyau.options_lancement_lister(id).await
}

/// Ajoute une option (mode avancé du profil ouvert exigé, revalidée par le cœur).
#[tauri::command]
pub async fn options_lancement_ajouter(noyau: State<'_, Noyau>, id: i64, valeur: String) -> Resultat<ListeOptions> {
    noyau.options_lancement_ajouter(id, &valeur).await
}

/// Retire une option (permis à tous).
#[tauri::command]
pub async fn options_lancement_retirer(noyau: State<'_, Noyau>, id: i64, valeur: String) -> Resultat<ListeOptions> {
    noyau.options_lancement_retirer(id, &valeur).await
}

/// Met de côté le fichier abîmé des options de ce PC et repart à neuf (permis à tous ; le fichier est gardé).
#[tauri::command]
pub async fn options_lancement_repartir(noyau: State<'_, Noyau>, id: i64) -> Resultat<ListeOptions> {
    noyau.options_lancement_repartir(id).await
}

/// ZR1-f1 : la version du programme d'un jeu pour les bornes des options servies (rangée par les Mods PC pour le profil
/// ouvert, relue sur le disque) ; `None` : inconnue.
pub(crate) async fn version_pour_les_options(noyau: &Noyau, j: crate::jeux_pc::JeuPc) -> Option<String> {
    let s = noyau.session().await.ok()?;
    let d = s.dossier.clone();
    tauri::async_runtime::spawn_blocking(move || crate::commandes::mods_pc::version_durable(&d, &j)).await.ok().flatten()
}

/// ZR1-f1 : les options de lancement PROPOSÉES par Firehouse pour un jeu PC, chacune avec son état sur ce PC (rien
/// n'est écrit). Un jeu qui n'est pas un jeu PC : aucune (Firehouse n'est pas demandé).
#[tauri::command]
pub async fn options_lancement_propositions(noyau: State<'_, Noyau>, id: i64) -> Resultat<Propositions> {
    let j = noyau.jeu_visible(id).await?;
    if j.plateforme != "Windows" {
        return Ok(Propositions::default());
    }
    let (triche, _) = crate::commandes::triche_pour_les_options(&noyau, id, true).await?;
    let version = version_pour_les_options(&noyau, j).await;
    noyau.options_lancement_propositions(id, &triche, version).await
}

/// ZR1-f1 : pose, APRÈS le oui, les options cochées (`choisies`) parmi celles montrées avec une case (`proposees`) ;
/// tout est revérifié par le cœur d'après `/triche` RELU (jamais ce que l'interface a gardé). `mod_lie` : le mod qui les
/// a demandées (`options_liees`), rangé avec l'option. Rend la liste des options.
#[tauri::command]
pub async fn options_lancement_poser(noyau: State<'_, Noyau>, id: i64, proposees: Vec<String>, choisies: Vec<String>, mod_lie: Option<String>) -> Resultat<ListeOptions> {
    if proposees.len() > crate::options_lancement::PROPOSEES_MAX || choisies.len() > proposees.len() {
        return Err(Erreur::Refus(crate::options_lancement::MOTIF_POSE_DOUTEUSE.into()));
    }
    let j = noyau.jeu_visible(id).await?;
    let (triche, fiche) = crate::commandes::triche_pour_les_options(&noyau, id, false).await?;
    let version = version_pour_les_options(&noyau, j).await;
    let source = match fiche {
        Some(f) => format!("firehouse:{f}"),
        None => "firehouse:recherche".into(),
    };
    let d = crate::options_lancement::DemandePose { source: &source, proposees: &proposees, choisies: &choisies, mod_lie: mod_lie.as_deref() };
    noyau.options_lancement_poser(id, &triche, version, &d).await
}
