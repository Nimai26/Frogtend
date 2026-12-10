//! Le SUIVI d'une installation faite par le lanceur d'une boutique (Epic Games, Steam), demandé par Seb le 05/12 :
//! « ⬇ Installer » ouvre l'installation dans le lanceur ; Frogtend en montre la progression, puis le jeu passe en
//! « ▶ Jouer » tout seul à la fin.
//!
//! LECTURE SEULE des fichiers d'Epic et de Steam : rien n'y est jamais écrit, renommé ni supprimé ; chaque fichier lu
//! est plafonné en taille ; la taille d'un dossier se mesure par ses MÉTADONNÉES (jamais un fichier ouvert).
//!
//! Ce que disent les lanceurs (relevés réels chez Seb, 05/12) :
//! - Epic, ANCIEN lanceur : pendant une installation, `<données Epic>\Manifests\Pending\<x>.item` (JSON, même forme
//!   que les manifestes installés) avec `AppName`, `DisplayName`, `InstallSize` (taille finale), `InstallLocation`,
//!   `bIsIncompleteInstall: true`. Le dossier grossit (d'abord dans `.egstore\bps`). À la fin, le manifeste complet
//!   apparaît dans `Manifests`. Des fiches Pending ANCIENNES et abandonnées existent : jamais de suivi montré tant que
//!   le dossier n'a pas grossi. La progression est une ESTIMATION (taille du dossier / taille finale), plafonnée à 99 %.
//! - Epic, NOUVEAU lanceur (« eglv2 », relevé du 10/12 sur l'installation de Kingdom Come) : `<données>\download\
//!   queue.json` porte l'opération (`app_id.appName`, `kind: "Install"`, `state: "Active"`, `dir`, `expected_bytes`,
//!   ses DLC en `secondary_actions` dans le même dossier) ; à la fin elle disparaît (`operations: []`) et
//!   `installations.jsonl` reçoit une ligne `complete: true` avec sa `version`. `expected_bytes` (72 522 876 624) était
//!   la taille finale EXACTE du dossier, `.egstore` (4,5 Mo) en moins : la progression est la taille du dossier /
//!   `expected_bytes`, une ESTIMATION (DLC compris, jamais garantie), plafonnée à 99 %. Une opération sur un jeu déjà
//!   installé (une `version` connue : mise à jour, réparation) n'a pas de pourcentage (le dossier est déjà plein).
//! - Steam : `<bibliothèque>\steamapps\appmanifest_<appid>.acf` (`StateFlags`, `BytesToDownload`, `BytesDownloaded`) ;
//!   fini quand le jeu est prêt (`StateFlags` 4), les deux compteurs égaux et son dossier présent.
//!   ⚠️ Relevé réel du 06/12 (39 Go à 800 Mb/s) : Steam N'ÉCRIT PAS `BytesDownloaded` pendant le téléchargement. L'acf
//!   n'a pas bougé de 19:15:22 à 19:21:30 (compteur à 0), puis est passé d'un coup à `StateFlags` 4 et
//!   `BytesDownloaded` = `BytesToDownload`. La taille des dossiers ne sert à rien non plus : Steam préalloue tout
//!   (`steamapps\downloading\<appid>\`, 39 Go dès la première seconde). Ce qui bouge vraiment (format NON documenté par
//!   Valve, relevé chez Seb) :
//!   - `<bibliothèque>\steamapps\downloading\state_<appid>_<dépôt>.patch`, réécrit en continu, un par dépôt :
//!     4 octets magiques `MO42`, 4 octets à 0, 8 octets (identifiant du manifeste), 8 octets (en-tête), puis une entrée
//!     de 24 octets par MORCEAU reçu (SHA-1 de 20 octets + `04 01 00 00`). Morceaux reçus = (taille − 24) / 24 ; un
//!     dépôt sans rien à télécharger fait 24 octets. Ces fichiers disparaissent à la fin (d'un dépôt, ou de tout).
//!   - le journal `<dossier de Steam>\logs\content_log.txt` donne le TOTAL de morceaux : après la DERNIÈRE ligne
//!     « AppID <appid> update started : … », une ligne « Downloading <N> chunks for depot <dépôt> (…) » par dépôt (sans
//!     l'appid ; les dépôts sont téléchargés l'un après l'autre et chacun n'est annoncé qu'à son début ; un dépôt à 0
//!     morceau n'y figure pas). Fin : « AppID <appid> finished update ».
//!   D'où une ESTIMATION : `BytesToDownload` × morceaux reçus / total des morceaux (jamais plus de 99 %), gardée au
//!   plus haut (un dépôt fini perd son fichier) et jamais sous l'acf (qui reste juste s'il est écrit, après une pause
//!   par exemple). Sans total (journal tourné, ligne absente, format changé par Valve) : pas de pourcentage inventé,
//!   mais un SIGNE D'ACTIVITÉ (un fichier `.patch` qui change) qui empêche de dire l'installation « à l'arrêt ».
//!   Le journal n'est jamais lu en entier : seulement sa fin, et seulement tant que le total manque.

use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// Les boutiques dont l'installation se suit.
pub const BOUTIQUES_SUIVIES: [&str; 2] = ["epic", "steam"];

/// Le plafond de lecture d'un manifeste Epic (`.item`) : 4 Mo, comme `boutiques::installes_epic`.
const PLAFOND_ITEM: u64 = 4 * 1024 * 1024;
/// Le plafond de lecture d'un `appmanifest_<appid>.acf` : 1 Mo, comme `boutiques::installes_steam_dossiers`.
const PLAFOND_ACF: u64 = 1024 * 1024;
/// Ce qui est lu, au plus, de la FIN du journal de contenu de Steam (`logs\content_log.txt`, 1,5 Mo chez Seb, qui
/// grossit) quand le total des morceaux manque.
pub const FIN_JOURNAL: u64 = 512 * 1024;
/// Le plafond d'un fichier `state_<appid>_<dépôt>.patch` de Steam : 64 Mo (2,8 millions de morceaux, bien plus qu'un
/// jeu de 150 Go) ; au-delà, il ne compte que comme signe d'activité.
const PLAFOND_PATCH: u64 = 64 * 1024 * 1024;
/// L'en-tête d'un `.patch` de Steam (relevé du 06/12) : `MO42`, puis 20 octets ; ensuite une entrée de 24 octets par
/// morceau reçu.
const MAGIQUE_PATCH: &[u8; 4] = b"MO42";
const ENTETE_PATCH: u64 = 24;
const ENTREE_PATCH: u64 = 24;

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

/// Une opération de la file du NOUVEAU lanceur Epic (`download\queue.json`), pour le jeu qu'elle vise en premier.
#[derive(Debug, Clone, PartialEq)]
pub struct OperationEpic {
    /// `app_id.itemId` (pour le titre du catalogue), s'il est sûr.
    pub item: Option<String>,
    pub dossier: PathBuf,
    /// `expected_bytes` (0 s'il manque).
    pub total: u64,
    /// Une installation en cours (`kind` « Install » et `state` « Active ») : seule elle a un pourcentage. Une autre
    /// valeur (inconnue à ce jour) reste suivie, sans pourcentage.
    pub installation: bool,
}

/// Les opérations de la file, par AppName (`app_id.appName`, sûr ; la première gagne). Une opération sans dossier
/// mesurable (`dossier_parcourable`) est laissée de côté, comme une fiche Pending de l'ancien lanceur.
pub fn operations_epic_v2(file: &[Value]) -> BTreeMap<String, OperationEpic> {
    let mut l = BTreeMap::new();
    for op in file {
        let Some(app) = op["app_id"]["appName"].as_str().filter(|a| crate::boutiques::id_epic_sur(a)) else { continue };
        let Some(dossier) = op["dir"].as_str().map(str::trim).filter(|d| !d.is_empty()).map(PathBuf::from) else { continue };
        if !dossier_parcourable(&dossier) {
            continue;
        }
        l.entry(app.to_string()).or_insert_with(|| OperationEpic {
            item: op["app_id"]["itemId"].as_str().filter(|i| crate::boutiques::id_epic_sur(i)).map(String::from),
            dossier,
            total: op["expected_bytes"].as_u64().unwrap_or(0),
            installation: op["kind"].as_str() == Some("Install") && op["state"].as_str() == Some("Active"),
        });
    }
    l
}

/// La partie pure de la relecture au nouveau format : pour chaque AppName suivi (`epic`), sa mesure s'il a une
/// opération en file (`file` : `queue.json` ; `mesurer` : la taille de son dossier), et « fini » quand il a QUITTÉ la
/// file (ni opération à lui, ni action secondaire qui le nomme) ET qu'il est devenu un jeu installé (`lignes` :
/// `installations.jsonl` ; illisible → rien de fini à ce tour), selon EXACTEMENT le filtre de la liste des jeux
/// installés (`boutiques::installes_epic_v2_de`, catalogue compris : jamais « installé : Jouer » puis Jouer refusé).
/// Un jeu déjà installé DANS LE DOSSIER de l'opération (une ligne de ce jeu, ce dossier, `complete: true` : mise à
/// jour, réparation), une opération qui n'est pas une installation active, ou un total inconnu : pas de pourcentage.
/// `catalogue` (titres, filtre des jeux) n'est lu que si une opération ou une ligne concerne un jeu suivi.
pub fn mesures_epic_v2(
    file: &[Value],
    lignes: Option<&[Value]>,
    catalogue: impl FnOnce() -> Option<BTreeMap<String, Value>>,
    epic: &BTreeSet<&str>,
    mut mesurer: impl FnMut(&Path) -> Option<u64>,
) -> (BTreeMap<String, Mesure>, BTreeSet<String>) {
    let mut mesures = BTreeMap::new();
    let mut finies = BTreeSet::new();
    let ops = operations_epic_v2(file);
    let en_file: BTreeSet<&str> = file.iter().flat_map(crate::boutiques::apps_operation_epic).collect();
    let suivie_en_ligne = lignes.unwrap_or_default().iter().any(|l| l["artifactId"].as_str().is_some_and(|a| epic.contains(a)));
    let catalogue = if suivie_en_ligne || ops.keys().any(|a| epic.contains(a.as_str())) { catalogue() } else { None };
    let deja_installe = |app: &str, dossier: &Path| {
        lignes.unwrap_or_default().iter().any(|l| {
            l["artifactId"].as_str() == Some(app)
                && l["complete"].as_bool() == Some(true)
                && l["dir"].as_str().map(str::trim).filter(|d| !d.is_empty()).is_some_and(|d| crate::garde::meme(Path::new(d), dossier))
        })
    };
    for (app, op) in ops.iter().filter(|(a, _)| epic.contains(a.as_str())) {
        let titre = op.item.as_ref().and_then(|i| catalogue.as_ref()?.get(i)).and_then(|a| a["title"].as_str()).map(str::trim).unwrap_or("").to_string();
        let sans_pourcentage = !op.installation || op.total == 0 || deja_installe(app, &op.dossier);
        // Un parcours abandonné n'est PAS une opération absente : la mesure est inconnue, l'installation reste suivie.
        mesures.insert(format!("epic:{app}"), Mesure { titre, fait: mesurer(&op.dossier), total: op.total, estimation: true, active: false, sans_pourcentage });
    }
    if let Some(lignes) = lignes {
        for j in crate::boutiques::installes_epic_v2_de(lignes, catalogue.as_ref()) {
            if epic.contains(j.app.as_str()) && !en_file.contains(j.app.as_str()) {
                finies.insert(format!("epic:{}", j.app));
            }
        }
    }
    (mesures, finies)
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

/// Lit la FIN d'un fichier texte (au plus `plafond` octets), sans sa première ligne si elle est coupée ; rend aussi la
/// taille du fichier. Lecture seule (un fichier que Steam tient ouvert en écriture se lit quand même).
pub fn lire_fin(chemin: &Path, plafond: u64) -> Option<(String, u64)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(chemin).ok()?;
    let m = f.metadata().ok()?;
    if !m.is_file() {
        return None;
    }
    let taille = m.len();
    let debut = taille.saturating_sub(plafond);
    f.seek(SeekFrom::Start(debut)).ok()?;
    let mut o = Vec::new();
    f.by_ref().take(plafond).read_to_end(&mut o).ok()?;
    let mut texte = String::from_utf8_lossy(&o).into_owned();
    if debut > 0 {
        // La première ligne lue est (sans doute) coupée : jamais lue à moitié.
        match texte.find('\n') {
            Some(i) => {
                texte.drain(..=i);
            }
            None => texte.clear(),
        }
    }
    Some((texte, taille))
}

/// Le total des morceaux par dépôt de la DERNIÈRE mise à jour de `appid` dans le texte du journal de contenu de Steam
/// (pur, testé) : les lignes « Downloading <N> chunks for depot <dépôt> » qui suivent la dernière « AppID <appid> update
/// started », jusqu'au début de la mise à jour d'une AUTRE application (ses dépôts ne sont plus les nôtres). `None` :
/// aucune mise à jour de `appid` dans ce texte. Une table vide : la mise à jour a commencé, aucun dépôt annoncé.
pub fn totaux_journal(texte: &str, appid: &str) -> Option<BTreeMap<String, u64>> {
    let debut = format!("AppID {appid} update started");
    let mut totaux: Option<BTreeMap<String, u64>> = None;
    let mut collecte = false;
    for l in texte.lines() {
        // Ce qui suit l'horodatage « [AAAA-MM-JJ hh:mm:ss] ».
        let c = l.split_once("] ").map_or(l, |(_, c)| c).trim();
        if c.starts_with(&debut) {
            totaux = Some(BTreeMap::new());
            collecte = true;
        } else if c.starts_with("AppID ") && c.contains(" update started") {
            collecte = false;
        } else if let (true, Some(t), Some(r)) = (collecte, totaux.as_mut(), c.strip_prefix("Downloading ")) {
            let p: Vec<&str> = r.split_whitespace().collect();
            if p.len() >= 4 && p[1] == "chunks" && p[2] == "for" && p[3] == "depot" {
                if let (Ok(n), Some(d)) = (p[0].parse::<u64>(), p.get(4).filter(|d| !d.is_empty() && d.len() <= 12 && d.bytes().all(|b| b.is_ascii_digit()))) {
                    t.insert(d.to_string(), n);
                }
            }
        }
    }
    totaux
}

/// Les morceaux reçus d'après l'en-tête (4 premiers octets) et la taille d'un `.patch` de Steam (pur, testé). `None` :
/// format inconnu (en-tête qui n'est pas `MO42`, taille sous l'en-tête, pas un multiple d'une entrée, trop gros) : ce
/// fichier ne compte alors que comme signe d'activité.
pub fn morceaux_patch(entete: &[u8], taille: u64) -> Option<u64> {
    let sur = entete == MAGIQUE_PATCH && taille >= ENTETE_PATCH && taille <= PLAFOND_PATCH && (taille - ENTETE_PATCH) % ENTREE_PATCH == 0;
    sur.then(|| (taille - ENTETE_PATCH) / ENTREE_PATCH)
}

/// Un fichier `state_<appid>_<dépôt>.patch` d'un téléchargement Steam en cours.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchSteam {
    pub chemin: PathBuf,
    pub depot: String,
    pub taille: u64,
    pub modifie: Option<SystemTime>,
    /// Les morceaux reçus ; `None` : format inconnu (signe d'activité seulement).
    pub morceaux: Option<u64>,
}

/// Les fichiers `.patch` de `appid` dans `steamapps\downloading` de chaque bibliothèque. La taille et la date viennent
/// des MÉTADONNÉES ; seuls les 4 premiers octets d'un fichier de taille plausible sont lus. Lecture seule.
pub fn patches_steam(bibliotheques: &[PathBuf], appid: &str) -> Vec<PatchSteam> {
    use std::io::Read;
    let prefixe = format!("state_{appid}_");
    let mut l = Vec::new();
    for b in bibliotheques {
        let Ok(entrees) = std::fs::read_dir(b.join("steamapps").join("downloading")) else { continue };
        for e in entrees.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let Some(depot) = n.strip_prefix(&prefixe).and_then(|x| x.strip_suffix(".patch")) else { continue };
            if depot.is_empty() || depot.len() > 12 || !depot.bytes().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            if !m.is_file() {
                continue;
            }
            let taille = m.len();
            let plausible = taille >= ENTETE_PATCH && taille <= PLAFOND_PATCH && (taille - ENTETE_PATCH) % ENTREE_PATCH == 0;
            let mut entete = [0u8; 4];
            let lu = plausible && std::fs::File::open(e.path()).and_then(|mut f| f.read_exact(&mut entete)).is_ok();
            l.push(PatchSteam {
                chemin: e.path(),
                depot: depot.to_string(),
                taille,
                modifie: m.modified().ok(),
                morceaux: if lu { morceaux_patch(&entete, taille) } else { None },
            });
        }
    }
    l
}

/// Le total des morceaux doit être (re)cherché dans le journal : jamais trouvé, ou un dépôt qui reçoit des morceaux est
/// inconnu (annoncé après la dernière lecture), ou en a reçu plus que son total (une nouvelle mise à jour).
fn total_a_chercher(patches: &[PatchSteam], totaux: Option<&BTreeMap<String, u64>>) -> bool {
    let Some(t) = totaux else { return true };
    patches.iter().any(|p| p.morceaux.is_some_and(|n| n > 0 && t.get(&p.depot).is_none_or(|total| n > *total)))
}

/// L'estimation des octets reçus (pur, testé) : `a_telecharger` × morceaux reçus / total des morceaux de la mise à jour,
/// jamais plus que `a_telecharger`. `None` (pas de pourcentage inventé) : rien à télécharger, aucun fichier `.patch`, un
/// fichier au format inconnu, un dépôt qui reçoit sans total connu ou au-delà de son total, total nul.
pub fn estimer_steam(a_telecharger: u64, patches: &[PatchSteam], totaux: &BTreeMap<String, u64>) -> Option<u64> {
    if a_telecharger == 0 || patches.is_empty() {
        return None;
    }
    let mut recus = 0u64;
    for p in patches {
        let n = p.morceaux?;
        if n > 0 {
            if n > *totaux.get(&p.depot)? {
                return None;
            }
            recus = recus.saturating_add(n);
        }
    }
    let total: u64 = totaux.values().fold(0u64, |s, n| s.saturating_add(*n));
    if total == 0 {
        return None;
    }
    Some(((a_telecharger as u128 * recus as u128 / total as u128) as u64).min(a_telecharger))
}

/// Ce que le suivi garde d'une relecture à l'autre pour un téléchargement Steam.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemoSteam {
    /// Le total des morceaux par dépôt, trouvé dans le journal (jamais relu tant qu'il suffit).
    pub totaux: Option<BTreeMap<String, u64>>,
    /// La taille du journal à sa dernière lecture : il n'est relu que s'il a changé depuis.
    pub journal_lu: Option<u64>,
    /// Les fichiers `.patch` vus à la dernière relecture (chemin → taille, date) ; `None` : jamais relus.
    pub signature: Option<BTreeMap<PathBuf, (u64, Option<SystemTime>)>>,
    /// La meilleure estimation déjà faite : (`BytesToDownload` d'alors, octets).
    pub estimation: Option<(u64, u64)>,
}

/// Les mémos des téléchargements Steam suivis, par appid.
pub type MemoireSteam = BTreeMap<String, MemoSteam>;

/// La mesure d'un téléchargement Steam pas fini (testé) : l'acf, sinon l'estimation par les fichiers `.patch` et le
/// journal (`journal` : `content_log.txt`), au plus haut des deux ; et le signe d'activité.
pub fn mesure_steam(a: &AcfSteam, patches: &[PatchSteam], journal: Option<&Path>, memo: &mut MemoSteam) -> Mesure {
    let signature: BTreeMap<PathBuf, (u64, Option<SystemTime>)> = patches.iter().map(|p| (p.chemin.clone(), (p.taille, p.modifie))).collect();
    let active = memo.signature.as_ref().is_some_and(|s| *s != signature);
    memo.signature = Some(signature);
    if let (true, Some(j)) = (total_a_chercher(patches, memo.totaux.as_ref()), journal) {
        let taille = std::fs::metadata(j).ok().filter(|m| m.is_file()).map(|m| m.len());
        if taille.is_some() && taille != memo.journal_lu {
            memo.journal_lu = taille;
            if let Some(t) = lire_fin(j, FIN_JOURNAL).and_then(|(texte, _)| totaux_journal(&texte, &a.appid)) {
                // Un NOUVEAU dépôt annoncé (Steam les annonce un par un, à leur début) agrandit le total : l'estimation
                // gardée n'est plus juste (elle resterait collée à 99 % pendant tout le dépôt suivant), elle repart
                // du calcul (06/12).
                if memo.totaux.as_ref() != Some(&t) {
                    memo.estimation = None;
                }
                memo.totaux = Some(t);
            }
        }
    }
    if memo.estimation.is_some_and(|(total, _)| total != a.a_telecharger) {
        memo.estimation = None;
    }
    let estimee = memo.totaux.as_ref().and_then(|t| estimer_steam(a.a_telecharger, patches, t)).max(memo.estimation.map(|(_, f)| f));
    if let Some(f) = estimee {
        memo.estimation = Some((a.a_telecharger, f));
    }
    let (fait, estimation) = match estimee {
        Some(f) if f >= a.telecharge => (f, true),
        _ => (a.telecharge, false),
    };
    Mesure {
        titre: a.nom.clone().unwrap_or_default(),
        fait: Some(fait),
        total: a.a_telecharger,
        estimation,
        active,
        // L'acf est à 0 (jamais écrit pendant le téléchargement), des fichiers `.patch` sont là, et aucune estimation :
        // pas de « 0 % » trompeur.
        sans_pourcentage: !estimation && a.telecharge == 0 && !patches.is_empty(),
    }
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
    /// Epic : taille du dossier / taille finale ; Steam : les morceaux reçus / leur total (`mesure_steam`). Faux : un
    /// vrai compteur (l'acf de Steam).
    pub estimation: bool,
    /// Un signe d'activité a été vu à cette relecture (Steam : un fichier `.patch` a changé) : jamais « à l'arrêt ».
    pub active: bool,
    /// Aucun pourcentage sûr (Steam sans total de morceaux) : « ⬇ Steam télécharge le jeu… », sans pourcentage.
    pub sans_pourcentage: bool,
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
    /// La dernière mesure n'a pas de pourcentage sûr (Steam sans total de morceaux).
    pub sans_pourcentage: bool,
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
            sans_pourcentage: false,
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
    e.sans_pourcentage = m.sans_pourcentage;
    // Un signe d'activité (Steam écrit ses fichiers `.patch`) vaut une croissance, même sans pourcentage.
    if m.active {
        e.confirme = true;
        e.change_le = maintenant;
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
    /// Le lanceur travaille, mais aucun pourcentage n'est sûr (Steam sans total) : « ⬇ Steam télécharge le jeu… ».
    pub sans_pourcentage: bool,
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
    let sans_pourcentage = e.confirme && e.sans_pourcentage;
    Some(InstallationBoutique {
        boutique: e.boutique.clone(),
        cle: e.cle.clone(),
        titre: e.titre.clone(),
        fait,
        total: if e.confirme { e.total } else { 0 },
        pourcent: if e.confirme && !sans_pourcentage { pourcentage(fait, e.total) } else { 0 },
        estimation: e.estimation,
        arret: e.a_l_arret(maintenant),
        sans_pourcentage,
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
    /// Les données du NOUVEAU lanceur Epic (eglv2 : `installations.jsonl`, `download\queue.json`) ; alors
    /// `manifestes_epic` est vide (un seul format lu).
    pub donnees_epic_v2: Option<PathBuf>,
    /// Les bibliothèques Steam.
    pub bibliotheques_steam: Vec<PathBuf>,
    /// Le journal de contenu de Steam (`<dossier de Steam>\logs\content_log.txt`) : le total des morceaux.
    pub journal_steam: Option<PathBuf>,
}

impl Sources {
    /// Les dossiers des lanceurs de CE PC (registre).
    pub fn du_pc() -> Sources {
        let donnees = crate::boutiques::dossier_donnees_epic();
        let nouveau = donnees.as_deref().is_some_and(crate::boutiques::format_nouveau_epic);
        let ancien = donnees.clone().filter(|_| !nouveau);
        let steam = crate::boutiques::dossier_steam();
        Sources {
            manifestes_epic: ancien.as_ref().map(|d| d.join("Manifests")),
            repli_epic: ancien.as_deref().map(crate::boutiques::repli_epic).unwrap_or_default(),
            donnees_epic_v2: donnees.filter(|_| nouveau),
            bibliotheques_steam: steam.as_deref().map(crate::boutiques::bibliotheques_steam).unwrap_or_default(),
            journal_steam: steam.map(|s| s.join("logs").join("content_log.txt")),
        }
    }
}

/// Une relecture : les mesures et les installations finies des clés `cles` (« epic:<AppName> », « steam:<appid> »),
/// et si un parcours de dossier a été lent. Seuls les dossiers des installations EN COURS qui correspondent à une clé
/// sont parcourus. `memoire` : ce que le suivi garde des téléchargements Steam (total des morceaux, fichiers `.patch`).
pub fn relire(sources: &Sources, cles: &BTreeSet<String>, memoire: &mut MemoireSteam) -> (BTreeMap<String, Mesure>, BTreeSet<String>, bool) {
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
            mesures.insert(format!("epic:{app}"), Mesure { titre: p.nom.clone(), fait, total: p.taille_finale, estimation: true, active: false, sans_pourcentage: false });
        }
        // Le manifeste COMPLET (jeu installé, dossier présent) : fini. (Des fichiers de quelques Ko, lus seulement
        // quand une installation Epic est suivie.)
        for j in crate::boutiques::installes_epic(manifestes, &sources.repli_epic) {
            if epic.contains(j.app.as_str()) {
                finies.insert(format!("epic:{}", j.app));
            }
        }
    }
    if let (false, Some(donnees)) = (epic.is_empty(), &sources.donnees_epic_v2) {
        // La file illisible (Epic l'écrit à cet instant) : rien n'est conclu à ce tour.
        if let Some(file) = crate::boutiques::file_epic_v2(donnees) {
            let lignes = crate::boutiques::installations_epic_v2(donnees);
            let (m, f) = mesures_epic_v2(&file, lignes.as_deref(), || crate::boutiques::catalogue_epic_v2(donnees), &epic, |d| {
                let debut = Instant::now();
                let t = taille_dossier(d, PARCOURS_MAX);
                lent |= debut.elapsed() > PARCOURS_LENT;
                t
            });
            mesures.extend(m);
            finies.extend(f);
        }
    }
    for (appid, a) in acfs_steam(&sources.bibliotheques_steam, &steam) {
        let cle = format!("steam:{appid}");
        if a.fini() {
            finies.insert(cle);
        } else if a.a_telecharger > 0 || !crate::boutiques::steam_installe(a.etat) {
            // Steam n'écrit pas `BytesDownloaded` pendant le téléchargement (06/12) : ses fichiers `.patch` et son journal.
            let patches = patches_steam(&sources.bibliotheques_steam, &appid);
            let memo = memoire.entry(appid.clone()).or_default();
            mesures.insert(cle, mesure_steam(&a, &patches, sources.journal_steam.as_deref(), memo));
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
        // Le total des morceaux et les fichiers `.patch` des téléchargements Steam suivis.
        let mut memoire = MemoireSteam::new();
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
            let (mesures, finies, lent) = relire(&sources.as_ref().expect("lues juste avant").1, &cles, &mut memoire);
            rythme = if lent { RYTHME_LENT } else { RYTHME };
            // Le tour ET l'envoi sous le verrou : un oubli (changement de profil) ne peut pas passer entre les deux, et
            // un état d'avant l'oubli n'est jamais envoyé.
            let i = &mut *self.verrou();
            if i.generation != generation {
                memoire.clear();
                continue;
            }
            let etat = tour(&mut i.entrees, &cles, &mesures, &finies, maintenant());
            // Un téléchargement Steam qui n'est plus suivi (fini, oublié) : son mémo aussi.
            memoire.retain(|appid, _| i.entrees.contains_key(&format!("steam:{appid}")));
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
        Mesure { titre: "Skyrim".into(), fait: Some(fait), total: 1000, estimation: true, active: false, sans_pourcentage: false }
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
        let m = Mesure { titre: "Portal 2".into(), fait: Some(0), total: 500, estimation: false, active: false, sans_pourcentage: false };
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
        let inconnue = Mesure { titre: "Skyrim".into(), fait: None, total: 1000, estimation: true, active: false, sans_pourcentage: false };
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
        let sources =
            Sources { manifestes_epic: Some(manifestes.clone()), repli_epic: Default::default(), donnees_epic_v2: None, bibliotheques_steam: vec![b.clone(), sans_dossier], journal_steam: None };
        let cles: BTreeSet<String> = ["epic:Flour", "epic:Terra", "epic:Vide", "steam:620", "steam:400", "steam:300"].iter().map(|s| s.to_string()).collect();
        let (mesures, finies, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert_eq!(mesures.get("epic:Flour"), Some(&Mesure { titre: "Skyrim Special Edition".into(), fait: Some(250), total: 1000, estimation: true, active: false, sans_pourcentage: false }));
        assert_eq!(mesures.get("epic:Vide").map(|m| m.fait), Some(None));
        assert_eq!(mesures.get("steam:620"), Some(&Mesure { titre: "Portal 2".into(), fait: Some(420), total: 1000, estimation: false, active: false, sans_pourcentage: false }));
        assert!(!mesures.contains_key("epic:Fortnite") && !mesures.contains_key("steam:500"), "seulement les clés suivies");
        assert_eq!(finies, ["epic:Terra".to_string(), "steam:400".to_string()].into(), "un acf « fini » sans dossier du jeu n'est jamais une fin");
        // Lecture seule : rien n'a changé chez Epic ni chez Steam.
        assert_eq!(std::fs::read_to_string(manifestes.join("Pending/A.item")).unwrap(), item("Flour", &jeu, true, 1000));
        assert_eq!(std::fs::read_to_string(b.join("steamapps/appmanifest_620.acf")).unwrap(), acf("620", 1026, 1000, 420));
        // Un manifeste trop gros n'est pas lu.
        std::fs::write(b.join("steamapps/appmanifest_620.acf"), format!("{}{}", acf("620", 1026, 1000, 420), " ".repeat(PLAFOND_ACF as usize))).unwrap();
        let (mesures, _, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert!(!mesures.contains_key("steam:620"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Une ligne de `installations.jsonl` du nouveau lanceur Epic (forme du relevé du 10/12 ; `version` et
    /// `pendingVersion` ABSENTS quand ils sont `None`, comme Epic les omet).
    fn ligne_v2(id: &str, app: &str, dossier: &Path, complete: bool, version: Option<&str>, attente: Option<&str>, parent: Option<&str>, exe: &str) -> String {
        let mut v = serde_json::json!({"installationId": id, "complete": complete, "dir": dossier.to_string_lossy(), "platform": "Windows",
            "namespace": "ca4058f18b0a4a9e9e2ccc28f7f33000", "itemId": format!("item{app}"), "artifactId": app, "tags": [""],
            "sidecar": {"revision": 0}, "launchCommand": "", "launchExecutable": exe, "writtenAt": "2026-12-10T20:37:56Z"});
        for (k, x) in [("version", version), ("pendingVersion", attente), ("parentInstallationId", parent)] {
            if let Some(x) = x {
                v[k] = x.into();
            }
        }
        v.to_string()
    }

    /// La file du nouveau lanceur avec une opération (forme du relevé du 10/12 : Kingdom Come et un DLC).
    fn file_v2(app: &str, dossier: &Path, kind: &str, state: &str, octets: u64) -> String {
        serde_json::json!({"version": 1, "operations": [{"op_id": 5380742637340948754u64,
            "app_id": {"namespaceId": "ca4058f18b0a4a9e9e2ccc28f7f33000", "itemId": format!("item{app}"), "appName": app},
            "kind": kind, "priority": "Normal", "volume": "D:\\", "state": state, "install": null, "operation_id": "abaf3873",
            "dir": dossier.to_string_lossy(), "secondary_actions": [{"appId": {"namespaceId": "ca", "itemId": "i2", "appName": format!("{app}SoundPack")}, "tags": null}],
            "trigger": "user", "expected_bytes": octets}]})
        .to_string()
    }

    #[test]
    fn le_nouveau_lanceur_epic_se_suit_par_sa_file_et_finit_quand_le_jeu_est_installe() {
        let d = dossier("eglv2");
        let jeu = d.join("Jeux").join("KingdomComeDeliverance");
        std::fs::create_dir_all(jeu.join(".egstore")).unwrap();
        std::fs::write(jeu.join("data.pak"), vec![0u8; 298]).unwrap();
        std::fs::create_dir_all(jeu.join("bin/Win64MasterMasterEpicPGO")).unwrap();
        std::fs::write(jeu.join("bin/Win64MasterMasterEpicPGO/KingdomCome.exe"), b"MZ").unwrap();
        std::fs::create_dir_all(d.join("donnees/download")).unwrap();
        std::fs::create_dir_all(d.join("donnees/cache/prod")).unwrap();
        std::fs::write(
            d.join("donnees/cache/prod/catalog-cache.json"),
            serde_json::json!({"schemaVersion": 1, "locale": "fr", "items": {"itemEel": {"cachedAt": 1, "expiresAt": 2, "item": {"title": "Kingdom Come Deliverance", "categories": [{"path": "games"}]}}}}).to_string(),
        )
        .unwrap();
        // `entries` : les 2 lignes écrites au compactage ; les lignes ajoutées à la fin ne le changent pas.
        let entete = "{\"version\":1,\"writtenAt\":\"2026-12-10T20:34:06Z\",\"entries\":2}\n";
        let exe = "bin/Win64MasterMasterEpicPGO/KingdomCome.exe";
        // En cours (relevé réel) : la ligne du jeu SANS version, avec pendingVersion ; son DLC ; l'opération active.
        let en_cours = format!(
            "{entete}{}\n{}\n",
            ligne_v2("99F3", "Eel", &jeu, false, None, Some("1.9.8b"), None, exe),
            ligne_v2("448F", "EelSoundPack", &jeu, false, None, Some("1.9.8"), Some("99F3"), "")
        );
        std::fs::write(d.join("donnees/installations.jsonl"), &en_cours).unwrap();
        std::fs::write(d.join("donnees/download/queue.json"), file_v2("Eel", &jeu, "Install", "Active", 1000)).unwrap();
        let sources = Sources { donnees_epic_v2: Some(d.join("donnees")), ..Default::default() };
        let cles: BTreeSet<String> = ["epic:Eel".to_string()].into();
        let (mesures, finies, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert_eq!(
            mesures.get("epic:Eel"),
            Some(&Mesure { titre: "Kingdom Come Deliverance".into(), fait: Some(300), total: 1000, estimation: true, active: false, sans_pourcentage: false })
        );
        assert!(finies.is_empty());
        // Une autre opération (forme inconnue) : suivie, sans pourcentage.
        std::fs::write(d.join("donnees/download/queue.json"), file_v2("Eel", &jeu, "Install", "Paused", 1000)).unwrap();
        assert!(relire(&sources, &cles, &mut MemoireSteam::new()).0["epic:Eel"].sans_pourcentage);
        // La FIN (relevé réel) : la file vide, et une ligne complete:true AJOUTÉE pour le même installationId.
        let fin = format!(
            "{en_cours}{}\n{}\n",
            ligne_v2("99F3", "Eel", &jeu, true, Some("1.9.8b"), None, None, exe),
            ligne_v2("448F", "EelSoundPack", &jeu, true, Some("1.9.8"), None, Some("99F3"), "")
        );
        std::fs::write(d.join("donnees/installations.jsonl"), &fin).unwrap();
        // La file encore là : jamais fini (et le jeu avait une version : une mise à jour, sans pourcentage).
        std::fs::write(d.join("donnees/download/queue.json"), file_v2("Eel", &jeu, "Install", "Active", 1000)).unwrap();
        let (mesures, finies, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert!(finies.is_empty() && mesures["epic:Eel"].sans_pourcentage, "déjà une version : pas de pourcentage");
        // Le jeu nommé seulement comme DLC d'une autre opération : pas fini non plus.
        std::fs::write(d.join("donnees/download/queue.json"), file_v2("Autre", &jeu, "Install", "Active", 1000).replace("AutreSoundPack", "Eel")).unwrap();
        assert!(relire(&sources, &cles, &mut MemoireSteam::new()).1.is_empty());
        std::fs::write(d.join("donnees/download/queue.json"), "{\n  \"version\": 1,\n  \"operations\": []\n}").unwrap();
        let (mesures, finies, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert!(mesures.is_empty());
        assert_eq!(finies, ["epic:Eel".to_string()].into());
        // Sans fichier de file du tout : aussi une file vide.
        std::fs::remove_file(d.join("donnees/download/queue.json")).unwrap();
        assert_eq!(relire(&sources, &cles, &mut MemoireSteam::new()).1.len(), 1);
        // Une file illisible (en cours d'écriture) : rien n'est conclu à ce tour.
        std::fs::write(d.join("donnees/download/queue.json"), "{\"version\":1,\"operations\":[").unwrap();
        let (mesures, finies, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert!(mesures.is_empty() && finies.is_empty());
        // installations.jsonl en cours d'écriture (pas de saut de ligne final) : jamais fini à ce tour.
        std::fs::write(d.join("donnees/download/queue.json"), "{\"version\":1,\"operations\":[]}").unwrap();
        std::fs::write(d.join("donnees/installations.jsonl"), fin.trim_end()).unwrap();
        assert!(relire(&sources, &cles, &mut MemoireSteam::new()).1.is_empty());
        // Lecture seule : rien n'a changé chez Epic.
        assert_eq!(std::fs::read_to_string(d.join("donnees/installations.jsonl")).unwrap(), fin.trim_end());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// RÉEL, LECTURE SEULE : ce que le suivi lit d'Epic sur ce PC (les sources, puis une relecture pour chaque jeu
    /// Epic installé et chaque opération en file ; seuls les dossiers des opérations en cours sont parcourus).
    /// `cargo test --lib essai_suivi_epic_du_pc -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn essai_suivi_epic_du_pc() {
        let s = Sources::du_pc();
        println!("ancien format : {:?} ; nouveau format : {:?}", s.manifestes_epic, s.donnees_epic_v2);
        let mut cles: BTreeSet<String> = crate::boutiques::installes_epic_du_pc().unwrap_or_default().iter().map(|j| format!("epic:{}", j.app)).collect();
        if let Some(file) = s.donnees_epic_v2.as_deref().and_then(crate::boutiques::file_epic_v2) {
            println!("file : {} opération(s)", file.len());
            cles.extend(operations_epic_v2(&file).into_keys().map(|a| format!("epic:{a}")));
        }
        let (mesures, finies, lent) = relire(&s, &cles, &mut MemoireSteam::new());
        println!("clés : {cles:?}\nmesures : {mesures:?}\nfinies : {finies:?}\nparcours lent : {lent}");
    }

    #[test]
    fn une_operation_epic_sans_dossier_mesurable_ou_sans_total_n_a_pas_de_pourcentage() {
        let ops = operations_epic_v2(&[
            serde_json::json!({"app_id": {"appName": "A", "itemId": "x"}, "kind": "Install", "state": "Active", "dir": "relatif", "expected_bytes": 5}),
            serde_json::json!({"app_id": {"appName": "a/../b"}, "kind": "Install", "state": "Active", "dir": r"D:\Jeux\B", "expected_bytes": 5}),
            serde_json::json!({"app_id": {"appName": "C"}, "kind": "Install", "state": "Active", "dir": r"D:\Jeux\C"}),
            serde_json::json!({"app_id": {"appName": "C"}, "kind": "Uninstall", "state": "Active", "dir": r"D:\Jeux\Autre", "expected_bytes": 9}),
        ]);
        assert_eq!(ops.keys().collect::<Vec<_>>(), ["C"], "dossier relatif et AppName douteux écartés");
        assert_eq!((ops["C"].total, ops["C"].installation, ops["C"].dossier.clone()), (0, true, PathBuf::from(r"D:\Jeux\C")), "la première gagne");
        let file = [serde_json::json!({"app_id": {"appName": "C"}, "kind": "Install", "state": "Active", "dir": r"D:\Jeux\C"})];
        let epic: BTreeSet<&str> = ["C"].into();
        let (m, _) = mesures_epic_v2(&file, None, || None, &epic, |_| Some(1));
        assert!(m["epic:C"].sans_pourcentage, "total inconnu");
        assert_eq!(m["epic:C"].titre, "", "sans titre : celui de la carte reste");
        // Aucune opération suivie : le catalogue n'est jamais lu.
        let (m, f) = mesures_epic_v2(&file, None, || panic!("jamais lu"), &BTreeSet::new(), |_| panic!("jamais parcouru"));
        assert!(m.is_empty() && f.is_empty());
    }

    #[test]
    fn le_suivi_epic_juge_la_mise_a_jour_dans_le_dossier_de_l_operation_et_finit_comme_la_liste_des_installes() {
        let d = dossier("eglv2-filtre");
        let jeu = d.join("Jeux").join("KCD");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::write(jeu.join("KingdomCome.exe"), b"MZ").unwrap();
        let ligne = |dir: &Path, complete: bool| {
            serde_json::json!({"installationId": "A", "complete": complete, "dir": dir.to_string_lossy(), "namespace": "ns", "itemId": "itemEel",
                "artifactId": "Eel", "version": "1.0", "launchExecutable": "KingdomCome.exe"})
        };
        let file = [serde_json::json!({"app_id": {"appName": "Eel", "itemId": "itemEel"}, "kind": "Install", "state": "Active",
            "dir": jeu.to_string_lossy(), "expected_bytes": 1000})];
        let epic: BTreeSet<&str> = ["Eel"].into();
        let mesure = |lignes: &[Value]| mesures_epic_v2(&file, Some(lignes), || None, &epic, |_| Some(1)).0["epic:Eel"].sans_pourcentage;
        // Installé et complet dans CE dossier : une mise à jour, sans pourcentage.
        assert!(mesure(&[ligne(&jeu, true)]));
        // Le même jeu installé AILLEURS, ou ici mais pas complet : une vraie installation, avec pourcentage.
        assert!(!mesure(&[ligne(&d.join("Ailleurs"), true)]));
        assert!(!mesure(&[ligne(&jeu, false)]));
        // La fin suit le filtre de la liste des installés, catalogue compris.
        let vide: [Value; 0] = [];
        let fin = |catalogue: Option<BTreeMap<String, Value>>| mesures_epic_v2(&vide, Some(&[ligne(&jeu, true)]), || catalogue, &epic, |_| None).1;
        assert_eq!(fin(None), ["epic:Eel".to_string()].into());
        let pas_un_jeu: BTreeMap<String, Value> = [("itemEel".to_string(), serde_json::json!({"title": "Outil", "categories": [{"path": "applications"}]}))].into();
        assert!(fin(Some(pas_un_jeu)).is_empty(), "un article qui n'est pas un jeu : jamais « installé : Jouer »");
        // Le programme absent (désinstallé, dossier resté) : pas fini.
        std::fs::remove_file(jeu.join("KingdomCome.exe")).unwrap();
        assert!(fin(None).is_empty());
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

    // ---- Steam : fichiers `.patch` et journal de contenu (relevé réel du 06/12) ----

    /// Un fichier `.patch` de Steam avec `n` morceaux reçus (en-tête du relevé réel d'un dépôt actif).
    fn patch(n: usize) -> Vec<u8> {
        let mut o = vec![0x4d, 0x4f, 0x34, 0x32, 0, 0, 0, 0, 0x4f, 0x32, 0x5f, 0x68, 0x77, 0x3c, 0xd5, 0x39, 0xff, 0x02, 0x15, 0x7b, 0x09, 0, 0, 0];
        for _ in 0..n {
            o.extend_from_slice(&[0xc0, 0x71, 0xf4, 0x0e, 0xa7, 0xf5, 0x34, 0xda, 0xa4, 0xbd, 0xed, 0x2b, 0x07, 0x55, 0xb7, 0xa2, 0xcd, 0x72, 0xda, 0xe5, 0x04, 0x01, 0x00, 0x00]);
        }
        o
    }

    /// Un extrait du journal : une ANCIENNE mise à jour du même jeu, la dernière (lignes réelles du 06/12), puis celle
    /// d'une autre application.
    const JOURNAL: &str = "[2026-12-01 10:00:00] AppID 920210 update started : download 0/10, store 0/0, reuse 0/0, delta 0/0, stage 0/10 \n\
[2026-12-01 10:00:00] Downloading 999 chunks for depot 920211 (1)\n\
[2026-12-06 19:15:21] AppID 920210 update started : download 0/39109239728, store 0/0, reuse 0/0, delta 0/0, stage 0/40804920035 \n\
[2026-12-06 19:15:21] AppID 920210 state changed : Update Required,Update Queued,Update Optional,Update Running,Update Started,\n\
[2026-12-06 19:15:21] Downloading 40195 chunks for depot 920211 (4167303513751106127)\n\
[2026-12-06 19:16:29] Current download rate: 845.845 Mbps\n\
[2026-12-06 19:21:26] Downloading 1 chunks for depot 1353940 (5153048567318158062)\n\
[2026-12-06 19:21:27] Downloading 16 chunks for depot 1353942 (8313614714027119494)\n\
[2026-12-06 19:30:00] AppID 620 update started : download 0/5, store 0/0, reuse 0/0, delta 0/0, stage 0/5 \n\
[2026-12-06 19:30:00] Downloading 77 chunks for depot 621 (1)\n";

    #[test]
    fn le_journal_donne_les_totaux_de_la_derniere_mise_a_jour() {
        let t = totaux_journal(JOURNAL, "920210").expect("mise à jour trouvée");
        let attendu: BTreeMap<String, u64> = [("920211".to_string(), 40195), ("1353940".to_string(), 1), ("1353942".to_string(), 16)].into();
        assert_eq!(t, attendu, "la dernière mise à jour seulement, plusieurs dépôts, jamais ceux d'une autre application");
        assert_eq!(totaux_journal(JOURNAL, "620"), Some([("621".to_string(), 77)].into()));
        assert_eq!(totaux_journal(JOURNAL, "92021"), None, "un appid préfixe d'un autre n'est pas lui");
        assert_eq!(totaux_journal("[2026-12-06 19:15:21] Current download rate: 1 Mbps\n", "920210"), None);
        assert_eq!(totaux_journal("[2026-12-06 19:15:21] AppID 920210 update started : download 0/1\n", "920210"), Some(BTreeMap::new()), "commencée, aucun dépôt annoncé");
        assert_eq!(
            totaux_journal("[x] AppID 920210 update started\r\n[x] Downloading 12 chunks for depot 920211 (4)\r\n", "920210"),
            Some([("920211".to_string(), 12)].into()),
            "fins de ligne CRLF"
        );
    }

    #[test]
    fn seule_la_fin_du_journal_est_lue() {
        let d = dossier("fin-journal");
        let f = d.join("content_log.txt");
        std::fs::write(&f, "ligne un\nligne deux\nligne trois\n").unwrap();
        assert_eq!(lire_fin(&f, 1024), Some(("ligne un\nligne deux\nligne trois\n".to_string(), 32)), "petit fichier : en entier");
        assert_eq!(lire_fin(&f, 14), Some(("ligne trois\n".to_string(), 32)), "la ligne coupée au début n'est jamais lue");
        assert_eq!(lire_fin(&f, 5), Some((String::new(), 32)));
        assert_eq!(lire_fin(&d.join("absent.txt"), 1024), None);
        assert_eq!(lire_fin(&d, 1024), None, "un dossier n'est pas un journal");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_patch_steam_se_compte_par_sa_taille_et_son_entete() {
        assert_eq!(morceaux_patch(b"MO42", 24), Some(0), "un dépôt sans rien à télécharger : 24 octets (relevé réel)");
        assert_eq!(morceaux_patch(b"MO42", 24 + 24 * 40039), Some(40039));
        assert_eq!(morceaux_patch(b"MO43", 48), None, "en-tête inconnu : format changé par Valve");
        assert_eq!(morceaux_patch(b"MO42", 50), None, "taille qui n'est pas un multiple d'une entrée");
        assert_eq!(morceaux_patch(b"MO42", 10), None, "plus petit que l'en-tête");
        assert_eq!(morceaux_patch(b"MO42", PLAFOND_PATCH + 24), None, "trop gros");
        assert_eq!(morceaux_patch(b"MO", 48), None);
    }

    #[test]
    fn les_patchs_steam_d_un_jeu_se_lisent_en_lecture_seule() {
        let d = dossier("patchs");
        let b = bibliotheque(&d, "Steam", false);
        let dl = b.join("steamapps/downloading");
        std::fs::create_dir_all(dl.join("920210")).unwrap();
        std::fs::write(dl.join("state_920210_920211.patch"), patch(3)).unwrap();
        std::fs::write(dl.join("state_920210_1353940.patch"), patch(0)).unwrap();
        let mut mauvais = patch(2);
        mauvais[3] = b'3';
        std::fs::write(dl.join("state_920210_1353941.patch"), &mauvais).unwrap();
        let mut bancal = patch(1);
        bancal.push(0);
        std::fs::write(dl.join("state_920210_1353942.patch"), &bancal).unwrap();
        std::fs::write(dl.join("state_620_621.patch"), patch(5)).unwrap();
        std::fs::write(dl.join("state_920210_abc.patch"), patch(5)).unwrap();
        std::fs::write(dl.join("state_9202100_1.patch"), patch(5)).unwrap();
        let mut l = patches_steam(&[b.clone(), d.join("absente")], "920210");
        l.sort_by(|a, b| a.depot.cmp(&b.depot));
        let vus: Vec<(&str, Option<u64>)> = l.iter().map(|p| (p.depot.as_str(), p.morceaux)).collect();
        assert_eq!(vus, vec![("1353940", Some(0)), ("1353941", None), ("1353942", None), ("920211", Some(3))], "en-tête invalide, taille bancale : signe d'activité seulement");
        assert_eq!(l[3].taille, 24 + 3 * 24);
        assert!(l[3].modifie.is_some());
        assert_eq!(std::fs::read(dl.join("state_920210_920211.patch")).unwrap(), patch(3), "lecture seule");
        let _ = std::fs::remove_dir_all(&d);
    }

    fn p(depot: &str, morceaux: Option<u64>) -> PatchSteam {
        PatchSteam { chemin: PathBuf::from(format!("state_1_{depot}.patch")), depot: depot.into(), taille: 24 + 24 * morceaux.unwrap_or(0), modifie: None, morceaux }
    }

    #[test]
    fn l_estimation_steam_suit_les_morceaux_recus() {
        let totaux: BTreeMap<String, u64> = [("920211".to_string(), 40195)].into();
        // Relevé réel : 20 482 morceaux sur 40 195 à 19:18:25, 39 109 239 728 octets à télécharger.
        let f = estimer_steam(39_109_239_728, &[p("920211", Some(20482)), p("1353940", Some(0))], &totaux).expect("estimée");
        assert_eq!(pourcentage(f, 39_109_239_728), 50);
        assert_eq!(estimer_steam(1000, &[p("920211", Some(40195))], &totaux).map(|f| pourcentage(f, 1000)), Some(99), "jamais 100 % avant la fin");
        assert_eq!(estimer_steam(1000, &[p("920211", Some(10)), p("9", None)], &totaux), None, "un fichier au format inconnu : pas de pourcentage");
        assert_eq!(estimer_steam(1000, &[p("777", Some(10))], &totaux), None, "un dépôt sans total : pas de pourcentage");
        assert_eq!(estimer_steam(1000, &[p("920211", Some(50_000))], &totaux), None, "plus que le total : pas de pourcentage");
        assert_eq!(estimer_steam(1000, &[], &totaux), None, "aucun fichier");
        assert_eq!(estimer_steam(0, &[p("920211", Some(10))], &totaux), None, "rien à télécharger");
        assert_eq!(estimer_steam(1000, &[p("920211", Some(0))], &BTreeMap::new()), None, "total nul");
        assert_eq!(estimer_steam(u64::MAX, &[p("920211", Some(40195))], &totaux), Some(u64::MAX), "pas de débordement");
    }

    fn acf_steam(a_telecharger: u64, telecharge: u64) -> AcfSteam {
        AcfSteam { appid: "920210".into(), nom: Some("LEGO Star Wars".into()), etat: 1026, a_telecharger, telecharge, installdir: "LEGO".into(), dossier_present: false }
    }

    #[test]
    fn la_mesure_steam_estime_avec_le_journal_et_ne_le_relit_pas() {
        let d = dossier("mesure-steam");
        let b = bibliotheque(&d, "Steam", false);
        let dl = b.join("steamapps/downloading");
        std::fs::create_dir_all(&dl).unwrap();
        let journal = d.join("content_log.txt");
        std::fs::write(&journal, JOURNAL).unwrap();
        // Total : 40 195 + 1 + 16 = 40 212 morceaux.
        std::fs::write(dl.join("state_920210_920211.patch"), patch(20106)).unwrap();
        let mut memo = MemoSteam::default();
        let a = acf_steam(40_212_000, 0);
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert_eq!((m.fait, m.total, m.estimation, m.sans_pourcentage, m.active), (Some(20_106_000), 40_212_000, true, false, false));
        assert_eq!(m.titre, "LEGO Star Wars");
        // Le journal est remplacé par n'importe quoi : il n'est plus relu (le total suffit).
        std::fs::write(&journal, "rien").unwrap();
        std::fs::write(dl.join("state_920210_920211.patch"), patch(30000)).unwrap();
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert_eq!((m.fait, m.estimation, m.active), (Some(30_000_000), true, true));
        // Le dépôt fini perd son fichier : l'estimation est gardée au plus haut (jamais un recul).
        std::fs::remove_file(dl.join("state_920210_920211.patch")).unwrap();
        std::fs::write(dl.join("state_920210_1353940.patch"), patch(0)).unwrap();
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert_eq!((m.fait, m.estimation, m.sans_pourcentage), (Some(30_000_000), true, false));
        // Lecture seule : rien n'a changé chez Steam.
        assert_eq!(std::fs::read_to_string(&journal).unwrap(), "rien");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn la_mesure_steam_garde_le_plus_haut_de_l_acf_et_de_l_estimation() {
        let totaux: BTreeMap<String, u64> = [("920211".to_string(), 100)].into();
        let mut memo = MemoSteam { totaux: Some(totaux), ..Default::default() };
        // L'acf est écrit (après une pause) et dit plus que l'estimation : l'acf, un vrai compteur.
        let m = mesure_steam(&acf_steam(1000, 600), &[p("920211", Some(40))], None, &mut memo);
        assert_eq!((m.fait, m.estimation), (Some(600), false));
        // L'estimation dépasse l'acf : l'estimation.
        let m = mesure_steam(&acf_steam(1000, 600), &[p("920211", Some(70))], None, &mut memo);
        assert_eq!((m.fait, m.estimation), (Some(700), true));
        // Un autre total d'octets (nouvelle mise à jour) : l'ancienne estimation ne compte plus.
        let m = mesure_steam(&acf_steam(5000, 0), &[p("920211", Some(10))], None, &mut memo);
        assert_eq!((m.fait, m.estimation), (Some(500), true));
    }

    #[test]
    fn sans_total_steam_ne_donne_qu_un_signe_d_activite() {
        let d = dossier("activite");
        let b = bibliotheque(&d, "Steam", false);
        let dl = b.join("steamapps/downloading");
        std::fs::create_dir_all(&dl).unwrap();
        let journal = d.join("content_log.txt");
        let ligne = "[2026-12-06 19:16:29] Current download rate: 845.845 Mbps\n";
        std::fs::write(&journal, ligne).unwrap();
        std::fs::write(dl.join("state_920210_920211.patch"), patch(10)).unwrap();
        let a = acf_steam(1000, 0);
        let mut memo = MemoSteam::default();
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert_eq!((m.fait, m.estimation, m.sans_pourcentage, m.active), (Some(0), false, true, false), "pas de pourcentage inventé ; première lecture : pas encore d'activité");
        assert_eq!(memo.journal_lu, Some(ligne.len() as u64));
        std::fs::write(dl.join("state_920210_920211.patch"), patch(11)).unwrap();
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert!(m.active && m.sans_pourcentage, "le fichier a bougé : Steam travaille");
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert!(!m.active, "rien n'a bougé");
        // Un format inconnu (Valve a changé) : signe d'activité quand même.
        std::fs::write(dl.join("state_920210_920211.patch"), [b'X'; 53]).unwrap();
        let m = mesure_steam(&a, &patches_steam(std::slice::from_ref(&b), "920210"), Some(&journal), &mut memo);
        assert!(m.active && m.sans_pourcentage);
        // Aucun fichier `.patch` (Steam en file d'attente) : le 0 % de l'acf, comme avant.
        std::fs::remove_file(dl.join("state_920210_920211.patch")).unwrap();
        let m = mesure_steam(&a, &[], Some(&journal), &mut memo);
        assert!(!m.sans_pourcentage);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_total_qui_manque_est_recherche_seulement_si_le_journal_a_change() {
        let d = dossier("recherche");
        let journal = d.join("content_log.txt");
        std::fs::write(&journal, "[x] AppID 920210 update started\n").unwrap();
        let mut memo = MemoSteam::default();
        let patches = [p("920211", Some(5))];
        let m = mesure_steam(&acf_steam(1000, 0), &patches, Some(&journal), &mut memo);
        assert!(m.sans_pourcentage, "commencée, dépôt pas encore annoncé");
        // Le dépôt est annoncé : le journal a grossi, il est relu.
        std::fs::write(&journal, "[x] AppID 920210 update started\n[x] Downloading 10 chunks for depot 920211 (1)\n").unwrap();
        let m = mesure_steam(&acf_steam(1000, 0), &patches, Some(&journal), &mut memo);
        assert_eq!((m.fait, m.estimation), (Some(500), true));
        // Un nouveau dépôt reçoit sans total, journal de même taille : jamais relu (pas de lecture à chaque tour).
        let taille = std::fs::metadata(&journal).unwrap().len();
        std::fs::write(&journal, "x".repeat(taille as usize)).unwrap();
        let m = mesure_steam(&acf_steam(1000, 0), &[p("920211", Some(5)), p("1353940", Some(1))], Some(&journal), &mut memo);
        assert_eq!(memo.totaux, Some([("920211".to_string(), 10)].into()), "le total gardé n'est pas remplacé");
        assert_eq!((m.fait, m.estimation), (Some(500), true), "l'estimation déjà faite reste (au plus haut)");
        assert!(total_a_chercher(&[p("1353940", Some(1))], memo.totaux.as_ref()));
        assert!(!total_a_chercher(&[p("920211", Some(10)), p("1353940", Some(0))], memo.totaux.as_ref()));
        assert!(total_a_chercher(&[p("920211", Some(11))], memo.totaux.as_ref()), "plus que le total : nouvelle mise à jour");
        assert!(total_a_chercher(&[], None), "jamais trouvé");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_nouveau_depot_annonce_fait_repartir_l_estimation_du_calcul() {
        let d = dossier("nouveau-depot");
        let journal = d.join("content_log.txt");
        let un = "[x] AppID 920210 update started\n[x] Downloading 100 chunks for depot 920211 (1)\n";
        std::fs::write(&journal, un).unwrap();
        let mut memo = MemoSteam::default();
        // Le 1er dépôt est presque fini : 99 % du total connu.
        let m = mesure_steam(&acf_steam(2000, 0), &[p("920211", Some(99))], Some(&journal), &mut memo);
        assert_eq!(m.fait, Some(1980));
        // Le 2e dépôt (aussi gros) est annoncé et commence : l'estimation redescend à la moitié, jamais collée à 99 %.
        std::fs::write(&journal, format!("{un}[x] Downloading 100 chunks for depot 920212 (2)\n")).unwrap();
        let m = mesure_steam(&acf_steam(2000, 0), &[p("920211", Some(100)), p("920212", Some(2))], Some(&journal), &mut memo);
        assert_eq!((m.fait, m.estimation), (Some(1020), true));
        let _ = std::fs::remove_dir_all(&d);
    }

    fn mesure_steam_brute(fait: u64, active: bool, sans_pourcentage: bool) -> Mesure {
        Mesure { titre: "LEGO".into(), fait: Some(fait), total: 1000, estimation: !sans_pourcentage, active, sans_pourcentage }
    }

    #[test]
    fn un_patch_qui_bouge_empeche_l_arret_et_un_patch_immobile_le_laisse_venir() {
        let mut e = Entree::nouvelle("steam", "920210", "LEGO", Some(100), 100);
        avancer(&mut e, Some(&mesure_steam_brute(0, false, true)), false, 100);
        let v = vue(&e, 100).expect("montrée");
        assert_eq!((v.sans_pourcentage, v.pourcent, v.attente, v.arret), (true, 0, false, false), "« ⬇ Steam télécharge le jeu… » sans pourcentage");
        for t in (105..=300).step_by(5) {
            avancer(&mut e, Some(&mesure_steam_brute(0, true, true)), false, t);
        }
        assert!(!vue(&e, 300).unwrap().arret, "acf immobile à 0, mais le patch bouge : jamais « à l'arrêt »");
        avancer(&mut e, Some(&mesure_steam_brute(0, false, true)), false, 330);
        assert!(!vue(&e, 330).unwrap().arret);
        avancer(&mut e, Some(&mesure_steam_brute(0, false, true)), false, 360);
        assert!(vue(&e, 360).unwrap().arret, "le patch ne bouge plus depuis une minute : à l'arrêt");
        // Une estimation arrive : le pourcentage revient.
        avancer(&mut e, Some(&mesure_steam_brute(420, true, false)), false, 365);
        let v = vue(&e, 365).unwrap();
        assert_eq!((v.sans_pourcentage, v.pourcent, v.estimation, v.arret), (false, 42, true, false));
    }

    #[test]
    fn un_telechargement_steam_trouve_au_demarrage_est_confirme_par_son_activite() {
        let mut e = Entree::nouvelle("steam", "920210", "", None, 100);
        assert_eq!(avancer(&mut e, Some(&mesure_steam_brute(0, false, true)), false, 100), Issue::Suivie);
        assert!(vue(&e, 100).is_none(), "pas encore vu travailler");
        avancer(&mut e, Some(&mesure_steam_brute(0, true, true)), false, 105);
        assert!(vue(&e, 105).is_some_and(|v| v.sans_pourcentage));
        // Une fiche ancienne dont rien ne bouge : oubliée comme avant.
        let mut e = Entree::nouvelle("steam", "920210", "", None, 100);
        avancer(&mut e, Some(&mesure_steam_brute(0, false, true)), false, 100);
        assert_eq!(avancer(&mut e, Some(&mesure_steam_brute(0, false, true)), false, 100 + DELAI_CONFIRMATION), Issue::Oubliee);
    }

    #[test]
    fn la_relecture_estime_steam_avec_ses_fichiers_patch_et_son_journal() {
        let d = dossier("relire-steam");
        let b = bibliotheque(&d, "Steam", true);
        // L'acf réel pendant le téléchargement : BytesDownloaded à 0.
        let texte = acf("920210", 1026, 40_212_000, 0);
        std::fs::write(b.join("steamapps/appmanifest_920210.acf"), &texte).unwrap();
        std::fs::create_dir_all(b.join("steamapps/downloading")).unwrap();
        std::fs::write(b.join("steamapps/downloading/state_920210_920211.patch"), patch(20106)).unwrap();
        let journal = d.join("content_log.txt");
        std::fs::write(&journal, JOURNAL).unwrap();
        let sources = Sources { bibliotheques_steam: vec![b.clone()], journal_steam: Some(journal.clone()), ..Default::default() };
        let cles: BTreeSet<String> = ["steam:920210".to_string()].into();
        let mut memoire = MemoireSteam::new();
        let (mesures, finies, _) = relire(&sources, &cles, &mut memoire);
        assert!(finies.is_empty());
        let m = &mesures["steam:920210"];
        assert_eq!((m.fait, m.total, m.estimation, m.sans_pourcentage), (Some(20_106_000), 40_212_000, true, false));
        assert!(memoire["920210"].totaux.is_some(), "le total est gardé");
        // Sans journal : signe d'activité seulement.
        let sources = Sources { journal_steam: None, ..sources };
        let (mesures, _, _) = relire(&sources, &cles, &mut MemoireSteam::new());
        assert!(mesures["steam:920210"].sans_pourcentage);
        assert_eq!(std::fs::read_to_string(b.join("steamapps/appmanifest_920210.acf")).unwrap(), texte, "lecture seule");
        let _ = std::fs::remove_dir_all(&d);
    }
}
