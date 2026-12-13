//! Lot 0.261.0 (« tables Cheat Engine », étape 2 — décisions de Seb du 12/12) : les triches d'une table Cheat Engine
//! OUVERTE, depuis le menu en jeu, à la manette (au bureau comme au canapé) : la liste relue dans Cheat Engine par son
//! canal (`canal_ce`), une entrée activée ou coupée (ses scripts parents coupés allumés d'abord), une valeur réglée.
//!
//! Règles : tout passe par le canal accusé au branchement (`cheatengine_lancer`) pour la partie EN COURS ; une commande
//! à la fois (un second appui est refusé) ; aucun réessai ; le journal ne dit que des identifiants et des nombres
//! (jamais le nom ni le secret du canal, jamais un nom de triche). Les noms français viennent des noms notés pour le
//! PROFIL ouvert et pour (cle, revision, sha256) de la table ouverte (`tables_ce::noms_notes`) ; sinon, une seule fois
//! par branchement, Firehouse est relu (délai court) ; à défaut, les noms de Cheat Engine.

use super::*;
use crate::canal_ce as cc;
use std::time::Duration;

/// Ce que le menu montre de la table ouverte.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct TableCeVue {
    /// `aucune` (aucune table ouverte pour cette partie), `prepare` (Cheat Engine démarre : relire bientôt),
    /// `sans_canal` (Cheat Engine ouvert, mais ses triches ne se règlent pas d'ici : `message`), `coupe` (le lien s'est
    /// coupé alors que Cheat Engine vit encore : le fermer, puis rouvrir la table), `ferme` (Cheat Engine fermé),
    /// `pret`.
    pub etat: &'static str,
    pub message: Option<String>,
    /// Les noms français de CETTE version de la table sont connus (sinon : « Noms français indisponibles… »).
    pub noms_fr: bool,
    /// Les noms français sont en cours de recherche chez Firehouse (le menu relit dans quelques secondes).
    pub noms_en_recherche: bool,
    /// Cheat Engine a plus d'entrées que le menu n'en montre.
    pub tronquee: bool,
    pub entrees: Vec<cc::EntreeVue>,
    /// Lot 0.261.1 : un Cheat Engine lancé par Frogtend vit pour cette partie (sinon l'écran propose « 🧰 Ouvrir Cheat
    /// Engine seul »).
    pub ce_ouvert: bool,
    /// Lot 0.261.1 : le bilan de la partie (des nombres seulement) — les entrées refusées par Cheat Engine (leurs ID),
    /// ce qui a été essayé, ce qui a échoué, et s'il faut dire « autre version du jeu ».
    pub refusees: Vec<u32>,
    pub essais: usize,
    pub echecs: usize,
    pub autre_version: bool,
    /// Lot 0.261.1 : les valeurs « ?? » restées illisibles assez longtemps avec leurs parents allumés (« valeur
    /// illisible ») ; une autre valeur « ?? » est seulement « pas encore lisible ».
    pub illisibles_confirmees: Vec<u32>,
}

impl TableCeVue {
    fn sans(etat: &'static str, message: Option<&str>) -> TableCeVue {
        TableCeVue {
            etat,
            message: message.map(String::from),
            noms_fr: false,
            noms_en_recherche: false,
            tronquee: false,
            entrees: Vec::new(),
            ce_ouvert: true,
            refusees: Vec::new(),
            essais: 0,
            echecs: 0,
            autre_version: false,
            illisibles_confirmees: Vec::new(),
        }
    }

    /// Le bilan de la partie, posé sur la vue.
    fn avec_bilan(mut self, b: &cc::Bilan) -> TableCeVue {
        let c = b.comptes();
        self.refusees = b.activations_refusees.iter().copied().collect();
        self.essais = c.essais;
        self.echecs = c.echecs;
        self.autre_version = c.autre_version();
        self.illisibles_confirmees = b.valeurs_illisibles.iter().copied().collect();
        self
    }
}

/// La partie en cours : (numéro, jeu).
fn partie_en_cours(app: &AppHandle) -> Resultat<(u64, i64)> {
    let menu = app.state::<crate::menu_jeu::MenuJeu>();
    let numero = menu.numero.load(std::sync::atomic::Ordering::SeqCst);
    let p = menu.partie().ok_or_else(|| Erreur::Refus("Aucune partie en cours.".into()))?;
    Ok((numero, p.jeu))
}

/// L'attente d'une liste quand une commande est en route (la liste attend un peu ; une action, jamais).
const ATTENTE_LISTE: Duration = Duration::from_secs(3);
/// Le temps laissé à Firehouse pour redonner les noms français (une fois par branchement, en tâche de fond).
const DELAI_NOMS: Duration = Duration::from_secs(5);

/// Faut-il chercher les noms français chez Firehouse MAINTENANT ? Une seule fois par branchement (jamais en boucle),
/// seulement si la liste a été relue, qu'une table est ouverte, et que le profil ouvert est CELUI qui a branché (un
/// autre jeton ne remplit jamais les noms d'un autre profil). Les noms déjà notés n'empêchent pas la recherche : une
/// traduction corrigée arrive sous la même révision, et les noms notés ne sont qu'un repli.
pub(crate) fn chercher_les_noms(deja_cherches: bool, liste_lue: bool, table_ouverte: bool, profil_branche: Option<&str>, profil_ouvert: Option<&str>) -> bool {
    !deja_cherches && liste_lue && table_ouverte && profil_branche.is_some() && profil_branche == profil_ouvert
}

/// Les noms français de cette version sont-ils montrés ? Au moins une entrée relue porte un nom traduit qui concorde.
pub(crate) fn noms_fr_montres(entrees: &[cc::EntreeVue]) -> bool {
    entrees.iter().any(|e| e.traduit)
}

/// Ce qu'une relecture a trouvé SOUS le verrou du canal (lot 0.261.1 : testable sans Cheat Engine).
pub(crate) struct Lu {
    pub liste: Result<cc::Liste, cc::ErreurCanal>,
    pub table: Option<cc::TableOuverte>,
    pub noms: Option<Vec<crate::tables_ce::EntreeServie>>,
    /// Il faut chercher les noms chez Firehouse maintenant (une seule fois par branchement).
    pub chercher: bool,
    /// Les noms étaient « en recherche » AVANT la lecture des noms notés (relecture LANCEMENT I2).
    pub en_recherche: bool,
    /// Le bilan de la partie et de cette table, après cette relecture.
    pub bilan: cc::Bilan,
}

/// Ce que la lecture bloquante a trouvé.
enum Lecture {
    Vue(TableCeVue),
    Liste(Lu),
}

/// La relecture d'un canal retenu, sous son verrou : la liste, la table, puis le drapeau « noms en recherche » LU AVANT
/// les noms notés (relecture LANCEMENT I2 : la tâche de fond peut finir entre les deux ; lu dans cet ordre, un drapeau
/// faux garantit que les noms notés lus juste après sont les derniers), puis le bilan nourri (`maintenant` : l'heure de
/// la relecture).
pub(crate) fn lire_sous_verrou(b: &mut cc::Branche, numero: u64, dossier: Option<&std::path::Path>, profil: Option<&str>, maintenant: std::time::Instant) -> Lu {
    let liste = b.liste();
    let table = b.table.clone();
    let en_recherche = cc::noms_en_recherche(numero);
    // Les noms notés ne se lisent que pour le profil qui a branché (un autre profil : les noms de Cheat Engine).
    let meme_profil = b.profil.is_some() && b.profil.as_deref() == profil;
    let noms = match (&table, dossier, meme_profil) {
        (Some(t), Some(d), true) => crate::tables_ce::noms_notes(d, &t.cle, t.revision, &t.sha256),
        _ => None,
    };
    let chercher = dossier.is_some() && chercher_les_noms(b.noms_cherches, liste.is_ok(), table.is_some(), b.profil.as_deref(), profil);
    if chercher {
        b.noms_cherches = true;
        // Posé ICI (sous le verrou du canal), avant la tâche de fond : une relecture qui suit voit déjà « en recherche ».
        cc::noms_recherche(numero, true);
    }
    // Lot 0.261.1 : chaque relecture du menu nourrit le bilan de la partie et de sa table.
    let cle = cc::cle_bilan(table.as_ref());
    let bilan = cc::avec_bilan(numero, &cle, |bi| {
        if let Ok(l) = &liste {
            bi.noter_liste(&l.entrees, maintenant);
        }
        bi.clone()
    });
    Lu { liste, table, noms, chercher, en_recherche: en_recherche || chercher, bilan }
}

/// Relit la table dans Cheat Engine (canal de la partie `numero`), avec les noms notés du profil ouvert (`dossier` :
/// celui de sa session, `profil` : son id — les deux de la MÊME session).
fn lire(numero: u64, dossier: Option<std::path::PathBuf>, profil: Option<String>) -> Resultat<Lecture> {
    if !crate::cheatengine::ouvert_sur(numero) {
        // Cheat Engine fermé : son canal (s'il y en avait un) est abandonné, et dit.
        let avait = cc::avec(numero, ATTENTE_LISTE, |b| b.abandonner(cc::Panne::Coupe))?.is_some();
        let mut v = if avait { TableCeVue::sans("ferme", Some(cc::FERME)) } else { TableCeVue::sans("aucune", None) };
        v.ce_ouvert = false;
        return Ok(Lecture::Vue(v.avec_bilan(&cc::bilan_courant(numero))));
    }
    // L'accusé du canal se fait en arrière-plan après le branchement (relecture LANCEMENT, I4).
    match cc::accuse_de(numero) {
        Some(cc::Accuse::Attendu) => return Ok(Lecture::Vue(TableCeVue::sans("prepare", Some(cc::PREPARE)))),
        Some(cc::Accuse::Manque) => return Ok(Lecture::Vue(TableCeVue::sans("sans_canal", Some(cc::SANS_ACCUSE)))),
        None => {}
    }
    let lu = cc::avec(numero, ATTENTE_LISTE, |b| lire_sous_verrou(b, numero, dossier.as_deref(), profil.as_deref(), std::time::Instant::now()))?;
    Ok(vue_lue(lu))
}

/// Ce que montre une lecture du canal (Cheat Engine est vivant) : sans canal pour la partie, les triches ne se règlent
/// pas d'ici ; une panne = le lien coupé (Cheat Engine vit encore) ; une liste sans table ouverte = aucune table.
fn vue_lue(lu: Option<Lu>) -> Lecture {
    let Some(lu) = lu else { return Lecture::Vue(TableCeVue::sans("sans_canal", Some(cc::SANS_ACCUSE))) };
    match &lu.liste {
        Ok(l) if lu.table.is_none() && l.entrees.is_empty() => Lecture::Vue(TableCeVue::sans("aucune", None).avec_bilan(&lu.bilan)),
        Ok(_) => Lecture::Liste(lu),
        Err(cc::ErreurCanal::Panne(_)) => Lecture::Vue(TableCeVue::sans("coupe", Some(cc::LIEN_COUPE)).avec_bilan(&lu.bilan)),
        Err(cc::ErreurCanal::Refus(t)) => Lecture::Vue(TableCeVue::sans("sans_canal", Some(t)).avec_bilan(&lu.bilan)),
    }
}

/// 🎯 La table ouverte pour la partie en cours, relue dans Cheat Engine (jamais gardée d'une fois à l'autre). La vue
/// est rendue TOUT DE SUITE ; la recherche des noms (une fois par branchement) se fait en tâche de fond, et le menu
/// relit tant que `noms_en_recherche` est vrai.
#[tauri::command]
pub async fn table_ce_etat(app: AppHandle, noyau: State<'_, Noyau>) -> Resultat<TableCeVue> {
    let (numero, jeu) = partie_en_cours(&app)?;
    // UNE seule session : le dossier, le profil et la source viennent du même objet.
    let session = noyau.session().await.ok();
    let (dossier, profil) = (session.as_ref().map(|s| s.dossier.clone()), session.as_ref().map(|s| s.profil.id.clone()));
    let lu = tauri::async_runtime::spawn_blocking(move || lire(numero, dossier, profil))
        .await
        .map_err(|_| Erreur::Disque("La lecture de la table s'est arrêtée brutalement.".into()))??;
    let lu = match lu {
        Lecture::Vue(v) => return Ok(v),
        Lecture::Liste(lu) => lu,
    };
    let mut en_recherche = lu.en_recherche;
    match (lu.chercher, lu.table.clone(), session) {
        (true, Some(t), Some(s)) => chercher_les_noms_en_fond(&app, s, numero, jeu, t),
        // Jamais lancée : le drapeau posé à la lecture tombe tout de suite (jamais « en recherche » pour rien).
        (true, ..) => {
            cc::noms_recherche(numero, false);
            en_recherche = false;
        }
        _ => {}
    }
    Ok(vue_prete(lu, en_recherche))
}

/// La vue d'une liste relue (état `pret`).
pub(crate) fn vue_prete(lu: Lu, en_recherche: bool) -> TableCeVue {
    let Ok(l) = lu.liste else { return TableCeVue::sans("sans_canal", Some(cc::SANS_ACCUSE)) };
    let entrees = cc::entrees_vues(&l.entrees, lu.noms.as_deref());
    TableCeVue { etat: "pret", noms_fr: noms_fr_montres(&entrees), noms_en_recherche: en_recherche, tronquee: l.tronquee, entrees, ..TableCeVue::sans("pret", None) }.avec_bilan(&lu.bilan)
}

/// Relit chez Firehouse (délai court) les noms de la table ouverte — même clé, même révision, même empreinte — et les
/// note pour le profil de `session`, s'il est toujours celui qui est ouvert. Le journal ne dit que la sorte d'erreur.
fn chercher_les_noms_en_fond(app: &AppHandle, session: std::sync::Arc<crate::noyau::Session>, numero: u64, jeu: i64, t: cc::TableOuverte) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // Le drapeau « en recherche » tombe à la fin de cette tâche, QUOI QU'IL ARRIVE (après la note des noms : la
        // relecture suivante les trouve).
        let _fin = cc::FinRechercheNoms(numero);
        let noyau = app.state::<Noyau>();
        let lu: Option<Resultat<Option<crate::tables_ce::TableServie>>> = dans_le_delai(DELAI_NOMS, async {
            let r = async {
                let criteres = criteres_jeu_importe(&noyau, jeu).await?;
                let v = triches_avec(&session.source, &criteres).await?;
                Ok(crate::tables_ce::servie_identique(crate::tables_ce::tables_servies(&v), &t.cle, t.revision, &t.sha256))
            }
            .await;
            Some(r)
        })
        .await;
        let servie = match lu {
            None => return noyau.journaliser(&format!("Table Cheat Engine (partie {numero}) : noms français pas relus (delai)")),
            Some(Err(e)) => return noyau.journaliser(&format!("Table Cheat Engine (partie {numero}) : noms français pas relus ({})", sorte_erreur(&e))),
            Some(Ok(None)) => return noyau.journaliser(&format!("Table Cheat Engine (partie {numero}) : noms français pas relus (introuvable)")),
            Some(Ok(Some(s))) => s,
        };
        // Le profil a changé (ou son jeton) pendant la recherche : rien n'est noté.
        let toujours = noyau.session().await.ok().is_some_and(|s| std::sync::Arc::ptr_eq(&s, &session)) && !session.perimee.load(std::sync::atomic::Ordering::SeqCst);
        if !toujours {
            return;
        }
        let d = session.dossier.clone();
        match tauri::async_runtime::spawn_blocking(move || crate::tables_ce::noter_noms(&d, &servie)).await {
            Ok(Ok(true)) => noyau.journaliser(&format!("Table Cheat Engine {} r{} : noms français notés pour le profil (partie {numero})", t.cle, t.revision)),
            Ok(Ok(false)) => {}
            Ok(Err(e)) => noyau.journaliser(&format!("Table Cheat Engine (partie {numero}) : noms français pas notés ({})", sorte_erreur(&e))),
            Err(_) => {}
        }
    });
}

/// 🧰 « Fermer Cheat Engine » depuis le menu, quand le lien s'est coupé (relecture LANCEMENT, I3) : la fermeture polie
/// de la partie en cours (jamais forcée), puis son canal oublié ; ensuite « 🧰 Ouvrir les triches de ce jeu ». Rend vrai
/// s'il est fermé.
#[tauri::command]
pub async fn table_ce_fermer(app: AppHandle, noyau: State<'_, Noyau>) -> Resultat<bool> {
    let (numero, jeu) = partie_en_cours(&app)?;
    let fin = tauri::async_runtime::spawn_blocking(move || {
        let fin = crate::cheatengine::fermer_pour_rouvrir(numero, crate::cheatengine::ATTENTE_FERMETURE);
        cc::oublier(numero);
        fin
    })
    .await
    .map_err(|_| Erreur::Disque("La fermeture de Cheat Engine s'est arrêtée brutalement.".into()))?;
    let ferme = fin != crate::cheatengine::FinCheatEngine::ResteOuvert;
    noyau.journaliser(&format!("Cheat Engine du jeu {jeu} (partie {numero}) : fermé depuis le menu en jeu ({})", if ferme { "fermé" } else { "toujours ouvert" }));
    Ok(ferme)
}

/// Ce que devient une activation demandée.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ActivationVue {
    /// L'état RELU dans Cheat Engine.
    pub actif: bool,
    /// Un script encore en route (Cheat Engine finit plus tard) : relire la liste.
    pub en_cours: bool,
    /// Les scripts parents allumés d'abord (leurs ID, du plus haut au plus proche).
    pub allumes: Vec<u32>,
    /// L'échec en mots simples (l'entrée n'est pas dans l'état demandé), sinon `None`.
    pub echec: Option<String>,
    /// La phrase à dire au lieu du message d'échec habituel (un parent qui démarre encore : réessayer).
    pub conseil: Option<String>,
    /// Les AUTRES triches allumées avec ses parents (moActivateChildrenAsWell), comptées sur la liste relue.
    pub autres: usize,
    /// Lot 0.261.1 : le script parent qui ne s'est pas allumé (l'écran le nomme : « « X » n'a pas pu s'allumer »).
    pub parent_echoue: Option<u32>,
}

/// La réponse d'une activation, vue par la personne.
pub(crate) fn activation_vue(demande: bool, a: &cc::Activation, allumes: Vec<u32>, autres: usize) -> ActivationVue {
    let echec = (a.actif != demande && !a.en_cours).then(|| cc::raison_en_mots(a.raison.as_deref(), demande));
    let conseil = match a.raison.as_deref() {
        _ if echec.is_none() => None,
        Some("parent_en_route") => Some(cc::PARENT_EN_ROUTE.to_string()),
        // Lot 0.261.1 : une valeur encore « ?? » après ses parents : pas figée, dit sans alarme.
        Some("illisible") => Some(cc::PAS_ENCORE_LISIBLE.to_string()),
        _ => None,
    };
    ActivationVue { actif: a.actif, en_cours: a.en_cours, allumes, echec, conseil, autres, parent_echoue: a.parent_echoue }
}

/// Lot 0.261.1 : ce qu'une demande d'ALLUMAGE apprend au bilan de la partie — les parents allumés ont marché ; un
/// parent qui ne s'allume pas est refusé (l'entrée, jamais essayée, n'est pas comptée) ; l'entrée refusée par Cheat
/// Engine aussi ; un script asynchrone encore « en cours » est suivi aux relectures (relecture LANCEMENT M5). Un parent
/// qui démarre encore, une valeur encore illisible (pas figée : ce n'est pas un refus), ou une demande de couper : rien
/// de plus que les parents allumés.
pub(crate) fn noter_au_bilan(b: &mut cc::Bilan, id: u32, demande: bool, v: &ActivationVue, maintenant: std::time::Instant) {
    if !demande {
        return;
    }
    for p in &v.allumes {
        b.noter_activation(*p, false);
    }
    if v.en_cours {
        b.noter_en_route(id, maintenant);
        return;
    }
    if v.conseil.is_some() {
        return;
    }
    match v.parent_echoue {
        Some(p) => b.noter_activation(p, true),
        None => b.noter_activation(id, v.echec.is_some()),
    }
}

/// ✅ Active (ou coupe) l'entrée `id` de la table ouverte, relue par son ID ; ses scripts parents coupés sont allumés
/// d'abord (si l'un ne s'allume pas, l'entrée n'est PAS activée). Une commande à la fois.
#[tauri::command]
pub async fn table_ce_activer(app: AppHandle, noyau: State<'_, Noyau>, id: u32, actif: bool) -> Resultat<ActivationVue> {
    let (numero, jeu) = partie_en_cours(&app)?;
    let r = tauri::async_runtime::spawn_blocking(move || cc::avec(numero, Duration::ZERO, |b| (b.activer(id, actif), cc::cle_bilan(b.table.as_ref()))))
        .await
        .map_err(|_| Erreur::Disque("La triche s'est arrêtée brutalement.".into()))??;
    let Some((r, cle)) = r else { return Err(Erreur::Refus(cc::SANS_CANAL.into())) };
    match r {
        Ok((a, allumes, autres)) => {
            let v = activation_vue(actif, &a, allumes, autres);
            cc::avec_bilan(numero, &cle, |b| noter_au_bilan(b, id, actif, &v, std::time::Instant::now()));
            let issue = if v.echec.is_some() { "échec" } else if v.en_cours { "en cours" } else if v.actif { "activée" } else { "coupée" };
            noyau.journaliser(&format!("Table Cheat Engine (jeu {jeu}, partie {numero}) : entrée {id} {issue}, {} parent(s) allumé(s)", v.allumes.len()));
            Ok(v)
        }
        Err(e) => {
            noyau.journaliser(&format!("Table Cheat Engine (jeu {jeu}, partie {numero}) : entrée {id} pas changée ({})", if matches!(e, cc::ErreurCanal::Panne(_)) { "canal perdu" } else { "refus" }));
            // Un délai dépassé : la triche peut encore s'allumer (Cheat Engine finit plus tard).
            if e == cc::ErreurCanal::Panne(cc::Panne::Delai) {
                return Err(Erreur::Refus(cc::LENT.into()));
            }
            Err(e.into())
        }
    }
}

/// Ce que devient une valeur réglée.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct ValeurVue {
    pub valeur: String,
    pub actif: bool,
}

/// ◀ ▶ Règle la valeur (un NOMBRE, le type lu dans Cheat Engine) de l'entrée `id` ; figée, elle reste figée à ce nombre.
#[tauri::command]
pub async fn table_ce_valeur(app: AppHandle, noyau: State<'_, Noyau>, id: u32, nombre: String) -> Resultat<ValeurVue> {
    let (numero, jeu) = partie_en_cours(&app)?;
    if !cc::nombre_sur(&nombre) {
        return Err(Erreur::Refus(cc::PAS_UN_NOMBRE.into()));
    }
    // Une relecture de la liste en route est attendue un peu (un second ◀ ▶ n'est jamais « occupé » : la file de
    // l'interface envoie une valeur à la fois).
    let r = tauri::async_runtime::spawn_blocking(move || cc::avec(numero, ATTENTE_LISTE, |b| b.valeur(id, &nombre)))
        .await
        .map_err(|_| Erreur::Disque("Le réglage s'est arrêté brutalement.".into()))??;
    let Some(r) = r else { return Err(Erreur::Refus(cc::SANS_CANAL.into())) };
    // Lot 0.261.2 (essai de Seb : cinq « réglée » au journal pour un 0 écrit) : un échec se journalise aussi, par sa
    // sorte ; « réglée » seulement quand le script a RELU le nombre demandé.
    let v = r.map_err(|e| {
        noyau.journaliser(&format!("Table Cheat Engine (jeu {jeu}, partie {numero}) : valeur de l'entrée {id} pas réglée ({})", issue_valeur(&e)));
        Erreur::from(e)
    })?;
    noyau.journaliser(&format!("Table Cheat Engine (jeu {jeu}, partie {numero}) : valeur de l'entrée {id} réglée"));
    Ok(ValeurVue { valeur: v.valeur, actif: v.actif })
}

/// Le mot du journal pour une valeur pas réglée (jamais le nombre ni le nom de la triche).
fn issue_valeur(e: &cc::ErreurCanal) -> &'static str {
    match e {
        cc::ErreurCanal::Panne(_) => "canal perdu",
        cc::ErreurCanal::Refus(t) if *t == cc::ECRITURE => "écriture refusée, ancienne valeur remise",
        cc::ErreurCanal::Refus(t) if *t == cc::ECRITURE_PERDUE => "écriture refusée, ancienne valeur pas remise, laissée libre",
        cc::ErreurCanal::Refus(t) if *t == cc::BORNES => "hors des bornes de son type",
        cc::ErreurCanal::Refus(t) if *t == cc::ILLISIBLE => "illisible",
        cc::ErreurCanal::Refus(_) => "refus",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lot 0.261.2 : une valeur pas réglée se dit au journal par sa sorte (l'écriture refusée à part).
    #[test]
    fn une_valeur_pas_reglee_se_journalise_par_sa_sorte() {
        assert_eq!(issue_valeur(&cc::ErreurCanal::Refus(cc::ECRITURE)), "écriture refusée, ancienne valeur remise");
        assert_eq!(issue_valeur(&cc::ErreurCanal::Refus(cc::ECRITURE_PERDUE)), "écriture refusée, ancienne valeur pas remise, laissée libre");
        assert_eq!(issue_valeur(&cc::ErreurCanal::Refus(cc::BORNES)), "hors des bornes de son type");
        assert_eq!(issue_valeur(&cc::ErreurCanal::Refus(cc::ILLISIBLE)), "illisible");
        assert_eq!(issue_valeur(&cc::ErreurCanal::Refus(cc::PAS_LE_JEU)), "refus");
        assert_eq!(issue_valeur(&cc::ErreurCanal::Panne(cc::Panne::Delai)), "canal perdu");
    }

    #[test]
    fn une_activation_dit_son_echec_en_mots_simples_sauf_si_elle_est_en_route() {
        let a = |actif, en_cours, raison: Option<&str>| cc::Activation { id: 1, actif, en_cours, raison: raison.map(String::from), parent_echoue: None };
        assert_eq!(activation_vue(true, &a(true, false, None), vec![3], 2), ActivationVue { actif: true, en_cours: false, allumes: vec![3], echec: None, conseil: None, autres: 2, parent_echoue: None });
        let v = activation_vue(true, &a(false, false, Some("afAOBNotFound")), vec![], 0);
        assert!(v.echec.as_deref().is_some_and(|e| e == "Cheat Engine l'a refusée : essaie une autre triche"), "{v:?}");
        // Un script asynchrone encore en route : pas un échec (le menu relit).
        assert_eq!(activation_vue(true, &a(false, true, None), vec![], 0).echec, None);
        // Couper qui ne coupe pas : dit aussi.
        assert!(activation_vue(false, &a(true, false, None), vec![], 0).echec.is_some());
        assert_eq!(activation_vue(false, &a(false, false, None), vec![], 0).echec, None);
        // Lot 0.261.1 : le parent qui ne s'allume pas est rendu à l'écran (qui le nomme).
        let p = cc::Activation { id: 6, actif: false, en_cours: false, raison: Some("parent".into()), parent_echoue: Some(5) };
        let v = activation_vue(true, &p, vec![], 0);
        assert_eq!((v.parent_echoue, v.echec.as_deref()), (Some(5), Some("la triche au-dessus ne s'allume pas")));
        assert_eq!(serde_json::to_value(&v).unwrap()["parent_echoue"], 5);
    }

    /// Lot 0.261.1 : ce qu'une activation apprend au bilan de la partie (en nombres seulement).
    #[test]
    fn une_activation_nourrit_le_bilan_sans_compter_ce_qui_n_a_pas_ete_essaye() {
        let a = |actif, en_cours, raison: Option<&str>, parent_echoue| cc::Activation { id: 6, actif, en_cours, raison: raison.map(String::from), parent_echoue };
        let mut b = cc::Bilan::default();
        let t0 = std::time::Instant::now();
        // Refusée par Cheat Engine : un essai, un échec.
        noter_au_bilan(&mut b, 4, true, &activation_vue(true, &a(false, false, None, None), vec![], 0), t0);
        assert_eq!(b.comptes(), cc::Comptes { essais: 1, echecs: 1 });
        // Le parent 5 ne s'allume pas : c'est LUI qui compte, l'entrée 6 n'a pas été essayée.
        noter_au_bilan(&mut b, 6, true, &activation_vue(true, &a(false, false, Some("parent"), Some(5)), vec![], 0), t0);
        assert!(b.activations_refusees.contains(&5) && !b.activations_essayees.contains(&6));
        assert_eq!(b.comptes(), cc::Comptes { essais: 2, echecs: 2 });
        // Un parent qui démarre encore, un script en route, couper : rien.
        noter_au_bilan(&mut b, 7, true, &activation_vue(true, &a(false, false, Some("parent_en_route"), None), vec![], 0), t0);
        noter_au_bilan(&mut b, 8, true, &activation_vue(true, &a(false, true, None, None), vec![], 0), t0);
        noter_au_bilan(&mut b, 9, false, &activation_vue(false, &a(true, false, None, None), vec![], 0), t0);
        assert_eq!(b.comptes(), cc::Comptes { essais: 2, echecs: 2 });
        // Allumée avec son parent 5 cette fois : les deux ont marché, 5 sort des refus.
        noter_au_bilan(&mut b, 6, true, &activation_vue(true, &a(true, false, None, None), vec![5], 0), t0);
        assert_eq!(b.comptes(), cc::Comptes { essais: 3, echecs: 1 });
        // La vue porte le bilan (des nombres et des ID seulement), et le message d'ensemble au-delà du seuil.
        b.noter_activation(10, true);
        b.noter_activation(11, true);
        let v = TableCeVue::sans("pret", None).avec_bilan(&b);
        assert_eq!((v.refusees.clone(), v.essais, v.echecs, v.autre_version), (vec![4, 10, 11], 5, 3, true));
        let j = serde_json::to_value(&v).unwrap();
        assert_eq!((j["autre_version"].clone(), j["ce_ouvert"].clone()), (serde_json::json!(true), serde_json::json!(true)));
    }

    /// Relecture CONTRAT (I1, I2, M6) : une seule recherche par branchement, seulement pour le profil qui a branché,
    /// même quand des noms sont déjà notés (une traduction corrigée arrive sous la même révision).
    #[test]
    fn les_noms_se_cherchent_une_fois_par_branchement_et_pour_le_meme_profil() {
        assert!(chercher_les_noms(false, true, true, Some("seb"), Some("seb")));
        assert!(!chercher_les_noms(true, true, true, Some("seb"), Some("seb")), "une seule fois");
        assert!(!chercher_les_noms(false, false, true, Some("seb"), Some("seb")), "liste pas relue");
        assert!(!chercher_les_noms(false, true, false, Some("seb"), Some("seb")), "aucune table");
        assert!(!chercher_les_noms(false, true, true, Some("seb"), Some("lea")), "autre profil");
        assert!(!chercher_les_noms(false, true, true, None, None), "profil inconnu");
        assert!(!chercher_les_noms(false, true, true, Some("seb"), None), "aucun profil ouvert");
    }

    /// Relecture CONTRAT (I1) : « noms français connus » veut dire au moins une entrée VRAIMENT traduite.
    #[test]
    fn les_noms_francais_ne_sont_annonces_que_si_une_entree_est_traduite() {
        let e = |id, description: &str| cc::EntreeCe { id, parent: None, sorte: cc::Sorte::Script, actif: false, type_variable: String::new(), active_enfants: false, coupe_enfants: false, cache_enfants: false, hexa: false, valeur: None, illisible: false, description: description.into() };
        let lues = vec![e(1, "god mode"), e(2, "money")];
        let s = |id, description: &str, fr: Option<&str>| crate::tables_ce::EntreeServie { id, parent: None, description: description.into(), description_fr: fr.map(String::from) };
        assert!(!noms_fr_montres(&cc::entrees_vues(&lues, None)));
        assert!(!noms_fr_montres(&cc::entrees_vues(&lues, Some(&[s(1, "god mode", None), s(2, "money", Some(" "))]))));
        // Traduite, mais elle ne concorde pas (autre description) : pas montrée.
        assert!(!noms_fr_montres(&cc::entrees_vues(&lues, Some(&[s(1, "autre", Some("Invincible"))]))));
        assert!(noms_fr_montres(&cc::entrees_vues(&lues, Some(&[s(1, "god mode", Some("Invincible"))]))));
    }

    /// Relecture CONTRAT (I2) : pas de changement de jeton pendant une partie, avec un message clair.
    #[test]
    fn le_jeton_ne_change_pas_pendant_une_partie() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        match garde_changer_jeton(&n, true) {
            Err(Erreur::Refus(m)) => assert!(m.contains("Un jeu est en cours") && m.contains("change le jeton"), "{m}"),
            _ => panic!("un refus attendu"),
        }
        let g = garde_changer_jeton(&n, false).unwrap();
        assert!(garde_changer_jeton(&n, false).is_err(), "un changement à la fois");
        drop(g);
        assert!(garde_changer_jeton(&n, false).is_ok());
    }

    /// Relecture LANCEMENT (I3, I5) : un parent qui démarre encore se dit, le lien coupé (Cheat Engine vivant) aussi,
    /// et une liste sans table n'est pas « une table vide ».
    #[test]
    fn les_cas_du_canal_se_disent_en_mots_simples() {
        let a = cc::Activation { id: 3, actif: false, en_cours: false, raison: Some("parent_en_route".into()), parent_echoue: None };
        let v = activation_vue(true, &a, vec![], 0);
        assert_eq!(v.conseil.as_deref(), Some(cc::PARENT_EN_ROUTE));
        let vue = |l: Lecture| match l {
            Lecture::Vue(v) => (v.etat, v.message),
            Lecture::Liste(..) => ("liste", None),
        };
        let lu = |liste, table| Lu { liste, table, noms: None, chercher: false, en_recherche: false, bilan: cc::Bilan::default() };
        assert_eq!(vue(vue_lue(Some(lu(Err(cc::ErreurCanal::Panne(cc::Panne::Coupe)), None)))), ("coupe", Some(cc::LIEN_COUPE.to_string())));
        assert_eq!(vue(vue_lue(Some(lu(Err(cc::ErreurCanal::Panne(cc::Panne::Delai)), None)))).0, "coupe");
        assert_eq!(vue(vue_lue(None)), ("sans_canal", Some(cc::SANS_ACCUSE.to_string())));
        assert!(!cc::SANS_ACCUSE.contains("table"), "aucun texte sur « ta table » quand il n'y en a pas");
        let vide = cc::Liste { pid: 42, table: false, tronquee: false, entrees: vec![] };
        assert_eq!(vue(vue_lue(Some(lu(Ok(vide.clone()), None)))).0, "aucune");
        let t = cc::TableOuverte { cle: "ce_1".into(), revision: 1, sha256: "a".repeat(64) };
        assert_eq!(vue(vue_lue(Some(lu(Ok(vide), Some(t))))).0, "liste");
    }

    /// Relecture LANCEMENT I2 et M7 : la relecture sous le verrou (le chemin de `table_ce_etat`) rend « en recherche »
    /// lu AVANT les noms notés, nourrit le bilan de la partie et de sa table, et la vue « pret » porte les illisibles
    /// confirmées. (La course elle-même — la tâche qui finit entre les deux lectures — ne se provoque pas à coup sûr :
    /// l'ordre est garanti par le code et vérifié ici par ses effets.)
    #[test]
    fn la_relecture_sous_le_verrou_dit_les_noms_en_recherche_et_nourrit_le_bilan() {
        let _s = cc::SEUL_ESSAIS.lock().unwrap_or_else(|e| e.into_inner());
        let n = 8_100_001;
        let liste = b"liste\t42\t1\t2\t0\ne\t1\t\ts\t1\tvtAutoAssembler\t\t\tpc coords\ne\t2\t1\tv\t0\tvtDword\ti\t??\tx\nfin\n";
        let reponses: Vec<&[u8]> = vec![liste, liste, liste, liste];
        let t = cc::TableOuverte { cle: "ce_1".into(), revision: 1, sha256: "d".repeat(64) };
        let mut b = cc::Branche { numero: n, pid_jeu: 42, table: Some(t.clone()), client: Some(cc::client_memoire(&reponses)), perdu: None, noms_cherches: true, profil: Some("seb".into()) };
        let t0 = std::time::Instant::now();
        // Une recherche en cours (posée par une relecture précédente) : rendue vraie.
        cc::noms_recherche(n, true);
        let lu = lire_sous_verrou(&mut b, n, None, Some("seb"), t0);
        assert!(lu.en_recherche && !lu.chercher);
        // Elle a fini : faux, et les noms notés lus APRÈS.
        cc::noms_recherche(n, false);
        let lu = lire_sous_verrou(&mut b, n, None, Some("seb"), t0 + std::time::Duration::from_secs(1));
        assert!(!lu.en_recherche);
        assert_eq!(lu.bilan.comptes(), cc::Comptes { essais: 0, echecs: 0 }, "trois relectures, pas encore 60 s");
        let lu = lire_sous_verrou(&mut b, n, None, Some("seb"), t0 + cc::ATTENTE_AVANT_ILLISIBLE);
        assert_eq!(lu.bilan.comptes(), cc::Comptes { essais: 1, echecs: 1 });
        assert_eq!(cc::avec_bilan(n, &"d".repeat(64), |x: &mut cc::Bilan| x.comptes()), cc::Comptes { essais: 1, echecs: 1 }, "gardé pour la partie et sa table");
        let v = vue_prete(lu, false);
        assert_eq!((v.etat, v.illisibles_confirmees.clone(), v.entrees[1].illisible), ("pret", vec![2], true));
        // Une première relecture qui doit chercher les noms : « en recherche » tout de suite.
        b.noms_cherches = false;
        let vide = tempfile::tempdir().unwrap();
        let lu = lire_sous_verrou(&mut b, n, Some(vide.path()), Some("seb"), t0);
        assert!(lu.chercher && lu.en_recherche && cc::noms_en_recherche(n));
        cc::noms_recherche(n, false);
    }

    #[test]
    fn la_vue_sans_table_n_a_aucune_entree() {
        let v = TableCeVue::sans("ferme", Some(cc::FERME));
        assert!(v.entrees.is_empty() && !v.noms_fr && v.message.as_deref() == Some(cc::FERME));
        let j = serde_json::to_value(&v).unwrap();
        assert_eq!(j["etat"], "ferme");
    }
}
