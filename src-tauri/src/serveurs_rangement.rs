//! SV7 (lot Serveurs, ✅ Seb 02/12) : RANGER une installation Minecraft Hikari déjà présente HORS de Frogtend dans un
//! emplacement des jeux PC « Windows » (`<emplacement>\serveurs\minecraft-hikari`). Cahier des charges : `docs/PLAN.md`,
//! « SV7 — avis des experts contrat, lancement, interface » et « ✅ Choix de Seb » (02/12 ; le PLAN les date du 03/12).
//!
//! ⚠ CODÉ MAIS CACHÉ (choix de Seb) : `RANGEMENT_OUVERT` est FAUX tant qu'un essai réel avec Seb ne l'a pas validé. Faux,
//! le cœur ne dit jamais `hors_frogtend` à l'interface et refuse de PRÉPARER ou COMMENCER un rangement (« pas encore
//! disponible ») ; une note déjà là garde ses sorties (« ▶ Finir », « ↩ Remettre », « 🗑 Effacer »).
//! Les tests passent l'interrupteur en paramètre (`ouvert`), jamais la constante.
//!
//! La méthode servie (besoin 70, `infos.existant.deplacement.methode` = `sauvegarder_desinstaller_reinstaller_restaurer`,
//! liste fermée), lue en champs STRUCTURÉS (`garder`, `exclure` : `serveurs::rangement_servi`) — jamais les textes
//! `a_garder` / `ne_pas_restaurer`. Un AUTOMATE noté sur disque (`serveurs-deplacements.json`, par PC, écrit AVANT chaque
//! geste, sous le verrou des notes) :
//! 0. `Accord` : le « oui » de la personne, lié à l'ANCIEN dossier, au NOUVEAU et à l'empreinte de l'installeur ; la place
//!    mesurée sur le VRAI contenu (copie de sécurité + installeur + taille installée + restauration + marge) ;
//! 1. `Installeur` : l'installeur téléchargé et vérifié (SV6) AVANT tout geste qui détruit ;
//! 2. `Abri` : la copie de sécurité de TOUT l'ancien dossier sauf `instances\Hikari\instance.cfg` (unins000 efface tout,
//!    captures et autres instances comprises), vérifiée octet par octet, un manifeste (chemin, taille, sha256, date) ;
//!    `accounts.json` est copié comme des octets, jamais lu comme du texte, jamais au journal ; un lien ou une jonction
//!    dans l'ancien dossier : refus (jamais suivi) ;
//! 3. `Desinstallation` : le dernier relevé (jeu fermé : aucun Java ni Prism du dossier ; copie toujours fidèle : taille et
//!    date des fichiers de `garder`, sinon la copie est refaite), puis `unins000.exe` par `PcInno::executer` (jamais
//!    élevé : 740 = refus), avec les arguments de Frogtend (`parametres_desinstallation`) ;
//! 4. `Desinstalle` : la PREUVE par l'état, sondée jusqu'à 120 s (règle servie par Firehouse 4.36.0,
//!    `preuve_de_fin_desinstallation`, jamais lue comme texte) : la clé `_is1` absente ET l'ancien dossier DISPARU, et
//!    aucun désinstalleur vivant (Inno se recopie en `_iu*.tmp` ; le premier rend la main avant la fin). Un dossier encore
//!    là est un ÉCHEC (un fichier peut-être encore ouvert) : rien n'est effacé par Frogtend, le rangement est
//!    interrompu (« ↩ Remettre comme avant » proposé) ;
//! 5. `Installation` : l'installation de SV6 (`recevoir_installeur` puis `lancer_installeur`) dans le nouveau dossier ;
//! 6. `Restauration` : `garder` sauf `exclure`, depuis la copie, jamais par-dessus un fichier que l'installeur n'a pas posé
//!    (liste relevée juste après l'installation) ; relançable sans dommage ;
//! 7. `Fini` : la note d'installation (SV6) est écrite ; la copie de sécurité RESTE jusqu'à une partie réussie (Java vu,
//!    `JAVA_VU_S`) ET un « oui » de la personne (« 🗑 Effacer la copie de sécurité »).
//!
//! Avant le retrait (étapes 0 à 3), l'ancienne installation est INTACTE : un refus abandonne le rangement et retire la
//! copie commencée par Frogtend (seulement après avoir revu que l'original est là). Correction B1 (relectures du 02/12) :
//! `retrait_lance` est noté AVANT le lancement du désinstalleur ; dès lors la copie n'est plus JAMAIS effacée ni refaite,
//! et le seul retour à `Abri` exige aucun désinstalleur vivant ET l'ancien dossier identique au manifeste. B3 : la
//! restauration n'écrit jamais dans un dossier sans installation prouvée à cet endroit ; « Remettre » est refusé quand
//! le jeu est déjà réinstallé dans le nouveau dossier. Après le retrait, un échec laisse le
//! rangement « interrompu » : « ▶ Finir le rangement » reprend à l'étape notée ; « ↩ Remettre comme avant » (le « oui » de
//! la personne) réinstalle dans l'ANCIEN dossier (s'il est vide ou absent) et restaure — sinon la copie reste, et le
//! message dit où. Pendant tout le rangement l'état rendu est `installation` (« ▶ Jouer » et « ⬇ Installer » fermés),
//! même après un redémarrage.
//!
//! Journal : la clé, des mots, des nombres — JAMAIS un chemin, un compte, une adresse, ni le contenu d'`instance.cfg`
//! ou d'`accounts.json`.

use crate::erreurs::{Erreur, Resultat};
use crate::lancement::ProcessusVu;
use crate::noyau::Noyau;
use crate::serveurs::{cle_desinstallation, ElementGarde, ProgrammeServeur, RecetteRangement, INSTANCE_CFG};
use crate::serveurs_installation::{
    dossier_installeurs, ecrire_carte, lire_carte, nom_hikari, nom_installeur, verrou_notes, BilanHikari, PcInno, Plan,
};
use crate::serveurs_minecraft::{detecter, hikari_existant, EtatHikari};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// ⚠ L'INTERRUPTEUR (✅ Seb 03/12 : codé mais caché). Faux : aucun rangement, `hors_frogtend` jamais vrai. Ouvert
/// seulement après un essai réel avec Seb.
pub const RANGEMENT_OUVERT: bool = false;

/// La note PAR PC des rangements (dossier de données de Frogtend).
pub const FICHIER_RANGEMENTS: &str = "serveurs-deplacements.json";
/// Le début du nom d'une copie de sécurité (`abri-<secondes>`), dans le dossier des installeurs du serveur.
pub const PREFIXE_ABRI: &str = "abri-";
/// Un manifeste plus gros que ça n'est pas lu.
const PLAFOND_MANIFESTE: u64 = 64 * 1024 * 1024;
/// Le temps laissé au désinstalleur (il n'est jamais tué).
pub const DELAI_DESINSTALLEUR: Duration = Duration::from_secs(10 * 60);
/// La preuve de la désinstallation est sondée jusqu'à ce plafond (le premier désinstalleur rend la main avant la fin).
pub const PLAFOND_PREUVE: Duration = Duration::from_secs(120);
/// Les arguments de désinstallation posés par Frogtend (dans la liste blanche `ARGUMENTS_DESINSTALLATION_PERMIS`).
pub const ARGUMENTS_DESINSTALLATION: &str = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART";

pub const PAS_DISPONIBLE: &str = "Ranger Minecraft Hikari dans Frogtend n’est pas encore disponible.";
const PAS_PRIS: &str = "Frogtend ne sait pas ranger le jeu de ce serveur : il reste où il est, et tu peux jouer comme avant.";
const MESSAGE_ADMIN_RETRAIT: &str = "Le désinstalleur de l’ancien dossier demande les droits administrateur : Frogtend ne le lance pas. Rien n’a bougé.";
/// B3 : « ↩ Remettre » refusé, le jeu est déjà réinstallé dans le nouveau dossier.
pub const MESSAGE_DEJA_REINSTALLE: &str = "Minecraft est déjà réinstallé : « ▶ Finir le rangement » remet tes affaires.";
const MESSAGE_RETRAIT_IMPOSSIBLE: &str = "Le désinstalleur de l’ancien dossier n’a pas pu démarrer. Rien n’a bougé.";

/// Le message quand un rangement est déjà noté (en cours ou interrompu).
pub fn message_deja(nom: &str) -> String {
    format!("Le rangement de {nom} est déjà commencé : utilise « ▶ Finir le rangement » ou « ↩ Remettre comme avant ».")
}

/// Le jeu est ouvert au dernier relevé.
pub fn message_ouvert(nom: &str) -> String {
    format!("{nom} est ouvert : ferme-le, puis recommence. Rien n’a bougé.")
}

// ───────────────────────────── Les notes (par PC) ─────────────────────────────

/// Où en est un rangement (l'ordre compte : tout ce qui est après `Abri` a touché à l'ancienne installation).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Etape {
    Accord,
    Installeur,
    Abri,
    Desinstallation,
    Desinstalle,
    Installation,
    Restauration,
    Fini,
}

impl Etape {
    pub fn mot(self) -> &'static str {
        match self {
            Etape::Accord => "accord",
            Etape::Installeur => "installeur",
            Etape::Abri => "abri",
            Etape::Desinstallation => "desinstallation",
            Etape::Desinstalle => "desinstalle",
            Etape::Installation => "installation",
            Etape::Restauration => "restauration",
            Etape::Fini => "fini",
        }
    }
}

/// Un rangement noté (dossier de données, par PC). Les dossiers n'en sortent jamais vers le journal.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NoteRangement {
    pub cle: String,
    pub etape: Etape,
    /// L'ancien dossier (celui d'`InstallLocation` à l'accord).
    pub ancien: String,
    /// Le nouveau dossier (`<emplacement>\serveurs\minecraft-hikari`).
    pub nouveau: String,
    /// L'emplacement des jeux choisi (la copie et l'installeur sont dans son dossier d'installeurs).
    pub emplacement: String,
    /// L'empreinte de l'installeur accepté.
    pub sha256: String,
    /// La copie de sécurité (`<emplacement>\Installeurs Frogtend\serveurs\<cle>\abri-<secondes>`).
    pub abri: String,
    #[serde(default)]
    pub abri_octets: u64,
    #[serde(default)]
    pub abri_fichiers: u64,
    pub garder: Vec<ElementGarde>,
    pub exclure: Vec<String>,
    /// « ↩ Remettre comme avant » est en cours : l'installation vise l'ANCIEN dossier.
    #[serde(default)]
    pub retour: bool,
    /// Les fichiers de la copie laissés de côté à la restauration (un fichier que l'installeur n'a pas posé était là).
    #[serde(default)]
    pub conflits: u64,
    /// Une partie a réussi depuis (Java vu `JAVA_VU_S`) : la copie peut être effacée, sur un « oui ».
    #[serde(default)]
    pub partie_reussie: bool,
    pub date: String,
    /// Correction B1 (relectures du 02/12) : le désinstalleur a été LANCÉ (noté AVANT `PcInno::executer`). Dès qu'il est
    /// vrai, la copie n'est plus JAMAIS effacée ni refaite, et le rangement n'est plus jamais abandonné ; le seul retour
    /// à `Abri` permis : aucun désinstalleur vivant ET l'ancien dossier IDENTIQUE au manifeste (`ancien_identique`).
    #[serde(default)]
    pub retrait_lance: bool,
    /// I3 : ce que le rangement sait de l'installeur et du jeu, noté à l'accord — « Finir », « Remettre » et « Effacer »
    /// ne dépendent plus de la recette du moment (Firehouse peut retirer `deplacement`, ou être injoignable).
    #[serde(default)]
    pub relatif: String,
    #[serde(default)]
    pub appid: String,
    #[serde(default)]
    pub programme: String,
    #[serde(default)]
    pub desinstalleur: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub taille: u64,
    /// La taille installée servie (octets ; 0 : inconnue) et ce qui sera remis : la place se remesure à la reprise.
    #[serde(default)]
    pub taille_installee: u64,
    #[serde(default)]
    pub a_remettre: u64,
    /// « Tu gardes tout » (I) : les fichiers qui ne sont QUE dans la copie (hors `garder`, ni exclus, ni posés par
    /// l'installeur), plus les conflits — comptés à `Fini`.
    #[serde(default)]
    pub hors_garde: u64,
}

impl NoteRangement {
    /// Le dossier que l'installation vise : le nouveau, ou l'ancien pendant un retour arrière.
    pub fn cible(&self) -> PathBuf {
        PathBuf::from(if self.retour { &self.ancien } else { &self.nouveau })
    }

    /// Le programme de serveur RECONSTRUIT depuis la note (I3) : de quoi recevoir et lancer l'installeur accepté, sans
    /// la recette du moment.
    pub fn programme(&self) -> ProgrammeServeur {
        ProgrammeServeur {
            programme: self.programme.clone(),
            appid_existant: Some(self.appid.clone()),
            version_installeur: self.version.clone(),
            sha256: self.sha256.clone(),
            taille: self.taille,
            arguments_silencieux: ARGUMENTS_DESINSTALLATION.into(),
            dossier: self.relatif.clone(),
            argument_dossier: crate::serveurs::ARGUMENT_DOSSIER.into(),
            taille_installee: (self.taille_installee > 0).then_some(self.taille_installee),
            desinstalleur: self.desinstalleur.clone(),
            ..Default::default()
        }
    }
}

/// Un chemin absolu `X:\…` sur un lecteur FIXE, sans « . » ni « .. » (I5).
fn absolu_fixe(p: &Path) -> bool {
    let t = p.to_string_lossy();
    let o = t.as_bytes();
    o.len() > 3 && o[0].is_ascii_alphabetic() && o[1] == b':' && o[2] == b'\\' && crate::garde::cle(p).is_some() && crate::serveurs_minecraft::lecteur_fixe(o[0] as char)
}

/// I5 : une note relue n'est prise que si elle a la forme que Frogtend écrit — l'emplacement et l'ancien dossier absolus
/// sur un lecteur fixe (l'ancien sans lien ni jonction), la copie EXACTEMENT `<emplacement>\Installeurs
/// Frogtend\serveurs\<cle>\abri-<chiffres>`, le nouveau dossier EXACTEMENT `<emplacement>\<relatif servi>`, et ce qui
/// sert à lancer (désinstalleur, programme, AppId) de forme sûre. Sinon elle est ignorée (jamais suivie).
pub fn note_valide(n: &NoteRangement) -> bool {
    let (emp, abri, nouveau, ancien) = (Path::new(&n.emplacement), Path::new(&n.abri), Path::new(&n.nouveau), Path::new(&n.ancien));
    let nom_abri = abri.file_name().and_then(|x| x.to_str()).unwrap_or("");
    let chiffres = nom_abri.strip_prefix(PREFIXE_ABRI).is_some_and(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()));
    let abri_ok = chiffres && abri.parent().is_some_and(|p| crate::boutiques::cle_chemin(p) == crate::boutiques::cle_chemin(&dossier_installeurs(emp, &n.cle)));
    let nouveau_ok = !n.relatif.is_empty() && crate::serveurs::dossier_relatif_sur(&n.relatif) && crate::boutiques::cle_chemin(nouveau) == crate::boutiques::cle_chemin(&crate::serveurs_installation::destination(emp, &n.relatif));
    let ancien_ok = absolu_fixe(ancien) && !crate::garde::lien_entre(&PathBuf::from(&n.ancien[..3]), ancien);
    absolu_fixe(emp)
        && abri_ok
        && nouveau_ok
        && ancien_ok
        && crate::serveurs::desinstalleur_sur(&n.desinstalleur)
        && crate::serveurs::nom_programme_sur(&n.programme)
        && crate::serveurs::appid_guid_sur(&n.appid)
        && n.sha256.len() == 64
        && n.sha256.bytes().all(|b| b.is_ascii_hexdigit())
}

fn fichier_notes(donnees: &Path) -> PathBuf {
    donnees.join(FICHIER_RANGEMENTS)
}

/// Les rangements notés sur ce PC (une note abîmée ou trop grosse : aucun — jamais un blocage).
pub fn notes(donnees: &Path) -> BTreeMap<String, NoteRangement> {
    lire_carte::<NoteRangement>(&fichier_notes(donnees)).into_iter().filter(|(k, n)| crate::serveurs::cle_sure(k) && n.cle == *k && note_valide(n)).collect()
}

/// Le rangement noté de ce serveur, s'il y en a un.
pub fn note(donnees: &Path, cle: &str) -> Option<NoteRangement> {
    notes(donnees).remove(cle)
}

/// Un rangement noté, pas fini, qui a TOUCHÉ à l'ancienne installation (le retrait lancé, ou au-delà) : « installation »
/// pour la carte, « ▶ Jouer » fermé. Avant le retrait (interface 3), rien n'a bougé : « ▶ Jouer » reste ouvert.
pub fn rangement_en_cours(donnees: &Path, cle: &str) -> bool {
    note(donnees, cle).is_some_and(|n| n.etape != Etape::Fini && apres_retrait(&n))
}

/// Le retrait de l'ancien dossier est-il en cours ou fait (étape `Desinstallation` ou au-delà) ? Revenue à `Abri` après
/// un désinstalleur refusé ou sans effet, l'ancienne installation a été revue IDENTIQUE à la copie : rien n'a bougé,
/// « ▶ Jouer » reste ouvert (la copie, elle, reste protégée par `retrait_lance`).
pub fn apres_retrait(n: &NoteRangement) -> bool {
    n.etape >= Etape::Desinstallation
}

/// SV7 : le message de la fenêtre « ⏳ Attends la fin » (le même dans l'interface : `blocageSortieRangement`).
pub fn message_moitie_range(nom: &str) -> String {
    format!("{nom} est à moitié rangé : laisse-le finir.")
}

/// Interface 5 : fermer Frogtend est-il interdit maintenant ? Oui SEULEMENT pendant un rangement tenu par ce Frogtend
/// APRÈS le retrait (I-b : pendant l'installeur de SV6, la fermeture reste permise après « Fermer quand même », comme en
/// 0.239.0 ; l'installeur continue seul et le rattrapage le retrouve). La garde EN MÉMOIRE est regardée d'abord : les
/// notes (fichier) ne sont lues que si une garde est tenue — jamais un Alt+F4 figé par une lecture de disque.
pub fn fermeture_bloquee(donnees: &Path) -> Option<String> {
    let tenues = crate::partie::InstallationEnCours::tenues(donnees);
    if tenues.is_empty() {
        return None;
    }
    notes(donnees)
        .values()
        .any(|n| n.etape != Etape::Fini && apres_retrait(n) && tenues.contains(&crate::serveurs::id_partie_serveur(&n.cle)))
        .then(|| message_moitie_range(&nom_hikari("")))
}

/// Écrit la note (sous le verrou des notes, par un fichier temporaire puis un renommage) : AVANT chaque geste.
fn noter(donnees: &Path, n: &NoteRangement) -> Resultat<()> {
    let _v = verrou_notes();
    let mut c = lire_carte::<NoteRangement>(&fichier_notes(donnees));
    c.insert(n.cle.clone(), n.clone());
    ecrire_carte(&fichier_notes(donnees), &c)
}

fn oublier(donnees: &Path, cle: &str) {
    let _v = verrou_notes();
    let mut c = lire_carte::<NoteRangement>(&fichier_notes(donnees));
    if c.remove(cle).is_some() {
        let f = fichier_notes(donnees);
        if c.is_empty() {
            let _ = std::fs::remove_file(f);
        } else {
            let _ = ecrire_carte(&f, &c);
        }
    }
}

/// SV7 : une partie de Minecraft a RÉUSSI (Java vu `JAVA_VU_S`) : la copie de sécurité d'un rangement fini peut
/// maintenant être effacée — sur un « oui » de la personne, jamais seule.
pub fn noter_partie_reussie(donnees: &Path, cle: &str) {
    let _v = verrou_notes();
    let mut c = lire_carte::<NoteRangement>(&fichier_notes(donnees));
    if let Some(n) = c.get_mut(cle).filter(|n| n.etape == Etape::Fini && !n.partie_reussie) {
        n.partie_reussie = true;
        let _ = ecrire_carte(&fichier_notes(donnees), &c);
    }
}

// ───────────────────────────── Les fichiers ─────────────────────────────

/// Un fichier vu dans un dossier (chemin relatif « / »).
#[derive(Clone, Debug, PartialEq)]
pub struct FichierVu {
    pub rel: String,
    pub taille: u64,
    pub modifie: u64,
}

/// Une ligne du manifeste de la copie (jamais le contenu, seulement l'empreinte).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EntreeManifeste {
    pub chemin: String,
    pub taille: u64,
    pub sha256: String,
    pub modifie: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Manifeste {
    pub fichiers: Vec<EntreeManifeste>,
}

/// `racine` + un chemin relatif « / ».
pub fn sous_chemin(racine: &Path, rel: &str) -> PathBuf {
    crate::serveurs_installation::destination(racine, rel)
}

/// `instances/Hikari/instance.cfg` (sans casse) : jamais copié.
pub fn est_instance_cfg(rel: &str) -> bool {
    rel.eq_ignore_ascii_case(INSTANCE_CFG)
}

/// `rel` est-il `chemin`, ou dedans ?
fn dans(rel: &str, chemin: &str) -> bool {
    let (r, c) = (rel.to_ascii_lowercase(), chemin.to_ascii_lowercase());
    r == c || r.starts_with(&format!("{c}/"))
}

/// Ce fichier fait-il partie de `garder` ?
pub fn dans_garder(rel: &str, garder: &[ElementGarde]) -> bool {
    garder.iter().any(|g| if g.dossier { dans(rel, &g.chemin) && !rel.eq_ignore_ascii_case(&g.chemin) } else { rel.eq_ignore_ascii_case(&g.chemin) })
}

/// Ce fichier est-il exclu de la restauration ?
pub fn exclu(rel: &str, exclure: &[String]) -> bool {
    est_instance_cfg(rel) || exclure.iter().any(|x| dans(rel, x))
}

fn date_de(m: &std::fs::Metadata) -> u64 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX)).unwrap_or(0)
}

/// Tous les fichiers d'un dossier (sauf `instance.cfg`), triés. Un lien ou une jonction — le dossier lui-même compris —
/// est REFUSÉ (jamais suivi : ce qu'il y a derrière ne serait pas copié, et l'installeur l'effacerait).
pub fn lister(racine: &Path) -> Result<Vec<FichierVu>, &'static str> {
    if crate::garde::est_un_lien(racine) {
        return Err("lien ou jonction");
    }
    let mut l = Vec::new();
    let mut a_voir = vec![String::new()];
    while let Some(rel) = a_voir.pop() {
        let d = if rel.is_empty() { racine.to_path_buf() } else { sous_chemin(racine, &rel) };
        for e in std::fs::read_dir(&d).map_err(|_| "dossier illisible")? {
            let e = e.map_err(|_| "dossier illisible")?;
            let t = e.file_type().map_err(|_| "dossier illisible")?;
            let nom = e.file_name().to_str().ok_or("nom illisible")?.to_string();
            let r = if rel.is_empty() { nom } else { format!("{rel}/{nom}") };
            if t.is_symlink() || crate::garde::est_un_lien(&e.path()) {
                return Err("lien ou jonction");
            }
            if t.is_dir() {
                a_voir.push(r);
            } else if t.is_file() {
                if est_instance_cfg(&r) {
                    continue;
                }
                let m = e.metadata().map_err(|_| "dossier illisible")?;
                l.push(FichierVu { rel: r, taille: m.len(), modifie: date_de(&m) });
            } else {
                return Err("élément inconnu");
            }
        }
    }
    l.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(l)
}

/// Compare deux fichiers octet par octet et rend l'empreinte du premier (`None` : différents ou illisibles).
pub fn comparer_et_empreinte(a: &Path, b: &Path) -> Option<String> {
    let (ma, mb) = (std::fs::metadata(a).ok()?, std::fs::metadata(b).ok()?);
    if ma.len() != mb.len() {
        return None;
    }
    let (mut fa, mut fb) = (std::fs::File::open(a).ok()?, std::fs::File::open(b).ok()?);
    let (mut ba, mut bb) = (vec![0u8; 256 * 1024], vec![0u8; 256 * 1024]);
    let mut h = Sha256::new();
    loop {
        let n = fa.read(&mut ba).ok()?;
        if n == 0 {
            return Some(h.finalize().iter().map(|o| format!("{o:02x}")).collect());
        }
        fb.read_exact(&mut bb[..n]).ok()?;
        if ba[..n] != bb[..n] {
            return None;
        }
        h.update(&ba[..n]);
    }
}

/// Le manifeste d'une copie : à côté d'elle (`abri-<n>.manifeste.json`).
pub fn fichier_manifeste(abri: &Path) -> PathBuf {
    abri.with_extension("manifeste.json")
}

/// La liste des fichiers posés par l'installeur : à côté de la copie (`abri-<n>.poses.json`).
pub fn fichier_poses(abri: &Path) -> PathBuf {
    abri.with_extension("poses.json")
}

/// La copie en train de se faire (jamais prise pour une copie finie).
fn provisoire(abri: &Path) -> PathBuf {
    abri.with_extension("en-cours")
}

fn ecrire_json<T: Serialize>(f: &Path, v: &T) -> Result<(), &'static str> {
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec(v).map_err(|_| "écriture impossible")?).map_err(|_| "écriture impossible")?;
    std::fs::rename(&tmp, f).map_err(|_| "écriture impossible")
}

pub fn lire_manifeste(abri: &Path) -> Option<Manifeste> {
    let f = fichier_manifeste(abri);
    if std::fs::metadata(&f).map(|m| !m.is_file() || m.len() > PLAFOND_MANIFESTE).unwrap_or(true) {
        return None;
    }
    std::fs::read(f).ok().and_then(|o| serde_json::from_slice(&o).ok())
}

fn lire_poses(abri: &Path) -> BTreeSet<String> {
    let f = fichier_poses(abri);
    if std::fs::metadata(&f).map(|m| !m.is_file() || m.len() > PLAFOND_MANIFESTE).unwrap_or(true) {
        return BTreeSet::new();
    }
    std::fs::read(f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

/// Retire un dossier de Frogtend (une copie, ou une copie commencée) — seulement s'il est EXACTEMENT dans le dossier
/// des installeurs de ce serveur, nommé `abri-…`, et qu'aucun lien ni jonction n'y est (jamais suivi).
fn retirer_dossier_de_frogtend(emplacement: &Path, cle: &str, d: &Path) -> Result<(), &'static str> {
    let nom = d.file_name().and_then(|n| n.to_str()).ok_or("nom illisible")?;
    let parent = d.parent().ok_or("nom illisible")?;
    if !nom.starts_with(PREFIXE_ABRI) || crate::boutiques::cle_chemin(parent) != crate::boutiques::cle_chemin(&dossier_installeurs(emplacement, cle)) {
        return Err("hors du dossier de Frogtend");
    }
    if !d.exists() {
        return Ok(());
    }
    if crate::garde::lien_entre(emplacement, d) || crate::garde::est_un_lien(d) {
        return Err("lien ou jonction");
    }
    lister(d)?;
    std::fs::remove_dir_all(d).map_err(|_| "effacement impossible")
}

/// La copie de sécurité : TOUT l'ancien dossier (sauf `instance.cfg`) copié dans un dossier provisoire, chaque fichier
/// comparé octet par octet (et son empreinte prise) ; l'ancien dossier ne doit pas changer pendant ce temps ; le
/// manifeste écrit ; puis le dossier provisoire prend son nom. `progres` : « copie » puis « verification_copie », en
/// octets. Un échec retire la copie commencée. I5 : toute copie (commencée) n'est retirée que par
/// `retirer_dossier_de_frogtend` (dans le dossier des installeurs de CE serveur, nommée `abri-…`, sans lien).
pub fn faire_abri(emplacement: &Path, cle: &str, ancien: &Path, abri: &Path, progres: &dyn Fn(&'static str, u64, u64)) -> Result<Manifeste, &'static str> {
    let fichiers = lister(ancien)?;
    let total: u64 = fichiers.iter().map(|f| f.taille).sum();
    let prov = provisoire(abri);
    if abri.exists() {
        return Err("copie déjà là");
    }
    retirer_dossier_de_frogtend(emplacement, cle, &prov)?;
    let essai = (|| -> Result<Manifeste, &'static str> {
        std::fs::create_dir_all(&prov).map_err(|_| "écriture impossible")?;
        let mut faits = 0;
        progres("copie", 0, total);
        for f in &fichiers {
            let cible = sous_chemin(&prov, &f.rel);
            if let Some(p) = cible.parent() {
                std::fs::create_dir_all(p).map_err(|_| "écriture impossible")?;
            }
            std::fs::copy(sous_chemin(ancien, &f.rel), &cible).map_err(|_| "copie impossible")?;
            faits += f.taille;
            progres("copie", faits, total);
        }
        let mut m = Manifeste::default();
        let mut faits = 0;
        progres("verification_copie", 0, total);
        for f in &fichiers {
            let source = sous_chemin(ancien, &f.rel);
            let sha = comparer_et_empreinte(&source, &sous_chemin(&prov, &f.rel)).ok_or("copie différente")?;
            // L'ancien dossier n'a pas bougé depuis le relevé (le jeu est fermé, mais on le revoit).
            let maintenant = std::fs::metadata(&source).map_err(|_| "dossier illisible")?;
            if maintenant.len() != f.taille || date_de(&maintenant) != f.modifie {
                return Err("l'ancien dossier a changé pendant la copie");
            }
            m.fichiers.push(EntreeManifeste { chemin: f.rel.clone(), taille: f.taille, sha256: sha, modifie: f.modifie });
            faits += f.taille;
            progres("verification_copie", faits, total);
        }
        ecrire_json(&fichier_manifeste(abri), &m)?;
        std::fs::rename(&prov, abri).map_err(|_| "écriture impossible")?;
        Ok(m)
    })();
    if essai.is_err() {
        let _ = retirer_dossier_de_frogtend(emplacement, cle, &prov);
        let _ = std::fs::remove_file(fichier_manifeste(abri));
    }
    essai
}

/// B1 : l'ancien dossier est-il IDENTIQUE au manifeste de la copie — le même ensemble de chemins, chacun à la même
/// taille et la même date ? (Sinon le désinstalleur, ou autre chose, y a touché.) Un dossier illisible : non.
pub fn ancien_identique(ancien: &Path, m: &Manifeste) -> bool {
    let Ok(l) = lister(ancien) else { return false };
    let a: BTreeSet<(String, u64, u64)> = l.into_iter().map(|f| (f.rel.to_ascii_lowercase(), f.taille, f.modifie)).collect();
    let b: BTreeSet<(String, u64, u64)> = m.fichiers.iter().map(|e| (e.chemin.to_ascii_lowercase(), e.taille, e.modifie)).collect();
    a == b
}

/// « Tu gardes tout » : les fichiers qui ne sont QUE dans la copie après la restauration (hors `garder`, ni exclus, ni
/// posés par l'installeur).
pub fn seulement_dans_la_copie(m: &Manifeste, garder: &[ElementGarde], exclure: &[String], poses: &BTreeSet<String>) -> u64 {
    m.fichiers.iter().filter(|e| !dans_garder(&e.chemin, garder) && !exclu(&e.chemin, exclure) && !poses.contains(&e.chemin.to_ascii_lowercase())).count() as u64
}

/// Ce que dit le dernier relevé de la copie.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fidelite {
    /// La copie est entière, et l'ancien dossier n'a pas changé (pour ce qu'il faut garder).
    Fidele,
    /// La copie est abîmée (un fichier manque, ou n'a plus sa taille ou son empreinte) : jamais de retrait.
    Abime,
    /// L'ancien dossier a changé depuis la copie (une partie jouée…) : la copie est à refaire.
    Change,
}

/// Le dernier relevé AVANT le retrait : chaque fichier de la copie à sa taille, ceux de `garder` à leur empreinte ; puis
/// les fichiers de `garder` de l'ancien dossier, à la taille et la date de la copie (aucun nouveau, aucun disparu).
pub fn fidelite(ancien: &Path, abri: &Path, m: &Manifeste, garder: &[ElementGarde]) -> Fidelite {
    for e in &m.fichiers {
        let p = sous_chemin(abri, &e.chemin);
        if std::fs::symlink_metadata(&p).map(|x| x.is_file() && x.len() == e.taille).ok() != Some(true) {
            return Fidelite::Abime;
        }
        if dans_garder(&e.chemin, garder) && crate::sauvegarde::empreinte(&p).ok().as_deref() != Some(e.sha256.as_str()) {
            return Fidelite::Abime;
        }
    }
    let Ok(maintenant) = lister(ancien) else { return Fidelite::Change };
    let vu = |rel: &str, taille: u64, modifie: u64| (rel.to_ascii_lowercase(), taille, modifie);
    let a: BTreeSet<_> = maintenant.iter().filter(|f| dans_garder(&f.rel, garder)).map(|f| vu(&f.rel, f.taille, f.modifie)).collect();
    let b: BTreeSet<_> = m.fichiers.iter().filter(|e| dans_garder(&e.chemin, garder)).map(|e| vu(&e.chemin, e.taille, e.modifie)).collect();
    if a == b {
        Fidelite::Fidele
    } else {
        Fidelite::Change
    }
}

/// Les éléments de `garder` marqués « refuser si absent » manquent-ils dans l'ancien dossier ? (Un mot, sans chemin.)
pub fn manque_obligatoire(ancien: &Path, garder: &[ElementGarde]) -> bool {
    garder.iter().filter(|g| g.refuser_si_absent).any(|g| {
        let p = sous_chemin(ancien, &g.chemin);
        if g.dossier {
            !p.is_dir()
        } else {
            !p.is_file()
        }
    })
}

/// Les paramètres de Frogtend pour le désinstalleur : la liste blanche + `/LOG="…"` (un « " » est refusé).
pub fn parametres_desinstallation(journal: &Path) -> Resultat<String> {
    let j = journal.to_string_lossy();
    if j.contains('"') || !journal.is_absolute() {
        return Err(Erreur::Refus("Ce dossier ne peut pas recevoir le journal du désinstalleur.".into()));
    }
    Ok(format!("{ARGUMENTS_DESINSTALLATION} /LOG=\"{j}\""))
}

/// Un désinstalleur d'Inno vivant, de CETTE installation : `unins*.exe` lancé depuis l'ancien dossier ou depuis le
/// dossier temporaire de Windows, ou sa copie `_iu*.tmp` dans le dossier temporaire (le premier se recopie là et rend
/// la main AVANT la fin). Un chemin illisible compte comme vivant (prudence).
pub(crate) fn desinstalleur_vivant(releve: &[ProcessusVu], ancien: &Path) -> bool {
    let temp = std::env::temp_dir();
    releve.iter().any(|p| {
        let n = p.nom.to_ascii_lowercase();
        let unins = crate::serveurs::desinstalleur_sur(&n);
        let iu = n.starts_with("_iu") && n.ends_with(".tmp");
        if !unins && !iu {
            return false;
        }
        let Some(chemin) = p.programme.as_deref() else { return true };
        let dans = |d: &Path| crate::garde::sous(chemin, d);
        if unins {
            dans(ancien) || dans(&temp)
        } else {
            dans(&temp)
        }
    })
}

/// La PREUVE de la désinstallation, par l'état (jamais le code de sortie) — la règle servie par Firehouse (4.36.0,
/// `preuve_de_fin_desinstallation`, appliquée ici sans lire son texte) : la clé `_is1` lue et ABSENTE, et l'ancien
/// dossier DISPARU (un dossier encore là = un fichier peut-être encore ouvert : un échec, jamais une réussite partielle) ;
/// en plus, aucun désinstalleur d'Inno vivant.
pub(crate) fn desinstallation_prouvee(existe: Option<bool>, ancien: &Path, releve: &[ProcessusVu]) -> bool {
    existe == Some(false) && std::fs::symlink_metadata(ancien).is_err() && !desinstalleur_vivant(releve, ancien)
}

/// La preuve, sondée jusqu'au plafond.
pub fn sonder(mut prouve: impl FnMut() -> bool, plafond: Duration, pause: Duration) -> bool {
    let debut = std::time::Instant::now();
    loop {
        if prouve() {
            return true;
        }
        if debut.elapsed() >= plafond {
            return false;
        }
        std::thread::sleep(pause);
    }
}

/// Ce que la restauration a fait.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BilanRestauration {
    pub copies: u64,
    pub deja: u64,
    pub conflits: u64,
}

/// Copie `source` sur `cible` par un fichier voisin comparé puis renommé (jamais une cible à moitié écrite) ;
/// l'empreinte de la copie doit être celle du manifeste.
fn remplacer(source: &Path, cible: &Path, sha256: &str) -> Result<(), &'static str> {
    let parent = cible.parent().ok_or("chemin refusé")?;
    std::fs::create_dir_all(parent).map_err(|_| "écriture impossible")?;
    let nom = cible.file_name().ok_or("chemin refusé")?.to_string_lossy().to_string();
    // Un nom provisoire LIBRE (jamais un fichier existant écrasé, même nommé comme le nôtre).
    let tmp = (0..100)
        .map(|i| parent.join(if i == 0 { format!("{nom}.frogtend-copie") } else { format!("{nom}.frogtend-copie-{i}") }))
        .find(|t| std::fs::symlink_metadata(t).is_err())
        .ok_or("aucun nom provisoire libre")?;
    let essai = (|| {
        std::fs::copy(source, &tmp).map_err(|_| "copie impossible")?;
        match comparer_et_empreinte(source, &tmp) {
            Some(s) if s == sha256 => {}
            _ => return Err("copie différente"),
        }
        std::fs::rename(&tmp, cible).map_err(|_| "écriture impossible")
    })();
    if essai.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    essai
}

/// La RESTAURATION : chaque fichier de `garder` (sauf `exclure` et `instance.cfg`) remis depuis la copie dans `cible`.
/// Déjà identique : rien. Présent et différent : remplacé SEULEMENT si l'installeur l'a posé (`poses`, chemins en
/// minuscules) — sinon laissé, compté en conflit. Relançable sans dommage. `progres` : « remise_affaires », en fichiers.
pub fn restaurer(abri: &Path, cible: &Path, m: &Manifeste, garder: &[ElementGarde], exclure: &[String], poses: &BTreeSet<String>, progres: &dyn Fn(&'static str, u64, u64)) -> Result<BilanRestauration, &'static str> {
    let a_remettre: Vec<&EntreeManifeste> = m.fichiers.iter().filter(|e| dans_garder(&e.chemin, garder) && !exclu(&e.chemin, exclure)).collect();
    let total = a_remettre.len() as u64;
    let mut b = BilanRestauration::default();
    progres("remise_affaires", 0, total);
    for (i, e) in a_remettre.into_iter().enumerate() {
        let (source, dest) = (sous_chemin(abri, &e.chemin), sous_chemin(cible, &e.chemin));
        if crate::garde::lien_entre(cible, &dest) {
            return Err("lien ou jonction");
        }
        match std::fs::symlink_metadata(&dest) {
            Ok(x) if x.is_file() => {
                if crate::installation::memes_contenus(&source, &dest) {
                    b.deja += 1;
                } else if poses.contains(&e.chemin.to_ascii_lowercase()) {
                    remplacer(&source, &dest, &e.sha256)?;
                    b.copies += 1;
                } else {
                    b.conflits += 1;
                }
            }
            Ok(_) => b.conflits += 1,
            Err(_) => {
                remplacer(&source, &dest, &e.sha256)?;
                b.copies += 1;
            }
        }
        progres("remise_affaires", i as u64 + 1, total);
    }
    Ok(b)
}

/// L'installation est-elle HORS des emplacements des jeux « Windows » de ce PC ?
pub fn hors_des_emplacements(install: &Path, emplacements: &crate::jeux_pc::Emplacements) -> bool {
    !emplacements.pour("Windows").iter().any(|e| {
        let e = Path::new(e);
        crate::garde::meme(install, e) || crate::garde::sous(install, e)
    })
}

/// Un long travail sur le disque, HORS du fil de l'interface (`spawn_blocking`), sa progression relayée à `progres`
/// pendant qu'il tourne. `None` : le fil s'est arrêté brutalement.
async fn en_fond<T: Send + 'static>(travail: impl FnOnce(&dyn Fn(&'static str, u64, u64)) -> T + Send + 'static, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel::<(&'static str, u64, u64)>();
    let mut h = tokio::task::spawn_blocking(move || {
        let dire = move |e: &'static str, f: u64, t: u64| {
            let _ = tx.send((e, f, t));
        };
        travail(&dire)
    });
    loop {
        while let Ok((e, f, t)) = rx.try_recv() {
            progres(e, f, t);
        }
        tokio::select! {
            r = &mut h => {
                while let Ok((e, f, t)) = rx.try_recv() {
                    progres(e, f, t);
                }
                return r.ok();
            }
            _ = tokio::time::sleep(Duration::from_millis(100)) => {}
        }
    }
}

/// La lettre du lecteur (« D: ») d'un chemin.
fn lecteur(p: &Path) -> String {
    p.to_string_lossy().chars().take(2).collect()
}

// ───────────────────────────── Le cœur (Noyau) ─────────────────────────────

/// La fenêtre « 📦 Ranger … dans Frogtend ? » : le nouveau dossier, la place, l'installeur, la durée ; ou le refus.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct PreparationRangement {
    pub nom: String,
    /// Le nouveau dossier (montré, jamais au journal) ; revient avec le « oui ».
    pub dossier: String,
    /// L'ancien dossier (jamais montré ni journalisé) ; revient avec le « oui » (l'accord vaut pour LUI).
    pub ancien: String,
    pub sha256: String,
    /// La place nécessaire sur le lecteur de l'emplacement, et ce lecteur (« D: »).
    pub besoin: u64,
    pub lecteur: String,
    pub libre: Option<u64>,
    /// Ce qui reste à télécharger de l'installeur.
    pub installeur: u64,
    /// Interface 4 : la durée estimée, en minutes (copie et vérification à un débit disque prudent, téléchargement à
    /// un débit prudent, retrait et installation).
    pub minutes: u64,
    pub refus: Option<String>,
}

/// Le « oui » de la personne : l'ancien dossier, le nouveau, l'installeur.
#[derive(Clone, Debug, PartialEq, Default, Deserialize)]
pub struct AccordRangement {
    pub ancien: String,
    pub dossier: String,
    pub sha256: String,
}

/// Ce qu'un geste de rangement a donné. `issue` : `range`, `interrompu` (« ▶ Finir » / « ↩ Remettre »),
/// `accord_a_redemander`, `nouvel_installeur`, `remis` (revenu à sa place), `remis_rate` (la copie reste : `abri`),
/// `simule`. `raison` : pourquoi c'est interrompu (dit à la personne, sans chemin).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct BilanRangement {
    pub issue: &'static str,
    pub abri: Option<String>,
    pub raison: Option<String>,
}

impl BilanRangement {
    fn issue(issue: &'static str) -> Self {
        BilanRangement { issue, abri: None, raison: None }
    }
}

/// Ce que la carte sait d'un rangement noté : `etat` = `en_cours` (ce Frogtend y travaille), `interrompu`, `fini`.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct VueRangement {
    pub etat: &'static str,
    /// Le retrait de l'ancien dossier a été lancé (plus de « Fermer quand même » ; avant : « ▶ Jouer » reste ouvert).
    pub apres_retrait: bool,
    pub abri_octets: u64,
    /// Une partie a réussi depuis : « 🗑 Effacer la copie de sécurité » est proposé.
    pub abri_effacable: bool,
    /// Le jeu a changé de dossier (pas un retour arrière) : la première partie demandera d'autoriser Java.
    pub deplace: bool,
    /// Les fichiers qui ne sont QUE dans la copie (une autre instance de Prism…) : dit avant d'effacer.
    pub hors_garde: u64,
}

/// La vue d'une note pour la carte (`occupe` : ce Frogtend tient la garde de l'installation de ce serveur).
pub fn vue(n: &NoteRangement, occupe: bool) -> VueRangement {
    let etat = if n.etape == Etape::Fini {
        "fini"
    } else if occupe {
        "en_cours"
    } else {
        "interrompu"
    };
    VueRangement {
        etat,
        apres_retrait: apres_retrait(n),
        abri_octets: n.abri_octets,
        abri_effacable: n.etape == Etape::Fini && n.partie_reussie,
        deplace: !n.retour,
        hors_garde: n.hors_garde,
    }
}

/// Un échec en mots (journal) et en phrase (personne).
fn refus(mot: &'static str, m: impl Into<String>) -> (&'static str, String) {
    (mot, m.into())
}

/// Débits PRUDENTS pour l'estimation de la durée (interface 4) : disque (copie, puis vérification qui relit les deux
/// côtés), réseau ; et le temps fixe du retrait et de l'installation.
const DEBIT_DISQUE: u64 = 40 * 1024 * 1024;
const DEBIT_RESEAU: u64 = 1024 * 1024;
const FIXE_S: u64 = 4 * 60;

/// La durée estimée d'un rangement, en minutes (arrondie au-dessus, au moins 1).
pub fn duree_estimee(octets_copie: u64, installeur_restant: u64) -> u64 {
    let s = octets_copie.saturating_mul(3) / DEBIT_DISQUE + installeur_restant / DEBIT_RESEAU + FIXE_S;
    s.div_ceil(60).max(1)
}

/// La place sur le disque d'un chemin (sa racine si le dossier n'existe pas), ou `None`.
fn place_du_lecteur(p: &Path) -> Option<u64> {
    let racine = PathBuf::from(p.to_string_lossy().chars().take(3).collect::<String>());
    crate::jeux_pc::place_libre(p).or_else(|| crate::jeux_pc::place_libre(&racine))
}

/// La place manque (ou est inconnue : refus prudent) — le message, sinon `None`.
fn manque_de_place(sur: &Path, besoin: u64) -> Option<String> {
    let l = lecteur(sur);
    match place_du_lecteur(sur) {
        None => Some(format!("Frogtend ne peut pas lire la place libre sur {l} : rien ne bouge. Vérifie que le disque est branché, puis réessaie.")),
        Some(libre) if libre < besoin => Some(format!(
            "Pas assez de place sur {l} : il faut {} libres, il en reste {}. Libère de la place, ou règle un autre emplacement des jeux.",
            crate::erreurs::taille_lisible(besoin),
            crate::erreurs::taille_lisible(libre)
        )),
        _ => None,
    }
}

/// Le plan d'un rangement, mesuré sur le VRAI contenu (sans rien écrire).
#[derive(Clone, Debug)]
struct PlanRangement {
    plan: Plan,
    besoin: u64,
    octets: u64,
    a_remettre: u64,
}

fn planifier_rangement(cle: &str, p: &ProgrammeServeur, r: &RecetteRangement, ancien: &Path, emplacements: &crate::jeux_pc::Emplacements, nom: &str) -> Result<PlanRangement, (&'static str, String)> {
    let Plan { racine, dest, installeurs, exe, deja, libre } = crate::serveurs_installation::planifier_sans_dossier(cle, p, emplacements)?;
    if crate::demenagement::imbriques(ancien, &dest) || crate::demenagement::imbriques(ancien, &installeurs) || crate::demenagement::imbriques(ancien, &racine) {
        return Err(refus("dossiers imbriqués", format!("{nom} est déjà dans le dossier des jeux, ou le contient : Frogtend ne le range pas.")));
    }
    crate::serveurs_installation::controler_dossier(&racine, &dest, &installeurs).map_err(|(mot, m)| refus(mot, m))?;
    let fichiers = lister(ancien).map_err(|mot| refus(mot, format!("Le dossier de {nom} contient un raccourci de dossier (lien ou jonction), ou ne se lit pas : Frogtend ne le range pas. Tu peux jouer comme avant.")))?;
    if manque_obligatoire(ancien, &r.garder) {
        return Err(refus("élément obligatoire absent", format!("Il manque une partie de {nom} : Frogtend ne le range pas. Tu peux jouer comme avant.")));
    }
    let octets: u64 = fichiers.iter().map(|f| f.taille).sum();
    let a_remettre: u64 = fichiers.iter().filter(|f| dans_garder(&f.rel, &r.garder) && !exclu(&f.rel, &r.exclure)).map(|f| f.taille).sum();
    let besoin = octets
        .saturating_add(p.taille.saturating_sub(deja))
        .saturating_add(p.taille_installee.unwrap_or(0))
        .saturating_add(a_remettre)
        .saturating_add(crate::jeux_pc::MARGE_LIBRE);
    // La place inconnue : un refus prudent (jamais une copie de plusieurs Go à l'aveugle).
    if let Some(m) = manque_de_place(&racine, besoin) {
        return Err(refus(if libre.is_none() { "place inconnue" } else { "pas assez de place" }, m));
    }
    Ok(PlanRangement { plan: Plan { racine, dest, installeurs, exe, deja, libre }, besoin, octets, a_remettre })
}

impl Noyau {
    /// Le serveur, son programme et sa recette de rangement (sinon : « Frogtend ne sait pas ranger ») — pour PRÉPARER et
    /// COMMENCER un rangement seulement (I3 : la suite ne dépend plus de la recette).
    async fn programme_rangement(&self, profil: &str, cle: &str) -> Resultat<(String, ProgrammeServeur, RecetteRangement)> {
        let (srv, p) = self.programme_du_serveur(profil, cle).await?;
        let r = p.rangement.clone().ok_or_else(|| Erreur::Refus(PAS_PRIS.into()))?;
        if p.appid_existant.as_deref().is_none_or(|a| !crate::serveurs::appid_guid_sur(a)) || !crate::serveurs::desinstalleur_sur(&p.desinstalleur) || p.sha256.is_empty() {
            return Err(Erreur::Refus(PAS_PRIS.into()));
        }
        Ok((nom_hikari(&srv.jeu_nom), p, r))
    }

    /// I3 : pour « Finir », « Remettre », « Effacer » — la session de CE profil, le nom (la liste en mémoire, sinon le nom
    /// d'office) et le programme du moment s'il est connu (seulement pour dire un installeur différent).
    async fn contexte_note(&self, profil: &str, cle: &str) -> Resultat<(std::sync::Arc<crate::noyau::Session>, String, Option<ProgrammeServeur>)> {
        if !crate::serveurs::cle_sure(cle) {
            return Err(Erreur::Refus("Ce serveur n'est pas reconnu.".into()));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(crate::serveurs::session_perimee());
        }
        let srv = self.liste_vue(&s.dossier).into_iter().find(|x| x.cle == cle);
        let nom = nom_hikari(srv.as_ref().map(|x| x.jeu_nom.as_str()).unwrap_or(""));
        Ok((s, nom, srv.and_then(|x| x.programme)))
    }

    /// SV7 : ce que la carte doit savoir — l'installation est-elle hors de Frogtend (et rangeable), et un rangement
    /// est-il noté ? `ouvert` : l'interrupteur. Une note se montre TOUJOURS (même interrupteur fermé : « ▶ Finir » et
    /// « ↩ Remettre » restent une sortie) ; « hors de Frogtend », seulement interrupteur ouvert.
    pub(crate) fn rangement_pour_la_carte(&self, cle: &str, p: &ProgrammeServeur, etat: &EtatHikari, emplacements: &crate::jeux_pc::Emplacements, ouvert: bool) -> (bool, Option<VueRangement>) {
        if let Some(n) = note(&self.dossier, cle) {
            let occupe = crate::partie::InstallationEnCours::occupee(&self.dossier, crate::serveurs::id_partie_serveur(cle));
            return (false, Some(vue(&n, occupe)));
        }
        if !ouvert {
            return (false, None);
        }
        let hors = match etat {
            EtatHikari::Pret(d) | EtatHikari::DejaOuvert(d) | EtatHikari::PrismSeul(d) => p.rangement.is_some() && hors_des_emplacements(d, emplacements),
            _ => false,
        };
        (hors, None)
    }

    /// SV7 : la fenêtre « 📦 Ranger … dans Frogtend ? » — lecture seule (rien n'est téléchargé ni copié).
    pub(crate) async fn serveur_preparer_rangement<P: PcInno + Clone>(&self, profil: &str, cle: &str, emplacements: &crate::jeux_pc::Emplacements, pc: &P, ouvert: bool) -> Resultat<PreparationRangement> {
        if !ouvert {
            return Err(Erreur::Refus(PAS_DISPONIBLE.into()));
        }
        let (nom, p, r) = self.programme_rangement(profil, cle).await?;
        let mut prep = PreparationRangement { nom: nom.clone(), sha256: p.sha256.clone(), ..Default::default() };
        if note(&self.dossier, cle).is_some() {
            prep.refus = Some(message_deja(&nom));
            return Ok(prep);
        }
        let ancien = match self.etat_par_le_pc(cle, &p, pc, true).await? {
            EtatHikari::Pret(d) => d,
            EtatHikari::DejaOuvert(_) | EtatHikari::PrismSeul(_) => {
                prep.refus = Some(message_ouvert(&nom));
                return Ok(prep);
            }
            _ => {
                prep.refus = Some(PAS_PRIS.into());
                return Ok(prep);
            }
        };
        let (c, p2, r2, a, e, n2) = (cle.to_string(), p.clone(), r.clone(), ancien.clone(), emplacements.clone(), nom.clone());
        match tokio::task::spawn_blocking(move || planifier_rangement(&c, &p2, &r2, &a, &e, &n2)).await.map_err(|_| Erreur::Disque("La mesure du dossier s’est arrêtée brutalement.".into()))? {
            Ok(pl) => {
                prep.dossier = pl.plan.dest.display().to_string();
                prep.ancien = ancien.display().to_string();
                prep.besoin = pl.besoin;
                prep.lecteur = lecteur(&pl.plan.racine);
                prep.libre = pl.plan.libre;
                prep.installeur = p.taille.saturating_sub(pl.plan.deja);
                prep.minutes = duree_estimee(pl.octets, prep.installeur);
            }
            Err((mot, m)) => {
                self.journaliser(&format!("serveurs : rangement {cle} → pas proposé ({mot})"));
                prep.refus = Some(m);
            }
        }
        Ok(prep)
    }

    /// SV7 : RANGE Minecraft Hikari (après le « oui » de la personne à `accord`). `progres(étape, faits, total)` :
    /// « telechargement », « copie », « verification_copie », « retrait_ancien », « installation », « remise_affaires »,
    /// « verification_finale ». Une seule installation à la fois (`InstallationEnCours`, tenue tout du long) ; aucune
    /// session Firehouse pendant ce temps.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn serveur_ranger_minecraft<P: PcInno + Clone>(
        &self,
        profil: &str,
        cle: &str,
        accord: &AccordRangement,
        emplacements: &crate::jeux_pc::Emplacements,
        pc: P,
        partie_menu: bool,
        ouvert: bool,
        progres: &(dyn Fn(&'static str, u64, u64) + Sync),
    ) -> Resultat<BilanRangement> {
        if !ouvert {
            return Err(Erreur::Refus(PAS_DISPONIBLE.into()));
        }
        let (nom, p, r) = self.programme_rangement(profil, cle).await?;
        let _seule = crate::partie::InstallationEnCours::prendre(&self.dossier, crate::serveurs::id_partie_serveur(cle)).map_err(|_| Erreur::Refus(format!("⏳ {nom} est en train d’être rangé : attends la fin.")))?;
        if partie_menu || crate::serveurs_minecraft::partie_en_cours(&self.dossier).is_some() {
            return Err(Erreur::Refus(format!("Une partie est en cours : range {nom} quand elle sera finie.")));
        }
        if note(&self.dossier, cle).is_some() {
            return Err(Erreur::Refus(message_deja(&nom)));
        }
        let ancien = match self.etat_par_le_pc(cle, &p, &pc, false).await? {
            EtatHikari::Pret(d) => d,
            EtatHikari::DejaOuvert(_) | EtatHikari::PrismSeul(_) => return Err(Erreur::Refus(message_ouvert(&nom))),
            e => {
                self.journaliser(&format!("serveurs : rangement {cle} → refusé (état {})", e.mot()));
                return Err(Erreur::Refus(PAS_PRIS.into()));
            }
        };
        let (c, p2, r2, a, e, n2) = (cle.to_string(), p.clone(), r.clone(), ancien.clone(), emplacements.clone(), nom.clone());
        let pl = tokio::task::spawn_blocking(move || planifier_rangement(&c, &p2, &r2, &a, &e, &n2))
            .await
            .map_err(|_| Erreur::Disque("La mesure du dossier s’est arrêtée brutalement.".into()))?
            .map_err(|(mot, m)| {
                self.journaliser(&format!("serveurs : rangement {cle} → refusé ({mot})"));
                Erreur::Refus(m)
            })?;
        // L'accord vaut pour CET ancien dossier, CE nouveau dossier et CET installeur.
        if let Some(issue) = crate::serveurs_installation::issue_accord(&pl.plan.dest, &p.sha256, &accord.dossier, &accord.sha256) {
            self.journaliser(&format!("serveurs : rangement {cle} → accord à redemander ({issue})"));
            return Ok(BilanRangement::issue(issue));
        }
        if crate::boutiques::cle_chemin(&ancien) != crate::boutiques::cle_chemin(Path::new(accord.ancien.trim())) {
            self.journaliser(&format!("serveurs : rangement {cle} → accord à redemander (autre ancien dossier)"));
            return Ok(BilanRangement::issue("accord_a_redemander"));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(crate::serveurs::session_perimee());
        }
        if s.source.est_simulee() {
            return Ok(self.simuler_rangement(cle, pl.octets, progres).await);
        }
        let abri = dossier_installeurs(&pl.plan.racine, cle).join(format!("{PREFIXE_ABRI}{}", crate::serveurs_installation::secondes()));
        let n = NoteRangement {
            cle: cle.to_string(),
            etape: Etape::Accord,
            ancien: ancien.display().to_string(),
            nouveau: pl.plan.dest.display().to_string(),
            emplacement: pl.plan.racine.display().to_string(),
            sha256: p.sha256.clone(),
            abri: abri.display().to_string(),
            abri_octets: 0,
            abri_fichiers: 0,
            garder: r.garder.clone(),
            exclure: r.exclure.clone(),
            retour: false,
            conflits: 0,
            partie_reussie: false,
            date: crate::noyau::maintenant(),
            retrait_lance: false,
            relatif: p.dossier.clone(),
            appid: p.appid_existant.clone().unwrap_or_default(),
            programme: p.programme.clone(),
            desinstalleur: p.desinstalleur.clone(),
            version: p.version_installeur.clone(),
            taille: p.taille,
            taille_installee: p.taille_installee.unwrap_or(0),
            a_remettre: pl.a_remettre,
            hors_garde: 0,
        };
        if !note_valide(&n) {
            self.journaliser(&format!("serveurs : rangement {cle} → refusé (note de forme douteuse)"));
            return Err(Erreur::Refus(PAS_PRIS.into()));
        }
        noter(&self.dossier, &n)?;
        self.journaliser(&format!("serveurs : rangement {cle} → accord noté ({} octets à copier, {} octets nécessaires)", pl.octets, pl.besoin));
        self.mener_rangement(&s, &nom, Some(&p), n, &pc, progres).await
    }

    /// SV7 : « ▶ Finir le rangement » — reprend à l'étape notée. Une note existe : possible même interrupteur fermé, et
    /// sans la recette du moment (I3). B3 : un retour arrière demandé alors que le jeu est déjà réinstallé dans le NOUVEAU
    /// dossier repasse en rangement (« Finir » remet les affaires là).
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn serveur_finir_rangement<P: PcInno + Clone>(&self, profil: &str, cle: &str, pc: P, partie_menu: bool, ouvert: bool, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<BilanRangement> {
        let Some(mut n) = note(&self.dossier, cle) else {
            return Err(Erreur::Refus(if ouvert { "Aucun rangement n’est commencé.".into() } else { PAS_DISPONIBLE.into() }));
        };
        let (s, nom, actuel) = self.contexte_note(profil, cle).await?;
        let _seule = crate::partie::InstallationEnCours::prendre(&self.dossier, crate::serveurs::id_partie_serveur(cle)).map_err(|_| Erreur::Refus(format!("⏳ {nom} est en train d’être rangé : attends la fin.")))?;
        // I-a : interrupteur fermé, une note d'AVANT le retrait (même revenue à `Abri` après un retrait lancé) ne relance
        // jamais rien — pas de désinstalleur ; « ↩ Remettre comme avant » reste la sortie.
        if !ouvert && n.etape < Etape::Desinstallation {
            return Err(Erreur::Refus(PAS_DISPONIBLE.into()));
        }
        if partie_menu || crate::serveurs_minecraft::partie_en_cours(&self.dossier).is_some() {
            return Err(Erreur::Refus(format!("Une partie est en cours : range {nom} quand elle sera finie.")));
        }
        if n.retour && self.prouvee_a(&n, &PathBuf::from(&n.nouveau), &pc).await {
            n.retour = false;
            noter(&self.dossier, &n)?;
        }
        self.journaliser(&format!("serveurs : rangement {cle} → reprise à l'étape {}{}", n.etape.mot(), if n.retour { " (retour arrière)" } else { "" }));
        self.mener_rangement(&s, &nom, actuel.as_ref(), n, &pc, progres).await
    }

    /// SV7 : « ↩ Remettre comme avant » (le « oui » de la personne). Avant le retrait : le rangement est abandonné (la
    /// copie de Frogtend retirée, l'original revu intact). Le retrait lancé mais rien retiré (ancien dossier IDENTIQUE
    /// au manifeste, aucun désinstalleur vivant) : la copie est GARDÉE (note finie, effaçable après une partie). Après :
    /// retour arrière dans l'ANCIEN dossier (vide ou absent), puis restauration ; sinon `remis_rate`. B3 : jamais quand
    /// le jeu est déjà réinstallé dans le nouveau dossier.
    pub(crate) async fn serveur_remettre_rangement<P: PcInno + Clone>(&self, profil: &str, cle: &str, pc: P, partie_menu: bool, ouvert: bool, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<BilanRangement> {
        let Some(mut n) = note(&self.dossier, cle) else {
            return Err(Erreur::Refus(if ouvert { "Aucun rangement n’est commencé.".into() } else { PAS_DISPONIBLE.into() }));
        };
        let (s, nom, actuel) = self.contexte_note(profil, cle).await?;
        let _seule = crate::partie::InstallationEnCours::prendre(&self.dossier, crate::serveurs::id_partie_serveur(cle)).map_err(|_| Erreur::Refus(format!("⏳ {nom} est en train d’être rangé : attends la fin.")))?;
        if partie_menu || crate::serveurs_minecraft::partie_en_cours(&self.dossier).is_some() {
            return Err(Erreur::Refus("Une partie est en cours : attends qu’elle soit finie.".into()));
        }
        if n.etape == Etape::Fini {
            return Err(Erreur::Refus(format!("{nom} est déjà rangé.")));
        }
        if !n.retour && n.etape <= Etape::Desinstallation {
            if !n.retrait_lance && self.ancien_intact(&n, &pc).await {
                self.abandonner(&n, "remettre comme avant, avant le retrait");
                return Ok(BilanRangement::issue("remis"));
            }
            if n.retrait_lance && self.rien_n_a_bouge(&n, &pc).await {
                // Rien n'a été retiré, mais le désinstalleur a été lancé : la copie n'est plus jamais effacée seule.
                n.etape = Etape::Fini;
                n.retour = true;
                noter(&self.dossier, &n)?;
                self.journaliser(&format!("serveurs : rangement {cle} → remis comme avant (rien retiré) ; copie de sécurité gardée"));
                return Ok(BilanRangement::issue("remis"));
            }
            if !n.retrait_lance {
                self.journaliser(&format!("serveurs : rangement {cle} → l'ancienne installation ne se retrouve pas : la copie reste"));
                return Ok(BilanRangement { issue: "remis_rate", abri: Some(n.abri.clone()), raison: None });
            }
        }
        // B3 : le jeu est déjà réinstallé dans le NOUVEAU dossier (ou son installeur noté « en cours ») : pas de retour.
        if !n.retour && n.etape > Etape::Desinstalle && (self.prouvee_a(&n, &PathBuf::from(&n.nouveau), &pc).await || crate::serveurs_installation::en_cours(&self.dossier).contains_key(cle)) {
            return Err(Erreur::Refus(MESSAGE_DEJA_REINSTALLE.into()));
        }
        if !n.retour {
            n.retour = true;
            noter(&self.dossier, &n)?;
        }
        self.journaliser(&format!("serveurs : rangement {cle} → retour arrière demandé (étape {})", n.etape.mot()));
        let b = self.mener_rangement(&s, &nom, actuel.as_ref(), n.clone(), &pc, progres).await?;
        Ok(match b.issue {
            "range" => BilanRangement::issue("remis"),
            "interrompu" => BilanRangement { issue: "remis_rate", abri: Some(n.abri.clone()), raison: b.raison },
            _ => b,
        })
    }

    /// SV7 : « 🗑 Effacer la copie de sécurité » — seulement un rangement FINI, après une partie réussie, sur un « oui »
    /// (donné dans l'interface). Une note existe : possible même interrupteur fermé, sans la recette. Rend la taille.
    pub(crate) async fn serveur_effacer_abri(&self, profil: &str, cle: &str, ouvert: bool) -> Resultat<u64> {
        let Some(n) = note(&self.dossier, cle) else {
            return Err(Erreur::Refus(if ouvert { "Il n’y a pas de copie de sécurité à effacer.".into() } else { PAS_DISPONIBLE.into() }));
        };
        let (_, nom, _) = self.contexte_note(profil, cle).await?;
        if n.etape != Etape::Fini || !n.partie_reussie {
            return Err(Erreur::Refus(format!("La copie de sécurité est gardée jusqu’à ta prochaine partie de {nom}.")));
        }
        let (emp, c, a) = (PathBuf::from(&n.emplacement), cle.to_string(), PathBuf::from(&n.abri));
        let r = tokio::task::spawn_blocking(move || {
            retirer_dossier_de_frogtend(&emp, &c, &a)?;
            let _ = std::fs::remove_file(fichier_manifeste(&a));
            let _ = std::fs::remove_file(fichier_poses(&a));
            Ok::<(), &'static str>(())
        })
        .await
        .map_err(|_| Erreur::Disque("L’effacement s’est arrêté brutalement.".into()))?;
        match r {
            Ok(()) => {
                oublier(&self.dossier, cle);
                self.journaliser(&format!("serveurs : rangement {cle} → copie de sécurité effacée ({} octets), sur le oui de la personne", n.abri_octets));
                Ok(n.abri_octets)
            }
            Err(mot) => {
                self.journaliser(&format!("serveurs : rangement {cle} → copie de sécurité NON effacée ({mot})"));
                Err(Erreur::Refus("La copie de sécurité n’a pas pu être effacée : elle reste où elle est.".into()))
            }
        }
    }

    /// SV7 : le dossier de la copie de sécurité notée (pour « 📂 Ouvrir le dossier de la copie »), s'il existe. La note
    /// relue est déjà de la forme de Frogtend (`note_valide`) : jamais un autre dossier.
    pub(crate) fn dossier_abri(&self, cle: &str) -> Option<PathBuf> {
        note(&self.dossier, cle).map(|n| PathBuf::from(n.abri)).filter(|a| a.is_dir())
    }

    /// AVANT le retrait : l'ancienne installation est-elle encore là (clé, programme, instance), au même dossier ?
    async fn ancien_intact<P: PcInno + Clone>(&self, n: &NoteRangement, pc: &P) -> bool {
        let (p2, pc2, ancien) = (n.programme(), pc.clone(), PathBuf::from(&n.ancien));
        tokio::task::spawn_blocking(move || {
            let lire = |c: &str, v: &str| pc2.lire_hkcu(c, v);
            let releve = Vec::new;
            matches!(detecter(&p2, &lire, &releve), EtatHikari::Pret(d) if crate::boutiques::cle_chemin(&d) == crate::boutiques::cle_chemin(&ancien))
        })
        .await
        .unwrap_or(false)
    }

    /// B1 : rien n'a bougé malgré un retrait lancé — AUCUN désinstalleur vivant ET l'ancien dossier IDENTIQUE au
    /// manifeste de la copie. Le seul cas où l'on peut revenir à `Abri`.
    async fn rien_n_a_bouge<P: PcInno + Clone>(&self, n: &NoteRangement, pc: &P) -> bool {
        let (pc2, ancien, abri) = (pc.clone(), PathBuf::from(&n.ancien), PathBuf::from(&n.abri));
        tokio::task::spawn_blocking(move || !desinstalleur_vivant(&pc2.releve(), &ancien) && lire_manifeste(&abri).is_some_and(|m| ancien_identique(&ancien, &m)))
            .await
            .unwrap_or(false)
    }

    /// Avant le retrait (et jamais après `retrait_lance`) : le rangement est abandonné — la copie commencée par
    /// Frogtend retirée (l'original est intact), la note oubliée.
    fn abandonner(&self, n: &NoteRangement, pourquoi: &str) {
        if n.retrait_lance {
            self.journaliser(&format!("serveurs : rangement {} → jamais abandonné après le lancement du retrait ({pourquoi}) ; copie gardée", n.cle));
            return;
        }
        let (emp, a) = (PathBuf::from(&n.emplacement), PathBuf::from(&n.abri));
        let mut ok = retirer_dossier_de_frogtend(&emp, &n.cle, &a).is_ok();
        ok &= retirer_dossier_de_frogtend(&emp, &n.cle, &provisoire(&a)).is_ok();
        let _ = std::fs::remove_file(fichier_manifeste(&a));
        let _ = std::fs::remove_file(fichier_poses(&a));
        oublier(&self.dossier, &n.cle);
        self.journaliser(&format!("serveurs : rangement {} → abandonné avant le retrait ({pourquoi}) ; copie de Frogtend {}", n.cle, if ok { "retirée" } else { "gardée" }));
    }

    /// Un refus AVANT le retrait : abandon si l'original est revu intact (jamais après `retrait_lance` : la copie et la
    /// note restent), puis le refus.
    async fn refus_avant_retrait<P: PcInno + Clone>(&self, n: &NoteRangement, pc: &P, mot: &str, m: String) -> Resultat<BilanRangement> {
        self.lacher_avant_retrait(n, pc, mot).await;
        Err(Erreur::Refus(m))
    }

    /// `refus_avant_retrait`, sans erreur (une issue à dire, comme `nouvel_installeur`).
    async fn lacher_avant_retrait<P: PcInno + Clone>(&self, n: &NoteRangement, pc: &P, mot: &str) {
        if n.retrait_lance {
            self.journaliser(&format!("serveurs : rangement {} → arrêté ({mot}) ; retrait déjà lancé une fois : copie et note gardées", n.cle));
        } else if self.ancien_intact(n, pc).await {
            self.abandonner(n, mot);
        } else {
            self.journaliser(&format!("serveurs : rangement {} → arrêté ({mot}) ; l'ancienne installation ne se retrouve pas : rien d'effacé", n.cle));
        }
    }

    /// Un arrêt APRÈS le retrait : la note reste (« ▶ Finir » / « ↩ Remettre »), rien n'est effacé.
    fn interrompre(&self, n: &NoteRangement, mot: &str, raison: String) -> Resultat<BilanRangement> {
        self.journaliser(&format!("serveurs : rangement {} → interrompu à l'étape {} ({mot}) ; copie de sécurité gardée", n.cle, n.etape.mot()));
        Ok(BilanRangement { issue: "interrompu", abri: None, raison: Some(raison) })
    }

    /// L'installeur ACCEPTÉ est-il là, à sa taille exacte et à l'empreinte notée ? (Lu dans un fil à part.)
    async fn installeur_accepte_la(&self, exe: &Path, n: &NoteRangement) -> bool {
        let (e, taille, sha) = (exe.to_path_buf(), n.taille, n.sha256.clone());
        tokio::task::spawn_blocking(move || crate::serveurs_installation::a_la_taille(&e, taille) && crate::sauvegarde::empreinte(&e).is_ok_and(|s| s.eq_ignore_ascii_case(&sha)))
            .await
            .unwrap_or(false)
    }

    /// L'AUTOMATE : mène le rangement noté `n` depuis son étape jusqu'au bout (ou jusqu'à un arrêt). `actuel` : le
    /// programme de la recette du moment, s'il est connu (seulement pour refuser un installeur différent AVANT le
    /// retrait) ; tout le reste vient de la note.
    async fn mener_rangement<P: PcInno + Clone>(&self, s: &crate::noyau::Session, nom: &str, actuel: Option<&ProgrammeServeur>, mut n: NoteRangement, pc: &P, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> Resultat<BilanRangement> {
        let cle = n.cle.clone();
        let p = n.programme();
        let donnees = self.dossier.clone();
        let emplacement = PathBuf::from(&n.emplacement);
        let installeurs = dossier_installeurs(&emplacement, &cle);
        let abri = PathBuf::from(&n.abri);
        let ancien = PathBuf::from(&n.ancien);
        let exe = installeurs.join(nom_installeur(&n.sha256));
        let plan_vers = |dest: PathBuf| Plan { racine: emplacement.clone(), dest, installeurs: installeurs.clone(), exe: exe.clone(), deja: 0, libre: None };
        // B1 : une reprise à l'étape du retrait ne revient à `Abri` QUE si rien n'a bougé (aucun désinstalleur vivant,
        // ancien dossier identique au manifeste).
        if n.etape == Etape::Desinstallation && !n.retour && self.rien_n_a_bouge(&n, pc).await {
            n.etape = Etape::Abri;
            noter(&donnees, &n)?;
        }
        // B3 : un retour arrière au-delà de `Desinstalle` sans installation nulle part : on repart de `Desinstalle`.
        if n.retour && n.etape > Etape::Desinstalle && !self.prouvee_a(&n, &ancien, pc).await && !self.prouvee_a(&n, &PathBuf::from(&n.nouveau), pc).await && !crate::serveurs_installation::en_cours(&donnees).contains_key(&cle) {
            n.etape = Etape::Desinstalle;
            noter(&donnees, &n)?;
        }
        // 1. L'installeur, reçu et vérifié AVANT tout geste qui détruit.
        if n.etape == Etape::Accord {
            match self.recevoir_installeur(s, &cle, &p, &plan_vers(PathBuf::from(&n.nouveau)), progres).await {
                Ok(None) => {}
                Ok(Some(issue)) => {
                    self.lacher_avant_retrait(&n, pc, "autre installeur servi").await;
                    return Ok(BilanRangement::issue(issue));
                }
                Err(e) => {
                    self.lacher_avant_retrait(&n, pc, "installeur non reçu").await;
                    return Err(e);
                }
            }
            n.etape = Etape::Installeur;
            noter(&donnees, &n)?;
        }
        // 2. La copie de sécurité, puis 3. le dernier relevé.
        if n.etape <= Etape::Abri {
            let mut refaite = false;
            loop {
                let manifeste_la = lire_manifeste(&abri).is_some() && abri.is_dir();
                let mut acceptee_apres_coupure = false;
                if n.etape == Etape::Installeur || !manifeste_la {
                    if manifeste_la {
                        // Coupure entre le renommage de la copie et sa note : la copie est acceptée, puis vérifiée.
                        acceptee_apres_coupure = true;
                    } else if n.retrait_lance {
                        // B1 : jamais une copie refaite après le lancement du retrait.
                        return self.interrompre(&n, "copie introuvable après le retrait lancé", format!("La copie de sécurité de {nom} ne se retrouve pas : Frogtend ne touche plus à rien."));
                    } else {
                        if abri.is_dir() {
                            let _ = retirer_dossier_de_frogtend(&emplacement, &cle, &abri);
                        }
                        let (e, c, a, b) = (emplacement.clone(), cle.clone(), ancien.clone(), abri.clone());
                        let fait = en_fond(move |dire| faire_abri(&e, &c, &a, &b, dire), progres).await.unwrap_or(Err("copie arrêtée brutalement"));
                        if let Err(mot) = fait {
                            return self.refus_avant_retrait(&n, pc, mot, format!("La copie de sécurité de {nom} n’a pas pu se faire : rien n’a bougé, tu peux jouer comme avant.")).await;
                        }
                    }
                    let m = lire_manifeste(&abri).unwrap_or_default();
                    n.abri_octets = m.fichiers.iter().map(|e| e.taille).sum();
                    n.abri_fichiers = m.fichiers.len() as u64;
                    n.etape = Etape::Abri;
                    noter(&donnees, &n)?;
                    self.journaliser(&format!("serveurs : rangement {cle} → copie de sécurité faite et vérifiée ({} fichiers, {} octets)", n.abri_fichiers, n.abri_octets));
                }
                // 3. La copie toujours fidèle (I1 : D'ABORD la fidélité, le relevé « jeu fermé » juste avant le retrait).
                let (a, b, g) = (ancien.clone(), abri.clone(), n.garder.clone());
                let f = tokio::task::spawn_blocking(move || match lire_manifeste(&b) {
                    Some(m) => fidelite(&a, &b, &m, &g),
                    None => Fidelite::Abime,
                })
                .await
                .unwrap_or(Fidelite::Abime);
                let refaire = match f {
                    Fidelite::Fidele => false,
                    _ if n.retrait_lance => {
                        // B1 : après le lancement du retrait, la copie n'est JAMAIS refaite ni effacée.
                        return self.interrompre(&n, "copie à revoir après le retrait lancé", format!("La copie de sécurité de {nom} ne correspond plus à l’ancien dossier : Frogtend ne touche plus à rien. Tes affaires sont dans la copie."));
                    }
                    Fidelite::Abime if !acceptee_apres_coupure => {
                        return self.refus_avant_retrait(&n, pc, "copie abîmée", format!("La copie de sécurité de {nom} est abîmée : rien n’a bougé, tu peux jouer comme avant.")).await;
                    }
                    _ if refaite => {
                        return self.refus_avant_retrait(&n, pc, "ancien dossier qui change", format!("{nom} change pendant la copie : ferme-le, puis recommence. Rien n’a bougé.")).await;
                    }
                    _ => true,
                };
                if !refaire {
                    break;
                }
                refaite = true;
                self.journaliser(&format!("serveurs : rangement {cle} → copie à refaire (ancien dossier changé, ou copie retrouvée abîmée)"));
                let _ = retirer_dossier_de_frogtend(&emplacement, &cle, &abri);
                let _ = std::fs::remove_file(fichier_manifeste(&abri));
                n.etape = Etape::Installeur;
                noter(&donnees, &n)?;
            }
            if !n.retour {
                // B2 : l'installeur de la recette du moment doit être celui qui a été accepté…
                if actuel.is_some_and(|a| !a.sha256.eq_ignore_ascii_case(&n.sha256)) {
                    self.journaliser(&format!("serveurs : rangement {cle} → un autre installeur est servi : rien retiré, accord à redemander"));
                    self.lacher_avant_retrait(&n, pc, "autre installeur servi").await;
                    return Ok(BilanRangement::issue("nouvel_installeur"));
                }
                // … et il doit être LÀ, à sa taille et à son empreinte, AVANT le retrait (sinon reçu ici, avant).
                if !self.installeur_accepte_la(&exe, &n).await {
                    if crate::serveurs_installation::a_la_taille(&exe, n.taille) {
                        let _ = std::fs::remove_file(&exe);
                    }
                    match self.recevoir_installeur(s, &cle, &p, &plan_vers(PathBuf::from(&n.nouveau)), progres).await {
                        Ok(None) => {}
                        Ok(Some(issue)) => {
                            self.lacher_avant_retrait(&n, pc, "autre installeur servi").await;
                            return Ok(BilanRangement::issue(issue));
                        }
                        Err(e) => {
                            self.lacher_avant_retrait(&n, pc, "installeur non reçu").await;
                            return Err(e);
                        }
                    }
                    if !self.installeur_accepte_la(&exe, &n).await {
                        return self.refus_avant_retrait(&n, pc, "installeur faux", format!("L’installeur de {nom} reçu n’est pas le bon : rien n’a bougé.")).await;
                    }
                }
                // La place remesurée (une reprise, des jours après ?) : l'installation et la remise des affaires.
                let besoin = n.taille_installee.saturating_add(n.a_remettre).saturating_add(crate::jeux_pc::MARGE_LIBRE);
                if let Some(m) = manque_de_place(&emplacement, besoin) {
                    return self.refus_avant_retrait(&n, pc, "place", m).await;
                }
            }
            // 3 bis. Le jeu fermé, JUSTE avant le retrait (I1).
            let (p2, pc2) = (p.clone(), pc.clone());
            let etat = tokio::task::spawn_blocking(move || {
                let lire = |c: &str, v: &str| pc2.lire_hkcu(c, v);
                let releve = || pc2.releve();
                detecter(&p2, &lire, &releve)
            })
            .await
            .unwrap_or(EtatHikari::Inconnu);
            match etat {
                EtatHikari::Pret(d) if crate::boutiques::cle_chemin(&d) == crate::boutiques::cle_chemin(&ancien) => {}
                EtatHikari::DejaOuvert(_) | EtatHikari::PrismSeul(_) => return self.refus_avant_retrait(&n, pc, "jeu ouvert", message_ouvert(nom)).await,
                e => {
                    let mot = e.mot();
                    return self.refus_avant_retrait(&n, pc, mot, format!("{nom} n’est plus comme avant sur ce PC : rien n’a bougé.")).await;
                }
            }
            // Le désinstalleur : un VRAI fichier de l'ancien dossier (jamais un lien qui mènerait ailleurs).
            let unins = ancien.join(&n.desinstalleur);
            if crate::garde::est_un_lien(&unins) || !std::fs::symlink_metadata(&unins).is_ok_and(|m| m.is_file()) {
                return self.refus_avant_retrait(&n, pc, "désinstalleur absent", format!("Le désinstalleur de {nom} ne se retrouve pas : rien n’a bougé, tu peux jouer comme avant.")).await;
            }
            // 3 ter. Le retrait : noté AVANT le geste (`retrait_lance` : la copie ne sera plus jamais effacée), jamais élevé.
            n.etape = Etape::Desinstallation;
            n.retrait_lance = true;
            noter(&donnees, &n)?;
            progres("retrait_ancien", 0, 0);
            let journal = installeurs.join(format!("desinstallation-{}.log", crate::serveurs_installation::secondes()));
            let parametres = parametres_desinstallation(&journal)?;
            let (pc2, travail) = (pc.clone(), installeurs.clone());
            let _ = std::fs::create_dir_all(&installeurs);
            self.journaliser(&format!("serveurs : rangement {cle} → désinstalleur de l'ancien dossier lancé (sans droits administrateur)"));
            let issue = tokio::task::spawn_blocking(move || pc2.executer(&unins, &parametres, &travail, DELAI_DESINSTALLEUR)).await.unwrap_or(crate::serveurs_installation::IssueExecution::Delai);
            let refus_lancement = match issue {
                crate::serveurs_installation::IssueExecution::Admin => Some(("désinstalleur 740", MESSAGE_ADMIN_RETRAIT)),
                crate::serveurs_installation::IssueExecution::Impossible(_) => Some(("désinstalleur pas lancé", MESSAGE_RETRAIT_IMPOSSIBLE)),
                _ => None,
            };
            if let Some((mot, m)) = refus_lancement {
                if self.rien_n_a_bouge(&n, pc).await {
                    n.etape = Etape::Abri;
                    noter(&donnees, &n)?;
                    return self.refus_avant_retrait(&n, pc, mot, m.into()).await;
                }
                return self.interrompre(&n, mot, m.into());
            }
        }
        // 4. La preuve par l'état, sondée.
        if n.etape == Etape::Desinstallation {
            let (pc2, a, appid) = (pc.clone(), ancien.clone(), n.appid.clone());
            let plafond = self.plafond_preuve();
            let prouve = tokio::task::spawn_blocking(move || sonder(|| desinstallation_prouvee(pc2.cle_hkcu_existe(&cle_desinstallation(&appid)), &a, &pc2.releve()), plafond, Duration::from_millis(500)))
                .await
                .unwrap_or(false);
            if !prouve {
                if !n.retour && self.rien_n_a_bouge(&n, pc).await {
                    // Rien n'a été retiré (le désinstalleur n'a rien fait) : retour à `Abri`, la copie GARDÉE (B1).
                    n.etape = Etape::Abri;
                    noter(&donnees, &n)?;
                    return self.refus_avant_retrait(&n, pc, "désinstallation sans effet", format!("L’ancien dossier de {nom} n’a pas pu être retiré : rien n’a bougé, tu peux jouer comme avant.")).await;
                }
                // Un désinstalleur encore vivant, un dossier encore là ou à moitié vidé, la clé : un ÉCHEC — rien n'est
                // effacé par Frogtend, la copie reste ; « ↩ Remettre comme avant » est proposé.
                return self.interrompre(&n, "désinstallation non prouvée", format!("L’ancien dossier de {nom} n’a pas pu être retiré entièrement : un fichier est peut-être encore ouvert."));
            }
            n.etape = Etape::Desinstalle;
            noter(&donnees, &n)?;
            self.journaliser(&format!("serveurs : rangement {cle} → ancien dossier retiré, prouvé par l'état (clé absente, dossier disparu)"));
        }
        // 5. L'installation (SV6) dans le dossier visé : le nouveau, ou l'ancien pendant un retour arrière.
        let cible = n.cible();
        if n.etape == Etape::Desinstalle || n.etape == Etape::Installation {
            if !self.prouvee_a(&n, &cible, pc).await {
                if n.retour && !crate::gog_installeur::vide_ou_absent(&cible) {
                    return self.interrompre(&n, "ancien dossier pas vide", format!("L’ancien dossier de {nom} n’est pas vide : Frogtend ne peut pas le remettre."));
                }
                // La place, sur le lecteur visé (celui de l'ancien dossier pendant un retour arrière).
                let besoin = n.taille_installee.saturating_add(n.a_remettre).saturating_add(crate::jeux_pc::MARGE_LIBRE);
                if let Some(m) = manque_de_place(&cible, besoin) {
                    return self.interrompre(&n, "place", m);
                }
                n.etape = Etape::Installation;
                noter(&donnees, &n)?;
                let plan = plan_vers(cible.clone());
                // B2 : l'installeur ACCEPTÉ déjà là → aucun HEAD (hors ligne après le retrait : on installe quand même) ;
                // sinon reçu — un autre installeur servi est DIT, jamais installé en silence.
                if !self.installeur_accepte_la(&exe, &n).await {
                    match self.recevoir_installeur(s, &cle, &p, &plan, progres).await {
                        Ok(None) => {}
                        Ok(Some(_)) => return self.interrompre(&n, "autre installeur servi", format!("Firehouse propose maintenant un autre installeur de {nom} que celui accepté : Frogtend ne l’installe pas sans toi. Demande de l’aide à la personne qui s’occupe de Frogtend.")),
                        Err(e) => return self.interrompre(&n, crate::serveurs::mot_erreur(&e), e.to_string()),
                    }
                }
                match self.lancer_installeur(s, &cle, &p, nom, &n.appid, &plan, pc, progres, true).await {
                    Ok(BilanHikari { issue: "installe" }) => {}
                    Ok(BilanHikari { issue: "en_attente" }) => return self.interrompre(&n, "installeur long", format!("L’installation de {nom} prend plus de temps que prévu : « ▶ Finir le rangement » plus tard.")),
                    Ok(_) => return self.interrompre(&n, "autre installeur servi", format!("Firehouse propose maintenant un autre installeur de {nom} que celui accepté : Frogtend ne l’installe pas sans toi. Demande de l’aide à la personne qui s’occupe de Frogtend.")),
                    Err(e) => return self.interrompre(&n, crate::serveurs::mot_erreur(&e), e.to_string()),
                }
            }
            // La liste de ce que l'installeur a posé, relevée JUSTE APRÈS lui (avant toute restauration).
            let c = cible.clone();
            let poses: BTreeSet<String> = tokio::task::spawn_blocking(move || lister(&c).map(|l| l.into_iter().map(|f| f.rel.to_ascii_lowercase()).collect()))
                .await
                .map_err(|_| Erreur::Disque("Le relevé du dossier s’est arrêté brutalement.".into()))?
                .unwrap_or_default();
            ecrire_json(&fichier_poses(&abri), &poses).map_err(|m| Erreur::Disque(m.into()))?;
            n.etape = Etape::Restauration;
            noter(&donnees, &n)?;
        }
        // 6. La restauration, puis 7. la vérification.
        if n.etape == Etape::Restauration {
            // B3 : JAMAIS écrire dans un dossier sans installation prouvée À CET ENDROIT.
            if !self.prouvee_a(&n, &cible, pc).await {
                return self.interrompre(&n, "pas d'installation prouvée là", format!("{nom} n’est pas installé là où ses affaires devraient revenir : Frogtend n’y écrit rien. La copie de sécurité reste."));
            }
            let (a, c, g, x) = (abri.clone(), cible.clone(), n.garder.clone(), n.exclure.clone());
            let Some(m) = lire_manifeste(&abri) else {
                return self.interrompre(&n, "manifeste illisible", format!("La copie de sécurité de {nom} ne se relit pas : elle reste où elle est."));
            };
            let poses = lire_poses(&abri);
            let (m2, g2, x2, poses2) = (m.clone(), n.garder.clone(), n.exclure.clone(), poses.clone());
            let r = en_fond(move |dire| restaurer(&a, &c, &m, &g, &x, &poses, dire), progres).await.unwrap_or(Err("restauration arrêtée brutalement"));
            let b = match r {
                Ok(b) => b,
                Err(mot) => return self.interrompre(&n, mot, format!("Tes affaires n’ont pas pu être remises dans {nom} : la copie de sécurité reste.")),
            };
            n.conflits = b.conflits;
            n.hors_garde = seulement_dans_la_copie(&m2, &g2, &x2, &poses2).saturating_add(b.conflits);
            progres("verification_finale", 0, 0);
            if !self.prouvee_a(&n, &cible, pc).await {
                return self.interrompre(&n, "vérification finale", format!("{nom} ne se vérifie pas après le rangement : la copie de sécurité reste."));
            }
            n.etape = Etape::Fini;
            noter(&donnees, &n)?;
            self.journaliser(&format!(
                "serveurs : rangement {cle} → {} : {} fichier(s) remis, {} déjà là, {} laissé(s) de côté, {} seulement dans la copie ; copie de sécurité gardée jusqu'à une partie réussie",
                if n.retour { "remis comme avant" } else { "rangé" },
                b.copies,
                b.deja,
                b.conflits,
                n.hors_garde
            ));
        }
        Ok(BilanRangement::issue("range"))
    }

    /// Une installation PROUVÉE au dossier `d` : la clé nomme ce dossier, programme et instance y sont.
    async fn prouvee_a<P: PcInno + Clone>(&self, n: &NoteRangement, d: &Path, pc: &P) -> bool {
        let (pc2, prog, cible, appid) = (pc.clone(), n.programme.clone(), d.to_path_buf(), n.appid.clone());
        tokio::task::spawn_blocking(move || {
            let lu = pc2.lire_hkcu(&cle_desinstallation(&appid), crate::serveurs::VALEUR_EXISTANT);
            matches!(hikari_existant(lu, &prog), EtatHikari::Pret(x) if crate::boutiques::cle_chemin(&x) == crate::boutiques::cle_chemin(&cible))
        })
        .await
        .unwrap_or(false)
    }

    /// Le plafond de la preuve de la désinstallation (court dans les tests).
    fn plafond_preuve(&self) -> Duration {
        if cfg!(test) {
            Duration::from_millis(1500)
        } else {
            PLAFOND_PREUVE
        }
    }

    /// Mode simulé : la progression est jouée, RIEN n'est copié, retiré ni installé.
    async fn simuler_rangement(&self, cle: &str, octets: u64, progres: &(dyn Fn(&'static str, u64, u64) + Sync)) -> BilanRangement {
        for e in ["copie", "verification_copie"] {
            for i in 0..=5u64 {
                progres(e, octets / 5 * i, octets);
                tokio::time::sleep(Duration::from_millis(80)).await;
            }
        }
        for e in ["retrait_ancien", "installation", "verification_finale"] {
            progres(e, 0, 0);
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        self.journaliser(&format!("serveurs : rangement {cle} → mode simulé : rien de copié, retiré ni installé"));
        BilanRangement::issue("simule")
    }
}

/// Pour les tests (de ce module et des autres) : une note de la forme que Frogtend écrit, sous `emplacement`, pour une
/// ancienne installation `ancien`.
#[cfg(test)]
pub(crate) fn note_pour_test(cle: &str, etape: Etape, emplacement: &Path, ancien: &Path) -> NoteRangement {
    NoteRangement {
        cle: cle.into(),
        etape,
        ancien: ancien.display().to_string(),
        nouveau: crate::serveurs_installation::destination(emplacement, "serveurs/minecraft-hikari").display().to_string(),
        emplacement: emplacement.display().to_string(),
        sha256: "ab".repeat(32),
        abri: dossier_installeurs(emplacement, cle).join(format!("{PREFIXE_ABRI}1")).display().to_string(),
        abri_octets: 5,
        abri_fichiers: 1,
        garder: vec![],
        exclure: vec![],
        retour: false,
        conflits: 0,
        partie_reussie: false,
        date: "1".into(),
        retrait_lance: etape >= Etape::Desinstallation,
        relatif: "serveurs/minecraft-hikari".into(),
        appid: "{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}".into(),
        programme: "prismlauncher.exe".into(),
        desinstalleur: "unins000.exe".into(),
        version: "v".into(),
        taille: 3,
        taille_installee: 0,
        a_remettre: 0,
        hors_garde: 0,
    }
}

/// Pour les tests : écrit une note.
#[cfg(test)]
pub(crate) fn poser_note_pour_test(donnees: &Path, n: &NoteRangement) {
    noter(donnees, n).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use crate::jeux_pc::Emplacements;
    use crate::noyau::Connexion;
    use crate::serveurs_installation::IssueExecution;
    use httpmock::prelude::*;
    use httpmock::Method::HEAD;
    use serde_json::{json, Value};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    const APPID: &str = "{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}";
    const ROUTE: &str = "/api/jeux/v1/serveurs/minecraft-hikari/installeur";
    const CLE: &str = "minecraft-hikari";
    /// Le contenu (factice) de la connexion Microsoft : jamais au journal, jamais en clair hors du fichier, jamais lu
    /// comme du JSON (il n'en est même pas).
    const SECRET: &[u8] = b"JETON-SECRET-123 {pas du json";
    /// Ce que contient l'`instance.cfg` de l'ancienne installation : jamais copié, jamais lu.
    const CFG_ANCIEN: &[u8] = b"JavaPath=C:\\ancien\\java\\javaw.exe\nadresse=pack-prive.exemple\n";

    // ───────────── Le FAUX PC : désinstalleur et installeur simulés, registre en mémoire ─────────────

    #[derive(Default)]
    struct FauxIn {
        registre: Mutex<BTreeMap<String, String>>,
        issues_desinstalleur: Mutex<Vec<IssueExecution>>,
        issues_installeur: Mutex<Vec<IssueExecution>>,
        lances: Mutex<Vec<(PathBuf, String)>>,
        /// Le désinstalleur rend la main AVANT d'avoir fini : la clé et le dossier ne partent qu'après ce nombre de
        /// lectures de la clé (0 : tout de suite).
        cle_apres: AtomicUsize,
        lectures: AtomicUsize,
        a_retirer: Mutex<Option<PathBuf>>,
        /// Le désinstalleur laisse ce fichier (chemin relatif) : le dossier ne disparaît pas.
        laisser: Mutex<Option<String>>,
        /// Le désinstalleur ne fait rien.
        sans_effet: AtomicBool,
        /// B1 : le désinstalleur n'en retire qu'une partie (les `assets`) et garde la clé, son exe et le programme.
        moitie: AtomicBool,
        /// B2 : ce fichier (l'installeur accepté) doit être là quand le désinstalleur est lancé.
        exe_attendu: Mutex<Option<PathBuf>>,
        /// L'installeur échoue (son journal ne dit pas « succeeded », rien n'est posé).
        installeur_rate: AtomicBool,
        releve: Mutex<Vec<ProcessusVu>>,
    }

    #[derive(Clone, Default)]
    struct FauxPc(Arc<FauxIn>);

    fn cle_is1() -> String {
        cle_desinstallation(APPID)
    }

    fn valeur(parametres: &str, nom: &str) -> String {
        parametres.split(&format!("{nom}=\"")).nth(1).and_then(|r| r.split('"').next()).unwrap().to_string()
    }

    impl FauxPc {
        fn retirer(&self, ancien: &Path) {
            let _ = std::fs::remove_dir_all(ancien);
            if let Some(rel) = self.0.laisser.lock().unwrap().clone() {
                let f = sous_chemin(ancien, &rel);
                std::fs::create_dir_all(f.parent().unwrap()).unwrap();
                std::fs::write(f, b"verrou").unwrap();
            }
            self.0.registre.lock().unwrap().remove(&cle_is1());
        }

        /// Ce que pose le vrai Hikari-Setup.exe (en plus petit) : le programme, le désinstalleur, l'instance NEUVE (un
        /// `instance.cfg` sans JavaPath, des options par défaut), le journal « succeeded » et la valeur de registre.
        fn poser(&self, dir: &Path, log: &Path) {
            std::fs::create_dir_all(dir.join("instances").join("Hikari").join(".minecraft")).unwrap();
            std::fs::write(dir.join("prismlauncher.exe"), b"MZ-neuf").unwrap();
            std::fs::write(dir.join("unins000.exe"), b"MZ-unins").unwrap();
            std::fs::write(dir.join("prismlauncher.cfg"), b"neuf").unwrap();
            std::fs::write(dir.join("instances").join("Hikari").join("instance.cfg"), b"InstanceType=OneSix\n").unwrap();
            std::fs::write(dir.join("instances").join("Hikari").join(".minecraft").join("options.txt"), b"options par defaut").unwrap();
            std::fs::write(log, "Log opened.\nInstallation process succeeded.\n").unwrap();
            self.0.registre.lock().unwrap().insert(cle_is1(), format!("{}\\", dir.display()));
        }

        fn lances(&self) -> Vec<(PathBuf, String)> {
            self.0.lances.lock().unwrap().clone()
        }

        fn desinstalleurs_lances(&self) -> usize {
            self.lances().iter().filter(|(e, _)| e.file_name().unwrap().to_string_lossy().starts_with("unins")).count()
        }

        fn installeurs_lances(&self) -> usize {
            self.lances().len() - self.desinstalleurs_lances()
        }
    }

    impl PcInno for FauxPc {
        fn executer(&self, exe: &Path, parametres: &str, _travail: &Path, _delai: Duration) -> IssueExecution {
            self.0.lances.lock().unwrap().push((exe.to_path_buf(), parametres.to_string()));
            let desinstalleur = exe.file_name().unwrap().to_string_lossy().starts_with("unins");
            let issue = {
                let mut l = if desinstalleur { self.0.issues_desinstalleur.lock().unwrap() } else { self.0.issues_installeur.lock().unwrap() };
                if l.is_empty() {
                    IssueExecution::Code(0)
                } else {
                    l.remove(0)
                }
            };
            if !matches!(issue, IssueExecution::Code(_)) {
                return issue;
            }
            if desinstalleur {
                assert!(exe.is_file(), "le désinstalleur lancé existe");
                if let Some(e) = self.0.exe_attendu.lock().unwrap().clone() {
                    assert!(e.is_file(), "B2 : l'installeur accepté est là AVANT le retrait");
                }
                if self.0.moitie.load(Ordering::SeqCst) {
                    let _ = std::fs::remove_dir_all(exe.parent().unwrap().join("assets"));
                } else if !self.0.sans_effet.load(Ordering::SeqCst) {
                    let ancien = exe.parent().unwrap().to_path_buf();
                    if self.0.cle_apres.load(Ordering::SeqCst) == 0 {
                        self.retirer(&ancien);
                    } else {
                        *self.0.a_retirer.lock().unwrap() = Some(ancien);
                    }
                }
            } else {
                let (dir, log) = (PathBuf::from(valeur(parametres, "/DIR")), PathBuf::from(valeur(parametres, "/LOG")));
                if self.0.installeur_rate.load(Ordering::SeqCst) {
                    std::fs::write(log, "Log opened.\nFatal error.\n").unwrap();
                } else {
                    self.poser(&dir, &log);
                }
            }
            issue
        }
        fn lire_hkcu(&self, cle: &str, v: &str) -> Option<String> {
            (v == crate::serveurs::VALEUR_EXISTANT).then(|| self.0.registre.lock().unwrap().get(cle).cloned()).flatten()
        }
        fn cle_hkcu_existe(&self, cle: &str) -> Option<bool> {
            let n = self.0.lectures.fetch_add(1, Ordering::SeqCst) + 1;
            if n >= self.0.cle_apres.load(Ordering::SeqCst) {
                if let Some(a) = self.0.a_retirer.lock().unwrap().take() {
                    self.retirer(&a);
                }
            }
            Some(self.0.registre.lock().unwrap().contains_key(cle))
        }
        fn releve(&self) -> Vec<ProcessusVu> {
            self.0.releve.lock().unwrap().clone()
        }
    }

    // ───────────── Les outils ─────────────

    fn sha(o: &[u8]) -> String {
        Sha256::digest(o).iter().map(|x| format!("{x:02x}")).collect()
    }

    /// L'ancienne installation, HORS des emplacements des jeux : ses fichiers, dont la connexion (secrète), un monde,
    /// une capture, une AUTRE instance, et un `instance.cfg` (chemin absolu de Java, adresse privée).
    fn ancienne(d: &Path) -> PathBuf {
        let a = d.join("Ailleurs").join("Hikari Ancien");
        let f = |rel: &str, o: &[u8]| {
            let p = sous_chemin(&a, rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, o).unwrap();
        };
        f("prismlauncher.exe", b"MZ-ancien");
        f("unins000.exe", b"MZ-unins-ancien");
        f("unins000.dat", b"dat");
        f("accounts.json", SECRET);
        f("prismlauncher.cfg", b"ancien");
        f("java/bin/javaw.exe", b"java");
        f("assets/indexes/26.json", b"{}");
        f("libraries/x.jar", b"lib");
        f("meta/index.json", b"meta");
        f("instances/Hikari/instance.cfg", CFG_ANCIEN);
        f("instances/Hikari/mmc-pack.json", b"pack");
        f("instances/Hikari/.minecraft/options.txt", b"mes options a moi");
        f("instances/Hikari/.minecraft/saves/Mon monde/level.dat", b"le monde");
        f("instances/Hikari/.minecraft/journeymap/carte.png", b"carte");
        f("instances/Hikari/.minecraft/screenshots/belle.png", b"capture");
        f("instances/Hikari/.minecraft/hikari-lanceur.jar", b"vieux lanceur");
        f("instances/Autre/notes.txt", b"une autre instance");
        a
    }

    struct Banc {
        _d: tempfile::TempDir,
        donnees: PathBuf,
        racine: PathBuf,
        ancien: PathBuf,
        emp: Emplacements,
        n: Noyau,
        profil: String,
        pc: FauxPc,
        _m: MockServer,
    }

    impl Banc {
        fn nouveau_dossier(&self) -> PathBuf {
            self.racine.join("serveurs").join("minecraft-hikari")
        }
        fn journal(&self) -> String {
            std::fs::read_to_string(self.donnees.join("journal.txt")).unwrap_or_default()
        }
        async fn preparer(&self, ouvert: bool) -> Resultat<PreparationRangement> {
            self.n.serveur_preparer_rangement(&self.profil, CLE, &self.emp, &self.pc, ouvert).await
        }
        async fn accord(&self) -> AccordRangement {
            let p = self.preparer(true).await.unwrap();
            assert_eq!(p.refus, None);
            AccordRangement { ancien: p.ancien, dossier: p.dossier, sha256: p.sha256 }
        }
        async fn ranger(&self) -> Resultat<BilanRangement> {
            let a = self.accord().await;
            self.ranger_avec(&a).await
        }
        async fn ranger_avec(&self, a: &AccordRangement) -> Resultat<BilanRangement> {
            self.n.serveur_ranger_minecraft(&self.profil, CLE, a, &self.emp, self.pc.clone(), false, true, &|_: &'static str, _: u64, _: u64| {}).await
        }
        async fn finir(&self) -> Resultat<BilanRangement> {
            self.n.serveur_finir_rangement(&self.profil, CLE, self.pc.clone(), false, true, &|_: &'static str, _: u64, _: u64| {}).await
        }
        async fn remettre(&self) -> Resultat<BilanRangement> {
            self.n.serveur_remettre_rangement(&self.profil, CLE, self.pc.clone(), false, true, &|_: &'static str, _: u64, _: u64| {}).await
        }
        async fn etat(&self) -> EtatHikari {
            let (a, b, c) = (self.pc.clone(), self.pc.clone(), self.pc.clone());
            self.n.serveur_etat_minecraft(&self.profil, CLE, move |k: &str, v: &str| a.lire_hkcu(k, v), move |k: &str| b.cle_hkcu_existe(k), move || c.releve()).await.unwrap()
        }
        async fn carte(&self, ouvert: bool) -> crate::serveurs_installation::EtatInstallationHikari {
            self.n.serveur_installation_minecraft(&self.profil, CLE, &self.emp, &self.pc, ouvert).await.unwrap()
        }
        /// Le journal : la clé, des mots, des nombres — jamais un chemin, le compte, l'adresse, ni un contenu.
        fn journal_propre(&self) {
            let j = self.journal();
            let racine = self.racine.display().to_string();
            let compte = std::env::var("USERNAME").unwrap_or_default();
            for l in j.lines().filter(|l| l.contains("serveurs : ")) {
                for x in ["\\", "temp-tests", "Mes Jeux", "Hikari Ancien", "Ailleurs", "JETON", "pas du json", "pack-prive", "JavaPath", "accounts", "mc1.", "prismlauncher", ".exe", racine.as_str()] {
                    assert!(!l.contains(x), "« {x} » au journal : {l}");
                }
                if compte.len() > 2 {
                    assert!(!l.contains(&compte), "le compte au journal : {l}");
                }
            }
        }
    }

    /// Un banc : un faux Firehouse (la liste simulée, la recette RÉELLE du soir avec l'installeur du test), un Noyau, un
    /// emplacement des jeux, l'ancienne installation hors de lui, et le faux PC qui la connaît.
    async fn banc_avec(recette: impl Fn(&mut Value)) -> Banc {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let m = MockServer::start_async().await;
        let corps: Vec<u8> = (0..40_000u32).map(|i| (i.wrapping_mul(2654435761) >> 8) as u8).collect();
        let s = sha(&corps);
        let mut v: Value = serde_json::from_str(crate::serveurs::RECETTE_SIMULEE_MINECRAFT).unwrap();
        v["actions"][0]["sha256"] = json!(s);
        v["actions"][0]["taille"] = json!(corps.len());
        v["infos"]["taille_installee"] = json!(10_000);
        recette(&mut v);
        let corps_recette = v.to_string();
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(crate::serveurs::REPONSE_SIMULEE);
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
            t.status(200).body(corps_recette);
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        let s2 = s.clone();
        m.mock(|w, t| {
            w.method(HEAD).path(ROUTE);
            t.status(200).header("ETag", format!("\"{s2}\"")).header("X-Sha256", s2.clone()).header("content-length", corps.len().to_string());
        });
        let c2 = corps.clone();
        m.mock(|w, t| {
            w.method(GET).path(ROUTE);
            t.status(200).body(c2);
        });
        let n = Noyau::nouveau(&donnees, Box::new(CoffreMemoire::default())).unwrap();
        let profil = n.creer_profil("Seb", None, Some("jeton-test")).unwrap().id;
        n.ouvrir(&profil, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        n.serveurs().await.unwrap();
        let racine = d.path().join("Mes Jeux PC");
        std::fs::create_dir_all(&racine).unwrap();
        let emp = Emplacements { defaut: vec![racine.display().to_string()], ..Default::default() };
        let ancien = ancienne(d.path());
        let pc = FauxPc::default();
        pc.0.registre.lock().unwrap().insert(cle_is1(), format!("{}\\", ancien.display()));
        *pc.0.releve.lock().unwrap() = vec![ProcessusVu { pid: 5, parent: None, depart: 1, nom: "explorer.exe".into(), programme: Some(PathBuf::from(r"C:\Windows\explorer.exe")) }];
        Banc { _d: d, donnees, racine, ancien, emp, n, profil, pc, _m: m }
    }

    async fn banc() -> Banc {
        banc_avec(|_| {}).await
    }

    fn lire(p: &Path) -> Vec<u8> {
        std::fs::read(p).unwrap()
    }

    /// Le résultat attendu d'un rangement réussi dans `dest` (les affaires remises, rien de trop).
    fn verifier_range(b: &Banc, dest: &Path) {
        assert_eq!(lire(&dest.join("accounts.json")), SECRET, "la connexion, octet par octet");
        let mc = dest.join("instances").join("Hikari").join(".minecraft");
        assert_eq!(lire(&mc.join("options.txt")), b"mes options a moi", "les réglages remis par-dessus ceux de l'installeur");
        assert_eq!(lire(&mc.join("saves").join("Mon monde").join("level.dat")), b"le monde");
        assert_eq!(lire(&mc.join("journeymap").join("carte.png")), b"carte");
        assert_eq!(lire(&mc.join("screenshots").join("belle.png")), b"capture");
        assert_eq!(lire(&dest.join("java").join("bin").join("javaw.exe")), b"java");
        assert!(!mc.join("hikari-lanceur.jar").exists(), "exclu : jamais remis");
        assert_eq!(lire(&dest.join("instances").join("Hikari").join("instance.cfg")), b"InstanceType=OneSix\n", "instance.cfg : celui de l'installeur, jamais l'ancien");
        assert_eq!(lire(&dest.join("prismlauncher.cfg")), b"neuf", "exclu : celui de l'installeur");
        assert!(!dest.join("instances").join("Autre").exists(), "hors de `garder` : pas remis (mais gardé dans la copie)");
        let _ = b;
    }

    // ───────────── De bout en bout ─────────────

    #[tokio::test]
    async fn ranger_de_bout_en_bout_garde_tout_et_garde_la_copie_jusqu_a_une_partie_reussie() {
        let b = banc().await;
        // La carte : hors de Frogtend (interrupteur forcé ouvert) ; fermé, jamais.
        let c = b.carte(true).await;
        assert!(c.hors_frogtend && c.rangement.is_none());
        assert!(!b.carte(false).await.hors_frogtend, "interrupteur fermé : jamais hors_frogtend");
        // La fenêtre : le nouveau dossier, la place mesurée sur le VRAI contenu.
        let prep = b.preparer(true).await.unwrap();
        assert_eq!(prep.refus, None);
        assert_eq!(PathBuf::from(&prep.dossier), b.nouveau_dossier());
        assert_eq!(crate::boutiques::cle_chemin(Path::new(&prep.ancien)), crate::boutiques::cle_chemin(&b.ancien));
        let octets: u64 = lister(&b.ancien).unwrap().iter().map(|f| f.taille).sum();
        assert!(prep.besoin > octets + 40_000 + 10_000 + crate::jeux_pc::MARGE_LIBRE, "copie + installeur + taille installée + restauration + marge");
        assert_eq!((prep.installeur, prep.lecteur.len()), (40_000, 2));
        assert!(b.pc.lances().is_empty(), "la fenêtre ne lance rien");
        // Le « oui ».
        let etapes: Mutex<Vec<&'static str>> = Mutex::new(vec![]);
        let a = b.accord().await;
        let r = b
            .n
            .serveur_ranger_minecraft(&b.profil, CLE, &a, &b.emp, b.pc.clone(), false, true, &|e: &'static str, _: u64, _: u64| {
                let mut l = etapes.lock().unwrap();
                if l.last() != Some(&e) {
                    l.push(e);
                }
            })
            .await
            .unwrap();
        assert_eq!(r.issue, "range", "{r:?}");
        assert_eq!(*etapes.lock().unwrap(), ["telechargement", "copie", "verification_copie", "retrait_ancien", "installation", "remise_affaires", "verification_finale"], "B2 : l'installeur accepté déjà là, aucun second téléchargement");
        // Le désinstalleur de l'ANCIEN dossier, avec les arguments de Frogtend ; puis l'installeur vers le nouveau.
        let l = b.pc.lances();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].0, b.ancien.join("unins000.exe"));
        assert!(l[0].1.starts_with("/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=\""), "{}", l[0].1);
        assert!(!l[0].1.contains("/DIR"));
        assert_eq!(valeur(&l[1].1, "/DIR"), b.nouveau_dossier().display().to_string());
        assert!(!b.ancien.exists(), "l'ancien dossier retiré par son désinstalleur");
        verifier_range(&b, &b.nouveau_dossier());
        assert_eq!(b.etat().await, EtatHikari::Pret(b.nouveau_dossier()));
        assert_eq!(crate::serveurs_installation::notes(&b.donnees)[CLE].dossier, b.nouveau_dossier().display().to_string(), "la note d'installation (SV6)");
        // La copie : TOUT l'ancien dossier sauf instance.cfg (l'autre instance comprise), et son manifeste.
        let n = note(&b.donnees, CLE).unwrap();
        assert_eq!(n.etape, Etape::Fini);
        let abri = PathBuf::from(&n.abri);
        assert!(abri.starts_with(dossier_installeurs(&b.racine, CLE)) && abri.file_name().unwrap().to_string_lossy().starts_with(PREFIXE_ABRI));
        assert!(!abri.join("instances").join("Hikari").join("instance.cfg").exists(), "instance.cfg JAMAIS dans la copie");
        assert_eq!(lire(&abri.join("instances").join("Autre").join("notes.txt")), b"une autre instance");
        assert_eq!(lire(&abri.join("accounts.json")), SECRET);
        let m = lire_manifeste(&abri).unwrap();
        assert!(m.fichiers.iter().all(|e| !est_instance_cfg(&e.chemin)));
        assert_eq!(m.fichiers.iter().find(|e| e.chemin == "accounts.json").unwrap().sha256, sha(SECRET), "accounts.json : l'empreinte seule");
        // Le secret et l'instance.cfg n'apparaissent dans AUCUNE note de Frogtend, ni au journal.
        for f in [b.donnees.join(FICHIER_RANGEMENTS), fichier_manifeste(&abri), fichier_poses(&abri)] {
            let t = lire(&f);
            assert!(!t.windows(SECRET.len()).any(|w| w == SECRET) && !String::from_utf8_lossy(&t).contains("pack-prive"), "{}", f.display());
        }
        b.journal_propre();
        // La carte : plus hors de Frogtend ; le rangement fini, la copie gardée (pas encore de partie réussie).
        let c = b.carte(true).await;
        assert!(!c.hors_frogtend);
        // « Tu gardes tout » : ce qui n'est QUE dans la copie (l'autre instance, unins000.dat) est compté et dit.
        assert_eq!(n.hors_garde, 2);
        assert_eq!(c.rangement, Some(VueRangement { etat: "fini", apres_retrait: true, abri_octets: n.abri_octets, abri_effacable: false, deplace: true, hors_garde: 2 }));
        assert!(matches!(b.n.serveur_effacer_abri(&b.profil, CLE, true).await, Err(Erreur::Refus(m)) if m.contains("prochaine partie")));
        assert!(abri.is_dir(), "jamais effacée sans partie réussie");
        // Une partie réussie : la copie DEVIENT effaçable — mais seulement sur le « oui » (la commande).
        noter_partie_reussie(&b.donnees, CLE);
        assert!(abri.is_dir(), "jamais effacée seule");
        assert!(b.carte(true).await.rangement.unwrap().abri_effacable);
        // Une note existe : « Effacer » reste une sortie, même interrupteur fermé.
        assert_eq!(b.n.serveur_effacer_abri(&b.profil, CLE, false).await.unwrap(), n.abri_octets);
        assert!(!abri.exists() && !fichier_manifeste(&abri).exists() && note(&b.donnees, CLE).is_none());
        assert!(b.racine.is_dir() && b.nouveau_dossier().join("accounts.json").is_file());
        b.journal_propre();
    }

    /// L'INTERRUPTEUR fermé (✅ Seb : codé mais caché) : aucune commande ne range, `hors_frogtend` jamais vrai, rien de
    /// lancé ni d'écrit. Et la constante livrée est FERMÉE, passée telle quelle par les commandes.
    #[tokio::test]
    async fn l_interrupteur_ferme_ne_range_rien() {
        assert!(!RANGEMENT_OUVERT, "SV7 livré CACHÉ : ouvert seulement après l'essai réel avec Seb");
        let commandes = include_str!("commandes.rs");
        assert!(commandes.matches("crate::serveurs_rangement::RANGEMENT_OUVERT").count() >= 7, "chaque commande passe l'interrupteur");
        let b = banc().await;
        let rien = |_: &'static str, _: u64, _: u64| {};
        let pas = |r: Resultat<BilanRangement>| matches!(r, Err(Erreur::Refus(m)) if m == PAS_DISPONIBLE);
        assert!(matches!(b.preparer(false).await, Err(Erreur::Refus(m)) if m == PAS_DISPONIBLE));
        let a = AccordRangement { ancien: b.ancien.display().to_string(), dossier: b.nouveau_dossier().display().to_string(), sha256: "x".into() };
        assert!(pas(b.n.serveur_ranger_minecraft(&b.profil, CLE, &a, &b.emp, b.pc.clone(), false, false, &rien).await));
        assert!(pas(b.n.serveur_finir_rangement(&b.profil, CLE, b.pc.clone(), false, false, &rien).await));
        assert!(pas(b.n.serveur_remettre_rangement(&b.profil, CLE, b.pc.clone(), false, false, &rien).await));
        assert!(b.n.dossier_abri(CLE).is_none());
        let c = b.carte(false).await;
        assert!(!c.hors_frogtend && c.rangement.is_none());
        assert!(b.pc.lances().is_empty() && note(&b.donnees, CLE).is_none() && !b.racine.join(crate::serveurs_installation::DOSSIER_INSTALLEURS).exists());
        assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()), "« ▶ Jouer » intact");
    }

    /// Une recette sans champs structurés (la recette du matin), ou avec une méthode inconnue : pas de rangement — mais
    /// l'installation se joue en place comme avant.
    #[tokio::test]
    async fn sans_champs_structures_pas_de_rangement_mais_jouer_reste() {
        for (quoi, f) in [
            ("méthode inconnue", Box::new(|v: &mut Value| v["infos"]["existant"]["deplacement"]["methode"] = json!("deplacer")) as Box<dyn Fn(&mut Value)>),
            ("champs absents", Box::new(|v: &mut Value| {
                let d = v["infos"]["existant"]["deplacement"].as_object_mut().unwrap();
                d.remove("garder");
                d.remove("exclure");
            })),
        ] {
            let b = banc_avec(f).await;
            assert!(!b.carte(true).await.hors_frogtend, "{quoi}");
            assert!(matches!(b.preparer(true).await, Err(Erreur::Refus(m)) if m.contains("ne sait pas ranger")), "{quoi}");
            assert!(matches!(b.ranger_avec(&AccordRangement::default()).await, Err(Erreur::Refus(_))), "{quoi}");
            assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()), "{quoi} : jouer reste");
            assert!(b.pc.lances().is_empty());
        }
    }

    /// L'accord vaut pour l'ancien dossier, le nouveau et l'installeur : autre chose → à redemander, rien ne bouge.
    #[tokio::test]
    async fn le_rangement_suit_ce_qui_a_ete_accepte() {
        let b = banc().await;
        let a = b.accord().await;
        for (accord, issue) in [
            (AccordRangement { dossier: b.racine.join("ailleurs").display().to_string(), ..a.clone() }, "accord_a_redemander"),
            (AccordRangement { ancien: b.racine.join("autre").display().to_string(), ..a.clone() }, "accord_a_redemander"),
            (AccordRangement { sha256: "ab".repeat(32), ..a.clone() }, "nouvel_installeur"),
        ] {
            assert_eq!(b.ranger_avec(&accord).await.unwrap().issue, issue);
        }
        assert!(b.pc.lances().is_empty() && note(&b.donnees, CLE).is_none() && b.ancien.join("accounts.json").is_file());
    }

    // ───────────── Les refus AVANT le retrait : l'original intact ─────────────

    fn ancien_intact(b: &Banc) {
        assert_eq!(lire(&b.ancien.join("accounts.json")), SECRET);
        assert_eq!(lire(&b.ancien.join("instances").join("Hikari").join("instance.cfg")), CFG_ANCIEN);
        assert!(b.ancien.join("unins000.exe").is_file() && b.ancien.join("prismlauncher.exe").is_file());
        assert!(b.pc.lire_hkcu(&cle_is1(), crate::serveurs::VALEUR_EXISTANT).is_some(), "la clé de l'ancienne installation");
    }

    /// 740 sur unins000 : refus, jamais élevé, rien d'effacé de l'ancienne installation, rien installé. B1 : le retrait
    /// a été lancé une fois — la copie est GARDÉE (jamais effacée) ; rien n'a bougé : « ▶ Jouer » reste ouvert, et
    /// « ↩ Remettre comme avant » finit la note en gardant la copie.
    #[tokio::test]
    async fn un_desinstalleur_qui_demande_les_droits_est_refuse_et_rien_n_est_efface() {
        let b = banc().await;
        *b.pc.0.issues_desinstalleur.lock().unwrap() = vec![IssueExecution::Admin];
        let r = b.ranger().await;
        assert_eq!(r.unwrap_err(), Erreur::Refus(MESSAGE_ADMIN_RETRAIT.into()));
        ancien_intact(&b);
        assert_eq!((b.pc.desinstalleurs_lances(), b.pc.installeurs_lances()), (1, 0));
        let n = note(&b.donnees, CLE).expect("note gardée : le retrait a été lancé");
        assert!(n.retrait_lance && n.etape == Etape::Abri);
        assert!(PathBuf::from(&n.abri).is_dir() && lire_manifeste(Path::new(&n.abri)).is_some(), "copie gardée");
        assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()), "rien n'a bougé : « ▶ Jouer » ouvert");
        assert_eq!(b.remettre().await.unwrap().issue, "remis");
        let n = note(&b.donnees, CLE).unwrap();
        assert!(n.etape == Etape::Fini && n.retour && PathBuf::from(&n.abri).is_dir(), "copie gardée jusqu'à une partie réussie");
        assert_eq!(b.carte(true).await.rangement.unwrap().deplace, false, "pas de rappel Java : rien n'a changé de place");
        b.journal_propre();
    }

    /// Le jeu ouvert (un Java du dossier) : refus dès la fenêtre ; et au dernier relevé, juste avant le retrait.
    #[tokio::test]
    async fn le_jeu_ouvert_est_refuse_avant_tout_retrait() {
        let b = banc().await;
        let java = ProcessusVu { pid: 77, parent: None, depart: 1, nom: "javaw.exe".into(), programme: Some(b.ancien.join("java").join("bin").join("javaw.exe")) };
        let a = b.accord().await;
        b.pc.0.releve.lock().unwrap().push(java);
        assert!(b.preparer(true).await.unwrap().refus.unwrap().contains("est ouvert"));
        assert!(matches!(b.ranger_avec(&a).await, Err(Erreur::Refus(m)) if m.contains("est ouvert")));
        assert_eq!(b.pc.desinstalleurs_lances(), 0);
        ancien_intact(&b);
    }

    /// Une JONCTION dans l'ancien dossier : refus (jamais suivie : ce qui est derrière serait perdu).
    #[cfg(windows)]
    #[tokio::test]
    async fn une_jonction_dans_l_ancien_dossier_est_refusee() {
        let b = banc().await;
        let cible = b._d.path().join("derriere");
        std::fs::create_dir_all(&cible).unwrap();
        std::fs::write(cible.join("precieux.txt"), b"x").unwrap();
        let lien = b.ancien.join("instances").join("Lien");
        let ok = crate::lancement::outil_sans_fenetre("cmd").args(["/C", "mklink", "/J"]).arg(&lien).arg(&cible).output().is_ok_and(|o| o.status.success());
        assert!(ok, "jonction impossible ici");
        assert!(b.preparer(true).await.unwrap().refus.unwrap().contains("raccourci de dossier"));
        assert!(matches!(b.ranger_avec(&AccordRangement { ancien: b.ancien.display().to_string(), dossier: b.nouveau_dossier().display().to_string(), sha256: String::new() }).await, Err(Erreur::Refus(_))));
        assert!(b.pc.lances().is_empty());
        assert!(matches!(lister(&b.ancien), Err("lien ou jonction")));
        std::fs::remove_dir(&lien).unwrap();
        assert!(cible.join("precieux.txt").is_file());
    }

    /// La place : la taille installée annoncée dépasse ce qui est libre → refus, rien ne bouge.
    #[tokio::test]
    async fn pas_assez_de_place_rien_ne_bouge() {
        let b = banc_avec(|v| v["infos"]["taille_installee"] = json!(u64::MAX / 4)).await;
        let prep = b.preparer(true).await.unwrap();
        assert!(prep.refus.as_deref().unwrap().starts_with("Pas assez de place sur "), "{prep:?}");
        assert!(b.pc.lances().is_empty());
    }

    /// Un élément « refuser si absent » qui manque (`instances/Hikari/.minecraft`) : refus, rien ne bouge.
    #[tokio::test]
    async fn un_element_obligatoire_absent_est_refuse() {
        let b = banc().await;
        std::fs::remove_dir_all(b.ancien.join("instances").join("Hikari").join(".minecraft")).unwrap();
        assert!(b.preparer(true).await.unwrap().refus.unwrap().contains("Il manque"));
    }

    // ───────────── Arrêts et reprises ─────────────

    /// Fait le rangement JUSQU'À une étape, comme si Frogtend avait été fermé là : la note, et le disque dans l'état
    /// d'alors (copie faite, ancien retiré, installation posée…).
    async fn arreter_a(b: &Banc, etape: Etape) {
        let a = b.accord().await;
        let p = PathBuf::from(&a.dossier);
        let abri = dossier_installeurs(&b.racine, CLE).join(format!("{PREFIXE_ABRI}1"));
        let s = b.n.session().await.unwrap();
        let (_, prog) = b.n.programme_du_serveur(&b.profil, CLE).await.unwrap();
        let r = prog.rangement.clone().unwrap();
        let mut n = note_pour_test(CLE, Etape::Accord, &b.racine, &b.ancien);
        assert_eq!(PathBuf::from(&n.nouveau), p);
        n.sha256 = a.sha256.clone();
        n.taille = prog.taille;
        n.version = prog.version_installeur.clone();
        n.taille_installee = prog.taille_installee.unwrap_or(0);
        n.abri_octets = 0;
        n.garder = r.garder;
        n.exclure = r.exclure;
        if etape >= Etape::Installeur {
            let plan = Plan { racine: b.racine.clone(), dest: p.clone(), installeurs: dossier_installeurs(&b.racine, CLE), exe: dossier_installeurs(&b.racine, CLE).join(nom_installeur(&a.sha256)), deja: 0, libre: None };
            assert_eq!(b.n.recevoir_installeur(&s, CLE, &prog, &plan, &|_: &'static str, _: u64, _: u64| {}).await.unwrap(), None);
        }
        if etape >= Etape::Abri {
            let m = faire_abri(&b.racine, CLE, &b.ancien, &abri, &|_: &'static str, _: u64, _: u64| {}).unwrap();
            n.abri_octets = m.fichiers.iter().map(|e| e.taille).sum();
        }
        if etape >= Etape::Desinstalle {
            b.pc.retirer(&b.ancien);
        }
        if etape >= Etape::Installation {
            // L'installeur a posé le jeu, Frogtend fermé avant la preuve.
            b.pc.poser(&p, &dossier_installeurs(&b.racine, CLE).join("installation-1.log"));
        }
        if etape >= Etape::Restauration {
            let poses: BTreeSet<String> = lister(&p).unwrap().into_iter().map(|f| f.rel.to_ascii_lowercase()).collect();
            ecrire_json(&fichier_poses(&abri), &poses).unwrap();
            // À moitié restauré : la connexion seulement.
            std::fs::copy(abri.join("accounts.json"), p.join("accounts.json")).unwrap();
        }
        n.etape = etape;
        n.retrait_lance = etape >= Etape::Desinstallation;
        noter(&b.donnees, &n).unwrap();
    }

    /// Un arrêt à CHAQUE étape, puis « ▶ Finir le rangement » : rangé, rien de perdu, jamais deux désinstallations. Et
    /// pendant l'arrêt, l'état est « installation » : « ▶ Jouer » fermé, la carte dit « interrompu ».
    #[tokio::test]
    async fn un_arret_a_chaque_etape_se_reprend() {
        for etape in [Etape::Accord, Etape::Installeur, Etape::Abri, Etape::Desinstallation, Etape::Desinstalle, Etape::Installation, Etape::Restauration] {
            let b = banc().await;
            arreter_a(&b, etape).await;
            // Interface 3 : avant le retrait, rien n'a bougé — « ▶ Jouer » reste ouvert ; après, « installation ».
            if etape >= Etape::Desinstallation {
                assert_eq!(b.etat().await, EtatHikari::Installation, "{etape:?}");
                assert!(crate::serveurs_installation::installation_en_cours(&b.donnees, CLE));
            } else {
                assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()), "{etape:?}");
                assert!(!crate::serveurs_installation::installation_en_cours(&b.donnees, CLE));
            }
            let v = b.carte(true).await.rangement.unwrap();
            assert_eq!((v.etat, v.apres_retrait), ("interrompu", etape >= Etape::Desinstallation), "{etape:?}");
            assert!(matches!(b.ranger_avec(&AccordRangement::default()).await, Err(Erreur::Refus(m)) if m.contains("déjà commencé")));
            let r = b.finir().await.unwrap();
            assert_eq!(r.issue, "range", "{etape:?} : {r:?}");
            verifier_range(&b, &b.nouveau_dossier());
            assert!(!b.ancien.exists(), "{etape:?}");
            assert!(b.pc.desinstalleurs_lances() <= 1, "{etape:?}");
            assert_eq!(b.etat().await, EtatHikari::Pret(b.nouveau_dossier()), "{etape:?}");
            assert_eq!(note(&b.donnees, CLE).unwrap().etape, Etape::Fini);
            b.journal_propre();
        }
    }

    /// Le désinstalleur rend la main AVANT que la clé et le dossier disparaissent : la preuve est sondée, et attend.
    #[tokio::test]
    async fn un_desinstalleur_qui_rend_la_main_trop_tot_est_attendu() {
        let b = banc().await;
        b.pc.0.cle_apres.store(4, Ordering::SeqCst);
        assert_eq!(b.ranger().await.unwrap().issue, "range");
        verifier_range(&b, &b.nouveau_dossier());
    }

    /// Clé absente mais l'ancien dossier encore là (un fichier verrouillé) : ÉCHEC — interrompu, rien d'effacé par
    /// Frogtend ; « ↩ Remettre comme avant » ne peut pas réinstaller dans un dossier pas vide → la copie reste, dite.
    #[tokio::test]
    async fn un_dossier_qui_reste_est_un_echec_et_la_copie_reste() {
        let b = banc().await;
        *b.pc.0.laisser.lock().unwrap() = Some("instances/Hikari/.minecraft/screenshots/verrou.png".into());
        let r = b.ranger().await.unwrap();
        assert_eq!(r.issue, "interrompu", "{r:?}");
        assert!(r.raison.unwrap().contains("un fichier est peut-être encore ouvert"));
        let reste = b.ancien.join("instances").join("Hikari").join(".minecraft").join("screenshots").join("verrou.png");
        assert!(reste.is_file(), "jamais effacé par Frogtend");
        assert_eq!(b.pc.installeurs_lances(), 0, "rien d'installé sans preuve");
        let n = note(&b.donnees, CLE).unwrap();
        assert_eq!(n.etape, Etape::Desinstallation);
        assert_eq!(b.carte(true).await.rangement.unwrap().etat, "interrompu");
        // Remettre : l'ancien dossier n'est pas vide → raté, la copie reste et son dossier est dit.
        let r = b.remettre().await.unwrap();
        assert_eq!(r.issue, "remis_rate");
        let abri = PathBuf::from(r.abri.unwrap());
        assert_eq!(lire(&abri.join("accounts.json")), SECRET);
        assert!(reste.is_file());
        assert_eq!(b.n.dossier_abri(CLE), Some(abri.clone()));
        b.journal_propre();
    }

    /// Le désinstalleur sans effet (rien retiré) : rien n'a bougé, on joue comme avant ; B1 : la copie est GARDÉE.
    #[tokio::test]
    async fn un_desinstalleur_sans_effet_ne_retire_rien() {
        let b = banc().await;
        b.pc.0.sans_effet.store(true, Ordering::SeqCst);
        assert!(matches!(b.ranger().await, Err(Erreur::Refus(m)) if m.contains("rien n’a bougé")));
        ancien_intact(&b);
        let n = note(&b.donnees, CLE).unwrap();
        assert!(n.retrait_lance && n.etape == Etape::Abri && PathBuf::from(&n.abri).is_dir());
        assert_eq!(b.pc.installeurs_lances(), 0);
        assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()));
    }

    /// Le désinstalleur absent de l'ancien dossier : rien n'est lancé, rien ne bouge.
    #[tokio::test]
    async fn un_desinstalleur_absent_n_est_jamais_lance() {
        let b = banc().await;
        std::fs::remove_file(b.ancien.join("unins000.exe")).unwrap();
        assert!(matches!(b.ranger().await, Err(Erreur::Refus(m)) if m.contains("ne se retrouve pas")));
        assert!(b.pc.lances().is_empty());
        assert_eq!(lire(&b.ancien.join("accounts.json")), SECRET);
        assert!(note(&b.donnees, CLE).is_none());
    }

    /// La copie ABÎMÉE au dernier relevé : refus AVANT unins000, l'original intact.
    #[tokio::test]
    async fn une_copie_abimee_est_refusee_avant_le_retrait() {
        let b = banc().await;
        arreter_a(&b, Etape::Abri).await;
        let abri = PathBuf::from(note(&b.donnees, CLE).unwrap().abri);
        // Même taille, autre contenu : seule l'empreinte le voit.
        std::fs::write(abri.join("instances").join("Hikari").join(".minecraft").join("saves").join("Mon monde").join("level.dat"), b"LE MONDE").unwrap();
        assert!(matches!(b.finir().await, Err(Erreur::Refus(m)) if m.contains("abîmée")));
        assert_eq!(b.pc.desinstalleurs_lances(), 0, "jamais de retrait sur une copie abîmée");
        ancien_intact(&b);
    }

    /// Un fichier de l'ancien dossier modifié APRÈS la copie (une partie jouée entre-temps) : la copie est refaite, et
    /// c'est la NOUVELLE version qui est remise.
    #[tokio::test]
    async fn un_fichier_modifie_apres_la_copie_fait_refaire_la_copie() {
        let b = banc().await;
        arreter_a(&b, Etape::Abri).await;
        std::fs::write(b.ancien.join("instances").join("Hikari").join(".minecraft").join("options.txt"), b"options changees ensuite").unwrap();
        assert_eq!(b.finir().await.unwrap().issue, "range");
        assert_eq!(lire(&b.nouveau_dossier().join("instances").join("Hikari").join(".minecraft").join("options.txt")), b"options changees ensuite");
        assert!(b.journal().contains("copie à refaire"));
    }

    /// L'installation ratée APRÈS le retrait : interrompu ; « ↩ Remettre comme avant » réinstalle dans l'ANCIEN dossier
    /// (vide) et y remet les affaires.
    #[tokio::test]
    async fn une_installation_ratee_se_remet_comme_avant() {
        let b = banc().await;
        b.pc.0.installeur_rate.store(true, Ordering::SeqCst);
        let r = b.ranger().await.unwrap();
        assert_eq!(r.issue, "interrompu", "{r:?}");
        assert!(!b.ancien.exists());
        assert_eq!(b.etat().await, EtatHikari::Installation, "« ▶ Jouer » fermé");
        b.pc.0.installeur_rate.store(false, Ordering::SeqCst);
        let r = b.remettre().await.unwrap();
        assert_eq!(r.issue, "remis", "{r:?}");
        verifier_range(&b, &b.ancien);
        assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()));
        assert!(!b.nouveau_dossier().join("accounts.json").exists());
        let n = note(&b.donnees, CLE).unwrap();
        assert!(n.retour && n.etape == Etape::Fini && PathBuf::from(&n.abri).is_dir(), "la copie gardée jusqu'à une partie réussie");
        b.journal_propre();
    }

    /// Remettre avant le retrait : rien n'avait bougé — la copie de Frogtend est retirée, l'original intact.
    #[tokio::test]
    async fn remettre_avant_le_retrait_abandonne_sans_rien_perdre() {
        let b = banc().await;
        arreter_a(&b, Etape::Abri).await;
        assert_eq!(b.remettre().await.unwrap().issue, "remis");
        ancien_intact(&b);
        assert!(note(&b.donnees, CLE).is_none());
        assert_eq!(b.pc.lances().len(), 0);
        assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()));
    }

    // ───────────── La restauration ─────────────

    #[test]
    fn la_restauration_saute_l_exclu_laisse_un_conflit_et_se_relance_sans_dommage() {
        let d = tempfile::tempdir().unwrap();
        let ancien = ancienne(d.path());
        let abri = dossier_installeurs(d.path(), CLE).join("abri-1");
        let m = faire_abri(d.path(), CLE, &ancien, &abri, &|_: &'static str, _: u64, _: u64| {}).unwrap();
        let cible = d.path().join("neuf");
        let fp = FauxPc::default();
        fp.poser(&cible, &d.path().join("j.log"));
        // Un fichier que l'installeur n'a PAS posé, déjà là et différent : jamais écrasé.
        let conflit = cible.join("java").join("bin").join("javaw.exe");
        std::fs::create_dir_all(conflit.parent().unwrap()).unwrap();
        std::fs::write(&conflit, b"autre java").unwrap();
        let poses: BTreeSet<String> = ["instances/hikari/.minecraft/options.txt", "instances/hikari/instance.cfg", "prismlauncher.cfg"].into_iter().map(String::from).collect();
        let r = crate::serveurs::lire_recette(crate::serveurs::RECETTE_SIMULEE_MINECRAFT.as_bytes(), CLE);
        let crate::serveurs::RecetteLue::Programme(p) = r else { panic!() };
        let rr = p.rangement.unwrap();
        let rien = |_: &'static str, _: u64, _: u64| {};
        let b1 = restaurer(&abri, &cible, &m, &rr.garder, &rr.exclure, &poses, &rien).unwrap();
        assert_eq!(b1.conflits, 1);
        assert_eq!(lire(&conflit), b"autre java", "le conflit est laissé");
        assert_eq!(lire(&cible.join("instances").join("Hikari").join(".minecraft").join("options.txt")), b"mes options a moi", "posé par l'installeur : remplacé");
        assert!(!cible.join("instances").join("Hikari").join(".minecraft").join("hikari-lanceur.jar").exists(), "exclu");
        assert_eq!(lire(&cible.join("instances").join("Hikari").join("instance.cfg")), b"InstanceType=OneSix\n");
        assert_eq!(lire(&cible.join("accounts.json")), SECRET);
        // Relancée : rien de recopié, rien de changé, le même conflit.
        let avant: Vec<(String, Vec<u8>)> = lister(&cible).unwrap().into_iter().map(|f| (f.rel.clone(), lire(&sous_chemin(&cible, &f.rel)))).collect();
        let b2 = restaurer(&abri, &cible, &m, &rr.garder, &rr.exclure, &poses, &rien).unwrap();
        assert_eq!((b2.copies, b2.conflits, b2.deja), (0, 1, b1.copies + b1.deja));
        let apres: Vec<(String, Vec<u8>)> = lister(&cible).unwrap().into_iter().map(|f| (f.rel.clone(), lire(&sous_chemin(&cible, &f.rel)))).collect();
        assert_eq!(avant, apres);
        // Aucun fichier provisoire laissé.
        assert!(apres.iter().all(|(r, _)| !r.ends_with(".frogtend-copie")));
    }

    #[test]
    fn la_copie_refuse_un_lien_et_ne_garde_jamais_instance_cfg() {
        let d = tempfile::tempdir().unwrap();
        let ancien = ancienne(d.path());
        let l = lister(&ancien).unwrap();
        assert!(l.iter().all(|f| !est_instance_cfg(&f.rel)) && l.iter().any(|f| f.rel == "accounts.json"));
        assert!(est_instance_cfg("INSTANCES/hikari/Instance.CFG"));
        // Une copie qui échoue ne laisse rien.
        let abri = dossier_installeurs(d.path(), CLE).join("abri-2");
        std::fs::create_dir_all(&abri).unwrap();
        assert_eq!(faire_abri(d.path(), CLE, &ancien, &abri, &|_: &'static str, _: u64, _: u64| {}).unwrap_err(), "copie déjà là");
        assert!(!provisoire(&abri).exists());
        // I5 : une copie hors du dossier des installeurs de Frogtend n'est jamais faite ni retirée.
        assert_eq!(faire_abri(d.path(), CLE, &ancien, &d.path().join("abri-3"), &|_: &'static str, _: u64, _: u64| {}).unwrap_err(), "hors du dossier de Frogtend");
    }

    // ───────────── Les fonctions pures ─────────────

    #[test]
    fn la_preuve_de_la_desinstallation_exige_la_cle_absente_et_le_dossier_disparu() {
        let d = tempfile::tempdir().unwrap();
        let ancien = d.path().join("ancien");
        let vu = |nom: &str| ProcessusVu { pid: 9, parent: None, depart: 1, nom: nom.into(), programme: None };
        let calme = vec![vu("explorer.exe")];
        assert!(desinstallation_prouvee(Some(false), &ancien, &calme));
        assert!(desinstallation_prouvee(Some(false), &ancien, &[]), "un relevé vide : aucun désinstalleur vu, la clé et le dossier décident");
        assert!(!desinstallation_prouvee(Some(true), &ancien, &calme), "la clé encore là");
        assert!(!desinstallation_prouvee(None, &ancien, &calme), "le registre muet");
        assert!(!desinstallation_prouvee(Some(false), &ancien, &[vu("_iu14D2N.tmp")]), "la copie temporaire du désinstalleur vit");
        assert!(!desinstallation_prouvee(Some(false), &ancien, &[vu("UNINS000.EXE")]));
        std::fs::create_dir_all(&ancien).unwrap();
        assert!(!desinstallation_prouvee(Some(false), &ancien, &calme), "un dossier encore là (même vide) : pas prouvé");
        let mut n = 0;
        assert!(sonder(|| { n += 1; n >= 3 }, Duration::from_secs(5), Duration::from_millis(1)));
        assert!(!sonder(|| false, Duration::from_millis(20), Duration::from_millis(2)));
        assert_eq!(parametres_desinstallation(Path::new(r"D:\Jeux\Installeurs Frogtend\serveurs\minecraft-hikari\d.log")).unwrap(), r#"/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG="D:\Jeux\Installeurs Frogtend\serveurs\minecraft-hikari\d.log""#);
        assert!(parametres_desinstallation(Path::new("D:\\a\"b.log")).is_err());
        let avant = ARGUMENTS_DESINSTALLATION;
        assert!(crate::serveurs::arguments_desinstallation_surs(avant));
    }

    #[test]
    fn dans_garder_et_exclu() {
        let g = vec![ElementGarde { chemin: "accounts.json".into(), dossier: false, secret: true, refuser_si_absent: false }, ElementGarde { chemin: "instances/Hikari/.minecraft".into(), dossier: true, secret: false, refuser_si_absent: true }];
        assert!(dans_garder("accounts.json", &g) && dans_garder("ACCOUNTS.JSON", &g));
        assert!(dans_garder("instances/Hikari/.minecraft/saves/a", &g));
        assert!(!dans_garder("instances/Hikari/.minecraftX/a", &g) && !dans_garder("instances/Hikari/instance.cfg", &g) && !dans_garder("accounts.json.bak", &g));
        let x = vec!["instances/Hikari/.minecraft/hikari-lanceur.jar".to_string()];
        assert!(exclu("instances/Hikari/.minecraft/hikari-lanceur.jar", &x) && exclu("instances/Hikari/instance.cfg", &[]));
        assert!(!exclu("instances/Hikari/.minecraft/options.txt", &x));
    }

    #[test]
    fn hors_des_emplacements_et_vue_de_la_carte() {
        let emp = Emplacements { defaut: vec![r"D:\Jeux".into()], ..Default::default() };
        assert!(!hors_des_emplacements(Path::new(r"D:\Jeux\serveurs\minecraft-hikari"), &emp));
        assert!(!hors_des_emplacements(Path::new(r"d:\jeux"), &emp));
        assert!(hors_des_emplacements(Path::new(r"D:\Firehouse\Minecraft"), &emp));
        assert!(hors_des_emplacements(Path::new(r"D:\Jeux2\x"), &emp));
        let mut n = note_pour_test(CLE, Etape::Abri, Path::new(r"D:\Jeux"), Path::new(r"D:\Ailleurs\Hikari"));
        assert_eq!(vue(&n, true), VueRangement { etat: "en_cours", apres_retrait: false, abri_octets: 5, abri_effacable: false, deplace: true, hors_garde: 0 });
        assert_eq!(vue(&n, false).etat, "interrompu");
        n.etape = Etape::Desinstallation;
        assert!(vue(&n, false).apres_retrait);
        n.etape = Etape::Fini;
        assert_eq!(vue(&n, false), VueRangement { etat: "fini", apres_retrait: true, abri_octets: 5, abri_effacable: false, deplace: true, hors_garde: 0 });
        n.partie_reussie = true;
        assert!(vue(&n, false).abri_effacable);
    }

    /// Une note abîmée ou trop grosse : aucun rangement connu, rien ne bloque, rien n'est effacé ; une partie réussie
    /// ne marque qu'un rangement FINI.
    #[test]
    fn une_note_abimee_ou_trop_grosse_ne_bloque_rien() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join(FICHIER_RANGEMENTS);
        std::fs::write(&f, b"{pas du json").unwrap();
        assert!(notes(d.path()).is_empty() && !rangement_en_cours(d.path(), CLE));
        std::fs::write(&f, vec![b' '; 300 * 1024]).unwrap();
        assert!(notes(d.path()).is_empty());
        assert!(f.is_file(), "jamais effacée");
        let emp = d.path().join("Jeux");
        let ancien = d.path().join("Ailleurs");
        let ecrire = |n: &NoteRangement, sous: &str| std::fs::write(&f, serde_json::to_vec(&BTreeMap::from([(sous.to_string(), n.clone())])).unwrap()).unwrap();
        // Une note rangée sous une autre clé que la sienne : ignorée.
        ecrire(&note_pour_test("palworld", Etape::Restauration, &emp, &ancien), CLE);
        assert!(!rangement_en_cours(d.path(), CLE));
        // Une partie réussie sur un rangement pas fini : rien.
        let bonne = note_pour_test(CLE, Etape::Restauration, &emp, &ancien);
        ecrire(&bonne, CLE);
        assert!(rangement_en_cours(d.path(), CLE));
        // I5 : une note retouchée (copie hors du dossier de Frogtend, nouveau dossier ailleurs, ancien relatif, mauvais
        // désinstalleur) est ignorée.
        for (quoi, f2) in [
            ("copie ailleurs", Box::new(|n: &mut NoteRangement| n.abri = r"C:\Windows\abri-1".into()) as Box<dyn Fn(&mut NoteRangement)>),
            ("copie mal nommée", Box::new(|n: &mut NoteRangement| n.abri = n.abri.replace("abri-1", "abri-x"))),
            ("nouveau ailleurs", Box::new(|n: &mut NoteRangement| n.nouveau = r"D:\Autre".into())),
            ("ancien relatif", Box::new(|n: &mut NoteRangement| n.ancien = r"Ailleurs\Hikari".into())),
            ("ancien réseau", Box::new(|n: &mut NoteRangement| n.ancien = r"\\serveur\partage\Hikari".into())),
            ("désinstalleur", Box::new(|n: &mut NoteRangement| n.desinstalleur = r"..\setup.exe".into())),
            ("relatif douteux", Box::new(|n: &mut NoteRangement| n.relatif = "../x".into())),
        ] {
            let mut x = bonne.clone();
            f2(&mut x);
            assert!(!note_valide(&x), "{quoi}");
            ecrire(&x, CLE);
            assert!(!rangement_en_cours(d.path(), CLE), "{quoi}");
        }
        ecrire(&bonne, CLE);
        noter_partie_reussie(d.path(), CLE);
        assert!(!note(d.path(), CLE).unwrap().partie_reussie);
    }

    /// Le code du rangement ne prend JAMAIS les droits administrateur, ni un shell, ni ne tue (hors tests).
    #[test]
    fn le_code_du_rangement_ne_passe_jamais_par_runas_ni_par_un_shell() {
        let source = include_str!("serveurs_rangement.rs");
        let code: String = source.split("#[cfg(test)]").next().unwrap().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        for interdit in ["runas", "ShellExecute", "powershell", "\"cmd\"", "executer_et_attendre", ".kill(", "executer_eleve", "serde_json::from_slice::<Value>", "read_to_string"] {
            assert!(!code.contains(interdit), "« {interdit} » dans le code du rangement");
        }
    }

    /// Mode simulé : la progression est jouée, RIEN n'est copié, retiré ni installé.
    #[tokio::test]
    async fn le_mode_simule_ne_touche_a_rien() {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let n = Noyau::nouveau(&donnees, Box::new(CoffreMemoire::default())).unwrap();
        let profil = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&profil, None, &Connexion { adresse: "http://127.0.0.1:9".into(), simule: true }).await.unwrap();
        n.serveurs().await.unwrap();
        let racine = d.path().join("Mes Jeux PC");
        std::fs::create_dir_all(&racine).unwrap();
        let emp = Emplacements { defaut: vec![racine.display().to_string()], ..Default::default() };
        let ancien = ancienne(d.path());
        let pc = FauxPc::default();
        pc.0.registre.lock().unwrap().insert(cle_is1(), format!("{}\\", ancien.display()));
        let prep = n.serveur_preparer_rangement(&profil, CLE, &emp, &pc, true).await.unwrap();
        assert_eq!(prep.refus, None, "la recette simulée (réelle du soir) sait ranger");
        let a = AccordRangement { ancien: prep.ancien, dossier: prep.dossier, sha256: prep.sha256 };
        let b = n.serveur_ranger_minecraft(&profil, CLE, &a, &emp, pc.clone(), false, true, &|_: &'static str, _: u64, _: u64| {}).await.unwrap();
        assert_eq!(b.issue, "simule");
        assert!(pc.lances().is_empty() && note(&donnees, CLE).is_none());
        assert!(std::fs::read_dir(&racine).unwrap().next().is_none());
        assert_eq!(lire(&ancien.join("accounts.json")), SECRET);
    }

    /// Une partie réussie (Java vu `JAVA_VU_S`) est ce qui rend la copie effaçable.
    #[test]
    fn une_partie_reussie_c_est_java_vu() {
        let mut r = crate::serveurs_minecraft::RegleFin::default();
        assert!(r.tour(true, true, 0) && !r.java_vu());
        assert!(r.tour(true, true, crate::serveurs_minecraft::JAVA_VU_S));
        assert!(r.java_vu());
    }

    // ───────────── Corrections des relectures (02/12) : B1, B2, B3 et mineurs ─────────────

    fn compte(j: &str, motif: &str) -> usize {
        j.lines().filter(|l| l.contains(motif)).count()
    }

    /// B1 : un désinstalleur TOUJOURS vivant après le plafond — la copie reste intacte (jamais effacée, jamais refaite),
    /// pour « Finir » comme pour « Remettre ».
    #[tokio::test]
    async fn b1_un_desinstalleur_toujours_vivant_garde_la_copie() {
        let b = banc().await;
        b.pc.0.sans_effet.store(true, Ordering::SeqCst);
        b.pc.0.releve.lock().unwrap().push(ProcessusVu { pid: 99, parent: None, depart: 1, nom: "unins000.exe".into(), programme: Some(b.ancien.join("unins000.exe")) });
        assert_eq!(b.ranger().await.unwrap().issue, "interrompu");
        let n = note(&b.donnees, CLE).unwrap();
        assert!(n.retrait_lance && n.etape == Etape::Desinstallation);
        let abri = PathBuf::from(&n.abri);
        let manifeste = lire(&fichier_manifeste(&abri));
        assert_eq!(b.finir().await.unwrap().issue, "interrompu");
        assert_eq!(b.remettre().await.unwrap().issue, "remis_rate");
        assert_eq!(lire(&abri.join("accounts.json")), SECRET, "copie intacte");
        assert_eq!(lire(&fichier_manifeste(&abri)), manifeste);
        assert_eq!(compte(&b.journal(), "copie de sécurité faite"), 1, "jamais refaite");
        assert_eq!(b.pc.installeurs_lances(), 0);
    }

    /// B1 : un dossier À MOITIÉ vidé qui garde la clé et le désinstalleur (l'ancienne détection le croyait intact et
    /// effaçait la copie) — la copie reste intacte, jamais refaite.
    #[tokio::test]
    async fn b1_un_dossier_a_moitie_vide_garde_la_copie() {
        let b = banc().await;
        b.pc.0.moitie.store(true, Ordering::SeqCst);
        assert_eq!(b.ranger().await.unwrap().issue, "interrompu");
        assert!(!b.ancien.join("assets").exists() && b.ancien.join("unins000.exe").is_file());
        let n = note(&b.donnees, CLE).unwrap();
        let abri = PathBuf::from(&n.abri);
        let manifeste = lire(&fichier_manifeste(&abri));
        assert_eq!(b.finir().await.unwrap().issue, "interrompu");
        assert!(abri.is_dir() && lire(&abri.join("assets").join("indexes").join("26.json")) == b"{}", "copie intacte");
        assert_eq!(lire(&fichier_manifeste(&abri)), manifeste);
        assert_eq!(compte(&b.journal(), "copie de sécurité faite"), 1, "jamais refaite");
        assert_eq!(b.etat().await, EtatHikari::Installation, "« ▶ Jouer » fermé après le retrait");
    }

    /// B2 : à la reprise, l'installeur EFFACÉ est reçu de nouveau AVANT le retrait (il est là quand le désinstalleur part).
    #[tokio::test]
    async fn b2_l_installeur_efface_est_recu_avant_le_retrait() {
        let b = banc().await;
        arreter_a(&b, Etape::Abri).await;
        let n = note(&b.donnees, CLE).unwrap();
        let exe = dossier_installeurs(&b.racine, CLE).join(nom_installeur(&n.sha256));
        std::fs::remove_file(&exe).unwrap();
        *b.pc.0.exe_attendu.lock().unwrap() = Some(exe.clone());
        assert_eq!(b.finir().await.unwrap().issue, "range");
        assert_eq!(b.pc.desinstalleurs_lances(), 1);
        verifier_range(&b, &b.nouveau_dossier());
    }

    /// B2 : la recette du moment sert un AUTRE installeur que celui accepté — rien n'est retiré, l'accord est à redemander.
    #[tokio::test]
    async fn b2_un_autre_installeur_dans_la_recette_ne_retire_rien() {
        let b = banc().await;
        arreter_a(&b, Etape::Abri).await;
        let ds = b.n.session().await.unwrap().dossier.clone();
        let mut l = b.n.liste_vue(&ds);
        for x in &mut l {
            if let Some(p) = &mut x.programme {
                p.sha256 = "cd".repeat(32);
            }
        }
        crate::serveurs::poser_liste_pour_test(&ds, l);
        assert_eq!(b.finir().await.unwrap().issue, "nouvel_installeur");
        assert_eq!(b.pc.desinstalleurs_lances(), 0);
        ancien_intact(&b);
    }

    /// B2 : après le retrait, hors ligne, l'installeur ACCEPTÉ déjà là s'installe sans rien demander à Firehouse.
    #[tokio::test]
    async fn b2_hors_ligne_apres_le_retrait_l_installeur_deja_la_s_installe() {
        let b = banc().await;
        arreter_a(&b, Etape::Desinstalle).await;
        // Firehouse injoignable : le profil rouvert vers une adresse morte (la liste en cache reste).
        b.n.ouvrir(&b.profil, None, &Connexion { adresse: "http://127.0.0.1:9".into(), simule: false }).await.unwrap();
        let r = b.finir().await.unwrap();
        assert_eq!(r.issue, "range", "{r:?}");
        verifier_range(&b, &b.nouveau_dossier());
    }

    /// B3 : « ↩ Remettre » après une installation réussie dans le NOUVEAU dossier est refusé (« Finir » remet les
    /// affaires) ; le retour arrière n'est jamais noté ; « Finir » range ensuite.
    #[tokio::test]
    async fn b3_remettre_apres_l_installation_au_nouveau_dossier_est_refuse() {
        for etape in [Etape::Installation, Etape::Restauration] {
            let b = banc().await;
            arreter_a(&b, etape).await;
            assert_eq!(b.remettre().await.unwrap_err(), Erreur::Refus(MESSAGE_DEJA_REINSTALLE.into()), "{etape:?}");
            assert!(!note(&b.donnees, CLE).unwrap().retour);
            assert!(!b.ancien.exists(), "rien d'écrit dans l'ancien dossier");
            assert_eq!(b.finir().await.unwrap().issue, "range", "{etape:?}");
            verifier_range(&b, &b.nouveau_dossier());
        }
    }

    /// B3 : un retour arrière noté alors que le jeu est réinstallé au NOUVEAU dossier : « Finir » repasse en rangement
    /// (jamais rien d'écrit dans l'ancien dossier sans installation prouvée là).
    #[tokio::test]
    async fn b3_un_retour_note_avec_le_jeu_au_nouveau_dossier_se_finit_en_rangement() {
        let b = banc().await;
        arreter_a(&b, Etape::Restauration).await;
        let mut n = note(&b.donnees, CLE).unwrap();
        n.retour = true;
        noter(&b.donnees, &n).unwrap();
        assert_eq!(b.finir().await.unwrap().issue, "range");
        assert!(!note(&b.donnees, CLE).unwrap().retour);
        verifier_range(&b, &b.nouveau_dossier());
        assert!(!b.ancien.exists());
    }

    /// Mineur : Frogtend coupé entre le renommage de la copie et sa note — la copie est ACCEPTÉE (manifeste là) et
    /// vérifiée, jamais refaite.
    #[tokio::test]
    async fn une_copie_renommee_avant_sa_note_est_acceptee() {
        let b = banc().await;
        arreter_a(&b, Etape::Installeur).await;
        let n = note(&b.donnees, CLE).unwrap();
        let abri = PathBuf::from(&n.abri);
        faire_abri(&b.racine, CLE, &b.ancien, &abri, &|_: &'static str, _: u64, _: u64| {}).unwrap();
        let date = std::fs::metadata(fichier_manifeste(&abri)).unwrap().modified().unwrap();
        assert_eq!(b.finir().await.unwrap().issue, "range");
        assert_eq!(std::fs::metadata(fichier_manifeste(&abri)).unwrap().modified().unwrap(), date, "copie acceptée, jamais refaite");
        verifier_range(&b, &b.nouveau_dossier());
    }

    /// Une note présente alors que l'interrupteur est fermé : « Finir » reste une sortie (sinon « ▶ Jouer » serait
    /// bloqué pour toujours) et la carte la montre ; « 📦 Ranger » reste caché.
    #[tokio::test]
    async fn une_note_garde_ses_sorties_interrupteur_ferme() {
        let b = banc().await;
        arreter_a(&b, Etape::Desinstalle).await;
        let c = b.carte(false).await;
        assert!(!c.hors_frogtend && c.rangement.unwrap().etat == "interrompu");
        let r = b.n.serveur_finir_rangement(&b.profil, CLE, b.pc.clone(), false, false, &|_: &'static str, _: u64, _: u64| {}).await.unwrap();
        assert_eq!(r.issue, "range");
        assert!(matches!(b.preparer(false).await, Err(Erreur::Refus(m)) if m == PAS_DISPONIBLE));
    }

    #[test]
    fn un_desinstalleur_vivant_est_celui_de_l_ancien_dossier_ou_du_dossier_temporaire() {
        let temp = std::env::temp_dir();
        let ancien = Path::new(r"D:\Ailleurs\Hikari");
        let vu = |nom: &str, programme: Option<PathBuf>| vec![ProcessusVu { pid: 1, parent: None, depart: 1, nom: nom.into(), programme }];
        assert!(desinstalleur_vivant(&vu("unins000.exe", Some(ancien.join("unins000.exe"))), ancien));
        assert!(desinstalleur_vivant(&vu("unins000.exe", Some(temp.join("x").join("unins000.exe"))), ancien));
        assert!(!desinstalleur_vivant(&vu("unins000.exe", Some(PathBuf::from(r"C:\Program Files\Autre\unins000.exe"))), ancien), "le désinstalleur d'un AUTRE programme");
        assert!(desinstalleur_vivant(&vu("unins000.exe", None), ancien), "chemin illisible : prudence");
        assert!(desinstalleur_vivant(&vu("_iu14D2N.tmp", Some(temp.join("_iu14D2N.tmp"))), ancien));
        assert!(!desinstalleur_vivant(&vu("_iu14D2N.tmp", Some(PathBuf::from(r"C:\Jeux\_iu14D2N.tmp"))), ancien));
        assert!(desinstalleur_vivant(&vu("_IU14D2N.TMP", None), ancien));
        assert!(!desinstalleur_vivant(&vu("explorer.exe", None), ancien));
    }

    #[test]
    fn remplacer_n_ecrase_jamais_un_provisoire_existant() {
        let d = tempfile::tempdir().unwrap();
        let (source, cible) = (d.path().join("source.txt"), d.path().join("cible.txt"));
        std::fs::write(&source, b"nouveau").unwrap();
        std::fs::write(&cible, b"ancien").unwrap();
        let a_moi = d.path().join("cible.txt.frogtend-copie");
        std::fs::write(&a_moi, b"a moi").unwrap();
        remplacer(&source, &cible, &sha(b"nouveau")).unwrap();
        assert_eq!(lire(&cible), b"nouveau");
        assert_eq!(lire(&a_moi), b"a moi", "jamais écrasé");
        assert!(!d.path().join("cible.txt.frogtend-copie-1").exists(), "le provisoire renommé, rien laissé");
    }

    /// Interface 5 : la fermeture est refusée pendant un rangement tenu APRÈS le retrait, ou un installeur de SV6 qui
    /// tourne ; avant le retrait, on peut fermer.
    #[test]
    fn la_fermeture_est_bloquee_seulement_apres_le_retrait() {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (emp, ancien) = (d.path().join("Jeux"), d.path().join("Ancien"));
        let id = crate::serveurs::id_partie_serveur(CLE);
        poser_note_pour_test(&donnees, &note_pour_test(CLE, Etape::Abri, &emp, &ancien));
        let garde = crate::partie::InstallationEnCours::prendre(&donnees, id).unwrap();
        assert_eq!(fermeture_bloquee(&donnees), None, "avant le retrait : on peut fermer");
        poser_note_pour_test(&donnees, &note_pour_test(CLE, Etape::Desinstallation, &emp, &ancien));
        assert_eq!(fermeture_bloquee(&donnees).as_deref(), Some("Minecraft Hikari est à moitié rangé : laisse-le finir."));
        drop(garde);
        assert_eq!(fermeture_bloquee(&donnees), None, "rien de tenu par ce Frogtend");
        oublier(&donnees, CLE);
        let en_cours = crate::serveurs_installation::EnCours {
            cle: CLE.into(),
            emplacement: String::new(),
            dossier: String::new(),
            installeur: String::new(),
            journal: String::new(),
            sha256: String::new(),
            taille: 0,
            version: String::new(),
            appid: String::new(),
            programme: String::new(),
            date: String::new(),
        };
        ecrire_carte(&donnees.join(crate::serveurs_installation::FICHIER_EN_COURS), &BTreeMap::from([(CLE.to_string(), en_cours)])).unwrap();
        let _g = crate::partie::InstallationEnCours::prendre(&donnees, id).unwrap();
        // I-b : pendant l'installeur de SV6, la fermeture reste permise (« Fermer quand même », comme en 0.239.0).
        assert_eq!(fermeture_bloquee(&donnees), None);
    }

    /// I-a : interrupteur fermé, « Finir » refuse une note d'AVANT le retrait — même revenue à `Abri` après un retrait
    /// lancé — et ne lance JAMAIS le désinstalleur ; « Remettre » reste la sortie.
    #[tokio::test]
    async fn interrupteur_ferme_finir_ne_relance_jamais_le_retrait() {
        for retrait_lance in [false, true] {
            let b = banc().await;
            arreter_a(&b, Etape::Abri).await;
            let mut n = note(&b.donnees, CLE).unwrap();
            n.retrait_lance = retrait_lance;
            noter(&b.donnees, &n).unwrap();
            let r = b.n.serveur_finir_rangement(&b.profil, CLE, b.pc.clone(), false, false, &|_: &'static str, _: u64, _: u64| {}).await;
            assert!(matches!(r, Err(Erreur::Refus(m)) if m == PAS_DISPONIBLE), "retrait_lance {retrait_lance}");
            assert_eq!(b.pc.desinstalleurs_lances(), 0);
            ancien_intact(&b);
            let r = b.n.serveur_remettre_rangement(&b.profil, CLE, b.pc.clone(), false, false, &|_: &'static str, _: u64, _: u64| {}).await.unwrap();
            assert_eq!(r.issue, "remis");
            assert_eq!(b.etat().await, EtatHikari::Pret(b.ancien.clone()));
        }
    }

    #[test]
    fn la_duree_et_la_place_inconnue() {
        assert_eq!(duree_estimee(1835 * 1024 * 1024, 30 * 1024 * 1024), 7);
        assert_eq!(duree_estimee(0, 0), 4);
        if let Some(l) = ('M'..='Z').rev().find(|l| !Path::new(&format!("{l}:\\")).exists()) {
            let m = manque_de_place(Path::new(&format!(r"{l}:\Jeux")), 1).unwrap();
            assert!(m.contains("ne peut pas lire la place libre"), "{m}");
        }
        assert_eq!(manque_de_place(&std::env::temp_dir(), 1), None);
        assert!(manque_de_place(&std::env::temp_dir(), u64::MAX).unwrap().starts_with("Pas assez de place sur "));
    }
}
