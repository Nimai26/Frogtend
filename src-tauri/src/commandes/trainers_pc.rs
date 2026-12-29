//! M5a (04/12) : les TRAINERS FLiNG d'un jeu PC (contrat 1.63, lot 4a, § J et § J bis ; Firehouse 4.50.0), partie
//! visible : ce que l'écran montre (le trainer retenu par Firehouse, son verdict, ses touches), son installation dans le
//! dossier des outils réglé (un accord unique), le réglage « lancer le trainer avec le jeu », la préparation d'un
//! lancement (plan relu, vérifications sur le PC), l'abri des parties d'avant, puis — depuis `jeu_jouer` — son lancement
//! après la fenêtre du jeu, sa fermeture en fin de partie et les retours `lancement_ok` / `lancement_plante`.
//!
//! Règles : tout sous le profil OUVERT ; le journal ne dit que des identifiants et des nombres (jamais un chemin ni un
//! nom de fichier) ; rien n'est lancé ici directement (le lancement passe par `trainers::PcTrainer`) ; jamais de shell,
//! jamais de fermeture par un nom.

use super::*;
use crate::nexus_relais as nr;
use crate::trainers as tr;

/// Ce que l'écran montre du trainer d'un jeu.
#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct TrainerVu {
    /// `sans_jeu_nexus` (Frogtend ne sait pas encore quel jeu de Nexus Mods c'est), `aucun` (Firehouse ne sert aucun
    /// trainer pour ce jeu), `refuse` (`message`), `pret`.
    pub etat: &'static str,
    pub message: Option<String>,
    /// Le domaine Nexus du jeu (pour revérifier à l'installation).
    pub domaine: Option<String>,
    /// Le trainer retenu par Firehouse (règle de Seb : confirmé, sinon plage qui couvre, sinon le plus récent).
    pub outil: Option<super::mods_pc::OutilVu>,
    /// Le verdict (`confirme`, `plage_couvre`, `non_confirme`, `trop_ancien`) et sa phrase simple.
    pub verdict: Option<String>,
    pub verdict_mots: Option<String>,
    /// La plage de versions du jeu qu'il couvre (« v2.0-v2.5 »).
    pub plage: Option<String>,
    pub options: Option<u64>,
    pub admin: bool,
    /// L'exception « hors ligne seulement » posée par un admin (un anti-triche connu).
    pub hors_ligne: bool,
    pub anti_triche: Vec<String>,
    pub touches: Vec<nr::ToucheTrainer>,
    /// Les avertissements du plan (lancement, version…) et les gestes à faire à la main.
    pub avertissements: Vec<nr::AvertissementFh>,
    pub gestes: Vec<String>,
    /// La page du trainer chez FLiNG (déposé par un admin), pour la dire.
    pub page: Option<String>,
    /// Ce que le PC refuse (bits du jeu, .NET Framework absent) : rien ne s'installe ni ne se lance.
    pub probleme_pc: Option<String>,
    /// Le réglage « lancer le trainer avec le jeu » de ce jeu (ce profil).
    pub avec_le_jeu: bool,
    /// Au canapé, un trainer administrateur est refusé (dit AVANT).
    pub refuse_au_canape: bool,
    /// ✅ Seb 05/12 : « aucune sauvegarde à mettre à l'abri » — la réponse « lancer quand même » retenue pour ce jeu.
    pub sans_sauvegarde: bool,
}

/// L'écran d'un trainer retenu : la liste de Firehouse, son plan lu (ou son refus), l'outil du registre, l'état sur le PC.
#[allow(clippy::too_many_arguments)]
pub fn construire_vu(
    domaine: &str,
    liste: &nr::ReponseTrainers,
    plan: Result<tr::PlanLu, String>,
    outil: Option<&nr::OutilNexus>,
    garde_pc: Option<&std::path::Path>,
    probleme_pc: Option<String>,
    avec_le_jeu: bool,
) -> TrainerVu {
    let base = TrainerVu { domaine: Some(domaine.to_string()), avec_le_jeu, ..Default::default() };
    let Some(cle) = liste.choix_lu() else {
        return TrainerVu { etat: "aucun", ..base };
    };
    let plan = match plan {
        Ok(p) => p,
        Err(m) => return TrainerVu { etat: "refuse", message: Some(m), ..base },
    };
    let Some((o, t)) = outil.filter(|o| o.cle == cle).and_then(|o| o.trainer_sain().map(|t| (o, t))) else {
        return TrainerVu { etat: "refuse", message: Some("Firehouse décrit ce trainer d'une façon que Frogtend ne sait pas vérifier : rien n'est installé ni lancé.".into()), ..base };
    };
    if t.jeu != domaine {
        return TrainerVu { etat: "refuse", message: Some(tr::AUTRE_JEU.into()), ..base };
    }
    let verdict = liste.lus().into_iter().find(|x| x.cle == cle).map(|x| x.verdict).unwrap_or_else(|| plan.verdict.clone());
    let page = o.source.url_affichee.clone().filter(|u| u.starts_with("https://") && u.len() <= 300 && !u.chars().any(char::is_control));
    TrainerVu {
        etat: "pret",
        outil: Some(super::mods_pc::OutilVu::de(o, garde_pc)),
        verdict_mots: Some(tr::verdict_en_mots(&verdict).to_string()),
        verdict: Some(verdict),
        plage: Some(t.plage.texte.trim().chars().take(60).collect()).filter(|p: &String| !p.is_empty()),
        options: t.options,
        admin: plan.admin || t.admin,
        hors_ligne: plan.hors_ligne,
        anti_triche: plan.anti_triche.clone(),
        touches: tr::touches(&plan, Some(t)),
        avertissements: plan.avertissements.clone(),
        gestes: plan.gestes.clone(),
        page,
        probleme_pc,
        refuse_au_canape: plan.admin || t.admin,
        ..base
    }
}

/// Le domaine Nexus retenu pour ce jeu et ce profil (choisi dans « Tous les mods ») ; aucun : `None`. Contrat 1.79 :
/// pour une collection, le jeu de la collection AFFICHÉ (choisi par la personne ; aucun tant qu'il ne l'est pas).
fn domaine_retenu(s: &crate::noyau::Session, id: i64) -> Option<String> {
    super::mods_pc::domaine_suivi(s, id)
}

/// Contrat 1.79 : le trainer LANCÉ avec le jeu (son domaine) et le réglage « lancer avec le jeu » qui vaut pour lui.
/// Le domaine rangé avec le réglage n'est suivi que pour une COLLECTION qui le contient encore (le jeu choisi au moment
/// du réglage) ; sinon (jeu simple, domaine changé depuis : skyrim → skyrimspecialedition), celui que suit le jeu, et
/// le réglage ne vaut que s'il a été rangé pour lui ou sans domaine (avant 1.79 : toujours valable). Sans domaine suivi :
/// le réglage tel quel (comme avant 1.79).
pub(crate) fn lancement_du_trainer(dossier_profil: &std::path::Path, id: i64, collection: &crate::nexus_relais::JeuxNexusControles, suivi: Option<String>) -> (Option<String>, bool) {
    let range = tr::domaine_avec_le_jeu(dossier_profil, id).filter(|d| collection.multiple() && collection.contient(d));
    match range.or(suivi) {
        Some(d) => {
            let avec = tr::avec_le_jeu_pour(dossier_profil, id, &d);
            (Some(d), avec)
        }
        None => (None, tr::avec_le_jeu(dossier_profil, id)),
    }
}

/// [`lancement_du_trainer`] pour le profil ouvert.
fn lancement(s: &crate::noyau::Session, id: i64) -> (Option<String>, bool) {
    let c = super::mods_pc::collection_du_jeu(s, id);
    lancement_du_trainer(&s.dossier, id, &c, domaine_retenu(s, id))
}

/// Le domaine du trainer lancé avec le jeu ([`lancement_du_trainer`]).
fn domaine_du_lancement(s: &crate::noyau::Session, id: i64) -> Option<String> {
    lancement(s, id).0
}

/// Tout ce que l'écran et le lancement relisent chez Firehouse : la liste, le plan du trainer retenu, le registre.
struct Lu {
    version: Option<String>,
    liste: nr::ReponseTrainers,
    plan: Result<tr::PlanLu, String>,
    outil: Option<nr::OutilNexus>,
    programme_jeu: Option<std::path::PathBuf>,
}

async fn lire_tout(s: &std::sync::Arc<crate::noyau::Session>, j: &crate::jeux_pc::JeuPc, domaine: &str) -> Resultat<Lu> {
    let relais = nr::Relais::nouveau(client_relais(s)?);
    let racines = super::mods_pc::racines_du_jeu(j);
    // C2 : les trainers lisent le savoir SANS boutique, comme avant 1.66 (leur outil ne dépend pas de la boutique).
    let (savoir, vu) = super::mods_pc::lire_savoir(&relais, domaine, racines.clone(), None).await?;
    super::mods_pc::retenir_version(&s.dossier, j.id, domaine, vu.version_exe.clone());
    let version = vu.version_exe.clone();
    let programme_jeu = match racines {
        Some(r) => tauri::async_runtime::spawn_blocking(move || crate::mods::programme_du_jeu(&savoir, &r)).await.ok().flatten(),
        None => None,
    };
    let v = nr::VersionJeu { boutique: None, affichee: None, exe: version.clone() };
    let liste = relais.trainers(domaine, &v).await?;
    let (mut plan, mut outil) = (Err(String::new()), None);
    if let Some(cle) = liste.choix_lu() {
        plan = match relais.plan_trainer(domaine, &cle, &v).await {
            Ok(p) => tr::lire_plan(&p, &cle).map_err(|e| e.to_string()),
            Err(e @ Erreur::JetonRefuse(_)) => return Err(e),
            Err(e) => Err(e.to_string()),
        };
        outil = super::mods_pc::registre_outils(s, &relais).await?.outil(&cle).cloned();
    }
    Ok(Lu { version, liste, plan, outil, programme_jeu })
}

/// Les vérifications sur le PC (bits, .NET, signature du trainer déjà posé), hors du fil des commandes.
async fn probleme_sur_le_pc(app: &AppHandle, lu: &Lu, programme_trainer: Option<std::path::PathBuf>) -> Option<String> {
    let t = lu.outil.as_ref().and_then(|o| o.trainer_sain()).cloned()?;
    let exe = lu.programme_jeu.clone();
    let pc = pc_windows(app);
    tauri::async_runtime::spawn_blocking(move || tr::verifier_sur_le_pc(&t, exe.as_deref(), programme_trainer.as_deref(), &pc).err().map(|e| e.to_string()))
        .await
        .ok()
        .flatten()
}

/// Le vrai PC, rattaché à la fenêtre principale de Frogtend (l'invite de Windows passe devant elle).
fn pc_windows(app: &AppHandle) -> crate::trainers_windows::PcWindows {
    crate::trainers_windows::PcWindows { parent: app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map_or(0, |h| h.0 as isize) }
}

/// 🎯 Le trainer d'un jeu PC pour le profil ouvert (Firehouse relu à chaque fois).
#[tauri::command]
pub async fn trainer_etat(app: AppHandle, noyau: State<'_, Noyau>, id: i64) -> Resultat<TrainerVu> {
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    let avec = tr::avec_le_jeu(&s.dossier, id);
    let Some(domaine) = domaine_retenu(&s, id) else {
        return Ok(TrainerVu {
            etat: "sans_jeu_nexus",
            message: Some("Frogtend ne sait pas encore à quel jeu de Nexus Mods correspond celui-ci : choisis-le dans « 🎯 Triches et mods ▸ 📚 Trouver des mods ».".into()),
            avec_le_jeu: avec,
            ..Default::default()
        });
    };
    // Contrat 1.79 : le réglage vaut pour le jeu de Nexus rangé avec lui (une collection : pas pour ses autres jeux).
    let avec = tr::avec_le_jeu_pour(&s.dossier, id, &domaine);
    let lu = lire_tout(&s, &j, &domaine).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let op = outils_pc(&app).ok();
    // Le programme du trainer déjà posé (pour sa signature), strictement dans son dossier.
    let posee = match (&op, &lu.plan, lu.liste.choix_lu()) {
        (Some(op), Ok(p), Some(cle)) => op.dossier_de(&cle).ok().and_then(|d| tr::programme_dans(&d, &p.chemin).ok()),
        _ => None,
    };
    let probleme = if lu.plan.is_ok() { probleme_sur_le_pc(&app, &lu, posee).await } else { None };
    let mut vu = construire_vu(&domaine, &lu.liste, lu.plan, lu.outil.as_ref(), op.as_ref().map(|o| o.garde.as_path()), probleme, avec);
    vu.sans_sauvegarde = tr::sans_sauvegarde_retenu(&s.dossier, id);
    noyau.journaliser(&format!("trainer du jeu {id} ({domaine}) : {}{}", vu.etat, vu.outil.as_ref().map(|o| format!(", {} {}", o.cle, o.etat)).unwrap_or_default()));
    Ok(vu)
}

/// 🎯 Le réglage « lancer le trainer avec le jeu » de ce jeu pour le profil ouvert (lu sur le PC, sans Firehouse).
#[tauri::command]
pub async fn trainer_avec_le_jeu(noyau: State<'_, Noyau>, id: i64) -> Resultat<bool> {
    let s = noyau.session().await?;
    // Relecture 1.79 : le réglage qui vaut pour le trainer qui serait LANCÉ (jamais un domaine périmé).
    Ok(lancement(&s, id).1)
}

/// 🎯 Un trainer de ce jeu est-il installé sur ce PC (lu sur le PC, sans Firehouse) ? Pour montrer « 🎯 Jouer avec le
/// trainer » sur la fiche du jeu.
#[tauri::command]
pub async fn trainer_installe(app: AppHandle, noyau: State<'_, Noyau>, id: i64) -> Resultat<bool> {
    let s = noyau.session().await?;
    // Relecture 1.79 : le trainer qui serait lancé (« 🎯 Jouer avec le trainer » le montre, il le lance).
    let Some(domaine) = domaine_du_lancement(&s, id) else { return Ok(false) };
    let op = outils_pc(&app)?;
    Ok(tauri::async_runtime::spawn_blocking(move || trainer_pose_pour(&op.garde, &domaine)).await.unwrap_or(false))
}

/// Un trainer posé (installé) pour ce jeu de Nexus, d'après les manifestes des outils du PC.
pub fn trainer_pose_pour(garde_pc: &std::path::Path, domaine: &str) -> bool {
    crate::mods::installes_dans(garde_pc)
        .iter()
        .any(|m| m.etat == "installe" && m.domaine.as_deref() == Some(domaine) && m.outil.as_ref().is_some_and(|o| crate::mods_outils::cle_trainer_sure(&o.cle)))
}

/// 🎯 « Lancer le trainer avec le jeu » (oui/non), pour ce jeu et ce profil (bureau ET canapé).
#[tauri::command]
pub async fn trainer_reglage(noyau: State<'_, Noyau>, id: i64, oui: bool) -> Resultat<()> {
    let s = noyau.session().await?;
    // Contrat 1.79 : le jeu de Nexus affiché est rangé avec le réglage (une collection : le trainer de CE jeu).
    tr::regler_avec_le_jeu_pour(&s.dossier, id, oui, domaine_retenu(&s, id).as_deref())?;
    noyau.journaliser(&format!("trainer du jeu {id} : lancé avec le jeu {}", if oui { "oui" } else { "non" }));
    Ok(())
}

/// 🎯 Installe (ou met à jour) le trainer retenu, APRÈS l'accord unique de la personne (taille, antivirus,
/// administrateur, version, hors ligne seulement) : plan relu (prêt), outil du registre à la révision acceptée
/// (`revision`), vérifié sur le PC (bits du jeu, .NET), puis son archive téléchargée et vérifiée et posée dans le dossier
/// des outils réglé (portée pc). Le retour de pose (`outil_pose_ok` / `outil_pose_echec`) est noté.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn trainer_installer(app: AppHandle, noyau: State<'_, Noyau>, id: i64, cle: String, revision: String, suivi: u32, profil: Option<String>) -> Resultat<()> {
    if !crate::mods_outils::cle_trainer_sure(&cle) {
        return Err(Erreur::Refus("Ce trainer n'a pas un nom valable.".into()));
    }
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let domaine = domaine_retenu(&s, id).ok_or_else(|| Erreur::Refus("Frogtend ne sait pas encore à quel jeu de Nexus Mods correspond celui-ci.".into()))?;
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    let lu = lire_tout(&s, &j, &domaine).await?;
    if lu.liste.choix_lu().as_deref() != Some(cle.as_str()) {
        return Err(Erreur::Conflit("Firehouse propose maintenant un autre trainer pour ce jeu : relis la page avant de dire oui.".into()));
    }
    lu.plan.as_ref().map_err(|m| Erreur::Refus(m.clone()))?;
    let o = lu.outil.clone().filter(|o| o.trainer_sain().is_some()).ok_or_else(|| Erreur::Refus("Firehouse décrit ce trainer d'une façon que Frogtend ne sait pas vérifier : rien n'est installé.".into()))?;
    if o.trainer.as_ref().is_some_and(|t| t.jeu != domaine) {
        return Err(Erreur::Refus(tr::AUTRE_JEU.into()));
    }
    if o.revision != revision {
        return Err(Erreur::Conflit(format!("« {} » a changé chez Firehouse depuis ton accord : relis ce qui sera installé et redis oui.", o.nom.trim())));
    }
    if let Some(p) = probleme_sur_le_pc(&app, &lu, None).await {
        return Err(Erreur::Refus(p));
    }
    let op = outils_pc(&app)?;
    op.dossier_sur()?;
    // Un trainer ouvert (lancé depuis son dossier) ne se remplace pas.
    let dossier = op.dossier_de(&cle)?;
    if !crate::lancement::processus_du_dossier(&dossier).is_empty() {
        return Err(Erreur::Refus("Le trainer est ouvert : ferme-le d'abord. Rien n'est installé.".into()));
    }
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let arret = std::sync::atomic::AtomicBool::new(false);
    let progres = suivi_mod(&app, suivi);
    let a = match relais.telecharger_outil(&s.source, &o, &op.garde.join("telechargements"), &arret, &progres).await {
        Ok(a) => a,
        Err(e) => {
            if matches!(&e, Erreur::Conflit(m) if m == nr::OUTIL_CHANGE) {
                super::mods_pc::oublier_registre(&s.dossier);
            }
            return Err(e);
        }
    };
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into()));
    }
    let fourni = crate::mods::OutilFourni { outil: o.clone(), archive: Some(a.chemin.clone()) };
    let (op2, d2, p2) = (op.clone(), domaine.clone(), progres.clone());
    let (r, suivi_pose) = tauri::async_runtime::spawn_blocking(move || {
        let mut suivi = crate::mods::SuiviPose::default();
        // L'accord porte sur CETTE révision : une autre déjà posée est mise à jour.
        let r = crate::mods::installer_outil_pc_seul(&op2, &fourni, true, &d2, &crate::noyau::maintenant(), &mut suivi, &p2);
        (r, suivi)
    })
    .await
    .map_err(|_| Erreur::Disque("L'installation du trainer s'est arrêtée brutalement.".into()))?;
    let _ = a.retirer_apres_pose(r.is_ok());
    // Le retour de pose : des codes, jamais un chemin.
    let le = crate::mods_outils::iso_utc(nr::maintenant_unix());
    let base = nr::Retour { jeu: domaine.clone(), mod_id: None, file_id: None, outil: Some(cle.clone()), revision_plan: None, revision_savoir: None, version_exe: lu.version.clone(), evenement: String::new(), code: None, le };
    match &r {
        Ok(Some(_)) => {
            let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { evenement: "outil_pose_ok".into(), ..base });
        }
        Ok(None) => {}
        Err(e) => {
            let code = suivi_pose.code.unwrap_or_else(|| crate::retours_pose::code_de(e)).to_string();
            let _ = crate::retours_pose::ajouter(&s.dossier, nr::Retour { evenement: "outil_pose_echec".into(), code: Some(code), ..base });
        }
    }
    super::mods_pc::envoyer_retours_en_fond(&app, &s);
    match &r {
        Ok(_) => noyau.journaliser(&format!("trainer {cle} du jeu {id} ({domaine}) installé pour le PC")),
        Err(e) => noyau.journaliser(&format!("trainer {cle} du jeu {id} ({domaine}) pas installé (code {})", suivi_pose.code.unwrap_or_else(|| crate::retours_pose::code_de(e)))),
    }
    r.map(|_| ())
}

/// 🛟 L'abri des parties AVANT une partie avec le trainer : `true` (fait, rien de neuf, ou déjà réglé), `false` (AUCUNE
/// sauvegarde trouvée : l'interface demande « Lancer quand même avec le trainer ? » puis, sur oui, « continuer sans
/// abri » pour `avant_trainer`) ; un échec : `abri_impossible` (la fenêtre maison habituelle).
#[tauri::command]
pub async fn trainer_abri_avant(noyau: State<'_, Noyau>, id: i64) -> Resultat<bool> {
    abri_avant_trainer(&noyau, id, false, false, crate::nuage_steam::dossiers_windows).await
}

/// Ce que l'interface doit dire AVANT un lancement avec le trainer (les questions maison).
#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct PreparationVue {
    pub cle: String,
    pub nom: String,
    pub admin: bool,
    pub hors_ligne: bool,
    pub anti_triche: Vec<String>,
    pub touches: Vec<nr::ToucheTrainer>,
    /// Les avertissements de LANCEMENT du plan (anti-triche, administrateur, version).
    pub avertissements: Vec<nr::AvertissementFh>,
}

/// 🎯 Prépare un lancement avec le trainer : plan relu (prêt ; un anti-triche sans exception : refusé), trainer posé à
/// la révision du registre, programme strictement dans son dossier, vérifié sur le PC (bits, .NET, signature) ; au
/// canapé, un trainer administrateur est refusé AVANT. Retenu un quart d'heure pour `jeu_jouer`.
#[tauri::command]
pub async fn trainer_preparer(app: AppHandle, noyau: State<'_, Noyau>, id: i64) -> Resultat<PreparationVue> {
    let j = noyau.jeu_visible(id).await?;
    if j.installation.as_ref().is_none_or(|i| i.fichier_du_jeu.is_some()) {
        return Err(Erreur::Refus("Un trainer se lance seulement avec un jeu PC installé sur ce PC.".into()));
    }
    let s = noyau.session().await?;
    let domaine = domaine_du_lancement(&s, id).ok_or_else(|| Erreur::Refus("Frogtend ne sait pas encore à quel jeu de Nexus Mods correspond celui-ci.".into()))?;
    let lu = lire_tout(&s, &j, &domaine).await?;
    let cle = lu.liste.choix_lu().ok_or_else(|| Erreur::Refus("Firehouse ne propose aucun trainer pour ce jeu.".into()))?;
    let plan = lu.plan.clone().map_err(Erreur::Refus)?;
    let o = lu.outil.clone().filter(|o| o.trainer_sain().is_some()).ok_or_else(|| Erreur::Refus("Firehouse décrit ce trainer d'une façon que Frogtend ne sait pas vérifier : rien n'est lancé.".into()))?;
    if o.trainer.as_ref().is_some_and(|t| t.jeu != domaine) {
        return Err(Erreur::Refus(tr::AUTRE_JEU.into()));
    }
    if (plan.admin || o.trainer.as_ref().is_some_and(|t| t.admin)) && taodbox_actif(&app) {
        return Err(Erreur::Refus(tr::REFUS_CANAPE.into()));
    }
    let op = outils_pc(&app)?;
    let Some(pose) = crate::mods::outil_pose(&op.garde, &cle).filter(|m| m.etat == "installe") else {
        return Err(Erreur::Refus("Le trainer n'est pas encore installé : installe-le d'abord depuis « 🎯 Triches et mods ▸ 🎯 Triches » du jeu.".into()));
    };
    // Le trainer posé doit être celui que Firehouse sert aujourd'hui (le plan le décrit) : sinon, le mettre à jour.
    if pose.outil.as_ref().map(|x| x.revision.as_str()) != Some(o.revision.as_str()) {
        return Err(Erreur::Refus(tr::A_METTRE_A_JOUR.into()));
    }
    let dossier = op.dossier_de(&cle)?;
    let programme = {
        let (d, c) = (dossier.clone(), plan.chemin.clone());
        tauri::async_runtime::spawn_blocking(move || tr::programme_dans(&d, &c)).await.map_err(|_| Erreur::Disque("La vérification du trainer s'est arrêtée brutalement.".into()))??
    };
    if let Some(p) = probleme_sur_le_pc(&app, &lu, Some(programme.clone())).await {
        return Err(Erreur::Refus(p));
    }
    let t = o.trainer.clone().unwrap_or_default();
    let vue = PreparationVue {
        cle: cle.clone(),
        nom: o.nom.trim().chars().take(120).collect(),
        admin: plan.admin || t.admin,
        hors_ligne: plan.hors_ligne,
        anti_triche: plan.anti_triche.clone(),
        touches: tr::touches(&plan, Some(&t)),
        avertissements: plan.avertissements.iter().filter(|a| a.quand == "lancement").cloned().collect(),
    };
    let mut plan = plan;
    plan.admin = vue.admin;
    plan.touches = vue.touches.clone();
    tr::retenir(&s.dossier, id, tr::Prepare { plan, programme, dossier, domaine: domaine.clone(), version_exe: lu.version.clone(), signe: t.signe });
    noyau.journaliser(&format!("trainer {cle} du jeu {id} ({domaine}) : lancement préparé (admin {}, hors ligne {})", vue.admin, vue.hors_ligne));
    Ok(vue)
}

/// Le trainer d'une partie qui commence : son lancement préparé, et la session qui l'a préparé (pour ses retours).
pub(crate) struct TrainerDeLaPartie {
    pub prepare: tr::Prepare,
    pub session: std::sync::Arc<crate::noyau::Session>,
}

/// Dans `jeu_jouer`, APRÈS les refus qui ne coûtent rien (pack en cours, jeu déjà occupé) et AVANT de lancer le jeu : le
/// lancement préparé (un quart d'heure au plus ; LU, pas pris : un lancement qui échoue avant le jeu ne le perd pas),
/// revérifié — au canapé un trainer administrateur refusé ; un administrateur sans le oui de la personne : refusé ; son
/// programme toujours dans son dossier, sa signature revérifiée s'il est annoncé signé ; les parties à l'abri (le jeu
/// est déjà tenu par ce lancement ; aucune sauvegarde sans réponse retenue : refusé, la personne doit répondre).
pub(crate) async fn avant_la_partie(app: &AppHandle, noyau: &Noyau, id: i64, admin_accepte: bool) -> Resultat<TrainerDeLaPartie> {
    let s = noyau.session().await?;
    let p = tr::lire(&s.dossier, id).ok_or_else(|| Erreur::Refus("Le lancement avec le trainer n'est plus préparé : relance « 🎯 Jouer avec le trainer ».".into()))?;
    if p.plan.admin && taodbox_actif(app) {
        return Err(Erreur::Refus(tr::REFUS_CANAPE.into()));
    }
    if p.plan.admin && !admin_accepte {
        return Err(Erreur::Refus("Ce trainer demande les droits administrateur : réponds d'abord à la question de Frogtend.".into()));
    }
    let (d, c, signe, pc) = (p.dossier.clone(), p.plan.chemin.clone(), p.signe, pc_windows(app));
    tauri::async_runtime::spawn_blocking(move || -> Resultat<()> {
        let programme = tr::programme_dans(&d, &c)?;
        if signe && !tr::PcTrainer::signature_valide(&pc, &programme) {
            return Err(Erreur::Refus("La signature de ce trainer n'est pas valable : Frogtend ne le lance pas.".into()));
        }
        Ok(())
    })
    .await
    .map_err(|_| Erreur::Disque("La vérification du trainer s'est arrêtée brutalement.".into()))??;
    if !abri_avant_trainer(noyau, id, true, true, crate::nuage_steam::dossiers_windows).await? {
        return Err(Erreur::Refus(format!("{} Relance « 🎯 Jouer avec le trainer » pour répondre.", tr::QUESTION_SANS_SAUVEGARDE)));
    }
    noyau.journaliser(&format!("trainer {} du jeu {id} : parties à l'abri, lancement avec le jeu", p.plan.cle));
    Ok(TrainerDeLaPartie { prepare: p, session: s })
}

/// L'événement « trainer » de l'interface : `etat` (`lance`, `refuse`, `impossible`, `fenetre`, `reste_ouvert`) et le
/// message à dire (jamais un chemin).
fn dire(app: &AppHandle, id: i64, etat: &str, message: Option<&str>) {
    let _ = app.emit("trainer", serde_json::json!({ "jeu": id, "etat": etat, "message": message }));
}

/// Le jeu est parti avec le trainer : son lancement préparé est consommé (le suivant se prépare de nouveau).
pub(crate) fn parti(t: &TrainerDeLaPartie, id: i64) {
    tr::consommer(&t.session.dossier, id);
}

/// Le message d'un lancement impossible : celui du lancement normal (sans chemin), sinon une phrase générale.
fn message_impossible(c: &str) -> String {
    if c.starts_with("code ") || c.trim().is_empty() || c.chars().count() > 300 {
        "Windows n'a pas pu lancer le trainer : le jeu continue sans lui.".into()
    } else {
        format!("{} Le jeu continue sans lui.", c.trim())
    }
}

/// Dans `jeu_jouer`, la partie lancée (numéro `numero`, processus `pid`) : le trainer est lancé EN FOND après la fenêtre
/// visible du jeu puis son délai, la partie revérifiée (jamais une partie déjà finie), le premier plan rendu au jeu (sauf
/// menu en jeu ouvert ou jeu figé), puis surveillé jusqu'à la fin de la partie. Le jeu, lui, n'est jamais élevé.
pub(crate) fn lancer_en_fond(app: &AppHandle, numero: u64, pid: u32, id: i64, t: &TrainerDeLaPartie) {
    let p = &t.prepare;
    let l = tr::ALancer {
        numero,
        jeu: id,
        programme: p.programme.clone(),
        dossier: p.dossier.clone(),
        arguments: p.plan.arguments.clone(),
        delai_s: p.plan.delai_s,
        admin: p.plan.admin,
        cle: p.plan.cle.clone(),
        domaine: p.domaine.clone(),
        version_exe: p.version_exe.clone(),
        touches: p.plan.touches.clone(),
    };
    let (app, pc) = (app.clone(), pc_windows(app));
    std::thread::spawn(move || {
        let menu = app.state::<crate::menu_jeu::MenuJeu>();
        let en_cours = || menu.en_cours(numero) && !tr::partie_finie(numero);
        let visible = || crate::plein_ecran::fenetre_visible(&crate::lancement::processus_de_la_partie(pid));
        let premier = || {
            std::thread::sleep(std::time::Duration::from_millis(500));
            // Jamais par-dessus le menu en jeu ouvert, ni un jeu figé (la personne y revient elle-même).
            if menu.ouvert.load(std::sync::atomic::Ordering::SeqCst) || crate::figer::est_fige() {
                return;
            }
            if !crate::menu_jeu::reprendre(&crate::lancement::processus_de_la_partie(pid)) {
                app.state::<Noyau>().journaliser(&format!("trainer du jeu {id} : le premier plan n'a pas pu être rendu au jeu"));
            }
        };
        let vue = tr::VuePartie { en_cours: &en_cours, fenetre_visible: &visible, premier_plan: &premier };
        let issue = tr::lancer_quand_pret(&l, &vue, &pc, &tr::HorlogeReelle(std::time::Instant::now()));
        let noyau = app.state::<Noyau>();
        match &issue {
            tr::Issue::Lance => {
                noyau.journaliser(&format!("trainer {} du jeu {id} lancé ({})", l.cle, if l.admin { "élevé" } else { "normal" }));
                dire(&app, id, "lance", None);
                // La surveillance : l'instant où il se ferme de lui-même (pour le retour de la partie).
                while tr::surveiller(numero) {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
            }
            tr::Issue::LancePuisFerme { reste_ouvert } => {
                noyau.journaliser(&format!("trainer {} du jeu {id} lancé puis fermé (la partie venait de finir){}", l.cle, if *reste_ouvert { ", resté ouvert" } else { "" }));
                if *reste_ouvert {
                    dire(&app, id, "reste_ouvert", Some(tr::RESTE_OUVERT));
                }
            }
            tr::Issue::Refuse => {
                noyau.journaliser(&format!("trainer {} du jeu {id} : autorisation refusée (1223), le jeu continue sans", l.cle));
                dire(&app, id, "refuse", Some(tr::AUTORISATION_REFUSEE));
            }
            tr::Issue::Impossible(c) => {
                noyau.journaliser(&format!("trainer {} du jeu {id} : pas lancé", l.cle));
                dire(&app, id, "impossible", Some(&message_impossible(c)));
            }
            tr::Issue::FenetreJamaisVue => {
                noyau.journaliser(&format!("trainer {} du jeu {id} : fenêtre du jeu pas vue en 180 s, pas lancé", l.cle));
                dire(&app, id, "fenetre", Some(tr::FENETRE_JAMAIS_VUE));
            }
            tr::Issue::PartieFinie => noyau.journaliser(&format!("trainer {} du jeu {id} : partie finie avant le lancement, pas lancé", l.cle)),
        }
    });
}

/// À la fin de la partie `numero` (normale ou plantage) : la partie notée finie, le trainer fermé (5 s), resté ouvert →
/// dit ; le retour `lancement_ok` / `lancement_plante` noté d'après la vie du TRAINER (jamais s'il n'a pas été lancé).
pub(crate) async fn apres_la_partie(app: &AppHandle, numero: u64, id: i64, session: &std::sync::Arc<crate::noyau::Session>) {
    let fin = tauri::async_runtime::spawn_blocking(move || tr::fermer(numero, tr::ATTENTE_FERMETURE)).await.unwrap_or(tr::FinTrainer::PasLance);
    let noyau = app.state::<Noyau>();
    let tr::FinTrainer::Fin { lancement: l, a_tourne, vivait_a_la_fin, reste_ouvert } = &fin else { return };
    if *reste_ouvert {
        noyau.journaliser(&format!("trainer {} du jeu {id} resté ouvert après la partie", l.cle));
        dire(app, id, "reste_ouvert", Some(tr::RESTE_OUVERT));
    } else {
        noyau.journaliser(&format!("trainer {} du jeu {id} fermé avec la partie ({} s, {})", l.cle, a_tourne.as_secs(), if *vivait_a_la_fin { "ouvert jusqu'à la fin" } else { "fermé avant" }));
    }
    if let Some(r) = tr::retour_de_partie(&fin, crate::mods_outils::iso_utc(nr::maintenant_unix())) {
        noyau.journaliser(&format!("trainer {} du jeu {id} : retour {}", l.cle, r.evenement));
        let _ = crate::retours_pose::ajouter(&session.dossier, r);
        super::mods_pc::envoyer_retours_en_fond(app, session);
    }
}

/// 🛟 ✅ Seb 05/12 : retient (ou oublie) pour ce jeu la réponse « lancer quand même » quand aucune sauvegarde n'est à
/// mettre à l'abri (bureau et canapé ; jamais pour un abri impossible).
#[tauri::command]
pub async fn trainer_sans_sauvegarde(noyau: State<'_, Noyau>, id: i64, oui: bool) -> Resultat<()> {
    let s = noyau.session().await?;
    tr::regler_sans_sauvegarde(&s.dossier, id, oui)?;
    noyau.journaliser(&format!("trainer du jeu {id} : sans sauvegarde à l'abri, réponse retenue {}", if oui { "oui" } else { "non" }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus_relais::exemples_trainers as ex;

    fn liste(f: &str) -> nr::ReponseTrainers {
        serde_json::from_str(f).unwrap()
    }

    fn plan(f: &str, cle: &str) -> Result<tr::PlanLu, String> {
        tr::lire_plan(&serde_json::from_str(f).unwrap(), cle).map_err(|e| e.to_string())
    }

    #[test]
    fn un_lancement_impossible_se_dit_sans_code_brut_ni_chemin() {
        assert_eq!(message_impossible("code 0x80070005"), "Windows n'a pas pu lancer le trainer : le jeu continue sans lui.");
        let e = crate::trainers_windows::erreur_de_lancement(Some(740)).to_string();
        assert!(message_impossible(&e).contains("demande en fait les droits administrateur") && message_impossible(&e).ends_with("Le jeu continue sans lui."));
    }

    #[test]
    fn cyberpunk_reel_se_montre_pret_avec_son_verdict() {
        let r = ex::registre();
        let vu = construire_vu("cyberpunk2077", &liste(ex::TRAINERS_CYBERPUNK), plan(ex::PLAN_CYBERPUNK_PRET, "trainer_1"), r.outil("trainer_1"), None, None, true);
        assert_eq!(vu.etat, "pret");
        let o = vu.outil.as_ref().unwrap();
        assert_eq!((o.cle.as_str(), o.etat.as_str(), o.taille), ("trainer_1", "a_poser", 1_008_608));
        assert_eq!((vu.verdict.as_deref(), vu.plage.as_deref(), vu.options), (Some("plage_couvre"), Some("v2.0-v2.5"), Some(46)));
        assert!(vu.verdict_mots.unwrap().contains("couvre ta version"));
        assert!(vu.admin && vu.refuse_au_canape && !vu.hors_ligne && vu.avec_le_jeu);
        assert_eq!(vu.page.as_deref(), Some("https://flingtrainer.com/trainer/cyberpunk-2077-trainer-16095388215/"));
        assert!(o.avertissements.iter().any(|a| a.sorte == "antivirus" && a.quand == "installation"));
        assert!(vu.touches.is_empty(), "exemple réel : aucune touche servie");
    }

    #[test]
    fn elden_ring_refuse_puis_hors_ligne_seulement() {
        let r = ex::registre();
        let vu = construire_vu("eldenring", &liste(ex::TRAINERS_ELDEN), plan(ex::PLAN_ELDEN_REFUSE, "trainer_2"), r.outil("trainer_2"), None, None, false);
        assert_eq!(vu.etat, "refuse");
        assert!(vu.message.unwrap().contains("Easy Anti-Cheat"));
        let vu = construire_vu("eldenring", &liste(ex::TRAINERS_ELDEN), plan(ex::PLAN_ELDEN_EXCEPTION, "trainer_2"), r.outil("trainer_2"), None, None, false);
        assert_eq!(vu.etat, "pret");
        assert!(vu.hors_ligne);
        assert_eq!(vu.anti_triche, ["Easy Anti-Cheat"]);
        assert!(vu.verdict_mots.unwrap().contains("Pas encore essayé"));
        assert!(vu.avertissements.iter().any(|a| a.texte.starts_with("Hors ligne seulement")));
    }

    #[test]
    fn sans_trainer_ou_avec_un_trainer_douteux_rien_n_est_propose() {
        let vide: nr::ReponseTrainers = serde_json::from_value(serde_json::json!({"ok": true, "jeu": "x", "choix": null, "trainers": []})).unwrap();
        assert_eq!(construire_vu("x", &vide, Err(String::new()), None, None, None, false).etat, "aucun");
        let r = ex::registre();
        // L'outil d'un autre trainer, ou celui d'un autre jeu : refusé.
        let vu = construire_vu("cyberpunk2077", &liste(ex::TRAINERS_CYBERPUNK), plan(ex::PLAN_CYBERPUNK_PRET, "trainer_1"), r.outil("trainer_2"), None, None, false);
        assert_eq!(vu.etat, "refuse");
        let mut l = liste(ex::TRAINERS_CYBERPUNK);
        l.jeu = "eldenring".into();
        let vu = construire_vu("eldenring", &l, plan(ex::PLAN_CYBERPUNK_PRET, "trainer_1"), r.outil("trainer_1"), None, None, false);
        assert!(vu.message.unwrap().contains("autre jeu"));
    }

    #[test]
    fn un_trainer_pose_se_dit_deja_pose_ou_a_mettre_a_jour() {
        let d = tempfile::tempdir().unwrap();
        let r = ex::registre();
        let o = r.outil("trainer_1").unwrap();
        let m = crate::mods::Manifeste {
            cle: crate::mods_outils::cle_manifeste_outil("trainer_1"),
            etat: "installe".into(),
            outil: Some(crate::mods_outils::OutilPose { cle: "trainer_1".into(), version: "v2.0-v2.5".into(), revision: o.revision.clone(), portee: "pc".into(), ..Default::default() }),
            ..Default::default()
        };
        std::fs::write(d.path().join(format!("{}.json", m.cle)), serde_json::to_vec(&m).unwrap()).unwrap();
        let vu = construire_vu("cyberpunk2077", &liste(ex::TRAINERS_CYBERPUNK), plan(ex::PLAN_CYBERPUNK_PRET, "trainer_1"), Some(o), Some(d.path()), None, false);
        assert_eq!(vu.outil.unwrap().etat, "deja_pose");
        // Sans domaine noté, ou pour un autre jeu : pas « installé pour ce jeu ».
        assert!(!trainer_pose_pour(d.path(), "cyberpunk2077"));
        let m2 = crate::mods::Manifeste { domaine: Some("cyberpunk2077".into()), ..m.clone() };
        std::fs::write(d.path().join(format!("{}.json", m2.cle)), serde_json::to_vec(&m2).unwrap()).unwrap();
        assert!(trainer_pose_pour(d.path(), "cyberpunk2077") && !trainer_pose_pour(d.path(), "eldenring"));
        let mut o2 = o.clone();
        o2.revision = "autre0000000".into();
        let vu = construire_vu("cyberpunk2077", &liste(ex::TRAINERS_CYBERPUNK), plan(ex::PLAN_CYBERPUNK_PRET, "trainer_1"), Some(&o2), Some(d.path()), Some("bits".into()), false);
        assert_eq!((vu.outil.unwrap().etat.as_str(), vu.probleme_pc.as_deref()), ("mise_a_jour", Some("bits")));
    }

    /// Relecture 1.79 (défaut 3) : le domaine rangé avec « lancer avec le jeu » n'est suivi que pour une collection qui
    /// le contient ; un jeu simple dont le domaine a changé lance celui d'aujourd'hui, et le réglage n'y vaut plus.
    #[test]
    fn le_trainer_lance_n_est_jamais_celui_d_un_domaine_perime() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        let simple = nr::controler_jeux_nexus(None);
        // Un jeu simple réglé pour skyrim, retenu depuis pour skyrimspecialedition : ni oui, ni le trainer de skyrim.
        tr::regler_avec_le_jeu_pour(p, 1, true, Some("skyrim")).unwrap();
        assert_eq!(lancement_du_trainer(p, 1, &simple, Some("skyrimspecialedition".into())), (Some("skyrimspecialedition".into()), false));
        assert_eq!(lancement_du_trainer(p, 1, &simple, Some("skyrim".into())), (Some("skyrim".into()), true));
        // Un réglage d'avant 1.79 (sans domaine) reste valable.
        tr::regler_avec_le_jeu_pour(p, 2, true, None).unwrap();
        assert_eq!(lancement_du_trainer(p, 2, &simple, Some("skyrimspecialedition".into())), (Some("skyrimspecialedition".into()), true));
        // Une collection : le jeu rangé avec le réglage, même si un autre est affiché ; plus dans la collection : le suivi.
        let kh: serde_json::Value = serde_json::from_str(include_str!("../../fixtures/nexus179/jeux-nexus-kh-31851.json")).unwrap();
        let c = nr::controler_jeux_nexus(Some(&kh["jeux_nexus"]));
        tr::regler_avec_le_jeu_pour(p, 3, true, Some("kingdomheartsfinalmix")).unwrap();
        assert_eq!(lancement_du_trainer(p, 3, &c, Some("kingdomhearts2finalmix".into())), (Some("kingdomheartsfinalmix".into()), true));
        tr::regler_avec_le_jeu_pour(p, 4, true, Some("kingdomhearts3")).unwrap();
        assert_eq!(lancement_du_trainer(p, 4, &c, Some("kingdomhearts2finalmix".into())), (Some("kingdomhearts2finalmix".into()), false));
        // Rien de suivi : le réglage tel quel.
        assert_eq!(lancement_du_trainer(p, 2, &simple, None), (None, true));
        assert_eq!(lancement_du_trainer(p, 5, &simple, None), (None, false));
    }
}
