//! Le CANAL entre Frogtend et Cheat Engine (lot 0.261.0, « tables Cheat Engine », étape 2 — décisions de Seb du 12/12) :
//! les triches d'une table ouverte se cochent depuis le menu en jeu, à la manette.
//!
//! - Le canal est un tube nommé (`\\.\pipe\frogtend-ce-<hasard>`) ouvert par l'autorun de Frogtend DANS Cheat Engine
//!   (`ressources/cheatengine/frogtend.lua`), SEULEMENT quand le fichier de lancement est valide : son nom et son secret,
//!   tirés au hasard pour chaque branchement, arrivent par ce fichier (lignes `canal=` et `secret=`), effacé à la lecture.
//! - Un seul client (un seul exemplaire du tube) ; le premier message est le secret ; un secret faux ferme le canal pour
//!   de bon (côté Cheat Engine).
//! - Trois commandes FERMÉES : `liste`, `activer <id> <0|1>`, `valeur <id> <nombre>` (nombres seulement). Aucun Lua
//!   reçu n'est jamais exécuté.
//! - Côté Frogtend : le PID du SERVEUR du tube doit être un processus du job de Cheat Engine lancé pour cette partie, le
//!   PID ouvert par Cheat Engine doit être celui du jeu, chaque échange a un délai borné, et aucun réessai en boucle : un
//!   canal qui ne répond plus est abandonné pour la partie (dit à la personne).
//! - Ni le secret ni le nom du canal ne vont dans un journal (`Canal` ne s'affiche jamais) : seulement des identifiants
//!   et des nombres.
//!
//! Les trames sont des LIGNES de texte (UTF-8, `\n`), champs séparés par une tabulation, plafonnées :
//! - client → serveur : `secret <hex>`, `liste`, `activer <id> <0|1>`, `valeur <id> <nombre>` ;
//! - serveur → client : `ok canal` (secret reçu), `err <code>` (`secret`, `inconnu`, `type`, `commande`, `interne`) ;
//!   `liste\t<pid ouvert>\t<table chargée 0|1>\t<n>\t<tronquée 0|1>`, puis n lignes
//!   `e\t<id>\t<parent|>\t<s|v|g>\t<actif 0|1>\t<type de variable>\t<options a,d,h,x,i>\t<valeur>\t<description>`, puis
//!   `fin` ; `activer\t<id>\t<actif relu 0|1>\t<en cours 0|1>\t<raison d'échec|>` ; `valeur\t<id>\t<actif 0|1>\t<valeur>`.

use crate::erreurs::{Erreur, Resultat};
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Le début du nom de tout canal de Frogtend (le reste : 32 chiffres hexadécimaux tirés au hasard).
pub const PREFIXE: &str = "frogtend-ce-";
/// Une ligne envoyée à Cheat Engine, au plus (octets, sans le `\n`).
pub const ENVOI_MAX: usize = 128;
/// Une ligne reçue, au plus (octets, sans le `\n`).
pub const LIGNE_MAX: usize = 1024;
/// Une réponse entière, au plus (octets).
pub const REPONSE_MAX: usize = 2 * 1024 * 1024;
/// Les entrées d'une liste, au plus (le script s'arrête au même nombre et le dit : « tronquée »).
pub const ENTREES_MAX: usize = 2000;

/// Le délai d'une réponse au secret.
pub const DELAI_SECRET: Duration = Duration::from_secs(5);
/// Le délai d'une liste (Cheat Engine lit chaque entrée dans son fil principal).
pub const DELAI_LISTE: Duration = Duration::from_secs(10);
/// Le délai d'une activation (un script d'assembleur peut chercher longtemps dans la mémoire du jeu).
pub const DELAI_ACTIVER: Duration = Duration::from_secs(20);
/// Le délai d'un changement de valeur.
pub const DELAI_VALEUR: Duration = Duration::from_secs(10);
/// L'attente du canal après le lancement de Cheat Engine (le script attend 800 ms, s'attache, charge la table, PUIS
/// ouvre le canal).
pub const ATTENTE_CANAL: Duration = Duration::from_secs(30);

/// Cheat Engine s'est fermé (ou le canal s'est coupé).
pub const FERME: &str = "🧰 Cheat Engine s'est fermé. Tes triches ne marchent plus : « 🧰 Ouvrir les triches de ce jeu » les remet.";
/// Cheat Engine n'a pas répondu à temps : le canal est abandonné pour la partie (jamais de réessai en boucle).
pub const DELAI_DEPASSE: &str =
    "Cheat Engine n'a pas répondu à temps : Frogtend ne lui parle plus pendant cette partie. Tes triches restent comme elles sont ; l'écran du PC permet encore de les régler.";
/// Une réponse que Frogtend ne comprend pas : le canal est abandonné pour la partie.
pub const INATTENDU: &str =
    "Cheat Engine a répondu de façon inattendue : Frogtend ne lui parle plus pendant cette partie. Tes triches restent comme elles sont.";
/// Le serveur du tube n'est pas le Cheat Engine lancé par Frogtend pour cette partie.
pub const HORS_JOB: &str = "Ce canal n'appartient pas au Cheat Engine que Frogtend a lancé pour cette partie : Frogtend ne lui parle pas.";
/// Le secret refusé (jamais attendu : Frogtend envoie celui qu'il a écrit).
pub const SECRET_REFUSE: &str = "Cheat Engine a refusé Frogtend : le canal est fermé pour cette partie.";
/// Une entrée que la table ouverte n'a plus.
pub const INCONNUE: &str = "Cette triche n'existe plus dans la table ouverte : la liste est relue.";
/// Une valeur qui n'est pas un nombre (elle se fige seulement).
pub const PAS_UN_NOMBRE: &str = "Cette valeur n'est pas un nombre : elle se fige seulement (A).";
/// Une erreur de Cheat Engine en faisant l'action.
pub const INTERNE: &str = "Cheat Engine n'a pas pu faire cette action.";
/// Une commande déjà en route (un second appui ne fait rien).
pub const OCCUPE: &str = "Une triche est déjà en route : attends sa réponse.";
/// Le canal coupé alors que Cheat Engine vit encore (relecture LANCEMENT, I3).
pub const LIEN_COUPE: &str = "Le lien avec Cheat Engine s'est coupé : Frogtend ne peut plus régler tes triches d'ici. Ferme Cheat Engine, puis rouvre-le : tes triches reviendront.";
/// Cheat Engine démarre : le canal n'a pas encore répondu (le menu relit).
pub const PREPARE: &str = "Cheat Engine se prépare…";
/// Aucun accusé du canal au bout du délai : rien de grave, Cheat Engine reste utilisable au bureau.
pub const SANS_ACCUSE: &str = "Pour cette partie, les triches ne se règlent pas depuis ce menu. Cheat Engine reste utilisable sur l'écran du PC.";
/// Un délai dépassé pendant une activation (relecture LANCEMENT, M3).
pub const LENT: &str = "Cheat Engine met du temps à répondre ; la triche peut encore s'allumer.";
/// Un parent asynchrone encore en route (relecture LANCEMENT, I5).
pub const PARENT_EN_ROUTE: &str = "La triche du dessus démarre encore, réessaie dans un instant.";
/// Cheat Engine n'est pas (ou plus) attaché au jeu de la partie.
pub const PAS_LE_JEU: &str = "Cheat Engine n'est pas branché sur le jeu de cette partie : Frogtend ne règle pas ses triches.";
/// Lot 0.261.1 : une valeur illisible (« ?? ») qu'on voudrait régler.
pub const ILLISIBLE: &str = "Cette valeur ne se lit pas pour le moment.";
/// Lot 0.261.2 (essai de Seb, Batman Arkham Knight) : Cheat Engine n'a pas écrit le nombre demandé (relu autre chose
/// juste après) ; le script a remis l'ancienne valeur, et l'a RELUE.
pub const ECRITURE: &str = "Cheat Engine n'a pas pu écrire ce nombre dans le jeu.";
/// Lot 0.261.2 : ni le nombre demandé, ni l'ancienne valeur remise ne se relisent ; l'entrée est laissée libre (jamais
/// refigée à une valeur fausse).
pub const ECRITURE_PERDUE: &str = "Cheat Engine n'a pas pu écrire ce nombre, ni remettre l'ancien : regarde la valeur dans le jeu.";
/// Lot 0.261.2 : un nombre hors des bornes du type entier (connu avant : rien d'écrit ; vu après : ancienne remise).
pub const BORNES: &str = "Ce nombre ne rentre pas dans cette valeur.";
/// Lot 0.261.1 : une valeur encore illisible après l'allumage de ses parents (pas un échec : elle n'est pas figée).
pub const PAS_ENCORE_LISIBLE: &str = "Valeur pas encore lisible : joue un peu, puis reviens.";

// ---------------------------------------------------------------------------------------------------------------
// Le canal : un nom et un secret, tirés au hasard ; jamais affichés.
// ---------------------------------------------------------------------------------------------------------------

/// Le nom et le secret d'un canal. Ni `Debug` ni `Display` ne les montrent (rien ne peut les journaliser par erreur).
#[derive(Clone, PartialEq)]
pub struct Canal {
    nom: String,
    secret: String,
}

impl std::fmt::Debug for Canal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Canal(…)")
    }
}

fn hasard_hex(octets: usize) -> String {
    use rand::RngCore;
    let mut b = vec![0u8; octets];
    rand::thread_rng().fill_bytes(&mut b);
    b.iter().map(|o| format!("{o:02x}")).collect()
}

impl Canal {
    /// Un canal neuf : 128 bits de hasard pour le nom, 256 pour le secret.
    pub fn nouveau() -> Canal {
        Canal { nom: format!("{PREFIXE}{}", hasard_hex(16)), secret: hasard_hex(32) }
    }

    /// Le nom (sans `\\.\pipe\` : Cheat Engine l'ajoute lui-même, comme ses propres scripts `createPipe('cedotnetpipe…')`).
    pub fn nom(&self) -> &str {
        &self.nom
    }

    pub fn secret(&self) -> &str {
        &self.secret
    }

    /// Le chemin du tube pour Windows.
    pub fn chemin(&self) -> String {
        format!(r"\\.\pipe\{}", self.nom)
    }

    /// Un canal relu tel quel (tests) : refusé s'il n'a pas la forme de ceux de Frogtend.
    pub fn depuis(nom: &str, secret: &str) -> Option<Canal> {
        (nom_sur(nom) && secret_sur(secret)).then(|| Canal { nom: nom.into(), secret: secret.into() })
    }
}

/// Un nom de canal de Frogtend : le préfixe puis 32 à 52 chiffres hexadécimaux (le script refuse tout autre nom).
pub fn nom_sur(nom: &str) -> bool {
    nom.strip_prefix(PREFIXE).is_some_and(|h| (32..=52).contains(&h.len()) && h.bytes().all(|c| c.is_ascii_hexdigit()))
}

/// Un secret : 32 à 128 chiffres hexadécimaux.
pub fn secret_sur(s: &str) -> bool {
    (32..=128).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_hexdigit())
}

// ---------------------------------------------------------------------------------------------------------------
// Le protocole : pur, testé sans tube.
// ---------------------------------------------------------------------------------------------------------------

/// Les seules commandes que Frogtend envoie (le script n'en comprend pas d'autre).
#[derive(Debug, Clone, PartialEq)]
pub enum Commande {
    Liste,
    Activer { id: u32, actif: bool },
    Valeur { id: u32, nombre: String },
}

/// Un nombre que le script accepte : `-` facultatif, 1 à 15 chiffres, puis au plus 6 décimales après un point.
pub fn nombre_sur(s: &str) -> bool {
    let corps = s.strip_prefix('-').unwrap_or(s);
    let (ent, dec) = match corps.split_once('.') {
        Some((e, d)) => (e, Some(d)),
        None => (corps, None),
    };
    let chiffres = |t: &str, max: usize| (1..=max).contains(&t.len()) && t.bytes().all(|c| c.is_ascii_digit());
    chiffres(ent, 15) && dec.is_none_or(|d| chiffres(d, 6))
}

impl Commande {
    /// La ligne envoyée (sans `\n`) ; un nombre mal formé est refusé AVANT d'envoyer quoi que ce soit.
    pub fn trame(&self) -> Resultat<String> {
        let t = match self {
            Commande::Liste => "liste".to_string(),
            Commande::Activer { id, actif } => format!("activer {id} {}", u8::from(*actif)),
            Commande::Valeur { id, nombre } => {
                if !nombre_sur(nombre) {
                    return Err(Erreur::Refus("Ce nombre n'est pas valable : rien n'est envoyé à Cheat Engine.".into()));
                }
                format!("valeur {id} {nombre}")
            }
        };
        debug_assert!(t.len() <= ENVOI_MAX);
        Ok(t)
    }
}

/// Ce qu'est une entrée pour Cheat Engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sorte {
    /// Un script d'assembleur (vtAutoAssembler) : il s'active ou se coupe.
    Script,
    /// Une valeur : elle se fige (et, si c'est un nombre, se règle).
    Valeur,
    /// Un groupe sans valeur.
    Groupe,
}

/// Une entrée de la table, telle que Cheat Engine la décrit (relue à chaque liste, jamais gardée d'une fois à l'autre).
#[derive(Debug, Clone, PartialEq)]
pub struct EntreeCe {
    pub id: u32,
    pub parent: Option<u32>,
    pub sorte: Sorte,
    pub actif: bool,
    /// Le type de variable de Cheat Engine (`vtDword`, `vtSingle`…).
    pub type_variable: String,
    /// moActivateChildrenAsWell / moDeactivateChildrenAsWell / moHideChildren.
    pub active_enfants: bool,
    pub coupe_enfants: bool,
    pub cache_enfants: bool,
    /// Montrée en hexadécimal dans Cheat Engine (ShowAsHex) : elle se fige seulement, jamais réglée d'ici.
    pub hexa: bool,
    /// La valeur affichée par Cheat Engine (une `valeur` seulement).
    pub valeur: Option<String>,
    /// Lot 0.261.1 : une valeur ILLISIBLE (« ?? » dans Cheat Engine : pointeur pas résolu ; ou un type numérique sans
    /// nombre lisible) — dit par le script (option `i`), ou reconnu ici sur la valeur relue (`valeur_illisible`).
    pub illisible: bool,
    pub description: String,
}

/// Une valeur relue que personne ne peut lire : « ?? » (Cheat Engine 7.7, adresse pas lisible), ou, pour un type
/// numérique montré en décimal, autre chose qu'un nombre fini (rien, « nan », « inf »…).
pub fn valeur_illisible(valeur: &str, numerique: bool) -> bool {
    let v = valeur.trim();
    // Un texte n'est illisible que s'il vaut exactement « ?? » (relecture LANCEMENT M2 : « ?? » peut être un vrai texte) ;
    // un nombre écrit à la française (virgule) reste lisible (M1).
    v == "??" || (numerique && (v.contains("??") || !v.replace(',', ".").parse::<f64>().is_ok_and(f64::is_finite)))
}

impl EntreeCe {
    /// Une valeur qui se règle à la manette : un nombre (le type est lu dans Cheat Engine, jamais deviné).
    pub fn numerique(&self) -> bool {
        self.sorte == Sorte::Valeur && !self.hexa && numerique(&self.type_variable)
    }
}

/// Les types de Cheat Engine qui sont des nombres (le script refuse `valeur` pour tout autre).
pub fn numerique(type_variable: &str) -> bool {
    matches!(type_variable, "vtByte" | "vtWord" | "vtDword" | "vtQword" | "vtSingle" | "vtDouble")
}

/// La réponse à `liste`.
#[derive(Debug, Clone, PartialEq)]
pub struct Liste {
    /// Le processus ouvert par Cheat Engine (`getOpenedProcessID()`, 0 : aucun).
    pub pid: u32,
    /// La table donnée par Frogtend a été chargée.
    pub table: bool,
    pub tronquee: bool,
    pub entrees: Vec<EntreeCe>,
}

/// La réponse à `activer` : l'état RELU après l'action.
#[derive(Debug, Clone, PartialEq)]
pub struct Activation {
    pub id: u32,
    pub actif: bool,
    /// Un script asynchrone encore en route (AsyncProcessing).
    pub en_cours: bool,
    /// La raison d'échec donnée par Cheat Engine (OnActivationFailure), courte.
    pub raison: Option<String>,
    /// Lot 0.261.1 : le script parent qui ne s'est PAS allumé (l'entrée n'a donc pas été essayée) — jamais dans la trame
    /// du canal, posé par `Branche::activer`.
    pub parent_echoue: Option<u32>,
}

/// La raison d'un échec, en mots simples (courts : ils tiennent sur la ligne de la triche). `raison` : ce que Cheat
/// Engine a dit (OnActivationFailure : afAOBNotFound…, ou un nombre ; `parent` : le script au-dessus ne s'allume pas).
pub fn raison_en_mots(raison: Option<&str>, demande: bool) -> String {
    if !demande {
        return "elle ne s'est pas coupée".into();
    }
    match raison.map(str::trim).unwrap_or("") {
        "parent" => "la triche au-dessus ne s'allume pas",
        "parent_en_route" => "la triche au-dessus démarre encore",
        "afInaccessible" => "Cheat Engine n'a pas pu lire le jeu",
        "afAllocateFailure" | "afDLLInjectionFailure" => "Cheat Engine n'a pas pu la poser dans le jeu",
        // Lot 0.261.1 : une valeur encore « ?? » après l'allumage de ses parents (pas figée, pas un échec).
        "illisible" => "pas encore lisible",
        // Lot 0.261.1 : la « version du jeu » ne se dit que dans le message d'ensemble (beaucoup d'échecs), jamais pour
        // une seule triche.
        _ => "Cheat Engine l'a refusée : essaie une autre triche",
    }
    .into()
}

/// La réponse à `valeur`.
#[derive(Debug, Clone, PartialEq)]
pub struct ValeurLue {
    pub id: u32,
    pub actif: bool,
    pub valeur: String,
}

/// Ce qui casse le canal (abandonné pour la partie) — distinct d'un refus propre du script (`err inconnu`…).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Panne {
    Coupe,
    Delai,
    Inattendu,
    Secret,
}

impl Panne {
    pub fn texte(self) -> &'static str {
        match self {
            Panne::Coupe => FERME,
            Panne::Delai => DELAI_DEPASSE,
            Panne::Inattendu => INATTENDU,
            Panne::Secret => SECRET_REFUSE,
        }
    }
}

/// Une erreur du canal : une panne (canal abandonné) ou un refus propre (le canal reste bon).
#[derive(Debug, Clone, PartialEq)]
pub enum ErreurCanal {
    Panne(Panne),
    Refus(&'static str),
}

impl From<ErreurCanal> for Erreur {
    fn from(e: ErreurCanal) -> Erreur {
        match e {
            ErreurCanal::Panne(p) => Erreur::Refus(p.texte().into()),
            ErreurCanal::Refus(t) => Erreur::Refus(t.into()),
        }
    }
}

type R<T> = std::result::Result<T, ErreurCanal>;

fn inattendu<T>() -> R<T> {
    Err(ErreurCanal::Panne(Panne::Inattendu))
}

/// Une ligne `err <code>` du script : le refus propre qu'elle dit (`secret` : une panne).
pub fn erreur_du_script(ligne: &str) -> Option<ErreurCanal> {
    let code = ligne.strip_prefix("err ")?;
    Some(match code.trim() {
        "secret" => ErreurCanal::Panne(Panne::Secret),
        "inconnu" => ErreurCanal::Refus(INCONNUE),
        "type" => ErreurCanal::Refus(PAS_UN_NOMBRE),
        // Cheat Engine n'est plus attaché au jeu de la partie (contrôlé par le script avant d'agir).
        "processus" => ErreurCanal::Refus(PAS_LE_JEU),
        // Lot 0.261.1 (relecture LANCEMENT M3) : une valeur « ?? » ne se règle pas.
        "illisible" => ErreurCanal::Refus(ILLISIBLE),
        // Lot 0.261.2 : le nombre relu après l'écriture n'est pas celui demandé (l'ancienne valeur est remise).
        "ecriture" => ErreurCanal::Refus(ECRITURE),
        "ecriture_perdue" => ErreurCanal::Refus(ECRITURE_PERDUE),
        "bornes" => ErreurCanal::Refus(BORNES),
        _ => ErreurCanal::Refus(INTERNE),
    })
}

fn booleen(t: &str) -> R<bool> {
    match t {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => inattendu(),
    }
}

fn entier(t: &str) -> R<u32> {
    if t.is_empty() || t.len() > 10 || !t.bytes().all(|c| c.is_ascii_digit()) {
        return inattendu();
    }
    t.parse().or_else(|_| inattendu())
}

/// L'en-tête d'une liste : (pid ouvert, table chargée, nombre d'entrées, tronquée).
pub fn lire_entete_liste(l: &str) -> R<(u32, bool, usize, bool)> {
    if let Some(e) = erreur_du_script(l) {
        return Err(e);
    }
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() != 5 || c[0] != "liste" {
        return inattendu();
    }
    let n = entier(c[3])? as usize;
    if n > ENTREES_MAX {
        return inattendu();
    }
    Ok((entier(c[1])?, booleen(c[2])?, n, booleen(c[4])?))
}

/// Une ligne d'entrée (`e\t…`).
pub fn lire_entree(l: &str) -> R<EntreeCe> {
    let c: Vec<&str> = l.splitn(9, '\t').collect();
    if c.len() != 9 || c[0] != "e" {
        return inattendu();
    }
    let parent = if c[2].is_empty() { None } else { Some(entier(c[2])?) };
    let sorte = match c[3] {
        "s" => Sorte::Script,
        "v" => Sorte::Valeur,
        "g" => Sorte::Groupe,
        _ => return inattendu(),
    };
    if c[5].len() > 32 || !c[6].bytes().all(|o| matches!(o, b'a' | b'd' | b'h' | b'x' | b'i')) {
        return inattendu();
    }
    let hexa = c[6].contains('x');
    let valeur = (sorte == Sorte::Valeur).then(|| c[7].trim().to_string());
    // Illisible : dit par le script (« i »), sinon reconnu sur la valeur relue (un script plus ancien, sans le drapeau).
    let illisible = sorte == Sorte::Valeur && (c[6].contains('i') || valeur.as_deref().is_some_and(|v| valeur_illisible(v, !hexa && numerique(c[5]))));
    Ok(EntreeCe {
        id: entier(c[1])?,
        parent,
        sorte,
        actif: booleen(c[4])?,
        type_variable: c[5].to_string(),
        active_enfants: c[6].contains('a'),
        coupe_enfants: c[6].contains('d'),
        cache_enfants: c[6].contains('h'),
        hexa,
        valeur,
        illisible,
        description: c[8].trim().to_string(),
    })
}

/// Une liste entière (en-tête, n entrées, `fin`), chaque ID une seule fois.
pub fn lire_liste(lignes: &[String]) -> R<Liste> {
    let (pid, table, n, tronquee) = lire_entete_liste(lignes.first().map(String::as_str).unwrap_or(""))?;
    if lignes.len() != n + 2 || lignes[n + 1] != "fin" {
        return inattendu();
    }
    let entrees = lignes[1..=n].iter().map(|l| lire_entree(l)).collect::<R<Vec<_>>>()?;
    let mut vus = std::collections::HashSet::new();
    if !entrees.iter().all(|e| vus.insert(e.id)) {
        return inattendu();
    }
    Ok(Liste { pid, table, tronquee, entrees })
}

/// La réponse à `activer <id>`.
pub fn lire_activation(l: &str, id: u32) -> R<Activation> {
    if let Some(e) = erreur_du_script(l) {
        return Err(e);
    }
    let c: Vec<&str> = l.splitn(5, '\t').collect();
    if c.len() != 5 || c[0] != "activer" || entier(c[1])? != id {
        return inattendu();
    }
    let raison = c[4].trim();
    Ok(Activation { id, actif: booleen(c[2])?, en_cours: booleen(c[3])?, raison: (!raison.is_empty()).then(|| raison.chars().take(40).collect()), parent_echoue: None })
}

/// La réponse à `valeur <id>`.
pub fn lire_valeur(l: &str, id: u32) -> R<ValeurLue> {
    if let Some(e) = erreur_du_script(l) {
        return Err(e);
    }
    let c: Vec<&str> = l.splitn(4, '\t').collect();
    if c.len() != 4 || c[0] != "valeur" || entier(c[1])? != id {
        return inattendu();
    }
    Ok(ValeurLue { id, actif: booleen(c[2])?, valeur: c[3].trim().to_string() })
}

/// Découpe ce qui arrive en lignes, plafonnées (une ligne, une réponse) ; un UTF-8 abîmé ne casse rien (remplacé).
#[derive(Default)]
pub struct Lecteur {
    tampon: Vec<u8>,
    total: usize,
}

impl Lecteur {
    /// Une nouvelle réponse commence : son plafond repart de zéro. Des octets restés d'avant = un canal désaligné.
    pub fn nouvelle_reponse(&mut self) -> R<()> {
        self.total = 0;
        if self.tampon.is_empty() { Ok(()) } else { inattendu() }
    }

    pub fn pousser(&mut self, octets: &[u8]) -> R<()> {
        self.total += octets.len();
        if self.total > REPONSE_MAX {
            return inattendu();
        }
        self.tampon.extend_from_slice(octets);
        Ok(())
    }

    /// La prochaine ligne complète, s'il y en a une.
    pub fn ligne(&mut self) -> R<Option<String>> {
        match self.tampon.iter().position(|o| *o == b'\n') {
            Some(p) if p > LIGNE_MAX => inattendu(),
            Some(p) => {
                let l: Vec<u8> = self.tampon.drain(..=p).collect();
                Ok(Some(String::from_utf8_lossy(&l[..p]).into_owned()))
            }
            None if self.tampon.len() > LIGNE_MAX => inattendu(),
            None => Ok(None),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le client : un transport (le tube, ou un faux en test), des délais bornés, aucun réessai.
// ---------------------------------------------------------------------------------------------------------------

/// Ce qui porte les octets.
pub trait Transport: Send {
    fn ecrire(&mut self, octets: &[u8]) -> std::io::Result<()>;
    /// Ce qui est DÉJÀ arrivé (jamais bloquant) : `Ok(0)` = rien pour l'instant ; une erreur = canal coupé.
    fn lire_dispo(&mut self, tampon: &mut [u8]) -> std::io::Result<usize>;
}

/// Le client du canal. Une panne le CASSE : il n'envoie plus rien (le canal est abandonné pour la partie).
pub struct Client {
    t: Box<dyn Transport>,
    lecteur: Lecteur,
    casse: Option<Panne>,
}

impl Client {
    pub fn nouveau(t: Box<dyn Transport>) -> Client {
        Client { t, lecteur: Lecteur::default(), casse: None }
    }

    /// La panne qui l'a cassé, s'il l'est.
    pub fn casse(&self) -> Option<Panne> {
        self.casse
    }

    fn garder<T>(&mut self, r: R<T>) -> R<T> {
        if let Err(ErreurCanal::Panne(p)) = &r {
            self.casse = Some(*p);
        }
        r
    }

    fn envoyer(&mut self, ligne: &str) -> R<()> {
        if let Some(p) = self.casse {
            return Err(ErreurCanal::Panne(p));
        }
        self.lecteur.nouvelle_reponse()?;
        if ligne.len() > ENVOI_MAX || ligne.contains('\n') {
            return inattendu();
        }
        self.t.ecrire(format!("{ligne}\n").as_bytes()).map_err(|_| ErreurCanal::Panne(Panne::Coupe))
    }

    fn ligne(&mut self, fin: Instant) -> R<String> {
        let mut morceau = [0u8; 8192];
        loop {
            if let Some(l) = self.lecteur.ligne()? {
                return Ok(l);
            }
            if Instant::now() >= fin {
                return Err(ErreurCanal::Panne(Panne::Delai));
            }
            let n = self.t.lire_dispo(&mut morceau).map_err(|_| ErreurCanal::Panne(Panne::Coupe))?;
            if n == 0 {
                std::thread::sleep(Duration::from_millis(5));
            } else {
                self.lecteur.pousser(&morceau[..n])?;
            }
        }
    }

    /// Le premier message : le secret ; attendu en retour : `ok canal`.
    pub fn authentifier(&mut self, secret: &str, delai: Duration) -> R<()> {
        let r = (|| {
            self.envoyer(&format!("secret {secret}"))?;
            let l = self.ligne(Instant::now() + delai)?;
            if let Some(e) = erreur_du_script(&l) {
                // Après un refus du secret, le script ferme le canal : c'est une panne, quoi qu'il réponde.
                return Err(match e {
                    ErreurCanal::Panne(p) => ErreurCanal::Panne(p),
                    ErreurCanal::Refus(_) => ErreurCanal::Panne(Panne::Inattendu),
                });
            }
            if l == "ok canal" { Ok(()) } else { inattendu() }
        })();
        self.garder(r)
    }

    pub fn liste(&mut self, delai: Duration) -> R<Liste> {
        let r = (|| {
            self.envoyer(&Commande::Liste.trame().or_else(|_| inattendu())?)?;
            let fin = Instant::now() + delai;
            let entete = self.ligne(fin)?;
            let (_, _, n, _) = lire_entete_liste(&entete)?;
            let mut lignes = vec![entete];
            for _ in 0..n + 1 {
                lignes.push(self.ligne(fin)?);
            }
            lire_liste(&lignes)
        })();
        self.garder(r)
    }

    pub fn activer(&mut self, id: u32, actif: bool, delai: Duration) -> R<Activation> {
        let r = (|| {
            self.envoyer(&Commande::Activer { id, actif }.trame().or_else(|_| inattendu())?)?;
            let l = self.ligne(Instant::now() + delai)?;
            lire_activation(&l, id)
        })();
        self.garder(r)
    }

    /// Un nombre mal formé est refusé sans rien envoyer (le canal reste bon).
    pub fn valeur(&mut self, id: u32, nombre: &str, delai: Duration) -> R<ValeurLue> {
        let Ok(trame) = (Commande::Valeur { id, nombre: nombre.to_string() }).trame() else { return Err(ErreurCanal::Refus(PAS_UN_NOMBRE)) };
        let r = (|| {
            self.envoyer(&trame)?;
            let l = self.ligne(Instant::now() + delai)?;
            lire_valeur(&l, id)
        })();
        self.garder(r)
    }
}

/// L'accusé du branchement (le VRAI « branché », lot 0.261.0) : Cheat Engine a ouvert LE jeu (`pid_jeu`, jamais 0) et,
/// si Frogtend lui a donné une table, il l'a chargée.
pub fn verifier_accuse(l: &Liste, pid_jeu: u32, table_attendue: bool) -> R<()> {
    if l.pid == 0 || l.pid != pid_jeu {
        return Err(ErreurCanal::Refus(PAS_LE_JEU));
    }
    if table_attendue && !l.table {
        return Err(ErreurCanal::Refus("Cheat Engine n'a pas chargé la table."));
    }
    Ok(())
}

/// Authentifie le client puis relit la liste et vérifie l'accusé.
pub fn accuser(c: &mut Client, canal: &Canal, pid_jeu: u32, table_attendue: bool) -> R<Liste> {
    c.authentifier(canal.secret(), DELAI_SECRET)?;
    let l = c.liste(DELAI_LISTE)?;
    verifier_accuse(&l, pid_jeu, table_attendue)?;
    Ok(l)
}

// ---------------------------------------------------------------------------------------------------------------
// L'arbre : niveaux, parents à allumer d'abord (décision 3 de Seb).
// ---------------------------------------------------------------------------------------------------------------

/// Les ancêtres de `id` à allumer AVANT lui (décision de Seb, 12/12) : les SCRIPTS coupés au-dessus de lui, du plus haut
/// au plus proche. Les groupes et les valeurs au-dessus ne sont jamais touchés (figer un groupe n'allume rien d'utile).
/// `None` : `id` inconnu de la liste.
pub fn parents_a_allumer(entrees: &[EntreeCe], id: u32) -> Option<Vec<u32>> {
    let par_id: std::collections::HashMap<u32, &EntreeCe> = entrees.iter().map(|e| (e.id, e)).collect();
    let mut courant = par_id.get(&id)?.parent;
    let mut a_allumer = Vec::new();
    // Au plus 64 niveaux : une boucle dans les parents (table abîmée) ne bloque jamais.
    for _ in 0..64 {
        let Some(p) = courant.and_then(|p| par_id.get(&p)) else { break };
        if p.sorte == Sorte::Script && !p.actif {
            a_allumer.push(p.id);
        }
        courant = p.parent;
    }
    a_allumer.reverse();
    Some(a_allumer)
}

/// Une entrée telle que le menu la montre.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EntreeVue {
    pub id: u32,
    pub parent: Option<u32>,
    pub sorte: Sorte,
    pub actif: bool,
    /// Une valeur qui se règle (◀ ▶) : un nombre.
    pub numerique: bool,
    pub valeur: Option<String>,
    /// Lot 0.261.1 : la valeur ne se lit pas (« ?? ») : ni ◀ ▶, ni A ; l'écran dit « valeur illisible ».
    pub illisible: bool,
    /// Le nom montré : le français servi par Firehouse si l'entrée CONCORDE (id, description, parent), sinon celui de
    /// Cheat Engine.
    pub nom: String,
    /// Le nom vient de la traduction de Firehouse.
    pub traduit: bool,
    /// Le nombre d'entrées juste sous elle.
    pub enfants: usize,
}

/// Une description comparée sans tenir compte des espaces en trop.
fn tasser(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Les entrées du menu : la liste RELUE dans Cheat Engine (jamais celle de Firehouse), avec les noms français notés
/// pour CETTE table (`servies`, `None` : indisponibles) quand l'entrée concorde par son id, sa description et son
/// parent ; sinon le nom de Cheat Engine.
pub fn entrees_vues(entrees: &[EntreeCe], servies: Option<&[crate::tables_ce::EntreeServie]>) -> Vec<EntreeVue> {
    let par_id: std::collections::HashMap<u32, &crate::tables_ce::EntreeServie> = servies.unwrap_or(&[]).iter().map(|s| (s.id, s)).collect();
    let mut enfants: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for e in entrees {
        if let Some(p) = e.parent {
            *enfants.entry(p).or_default() += 1;
        }
    }
    entrees
        .iter()
        .map(|e| {
            let servie = par_id.get(&e.id).filter(|s| s.parent == e.parent && tasser(&s.description) == tasser(&e.description));
            let fr = servie.and_then(|s| s.description_fr.as_deref()).map(str::trim).filter(|t| !t.is_empty());
            let nom = match (fr, e.description.trim()) {
                (Some(f), _) => f.to_string(),
                (None, "") => format!("Triche n° {}", e.id),
                (None, d) => d.to_string(),
            };
            EntreeVue {
                id: e.id,
                parent: e.parent,
                sorte: e.sorte,
                actif: e.actif,
                numerique: e.numerique(),
                valeur: e.valeur.clone(),
                illisible: e.illisible,
                nom,
                traduit: fr.is_some(),
                enfants: enfants.get(&e.id).copied().unwrap_or(0),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------
// Le canal retenu pour la partie en cours.
// ---------------------------------------------------------------------------------------------------------------

/// La table donnée à Cheat Engine : (cle, revision, sha256) du fichier posé — la clé des noms français notés.
#[derive(Debug, Clone, PartialEq)]
pub struct TableOuverte {
    pub cle: String,
    pub revision: u64,
    pub sha256: String,
}

/// Le canal d'une partie : ce que Frogtend a vérifié au branchement.
pub struct Branche {
    pub numero: u64,
    pub pid_jeu: u32,
    pub table: Option<TableOuverte>,
    /// `None` : abandonné (panne) — `perdu` dit pourquoi.
    pub client: Option<Client>,
    pub perdu: Option<Panne>,
    /// Les noms français ont déjà été cherchés chez Firehouse pour ce branchement (une fois, jamais en boucle).
    pub noms_cherches: bool,
    /// L'id du profil qui a branché : les noms ne se cherchent (et ne se notent) que si ce profil est encore ouvert.
    pub profil: Option<String>,
}

static BRANCHE: Mutex<Option<Branche>> = Mutex::new(None);

/// Retient le canal accusé d'une partie (remplace celui d'une partie précédente).
pub fn retenir(b: Branche) {
    *BRANCHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(b);
}

/// La partie `numero` est finie (ou Cheat Engine se rebranche) : son canal est oublié (le tube se ferme avec le
/// client), et un accusé encore attendu pour elle ne sera plus retenu. Peut attendre une commande en route (au plus son
/// délai) : à appeler hors du fil asynchrone (spawn_blocking).
pub fn oublier(numero: u64) {
    {
        let mut a = ACCUSE.lock().unwrap_or_else(|e| e.into_inner());
        if a.is_some_and(|(n, _)| n == numero) {
            *a = None;
        }
    }
    let mut g = BRANCHE.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref().is_some_and(|b| b.numero == numero) {
        *g = None;
    }
}

/// L'accusé du canal, attendu EN ARRIÈRE-PLAN après le branchement (relecture LANCEMENT, I4 : le branchement rend la
/// main dès le fichier de lancement lu).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Accuse {
    /// Pas encore venu : « Cheat Engine se prépare… ».
    Attendu,
    /// Pas venu à temps (ou refusé) : les triches ne se règlent pas depuis le menu pour cette partie.
    Manque,
}

static ACCUSE: Mutex<Option<(u64, Accuse)>> = Mutex::new(None);

/// L'accusé de la partie `numero` est attendu.
pub fn attendre_accuse(numero: u64) {
    *ACCUSE.lock().unwrap_or_else(|e| e.into_inner()) = Some((numero, Accuse::Attendu));
}

/// L'accusé est venu : le canal est retenu, SEULEMENT s'il était encore attendu pour cette partie (une partie finie ou
/// un nouveau branchement entre-temps : rien n'est retenu, le client est fermé). Rend vrai s'il est retenu.
pub fn accuse_recu(b: Branche) -> bool {
    let mut a = ACCUSE.lock().unwrap_or_else(|e| e.into_inner());
    if *a != Some((b.numero, Accuse::Attendu)) {
        return false;
    }
    *a = None;
    retenir(b);
    true
}

/// L'accusé n'est pas venu : noté pour la partie, s'il était encore attendu.
pub fn accuse_manque(numero: u64) {
    let mut a = ACCUSE.lock().unwrap_or_else(|e| e.into_inner());
    if *a == Some((numero, Accuse::Attendu)) {
        *a = Some((numero, Accuse::Manque));
    }
}

/// Où en est l'accusé de la partie `numero` (`None` : rien d'attendu ni de manqué — retenu, ou jamais branché).
pub fn accuse_de(numero: u64) -> Option<Accuse> {
    ACCUSE.lock().unwrap_or_else(|e| e.into_inner()).filter(|(n, _)| *n == numero).map(|(_, a)| a)
}

/// Un canal est-il retenu pour la partie `numero` ? (Pour les tests.)
#[cfg(test)]
pub fn retenu_pour(numero: u64) -> bool {
    match BRANCHE.try_lock() {
        Ok(g) => g.as_ref().is_some_and(|b| b.numero == numero),
        // Occupé par une commande : il existe.
        Err(std::sync::TryLockError::WouldBlock) => true,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner().as_ref().is_some_and(|b| b.numero == numero),
    }
}

/// Fait `f` avec le canal de la partie `numero`, UNE commande à la fois : un canal occupé est attendu au plus `attente`
/// (0 : un second appui est refusé tout de suite). `Ok(None)` : aucun canal pour cette partie.
pub fn avec<T>(numero: u64, attente: Duration, f: impl FnOnce(&mut Branche) -> T) -> Resultat<Option<T>> {
    let debut = Instant::now();
    let mut g = loop {
        match BRANCHE.try_lock() {
            Ok(g) => break g,
            Err(std::sync::TryLockError::Poisoned(e)) => break e.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => {
                if debut.elapsed() >= attente {
                    return Err(Erreur::Refus(OCCUPE.into()));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    };
    Ok(g.as_mut().filter(|b| b.numero == numero).map(f))
}

// ---------------------------------------------------------------------------------------------------------------
// Lot 0.261.1 : les noms français EN RECHERCHE (tant que la tâche de fond n'a pas fini), et le BILAN des échecs de la
// partie (une table faite pour une autre version du jeu).
// ---------------------------------------------------------------------------------------------------------------

/// La partie dont les noms français sont en cours de recherche chez Firehouse (une à la fois : il n'y a qu'une partie).
static NOMS_EN_COURS: Mutex<Option<u64>> = Mutex::new(None);

/// La recherche des noms de la partie `numero` commence (`true`) ou finit (`false`). Une fin pour une autre partie ne
/// touche à rien.
pub fn noms_recherche(numero: u64, en_cours: bool) {
    let mut g = NOMS_EN_COURS.lock().unwrap_or_else(|e| e.into_inner());
    if en_cours {
        *g = Some(numero);
    } else if *g == Some(numero) {
        *g = None;
    }
}

/// Les noms de la partie `numero` sont-ils encore cherchés ? (Le menu relit tant que c'est vrai.)
pub fn noms_en_recherche(numero: u64) -> bool {
    *NOMS_EN_COURS.lock().unwrap_or_else(|e| e.into_inner()) == Some(numero)
}

/// Une recherche de noms finie, quoi qu'il arrive (retour anticipé, erreur, tâche arrêtée) : le drapeau tombe.
pub struct FinRechercheNoms(pub u64);

impl Drop for FinRechercheNoms {
    fn drop(&mut self) {
        noms_recherche(self.0, false);
    }
}

/// Une valeur illisible n'est comptée qu'après ce nombre de relectures avec ses parents allumés (la première comprise)…
pub const LECTURES_AVANT_ILLISIBLE: u32 = 3;
/// … ET ce temps de jeu depuis la première fois qu'elle a été vue avec ses parents allumés (relecture LANCEMENT I1 :
/// trois relectures se font en une ou deux secondes ; un pointeur ne se résout parfois qu'une fois en jeu). Avant :
/// « pas encore lisible », jamais un échec.
pub const ATTENTE_AVANT_ILLISIBLE: Duration = Duration::from_secs(60);
/// Un script asynchrone resté « en cours » : compté refusé si, passé ce délai, une relecture le montre toujours éteint
/// (relecture LANCEMENT M5 ; plus long que `DELAI_ACTIVER`).
pub const ATTENTE_SCRIPT_EN_ROUTE: Duration = Duration::from_secs(30);
/// Le message d'ensemble dès ce nombre d'échecs…
pub const ECHECS_ALERTE: usize = 3;
/// La phrase en tête de l'écran (la seule à parler de « version du jeu »).
pub const AUTRE_VERSION: &str = "⚠ Ces triches semblent faites pour une autre version du jeu : beaucoup ne marchent pas.";

/// Ce qui a été essayé et ce qui a échoué pendant la partie, par ID d'entrée (des NOMBRES seulement : ni nom, ni
/// description). Pour l'écran (le message d'ensemble) et, plus tard, pour les retours vers Firehouse (besoin 84, pas
/// encore servi : rien n'est envoyé).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Bilan {
    /// Les entrées dont Frogtend a demandé l'allumage (une fois chacune, même appuyée dix fois).
    pub activations_essayees: std::collections::BTreeSet<u32>,
    /// Celles que Cheat Engine a refusées (et pas allumées depuis).
    pub activations_refusees: std::collections::BTreeSet<u32>,
    /// Les scripts asynchrones laissés « en cours » : depuis quand (relecture LANCEMENT M5).
    en_route: std::collections::BTreeMap<u32, Instant>,
    /// Chaque valeur relue avec ses parents allumés : combien de fois, et depuis quand.
    lectures: std::collections::BTreeMap<u32, (u32, Instant)>,
    /// Les valeurs relues assez longtemps avec leurs parents allumés : elles comptent comme « essayées ».
    pub valeurs_essayees: std::collections::BTreeSet<u32>,
    /// Parmi elles, celles qui restent illisibles (« illisible » à l'écran ; les autres illisibles : « pas encore »).
    pub valeurs_illisibles: std::collections::BTreeSet<u32>,
}

/// Les nombres du bilan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Comptes {
    pub essais: usize,
    pub echecs: usize,
}

impl Comptes {
    /// Le message d'ensemble : au moins `ECHECS_ALERTE` échecs, ET au moins la moitié de ce qui a été essayé.
    pub fn autre_version(self) -> bool {
        self.echecs >= ECHECS_ALERTE && self.echecs * 2 >= self.essais
    }
}

impl Bilan {
    pub fn comptes(&self) -> Comptes {
        Comptes {
            essais: self.activations_essayees.len() + self.valeurs_essayees.len(),
            echecs: self.activations_refusees.len() + self.valeurs_illisibles.len(),
        }
    }

    /// Une activation demandée (allumer seulement) : `refusee` si Cheat Engine ne l'a pas allumée (un script encore en
    /// route n'est pas un refus : `noter_en_route`).
    pub fn noter_activation(&mut self, id: u32, refusee: bool) {
        self.en_route.remove(&id);
        self.activations_essayees.insert(id);
        if refusee {
            self.activations_refusees.insert(id);
        } else {
            self.activations_refusees.remove(&id);
        }
    }

    /// Un script asynchrone demandé, encore « en cours » à la réponse : la suite se lit aux relectures (`noter_liste`).
    pub fn noter_en_route(&mut self, id: u32, maintenant: Instant) {
        self.en_route.entry(id).or_insert(maintenant);
    }

    /// Une liste relue par le menu (`maintenant` : l'heure de la relecture, injectée pour les tests) :
    /// - chaque VALEUR dont aucun script au-dessus n'est coupé est relue une fois de plus ; après
    ///   `LECTURES_AVANT_ILLISIBLE` relectures ET `ATTENTE_AVANT_ILLISIBLE` depuis la première, elle compte, illisible ou
    ///   non (une valeur redevenue lisible sort des échecs) ; un parent coupé remet son compte à zéro ;
    /// - un script laissé « en cours » : allumé, il a marché ; toujours éteint après `ATTENTE_SCRIPT_EN_ROUTE`, refusé ;
    /// - une entrée allumée hors de Frogtend sort des refus.
    pub fn noter_liste(&mut self, entrees: &[EntreeCe], maintenant: Instant) {
        for e in entrees {
            if e.actif {
                self.activations_refusees.remove(&e.id);
            }
            if let Some(depuis) = self.en_route.get(&e.id).copied() {
                if e.actif {
                    self.noter_activation(e.id, false);
                } else if maintenant.saturating_duration_since(depuis) >= ATTENTE_SCRIPT_EN_ROUTE {
                    self.noter_activation(e.id, true);
                }
            }
            if e.sorte != Sorte::Valeur {
                continue;
            }
            let parents_allumes = parents_a_allumer(entrees, e.id).is_some_and(|p| p.is_empty());
            if !parents_allumes {
                self.lectures.remove(&e.id);
                continue;
            }
            let (n, depuis) = self.lectures.entry(e.id).or_insert((0, maintenant));
            *n = (*n + 1).min(LECTURES_AVANT_ILLISIBLE);
            if *n >= LECTURES_AVANT_ILLISIBLE && maintenant.saturating_duration_since(*depuis) >= ATTENTE_AVANT_ILLISIBLE {
                self.valeurs_essayees.insert(e.id);
                if e.illisible {
                    self.valeurs_illisibles.insert(e.id);
                } else {
                    self.valeurs_illisibles.remove(&e.id);
                }
            }
        }
    }
}

/// Le bilan de LA partie en cours et de SA table : (numéro de partie, sha256 de la table ouverte — vide : aucune),
/// gardé à côté du canal (relecture LANCEMENT M4 : une autre table, rouverte pendant la partie, repart de zéro ; un
/// Cheat Engine rebranché avec la même table garde le bilan).
static BILAN: Mutex<Option<((u64, String), Bilan)>> = Mutex::new(None);

/// Fait `f` avec le bilan de la partie `numero` pour la table `sha256` (remis à zéro si c'était un autre).
pub fn avec_bilan<T>(numero: u64, sha256: &str, f: impl FnOnce(&mut Bilan) -> T) -> T {
    let mut g = BILAN.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref().is_none_or(|((n, s), _)| *n != numero || s != sha256) {
        *g = Some(((numero, sha256.to_string()), Bilan::default()));
    }
    let (_, b) = g.as_mut().expect("posé juste au-dessus");
    f(b)
}

/// Le bilan de la partie `numero`, quelle que soit sa table (Cheat Engine fermé : la table n'est plus connue) ; vide
/// pour une autre partie. Une copie : rien n'est remis à zéro.
pub fn bilan_courant(numero: u64) -> Bilan {
    let g = BILAN.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().filter(|((n, _), _)| *n == numero).map(|(_, b)| b.clone()).unwrap_or_default()
}

/// La clé de table d'un branchement pour le bilan (vide : aucune table donnée à Cheat Engine).
pub fn cle_bilan(t: Option<&TableOuverte>) -> String {
    t.map(|t| t.sha256.clone()).unwrap_or_default()
}

/// Les triches allumées entre deux lectures, en dehors de l'entrée demandée et des parents allumés exprès.
pub fn autres_allumees(avant: &[EntreeCe], apres: &[EntreeCe], id: u32, allumes: &[u32]) -> usize {
    let deja: std::collections::HashSet<u32> = avant.iter().filter(|e| e.actif).map(|e| e.id).collect();
    apres.iter().filter(|e| e.actif && e.sorte != Sorte::Groupe && e.id != id && !allumes.contains(&e.id) && !deja.contains(&e.id)).count()
}

impl Branche {
    /// Abandonne le canal après une panne (jamais de réessai : la personne est prévenue).
    pub fn abandonner(&mut self, p: Panne) {
        self.client = None;
        self.perdu = Some(p);
    }

    /// Le client, ou la panne qui l'a fait abandonner.
    fn client(&mut self) -> R<&mut Client> {
        let perdu = self.perdu.unwrap_or(Panne::Coupe);
        self.client.as_mut().ok_or(ErreurCanal::Panne(perdu))
    }

    /// Après chaque échange : un client cassé est abandonné.
    fn suivre<T>(&mut self, r: R<T>) -> R<T> {
        if let Some(p) = self.client.as_ref().and_then(Client::casse) {
            self.abandonner(p);
        }
        r
    }

    /// Relit la liste ET vérifie que Cheat Engine est toujours attaché au jeu.
    pub fn liste(&mut self) -> R<Liste> {
        let r = self.client().and_then(|c| c.liste(DELAI_LISTE));
        let l = self.suivre(r)?;
        verifier_accuse(&l, self.pid_jeu, false)?;
        Ok(l)
    }

    /// Active (ou coupe) l'entrée `id`, relue par son ID. Pour l'allumer : ses scripts parents coupés d'abord, du plus
    /// haut au plus proche (décision 3 de Seb) — si l'un ne s'allume pas (Active relu faux), l'entrée n'est PAS activée.
    /// Rend l'activation de l'entrée, les parents allumés et le nombre d'AUTRES triches allumées avec eux (un parent
    /// marqué moActivateChildrenAsWell allume ses enfants : la liste est relue après l'action pour le dire).
    pub fn activer(&mut self, id: u32, actif: bool) -> R<(Activation, Vec<u32>, usize)> {
        let l = self.liste()?;
        let Some(parents) = parents_a_allumer(&l.entrees, id) else { return Err(ErreurCanal::Refus(INCONNUE)) };
        let mut allumes = Vec::new();
        if actif {
            for p in parents {
                let r = self.client().and_then(|c| c.activer(p, true, DELAI_ACTIVER));
                let a = self.suivre(r)?;
                if !a.actif {
                    // Le parent ne s'allume pas (ou démarre encore : script asynchrone) : l'entrée reste coupée.
                    // Lot 0.261.1 : toujours « parent » (l'entrée n'a pas été essayée : c'est le parent qui a échoué,
                    // dit par son nom à l'écran) ; le parent est rendu pour être compté, lui, comme refusé.
                    let (raison, echoue) = if a.en_cours { ("parent_en_route", None) } else { ("parent", Some(p)) };
                    return Ok((Activation { id, actif: false, en_cours: false, raison: Some(raison.into()), parent_echoue: echoue }, allumes, 0));
                }
                allumes.push(p);
            }
            // Lot 0.261.1 : une VALEUR illisible (« ?? ») n'est jamais figée. Ses parents coupés ont été allumés d'abord
            // (décision 3 de Seb : c'est le cas habituel, la valeur ne se lit qu'une fois son script allumé) ; relue
            // après eux, encore illisible : rien n'est figé, et c'est dit « pas encore lisible » (pas un échec).
            let cible = l.entrees.iter().find(|e| e.id == id);
            if cible.is_some_and(|e| e.sorte == Sorte::Valeur) {
                let encore = if allumes.is_empty() {
                    cible.is_some_and(|e| e.illisible)
                } else {
                    let relue = self.liste()?;
                    relue.entrees.iter().find(|e| e.id == id).is_none_or(|e| e.illisible)
                };
                if encore {
                    return Ok((Activation { id, actif: false, en_cours: false, raison: Some("illisible".into()), parent_echoue: None }, allumes, 0));
                }
            }
        }
        let r = self.client().and_then(|c| c.activer(id, actif, DELAI_ACTIVER));
        let a = self.suivre(r)?;
        let autres = if actif && a.actif { self.liste().map(|apres| autres_allumees(&l.entrees, &apres.entrees, id, &allumes)).unwrap_or(0) } else { 0 };
        Ok((a, allumes, autres))
    }

    /// Règle la valeur (un nombre) de l'entrée `id`.
    pub fn valeur(&mut self, id: u32, nombre: &str) -> R<ValeurLue> {
        let r = self.client().and_then(|c| c.valeur(id, nombre, DELAI_VALEUR));
        self.suivre(r)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le tube nommé de Windows.
// ---------------------------------------------------------------------------------------------------------------

/// Le tube ouvert côté client.
#[cfg(windows)]
pub struct Tube {
    f: std::fs::File,
}

/// Le canal n'est pas (encore) là.
pub const SANS_CANAL: &str = "Cheat Engine n'a pas ouvert son canal : Frogtend ne peut pas régler ses triches d'ici.";

#[cfg(windows)]
impl Tube {
    /// Ouvre le tube du canal, en attendant au plus `attente` qu'il apparaisse (Cheat Engine démarre) et tant que
    /// `vivant()` (Cheat Engine n'est pas fermé) — une ATTENTE bornée, pas un réessai de commande. Puis le PID du
    /// SERVEUR du tube doit être `autorise` (un processus du job de Cheat Engine lancé pour la partie) : sinon refusé.
    pub fn ouvrir(canal: &Canal, autorise: &dyn Fn(u32) -> bool, vivant: &dyn Fn() -> bool, attente: Duration) -> Resultat<Tube> {
        use std::os::windows::fs::OpenOptionsExt;
        use std::os::windows::io::AsRawHandle;
        // SECURITY_IDENTIFICATION (0x0001_0000) : le serveur ne peut jamais agir sous l'identité de Frogtend.
        const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;
        const FICHIER_ABSENT: i32 = 2;
        const TUBE_OCCUPE: i32 = 231;
        let chemin = canal.chemin();
        let debut = Instant::now();
        let f = loop {
            match std::fs::OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION).open(&chemin) {
                Ok(f) => break f,
                Err(e) if matches!(e.raw_os_error(), Some(FICHIER_ABSENT | TUBE_OCCUPE)) && debut.elapsed() < attente && vivant() => {
                    std::thread::sleep(Duration::from_millis(200));
                }
                Err(_) => return Err(Erreur::Refus(SANS_CANAL.into())),
            }
        };
        let mut pid = 0u32;
        let h = windows::Win32::Foundation::HANDLE(f.as_raw_handle());
        // SAFETY: le handle du tube vient d'être ouvert et vit avec `f` ; `pid` est une variable locale.
        let lu = unsafe { windows::Win32::System::Pipes::GetNamedPipeServerProcessId(h, &mut pid) };
        if lu.is_err() || pid == 0 || !autorise(pid) {
            return Err(Erreur::Refus(HORS_JOB.into()));
        }
        Ok(Tube { f })
    }
}

#[cfg(windows)]
impl Transport for Tube {
    fn ecrire(&mut self, octets: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        self.f.write_all(octets)?;
        self.f.flush()
    }

    fn lire_dispo(&mut self, tampon: &mut [u8]) -> std::io::Result<usize> {
        use std::io::Read;
        use std::os::windows::io::AsRawHandle;
        let mut dispo = 0u32;
        let h = windows::Win32::Foundation::HANDLE(self.f.as_raw_handle());
        // SAFETY: lecture SANS rien retirer (pas de tampon), sur le handle gardé ; seul le nombre d'octets est écrit.
        unsafe { windows::Win32::System::Pipes::PeekNamedPipe(h, None, 0, None, Some(&mut dispo), None) }.map_err(std::io::Error::other)?;
        if dispo == 0 {
            return Ok(0);
        }
        let n = (dispo as usize).min(tampon.len());
        // Jamais bloquant : ces octets sont déjà arrivés.
        self.f.read(&mut tampon[..n])
    }
}

/// Ouvre le canal et vérifie l'accusé : rend le client prêt et la liste relue.
#[cfg(windows)]
pub fn brancher(canal: &Canal, autorise: &dyn Fn(u32) -> bool, vivant: &dyn Fn() -> bool, pid_jeu: u32, table_attendue: bool, attente: Duration) -> Resultat<(Client, Liste)> {
    let tube = Tube::ouvrir(canal, autorise, vivant, attente)?;
    let mut c = Client::nouveau(Box::new(tube));
    let l = accuser(&mut c, canal, pid_jeu, table_attendue)?;
    Ok((c, l))
}

#[cfg(not(windows))]
pub fn brancher(_canal: &Canal, _autorise: &dyn Fn(u32) -> bool, _vivant: &dyn Fn() -> bool, _pid_jeu: u32, _table_attendue: bool, _attente: Duration) -> Resultat<(Client, Liste)> {
    Err(Erreur::Refus(SANS_CANAL.into()))
}

/// Le verrou des tests qui touchent aux états communs du canal (canal retenu, noms en recherche, bilan) : partagé avec
/// les tests du menu (`commandes::tables_ce_menu`).
#[cfg(test)]
pub(crate) static SEUL_ESSAIS: Mutex<()> = Mutex::new(());

/// Un client sur un faux transport en mémoire : chaque morceau arrive à son tour (tests du menu, sans tube).
#[cfg(test)]
pub(crate) fn client_memoire(morceaux: &[&[u8]]) -> Client {
    struct EnMemoire(std::collections::VecDeque<Vec<u8>>);
    impl Transport for EnMemoire {
        fn ecrire(&mut self, _: &[u8]) -> std::io::Result<()> {
            Ok(())
        }
        fn lire_dispo(&mut self, t: &mut [u8]) -> std::io::Result<usize> {
            Ok(self.0.pop_front().map(|m| {
                t[..m.len()].copy_from_slice(&m);
                m.len()
            }).unwrap_or(0))
        }
    }
    Client::nouveau(Box::new(EnMemoire(morceaux.iter().map(|m| m.to_vec()).collect())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables_ce::EntreeServie;

    fn e(id: u32, parent: Option<u32>, sorte: Sorte, actif: bool, desc: &str) -> EntreeCe {
        EntreeCe {
            id,
            parent,
            sorte,
            actif,
            type_variable: if sorte == Sorte::Script { "vtAutoAssembler".into() } else { "vtDword".into() },
            active_enfants: false,
            coupe_enfants: false,
            cache_enfants: false,
            hexa: false,
            valeur: (sorte == Sorte::Valeur).then(|| "100".into()),
            illisible: false,
            description: desc.into(),
        }
    }

    #[test]
    fn un_canal_est_tire_au_hasard_et_ne_s_affiche_jamais() {
        let a = Canal::nouveau();
        let b = Canal::nouveau();
        assert!(nom_sur(a.nom()) && secret_sur(a.secret()) && a.secret().len() == 64);
        assert_ne!(a.nom(), b.nom());
        assert_ne!(a.secret(), b.secret());
        assert!(a.chemin().starts_with(r"\\.\pipe\frogtend-ce-"));
        let vu = format!("{a:?}");
        assert!(!vu.contains(a.secret()) && !vu.contains(a.nom()), "{vu}");
        for mauvais in ["", "frogtend-ce-", "frogtend-ce-zz000000000000000000000000000000", "autre-00000000000000000000000000000000", r"frogtend-ce-..\x"] {
            assert!(!nom_sur(mauvais), "{mauvais}");
        }
        assert!(!secret_sur("abc") && !secret_sur(&"g".repeat(40)) && secret_sur(&"a".repeat(32)));
        assert!(Canal::depuis("x", "y").is_none());
    }

    #[test]
    fn les_commandes_sont_fermees_et_les_nombres_verifies() {
        assert_eq!(Commande::Liste.trame().unwrap(), "liste");
        assert_eq!(Commande::Activer { id: 202, actif: true }.trame().unwrap(), "activer 202 1");
        assert_eq!(Commande::Activer { id: 7, actif: false }.trame().unwrap(), "activer 7 0");
        assert_eq!(Commande::Valeur { id: 187, nombre: "-12.5".into() }.trame().unwrap(), "valeur 187 -12.5");
        for bon in ["0", "100", "-1", "3.141592", "999999999999999"] {
            assert!(nombre_sur(bon), "{bon}");
        }
        for mauvais in ["", "-", "1.", ".5", "1e5", "0x10", "1 2", "1.1234567", "1234567890123456", "nan", "1;os.exit()", "+1"] {
            assert!(!nombre_sur(mauvais), "{mauvais}");
            assert!(Commande::Valeur { id: 1, nombre: mauvais.into() }.trame().is_err(), "{mauvais}");
        }
    }

    fn lignes(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn une_liste_se_lit_avec_ses_entrees_et_ses_options() {
        let l = lire_liste(&lignes(&[
            "liste\t4242\t1\t3\t0",
            "e\t186\t\ts\t0\tvtAutoAssembler\tad\t\tbase Pointer",
            "e\t187\t260\tv\t1\tvtSingle\t\t 98.5 \tHealth",
            "e\t260\t186\tg\t0\t\th\t\tStates\twith\ttabs",
            "fin",
        ]))
        .unwrap();
        assert_eq!((l.pid, l.table, l.tronquee, l.entrees.len()), (4242, true, false, 3));
        let s = &l.entrees[0];
        assert!(s.sorte == Sorte::Script && s.parent.is_none() && s.active_enfants && s.coupe_enfants && !s.cache_enfants && s.valeur.is_none());
        let v = &l.entrees[1];
        assert!(v.sorte == Sorte::Valeur && v.actif && v.numerique() && v.valeur.as_deref() == Some("98.5") && v.parent == Some(260));
        // La description est le DERNIER champ : une tabulation restée dedans ne décale rien.
        assert_eq!(l.entrees[2].description, "States\twith\ttabs");
        assert!(l.entrees[2].cache_enfants && !l.entrees[2].numerique());
        assert!(!numerique("vtString") && !numerique("vtByteArray") && !numerique("vtCustom") && numerique("vtQword"));
    }

    #[test]
    fn une_reponse_tronquee_ou_mal_formee_est_une_panne() {
        let bonne = ["liste\t1\t0\t1\t0", "e\t1\t\tv\t0\tvtDword\t\t5\tx", "fin"];
        assert!(lire_liste(&lignes(&bonne)).is_ok());
        // Tronquée : il manque « fin », ou une entrée.
        assert_eq!(lire_liste(&lignes(&bonne[..2])), Err(ErreurCanal::Panne(Panne::Inattendu)));
        assert!(lire_liste(&lignes(&["liste\t1\t0\t2\t0", "e\t1\t\tv\t0\tvtDword\t\t5\tx", "fin"])).is_err());
        // Un même ID deux fois (tout passe par l'ID) : refusé.
        assert!(lire_liste(&lignes(&["liste\t1\t0\t2\t0", "e\t1\t\tv\t0\tvtDword\t\t5\tx", "e\t1\t\tv\t0\tvtDword\t\t5\ty", "fin"])).is_err());
        for mauvaise in [
            "e\t-1\t\tv\t0\tvtDword\t\t5\tx",
            "e\t1\tabc\tv\t0\tvtDword\t\t5\tx",
            "e\t1\t\tz\t0\tvtDword\t\t5\tx",
            "e\t1\t\tv\t2\tvtDword\t\t5\tx",
            "e\t1\t\tv\t0\tvtDword\tq\t5\tx",
            "e\t1\t\tv\t0\tvtDword",
            "x\t1\t\tv\t0\tvtDword\t\t5\tx",
            "e\t99999999999\t\tv\t0\tvtDword\t\t5\tx",
        ] {
            assert!(lire_entree(mauvaise).is_err(), "{mauvaise}");
        }
        assert!(lire_entete_liste(&format!("liste\t1\t0\t{}\t0", ENTREES_MAX + 1)).is_err(), "plafond des entrées");
        assert!(lire_entete_liste("liste\t1\t0\t1").is_err());
        assert_eq!(lire_entete_liste("err interne"), Err(ErreurCanal::Refus(INTERNE)));
    }

    #[test]
    fn les_reponses_d_activation_et_de_valeur_disent_l_etat_relu() {
        assert_eq!(lire_activation("activer\t202\t1\t0\t", 202).unwrap(), Activation { id: 202, actif: true, en_cours: false, raison: None, parent_echoue: None });
        let a = lire_activation("activer\t202\t0\t0\tafAOBNotFound", 202).unwrap();
        assert!(!a.actif && a.raison.as_deref() == Some("afAOBNotFound"));
        assert!(lire_activation("activer\t203\t1\t0\t", 202).is_err(), "une réponse pour un autre ID");
        assert_eq!(lire_activation("err inconnu", 202), Err(ErreurCanal::Refus(INCONNUE)));
        assert_eq!(lire_valeur("valeur\t187\t1\t105", 187).unwrap(), ValeurLue { id: 187, actif: true, valeur: "105".into() });
        assert_eq!(lire_valeur("err type", 187), Err(ErreurCanal::Refus(PAS_UN_NOMBRE)));
        assert_eq!(erreur_du_script("err secret"), Some(ErreurCanal::Panne(Panne::Secret)));
        assert_eq!(erreur_du_script("err ???"), Some(ErreurCanal::Refus(INTERNE)));
        assert_eq!(erreur_du_script("err illisible"), Some(ErreurCanal::Refus(ILLISIBLE)));
        assert_eq!(raison_en_mots(Some("illisible"), true), "pas encore lisible");
        assert_eq!(erreur_du_script("liste"), None);
        // Lot 0.261.1 : une seule triche refusée ne parle jamais de « version du jeu » (seul le message d'ensemble le dit).
        assert_eq!(raison_en_mots(Some("afAOBNotFound"), true), "Cheat Engine l'a refusée : essaie une autre triche");
        assert_eq!(raison_en_mots(Some("7"), true), "Cheat Engine l'a refusée : essaie une autre triche", "une raison en nombre");
        assert_eq!(raison_en_mots(None, true), "Cheat Engine l'a refusée : essaie une autre triche");
        for r in [None, Some("afAOBNotFound"), Some("parent"), Some("afInaccessible"), Some("parent_en_route")] {
            assert!(!raison_en_mots(r, true).contains("version"), "{r:?}");
        }
        assert!(raison_en_mots(Some("parent"), true).contains("au-dessus"));
        assert!(raison_en_mots(Some("afInaccessible"), true).contains("lire le jeu"));
        assert_eq!(raison_en_mots(Some("afAOBNotFound"), false), "elle ne s'est pas coupée");
        assert!(raison_en_mots(None, true).chars().count() <= 60, "court");
    }

    #[test]
    fn le_lecteur_plafonne_les_lignes_et_supporte_un_utf8_abime() {
        let mut l = Lecteur::default();
        l.nouvelle_reponse().unwrap();
        l.pousser(b"ok ca").unwrap();
        assert_eq!(l.ligne().unwrap(), None);
        l.pousser(b"nal\nvaleur\t1\t0\t").unwrap();
        assert_eq!(l.ligne().unwrap().as_deref(), Some("ok canal"));
        assert_eq!(l.ligne().unwrap(), None);
        // Un UTF-8 abîmé (coupé au milieu d'un « é ») : remplacé, jamais une panne.
        l.pousser(b"\xC3\n").unwrap();
        assert_eq!(l.ligne().unwrap().as_deref(), Some("valeur\t1\t0\t\u{FFFD}"));
        // Une ligne trop longue, avec ou sans fin.
        let mut l = Lecteur::default();
        l.pousser(&vec![b'a'; LIGNE_MAX + 1]).unwrap();
        assert!(l.ligne().is_err());
        let mut l = Lecteur::default();
        let mut longue = vec![b'a'; LIGNE_MAX + 5];
        longue.push(b'\n');
        l.pousser(&longue).unwrap();
        assert!(l.ligne().is_err());
        // Une réponse trop grosse.
        let mut l = Lecteur::default();
        let mut trop = Ok(());
        for _ in 0..(REPONSE_MAX / 1000 + 2) {
            trop = l.pousser(&[b'\n'; 1000]);
            while let Ok(Some(_)) = l.ligne() {}
            if trop.is_err() {
                break;
            }
        }
        assert!(trop.is_err());
        // Des octets restés d'une réponse précédente : le canal est désaligné.
        let mut l = Lecteur::default();
        l.pousser(b"reste").unwrap();
        assert!(l.nouvelle_reponse().is_err());
    }

    /// Un faux transport en mémoire : ce que le « serveur » a préparé arrive par morceaux.
    struct Memoire {
        a_recevoir: std::sync::Arc<Mutex<std::collections::VecDeque<Vec<u8>>>>,
        envoye: std::sync::Arc<Mutex<Vec<u8>>>,
        coupe: bool,
    }

    impl Transport for Memoire {
        /// `coupe` : une fois tout reçu, la lecture échoue (tube fermé de l'autre côté).
        fn ecrire(&mut self, o: &[u8]) -> std::io::Result<()> {
            self.envoye.lock().unwrap().extend_from_slice(o);
            Ok(())
        }
        fn lire_dispo(&mut self, t: &mut [u8]) -> std::io::Result<usize> {
            match self.a_recevoir.lock().unwrap().pop_front() {
                Some(m) => {
                    t[..m.len()].copy_from_slice(&m);
                    Ok(m.len())
                }
                None if self.coupe => Err(std::io::Error::other("coupé")),
                None => Ok(0),
            }
        }
    }

    fn memoire(morceaux: &[&[u8]], coupe: bool) -> (Client, std::sync::Arc<Mutex<Vec<u8>>>) {
        let envoye = std::sync::Arc::new(Mutex::new(Vec::new()));
        let a = std::sync::Arc::new(Mutex::new(morceaux.iter().map(|m| m.to_vec()).collect()));
        (Client::nouveau(Box::new(Memoire { a_recevoir: a, envoye: envoye.clone(), coupe })), envoye)
    }

    #[test]
    fn le_client_envoie_le_secret_d_abord_et_casse_sur_une_panne() {
        let canal = Canal::nouveau();
        let (mut c, envoye) = memoire(&[b"ok canal\n", b"liste\t42\t1\t1\t0\ne\t1\t\ts\t0\tvtAutoAssembler\t\t\tGod", b" mode\nfin\n"], false);
        let l = accuser(&mut c, &canal, 42, true).unwrap();
        assert_eq!(l.entrees[0].description, "God mode");
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), format!("secret {}\nliste\n", canal.secret()));
        // Rien ne répond : délai borné, le client est cassé et n'envoie plus rien.
        let debut = Instant::now();
        assert_eq!(c.activer(1, true, Duration::from_millis(200)).unwrap_err(), ErreurCanal::Panne(Panne::Delai));
        assert!(debut.elapsed() < Duration::from_secs(3));
        assert_eq!(c.casse(), Some(Panne::Delai));
        assert_eq!(c.liste(Duration::from_secs(1)).unwrap_err(), ErreurCanal::Panne(Panne::Delai));
        // Secret refusé : une panne.
        let (mut c, _) = memoire(&[b"err secret\n"], false);
        assert_eq!(c.authentifier(canal.secret(), Duration::from_secs(1)), Err(ErreurCanal::Panne(Panne::Secret)));
        // Coupure brutale au milieu d'une réponse.
        let (mut c, _) = memoire(&[b"liste\t42\t1\t2\t0\ne\t1\t\ts\t0\tvt\t\t\tx\n"], true);
        assert_eq!(c.liste(Duration::from_secs(1)).unwrap_err(), ErreurCanal::Panne(Panne::Coupe));
        // Un refus propre (ID inconnu) ne casse pas le canal.
        let (mut c, _) = memoire(&[b"err inconnu\n", b"activer\t5\t1\t0\t\n"], false);
        assert_eq!(c.activer(9, true, Duration::from_secs(1)).unwrap_err(), ErreurCanal::Refus(INCONNUE));
        assert_eq!(c.casse(), None);
        assert!(c.activer(5, true, Duration::from_secs(1)).unwrap().actif);
        // Un nombre mal formé : rien n'est envoyé.
        let (mut c, envoye) = memoire(&[], false);
        assert_eq!(c.valeur(5, "1;x", Duration::from_secs(1)).unwrap_err(), ErreurCanal::Refus(PAS_UN_NOMBRE));
        assert!(envoye.lock().unwrap().is_empty() && c.casse().is_none());
    }

    #[test]
    fn l_accuse_exige_le_pid_du_jeu_et_la_table() {
        let l = Liste { pid: 42, table: true, tronquee: false, entrees: vec![] };
        assert!(verifier_accuse(&l, 42, true).is_ok());
        assert_eq!(verifier_accuse(&l, 43, true), Err(ErreurCanal::Refus(PAS_LE_JEU)));
        assert!(verifier_accuse(&Liste { pid: 0, ..l.clone() }, 0, false).is_err(), "aucun processus ouvert");
        assert!(verifier_accuse(&Liste { table: false, ..l.clone() }, 42, true).is_err());
        assert!(verifier_accuse(&Liste { table: false, ..l }, 42, false).is_ok());
    }

    #[test]
    fn les_scripts_parents_coupes_s_allument_d_abord_du_plus_haut() {
        let l = vec![
            e(1, None, Sorte::Script, false, "Base"),
            e(2, Some(1), Sorte::Groupe, false, "Joueur"),
            e(3, Some(2), Sorte::Script, false, "Compétences"),
            e(4, Some(3), Sorte::Valeur, false, "Force"),
            e(5, None, Sorte::Script, true, "Allumé"),
            e(6, Some(5), Sorte::Script, false, "Sous allumé"),
        ];
        assert_eq!(parents_a_allumer(&l, 4), Some(vec![1, 3]), "du plus haut au plus proche, le groupe n'est pas touché");
        assert_eq!(parents_a_allumer(&l, 6), Some(vec![]), "parent déjà allumé");
        assert_eq!(parents_a_allumer(&l, 1), Some(vec![]));
        assert_eq!(parents_a_allumer(&l, 99), None);
        // Une boucle de parents (table abîmée) ne bloque jamais.
        let boucle = vec![e(1, Some(2), Sorte::Script, false, "a"), e(2, Some(1), Sorte::Script, false, "b")];
        assert!(parents_a_allumer(&boucle, 1).unwrap().len() <= 64);
    }

    fn servie(id: u32, parent: Option<u32>, desc: &str, fr: Option<&str>) -> EntreeServie {
        EntreeServie { id, parent, description: desc.into(), description_fr: fr.map(String::from) }
    }

    #[test]
    fn un_nom_francais_n_est_montre_que_si_l_entree_concorde() {
        let l = vec![
            e(186, None, Sorte::Script, false, "base Pointer"),
            e(202, Some(186), Sorte::Script, false, "god  mode"),
            e(260, Some(186), Sorte::Valeur, false, "States"),
            e(187, Some(260), Sorte::Valeur, true, "Health"),
            e(9, None, Sorte::Script, false, ""),
        ];
        let s = vec![
            servie(186, None, "base Pointer", Some("Pointeur de base")),
            servie(202, Some(186), "god mode", Some("Invincible")),
            servie(260, Some(186), "Stats", Some("États")),     // description différente
            servie(187, None, "Health", Some("Santé")),         // parent différent
        ];
        let v = entrees_vues(&l, Some(&s));
        let noms: Vec<(&str, bool)> = v.iter().map(|x| (x.nom.as_str(), x.traduit)).collect();
        assert_eq!(noms, vec![("Pointeur de base", true), ("Invincible", true), ("States", false), ("Health", false), ("Triche n° 9", false)]);
        assert_eq!((v[0].enfants, v[2].enfants, v[3].enfants), (2, 1, 0));
        assert!(v[3].numerique && !v[0].numerique);
        // Sans noms notés : ceux de Cheat Engine, partout.
        assert!(entrees_vues(&l, None).iter().all(|x| !x.traduit));
        // Une traduction vide : la description servie (identique à celle de Cheat Engine).
        let v = entrees_vues(&l[..1], Some(&[servie(186, None, "base Pointer", Some("  "))]));
        assert_eq!((v[0].nom.as_str(), v[0].traduit), ("base Pointer", false));
    }

    #[test]
    fn le_canal_retenu_ne_sert_qu_une_commande_a_la_fois_et_seulement_a_sa_partie() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let n = 8_000_001;
        let (c, _) = memoire(&[b"liste\t42\t1\t1\t0\ne\t1\t\ts\t0\tvtAutoAssembler\t\t\tx\nfin\n"], true);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        assert!(retenu_pour(n) && !retenu_pour(n + 1));
        assert!(avec(n + 1, Duration::ZERO, |_| ()).unwrap().is_none(), "une autre partie : aucun canal");
        // Pendant une commande, un second appui est refusé tout de suite.
        let (pret_tx, pret_rx) = std::sync::mpsc::channel();
        let (fin_tx, fin_rx) = std::sync::mpsc::channel::<()>();
        let fil = std::thread::spawn(move || {
            avec(n, Duration::ZERO, |_| {
                pret_tx.send(()).unwrap();
                let _ = fin_rx.recv_timeout(Duration::from_secs(10));
            })
            .unwrap();
        });
        pret_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(matches!(avec(n, Duration::ZERO, |_| ()), Err(Erreur::Refus(m)) if m == OCCUPE));
        fin_tx.send(()).unwrap();
        fil.join().unwrap();
        let l = avec(n, Duration::from_secs(1), |b| b.liste()).unwrap().unwrap().unwrap();
        assert_eq!(l.entrees.len(), 1);
        // Le tube se coupe : panne, le canal est abandonné et le dit à chaque essai (jamais de réessai).
        assert_eq!(avec(n, Duration::ZERO, |b| b.liste()).unwrap().unwrap().unwrap_err(), ErreurCanal::Panne(Panne::Coupe));
        assert!(avec(n, Duration::ZERO, |b| b.client.is_none() && b.perdu == Some(Panne::Coupe)).unwrap().unwrap());
        assert_eq!(avec(n, Duration::ZERO, |b| b.activer(1, true)).unwrap().unwrap().unwrap_err(), ErreurCanal::Panne(Panne::Coupe));
        oublier(n + 1);
        assert!(retenu_pour(n));
        oublier(n);
        assert!(!retenu_pour(n));
    }

    /// Relecture LANCEMENT (I4) : l'accusé attendu en arrière-plan n'est retenu que pour SA partie, encore attendue ;
    /// une partie oubliée entre-temps (finie, ou rebranchée) ne retient rien.
    #[test]
    fn l_accuse_en_arriere_plan_n_est_retenu_que_s_il_est_encore_attendu() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let n = 8_000_201;
        let branche = |numero| {
            let (c, _) = memoire(&[], false);
            Branche { numero, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None }
        };
        assert_eq!(accuse_de(n), None);
        attendre_accuse(n);
        assert_eq!(accuse_de(n), Some(Accuse::Attendu));
        assert_eq!(accuse_de(n + 1), None);
        assert!(!accuse_recu(branche(n + 1)), "une autre partie");
        assert!(accuse_recu(branche(n)));
        assert!(retenu_pour(n) && accuse_de(n).is_none());
        assert!(!accuse_recu(branche(n)), "une seule fois");
        // Manqué : dit pour la partie ; un accusé tardif n'est plus retenu.
        oublier(n);
        attendre_accuse(n);
        accuse_manque(n);
        assert_eq!(accuse_de(n), Some(Accuse::Manque));
        assert!(!accuse_recu(branche(n)) && !retenu_pour(n));
        // Oublié (partie finie) pendant l'attente : rien n'est retenu.
        attendre_accuse(n);
        oublier(n);
        assert_eq!(accuse_de(n), None);
        assert!(!accuse_recu(branche(n)) && !retenu_pour(n));
        accuse_manque(n);
        assert_eq!(accuse_de(n), None);
    }

    #[test]
    fn les_triches_allumees_avec_un_parent_se_comptent_sans_l_entree_ni_les_parents() {
        let avant = vec![e(1, None, Sorte::Script, false, "Base"), e(2, Some(1), Sorte::Script, false, "A"), e(3, Some(1), Sorte::Script, true, "B"), e(4, Some(1), Sorte::Groupe, false, "G")];
        let apres: Vec<EntreeCe> = avant.iter().cloned().map(|mut x| {
            x.actif = true;
            x
        }).collect();
        // 1 allumé exprès, 2 demandée, 3 déjà active, 4 un groupe : aucune autre.
        assert_eq!(autres_allumees(&avant, &apres, 2, &[1]), 0);
        // Demander 1 seulement : 2 s'est allumée avec lui.
        assert_eq!(autres_allumees(&avant, &apres, 1, &[]), 1);
    }

    /// Le verrou des tests qui touchent au canal retenu.
    use super::SEUL_ESSAIS as SEUL;

    #[test]
    fn activer_sous_un_parent_coupe_allume_le_parent_puis_l_entree_ou_s_arrete() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let n = 8_000_101;
        let liste = b"liste\t42\t1\t3\t0\ne\t1\t\ts\t0\tvtAutoAssembler\t\t\tBase\ne\t2\t1\tg\t0\t\t\t\tJoueur\ne\t3\t2\ts\t0\tvtAutoAssembler\t\t\tGod\nfin\n";
        // Le parent s'allume : puis l'entrée ; la liste relue après dit qu'une AUTRE triche s'est allumée avec lui
        // (moActivateChildrenAsWell).
        let apres = b"liste\t42\t1\t4\t0\ne\t1\t\ts\t1\tvtAutoAssembler\ta\t\tBase\ne\t2\t1\tg\t1\t\t\t\tJoueur\ne\t3\t2\ts\t1\tvtAutoAssembler\t\t\tGod\ne\t4\t1\ts\t1\tvtAutoAssembler\t\t\tVol\nfin\n";
        let (c, envoye) = memoire(&[liste, b"activer\t1\t1\t0\t\n", b"activer\t3\t1\t0\t\n", apres], false);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        let (a, allumes, autres) = avec(n, Duration::ZERO, |b| b.activer(3, true)).unwrap().unwrap().unwrap();
        assert!(a.actif && allumes == vec![1] && autres == 1, "{autres}");
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), "liste\nactiver 1 1\nactiver 3 1\nliste\n");
        // Un parent asynchrone encore en route : l'entrée n'est pas activée, et ce n'est pas un « en cours » sans fin.
        let (c, envoye) = memoire(&[liste, b"activer\t1\t0\t1\t\n"], false);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        let (a, _, _) = avec(n, Duration::ZERO, |b| b.activer(3, true)).unwrap().unwrap().unwrap();
        assert!(!a.actif && !a.en_cours && a.raison.as_deref() == Some("parent_en_route") && a.parent_echoue.is_none(), "pas un refus");
        assert_eq!(raison_en_mots(a.raison.as_deref(), true), "la triche au-dessus démarre encore");
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), "liste\nactiver 1 1\n");
        // Le parent ne s'allume pas (Active relu faux) : l'entrée n'est jamais activée.
        let (c, envoye) = memoire(&[liste, b"activer\t1\t0\t0\tafAOBNotFound\n"], false);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        let (a, allumes, _) = avec(n, Duration::ZERO, |b| b.activer(3, true)).unwrap().unwrap().unwrap();
        // Lot 0.261.1 : l'échec est celui du PARENT (rendu pour être compté et nommé), jamais une raison de l'entrée.
        assert!(!a.actif && allumes.is_empty() && a.raison.as_deref() == Some("parent") && a.parent_echoue == Some(1), "{a:?}");
        assert!(!a.en_cours);
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), "liste\nactiver 1 1\n");
        // Couper n'allume rien au-dessus.
        let (c, envoye) = memoire(&[liste, b"activer\t3\t0\t0\t\n"], false);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        avec(n, Duration::ZERO, |b| b.activer(3, false)).unwrap().unwrap().unwrap();
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), "liste\nactiver 3 0\n");
        // Une entrée inconnue : refus, rien d'envoyé après la liste.
        let (c, envoye) = memoire(&[liste], false);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        assert_eq!(avec(n, Duration::ZERO, |b| b.activer(77, true)).unwrap().unwrap().unwrap_err(), ErreurCanal::Refus(INCONNUE));
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), "liste\n");
        // Cheat Engine n'est plus attaché au jeu (autre PID) : rien n'est activé.
        let (c, envoye) = memoire(&[b"liste\t7\t1\t0\t0\nfin\n"], false);
        retenir(Branche { numero: n, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: false, profil: None });
        assert_eq!(avec(n, Duration::ZERO, |b| b.activer(3, true)).unwrap().unwrap().unwrap_err(), ErreurCanal::Refus(PAS_LE_JEU));
        assert_eq!(String::from_utf8(envoye.lock().unwrap().clone()).unwrap(), "liste\n");
        oublier(n);
    }

    /// Lot 0.261.1 : une valeur « ?? » (pointeur pas résolu) est ILLISIBLE — dit par le script (option `i`), ou reconnu
    /// sur la valeur relue ; jamais un script ni un groupe.
    #[test]
    fn une_valeur_illisible_se_lit_par_son_drapeau_ou_sa_valeur() {
        let l = lire_liste(&lignes(&[
            "liste\t42\t1\t7\t0",
            "e\t1\t\tv\t0\tvtDword\ti\t??\tpc coords x",
            "e\t2\t\tv\t0\tvtDword\t\t??\tsans drapeau (ancien script)",
            "e\t3\t\tv\t0\tvtSingle\t\tabc\tpas un nombre",
            "e\t4\t\tv\t0\tvtSingle\t\tnan\tnan",
            "e\t5\t\tv\t0\tvtDword\tx\t1A2B\ten hexadécimal",
            "e\t6\t\tv\t0\tvtString\t\tbonjour\tun texte",
            "e\t7\t\tv\t1\tvtDword\t\t100\tArgent",
            "fin",
        ]))
        .unwrap();
        let ill: Vec<bool> = l.entrees.iter().map(|e| e.illisible).collect();
        assert_eq!(ill, vec![true, true, true, true, false, false, false]);
        // Le drapeau du script ne vaut que pour une valeur.
        assert!(!lire_entree("e\t9\t\ts\t0\tvtAutoAssembler\ti\t\tquick unlock").unwrap().illisible);
        assert!(lire_entree("e\t9\t\tv\t0\tvtDword\tq\t1\tx").is_err(), "une option inconnue reste refusée");
        // Le texte nu : « ?? » partout, et pour un nombre, ce qui n'est pas un nombre fini.
        assert!(valeur_illisible("??", false) && valeur_illisible(" ?? ", true) && valeur_illisible("", true) && valeur_illisible("inf", true));
        // Relecture LANCEMENT M1/M2 : « ?? » au milieu d'un texte n'est pas illisible ; un nombre à la française non plus.
        assert!(!valeur_illisible("quoi ?? oui", false) && valeur_illisible("1??", true) && !valeur_illisible("12,5", true));
        assert!(!valeur_illisible("12,5", true) && !valeur_illisible("-3.0", true) && !valeur_illisible("bonjour", false));
        // La vue le porte jusqu'à l'écran.
        let v = entrees_vues(&l.entrees, None);
        assert!(v[0].illisible && !v[6].illisible);
        let j = serde_json::to_value(&v[0]).unwrap();
        assert_eq!(j["illisible"], true);
    }

    /// Lot 0.261.1 : le bilan de la partie — une entrée refusée compte une fois ; une valeur illisible ne compte qu'après
    /// 3 relectures ET 60 s avec ses parents allumés (relecture LANCEMENT I1 : temps injecté, aucune attente réelle) ;
    /// le message d'ensemble dès 3 échecs ET la moitié de ce qui a été essayé.
    #[test]
    fn le_bilan_compte_les_refus_et_les_valeurs_illisibles_apres_un_temps_de_jeu() {
        let t0 = Instant::now();
        let s = |n: u64| t0 + Duration::from_secs(n);
        let mut v = e(2, Some(1), Sorte::Valeur, false, "x");
        v.illisible = true;
        let coupe = vec![e(1, None, Sorte::Script, false, "pc coords"), v.clone(), e(3, Some(1), Sorte::Valeur, false, "y")];
        let allume: Vec<EntreeCe> = coupe.iter().cloned().map(|mut x| {
            x.actif = x.actif || x.id == 1;
            x
        }).collect();
        let mut b = Bilan::default();
        // Parent coupé : rien ne compte, même relu dix fois, même longtemps.
        for k in 0..10 {
            b.noter_liste(&coupe, s(k * 100));
        }
        assert_eq!(b.comptes(), Comptes { essais: 0, echecs: 0 });
        // Parent allumé : trois relectures en une seconde ne comptent pas (« pas encore lisible »).
        b.noter_liste(&allume, s(1000));
        b.noter_liste(&allume, s(1000) + Duration::from_millis(500));
        b.noter_liste(&allume, s(1001));
        assert_eq!(b.comptes(), Comptes { essais: 0, echecs: 0 }, "trois relectures en 1 s : pas encore");
        assert!(b.valeurs_illisibles.is_empty());
        // 59 s après la première : toujours pas.
        b.noter_liste(&allume, s(1059));
        assert_eq!(b.comptes(), Comptes { essais: 0, echecs: 0 });
        // 60 s après la première : la valeur illisible et la lisible comptent.
        b.noter_liste(&allume, s(1060));
        assert_eq!(b.comptes(), Comptes { essais: 2, echecs: 1 });
        assert!(b.valeurs_illisibles.contains(&2));
        // Relue encore : rien ne se compte deux fois.
        b.noter_liste(&allume, s(1100));
        assert_eq!(b.comptes(), Comptes { essais: 2, echecs: 1 });
        // Redevenue lisible : sort des échecs.
        let mut lisible = allume.clone();
        lisible[1].illisible = false;
        b.noter_liste(&lisible, s(1101));
        assert_eq!(b.comptes(), Comptes { essais: 2, echecs: 0 });
        // Une valeur sans script au-dessus suit la même règle (3 relectures ET 60 s).
        let mut seule = e(20, None, Sorte::Valeur, false, "or");
        seule.illisible = true;
        let mut c = Bilan::default();
        for k in 0..5 {
            c.noter_liste(std::slice::from_ref(&seule), s(2000) + Duration::from_millis(100 * k));
        }
        assert_eq!(c.comptes(), Comptes { essais: 0, echecs: 0 });
        c.noter_liste(std::slice::from_ref(&seule), s(2060));
        assert_eq!(c.comptes(), Comptes { essais: 1, echecs: 1 });
        // Un parent coupé entre-temps remet le compte (et l'heure) à zéro.
        let mut d = Bilan::default();
        d.noter_liste(&allume, s(0));
        d.noter_liste(&allume, s(1));
        d.noter_liste(&coupe, s(2));
        d.noter_liste(&allume, s(70));
        d.noter_liste(&allume, s(71));
        d.noter_liste(&allume, s(72));
        assert_eq!(d.comptes(), Comptes { essais: 0, echecs: 0 }, "60 s comptées depuis le rallumage");
        // Les refus : une fois par entrée ; allumée ensuite (ici ou dans Cheat Engine), elle sort des refus.
        b.noter_activation(10, true);
        b.noter_activation(10, true);
        b.noter_activation(11, true);
        assert_eq!(b.comptes(), Comptes { essais: 4, echecs: 2 });
        b.noter_activation(11, false);
        assert_eq!(b.comptes(), Comptes { essais: 4, echecs: 1 });
        let mut sc = e(10, None, Sorte::Script, true, "allumée à la main");
        sc.actif = true;
        b.noter_liste(&[sc], s(1200));
        assert_eq!(b.comptes(), Comptes { essais: 4, echecs: 0 });
        // Le seuil : 3 échecs au moins, et la moitié au moins de ce qui a été essayé.
        assert!(!Comptes { essais: 2, echecs: 2 }.autre_version(), "deux échecs seulement");
        assert!(Comptes { essais: 3, echecs: 3 }.autre_version());
        assert!(Comptes { essais: 6, echecs: 3 }.autre_version(), "la moitié pile");
        assert!(!Comptes { essais: 7, echecs: 3 }.autre_version(), "moins de la moitié");
        assert!(AUTRE_VERSION.contains("autre version du jeu"));
    }

    /// Relecture LANCEMENT M5 : un script asynchrone laissé « en cours » — allumé à une relecture, il a marché ; encore
    /// éteint 30 s plus tard, il est compté refusé.
    #[test]
    fn un_script_en_route_qui_finit_par_echouer_est_compte() {
        let t0 = Instant::now();
        let eteint = [e(7, None, Sorte::Script, false, "lent")];
        let allume = [e(7, None, Sorte::Script, true, "lent")];
        let mut b = Bilan::default();
        b.noter_en_route(7, t0);
        b.noter_liste(&eteint, t0 + Duration::from_secs(5));
        assert_eq!(b.comptes(), Comptes { essais: 0, echecs: 0 }, "encore en route");
        b.noter_liste(&eteint, t0 + ATTENTE_SCRIPT_EN_ROUTE);
        assert_eq!(b.comptes(), Comptes { essais: 1, echecs: 1 });
        let mut c = Bilan::default();
        c.noter_en_route(7, t0);
        c.noter_liste(&allume, t0 + Duration::from_secs(2));
        c.noter_liste(&eteint, t0 + Duration::from_secs(100));
        assert_eq!(c.comptes(), Comptes { essais: 1, echecs: 0 }, "allumé : il a marché, éteint ensuite ne change rien");
    }

    /// Lot 0.261.1 : le bilan est celui de LA partie ET de SA table (relecture LANCEMENT M4), en nombres seulement.
    #[test]
    fn le_bilan_est_garde_par_partie_et_par_table() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let n = 8_000_301;
        avec_bilan(n, "aaa", |b: &mut Bilan| b.noter_activation(4, true));
        assert_eq!(avec_bilan(n, "aaa", |b: &mut Bilan| b.comptes()), Comptes { essais: 1, echecs: 1 });
        assert_eq!(bilan_courant(n).comptes(), Comptes { essais: 1, echecs: 1 }, "relu sans table (Cheat Engine fermé)");
        assert_eq!(bilan_courant(n + 1).comptes(), Comptes { essais: 0, echecs: 0 });
        assert_eq!(avec_bilan(n, "bbb", |b: &mut Bilan| b.comptes()), Comptes { essais: 0, echecs: 0 }, "une autre table repart de zéro");
        avec_bilan(n, "bbb", |b: &mut Bilan| b.noter_activation(4, true));
        assert_eq!(avec_bilan(n + 1, "bbb", |b: &mut Bilan| b.comptes()), Comptes { essais: 0, echecs: 0 }, "une autre partie repart de zéro");
        let t = TableOuverte { cle: "ce_1".into(), revision: 1, sha256: "f".repeat(64) };
        assert_eq!((cle_bilan(Some(&t)), cle_bilan(None)), ("f".repeat(64), String::new()));
    }

    /// Lot 0.261.1 : les noms français restent « en recherche » tant que la tâche de fond n'a pas fini (le menu relit
    /// jusque-là), et le drapeau tombe quoi qu'il arrive.
    #[test]
    fn les_noms_restent_en_recherche_jusqu_a_la_fin_de_la_tache() {
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        let n = 8_000_401;
        assert!(!noms_en_recherche(n));
        noms_recherche(n, true);
        assert!(noms_en_recherche(n) && !noms_en_recherche(n + 1));
        // Relu plusieurs fois pendant la recherche : toujours vrai (jamais une seule réponse).
        assert!(noms_en_recherche(n) && noms_en_recherche(n));
        // La fin d'une autre partie ne touche à rien.
        noms_recherche(n + 1, false);
        assert!(noms_en_recherche(n));
        {
            let _fin = FinRechercheNoms(n);
        }
        assert!(!noms_en_recherche(n), "la garde fait tomber le drapeau");
        // Même si la tâche s'arrête en panique.
        noms_recherche(n, true);
        let r = std::panic::catch_unwind(|| {
            let _fin = FinRechercheNoms(n);
            panic!("tâche arrêtée");
        });
        assert!(r.is_err() && !noms_en_recherche(n));
    }

    // --- Un faux SERVEUR de canal : un vrai tube nommé de Windows (CreateNamedPipeW), dans ce processus. ---

    #[cfg(windows)]
    struct FauxServeur {
        fil: Option<std::thread::JoinHandle<Vec<String>>>,
    }

    /// Ce que fait le faux serveur après chaque ligne reçue : la réponse à écrire, ou `None` pour couper brutalement.
    #[cfg(windows)]
    fn faux_serveur(canal: &Canal, reponses: Vec<Option<&'static str>>, attendre_avant: Duration) -> FauxServeur {
        use std::io::{Read, Write};
        use std::os::windows::io::FromRawHandle;
        use windows::core::HSTRING;
        use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
        use windows::Win32::System::Pipes::*;
        let chemin = canal.chemin();
        let fil = std::thread::spawn(move || {
            std::thread::sleep(attendre_avant);
            // SAFETY: un tube créé pour ce test, rendu à un `File` qui le ferme.
            let h = unsafe {
                CreateNamedPipeW(&HSTRING::from(chemin.as_str()), PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 65536, 65536, 0, None)
            };
            assert!(!h.is_invalid(), "tube de test");
            // SAFETY: attend le client sur le tube qu'on vient de créer.
            let _ = unsafe { ConnectNamedPipe(h, None) };
            // SAFETY: le handle est à nous, rendu une seule fois.
            let mut f = unsafe { std::fs::File::from_raw_handle(h.0 as _) };
            let mut recu = Vec::new();
            let mut tampon = Vec::new();
            for r in reponses {
                // Une ligne reçue.
                loop {
                    if let Some(p) = tampon.iter().position(|o| *o == b'\n') {
                        let l: Vec<u8> = tampon.drain(..=p).collect();
                        recu.push(String::from_utf8_lossy(&l[..p]).into_owned());
                        break;
                    }
                    let mut b = [0u8; 256];
                    match f.read(&mut b) {
                        Ok(0) | Err(_) => return recu,
                        Ok(n) => tampon.extend_from_slice(&b[..n]),
                    }
                }
                match r {
                    Some(t) => {
                        let _ = f.write_all(t.as_bytes());
                        let _ = f.flush();
                    }
                    None => return recu, // coupure brutale : le tube se ferme
                }
            }
            // Le serveur reste là sans répondre jusqu'à ce que le client parte.
            let mut b = [0u8; 64];
            while matches!(f.read(&mut b), Ok(n) if n > 0) {}
            recu
        });
        FauxServeur { fil: Some(fil) }
    }

    #[cfg(windows)]
    impl FauxServeur {
        fn recu(mut self) -> Vec<String> {
            self.fil.take().unwrap().join().unwrap()
        }
    }

    #[cfg(windows)]
    #[test]
    fn un_vrai_tube_accuse_le_branchement_puis_active_une_triche() {
        let canal = Canal::nouveau();
        let moi = std::process::id();
        let s = faux_serveur(
            &canal,
            vec![Some("ok canal\n"), Some("liste\t42\t1\t1\t0\ne\t202\t\ts\t0\tvtAutoAssembler\t\t\tgod mode\nfin\n"), Some("activer\t202\t1\t0\t\n")],
            Duration::from_millis(300),
        );
        // Le tube apparaît après 300 ms : l'attente bornée le trouve.
        let (mut c, l) = brancher(&canal, &|p| p == moi, &|| true, 42, true, Duration::from_secs(10)).unwrap();
        assert_eq!(l.entrees[0].id, 202);
        assert!(c.activer(202, true, Duration::from_secs(5)).unwrap().actif);
        drop(c);
        assert_eq!(s.recu(), vec![format!("secret {}", canal.secret()), "liste".into(), "activer 202 1".into()]);
    }

    /// Relecture LANCEMENT (I1) : Cheat Engine attaché à un autre processus que le jeu refuse `valeur` (et `activer`) ;
    /// Frogtend le dit en mots simples, et le canal reste utilisable (un refus, pas une panne).
    #[cfg(windows)]
    #[test]
    fn une_valeur_refusee_parce_que_cheat_engine_n_est_plus_sur_le_jeu() {
        let canal = Canal::nouveau();
        let moi = std::process::id();
        let s = faux_serveur(
            &canal,
            vec![Some("ok canal\n"), Some("liste\t42\t1\t1\t0\ne\t5\t\tv\t0\tvtDword\t\t100\tArgent\nfin\n"), Some("err processus\n"), Some("err processus\n")],
            Duration::ZERO,
        );
        let (mut c, _) = brancher(&canal, &|p| p == moi, &|| true, 42, true, Duration::from_secs(10)).unwrap();
        assert_eq!(c.valeur(5, "200", Duration::from_secs(5)).unwrap_err(), ErreurCanal::Refus(PAS_LE_JEU));
        assert!(c.casse().is_none(), "un refus ne casse pas le canal");
        assert_eq!(c.activer(5, true, Duration::from_secs(5)).unwrap_err(), ErreurCanal::Refus(PAS_LE_JEU));
        drop(c);
        assert_eq!(s.recu()[2..], ["valeur 5 200".to_string(), "activer 5 1".to_string()]);
    }

    /// Lot 0.261.2 (essai de Seb, Batman Arkham Knight : le nombre écrit devenait 0, et Frogtend disait « réglée ») :
    /// le script relit après l'écriture ; `err ecriture`, `err ecriture_perdue` et `err bornes` arrivent comme des refus
    /// en mots simples, et le canal reste utilisable. (Le bilan n'est pas touché par ce chemin : `table_ce_valeur` ne
    /// l'appelle jamais.)
    #[cfg(windows)]
    #[test]
    fn une_valeur_mal_ecrite_par_cheat_engine_est_un_refus_dit_simplement() {
        let canal = Canal::nouveau();
        let moi = std::process::id();
        let s = faux_serveur(
            &canal,
            vec![Some("ok canal\n"), Some("liste\t42\t1\t1\t0\ne\t26311\t32\tv\t0\tvtDword\t\t4\tWaynetech Upgrade Points\nfin\n"), Some("err ecriture\n"), Some("err ecriture_perdue\n"), Some("err bornes\n"), Some("valeur\t26311\t0\t6\n")],
            Duration::ZERO,
        );
        let (mut c, _) = brancher(&canal, &|p| p == moi, &|| true, 42, true, Duration::from_secs(10)).unwrap();
        assert_eq!(c.valeur(26311, "5", Duration::from_secs(5)).unwrap_err(), ErreurCanal::Refus(ECRITURE));
        assert!(c.casse().is_none(), "un refus ne casse pas le canal");
        assert_eq!(c.valeur(26311, "5", Duration::from_secs(5)).unwrap_err(), ErreurCanal::Refus(ECRITURE_PERDUE));
        assert_eq!(c.valeur(26311, "-1", Duration::from_secs(5)).unwrap_err(), ErreurCanal::Refus(BORNES));
        assert!(c.casse().is_none());
        assert_eq!(c.valeur(26311, "6", Duration::from_secs(5)).unwrap().valeur, "6");
        drop(c);
        assert_eq!(s.recu()[2..], ["valeur 26311 5", "valeur 26311 5", "valeur 26311 -1", "valeur 26311 6"].map(String::from));
        assert_eq!(erreur_du_script("err ecriture"), Some(ErreurCanal::Refus(ECRITURE)));
        assert_eq!(erreur_du_script("err ecriture_perdue"), Some(ErreurCanal::Refus(ECRITURE_PERDUE)));
        assert_eq!(erreur_du_script("err bornes"), Some(ErreurCanal::Refus(BORNES)));
        assert_eq!(ECRITURE_PERDUE, "Cheat Engine n'a pas pu écrire ce nombre, ni remettre l'ancien : regarde la valeur dans le jeu.");
        assert_eq!(BORNES, "Ce nombre ne rentre pas dans cette valeur.");
        for t in [ECRITURE, ECRITURE_PERDUE, BORNES] {
            assert!(!t.contains("version") && t.len() < 120, "{t}");
        }
    }

    /// Lot 0.261.1 (essai de Seb, KCD) : par un vrai tube, une table qui ne colle pas au jeu — des valeurs « ?? » sous
    /// un script allumé, un script que Cheat Engine refuse, une valeur sous un script qui ne s'allume pas. Le drapeau
    /// illisible arrive, et le bilan compte les échecs (le parent refusé, pas l'entrée jamais essayée).
    #[cfg(windows)]
    #[test]
    fn un_vrai_tube_remonte_les_valeurs_illisibles_et_les_refus_au_bilan() {
        let canal = Canal::nouveau();
        let moi = std::process::id();
        const LISTE: &str = "liste\t42\t1\t6\t0\n\
            e\t1\t\ts\t1\tvtAutoAssembler\t\t\tpc coords\n\
            e\t2\t1\tv\t0\tvtDword\ti\t??\tx\n\
            e\t3\t1\tv\t0\tvtDword\ti\t??\tInventory Count\n\
            e\t4\t\ts\t0\tvtAutoAssembler\t\t\tquick unlock\n\
            e\t5\t\ts\t0\tvtAutoAssembler\t\t\tstats\n\
            e\t6\t5\tv\t0\tvtDword\t\t100\tHealth\n\
            fin\n";
        let s = faux_serveur(
            &canal,
            vec![
                Some("ok canal\n"),
                Some(LISTE),
                Some(LISTE),
                Some(LISTE),
                Some(LISTE),
                // A sur « quick unlock » : la liste, puis Cheat Engine refuse.
                Some(LISTE),
                Some("activer\t4\t0\t0\t\n"),
                // A sur « Health » : la liste, puis son parent « stats » ne s'allume pas.
                Some(LISTE),
                Some("activer\t5\t0\t0\tafAOBNotFound\n"),
            ],
            Duration::ZERO,
        );
        let (c, l) = brancher(&canal, &|p| p == moi, &|| true, 42, true, Duration::from_secs(10)).unwrap();
        assert!(l.entrees[1].illisible && l.entrees[2].illisible && !l.entrees[5].illisible);
        let _s = SEUL.lock().unwrap_or_else(|e| e.into_inner());
        use crate::commandes::tables_ce_menu::{activation_vue, lire_sous_verrou, noter_au_bilan};
        let n = 8_000_501;
        let table = TableOuverte { cle: "ce_1".into(), revision: 1, sha256: "c".repeat(64) };
        let cle = cle_bilan(Some(&table));
        let mut b = Branche { numero: n, pid_jeu: 42, table: Some(table), client: Some(c), perdu: None, noms_cherches: true, profil: None };
        // Les relectures du MENU (le même chemin que `table_ce_etat`) nourrissent le bilan : 3 en 1 s, rien ; la 3e
        // 60 s après la 1re, les deux « ?? » sous « pc coords » allumé comptent.
        let t0 = Instant::now();
        let lu = lire_sous_verrou(&mut b, n, None, None, t0);
        assert!(lu.liste.is_ok() && lu.bilan.comptes() == Comptes { essais: 0, echecs: 0 });
        lire_sous_verrou(&mut b, n, None, None, t0 + Duration::from_millis(500));
        let lu = lire_sous_verrou(&mut b, n, None, None, t0 + ATTENTE_AVANT_ILLISIBLE);
        assert_eq!(lu.bilan.comptes(), Comptes { essais: 2, echecs: 2 }, "les deux « ?? » sous « pc coords » allumé");
        assert_eq!(lu.bilan.valeurs_illisibles.iter().copied().collect::<Vec<_>>(), vec![2, 3]);
        // Les activations passent par `noter_au_bilan`, comme dans `table_ce_activer`.
        let (a, allumes, autres) = b.activer(4, true).unwrap();
        assert!(!a.actif && a.parent_echoue.is_none());
        avec_bilan(n, &cle, |bi: &mut Bilan| noter_au_bilan(bi, 4, true, &activation_vue(true, &a, allumes, autres), t0));
        let (a, allumes, autres) = b.activer(6, true).unwrap();
        assert_eq!((a.actif, a.parent_echoue, a.raison.as_deref()), (false, Some(5), Some("parent")));
        avec_bilan(n, &cle, |bi: &mut Bilan| noter_au_bilan(bi, 6, true, &activation_vue(true, &a, allumes, autres), t0));
        let bilan = avec_bilan(n, &cle, |bi: &mut Bilan| bi.clone());
        let c = bilan.comptes();
        assert_eq!(c, Comptes { essais: 4, echecs: 4 });
        assert!(c.autre_version());
        assert!(bilan.activations_refusees.contains(&5) && !bilan.activations_essayees.contains(&6), "l'entrée jamais essayée n'est pas comptée");
        drop(b);
        let recu = s.recu();
        assert_eq!(recu[recu.len() - 4..], ["liste".to_string(), "activer 4 1".to_string(), "liste".to_string(), "activer 5 1".to_string()]);
    }

    /// Relecture INTERFACE B1 (décision 3 de Seb) : A sur une valeur « ?? » sous un script COUPÉ allume d'abord le script ;
    /// relue après lui, encore « ?? » : rien n'est figé (« pas encore lisible », pas un refus) ; devenue lisible : figée.
    #[cfg(windows)]
    #[test]
    fn a_sur_une_valeur_illisible_sous_un_script_coupe_allume_le_script_sans_la_figer() {
        use crate::commandes::tables_ce_menu::{activation_vue, noter_au_bilan};
        let canal = Canal::nouveau();
        let moi = std::process::id();
        const COUPE: &str = "liste\t42\t1\t2\t0\ne\t5\t\ts\t0\tvtAutoAssembler\t\t\tstats\ne\t6\t5\tv\t0\tvtDword\ti\t??\tHealth\nfin\n";
        const ALLUME_ILLISIBLE: &str = "liste\t42\t1\t2\t0\ne\t5\t\ts\t1\tvtAutoAssembler\t\t\tstats\ne\t6\t5\tv\t0\tvtDword\ti\t??\tHealth\nfin\n";
        const ALLUME_LISIBLE: &str = "liste\t42\t1\t2\t0\ne\t5\t\ts\t1\tvtAutoAssembler\t\t\tstats\ne\t6\t5\tv\t0\tvtDword\t\t100\tHealth\nfin\n";
        let s = faux_serveur(
            &canal,
            vec![
                Some("ok canal\n"),
                Some(COUPE),
                // 1er A : la liste, « stats » s'allume, la liste relue : Health encore « ?? » → pas figée.
                Some(COUPE),
                Some("activer\t5\t1\t0\t\n"),
                Some(ALLUME_ILLISIBLE),
                // 2e A (le pointeur s'est résolu) : la liste, Health figée, la liste relue (autres allumées).
                Some(ALLUME_LISIBLE),
                Some("activer\t6\t1\t0\t\n"),
                Some(ALLUME_LISIBLE),
            ],
            Duration::ZERO,
        );
        let (c, _) = brancher(&canal, &|p| p == moi, &|| true, 42, true, Duration::from_secs(10)).unwrap();
        let mut b = Branche { numero: 0, pid_jeu: 42, table: None, client: Some(c), perdu: None, noms_cherches: true, profil: None };
        let (a, allumes, autres) = b.activer(6, true).unwrap();
        assert_eq!((a.actif, allumes.clone(), a.raison.as_deref(), a.parent_echoue), (false, vec![5], Some("illisible"), None));
        let v = activation_vue(true, &a, allumes, autres);
        assert_eq!((v.echec.as_deref(), v.conseil.as_deref()), (Some("pas encore lisible"), Some(PAS_ENCORE_LISIBLE)));
        let mut bilan = Bilan::default();
        noter_au_bilan(&mut bilan, 6, true, &v, Instant::now());
        assert_eq!(bilan.comptes(), Comptes { essais: 1, echecs: 0 }, "le script allumé a marché ; la valeur n'est pas un refus");
        let (a, allumes, _) = b.activer(6, true).unwrap();
        assert!(a.actif && allumes.is_empty());
        drop(b);
        let recu = s.recu();
        assert_eq!(recu[2..], ["liste", "activer 5 1", "liste", "liste", "activer 6 1", "liste"].map(String::from), "jamais « activer 6 » sur « ?? »");
    }

    #[cfg(windows)]
    #[test]
    fn un_serveur_hors_du_job_de_cheat_engine_est_refuse_sans_rien_lui_dire() {
        let canal = Canal::nouveau();
        let s = faux_serveur(&canal, vec![Some("ok canal\n")], Duration::ZERO);
        // Ce processus n'est pas dans le job : refusé, le secret n'est jamais envoyé.
        let e = brancher(&canal, &|_| false, &|| true, 42, false, Duration::from_secs(10)).err().unwrap();
        assert!(e.to_string().contains("n'appartient pas au Cheat Engine"), "{e}");
        assert!(s.recu().is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn un_tube_muet_ou_coupe_net_est_une_panne_bornee() {
        // Muet après le secret : le délai est borné.
        let canal = Canal::nouveau();
        let moi = std::process::id();
        let s = faux_serveur(&canal, vec![Some("ok canal\n")], Duration::ZERO);
        let tube = Tube::ouvrir(&canal, &|p| p == moi, &|| true, Duration::from_secs(10)).unwrap();
        let mut c = Client::nouveau(Box::new(tube));
        c.authentifier(canal.secret(), Duration::from_secs(5)).unwrap();
        let debut = Instant::now();
        assert_eq!(c.liste(Duration::from_millis(300)).unwrap_err(), ErreurCanal::Panne(Panne::Delai));
        assert!(debut.elapsed() < Duration::from_secs(5));
        drop(c);
        s.recu();
        // Coupé net au milieu : une coupure, jamais un blocage.
        let canal = Canal::nouveau();
        let s = faux_serveur(&canal, vec![Some("ok canal\n"), None], Duration::ZERO);
        let tube = Tube::ouvrir(&canal, &|p| p == moi, &|| true, Duration::from_secs(10)).unwrap();
        let mut c = Client::nouveau(Box::new(tube));
        c.authentifier(canal.secret(), Duration::from_secs(5)).unwrap();
        assert_eq!(c.liste(Duration::from_secs(10)).unwrap_err(), ErreurCanal::Panne(Panne::Coupe));
        drop(c);
        s.recu();
        // Aucun tube (Cheat Engine fermé) : l'attente s'arrête dès que Cheat Engine n'est plus vivant.
        let debut = Instant::now();
        assert!(Tube::ouvrir(&Canal::nouveau(), &|_| true, &|| false, Duration::from_secs(30)).is_err());
        assert!(debut.elapsed() < Duration::from_secs(5));
    }
}
