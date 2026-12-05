//! Le SUIVI d'une installation faite par le lanceur d'une boutique (Epic Games, Steam), demandé par Seb le 05/12 :
//! « ⬇ Installer » ouvre l'installation dans le lanceur ; Frogtend en montre la progression, puis le jeu passe en
//! « ▶ Jouer » tout seul à la fin.
//!
//! LECTURE SEULE des fichiers d'Epic et de Steam : rien n'y est jamais écrit, renommé ni supprimé ; chaque fichier lu
//! est plafonné en taille ; la taille d'un dossier se mesure par ses MÉTADONNÉES (jamais un fichier ouvert).
//!
//! Ce que disent les lanceurs (relevés réels chez Seb, 05/12) :
//! - Epic : pendant une installation, `<données Epic>\Manifests\Pending\<x>.item` (JSON, même forme que les manifestes
//!   installés) avec `AppName`, `DisplayName`, `InstallSize` (taille finale), `InstallLocation`, `bIsIncompleteInstall:
//!   true`. Le dossier grossit (d'abord dans `.egstore\bps`). À la fin, le manifeste complet apparaît dans `Manifests`.
//!   Des fiches Pending ANCIENNES et abandonnées existent : jamais de suivi montré tant que le dossier n'a pas grossi.
//!   La progression est une ESTIMATION (taille du dossier / taille finale), plafonnée à 99 %.
//! - Steam : `<bibliothèque>\steamapps\appmanifest_<appid>.acf` (`StateFlags`, `BytesToDownload`, `BytesDownloaded`) :
//!   un vrai pourcentage ; fini quand le jeu est prêt (`StateFlags` 4) et les deux compteurs égaux.

use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Les boutiques dont l'installation se suit.
pub const BOUTIQUES_SUIVIES: [&str; 2] = ["epic", "steam"];

/// Le plafond de lecture d'un manifeste Epic (`.item`) : 4 Mo, comme `boutiques::installes_epic`.
const PLAFOND_ITEM: u64 = 4 * 1024 * 1024;
/// Le plafond de lecture d'un `appmanifest_<appid>.acf` : 1 Mo, comme `boutiques::installes_steam_dossiers`.
const PLAFOND_ACF: u64 = 1024 * 1024;

/// Sans croissance depuis ce temps : « ⏸ L'installation ne bouge plus depuis une minute ».
pub const ARRET_APRES: u64 = 60;
/// Après un clic sur « ⬇ Installer », le lanceur a ce temps pour commencer (la personne lit la licence, choisit le
/// dossier ; l'installation peut attendre dans la file du lanceur) ; sinon le suivi s'arrête sans bruit.
pub const DELAI_DEMARRAGE: u64 = 600;
/// Une installation à l'arrêt n'est plus relue qu'à ce rythme (secondes).
pub const RELECTURE_A_L_ARRET: u64 = 60;
/// Les dossiers des lanceurs (registre, bibliothèques Steam) ne sont relus qu'à ce rythme.
pub const SOURCES_VALABLES: Duration = Duration::from_secs(60);
/// Au démarrage de Frogtend, une installation trouvée doit grossir dans ce délai pour être suivie.
pub const DELAI_CONFIRMATION: u64 = 20;
/// Une installation suivie dont plus rien ne se lit (fiche retirée : annulée dans le lanceur) est oubliée après ce temps.
pub const DELAI_DISPARITION: u64 = 15;

/// Le rythme normal de relecture, et le rythme lent quand un parcours de dossier a dépassé une seconde.
pub const RYTHME: Duration = Duration::from_secs(5);
pub const RYTHME_LENT: Duration = Duration::from_secs(15);
/// Un parcours de dossier plus long que ceci fait passer au rythme lent.
pub const PARCOURS_LENT: Duration = Duration::from_secs(1);
/// Un parcours ne dure jamais plus que ceci (un dossier d'installation douteux, un disque très lent) : abandonné.
pub const PARCOURS_MAX: Duration = Duration::from_secs(5);

/// La clé d'une installation suivie : « epic:<AppName> », « steam:<appid> » (la clé de la carte perd son préfixe
/// « epic_ » / « steam_ »). `None` : boutique non suivie, ou clé douteuse.
pub fn cle_suivi(boutique: &str, cle: &str) -> Option<String> {
    let cle = cle.strip_prefix(&format!("{boutique}_")).unwrap_or(cle);
    let sure = match boutique {
        "epic" => crate::boutiques::id_epic_sur(cle),
        "steam" => !cle.is_empty() && cle.len() <= 12 && cle.bytes().all(|b| b.is_ascii_digit()),
        _ => false,
    };
    sure.then(|| format!("{boutique}:{cle}"))
}

/// L'adresse FIXE qui ramène le lanceur au premier plan pendant une installation (« Voir dans Epic Games / Steam ») :
/// jamais une adresse qui relance l'installation. Epic : sa bibliothèque (`com.epicgames.launcher://store/library`,
/// forme reprise de Playnite, EpicLauncher.cs) ; Steam : ses téléchargements (`steam://open/downloads`, Valve Developer
/// Community « Steam browser protocol »).
pub fn adresse_voir(boutique: &str) -> Option<&'static str> {
    match boutique {
        "epic" => Some("com.epicgames.launcher://store/library"),
        "steam" => Some("steam://open/downloads"),
        _ => None,
    }
}

/// Une fiche « en cours » d'Epic (`Manifests\Pending\<x>.item`).
#[derive(Debug, Clone, PartialEq)]
pub struct PendingEpic {
    pub app: String,
    pub nom: String,
    /// La taille FINALE annoncée (`InstallSize`).
    pub taille_finale: u64,
    pub dossier: PathBuf,
}

/// Lit une fiche Pending d'Epic : seulement une installation INCOMPLÈTE (`bIsIncompleteInstall: true`), avec un AppName
/// sûr, une taille finale et un dossier absolu. Un DLC (`MainGameAppName` différent) n'est pas suivi.
pub fn lire_pending_epic(texte: &str) -> Option<PendingEpic> {
    let v: Value = serde_json::from_str(texte).ok()?;
    let app = v["AppName"].as_str().filter(|a| crate::boutiques::id_epic_sur(a))?;
    if v["bIsIncompleteInstall"].as_bool() != Some(true) || v["MainGameAppName"].as_str().is_some_and(|m| !m.is_empty() && m != app) {
        return None;
    }
    let taille_finale = v["InstallSize"].as_u64().filter(|t| *t > 0)?;
    let dossier = PathBuf::from(v["InstallLocation"].as_str().map(str::trim).filter(|d| !d.is_empty())?);
    if !dossier_parcourable(&dossier) {
        return None;
    }
    Some(PendingEpic {
        app: app.to_string(),
        nom: v["DisplayName"].as_str().map(str::trim).filter(|n| !n.is_empty()).unwrap_or(app).to_string(),
        taille_finale,
        dossier,
    })
}

/// Un dossier d'installation qu'on peut mesurer : absolu, sur un disque de ce PC (jamais un partage réseau `\\…`), et
/// jamais un dossier du système (racine d'un disque, Windows, Program Files lui-même, dossiers de base de l'utilisateur :
/// la règle des dossiers de Frogtend, `garde::dossier_systeme`).
pub fn dossier_parcourable(d: &Path) -> bool {
    let t = d.to_string_lossy();
    d.is_absolute() && !t.starts_with(r"\\") && !t.starts_with("//") && !crate::garde::dossier_systeme(d)
}

/// Les fiches Pending d'Epic du dossier `pending` (fichiers `.item` de 4 Mo au plus), par AppName.
pub fn pendings_epic(pending: &Path) -> BTreeMap<String, PendingEpic> {
    std::fs::read_dir(pending)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("item")) && e.metadata().is_ok_and(|m| m.is_file() && m.len() <= PLAFOND_ITEM))
        .filter_map(|e| std::fs::read(e.path()).ok().and_then(|o| lire_pending_epic(&String::from_utf8_lossy(&o))))
        .map(|p| (p.app.clone(), p))
        .collect()
}

/// Ce qu'un `appmanifest_<appid>.acf` dit d'une installation Steam.
#[derive(Debug, Clone, PartialEq)]
pub struct AcfSteam {
    pub appid: String,
    pub nom: Option<String>,
    pub etat: u64,
    /// `BytesToDownload` (0 s'il manque).
    pub a_telecharger: u64,
    /// `BytesDownloaded` (0 s'il manque).
    pub telecharge: u64,
    /// `installdir` (UN nom, sous `steamapps\common`).
    pub installdir: String,
    /// Le dossier `<bibliothèque>\steamapps\common\<installdir>` existe, `installdir` étant un nom sûr (rempli par
    /// `acfs_steam`, qui connaît la bibliothèque ; faux à la simple lecture du texte).
    pub dossier_present: bool,
}

impl AcfSteam {
    /// L'installation est finie : jeu prêt, tout reçu, ET son dossier présent — le même critère que
    /// `boutiques::installes_steam_dossiers` (sinon la carte passerait « installée » sans que la relecture la voie).
    pub fn fini(&self) -> bool {
        crate::boutiques::steam_pret(self.etat) && self.telecharge >= self.a_telecharger && self.dossier_present
    }
}

/// Lit un manifeste Steam (texte de Valve : `"clé"  "valeur"`), compteurs d'octets compris.
pub fn lire_acf(texte: &str) -> Option<AcfSteam> {
    let m = crate::boutiques::lire_manifeste_steam(texte)?;
    let nombre = |cle: &str| {
        texte
            .lines()
            .find_map(|l| {
                let p: Vec<&str> = l.split('"').collect();
                (p.len() >= 4 && p[1].eq_ignore_ascii_case(cle)).then(|| p[3].trim().parse::<u64>().ok())
            })
            .flatten()
            .unwrap_or(0)
    };
    Some(AcfSteam {
        appid: m.appid,
        nom: m.nom,
        etat: m.etat,
        a_telecharger: nombre("BytesToDownload"),
        telecharge: nombre("BytesDownloaded"),
        installdir: m.installdir,
        dossier_present: false,
    })
}

/// Les manifestes Steam des jeux `appids`, dans toutes les `bibliotheques` (un seul parcours de `steamapps` chacune ;
/// 1 Mo au plus par manifeste). Deux bibliothèques pour un même jeu : une installation FINIE l'emporte (un manifeste
/// « en cours » abandonné dans l'autre bibliothèque ne la cache jamais) ; sinon la première lue.
pub fn acfs_steam(bibliotheques: &[PathBuf], appids: &BTreeSet<String>) -> BTreeMap<String, AcfSteam> {
    let mut l: BTreeMap<String, AcfSteam> = BTreeMap::new();
    if appids.is_empty() {
        return l;
    }
    for b in bibliotheques {
        let Ok(entrees) = std::fs::read_dir(b.join("steamapps")) else { continue };
        for e in entrees.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let Some(appid) = n.strip_prefix("appmanifest_").and_then(|x| x.strip_suffix(".acf")) else { continue };
            if !appids.contains(appid) || !e.metadata().is_ok_and(|m| m.is_file() && m.len() <= PLAFOND_ACF) {
                continue;
            }
            let Some(mut a) = std::fs::read(e.path()).ok().and_then(|o| lire_acf(&String::from_utf8_lossy(&o))) else { continue };
            if a.appid != appid {
                continue;
            }
            a.dossier_present = crate::jeux_pc::nom_de_fichier_sur(&a.installdir).is_ok() && b.join("steamapps").join("common").join(&a.installdir).is_dir();
            if l.get(appid).is_none_or(|deja| !deja.fini() && a.fini()) {
                l.insert(appid.to_string(), a);
            }
        }
    }
    l
}

/// La taille d'un dossier, tout compris (sous-dossiers, `.egstore`), par ses MÉTADONNÉES : aucun fichier n'est ouvert,
/// aucun lien ni jonction n'est suivi. `None` : dossier absent, ou parcours plus long que `limite` (abandonné).
pub fn taille_dossier(dossier: &Path, limite: Duration) -> Option<u64> {
    let debut = Instant::now();
    if !std::fs::symlink_metadata(dossier).is_ok_and(|m| m.is_dir()) {
        return None;
    }
    let mut total = 0u64;
    let mut a_voir = vec![dossier.to_path_buf()];
    while let Some(d) = a_voir.pop() {
        let Ok(entrees) = std::fs::read_dir(&d) else { continue };
        for e in entrees.flatten() {
            if debut.elapsed() > limite {
                return None;
            }
            // `file_type` / `metadata` d'une entrée ne suivent pas les liens.
            let Ok(t) = e.file_type() else { continue };
            if t.is_symlink() {
                continue;
            }
            if t.is_dir() {
                a_voir.push(e.path());
            } else if let Ok(m) = e.metadata() {
                total = total.saturating_add(m.len());
            }
        }
    }
    Some(total)
}

/// LE calcul du pourcentage (un seul pour tout le lot) : arrondi vers le bas, et jamais plus de 99 % tant que
/// l'installation n'est pas vue finie (Epic peut pré-allouer ses fichiers ; Steam a encore sa mise en place).
pub fn pourcentage(fait: u64, total: u64) -> u8 {
    if total == 0 {
        return 0;
    }
    ((fait as u128 * 100 / total as u128).min(99)) as u8
}

/// Ce qu'une relecture a lu pour une installation (sa fiche en cours est là).
#[derive(Debug, Clone, PartialEq)]
pub struct Mesure {
    pub titre: String,
    /// `None` : la fiche est là mais la mesure a été abandonnée (dossier trop long à parcourir) — l'installation n'est
    /// jamais oubliée pour autant, la dernière mesure est gardée.
    pub fait: Option<u64>,
    pub total: u64,
    /// Epic : taille du dossier / taille finale (une estimation) ; Steam : ses compteurs (un vrai pourcentage).
    pub estimation: bool,
}

/// Une installation suivie (état interne du suivi).
#[derive(Debug, Clone, PartialEq)]
pub struct Entree {
    pub boutique: String,
    pub cle: String,
    pub titre: String,
    /// L'heure du clic sur « ⬇ Installer » ; `None` : trouvée au démarrage de Frogtend.
    pub demande: Option<u64>,
    /// L'heure où le suivi a commencé.
    pub debut: u64,
    /// Le dernier « fait » mesuré.
    pub derniere: Option<u64>,
    pub total: u64,
    pub estimation: bool,
    /// L'heure de la dernière croissance (ou de la première mesure).
    pub change_le: u64,
    /// L'installation a été vue progresser (ou, pour Steam après un clic, ses compteurs sont là) : elle est montrée.
    pub confirme: bool,
    /// Depuis quand plus rien ne se lit (fiche retirée), s'il le faut.
    pub absente_depuis: Option<u64>,
    /// L'heure de la dernière relecture de cette installation.
    pub relue_le: u64,
    /// La dernière mesure a été abandonnée (fiche présente, dossier trop long à parcourir) : jamais « à l'arrêt » sur
    /// cette seule raison.
    pub inconnue: bool,
}

impl Entree {
    pub fn nouvelle(boutique: &str, cle: &str, titre: &str, demande: Option<u64>, maintenant: u64) -> Entree {
        Entree {
            boutique: boutique.into(),
            cle: cle.into(),
            titre: titre.into(),
            demande,
            debut: maintenant,
            derniere: None,
            total: 0,
            estimation: boutique == "epic",
            change_le: maintenant,
            confirme: false,
            absente_depuis: None,
            relue_le: maintenant,
            inconnue: false,
        }
    }

    /// Montrée et sans croissance depuis une minute (une mesure abandonnée ne compte pas comme un arrêt).
    pub fn a_l_arret(&self, maintenant: u64) -> bool {
        self.confirme && !self.inconnue && maintenant.saturating_sub(self.change_le) >= ARRET_APRES
    }
}

/// Ce que devient une installation suivie après une relecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issue {
    /// Toujours suivie.
    Suivie,
    /// Le lanceur a fini : le jeu est installé (« ✅ … est installé : ▶ Jouer. »).
    Finie,
    /// Plus rien à suivre (le lanceur n'a rien commencé, une fiche ancienne qui ne grossit pas, une installation
    /// annulée) : oubliée SANS bruit, le bouton redevient « ⬇ Installer ».
    Oubliee,
}

/// Fait avancer une installation suivie d'après une relecture (pur, testé) : `mesure` (fiche en cours lue, ou rien),
/// `finie` (le lanceur la voit installée).
pub fn avancer(e: &mut Entree, mesure: Option<&Mesure>, finie: bool, maintenant: u64) -> Issue {
    e.relue_le = maintenant;
    if finie {
        // Une installation trouvée au démarrage et jamais vue progresser : rien à annoncer.
        return if e.confirme || e.demande.is_some() { Issue::Finie } else { Issue::Oubliee };
    }
    let Some(m) = mesure else {
        if e.confirme {
            let depuis = *e.absente_depuis.get_or_insert(maintenant);
            return if maintenant.saturating_sub(depuis) >= DELAI_DISPARITION { Issue::Oubliee } else { Issue::Suivie };
        }
        return match e.demande {
            Some(d) if maintenant.saturating_sub(d) < DELAI_DEMARRAGE => Issue::Suivie,
            _ => Issue::Oubliee,
        };
    };
    e.absente_depuis = None;
    if !m.titre.is_empty() {
        e.titre = m.titre.clone();
    }
    e.total = m.total;
    e.estimation = m.estimation;
    e.inconnue = m.fait.is_none();
    if let Some(fait) = m.fait {
        match e.derniere {
            Some(d) if fait > d => {
                e.confirme = true;
                e.change_le = maintenant;
            }
            Some(_) => {}
            None => e.change_le = maintenant,
        }
        e.derniere = Some(fait);
    }
    // Steam après un clic : ses compteurs sont un vrai suivi, montré tout de suite (0 % compris). Epic, et tout ce qui
    // est trouvé au démarrage : seulement après une croissance (une fiche ancienne et abandonnée ne grossit pas).
    if e.boutique == "steam" && e.demande.is_some() && e.derniere.is_some() {
        e.confirme = true;
    }
    if !e.confirme {
        let (depuis, delai) = match e.demande {
            Some(d) => (d, DELAI_DEMARRAGE),
            None => (e.debut, DELAI_CONFIRMATION),
        };
        if maintenant.saturating_sub(depuis) >= delai {
            return Issue::Oubliee;
        }
    }
    Issue::Suivie
}

/// Une installation montrée à l'interface.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct InstallationBoutique {
    pub boutique: String,
    /// La clé sans préfixe (AppName Epic, appid Steam).
    pub cle: String,
    pub titre: String,
    pub fait: u64,
    pub total: u64,
    pub pourcent: u8,
    pub estimation: bool,
    /// Aucune croissance depuis une minute.
    pub arret: bool,
    /// Cliquée, mais le lanceur n'a encore rien commencé de visible (sa fenêtre d'installation attend la personne) :
    /// pas de pourcentage, et un 2e clic ramène le lanceur, jamais une 2e installation.
    pub attente: bool,
}

/// Ce que l'interface montre d'une installation suivie (pur, testé) : confirmée, son avancement ; cliquée et pas encore
/// confirmée, « en attente » ; trouvée au démarrage et pas confirmée, rien.
pub fn vue(e: &Entree, maintenant: u64) -> Option<InstallationBoutique> {
    if !e.confirme && e.demande.is_none() {
        return None;
    }
    let fait = if e.confirme { e.derniere.unwrap_or(0) } else { 0 };
    Some(InstallationBoutique {
        boutique: e.boutique.clone(),
        cle: e.cle.clone(),
        titre: e.titre.clone(),
        fait,
        total: if e.confirme { e.total } else { 0 },
        pourcent: if e.confirme { pourcentage(fait, e.total) } else { 0 },
        estimation: e.estimation,
        arret: e.a_l_arret(maintenant),
        attente: !e.confirme,
    })
}

/// Une installation finie, annoncée une fois.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct InstallationFinie {
    pub boutique: String,
    pub cle: String,
    pub titre: String,
}

/// L'événement `installations-boutiques` : les installations montrées, et celles qui viennent de finir.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct EtatInstallations {
    pub en_cours: Vec<InstallationBoutique>,
    pub finies: Vec<InstallationFinie>,
}

/// Où lire : les dossiers des lanceurs (injectés : les tests ne lisent jamais ceux du PC).
#[derive(Debug, Clone, Default)]
pub struct Sources {
    /// `<données Epic>/Manifests` (les fiches Pending sont dans son sous-dossier `Pending`).
    pub manifestes_epic: Option<PathBuf>,
    /// Le repli `LauncherInstalled.dat` d'Epic (dossier d'un jeu déplacé).
    pub repli_epic: BTreeMap<String, String>,
    /// Les bibliothèques Steam.
    pub bibliotheques_steam: Vec<PathBuf>,
}

impl Sources {
    /// Les dossiers des lanceurs de CE PC (registre).
    pub fn du_pc() -> Sources {
        let donnees = crate::boutiques::dossier_donnees_epic();
        Sources {
            manifestes_epic: donnees.as_ref().map(|d| d.join("Manifests")),
            repli_epic: donnees.as_deref().map(crate::boutiques::repli_epic).unwrap_or_default(),
            bibliotheques_steam: crate::boutiques::dossier_steam().map(|s| crate::boutiques::bibliotheques_steam(&s)).unwrap_or_default(),
        }
    }
}

/// Une relecture : les mesures et les installations finies des clés `cles` (« epic:<AppName> », « steam:<appid> »),
/// et si un parcours de dossier a été lent. Seuls les dossiers des installations EN COURS qui correspondent à une clé
/// sont parcourus.
pub fn relire(sources: &Sources, cles: &BTreeSet<String>) -> (BTreeMap<String, Mesure>, BTreeSet<String>, bool) {
    let mut mesures = BTreeMap::new();
    let mut finies = BTreeSet::new();
    let mut lent = false;
    let epic: BTreeSet<&str> = cles.iter().filter_map(|c| c.strip_prefix("epic:")).collect();
    let steam: BTreeSet<String> = cles.iter().filter_map(|c| c.strip_prefix("steam:").map(String::from)).collect();
    if let (false, Some(manifestes)) = (epic.is_empty(), &sources.manifestes_epic) {
        let pendings = pendings_epic(&manifestes.join("Pending"));
        for (app, p) in pendings.iter().filter(|(a, _)| epic.contains(a.as_str())) {
            let debut = Instant::now();
            let fait = taille_dossier(&p.dossier, PARCOURS_MAX);
            lent |= debut.elapsed() > PARCOURS_LENT;
            // Un parcours abandonné n'est PAS une fiche absente : la mesure est inconnue, l'installation reste suivie.
            mesures.insert(format!("epic:{app}"), Mesure { titre: p.nom.clone(), fait, total: p.taille_finale, estimation: true });
        }
        // Le manifeste COMPLET (jeu installé, dossier présent) : fini. (Des fichiers de quelques Ko, lus seulement
        // quand une installation Epic est suivie.)
        for j in crate::boutiques::installes_epic(manifestes, &sources.repli_epic) {
            if epic.contains(j.app.as_str()) {
                finies.insert(format!("epic:{}", j.app));
            }
        }
    }
    for (appid, a) in acfs_steam(&sources.bibliotheques_steam, &steam) {
        let cle = format!("steam:{appid}");
        if a.fini() {
            finies.insert(cle);
        } else if a.a_telecharger > 0 || !crate::boutiques::steam_installe(a.etat) {
            mesures.insert(cle, Mesure { titre: a.nom.clone().unwrap_or_default(), fait: Some(a.telecharge), total: a.a_telecharger, estimation: false });
        }
    }
    (mesures, finies, lent)
}

/// Les installations à relire à ce tour (pur, testé) : toutes, sauf celles à l'arrêt relues il y a moins d'une minute.
pub fn cles_a_relire(entrees: &BTreeMap<String, Entree>, maintenant: u64) -> BTreeSet<String> {
    entrees
        .iter()
        .filter(|(_, e)| !(e.a_l_arret(maintenant) && maintenant.saturating_sub(e.relue_le) < RELECTURE_A_L_ARRET))
        .map(|(c, _)| c.clone())
        .collect()
}

/// Un tour du suivi (pur, testé) : fait avancer chaque installation RELUE (`relues`), retire les finies et les
/// oubliées, et rend ce que l'interface doit savoir (toutes les installations montrées, relues ou non).
pub fn tour(entrees: &mut BTreeMap<String, Entree>, relues: &BTreeSet<String>, mesures: &BTreeMap<String, Mesure>, finies: &BTreeSet<String>, maintenant: u64) -> EtatInstallations {
    let mut etat = EtatInstallations::default();
    entrees.retain(|cle, e| {
        if !relues.contains(cle) {
            return true;
        }
        match avancer(e, mesures.get(cle), finies.contains(cle), maintenant) {
            Issue::Suivie => true,
            Issue::Finie => {
                etat.finies.push(InstallationFinie { boutique: e.boutique.clone(), cle: e.cle.clone(), titre: e.titre.clone() });
                false
            }
            Issue::Oubliee => false,
        }
    });
    etat.en_cours = entrees.values().filter_map(|e| vue(e, maintenant)).collect();
    etat
}

/// L'heure, en secondes depuis 1970.
fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[derive(Default)]
struct Interieur {
    entrees: BTreeMap<String, Entree>,
    /// Faux : fenêtre cachée ou partie en cours (aucune relecture).
    inactif: bool,
    /// Le fil de relecture tourne.
    fil: bool,
    /// Relire tout de suite (un clic, le retour de la fenêtre).
    reveil: bool,
    /// Le dernier état envoyé (relu par l'interface à son montage).
    dernier: EtatInstallations,
    /// Change à chaque oubli (changement de profil) : un tour commencé avant n'écrit rien.
    generation: u64,
}

/// Le suivi des installations des boutiques (état géré par Tauri) : UN fil, qui relit toutes les 5 s (15 s si un
/// parcours est lent) tant qu'il y a quelque chose à suivre et que Frogtend est actif, et pousse l'événement
/// `installations-boutiques`.
#[derive(Default, Clone)]
pub struct Suivi {
    interieur: Arc<(Mutex<Interieur>, Condvar)>,
}

impl Suivi {
    fn verrou(&self) -> std::sync::MutexGuard<'_, Interieur> {
        self.interieur.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Ajoute des installations à suivre (sans remplacer une déjà suivie), relit tout de suite et démarre le fil.
    /// `generation` : celle lue AVANT de préparer les entrées (`Suivi::generation`) ; si un oubli (changement de profil)
    /// est passé entre-temps, rien n'est ajouté. `None` : ajout immédiat (un clic).
    pub fn ajouter(&self, nouvelles: Vec<Entree>, generation: Option<u64>, emettre: impl Fn(&EtatInstallations) + Send + 'static) {
        let demarrer = {
            let mut i = self.verrou();
            if generation.is_some_and(|g| g != i.generation) {
                return;
            }
            for e in nouvelles {
                let Some(cle) = cle_suivi(&e.boutique, &e.cle) else { continue };
                match i.entrees.get_mut(&cle) {
                    // Un nouveau clic sur une installation déjà suivie : son délai de démarrage repart.
                    Some(deja) if e.demande.is_some() => deja.demande = e.demande,
                    Some(_) => {}
                    None => {
                        i.entrees.insert(cle, e);
                    }
                }
            }
            i.reveil = true;
            let d = !i.fil && !i.entrees.is_empty();
            if d {
                i.fil = true;
            }
            d
        };
        self.interieur.1.notify_all();
        if demarrer {
            let s = self.clone();
            std::thread::spawn(move || s.boucle(emettre));
        }
    }

    /// La génération en cours (elle change à chaque oubli).
    pub fn generation(&self) -> u64 {
        self.verrou().generation
    }

    /// Fenêtre cachée ou partie en cours : plus aucune relecture ; au retour, une relecture immédiate.
    pub fn regler_actif(&self, actif: bool) {
        {
            let mut i = self.verrou();
            if i.inactif && actif {
                i.reveil = true;
            }
            i.inactif = !actif;
        }
        self.interieur.1.notify_all();
    }

    /// Changement de profil : tout est oublié.
    pub fn oublier(&self) {
        {
            let mut i = self.verrou();
            i.entrees.clear();
            i.dernier = EtatInstallations::default();
            i.generation += 1;
        }
        self.interieur.1.notify_all();
    }

    /// Les installations montrées en ce moment.
    pub fn etat(&self) -> Vec<InstallationBoutique> {
        self.verrou().dernier.en_cours.clone()
    }

    fn boucle(&self, emettre: impl Fn(&EtatInstallations)) {
        let mut rythme = RYTHME;
        // Les dossiers des lanceurs (registre, libraryfolders.vdf) : relus au plus une fois par minute.
        let mut sources: Option<(Instant, Sources)> = None;
        loop {
            // Attendre le rythme (ou un réveil), et tant que Frogtend est inactif.
            let (cles, generation) = {
                let mut i = self.verrou();
                let fin = Instant::now() + rythme;
                loop {
                    if i.entrees.is_empty() {
                        i.fil = false;
                        return;
                    }
                    if !i.inactif && (i.reveil || Instant::now() >= fin) {
                        break;
                    }
                    let attente = if i.inactif { Duration::from_secs(3600) } else { fin.saturating_duration_since(Instant::now()) };
                    i = self.interieur.1.wait_timeout(i, attente).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0);
                }
                i.reveil = false;
                (cles_a_relire(&i.entrees, maintenant()), i.generation)
            };
            if sources.as_ref().is_none_or(|(le, _)| le.elapsed() >= SOURCES_VALABLES) {
                sources = Some((Instant::now(), Sources::du_pc()));
            }
            let (mesures, finies, lent) = relire(&sources.as_ref().expect("lues juste avant").1, &cles);
            rythme = if lent { RYTHME_LENT } else { RYTHME };
            // Le tour ET l'envoi sous le verrou : un oubli (changement de profil) ne peut pas passer entre les deux, et
            // un état d'avant l'oubli n'est jamais envoyé.
            let i = &mut *self.verrou();
            if i.generation != generation {
                continue;
            }
            let etat = tour(&mut i.entrees, &cles, &mesures, &finies, maintenant());
            i.dernier = etat.clone();
            emettre(&etat);
        }
    }
}

/// Une nouvelle installation à suivre, maintenant (`clic` : après « ⬇ Installer »).
pub fn entree(boutique: &str, cle: &str, titre: &str, clic: bool) -> Option<Entree> {
    let c = cle_suivi(boutique, cle)?;
    let cle = c.split_once(':').map(|(_, k)| k.to_string())?;
    let t = maintenant();
    Some(Entree::nouvelle(boutique, &cle, titre, clic.then_some(t), t))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un dossier de test sous le TEMP du test (jamais les vrais dossiers d'Epic ou de Steam).
    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("frogtend-installations-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn item(app: &str, dossier: &Path, incomplet: bool, taille: u64) -> String {
        serde_json::json!({
            "AppName": app, "DisplayName": "Skyrim Special Edition", "InstallSize": taille,
            "InstallLocation": dossier.to_string_lossy(), "bIsIncompleteInstall": incomplet,
            "CatalogNamespace": "ns", "CatalogItemId": "item", "AppCategories": ["public", "games", "applications"],
            "LaunchExecutable": "SkyrimSE.exe", "MainGameAppName": app
        })
        .to_string()
    }

    fn acf(appid: &str, etat: u64, a: u64, fait: u64) -> String {
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{appid}\"\n\t\"name\"\t\t\"Portal 2\"\n\t\"StateFlags\"\t\t\"{etat}\"\n\t\"installdir\"\t\t\"Portal 2\"\n\t\"SizeOnDisk\"\t\t\"0\"\n\t\"BytesToDownload\"\t\t\"{a}\"\n\t\"BytesDownloaded\"\t\t\"{fait}\"\n\t\"BytesToStage\"\t\t\"{a}\"\n\t\"BytesStaged\"\t\t\"{fait}\"\n}}\n"
        )
    }

    /// Une bibliothèque Steam de test ; `dossier_jeu` : crée `steamapps/common/Portal 2`.
    fn bibliotheque(d: &Path, nom: &str, dossier_jeu: bool) -> PathBuf {
        let b = d.join(nom);
        std::fs::create_dir_all(b.join("steamapps")).unwrap();
        if dossier_jeu {
            std::fs::create_dir_all(b.join("steamapps/common/Portal 2")).unwrap();
        }
        b
    }

    #[test]
    fn une_fiche_pending_d_epic_se_lit() {
        let p = lire_pending_epic(&item("Flour", Path::new(r"D:\Jeux\Epic\SkyrimSE"), true, 29_750_695_658)).expect("lue");
        assert_eq!(p.app, "Flour");
        assert_eq!(p.nom, "Skyrim Special Edition");
        assert_eq!(p.taille_finale, 29_750_695_658);
        assert_eq!(p.dossier, PathBuf::from(r"D:\Jeux\Epic\SkyrimSE"));
        assert!(lire_pending_epic(&item("Flour", Path::new(r"D:\Jeux\Epic\SkyrimSE"), false, 1)).is_none(), "installation complète : pas une fiche en cours");
        assert!(lire_pending_epic(&item("Flour", Path::new(r"D:\Jeux"), true, 0)).is_none(), "sans taille finale : rien");
        assert!(lire_pending_epic(&item("Fl/our", Path::new(r"D:\Jeux"), true, 5)).is_none(), "AppName douteux : rien");
        assert!(lire_pending_epic(&item("Flour", Path::new("relatif"), true, 5)).is_none(), "dossier relatif : rien");
        assert!(lire_pending_epic(&item("Flour", Path::new(r"D:\"), true, 5)).is_none(), "la racine d'un disque : jamais parcourue");
        assert!(lire_pending_epic("pas du json").is_none());
        let dlc = item("Flour", Path::new(r"D:\Jeux\X"), true, 5).replace("\"MainGameAppName\":\"Flour\"", "\"MainGameAppName\":\"Autre\"");
        assert!(lire_pending_epic(&dlc).is_none(), "un DLC n'est pas suivi");
    }

    #[test]
    fn un_dossier_d_installation_etrange_n_est_jamais_parcouru() {
        assert!(dossier_parcourable(Path::new(r"D:\Jeux\Epic\SkyrimSE")));
        assert!(!dossier_parcourable(Path::new(r"\\serveur\partage\Jeux")), "un partage réseau");
        assert!(!dossier_parcourable(Path::new(r"D:\")), "la racine d'un disque");
        assert!(!dossier_parcourable(Path::new("relatif")));
        if let Some(w) = std::env::var_os("SystemRoot") {
            assert!(!dossier_parcourable(Path::new(&w)), "Windows");
            assert!(!dossier_parcourable(&PathBuf::from(&w).join("System32")), "sous Windows");
            assert!(lire_pending_epic(&item("Flour", Path::new(&w), true, 5)).is_none());
        }
        if let Some(u) = std::env::var_os("USERPROFILE") {
            assert!(!dossier_parcourable(&PathBuf::from(u).join("Documents")), "un dossier de base de l'utilisateur");
        }
    }

    #[test]
    fn un_acf_steam_se_lit_avec_ses_compteurs() {
        let a = lire_acf(&acf("620", 1026, 37_394_769_120, 12_000_000_000)).expect("lu");
        assert_eq!((a.appid.as_str(), a.etat, a.a_telecharger, a.telecharge), ("620", 1026, 37_394_769_120, 12_000_000_000));
        assert_eq!(a.nom.as_deref(), Some("Portal 2"));
        assert_eq!(a.installdir, "Portal 2");
        assert!(!a.fini());
        let mut fini = lire_acf(&acf("620", 4, 37_394_769_120, 37_394_769_120)).unwrap();
        assert!(!fini.fini(), "sans son dossier, jamais fini (le critère de installes_steam_dossiers)");
        fini.dossier_present = true;
        assert!(fini.fini(), "relevé réel d'un jeu fini : StateFlags 4, compteurs égaux, dossier présent");
        let mut pas_egaux = lire_acf(&acf("620", 4, 10, 5)).unwrap();
        pas_egaux.dossier_present = true;
        assert!(!pas_egaux.fini(), "compteurs pas égaux : pas fini");
        let sans = lire_acf("\"AppState\"\n{\n\t\"appid\"\t\t\"620\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"installdir\"\t\t\"Portal 2\"\n}\n").unwrap();
        assert_eq!((sans.a_telecharger, sans.telecharge), (0, 0), "compteurs absents : zéro");
    }

    #[test]
    fn le_pourcentage_est_arrondi_vers_le_bas_et_plafonne_a_99() {
        assert_eq!(pourcentage(0, 0), 0);
        assert_eq!(pourcentage(42, 100), 42);
        assert_eq!(pourcentage(12_600_000_000, 30_000_000_000), 42);
        assert_eq!(pourcentage(999, 1000), 99);
        assert_eq!(pourcentage(1000, 1000), 99, "jamais 100 % tant que ce n'est pas fini");
        assert_eq!(pourcentage(5000, 1000), 99, "pré-allocation plus grosse que la taille finale : 99 %");
        assert_eq!(pourcentage(u64::MAX, u64::MAX - 1), 99, "pas de débordement");
    }

    #[test]
    fn les_adresses_voir_sont_fixes_et_ne_relancent_jamais_l_installation() {
        assert_eq!(adresse_voir("epic"), Some("com.epicgames.launcher://store/library"));
        assert_eq!(adresse_voir("steam"), Some("steam://open/downloads"));
        assert_eq!(adresse_voir("gog"), None);
        for b in BOUTIQUES_SUIVIES {
            assert!(!adresse_voir(b).unwrap().contains("install"), "{b} : jamais une adresse d'installation");
        }
    }

    #[test]
    fn la_cle_de_suivi_retire_le_prefixe_et_refuse_le_douteux() {
        assert_eq!(cle_suivi("epic", "epic_Flour").as_deref(), Some("epic:Flour"));
        assert_eq!(cle_suivi("epic", "Flour").as_deref(), Some("epic:Flour"));
        assert_eq!(cle_suivi("steam", "steam_620").as_deref(), Some("steam:620"));
        assert_eq!(cle_suivi("steam", "620").as_deref(), Some("steam:620"));
        assert_eq!(cle_suivi("steam", "62a"), None);
        assert_eq!(cle_suivi("epic", "a/b"), None);
        assert_eq!(cle_suivi("gog", "123"), None);
    }

    #[test]
    fn la_taille_d_un_dossier_compte_tout_par_les_metadonnees() {
        let d = dossier("taille");
        std::fs::create_dir_all(d.join(".egstore/bps/f")).unwrap();
        std::fs::write(d.join(".egstore/bps/f/abc"), vec![0u8; 1000]).unwrap();
        std::fs::write(d.join("jeu.exe"), vec![0u8; 24]).unwrap();
        assert_eq!(taille_dossier(&d, PARCOURS_MAX), Some(1024));
        assert_eq!(taille_dossier(&d.join("absent"), PARCOURS_MAX), None);
        assert_eq!(taille_dossier(&d.join("jeu.exe"), PARCOURS_MAX), None, "un fichier n'est pas un dossier");
        assert_eq!(taille_dossier(&d, Duration::ZERO), None, "un parcours trop long est abandonné");
        let _ = std::fs::remove_dir_all(&d);
    }

    fn mesure(fait: u64) -> Mesure {
        Mesure { titre: "Skyrim".into(), fait: Some(fait), total: 1000, estimation: true }
    }

    #[test]
    fn une_installation_epic_cliquee_attend_puis_n_avance_qu_apres_avoir_grossi() {
        let mut e = Entree::nouvelle("epic", "Flour", "Skyrim", Some(100), 100);
        assert_eq!(avancer(&mut e, None, false, 105), Issue::Suivie, "le lanceur n'a encore rien commencé");
        let v = vue(&e, 105).expect("cliquée : montrée en attente");
        assert!(v.attente && v.pourcent == 0 && !v.arret, "{v:?}");
        assert_eq!(avancer(&mut e, Some(&mesure(400)), false, 110), Issue::Suivie);
        assert!(vue(&e, 110).unwrap().attente, "une fiche qui n'a pas grossi : toujours en attente, sans pourcentage");
        assert_eq!(avancer(&mut e, Some(&mesure(420)), false, 115), Issue::Suivie);
        let v = vue(&e, 115).expect("montrée");
        assert_eq!((v.pourcent, v.fait, v.total, v.estimation, v.arret, v.attente), (42, 420, 1000, true, false, false));
        assert_eq!(v.titre, "Skyrim");
    }

    #[test]
    fn une_installation_steam_cliquee_est_montree_des_ses_compteurs() {
        let mut e = Entree::nouvelle("steam", "620", "Portal 2", Some(100), 100);
        avancer(&mut e, None, false, 102);
        assert!(vue(&e, 102).unwrap().attente, "pas encore d'acf : en attente");
        let m = Mesure { titre: "Portal 2".into(), fait: Some(0), total: 500, estimation: false };
        assert_eq!(avancer(&mut e, Some(&m), false, 105), Issue::Suivie);
        let v = vue(&e, 105).expect("montrée");
        assert_eq!((v.pourcent, v.estimation, v.attente), (0, false, false));
    }

    #[test]
    fn a_l_arret_depuis_une_minute() {
        let mut e = Entree::nouvelle("epic", "Flour", "", Some(100), 100);
        avancer(&mut e, Some(&mesure(400)), false, 100);
        avancer(&mut e, Some(&mesure(500)), false, 105);
        avancer(&mut e, Some(&mesure(500)), false, 160);
        assert!(!vue(&e, 160).unwrap().arret, "55 s sans croissance : pas encore");
        assert_eq!(avancer(&mut e, Some(&mesure(500)), false, 165), Issue::Suivie, "à l'arrêt, elle reste suivie");
        assert!(vue(&e, 165).unwrap().arret, "60 s sans croissance : à l'arrêt");
        avancer(&mut e, Some(&mesure(600)), false, 170);
        assert!(!vue(&e, 170).unwrap().arret, "elle repart");
    }

    #[test]
    fn une_installation_a_l_arret_n_est_relue_qu_une_fois_par_minute() {
        let mut entrees = BTreeMap::new();
        let mut a = Entree::nouvelle("epic", "Flour", "", Some(100), 100);
        avancer(&mut a, Some(&mesure(400)), false, 100);
        avancer(&mut a, Some(&mesure(500)), false, 105);
        avancer(&mut a, Some(&mesure(500)), false, 170);
        entrees.insert("epic:Flour".to_string(), a);
        entrees.insert("steam:620".to_string(), Entree::nouvelle("steam", "620", "", Some(100), 100));
        let toutes: BTreeSet<String> = ["epic:Flour".to_string(), "steam:620".to_string()].into();
        assert_eq!(cles_a_relire(&entrees, 175), ["steam:620".to_string()].into(), "relue à 170, à l'arrêt : pas avant 230");
        assert_eq!(cles_a_relire(&entrees, 230), toutes);
        // Un tour qui ne la relit pas la garde telle quelle (jamais vue « absente »), et la montre toujours.
        let etat = tour(&mut entrees, &["steam:620".to_string()].into(), &BTreeMap::new(), &BTreeSet::new(), 175);
        assert!(entrees.contains_key("epic:Flour"));
        assert_eq!(entrees["epic:Flour"].relue_le, 170);
        assert!(etat.en_cours.iter().any(|i| i.cle == "Flour" && i.arret));
    }

    #[test]
    fn une_mesure_abandonnee_ne_fait_jamais_oublier_une_installation() {
        let mut e = Entree::nouvelle("epic", "Flour", "", Some(100), 100);
        avancer(&mut e, Some(&mesure(400)), false, 100);
        avancer(&mut e, Some(&mesure(500)), false, 105);
        let inconnue = Mesure { titre: "Skyrim".into(), fait: None, total: 1000, estimation: true };
        for t in [110, 200, 400, 1000] {
            assert_eq!(avancer(&mut e, Some(&inconnue), false, t), Issue::Suivie, "fiche présente, dossier trop long à parcourir : gardée ({t})");
        }
        let v = vue(&e, 1000).unwrap();
        assert_eq!((v.fait, v.pourcent, v.arret), (500, 50, false), "la dernière mesure est gardée ; jamais « à l'arrêt » sur cette seule raison");
        avancer(&mut e, Some(&mesure(600)), false, 1005);
        assert!(!e.inconnue);
    }

    #[test]
    fn une_fiche_ancienne_qui_ne_grossit_pas_est_ignoree() {
        // Trouvée au démarrage (Fortnite, octobre) : jamais montrée, oubliée après le délai de confirmation.
        let mut e = Entree::nouvelle("epic", "Fortnite", "", None, 100);
        assert_eq!(avancer(&mut e, Some(&mesure(300)), false, 100), Issue::Suivie);
        assert_eq!(avancer(&mut e, Some(&mesure(300)), false, 105), Issue::Suivie);
        assert!(vue(&e, 105).is_none());
        assert_eq!(avancer(&mut e, Some(&mesure(300)), false, 100 + DELAI_CONFIRMATION), Issue::Oubliee);
        // Trouvée au démarrage et qui grossit : suivie.
        let mut e = Entree::nouvelle("epic", "Flour", "", None, 100);
        avancer(&mut e, Some(&mesure(300)), false, 100);
        avancer(&mut e, Some(&mesure(350)), false, 105);
        assert!(vue(&e, 105).is_some());
        assert_eq!(avancer(&mut e, Some(&mesure(350)), false, 200), Issue::Suivie, "confirmée : jamais oubliée parce qu'elle s'arrête");
        // Trouvée au démarrage sans aucune fiche en cours : oubliée tout de suite.
        let mut e = Entree::nouvelle("steam", "620", "", None, 100);
        assert_eq!(avancer(&mut e, None, false, 100), Issue::Oubliee);
    }

    #[test]
    fn le_lanceur_qui_ne_fait_rien_apres_le_clic_arrete_le_suivi_sans_bruit() {
        assert_eq!(DELAI_DEMARRAGE, 600, "10 minutes : licence, choix du dossier, file d'attente du lanceur");
        let mut e = Entree::nouvelle("epic", "Flour", "", Some(100), 100);
        assert_eq!(avancer(&mut e, None, false, 100 + DELAI_DEMARRAGE - 1), Issue::Suivie);
        assert_eq!(avancer(&mut e, None, false, 100 + DELAI_DEMARRAGE), Issue::Oubliee);
        // Une fiche Pending qui ne grossit pas après le clic : de même.
        let mut e = Entree::nouvelle("epic", "Flour", "", Some(100), 100);
        avancer(&mut e, Some(&mesure(300)), false, 105);
        assert_eq!(avancer(&mut e, Some(&mesure(300)), false, 100 + DELAI_DEMARRAGE), Issue::Oubliee);
    }

    #[test]
    fn une_installation_annulee_est_oubliee_apres_un_court_delai() {
        let mut e = Entree::nouvelle("epic", "Flour", "", Some(100), 100);
        avancer(&mut e, Some(&mesure(300)), false, 100);
        avancer(&mut e, Some(&mesure(400)), false, 105);
        assert_eq!(avancer(&mut e, None, false, 110), Issue::Suivie, "la fiche peut manquer le temps d'un tour");
        assert_eq!(avancer(&mut e, None, false, 110 + DELAI_DISPARITION), Issue::Oubliee);
    }

    #[test]
    fn la_fin_est_annoncee_seulement_pour_un_suivi_reel() {
        let mut e = Entree::nouvelle("steam", "620", "", Some(100), 100);
        assert_eq!(avancer(&mut e, None, true, 101), Issue::Finie, "un petit jeu installé avant le premier tour");
        let mut e = Entree::nouvelle("steam", "620", "", None, 100);
        assert_eq!(avancer(&mut e, None, true, 101), Issue::Oubliee, "trouvé au démarrage, déjà fini : rien à annoncer");
    }

    #[test]
    fn un_tour_retire_les_finies_et_les_annonce() {
        let mut entrees = BTreeMap::new();
        let mut a = Entree::nouvelle("epic", "Flour", "Skyrim", Some(100), 100);
        avancer(&mut a, Some(&mesure(100)), false, 100);
        avancer(&mut a, Some(&mesure(200)), false, 105);
        entrees.insert("epic:Flour".to_string(), a);
        entrees.insert("steam:620".to_string(), Entree::nouvelle("steam", "620", "Portal 2", Some(100), 100));
        let mut mesures = BTreeMap::new();
        mesures.insert("epic:Flour".to_string(), mesure(300));
        let finies: BTreeSet<String> = ["steam:620".to_string()].into();
        let relues: BTreeSet<String> = entrees.keys().cloned().collect();
        let etat = tour(&mut entrees, &relues, &mesures, &finies, 110);
        assert_eq!(etat.finies, vec![InstallationFinie { boutique: "steam".into(), cle: "620".into(), titre: "Portal 2".into() }]);
        assert_eq!(etat.en_cours.len(), 1);
        assert_eq!(etat.en_cours[0].pourcent, 30);
        assert_eq!(entrees.keys().collect::<Vec<_>>(), vec!["epic:Flour"]);
    }

    #[test]
    fn la_relecture_lit_les_fiches_en_cours_et_les_installations_finies() {
        let d = dossier("relire");
        let manifestes = d.join("Manifests");
        std::fs::create_dir_all(manifestes.join("Pending")).unwrap();
        let jeu = d.join("Jeux").join("SkyrimSE");
        std::fs::create_dir_all(jeu.join(".egstore/bps/c")).unwrap();
        std::fs::write(jeu.join(".egstore/bps/c/backingstore"), vec![0u8; 250]).unwrap();
        std::fs::write(manifestes.join("Pending/A.item"), item("Flour", &jeu, true, 1000)).unwrap();
        // Une fiche ancienne d'un jeu sans carte (Fortnite) : son dossier n'est jamais parcouru.
        std::fs::write(manifestes.join("Pending/B.item"), item("Fortnite", &d.join("absent"), true, 1000)).unwrap();
        // Une fiche suivie dont le dossier n'existe pas encore : présente, mesure inconnue (jamais « absente »).
        std::fs::write(manifestes.join("Pending/D.item"), item("Vide", &d.join("pas-encore"), true, 1000)).unwrap();
        // Un jeu Epic fini.
        let fini = d.join("Jeux").join("Terra");
        std::fs::create_dir_all(&fini).unwrap();
        std::fs::write(manifestes.join("C.item"), item("Terra", &fini, false, 10)).unwrap();
        // Steam : une bibliothèque, un jeu en cours, un fini (avec son dossier), un « fini » SANS dossier, un autre appid.
        let b = bibliotheque(&d, "Steam", true);
        std::fs::write(b.join("steamapps/appmanifest_620.acf"), acf("620", 1026, 1000, 420)).unwrap();
        std::fs::write(b.join("steamapps/appmanifest_400.acf"), acf("400", 4, 1000, 1000)).unwrap();
        std::fs::write(b.join("steamapps/appmanifest_500.acf"), acf("500", 1026, 1000, 1)).unwrap();
        let sans_dossier = bibliotheque(&d, "SansDossier", false);
        std::fs::write(sans_dossier.join("steamapps/appmanifest_300.acf"), acf("300", 4, 1000, 1000)).unwrap();
        let sources = Sources { manifestes_epic: Some(manifestes.clone()), repli_epic: Default::default(), bibliotheques_steam: vec![b.clone(), sans_dossier] };
        let cles: BTreeSet<String> = ["epic:Flour", "epic:Terra", "epic:Vide", "steam:620", "steam:400", "steam:300"].iter().map(|s| s.to_string()).collect();
        let (mesures, finies, _) = relire(&sources, &cles);
        assert_eq!(mesures.get("epic:Flour"), Some(&Mesure { titre: "Skyrim Special Edition".into(), fait: Some(250), total: 1000, estimation: true }));
        assert_eq!(mesures.get("epic:Vide").map(|m| m.fait), Some(None));
        assert_eq!(mesures.get("steam:620"), Some(&Mesure { titre: "Portal 2".into(), fait: Some(420), total: 1000, estimation: false }));
        assert!(!mesures.contains_key("epic:Fortnite") && !mesures.contains_key("steam:500"), "seulement les clés suivies");
        assert_eq!(finies, ["epic:Terra".to_string(), "steam:400".to_string()].into(), "un acf « fini » sans dossier du jeu n'est jamais une fin");
        // Lecture seule : rien n'a changé chez Epic ni chez Steam.
        assert_eq!(std::fs::read_to_string(manifestes.join("Pending/A.item")).unwrap(), item("Flour", &jeu, true, 1000));
        assert_eq!(std::fs::read_to_string(b.join("steamapps/appmanifest_620.acf")).unwrap(), acf("620", 1026, 1000, 420));
        // Un manifeste trop gros n'est pas lu.
        std::fs::write(b.join("steamapps/appmanifest_620.acf"), format!("{}{}", acf("620", 1026, 1000, 420), " ".repeat(PLAFOND_ACF as usize))).unwrap();
        let (mesures, _, _) = relire(&sources, &cles);
        assert!(!mesures.contains_key("steam:620"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn deux_bibliotheques_steam_une_fin_reelle_l_emporte() {
        let d = dossier("deux");
        let a = bibliotheque(&d, "A", false);
        let b = bibliotheque(&d, "B", true);
        std::fs::write(a.join("steamapps/appmanifest_620.acf"), acf("620", 1026, 1000, 10)).unwrap();
        std::fs::write(b.join("steamapps/appmanifest_620.acf"), acf("620", 4, 1000, 1000)).unwrap();
        for ordre in [vec![a.clone(), b.clone()], vec![b.clone(), a.clone()]] {
            let l = acfs_steam(&ordre, &["620".to_string()].into());
            assert!(l["620"].fini(), "un acf « en cours » abandonné dans l'autre bibliothèque ne cache jamais la fin");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn libraryfolders_trop_gros_n_est_pas_lu() {
        let d = dossier("vdf");
        std::fs::create_dir_all(d.join("steamapps")).unwrap();
        let ligne = "\t\"path\"\t\t\"E:\\\\SteamLibrary\"\n";
        std::fs::write(d.join("steamapps/libraryfolders.vdf"), ligne).unwrap();
        assert_eq!(crate::boutiques::bibliotheques_steam(&d).len(), 2);
        std::fs::write(d.join("steamapps/libraryfolders.vdf"), format!("{ligne}{}", " ".repeat(1024 * 1024))).unwrap();
        assert_eq!(crate::boutiques::bibliotheques_steam(&d), vec![d.clone()], "plus d'1 Mo : seul le dossier de Steam");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn le_suivi_ajoute_regle_et_oublie() {
        let s = Suivi::default();
        // Le fil démarre : il relirait le PC (Sources::du_pc) ; il est mis en pause AVANT tout ajout.
        s.regler_actif(false);
        s.ajouter(vec![entree("epic", "epic_Flour", "Skyrim", true).unwrap()], None, |_| {});
        s.ajouter(vec![entree("epic", "Flour", "", false).unwrap()], Some(s.generation()), |_| {});
        assert_eq!(s.verrou().entrees.len(), 1, "jamais deux suivis du même jeu");
        assert!(s.verrou().entrees["epic:Flour"].demande.is_some());
        assert!(entree("gog", "123", "", true).is_none(), "GOG a son propre suivi");
        s.oublier();
        assert!(s.verrou().entrees.is_empty());
        assert!(s.etat().is_empty());
    }

    #[test]
    fn des_candidates_lues_avant_un_changement_de_profil_sont_ignorees() {
        let s = Suivi::default();
        s.regler_actif(false);
        let avant = s.generation();
        s.oublier();
        s.ajouter(vec![entree("steam", "620", "Portal 2", false).unwrap()], Some(avant), |_| {});
        assert!(s.verrou().entrees.is_empty(), "lues pour l'ancien profil : jamais ajoutées");
        s.ajouter(vec![entree("steam", "620", "Portal 2", false).unwrap()], Some(s.generation()), |_| {});
        assert_eq!(s.verrou().entrees.len(), 1);
        s.oublier();
    }
}
