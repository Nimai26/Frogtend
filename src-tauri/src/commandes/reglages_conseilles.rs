//! ZR2 (contrat 1.76, besoin 93 ; ✅ Seb 22/12) : les commandes des RÉGLAGES CONSEILLÉS d'un jeu PC. Minces : la lecture
//! stricte, les états, la pose et le retrait sont dans `crate::reglages_conseilles`. La pose relit TOUJOURS `/triche`
//! (jamais ce que l'écran a gardé : [`triche_relue`]) ; la pose et le retrait occupent le jeu, vérifient qu'il est fermé et
//! mettent ses parties à l'abri d'abord (déclencheur `avant_reglage`), puis revérifient le profil JUSTE AVANT d'écrire.
//! Firehouse injoignable (hors ligne, jeton refusé) : les réglages POSÉS restent listés (depuis le rangement) et
//! retirables — jamais une erreur à la place de la liste. Le journal ne dit que des identifiants et des nombres.

use crate::erreurs::{Erreur, Resultat};
use crate::noyau::{Noyau, Session};
use crate::reglages_conseilles as rc;
use serde_json::Value;
use tauri::{AppHandle, State};

/// Ce que Firehouse a répondu pour l'écran : la réponse, ou rien (injoignable ; `true` : jeton refusé). Un profil
/// changé entre-temps reste une erreur (jamais la liste d'un autre).
pub(crate) enum Reponse {
    Servie(Value),
    /// Pas de liste de Firehouse. `motif` : pourquoi, quand ce n'est PAS une panne du réseau (jeu inconnu de Firehouse
    /// pour ce profil, erreur sur ce PC) ; `None` : Firehouse ne répond pas.
    Injoignable { motif: Option<String>, jeton_refuse: bool },
}

/// Le motif d'un jeu que Firehouse ne connaît pas (404 : inexistant, ou caché à ce profil).
pub(crate) const MOTIF_INCONNU: &str = "Ce jeu n'est pas connu de Firehouse pour ton profil : pas de réglages conseillés. Ceux déjà appliqués restent ici.";

pub(crate) fn reponse(r: Resultat<Value>) -> Resultat<Reponse> {
    match r {
        Ok(v) => Ok(Reponse::Servie(v)),
        Err(e @ Erreur::Perimee(_)) => Err(e),
        Err(Erreur::JetonRefuse(_)) => Ok(Reponse::Injoignable { motif: None, jeton_refuse: true }),
        Err(Erreur::Reseau(_) | Erreur::Serveur(_)) => Ok(Reponse::Injoignable { motif: None, jeton_refuse: false }),
        Err(Erreur::Introuvable(_)) => Ok(Reponse::Injoignable { motif: Some(MOTIF_INCONNU.into()), jeton_refuse: false }),
        // Une erreur sur ce PC (ou un refus) : son motif, jamais « Firehouse ne répond pas ».
        Err(e) => Ok(Reponse::Injoignable { motif: Some(e.to_string()), jeton_refuse: false }),
    }
}

/// `/triche` RELU pour une pose (jamais la mémoire courte de l'écran), puis le profil revérifié : un profil changé
/// pendant la question = refus (`Perimee`).
pub(crate) async fn triche_relue(s: &Session, criteres: &super::OuChercher) -> Resultat<Value> {
    let v = super::triches_avec(&s.source, criteres).await?;
    profil_toujours_la(s)?;
    Ok(v)
}

/// Le profil de la session est-il toujours celui ouvert ? Sinon `Perimee` (rien n'est écrit pour un autre profil).
pub(crate) fn profil_toujours_la(s: &Session) -> Resultat<()> {
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    Ok(())
}

/// Les réglages d'un jeu calculés sur le disque (hors du fil de l'interface ; rien n'est écrit). `r` : ce que Firehouse a
/// répondu (injoignable : les réglages posés seulement).
async fn calculer(noyau: &Noyau, j: crate::jeux_pc::JeuPc, r: Reponse) -> Resultat<rc::Reglages> {
    let version = super::options_lancement::version_pour_les_options(noyau, j.clone()).await;
    let moi = noyau.actif().await.ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))?.id;
    let profils = noyau.profils.lister();
    tauri::async_runtime::spawn_blocking(move || {
        let racines = super::mods_pc::racines_du_jeu(&j);
        let garde = rc::garde_en_lecture(&j);
        let mods = garde.as_deref().map(rc::cles_des_mods).unwrap_or_default();
        let noms = |p: &str| profils.iter().find(|x| x.id == p).map(|x| x.nom.clone());
        let c = rc::Contexte { copie: rc::copie_du_jeu(&j), version: version.as_deref(), racines: racines.as_ref(), moi: &moi, noms: &noms, mods: &mods };
        let (triche, jeton_refuse, motif) = match &r {
            Reponse::Servie(v) => (Some(v), false, None),
            Reponse::Injoignable { motif, jeton_refuse } => (None, *jeton_refuse, motif.clone()),
        };
        let mut x = rc::reglages_du_jeu(triche, garde.as_deref(), &c);
        x.jeton_refuse = jeton_refuse;
        x.motif_injoignable = motif;
        x
    })
    .await
    .map_err(|_| Erreur::Disque("La lecture des réglages conseillés s'est arrêtée brutalement.".into()))
}

/// Les réglages conseillés par Firehouse pour un jeu PC, chacun avec son état sur ce PC (rien n'est écrit), et les
/// réglages déjà posés même s'ils ne sont plus servis. Firehouse injoignable (ou `hors_ligne` : l'interface n'a pas eu
/// de réponse à temps) : les réglages posés seulement, avec `injoignable`. Un jeu qui n'est pas un jeu PC : aucun. La
/// réponse `/triche` de la même ouverture est reprise (les options de lancement la lisent aussi).
#[tauri::command]
pub async fn reglages_conseilles(noyau: State<'_, Noyau>, id: i64, hors_ligne: Option<bool>) -> Resultat<rc::Reglages> {
    let j = noyau.jeu_visible(id).await?;
    if j.plateforme != "Windows" {
        return Ok(rc::Reglages::default());
    }
    let debut = std::time::Instant::now();
    // 0.277.1 (diagnostic, essai de Seb du 22/12 : entrée absente pour Skyrim Epic) : par où passe la lecture, et ce
    // qu'elle donne — des nombres et des mots fixes seulement (ni chemin, ni clé, ni valeur, ni titre).
    let route = match super::criteres_jeu_importe(&noyau, id).await {
        Ok(super::OuChercher::Fiche(_)) => "fiche",
        Ok(super::OuChercher::FicheSinon(..)) => "fiche_sinon_recherche",
        Ok(super::OuChercher::Recherche(_)) => "recherche",
        Err(_) => "criteres_en_erreur",
    };
    let r = lecture_ecran(hors_ligne == Some(true), || async { super::triche_pour_les_options(&noyau, id, true).await.map(|(v, _)| v) }).await?;
    let bruts = match &r {
        Reponse::Servie(v) => v.get("reglages_conseilles").and_then(Value::as_array).map_or(-1, |a| a.len() as i64),
        Reponse::Injoignable { .. } => -2,
    };
    let x = calculer(&noyau, j, r).await;
    let etats = match &x {
        Ok(x) => x.propositions.iter().map(|p| p.etat.nom()).collect::<Vec<_>>().join(","),
        Err(_) => "erreur".into(),
    };
    noyau.journaliser(&format!(
        "réglages conseillés (lecture) : jeu {id}, hors ligne {}, route {route}, servis bruts {bruts}, états [{etats}], {} ms",
        hors_ligne == Some(true),
        debut.elapsed().as_millis()
    ));
    x
}

/// Le jeu prêt à être réglé : prêt chez sa boutique, occupé (ni partie ni autre pose pendant ce temps), fermé, ses
/// parties à l'abri (puis revérifié fermé). Rend le dossier du jeu et sa garde, et ce qui le tient.
async fn preparer<'a>(app: &AppHandle, noyau: &'a Noyau, id: i64) -> Resultat<(std::path::PathBuf, std::path::PathBuf, super::mods_pc::TravailPc, crate::noyau::Occupe<'a>)> {
    let super::PourMod { dossier, garde, .. } = super::jeu_pour_un_mod_avec(noyau, id, false).await?;
    let s = noyau.session().await?;
    let travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    let occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    super::mods_pc::jeu_libre_maintenant(app, &dossier, id).await?;
    super::abri_avant(noyau, id, crate::abri_parties::DECLENCHEUR_AVANT_REGLAGE, true).await?;
    super::mods_pc::jeu_libre_maintenant(app, &dossier, id).await?;
    Ok((dossier, garde, travail, occupe))
}

/// La garde d'un jeu pour y noter seulement des « laissés de côté » (rien n'est écrit dans le jeu) : celle des mods,
/// jamais chez la boutique ni par un lien.
fn garde_pour_noter(j: &crate::jeux_pc::JeuPc) -> Resultat<std::path::PathBuf> {
    let i = j.installation.as_ref().ok_or_else(|| Erreur::Refus(rc::MOTIF_PAS_INSTALLE.into()))?;
    let dossier = std::path::PathBuf::from(&i.dossier);
    match &i.boutique {
        Some(_) => super::garde_hors_de_la_boutique(j, &dossier),
        None => Ok(crate::mods::dossier_mods(&dossier)),
    }
}

/// Pose, APRÈS le oui, les réglages cochés (`choisies`) parmi ceux montrés avec une case (`proposees` : clé et révision
/// montrée) ; tout est recalculé d'après `/triche` RELU. Un réglage montré et décoché est noté « laissé de côté » à sa
/// révision ; une révision changée depuis l'accord est écartée (et dite). Rend les réglages relus (Firehouse muet : les
/// posés, depuis le rangement), avec le bilan.
#[tauri::command]
pub async fn reglages_conseilles_poser(app: AppHandle, noyau: State<'_, Noyau>, id: i64, proposees: Vec<(String, u64)>, choisies: Vec<String>) -> Resultat<rc::Reglages> {
    let quand = crate::noyau::maintenant();
    // Une demande qui ne peut pas venir d'un accord : refusée avant toute question.
    if !(rc::DemandePose { source: "", proposees: &proposees, choisies: &choisies, auteur: "", date: &quand }).plausible() {
        return Err(Erreur::Refus(rc::MOTIF_POSE_DOUTEUSE.into()));
    }
    let j = noyau.jeu_visible(id).await?;
    let copie = rc::copie_du_jeu(&j).map_err(|m| Erreur::Refus(format!("Pas pour ta copie ({m}) : rien n'est changé.")))?;
    let criteres = super::criteres_jeu_importe(&noyau, id).await?;
    let source = match &criteres {
        super::OuChercher::Fiche(f) | super::OuChercher::FicheSinon(f, _) => format!("firehouse:{f}"),
        super::OuChercher::Recherche(_) => "firehouse:recherche".into(),
    };
    let s = noyau.session().await?;
    let moi = s.profil.id.clone();
    let n: &Noyau = &noyau;
    let (app, j, proposees, choisies, source, quand) = (&app, &j, &proposees, &choisies, &source, &quand);
    relire_verifier_ecrire(
        // `/triche` RELU (jamais la mémoire de l'écran).
        || triche_relue(&s, &criteres),
        || profil_toujours_la(&s),
        move |triche: Value| async move {
            let avant = calculer(n, j.clone(), Reponse::Servie(triche.clone())).await?;
            let touchables: Vec<String> = avant
                .propositions
                .iter()
                .filter(|x| matches!(x.etat, rc::EtatReglage::AProposer | rc::EtatReglage::Refusee) && proposees.iter().any(|(c, _)| c == &x.cle_reglage))
                .map(|x| x.cle_reglage.clone())
                .collect();
            // Rien de montré qui soit encore proposable : rien n'est écrit (ni fichier, ni rangement), sans abri.
            if touchables.is_empty() {
                if !choisies.is_empty() {
                    n.journaliser(&format!("jeu {id} : réglages conseillés de Firehouse, 0 posé(s), {} écarté(s) (plus proposés)", choisies.len()));
                }
                let mut r = avant;
                r.bilan = Some(rc::Bilan { ecartees: choisies.len(), ..Default::default() });
                return Ok(Etape::Fini(r));
            }
            let a_poser = choisies.iter().any(|c| touchables.contains(c));
            // Seulement des réglages laissés de côté : rien n'est écrit dans le jeu (ni abri, ni occupation) ; noté dans
            // sa garde.
            let (dossier, garde, tenue) = if a_poser {
                let (d, g, t, o) = preparer(app, n, id).await?;
                (d, g, Some((t, o)))
            } else {
                let g = garde_pour_noter(j)?;
                let d = std::path::PathBuf::from(j.installation.as_ref().map(|i| i.dossier.clone()).unwrap_or_default());
                (d, g, None)
            };
            Ok(Etape::Ecrire((dossier, garde, tenue, triche)))
        },
        // Le profil a été revérifié JUSTE AVANT (l'abri a pu durer) : jamais une pose au nom d'un autre profil.
        move |(dossier, garde, tenue, triche)| async move {
            let version = super::options_lancement::version_pour_les_options(n, j.clone()).await;
            let profils = n.profils.lister();
            let (moi2, source2, quand2, proposees2, choisies2) = (moi.clone(), source.clone(), quand.clone(), proposees.clone(), choisies.clone());
            let b = tauri::async_runtime::spawn_blocking(move || {
                let racines = crate::mods::Racines::du_systeme(&dossier);
                let mods = rc::cles_des_mods(&garde);
                let noms = |p: &str| profils.iter().find(|x| x.id == p).map(|x| x.nom.clone());
                let c = rc::Contexte { copie: Ok(copie.clone()), version: version.as_deref(), racines: Some(&racines), moi: &moi2, noms: &noms, mods: &mods };
                let servis = rc::reglages_servis(&triche);
                let p = rc::propositions(&servis, &rc::lire(&garde), &c);
                let d = rc::DemandePose { source: &source2, proposees: &proposees2, choisies: &choisies2, auteur: &moi2, date: &quand2 };
                rc::poser(&garde, &racines, &servis, &p, copie.as_deref(), &d)
            })
            .await
            .map_err(|_| Erreur::Disque("La pose des réglages conseillés s'est arrêtée brutalement.".into()))??;
            drop(tenue);
            n.journaliser(&rc::journal_pose(id, &b));
            // Tout est écrit : une relecture de Firehouse qui échoue rend quand même la liste (depuis le rangement),
            // jamais une erreur.
            let r = reponse(super::triche_pour_les_options(n, id, true).await.map(|(v, _)| v))?;
            let mut r = calculer(n, j.clone(), r).await?;
            r.bilan = Some(b);
            Ok(r)
        },
    )
    .await
}

/// Ce que la préparation d'une pose décide : c'est fini (rien à écrire), ou écrire avec ce qui a été préparé.
pub(crate) enum Etape<P, T> {
    Fini(T),
    Ecrire(P),
}

/// La séquence d'une pose, testable sans AppHandle : `/triche` RELU (`lire`), le profil revérifié, la préparation (états,
/// occupation, abri des parties), le profil revérifié de nouveau JUSTE AVANT d'écrire, puis l'écriture. Un profil changé
/// à n'importe quelle étape : `Perimee`, et rien n'est écrit.
pub(crate) async fn relire_verifier_ecrire<P, T, FL, FP, FE>(
    lire: impl FnOnce() -> FL,
    profil_la: impl Fn() -> Resultat<()>,
    preparer: impl FnOnce(Value) -> FP,
    ecrire: impl FnOnce(P) -> FE,
) -> Resultat<T>
where
    FL: std::future::Future<Output = Resultat<Value>>,
    FP: std::future::Future<Output = Resultat<Etape<P, T>>>,
    FE: std::future::Future<Output = Resultat<T>>,
{
    let v = lire().await?;
    profil_la()?;
    match preparer(v).await? {
        Etape::Fini(t) => Ok(t),
        Etape::Ecrire(p) => {
            profil_la()?;
            ecrire(p).await
        }
    }
}

/// Ce que l'écran lit : `hors_ligne` (l'interface n'a pas eu de réponse à temps) → jamais le réseau, les réglages posés
/// seulement ; sinon `lire` (la réponse de l'ouverture), classée par [`reponse`].
pub(crate) async fn lecture_ecran<FL>(hors_ligne: bool, lire: impl FnOnce() -> FL) -> Resultat<Reponse>
where
    FL: std::future::Future<Output = Resultat<Value>>,
{
    if hors_ligne {
        return Ok(Reponse::Injoignable { motif: None, jeton_refuse: false });
    }
    reponse(lire().await)
}

/// Remet comme avant un réglage posé par Frogtend (permis à tous ; l'interface demande d'abord pour celui d'un autre
/// profil), même si Firehouse ne le sert plus ou ne répond pas. Chaque ligne n'est remise que si sa valeur est encore
/// celle de Frogtend et si aucun mod n'en a besoin. Rend les réglages relus (Firehouse muet : depuis le rangement), avec
/// le bilan.
#[tauri::command]
pub async fn reglages_conseilles_retirer(app: AppHandle, noyau: State<'_, Noyau>, id: i64, cle_reglage: String) -> Resultat<rc::Reglages> {
    if !rc::cle_reglage_sure(&cle_reglage) {
        return Err(Erreur::Refus("Ce réglage n'est plus appliqué : la liste a été relue.".into()));
    }
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    let (dossier, garde, travail, occupe) = preparer(&app, &noyau, id).await?;
    profil_toujours_la(&s)?;
    let quand = crate::noyau::maintenant();
    let b = tauri::async_runtime::spawn_blocking(move || rc::retirer(&garde, &crate::mods::Racines::du_systeme(&dossier), &cle_reglage, &quand))
        .await
        .map_err(|_| Erreur::Disque("Le retrait du réglage s'est arrêté brutalement.".into()))??;
    drop(occupe);
    drop(travail);
    noyau.journaliser(&rc::journal_retrait(id, &b));
    let r = reponse(super::triche_pour_les_options(&noyau, id, true).await.map(|(v, _)| v))?;
    let mut r = calculer(&noyau, j, r).await?;
    r.bilan = Some(b);
    Ok(r)
}

/// Met de côté le fichier ABÎMÉ des réglages posés d'un jeu (renommé, jamais effacé), pour repartir à neuf (permis à
/// tous ; l'interface demande d'abord : les lignes déjà écrites restent dans le jeu). Rend les réglages relus.
#[tauri::command]
pub async fn reglages_conseilles_mettre_de_cote(noyau: State<'_, Noyau>, id: i64) -> Resultat<rc::Reglages> {
    let j = noyau.jeu_visible(id).await?;
    let garde = rc::garde_en_lecture(&j).ok_or_else(|| Erreur::Refus("Pas pour ta copie : rien n'est changé.".into()))?;
    let s = noyau.session().await?;
    profil_toujours_la(&s)?;
    let quand = crate::noyau::maintenant();
    tauri::async_runtime::spawn_blocking(move || rc::mettre_abime_de_cote(&garde, &quand))
        .await
        .map_err(|_| Erreur::Disque("La mise de côté s'est arrêtée brutalement.".into()))??;
    noyau.journaliser(&format!("jeu {id} : fichier abîmé des réglages conseillés mis de côté"));
    let r = reponse(super::triche_pour_les_options(&noyau, id, true).await.map(|(v, _)| v))?;
    calculer(&noyau, j, r).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

    fn session(dossier: &std::path::Path, source: crate::source::Source) -> std::sync::Arc<Session> {
        Session::nouvelle(crate::profils::ProfilVisible { id: "seb".into(), nom: "Seb".into(), protege: false }, dossier.to_path_buf(), source, crate::ludotheque::Cache::en_memoire().unwrap())
    }

    /// La POSE relit toujours `/triche` (deux poses = deux questions : jamais la mémoire courte de l'écran) ; un profil
    /// changé pendant la question est refusé (`Perimee`), et revérifié juste avant d'écrire.
    #[tokio::test]
    async fn la_pose_relit_triche_et_refuse_un_profil_change() {
        let reel: Value = serde_json::from_str(include_str!("../../../fixtures/contrat176/recherche-skyrimse.json")).unwrap();
        let m = MockServer::start();
        let fiche = m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/4242/triche");
            t.status(200).json_body(reel.clone());
        });
        let d = std::path::Path::new("D:/temp-tests-frogtend");
        let s = session(d, crate::source::Source::Firehouse(crate::firehouse::Client::nouveau(&m.base_url(), "j").unwrap()));
        let c = super::super::OuChercher::Fiche(4242);
        let v = triche_relue(&s, &c).await.unwrap();
        assert_eq!(rc::reglages_servis(&v).len(), 2);
        triche_relue(&s, &c).await.unwrap();
        fiche.assert_hits(2);
        s.perimer();
        assert!(matches!(triche_relue(&s, &c).await, Err(Erreur::Perimee(_))));
        assert!(matches!(profil_toujours_la(&s), Err(Erreur::Perimee(_))));
    }

    /// Firehouse muet ou jeton refusé : la liste des posés (jamais une erreur) ; un profil changé reste une erreur.
    #[test]
    fn firehouse_muet_rend_la_liste_des_poses() {
        assert!(matches!(reponse(Err(Erreur::Reseau("x".into()))), Ok(Reponse::Injoignable { motif: None, jeton_refuse: false })));
        assert!(matches!(reponse(Err(Erreur::Serveur("x".into()))), Ok(Reponse::Injoignable { motif: None, jeton_refuse: false })));
        assert!(matches!(reponse(Err(Erreur::JetonRefuse("x".into()))), Ok(Reponse::Injoignable { motif: None, jeton_refuse: true })));
        // Un 404 : « pas connu de Firehouse pour ton profil » ; une erreur sur ce PC : son motif (jamais « ne répond pas »).
        assert!(matches!(reponse(Err(Erreur::Introuvable("x".into()))), Ok(Reponse::Injoignable { motif: Some(m), .. }) if m == MOTIF_INCONNU));
        assert!(matches!(reponse(Err(Erreur::Disque("Le disque est plein.".into()))), Ok(Reponse::Injoignable { motif: Some(m), .. }) if m == "Le disque est plein."));
        assert!(matches!(reponse(Err(Erreur::Perimee("x".into()))), Err(Erreur::Perimee(_))));
        assert!(matches!(reponse(Ok(Value::Null)), Ok(Reponse::Servie(_))));
    }

    /// La séquence de la pose : `/triche` RELU à chaque pose (compté), le profil revérifié APRÈS l'abri (un profil changé
    /// pendant la préparation : rien n'est écrit), une préparation qui finit sans écrire.
    #[tokio::test]
    async fn la_sequence_relit_verifie_le_profil_apres_l_abri_puis_ecrit() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        let lus = AtomicUsize::new(0);
        let ecrits = &AtomicUsize::new(0);
        let perime = AtomicBool::new(false);
        let lire = || async {
            lus.fetch_add(1, Ordering::SeqCst);
            Ok(serde_json::json!({"reglages_conseilles": []}))
        };
        let profil = || if perime.load(Ordering::SeqCst) { Err(Erreur::Perimee("x".into())) } else { Ok(()) };
        // Deux poses : deux lectures, deux écritures.
        for _ in 0..2 {
            let r: Resultat<u8> = relire_verifier_ecrire(lire, profil, |_v| async { Ok(Etape::Ecrire(7u8)) }, |p| async move {
                ecrits.fetch_add(1, Ordering::SeqCst);
                Ok(p)
            })
            .await;
            assert_eq!(r.unwrap(), 7);
        }
        assert_eq!((lus.load(Ordering::SeqCst), ecrits.load(Ordering::SeqCst)), (2, 2));
        // Le profil change PENDANT la préparation (l'abri) : refus, rien n'est écrit.
        let r: Resultat<u8> = relire_verifier_ecrire(
            lire,
            profil,
            |_v| async {
                perime.store(true, Ordering::SeqCst);
                Ok(Etape::Ecrire(1u8))
            },
            |p| async move {
                ecrits.fetch_add(1, Ordering::SeqCst);
                Ok(p)
            },
        )
        .await;
        assert!(matches!(r, Err(Erreur::Perimee(_))));
        assert_eq!(ecrits.load(Ordering::SeqCst), 2, "rien d'écrit pour un autre profil");
        // Profil déjà changé avant : la préparation (l'abri) n'est même pas faite.
        let prepare = AtomicUsize::new(0);
        let r: Resultat<u8> = relire_verifier_ecrire(lire, profil, |_v| async {
            prepare.fetch_add(1, Ordering::SeqCst);
            Ok(Etape::Fini(0u8))
        }, |p| async move { Ok(p) })
        .await;
        assert!(r.is_err() && prepare.load(Ordering::SeqCst) == 0);
        // Rien à écrire : « fini », sans écriture.
        perime.store(false, Ordering::SeqCst);
        let r: Resultat<u8> = relire_verifier_ecrire(lire, profil, |_v| async { Ok(Etape::Fini(3u8)) }, |_p: u8| async move {
            ecrits.fetch_add(1, Ordering::SeqCst);
            Ok(9u8)
        })
        .await;
        assert_eq!(r.unwrap(), 3);
        assert_eq!(ecrits.load(Ordering::SeqCst), 2);
    }

    /// `hors_ligne` : jamais le réseau (les réglages posés seulement) ; sinon une seule lecture.
    #[tokio::test]
    async fn hors_ligne_n_appelle_jamais_le_reseau() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let lus = AtomicUsize::new(0);
        let lire = || async {
            lus.fetch_add(1, Ordering::SeqCst);
            Ok(Value::Null)
        };
        assert!(matches!(lecture_ecran(true, lire).await, Ok(Reponse::Injoignable { motif: None, jeton_refuse: false })));
        assert_eq!(lus.load(Ordering::SeqCst), 0);
        assert!(matches!(lecture_ecran(false, lire).await, Ok(Reponse::Servie(_))));
        assert_eq!(lus.load(Ordering::SeqCst), 1);
    }
}
