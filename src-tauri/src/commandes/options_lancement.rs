//! ZR1-d et ZR1-e (✅ Seb 18/12) : les commandes des OPTIONS DE LANCEMENT d'un jeu PC. Minces : le travail (rangement
//! pour le PC, validation, mode avancé relu dans les réglages du profil) est dans `crate::options_lancement`.
//! Aucune ne journalise la valeur d'une option, et rien n'est envoyé à Firehouse.

use crate::erreurs::Resultat;
use crate::noyau::Noyau;
use crate::options_lancement::ListeOptions;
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
