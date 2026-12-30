//! Contrat 1.79 partie B (30/12), ÉTAPE 1 : les patchs de Kingdom Hearts (`.kh2pcpatch`…) — l'ORIGINAL GARDÉ et la
//! LIGNE des patchs, sans lancer aucun programme. Le dialogue avec KHPCPatchManager (étape 2) et LuaBackend (étape 3)
//! viendront après : l'action `patcher_collection` est lue strictement, puis REFUSÉE (« attend la suite »).
//!
//! Règles (contrat figé F.2/F.3, forme RÉELLE de Firehouse 4.158.1 — `fixtures/nexus179/plan-patch-kh2-ouvert-…json` —,
//! conditions de Seb du 22/12) :
//! - KHPCPatchManager, lancé avec `-nobackup`, EFFACE l'original de chaque cible : l'original gardé par Frogtend est le
//!   seul. Il vit dans un sous-dossier Frogtend du dossier du jeu (`<jeu>/Frogtend/patchs_kh/<sous_jeu>/originaux/
//!   <langue>/`), sur le même disque ; chaque copie est vérifiée par empreinte ;
//! - avant la toute PREMIÈRE copie, la personne confirme avoir lancé « Vérifier l'intégrité des fichiers » dans Steam
//!   (Frogtend ne peut pas savoir si les `.pkg` sont d'origine) : sans cette confirmation, rien n'est copié ;
//! - les cibles ne sont remises depuis l'original que si l'original vaut encore son empreinte (revérifiée juste avant),
//!   si le jeu n'a pas changé de version (buildid Steam, version de l'exe), et si chaque cible vaut encore son
//!   empreinte « après » (ou l'original) : sinon refus, et la proposition de vérifier l'intégrité ;
//! - la ligne (tous les patchs posés d'un sous-jeu) est rangée PAR PC (dans le dossier du jeu, commun aux profils) :
//!   `mod_local`, `rang`, `sha256`, le profil qui l'a posé ; jamais le nom d'un patch (un patch réservé ne doit rien
//!   montrer aux autres profils) ;
//! - une marque et un état sont écrits AVANT tout geste ; après une coupure, la reprise remet les cibles depuis
//!   l'original vérifié et ne retire que les restes de KHPCPatchManager datés après la marque ;
//! - les parties sont mises à l'abri avant toute remise ([`AbriFait`]).

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Digest;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// La seule clé d'outil qui lance une ligne de patchs (registre de Firehouse, `servi: False` tant que Seb n'a pas dit oui).
pub const CLE_OUTIL: &str = "khpcpatchmanager";

/// Le délai maximal d'un appel de KHPCPatchManager (secondes) — PROPRE à `patcher_collection` (les commandes d'outil
/// ordinaires s'arrêtent à 900 s) : au-delà, le plan est refusé.
pub const DELAI_PATCH_MAX_S: u64 = 1800;

/// Les extensions de patch (liste fermée) et LEUR sous-jeu : un patch d'un autre sous-jeu ne passe jamais.
pub const EXTENSIONS: [(&str, &str); 4] = [
    (".kh1pcpatch", "kingdomheartsfinalmix"),
    (".kh2pcpatch", "kingdomhearts2finalmix"),
    (".bbspcpatch", "kingdomheartsbirthbysleepfinalmix"),
    (".compcpatch", "kingdomheartsrechainofmemories"),
];

/// Les dossiers d'images admis, relatifs au jeu (anglais/international, japonais).
pub const LANGUES: [&str; 2] = ["Image/en", "Image/dt"];

/// Le seul argument fixe admis (l'original passe dans `backup\` puis est effacé : Frogtend garde le sien).
pub const ARGUMENT_FIXE: &str = "-nobackup";

/// Au plus ce nombre de cibles par sous-jeu (KH2 : six `.pkg`).
pub const CIBLES_MAX: usize = 16;

/// Au plus ce nombre de phrases d'échec.
const ECHECS_MAX: usize = 16;

/// Au plus ce nombre de patchs dans la ligne d'un sous-jeu (le lot KH de Seb en compte une dizaine pour KH2).
pub const PATCHS_MAX: usize = 64;

/// Un patch servi plus gros que ceci : plan refusé.
pub const PATCH_MAX_OCTETS: u64 = 64 * 1024 * 1024 * 1024;

/// Le plafond PROPRE des originaux gardés d'un sous-jeu (les cibles de KH2 dépassent 4 Go chacune ; le plafond des
/// copies d'outil, 4 Go, ne vaut pas ici).
pub const ORIGINAUX_MAX_OCTETS: u64 = 128 * 1024 * 1024 * 1024;

/// La marge de place gardée en plus du besoin annoncé.
pub const MARGE_PLACE: u64 = 256 * 1024 * 1024;

/// Le manifeste de ligne n'est jamais lu au-delà.
const LIGNE_MAX_OCTETS: u64 = 1024 * 1024;

/// Le refus d'une action dont la forme sort des règles (le plan entier, avant tout téléchargement).
fn hors_regles() -> Erreur {
    crate::mods_outils::commande_hors_regles()
}

/// L'action est bien formée, mais Frogtend ne sait pas encore la jouer (étape 2 : le dialogue avec KHPCPatchManager).
pub fn attend_la_suite() -> Erreur {
    crate::mods_outils::pas_encore_gere("un patch de Kingdom Hearts")
}

/// Aucune des langues proposées ne contient toutes les cibles.
pub const LANGUE_INTROUVABLE: &str = "Les fichiers du jeu que ce patch modifie sont introuvables (ni dans Image/en, ni dans Image/dt) : rien n'est fait. Vérifie l'intégrité des fichiers du jeu dans Steam.";

/// La langue gardée pour ce PC ne contient plus toutes les cibles.
pub const LANGUE_GARDEE_INCOMPLETE: &str = "Des fichiers du jeu ont disparu du dossier de la langue choisie : rien n'est fait. Vérifie l'intégrité des fichiers du jeu dans Steam.";

/// Avant la toute première copie des originaux.
pub const INTEGRITE_A_VERIFIER: &str = "Avant le premier patch, lance « Vérifier l'intégrité des fichiers » de ce jeu dans Steam, puis confirme ici : Frogtend gardera alors une copie des fichiers d'origine.";

/// Le jeu a changé de version depuis la copie des originaux.
pub const VERSION_CHANGEE: &str = "Le jeu a été mis à jour depuis que Frogtend a gardé ses fichiers d'origine : rien n'est remis. Vérifie l'intégrité des fichiers du jeu dans Steam avant de reposer les patchs.";

/// Une cible ne vaut ni son empreinte « après » ni l'original.
pub const CIBLE_CHANGEE: &str = "Un fichier du jeu a été modifié en dehors de Frogtend depuis la pose des patchs : rien n'est remis. Vérifie l'intégrité des fichiers du jeu dans Steam.";

/// L'original gardé ne vaut plus son empreinte (ou a disparu).
pub const ORIGINAL_ABIME: &str = "La copie des fichiers d'origine gardée par Frogtend est abîmée ou incomplète : rien n'est remis. Vérifie l'intégrité des fichiers du jeu dans Steam.";

/// Un patch de la ligne n'est pas disponible pour le profil ouvert (message NEUTRE : jamais son nom).
pub const PATCH_AUTRE_PROFIL: &str = "Un patch posé par un autre profil n'est pas disponible pour ce profil : la ligne de patchs n'est pas rejouée. Rien n'est changé.";

/// Le dossier du jeu passe par un lien : rien n'y est écrit.
pub const LIEN_DANS_LE_JEU: &str = "Le dossier du jeu passe par un lien : Frogtend n'y touche pas.";

/// Le manifeste de ligne est illisible : rien n'est fait (jamais pris pour « aucune ligne »).
pub const LIGNE_ILLISIBLE: &str = "Le suivi des patchs de ce jeu est illisible : rien n'est fait.";

/// Pas assez de place sur le disque du jeu.
pub const PLACE_INSUFFISANTE: &str = "Pas assez de place sur le disque du jeu pour garder les fichiers d'origine et poser les patchs : rien n'est fait.";

/// Trop d'octets à garder.
pub const TROP_A_GARDER: &str = "Les fichiers d'origine à garder sont trop gros : rien n'est fait.";

// ---------------------------------------------------------------------------------------------------------------
// 1. La lecture stricte de l'action `patcher_collection` (forme 4.158.1 : UN patch par plan, avec `depuis` ;
// aucun champ `place` : Frogtend mesure les cibles et fait la somme des `taille_octets` de la ligne).
// ---------------------------------------------------------------------------------------------------------------

/// La route de l'archive d'un mod local (`/api/jeux/v1/nexus/local/{mod_local}/archive`, contrat 1.79 E5).
pub fn route_archive(mod_local: &str) -> String {
    format!("{}{mod_local}/archive", crate::nexus_relais::PREFIXE_ARCHIVE_LOCALE)
}

/// Le patch servi par un plan (`patch {mod_local, rang, depuis, taille_octets, sha256}`, Firehouse 4.158.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchServi {
    pub mod_local: String,
    pub rang: u64,
    /// La route de son archive (celle du mod local, revérifiée).
    pub depuis: String,
    pub taille_octets: u64,
    pub sha256: String,
}

/// L'action `patcher_collection`, revérifiée.
#[derive(Debug, Clone, PartialEq)]
pub struct PatcherCollection {
    pub cle: String,
    pub sous_jeu: String,
    pub extension: String,
    /// Les cibles (noms sans extension, `kh2_first`…) : chacune `.pkg` + `.hed`.
    pub cibles: Vec<String>,
    pub patch: PatchServi,
    /// Les dossiers d'images proposés (`Image/en`, `Image/dt`), relatifs au jeu.
    pub choix: Vec<String>,
    pub arguments_fixes: Vec<String>,
    pub question: String,
    pub succes: String,
    pub echecs: Vec<String>,
    pub delai_max_s: u64,
}

/// Une empreinte sha256 : 64 hexadécimaux minuscules.
pub fn sha_sur(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Un nom de cible : lettres ASCII, chiffres, `_` (`kh2_first` ; `Recom` garde sa majuscule), 1 à 64 caractères.
pub fn cible_sure(c: &str) -> bool {
    (1..=64).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !crate::mods::nom_reserve(c)
}

/// Un nom de fichier de cible : `<cible>.pkg` ou `<cible>.hed`.
pub fn fichier_cible_sur(f: &str) -> bool {
    f.strip_suffix(".pkg").or_else(|| f.strip_suffix(".hed")).is_some_and(cible_sure)
}

/// Le sous-jeu d'une extension de patch (liste fermée).
pub fn sous_jeu_de(extension: &str) -> Option<&'static str> {
    EXTENSIONS.iter().find(|(e, _)| *e == extension).map(|(_, s)| *s)
}

/// Un sous-jeu connu.
pub fn sous_jeu_connu(s: &str) -> bool {
    EXTENSIONS.iter().any(|(_, x)| *x == s)
}

fn texte<'a>(o: &'a serde_json::Map<String, Value>, k: &str) -> Resultat<&'a str> {
    o.get(k).and_then(Value::as_str).ok_or_else(hors_regles)
}

impl PatchServi {
    fn depuis(v: &Value) -> Resultat<Self> {
        let o = v.as_object().ok_or_else(hors_regles)?;
        const CLES: [&str; 5] = ["mod_local", "rang", "depuis", "taille_octets", "sha256"];
        if o.len() != CLES.len() || o.keys().any(|k| !CLES.contains(&k.as_str())) {
            return Err(hors_regles());
        }
        let mod_local = texte(o, "mod_local").ok().filter(|m| crate::nexus_relais::mod_local_valable(m)).ok_or_else(hors_regles)?;
        let rang = o.get("rang").and_then(Value::as_u64).ok_or_else(hors_regles)?;
        // `depuis` (4.158.1) : EXACTEMENT la route de l'archive de CE mod local, aucune autre forme.
        let depuis = texte(o, "depuis")?;
        if depuis != route_archive(mod_local) {
            return Err(hors_regles());
        }
        let taille_octets = o.get("taille_octets").and_then(Value::as_u64).filter(|t| (1..=PATCH_MAX_OCTETS).contains(t)).ok_or_else(hors_regles)?;
        let sha256 = texte(o, "sha256").ok().filter(|s| sha_sur(s)).ok_or_else(hors_regles)?;
        Ok(PatchServi { mod_local: mod_local.into(), rang, depuis: depuis.into(), taille_octets, sha256: sha256.into() })
    }
}

impl PatcherCollection {
    /// Lit et revérifie l'action, en CLÉS EXACTES (sur le modèle d'`ExecuterOutil::depuis`) : un champ inconnu ou
    /// manquant, une valeur hors règles fait refuser le plan ENTIER. Contrôles : clé `khpcpatchmanager`, extension de
    /// la liste fermée et cohérente avec le sous-jeu, cibles sûres sans doublon, `dossier_image` = `{racine: "jeu",
    /// choix ⊂ {Image/en, Image/dt}}` non vide, `arguments_fixes == ["-nobackup"]`, phrases sûres (et la réussite ne
    /// commence par aucun échec), délai de 1 à 1800 s.
    pub fn depuis(a: &Value) -> Resultat<Self> {
        let o = a.as_object().ok_or_else(hors_regles)?;
        const CLES: [&str; 12] = ["action", "cle", "sous_jeu", "extension", "cibles", "patch", "dossier_image", "arguments_fixes", "question", "succes", "echecs", "delai_max_s"];
        if o.len() != CLES.len() || o.keys().any(|k| !CLES.contains(&k.as_str())) {
            return Err(hors_regles());
        }
        if texte(o, "action")? != "patcher_collection" {
            return Err(hors_regles());
        }
        let cle = texte(o, "cle")?;
        if cle != CLE_OUTIL {
            return Err(hors_regles());
        }
        let sous_jeu = texte(o, "sous_jeu")?;
        let extension = texte(o, "extension")?;
        if sous_jeu_de(extension) != Some(sous_jeu) {
            return Err(hors_regles());
        }
        let liste = o.get("cibles").and_then(Value::as_array).filter(|l| (1..=CIBLES_MAX).contains(&l.len())).ok_or_else(hors_regles)?;
        let mut cibles: Vec<String> = Vec::with_capacity(liste.len());
        for c in liste {
            let c = c.as_str().filter(|c| cible_sure(c)).ok_or_else(hors_regles)?;
            if cibles.iter().any(|x| x.eq_ignore_ascii_case(c)) {
                return Err(hors_regles());
            }
            cibles.push(c.into());
        }
        let patch = PatchServi::depuis(o.get("patch").ok_or_else(hors_regles)?)?;
        let di = o.get("dossier_image").and_then(Value::as_object).ok_or_else(hors_regles)?;
        if di.len() != 2 || di.get("racine").and_then(Value::as_str) != Some(crate::mods::RACINE_JEU) {
            return Err(hors_regles());
        }
        let l = di.get("choix").and_then(Value::as_array).filter(|l| (1..=LANGUES.len()).contains(&l.len())).ok_or_else(hors_regles)?;
        let mut choix: Vec<String> = Vec::new();
        for c in l {
            let c = c.as_str().filter(|c| LANGUES.contains(c)).ok_or_else(hors_regles)?;
            if choix.iter().any(|x| x == c) {
                return Err(hors_regles());
            }
            choix.push(c.into());
        }
        let arguments_fixes: Vec<String> = o.get("arguments_fixes").and_then(Value::as_array).ok_or_else(hors_regles)?.iter().map(|x| x.as_str().map(String::from).ok_or_else(hors_regles)).collect::<Resultat<_>>()?;
        if arguments_fixes != [ARGUMENT_FIXE] {
            return Err(hors_regles());
        }
        let phrase = |k: &str| texte(o, k).ok().filter(|t| crate::mods_outils::phrase_sure(t)).map(String::from).ok_or_else(hors_regles);
        let question = phrase("question")?;
        let succes = phrase("succes")?;
        let echecs: Vec<String> = o
            .get("echecs")
            .and_then(Value::as_array)
            .filter(|l| (1..=ECHECS_MAX).contains(&l.len()))
            .ok_or_else(hors_regles)?
            .iter()
            .map(|x| x.as_str().filter(|t| crate::mods_outils::phrase_sure(t)).map(String::from).ok_or_else(hors_regles))
            .collect::<Resultat<_>>()?;
        // Une réussite qui commence par un échec ne peut jamais réussir ; une question qui EST la réussite non plus.
        if echecs.iter().any(|e| succes.starts_with(e.as_str())) || question == succes {
            return Err(hors_regles());
        }
        let delai_max_s = o.get("delai_max_s").and_then(Value::as_u64).filter(|d| (1..=DELAI_PATCH_MAX_S).contains(d)).ok_or_else(hors_regles)?;
        Ok(PatcherCollection { cle: cle.into(), sous_jeu: sous_jeu.into(), extension: extension.into(), cibles, patch, choix, arguments_fixes, question, succes, echecs, delai_max_s })
    }
}

// ---------------------------------------------------------------------------------------------------------------
// 2. Le choix de la langue.
// ---------------------------------------------------------------------------------------------------------------

/// Le dossier d'une langue (`Image/en` → `<jeu>/Image/en`).
fn dossier_langue(jeu: &Path, langue: &str) -> PathBuf {
    langue.split('/').fold(jeu.to_path_buf(), |p, c| p.join(c))
}

/// Le code court d'une langue (`Image/en` → `en`), pour le dossier des originaux.
fn code_langue(langue: &str) -> Option<&str> {
    LANGUES.contains(&langue).then(|| langue.rsplit('/').next()).flatten()
}

/// Les deux fichiers d'une cible.
pub fn fichiers_de(cibles: &[String]) -> Vec<String> {
    cibles.iter().flat_map(|c| [format!("{c}.pkg"), format!("{c}.hed")]).collect()
}

/// Un fichier ordinaire (jamais un lien ni une jonction), de taille non nulle.
fn fichier_ordinaire(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0) && !crate::garde::est_un_lien(p)
}

/// Les langues proposées qui contiennent TOUTES les cibles (`.pkg` et `.hed` de chacune), sans lien sur le chemin.
pub fn langues_completes(jeu: &Path, choix: &[String], cibles: &[String]) -> Vec<String> {
    let fichiers = fichiers_de(cibles);
    choix
        .iter()
        .filter(|l| LANGUES.contains(&l.as_str()))
        .filter(|l| {
            let d = dossier_langue(jeu, l);
            !crate::garde::lien_entre(jeu, &d) && d.is_dir() && fichiers.iter().all(|f| fichier_ordinaire(&d.join(f)))
        })
        .cloned()
        .collect()
}

/// Ce que dit le choix de la langue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum ChoixLangue {
    /// Une seule langue convient (ou celle déjà gardée pour ce PC).
    Choisie { langue: String },
    /// Les deux conviennent : la question revient à la personne (une fois ; le choix est gardé pour ce PC).
    AChoisir { langues: Vec<String> },
}

/// Choisit le dossier d'images : celui qui contient toutes les cibles ; les deux → « à choisir » (sauf une langue déjà
/// gardée pour ce PC) ; aucun → refus. Une langue gardée qui ne contient plus les cibles : refus (jamais l'autre en
/// silence).
pub fn choisir_langue(jeu: &Path, choix: &[String], cibles: &[String], gardee: Option<&str>) -> Resultat<ChoixLangue> {
    let completes = langues_completes(jeu, choix, cibles);
    if let Some(g) = gardee {
        return if completes.iter().any(|l| l == g) { Ok(ChoixLangue::Choisie { langue: g.into() }) } else { Err(Erreur::Refus(LANGUE_GARDEE_INCOMPLETE.into())) };
    }
    match completes.len() {
        0 => Err(Erreur::Refus(LANGUE_INTROUVABLE.into())),
        1 => Ok(ChoixLangue::Choisie { langue: completes[0].clone() }),
        _ => Ok(ChoixLangue::AChoisir { langues: completes }),
    }
}

/// Garde le choix de la personne pour ce PC (dans la ligne du sous-jeu). Seulement une langue qui contient toutes les
/// cibles ; une langue déjà gardée ne change plus (les originaux gardés sont ceux de cette langue).
pub fn retenir_langue(jeu: &Path, ligne: &mut LigneKh, choix: &[String], cibles: &[String], langue: &str) -> Resultat<()> {
    if let Some(g) = &ligne.langue {
        return if g == langue { Ok(()) } else { Err(Erreur::Refus("La langue des patchs de ce jeu est déjà choisie sur ce PC : elle ne change pas.".into())) };
    }
    if !langues_completes(jeu, choix, cibles).iter().any(|l| l == langue) {
        return Err(Erreur::Refus(LANGUE_INTROUVABLE.into()));
    }
    ligne.langue = Some(langue.into());
    ecrire_ligne(jeu, ligne)
}

// ---------------------------------------------------------------------------------------------------------------
// 5. Le manifeste de ligne (par PC, par sous-jeu).
// ---------------------------------------------------------------------------------------------------------------

/// Un patch de la ligne : jamais son nom (un patch réservé ne montre rien aux autres profils).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchPose {
    pub mod_local: String,
    pub rang: u64,
    pub sha256: String,
    /// La taille de son archive (`taille_octets` servi) : la place de la ligne en est la somme (aucun `place` servi).
    pub taille_octets: u64,
    /// L'identifiant du profil qui l'a posé (son archive est chez lui s'il est réservé).
    pub profil: String,
}

/// La place des patchs de la ligne (somme des `taille_octets`), pour [`place_necessaire`].
pub fn patchs_octets(patchs: &[PatchPose]) -> u64 {
    patchs.iter().fold(0u64, |a, p| a.saturating_add(p.taille_octets))
}

/// L'empreinte d'un fichier de cible (`kh2_first.pkg`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmpreinteFichier {
    pub fichier: String,
    pub taille: u64,
    pub sha256: String,
}

/// La confirmation, par la personne, que Steam a vérifié l'intégrité du jeu. Elle vaut pour UNE copie des originaux
/// (retirée dès la copie finie) : toute nouvelle cible, tout renouvellement après une mise à jour la redemande.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegriteConfirmee {
    /// Le buildid Steam vu à la confirmation.
    pub buildid: Option<String>,
    /// L'instant de la confirmation (1 à 64 caractères, aucun caractère de contrôle).
    pub le: String,
    /// Le même instant en secondes (horloge de Frogtend) : une confirmation de plus de 6 heures ne vaut plus.
    #[serde(default)]
    pub le_s: u64,
}

/// Une confirmation d'intégrité ne vaut que ce temps (secondes).
pub const INTEGRITE_VALABLE_S: u64 = 6 * 3600;

/// La confirmation est-elle encore fraîche à l'instant `maintenant` (secondes) ? Datée dans le futur : non.
fn integrite_fraiche(i: &IntegriteConfirmee, maintenant: u64) -> bool {
    i.le_s > 0 && i.le_s <= maintenant.saturating_add(60) && maintenant.saturating_sub(i.le_s) <= INTEGRITE_VALABLE_S
}

/// Le champ `le` d'une confirmation : 1 à 64 CARACTÈRES, sans caractère de contrôle.
pub fn le_sur(le: &str) -> bool {
    (1..=64).contains(&le.chars().count()) && !le.chars().any(char::is_control)
}

/// La version du jeu vue maintenant (buildid Steam, `ProductVersion` de l'exe).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VersionJeu {
    pub buildid: Option<String>,
    pub version_exe: Option<String>,
}

/// La ligne des patchs d'un sous-jeu sur CE PC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LigneKh {
    pub sous_jeu: String,
    /// `Image/en` ou `Image/dt`, gardé pour ce PC.
    #[serde(default)]
    pub langue: Option<String>,
    #[serde(default)]
    pub integrite: Option<IntegriteConfirmee>,
    /// La version du jeu quand les originaux ont été copiés.
    #[serde(default)]
    pub steam_buildid: Option<String>,
    #[serde(default)]
    pub version_exe: Option<String>,
    /// Les originaux gardés (`originaux/<code langue>/<fichier>`).
    #[serde(default)]
    pub originaux: Vec<EmpreinteFichier>,
    /// Les patchs de la ligne, par rang croissant puis `mod_local`.
    #[serde(default)]
    pub patchs: Vec<PatchPose>,
    /// L'empreinte de chaque cible APRÈS le dernier appel réussi (vide : cibles d'origine).
    #[serde(default)]
    pub apres: Vec<EmpreinteFichier>,
    /// La ligne n'est plus appliquée (cibles remises à l'origine) : à rejouer.
    #[serde(default)]
    pub a_rejouer: bool,
    /// Un geste en cours (noté AVANT lui) : `remise` ou `appel`.
    #[serde(default)]
    pub en_cours: Option<Geste>,
    /// Après un renouvellement : les originaux de la version PRÉCÉDENTE, gardés dans `originaux/<code>.anciens/`
    /// jusqu'à la première remise réussie sur la nouvelle version (le seul vrai original si un nouveau était faux).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anciens: Vec<EmpreinteFichier>,
}

/// Le dossier des patchs de la collection (dans le dossier de Frogtend du jeu, que les mods ne touchent jamais).
pub fn dossier_collection(jeu: &Path) -> PathBuf {
    jeu.join("Frogtend").join("patchs_kh")
}

/// Le dossier d'un sous-jeu (`sous_jeu` connu : sinon `None`).
fn dossier_sous_jeu(jeu: &Path, sous_jeu: &str) -> Resultat<PathBuf> {
    if !sous_jeu_connu(sous_jeu) {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    let d = dossier_collection(jeu).join(sous_jeu);
    if crate::garde::lien_entre(jeu, &d) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    Ok(d)
}

/// Le dossier des originaux d'une langue.
pub fn dossier_originaux(jeu: &Path, sous_jeu: &str, langue: &str) -> Resultat<PathBuf> {
    let code = code_langue(langue).ok_or_else(|| Erreur::Refus(LIGNE_ILLISIBLE.into()))?;
    let d = dossier_sous_jeu(jeu, sous_jeu)?.join("originaux").join(code);
    if crate::garde::lien_entre(jeu, &d) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    Ok(d)
}

/// Un identifiant de profil sûr (1 à 64 caractères ASCII : lettres, chiffres, `-`, `_`).
fn profil_sur(p: &str) -> bool {
    (1..=64).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Chaque champ relu est revérifié : une ligne trafiquée ne fera jamais écrire ni remettre ailleurs.
pub fn ligne_saine(l: &LigneKh) -> bool {
    let empreintes_saines = |v: &[EmpreinteFichier]| {
        v.len() <= 2 * CIBLES_MAX && v.iter().all(|e| fichier_cible_sur(&e.fichier) && sha_sur(&e.sha256)) && v.iter().enumerate().all(|(i, e)| !v[..i].iter().any(|x| x.fichier.eq_ignore_ascii_case(&e.fichier)))
    };
    let court = |s: &Option<String>| s.as_deref().is_none_or(|t| t.len() <= 64 && !t.chars().any(char::is_control));
    sous_jeu_connu(&l.sous_jeu)
        && l.langue.as_deref().is_none_or(|x| LANGUES.contains(&x))
        && l.integrite.as_ref().is_none_or(|i| court(&i.buildid) && le_sur(&i.le))
        && court(&l.steam_buildid)
        && court(&l.version_exe)
        && empreintes_saines(&l.originaux)
        && empreintes_saines(&l.apres)
        && empreintes_saines(&l.anciens)
        && (l.anciens.is_empty() || l.langue.is_some())
        // Une empreinte « après » ne vaut que pour un fichier dont l'original est gardé.
        && l.apres.iter().all(|a| l.originaux.iter().any(|o| o.fichier.eq_ignore_ascii_case(&a.fichier)))
        && (l.originaux.is_empty() || l.langue.is_some())
        && l.patchs.len() <= PATCHS_MAX
        && l.patchs.iter().all(|p| crate::nexus_relais::mod_local_valable(&p.mod_local) && sha_sur(&p.sha256) && profil_sur(&p.profil))
        && l.patchs.iter().enumerate().all(|(i, p)| !l.patchs[..i].iter().any(|x| x.mod_local == p.mod_local))
}

/// La ligne d'un sous-jeu sur ce PC : `None` si aucune n'a jamais été écrite ; illisible ou douteuse : REFUS (jamais
/// prise pour « aucune ligne », qui ferait recopier des originaux par-dessus).
pub fn lire_ligne(jeu: &Path, sous_jeu: &str) -> Resultat<Option<LigneKh>> {
    let f = dossier_sous_jeu(jeu, sous_jeu)?.join("ligne.json");
    let m = match std::fs::symlink_metadata(&f) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Erreur::Refus(LIGNE_ILLISIBLE.into())),
    };
    if !m.is_file() || m.len() > LIGNE_MAX_OCTETS {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    let l: LigneKh = std::fs::read(&f).ok().and_then(|o| serde_json::from_slice(&o).ok()).ok_or_else(|| Erreur::Refus(LIGNE_ILLISIBLE.into()))?;
    if !ligne_saine(&l) || l.sous_jeu != sous_jeu {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    Ok(Some(l))
}

/// Une ligne neuve (rien de gardé, rien de posé).
pub fn nouvelle_ligne(sous_jeu: &str) -> LigneKh {
    LigneKh { sous_jeu: sous_jeu.into(), ..Default::default() }
}

/// Écrit la ligne (ordonnée) sous un nom provisoire puis la renomme.
pub fn ecrire_ligne(jeu: &Path, l: &LigneKh) -> Resultat<()> {
    let mut l = l.clone();
    ordonner(&mut l.patchs);
    if !ligne_saine(&l) {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    let d = dossier_sous_jeu(jeu, &l.sous_jeu)?;
    std::fs::create_dir_all(&d)?;
    let tmp = d.join("ligne.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&l).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, d.join("ligne.json")).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(())
}

/// L'ordre de la ligne : rang croissant, puis `mod_local` (le DERNIER argument gagne chez KHPCPatchManager).
pub fn ordonner(patchs: &mut [PatchPose]) {
    patchs.sort_by(|a, b| a.rang.cmp(&b.rang).then_with(|| a.mod_local.cmp(&b.mod_local)));
}

fn trop_de_patchs() -> Erreur {
    Erreur::Refus("Trop de patchs pour ce jeu : rien n'est fait.".into())
}

/// La ligne après l'AJOUT d'un patch (le même `mod_local` déjà là : remplacé par la nouvelle version, rang relu).
pub fn ligne_apres_ajout(patchs: &[PatchPose], nouveau: PatchPose) -> Resultat<Vec<PatchPose>> {
    if !crate::nexus_relais::mod_local_valable(&nouveau.mod_local) || !sha_sur(&nouveau.sha256) || !profil_sur(&nouveau.profil) {
        return Err(hors_regles());
    }
    let mut r: Vec<PatchPose> = patchs.iter().filter(|p| p.mod_local != nouveau.mod_local).cloned().collect();
    r.push(nouveau);
    if r.len() > PATCHS_MAX {
        return Err(trop_de_patchs());
    }
    ordonner(&mut r);
    Ok(r)
}

/// La ligne après le RETRAIT d'un patch (absent de la ligne : refus, rien n'est changé).
pub fn ligne_apres_retrait(patchs: &[PatchPose], mod_local: &str) -> Resultat<Vec<PatchPose>> {
    if !patchs.iter().any(|p| p.mod_local == mod_local) {
        return Err(Erreur::Refus("Ce patch n'est pas posé sur ce PC : rien n'est fait.".into()));
    }
    let mut r: Vec<PatchPose> = patchs.iter().filter(|p| p.mod_local != mod_local).cloned().collect();
    ordonner(&mut r);
    Ok(r)
}

/// La ligne après le REMPLACEMENT d'un patch par un autre (l'ancien doit être posé).
pub fn ligne_apres_remplacement(patchs: &[PatchPose], ancien: &str, nouveau: PatchPose) -> Resultat<Vec<PatchPose>> {
    let sans = ligne_apres_retrait(patchs, ancien)?;
    ligne_apres_ajout(&sans, nouveau)
}

/// Le patch de la ligne servi par ce plan, posé par ce profil.
pub fn patch_pose(p: &PatchServi, profil: &str) -> PatchPose {
    PatchPose { mod_local: p.mod_local.clone(), rang: p.rang, sha256: p.sha256.clone(), taille_octets: p.taille_octets, profil: profil.into() }
}

/// Les arguments d'UN appel avec toute la ligne : `-nobackup`, puis chaque archive dans l'ordre de la ligne (jamais le
/// dossier du jeu). `archive` donne le chemin ABSOLU de l'archive d'un patch accessible au profil ouvert ; `None` (un
/// patch réservé posé par un autre profil, son archive est chez lui) : refus NEUTRE de rejouer, jamais son nom.
pub fn arguments_ligne(patchs: &[PatchPose], archive: impl Fn(&PatchPose) -> Option<PathBuf>) -> Resultat<Vec<OsString>> {
    if patchs.is_empty() || patchs.len() > PATCHS_MAX {
        return Err(hors_regles());
    }
    let mut l = patchs.to_vec();
    ordonner(&mut l);
    let mut r: Vec<OsString> = vec![ARGUMENT_FIXE.into()];
    for p in &l {
        let a = archive(p).filter(|a| a.is_absolute()).ok_or_else(|| Erreur::Refus(PATCH_AUTRE_PROFIL.into()))?;
        r.push(a.into_os_string());
    }
    Ok(r)
}

/// Chaque patch de la ligne est-il rejouable par le profil ouvert ? (`accessible` : son archive est lisible par ce
/// profil.) Sinon refus NEUTRE, rien n'est retiré.
pub fn verifier_rejouable(patchs: &[PatchPose], accessible: impl Fn(&PatchPose) -> bool) -> Resultat<()> {
    if patchs.iter().all(accessible) {
        Ok(())
    } else {
        Err(Erreur::Refus(PATCH_AUTRE_PROFIL.into()))
    }
}

/// Aucune cible (`Image/<langue>/<fichier>`, racine `jeu`) n'est protégée par `ne_jamais_ecraser` (par préfixe).
pub fn verifier_cibles_protegees(langue: &str, cibles: &[String], interdits: &[(String, String)]) -> Resultat<()> {
    for f in fichiers_de(cibles) {
        if crate::mods::protege_par_ne_jamais_ecraser(interdits, crate::mods::RACINE_JEU, &format!("{langue}/{f}")) {
            return Err(crate::mods::code("ne_jamais_ecraser", Erreur::Refus("Ce patch modifierait un fichier du jeu qu'il ne faut jamais écraser : rien n'est fait.".into())));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// 3. L'original gardé.
// ---------------------------------------------------------------------------------------------------------------

/// Où en sont les originaux pour ces cibles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum EtatOriginaux {
    /// Des fichiers sont à garder, mais la personne n'a pas (encore, ou à nouveau) confirmé la vérification d'intégrité
    /// de Steam pour la version vue : rien n'est copié.
    IntegriteAVerifier,
    /// Ces fichiers sont à copier (une confirmation fraîche, pour cette version).
    ACopier { fichiers: Vec<String> },
    /// Tout est gardé, pour la version vue.
    Gardes,
    /// Les originaux gardés sont ceux d'une AUTRE version du jeu (mise à jour Steam) : jamais remis ; à renouveler
    /// ([`renouveler_originaux`]) après une nouvelle vérification d'intégrité.
    VersionChangee,
}

/// L'état des originaux d'une ligne pour ces cibles, avec la version du jeu vue maintenant.
pub fn etat_originaux(ligne: &LigneKh, cibles: &[String], vu: &VersionJeu) -> EtatOriginaux {
    etat_originaux_a(ligne, cibles, vu, maintenant_s())
}

/// [`etat_originaux`] à l'instant `maintenant` (secondes ; l'horloge est injectée dans les tests).
pub fn etat_originaux_a(ligne: &LigneKh, cibles: &[String], vu: &VersionJeu, maintenant: u64) -> EtatOriginaux {
    if !ligne.originaux.is_empty() && version_changee(ligne, vu) {
        return EtatOriginaux::VersionChangee;
    }
    let manquants: Vec<String> = fichiers_de(cibles).into_iter().filter(|f| !ligne.originaux.iter().any(|o| o.fichier.eq_ignore_ascii_case(f))).collect();
    if manquants.is_empty() {
        return EtatOriginaux::Gardes;
    }
    // La confirmation ne sert qu'une fois (retirée après chaque copie), pour cette version, et moins de 6 heures.
    match &ligne.integrite {
        Some(i) if i.buildid == vu.buildid && integrite_fraiche(i, maintenant) => EtatOriginaux::ACopier { fichiers: manquants },
        _ => EtatOriginaux::IntegriteAVerifier,
    }
}

/// La personne confirme que Steam a vérifié l'intégrité (le buildid vu à ce moment est noté, et l'instant). `quand` :
/// 1 à 64 caractères, sans caractère de contrôle (sinon refus, rien n'est noté).
pub fn confirmer_integrite(jeu: &Path, ligne: &mut LigneKh, vu: &VersionJeu, quand: &str) -> Resultat<()> {
    confirmer_integrite_a(jeu, ligne, vu, quand, maintenant_s())
}

/// [`confirmer_integrite`] à l'instant `maintenant` (secondes ; injecté dans les tests).
pub fn confirmer_integrite_a(jeu: &Path, ligne: &mut LigneKh, vu: &VersionJeu, quand: &str, maintenant: u64) -> Resultat<()> {
    if !le_sur(quand) || maintenant == 0 {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    ligne.integrite = Some(IntegriteConfirmee { buildid: vu.buildid.clone(), le: quand.into(), le_s: maintenant });
    ecrire_ligne(jeu, ligne)
}

/// La place à annoncer avant la pose : la somme des cibles une fois (la copie des originaux, si elle reste à faire),
/// plus deux fois la plus grosse cible (le fichier provisoire de la remise et la sortie `<cible>_<horodate>` de
/// KHPCPatchManager), plus les patchs.
pub fn place_necessaire(tailles_cibles: &[u64], patchs_o: u64, copie_a_faire: bool) -> u64 {
    let somme = if copie_a_faire { tailles_cibles.iter().fold(0u64, |a, t| a.saturating_add(*t)) } else { 0 };
    let plus_grosse = tailles_cibles.iter().copied().max().unwrap_or(0);
    somme.saturating_add(plus_grosse.saturating_mul(2)).saturating_add(patchs_o)
}

/// Les tailles de ces fichiers dans la langue choisie (tous présents, ordinaires : sinon refus).
fn mesurer_fichiers(jeu: &Path, langue: &str, fichiers: &[String]) -> Resultat<Vec<(String, u64)>> {
    let d = dossier_langue(jeu, langue);
    if !LANGUES.contains(&langue) || crate::garde::lien_entre(jeu, &d) {
        return Err(Erreur::Refus(LANGUE_INTROUVABLE.into()));
    }
    fichiers
        .iter()
        .map(|f| {
            let p = d.join(f);
            if !fichier_ordinaire(&p) {
                return Err(Erreur::Refus(LANGUE_INTROUVABLE.into()));
            }
            Ok((f.clone(), std::fs::metadata(&p)?.len()))
        })
        .collect()
}

/// Les tailles des fichiers des cibles dans la langue choisie (tous présents, ordinaires : sinon refus).
pub fn mesurer_cibles(jeu: &Path, langue: &str, cibles: &[String]) -> Resultat<Vec<(String, u64)>> {
    mesurer_fichiers(jeu, langue, &fichiers_de(cibles))
}

/// Assez de place sur le disque du jeu pour `besoin` (plus la marge) ? Illisible : refus (jamais « sans doute »).
pub fn verifier_place(jeu: &Path, besoin: u64) -> Resultat<()> {
    match crate::jeux_pc::place_libre(jeu) {
        Some(l) if l >= besoin.saturating_add(MARGE_PLACE) => Ok(()),
        _ => Err(crate::mods::code("disque_plein", Erreur::Disque(PLACE_INSUFFISANTE.into()))),
    }
}

/// `Image/<langue>/backup/` contient déjà un fichier d'une cible (KHPCPatchManager lancé sans `-nobackup`, ou une
/// copie faite à la main) : peut-être les vrais originaux de la personne, et l'indice que ses cibles ne sont pas
/// d'origine. Frogtend n'y touche pas et ne fait rien.
pub const BACKUP_DEJA_REMPLI: &str = "Le dossier « backup » des fichiers du jeu contient déjà des fichiers que ce patch modifie (une sauvegarde faite par KHPCPatchManager ou à la main) : ce sont peut-être tes fichiers d'origine, et ceux du jeu ne le sont peut-être plus. Frogtend ne touche pas à ce dossier et ne fait rien. Vérifie l'intégrité des fichiers du jeu dans Steam ; garde ce dossier si ce sont tes originaux.";

/// Refus si `Image/<langue>/backup/` contient un nom qui commence par une cible (`kh2_first.pkg`, `kh2_first_…`),
/// casse ignorée, ou si ce dossier passe par un lien. Appelé avant la garde des originaux ET avant l'appel de
/// KHPCPatchManager ([`preparer_appel`]).
pub fn verifier_backup(jeu: &Path, langue: &str, cibles: &[String]) -> Resultat<()> {
    let backup = dossier_langue(jeu, langue).join("backup");
    let Ok(m) = std::fs::symlink_metadata(&backup) else { return Ok(()) };
    if crate::garde::est_un_lien(&backup) || crate::garde::lien_entre(jeu, &backup) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    if !m.is_dir() {
        return Err(Erreur::Refus(BACKUP_DEJA_REMPLI.into()));
    }
    let l = std::fs::read_dir(&backup).map_err(|_| Erreur::Refus(BACKUP_DEJA_REMPLI.into()))?;
    for e in l {
        let nom = e.map_err(|_| Erreur::Refus(BACKUP_DEJA_REMPLI.into()))?.file_name().to_string_lossy().to_ascii_lowercase();
        if cibles.iter().any(|c| nom.starts_with(&c.to_ascii_lowercase())) {
            return Err(Erreur::Refus(BACKUP_DEJA_REMPLI.into()));
        }
    }
    Ok(())
}

/// Des fichiers sont dans le dossier des originaux sans être notés dans la ligne (ligne perdue ou remise à zéro) :
/// jamais écrasés, rien n'est copié.
pub const ORIGINAUX_INCONNUS: &str = "Frogtend trouve des copies d'origine de ce jeu qu'il ne sait plus relier à ses patchs : il ne les écrase jamais. Rien n'est fait.";

/// Chaque fichier du dossier des originaux (toutes langues) est noté dans la ligne (les provisoires de Frogtend d'un
/// fichier de cible mis à part) ; sinon refus.
fn verifier_originaux_connus(jeu: &Path, ligne: &LigneKh) -> Resultat<()> {
    let racine = dossier_sous_jeu(jeu, &ligne.sous_jeu)?.join("originaux");
    let Ok(langues) = std::fs::read_dir(&racine) else { return Ok(()) };
    let code_gardee = ligne.langue.as_deref().and_then(code_langue);
    for l in langues {
        let l = l.map_err(|_| Erreur::Refus(ORIGINAUX_INCONNUS.into()))?;
        let nom_l = l.file_name().to_string_lossy().into_owned();
        let p = l.path();
        if !p.is_dir() || crate::garde::est_un_lien(&p) {
            return Err(Erreur::Refus(ORIGINAUX_INCONNUS.into()));
        }
        let Ok(fichiers) = std::fs::read_dir(&p) else { return Err(Erreur::Refus(ORIGINAUX_INCONNUS.into())) };
        for f in fichiers {
            let nom = f.map_err(|_| Erreur::Refus(ORIGINAUX_INCONNUS.into()))?.file_name().to_string_lossy().into_owned();
            let provisoire = nom.strip_suffix(".frogtend-tmp").is_some_and(fichier_cible_sur);
            let note = Some(nom_l.as_str()) == code_gardee && ligne.originaux.iter().any(|o| o.fichier.eq_ignore_ascii_case(&nom));
            // Les originaux de la version précédente, notés dans la ligne (gardés jusqu'à une remise réussie).
            let ancien = code_gardee.is_some_and(|c| nom_l == format!("{c}.anciens")) && ligne.anciens.iter().any(|o| o.fichier.eq_ignore_ascii_case(&nom));
            if !(provisoire || note || ancien) {
                return Err(Erreur::Refus(ORIGINAUX_INCONNUS.into()));
            }
        }
    }
    Ok(())
}

fn hexa(h: sha2::Sha256) -> String {
    h.finalize().iter().map(|o| format!("{o:02x}")).collect()
}

fn provisoire(dest: &Path) -> PathBuf {
    PathBuf::from(format!("{}.frogtend-tmp", dest.to_string_lossy()))
}

/// Une destination existante : la remplacer (remise d'une cible du jeu) ou refuser (un original n'est jamais écrasé).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecrasement {
    Permis,
    Jamais,
}

/// Copie `source` vers `dest` par un fichier provisoire puis un renommage, l'empreinte calculée en lisant la source,
/// puis RELUE sur la copie ; la source ne doit pas avoir changé pendant la copie (taille, date). `attendu` : l'empreinte
/// exigée, contrôlée AVANT le renommage. `Ecrasement::Jamais` : une destination déjà là fait refuser. Rend (empreinte,
/// taille). Sur tout échec, le provisoire est retiré et `dest` n'est pas touché.
pub fn copier_verifie(source: &Path, dest: &Path, attendu: Option<&str>, ecrasement: Ecrasement) -> Resultat<(String, u64)> {
    if ecrasement == Ecrasement::Jamais && std::fs::symlink_metadata(dest).is_ok() {
        return Err(Erreur::Refus(ORIGINAUX_INCONNUS.into()));
    }
    let tmp = provisoire(dest);
    let r = (|| -> Resultat<(String, u64)> {
        let avant = std::fs::metadata(source)?;
        let mut e = std::fs::File::open(source)?;
        let mut s = std::fs::File::create(&tmp)?;
        let mut h = sha2::Sha256::new();
        let mut tampon = vec![0u8; 1024 * 1024];
        let mut n: u64 = 0;
        loop {
            let lu = e.read(&mut tampon)?;
            if lu == 0 {
                break;
            }
            h.update(&tampon[..lu]);
            s.write_all(&tampon[..lu])?;
            n += lu as u64;
        }
        s.sync_all()?;
        drop(s);
        let sha = hexa(h);
        let apres = std::fs::metadata(source)?;
        if n != avant.len() || apres.len() != avant.len() || apres.modified().ok() != avant.modified().ok() {
            return Err(Erreur::Disque("Un fichier a changé pendant sa copie : rien n'est fait.".into()));
        }
        if attendu.is_some_and(|a| a != sha) {
            return Err(Erreur::Refus(ORIGINAL_ABIME.into()));
        }
        if crate::sauvegarde::empreinte(&tmp)? != sha {
            return Err(Erreur::Disque("La copie d'un fichier du jeu a échoué (empreinte différente) : rien n'est fait.".into()));
        }
        // Relu juste avant le renommage : une destination apparue entre-temps n'est jamais écrasée.
        if ecrasement == Ecrasement::Jamais && std::fs::symlink_metadata(dest).is_ok() {
            return Err(Erreur::Refus(ORIGINAUX_INCONNUS.into()));
        }
        std::fs::rename(&tmp, dest)?;
        Ok((sha, n))
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// Garde les originaux des cibles pas encore gardées. `etat_originaux` doit dire « à copier » (une confirmation
/// d'intégrité FRAÎCHE) : sinon refus, RIEN n'est copié. Avant : `backup/` sans fichier d'une cible, dossier des
/// originaux sans fichier inconnu (jamais d'écrasement), plafond, place. Chaque copie est vérifiée par empreinte ; la
/// ligne est écrite après chaque fichier ; la confirmation est retirée à la fin (elle ne sert qu'une fois). La première
/// copie note le buildid Steam et la version de l'exe.
pub fn garder_originaux(jeu: &Path, ligne: &mut LigneKh, cibles: &[String], vu: &VersionJeu) -> Resultat<()> {
    garder_originaux_plafonne(jeu, ligne, cibles, vu, ORIGINAUX_MAX_OCTETS)
}

fn garder_originaux_plafonne(jeu: &Path, ligne: &mut LigneKh, cibles: &[String], vu: &VersionJeu, plafond: u64) -> Resultat<()> {
    let a_copier = match etat_originaux(ligne, cibles, vu) {
        EtatOriginaux::Gardes => return Ok(()),
        EtatOriginaux::IntegriteAVerifier => return Err(Erreur::Refus(INTEGRITE_A_VERIFIER.into())),
        EtatOriginaux::VersionChangee => return Err(Erreur::Refus(VERSION_CHANGEE.into())),
        EtatOriginaux::ACopier { fichiers } => fichiers,
    };
    let langue = ligne.langue.clone().ok_or_else(|| Erreur::Refus("La langue des fichiers du jeu n'est pas encore choisie : rien n'est copié.".into()))?;
    let tailles = mesurer_cibles(jeu, &langue, cibles)?;
    verifier_backup(jeu, &langue, cibles)?;
    verifier_originaux_connus(jeu, ligne)?;
    let deja: u64 = ligne.originaux.iter().map(|o| o.taille).sum();
    let total: u64 = tailles.iter().filter(|(f, _)| a_copier.contains(f)).map(|(_, t)| *t).sum();
    if deja.saturating_add(total) > plafond {
        return Err(Erreur::Refus(TROP_A_GARDER.into()));
    }
    verifier_place(jeu, total)?;
    let source = dossier_langue(jeu, &langue);
    let dest = dossier_originaux(jeu, &ligne.sous_jeu, &langue)?;
    std::fs::create_dir_all(&dest)?;
    if ligne.originaux.is_empty() {
        ligne.steam_buildid = vu.buildid.clone();
        ligne.version_exe = vu.version_exe.clone();
    }
    for f in &a_copier {
        let (sha256, taille) = copier_verifie(&source.join(f), &dest.join(f), None, Ecrasement::Jamais)?;
        ligne.originaux.push(EmpreinteFichier { fichier: f.clone(), taille, sha256 });
        ecrire_ligne(jeu, ligne)?;
    }
    ligne.integrite = None;
    ecrire_ligne(jeu, ligne)
}

/// Le dossier où Frogtend DÉPLACE ce qu'il retire du jeu ou ne garde plus, sans jamais l'effacer (restes de
/// KHPCPatchManager, copies sans usage) : `<jeu>/Frogtend/patchs_kh/<sous_jeu>/restes/<instant>/`.
pub fn dossier_restes(jeu: &Path, sous_jeu: &str, instant: u64) -> Resultat<PathBuf> {
    let d = dossier_sous_jeu(jeu, sous_jeu)?.join("restes").join(instant.to_string());
    if crate::garde::lien_entre(jeu, &d) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    Ok(d)
}

/// Déplace `source` (fichier ou dossier) dans les restes, sous un nom libre (`nom`, `nom.1`…) : un renommage sur le
/// même disque, jamais une copie ni un effacement. Rend la nouvelle place.
pub fn deplacer_dans_restes(jeu: &Path, sous_jeu: &str, instant: u64, source: &Path) -> Resultat<PathBuf> {
    let d = dossier_restes(jeu, sous_jeu, instant)?;
    std::fs::create_dir_all(&d)?;
    let nom = source.file_name().ok_or_else(|| Erreur::Refus(LIGNE_ILLISIBLE.into()))?.to_string_lossy().into_owned();
    let mut dest = d.join(&nom);
    let mut n = 1;
    while std::fs::symlink_metadata(&dest).is_ok() {
        if n > 1000 {
            return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
        }
        dest = d.join(format!("{nom}.{n}"));
        n += 1;
    }
    std::fs::rename(source, &dest)?;
    Ok(dest)
}

/// Une cible porte encore les patchs après la vérification d'intégrité confirmée : jamais prise pour un original.
pub const CIBLE_ENCORE_PATCHEE: &str = "Un fichier du jeu porte encore les patchs : la vérification d'intégrité de Steam ne l'a pas remis. Rien n'est renouvelé. Relance « Vérifier l'intégrité des fichiers » de ce jeu dans Steam, puis confirme à nouveau.";

/// Le dossier `d` contient-il exactement les fichiers `v`, chacun de sa taille et de son empreinte ?
fn dossier_vaut(d: &Path, v: &[EmpreinteFichier]) -> bool {
    if v.is_empty() || !d.is_dir() || crate::garde::est_un_lien(d) {
        return false;
    }
    let Ok(noms) = noms_du_dossier(d) else { return false };
    // Un provisoire de Frogtend laissé par une coupure pendant une copie ne compte pas.
    let noms = noms.iter().filter(|n| !n.strip_suffix(".frogtend-tmp").is_some_and(fichier_cible_sur)).count();
    noms == v.len()
        && v.iter().all(|e| {
            let p = d.join(&e.fichier);
            std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file() && m.len() == e.taille) && !crate::garde::est_un_lien(&p) && crate::sauvegarde::empreinte(&p).ok().as_deref() == Some(e.sha256.as_str())
        })
}

/// Les trois dossiers d'originaux d'une langue : (actuels, `.anciens`, `.nouveaux`).
fn dossiers_originaux(jeu: &Path, ligne: &LigneKh, langue: &str) -> Resultat<(PathBuf, PathBuf, PathBuf)> {
    let code = code_langue(langue).ok_or_else(|| Erreur::Refus(LIGNE_ILLISIBLE.into()))?;
    let actuel = dossier_originaux(jeu, &ligne.sous_jeu, langue)?;
    let parent = actuel.parent().ok_or_else(|| Erreur::Refus(LIGNE_ILLISIBLE.into()))?.to_path_buf();
    let (anciens, nouveaux) = (parent.join(format!("{code}.anciens")), parent.join(format!("{code}.nouveaux")));
    if [&anciens, &nouveaux].iter().any(|d| crate::garde::lien_entre(jeu, d) || crate::garde::est_un_lien(d)) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    Ok((actuel, anciens, nouveaux))
}

/// Remet en ordre les dossiers d'originaux après une coupure pendant un renouvellement, d'après les EMPREINTES de la
/// ligne : les originaux notés sont ceux du dossier qui les vaut (`originaux/<code>` ou `.anciens`), `.anciens` n'est
/// gardé que s'il vaut `ligne.anciens`. Rien n'est jamais effacé : ce qui ne vaut aucune empreinte notée est DÉPLACÉ
/// dans `restes/`. Aucun dossier ne vaut les originaux notés : refus, rien n'est touché. Rend `true` si un dossier a
/// bougé.
pub fn reparer_originaux(jeu: &Path, ligne: &mut LigneKh) -> Resultat<bool> {
    let Some(langue) = ligne.langue.clone() else { return Ok(false) };
    if ligne.originaux.is_empty() {
        return Ok(false);
    }
    let (actuel, anciens, nouveaux) = dossiers_originaux(jeu, ligne, &langue)?;
    let instant = maintenant_s();
    let existe = |d: &Path| std::fs::symlink_metadata(d).is_ok();
    let mut bouge = false;
    if !dossier_vaut(&actuel, &ligne.originaux) {
        if !dossier_vaut(&anciens, &ligne.originaux) {
            return Err(Erreur::Refus(ORIGINAL_ABIME.into()));
        }
        // Coupure entre l'échange des dossiers et l'écriture de la ligne : les originaux notés sont dans `.anciens`.
        if existe(&actuel) {
            deplacer_dans_restes(jeu, &ligne.sous_jeu, instant, &actuel)?;
        }
        std::fs::rename(&anciens, &actuel)?;
        ligne.anciens.clear();
        ecrire_ligne(jeu, ligne)?;
        bouge = true;
    }
    if existe(&anciens) && !dossier_vaut(&anciens, &ligne.anciens) {
        deplacer_dans_restes(jeu, &ligne.sous_jeu, instant, &anciens)?;
        bouge = true;
    }
    if !ligne.anciens.is_empty() && !existe(&anciens) {
        ligne.anciens.clear();
        ecrire_ligne(jeu, ligne)?;
        bouge = true;
    }
    if existe(&nouveaux) {
        deplacer_dans_restes(jeu, &ligne.sous_jeu, instant, &nouveaux)?;
        bouge = true;
    }
    Ok(bouge)
}

/// Après une remise RÉUSSIE sur la version actuelle (les cibles valent les originaux notés) : les originaux de la
/// version précédente ne servent plus. Chaque fichier qui vaut encore son empreinte notée est retiré ; tout autre est
/// déplacé dans `restes/`.
fn retirer_anciens(jeu: &Path, ligne: &mut LigneKh) -> Resultat<()> {
    let Some(langue) = ligne.langue.clone() else { return Ok(()) };
    let (_, anciens, _) = dossiers_originaux(jeu, ligne, &langue)?;
    if let Ok(noms) = noms_du_dossier(&anciens) {
        for n in noms {
            let p = anciens.join(&n);
            let note = ligne.anciens.iter().find(|e| e.fichier.eq_ignore_ascii_case(&n));
            let vaut = note.is_some_and(|e| std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_file()) && crate::sauvegarde::empreinte(&p).ok().as_deref() == Some(e.sha256.as_str()));
            if vaut {
                std::fs::remove_file(&p)?;
            } else {
                deplacer_dans_restes(jeu, &ligne.sous_jeu, maintenant_s(), &p)?;
            }
        }
        std::fs::remove_dir(&anciens)?;
    }
    ligne.anciens.clear();
    ecrire_ligne(jeu, ligne)
}

/// Après une mise à jour du jeu ([`EtatOriginaux::VersionChangee`]) et une NOUVELLE confirmation d'intégrité (moins
/// de 6 heures) pour la version vue : de nouveaux originaux (ceux déjà gardés et ceux des `cibles`) sont copiés et
/// vérifiés dans `<code>.nouveaux/`. Une cible qui vaut encore son empreinte « après » (toujours patchée) : refus. Une
/// cible qui vaut l'ancien original (la mise à jour ne l'a pas touchée) : l'ancien est repris tel quel. Ensuite
/// seulement, l'échange : les anciens originaux passent dans `<code>.anciens/`, GARDÉS jusqu'à la première remise
/// réussie sur la nouvelle version ; la ligne est réécrite (cibles d'origine : la ligne est à rejouer).
pub fn renouveler_originaux(jeu: &Path, ligne: &mut LigneKh, cibles: &[String], vu: &VersionJeu) -> Resultat<()> {
    renouveler_originaux_a(jeu, ligne, cibles, vu, maintenant_s())
}

/// [`renouveler_originaux`] à l'instant `maintenant` (secondes ; injecté dans les tests).
pub fn renouveler_originaux_a(jeu: &Path, ligne: &mut LigneKh, cibles: &[String], vu: &VersionJeu, maintenant: u64) -> Resultat<()> {
    if ligne.en_cours.is_some() || lire_etat(jeu, &ligne.sous_jeu).is_some() {
        return Err(Erreur::Refus(GESTE_A_REPRENDRE.into()));
    }
    // Un renouvellement interrompu est d'abord remis en ordre (empreintes de la ligne).
    reparer_originaux(jeu, ligne)?;
    if etat_originaux_a(ligne, cibles, vu, maintenant) != EtatOriginaux::VersionChangee {
        return Err(Erreur::Refus("Les fichiers d'origine gardés sont déjà ceux de cette version du jeu : rien n'est renouvelé.".into()));
    }
    if !matches!(&ligne.integrite, Some(i) if i.buildid == vu.buildid && integrite_fraiche(i, maintenant)) {
        return Err(Erreur::Refus(INTEGRITE_A_VERIFIER.into()));
    }
    let langue = ligne.langue.clone().ok_or_else(|| Erreur::Refus(ORIGINAL_ABIME.into()))?;
    let mut fichiers: Vec<String> = ligne.originaux.iter().map(|o| o.fichier.clone()).collect();
    for f in fichiers_de(cibles) {
        if !fichiers.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
            fichiers.push(f);
        }
    }
    let tailles = mesurer_fichiers(jeu, &langue, &fichiers)?;
    verifier_backup(jeu, &langue, &cibles_des_fichiers(&fichiers))?;
    let total: u64 = tailles.iter().map(|(_, t)| *t).sum();
    if total > ORIGINAUX_MAX_OCTETS {
        return Err(Erreur::Refus(TROP_A_GARDER.into()));
    }
    verifier_originaux_connus(jeu, ligne)?;
    verifier_place(jeu, total)?;
    let (actuel, anciens, nouveaux) = dossiers_originaux(jeu, ligne, &langue)?;
    std::fs::create_dir_all(&nouveaux)?;
    let source = dossier_langue(jeu, &langue);
    let mut neufs = Vec::with_capacity(fichiers.len());
    for f in &fichiers {
        let dans_le_jeu = source.join(f);
        let sha_actuel = crate::sauvegarde::empreinte(&dans_le_jeu)?;
        if ligne.apres.iter().any(|a| a.fichier.eq_ignore_ascii_case(f) && a.sha256 == sha_actuel) {
            return Err(Erreur::Refus(CIBLE_ENCORE_PATCHEE.into()));
        }
        let ancien = ligne.originaux.iter().find(|o| o.fichier.eq_ignore_ascii_case(f) && o.sha256 == sha_actuel);
        let (sha256, taille) = match ancien {
            // La mise à jour n'a pas touché ce fichier : l'ancien original, repris tel quel (vérifié).
            Some(o) => copier_verifie(&actuel.join(&o.fichier), &nouveaux.join(f), Some(&o.sha256), Ecrasement::Jamais)?,
            None => copier_verifie(&dans_le_jeu, &nouveaux.join(f), Some(&sha_actuel), Ecrasement::Jamais)?,
        };
        neufs.push(EmpreinteFichier { fichier: f.clone(), taille, sha256 });
    }
    // Toutes les copies sont vérifiées : l'échange, puis la ligne ; un échec remet tout à sa place.
    let mut l = ligne.clone();
    if ligne.anciens.is_empty() {
        std::fs::rename(&actuel, &anciens)?;
        l.anciens = ligne.originaux.clone();
    } else {
        // Les plus anciens originaux (pas encore confirmés par une remise) restent dans `.anciens` ; les actuels, jamais
        // confirmés non plus, sont déplacés dans `restes/` (jamais effacés).
        deplacer_dans_restes(jeu, &ligne.sous_jeu, maintenant, &actuel)?;
    }
    if let Err(e) = std::fs::rename(&nouveaux, &actuel) {
        let _ = reparer_originaux(jeu, ligne);
        return Err(e.into());
    }
    l.originaux = neufs;
    l.steam_buildid = vu.buildid.clone();
    l.version_exe = vu.version_exe.clone();
    l.apres.clear();
    l.a_rejouer = !l.patchs.is_empty();
    l.integrite = None;
    if let Err(e) = ecrire_ligne(jeu, &l) {
        let _ = reparer_originaux(jeu, ligne);
        return Err(e);
    }
    *ligne = l;
    Ok(())
}

/// Les cibles (noms sans extension) de ces fichiers.
fn cibles_des_fichiers(fichiers: &[String]) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    for f in fichiers {
        let n = f.strip_suffix(".pkg").or_else(|| f.strip_suffix(".hed")).unwrap_or(f).to_string();
        if !c.contains(&n) {
            c.push(n);
        }
    }
    c
}

// ---------------------------------------------------------------------------------------------------------------
// Le relevé de `Image/<langue>` (pour l'étape 2) : avant et après un appel, aucun `.pkg`/`.hed` hors des cibles ne doit
// avoir changé.
// ---------------------------------------------------------------------------------------------------------------

/// Au plus ce nombre de noms relevés dans un dossier (la collection compte quelques dizaines de `.pkg`).
pub const RELEVE_MAX: usize = 10_000;

/// Un fichier hors des cibles a changé pendant l'appel.
pub const FICHIER_HORS_CIBLES: &str = "Un fichier du jeu que ce patch ne devait pas toucher a changé : Frogtend s'arrête. Vérifie l'intégrité des fichiers du jeu dans Steam.";

/// Taille et date de modification (nanosecondes) de chaque `.pkg`/`.hed` de `Image/<langue>` (nom en minuscules).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Releve {
    pub fichiers: std::collections::BTreeMap<String, (u64, u128)>,
}

/// Relève les `.pkg`/`.hed` de `Image/<langue>` (dossier illisible, lien, trop de fichiers : refus).
pub fn relever(jeu: &Path, langue: &str) -> Resultat<Releve> {
    let d = dossier_langue(jeu, langue);
    if !LANGUES.contains(&langue) || crate::garde::lien_entre(jeu, &d) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    let mut r = Releve::default();
    for e in std::fs::read_dir(&d)? {
        let e = e?;
        let nom = e.file_name().to_string_lossy().to_ascii_lowercase();
        if !(nom.ends_with(".pkg") || nom.ends_with(".hed")) {
            continue;
        }
        let m = std::fs::symlink_metadata(e.path())?;
        let date = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|x| x.as_nanos()).unwrap_or(0);
        r.fichiers.insert(nom, (m.len(), date));
        if r.fichiers.len() > RELEVE_MAX {
            return Err(Erreur::Refus(FICHIER_HORS_CIBLES.into()));
        }
    }
    Ok(r)
}

/// Compare deux relevés : tout `.pkg`/`.hed` apparu, disparu ou changé (taille, date) qui n'est pas un fichier d'une
/// cible fait refuser. Les sorties `<cible>_<horodate>` de l'outil ne sont pas des cibles : elles comptent aussi.
pub fn comparer_releves(avant: &Releve, apres: &Releve, cibles: &[String]) -> Resultat<()> {
    let permis: Vec<String> = fichiers_de(cibles).iter().map(|f| f.to_ascii_lowercase()).collect();
    let noms: std::collections::BTreeSet<&String> = avant.fichiers.keys().chain(apres.fichiers.keys()).collect();
    for n in noms {
        if avant.fichiers.get(n) != apres.fichiers.get(n) && !permis.contains(n) {
            return Err(Erreur::Refus(FICHIER_HORS_CIBLES.into()));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// 4 et 6. La remise des cibles depuis l'original, la marque et la reprise après une coupure.
// ---------------------------------------------------------------------------------------------------------------

/// La preuve que les parties de CE jeu ont été mises à l'abri juste avant (8). Seul constructeur :
/// [`AbriFait::faire`], qui fait l'abri lui-même ; consommée par la remise ou la reprise (une preuve, un geste).
#[derive(Debug)]
pub struct AbriFait {
    jeu_id: i64,
}

/// La preuve d'abri donnée est celle d'un autre jeu.
pub const ABRI_AUTRE_JEU: &str = "Les parties de ce jeu n'ont pas été mises à l'abri juste avant : rien n'est remis.";

/// Un geste interrompu doit être repris d'abord.
pub const GESTE_A_REPRENDRE: &str = "Un geste interrompu sur les patchs de ce jeu doit d'abord être repris : rien n'est fait.";

/// La version du jeu est inconnue (ni buildid ni version de l'exe) : la reprise forcée ne peut rien prouver.
pub const VERSION_INCONNUE: &str = "Frogtend ne connaît pas la version de ce jeu : il ne remet pas ses fichiers d'origine à l'aveugle. Rien n'est fait. Vérifie l'intégrité des fichiers du jeu dans Steam.";

impl AbriFait {
    /// Met à l'abri les parties du jeu `jeu_id` (`abriter_tout_avant_mod` : dossier du jeu ou nuage Steam, puis les
    /// parties hors du jeu ; « continuer sans abri » si la personne l'a choisi), puis rend la preuve. Un abri qui
    /// échoue ne donne pas de preuve : rien n'est remis.
    pub async fn faire(noyau: &crate::noyau::Noyau, jeu_id: i64, steam: bool) -> Resultat<Self> {
        crate::commandes::abriter_tout_avant_mod(noyau, jeu_id, steam).await?;
        Ok(AbriFait { jeu_id })
    }

    /// Le jeu dont les parties sont à l'abri.
    pub fn jeu_id(&self) -> i64 {
        self.jeu_id
    }

    /// Tests seulement : une preuve sans abri réel.
    #[cfg(test)]
    pub fn pour_test(jeu_id: i64) -> Self {
        AbriFait { jeu_id }
    }
}

/// Un geste sur les fichiers du jeu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Geste {
    /// Remise des cibles depuis l'original.
    Remise,
    /// Appel de KHPCPatchManager (étape 2).
    Appel,
}

/// L'état d'un geste en cours, écrit AVANT lui (`en_cours.json` du sous-jeu).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EtatGeste {
    pub geste: Geste,
    /// L'instant de la marque (secondes depuis 1970) : seuls les restes datés après elle sont retirés.
    pub debut_s: u64,
    pub langue: String,
    pub cibles: Vec<String>,
    /// `Image/<langue>/backup/` existait-il avant le geste ? (Jamais retiré s'il existait.)
    pub backup_existait: bool,
    /// Les noms présents dans `Image/<langue>/` avant le geste : la reprise ne retire jamais l'un d'eux.
    pub noms_avant: Vec<String>,
    /// Les noms présents dans `Image/<langue>/backup/` avant le geste (rien n'y est jamais retiré).
    pub noms_backup_avant: Vec<String>,
}

/// Borne basse d'une marque (01/01/2026) : un état plus ancien est trafiqué.
const DEBUT_MIN_S: u64 = 1_767_225_600;

fn maintenant_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn nom_releve_sur(n: &str) -> bool {
    (1..=255).contains(&n.chars().count()) && !n.contains(['/', '\\']) && !n.chars().any(char::is_control)
}

fn etat_sain(e: &EtatGeste) -> bool {
    LANGUES.contains(&e.langue.as_str())
        && (1..=CIBLES_MAX).contains(&e.cibles.len())
        && e.cibles.iter().all(|c| cible_sure(c))
        && e.debut_s >= DEBUT_MIN_S
        && e.debut_s <= maintenant_s().saturating_add(60)
        && e.noms_avant.len() <= RELEVE_MAX
        && e.noms_backup_avant.len() <= RELEVE_MAX
        && e.noms_avant.iter().chain(&e.noms_backup_avant).all(|n| nom_releve_sur(n))
        && (e.backup_existait || e.noms_backup_avant.is_empty())
}

/// Les noms d'un dossier (absent : aucun ; illisible ou trop grand : refus).
fn noms_du_dossier(d: &Path) -> Resultat<Vec<String>> {
    let l = match std::fs::read_dir(d) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut r = Vec::new();
    for e in l {
        r.push(e?.file_name().to_string_lossy().into_owned());
        if r.len() > RELEVE_MAX {
            return Err(Erreur::Refus(FICHIER_HORS_CIBLES.into()));
        }
    }
    Ok(r)
}

/// L'état d'un geste à écrire avant lui : l'instant, et les noms présents dans `Image/<langue>/` et dans `backup/`.
pub fn etat_avant_geste(jeu: &Path, geste: Geste, langue: &str, cibles: &[String]) -> Resultat<EtatGeste> {
    let image = dossier_langue(jeu, langue);
    if !LANGUES.contains(&langue) || crate::garde::lien_entre(jeu, &image) {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    let backup = image.join("backup");
    let backup_existait = std::fs::symlink_metadata(&backup).is_ok();
    Ok(EtatGeste { geste, debut_s: maintenant_s(), langue: langue.into(), cibles: cibles.to_vec(), backup_existait, noms_avant: noms_du_dossier(&image)?, noms_backup_avant: if backup_existait { noms_du_dossier(&backup)? } else { Vec::new() } })
}

/// Le point d'appel de l'étape 2 (avant de lancer KHPCPatchManager) : les originaux de toutes les cibles sont gardés
/// pour la version vue (sinon refus), aucun geste en attente, `backup/` sans fichier d'une cible ; rend l'état du geste
/// `Appel` à écrire par [`ecrire_marque`] juste avant le lancement.
pub fn preparer_appel(jeu: &Path, ligne: &LigneKh, cibles: &[String], vu: &VersionJeu) -> Resultat<EtatGeste> {
    if ligne.en_cours.is_some() || lire_etat(jeu, &ligne.sous_jeu).is_some() {
        return Err(Erreur::Refus(GESTE_A_REPRENDRE.into()));
    }
    match etat_originaux(ligne, cibles, vu) {
        EtatOriginaux::Gardes => {}
        EtatOriginaux::VersionChangee => return Err(Erreur::Refus(VERSION_CHANGEE.into())),
        _ => return Err(Erreur::Refus(INTEGRITE_A_VERIFIER.into())),
    }
    let langue = ligne.langue.clone().ok_or_else(|| Erreur::Refus(ORIGINAL_ABIME.into()))?;
    verifier_backup(jeu, &langue, cibles)?;
    etat_avant_geste(jeu, Geste::Appel, &langue, cibles)
}

fn fichier_etat(jeu: &Path, sous_jeu: &str) -> Resultat<PathBuf> {
    Ok(dossier_sous_jeu(jeu, sous_jeu)?.join("en_cours.json"))
}

/// Écrit la MARQUE d'un geste, AVANT lui : l'état (`en_cours.json`) puis la ligne (`en_cours`). Une écriture qui
/// échoue : rien n'est fait ensuite.
pub fn ecrire_marque(jeu: &Path, ligne: &mut LigneKh, etat: &EtatGeste) -> Resultat<()> {
    if !etat_sain(etat) {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    let f = fichier_etat(jeu, &ligne.sous_jeu)?;
    std::fs::create_dir_all(f.parent().ok_or_else(|| Erreur::Refus(LIGNE_ILLISIBLE.into()))?)?;
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(etat).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    ligne.en_cours = Some(etat.geste);
    ecrire_ligne(jeu, ligne)
}

/// Relit l'état d'un geste en cours (absent, illisible ou douteux : `None`).
pub fn lire_etat(jeu: &Path, sous_jeu: &str) -> Option<EtatGeste> {
    let f = fichier_etat(jeu, sous_jeu).ok()?;
    if std::fs::metadata(&f).ok()?.len() > 4 * 1024 * 1024 {
        return None;
    }
    let e: EtatGeste = serde_json::from_slice(&std::fs::read(f).ok()?).ok()?;
    etat_sain(&e).then_some(e)
}

/// Retire la marque (geste fini) : la ligne d'abord, puis l'état.
pub fn effacer_marque(jeu: &Path, ligne: &mut LigneKh) -> Resultat<()> {
    ligne.en_cours = None;
    ecrire_ligne(jeu, ligne)?;
    let f = fichier_etat(jeu, &ligne.sous_jeu)?;
    match std::fs::remove_file(f) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Le jeu a-t-il changé de version depuis la copie des originaux ? (Une version de l'exe inconnue d'un côté ne compte
/// pas ; le buildid, oui.)
fn version_changee(ligne: &LigneKh, vu: &VersionJeu) -> bool {
    let exe = matches!((&ligne.version_exe, &vu.version_exe), (Some(a), Some(b)) if a != b);
    ligne.steam_buildid != vu.buildid || exe
}

/// Ce qu'une remise va faire, calculé SANS rien écrire.
struct Remise {
    langue: String,
    /// (original gardé, cible dans le jeu, empreinte attendue).
    a_remettre: Vec<(PathBuf, PathBuf, String)>,
}

/// Prépare une remise : version inchangée, chaque cible = son empreinte « après » ou l'original (sauf `forcee` : la
/// reprise après une coupure pendant un geste de Frogtend, qui exige une version CONNUE), chaque original gardé
/// revérifié par empreinte JUSTE avant.
fn preparer_remise(jeu: &Path, ligne: &LigneKh, vu: &VersionJeu, forcee: bool) -> Resultat<Remise> {
    if forcee && ((ligne.steam_buildid.is_none() && ligne.version_exe.is_none()) || (vu.buildid.is_none() && vu.version_exe.is_none())) {
        return Err(Erreur::Refus(VERSION_INCONNUE.into()));
    }
    if version_changee(ligne, vu) {
        return Err(Erreur::Refus(VERSION_CHANGEE.into()));
    }
    let langue = ligne.langue.clone().ok_or_else(|| Erreur::Refus(ORIGINAL_ABIME.into()))?;
    if ligne.originaux.is_empty() {
        return Err(Erreur::Refus(ORIGINAL_ABIME.into()));
    }
    let image = dossier_langue(jeu, &langue);
    let originaux = dossier_originaux(jeu, &ligne.sous_jeu, &langue)?;
    if crate::garde::lien_entre(jeu, &image) || !image.is_dir() {
        return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
    }
    let mut a_remettre = Vec::new();
    for o in &ligne.originaux {
        let cible = image.join(&o.fichier);
        if crate::garde::est_un_lien(&cible) {
            return Err(Erreur::Refus(LIEN_DANS_LE_JEU.into()));
        }
        let actuelle = if std::fs::symlink_metadata(&cible).is_ok_and(|m| m.is_file()) { Some(crate::sauvegarde::empreinte(&cible)?) } else { None };
        if actuelle.as_deref() == Some(o.sha256.as_str()) {
            continue; // déjà l'original
        }
        if !forcee {
            let apres = ligne.apres.iter().find(|a| a.fichier.eq_ignore_ascii_case(&o.fichier)).map(|a| a.sha256.as_str());
            if actuelle.is_none() || actuelle.as_deref() != apres {
                return Err(Erreur::Refus(CIBLE_CHANGEE.into()));
            }
        } else if std::fs::symlink_metadata(&cible).is_ok_and(|m| !m.is_file()) {
            // Un dossier à la place d'une cible : jamais retiré.
            return Err(Erreur::Refus(CIBLE_CHANGEE.into()));
        }
        let copie = originaux.join(&o.fichier);
        let ok = std::fs::symlink_metadata(&copie).is_ok_and(|m| m.is_file() && m.len() == o.taille) && !crate::garde::est_un_lien(&copie) && crate::sauvegarde::empreinte(&copie).ok().as_deref() == Some(o.sha256.as_str());
        if !ok {
            return Err(Erreur::Refus(ORIGINAL_ABIME.into()));
        }
        a_remettre.push((copie, cible, o.sha256.clone()));
    }
    Ok(Remise { langue, a_remettre })
}

/// Remet chaque cible ; l'empreinte de l'original est contrôlée AVANT le renommage (jamais un fichier faux à sa place).
fn faire_remise(r: &Remise) -> Resultat<usize> {
    for (copie, cible, sha) in &r.a_remettre {
        copier_verifie(copie, cible, Some(sha), Ecrasement::Permis)?;
    }
    Ok(r.a_remettre.len())
}

/// Les cibles de la ligne (noms sans extension), d'après ses originaux.
fn cibles_de(ligne: &LigneKh) -> Vec<String> {
    cibles_des_fichiers(&ligne.originaux.iter().map(|o| o.fichier.clone()).collect::<Vec<_>>())
}

/// Remet les cibles du jeu `jeu_id` depuis l'original gardé (avant de rejouer la ligne, ou pour retirer le dernier
/// patch), avec la preuve d'abri de CE jeu (consommée). Tout est vérifié AVANT le premier geste (version, empreintes
/// « après », originaux), puis la marque est écrite, puis chaque cible est remise (fichier provisoire, empreinte, puis
/// renommage). Rend le nombre de fichiers remis.
pub fn remettre_cibles(jeu: &Path, jeu_id: i64, ligne: &mut LigneKh, vu: &VersionJeu, abri: AbriFait) -> Resultat<usize> {
    if abri.jeu_id != jeu_id {
        return Err(Erreur::Refus(ABRI_AUTRE_JEU.into()));
    }
    if ligne.en_cours.is_some() || lire_etat(jeu, &ligne.sous_jeu).is_some() {
        return Err(Erreur::Refus(GESTE_A_REPRENDRE.into()));
    }
    reparer_originaux(jeu, ligne)?;
    let r = preparer_remise(jeu, ligne, vu, false)?;
    let etat = etat_avant_geste(jeu, Geste::Remise, &r.langue, &cibles_de(ligne))?;
    ecrire_marque(jeu, ligne, &etat)?;
    // Une remise qui échoue au milieu garde sa marque : la reprise la finira (depuis l'original vérifié).
    let n = faire_remise(&r)?;
    ligne.apres.clear();
    ligne.a_rejouer = !ligne.patchs.is_empty();
    effacer_marque(jeu, ligne)?;
    // La première remise réussie sur cette version prouve les nouveaux originaux : les anciens ne servent plus.
    if !ligne.anciens.is_empty() {
        retirer_anciens(jeu, ligne)?;
    }
    Ok(n)
}

/// Le bilan d'une reprise.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Reprise {
    /// Un geste interrompu a été trouvé.
    pub interrompu: bool,
    /// Fichiers remis depuis l'original.
    pub remis: usize,
    /// Restes de KHPCPatchManager (ou provisoires de Frogtend) retirés.
    pub retires: usize,
    /// Restes laissés (déjà là avant la marque, pas datés après elle, ou marque sans état).
    pub laisses: usize,
}

/// `<cible>_<horodate>.pkg|.hed` (la sortie de KHPCPatchManager avant son renommage) : l'horodate n'est faite que de
/// chiffres, `-` et `_`, avec au moins 6 chiffres.
fn reste_de_l_outil(nom: &str, cibles: &[String]) -> bool {
    let bas = nom.to_ascii_lowercase();
    let Some(sans) = bas.strip_suffix(".pkg").or_else(|| bas.strip_suffix(".hed")) else { return false };
    cibles.iter().any(|c| {
        sans.strip_prefix(&format!("{}_", c.to_ascii_lowercase())).is_some_and(|h| (1..=40).contains(&h.len()) && h.bytes().all(|b| b.is_ascii_digit() || b == b'-' || b == b'_') && h.bytes().filter(u8::is_ascii_digit).count() >= 6)
    })
}

/// Un provisoire de Frogtend pour une cible (`<cible>.pkg.frogtend-tmp`).
fn provisoire_de_frogtend(nom: &str, cibles: &[String]) -> bool {
    let bas = nom.to_ascii_lowercase();
    bas.strip_suffix(".frogtend-tmp").is_some_and(|f| fichiers_de(cibles).iter().any(|c| c.eq_ignore_ascii_case(f)))
}

fn date_s(t: std::io::Result<std::time::SystemTime>) -> Option<u64> {
    t.ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// Retire du dossier du jeu les restes d'un geste interrompu, en les DÉPLAÇANT dans `restes/` (jamais effacés) :
/// - dans `Image/<langue>/` : un nom NOUVEAU (absent des noms relevés avant le geste) ET de la forme
///   `<cible>_<horodate>.*` (ou un provisoire de Frogtend d'une cible) ET daté après la marque ;
/// - dans `backup/` : ce que KHPCPatchManager y a mis pendant NOTRE appel — un nom absent de ceux relevés avant, daté
///   après la marque, qui commence par une cible. Un fichier présent avant la marque reste (et bloque toujours) ;
/// - `backup/` lui-même, seulement s'il n'existait pas avant, s'il est daté après la marque ET vide.
///
/// Rend (retirés, laissés).
pub fn nettoyer_restes(jeu: &Path, sous_jeu: &str, etat: &EtatGeste) -> (usize, usize) {
    let image = dossier_langue(jeu, &etat.langue);
    if crate::garde::lien_entre(jeu, &image) {
        return (0, 0);
    }
    let (mut retires, mut laisses) = (0, 0);
    let mut deplacer = |p: &Path, m: &std::fs::Metadata, nouveau: bool| {
        let apres_marque = date_s(m.modified()).is_some_and(|d| d >= etat.debut_s);
        if nouveau && m.is_file() && !crate::garde::est_un_lien(p) && apres_marque && deplacer_dans_restes(jeu, sous_jeu, etat.debut_s, p).is_ok() {
            retires += 1;
        } else {
            laisses += 1;
        }
    };
    if let Ok(l) = std::fs::read_dir(&image) {
        for e in l.flatten() {
            let nom = e.file_name().to_string_lossy().into_owned();
            if !(reste_de_l_outil(&nom, &etat.cibles) || provisoire_de_frogtend(&nom, &etat.cibles)) {
                continue;
            }
            let nouveau = !etat.noms_avant.iter().any(|n| n.eq_ignore_ascii_case(&nom));
            let p = e.path();
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            deplacer(&p, &m, nouveau);
        }
    }
    let backup = image.join("backup");
    if !crate::garde::est_un_lien(&backup) {
        if let Ok(l) = std::fs::read_dir(&backup) {
            for e in l.flatten() {
                let nom = e.file_name().to_string_lossy().to_ascii_lowercase();
                if !etat.cibles.iter().any(|c| nom.starts_with(&c.to_ascii_lowercase())) {
                    continue;
                }
                let nouveau = !etat.noms_backup_avant.iter().any(|n| n.eq_ignore_ascii_case(&nom));
                let p = e.path();
                let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
                deplacer(&p, &m, nouveau);
            }
        }
    }
    if let Ok(m) = std::fs::symlink_metadata(&backup) {
        let date = date_s(m.created()).or_else(|| date_s(m.modified()));
        let vide = std::fs::read_dir(&backup).is_ok_and(|mut l| l.next().is_none());
        let a_nous = !etat.backup_existait && m.is_dir() && !crate::garde::est_un_lien(&backup) && date.is_some_and(|d| d >= etat.debut_s);
        if a_nous && vide && std::fs::remove_dir(&backup).is_ok() {
            retires += 1;
        } else if !etat.backup_existait {
            laisses += 1;
        }
    }
    (retires, laisses)
}

/// Au démarrage (ou avant tout geste) : un geste interrompu (marque dans la ligne, ou état écrit) ? Avec la preuve
/// d'abri de CE jeu (consommée), les cibles sont remises depuis l'original VÉRIFIÉ (quelle que soit leur empreinte :
/// l'outil a pu les laisser à moitié), puis les restes nouveaux datés après la marque sont retirés, puis la marque.
/// Version inconnue ou changée, original abîmé : refus, la marque reste (rien n'est perdu). Sans état lisible :
/// remise faite, aucun reste retiré.
pub fn reprendre_apres_coupure(jeu: &Path, jeu_id: i64, ligne: &mut LigneKh, vu: &VersionJeu, abri: AbriFait) -> Resultat<Reprise> {
    let etat = lire_etat(jeu, &ligne.sous_jeu);
    if ligne.en_cours.is_none() && etat.is_none() {
        return Ok(Reprise::default());
    }
    if abri.jeu_id != jeu_id {
        return Err(Erreur::Refus(ABRI_AUTRE_JEU.into()));
    }
    let mut bilan = Reprise { interrompu: true, ..Default::default() };
    if !ligne.originaux.is_empty() {
        reparer_originaux(jeu, ligne)?;
        let r = preparer_remise(jeu, ligne, vu, true)?;
        bilan.remis = faire_remise(&r)?;
    }
    if let Some(e) = &etat {
        let (r, l) = nettoyer_restes(jeu, &ligne.sous_jeu, e);
        bilan.retires = r;
        bilan.laisses = l;
    }
    ligne.apres.clear();
    ligne.a_rejouer = !ligne.patchs.is_empty();
    effacer_marque(jeu, ligne)?;
    Ok(bilan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ML1: &str = "06bc9a0f9e9c331c";
    const ML2: &str = "1111111111111111";
    const ML3: &str = "aaaaaaaaaaaaaaaa";

    fn sha(c: char) -> String {
        c.to_string().repeat(64)
    }

    /// Le plan RÉEL de Firehouse 4.158.1 (Texture_HD_KH2), une fois khpcpatchmanager ouvert.
    fn plan_ouvert() -> Value {
        serde_json::from_str(include_str!("../fixtures/nexus179/plan-patch-kh2-ouvert-89238d08e12a3c09.json")).unwrap()
    }

    /// Son action `patcher_collection`, telle quelle.
    fn action() -> Value {
        plan_ouvert()["actions"].as_array().unwrap().iter().find(|a| a["action"] == "patcher_collection").unwrap().clone()
    }

    fn refuse(v: &Value) -> bool {
        matches!(PatcherCollection::depuis(v), Err(Erreur::Refus(_)))
    }

    #[test]
    fn patcher_collection_la_forme_reelle_est_lue() {
        let p = PatcherCollection::depuis(&action()).unwrap();
        assert_eq!(p.sous_jeu, "kingdomhearts2finalmix");
        assert_eq!(p.cibles, ["kh2_first", "kh2_second", "kh2_fifth", "kh2_sixth"]);
        assert_eq!(
            p.patch,
            PatchServi {
                mod_local: "89238d08e12a3c09".into(),
                rang: 1,
                depuis: "/api/jeux/v1/nexus/local/89238d08e12a3c09/archive".into(),
                taille_octets: 5_428_061_294,
                sha256: "05ac3c8cd40006aa32561fff60a92d803d1cb811b1420ffe7b18ea671fcdcd2d".into()
            }
        );
        assert_eq!(p.choix, ["Image/en", "Image/dt"]);
        assert_eq!(p.delai_max_s, 1800);
        assert_eq!(p.echecs.len(), 4);
        // Le plan fermé d'aujourd'hui (`refuse`) n'a aucune action.
        let ferme: Value = serde_json::from_str(include_str!("../fixtures/nexus179/plan-patch-kh2-ferme-89238d08e12a3c09.json")).unwrap();
        assert_eq!(ferme["etat"], "refuse");
        assert!(ferme.get("actions").is_none());
        // Les quatre sous-jeux et leur extension.
        for (e, s) in EXTENSIONS {
            let mut a = action();
            a["extension"] = json!(e);
            a["sous_jeu"] = json!(s);
            assert!(PatcherCollection::depuis(&a).is_ok(), "{e}");
        }
    }

    #[test]
    fn patcher_collection_un_champ_inconnu_ou_manquant_fait_refuser() {
        let mut a = action();
        a["place"] = json!({"patchs_o": 1});
        assert!(refuse(&a), "champ inconnu");
        for k in ["cle", "sous_jeu", "extension", "cibles", "patch", "dossier_image", "arguments_fixes", "question", "succes", "echecs", "delai_max_s"] {
            let mut a = action();
            a.as_object_mut().unwrap().remove(k);
            assert!(refuse(&a), "manque {k}");
        }
        // Dans `patch` aussi : chaque clé exigée, aucune en plus (la `taille` de F.3 n'est pas servie).
        for k in ["mod_local", "rang", "depuis", "taille_octets", "sha256"] {
            let mut a = action();
            a["patch"].as_object_mut().unwrap().remove(k);
            assert!(refuse(&a), "patch sans {k}");
        }
        let mut a = action();
        a["patch"]["taille"] = json!(1);
        assert!(refuse(&a));
        // `depuis` : EXACTEMENT la route de l'archive de CE mod local.
        for d in [
            "/api/jeux/v1/x",
            "/api/jeux/v1/nexus/local/1111111111111111/archive",
            "/api/jeux/v1/nexus/local/89238d08e12a3c09/archive?x=1",
            "/api/jeux/v1/nexus/local/89238d08e12a3c09/archive/",
            "https://jeux.hikari-no-sekai.fr/api/jeux/v1/nexus/local/89238d08e12a3c09/archive",
            "/api/jeux/v1/nexus/local/../89238d08e12a3c09/archive",
        ] {
            let mut a = action();
            a["patch"]["depuis"] = json!(d);
            assert!(refuse(&a), "{d}");
        }
        // Dans `dossier_image` aussi.
        let mut a = action();
        a["dossier_image"]["chemin"] = json!("");
        assert!(refuse(&a));
        // L'ancienne forme `patchs: [...]`.
        let mut a = action();
        let p = a.as_object_mut().unwrap().remove("patch").unwrap();
        a["patchs"] = json!([p]);
        assert!(refuse(&a));
    }

    #[test]
    fn patcher_collection_extension_et_sous_jeu_coherents() {
        let mut a = action();
        a["extension"] = json!(".kh1pcpatch");
        assert!(refuse(&a), "extension d'un autre sous-jeu");
        let mut a = action();
        a["extension"] = json!(".dddpcpatch");
        a["sous_jeu"] = json!("kingdomhearts3d");
        assert!(refuse(&a), "hors liste");
        let mut a = action();
        a["extension"] = json!(".KH2PCPATCH");
        assert!(refuse(&a), "casse");
    }

    #[test]
    fn patcher_collection_dossier_image_admis_seulement() {
        for choix in [json!([]), json!(["Image/fr"]), json!(["Image/en", "Image/en"]), json!(["../Image/en"]), json!(["Image\\en"]), json!(["Image/en", "Image/dt", "Image/jp"])] {
            let mut a = action();
            a["dossier_image"]["choix"] = choix.clone();
            assert!(refuse(&a), "{choix}");
        }
        let mut a = action();
        a["dossier_image"]["racine"] = json!("documents_my_games");
        assert!(refuse(&a));
        let mut a = action();
        a["dossier_image"]["choix"] = json!(["Image/dt"]);
        assert_eq!(PatcherCollection::depuis(&a).unwrap().choix, ["Image/dt"]);
    }

    #[test]
    fn patcher_collection_seul_nobackup_en_argument_fixe() {
        for args in [json!([]), json!(["-nobackup", "-x"]), json!(["-NOBACKUP"]), json!(["C:\\Jeux\\KH\\Image\\en"]), json!("-nobackup")] {
            let mut a = action();
            a["arguments_fixes"] = args.clone();
            assert!(refuse(&a), "{args}");
        }
    }

    #[test]
    fn patcher_collection_phrases_sures() {
        for (k, v) in [("question", json!("")), ("question", json!("a\nb")), ("succes", json!("Done!\r")), ("succes", json!("x".repeat(257))), ("echecs", json!([])), ("echecs", json!(["ok", "a\tb"]))] {
            let mut a = action();
            a[k] = v.clone();
            assert!(refuse(&a), "{k} {v}");
        }
        // La réussite qui commence par un échec ; la question qui est la réussite.
        let mut a = action();
        a["succes"] = json!("Error: Done!");
        assert!(refuse(&a));
        let mut a = action();
        a["question"] = json!("Done!");
        assert!(refuse(&a));
    }

    #[test]
    fn patcher_collection_delai_plafonne_a_1800() {
        for d in [json!(0), json!(1801), json!(-1), json!("1800"), json!(1800.5)] {
            let mut a = action();
            a["delai_max_s"] = d.clone();
            assert!(refuse(&a), "{d}");
        }
        let mut a = action();
        a["delai_max_s"] = json!(901);
        assert!(PatcherCollection::depuis(&a).is_ok(), "au-delà des 900 s des commandes ordinaires");
    }

    #[test]
    fn patcher_collection_cle_cibles_et_patch_controles() {
        let mut a = action();
        a["cle"] = json!("openkh");
        assert!(refuse(&a), "autre outil");
        for c in [json!([]), json!(["kh2_first", "KH2_FIRST"]), json!(["kh2/first"]), json!([".."]), json!(["con"]), json!(["kh2 first"])] {
            let mut a = action();
            a["cibles"] = c.clone();
            assert!(refuse(&a), "{c}");
        }
        for (k, v) in [("mod_local", json!("06BC9A0F9E9C331C")), ("mod_local", json!("123")), ("rang", json!(-1)), ("rang", json!("3")), ("taille_octets", json!(0)), ("sha256", json!(sha('A'))), ("sha256", json!("ab"))] {
            let mut a = action();
            a["patch"][k] = v.clone();
            assert!(refuse(&a), "{k} {v}");
        }
        let mut a = action();
        a["cibles"] = json!(["Recom"]);
        a["extension"] = json!(".compcpatch");
        a["sous_jeu"] = json!("kingdomheartsrechainofmemories");
        assert!(PatcherCollection::depuis(&a).is_ok(), "une cible avec majuscule");
    }

    #[test]
    fn patcher_collection_bien_formee_reste_refusee_dans_le_plan() {
        // Étape 1 : l'action est LUE strictement, puis refusée (« pas encore gérée ») — jamais exécutée.
        let e = crate::nexus_relais::analyser_actions(&[action()]).unwrap_err();
        assert!(e.to_string().contains("pas encore gérée") && e.to_string().contains("Kingdom Hearts"), "{e}");
        // Le plan réel ENTIER (installer_outil puis patcher_collection) : même refus.
        let e = crate::nexus_relais::analyser_actions(plan_ouvert()["actions"].as_array().unwrap()).unwrap_err();
        assert!(e.to_string().contains("pas encore gérée") && e.to_string().contains("Kingdom Hearts"), "{e}");
        // Mal formée : le refus « hors règles » (le plan entier).
        let mut a = action();
        a["arguments_fixes"] = json!([]);
        let e = crate::nexus_relais::analyser_actions(&[a]).unwrap_err();
        assert!(e.to_string().contains("ne sait pas vérifier"), "{e}");
    }

    // ----- Le faux jeu -----

    /// Un faux jeu : `Image/en` (et `Image/dt` si demandé) avec les `.pkg`/`.hed` de petite taille.
    fn faux_jeu(langues: &[&str], cibles: &[&str]) -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("KINGDOM HEARTS -HD 1.5+2.5 ReMIX-");
        for l in langues {
            let im = jeu.join("Image").join(l);
            std::fs::create_dir_all(&im).unwrap();
            for c in cibles {
                std::fs::write(im.join(format!("{c}.pkg")), format!("origine {l} {c} pkg")).unwrap();
                std::fs::write(im.join(format!("{c}.hed")), format!("origine {l} {c} hed")).unwrap();
            }
        }
        (d, jeu)
    }

    fn cibles() -> Vec<String> {
        vec!["kh2_first".into(), "kh2_fifth".into()]
    }

    fn vu(b: &str) -> VersionJeu {
        VersionJeu { buildid: Some(b.into()), version_exe: Some("1.0.0.10".into()) }
    }

    /// Le jeu (numéro Frogtend) des tests.
    const ID: i64 = 110;

    fn abri() -> AbriFait {
        AbriFait::pour_test(ID)
    }

    /// Une ligne en anglais, intégrité confirmée, originaux gardés.
    fn ligne_gardee(jeu: &Path) -> LigneKh {
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite(jeu, &mut l, &vu("100"), "2026-12-30T10:00:00").unwrap();
        garder_originaux(jeu, &mut l, &cibles(), &vu("100")).unwrap();
        l
    }

    /// Simule l'effet d'un appel réussi : les cibles changent, la ligne note leurs empreintes « après ».
    fn simuler_patch(jeu: &Path, l: &mut LigneKh, texte: &str) {
        let im = jeu.join("Image").join("en");
        l.apres.clear();
        for f in fichiers_de(&cibles()) {
            std::fs::write(im.join(&f), format!("{texte} {f}")).unwrap();
            let p = im.join(&f);
            l.apres.push(EmpreinteFichier { fichier: f, taille: std::fs::metadata(&p).unwrap().len(), sha256: crate::sauvegarde::empreinte(&p).unwrap() });
        }
        l.patchs = vec![PatchPose { mod_local: ML1.into(), rang: 1, sha256: sha('a'), taille_octets: 10, profil: "p1".into() }];
        ecrire_ligne(jeu, l).unwrap();
    }

    fn contenu(jeu: &Path, f: &str) -> String {
        std::fs::read_to_string(jeu.join("Image").join("en").join(f)).unwrap()
    }

    // ----- 2. La langue -----

    #[test]
    fn langue_une_seule_complete_est_choisie() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        // `Image/dt` existe mais incomplet.
        std::fs::create_dir_all(jeu.join("Image").join("dt")).unwrap();
        std::fs::write(jeu.join("Image").join("dt").join("kh2_first.pkg"), "x").unwrap();
        let choix = vec!["Image/en".to_string(), "Image/dt".into()];
        assert_eq!(choisir_langue(&jeu, &choix, &cibles(), None).unwrap(), ChoixLangue::Choisie { langue: "Image/en".into() });
    }

    #[test]
    fn langue_les_deux_completes_reviennent_a_la_personne_puis_le_choix_est_garde() {
        let (_d, jeu) = faux_jeu(&["en", "dt"], &["kh2_first", "kh2_fifth"]);
        let choix = vec!["Image/en".to_string(), "Image/dt".into()];
        assert_eq!(choisir_langue(&jeu, &choix, &cibles(), None).unwrap(), ChoixLangue::AChoisir { langues: choix.clone() });
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &choix, &cibles(), "Image/dt").unwrap();
        let relue = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert_eq!(relue.langue.as_deref(), Some("Image/dt"));
        assert_eq!(choisir_langue(&jeu, &choix, &cibles(), relue.langue.as_deref()).unwrap(), ChoixLangue::Choisie { langue: "Image/dt".into() });
        // Le choix gardé ne change plus.
        assert!(retenir_langue(&jeu, &mut l, &choix, &cibles(), "Image/en").is_err());
        // Le nom de l'état envoyé.
        assert_eq!(serde_json::to_value(ChoixLangue::AChoisir { langues: vec![] }).unwrap()["etat"], "a_choisir");
    }

    #[test]
    fn langue_aucune_complete_est_un_refus() {
        // Un `.hed` manquant dans chaque langue.
        let (_d, jeu) = faux_jeu(&["en", "dt"], &["kh2_first"]);
        let choix = vec!["Image/en".to_string(), "Image/dt".into()];
        let e = choisir_langue(&jeu, &choix, &cibles(), None).unwrap_err();
        assert_eq!(e.to_string(), LANGUE_INTROUVABLE);
        // Un fichier vide ne compte pas.
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        std::fs::write(jeu2.join("Image").join("en").join("kh2_fifth.hed"), "").unwrap();
        assert!(choisir_langue(&jeu2, &choix, &cibles(), None).is_err());
        // On ne choisit pas une langue incomplète.
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        assert!(retenir_langue(&jeu, &mut l, &choix, &cibles(), "Image/en").is_err());
    }

    #[test]
    fn langue_gardee_devenue_incomplete_est_un_refus() {
        let (_d, jeu) = faux_jeu(&["en", "dt"], &["kh2_first", "kh2_fifth"]);
        std::fs::remove_file(jeu.join("Image").join("dt").join("kh2_first.hed")).unwrap();
        let choix = vec!["Image/en".to_string(), "Image/dt".into()];
        assert_eq!(choisir_langue(&jeu, &choix, &cibles(), Some("Image/dt")).unwrap_err().to_string(), LANGUE_GARDEE_INCOMPLETE);
    }

    // ----- 3. L'original gardé -----

    #[test]
    fn original_jamais_copie_avant_la_confirmation_d_integrite() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        assert_eq!(etat_originaux(&l, &cibles(), &vu("100")), EtatOriginaux::IntegriteAVerifier);
        assert_eq!(garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        assert!(!dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap().exists(), "rien de copié");
        // Confirmée pour une AUTRE version (Steam a mis à jour depuis) : toujours à vérifier.
        confirmer_integrite(&jeu, &mut l, &vu("99"), "x").unwrap();
        assert_eq!(etat_originaux(&l, &cibles(), &vu("100")), EtatOriginaux::IntegriteAVerifier);
        assert_eq!(serde_json::to_value(EtatOriginaux::IntegriteAVerifier).unwrap()["etat"], "integrite_a_verifier");
    }

    #[test]
    fn original_copie_verifiee_avec_buildid_et_version() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let l = ligne_gardee(&jeu);
        assert_eq!(etat_originaux(&l, &cibles(), &vu("100")), EtatOriginaux::Gardes);
        let relue = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert_eq!(relue.originaux.len(), 4);
        assert_eq!(relue.steam_buildid.as_deref(), Some("100"));
        assert_eq!(relue.version_exe.as_deref(), Some("1.0.0.10"));
        let dest = jeu.join("Frogtend").join("patchs_kh").join("kingdomhearts2finalmix").join("originaux").join("en");
        for o in &relue.originaux {
            assert_eq!(crate::sauvegarde::empreinte(&dest.join(&o.fichier)).unwrap(), o.sha256);
            assert_eq!(crate::sauvegarde::empreinte(&jeu.join("Image").join("en").join(&o.fichier)).unwrap(), o.sha256);
        }
        // Aucun provisoire laissé.
        assert!(std::fs::read_dir(&dest).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".frogtend-tmp")));
    }

    #[test]
    fn original_la_confirmation_ne_sert_qu_une_fois_une_nouvelle_cible_la_redemande() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth", "kh2_sixth"]);
        let mut l = ligne_gardee(&jeu);
        assert!(l.integrite.is_none(), "retirée après la copie");
        assert!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap().integrite.is_none());
        let toutes: Vec<String> = vec!["kh2_first".into(), "kh2_fifth".into(), "kh2_sixth".into()];
        // kh2_sixth patché à la main depuis : jamais copié comme « original » sans une nouvelle confirmation.
        std::fs::write(jeu.join("Image").join("en").join("kh2_sixth.pkg"), "patché à la main").unwrap();
        assert_eq!(etat_originaux(&l, &toutes, &vu("100")), EtatOriginaux::IntegriteAVerifier);
        assert_eq!(garder_originaux(&jeu, &mut l, &toutes, &vu("100")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        assert_eq!(l.originaux.len(), 4);
        // Steam a vérifié (le fichier est remis), la personne confirme à nouveau : la copie se fait, sans recopier.
        std::fs::write(jeu.join("Image").join("en").join("kh2_sixth.pkg"), "origine en kh2_sixth pkg").unwrap();
        confirmer_integrite(&jeu, &mut l, &vu("100"), "2026-12-30T11:00:00").unwrap();
        assert_eq!(etat_originaux(&l, &toutes, &vu("100")), EtatOriginaux::ACopier { fichiers: vec!["kh2_sixth.pkg".into(), "kh2_sixth.hed".into()] });
        garder_originaux(&jeu, &mut l, &toutes, &vu("100")).unwrap();
        assert_eq!(l.originaux.len(), 6);
        assert!(l.integrite.is_none());
    }

    #[test]
    fn releve_un_fichier_hors_des_cibles_touche_fait_refuser() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth", "kh1_first"]);
        let im = jeu.join("Image").join("en");
        std::fs::write(im.join("notes.txt"), "pas un pkg").unwrap();
        let avant = relever(&jeu, "Image/en").unwrap();
        assert_eq!(avant.fichiers.len(), 6, "les .pkg/.hed seulement");
        // Les cibles changent : permis.
        std::fs::write(im.join("kh2_first.pkg"), "patché, plus long que l'original").unwrap();
        std::fs::remove_file(im.join("kh2_fifth.hed")).unwrap();
        std::fs::write(im.join("notes.txt"), "changé").unwrap();
        assert!(comparer_releves(&avant, &relever(&jeu, "Image/en").unwrap(), &cibles()).is_ok());
        // Un fichier d'un AUTRE sous-jeu touché, un nouveau .pkg, un .hed disparu : refus.
        std::fs::write(im.join("kh1_first.pkg"), "touché, et plus long qu'avant").unwrap();
        assert_eq!(comparer_releves(&avant, &relever(&jeu, "Image/en").unwrap(), &cibles()).unwrap_err().to_string(), FICHIER_HORS_CIBLES);
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth", "kh1_first"]);
        let im2 = jeu2.join("Image").join("en");
        let avant2 = relever(&jeu2, "Image/en").unwrap();
        std::fs::write(im2.join("kh2_first_20261230101500.pkg"), "sortie restée").unwrap();
        assert!(comparer_releves(&avant2, &relever(&jeu2, "Image/en").unwrap(), &cibles()).is_err());
        std::fs::remove_file(im2.join("kh2_first_20261230101500.pkg")).unwrap();
        std::fs::remove_file(im2.join("kh1_first.hed")).unwrap();
        assert!(comparer_releves(&avant2, &relever(&jeu2, "Image/en").unwrap(), &cibles()).is_err());
        // Une date seule changée (même taille) se voit aussi.
        let (_d3, jeu3) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth", "kh1_first"]);
        let avant3 = relever(&jeu3, "Image/en").unwrap();
        let f = jeu3.join("Image").join("en").join("kh1_first.pkg");
        std::fs::OpenOptions::new().write(true).open(&f).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(7200)).unwrap();
        assert!(comparer_releves(&avant3, &relever(&jeu3, "Image/en").unwrap(), &cibles()).is_err());
    }

    #[test]
    fn original_une_ligne_perdue_n_ecrase_jamais_les_originaux() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        // La ligne disparaît (fichier effacé) : une ligne neuve, une confirmation (à tort), une copie demandée.
        std::fs::remove_file(dossier_collection(&jeu).join("kingdomhearts2finalmix").join("ligne.json")).unwrap();
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap(), None);
        let mut neuve = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut neuve, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite(&jeu, &mut neuve, &vu("100"), "x").unwrap();
        assert_eq!(garder_originaux(&jeu, &mut neuve, &cibles(), &vu("100")).unwrap_err().to_string(), ORIGINAUX_INCONNUS);
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        assert_eq!(std::fs::read_to_string(o.join("kh2_first.pkg")).unwrap(), "origine en kh2_first pkg", "le vrai original reste");
        // Et une copie ne remplace jamais une destination déjà là.
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a"), "nouveau").unwrap();
        std::fs::write(d.path().join("b"), "original").unwrap();
        assert!(copier_verifie(&d.path().join("a"), &d.path().join("b"), None, Ecrasement::Jamais).is_err());
        assert_eq!(std::fs::read_to_string(d.path().join("b")).unwrap(), "original");
    }

    #[test]
    fn original_un_backup_deja_rempli_fait_refuser_la_garde_et_l_appel() {
        for nom in ["kh2_first.pkg", "KH2_FIFTH.HED", "kh2_first_20250101.pkg"] {
            let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
            let b = jeu.join("Image").join("en").join("backup");
            std::fs::create_dir_all(&b).unwrap();
            std::fs::write(b.join(nom), "peut-être l'original").unwrap();
            let mut l = nouvelle_ligne("kingdomhearts2finalmix");
            retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
            confirmer_integrite(&jeu, &mut l, &vu("100"), "x").unwrap();
            assert_eq!(garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap_err().to_string(), BACKUP_DEJA_REMPLI, "{nom}");
            assert!(l.originaux.is_empty() && b.join(nom).exists());
        }
        // Un backup/ avec un fichier d'une autre cible : sans effet.
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let b = jeu.join("Image").join("en").join("backup");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("kh1_first.pkg"), "autre").unwrap();
        let l = ligne_gardee(&jeu);
        assert!(preparer_appel(&jeu, &l, &cibles(), &vu("100")).is_ok());
        // Au point d'appel de l'étape 2 : le même refus.
        std::fs::write(b.join("kh2_fifth.pkg"), "sauvegarde").unwrap();
        assert_eq!(preparer_appel(&jeu, &l, &cibles(), &vu("100")).unwrap_err().to_string(), BACKUP_DEJA_REMPLI);
    }

    #[test]
    fn original_apres_une_mise_a_jour_version_changee_puis_renouvellement() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        // Steam met le jeu à jour (101) : les originaux gardés sont d'une autre version.
        assert_eq!(etat_originaux(&l, &cibles(), &vu("101")), EtatOriginaux::VersionChangee);
        assert_eq!(serde_json::to_value(EtatOriginaux::VersionChangee).unwrap()["etat"], "version_changee");
        assert_eq!(preparer_appel(&jeu, &l, &cibles(), &vu("101")).unwrap_err().to_string(), VERSION_CHANGEE);
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("101"), abri()).unwrap_err().to_string(), VERSION_CHANGEE);
        // Sans nouvelle confirmation : aucun renouvellement.
        assert_eq!(renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        // Les fichiers de la nouvelle version (remis par la vérification de Steam), une confirmation pour 101.
        let im = jeu.join("Image").join("en");
        for f in fichiers_de(&cibles()) {
            std::fs::write(im.join(&f), format!("version 101 {f}")).unwrap();
        }
        confirmer_integrite(&jeu, &mut l, &vu("101"), "2026-12-31T09:00:00").unwrap();
        renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap();
        assert_eq!(etat_originaux(&l, &cibles(), &vu("101")), EtatOriginaux::Gardes);
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        assert_eq!(std::fs::read_to_string(o.join("kh2_first.pkg")).unwrap(), "version 101 kh2_first.pkg");
        let relue = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert_eq!(relue.steam_buildid.as_deref(), Some("101"));
        assert!(relue.apres.is_empty() && relue.a_rejouer && relue.integrite.is_none());
        // Les anciens originaux sont GARDÉS (notés) jusqu'à la première remise réussie sur la nouvelle version.
        let anciens = o.with_file_name("en.anciens");
        assert_eq!(std::fs::read_to_string(anciens.join("kh2_first.pkg")).unwrap(), "origine en kh2_first pkg");
        assert_eq!(relue.anciens.len(), 4);
        assert!(!o.with_file_name("en.nouveaux").exists());
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("101"), abri()).unwrap(), 0);
        assert!(!anciens.exists() && l.anciens.is_empty(), "retirés après la remise réussie");
    }

    #[test]
    fn renouvellement_refuse_une_cible_encore_patchee_et_reprend_un_ancien_intact() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        let im = jeu.join("Image").join("en");
        // La mise à jour ne touche que kh2_first : kh2_fifth reste PATCHÉ ; une confirmation faite sans vraie vérification.
        std::fs::write(im.join("kh2_first.pkg"), "version 101 first pkg").unwrap();
        std::fs::write(im.join("kh2_first.hed"), "version 101 first hed").unwrap();
        confirmer_integrite(&jeu, &mut l, &vu("101"), "x").unwrap();
        assert_eq!(renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap_err().to_string(), CIBLE_ENCORE_PATCHEE);
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        assert_eq!(std::fs::read_to_string(o.join("kh2_fifth.pkg")).unwrap(), "origine en kh2_fifth pkg", "le vrai original reste");
        assert_eq!(l.steam_buildid.as_deref(), Some("100"));
        // Steam remet kh2_fifth à l'ORIGINAL (inchangé par la mise à jour) : l'ancien est repris tel quel.
        for f in ["kh2_fifth.pkg", "kh2_fifth.hed"] {
            std::fs::write(im.join(f), format!("origine en kh2_fifth {}", &f[10..])).unwrap();
        }
        renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap();
        let ancien_fifth = l.anciens.iter().find(|e| e.fichier == "kh2_fifth.pkg").unwrap().sha256.clone();
        assert_eq!(l.originaux.iter().find(|e| e.fichier == "kh2_fifth.pkg").unwrap().sha256, ancien_fifth);
        assert_eq!(std::fs::read_to_string(o.join("kh2_first.pkg")).unwrap(), "version 101 first pkg");
    }

    #[test]
    fn reparation_apres_une_coupure_pendant_le_renouvellement() {
        // Coupure après l'échange des dossiers, AVANT l'écriture de la ligne : `<code>` = nouveaux, `.anciens` = les
        // originaux notés, `.nouveaux` absent, plus un fichier inconnu.
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        let anciens = o.with_file_name("en.anciens");
        std::fs::rename(&o, &anciens).unwrap();
        std::fs::create_dir_all(&o).unwrap();
        std::fs::write(o.join("kh2_first.pkg"), "copie d'une autre version").unwrap();
        // Tout reste-t-il bloqué ? Non : la réparation remet l'état cohérent, sans rien effacer.
        assert!(reparer_originaux(&jeu, &mut l).unwrap());
        assert_eq!(std::fs::read_to_string(o.join("kh2_first.pkg")).unwrap(), "origine en kh2_first pkg");
        assert!(!anciens.exists());
        let restes = dossier_collection(&jeu).join("kingdomhearts2finalmix").join("restes");
        let deplaces: Vec<PathBuf> = std::fs::read_dir(&restes).unwrap().flatten().flat_map(|d| std::fs::read_dir(d.path()).unwrap().flatten().map(|e| e.path())).collect();
        assert_eq!(deplaces.len(), 1);
        assert_eq!(std::fs::read_to_string(deplaces[0].join("kh2_first.pkg")).unwrap(), "copie d'une autre version", "déplacé, jamais effacé");
        assert!(!reparer_originaux(&jeu, &mut l).unwrap(), "cohérent : rien ne bouge");
        // Aucun dossier ne vaut les originaux notés : refus, rien n'est touché.
        std::fs::write(o.join("kh2_first.pkg"), "abîmé").unwrap();
        assert_eq!(reparer_originaux(&jeu, &mut l).unwrap_err().to_string(), ORIGINAL_ABIME);
        assert_eq!(std::fs::read_to_string(o.join("kh2_first.pkg")).unwrap(), "abîmé");
        // Coupure pendant la copie : `.nouveaux` à moitié, déplacé dans les restes au renouvellement suivant.
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l2 = ligne_gardee(&jeu2);
        let n2 = dossier_originaux(&jeu2, "kingdomhearts2finalmix", "Image/en").unwrap().with_file_name("en.nouveaux");
        std::fs::create_dir_all(&n2).unwrap();
        std::fs::write(n2.join("kh2_first.pkg"), "à moitié").unwrap();
        assert!(reparer_originaux(&jeu2, &mut l2).unwrap());
        assert!(!n2.exists());
    }

    #[test]
    fn integrite_confirmation_refusee_au_dela_de_6_heures() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        let t0 = 1_798_000_000;
        confirmer_integrite_a(&jeu, &mut l, &vu("100"), "x", t0).unwrap();
        assert!(matches!(etat_originaux_a(&l, &cibles(), &vu("100"), t0 + INTEGRITE_VALABLE_S), EtatOriginaux::ACopier { .. }));
        assert_eq!(etat_originaux_a(&l, &cibles(), &vu("100"), t0 + INTEGRITE_VALABLE_S + 1), EtatOriginaux::IntegriteAVerifier);
        assert_eq!(etat_originaux_a(&l, &cibles(), &vu("100"), t0 - 3600), EtatOriginaux::IntegriteAVerifier, "datée dans le futur");
        // Par l'horloge réelle : une confirmation de 7 heures ne fait rien copier.
        let mut l2 = l.clone();
        confirmer_integrite_a(&jeu, &mut l2, &vu("100"), "x", maintenant_s() - 7 * 3600).unwrap();
        assert_eq!(garder_originaux(&jeu, &mut l2, &cibles(), &vu("100")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        // Le renouvellement aussi.
        let mut l3 = ligne_gardee(&jeu);
        confirmer_integrite_a(&jeu, &mut l3, &vu("101"), "x", t0).unwrap();
        assert_eq!(renouveler_originaux_a(&jeu, &mut l3, &cibles(), &vu("101"), t0 + INTEGRITE_VALABLE_S + 1).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
    }

    #[test]
    fn original_renouvellement_qui_echoue_garde_les_anciens() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        confirmer_integrite(&jeu, &mut l, &vu("101"), "x").unwrap();
        // Un fichier de la nouvelle version manque : rien n'est remplacé.
        std::fs::remove_file(jeu.join("Image").join("en").join("kh2_fifth.hed")).unwrap();
        assert!(renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).is_err());
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        assert_eq!(std::fs::read_to_string(o.join("kh2_fifth.hed")).unwrap(), "origine en kh2_fifth hed");
        assert_eq!(l.steam_buildid.as_deref(), Some("100"));
    }

    #[test]
    fn integrite_le_borne_en_caracteres_sans_controle() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        for q in ["", "a\nb", "a\u{7}", &"é".repeat(65)] {
            assert!(confirmer_integrite(&jeu, &mut l, &vu("100"), q).is_err(), "{q:?}");
            assert!(l.integrite.is_none());
        }
        // 64 caractères (128 octets) : accepté, et relu.
        confirmer_integrite(&jeu, &mut l, &vu("100"), &"é".repeat(64)).unwrap();
        assert!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap().integrite.is_some());
        // Une ligne trafiquée avec un contrôle dans `le` : illisible.
        let f = dossier_collection(&jeu).join("kingdomhearts2finalmix").join("ligne.json");
        let mut v: Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        v["integrite"]["le"] = json!("a\u{0}b");
        std::fs::write(&f, serde_json::to_vec(&v).unwrap()).unwrap();
        assert!(lire_ligne(&jeu, "kingdomhearts2finalmix").is_err());
    }

    #[test]
    fn original_plafond_propre_au_dela_de_4_go() {
        assert!(ORIGINAUX_MAX_OCTETS > crate::mods_construction::COPIES_MAX_OCTETS);
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite(&jeu, &mut l, &vu("100"), "x").unwrap();
        assert_eq!(garder_originaux_plafonne(&jeu, &mut l, &cibles(), &vu("100"), 10).unwrap_err().to_string(), TROP_A_GARDER);
        assert!(l.originaux.is_empty());
    }

    #[test]
    fn original_une_copie_qui_ne_vaut_pas_l_empreinte_est_refusee() {
        // La source change pendant la copie : simulé par une source qui n'existe plus au moment de la relire.
        let d = tempfile::tempdir().unwrap();
        let e = copier_verifie(&d.path().join("absent.pkg"), &d.path().join("copie.pkg"), None, Ecrasement::Jamais);
        assert!(e.is_err());
        assert!(!d.path().join("copie.pkg").exists() && !d.path().join("copie.pkg.frogtend-tmp").exists());
        // Une copie réussie rend l'empreinte de la source.
        std::fs::write(d.path().join("a.pkg"), "abc").unwrap();
        let (s, n) = copier_verifie(&d.path().join("a.pkg"), &d.path().join("b.pkg"), None, Ecrasement::Jamais).unwrap();
        assert_eq!((s, n), (crate::sauvegarde::empreinte(&d.path().join("a.pkg")).unwrap(), 3));
    }

    #[test]
    fn place_annoncee_somme_une_fois_plus_deux_fois_la_plus_grosse_plus_les_patchs() {
        assert_eq!(place_necessaire(&[10, 30, 20], 5, true), 60 + 60 + 5);
        assert_eq!(place_necessaire(&[10, 30, 20], 5, false), 60 + 5);
        assert_eq!(place_necessaire(&[], 0, true), 0);
        assert_eq!(place_necessaire(&[u64::MAX, 1], 1, true), u64::MAX);
        let d = tempfile::tempdir().unwrap();
        assert!(verifier_place(d.path(), u64::MAX - MARGE_PLACE).is_err());
        assert!(verifier_place(d.path(), 1).is_ok());
        assert!(verifier_place(&d.path().join("absent"), 1).is_err(), "illisible : refus");
    }

    // ----- 4. La remise -----

    #[test]
    fn remise_depuis_l_original_verifie() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), abri()).unwrap(), 4);
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "origine en kh2_first pkg");
        assert_eq!(contenu(&jeu, "kh2_fifth.hed"), "origine en kh2_fifth hed");
        let relue = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert!(relue.apres.is_empty() && relue.a_rejouer && relue.en_cours.is_none());
        assert!(lire_etat(&jeu, "kingdomhearts2finalmix").is_none(), "marque retirée");
        // Des cibles déjà d'origine : rien à remettre.
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), abri()).unwrap(), 0);
    }

    #[test]
    fn remise_refusee_si_le_buildid_ou_l_exe_a_change() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("101"), abri()).unwrap_err().to_string(), VERSION_CHANGEE);
        let autre_exe = VersionJeu { buildid: Some("100".into()), version_exe: Some("1.0.0.11".into()) };
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &autre_exe, abri()).unwrap_err().to_string(), VERSION_CHANGEE);
        assert!(contenu(&jeu, "kh2_first.pkg").starts_with("patché"), "rien touché");
        assert!(lire_etat(&jeu, "kingdomhearts2finalmix").is_none(), "aucune marque");
    }

    #[test]
    fn remise_refusee_si_une_cible_ne_vaut_plus_son_empreinte_apres() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        std::fs::write(jeu.join("Image").join("en").join("kh2_fifth.pkg"), "patché à la main").unwrap();
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), abri()).unwrap_err().to_string(), CIBLE_CHANGEE);
        assert!(contenu(&jeu, "kh2_first.pkg").starts_with("patché"), "rien touché, pas même les autres");
        // Une cible disparue aussi.
        std::fs::remove_file(jeu.join("Image").join("en").join("kh2_fifth.pkg")).unwrap();
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), abri()).unwrap_err().to_string(), CIBLE_CHANGEE);
    }

    #[test]
    fn remise_refusee_si_l_original_garde_est_abime() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        std::fs::write(o.join("kh2_fifth.hed"), "origine en kh2_fifth heX").unwrap();
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), abri()).unwrap_err().to_string(), ORIGINAL_ABIME);
        assert!(contenu(&jeu, "kh2_first.pkg").starts_with("patché"), "rien touché");
        std::fs::remove_file(o.join("kh2_fifth.hed")).unwrap();
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), abri()).unwrap_err().to_string(), ORIGINAL_ABIME);
    }

    #[test]
    fn remise_refusee_sans_original_ni_langue() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &VersionJeu::default(), abri()).unwrap_err().to_string(), ORIGINAL_ABIME);
    }

    // ----- 5. La ligne -----

    fn pp(m: &str, rang: u64, profil: &str) -> PatchPose {
        PatchPose { mod_local: m.into(), rang, sha256: sha('b'), taille_octets: 100 + rang, profil: profil.into() }
    }

    #[test]
    fn ligne_la_place_des_patchs_est_la_somme_de_la_ligne() {
        let p = PatcherCollection::depuis(&action()).unwrap();
        let l = ligne_apres_ajout(&[pp(ML1, 2, "p1")], patch_pose(&p.patch, "p1")).unwrap();
        assert_eq!(patchs_octets(&l), 102 + 5_428_061_294);
        assert_eq!(place_necessaire(&[10, 30], patchs_octets(&l), false), 60 + 102 + 5_428_061_294);
    }

    #[test]
    fn ligne_ordre_rang_croissant_puis_mod_local() {
        let l = ligne_apres_ajout(&[], pp(ML3, 2, "p1")).unwrap();
        let l = ligne_apres_ajout(&l, pp(ML2, 2, "p1")).unwrap();
        let l = ligne_apres_ajout(&l, pp(ML1, 5, "p1")).unwrap();
        let l = ligne_apres_ajout(&l, pp("0000000000000000", 1, "p2")).unwrap();
        let ordre: Vec<&str> = l.iter().map(|p| p.mod_local.as_str()).collect();
        assert_eq!(ordre, ["0000000000000000", ML2, ML3, ML1]);
    }

    #[test]
    fn ligne_ajout_retrait_remplacement() {
        let l = ligne_apres_ajout(&[], pp(ML1, 1, "p1")).unwrap();
        let l = ligne_apres_ajout(&l, pp(ML2, 2, "p1")).unwrap();
        // Le même patch reposé (nouvelle version, rang relu) : remplacé, jamais doublé.
        let l = ligne_apres_ajout(&l, pp(ML1, 9, "p2")).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!((l[1].mod_local.as_str(), l[1].rang, l[1].profil.as_str()), (ML1, 9, "p2"));
        let r = ligne_apres_retrait(&l, ML2).unwrap();
        assert_eq!(r.len(), 1);
        assert!(ligne_apres_retrait(&r, ML2).is_err(), "absent : refus");
        let m = ligne_apres_remplacement(&l, ML2, pp(ML3, 0, "p1")).unwrap();
        assert_eq!(m.iter().map(|p| p.mod_local.as_str()).collect::<Vec<_>>(), [ML3, ML1]);
        assert!(ligne_apres_remplacement(&l, ML3, pp(ML2, 0, "p1")).is_err());
        assert!(ligne_apres_ajout(&l, pp("pas-hexa", 0, "p1")).is_err());
        let mut plein = Vec::new();
        for i in 0..PATCHS_MAX {
            plein = ligne_apres_ajout(&plein, pp(&format!("{i:016x}"), 0, "p1")).unwrap();
        }
        assert!(ligne_apres_ajout(&plein, pp(ML3, 0, "p1")).is_err(), "plafond");
    }

    #[test]
    fn ligne_arguments_dans_l_ordre_le_dernier_gagne() {
        let l = vec![pp(ML1, 5, "p1"), pp(ML2, 1, "p1")];
        let d = tempfile::tempdir().unwrap();
        let base = d.path().to_path_buf();
        let a = arguments_ligne(&l, |p| Some(base.join(format!("{}.kh2pcpatch", p.mod_local)))).unwrap();
        assert_eq!(a[0], OsString::from("-nobackup"));
        assert_eq!(a[1], base.join(format!("{ML2}.kh2pcpatch")).into_os_string());
        assert_eq!(a[2], base.join(format!("{ML1}.kh2pcpatch")).into_os_string());
        // Jamais un chemin relatif ; jamais une ligne vide.
        assert!(arguments_ligne(&l, |_| Some(PathBuf::from("relatif.kh2pcpatch"))).is_err());
        assert!(arguments_ligne(&[], |_| None).is_err());
    }

    #[test]
    fn ligne_un_patch_reserve_d_un_autre_profil_fait_refuser_le_rejeu_sans_son_nom() {
        let l = vec![pp(ML1, 1, "admin"), pp(ML2, 2, "enfant")];
        // Le profil « enfant » n'a pas l'archive du patch réservé posé par l'admin.
        let e = verifier_rejouable(&l, |p| p.profil == "enfant").unwrap_err();
        assert_eq!(e.to_string(), PATCH_AUTRE_PROFIL);
        assert!(!e.to_string().contains(ML1));
        let e = arguments_ligne(&l, |p| (p.profil == "enfant").then(|| std::env::temp_dir().join("x"))).unwrap_err();
        assert_eq!(e.to_string(), PATCH_AUTRE_PROFIL);
        assert!(verifier_rejouable(&l, |_| true).is_ok());
    }

    #[test]
    fn ligne_relue_est_reverifiee_et_une_ligne_illisible_n_est_jamais_vide() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap(), None);
        let mut l = ligne_gardee(&jeu);
        l.patchs = vec![pp(ML1, 5, "p1"), pp(ML2, 1, "p2")];
        ecrire_ligne(&jeu, &l).unwrap();
        let relue = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert_eq!(relue.patchs[0].mod_local, ML2, "rangée dans l'ordre");
        let f = dossier_collection(&jeu).join("kingdomhearts2finalmix").join("ligne.json");
        // Trafiquée : un chemin dans un nom de fichier.
        let mut v: Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        v["originaux"][0]["fichier"] = json!("../../x.pkg");
        std::fs::write(&f, serde_json::to_vec(&v).unwrap()).unwrap();
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap_err().to_string(), LIGNE_ILLISIBLE);
        std::fs::write(&f, "{").unwrap();
        assert!(lire_ligne(&jeu, "kingdomhearts2finalmix").is_err());
        assert!(lire_ligne(&jeu, "../autre").is_err(), "sous-jeu inconnu");
    }

    #[test]
    fn ligne_cible_protegee_par_ne_jamais_ecraser() {
        let interdits = vec![("jeu".to_string(), "Image/en".to_string())];
        assert!(verifier_cibles_protegees("Image/en", &cibles(), &interdits).is_err());
        assert!(verifier_cibles_protegees("Image/dt", &cibles(), &interdits).is_ok());
    }

    // ----- 6. La reprise après une coupure -----

    /// Ce qu'une coupure pendant un appel de KHPCPatchManager laisse : une cible à moitié écrite, une sortie
    /// `<cible>_<horodate>`, un `backup/` créé (vide), un provisoire de Frogtend.
    fn couper_pendant_l_appel(jeu: &Path, l: &mut LigneKh) -> EtatGeste {
        let mut etat = preparer_appel(jeu, l, &cibles(), &vu("100")).unwrap();
        etat.debut_s -= 5;
        ecrire_marque(jeu, l, &etat).unwrap();
        let im = jeu.join("Image").join("en");
        std::fs::write(im.join("kh2_first.pkg"), "à moitié").unwrap();
        std::fs::remove_file(im.join("kh2_fifth.hed")).unwrap();
        std::fs::write(im.join("kh2_first_20261230101500.pkg"), "sortie").unwrap();
        std::fs::write(im.join("kh2_fifth.pkg.frogtend-tmp"), "provisoire").unwrap();
        std::fs::create_dir_all(im.join("backup")).unwrap();
        etat
    }

    #[test]
    fn abri_d_un_autre_jeu_refuse_la_remise_et_la_reprise() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        assert_eq!(remettre_cibles(&jeu, ID, &mut l, &vu("100"), AbriFait::pour_test(ID + 1)).unwrap_err().to_string(), ABRI_AUTRE_JEU);
        assert!(contenu(&jeu, "kh2_first.pkg").starts_with("patché"), "rien touché");
        couper_pendant_l_appel(&jeu, &mut l);
        assert_eq!(reprendre_apres_coupure(&jeu, ID, &mut l, &vu("100"), AbriFait::pour_test(ID + 1)).unwrap_err().to_string(), ABRI_AUTRE_JEU);
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "à moitié", "rien touché");
        assert_eq!(AbriFait::pour_test(ID).jeu_id(), ID);
    }

    #[test]
    fn copie_l_empreinte_attendue_est_controlee_avant_le_renommage() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("source"), "original abîmé").unwrap();
        std::fs::write(d.path().join("cible"), "état actuel").unwrap();
        let e = copier_verifie(&d.path().join("source"), &d.path().join("cible"), Some(&sha('c')), Ecrasement::Permis).unwrap_err();
        assert_eq!(e.to_string(), ORIGINAL_ABIME);
        assert_eq!(std::fs::read_to_string(d.path().join("cible")).unwrap(), "état actuel", "jamais remplacée par un fichier faux");
        assert!(!d.path().join("cible.frogtend-tmp").exists());
        let bon = crate::sauvegarde::empreinte(&d.path().join("source")).unwrap();
        copier_verifie(&d.path().join("source"), &d.path().join("cible"), Some(&bon), Ecrasement::Permis).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("cible")).unwrap(), "original abîmé");
    }

    #[test]
    fn reprise_ne_retire_jamais_un_nom_deja_la_avant_la_marque() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let im = jeu.join("Image").join("en");
        // Une sortie `<cible>_<horodate>` de la PERSONNE, déjà là avant le geste.
        std::fs::write(im.join("kh2_first_20251201120000.pkg"), "à la personne").unwrap();
        let mut l = ligne_gardee(&jeu);
        let etat = couper_pendant_l_appel(&jeu, &mut l);
        assert!(etat.noms_avant.iter().any(|n| n == "kh2_first_20251201120000.pkg"));
        // Touchée APRÈS la marque (date récente) : la date seule ne suffit plus.
        std::fs::OpenOptions::new().write(true).open(im.join("kh2_first_20251201120000.pkg")).unwrap().set_modified(std::time::SystemTime::now()).unwrap();
        let b = reprendre_apres_coupure(&jeu, ID, &mut l, &vu("100"), abri()).unwrap();
        assert!(im.join("kh2_first_20251201120000.pkg").exists(), "nom déjà là : gardé");
        assert!(!im.join("kh2_first_20261230101500.pkg").exists(), "nom nouveau : retiré");
        assert!(b.laisses >= 1);
    }

    #[test]
    fn reprise_forcee_refusee_quand_la_version_est_inconnue() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        let inconnue = VersionJeu::default();
        confirmer_integrite(&jeu, &mut l, &inconnue, "x").unwrap();
        garder_originaux(&jeu, &mut l, &cibles(), &inconnue).unwrap();
        let mut etat = preparer_appel(&jeu, &l, &cibles(), &inconnue).unwrap();
        etat.debut_s -= 5;
        ecrire_marque(&jeu, &mut l, &etat).unwrap();
        std::fs::write(jeu.join("Image").join("en").join("kh2_first.pkg"), "à moitié").unwrap();
        assert_eq!(reprendre_apres_coupure(&jeu, ID, &mut l, &inconnue, abri()).unwrap_err().to_string(), VERSION_INCONNUE);
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "à moitié", "rien remis à l'aveugle");
        assert!(lire_etat(&jeu, "kingdomhearts2finalmix").is_some(), "la marque reste");
        // La ligne connaît la version, mais pas ce qu'on voit maintenant : refus aussi.
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l2 = ligne_gardee(&jeu2);
        couper_pendant_l_appel(&jeu2, &mut l2);
        assert_eq!(reprendre_apres_coupure(&jeu2, ID, &mut l2, &inconnue, abri()).unwrap_err().to_string(), VERSION_INCONNUE);
    }

    #[test]
    fn reprise_remet_depuis_l_original_et_retire_les_restes_dates_apres_la_marque() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        couper_pendant_l_appel(&jeu, &mut l);
        // Un reste ANCIEN (daté avant la marque) et un fichier étranger : jamais touchés.
        let im = jeu.join("Image").join("en");
        let ancien = im.join("kh2_fifth_20250101000000.hed");
        std::fs::write(&ancien, "ancien").unwrap();
        std::fs::OpenOptions::new().write(true).open(&ancien).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap();
        std::fs::write(im.join("kh2_first_notes.txt"), "à la personne").unwrap();
        // Relue comme au redémarrage.
        let mut relue = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert_eq!(relue.en_cours, Some(Geste::Appel));
        // Pendant une reprise en attente, aucune remise ordinaire.
        assert!(remettre_cibles(&jeu, ID, &mut relue, &vu("100"), abri()).is_err());
        let b = reprendre_apres_coupure(&jeu, ID, &mut relue, &vu("100"), abri()).unwrap();
        assert!(b.interrompu);
        assert_eq!(b.remis, 4, "toutes les cibles qui ne valent pas l'original");
        // Le provisoire de Frogtend de kh2_fifth.pkg est repris (écrasé puis renommé) par la remise elle-même.
        assert_eq!(b.retires, 2, "sortie, backup/ vide");
        assert_eq!(b.laisses, 1, "le reste ancien");
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "origine en kh2_first pkg");
        assert_eq!(contenu(&jeu, "kh2_fifth.hed"), "origine en kh2_fifth hed");
        assert!(!im.join("kh2_first_20261230101500.pkg").exists() && !im.join("backup").exists() && !im.join("kh2_fifth.pkg.frogtend-tmp").exists());
        assert!(ancien.exists() && im.join("kh2_first_notes.txt").exists());
        let fin = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert!(fin.en_cours.is_none() && fin.apres.is_empty() && fin.a_rejouer);
        assert!(lire_etat(&jeu, "kingdomhearts2finalmix").is_none());
        // Plus rien à reprendre.
        assert_eq!(reprendre_apres_coupure(&jeu, ID, &mut relue, &vu("100"), abri()).unwrap(), Reprise::default());
    }

    #[test]
    fn reprise_deplace_ce_que_l_outil_a_mis_dans_backup_et_garde_ce_qui_y_etait() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        couper_pendant_l_appel(&jeu, &mut l);
        let im = jeu.join("Image").join("en");
        // Pendant NOTRE appel, KHPCPatchManager a mis l'original dans backup/ : reconnu, déplacé dans restes/.
        std::fs::write(im.join("backup").join("kh2_first.pkg"), "original déplacé").unwrap();
        let b = reprendre_apres_coupure(&jeu, ID, &mut l, &vu("100"), abri()).unwrap();
        assert!(!im.join("backup").exists(), "backup/ vidé puis retiré : il ne bloque plus");
        assert!(verifier_backup(&jeu, "Image/en", &cibles()).is_ok());
        assert_eq!(b.laisses, 0);
        // Sortie, provisoire (kh2_fifth.pkg valait l'original, pas remis), le fichier de backup/, backup/ lui-même.
        assert_eq!((b.remis, b.retires), (2, 4));
        assert!(!im.join("kh2_fifth.pkg.frogtend-tmp").exists() && !im.join("kh2_first_20261230101500.pkg").exists());
        let restes = dossier_collection(&jeu).join("kingdomhearts2finalmix").join("restes");
        let dossiers: Vec<PathBuf> = std::fs::read_dir(&restes).unwrap().flatten().map(|e| e.path()).collect();
        assert_eq!(dossiers.len(), 1);
        for n in ["kh2_first.pkg", "kh2_first_20261230101500.pkg", "kh2_fifth.pkg.frogtend-tmp"] {
            assert!(dossiers[0].join(n).is_file(), "{n} déplacé, jamais effacé");
        }
        assert_eq!(std::fs::read_to_string(dossiers[0].join("kh2_first.pkg")).unwrap(), "original déplacé");
        // Un fichier de backup/ présent AVANT la marque reste, et bloque toujours.
        let (_d3, jeu3) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l3 = ligne_gardee(&jeu3);
        let b3 = jeu3.join("Image").join("en").join("backup");
        std::fs::create_dir_all(&b3).unwrap();
        std::fs::write(b3.join("kh2_first.pkg"), "à la personne").unwrap();
        let etat = EtatGeste { geste: Geste::Appel, debut_s: maintenant_s() - 5, langue: "Image/en".into(), cibles: cibles(), backup_existait: true, noms_avant: vec![], noms_backup_avant: vec!["kh2_first.pkg".into()] };
        ecrire_marque(&jeu3, &mut l3, &etat).unwrap();
        let r3 = reprendre_apres_coupure(&jeu3, ID, &mut l3, &vu("100"), abri()).unwrap();
        assert!(b3.join("kh2_first.pkg").exists() && r3.laisses == 1);
        assert_eq!(verifier_backup(&jeu3, "Image/en", &cibles()).unwrap_err().to_string(), BACKUP_DEJA_REMPLI);
        // Un backup/ qui existait AVANT le geste : jamais retiré, même vide.
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l2 = ligne_gardee(&jeu2);
        std::fs::create_dir_all(jeu2.join("Image").join("en").join("backup")).unwrap();
        let etat = EtatGeste { geste: Geste::Appel, debut_s: maintenant_s() - 5, langue: "Image/en".into(), cibles: cibles(), backup_existait: true, noms_avant: vec![], noms_backup_avant: vec![] };
        ecrire_marque(&jeu2, &mut l2, &etat).unwrap();
        reprendre_apres_coupure(&jeu2, ID, &mut l2, &vu("100"), abri()).unwrap();
        assert!(jeu2.join("Image").join("en").join("backup").is_dir());
    }

    #[test]
    fn reprise_refusee_si_l_original_est_abime_ou_le_jeu_mis_a_jour_et_la_marque_reste() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        couper_pendant_l_appel(&jeu, &mut l);
        assert_eq!(reprendre_apres_coupure(&jeu, ID, &mut l, &vu("101"), abri()).unwrap_err().to_string(), VERSION_CHANGEE);
        let o = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        std::fs::write(o.join("kh2_first.pkg"), "abîmé").unwrap();
        assert_eq!(reprendre_apres_coupure(&jeu, ID, &mut l, &vu("100"), abri()).unwrap_err().to_string(), ORIGINAL_ABIME);
        assert!(lire_etat(&jeu, "kingdomhearts2finalmix").is_some(), "la marque reste");
        assert!(jeu.join("Image").join("en").join("kh2_first_20261230101500.pkg").exists(), "aucun reste retiré");
    }

    #[test]
    fn reprise_sans_etat_lisible_remet_mais_ne_retire_rien() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        couper_pendant_l_appel(&jeu, &mut l);
        std::fs::write(fichier_etat(&jeu, "kingdomhearts2finalmix").unwrap(), "illisible").unwrap();
        let b = reprendre_apres_coupure(&jeu, ID, &mut l, &vu("100"), abri()).unwrap();
        assert_eq!((b.remis, b.retires), (2, 0));
        assert!(jeu.join("Image").join("en").join("kh2_first_20261230101500.pkg").exists());
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "origine en kh2_first pkg");
    }

    #[test]
    fn marque_trafiquee_ou_hors_regles_refusee() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        for e in [
            EtatGeste { geste: Geste::Appel, debut_s: 1000, langue: "Image/en".into(), cibles: cibles(), backup_existait: false, noms_avant: vec![], noms_backup_avant: vec![] },
            EtatGeste { geste: Geste::Appel, debut_s: maintenant_s(), langue: "Image/fr".into(), cibles: cibles(), backup_existait: false, noms_avant: vec![], noms_backup_avant: vec![] },
            EtatGeste { geste: Geste::Appel, debut_s: maintenant_s(), langue: "Image/en".into(), cibles: vec!["../x".into()], backup_existait: false, noms_avant: vec![], noms_backup_avant: vec![] },
        ] {
            assert!(ecrire_marque(&jeu, &mut l, &e).is_err());
        }
        assert!(lire_etat(&jeu, "kingdomhearts2finalmix").is_none());
    }

    #[test]
    fn restes_reconnus_seulement_a_leur_forme() {
        let c = cibles();
        assert!(reste_de_l_outil("kh2_first_20261230101500.pkg", &c));
        assert!(reste_de_l_outil("KH2_FIRST_2026-12-30_10-15.HED", &c));
        assert!(!reste_de_l_outil("kh2_first.pkg", &c));
        assert!(!reste_de_l_outil("kh2_first_notes.pkg", &c));
        assert!(!reste_de_l_outil("kh2_first_12.pkg", &c), "trop peu de chiffres");
        assert!(!reste_de_l_outil("kh2_second_20261230101500.pkg", &c), "pas une cible de ce geste");
        assert!(!reste_de_l_outil("kh2_first_20261230101500.txt", &c));
        assert!(provisoire_de_frogtend("kh2_first.hed.frogtend-tmp", &c));
        assert!(!provisoire_de_frogtend("autre.pkg.frogtend-tmp", &c));
    }
}
