//! Contrat 1.79 partie C (30/12), ÉTAPE 3 : LuaBackend et les scripts `.lua` de Kingdom Hearts.
//!
//! - L'action `poser_fichier {action, depuis, sha256, taille_octets, vers_racine, vers}` (plan réel « ouvert » de
//!   Firehouse 4.158.1), lue STRICTEMENT ([`PoserFichierSeul::depuis`]) puis refusée à l'exécution tant que Seb n'a pas
//!   ouvert les scripts ([`attend_la_suite`]) : rien n'est encore posé par un plan.
//! - La pose d'un script SEUL ([`poser_script_lua`]), sur preuve d'abri des parties ; son retrait
//!   ([`retirer_script_lua`]) seulement si le fichier vaut encore notre empreinte.
//! - L'ADOPTION ([`adopter`]) d'un `DBGHELP.dll`, `lua54.dll` ou `LuaBackend.toml` déjà là et IDENTIQUE à l'entrée de
//!   l'archive de l'outil : noté `adopte` au manifeste, jamais réécrit, jamais retiré par Frogtend (F.6-3).
//! - L'outil est PARTAGÉ par la collection : un `luabackend_*` n'est jamais retiré tant qu'un script est posé, et les
//!   deux (`luabackend_steam`, `luabackend_epic`) ne sont jamais posés ensemble.
//!
//! Le verrou reste : les outils `luabackend_*` sont absents du registre tant que Seb ne les ouvre pas, et
//! `sorte_posable` refuse `script_lua`.

use crate::erreurs::{Erreur, Resultat};
use crate::mods::{Cible, Pose, RacineSavoir, Racines};
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Les deux clés de LuaBackend au registre (F.6-4 : une par boutique).
pub const CLES_LUABACKEND: [&str; 2] = ["luabackend_steam", "luabackend_epic"];

/// Les fichiers de LuaBackend qui peuvent être ADOPTÉS (à la racine du jeu).
pub const ADOPTABLES: [&str; 3] = ["DBGHELP.dll", "lua54.dll", "LuaBackend.toml"];

/// La sorte d'un fichier ADOPTÉ au manifeste : déjà là et identique, jamais écrit ni retiré par Frogtend.
pub const SORTE_ADOPTE: &str = "adopte";

/// Un script au plus (un `.lua` réel fait 1 Ko).
pub const SCRIPT_MAX_OCTETS: u64 = 16 * 1024 * 1024;

/// Une entrée de l'archive d'un outil lue pour l'adoption, au plus.
const ENTREE_ADOPTABLE_MAX: u64 = 64 * 1024 * 1024;

/// Un `LuaBackend.toml` déjà là et différent : jamais écrasé.
pub const TOML_DIFFERENT: &str = "Il y a déjà un réglage de LuaBackend (LuaBackend.toml) dans ce jeu, différent de celui de Frogtend : Frogtend ne l'écrase jamais. Rien n'est installé.";

/// Changement de boutique : le `LuaBackend.toml` ADOPTÉ par l'autre LuaBackend est resté (Frogtend ne le touche jamais).
pub const TOML_AUTRE_BOUTIQUE: &str = "Le fichier de réglages de LuaBackend (LuaBackend.toml) resté dans le dossier du jeu est celui de l'autre boutique. Il y était avant Frogtend, qui ne le modifie et ne le supprime jamais. Pour utiliser LuaBackend avec cette boutique, déplace ce fichier hors du dossier du jeu (garde-le si tu y as fait des réglages), puis réessaie. Rien n'est installé.";

/// L'autre LuaBackend (l'autre boutique) est déjà posé.
pub const AUTRE_LUABACKEND: &str = "Un autre LuaBackend (celui de l'autre boutique) est déjà posé dans ce jeu : retire-le d'abord. Rien n'est installé.";

/// Un fichier du même nom est déjà là, pas posé par Frogtend : laissé tel quel.
pub const SCRIPT_DEJA_LA: &str = "Un script du même nom est déjà dans le dossier des scripts du jeu, et ce n'est pas Frogtend qui l'a posé : Frogtend le laisse tel quel. Rien n'est installé.";

/// Un fichier du même nom est déjà posé par un autre mod de Frogtend.
pub const SCRIPT_D_UN_AUTRE_MOD: &str = "Un script du même nom a déjà été posé par un autre mod : rien n'est installé.";

/// Le script est sous un dossier du jeu que Frogtend ne touche jamais.
pub const SCRIPT_PROTEGE: &str = "Ce script irait dans un dossier du jeu que Frogtend ne touche jamais (les parties) : rien n'est installé.";

/// Un provisoire de Frogtend est déjà à côté (pas le nôtre : jamais effacé).
pub const PROVISOIRE_DEJA_LA: &str = "Un fichier provisoire (.frogtend-tmp) est déjà à côté de ce script : Frogtend ne l'efface pas. Rien n'est installé.";

/// Le fichier reçu n'est pas celui que Firehouse annonce.
pub const SCRIPT_RECU_DIFFERENT: &str = "Le script reçu n'est pas celui que Firehouse annonce : rien n'est installé. Réessaie.";

/// Posé, mais LuaBackend manque : « à activer ».
pub const A_ACTIVER_LUABACKEND: &str = "Installer LuaBackend dans ce jeu : sans lui, le script n'est pas lu.";

/// Le script changé depuis sa pose : laissé.
pub const SCRIPT_CHANGE_LAISSE: &str = "Le script a été modifié depuis sa pose : Frogtend le laisse en place (une copie est gardée).";

/// L'action `poser_fichier` lue, refusée à l'exécution tant que les scripts ne sont pas ouverts.
pub fn attend_la_suite() -> Erreur {
    crate::mods_outils::pas_encore_gere("un script Lua de Kingdom Hearts")
}

fn hors_regles() -> Erreur {
    Erreur::Refus("Le plan de pose de ce script est hors des règles de Frogtend : rien n'est installé.".into())
}

/// Une clé de LuaBackend.
pub fn est_luabackend(cle: &str) -> bool {
    CLES_LUABACKEND.contains(&cle)
}

/// Deux clés du MÊME chargeur partagé (l'un et l'autre LuaBackend) : un script qui exige l'un retient aussi l'autre.
pub fn meme_chargeur(a: &str, b: &str) -> bool {
    est_luabackend(a) && est_luabackend(b)
}

/// Un nom de base (jamais accepté là où une racine NOMMÉE du savoir est exigée).
fn nom_de_base(r: &str) -> bool {
    crate::mods::racine_connue(r) || r == crate::mods::RACINE_OUTIL
}

/// Un nom de racine de forme sûre (minuscules, chiffres, `_`).
fn nom_racine_sur(r: &str) -> bool {
    (1..=64).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// `vers` d'un script : un NOM DE FICHIER seul, en `.lua` — jamais `/`, `\`, `..` ni `:`, aucun caractère que Windows
/// refuse, jamais un nom réservé (CON, NUL, COM1…), ni un nom qui finit par un point ou une espace. Espaces et `%` admis
/// (« 100% Drop Rate.lua », plan réel).
pub fn nom_lua_sur(v: &str) -> bool {
    (5..=128).contains(&v.len())
        && v.to_ascii_lowercase().ends_with(".lua")
        && !v.contains(['/', '\\', ':', '<', '>', '"', '|', '?', '*'])
        && !v.contains("..")
        && !v.starts_with([' ', '.'])
        && !v.chars().any(char::is_control)
        && !crate::mods::nom_reserve(v)
        && crate::decompression::chemin_sur(v).as_deref() == Some(v)
}

/// L'action `poser_fichier` (Firehouse 4.158.1, plan réel « ouvert »).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoserFichierSeul {
    /// Le mod local dont `depuis` est la route d'archive.
    pub mod_local: String,
    pub depuis: String,
    pub sha256: String,
    pub taille_octets: u64,
    /// Une racine NOMMÉE du savoir (`scripts_kh2`), jamais une base nue.
    pub vers_racine: String,
    /// Le nom du fichier seul.
    pub vers: String,
}

impl PoserFichierSeul {
    /// Lit l'action en CLÉS EXACTES : un champ inconnu ou manquant, une valeur hors règles fait refuser le plan ENTIER.
    /// `mod_local` : celui du plan (connu) — `depuis` doit être EXACTEMENT la route d'archive de CE mod local ; `None`
    /// (lecture des actions seules) : la route d'un mod local de forme valable.
    pub fn depuis(a: &Value, mod_local: Option<&str>) -> Resultat<Self> {
        let o = a.as_object().ok_or_else(hors_regles)?;
        const CLES: [&str; 6] = ["action", "depuis", "sha256", "taille_octets", "vers_racine", "vers"];
        if o.len() != CLES.len() || o.keys().any(|k| !CLES.contains(&k.as_str())) {
            return Err(hors_regles());
        }
        let texte = |k: &str| o.get(k).and_then(Value::as_str).ok_or_else(hors_regles);
        if texte("action")? != "poser_fichier" {
            return Err(hors_regles());
        }
        let depuis = texte("depuis")?;
        let m = depuis.strip_prefix(crate::nexus_relais::PREFIXE_ARCHIVE_LOCALE).and_then(|r| r.strip_suffix("/archive")).filter(|m| crate::nexus_relais::mod_local_valable(m)).ok_or_else(hors_regles)?;
        if depuis != crate::patchs_kh::route_archive(m) || mod_local.is_some_and(|attendu| attendu != m) {
            return Err(hors_regles());
        }
        let sha256 = texte("sha256").ok().filter(|s| crate::patchs_kh::sha_sur(s)).ok_or_else(hors_regles)?;
        let taille_octets = o.get("taille_octets").and_then(Value::as_u64).filter(|t| (1..=SCRIPT_MAX_OCTETS).contains(t)).ok_or_else(hors_regles)?;
        let vers_racine = texte("vers_racine")?;
        if !nom_racine_sur(vers_racine) || nom_de_base(vers_racine) {
            return Err(hors_regles());
        }
        let vers = texte("vers")?;
        if !nom_lua_sur(vers) {
            return Err(hors_regles());
        }
        Ok(PoserFichierSeul { mod_local: m.into(), depuis: depuis.into(), sha256: sha256.into(), taille_octets, vers_racine: vers_racine.into(), vers: vers.into() })
    }
}

/// Un plan PRÊT d'un mod local : chaque `poser_fichier` revérifié contre le `mod_local` DU PLAN.
pub fn verifier_plan_local(actions: &[Value], mod_local: &str) -> Resultat<()> {
    for a in actions.iter().filter(|a| a.get("action").and_then(Value::as_str) == Some("poser_fichier")) {
        PoserFichierSeul::depuis(a, Some(mod_local))?;
    }
    Ok(())
}

/// Un `luabackend_*` est-il posé dans ce jeu (garde de la collection) ? Rend sa clé.
pub fn luabackend_pose(garde: &Path) -> Option<&'static str> {
    CLES_LUABACKEND.into_iter().find(|c| crate::mods::outil_pose(garde, c).is_some_and(|m| m.etat == "installe"))
}

/// Jamais les deux LuaBackend ensemble : poser `cle` alors que l'AUTRE est déjà là (posé, ou un manifeste en cours)
/// est refusé. Changer de boutique = retirer l'un, puis installer l'autre.
pub fn verifier_un_seul_chargeur(garde: &Path, cle: &str) -> Resultat<()> {
    if !est_luabackend(cle) {
        return Ok(());
    }
    if CLES_LUABACKEND.iter().any(|c| *c != cle && crate::mods::outil_pose(garde, c).is_some()) {
        return Err(crate::mods::code("chargeur_en_conflit", Erreur::Refus(AUTRE_LUABACKEND.into())));
    }
    Ok(())
}

/// L'empreinte d'une entrée d'une archive ZIP (lue en flux, plafonnée) ; autre format, entrée absente, trop grosse ou
/// illisible : `None`.
fn empreinte_entree(archive: &Path, nom: &str) -> Option<String> {
    use sha2::Digest;
    if crate::mods::format_mod(archive) != Some(crate::mods::FormatMod::Zip) {
        return None;
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(archive).ok()?).ok()?;
    let e = z.by_name(nom).ok()?;
    if e.is_dir() || e.size() > ENTREE_ADOPTABLE_MAX {
        return None;
    }
    let mut lu = e.take(ENTREE_ADOPTABLE_MAX + 1);
    let mut h = sha2::Sha256::new();
    let mut t = vec![0u8; 256 * 1024];
    let mut n = 0u64;
    loop {
        let k = lu.read(&mut t).ok()?;
        if k == 0 {
            break;
        }
        n += k as u64;
        if n > ENTREE_ADOPTABLE_MAX {
            return None;
        }
        h.update(&t[..k]);
    }
    Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Ce que l'adoption a décidé : les entrées de l'archive à NE PAS poser (déjà là, identiques) et leurs lignes
/// `adopte` du manifeste.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Adoption {
    /// Les entrées de l'archive (même forme que `ignorer` d'une pose par règles).
    pub ignorer: Vec<String>,
    /// Les chemins adoptés (relatifs au jeu).
    pub chemins: Vec<String>,
    pub poses: Vec<Pose>,
}

impl Adoption {
    /// Cette cible est-elle adoptée ?
    pub fn adopte(&self, c: &Cible) -> bool {
        c.racine == crate::mods::RACINE_JEU && self.chemins.iter().any(|x| x.eq_ignore_ascii_case(&c.chemin))
    }
}

/// F.6-3 : pour un `luabackend_*` seulement, chaque fichier ADOPTABLE de ses cibles (à la racine du jeu) déjà présent et
/// pas posé par Frogtend (`de_frogtend`) : IDENTIQUE à l'entrée de l'archive (même sha256) → adopté ; un autre
/// contenu, un lien, un dossier, une empreinte illisible → refus (`chargeur_en_conflit`) ; un `LuaBackend.toml`
/// différent : refus, jamais écrasé. Appelée AVANT les contrôles des DLL « proxy » et du « fichier déjà là », qui
/// refuseraient sinon un fichier identique. Rien n'est écrit.
///
/// `adoptes_siens` : les fichiers que CET outil a déjà adoptés (sa mise à jour) — revus contre la nouvelle archive,
/// alors qu'ils sont dans `de_frogtend`. Un `LuaBackend.toml` différent resté d'un autre LuaBackend (noté à son
/// retrait, [`noter_adoptes_laisses`]) : [`TOML_AUTRE_BOUTIQUE`], qui dit pourquoi et quoi faire.
pub fn adopter(cle_outil: &str, jeu: &Path, garde: &Path, archive: &Path, cibles: &[Cible], de_frogtend: &[String], adoptes_siens: &[String]) -> Resultat<Adoption> {
    let mut a = Adoption::default();
    if !est_luabackend(cle_outil) {
        return Ok(a);
    }
    for c in cibles {
        let a_lui = adoptes_siens.iter().any(|f| f.eq_ignore_ascii_case(&c.chemin));
        if c.racine != crate::mods::RACINE_JEU || !ADOPTABLES.iter().any(|n| n.eq_ignore_ascii_case(&c.chemin)) || (!a_lui && de_frogtend.iter().any(|f| f.eq_ignore_ascii_case(&c.chemin))) {
            continue;
        }
        let p = jeu.join(&c.chemin);
        let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
        let toml = c.chemin.eq_ignore_ascii_case("LuaBackend.toml");
        let conflit = || crate::mods::code("chargeur_en_conflit", Erreur::Refus(if toml { TOML_DIFFERENT.into() } else { crate::mods_outils::CHARGEUR_EN_CONFLIT.into() }));
        if !m.is_file() || crate::garde::est_un_lien(&p) || crate::garde::lien_entre(jeu, &p) {
            return Err(conflit());
        }
        let present = crate::sauvegarde::empreinte(&p).map_err(|_| conflit())?;
        match empreinte_entree(archive, &c.entree.chemin) {
            Some(servi) if servi.eq_ignore_ascii_case(&present) => {
                a.ignorer.push(c.entree.chemin.clone());
                a.chemins.push(c.chemin.clone());
                a.poses.push(Pose { chemin: c.chemin.clone(), sorte: SORTE_ADOPTE.into(), sha256_pose: present, sha256_origine: None, racine: crate::mods::RACINE_JEU.into() });
            }
            _ if toml && adoptes_laisses(garde).iter().any(|(ch, sha)| ch.eq_ignore_ascii_case(&c.chemin) && sha.eq_ignore_ascii_case(&present)) => {
                return Err(crate::mods::code("chargeur_en_conflit", Erreur::Refus(TOML_AUTRE_BOUTIQUE.into())));
            }
            _ => return Err(conflit()),
        }
    }
    Ok(a)
}

/// Une ligne `adopte` est-elle saine ? Seulement pour un outil `luabackend_*`, à la racine du jeu, et un fichier
/// ADOPTABLE.
pub fn adoption_saine(cle_outil: Option<&str>, p: &Pose) -> bool {
    p.sorte == SORTE_ADOPTE && cle_outil.is_some_and(est_luabackend) && p.racine == crate::mods::RACINE_JEU && ADOPTABLES.iter().any(|n| n.eq_ignore_ascii_case(&p.chemin))
}

/// Chaque fichier adopté vaut-il ENCORE l'empreinte lue à l'adoption (relu juste avant d'être noté) ? Sinon refus.
pub fn adoptes_intacts(jeu: &Path, adoptes: &[Pose]) -> Resultat<()> {
    for p in adoptes {
        let f = jeu.join(&p.chemin);
        let ok = crate::patchs_kh::fichier_ordinaire(&f) && crate::sauvegarde::empreinte(&f).is_ok_and(|s| s.eq_ignore_ascii_case(&p.sha256_pose));
        if !ok {
            return Err(crate::mods::code("chargeur_en_conflit", Erreur::Refus(crate::mods_outils::CHARGEUR_EN_CONFLIT.into())));
        }
    }
    Ok(())
}

/// Mise à jour : les adoptés de la version d'avant (`anciens`) absents des nouveaux sont reportés tels quels.
pub fn reporter_adoptes(nouveaux: &[Pose], anciens: &[Pose]) -> Vec<Pose> {
    let mut r = nouveaux.to_vec();
    for p in anciens.iter().filter(|p| p.sorte == SORTE_ADOPTE) {
        if !r.iter().any(|x| x.chemin.eq_ignore_ascii_case(&p.chemin)) {
            r.push(p.clone());
        }
    }
    r
}

fn fichier_adoptes_laisses(garde: &Path) -> PathBuf {
    garde.join("adoptes-laisses.liste")
}

/// Les fichiers adoptés restés en place au retrait d'un LuaBackend : (chemin, empreinte).
pub fn adoptes_laisses(garde: &Path) -> Vec<(String, String)> {
    let f = fichier_adoptes_laisses(garde);
    if std::fs::metadata(&f).map(|m| m.len()).unwrap_or(u64::MAX) > 64 * 1024 {
        return Vec::new();
    }
    std::fs::read(&f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

/// Note les fichiers ADOPTÉS d'un LuaBackend retiré (restés en place, jamais touchés). Une écriture impossible : rien
/// n'est perdu (seul le message d'un changement de boutique sera moins précis).
pub fn noter_adoptes_laisses(garde: &Path, fichiers: &[Pose]) {
    let mut l = adoptes_laisses(garde);
    for p in fichiers.iter().filter(|p| p.sorte == SORTE_ADOPTE) {
        if !l.iter().any(|(c, s)| c.eq_ignore_ascii_case(&p.chemin) && s == &p.sha256_pose) {
            l.push((p.chemin.clone(), p.sha256_pose.clone()));
        }
    }
    if let Ok(o) = serde_json::to_vec(&l) {
        let _ = std::fs::create_dir_all(garde);
        let _ = std::fs::write(fichier_adoptes_laisses(garde), o);
    }
}

fn fichier_dossiers_crees(garde: &Path) -> PathBuf {
    garde.join("scripts-crees.liste")
}

/// Les dossiers de scripts créés par Frogtend (notés au niveau de la COLLECTION, pas d'un seul script).
pub fn dossiers_crees(garde: &Path) -> Vec<crate::mods::DossierPose> {
    let f = fichier_dossiers_crees(garde);
    if std::fs::metadata(&f).map(|m| m.len()).unwrap_or(u64::MAX) > 64 * 1024 {
        return Vec::new();
    }
    let l: Vec<crate::mods::DossierPose> = std::fs::read(&f).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
    // Une liste forgée ne fait jamais viser un dossier quelconque : seules les lignes sûres sont gardées.
    l.into_iter().filter(dossier_cree_sain).collect()
}

/// Une ligne de `scripts-crees.liste` qu'on peut croire : base de pose connue, chemin relatif sûr et assez profond.
fn dossier_cree_sain(d: &crate::mods::DossierPose) -> bool {
    !d.chemin.is_empty()
        && crate::mods::base_de_pose(&d.racine)
        && crate::mods::chemin_relatif_sur(&d.racine, &d.chemin)
        && crate::mods::profondeur_sure(&d.racine, &d.chemin)
}

fn ecrire_dossiers_crees(garde: &Path, l: &[crate::mods::DossierPose]) -> Resultat<()> {
    let f = fichier_dossiers_crees(garde);
    if l.is_empty() {
        let _ = std::fs::remove_file(&f);
        return Ok(());
    }
    std::fs::create_dir_all(garde)?;
    std::fs::write(f, serde_json::to_vec(l).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    Ok(())
}

/// Après le retrait d'un script : chaque dossier créé par Frogtend qui ne contient plus AUCUN script de Frogtend est
/// retiré s'il est vide (jamais un dossier où la personne a mis quelque chose).
fn retirer_dossiers_crees(racines: &Racines, garde: &Path) {
    let mut l = dossiers_crees(garde);
    l.sort_by_key(|d| std::cmp::Reverse(d.chemin.matches('/').count()));
    let poses = crate::mods::installes_dans(garde);
    let mut restants = Vec::new();
    for d in l {
        let prefixe = format!("{}/", d.chemin.to_lowercase());
        let occupe = poses.iter().any(|m| m.fichiers.iter().any(|p| p.racine == d.racine && p.chemin.to_lowercase().starts_with(&prefixe)));
        let Ok(base) = racines.base_sure(&d.racine) else {
            restants.push(d);
            continue;
        };
        let dossier = base.join(&d.chemin);
        if occupe || crate::garde::lien_entre(base, &dossier) {
            restants.push(d);
            continue;
        }
        // `remove_dir` ne retire qu'un dossier VIDE.
        if std::fs::symlink_metadata(&dossier).is_ok() && std::fs::remove_dir(&dossier).is_err() {
            restants.push(d);
        }
    }
    let _ = ecrire_dossiers_crees(garde, &restants);
}

/// Un script à poser (le plan revérifié).
#[derive(Debug, Clone)]
pub struct ScriptAPoser<'a> {
    pub action: &'a PoserFichierSeul,
    /// Le jeu de Nexus (`kingdomhearts2finalmix`).
    pub domaine: &'a str,
    pub mod_nom: &'a str,
    /// Le `luabackend_*` nommé par le plan (`installer_outil`).
    pub cle_outil: &'a str,
    pub quand: &'a str,
    pub revision_plan: Option<&'a str>,
}

/// Ce que la pose d'un script a fait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptPose {
    /// La clé du manifeste.
    pub cle: String,
    pub chemin: PathBuf,
    /// LuaBackend absent : le script est posé, « à activer » (avec la raison).
    pub a_activer: Option<&'static str>,
}

/// Pose un script `.lua` SEUL (`recu` : le fichier reçu de Firehouse), avec la preuve d'abri des parties de CE jeu :
/// - racine NOMMÉE du savoir (jamais une base nue), de base `jeu` ou `documents_my_games` ;
/// - jamais sous un `ne_jamais_ecraser` (par PRÉFIXE : un dossier protège tout ce qu'il contient) ;
/// - un fichier du même nom déjà là et pas posé par Frogtend : laissé, refus avec la raison (jamais écrasé) ;
/// - le reçu vérifié (taille, sha256), copié à côté, sa copie revérifiée AVANT le renommage, puis le manifeste ;
/// - LuaBackend posé (ou adopté) dans la collection, sinon posé « à activer », avec la raison.
#[allow(clippy::too_many_arguments)]
pub fn poser_script_lua(
    racines: &Racines,
    garde: &Path,
    jeu_id: i64,
    abri: crate::patchs_kh::AbriFait,
    racines_savoir: &[RacineSavoir],
    ne_jamais_ecraser: &[(String, String)],
    recu: &Path,
    s: &ScriptAPoser,
) -> Resultat<ScriptPose> {
    let a = s.action;
    if abri.jeu_id() != jeu_id {
        return Err(Erreur::Refus(crate::patchs_kh::ABRI_AUTRE_JEU.into()));
    }
    if !est_luabackend(s.cle_outil) || !nom_lua_sur(&a.vers) || nom_de_base(&a.vers_racine) || !crate::nexus_relais::mod_local_valable(&a.mod_local) {
        return Err(hors_regles());
    }
    let r = crate::mods::racine_nommee(racines_savoir, &a.vers_racine)?;
    if !crate::mods::base_de_pose(&r.base) {
        return Err(hors_regles());
    }
    let chemin = crate::mods::sous_racine(&r, &a.vers)?;
    if !crate::mods::chemin_relatif_sur(&r.base, &chemin) || !crate::mods::profondeur_sure(&r.base, &chemin) {
        return Err(hors_regles());
    }
    if crate::mods::protege_par_ne_jamais_ecraser(ne_jamais_ecraser, &r.base, &chemin) {
        return Err(crate::mods::code("ne_jamais_ecraser", Erreur::Refus(SCRIPT_PROTEGE.into())));
    }
    let base = racines.base_sure(&r.base)?;
    let dest = base.join(&chemin);
    if crate::garde::lien_entre(base, &dest) {
        return Err(Erreur::Refus("Le dossier des scripts passe par un lien : Frogtend n'y touche pas. Rien n'est installé.".into()));
    }
    let cle = crate::mods::cle_local(s.domaine, &a.mod_local);
    let poses = crate::mods::installes_dans(garde);
    if poses.iter().any(|m| m.cle == cle) {
        return Err(Erreur::Refus("Ce script est déjà posé.".into()));
    }
    // Essai KH de Seb (30/12) : le MÊME script (taille et sha256 du plan) déjà là, pas posé par Frogtend, est ADOPTÉ :
    // rien n'est écrit, et le manifeste ne note AUCUN fichier (le retrait ne l'effacera jamais : il n'est pas à nous).
    let mut deja_identique = false;
    if std::fs::symlink_metadata(&dest).is_ok() {
        let a_nous = poses.iter().any(|m| m.fichiers.iter().any(|p| p.racine == r.base && p.chemin.eq_ignore_ascii_case(&chemin)));
        deja_identique = !a_nous
            && crate::patchs_kh::fichier_ordinaire(&dest)
            && std::fs::metadata(&dest).is_ok_and(|m| m.len() == a.taille_octets)
            && crate::sauvegarde::empreinte(&dest).is_ok_and(|x| x.eq_ignore_ascii_case(&a.sha256));
        if !deja_identique {
            return Err(crate::mods::code("ne_jamais_ecraser", Erreur::Refus(if a_nous { SCRIPT_D_UN_AUTRE_MOD } else { SCRIPT_DEJA_LA }.into())));
        }
    }
    let recu_ok = crate::patchs_kh::fichier_ordinaire(recu)
        && std::fs::metadata(recu).is_ok_and(|m| m.len() == a.taille_octets)
        && crate::sauvegarde::empreinte(recu).is_ok_and(|x| x.eq_ignore_ascii_case(&a.sha256));
    if !recu_ok {
        return Err(crate::mods::code("sha_different", Erreur::Conflit(SCRIPT_RECU_DIFFERENT.into())));
    }
    // Les dossiers manquants, créés et notés (retirés au retrait s'ils redeviennent vides).
    let mut crees: Vec<String> = Vec::new();
    if !deja_identique {
    let parties: Vec<&str> = chemin.split('/').collect();
    for k in 1..parties.len() {
        let rel = parties[..k].join("/");
        let d = base.join(&rel);
        if std::fs::symlink_metadata(&d).is_err() {
            std::fs::create_dir(&d)?;
            crees.push(rel);
        } else if !d.is_dir() || crate::garde::est_un_lien(&d) {
            return Err(Erreur::Refus("Le dossier des scripts n'est pas un dossier ordinaire : Frogtend n'y touche pas. Rien n'est installé.".into()));
        }
    }
    let defaire_dossiers = |crees: &[String]| {
        for d in crees.iter().rev() {
            let _ = std::fs::remove_dir(base.join(d));
        }
    };
    let tmp = PathBuf::from(format!("{}.frogtend-tmp", dest.to_string_lossy()));
    // Un provisoire déjà là n'est pas à nous : refus, il n'est jamais effacé.
    if std::fs::symlink_metadata(&tmp).is_ok() {
        defaire_dossiers(&crees);
        return Err(Erreur::Refus(PROVISOIRE_DEJA_LA.into()));
    }
    let mut cree = false;
    let copie = (|| -> Resultat<()> {
        // `create_new` : jamais un fichier existant ouvert ni tronqué.
        let mut sortie = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        cree = true;
        std::io::copy(&mut std::fs::File::open(recu)?, &mut sortie)?;
        sortie.sync_all()?;
        drop(sortie);
        if !crate::sauvegarde::empreinte(&tmp)?.eq_ignore_ascii_case(&a.sha256) {
            return Err(crate::mods::code("sha_different", Erreur::Conflit(SCRIPT_RECU_DIFFERENT.into())));
        }
        // Un LIEN DUR vers la destination (jamais un renommage qui écraserait) : un fichier apparu entre-temps fait
        // échouer la création, il n'est jamais remplacé.
        if let Err(e) = std::fs::hard_link(&tmp, &dest) {
            if std::fs::symlink_metadata(&dest).is_ok() {
                return Err(crate::mods::code("ne_jamais_ecraser", Erreur::Refus(SCRIPT_DEJA_LA.into())));
            }
            return Err(e.into());
        }
        Ok(())
    })();
    // Le provisoire part seulement s'il a été créé par NOUS : un `.frogtend-tmp` apparu entre le contrôle et
    // `create_new` n'est jamais effacé.
    if cree {
        let _ = std::fs::remove_file(&tmp);
    }
    if let Err(e) = copie {
        defaire_dossiers(&crees);
        return Err(e);
    }
    }
    let a_activer = luabackend_pose(garde).is_none().then_some(A_ACTIVER_LUABACKEND);
    let hors_jeu = r.base != crate::mods::RACINE_JEU;
    let m = crate::mods::Manifeste {
        cle: cle.clone(),
        mod_nom: s.mod_nom.trim().chars().take(200).collect(),
        fichier: a.vers.clone(),
        depot: format!("local/{}/{}", s.domaine, a.mod_local),
        tag: a.mod_local.clone(),
        sha256_archive: a.sha256.to_ascii_lowercase(),
        pose_le: s.quand.into(),
        etat: "installe".into(),
        fichiers: if deja_identique {
            Vec::new()
        } else {
            vec![Pose { chemin: chemin.clone(), sorte: "ajoute".into(), sha256_pose: a.sha256.to_ascii_lowercase(), sha256_origine: None, racine: r.base.clone() }]
        },
        // Les dossiers créés sont notés au niveau de la COLLECTION ([`dossiers_crees`]), pas dans ce seul script.
        bases: if hors_jeu { [(r.base.clone(), base.to_string_lossy().to_string())].into_iter().collect() } else { Default::default() },
        revision_plan: s.revision_plan.map(String::from),
        domaine: Some(s.domaine.into()),
        mod_local: Some(a.mod_local.clone()),
        outils_requis: vec![s.cle_outil.into()],
        a_activer: a_activer.map(|x| vec![x.to_string()]).unwrap_or_default(),
        ..Default::default()
    };
    if let Err(e) = crate::mods::ecrire_manifeste(garde, &m) {
        // Sans manifeste, le script ne serait plus reconnu : retiré (il vaut notre empreinte, posé à l'instant) —
        // jamais un script adopté (il était là avant).
        if !deja_identique && crate::sauvegarde::empreinte(&dest).is_ok_and(|x| x.eq_ignore_ascii_case(&a.sha256)) {
            let _ = std::fs::remove_file(&dest);
        }
        for d in crees.iter().rev() {
            let _ = std::fs::remove_dir(base.join(d));
        }
        return Err(e);
    }
    if !crees.is_empty() {
        let mut l = dossiers_crees(garde);
        for c in &crees {
            if !l.iter().any(|d| d.racine == r.base && d.chemin.eq_ignore_ascii_case(c)) {
                l.push(crate::mods::DossierPose { racine: r.base.clone(), chemin: c.clone() });
            }
        }
        // Une note impossible : les dossiers resteront (jamais rien d'effacé à tort).
        let _ = ecrire_dossiers_crees(garde, &l);
    }
    Ok(ScriptPose { cle, chemin: dest, a_activer })
}

/// Le retrait d'un script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetraitScript {
    /// Le script a été retiré (il valait encore notre empreinte).
    pub retire: bool,
    /// Modifié depuis la pose : LAISSÉ en place (une copie gardée) — [`SCRIPT_CHANGE_LAISSE`].
    pub laisse: Option<&'static str>,
}

/// Retire un script posé : supprimé SEULEMENT s'il vaut encore notre empreinte ; sinon laissé, et dit.
pub fn retirer_script_lua(racines: &Racines, garde: &Path, cle: &str) -> Resultat<RetraitScript> {
    let r = crate::mods::desinstaller_racines(racines, garde, cle, false)?;
    retirer_dossiers_crees(racines, garde);
    let laisse = !r.gardes.is_empty();
    Ok(RetraitScript { retire: !laisse, laisse: laisse.then_some(SCRIPT_CHANGE_LAISSE) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn une_liste_de_dossiers_forgee_ne_garde_que_les_lignes_sures() {
        let d = tempfile::tempdir().unwrap();
        let l = json!([
            {"racine": crate::mods::RACINE_JEU, "chemin": ""},
            {"racine": crate::mods::RACINE_JEU, "chemin": ".."},
            {"racine": crate::mods::RACINE_MY_GAMES, "chemin": "Seul"},
            {"racine": "inconnue", "chemin": "A/B"},
            {"racine": crate::mods::RACINE_MY_GAMES, "chemin": "KH/scripts"}
        ]);
        std::fs::write(fichier_dossiers_crees(d.path()), serde_json::to_vec(&l).unwrap()).unwrap();
        let gardes = dossiers_crees(d.path());
        assert_eq!(gardes.len(), 1, "seule la ligne sûre reste : {gardes:?}");
        assert_eq!(gardes[0].chemin, "KH/scripts");
    }

    const PLAN_OUVERT: &str = include_str!("../fixtures/nexus179/plan-lua-ouvert-0e3bb6ad0c159c72.json");
    const ML: &str = "0e3bb6ad0c159c72";
    const JEU: i64 = 110;

    fn plan() -> Value {
        serde_json::from_str(PLAN_OUVERT).unwrap()
    }

    fn action() -> Value {
        plan()["actions"][1].clone()
    }

    #[test]
    fn poser_fichier_le_plan_reel_ouvert_est_lu_tel_quel() {
        let a = PoserFichierSeul::depuis(&action(), Some(ML)).unwrap();
        assert_eq!(a.vers, "100% Drop Rate.lua", "espaces et % admis");
        assert_eq!((a.vers_racine.as_str(), a.taille_octets, a.mod_local.as_str()), ("scripts_kh2", 1030, ML));
        assert!(PoserFichierSeul::depuis(&action(), None).is_ok());
        verifier_plan_local(plan()["actions"].as_array().unwrap(), ML).unwrap();
        // Lu, puis refusé à l'exécution : « attend la suite ».
        let e = crate::nexus_relais::analyser_actions(plan()["actions"].as_array().unwrap()).unwrap_err();
        assert_eq!(e.to_string(), attend_la_suite().to_string());
        // Le plan entier, par la lecture du relais : accepté pour CE mod local, refusé pour un autre.
        let c = crate::nexus_relais::Cible::Local { mod_local: ML.into() };
        assert!(crate::nexus_relais::lire_plan_cible(&plan(), "kingdomhearts2finalmix", &c).is_ok());
        let mut autre = plan();
        autre["actions"][1]["depuis"] = json!(crate::patchs_kh::route_archive("1111111111111111"));
        assert!(crate::nexus_relais::lire_plan_cible(&autre, "kingdomhearts2finalmix", &c).is_err(), "l'archive d'un autre mod local");
    }

    #[test]
    fn poser_fichier_toute_autre_forme_fait_refuser_le_plan() {
        assert!(PoserFichierSeul::depuis(&action(), Some("1111111111111111")).is_err(), "un autre mod local");
        let mut plus = action();
        plus["place"] = json!(1);
        assert!(PoserFichierSeul::depuis(&plus, None).is_err(), "champ inconnu");
        // Par la lecture des actions aussi : hors règles (le plan entier), pas seulement « attend la suite ».
        let e = crate::nexus_relais::analyser_actions(&[plus]).unwrap_err();
        assert_ne!(e.to_string(), attend_la_suite().to_string());
        for k in ["action", "depuis", "sha256", "taille_octets", "vers_racine", "vers"] {
            let mut a = action();
            a.as_object_mut().unwrap().remove(k);
            assert!(PoserFichierSeul::depuis(&a, None).is_err(), "{k} manquant");
        }
        let mauvais: [(&str, Value); 22] = [
            ("depuis", json!("/api/jeux/v1/nexus/local/0e3bb6ad0c159c72/archive/")),
            ("depuis", json!("https://exemple.fr/api/jeux/v1/nexus/local/0e3bb6ad0c159c72/archive")),
            ("depuis", json!("/api/jeux/v1/nexus/local/0E3BB6AD0C159C72/archive")),
            ("sha256", json!("304A5B1D8AA824DB70024005DD5D25FBB9DD1B41A9DCB4FD311A7090657DEA6F")),
            ("taille_octets", json!(0)),
            ("taille_octets", json!(SCRIPT_MAX_OCTETS + 1)),
            ("taille_octets", json!("1030")),
            ("vers_racine", json!("jeu")),
            ("vers_racine", json!("documents_my_games")),
            ("vers_racine", json!("appdata_local")),
            ("vers_racine", json!("outil")),
            ("vers_racine", json!("Scripts_KH2")),
            ("vers", json!("scripts/100% Drop Rate.lua")),
            ("vers", json!("scripts\\100% Drop Rate.lua")),
            ("vers", json!("..lua")),
            ("vers", json!("a..b.lua")),
            ("vers", json!("C:x.lua")),
            ("vers", json!("CON.lua")),
            ("vers", json!("COM1.lua")),
            ("vers", json!("100% Drop Rate.txt")),
            ("vers", json!(" x.lua")),
            ("vers", json!("x?.lua")),
        ];
        for (k, v) in mauvais {
            let mut a = action();
            a[k] = v.clone();
            assert!(PoserFichierSeul::depuis(&a, None).is_err(), "{k} = {v}");
        }
        assert!(nom_lua_sur("Mon Script (v2) 50%.LUA"));
    }

    /// Un jeu KH et des « Documents » dans un bac à sable ; le savoir F.1 (racines nommées, `ne_jamais_ecraser`).
    struct Bac {
        _d: tempfile::TempDir,
        racines: Racines,
        garde: PathBuf,
        savoir: Vec<RacineSavoir>,
        interdits: Vec<(String, String)>,
        recu: PathBuf,
        scripts: PathBuf,
    }

    const DOCS_KH: &str = "KINGDOM HEARTS HD 1.5+2.5 ReMIX";

    fn bac() -> Bac {
        let d = tempfile::tempdir_in("D:/temp-tests-frogtend").unwrap_or_else(|_| tempfile::tempdir().unwrap());
        let jeu = d.path().join("KINGDOM HEARTS -HD 1.5+2.5 ReMIX-");
        let docs = d.path().join("Documents").join("My Games");
        std::fs::create_dir_all(&jeu).unwrap();
        std::fs::create_dir_all(docs.join(DOCS_KH).join("Steam").join("123")).unwrap();
        let racines = Racines { jeu: jeu.clone(), documents_my_games: Some(docs.clone()), appdata_local: None };
        let savoir = vec![
            RacineSavoir { nom: "docs_kh".into(), base: crate::mods::RACINE_MY_GAMES.into(), chemin: DOCS_KH.into(), outil: None },
            RacineSavoir { nom: "scripts_kh2".into(), base: crate::mods::RACINE_MY_GAMES.into(), chemin: format!("{DOCS_KH}/scripts/kh2"), outil: None },
            RacineSavoir { nom: "parties_kh".into(), base: crate::mods::RACINE_MY_GAMES.into(), chemin: format!("{DOCS_KH}/Steam"), outil: None },
        ];
        let interdits = vec![(crate::mods::RACINE_MY_GAMES.to_string(), format!("{DOCS_KH}/Steam"))];
        let recu = d.path().join("local-0e3bb6ad0c159c72.archive");
        Bac { garde: crate::mods::dossier_mods(&jeu), recu, racines, savoir, interdits, scripts: docs.join(DOCS_KH).join("scripts").join("kh2"), _d: d }
    }

    /// Le script reçu (1030 octets) et son action, avec l'empreinte du fichier fabriqué.
    fn recevoir(b: &Bac) -> PoserFichierSeul {
        let contenu: Vec<u8> = b"-- 100% Drop Rate\r\n".iter().copied().cycle().take(1030).collect();
        std::fs::write(&b.recu, &contenu).unwrap();
        let mut a = PoserFichierSeul::depuis(&action(), Some(ML)).unwrap();
        a.sha256 = crate::sauvegarde::empreinte(&b.recu).unwrap();
        a
    }

    fn script<'a>(a: &'a PoserFichierSeul) -> ScriptAPoser<'a> {
        ScriptAPoser { action: a, domaine: "kingdomhearts2finalmix", mod_nom: "100% Drop Rate", cle_outil: "luabackend_steam", quand: "2026-12-30T12:00:00+01:00", revision_plan: Some("8730eddc") }
    }

    fn poser(b: &Bac, a: &PoserFichierSeul) -> Resultat<ScriptPose> {
        poser_script_lua(&b.racines, &b.garde, JEU, crate::patchs_kh::AbriFait::pour_test(JEU), &b.savoir, &b.interdits, &b.recu, &script(a))
    }

    /// Un LuaBackend posé dans la collection (manifeste d'outil seul : sa pose est testée dans `mods`).
    fn luabackend(b: &Bac, cle: &str) {
        let m = crate::mods::Manifeste {
            cle: crate::mods_outils::cle_manifeste_outil(cle),
            etat: "installe".into(),
            outil: Some(crate::mods_outils::OutilPose { cle: cle.into(), nom: "LuaBackend".into(), version: "lot-seb".into(), revision: "e4d3eb060932".into(), sha256: "e4".repeat(32), portee: "jeu".into(), requiert: vec![] }),
            ..Default::default()
        };
        crate::mods::ecrire_manifeste(&b.garde, &m).unwrap();
    }

    #[test]
    fn script_pose_sur_abri_verifie_puis_manifeste_puis_retrait() {
        let b = bac();
        luabackend(&b, "luabackend_steam");
        let a = recevoir(&b);
        // Une preuve d'abri d'un autre jeu : rien n'est fait.
        let e = poser_script_lua(&b.racines, &b.garde, JEU, crate::patchs_kh::AbriFait::pour_test(JEU + 1), &b.savoir, &b.interdits, &b.recu, &script(&a)).unwrap_err();
        assert_eq!(e.to_string(), crate::patchs_kh::ABRI_AUTRE_JEU);
        assert!(!b.scripts.exists());
        let p = poser(&b, &a).unwrap();
        assert_eq!(p.chemin, b.scripts.join("100% Drop Rate.lua"));
        assert_eq!(p.a_activer, None, "LuaBackend posé");
        assert_eq!(std::fs::read(&p.chemin).unwrap(), std::fs::read(&b.recu).unwrap());
        assert!(!b.scripts.join("100% Drop Rate.lua.frogtend-tmp").exists());
        let m = crate::mods::installes_dans(&b.garde).into_iter().find(|m| m.cle == p.cle).unwrap();
        assert_eq!((m.mod_local.as_deref(), m.outils_requis.as_slice()), (Some(ML), ["luabackend_steam".to_string()].as_slice()));
        assert_eq!(m.fichiers[0].racine, crate::mods::RACINE_MY_GAMES);
        // Le retrait : le fichier vaut notre empreinte, il part (et les dossiers créés, vides).
        let r = retirer_script_lua(&b.racines, &b.garde, &p.cle).unwrap();
        assert_eq!(r, RetraitScript { retire: true, laisse: None });
        assert!(!p.chemin.exists() && !b.scripts.exists());
        assert!(b.racines.documents_my_games.as_ref().unwrap().join(DOCS_KH).join("Steam").join("123").is_dir(), "les parties jamais touchées");
    }

    #[test]
    fn script_change_depuis_la_pose_est_laisse_et_dit() {
        let b = bac();
        luabackend(&b, "luabackend_steam");
        let a = recevoir(&b);
        let p = poser(&b, &a).unwrap();
        std::fs::write(&p.chemin, b"-- modifie par la personne").unwrap();
        let r = retirer_script_lua(&b.racines, &b.garde, &p.cle).unwrap();
        assert_eq!(r, RetraitScript { retire: false, laisse: Some(SCRIPT_CHANGE_LAISSE) });
        assert_eq!(std::fs::read(&p.chemin).unwrap(), b"-- modifie par la personne", "laissé tel quel");
    }

    #[test]
    fn script_sans_luabackend_est_a_activer() {
        let b = bac();
        let a = recevoir(&b);
        let p = poser(&b, &a).unwrap();
        assert_eq!(p.a_activer, Some(A_ACTIVER_LUABACKEND));
        let m = crate::mods::installes_dans(&b.garde).into_iter().find(|m| m.cle == p.cle).unwrap();
        assert_eq!(m.a_activer, [A_ACTIVER_LUABACKEND.to_string()]);
        // Un LuaBackend de l'AUTRE boutique compte aussi (l'outil est partagé par la collection).
        let b2 = bac();
        luabackend(&b2, "luabackend_epic");
        let a2 = recevoir(&b2);
        assert_eq!(poser(&b2, &a2).unwrap().a_activer, None);
    }

    #[test]
    fn script_un_fichier_deja_la_n_est_jamais_ecrase() {
        let b = bac();
        let a = recevoir(&b);
        std::fs::create_dir_all(&b.scripts).unwrap();
        std::fs::write(b.scripts.join("100% Drop Rate.lua"), b"-- le sien").unwrap();
        assert_eq!(poser(&b, &a).unwrap_err().to_string(), SCRIPT_DEJA_LA);
        // Même taille, autre contenu : refusé aussi (seule l'empreinte exacte adopte).
        let n = a.taille_octets as usize;
        std::fs::write(b.scripts.join("100% Drop Rate.lua"), vec![b'x'; n]).unwrap();
        assert_eq!(poser(&b, &a).unwrap_err().to_string(), SCRIPT_DEJA_LA);
        std::fs::write(b.scripts.join("100% Drop Rate.lua"), b"-- le sien").unwrap();
        assert_eq!(std::fs::read(b.scripts.join("100% Drop Rate.lua")).unwrap(), b"-- le sien");
        assert!(crate::mods::installes_dans(&b.garde).is_empty());
        // Posé par un AUTRE mod de Frogtend : refusé aussi (sa raison).
        std::fs::remove_file(b.scripts.join("100% Drop Rate.lua")).unwrap();
        let p = poser(&b, &a).unwrap();
        let mut a2 = a.clone();
        a2.mod_local = "1111111111111111".into();
        assert_eq!(poser(&b, &a2).unwrap_err().to_string(), SCRIPT_D_UN_AUTRE_MOD);
        assert!(p.chemin.is_file());
    }

    /// Essai KH de Seb (30/12) : « 100% Drop Rate » déjà dans ses scripts, octet pour octet celui de Firehouse. Il est
    /// adopté (le mod est noté posé), jamais réécrit, et le retrait ne l'efface pas (il était là avant).
    #[test]
    fn script_identique_deja_la_est_adopte_sans_rien_ecrire_et_garde_au_retrait() {
        let b = bac();
        let a = recevoir(&b);
        std::fs::create_dir_all(&b.scripts).unwrap();
        let dest = b.scripts.join("100% Drop Rate.lua");
        std::fs::copy(&b.recu, &dest).unwrap();
        let avant = std::fs::metadata(&dest).unwrap().modified().unwrap();
        let p = poser(&b, &a).unwrap();
        assert_eq!(p.chemin, dest);
        assert_eq!(std::fs::metadata(&dest).unwrap().modified().unwrap(), avant, "jamais réécrit");
        let m = crate::mods::installes_dans(&b.garde);
        let m = m.iter().find(|m| m.mod_local.as_deref() == Some(ML)).expect("noté posé");
        assert!(m.fichiers.is_empty(), "aucun fichier à nous : {:?}", m.fichiers);
        assert_eq!(m.outils_requis, vec!["luabackend_steam".to_string()]);
        let r = retirer_script_lua(&b.racines, &b.garde, &m.cle).unwrap();
        assert!(r.laisse.is_none());
        assert_eq!(std::fs::read(&dest).unwrap(), std::fs::read(&b.recu).unwrap(), "le sien reste après le retrait");
        assert!(crate::mods::installes_dans(&b.garde).iter().all(|x| x.mod_local.as_deref() != Some(ML)));
        assert_eq!(std::fs::read_dir(&b.scripts).unwrap().count(), 1, "aucun provisoire laissé");
    }

    #[test]
    fn script_jamais_sous_un_ne_jamais_ecraser_par_prefixe() {
        let b = bac();
        let a = recevoir(&b);
        // `ne_jamais_ecraser` = le DOSSIER `…/Steam` : tout ce qu'il contient est protégé.
        let mut dans_les_parties = a.clone();
        dans_les_parties.vers_racine = "parties_kh".into();
        assert_eq!(poser(&b, &dans_les_parties).unwrap_err().to_string(), SCRIPT_PROTEGE);
        assert!(!b.racines.documents_my_games.as_ref().unwrap().join(DOCS_KH).join("Steam").join("100% Drop Rate.lua").exists());
        // Une racine inconnue du savoir, ou une base nue : refus.
        let mut inconnue = a.clone();
        inconnue.vers_racine = "scripts_kh9".into();
        assert!(poser(&b, &inconnue).is_err());
        let mut base = a.clone();
        base.vers_racine = "documents_my_games".into();
        assert!(poser(&b, &base).is_err());
        assert!(crate::mods::installes_dans(&b.garde).is_empty());
    }

    #[test]
    fn script_un_provisoire_deja_la_n_est_jamais_efface() {
        let b = bac();
        let a = recevoir(&b);
        std::fs::create_dir_all(&b.scripts).unwrap();
        let tmp = b.scripts.join("100% Drop Rate.lua.frogtend-tmp");
        std::fs::write(&tmp, b"pas a nous").unwrap();
        assert_eq!(poser(&b, &a).unwrap_err().to_string(), PROVISOIRE_DEJA_LA);
        assert_eq!(std::fs::read(&tmp).unwrap(), b"pas a nous", "jamais effacé ni réécrit");
        assert!(!b.scripts.join("100% Drop Rate.lua").exists());
        // Sans provisoire : posé, et le provisoire (le nôtre) ne reste pas.
        std::fs::remove_file(&tmp).unwrap();
        let p = poser(&b, &a).unwrap();
        assert!(p.chemin.is_file() && !tmp.exists());
    }

    #[test]
    fn mise_a_jour_les_adoptes_d_avant_sont_reportes() {
        let pose = |chemin: &str, sorte: &str| Pose { chemin: chemin.into(), sorte: sorte.into(), sha256_pose: "a".repeat(64), sha256_origine: None, racine: crate::mods::RACINE_JEU.into() };
        let anciens = [pose("DBGHELP.dll", SORTE_ADOPTE), pose("lua54.dll", SORTE_ADOPTE), pose("LuaBackend.toml", "ajoute")];
        let r = reporter_adoptes(&[pose("dbghelp.dll", SORTE_ADOPTE)], &anciens);
        let noms: Vec<&str> = r.iter().map(|p| p.chemin.as_str()).collect();
        assert_eq!(noms, ["dbghelp.dll", "lua54.dll"], "les adoptés seuls, sans doublon");
    }

    #[test]
    fn noms_reserves_avec_chiffres_en_exposant() {
        for n in ["COM\u{b9}.lua", "com\u{b2}.lua", "LPT\u{b3}.lua", "lpt1.lua", "CON.lua", "nul.lua"] {
            assert!(!nom_lua_sur(n), "{n} réservé");
            assert!(crate::mods::nom_reserve(n), "{n}");
        }
        for n in ["COMPUTER.lua", "COM10.lua", "LPT.lua", "Com\u{e8}te.lua", "CONSOLE.lua", "100% Drop Rate.lua", "LPT\u{b9}0.lua"] {
            assert!(nom_lua_sur(n), "{n} ordinaire");
        }
    }

    #[test]
    fn le_dossier_des_scripts_part_avec_le_dernier_script_s_il_est_vide() {
        let b = bac();
        luabackend(&b, "luabackend_steam");
        let a = recevoir(&b);
        let p1 = poser(&b, &a).unwrap();
        let mut a2 = a.clone();
        a2.mod_local = "1111111111111111".into();
        a2.vers = "Autre.lua".into();
        let p2 = poser(&b, &a2).unwrap();
        // Le premier part : le dossier reste (un autre script de Frogtend y est).
        retirer_script_lua(&b.racines, &b.garde, &p1.cle).unwrap();
        assert!(b.scripts.is_dir() && p2.chemin.is_file());
        // Le dernier part : le dossier vide aussi (et `scripts` créé par Frogtend).
        retirer_script_lua(&b.racines, &b.garde, &p2.cle).unwrap();
        assert!(!b.scripts.exists() && !b.scripts.parent().unwrap().exists());
        assert!(dossiers_crees(&b.garde).is_empty());
        // Le script restant effacé à la main (son manifeste reste) : le dossier, vide, attend le DERNIER retrait.
        let p1 = poser(&b, &a).unwrap();
        let p2 = poser(&b, &a2).unwrap();
        std::fs::remove_file(&p2.chemin).unwrap();
        retirer_script_lua(&b.racines, &b.garde, &p1.cle).unwrap();
        assert!(b.scripts.is_dir(), "un script de Frogtend y est encore noté");
        retirer_script_lua(&b.racines, &b.garde, &p2.cle).unwrap();
        assert!(!b.scripts.exists());
        // Un fichier de la personne dans le dossier : il reste, le dossier aussi.
        let p3 = poser(&b, &a).unwrap();
        std::fs::write(b.scripts.join("le sien.lua"), b"--").unwrap();
        retirer_script_lua(&b.racines, &b.garde, &p3.cle).unwrap();
        assert!(b.scripts.join("le sien.lua").is_file());
        assert!(!dossiers_crees(&b.garde).is_empty(), "noté tant qu'il reste");
    }

    #[test]
    fn script_recu_verifie_avant_tout() {
        let b = bac();
        let a = recevoir(&b);
        let mut faux = a.clone();
        faux.sha256 = "0".repeat(64);
        assert_eq!(poser(&b, &faux).unwrap_err().to_string(), SCRIPT_RECU_DIFFERENT);
        let mut taille = a.clone();
        taille.taille_octets = 1029;
        assert!(poser(&b, &taille).is_err());
        assert!(!b.scripts.exists(), "rien n'est créé");
        assert!(crate::mods::installes_dans(&b.garde).is_empty());
    }
}
