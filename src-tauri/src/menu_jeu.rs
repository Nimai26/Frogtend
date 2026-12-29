//! Le menu universel en jeu (lot 4 ter) : pendant une partie, une touche (Pause/Attn par défaut, réglable) ouvre la
//! fenêtre « menu-jeu » de Frogtend par-dessus le jeu. L'émulateur, réglé par `pilotage`, se met en pause en perdant
//! le premier plan. Le menu rend ensuite la main au jeu et lui transmet l'ordre choisi.
//!
//! Voir `docs/RECHERCHE-MENU-EN-JEU.md`.

use crate::erreurs::{Erreur, Resultat};
use crate::pilotage::Action;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;

/// Ce que valaient, au lancement, les réglages qui ne changent qu'à la partie suivante (effet de BigPEmu, compteur
/// pas en direct, triches de BigPEmu) : le menu propose de relancer tant que l'un d'eux en diffère (✅ Seb 15/11).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Instantane {
    pub effet: Option<String>,
    pub fps: Option<bool>,
    pub triches: Vec<bool>,
}

/// La partie en cours, pour le menu.
#[derive(Clone, Debug, Serialize)]
pub struct PartieEnCours {
    /// Les réglages « au prochain lancement » tels qu'au lancement (posé par `commencer`).
    #[serde(skip)]
    pub au_lancement: Option<Instantane>,
    pub jeu: i64,
    pub titre: String,
    pub plateforme: String,
    /// Le processus lancé par Frogtend (émulateur ou lanceur du jeu).
    pub pid: u32,
    /// L'émulateur, s'il est connu de Frogtend (`retroarch`, `duckstation`…).
    pub emulateur: Option<String>,
    /// Le dossier du programme de l'émulateur (aucun pour un jeu PC) : seul ce qui s'y trouve peut être arrêté de force
    /// après « Quitter ».
    pub dossier_emulateur: Option<String>,
    /// Jeu PC : figé pendant le menu (option du jeu, jamais avec un anti-triche) ; seuls les programmes de
    /// `dossier_jeu` le sont.
    pub figer: bool,
    pub dossier_jeu: Option<String>,
    /// Jeu PC : sa correspondance manette → clavier (bouton → touche), s'il en a une.
    pub clavier: Option<std::collections::BTreeMap<String, String>>,
    /// Manette → clavier : une touche tenue se répète comme sur un vrai clavier (réglage du jeu, oui par défaut).
    pub repeter_touches: bool,
    /// Émulateur figé pendant le menu (aucune pause réglable : Cemu, Xenia, xemu, Vita3K ; ou Eden/Azahar dont la
    /// pause n'a pas pu être réglée) : il n'est « en pause » qu'une fois VRAIMENT figé.
    pub figer_emulateur: bool,
    /// Le jeu lancé est une liste de disques (`.m3u`, la seule que RetroArch, DuckStation et Dolphin font défiler) :
    /// sinon « Disque suivant » n'est pas proposé (essai de Seb, 28/10 : il l'était pour une cartouche SNES).
    pub plusieurs_disques: bool,
    /// L'emplacement de sauvegarde rapide choisi dans le menu (0 à 9 ; RetroArch et MAME : ✅ Seb 28/10).
    pub emplacement: u8,
    /// RetroArch : son emplacement courant, tel que Frogtend l'a réglé (`state_slot = "0"` au lancement, puis les
    /// `STATE_SLOT_PLUS/MINUS` envoyés) — RetroArch ne sait pas sauver dans un emplacement précis.
    pub emplacement_ra: u8,
    /// RetroArch : le dossier des sauvegardes rapides du profil, et le nom du fichier lancé sans extension (pour
    /// vérifier qu'une sauvegarde est bien écrite, et garder l'ancienne).
    pub etats: Option<String>,
    pub nom_rom: Option<String>,
    /// Les touches que Frogtend envoie arrivent-elles à l'émulateur ? (Faux : Dolphin dont les raccourcis sont réglés
    /// sur une manette — le menu ne propose alors que Reprendre et Quitter.)
    pub raccourcis_clavier: bool,
    /// RetroArch en mode « hardcore » des succès (succès actifs ET hardcore) : il refuse les sauvegardes rapides — le
    /// menu ne les propose pas.
    pub etats_interdits: bool,
    /// RetroArch : les triches du jeu (son `.cht`, lu au lancement) et leur état, tenu par Frogtend (lot 3, ✅ Seb
    /// 28/10). Vide : aucun fichier. Proposées seulement si `triches_permises` (hors mode hardcore : une triche le
    /// ferait perdre pour la session — chaîne relevée dans RetroArch 1.22.2).
    pub triches: Vec<Triche>,
    pub triches_permises: bool,
    /// RetroArch : son index de triche courant, tel que Frogtend l'a amené (0 au chargement, NON vérifié en vrai ;
    /// puis les `CHEAT_INDEX_PLUS/MINUS` envoyés). Ses touches T / Y / U sont coupées par Frogtend.
    pub triche_ra: usize,
    /// RetroArch : le dossier des parties du profil (`savefile_directory`), pour les mettre à l'abri avant la
    /// PREMIÈRE triche de la partie ; et si c'est fait.
    pub parties: Option<String>,
    pub abri_triches: bool,
    /// RetroArch : le nom du cœur qui fait tourner le jeu, et celui du dossier du jeu lancé (pour montrer les boutons de
    /// la manette d'origine, et voir un remappage « par dossier » : lot 4d).
    pub coeur: Option<String>,
    pub dossier_rom: Option<String>,
    /// RetroArch : les effets d'image changeables en jeu (lot 2, ✅ Seb 30/10) — ceux présents (vide : aucun écran) ;
    /// l'effet en cours (`None` : aucun) ; l'effet est-il celui de la personne (réglé dans RetroArch : il revient à la
    /// prochaine partie) ; Frogtend en a-t-il posé un (au lancement ou en jeu) ; `video_shader_enable` avant la partie.
    pub effets: Vec<String>,
    pub effet: Option<String>,
    pub effet_de_la_personne: bool,
    pub effet_pose: bool,
    pub shader_enable_avant: Option<bool>,
    /// RPCS3 a refusé une sauvegarde rapide faute du « mode compatible » (dit dans le menu).
    pub refus_etat: bool,
    /// Les images par seconde (✅ Seb 08/11, choix par personne) : ce que l'émulateur affiche (`None` : inconnu) ;
    /// Frogtend sait-il le poser au lancement (`images_par_seconde::au_lancement`) ; la bascule en direct marche-t-elle
    /// (Eden : raccourci d'origine) ; RetroArch : `fps_show` d'avant la partie et si Frogtend l'a changé (rendu après).
    pub fps: Option<bool>,
    pub fps_au_lancement: bool,
    pub fps_en_direct: bool,
    /// La famille d'Eden : les actions dont le raccourci est encore d'origine (lu au lancement). Ryubing aussi : celles
    /// dont la touche est en place chez la personne (`ryubing::actions_d_origine`).
    #[serde(skip)]
    pub eden_d_origine: Vec<crate::pilotage::Action>,
    /// BigPEmu : F16 liée à « Reload Image » (Recommencer).
    pub reset_bigpemu: bool,
    pub fps_avant: Option<bool>,
    pub fps_pose: bool,
    /// BigPEmu : l'empreinte du jeu lancé (ses triches ; `None` : un jeu CD, pas de triches), le dossier du profil (où
    /// les choix du menu attendent le prochain lancement) et la clé de chaque triche de `triches`, dans l'ordre.
    pub empreinte: Option<String>,
    pub dossier_profil: Option<String>,
    pub cles_triches: Vec<String>,
    /// BigPEmu : ses sauvegardes rapides, pour les emplacements du menu (`None` : pas d'emplacements).
    #[serde(skip)]
    pub etats_bigpemu: Option<crate::bigpemu::EtatsBp>,
    /// Un échec d'un raccourci de sauvegarde rapide (menu fermé), à dire à la prochaine ouverture du menu (BigPEmu ne
    /// sait pas afficher un message de Frogtend).
    #[serde(skip)]
    pub message: Option<String>,
}

/// L'entrée « Images par seconde » du menu : ce qui est affiché (`None` : inconnu), et si le changement se voit tout
/// de suite (sinon : à la prochaine partie).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FpsMenu {
    pub affiche: Option<bool>,
    pub en_direct: bool,
}

/// L'écran « Effet d'image » du menu en jeu.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EffetsMenu {
    pub presents: Vec<String>,
    pub actuel: Option<String>,
    pub de_la_personne: bool,
    /// L'effet change tout de suite (RetroArch) ; sinon (BigPEmu) le choix vaut au prochain lancement.
    pub en_direct: bool,
}

/// Une triche d'un fichier `.cht` de RetroArch : son nom et si elle est active.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Triche {
    pub titre: String,
    pub active: bool,
}

/// Un `.cht` plus gros n'est pas lu (une base de codes n'en approche jamais : un fichier abîmé ou autre chose).
pub const CHT_MAX: u64 = 4 * 1024 * 1024;
/// Au-delà, les triches ne sont pas montrées (le menu se parcourt à la manette).
pub const TRICHES_MAX: usize = 500;

/// Les triches d'un `.cht` de RetroArch (`cheats = N`, `cheatK_desc`, `cheatK_enable`) ; tolère un fichier abîmé :
/// une triche sans nom s'appelle « Triche K », une valeur illisible vaut « non active ». `cheats` absent : rien.
pub fn lire_cht(texte: &str) -> Vec<Triche> {
    let mut valeurs = std::collections::HashMap::new();
    for l in texte.lines() {
        if let Some((c, v)) = l.split_once('=') {
            valeurs.insert(c.trim().to_string(), v.trim().trim_matches('"').to_string());
        }
    }
    let n = valeurs.get("cheats").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(TRICHES_MAX);
    (0..n)
        .map(|k| Triche {
            titre: valeurs.get(&format!("cheat{k}_desc")).filter(|d| !d.trim().is_empty()).cloned().unwrap_or_else(|| format!("Triche {}", k + 1)),
            active: valeurs.get(&format!("cheat{k}_enable")).is_some_and(|v| v.eq_ignore_ascii_case("true")),
        })
        .collect()
}

/// Lit le `.cht` d'un jeu s'il existe et reste raisonnable (sinon : aucune triche).
pub fn lire_fichier_cht(f: &std::path::Path) -> Vec<Triche> {
    match std::fs::metadata(f) {
        Ok(m) if m.is_file() && m.len() <= CHT_MAX => std::fs::read(f).map(|o| lire_cht(&String::from_utf8_lossy(&o))).unwrap_or_default(),
        _ => vec![],
    }
}

/// Le `.cht` que RetroArch charge seul au lancement : `<cheat_database_path>/<nom du cœur>/<nom du jeu lancé>.cht`.
pub fn fichier_cht(triches: &std::path::Path, coeur: &str, nom_rom: &str) -> std::path::PathBuf {
    triches.join(coeur).join(format!("{nom_rom}.cht"))
}

/// Les commandes pour amener l'index de triche de RetroArch de `depuis` à `vers`, pas à pas, sans compter sur un
/// passage de la dernière à la première (non vérifié).
pub fn pas_vers_triche(depuis: usize, vers: usize) -> Vec<&'static str> {
    if vers >= depuis {
        vec!["CHEAT_INDEX_PLUS"; vers - depuis]
    } else {
        vec!["CHEAT_INDEX_MINUS"; depuis - vers]
    }
}

/// Les extensions des parties chez RetroArch et ses cœurs (`.srm` de RetroArch, `.rtc` des horloges, et celles que
/// des cœurs écrivent eux-mêmes : N64, PS1, DS, Saturn, Sega CD…). Une liste FERMÉE : quand les parties sont rangées à
/// côté du jeu (`savefiles_in_content_dir`), le jeu lui-même (`.sfc`, `.chd`, `.iso`…) n'est jamais pris pour une
/// partie (relecture lancement, 28/10).
const EXTENSIONS_PARTIES: &[&str] = &["srm", "rtc", "sav", "ldci", "mcr", "eep", "fla", "sra", "mpk", "nv", "dsv", "brm", "bcr", "bkr", "ram"];

/// Les parties d'un jeu chez RetroArch (`<jeu>.srm`, `<jeu>.rtc`…), à la racine du dossier des parties et jusqu'à deux
/// niveaux de sous-dossiers (rangement par cœur, par contenu) — à mettre à l'abri avant la première triche.
pub fn parties_du_jeu(parties: &std::path::Path, nom_rom: &str) -> Vec<std::path::PathBuf> {
    let est_partie = |nom: &str| {
        nom.strip_prefix(nom_rom)
            .and_then(|r| r.strip_prefix('.'))
            .is_some_and(|ext| EXTENSIONS_PARTIES.iter().any(|e| ext.eq_ignore_ascii_case(e)))
    };
    let mut l = Vec::new();
    let mut dossiers = vec![(parties.to_path_buf(), 0)];
    while let Some((d, niveau)) = dossiers.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if niveau < 2 {
                    dossiers.push((p, niveau + 1));
                }
            } else if p.file_name().and_then(|n| n.to_str()).is_some_and(est_partie) {
                l.push(p);
            }
        }
    }
    l
}

/// Les triches de RetroArch sont-elles permises ? Pas en mode hardcore des succès (succès actifs ET hardcore : une
/// triche le ferait perdre pour la session) — la même règle que les sauvegardes rapides. `retroarch.cfg` porte
/// toujours la clé hardcore (RetroArch y recopie tout) : seuls les succès actifs du profil la rendent effective
/// (relecture lancement, 28/10 : chez Seb, hardcore « true » et succès coupés).
pub fn triches_permises_retroarch(retroarch_cfg: &str, profil_cfg: &str) -> bool {
    !retroarch_hardcore(retroarch_cfg, profil_cfg)
}

/// Ce que Frogtend sait de RetroArch avant de lancer un jeu : où sont ses parties et sauvegardes rapides, le nom du
/// jeu lancé, ses triches et si elles sont permises.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreparationRa {
    pub nom_rom: Option<String>,
    /// Le nom du dossier du jeu lancé (remappages « par dossier » de RetroArch).
    pub dossier_rom: Option<String>,
    pub etats: Option<std::path::PathBuf>,
    pub parties: Option<std::path::PathBuf>,
    pub etats_interdits: bool,
    pub triches: Vec<Triche>,
    /// Des triches cochées s'appliqueront au chargement : les parties du jeu ont été mises à l'abri avant.
    pub abri_fait: bool,
    /// Le `.cht` d'une autre version du même jeu a été repris pour celle-ci (dit au journal).
    pub cht_repris: Option<std::path::PathBuf>,
}

/// Avant le lancement par RetroArch (il lit le `.cht` en chargeant le jeu). `profil` : le dossier du profil
/// (`frogtend.cfg` y est déjà écrit pour cette partie) ; `fichier` : le jeu lancé ; `defaut` : le fichier de la version
/// d'habitude (une triche posée depuis la page Triches porte son nom). Les parties et sauvegardes rapides vont à côté
/// du jeu quand `savefiles_in_content_dir` / `savestates_in_content_dir` le disent. Des triches cochées (restées de la
/// partie d'avant) : les parties sont mises à l'abri AVANT (une copie ratée : `Err`, rien ne se lance).
pub fn preparer_ra(
    retroarch: &std::path::Path,
    profil: &std::path::Path,
    coeur: Option<&str>,
    fichier: Option<&std::path::Path>,
    defaut: Option<&std::path::Path>,
    quand: u64,
) -> Result<PreparationRa, String> {
    let principal = std::fs::read_to_string(retroarch.join("retroarch.cfg")).unwrap_or_default();
    let du_profil = std::fs::read_to_string(profil.join("frogtend.cfg")).unwrap_or_default();
    let a_cote = |cle: &str| cle_retroarch(&principal, &du_profil, cle).then(|| fichier.and_then(|f| f.parent()).map(|d| d.to_path_buf())).flatten();
    let nom_rom = fichier.and_then(|f| f.file_stem()).map(|s| s.to_string_lossy().to_string());
    let mut p = PreparationRa {
        etats: a_cote("savestates_in_content_dir").or_else(|| Some(profil.join("states"))),
        parties: a_cote("savefiles_in_content_dir").or_else(|| Some(profil.join("saves"))),
        etats_interdits: retroarch_hardcore(&principal, &du_profil),
        nom_rom: nom_rom.clone(),
        dossier_rom: fichier.and_then(|f| f.parent()).and_then(|d| d.file_name()).map(|s| s.to_string_lossy().to_string()),
        ..Default::default()
    };
    let (Some(c), Some(r)) = (coeur, nom_rom.as_deref()) else { return Ok(p) };
    let cht = fichier_cht(&profil.join("cheats"), c, r);
    // Une autre version du jeu lancée : le `.cht` posé pour la version d'habitude est repris sous son nom (seulement
    // s'il n'en a pas déjà un ; la ROM n'est jamais renommée) — TOUTES ses triches coupées : des codes d'une autre
    // région ne s'appliquent jamais sans que la personne les choisisse (relecture lancement, 28/10).
    if !cht.exists() {
        if let Some(d) = defaut.and_then(|f| f.file_stem()).map(|s| s.to_string_lossy().to_string()).filter(|d| d != r) {
            let source = fichier_cht(&profil.join("cheats"), c, &d);
            let texte = std::fs::metadata(&source).ok().filter(|m| m.is_file() && m.len() <= CHT_MAX).and_then(|_| std::fs::read(&source).ok());
            if let Some(o) = texte {
                if std::fs::write(&cht, triches_coupees(&String::from_utf8_lossy(&o))).is_ok() {
                    p.cht_repris = Some(source);
                }
            }
        }
    }
    p.triches = lire_fichier_cht(&cht);
    if !p.etats_interdits && p.triches.iter().any(|t| t.active) {
        mettre_a_l_abri_avant_triche(p.parties.as_deref(), p.etats.as_deref(), r, quand)?;
        p.abri_fait = true;
    }
    Ok(p)
}

/// Les parties et sauvegardes rapides du jeu copiées à côté (`<fichier>.avant-triche-<secondes>`) avant une triche :
/// jamais par-dessus une copie (un nom libre est cherché), pas de nouvelle copie si la dernière est identique (les
/// copies ne s'accumulent pas à chaque partie). Une copie ratée : celles faites sont retirées, `Err`.
pub fn mettre_a_l_abri_avant_triche(parties: Option<&std::path::Path>, etats: Option<&std::path::Path>, nom_rom: &str, quand: u64) -> Result<(), String> {
    let mut a_copier: Vec<std::path::PathBuf> = parties.map(|d| parties_du_jeu(d, nom_rom)).unwrap_or_default();
    if let Some(e) = etats {
        a_copier.extend(etats_du_jeu(e, nom_rom).into_iter().map(|(f, _)| f));
    }
    mettre_a_l_abri_fichiers(&a_copier, quand)
}

/// Une copie de chaque fichier à côté de lui (`<fichier>.avant-triche-<quand>`), sauf si la dernière copie est
/// identique ; une copie ratée : celles déjà faites sont retirées, `Err`.
pub fn mettre_a_l_abri_fichiers(a_copier: &[std::path::PathBuf], quand: u64) -> Result<(), String> {
    let mut faites = Vec::new();
    for f in a_copier {
        if derniere_copie_identique(f) {
            continue;
        }
        let mut copie = std::path::PathBuf::from(format!("{}.avant-triche-{quand}", f.to_string_lossy()));
        let mut n = 1;
        while copie.exists() {
            copie = std::path::PathBuf::from(format!("{}.avant-triche-{quand}-{n}", f.to_string_lossy()));
            n += 1;
        }
        if let Err(e) = std::fs::copy(f, &copie) {
            for c in &faites {
                let _ = std::fs::remove_file(c);
            }
            return Err(format!("Ta partie n'a pas pu être mise à l'abri ({e}) : aucune triche n'a été activée."));
        }
        faites.push(copie);
    }
    Ok(())
}

/// Un `.cht` dont toutes les triches sont coupées (`cheatN_enable = "false"`), le reste tel quel.
pub fn triches_coupees(texte: &str) -> String {
    texte
        .lines()
        .map(|l| match l.split_once('=') {
            Some((c, _)) if c.trim().starts_with("cheat") && c.trim().ends_with("_enable") => format!("{} = \"false\"", c.trim()),
            _ => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// Au-delà, une copie n'est pas comparée (elle est refaite) : jamais de gros fichier lu pour rien.
const COMPARAISON_MAX: u64 = 64 * 1024 * 1024;

/// Deux fichiers ont-ils le même contenu ? Lus par blocs, arrêt à la première différence ; trop gros : non.
fn memes_octets(a: &std::path::Path, b: &std::path::Path) -> bool {
    use std::io::Read;
    let (Ok(ma), Ok(mb)) = (std::fs::metadata(a), std::fs::metadata(b)) else { return false };
    if ma.len() != mb.len() || ma.len() > COMPARAISON_MAX {
        return false;
    }
    let (Ok(mut fa), Ok(mut fb)) = (std::fs::File::open(a), std::fs::File::open(b)) else { return false };
    let (mut ba, mut bb) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let Ok(na) = fa.read(&mut ba) else { return false };
        if na == 0 {
            return true;
        }
        if fb.read_exact(&mut bb[..na]).is_err() || ba[..na] != bb[..na] {
            return false;
        }
    }
}

/// La plus récente copie `.avant-triche-*` de ce fichier a-t-elle exactement le même contenu ?
fn derniere_copie_identique(f: &std::path::Path) -> bool {
    let (Some(dossier), Some(nom)) = (f.parent(), f.file_name().and_then(|n| n.to_str())) else { return false };
    let prefixe = format!("{nom}.avant-triche-");
    let derniere = std::fs::read_dir(dossier)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with(&prefixe)))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p);
    derniere.is_some_and(|c| memes_octets(&c, f))
}

/// RetroArch interdit-il les sauvegardes rapides ? (`cheevos_enable` ET `cheevos_hardcore_mode_enable` : la valeur du
/// fichier de Frogtend pour le profil l'emporte sur celle de `retroarch.cfg`.)
pub fn retroarch_hardcore(retroarch_cfg: &str, profil_cfg: &str) -> bool {
    cle_retroarch(retroarch_cfg, profil_cfg, "cheevos_enable") && cle_retroarch(retroarch_cfg, profil_cfg, "cheevos_hardcore_mode_enable")
}

/// Un réglage oui/non de RetroArch : celui du fichier de Frogtend pour le profil l'emporte sur `retroarch.cfg` (la
/// dernière ligne d'un fichier compte) ; absent : non.
pub fn cle_retroarch(retroarch_cfg: &str, profil_cfg: &str, cle: &str) -> bool {
    let lire = |t: &str| {
        t.lines().rev().find_map(|l| {
            let (c, v) = l.split_once('=')?;
            (c.trim() == cle).then(|| v.trim().trim_matches('"').eq_ignore_ascii_case("true"))
        })
    };
    lire(profil_cfg).or_else(|| lire(retroarch_cfg)).unwrap_or(false)
}

/// Les emplacements de sauvegarde rapide proposés dans le menu (0 à 9).
pub const EMPLACEMENT_MAX: u8 = 9;

/// Le nom du fichier d'une sauvegarde rapide de RetroArch : `<jeu>.state` pour l'emplacement 0, `<jeu>.state<N>`
/// ensuite (relevé chez Seb : `states\Snes9x\Super Mario World (Europe) (Rev 1).state`).
pub fn nom_etat_retroarch(nom_rom: &str, n: u8) -> String {
    if n == 0 {
        format!("{nom_rom}.state")
    } else {
        format!("{nom_rom}.state{n}")
    }
}

/// Le fichier d'une sauvegarde rapide de RetroArch dans le dossier des états du profil (ou un sous-dossier par cœur,
/// `sort_savestates_enable`), s'il existe.
pub fn fichier_etat_retroarch(etats: &std::path::Path, nom_rom: &str, n: u8) -> Option<std::path::PathBuf> {
    let nom = nom_etat_retroarch(nom_rom, n);
    let direct = etats.join(&nom);
    if direct.is_file() {
        return Some(direct);
    }
    std::fs::read_dir(etats).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).map(|d| d.join(&nom)).find(|p| p.is_file())
}

/// Les sauvegardes rapides d'un jeu : (emplacement, date de modification en secondes depuis 1970) — pour le menu
/// (« vide » ou « sauvé le … », et la question avant d'en remplacer une).
pub fn emplacements_retroarch(etats: &std::path::Path, nom_rom: &str) -> Vec<(u8, Option<u64>)> {
    (0..=EMPLACEMENT_MAX)
        .map(|n| (n, fichier_etat_retroarch(etats, nom_rom, n).and_then(|f| date_de(&f))))
        .collect()
}

/// TOUTES les sauvegardes rapides d'un jeu chez RetroArch (emplacements 0 à 9 et `.state.auto`), à la racine du
/// dossier des états et jusqu'à deux niveaux de sous-dossiers (rangement par cœur, par contenu) : (fichier, empreinte
/// = taille + date complète). Sert à les mettre TOUTES à l'abri avant une sauvegarde, puis à voir laquelle a changé
/// (RetroArch ne sait sauver que dans son emplacement courant, que la personne a pu changer : relecture de l'expert).
pub fn etats_du_jeu(etats: &std::path::Path, nom_rom: &str) -> Vec<(std::path::PathBuf, (u64, std::time::SystemTime))> {
    let est_etat = |nom: &str| {
        let Some(reste) = nom.strip_prefix(nom_rom).and_then(|r| r.strip_prefix(".state")) else { return false };
        reste.is_empty() || reste == ".auto" || (reste.len() <= 2 && reste.chars().all(|c| c.is_ascii_digit()))
    };
    let mut l = Vec::new();
    let mut dossiers = vec![(etats.to_path_buf(), 0)];
    while let Some((d, niveau)) = dossiers.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if niveau < 2 {
                    dossiers.push((p, niveau + 1));
                }
            } else if p.file_name().and_then(|n| n.to_str()).is_some_and(est_etat) {
                if let Some(em) = empreinte(&p) {
                    l.push((p, em));
                }
            }
        }
    }
    l
}

/// Taille et date de modification complète (pas à la seconde : deux sauvegardes rapprochées se distinguent).
pub fn empreinte(f: &std::path::Path) -> Option<(u64, std::time::SystemTime)> {
    let m = std::fs::metadata(f).ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// L'emplacement d'un fichier de sauvegarde rapide de RetroArch (`None` : `.state.auto` ou autre chose).
pub fn emplacement_du_fichier(f: &std::path::Path, nom_rom: &str) -> Option<u8> {
    let reste = f.file_name()?.to_str()?.strip_prefix(nom_rom)?.strip_prefix(".state")?;
    if reste.is_empty() {
        Some(0)
    } else {
        reste.parse::<u8>().ok().filter(|n| *n <= EMPLACEMENT_MAX)
    }
}

pub fn date_de(f: &std::path::Path) -> Option<u64> {
    std::fs::metadata(f).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// Le fichier lancé peut-il avoir plusieurs disques ? Une liste `.m3u`, ou un `.pbp` (PS1 : plusieurs disques dans un
/// seul fichier, que RetroArch et DuckStation font défiler sans liste).
pub fn liste_de_disques(fichier: &std::path::Path) -> bool {
    fichier.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("m3u") || e.eq_ignore_ascii_case("pbp"))
}

/// Les systèmes à disquettes dont on RETOURNE la face par « Disque suivant » (commande `DISK_NEXT` de RetroArch) :
/// toujours proposé (non vérifié sur un vrai cœur FDS).
const SYSTEMES_A_FACES: &[&str] = &["Nintendo Famicom Disk System"];

#[derive(Default)]
pub struct MenuJeu {
    pub partie: Mutex<Option<PartieEnCours>>,
    /// Le numéro de la partie en cours : la lecture de la manette d'une partie s'arrête quand il change.
    pub numero: std::sync::atomic::AtomicU64,
    /// La fenêtre du menu est-elle ouverte ? Tenu par `ouvrir_menu` et `cacher_menu` (la lecture de la manette le
    /// consulte 60 fois par seconde sans interroger la fenêtre).
    pub ouvert: std::sync::atomic::AtomicBool,
    /// Une sauvegarde ou un chargement rapide en cours (voir `prendre_etat`).
    pub etat_en_cours: std::sync::atomic::AtomicBool,
    /// « Relancer » demandé pour la partie `numero`, valable jusqu'à l'instant donné : la fin de CETTE partie porte
    /// alors « relancer » (jamais un relancement surprise bien plus tard). Vidé à l'arrêt forcé d'un émulateur figé.
    pub relance: Mutex<Option<(u64, std::time::Instant)>>,
    /// Après « Sauver puis relancer » (✅ Seb 15/11 : « oui quand cela est possible ») : l'emplacement à recharger dans la
    /// partie relancée — même jeu, même émulateur, même contenu ; pris une seule fois, au plus tard à la limite.
    pub charger_apres: Mutex<Option<ChargerApres>>,
}

/// Ce que la partie relancée doit recharger.
#[derive(Clone, Debug, PartialEq)]
pub struct ChargerApres {
    pub jeu: i64,
    pub emulateur: String,
    pub emplacement: u8,
    /// Ce qui a été sauvé : le nom du jeu chez RetroArch, l'empreinte chez BigPEmu (vide : MAME, vérifié par le jeu).
    pub contenu: String,
    pub limite: std::time::Instant,
}

/// Rendue à la fin de la sauvegarde ou du chargement, même après une erreur.
pub struct EtatEnCours<'a>(&'a MenuJeu);

impl Drop for EtatEnCours<'_> {
    fn drop(&mut self) {
        self.0.etat_en_cours.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

impl MenuJeu {
    /// À la fin de la partie `numero` : faut-il la relancer ? (La demande est prise une fois.)
    pub fn prendre_relance(&self, numero: u64) -> bool {
        let mut g = self.relance.lock().unwrap_or_else(|e| e.into_inner());
        match *g {
            Some((n, limite)) if n == numero => {
                *g = None;
                std::time::Instant::now() < limite
            }
            _ => false,
        }
    }
    /// L'émulateur a dû être arrêté de force : pas de relancement automatique (la personne relance elle-même).
    pub fn annuler_relance(&self) -> bool {
        *self.charger_apres.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.relance.lock().unwrap_or_else(|e| e.into_inner()).take().is_some()
    }
    /// Au lancement de `jeu` par `emulateur` : l'emplacement à recharger, s'il a été demandé pour lui (pris une fois ;
    /// pour un autre jeu ou trop tard, oublié).
    pub fn prendre_charger(&self, jeu: i64, emulateur: Option<&str>) -> Option<ChargerApres> {
        let c = self.charger_apres.lock().unwrap_or_else(|e| e.into_inner()).take()?;
        (c.jeu == jeu && Some(c.emulateur.as_str()) == emulateur && std::time::Instant::now() < c.limite).then_some(c)
    }
    pub fn partie(&self) -> Option<PartieEnCours> {
        self.partie.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    /// Retient la partie et rend son numéro.
    pub fn commencer(&self, mut p: PartieEnCours) -> u64 {
        p.au_lancement = Some(Instantane { effet: p.effet.clone(), fps: p.fps, triches: p.triches.iter().map(|t| t.active).collect() });
        *self.relance.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.partie.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
        self.numero.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }
    /// Oublie la partie `numero` (une partie plus récente n'est jamais effacée par la fin d'une ancienne).
    pub fn finir(&self, numero: u64) {
        if self.numero.load(std::sync::atomic::Ordering::SeqCst) == numero {
            *self.partie.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }
    /// Change l'emplacement de sauvegarde rapide choisi (−1 ou +1, de 0 à 9) ; rend le nouveau.
    pub fn changer_emplacement(&self, sens: i8) -> Option<u8> {
        let mut g = self.partie.lock().unwrap_or_else(|e| e.into_inner());
        let p = g.as_mut()?;
        // En boucle (de 9 on passe à 0 et inversement) : jamais un bouton qui se grise sous la manette.
        p.emplacement = (p.emplacement as i16 + sens as i16).rem_euclid(EMPLACEMENT_MAX as i16 + 1) as u8;
        Some(p.emplacement)
    }
    /// Prend la main pour UNE sauvegarde / un chargement à la fois (le menu et un raccourci manette ne se chevauchent
    /// jamais) ; `None` : une autre est en cours.
    pub fn prendre_etat(&self) -> Option<EtatEnCours<'_>> {
        // `then` et non `then_some` : avec `then_some`, la garde REFUSÉE était construite puis lâchée, et son `Drop`
        // rendait la main à la place de celle qui la tenait (une 3e action pouvait alors chevaucher la 1re).
        let libre = !self.etat_en_cours.swap(true, std::sync::atomic::Ordering::SeqCst);
        libre.then(|| EtatEnCours(self))
    }
    /// RetroArch : son index de triche courant, après chaque commande envoyée.
    pub fn noter_triche_ra(&self, i: usize) {
        if let Some(p) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            p.triche_ra = i;
        }
    }
    /// Une triche basculée (après le `CHEAT_TOGGLE` envoyé).
    pub fn basculer_triche(&self, k: usize) {
        if let Some(t) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|p| p.triches.get_mut(k)) {
            t.active = !t.active;
        }
    }
    /// Un message à dire à la prochaine ouverture du menu.
    pub fn noter_message(&self, m: String) {
        if let Some(p) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            p.message = Some(m);
        }
    }
    /// Le message en attente, dit une seule fois.
    pub fn prendre_message(&self) -> Option<String> {
        self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|p| p.message.take())
    }
    /// RPCS3 a refusé une sauvegarde rapide (mode compatible absent).
    pub fn noter_refus_etat(&self) {
        if let Some(p) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            p.refus_etat = true;
        }
    }
    /// Le compteur d'images par seconde a été basculé (en direct) ou choisi pour la prochaine partie : rend ce qui est
    /// maintenant choisi (`None` : inconnu, la bascule d'un état inconnu).
    pub fn noter_fps(&self, affiche: Option<bool>, en_direct: bool) -> Option<bool> {
        let mut g = self.partie.lock().unwrap_or_else(|e| e.into_inner());
        let p = g.as_mut()?;
        p.fps = match affiche {
            Some(v) => Some(v),
            None => p.fps.map(|v| !v),
        };
        // RetroArch recopiera la valeur de la partie dans son fichier commun : rendue après.
        if en_direct && p.emulateur.as_deref() == Some("retroarch") {
            p.fps_pose = true;
        }
        p.fps
    }
    /// Un effet d'image posé en jeu (`None` : aucun).
    pub fn noter_effet(&self, effet: Option<String>) {
        if let Some(p) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            // BigPEmu : rien n'est posé pendant la partie (le choix vaut au prochain lancement).
            p.effet_pose = p.emulateur.as_deref() == Some("retroarch");
            p.effet = effet;
            // `effet_de_la_personne` reste : son effet réglé dans RetroArch reviendra à la prochaine partie (un
            // « Garder » serait un mensonge).
        }
    }
    /// Les parties du jeu sont à l'abri pour cette partie (avant la première triche).
    pub fn noter_abri_triches(&self) {
        if let Some(p) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            p.abri_triches = true;
        }
    }
    /// RetroArch : son emplacement courant, après les commandes envoyées.
    pub fn noter_emplacement_ra(&self, n: u8) {
        if let Some(p) = self.partie.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            p.emplacement_ra = n;
        }
    }
    /// La partie `numero` est-elle toujours celle en cours ?
    pub fn en_cours(&self, numero: u64) -> bool {
        self.numero.load(std::sync::atomic::Ordering::SeqCst) == numero && self.partie().is_some()
    }
}

/// Ce que le menu montre : la partie et les actions possibles.
#[derive(Debug, Serialize, PartialEq)]
pub struct EtatMenu {
    pub jeu: i64,
    pub titre: String,
    pub plateforme: String,
    pub emulateur: Option<String>,
    /// Les réglages changés pendant la partie qui ne valent qu'au prochain lancement (vide : rien à relancer).
    pub a_relancer: Vec<String>,
    /// « Relancer » est possible : un émulateur que Frogtend quitte et relance (jamais un jeu PC).
    pub relancer_possible: bool,
    /// « Sauver puis relancer » : seulement là où Frogtend vérifie que la sauvegarde rapide est écrite avant de
    /// quitter (RetroArch avec ses sauvegardes connues, BigPEmu avec ses emplacements, MAME).
    pub sauver_avant: bool,
    /// Actions possibles en plus de reprendre et quitter : `reset`, `disque`, `sauver`, `charger` ; options du jeu :
    /// `fps`, `rapide`, `capture`, `muet` (`pilotage::actions`).
    pub actions: Vec<&'static str>,
    /// L'émulateur se met-il en pause quand le menu s'ouvre ? (Non pour un jeu PC.)
    pub en_pause: bool,
    /// Ouvert en Taodbox (fenêtre principale en plein écran) : le menu est à l'échelle ×2. Rempli par la commande.
    pub taodbox: bool,
    /// La fiche Firehouse que montre ce jeu pour le profil ouvert (un import relié : celle de Firehouse ; sinon
    /// `None`) — pour son fond. Rempli par la commande.
    pub fiche: Option<i64>,
    /// L'emplacement de sauvegarde rapide choisi, quand l'émulateur sait en changer depuis Frogtend (RetroArch, MAME) ;
    /// `None` : celui de l'émulateur (non choisi ici).
    pub emplacement: Option<u8>,
    /// Les triches du jeu, quand Frogtend sait les activer pendant la partie (RetroArch hors mode hardcore) ; une liste
    /// vide : aucune triche posée pour ce jeu ; `None` : pas de triches depuis le menu.
    pub triches: Option<Vec<Triche>>,
    /// Les triches changent tout de suite (RetroArch) ; sinon (BigPEmu) le choix vaut au prochain lancement.
    pub triches_en_direct: bool,
    /// Les parties du jeu sont-elles déjà à l'abri pour CETTE partie ? (Sinon la page met en garde avant la première
    /// triche ; la fenêtre du menu est réutilisée d'une partie à l'autre : c'est le cœur qui sait.)
    pub abri_triches: bool,
    /// RetroArch : l'écran des effets d'image (`None` : pas d'écran).
    pub effets: Option<EffetsMenu>,
    /// RPCS3 a refusé une sauvegarde rapide faute de son « mode compatible ».
    pub refus_etat: bool,
    /// Les images par seconde (`None` : pas d'entrée).
    pub fps: Option<FpsMenu>,
    /// Un échec d'un raccourci de sauvegarde rapide, dit une fois à l'ouverture du menu.
    pub message: Option<String>,
    /// M5a : les touches du trainer (touche → effet), seulement quand un trainer tourne pour cette partie (la page
    /// « 🎯 Trainer ») ; une liste vide : il tourne, sans touches servies. Rempli par la commande.
    pub trainer: Option<Vec<crate::nexus_relais::ToucheTrainer>>,
}

pub fn nom_action(a: Action) -> &'static str {
    match a {
        Action::Reset => "reset",
        Action::DisqueSuivant => "disque",
        Action::SauverEtat => "sauver",
        Action::ChargerEtat => "charger",
        Action::ImagesParSeconde => "fps",
        Action::AvanceRapide => "rapide",
        Action::Capture => "capture",
        Action::Muet => "muet",
    }
}

pub fn action_de(nom: &str) -> Option<Action> {
    match nom {
        "reset" => Some(Action::Reset),
        "disque" => Some(Action::DisqueSuivant),
        "sauver" => Some(Action::SauverEtat),
        "charger" => Some(Action::ChargerEtat),
        "fps" => Some(Action::ImagesParSeconde),
        "rapide" => Some(Action::AvanceRapide),
        "capture" => Some(Action::Capture),
        "muet" => Some(Action::Muet),
        _ => None,
    }
}

/// Ce qui ne vaudra qu'au prochain lancement et diffère de la partie en cours, en mots pour la personne.
pub fn a_relancer(p: &PartieEnCours, e: &str) -> Vec<String> {
    let Some(avant) = &p.au_lancement else { return vec![] };
    let mut l = Vec::new();
    if matches!(e, "bigpemu" | "ryubing") && !p.effets.is_empty() && p.effet != avant.effet {
        l.push("effet d'image".to_string());
    }
    if fps_menu(p, e).is_some_and(|f| !f.en_direct) && p.fps != avant.fps {
        l.push("compteur de fluidité".to_string());
    }
    if e == "bigpemu" && p.empreinte.is_some() {
        let n = p.triches.iter().zip(avant.triches.iter().chain(std::iter::repeat(&false))).filter(|(t, a)| t.active != **a).count();
        if n > 0 {
            l.push(format!("{n} triche{}", if n > 1 { "s" } else { "" }));
        }
    }
    l
}

pub fn etat(p: &PartieEnCours) -> EtatMenu {
    let e = p.emulateur.as_deref().unwrap_or("");
    let actions = etat_actions(p, e);
    let sauver_avant = actions.contains(&"sauver")
        && match e {
            "bigpemu" => p.etats_bigpemu.is_some(),
            "mame" => true,
            "retroarch" => p.etats.is_some() && p.nom_rom.is_some(),
            _ => false,
        };
    EtatMenu {
        a_relancer: a_relancer(p, e),
        relancer_possible: p.emulateur.is_some(),
        sauver_avant,
        fiche: None,
        jeu: p.jeu,
        titre: p.titre.clone(),
        plateforme: p.plateforme.clone(),
        emulateur: p.emulateur.clone(),
        actions,
        en_pause: crate::pilotage::se_met_en_pause(e) && !p.figer_emulateur,
        taodbox: false,
        emplacement: (matches!(e, "retroarch" | "mame") || (e == "bigpemu" && p.etats_bigpemu.is_some() && p.raccourcis_clavier)).then_some(p.emplacement),
        triches: ((e == "retroarch" && p.triches_permises && !p.etats_interdits) || (e == "bigpemu" && p.empreinte.is_some())).then(|| p.triches.clone()),
        triches_en_direct: e == "retroarch",
        abri_triches: p.abri_triches,
        refus_etat: p.refus_etat,
        fps: fps_menu(p, e),
        message: None,
        trainer: None,
        effets: (matches!(e, "retroarch" | "bigpemu" | "ryubing") && !p.effets.is_empty()).then(|| EffetsMenu {
            presents: p.effets.clone(),
            actuel: p.effet.clone(),
            de_la_personne: p.effet_de_la_personne,
            en_direct: e == "retroarch",
        }),
    }
}

/// Sauver ou charger au clavier est-il possible pour cette partie, d'après ce qui est connu AU LANCEMENT (MAME : son
/// script ne dit qu'ensuite s'il tourne ; l'appui revérifie ce que le menu propose, `raccourci_etat`) ?
pub fn etats_au_clavier(p: &PartieEnCours, a: crate::pilotage::Action) -> bool {
    let e = p.emulateur.as_deref().unwrap_or("");
    crate::pilotage::actions(e).contains(&a) && (p.raccourcis_clavier || e == "retroarch" || e == "mame") && !p.etats_interdits && e != "rpcs3"
}

/// Les actions proposées par le menu pour cette partie.
fn etat_actions(p: &PartieEnCours, e: &str) -> Vec<&'static str> {
    crate::pilotage::actions(e)
        .into_iter()
        // Un jeu de MAME qui ne gère pas les sauvegardes d'état (dit par le script au démarrage) : ni sauver ni
        // charger — une sauvegarde peu fiable serait une partie perdue (✅ Seb 19/10).
        // Des touches qui n'arriveraient pas (Dolphin, raccourcis sur une manette) : rien à proposer.
        .filter(|_| p.raccourcis_clavier || e == "retroarch" || e == "mame")
        // La famille d'Eden : Ctrl+V seulement s'il est encore son raccourci d'origine.
        .filter(|a| !matches!(a, crate::pilotage::Action::ImagesParSeconde) || !matches!(e, "eden" | "eglantine" | "lichii") || p.fps_en_direct)
        // BigPEmu : Recommencer seulement si F16 est liée à « Reload Image » chez la personne.
        .filter(|a| e != "bigpemu" || !matches!(a, crate::pilotage::Action::Reset) || p.reset_bigpemu)
        // Ses autres raccourcis : seulement ceux encore d'origine (`eden::actions_d_origine`).
        .filter(|a| matches!(a, crate::pilotage::Action::ImagesParSeconde) || !matches!(e, "eden" | "eglantine" | "lichii") || p.eden_d_origine.contains(a))
        // Ryubing : seulement les touches en place chez la personne (`ryubing::actions_d_origine`, dans le même champ).
        .filter(|a| e != "ryubing" || p.eden_d_origine.contains(a))
        // Le mode « hardcore » des succès : pas de sauvegarde rapide (RetroArch les refuserait).
        .filter(|a| !p.etats_interdits || !matches!(a, crate::pilotage::Action::SauverEtat | crate::pilotage::Action::ChargerEtat))
        // DOSBox Staging change de disque par sa propre configuration : gardé tel quel.
        .filter(|a| {
            !matches!(a, crate::pilotage::Action::DisqueSuivant) || p.plusieurs_disques || e == "dosbox-staging" || SYSTEMES_A_FACES.contains(&p.plateforme.as_str())
        })
        .filter(|a| {
            e != "mame"
                || !matches!(a, crate::pilotage::Action::SauverEtat | crate::pilotage::Action::ChargerEtat)
                || p.dossier_emulateur.as_deref().and_then(|d| crate::pilotage::jeu_mame(std::path::Path::new(d))).is_some_and(|(_, sauve)| sauve)
        })
        .map(nom_action)
        .collect()
}

/// L'entrée « Images par seconde » : en direct quand la bascule part tout de suite (RetroArch, MAME, Eden avec son
/// raccourci d'origine, et les touches qui arrivent) ; sinon, seulement si Frogtend sait la poser au lancement (RPCS3).
fn fps_menu(p: &PartieEnCours, e: &str) -> Option<FpsMenu> {
    let en_direct = crate::pilotage::actions(e).contains(&crate::pilotage::Action::ImagesParSeconde)
        && (p.raccourcis_clavier || e == "retroarch" || e == "mame")
        && (!matches!(e, "eden" | "eglantine" | "lichii") || p.fps_en_direct);
    (en_direct || p.fps_au_lancement).then_some(FpsMenu { affiche: p.fps, en_direct })
}

/// RetroArch a-t-il un jeu en cours ? Sa commande `GET_STATUS` (command.c de la 1.22.2, `command_get_status`) répond
/// « GET_STATUS PLAYING|PAUSED <système>,<jeu>,crc32=… » avec un jeu chargé, « GET_STATUS CONTENTLESS » sinon. `None` :
/// pas de réponse.
pub fn statut_retroarch() -> Option<String> {
    let s = std::net::UdpSocket::bind("127.0.0.1:0").ok()?;
    s.set_read_timeout(Some(std::time::Duration::from_millis(500))).ok()?;
    s.send_to(b"GET_STATUS\n", ("127.0.0.1", crate::pilotage::PORT_RETROARCH)).ok()?;
    let mut b = [0u8; 512];
    let n = s.recv(&mut b).ok()?;
    Some(String::from_utf8_lossy(&b[..n]).trim().to_string())
}

/// La réponse de `GET_STATUS` dit-elle qu'un jeu tourne ?
pub fn jeu_en_cours_retroarch(statut: &str) -> bool {
    statut.starts_with("GET_STATUS PLAYING") || statut.starts_with("GET_STATUS PAUSED")
}

/// Envoie une commande réseau à RetroArch (127.0.0.1, voir `pilotage::lignes_retroarch`).
pub fn commande_retroarch(commande: &str) -> Resultat<()> {
    let s = std::net::UdpSocket::bind("127.0.0.1:0").map_err(|e| Erreur::Disque(format!("Commande impossible ({e}).")))?;
    s.send_to(format!("{commande}\n").as_bytes(), ("127.0.0.1", crate::pilotage::PORT_RETROARCH))
        .map_err(|e| Erreur::Disque(format!("RetroArch ne répond pas ({e}).")))?;
    Ok(())
}

#[cfg(windows)]
mod fenetres {
    use windows::core::BOOL;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardLayout, MapVirtualKeyExW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, MOUSEEVENTF_MOVE, MOUSEINPUT, VIRTUAL_KEY,
    };

    /// Le code de balayage d'une touche VIRTUELLE (une lettre, un chiffre) d'après la disposition du clavier du jeu au
    /// premier plan : en AZERTY, « M » n'est pas à la place du M QWERTY (leçon du 19/10, relecture lancement 30/10).
    pub fn scan_de_vk(vk: u16) -> u16 {
        unsafe {
            let fil = GetWindowThreadProcessId(GetForegroundWindow(), None);
            MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_VSC, Some(GetKeyboardLayout(fil))) as u16
        }
    }
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsHungAppWindow, IsIconic, IsWindowVisible, PostMessageW,
        SetForegroundWindow, ShowWindow, GW_OWNER, SW_RESTORE, WM_CLOSE,
    };

    /// Une entrée neutre (la souris « bouge » de 0) : Windows laisse alors notre processus prendre le premier plan
    /// (SetForegroundWindow l'accepte quand « le processus a reçu le dernier événement d'entrée »). Sans elle, un menu
    /// ouvert depuis la manette resterait derrière le jeu (pas de pause, la manette pilote encore le jeu).
    pub fn entree_neutre() {
        let i = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: 0, dwFlags: MOUSEEVENTF_MOVE, time: 0, dwExtraInfo: 0 } },
        };
        unsafe {
            SendInput(&[i], std::mem::size_of::<INPUT>() as i32);
        }
    }

    /// Ce processus a-t-il abandonné : plus AUCUNE fenêtre visible ? (Une fenêtre qui ne répond plus peut être un
    /// émulateur en pleine écriture d'une sauvegarde : on n'y touche pas — expert, 05/10.)
    pub fn abandonne(pid: u32) -> bool {
        du_processus(&[pid]).is_empty()
    }

    /// Les fenêtres visibles de ce processus, QUESTIONS COMPRISES (fenêtres à propriétaire) : `None` s'il n'en a
    /// aucune, sinon `Some(toutes figées)` — une seule qui répond suffit pour ne rien toucher.
    pub fn fenetres_figees(pid: u32) -> Option<bool> {
        struct Ctx {
            pid: u32,
            vues: usize,
            figees: usize,
        }
        unsafe extern "system" fn une(h: HWND, l: LPARAM) -> BOOL {
            let ctx = &mut *(l.0 as *mut Ctx);
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid == ctx.pid && IsWindowVisible(h).as_bool() {
                ctx.vues += 1;
                if IsHungAppWindow(h).as_bool() {
                    ctx.figees += 1;
                }
            }
            BOOL(1)
        }
        let mut ctx = Ctx { pid, vues: 0, figees: 0 };
        unsafe {
            let _ = EnumWindows(Some(une), LPARAM(&mut ctx as *mut _ as isize));
        }
        (ctx.vues > 0).then_some(ctx.figees == ctx.vues)
    }

    /// La fenêtre au premier plan appartient-elle à Frogtend ?
    pub fn premier_plan_a_frogtend() -> bool {
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        }
        pid == std::process::id()
    }

    /// Les fenêtres principales (visibles, sans propriétaire) de ces processus.
    pub fn du_processus(pids: &[u32]) -> Vec<HWND> {
        struct Ctx<'a> {
            pids: &'a [u32],
            trouvees: Vec<HWND>,
        }
        unsafe extern "system" fn une(h: HWND, l: LPARAM) -> BOOL {
            let ctx = &mut *(l.0 as *mut Ctx);
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let principale = GetWindow(h, GW_OWNER).map(|o| o.0.is_null()).unwrap_or(true);
            if ctx.pids.contains(&pid) && IsWindowVisible(h).as_bool() && principale {
                ctx.trouvees.push(h);
            }
            BOOL(1)
        }
        let mut ctx = Ctx { pids, trouvees: Vec::new() };
        unsafe {
            let _ = EnumWindows(Some(une), LPARAM(&mut ctx as *mut _ as isize));
        }
        ctx.trouvees
    }

    /// Le processus qui porte la fenêtre principale du jeu (celui sur lequel brancher Cheat Engine).
    pub fn pid_de_la_fenetre(pids: &[u32]) -> Option<u32> {
        // Jamais Frogtend ni ce qui l'a lancé : Cheat Engine se branche sur le JEU.
        let h = du_processus(&crate::lancement::sauf_frogtend(pids)).into_iter().next()?;
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut pid));
        }
        (pid != 0).then_some(pid)
    }

    /// Rend le premier plan au jeu. Rend `false` si aucune fenêtre n'a été trouvée.
    pub fn au_premier_plan(pids: &[u32]) -> bool {
        let Some(h) = du_processus(&crate::lancement::sauf_frogtend(pids)).into_iter().next() else { return false };
        unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            SetForegroundWindow(h).as_bool()
        }
    }

    /// Demande poliment aux fenêtres du jeu de se fermer (comme la croix) : l'émulateur enregistre ce qu'il doit.
    pub fn fermer(pids: &[u32]) -> usize {
        // Jamais les fenêtres de Frogtend ni de ce qui l'a lancé : seulement celles de la partie.
        let l = du_processus(&crate::lancement::sauf_frogtend(pids));
        for h in &l {
            unsafe {
                let _ = PostMessageW(Some(*h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        l.len()
    }

    fn cle(scan: u16, etendue: bool, relachee: bool) -> INPUT {
        let mut f: KEYBD_EVENT_FLAGS = KEYEVENTF_SCANCODE;
        if etendue {
            f |= KEYEVENTF_EXTENDEDKEY;
        }
        if relachee {
            f |= KEYEVENTF_KEYUP;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: scan, dwFlags: f, time: 0, dwExtraInfo: 0 } },
        }
    }

    /// Appuie sur une touche (codes de balayage : DirectInput les lit, comme Qt) avec ses modificateurs, en la tenant
    /// un instant (certains émulateurs agissent au relâchement, à la trame suivante).
    pub fn touche(scan: u16, etendue: bool, modificateurs: &[u16]) {
        let mut bas: Vec<INPUT> = modificateurs.iter().map(|m| cle(*m, false, false)).collect();
        bas.push(cle(scan, etendue, false));
        let mut haut = vec![cle(scan, etendue, true)];
        haut.extend(modificateurs.iter().rev().map(|m| cle(*m, false, true)));
        unsafe {
            SendInput(&bas, std::mem::size_of::<INPUT>() as i32);
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
        unsafe {
            SendInput(&haut, std::mem::size_of::<INPUT>() as i32);
        }
    }

    /// La fenêtre « Recommended … settings » d'Eglantine (voir `accepter_reglages_recommandes`), visible, d'un de ces
    /// processus : son identifiant et son titre.
    pub fn reglages_recommandes(pids: &[u32]) -> Option<(isize, String)> {
        use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
        struct Ctx<'a> {
            pids: &'a [u32],
            trouvee: Option<(HWND, String)>,
        }
        unsafe extern "system" fn une(h: HWND, l: LPARAM) -> BOOL {
            let ctx = &mut *(l.0 as *mut Ctx);
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if ctx.pids.contains(&pid) && IsWindowVisible(h).as_bool() {
                let mut t = [0u16; 256];
                let n = GetWindowTextW(h, &mut t).max(0) as usize;
                let titre = String::from_utf16_lossy(&t[..n]);
                if super::est_reglages_recommandes(&titre) {
                    ctx.trouvee = Some((h, titre));
                    return BOOL(0);
                }
            }
            BOOL(1)
        }
        let mut ctx = Ctx { pids, trouvee: None };
        unsafe {
            let _ = EnumWindows(Some(une), LPARAM(&mut ctx as *mut _ as isize));
        }
        ctx.trouvee.map(|(h, t)| (h.0 as isize, t))
    }

    /// Poste une lettre (le raccourci d'un bouton de QMessageBox, QMessageBox::keyPressEvent) à cette fenêtre, sans
    /// prendre le premier plan.
    pub fn poster_lettre(h: isize, lettre: u8) {
        use windows::Win32::UI::WindowsAndMessaging::{WM_KEYDOWN, WM_KEYUP};
        let h = HWND(h as *mut core::ffi::c_void);
        let vk = lettre.to_ascii_uppercase() as usize;
        let scan = unsafe { MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_VSC, None) } as isize;
        unsafe {
            let _ = PostMessageW(Some(h), WM_KEYDOWN, WPARAM(vk), LPARAM(1 | (scan << 16)));
            let _ = PostMessageW(Some(h), WM_KEYUP, WPARAM(vk), LPARAM(1 | (scan << 16) | (1 << 30) | (1 << 31)));
        }
    }

    /// Cette fenêtre est-elle encore là (et visible) ?
    pub fn encore_la(h: isize) -> bool {
        use windows::Win32::UI::WindowsAndMessaging::IsWindow;
        let h = HWND(h as *mut core::ffi::c_void);
        unsafe { IsWindow(Some(h)).as_bool() && IsWindowVisible(h).as_bool() }
    }
}

/// Les codes de balayage (jeu 1) des touches envoyées.
fn code(nom: &str) -> Option<(u16, bool)> {
    // Toutes les touches de fonction (codes de balayage de Windows) : une touche absente d'ici n'est JAMAIS envoyée
    // (Ryubing, 16/11 : F2 et F8 manquaient, son et photo du menu ne faisaient rien, sans le dire). Les lettres et
    // chiffres passent par la disposition du clavier (`scan_de_vk`).
    Some(match nom {
        "F1" => (0x3B, false),
        "F2" => (0x3C, false),
        "F3" => (0x3D, false),
        "F4" => (0x3E, false),
        "F5" => (0x3F, false),
        "F6" => (0x40, false),
        "F7" => (0x41, false),
        "F8" => (0x42, false),
        "F9" => (0x43, false),
        "F10" => (0x44, false),
        "F11" => (0x57, false),
        "F12" => (0x58, false),
        "F13" => (0x64, false),
        "F14" => (0x65, false),
        "F15" => (0x66, false),
        "F16" => (0x67, false),
        "F17" => (0x68, false),
        "F18" => (0x69, false),
        "F19" => (0x6A, false),
        "F20" => (0x6B, false),
        "F21" => (0x6C, false),
        "F22" => (0x6D, false),
        "F23" => (0x6E, false),
        "F24" => (0x76, false),
        "Home" => (0x47, true),
        _ => return None,
    })
}

const MAJ: u16 = 0x2A;
const CTRL: u16 = 0x1D;
const ALT: u16 = 0x38;

/// Le processus du jeu en cours qui a la fenêtre (sinon le premier lancé, s'il vit encore). Pour un jeu PC
/// (`dossier_jeu`), aussi les programmes de SON dossier : un jeu lancé par sa boutique, ou dont le premier programme
/// s'est fermé en relançant le vrai jeu, n'est pas un descendant de ce que Frogtend a lancé.
pub fn processus_du_jeu(racine: u32, dossier_jeu: Option<&std::path::Path>) -> u32 {
    let mut pids = crate::lancement::processus_de_la_partie(racine);
    if let Some(d) = dossier_jeu {
        for p in crate::lancement::processus_du_dossier(d) {
            if !pids.contains(&p) {
                pids.push(p);
            }
        }
    }
    #[cfg(windows)]
    if let Some(p) = fenetres::pid_de_la_fenetre(&pids) {
        return p;
    }
    if pids.contains(&racine) {
        racine
    } else {
        pids.first().copied().unwrap_or(racine)
    }
}

/// Prépare la prise du premier plan par Frogtend (menu ouvert depuis la manette) : une entrée neutre.
pub fn autoriser_premier_plan() {
    #[cfg(windows)]
    fenetres::entree_neutre();
}

/// Ce processus de l'émulateur a-t-il abandonné (plus aucune fenêtre visible) ? (`false` hors Windows.)
pub fn abandonne(pid: u32) -> bool {
    #[cfg(windows)]
    {
        fenetres::abandonne(pid)
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        false
    }
}

/// Les fenêtres de ce processus : aucune (`None`), ou toutes figées (`Some(true)`) ; hors Windows : `Some(false)`.
pub fn fenetres_figees(pid: u32) -> Option<bool> {
    #[cfg(windows)]
    {
        fenetres::fenetres_figees(pid)
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Some(false)
    }
}

/// Appuie sur une touche (code de balayage) avec ses modificateurs, au premier plan actuel.
pub fn envoyer_touche(scan: u16, etendue: bool, modificateurs: &[u16]) {
    #[cfg(windows)]
    fenetres::touche(scan, etendue, modificateurs);
    #[cfg(not(windows))]
    let _ = (scan, etendue, modificateurs);
}

/// La fenêtre d'Eglantine qui propose ses réglages recommandés pour un jeu (Ocarina of Time, Mario Kart World :
/// `main_window.cpp`, posée à CHAQUE démarrage, aucun réglage pour la taire ; relu le 08/11 dans daily-20261107).
pub fn est_reglages_recommandes(titre: &str) -> bool {
    titre.starts_with("Recommended ") && titre.ends_with(" settings")
}

/// Ce qu'a donné la réponse à la fenêtre des réglages recommandés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reponse {
    /// Pas (encore) de fenêtre.
    Aucune,
    /// Fermée par cette touche (« Y » : Yes ; « O » : Oui, si Qt est traduit).
    Fermee { titre: String, touche: char },
    /// Toujours là après Y puis O : la personne répond elle-même.
    ToujoursLa { titre: String },
}

/// Répond « Oui » à cette fenêtre (✅ Seb 08/11 : « désactiver cela tout en gardant les options optimales » ; sinon
/// elle bloque le jeu à la manette) : Y (« &Yes »), puis O (« &Oui ») si elle est toujours là — une lettre sans bouton
/// ne fait rien, et la boîte n'a que Oui et Non. Les réglages valent pour cette partie seulement. Vérifie qu'elle est
/// bien fermée (un envoi n'est pas une preuve).
pub fn accepter_reglages_recommandes(pids: &[u32]) -> Reponse {
    #[cfg(windows)]
    {
        let Some((h, titre)) = fenetres::reglages_recommandes(pids) else { return Reponse::Aucune };
        for lettre in [b'Y', b'O'] {
            fenetres::poster_lettre(h, lettre);
            for _ in 0..15 {
                std::thread::sleep(Duration::from_millis(100));
                if !fenetres::encore_la(h) {
                    return Reponse::Fermee { titre, touche: lettre as char };
                }
            }
        }
        Reponse::ToujoursLa { titre }
    }
    #[cfg(not(windows))]
    {
        let _ = pids;
        Reponse::Aucune
    }
}

/// Les fenêtres principales visibles de ces processus (pour le plein écran au lancement).
#[cfg(windows)]
pub fn fenetres_du_processus(pids: &[u32]) -> Vec<windows::Win32::Foundation::HWND> {
    fenetres::du_processus(pids)
}

/// La fenêtre au premier plan est-elle à Frogtend ? (`true` hors Windows.)
pub fn frogtend_au_premier_plan() -> bool {
    #[cfg(windows)]
    {
        fenetres::premier_plan_a_frogtend()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Rend le premier plan au jeu (reprise : l'émulateur sort seul de la pause).
pub fn reprendre(pids: &[u32]) -> bool {
    #[cfg(windows)]
    {
        fenetres::au_premier_plan(pids)
    }
    #[cfg(not(windows))]
    {
        let _ = pids;
        false
    }
}

/// Transmet une action à l'émulateur : le jeu reprend le premier plan, puis reçoit l'ordre.
pub fn agir(emulateur: &str, pids: &[u32], a: Action) -> Resultat<()> {
    if emulateur == "retroarch" {
        reprendre(pids);
        std::thread::sleep(Duration::from_millis(150));
        return commande_retroarch(crate::pilotage::commande_retroarch(a));
    }
    // Le menu est déjà caché : un refus rend quand même la main au jeu (Ryubing, 16/11 : la fenêtre de Frogtend
    // restait devant, et lui en pause).
    let refus = |e: Erreur| -> Resultat<()> {
        reprendre(pids);
        Err(e)
    };
    let Some(t) = crate::pilotage::touche(emulateur, a) else {
        return refus(Erreur::Refus("Cet émulateur ne sait pas le faire depuis le menu.".into()));
    };
    let lettre = t.touche.len() == 1 && t.touche.chars().all(|c| c.is_ascii_alphanumeric());
    let (scan, etendue) = if lettre {
        (0, false)
    } else {
        match code(t.touche) {
            Some(c) => c,
            None => return refus(Erreur::Refus(format!("Touche inconnue : {}.", t.touche))),
        }
    };
    if !reprendre(pids) {
        return Err(Erreur::Introuvable("La fenêtre du jeu est introuvable.".into()));
    }
    // Le temps que l'émulateur reprenne le premier plan et sorte de sa pause.
    std::thread::sleep(Duration::from_millis(250));
    // Une lettre ou un chiffre : la touche de la disposition du jeu (au premier plan maintenant).
    #[cfg(windows)]
    let scan = if lettre { fenetres::scan_de_vk(t.touche.as_bytes()[0].to_ascii_uppercase() as u16) } else { scan };
    if lettre && scan == 0 {
        return Err(Erreur::Refus(format!("La touche {} n'existe pas sur ce clavier.", t.touche)));
    }
    let mut m = Vec::new();
    if t.ctrl {
        m.push(CTRL);
    }
    if t.alt {
        m.push(ALT);
    }
    if t.maj {
        m.push(MAJ);
    }
    // Juste avant : le jeu a-t-il TOUJOURS le premier plan ? Sinon la touche (Ctrl+V…) partirait dans une autre
    // fenêtre : rien n'est envoyé.
    #[cfg(windows)]
    if !pids.contains(&crate::clavier::pid_au_premier_plan()) {
        return Err(Erreur::Introuvable("Le jeu n'a plus la main : rien n'a été envoyé.".into()));
    }
    #[cfg(windows)]
    fenetres::touche(scan, etendue, &m);
    #[cfg(not(windows))]
    let _ = (scan, etendue, m);
    Ok(())
}

/// Quitte proprement : la commande de RetroArch, sinon la fermeture de la fenêtre (comme la croix). Rend le nombre
/// de fenêtres fermées (0 : rien trouvé).
pub fn quitter(emulateur: Option<&str>, pids: &[u32]) -> Resultat<usize> {
    if emulateur == Some("retroarch") && commande_retroarch("QUIT").is_ok() {
        return Ok(1);
    }
    #[cfg(windows)]
    {
        Ok(fenetres::fermer(pids))
    }
    #[cfg(not(windows))]
    {
        let _ = pids;
        Ok(0)
    }
}

#[cfg(test)]
mod tests_reglages_recommandes {
    #[test]
    fn le_statut_de_retroarch_dit_quand_le_jeu_tourne() {
        assert!(super::jeu_en_cours_retroarch("GET_STATUS PLAYING super_nes,Super Mario World,crc32=b19ed489"));
        assert!(super::jeu_en_cours_retroarch("GET_STATUS PAUSED super_nes,Super Mario World,crc32=b19ed489"));
        assert!(!super::jeu_en_cours_retroarch("GET_STATUS CONTENTLESS"));
    }

    #[test]
    fn seule_la_fenetre_des_reglages_recommandes_est_reconnue() {
        assert!(super::est_reglages_recommandes("Recommended Ocarina of Time settings"));
        assert!(super::est_reglages_recommandes("Recommended Mario Kart World settings"));
        assert!(!super::est_reglages_recommandes("Eglantine Nightly | 216d3e2943-daily-20261107"));
        assert!(!super::est_reglages_recommandes("Eglantine Configuration"));
    }
}

#[cfg(test)]
mod tests {
    /// Une prise refusée (une sauvegarde rapide déjà en cours) ne doit JAMAIS rendre la main de celle en cours.
    #[test]
    fn une_prise_refusee_ne_libere_pas_l_action_en_cours() {
        let m = super::MenuJeu::default();
        let premiere = m.prendre_etat().expect("libre");
        assert!(m.prendre_etat().is_none(), "déjà en cours : refusé");
        assert!(m.prendre_etat().is_none(), "toujours en cours après un refus");
        drop(premiere);
        assert!(m.prendre_etat().is_some(), "rendu à la fin");
    }
    #[test]
    fn chaque_touche_envoyee_par_le_menu_est_connue() {
        use crate::pilotage::Action::*;
        let emulateurs = ["retroarch", "duckstation", "pcsx2", "dolphin", "dosbox-staging", "rpcs3", "eden", "eglantine", "lichii", "bigpemu", "mame", "ryubing", "ppsspp", "azahar"];
        for e in emulateurs {
            for a in [Reset, DisqueSuivant, SauverEtat, ChargerEtat, ImagesParSeconde, AvanceRapide, Capture, Muet] {
                if let Some(t) = crate::pilotage::touche(e, a) {
                    let lettre = t.touche.len() == 1 && t.touche.chars().all(|c| c.is_ascii_alphanumeric());
                    assert!(lettre || super::code(t.touche).is_some(), "{e} {a:?} : touche {} inconnue du menu", t.touche);
                }
            }
        }
        // Les touches de fonction ont toutes un code distinct.
        let mut vus = std::collections::HashSet::new();
        for n in 1..=24 {
            assert!(vus.insert(super::code(&format!("F{n}")).unwrap()), "F{n}");
        }
    }

    use super::*;

    fn partie(emulateur: Option<&str>) -> PartieEnCours {
        PartieEnCours {
            au_lancement: None,
            jeu: 1,
            titre: "Jeu".into(),
            plateforme: "X".into(),
            pid: 1,
            emulateur: emulateur.map(String::from),
            dossier_emulateur: None,
            figer: false,
            dossier_jeu: None,
            clavier: None,
            repeter_touches: true,
            figer_emulateur: false,
            plusieurs_disques: true,
            emplacement: 0,
            emplacement_ra: 0,
            etats: None,
            nom_rom: None,
            raccourcis_clavier: true,
            etats_interdits: false,
            triches: vec![],
            triches_permises: true,
            triche_ra: 0,
            parties: None,
            abri_triches: false,
            coeur: None,
            dossier_rom: None,
            effets: vec![],
            effet: None,
            effet_de_la_personne: false,
            effet_pose: false,
            shader_enable_avant: None,
            refus_etat: false,
            fps: None,
            fps_au_lancement: false,
            fps_en_direct: false,
            eden_d_origine: vec![],
            reset_bigpemu: false,
            fps_avant: None,
            fps_pose: false,
            empreinte: None,
            dossier_profil: None,
            cles_triches: vec![],
            etats_bigpemu: None,
            message: None,
        }
    }

    #[test]
    fn ryubing_ses_touches_en_place_seulement_et_ses_effets_au_prochain_lancement() {
        use crate::pilotage::Action::*;
        let ryu = PartieEnCours { effets: crate::ryubing::effets_presents(), eden_d_origine: vec![Capture, AvanceRapide], ..partie(Some("ryubing")) };
        let e = etat(&ryu);
        assert_eq!(e.actions, vec!["rapide", "capture"], "le son coupé n'est pas proposé : sa touche n'est plus F2");
        assert_eq!(etat(&PartieEnCours { eden_d_origine: vec![AvanceRapide, Capture, Muet], ..ryu.clone() }).actions, vec!["rapide", "capture", "muet"]);
        assert!(etat(&PartieEnCours { eden_d_origine: vec![], ..ryu.clone() }).actions.is_empty());
        // Ni sauvegardes rapides, ni Recommencer, ni images par seconde ; relancer, oui.
        assert!(!e.actions.iter().any(|a| matches!(*a, "sauver" | "charger" | "reset" | "fps")));
        assert!(e.relancer_possible && e.fps.is_none() && e.triches.is_none());
        assert_eq!(e.effets.as_ref().map(|x| x.en_direct), Some(false));
        // Sans effets posés (Ryubing ouvert au lancement…) : pas d'écran des effets.
        assert!(etat(&PartieEnCours { effets: vec![], ..ryu.clone() }).effets.is_none());
        // Un autre effet choisi en jeu : « Relancer pour appliquer » le voit.
        let m = MenuJeu::default();
        m.commencer(PartieEnCours { raccourcis_clavier: true, ..ryu });
        assert!(etat(&m.partie().unwrap()).a_relancer.is_empty());
        m.noter_effet(Some("ryubing:contours".into()));
        assert_eq!(etat(&m.partie().unwrap()).a_relancer, vec!["effet d'image"]);
    }

    #[test]
    fn bigpemu_ses_effets_et_triches_valent_au_prochain_lancement() {
        let t = Triche { titre: "Infinite lives".into(), active: true };
        let bp = PartieEnCours { effets: vec!["bigpemu:crt-hyllian".into()], triches: vec![t.clone()], empreinte: Some("5c0c7827948f0f27".into()), ..partie(Some("bigpemu")) };
        let e = etat(&bp);
        assert_eq!(e.emplacement, None, "sans ses sauvegardes connues : pas d'emplacements");
        let avec = PartieEnCours {
            etats_bigpemu: Some(crate::bigpemu::EtatsBp { dossier: "x".into(), empreinte: "5C0C7827948F0F27".into(), passage: "x/state000.bigpstate".into() }),
            emplacement: 3,
            ..bp.clone()
        };
        assert_eq!(etat(&avec).emplacement, Some(3), "les emplacements comme pour la SNES (✅ Seb 11/11)");
        assert_eq!(e.effets.map(|x| x.en_direct), Some(false));
        assert_eq!(e.triches, Some(vec![t.clone()]));
        assert!(!e.triches_en_direct);
        assert_eq!(e.actions, vec!["sauver", "charger", "capture"]);
        // Un jeu CD (empreinte inconnue) : pas de triches ; touches pas posées : ni sauver, ni charger, ni capturer.
        assert_eq!(etat(&PartieEnCours { empreinte: None, ..bp.clone() }).triches, None);
        assert!(!etat(&bp).actions.contains(&"reset"), "sans F16 sur « Reload Image » : pas de Recommencer");
        // Relancer : rien tant que rien ne diffère du lancement ; une triche cochée en jeu ou un autre effet : dit.
        let m = MenuJeu::default();
        m.commencer(PartieEnCours { raccourcis_clavier: true, ..bp.clone() });
        let lance = m.partie().unwrap();
        assert!(etat(&lance).a_relancer.is_empty() && etat(&lance).relancer_possible);
        m.basculer_triche(0);
        m.noter_effet(Some("bigpemu:crt-hyllian".into()));
        let change = m.partie().unwrap();
        assert_eq!(etat(&change).a_relancer, vec!["effet d'image", "1 triche"]);
        m.basculer_triche(0);
        assert_eq!(etat(&m.partie().unwrap()).a_relancer, vec!["effet d'image"], "décochée : plus à relancer");
        assert!(!etat(&change).sauver_avant, "BigPEmu sans emplacements connus : pas de « sauver d'abord »");
        // La demande de relance ne vaut que pour cette partie, une fois.
        let n = m.numero.load(std::sync::atomic::Ordering::SeqCst);
        *m.relance.lock().unwrap() = Some((n, std::time::Instant::now() + std::time::Duration::from_secs(60)));
        assert!(!m.prendre_relance(n + 1));
        assert!(m.prendre_relance(n));
        assert!(!m.prendre_relance(n), "prise une seule fois");
        *m.relance.lock().unwrap() = Some((n, std::time::Instant::now()));
        assert!(!m.prendre_relance(n), "trop tard : pas de relancement surprise");
        assert!(!etat(&partie(None)).relancer_possible, "un jeu PC ne se relance pas depuis le menu");
        *m.relance.lock().unwrap() = Some((n, std::time::Instant::now() + std::time::Duration::from_secs(60)));
        assert!(m.annuler_relance());
        assert!(!m.prendre_relance(n), "arrêté de force : pas de relance");
        // Le rechargement : seulement pour le même jeu et le même émulateur, une fois, avant la limite.
        let c = ChargerApres { jeu: 1, emulateur: "retroarch".into(), emplacement: 3, contenu: "Mario".into(), limite: std::time::Instant::now() + std::time::Duration::from_secs(60) };
        *m.charger_apres.lock().unwrap() = Some(c.clone());
        assert_eq!(m.prendre_charger(2, Some("retroarch")), None, "un autre jeu : oublié");
        assert_eq!(m.prendre_charger(1, Some("retroarch")), None, "déjà oublié");
        *m.charger_apres.lock().unwrap() = Some(c.clone());
        assert_eq!(m.prendre_charger(1, Some("retroarch")), Some(c.clone()));
        *m.charger_apres.lock().unwrap() = Some(c);
        m.annuler_relance();
        assert_eq!(m.prendre_charger(1, Some("retroarch")), None, "arrêté de force : rien à recharger");
        // « Sauver d'abord » : seulement là où la sauvegarde est vérifiée.
        let ra = PartieEnCours { etats: Some("E:/RA/states".into()), nom_rom: Some("Mario".into()), ..partie(Some("retroarch")) };
        assert!(etat(&ra).sauver_avant);
        assert!(!etat(&PartieEnCours { nom_rom: None, ..ra.clone() }).sauver_avant, "sauvegardes inconnues");
        assert!(!etat(&PartieEnCours { etats_interdits: true, ..ra }).sauver_avant, "hardcore : pas de sauvegarde");
        assert!(!etat(&PartieEnCours { raccourcis_clavier: true, ..partie(Some("duckstation")) }).sauver_avant, "touche sans vérification");
        // Le compteur de la PS3 (au prochain lancement) changé en jeu.
        let m2 = MenuJeu::default();
        m2.commencer(PartieEnCours { fps: Some(false), fps_au_lancement: true, ..partie(Some("rpcs3")) });
        m2.noter_fps(Some(true), false);
        assert_eq!(etat(&m2.partie().unwrap()).a_relancer, vec!["compteur de fluidité"]);
        assert!(etat(&PartieEnCours { reset_bigpemu: true, ..bp.clone() }).actions.contains(&"reset"));
        assert!(etat(&PartieEnCours { raccourcis_clavier: false, ..bp }).actions.is_empty());
        assert!(etat(&PartieEnCours { triches: vec![t], ..partie(Some("retroarch")) }).triches_en_direct);
    }

    #[test]
    fn les_images_par_seconde_dans_le_menu() {
        let ra = PartieEnCours { fps: Some(false), ..partie(Some("retroarch")) };
        assert_eq!(etat(&ra).fps, Some(FpsMenu { affiche: Some(false), en_direct: true }));
        assert!(etat(&ra).actions.contains(&"fps"));
        // Lichii : Ctrl+V d'origine → en direct ; raccourci changé → seulement « à la prochaine partie ».
        let lichii = PartieEnCours { fps: Some(true), fps_au_lancement: true, fps_en_direct: true, ..partie(Some("lichii")) };
        assert_eq!(etat(&lichii).fps, Some(FpsMenu { affiche: Some(true), en_direct: true }));
        let change = PartieEnCours { fps_en_direct: false, ..lichii };
        assert_eq!(etat(&change).fps, Some(FpsMenu { affiche: Some(true), en_direct: false }));
        assert!(!etat(&change).actions.contains(&"fps"), "aucune touche envoyée sans le raccourci d'origine");
        // Ses autres raccourcis : seulement ceux encore d'origine (capture, son, turbo, recommencer).
        assert_eq!(etat(&change).actions, Vec::<&str>::new(), "aucun raccourci d'origine connu : rien");
        use crate::pilotage::Action::*;
        let eden = PartieEnCours { eden_d_origine: vec![Capture, Muet, Reset], ..partie(Some("eglantine")) };
        assert_eq!(etat(&eden).actions, vec!["capture", "muet"], "jamais Recommencer : il plante Eglantine (15/11)");
        // RPCS3 : au prochain lancement seulement ; jamais une touche.
        let rpcs3 = PartieEnCours { fps: Some(false), fps_au_lancement: true, ..partie(Some("rpcs3")) };
        assert_eq!(etat(&rpcs3).fps, Some(FpsMenu { affiche: Some(false), en_direct: false }));
        assert!(!etat(&rpcs3).actions.contains(&"fps"));
        // DuckStation, PCSX2, Dolphin, PPSSPP, Cemu, Vita3K (18/11) : au prochain lancement, jamais une touche (même avec
        // les raccourcis de Frogtend en place : leur « ToggleOSD » n'a pas de touche d'origine).
        for e in ["duckstation", "pcsx2", "dolphin", "ppsspp", "cemu", "vita3k"] {
            let p = PartieEnCours { fps: Some(true), fps_au_lancement: true, raccourcis_clavier: true, ..partie(Some(e)) };
            assert_eq!(etat(&p).fps, Some(FpsMenu { affiche: Some(true), en_direct: false }), "{e}");
            assert!(!etat(&p).actions.contains(&"fps"), "{e}");
        }
        // Un jeu PC, un émulateur pas réglable ou pas portable (le lancement n'a rien posé) : pas d'entrée.
        assert_eq!(etat(&partie(None)).fps, None);
        assert_eq!(etat(&partie(Some("cemu"))).fps, None);
        assert_eq!(etat(&partie(Some("ryubing"))).fps, None);
        // La bascule : l'état connu s'inverse ; un choix pour la prochaine partie est pris tel quel.
        let m = MenuJeu::default();
        m.commencer(ra);
        assert_eq!(m.noter_fps(None, true), Some(true));
        assert!(m.partie().unwrap().fps_pose, "RetroArch : rendu après la partie");
        assert_eq!(m.noter_fps(Some(false), false), Some(false));
    }

    #[test]
    fn un_cht_de_retroarch_se_lit_meme_abime() {
        let t = lire_cht("cheats = 3\ncheat0_desc = \"Vies infinies\"\ncheat0_enable = \"true\"\ncheat1_desc = \"\"\ncheat2_desc = \"Or\"\ncheat2_enable = \"false\"\n");
        assert_eq!(t.len(), 3);
        assert_eq!(t[0], Triche { titre: "Vies infinies".into(), active: true });
        assert_eq!(t[1], Triche { titre: "Triche 2".into(), active: false }, "sans nom ni état");
        assert!(!t[2].active);
        assert!(lire_cht("cheat0_desc = \"X\"\n").is_empty(), "`cheats` absent : rien");
        assert!(lire_cht("cheats = abc\n").is_empty());
        assert_eq!(lire_cht("cheats = 999999\n").len(), TRICHES_MAX, "plafonné");
        assert!(lire_cht("\u{FFFD}\u{0}=\n==\n").is_empty(), "illisible : rien, sans panique");
        let d = tempfile::tempdir().unwrap();
        let f = fichier_cht(d.path(), "Snes9x", "Mario (Europe)");
        assert!(f.ends_with("Snes9x/Mario (Europe).cht"));
        assert!(lire_fichier_cht(&f).is_empty(), "absent");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, b"cheats = 1\ncheat0_desc = \"\xE9t\xE9\"\n").unwrap();
        assert_eq!(lire_fichier_cht(&f).len(), 1, "texte non UTF-8 : lu quand même");
    }

    #[test]
    fn avant_le_lancement_les_triches_cochees_mettent_la_partie_a_l_abri() {
        let d = tempfile::tempdir().unwrap();
        let (ra, profil) = (d.path().join("RA"), d.path().join("RA/Profils/Seb"));
        for x in ["saves", "states", "cheats/Snes9x"] {
            std::fs::create_dir_all(profil.join(x)).unwrap();
        }
        std::fs::write(ra.join("retroarch.cfg"), "cheevos_hardcore_mode_enable = \"true\"\n").unwrap();
        std::fs::write(profil.join("frogtend.cfg"), "cheevos_enable = \"false\"\n").unwrap();
        std::fs::write(profil.join("saves/Mario (Europe).srm"), b"partie").unwrap();
        let jeux = d.path().join("Jeux");
        std::fs::create_dir_all(&jeux).unwrap();
        let (europe, japon) = (jeux.join("Mario (Europe).sfc"), jeux.join("Mario (Japan).sfc"));
        // Sans triche : rien de copié, chemins du profil.
        let p = preparer_ra(&ra, &profil, Some("Snes9x"), Some(&europe), None, 100).unwrap();
        assert_eq!(p.nom_rom.as_deref(), Some("Mario (Europe)"));
        assert_eq!(p.parties, Some(profil.join("saves")));
        assert!(!p.etats_interdits && p.triches.is_empty() && !p.abri_fait);
        // Une triche cochée : la partie copiée AVANT, une seule fois tant qu'elle ne change pas.
        std::fs::write(profil.join("cheats/Snes9x/Mario (Europe).cht"), "cheats = 1\ncheat0_desc = \"Vies\"\ncheat0_enable = \"true\"\n").unwrap();
        let p = preparer_ra(&ra, &profil, Some("Snes9x"), Some(&europe), None, 100).unwrap();
        assert!(p.abri_fait && p.triches[0].active);
        assert_eq!(std::fs::read(profil.join("saves/Mario (Europe).srm.avant-triche-100")).unwrap(), b"partie");
        preparer_ra(&ra, &profil, Some("Snes9x"), Some(&europe), None, 200).unwrap();
        assert!(!profil.join("saves/Mario (Europe).srm.avant-triche-200").exists(), "copie identique : pas de doublon");
        std::fs::write(profil.join("saves/Mario (Europe).srm"), b"partie 2").unwrap();
        preparer_ra(&ra, &profil, Some("Snes9x"), Some(&europe), None, 100).unwrap();
        assert_eq!(std::fs::read(profil.join("saves/Mario (Europe).srm.avant-triche-100-1")).unwrap(), b"partie 2", "jamais par-dessus");
        // Une autre version : le `.cht` de la version d'habitude repris sous son nom.
        let p = preparer_ra(&ra, &profil, Some("Snes9x"), Some(&japon), Some(&europe), 300).unwrap();
        assert!(p.cht_repris.is_some() && profil.join("cheats/Snes9x/Mario (Japan).cht").is_file());
        assert_eq!(p.triches.len(), 1);
        assert!(!p.triches[0].active && !p.abri_fait, "reprise d'une autre version : rien d'actif");
        // Hardcore actif pour ce profil : interdites, rien de copié.
        std::fs::write(profil.join("frogtend.cfg"), "cheevos_enable = \"true\"\n").unwrap();
        let p = preparer_ra(&ra, &profil, Some("Snes9x"), Some(&europe), None, 400).unwrap();
        assert!(p.etats_interdits && !p.abri_fait);
        // Parties rangées à côté du jeu.
        std::fs::write(profil.join("frogtend.cfg"), "savefiles_in_content_dir = \"true\"\n").unwrap();
        assert_eq!(preparer_ra(&ra, &profil, None, Some(&europe), None, 500).unwrap().parties, Some(jeux.clone()));
    }

    #[test]
    fn l_index_de_triche_avance_pas_a_pas_sans_boucler() {
        assert!(pas_vers_triche(2, 2).is_empty());
        assert_eq!(pas_vers_triche(0, 3), ["CHEAT_INDEX_PLUS"; 3]);
        assert_eq!(pas_vers_triche(4, 1), ["CHEAT_INDEX_MINUS"; 3]);
    }

    #[test]
    fn les_parties_d_un_jeu_sont_trouvees_meme_rangees_par_coeur() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("Snes9x")).unwrap();
        for f in ["Mario.srm", "Snes9x/Mario.rtc", "Mario 2.srm", "Mario.srm.frogtend-abri", "Mariokart.srm", "Mario.sfc", "Mario.chd", "Mario.m3u"] {
            std::fs::write(d.path().join(f), b"x").unwrap();
        }
        let mut l: Vec<String> = parties_du_jeu(d.path(), "Mario").iter().map(|p| p.file_name().unwrap().to_string_lossy().into()).collect();
        l.sort();
        assert_eq!(l, ["Mario.rtc", "Mario.srm"], "jamais le jeu lui-même (parties rangées à côté du jeu)");
    }

    #[test]
    fn un_cht_repris_a_toutes_ses_triches_coupees_et_les_copies_se_comparent_par_blocs() {
        let t = triches_coupees("cheats = 2\ncheat0_enable = \"true\"\ncheat0_desc = \"enable\"\ncheat1_enable = true\n");
        assert!(!t.contains("\"true\"") && !t.contains("= true"), "{t}");
        assert!(t.contains("cheat0_desc = \"enable\"") && t.contains("cheats = 2"));
        assert_eq!(lire_cht(&t).iter().filter(|x| x.active).count(), 0);
        let d = tempfile::tempdir().unwrap();
        let (a, b, c) = (d.path().join("a"), d.path().join("b"), d.path().join("c"));
        let gros: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&a, &gros).unwrap();
        std::fs::write(&b, &gros).unwrap();
        let mut autre = gros.clone();
        autre[150_000] ^= 1;
        std::fs::write(&c, &autre).unwrap();
        assert!(memes_octets(&a, &b));
        assert!(!memes_octets(&a, &c), "différence loin dans le fichier");
        assert!(!memes_octets(&a, &d.path().join("absent")));
    }

    #[test]
    fn les_triches_seulement_pour_retroarch_hors_hardcore() {
        let avec = Triche { titre: "Vies".into(), active: false };
        let ra = PartieEnCours { triches: vec![avec.clone()], ..partie(Some("retroarch")) };
        assert_eq!(etat(&ra).triches, Some(vec![avec.clone()]));
        assert_eq!(etat(&PartieEnCours { triches: vec![], ..partie(Some("retroarch")) }).triches, Some(vec![]), "aucun fichier : dit");
        assert_eq!(etat(&PartieEnCours { etats_interdits: true, ..ra.clone() }).triches, None, "hardcore");
        assert_eq!(etat(&PartieEnCours { triches_permises: false, ..ra.clone() }).triches, None, "hardcore réglé");
        assert_eq!(etat(&PartieEnCours { triches: vec![avec], ..partie(Some("duckstation")) }).triches, None);
        assert!(triches_permises_retroarch("", ""));
        // Chez Seb : la clé hardcore toujours là (recopiée par RetroArch), succès coupés → permises.
        assert!(triches_permises_retroarch("cheevos_hardcore_mode_enable = \"true\"\ncheevos_enable = \"false\"\n", ""));
        assert!(!triches_permises_retroarch("cheevos_hardcore_mode_enable = \"true\"\n", "cheevos_enable = \"true\"\n"), "succès du profil + hardcore");
        assert!(triches_permises_retroarch("cheevos_hardcore_mode_enable = \"true\"\n", "cheevos_enable = \"true\"\ncheevos_hardcore_mode_enable = \"false\"\n"));
    }

    #[test]
    fn l_ecran_des_effets_seulement_pour_retroarch_avec_des_effets() {
        let ra = PartieEnCours { effets: vec!["crt".into()], ..partie(Some("retroarch")) };
        assert_eq!(etat(&ra).effets, Some(EffetsMenu { presents: vec!["crt".into()], actuel: None, de_la_personne: false, en_direct: true }));
        assert_eq!(etat(&PartieEnCours { effets: vec![], ..partie(Some("retroarch")) }).effets, None);
        assert_eq!(etat(&PartieEnCours { effets: vec!["crt".into()], ..partie(Some("duckstation")) }).effets, None);
        let m = MenuJeu::default();
        m.commencer(PartieEnCours { effet_de_la_personne: true, ..ra });
        m.noter_effet(Some("crt".into()));
        let p = m.partie().unwrap();
        assert_eq!(p.effet.as_deref(), Some("crt"));
        assert!(p.effet_pose && p.effet_de_la_personne, "son effet à elle revient à la prochaine partie");
    }

    #[test]
    fn une_triche_basculee_et_l_index_sont_retenus() {
        let m = MenuJeu::default();
        m.commencer(PartieEnCours { triches: vec![Triche { titre: "A".into(), active: false }], ..partie(Some("retroarch")) });
        m.basculer_triche(0);
        m.basculer_triche(7); // hors liste : rien
        m.noter_triche_ra(3);
        m.noter_abri_triches();
        let p = m.partie().unwrap();
        assert!(p.triches[0].active);
        assert_eq!(p.triche_ra, 3);
        assert!(p.abri_triches);
    }

    #[test]
    fn les_emplacements_de_retroarch_sont_trouves_meme_rangés_par_coeur() {
        assert_eq!(nom_etat_retroarch("Mario", 0), "Mario.state");
        assert_eq!(nom_etat_retroarch("Mario", 3), "Mario.state3");
        let d = tempfile::tempdir().unwrap();
        // Rangé par cœur (`sort_savestates_enable`, relevé chez Seb) et à la racine.
        std::fs::create_dir_all(d.path().join("Snes9x")).unwrap();
        std::fs::write(d.path().join("Snes9x").join("Super Mario World (Europe) (Rev 1).state"), b"0").unwrap();
        std::fs::write(d.path().join("Super Mario World (Europe) (Rev 1).state2"), b"2").unwrap();
        let l = emplacements_retroarch(d.path(), "Super Mario World (Europe) (Rev 1)");
        assert_eq!(l.len(), 10);
        assert!(l[0].1.is_some() && l[1].1.is_none() && l[2].1.is_some(), "{l:?}");
        assert!(fichier_etat_retroarch(d.path(), "Autre jeu", 0).is_none());
    }

    #[test]
    fn toutes_les_sauvegardes_du_jeu_sont_vues_jamais_les_copies_de_frogtend() {
        let d = tempfile::tempdir().unwrap();
        let r = "Super Mario World (Europe) (Rev 1)";
        std::fs::create_dir_all(d.path().join("Snes9x").join("Mario")).unwrap();
        for f in [format!("Snes9x/{r}.state"), format!("Snes9x/{r}.state3"), format!("Snes9x/{r}.state.auto"), format!("Snes9x/Mario/{r}.state9")] {
            std::fs::write(d.path().join(f), b"x").unwrap();
        }
        // Les copies de Frogtend, une vignette et un autre jeu : jamais comptés.
        for f in [format!("{r}.state.frogtend-precedent"), format!("{r}.state3.frogtend-abri"), format!("{r}.state.png"), "Autre.state".into()] {
            std::fs::write(d.path().join("Snes9x").join(f), b"y").unwrap();
        }
        let l = etats_du_jeu(d.path(), r);
        assert_eq!(l.len(), 4, "{l:?}");
        let mut empl: Vec<Option<u8>> = l.iter().map(|(f, _)| emplacement_du_fichier(f, r)).collect();
        empl.sort();
        assert_eq!(empl, [None, Some(0), Some(3), Some(9)], "l'automatique n'a pas d'emplacement");
    }

    #[test]
    fn le_mode_hardcore_des_succes_interdit_les_sauvegardes_rapides() {
        assert!(retroarch_hardcore("cheevos_enable = \"true\"\ncheevos_hardcore_mode_enable = \"true\"\n", ""));
        assert!(!retroarch_hardcore("cheevos_enable = \"true\"\ncheevos_hardcore_mode_enable = \"true\"\n", "cheevos_enable = \"false\"\n"), "le profil de Frogtend l'emporte (chez Seb : succès coupés)");
        assert!(!retroarch_hardcore("cheevos_hardcore_mode_enable = \"true\"\n", ""), "sans succès actifs");
        let p = PartieEnCours { etats_interdits: true, ..partie(Some("retroarch")) };
        let a = etat(&p).actions;
        assert!(!a.contains(&"sauver") && !a.contains(&"charger") && a.contains(&"reset"));
    }

    #[test]
    fn l_emplacement_choisi_reste_entre_0_et_9() {
        let m = MenuJeu::default();
        assert_eq!(m.changer_emplacement(1), None, "aucune partie");
        m.commencer(partie(Some("retroarch")));
        assert_eq!(m.changer_emplacement(-1), Some(EMPLACEMENT_MAX), "en boucle : de 0 à 9");
        assert_eq!(m.changer_emplacement(1), Some(0), "et de 9 à 0");
        for _ in 0..12 {
            m.changer_emplacement(1);
        }
        assert_eq!(m.partie().unwrap().emplacement, 2);
        m.changer_emplacement(-1);
        m.changer_emplacement(-1);
        m.changer_emplacement(-1);
        assert_eq!(m.partie().unwrap().emplacement, EMPLACEMENT_MAX);
        assert_eq!(etat(&m.partie().unwrap()).emplacement, Some(EMPLACEMENT_MAX));
        assert_eq!(etat(&partie(Some("pcsx2"))).emplacement, None, "celui de l'émulateur : pas choisi ici");
        // Dolphin aux raccourcis réglés sur une manette : rien à proposer (les touches n'y arriveraient pas).
        let dolphin = PartieEnCours { raccourcis_clavier: false, ..partie(Some("dolphin")) };
        assert!(etat(&dolphin).actions.is_empty());
    }

    #[test]
    fn disque_suivant_seulement_pour_une_liste_de_disques() {
        let cartouche = PartieEnCours { plusieurs_disques: false, ..partie(Some("retroarch")) };
        assert!(!etat(&cartouche).actions.contains(&"disque"), "une cartouche SNES : pas de disque suivant");
        assert!(etat(&partie(Some("retroarch"))).actions.contains(&"disque"));
        assert!(etat(&PartieEnCours { plusieurs_disques: false, ..partie(Some("dosbox-staging")) }).actions.contains(&"disque"));
        assert!(liste_de_disques(std::path::Path::new("E:\\Jeux\\FF7.M3U")) && liste_de_disques(std::path::Path::new("x.m3u")));
        assert!(liste_de_disques(std::path::Path::new("Final Fantasy VII (France).PBP")), "un PBP PS1 peut contenir plusieurs disques");
        let fds = PartieEnCours { plusieurs_disques: false, plateforme: "Nintendo Famicom Disk System".into(), ..partie(Some("retroarch")) };
        assert!(etat(&fds).actions.contains(&"disque"), "Famicom Disk System : retourner la disquette");
        assert!(!liste_de_disques(std::path::Path::new("Super Mario World (USA).sfc")) && !liste_de_disques(std::path::Path::new("FF7 (Disc 1).cue")));
    }

    #[test]
    fn un_emulateur_fige_n_est_en_pause_qu_une_fois_fige() {
        assert!(etat(&partie(Some("eden"))).en_pause);
        assert!(!etat(&PartieEnCours { figer_emulateur: true, ..partie(Some("eden")) }).en_pause, "Eden non réglé : figé, pas promis");
        assert!(!etat(&partie(Some("cemu"))).en_pause);
    }

    #[test]
    fn le_menu_propose_ce_que_l_emulateur_sait_faire() {
        let e = etat(&partie(Some("retroarch")));
        assert_eq!(e.actions, vec!["reset", "disque", "sauver", "charger", "fps", "rapide", "capture", "muet"]);
        assert!(e.en_pause);
        let e = etat(&partie(Some("pcsx2")));
        assert!(!e.actions.contains(&"disque"));
        assert!(etat(&partie(Some("rpcs3"))).en_pause, "RPCS3 : pause à la perte du premier plan (0.46.3)");
        let e = etat(&partie(None));
        assert!(e.actions.is_empty() && !e.en_pause, "jeu PC : reprendre et quitter seulement");
        assert!(!etat(&PartieEnCours { figer: true, ..partie(None) }).en_pause, "l'option seule ne dit pas « en pause » : le gel réel le dit");
        for n in ["reset", "disque", "sauver", "charger", "fps", "rapide", "capture", "muet"] {
            assert_eq!(nom_action(action_de(n).unwrap()), n);
        }
        // Les options du jeu : RetroArch seulement (ses commandes réseau), jamais promises ailleurs.
        let ra = etat(&partie(Some("retroarch")));
        assert!(["fps", "rapide", "capture", "muet"].iter().all(|o| ra.actions.contains(o)));
        assert!(!etat(&partie(Some("duckstation"))).actions.contains(&"fps"));
        assert_eq!(crate::pilotage::commande_retroarch(crate::pilotage::Action::ImagesParSeconde), "FPS_TOGGLE");
        assert_eq!(crate::pilotage::commande_retroarch(crate::pilotage::Action::Muet), "MUTE");
        assert!(action_de("formater").is_none());
    }

    #[test]
    fn mame_ne_propose_sauver_et_charger_que_pour_un_jeu_qui_les_gere() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join(crate::pilotage::DOSSIER_MAME)).unwrap();
        let p = PartieEnCours { dossier_emulateur: Some(d.path().to_string_lossy().into()), ..partie(Some("mame")) };
        // Le script n'a encore rien dit : par prudence, ni sauver ni charger (les options du jeu, toujours).
        assert_eq!(etat(&p).actions, ["reset", "fps", "rapide", "capture", "muet"]);
        std::fs::write(d.path().join(crate::pilotage::JEU_MAME), "pong|ne-sauve-pas").unwrap();
        assert_eq!(etat(&p).actions, ["reset", "fps", "rapide", "capture", "muet"]);
        std::fs::write(d.path().join(crate::pilotage::JEU_MAME), "sf2|sauve").unwrap();
        assert_eq!(etat(&p).actions, ["reset", "sauver", "charger", "fps", "rapide", "capture", "muet"]);
        assert!(etat(&p).en_pause);
    }

    #[test]
    fn chaque_touche_envoyee_a_son_code() {
        for emu in ["duckstation", "pcsx2", "dolphin", "dosbox-staging"] {
            for a in crate::pilotage::actions(emu) {
                let t = crate::pilotage::touche(emu, a).unwrap();
                assert!(code(t.touche).is_some(), "{emu} {a:?} : {}", t.touche);
            }
        }
    }

    #[test]
    fn les_touches_proposees_dans_les_options_sont_comprises() {
        // Les choix de ⚙ Options ▸ Émulateurs (src/lib/reglages/Emulateurs.svelte).
        for t in ["Pause", "ScrollLock"] {
            assert!(t.parse::<tauri_plugin_global_shortcut::Shortcut>().is_ok(), "{t}");
        }
        // Celles de sauver / charger : comprises, et jamais une touche que Frogtend envoie lui-même.
        for t in crate::commandes::TOUCHES_ETATS {
            assert!(crate::commandes::touche_clavier_permise(t), "{t}");
        }
        assert!(!crate::commandes::touche_clavier_permise("Ctrl+Shift+M"), "le son coupé de RPCS3 (envoyé par Frogtend)");
        assert!(!crate::commandes::touche_clavier_permise("F13"));
        assert!(!crate::commandes::TOUCHES_MENU.contains(&"Ctrl+Shift+M"));
        // MAME : les touches s'arment au lancement (avant que son script dise qu'il tourne) ; jamais pour un jeu PC.
        assert!(etats_au_clavier(&partie(Some("mame")), crate::pilotage::Action::SauverEtat));
        assert!(!etats_au_clavier(&partie(None), crate::pilotage::Action::SauverEtat));
        assert!(!etats_au_clavier(&PartieEnCours { etats_interdits: true, ..partie(Some("retroarch")) }, crate::pilotage::Action::SauverEtat));
        for e in crate::pilotage::touches_envoyees() {
            assert!(e.parse::<tauri_plugin_global_shortcut::Shortcut>().is_ok(), "{e} se lit comme raccourci");
        }
    }

    #[test]
    fn la_partie_en_cours_se_retient_et_s_oublie() {
        let m = MenuJeu::default();
        assert!(m.partie().is_none());
        let n = m.commencer(partie(Some("dolphin")));
        assert_eq!(m.partie().unwrap().emulateur.as_deref(), Some("dolphin"));
        assert!(m.en_cours(n));
        // Une deuxième partie commence avant la fin de la première : la fin de la première ne l'efface pas.
        let n2 = m.commencer(partie(Some("rpcs3")));
        assert!(!m.en_cours(n), "la lecture de la manette de la 1re partie s'arrête");
        m.finir(n);
        assert_eq!(m.partie().unwrap().emulateur.as_deref(), Some("rpcs3"));
        m.finir(n2);
        assert!(m.partie().is_none());
    }
}
