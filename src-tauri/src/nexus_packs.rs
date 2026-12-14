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
pub const ETATS_ELEMENT: [&str; 5] = ["pret", "a_obtenir", "a_choisir", "refuse", "incompatible"];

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
    Some(PackResume {
        id,
        nom,
        jeu: texte(&v["jeu"], 120).unwrap_or_default(),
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
    /// Les prérequis Nexus de cet élément (`mod_id`).
    pub prerequis: Vec<u64>,
    pub compatibilite: Option<nr::Compatibilite>,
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
        compatibilite: serde_json::from_value(v["compatibilite"].clone()).ok().flatten(),
        ..Default::default()
    };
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
    Ok(PlanPack {
        pack_id: pack_id.to_string(),
        pack_revision,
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
        installable: v["installable"].as_bool().unwrap_or(false) && elements.iter().any(ElementPlan::a_poser),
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

impl nr::Relais<'_> {
    /// Une question au relais sur les packs : (statut, corps lu, `Retry-After`). 400, 403, 404 et 409 (sauf un 409
    /// `pack_change` quand `passer_409`) deviennent l'erreur propre aux packs ; tout autre refus, celle du relais.
    async fn appel_pack(&self, methode: reqwest::Method, route: &str, corps: Option<&Value>, en_plus: &[(&str, String)], passer_409: bool) -> Resultat<(u16, Value, Option<u64>)> {
        let (statut, o, ra) = self.appeler_brut_entetes(methode, route, corps, &[400, 403, 404, 409], en_plus).await?;
        let v: Value = serde_json::from_slice(&o).unwrap_or(Value::Null);
        // Un 202 (calcul en cours) peut venir sans corps : rendu tel quel, avant le contrôle du corps.
        if statut == 202 {
            return Ok((statut, v, ra));
        }
        if statut == 409 && passer_409 && v["code"].as_str() == Some("pack_change") {
            return Ok((statut, v, ra));
        }
        if let Some(e) = erreur_pack(statut, &o) {
            return Err(e);
        }
        if v.is_null() {
            return Err(Erreur::Serveur(ILLISIBLE.into()));
        }
        Ok((statut, v, ra))
    }

    /// `GET /nexus/{jeu}/packs` : les packs visibles par ce jeton (les miens, ceux partagés par la famille, ceux de
    /// Firehouse) et le nombre d'entrées illisibles écartées.
    pub async fn packs(&self, domaine: &str) -> Resultat<(Vec<PackResume>, usize)> {
        verifier(domaine, None)?;
        let (_, v, _) = match self.appel_pack(reqwest::Method::GET, &format!("/{domaine}/packs"), None, &[], false).await {
            Err(Erreur::Introuvable(_)) => return Err(Erreur::Introuvable(PACKS_INCONNUS.into())),
            r => r?,
        };
        lire_packs(&v)
    }

    /// `GET /nexus/{jeu}/pack/{id}` : le pack complet.
    pub async fn pack(&self, domaine: &str, id: &str) -> Resultat<Pack> {
        verifier(domaine, Some(id))?;
        let (_, v, _) = self.appel_pack(reqwest::Method::GET, &format!("/{domaine}/pack/{id}"), None, &[], false).await?;
        lire_pack(&v["pack"])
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

    /// `POST /nexus/{jeu}/pack/{id}/copier` : un pack personnel et privé, « <nom> (copie) ».
    pub async fn pack_copier(&self, domaine: &str, id: &str) -> Resultat<Pack> {
        verifier(domaine, Some(id))?;
        let (_, v, _) = self.appel_pack(reqwest::Method::POST, &format!("/{domaine}/pack/{id}/copier"), Some(&json!({})), &[], false).await?;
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
    /// vu à chaque tour.
    pub async fn pack_plan(&self, domaine: &str, id: &str, version: &nr::VersionJeu, arret: &(dyn Fn() -> bool + Send + Sync)) -> Resultat<PlanPack> {
        verifier(domaine, Some(id))?;
        let mut p = version.parametres();
        // Contrat 1.66 : le plan calculé sur le savoir de la boutique du jeu installé.
        p.extend(version.parametre_boutique());
        let route = if p.is_empty() { format!("/{domaine}/pack/{id}/plan") } else { format!("/{domaine}/pack/{id}/plan?{}", p.join("&")) };
        let mut attendu = 0u64;
        loop {
            if arret() {
                return Err(Erreur::Perimee("Le profil a changé.".into()));
            }
            let (statut, v, ra) = self.appel_pack(reqwest::Method::GET, &route, None, &[], false).await?;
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
                return lire_plan_pack(&v, id);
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
        assert_eq!(p.elements[0], ElementPack { sorte: "mod".into(), mod_id: Some(102004), file_id: Some(447467), choix: None, nom: Some("Sharp and Colorful ReShade preset".into()), cle: None });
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
        assert_eq!(r.packs(d).await.unwrap().0.len(), 2);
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
        assert!(r.pack_copier(d, "2").await.unwrap().resume.nom.ends_with("(copie)"));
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
        let e = r.pack_plan("skyrimspecialedition", "1", &version, &jamais).await.unwrap_err();
        assert_eq!(e.to_string(), PLAN_TROP_LONG);
        assert_eq!(en_cours.hits(), (PLAN_ATTENTE_MAX_S / 3) as usize + 1);
        // Un arrêt (session remplacée) est vu à chaque tour : plus aucune question.
        let avant = en_cours.hits();
        let n = std::sync::atomic::AtomicUsize::new(0);
        let arret = || n.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 3;
        assert!(matches!(r.pack_plan("skyrimspecialedition", "1", &version, &arret).await.unwrap_err(), Erreur::Perimee(_)));
        assert_eq!(en_cours.hits() - avant, 1);
        en_cours.delete();
        // Un 202 SANS corps : attendu comme les autres (jamais « illisible »).
        let mut vide = s.mock(|w, t| {
            w.method(GET).path(route);
            t.status(202).header("Retry-After", "300");
        });
        assert_eq!(r.pack_plan("skyrimspecialedition", "1", &version, &jamais).await.unwrap_err().to_string(), PLAN_TROP_LONG);
        assert_eq!(vide.hits(), 2);
        vide.delete();
        let pret = s.mock(|w, t| {
            w.method(GET).path(route);
            t.status(200).body(PLAN_1);
        });
        let p = r.pack_plan("skyrimspecialedition", "1", &version, &jamais).await.unwrap();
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
        let e = r.pack_plan("skyrimspecialedition", "1", &v, &jamais).await.unwrap_err();
        // U1 + C7 : notre phrase, avec le nom de la boutique ; jamais le motif brut de Firehouse.
        assert!(matches!(&e, Erreur::Refus(m) if m == "Firehouse ne sait pas encore poser ce pack pour la version GOG de ce jeu : rien n'est installé."), "{e:?}");
        gog.assert_hits(1);
        let v2 = nr::VersionJeu { boutique: Some("epic".into()), ..Default::default() };
        assert!(matches!(r.pack_plan("skyrimspecialedition", "1", &v2, &jamais).await, Err(Erreur::Serveur(m)) if m == ILLISIBLE), "plan d'une autre boutique");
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
        let e = r.pack_plan("skyrimspecialedition", "1", &epic, &jamais).await.unwrap_err();
        assert!(matches!(&e, Erreur::Refus(m) if m == "Firehouse est trop ancien pour la boutique de ce jeu : rien n'est installé."), "{e:?}");
        for b in ["steam", "gog"] {
            let v = nr::VersionJeu { boutique: Some(b.into()), ..Default::default() };
            assert!(r.pack_plan("skyrimspecialedition", "1", &v, &jamais).await.is_ok(), "{b} : la réponse de 1.65 vaut");
        }
        assert!(r.pack_plan("skyrimspecialedition", "1", &nr::VersionJeu::default(), &jamais).await.is_ok(), "sans boutique : comme avant");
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
        assert!(matches!(r.packs("jeuinconnu").await.unwrap_err(), Erreur::Introuvable(m) if m == PACKS_INCONNUS));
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
}
