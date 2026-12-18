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
    /// Pour une option de Frogtend : d'où elle vient (ZR1-f : le plan qui l'a proposée). Absent pour la personne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// L'identifiant du profil qui l'a posée (`frogtend` pour Frogtend).
    pub auteur: String,
    /// Secondes depuis 1970 (comme le reste des données de Frogtend).
    pub date: String,
}

/// Les options d'un jeu.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OptionsDuJeu {
    #[serde(default)]
    pub options: Vec<OptionRangee>,
    /// Les options de FROGTEND retirées par la personne : jamais reposées en silence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retirees: Vec<OptionRangee>,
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
    let provisoire = f.with_extension("json.tmp");
    std::fs::write(&provisoire, texte)?;
    std::fs::rename(&provisoire, &f)?;
    Ok(())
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
        if valider(&x.valeur).is_err() || p.valides.contains(&x.valeur) || p.valides.len() >= OPTIONS_MAX {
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
    if o.options.iter().any(|x| x.valeur == valeur) {
        return Err("Cette option est déjà là.".into());
    }
    if o.options.len() >= OPTIONS_MAX {
        return Err(format!("Un jeu a au plus {OPTIONS_MAX} options de lancement : retires-en une d'abord."));
    }
    o.options.push(OptionRangee { valeur: valeur.into(), origine: Origine::Personne, source: None, auteur: auteur.into(), date: date.into() });
    Ok(o.options.len())
}

/// Retire une option (la première de cette valeur), qui que l'ait posée. Une option de Frogtend retirée est notée
/// (`retirees`) : elle ne sera jamais reposée en silence. Rend le nombre d'options restantes ; refusée si elle n'est
/// plus là.
pub fn retirer(r: &mut Rangement, cle: &str, anciennes: &[String], valeur: &str, date: &str) -> Result<usize, String> {
    let o = du_jeu_mut(r, cle, anciennes);
    let Some(k) = o.options.iter().position(|x| x.valeur == valeur) else {
        return Err("Cette option n'est plus là : la liste a été relue.".into());
    };
    let x = o.options.remove(k);
    if x.origine == Origine::Frogtend && !o.retirees.iter().any(|y| y.valeur == x.valeur) {
        o.retirees.push(OptionRangee { date: date.into(), ..x });
    }
    let n = o.options.len();
    if o.options.is_empty() && o.retirees.is_empty() {
        r.jeux.remove(cle);
    }
    Ok(n)
}

/// ZR1-f : pose une option PROPOSÉE PAR FROGTEND (d'après `source`). Jamais si la personne l'a déjà retirée (rendu :
/// faux, rien n'est posé), ni si elle est déjà là ; refusée si elle n'est pas sûre ou si le jeu est plein.
#[cfg_attr(not(test), allow(dead_code))]
pub fn poser_frogtend(r: &mut Rangement, cle: &str, anciennes: &[String], valeur: &str, source: &str, date: &str) -> Result<bool, String> {
    valider(valeur)?;
    let o = du_jeu_mut(r, cle, anciennes);
    if o.retirees.iter().any(|x| x.valeur == valeur) || o.options.iter().any(|x| x.valeur == valeur) {
        return Ok(false);
    }
    if o.options.len() >= OPTIONS_MAX {
        return Err(format!("Un jeu a au plus {OPTIONS_MAX} options de lancement."));
    }
    o.options.push(OptionRangee { valeur: valeur.into(), origine: Origine::Frogtend, source: Some(source.into()), auteur: AUTEUR_FROGTEND.into(), date: date.into() });
    Ok(true)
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
        Ok(_) => Ok(()),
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
    fn une_option_de_frogtend_retiree_n_est_jamais_reposee() {
        let mut r = Rangement::default();
        assert_eq!(poser_frogtend(&mut r, "boutique:gog:1", &[], "-nointro", "plan:firehouse", "1"), Ok(true));
        assert_eq!(poser_frogtend(&mut r, "boutique:gog:1", &[], "-nointro", "plan:firehouse", "2"), Ok(false), "déjà là");
        assert_eq!(r.jeux["boutique:gog:1"].options[0].origine, Origine::Frogtend);
        retirer(&mut r, "boutique:gog:1", &[], "-nointro", "3").unwrap();
        assert_eq!(r.jeux["boutique:gog:1"].retirees.len(), 1, "le retrait est retenu");
        assert_eq!(poser_frogtend(&mut r, "boutique:gog:1", &[], "-nointro", "plan:firehouse", "4"), Ok(false), "jamais reposée en silence");
        assert!(r.jeux["boutique:gog:1"].options.is_empty());
        // La personne peut la remettre elle-même.
        assert_eq!(ajouter(&mut r, "boutique:gog:1", &[], "-nointro", "seb-1", "5"), Ok(1));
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
        let o = |v: &str| OptionRangee { valeur: v.into(), origine: Origine::Personne, source: None, auteur: "x".into(), date: "1".into() };
        let mut liste = vec![o("-ok"), o("-a b"), o("& calc"), o("-ok")];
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
}
