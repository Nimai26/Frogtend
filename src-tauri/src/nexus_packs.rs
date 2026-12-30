//! M4a (04/12) : les PACKS de mods d'un jeu PC (contrat 1.64, Firehouse 4.49.0), lus sur les exemples RÉELS du 04/12
//! (`fixtures/nexus164/`, recopiés tels quels de `docs/EXEMPLES-API-JEUX-V1.md`, section « 📦 1.64 »).
//!
//! Un pack = un nom, un auteur (une personne, ou `firehouse` pour le pack ⭐ « Conseillé »), un partage (`prive` ou
//! `famille`), et des ÉLÉMENTS dans l'ordre de pose : `{sorte: "mod", mod_id, file_id|null, choix|null, nom}` ou
//! `{sorte: "outil", cle}`. Une sorte inconnue de Frogtend fait sauter l'ÉLÉMENT, jamais le pack ; un champ inconnu est
//! ignoré. Le pack ne pose rien lui-même : son plan (`GET …/pack/{id}/plan`) chiffre UN accord, puis Frogtend pose
//! élément par élément avec les routes existantes (1.62/1.63).
//!
//! Les erreurs : 400 `pack_invalide` (le motif de Firehouse, montré), 404 `introuvable` (neutre : un pack invisible ou
//! inexistant), 403 `pas_l_auteur`, 409 `pack_change` (le pack actuel dans le corps : relu). Le journal ne dit jamais un
//! nom de pack ni un pseudo : des identifiants et des nombres.

use crate::erreurs::{Erreur, Resultat};
use crate::nexus_relais as nr;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Au plus ce nombre d'éléments par pack (contrat 1.64, § 8).
pub const ELEMENTS_MAX: usize = 100;
/// Le nom d'un pack : 1 à 80 caractères (contrat 1.64, § 1).
pub const NOM_MAX: usize = 80;
/// Les états d'un élément du plan que Frogtend connaît (contrat 1.64, § 4).
pub const ETATS_ELEMENT: [&str; 6] = ["pret", "a_obtenir", "a_choisir", "refuse", "incompatible", "conflit"];
/// Besoin 97 (contrat 1.64 § 9) : au plus ce nombre de mods gardés (`garder=`) dans un plan commun.
pub const GARDER_MAX: usize = 100;
/// Besoin 97 : un plan commun qui ne vaut pas pour le pack complété demandé (ou un plan simple qui en porte un).
pub const AVEC_PAS_PRIS: &str = "Firehouse a répondu pour un autre pack de base : rien n'est installé. Réessaie dans un moment.";
/// Besoin 97 : un pack qui ne complète pas (ou plus) le pack demandé.
pub const AVEC_PAS_COMPLETE: &str = "Ce pack ne complète plus l'autre pack : relis les packs avant de continuer. Rien n'est installé.";

pub const PAS_L_AUTEUR: &str = "Seul l'auteur de ce pack (ou un admin) peut le changer ou le supprimer. Tu peux le copier dans tes packs.";
pub const PACK_INTROUVABLE: &str = "Ce pack n'existe plus (ou il ne t'est pas visible).";
pub const PACK_CHANGE: &str = "Le pack a changé chez Firehouse depuis ta lecture : relis-le avant de continuer.";
pub const PLAN_TROP_LONG: &str = "Firehouse calcule encore le plan de ce pack depuis longtemps : réessaie dans quelques minutes. Rien n'est installé.";
pub const SORTE_INCONNUE: &str = "Frogtend ne sait pas encore installer ce genre d'élément : il est sauté.";
pub const ELEMENT_ILLISIBLE: &str = "Firehouse décrit cet élément d'une façon que Frogtend ne sait pas lire : il est sauté.";
pub const ETAT_INCONNU: &str = "Frogtend ne connaît pas l'état que Firehouse donne à cet élément : il est sauté.";
pub const ILLISIBLE: &str = "Firehouse a envoyé une réponse illisible pour ce pack.";
/// 404 sur la liste des packs : le jeu (pas un pack) est inconnu ou invisible.
pub const PACKS_INCONNUS: &str = "Firehouse ne connaît pas encore les packs de ce jeu (ou ils ne te sont pas visibles).";
/// L'attente du calcul du plan d'un pack (`202 en_cours`) : au plus ce nombre de secondes.
pub const PLAN_ATTENTE_MAX_S: u64 = 5 * 60;
/// MS3c (contrat 1.71 § 3) : un preset qui n'est pas l'une des propositions LUES du pack (refusé sur place, rien ne part),
/// ou que Firehouse refuse (400 `pack_invalide`, une seule question, jamais rejouée).
pub const PRESET_PAS_PROPOSE: &str = "Ce preset n'est plus proposé pour ta copie : relis les packs et choisis-en un autre (ou aucun). Rien n'est installé.";
/// MS3c : un plan qui ne reprend pas le preset demandé (`preset_choisi` absent ou différent) n'est jamais suivi.
pub const PRESET_PAS_PRIS: &str = "Firehouse n'a pas pris en compte le preset choisi : rien n'est installé. Réessaie dans un moment.";
/// MS3c : un preset ne se demande qu'avec la boutique de la copie (le pack adapté).
pub const PRESET_SANS_BOUTIQUE: &str = "Un preset ne se choisit que pour un jeu installé depuis une boutique connue : rien n'est installé.";
/// MS3c : un état de préparation que Frogtend ne connaît pas (le pack de base est montré).
pub const ADAPTE_ETAT_INCONNU: &str = "Firehouse dit ce pack dans un état de préparation que Frogtend ne connaît pas : c'est le pack de base.";
/// MS3c (contrat 1.71 § 2) : les états de préparation du pack adapté à la copie.
pub const ETATS_ADAPTE: [&str; 3] = ["pret", "en_preparation", "indisponible"];
/// MS3c : au plus ce nombre de presets proposés (contrat 1.71 § 1 : trois).
pub const PRESETS_MAX: usize = 3;

/// Un identifiant de pack sûr dans une route (`1`, `conseille`…).
pub fn pack_id_valable(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Une révision de pack sûre dans un en-tête (`be29c528f083`).
pub fn revision_valable(r: &str) -> bool {
    (1..=128).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

/// Le nom donné par la personne, nettoyé : 1 à 80 caractères, sans caractère de contrôle ; sinon `None`.
pub fn nom_net(n: &str) -> Option<String> {
    let n = n.split_whitespace().collect::<Vec<_>>().join(" ");
    (!n.is_empty() && n.chars().count() <= NOM_MAX && !n.chars().any(char::is_control)).then_some(n)
}

/// Un partage connu (`prive` ou `famille`).
pub fn partage_valable(p: &str) -> bool {
    p == "prive" || p == "famille"
}

fn texte(v: &Value, max: usize) -> Option<String> {
    let t: String = v.as_str()?.trim().chars().filter(|c| !c.is_control()).take(max).collect();
    (!t.is_empty()).then_some(t)
}

/// L'auteur d'un pack : une personne (pseudo, nom affiché) ou Firehouse.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct AuteurPack {
    /// `personne`, `firehouse` ; une autre sorte : `autre`.
    pub sorte: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub nom_affiche: Option<String>,
}

/// La version du jeu pour laquelle le pack a été composé.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct VersionPack {
    #[serde(default)]
    pub affichee: Option<String>,
    #[serde(default)]
    pub exe: Option<String>,
}

impl VersionPack {
    /// La version à dire (« 2.50 ») : l'affichée, sinon celle du programme.
    pub fn dite(&self) -> Option<&str> {
        self.affichee.as_deref().or(self.exe.as_deref())
    }
}

/// Un pack tel que la liste le donne (sans ses éléments).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct PackResume {
    pub id: String,
    pub nom: String,
    pub jeu: String,
    pub auteur: AuteurPack,
    /// `prive` ou `famille`.
    pub partage: String,
    #[serde(default)]
    pub adulte: bool,
    #[serde(default)]
    pub version_jeu: Option<VersionPack>,
    pub revision: String,
    #[serde(default)]
    pub cree_le: Option<String>,
    #[serde(default)]
    pub maj_le: Option<String>,
    #[serde(default)]
    pub nb_elements: usize,
    /// MS3c (contrat 1.71 § 2) : la préparation du pack pour la boutique de la copie (seul `conseille`, demandé avec
    /// `?boutique=`). `None` : pas servi (Firehouse d'avant 1.71, pack personnel, ou sans boutique) — comme avant.
    #[serde(default)]
    pub adapte: Option<Adapte>,
    /// MS3c (contrat 1.71 § 2) : les presets ReShade au choix, TELS QUE servis (au plus 3, dans l'ordre). `None` : pas
    /// servi ; toujours `Some([])` quand `adapte.etat` n'est pas `pret` (réponse de Firehouse du 15/12).
    #[serde(default)]
    pub presets_au_choix: Option<Vec<PresetAuChoix>>,
    /// Besoin 97 (contrat 1.64 § 9 a) : l'identifiant du pack que celui-ci COMPLÈTE (« ⭐ Conseillé (admins) » complète
    /// « ⭐ Conseillé ») ; `None` : aucun, invisible, ou une forme douteuse (jamais deviné).
    #[serde(default)]
    pub complete: Option<String>,
}

/// MS3c : un mod retiré du pack adapté (aucun équivalent pour cette copie), avec la raison en phrase.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct RetireAdapte {
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub nom: Option<String>,
    #[serde(default)]
    pub motif: Option<String>,
}

/// MS3c (contrat 1.71 § 2) : `adapte` du pack conseillé. `etat` : `pret` (éléments adaptés), `en_preparation` (pack de
/// base, relire au rythme de `Retry-After`) ou `indisponible` (pack de base, `motif` en phrase). Un état inconnu est lu
/// `indisponible`, avec le motif de Frogtend (jamais pris pour `pret`).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Adapte {
    #[serde(default)]
    pub boutique: Option<String>,
    pub etat: String,
    #[serde(default)]
    pub motif: Option<String>,
    #[serde(default)]
    pub retires: Vec<RetireAdapte>,
}

impl Adapte {
    pub fn pret(&self) -> bool {
        self.etat == "pret"
    }
    pub fn en_preparation(&self) -> bool {
        self.etat == "en_preparation"
    }
}

/// MS3c (contrat 1.71 § 2) : un preset ReShade proposé (image servie par Firehouse pour CE mod, avec son empreinte : la
/// vignette passe par `vignette.localhost/<jeu>/<mod_id>/<empreinte>` ; une image douteuse : ni l'une ni l'autre).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct PresetAuChoix {
    pub mod_id: u64,
    #[serde(default)]
    pub nom: Option<String>,
    #[serde(default)]
    pub endorsements: Option<u64>,
    #[serde(default)]
    pub raison: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub image_empreinte: Option<String>,
}

/// MS3c (contrat 1.71 § 2) : le mod qu'un élément REMPLAÇANT remplace, et pourquoi.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Remplace {
    pub mod_id: Option<u64>,
    pub nom: Option<String>,
    pub motif: Option<String>,
}

/// `adapte` servi → lu (absent ou pas un objet : `None`). Une boutique hors de la liste fermée : `None` aussi.
pub fn lire_adapte(v: &Value) -> Option<Adapte> {
    let o = v.as_object()?;
    let etat_servi = o.get("etat").and_then(Value::as_str).unwrap_or("");
    let (etat, motif) = if ETATS_ADAPTE.contains(&etat_servi) {
        (etat_servi.to_string(), o.get("motif").and_then(|m| texte(m, 400)))
    } else {
        ("indisponible".to_string(), Some(ADAPTE_ETAT_INCONNU.to_string()))
    };
    let retires = o
        .get("retires")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(ELEMENTS_MAX)
        .filter(|x| x.is_object())
        .map(|x| RetireAdapte { mod_id: x["mod_id"].as_u64().filter(|m| *m > 0), nom: texte(&x["nom"], 200), motif: texte(&x["motif"], 400) })
        .collect();
    Some(Adapte { boutique: o.get("boutique").and_then(Value::as_str).filter(|b| nr::boutique_du_contrat(b)).map(String::from), etat, motif, retires })
}

/// `presets_au_choix` servi → lu (absent ou pas une liste : `None`) ; un preset sans numéro est écarté ; au plus
/// `PRESETS_MAX`, sans doublon, dans l'ordre servi. `domaine` : le jeu du pack (l'image doit être celle de CE mod).
pub fn lire_presets(v: &Value, domaine: &str) -> Option<Vec<PresetAuChoix>> {
    let l = v.as_array()?;
    let mut r: Vec<PresetAuChoix> = Vec::new();
    for x in l {
        let Some(mod_id) = x["mod_id"].as_u64().filter(|m| *m > 0) else { continue };
        if r.iter().any(|p| p.mod_id == mod_id) {
            continue;
        }
        let (image, image_empreinte) = nr::image_et_empreinte(x["image"].as_str().map(String::from), x["image_empreinte"].as_str().map(String::from), domaine, mod_id);
        r.push(PresetAuChoix { mod_id, nom: texte(&x["nom"], 200), endorsements: x["endorsements"].as_u64(), raison: texte(&x["raison"], 400), image, image_empreinte });
        if r.len() == PRESETS_MAX {
            break;
        }
    }
    Some(r)
}

/// `remplace` d'un élément servi → lu (absent, nul ou pas un objet : `None`).
pub fn lire_remplace(v: &Value) -> Option<Remplace> {
    let o = v.as_object()?;
    Some(Remplace { mod_id: o.get("mod_id").and_then(Value::as_u64).filter(|m| *m > 0), nom: o.get("nom").and_then(|n| texte(n, 200)), motif: o.get("motif").and_then(|m| texte(m, 400)) })
}

/// MS3c : ce preset est-il l'une des propositions LUES de ce pack (adapté, prêt) ? Sinon : refusé sur place.
pub fn preset_propose(p: &PackResume, preset: u64) -> Resultat<()> {
    let propose = p.adapte.as_ref().is_some_and(Adapte::pret) && p.presets_au_choix.as_ref().is_some_and(|l| l.iter().any(|x| x.mod_id == preset));
    if propose {
        Ok(())
    } else {
        Err(Erreur::Refus(PRESET_PAS_PROPOSE.into()))
    }
}

/// Un élément d'un pack. `sorte` : `mod`, `outil`, ou `inconnue` (une sorte que Frogtend ne connaît pas encore, ou un
/// élément illisible : montré et sauté, jamais le pack entier).
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct ElementPack {
    pub sorte: String,
    pub mod_id: Option<u64>,
    /// `None` : « le fichier principal le plus récent compatible » (non épinglé).
    pub file_id: Option<u64>,
    /// Les choix FOMOD enregistrés (`"id1,id2"` chez Firehouse).
    pub choix: Option<Vec<String>>,
    pub nom: Option<String>,
    pub cle: Option<String>,
    /// MS3c (contrat 1.71 § 2) : un REMPLAÇANT du pack adapté — le mod remplacé et pourquoi (absent : pas un remplaçant).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remplace: Option<Remplace>,
    /// MS3c : la phrase du remplaçant pour la personne (ou rien).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raison: Option<String>,
}

/// Un pack complet. `bruts` : les éléments TELS QUE Firehouse les a servis (renvoyés tels quels à une modification :
/// un élément d'une sorte inconnue n'est jamais perdu par Frogtend).
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Pack {
    #[serde(flatten)]
    pub resume: PackResume,
    pub elements: Vec<ElementPack>,
    #[serde(skip)]
    pub bruts: Vec<Value>,
}

/// Les choix FOMOD d'un élément (`"id1,id2"`), lus un à un (un id douteux : écarté).
pub fn choix_lus(v: &Value) -> Option<Vec<String>> {
    let l: Vec<String> = v.as_str()?.split(',').map(str::trim).filter(|c| nr::id_choix_sur(c)).map(String::from).collect();
    (!l.is_empty()).then_some(l)
}

/// Un élément servi → ce que Frogtend en lit.
pub fn lire_element(v: &Value) -> ElementPack {
    let sorte = v["sorte"].as_str().unwrap_or("");
    match sorte {
        "mod" => match v["mod_id"].as_u64() {
            Some(mod_id) if mod_id > 0 => ElementPack {
                sorte: "mod".into(),
                mod_id: Some(mod_id),
                file_id: v["file_id"].as_u64(),
                choix: choix_lus(&v["choix"]),
                nom: texte(&v["nom"], 200),
                cle: None,
                remplace: lire_remplace(&v["remplace"]),
                raison: texte(&v["raison"], 400),
            },
            _ => ElementPack { sorte: "inconnue".into(), nom: texte(&v["nom"], 200), ..Default::default() },
        },
        "outil" => match v["cle"].as_str().filter(|c| crate::mods_outils::cle_outil_sure(c)) {
            Some(c) => ElementPack { sorte: "outil".into(), cle: Some(c.to_string()), nom: texte(&v["nom"], 200), ..Default::default() },
            // Une clé illisible : l'élément est sauté, mais garde son nom (dit à la personne).
            None => ElementPack { sorte: "inconnue".into(), nom: texte(&v["nom"], 200), ..Default::default() },
        },
        _ => ElementPack { sorte: "inconnue".into(), nom: texte(&v["nom"], 200), ..Default::default() },
    }
}

/// Un pack résumé servi (une entrée de `GET packs`, ou un pack complet) ; `None` : illisible (écarté).
pub fn lire_resume(v: &Value) -> Option<PackResume> {
    let id = match &v["id"] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    if !pack_id_valable(&id) {
        return None;
    }
    let nom = texte(&v["nom"], 200)?;
    let revision = v["revision"].as_str().filter(|r| revision_valable(r))?.to_string();
    let a = &v["auteur"];
    let sorte = match a["sorte"].as_str() {
        Some(s @ ("personne" | "firehouse")) => s.to_string(),
        _ => "autre".into(),
    };
    let auteur = AuteurPack { sorte, username: texte(&a["username"], 80), nom_affiche: texte(&a["nom_affiche"], 80) };
    // Un partage inconnu n'est jamais dit « famille » (prudence).
    let partage = v["partage"].as_str().filter(|p| partage_valable(p)).unwrap_or("prive").to_string();
    let version_jeu = v["version_jeu"]
        .as_object()
        .map(|o| VersionPack { affichee: o.get("affichee").and_then(|x| texte(x, 60)), exe: o.get("exe").and_then(|x| texte(x, 60)) })
        .filter(|x| x.affichee.is_some() || x.exe.is_some());
    let nb_elements = v["nb_elements"].as_u64().map(|n| n as usize).or_else(|| v["elements"].as_array().map(Vec::len)).unwrap_or(0);
    let jeu = texte(&v["jeu"], 120).unwrap_or_default();
    // MS3c : `adapte` et `presets_au_choix` tels que servis ; un preset n'est jamais proposé hors d'un pack `pret`.
    let adapte = lire_adapte(&v["adapte"]);
    let presets_au_choix = lire_presets(&v["presets_au_choix"], &jeu).map(|l| if adapte.as_ref().is_some_and(Adapte::pret) { l } else { Vec::new() });
    // Besoin 97 : `complete` lu strictement (un identifiant sûr, jamais le pack lui-même) ; sinon aucun.
    let complete = match &v["complete"] {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
    .filter(|c| pack_id_valable(c) && *c != id);
    Some(PackResume {
        complete,
        id,
        nom,
        jeu,
        adapte,
        presets_au_choix,
        auteur,
        partage,
        adulte: v["adulte"].as_bool().unwrap_or(false),
        version_jeu,
        revision,
        cree_le: texte(&v["cree_le"], 40),
        maj_le: texte(&v["maj_le"], 40),
        nb_elements,
    })
}

/// Un pack complet servi (`v` : l'objet pack).
pub fn lire_pack(v: &Value) -> Resultat<Pack> {
    let resume = lire_resume(v).ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?;
    let bruts: Vec<Value> = v["elements"].as_array().cloned().ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?;
    let elements = bruts.iter().map(lire_element).collect();
    Ok(Pack { resume: PackResume { nb_elements: bruts.len(), ..resume }, elements, bruts })
}

/// La liste servie par `GET packs` : chaque entrée lue à part (une illisible est écartée, comptée).
pub fn lire_packs(v: &Value) -> Resultat<(Vec<PackResume>, usize)> {
    let l = v["packs"].as_array().ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?;
    let lus: Vec<PackResume> = l.iter().filter_map(lire_resume).collect();
    Ok((lus.clone(), l.len() - lus.len()))
}

/// Les gestes courts d'une liste `[{geste_court}]` (au niveau du pack : réunis, 2 au plus par élément) ; une forme
/// inconnue : écartée (les gestes de chaque mod sont revérifiés par son propre plan, avant sa pose).
pub fn gestes_lus(l: &Value) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    for g in l.as_array().into_iter().flatten().take(2 * ELEMENTS_MAX) {
        if let Some(t) = g["geste_court"].as_str().map(str::trim).filter(|t| !t.is_empty() && t.chars().count() <= 300 && !t.contains(['\r', '\n'])) {
            if !r.iter().any(|x| x == t) {
                r.push(t.to_string());
            }
        }
    }
    r
}

/// Des clés d'outil (de forme sûre, sans doublon).
fn cles_lues(v: &Value) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    for c in v.as_array().into_iter().flatten().filter_map(Value::as_str) {
        if crate::mods_outils::cle_outil_sure(c) && !r.iter().any(|x| x == c) {
            r.push(c.to_string());
        }
    }
    r
}

/// Un élément du plan d'un pack.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct ElementPlan {
    pub index: usize,
    /// `mod`, `outil`, ou `inconnue` (sauté).
    pub sorte: String,
    pub mod_id: Option<u64>,
    pub cle: Option<String>,
    pub nom: String,
    /// `pret`, `a_obtenir`, `a_choisir`, `refuse` ou `incompatible` (un état inconnu : `refuse`, motif de Frogtend).
    pub etat: String,
    pub motif: Option<String>,
    pub revision_plan: Option<String>,
    pub file_id_retenu: Option<u64>,
    pub taille_octets: Option<u64>,
    pub taille_decompressee: Option<u64>,
    /// Les outils du plan prêt de cet élément (ou de l'outil lui-même).
    pub outils: Vec<String>,
    /// Les outils attendus d'un élément `a_obtenir` (estimés sur l'aperçu).
    pub outils_attendus: Vec<String>,
    pub avertissements: Vec<nr::AvertissementFh>,
    pub a_la_main: Vec<String>,
    /// Les prérequis Nexus de cet élément (`mod_id`), facultatifs compris.
    pub prerequis: Vec<u64>,
    /// MS3c (réponse Q2 de Firehouse) : ceux de `prerequis` qui sont FACULTATIFS (décochables, décochés d'abord).
    pub prerequis_facultatifs: Vec<u64>,
    /// MS3c (réponse Q2) : la liste du 1.70 § 2.1 de cet élément (`besoin`, `etat`, `motif`). `None` : pas servie
    /// (Firehouse plus ancien). Un facultatif NON posable n'est que là (Q5), jamais dans `prerequis`.
    pub prerequis_attendus: Option<Vec<nr::PrerequisAttendu>>,
    pub compatibilite: Option<nr::Compatibilite>,
    /// MS3c (contrat 1.71 § 2) : un remplaçant du pack adapté (le mod remplacé, et pourquoi).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remplace: Option<Remplace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raison: Option<String>,
    /// MS3c (contrat 1.71 § 3) : l'élément est le preset choisi (`?preset=`), en dernier.
    pub preset_choisi: bool,
    /// Besoin 97 (contrat 1.64 § 9 b) : le ou les packs d'où vient l'élément (plan commun) ; vide : un plan simple.
    pub packs: Vec<String>,
}

impl ElementPlan {
    /// L'élément peut-il être posé (après, pour `a_obtenir`, une préparation chez Firehouse ; pour `a_choisir`, des
    /// choix faits une fois) ?
    pub fn a_poser(&self) -> bool {
        matches!(self.etat.as_str(), "pret" | "a_obtenir" | "a_choisir")
    }
}

/// Un prérequis qui est aussi un élément du pack (`installer_prerequis` vers lui : l'élément fait foi).
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct PrerequisDansLePack {
    pub mod_id: u64,
    pub index: usize,
}

/// Le plan d'un pack (`GET …/pack/{id}/plan`) : l'accord unique.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct PlanPack {
    pub pack_id: String,
    pub pack_revision: String,
    /// MS3c (réponse Q6) : la révision du pack SANS le preset, à comparer à celle du pack lu. `None` : pas servie
    /// (Firehouse d'avant 1.71) — `pack_revision` fait foi.
    pub pack_revision_base: Option<String>,
    /// MS3c (contrat 1.71 § 3) : le preset choisi, en écho (vérifié contre celui demandé).
    pub preset_choisi: Option<u64>,
    /// MS3c : la préparation du pack pour la boutique (écho du plan).
    pub adapte: Option<Adapte>,
    pub version_jeu_reconnue: Option<String>,
    pub elements: Vec<ElementPlan>,
    /// Tous les outils exigés, sans doublon, dans l'ordre de pose.
    pub outils: Vec<String>,
    pub taille_totale_octets: Option<u64>,
    pub place_disque_octets: Option<u64>,
    pub duree_min: Option<u64>,
    pub duree_max: Option<u64>,
    /// MS3a (contrat 1.70 § 4) : la durée du pack entier en SECONDES, outils compris (absente : Firehouse plus ancien).
    pub duree_s: Option<nr::DureeEstimee>,
    /// MS3a (contrat 1.70 § 4) : les octets à transférer pour le pack entier.
    pub octets_a_transferer: Option<u64>,
    pub avertissements: Vec<nr::AvertissementFh>,
    pub a_la_main: Vec<String>,
    pub prerequis_dans_le_pack: Vec<PrerequisDansLePack>,
    pub installable: bool,
    /// Besoin 97 (contrat 1.64 § 9 b) : le pack de BASE d'un plan commun (`pack_id`, `pack_revision`) ; `None` : un plan
    /// simple.
    pub avec: Option<AvecPlan>,
    /// Besoin 97 (contrat 1.64 § 9 c) : les conflits ENTRE les deux packs, à faire trancher par la personne (vide : aucun).
    pub conflits: Vec<ConflitPack>,
}

/// Besoin 97 : le pack de base d'un plan commun, et la révision pour laquelle le plan a été calculé.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct AvecPlan {
    pub pack_id: String,
    pub pack_revision: String,
}

/// Besoin 97 : un conflit entre deux éléments des deux packs (leurs numéros `index`, leurs mods, la raison).
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct ConflitPack {
    pub elements: [usize; 2],
    pub mod_ids: [u64; 2],
    pub raison: String,
}

/// Besoin 97 : les conflits servis, lus STRICTEMENT — absents (Firehouse d'avant 4.160.0) : aucun ; une entrée douteuse
/// (numéros hors du plan ou égaux, mods qui ne sont pas ceux des éléments, éléments pas « conflit ») : le plan entier
/// est illisible (jamais un conflit oublié en silence).
pub fn lire_conflits(v: &Value, elements: &[ElementPlan]) -> Resultat<Vec<ConflitPack>> {
    let illisible = || Erreur::Serveur(ILLISIBLE.into());
    let l = match v {
        Value::Null => return Ok(Vec::new()),
        Value::Array(l) => l,
        _ => return Err(illisible()),
    };
    if l.len() > ELEMENTS_MAX {
        return Err(illisible());
    }
    let mut r = Vec::new();
    for c in l {
        let pos: Vec<usize> = c["elements"].as_array().ok_or_else(illisible)?.iter().map(|x| x.as_u64().map(|n| n as usize)).collect::<Option<_>>().ok_or_else(illisible)?;
        let mods: Vec<u64> = c["mod_ids"].as_array().ok_or_else(illisible)?.iter().map(Value::as_u64).collect::<Option<_>>().ok_or_else(illisible)?;
        let ([i, j], [a, b]) = (<[usize; 2]>::try_from(pos).map_err(|_| illisible())?, <[u64; 2]>::try_from(mods).map_err(|_| illisible())?);
        if i == j || a == 0 || b == 0 || a == b {
            return Err(illisible());
        }
        // Les numéros désignent des éléments du plan (leur `index`), chacun `conflit`, avec CE mod.
        for (p, m) in [(i, a), (j, b)] {
            let e = elements.iter().find(|e| e.index == p).ok_or_else(illisible)?;
            if e.etat != "conflit" || e.mod_id != Some(m) {
                return Err(illisible());
            }
        }
        r.push(ConflitPack { elements: [i, j], mod_ids: [a, b], raison: texte(&c["raison"], 400).unwrap_or_default() });
    }
    Ok(r)
}

/// Besoin 97 : le paramètre `garder=` (mods gardés après un conflit) — chacun > 0, sans doublon, au plus `GARDER_MAX` ;
/// sinon refusé sur place (rien ne part).
pub fn garder_net(garder: &[u64]) -> Resultat<Option<String>> {
    if garder.is_empty() {
        return Ok(None);
    }
    let mut vus = std::collections::BTreeSet::new();
    if garder.len() > GARDER_MAX || garder.iter().any(|m| *m == 0 || !vus.insert(*m)) {
        return Err(Erreur::Refus("Les mods à garder ne sont pas valables : rien n'est installé.".into()));
    }
    Ok(Some(garder.iter().map(u64::to_string).collect::<Vec<_>>().join(",")))
}

impl PlanPack {
    /// MS3c (réponse Q6) : la révision à comparer à celle du pack lu — `pack_revision_base` (sans le preset), sinon
    /// `pack_revision` (Firehouse d'avant 1.71).
    pub fn revision_du_pack(&self) -> &str {
        self.pack_revision_base.as_deref().unwrap_or(&self.pack_revision)
    }
}

/// Un élément du plan servi → ce que Frogtend en lit. Une sorte inconnue, un état inconnu ou une forme illisible :
/// l'élément est `refuse`, avec le motif de Frogtend (montré, sauté) ; jamais le pack.
pub fn lire_element_plan(v: &Value, position: usize) -> ElementPlan {
    let index = v["index"].as_u64().map(|i| i as usize).filter(|i| *i < ELEMENTS_MAX).unwrap_or(position);
    let nom = texte(&v["nom"], 200).unwrap_or_default();
    let mut e = ElementPlan {
        index,
        sorte: "inconnue".into(),
        nom,
        etat: "refuse".into(),
        motif: texte(&v["motif"], 400),
        revision_plan: texte(&v["revision_plan"], 64),
        file_id_retenu: v["file_id_retenu"].as_u64(),
        taille_octets: v["taille_octets"].as_u64(),
        taille_decompressee: v["taille_decompressee"].as_u64(),
        outils: cles_lues(&v["outils"]),
        outils_attendus: cles_lues(&v["outils_attendus"]),
        avertissements: nr::avertissements_lus(v["avertissements"].as_array().map(Vec::as_slice).unwrap_or(&[])),
        a_la_main: gestes_lus(&v["a_la_main"]),
        prerequis: v["prerequis"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect(),
        prerequis_attendus: nr::prerequis_attendus_lus(v),
        compatibilite: serde_json::from_value(v["compatibilite"].clone()).ok().flatten(),
        remplace: lire_remplace(&v["remplace"]),
        raison: texte(&v["raison"], 400),
        preset_choisi: v["preset_choisi"].as_bool() == Some(true),
        packs: v["packs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| match x {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .filter(|p| pack_id_valable(p))
            .take(2)
            .collect(),
        ..Default::default()
    };
    // Q2 : les facultatifs sont un sous-ensemble de `prerequis` (un numéro hors de `prerequis` : ignoré, jamais ajouté).
    e.prerequis_facultatifs = v["prerequis_facultatifs"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter(|m| e.prerequis.contains(m)).collect();
    let refus = |mut e: ElementPlan, motif: &str| {
        e.etat = "refuse".into();
        e.motif = Some(motif.into());
        e
    };
    match v["sorte"].as_str() {
        Some("mod") => match v["mod_id"].as_u64().filter(|m| *m > 0) {
            Some(m) => {
                e.sorte = "mod".into();
                e.mod_id = Some(m);
            }
            None => return refus(e, ELEMENT_ILLISIBLE),
        },
        Some("outil") => match v["cle"].as_str().filter(|c| crate::mods_outils::cle_outil_sure(c)) {
            Some(c) => {
                e.sorte = "outil".into();
                e.cle = Some(c.to_string());
            }
            None => return refus(e, ELEMENT_ILLISIBLE),
        },
        _ => return refus(e, SORTE_INCONNUE),
    }
    let etat = v["etat"].as_str().unwrap_or("");
    if !ETATS_ELEMENT.contains(&etat) {
        return refus(e, ETAT_INCONNU);
    }
    e.etat = etat.to_string();
    // Un élément `a_obtenir` porte ses outils attendus sous `outils` (4.49.0) ; à partir de 4.50.1 AUSSI sous
    // `outils_attendus` (toujours présent) : celui-ci d'abord, sinon `outils`.
    if etat == "a_obtenir" && v.get("outils_attendus").is_none() {
        e.outils_attendus = e.outils.clone();
    }
    // Un mod à poser sans le fichier retenu, ou prêt / à choisir sans révision du plan : illisible (sauté).
    if e.sorte == "mod" && e.a_poser() && (e.file_id_retenu.is_none() || (etat != "a_obtenir" && e.revision_plan.is_none())) {
        return refus(e, ELEMENT_ILLISIBLE);
    }
    e
}

/// Contrat 1.66 (C7, U1) : notre phrase pour un plan de pack `inconnu` dans la boutique du jeu (`boutique` reçue ;
/// absente ou hors de la liste : « sa boutique »). Le motif brut de Firehouse n'est jamais montré.
pub fn pack_sans_plan(boutique: Option<&str>) -> String {
    format!(
        "Firehouse ne sait pas encore poser ce pack pour la version {} de ce jeu : rien n'est installé.",
        crate::boutiques_pc::nom_boutique(boutique.unwrap_or(""))
    )
}

/// Le plan d'un pack servi (pour CE pack).
pub fn lire_plan_pack(v: &Value, pack_id: &str) -> Resultat<PlanPack> {
    let servi = match &v["pack_id"] {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    if servi.is_some_and(|p| p != pack_id) {
        return Err(Erreur::Serveur("Firehouse a répondu pour un autre pack.".into()));
    }
    // Contrat 1.66 : `{ok, etat: "inconnu", motif}` sans plan (boutique pas encore connue pour ce jeu) — un arrêt propre,
    // avec le motif de Firehouse, jamais « illisible ».
    if v["etat"].as_str() == Some("inconnu") {
        return Err(Erreur::Refus(pack_sans_plan(v["boutique"].as_str())));
    }
    let pack_revision = v["pack_revision"].as_str().filter(|r| revision_valable(r)).ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?.to_string();
    let l = v["elements"].as_array().ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?;
    let elements: Vec<ElementPlan> = l.iter().take(ELEMENTS_MAX).enumerate().map(|(i, x)| lire_element_plan(x, i)).collect();
    let duree = &v["duree_estimee_min"];
    let prerequis_dans_le_pack = v["prerequis_dans_le_pack"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| Some(PrerequisDansLePack { mod_id: x["mod_id"].as_u64()?, index: x["index"].as_u64()? as usize }))
        .collect();
    // MS3c : une révision de base présente mais douteuse rend le plan illisible (jamais un faux « pack inchangé »).
    let pack_revision_base = match v.get("pack_revision_base") {
        None | Some(Value::Null) => None,
        Some(x) => Some(x.as_str().filter(|r| revision_valable(r)).ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?.to_string()),
    };
    // Besoin 97 : `avec` présent mais douteux : illisible (jamais un faux plan simple).
    let avec = match v.get("avec") {
        None | Some(Value::Null) => None,
        Some(a) => {
            let id = match &a["pack_id"] {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                _ => return Err(Erreur::Serveur(ILLISIBLE.into())),
            };
            let rev = a["pack_revision"].as_str().filter(|r| revision_valable(r)).ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?;
            if !pack_id_valable(&id) || id == pack_id {
                return Err(Erreur::Serveur(ILLISIBLE.into()));
            }
            Some(AvecPlan { pack_id: id, pack_revision: rev.to_string() })
        }
    };
    let conflits = lire_conflits(&v["conflits"], &elements)?;
    // Un conflit ne vient que d'un plan commun (dans un même pack, le second est `refuse`, § 8 c).
    if avec.is_none() && (!conflits.is_empty() || elements.iter().any(|e| e.etat == "conflit")) {
        return Err(Erreur::Serveur(ILLISIBLE.into()));
    }
    // Un élément « conflit » sans conflit qui le désigne : illisible (la personne ne pourrait pas le trancher).
    if elements.iter().any(|e| e.etat == "conflit" && !conflits.iter().any(|c| c.elements.contains(&e.index))) {
        return Err(Erreur::Serveur(ILLISIBLE.into()));
    }
    Ok(PlanPack {
        avec,
        pack_id: pack_id.to_string(),
        pack_revision,
        pack_revision_base,
        preset_choisi: v["preset_choisi"].as_u64().filter(|m| *m > 0),
        adapte: lire_adapte(&v["adapte"]),
        version_jeu_reconnue: texte(&v["version_jeu_reconnue"], 60),
        outils: cles_lues(&v["outils"]),
        taille_totale_octets: v["taille_totale_octets"].as_u64(),
        place_disque_octets: v["place_disque_octets"].as_u64(),
        duree_min: duree["min"].as_u64(),
        duree_max: duree["max"].as_u64(),
        duree_s: nr::duree_s_lue(&v["duree_estimee_s"]),
        octets_a_transferer: v["octets_a_transferer"].as_u64(),
        avertissements: nr::avertissements_lus(v["avertissements"].as_array().map(Vec::as_slice).unwrap_or(&[])),
        a_la_main: gestes_lus(&v["a_la_main"]),
        prerequis_dans_le_pack,
        // Firehouse dit s'il y a quelque chose à poser ; Frogtend le revérifie sur ce qu'il a lu.
        // Besoin 97 : jamais installable tant qu'un conflit reste à trancher.
        installable: v["installable"].as_bool().unwrap_or(false) && elements.iter().any(ElementPlan::a_poser) && conflits.is_empty(),
        conflits,
        elements,
    })
}

/// Ce que rend une modification : faite (le pack à jour), ou refusée parce que le pack a changé (409 `pack_change`, le
/// pack actuel servi dans le corps).
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum Modification {
    Fait { pack: Pack },
    PackChange { detail: String, pack: Pack },
}

/// Les erreurs propres aux routes des packs (le reste : celles du relais).
pub fn erreur_pack(statut: u16, corps: &[u8]) -> Option<Erreur> {
    let v: Value = serde_json::from_slice(corps).unwrap_or(Value::Null);
    let motif = texte(&v["motif"], 300).or_else(|| crate::firehouse::motif_du_serveur(corps)).filter(|m| !m.is_empty());
    match statut {
        400 => Some(Erreur::Refus(match motif {
            Some(m) => format!("Firehouse refuse ce pack : {m}"),
            None => "Firehouse refuse ce pack.".into(),
        })),
        403 => Some(Erreur::Refus(PAS_L_AUTEUR.into())),
        404 => Some(Erreur::Introuvable(PACK_INTROUVABLE.into())),
        409 => Some(Erreur::Conflit(PACK_CHANGE.into())),
        _ => None,
    }
}

/// Les éléments d'un pack « ma sélection » : les mods de Nexus de ce jeu posés par Frogtend (dans l'ordre de pose ;
/// `file_id` nul : « le plus récent compatible » ; les choix FOMOD notés au manifeste), puis les outils de ce jeu posés
/// SEULS (qu'aucun mod posé n'exige). Rien à garder, ou plus de 100 éléments : refusé (dit).
pub fn elements_de_la_selection(manifestes: &[crate::mods::Manifeste], domaine: &str) -> Resultat<Vec<Value>> {
    let mut mods: Vec<&crate::mods::Manifeste> = manifestes.iter().filter(|m| m.etat == "installe" && m.outil.is_none() && m.domaine.as_deref() == Some(domaine) && m.mod_id.is_some()).collect();
    // L'ordre de pose : l'heure notée à la pose (stable à égalité).
    mods.sort_by(|a, b| a.pose_le.cmp(&b.pose_le));
    let mut vus: Vec<u64> = Vec::new();
    let mut l: Vec<Value> = Vec::new();
    for m in mods {
        let id = m.mod_id.unwrap_or(0);
        if vus.contains(&id) {
            continue;
        }
        vus.push(id);
        let choix = m.choix.as_ref().filter(|c| !c.is_empty()).map(|c| c.join(","));
        l.push(json!({ "sorte": "mod", "mod_id": id, "file_id": Value::Null, "choix": choix, "nom": m.mod_nom.trim().chars().take(200).collect::<String>() }));
    }
    let exiges: Vec<&String> = manifestes.iter().filter(|m| m.etat == "installe").flat_map(|m| m.outils_requis.iter()).collect();
    for m in manifestes.iter().filter(|m| m.etat == "installe") {
        let Some(o) = &m.outil else { continue };
        if o.portee == "jeu" && !exiges.contains(&&o.cle) && crate::mods_outils::cle_outil_sure(&o.cle) && !l.iter().any(|x| x["cle"] == o.cle.as_str()) {
            l.push(json!({ "sorte": "outil", "cle": o.cle }));
        }
    }
    if l.is_empty() {
        return Err(Erreur::Refus("Frogtend n'a encore posé aucun mod de Nexus Mods dans ce jeu : rien à garder comme pack.".into()));
    }
    if l.len() > ELEMENTS_MAX {
        return Err(Erreur::Refus(format!("Un pack garde au plus {ELEMENTS_MAX} éléments : ta sélection en a {}.", l.len())));
    }
    Ok(l)
}

/// Le nombre de mods posés par Frogtend sans leurs choix notés (posés avant la 0.248.0) qui ont pu en avoir : ils sont
/// gardés sans choix (le pack les demandera une fois, à sa première installation).
pub fn choix_inconnus(manifestes: &[crate::mods::Manifeste], domaine: &str) -> usize {
    manifestes.iter().filter(|m| m.etat == "installe" && m.outil.is_none() && m.domaine.as_deref() == Some(domaine) && m.mod_id.is_some() && m.choix.is_none()).count()
}

/// Le pack est-il à la personne de ce compte (`username#grade`) ? Compte inconnu : un pack privé d'une personne l'est
/// (personne d'autre ne voit un pack privé), un pack partagé non (prudence : jamais « Supprimer » sur celui d'un autre).
pub fn a_moi(p: &PackResume, compte: Option<&str>) -> bool {
    if p.auteur.sorte != "personne" {
        return false;
    }
    match compte.and_then(|c| c.split('#').next()).map(str::trim).filter(|u| !u.is_empty() && *u != "?") {
        Some(u) => p.auteur.username.as_deref() == Some(u),
        None => p.partage == "prive",
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Les routes.
// ---------------------------------------------------------------------------------------------------------------

fn verifier(domaine: &str, id: Option<&str>) -> Resultat<()> {
    if !nr::domaine_valable(domaine) {
        return Err(Erreur::Refus("Ce jeu de Nexus Mods n'a pas un nom valable.".into()));
    }
    if id.is_some_and(|i| !pack_id_valable(i)) {
        return Err(Erreur::Refus("Ce pack n'a pas un identifiant valable.".into()));
    }
    Ok(())
}

/// La liste lue par `GET packs` : les packs, le nombre d'entrées illisibles écartées, et le `Retry-After` reçu.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PacksLus {
    pub packs: Vec<PackResume>,
    pub ecartes: usize,
    pub reessayer_apres: Option<u64>,
}

impl PacksLus {
    /// MS3c : un pack de la liste est-il en cours de préparation pour la copie ?
    pub fn en_preparation(&self) -> bool {
        self.packs.iter().any(|p| p.adapte.as_ref().is_some_and(Adapte::en_preparation))
    }
}

/// Une boutique sûre à envoyer (`?boutique=`) : seulement de la liste fermée du contrat 1.66 ; sinon rien n'est envoyé.
pub fn boutique_sure(b: Option<&str>) -> Option<&str> {
    b.filter(|b| nr::boutique_du_contrat(b))
}

/// MS3c : l'écho `boutique` d'une liste : absent (Firehouse d'avant 1.71, ou sans boutique demandée) accepté ; une autre
/// boutique que celle demandée, ou une boutique servie alors qu'aucune n'a été demandée : illisible.
pub fn verifier_boutique_servie(demandee: Option<&str>, servie: Option<&Value>) -> Resultat<()> {
    match (demandee, servie.and_then(Value::as_str)) {
        (Some(d), Some(s)) if d != s => Err(Erreur::Serveur(ILLISIBLE.into())),
        (None, Some(_)) => Err(Erreur::Serveur(ILLISIBLE.into())),
        _ => Ok(()),
    }
}

/// MS3c : un `adapte` servi doit l'être pour la boutique demandée (jamais un pack adapté à une autre copie, ni un pack
/// adapté sans boutique demandée) ; absent : comme avant.
pub fn verifier_adapte(demandee: Option<&str>, a: Option<&Adapte>) -> Resultat<()> {
    match (demandee, a) {
        (_, None) => Ok(()),
        (Some(d), Some(a)) if a.boutique.as_deref() == Some(d) => Ok(()),
        _ => Err(Erreur::Serveur(ILLISIBLE.into())),
    }
}

impl nr::Relais<'_> {
    /// Une question au relais sur les packs : (statut, corps lu, `Retry-After`). 400, 403, 404 et 409 (sauf un 409
    /// `pack_change` quand `passer_409`) deviennent l'erreur propre aux packs ; tout autre refus, celle du relais.
    async fn appel_pack(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, en_plus: &[(&str, String)], passer_409: bool) -> Resultat<(u16, Value, Option<u64>)> {
        self.appel_pack_preset(methode, route, corps, en_plus, passer_409, false).await
    }

    /// Comme `appel_pack` ; `avec_preset` : un 400 `pack_invalide` est le refus du preset demandé (contrat 1.71 § 3),
    /// dit par notre phrase.
    async fn appel_pack_preset(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, en_plus: &[(&str, String)], passer_409: bool, avec_preset: bool) -> Resultat<(u16, Value, Option<u64>)> {
        let r = self.appeler_brut_entetes(methode, route, corps, &PASSER_PACK, en_plus).await?;
        corps_de_pack(r.statut, &r.octets, r.reessayer_apres, passer_409, avec_preset)
    }

    /// `GET /nexus/{jeu}/packs[?boutique=…]` : les packs visibles par ce jeton (les miens, ceux partagés par la famille,
    /// ceux de Firehouse). MS3c (contrat 1.71 § 2) : avec la boutique de la copie, le pack conseillé porte `adapte` et
    /// `presets_au_choix` (la demande déclenche sa préparation). Rend aussi le `Retry-After` reçu (servi avec un pack
    /// `en_preparation`, réponse Q7). Toujours relue en entier (jamais `If-None-Match`).
    pub async fn packs(&self, domaine: &str, boutique: Option<&str>) -> Resultat<PacksLus> {
        Ok(self.packs_si(domaine, boutique, None).await?.valeur)
    }

    /// ZR1-f2 (contrat 1.75) : comme [`nr::Relais::packs`], revalidée par `gardee` (l'ETag et la liste gardés pour ce
    /// profil et cette boutique) : un 304 accepté ([`nr::revalider`]) rend la liste gardée (`inchangee`). Contrat 1.75 § 3 :
    /// une liste avec un pack `en_preparation` n'a pas d'ETag ; si elle en portait un, il n'est pas rendu (jamais rangé :
    /// elle sera redemandée).
    pub async fn packs_si(&self, domaine: &str, boutique: Option<&str>, gardee: Option<(&str, &[PackResume])>) -> Resultat<nr::Revalidee<PacksLus>> {
        verifier(domaine, None)?;
        let b = boutique_sure(boutique);
        let route = match b {
            Some(b) => format!("/{domaine}/packs?boutique={b}"),
            None => format!("/{domaine}/packs"),
        };
        let Some(r) = self.lire_revalide(&route, &PASSER_PACK, gardee.map(|(e, _)| e)).await? else {
            // Un 304 accepté : la liste gardée repasse les MÊMES contrôles qu'une liste reçue (chaque `adapte`).
            let (e, l) = gardee.ok_or_else(|| Erreur::Serveur(ILLISIBLE.into()))?;
            for p in l {
                verifier_adapte(b, p.adapte.as_ref())?;
            }
            return Ok(nr::Revalidee { valeur: PacksLus { packs: l.to_vec(), ecartes: 0, reessayer_apres: None }, etag: Some(e.trim().to_string()), inchangee: true });
        };
        let (_, v, ra) = match corps_de_pack(r.statut, &r.octets, r.reessayer_apres, false, false) {
            Err(Erreur::Introuvable(_)) => return Err(Erreur::Introuvable(PACKS_INCONNUS.into())),
            lu => lu?,
        };
        // Jamais une liste préparée pour une autre boutique que celle demandée (l'écho, puis chaque `adapte`).
        verifier_boutique_servie(b, v.get("boutique"))?;
        let (packs, ecartes) = lire_packs(&v)?;
        for p in &packs {
            verifier_adapte(b, p.adapte.as_ref())?;
        }
        let lus = PacksLus { packs, ecartes, reessayer_apres: ra };
        let etag = if lus.en_preparation() { None } else { r.etag.a_ranger() };
        Ok(nr::Revalidee { valeur: lus, etag, inchangee: false })
    }
}

/// Les statuts d'une question sur les packs traduits par [`corps_de_pack`] (et non par le relais).
const PASSER_PACK: [u16; 4] = [400, 403, 404, 409];

/// Une réponse sur les packs → (statut, corps lu, `Retry-After`) : 400, 403, 404 et 409 (sauf un 409 `pack_change` quand
/// `passer_409`) deviennent l'erreur propre aux packs ; `avec_preset` : un 400 `pack_invalide` est le refus du preset.
fn corps_de_pack(statut: u16, o: &[u8], ra: Option<u64>, passer_409: bool, avec_preset: bool) -> Resultat<(u16, Value, Option<u64>)> {
    let v: Value = serde_json::from_slice(o).unwrap_or(Value::Null);
    // Un 202 (calcul en cours) peut venir sans corps : rendu tel quel, avant le contrôle du corps.
    if statut == 202 {
        return Ok((statut, v, ra));
    }
    if statut == 409 && passer_409 && v["code"].as_str() == Some("pack_change") {
        return Ok((statut, v, ra));
    }
    if statut == 400 && avec_preset && v["code"].as_str() == Some("pack_invalide") {
        return Err(Erreur::Refus(PRESET_PAS_PROPOSE.into()));
    }
    if let Some(e) = erreur_pack(statut, o) {
        return Err(e);
    }
    if v.is_null() {
        return Err(Erreur::Serveur(ILLISIBLE.into()));
    }
    Ok((statut, v, ra))
}

impl nr::Relais<'_> {
    /// `GET /nexus/{jeu}/pack/{id}` : le pack complet (sans boutique : comme au 1.64).
    pub async fn pack(&self, domaine: &str, id: &str) -> Resultat<Pack> {
        Ok(self.pack_selon(domaine, id, None).await?.0)
    }

    /// MS3c : `GET /nexus/{jeu}/pack/{id}[?boutique=…]` : le pack complet, ADAPTÉ à la boutique de la copie quand c'est le
    /// pack conseillé et qu'il est prêt (remplaçants compris), et le `Retry-After` reçu (pack `en_preparation`).
    pub async fn pack_selon(&self, domaine: &str, id: &str, boutique: Option<&str>) -> Resultat<(Pack, Option<u64>)> {
        verifier(domaine, Some(id))?;
        let route = match boutique_sure(boutique) {
            Some(b) => format!("/{domaine}/pack/{id}?boutique={b}"),
            None => format!("/{domaine}/pack/{id}"),
        };
        let (_, v, ra) = self.appel_pack(reqwest::Method::GET, &route, None, &[], false).await?;
        let p = lire_pack(&v["pack"])?;
        verifier_adapte(boutique_sure(boutique), p.resume.adapte.as_ref())?;
        Ok((p, ra))
    }

    /// `POST /nexus/{jeu}/packs` : crée un pack `{nom, partage, version_jeu?, elements}` (auteur : la personne du jeton).
    pub async fn pack_creer(&self, domaine: &str, nom: &str, partage: &str, version_jeu: Option<&VersionPack>, elements: &[Value]) -> Resultat<Pack> {
        verifier(domaine, None)?;
        let nom = nom_net(nom).ok_or_else(|| Erreur::Refus(format!("Le nom d'un pack fait de 1 à {NOM_MAX} caractères.")))?;
        if !partage_valable(partage) {
            return Err(Erreur::Refus("Partage inconnu.".into()));
        }
        if elements.is_empty() || elements.len() > ELEMENTS_MAX {
            return Err(Erreur::Refus(format!("Un pack a de 1 à {ELEMENTS_MAX} éléments.")));
        }
        let mut corps = json!({ "nom": nom, "partage": partage, "elements": elements });
        if let Some(v) = version_jeu.filter(|v| v.affichee.is_some() || v.exe.is_some()) {
            corps["version_jeu"] = json!({ "affichee": v.affichee, "exe": v.exe });
        }
        let (_, v, _) = self.appel_pack(reqwest::Method::POST, &format!("/{domaine}/packs"), Some(&corps), &[], false).await?;
        lire_pack(&v["pack"])
    }

    /// `POST /nexus/{jeu}/pack/{id}` : modifie `champs` (`nom`, `partage`, `elements`) ; `revision` : celle lue (envoyée
    /// en `If-Match: "<revision>"`). Un 409 `pack_change` rend le pack actuel (à relire).
    pub async fn pack_modifier(&self, domaine: &str, id: &str, revision: &str, champs: &Value) -> Resultat<Modification> {
        verifier(domaine, Some(id))?;
        if !revision_valable(revision) {
            return Err(Erreur::Refus("Ce pack n'a pas une révision valable.".into()));
        }
        let si = [("if-match", format!("\"{revision}\""))];
        let (statut, v, _) = self.appel_pack(reqwest::Method::POST, &format!("/{domaine}/pack/{id}"), Some(champs), &si, true).await?;
        if statut == 409 {
            // Un 409 sans le pack actuel (ou illisible) : le pack a changé, à relire.
            let Ok(pack) = lire_pack(&v["pack"]) else { return Err(Erreur::Conflit(PACK_CHANGE.into())) };
            let detail = crate::firehouse::motif_du_serveur(&serde_json::to_vec(&v).unwrap_or_default()).unwrap_or_else(|| PACK_CHANGE.into());
            return Ok(Modification::PackChange { detail, pack });
        }
        Ok(Modification::Fait { pack: lire_pack(&v["pack"])? })
    }

    /// `POST /nexus/{jeu}/pack/{id}/copier[?boutique=…[&preset=…]]` : un pack personnel et privé, « <nom> (copie) ».
    /// MS3c (contrat 1.71 § 3) : avec la boutique (et le preset choisi), la copie est le pack DÉJÀ ADAPTÉ, sans
    /// `remplace`/`raison`/`preset_choisi`. Le preset doit avoir été vérifié par l'appelant contre les propositions lues
    /// ([`preset_propose`]) ; sans boutique sûre, il est refusé sur place. Un 400 `pack_invalide` : notre phrase.
    pub async fn pack_copier(&self, domaine: &str, id: &str, boutique: Option<&str>, preset: Option<u64>) -> Resultat<Pack> {
        verifier(domaine, Some(id))?;
        let b = boutique_sure(boutique);
        let mut p: Vec<String> = b.iter().map(|b| format!("boutique={b}")).collect();
        if let Some(n) = preset {
            if b.is_none() || n == 0 {
                return Err(Erreur::Refus(PRESET_SANS_BOUTIQUE.into()));
            }
            p.push(format!("preset={n}"));
        }
        let route = if p.is_empty() { format!("/{domaine}/pack/{id}/copier") } else { format!("/{domaine}/pack/{id}/copier?{}", p.join("&")) };
        let (_, v, _) = self.appel_pack_preset(reqwest::Method::POST, &route, Some(&json!({})), &[], false, preset.is_some()).await?;
        lire_pack(&v["pack"])
    }

    /// `POST /nexus/{jeu}/pack/{id}/supprimer` (réservé à l'auteur ou à un admin ; un pack de Firehouse : 403).
    pub async fn pack_supprimer(&self, domaine: &str, id: &str) -> Resultat<()> {
        verifier(domaine, Some(id))?;
        let (_, v, _) = self.appel_pack(reqwest::Method::POST, &format!("/{domaine}/pack/{id}/supprimer"), Some(&json!({})), &[], false).await?;
        if v["ok"].as_bool() != Some(true) {
            return Err(Erreur::Serveur(ILLISIBLE.into()));
        }
        Ok(())
    }

    /// `GET /nexus/{jeu}/pack/{id}/plan?version_affichee=&version_exe=` : le plan du pack pour la version possédée. Un
    /// `202 en_cours` (calcul de plus de ~8 s chez Firehouse) est relu au rythme de son `Retry-After` (borné comme
    /// `obtenir`), au plus `PLAN_ATTENTE_MAX_S` en tout ; `arret` (la session remplacée, la personne qui s'en va) est
    /// vu à chaque tour. MS3c (contrat 1.71 § 3) : `preset` (vérifié par l'appelant contre les propositions lues,
    /// [`preset_propose`]) part en `&preset=`, seulement avec la boutique ; le plan doit le reprendre en écho
    /// (`preset_choisi`), sinon il n'est jamais suivi. Un 400 `pack_invalide` : notre phrase, une seule question.
    pub async fn pack_plan(&self, domaine: &str, id: &str, version: &nr::VersionJeu, preset: Option<u64>, arret: &(dyn Fn() -> bool + Send + Sync)) -> Resultat<PlanPack> {
        self.pack_plan_avec(domaine, id, version, preset, None, &[], arret).await
    }

    /// Besoin 97 (contrat 1.64 § 9 b) : le plan COMMUN d'un pack et du pack qu'il complète (`avec`), avec les mods gardés
    /// après un conflit (`garder`). Le plan doit reprendre `avec` (même pack de base), sinon il n'est jamais suivi ; un
    /// plan simple (`avec` absent) qui porte un pack de base non plus.
    #[allow(clippy::too_many_arguments)]
    pub async fn pack_plan_avec(
        &self,
        domaine: &str,
        id: &str,
        version: &nr::VersionJeu,
        preset: Option<u64>,
        avec: Option<&str>,
        garder: &[u64],
        arret: &(dyn Fn() -> bool + Send + Sync),
    ) -> Resultat<PlanPack> {
        verifier(domaine, Some(id))?;
        if let Some(a) = avec {
            if !pack_id_valable(a) || a == id {
                return Err(Erreur::Refus(AVEC_PAS_COMPLETE.into()));
            }
        }
        let garder = garder_net(garder)?;
        if garder.is_some() && avec.is_none() {
            return Err(Erreur::Refus(AVEC_PAS_COMPLETE.into()));
        }
        let mut p = version.parametres();
        // Contrat 1.66 : le plan calculé sur le savoir de la boutique du jeu installé.
        p.extend(version.parametre_boutique());
        if let Some(n) = preset {
            if version.parametre_boutique().is_none() || n == 0 {
                return Err(Erreur::Refus(PRESET_SANS_BOUTIQUE.into()));
            }
            p.push(format!("preset={n}"));
        }
        if let Some(a) = avec {
            p.push(format!("avec={a}"));
        }
        if let Some(g) = &garder {
            p.push(format!("garder={g}"));
        }
        let route = if p.is_empty() { format!("/{domaine}/pack/{id}/plan") } else { format!("/{domaine}/pack/{id}/plan?{}", p.join("&")) };
        let mut attendu = 0u64;
        loop {
            if arret() {
                return Err(Erreur::Perimee("Le profil a changé.".into()));
            }
            let (statut, v, ra) = self.appel_pack_preset(reqwest::Method::GET, &route, None, &[], false, preset.is_some()).await?;
            if statut != 202 {
                // Contrat 1.66 : jamais un plan calculé pour une autre boutique que celle demandée.
                match (version.boutique.as_deref(), v.get("boutique").and_then(Value::as_str)) {
                    (Some(demandee), Some(recue)) if demandee != recue => return Err(Erreur::Serveur(ILLISIBLE.into())),
                    // C1 : un Firehouse d'avant 1.66 (boutique ignorée) : son plan ne vaut que pour Steam et GOG.
                    (Some(demandee), None) if !nr::reponse_sans_boutique_acceptee(demandee) => {
                        return Err(Erreur::Refus(format!("{} : rien n'est installé.", nr::MOTIF_TROP_ANCIEN)));
                    }
                    _ => {}
                }
                let plan = lire_plan_pack(&v, id)?;
                // MS3c : jamais un plan préparé pour une autre boutique, ni sans le preset demandé (ou avec un autre).
                verifier_adapte(version.boutique.as_deref().filter(|b| nr::boutique_du_contrat(b)), plan.adapte.as_ref())?;
                // Revue du contrat (15/12) : aussi un preset servi alors qu'aucun n'a été demandé.
                if plan.preset_choisi != preset {
                    return Err(Erreur::Serveur(PRESET_PAS_PRIS.into()));
                }
                // Besoin 97 : le plan commun vaut pour CE pack de base ; un plan simple n'en porte aucun.
                if plan.avec.as_ref().map(|x| x.pack_id.as_str()) != avec {
                    return Err(Erreur::Serveur(AVEC_PAS_PRIS.into()));
                }
                return Ok(plan);
            }
            let pause = ra.unwrap_or(nr::OBTENIR_ATTENTE_DEFAUT_S).clamp(nr::OBTENIR_ATTENTE_MIN_S, nr::OBTENIR_ATTENTE_MAX_S);
            if attendu + pause > PLAN_ATTENTE_MAX_S {
                return Err(Erreur::Serveur(PLAN_TROP_LONG.into()));
            }
            // La pause, seconde par seconde : un arrêt n'attend jamais la fin du Retry-After.
            for _ in 0..pause {
                if arret() {
                    return Err(Erreur::Perimee("Le profil a changé.".into()));
                }
                self.pause(1).await;
            }
            attendu += pause;
        }
    }
}

#[cfg(test)]
pub(crate) mod exemples_164 {
    //! Les exemples RÉELS du 04/12 (Firehouse 4.49.0), recopiés TELS QUELS dans `fixtures/nexus164/`.
    pub const CREER_PRIVE: &str = include_str!("../fixtures/nexus164/pack-creer-prive-200.json");
    pub const CREER_FAMILLE: &str = include_str!("../fixtures/nexus164/pack-creer-famille-200.json");
    pub const PACKS: &str = include_str!("../fixtures/nexus164/packs-200.json");
    pub const PACK_1: &str = include_str!("../fixtures/nexus164/pack-1-200.json");
    pub const MODIFIER: &str = include_str!("../fixtures/nexus164/pack-modifier-200.json");
    pub const MODIFIER_409: &str = include_str!("../fixtures/nexus164/pack-modifier-409-pack-change.json");
    pub const COPIER: &str = include_str!("../fixtures/nexus164/pack-copier-200.json");
    pub const SUPPRIMER_CONSEILLE_404: &str = include_str!("../fixtures/nexus164/pack-conseille-supprimer-404.json");
    pub const PLAN_1: &str = include_str!("../fixtures/nexus164/pack-1-plan-200.json");
    pub const SUPPRIMER_1: &str = include_str!("../fixtures/nexus164/pack-1-supprimer-200.json");
    /// Complément réel (04/12, Firehouse) : supprimer le pack conseillé de Skyrim SE → 403 `pas_l_auteur`.
    pub const SUPPRIMER_CONSEILLE_403: &str = include_str!("../fixtures/nexus164/supprimer-conseille-403.json");

    pub fn v(s: &str) -> serde_json::Value {
        serde_json::from_str(s).unwrap()
    }
}

#[cfg(test)]
pub(crate) mod exemples_171 {
    //! MS3c : les 15 relevés RÉELS du contrat 1.71 (Firehouse 4.101.x, 15/12), recopiés TELS QUELS dans
    //! `fixtures/nexus171/` (en-têtes notés dans son LISEZMOI : 202 et en_preparation avec `Retry-After: 5`).
    pub const CP_PACK: &str = include_str!("../fixtures/nexus171/cyberpunk-gog-pack-conseille-200.json");
    pub const CP_PACKS: &str = include_str!("../fixtures/nexus171/cyberpunk-gog-packs-200.json");
    pub const CP_PLAN: &str = include_str!("../fixtures/nexus171/cyberpunk-gog-plan-200.json");
    pub const CP_PLAN_PRESET_11: &str = include_str!("../fixtures/nexus171/cyberpunk-gog-plan-preset-11-200.json");
    pub const RE4_PACK: &str = include_str!("../fixtures/nexus171/re4-steam-pack-conseille-200.json");
    pub const RE4_PACKS: &str = include_str!("../fixtures/nexus171/re4-steam-packs-200.json");
    pub const RE4_PLAN: &str = include_str!("../fixtures/nexus171/re4-steam-plan-200.json");
    pub const RE4_PLAN_PRESET_159: &str = include_str!("../fixtures/nexus171/re4-steam-plan-preset-159-200.json");
    pub const SK_EPIC_PACK: &str = include_str!("../fixtures/nexus171/skyrim-epic-pack-conseille-200.json");
    pub const SK_EPIC_PACKS: &str = include_str!("../fixtures/nexus171/skyrim-epic-packs-200.json");
    pub const SK_EPIC_PLAN_202: &str = include_str!("../fixtures/nexus171/skyrim-epic-plan-en-cours-202.json");
    pub const SK_EPIC_PLAN_PRESET_1730: &str = include_str!("../fixtures/nexus171/skyrim-epic-plan-preset-1730-200.json");
    pub const SK_EPIC_PRESET_REFUSE_400: &str = include_str!("../fixtures/nexus171/skyrim-epic-plan-preset-refuse-400.json");
    pub const SK_GOG_PACKS_EN_PREPARATION: &str = include_str!("../fixtures/nexus171/skyrim-gog-packs-en-preparation-200.json");
    pub const SK_GOG_PACKS_INDISPONIBLE: &str = include_str!("../fixtures/nexus171/skyrim-gog-packs-indisponible-200.json");

    /// Les 15, avec leur nom (pour les tests qui les passent tous).
    pub const TOUS: [(&str, &str); 15] = [
        ("cyberpunk-gog-pack-conseille", CP_PACK),
        ("cyberpunk-gog-packs", CP_PACKS),
        ("cyberpunk-gog-plan", CP_PLAN),
        ("cyberpunk-gog-plan-preset-11", CP_PLAN_PRESET_11),
        ("re4-steam-pack-conseille", RE4_PACK),
        ("re4-steam-packs", RE4_PACKS),
        ("re4-steam-plan", RE4_PLAN),
        ("re4-steam-plan-preset-159", RE4_PLAN_PRESET_159),
        ("skyrim-epic-pack-conseille", SK_EPIC_PACK),
        ("skyrim-epic-packs", SK_EPIC_PACKS),
        ("skyrim-epic-plan-en-cours-202", SK_EPIC_PLAN_202),
        ("skyrim-epic-plan-preset-1730", SK_EPIC_PLAN_PRESET_1730),
        ("skyrim-epic-plan-preset-refuse-400", SK_EPIC_PRESET_REFUSE_400),
        ("skyrim-gog-packs-en-preparation", SK_GOG_PACKS_EN_PREPARATION),
        ("skyrim-gog-packs-indisponible", SK_GOG_PACKS_INDISPONIBLE),
    ];
}

#[cfg(test)]
mod tests {
    use super::exemples_164::*;
    use super::*;
    use crate::firehouse::Client;
    use httpmock::prelude::*;
    use std::sync::Mutex;

    fn horloge() -> u64 {
        1_795_618_800
    }

    #[test]
    fn les_packs_reels_se_lisent() {
        let (l, ecartes) = lire_packs(&v(PACKS)).unwrap();
        assert_eq!(ecartes, 0);
        assert_eq!(l.iter().map(|p| (p.id.as_str(), p.partage.as_str(), p.nb_elements)).collect::<Vec<_>>(), [("2", "famille", 1), ("1", "prive", 5)]);
        assert_eq!((l[1].auteur.sorte.as_str(), l[1].auteur.username.as_deref(), l[1].revision.as_str()), ("personne", Some("sebastien"), "be29c528f083"));
        assert!(l[1].version_jeu.is_none() && !l[1].adulte);
        // Le pack complet : 5 éléments, l'ordre de pose tel quel ; file_id épinglé ou nul ; l'outil.
        let p = lire_pack(&v(PACK_1)["pack"]).unwrap();
        assert_eq!(p.resume.nb_elements, 5);
        assert_eq!(p.elements[0], ElementPack { sorte: "mod".into(), mod_id: Some(102004), file_id: Some(447467), choix: None, nom: Some("Sharp and Colorful ReShade preset".into()), cle: None, ..Default::default() });
        assert_eq!((p.elements[3].mod_id, p.elements[3].file_id), (Some(12604), None));
        assert_eq!((p.elements[4].sorte.as_str(), p.elements[4].cle.as_deref()), ("outil", Some("reshade")));
        assert_eq!(p.bruts.len(), 5);
        // Créer (privé, puis partagé), modifier (révision nouvelle, nom changé), copier (« (copie) », privé).
        let c = lire_pack(&v(CREER_PRIVE)["pack"]).unwrap();
        assert_eq!((c.resume.id.as_str(), c.resume.partage.as_str()), ("1", "prive"));
        let f = lire_pack(&v(CREER_FAMILLE)["pack"]).unwrap();
        assert_eq!((f.resume.partage.as_str(), f.elements[0].file_id), ("famille", None));
        let m = lire_pack(&v(MODIFIER)["pack"]).unwrap();
        assert_eq!((m.resume.nom.as_str(), m.resume.revision.as_str()), ("Exemple Skyrim (renommé)", "f019df4d8752"));
        let k = lire_pack(&v(COPIER)["pack"]).unwrap();
        assert!(k.resume.nom.ends_with("(copie)") && k.resume.partage == "prive" && k.resume.id == "3");
    }

    #[test]
    fn une_sorte_inconnue_fait_sauter_l_element_pas_le_pack() {
        let mut p = v(PACK_1);
        p["pack"]["elements"].as_array_mut().unwrap().push(json!({"sorte": "trainer", "id": 9, "nom": "Un trainer"}));
        p["pack"]["elements"].as_array_mut().unwrap().push(json!({"sorte": "mod", "nom": "sans numéro"}));
        p["pack"]["champ_futur"] = json!({"x": 1});
        let lu = lire_pack(&p["pack"]).unwrap();
        assert_eq!(lu.elements.len(), 7);
        assert_eq!((lu.elements[5].sorte.as_str(), lu.elements[5].nom.as_deref()), ("inconnue", Some("Un trainer")));
        assert_eq!(lu.elements[6].sorte, "inconnue");
        // L'élément inconnu reste tel quel dans les bruts (renvoyés à une modification).
        assert_eq!(lu.bruts[5]["sorte"], "trainer");
        // M5a (§ J) : un trainer est un OUTIL du pack (`{sorte: "outil", cle: "trainer_<n>"}`) ; l'ancienne clé, non.
        let t = lire_element(&json!({"sorte": "outil", "cle": "trainer_1", "nom": "Trainer FLiNG (46 options)"}));
        assert_eq!((t.sorte.as_str(), t.cle.as_deref()), ("outil", Some("trainer_1")));
        assert_eq!(lire_element(&json!({"sorte": "outil", "cle": "trainer:1"})).sorte, "inconnue");
        // Les choix : « id1,id2 » lus un à un.
        assert_eq!(lire_element(&json!({"sorte": "mod", "mod_id": 173, "file_id": null, "choix": "c81dad3db, x2", "nom": "IC"})).choix, Some(vec!["c81dad3db".to_string(), "x2".to_string()]));
        // Une entrée illisible de la liste est écartée et comptée, les autres restent.
        let mut l = v(PACKS);
        l["packs"].as_array_mut().unwrap().push(json!({"id": "../x", "nom": "piège", "revision": "a"}));
        let (lus, ecartes) = lire_packs(&l).unwrap();
        assert_eq!((lus.len(), ecartes), (2, 1));
    }

    #[test]
    fn le_plan_reel_de_skyrim_se_lit() {
        let p = lire_plan_pack(&v(PLAN_1), "1").unwrap();
        assert_eq!((p.pack_revision.as_str(), p.version_jeu_reconnue.as_deref(), p.installable), ("f019df4d8752", None, true));
        let etats: Vec<(&str, &str)> = p.elements.iter().map(|e| (e.sorte.as_str(), e.etat.as_str())).collect();
        assert_eq!(etats, [("mod", "pret"), ("mod", "a_choisir"), ("mod", "refuse"), ("mod", "a_obtenir"), ("outil", "pret")]);
        let sharp = &p.elements[0];
        assert_eq!((sharp.prerequis.clone(), sharp.revision_plan.as_deref(), sharp.file_id_retenu, sharp.taille_octets), (vec![42731, 86492, 43158], Some("de455d2d"), Some(447467), Some(824)));
        assert_eq!(sharp.outils, ["reshade", "reshade_shaders", "reshade_fx_sweetfx", "reshade_fx_astrayfx"]);
        assert_eq!(sharp.avertissements.iter().map(|a| a.sorte.as_str()).collect::<Vec<_>>(), ["dll_deposee", "anti_triche"]);
        assert_eq!(p.elements[1].motif.as_deref(), Some("des choix d'installation à faire une fois"));
        assert_eq!(p.elements[2].motif.as_deref(), Some("un seul preset par jeu (déjà l'élément n° 1)"));
        let skyui = &p.elements[3];
        assert_eq!((skyui.revision_plan.as_deref(), skyui.file_id_retenu, skyui.taille_octets), (None, Some(749043), Some(2693003)));
        assert_eq!((p.elements[4].cle.as_deref(), p.elements[4].nom.as_str()), (Some("reshade"), "ReShade"));
        assert_eq!((p.taille_totale_octets, p.place_disque_octets, p.duree_min, p.duree_max), (Some(7140101), Some(16538238), Some(5), Some(5)));
        // MS3a : un plan d'avant 1.70 : ni durée en secondes, ni octets à transférer (repli sur les minutes).
        assert_eq!((p.duree_s.clone(), p.octets_a_transferer), (None, None));
        // Contrat 1.70 § 4 (d'après son texte, en attendant un exemple réel) : la durée du pack entier en secondes.
        let mut w = v(PLAN_1);
        w["duree_estimee_s"] = serde_json::json!({"min": 4, "max": 21});
        w["octets_a_transferer"] = 7140101.into();
        let q = lire_plan_pack(&w, "1").unwrap();
        assert_eq!((q.duree_s, q.octets_a_transferer), (Some(nr::DureeEstimee { min: 4, max: 21 }), Some(7140101)));
        assert_eq!(p.outils.len(), 4);
        assert_eq!(p.avertissements.len(), 2);
        assert!(p.a_la_main.is_empty() && p.prerequis_dans_le_pack.is_empty());
        // Un plan pour un autre pack : refusé.
        assert!(lire_plan_pack(&v(PLAN_1), "2").is_err());
    }

    #[test]
    fn un_element_incompatible_inconnu_ou_illisible_est_saute_avec_son_motif() {
        let mut p = v(PLAN_1);
        let l = p["elements"].as_array_mut().unwrap();
        // La forme d'essai `incompatible` (aucun exemple réel : décrite par Firehouse, essai automatique).
        l.push(json!({"index": 5, "sorte": "mod", "mod_id": 99, "nom": "Vieux mod", "etat": "incompatible", "motif": "le fichier cite la version 1.5",
            "compatibilite": {"compatible": false, "certitude": "haute", "raison": "le fichier cite la version 1.5"}, "file_id_retenu": 12}));
        l.push(json!({"index": 6, "sorte": "trainer", "nom": "Trainer", "etat": "pret"}));
        l.push(json!({"index": 7, "sorte": "mod", "mod_id": 100, "nom": "Futur", "etat": "a_telecharger"}));
        l.push(json!({"index": 8, "sorte": "mod", "mod_id": 101, "nom": "Sans révision", "etat": "pret", "file_id_retenu": 3}));
        l.push(json!({"index": 9, "sorte": "outil", "cle": "../x", "etat": "pret"}));
        let p = lire_plan_pack(&p, "1").unwrap();
        let e = &p.elements[5];
        assert_eq!((e.etat.as_str(), e.motif.as_deref(), e.compatibilite.as_ref().and_then(|c| c.compatible)), ("incompatible", Some("le fichier cite la version 1.5"), Some(false)));
        assert!(!e.a_poser());
        assert_eq!((p.elements[6].etat.as_str(), p.elements[6].motif.as_deref()), ("refuse", Some(SORTE_INCONNUE)));
        assert_eq!(p.elements[7].motif.as_deref(), Some(ETAT_INCONNU));
        assert_eq!(p.elements[8].motif.as_deref(), Some(ELEMENT_ILLISIBLE));
        assert_eq!((p.elements[9].sorte.as_str(), p.elements[9].etat.as_str()), ("inconnue", "refuse"));
        // Les autres restent, le pack reste installable.
        assert!(p.installable && p.elements[0].a_poser());
        // Rien à poser : pas installable, même si Firehouse dit le contraire.
        let mut rien = v(PLAN_1);
        for x in rien["elements"].as_array_mut().unwrap() {
            x["etat"] = "refuse".into();
        }
        assert!(!lire_plan_pack(&rien, "1").unwrap().installable);
    }

    #[test]
    fn les_noms_ids_et_revisions_sont_verifies() {
        assert!(pack_id_valable("1") && pack_id_valable("conseille") && !pack_id_valable("../1") && !pack_id_valable(""));
        assert!(revision_valable("be29c528f083") && !revision_valable("a\"b") && !revision_valable(""));
        assert_eq!(nom_net("  Mes   mods  Skyrim "), Some("Mes mods Skyrim".into()));
        assert_eq!(nom_net(&"x".repeat(81)), None);
        assert_eq!(nom_net("   "), None);
        assert!(partage_valable("famille") && !partage_valable("public"));
    }

    #[test]
    fn a_moi_se_lit_au_compte_du_profil() {
        let (l, _) = lire_packs(&v(PACKS)).unwrap();
        assert!(a_moi(&l[0], Some("sebastien#admin")) && a_moi(&l[1], Some("sebastien#admin")));
        assert!(!a_moi(&l[0], Some("flip#utilisateur")));
        // Compte inconnu : seul un pack privé est à moi.
        assert!(a_moi(&l[1], None) && !a_moi(&l[0], None) && !a_moi(&l[0], Some("?")));
        let conseille = PackResume { auteur: AuteurPack { sorte: "firehouse".into(), ..Default::default() }, ..l[0].clone() };
        assert!(!a_moi(&conseille, Some("sebastien#admin")));
    }

    #[test]
    fn la_selection_suit_l_ordre_de_pose_avec_les_choix_et_les_outils_seuls() {
        use crate::mods::Manifeste;
        use crate::mods_outils::OutilPose;
        let m = |id: u64, le: &str, choix: Option<Vec<&str>>, outils: Vec<&str>| Manifeste {
            etat: "installe".into(),
            domaine: Some("skyrimspecialedition".into()),
            mod_id: Some(id),
            file_id: Some(id * 10),
            mod_nom: format!("Mod {id}"),
            pose_le: le.into(),
            choix: choix.map(|c| c.into_iter().map(String::from).collect()),
            outils_requis: outils.into_iter().map(String::from).collect(),
            ..Default::default()
        };
        let outil = |cle: &str| Manifeste { etat: "installe".into(), outil: Some(OutilPose { cle: cle.into(), portee: "jeu".into(), ..Default::default() }), ..Default::default() };
        let l = vec![
            m(12604, "2026-12-04T10:00:02", None, vec![]),
            m(173, "2026-12-04T10:00:01", Some(vec!["c81dad3db", "b2"]), vec![]),
            m(102004, "2026-12-04T10:00:03", None, vec!["reshade"]),
            outil("reshade"),
            outil("reframework"),
            Manifeste { etat: "en_cours".into(), ..m(5, "2026-12-04T09:00:00", None, vec![]) },
            Manifeste { domaine: Some("autre".into()), ..m(6, "2026-12-04T09:00:00", None, vec![]) },
        ];
        let e = elements_de_la_selection(&l, "skyrimspecialedition").unwrap();
        assert_eq!(e[0], json!({"sorte": "mod", "mod_id": 173, "file_id": null, "choix": "c81dad3db,b2", "nom": "Mod 173"}));
        assert_eq!(e.iter().map(|x| x["mod_id"].as_u64().unwrap_or(0)).collect::<Vec<_>>(), [173, 12604, 102004, 0]);
        assert_eq!(e[1]["choix"], Value::Null);
        // ReShade est exigé par un mod posé (il viendra avec lui) ; REFramework posé seul : gardé.
        assert_eq!(e[3], json!({"sorte": "outil", "cle": "reframework"}));
        assert_eq!(choix_inconnus(&l, "skyrimspecialedition"), 2);
        assert!(elements_de_la_selection(&[], "skyrimspecialedition").is_err());
        let trop: Vec<Manifeste> = (1..=101).map(|i| m(i, "t", None, vec![])).collect();
        assert!(elements_de_la_selection(&trop, "skyrimspecialedition").unwrap_err().to_string().contains("100"));
    }

    #[tokio::test]
    async fn les_routes_des_packs_parlent_au_relais_et_disent_leurs_refus() {
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        let liste = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/packs")).header("authorization", "Bearer j");
            t.status(200).body(PACKS);
        });
        let un = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/1"));
            t.status(200).body(PACK_1);
        });
        let creer = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/packs")).json_body_partial(r#"{"nom": "Exemple Skyrim (Claude, à supprimer)", "partage": "prive"}"#);
            t.status(200).body(CREER_PRIVE);
        });
        let modifier_ok = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/1")).header("if-match", "\"be29c528f083\"");
            t.status(200).body(MODIFIER);
        });
        let modifier_409 = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/1")).header("if-match", "\"perime\"");
            t.status(409).body(MODIFIER_409);
        });
        let copier = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/2/copier"));
            t.status(200).body(COPIER);
        });
        let supprimer = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/1/supprimer"));
            t.status(200).body(SUPPRIMER_1);
        });
        let conseille = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/conseille/supprimer"));
            t.status(404).body(SUPPRIMER_CONSEILLE_404);
        });
        // 403 `pas_l_auteur` : forme du contrat (essai automatique de Firehouse, pas d'exemple réel relevé).
        let interdit = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/7/supprimer"));
            t.status(403).json_body(json!({"ok": false, "code": "pas_l_auteur", "detail": "pas l'auteur"}));
        });
        // 400 `pack_invalide` : forme du contrat (le motif de Firehouse, montré).
        let invalide = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/packs")).json_body_partial(r#"{"nom": "Mauvais"}"#);
            t.status(400).json_body(json!({"ok": false, "code": "pack_invalide", "detail": "choix inconnu pour l'élément n° 2"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge);
        let d = "skyrimspecialedition";
        assert_eq!(r.packs(d, None).await.unwrap().packs.len(), 2);
        let p = r.pack(d, "1").await.unwrap();
        assert_eq!(p.elements.len(), 5);
        let cree = r.pack_creer(d, "Exemple Skyrim (Claude, à supprimer)", "prive", None, &p.bruts).await.unwrap();
        assert_eq!(cree.resume.revision, "be29c528f083");
        match r.pack_modifier(d, "1", "be29c528f083", &json!({"nom": "Exemple Skyrim (renommé)"})).await.unwrap() {
            Modification::Fait { pack } => assert_eq!(pack.resume.revision, "f019df4d8752"),
            autre => panic!("{autre:?}"),
        }
        match r.pack_modifier(d, "1", "perime", &json!({"nom": "x"})).await.unwrap() {
            Modification::PackChange { detail, pack } => {
                assert_eq!(detail, "le pack a changé : relire le pack");
                assert_eq!(pack.resume.revision, "f019df4d8752");
            }
            autre => panic!("{autre:?}"),
        }
        assert!(r.pack_copier(d, "2", None, None).await.unwrap().resume.nom.ends_with("(copie)"));
        r.pack_supprimer(d, "1").await.unwrap();
        assert!(matches!(r.pack_supprimer(d, "conseille").await.unwrap_err(), Erreur::Introuvable(m) if m == PACK_INTROUVABLE));
        assert!(matches!(r.pack_supprimer(d, "7").await.unwrap_err(), Erreur::Refus(m) if m == PAS_L_AUTEUR));
        let e = r.pack_creer(d, "Mauvais", "prive", None, &p.bruts).await.unwrap_err();
        assert_eq!(e.to_string(), "Firehouse refuse ce pack : choix inconnu pour l'élément n° 2");
        // Rien ne part pour un identifiant douteux.
        assert!(r.pack(d, "../1").await.is_err());
        for m in [liste, un, creer, modifier_ok, modifier_409, copier, supprimer, conseille, interdit, invalide] {
            m.assert();
        }
    }

    #[tokio::test]
    async fn le_plan_d_un_pack_attend_son_calcul_202_puis_se_lit() {
        let s = MockServer::start();
        let route = "/api/jeux/v1/nexus/skyrimspecialedition/pack/1/plan";
        // 202 `en_cours` + Retry-After : forme du contrat (aucun exemple réel relevé : le plan réel a répondu tout de suite).
        let mut en_cours = s.mock(|w, t| {
            w.method(GET).path(route).query_param("version_exe", "1.6.1170.0");
            t.status(202).header("Retry-After", "3").json_body(json!({"ok": true, "etat": "en_cours"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge).avec_seconde(std::time::Duration::from_millis(1));
        let version = nr::VersionJeu { boutique: None, affichee: None, exe: Some("1.6.1170.0".into()) };
        let jamais = || false;
        // Tant que le calcul dure : relu au rythme de Retry-After, jusqu'au plafond (5 min « relues » en 1 ms chacune).
        let e = r.pack_plan("skyrimspecialedition", "1", &version, None, &jamais).await.unwrap_err();
        assert_eq!(e.to_string(), PLAN_TROP_LONG);
        assert_eq!(en_cours.hits(), (PLAN_ATTENTE_MAX_S / 3) as usize + 1);
        // Un arrêt (session remplacée) est vu à chaque tour : plus aucune question.
        let avant = en_cours.hits();
        let n = std::sync::atomic::AtomicUsize::new(0);
        let arret = || n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 3;
        assert!(matches!(r.pack_plan("skyrimspecialedition", "1", &version, None, &arret).await.unwrap_err(), Erreur::Perimee(_)));
        assert_eq!(en_cours.hits() - avant, 1);
        en_cours.delete();
        // Un 202 SANS corps : attendu comme les autres (jamais « illisible »).
        let mut vide = s.mock(|w, t| {
            w.method(GET).path(route);
            t.status(202).header("Retry-After", "300");
        });
        assert_eq!(r.pack_plan("skyrimspecialedition", "1", &version, None, &jamais).await.unwrap_err().to_string(), PLAN_TROP_LONG);
        assert_eq!(vide.hits(), 2);
        vide.delete();
        let pret = s.mock(|w, t| {
            w.method(GET).path(route);
            t.status(200).body(PLAN_1);
        });
        let p = r.pack_plan("skyrimspecialedition", "1", &version, None, &jamais).await.unwrap();
        assert_eq!(p.elements.len(), 5);
        pret.assert();
    }

    /// Contrat 1.66 : `boutique=` part avec le plan du pack ; une boutique `inconnu` pour ce jeu rend un arrêt propre
    /// avec le motif de Firehouse (jamais « illisible ») ; un plan pour une autre boutique n'est jamais suivi.
    #[tokio::test]
    async fn le_plan_d_un_pack_selon_la_boutique() {
        use crate::nexus_relais::exemples_166::PACK_PLAN_INCONNU;
        let s = MockServer::start();
        let route = "/api/jeux/v1/nexus/skyrimspecialedition/pack/1/plan";
        let gog = s.mock(|w, t| {
            w.method(GET).path(route).query_param("boutique", "gog").query_param("version_exe", "1.6.1170.0");
            t.status(200).header("content-type", "application/json").body(PACK_PLAN_INCONNU);
        });
        let epic = s.mock(|w, t| {
            w.method(GET).path(route).query_param("boutique", "epic");
            t.status(200).header("content-type", "application/json").body(PACK_PLAN_INCONNU);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge).avec_seconde(std::time::Duration::from_millis(1));
        let jamais = || false;
        let v = nr::VersionJeu { boutique: Some("gog".into()), affichee: None, exe: Some("1.6.1170.0".into()) };
        let e = r.pack_plan("skyrimspecialedition", "1", &v, None, &jamais).await.unwrap_err();
        // U1 + C7 : notre phrase, avec le nom de la boutique ; jamais le motif brut de Firehouse.
        assert!(matches!(&e, Erreur::Refus(m) if m == "Firehouse ne sait pas encore poser ce pack pour la version GOG de ce jeu : rien n'est installé."), "{e:?}");
        gog.assert_hits(1);
        let v2 = nr::VersionJeu { boutique: Some("epic".into()), ..Default::default() };
        assert!(matches!(r.pack_plan("skyrimspecialedition", "1", &v2, None, &jamais).await, Err(Erreur::Serveur(m)) if m == ILLISIBLE), "plan d'une autre boutique");
        epic.assert_hits(1);
        // Lu directement : sans motif, une phrase propre quand même.
        let e = lire_plan_pack(&json!({"ok": true, "etat": "inconnu"}), "1").unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m.starts_with("Firehouse ne sait pas encore poser ce pack")), "{e:?}");
    }

    /// C1 : un Firehouse d'avant 1.66 ignore `?boutique=` (réponse SANS `boutique`) : son plan vaut pour Steam et GOG,
    /// jamais pour une autre boutique (arrêt propre, rien ne se pose).
    #[tokio::test]
    async fn un_firehouse_trop_ancien_ne_vaut_que_pour_steam_et_gog() {
        let s = MockServer::start();
        let route = "/api/jeux/v1/nexus/skyrimspecialedition/pack/1/plan";
        let plan = s.mock(|w, t| {
            w.method(GET).path(route);
            t.status(200).header("content-type", "application/json").body(PLAN_1);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge).avec_seconde(std::time::Duration::from_millis(1));
        let jamais = || false;
        let epic = nr::VersionJeu { boutique: Some("epic".into()), ..Default::default() };
        let e = r.pack_plan("skyrimspecialedition", "1", &epic, None, &jamais).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == "Firehouse est trop ancien pour la boutique de ce jeu : rien n'est installé."), "{e:?}");
        for b in ["steam", "gog"] {
            let v = nr::VersionJeu { boutique: Some(b.into()), ..Default::default() };
            assert!(r.pack_plan("skyrimspecialedition", "1", &v, None, &jamais).await.is_ok(), "{b} : la réponse de 1.65 vaut");
        }
        assert!(r.pack_plan("skyrimspecialedition", "1", &nr::VersionJeu::default(), None, &jamais).await.is_ok(), "sans boutique : comme avant");
        plan.assert_hits(4);
    }

    #[tokio::test]
    async fn le_403_reel_du_pack_conseille_le_404_de_la_liste_et_un_409_sans_pack() {
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        let interdit = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/conseille/supprimer"));
            t.status(403).body(SUPPRIMER_CONSEILLE_403);
        });
        let inconnu = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/jeuinconnu/packs");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable", "detail": "introuvable"}));
        });
        let sans_pack = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/1"));
            t.status(409).json_body(json!({"ok": false, "code": "pack_change", "detail": "le pack a changé"}));
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge);
        assert!(matches!(r.pack_supprimer("skyrimspecialedition", "conseille").await.unwrap_err(), Erreur::Refus(m) if m == PAS_L_AUTEUR));
        assert!(matches!(r.packs("jeuinconnu", None).await.unwrap_err(), Erreur::Introuvable(m) if m == PACKS_INCONNUS));
        assert!(matches!(r.pack_modifier("skyrimspecialedition", "1", "abc", &json!({"nom": "x"})).await.unwrap_err(), Erreur::Conflit(m) if m == PACK_CHANGE));
        interdit.assert();
        inconnu.assert();
        sans_pack.assert();
    }

    #[test]
    fn les_outils_attendus_d_un_element_a_obtenir_et_le_nom_d_un_outil_illisible() {
        // 4.49.0 : l'élément `a_obtenir` porte ses outils sous `outils` seulement : ils sont pris comme attendus.
        let ancien = lire_element_plan(&json!({"index": 0, "sorte": "mod", "mod_id": 5, "nom": "M", "etat": "a_obtenir", "file_id_retenu": 9, "outils": ["reshade"]}), 0);
        assert_eq!(ancien.outils_attendus, ["reshade"]);
        // 4.50.1 : `outils_attendus` toujours présent : il fait foi (même vide).
        let nouveau = lire_element_plan(&json!({"index": 0, "sorte": "mod", "mod_id": 5, "nom": "M", "etat": "a_obtenir", "file_id_retenu": 9, "outils": ["reshade"], "outils_attendus": []}), 0);
        assert!(nouveau.outils_attendus.is_empty());
        let pret = lire_element_plan(&json!({"index": 0, "sorte": "mod", "mod_id": 5, "nom": "M", "etat": "pret", "file_id_retenu": 9, "revision_plan": "r", "outils": ["reshade"]}), 0);
        assert!(pret.outils_attendus.is_empty() && pret.outils == ["reshade"]);
        // Un outil à la clé illisible : sauté, mais son nom reste.
        let e = lire_element(&json!({"sorte": "outil", "cle": "Pas Sûre!", "nom": "Mon outil"}));
        assert_eq!((e.sorte.as_str(), e.nom.as_deref()), ("inconnue", Some("Mon outil")));
    }

    // -----------------------------------------------------------------------------------------------------------
    // MS3c : contrat 1.71, sur les 15 relevés réels.
    // -----------------------------------------------------------------------------------------------------------

    use super::exemples_171 as r171;

    #[test]
    fn ms3c_les_15_releves_reels_se_lisent() {
        // Tous sont du JSON valable (aucun n'est oublié).
        for (nom, t) in r171::TOUS {
            assert!(serde_json::from_str::<Value>(t).is_ok(), "{nom}");
        }
        // La liste Skyrim SE / Epic : le pack conseillé prêt, 7 retirés avec leur motif, 3 presets avec leur vignette.
        let (l, ecartes) = lire_packs(&v(r171::SK_EPIC_PACKS)).unwrap();
        assert_eq!((l.len(), ecartes), (1, 0));
        let a = l[0].adapte.as_ref().unwrap();
        assert_eq!((a.boutique.as_deref(), a.etat.as_str(), a.motif.as_deref(), a.retires.len()), (Some("epic"), "pret", None, 7));
        assert!(a.retires.iter().all(|r| r.mod_id.is_some() && r.nom.is_some() && r.motif.as_deref().is_some_and(|m| m.contains("SKSE"))));
        let presets = l[0].presets_au_choix.as_ref().unwrap();
        assert_eq!(presets.iter().map(|p| p.mod_id).collect::<Vec<_>>(), [1730, 25489, 2175]);
        assert!(presets.iter().all(|p| p.image.is_some() && p.image_empreinte.is_some() && p.raison.is_some() && p.nom.is_some() && p.endorsements.is_some()));
        assert_eq!(presets[0].image.as_deref(), Some("/api/jeux/v1/nexus/skyrimspecialedition/mod/1730/image"));
        // Le pack complet : 10 éléments, dont 2 REMPLAÇANTS (SkyUI → 1429, RaceMenu → 1037), les autres sans ces clés.
        let p = lire_pack(&v(r171::SK_EPIC_PACK)["pack"]).unwrap();
        assert_eq!((p.elements.len(), p.resume.revision.as_str()), (10, "53098cbcad38"));
        let remplacants: Vec<(usize, Option<u64>, Option<u64>, Option<&str>)> =
            p.elements.iter().enumerate().filter_map(|(i, e)| e.remplace.as_ref().map(|r| (i, e.mod_id, r.mod_id, r.nom.as_deref()))).collect();
        assert_eq!(remplacants, [(2, Some(1429), Some(12604), Some("SkyUI")), (4, Some(1037), Some(19080), Some("RaceMenu"))]);
        assert!(p.elements[2].raison.is_some() && p.elements[0].raison.is_none() && p.elements[0].remplace.is_none());
        // Pour l'écran : un élément qui n'est pas un remplaçant n'a aucune de ces deux clés.
        let j = serde_json::to_value(&p).unwrap();
        assert!(j["elements"][0].get("remplace").is_none() && j["elements"][0].get("raison").is_none());
        assert_eq!(j["elements"][2]["remplace"]["nom"], "SkyUI");
        assert_eq!(j["adapte"]["etat"], "pret");
        assert_eq!(j["presets_au_choix"].as_array().unwrap().len(), 3);
        // Cyberpunk / GOG et RE4 / Steam : prêts, rien de retiré ; le pack admin de RE4 n'est pas adapté (aucune clé).
        let (cp, _) = lire_packs(&v(r171::CP_PACKS)).unwrap();
        assert_eq!((cp[0].adapte.as_ref().unwrap().retires.len(), cp[0].presets_au_choix.as_ref().unwrap().len()), (0, 3));
        let (re4, _) = lire_packs(&v(r171::RE4_PACKS)).unwrap();
        assert_eq!(re4.iter().map(|p| (p.id.as_str(), p.adapte.is_some(), p.presets_au_choix.is_some())).collect::<Vec<_>>(), [("conseille", true, true), ("conseille_admin", false, false)]);
        assert_eq!(lire_pack(&v(r171::RE4_PACK)["pack"]).unwrap().elements.len(), 14);
        assert_eq!(lire_pack(&v(r171::CP_PACK)["pack"]).unwrap().resume.presets_au_choix.unwrap()[0].mod_id, 11);
        // En préparation : le pack de base, aucun preset ; indisponible : le motif en phrase.
        let (prep, _) = lire_packs(&v(r171::SK_GOG_PACKS_EN_PREPARATION)).unwrap();
        assert_eq!((prep[0].adapte.as_ref().unwrap().etat.as_str(), prep[0].presets_au_choix.as_deref(), prep[0].nb_elements), ("en_preparation", Some(&[][..]), 17));
        let (ind, _) = lire_packs(&v(r171::SK_GOG_PACKS_INDISPONIBLE)).unwrap();
        let a = ind[0].adapte.as_ref().unwrap();
        assert_eq!((a.etat.as_str(), a.motif.as_deref()), ("indisponible", Some("ce jeu ne sait pas encore poser de mods sur cette copie")));
        assert!(!a.pret() && !a.en_preparation());
    }

    #[test]
    fn ms3c_les_plans_reels_avec_et_sans_preset() {
        // Skyrim SE / Epic avec le preset 1730 : révision de base = celle du pack ; le preset en dernier, en écho.
        let p = lire_plan_pack(&v(r171::SK_EPIC_PLAN_PRESET_1730), "conseille").unwrap();
        assert_eq!((p.pack_revision.as_str(), p.pack_revision_base.as_deref(), p.revision_du_pack(), p.preset_choisi), ("defa6b8b334d", Some("53098cbcad38"), "53098cbcad38", Some(1730)));
        assert_eq!(p.elements.iter().filter(|e| e.preset_choisi).map(|e| (e.index, e.mod_id)).collect::<Vec<_>>(), [(10, Some(1730))]);
        assert_eq!(p.adapte.as_ref().map(|a| (a.etat.as_str(), a.retires.len())), Some(("pret", 7)));
        assert_eq!(p.elements[2].remplace.as_ref().and_then(|r| r.nom.as_deref()), Some("SkyUI"));
        // Q2 : chaque élément porte ses prérequis attendus (l'élément 7 attend l'USSEP, requis, posable).
        let e7 = &p.elements[7];
        let pa = e7.prerequis_attendus.as_ref().unwrap();
        assert_eq!((pa.len(), pa[0].mod_id, pa[0].besoin.as_str(), pa[0].etat.as_str()), (1, Some(266), "requis", "posable"));
        assert!(e7.prerequis_facultatifs.is_empty());
        assert!(p.elements.iter().all(|e| e.prerequis_attendus.is_some()));
        assert!(p.installable);
        // Cyberpunk / GOG et RE4 / Steam, sans puis avec preset : la base ne bouge pas, `pack_revision` si.
        for (sans, avec, base, preset) in [(r171::CP_PLAN, r171::CP_PLAN_PRESET_11, "5ad01c970113", 11u64), (r171::RE4_PLAN, r171::RE4_PLAN_PRESET_159, "a4b786dd83f6", 159)] {
            let a = lire_plan_pack(&v(sans), "conseille").unwrap();
            let b = lire_plan_pack(&v(avec), "conseille").unwrap();
            assert_eq!((a.revision_du_pack(), a.pack_revision.as_str(), a.preset_choisi), (base, base, None));
            assert_eq!((b.revision_du_pack(), b.preset_choisi), (base, Some(preset)));
            assert_ne!(b.pack_revision, base);
            assert_eq!(b.elements.last().map(|e| (e.preset_choisi, e.mod_id)), Some((true, Some(preset))));
            assert!(a.elements.iter().all(|e| !e.preset_choisi));
        }
        // RE4 : l'élément refusé garde son motif.
        let re4 = lire_plan_pack(&v(r171::RE4_PLAN), "conseille").unwrap();
        assert_eq!(re4.elements[1].etat, "refuse");
        assert!(re4.elements[1].motif.is_some());
        // Un plan d'avant 1.71 (sans `pack_revision_base`) : `pack_revision` fait foi.
        let ancien = lire_plan_pack(&v(PLAN_1), "1").unwrap();
        assert_eq!((ancien.pack_revision_base.as_deref(), ancien.revision_du_pack(), ancien.preset_choisi, ancien.adapte.is_none()), (None, "f019df4d8752", None, true));
        assert!(ancien.elements.iter().all(|e| e.prerequis_attendus.is_none() && e.prerequis_facultatifs.is_empty()));
        // Une révision de base douteuse : illisible (jamais un faux « pack inchangé »).
        let mut w = v(r171::CP_PLAN);
        w["pack_revision_base"] = "a\"b".into();
        assert!(lire_plan_pack(&w, "conseille").is_err());
    }

    #[test]
    fn ms3c_les_facultatifs_d_un_element_sont_lus_dans_ses_prerequis() {
        // Q2 (aucun relevé réel n'en porte) : `prerequis_facultatifs` est un sous-ensemble de `prerequis`.
        let e = lire_element_plan(
            &json!({"index": 0, "sorte": "mod", "mod_id": 5, "nom": "M", "etat": "pret", "file_id_retenu": 9, "revision_plan": "ab",
                "prerequis": [42731, 43158], "prerequis_facultatifs": [43158, 99],
                "prerequis_attendus": [{"mod_id": 42731, "nom": "A", "file_id": 1, "taille_octets": 10, "besoin": "requis", "etat": "posable", "motif": null},
                    {"mod_id": 43158, "nom": "B", "file_id": 2, "taille_octets": 20, "besoin": "facultatif", "etat": "posable", "motif": null},
                    {"mod_id": 777, "nom": "C", "file_id": null, "taille_octets": null, "besoin": "facultatif", "etat": "refuse", "motif": "pas pour Epic"}]}),
            0,
        );
        assert_eq!((e.prerequis.clone(), e.prerequis_facultatifs.clone()), (vec![42731, 43158], vec![43158]));
        // Q5 : le facultatif non posable n'est que dans les attendus (jamais une action, jamais dans `prerequis`).
        let pa = e.prerequis_attendus.unwrap();
        assert_eq!((pa[2].mod_id, pa[2].besoin.as_str(), pa[2].etat.as_str(), pa[2].motif.as_deref()), (Some(777), "facultatif", "refuse", Some("pas pour Epic")));
        assert!(!e.prerequis.contains(&777));
    }

    #[test]
    fn ms3c_adapte_et_presets_douteux() {
        // Un état inconnu n'est jamais pris pour `pret` : indisponible, motif de Frogtend, aucun preset.
        let mut p = v(r171::SK_EPIC_PACKS);
        p["packs"][0]["adapte"]["etat"] = "futur".into();
        let (l, _) = lire_packs(&p).unwrap();
        assert_eq!((l[0].adapte.as_ref().unwrap().etat.as_str(), l[0].adapte.as_ref().unwrap().motif.as_deref()), ("indisponible", Some(ADAPTE_ETAT_INCONNU)));
        assert_eq!(l[0].presets_au_choix.as_deref(), Some(&[][..]));
        assert!(preset_propose(&l[0], 1730).is_err());
        // Une image d'un autre mod : ni l'image ni l'empreinte (le preset reste proposé).
        let mut p = v(r171::SK_EPIC_PACKS);
        p["packs"][0]["presets_au_choix"][0]["image"] = "/api/jeux/v1/nexus/skyrimspecialedition/mod/9/image".into();
        p["packs"][0]["presets_au_choix"].as_array_mut().unwrap().push(json!({"mod_id": 0, "nom": "sans numéro"}));
        p["packs"][0]["presets_au_choix"].as_array_mut().unwrap().push(json!({"mod_id": 77, "nom": "quatrième"}));
        let (l, _) = lire_packs(&p).unwrap();
        let pr = l[0].presets_au_choix.as_ref().unwrap();
        assert_eq!((pr.len(), pr[0].mod_id, pr[0].image.as_deref(), pr[0].image_empreinte.as_deref()), (3, 1730, None, None));
        assert!(preset_propose(&l[0], 1730).is_ok() && preset_propose(&l[0], 77).is_err() && preset_propose(&l[0], 1).is_err());
        // Un pack sans `adapte` (Firehouse d'avant 1.71) : aucun preset ne passe.
        let (anciens, _) = lire_packs(&v(PACKS)).unwrap();
        assert!(anciens.iter().all(|p| p.adapte.is_none() && p.presets_au_choix.is_none()));
        assert!(preset_propose(&anciens[0], 1730).is_err());
        // Les échos de boutique.
        assert!(verifier_boutique_servie(Some("epic"), Some(&json!("epic"))).is_ok());
        assert!(verifier_boutique_servie(Some("epic"), None).is_ok(), "Firehouse d'avant 1.71");
        assert!(verifier_boutique_servie(Some("epic"), Some(&json!("gog"))).is_err());
        assert!(verifier_boutique_servie(None, Some(&json!("gog"))).is_err());
        let a = Adapte { boutique: Some("gog".into()), etat: "pret".into(), ..Default::default() };
        assert!(verifier_adapte(Some("gog"), Some(&a)).is_ok() && verifier_adapte(Some("epic"), Some(&a)).is_err() && verifier_adapte(None, Some(&a)).is_err());
        assert!(verifier_adapte(Some("epic"), None).is_ok());
        assert_eq!((boutique_sure(Some("epic")), boutique_sure(Some("ailleurs")), boutique_sure(None)), (Some("epic"), None, None));
    }

    /// MS3c : `?boutique=` part sur la liste, le pack, la copie et le plan (avec `&preset=`) ; le Retry-After de la liste
    /// et du pack en préparation est rendu ; le 202 réel du plan est relu, puis le plan au preset est suivi.
    #[tokio::test]
    async fn ms3c_la_boutique_et_le_preset_partent_sur_les_quatre_routes() {
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        let liste = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/packs")).query_param("boutique", "epic");
            t.status(200).body(r171::SK_EPIC_PACKS);
        });
        let liste_gog = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/packs")).query_param("boutique", "gog");
            t.status(200).header("Retry-After", "5").body(r171::SK_GOG_PACKS_EN_PREPARATION);
        });
        let pack = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/conseille")).query_param("boutique", "epic");
            t.status(200).body(r171::SK_EPIC_PACK);
        });
        let copie = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/conseille/copier")).query_param("boutique", "epic").query_param("preset", "1730");
            t.status(200).body(COPIER);
        });
        let mut en_cours = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/conseille/plan")).query_param("boutique", "epic").query_param("preset", "1730");
            t.status(202).header("Retry-After", "5").body(r171::SK_EPIC_PLAN_202);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge).avec_seconde(std::time::Duration::from_millis(1));
        let d = "skyrimspecialedition";
        let l = r.packs(d, Some("epic")).await.unwrap();
        assert!(!l.en_preparation() && l.packs[0].adapte.as_ref().unwrap().pret());
        let l = r.packs(d, Some("gog")).await.unwrap();
        assert!(l.en_preparation());
        assert_eq!(l.reessayer_apres, Some(5));
        let (p, ra) = r.pack_selon(d, "conseille", Some("epic")).await.unwrap();
        assert_eq!((p.elements.len(), ra), (10, None));
        r.pack_copier(d, "conseille", Some("epic"), Some(1730)).await.unwrap();
        // Une boutique hors de la liste fermée n'est jamais envoyée ; un preset sans boutique : refusé sur place.
        assert!(matches!(r.pack_copier(d, "conseille", Some("ailleurs"), Some(1730)).await, Err(Erreur::Refus(m)) if m == PRESET_SANS_BOUTIQUE));
        let epic = nr::VersionJeu { boutique: Some("epic".into()), affichee: None, exe: None };
        let jamais = || false;
        // Le 202 réel (calcul en cours) : relu au rythme de son Retry-After, arrêté par un arrêt.
        let n = std::sync::atomic::AtomicUsize::new(0);
        let arret = || n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 3;
        assert!(matches!(r.pack_plan(d, "conseille", &epic, Some(1730), &arret).await, Err(Erreur::Perimee(_))));
        assert_eq!(en_cours.hits(), 1);
        en_cours.delete();
        let plan = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/conseille/plan")).query_param("boutique", "epic").query_param("preset", "1730");
            t.status(200).body(r171::SK_EPIC_PLAN_PRESET_1730);
        });
        let pl = r.pack_plan(d, "conseille", &epic, Some(1730), &jamais).await.unwrap();
        assert_eq!((pl.preset_choisi, pl.revision_du_pack()), (Some(1730), "53098cbcad38"));
        // Un preset sans boutique : rien ne part.
        assert!(matches!(r.pack_plan(d, "conseille", &nr::VersionJeu::default(), Some(1730), &jamais).await, Err(Erreur::Refus(m)) if m == PRESET_SANS_BOUTIQUE));
        for m in [liste, liste_gog, pack, copie, plan] {
            m.assert();
        }
    }

    /// MS3c : le 400 `pack_invalide` RÉEL (preset hors propositions) : notre phrase, UNE seule question ; un plan qui ne
    /// reprend pas le preset, ou préparé pour une autre boutique : jamais suivi.
    #[tokio::test]
    async fn ms3c_le_400_reel_du_preset_et_les_echos_du_plan() {
        let s = MockServer::start();
        let route = "/api/jeux/v1/nexus/skyrimspecialedition/pack/conseille/plan";
        let refus = s.mock(|w, t| {
            w.method(GET).path(route).query_param("preset", "999");
            t.status(400).body(r171::SK_EPIC_PRESET_REFUSE_400);
        });
        let sans_echo = s.mock(|w, t| {
            w.method(GET).path(route).query_param("preset", "25489");
            t.status(200).body(r171::SK_EPIC_PLAN_PRESET_1730);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge).avec_seconde(std::time::Duration::from_millis(1));
        let epic = nr::VersionJeu { boutique: Some("epic".into()), ..Default::default() };
        let e = r.pack_plan("skyrimspecialedition", "conseille", &epic, Some(999), &|| false).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == PRESET_PAS_PROPOSE), "{e:?}");
        refus.assert_hits(1);
        // Le plan rend un autre preset que celui demandé : jamais suivi.
        let e = r.pack_plan("skyrimspecialedition", "conseille", &epic, Some(25489), &|| false).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(m) if m == PRESET_PAS_PRIS), "{e:?}");
        sans_echo.assert_hits(1);
        // Revue du contrat (15/12) : un plan qui porte un preset alors qu'aucun n'a été demandé : jamais suivi.
        let sans_demande = s.mock(|w, t| {
            w.method(GET).path(route).query_param("version_exe", "9.9");
            t.status(200).body(r171::SK_EPIC_PLAN_PRESET_1730);
        });
        let epic_99 = nr::VersionJeu { boutique: Some("epic".into()), exe: Some("9.9".into()), ..Default::default() };
        let e = r.pack_plan("skyrimspecialedition", "conseille", &epic_99, None, &|| false).await.unwrap_err();
        assert!(matches!(&e, Erreur::Serveur(m) if m == PRESET_PAS_PRIS), "{e:?}");
        sans_demande.assert_hits(1);
        // Un plan préparé pour Epic demandé pour GOG (écho `boutique` du plan) : illisible.
        let gog = nr::VersionJeu { boutique: Some("gog".into()), ..Default::default() };
        let mut autre = s.mock(|w, t| {
            w.method(GET).path(route).query_param("boutique", "gog");
            t.status(200).body(r171::SK_EPIC_PLAN_PRESET_1730);
        });
        assert!(matches!(r.pack_plan("skyrimspecialedition", "conseille", &gog, None, &|| false).await, Err(Erreur::Serveur(m)) if m == ILLISIBLE));
        autre.delete();
        // Seul `adapte` d'une autre boutique (l'écho `boutique` absent) : illisible aussi.
        let mut w = v(r171::SK_EPIC_PLAN_PRESET_1730);
        w.as_object_mut().unwrap().remove("boutique");
        let autre2 = s.mock(|x, t| {
            x.method(GET).path(route).query_param("boutique", "steam");
            t.status(200).json_body(w.clone());
        });
        let steam = nr::VersionJeu { boutique: Some("steam".into()), ..Default::default() };
        assert!(matches!(r.pack_plan("skyrimspecialedition", "conseille", &steam, None, &|| false).await, Err(Erreur::Serveur(m)) if m == ILLISIBLE));
        autre2.assert();
        // Une liste préparée pour une autre boutique : illisible.
        let liste = s.mock(|x, t| {
            x.method(GET).path("/api/jeux/v1/nexus/skyrimspecialedition/packs").query_param("boutique", "steam");
            t.status(200).body(r171::SK_GOG_PACKS_INDISPONIBLE);
        });
        assert!(matches!(r.packs("skyrimspecialedition", Some("steam")).await, Err(Erreur::Serveur(m)) if m == ILLISIBLE));
        liste.assert();
    }

    /// MS3c (point 8) : un Firehouse sans 1.71 (aucune clé `adapte`, aucun écho) répond à `?boutique=` comme avant.
    #[tokio::test]
    async fn ms3c_un_firehouse_sans_1_71_marche_comme_avant() {
        let s = MockServer::start();
        let base = "/api/jeux/v1/nexus/skyrimspecialedition";
        let liste = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/packs")).query_param("boutique", "epic");
            t.status(200).body(PACKS);
        });
        let un = s.mock(|w, t| {
            w.method(GET).path(format!("{base}/pack/1")).query_param("boutique", "epic");
            t.status(200).body(PACK_1);
        });
        let copier = s.mock(|w, t| {
            w.method(POST).path(format!("{base}/pack/2/copier")).query_param("boutique", "epic");
            t.status(200).body(COPIER);
        });
        let c = Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, horloge);
        let l = r.packs("skyrimspecialedition", Some("epic")).await.unwrap();
        assert_eq!((l.packs.len(), l.en_preparation(), l.reessayer_apres), (2, false, None));
        assert!(l.packs.iter().all(|p| p.adapte.is_none() && p.presets_au_choix.is_none()));
        let (p, _) = r.pack_selon("skyrimspecialedition", "1", Some("epic")).await.unwrap();
        assert!(p.elements.iter().all(|e| e.remplace.is_none() && e.raison.is_none()));
        assert!(r.pack_copier("skyrimspecialedition", "2", Some("epic"), None).await.unwrap().resume.nom.ends_with("(copie)"));
        for m in [liste, un, copier] {
            m.assert();
        }
    }
}

#[cfg(test)]
mod tests_175 {
    //! ZR1-f2 (contrat 1.75) : l'ETag de la liste des packs (exemples réels de `fixtures/nexus164` et `nexus171`).
    use super::exemples_164::PACKS;
    use super::exemples_171 as r171;
    use super::*;
    use httpmock::prelude::*;

    const ETAG: &str = "\"0123456789abcdef01234567\"";
    const ROUTE: &str = "/api/jeux/v1/nexus/skyrimspecialedition/packs";

    fn sans_inm(r: &HttpMockRequest) -> bool {
        !r.headers.as_ref().is_some_and(|h| h.iter().any(|(k, _)| k.eq_ignore_ascii_case("if-none-match")))
    }

    /// 200 avec ETag : rendu à ranger ; 304 au même ETag : la liste gardée, sans rien d'écarté ni de relecture.
    #[tokio::test]
    async fn la_liste_des_packs_se_revalide_par_son_etag() {
        let s = MockServer::start();
        let entiere = s.mock(|w, t| {
            w.method(GET).path(ROUTE).matches(sans_inm);
            t.status(200).header("ETag", ETAG).body(PACKS);
        });
        let inchangee = s.mock(|w, t| {
            w.method(GET).path(ROUTE).header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let lu = r.packs_si("skyrimspecialedition", None, None).await.unwrap();
        assert_eq!((lu.etag.as_deref(), lu.inchangee, lu.valeur.packs.len()), (Some(ETAG), false, 2));
        let gardee = vec![lu.valeur.packs[0].clone()];
        let lu = r.packs_si("skyrimspecialedition", None, Some((ETAG, &gardee))).await.unwrap();
        assert_eq!(lu, nr::Revalidee { valeur: PacksLus { packs: gardee, ecartes: 0, reessayer_apres: None }, etag: Some(ETAG.into()), inchangee: true });
        // La lecture d'aujourd'hui (`packs`) n'envoie jamais If-None-Match.
        assert_eq!(r.packs("skyrimspecialedition", None).await.unwrap().packs.len(), 2);
        entiere.assert_hits(2);
        inchangee.assert_hits(1);
    }

    /// Contrat 1.75 § 3 : une liste avec un pack `en_preparation` n'est jamais rangée avec un ETag (même s'il en portait).
    #[tokio::test]
    async fn une_liste_en_preparation_n_a_pas_d_etag_a_ranger() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(ROUTE).query_param("boutique", "gog");
            t.status(200).header("Retry-After", "5").header("ETag", ETAG).body(r171::SK_GOG_PACKS_EN_PREPARATION);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let lu = r.packs_si("skyrimspecialedition", Some("gog"), None).await.unwrap();
        assert!(lu.valeur.en_preparation());
        assert_eq!((lu.etag, lu.valeur.reessayer_apres), (None, Some(5)));
    }

    /// Sur un 304, la liste gardée repasse les mêmes contrôles : un pack adapté à une AUTRE copie est refusé.
    #[tokio::test]
    async fn un_304_recontrole_les_packs_gardes() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(ROUTE).query_param("boutique", "epic").header("if-none-match", ETAG);
            t.status(304).header("ETag", ETAG);
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let (mut l, _) = lire_packs(&serde_json::from_str(r171::SK_GOG_PACKS_EN_PREPARATION).unwrap()).unwrap();
        assert_eq!(l[0].adapte.as_ref().unwrap().boutique.as_deref(), Some("gog"));
        assert!(matches!(r.packs_si("skyrimspecialedition", Some("epic"), Some((ETAG, &l))).await, Err(Erreur::Serveur(m)) if m == ILLISIBLE));
        // La même liste, adaptée à la copie demandée : acceptée.
        l[0].adapte.as_mut().unwrap().boutique = Some("epic".into());
        assert!(r.packs_si("skyrimspecialedition", Some("epic"), Some((ETAG, &l))).await.unwrap().inchangee);
    }

    /// Un 404 revalidé garde la phrase des packs inconnus (comme la lecture d'aujourd'hui).
    #[tokio::test]
    async fn un_404_revalide_reste_des_packs_inconnus() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path(ROUTE);
            t.status(404).json_body(serde_json::json!({"ok": false, "code": "introuvable"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = std::sync::Mutex::new(nr::Garde::default());
        let r = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let gardee: Vec<PackResume> = vec![];
        assert!(matches!(r.packs_si("skyrimspecialedition", None, Some((ETAG, &gardee))).await, Err(Erreur::Introuvable(m)) if m == PACKS_INCONNUS));
    }
}

#[cfg(test)]
pub(crate) mod tests_197 {
    //! Besoin 97 (contrat 1.64 § 9, Firehouse 4.160.0) : « Installer les deux ». Exemples écrits d'après le texte
    //! (`fixtures/nexus197/`, pas encore relevés sur le vrai serveur).
    use super::*;

    pub const PACK_ADMIN: &str = include_str!("../fixtures/nexus197/pack-admin-200.json");
    pub const PACK_CONSEILLE: &str = include_str!("../fixtures/nexus197/pack-conseille-200.json");
    pub const PLAN_CONFLIT: &str = include_str!("../fixtures/nexus197/plan-commun-conflit-200.json");
    pub const PLAN_GARDE: &str = include_str!("../fixtures/nexus197/plan-commun-garde-200.json");

    fn v(s: &str) -> Value {
        serde_json::from_str(s).unwrap()
    }

    #[test]
    fn complete_est_lu_strictement() {
        let a = lire_pack(&v(PACK_ADMIN)["pack"]).unwrap();
        assert_eq!(a.resume.complete.as_deref(), Some("conseille"));
        assert_eq!(lire_pack(&v(PACK_CONSEILLE)["pack"]).unwrap().resume.complete, None);
        // Une forme douteuse, ou le pack lui-même : aucun (jamais deviné).
        for x in [json!("../x"), json!("conseille_admin"), json!(true), json!(""), json!({"id": "conseille"})] {
            let mut p = v(PACK_ADMIN)["pack"].clone();
            p["complete"] = x.clone();
            assert_eq!(lire_resume(&p).unwrap().complete, None, "{x}");
        }
        // Un numéro sert d'identifiant (comme `id`).
        let mut p = v(PACK_ADMIN)["pack"].clone();
        p["complete"] = json!(7);
        assert_eq!(lire_resume(&p).unwrap().complete.as_deref(), Some("7"));
    }

    #[test]
    fn le_plan_commun_avec_un_conflit_n_est_jamais_installable() {
        let p = lire_plan_pack(&v(PLAN_CONFLIT), "conseille_admin").unwrap();
        assert_eq!(p.avec, Some(AvecPlan { pack_id: "conseille".into(), pack_revision: "base1rev001".into() }));
        assert_eq!(p.conflits, vec![ConflitPack { elements: [1, 3], mod_ids: [301, 502], raison: "les deux posent le même fichier".into() }]);
        assert!(!p.installable);
        assert_eq!(p.elements[1].etat, "conflit");
        assert!(!p.elements[1].a_poser(), "un élément en conflit ne se pose pas");
        assert_eq!(p.elements[0].packs, vec!["conseille".to_string()]);
        // Même si Firehouse disait « installable », un conflit restant l'interdit.
        let mut x = v(PLAN_CONFLIT);
        x["installable"] = json!(true);
        assert!(!lire_plan_pack(&x, "conseille_admin").unwrap().installable);
        // Après `garder=` : plus de conflit, installable, le non gardé refusé.
        let g = lire_plan_pack(&v(PLAN_GARDE), "conseille_admin").unwrap();
        assert!(g.installable && g.conflits.is_empty());
        assert_eq!(g.elements[1].etat, "refuse");
    }

    #[test]
    fn un_conflit_douteux_rend_le_plan_illisible() {
        let illisible = |x: &Value| matches!(lire_plan_pack(x, "conseille_admin"), Err(Erreur::Serveur(m)) if m == ILLISIBLE);
        let avec = |f: &dyn Fn(&mut Value)| {
            let mut x = v(PLAN_CONFLIT);
            f(&mut x);
            x
        };
        // Un numéro hors du plan, deux fois le même, un mod qui n'est pas celui de l'élément, un élément pas « conflit ».
        assert!(illisible(&avec(&|x| x["conflits"][0]["elements"] = json!([1, 9]))));
        assert!(illisible(&avec(&|x| x["conflits"][0]["elements"] = json!([1, 1]))));
        assert!(illisible(&avec(&|x| x["conflits"][0]["mod_ids"] = json!([301, 501]))));
        assert!(illisible(&avec(&|x| x["conflits"][0]["elements"] = json!([0, 3]))));
        assert!(illisible(&avec(&|x| x["conflits"][0]["mod_ids"] = json!([301]))));
        // Le bon mod, mais l'élément n'est pas « conflit » (seul ce contrôle le voit).
        assert!(illisible(&avec(&|x| {
            for e in x["elements"].as_array_mut().unwrap() {
                if e["index"] == json!(1) {
                    e["etat"] = json!("a_obtenir");
                    e["motif"] = Value::Null;
                }
            }
        })));
        assert!(illisible(&avec(&|x| x["conflits"] = json!({"a": 1}))));
        // Un élément « conflit » qu'aucun conflit ne désigne : la personne ne pourrait pas le trancher.
        assert!(illisible(&avec(&|x| x["conflits"] = json!([]))));
        // Un plan SIMPLE (sans `avec`) ne porte jamais de conflit ni d'élément « conflit ».
        assert!(illisible(&avec(&|x| x.as_object_mut().unwrap().remove("avec").map(|_| ()).unwrap())));
        // Un `avec` douteux : illisible (jamais un faux plan simple).
        assert!(illisible(&avec(&|x| x["avec"] = json!({"pack_id": "conseille"}))));
        assert!(illisible(&avec(&|x| x["avec"] = json!({"pack_id": "conseille_admin", "pack_revision": "base1rev001"}))));
        // Absent (Firehouse d'avant 4.160.0) : aucun conflit, rien d'illisible sur un plan simple.
        let mut simple = v(include_str!("../fixtures/nexus164/pack-1-plan-200.json"));
        simple.as_object_mut().unwrap().remove("conflits");
        assert!(lire_plan_pack(&simple, "1").unwrap().conflits.is_empty());
    }

    #[test]
    fn garder_est_verifie_sur_place() {
        assert_eq!(garder_net(&[]).unwrap(), None);
        assert_eq!(garder_net(&[502, 7]).unwrap().as_deref(), Some("502,7"));
        assert!(garder_net(&[0]).is_err());
        assert!(garder_net(&[5, 5]).is_err());
        assert!(garder_net(&(1..=101).collect::<Vec<u64>>()).is_err());
        assert!(garder_net(&(1..=100).collect::<Vec<u64>>()).is_ok());
    }
}
