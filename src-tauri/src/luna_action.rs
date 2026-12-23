//! Lot LU2a : récupérer UNE offre d'Amazon Prime sur sa fiche Luna — une offre Amazon, ou une offre Epic dont le compte
//! Epic est DÉJÀ relié à Amazon (décisions de Seb du 19/12 et du 20/12). Tout ce qui se décide est ici, pur et testé ;
//! la fenêtre cachée elle-même est dans `commandes.rs` (`gratuits_luna_recuperer`).
//!
//! Les garde-fous (cadrage sécurité du 20/12) :
//! - une liste blanche d'action À PART (`navigation_luna_action`), bien plus étroite que celle de la lecture
//!   (`gratuits::navigation_luna`, qui accepte tout site d'Amazon) : la page d'accueil des offres et les fiches
//!   d'offres de Luna, rien d'autre ; la connexion d'Amazon (`/ap/…`) = « déconnecté » ; tout le reste = arrêt ;
//! - une liste FERMÉE de remises de la page (`lire_remise_action_luna`), chacune validée champ par champ ;
//! - une machine d'état (`ActionLuna`) : un seul clic, et seulement après une lecture de la fiche qui le permet ; le
//!   succès n'est JAMAIS cru sur parole : seule la fiche RECHARGÉE en mode contrôle (où aucun clic n'est possible)
//!   peut le prouver ;
//! - jamais un texte libre de la page : des états, des repères et des nombres (le nom du compte Epic, affiché sur la
//!   fiche, n'est ni lu ni remis : sa ligne est reconnue par son DÉBUT seulement, dans le script).

use crate::gratuits::{ecrire_json_atomique, etape_sure, hote_amazon, hote_https, hote_luna, ListeLuna, OffreLuna};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Le script de la fenêtre CACHÉE qui récupère une offre : voir `ressources/gratuits/luna-recuperer.js`.
pub const SCRIPT_LUNA_RECUPERER: &str = include_str!("../ressources/gratuits/luna-recuperer.js");

/// Les boutiques qu'une fiche peut CONFIRMER.
pub const BOUTIQUES_CONFIRMEES: [&str; 4] = ["amazon", "epic", "gog", "legacy"];

/// Les boutiques que Frogtend sait récupérer en LU2a.
pub const BOUTIQUES_RECUPERABLES: [&str; 2] = ["amazon", "epic"];

// ───────────────────────────── La boutique supposée d'après l'adresse ─────────────────────────────

/// Le nom de l'offre dans une adresse `/claims/<nom>/…` (le segment juste après `/claims/`).
fn nom_offre(chemin: &str) -> Option<&str> {
    chemin.strip_prefix("/claims/")?.split('/').next().filter(|n| !n.is_empty())
}

/// La boutique SUPPOSÉE d'une offre d'après la fin de son nom dans l'adresse (relevé réel du 20/12 :
/// `/claims/<nom>-epic/dp/…`, `-gog`, `-aga` pour une offre Amazon/Luna ; `-legacy` jamais vu, accepté comme indice).
/// Sans indice : `None` (jamais deviné).
pub fn boutique_supposee_luna(lien: &str) -> Option<&'static str> {
    let u = tauri::Url::parse(lien).ok()?;
    let (_, suffixe) = nom_offre(u.path())?.rsplit_once('-')?;
    match suffixe.to_ascii_lowercase().as_str() {
        "epic" => Some("epic"),
        "gog" => Some("gog"),
        "aga" => Some("amazon"),
        "legacy" => Some("legacy"),
        _ => None,
    }
}

/// La boutique qui décide du bouton : la CONFIRMÉE sur la fiche, sinon celle lue sur la carte (sûre), sinon la
/// supposée d'après l'adresse.
pub fn boutique_effective(o: &OffreLuna) -> Option<&str> {
    o.boutique_confirmee
        .as_deref()
        .filter(|b| BOUTIQUES_CONFIRMEES.contains(b))
        .or_else(|| Some(o.boutique.as_str()).filter(|b| BOUTIQUES_CONFIRMEES.contains(b)))
        .or(o.boutique_supposee.as_deref())
}

// ───────────────────────────── La liste blanche d'action ─────────────────────────────

/// Un nom d'offre : 1 à 200 caractères, lettres et chiffres ASCII et tirets, sans tiret au bord.
fn nom_offre_valide(n: &str) -> bool {
    (1..=200).contains(&n.len()) && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') && !n.starts_with('-') && !n.ends_with('-')
}

/// `amzn1.pg.item.<uuid>` (uuid : 8-4-4-4-12 chiffres hexadécimaux).
fn item_valide(i: &str) -> bool {
    let Some(u) = i.strip_prefix("amzn1.pg.item.") else { return false };
    u.len() == 36 && u.bytes().enumerate().all(|(k, c)| if [8, 13, 18, 23].contains(&k) { c == b'-' } else { c.is_ascii_hexdigit() })
}

/// Le chemin d'une FICHE d'offre : `/claims/<nom>/dp/amzn1.pg.item.<uuid>`, exactement.
pub fn chemin_fiche_luna(chemin: &str) -> bool {
    let Some(reste) = chemin.strip_prefix("/claims/") else { return false };
    let p: Vec<&str> = reste.split('/').collect();
    p.len() == 3 && nom_offre_valide(p[0]) && p[1] == "dp" && item_valide(p[2])
}

/// Une fiche d'offre de Luna : https, hôte Luna exact, sans port ni identifiant, chemin de fiche.
pub fn page_fiche_luna(url: &tauri::Url) -> bool {
    hote_https(url).is_some_and(|h| hote_luna(&h)) && chemin_fiche_luna(url.path())
}

/// L'identifiant opaque d'une fiche (l'uuid de `amzn1.pg.item.<uuid>`) : pour le JOURNAL (jamais le nom du jeu).
pub fn item_de(lien: &str) -> String {
    tauri::Url::parse(lien)
        .ok()
        .and_then(|u| u.path().rsplit('/').next().and_then(|i| i.strip_prefix("amzn1.pg.item.")).filter(|_| chemin_fiche_luna(u.path())).map(String::from))
        .unwrap_or_else(|| "?".into())
}

/// Ce que la fenêtre d'ACTION fait d'une navigation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NavigationActionLuna {
    /// Permise : la fiche DEMANDÉE elle-même (même hôte, même chemin), et rien d'autre.
    Permise,
    /// La connexion d'Amazon (`/ap/…`) : refusée, et arrêt « déconnecté ».
    Deconnecte,
    /// Tout le reste (achat, Prime, paiement, Epic, GOG…) : refusée, et arrêt « page inattendue ».
    Refusee,
}

/// Est-ce exactement la fiche ATTENDUE (relecture I1, 20/12) ? https sans port ni identifiant, hôte Luna exact écrit
/// à l'identique (sans point final, sans punycode différent), chemin de fiche identique octet pour octet (un chemin
/// encodé autrement, `/claims/%68ome`, n'est pas le même). Les paramètres de l'adresse sont permis (Luna en ajoute).
pub fn est_la_fiche_attendue(url: &tauri::Url, attendue: &tauri::Url) -> bool {
    hote_https(url).is_some_and(|h| hote_luna(&h))
        && url.host_str().is_some()
        && url.host_str() == attendue.host_str()
        && chemin_fiche_luna(url.path())
        && url.path() == attendue.path()
}

/// La liste blanche de la fenêtre d'ACTION (à part de `gratuits::navigation_luna`, qui accepte tout site d'Amazon),
/// liée à la fiche DEMANDÉE : seule cette fiche est permise ; `/ap/…` d'un site d'Amazon = déconnecté ; toute autre
/// page (une autre offre, la page d'accueil des offres, un achat, Prime, Epic, GOG…) = refusée, arrêt « page changée ».
/// L'entrée `gaming.amazon.com` n'est jamais utilisée ici (la fiche est ouverte directement).
pub fn navigation_luna_action(url: &tauri::Url, attendue: &tauri::Url) -> NavigationActionLuna {
    let Some(h) = hote_https(url) else { return NavigationActionLuna::Refusee };
    if hote_amazon(&h) && url.path().starts_with("/ap/") {
        return NavigationActionLuna::Deconnecte;
    }
    if est_la_fiche_attendue(url, attendue) {
        return NavigationActionLuna::Permise;
    }
    NavigationActionLuna::Refusee
}

/// Le mode du script d'une page chargée, d'après la phase posée par le cœur (pur, testé) : 0 = « fiche » (lecture,
/// puis LE clic sur demande), 1 = « releve » (posé AVANT la demande de clic : aucun clic possible), tout le reste =
/// « controle » (aucun clic possible).
pub fn mode_script(phase: u8) -> &'static str {
    match phase {
        0 => "fiche",
        1 => "releve",
        _ => "controle",
    }
}

/// Une remise de la page n'est transmise que si la DERNIÈRE page chargée est la fiche attendue (pur, testé).
pub fn accepter_remise(sur_fiche: bool, r: RemiseActionLuna) -> Option<RemiseActionLuna> {
    sur_fiche.then_some(r)
}

/// Ce que la fenêtre d'action fait d'une navigation (pur, testé) : (la laisser passer ?, la remise à transmettre au
/// cœur). Une remise (`frogtend.invalid`) est toujours ANNULÉE, et transmise seulement depuis la fiche attendue ; une
/// navigation refusée est annulée et transmise comme fin (« déconnecté » ou « page inattendue »).
pub fn decider_navigation(url: &tauri::Url, attendue: &tauri::Url, sur_fiche: bool, nonce: &str) -> (bool, Option<RemiseActionLuna>) {
    if let Some(r) = lire_remise_action_luna(url, nonce) {
        return (false, accepter_remise(sur_fiche, r));
    }
    match navigation_luna_action(url, attendue) {
        NavigationActionLuna::Permise => (true, None),
        NavigationActionLuna::Deconnecte => (false, Some(RemiseActionLuna::Absent("deconnecte".into()))),
        NavigationActionLuna::Refusee => (false, Some(RemiseActionLuna::Absent(format!("page-inattendue-{}", forme_adresse(url, attendue))))),
    }
}

/// Lot LU2b-2 : la FORME d'une adresse refusée (ou d'une page chargée qui n'est pas la fiche), pour le relevé et le
/// journal — un mot d'une liste FERMÉE, jamais l'adresse elle-même, ni le nom de l'offre, ni ses paramètres. Essai
/// réel du 23/12 (Unrailed!, Epic) : la fiche rechargée en contrôle a fini « absent » sans qu'on sache pourquoi ; la
/// prochaine trace dira si Luna l'a menée sous la fiche (page de remerciement ?), vers une autre page de Luna, vers
/// Epic, ou vers une page vide. Ne décide RIEN (la navigation reste refusée).
pub fn forme_adresse(url: &tauri::Url, attendue: &tauri::Url) -> &'static str {
    if url.scheme() == "about" {
        return "about";
    }
    if url.scheme() == "https" && url.host_str() == Some("frogtend.invalid") {
        return "remise";
    }
    let Some(h) = hote_https(url) else { return "non-https" };
    let p = url.path();
    if hote_luna(&h) {
        return if p == attendue.path() {
            "luna-meme-chemin"
        } else if chemin_fiche_luna(p) {
            "luna-autre-fiche"
        } else if p.starts_with(&format!("{}/", attendue.path())) {
            "luna-sous-la-fiche"
        } else if p.starts_with("/claims/") {
            "luna-claims"
        } else {
            "luna-autre"
        };
    }
    if hote_amazon(&h) {
        return if p.starts_with("/ap/") { "amazon-ap" } else { "amazon" };
    }
    let de = |d: &str| h == d || h.ends_with(&format!(".{d}"));
    if de("epicgames.com") {
        "epic"
    } else if de("gog.com") {
        "gog"
    } else {
        "autre"
    }
}

/// Un nonce aléatoire par récupération (32 chiffres hexadécimaux), injecté DANS la fermeture du script et exigé dans
/// chaque remise ; jamais journalisé.
pub fn nouveau_nonce() -> String {
    let o: [u8; 16] = rand::random();
    o.iter().map(|b| format!("{b:02x}")).collect()
}

/// Un nonce bien formé : 32 chiffres hexadécimaux minuscules.
fn nonce_valide(n: &str) -> bool {
    n.len() == 32 && n.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

// ───────────────────────────── L'offre demandée par l'interface ─────────────────────────────

/// L'offre à récupérer : le lien reçu de l'interface n'est JAMAIS utilisé tel quel ; il doit désigner une offre de la
/// liste GARDÉE du profil, dont l'adresse (reconstruite par `lien_luna`) a la forme d'une fiche, à récupérer, d'une
/// boutique que Frogtend sait récupérer. Rend l'offre de la liste (son adresse à elle sera ouverte).
pub fn offre_a_recuperer<'a>(l: Option<&'a ListeLuna>, lien: &str) -> Result<&'a OffreLuna, &'static str> {
    let propre = crate::gratuits::lien_luna(lien).ok_or("Cette adresse n’est pas celle d’une offre de Luna : rien n’a été fait")?;
    let o = l
        .and_then(|l| l.offres.iter().find(|o| o.lien.as_deref() == Some(propre.as_str())))
        .ok_or("Cette offre n’est plus dans la liste : relis les offres, puis réessaie")?;
    if !tauri::Url::parse(&propre).is_ok_and(|u| page_fiche_luna(&u)) {
        return Err("L’adresse de cette offre n’a pas la forme attendue : rien n’a été fait");
    }
    if o.etat != "a_recuperer" && o.etat != "inconnu" {
        return Err("Cette offre n’est pas à récupérer");
    }
    if !boutique_effective(o).is_some_and(|b| BOUTIQUES_RECUPERABLES.contains(&b)) {
        return Err("Frogtend ne sait pas encore récupérer cette offre");
    }
    if o.epic_non_relie && boutique_effective(o) == Some("epic") {
        return Err("Ce jeu se récupère sur Epic : Frogtend ne relie jamais de compte");
    }
    Ok(o)
}

/// La même chose, sur la liste gardée lue du disque : (la liste, l'adresse de la fiche à ouvrir, prise dans la liste).
pub fn offre_a_recuperer_dans(l: Option<ListeLuna>, lien: &str) -> Result<(ListeLuna, String), &'static str> {
    let fiche = offre_a_recuperer(l.as_ref(), lien)?.lien.clone().ok_or("Cette offre n’a pas d’adresse")?;
    l.map(|l| (l, fiche)).ok_or("Cette offre n’est plus dans la liste : relis les offres, puis réessaie")
}

// ───────────────────────────── Les remises de la page ─────────────────────────────

/// Ce que la page a lu sur la fiche : des états seulement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LectureFiche {
    /// `amazon`, `epic`, `gog`, `legacy` ou `inconnue`.
    pub boutique: &'static str,
    /// `a_recuperer`, `recupere`, `expiree` ou `inconnu`.
    pub etat: &'static str,
    /// Epic : la ligne « Envoyer dans votre bibliothèque Epic Games Store » est là (compte relié).
    pub relie: bool,
}

const BOUTIQUES_FICHE: [&str; 5] = ["amazon", "epic", "gog", "legacy", "inconnue"];
const ETATS_FICHE: [&str; 4] = ["a_recuperer", "recupere", "expiree", "inconnu"];

/// `<boutique>-<etat>-<relie>` ; toute autre forme : `None`.
fn lire_lecture_fiche(f: &str) -> Option<LectureFiche> {
    let p: Vec<&str> = f.split('-').collect();
    if p.len() != 3 {
        return None;
    }
    let boutique = *BOUTIQUES_FICHE.iter().find(|b| **b == p[0])?;
    let etat = *ETATS_FICHE.iter().find(|e| **e == p[1])?;
    let relie = match p[2] {
        "1" => true,
        "0" => false,
        _ => return None,
    };
    Some(LectureFiche { boutique, etat, relie })
}

/// Le relevé de la page APRÈS le clic (pour le premier essai réel : le bouton de fiche n'a pas encore de repère non
/// textuel connu). Des nombres, des booléens et des IDENTIFIANTS (repères `data-a-target`, classes, balise) : jamais
/// un texte libre, un nom de compte, une adresse ou un cookie.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ReleveActionLuna {
    /// Les boutons au libellé exact (« Obtenir le jeu »…) encore visibles.
    pub cibles: u32,
    /// Tous les boutons et liens visibles.
    pub boutons: u32,
    /// Les champs de saisie visibles hors en-tête, avant puis après le clic.
    pub champs_avant: u32,
    pub champs: u32,
    /// Les boîtes de dialogue visibles, avant puis après le clic.
    pub dialogues_avant: u32,
    pub dialogues: u32,
    pub iframes: u32,
    pub formulaires: u32,
    /// La marque « Récupéré » (NotificationSuccess) est visible.
    pub succes: bool,
    /// La balise du bouton cliqué (`button` ou `a`, « » après un changement de page).
    pub bouton_balise: String,
    /// Les repères `data-a-target` du bouton cliqué et de ses ancêtres proches.
    pub bouton_reperes: Vec<String>,
    /// Les classes du bouton cliqué et de ses ancêtres proches.
    pub bouton_classes: Vec<String>,
    /// Les repères `data-a-target` de la zone principale (40 au plus).
    pub reperes: Vec<String>,
}

impl std::fmt::Debug for ReleveActionLuna {
    // Seulement des nombres (journal, message d'un test) : jamais les repères eux-mêmes.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Releve(cibles {}, boutons {}, champs {}→{}, dialogues {}→{}, iframes {}, succès {}, {} repère(s))",
            self.cibles, self.boutons, self.champs_avant, self.champs, self.dialogues_avant, self.dialogues, self.iframes, self.succes, self.reperes.len()
        )
    }
}

/// Le plus grand nombre de repères d'une liste du relevé.
pub const RELEVE_ACTION_REPERES_MAX: usize = 40;
/// Le plus grand nombre accepté pour un compte du relevé.
const RELEVE_ACTION_NOMBRE_MAX: u64 = 100_000;

/// Un identifiant de la page (repère, classe) : 1 à 60 caractères ASCII, lettres, chiffres, `_` et `-`.
fn identifiant(s: &str) -> bool {
    (1..=60).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

/// Le relevé remis (base64url d'un objet JSON aux clés CONNUES, toutes présentes) ; tout écart (clé inconnue ou
/// manquante, nombre trop grand, identifiant d'une autre forme, liste trop longue) : `None`.
fn lire_releve_action(fragment: &str) -> Option<ReleveActionLuna> {
    const CLES: [&str; 13] =
        ["cibles", "boutons", "champs_avant", "champs", "dialogues_avant", "dialogues", "iframes", "formulaires", "succes", "bouton_balise", "bouton_reperes", "bouton_classes", "reperes"];
    let v: Value = serde_json::from_slice(&crate::boutiques::base64url(fragment)?).ok()?;
    let o = v.as_object()?;
    if o.len() != CLES.len() || !o.keys().all(|k| CLES.contains(&k.as_str())) {
        return None;
    }
    let n = |k: &str| o.get(k)?.as_u64().filter(|x| *x <= RELEVE_ACTION_NOMBRE_MAX).map(|x| x as u32);
    let ids = |k: &str, max: usize| -> Option<Vec<String>> {
        let l = o.get(k)?.as_array().filter(|l| l.len() <= max)?;
        l.iter().map(|x| x.as_str().filter(|s| identifiant(s)).map(String::from)).collect()
    };
    let balise = o.get("bouton_balise")?.as_str().filter(|b| ["button", "a", ""].contains(b))?;
    Some(ReleveActionLuna {
        cibles: n("cibles")?,
        boutons: n("boutons")?,
        champs_avant: n("champs_avant")?,
        champs: n("champs")?,
        dialogues_avant: n("dialogues_avant")?,
        dialogues: n("dialogues")?,
        iframes: n("iframes")?,
        formulaires: n("formulaires")?,
        succes: o.get("succes")?.as_bool()?,
        bouton_balise: balise.to_string(),
        bouton_reperes: ids("bouton_reperes", 8)?,
        bouton_classes: ids("bouton_classes", 16)?,
        reperes: ids("reperes", RELEVE_ACTION_REPERES_MAX)?,
    })
}

/// Ce que la page d'une fiche remet au cœur par une navigation (annulée) vers `https://frogtend.invalid/…` : une
/// liste FERMÉE.
#[derive(Debug, Clone, PartialEq)]
pub enum RemiseActionLuna {
    /// `luna-action-etat#<boutique>-<etat>-<relie>` : la lecture de la fiche (mode « fiche »).
    Etat(LectureFiche),
    /// `luna-action-controle#<boutique>-<etat>-<relie>` : la lecture de la fiche RECHARGÉE (mode « contrôle »).
    Controle(LectureFiche),
    /// `luna-action-clique#1` : le seul clic a été fait.
    Clique,
    /// `luna-action-releve#<base64url>` : le relevé d'après le clic.
    Releve(ReleveActionLuna),
    /// `luna-action-absent#<étape>` (caractères sûrs), ou une remise de forme inattendue.
    Absent(String),
}

/// Une navigation vers `https://frogtend.invalid/luna-action-…` : la remise de la page (que l'appelant ANNULE). Toute
/// autre adresse : `None`. Une remise inconnue ou de forme inattendue : `Absent` (jamais une valeur devinée).
/// Chaque remise porte le NONCE de cette récupération en tête de son ancre (`#<nonce>.<contenu>`) : sans le bon nonce,
/// la remise ne vaut qu'« absent » (une page qui imiterait le script ne peut rien faire croire, seulement arrêter).
pub fn lire_remise_action_luna(url: &tauri::Url, nonce: &str) -> Option<RemiseActionLuna> {
    if url.scheme() != "https" || url.host_str() != Some("frogtend.invalid") || url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let ancre = url.fragment().unwrap_or("");
    let f = match ancre.split_once('.') {
        Some((n, reste)) if nonce_valide(nonce) && n == nonce => reste,
        _ => return Some(RemiseActionLuna::Absent("nonce-absent-ou-faux".into())),
    };
    Some(match url.path() {
        "/luna-action-etat" => lire_lecture_fiche(f).map_or_else(|| RemiseActionLuna::Absent("etat-de-forme-inattendue".into()), RemiseActionLuna::Etat),
        "/luna-action-controle" => lire_lecture_fiche(f).map_or_else(|| RemiseActionLuna::Absent("controle-de-forme-inattendue".into()), RemiseActionLuna::Controle),
        "/luna-action-clique" if f == "1" => RemiseActionLuna::Clique,
        "/luna-action-clique" => RemiseActionLuna::Absent("clic-de-forme-inattendue".into()),
        "/luna-action-releve" => lire_releve_action(f).map_or_else(|| RemiseActionLuna::Absent("releve-de-forme-inattendue".into()), RemiseActionLuna::Releve),
        "/luna-action-absent" => RemiseActionLuna::Absent(etape_sure(f)),
        _ => RemiseActionLuna::Absent("remise-inconnue".into()),
    })
}

// ───────────────────────────── La machine d'état ─────────────────────────────

/// Le résultat d'une récupération, remis à l'interface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResultatLuna {
    /// Prouvé par la fiche rechargée : « Récupéré » et plus aucun bouton « Obtenir ».
    Recupere,
    /// La fiche disait déjà « Récupéré » (aucun clic).
    DejaRecupere,
    /// Offre Epic, compte Epic pas relié : « Ce jeu se récupère sur Epic » (aucun clic, aucun lien ouvert).
    EpicNonRelie,
    /// La fiche dit GOG ou Legacy : Frogtend ne sait pas encore (aucun clic).
    AutreBoutique,
    Expiree,
    Deconnecte,
    PageChangee,
    /// Après le clic, Luna a demandé quelque chose d'inconnu (boîte, champ, second bouton), ou la preuve manque :
    /// rien d'autre n'a été fait.
    EtapeInconnue,
    Delai,
    Annule,
    HorsLigne,
}

impl ResultatLuna {
    /// Le code remis à l'interface.
    pub fn code(&self) -> &'static str {
        match self {
            ResultatLuna::Recupere => "recupere",
            ResultatLuna::DejaRecupere => "deja_recupere",
            ResultatLuna::EpicNonRelie => "epic_non_relie",
            ResultatLuna::AutreBoutique => "autre_boutique",
            ResultatLuna::Expiree => "expiree",
            ResultatLuna::Deconnecte => "deconnecte",
            ResultatLuna::PageChangee => "page_changee",
            ResultatLuna::EtapeInconnue => "etape_inconnue",
            ResultatLuna::Delai => "delai",
            ResultatLuna::Annule => "annule",
            ResultatLuna::HorsLigne => "hors_ligne",
        }
    }
}

/// Où en est la récupération.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhaseLuna {
    /// La fiche est lue (aucun clic).
    Lecture,
    /// Le clic est demandé à la page ; on attend « cliqué ».
    Clic,
    /// Cliqué : on attend le relevé de la page.
    Releve,
    /// La fiche est rechargée en mode contrôle : on attend sa lecture.
    Controle,
    Finie,
}

/// Ce que le cœur fait après une remise.
#[derive(Debug, Clone, PartialEq)]
pub enum SuiteActionLuna {
    Attendre,
    /// Demander LE clic à la page (une seule fois).
    Cliquer,
    /// Recharger la fiche en mode contrôle.
    Controler,
    /// Fini : le résultat et son motif pour le journal (identifiant sûr).
    Fini(ResultatLuna, &'static str),
}

/// La machine d'état d'une récupération (pure, testée). Une remise hors de sa phase vaut « absent » (fin, page
/// changée) ; deux « cliqué » = échec ; le succès ne vient QUE de la lecture de contrôle.
#[derive(Debug)]
pub struct ActionLuna {
    phase: PhaseLuna,
    clics: u8,
    /// La lecture de la fiche (avant tout clic).
    pub lecture: Option<LectureFiche>,
    /// La lecture de la fiche rechargée.
    pub controle: Option<LectureFiche>,
    /// Le relevé d'après le clic.
    pub releve: Option<ReleveActionLuna>,
    /// Pourquoi la page a refusé le clic (identifiant sûr remis par le script : « mot-interdit-r3-n1 »…), pour le
    /// relevé seulement.
    pub refus: Option<String>,
    /// Lot LU2b-2 : l'étape « absent » remise (identifiant sûr, `etape_sure`), QUELLE QUE SOIT la phase (lecture, clic,
    /// relevé, contrôle), pour le relevé et le journal. Diagnostic seulement : ne change jamais la règle de preuve.
    pub etape: Option<String>,
}

impl Default for ActionLuna {
    fn default() -> Self {
        ActionLuna { phase: PhaseLuna::Lecture, clics: 0, lecture: None, controle: None, releve: None, refus: None, etape: None }
    }
}

/// Le motif d'une remise « absent » selon la phase où elle arrive (lot LU2b-2 : jamais un « absent » sans sa phase).
fn motif_absent(phase: PhaseLuna) -> &'static str {
    match phase {
        PhaseLuna::Lecture => "absent-en-lecture",
        PhaseLuna::Clic => "clic-refuse-par-la-page",
        PhaseLuna::Releve => "absent-en-releve",
        PhaseLuna::Controle => "absent-en-controle",
        PhaseLuna::Finie => "absent",
    }
}

impl ActionLuna {
    pub fn phase(&self) -> PhaseLuna {
        self.phase
    }

    /// Le nombre de clics vus (0 ou 1).
    pub fn clics(&self) -> u8 {
        self.clics
    }

    /// La boutique confirmée par la fiche (lecture, sinon contrôle), si elle est connue.
    pub fn boutique_confirmee(&self) -> Option<&'static str> {
        [self.lecture, self.controle].into_iter().flatten().map(|l| l.boutique).find(|b| BOUTIQUES_CONFIRMEES.contains(b))
    }

    fn finir(&mut self, r: ResultatLuna, motif: &'static str) -> SuiteActionLuna {
        self.phase = PhaseLuna::Finie;
        // Relecture I2 : après UN clic, tout autre résultat que « récupéré » (prouvé) est une étape inconnue — jamais
        // « page changée », « délai » ou « annulé », qui laisseraient croire que rien n'a été fait.
        let r = if self.clics > 0 && r != ResultatLuna::Recupere { ResultatLuna::EtapeInconnue } else { r };
        SuiteActionLuna::Fini(r, motif)
    }

    /// Une fin venue de l'extérieur de la page (délai, annulation, fenêtre perdue).
    pub fn arreter(&mut self, r: ResultatLuna, motif: &'static str) -> SuiteActionLuna {
        self.finir(r, motif)
    }

    pub fn recevoir(&mut self, r: RemiseActionLuna) -> SuiteActionLuna {
        use RemiseActionLuna as R;
        if self.phase == PhaseLuna::Finie {
            return SuiteActionLuna::Fini(ResultatLuna::PageChangee, "remise-apres-la-fin");
        }
        match (self.phase, r) {
            (_, R::Absent(e)) if e == "deconnecte" => {
                self.etape = Some("deconnecte".into());
                self.finir(ResultatLuna::Deconnecte, "deconnecte")
            }
            (PhaseLuna::Clic, R::Absent(e)) => {
                let e = etape_sure(&e);
                self.refus = Some(e.clone());
                self.etape = Some(e);
                self.finir(ResultatLuna::PageChangee, motif_absent(PhaseLuna::Clic))
            }
            // Lot LU2b-2 (essai du 23/12) : l'étape est GARDÉE dans toutes les phases, et le motif dit la phase ; le
            // résultat ne change pas (après un clic, `finir` en fait toujours une étape inconnue, « à vérifier »).
            (phase, R::Absent(e)) => {
                self.etape = Some(etape_sure(&e));
                self.finir(ResultatLuna::PageChangee, motif_absent(phase))
            }
            (PhaseLuna::Lecture, R::Etat(l)) => {
                self.lecture = Some(l);
                match (l.boutique, l.etat, l.relie) {
                    (_, "recupere", _) => self.finir(ResultatLuna::DejaRecupere, "deja-recupere"),
                    (_, "expiree", _) => self.finir(ResultatLuna::Expiree, "expiree"),
                    ("gog" | "legacy", _, _) => self.finir(ResultatLuna::AutreBoutique, "autre-boutique"),
                    ("epic", "a_recuperer", false) => self.finir(ResultatLuna::EpicNonRelie, "epic-non-relie"),
                    ("amazon", "a_recuperer", _) | ("epic", "a_recuperer", true) => {
                        self.phase = PhaseLuna::Clic;
                        SuiteActionLuna::Cliquer
                    }
                    _ => self.finir(ResultatLuna::PageChangee, "fiche-non-reconnue"),
                }
            }
            (PhaseLuna::Clic, R::Clique) => {
                self.clics += 1;
                self.phase = PhaseLuna::Releve;
                SuiteActionLuna::Attendre
            }
            (_, R::Clique) if self.clics > 0 => self.finir(ResultatLuna::EtapeInconnue, "deux-clics"),
            (PhaseLuna::Releve, R::Releve(rel)) => {
                // Une boîte, un champ de saisie ou un bouton cible encore là sans « Récupéré » : une étape que Frogtend
                // ne connaît pas. Il ne fait RIEN de plus.
                let inconnue = rel.dialogues > rel.dialogues_avant || rel.champs > rel.champs_avant || (rel.cibles > 0 && !rel.succes);
                self.releve = Some(rel);
                if inconnue {
                    self.finir(ResultatLuna::EtapeInconnue, "etape-apres-le-clic")
                } else {
                    self.phase = PhaseLuna::Controle;
                    SuiteActionLuna::Controler
                }
            }
            (PhaseLuna::Controle, R::Controle(l)) => {
                self.controle = Some(l);
                // La seule preuve : « Récupéré » ET plus aucun bouton « Obtenir » (le script ne dit « recupere » qu'à
                // ces deux conditions), d'une fiche rechargée après UN clic.
                // Et le relevé d'après le clic a vu « Récupéré » APPARAÎTRE dans la carte du bouton cliqué (relecture R1 du
                // 21/12 : une marque d'une autre offre sur une page courte ne suffit plus).
                if l.etat == "recupere" && self.clics == 1 && self.releve.as_ref().is_some_and(|r| r.succes) {
                    self.finir(ResultatLuna::Recupere, "prouve-par-le-controle")
                } else {
                    self.finir(ResultatLuna::EtapeInconnue, "controle-sans-preuve")
                }
            }
            // Toute autre remise hors de sa phase (un « cliqué » sans demande, un relevé avant le clic, une lecture de
            // contrôle sans rechargement…) : comme « absent ».
            _ => self.finir(ResultatLuna::PageChangee, "remise-hors-phase"),
        }
    }
}

// ───────────────────────────── Le script et ses modes ─────────────────────────────

/// Le script d'une page chargée : le mode (« fiche », « releve », sinon « controle ») et le nonce de la récupération
/// sont écrits DANS la fermeture du script (jamais dans une variable globale que la page pourrait lire ou poser). Un
/// nonce mal formé n'est jamais écrit (le script reste alors muet : toute remise sans nonce vaut « absent »).
pub fn script_luna_action(mode: &str, nonce: &str) -> String {
    let m = match mode {
        "fiche" => "fiche",
        "releve" => "releve",
        _ => "controle",
    };
    let n = if nonce_valide(nonce) { nonce } else { "" };
    // Les déclarations exactes (le commentaire d'en-tête du script cite aussi les marqueurs).
    SCRIPT_LUNA_RECUPERER
        .replacen("const MODE_INJECTE = '__FROGTEND_MODE__';", &format!("const MODE_INJECTE = '{m}';"), 1)
        .replacen("const NONCE = '__FROGTEND_NONCE__';", &format!("const NONCE = '{n}';"), 1)
}

// ───────────────────────────── L'annulation ─────────────────────────────

/// Le drapeau d'annulation de LA récupération en cours (une seule à la fois : le verrou de Luna), avec le profil à qui
/// elle appartient : seul ce profil peut l'arrêter (relecture M4).
pub struct AnnulationLuna(Mutex<Option<(String, Arc<AtomicBool>)>>);

impl AnnulationLuna {
    pub const fn new() -> Self {
        AnnulationLuna(Mutex::new(None))
    }

    /// Ouvre le drapeau d'une récupération du profil `profil` ; rendu (effacé) par la garde.
    pub fn ouvrir(&self, profil: &str) -> GardeAnnulationLuna<'_> {
        let d = Arc::new(AtomicBool::new(false));
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Some((profil.to_string(), d.clone()));
        GardeAnnulationLuna { place: self, drapeau: d }
    }

    /// Demande l'arrêt de la récupération en cours de CE profil ; `false` : rien en cours pour lui (sans effet).
    pub fn annuler(&self, profil: &str) -> bool {
        match self.0.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            Some((p, d)) if p == profil => {
                d.store(true, Ordering::SeqCst);
                true
            }
            _ => false,
        }
    }
}

impl Default for AnnulationLuna {
    fn default() -> Self {
        Self::new()
    }
}

/// La garde du drapeau d'une récupération : efface SON drapeau à la fin (jamais celui d'une autre).
pub struct GardeAnnulationLuna<'a> {
    place: &'a AnnulationLuna,
    drapeau: Arc<AtomicBool>,
}

impl GardeAnnulationLuna<'_> {
    pub fn drapeau(&self) -> Arc<AtomicBool> {
        self.drapeau.clone()
    }
}

impl Drop for GardeAnnulationLuna<'_> {
    fn drop(&mut self) {
        let mut p = self.place.0.lock().unwrap_or_else(|e| e.into_inner());
        if p.as_ref().is_some_and(|(_, d)| Arc::ptr_eq(d, &self.drapeau)) {
            *p = None;
        }
    }
}

// ───────────────────────────── La liste gardée et le relevé ─────────────────────────────

/// Note le résultat dans la liste gardée, pour CETTE offre seulement (même adresse) : la boutique confirmée ; après
/// un succès PROUVÉ (ou « déjà récupéré » lu sur la fiche), l'offre passe en « récupérée » ; Epic pas relié est gardé.
/// Rend vrai si la liste a changé.
pub fn noter_resultat_luna(l: &mut ListeLuna, lien: &str, r: ResultatLuna, boutique: Option<&str>) -> bool {
    let Some(o) = l.offres.iter_mut().find(|o| o.lien.as_deref() == Some(lien)) else { return false };
    let avant = o.clone();
    if let Some(b) = boutique.filter(|b| BOUTIQUES_CONFIRMEES.contains(b)) {
        o.boutique_confirmee = Some(b.to_string());
    }
    match r {
        ResultatLuna::Recupere | ResultatLuna::DejaRecupere => {
            o.etat = "recupere".into();
            o.epic_non_relie = false;
        }
        ResultatLuna::EpicNonRelie => o.epic_non_relie = true,
        _ => {}
    }
    *o != avant
}

/// Après une nouvelle LECTURE des offres : les confirmations gardées (boutique confirmée, Epic pas relié) sont
/// reportées sur les offres de même adresse (une lecture de la page ne les connaît pas).
pub fn reporter_confirmations(ancienne: Option<&ListeLuna>, nouvelle: &mut ListeLuna) {
    let Some(a) = ancienne else { return };
    for o in nouvelle.offres.iter_mut() {
        let Some(lien) = o.lien.as_deref() else { continue };
        if let Some(x) = a.offres.iter().find(|x| x.lien.as_deref() == Some(lien)) {
            if o.boutique_confirmee.is_none() {
                o.boutique_confirmee = x.boutique_confirmee.clone().filter(|b| BOUTIQUES_CONFIRMEES.contains(&b.as_str()));
            }
            // « Compte Epic non relié » n'est PAS reporté (décision du 20/12) : la personne a pu relier son compte
            // depuis ; une nouvelle lecture redonne sa chance à « Récupérer », et la fiche le redira si besoin.
        }
    }
}

/// Le fichier du relevé d'une récupération (diagnostic seulement : jamais montré, jamais journalisé).
pub fn fichier_releve_recuperation(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("luna-recuperation-releve.json")
}

/// Le relevé écrit après une récupération (remplacé à chaque fois).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ReleveRecuperationLuna {
    pub lu_le: u64,
    pub resultat: String,
    pub motif: String,
    /// La lecture de la fiche : [boutique, état, relié].
    pub lecture: Option<(String, String, bool)>,
    pub controle: Option<(String, String, bool)>,
    pub clics: u8,
    /// Pourquoi la page a refusé le clic (identifiant sûr), s'il a été refusé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refus: Option<String>,
    /// Lot LU2b-2 : l'étape « absent » remise, quelle que soit la phase (identifiant sûr).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etape: Option<String>,
    /// Les nouvelles fenêtres que la page a voulu ouvrir (toutes refusées).
    pub fenetres_refusees: u32,
    pub releve: Option<ReleveActionLuna>,
}

impl ReleveRecuperationLuna {
    pub fn depuis(m: &ActionLuna, r: ResultatLuna, motif: &str, lu_le: u64, fenetres_refusees: u32) -> Self {
        let t = |l: &Option<LectureFiche>| l.map(|l| (l.boutique.to_string(), l.etat.to_string(), l.relie));
        ReleveRecuperationLuna {
            lu_le,
            resultat: r.code().into(),
            motif: etape_sure(motif),
            lecture: t(&m.lecture),
            controle: t(&m.controle),
            clics: m.clics,
            refus: m.refus.clone(),
            etape: m.etape.clone(),
            fenetres_refusees,
            releve: m.releve.clone(),
        }
    }
}

/// Écrit le relevé d'une récupération (atomique) ; rend la ligne du JOURNAL, sans aucun champ du relevé.
pub fn ecrire_releve_recuperation(dossier_profil: &Path, profil: &str, r: &ReleveRecuperationLuna) -> String {
    match ecrire_json_atomique(&fichier_releve_recuperation(dossier_profil), r) {
        Ok(()) => format!("récupération Luna (profil {profil}) : relevé écrit"),
        Err(_) => format!("récupération Luna (profil {profil}) : relevé impossible à écrire"),
    }
}

// ───────────────────────────── Lot LU2b-2 : « Tout prendre », le journal ─────────────────────────────

/// Les compteurs d'un passage de « Tout prendre », remis par l'interface pour le JOURNAL : des nombres seulement
/// (jamais un titre, un nom de compte ni une adresse ; chaque offre est déjà journalisée par son identifiant opaque).
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CompteursLotLuna {
    pub offres: u32,
    pub amazon: u32,
    pub epic: u32,
    pub recuperees: u32,
    pub envoyees_epic: u32,
    pub deja: u32,
    pub a_verifier: u32,
    /// Les offres Epic dont le compte Epic n'est pas relié à Amazon (comptées à part, relecture du 23/12).
    pub epic_a_relier: u32,
    pub a_la_main: u32,
    pub echecs: u32,
    pub non_tentees: u32,
}

/// Les étapes d'un passage, liste FERMÉE (`luna.svelte.ts`, `EtapeLotLuna`).
pub const ETAPES_LOT_LUNA: [&str; 6] = ["debut", "termine", "arret-demande", "arret-signal", "arret-profil", "arret-occupe"];

/// La ligne du journal d'un passage (pure, testée) ; `None` pour une étape hors de la liste fermée. Les nombres sont
/// plafonnés (un passage en prend 10 au plus).
pub fn ligne_journal_lot(profil: &str, etape: &str, c: &CompteursLotLuna) -> Option<String> {
    let etape = ETAPES_LOT_LUNA.iter().find(|e| **e == etape)?;
    let n = |x: u32| x.min(1000);
    Some(format!(
        "récupération Luna (profil {profil}) : « Tout prendre », {etape} ; {} offre(s) (amazon {}, epic {}) ; récupérées {}, envoyées à Epic {}, déjà prises {}, à vérifier {}, Epic à relier {}, à la main {}, échecs {}, pas essayées {}",
        n(c.offres),
        n(c.amazon),
        n(c.epic),
        n(c.recuperees),
        n(c.envoyees_epic),
        n(c.deja),
        n(c.a_verifier),
        n(c.epic_a_relier),
        n(c.a_la_main),
        n(c.echecs),
        n(c.non_tentees)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const UUID: &str = "0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b";

    fn fiche(nom: &str) -> String {
        format!("https://luna.amazon.fr/claims/{nom}/dp/amzn1.pg.item.{UUID}")
    }

    fn url(s: &str) -> tauri::Url {
        tauri::Url::parse(s).unwrap()
    }

    fn b64(o: &[u8]) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut s = String::new();
        for bloc in o.chunks(3) {
            let n = (bloc[0] as u32) << 16 | (*bloc.get(1).unwrap_or(&0) as u32) << 8 | *bloc.get(2).unwrap_or(&0) as u32;
            for i in 0..=bloc.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        s
    }

    fn offre(nom: &str, boutique: &str, etat: &str) -> OffreLuna {
        let lien = fiche(nom);
        OffreLuna {
            titre: format!("Jeu {nom}"),
            image: None,
            boutique: boutique.into(),
            etat: etat.into(),
            boutique_supposee: boutique_supposee_luna(&lien).map(String::from),
            lien: Some(lien),
            date_limite: None,
            boutique_confirmee: None,
            epic_non_relie: false,
        }
    }

    #[test]
    fn la_boutique_supposee_vient_du_suffixe_de_l_adresse() {
        assert_eq!(boutique_supposee_luna(&fiche("the-coma-2b-epic")), Some("epic"));
        assert_eq!(boutique_supposee_luna(&fiche("jeu-gog")), Some("gog"));
        assert_eq!(boutique_supposee_luna(&fiche("arcadia-fallen-aga")), Some("amazon"));
        assert_eq!(boutique_supposee_luna(&fiche("jeu-legacy")), Some("legacy"));
        assert_eq!(boutique_supposee_luna(&fiche("JEU-EPIC")), Some("epic"));
        // Sans indice : rien (jamais deviné).
        for sans in [fiche("jeu"), fiche("jeu-steam"), fiche("epic"), "https://luna.amazon.fr/claims/home".into(), "https://luna.amazon.fr/".into(), "pas une adresse".into()] {
            assert_eq!(boutique_supposee_luna(&sans), None, "{sans}");
        }
        // Même sur une adresse de forme courte (relevé de LU1 : /claims/<nom>/dp/<autre>).
        assert_eq!(boutique_supposee_luna("https://luna.amazon.fr/claims/jeu-epic/dp/AMZN1"), Some("epic"));
    }

    #[test]
    fn la_boutique_effective_prefere_la_confirmee_puis_la_sure_puis_la_supposee() {
        let mut o = offre("jeu-epic", "inconnue", "a_recuperer");
        assert_eq!(boutique_effective(&o), Some("epic"), "supposée");
        o.boutique = "amazon".into();
        assert_eq!(boutique_effective(&o), Some("amazon"), "sûre");
        o.boutique_confirmee = Some("gog".into());
        assert_eq!(boutique_effective(&o), Some("gog"), "confirmée");
        o.boutique_confirmee = Some("steam".into());
        assert_eq!(boutique_effective(&o), Some("amazon"), "une confirmée inconnue est ignorée");
        let l = offre("jeu", "luna", "jouer");
        assert_eq!(boutique_effective(&l), None);
    }

    #[test]
    fn la_liste_blanche_d_action_est_liee_a_la_fiche_demandee() {
        use NavigationActionLuna::*;
        let attendue = url(&fiche("the-coma-2b-epic"));
        let n = |s: &str| navigation_luna_action(&url(s), &attendue);
        // La fiche demandée, avec ou sans paramètres : permise.
        for ok in [fiche("the-coma-2b-epic"), format!("{}?ref_=x", fiche("the-coma-2b-epic")), fiche("the-coma-2b-epic").replace("luna.amazon.fr", "LUNA.amazon.fr")] {
            assert_eq!(n(&ok), Permise, "{ok}");
        }
        for deco in ["https://www.amazon.fr/ap/signin?openid=1", "https://www.amazon.com/ap/mfa", "https://luna.amazon.fr/ap/signin"] {
            assert_eq!(n(deco), Deconnecte, "{deco}");
        }
        for refus in [
            // Une AUTRE offre (redirection comprise), même sur le même site : refusée.
            fiche("autre-jeu-epic"),
            fiche("the-coma-2b-epic").replace("0f1e2d3c", "1f1e2d3c"),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "luna.amazon.com"),
            "https://luna.amazon.fr/claims/home".into(),
            "https://www.amazon.fr/gp/buy/spc/handlers/display.html".into(),
            "https://www.amazon.fr/gp/prime/pipeline/membersignup".into(),
            "https://www.amazon.fr/checkout/entry".into(),
            "https://www.amazon.fr/".into(),
            "https://luna.amazon.fr/".into(),
            "https://luna.amazon.fr/subscriptions/prime".into(),
            format!("{}/suite", fiche("the-coma-2b-epic")),
            "https://www.epicgames.com/id/authorize?client_id=x".into(),
            "https://store.epicgames.com/fr/p/jeu".into(),
            "https://login.gog.com/auth".into(),
            "https://www.gog.com/fr/redeem".into(),
            "https://gaming.amazon.com/home".into(),
            fiche("the-coma-2b-epic").replace("https", "http"),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "luna.amazon.fr:8443"),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "moi@luna.amazon.fr"),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "moi:mdp@luna.amazon.fr"),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "evil.luna.amazon.fr"),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "luna.amazon.fr.evil.example"),
            // Relecture M9 : point final, punycode, chemin encodé autrement.
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "luna.amazon.fr."),
            fiche("the-coma-2b-epic").replace("luna.amazon.fr", "xn--luna-9ua.amazon.fr"),
            fiche("the-coma-2b-epic").replace("/claims/the", "/claims/%74he"),
            "https://luna.amazon.fr/claims/%68ome".into(),
            "https://frogtend.invalid/luna-action-clique#1".into(),
            "about:blank".into(),
            "file:///C:/Windows/".into(),
        ] {
            assert_eq!(n(&refus), Refusee, "{refus}");
        }
        // Elle n'est PAS la liste de la lecture : celle-ci accepte tout site d'Amazon.
        for u in ["https://www.amazon.fr/gp/buy/spc", "https://www.amazon.fr/", "https://luna.amazon.fr/claims/home"] {
            assert!(crate::gratuits::navigation_luna(&url(u)), "{u}");
            assert_ne!(n(u), Permise, "{u}");
        }
        // L'injection : seulement sur la fiche demandée.
        assert!(est_la_fiche_attendue(&url(&fiche("the-coma-2b-epic")), &attendue));
        assert!(!est_la_fiche_attendue(&url(&fiche("autre-jeu-epic")), &attendue), "une autre offre n'est jamais la fiche");
        assert!(!est_la_fiche_attendue(&url("https://luna.amazon.fr/claims/home"), &attendue));
    }

    #[test]
    fn le_mode_du_script_et_l_acceptation_des_remises_sont_purs() {
        assert_eq!(mode_script(0), "fiche");
        assert_eq!(mode_script(1), "releve");
        assert_eq!(mode_script(2), "controle");
        assert_eq!(mode_script(9), "controle");
        assert_eq!(accepter_remise(false, RemiseActionLuna::Clique), None);
        assert_eq!(accepter_remise(true, RemiseActionLuna::Clique), Some(RemiseActionLuna::Clique));
        let attendue = url(&fiche("jeu-aga"));
        let clic = url("https://frogtend.invalid/luna-action-clique#NONCE.1".replace("NONCE", NONCE_TEST).as_str());
        // Une remise : toujours annulée ; transmise seulement depuis la fiche attendue.
        assert_eq!(decider_navigation(&clic, &attendue, true, NONCE_TEST), (false, Some(RemiseActionLuna::Clique)));
        assert_eq!(decider_navigation(&clic, &attendue, false, NONCE_TEST), (false, None), "pas depuis une autre page");
        // Mauvais nonce : seulement « absent ».
        assert_eq!(decider_navigation(&clic, &attendue, true, &NONCE_TEST.replace('0', "f")), (false, Some(RemiseActionLuna::Absent("nonce-absent-ou-faux".into()))));
        // Une navigation : permise vers la fiche, sinon annulée et transmise comme fin.
        assert_eq!(decider_navigation(&attendue, &attendue, false, NONCE_TEST), (true, None));
        assert_eq!(decider_navigation(&url(&fiche("autre-aga")), &attendue, true, NONCE_TEST), (false, Some(RemiseActionLuna::Absent("page-inattendue-luna-autre-fiche".into()))));
        assert_eq!(decider_navigation(&url("https://www.amazon.fr/ap/signin"), &attendue, true, NONCE_TEST), (false, Some(RemiseActionLuna::Absent("deconnecte".into()))));
        // Le nonce : 32 chiffres hexadécimaux, jamais deux fois le même.
        let (a, b) = (nouveau_nonce(), nouveau_nonce());
        assert!(nonce_valide(&a) && nonce_valide(&b) && a != b);
    }

    #[test]
    fn la_fiche_et_son_identifiant_sont_stricts() {
        assert!(page_fiche_luna(&url(&fiche("jeu-epic"))));
        assert!(!page_fiche_luna(&url("https://luna.amazon.fr/claims/home")));
        assert!(!page_fiche_luna(&url(&fiche("jeu-epic").replace("https", "http"))));
        assert!(!chemin_fiche_luna("/claims/-jeu/dp/amzn1.pg.item.0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b"));
        assert!(!chemin_fiche_luna("/claims/jeu/dp/amzn1.pg.item.0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5"));
        assert!(!chemin_fiche_luna("/claims/jeu/dp/amzn1.pg.item.0f1e2d3cX4b5a-6978-8a9b-0c1d2e3f4a5b"));
        assert!(!chemin_fiche_luna("/claims/je u/dp/amzn1.pg.item.0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b"));
        assert_eq!(item_de(&fiche("jeu-epic")), UUID);
        assert_eq!(item_de("https://luna.amazon.fr/claims/home"), "?");
    }

    #[test]
    fn un_lien_hors_de_la_liste_gardee_est_refuse() {
        let l = ListeLuna {
            lu_le: 1,
            prime: Some(true),
            offres: vec![
                offre("jeu-epic", "inconnue", "a_recuperer"),
                offre("jeu-aga", "amazon", "a_recuperer"),
                offre("jeu-gog", "inconnue", "a_recuperer"),
                offre("pris-epic", "inconnue", "recupere"),
                offre("nuage-aga", "luna", "jouer"),
                offre("mystere", "inconnue", "a_recuperer"),
            ],
        };
        assert_eq!(offre_a_recuperer(Some(&l), &fiche("jeu-epic")).unwrap().titre, "Jeu jeu-epic");
        assert_eq!(offre_a_recuperer(Some(&l), &fiche("jeu-aga")).unwrap().titre, "Jeu jeu-aga");
        // L'adresse est reconstruite : paramètres et point final ôtés, puis cherchée dans la liste.
        assert!(offre_a_recuperer(Some(&l), &format!("{}?ref=x", fiche("jeu-epic"))).is_ok());
        // Hors liste, autre hôte, autre forme : refusé.
        for piege in [
            fiche("autre-epic"),
            fiche("jeu-epic").replace("luna.amazon.fr", "luna.amazon.fr.evil.example"),
            fiche("jeu-epic").replace("https", "http"),
            "https://www.amazon.fr/gp/buy/spc".into(),
            "javascript:alert(1)".into(),
            String::new(),
        ] {
            assert!(offre_a_recuperer(Some(&l), &piege).is_err(), "{piege}");
        }
        assert!(offre_a_recuperer(None, &fiche("jeu-epic")).is_err(), "pas de liste gardée");
        // GOG, déjà prise, en nuage, sans boutique : refusé.
        for nom in ["jeu-gog", "pris-epic", "nuage-aga", "mystere"] {
            assert!(offre_a_recuperer(Some(&l), &fiche(nom)).is_err(), "{nom}");
        }
        // Une offre gardée dont l'adresse n'a pas la forme d'une fiche : refusée.
        let mut courte = offre("x-epic", "epic", "a_recuperer");
        courte.lien = Some("https://luna.amazon.fr/claims/x-epic/dp/AMZN1".into());
        let l2 = ListeLuna { lu_le: 1, prime: None, offres: vec![courte] };
        assert!(offre_a_recuperer(Some(&l2), "https://luna.amazon.fr/claims/x-epic/dp/AMZN1").is_err());
        // Epic non relié (vu par une récupération précédente) : refusé, Frogtend ne relie jamais de compte.
        let mut l3 = l.clone();
        l3.offres[0].epic_non_relie = true;
        assert_eq!(offre_a_recuperer(Some(&l3), &fiche("jeu-epic")).unwrap_err(), "Ce jeu se récupère sur Epic : Frogtend ne relie jamais de compte");
        // La version qui rend la liste et l'adresse de la fiche (celle de la LISTE, jamais celle reçue).
        let (_, f) = offre_a_recuperer_dans(Some(l.clone()), &format!("{}?ref=x", fiche("jeu-epic"))).unwrap();
        assert_eq!(f, fiche("jeu-epic"));
        assert!(offre_a_recuperer_dans(Some(l3), &fiche("jeu-epic")).is_err());
    }

    const NONCE_TEST: &str = "0123456789abcdef0123456789abcdef";

    /// Une remise de la page, avec le bon nonce en tête de l'ancre (`chemin#contenu` → `chemin#<nonce>.contenu`).
    fn remise(chemin: &str) -> Option<RemiseActionLuna> {
        let (c, f) = chemin.split_once('#').unwrap_or((chemin, ""));
        lire_remise_action_luna(&url(&format!("https://frogtend.invalid/{c}#{NONCE_TEST}.{f}")), NONCE_TEST)
    }

    fn releve_json() -> serde_json::Value {
        json!({"cibles": 0, "boutons": 12, "champs_avant": 1, "champs": 1, "dialogues_avant": 0, "dialogues": 0, "iframes": 2, "formulaires": 0, "succes": true,
               "bouton_balise": "button", "bouton_reperes": ["FGWPOffer"], "bouton_classes": ["tw-button", "tw-core-button"], "reperes": ["user-dropdown", "FGWPOffer"]})
    }

    #[test]
    fn les_remises_d_action_sont_strictes() {
        use RemiseActionLuna as R;
        assert_eq!(remise("luna-action-etat#epic-a_recuperer-1"), Some(R::Etat(LectureFiche { boutique: "epic", etat: "a_recuperer", relie: true })));
        assert_eq!(remise("luna-action-controle#amazon-recupere-0"), Some(R::Controle(LectureFiche { boutique: "amazon", etat: "recupere", relie: false })));
        assert_eq!(remise("luna-action-clique#1"), Some(R::Clique));
        assert_eq!(remise("luna-action-absent#deconnecte"), Some(R::Absent("deconnecte".into())));
        assert_eq!(remise("luna-action-absent#<script>"), Some(R::Absent("3Cscript3E".into())), "caractères sûrs seulement");
        for piege in [
            "luna-action-etat#epic-a_recuperer",
            "luna-action-etat#steam-a_recuperer-1",
            "luna-action-etat#epic-achete-1",
            "luna-action-etat#epic-a_recuperer-2",
            "luna-action-etat#epic-a_recuperer-1-SebEpicSecret",
            "luna-action-clique",
            "luna-action-clique#2",
            "luna-action-succes#1",
            "luna-entete#1-1-0-0",
            "luna-action-releve#pas-du-json",
        ] {
            assert!(matches!(remise(piege), Some(R::Absent(_))), "{piege}");
        }
        let brute = |s: &str| lire_remise_action_luna(&url(&s.replace("N", NONCE_TEST)), NONCE_TEST);
        assert_eq!(brute("https://luna.amazon.fr/luna-action-clique#N.1"), None);
        assert_eq!(brute("http://frogtend.invalid/luna-action-clique#N.1"), None);
        assert_eq!(brute("https://frogtend.invalid:444/luna-action-clique#N.1"), None);
        // Sans nonce, avec un autre nonce, ou sans nonce attendu valable : « absent », jamais la remise.
        for faux in ["https://frogtend.invalid/luna-action-clique#1", "https://frogtend.invalid/luna-action-clique#ffffffffffffffffffffffffffffffff.1", "https://frogtend.invalid/luna-action-controle#amazon-recupere-0"] {
            assert_eq!(lire_remise_action_luna(&url(faux), NONCE_TEST), Some(RemiseActionLuna::Absent("nonce-absent-ou-faux".into())), "{faux}");
        }
        assert_eq!(lire_remise_action_luna(&url("https://frogtend.invalid/luna-action-clique#.1"), ""), Some(RemiseActionLuna::Absent("nonce-absent-ou-faux".into())));
        // Le relevé : validé champ par champ.
        let bon = releve_json();
        let Some(R::Releve(r)) = remise(&format!("luna-action-releve#{}", b64(bon.to_string().as_bytes()))) else { panic!("relevé refusé") };
        assert_eq!((r.boutons, r.iframes, r.succes, r.bouton_balise.as_str()), (12, 2, true, "button"));
        assert_eq!(r.reperes, vec!["user-dropdown", "FGWPOffer"]);
        let piege = |modif: &dyn Fn(&mut serde_json::Value)| {
            let mut v = releve_json();
            modif(&mut v);
            remise(&format!("luna-action-releve#{}", b64(v.to_string().as_bytes())))
        };
        let refuse = |p: Option<RemiseActionLuna>| matches!(p, Some(R::Absent(e)) if e == "releve-de-forme-inattendue");
        assert!(refuse(piege(&|v| v["texte"] = json!("Envoyer dans votre bibliothèque Epic Games Store : SebEpicSecret"))), "clé inconnue");
        assert!(refuse(piege(&|v| {
            v.as_object_mut().unwrap().remove("iframes");
        })), "clé manquante");
        assert!(refuse(piege(&|v| v["reperes"] = json!(["bonjour Sébastien !"]))), "repère qui n'est pas un identifiant");
        assert!(refuse(piege(&|v| v["reperes"] = json!(["https://evil.example/?jeton=1"]))));
        assert!(refuse(piege(&|v| v["reperes"] = json!(vec!["x"; 41]))), "trop de repères");
        assert!(refuse(piege(&|v| v["boutons"] = json!(-1))));
        assert!(refuse(piege(&|v| v["boutons"] = json!(1_000_000))));
        assert!(refuse(piege(&|v| v["bouton_balise"] = json!("input"))));
        assert!(refuse(piege(&|v| v["succes"] = json!(1))));
    }

    fn etat(b: &'static str, e: &'static str, r: bool) -> RemiseActionLuna {
        RemiseActionLuna::Etat(LectureFiche { boutique: b, etat: e, relie: r })
    }

    fn controle(b: &'static str, e: &'static str) -> RemiseActionLuna {
        RemiseActionLuna::Controle(LectureFiche { boutique: b, etat: e, relie: false })
    }

    fn releve(modif: impl Fn(&mut ReleveActionLuna)) -> RemiseActionLuna {
        let mut r = ReleveActionLuna { succes: true, ..Default::default() };
        modif(&mut r);
        RemiseActionLuna::Releve(r)
    }

    #[test]
    fn un_controle_recupere_sans_marque_apparue_apres_le_clic_ne_prouve_rien() {
        // Relecture R1 du 21/12 : plus de bouton, pas de « Récupéré » apparu dans la carte du bouton cliqué, puis un
        // contrôle « recupere » (une marque d'une autre offre) : jamais « récupéré ».
        let mut m = ActionLuna::default();
        assert_eq!(m.recevoir(etat("epic", "a_recuperer", true)), SuiteActionLuna::Cliquer);
        assert_eq!(m.recevoir(RemiseActionLuna::Clique), SuiteActionLuna::Attendre);
        assert_eq!(m.recevoir(releve(|r| r.succes = false)), SuiteActionLuna::Controler);
        assert_eq!(m.recevoir(controle("epic", "recupere")), SuiteActionLuna::Fini(ResultatLuna::EtapeInconnue, "controle-sans-preuve"));
    }

    #[test]
    fn la_machine_d_etat_ne_clique_qu_une_fois_et_ne_croit_que_le_controle() {
        use ResultatLuna::*;
        use SuiteActionLuna::*;
        // Amazon, puis Epic relié : lecture → clic → cliqué → relevé → contrôle → récupéré.
        for (b, r) in [("amazon", false), ("amazon", true), ("epic", true)] {
            let mut m = ActionLuna::default();
            assert_eq!(m.recevoir(etat(b, "a_recuperer", r)), Cliquer, "{b}");
            assert_eq!(m.phase(), PhaseLuna::Clic);
            assert_eq!(m.recevoir(RemiseActionLuna::Clique), Attendre);
            assert_eq!(m.recevoir(releve(|_| {})), Controler);
            assert_eq!(m.recevoir(controle(b, "recupere")), Fini(Recupere, "prouve-par-le-controle"));
            assert_eq!(m.boutique_confirmee(), Some(b));
            assert_eq!(m.clics(), 1);
        }
        // Sans clic : déjà récupéré, expirée, Epic pas relié, GOG / Legacy, fiche non reconnue.
        let fin = |r: RemiseActionLuna| ActionLuna::default().recevoir(r);
        assert!(matches!(fin(etat("epic", "recupere", true)), Fini(DejaRecupere, _)));
        assert!(matches!(fin(etat("amazon", "expiree", false)), Fini(Expiree, _)));
        assert!(matches!(fin(etat("epic", "a_recuperer", false)), Fini(EpicNonRelie, _)));
        assert!(matches!(fin(etat("gog", "a_recuperer", false)), Fini(AutreBoutique, _)));
        assert!(matches!(fin(etat("legacy", "a_recuperer", false)), Fini(AutreBoutique, _)));
        assert!(matches!(fin(etat("inconnue", "a_recuperer", false)), Fini(PageChangee, _)));
        assert!(matches!(fin(etat("amazon", "inconnu", false)), Fini(PageChangee, _)));
        assert!(matches!(fin(RemiseActionLuna::Absent("deconnecte".into())), Fini(Deconnecte, _)));
        assert!(matches!(fin(RemiseActionLuna::Absent("page-inattendue".into())), Fini(PageChangee, _)));
        // Hors phase = absent : un « cliqué » sans demande, un relevé ou un contrôle avant le clic.
        assert!(matches!(fin(RemiseActionLuna::Clique), Fini(PageChangee, "remise-hors-phase")));
        assert!(matches!(fin(releve(|_| {})), Fini(PageChangee, "remise-hors-phase")));
        assert!(matches!(fin(controle("amazon", "recupere")), Fini(PageChangee, "remise-hors-phase")), "succès sans contrôle = échec");
        // Deux « cliqué » : échec.
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        m.recevoir(RemiseActionLuna::Clique);
        assert_eq!(m.recevoir(RemiseActionLuna::Clique), Fini(EtapeInconnue, "deux-clics"));
        // Le clic refusé par la page (bouton pas unique, mot interdit…) : page changée, aucun clic compté.
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        assert_eq!(m.recevoir(RemiseActionLuna::Absent("refus-mot-interdit-r3-n1".into())), Fini(PageChangee, "clic-refuse-par-la-page"));
        assert_eq!(m.clics(), 0);
        // La cause est gardée pour le relevé (identifiant sûr seulement).
        assert_eq!(m.refus.as_deref(), Some("refus-mot-interdit-r3-n1"));
        assert_eq!(ReleveRecuperationLuna::depuis(&m, PageChangee, "clic-refuse-par-la-page", 1, 0).refus.as_deref(), Some("refus-mot-interdit-r3-n1"));
        // Après le clic : une boîte, un champ ou un second bouton sans « Récupéré » = étape inconnue, rien de plus.
        for modif in [
            (|r: &mut ReleveActionLuna| r.dialogues = 1) as fn(&mut ReleveActionLuna),
            |r| r.champs = 1,
            |r| {
                r.cibles = 1;
                r.succes = false;
            },
        ] {
            let mut m = ActionLuna::default();
            m.recevoir(etat("epic", "a_recuperer", true));
            m.recevoir(RemiseActionLuna::Clique);
            assert_eq!(m.recevoir(releve(modif)), Fini(EtapeInconnue, "etape-apres-le-clic"));
        }
        // Un champ DÉJÀ là avant le clic (recherche de l'en-tête) n'est pas une étape nouvelle.
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        m.recevoir(RemiseActionLuna::Clique);
        assert_eq!(
            m.recevoir(releve(|r| {
                r.champs_avant = 1;
                r.champs = 1;
            })),
            Controler
        );
        // Le contrôle sans preuve (encore « à récupérer », ou état inconnu) : étape inconnue, jamais « récupéré ».
        for e in ["a_recuperer", "inconnu", "expiree"] {
            let mut m = ActionLuna::default();
            m.recevoir(etat("amazon", "a_recuperer", false));
            m.recevoir(RemiseActionLuna::Clique);
            m.recevoir(releve(|_| {}));
            assert_eq!(m.recevoir(controle("amazon", e)), Fini(EtapeInconnue, "controle-sans-preuve"), "{e}");
        }
        // Une lecture (mode fiche) pendant le contrôle : hors phase, et après un clic = étape inconnue (relecture I2).
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        m.recevoir(RemiseActionLuna::Clique);
        m.recevoir(releve(|_| {}));
        assert_eq!(m.recevoir(etat("amazon", "recupere", false)), Fini(EtapeInconnue, "remise-hors-phase"));
        // Après la fin : plus rien ne change.
        assert!(matches!(m.recevoir(controle("amazon", "recupere")), Fini(PageChangee, "remise-apres-la-fin")));
        // Une fin de l'extérieur.
        let mut m = ActionLuna::default();
        assert_eq!(m.arreter(Annule, "annule"), Fini(Annule, "annule"));
        assert_eq!(m.phase(), PhaseLuna::Finie);
        // Relecture I2 : APRÈS un clic, tout ce qui n'est pas « récupéré » devient « étape inconnue » (jamais « rien
        // n'a été fait ») : délai, annulation, page changée, déconnexion, contrôle hors phase.
        type Fin = fn(&mut ActionLuna) -> SuiteActionLuna;
        let fins: [(Fin, &str); 5] = [
            (|m| m.arreter(Delai, "delai"), "delai"),
            (|m| m.arreter(Annule, "annule"), "annule"),
            (|m| m.recevoir(RemiseActionLuna::Absent("page-inattendue".into())), "page-inattendue"),
            (|m| m.recevoir(RemiseActionLuna::Absent("deconnecte".into())), "deconnecte"),
            (|m| m.recevoir(controle("amazon", "recupere")), "remise-hors-phase"),
        ];
        for (f, raison) in fins {
            let mut m = ActionLuna::default();
            m.recevoir(etat("amazon", "a_recuperer", false));
            m.recevoir(RemiseActionLuna::Clique);
            assert_eq!(m.clics(), 1);
            assert!(matches!(f(&mut m), Fini(EtapeInconnue, _)), "{raison}");
        }
        // Sans clic, le délai reste un délai.
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        assert_eq!(m.arreter(Delai, "delai"), Fini(Delai, "delai"));
    }

    #[test]
    fn rien_de_la_page_ne_sort_par_debug() {
        let r = ReleveActionLuna { reperes: vec!["SebEpicSecret".into()], bouton_classes: vec!["Secret".into()], ..Default::default() };
        let d = format!("{r:?}");
        assert!(!d.contains("Secret"), "{d}");
        let mut m = ActionLuna::default();
        m.recevoir(etat("epic", "a_recuperer", true));
        m.recevoir(RemiseActionLuna::Clique);
        m.recevoir(RemiseActionLuna::Releve(r));
        assert!(!format!("{m:?}").contains("Secret"));
        assert!(!format!("{:?}", remise("luna-action-absent#Bonjour%20SebEpicSecret")).contains(' '));
        // Le nonce ne sort jamais par Debug.
        assert!(!format!("{:?}", remise("luna-action-clique#1")).contains(NONCE_TEST));
    }

    #[test]
    fn l_annulation_est_un_vrai_drapeau_du_bon_profil() {
        let a = AnnulationLuna::new();
        assert!(!a.annuler("seb"), "rien en cours : sans effet");
        let g = a.ouvrir("seb");
        let d = g.drapeau();
        assert!(!a.annuler("lea"), "un autre profil ne peut pas l'arrêter");
        assert!(!d.load(Ordering::SeqCst));
        assert!(a.annuler("seb"));
        assert!(d.load(Ordering::SeqCst), "le drapeau de LA récupération est levé");
        drop(g);
        assert!(!a.annuler("seb"), "une annulation arrivée après la fin : sans effet");
        // Une garde ancienne n'efface pas le drapeau d'une récupération plus récente.
        let g1 = a.ouvrir("seb");
        let g2 = a.ouvrir("seb");
        drop(g1);
        assert!(a.annuler("seb"));
        assert!(g2.drapeau().load(Ordering::SeqCst));
    }

    #[test]
    fn le_resultat_ne_touche_que_cette_offre_et_les_confirmations_restent() {
        let mut l = ListeLuna { lu_le: 1, prime: Some(true), offres: vec![offre("a-epic", "inconnue", "a_recuperer"), offre("b-aga", "amazon", "a_recuperer")] };
        let a = fiche("a-epic");
        assert!(noter_resultat_luna(&mut l, &a, ResultatLuna::EpicNonRelie, Some("epic")));
        assert_eq!((l.offres[0].boutique_confirmee.as_deref(), l.offres[0].epic_non_relie, l.offres[0].etat.as_str()), (Some("epic"), true, "a_recuperer"));
        assert!(noter_resultat_luna(&mut l, &a, ResultatLuna::Recupere, Some("epic")));
        assert_eq!((l.offres[0].etat.as_str(), l.offres[0].epic_non_relie), ("recupere", false));
        // L'autre offre n'a pas bougé.
        assert_eq!(l.offres[1], offre("b-aga", "amazon", "a_recuperer"));
        // Un échec ne la marque jamais récupérée.
        for r in [ResultatLuna::EtapeInconnue, ResultatLuna::PageChangee, ResultatLuna::Delai, ResultatLuna::Annule] {
            let mut x = l.clone();
            noter_resultat_luna(&mut x, &fiche("b-aga"), r, Some("amazon"));
            assert_eq!(x.offres[1].etat, "a_recuperer");
        }
        assert!(!noter_resultat_luna(&mut l, &fiche("absente"), ResultatLuna::Recupere, None));
        // Une nouvelle lecture : les confirmations de boutique sont reportées (même adresse), jamais « Epic non relié ».
        let mut nouvelle = ListeLuna { lu_le: 2, prime: Some(true), offres: vec![offre("b-aga", "amazon", "a_recuperer"), offre("c-epic", "inconnue", "a_recuperer")] };
        let mut ancienne = l.clone();
        ancienne.offres[1].boutique_confirmee = Some("amazon".into());
        ancienne.offres.push(OffreLuna { boutique_confirmee: Some("epic".into()), epic_non_relie: true, ..offre("c-epic", "inconnue", "a_recuperer") });
        reporter_confirmations(Some(&ancienne), &mut nouvelle);
        assert_eq!(nouvelle.offres[0].boutique_confirmee.as_deref(), Some("amazon"));
        assert_eq!((nouvelle.offres[1].boutique_confirmee.as_deref(), nouvelle.offres[1].epic_non_relie), (Some("epic"), false));
    }

    #[test]
    fn le_releve_de_recuperation_est_ecrit_a_part_et_jamais_journalise() {
        let d = tempfile::tempdir().unwrap();
        let mut m = ActionLuna::default();
        m.recevoir(etat("epic", "a_recuperer", true));
        m.recevoir(RemiseActionLuna::Clique);
        m.recevoir(releve(|r| r.reperes = vec!["FGWPOffer".into()]));
        let r = ReleveRecuperationLuna::depuis(&m, ResultatLuna::EtapeInconnue, "controle sans preuve", 5, 2);
        let ligne = ecrire_releve_recuperation(d.path(), "seb", &r);
        assert_eq!(ligne, "récupération Luna (profil seb) : relevé écrit");
        assert!(!ligne.contains("FGWPOffer"));
        let f = fichier_releve_recuperation(d.path());
        assert_eq!(f, d.path().join("gratuits").join("luna-recuperation-releve.json"));
        let relu: ReleveRecuperationLuna = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!(relu.lecture, Some(("epic".into(), "a_recuperer".into(), true)));
        assert_eq!((relu.clics, relu.fenetres_refusees, relu.motif.as_str()), (1, 2, "controlesanspreuve"));
        assert!(!d.path().join("gratuits").join("luna-recuperation-releve.json.provisoire").exists());
    }

    /// Le corps d'une fonction de `commandes.rs` (de sa signature à la fonction suivante).
    fn corps<'a>(source: &'a str, signature: &str) -> &'a str {
        let debut = source.find(signature).unwrap_or_else(|| panic!("{signature} introuvable"));
        let reste = &source[debut + signature.len()..];
        let fin = ["\n#[tauri::command]", "\nasync fn ", "\nfn ", "\npub async fn ", "\nconst "].iter().filter_map(|m| reste.find(m)).min().unwrap_or(reste.len());
        &reste[..fin]
    }

    #[test]
    fn lecture_connexion_et_recuperation_partagent_le_meme_verrou() {
        let s = include_str!("commandes.rs").replace("\r\n", "\n");
        let prise = "crate::gratuits::VerrouLuna::prendre(&VERROU_LUNA)";
        for f in ["pub async fn gratuits_luna_recuperer(", "pub async fn gratuits_luna_lire(", "async fn connexion_luna("] {
            let c = corps(&s, f);
            assert!(c.contains(prise), "{f} prend le verrou de Luna");
            let i = c.find(prise).unwrap();
            assert!(c[i..].contains("fenetre_luna_occupee(") || c[i..].contains("fenetre_luna_au_travail("), "{f} refuse si une fenêtre de Luna est ouverte");
        }
        // Relecture M2 : la fenêtre de connexion est revérifiée APRÈS le verrou (lecture et récupération).
        for f in ["pub async fn gratuits_luna_recuperer(", "pub async fn gratuits_luna_lire("] {
            let c = corps(&s, f);
            let i = c.find(prise).unwrap();
            assert!(c[i..].contains("app.get_webview_window(FENETRE_PRIME).is_some()"), "{f}");
        }
        assert!(corps(&s, "fn fenetre_luna_occupee(").contains("FENETRE_PRIME"));
        // La récupération : le lien passe par la liste gardée ; la fenêtre reste cachée et n'est jamais montrée.
        let r = corps(&s, "pub async fn gratuits_luna_recuperer(");
        assert!(r.contains("crate::luna_action::offre_a_recuperer_dans(crate::gratuits::lire_luna(&dossier), &lien)"));
        assert!(r.contains("if p.id != profil") && r.contains("m.clics()"));
        let a = corps(&s, "pub async fn gratuits_luna_recuperation_annuler(");
        assert!(a.contains("if p.id != profil") && a.contains("ANNULATION_LUNA.annuler(&p.id)"));
        let f = corps(&s, "async fn recuperer_offre_luna(");
        assert!(f.contains(".visible(false)") && !f.contains(".show()") && !f.contains("set_focus"));
        assert!(f.contains("crate::luna_action::decider_navigation(u, &attendue_nav, sur_fiche.load(Ordering::SeqCst), &nonce_nav)"));
        assert!(f.contains("crate::luna_action::est_la_fiche_attendue(charge.url(), &attendue_page)") && !f.contains("page_fiche_luna"));
        assert!(f.contains("crate::luna_action::mode_script(mode_page.load(Ordering::SeqCst))"));
        assert!(!f.contains("crate::gratuits::navigation_luna(u)") && !f.contains("journaliser(&format!(\"{nonce"));
        assert!(f.contains("tauri::webview::NewWindowResponse::Deny") && !f.contains("NewWindowResponse::Allow"));
        assert!(f.contains("attendre_ou_arret(&reception, limite, &arret)"), "un vrai drapeau d'annulation");
        assert!(f.contains("detruire_fenetre(&w)") && !f.contains("w.close()"), "relecture M3 : destroy");
        // Le mode « relevé » est posé AVANT la demande de clic, qui porte le nonce.
        let i = f.find("mode.store(1, Ordering::SeqCst);").unwrap();
        assert!(i < f.find("window.__frogtendLunaCliquer('{nonce_clic}')").unwrap());
    }

    #[test]
    fn le_script_de_recuperation_ne_clique_que_dans_cliquer() {
        let s = SCRIPT_LUNA_RECUPERER.replace("\r\n", "\n");
        // Un seul `.click()`, et dans `cliquer`.
        assert_eq!(s.matches(".click()").count(), 1, "un seul clic dans tout le script");
        let debut = s.find("const cliquer = (b) => {").expect("la fonction cliquer");
        let fin = debut + s[debut..].find("\n  };").expect("fin de cliquer");
        let clic = s.find(".click()").unwrap();
        assert!(debut < clic && clic < fin, "le clic est dans cliquer");
        // Ses garde-fous, dans cliquer.
        let corps = &s[debut..fin];
        for garde in ["MODE !== 'fiche'", "!autorise", "clicFait", "DEJA.has(b)", "DEJA.add(b)", "LIBELLES.includes(libelle(b))", "choisir(cibles()) !== b", "motInterdit(b)", "horsEntete(b)", "visible(b)"] {
            assert!(corps.contains(garde), "{garde}");
        }
        // Ni cookie, ni requête, ni stockage, ni saisie, ni clavier simulé, ni titre de la page.
        for interdit in [
            "document.cookie",
            "fetch(",
            "XMLHttpRequest",
            "localStorage",
            "sessionStorage",
            "indexedDB",
            ".value =",
            ".value=",
            "KeyboardEvent",
            "dispatchEvent",
            "keydown",
            "keypress",
            "document.title",
            "window.open",
            "submit(",
            "window.__frogtendMode",
        ] {
            assert!(!s.contains(interdit), "{interdit}");
        }
        // La remise par navigation annulée, avec le nonce ; le mode « contrôle » par défaut.
        assert!(s.contains("location.replace('https://frogtend.invalid/' + chemin + '#' + NONCE + '.' + fragment)"));
        assert!(s.contains(": 'controle';"));
        // Le mode et le nonce sont écrits DANS la fermeture (une seule fois chacun).
        let f = script_luna_action("fiche", NONCE_TEST);
        assert!(f.contains("const MODE_INJECTE = 'fiche';") && f.contains(&format!("const NONCE = '{NONCE_TEST}';")));
        assert!(!f.contains("= '__FROGTEND_MODE__'") && !f.contains("= '__FROGTEND_NONCE__'"));
        assert!(script_luna_action("releve", NONCE_TEST).contains("const MODE_INJECTE = 'releve';"));
        assert!(script_luna_action("n'importe quoi", NONCE_TEST).contains("const MODE_INJECTE = 'controle';"));
        assert!(script_luna_action("fiche", "pas un nonce'); alert(1); ('").contains("const NONCE = '';"), "un nonce mal formé n'est jamais écrit");
        // La demande de clic : posée non modifiable, et elle exige le nonce.
        assert!(s.contains("Object.defineProperty(window, '__frogtendLunaCliquer', { value: demanderClic, writable: false, configurable: false, enumerable: false })"));
        assert!(s.contains("if (n !== NONCE || demande) return;"));
        // Le libellé exact : jamais « Obtenir » ni « Get » seuls.
        assert!(s.contains("const LIBELLES = ['obtenir le jeu', 'recuperer le jeu', 'get game', 'claim game'];"));
        // La ligne du compte Epic : son DÉBUT suivi de « : » et d'un caractère, sans groupe capturant.
        assert!(s.contains("PREFIXE_EPIC.test(") && s.contains("library)\\s*:\\s*\\S/;") && s.contains("const PREFIXE_EPIC = /^(?:"));
    }

    // ───── Lot LU2b-2 ─────

    /// Une machine arrivée en phase « contrôle » après UN clic dont le relevé a vu le succès (le cas de l'essai réel du
    /// 23/12, Unrailed! sur Epic).
    fn en_controle() -> ActionLuna {
        let mut m = ActionLuna::default();
        assert_eq!(m.recevoir(etat("epic", "a_recuperer", true)), SuiteActionLuna::Cliquer);
        assert_eq!(m.recevoir(RemiseActionLuna::Clique), SuiteActionLuna::Attendre);
        assert_eq!(m.recevoir(releve(|r| r.succes = true)), SuiteActionLuna::Controler);
        assert_eq!(m.phase(), PhaseLuna::Controle);
        m
    }

    #[test]
    fn l_etape_absent_est_gardee_en_phase_controle_sans_changer_la_preuve() {
        use ResultatLuna::*;
        use SuiteActionLuna::*;
        // Essai du 23/12 : la fiche rechargée remet « absent » ; l'étape est gardée, le motif dit la phase, et le
        // résultat reste « étape inconnue » (cliqué sans preuve, « à vérifier »), jamais « récupéré ».
        for etape in ["hors-fiche-luna-sous-la-fiche", "page-inattendue-epic", "erreur-script", "nonce-absent-ou-faux"] {
            let mut m = en_controle();
            assert_eq!(m.recevoir(RemiseActionLuna::Absent(etape.into())), Fini(EtapeInconnue, "absent-en-controle"), "{etape}");
            assert_eq!(m.etape.as_deref(), Some(etape));
            assert_eq!(m.refus, None, "« refus » reste celui du clic seulement");
            let r = ReleveRecuperationLuna::depuis(&m, EtapeInconnue, "absent-en-controle", 1, 0);
            assert_eq!((r.etape.as_deref(), r.motif.as_str(), r.clics), (Some(etape), "absent-en-controle", 1));
        }
        // Une étape de forme quelconque est réduite à des caractères sûrs.
        let mut m = en_controle();
        m.recevoir(RemiseActionLuna::Absent("<b>Seb Secret</b>".into()));
        assert_eq!(m.etape.as_deref(), Some("bSebSecretb"));
        // Les autres phases aussi : lecture, relevé (jamais un « absent » nu).
        let mut m = ActionLuna::default();
        assert_eq!(m.recevoir(RemiseActionLuna::Absent("erreur-script".into())), Fini(PageChangee, "absent-en-lecture"));
        assert_eq!(m.etape.as_deref(), Some("erreur-script"));
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        m.recevoir(RemiseActionLuna::Clique);
        assert_eq!(m.recevoir(RemiseActionLuna::Absent("hors-fiche-about".into())), Fini(EtapeInconnue, "absent-en-releve"));
        assert_eq!(m.etape.as_deref(), Some("hors-fiche-about"));
        // En phase clic : le refus ET l'étape.
        let mut m = ActionLuna::default();
        m.recevoir(etat("amazon", "a_recuperer", false));
        assert_eq!(m.recevoir(RemiseActionLuna::Absent("refus-pas-unique".into())), Fini(PageChangee, "clic-refuse-par-la-page"));
        assert_eq!((m.refus.as_deref(), m.etape.as_deref()), (Some("refus-pas-unique"), Some("refus-pas-unique")));
        // Déconnecté : l'étape aussi.
        let mut m = en_controle();
        assert_eq!(m.recevoir(RemiseActionLuna::Absent("deconnecte".into())), Fini(EtapeInconnue, "deconnecte"));
        assert_eq!(m.etape.as_deref(), Some("deconnecte"));
        // Le succès prouvé ne garde aucune étape (et le relevé n'écrit pas la clé).
        let mut m = en_controle();
        assert_eq!(m.recevoir(controle("epic", "recupere")), Fini(Recupere, "prouve-par-le-controle"));
        assert_eq!(m.etape, None);
        let j = serde_json::to_value(ReleveRecuperationLuna::depuis(&m, Recupere, "prouve-par-le-controle", 1, 0)).unwrap();
        assert!(j.get("etape").is_none());
        // Un ancien relevé, sans la clé, se relit.
        let ancien: ReleveRecuperationLuna = serde_json::from_value(json!({"lu_le": 1, "resultat": "recupere", "motif": "x", "lecture": null, "controle": null, "clics": 1, "fenetres_refusees": 0, "releve": null})).unwrap();
        assert_eq!(ancien.etape, None);
    }

    #[test]
    fn la_forme_d_une_adresse_refusee_ne_dit_jamais_l_adresse() {
        let attendue = url(&fiche("unrailed-epic"));
        let f = |s: &str| forme_adresse(&url(s), &attendue);
        assert_eq!(f(&fiche("unrailed-epic")), "luna-meme-chemin");
        assert_eq!(f(&fiche("autre-jeu-epic")), "luna-autre-fiche");
        assert_eq!(f(&format!("{}/merci", fiche("unrailed-epic"))), "luna-sous-la-fiche");
        assert_eq!(f("https://luna.amazon.fr/claims/home"), "luna-claims");
        assert_eq!(f("https://luna.amazon.fr/"), "luna-autre");
        assert_eq!(f("https://www.amazon.fr/ap/signin"), "amazon-ap");
        assert_eq!(f("https://www.amazon.fr/gp/buy"), "amazon");
        assert_eq!(f("https://store.epicgames.com/fr/p/unrailed"), "epic");
        assert_eq!(f("https://www.gog.com/fr/redeem"), "gog");
        assert_eq!(f("https://evilepicgames.com/"), "autre");
        assert_eq!(f("https://frogtend.invalid/luna-action-controle#x"), "remise");
        assert_eq!(f("about:blank"), "about");
        assert_eq!(f("http://luna.amazon.fr/claims/home"), "non-https");
        // Toujours une étape sûre, et jamais le nom de l'offre.
        for u in [fiche("unrailed-epic"), fiche("autre-jeu-epic"), "https://store.epicgames.com/fr/p/unrailed".into()] {
            let forme = f(&u);
            assert_eq!(etape_sure(forme), forme);
            assert!(!forme.contains("unrailed") && !forme.contains("autre-jeu"), "{forme}");
        }
        // La navigation refusée garde sa forme dans l'étape.
        let (permise, remise) = decider_navigation(&url("https://store.epicgames.com/fr/p/unrailed"), &attendue, true, NONCE_TEST);
        assert!(!permise);
        assert_eq!(remise, Some(RemiseActionLuna::Absent("page-inattendue-epic".into())));
    }

    #[test]
    fn la_trace_des_etapes_est_branchee_dans_la_commande() {
        let s = include_str!("commandes.rs").replace("\r\n", "\n");
        let r = corps(&s, "pub async fn gratuits_luna_recuperer(");
        assert!(r.contains("m.etape.as_deref().map(|e| format!(\" ; étape {e}\"))") && r.contains("({motif}{etape})"), "l'étape au journal");
        let f = corps(&s, "async fn recuperer_offre_luna(");
        assert!(f.contains("crate::luna_action::forme_adresse(charge.url(), &attendue_page)") && f.contains("format!(\"hors-fiche-{forme}\")"));
        let n = corps(&s, "pub async fn gratuits_luna_lot_noter(");
        assert!(n.contains("if p.id != profil") && n.contains("crate::luna_action::ligne_journal_lot(&p.id, &etape, &compteurs)"));
        assert!(include_str!("lib.rs").contains("commandes::gratuits_luna_lot_noter,"));
    }

    #[test]
    fn le_journal_de_tout_prendre_n_a_que_des_nombres_et_une_etape_fermee() {
        let c = CompteursLotLuna { offres: 3, amazon: 2, epic: 1, recuperees: 1, envoyees_epic: 1, a_verifier: 1, epic_a_relier: 2, ..Default::default() };
        let l = ligne_journal_lot("seb", "arret-signal", &c).unwrap();
        assert_eq!(
            l,
            "récupération Luna (profil seb) : « Tout prendre », arret-signal ; 3 offre(s) (amazon 2, epic 1) ; récupérées 1, envoyées à Epic 1, déjà prises 0, à vérifier 1, Epic à relier 2, à la main 0, échecs 0, pas essayées 0"
        );
        assert_eq!(ligne_journal_lot("seb", "Unrailed!", &c), None, "une étape hors liste n'est jamais écrite");
        assert!(ligne_journal_lot("seb", "debut", &CompteursLotLuna { offres: u32::MAX, ..Default::default() }).unwrap().contains("; 1000 offre(s)"));
        // Une clé inconnue (un titre glissé par erreur) : refusée par le cœur.
        assert!(serde_json::from_value::<CompteursLotLuna>(json!({"offres": 1, "titre": "Unrailed!"})).is_err());
        assert!(serde_json::from_value::<CompteursLotLuna>(json!({"offres": 1})).is_err(), "toutes les clés sont exigées");
        // Les mêmes étapes et les mêmes clés que l'interface (leçon du 21/12 : un nom qui traverse se compare).
        let api = include_str!("../../src/lib/api.ts").replace("\r\n", "\n");
        let ligne = api.lines().find(|l| l.starts_with("export type EtapeLotLuna =")).expect("type EtapeLotLuna de l'interface");
        let attendues: Vec<&str> = ligne.split('\'').skip(1).step_by(2).collect();
        assert_eq!(attendues, ETAPES_LOT_LUNA);
        let debut = api.find("export interface CompteursLotLuna {").expect("interface CompteursLotLuna");
        let bloc = &api[debut..debut + api[debut..].find("\n}").unwrap()];
        let cles: Vec<&str> = bloc.lines().skip(1).filter_map(|l| l.trim().split_once(':').map(|(k, _)| k)).filter(|k| !k.starts_with('/') && !k.starts_with('*')).collect();
        assert_eq!(cles, ["offres", "amazon", "epic", "recuperees", "envoyees_epic", "deja", "a_verifier", "epic_a_relier", "a_la_main", "echecs", "non_tentees"]);
        let mut tout = json!({"offres": 0, "amazon": 0, "epic": 0, "recuperees": 0, "envoyees_epic": 0, "deja": 0, "a_verifier": 0, "epic_a_relier": 0, "a_la_main": 0, "echecs": 0, "non_tentees": 0});
        assert!(serde_json::from_value::<CompteursLotLuna>(tout.clone()).is_ok());
        // Les 11 clés exactes PLUS un titre : refusé (deny_unknown_fields), jamais un titre au journal.
        tout["titre"] = json!("Unrailed!");
        assert!(serde_json::from_value::<CompteursLotLuna>(tout).is_err());
    }
}
