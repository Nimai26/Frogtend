//! Cœur de Frogtend : les commandes appelées par l'interface.
//!
//! Règle : les secrets (jeton Firehouse, identifiants des boutiques) restent de ce côté-ci.
//! L'interface ne les reçoit jamais.

pub mod bigpemu;
pub mod bios;
pub mod images_par_seconde;
pub mod captures;
pub mod boutiques;
pub mod boutiques_pc;
pub mod bibliotheque_pc;
pub mod cheatengine;
pub mod canal_ce;
pub mod tables_ce;
pub mod choix_emulateur;
pub mod clavier;
pub mod coffre;
pub mod emulateurs;
pub mod emulateurs_profils;
pub mod emplacements_parties;
pub mod commandes;
pub mod erreurs;
pub mod figer;
pub mod firehouse;
pub mod garde;
pub mod installation;
pub mod jeux_pc;
pub mod lancement;
pub mod livret;
pub mod manettes;
pub mod manettes_sdl;
pub mod medias;
pub mod memoire_courte;
pub mod locale;
pub mod gratuits;
pub mod offres_gratuites;
pub mod epic_confirmation;
pub mod luna_action;
pub mod gog_galaxy;
pub mod gog_installeur;
pub mod icones_lanceurs;
pub mod import_local;
pub mod mame;
pub mod succes;
pub mod disque;
pub mod documents;
pub mod annexes;
pub mod contenus;
pub mod contenus_switch;
pub mod envois_switch;
pub mod listes_de_jeux;
pub mod emulateur_seul;
pub mod decompression;
pub mod demenagement;
pub mod osd_manette;
pub mod ludotheque;
pub mod menu_jeu;
pub mod noyau;
pub mod options_lancement;
pub mod reglages_conseilles;
pub mod partie;
pub mod passages;
pub mod pilotage;
pub mod mods;
pub mod mods_vortex;
pub mod mods_anciens;
pub mod mods_switch;
pub mod noms_switch;
pub mod nexus;
pub mod nexus_relais;
pub mod nexus_packs;
pub mod nuage_steam;
pub mod abri_parties;
pub mod moteurs_parties;
pub mod sept_z;
pub mod lecteur_rar;
pub mod mods_activation;
pub mod mods_outils;
pub mod mods_xml;
pub mod mods_construction;
pub mod patchs_kh;
pub mod originaux_kh;
pub mod lua_kh;
pub mod retours_pose;
pub mod registre;
pub mod reconciliation;
pub mod empreintes;
pub mod eden;
pub mod ryubing;
pub mod switch_nca;
pub mod cemu;
pub mod vita3k;
pub mod xemu;
pub mod azahar;
pub mod xenia;
pub mod identification;
pub mod pack_mame;
pub mod ereader;
pub mod patchs_ps3;
pub mod plein_ecran;
pub mod installations_boutiques;
pub mod profils;
pub mod references;
pub mod restauration;
pub mod reprise_parties;
pub mod sauvegarde;
pub mod serveurs;
pub mod serveurs_installation;
pub mod serveurs_minecraft;
pub mod serveurs_rangement;
pub mod source;
pub mod telechargements;
pub mod trainers;
pub mod trainers_windows;

use serde::Serialize;
use tauri::Manager;

/// Ce que l'écran « À propos » affiche sur l'application.
#[derive(Debug, Serialize, PartialEq)]
pub struct InfosApplication {
    pub nom: String,
    pub version: String,
    pub identifiant: String,
}

/// Construit les informations de l'application à partir de sa configuration.
pub fn infos_depuis(config: &tauri::Config) -> InfosApplication {
    InfosApplication {
        nom: config.product_name.clone().unwrap_or_else(|| "Frogtend".into()),
        version: config.version.clone().unwrap_or_else(|| env!("CARGO_PKG_VERSION").into()),
        identifiant: config.identifier.clone(),
    }
}

#[tauri::command]
fn infos_application(app: tauri::AppHandle) -> InfosApplication {
    infos_depuis(app.config())
}

fn reponse_vide(code: u16) -> tauri::http::Response<Vec<u8>> {
    tauri::http::Response::builder().status(code).body(Vec::new()).unwrap()
}

/// La valeur d'un paramètre d'une adresse (`largeur=400`).
fn parametre(requete: Option<&str>, nom: &str) -> Option<String> {
    requete?.split('&').find_map(|p| p.strip_prefix(&format!("{nom}=")).map(String::from))
}

/// Répond aux adresses `jaquette://localhost/<id>?largeur=N` (sous Windows : `http://jaquette.localhost/…`) avec
/// la jaquette du profil OUVERT, en miniature si `largeur` est donnée ; avec `&visuel=fond,capture…`, le premier de
/// ces visuels du jeu (le fond du menu en jeu). Un autre profil, ou aucun, n'obtient rien.
fn repondre_jaquette(app: &tauri::AppHandle, chemin: &str, requete: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    use tauri::http::Response;
    let Ok(id) = chemin.trim_matches('/').parse::<i64>() else { return reponse_vide(400) };
    let largeur = parametre(requete, "largeur").and_then(|l| l.parse::<u32>().ok());
    let noyau = app.state::<noyau::Noyau>();
    // `?media=<id>` : UNE image précise de la galerie du jeu (lot Médias M2), sans repli.
    if let Some(media) = parametre(requete, "media") {
        let Ok(media) = media.parse::<i64>() else { return reponse_vide(400) };
        return match tauri::async_runtime::block_on(noyau.media_precis(id, media, largeur.unwrap_or(1000))) {
            Ok(Some(img)) => Response::builder()
                .status(200)
                .header("Content-Type", img.type_contenu.unwrap_or_else(|| "application/octet-stream".into()))
                .header("Cache-Control", "no-store")
                .body(img.octets)
                .unwrap(),
            Ok(None) => reponse_vide(404),
            Err(e) => {
                noyau.journaliser(&format!("galerie {id}/{media} : {e:?}"));
                reponse_vide(404)
            }
        };
    }
    // `?visuel=fond,capture` : le premier de ces visuels du jeu (le fond du menu en jeu), au lieu de la jaquette.
    let visuel = parametre(requete, "visuel").map(|v| v.replace("%2C", ",").replace("%2c", ","));
    let resultat = match &visuel {
        Some(v) => {
            let sortes: Vec<&str> = v.split(',').collect();
            tauri::async_runtime::block_on(noyau.visuel(id, &sortes, largeur.unwrap_or(crate::locale::LARGEUR_GRANDE)))
        }
        None => tauri::async_runtime::block_on(noyau.jaquette(id, largeur)),
    };
    if let Err(e) = &resultat {
        noyau.journaliser(&format!("jaquette {id} (largeur {largeur:?}, visuel {visuel:?}) : {e:?}"));
    }
    match resultat {
        Ok(Some(img)) => Response::builder()
            .status(200)
            .header("Content-Type", img.type_contenu.unwrap_or_else(|| "application/octet-stream".into()))
            .header("Cache-Control", "no-store")
            .body(img.octets)
            .unwrap(),
        _ => reponse_vide(404),
    }
}

/// Répond aux adresses `document://localhost/<jeu>/<document>/<page>?largeur=N` (sous Windows :
/// `http://document.localhost/…`) avec la page d'un livret DÉJÀ sur le PC, rendue en image pour le profil OUVERT (le
/// jeu doit lui être visible, et le document être dans la liste de CE jeu). Rien n'est téléchargé ici.
/// Forme `annexe/<jeu>/<i>/<n>/<page>?largeur=N` : la page du PDF `n` de l'annexe-fichier `i` (son archive déjà
/// décompressée), le chemin tiré de la liste de l'annexe, jamais de l'adresse.
fn repondre_document(app: &tauri::AppHandle, chemin: &str, requete: Option<&str>, range: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let morceaux: Vec<&str> = chemin.trim_matches('/').split('/').collect();
    if let [jeu, doc, "fichier"] = morceaux[..] {
        return repondre_fichier_document(app, jeu, doc, range);
    }
    if let ["annexe", jeu, i, n, page] = morceaux[..] {
        let (Ok(jeu), Ok(i), Ok(n), Ok(page)) = (jeu.parse::<i64>(), i.parse::<u32>(), n.parse::<u32>(), page.parse::<u32>()) else { return reponse_vide(400) };
        let largeur = parametre(requete, "largeur").and_then(|l| l.parse::<u32>().ok()).unwrap_or(1000);
        let noyau = app.state::<noyau::Noyau>();
        return match tauri::async_runtime::block_on(noyau.page_annexe(jeu, i, n, page, largeur)) {
            Ok(Some(img)) => tauri::http::Response::builder()
                .status(200)
                .header("Content-Type", "image/png")
                .header("Cache-Control", "no-store")
                .body(img.octets)
                .unwrap(),
            Ok(None) => reponse_vide(404),
            Err(e) => {
                noyau.journaliser(&format!("annexe {jeu}/{i}/{n} page {page} : échec ({})", annexes::sorte(&e)));
                reponse_vide(404)
            }
        };
    }
    let [jeu, doc, page] = morceaux[..] else { return reponse_vide(400) };
    let (Ok(jeu), Ok(doc), Ok(page)) = (jeu.parse::<i64>(), doc.parse::<i64>(), page.parse::<u32>()) else { return reponse_vide(400) };
    let largeur = parametre(requete, "largeur").and_then(|l| l.parse::<u32>().ok()).unwrap_or(1000);
    let noyau = app.state::<noyau::Noyau>();
    match tauri::async_runtime::block_on(noyau.page_livret(jeu, doc, page, largeur)) {
        Ok(Some(img)) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", "image/png")
            .header("Cache-Control", "no-store")
            .body(img.octets)
            .unwrap(),
        Ok(None) => reponse_vide(404),
        Err(e) => {
            noyau.journaliser(&format!("livret {jeu}/{doc} page {page} : {e:?}"));
            reponse_vide(404)
        }
    }
}

/// `serveur.localhost/<clé>?largeur=N` : l'image d'un serveur de jeux (contrat 1.56) pour le profil OUVERT, seulement si
/// sa dernière liste la donne sous la forme de l'API ; sinon 404 (l'interface montre un bandeau au nom du jeu). Gardée
/// sur le disque, dans le dossier de CE profil, sous son empreinte (`Noyau::image_serveur`) ; `&empreinte=` dans
/// l'adresse ne sert qu'à la page (une image changée = une autre adresse) et n'est pas lu ici.
fn repondre_serveur(app: &tauri::AppHandle, chemin: &str, requete: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let cle = chemin.trim_matches('/');
    let largeur = parametre(requete, "largeur").and_then(|l| l.parse::<u32>().ok()).unwrap_or(600);
    let noyau = app.state::<noyau::Noyau>();
    match tauri::async_runtime::block_on(noyau.image_serveur(cle, largeur)) {
        Ok(Some(img)) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", img.type_contenu.unwrap_or_else(|| type_d_image(&img.octets).into()))
            // Jamais gardée par le navigateur (son cache est commun à tous les profils), comme les jaquettes.
            .header("Cache-Control", "no-store")
            .body(img.octets)
            .unwrap(),
        Ok(None) => reponse_vide(404),
        // Hors ligne : rien au journal (chaque carte le redirait à chaque relevé).
        Err(erreurs::Erreur::Reseau(_)) => reponse_vide(404),
        Err(e) => {
            noyau.journaliser(&format!("image du serveur {cle} : {e:?}"));
            reponse_vide(404)
        }
    }
}

/// `vignette.localhost/<domaine>/<mod_id>/<empreinte>?largeur=N` (M2c) : la vignette d'un mod de jeu PC servie par
/// Firehouse, pour le profil OUVERT seulement, gardée sous son empreinte dans le dossier de CE profil ; jamais une
/// adresse de Nexus. Pas d'image (404 neutre, hors ligne sans copie) : 404, l'interface ne montre rien.
fn repondre_vignette(app: &tauri::AppHandle, chemin: &str, requete: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let largeur = parametre(requete, "largeur").and_then(|l| l.parse::<u32>().ok());
    let noyau = app.state::<noyau::Noyau>();
    match tauri::async_runtime::block_on(commandes::mods_pc::vignette(&noyau, chemin, largeur)) {
        Ok(Some(octets)) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", "image/webp")
            // Jamais gardée par le navigateur (son cache est commun à tous les profils), comme les jaquettes.
            .header("Cache-Control", "no-store")
            .body(octets)
            .unwrap(),
        // Hors ligne, aucun profil ouvert, profil changé, rien chez Firehouse : une vignette absente, sans bruit au journal.
        Ok(None) | Err(erreurs::Erreur::Reseau(_) | erreurs::Erreur::Profil(_) | erreurs::Erreur::Perimee(_) | erreurs::Erreur::Introuvable(_)) => reponse_vide(404),
        Err(e) => {
            // Identifiants seulement (le chemin ne porte que domaine, numéro et empreinte : jamais un chemin du PC).
            noyau.journaliser(&format!("vignette de mod {} : {e:?}", chemin.trim_matches('/')));
            reponse_vide(404)
        }
    }
}

/// `capture.localhost/<id>` : une capture d'écran du profil OUVERT (jamais celle d'un autre profil).
fn repondre_capture(app: &tauri::AppHandle, chemin: &str) -> tauri::http::Response<Vec<u8>> {
    let id = chemin.trim_matches('/');
    let noyau = app.state::<noyau::Noyau>();
    let Some(profil) = tauri::async_runtime::block_on(noyau.actif()) else { return reponse_vide(404) };
    let Some(n) = captures::de_ce_profil(&noyau.dossier, id, &profil.id) else { return reponse_vide(404) };
    match std::fs::read(&n.chemin) {
        Ok(octets) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", captures::type_image(std::path::Path::new(&n.chemin)))
            .header("Cache-Control", "no-store")
            .body(octets)
            .unwrap(),
        Err(_) => reponse_vide(404),
    }
}

/// `document.localhost/<jeu>/<document>/fichier` : une musique ou une vidéo DÉJÀ sur le PC, servie par morceaux
/// (`Range` → 206, ce qui permet d'avancer dans la lecture), pour le profil OUVERT seulement.
fn repondre_fichier_document(app: &tauri::AppHandle, jeu: &str, doc: &str, range: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let (Ok(jeu), Ok(doc)) = (jeu.parse::<i64>(), doc.parse::<i64>()) else { return reponse_vide(400) };
    let noyau = app.state::<noyau::Noyau>();
    let (fichier, sorte) = match tauri::async_runtime::block_on(noyau.fichier_document(jeu, doc)) {
        Ok(Some(f)) => f,
        Ok(None) => return reponse_vide(404),
        Err(e) => {
            noyau.journaliser(&format!("document {jeu}/{doc} : {e:?}"));
            return reponse_vide(404);
        }
    };
    reponse_morceau(&fichier, sorte, range)
}

/// La réponse à une demande de morceau d'un fichier (sans garde : `repondre_fichier_document` l'a faite).
fn reponse_morceau(fichier: &std::path::Path, sorte: &str, range: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let Ok(total) = std::fs::metadata(fichier).map(|m| m.len()) else { return reponse_vide(404) };
    let (debut, fin, partiel) = match documents::plage(range, total) {
        Ok(Some((d, f))) => (d, f, true),
        // Sans plage (rare : les lecteurs audio et vidéo en envoient toujours une) : le fichier entier, d'un bloc
        // (quelques dizaines de Mo au plus pour un document).
        Ok(None) if total == 0 => return reponse_vide(404),
        Ok(None) => (0, total - 1, false),
        Err(()) => {
            return tauri::http::Response::builder()
                .status(416)
                .header("Content-Range", format!("bytes */{total}"))
                .body(Vec::new())
                .unwrap()
        }
    };
    let Ok(octets) = documents::lire_morceau(fichier, debut, fin) else { return reponse_vide(500) };
    let mut r = tauri::http::Response::builder()
        .status(if partiel { 206 } else { 200 })
        .header("Content-Type", sorte)
        .header("Accept-Ranges", "bytes")
        // Tauri (wry) ne le pose pas lui-même : sans lui, le lecteur ne sait pas ce qu'il reçoit.
        .header("Content-Length", octets.len())
        .header("Cache-Control", "no-store");
    if partiel {
        r = r.header("Content-Range", format!("bytes {debut}-{fin}/{total}"));
    }
    r.body(octets).unwrap()
}

/// Répond aux adresses `fond://localhost/<skin>` avec la vidéo de fond de ce skin (gardée pour ce PC).
fn repondre_fond(app: &tauri::AppHandle, chemin: &str) -> tauri::http::Response<Vec<u8>> {
    let nom = chemin.trim_matches('/');
    let noyau = app.state::<noyau::Noyau>();
    match tauri::async_runtime::block_on(noyau.video_skin(&commandes::connexion(app), nom)) {
        Ok(Some(octets)) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", "video/webm")
            .body(octets)
            .unwrap(),
        _ => reponse_vide(404),
    }
}

/// Répond aux adresses `systeme://localhost/<type>?plateforme=<nom encodé>&largeur=N&e=<empreinte>` (sous Windows :
/// `http://systeme.localhost/…`) avec une image d'un système (contrat 1.28) pour le profil OUVERT. L'empreinte dans
/// l'adresse distingue deux versions d'une image (rien n'est gardé par le navigateur).
fn repondre_systeme(app: &tauri::AppHandle, chemin: &str, requete: Option<&str>, origine: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let sorte = chemin.trim_matches('/');
    let Some(nom) = parametre(requete, "plateforme").map(|n| percent_decode(&n.replace('+', " "))) else { return reponse_vide(400) };
    let largeur = parametre(requete, "largeur").and_then(|l| l.parse::<u32>().ok()).unwrap_or(400);
    let noyau = app.state::<noyau::Noyau>();
    match tauri::async_runtime::block_on(noyau.image_systeme(&nom, sorte, largeur)) {
        Ok(Some(img)) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", img.type_contenu.unwrap_or_else(|| type_d_image(&img.octets).into()))
            // Jamais gardée par le navigateur (son cache est commun à tous les profils), comme les jaquettes.
            .header("Cache-Control", "no-store")
            // Une icône monochrome sert de MASQUE CSS (teintée par le thème) : Chromium la charge avec un contrôle
            // d'origine. Seulement l'application elle-même, jamais une page tierce.
            .header("Access-Control-Allow-Origin", origine_de_l_application(origine))
            .body(img.octets)
            .unwrap(),
        Ok(None) => reponse_vide(404),
        Err(e) => {
            noyau.journaliser(&format!("image du système {nom} ({sorte}) : {e:?}"));
            reponse_vide(404)
        }
    }
}

/// L'origine de l'application à autoriser : celle de la page qui demande si c'est bien l'application (installée :
/// `http://tauri.localhost` ; en développement : `http://localhost:<port>`), sinon celle de l'application installée.
fn origine_de_l_application(origine: Option<&str>) -> String {
    match origine {
        Some(o) if o == "http://tauri.localhost" || o == "https://tauri.localhost" || o.strip_prefix("http://localhost:").is_some_and(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) => o.to_string(),
        _ => "http://tauri.localhost".to_string(),
    }
}

/// `boutique://steam/<appid>` : la jaquette officielle d'un jeu Steam, en cache (images publiques de Steam).
/// `boutique://image/<adresse encodée>[?largeur=<l>]` : une image publique d'un hôte autorisé, réduite à `l` pixels
/// si une largeur PERMISE est demandée (lot LU1 ; toute autre largeur est refusée).
fn repondre_boutique(app: &tauri::AppHandle, chemin: &str, parametres: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let cache = app.state::<noyau::Noyau>().dossier.join("images-boutiques");
    let mut morceaux = chemin.trim_matches('/').splitn(2, '/');
    // 0.286.0 : « offre/<clé> » : la jaquette d'un jeu offert, servie par Firehouse avec le jeton du profil OUVERT
    // (gardée pour ce profil) : jamais gardée par le navigateur, dont le cache est commun à tous les profils.
    if let Some(cle) = chemin.trim_matches('/').strip_prefix("offre/") {
        let noyau = app.state::<noyau::Noyau>();
        return match tauri::async_runtime::block_on(commandes::jaquette_offre(&noyau, cle)) {
            Some(octets) => tauri::http::Response::builder()
                .status(200)
                .header("Content-Type", type_d_image(&octets))
                .header("Cache-Control", "no-store")
                .body(octets)
                .unwrap(),
            None => reponse_vide(404),
        };
    }
    let image = match (morceaux.next(), morceaux.next()) {
        (Some("steam"), Some(appid)) => tauri::async_runtime::block_on(boutiques::image_steam(&cache, appid)),
        // « image/<adresse encodée> » : une image publique d'un hôte autorisé (GOG, Steam, Amazon).
        (Some("image"), Some(adresse)) => {
            let url = percent_decode(adresse);
            match boutiques::largeur_demandee(parametres) {
                Ok(None) => tauri::async_runtime::block_on(boutiques::image_par_adresse(&cache, &url)),
                Ok(Some(l)) => tauri::async_runtime::block_on(boutiques::image_reduite(&cache, &url, l)),
                Err(()) => None,
            }
        }
        _ => None,
    };
    match image {
        Some(octets) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", type_d_image(&octets))
            .header("Cache-Control", "max-age=604800")
            .body(octets)
            .unwrap(),
        None => reponse_vide(404),
    }
}

/// Le type d'une image d'après ses premiers octets (les boutiques servent du JPEG, du PNG ou du WebP).
fn type_d_image(o: &[u8]) -> &'static str {
    if o.starts_with(b"\x89PNG") {
        "image/png"
    } else if o.len() > 12 && &o[..4] == b"RIFF" && &o[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/jpeg"
    }
}

/// Décode « %2F » et compagnie (adresse passée dans le chemin du protocole).
fn percent_decode(s: &str) -> String {
    let o = s.as_bytes();
    let mut v = Vec::with_capacity(o.len());
    let mut i = 0;
    while i < o.len() {
        if o[i] == b'%' && i + 2 < o.len() {
            if let Ok(b) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                v.push(b);
                i += 3;
                continue;
            }
        }
        v.push(o[i]);
        i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Un Frogtend ENFANT qui lit une archive 7z pour son parent (voir `sept_z`) : rien d'autre, ni fenêtre ni données.
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if arguments.get(1).is_some_and(|a| a == sept_z::ARG) {
        std::process::exit(sept_z::enfant(&arguments[2..]));
    }
    let contexte = tauri::generate_context!();
    // Un lien nxm:// de Nexus (lot 0.82.0) : déposé dans la boîte aux lettres ; si un Frogtend tourne déjà, il le
    // relève et celui-ci s'arrête aussitôt, avant toute fenêtre.
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let donnees = std::path::PathBuf::from(appdata).join(&contexte.config().identifier);
        // `args_os` : un argument qui n'est pas de l'Unicode valide ne doit jamais empêcher Frogtend de démarrer.
        if nexus::au_demarrage(&donnees, std::env::args_os().map(|a| a.to_string_lossy().into_owned())) {
            return;
        }
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let dossier = app.path().app_data_dir()?;
            let n = noyau::Noyau::nouveau(&dossier, Box::new(coffre::CoffreWindows))
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            // Règle « pas de pieuvre » (0.30.0) : les médias gardés dans les données de Frogtend rejoignent le dossier
            // de leur jeu (copie vérifiée). Un disque absent : ce sera pour un prochain démarrage.
            // Le dossier des abris de parties (réglage du PC) ; les abris de l'ancien emplacement y sont rangés.
            n.regler_abris(commandes::dossier_abris_regle(app.handle()));
            // Lot S3 : les abris faits avant une opération le disent aussi à l'interface.
            commandes::brancher_abris_auto(app.handle());
            n.regler_abris_anciens(commandes::anciens_dossiers_abris(app.handle()));
            // Un jeu laissé figé par un Frogtend arrêté brutalement repart (d'après la note du menu en jeu).
            let relances = figer::initialiser(dossier.join("menu-fige.txt"));
            // Si Frogtend plante pendant « manette → clavier », aucune touche ne reste enfoncée dans Windows.
            clavier::initialiser();
            if relances > 0 {
                n.journaliser(&format!("Menu en jeu : {relances} fils d'un jeu resté figé relancés au démarrage"));
            }
            // Un jeu rendu (fin de partie, pose de mod) dont un téléchargement attendait : la file repart.
            let poignee = app.handle().clone();
            *n.relance_file.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::sync::Arc::new(move || commandes::lancer_file(&poignee)));
            app.manage(n);
            // SV7 (interface 5) : Alt+F4 ou la fermeture de la fenêtre principale pendant un rangement de Minecraft
            // Hikari APRÈS le retrait de l'ancien dossier (ou pendant un installeur de SV6 qui tourne) : refusée, et
            // l'interface le dit (« ⏳ Attends la fin »). Avant le retrait, on peut fermer.
            if let Some(w) = app.get_webview_window("main") {
                let h = app.handle().clone();
                w.on_window_event(move |e| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                        let donnees = h.state::<noyau::Noyau>().dossier.clone();
                        if let Some(m) = serveurs_rangement::fermeture_bloquee(&donnees) {
                            api.prevent_close();
                            let _ = tauri::Emitter::emit(&h, "fermeture-bloquee", m);
                        }
                    }
                });
            }
            // Les rangements (copies vérifiées, disques parfois lents ou absents) se font à part : la fenêtre s'ouvre
            // tout de suite.
            let h = app.handle().clone();
            std::thread::spawn(move || {
                let n = h.state::<noyau::Noyau>();
                if let Err(e) = n.migrer_medias() {
                    n.journaliser(&format!("migration des médias : {e:?}"));
                }
                if let Err(e) = n.migrer_abris() {
                    n.journaliser(&format!("migration des abris : {e:?}"));
                }
            });
            app.manage(menu_jeu::MenuJeu::default());
            app.manage(nexus::Nexus::default());
            app.manage(installations_boutiques::Suivi::default());
            app.manage(envois_switch::Travail::default());
            app.manage(mods_switch::Travail::default());
            // La boîte aux lettres des liens nxm:// : l'interface est prévenue quand il en arrive (elle les relève
            // quand un profil est ouvert, hors partie et hors Taodbox).
            let h = app.handle().clone();
            let boite = dossier.clone();
            std::thread::spawn(move || {
                let mut avant = 0;
                loop {
                    let n = nexus::courrier(&boite);
                    if n > 0 && n != avant {
                        let _ = tauri::Emitter::emit(&h, "nxm-recu", ());
                    }
                    avant = n;
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
            });
            // La touche du menu en jeu (armée seulement pendant une partie) ouvre le menu par-dessus le jeu.
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(|app, raccourci, evenement| {
                        if evenement.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                            commandes::touche_globale(app, raccourci);
                        }
                    })
                    .build(),
            )?;
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("jaquette", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            let parametres = requete.uri().query().map(String::from);
            // Hors du fil de l'interface : la jaquette peut venir du réseau.
            std::thread::spawn(move || {
                // Quoi qu'il arrive, l'interface reçoit une réponse (sinon l'image attendrait pour rien).
                let reponse = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    repondre_jaquette(&app, &chemin, parametres.as_deref())
                }))
                .unwrap_or_else(|_| {
                    app.state::<noyau::Noyau>().journaliser(&format!("jaquette {chemin} : échec imprévu"));
                    reponse_vide(500)
                });
                repondeur.respond(reponse)
            });
        })
        .register_asynchronous_uri_scheme_protocol("document", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            let parametres = requete.uri().query().map(String::from);
            let range = requete.headers().get("range").and_then(|v| v.to_str().ok()).map(String::from);
            // Hors du fil de l'interface : le rendu d'une page prend un moment.
            std::thread::spawn(move || {
                let reponse = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    repondre_document(&app, &chemin, parametres.as_deref(), range.as_deref())
                }))
                .unwrap_or_else(|_| reponse_vide(500));
                repondeur.respond(reponse)
            });
        })
        .register_asynchronous_uri_scheme_protocol("capture", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            std::thread::spawn(move || {
                let reponse = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| repondre_capture(&app, &chemin))).unwrap_or_else(|_| reponse_vide(500));
                repondeur.respond(reponse)
            });
        })
        .register_asynchronous_uri_scheme_protocol("fond", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            std::thread::spawn(move || repondeur.respond(repondre_fond(&app, &chemin)));
        })
        .register_asynchronous_uri_scheme_protocol("systeme", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            let parametres = requete.uri().query().map(String::from);
            let origine = requete.headers().get("origin").and_then(|v| v.to_str().ok()).map(String::from);
            // Hors du fil de l'interface : l'image peut venir du réseau.
            std::thread::spawn(move || {
                let reponse = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| repondre_systeme(&app, &chemin, parametres.as_deref(), origine.as_deref())))
                    .unwrap_or_else(|_| reponse_vide(500));
                repondeur.respond(reponse)
            });
        })
        .register_asynchronous_uri_scheme_protocol("serveur", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            let parametres = requete.uri().query().map(String::from);
            // Hors du fil de l'interface : l'image vient du réseau.
            std::thread::spawn(move || {
                let reponse = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| repondre_serveur(&app, &chemin, parametres.as_deref())))
                    .unwrap_or_else(|_| reponse_vide(500));
                repondeur.respond(reponse)
            });
        })
        .register_asynchronous_uri_scheme_protocol("vignette", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            let parametres = requete.uri().query().map(String::from);
            // Hors du fil de l'interface : l'image vient du réseau.
            std::thread::spawn(move || {
                let reponse = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| repondre_vignette(&app, &chemin, parametres.as_deref())))
                    .unwrap_or_else(|_| reponse_vide(500));
                repondeur.respond(reponse)
            });
        })
        .register_asynchronous_uri_scheme_protocol("boutique", |ctx, requete, repondeur| {
            let app = ctx.app_handle().clone();
            let chemin = requete.uri().path().to_string();
            let parametres = requete.uri().query().map(String::from);
            std::thread::spawn(move || repondeur.respond(repondre_boutique(&app, &chemin, parametres.as_deref())));
        })
        .invoke_handler(tauri::generate_handler![
            infos_application,
            commandes::profils_lister,
            commandes::profil_creer,
            commandes::profil_ouvrir,
            commandes::profil_fermer,
            commandes::profil_actif,
            commandes::profil_changer_jeton,
            commandes::profil_compte,
            commandes::profil_reconnecter,
            commandes::profil_changer_pin,
            commandes::profil_renommer,
            commandes::profil_supprimer,
            commandes::ludotheque_synchroniser,
            commandes::ludotheque_synchronisee_le,
            commandes::ludotheque_plateformes,
            commandes::plateforme_fiche,
            commandes::mod_racine_repondre,
            commandes::jeu_retirer_carte,
            commandes::ludotheque_groupes,
            commandes::ludotheque_genres,
            commandes::ludotheque_lister,
            commandes::ludotheque_au_hasard,
            commandes::ludotheque_fiche,
            commandes::ludotheque_infos,
            commandes::ludotheque_annexe_texte,
            commandes::skins_obtenir,
            commandes::skin_enregistrer,
            commandes::jeux_du_pc,
            commandes::emplacements_proposer,
            commandes::jeu_ajouter,
            commandes::telechargement_pause,
            commandes::telechargement_reprendre,
            commandes::telechargement_annuler,
            commandes::annexe_documents,
            commandes::annexe_texte_extrait,
            commandes::documents_jeu,
            commandes::medias_jeu,
            commandes::jeux_reunions,
            commandes::livret_ouvrir,
            commandes::document_arreter,
            commandes::fiches_reliees_prelire,
            commandes::document_preparer,
            commandes::espace_libre,
            commandes::dossier_jeux_propose,
            commandes::dossier_jeux_creer,
            commandes::installation_preparer,
            commandes::installation_lancer,
            commandes::installation_ailleurs,
            commandes::installation_annuler,
            commandes::installation_refaisable,
            commandes::lancement_candidats,
            commandes::lanceur_choisir,
            commandes::jeu_jouer,
            commandes::jeu_arreter_attente,
            commandes::emulateur_ouvrir_seul,
            commandes::emulateur_seul_etat,
            commandes::parties_abri,
            commandes::jeu_retirer,
            commandes::jeu_desinstaller_reste,
            commandes::parcourir,
            commandes::rpcs3_image,
            commandes::rpcs3_regler_image,
            commandes::rpcs3_patchs,
            commandes::rpcs3_patch_regler,
            commandes::mods_installes,
            commandes::mods_outils_pc,
            commandes::mods_outils_pc_refus,
            commandes::mods_outil_pc_retirer,
            commandes::mods_outils_pc_ecarter_registre,
            commandes::mod_installer,
            commandes::mod_desinstaller,
            commandes::mods_vortex_etat,
            commandes::mods_vortex_retirer,
            commandes::mods_vortex_reprendre,
            commandes::mods_vortex_remettre,
            commandes::mods_vortex_tout_remettre,
            commandes::mods_vortex_retirer_mod,
            commandes::mods_vortex_tout_ranger,
            commandes::mods_anciens_lire,
            commandes::mods_anciens_prevoir,
            commandes::mods_anciens_reconnaitre,
            commandes::mods_pc::mods_pc_jeu_nexus,
            commandes::mods_pc::mods_pc_savoir,
            commandes::mods_pc::mods_pc_liste,
            commandes::mods_pc::mods_pc_liste_gardee,
            commandes::mods_pc::mods_pc_fiche,
            commandes::mods_pc::mods_pc_nom_mod,
            commandes::mods_pc::mods_pc_preparer,
            commandes::mods_pc::mods_pc_obtenir,
            commandes::mods_pc::mods_pc_plan,
            commandes::mods_pc::mods_pc_locaux,
            commandes::mods_pc::mods_pc_local_plan,
            commandes::mods_kh::mods_pc_kh_ouverts,
            commandes::mods_kh::mods_pc_kh_preparer,
            commandes::mods_kh::mods_pc_kh_langue,
            commandes::mods_kh::mods_pc_kh_integrite,
            commandes::mods_kh::mods_pc_kh_reconnaitre,
            commandes::mods_kh::mods_pc_kh_poser,
            commandes::mods_kh::mods_pc_kh_retirer,
            commandes::mods_kh::mods_pc_kh_retrait_preparer,
            commandes::mods_kh::mods_pc_kh_suivre_steam,
            commandes::mods_kh::mods_pc_kh_annuler,
            commandes::mods_pc::mods_pc_telecharger,
            commandes::mods_pc::lanceur_du_jeu_ouvert,
            commandes::mods_pc::mods_pc_poser,
            commandes::mods_pc::mods_pc_demander,
            commandes::mods_pc::mods_pc_demande,
            commandes::packs_pc::mods_pc_packs,
            commandes::packs_pc::mods_pc_packs_gardes,
            commandes::packs_pc::mods_pc_pack,
            commandes::packs_pc::mods_pc_pack_garder_selection,
            commandes::packs_pc::mods_pc_pack_modifier,
            commandes::packs_pc::mods_pc_pack_noter_choix,
            commandes::packs_pc::mods_pc_pack_copier,
            commandes::packs_pc::mods_pc_pack_supprimer,
            commandes::packs_pc::mods_pc_pack_plan,
            commandes::packs_pc::mods_pc_pack_debut,
            commandes::packs_pc::mods_pc_pack_fin,
            commandes::packs_pc::mods_pc_pack_outils,
            commandes::packs_pc::mods_pc_pack_outils_telecharger,
            commandes::trainers_pc::trainer_etat,
            commandes::trainers_pc::trainer_reglage,
            commandes::trainers_pc::trainer_avec_le_jeu,
            commandes::trainers_pc::trainer_installe,
            commandes::trainers_pc::trainer_sans_sauvegarde,
            commandes::trainers_pc::trainer_installer,
            commandes::trainers_pc::trainer_abri_avant,
            commandes::trainers_pc::trainer_preparer,
            commandes::mods_anciens_arreter,
            commandes::mods_anciens_dossiers_proposes,
            commandes::nexus_etat,
            commandes::nexus_regler,
            commandes::nexus_oublier,
            commandes::nexus_ouvrir,
            commandes::nexus_liens,
            commandes::nexus_oublier_lien,
            commandes::nexus_lien_infos,
            commandes::nexus_installer,
            commandes::rapprocher_annonce,
            commandes::rapprocher,
            commandes::rapprochement_dernier,
            commandes::rapprochement_rattacher,
            commandes::identification_lancer,
            commandes::pack_mame_annonce,
            commandes::pack_mame_lancer,
            commandes::pack_mame_arreter,
            commandes::pack_mame_ludotheque,
            commandes::identification_annonce,
            commandes::identification_a_choisir,
            commandes::identification_choisir,
            commandes::identification_ecarter,
            commandes::jeu_fiche_base,
            commandes::rapprochement_defaire,
            commandes::rapprochement_ecarter,
            commandes::rapprochement_reprendre,
            commandes::emulateurs_recommandes,
            commandes::emulateurs_installes,
            commandes::emulateur_fiche,
            commandes::emulateur_derniere_version,
            commandes::eden_firmware,
            commandes::restauration_remplacer,
            commandes::restauration_conflits,
            commandes::restauration_apercu,
            commandes::restauration_poser_parties_pc,
            commandes::parties_reprise_apercu,
            commandes::parties_reprendre,
            commandes::parties_conflits,
            commandes::parties_conflit_regler,
            commandes::dossier_jeux_refus,
            commandes::versions_avis,
            commandes::menu_jeu_emplacement,
            commandes::menu_jeu_emplacements,
            commandes::menu_jeu_triche,
            commandes::bigpemu_triches_cochees,
            commandes::boutons_du_jeu,
            commandes::menu_jeu_agrandir,
            commandes::menu_jeu_lecture,
            commandes::effets_image,
            commandes::jeu_compilation_ps3,
            commandes::menu_jeu_effet,
            commandes::menu_jeu_fps,
            commandes::parties_abri_a_reposer,
            commandes::parties_abri_reposer,
            commandes::parties_abri_ignorer,
            commandes::rpcs3_etats_compatibles,
            commandes::rpcs3_regler_etats_compatibles,
            commandes::jeu_retirer_version,
            commandes::jeu_versions_ajoutees,
            commandes::game_bar_bouton,
            commandes::game_bar_bouton_regler,
            commandes::eden_firmware_servi,
            commandes::emulateur_installer,
            commandes::emulateur_adopter,
            commandes::retroarch_etat,
            commandes::retroarch_installer_coeur,
            commandes::bios_poser,
            commandes::firmware_servi,
            commandes::rpcs3_micrologiciel_servi,
            commandes::vita3k_firmware_manquant,
            commandes::vita3k_firmware_servi,
            commandes::emulateur_regler_manette,
            commandes::rpcs3_installer_micrologiciel,
            commandes::rpcs3_micrologiciel,
            commandes::taodbox_lance,
            commandes::taodbox_precharger,
            commandes::emulateur_installer_firehouse,
            commandes::outil_paquet,
            commandes::jeu_triches,
            commandes::cheatengine_lancer,
            commandes::cheatengine_risque,
            commandes::cheatengine_tables_posees,
            commandes::cheatengine_table_poser,
            commandes::mods_risque,
            commandes::cheatengine_abri_avant,
            commandes::cheatengine_sans_sauvegarde,
            commandes::cheatengine_sans_sauvegarde_lu,
            commandes::cheatengine_fermer,
            commandes::tables_ce_menu::table_ce_etat,
            commandes::tables_ce_menu::table_ce_activer,
            commandes::tables_ce_menu::table_ce_valeur, commandes::tables_ce_menu::table_ce_fermer,
            commandes::nuage_steam_apercu,
            commandes::parties_emplacements,
            commandes::parties_ouvrir_dossier,
            commandes::parties_abri_apercu,
            commandes::parties_abriter,
            commandes::parties_abris,
            commandes::parties_continuer_sans_abri,
            commandes::parties_abri_auto_etat,
            commandes::gog_lancement_direct,
            commandes::parties_abri_avant,
            commandes::parties_a_confirmer,
            commandes::parties_confirmer,
            commandes::succes_liste,
            commandes::succes_jeu,
            commandes::boutique_fiche,
            commandes::nuage_steam_abriter,
            commandes::gratuits_liste,
            commandes::gratuits_offres,
            commandes::gratuits_connexion_epic,
            commandes::gratuits_verifier_epic,
            commandes::gratuits_deconnecter_epic,
            commandes::gratuits_epic_confirmable,
            commandes::gratuits_confirmer_epic,
            commandes::boutique_steam_connexion,
            commandes::gratuits_obtenir_epic,
            commandes::gratuits_connexion_playstation,
            commandes::gratuits_psplus,
            commandes::gratuits_connexion,
            commandes::gratuits_recuperer,
            commandes::passage_occupe,
            commandes::gratuits_luna_lire,
            commandes::gratuits_luna_gardee,
            commandes::gratuits_luna_recuperer,
            commandes::gratuits_luna_recuperation_annuler,
            commandes::gratuits_luna_lot_noter,
            commandes::abris_regler,
            commandes::dossier_contenu,
            commandes::dossier_deplacer_contenu,
            commandes::emulateur_deplacer,
            commandes::captures_liste,
            commandes::capture_supprimer,
            commandes::capture_ouvrir_dossier,
            commandes::capture_fond,
            commandes::dossier_retirer_si_vide,
            commandes::contenus_du_jeu,
            commandes::contenus_switch_choisir,
            commandes::envois_switch_examiner,
            commandes::envois_switch_accepter,
            commandes::envois_switch_suivi,
            commandes::envois_switch_annuler,
            commandes::mods_switch_lister,
            commandes::serveurs_lister,
            commandes::serveur_demander,
            commandes::serveur_demande_geste,
            commandes::serveur_piloter,
            commandes::serveur_etat_jeu,
            commandes::serveur_installer_jeu,
            commandes::serveur_preparer_partie,
            commandes::serveur_etat_minecraft,
            commandes::serveur_jouer_minecraft,
            commandes::serveur_reprendre_minecraft,
            commandes::serveur_partie_etat,
            commandes::serveur_minecraft_preparer,
            commandes::serveur_minecraft_installer,
            commandes::serveur_minecraft_installation,
            commandes::serveur_minecraft_preparer_rangement,
            commandes::serveur_minecraft_ranger,
            commandes::serveur_minecraft_finir_rangement,
            commandes::serveur_minecraft_remettre,
            commandes::serveur_minecraft_effacer_abri,
            commandes::serveur_minecraft_ouvrir_abri,
            commandes::serveur_rangement_ouvert,
            commandes::mods_switch_telecharger,
            commandes::mods_switch_suivi,
            commandes::mods_switch_choisir,
            commandes::mods_switch_musiques_taille,
            commandes::mods_switch_musiques_preparer,
            commandes::mods_switch_retirer,
            commandes::contenus_switch_noms,
            commandes::contenus_installer,
            commandes::archive_du_jeu,
            commandes::decompresser_jeu,
            commandes::ra_etat,
            commandes::ra_regler,
            commandes::ra_oublier,
            commandes::ra_connecter_emulateurs,
            commandes::succes_retro,
            commandes::succes_steam,
            commandes::jeu_choisir_version,
            commandes::import_types_fichiers,
            commandes::import_chercher_roms,
            commandes::import_mesurer,
            commandes::import_copier,
            commandes::import_chercher_dos,
            commandes::import_chercher_mame,
            commandes::import_installer_dos,
            commandes::import_arguments_jeu_dos,
            commandes::import_ajouter,
            icones_lanceurs::boutique_icone,
            commandes::boutique_galaxy_etat,
            commandes::boutique_galaxy_jeux,
            commandes::boutique_galaxy_importer,
            commandes::boutique_galaxy_ouvrir,
            commandes::boutique_steam_etat,
            commandes::boutique_steam_regler,
            commandes::boutique_steam_oublier,
            commandes::boutique_steam_jeux,
            commandes::boutique_steam_importer,
            commandes::boutique_steam_importer_connecte,
            commandes::boutique_gog_etat,
            commandes::boutique_gog_importer_connecte,
            commandes::boutique_gog_ajouter_compte,
            commandes::boutique_gog_lecture_annuler,
            commandes::boutique_gog_oublier_compte,
            commandes::boutique_gog_avertissement_installation,
            commandes::gog_installation_preparer,
            commandes::gog_installer,
            commandes::gog_installation_annuler,
            commandes::boutique_steam_ouvrir,
            commandes::boutiques_relire_pc,
            commandes::bibliotheque_pc_envoyer,
            commandes::boutiques_retirer_possedes,
            commandes::boutiques_etat_pc,
            commandes::boutique_ouvrir,
            commandes::installations_boutiques_suivre,
            commandes::installations_boutiques_chercher,
            commandes::installations_boutiques_actif,
            commandes::installations_boutiques_oublier,
            commandes::installations_boutiques_etat,
            commandes::triche_installer,
            commandes::jeu_taille_installation,
            commandes::jeu_copie_avant_mod,
            commandes::assistant_demander,
            commandes::carte_fiche_firehouse,
            commandes::fiches_boutiques_du_profil,
            commandes::fiche_cartes_du_pc,
            commandes::assistant_journal,
            commandes::jeu_rechercher,
            commandes::jeu_demander,
            commandes::menu_jeu_etat,
            commandes::menu_jeu_reprendre,
            commandes::menu_jeu_action,
            commandes::menu_jeu_quitter,
            commandes::jeu_anti_triche,
            commandes::options_lancement::options_lancement_lister,
            commandes::options_lancement::options_lancement_ajouter,
            commandes::options_lancement::options_lancement_retirer,
            commandes::options_lancement::options_lancement_repartir,
            commandes::options_lancement::options_lancement_propositions,
            commandes::options_lancement::options_lancement_poser,
            commandes::reglages_conseilles::reglages_conseilles,
            commandes::reglages_conseilles::reglages_conseilles_poser,
            commandes::reglages_conseilles::reglages_conseilles_retirer,
            commandes::reglages_conseilles::reglages_conseilles_mettre_de_cote,
            commandes::jeu_plein_ecran_suggestion,
            commandes::references_manette,
            commandes::profils_manette_emulateur,
            commandes::reference_reprendre,
            commandes::emulateurs_traces,
            commandes::sauvegarde_lancer,
            commandes::sauvegarde_estimer,
            commandes::sauvegarde_place,
            commandes::sauvegarde_derniere,
            commandes::restauration_liste,
            commandes::restauration_preparer,
            commandes::restauration_reposer_emulateurs,
            commandes::restauration_reposer_captures,
            commandes::menu_jeu_relancer,
            commandes::menu_jeu_oublier_rechargement,
            commandes::skin_personnel,
        ])
        .build(contexte)
        .expect("impossible de démarrer Frogtend")
        .run(|app, evenement| {
            // Frogtend se ferme pendant que le menu fige un jeu : le jeu repart d'abord (jamais un jeu laissé figé).
            if let tauri::RunEvent::Exit = evenement {
                commandes::degeler_la_partie(app);
                // M5a : un trainer lancé par Frogtend ne reste jamais ouvert derrière lui (fermé par son handle).
                trainers::fermer_tout();
                // De même les Cheat Engine lancés par Frogtend (celui de la partie et ceux restés ouverts) : priés de
                // se fermer, puis leur job terminé — SEULEMENT ici, à la sortie de Frogtend (jamais en fin de partie).
                // Leurs réglages vont dans le profil, un rangement à la fois et jamais tant qu'un Cheat Engine vit.
                for (dossier, profil) in cheatengine::fermer_tout(cheatengine::ATTENTE_FERMETURE) {
                    let _ = cheatengine::ranger_si_ferme(cheatengine::CLE, &dossier, &profil);
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seule_l_application_peut_lire_une_icone_de_systeme() {
        assert_eq!(origine_de_l_application(Some("http://tauri.localhost")), "http://tauri.localhost");
        assert_eq!(origine_de_l_application(Some("http://localhost:1420")), "http://localhost:1420", "en développement");
        // Une page tierce (fenêtre web ouverte par l'application) : jamais son origine.
        for autre in ["https://exemple.fr", "http://localhost:1420.exemple.fr", "http://localhost:", "null"] {
            assert_eq!(origine_de_l_application(Some(autre)), "http://tauri.localhost", "{autre}");
        }
        assert_eq!(origine_de_l_application(None), "http://tauri.localhost");
    }

    #[test]
    fn un_morceau_de_document_se_sert_avec_ses_en_tetes() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("6842.mp4");
        std::fs::write(&f, b"0123456789").unwrap();
        let entete = |r: &tauri::http::Response<Vec<u8>>, n: &str| r.headers().get(n).map(|v| v.to_str().unwrap().to_string());
        // Une plage : 206, taille du morceau, place dans le fichier.
        let r = reponse_morceau(&f, "video/mp4", Some("bytes=2-5"));
        assert_eq!(r.status(), 206);
        assert_eq!(r.body(), b"2345");
        assert_eq!(entete(&r, "Content-Length").as_deref(), Some("4"));
        assert_eq!(entete(&r, "Content-Range").as_deref(), Some("bytes 2-5/10"));
        assert_eq!(entete(&r, "Content-Type").as_deref(), Some("video/mp4"));
        assert_eq!(entete(&r, "Accept-Ranges").as_deref(), Some("bytes"));
        // Sans plage (ou une plage mal formée) : 200, tout le fichier, sans Content-Range.
        for range in [None, Some("bytes=a-b")] {
            let r = reponse_morceau(&f, "video/mp4", range);
            assert_eq!(r.status(), 200);
            assert_eq!(r.body(), b"0123456789");
            assert_eq!(entete(&r, "Content-Length").as_deref(), Some("10"));
            assert!(entete(&r, "Content-Range").is_none());
        }
        // Hors du fichier : 416 avec la taille.
        let r = reponse_morceau(&f, "video/mp4", Some("bytes=10-"));
        assert_eq!(r.status(), 416);
        assert_eq!(entete(&r, "Content-Range").as_deref(), Some("bytes */10"));
        // Fichier absent : 404.
        assert_eq!(reponse_morceau(&d.path().join("absent.mp4"), "video/mp4", None).status(), 404);
    }

    #[test]
    fn le_type_d_image_se_reconnait() {
        assert_eq!(type_d_image(b"RIFF\x00\x00\x00\x00WEBPVP8 "), "image/webp");
        assert_eq!(type_d_image(b"\x89PNG\r\n"), "image/png");
        assert_eq!(type_d_image(b"\xff\xd8\xff"), "image/jpeg");
    }

    #[test]
    fn une_adresse_d_image_se_decode() {
        assert_eq!(percent_decode("https%3A%2F%2Fimages.gog.com%2Fa.webp%3Fnamespace%3Dgamesdb"), "https://images.gog.com/a.webp?namespace=gamesdb");
        assert_eq!(percent_decode("sans%"), "sans%");
        assert_eq!(percent_decode("%e9t%C3%A9"), "\u{FFFD}té");
    }

    /// La configuration réelle de l'application, lue comme Tauri la lit.
    fn config_reelle() -> tauri::Config {
        let texte = include_str!("../tauri.conf.json");
        serde_json::from_str(texte).expect("tauri.conf.json illisible")
    }

    #[test]
    fn l_identifiant_est_celui_decide_par_seb() {
        assert_eq!(config_reelle().identifier, "fr.hikari-no-sekai.frogtend");
    }

    #[test]
    fn les_infos_reprennent_le_nom_du_produit() {
        let infos = infos_depuis(&config_reelle());
        assert_eq!(infos.nom, "Frogtend");
        assert_eq!(infos.identifiant, "fr.hikari-no-sekai.frogtend");
    }

    #[test]
    fn l_installateur_est_par_utilisateur_et_en_francais() {
        let brut: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let nsis = &brut["bundle"]["windows"]["nsis"];
        assert_eq!(nsis["installMode"], "currentUser");
        assert_eq!(nsis["languages"][0], "French");
        assert_eq!(brut["bundle"]["createUpdaterArtifacts"], true);
    }

    #[test]
    fn les_mises_a_jour_viennent_des_releases_github_du_depot() {
        let brut: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let adresse = brut["plugins"]["updater"]["endpoints"][0].as_str().unwrap();
        assert!(adresse.starts_with("https://github.com/Nimai26/Frogtend/releases/"));
        assert!(!brut["plugins"]["updater"]["pubkey"].as_str().unwrap().is_empty());
    }
}

#[cfg(test)]
mod tests_csp {
    /// Chaque adresse servie par le cœur (un protocole déclaré plus haut) est permise par la règle de
    /// sécurité de l'interface (sinon l'image ne s'affiche pas : les captures en 0.160.0, essai de Seb 07/11).
    #[test]
    fn chaque_protocole_est_permis_par_la_csp() {
        let source = include_str!("lib.rs");
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let csp = conf["app"]["security"]["csp"].as_str().unwrap();
        let marque = concat!("register_asynchronous_uri_scheme_protocol", "(\"");
        let mut vus = 0;
        for morceau in source.split(marque).skip(1) {
            let nom = morceau.split('"').next().unwrap();
            vus += 1;
            assert!(csp.contains(&format!("http://{nom}.localhost")), "le protocole « {nom} » manque à la CSP de tauri.conf.json");
        }
        assert!(vus >= 5, "{vus} protocoles trouvés");
    }
}
