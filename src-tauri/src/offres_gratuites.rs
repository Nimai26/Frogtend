//! Les jeux OFFERTS relevés par Firehouse (contrat 1.81, en service le 29/12/2026) : `GET /offres-gratuites` (Epic, GOG,
//! PS Plus, Prime), leurs jaquettes (`/offres-gratuites/jaquette/<clé>`) et l'envoi de la liste Prime lue sur Luna
//! (`POST /offres-gratuites/prime`, accord de Seb du 29/12 : « ok pour fournir la liste »).
//!
//! Règles :
//! - Firehouse relève, Frogtend ne garde que la RÉCUPÉRATION (la session de la personne est dans son navigateur) ;
//! - chaque champ reçu est REVALIDÉ ici (https et hôte exact par boutique, slug Epic, concept PS en chiffres, dates ISO
//!   « Z », listes fermées) : une offre invalide est écartée sans bruit (son nombre seulement au journal) ;
//! - la dernière liste reçue est gardée dans le dossier du PROFIL (comme les autres caches Firehouse : jamais montrée à
//!   un autre profil), avec son `ETag` (304) ; hors ligne ou sur une erreur, elle s'affiche « liste du <date> » ;
//! - PS Plus : seules les pages `https://store.playstation.com/fr-fr/concept/<chiffres>` des offres `essential` en cours
//!   sont visitées (jamais une page de catégorie : l'ancienne listait 2 603 promotions PAYANTES).

use crate::erreurs::{Erreur, Resultat};
use crate::firehouse::{Client, Reponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// La route de la liste.
pub const ROUTE: &str = "/offres-gratuites";
/// La route de l'envoi des offres Prime.
pub const ROUTE_PRIME: &str = "/offres-gratuites/prime";
/// Le début du chemin d'une jaquette (suivi de 24 caractères hexadécimaux).
pub const PREFIXE_JAQUETTE: &str = "/api/jeux/v1/offres-gratuites/jaquette/";

/// Les boutiques de la liste.
pub const BOUTIQUES: [&str; 4] = ["epic", "gog", "psplus", "prime"];
/// Les types d'offre.
pub const TYPES: [&str; 3] = ["jeu", "dlc", "mystere"];
/// Les façons de récupérer une offre.
pub const RECUPERATIONS: [&str; 3] = ["compte", "luna", "code"];
/// Les boutiques cibles d'une offre Prime.
pub const BOUTIQUES_CIBLES: [&str; 5] = ["amazon", "epic", "gog", "legacy", "luna"];
/// Les abonnements (PS Plus : `essential` aujourd'hui ; les autres paliers connus pour ne pas écarter une offre).
pub const ABONNEMENTS: [&str; 4] = ["essential", "extra", "premium", "prime"];
/// Les plateformes reconnues (une autre valeur est seulement oubliée).
pub const PLATEFORMES: [&str; 6] = ["pc", "ps4", "ps5", "luna", "mac", "linux"];

/// Au plus ce nombre d'offres lues dans une réponse (le reste est ignoré).
pub const OFFRES_MAX: usize = 300;
/// Au plus ce nombre de jeux PS Plus visités par passage.
pub const FILE_PSPLUS_MAX: usize = 10;
/// L'envoi des offres Prime : au plus une fois par heure (contrat 1.81 § 9.6).
pub const ENVOI_PRIME_INTERVALLE_S: u64 = 3600;
/// Plafonds du contrat pour l'envoi Prime : 200 offres et 512 Ko.
pub const ENVOI_PRIME_OFFRES_MAX: usize = 200;
pub const ENVOI_PRIME_OCTETS_MAX: usize = 512 * 1024;

/// Les identifiants d'une offre que Frogtend utilise (les autres ne sont pas gardés).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct IdsOffre {
    pub epic_slug: Option<String>,
    pub epic_namespace: Option<String>,
    pub gog_slug: Option<String>,
    pub ps_concept_id: Option<String>,
}

/// Une offre REVALIDÉE.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OffreGratuite {
    pub boutique: String,
    pub titre: String,
    pub ids: IdsOffre,
    /// https, hôte officiel exact de la boutique ; sinon `None`.
    pub url: Option<String>,
    pub debut: Option<String>,
    pub fin: Option<String>,
    pub fin_approx: bool,
    /// La CLÉ de la jaquette (24 hexadécimaux), jamais un chemin reçu.
    pub jaquette: Option<String>,
    #[serde(rename = "type")]
    pub sorte: String,
    pub recuperation: Option<String>,
    pub boutique_cible: Option<String>,
    pub abonnement: Option<String>,
    pub plateformes: Vec<String>,
    pub a_venir: bool,
    pub coffre: bool,
}

/// L'état d'une source chez Firehouse.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct SourceOffres {
    pub ok: bool,
    pub erreur: Option<String>,
    pub releve_le: Option<String>,
}

/// La liste gardée pour le profil (`<profil>/gratuits/offres.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ListeGardee {
    pub etag: Option<String>,
    /// Quand Firehouse l'a servie pour la dernière fois (secondes depuis 1970 ; un 304 compte).
    pub recue_le: u64,
    /// La dernière lecture a échoué (hors ligne, erreur HTTP) : la liste est affichée « liste du <date> ».
    #[serde(default)]
    pub echec: bool,
    pub releve_le: Option<String>,
    pub offres: Vec<OffreGratuite>,
    pub sources: BTreeMap<String, SourceOffres>,
}

fn chiffres(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Une date ISO UTC finissant par « Z » (`AAAA-MM-JJTHH:MM:SS`, fraction de seconde permise), plausible.
pub fn date_iso_z(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 20 || b.len() > 27 || b[b.len() - 1] != b'Z' {
        return false;
    }
    let forme = b[4] == b'-' && b[7] == b'-' && b[10] == b'T' && b[13] == b':' && b[16] == b':';
    let n = |r: std::ops::Range<usize>| -> Option<u32> { std::str::from_utf8(&b[r]).ok().filter(|t| chiffres(t)).and_then(|t| t.parse().ok()) };
    let fraction = &b[19..b.len() - 1];
    let fraction_ok = fraction.is_empty() || (fraction.len() >= 2 && fraction[0] == b'.' && fraction[1..].iter().all(u8::is_ascii_digit));
    match (forme, n(0..4), n(5..7), n(8..10), n(11..13), n(14..16), n(17..19)) {
        (true, Some(_), Some(m), Some(j), Some(h), Some(mi), Some(se)) => fraction_ok && (1..=12).contains(&m) && (1..=31).contains(&j) && h < 24 && mi < 60 && se < 60,
        _ => false,
    }
}

/// Un slug Epic : ASCII, commence par une lettre ou un chiffre, puis lettres, chiffres et tirets (200 au plus).
pub fn slug_epic(s: &str) -> bool {
    s.len() <= 200 && s.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Un slug GOG (lettres, chiffres, `_` et `-`, 200 au plus).
fn slug_gog(s: &str) -> bool {
    s.len() <= 200 && s.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Les hôtes officiels EXACTS d'une boutique (contrat 1.81 § 2).
pub fn hotes_de(boutique: &str) -> &'static [&'static str] {
    match boutique {
        "epic" => &["store.epicgames.com"],
        "gog" => &["www.gog.com"],
        "psplus" => &["store.playstation.com"],
        "prime" => &["luna.amazon.fr", "luna.amazon.com", "gaming.amazon.com"],
        _ => &[],
    }
}

/// Une adresse d'offre permise pour cette boutique : https, hôte exact (jamais un sous-domaine, un port, un identifiant).
pub fn url_permise(boutique: &str, brut: &str) -> bool {
    if brut.len() > 500 || brut.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let Ok(u) = reqwest::Url::parse(brut) else { return false };
    u.scheme() == "https"
        && u.username().is_empty()
        && u.password().is_none()
        && u.port().is_none()
        && u.host_str().is_some_and(|h| hotes_de(boutique).contains(&h))
        // L'hôte tel qu'écrit (pas seulement après normalisation : « STORE.epicgames.com. » n'est pas l'hôte exact).
        && hotes_de(boutique).iter().any(|h| brut.starts_with(&format!("https://{h}/")) || brut == format!("https://{h}"))
}

/// L'adresse d'un concept PS Plus que Frogtend visite : exactement `https://store.playstation.com/fr-fr/concept/<chiffres>`.
pub fn url_concept_psplus(concept: &str) -> Option<String> {
    (chiffres(concept) && concept.len() <= 20).then(|| format!("https://store.playstation.com/fr-fr/concept/{concept}"))
}

fn texte_ou_null(v: &Value, valide: impl Fn(&str) -> bool) -> Option<Option<String>> {
    match v {
        Value::Null => Some(None),
        Value::String(s) if valide(s) => Some(Some(s.clone())),
        _ => None,
    }
}

fn dans(liste: &'static [&'static str]) -> impl Fn(&str) -> bool {
    move |s| liste.contains(&s)
}

/// Revalide une offre reçue. `None` : écartée (un champ manque ou n'a pas une forme permise).
pub fn valider_offre(v: &Value) -> Option<OffreGratuite> {
    let o = v.as_object()?;
    // Tous les champs sont toujours présents (contrat 1.81 § 2) : un champ absent rend l'offre invalide.
    let champ = |k: &str| o.get(k);
    let boutique = champ("boutique")?.as_str().filter(|b| BOUTIQUES.contains(b))?.to_string();
    let titre = champ("titre")?.as_str().map(str::trim).filter(|t| !t.is_empty() && t.chars().count() <= 200 && !t.chars().any(char::is_control))?.to_string();
    let ids = champ("ids")?.as_object()?;
    let id = |k: &str, valide: &dyn Fn(&str) -> bool| texte_ou_null(ids.get(k).unwrap_or(&Value::Null), valide);
    let ids = IdsOffre {
        epic_slug: id("epic_slug", &slug_epic)?,
        epic_namespace: id("epic_namespace", &|n: &str| !n.is_empty() && n.len() <= 64 && n.bytes().all(|b| b.is_ascii_alphanumeric()))?,
        gog_slug: id("gog_slug", &slug_gog)?,
        ps_concept_id: id("ps_concept_id", &|c: &str| chiffres(c) && c.len() <= 20)?,
    };
    let url = texte_ou_null(champ("url")?, |u| url_permise(&boutique, u))?;
    let debut = texte_ou_null(champ("debut")?, date_iso_z)?;
    let fin = texte_ou_null(champ("fin")?, date_iso_z)?;
    let fin_approx = champ("fin_approx")?.as_bool()?;
    let jaquette = texte_ou_null(champ("jaquette")?, |j| j.strip_prefix(PREFIXE_JAQUETTE).is_some_and(cle_jaquette))?.map(|j| j[PREFIXE_JAQUETTE.len()..].to_string());
    let sorte = champ("type")?.as_str().filter(|t| TYPES.contains(t))?.to_string();
    let recuperation = texte_ou_null(champ("recuperation")?, dans(&RECUPERATIONS))?;
    let boutique_cible = texte_ou_null(champ("boutique_cible")?, dans(&BOUTIQUES_CIBLES))?;
    let abonnement = texte_ou_null(champ("abonnement")?, dans(&ABONNEMENTS))?;
    let plateformes = match champ("plateformes")? {
        Value::Null => Vec::new(),
        Value::Array(a) => a.iter().filter_map(Value::as_str).filter(|p| PLATEFORMES.contains(p)).map(String::from).take(PLATEFORMES.len()).collect(),
        _ => return None,
    };
    let a_venir = champ("a_venir")?.as_bool()?;
    let coffre = champ("coffre")?.as_bool()?;
    // Une adresse PS Plus doit être celle du concept annoncé (jamais une autre page du Store).
    if boutique == "psplus" && url.is_some() && url != ids.ps_concept_id.as_deref().and_then(url_concept_psplus) {
        return None;
    }
    Some(OffreGratuite { boutique, titre, ids, url, debut, fin, fin_approx, jaquette, sorte, recuperation, boutique_cible, abonnement, plateformes, a_venir, coffre })
}

/// Une clé de jaquette : exactement 24 caractères hexadécimaux.
pub fn cle_jaquette(c: &str) -> bool {
    c.len() == 24 && c.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Lit une réponse de `/offres-gratuites` : (offres valides, nombre d'offres écartées, sources, relevé). `None` : la
/// réponse n'a pas la forme du contrat.
pub fn lire_reponse(v: &Value) -> Option<(Vec<OffreGratuite>, usize, BTreeMap<String, SourceOffres>, Option<String>)> {
    // Le `GET` rend toujours `ok: true` (contrat 1.81 § 9.7) : autre chose n'est pas une liste.
    if v.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let offres = v.get("offres")?.as_array()?;
    let (mut gardees, mut ecartees) = (Vec::new(), 0);
    for o in offres.iter().take(OFFRES_MAX) {
        match valider_offre(o) {
            Some(o) => gardees.push(o),
            None => ecartees += 1,
        }
    }
    ecartees += offres.len().saturating_sub(OFFRES_MAX);
    let mut sources = BTreeMap::new();
    if let Some(s) = v.get("sources").and_then(Value::as_object) {
        for b in BOUTIQUES {
            let Some(x) = s.get(b).and_then(Value::as_object) else { continue };
            let erreur = x.get("erreur").and_then(Value::as_str).map(|e| e.chars().filter(|c| !c.is_control()).take(200).collect());
            let releve_le = x.get("releve_le").and_then(Value::as_str).filter(|d| date_iso_z(d)).map(String::from);
            sources.insert(b.to_string(), SourceOffres { ok: x.get("ok").and_then(Value::as_bool).unwrap_or(false), erreur, releve_le });
        }
    }
    let releve_le = v.get("releve_le").and_then(Value::as_str).filter(|d| date_iso_z(d)).map(String::from);
    Some((gardees, ecartees, sources, releve_le))
}

/// Le fichier de la liste gardée pour un profil.
pub fn fichier(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("offres.json")
}

/// La liste gardée, REVALIDÉE comme une réponse (un fichier modifié à la main ne fait jamais passer une offre d'une
/// forme non permise).
pub fn lire_gardee(dossier_profil: &Path) -> Option<ListeGardee> {
    let mut g: ListeGardee = serde_json::from_slice(&std::fs::read(fichier(dossier_profil)).ok()?).ok()?;
    g.offres.retain(|o| serde_json::to_value(o).ok().map(|mut v| {
        // La forme gardée porte la clé de la jaquette, pas son chemin : remise en chemin pour la revalider.
        if let Some(c) = o.jaquette.as_deref() {
            v["jaquette"] = Value::String(format!("{PREFIXE_JAQUETTE}{c}"));
        }
        valider_offre(&v).as_ref() == Some(o)
    }) == Some(true));
    Some(g)
}

/// Ce qu'une lecture a donné : la liste à afficher et le nombre d'offres écartées (pour le journal).
#[derive(Debug)]
pub struct Lecture {
    pub liste: Option<ListeGardee>,
    pub ecartees: usize,
    /// L'erreur de la lecture, quand la liste montrée est l'ancienne (ou qu'il n'y en a aucune).
    pub erreur: Option<Erreur>,
}

/// Relit la liste chez Firehouse (ETag gardé → 304), la garde pour le profil si `perimee()` est faux. Hors ligne, ou
/// sur une erreur HTTP ou une réponse illisible : la dernière liste gardée, marquée `echec` (jamais effacée).
pub async fn relire(dossier_profil: &Path, perimee: impl Fn() -> bool, client: &Client, maintenant: u64) -> Lecture {
    let garde = lire_gardee(dossier_profil);
    let etag = garde.as_ref().and_then(|g| g.etag.clone());
    let mut reponse = client.obtenir(ROUTE, etag.as_deref()).await;
    // Un 304 sans liste gardée (jamais attendu : l'ETag vient du fichier) : relue UNE fois en entier.
    if matches!(reponse, Ok(Reponse::NonModifie)) && garde.is_none() {
        reponse = client.obtenir(ROUTE, None).await;
    }
    let echec = |garde: Option<ListeGardee>, e: Erreur| {
        let liste = garde.map(|mut g| {
            g.echec = true;
            g
        });
        Lecture { liste, ecartees: 0, erreur: Some(e) }
    };
    let nouvelle = match reponse {
        Ok(Reponse::NonModifie) => match garde {
            Some(mut g) => {
                g.recue_le = maintenant;
                g.echec = false;
                g
            }
            None => return echec(None, Erreur::Serveur("Firehouse a répondu d'une façon inattendue pour les jeux offerts.".into())),
        },
        Ok(Reponse::Corps { octets, etag, .. }) => {
            let lue = serde_json::from_slice::<Value>(&octets).ok().and_then(|v| lire_reponse(&v));
            let Some((offres, ecartees, sources, releve_le)) = lue else {
                return echec(garde, Erreur::Serveur("Firehouse a envoyé une liste de jeux offerts illisible.".into()));
            };
            let g = ListeGardee { etag: etag.filter(|e| e.len() <= 200), recue_le: maintenant, echec: false, releve_le, offres, sources };
            if !perimee() {
                let _ = crate::gratuits::ecrire_json_atomique(&fichier(dossier_profil), &g);
            }
            return Lecture { liste: Some(g), ecartees, erreur: None };
        }
        Err(e) => return echec(garde, e),
    };
    if !perimee() {
        let _ = crate::gratuits::ecrire_json_atomique(&fichier(dossier_profil), &nouvelle);
    }
    Lecture { liste: Some(nouvelle), ecartees: 0, erreur: None }
}

/// Une offre encore valable à `maintenant` (ISO) : sans fin, ou fin pas encore passée (une liste gardée hors ligne peut
/// en contenir une finie).
pub fn en_vigueur(o: &OffreGratuite, maintenant: &str) -> bool {
    o.fin.as_deref().is_none_or(|f| f.get(..19).unwrap_or(f) > maintenant.get(..19).unwrap_or(maintenant))
}

/// Les offres Epic à récupérer (en cours, pas mystère, avec un slug) : (offre, espace de noms FIABLE). L'espace de noms
/// ne sert jamais pendant le coffre des fêtes (`coffre`, ou `epic_namespace` nul) : jamais un faux « possédé ».
pub fn offres_epic(offres: &[OffreGratuite], maintenant: &str) -> Vec<(OffreGratuite, Option<String>)> {
    offres
        .iter()
        .filter(|o| o.boutique == "epic" && !o.a_venir && o.sorte != "mystere" && o.ids.epic_slug.is_some() && en_vigueur(o, maintenant))
        // Une seule carte par slug (le slug est la clé de la page et de l'interface).
        .fold(Vec::<&OffreGratuite>::new(), |mut l, o| {
            if !l.iter().any(|x| x.ids.epic_slug == o.ids.epic_slug) {
                l.push(o);
            }
            l
        })
        .into_iter()
        .map(|o| (o.clone(), if o.coffre { None } else { o.ids.epic_namespace.clone() }))
        .collect()
}

/// Les pages PS Plus à visiter : seulement `boutique = psplus`, `abonnement = essential`, `a_venir = false`, et l'adresse
/// EXACTE du concept (reconstruite depuis ses chiffres, et égale à l'`url` servie). Rien d'autre, jamais une catégorie.
pub fn file_psplus(offres: &[OffreGratuite], maintenant: &str) -> Vec<String> {
    let mut file: Vec<String> = Vec::new();
    for o in offres {
        if o.boutique != "psplus" || o.abonnement.as_deref() != Some("essential") || o.a_venir || !en_vigueur(o, maintenant) {
            continue;
        }
        let Some(attendue) = o.ids.ps_concept_id.as_deref().and_then(url_concept_psplus) else { continue };
        if o.url.as_deref() == Some(attendue.as_str()) && !file.contains(&attendue) {
            file.push(attendue);
        }
    }
    file.truncate(FILE_PSPLUS_MAX);
    file
}

/// Le bouton « Ajouter » d'UN jeu (0.286.0, Seb 29/12) : la file réduite à ce concept, seulement s'il y est déjà (donc
/// dans la liste `psplus` + `essential` + pas `a_venir`) ; un concept absent ou d'une autre forme donne une file vide.
/// `None` : toute la file (« Ajouter les jeux du mois »).
pub fn file_d_un_concept(file: Vec<String>, concept: Option<&str>) -> Vec<String> {
    match concept {
        None => file,
        Some(c) => match url_concept_psplus(c) {
            Some(u) if file.contains(&u) => vec![u],
            _ => Vec::new(),
        },
    }
}

// ───────────────────────────── Prime : l'envoi de la liste lue sur Luna ─────────────────────────────

/// Le corps de l'envoi : seulement titre, image, boutique, lien et date limite (et `etat` quand il vaut « jouer »).
/// Jamais « récupéré », l'abonnement, le pays ni rien du compte. Les offres sans titre sont laissées.
pub fn corps_prime(offres: &[crate::gratuits::OffreLuna]) -> Value {
    let liste: Vec<Value> = offres
        .iter()
        .filter(|o| !o.titre.trim().is_empty())
        .take(ENVOI_PRIME_OFFRES_MAX)
        .map(|o| {
            let mut v = serde_json::json!({
                "titre": o.titre,
                "image": o.image,
                // « inconnue » côté Frogtend : nulle pour Firehouse (sa liste fermée).
                "boutique": if BOUTIQUES_CIBLES.contains(&o.boutique.as_str()) { Value::String(o.boutique.clone()) } else { Value::Null },
                "lien": o.lien,
                "date_limite": o.date_limite,
            });
            if o.etat == "jouer" {
                v["etat"] = Value::String("jouer".into());
            }
            v
        })
        .collect();
    serde_json::json!({ "offres": liste })
}

/// Le fichier de la date du dernier envoi (pour ce PC : un seul envoi par heure, quel que soit le profil).
pub fn fichier_envoi_prime(dossier: &Path) -> PathBuf {
    dossier.join("offres-prime-envoi.json")
}

/// L'issue d'un envoi (pour le journal : des nombres et un code HTTP seulement).
#[derive(Debug, PartialEq)]
pub enum EnvoiPrime {
    /// Pas envoyé : lecture pas réussie, pas d'abonnement vu, liste vide, ou déjà envoyé il y a moins d'une heure.
    Rien(&'static str),
    /// Envoyé : (offres envoyées, code HTTP, `recues` et `gardees` lus dans la réponse s'ils y sont).
    Envoye(usize, u16, Option<u64>, Option<u64>),
    /// L'envoi n'a pas abouti (réseau) : rien n'est réessayé.
    Echec,
}

/// Envoie la liste Prime à Firehouse si les conditions du contrat sont réunies (lecture `lue`, abonnement Prime vu,
/// liste non vide, pas d'envoi depuis une heure). Un échec ne bloque rien et ne se réessaie pas (la date est notée
/// AVANT l'envoi : jamais de boucle). Un 422 est normal (liste vide refusée quand une pleine existe).
/// `accord` : la personne du profil a dit OUI au partage (réglage `gratuits.partagePrime`) ; `perimee` : la session
/// (le jeton) a changé depuis la lecture, revérifié juste avant l'envoi.
pub async fn envoyer_prime(dossier: &Path, client: &Client, accord: bool, perimee: impl Fn() -> bool, etat: &str, liste: &crate::gratuits::ListeLuna, maintenant: u64) -> EnvoiPrime {
    if !accord {
        return EnvoiPrime::Rien("accord");
    }
    if etat != "lue" {
        return EnvoiPrime::Rien("lecture");
    }
    if liste.prime != Some(true) {
        return EnvoiPrime::Rien("abonnement");
    }
    let corps = corps_prime(&liste.offres);
    let n = corps["offres"].as_array().map_or(0, Vec::len);
    if n == 0 {
        return EnvoiPrime::Rien("vide");
    }
    let f = fichier_envoi_prime(dossier);
    let dernier = std::fs::read(&f).ok().and_then(|o| serde_json::from_slice::<Value>(&o).ok()).and_then(|v| v["envoye_le"].as_u64());
    if dernier.is_some_and(|d| d <= maintenant && maintenant - d < ENVOI_PRIME_INTERVALLE_S) {
        return EnvoiPrime::Rien("heure");
    }
    if serde_json::to_vec(&corps).map_or(usize::MAX, |o| o.len()) > ENVOI_PRIME_OCTETS_MAX {
        return EnvoiPrime::Rien("taille");
    }
    if crate::gratuits::ecrire_json_atomique(&f, &serde_json::json!({ "envoye_le": maintenant })).is_err() {
        // Sans la date notée, jamais d'envoi (sinon chaque lecture enverrait).
        return EnvoiPrime::Rien("disque");
    }
    // Juste avant l'envoi : jamais la liste d'un profil sous le jeton d'un autre.
    if perimee() {
        return EnvoiPrime::Rien("profil");
    }
    match client.poster_long(ROUTE_PRIME, &corps, std::time::Duration::from_secs(30)).await {
        Ok((code, octets)) => {
            let v: Value = serde_json::from_slice(&octets).unwrap_or(Value::Null);
            EnvoiPrime::Envoye(n, code, v["recues"].as_u64(), v["gardees"].as_u64())
        }
        Err(_) => EnvoiPrime::Echec,
    }
}

/// La personne du profil a-t-elle dit OUI au partage de la liste Prime (`gratuits.partagePrime` de ses réglages,
/// `<données>/profils/<id>.json` : `''` pas encore demandé, `'oui'`, `'non'`) ? Seulement « oui » : un oui.
pub fn partage_prime_accepte(donnees: &Path, profil: &str) -> bool {
    let v: Value = std::fs::read(donnees.join("profils").join(format!("{profil}.json"))).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or(Value::Null);
    v["reglages"]["gratuits"]["partagePrime"].as_str() == Some("oui")
}

/// La ligne du journal d'un envoi (des nombres et un code HTTP seulement).
pub fn journal_prime(e: &EnvoiPrime) -> String {
    match e {
        EnvoiPrime::Rien(pourquoi) => format!("offres Prime : pas d'envoi à Firehouse ({pourquoi})"),
        EnvoiPrime::Envoye(n, code, recues, gardees) => {
            let nombre = |x: &Option<u64>| x.map_or("?".to_string(), |x| x.to_string());
            format!("offres Prime : {n} offre(s) envoyée(s) à Firehouse, réponse HTTP {code} ({} reçue(s), {} gardée(s))", nombre(recues), nombre(gardees))
        }
        EnvoiPrime::Echec => "offres Prime : envoi à Firehouse impossible (réseau), pas de nouvel essai".into(),
    }
}

// ───────────────────────────── Les jaquettes ─────────────────────────────

/// Le dossier des jaquettes d'offres gardées pour un profil.
pub fn dossier_jaquettes(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("jaquettes")
}

/// Une jaquette d'offre (`/offres-gratuites/jaquette/<clé>`) : gardée pour le profil avec son `ETag` (304 → la gardée) ;
/// gardée de moins d'un jour : servie sans réseau. Hors ligne : la gardée, même vieille. `None` : clé invalide ou absente.
pub async fn jaquette(dossier_profil: &Path, perimee: impl Fn() -> bool, client: &Client, cle: &str) -> Resultat<Option<Vec<u8>>> {
    if !cle_jaquette(cle) {
        return Ok(None);
    }
    let cle = cle.to_ascii_lowercase();
    let d = dossier_jaquettes(dossier_profil);
    let (f, fe) = (d.join(&cle), d.join(format!("{cle}.etag")));
    let gardee = std::fs::read(&f).ok();
    let recente = std::fs::metadata(&f).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() < 86_400);
    if let (Some(o), true) = (&gardee, recente) {
        return Ok(Some(o.clone()));
    }
    let etag = gardee.as_ref().and_then(|_| std::fs::read_to_string(&fe).ok());
    match client.obtenir(&format!("{ROUTE}/jaquette/{cle}"), etag.as_deref()).await {
        Ok(Reponse::NonModifie) => match gardee {
            Some(o) => {
                if !perimee() {
                    // Rafraîchit la date : un jour de plus sans réseau.
                    let _ = crate::medias::ecrire(&f, &o);
                }
                Ok(Some(o))
            }
            None => Ok(None),
        },
        Ok(Reponse::Corps { octets, etag, type_contenu }) => {
            if !type_contenu.as_deref().is_some_and(|t| t.starts_with("image/")) || octets.is_empty() || octets.len() > 8 * 1024 * 1024 {
                return Ok(gardee);
            }
            if !perimee() {
                std::fs::create_dir_all(&d)?;
                crate::medias::ecrire(&f, &octets)?;
                match etag.filter(|e| e.len() <= 200) {
                    Some(e) => {
                        let _ = std::fs::write(&fe, e);
                    }
                    None => {
                        let _ = std::fs::remove_file(&fe);
                    }
                }
            }
            Ok(Some(octets))
        }
        Err(Erreur::Introuvable(_)) => Ok(None),
        Err(e) => match gardee {
            Some(o) => Ok(Some(o)),
            None => Err(e),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;
    use serde_json::json;

    /// La première offre du relevé réel du 29/12 (contrat 1.81 § 2).
    fn offre_epic() -> Value {
        json!({
            "boutique": "epic", "titre": "The Survivalists",
            "ids": {"epic_slug": "the-survivalists-a43bfc", "epic_namespace": null, "epic_offer_id": "6530149f",
                    "gog_product_id": null, "gog_slug": null, "ps_product_id": null, "ps_concept_id": null, "prime_offer_id": null},
            "url": "https://store.epicgames.com/en-US/p/the-survivalists-a43bfc",
            "debut": "2026-12-29T16:00:00Z", "fin": "2026-12-30T16:00:00Z", "fin_approx": false,
            "jaquette": "/api/jeux/v1/offres-gratuites/jaquette/3f2a0123456789abcdef0123",
            "type": "jeu", "recuperation": "compte", "boutique_cible": null, "abonnement": null,
            "plateformes": ["pc"], "a_venir": false, "coffre": true
        })
    }

    fn offre_ps(concept: &str) -> Value {
        json!({
            "boutique": "psplus", "titre": "Dragon Ball Xenoverse 2",
            "ids": {"epic_slug": null, "epic_namespace": null, "epic_offer_id": null, "gog_product_id": null, "gog_slug": null,
                    "ps_product_id": null, "ps_concept_id": concept, "prime_offer_id": null},
            "url": format!("https://store.playstation.com/fr-fr/concept/{concept}"),
            "debut": null, "fin": "2027-01-05T10:00:00Z", "fin_approx": true,
            "jaquette": null, "type": "jeu", "recuperation": "compte", "boutique_cible": null, "abonnement": "essential",
            "plateformes": ["ps4", "ps5"], "a_venir": false, "coffre": false
        })
    }

    fn avec(mut v: Value, k: &str, x: Value) -> Value {
        v[k] = x;
        v
    }

    #[test]
    fn l_offre_du_contrat_est_lue_telle_quelle() {
        let o = valider_offre(&offre_epic()).unwrap();
        assert_eq!(o.ids.epic_slug.as_deref(), Some("the-survivalists-a43bfc"));
        assert_eq!(o.jaquette.as_deref(), Some("3f2a0123456789abcdef0123"));
        assert!(o.coffre && o.ids.epic_namespace.is_none() && o.sorte == "jeu");
        assert_eq!(o.plateformes, vec!["pc"]);
        let p = valider_offre(&offre_ps("217012")).unwrap();
        assert_eq!((p.abonnement.as_deref(), p.fin_approx), (Some("essential"), true));
    }

    #[test]
    fn une_url_hors_de_l_hote_exact_ecarte_l_offre() {
        for u in [
            "http://store.epicgames.com/en-US/p/x",
            "https://store.epicgames.com.evil.net/p/x",
            "https://evil.store.epicgames.com/p/x",
            "https://STORE.epicgames.com/p/x",
            "https://store.epicgames.com:8443/p/x",
            "https://moi@store.epicgames.com/p/x",
            "https://www.gog.com/en",
            "javascript:alert(1)",
            "https://store.epicgames.com/p/x y",
        ] {
            assert!(valider_offre(&avec(offre_epic(), "url", json!(u))).is_none(), "{u}");
        }
        assert!(valider_offre(&avec(offre_epic(), "url", Value::Null)).unwrap().url.is_none());
        // Chaque boutique a ses hôtes.
        assert!(url_permise("gog", "https://www.gog.com/en") && !url_permise("gog", "https://gog.com/en"));
        assert!(url_permise("prime", "https://luna.amazon.fr/claims/x") && url_permise("prime", "https://gaming.amazon.com/x"));
        assert!(!url_permise("prime", "https://luna.amazon.de/x") && !url_permise("psplus", "https://store.epicgames.com/x"));
        assert!(url_permise("psplus", "https://store.playstation.com/fr-fr/concept/1"));
    }

    #[test]
    fn slug_concept_dates_et_listes_fermees_sont_revalides() {
        for (k, x) in [
            ("type", json!("promo")),
            ("boutique", json!("steam")),
            ("recuperation", json!("acheter")),
            ("abonnement", json!("payant")),
            ("boutique_cible", json!("inconnue")),
            ("fin", json!("2026-12-30T16:00:00+01:00")),
            ("fin", json!("2026-13-30T16:00:00Z")),
            ("debut", json!("demain")),
            ("fin_approx", json!("non")),
            ("a_venir", Value::Null),
            ("titre", json!("")),
            ("jaquette", json!("/api/jeux/v1/offres-gratuites/jaquette/../../moi")),
            ("jaquette", json!("https://evil.net/api/jeux/v1/offres-gratuites/jaquette/3f2a0123456789abcdef0123")),
        ] {
            assert!(valider_offre(&avec(offre_epic(), k, x.clone())).is_none(), "{k} = {x}");
        }
        let mut sans = offre_epic();
        sans.as_object_mut().unwrap().remove("coffre");
        assert!(valider_offre(&sans).is_none(), "un champ absent");
        for s in ["-x", "café", "a/b", "a b", "a_b"] {
            let mut v = offre_epic();
            v["ids"]["epic_slug"] = json!(s);
            assert!(valider_offre(&v).is_none(), "{s}");
        }
        assert!(valider_offre(&offre_ps("21a7")).is_none());
        // L'URL d'une offre PS Plus doit être celle de SON concept.
        assert!(valider_offre(&avec(offre_ps("217012"), "url", json!("https://store.playstation.com/fr-fr/concept/999"))).is_none());
        assert!(valider_offre(&avec(offre_ps("217012"), "url", json!("https://store.playstation.com/fr-fr/category/b3915b25-f581-43dd-95dd-a4ec50dbabe6/1"))).is_none());
        assert!(date_iso_z("2026-12-29T16:18:49Z") && date_iso_z("2026-12-29T16:18:49.123Z") && !date_iso_z("2026-12-29T16:18:49.Z"));
    }

    #[test]
    fn la_file_ps_plus_ne_prend_que_les_concepts_essential_en_cours() {
        let maintenant = "2026-12-29T17:00:00.000Z";
        let l: Vec<OffreGratuite> = [
            offre_ps("10009018"),
            offre_ps("217012"),
            avec(offre_ps("1"), "abonnement", json!("extra")),
            avec(offre_ps("2"), "abonnement", Value::Null),
            avec(offre_ps("3"), "a_venir", json!(true)),
            avec(offre_ps("4"), "url", Value::Null),
            avec(offre_ps("5"), "fin", json!("2026-12-01T10:00:00Z")),
            offre_ps("217012"),
        ]
        .iter()
        .filter_map(valider_offre)
        .collect();
        assert_eq!(file_psplus(&l, maintenant), vec!["https://store.playstation.com/fr-fr/concept/10009018", "https://store.playstation.com/fr-fr/concept/217012"]);
        // Une offre Epic ou un concept modifié à la main (non chiffres) n'entre jamais dans la file.
        let mut o = valider_offre(&offre_ps("217012")).unwrap();
        o.ids.ps_concept_id = Some("217012/../category".into());
        assert!(file_psplus(&[o, valider_offre(&offre_epic()).unwrap()], maintenant).is_empty());
        // Un seul jeu : seulement un concept de la file.
        let f = file_psplus(&l, maintenant);
        assert_eq!(file_d_un_concept(f.clone(), Some("217012")), vec!["https://store.playstation.com/fr-fr/concept/217012"]);
        for c in ["1", "3", "999", "217012/../x", "", "category"] {
            assert!(file_d_un_concept(f.clone(), Some(c)).is_empty(), "{c}");
        }
        assert_eq!(file_d_un_concept(f.clone(), None), f);
        let beaucoup: Vec<OffreGratuite> = (1..30).filter_map(|i| valider_offre(&offre_ps(&i.to_string()))).collect();
        assert_eq!(file_psplus(&beaucoup, maintenant).len(), FILE_PSPLUS_MAX);
    }

    #[test]
    fn epic_coffre_et_mystere() {
        let maintenant = "2026-12-29T17:00:00.000Z";
        let mut sans_coffre = offre_epic();
        sans_coffre["coffre"] = json!(false);
        sans_coffre["ids"]["epic_namespace"] = json!("abc123");
        sans_coffre["ids"]["epic_slug"] = json!("autre");
        let mystere = json!({"boutique": "epic", "titre": "Mystery Game 15", "ids": {}, "url": null, "debut": "2026-12-30T16:00:00Z",
            "fin": "2026-12-31T16:00:00Z", "fin_approx": false, "jaquette": null, "type": "mystere", "recuperation": "compte",
            "boutique_cible": null, "abonnement": null, "plateformes": ["pc"], "a_venir": true, "coffre": true});
        let mut coffre_avec_ns = offre_epic();
        coffre_avec_ns["ids"]["epic_namespace"] = json!("coffre1");
        coffre_avec_ns["ids"]["epic_slug"] = json!("troisieme");
        let l: Vec<OffreGratuite> = [offre_epic(), sans_coffre, mystere, coffre_avec_ns].iter().filter_map(valider_offre).collect();
        assert_eq!(l.len(), 4);
        let e = offres_epic(&l, maintenant);
        assert_eq!(e.iter().map(|(o, ns)| (o.ids.epic_slug.clone().unwrap(), ns.clone())).collect::<Vec<_>>(), vec![
            ("the-survivalists-a43bfc".to_string(), None),
            ("autre".to_string(), Some("abc123".to_string())),
            // `coffre` : l'espace de noms n'est jamais utilisé, même s'il est servi.
            ("troisieme".to_string(), None),
        ]);
        // Finie (liste gardée hors ligne) : plus proposée.
        assert!(offres_epic(&l, "2026-12-30T16:00:01.000Z").iter().all(|(o, _)| o.ids.epic_slug.as_deref() != Some("the-survivalists-a43bfc")));
    }

    #[test]
    fn les_offres_invalides_sont_comptees_et_les_sources_lues() {
        let v = json!({"ok": true, "releve_le": "2026-12-29T16:18:49Z", "offres": [offre_epic(), {"boutique": "epic"}, 3],
            "sources": {"epic": {"ok": true, "erreur": null, "releve_le": "2026-12-29T16:18:49Z"}, "prime": {"ok": false, "erreur": "jamais relevé", "releve_le": null}}});
        let (o, ecartees, s, r) = lire_reponse(&v).unwrap();
        assert_eq!((o.len(), ecartees, r.as_deref()), (1, 2, Some("2026-12-29T16:18:49Z")));
        assert_eq!(s["prime"], SourceOffres { ok: false, erreur: Some("jamais relevé".into()), releve_le: None });
        assert!(lire_reponse(&json!({"ok": true})).is_none());
        assert!(lire_reponse(&json!({"ok": false, "offres": [], "sources": {}})).is_none(), "ok exigé");
        assert!(lire_reponse(&json!({"offres": [], "sources": {}})).is_none(), "ok exigé");
    }

    #[test]
    fn le_cache_est_revalide_a_la_lecture_et_epic_dedoublonne() {
        let d = dossier();
        let bonne = valider_offre(&offre_epic()).unwrap();
        let mut pirate = bonne.clone();
        pirate.url = Some("https://evil.net/p/x".into());
        let mut slug = bonne.clone();
        slug.ids.epic_slug = Some("../x".into());
        let g = ListeGardee { etag: None, recue_le: 1, echec: false, releve_le: None, offres: vec![bonne.clone(), pirate, slug, bonne.clone()], sources: BTreeMap::new() };
        crate::gratuits::ecrire_json_atomique(&fichier(d.path()), &g).unwrap();
        let lue = lire_gardee(d.path()).unwrap();
        assert_eq!(lue.offres, vec![bonne.clone(), bonne]);
        assert_eq!(offres_epic(&lue.offres, "2026-12-29T17:00:00.000Z").len(), 1, "un seul par slug");
    }

    fn dossier() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[tokio::test]
    async fn la_liste_est_gardee_puis_revalidee_par_etag_et_montree_hors_ligne() {
        let d = dossier();
        let serveur = MockServer::start_async().await;
        let corps = json!({"ok": true, "releve_le": "2026-12-29T16:18:49Z", "offres": [offre_epic(), offre_ps("217012")], "sources": {}});
        let neuf = serveur.mock_async(|w, t| {
            w.method(GET).path("/api/jeux/v1/offres-gratuites").header("authorization", "Bearer j");
            t.status(200).header("etag", "\"v1\"").json_body(corps.clone());
        }).await;
        let c = Client::nouveau(&serveur.base_url(), "j").unwrap();
        let l = relire(d.path(), || false, &c, 100).await;
        assert_eq!(l.liste.as_ref().unwrap().offres.len(), 2);
        assert!(!l.liste.as_ref().unwrap().echec && l.erreur.is_none());
        assert_eq!(lire_gardee(d.path()).unwrap().etag.as_deref(), Some("\"v1\""));
        neuf.assert_hits_async(1).await;
        neuf.delete_async().await;
        // 304 : la gardée, avec la nouvelle date.
        let inchange = serveur.mock_async(|w, t| {
            w.method(GET).path("/api/jeux/v1/offres-gratuites").header("if-none-match", "\"v1\"");
            t.status(304);
        }).await;
        let l = relire(d.path(), || false, &c, 200).await;
        assert_eq!((l.liste.as_ref().unwrap().recue_le, l.liste.as_ref().unwrap().offres.len()), (200, 2));
        inchange.assert_hits_async(1).await;
        inchange.delete_async().await;
        // Panne (503) : la gardée, marquée « échec », jamais effacée.
        serveur.mock_async(|w, t| {
            w.method(GET).path("/api/jeux/v1/offres-gratuites");
            t.status(503);
        }).await;
        let l = relire(d.path(), || false, &c, 300).await;
        let g = l.liste.unwrap();
        assert!(g.echec && g.recue_le == 200 && g.offres.len() == 2 && l.erreur.is_some());
        assert_eq!(lire_gardee(d.path()).unwrap().offres.len(), 2);
        // Serveur injoignable, rien de gardé : aucune liste.
        let vide = dossier();
        let loin = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let l = relire(vide.path(), || false, &loin, 1).await;
        assert!(l.liste.is_none() && matches!(l.erreur, Some(Erreur::Reseau(_))));
    }

    #[tokio::test]
    async fn une_session_remplacee_ne_garde_rien() {
        let d = dossier();
        let serveur = MockServer::start_async().await;
        serveur.mock_async(|w, t| {
            w.method(GET).path("/api/jeux/v1/offres-gratuites");
            t.status(200).json_body(json!({"ok": true, "offres": [offre_epic()], "sources": {}}));
        }).await;
        let c = Client::nouveau(&serveur.base_url(), "j").unwrap();
        assert_eq!(relire(d.path(), || true, &c, 1).await.liste.unwrap().offres.len(), 1);
        assert!(!fichier(d.path()).exists());
    }

    fn luna(titre: &str, etat: &str, boutique: &str) -> crate::gratuits::OffreLuna {
        crate::gratuits::OffreLuna {
            titre: titre.into(),
            image: Some("https://m.media-amazon.com/images/I/x.jpg".into()),
            boutique: boutique.into(),
            etat: etat.into(),
            lien: Some("https://luna.amazon.fr/claims/x".into()),
            date_limite: Some("2027-01-15".into()),
            boutique_supposee: Some("epic".into()),
            boutique_confirmee: Some("epic".into()),
            epic_non_relie: true,
        }
    }

    #[test]
    fn le_corps_prime_ne_porte_que_les_champs_permis() {
        let c = corps_prime(&[luna("A", "recupere", "epic"), luna("B", "jouer", "luna"), luna("C", "a_recuperer", "inconnue"), luna(" ", "jouer", "gog")]);
        let o = c["offres"].as_array().unwrap();
        assert_eq!(o.len(), 3);
        for x in o {
            let cles: Vec<&String> = x.as_object().unwrap().keys().collect();
            assert!(cles.iter().all(|k| ["titre", "image", "boutique", "lien", "date_limite", "etat"].contains(&k.as_str())), "{cles:?}");
        }
        assert!(o[0].get("etat").is_none(), "« récupéré » n'est jamais envoyé");
        assert_eq!(o[1]["etat"], "jouer");
        assert!(o[2]["boutique"].is_null() && o[2].get("etat").is_none());
        assert!(!c.to_string().contains("recupere") && !c.to_string().contains("epic_non_relie") && !c.to_string().contains("confirmee"));
    }

    #[tokio::test]
    async fn l_envoi_prime_suit_les_conditions_et_une_fois_par_heure() {
        let d = dossier();
        let serveur = MockServer::start_async().await;
        let m = serveur.mock_async(|w, t| {
            w.method(POST).path("/api/jeux/v1/offres-gratuites/prime").header("authorization", "Bearer j");
            t.status(200).json_body(json!({"ok": true, "recues": 1, "gardees": 1}));
        }).await;
        let c = Client::nouveau(&serveur.base_url(), "j").unwrap();
        let l = |prime, offres| crate::gratuits::ListeLuna { lu_le: 1, prime, offres };
        let vivant = || false;
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "pas_prime", &l(Some(true), vec![luna("A", "jouer", "luna")]), 10_000).await, EnvoiPrime::Rien("lecture"));
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "lue", &l(None, vec![luna("A", "jouer", "luna")]), 10_000).await, EnvoiPrime::Rien("abonnement"));
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "lue", &l(Some(false), vec![luna("A", "jouer", "luna")]), 10_000).await, EnvoiPrime::Rien("abonnement"));
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "lue", &l(Some(true), vec![]), 10_000).await, EnvoiPrime::Rien("vide"));
        let pleine = l(Some(true), vec![luna("A", "jouer", "luna")]);
        // Sans le OUI de la personne du profil : jamais d'envoi.
        assert_eq!(envoyer_prime(d.path(), &c, false, vivant, "lue", &pleine, 10_000).await, EnvoiPrime::Rien("accord"));
        // La session a changé pendant la lecture (autre profil, autre jeton) : rien ne part, juste avant le POST.
        assert_eq!(envoyer_prime(d.path(), &c, true, || true, "lue", &pleine, 1).await, EnvoiPrime::Rien("profil"));
        m.assert_hits_async(0).await;
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "lue", &pleine, 10_000).await, EnvoiPrime::Envoye(1, 200, Some(1), Some(1)));
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "lue", &pleine, 10_000 + 3599).await, EnvoiPrime::Rien("heure"));
        m.assert_hits_async(1).await;
        assert_eq!(envoyer_prime(d.path(), &c, true, vivant, "lue", &pleine, 10_000 + 3600).await, EnvoiPrime::Envoye(1, 200, Some(1), Some(1)));
        m.assert_hits_async(2).await;
        // Le journal : des nombres et le code HTTP seulement.
        assert_eq!(journal_prime(&EnvoiPrime::Envoye(3, 422, None, None)), "offres Prime : 3 offre(s) envoyée(s) à Firehouse, réponse HTTP 422 (? reçue(s), ? gardée(s))");
        // Un échec réseau n'est pas réessayé dans l'heure.
        let e = dossier();
        let loin = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        assert_eq!(envoyer_prime(e.path(), &loin, true, vivant, "lue", &pleine, 50).await, EnvoiPrime::Echec);
        assert_eq!(envoyer_prime(e.path(), &loin, true, vivant, "lue", &pleine, 60).await, EnvoiPrime::Rien("heure"));
    }

    #[test]
    fn le_partage_prime_n_est_accepte_que_sur_un_oui_du_profil() {
        let d = dossier();
        std::fs::create_dir_all(d.path().join("profils")).unwrap();
        let ecrire = |id: &str, v: Value| std::fs::write(d.path().join("profils").join(format!("{id}.json")), v.to_string()).unwrap();
        ecrire("oui", json!({"reglages": {"gratuits": {"partagePrime": "oui"}}}));
        ecrire("non", json!({"reglages": {"gratuits": {"partagePrime": "non"}}}));
        ecrire("jamais", json!({"reglages": {"gratuits": {"partagePrime": ""}}}));
        ecrire("texte", json!({"reglages": {"gratuits": {"partagePrime": true}}}));
        assert!(partage_prime_accepte(d.path(), "oui"));
        for id in ["non", "jamais", "texte", "absent"] {
            assert!(!partage_prime_accepte(d.path(), id), "{id}");
        }
    }

    #[test]
    fn ps_plus_n_ouvre_que_la_file_de_firehouse_et_epic_n_est_plus_lu_en_direct() {
        let source = include_str!("commandes.rs").replace("\r\n", "\n");
        let debut = source.find("pub async fn gratuits_psplus(").unwrap();
        let corps = &source[debut..debut + source[debut..].find("\n}\n").unwrap()];
        assert!(corps.contains("crate::offres_gratuites::file_psplus(&l.offres"));
        assert!(corps.contains("let file = crate::offres_gratuites::file_d_un_concept(file, concept.as_deref());"));
        assert!(corps.contains("if crate::gratuits::page_psplus_attendue(charge.url(), &adresse) {"));
        assert!(corps.contains("return Ok(RecoltePsPlus::Aucun);"));
        for interdit in ["PAGE_PSPLUS", "category", "SCRIPT_PSPLUS"] {
            assert!(!corps.contains(interdit), "{interdit}");
        }
        // Le code seul (les tests citent l'ancienne adresse pour la refuser).
        // L'envoi Prime : le OUI du profil, et jamais sous la session d'un autre profil (relue puis revérifiée).
        let luna = &source[source.find("pub async fn gratuits_luna_lire(").unwrap()..];
        let luna = &luna[..luna.find("\n}\n").unwrap()];
        assert!(luna.contains("let accord = crate::offres_gratuites::partage_prime_accepte(&noyau.dossier, &p.id);"));
        assert!(luna.contains("Ok(s) if s.profil.id == p.id && !s.est_perimee() => {"));
        assert!(luna.contains("envoyer_prime(&donnees, c, accord, || s.est_perimee(), etat, &liste, maintenant)"));
        let gratuits = include_str!("gratuits.rs").split("#[cfg(test)]").next().unwrap();
        for interdit in ["b3915b25", "freeGamesPromotions?", "pub const PAGE_PSPLUS", "pub async fn offerts_epic"] {
            assert!(!gratuits.contains(interdit) && !source.split("#[cfg(test)]").next().unwrap().contains(interdit), "{interdit}");
        }
    }

    #[tokio::test]
    async fn la_jaquette_vient_de_la_route_avec_le_jeton_et_reste_hors_ligne() {
        let d = dossier();
        let serveur = MockServer::start_async().await;
        let cle = "3f2a0123456789abcdef0123";
        let m = serveur.mock_async(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/offres-gratuites/jaquette/{cle}")).header("authorization", "Bearer j");
            t.status(200).header("content-type", "image/jpeg").header("etag", format!("\"{cle}\"")).body("IMAGE");
        }).await;
        let c = Client::nouveau(&serveur.base_url(), "j").unwrap();
        assert_eq!(jaquette(d.path(), || false, &c, cle).await.unwrap().as_deref(), Some(&b"IMAGE"[..]));
        // Gardée depuis moins d'un jour : servie sans réseau.
        let loin = Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        assert_eq!(jaquette(d.path(), || false, &loin, cle).await.unwrap().as_deref(), Some(&b"IMAGE"[..]));
        m.assert_hits_async(1).await;
        // Une clé d'une autre forme n'appelle jamais Firehouse.
        assert_eq!(jaquette(d.path(), || false, &c, "../../profils").await.unwrap(), None);
        assert_eq!(jaquette(d.path(), || false, &c, "3f2a0123456789abcdef012").await.unwrap(), None);
        m.assert_hits_async(1).await;
        // Ce qui n'est pas une image n'est pas gardé.
        let autre = "aaaaaaaaaaaaaaaaaaaaaaaa";
        serveur.mock_async(|w, t| {
            w.method(GET).path(format!("/api/jeux/v1/offres-gratuites/jaquette/{autre}"));
            t.status(200).header("content-type", "text/html").body("<html>");
        }).await;
        assert_eq!(jaquette(d.path(), || false, &c, autre).await.unwrap(), None);
        assert!(!dossier_jaquettes(d.path()).join(autre).exists());
    }
}
