//! Les émulateurs : leur source OFFICIELLE, leur dernière version, leur installation (sur accord) dans le dossier
//! « Émulateurs » réglé par la personne, leurs mises à jour, les cœurs RetroArch, les BIOS.
//!
//! Chaque émulateur est installé en mode PORTABLE (sa configuration reste dans son dossier : elle se sauvegarde avec
//! lui et ne se mélange pas au reste du PC). Les lignes de commande viennent des sources officielles (relevées le
//! 30/09/2026) : RetroArch `-L cœur -f`, DOSBox Staging `--fullscreen --exit`, DuckStation et PCSX2
//! `-batch -fullscreen --`, Dolphin `-b -e`, PPSSPP (le jeu seul).

use crate::erreurs::{Erreur, Resultat};
use crate::installation::{decompresser, fichiers_de, Format};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// D'où vient un émulateur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origine {
    /// Le « buildbot » de libretro : dernière version stable de RetroArch.
    RetroArch,
    /// Les « releases » GitHub officielles : le paquet dont le nom contient tous ces morceaux.
    GitHub { depot: &'static str, morceaux: &'static [&'static str] },
    /// Le serveur de mise à jour officiel de Dolphin.
    Dolphin,
    /// Les « releases » d'un Forgejo/Gitea officiel (même forme de réponse que GitHub) : `api` = l'adresse du dépôt
    /// dans son API (`https://…/api/v1/repos/<proprio>/<depot>`).
    Forgejo { api: &'static str, morceaux: &'static [&'static str] },
    /// Résolu par Firehouse (`/emulateurs/{id}/paquet`, contrat 14) : sa source officielle n'a que des préversions
    /// (Eglantine : `daily-*`), Firehouse choisit la bonne et donne son empreinte.
    Firehouse,
}

/// Un émulateur de la famille d'Eden (même dossier portable `user\`, mêmes utilisateurs, même firmware, mêmes clés) :
/// Eden (Switch), son dérivé Eglantine (Switch 2, contrat 1.38) et Lichii, dérivé d'Eglantine (Switch 2, contrat 1.40).
pub fn famille_eden(id: &str) -> bool {
    matches!(id, "eden" | "eglantine" | "lichii")
}

/// Ce que Frogtend sait d'un émulateur.
#[derive(Debug, Clone, Copy)]
pub struct Fiche {
    pub id: &'static str,
    pub nom: &'static str,
    /// Les noms sous lesquels Firehouse le recommande (en minuscules).
    pub alias: &'static [&'static str],
    pub origine: Origine,
    /// Le programme à lancer (son nom commence ainsi, sans tenir compte des majuscules).
    pub programme: &'static str,
    /// Les options de lancement de Frogtend pour cet émulateur (le jeu est ajouté à la fin, ou prend la place de
    /// `%rom%`) ; avec un conseil de Firehouse, elles se placent juste avant le jeu.
    pub ligne: &'static str,
    /// Le fichier qui met l'émulateur en mode portable, s'il en faut un.
    pub portable: Option<&'static str>,
    /// Les dossiers où il est souvent installé à la main (pour le retrouver sans chercher sur tout le disque).
    pub dossiers_habituels: &'static [&'static str],
}

pub const CATALOGUE: &[Fiche] = &[
    Fiche {
        id: "retroarch",
        nom: "RetroArch",
        alias: &["retroarch"],
        origine: Origine::RetroArch,
        programme: "retroarch.exe",
        ligne: "-f",
        portable: None, // la version .7z est portable d'elle-même
        dossiers_habituels: &["%PROGRAMFILES%\\RetroArch", "C:\\RetroArch-Win64", "%APPDATA%\\RetroArch",
            "%PROGRAMFILES(X86)%\\Steam\\steamapps\\common\\RetroArch"],
    },
    Fiche {
        id: "dosbox-staging",
        nom: "DOSBox Staging",
        alias: &["dosbox staging", "dosbox-staging", "dosbox"],
        origine: Origine::GitHub { depot: "dosbox-staging/dosbox-staging", morceaux: &["windows-x64", ".zip"] },
        programme: "dosbox.exe",
        ligne: "--fullscreen --exit",
        // Un « dosbox-staging.conf » à côté du programme = configuration portable (src/misc/cross.cpp).
        portable: Some("dosbox-staging.conf"),
        dossiers_habituels: &["%PROGRAMFILES%\\DOSBox Staging", "%LOCALAPPDATA%\\Programs\\DOSBox Staging"],
    },
    Fiche {
        id: "duckstation",
        nom: "DuckStation",
        alias: &["duckstation"],
        origine: Origine::GitHub { depot: "stenzek/duckstation", morceaux: &["windows-x64-release.zip"] },
        programme: "duckstation-qt",
        ligne: "-batch -fullscreen --",
        portable: Some("portable.txt"),
        dossiers_habituels: &["%PROGRAMFILES%\\DuckStation", "%LOCALAPPDATA%\\Programs\\DuckStation"],
    },
    Fiche {
        id: "pcsx2",
        nom: "PCSX2",
        alias: &["pcsx2"],
        origine: Origine::GitHub { depot: "PCSX2/pcsx2", morceaux: &["windows-x64-Qt.7z"] },
        programme: "pcsx2-qt",
        ligne: "-batch -fullscreen --",
        portable: Some("portable.ini"),
        dossiers_habituels: &["%PROGRAMFILES%\\PCSX2"],
    },
    Fiche {
        id: "dolphin",
        nom: "Dolphin",
        alias: &["dolphin"],
        origine: Origine::Dolphin,
        programme: "dolphin.exe",
        ligne: "-b -e",
        portable: Some("portable.txt"),
        dossiers_habituels: &["%PROGRAMFILES%\\Dolphin", "%PROGRAMFILES%\\Dolphin-x64"],
    },
    Fiche {
        id: "ppsspp",
        nom: "PPSSPP",
        alias: &["ppsspp"],
        origine: Origine::GitHub { depot: "hrydgard/ppsspp", morceaux: &["Windows-x64.zip"] },
        programme: "ppssppwindows64",
        ligne: "",
        portable: None, // portable tant qu'il n'y a pas de « installed.txt »
        dossiers_habituels: &["%PROGRAMFILES%\\PPSSPP"],
    },
    // Consoles récentes (lot 4d), relevé dans les sources le 01/10/2026.
    Fiche {
        id: "xenia",
        nom: "Xenia Canary",
        alias: &["xenia", "xenia canary"],
        // Étiquette = un numéro de commit : la date sert de version.
        origine: Origine::GitHub { depot: "xenia-canary/xenia-canary", morceaux: &["xenia_canary_windows.7z"] },
        programme: "xenia_canary.exe",
        ligne: "--fullscreen",
        portable: None, // portable d'office sous Windows (xenia_main.cc : `portable` vrai sous WIN32)
        dossiers_habituels: &[],
    },
    Fiche {
        id: "xemu",
        nom: "xemu",
        alias: &["xemu"],
        origine: Origine::GitHub { depot: "xemu-project/xemu", morceaux: &["windows-x86_64.zip", "!dbg", "!pdb"] },
        programme: "xemu.exe",
        ligne: "-dvd_path",
        // Un « xemu.toml » à côté du programme = mode portable (ui/xemu-settings.cc).
        portable: Some("xemu.toml"),
        dossiers_habituels: &[],
    },
    Fiche {
        id: "rpcs3",
        nom: "RPCS3",
        alias: &["rpcs3"],
        origine: Origine::GitHub { depot: "RPCS3/rpcs3-binaries-win", morceaux: &["win64_msvc.7z", "!sha256"] },
        programme: "rpcs3.exe",
        ligne: "--no-gui --fullscreen",
        portable: None, // sous Windows, tout est à côté du programme (Utilities/File.cpp, get_config_dir)
        dossiers_habituels: &[],
    },
    Fiche {
        id: "cemu",
        nom: "Cemu",
        alias: &["cemu"],
        origine: Origine::GitHub { depot: "cemu-project/Cemu", morceaux: &["windows-x64.zip"] },
        programme: "cemu.exe",
        ligne: "-f -g",
        portable: Some("portable/"),
        dossiers_habituels: &[],
    },
    Fiche {
        id: "azahar",
        nom: "Azahar",
        alias: &["azahar"],
        origine: Origine::GitHub { depot: "azahar-emu/azahar", morceaux: &["windows-msvc", ".zip", "!installer", "!libretro"] },
        programme: "azahar.exe",
        ligne: "-f",
        // Un dossier « user » à côté du programme = mode portable (common/file_util.cpp).
        portable: Some("user/"),
        dossiers_habituels: &[],
    },
    Fiche {
        id: "eden",
        nom: "Eden",
        alias: &["eden"],
        // Dépôt officiel git.eden-emu.dev (Forgejo), relevé le 01/10/2026 (v0.2.1).
        origine: Origine::Forgejo {
            api: "https://git.eden-emu.dev/api/v1/repos/eden-emu/eden",
            morceaux: &["Windows", "amd64-msvc-standard.zip"],
        },
        programme: "eden.exe",
        ligne: "-f -g",
        // Un dossier « user » à côté du programme = mode portable (common/fs/path_util.cpp).
        portable: Some("user/"),
        dossiers_habituels: &[],
    },
    Fiche {
        id: "eglantine",
        nom: "Eglantine",
        alias: &["eglantine"],
        // https://github.com/Eglantine-Community/Eglantine : Firehouse résout le paquet (contrat 1.40 : la dernière
        // stable, build MinGW PGO ; avant, des préversions `daily-AAAAMMJJ`).
        origine: Origine::Firehouse,
        programme: "eglantine.exe",
        ligne: "-f -g",
        // Dérivé d'Eden : un dossier « user » à côté du programme = mode portable (common/fs/path_util.cpp L105-115).
        portable: Some("user/"),
        dossiers_habituels: &[],
    },
    // Second émulateur Switch 2 (✅ Seb 08/11, contrat 1.40) : dérivé d'Eglantine, dépôt officiel zortos293/Lichii,
    // paquet résolu par Firehouse (lichii-windows-x86_64-pgo.zip). Mêmes dossiers qu'Eden (PORTABLE_DIR « user »,
    // sinon %APPDATA%\eden : relevé par Firehouse dans src/common/fs/fs_paths.h et path_util.cpp:116).
    Fiche {
        id: "lichii",
        nom: "Lichii",
        alias: &["lichii"],
        origine: Origine::Firehouse,
        programme: "lichii.exe",
        ligne: "-f -g",
        portable: Some("user/"),
        dossiers_habituels: &[],
    },
    Fiche {
        id: "vita3k",
        nom: "Vita3K",
        alias: &["vita3k"],
        origine: Origine::GitHub { depot: "Vita3K/Vita3K", morceaux: &["windows-latest.zip"] },
        programme: "vita3k.exe",
        // Accepté mais plus lu par Vita3K : le plein écran vient de son réglage `boot-apps-full-screen` (vita3k.rs).
        ligne: "-F",
        portable: Some("portable/"), // vita3k/app/src/app_init.cpp
        dossiers_habituels: &[],
    },
    // L'émulateur de l'e-Reader (Firehouse 2.99.2 : la cartouche GBA lancée avec `--ecard`) et de la Game Boy.
    // Relevé dans les sources officielles le 26/10 : `portable.ini` à côté de mGBA.exe = configuration dans son dossier
    // (src/core/config.c) ; `-C savegamePath=…` change le dossier des parties pour un lancement (commandline.c).
    Fiche {
        id: "mgba",
        nom: "mGBA",
        alias: &["mgba"],
        origine: Origine::GitHub { depot: "mgba-emu/mgba", morceaux: &["win64.7z"] },
        programme: "mgba.exe",
        ligne: "-f",
        portable: Some("portable.ini"),
        dossiers_habituels: &["%PROGRAMFILES%\\mGBA", "%LOCALAPPDATA%\\Programs\\mGBA"],
    },
    // Atari Jaguar et Jaguar CD (besoin 46, Firehouse 3.150.0) : gratuit, code fermé, paquet résolu par Firehouse depuis
    // le site officiel (richwhitehouse.com/jaguar). L'image EN PREMIER ; `-localdata` = données dans `UserData\` à côté
    // du programme (manuel officiel) : c'est son mode portable, sans fichier marqueur (bigpemu.rs).
    Fiche {
        id: "bigpemu",
        nom: "BigPEmu",
        alias: &["bigpemu"],
        origine: Origine::Firehouse,
        programme: "bigpemu.exe",
        ligne: "\"%rom%\" -localdata",
        portable: None,
        dossiers_habituels: &[],
    },
    // Switch, l'alternative à Eden (✅ Seb 15/11, contrat 1.41) : Ryubing, la suite de Ryujinx (son programme garde
    // le nom `Ryujinx.exe`), paquet hébergé par Firehouse (sha256). Un dossier « portable » à côté du programme = mode
    // portable (AppDataManager.cs) ; ses clés dans `portable\system\`, son firmware posé par Frogtend (ryubing.rs).
    // Sa ligne (CommandLineState.cs) : `-f` plein écran, `--hide-updates` sans bouton de mise à jour (Frogtend s'en
    // charge) ; le jeu À LA FIN, seul — chez Ryubing, un argument inconnu devient le jeu (jamais `-g`, son moteur
    // graphique, ni une ligne de LaunchBox).
    Fiche {
        id: "ryubing",
        nom: "Ryubing",
        alias: &["ryubing", "ryujinx"],
        origine: Origine::Firehouse,
        programme: "ryujinx.exe",
        ligne: "-f --hide-updates",
        portable: Some("portable/"),
        dossiers_habituels: &[],
    },
];

/// La fiche d'un émulateur recommandé par Firehouse (d'après son nom).
pub fn fiche_pour(nom_firehouse: &str) -> Option<&'static Fiche> {
    let n = nom_firehouse.trim().to_lowercase();
    CATALOGUE.iter().find(|f| f.alias.iter().any(|a| n == *a || n.starts_with(a)))
}

pub fn fiche(id: &str) -> Option<&'static Fiche> {
    CATALOGUE.iter().find(|f| f.id == id)
}

/// Un paquet à télécharger.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Paquet {
    pub version: String,
    pub url: String,
    /// Taille annoncée, si la source la donne.
    pub taille: Option<u64>,
}

/// Un émulateur présent sur ce PC.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EmulateurInstalle {
    pub id: String,
    pub nom: String,
    /// `None` : installé à la main, version inconnue.
    pub version: Option<String>,
    pub dossier: String,
    pub programme: String,
    /// Vrai si Frogtend l'a installé (et peut donc le mettre à jour).
    pub par_frogtend: bool,
    pub installe_le: String,
    /// L'empreinte sha256 (minuscules) du paquet SERVI par Firehouse et vérifiée à l'installation (Seb, 08/12) : un
    /// paquet republié à version égale (empreinte servie différente) se propose alors en mise à jour. `None` : inconnue
    /// (installé avant, à la main, ou par une source sans empreinte) ; absente des anciens registres.
    #[serde(default)]
    pub sha256: Option<String>,
}

fn client() -> Resultat<reqwest::Client> {
    reqwest::Client::builder()
        // Un FICHIER téléchargé : jamais décompressé au passage (taille, reprise et empreinte restent exactes).
        .no_gzip()
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(90))
        .user_agent(concat!("Frogtend/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| Erreur::Reseau("Impossible de préparer la connexion.".into()))
}

fn reseau(e: reqwest::Error) -> Erreur {
    Erreur::Reseau(format!("Impossible de joindre le site de l'émulateur ({e})."))
}

/// Compare deux versions « 1.22.2 » / « v0.83.0 » / « 2609 » (les parties numériques, dans l'ordre).
pub fn plus_recente(a: &str, b: &str) -> bool {
    let nombres = |v: &str| -> Vec<u64> {
        v.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect()
    };
    nombres(a) > nombres(b)
}

/// La dernière version stable de RetroArch, d'après l'index du buildbot.
pub fn version_retroarch_depuis_index(html: &str) -> Option<String> {
    let mut versions: Vec<String> = html
        .split("href=\"/stable/")
        .skip(1)
        .filter_map(|m| m.split('/').next())
        .filter(|v| v.split('.').count() == 3 && v.split('.').all(|p| p.parse::<u32>().is_ok()))
        .map(String::from)
        .collect();
    versions.sort_by(|a, b| if plus_recente(a, b) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less });
    versions.pop()
}

/// Le paquet Windows x64 d'une « release » GitHub (réponse de l'API).
pub fn paquet_github(release: &Value, morceaux: &[&str]) -> Option<Paquet> {
    // Une « release » toujours étiquetée « latest » (DuckStation) : sa date de publication sert de version.
    let etiquette = release["tag_name"].as_str()?;
    let pas_un_numero = etiquette == "latest"
        || etiquette == "continuous"
        || etiquette.starts_with("build-")
        || (etiquette.len() >= 7 && etiquette.len() <= 40 && etiquette.chars().all(|c| c.is_ascii_hexdigit()));
    let version = if pas_un_numero {
        release["published_at"].as_str().map(|d| d.chars().take(10).collect()).unwrap_or_else(|| etiquette.into())
    } else {
        etiquette.to_string()
    };
    let a = release["assets"].as_array()?.iter().find(|a| {
        let n = a["name"].as_str().unwrap_or("");
        morceaux.iter().all(|m| match m.strip_prefix('!') {
            Some(exclu) => !n.contains(exclu),
            None => n.contains(m),
        }) && !n.contains("symbols")
    })?;
    Some(Paquet { version, url: a["browser_download_url"].as_str()?.into(), taille: a["size"].as_u64() })
}

/// Le paquet Windows x64 de Dolphin (réponse du serveur de mise à jour).
pub fn paquet_dolphin(v: &Value) -> Option<Paquet> {
    let version = v["shortrev"].as_str()?.to_string();
    let url = v["artifacts"].as_array()?.iter().find(|a| a["system"] == "Windows x64")?["url"].as_str()?.to_string();
    Some(Paquet { version, url, taille: None })
}

/// La taille d'un fichier distant, d'après l'en-tête `Content-Length` d'une requête HEAD (reqwest ne la rend pas
/// directement pour une réponse sans corps).
async fn taille_annoncee(c: &reqwest::Client, url: &str) -> Option<u64> {
    let r = c.head(url).send().await.ok()?;
    r.headers().get(reqwest::header::CONTENT_LENGTH)?.to_str().ok()?.parse().ok()
}

/// La dernière version officielle d'un émulateur.
pub async fn derniere_version(f: &Fiche) -> Resultat<Paquet> {
    let c = client()?;
    let introuvable = || Erreur::Serveur(format!("La dernière version de {} est introuvable sur son site.", f.nom));
    match f.origine {
        Origine::RetroArch => {
            let html = c.get("https://buildbot.libretro.com/stable/").send().await.map_err(reseau)?.text().await.map_err(reseau)?;
            let v = version_retroarch_depuis_index(&html).ok_or_else(introuvable)?;
            let url = format!("https://buildbot.libretro.com/stable/{v}/windows/x86_64/RetroArch.7z");
            let taille = taille_annoncee(&c, &url).await;
            Ok(Paquet { version: v, url, taille })
        }
        Origine::GitHub { depot, morceaux } => {
            let r: Value = c
                .get(format!("https://api.github.com/repos/{depot}/releases/latest"))
                .header("Accept", "application/vnd.github+json")
                .send()
                .await
                .map_err(reseau)?
                .json()
                .await
                .map_err(reseau)?;
            paquet_github(&r, morceaux).ok_or_else(introuvable)
        }
        Origine::Forgejo { api, morceaux } => {
            let r: Value = c.get(format!("{api}/releases/latest")).send().await.map_err(reseau)?.json().await.map_err(reseau)?;
            let mut p = paquet_github(&r, morceaux).ok_or_else(introuvable)?;
            // Le serveur annonce une taille 0 pour les paquets hébergés ailleurs : on la demande au fichier.
            if p.taille.unwrap_or(0) == 0 {
                p.taille = taille_annoncee(&c, &p.url).await;
            }
            Ok(p)
        }
        Origine::Firehouse => Err(Erreur::Refus(format!("{} se met à jour par Firehouse.", f.nom))),
        Origine::Dolphin => {
            let v: Value = c
                .get("https://dolphin-emu.org/update/latest/beta/")
                .send()
                .await
                .map_err(reseau)?
                .json()
                .await
                .map_err(reseau)?;
            let mut p = paquet_dolphin(&v).ok_or_else(introuvable)?;
            p.taille = taille_annoncee(&c, &p.url).await;
            Ok(p)
        }
    }
}

/// Télécharge une adresse vers un fichier (en passant par `.part`), et vérifie la taille reçue.
pub async fn telecharger(url: &str, vers: &Path, progres: &(dyn Fn(u64, Option<u64>) + Send + Sync)) -> Resultat<u64> {
    let c = client()?;
    let mut rep = c.get(url).send().await.map_err(reseau)?;
    if !rep.status().is_success() {
        return Err(Erreur::Serveur(format!("Le site de l'émulateur a répondu {}.", rep.status())));
    }
    let attendu = rep.content_length();
    if let Some(p) = vers.parent() {
        std::fs::create_dir_all(p)?;
    }
    let part = vers.with_extension("part");
    let mut sortie = std::fs::File::create(&part)?;
    let mut recus = 0u64;
    while let Some(m) = rep.chunk().await.map_err(reseau)? {
        sortie.write_all(&m)?;
        recus += m.len() as u64;
        progres(recus, attendu);
    }
    sortie.flush()?;
    drop(sortie);
    if attendu.is_some_and(|a| a != recus) {
        let _ = std::fs::remove_file(&part);
        return Err(Erreur::Reseau(format!("Téléchargement incomplet ({recus} octets sur {}).", attendu.unwrap_or(0))));
    }
    std::fs::rename(&part, vers)?;
    Ok(recus)
}

/// Le programme d'un émulateur dans son dossier (cherché : certains paquets ont un sous-dossier).
pub fn trouver_programme(dossier: &Path, f: &Fiche) -> Option<PathBuf> {
    let mut l: Vec<String> = fichiers_de(dossier).ok()?;
    l.sort_by_key(|r| r.matches('/').count()); // le moins profond d'abord
    l.into_iter()
        .find(|r| {
            let nom = r.rsplit('/').next().unwrap_or(r).to_lowercase();
            nom.starts_with(f.programme) && nom.ends_with(".exe")
        })
        .map(|r| dossier.join(r))
}

/// Installe (ou met à jour) un émulateur à partir de son paquet déjà téléchargé : décompression à côté, puis
/// copie par-dessus le dossier de l'émulateur. Ce qui n'est pas dans le paquet (sa configuration, les BIOS, les
/// parties) n'est jamais touché. Le mode portable est activé.
pub fn installer_paquet(f: &Fiche, paquet: &Path, dossier: &Path) -> Resultat<PathBuf> {
    deposer_archive(f.nom, paquet, dossier, None)?;
    if let Some(p) = f.portable {
        activer_portable(dossier, p)?;
    }
    // PPSSPP : un « installed.txt » l'enverrait dans Documents (Windows/main.cpp) ; sans lui, tout reste à côté.
    if f.id == "ppsspp" {
        let installe = dossier.join("installed.txt");
        if installe.is_file() {
            std::fs::remove_file(installe)?;
        }
    }
    trouver_programme(dossier, f)
        .ok_or_else(|| Erreur::Disque(format!("Après l'installation, le programme de {} est introuvable.", f.nom)))
}

/// Le marqueur du mode portable : un fichier, ou un DOSSIER s'il finit par « / » (Azahar, Cemu, Vita3K, Eden).
fn activer_portable(dossier: &Path, p: &str) -> Resultat<()> {
    let chemin = dossier.join(p.trim_end_matches('/'));
    if p.ends_with('/') {
        std::fs::create_dir_all(&chemin)?;
    } else if !chemin.exists() {
        std::fs::write(chemin, b"")?;
    }
    Ok(())
}

/// Le programme d'un émulateur installé depuis la description de Firehouse.
#[derive(Debug, Serialize, PartialEq)]
#[serde(tag = "sorte", rename_all = "snake_case")]
pub enum ProgrammeTrouve {
    Trouve { programme: String },
    /// Plusieurs .exe et rien pour choisir : la personne choisit (chemins relatifs).
    AChoisir { candidats: Vec<String> },
}

/// Installe un émulateur décrit par Firehouse (contrat 14) : `programme` relatif (« / »), `portable` (`fichier` ou
/// `dossier`, et son nom). Sans `programme`, cherche l'exe ; s'il y en a plusieurs, la personne choisira.
pub fn installer_paquet_decrit(
    nom: &str,
    paquet: &Path,
    dossier: &Path,
    programme: Option<&str>,
    portable: Option<(&str, &str)>,
    remplacer: Option<&[&str]>,
) -> Resultat<ProgrammeTrouve> {
    deposer_archive(nom, paquet, dossier, remplacer)?;
    if let Some((genre, n)) = portable {
        if !n.is_empty() && !n.contains("..") {
            match genre {
                "fichier" => activer_portable(dossier, n.trim_end_matches('/'))?,
                "dossier" => activer_portable(dossier, &format!("{}/", n.trim_end_matches('/')))?,
                _ => {}
            }
        }
    }
    // `programme` est un NOM d'exe (Firehouse, 02/10), parfois dans un sous-dossier versionné (« Cemu_2.6/Cemu.exe ») :
    // on le cherche partout, le moins profond d'abord.
    if let Some(p) = programme.filter(|p| !p.is_empty() && !p.contains("..")) {
        let voulu = p.rsplit(['/', '\\']).next().unwrap_or(p).to_lowercase();
        let mut l: Vec<String> = fichiers_de(dossier)?
            .into_iter()
            .filter(|r| r.rsplit('/').next().unwrap_or(r).to_lowercase() == voulu)
            .collect();
        l.sort_by_key(|r| r.matches('/').count());
        return match l.first() {
            Some(r) => Ok(ProgrammeTrouve::Trouve { programme: dossier.join(r.replace('/', "\\")).to_string_lossy().into() }),
            None => Err(Erreur::Disque(format!("Après l'installation, {p} est introuvable dans le paquet de {nom}."))),
        };
    }
    // Les petits programmes annexes ne sont pas l'émulateur.
    let annexes = ["unins", "vc_redist", "crash", "updater", "update", "dxsetup", "elevate"];
    let mut l: Vec<String> = fichiers_de(dossier)?
        .into_iter()
        .filter(|r| r.to_lowercase().ends_with(".exe"))
        .filter(|r| {
            let n = r.rsplit('/').next().unwrap_or(r).to_lowercase();
            // Et les programmes de préparation (VC++, DirectX, .NET…) : la liste commune de l'attente des boutiques.
            !annexes.iter().any(|a| n.starts_with(a)) && !crate::lancement::est_nom_de_preparation(&n)
        })
        .collect();
    l.sort_by_key(|r| r.matches('/').count());
    match l.len() {
        0 => Err(Erreur::Disque(format!("Aucun programme dans le paquet de {nom}."))),
        1 => Ok(ProgrammeTrouve::Trouve { programme: dossier.join(&l[0]).to_string_lossy().into() }),
        _ => Ok(ProgrammeTrouve::AChoisir { candidats: l }),
    }
}

/// Décompresse un paquet (zip/7z) et le copie par-dessus le dossier de l'émulateur ; une configuration qui serait
/// remplacée est d'abord copiée à part.
///
/// `remplacer` (la mise à jour, par Frogtend, d'un émulateur qu'il a installé et dont les données vivent dans ces
/// dossiers — Eden et ses dérivés : `user/`, et `Profils/` pour celles de Frogtend) : la nouvelle version REMPLACE
/// l'ancienne, sans mélange de DLL (Eglantine passe de MSVC à MinGW, contrat 1.40). Les fichiers du PROGRAMME de
/// l'ancienne version, et eux seuls (`est_du_programme`), sont DÉPLACÉS dans
/// `.frogtend-sauvegardes/<horodatage>/ancienne-version/` (jamais effacés), tous ou aucun ; un échec de la copie remet
/// l'ancienne version. Un paquet qui porte ces dossiers ou des fichiers `.frogtend…` est refusé avant toute copie
/// (relecture lancement 08/11).
fn deposer_archive(nom: &str, paquet: &Path, dossier: &Path, remplacer: Option<&[&str]>) -> Resultat<()> {
    let nom_emulateur = nom;
    let format = crate::installation::format_de(paquet)?;
    // Un paquet « .exe » qui porte une archive 7z (MAME) : l'archive est sortie sans exécuter le programme.
    if format == Format::Exe {
        let mut n = paquet.as_os_str().to_os_string();
        n.push(".7z");
        let archive = PathBuf::from(n);
        if crate::installation::archive_7z_dans_exe(paquet, &archive)? {
            let r = deposer_archive(nom, &archive, dossier, remplacer);
            let _ = std::fs::remove_file(&archive);
            return r;
        }
    }
    if !matches!(format, Format::Zip | Format::SeptZip) {
        return Err(Erreur::Refus(format!("Le paquet de {nom} n'est pas une archive attendue.")));
    }
    // Un nom sans ambiguïté (`with_extension` ferait de « Cemu_2.6 » un « Cemu_2.nouveau » qui pourrait exister) : seul
    // un dossier à ce nom, laissé par une installation interrompue, est effacé.
    let mut nom = dossier.file_name().unwrap_or_default().to_os_string();
    nom.push(".frogtend-nouveau");
    let provisoire = dossier.with_file_name(nom);
    if provisoire.exists() {
        std::fs::remove_dir_all(&provisoire)?;
    }
    decompresser(paquet, format, &provisoire)?;
    // Un paquet qui met tout dans un seul sous-dossier : on prend son contenu.
    let mut racine = provisoire.clone();
    let entrees: Vec<_> = std::fs::read_dir(&provisoire)?.flatten().collect();
    if entrees.len() == 1 && entrees[0].path().is_dir() {
        racine = entrees[0].path();
    }
    let nouveaux = fichiers_de(&racine)?;
    if let Some(garder) = remplacer {
        if nouveaux.iter().any(|r| est_garde(r, garder)) {
            let _ = std::fs::remove_dir_all(&provisoire);
            return Err(Erreur::Refus(format!("Le paquet de {nom_emulateur} contient des données (dossier {}) ou des fichiers de Frogtend : rien n'est installé, pour ne jamais remplacer les tiennes.", garder.join(", "))));
        }
    }
    std::fs::create_dir_all(dossier)?;
    // Une configuration qui serait remplacée par celle du paquet est d'abord copiée à part.
    let abri = dossier.join(".frogtend-sauvegardes").join(crate::noyau::maintenant());
    // Remplacer : les fichiers du PROGRAMME de l'ancienne version (seulement eux) partent d'abord à l'abri, tous ou
    // aucun ; si la copie de la nouvelle échoue ensuite, l'ancienne revient entière.
    let deplaces = match remplacer {
        Some(_) => match deplacer_l_ancienne_version(dossier, &abri.join("ancienne-version")) {
            Ok(d) => d,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&provisoire);
                return Err(e);
            }
        },
        None => Vec::new(),
    };
    // Le témoin d'une recopie en cours (revue du 08/12) : si elle s'interrompt (erreur, coupure, Frogtend fermé), il
    // reste, et l'installation se sait inachevée (Cheat Engine refuse de se lancer, Frogtend la repropose). Effacé au
    // succès, ou quand l'ancienne version est remise entière.
    let temoin = dossier.join(TEMOIN_INACHEVEE);
    if let Err(e) = std::fs::write(&temoin, b"Recopie en cours par Frogtend.\n") {
        if remplacer.is_some() {
            remettre(&deplaces);
        }
        let _ = std::fs::remove_dir_all(&provisoire);
        return Err(e.into());
    }
    let mut copies: Vec<PathBuf> = Vec::new();
    let copie = (|| -> Resultat<()> {
        for r in &nouveaux {
            let cible = dossier.join(r);
            if est_configuration(r) && cible.is_file() && std::fs::read(&cible).ok() != std::fs::read(racine.join(r)).ok() {
                let copie = abri.join(r);
                if let Some(p) = copie.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::copy(&cible, copie)?;
            }
            if let Some(p) = cible.parent() {
                std::fs::create_dir_all(p)?;
            }
            let existait = cible.exists();
            std::fs::copy(racine.join(r), &cible)?;
            if !existait {
                copies.push(cible);
            }
        }
        Ok(())
    })();
    if let Err(e) = copie {
        if remplacer.is_some() {
            // Seulement les fichiers NEUFS de cette copie (posés à l'instant, à la place de l'ancienne version
            // déplacée), puis l'ancienne version remise à sa place.
            for c in &copies {
                let _ = std::fs::remove_file(c);
            }
            remettre(&deplaces);
            // L'ancienne version est remise entière : rien d'inachevé.
            let _ = std::fs::remove_file(&temoin);
        }
        let _ = std::fs::remove_dir_all(&provisoire);
        return Err(e);
    }
    std::fs::remove_file(&temoin)?;
    std::fs::remove_dir_all(&provisoire)?;
    Ok(())
}

/// Le témoin d'une recopie inachevée, posé dans le dossier de l'émulateur ou de l'outil pendant la copie.
pub const TEMOIN_INACHEVEE: &str = ".frogtend-installation-inachevee";

/// L'installation dans ce dossier a-t-elle été interrompue (témoin resté) ?
pub fn installation_inachevee(dossier: &Path) -> bool {
    dossier.join(TEMOIN_INACHEVEE).is_file()
}

/// Les dossiers des modules de Qt posés avec le programme (les paquets d'Eden, d'Eglantine et de Lichii, relevés le
/// 08/11) : seules leurs DLL sont des fichiers du programme.
const MODULES_QT: [&str; 8] = ["generic", "iconengines", "imageformats", "networkinformation", "platforms", "plugins", "styles", "tls"];

/// Un fichier du PROGRAMME (chemin relatif, « / ») : à la racine, un `.exe`, `.dll`, `.pdb` ou `qt.conf` ; dans un
/// dossier de modules de Qt, une `.dll`. Rien d'autre (un jeu, des notes, des textures rangés là par la personne).
fn est_du_programme(relatif: &str) -> bool {
    let bas = relatif.to_lowercase();
    let mut morceaux = bas.split('/');
    let premier = morceaux.next().unwrap_or("");
    match bas.matches('/').count() {
        0 => bas == "qt.conf" || [".exe", ".dll", ".pdb"].iter().any(|e| bas.ends_with(e)),
        _ => MODULES_QT.contains(&premier) && bas.ends_with(".dll"),
    }
}

/// Déplace les fichiers du programme (`est_du_programme`) de `dossier` vers `abri`, TOUS ou AUCUN : au premier échec
/// (un fichier ouvert ailleurs), ceux déjà déplacés reviennent et rien n'a changé. Ne suit jamais un lien ni une
/// jonction (ni ne le déplace), et ne descend que dans les dossiers de modules de Qt. Rend les paires (origine, abri).
fn deplacer_l_ancienne_version(dossier: &Path, abri: &Path) -> Resultat<Vec<(PathBuf, PathBuf)>> {
    let lien = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink() || est_point_de_reparse(&m)).unwrap_or(true);
    let mut a_deplacer: Vec<String> = Vec::new();
    for e in std::fs::read_dir(dossier)?.flatten() {
        let p = e.path();
        let n = e.file_name().to_string_lossy().to_string();
        if lien(&p) {
            continue;
        }
        if p.is_file() && est_du_programme(&n) {
            a_deplacer.push(n);
        } else if p.is_dir() && MODULES_QT.contains(&n.to_lowercase().as_str()) {
            let mut pile = vec![p.clone()];
            while let Some(d) = pile.pop() {
                for f in std::fs::read_dir(&d)?.flatten() {
                    let q = f.path();
                    if lien(&q) {
                        continue;
                    }
                    if q.is_dir() {
                        pile.push(q);
                    } else if let Ok(r) = q.strip_prefix(dossier) {
                        let r = r.to_string_lossy().replace('\\', "/");
                        if est_du_programme(&r) {
                            a_deplacer.push(r);
                        }
                    }
                }
            }
        }
    }
    let mut faits: Vec<(PathBuf, PathBuf)> = Vec::new();
    for r in a_deplacer {
        let (de, vers) = (dossier.join(&r), abri.join(&r));
        let r = vers.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::rename(&de, &vers));
        if let Err(e) = r {
            remettre(&faits);
            return Err(Erreur::Refus(format!(
                "Un fichier de l'ancienne version ({}) est utilisé par un autre programme : ferme-le puis recommence. Rien n'a changé ({e}).",
                de.display()
            )));
        }
        faits.push((de, vers));
    }
    Ok(faits)
}

/// Remet à leur place des fichiers déplacés (le plus récent d'abord).
fn remettre(faits: &[(PathBuf, PathBuf)]) {
    for (de, vers) in faits.iter().rev() {
        let _ = std::fs::rename(vers, de);
    }
}

/// Un point de reparse Windows (jonction, lien) : jamais suivi.
fn est_point_de_reparse(m: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        m.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = m;
        false
    }
}

/// Un fichier (chemin relatif, « / ») qu'un paquet posé en remplacement ne doit jamais porter : sous un de ces dossiers
/// de données, ou un fichier/dossier de Frogtend (`.frogtend…` : firmware posé, abris, marques).
fn est_garde(relatif: &str, garder: &[&str]) -> bool {
    let bas = relatif.to_lowercase();
    garder.iter().any(|g| {
        let g = g.trim_end_matches('/').to_lowercase();
        bas == g || bas.starts_with(&format!("{g}/"))
    }) || bas.split('/').any(|s| s.starts_with(".frogtend"))
}

/// Un fichier de configuration (réglages, manettes…) : on le met à l'abri avant de l'écraser.
fn est_configuration(relatif: &str) -> bool {
    let n = relatif.to_lowercase();
    [".cfg", ".ini", ".conf", ".json", ".xml", ".opt"].iter().any(|e| n.ends_with(e))
}

/// Remplace `%VARIABLE%` par sa valeur.
fn developper(chemin: &str) -> String {
    let mut s = chemin.to_string();
    for v in ["PROGRAMFILES(X86)", "PROGRAMFILES", "LOCALAPPDATA", "APPDATA"] {
        if let Ok(val) = std::env::var(v) {
            s = s.replace(&format!("%{v}%"), &val);
        }
    }
    s
}

/// Cherche les émulateurs déjà installés à la main, dans leurs dossiers habituels seulement (jamais tout le disque).
pub fn detecter() -> Vec<EmulateurInstalle> {
    let mut l = Vec::new();
    for f in CATALOGUE {
        for d in f.dossiers_habituels {
            let dossier = PathBuf::from(developper(d));
            if !dossier.is_dir() {
                continue;
            }
            let Ok(entrees) = std::fs::read_dir(&dossier) else { continue };
            let programme = entrees.flatten().map(|e| e.path()).find(|p| {
                let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
                n.starts_with(f.programme) && n.ends_with(".exe")
            });
            if let Some(p) = programme {
                l.push(EmulateurInstalle {
                    id: f.id.into(),
                    nom: f.nom.into(),
                    version: None,
                    dossier: dossier.to_string_lossy().into(),
                    programme: p.to_string_lossy().into(),
                    par_frogtend: false,
                    installe_le: String::new(),
                    sha256: None,
                });
                break;
            }
        }
    }
    l
}

/// Le nom du cœur RetroArch dans une ligne de commande (`-L "cores\snes9x_libretro.dll" -f` → `snes9x_libretro.dll`).
pub fn coeur_de(ligne: &str) -> Option<String> {
    let args = crate::installation::decouper(ligne);
    let i = args.iter().position(|a| a == "-L" || a == "--libretro")?;
    let chemin = args.get(i + 1)?;
    Some(chemin.rsplit(['\\', '/']).next()?.to_string())
}

/// Le nom d'un cœur RetroArch tel qu'il l'utilise pour ses dossiers (`corename` de `info/<cœur>.info`) : « Snes9x ».
pub fn nom_du_coeur(retroarch: &Path, coeur: &str) -> Option<String> {
    let base = coeur.trim_end_matches(".dll");
    let info = std::fs::read_to_string(retroarch.join("info").join(format!("{base}.info"))).ok()?;
    info.lines().find_map(|l| {
        let (c, v) = l.split_once('=')?;
        (c.trim() == "corename").then(|| v.trim().trim_matches('"').to_string()).filter(|v| !v.is_empty())
    })
}

/// Un cœur RetroArch servi par Firehouse (contrat 1.12, relevé réel du 16/10 : 55 cœurs stables 1.22.2, quelques-uns
/// « nightly » figés). Frogtend ne prend AUCUN cœur ailleurs (plus de buildbot de libretro : décision du 16/10, en
/// attendant celle de Seb pour un cœur non servi).
#[derive(Debug, Clone, Deserialize)]
pub struct CoeurServi {
    /// `snes9x_libretro` (sans `.dll`).
    pub coeur: String,
    /// La route de Firehouse (`/api/jeux/v1/emulateurs/retroarch/coeurs/<coeur>/fichier`).
    pub url: String,
    pub sha256_zip: String,
    pub sha256_dll: String,
    #[serde(default)]
    pub version: String,
}

/// Un nom de cœur sûr dans un chemin : lettres, chiffres et « _ » seulement, finissant par `_libretro` (jamais « : »,
/// « .. » ni séparateur — le nom vient du serveur et entre dans des chemins, dont un dossier supprimé ensuite).
pub fn nom_de_coeur_sur(coeur: &str) -> bool {
    let base = coeur.strip_suffix(".dll").unwrap_or(coeur);
    base.len() > "_libretro".len() && base.ends_with("_libretro") && base.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Le cœur `snes9x_libretro.dll` (ou sans `.dll`) dans la liste servie.
pub fn coeur_servi<'a>(liste: &'a [CoeurServi], coeur: &str) -> Option<&'a CoeurServi> {
    let base = coeur.trim_end_matches(".dll");
    liste.iter().find(|c| c.coeur.eq_ignore_ascii_case(base))
}

/// Installe un cœur RetroArch depuis son zip servi par Firehouse : l'empreinte du zip d'abord, puis extraction À PART
/// (`.telechargements\<cœur>`), l'empreinte de la `.dll`, et SEULEMENT alors la pose dans `cores\`. Un cœur déjà
/// présent n'est jamais remplacé. Rien de vérifié à moitié n'arrive dans RetroArch.
pub fn installer_coeur(paquet: &Path, retroarch: &Path, servi: &CoeurServi) -> Resultat<PathBuf> {
    let dll = format!("{}.dll", servi.coeur);
    if !nom_de_coeur_sur(&servi.coeur) {
        return Err(Erreur::Refus("Nom de cœur invalide.".into()));
    }
    let cible = retroarch.join("cores").join(&dll);
    if cible.is_file() {
        return Ok(cible);
    }
    if crate::sauvegarde::empreinte(paquet)?.to_lowercase() != servi.sha256_zip.to_lowercase() {
        return Err(Erreur::Conflit(format!("Le cœur {} est arrivé abîmé (empreinte différente) : rien n'est installé.", servi.coeur)));
    }
    let a_part = retroarch.join(".telechargements").join(&servi.coeur);
    let r = (|| {
        decompresser(paquet, Format::Zip, &a_part)?;
        let extrait = a_part.join(&dll);
        if !extrait.is_file() {
            return Err(Erreur::Disque(format!("Le paquet du cœur {} ne contient pas {dll}.", servi.coeur)));
        }
        if crate::sauvegarde::empreinte(&extrait)?.to_lowercase() != servi.sha256_dll.to_lowercase() {
            return Err(Erreur::Conflit(format!("Le cœur {} ne correspond pas à son empreinte : rien n'est installé.", servi.coeur)));
        }
        std::fs::create_dir_all(cible.parent().unwrap_or(retroarch))?;
        std::fs::rename(&extrait, &cible)?;
        Ok(cible.clone())
    })();
    // Le dossier d'extraction est celui que Frogtend vient de créer pour ce cœur : il ne contient que le paquet ouvert.
    let _ = std::fs::remove_dir_all(&a_part);
    r
}

/// Les dossiers de profils de manettes de RetroArch utiles sous Windows.
const PROFILS_WINDOWS: [&str; 4] = ["xinput", "dinput", "sdl2", "hid"];

/// Ajoute les profils de manette officiels de RetroArch (paquet zip déjà téléchargé) dans `autoconfig\`. Un profil
/// déjà présent n'est jamais remplacé. Rend le nombre de profils ajoutés.
pub fn installer_profils_manette(paquet: &Path, retroarch: &Path) -> Resultat<usize> {
    let provisoire = retroarch.join("autoconfig.nouveau");
    if provisoire.exists() {
        std::fs::remove_dir_all(&provisoire)?;
    }
    decompresser(paquet, Format::Zip, &provisoire)?;
    // Le zip du dépôt (contrat 1.34, servi par Firehouse) a un dossier racine (`retroarch-joypad-autoconfig-1.22.0/`)
    // et d'autres systèmes : sous Windows, seulement `xinput/ dinput/ sdl2/ hid/`. Le zip du buildbot les a à la racine.
    let racine = {
        let l: Vec<_> = std::fs::read_dir(&provisoire)?.flatten().collect();
        match l.as_slice() {
            [seul] if seul.file_type().is_ok_and(|t| t.is_dir()) && !PROFILS_WINDOWS.contains(&seul.file_name().to_string_lossy().as_ref()) => seul.path(),
            _ => provisoire.clone(),
        }
    };
    let windows = PROFILS_WINDOWS;
    let cible = retroarch.join("autoconfig");
    let mut ajoutes = 0;
    for r in fichiers_de(&racine)?.into_iter().filter(|r| windows.contains(&r.split('/').next().unwrap_or(""))) {
        let c = cible.join(&r);
        if c.exists() {
            continue;
        }
        if let Some(p) = c.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(racine.join(&r), &c)?;
        ajoutes += 1;
    }
    std::fs::remove_dir_all(&provisoire)?;
    Ok(ajoutes)
}

/// Le dossier des BIOS de RetroArch : `system_directory` de retroarch.cfg s'il est réglé, sinon `system`.
pub fn dossier_bios_retroarch(dossier: &Path) -> PathBuf {
    dossier_reglage_retroarch(dossier, "system_directory", "system")
}

/// La personne a-t-elle changé les boutons dans RetroArch ? Alors Frogtend ne dessine pas la disposition d'origine
/// (lot 4d). Vus : les remappages (`input_remapping_directory`, sinon `config/remaps` : `<cœur>/<nom>.rmp` pour ce
/// jeu, son dossier ou tout le cœur), et les liaisons du joueur 1 (`input_player1_*_btn|axis` autres que « nul » —
/// relevé chez Seb : toutes « nul », l'autoconfiguration fait le reste) dans `retroarch.cfg` et ses surcharges
/// (`rgui_config_directory`, sinon `config` : `<cœur>/<nom>.cfg`). Pas vus : les options de cœur qui déplacent des
/// boutons, le type de manette du port.
pub fn remappage_retroarch(dossier: &Path, coeur: &str, noms: &[&str]) -> bool {
    let tous: Vec<&str> = noms.iter().copied().chain(std::iter::once(coeur)).collect();
    let remaps = dossier_reglage_retroarch(dossier, "input_remapping_directory", "config/remaps").join(coeur);
    let surcharges = dossier_reglage_retroarch(dossier, "rgui_config_directory", "config").join(coeur);
    tous.iter().any(|n| remaps.join(format!("{n}.rmp")).is_file())
        || liaisons_changees(&std::fs::read_to_string(dossier.join("retroarch.cfg")).unwrap_or_default())
        || tous.iter().any(|n| liaisons_changees(&std::fs::read_to_string(surcharges.join(format!("{n}.cfg"))).unwrap_or_default()))
}

/// Une liaison du joueur 1 réglée à la main (`input_player1_…_btn` / `_axis` qui ne vaut ni « nul » ni rien).
fn liaisons_changees(cfg: &str) -> bool {
    cfg.lines().any(|l| {
        let Some((c, v)) = l.split_once('=') else { return false };
        let c = c.trim();
        let v = v.trim().trim_matches('"');
        c.starts_with("input_player1_") && (c.ends_with("_btn") || c.ends_with("_axis")) && !v.is_empty() && v != "nul"
    })
}

/// Les effets d'image de RetroArch proposés par Frogtend (lot 4a, ✅ Seb 28/10 : shaders par jeu ou par console) :
/// (identifiant, libellé, préréglage LIVRÉ avec RetroArch sous `shaders_slang`). Relevés dans le RetroArch 1.22.2
/// installé par Frogtend (28/10). Rien n'est téléchargé ; Frogtend n'écrit rien dans `shaders`. Les CADRES (Mega
/// Bezel, koko-aio) ne sont PAS ici : koko-aio ne marche pas sous Direct3D 11/12 (sa doc), Mega Bezel y est très lent,
/// et tous demandent le rapport d'image « Full » (réglage de la personne à changer puis rendre) — reportés (lot 4b).
/// Les libellés montrés sont dans l'interface (`src/lib/ludotheque/effetsImage.ts`), avec les mêmes identifiants.
pub const EFFETS_IMAGE: &[(&str, &str, &str)] = &[
    ("lisse", "Image adoucie", "interpolation/bicubic.slangp"),
    ("net", "Pixels nets", "pixel-art-scaling/sharp-bilinear-simple.slangp"),
    ("crt", "Télé d'époque (simple)", "crt/crt-easymode.slangp"),
    ("crt-riche", "Télé d'époque (détaillée)", "crt/crt-guest-advanced-fast.slangp"),
    ("portable", "Écran de console portable", "handheld/dot.slangp"),
];

/// Le choix d'effet pour un lancement.
#[derive(Debug, PartialEq)]
pub enum ChoixEffet {
    /// Rien à donner à RetroArch.
    Aucun,
    /// Le préréglage à donner (`--set-shader`).
    Effet(PathBuf),
    /// La personne a son propre effet réglé dans RetroArch : il est gardé (rien à lui dire à chaque partie).
    DeLaPersonne,
}

/// Les pilotes vidéo de RetroArch qui lisent les préréglages `.slangp` (les seuls proposés) ; absent : non dit.
const PILOTES_SLANG: &[&str] = &["d3d11", "d3d12", "vulkan", "glcore"];

/// Le pilote vidéo de RetroArch (`video_driver` de retroarch.cfg), s'il est dit.
pub fn pilote_video_retroarch(dossier: &Path) -> Option<String> {
    let cfg = std::fs::read_to_string(dossier.join("retroarch.cfg")).ok()?;
    cfg.lines().find_map(|l| {
        let (c, v) = l.split_once('=')?;
        (c.trim() == "video_driver").then(|| v.trim().trim_matches('"').to_string())
    })
}

/// Pourquoi les effets d'image ne sont pas possibles avec ce RetroArch (un pilote vidéo qui ne lit pas les `.slangp`).
pub fn effets_impossibles(dossier: &Path) -> Option<String> {
    match pilote_video_retroarch(dossier) {
        Some(p) if !p.is_empty() && !PILOTES_SLANG.contains(&p.as_str()) => Some(format!(
            "Ton RetroArch dessine l'image d'une façon (« {p} ») qui ne permet pas ces effets."
        )),
        _ => None,
    }
}

/// Le fichier d'un effet d'image dans ce RetroArch (sous `video_shader_dir`, sinon `shaders`), s'il y est.
pub fn fichier_effet(dossier: &Path, chemin: &str) -> Option<PathBuf> {
    let f = dossier_reglage_retroarch(dossier, "video_shader_dir", "shaders").join("shaders_slang").join(chemin);
    f.is_file().then_some(f)
}

/// L'effet à donner à RetroArch pour ce jeu. Un effet que la personne a déjà réglé dans RetroArch (pour ce jeu, son
/// dossier, son cœur ou tous : `<cœur>/<nom>.slangp|glslp|cgp`, `global.*`, cherchés dans `config`, `shaders/presets`
/// et le dossier de RetroArch) passe devant : jamais remplacé. Refusé (`Err`, dit à la personne, le jeu se lance
/// quand même) : un effet inconnu ou absent de ce RetroArch, un pilote vidéo qui ne le lit pas.
pub fn shader_retroarch(dossier: &Path, choix: &str, coeur: Option<&str>, noms: &[&str]) -> Result<ChoixEffet, String> {
    // « aucun », ou un effet de BigPEmu choisi pour la même console : rien pour RetroArch.
    if choix == "aucun" || choix.starts_with(crate::bigpemu::PREFIXE_EFFET) {
        return Ok(ChoixEffet::Aucun);
    }
    let (_, libelle, chemin) = EFFETS_IMAGE.iter().find(|(id, ..)| *id == choix).ok_or_else(|| format!("effet d'image inconnu : {choix}"))?;
    let lieux = [
        dossier_reglage_retroarch(dossier, "rgui_config_directory", "config"),
        dossier_reglage_retroarch(dossier, "video_shader_dir", "shaders").join("presets"),
        dossier.to_path_buf(),
    ];
    let ext = ["slangp", "glslp", "cgp"];
    let a_soi = lieux.iter().any(|l| {
        ext.iter().any(|e| l.join(format!("global.{e}")).is_file())
            || coeur.is_some_and(|c| noms.iter().chain(std::iter::once(&c)).any(|n| ext.iter().any(|e| l.join(c).join(format!("{n}.{e}")).is_file())))
    });
    if a_soi {
        return Ok(ChoixEffet::DeLaPersonne);
    }
    if let Some(m) = effets_impossibles(dossier) {
        return Err(m);
    }
    fichier_effet(dossier, chemin).map(ChoixEffet::Effet).ok_or_else(|| format!("l'effet « {libelle} » n'est pas dans ton RetroArch"))
}

/// Un réglage oui/non de `retroarch.cfg` (`None` : absent).
pub fn reglage_retroarch(dossier: &Path, cle: &str) -> Option<bool> {
    let cfg = std::fs::read_to_string(dossier.join("retroarch.cfg")).ok()?;
    cfg.lines().find_map(|l| {
        let (c, v) = l.split_once('=')?;
        (c.trim() == cle).then(|| v.trim().trim_matches('"').eq_ignore_ascii_case("true"))
    })
}

/// La commande réseau qui pose un effet À CHAUD (`SET_SHADER <chemin absolu>`, sans guillemets : RetroArch prend tout le
/// reste de la ligne). « aucun » : l'effet neutre d'une passe (`nearest` ou `bilinear` selon le lissage de la personne,
/// `video_smooth`) — jamais `SHADER_TOGGLE`, qui changerait `video_shader_enable` pour tous les jeux (avis lancement 30/10).
pub fn commande_effet(dossier: &Path, choix: &str) -> Result<String, String> {
    let fichier = if choix == "aucun" {
        let neutre = if reglage_retroarch(dossier, "video_smooth") == Some(true) { "bilinear.slangp" } else { "nearest.slangp" };
        fichier_effet(dossier, neutre).ok_or("l'image sans effet n'est pas dans ton RetroArch")?
    } else {
        let (_, libelle, chemin) = EFFETS_IMAGE.iter().find(|(id, ..)| *id == choix).ok_or_else(|| format!("effet d'image inconnu : {choix}"))?;
        fichier_effet(dossier, chemin).ok_or_else(|| format!("l'effet « {libelle} » n'est pas dans ton RetroArch"))?
    };
    let texte = fichier.to_string_lossy().to_string();
    if !fichier.is_absolute() || texte.contains(['\n', '\r']) {
        return Err("chemin de l'effet douteux : refusé".into());
    }
    Ok(format!("SET_SHADER {texte}"))
}

/// Remet `video_shader_enable = "false"` dans retroarch.cfg après une partie où Frogtend a posé un effet chez une
/// personne qui l'avait à « false » (RetroArch recopie la valeur de la partie en quittant : ses propres effets
/// automatiques se seraient rallumés partout). Copie à l'abri d'abord ; seulement cette ligne.
pub fn rendre_shader_enable(dossier: &Path) -> crate::erreurs::Resultat<()> {
    rendre_reglage_retroarch(dossier, "video_shader_enable", false)
}

/// Remet une clé booléenne de retroarch.cfg à `valeur` après une partie (RetroArch recopie en quittant ce que Frogtend
/// avait posé pour la partie : `video_shader_enable`, `fps_show`). Copie à l'abri d'abord ; seulement cette ligne ;
/// une clé absente le reste.
pub fn rendre_reglage_retroarch(dossier: &Path, cle: &str, valeur: bool) -> crate::erreurs::Resultat<()> {
    let voulu = if valeur { "true" } else { "false" };
    let f = dossier.join("retroarch.cfg");
    let Ok(octets) = std::fs::read(&f) else { return Ok(()) };
    // Un fichier qui n'est pas en UTF-8 (un chemin de la personne) : jamais réécrit (ses octets seraient changés).
    let Ok(texte) = String::from_utf8(octets) else {
        return Err(crate::erreurs::Erreur::Refus("retroarch.cfg n'est pas en UTF-8 : laissé tel quel".into()));
    };
    let crlf = texte.contains("\r\n");
    let mut change = false;
    let lignes: Vec<String> = texte
        .lines()
        .map(|l| {
            if l.split_once('=').is_some_and(|(c, v)| c.trim() == cle && v.trim().trim_matches('"') != voulu) {
                change = true;
                format!("{cle} = \"{voulu}\"")
            } else {
                l.to_string()
            }
        })
        .collect();
    if !change {
        return Ok(());
    }
    crate::emulateurs_profils::mettre_a_l_abri(dossier, &f)?;
    let fin = if crlf { "\r\n" } else { "\n" };
    // Écrit à côté puis renommé : une coupure ne laisse jamais un retroarch.cfg tronqué.
    let provisoire = dossier.join("retroarch.cfg.frogtend-tmp");
    std::fs::write(&provisoire, lignes.join(fin) + fin)?;
    std::fs::rename(&provisoire, &f)?;
    Ok(())
}

/// Un dossier réglé dans retroarch.cfg (`cle`), sinon `defaut` (relatif au dossier de RetroArch).
pub fn dossier_reglage_retroarch(dossier: &Path, cle: &str, defaut: &str) -> PathBuf {
    let defaut = dossier.join(defaut);
    let Ok(cfg) = std::fs::read_to_string(dossier.join("retroarch.cfg")) else { return defaut };
    for ligne in cfg.lines() {
        let Some(v) = ligne.trim().strip_prefix(cle) else { continue };
        if !v.trim_start().starts_with('=') {
            continue;
        }
        let v = v.trim().trim_start_matches('=').trim().trim_matches('"');
        {
            if v.is_empty() || v == "default" {
                return defaut;
            }
            // « :\system » = relatif au dossier de RetroArch (notation de RetroArch).
            if let Some(relatif) = v.strip_prefix(":\\").or_else(|| v.strip_prefix(":/")) {
                return dossier.join(relatif);
            }
            // Un chemin relatif l'est au dossier de RetroArch (jamais au dossier courant de Frogtend, où des BIOS
            // seraient alors écrits).
            let p = PathBuf::from(v);
            return if p.is_absolute() { p } else { dossier.join(p) };
        }
    }
    defaut
}

/// Le registre des émulateurs de ce PC (`emulateurs.json`).
pub struct Registre {
    fichier: PathBuf,
}

impl Registre {
    pub fn nouveau(fichier: &Path) -> Self {
        Registre { fichier: fichier.into() }
    }
    pub fn tous(&self) -> Vec<EmulateurInstalle> {
        std::fs::read(&self.fichier).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
    }
    pub fn retenir(&self, e: EmulateurInstalle) -> Resultat<()> {
        let mut l = self.tous();
        l.retain(|x| x.id != e.id);
        l.push(e);
        if let Some(d) = self.fichier.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&self.fichier, serde_json::to_vec_pretty(&l).unwrap())?;
        Ok(())
    }
    pub fn un(&self, id: &str) -> Option<EmulateurInstalle> {
        self.tous().into_iter().find(|e| e.id == id)
    }
}

#[cfg(test)]
mod tests_effets {
    use super::*;

    #[test]
    fn un_effet_a_chaud_par_son_chemin_absolu_et_l_effet_neutre_selon_le_lissage() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path().join("Retro Arch é");
        for f in ["crt/crt-easymode.slangp", "nearest.slangp", "bilinear.slangp"] {
            let p = r.join("shaders/shaders_slang").join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        }
        let c = commande_effet(&r, "crt").unwrap();
        assert!(c.starts_with("SET_SHADER ") && c.ends_with("crt-easymode.slangp") && !c.contains('"'), "{c}");
        assert!(c.contains("Retro Arch é"), "espaces et accents tels quels");
        assert!(commande_effet(&r, "aucun").unwrap().ends_with("nearest.slangp"));
        std::fs::write(r.join("retroarch.cfg"), "video_smooth = \"true\"\n").unwrap();
        assert!(commande_effet(&r, "aucun").unwrap().ends_with("bilinear.slangp"));
        assert!(commande_effet(&r, "inconnu").is_err());
        assert!(commande_effet(&r, "lisse").is_err(), "absent de ce RetroArch");
    }

    #[test]
    fn video_shader_enable_rendu_a_false_avec_copie_et_fins_de_ligne() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        std::fs::write(r.join("retroarch.cfg"), "a = \"1\"\r\nvideo_shader_enable = \"true\"\r\nb = \"2\"\r\n").unwrap();
        rendre_shader_enable(r).unwrap();
        let t = std::fs::read_to_string(r.join("retroarch.cfg")).unwrap();
        assert_eq!(t, "a = \"1\"\r\nvideo_shader_enable = \"false\"\r\nb = \"2\"\r\n");
        // Déjà à false : rien touché.
        let avant = std::fs::metadata(r.join("retroarch.cfg")).unwrap().modified().unwrap();
        rendre_shader_enable(r).unwrap();
        assert_eq!(std::fs::metadata(r.join("retroarch.cfg")).unwrap().modified().unwrap(), avant);
        // Pas en UTF-8 : jamais réécrit.
        std::fs::write(r.join("retroarch.cfg"), b"x = \"\xE9\"\nvideo_shader_enable = \"true\"\n").unwrap();
        assert!(rendre_shader_enable(r).is_err());
        assert!(std::fs::read(r.join("retroarch.cfg")).unwrap().ends_with(b"\"true\"\n"));
    }

    #[test]
    fn un_effet_d_image_seulement_s_il_est_livre_et_jamais_par_dessus_celui_de_la_personne() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        assert_eq!(shader_retroarch(r, "aucun", None, &[]), Ok(ChoixEffet::Aucun));
        assert!(shader_retroarch(r, "inconnu", None, &[]).is_err());
        assert!(shader_retroarch(r, "crt", Some("Snes9x"), &["Mario"]).unwrap_err().contains("n'est pas dans"));
        let f = r.join("shaders/shaders_slang/crt/crt-easymode.slangp");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, "").unwrap();
        assert_eq!(shader_retroarch(r, "crt", Some("Snes9x"), &["Mario"]), Ok(ChoixEffet::Effet(f.clone())));
        // Un pilote qui ne lit pas les .slangp : dit.
        std::fs::write(r.join("retroarch.cfg"), "video_driver = \"gl\"\n").unwrap();
        assert!(shader_retroarch(r, "crt", None, &[]).unwrap_err().contains("« gl »"));
        assert!(effets_impossibles(r).is_some());
        std::fs::write(r.join("retroarch.cfg"), "video_driver = \"d3d11\"\nvideo_shader_dir = \":\\autres\"\n").unwrap();
        assert!(shader_retroarch(r, "crt", None, &[]).is_err(), "dossier des shaders réglé ailleurs");
        std::fs::write(r.join("retroarch.cfg"), "video_driver = \"d3d11\"\n").unwrap();
        // L'effet de la personne pour ce jeu, ce cœur, ou tous : gardé.
        std::fs::create_dir_all(r.join("config/Snes9x")).unwrap();
        std::fs::write(r.join("config/Snes9x/Mario.slangp"), "").unwrap();
        assert_eq!(shader_retroarch(r, "crt", Some("Snes9x"), &["Mario"]), Ok(ChoixEffet::DeLaPersonne));
        assert!(matches!(shader_retroarch(r, "crt", Some("Snes9x"), &["Zelda"]), Ok(ChoixEffet::Effet(_))));
        std::fs::create_dir_all(r.join("shaders/presets/Snes9x")).unwrap();
        std::fs::write(r.join("shaders/presets/Snes9x/Snes9x.slangp"), "").unwrap();
        assert_eq!(shader_retroarch(r, "crt", Some("Snes9x"), &["Zelda"]), Ok(ChoixEffet::DeLaPersonne), "préréglage du cœur, rangé dans shaders/presets");
        assert!(matches!(shader_retroarch(r, "crt", Some("mGBA"), &["Zelda"]), Ok(ChoixEffet::Effet(_))));
        std::fs::write(r.join("config/global.glslp"), "").unwrap();
        assert_eq!(shader_retroarch(r, "crt", Some("mGBA"), &["Zelda"]), Ok(ChoixEffet::DeLaPersonne));
        // Chaque identifiant est unique.
        let mut ids: Vec<&str> = EFFETS_IMAGE.iter().map(|e| e.0).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), EFFETS_IMAGE.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn les_noms_de_firehouse_trouvent_leur_fiche() {
        assert_eq!(fiche_pour("Retroarch").unwrap().id, "retroarch");
        assert_eq!(fiche_pour("DuckStation").unwrap().id, "duckstation");
        assert_eq!(fiche_pour("PCSX2").unwrap().id, "pcsx2");
        assert_eq!(fiche_pour("Dolphin").unwrap().id, "dolphin");
        assert_eq!(fiche_pour("DOSBox Staging").unwrap().id, "dosbox-staging");
        assert!(fiche_pour("Project64").is_none());
    }

    #[test]
    fn les_versions_se_comparent_par_leurs_nombres() {
        assert!(plus_recente("1.22.10", "1.22.2"));
        assert!(plus_recente("v0.83.0", "v0.82.9"));
        assert!(plus_recente("2609", "2512"));
        assert!(!plus_recente("1.22.2", "1.22.2"));
    }

    #[test]
    fn la_derniere_version_de_retroarch_se_lit_dans_l_index() {
        let html = r#"<a href="/stable/1.9.0/">1.9.0</a><a href="/stable/1.22.2/">1.22.2</a><a href="/stable/1.22.10/">x</a><a href="/stable/nightly/">n</a>"#;
        assert_eq!(version_retroarch_depuis_index(html).as_deref(), Some("1.22.10"));
    }

    #[test]
    fn le_paquet_github_est_le_bon_et_jamais_les_symboles() {
        let r = json!({"tag_name": "v2.8.2", "assets": [
            {"name": "pcsx2-v2.8.2-windows-x64-Qt-symbols.7z", "browser_download_url": "s", "size": 1},
            {"name": "pcsx2-v2.8.2-windows-x64-installer.exe", "browser_download_url": "i", "size": 2},
            {"name": "pcsx2-v2.8.2-windows-x64-Qt.7z", "browser_download_url": "https://github.com/x.7z", "size": 25670075}]});
        let p = paquet_github(&r, &["windows-x64-Qt.7z"]).unwrap();
        assert_eq!((p.version.as_str(), p.url.as_str(), p.taille), ("v2.8.2", "https://github.com/x.7z", Some(25670075)));
    }

    /// Les vrais noms relevés le 01/10/2026 (API GitHub) pour les consoles récentes.
    #[test]
    fn les_consoles_recentes_trouvent_leur_paquet_windows() {
        let paquet = |id: &str, tag: &str, noms: &[&str]| {
            let assets: Vec<Value> = noms.iter().map(|n| json!({"name": n, "browser_download_url": n, "size": 1})).collect();
            let r = json!({"tag_name": tag, "published_at": "2026-10-01T05:40:32Z", "assets": assets});
            match fiche(id).unwrap().origine {
                Origine::GitHub { morceaux, .. } => paquet_github(&r, morceaux).unwrap(),
                _ => unreachable!(),
            }
        };
        let x = paquet("xemu", "v0.8.136", &[
            "xemu-0.8.136-dbg-windows-x86_64.zip", "xemu-0.8.136-windows-x86_64-pdb.zip",
            "xemu-0.8.136-dbg-windows-x86_64-pdb.zip", "xemu-0.8.136-windows-arm64.zip", "xemu-0.8.136-windows-x86_64.zip"]);
        assert_eq!((x.url.as_str(), x.version.as_str()), ("xemu-0.8.136-windows-x86_64.zip", "v0.8.136"));
        let r = paquet("rpcs3", "build-4d88114c92aece3ebe6b613a516db29882b06dc9", &[
            "rpcs3-v0.0.43-20146-4d88114c_win64_msvc.7z.sha256", "rpcs3-v0.0.43-20146-4d88114c_win64_msvc.7z"]);
        assert_eq!((r.url.as_str(), r.version.as_str()), ("rpcs3-v0.0.43-20146-4d88114c_win64_msvc.7z", "2026-10-01"));
        let a = paquet("azahar", "2126.1.2", &[
            "azahar-libretro-windows-x86_64-2126.1.2.zip", "azahar-windows-msvc-2126.1.2-installer.exe",
            "azahar-windows-msvc-2126.1.2.zip", "azahar-windows-msys2-2126.1.2.zip"]);
        assert_eq!(a.url, "azahar-windows-msvc-2126.1.2.zip");
        let xe = paquet("xenia", "44f5b4a", &["xenia_canary_linux.AppImage", "xenia_canary_windows.7z"]);
        assert_eq!((xe.url.as_str(), xe.version.as_str()), ("xenia_canary_windows.7z", "2026-10-01"), "commit → date");
        let v = paquet("vita3k", "continuous", &["windows-arm64-latest.zip", "windows-latest.zip"]);
        assert_eq!((v.url.as_str(), v.version.as_str()), ("windows-latest.zip", "2026-10-01"));
        assert_eq!(paquet("cemu", "v2.6", &["cemu-2.6-ubuntu-22.04-x64.zip", "cemu-2.6-windows-x64.zip"]).url, "cemu-2.6-windows-x64.zip");

        // Eden : Forgejo officiel, même forme de réponse (noms relevés le 01/10/2026).
        let Origine::Forgejo { morceaux, .. } = fiche("eden").unwrap().origine else { unreachable!() };
        let r = json!({"tag_name": "v0.2.1", "assets": [
            {"name": "Eden-Windows-v0.2.1-amd64-clang-pgo.zip", "browser_download_url": "a", "size": 0},
            {"name": "Eden-Windows-v0.2.1-arm64-clang-standard.zip", "browser_download_url": "b", "size": 0},
            {"name": "Eden-Windows-v0.2.1-amd64-msvc-standard.zip", "browser_download_url": "c", "size": 0},
            {"name": "Eden-Windows-v0.2.1-rog-ally-gcc-standard.zip", "browser_download_url": "d", "size": 0}]});
        assert_eq!(paquet_github(&r, morceaux).unwrap().url, "c");
    }

    #[test]
    fn un_emulateur_decrit_par_firehouse_s_installe_et_son_programme_se_trouve() {
        let d = tempfile::tempdir().unwrap();
        let zip = |nom: &str, fichiers: &[&str]| {
            let p = d.path().join(nom);
            let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
            for f in fichiers {
                z.start_file(*f, zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(b"MZ").unwrap();
            }
            z.finish().unwrap();
            p
        };
        // Programme et mode portable donnés par Firehouse (Ryubing : un dossier « portable »).
        let p = zip("r.zip", &["publish/Ryujinx.exe", "publish/libs/x.dll"]);
        let ou = d.path().join("Ryubing");
        let r = installer_paquet_decrit("Ryubing", &p, &ou, Some("Ryujinx.exe"), Some(("dossier", "portable")), None).unwrap();
        assert_eq!(r, ProgrammeTrouve::Trouve { programme: ou.join("Ryujinx.exe").to_string_lossy().into() });
        assert!(ou.join("portable").is_dir());
        // Sans programme : un seul exe utile (le désinstalleur ne compte pas).
        // (Ni un programme de préparation : la liste commune de l'attente des boutiques.)
        let p = zip("c.zip", &["citron.exe", "unins000.exe", "NDP48-x86-x64-AllOS-ENU.exe", "UEPrereqSetup_x64.exe"]);
        let r = installer_paquet_decrit("Citron", &p, &d.path().join("Citron"), None, Some(("fichier", "portable.txt")), None).unwrap();
        assert!(matches!(r, ProgrammeTrouve::Trouve { ref programme } if programme.ends_with("citron.exe")));
        assert!(d.path().join("Citron").join("portable.txt").is_file());
        // Le programme est un NOM, cherché aussi dans un sous-dossier versionné (Cemu).
        let p = zip("cemu.zip", &["Cemu_2.6/Cemu.exe", "Cemu_2.6/resources/x.dat", "LISEZMOI.txt"]);
        let r = installer_paquet_decrit("Cemu", &p, &d.path().join("Cemu"), Some("Cemu.exe"), None, None).unwrap();
        assert!(matches!(r, ProgrammeTrouve::Trouve { ref programme } if programme.ends_with("Cemu.exe")));
        // Plusieurs : la personne choisit.
        let p = zip("m.zip", &["a.exe", "outils/b.exe"]);
        let r = installer_paquet_decrit("Multi", &p, &d.path().join("Multi"), None, None, None).unwrap();
        assert_eq!(r, ProgrammeTrouve::AChoisir { candidats: vec!["a.exe".into(), "outils/b.exe".into()] });
        // Un chemin douteux est refusé, rien hors du dossier.
        assert!(installer_paquet_decrit("X", &p, &d.path().join("X"), Some("../evasion.exe"), Some(("dossier", "../hors")), None).is_ok());
        assert!(!d.path().join("hors").exists());
    }

    #[test]
    fn un_marqueur_portable_peut_etre_un_dossier() {
        let d = tempfile::tempdir().unwrap();
        let paquet = d.path().join("a.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&paquet).unwrap());
            z.start_file("azahar.exe", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"MZ").unwrap();
            z.start_file("azahar-room.exe", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"MZ").unwrap();
            z.finish().unwrap();
        }
        let dossier = d.path().join("Azahar");
        let p = installer_paquet(fiche("azahar").unwrap(), &paquet, &dossier).unwrap();
        assert_eq!(p, dossier.join("azahar.exe"), "pas azahar-room.exe");
        assert!(dossier.join("user").is_dir(), "le dossier « user » rend Azahar portable");
    }

    #[test]
    fn une_release_toujours_nommee_latest_prend_sa_date_pour_version() {
        let r = json!({"tag_name": "latest", "published_at": "2026-09-12T12:20:15Z", "assets": [
            {"name": "duckstation-windows-x64-release.zip", "browser_download_url": "u", "size": 1}]});
        let p = paquet_github(&r, &["windows-x64-release.zip"]).unwrap();
        assert_eq!(p.version, "2026-09-12");
        assert!(plus_recente("2026-10-01", &p.version));
    }

    #[test]
    fn le_paquet_de_dolphin_vient_de_son_serveur_de_mise_a_jour() {
        let v = json!({"shortrev": "2609", "artifacts": [
            {"system": "Android", "url": "a.apk"},
            {"system": "Windows x64", "url": "https://dl.dolphin-emu.org/releases/2609/dolphin-2609-x64.7z"}]});
        let p = paquet_dolphin(&v).unwrap();
        assert_eq!(p.url, "https://dl.dolphin-emu.org/releases/2609/dolphin-2609-x64.7z");
    }

    #[test]
    fn un_paquet_s_installe_en_portable_sans_ecraser_la_configuration() {
        let d = tempfile::tempdir().unwrap();
        let f = fiche("duckstation").unwrap();
        let paquet = d.path().join("duck.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&paquet).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("duckstation-qt-x64-ReleaseLTCG.exe", o).unwrap();
            z.write_all(b"MZ v2").unwrap();
            z.start_file("resources/font.ttf", o).unwrap();
            z.write_all(b"f").unwrap();
            z.finish().unwrap();
        }
        let dossier = d.path().join("Emulateurs").join("DuckStation");
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(dossier.join("settings.ini"), b"ma configuration").unwrap();
        let programme = installer_paquet(f, &paquet, &dossier).unwrap();
        assert!(programme.ends_with("duckstation-qt-x64-ReleaseLTCG.exe"));
        assert!(dossier.join("portable.txt").is_file(), "mode portable activé");
        assert_eq!(std::fs::read(dossier.join("settings.ini")).unwrap(), b"ma configuration", "configuration gardée");
        assert!(!dossier.with_file_name(format!("{}.frogtend-nouveau", dossier.file_name().unwrap().to_string_lossy())).exists());
    }

    #[test]
    fn une_mise_a_jour_met_a_l_abri_la_configuration_qu_elle_remplace() {
        let d = tempfile::tempdir().unwrap();
        let f = fiche("dosbox-staging").unwrap();
        let paquet = d.path().join("db.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&paquet).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("dosbox.exe", o).unwrap();
            z.write_all(b"MZ v2").unwrap();
            z.start_file("dosbox-staging.conf", o).unwrap();
            z.write_all(b"conf d'origine").unwrap();
            z.finish().unwrap();
        }
        let dossier = d.path().join("DOSBox");
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(dossier.join("dosbox-staging.conf"), b"ma conf").unwrap();
        installer_paquet(f, &paquet, &dossier).unwrap();
        let abris: Vec<_> = std::fs::read_dir(dossier.join(".frogtend-sauvegardes")).unwrap().flatten().collect();
        assert_eq!(std::fs::read(abris[0].path().join("dosbox-staging.conf")).unwrap(), b"ma conf");
    }

    fn zip_de(chemin: &Path, fichiers: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(chemin).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (n, c) in fichiers {
            z.start_file(*n, o).unwrap();
            z.write_all(c).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn la_mise_a_jour_de_cheat_engine_garde_les_reglages_des_profils_et_le_script_de_frogtend() {
        // Le paquet servi par Firehouse (08/12) : tout dans « Cheat Engine/ », `programme` = le NOM de l'exe.
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Cheat Engine");
        for (r, c) in [
            ("cheatengine-x86_64.exe", "ancienne"),
            ("autorun/frogtend.lua", "LE SCRIPT DE FROGTEND"),
            ("Profils/Seb/cheatengine.reg", "LES RÉGLAGES DE SEB"),
        ] {
            let p = dossier.join(r);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, c).unwrap();
        }
        let paquet = d.path().join("cheatengine.paquet");
        zip_de(
            &paquet,
            &[
                ("Cheat Engine/cheatengine-x86_64.exe", b"corrigee"),
                ("Cheat Engine/autorun/FontSizeAllForms.lua", b"-- corrige"),
            ],
        );
        let r = installer_paquet_decrit("Cheat Engine", &paquet, &dossier, Some("cheatengine-x86_64.exe"), None, None).unwrap();
        assert_eq!(r, ProgrammeTrouve::Trouve { programme: dossier.join("cheatengine-x86_64.exe").to_string_lossy().into() });
        let lire = |r: &str| std::fs::read_to_string(dossier.join(r)).unwrap();
        assert_eq!(lire("cheatengine-x86_64.exe"), "corrigee");
        assert_eq!(lire("autorun/FontSizeAllForms.lua"), "-- corrige");
        assert_eq!(lire("autorun/frogtend.lua"), "LE SCRIPT DE FROGTEND", "le script de Frogtend survit à la recopie");
        assert_eq!(lire("Profils/Seb/cheatengine.reg"), "LES RÉGLAGES DE SEB", "les réglages des profils survivent");
        assert!(!installation_inachevee(&dossier), "le témoin est effacé au succès");
    }

    #[test]
    fn une_recopie_interrompue_laisse_son_temoin() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Cheat Engine");
        std::fs::create_dir_all(&dossier).unwrap();
        let bloque = dossier.join("bloque.dll");
        std::fs::write(&bloque, b"ancien").unwrap();
        // Un fichier en lecture seule : sa copie échoue au milieu de la recopie.
        let mut perms = std::fs::metadata(&bloque).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&bloque, perms.clone()).unwrap();
        let paquet = d.path().join("ce.paquet");
        zip_de(&paquet, &[("Cheat Engine/cheatengine-x86_64.exe", b"neuf"), ("Cheat Engine/bloque.dll", b"neuf")]);
        assert!(installer_paquet_decrit("Cheat Engine", &paquet, &dossier, Some("cheatengine-x86_64.exe"), None, None).is_err());
        assert!(installation_inachevee(&dossier), "le témoin reste : l'installation se sait inachevée");
        // Réparée (fichier de nouveau modifiable), la réinstallation efface le témoin.
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&bloque, perms).unwrap();
        installer_paquet_decrit("Cheat Engine", &paquet, &dossier, Some("cheatengine-x86_64.exe"), None, None).unwrap();
        assert!(!installation_inachevee(&dossier));
    }

    #[test]
    fn une_mise_a_jour_qui_remplace_met_l_ancienne_version_a_l_abri_et_ne_touche_jamais_user() {
        // Eglantine MSVC (daily) → MinGW PGO (contrat 1.40) : d'autres DLL.
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Eglantine");
        for (r, c) in [
            ("eglantine.exe", "MSVC"),
            ("vcruntime140.dll", "msvc"),
            ("Jeux/zelda.xci", "UN JEU RANGÉ LÀ"),
            ("notes.txt", "mes notes"),
            ("styles/LISEZMOI.txt", "pas une DLL"),
            ("imageformats/qjpeg.dll", "plugin msvc"),
            ("user/nand/user/save/0000000000000000/partie.bin", "MA PARTIE"),
            ("user/config/qt-config.ini", "mes réglages"),
            ("Profils/.utilisateurs-frogtend", "Seb"),
            (".frogtend-firmware.json", "{}"),
        ] {
            let p = dossier.join(r);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, c).unwrap();
        }
        let paquet = d.path().join("eglantine.zip");
        zip_de(&paquet, &[("eglantine.exe", b"MinGW"), ("libstdc++-6.dll", b"mingw")]);
        let garder: &[&str] = &["user", "Profils"];
        let r = installer_paquet_decrit("Eglantine", &paquet, &dossier, Some("eglantine.exe"), Some(("dossier", "user")), Some(garder)).unwrap();
        assert!(matches!(r, ProgrammeTrouve::Trouve { .. }));
        let lire = |r: &str| std::fs::read_to_string(dossier.join(r)).unwrap();
        assert_eq!(lire("eglantine.exe"), "MinGW");
        assert_eq!(lire("libstdc++-6.dll"), "mingw");
        assert!(!dossier.join("vcruntime140.dll").exists() && !dossier.join("imageformats/qjpeg.dll").exists());
        assert_eq!(lire("user/nand/user/save/0000000000000000/partie.bin"), "MA PARTIE");
        assert_eq!(lire("user/config/qt-config.ini"), "mes réglages");
        assert_eq!(lire(".frogtend-firmware.json"), "{}");
        assert_eq!(lire("Profils/.utilisateurs-frogtend"), "Seb", "qui est qui dans Eden : jamais déplacé");
        // Seulement les fichiers du programme : ce que la personne a rangé là ne bouge pas.
        assert_eq!(lire("Jeux/zelda.xci"), "UN JEU RANGÉ LÀ");
        assert_eq!(lire("notes.txt"), "mes notes");
        assert_eq!(lire("styles/LISEZMOI.txt"), "pas une DLL");
        // Rien d'effacé : l'ancienne version est à l'abri, entière (sauf ce que le paquet a remplacé).
        let abris: Vec<_> = std::fs::read_dir(dossier.join(".frogtend-sauvegardes")).unwrap().flatten().collect();
        let ancienne = abris[0].path().join("ancienne-version");
        assert_eq!(std::fs::read_to_string(ancienne.join("vcruntime140.dll")).unwrap(), "msvc");
        assert_eq!(std::fs::read_to_string(ancienne.join("imageformats").join("qjpeg.dll")).unwrap(), "plugin msvc");
        assert!(!ancienne.join("user").exists() && !ancienne.join("Jeux").exists());
        assert_eq!(std::fs::read_to_string(ancienne.join("eglantine.exe")).unwrap(), "MSVC", "l'ancienne version entière");
    }

    #[cfg(windows)]
    #[test]
    fn un_fichier_de_l_ancienne_version_utilise_ailleurs_et_rien_ne_change() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Eglantine");
        std::fs::create_dir_all(dossier.join("platforms")).unwrap();
        for (r, c) in [("eglantine.exe", "ancien"), ("a.dll", "a"), ("platforms/qwindows.dll", "q"), ("z.dll", "z")] {
            std::fs::write(dossier.join(r), c).unwrap();
        }
        // Ouvert sans aucun partage (un antivirus, un débogueur…) : il ne peut pas être déplacé.
        let _verrou = std::fs::OpenOptions::new().read(true).share_mode(0).open(dossier.join("z.dll")).unwrap();
        let paquet = d.path().join("e.zip");
        zip_de(&paquet, &[("eglantine.exe", b"nouveau")]);
        let garder: &[&str] = &["user", "Profils"];
        let e = installer_paquet_decrit("Eglantine", &paquet, &dossier, Some("eglantine.exe"), None, Some(garder)).unwrap_err();
        assert!(format!("{e:?}").contains("utilisé par un autre programme"), "{e:?}");
        for (r, c) in [("eglantine.exe", "ancien"), ("a.dll", "a"), ("platforms/qwindows.dll", "q")] {
            assert_eq!(std::fs::read_to_string(dossier.join(r)).unwrap(), c, "{r} remis à sa place");
        }
        assert!(!d.path().join("Eglantine.frogtend-nouveau").exists());
    }

    #[test]
    fn seuls_les_fichiers_du_programme_sont_de_l_ancienne_version() {
        for r in ["eglantine.exe", "Qt6Core.dll", "eden-cli.pdb", "qt.conf", "platforms/qwindows.dll", "plugins/x/y.dll"] {
            assert!(est_du_programme(r), "{r}");
        }
        for r in ["notes.txt", "Jeux/zelda.xci", "Jeux/outil.exe", "styles/LISEZMOI.txt", "nx2_switches.txt", "user/x.dll"] {
            assert!(!est_du_programme(r), "{r}");
        }
    }

    #[test]
    fn un_paquet_qui_porte_des_donnees_n_est_jamais_pose_en_remplacement() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Lichii");
        std::fs::create_dir_all(dossier.join("user").join("keys")).unwrap();
        std::fs::write(dossier.join("user").join("keys").join("prod.keys"), "mes clés").unwrap();
        std::fs::write(dossier.join("lichii.exe"), "ancien").unwrap();
        let paquet = d.path().join("lichii.zip");
        zip_de(&paquet, &[("lichii.exe", b"nouveau"), ("User/keys/prod.keys", b"autres")]);
        let garder: &[&str] = &["user"];
        assert!(installer_paquet_decrit("Lichii", &paquet, &dossier, Some("lichii.exe"), None, Some(garder)).is_err());
        assert_eq!(std::fs::read_to_string(dossier.join("user").join("keys").join("prod.keys")).unwrap(), "mes clés");
        assert_eq!(std::fs::read_to_string(dossier.join("lichii.exe")).unwrap(), "ancien", "rien n'est posé");
        assert!(!d.path().join("Lichii.frogtend-nouveau").exists());
        assert!(fiche("lichii").is_some_and(|f| f.portable == Some("user/") && famille_eden(f.id)));
    }

    #[test]
    fn la_mise_a_jour_de_ryubing_remplace_le_programme_et_jamais_portable() {
        // `garder` de `emulateur_installer_firehouse` pour Ryubing (relecture lancement 15/11).
        let garder: &[&str] = &["portable", "Profils"];
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("Ryubing");
        std::fs::create_dir_all(dossier.join("portable").join("system")).unwrap();
        std::fs::write(dossier.join("portable").join("system").join("prod.keys"), "mes clés").unwrap();
        std::fs::write(dossier.join("Ryujinx.exe"), "ancien").unwrap();
        std::fs::write(dossier.join("ancienne.dll"), "vieille").unwrap();
        // Un paquet qui porte `portable/` : refusé, rien ne bouge.
        let piege = d.path().join("piege.zip");
        zip_de(&piege, &[("publish/Ryujinx.exe", b"nouveau"), ("publish/portable/system/prod.keys", b"autres")]);
        assert!(installer_paquet_decrit("Ryubing", &piege, &dossier, Some("Ryujinx.exe"), Some(("dossier", "portable")), Some(garder)).is_err());
        assert_eq!(std::fs::read_to_string(dossier.join("Ryujinx.exe")).unwrap(), "ancien");
        // Le vrai paquet (tout dans `publish/`) : la nouvelle version remplace, l'ancienne DLL part à l'abri, les clés restent.
        let paquet = d.path().join("ryubing.zip");
        zip_de(&paquet, &[("publish/Ryujinx.exe", b"nouveau"), ("publish/libs/x.dll", b"x")]);
        installer_paquet_decrit("Ryubing", &paquet, &dossier, Some("Ryujinx.exe"), Some(("dossier", "portable")), Some(garder)).unwrap();
        assert_eq!(std::fs::read_to_string(dossier.join("Ryujinx.exe")).unwrap(), "nouveau");
        assert!(!dossier.join("ancienne.dll").exists(), "jamais d'anciennes DLL mêlées aux nouvelles");
        assert_eq!(std::fs::read_to_string(dossier.join("portable").join("system").join("prod.keys")).unwrap(), "mes clés");
        let abri = crate::installation::fichiers_de(&dossier.join(".frogtend-sauvegardes")).unwrap();
        assert!(abri.iter().any(|f| f.ends_with("ancienne-version/ancienne.dll")), "{abri:?}");
    }

    #[test]
    fn les_profils_de_manette_du_depot_ne_gardent_que_windows_et_n_ecrasent_rien() {
        // La forme du zip servi par Firehouse (contrat 1.34) : un dossier racine, des systèmes de Windows et d'autres.
        let d = tempfile::tempdir().unwrap();
        let zip = d.path().join("autoconfig.zip");
        {
            let mut z = ::zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
            for (n, o) in [
                ("retroarch-joypad-autoconfig-1.22.0/xinput/XInput Controller.cfg", "nouveau"),
                ("retroarch-joypad-autoconfig-1.22.0/sdl2/Manette.cfg", "sdl"),
                ("retroarch-joypad-autoconfig-1.22.0/udev/Linux.cfg", "linux"),
                ("retroarch-joypad-autoconfig-1.22.0/README.md", "lisez-moi"),
            ] {
                z.start_file(n, ::zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut z, o.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let ra = d.path().join("RetroArch");
        std::fs::create_dir_all(ra.join("autoconfig").join("xinput")).unwrap();
        std::fs::write(ra.join("autoconfig").join("xinput").join("XInput Controller.cfg"), "celui du 7z, plus récent").unwrap();
        assert_eq!(installer_profils_manette(&zip, &ra).unwrap(), 1, "seulement le profil SDL, qui manquait");
        assert_eq!(std::fs::read_to_string(ra.join("autoconfig").join("xinput").join("XInput Controller.cfg")).unwrap(), "celui du 7z, plus récent");
        assert!(ra.join("autoconfig").join("sdl2").join("Manette.cfg").is_file());
        assert!(!ra.join("autoconfig").join("udev").exists() && !ra.join("autoconfig").join("README.md").exists());
        assert!(!ra.join("autoconfig.nouveau").exists());
    }

    #[test]
    fn le_programme_de_chaque_emulateur_est_reconnu_quelle_que_soit_sa_casse() {
        // Toutes les recherches comparent un nom passé en minuscules (`starts_with(f.programme)`) : un programme écrit
        // avec des majuscules (« mGBA.exe ») ne serait jamais reconnu, ni installé, ni préparé.
        for f in CATALOGUE {
            assert_eq!(f.programme, f.programme.to_lowercase(), "{}", f.id);
        }
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("mGBA.exe"), b"MZ").unwrap();
        let f = CATALOGUE.iter().find(|f| f.id == "mgba").unwrap();
        assert!(trouver_programme(d.path(), f).is_some_and(|p| p.ends_with("mGBA.exe")));
    }

    #[test]
    fn chaque_emulateur_reste_dans_son_dossier() {
        // Relevé dans les sources officielles le 30/09/2026.
        let attendu = [
            ("duckstation", Some("portable.txt")),
            ("pcsx2", Some("portable.ini")),
            ("dolphin", Some("portable.txt")),
            ("dosbox-staging", Some("dosbox-staging.conf")),
            ("retroarch", None), // le paquet .7z est portable de lui-même
            ("ppsspp", None),    // portable tant qu'il n'y a pas d'installed.txt
            ("mgba", Some("portable.ini")), // src/core/config.c, relevé le 26/10
            ("bigpemu", None), // `-localdata` dans sa ligne (manuel officiel, relevé le 11/11)
        ];
        assert!(fiche("bigpemu").unwrap().ligne.contains("-localdata"));
        assert_eq!(fiche_pour("BigPEmu").map(|f| f.id), Some("bigpemu"));
        // Ryubing (contrat 1.41) : le DOSSIER `portable\` à côté de Ryujinx.exe (AppDataManager.cs), jamais `-g`.
        let r = fiche("ryubing").unwrap();
        assert_eq!(r.portable, Some("portable/"));
        assert!(r.ligne.split_whitespace().all(|o| o == "-f" || o == "--hide-updates"), "chez Ryubing, un argument inconnu devient le jeu");
        assert!(matches!(r.origine, Origine::Firehouse));
        assert_eq!(fiche_pour("Ryubing").map(|f| f.id), Some("ryubing"));
        assert_eq!(fiche_pour("Ryujinx").map(|f| f.id), Some("ryubing"), "le nom LaunchBox de Ryujinx mène à sa suite");
        assert!("ryujinx.exe".starts_with(r.programme) && !famille_eden(r.id));
        for (id, portable) in attendu {
            assert_eq!(fiche(id).unwrap().portable, portable, "{id}");
        }
    }

    #[test]
    fn un_paquet_avec_un_sous_dossier_est_mis_a_plat() {
        let d = tempfile::tempdir().unwrap();
        let f = fiche("retroarch").unwrap();
        let paquet = d.path().join("ra.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&paquet).unwrap());
            z.start_file("RetroArch-Win64/retroarch.exe", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"MZ").unwrap();
            z.finish().unwrap();
        }
        let dossier = d.path().join("RetroArch");
        let p = installer_paquet(f, &paquet, &dossier).unwrap();
        assert_eq!(p, dossier.join("retroarch.exe"));
    }

    #[test]
    fn les_profils_de_manette_de_retroarch_s_ajoutent_sans_remplacer_ceux_deja_la() {
        let d = tempfile::tempdir().unwrap();
        let paquet = d.path().join("autoconfig.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&paquet).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("xinput/XInput Controller.cfg", o).unwrap();
            z.write_all(b"officiel").unwrap();
            z.start_file("dinput/Wireless Controller.cfg", o).unwrap();
            z.write_all(b"officiel").unwrap();
            z.finish().unwrap();
        }
        let ra = d.path().join("RetroArch");
        let perso = ra.join("autoconfig").join("dinput").join("Wireless Controller.cfg");
        std::fs::create_dir_all(perso.parent().unwrap()).unwrap();
        std::fs::write(&perso, b"perso").unwrap();
        assert_eq!(installer_profils_manette(&paquet, &ra).unwrap(), 1);
        assert_eq!(std::fs::read(&perso).unwrap(), b"perso");
        assert!(crate::manettes::retroarch_a_ses_profils(&ra));
        assert!(!ra.join("autoconfig.nouveau").exists());
    }

    #[test]
    fn le_nom_d_un_coeur_se_lit_dans_son_fichier_info() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("info")).unwrap();
        std::fs::write(d.path().join("info").join("snes9x_libretro.info"), "display_name = \"Nintendo - SNES / SFC (Snes9x - Current)\"\ncorename = \"Snes9x\"\n").unwrap();
        assert_eq!(nom_du_coeur(d.path(), "snes9x_libretro.dll").as_deref(), Some("Snes9x"));
        assert_eq!(nom_du_coeur(d.path(), "absent_libretro.dll"), None);
    }

    #[test]
    fn le_coeur_se_lit_dans_la_ligne_de_firehouse() {
        assert_eq!(coeur_de(r#"-L "cores\snes9x_libretro.dll" -f"#).as_deref(), Some("snes9x_libretro.dll"));
        assert_eq!(coeur_de("-f"), None);
    }

    /// Un zip de cœur comme Firehouse le sert (la `.dll` à la racine) et ses empreintes.
    fn zip_de_coeur(dossier: &Path, coeur: &str, contenu: &[u8]) -> (PathBuf, CoeurServi) {
        let chemin = dossier.join(format!("{coeur}.zip"));
        let mut z = zip::ZipWriter::new(std::fs::File::create(&chemin).unwrap());
        z.start_file(format!("{coeur}.dll"), zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(contenu).unwrap();
        z.finish().unwrap();
        let dll = dossier.join("dll-attendue");
        std::fs::write(&dll, contenu).unwrap();
        let servi = CoeurServi {
            coeur: coeur.into(),
            url: format!("/api/jeux/v1/emulateurs/retroarch/coeurs/{coeur}/fichier"),
            sha256_zip: crate::sauvegarde::empreinte(&chemin).unwrap(),
            sha256_dll: crate::sauvegarde::empreinte(&dll).unwrap(),
            version: "1.22.2".into(),
        };
        (chemin, servi)
    }

    #[test]
    fn un_coeur_servi_n_arrive_dans_retroarch_que_verifie() {
        let d = tempfile::tempdir().unwrap();
        let ra = d.path().join("RetroArch");
        std::fs::create_dir_all(&ra).unwrap();
        let (zip, servi) = zip_de_coeur(d.path(), "snes9x_libretro", b"MZ coeur snes9x");
        assert_eq!(coeur_servi(std::slice::from_ref(&servi), "snes9x_libretro.dll").map(|c| c.version.as_str()), Some("1.22.2"));
        assert!(coeur_servi(std::slice::from_ref(&servi), "bsnes_libretro.dll").is_none());
        // Un nom piégé venu du serveur n'entre jamais dans un chemin.
        for n in ["C:x_libretro", "..\\x_libretro", "a/b_libretro", "snes9x", "_libretro", "x_libretro.exe"] {
            assert!(!nom_de_coeur_sur(n), "{n}");
            assert!(installer_coeur(&zip, &ra, &CoeurServi { coeur: n.into(), ..servi.clone() }).is_err());
        }
        assert!(nom_de_coeur_sur("snes9x_libretro.dll") && nom_de_coeur_sur("mednafen_psx_hw_libretro"));
        // Zip abîmé : rien dans cores\.
        let mauvais = CoeurServi { sha256_zip: "00".into(), ..servi.clone() };
        assert!(matches!(installer_coeur(&zip, &ra, &mauvais), Err(Erreur::Conflit(_))));
        // Zip juste mais .dll différente de son empreinte : rien dans cores\, et le dossier d'extraction est parti.
        let dll_fausse = CoeurServi { sha256_dll: "00".into(), ..servi.clone() };
        assert!(matches!(installer_coeur(&zip, &ra, &dll_fausse), Err(Erreur::Conflit(_))));
        assert!(!ra.join("cores").join("snes9x_libretro.dll").exists());
        assert!(!ra.join(".telechargements").join("snes9x_libretro").exists());
        // Tout est juste : le cœur est posé, octet pour octet.
        let p = installer_coeur(&zip, &ra, &servi).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"MZ coeur snes9x");
        // Déjà là : jamais remplacé.
        std::fs::write(&p, b"le mien").unwrap();
        installer_coeur(&zip, &ra, &servi).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"le mien");
    }

    #[test]
    fn le_dossier_des_bios_de_retroarch_suit_sa_configuration() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(dossier_bios_retroarch(d.path()), d.path().join("system"));
        std::fs::write(d.path().join("retroarch.cfg"), "system_directory = \":\\bios\"\n").unwrap();
        assert_eq!(dossier_bios_retroarch(d.path()), d.path().join("bios"));
        std::fs::write(d.path().join("retroarch.cfg"), "system_directory = \"E:\\BIOS\"\n").unwrap();
        assert_eq!(dossier_bios_retroarch(d.path()), PathBuf::from("E:\\BIOS"));
        std::fs::write(d.path().join("retroarch.cfg"), "system_directory = \"bios\\\\ps\"\n").unwrap();
        assert_eq!(dossier_bios_retroarch(d.path()), d.path().join("bios").join("ps"), "relatif : au dossier de RetroArch");
    }

    #[test]
    fn le_registre_garde_un_emulateur_par_id() {
        let d = tempfile::tempdir().unwrap();
        let r = Registre::nouveau(&d.path().join("emulateurs.json"));
        let e = |v: &str| EmulateurInstalle {
            id: "pcsx2".into(),
            nom: "PCSX2".into(),
            version: Some(v.into()),
            dossier: "E:\\Emulateurs\\PCSX2".into(),
            programme: "E:\\Emulateurs\\PCSX2\\pcsx2-qt.exe".into(),
            par_frogtend: true,
            installe_le: "1".into(),
            sha256: None,
        };
        r.retenir(e("v2.8.1")).unwrap();
        r.retenir(e("v2.8.2")).unwrap();
        assert_eq!(r.tous().len(), 1);
        assert_eq!(r.un("pcsx2").unwrap().version.as_deref(), Some("v2.8.2"));
    }

    /// Essai RÉEL : télécharge les paquets 7z officiels (PCSX2, Dolphin, RetroArch) dans un dossier TEMPORAIRE et
    /// vérifie qu'ils s'installent (décompression 7z, programme trouvé). Tout est effacé à la fin.
    /// `cargo test essai_paquets_7z -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_paquets_7z() {
        let d = tempfile::tempdir().unwrap();
        for id in ["pcsx2", "dolphin", "retroarch"] {
            let f = fiche(id).unwrap();
            let p = derniere_version(f).await.unwrap();
            let paquet = d.path().join(format!("{id}.paquet"));
            let debut = std::time::Instant::now();
            let n = telecharger(&p.url, &paquet, &|_, _| {}).await.unwrap();
            let dossier = d.path().join(f.nom);
            let r = installer_paquet(f, &paquet, &dossier);
            println!(
                "{:<10} {} octets en {} s → {:?} ({} fichiers)",
                f.nom,
                n,
                debut.elapsed().as_secs(),
                r.as_ref().map(|p| p.file_name().unwrap().to_owned()),
                fichiers_de(&dossier).map(|l| l.len()).unwrap_or(0)
            );
            r.unwrap();
        }
    }

    /// Essai RÉEL (26/10) : le paquet officiel de mGBA (GitHub, ≈ 14 Mo) dans un dossier TEMPORAIRE — un seul fichier
    /// choisi, décompressé (filtres du 7z de mGBA), programme trouvé, `portable.ini` posé À CÔTÉ de lui. Rien n'est lancé.
    /// `cargo test essai_paquet_mgba -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_paquet_mgba() {
        let d = tempfile::tempdir().unwrap();
        let f = fiche("mgba").unwrap();
        let p = derniere_version(f).await.unwrap();
        println!("mGBA {} : {}", p.version, p.url);
        let paquet = d.path().join("mgba.paquet");
        let n = telecharger(&p.url, &paquet, &|_, _| {}).await.unwrap();
        let dossier = d.path().join(f.nom);
        let programme = installer_paquet(f, &paquet, &dossier).unwrap();
        println!("{n} octets → {} ({} fichiers)", programme.display(), fichiers_de(&dossier).map(|l| l.len()).unwrap_or(0));
        assert!(programme.is_file());
        assert!(programme.parent().unwrap().join("portable.ini").is_file(), "portable.ini à côté du programme");
    }

    /// Essai RÉEL : la dernière version officielle de chaque émulateur (aucun téléchargement de paquet).
    /// `cargo test essai_versions_emulateurs -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_versions_emulateurs() {
        for f in CATALOGUE {
            match derniere_version(f).await {
                Ok(p) => println!("{:<15} {:<10} {:>10} octets  {}", f.nom, p.version, p.taille.unwrap_or(0), p.url),
                Err(e) => println!("{:<15} ERREUR {e:?}", f.nom),
            }
        }
    }
}
