//! ZR1-d et ZR1-e (✅ Seb 18/12) : les OPTIONS DE LANCEMENT d'un jeu PC (« -nomovies », « -dx11 »…).
//!
//! Décisions de Seb (18/12), non négociables :
//! - les options valent POUR LE PC (pas par personne) : elles sont rangées dans les données de Frogtend du PC
//!   (`options-lancement.json`, à côté de `jeux.db`), jamais dans le dossier d'un profil ; l'AUTEUR (le profil) est noté ;
//! - le zéro réglage garde un MODE AVANCÉ, allumé par chacun dans SON profil (éteint d'office) : sans lui, on ne peut
//!   pas AJOUTER d'option ; RETIRER est permis à tous (rien de caché ni de verrouillé) ;
//! - rien de ce qu'une personne tape ne remonte jamais à Firehouse : ce fichier n'est lu que par ce module (ni la
//!   sauvegarde chez Firehouse, ni les retours de pose ne le lisent), et le journal n'en dit que des nombres.
//!
//! Sûreté : une option est un JETON de 1 à 64 caractères parmi `[A-Za-z0-9-_=.:+/]` (aucune espace, guillemet, saut de
//! ligne, `%`, `&`, `|`, `^`, `<`, `>`), 8 au plus par jeu. La règle est vérifiée à l'ajout ET relue à CHAQUE lancement,
//! depuis le fichier (jamais une chaîne reçue de l'interface au moment de jouer) : une option invalide, ou un fichier
//! abîmé, est IGNORÉE et SIGNALÉE (jamais de lancement avec une option douteuse).
//!
//! Où elles s'appliquent : APRÈS les arguments existants, seulement sur deux voies — un programme `.exe` du jeu lancé
//! directement par Frogtend (`demarrer`, chaque option un argument), et la tâche directe d'un jeu GOG
//! (`goggame-<id>.info`, ligne brute `raw_arg` : les jetons validés, séparés par une espace). JAMAIS sur un lanceur
//! `cmd.exe /C <.bat|.cmd>` ni `explorer.exe <.lnk>`, jamais sur un émulateur, jamais par Steam, Epic, Ubisoft, Amazon,
//! Xbox, Battle.net ni le secours GOG Galaxy / registre.

use crate::erreurs::{Erreur, Resultat};
use crate::installation::Lanceur;
use crate::jeux_pc::{Installation, JeuPc};
use crate::noyau::Noyau;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Le fichier des options, dans les données de Frogtend du PC.
pub const FICHIER: &str = "options-lancement.json";
/// Au plus ce nombre d'options par jeu.
pub const OPTIONS_MAX: usize = 8;
/// Une option fait au plus ce nombre de caractères.
pub const LONGUEUR_MAX: usize = 64;
/// Un fichier plus gros n'est pas le nôtre (8 options de 64 caractères par jeu, même pour des milliers de jeux, restent
/// bien en dessous) : il est tenu pour abîmé, jamais lu en entier.
const TAILLE_MAX_FICHIER: u64 = 4 * 1024 * 1024;
/// L'auteur d'une option posée par Frogtend lui-même (ZR1-f).
pub const AUTEUR_FROGTEND: &str = "frogtend";

/// Les avis rendus au lancement (passés par le rappel `avis` de `Noyau::jouer`), envoyés tels quels à l'interface qui
/// les dit en une phrase courte (revue UI 18/12 : un long toast recouvert par le jeu ne se lit pas) : des mots fixes.
/// Option(s) du jeu écartée(s) (pas sûre(s), doublon, au-delà de 8).
pub const AVIS_IGNOREES: &str = "options_ignorees";
/// Options du jeu que la voie de lancement ne peut pas recevoir (boutique, secours GOG, lanceur hors du jeu…).
pub const AVIS_NON_APPLIQUEES: &str = "options_non_appliquees";
/// Le jeu était déjà ouvert (rattrapage) : ses options serviront la prochaine fois.
pub const AVIS_DEJA_LANCEE: &str = "options_deja_lancee";
/// Le fichier des options du PC est abîmé : dit UNE fois par session (jamais à chaque partie de chaque jeu).
pub const AVIS_FICHIER_ABIME: &str = "options_fichier_abime";

/// Ce mot est-il un avis des options de lancement ?
pub fn est_avis(v: &str) -> bool {
    matches!(v, AVIS_IGNOREES | AVIS_NON_APPLIQUEES | AVIS_DEJA_LANCEE | AVIS_FICHIER_ABIME)
}

/// Les dossiers de données pour lesquels le fichier abîmé a déjà été dit pendant cette session (par dossier de données,
/// jamais un simple drapeau commun : deux Noyau de test ne se gênent pas).
static ABIME_DIT: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Vrai la PREMIÈRE fois seulement (par dossier de données et par session) : le fichier abîmé est à dire.
fn abime_a_dire(donnees: &Path) -> bool {
    let mut dits = ABIME_DIT.lock().unwrap_or_else(|e| e.into_inner());
    if dits.iter().any(|d| d == donnees) {
        return false;
    }
    dits.push(donnees.to_path_buf());
    true
}

/// Le fichier n'est plus abîmé (mis de côté, ou réécrit) : un prochain fichier abîmé sera dit de nouveau.
fn oublier_abime_dit(donnees: &Path) {
    ABIME_DIT.lock().unwrap_or_else(|e| e.into_inner()).retain(|d| d != donnees);
}

/// Qui a posé une option : la personne (mode avancé), ou Frogtend lui-même (ZR1-f, d'après un plan de Firehouse).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origine {
    Personne,
    Frogtend,
}

/// Une option rangée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionRangee {
    pub valeur: String,
    pub origine: Origine,
    /// Pour une option de Frogtend : d'où elle vient (ZR1-f1 : `firehouse:<fiche>`, l'option servie par Firehouse).
    /// Absent pour la personne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// L'identifiant du profil qui l'a posée (`frogtend` pour Frogtend).
    pub auteur: String,
    /// Secondes depuis 1970 (comme le reste des données de Frogtend).
    pub date: String,
    /// ZR1-f1 : la RÉVISION de l'option servie que la personne a acceptée (contrat 1.74, un entier) ; absente pour une
    /// option de la personne, et dans un fichier d'avant ZR1-f1 (relu tel quel).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    /// ZR1-f1 (relecture lancement I2) : le mod qui a demandé cette option (`options_liees`), par son nom de pose ;
    /// absent : posée depuis la fenêtre des options (et dans un fichier d'avant). Le retrait de l'option avec le mod
    /// viendra plus tard (noté au PLAN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_lie: Option<String>,
}

/// ZR1-f1 : une option de Firehouse RETIRÉE (après sa pose) ou REFUSÉE (laissée décochée dans l'accord) par la
/// personne, avec la révision de ce « non » : elle n'est reproposée que si Firehouse en sert une révision PLUS HAUTE.
/// Le fichier est commun au PC : ni titre ni effet ici (relus dans le `/triche` du profil ouvert), seulement
/// l'argument, la révision, l'origine, la source et la date. L'ancienne forme (une [`OptionRangee`] complète, avec son
/// `auteur`, sans révision) se relit telle quelle : les champs en trop sont ignorés, la révision absente vaut
/// [`REVISION_D_AVANT`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Retrait {
    pub valeur: String,
    pub origine: Origine,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
}

/// La révision d'un retrait rangé avant ZR1-f1 (sans révision) : la première du contrat 1.74. Le « non » d'avant tient
/// donc tant que Firehouse n'a rien changé à l'option (côté sûr : jamais reproposée sans changement).
pub const REVISION_D_AVANT: u64 = 1;

impl Retrait {
    /// La révision de ce « non ».
    pub fn revision_du_non(&self) -> u64 {
        self.revision.unwrap_or(REVISION_D_AVANT)
    }
}

/// Les options d'un jeu.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OptionsDuJeu {
    #[serde(default)]
    pub options: Vec<OptionRangee>,
    /// Les options de FROGTEND retirées ou refusées par la personne : jamais reposées en silence, ni reproposées tant
    /// que leur révision ne change pas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retirees: Vec<Retrait>,
}

/// Deux options sont-elles la même (comparées SANS la casse, ZR1-f1 : « -SkipStartScreen » = « -skipstartscreen ») ?
pub fn meme_option(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Tout le fichier : les options par jeu (clé : [`cle_du_jeu`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rangement {
    #[serde(default = "version_actuelle")]
    pub version: u32,
    #[serde(default)]
    pub jeux: BTreeMap<String, OptionsDuJeu>,
}

fn version_actuelle() -> u32 {
    1
}

impl Default for Rangement {
    fn default() -> Self {
        Rangement { version: version_actuelle(), jeux: BTreeMap::new() }
    }
}

/// Un caractère permis dans une option.
pub fn caractere_permis(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '=' | '.' | ':' | '+' | '/')
}

/// Une option sûre ? Sinon, pourquoi, en français simple (dit à la personne ; jamais écrit au journal).
pub fn valider(v: &str) -> Result<(), String> {
    if v.is_empty() {
        return Err("L'option est vide.".into());
    }
    if v.chars().count() > LONGUEUR_MAX {
        return Err(format!("Une option fait au plus {LONGUEUR_MAX} caractères."));
    }
    if let Some(c) = v.chars().find(|c| !caractere_permis(*c)) {
        return Err(match c {
            ' ' | '\t' => "Une option ne contient pas d'espace : ajoute-les une par une.".into(),
            '\n' | '\r' => "Une option tient sur une seule ligne.".into(),
            '"' | '\'' => "Une option ne contient pas de guillemet.".into(),
            c if c.is_control() || c.is_whitespace() => "Une option ne contient pas de caractère invisible.".into(),
            c => format!("Le caractère « {c} » n'est pas permis dans une option (seulement des lettres sans accent, des chiffres et - _ = . : + /)."),
        });
    }
    Ok(())
}

/// La clé STABLE d'un jeu dans le fichier : un jeu de boutique par sa boutique et son identifiant chez elle (le même
/// que `ludotheque::id_boutique`, mais lisible), tout autre jeu par son numéro du registre du PC.
pub fn cle_du_jeu(id: i64, i: Option<&Installation>) -> String {
    match i.and_then(|i| i.boutique.as_ref()) {
        Some(b) => format!("boutique:{}:{}", b.source, b.cle),
        None => format!("jeu:{id}"),
    }
}

/// Les clés d'avant d'un jeu rattaché à une fiche réunie (contrat 1.14 : `ancien` → `nouveau`) : ses options rangées
/// sous l'ancien numéro restent les siennes (jamais perdues).
pub fn cles_anciennes(id: i64, reunions: &[(i64, i64)]) -> Vec<String> {
    reunions.iter().filter(|(a, n)| *n == id && *a != id).map(|(a, _)| format!("jeu:{a}")).collect()
}

/// Ce qui a été lu du fichier.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lecture {
    pub rangement: Rangement,
    /// Le fichier existe mais ne peut pas servir (illisible, trop gros, pas du JSON attendu) : rien n'en est appliqué.
    pub abime: bool,
}

/// Le chemin du fichier.
pub fn fichier(donnees: &Path) -> PathBuf {
    donnees.join(FICHIER)
}

/// Lit le fichier. Absent : rien. Illisible : rien, et `abime`.
pub fn lire(donnees: &Path) -> Lecture {
    let f = fichier(donnees);
    match std::fs::metadata(&f) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Lecture::default(),
        Err(_) => return Lecture { abime: true, ..Default::default() },
        Ok(m) if !m.is_file() || m.len() > TAILLE_MAX_FICHIER => return Lecture { abime: true, ..Default::default() },
        Ok(_) => {}
    }
    match std::fs::read(&f).ok().and_then(|o| serde_json::from_slice::<Rangement>(&o).ok()) {
        Some(rangement) => Lecture { rangement, abime: false },
        None => Lecture { abime: true, ..Default::default() },
    }
}

/// Un seul écrivain à la fois (lire, changer, réécrire). Un verrou commun suffit : l'écriture est rapide et rare, et
/// deux dossiers de données différents (tests en parallèle) ne font que s'attendre, jamais se bloquer.
static ECRITURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Écrit le fichier : à côté puis renommé (jamais un fichier à moitié écrit, comme `profils.json`).
fn ecrire(donnees: &Path, r: &Rangement) -> Resultat<()> {
    std::fs::create_dir_all(donnees)?;
    let f = fichier(donnees);
    let texte = serde_json::to_vec_pretty(r).map_err(|_| Erreur::Disque("Les options de lancement n'ont pas pu être écrites.".into()))?;
    ecrire_par_provisoire(&f, &texte)?;
    Ok(())
}

/// Écrit `f` par un fichier provisoire voisin (`<nom>.tmp`) puis renommé : jamais un fichier à moitié écrit. Le
/// provisoire est créé NEUF (`create_new` : jamais en suivant un lien ou une jonction posé à sa place) ; un provisoire
/// ordinaire laissé par un arrêt brutal est d'abord retiré, un provisoire qui est un lien est refusé (rien n'est écrit).
pub(crate) fn ecrire_par_provisoire(f: &Path, octets: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let provisoire = f.with_extension(format!("{}.tmp", f.extension().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()));
    match std::fs::symlink_metadata(&provisoire) {
        Ok(m) if m.file_type().is_symlink() || !m.is_file() => return Err(std::io::Error::other("provisoire douteux")),
        Ok(_) => std::fs::remove_file(&provisoire)?,
        Err(_) => {}
    }
    let mut o = std::fs::OpenOptions::new().write(true).create_new(true).open(&provisoire)?;
    let ecrit = o.write_all(octets).and_then(|_| o.sync_all());
    drop(o);
    if let Err(e) = ecrit {
        let _ = std::fs::remove_file(&provisoire);
        return Err(e);
    }
    std::fs::rename(&provisoire, f)
}

/// Change le fichier sous verrou : lu, changé par `changer`, réécrit seulement si `changer` réussit. Un fichier abîmé
/// est d'abord MIS DE CÔTÉ (renommé `options-lancement.abime-<date>.json`, jamais effacé : rien ne s'efface sans
/// preuve) ; on repart alors d'un fichier vide. Rend le résultat de `changer` et si un fichier a été mis de côté.
pub fn modifier<T>(donnees: &Path, quand: &str, changer: impl FnOnce(&mut Rangement) -> Result<T, String>) -> Resultat<(T, bool)> {
    let _verrou = ECRITURE.lock().unwrap_or_else(|e| e.into_inner());
    let lu = lire(donnees);
    let mut r = lu.rangement;
    let t = changer(&mut r).map_err(Erreur::Refus)?;
    if lu.abime {
        mettre_abime_de_cote(donnees, quand)?;
    }
    ecrire(donnees, &r)?;
    Ok((t, lu.abime))
}

/// Renomme le fichier abîmé en `options-lancement.abime-<quand>.json` (jamais effacé ; jamais par-dessus un autre).
/// À appeler sous le verrou d'écriture.
fn mettre_abime_de_cote(donnees: &Path, quand: &str) -> Resultat<()> {
    let cote = donnees.join(format!("options-lancement.abime-{quand}.json"));
    if cote.exists() {
        return Err(Erreur::Disque("Le fichier abîmé des options de lancement n'a pas pu être mis de côté : réessaie dans un instant.".into()));
    }
    std::fs::rename(fichier(donnees), &cote)?;
    oublier_abime_dit(donnees);
    Ok(())
}

/// L1 (relecture du 18/12) : « Mettre le fichier abîmé de côté et repartir à neuf », permis à TOUS (sans mode avancé) :
/// le fichier abîmé est renommé (gardé, jamais effacé) ; il n'en existe alors plus, donc aucune option. Rend faux si le
/// fichier n'était pas (ou plus) abîmé : rien n'est touché.
pub fn repartir_a_neuf(donnees: &Path, quand: &str) -> Resultat<bool> {
    let _verrou = ECRITURE.lock().unwrap_or_else(|e| e.into_inner());
    if !lire(donnees).abime {
        return Ok(false);
    }
    mettre_abime_de_cote(donnees, quand)?;
    Ok(true)
}

/// La clé sous laquelle les options du jeu SONT rangées : la sienne, sinon une clé d'avant (réunion), sinon la sienne.
fn cle_rangee(r: &Rangement, cle: &str, anciennes: &[String]) -> String {
    if r.jeux.contains_key(cle) {
        return cle.to_string();
    }
    anciennes.iter().find(|a| r.jeux.contains_key(a.as_str())).cloned().unwrap_or_else(|| cle.to_string())
}

/// Les options d'un jeu telles qu'elles sont rangées (sa clé, sinon une clé d'avant).
pub fn du_jeu<'a>(r: &'a Rangement, cle: &str, anciennes: &[String]) -> Option<&'a OptionsDuJeu> {
    r.jeux.get(&cle_rangee(r, cle, anciennes))
}

/// Les options d'un jeu ramenées sous SA clé avant un changement (une clé d'avant est reprise puis retirée).
fn du_jeu_mut<'a>(r: &'a mut Rangement, cle: &str, anciennes: &[String]) -> &'a mut OptionsDuJeu {
    let rangee = cle_rangee(r, cle, anciennes);
    if rangee != cle {
        if let Some(o) = r.jeux.remove(&rangee) {
            r.jeux.insert(cle.to_string(), o);
        }
    }
    r.jeux.entry(cle.to_string()).or_default()
}

/// Ce qui partira au lancement : les options VALIDES relues dans le fichier (dans leur ordre, sans doublon, au plus
/// [`OPTIONS_MAX`]) ; `ignorees` : combien ont été écartées ; `abime` : le fichier n'a pas pu servir.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PourLeLancement {
    pub valides: Vec<String>,
    pub ignorees: usize,
    pub abime: bool,
}

/// Les options d'un jeu pour CE lancement, relues et revalidées.
pub fn pour_le_lancement(l: &Lecture, cle: &str, anciennes: &[String]) -> PourLeLancement {
    let mut p = PourLeLancement { abime: l.abime, ..Default::default() };
    let Some(o) = du_jeu(&l.rangement, cle, anciennes) else { return p };
    for x in &o.options {
        if valider(&x.valeur).is_err() || p.valides.iter().any(|v| meme_option(v, &x.valeur)) || p.valides.len() >= OPTIONS_MAX {
            p.ignorees += 1;
        } else {
            p.valides.push(x.valeur.clone());
        }
    }
    p
}

/// Ajoute une option de la PERSONNE (`auteur` : son profil). Refusée (motif en français) si elle n'est pas sûre, déjà
/// là, ou si le jeu en a déjà [`OPTIONS_MAX`]. Rend le nombre d'options du jeu après l'ajout.
pub fn ajouter(r: &mut Rangement, cle: &str, anciennes: &[String], valeur: &str, auteur: &str, date: &str) -> Result<usize, String> {
    valider(valeur)?;
    let o = du_jeu_mut(r, cle, anciennes);
    if o.options.iter().any(|x| meme_option(&x.valeur, valeur)) {
        return Err("Cette option est déjà là.".into());
    }
    if o.options.len() >= OPTIONS_MAX {
        return Err(format!("Un jeu a au plus {OPTIONS_MAX} options de lancement : retires-en une d'abord."));
    }
    o.options.push(OptionRangee { valeur: valeur.into(), origine: Origine::Personne, source: None, auteur: auteur.into(), date: date.into(), revision: None, mod_lie: None });
    Ok(o.options.len())
}

/// Retire une option (la première de cette valeur, comparée sans la casse), qui que l'ait posée. Une option de Frogtend
/// retirée est notée (`retirees`, avec la révision acceptée) : elle ne sera jamais reposée en silence, ni reproposée
/// tant que Firehouse n'en sert pas une révision plus haute. Rend le nombre d'options restantes ; refusée si elle n'est
/// plus là.
pub fn retirer(r: &mut Rangement, cle: &str, anciennes: &[String], valeur: &str, date: &str) -> Result<usize, String> {
    let o = du_jeu_mut(r, cle, anciennes);
    let Some(k) = o.options.iter().position(|x| meme_option(&x.valeur, valeur)) else {
        return Err("Cette option n'est plus là : la liste a été relue.".into());
    };
    let x = o.options.remove(k);
    if x.origine == Origine::Frogtend {
        noter_non(o, &x.valeur, x.revision, x.source.as_deref(), date);
    }
    let n = o.options.len();
    if o.options.is_empty() && o.retirees.is_empty() {
        r.jeux.remove(cle);
    }
    Ok(n)
}

/// Note un « non » (retrait ou refus) d'une option de Frogtend à cette révision : un « non » déjà là garde la plus
/// haute des deux révisions (jamais un « non » affaibli).
fn noter_non(o: &mut OptionsDuJeu, valeur: &str, revision: Option<u64>, source: Option<&str>, date: &str) {
    if let Some(y) = o.retirees.iter_mut().find(|y| meme_option(&y.valeur, valeur)) {
        let rev = revision.unwrap_or(REVISION_D_AVANT).max(y.revision_du_non());
        y.revision = Some(rev);
        y.date = date.into();
        if let Some(s) = source {
            y.source = Some(s.into());
        }
        return;
    }
    o.retirees.push(Retrait { valeur: valeur.into(), origine: Origine::Frogtend, source: source.map(String::from), date: date.into(), revision });
}

/// ZR1-f1 : une option servie par Firehouse laissée DÉCOCHÉE dans l'accord : notée refusée à cette révision (rien
/// n'est posé). Elle reste refusée tant que Firehouse n'en sert pas une révision plus haute.
pub fn refuser_frogtend(r: &mut Rangement, cle: &str, anciennes: &[String], valeur: &str, revision: u64, source: &str, date: &str) {
    let o = du_jeu_mut(r, cle, anciennes);
    noter_non(o, valeur, Some(revision), Some(source), date);
}

/// ZR1-f1 : pose une option servie par Firehouse, APRÈS le oui de la personne dans l'accord (`source` :
/// `firehouse:<fiche>`, `revision` : celle qu'elle a acceptée). Un « non » d'avant est levé (elle vient de cocher la
/// case). Déjà là (sans la casse) : rien (rendu faux) ; refusée si elle n'est pas sûre (règle 1.62 ET règle du lancement)
/// ou si le jeu est plein.
pub fn poser_frogtend(r: &mut Rangement, cle: &str, anciennes: &[String], valeur: &str, revision: u64, source: &str, date: &str) -> Result<bool, String> {
    valider(valeur)?;
    if !argument_servi_valable(valeur) {
        return Err("Cette option n'a pas la forme permise : rien n'est ajouté.".into());
    }
    let o = du_jeu_mut(r, cle, anciennes);
    if o.options.iter().any(|x| meme_option(&x.valeur, valeur)) {
        return Ok(false);
    }
    if o.options.len() >= OPTIONS_MAX {
        return Err(format!("Un jeu a au plus {OPTIONS_MAX} options de lancement : retires-en une d'abord."));
    }
    o.retirees.retain(|x| !meme_option(&x.valeur, valeur));
    o.options.push(OptionRangee {
        valeur: valeur.into(),
        origine: Origine::Frogtend,
        source: Some(source.into()),
        auteur: AUTEUR_FROGTEND.into(),
        date: date.into(),
        revision: Some(revision),
        mod_lie: None,
    });
    Ok(true)
}

// --- ZR1-f1 (✅ Seb 21/12) : les options SERVIES par Firehouse (contrat 1.74, `options_lancement[]` de `/triche`). ---

/// Plafonds des textes d'une option servie (en caractères) : un texte plus long est COUPÉ (jamais refusé), un champ
/// d'une autre forme refuse l'option entière.
pub const TITRE_MAX: usize = 120;
pub const POURQUOI_MAX: usize = 600;
pub const EFFET_MAX: usize = 300;
/// Au plus ce nombre d'effets par option (les suivants sont laissés).
pub const EFFETS_MAX: usize = 8;
const SOURCE_NOM_MAX: usize = 60;
const URL_MAX: usize = 500;
const VERSION_MAX: usize = 32;
const BOUTIQUES_MAX: usize = 16;

/// Une option de lancement servie par Firehouse, relue par la règle STRICTE 1.62. Les textes ne servent qu'à l'écran
/// (relus à chaque ouverture dans le `/triche` du profil ouvert, jamais rangés dans le fichier du PC).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OptionServie {
    pub argument: String,
    pub titre_fr: String,
    pub pourquoi_fr: String,
    pub effets_fr: Vec<String>,
    pub conseille: bool,
    /// Les clés des boutiques (en minuscules) ; vide : toutes les copies.
    pub boutiques: Vec<String>,
    pub version_jeu_min: Option<String>,
    pub version_jeu_max: Option<String>,
    pub source_nom: Option<String>,
    pub source_url: Option<String>,
    pub revision: u64,
}

/// La règle 1.62 STRICTE d'un argument servi : `^(?:--?|\+)[A-Za-z0-9][A-Za-z0-9_.:=+\-]{0,62}$` — jamais « / », ni
/// espace, ni guillemet. Décision ZR1-f1 : l'expression admet 65 caractères (« -- » + 63), mais une option rangée en
/// fait au plus [`LONGUEUR_MAX`] = 64 (règle du lancement, relue à chaque partie) : côté sûr, un argument de 65
/// caractères est REFUSÉ ici (jamais coupé, jamais rangé pour être ignoré ensuite).
pub fn argument_servi_valable(a: &str) -> bool {
    if a.len() > LONGUEUR_MAX || !a.is_ascii() {
        return false;
    }
    let reste = a.strip_prefix("--").or_else(|| a.strip_prefix('-')).or_else(|| a.strip_prefix('+'));
    let Some(reste) = reste else { return false };
    let mut c = reste.chars();
    match c.next() {
        Some(p) if p.is_ascii_alphanumeric() => {}
        _ => return false,
    }
    let suite = c.as_str();
    suite.len() <= 62 && suite.chars().all(|x| x.is_ascii_alphanumeric() || matches!(x, '_' | '.' | ':' | '=' | '+' | '-'))
}

/// Un texte servi, propre (caractères de contrôle remplacés, blancs resserrés) et coupé à `plafond` caractères.
/// `Err` : pas un texte.
pub(crate) fn texte_servi(v: &serde_json::Value, plafond: usize) -> Result<String, ()> {
    let s = v.as_str().ok_or(())?;
    let t: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(t.chars().take(plafond).collect::<String>().trim_end().to_string())
}

/// Une borne de version servie : `null` ou absente = aucune ; sinon des chiffres et des points (« 1.6.1170 »), au plus
/// [`VERSION_MAX`] caractères. `Err` : une autre forme (l'option est refusée).
pub(crate) fn borne_servie(v: Option<&serde_json::Value>) -> Result<Option<String>, ()> {
    match v {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(x) => {
            let s = x.as_str().ok_or(())?.trim();
            let bonne = !s.is_empty() && s.len() <= VERSION_MAX && s.chars().all(|c| c.is_ascii_digit() || c == '.') && s.chars().any(|c| c.is_ascii_digit());
            bonne.then(|| Some(s.to_string())).ok_or(())
        }
    }
}

/// Une option servie, ou `None` si un de ses champs est hors règle (refusée EN ENTIER).
fn option_servie(v: &serde_json::Value) -> Option<OptionServie> {
    let o = v.as_object()?;
    let argument = o.get("argument")?.as_str()?;
    if !argument_servi_valable(argument) {
        return None;
    }
    let titre_fr = texte_servi(o.get("titre_fr")?, TITRE_MAX).ok().filter(|t| !t.is_empty())?;
    let pourquoi_fr = match o.get("pourquoi_fr") {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(x) => texte_servi(x, POURQUOI_MAX).ok()?,
    };
    let effets_fr = match o.get("effets_fr") {
        None | Some(serde_json::Value::Null) => vec![],
        Some(x) => {
            let mut l = Vec::new();
            for e in x.as_array()? {
                let t = texte_servi(e, EFFET_MAX).ok()?;
                if !t.is_empty() && l.len() < EFFETS_MAX {
                    l.push(t);
                }
            }
            l
        }
    };
    let conseille = match o.get("conseille") {
        None | Some(serde_json::Value::Null) => false,
        Some(x) => x.as_bool()?,
    };
    let boutiques = match o.get("boutiques") {
        None | Some(serde_json::Value::Null) => vec![],
        Some(x) => {
            let l = x.as_array()?;
            if l.len() > BOUTIQUES_MAX {
                return None;
            }
            let mut b = Vec::new();
            for e in l {
                let k = e.as_str()?.trim().to_ascii_lowercase();
                if k.is_empty() || k.len() > 32 || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    return None;
                }
                b.push(k);
            }
            b
        }
    };
    let version_jeu_min = borne_servie(o.get("version_jeu_min")).ok()?;
    let version_jeu_max = borne_servie(o.get("version_jeu_max")).ok()?;
    let (source_nom, source_url) = match o.get("source") {
        None | Some(serde_json::Value::Null) => (None, None),
        Some(x) => {
            let s = x.as_object()?;
            let nom = match s.get("nom") {
                None | Some(serde_json::Value::Null) => None,
                Some(n) => Some(texte_servi(n, SOURCE_NOM_MAX).ok()?).filter(|n| !n.is_empty()),
            };
            let url = match s.get("url") {
                None | Some(serde_json::Value::Null) => None,
                Some(u) => {
                    let u = u.as_str()?;
                    if !u.starts_with("https://") || u.len() > URL_MAX || u.chars().any(|c| c.is_whitespace() || c.is_control()) {
                        return None;
                    }
                    Some(u.to_string())
                }
            };
            (nom, url)
        }
    };
    let revision = o.get("revision")?.as_u64()?;
    Some(OptionServie { argument: argument.into(), titre_fr, pourquoi_fr, effets_fr, conseille, boutiques, version_jeu_min, version_jeu_max, source_nom, source_url, revision })
}

/// ZR1-f1 : les options de lancement SERVIES dans une réponse `/triche` (`options_lancement[]` ; absent ou d'une autre
/// forme : aucune). Règle stricte : une option dont un champ est hors règle est refusée EN ENTIER ; un doublon (sans la
/// casse) est laissé ; au plus [`OPTIONS_MAX`] options, dans l'ordre servi.
pub fn options_servies(triche: &serde_json::Value) -> Vec<OptionServie> {
    let Some(l) = triche.get("options_lancement").and_then(|v| v.as_array()) else { return vec![] };
    let mut r: Vec<OptionServie> = Vec::new();
    for v in l {
        if r.len() >= OPTIONS_MAX {
            break;
        }
        let Some(o) = option_servie(v) else { continue };
        if r.iter().any(|x| meme_option(&x.argument, &o.argument)) {
            continue;
        }
        r.push(o);
    }
    r
}

/// Les nombres d'une version (« 1.7.104.0 » → [1, 7, 104]), sans les zéros de fin (« 1.7 » = « 1.7.0 »).
fn nombres_version(v: &str) -> Vec<u64> {
    let mut n: Vec<u64> = v.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    while n.last() == Some(&0) {
        n.pop();
    }
    n
}

/// La version du jeu est-elle dans les bornes (incluses, comparées NUMÉRIQUEMENT, comme `emulateurs::plus_recente`) ?
/// Aucune borne : oui. Une borne posée et une version inconnue (ou sans chiffre) : NON (jamais proposée à l'aveugle).
pub fn dans_les_bornes(version: Option<&str>, min: Option<&str>, max: Option<&str>) -> bool {
    if min.is_none() && max.is_none() {
        return true;
    }
    let Some(v) = version.filter(|v| v.chars().any(|c| c.is_ascii_digit())).map(nombres_version) else { return false };
    min.is_none_or(|m| v >= nombres_version(m)) && max.is_none_or(|m| v <= nombres_version(m))
}

/// La copie de ce jeu se prête-t-elle aux boutiques servies ? Vide : toutes. Sinon la clé de sa boutique (en
/// minuscules) doit y être (`xboxone` = `xbox`) ; une copie Firehouse (sans boutique) a la clé `firehouse` (contrat
/// 1.74, règle 3, clé d'`origine` du 1.69 ; confirmé par Firehouse le 21/12).
pub fn copie_acceptee(boutiques: &[String], copie: Option<&str>) -> bool {
    if boutiques.is_empty() {
        return true;
    }
    let c = copie.map_or_else(|| "firehouse".to_string(), str::to_ascii_lowercase);
    boutiques.iter().any(|b| *b == c || (c == "xboxone" && b == "xbox"))
}

/// Le nom de la copie d'un jeu, pour « Pas pour ta copie (…) » : sa boutique, ou Firehouse.
pub fn nom_copie(copie: Option<&str>) -> String {
    match copie {
        Some(b) => crate::boutiques_pc::nom_boutique(b).to_string(),
        None => "Firehouse".into(),
    }
}

/// L'état d'une proposition pour ce jeu, sur ce PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatProposition {
    /// À proposer dans l'accord.
    AProposer,
    /// Déjà au démarrage du jeu.
    Posee,
    /// Refusée ou retirée par la personne, à cette révision (ou plus haute) : proposée décochée, jamais d'office.
    Refusee,
    /// Pas pour cette copie (boutique, voie de lancement) : `motif`.
    PasPourTaCopie,
    /// Pas pour cette version du jeu (ou version inconnue) : `motif`.
    PasPourTaVersion,
}

/// Une proposition, telle que l'interface la montre.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Proposition {
    #[serde(flatten)]
    pub option: OptionServie,
    pub etat: EtatProposition,
    /// `pas_pour_ta_copie` : le nom de la copie (« Epic Games ») ; `pas_pour_ta_version` : la version lue (« 1.2 »), ou
    /// « inconnue ».
    pub motif: Option<String>,
    /// `posee` : la date de la pose (secondes depuis 1970).
    pub posee_le: Option<String>,
}

/// Les propositions de Firehouse pour un jeu.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Propositions {
    pub propositions: Vec<Proposition>,
    /// La copie ne reçoit AUCUNE option (Epic, Amazon, un .bat…) : pourquoi, en une phrase (rien n'est rangé).
    pub phrase: Option<String>,
    /// La version du jeu lue sur ce PC (pour les bornes), si elle est connue.
    pub version: Option<String>,
}

/// ZR1-f1 : l'état de chaque option servie pour CE jeu. `copie` : la clé de boutique de la copie (`None` : une copie
/// Firehouse) ; `applicable` : la copie peut-elle recevoir des options (voir [`applicabilite`]) ; `version` : celle du
/// programme du jeu.
pub fn propositions(servies: &[OptionServie], rangees: Option<&OptionsDuJeu>, copie: Option<&str>, applicable: &Result<(), String>, version: Option<&str>) -> Propositions {
    let mut l = Vec::new();
    for s in servies {
        let posee = rangees.and_then(|o| o.options.iter().find(|x| meme_option(&x.valeur, &s.argument)));
        let non = rangees.and_then(|o| o.retirees.iter().find(|x| meme_option(&x.valeur, &s.argument)));
        let (etat, motif) = if posee.is_some() {
            (EtatProposition::Posee, None)
        } else if applicable.is_err() {
            (EtatProposition::PasPourTaCopie, copie.map(|c| nom_copie(Some(c))))
        } else if !copie_acceptee(&s.boutiques, copie) {
            (EtatProposition::PasPourTaCopie, Some(nom_copie(copie)))
        } else if !dans_les_bornes(version, s.version_jeu_min.as_deref(), s.version_jeu_max.as_deref()) {
            (EtatProposition::PasPourTaVersion, Some(version.filter(|v| !v.trim().is_empty()).unwrap_or("inconnue").to_string()))
        } else if non.is_some_and(|n| s.revision <= n.revision_du_non()) {
            (EtatProposition::Refusee, None)
        } else {
            (EtatProposition::AProposer, None)
        };
        l.push(Proposition { option: s.clone(), etat, motif, posee_le: posee.map(|p| p.date.clone()) });
    }
    Propositions { phrase: if servies.is_empty() { None } else { applicable.clone().err() }, version: version.map(String::from), propositions: l }
}

/// Au plus ce nombre d'options montrées dans un accord (deux fois [`OPTIONS_MAX`]) ; au-delà, la demande est refusée.
pub const PROPOSEES_MAX: usize = 2 * OPTIONS_MAX;
/// Un nom de mod lié fait au plus ce nombre de caractères.
pub const MOD_LIE_MAX: usize = 200;
/// Le motif d'une demande de pose qui ne correspond pas à un accord (trop d'options, plus de cochées que de montrées).
pub const MOTIF_POSE_DOUTEUSE: &str = "Ces options ne correspondent pas à ce qui a été proposé : rien n'est ajouté.";

/// Ce que l'accord a dit : la source (`firehouse:<fiche>`), les options montrées avec une case, les cochées, et le mod
/// qui les a demandées (`options_liees`), s'il y en a un.
#[derive(Debug, Clone, Copy)]
pub struct DemandePose<'a> {
    pub source: &'a str,
    pub proposees: &'a [String],
    pub choisies: &'a [String],
    pub mod_lie: Option<&'a str>,
}

/// Ce que la pose a fait.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BilanPose {
    pub posees: usize,
    pub refusees: usize,
    /// Demandées mais pas proposées (ou plus) : jamais posées.
    pub ignorees: usize,
}

/// ZR1-f1 : après le oui de l'accord. `proposees` : les arguments MONTRÉS avec une case ; `choisies` : ceux cochés.
/// Seule une option recalculée par le cœur à l'état `a_proposer` ou `refusee` ET montrée est touchée : cochée, elle est
/// posée ; décochée, notée refusée à sa révision. Tout le reste (non proposé, déjà posé, pas pour cette copie ou
/// version) n'est jamais posé.
#[allow(clippy::too_many_arguments)]
pub fn poser_les_choisies(r: &mut Rangement, cle: &str, anciennes: &[String], p: &Propositions, proposees: &[String], choisies: &[String], source: &str, date: &str, mod_lie: Option<&str>) -> Result<BilanPose, String> {
    let mut b = BilanPose::default();
    let touchables: Vec<&Proposition> = p
        .propositions
        .iter()
        .filter(|x| matches!(x.etat, EtatProposition::AProposer | EtatProposition::Refusee) && proposees.iter().any(|a| meme_option(a, &x.option.argument)))
        .collect();
    b.ignorees = choisies.iter().filter(|c| !touchables.iter().any(|x| meme_option(c, &x.option.argument))).count();
    for x in touchables {
        if choisies.iter().any(|c| meme_option(c, &x.option.argument)) {
            if poser_frogtend(r, cle, anciennes, &x.option.argument, x.option.revision, source, date)? {
                b.posees += 1;
                if let Some(m) = mod_lie {
                    if let Some(o) = du_jeu_mut(r, cle, anciennes).options.iter_mut().find(|o| meme_option(&o.valeur, &x.option.argument)) {
                        o.mod_lie = Some(m.to_string());
                    }
                }
            }
        } else {
            refuser_frogtend(r, cle, anciennes, &x.option.argument, x.option.revision, source, date);
            b.refusees += 1;
        }
    }
    Ok(b)
}

/// Le lanceur passe-t-il par un programme de Windows (`cmd.exe`, `explorer.exe`, ou tout programme sous
/// `%SystemRoot%`) ? Jamais d'option sur lui.
pub fn lanceur_systeme(l: &Lanceur, systemroot: Option<&Path>) -> bool {
    let nom = Path::new(&l.programme).file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    nom == "cmd.exe" || nom == "explorer.exe" || systemroot.is_some_and(|w| crate::garde::sous(Path::new(&l.programme), w))
}

/// `%SystemRoot%`, s'il est connu.
fn systemroot() -> Option<PathBuf> {
    std::env::var_os("SystemRoot").map(PathBuf::from)
}

/// Le motif quand un jeu se lance par un émulateur.
const MOTIF_EMULATEUR: &str = "Ce jeu se lance par un émulateur : les options de lancement ne valent que pour les jeux PC.";
/// Le motif quand un jeu se lance par un fichier .bat, .cmd ou un raccourci.
const MOTIF_SYSTEME: &str = "Ce jeu se lance par un fichier .bat, .cmd ou un raccourci : Frogtend ne peut pas y ajouter d'option.";

/// Le motif quand le programme lancé n'est pas rangé dans le dossier du jeu (S2, relecture du 18/12).
pub const MOTIF_HORS_DOSSIER: &str = "Ce programme n'est pas celui du jeu : Frogtend ne lui passe pas d'options.";

/// La voie NATIVE accepte-t-elle des options ? Seulement un programme `.exe` d'un jeu PC (« Windows »), rangé DANS
/// le dossier du jeu (comparaison lexicale, sans suivre de lien), jamais un programme de Windows. Sinon, pourquoi.
pub fn voie_native(plateforme: &str, l: &Lanceur, dossier_jeu: &Path, systemroot: Option<&Path>) -> Result<(), String> {
    if plateforme != "Windows" {
        return Err(MOTIF_EMULATEUR.into());
    }
    if lanceur_systeme(l, systemroot) {
        return Err(MOTIF_SYSTEME.into());
    }
    let exe = Path::new(&l.programme).extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"));
    if !exe {
        return Err(MOTIF_SYSTEME.into());
    }
    if dossier_jeu.as_os_str().is_empty() || !crate::garde::sous(Path::new(&l.programme), dossier_jeu) {
        return Err(MOTIF_HORS_DOSSIER.into());
    }
    Ok(())
}

/// Les options PEUVENT-elles s'appliquer à ce jeu, tel qu'il est installé ? Sinon, pourquoi, en français simple.
/// `gog_direct` : la tâche directe d'un jeu GOG (`goggame-<id>.info`) peut-elle recevoir des options ? Relue par
/// l'appelant ; `Err(motif)` sinon (pas de tâche directe, ligne aux guillemets non appariés…).
pub fn applicabilite(plateforme: &str, i: Option<&Installation>, gog_direct: &dyn Fn(&Path, &str) -> Result<(), String>, systemroot: Option<&Path>) -> Result<(), String> {
    let Some(i) = i else { return Err("Installe d'abord le jeu : ses options de lancement serviront ensuite.".into()) };
    if let Some(b) = &i.boutique {
        return match b.source.as_str() {
            "gog" => gog_direct(Path::new(&i.dossier), &b.cle),
            "steam" => Err("Steam : pas encore. Un essai est prévu pour ajouter des options aux jeux Steam.".into()),
            s => Err(format!("{} ne permet pas à Frogtend d'ajouter une option à ce jeu.", crate::boutiques_pc::nom_boutique(s))),
        };
    }
    match (&i.lanceur, &i.fichier_du_jeu) {
        (Some(l), _) => voie_native(plateforme, l, Path::new(&i.dossier), systemroot),
        (None, Some(_)) => Err(MOTIF_EMULATEUR.into()),
        (None, None) => Err("Choisis d'abord ce qui lance le jeu (⚙ Gérer le jeu ▸ 🎯 Changer ce qui lance le jeu).".into()),
    }
}

/// La tâche directe GOG de ce jeu peut-elle recevoir des options ? (Relue sur le disque.)
fn gog_direct_accepte(dossier: &Path, cle: &str) -> Result<(), String> {
    match crate::boutiques_pc::tache_jeu_gog(dossier, cle) {
        Ok(t) if !guillemets_equilibres(&t.programme.arguments) => Err(MOTIF_GUILLEMETS_GOG.into()),
        // Le même contrôle que la voie native (relecture sécurité ZR1-f1, M2) : un vrai `.exe` DANS le dossier du jeu,
        // jamais un `.bat`, `.cmd` ni `.lnk`, ni un programme de Windows.
        Ok(t) => {
            let l = Lanceur { programme: t.programme.exe.to_string_lossy().into(), arguments: vec![], dossier: String::new() };
            voie_native("Windows", &l, dossier, systemroot().as_deref())
        }
        Err(_) => Err("Ce jeu GOG se lance par GOG Galaxy (ou par Windows) : Frogtend ne peut pas y ajouter d'option.".into()),
    }
}

/// Le lanceur natif avec les options AJOUTÉES APRÈS ses arguments (chacune un argument). Revalidées ici : une option
/// non sûre n'est jamais ajoutée.
pub fn lanceur_avec_options(l: &Lanceur, options: &[String]) -> Lanceur {
    let mut a = l.clone();
    a.arguments.extend(options.iter().filter(|o| valider(o).is_ok()).cloned());
    a
}

/// Le motif quand la ligne d'une tâche GOG a des guillemets non appariés (L5).
pub const MOTIF_GUILLEMETS_GOG: &str = "La ligne de lancement de ce jeu GOG a des guillemets non appariés : Frogtend n'y ajoute pas d'option.";

/// Les guillemets `"` d'une ligne brute sont-ils appariés (nombre pair) ? Sinon, une option ajoutée au bout tomberait
/// DANS le dernier argument entre guillemets.
pub fn guillemets_equilibres(ligne: &str) -> bool {
    ligne.matches('"').count() % 2 == 0
}

/// La ligne brute d'une tâche GOG (`raw_arg`) avec les options AJOUTÉES APRÈS, séparées par une espace. Revalidées
/// ici : dans une ligne brute, seul un jeton sûr peut entrer (aucune espace, aucun guillemet). `None` : des options
/// sûres existent mais la ligne a des guillemets non appariés — rien n'est ajouté (L5).
pub fn arguments_gog_avec_options(existants: &str, options: &[String]) -> Option<String> {
    let sures: Vec<&str> = options.iter().filter(|o| valider(o).is_ok()).map(String::as_str).collect();
    if sures.is_empty() {
        return Some(existants.to_string());
    }
    if !guillemets_equilibres(existants) {
        return None;
    }
    let base = existants.trim_end();
    Some(if base.is_empty() { sures.join(" ") } else { format!("{base} {}", sures.join(" ")) })
}

/// Le mode avancé est-il allumé pour ce profil (`avance.actif` de ses réglages, `profils/<id>.json`, écrits par
/// l'interface : `{"reglages": {...}}`) ? Éteint d'office ; illisible ou absent : éteint.
pub fn mode_avance_allume(donnees: &Path, profil: &str) -> bool {
    if profil.is_empty() || !profil.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return false;
    }
    std::fs::read(donnees.join("profils").join(format!("{profil}.json")))
        .ok()
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o).ok())
        .and_then(|v| v["reglages"]["avance"]["actif"].as_bool())
        .unwrap_or(false)
}

/// Une option telle que l'interface la montre.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OptionVue {
    pub valeur: String,
    pub origine: Origine,
    /// Le prénom (nom du profil) de qui l'a posée ; `None` : Frogtend, ou un profil qui n'est plus sur ce PC.
    pub auteur: Option<String>,
    /// Posée par le profil ouvert.
    pub de_moi: bool,
    pub date: String,
    /// Elle passe la règle de sûreté (sinon, elle est ignorée au lancement : à retirer).
    pub valide: bool,
    /// ZR1-f1 : une option de Frogtend proposée par Firehouse (« posée par Frogtend (proposée par Firehouse, le JJ/MM) »).
    pub proposee_par_firehouse: bool,
}

/// Les options d'un jeu pour l'interface.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListeOptions {
    pub options: Vec<OptionVue>,
    /// Les options peuvent s'appliquer à ce jeu tel qu'il est installé.
    pub applicable: bool,
    /// Sinon, pourquoi.
    pub motif: Option<String>,
    /// Le mode avancé est allumé pour le profil ouvert (il peut ajouter).
    pub mode_avance: bool,
    /// Le fichier des options de ce PC est abîmé (rien n'en est appliqué ; « repartir à neuf » ou le prochain ajout
    /// le met de côté).
    pub abime: bool,
    pub max: usize,
    pub longueur_max: usize,
}

/// La liste vue par le profil `moi`, d'après le rangement lu ; `noms` : id de profil → prénom.
pub fn vue(l: &Lecture, cle: &str, anciennes: &[String], moi: &str, noms: &dyn Fn(&str) -> Option<String>, applicable: Result<(), String>, mode_avance: bool) -> ListeOptions {
    let options = du_jeu(&l.rangement, cle, anciennes)
        .map(|o| {
            o.options
                .iter()
                .map(|x| OptionVue {
                    valeur: x.valeur.clone(),
                    origine: x.origine,
                    auteur: if x.origine == Origine::Frogtend { None } else { noms(&x.auteur) },
                    de_moi: x.origine == Origine::Personne && x.auteur == moi,
                    date: x.date.clone(),
                    valide: valider(&x.valeur).is_ok(),
                    proposee_par_firehouse: x.origine == Origine::Frogtend && x.source.as_deref().is_some_and(|s| s.starts_with("firehouse:")),
                })
                .collect()
        })
        .unwrap_or_default();
    ListeOptions { options, applicable: applicable.is_ok(), motif: applicable.err(), mode_avance, abime: l.abime, max: OPTIONS_MAX, longueur_max: LONGUEUR_MAX }
}

impl Noyau {
    /// La clé d'un jeu et ses clés d'avant (réunions du registre).
    fn cles_options(&self, id: i64, i: Option<&Installation>) -> Resultat<(String, Vec<String>)> {
        let reunions = self.registre().reunions()?;
        Ok((cle_du_jeu(id, i), cles_anciennes(id, &reunions)))
    }

    /// Les options d'un jeu, pour l'interface (avec `applicable` et son motif).
    pub async fn options_lancement_lister(&self, id: i64) -> Resultat<ListeOptions> {
        let j = self.jeu_visible(id).await?;
        let moi = self.actif().await.ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))?;
        self.options_vues(id, &j, &moi.id).await
    }

    async fn options_vues(&self, id: i64, j: &JeuPc, moi: &str) -> Resultat<ListeOptions> {
        let (cle, anciennes) = self.cles_options(id, j.installation.as_ref())?;
        let (donnees, plateforme, installation) = (self.dossier.clone(), j.plateforme.clone(), j.installation.clone());
        let (lecture, applicable) = tauri::async_runtime::spawn_blocking(move || {
            let gog = |d: &Path, c: &str| gog_direct_accepte(d, c);
            (lire(&donnees), applicabilite(&plateforme, installation.as_ref(), &gog, systemroot().as_deref()))
        })
        .await
        .map_err(|_| Erreur::Disque("La lecture des options de lancement s'est arrêtée brutalement.".into()))?;
        let profils = self.profils.lister();
        let noms = |p: &str| profils.iter().find(|x| x.id == p).map(|x| x.nom.clone());
        let mode_avance = mode_avance_allume(&self.dossier, moi);
        Ok(vue(&lecture, &cle, &anciennes, moi, &noms, applicable, mode_avance))
    }

    /// Ajoute une option de la personne : refusée si le MODE AVANCÉ n'est pas allumé pour le profil ouvert (relu dans
    /// ses réglages, ici, dans le cœur), si les options ne peuvent pas s'appliquer à ce jeu, ou si elle n'est pas sûre.
    /// Le journal ne dit que le numéro du jeu et des nombres, jamais la valeur.
    pub async fn options_lancement_ajouter(&self, id: i64, valeur: &str) -> Resultat<ListeOptions> {
        let j = self.jeu_visible(id).await?;
        let moi = self.actif().await.ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))?;
        if !mode_avance_allume(&self.dossier, &moi.id) {
            return Err(Erreur::Refus("Pour ajouter tes propres options, allume 🧪 Mode avancé dans tes réglages.".into()));
        }
        let avant = self.options_vues(id, &j, &moi.id).await?;
        if let Some(m) = avant.motif {
            return Err(Erreur::Refus(m));
        }
        let (cle, anciennes) = self.cles_options(id, j.installation.as_ref())?;
        let quand = crate::noyau::maintenant();
        let (n, mis_de_cote) = modifier(&self.dossier, &quand, |r| ajouter(r, &cle, &anciennes, valeur, &moi.id, &quand))?;
        if mis_de_cote {
            self.journaliser("options de lancement : fichier abîmé mis de côté, un fichier neuf est écrit");
        }
        self.journaliser(&format!("jeu {id} : option de lancement ajoutée ({n} en tout)"));
        self.options_vues(id, &j, &moi.id).await
    }

    /// Retire une option, qui que l'ait posée (permis à tous, mode avancé ou non : rien de caché ni de verrouillé).
    pub async fn options_lancement_retirer(&self, id: i64, valeur: &str) -> Resultat<ListeOptions> {
        let j = self.jeu_visible(id).await?;
        let moi = self.actif().await.ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))?;
        let (cle, anciennes) = self.cles_options(id, j.installation.as_ref())?;
        let quand = crate::noyau::maintenant();
        let (n, mis_de_cote) = modifier(&self.dossier, &quand, |r| retirer(r, &cle, &anciennes, valeur, &quand))?;
        if mis_de_cote {
            self.journaliser("options de lancement : fichier abîmé mis de côté, un fichier neuf est écrit");
        }
        self.journaliser(&format!("jeu {id} : option de lancement retirée ({n} restante(s))"));
        self.options_vues(id, &j, &moi.id).await
    }

    /// ZR1-f1 : les options SERVIES par Firehouse pour ce jeu (`triche` : la réponse `/triche` du profil ouvert), chacune
    /// avec son état sur ce PC. `version` : celle du programme du jeu (bornes de version). Rien n'est écrit.
    pub async fn options_lancement_propositions(&self, id: i64, triche: &serde_json::Value, version: Option<String>) -> Resultat<Propositions> {
        let j = self.jeu_visible(id).await?;
        Ok(self.propositions_du_jeu(id, &j, triche, version).await?.0)
    }

    async fn propositions_du_jeu(&self, id: i64, j: &JeuPc, triche: &serde_json::Value, version: Option<String>) -> Resultat<(Propositions, String, Vec<String>, bool)> {
        let (cle, anciennes) = self.cles_options(id, j.installation.as_ref())?;
        let (donnees, plateforme, installation) = (self.dossier.clone(), j.plateforme.clone(), j.installation.clone());
        let (lecture, applicable) = tauri::async_runtime::spawn_blocking(move || {
            let gog = |d: &Path, c: &str| gog_direct_accepte(d, c);
            (lire(&donnees), applicabilite(&plateforme, installation.as_ref(), &gog, systemroot().as_deref()))
        })
        .await
        .map_err(|_| Erreur::Disque("La lecture des options de lancement s'est arrêtée brutalement.".into()))?;
        let copie = j.installation.as_ref().and_then(|i| i.boutique.as_ref()).map(|b| b.source.clone());
        let p = propositions(&options_servies(triche), du_jeu(&lecture.rangement, &cle, &anciennes), copie.as_deref(), &applicable, version.as_deref());
        Ok((p, cle, anciennes, lecture.abime))
    }

    /// ZR1-f1 : pose les options cochées dans l'accord (`choisies`, parmi `proposees` : celles montrées avec une case),
    /// APRÈS le oui. Tout est recalculé ici d'après `triche` (relu par l'appelant, jamais la mémoire de l'écran) : une
    /// option qui n'est plus proposée n'est jamais posée ; une option montrée et décochée est notée refusée à sa
    /// révision. Une copie qui ne reçoit pas d'option (Epic, Amazon…) : refusée, RIEN n'est rangé. Pas de mode avancé
    /// exigé (l'accord est le oui). `source` : `firehouse:<fiche>`. Le journal ne dit que des nombres.
    pub async fn options_lancement_poser(&self, id: i64, triche: &serde_json::Value, version: Option<String>, d: &DemandePose<'_>) -> Resultat<ListeOptions> {
        let DemandePose { source, proposees, choisies, mod_lie } = *d;
        if proposees.len() > PROPOSEES_MAX || choisies.len() > proposees.len() {
            return Err(Erreur::Refus(MOTIF_POSE_DOUTEUSE.into()));
        }
        let mod_lie = match mod_lie.map(str::trim) {
            None => None,
            Some(m) if !m.is_empty() && m.chars().count() <= MOD_LIE_MAX && !m.chars().any(char::is_control) => Some(m),
            Some(_) => return Err(Erreur::Refus(MOTIF_POSE_DOUTEUSE.into())),
        };
        let j = self.jeu_visible(id).await?;
        let moi = self.actif().await.ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))?;
        let (p, cle, anciennes, _) = self.propositions_du_jeu(id, &j, triche, version).await?;
        if let Some(m) = &p.phrase {
            return Err(Erreur::Refus(m.clone()));
        }
        // Rien de montré qui soit encore proposé : rien n'est écrit (ni fichier créé, ni fichier abîmé mis de côté).
        let touchable = p.propositions.iter().any(|x| matches!(x.etat, EtatProposition::AProposer | EtatProposition::Refusee) && proposees.iter().any(|a| meme_option(a, &x.option.argument)));
        if !touchable {
            if !choisies.is_empty() {
                self.journaliser(&format!("jeu {id} : options de lancement de Firehouse, 0 ajoutée(s), {} écartée(s) (plus proposées)", choisies.len()));
            }
            return self.options_vues(id, &j, &moi.id).await;
        }
        let quand = crate::noyau::maintenant();
        let (b, mis_de_cote) = modifier(&self.dossier, &quand, |r| poser_les_choisies(r, &cle, &anciennes, &p, proposees, choisies, source, &quand, mod_lie))?;
        if mis_de_cote {
            self.journaliser("options de lancement : fichier abîmé mis de côté, un fichier neuf est écrit");
        }
        self.journaliser(&format!("jeu {id} : options de lancement de Firehouse, {} ajoutée(s), {} refusée(s), {} écartée(s)", b.posees, b.refusees, b.ignorees));
        self.options_vues(id, &j, &moi.id).await
    }

    /// L1 : met de côté le fichier abîmé des options de ce PC et repart à neuf (permis à tous : sans mode avancé).
    /// Le fichier abîmé est gardé, renommé, jamais effacé.
    pub async fn options_lancement_repartir(&self, id: i64) -> Resultat<ListeOptions> {
        let j = self.jeu_visible(id).await?;
        let moi = self.actif().await.ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))?;
        let (donnees, quand) = (self.dossier.clone(), crate::noyau::maintenant());
        let fait = tauri::async_runtime::spawn_blocking(move || repartir_a_neuf(&donnees, &quand))
            .await
            .map_err(|_| Erreur::Disque("La mise de côté du fichier des options s'est arrêtée brutalement.".into()))??;
        if fait {
            self.journaliser("options de lancement : fichier abîmé mis de côté à la demande, on repart à neuf");
        }
        self.options_vues(id, &j, &moi.id).await
    }

    /// Les options d'un jeu pour CE lancement, relues dans le fichier, et les avis à donner APRÈS le départ du jeu.
    /// Ce qui est écarté est noté au journal (des nombres). Le fichier abîmé n'est dit qu'UNE fois par session
    /// ([`AVIS_FICHIER_ABIME`]) ; des options non sûres donnent [`AVIS_IGNOREES`].
    pub(crate) fn options_du_lancement(&self, id: i64, i: &Installation) -> (Vec<String>, Vec<&'static str>) {
        let (cle, anciennes) = match self.cles_options(id, Some(i)) {
            Ok(c) => c,
            Err(_) => (cle_du_jeu(id, Some(i)), vec![]),
        };
        let p = pour_le_lancement(&lire(&self.dossier), &cle, &anciennes);
        let mut avis = Vec::new();
        if p.abime {
            self.journaliser(&format!("jeu {id} : fichier des options de lancement abîmé, aucune option appliquée"));
            if abime_a_dire(&self.dossier) {
                avis.push(AVIS_FICHIER_ABIME);
            }
        }
        if p.ignorees > 0 {
            self.journaliser(&format!("jeu {id} : {} option(s) de lancement ignorée(s) (non sûre(s))", p.ignorees));
            avis.push(AVIS_IGNOREES);
        }
        (p.valides, avis)
    }

    /// Le lanceur NATIF de la partie (`i.lanceur`, jamais un émulateur) avec les options du jeu, si cette voie les
    /// accepte ; sinon le lanceur tel quel, noté au journal, et [`AVIS_NON_APPLIQUEES`]. Rend aussi le NOMBRE
    /// d'options ajoutées (L6 : le journal « ajoutée(s) » ne s'écrit qu'une fois le jeu parti, par l'appelant) et les
    /// avis à donner après le départ.
    pub(crate) fn lanceur_natif_de_la_partie(&self, id: i64, plateforme: &str, i: &Installation, l: &Lanceur) -> (Lanceur, usize, Vec<&'static str>) {
        let (options, mut avis) = self.options_du_lancement(id, i);
        if options.is_empty() {
            return (l.clone(), 0, avis);
        }
        match voie_native(plateforme, l, Path::new(&i.dossier), systemroot().as_deref()) {
            Ok(()) => (lanceur_avec_options(l, &options), options.len(), avis),
            Err(_) => {
                self.journaliser(&format!("jeu {id} : {} option(s) de lancement non appliquée(s) (lanceur sans option possible)", options.len()));
                avis.push(AVIS_NON_APPLIQUEES);
                (l.clone(), 0, avis)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use crate::jeux_pc::{Etat, LancementBoutique};
    use crate::noyau::Connexion;

    fn lanceur(programme: &str, arguments: &[&str]) -> Lanceur {
        Lanceur { programme: programme.into(), arguments: arguments.iter().map(|a| a.to_string()).collect(), dossier: String::new() }
    }

    fn installation(dossier: &str, lanceur: Option<Lanceur>, fichier: Option<&str>, boutique: Option<(&str, &str)>) -> Installation {
        Installation {
            dossier: dossier.into(),
            methode: crate::installation::Methode::Aucune,
            lanceur,
            fichier_du_jeu: fichier.map(String::from),
            installe_le: "1".into(),
            versions: vec![],
            boutique: boutique.map(|(s, c)| LancementBoutique { source: s.into(), cle: c.into() }),
            extraits: vec![],
        }
    }

    #[test]
    fn la_validation_n_accepte_que_des_jetons_surs() {
        for ok in ["-nomovies", "-dx11", "+set", "fs_game=mod", "-width=1920", "/nosplash", "a", "-config:C:/x", "x.y_z"] {
            assert_eq!(valider(ok), Ok(()), "{ok}");
        }
        assert_eq!(valider(&"a".repeat(64)), Ok(()));
        assert!(valider(&"a".repeat(65)).is_err(), "65 caractères : trop long");
        assert!(valider("").is_err(), "vide");
        for non in ["-a b", "\"-x\"", "'x'", "a\nb", "a\rb", "%PATH%", "a&b", "a|b", "a^b", "a<b", "a>b", "é", "a\tb", "a\\b", "a;b", "a\u{0}b", "$x", "a`b", "(x)", "a,b", "a*b", "a?b", "a!b"] {
            assert!(valider(non).is_err(), "« {non:?} » doit être refusée");
        }
        assert!(valider("-a b").unwrap_err().contains("espace"));
        assert!(valider("a&b").unwrap_err().contains("« & »"));
    }

    #[test]
    fn la_cle_d_un_jeu_de_boutique_est_stable_et_celle_d_un_jeu_son_numero() {
        let i = installation("D:/x", None, None, Some(("gog", "1207658924")));
        assert_eq!(cle_du_jeu(crate::ludotheque::id_boutique("gog", "1207658924"), Some(&i)), "boutique:gog:1207658924");
        assert_eq!(cle_du_jeu(110, Some(&installation("D:/x", None, None, None))), "jeu:110");
        assert_eq!(cle_du_jeu(110, None), "jeu:110");
        assert_eq!(cles_anciennes(110, &[(42, 110), (7, 9), (110, 110)]), vec!["jeu:42".to_string()]);
    }

    #[test]
    fn ajouter_retirer_et_huit_options_au_plus() {
        let mut r = Rangement::default();
        assert_eq!(ajouter(&mut r, "jeu:1", &[], "-nomovies", "seb-1234", "10"), Ok(1));
        assert_eq!(ajouter(&mut r, "jeu:1", &[], "-nomovies", "seb-1234", "11"), Err("Cette option est déjà là.".into()));
        assert!(ajouter(&mut r, "jeu:1", &[], "-a b", "seb-1234", "11").is_err(), "jamais une option non sûre");
        for k in 2..=8 {
            assert_eq!(ajouter(&mut r, "jeu:1", &[], &format!("-o{k}"), "lea-1", "12"), Ok(k));
        }
        assert!(ajouter(&mut r, "jeu:1", &[], "-o9", "seb-1234", "13").unwrap_err().contains("au plus 8"));
        let o = &r.jeux["jeu:1"].options[0];
        assert_eq!((o.valeur.as_str(), o.origine, o.auteur.as_str(), o.date.as_str()), ("-nomovies", Origine::Personne, "seb-1234", "10"));
        // Retirer : permis pour toute option ; une option absente est refusée.
        assert_eq!(retirer(&mut r, "jeu:1", &[], "-o5", "14"), Ok(7));
        assert!(retirer(&mut r, "jeu:1", &[], "-o5", "14").is_err());
        for v in ["-nomovies", "-o2", "-o3", "-o4", "-o6", "-o7", "-o8"] {
            retirer(&mut r, "jeu:1", &[], v, "15").unwrap();
        }
        assert!(r.jeux.is_empty(), "un jeu sans option ni retrait de Frogtend ne laisse rien");
    }

    #[test]
    fn une_option_de_frogtend_retiree_n_est_jamais_reposee_en_silence() {
        let mut r = Rangement::default();
        assert_eq!(poser_frogtend(&mut r, "boutique:gog:1", &[], "-nointro", 1, "firehouse:31613", "1"), Ok(true));
        assert_eq!(poser_frogtend(&mut r, "boutique:gog:1", &[], "-NoIntro", 1, "firehouse:31613", "2"), Ok(false), "déjà là (sans la casse)");
        let o = &r.jeux["boutique:gog:1"].options[0];
        assert_eq!((o.origine, o.revision, o.source.as_deref()), (Origine::Frogtend, Some(1), Some("firehouse:31613")));
        retirer(&mut r, "boutique:gog:1", &[], "-NOINTRO", "3").unwrap();
        let n = &r.jeux["boutique:gog:1"].retirees[0];
        assert_eq!((n.valeur.as_str(), n.revision_du_non()), ("-nointro", 1), "le retrait est retenu, avec la révision acceptée");
        assert!(r.jeux["boutique:gog:1"].options.is_empty());
        // Jamais reposée en silence : seules les propositions (après un oui) la reposent ; à la même révision, elle est
        // « refusée » (montrée décochée).
        let servie = servie("-nointro", true, 1);
        let p = propositions(std::slice::from_ref(&servie), r.jeux.get("boutique:gog:1"), Some("gog"), &Ok(()), None);
        assert_eq!(p.propositions[0].etat, EtatProposition::Refusee);
        // La personne peut la remettre elle-même.
        assert_eq!(ajouter(&mut r, "boutique:gog:1", &[], "-nointro", "seb-1", "5"), Ok(1));
        assert!(ajouter(&mut r, "boutique:gog:1", &[], "-NOINTRO", "seb-1", "5").unwrap_err().contains("déjà là"), "doublon sans la casse");
    }

    #[test]
    fn les_options_d_un_ancien_numero_suivent_la_fiche_reunie() {
        let mut r = Rangement::default();
        ajouter(&mut r, "jeu:42", &[], "-nomovies", "seb-1", "1").unwrap();
        let anciennes = cles_anciennes(110, &[(42, 110)]);
        let l = Lecture { rangement: r.clone(), abime: false };
        assert_eq!(pour_le_lancement(&l, "jeu:110", &anciennes).valides, vec!["-nomovies".to_string()]);
        ajouter(&mut r, "jeu:110", &anciennes, "-dx11", "seb-1", "2").unwrap();
        assert!(!r.jeux.contains_key("jeu:42"), "reprises sous le nouveau numéro");
        assert_eq!(r.jeux["jeu:110"].options.len(), 2);
    }

    #[test]
    fn au_lancement_une_option_douteuse_est_ignoree_et_comptee() {
        // Un fichier retouché à la main : une option non sûre, un doublon, et trop d'options.
        let mut r = Rangement::default();
        let o = |v: &str| OptionRangee { valeur: v.into(), origine: Origine::Personne, source: None, auteur: "x".into(), date: "1".into(), revision: None, mod_lie: None };
        let mut liste = vec![o("-ok"), o("-a b"), o("& calc"), o("-OK")];
        liste.extend((1..=9).map(|k| o(&format!("-v{k}"))));
        r.jeux.insert("jeu:1".into(), OptionsDuJeu { options: liste, retirees: vec![] });
        let p = pour_le_lancement(&Lecture { rangement: r, abime: false }, "jeu:1", &[]);
        assert_eq!(p.valides.len(), OPTIONS_MAX);
        assert_eq!(p.valides[0], "-ok");
        assert!(p.valides.iter().all(|v| valider(v).is_ok()));
        assert_eq!(p.ignorees, 13 - OPTIONS_MAX, "2 non sûres + 1 doublon + 2 de trop");
        // Un jeu sans option : rien à signaler.
        let vide = pour_le_lancement(&Lecture::default(), "jeu:2", &[]);
        assert_eq!(vide, PourLeLancement::default());
    }

    #[test]
    fn un_fichier_abime_n_applique_rien_et_est_mis_de_cote_jamais_efface() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(fichier(d.path()), b"{ pas du json").unwrap();
        let l = lire(d.path());
        assert!(l.abime);
        let p = pour_le_lancement(&l, "jeu:1", &[]);
        assert!(p.valides.is_empty() && p.abime);
        // Un ajout le met de côté (renommé), puis écrit un fichier neuf.
        let (n, cote) = modifier(d.path(), "77", |r| ajouter(r, "jeu:1", &[], "-nomovies", "seb-1", "77")).unwrap();
        assert_eq!((n, cote), (1, true));
        assert_eq!(std::fs::read(d.path().join("options-lancement.abime-77.json")).unwrap(), b"{ pas du json", "la preuve est gardée");
        let relu = lire(d.path());
        assert!(!relu.abime);
        assert_eq!(relu.rangement.jeux["jeu:1"].options[0].valeur, "-nomovies");
        assert!(!d.path().join("options-lancement.json.tmp").exists(), "jamais un provisoire laissé");
        // Un refus (option non sûre) n'écrit rien.
        let avant = std::fs::read(fichier(d.path())).unwrap();
        assert!(matches!(modifier(d.path(), "78", |r| ajouter(r, "jeu:1", &[], "a&b", "seb-1", "78")), Err(Erreur::Refus(_))));
        assert_eq!(std::fs::read(fichier(d.path())).unwrap(), avant);
        // Un fichier trop gros est abîmé (jamais lu en entier).
        let gros = std::fs::File::create(fichier(d.path())).unwrap();
        gros.set_len(TAILLE_MAX_FICHIER + 1).unwrap();
        drop(gros);
        assert!(lire(d.path()).abime);
        // Absent : rien, pas abîmé.
        let vide = tempfile::tempdir().unwrap();
        assert_eq!(lire(vide.path()), Lecture::default());
    }

    #[test]
    fn la_voie_native_refuse_cmd_explorer_windows_et_les_emulateurs() {
        let w = Path::new("C:/Windows");
        let dune = Path::new("D:/Jeux/Dune");
        let x = Path::new("D:/Jeux/x");
        assert_eq!(voie_native("Windows", &lanceur("D:/Jeux/Dune/dune.exe", &[]), dune, Some(w)), Ok(()));
        assert_eq!(voie_native("Windows", &lanceur("D:/Jeux/Dune/bin/x64/dune.exe", &[]), dune, Some(w)), Ok(()), "plus bas dans le dossier du jeu");
        assert_eq!(voie_native("Windows", &lanceur("cmd.exe", &["/C", "D:/Jeux/x/jeu.bat"]), x, Some(w)), Err(MOTIF_SYSTEME.into()));
        assert_eq!(voie_native("Windows", &lanceur("explorer.exe", &["D:/Jeux/x/jeu.lnk"]), x, Some(w)), Err(MOTIF_SYSTEME.into()));
        assert_eq!(voie_native("Windows", &lanceur("C:/Windows/System32/CMD.EXE", &[]), x, Some(w)), Err(MOTIF_SYSTEME.into()));
        assert_eq!(voie_native("Windows", &lanceur("C:/Windows/System32/rundll32.exe", &[]), x, Some(w)), Err(MOTIF_SYSTEME.into()));
        assert_eq!(voie_native("Windows", &lanceur("D:/Jeux/x/jeu.bat", &[]), x, Some(w)), Err(MOTIF_SYSTEME.into()), "un .bat lancé seul non plus");
        assert_eq!(voie_native("Windows", &lanceur("D:/Jeux/x/jeu.lnk", &[]), x, Some(w)), Err(MOTIF_SYSTEME.into()));
        assert_eq!(voie_native("MS-DOS", &lanceur("D:/Jeux/Dune/DOSBox.exe", &[]), dune, Some(w)), Err(MOTIF_EMULATEUR.into()));
    }

    #[test]
    fn la_voie_native_refuse_un_programme_hors_du_dossier_du_jeu() {
        // S2 (relecture du 18/12) : un lanceur choisi hors du jeu (PowerShell, un autre jeu…) ne reçoit jamais d'option.
        let w = Some(Path::new("C:/Windows"));
        let dune = Path::new("D:/Jeux/Dune");
        let hors = |p: &str| voie_native("Windows", &lanceur(p, &[]), dune, w);
        assert_eq!(hors("C:/Program Files/PowerShell/7/pwsh.exe"), Err(MOTIF_HORS_DOSSIER.into()));
        assert_eq!(hors("D:/Jeux/Dune2/dune2.exe"), Err(MOTIF_HORS_DOSSIER.into()), "un dossier voisin au nom proche n'est pas le jeu");
        assert_eq!(hors("D:/Jeux/Dune/../Autre/jeu.exe"), Err(MOTIF_HORS_DOSSIER.into()), "jamais de « .. »");
        assert_eq!(hors("dune.exe"), Err(MOTIF_HORS_DOSSIER.into()), "un chemin relatif n'est jamais deviné");
        assert_eq!(voie_native("Windows", &lanceur("D:/Jeux/Dune/dune.exe", &[]), Path::new(""), w), Err(MOTIF_HORS_DOSSIER.into()), "dossier du jeu inconnu");
        assert_eq!(hors("d:/jeux/dune/DUNE.EXE"), Ok(()), "sans casse");
        // Par l'applicabilité (ce que voit la fenêtre) : le même motif.
        let pwsh = installation("D:/Jeux/Dune", Some(lanceur("C:/Program Files/PowerShell/7/pwsh.exe", &["-File", "D:/Jeux/Dune/go.ps1"])), None, None);
        assert_eq!(applicabilite("Windows", Some(&pwsh), &|_: &Path, _: &str| Ok(()), w), Err(MOTIF_HORS_DOSSIER.into()));
    }

    #[test]
    fn applicabilite_dit_pour_chaque_voie_si_et_pourquoi() {
        let oui = |_: &Path, _: &str| Ok(());
        let non = |_: &Path, _: &str| Err("Ce jeu GOG se lance par GOG Galaxy (ou par Windows) : Frogtend ne peut pas y ajouter d'option.".to_string());
        let w = Some(Path::new("C:/Windows"));
        let natif = installation("D:/J", Some(lanceur("D:/J/jeu.exe", &[])), None, None);
        assert_eq!(applicabilite("Windows", Some(&natif), &non, w), Ok(()));
        assert!(applicabilite("Windows", None, &non, w).unwrap_err().contains("Installe d'abord"));
        let bat = installation("D:/J", Some(lanceur("cmd.exe", &["/C", "D:/J/jeu.bat"])), None, None);
        assert_eq!(applicabilite("Windows", Some(&bat), &oui, w), Err(MOTIF_SYSTEME.into()));
        let emu = installation("D:/J", None, Some("jeu.sfc"), None);
        assert_eq!(applicabilite("Super Nintendo Entertainment System", Some(&emu), &oui, w), Err(MOTIF_EMULATEUR.into()));
        assert!(applicabilite("Windows", Some(&installation("D:/J", None, None, None)), &oui, w).unwrap_err().contains("Choisis d'abord"));
        let gog = installation("D:/J", None, None, Some(("gog", "1")));
        assert_eq!(applicabilite("Windows", Some(&gog), &oui, w), Ok(()), "GOG avec sa tâche directe");
        assert!(applicabilite("Windows", Some(&gog), &non, w).unwrap_err().contains("GOG Galaxy"), "GOG sans tâche directe : secours");
        let b = |s: &str| installation("D:/J", None, None, Some((s, "x")));
        assert_eq!(applicabilite("Windows", Some(&b("epic")), &oui, w), Err("Epic Games ne permet pas à Frogtend d'ajouter une option à ce jeu.".into()));
        assert!(applicabilite("Windows", Some(&b("steam")), &oui, w).unwrap_err().contains("pas encore"));
        for (s, nom) in [("uplay", "Ubisoft Connect"), ("amazon", "Amazon Games"), ("xboxone", "Xbox"), ("battlenet", "Battle.net")] {
            assert_eq!(applicabilite("Windows", Some(&b(s)), &oui, w), Err(format!("{nom} ne permet pas à Frogtend d'ajouter une option à ce jeu.")));
        }
    }

    #[test]
    fn l_application_ajoute_apres_les_arguments_existants() {
        let l = lanceur("D:/J/jeu.exe", &["-existant"]);
        let opts = vec!["-nomovies".to_string(), "-dx11".to_string(), "a b".to_string()];
        let a = lanceur_avec_options(&l, &opts);
        assert_eq!(a.arguments, vec!["-existant", "-nomovies", "-dx11"], "après, et jamais une option non sûre");
        assert_eq!((a.programme.as_str(), a.dossier.as_str()), ("D:/J/jeu.exe", ""));
        // La ligne de Rust : chaque jeton sûr passe tel quel, sans guillemets (rien ne lance de programme ici).
        let mut c = std::process::Command::new(&a.programme);
        c.args(&a.arguments);
        assert_eq!(c.get_args().map(|x| x.to_string_lossy().to_string()).collect::<Vec<_>>(), vec!["-existant", "-nomovies", "-dx11"]);
        // GOG direct : la ligne brute, options après, séparées par une espace.
        assert_eq!(arguments_gog_avec_options("-launcher", &opts).as_deref(), Some("-launcher -nomovies -dx11"));
        assert_eq!(arguments_gog_avec_options("", &opts).as_deref(), Some("-nomovies -dx11"));
        assert_eq!(arguments_gog_avec_options("-a  ", &["\"x\" & calc".to_string()]).as_deref(), Some("-a  "), "rien de non sûr n'entre dans une ligne brute");
    }

    #[test]
    fn une_ligne_gog_aux_guillemets_impairs_ne_recoit_rien() {
        // L5 : une option ajoutée après un guillemet ouvert tomberait DANS l'argument entre guillemets.
        let opts = vec!["-nomovies".to_string()];
        assert!(guillemets_equilibres("") && guillemets_equilibres("-a \"b c\"") && !guillemets_equilibres("-path \"D:/J"));
        assert_eq!(arguments_gog_avec_options("-path \"D:/J", &opts), None);
        assert_eq!(arguments_gog_avec_options("-path \"D:/J x\"", &opts).as_deref(), Some("-path \"D:/J x\" -nomovies"));
        // Sans option sûre à ajouter : la ligne d'origine, telle quelle, même impaire.
        assert_eq!(arguments_gog_avec_options("-path \"D:/J", &[]).as_deref(), Some("-path \"D:/J"));
        // La fenêtre le dit d'avance (tâche GOG relue sur le disque).
        let d = tempfile::tempdir().unwrap();
        let info = |args: &str| format!(r#"{{"gameId":"77","playTasks":[{{"isPrimary":true,"category":"game","type":"FileTask","path":"jeu.exe","arguments":{}}}]}}"#, serde_json::to_string(args).unwrap());
        std::fs::write(d.path().join("jeu.exe"), b"x").unwrap();
        std::fs::write(d.path().join("goggame-77.info"), info("-path \"D:/J")).unwrap();
        assert_eq!(gog_direct_accepte(d.path(), "77"), Err(MOTIF_GUILLEMETS_GOG.into()));
        std::fs::write(d.path().join("goggame-77.info"), info("-a \"b c\"")).unwrap();
        assert_eq!(gog_direct_accepte(d.path(), "77"), Ok(()));
    }

    #[test]
    fn le_mode_avance_se_lit_dans_les_reglages_du_profil_eteint_d_office() {
        let d = tempfile::tempdir().unwrap();
        assert!(!mode_avance_allume(d.path(), "seb-1"), "absent : éteint");
        std::fs::create_dir_all(d.path().join("profils")).unwrap();
        std::fs::write(d.path().join("profils").join("seb-1.json"), br#"{"reglages":{"apparence":{}}}"#).unwrap();
        assert!(!mode_avance_allume(d.path(), "seb-1"));
        std::fs::write(d.path().join("profils").join("seb-1.json"), br#"{"reglages":{"avance":{"actif":true}}}"#).unwrap();
        assert!(mode_avance_allume(d.path(), "seb-1"));
        assert!(!mode_avance_allume(d.path(), "lea-2"), "chacun dans SON profil");
        assert!(!mode_avance_allume(d.path(), "../seb-1"), "jamais un chemin");
        std::fs::write(d.path().join("profils").join("seb-1.json"), b"abime").unwrap();
        assert!(!mode_avance_allume(d.path(), "seb-1"));
    }

    #[test]
    fn les_avis_sont_des_mots_connus() {
        for a in [AVIS_IGNOREES, AVIS_NON_APPLIQUEES, AVIS_DEJA_LANCEE, AVIS_FICHIER_ABIME] {
            assert!(est_avis(a), "{a}");
        }
        for v in ["galaxy", "game", "principale", "registre", ""] {
            assert!(!est_avis(v), "{v} est une voie GOG, pas un avis");
        }
    }

    /// Un Noyau simulé (Dune, 110, visible) installé comme un jeu PC : `lanceur` est son programme (jamais lancé).
    async fn noyau_jeu_pc(lanceur_du_jeu: impl FnOnce(&Path) -> Lanceur) -> (tempfile::TempDir, Noyau, String, Installation) {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(&d.path().join("app"), Box::new(CoffreMemoire::default())).unwrap();
        let moi = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&moi, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        let dossier = d.path().join("Jeux").join("Dune");
        std::fs::create_dir_all(&dossier).unwrap();
        let l = lanceur_du_jeu(&dossier);
        let i = installation(&dossier.to_string_lossy(), Some(l), None, None);
        n.registre()
            .ajouter(&JeuPc {
                id: 110,
                version: 200,
                titre: "Dune".into(),
                plateforme: "Windows".into(),
                dossier: dossier.to_string_lossy().into(),
                etat: Etat::Telecharge,
                total: 0,
                fichiers: vec![],
                message: None,
                ajoute_le: "1".into(),
                ajoute_par: moi.clone(),
                installation: Some(i.clone()),
                temps_jeu: 0,
                derniere_partie: None,
            })
            .unwrap();
        n.registre().changer_installation(110, Some(&i)).unwrap();
        (d, n, moi, i)
    }

    fn allumer_mode_avance(n: &Noyau, profil: &str, oui: bool) {
        std::fs::create_dir_all(n.dossier.join("profils")).unwrap();
        std::fs::write(n.dossier.join("profils").join(format!("{profil}.json")), format!(r#"{{"reglages":{{"avance":{{"actif":{oui}}}}}}}"#)).unwrap();
    }

    #[tokio::test]
    async fn par_le_noyau_ajout_refuse_sans_mode_avance_puis_applique_au_lancement_natif() {
        let (_d, n, moi, i) = noyau_jeu_pc(|d| {
            std::fs::write(d.join("dune.exe"), b"pas un vrai programme").unwrap();
            Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec!["-existant".into()], dossier: d.to_string_lossy().into() }
        })
        .await;
        // Mode avancé éteint (d'office) : refusé, dit en français ; retirer et lister restent permis.
        let refus = n.options_lancement_ajouter(110, "-nomovies").await;
        assert!(matches!(&refus, Err(Erreur::Refus(m)) if m.contains("Mode avancé")), "{refus:?}");
        let l = n.options_lancement_lister(110).await.unwrap();
        assert!(l.applicable && !l.mode_avance && l.options.is_empty() && l.motif.is_none());
        // Allumé pour CE profil : ajouté, noté avec son auteur.
        allumer_mode_avance(&n, &moi, true);
        assert!(matches!(n.options_lancement_ajouter(110, "a b").await, Err(Erreur::Refus(_))), "le cœur revalide");
        let l = n.options_lancement_ajouter(110, "-nomovies").await.unwrap();
        assert_eq!(l.options.len(), 1);
        let o = &l.options[0];
        assert!(o.de_moi && o.valide && o.origine == Origine::Personne && o.auteur.as_deref() == Some("Seb"));
        // Rangé POUR LE PC (données de Frogtend), jamais dans le dossier du profil.
        assert!(n.dossier.join(FICHIER).is_file());
        assert!(!n.dossier.join("profils").join(&moi).join(FICHIER).exists());
        // Au lancement : relu dans le fichier, ajouté APRÈS les arguments existants (rien n'est lancé ici).
        let (lancee, posees, avis) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert_eq!(lancee.arguments, vec!["-existant", "-nomovies"]);
        assert_eq!(posees, 1);
        assert!(avis.is_empty(), "rien à signaler");
        // Le journal : des nombres, jamais la valeur ; « ajoutée(s) à la ligne du jeu » n'est écrit qu'une fois le jeu
        // parti, par `jouer` (L6) : jamais ici, avant le démarrage.
        let journal = std::fs::read_to_string(n.dossier.join("journal.txt")).unwrap();
        assert!(journal.contains("jeu 110 : option de lancement ajoutée (1 en tout)"), "{journal}");
        assert!(!journal.contains("à la ligne du jeu"), "rien d'annoncé avant le démarrage : {journal}");
        assert!(!journal.contains("nomovies"), "jamais la valeur au journal : {journal}");
        // Retirer : permis même mode avancé éteint.
        allumer_mode_avance(&n, &moi, false);
        let l = n.options_lancement_retirer(110, "-nomovies").await.unwrap();
        assert!(l.options.is_empty());
        let (lancee, posees, _) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert_eq!((lancee.arguments, posees), (vec!["-existant".to_string()], 0));
        assert!(!std::fs::read_to_string(n.dossier.join("journal.txt")).unwrap().contains("nomovies"));
    }

    #[tokio::test]
    async fn par_le_noyau_un_lanceur_bat_ne_recoit_jamais_d_option() {
        let (_d, n, moi, i) = noyau_jeu_pc(|d| {
            std::fs::write(d.join("jeu.bat"), b"@echo off\r\n").unwrap();
            Lanceur { programme: "cmd.exe".into(), arguments: vec!["/C".into(), d.join("jeu.bat").to_string_lossy().into()], dossier: d.to_string_lossy().into() }
        })
        .await;
        allumer_mode_avance(&n, &moi, true);
        // L'ajout est refusé : le motif clair.
        let refus = n.options_lancement_ajouter(110, "-nomovies").await;
        assert!(matches!(&refus, Err(Erreur::Refus(m)) if m == MOTIF_SYSTEME), "{refus:?}");
        let l = n.options_lancement_lister(110).await.unwrap();
        assert!(!l.applicable && l.motif.as_deref() == Some(MOTIF_SYSTEME));
        // Une option rangée quand même (fichier d'une autre version, lanceur changé depuis) : jamais appliquée, et dit.
        modifier(&n.dossier, "1", |r| ajouter(r, "jeu:110", &[], "-nomovies", &moi, "1")).unwrap();
        let (lancee, posees, avis) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert_eq!(lancee, *i.lanceur.as_ref().unwrap(), "la ligne cmd /C reste exactement la même");
        assert_eq!((posees, avis), (0, vec![AVIS_NON_APPLIQUEES]));
    }

    #[tokio::test]
    async fn par_le_noyau_un_fichier_abime_est_signale_au_lancement() {
        let (_d, n, _moi, i) = noyau_jeu_pc(|d| Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: String::new() }).await;
        std::fs::write(n.dossier.join(FICHIER), b"\xff\xfe abime").unwrap();
        let (lancee, _, avis) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert!(lancee.arguments.is_empty());
        assert_eq!(avis, vec![AVIS_FICHIER_ABIME], "une phrase propre au fichier abîmé");
        // L1 : dit UNE fois par session, jamais à chaque partie.
        let (_, _, avis) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert!(avis.is_empty(), "déjà dit : {avis:?}");
        assert!(n.options_lancement_lister(110).await.unwrap().abime);
        assert!(std::fs::read_to_string(n.dossier.join("journal.txt")).unwrap().contains("jeu 110 : fichier des options de lancement abîmé"));
        // « Repartir à neuf » (permis à tous, mode avancé éteint) : mis de côté, jamais effacé.
        let l = n.options_lancement_repartir(110).await.unwrap();
        assert!(!l.abime && l.options.is_empty());
        let cotes: Vec<_> = std::fs::read_dir(&n.dossier).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|f| f.starts_with("options-lancement.abime-")).collect();
        assert_eq!(cotes.len(), 1, "{cotes:?}");
        assert_eq!(std::fs::read(n.dossier.join(&cotes[0])).unwrap(), b"\xff\xfe abime", "la preuve est gardée");
        assert!(!n.dossier.join(FICHIER).exists());
        assert!(!n.options_lancement_repartir(110).await.unwrap().abime, "rien d'abîmé : rien n'est touché");
        // Un NOUVEAU fichier abîmé, plus tard dans la session, est dit de nouveau.
        std::fs::write(n.dossier.join(FICHIER), b"pas du json").unwrap();
        let (_, _, avis) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert_eq!(avis, vec![AVIS_FICHIER_ABIME]);
    }

    #[tokio::test]
    async fn par_le_noyau_un_programme_hors_du_jeu_ne_recoit_pas_d_option() {
        // S2 : un lanceur choisi hors du dossier du jeu (ici un programme d'un AUTRE dossier) : refus dit, et rien au
        // lancement.
        let (d, n, moi, i) = noyau_jeu_pc(|d| {
            let ailleurs = d.parent().unwrap().join("Outils");
            std::fs::create_dir_all(&ailleurs).unwrap();
            Lanceur { programme: ailleurs.join("pwsh.exe").to_string_lossy().into(), arguments: vec![], dossier: d.to_string_lossy().into() }
        })
        .await;
        allumer_mode_avance(&n, &moi, true);
        let refus = n.options_lancement_ajouter(110, "-nomovies").await;
        assert!(matches!(&refus, Err(Erreur::Refus(m)) if m == MOTIF_HORS_DOSSIER), "{refus:?}");
        assert_eq!(n.options_lancement_lister(110).await.unwrap().motif.as_deref(), Some(MOTIF_HORS_DOSSIER));
        modifier(&n.dossier, "1", |r| ajouter(r, "jeu:110", &[], "-nomovies", &moi, "1")).unwrap();
        let (lancee, posees, avis) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert_eq!((lancee.arguments.len(), posees, avis), (0, 0, vec![AVIS_NON_APPLIQUEES]));
        drop(d);
    }

    #[tokio::test]
    async fn par_le_noyau_un_jeu_d_une_autre_personne_est_refuse() {
        // L4 : un jeu du registre que ce profil ne voit pas (importé par quelqu'un d'autre) : ni lister, ni ajouter,
        // ni retirer, ni repartir.
        let (_d, n, moi, i) = noyau_jeu_pc(|d| Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: String::new() }).await;
        allumer_mode_avance(&n, &moi, true);
        let mut autre = n.registre().jeu(110).unwrap().unwrap();
        autre.id = -77;
        autre.installation = Some(i);
        n.registre().ajouter(&autre).unwrap();
        assert!(matches!(n.options_lancement_lister(-77).await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.options_lancement_ajouter(-77, "-nomovies").await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.options_lancement_retirer(-77, "-nomovies").await, Err(Erreur::Introuvable(_))));
        assert!(matches!(n.options_lancement_repartir(-77).await, Err(Erreur::Introuvable(_))));
        assert!(!n.dossier.join(FICHIER).exists(), "rien d'écrit");
    }

    // --- ZR1-f1 : les options servies par Firehouse (contrat 1.74) ---

    /// Le relevé RÉEL du 21/12 (lecture seule) : AoE IV 31497 (`-nomovies`, conseillée) et Cyberpunk 31613
    /// (`-skipStartScreen` conseillée, `-modded` au choix ; le mod « Bypass REDlauncher » porte `options_liees`).
    const AOE4: &str = include_str!("../../fixtures/contrat174/recherche-aoe4.json");
    const CYBERPUNK: &str = include_str!("../../fixtures/contrat174/recherche-cyberpunk.json");

    fn reel(t: &str) -> serde_json::Value {
        serde_json::from_str(t).unwrap()
    }

    fn servie(argument: &str, conseille: bool, revision: u64) -> OptionServie {
        OptionServie {
            argument: argument.into(),
            titre_fr: "Un titre".into(),
            pourquoi_fr: String::new(),
            effets_fr: vec![],
            conseille,
            boutiques: vec![],
            version_jeu_min: None,
            version_jeu_max: None,
            source_nom: None,
            source_url: None,
            revision,
        }
    }

    /// Une option servie en JSON (forme du contrat 1.74), `x` remplace ou ajoute des champs.
    fn json_option(argument: &str, x: serde_json::Value) -> serde_json::Value {
        let mut o = serde_json::json!({"argument": argument, "titre_fr": "Titre", "pourquoi_fr": "Pourquoi", "effets_fr": [], "conseille": true, "boutiques": [],
            "version_jeu_min": null, "version_jeu_max": null, "source": {"nom": "pcgamingwiki", "url": "https://www.pcgamingwiki.com/wiki/X"}, "revision": 1});
        for (k, v) in x.as_object().unwrap() {
            o[k] = v.clone();
        }
        o
    }

    #[test]
    fn les_options_servies_se_lisent_dans_les_releves_reels() {
        let a = options_servies(&reel(AOE4));
        assert_eq!(a.len(), 1);
        assert_eq!((a[0].argument.as_str(), a[0].conseille, a[0].revision), ("-nomovies", true, 1));
        assert_eq!(a[0].titre_fr, "Passer les vidéos d'introduction");
        assert!(a[0].pourquoi_fr.starts_with("Le jeu démarre directement"));
        assert_eq!(a[0].source_nom.as_deref(), Some("pcgamingwiki"));
        assert_eq!(a[0].source_url.as_deref(), Some("https://www.pcgamingwiki.com/wiki/Age_of_Empires_IV#Skip_intro_video"));
        assert!(a[0].boutiques.is_empty() && a[0].version_jeu_min.is_none() && a[0].effets_fr.is_empty());
        let c = options_servies(&reel(CYBERPUNK));
        assert_eq!(c.iter().map(|o| (o.argument.as_str(), o.conseille)).collect::<Vec<_>>(), vec![("-skipStartScreen", true), ("-modded", false)]);
        // Le mod porte une liste d'ARGUMENTS (ce sont eux que l'accord du mod relie aux options servies).
        let v = reel(CYBERPUNK);
        let m = v["mods"].as_array().unwrap().iter().find(|m| m["nom"] == "Bypass REDlauncher or GOG Galaxy").unwrap();
        let liees: Vec<&str> = m["options_liees"].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
        assert!(liees.iter().all(|l| c.iter().any(|o| meme_option(&o.argument, l))), "{liees:?}");
        // Champ absent, ou d'une autre forme : aucune.
        assert!(options_servies(&serde_json::json!({"codes": []})).is_empty());
        assert!(options_servies(&serde_json::json!({"options_lancement": {"argument": "-x"}})).is_empty());
    }

    #[test]
    fn la_regle_stricte_1_62_et_le_plafond_de_64() {
        for ok in ["-nomovies", "--skip", "+set", "-dx11", "-width=1920", "-a.b_c:d+e-f", "-x", &format!("-{}", "a".repeat(63))] {
            assert!(argument_servi_valable(ok), "{ok}");
        }
        // L'expression admet « -- » + 63 caractères = 65 : refusé (côté sûr, plafond du lancement à 64).
        assert!(!argument_servi_valable(&format!("--{}", "a".repeat(63))), "65 caractères");
        assert!(argument_servi_valable(&format!("--{}", "a".repeat(62))), "64 caractères");
        for non in ["nomovies", "/nosplash", "-a/b", "-a b", "- a", "---x", "-", "--", "+", "-_x", "-é", "-x\"", "-x&calc", "+-x", "-x\n", "", "-x%y", "-x;y"] {
            assert!(!argument_servi_valable(non), "« {non:?} » doit être refusé");
        }
        // Tout argument servi valable passe aussi la règle du lancement (relue à chaque partie).
        assert!(valider(&format!("--{}", "a".repeat(62))).is_ok());
    }

    #[test]
    fn une_option_hors_regle_est_refusee_en_entier_et_les_autres_restent() {
        let l = serde_json::json!({"options_lancement": [
            json_option("-bon", serde_json::json!({})),
            json_option("/nosplash", serde_json::json!({})),
            json_option("-titre-vide", serde_json::json!({"titre_fr": "  "})),
            json_option("-titre-nombre", serde_json::json!({"titre_fr": 3})),
            json_option("-conseil-texte", serde_json::json!({"conseille": "oui"})),
            json_option("-boutique-nombre", serde_json::json!({"boutiques": [3]})),
            json_option("-boutique-chemin", serde_json::json!({"boutiques": ["../steam"]})),
            json_option("-version-mots", serde_json::json!({"version_jeu_min": "1.2 beta"})),
            json_option("-sans-revision", serde_json::json!({"revision": null})),
            json_option("-revision-negative", serde_json::json!({"revision": -1})),
            json_option("-url-http", serde_json::json!({"source": {"nom": "x", "url": "http://x"}})),
            json_option("-effets-texte", serde_json::json!({"effets_fr": "un effet"})),
            json_option("-effet-nombre", serde_json::json!({"effets_fr": ["ok", 2]})),
            serde_json::json!("-pas-un-objet"),
            json_option("-dernier", serde_json::json!({"boutiques": ["Steam", "GOG"], "version_jeu_min": "1.2", "effets_fr": ["Perte du DLC « Rewards »"]})),
        ]});
        let s = options_servies(&l);
        assert_eq!(s.iter().map(|o| o.argument.as_str()).collect::<Vec<_>>(), vec!["-bon", "-dernier"]);
        assert_eq!(s[1].boutiques, vec!["steam", "gog"], "en minuscules");
        assert_eq!(s[1].effets_fr, vec!["Perte du DLC « Rewards »"]);
        assert_eq!(s[1].version_jeu_min.as_deref(), Some("1.2"));
    }

    #[test]
    fn au_plus_huit_options_doublons_sans_casse_et_textes_plafonnes() {
        let mut l: Vec<serde_json::Value> = vec![json_option("-skipStartScreen", serde_json::json!({})), json_option("-SKIPSTARTSCREEN", serde_json::json!({}))];
        l.extend((1..=10).map(|k| json_option(&format!("-o{k}"), serde_json::json!({}))));
        let s = options_servies(&serde_json::json!({"options_lancement": l}));
        assert_eq!(s.len(), OPTIONS_MAX);
        assert_eq!(s[0].argument, "-skipStartScreen", "le premier servi est gardé, le doublon laissé");
        assert_eq!(s[7].argument, "-o7", "dans l'ordre servi");
        let long = serde_json::json!({"options_lancement": [json_option("-x", serde_json::json!({"titre_fr": "t".repeat(500), "pourquoi_fr": "p\u{0}q\n\nr".to_string() + &"p".repeat(900), "effets_fr": (0..12).map(|k| format!("effet {k}")).collect::<Vec<_>>()}))]});
        let o = &options_servies(&long)[0];
        assert_eq!(o.titre_fr.chars().count(), TITRE_MAX);
        assert_eq!(o.pourquoi_fr.chars().count(), POURQUOI_MAX);
        assert!(o.pourquoi_fr.starts_with("p q r"), "caractères de contrôle et sauts de ligne retirés : {}", &o.pourquoi_fr[..10]);
        assert_eq!(o.effets_fr.len(), EFFETS_MAX);
    }

    #[test]
    fn les_bornes_de_version_sont_numeriques_et_incluses() {
        assert!(dans_les_bornes(None, None, None), "aucune borne : toujours");
        assert!(dans_les_bornes(Some("1.7.104.0"), Some("1.6.1170"), Some("1.7.104")), "bornes incluses, zéros de fin ignorés");
        assert!(dans_les_bornes(Some("1.10"), Some("1.9"), None), "numérique, jamais alphabétique");
        assert!(!dans_les_bornes(Some("1.5"), Some("1.6"), None));
        assert!(!dans_les_bornes(Some("2.0"), None, Some("1.7.104")));
        assert!(dans_les_bornes(Some("1.6"), Some("1.6.0.0"), Some("1.6")));
        // Une borne posée et une version inconnue : non proposée.
        assert!(!dans_les_bornes(None, Some("1.0"), None));
        assert!(!dans_les_bornes(Some("inconnue"), None, Some("9")));
    }

    #[test]
    fn le_filtre_des_boutiques_et_la_copie_firehouse() {
        let b = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(copie_acceptee(&[], None) && copie_acceptee(&[], Some("gog")));
        assert!(!copie_acceptee(&b(&["steam"]), None), "une copie Firehouse n'accepte pas une autre boutique");
        assert!(copie_acceptee(&b(&["firehouse"]), None), "la clé firehouse vise les copies Firehouse");
        assert!(copie_acceptee(&b(&["steam", "firehouse"]), None));
        assert!(!copie_acceptee(&b(&["firehouse"]), Some("gog")), "la clé firehouse ne vaut pas pour une copie GOG");
        assert!(copie_acceptee(&b(&["gog", "steam"]), Some("GOG")));
        assert!(!copie_acceptee(&b(&["steam"]), Some("gog")));
        assert!(copie_acceptee(&b(&["xbox"]), Some("xboxone")));
        assert_eq!(nom_copie(Some("epic")), "Epic Games");
        assert_eq!(nom_copie(None), "Firehouse");
    }

    /// 0.275.0, essai de Seb (21/12) : l'état « à proposer » partait en `a_propose` et l'interface attend `a_proposer` :
    /// aucune option n'était proposée. Les noms envoyés doivent être EXACTEMENT ceux du type `EtatProposition` de
    /// l'interface (src/lib/api.ts), relu ici pour que les deux côtés ne divergent plus.
    #[test]
    fn les_etats_envoyes_sont_ceux_de_l_interface() {
        let api = include_str!("../../src/lib/api.ts");
        let ligne = api.lines().find(|l| l.starts_with("export type EtatProposition =")).expect("type EtatProposition de l'interface");
        let attendus: Vec<&str> = ligne.split('\'').skip(1).step_by(2).collect();
        let envoyes: Vec<String> = [EtatProposition::AProposer, EtatProposition::Posee, EtatProposition::Refusee, EtatProposition::PasPourTaCopie, EtatProposition::PasPourTaVersion]
            .iter()
            .map(|e| serde_json::to_value(e).unwrap().as_str().unwrap().to_string())
            .collect();
        assert_eq!(envoyes, attendus);
        assert_eq!(envoyes[0], "a_proposer");
    }

    #[test]
    fn les_etats_des_propositions() {
        let mut gog = servie("-gog", true, 1);
        gog.boutiques = vec!["gog".into()];
        let mut bornee = servie("-bornee", false, 1);
        bornee.version_jeu_min = Some("1.2".into());
        let liste = vec![servie("-nomovies", true, 1), gog.clone(), bornee.clone()];
        // Une copie Firehouse, version inconnue : -nomovies à proposer ; -gog pas pour cette copie ; -bornee pas pour
        // cette version (inconnue).
        let p = propositions(&liste, None, None, &Ok(()), None);
        let etats: Vec<_> = p.propositions.iter().map(|x| (x.etat, x.motif.clone())).collect();
        assert_eq!(etats, vec![(EtatProposition::AProposer, None), (EtatProposition::PasPourTaCopie, Some("Firehouse".into())), (EtatProposition::PasPourTaVersion, Some("inconnue".into()))]);
        assert!(p.phrase.is_none());
        // Une copie GOG en 1.1 : -gog à proposer, -bornee pas pour la 1.1 ; en 1.2 : à proposer.
        let p = propositions(&liste, None, Some("gog"), &Ok(()), Some("1.1"));
        assert_eq!(p.propositions[1].etat, EtatProposition::AProposer);
        assert_eq!((p.propositions[2].etat, p.propositions[2].motif.as_deref()), (EtatProposition::PasPourTaVersion, Some("1.1")));
        assert_eq!(propositions(&liste, None, Some("gog"), &Ok(()), Some("1.2")).propositions[2].etat, EtatProposition::AProposer);
        // Une copie Epic : rien pour elle, une phrase.
        let motif = "Epic Games ne permet pas à Frogtend d'ajouter une option à ce jeu.".to_string();
        let p = propositions(&liste, None, Some("epic"), &Err(motif.clone()), None);
        assert!(p.propositions.iter().all(|x| x.etat == EtatProposition::PasPourTaCopie && x.motif.as_deref() == Some("Epic Games")));
        assert_eq!(p.phrase, Some(motif.clone()));
        assert!(propositions(&[], None, Some("epic"), &Err(motif), None).phrase.is_none(), "rien de servi : rien à dire");
    }

    #[test]
    fn une_revision_plus_haute_fait_reproposer_un_refus_garde_sinon() {
        let mut r = Rangement::default();
        let c = options_servies(&reel(CYBERPUNK));
        let p = propositions(&c, None, Some("gog"), &Ok(()), None);
        // L'accord : les deux montrées, seule la conseillée cochée.
        let b = poser_les_choisies(&mut r, "boutique:gog:1", &[], &p, &["-skipStartScreen".into(), "-modded".into()], &["-skipstartscreen".into()], "firehouse:31613", "100", None).unwrap();
        assert_eq!(b, BilanPose { posees: 1, refusees: 1, ignorees: 0 });
        let o = &r.jeux["boutique:gog:1"];
        assert_eq!(o.options.iter().map(|x| (x.valeur.as_str(), x.revision)).collect::<Vec<_>>(), vec![("-skipStartScreen", Some(1))]);
        assert_eq!(o.retirees.iter().map(|x| (x.valeur.as_str(), x.revision)).collect::<Vec<_>>(), vec![("-modded", Some(1))]);
        // Relu : posée, refusée.
        let p = propositions(&c, r.jeux.get("boutique:gog:1"), Some("gog"), &Ok(()), None);
        assert_eq!(p.propositions.iter().map(|x| x.etat).collect::<Vec<_>>(), vec![EtatProposition::Posee, EtatProposition::Refusee]);
        assert_eq!(p.propositions[0].posee_le.as_deref(), Some("100"));
        // Même révision : le « non » tient. Révision 2 servie : reproposée.
        let mut c2 = c.clone();
        c2[1].revision = 2;
        assert_eq!(propositions(&c2, r.jeux.get("boutique:gog:1"), Some("gog"), &Ok(()), None).propositions[1].etat, EtatProposition::AProposer);
        // Décochée de nouveau à la révision 2 : refusée à la 2 (jamais affaiblie).
        let p2 = propositions(&c2, r.jeux.get("boutique:gog:1"), Some("gog"), &Ok(()), None);
        poser_les_choisies(&mut r, "boutique:gog:1", &[], &p2, &["-modded".into()], &[], "firehouse:31613", "101", None).unwrap();
        assert_eq!(r.jeux["boutique:gog:1"].retirees[0].revision, Some(2));
        // Une option retirée après sa pose : refusée à la révision acceptée.
        retirer(&mut r, "boutique:gog:1", &[], "-skipStartScreen", "102").unwrap();
        let p = propositions(&c, r.jeux.get("boutique:gog:1"), Some("gog"), &Ok(()), None);
        assert_eq!(p.propositions[0].etat, EtatProposition::Refusee);
        // Une refusée recochée (la personne change d'avis) : posée, le « non » levé.
        let b = poser_les_choisies(&mut r, "boutique:gog:1", &[], &p, &["-skipStartScreen".into()], &["-skipStartScreen".into()], "firehouse:31613", "103", None).unwrap();
        assert_eq!(b.posees, 1);
        assert!(!r.jeux["boutique:gog:1"].retirees.iter().any(|x| meme_option(&x.valeur, "-skipStartScreen")));
    }

    #[test]
    fn la_pose_ne_touche_jamais_a_ce_qui_n_a_pas_ete_propose() {
        let mut r = Rangement::default();
        let mut liste = vec![servie("-nomovies", true, 1), servie("-gog", true, 1)];
        liste[1].boutiques = vec!["gog".into()];
        let p = propositions(&liste, None, None, &Ok(()), None);
        // « -gog » n'est pas pour une copie Firehouse ; « -inconnue » jamais servie ; « -nomovies » cochée sans avoir été
        // montrée.
        let b = poser_les_choisies(&mut r, "jeu:1", &[], &p, &["-gog".into()], &["-gog".into(), "-inconnue".into(), "-nomovies".into()], "firehouse:1", "1", None).unwrap();
        assert_eq!(b, BilanPose { posees: 0, refusees: 0, ignorees: 3 });
        assert!(r.jeux.is_empty(), "rien de rangé");
        // Plein (8 options de la personne) : refusé, dit.
        for k in 1..=8 {
            ajouter(&mut r, "jeu:1", &[], &format!("-p{k}"), "seb", "1").unwrap();
        }
        let e = poser_les_choisies(&mut r, "jeu:1", &[], &p, &["-nomovies".into()], &["-nomovies".into()], "firehouse:1", "1", None).unwrap_err();
        assert!(e.contains("au plus 8"), "{e}");
    }

    #[test]
    fn un_ancien_fichier_se_relit_et_ses_retraits_gardent_leur_non() {
        // La forme d'avant ZR1-f1 : options sans révision ; un retrait complet (avec `auteur`), sans révision.
        let ancien = br#"{"version":1,"jeux":{"boutique:gog:1":{"options":[{"valeur":"-dx11","origine":"personne","auteur":"seb-1","date":"5"}],
            "retirees":[{"valeur":"-nointro","origine":"frogtend","source":"plan:firehouse","auteur":"frogtend","date":"6"}]}}}"#;
        let d = tempfile::tempdir().unwrap();
        std::fs::write(fichier(d.path()), ancien).unwrap();
        let l = lire(d.path());
        assert!(!l.abime);
        let o = &l.rangement.jeux["boutique:gog:1"];
        assert_eq!((o.options[0].valeur.as_str(), o.options[0].revision), ("-dx11", None));
        assert_eq!((o.retirees[0].valeur.as_str(), o.retirees[0].revision, o.retirees[0].revision_du_non()), ("-nointro", None, REVISION_D_AVANT));
        // Côté sûr : le « non » d'avant tient à la révision 1, cède à la 2.
        assert_eq!(propositions(&[servie("-NoIntro", true, 1)], Some(o), Some("gog"), &Ok(()), None).propositions[0].etat, EtatProposition::Refusee);
        assert_eq!(propositions(&[servie("-nointro", true, 2)], Some(o), Some("gog"), &Ok(()), None).propositions[0].etat, EtatProposition::AProposer);
        // Réécrit : la nouvelle forme (sans `auteur` dans un retrait), et toujours relisible.
        modifier(d.path(), "7", |r| {
            refuser_frogtend(r, "boutique:gog:1", &[], "-modded", 1, "firehouse:31613", "7");
            Ok(())
        })
        .unwrap();
        let texte = std::fs::read_to_string(fichier(d.path())).unwrap();
        let v: serde_json::Value = serde_json::from_str(&texte).unwrap();
        let retirees = v["jeux"]["boutique:gog:1"]["retirees"].as_array().unwrap();
        assert!(retirees.iter().all(|x| x.get("auteur").is_none() && x.get("titre_fr").is_none()), "{texte}");
        assert_eq!(retirees[1]["revision"], 1);
        assert!(!texte.contains("Charger") && !texte.contains("titre"), "jamais un titre ni un effet dans le fichier du PC : {texte}");
    }

    #[tokio::test]
    async fn par_le_noyau_proposer_puis_poser_apres_le_oui_sans_mode_avance() {
        let (_d, n, _moi, i) = noyau_jeu_pc(|d| {
            std::fs::write(d.join("dune.exe"), b"pas un vrai programme").unwrap();
            Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: d.to_string_lossy().into() }
        })
        .await;
        let t = reel(CYBERPUNK);
        let p = n.options_lancement_propositions(110, &t, None).await.unwrap();
        assert_eq!(p.propositions.iter().map(|x| (x.option.argument.as_str(), x.etat)).collect::<Vec<_>>(), vec![("-skipStartScreen", EtatProposition::AProposer), ("-modded", EtatProposition::AProposer)]);
        assert!(!n.dossier.join(FICHIER).exists(), "lister n'écrit rien");
        // Le oui (mode avancé éteint : permis, l'accord est le oui) : la conseillée seule.
        let l = n.options_lancement_poser(110, &t, None, &DemandePose { source: "firehouse:31613", proposees: &["-skipStartScreen".into(), "-modded".into()], choisies: &["-skipStartScreen".into()], mod_lie: None }).await.unwrap();
        assert_eq!(l.options.len(), 1);
        assert!(l.options[0].origine == Origine::Frogtend && l.options[0].proposee_par_firehouse && l.options[0].auteur.is_none());
        // Au lancement : ajoutée après les arguments.
        let (lancee, posees, _) = n.lanceur_natif_de_la_partie(110, "Windows", &i, i.lanceur.as_ref().unwrap());
        assert_eq!((lancee.arguments, posees), (vec!["-skipStartScreen".to_string()], 1));
        let p = n.options_lancement_propositions(110, &t, None).await.unwrap();
        assert_eq!(p.propositions.iter().map(|x| x.etat).collect::<Vec<_>>(), vec![EtatProposition::Posee, EtatProposition::Refusee]);
        // Le journal : des nombres seulement.
        let journal = std::fs::read_to_string(n.dossier.join("journal.txt")).unwrap();
        assert!(journal.contains("jeu 110 : options de lancement de Firehouse, 1 ajoutée(s), 1 refusée(s), 0 écartée(s)"), "{journal}");
        assert!(!journal.contains("skipStartScreen") && !journal.contains("modded"), "{journal}");
    }

    #[tokio::test]
    async fn par_le_noyau_une_copie_epic_ne_recoit_rien_et_rien_n_est_range() {
        let (_d, n, _moi, i) = noyau_jeu_pc(|d| Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: String::new() }).await;
        let epic = Installation { lanceur: None, boutique: Some(LancementBoutique { source: "epic".into(), cle: "Eel".into() }), ..i };
        n.registre().changer_installation(110, Some(&epic)).unwrap();
        let t = reel(AOE4);
        let p = n.options_lancement_propositions(110, &t, None).await.unwrap();
        assert_eq!(p.propositions.len(), 1);
        assert_eq!((p.propositions[0].etat, p.propositions[0].motif.as_deref()), (EtatProposition::PasPourTaCopie, Some("Epic Games")));
        assert!(p.phrase.as_deref().is_some_and(|m| m.contains("Epic Games")));
        let e = n.options_lancement_poser(110, &t, None, &DemandePose { source: "firehouse:31497", proposees: &["-nomovies".into()], choisies: &["-nomovies".into()], mod_lie: None }).await;
        assert!(matches!(&e, Err(Erreur::Refus(m)) if m.contains("Epic Games")), "{e:?}");
        assert!(!n.dossier.join(FICHIER).exists(), "rien n'est rangé pour une copie Epic");
        // Rien de servi (ou plus rien de proposé) : la pose ne refuse rien mais n'écrit rien non plus.
        let vide = serde_json::json!({"options_lancement": []});
        assert!(n.options_lancement_propositions(110, &vide, None).await.unwrap().phrase.is_none());
        let l = n.options_lancement_poser(110, &vide, None, &DemandePose { source: "firehouse:31497", proposees: &["-nomovies".into()], choisies: &["-nomovies".into()], mod_lie: None }).await.unwrap();
        assert!(l.options.is_empty());
        assert!(!n.dossier.join(FICHIER).exists(), "aucun fichier créé");
    }

    // --- Corrections après relecture (ZR1-f1) ---

    #[tokio::test]
    async fn par_le_noyau_une_demande_douteuse_est_refusee_sans_rien_ecrire() {
        let (_d, n, _moi, _i) = noyau_jeu_pc(|d| Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: d.to_string_lossy().into() }).await;
        let t = reel(CYBERPUNK);
        let dix_sept: Vec<String> = (0..=PROPOSEES_MAX).map(|k| format!("-o{k}")).collect();
        let deux: Vec<String> = vec!["-skipStartScreen".into(), "-modded".into()];
        for (proposees, choisies, mod_lie) in [
            (dix_sept.clone(), vec![], None),
            (vec!["-skipStartScreen".to_string()], deux.clone(), None),
            (deux.clone(), vec![], Some("x\ny")),
            (deux.clone(), vec![], Some("   ")),
        ] {
            let e = n.options_lancement_poser(110, &t, None, &DemandePose { source: "firehouse:31613", proposees: &proposees, choisies: &choisies, mod_lie }).await;
            assert!(matches!(&e, Err(Erreur::Refus(m)) if m == MOTIF_POSE_DOUTEUSE), "{e:?}");
        }
        assert!(!n.dossier.join(FICHIER).exists(), "rien d'écrit");
    }

    #[tokio::test]
    async fn par_le_noyau_une_option_bornee_n_est_posee_que_dans_ses_bornes() {
        let (_d, n, _moi, _i) = noyau_jeu_pc(|d| Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: d.to_string_lossy().into() }).await;
        let t = serde_json::json!({"options_lancement": [json_option("-bornee", serde_json::json!({"version_jeu_min": "1.5", "version_jeu_max": "2.0"}))]});
        let d = DemandePose { source: "firehouse:1", proposees: &["-bornee".to_string()], choisies: &["-bornee".to_string()], mod_lie: None };
        for hors in [None, Some("1.4.9".to_string()), Some("2.0.1".to_string())] {
            let p = n.options_lancement_propositions(110, &t, hors.clone()).await.unwrap();
            assert_eq!(p.propositions[0].etat, EtatProposition::PasPourTaVersion, "{hors:?}");
            assert!(n.options_lancement_poser(110, &t, hors.clone(), &d).await.unwrap().options.is_empty(), "jamais posée hors des bornes : {hors:?}");
        }
        assert!(!n.dossier.join(FICHIER).exists());
        let l = n.options_lancement_poser(110, &t, Some("2.0".into()), &d).await.unwrap();
        assert_eq!(l.options.iter().map(|o| o.valeur.as_str()).collect::<Vec<_>>(), vec!["-bornee"], "borne incluse");
    }

    #[tokio::test]
    async fn par_le_noyau_l_option_demandee_par_un_mod_garde_son_mod() {
        let (_d, n, _moi, _i) = noyau_jeu_pc(|d| Lanceur { programme: d.join("dune.exe").to_string_lossy().into(), arguments: vec![], dossier: d.to_string_lossy().into() }).await;
        let t = reel(CYBERPUNK);
        let d = DemandePose { source: "firehouse:31613", proposees: &["-skipStartScreen".to_string(), "-modded".to_string()], choisies: &["-skipStartScreen".to_string()], mod_lie: Some("Bypass REDlauncher or GOG Galaxy") };
        n.options_lancement_poser(110, &t, None, &d).await.unwrap();
        let r = lire(&n.dossier).rangement;
        let o = &r.jeux["jeu:110"];
        assert_eq!(o.options[0].mod_lie.as_deref(), Some("Bypass REDlauncher or GOG Galaxy"));
        assert_eq!(o.retirees[0].valeur, "-modded", "la décochée est notée refusée");
        // Un fichier d'avant (sans `mod_lie`) se relit ; une option sans mod n'écrit pas le champ.
        let texte = std::fs::read_to_string(fichier(&n.dossier)).unwrap();
        assert_eq!(texte.matches("mod_lie").count(), 1, "{texte}");
        let ancien: OptionRangee = serde_json::from_str(r#"{"valeur":"-x","origine":"frogtend","auteur":"frogtend","date":"1"}"#).unwrap();
        assert_eq!((ancien.mod_lie, ancien.revision), (None, None));
    }

    #[test]
    fn retirer_a_la_revision_maximale_garde_le_non() {
        let mut r = Rangement::default();
        poser_frogtend(&mut r, "jeu:1", &[], "-x", u64::MAX, "firehouse:1", "1").unwrap();
        retirer(&mut r, "jeu:1", &[], "-x", "2").unwrap();
        assert_eq!(r.jeux["jeu:1"].retirees[0].revision, Some(u64::MAX));
        refuser_frogtend(&mut r, "jeu:1", &[], "-x", 3, "firehouse:1", "3");
        assert_eq!(r.jeux["jeu:1"].retirees[0].revision, Some(u64::MAX), "jamais affaibli");
        let p = propositions(&[servie("-x", true, u64::MAX)], r.jeux.get("jeu:1"), None, &Ok(()), None);
        assert_eq!(p.propositions[0].etat, EtatProposition::Refusee, "aucune révision ne dépasse u64::MAX : jamais reproposée");
    }

    #[test]
    fn une_tache_gog_qui_n_est_pas_un_exe_ne_recoit_pas_d_option() {
        let d = tempfile::tempdir().unwrap();
        let info = |chemin: &str| format!(r#"{{"gameId":"77","playTasks":[{{"isPrimary":true,"category":"game","type":"FileTask","path":"{chemin}","arguments":""}}]}}"#);
        for chemin in ["jeu.bat", "jeu.cmd", "jeu.lnk"] {
            std::fs::write(d.path().join(chemin), b"x").unwrap();
            std::fs::write(d.path().join("goggame-77.info"), info(chemin)).unwrap();
            assert!(gog_direct_accepte(d.path(), "77").is_err(), "{chemin}");
        }
        std::fs::write(d.path().join("jeu.exe"), b"x").unwrap();
        std::fs::write(d.path().join("goggame-77.info"), info("jeu.exe")).unwrap();
        assert_eq!(gog_direct_accepte(d.path(), "77"), Ok(()));
    }

    #[test]
    fn le_provisoire_est_cree_neuf_jamais_a_travers_autre_chose() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("x.json");
        // Un provisoire ordinaire laissé par un arrêt brutal : retiré, puis l'écriture se fait.
        std::fs::write(d.path().join("x.json.tmp"), b"ancien").unwrap();
        ecrire_par_provisoire(&f, b"neuf").unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"neuf");
        assert!(!d.path().join("x.json.tmp").exists());
        // Un provisoire qui n'est pas un fichier (dossier, jonction, lien) : refusé, rien n'est écrit.
        std::fs::create_dir(d.path().join("x.json.tmp")).unwrap();
        assert!(ecrire_par_provisoire(&f, b"autre").is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"neuf");
    }
}
