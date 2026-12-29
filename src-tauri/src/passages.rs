//! Lot LU2b-4a (Seb 23/12) : la GARDE COMMUNE des passages automatiques des jeux offerts (Epic, GOG, PS Plus, et Luna
//! au lot LU2b-4b). « Jamais pendant un jeu ni dans Taodbox » : un passage PROGRAMMÉ (minuterie, ouverture du profil)
//! ne part pas, et sa fenêtre ne se montre jamais, quand l'un de ces repères dit que la personne joue.
//!
//! - les repères de Frogtend : partie suivie (menu en jeu), lancement en préparation (attente de la boutique comprise),
//!   émulateur ouvert seul, partie d'un serveur Minecraft, Taodbox (fenêtre principale en plein écran) ;
//! - un jeu lancé HORS de Frogtend (Steam, Epic directement…) : l'état « ne pas déranger » de Windows
//!   (`SHQueryUserNotificationState`), sans registre ni droits administrateur. Un jeu en FENÊTRE n'y est pas vu.
//!
//! Le motif rendu vient d'une LISTE FERMÉE (jamais un titre, un nom de jeu ou de compte) : il peut aller au journal.

/// Pourquoi un passage programmé attend (liste fermée).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occupation {
    /// Une partie suivie par Frogtend (le menu en jeu la tient).
    Partie,
    /// Un lancement se prépare (réglages d'émulateur, attente de la boutique).
    Lancement,
    /// Un émulateur ouvert seul.
    EmulateurSeul,
    /// La partie d'un serveur (Minecraft).
    Serveur,
    /// Taodbox est ouvert.
    Taodbox,
    /// Windows dit « ne pas déranger » : une application en plein écran (souvent un jeu lancé hors de Frogtend).
    PleinEcran,
}

/// Tous les codes possibles (l'interface a la même liste : test de forme).
pub const CODES_OCCUPATION: [&str; 6] = ["partie", "lancement", "emulateur_seul", "serveur", "taodbox", "plein_ecran"];

impl Occupation {
    /// Le code du motif (liste fermée, `CODES_OCCUPATION`).
    pub fn code(self) -> &'static str {
        match self {
            Occupation::Partie => "partie",
            Occupation::Lancement => "lancement",
            Occupation::EmulateurSeul => "emulateur_seul",
            Occupation::Serveur => "serveur",
            Occupation::Taodbox => "taodbox",
            Occupation::PleinEcran => "plein_ecran",
        }
    }
}

/// Les repères lus à l'instant (un booléen chacun : la garde reste pure et testable).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reperes {
    pub partie: bool,
    pub lancement: bool,
    pub emulateur_seul: bool,
    pub serveur: bool,
    pub taodbox: bool,
    pub plein_ecran: bool,
}

/// La garde commune (pure, testée) : le premier repère allumé, dans l'ordre du plus sûr au moins sûr, ou rien.
pub fn occupe_pour_un_passage(r: Reperes) -> Option<Occupation> {
    if r.partie {
        Some(Occupation::Partie)
    } else if r.lancement {
        Some(Occupation::Lancement)
    } else if r.emulateur_seul {
        Some(Occupation::EmulateurSeul)
    } else if r.serveur {
        Some(Occupation::Serveur)
    } else if r.taodbox {
        Some(Occupation::Taodbox)
    } else if r.plein_ecran {
        Some(Occupation::PleinEcran)
    } else {
        None
    }
}

/// Le début du motif d'un refus « reporté » (l'interface le reconnaît : `PREFIXE_REPORT` de gratuits.svelte.ts).
pub const PREFIXE_REPORT: &str = "passage-reporte:";

/// Le motif du refus d'un passage programmé (pur, testé) : le préfixe puis le code, rien d'autre.
pub fn motif_de_report(o: Occupation) -> String {
    format!("{PREFIXE_REPORT}{}", o.code())
}

/// Le code du motif « le profil a changé » (le passage de l'ancien profil n'est jamais fini pour le nouveau).
pub const MOTIF_AUTRE_PROFIL: &str = "profil";

/// Le code du motif « une fenêtre de cette boutique est déjà ouverte » (une page de connexion ouverte par un clic, ou
/// la page montrée d'un passage) : un passage programmé ne la ferme jamais, il attend.
pub const MOTIF_FENETRE_OUVERTE: &str = "fenetre_ouverte";

/// Les motifs « reporté » qui ne viennent pas de la garde (liste fermée, la même que `MOTIFS_REPORT` de l'interface).
pub const MOTIFS_REPORT_AUTRES: [&str; 2] = [MOTIF_AUTRE_PROFIL, MOTIF_FENETRE_OUVERTE];

/// Le refus d'une commande de passage quand le profil ouvert n'est plus celui qui l'a lancée (pur, testé) : en
/// programmé, un « reporté » reconnu par l'interface ; sur un clic, une phrase juste quel que soit le moment du
/// changement (l'interface ne la montre d'ailleurs pas à l'autre profil).
pub fn refus_profil(programme: bool) -> String {
    if programme {
        format!("{PREFIXE_REPORT}{MOTIF_AUTRE_PROFIL}")
    } else {
        "Le profil ouvert a changé : Frogtend s'est arrêté là.".into()
    }
}

/// Une fenêtre de la boutique existe déjà (pur, testé) : un clic la remplace (comportement d'avant), un passage
/// programmé n'y touche jamais et rend un « reporté » (la personne s'en sert peut-être pour se connecter).
pub fn garde_fenetre(programme: bool, fenetre_existe: bool) -> Result<(), String> {
    if programme && fenetre_existe {
        Err(format!("{PREFIXE_REPORT}{MOTIF_FENETRE_OUVERTE}"))
    } else {
        Ok(())
    }
}

/// La garde d'un passage PROGRAMMÉ (pure, testée) : un clic de la personne part toujours (elle est devant l'écran,
/// comportement d'avant LU2b-4), et les repères ne sont même pas lus ; en programmé, le premier repère allumé refuse.
pub fn garde_programme(programme: bool, reperes: impl FnOnce() -> Reperes) -> Result<(), Occupation> {
    if !programme {
        return Ok(());
    }
    match occupe_pour_un_passage(reperes()) {
        Some(o) => Err(o),
        None => Ok(()),
    }
}

/// Ce que devient une page de passage qui devrait se MONTRER (connexion, captcha, page à finir).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortPage {
    /// La personne finit dans la page (clic, ou programmé au bureau libre).
    Montrer,
    /// Le profil ouvert n'est plus celui du passage : la page (navigateur et compte de l'autre) est FERMÉE.
    FermerAutreProfil,
    /// Programmé, le compte demande une connexion : la page est fermée (jamais une page de connexion qui s'ouvre seule) ;
    /// l'interface le dit et suspend le passage jusqu'à une connexion repérée.
    FermerConnexion,
    /// Programmé pendant un jeu, Taodbox ou un plein écran : la page est fermée et le passage « reporté ».
    FermerOccupe(Occupation),
}

/// 0.281.0 (Epic, un clic qui tombe sur « Connexion ») : l'interface ouvre elle-même la VRAIE fenêtre de connexion ;
/// la page du jeu n'est donc pas montrée (elle se montrait puis se refermait 300 ms plus tard : elle clignotait). Pur,
/// testé : seule une page qui devait se montrer pour une connexion devient « fermée pour une connexion ».
pub fn connexion_ailleurs(sort: SortPage, connexion: bool, ailleurs: bool) -> SortPage {
    if connexion && ailleurs && sort == SortPage::Montrer {
        SortPage::FermerConnexion
    } else {
        sort
    }
}

/// Le sort de la page (pur, testé). Le profil d'abord (dans les deux modes), puis, en programmé seulement, la connexion,
/// puis la garde (lue en dernier, juste avant le `show()`).
/// Ce que rend la commande selon le sort de sa page (pur, testé) : montrée, ou fermée pour une connexion en programmé
/// (l'interface suspend le passage) → Ok ; fermée pour un autre profil ou une occupation → un refus.
pub fn refus_de_la_page(sort: SortPage, programme: bool) -> Result<(), String> {
    match sort {
        SortPage::Montrer | SortPage::FermerConnexion => Ok(()),
        SortPage::FermerAutreProfil => Err(refus_profil(programme)),
        SortPage::FermerOccupe(o) => Err(motif_de_report(o)),
    }
}

pub fn sort_de_la_page(programme: bool, lanceur: &str, ouvert: Option<&str>, connexion: bool, reperes: impl FnOnce() -> Reperes) -> SortPage {
    if ouvert != Some(lanceur) {
        return SortPage::FermerAutreProfil;
    }
    if !programme {
        // 0.287.0 (Seb 29/12 : les boutiques au canapé) : un clic donné DANS Taodbox ne montre jamais une page de
        // boutique (connexion, captcha, page à finir : clavier et souris) ; elle est fermée, l'interface dit de finir
        // au bureau. Une partie ne compte pas : un clic vient toujours du bureau ou de Taodbox. Une CONNEXION demandée
        // rend son bilan (FermerConnexion) : l'interface note le compte déconnecté et dit de se connecter au bureau.
        return match (reperes().taodbox, connexion) {
            (false, _) => SortPage::Montrer,
            (true, true) => SortPage::FermerConnexion,
            (true, false) => SortPage::FermerOccupe(Occupation::Taodbox),
        };
    }
    if connexion {
        return SortPage::FermerConnexion;
    }
    match occupe_pour_un_passage(reperes()) {
        Some(o) => SortPage::FermerOccupe(o),
        None => SortPage::Montrer,
    }
}

// ───────────────────────────── L'état « ne pas déranger » de Windows ─────────────────────────────

/// La source de l'état de notification de Windows (un faux dans les tests). `None` : illisible (erreur de l'API,
/// autre système).
pub trait EtatNotifications {
    fn lire(&self) -> Option<i32>;
}

/// Les valeurs de `QUERY_USER_NOTIFICATION_STATE` (shellapi.h ; doc Microsoft, page « QUERY_USER_NOTIFICATION_STATE »).
pub mod quns {
    /// Écran de veille, session verrouillée, ou session d'un autre utilisateur (changement rapide d'utilisateur).
    pub const NOT_PRESENT: i32 = 1;
    /// « A full-screen application is running or Presentation Settings are applied. »
    pub const BUSY: i32 = 2;
    /// « A full-screen (exclusive mode) Direct3D application is running. »
    pub const RUNNING_D3D_FULL_SCREEN: i32 = 3;
    /// « The user has activated Windows presentation settings to block notifications and pop-up messages. »
    pub const PRESENTATION_MODE: i32 = 4;
    /// « None of the other states are found, notifications can be freely sent. »
    pub const ACCEPTS_NOTIFICATIONS: i32 = 5;
    /// La première heure après la première connexion d'un compte (ou après une mise à jour de Windows).
    pub const QUIET_TIME: i32 = 6;
    /// « A Windows Store app is running. » (Windows 8 et plus.)
    pub const APP: i32 = 7;
}

/// Windows dit-il « ne pas déranger » (pur, testé) ?
/// - OCCUPÉ : `BUSY` (application en plein écran, y compris un jeu en « fenêtre sans bordure » qui couvre l'écran),
///   `RUNNING_D3D_FULL_SCREEN` (jeu Direct3D en plein écran exclusif), `PRESENTATION_MODE` (la personne a demandé à ne
///   pas être dérangée), et `APP` : une application du Microsoft Store au premier plan — un jeu du Game Pass ou du
///   Store s'y déclare ; prudence : attendre 30 min coûte peu, une fenêtre par-dessus un jeu coûte cher.
/// - LIBRE : `ACCEPTS_NOTIFICATIONS` (rien de tout cela) ; `QUIET_TIME` (seulement la première heure d'un compte neuf ou
///   après une mise à jour : la doc dit que les états bloquants passent AVANT lui, donc un jeu en plein écran rend
///   `BUSY` et non `QUIET_TIME`) ; `NOT_PRESENT` (écran verrouillé ou de veille : personne ne joue, un passage caché ne
///   dérange personne) ; toute valeur inconnue, et une ERREUR de l'API (illisible) : jamais bloquer pour toujours sur
///   un doute, les repères de Frogtend restent juges.
pub fn plein_ecran_selon(etat: Option<i32>) -> bool {
    matches!(etat, Some(quns::BUSY | quns::RUNNING_D3D_FULL_SCREEN | quns::PRESENTATION_MODE | quns::APP))
}

/// La vraie source : `SHQueryUserNotificationState` (shell32, aucun droit administrateur, aucun registre).
pub struct NotificationsWindows;

impl EtatNotifications for NotificationsWindows {
    #[cfg(windows)]
    fn lire(&self) -> Option<i32> {
        // Une erreur (HRESULT) se lit « illisible », jamais un plantage.
        unsafe { windows::Win32::UI::Shell::SHQueryUserNotificationState() }.ok().map(|e| e.0)
    }
    #[cfg(not(windows))]
    fn lire(&self) -> Option<i32> {
        None
    }
}

/// Le repère « plein écran » lu à la source donnée.
pub fn plein_ecran(source: &dyn EtatNotifications) -> bool {
    plein_ecran_selon(source.lire())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seul(f: impl Fn(&mut Reperes)) -> Reperes {
        let mut r = Reperes::default();
        f(&mut r);
        r
    }

    #[test]
    fn rien_d_allume_rien_d_occupe() {
        assert_eq!(occupe_pour_un_passage(Reperes::default()), None);
    }

    #[test]
    fn chaque_repere_seul_rend_son_motif() {
        assert_eq!(occupe_pour_un_passage(seul(|r| r.partie = true)), Some(Occupation::Partie));
        assert_eq!(occupe_pour_un_passage(seul(|r| r.lancement = true)), Some(Occupation::Lancement));
        assert_eq!(occupe_pour_un_passage(seul(|r| r.emulateur_seul = true)), Some(Occupation::EmulateurSeul));
        assert_eq!(occupe_pour_un_passage(seul(|r| r.serveur = true)), Some(Occupation::Serveur));
        assert_eq!(occupe_pour_un_passage(seul(|r| r.taodbox = true)), Some(Occupation::Taodbox));
        assert_eq!(occupe_pour_un_passage(seul(|r| r.plein_ecran = true)), Some(Occupation::PleinEcran));
    }

    #[test]
    fn la_partie_passe_avant_le_reste() {
        let tout = Reperes { partie: true, lancement: true, emulateur_seul: true, serveur: true, taodbox: true, plein_ecran: true };
        assert_eq!(occupe_pour_un_passage(tout), Some(Occupation::Partie));
        // Taodbox (plein écran de Frogtend lui-même) se dit Taodbox, pas « plein écran ».
        assert_eq!(occupe_pour_un_passage(seul(|r| {
            r.taodbox = true;
            r.plein_ecran = true;
        })), Some(Occupation::Taodbox));
    }

    #[test]
    fn les_codes_forment_une_liste_fermee() {
        let tous = [Occupation::Partie, Occupation::Lancement, Occupation::EmulateurSeul, Occupation::Serveur, Occupation::Taodbox, Occupation::PleinEcran];
        let codes: Vec<&str> = tous.iter().map(|o| o.code()).collect();
        assert_eq!(codes, CODES_OCCUPATION.to_vec());
        for c in codes {
            assert!(c.chars().all(|x| x.is_ascii_lowercase() || x == '_'), "{c}");
        }
        assert_eq!(motif_de_report(Occupation::Taodbox), "passage-reporte:taodbox");
    }

    #[test]
    fn l_interface_connait_les_memes_codes_et_le_meme_prefixe() {
        let ts = include_str!("../../src/lib/boutiques/gratuits.svelte.ts").replace("\r\n", "\n");
        assert!(ts.contains(&format!("export const PREFIXE_REPORT = '{PREFIXE_REPORT}';")), "PREFIXE_REPORT");
        let ligne = ts.lines().find(|l| l.starts_with("export const CODES_OCCUPE = [")).expect("CODES_OCCUPE de l'interface");
        let attendue = format!("export const CODES_OCCUPE = [{}] as const;", CODES_OCCUPATION.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", "));
        assert_eq!(ligne, attendue);
        let ligne = ts.lines().find(|l| l.starts_with("export const MOTIFS_REPORT_AUTRES = [")).expect("MOTIFS_REPORT_AUTRES de l'interface");
        let attendue = format!("export const MOTIFS_REPORT_AUTRES = [{}] as const;", MOTIFS_REPORT_AUTRES.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", "));
        assert_eq!(ligne, attendue);
    }

    fn partie() -> Reperes {
        seul(|r| r.partie = true)
    }

    #[test]
    fn un_clic_part_toujours_sans_lire_les_reperes() {
        let lu = std::cell::Cell::new(false);
        assert_eq!(garde_programme(false, || {
            lu.set(true);
            partie()
        }), Ok(()));
        assert!(!lu.get(), "un clic ne lit aucun repère");
    }

    #[test]
    fn un_passage_programme_attend_au_premier_repere() {
        assert_eq!(garde_programme(true, Reperes::default), Ok(()));
        assert_eq!(garde_programme(true, partie), Err(Occupation::Partie));
        assert_eq!(garde_programme(true, || seul(|r| r.taodbox = true)), Err(Occupation::Taodbox));
        assert_eq!(garde_programme(true, || seul(|r| r.plein_ecran = true)), Err(Occupation::PleinEcran));
    }

    #[test]
    fn le_refus_de_profil_change() {
        assert_eq!(refus_profil(true), "passage-reporte:profil");
        assert!(!refus_profil(false).starts_with(PREFIXE_REPORT));
        assert!(refus_profil(false).contains("profil"));
        // M8 : jamais « rien n'a été fait » (faux quand le changement arrive après le travail).
        assert!(!refus_profil(false).contains("rien n'a été fait"));
    }

    #[test]
    fn une_fenetre_deja_ouverte_n_est_jamais_fermee_par_un_passage_programme() {
        assert_eq!(garde_fenetre(true, true), Err("passage-reporte:fenetre_ouverte".to_string()));
        assert_eq!(garde_fenetre(true, false), Ok(()));
        assert_eq!(garde_fenetre(false, true), Ok(()));
        assert_eq!(garde_fenetre(false, false), Ok(()));
    }

    #[test]
    fn une_connexion_ouverte_ailleurs_ne_montre_pas_la_page() {
        assert_eq!(connexion_ailleurs(SortPage::Montrer, true, true), SortPage::FermerConnexion);
        assert_eq!(connexion_ailleurs(SortPage::Montrer, true, false), SortPage::Montrer, "GOG, PS Plus : la page se montre");
        assert_eq!(connexion_ailleurs(SortPage::Montrer, false, true), SortPage::Montrer, "un captcha se montre toujours");
        assert_eq!(connexion_ailleurs(SortPage::FermerAutreProfil, true, true), SortPage::FermerAutreProfil);
        assert_eq!(connexion_ailleurs(SortPage::FermerOccupe(Occupation::Partie), true, true), SortPage::FermerOccupe(Occupation::Partie));
        assert_eq!(refus_de_la_page(connexion_ailleurs(SortPage::Montrer, true, true), false), Ok(()), "un clic : rien de refusé");
    }

    #[test]
    fn la_commande_rend_selon_le_sort_de_la_page() {
        assert_eq!(refus_de_la_page(SortPage::Montrer, true), Ok(()));
        assert_eq!(refus_de_la_page(SortPage::Montrer, false), Ok(()));
        assert_eq!(refus_de_la_page(SortPage::FermerConnexion, true), Ok(()));
        assert_eq!(refus_de_la_page(SortPage::FermerAutreProfil, true), Err("passage-reporte:profil".to_string()));
        assert_eq!(refus_de_la_page(SortPage::FermerAutreProfil, false), Err(refus_profil(false)));
        assert_eq!(refus_de_la_page(SortPage::FermerOccupe(Occupation::PleinEcran), true), Err("passage-reporte:plein_ecran".to_string()));
    }

    #[test]
    fn une_page_n_est_jamais_montree_a_un_autre_profil() {
        for programme in [false, true] {
            assert_eq!(sort_de_la_page(programme, "seb", Some("flip"), false, Reperes::default), SortPage::FermerAutreProfil);
            assert_eq!(sort_de_la_page(programme, "seb", None, false, Reperes::default), SortPage::FermerAutreProfil);
            assert_eq!(sort_de_la_page(programme, "seb", Some("flip"), true, partie), SortPage::FermerAutreProfil);
        }
    }

    #[test]
    fn le_sort_de_la_page_selon_le_mode() {
        // Un clic : la page se montre, même pendant une partie, même pour une connexion (la personne l'a demandé).
        assert_eq!(sort_de_la_page(false, "seb", Some("seb"), true, partie), SortPage::Montrer);
        assert_eq!(sort_de_la_page(false, "seb", Some("seb"), false, partie), SortPage::Montrer);
        // 0.287.0 : un clic dans Taodbox : la page n'est jamais montrée ; une connexion rend son bilan (fermée), le reste
        // un refus « taodbox ».
        let canape = || Reperes { taodbox: true, ..Reperes::default() };
        assert_eq!(sort_de_la_page(false, "seb", Some("seb"), true, canape), SortPage::FermerConnexion);
        assert_eq!(refus_de_la_page(sort_de_la_page(false, "seb", Some("seb"), true, canape), false), Ok(()));
        assert_eq!(sort_de_la_page(false, "seb", Some("seb"), false, canape), SortPage::FermerOccupe(Occupation::Taodbox));
        assert_eq!(refus_de_la_page(sort_de_la_page(false, "seb", Some("seb"), false, canape), false), Err("passage-reporte:taodbox".to_string()));
        assert_eq!(sort_de_la_page(false, "seb", Some("flip"), false, canape), SortPage::FermerAutreProfil);
        assert_eq!(connexion_ailleurs(SortPage::FermerOccupe(Occupation::Taodbox), true, true), SortPage::FermerOccupe(Occupation::Taodbox));
        // Programmé : jamais une page de connexion, jamais pendant une partie.
        assert_eq!(sort_de_la_page(true, "seb", Some("seb"), true, Reperes::default), SortPage::FermerConnexion);
        assert_eq!(sort_de_la_page(true, "seb", Some("seb"), false, partie), SortPage::FermerOccupe(Occupation::Partie));
        assert_eq!(sort_de_la_page(true, "seb", Some("seb"), false, Reperes::default), SortPage::Montrer);
    }

    #[test]
    fn les_etats_de_windows_qui_bloquent() {
        assert!(plein_ecran_selon(Some(quns::BUSY)));
        assert!(plein_ecran_selon(Some(quns::RUNNING_D3D_FULL_SCREEN)));
        assert!(plein_ecran_selon(Some(quns::PRESENTATION_MODE)));
        assert!(plein_ecran_selon(Some(quns::APP)));
        assert!(!plein_ecran_selon(Some(quns::ACCEPTS_NOTIFICATIONS)));
        assert!(!plein_ecran_selon(Some(quns::QUIET_TIME)));
        assert!(!plein_ecran_selon(Some(quns::NOT_PRESENT)));
        assert!(!plein_ecran_selon(Some(0)));
        assert!(!plein_ecran_selon(Some(99)));
        assert!(!plein_ecran_selon(None), "une erreur de l'API n'est jamais « occupé »");
    }

    /// Les valeurs reprises de la doc sont celles de la caisse `windows` (aucune faute de recopie).
    #[cfg(windows)]
    #[test]
    fn les_valeurs_sont_celles_de_windows() {
        use windows::Win32::UI::Shell as s;
        assert_eq!(quns::NOT_PRESENT, s::QUNS_NOT_PRESENT.0);
        assert_eq!(quns::BUSY, s::QUNS_BUSY.0);
        assert_eq!(quns::RUNNING_D3D_FULL_SCREEN, s::QUNS_RUNNING_D3D_FULL_SCREEN.0);
        assert_eq!(quns::PRESENTATION_MODE, s::QUNS_PRESENTATION_MODE.0);
        assert_eq!(quns::ACCEPTS_NOTIFICATIONS, s::QUNS_ACCEPTS_NOTIFICATIONS.0);
        assert_eq!(quns::QUIET_TIME, s::QUNS_QUIET_TIME.0);
        assert_eq!(quns::APP, s::QUNS_APP.0);
    }

    struct Faux(Option<i32>);
    impl EtatNotifications for Faux {
        fn lire(&self) -> Option<i32> {
            self.0
        }
    }

    #[test]
    fn la_source_est_lue_par_le_trait() {
        assert!(plein_ecran(&Faux(Some(quns::BUSY))));
        assert!(!plein_ecran(&Faux(Some(quns::ACCEPTS_NOTIFICATIONS))));
        assert!(!plein_ecran(&Faux(None)));
    }

    /// La vraie API répond sans planter (quelle que soit la valeur : la machine de test peut être en plein écran).
    #[cfg(windows)]
    #[test]
    fn la_vraie_api_ne_plante_pas() {
        let _ = NotificationsWindows.lire();
        let _ = plein_ecran(&NotificationsWindows);
    }
}
