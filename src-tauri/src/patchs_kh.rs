//! Contrat 1.79 partie B (30/12), ÉTAPE 1 : les patchs de Kingdom Hearts (`.kh2pcpatch`…) — l'ORIGINAL GARDÉ et la
//! LIGNE des patchs, sans lancer aucun programme. ÉTAPE 2 : le dialogue avec KHPCPatchManager ([`appeler_ligne`], par
//! le lanceur à dialogue de `mods_construction`), la relecture des plans avant de rejouer, l'archive d'un patch et la
//! reprise au démarrage — rien n'est encore ouvert : l'action `patcher_collection` est lue strictement, puis REFUSÉE
//! (« attend la suite ») tant que Seb ne l'a pas essayée avec nous. LuaBackend (étape 3) viendra après.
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
pub(crate) fn fichier_ordinaire(p: &Path) -> bool {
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
    /// Le patch est RÉSERVÉ (public autre que `tous`) : aucune ligne d'écran n'est rendue pour un appel de la ligne.
    /// Absent (ligne écrite avant ce champ) : réservé, par prudence.
    #[serde(default = "vrai")]
    pub reserve: bool,
}

fn vrai() -> bool {
    true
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
    /// Comment l'intégrité a été confirmée (besoin 96 : seule une vérification Steam VUE fait une référence).
    #[serde(default)]
    pub par: ParIntegrite,
    /// `par` = [`ParIntegrite::Firehouse`] : les empreintes de référence (vérifiées sur le disque à la confirmation) que
    /// chaque copie d'original EXIGE ensuite ; vide sinon.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<EmpreinteFichier>,
    /// `par` = [`ParIntegrite::Steam`] : la taille et la date de chaque fichier de cible du sous-jeu, relevées au
    /// « fini » vu en entier. Une copie ne vaut « vérifiée » que si chaque fichier copié est INCHANGÉ depuis ce relevé
    /// (sinon : la parole de la personne) — jamais des octets lus des heures après sans le savoir.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub releve: Vec<ReleveFichier>,
}

/// Un fichier de cible relevé au « fini » d'une vérification Steam (besoin 96).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleveFichier {
    /// `Image/en` ou `Image/dt`.
    pub langue: String,
    pub fichier: String,
    pub taille: u64,
    /// La date de modification, en millisecondes depuis 1970.
    pub modifie_ms: u64,
}

/// Au plus ce nombre de fichiers relevés.
pub const RELEVE_INTEGRITE_MAX: usize = 256;

fn date_ms(m: &std::fs::Metadata) -> Option<u64> {
    m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64)
}

/// Besoin 96 : relève la taille et la date de chaque fichier de cible de ce sous-jeu (`.pkg`/`.hed` de son préfixe),
/// dans chaque langue présente. Lecture seule ; un lien : ignoré.
pub fn relever_apres_verification(jeu: &Path, sous_jeu: &str) -> Vec<ReleveFichier> {
    let Some(sj) = crate::originaux_kh::sous_jeu_contrat(sous_jeu) else { return vec![] };
    let mut r = Vec::new();
    for langue in LANGUES {
        let d = dossier_langue(jeu, langue);
        if crate::garde::lien_entre(jeu, &d) {
            continue;
        }
        let Ok(l) = std::fs::read_dir(&d) else { continue };
        for e in l.flatten() {
            let nom = e.file_name().to_string_lossy().into_owned();
            if crate::originaux_kh::sous_jeu_du_nom(&nom) != Some(sj) {
                continue;
            }
            let p = e.path();
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            if !m.is_file() || crate::garde::est_un_lien(&p) {
                continue;
            }
            if let Some(ms) = date_ms(&m) {
                r.push(ReleveFichier { langue: langue.to_string(), fichier: nom, taille: m.len(), modifie_ms: ms });
            }
        }
    }
    r.sort_by(|a, b| (&a.langue, &a.fichier).cmp(&(&b.langue, &b.fichier)));
    r.truncate(RELEVE_INTEGRITE_MAX);
    r
}

/// Le fichier du jeu est-il INCHANGÉ (taille, date) depuis le relevé de la vérification Steam ?
fn inchange_depuis_releve(i: &IntegriteConfirmee, langue: &str, fichier: &str, p: &Path) -> bool {
    let Some(r) = i.releve.iter().find(|r| r.langue == langue && r.fichier.eq_ignore_ascii_case(fichier)) else { return false };
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() == r.taille && date_ms(&m) == Some(r.modifie_ms))
}

/// Besoin 96 : ce que vaut une copie faite sous cette confirmation : `Steam` seulement si chaque fichier copié est
/// inchangé depuis le relevé du « fini » ; sinon la parole de la personne. Les autres confirmations : telles quelles.
fn par_de_la_copie(ligne: &LigneKh, jeu: &Path, langue: &str, fichiers: &[String]) -> ParIntegrite {
    match &ligne.integrite {
        Some(i) if i.par == ParIntegrite::Steam => {
            let d = dossier_langue(jeu, langue);
            if !fichiers.is_empty() && fichiers.iter().all(|f| inchange_depuis_releve(i, langue, f, &d.join(f))) {
                ParIntegrite::Steam
            } else {
                ParIntegrite::Personne
            }
        }
        Some(i) => i.par,
        None => ParIntegrite::Personne,
    }
}

/// Besoin 96 : une confirmation « par Firehouse » ne vaut que pour les fichiers dont elle porte la référence ; les
/// autres confirmations couvrent tout.
pub fn confirmation_couvre(ligne: &LigneKh, fichiers: &[String]) -> bool {
    match &ligne.integrite {
        Some(i) if i.par == ParIntegrite::Firehouse => fichiers.iter().all(|f| i.references.iter().any(|r| r.fichier.eq_ignore_ascii_case(f))),
        _ => true,
    }
}

/// Comment l'intégrité des fichiers d'origine a été confirmée (besoin 96).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParIntegrite {
    /// La parole de la personne : Epic, ou le repli des 10 minutes sans vérification Steam vue.
    #[default]
    Personne,
    /// Une vérification Steam vue en entier (bit « vérification », puis retour à « installé »).
    Steam,
    /// Les fichiers valent, à l'octet près, les empreintes de référence de Firehouse (contrat 1.79 § F.9).
    Firehouse,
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
    /// Besoin 96 : comment l'intégrité a été confirmée pour TOUS les originaux notés (la plus faible quand des copies
    /// successives diffèrent : la parole de la personne) ; `None` (ligne d'avant) : inconnu, rien n'est envoyé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub originaux_par: Option<ParIntegrite>,
}

/// Besoin 96 : ce que valent les originaux après une copie faite `par` cette confirmation, sachant ce que valaient ceux
/// déjà gardés (`avant`, `None` s'il n'y en avait aucun) : jamais plus que la plus faible des deux.
pub fn par_apres_copie(deja: bool, avant: Option<ParIntegrite>, par: ParIntegrite) -> Option<ParIntegrite> {
    match (deja, avant) {
        (false, _) => Some(par),
        (true, Some(a)) if a == par => Some(par),
        (true, None) => None,
        (true, Some(_)) => Some(ParIntegrite::Personne),
    }
}

/// Le dossier des patchs de la collection (dans le dossier de Frogtend du jeu, que les mods ne touchent jamais).
pub fn dossier_collection(jeu: &Path) -> PathBuf {
    jeu.join("Frogtend").join("patchs_kh")
}

/// Le dossier d'un sous-jeu (`sous_jeu` connu : sinon `None`).
pub(crate) fn dossier_sous_jeu(jeu: &Path, sous_jeu: &str) -> Resultat<PathBuf> {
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
        && l.integrite.as_ref().is_none_or(|i| {
            court(&i.buildid)
                && le_sur(&i.le)
                && empreintes_saines(&i.references)
                && (i.par == ParIntegrite::Firehouse) == !i.references.is_empty()
                && (i.par == ParIntegrite::Steam || i.releve.is_empty())
                && i.releve.len() <= RELEVE_INTEGRITE_MAX
                && i.releve.iter().all(|r| LANGUES.contains(&r.langue.as_str()) && fichier_cible_sur(&r.fichier))
        })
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

/// Le patch de la ligne servi par ce plan, posé par ce profil ; `reserve` : le `public` du mod local n'est pas `tous`.
pub fn patch_pose(p: &PatchServi, profil: &str, reserve: bool) -> PatchPose {
    PatchPose { mod_local: p.mod_local.clone(), rang: p.rang, sha256: p.sha256.clone(), taille_octets: p.taille_octets, profil: profil.into(), reserve }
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
        // Besoin 96 : reconnue par Firehouse pour d'AUTRES fichiers : à vérifier (la reconnaissance sera retentée).
        Some(i) if i.buildid == vu.buildid && integrite_fraiche(i, maintenant) && confirmation_couvre(ligne, &manquants) => EtatOriginaux::ACopier { fichiers: manquants },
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
    confirmer_integrite_par(jeu, ligne, vu, quand, maintenant, ParIntegrite::Personne, Vec::new())
}

/// Besoin 96 : la confirmation d'une vérification Steam VUE en entier, avec le relevé des fichiers fait au PREMIER
/// « fini » vu (`SuiviSteam::observer_avec`) : un fichier changé depuis fera valoir la copie « sur parole ».
pub fn confirmer_integrite_steam(jeu: &Path, ligne: &mut LigneKh, vu: &VersionJeu, quand: &str, maintenant: u64, releve: Vec<ReleveFichier>) -> Resultat<()> {
    let mut releve = releve;
    releve.truncate(RELEVE_INTEGRITE_MAX);
    confirmer_integrite_par(jeu, ligne, vu, quand, maintenant, ParIntegrite::Steam, Vec::new())?;
    if let Some(i) = ligne.integrite.as_mut() {
        i.releve = releve;
    }
    ecrire_ligne(jeu, ligne)
}

/// [`confirmer_integrite_a`] en disant COMMENT (besoin 96). `Firehouse` exige ses empreintes de référence (non vides) ;
/// les autres n'en portent aucune.
pub fn confirmer_integrite_par(jeu: &Path, ligne: &mut LigneKh, vu: &VersionJeu, quand: &str, maintenant: u64, par: ParIntegrite, references: Vec<EmpreinteFichier>) -> Resultat<()> {
    if !le_sur(quand) || maintenant == 0 || (par == ParIntegrite::Firehouse) == references.is_empty() {
        return Err(Erreur::Refus(LIGNE_ILLISIBLE.into()));
    }
    ligne.integrite = Some(IntegriteConfirmee { buildid: vu.buildid.clone(), le: quand.into(), le_s: maintenant, par, references, releve: Vec::new() });
    ecrire_ligne(jeu, ligne)
}

/// Besoin 96 : l'empreinte EXIGÉE pour la copie de ce fichier d'origine — celle de la référence de Firehouse quand
/// l'intégrité a été reconnue par elle (un fichier sans référence : refus) ; sinon aucune (la boutique fait foi).
fn exigee(ligne: &LigneKh, fichier: &str) -> Resultat<Option<String>> {
    match &ligne.integrite {
        Some(i) if i.par == ParIntegrite::Firehouse => {
            i.references.iter().find(|r| r.fichier.eq_ignore_ascii_case(fichier)).map(|r| Some(r.sha256.clone())).ok_or_else(|| Erreur::Refus(INTEGRITE_A_VERIFIER.into()))
        }
        _ => Ok(None),
    }
}

/// Une copie refusée parce qu'un fichier ne vaut plus la référence de Firehouse : la confirmation est retirée (il
/// faudra la vérification de la boutique), la ligne réécrite, et le refus dit de vérifier l'intégrité.
fn oublier_reconnaissance(jeu: &Path, ligne: &mut LigneKh, e: Erreur) -> Erreur {
    if ligne.integrite.as_ref().is_some_and(|i| i.par == ParIntegrite::Firehouse) && matches!(&e, Erreur::Refus(m) if m == ORIGINAL_ABIME || m == INTEGRITE_A_VERIFIER) {
        ligne.integrite = None;
        let _ = ecrire_ligne(jeu, ligne);
        return Erreur::Refus(INTEGRITE_A_VERIFIER.into());
    }
    e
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
    copier_verifie_si(source, dest, attendu, ecrasement, &|| true)
}

/// [`copier_verifie`], avec `libre` revérifié JUSTE avant le renommage (le jeu a pu s'ouvrir pendant la copie) : faux,
/// refus [`JEU_OUVERT`], le provisoire est retiré et `dest` n'est pas touché.
fn copier_verifie_si(source: &Path, dest: &Path, attendu: Option<&str>, ecrasement: Ecrasement, libre: &dyn Fn() -> bool) -> Resultat<(String, u64)> {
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
        if !libre() {
            return Err(Erreur::Refus(JEU_OUVERT.into()));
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
    let par = par_de_la_copie(ligne, jeu, &langue, &a_copier);
    let par_final = par_apres_copie(!ligne.originaux.is_empty(), ligne.originaux_par, par);
    // Besoin 96 : reconnue par Firehouse, chaque fichier doit valoir SA référence (sinon rien de plus n'est copié).
    let attendus: Resultat<Vec<Option<String>>> = a_copier.iter().map(|f| exigee(ligne, f)).collect();
    let attendus = match attendus {
        Ok(a) => a,
        Err(e) => return Err(oublier_reconnaissance(jeu, ligne, e)),
    };
    if ligne.originaux.is_empty() {
        ligne.steam_buildid = vu.buildid.clone();
        ligne.version_exe = vu.version_exe.clone();
    }
    for (f, attendu) in a_copier.iter().zip(attendus) {
        let (sha256, taille) = match copier_verifie(&source.join(f), &dest.join(f), attendu.as_deref(), Ecrasement::Jamais) {
            Ok(x) => x,
            Err(e) => return Err(oublier_reconnaissance(jeu, ligne, e)),
        };
        ligne.originaux.push(EmpreinteFichier { fichier: f.clone(), taille, sha256 });
        ligne.originaux_par = par_final;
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
    let attendus: Resultat<Vec<Option<String>>> = fichiers.iter().map(|f| exigee(ligne, f)).collect();
    let attendus = match attendus {
        Ok(a) => a,
        Err(e) => return Err(oublier_reconnaissance(jeu, ligne, e)),
    };
    let par_neufs = par_de_la_copie(ligne, jeu, &langue, &fichiers);
    for (f, attendu) in fichiers.iter().zip(attendus) {
        let dans_le_jeu = source.join(f);
        let sha_actuel = crate::sauvegarde::empreinte(&dans_le_jeu)?;
        // Besoin 96 : reconnue par Firehouse, le fichier du jeu doit valoir sa référence (rien n'est échangé sinon).
        if attendu.as_deref().is_some_and(|a| a != sha_actuel) {
            return Err(oublier_reconnaissance(jeu, ligne, Erreur::Refus(ORIGINAL_ABIME.into())));
        }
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
    l.originaux_par = Some(par_neufs);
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

    /// Pour la REPRISE automatique (au démarrage) : le même abri, mais le choix « continuer sans abri » n'est JAMAIS
    /// consommé (il vaut pour une action que la personne vient de demander). Abri impossible : pas de preuve, la marque
    /// reste, rien n'est remis (le prochain geste de la personne le dira : [`GESTE_A_REPRENDRE`]).
    pub async fn pour_reprise(noyau: &crate::noyau::Noyau, jeu_id: i64, steam: bool) -> Resultat<Self> {
        crate::commandes::abriter_tout_selon(noyau, jeu_id, steam, crate::commandes::ChoixSansAbri::Jamais).await?;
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
    faire_remise_si(r, &|| true)
}

/// [`faire_remise`] pour la reprise : `libre` (le jeu fermé, sa boutique prête) revérifié juste avant CHAQUE copie et
/// juste avant CHAQUE renommage d'une cible — le contrôle des empreintes a pu durer des minutes. Faux : refus
/// [`JEU_OUVERT`], la marque reste (la reprise sera retentée).
fn faire_remise_si(r: &Remise, libre: &dyn Fn() -> bool) -> Resultat<usize> {
    for (copie, cible, sha) in &r.a_remettre {
        if !libre() {
            return Err(Erreur::Refus(JEU_OUVERT.into()));
        }
        copier_verifie_si(copie, cible, Some(sha), Ecrasement::Permis, libre)?;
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
/// - dans `backup/` : ce que KHPCPatchManager y a mis pendant NOTRE appel, reconnu par le NOM seul — absent des noms
///   relevés avant la marque, et qui commence par une cible. Pas de condition de date : l'outil y DÉPLACE l'original,
///   qui garde sa date d'origine. Un fichier présent avant la marque reste (et bloque toujours) ;
/// - `backup/` lui-même, seulement s'il n'existait pas avant, s'il est daté après la marque ET vide.
///
/// Rend (retirés, laissés).
pub fn nettoyer_restes(jeu: &Path, sous_jeu: &str, etat: &EtatGeste) -> (usize, usize) {
    let image = dossier_langue(jeu, &etat.langue);
    if crate::garde::lien_entre(jeu, &image) {
        return (0, 0);
    }
    let (mut retires, mut laisses) = (0, 0);
    let mut deplacer = |p: &Path, m: &std::fs::Metadata, nouveau: bool, dater: bool| {
        let apres_marque = !dater || date_s(m.modified()).is_some_and(|d| d >= etat.debut_s);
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
            deplacer(&p, &m, nouveau, true);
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
                // Le nom seul : un original DÉPLACÉ dans backup/ par l'outil garde sa date d'origine.
                deplacer(&p, &m, nouveau, false);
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
    reprendre_un(jeu, jeu_id, ligne, vu, &abri, &|| true)
}

/// [`reprendre_apres_coupure`] avec une preuve d'abri prêtée (la reprise de TOUS les sous-jeux d'un même jeu, d'un
/// seul abri : [`reprendre_tout`]).
/// `libre` : le jeu peut-il être écrit À L'INSTANT — revérifié avant chaque copie et chaque renommage d'une cible, et
/// avant de déplacer les restes (faux : refus [`JEU_OUVERT`], la marque reste).
fn reprendre_un(jeu: &Path, jeu_id: i64, ligne: &mut LigneKh, vu: &VersionJeu, abri: &AbriFait, libre: &dyn Fn() -> bool) -> Resultat<Reprise> {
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
        bilan.remis = faire_remise_si(&r, libre)?;
    }
    if !libre() {
        return Err(Erreur::Refus(JEU_OUVERT.into()));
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

/// Les sous-jeux de ce jeu dont un geste a été interrompu (marque dans la ligne, ou état écrit).
pub fn sous_jeux_interrompus(jeu: &Path) -> Vec<String> {
    EXTENSIONS
        .iter()
        .map(|(_, s)| *s)
        .filter(|s| matches!(lire_ligne(jeu, s), Ok(Some(l)) if l.en_cours.is_some()) || lire_etat(jeu, s).is_some())
        .map(String::from)
        .collect()
}

/// Au démarrage (là où les constructions interrompues sont défaites) : chaque geste interrompu sur les patchs de ce jeu
/// est repris, d'un seul abri ; RIEN n'est lancé. Rend le journal (identifiants et nombres seulement).
/// `version` : la version vue de chaque sous-jeu ([`version_du_sous_jeu`]) ; `libre` : le jeu peut-il être écrit À
/// L'INSTANT (fermé, boutique prête) — revérifié juste avant CHAQUE geste, l'abri ayant pu durer.
pub fn reprendre_tout(jeu: &Path, jeu_id: i64, version: &dyn Fn(&str) -> VersionJeu, libre: &dyn Fn() -> bool, abri: AbriFait) -> BilanReprise {
    let mut bilan = BilanReprise::default();
    let journal = &mut bilan.journal;
    for s in sous_jeux_interrompus(jeu) {
        if !libre() {
            journal.push(format!("{s} reprise jeu ouvert, marque gardee"));
            bilan.a_retenter = true;
            continue;
        }
        let vu = &version(&s);
        let mut l = match lire_ligne(jeu, &s) {
            Ok(Some(l)) => l,
            Ok(None) => nouvelle_ligne(&s),
            Err(_) => {
                journal.push(format!("{s} reprise ligne illisible"));
                continue;
            }
        };
        match reprendre_un(jeu, jeu_id, &mut l, vu, &abri, libre) {
            Ok(b) => journal.push(format!("{s} reprise remis {} retires {} laisses {}", b.remis, b.retires, b.laisses)),
            // Le jeu ouvert PENDANT la reprise : la marque reste, la reprise sera retentée (jamais perdue).
            Err(Erreur::Refus(m)) if m == JEU_OUVERT => {
                journal.push(format!("{s} reprise jeu ouvert, marque gardee"));
                bilan.a_retenter = true;
            }
            Err(_) => journal.push(format!("{s} reprise refusee")),
        }
    }
    bilan
}

/// Le bilan de [`reprendre_tout`] : le journal (identifiants et nombres) et `a_retenter` — un sous-jeu n'a pas pu être
/// repris parce que le jeu était (ou s'est) ouvert : la tentative est oubliée, la reprise revient à l'affichage suivant.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BilanReprise {
    pub journal: Vec<String>,
    pub a_retenter: bool,
}

// ---------------------------------------------------------------------------------------------------------------
// ÉTAPE 2 (contrat F.3, étapes 4 à 6) : l'appel de KHPCPatchManager, par le lanceur à dialogue
// (`mods_construction::LanceurDialogue`). Rien de tout cela n'est ouvert à la personne : l'action `patcher_collection`
// reste refusée dans le plan (`attend_la_suite`) tant que Seb ne l'a pas essayée avec nous.
// ---------------------------------------------------------------------------------------------------------------

/// Frogtend tourne en administrateur : l'outil hériterait de ces droits.
pub const FROGTEND_ADMIN: &str = "Frogtend tourne en administrateur : il ne lance pas l'outil des patchs avec ces droits. Relance Frogtend normalement. Rien n'est fait.";

/// Le jeu est ouvert.
pub const JEU_OUVERT: &str = "Le jeu est ouvert : ferme-le avant de poser les patchs. Rien n'est fait.";

/// L'outil n'est plus celui que Frogtend a installé.
pub const OUTIL_MODIFIE: &str = "L'outil des patchs (KHPCPatchManager) n'est plus celui que Frogtend a installé, ou un autre programme est à côté de lui : il n'est pas lancé. Réinstalle-le depuis « Mes mods ».";

/// Le dossier à donner à l'outil n'est pas en caractères simples.
pub const CHEMIN_NON_ASCII: &str = "Le chemin du dossier du jeu contient des lettres accentuées ou des caractères spéciaux : l'outil des patchs ne saurait pas le lire. Rien n'est fait. Déplace le jeu dans un dossier au nom simple (sans accents).";

/// Un patch de la ligne n'est plus servi à ce profil (404 ou refus) : message NEUTRE.
pub const PATCH_INDISPONIBLE: &str = "Un patch de ce jeu n'est plus disponible pour ce profil : la ligne de patchs n'est pas rejouée. Rien n'est changé.";

/// Un patch de la ligne a changé chez Firehouse : nouvel accord.
pub const NOUVEL_ACCORD: &str = "Un patch de ce jeu a changé chez Firehouse depuis ton accord : relis ce qui sera posé avant de dire oui. Rien n'est changé.";

/// L'appel n'a pas abouti (les fichiers d'origine sont remis).
pub const APPEL_ECHOUE: &str = "La pose des patchs n'a pas abouti : les fichiers d'origine du jeu sont remis.";

/// Un fichier hors des cibles a changé, pour un jeu qui n'est pas de Steam (jamais parler de Steam à un jeu Epic).
pub const FICHIER_HORS_CIBLES_AUTRE: &str = "Un fichier du jeu que ce patch ne devait pas toucher a changé : Frogtend s'arrête. Fais vérifier les fichiers du jeu par sa boutique (dans Epic : « Gérer » puis « Vérifier »).";

/// Le jeu a été ouvert pendant la préparation.
pub const JEU_OUVERT_PENDANT: &str = "Le jeu a été ouvert pendant la préparation des patchs : rien n'est lancé, les fichiers d'origine sont remis.";

/// Le message d'un code d'échec de [`FinAppel`] ; `steam` : le jeu est un jeu Steam.
pub fn message_echec(code: &str, steam: bool) -> &'static str {
    match code {
        "outil_modifie" => OUTIL_MODIFIE,
        "hors_cibles" if steam => FICHIER_HORS_CIBLES,
        "hors_cibles" => FICHIER_HORS_CIBLES_AUTRE,
        "eleve" => FROGTEND_ADMIN,
        "jeu_ouvert" => JEU_OUVERT_PENDANT,
        _ => APPEL_ECHOUE,
    }
}

/// Le programme de chaque sous-jeu, à la racine de la collection (sa `ProductVersion` dit la version du jeu hors
/// Steam). À confirmer sur le dossier de Seb au premier essai.
pub fn exe_du_sous_jeu(sous_jeu: &str) -> Option<&'static str> {
    match sous_jeu {
        "kingdomheartsfinalmix" => Some("KINGDOM HEARTS FINAL MIX.exe"),
        "kingdomhearts2finalmix" => Some("KINGDOM HEARTS II FINAL MIX.exe"),
        "kingdomheartsbirthbysleepfinalmix" => Some("KINGDOM HEARTS Birth by Sleep FINAL MIX.exe"),
        "kingdomheartsrechainofmemories" => Some("KINGDOM HEARTS Re_Chain of Memories.exe"),
        _ => None,
    }
}

/// La version d'un sous-jeu vue maintenant : le buildid Steam (s'il y en a un) ET la version de son programme (lue sans
/// l'exécuter ; un lien : inconnue).
pub fn version_du_sous_jeu(jeu: &Path, sous_jeu: &str, buildid: Option<String>) -> VersionJeu {
    let version_exe = exe_du_sous_jeu(sous_jeu).map(|e| jeu.join(e)).filter(|p| !crate::garde::lien_entre(jeu, p) && fichier_ordinaire(p)).and_then(|p| crate::mods::version_produit(&p));
    VersionJeu { buildid, version_exe }
}

/// Les reprises déjà tentées dans cette session de Frogtend : jeu → signature des gestes interrompus.
static REPRISES_TENTEES: std::sync::Mutex<std::collections::BTreeMap<i64, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// La signature des gestes interrompus d'un jeu : par sous-jeu, le CONTENU de son état (`en_cours.json`) et la marque de
/// sa ligne — jamais une date ni une taille de `ligne.json`, qu'une reprise refusée peut réécrire (la réparation des
/// originaux) sans que le geste interrompu ait changé. Elle change seulement si un NOUVEAU geste est interrompu.
pub fn signature_interruptions(jeu: &Path) -> String {
    use std::hash::{Hash, Hasher};
    sous_jeux_interrompus(jeu)
        .iter()
        .map(|s| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            fichier_etat(jeu, s).ok().filter(|f| std::fs::metadata(f).is_ok_and(|m| m.len() <= 4 * 1024 * 1024)).and_then(|f| std::fs::read(f).ok()).hash(&mut h);
            let marque = lire_ligne(jeu, s).ok().flatten().and_then(|l| l.en_cours).map(|g| format!("{g:?}"));
            format!("{s}:{:016x}:{:?}", h.finish(), marque)
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// La reprise de ce jeu a-t-elle déjà été tentée dans cette session avec cette signature ?
pub fn reprise_deja_tentee(jeu_id: i64, signature: &str) -> bool {
    REPRISES_TENTEES.lock().map(|t| t.get(&jeu_id).is_some_and(|s| s == signature)).unwrap_or(true)
}

fn noter_reprise(jeu_id: i64, signature: &str) {
    if let Ok(mut t) = REPRISES_TENTEES.lock() {
        t.insert(jeu_id, signature.to_string());
    }
}

fn oublier_reprise(jeu_id: i64) {
    if let Ok(mut t) = REPRISES_TENTEES.lock() {
        t.remove(&jeu_id);
    }
}

/// Le déroulé d'une reprise au démarrage (`mods_installes`, appelé à chaque affichage) : tentée qu'UNE fois par session
/// et par jeu (ou de nouveau si la signature change), jamais un abri des parties à chaque affichage — MAIS une reprise
/// utile n'est jamais perdue. La tentative n'est notée qu'APRÈS l'occupation du jeu (`occuper`) ; elle est OUBLIÉE (la
/// reprise revient à l'affichage suivant) si l'abri échoue, si la reprise s'arrête, ou si le jeu était ou s'est ouvert
/// (`a_retenter`). Rend le journal, ou `None` si rien n'est tenté.
pub async fn tenter_reprise<G, FA, FR>(jeu_id: i64, signature: &str, occuper: impl FnOnce() -> Option<G>, abriter: impl FnOnce() -> FA, reprendre: impl FnOnce(AbriFait) -> FR) -> Option<Vec<String>>
where
    FA: std::future::Future<Output = Resultat<AbriFait>>,
    FR: std::future::Future<Output = Option<BilanReprise>>,
{
    if reprise_deja_tentee(jeu_id, signature) {
        return None;
    }
    let _occupe = occuper()?;
    // Relu une fois occupé : une autre voie a pu la tenter entre-temps.
    if reprise_deja_tentee(jeu_id, signature) {
        return None;
    }
    noter_reprise(jeu_id, signature);
    let abri = match abriter().await {
        Ok(a) => a,
        Err(_) => {
            oublier_reprise(jeu_id);
            return Some(vec!["patchs reprise sans abri, rien n'est remis".into()]);
        }
    };
    match reprendre(abri).await {
        Some(b) => {
            if b.a_retenter {
                oublier_reprise(jeu_id);
            }
            Some(b.journal)
        }
        None => {
            oublier_reprise(jeu_id);
            Some(vec!["patchs reprise arretee".into()])
        }
    }
}

/// La taille de `restes/` d'un sous-jeu (jamais nettoyé seul : l'interface proposera de le vider, avec un accord). Les
/// liens ne sont pas suivis ; plafonné en nombre d'entrées.
pub fn taille_restes(jeu: &Path, sous_jeu: &str) -> u64 {
    let Ok(d) = dossier_sous_jeu(jeu, sous_jeu) else { return 0 };
    let mut pile = vec![d.join("restes")];
    let (mut total, mut vus) = (0u64, 0usize);
    while let Some(d) = pile.pop() {
        if crate::garde::est_un_lien(&d) {
            continue;
        }
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            vus += 1;
            if vus > RELEVE_MAX {
                return total;
            }
            let p = e.path();
            match std::fs::symlink_metadata(&p) {
                Ok(m) if m.is_dir() && !crate::garde::est_un_lien(&p) => pile.push(p),
                Ok(m) if m.is_file() => total = total.saturating_add(m.len()),
                _ => {}
            }
        }
    }
    total
}

/// L'état des patchs d'un sous-jeu sur ce PC (pour l'interface : nombres seulement, jamais un nom de patch).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct EtatSousJeu {
    pub sous_jeu: String,
    pub patchs: usize,
    pub a_rejouer: bool,
    pub interrompu: bool,
    /// Les octets gardés dans `restes/` (à vider plus tard, avec un accord).
    pub restes_octets: u64,
}

/// L'état d'un sous-jeu (ligne illisible : refus).
pub fn etat_sous_jeu(jeu: &Path, sous_jeu: &str) -> Resultat<EtatSousJeu> {
    let l = lire_ligne(jeu, sous_jeu)?.unwrap_or_else(|| nouvelle_ligne(sous_jeu));
    Ok(EtatSousJeu { sous_jeu: sous_jeu.into(), patchs: l.patchs.len(), a_rejouer: l.a_rejouer, interrompu: l.en_cours.is_some() || lire_etat(jeu, sous_jeu).is_some(), restes_octets: taille_restes(jeu, sous_jeu) })
}

/// Au plus ce nombre de lignes d'écran rendues après un échec.
pub const LIGNES_ECRAN_MAX: usize = 12;

/// Une ligne d'écran rendue, au plus (caractères).
pub const LIGNE_ECRAN_MAX: usize = 240;

/// Une ligne sans fin de ligne n'est gardée qu'à ce plafond (octets) : au-delà, elle est lue comme une ligne.
const EN_COURS_MAX: usize = 64 * 1024;

/// Le dialogue avec KHPCPatchManager (contrat F.3 étape 5) : la QUESTION est cherchée dans le tampon, sans attendre de
/// fin de ligne (« please drag your » s'affiche sans retour à la ligne) ; la première fois, le chemin absolu du dossier
/// choisi est écrit, puis `\r\n` ; une seconde fois (l'outil n'a pas reconnu le dossier et redemande), arrêt. Dès la
/// réussite (« Done! ») ou un échec écrit, une ligne vide libère le `ReadLine` final. Les dernières lignes d'écran sont
/// gardées (plafonnées), jamais journalisées.
pub struct Conversation {
    question: Vec<u8>,
    succes: String,
    echecs: Vec<String>,
    reponse: Vec<u8>,
    en_cours: [Vec<u8>; 2],
    /// Le nombre de fois où la question a été posée.
    pub questions: u32,
    /// La ligne de réussite a été lue.
    pub succes_vu: bool,
    /// Une ligne contient l'un des échecs.
    pub echec_vu: bool,
    libere: bool,
    ecran: std::collections::VecDeque<String>,
}

fn chercher(tampon: &[u8], motif: &[u8]) -> Option<usize> {
    if motif.is_empty() || tampon.len() < motif.len() {
        return None;
    }
    tampon.windows(motif.len()).position(|w| w == motif)
}

impl Conversation {
    /// `dossier` : le chemin absolu du dossier choisi, déjà vérifié par [`chemin_repondable`].
    pub fn new(question: &str, succes: &str, echecs: &[String], dossier: &[u8]) -> Self {
        let mut reponse = dossier.to_vec();
        reponse.extend_from_slice(b"\r\n");
        Conversation { question: question.as_bytes().to_vec(), succes: succes.into(), echecs: echecs.to_vec(), reponse, en_cours: [Vec::new(), Vec::new()], questions: 0, succes_vu: false, echec_vu: false, libere: false, ecran: Default::default() }
    }

    fn noter(&mut self, texte: &str) {
        if self.echecs.iter().any(|e| texte.contains(e.as_str())) {
            self.echec_vu = true;
        }
        if texte.contains(self.succes.as_str()) {
            self.succes_vu = true;
        }
    }

    fn ligne(&mut self, octets: &[u8]) {
        let t = String::from_utf8_lossy(octets).into_owned();
        self.noter(&t);
        let propre: String = t.chars().filter(|c| !c.is_control()).take(LIGNE_ECRAN_MAX).collect();
        if !propre.trim().is_empty() {
            self.ecran.push_back(propre);
            while self.ecran.len() > LIGNES_ECRAN_MAX {
                self.ecran.pop_front();
            }
        }
    }

    /// À la fin du programme : ce qui restait sans fin de ligne est lu comme une ligne.
    pub fn finir(&mut self) {
        for i in 0..2 {
            let reste = std::mem::take(&mut self.en_cours[i]);
            if !reste.is_empty() {
                self.ligne(&reste);
            }
        }
    }

    /// Les dernières lignes d'écran (plafonnées).
    pub fn ecran(&self) -> Vec<String> {
        self.ecran.iter().cloned().collect()
    }
}

impl crate::mods_construction::Ecoute for Conversation {
    fn recu(&mut self, flux: crate::mods_construction::Flux, octets: &[u8]) -> Vec<crate::mods_construction::Reponse> {
        use crate::mods_construction::{Flux, Reponse};
        let i = if flux == Flux::Sortie { 0 } else { 1 };
        let mut r = Vec::new();
        self.en_cours[i].extend_from_slice(octets);
        // 1. La question, dans le tampon (sans fin de ligne).
        while let Some(p) = chercher(&self.en_cours[i], &self.question) {
            self.questions += 1;
            self.en_cours[i].drain(..p + self.question.len());
            if self.questions > 1 {
                r.push(Reponse::Arreter);
                return r;
            }
            r.push(Reponse::Ecrire(self.reponse.clone()));
        }
        // 2. Les lignes finies.
        while let Some(p) = self.en_cours[i].iter().position(|b| *b == b'\n') {
            let l: Vec<u8> = self.en_cours[i].drain(..=p).collect();
            self.ligne(&l);
        }
        // 3. Une ligne sans fin trop longue : lue comme une ligne (la fin, qui peut commencer une question, est gardée).
        if self.en_cours[i].len() > EN_COURS_MAX {
            let garde = self.question.len().min(self.en_cours[i].len());
            let coupe = self.en_cours[i].len() - garde;
            let l: Vec<u8> = self.en_cours[i].drain(..coupe).collect();
            self.ligne(&l);
        }
        // 4. La réussite ou un échec écrit SANS fin de ligne.
        let partiel = String::from_utf8_lossy(&self.en_cours[i]).into_owned();
        self.noter(&partiel);
        if (self.succes_vu || self.echec_vu) && !self.libere {
            self.libere = true;
            r.push(Reponse::Ecrire(b"\r\n".to_vec()));
        }
        r
    }
}

/// Le chemin à écrire sur l'entrée de l'outil : absolu, en ASCII imprimable seulement (l'outil lit sa console dans la
/// page de code de Windows : un accent n'y arriverait pas intact). Sinon `None` : refus AVANT l'appel.
pub fn chemin_repondable(p: &Path) -> Option<Vec<u8>> {
    let s = p.to_str()?;
    (p.is_absolute() && !s.is_empty() && s.bytes().all(|b| (0x20..=0x7e).contains(&b))).then(|| s.as_bytes().to_vec())
}

/// Le programme d'un outil de portée `pc` (dans SON dossier du dossier des outils), s'il est EXACTEMENT celui que
/// Frogtend a posé : un seul `.exe` noté au manifeste, à la racine de son dossier, qui vaut son empreinte ; et aucun
/// autre programme ni réglage de chargement (`.dll`, `.exe`, `.asi`, `.config`, sous-dossiers compris) que ceux du
/// manifeste, inchangés. Aucun lien.
pub fn programme_intact(dossier: &Path, fichiers: &[crate::mods::Pose]) -> Option<PathBuf> {
    if !dossier.is_absolute() || crate::garde::est_un_lien(dossier) || !dossier.is_dir() {
        return None;
    }
    let a_lui = |rel: &str| fichiers.iter().find(|p| p.racine == crate::mods::RACINE_JEU && p.chemin.eq_ignore_ascii_case(rel));
    let intact = |rel: &str| {
        a_lui(rel).is_some_and(|p| {
            let f = dossier.join(rel);
            !crate::garde::lien_entre(dossier, &f) && fichier_ordinaire(&f) && crate::sauvegarde::empreinte(&f).is_ok_and(|s| s.eq_ignore_ascii_case(&p.sha256_pose))
        })
    };
    let exes: Vec<&crate::mods::Pose> = fichiers.iter().filter(|p| p.racine == crate::mods::RACINE_JEU && p.chemin.to_ascii_lowercase().ends_with(".exe")).collect();
    let [exe] = exes.as_slice() else { return None };
    if exe.chemin.contains(['/', '\\']) || !intact(&exe.chemin) {
        return None;
    }
    let mut pile = vec![dossier.to_path_buf()];
    let mut vus = 0usize;
    while let Some(d) = pile.pop() {
        for e in std::fs::read_dir(&d).ok()? {
            let p = e.ok()?.path();
            vus += 1;
            if vus > RELEVE_MAX || crate::garde::est_un_lien(&p) {
                return None;
            }
            let m = std::fs::symlink_metadata(&p).ok()?;
            if m.is_dir() {
                pile.push(p);
                continue;
            }
            let rel = p.strip_prefix(dossier).ok()?.to_string_lossy().replace('\\', "/");
            // `.dll`, `.exe`, `.asi` (EXTENSIONS_PROGRAMME) ET `.config` : un `KHPCPatchManager.exe.config` déposé à côté
            // peut rediriger le chargement de .NET.
            if (crate::mods::est_un_programme(&rel) || rel.to_ascii_lowercase().ends_with(".config")) && !intact(&rel) {
                return None;
            }
        }
    }
    Some(dossier.join(&exe.chemin))
}

/// Les empreintes des programmes (`.exe`) de KHPCPatchManager tel que Frogtend l'a installé pour le PC (son manifeste
/// d'outil) : aucune si l'outil n'est pas installé.
pub fn empreintes_khpcpatchmanager(op: Option<&crate::mods::OutilsPc>) -> Vec<String> {
    op.and_then(|op| crate::mods::outil_pose(&op.garde, CLE_OUTIL))
        .map(|m| m.fichiers.iter().filter(|p| p.chemin.to_ascii_lowercase().ends_with(".exe")).map(|p| p.sha256_pose.to_ascii_lowercase()).collect())
        .unwrap_or_default()
}

/// Ce programme vaut-il KHPCPatchManager (une de ses empreintes) ? Jamais lancé ailleurs que par `patcher_collection`.
pub fn programme_de_khpcpatchmanager(programme: &Path, empreintes: &[String]) -> bool {
    !empreintes.is_empty() && fichier_ordinaire(programme) && crate::sauvegarde::empreinte(programme).is_ok_and(|s| empreintes.iter().any(|e| e.eq_ignore_ascii_case(&s)))
}

/// [`programme_intact`] pour l'outil `cle` installé pour tout le PC (manifeste dans la garde des outils du PC).
pub fn outil_pc_intact(op: &crate::mods::OutilsPc, cle: &str) -> Option<PathBuf> {
    let m = crate::mods::outil_pose(&op.garde, cle).filter(|m| m.etat == "installe")?;
    let dossier = op.dossier_de(cle).ok()?;
    programme_intact(&dossier, &m.fichiers)
}

/// Le nom de l'archive d'un patch sur le PC (celui du téléchargement d'un mod local : `local-<id>.archive`).
pub fn nom_archive(p: &PatchPose) -> String {
    format!("local-{}.archive", p.mod_local)
}

/// Le nom de l'archive PASSÉE à l'outil : `local-<id><extension servie>` (`local-<id>.kh2pcpatch`) — KHPCPatchManager
/// reconnaît un patch à son extension. Une extension hors de la liste fermée : `None`.
pub fn nom_patch(p: &PatchPose, extension: &str) -> Option<String> {
    sous_jeu_de(extension).map(|_| format!("local-{}{extension}", p.mod_local))
}

/// L'archive est-elle celle du patch (fichier ordinaire, taille et empreinte) ?
pub fn archive_verifiee(chemin: &Path, p: &PatchPose) -> bool {
    fichier_ordinaire(chemin) && std::fs::metadata(chemin).is_ok_and(|m| m.len() == p.taille_octets) && crate::sauvegarde::empreinte(chemin).is_ok_and(|s| s.eq_ignore_ascii_case(&p.sha256))
}

/// L'archive d'un patch pour le profil ouvert : dans le dossier COMMUN du jeu, ou — seulement pour un patch posé par
/// CE profil — dans son dossier réservé. Vérifiée (taille, empreinte) ; sinon `None` (refus neutre de rejouer).
pub fn chemin_archive(p: &PatchPose, extension: &str, commun: &Path, profil_ouvert: &str, dossier_reserve: &Path) -> Option<PathBuf> {
    let nom = nom_patch(p, extension)?;
    let mut c = vec![commun.join(&nom)];
    if p.profil == profil_ouvert {
        c.push(dossier_reserve.join(&nom));
    }
    c.into_iter().find(|x| x.is_absolute() && archive_verifiee(x, p))
}

/// Après le téléchargement : l'archive reçue (`local-<id>.archive`), vérifiée, est RENOMMÉE `local-<id><extension>` à
/// côté (même disque : aucune copie). Rend le nouveau chemin.
pub fn renommer_en_patch(recue: &Path, p: &PatchPose, extension: &str) -> Resultat<PathBuf> {
    let nom = nom_patch(p, extension).ok_or_else(hors_regles)?;
    if recue.file_name().and_then(|n| n.to_str()) != Some(nom_archive(p).as_str()) || !archive_verifiee(recue, p) {
        return Err(crate::mods::code("plan_change", Erreur::Conflit(NOUVEL_ACCORD.into())));
    }
    let dest = recue.with_file_name(nom);
    std::fs::rename(recue, &dest)?;
    if !archive_verifiee(&dest, p) {
        return Err(crate::mods::code("plan_change", Erreur::Conflit(NOUVEL_ACCORD.into())));
    }
    // Les fichiers de Frogtend laissés par le téléchargement à côté (`local-<id>.nom`, `local-<id>.etag`) : de CET id
    // seulement, et seulement des fichiers ordinaires (jamais un lien ni un dossier).
    for ext in ["nom", "etag"] {
        let f = recue.with_extension(ext);
        if fichier_ordinaire(&f) {
            let _ = std::fs::remove_file(&f);
        }
    }
    Ok(dest)
}

/// Télécharge l'archive d'un patch par la route du mod local (`depuis`), avec reprise et contrôle de l'empreinte ; un
/// patch RÉSERVÉ va dans le dossier du profil. L'archive reçue doit être celle de la ligne (taille, empreinte) : sinon
/// nouvel accord. (Aujourd'hui `sorte_posable` refuse encore `patch_kh` : rien n'est téléchargé avant l'ouverture.)
#[allow(clippy::too_many_arguments)]
pub async fn telecharger_patch(
    relais: &crate::nexus_relais::Relais<'_>,
    source: &crate::source::Source,
    domaine: &str,
    p: &PatchPose,
    extension: &str,
    local: &crate::nexus_relais::ModLocal,
    dossier_profil: &Path,
    garde: &Path,
    arret: &std::sync::atomic::AtomicBool,
    progres: &(dyn Fn(&'static str, u64, u64) + Send + Sync),
) -> Resultat<PathBuf> {
    if local.mod_local != p.mod_local {
        return Err(hors_regles());
    }
    let dossier = crate::commandes::mods_pc::dossier_de_travail(dossier_profil, garde, Some(local));
    // Déjà reçue et renommée (un appel précédent) : gardée si elle vaut encore taille et empreinte.
    let deja = dossier.join(nom_patch(p, extension).ok_or_else(hors_regles)?);
    if archive_verifiee(&deja, p) {
        return Ok(deja);
    }
    let cible = crate::nexus_relais::Cible::Local { mod_local: p.mod_local.clone() };
    let a = relais.telecharger_archive_de_sorte(source, domaine, &cible, crate::commandes::mods_kh::SORTE_PATCH, Some(&local.public), None, &dossier, arret, progres).await?;
    if a.taille != p.taille_octets || !a.sha256.eq_ignore_ascii_case(&p.sha256) {
        return Err(crate::mods::code("plan_change", Erreur::Conflit(NOUVEL_ACCORD.into())));
    }
    renommer_en_patch(&a.chemin, p, extension)
}

/// Le rang d'un patch posé, d'après son plan RELU (`Cible::Local`, sans téléchargement) : 404 ou plan arrêté → refus
/// NEUTRE de rejouer ; 409 `plan_change`, ou un patch servi qui n'est plus le même (identifiant, empreinte) → nouvel
/// accord ; 401 et toute autre erreur remontent telles quelles (tout s'arrête). Le rang relu l'emporte.
pub fn rang_relu(p: &PatchPose, r: Resultat<crate::nexus_relais::ReponsePlan>) -> Resultat<u64> {
    use crate::nexus_relais::ReponsePlan;
    let plan = match r {
        Ok(ReponsePlan::Pret(plan)) => plan,
        Ok(ReponsePlan::PlanChange { .. }) => return Err(crate::mods::code("plan_change", Erreur::Conflit(NOUVEL_ACCORD.into()))),
        Ok(_) | Err(Erreur::Introuvable(_)) => return Err(Erreur::Refus(PATCH_INDISPONIBLE.into())),
        Err(e) => return Err(e),
    };
    if plan.mod_local.as_deref() != Some(p.mod_local.as_str()) {
        return Err(Erreur::Refus(PATCH_INDISPONIBLE.into()));
    }
    let a = plan.actions.iter().find(|a| a.get("action").and_then(Value::as_str) == Some("patcher_collection")).ok_or_else(|| Erreur::Refus(PATCH_INDISPONIBLE.into()))?;
    let servi = PatcherCollection::depuis(a)?.patch;
    if servi.mod_local != p.mod_local || !servi.sha256.eq_ignore_ascii_case(&p.sha256) || servi.taille_octets != p.taille_octets {
        return Err(crate::mods::code("plan_change", Erreur::Conflit(NOUVEL_ACCORD.into())));
    }
    Ok(servi.rang)
}

/// Relit le plan de CHAQUE patch posé (dans l'ordre de la ligne, `lire(mod_local)`), avant de rejouer ; la première
/// erreur arrête tout (un 401 n'appelle plus rien). Rend la ligne avec les rangs relus, réordonnée.
pub async fn relire_ligne<F, Fut>(patchs: &[PatchPose], mut lire: F) -> Resultat<Vec<PatchPose>>
where
    F: FnMut(String) -> Fut,
    Fut: std::future::Future<Output = Resultat<crate::nexus_relais::ReponsePlan>>,
{
    let mut r = Vec::with_capacity(patchs.len());
    for p in patchs {
        let rang = rang_relu(p, lire(p.mod_local.clone()).await)?;
        r.push(PatchPose { rang, ..p.clone() });
    }
    ordonner(&mut r);
    Ok(r)
}

/// [`relire_ligne`] chez Firehouse (`GET /nexus/{jeu}/local/{mod_local}/plan`).
pub async fn relire_ligne_chez(relais: &crate::nexus_relais::Relais<'_>, domaine: &str, patchs: &[PatchPose], version: &crate::nexus_relais::VersionJeu) -> Resultat<Vec<PatchPose>> {
    relire_ligne(patchs, |m| {
        let c = crate::nexus_relais::Cible::Local { mod_local: m };
        async move { relais.plan_cible(domaine, &c, None, &[], None, version).await }
    })
    .await
}

/// Une autre installation est à un emplacement que KHPCPatchManager cherche de lui-même (F.2, lignes 430-455).
pub const AUTRE_INSTALLATION: &str = "Une autre installation de Kingdom Hearts est à l'emplacement par défaut : KHPCPatchManager pourrait la patcher à la place. Rien n'est fait.";

/// La racine Epic que l'outil cherche de lui-même.
pub const EPIC_PAR_DEFAUT: &str = r"C:\Program Files\Epic Games\KH_1.5_2.5";

/// Le dossier Steam par défaut (en plus des bibliothèques connues).
pub const STEAM_PAR_DEFAUT: &str = r"C:\Program Files (x86)\Steam";

/// Le dossier du jeu dans une bibliothèque Steam.
pub const DOSSIER_STEAM_KH: &str = "KINGDOM HEARTS -HD 1.5+2.5 ReMIX-";

/// Les dossiers que KHPCPatchManager essaie de lui-même : `<epic>\Image\{en,dt}` et, sous chaque bibliothèque Steam,
/// `steamapps\common\KINGDOM HEARTS -HD 1.5+2.5 ReMIX-\Image\{en,dt}`. Pur : les racines sont données.
pub fn candidats_par_defaut(epic: &Path, bibliotheques_steam: &[PathBuf]) -> Vec<PathBuf> {
    let mut racines = vec![epic.to_path_buf()];
    racines.extend(bibliotheques_steam.iter().map(|b| b.join("steamapps").join("common").join(DOSSIER_STEAM_KH)));
    racines.iter().flat_map(|r| ["en", "dt"].map(|l| r.join("Image").join(l))).collect()
}

/// [`candidats_par_defaut`] de CE PC (Epic par défaut ; Steam par défaut, le Steam installé et ses bibliothèques).
/// Jamais dans un test.
pub fn candidats_du_systeme() -> Vec<PathBuf> {
    let mut b = vec![PathBuf::from(STEAM_PAR_DEFAUT)];
    if let Some(s) = crate::boutiques::dossier_steam() {
        b.extend(crate::boutiques::bibliotheques_steam(&s));
        b.push(s);
    }
    candidats_par_defaut(Path::new(EPIC_PAR_DEFAUT), &b)
}

/// AVANT l'appel : un dossier par défaut qui existe et n'appartient pas à NOTRE jeu (chemins canoniques) → refus
/// [`AUTRE_INSTALLATION`]. Rend `true` si le SEUL dossier par défaut existant est celui choisi (`image`) : l'outil le
/// trouvera seul et peut ne pas poser la question. (L'autre langue de notre jeu, à côté, n'est pas une autre
/// installation : l'outil en trouve alors deux et pose la question.)
pub fn verifier_defauts(jeu: &Path, image: &Path, candidats: &[PathBuf]) -> Resultat<bool> {
    let introuvable = || Erreur::Refus(LANGUE_INTROUVABLE.into());
    let notre = std::fs::canonicalize(image).map_err(|_| introuvable())?;
    let racine = std::fs::canonicalize(jeu).map_err(|_| introuvable())?;
    let mut existants = Vec::new();
    for c in candidats {
        if !std::fs::metadata(c).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let x = std::fs::canonicalize(c).map_err(|_| Erreur::Refus(AUTRE_INSTALLATION.into()))?;
        if x != notre && !x.starts_with(&racine) {
            return Err(Erreur::Refus(AUTRE_INSTALLATION.into()));
        }
        if !existants.contains(&x) {
            existants.push(x);
        }
    }
    Ok(existants == [notre])
}

/// Ce que demande un appel.
pub struct DemandeAppel<'a> {
    pub jeu: &'a Path,
    pub jeu_id: i64,
    /// L'action relue (question, réussite, échecs, délai, cibles du patch servi).
    pub action: &'a PatcherCollection,
    pub vu: &'a VersionJeu,
    /// Les dossiers que l'outil cherche de lui-même ([`candidats_du_systeme`] ; injectés dans les tests).
    pub defauts: &'a [PathBuf],
    /// Le jeu peut-il être écrit À L'INSTANT (boutique prête : `steam_pret_a_ecrire`…) ? Revérifié juste avant la marque
    /// et juste avant le lancement (avec `jeu_ouvert` du lanceur).
    pub pret_a_ecrire: &'a dyn Fn() -> bool,
}

/// Le bilan d'un appel (commencé : la marque a été écrite).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FinAppel {
    pub reussi: bool,
    /// Le code d'échec ([`message_echec`]).
    pub code: Option<&'static str>,
    /// Les dernières lignes de l'écran de l'outil (échec seulement ; jamais pour un patch réservé ; jamais journalisées).
    pub ecran: Vec<String>,
    pub remis: usize,
    pub retires: usize,
    pub laisses: usize,
    /// La remise n'a pas pu se faire : la marque reste (la reprise la refera).
    pub marque_gardee: bool,
    /// Pour le journal : identifiants et nombres seulement.
    pub journal: Vec<String>,
}

/// Échec après la marque : les cibles remises depuis l'original vérifié, les restes déplacés dans `restes/`, la marque
/// retirée (gardée si la remise n'a pas pu se faire).
fn echouer(jeu: &Path, ligne: &mut LigneKh, vu: &VersionJeu, etat: &EtatGeste, code: &'static str, ecran: Vec<String>) -> FinAppel {
    let mut f = FinAppel { code: Some(code), ecran, ..Default::default() };
    f.journal.push(format!("{} appel {code}", ligne.sous_jeu));
    match preparer_remise(jeu, ligne, vu, true).and_then(|r| faire_remise(&r)) {
        Ok(n) => f.remis = n,
        Err(_) => {
            f.marque_gardee = true;
            f.journal.push(format!("{} remise impossible, marque gardee", ligne.sous_jeu));
            return f;
        }
    }
    (f.retires, f.laisses) = nettoyer_restes(jeu, &ligne.sous_jeu, etat);
    ligne.apres.clear();
    ligne.a_rejouer = !ligne.patchs.is_empty();
    if effacer_marque(jeu, ligne).is_err() {
        f.marque_gardee = true;
    }
    f.journal.push(format!("{} remis {} retires {} laisses {}", ligne.sous_jeu, f.remis, f.retires, f.laisses));
    f
}

/// Le code d'une fin de dialogue qui n'est pas une fin normale.
fn code_de_fin(fin: crate::mods_construction::FinDialogue, c: &Conversation) -> Option<&'static str> {
    use crate::mods_construction::FinDialogue as F;
    match fin {
        F::Fini => None,
        F::Arrete if c.questions > 1 => Some("question_reposee"),
        F::Arrete => Some("arrete"),
        F::Delai => Some("delai"),
        F::TropDeSortie => Some("trop_de_sortie"),
        F::Eleve => Some("eleve"),
        F::Impossible => Some("plantage"),
    }
}

/// Le verdict après la fin du programme (contrat F.3 étape 6) : « Done! » lu, aucun échec écrit, la question posée UNE
/// fois, chaque cible `.pkg`/`.hed` présente et non vide, aucun `<cible>_<horodate>.*` restant, aucun fichier hors des
/// cibles changé depuis le relevé d'avant.
fn verdict(jeu: &Path, langue: &str, cibles: &[String], avant: &Releve, c: &Conversation, au_defaut: bool) -> Option<&'static str> {
    if c.echec_vu {
        return Some("echec_ecrit");
    }
    if !c.succes_vu {
        return Some("pas_de_succes");
    }
    // Notre dossier, seul à l'emplacement par défaut : l'outil le trouve sans demander (contrôlé ensuite : cibles,
    // relevé, et au moins une cible changée).
    if c.questions != 1 && !(c.questions == 0 && au_defaut) {
        return Some("question_absente");
    }
    let image = dossier_langue(jeu, langue);
    if !fichiers_de(cibles).iter().all(|f| fichier_ordinaire(&image.join(f))) {
        return Some("cible_absente");
    }
    let restes = std::fs::read_dir(&image).map(|l| l.flatten().any(|e| reste_de_l_outil(&e.file_name().to_string_lossy(), cibles))).unwrap_or(true);
    if restes {
        return Some("restes");
    }
    match relever(jeu, langue) {
        Ok(apres) if comparer_releves(avant, &apres, cibles).is_ok() => None,
        _ => Some("hors_cibles"),
    }
}

/// L'APPEL de KHPCPatchManager avec toute la ligne (contrat F.3, étapes 4 à 6), jeu fermé, preuve d'abri de CE jeu :
/// - avant (rien n'est écrit si l'un échoue : refus) : Frogtend pas en administrateur, jeu fermé, réparation des
///   originaux, originaux gardés pour la version vue, `backup/` sans cible, chemin du dossier en ASCII, outil intact,
///   archives vérifiées (arguments : `-nobackup` puis chaque archive par rang croissant, jamais le dossier du jeu),
///   cibles = leur empreinte « après » ou l'original, relevé de `Image/<langue>` ;
/// - la MARQUE, puis la remise des cibles depuis l'original, puis l'outil revérifié JUSTE avant, puis l'appel (dossier
///   courant = celui de l'outil, délai ≤ 1800 s) ;
/// - réussite (voir [`verdict`], contrôlé APRÈS la fin du programme : plus rien ne peut bouger) : empreintes « après »
///   notées, restes (dont `backup/` neuf et vide) retirés, marque retirée, anciens originaux retirés s'il en reste ;
/// - échec, délai, plantage : [`echouer`] (cibles remises, restes dans `restes/`, dernières lignes de l'écran).
pub fn appeler_ligne(
    d: &DemandeAppel,
    ligne: &mut LigneKh,
    abri: AbriFait,
    outil: &dyn Fn() -> Option<PathBuf>,
    archive: &dyn Fn(&PatchPose) -> Option<PathBuf>,
    lanceur: &dyn crate::mods_construction::LanceurDialogue,
) -> Resultat<FinAppel> {
    let (jeu, vu) = (d.jeu, d.vu);
    if abri.jeu_id != d.jeu_id {
        return Err(Erreur::Refus(ABRI_AUTRE_JEU.into()));
    }
    if ligne.sous_jeu != d.action.sous_jeu {
        return Err(hors_regles());
    }
    if lanceur.frogtend_eleve() {
        return Err(crate::mods::code("outil_echec", Erreur::Refus(FROGTEND_ADMIN.into())));
    }
    let libre = || !lanceur.jeu_ouvert(jeu) && (d.pret_a_ecrire)();
    if !libre() {
        return Err(Erreur::Refus(JEU_OUVERT.into()));
    }
    // L'extension servie doit être celle du sous-jeu : chaque archive passée à l'outil porte CETTE extension.
    let extension = d.action.extension.as_str();
    if sous_jeu_de(extension) != Some(ligne.sous_jeu.as_str()) {
        return Err(hors_regles());
    }
    let archive_du_patch = |p: &PatchPose| archive(p).filter(|a| nom_patch(p, extension).is_some_and(|n| a.file_name().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case(&n))));
    reparer_originaux(jeu, ligne)?;
    // Les cibles de l'appel : celles de toute la ligne (originaux gardés) et celles du patch servi.
    let mut cibles = cibles_de(ligne);
    for c in &d.action.cibles {
        if !cibles.iter().any(|x| x.eq_ignore_ascii_case(c)) {
            cibles.push(c.clone());
        }
    }
    let etat = preparer_appel(jeu, ligne, &cibles, vu)?;
    let image = dossier_langue(jeu, &etat.langue);
    let reponse = chemin_repondable(&image).ok_or_else(|| Erreur::Refus(CHEMIN_NON_ASCII.into()))?;
    let au_defaut = verifier_defauts(jeu, &image, d.defauts)?;
    let programme = outil().ok_or_else(|| crate::mods::code("outil_echec", Erreur::Refus(OUTIL_MODIFIE.into())))?;
    let dossier_outil = programme.parent().filter(|p| p.is_dir()).map(Path::to_path_buf).ok_or_else(|| crate::mods::code("outil_echec", Erreur::Refus(OUTIL_MODIFIE.into())))?;
    let arguments = arguments_ligne(&ligne.patchs, archive_du_patch)?;
    let remise = preparer_remise(jeu, ligne, vu, false)?;
    let avant = relever(jeu, &etat.langue)?;
    // Le jeu revérifié JUSTE avant le premier geste (la préparation a pu durer).
    if !libre() {
        return Err(Erreur::Refus(JEU_OUVERT.into()));
    }
    ecrire_marque(jeu, ligne, &etat)?;
    // Désormais tout échec remet les cibles depuis l'original.
    if faire_remise(&remise).is_err() {
        return Ok(echouer(jeu, ligne, vu, &etat, "remise", Vec::new()));
    }
    // Juste avant le lancement : l'outil, les archives (taille ET empreinte) et le jeu, revérifiés après la remise.
    if outil().as_deref() != Some(programme.as_path()) {
        return Ok(echouer(jeu, ligne, vu, &etat, "outil_modifie", Vec::new()));
    }
    if arguments_ligne(&ligne.patchs, archive_du_patch).ok().as_ref() != Some(&arguments) {
        return Ok(echouer(jeu, ligne, vu, &etat, "archive_changee", Vec::new()));
    }
    if !libre() {
        return Ok(echouer(jeu, ligne, vu, &etat, "jeu_ouvert", Vec::new()));
    }
    let mut c = Conversation::new(&d.action.question, &d.action.succes, &d.action.echecs, &reponse);
    let delai = std::time::Duration::from_secs(d.action.delai_max_s.clamp(1, DELAI_PATCH_MAX_S));
    let fin = lanceur.lancer(&programme, &arguments, &dossier_outil, delai, &mut c);
    c.finir();
    // Un patch réservé dans la ligne : aucune ligne d'écran rendue (décidé ICI, d'après la ligne).
    let ecran = if ligne.patchs.iter().any(|p| p.reserve) { Vec::new() } else { c.ecran() };
    if let Some(code) = code_de_fin(fin, &c).or_else(|| verdict(jeu, &etat.langue, &cibles, &avant, &c, au_defaut)) {
        return Ok(echouer(jeu, ligne, vu, &etat, code, ecran));
    }
    let mut apres = Vec::new();
    for f in fichiers_de(&cibles) {
        let p = image.join(&f);
        match (std::fs::metadata(&p), crate::sauvegarde::empreinte(&p)) {
            (Ok(m), Ok(sha256)) => apres.push(EmpreinteFichier { fichier: f, taille: m.len(), sha256 }),
            _ => return Ok(echouer(jeu, ligne, vu, &etat, "empreinte", ecran)),
        }
    }
    // DANS TOUS LES CAS (question posée ou non) : au moins une cible doit différer de son original, sinon rien n'a été
    // patché et rien n'est noté posé. Jugement accepté pour cette version (contre-relecture du 30/12) : il porte sur
    // TOUTE la ligne rejouée, pas sur chaque patch — un patch de la ligne qui ne change rien (ou dont l'effet est
    // recouvert par un suivant) passe, du moment que la ligne entière change au moins une cible.
    if apres.iter().all(|a| ligne.originaux.iter().any(|o| o.fichier.eq_ignore_ascii_case(&a.fichier) && o.sha256 == a.sha256)) {
        return Ok(echouer(jeu, ligne, vu, &etat, "aucun_changement", ecran));
    }
    let mut fin = FinAppel { reussi: true, ..Default::default() };
    (fin.retires, fin.laisses) = nettoyer_restes(jeu, &ligne.sous_jeu, &etat);
    ligne.apres = apres;
    ligne.a_rejouer = false;
    effacer_marque(jeu, ligne)?;
    if !ligne.anciens.is_empty() && retirer_anciens(jeu, ligne).is_err() {
        fin.journal.push(format!("{} anciens laisses", ligne.sous_jeu));
    }
    fin.journal.push(format!("{} appel reussi patchs {} retires {} laisses {}", ligne.sous_jeu, ligne.patchs.len(), fin.retires, fin.laisses));
    Ok(fin)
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
        faux_jeu_nomme("KINGDOM HEARTS -HD 1.5+2.5 ReMIX-", langues, cibles)
    }

    fn faux_jeu_nomme(nom: &str, langues: &[&str], cibles: &[&str]) -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join(nom);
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
        l.patchs = vec![PatchPose { mod_local: ML1.into(), rang: 1, sha256: sha('a'), taille_octets: 10, profil: "p1".into(), reserve: false }];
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

    /// Les empreintes d'origine des fichiers des cibles, telles que Firehouse les servirait (besoin 96).
    fn references_du_disque(jeu: &Path, fichiers: &[String]) -> Vec<EmpreinteFichier> {
        let im = jeu.join("Image").join("en");
        fichiers.iter().map(|f| EmpreinteFichier { fichier: f.clone(), taille: std::fs::metadata(im.join(f)).unwrap().len(), sha256: crate::sauvegarde::empreinte(&im.join(f)).unwrap() }).collect()
    }

    /// Besoin 96 : reconnue par Firehouse, la copie EXIGE l'empreinte de référence de chaque fichier ; un octet changé
    /// depuis la reconnaissance (même taille) : rien de plus n'est copié, la reconnaissance est oubliée, et il faut la
    /// vérification de la boutique.
    #[test]
    fn reconnue_par_firehouse_chaque_copie_exige_la_reference() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let refs = references_du_disque(&jeu, &fichiers_de(&cibles()));
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), ParIntegrite::Firehouse, refs.clone()).unwrap();
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap().integrite.unwrap().par, ParIntegrite::Firehouse);
        // Un octet changé (même taille) dans le 3e fichier : refus, la confirmation oubliée.
        let f = jeu.join("Image").join("en").join("kh2_fifth.pkg");
        let mut o = std::fs::read(&f).unwrap();
        o[0] ^= 1;
        std::fs::write(&f, &o).unwrap();
        assert_eq!(garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        assert_eq!(l.integrite, None);
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap().integrite, None, "écrit dans la ligne");
        assert!(!dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap().join("kh2_fifth.pkg").exists());
        // Remis à l'identique et reconnu à nouveau : tout est copié, chaque original vaut sa référence.
        o[0] ^= 1;
        std::fs::write(&f, &o).unwrap();
        let mut l = lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        l.originaux.clear();
        let o_dir = dossier_originaux(&jeu, "kingdomhearts2finalmix", "Image/en").unwrap();
        let _ = std::fs::remove_dir_all(&o_dir);
        ecrire_ligne(&jeu, &l).unwrap();
        confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), ParIntegrite::Firehouse, refs.clone()).unwrap();
        garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap();
        assert_eq!(l.originaux, refs);
        assert_eq!(l.integrite, None, "une seule copie");
    }

    /// Besoin 96 : les originaux valent la PLUS FAIBLE des confirmations de leurs copies successives (jamais un fichier
    /// copié sur parole présenté comme vérifié par Steam) ; un renouvellement repart de sa propre confirmation.
    #[test]
    fn les_originaux_valent_la_plus_faible_de_leurs_confirmations() {
        use ParIntegrite::*;
        assert_eq!(par_apres_copie(false, None, Steam), Some(Steam));
        assert_eq!(par_apres_copie(true, Some(Steam), Steam), Some(Steam));
        assert_eq!(par_apres_copie(true, Some(Personne), Steam), Some(Personne));
        assert_eq!(par_apres_copie(true, Some(Steam), Firehouse), Some(Personne));
        assert_eq!(par_apres_copie(true, None, Steam), None, "une ligne d'avant : inconnu");
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_steam(&jeu, &mut l, &vu("100"), "x", maintenant_s(), relever_apres_verification(&jeu, "kingdomhearts2finalmix")).unwrap();
        garder_originaux(&jeu, &mut l, &cibles()[..1], &vu("100")).unwrap();
        assert_eq!(l.originaux_par, Some(Steam));
        confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), Personne, vec![]).unwrap();
        garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap();
        assert_eq!(l.originaux_par, Some(Personne));
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap().originaux_par, Some(Personne));
        confirmer_integrite_steam(&jeu, &mut l, &vu("101"), "x", maintenant_s(), relever_apres_verification(&jeu, "kingdomhearts2finalmix")).unwrap();
        renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap();
        assert_eq!(l.originaux_par, Some(Steam));
    }

    /// Besoin 96 (relecture, défaut 1) : une reconnaissance par Firehouse ne couvre que SES fichiers. Un autre mod (une
    /// autre cible) dans les 6 heures : « à vérifier » (jamais « à copier » puis un refus sans fin) ; un renouvellement
    /// sans la référence d'un fichier oublie la reconnaissance.
    #[test]
    fn une_reconnaissance_ne_couvre_que_ses_fichiers() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let premiere = vec!["kh2_first".to_string()];
        let refs = references_du_disque(&jeu, &fichiers_de(&premiere));
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), ParIntegrite::Firehouse, refs.clone()).unwrap();
        assert!(matches!(etat_originaux(&l, &premiere, &vu("100")), EtatOriginaux::ACopier { .. }));
        assert_eq!(etat_originaux(&l, &cibles(), &vu("100")), EtatOriginaux::IntegriteAVerifier, "kh2_fifth n'est pas couvert");
        assert!(confirmation_couvre(&l, &fichiers_de(&premiere)));
        assert!(!confirmation_couvre(&l, &fichiers_de(&cibles())));
        // Le renouvellement (mise à jour) : il faudrait kh2_fifth aussi : la reconnaissance est oubliée.
        let mut g = ligne_gardee(&jeu);
        confirmer_integrite_par(&jeu, &mut g, &vu("101"), "x", maintenant_s(), ParIntegrite::Firehouse, refs).unwrap();
        assert_eq!(renouveler_originaux(&jeu, &mut g, &cibles(), &vu("101")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        assert_eq!(g.integrite, None);
        assert_eq!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().unwrap().integrite, None);
    }

    /// Besoin 96 (relecture, défaut 2) : « vérifiée par Steam » seulement si chaque fichier copié est INCHANGÉ (taille,
    /// date) depuis le relevé du « fini » ; un fichier retouché entre-temps : la parole de la personne.
    #[test]
    fn verifie_par_steam_seulement_si_les_fichiers_sont_inchanges_depuis_le_fini() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth", "kh1_first"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_steam(&jeu, &mut l, &vu("100"), "x", maintenant_s(), relever_apres_verification(&jeu, "kingdomhearts2finalmix")).unwrap();
        let r = &l.integrite.as_ref().unwrap().releve;
        assert_eq!(r.len(), 4, "les seuls fichiers de KH2 : {r:?}");
        assert!(lire_ligne(&jeu, "kingdomhearts2finalmix").unwrap().is_some(), "la ligne se relit avec son relevé");
        garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap();
        assert_eq!(l.originaux_par, Some(ParIntegrite::Steam));
        // Même chose, mais un fichier retouché (même contenu, autre date) après le « fini ».
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l2 = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu2, &mut l2, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_steam(&jeu2, &mut l2, &vu("100"), "x", maintenant_s(), relever_apres_verification(&jeu2, "kingdomhearts2finalmix")).unwrap();
        let f = jeu2.join("Image").join("en").join("kh2_fifth.hed");
        std::fs::OpenOptions::new().write(true).open(&f).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap();
        garder_originaux(&jeu2, &mut l2, &cibles(), &vu("100")).unwrap();
        assert_eq!(l2.originaux_par, Some(ParIntegrite::Personne));
        // Un relevé forgé sur une confirmation qui n'est pas Steam : ligne illisible.
        let mut forgee = l.clone();
        forgee.integrite = Some(IntegriteConfirmee { buildid: None, le: "x".into(), le_s: 1, par: ParIntegrite::Personne, references: vec![], releve: vec![ReleveFichier { langue: "Image/en".into(), fichier: "kh2_first.pkg".into(), taille: 1, modifie_ms: 1 }] });
        assert!(!ligne_saine(&forgee));
    }

    /// Besoin 96 (contre-relecture) : le relevé est celui du PREMIER « fini » vu, pas celui du clic. Un fichier qui a
    /// changé de taille entre les deux, ou absent du relevé : la copie vaut « personne ».
    #[test]
    fn le_releve_du_fini_vaut_au_clic_meme_des_heures_apres() {
        // Le relevé au « fini », puis un fichier qui grandit AVANT le clic : confirmé avec l'ancien relevé → personne.
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        let au_fini = relever_apres_verification(&jeu, "kingdomhearts2finalmix");
        let f = jeu.join("Image").join("en").join("kh2_fifth.hed");
        let date = std::fs::metadata(&f).unwrap().modified().unwrap();
        let h = std::fs::OpenOptions::new().append(true).open(&f).unwrap();
        std::io::Write::write_all(&mut &h, b"x").unwrap();
        h.set_modified(date).unwrap();
        drop(h);
        confirmer_integrite_steam(&jeu, &mut l, &vu("100"), "x", maintenant_s(), au_fini.clone()).unwrap();
        garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap();
        assert_eq!(l.originaux_par, Some(ParIntegrite::Personne), "taille changée depuis le fini, même date");
        // Un fichier absent du relevé : personne.
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l2 = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu2, &mut l2, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        let mut incomplet = relever_apres_verification(&jeu2, "kingdomhearts2finalmix");
        assert_eq!(incomplet.len(), 4);
        incomplet.retain(|r| r.fichier != "kh2_first.pkg");
        confirmer_integrite_steam(&jeu2, &mut l2, &vu("100"), "x", maintenant_s(), incomplet).unwrap();
        garder_originaux(&jeu2, &mut l2, &cibles(), &vu("100")).unwrap();
        assert_eq!(l2.originaux_par, Some(ParIntegrite::Personne), "absent du relevé");
        // Aucun relevé (vérification jamais vue « finie ») : personne.
        let (_d3, jeu3) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l3 = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu3, &mut l3, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_steam(&jeu3, &mut l3, &vu("100"), "x", maintenant_s(), vec![]).unwrap();
        garder_originaux(&jeu3, &mut l3, &cibles(), &vu("100")).unwrap();
        assert_eq!(l3.originaux_par, Some(ParIntegrite::Personne), "sans relevé");
    }

    /// Besoin 96 : une reconnaissance sans la référence d'un fichier à copier ne copie rien.
    #[test]
    fn reconnue_sans_la_reference_d_un_fichier_rien_n_est_copie() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut refs = references_du_disque(&jeu, &fichiers_de(&cibles()));
        refs.pop();
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        retenir_langue(&jeu, &mut l, &["Image/en".into()], &cibles(), "Image/en").unwrap();
        confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), ParIntegrite::Firehouse, refs).unwrap();
        assert_eq!(garder_originaux(&jeu, &mut l, &cibles(), &vu("100")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        assert!(l.originaux.is_empty());
    }

    /// Besoin 96 : une confirmation « par Firehouse » porte TOUJOURS ses références, les autres jamais ; une ligne qui
    /// dit le contraire est illisible.
    #[test]
    fn par_firehouse_et_references_vont_ensemble() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let refs = references_du_disque(&jeu, &fichiers_de(&cibles()));
        let mut l = nouvelle_ligne("kingdomhearts2finalmix");
        assert!(confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), ParIntegrite::Firehouse, vec![]).is_err());
        assert!(confirmer_integrite_par(&jeu, &mut l, &vu("100"), "x", maintenant_s(), ParIntegrite::Steam, refs.clone()).is_err());
        assert!(l.integrite.is_none());
        let mut forgee = nouvelle_ligne("kingdomhearts2finalmix");
        forgee.integrite = Some(IntegriteConfirmee { buildid: None, le: "x".into(), le_s: 1, par: ParIntegrite::Firehouse, references: vec![], releve: vec![] });
        assert!(!ligne_saine(&forgee));
        forgee.integrite = Some(IntegriteConfirmee { buildid: None, le: "x".into(), le_s: 1, par: ParIntegrite::Personne, references: refs, releve: vec![] });
        assert!(!ligne_saine(&forgee));
        // Une ligne d'avant (sans `par`) se relit : la parole de la personne.
        let ancienne: LigneKh = serde_json::from_str(r#"{"sous_jeu":"kingdomhearts2finalmix","integrite":{"buildid":"100","le":"x","le_s":5}}"#).unwrap();
        assert!(ligne_saine(&ancienne));
        assert_eq!(ancienne.integrite.unwrap().par, ParIntegrite::Personne);
    }

    /// Besoin 96 : un renouvellement reconnu par Firehouse exige aussi la référence de chaque fichier du jeu.
    #[test]
    fn renouveler_reconnu_par_firehouse_exige_la_reference() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        // La mise à jour du jeu change un fichier ; la référence servie est celle d'avant (fausse pour ce fichier).
        let im = jeu.join("Image").join("en");
        let refs = references_du_disque(&jeu, &fichiers_de(&cibles()));
        std::fs::write(im.join("kh2_first.pkg"), "mise à jour 101 kh2_first pkg").unwrap();
        confirmer_integrite_par(&jeu, &mut l, &vu("101"), "x", maintenant_s(), ParIntegrite::Firehouse, refs).unwrap();
        assert_eq!(renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap_err().to_string(), INTEGRITE_A_VERIFIER);
        assert_eq!(l.integrite, None);
        assert_eq!(l.steam_buildid.as_deref(), Some("100"), "rien n'est échangé");
        // Avec la bonne référence : renouvelé.
        let refs = references_du_disque(&jeu, &fichiers_de(&cibles()));
        confirmer_integrite_par(&jeu, &mut l, &vu("101"), "x", maintenant_s(), ParIntegrite::Firehouse, refs.clone()).unwrap();
        renouveler_originaux(&jeu, &mut l, &cibles(), &vu("101")).unwrap();
        assert_eq!(l.originaux, refs);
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
        PatchPose { mod_local: m.into(), rang, sha256: sha('b'), taille_octets: 100 + rang, profil: profil.into(), reserve: false }
    }

    #[test]
    fn ligne_la_place_des_patchs_est_la_somme_de_la_ligne() {
        let p = PatcherCollection::depuis(&action()).unwrap();
        let l = ligne_apres_ajout(&[pp(ML1, 2, "p1")], patch_pose(&p.patch, "p1", false)).unwrap();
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
        // Un DÉPLACEMENT garde la date d'origine du fichier (bien avant la marque) : reconnu par le nom seul.
        std::fs::OpenOptions::new().write(true).open(im.join("backup").join("kh2_first.pkg")).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(365 * 86400)).unwrap();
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

    // ----- Étape 2 : le dialogue, l'outil, les archives, la relecture, l'appel (FAUX KHPCPatchManager scripté) -----

    use crate::mods_construction::{Ecoute, FinDialogue, Flux, LanceurDialogue, Reponse};
    use std::sync::Mutex;
    use std::time::Duration;

    fn conv() -> Conversation {
        let a = PatcherCollection::depuis(&action()).unwrap();
        Conversation::new(&a.question, &a.succes, &a.echecs, b"D:\\Jeux\\KH\\Image\\en")
    }

    #[test]
    fn dialogue_la_question_sans_fin_de_ligne_recoit_le_dossier_une_fois() {
        let mut c = conv();
        // Coupée en deux morceaux, sans fin de ligne : reconnue dans le tampon.
        assert!(c.recu(Flux::Sortie, b"If you want to patch KH1, KH2, Recom or BBS, please dr").is_empty());
        assert_eq!(c.recu(Flux::Sortie, b"ag your Image folder here: "), vec![Reponse::Ecrire(b"D:\\Jeux\\KH\\Image\\en\r\n".to_vec())]);
        assert_eq!(c.questions, 1);
        // Redemandée (dossier refusé par l'outil) : arrêt.
        assert_eq!(c.recu(Flux::Sortie, b"\r\nplease drag your Image folder here: "), vec![Reponse::Arreter]);
        assert_eq!(c.questions, 2);
    }

    #[test]
    fn dialogue_done_libere_le_readline_une_seule_fois_et_les_echecs_sont_lus_partout() {
        let mut c = conv();
        // « Done! » sans fin de ligne : la ligne vide part tout de suite, une seule fois.
        assert_eq!(c.recu(Flux::Sortie, b"Done!"), vec![Reponse::Ecrire(b"\r\n".to_vec())]);
        assert!(c.succes_vu && !c.echec_vu);
        assert!(c.recu(Flux::Sortie, b"\r\nDone!\r\n").is_empty());
        // Un échec écrit sur la sortie d'erreurs compte aussi.
        let mut c = conv();
        assert_eq!(c.recu(Flux::Erreurs, b"System.Exception: boom\r\n"), vec![Reponse::Ecrire(b"\r\n".to_vec())]);
        assert!(c.echec_vu && !c.succes_vu);
        let mut c = conv();
        c.recu(Flux::Sortie, b"Error: disque");
        c.finir();
        assert!(c.echec_vu);
        assert_eq!(c.ecran(), ["Error: disque"]);
    }

    #[test]
    fn dialogue_l_ecran_est_plafonne_et_sans_caractere_de_controle() {
        let mut c = conv();
        for i in 0..20 {
            c.recu(Flux::Sortie, format!("ligne {i}\x07\r\n").as_bytes());
        }
        c.recu(Flux::Sortie, format!("{}\n", "x".repeat(1000)).as_bytes());
        let e = c.ecran();
        assert_eq!(e.len(), LIGNES_ECRAN_MAX);
        assert_eq!(e[0], "ligne 9");
        assert_eq!(e.last().unwrap().chars().count(), LIGNE_ECRAN_MAX);
        assert!(e.iter().all(|l| !l.chars().any(char::is_control)));
        // Une sortie sans fin de ligne énorme : lue par morceaux, jamais gardée en entier.
        let mut c = conv();
        c.recu(Flux::Sortie, &vec![b'y'; EN_COURS_MAX + 10]);
        assert!(c.en_cours[0].len() <= c.question.len());
    }

    #[test]
    fn chemin_repondable_seulement_absolu_et_ascii() {
        let dir = tempfile::tempdir().unwrap();
        assert!(chemin_repondable(&dir.path().join("KH").join("Image").join("en")).is_some());
        assert!(chemin_repondable(&dir.path().join("Jeux é").join("Image")).is_none(), "accent");
        assert!(chemin_repondable(Path::new("Image/en")).is_none(), "relatif");
        assert!(chemin_repondable(&dir.path().join("a\u{7}b")).is_none(), "contrôle");
    }

    fn pose(chemin: &str, f: &Path) -> crate::mods::Pose {
        crate::mods::Pose { chemin: chemin.into(), sorte: "ajoute".into(), sha256_pose: crate::sauvegarde::empreinte(f).unwrap(), sha256_origine: None, racine: crate::mods::RACINE_JEU.into() }
    }

    #[test]
    fn outil_intact_seulement_son_exe_et_ses_fichiers() {
        let d = tempfile::tempdir().unwrap();
        let o = d.path().join("khpcpatchmanager");
        std::fs::create_dir_all(o.join("resources")).unwrap();
        std::fs::write(o.join("KHPCPatchManager.exe"), "MZ outil").unwrap();
        std::fs::write(o.join("resources").join("kh2.txt"), "liste").unwrap();
        let mut p = vec![pose("KHPCPatchManager.exe", &o.join("KHPCPatchManager.exe")), pose("resources/kh2.txt", &o.join("resources").join("kh2.txt"))];
        assert_eq!(programme_intact(&o, &p), Some(o.join("KHPCPatchManager.exe")));
        // `resources\*.txt` réécrit par l'outil : pas un programme, il ne compte pas.
        std::fs::write(o.join("resources").join("kh2.txt"), "réécrit").unwrap();
        assert!(programme_intact(&o, &p).is_some());
        // Une DLL déposée à côté (même dans un sous-dossier) : refus.
        std::fs::write(o.join("resources").join("version.dll"), "MZ").unwrap();
        assert!(programme_intact(&o, &p).is_none());
        std::fs::remove_file(o.join("resources").join("version.dll")).unwrap();
        // L'exe modifié : refus.
        std::fs::write(o.join("KHPCPatchManager.exe"), "MZ autre").unwrap();
        assert!(programme_intact(&o, &p).is_none());
        std::fs::write(o.join("KHPCPatchManager.exe"), "MZ outil").unwrap();
        // Deux exe notés : on ne sait pas lequel lancer.
        std::fs::write(o.join("autre.exe"), "MZ").unwrap();
        p.push(pose("autre.exe", &o.join("autre.exe")));
        assert!(programme_intact(&o, &p).is_none());
        assert!(programme_intact(Path::new("relatif"), &p[..1]).is_none());
    }

    #[test]
    fn outil_intact_un_config_depose_a_cote_fait_refuser() {
        let d = tempfile::tempdir().unwrap();
        let o = d.path().join("khpcpatchmanager");
        std::fs::create_dir_all(&o).unwrap();
        std::fs::write(o.join("KHPCPatchManager.exe"), "MZ outil").unwrap();
        let mut p = vec![pose("KHPCPatchManager.exe", &o.join("KHPCPatchManager.exe"))];
        // Un `.exe.config` qui n'est pas de l'outil (redirection du chargement de .NET) : refus.
        std::fs::write(o.join("KHPCPatchManager.exe.config"), "<configuration/>").unwrap();
        assert!(programme_intact(&o, &p).is_none());
        // Noté au manifeste et inchangé : accepté ; modifié ensuite : refus.
        p.push(pose("KHPCPatchManager.exe.config", &o.join("KHPCPatchManager.exe.config")));
        assert!(programme_intact(&o, &p).is_some());
        std::fs::write(o.join("KHPCPatchManager.exe.config"), "<configuration><runtime/></configuration>").unwrap();
        assert!(programme_intact(&o, &p).is_none());
    }

    #[test]
    fn archive_d_un_patch_reserve_seulement_pour_son_profil() {
        let d = tempfile::tempdir().unwrap();
        let (commun, reserve) = (d.path().join("commun"), d.path().join("reserve"));
        std::fs::create_dir_all(&commun).unwrap();
        std::fs::create_dir_all(&reserve).unwrap();
        let p0 = PatchPose { mod_local: ML1.into(), rang: 1, sha256: String::new(), taille_octets: 0, profil: "p1".into(), reserve: false };
        let f = reserve.join(nom_patch(&p0, ".kh2pcpatch").unwrap());
        std::fs::write(&f, "archive").unwrap();
        let p = PatchPose { sha256: crate::sauvegarde::empreinte(&f).unwrap(), taille_octets: 7, ..p0 };
        assert_eq!(chemin_archive(&p, ".kh2pcpatch", &commun, "p1", &reserve), Some(f.clone()));
        assert_eq!(chemin_archive(&p, ".kh2pcpatch", &commun, "p2", &reserve), None, "réservée à un autre profil");
        assert_eq!(chemin_archive(&PatchPose { sha256: sha('c'), ..p.clone() }, ".kh2pcpatch", &commun, "p1", &reserve), None, "empreinte");
        assert_eq!(chemin_archive(&PatchPose { taille_octets: 8, ..p.clone() }, ".kh2pcpatch", &commun, "p1", &reserve), None, "taille");
        // Dans le dossier commun : pour tous les profils.
        std::fs::rename(&f, commun.join(nom_patch(&p, ".kh2pcpatch").unwrap())).unwrap();
        assert_eq!(chemin_archive(&p, ".kh2pcpatch", &commun, "p2", &reserve), Some(commun.join(nom_patch(&p, ".kh2pcpatch").unwrap())));
    }

    // ----- La relecture des plans -----

    const MP: &str = "89238d08e12a3c09";

    fn pose_du_plan(rang: u64) -> PatchPose {
        PatchPose { mod_local: MP.into(), rang, sha256: "05ac3c8cd40006aa32561fff60a92d803d1cb811b1420ffe7b18ea671fcdcd2d".into(), taille_octets: 5_428_061_294, profil: "p1".into(), reserve: false }
    }

    fn plan_pret(v: Value) -> crate::nexus_relais::ReponsePlan {
        crate::nexus_relais::ReponsePlan::Pret(serde_json::from_value(v).unwrap())
    }

    /// Le plan réel, pour un autre mod local (`mod_local`, `patch`, `depuis` réécrits) au rang `rang`.
    fn plan_autre(m: &str, rang: u64) -> Value {
        let mut v = plan_ouvert();
        v["mod_local"] = json!(m);
        for a in v["actions"].as_array_mut().unwrap() {
            if a["action"] == "patcher_collection" {
                a["patch"]["mod_local"] = json!(m);
                a["patch"]["depuis"] = json!(route_archive(m));
                a["patch"]["rang"] = json!(rang);
            }
        }
        v
    }

    #[test]
    fn relecture_le_rang_relu_l_emporte_et_les_refus_sont_neutres() {
        use crate::nexus_relais::ReponsePlan;
        assert_eq!(rang_relu(&pose_du_plan(7), Ok(plan_pret(plan_ouvert()))).unwrap(), 1);
        // 404 (retiré, ou caché à ce profil) et plan arrêté : refus neutre.
        for r in [Err(Erreur::Introuvable("x".into())), Ok(ReponsePlan::ChoixInvalide("x".into()))] {
            assert!(matches!(rang_relu(&pose_du_plan(1), r), Err(Erreur::Refus(m)) if m == PATCH_INDISPONIBLE));
        }
        // Le plan d'un autre mod : refus neutre.
        assert!(matches!(rang_relu(&pose_du_plan(1), Ok(plan_pret(plan_autre(ML1, 1)))), Err(Erreur::Refus(m)) if m == PATCH_INDISPONIBLE));
        // 409 plan_change, ou une autre archive servie : nouvel accord.
        let change = ReponsePlan::PlanChange { detail: "x".into(), nouveau: Box::new(plan_pret(plan_ouvert())) };
        let (r, code) = crate::mods::avec_code(|| rang_relu(&pose_du_plan(1), Ok(change)));
        assert!(matches!(r, Err(Erreur::Conflit(m)) if m == NOUVEL_ACCORD));
        assert_eq!(code, Some("plan_change"));
        assert!(matches!(rang_relu(&PatchPose { sha256: sha('d'), ..pose_du_plan(1) }, Ok(plan_pret(plan_ouvert()))), Err(Erreur::Conflit(m)) if m == NOUVEL_ACCORD));
        // 401 : remonte tel quel.
        assert!(matches!(rang_relu(&pose_du_plan(1), Err(Erreur::JetonRefuse("j".into()))), Err(Erreur::JetonRefuse(_))));
    }

    #[test]
    fn relecture_de_la_ligne_reordonne_et_s_arrete_au_premier_401() {
        let x = PatchPose { mod_local: ML1.into(), rang: 1, ..pose_du_plan(1) };
        let ligne = vec![x.clone(), pose_du_plan(5)];
        let r = tauri::async_runtime::block_on(relire_ligne(&ligne, |m| async move { Ok(if m == ML1 { plan_pret(plan_autre(ML1, 3)) } else { plan_pret(plan_ouvert()) }) })).unwrap();
        assert_eq!(r.iter().map(|p| (p.mod_local.as_str(), p.rang)).collect::<Vec<_>>(), [(MP, 1), (ML1, 3)]);
        let appels = std::sync::atomic::AtomicUsize::new(0);
        let e = tauri::async_runtime::block_on(relire_ligne(&ligne, |_| {
            appels.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            async { Err(Erreur::JetonRefuse("j".into())) }
        }))
        .unwrap_err();
        assert!(matches!(e, Erreur::JetonRefuse(_)));
        assert_eq!(appels.load(std::sync::atomic::Ordering::Relaxed), 1, "tout s'arrête au premier 401");
    }

    // ----- L'appel -----

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Scenario {
        Reussi,
        Exception,
        QuestionDeuxFois,
        Delai,
        Plantage,
        Restes,
        HorsCibles,
        SansQuestion,
        CibleManquante,
        RienFait,
    }

    /// Un faux KHPCPatchManager : la question en deux morceaux SANS fin de ligne ; le dossier reçu doit contenir
    /// `kh2_first.pkg` (sinon il redemande, comme le vrai) ; puis ce que fait le vrai avec `-nobackup` (original dans
    /// `backup\`, sortie `<cible>_<horodate>`, original effacé, sortie renommée), puis « Done! ».
    struct FauxKh {
        scenario: Scenario,
        appel: Mutex<Option<(PathBuf, Vec<OsString>, PathBuf)>>,
        recu: Mutex<Vec<u8>>,
        eleve: bool,
        ouvert: bool,
        /// Le dossier par défaut qu'il trouverait seul (scénario `SansQuestion`).
        defaut: Option<PathBuf>,
    }

    impl FauxKh {
        fn new(scenario: Scenario) -> Self {
            FauxKh { scenario, appel: Mutex::new(None), recu: Mutex::new(Vec::new()), eleve: false, ouvert: false, defaut: None }
        }

        fn appele(&self) -> bool {
            self.appel.lock().unwrap().is_some()
        }

        /// Écrit `o` ; `true` : l'écoute demande l'arrêt.
        fn dire(&self, e: &mut dyn Ecoute, o: &[u8]) -> bool {
            let mut arret = false;
            for r in e.recu(Flux::Sortie, o) {
                match r {
                    Reponse::Ecrire(b) => self.recu.lock().unwrap().extend(b),
                    Reponse::Arreter => arret = true,
                }
            }
            arret
        }
    }

    impl LanceurDialogue for FauxKh {
        fn lancer(&self, programme: &Path, arguments: &[OsString], dossier: &Path, _delai: Duration, e: &mut dyn Ecoute) -> FinDialogue {
            *self.appel.lock().unwrap() = Some((programme.into(), arguments.to_vec(), dossier.into()));
            let im = if self.scenario == Scenario::SansQuestion {
                // Un seul dossier à l'emplacement par défaut : le vrai le patche sans rien demander.
                match self.defaut.clone() {
                    Some(im) => im,
                    None => return if self.dire(e, b"Done!\r\n") { FinDialogue::Arrete } else { FinDialogue::Fini },
                }
            } else {
                if self.dire(e, b"If you want to patch KH1, KH2, Recom or BBS, please dr") || self.dire(e, b"ag your Image folder here: ") {
                    return FinDialogue::Arrete;
                }
                let recu = String::from_utf8(self.recu.lock().unwrap().clone()).unwrap();
                let Some(im) = recu.strip_suffix("\r\n").map(PathBuf::from) else { return FinDialogue::Delai };
                if !im.join("kh2_first.pkg").is_file() || self.scenario == Scenario::QuestionDeuxFois {
                    return if self.dire(e, b"\r\nIf you want to patch KH1, KH2, Recom or BBS, please drag your Image folder here: ") { FinDialogue::Arrete } else { FinDialogue::Delai };
                }
                im
            };
            match self.scenario {
                Scenario::Delai => {
                    std::fs::write(im.join("kh2_first.pkg"), "à moitié").unwrap();
                    return FinDialogue::Delai;
                }
                Scenario::Plantage => {
                    std::fs::write(im.join("kh2_first_20261230101500.pkg"), "sortie").unwrap();
                    std::fs::remove_file(im.join("kh2_first.pkg")).unwrap();
                    return FinDialogue::Fini;
                }
                Scenario::RienFait => {
                    // Question posée et lue, « Done! », mais aucun fichier n'a changé.
                    return if self.dire(e, b"Done!\r\n") { FinDialogue::Arrete } else { FinDialogue::Fini };
                }
                _ => {}
            }
            let backup = im.join("backup");
            std::fs::create_dir_all(&backup).unwrap();
            for c in cibles() {
                for x in ["pkg", "hed"] {
                    let f = format!("{c}.{x}");
                    std::fs::rename(im.join(&f), backup.join(&f)).unwrap();
                    let sortie = im.join(format!("{c}_20261230101500.{x}"));
                    std::fs::write(&sortie, format!("patché {f}")).unwrap();
                    std::fs::remove_file(backup.join(&f)).unwrap();
                    std::fs::rename(&sortie, im.join(&f)).unwrap();
                }
            }
            match self.scenario {
                Scenario::Restes => std::fs::write(im.join("kh2_first_20261230101501.pkg"), "reste").unwrap(),
                Scenario::HorsCibles => std::fs::write(im.join("kh2_third.pkg"), "touché par l'outil").unwrap(),
                Scenario::CibleManquante => std::fs::write(im.join("kh2_fifth.hed"), "").unwrap(),
                Scenario::Exception => {
                    self.dire(e, b"System.Exception: boom\r\n   at KHPCPatchManager.Main()\r\n");
                }
                _ => {}
            }
            self.dire(e, b"Done!\r\n");
            FinDialogue::Fini
        }

        fn jeu_ouvert(&self, _jeu: &Path) -> bool {
            self.ouvert
        }

        fn frogtend_eleve(&self) -> bool {
            self.eleve
        }
    }

    struct Banc {
        d: tempfile::TempDir,
        jeu: PathBuf,
        ligne: LigneKh,
        action: PatcherCollection,
        exe: PathBuf,
        commun: PathBuf,
        reserve: PathBuf,
        /// Les dossiers par défaut injectés (aucun : jamais les vrais chemins du PC).
        defauts: Vec<PathBuf>,
    }

    /// Un jeu aux originaux gardés, une ligne de deux patchs (ML1 rang 2 dans le dossier commun, ML2 rang 1 dans le
    /// dossier réservé du profil p1), l'outil dans son dossier.
    fn banc_nomme(nom: &str) -> Banc {
        let (d, jeu) = faux_jeu_nomme(nom, &["en"], &["kh2_first", "kh2_fifth"]);
        let mut ligne = ligne_gardee(&jeu);
        let (commun, reserve) = (d.path().join("telechargements"), d.path().join("profil").join("telechargements"));
        let mut patchs = Vec::new();
        for (m, rang, dossier) in [(ML1, 2, &commun), (ML2, 1, &reserve)] {
            std::fs::create_dir_all(dossier).unwrap();
            let p0 = PatchPose { mod_local: m.into(), rang, sha256: String::new(), taille_octets: 0, profil: "p1".into(), reserve: false };
            let f = dossier.join(nom_patch(&p0, ".kh2pcpatch").unwrap());
            std::fs::write(&f, format!("archive {m}")).unwrap();
            patchs.push(PatchPose { sha256: crate::sauvegarde::empreinte(&f).unwrap(), taille_octets: std::fs::metadata(&f).unwrap().len(), ..p0 });
        }
        ligne.patchs = patchs;
        ecrire_ligne(&jeu, &ligne).unwrap();
        let outil = d.path().join("outils").join("khpcpatchmanager");
        std::fs::create_dir_all(&outil).unwrap();
        let exe = outil.join("KHPCPatchManager.exe");
        std::fs::write(&exe, "MZ faux").unwrap();
        let mut action = PatcherCollection::depuis(&action()).unwrap();
        action.cibles = cibles();
        Banc { d, jeu, ligne, action, exe, commun, reserve, defauts: Vec::new() }
    }

    fn banc() -> Banc {
        banc_nomme("KINGDOM HEARTS -HD 1.5+2.5 ReMIX-")
    }

    fn appeler(b: &mut Banc, faux: &FauxKh, outil: &dyn Fn() -> Option<PathBuf>, reserve: bool) -> Resultat<FinAppel> {
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        let archive = move |p: &PatchPose| chemin_archive(p, ".kh2pcpatch", &commun, "p1", &res);
        let v = vu("100");
        let defauts = b.defauts.clone();
        if reserve {
            b.ligne.patchs[0].reserve = true;
        }
        appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &defauts, pret_a_ecrire: &|| true }, &mut b.ligne, abri(), outil, &archive, faux)
    }

    fn appeler_simple(b: &mut Banc, faux: &FauxKh) -> FinAppel {
        let exe = b.exe.clone();
        appeler(b, faux, &move || Some(exe.clone()), false).unwrap()
    }

    /// Après un échec : les cibles valent l'original, la marque est retirée, la ligne est « à rejouer ».
    fn remis_a_l_origine(b: &Banc) {
        for f in fichiers_de(&cibles()) {
            let (c, x) = f.split_once('.').unwrap();
            assert_eq!(contenu(&b.jeu, &f), format!("origine en {c} {x}"), "{f}");
        }
        assert!(lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
        let l = lire_ligne(&b.jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert!(l.en_cours.is_none() && l.apres.is_empty() && l.a_rejouer);
    }

    fn restes_deplaces(b: &Banc) -> Vec<String> {
        let r = dossier_collection(&b.jeu).join("kingdomhearts2finalmix").join("restes");
        let mut v = Vec::new();
        for e in std::fs::read_dir(r).into_iter().flatten().flatten() {
            for f in std::fs::read_dir(e.path()).unwrap().flatten() {
                v.push(f.file_name().to_string_lossy().into_owned());
            }
        }
        v
    }

    #[test]
    fn appel_reussi_pose_la_ligne_et_note_les_empreintes() {
        let mut b = banc();
        let faux = FauxKh::new(Scenario::Reussi);
        let f = appeler_simple(&mut b, &faux);
        assert!(f.reussi && f.code.is_none(), "{f:?}");
        // Les arguments : `-nobackup`, puis les archives par rang croissant (ML2 rang 1, puis ML1 rang 2) ; le dossier
        // courant = celui de l'outil ; jamais le dossier du jeu.
        let (programme, args, dossier) = faux.appel.lock().unwrap().clone().unwrap();
        assert_eq!(programme, b.exe);
        assert_eq!(dossier, b.exe.parent().unwrap());
        assert_eq!(args, [OsString::from("-nobackup"), b.reserve.join(format!("local-{ML2}.kh2pcpatch")).into(), b.commun.join(format!("local-{ML1}.kh2pcpatch")).into()]);
        let jeu = b.jeu.to_string_lossy().to_string();
        assert!(args.iter().all(|a| !a.to_string_lossy().starts_with(&jeu)));
        // Le dossier écrit sur l'entrée, puis la ligne vide après « Done! ».
        let image = b.jeu.join("Image").join("en");
        assert_eq!(String::from_utf8(faux.recu.lock().unwrap().clone()).unwrap(), format!("{}\r\n\r\n", image.display()));
        assert_eq!(contenu(&b.jeu, "kh2_first.pkg"), "patché kh2_first.pkg");
        assert!(!image.join("backup").exists(), "backup/ neuf et vide retiré");
        let l = lire_ligne(&b.jeu, "kingdomhearts2finalmix").unwrap().unwrap();
        assert!(l.en_cours.is_none() && !l.a_rejouer && l.apres.len() == 4);
        assert!(l.apres.iter().any(|a| a.fichier == "kh2_fifth.hed" && a.sha256 == crate::sauvegarde::empreinte(&image.join("kh2_fifth.hed")).unwrap()));
        assert!(lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
        // Le journal : identifiants et nombres seulement (aucun chemin, aucune ligne d'écran).
        assert!(f.journal.iter().all(|j| j.bytes().all(|c| c.is_ascii_alphanumeric() || b" ,_".contains(&c))), "{:?}", f.journal);
        assert!(f.ecran.is_empty());
    }

    #[test]
    fn appel_done_mais_une_exception_est_un_echec() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::Exception));
        assert_eq!((f.reussi, f.code), (false, Some("echec_ecrit")));
        remis_a_l_origine(&b);
        assert!(f.ecran.iter().any(|l| l.contains("System.Exception: boom")), "{:?}", f.ecran);
        assert!(f.journal.iter().all(|j| !j.contains("boom")), "jamais une ligne d'écran au journal");
    }

    #[test]
    fn appel_d_un_patch_reserve_ne_rend_aucune_ligne_d_ecran() {
        let mut b = banc();
        let exe = b.exe.clone();
        let f = appeler(&mut b, &FauxKh::new(Scenario::Exception), &move || Some(exe.clone()), true).unwrap();
        assert_eq!(f.code, Some("echec_ecrit"));
        assert!(f.ecran.is_empty());
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_question_posee_deux_fois_arrete_tout() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::QuestionDeuxFois));
        assert_eq!(f.code, Some("question_reposee"));
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_sans_question_est_un_echec() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::SansQuestion));
        assert_eq!(f.code, Some("question_absente"));
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_delai_depasse_remet_l_origine() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::Delai));
        assert_eq!(f.code, Some("delai"));
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_plantage_remet_l_origine_et_deplace_les_restes() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::Plantage));
        assert_eq!(f.code, Some("pas_de_succes"));
        remis_a_l_origine(&b);
        assert!(!b.jeu.join("Image").join("en").join("kh2_first_20261230101500.pkg").exists());
        assert!(restes_deplaces(&b).contains(&"kh2_first_20261230101500.pkg".to_string()), "déplacé, jamais effacé");
    }

    #[test]
    fn appel_avec_des_restes_est_un_echec() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::Restes));
        assert_eq!(f.code, Some("restes"));
        remis_a_l_origine(&b);
        assert!(restes_deplaces(&b).contains(&"kh2_first_20261230101501.pkg".to_string()));
    }

    #[test]
    fn appel_qui_touche_un_fichier_hors_des_cibles_est_un_echec() {
        let mut b = banc();
        std::fs::write(b.jeu.join("Image").join("en").join("kh2_third.pkg"), "origine").unwrap();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::HorsCibles));
        assert_eq!(f.code, Some("hors_cibles"));
        assert_eq!(message_echec("hors_cibles", true), FICHIER_HORS_CIBLES);
        remis_a_l_origine(&b);
    }

    #[test]
    fn defauts_les_candidats_suivent_les_racines_donnees() {
        let c = candidats_par_defaut(Path::new(r"E:\Epic\KH"), &[PathBuf::from(r"F:\Bib")]);
        assert_eq!(
            c,
            [
                PathBuf::from(r"E:\Epic\KH\Image\en"),
                PathBuf::from(r"E:\Epic\KH\Image\dt"),
                PathBuf::from(r"F:\Bib\steamapps\common\KINGDOM HEARTS -HD 1.5+2.5 ReMIX-\Image\en"),
                PathBuf::from(r"F:\Bib\steamapps\common\KINGDOM HEARTS -HD 1.5+2.5 ReMIX-\Image\dt"),
            ]
        );
    }

    #[test]
    fn defauts_une_autre_installation_refuse_et_la_notre_seule_est_reconnue() {
        let (d, jeu) = faux_jeu(&["en", "dt"], &["kh2_first"]);
        let image = jeu.join("Image").join("en");
        let bib = d.path().join("Bib");
        let autre = candidats_par_defaut(&d.path().join("Epic"), std::slice::from_ref(&bib));
        // Rien n'existe aux emplacements par défaut.
        assert!(!verifier_defauts(&jeu, &image, &autre).unwrap());
        // Une autre installation dans une bibliothèque Steam : refus.
        std::fs::create_dir_all(&autre[2]).unwrap();
        assert!(matches!(verifier_defauts(&jeu, &image, &autre), Err(Erreur::Refus(m)) if m == AUTRE_INSTALLATION));
        // Notre dossier seul (chemin écrit autrement : comparé canonique) : l'outil peut ne pas demander.
        let detour = jeu.join("Image").join("dt").join("..").join("en");
        assert!(verifier_defauts(&jeu, &image, &[detour.clone()]).unwrap());
        // Notre dossier ET l'autre langue de notre jeu : l'outil en trouve deux et demandera.
        assert!(!verifier_defauts(&jeu, &image, &[detour, jeu.join("Image").join("dt")]).unwrap());
    }

    #[test]
    fn appel_refuse_si_une_autre_installation_est_a_l_emplacement_par_defaut() {
        let mut b = banc();
        let autre = b.d.path().join("Epic").join("Image").join("en");
        std::fs::create_dir_all(&autre).unwrap();
        b.defauts = vec![autre];
        let faux = FauxKh::new(Scenario::Reussi);
        let exe = b.exe.clone();
        assert!(matches!(appeler(&mut b, &faux, &move || Some(exe.clone()), false), Err(Erreur::Refus(m)) if m == AUTRE_INSTALLATION));
        assert!(!faux.appele() && lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
    }

    #[test]
    fn appel_sans_question_admis_si_notre_jeu_est_seul_a_l_emplacement_par_defaut() {
        let mut b = banc();
        let image = b.jeu.join("Image").join("en");
        b.defauts = vec![image.clone()];
        let faux = FauxKh { defaut: Some(image), ..FauxKh::new(Scenario::SansQuestion) };
        let f = appeler_simple(&mut b, &faux);
        assert!(f.reussi, "{f:?}");
        assert_eq!(contenu(&b.jeu, "kh2_first.pkg"), "patché kh2_first.pkg");
        // Sans question ET sans aucune cible changée : rien ne prouve que notre dossier a été patché.
        let mut b = banc();
        b.defauts = vec![b.jeu.join("Image").join("en")];
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::SansQuestion));
        assert_eq!(f.code, Some("aucun_changement"));
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_question_posee_mais_rien_de_change_n_est_jamais_note_pose() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::RienFait));
        assert_eq!((f.reussi, f.code), (false, Some("aucun_changement")));
        remis_a_l_origine(&b);
        assert!(lire_ligne(&b.jeu, "kingdomhearts2finalmix").unwrap().unwrap().apres.is_empty(), "rien n'est noté posé");
    }

    #[test]
    fn appel_les_archives_portent_l_extension_servie() {
        // Une archive au nom de téléchargement (`.archive`) n'est jamais passée à l'outil.
        let mut b = banc();
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        for p in &b.ligne.patchs {
            let dossier = if p.mod_local == ML1 { &commun } else { &res };
            std::fs::rename(dossier.join(nom_patch(p, ".kh2pcpatch").unwrap()), dossier.join(nom_archive(p))).unwrap();
        }
        let faux = FauxKh::new(Scenario::Reussi);
        let v = vu("100");
        let exe = b.exe.clone();
        let (c2, r2) = (commun.clone(), res.clone());
        let archive = move |p: &PatchPose| Some(if p.mod_local == ML1 { c2.join(nom_archive(p)) } else { r2.join(nom_archive(p)) });
        let e = appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &[], pret_a_ecrire: &|| true }, &mut b.ligne, abri(), &move || Some(exe.clone()), &archive, &faux).unwrap_err();
        assert!(matches!(e, Erreur::Refus(_)));
        assert!(!faux.appele());
        // Le renommage après le téléchargement : vérifié, puis `local-<id>.kh2pcpatch` à côté.
        let p = b.ligne.patchs.iter().find(|p| p.mod_local == ML1).unwrap().clone();
        let recue = commun.join(nom_archive(&p));
        assert!(renommer_en_patch(&recue, &PatchPose { sha256: sha('e'), ..p.clone() }, ".kh2pcpatch").is_err(), "empreinte");
        assert!(recue.exists());
        assert!(renommer_en_patch(&recue, &p, ".zip").is_err(), "extension hors liste");
        // Les fichiers laissés par le téléchargement : ceux de CET id partent, jamais ceux d'un autre.
        for f in [format!("local-{ML1}.nom"), format!("local-{ML1}.etag"), format!("local-{ML2}.nom"), format!("local-{ML2}.etag")] {
            std::fs::write(commun.join(f), "x").unwrap();
        }
        let n = renommer_en_patch(&recue, &p, ".kh2pcpatch").unwrap();
        assert_eq!(n, commun.join(format!("local-{ML1}.kh2pcpatch")));
        assert!(archive_verifiee(&n, &p) && !recue.exists());
        assert!(!commun.join(format!("local-{ML1}.nom")).exists() && !commun.join(format!("local-{ML1}.etag")).exists());
        assert!(commun.join(format!("local-{ML2}.nom")).exists() && commun.join(format!("local-{ML2}.etag")).exists());
        // L'extension d'un autre sous-jeu (archives bien nommées pour elle) : refus avant tout.
        let mut b = banc();
        b.action.extension = ".kh1pcpatch".into();
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        for p in &b.ligne.patchs {
            let dossier = if p.mod_local == ML1 { &commun } else { &res };
            std::fs::copy(dossier.join(nom_patch(p, ".kh2pcpatch").unwrap()), dossier.join(nom_patch(p, ".kh1pcpatch").unwrap())).unwrap();
        }
        let faux = FauxKh::new(Scenario::Reussi);
        let exe = b.exe.clone();
        let e = appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &[], pret_a_ecrire: &|| true }, &mut b.ligne, abri(), &move || Some(exe.clone()), &move |p| chemin_archive(p, ".kh1pcpatch", &commun, "p1", &res), &faux);
        assert!(e.is_err());
        assert!(!faux.appele());
    }

    #[test]
    fn appel_archive_changee_apres_la_remise_n_est_pas_lancee() {
        let mut b = banc();
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        let n = std::cell::Cell::new(0);
        // Les deux premières lectures (préparation) passent ; la revérification d'après la remise voit l'archive changée.
        let archive = move |p: &PatchPose| {
            n.set(n.get() + 1);
            if n.get() > 2 {
                for d in [&commun, &res] {
                    let f = d.join(nom_patch(p, ".kh2pcpatch").unwrap());
                    if f.exists() {
                        std::fs::write(&f, "autre!!!!!!!!!!").unwrap();
                    }
                }
            }
            chemin_archive(p, ".kh2pcpatch", &commun, "p1", &res)
        };
        let faux = FauxKh::new(Scenario::Reussi);
        let v = vu("100");
        let exe = b.exe.clone();
        let f = appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &[], pret_a_ecrire: &|| true }, &mut b.ligne, abri(), &move || Some(exe.clone()), &archive, &faux).unwrap();
        assert_eq!(f.code, Some("archive_changee"));
        assert!(!faux.appele());
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_jeu_ouvert_apres_la_remise_n_est_pas_lance() {
        let mut b = banc();
        let n = std::cell::Cell::new(0);
        // Libre au début et juste avant la marque ; ouvert juste avant le lancement.
        let pret = move || {
            n.set(n.get() + 1);
            n.get() < 3
        };
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        let faux = FauxKh::new(Scenario::Reussi);
        let v = vu("100");
        let exe = b.exe.clone();
        let f = appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &[], pret_a_ecrire: &pret }, &mut b.ligne, abri(), &move || Some(exe.clone()), &move |p| chemin_archive(p, ".kh2pcpatch", &commun, "p1", &res), &faux).unwrap();
        assert_eq!(f.code, Some("jeu_ouvert"));
        assert_eq!(message_echec("jeu_ouvert", true), JEU_OUVERT_PENDANT);
        assert!(!faux.appele());
        remis_a_l_origine(&b);
        // Ouvert juste avant la marque : refus, rien n'est écrit.
        let mut b = banc();
        let n = std::cell::Cell::new(0);
        let pret = move || {
            n.set(n.get() + 1);
            n.get() < 2
        };
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        let exe = b.exe.clone();
        let e = appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &[], pret_a_ecrire: &pret }, &mut b.ligne, abri(), &move || Some(exe.clone()), &move |p| chemin_archive(p, ".kh2pcpatch", &commun, "p1", &res), &faux);
        assert!(matches!(e, Err(Erreur::Refus(m)) if m == JEU_OUVERT));
        assert!(lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
    }

    #[test]
    fn appel_le_message_hors_cibles_suit_la_boutique() {
        assert_eq!(message_echec("hors_cibles", true), FICHIER_HORS_CIBLES);
        assert_eq!(message_echec("hors_cibles", false), FICHIER_HORS_CIBLES_AUTRE);
        assert!(!FICHIER_HORS_CIBLES_AUTRE.contains("Steam"));
    }

    #[test]
    fn appel_la_ligne_decide_des_lignes_d_ecran() {
        // Aucun patch réservé : l'écran est rendu ; une ligne relue d'avant ce champ : réservée par prudence.
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::Exception));
        assert!(!f.ecran.is_empty());
        let p: PatchPose = serde_json::from_value(json!({"mod_local": ML1, "rang": 1, "sha256": sha('a'), "taille_octets": 1, "profil": "p1"})).unwrap();
        assert!(p.reserve);
    }

    #[test]
    fn version_du_sous_jeu_lit_aussi_le_programme() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first"]);
        // Pas de programme : version de l'exe inconnue, buildid gardé.
        assert_eq!(version_du_sous_jeu(&jeu, "kingdomhearts2finalmix", Some("7".into())), VersionJeu { buildid: Some("7".into()), version_exe: None });
        assert_eq!(exe_du_sous_jeu("kingdomhearts2finalmix"), Some("KINGDOM HEARTS II FINAL MIX.exe"));
        assert_eq!(exe_du_sous_jeu("autre"), None);
        // Une DLL de Windows COPIÉE dans le temporaire sous le nom du sous-jeu (seule lecture du dossier système, comme
        // le test de `mods::version_produit`) : sa version est lue, sans l'exécuter.
        let exe = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32").join("kernel32.dll");
        std::fs::copy(&exe, jeu.join("KINGDOM HEARTS II FINAL MIX.exe")).unwrap();
        let v = version_du_sous_jeu(&jeu, "kingdomhearts2finalmix", None);
        assert!(v.version_exe.is_some(), "le programme copié porte une version");
        assert_eq!(v.version_exe, crate::mods::version_produit(&jeu.join("KINGDOM HEARTS II FINAL MIX.exe")));
    }

    #[test]
    fn reprise_tentee_une_fois_par_session_ou_apres_un_changement() {
        let id = 987_654_321;
        let fini = || async { Some(BilanReprise { journal: vec!["x".into()], a_retenter: false }) };
        let tenter = |sig: &str, id: i64| tauri::async_runtime::block_on(tenter_reprise(id, sig, || Some(()), || async { Ok(AbriFait::pour_test(id)) }, |_| fini()));
        assert!(tenter("a", id).is_some());
        assert!(tenter("a", id).is_none(), "déjà tentée : ni abri ni reprise");
        assert!(tenter("b", id).is_some(), "nouveau geste interrompu");
        assert!(tenter("a", id + 1).is_some(), "un autre jeu");
        // La signature change avec un nouveau geste interrompu.
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        assert_eq!(signature_interruptions(&jeu), "");
        couper_pendant_l_appel(&jeu, &mut l);
        assert!(signature_interruptions(&jeu).starts_with("kingdomhearts2finalmix:"));
    }

    #[test]
    fn reprise_utile_jamais_perdue() {
        use std::cell::Cell;
        let id = 987_654_400;
        let abris = Cell::new(0);
        let abriter = || {
            abris.set(abris.get() + 1);
            async { Ok(AbriFait::pour_test(id)) }
        };
        let bloc = |occ: bool, abri_ok: bool, a_retenter: bool, arret: bool| {
            tauri::async_runtime::block_on(tenter_reprise(
                id,
                "s",
                || occ.then_some(()),
                || {
                    abris.set(abris.get() + 1);
                    async move { if abri_ok { Ok(AbriFait::pour_test(id)) } else { Err(Erreur::Refus("abri".into())) } }
                },
                |_| async move { (!arret).then(|| BilanReprise { journal: vec![], a_retenter }) },
            ))
        };
        // Le jeu occupé ailleurs : rien n'est noté, la reprise revient.
        assert!(bloc(false, true, false, false).is_none());
        assert_eq!(abris.get(), 0);
        // L'abri échoue : oubliée, retentée à l'affichage suivant.
        assert!(bloc(true, false, false, false).is_some());
        // Le jeu était (ou s'est) ouvert : oubliée.
        assert!(bloc(true, true, true, false).is_some());
        // La reprise s'est arrêtée : oubliée.
        assert!(bloc(true, true, false, true).is_some());
        assert_eq!(abris.get(), 3);
        // Faite : notée, plus jamais d'abri pour la même signature.
        assert!(tauri::async_runtime::block_on(tenter_reprise(id, "s", || Some(()), abriter, |_| async { Some(BilanReprise::default()) })).is_some());
        assert!(tauri::async_runtime::block_on(tenter_reprise(id, "s", || Some(()), abriter, |_| async { Some(BilanReprise::default()) })).is_none());
        assert_eq!(abris.get(), 4);
    }

    #[test]
    fn reprise_refusee_ne_change_pas_la_signature() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        couper_pendant_l_appel(&jeu, &mut l);
        // Une réparation des originaux réécrit la ligne (anciens notés sans dossier), puis la version a changé : refus.
        l.anciens = l.originaux.clone();
        ecrire_ligne(&jeu, &l).unwrap();
        let avant = signature_interruptions(&jeu);
        let lu = std::fs::read(dossier_collection(&jeu).join("kingdomhearts2finalmix").join("ligne.json")).unwrap();
        let id = 987_654_500;
        let essai = || {
            tauri::async_runtime::block_on(tenter_reprise(id, &signature_interruptions(&jeu), || Some(()), || async { Ok(AbriFait::pour_test(id)) }, |a| async {
                Some(reprendre_tout(&jeu, id, &|_| vu("101"), &|| true, a))
            }))
        };
        let j = essai().unwrap();
        assert!(j[0].contains("refusee"), "{j:?}");
        assert_ne!(std::fs::read(dossier_collection(&jeu).join("kingdomhearts2finalmix").join("ligne.json")).unwrap(), lu, "la ligne a bien été réécrite");
        assert_eq!(signature_interruptions(&jeu), avant, "même geste interrompu");
        assert!(essai().is_none(), "affichage suivant : ni abri ni nouvelle tentative");
    }

    #[test]
    fn reprise_revoit_le_jeu_avant_chaque_copie_et_chaque_renommage() {
        use std::cell::Cell;
        let im = |jeu: &Path| jeu.join("Image").join("en");
        // Le jeu s'ouvre une fois la première cible remise : la suivante n'est même pas copiée.
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        couper_pendant_l_appel(&jeu, &mut l);
        let vu_provisoire = Cell::new(false);
        let libre = || {
            let ouvert = std::fs::read_to_string(im(&jeu).join("kh2_first.pkg")).is_ok_and(|t| t == "origine en kh2_first pkg");
            if ouvert && std::fs::read_dir(im(&jeu)).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".frogtend-tmp") && e.file_name() != "kh2_fifth.pkg.frogtend-tmp") {
                vu_provisoire.set(true);
            }
            !ouvert
        };
        let b = reprendre_tout(&jeu, ID, &|_| vu("100"), &libre, abri());
        assert!(b.a_retenter && b.journal[0].contains("jeu ouvert"), "{b:?}");
        assert!(!vu_provisoire.get(), "aucune copie commencée une fois le jeu ouvert");
        assert_eq!(contenu(&jeu, "kh2_first.hed"), "patché kh2_first.hed", "la cible suivante n'est pas touchée");
        assert_eq!(sous_jeux_interrompus(&jeu), ["kingdomhearts2finalmix"], "la marque reste");
        // Le jeu s'ouvre PENDANT la copie de la première cible : elle n'est pas renommée.
        let (_d2, jeu2) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l2 = ligne_gardee(&jeu2);
        simuler_patch(&jeu2, &mut l2, "patché");
        couper_pendant_l_appel(&jeu2, &mut l2);
        std::fs::remove_file(im(&jeu2).join("kh2_fifth.pkg.frogtend-tmp")).unwrap();
        let libre2 = || !im(&jeu2).join("kh2_first.pkg.frogtend-tmp").exists();
        let b2 = reprendre_tout(&jeu2, ID, &|_| vu("100"), &libre2, abri());
        assert!(b2.a_retenter, "{b2:?}");
        assert_eq!(contenu(&jeu2, "kh2_first.pkg"), "à moitié", "jamais renommée jeu ouvert");
        assert!(!im(&jeu2).join("kh2_first.pkg.frogtend-tmp").exists(), "le provisoire est retiré");
        assert_eq!(sous_jeux_interrompus(&jeu2), ["kingdomhearts2finalmix"]);
    }

    #[test]
    fn reprise_attend_si_le_jeu_est_ouvert_apres_l_abri() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        couper_pendant_l_appel(&jeu, &mut l);
        let j = reprendre_tout(&jeu, ID, &|_| vu("100"), &|| false, abri());
        assert!(j.a_retenter);
        let j = j.journal;
        assert!(j[0].contains("jeu ouvert"), "{j:?}");
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "à moitié", "rien touché");
        assert_eq!(sous_jeux_interrompus(&jeu), ["kingdomhearts2finalmix"], "la marque reste");
    }

    #[test]
    fn restes_comptes_jamais_nettoyes() {
        let mut b = banc();
        assert_eq!(etat_sous_jeu(&b.jeu, "kingdomhearts2finalmix").unwrap().restes_octets, 0);
        appeler_simple(&mut b, &FauxKh::new(Scenario::Plantage));
        let e = etat_sous_jeu(&b.jeu, "kingdomhearts2finalmix").unwrap();
        assert_eq!(e.restes_octets, "sortie".len() as u64);
        assert!(e.a_rejouer && !e.interrompu && e.patchs == 2);
        assert_eq!(restes_deplaces(&b), ["kh2_first_20261230101500.pkg"], "gardé");
    }

    #[test]
    fn appel_done_mais_une_cible_vide_est_un_echec() {
        let mut b = banc();
        let f = appeler_simple(&mut b, &FauxKh::new(Scenario::CibleManquante));
        assert_eq!(f.code, Some("cible_absente"));
        remis_a_l_origine(&b);
    }

    #[test]
    fn appel_refuse_un_jeu_ouvert_sans_rien_ecrire() {
        let mut b = banc();
        let faux = FauxKh { ouvert: true, ..FauxKh::new(Scenario::Reussi) };
        let exe = b.exe.clone();
        assert!(matches!(appeler(&mut b, &faux, &move || Some(exe.clone()), false), Err(Erreur::Refus(m)) if m == JEU_OUVERT));
        assert!(!faux.appele() && lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
    }

    #[test]
    fn appel_outil_modifie_juste_avant_n_est_pas_lance() {
        let mut b = banc();
        let faux = FauxKh::new(Scenario::Reussi);
        let n = std::cell::Cell::new(0);
        let exe = b.exe.clone();
        // Intact à la préparation, modifié au contrôle d'avant le lancement.
        let outil = move || {
            n.set(n.get() + 1);
            (n.get() == 1).then(|| exe.clone())
        };
        let f = appeler(&mut b, &faux, &outil, false).unwrap();
        assert_eq!(f.code, Some("outil_modifie"));
        assert!(!faux.appele());
        remis_a_l_origine(&b);
        // Modifié dès la préparation : refus, rien n'est écrit.
        let mut b = banc();
        let e = appeler(&mut b, &faux, &|| None, false).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == OUTIL_MODIFIE));
        assert!(lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none() && b.ligne.en_cours.is_none());
    }

    #[test]
    fn appel_refuse_un_chemin_non_ascii_avant_tout() {
        let mut b = banc_nomme("Kingdom Hearts édition");
        let faux = FauxKh::new(Scenario::Reussi);
        let e = appeler(&mut b, &faux, &|| Some(PathBuf::from("inutile")), false).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == CHEMIN_NON_ASCII), "{e:?}");
        assert!(!faux.appele());
        assert!(lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
        let _ = &b.d;
    }

    #[test]
    fn appel_refuse_frogtend_administrateur_et_un_abri_d_un_autre_jeu() {
        let mut b = banc();
        let faux = FauxKh { eleve: true, ..FauxKh::new(Scenario::Reussi) };
        let exe = b.exe.clone();
        assert!(matches!(appeler(&mut b, &faux, &move || Some(exe.clone()), false), Err(Erreur::Refus(m)) if m == FROGTEND_ADMIN));
        assert!(!faux.appele());
        let faux = FauxKh::new(Scenario::Reussi);
        let (commun, res) = (b.commun.clone(), b.reserve.clone());
        let v = vu("100");
        let e = appeler_ligne(&DemandeAppel { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &v, defauts: &[], pret_a_ecrire: &|| true }, &mut b.ligne, AbriFait::pour_test(ID + 1), &|| None, &move |p| chemin_archive(p, ".kh2pcpatch", &commun, "p1", &res), &faux).unwrap_err();
        assert_eq!(e.to_string(), ABRI_AUTRE_JEU);
        assert!(!faux.appele());
    }

    #[test]
    fn appel_refuse_une_archive_absente_sans_rien_ecrire() {
        let mut b = banc();
        std::fs::remove_file(b.reserve.join(format!("local-{ML2}.kh2pcpatch"))).unwrap();
        let faux = FauxKh::new(Scenario::Reussi);
        let exe = b.exe.clone();
        let e = appeler(&mut b, &faux, &move || Some(exe.clone()), false).unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == PATCH_AUTRE_PROFIL));
        assert!(!faux.appele() && lire_etat(&b.jeu, "kingdomhearts2finalmix").is_none());
    }

    #[test]
    fn reprise_au_demarrage_reprend_chaque_geste_interrompu_sans_rien_lancer() {
        let (_d, jeu) = faux_jeu(&["en"], &["kh2_first", "kh2_fifth"]);
        let mut l = ligne_gardee(&jeu);
        simuler_patch(&jeu, &mut l, "patché");
        assert!(sous_jeux_interrompus(&jeu).is_empty());
        couper_pendant_l_appel(&jeu, &mut l);
        assert_eq!(sous_jeux_interrompus(&jeu), ["kingdomhearts2finalmix"]);
        let j = reprendre_tout(&jeu, ID, &|_| vu("100"), &|| true, abri());
        assert!(!j.a_retenter);
        let j = j.journal;
        assert_eq!(j.len(), 1);
        assert!(j[0].starts_with("kingdomhearts2finalmix reprise remis "), "{j:?}");
        assert_eq!(contenu(&jeu, "kh2_first.pkg"), "origine en kh2_first pkg");
        assert!(sous_jeux_interrompus(&jeu).is_empty());
    }
}
