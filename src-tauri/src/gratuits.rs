//! Les jeux offerts (lot 9). Décision de Seb (02/10) : on essaie d'abord de les **obtenir automatiquement** ; si ça
//! bloque (connexion, captcha, page changée), la fenêtre de la boutique s'affiche et la personne finit elle-même.
//!
//! **Epic** (relevé le 02/10) :
//! - liste PUBLIQUE, sans compte : `store-site-backend-static.ak.epicgames.com/freeGamesPromotions` →
//!   `data.Catalog.searchStore.elements[]` : `title`, `price.totalPrice.discountPrice` (0 = gratuit),
//!   `promotions.promotionalOffers[0].promotionalOffers[]{startDate, endDate}`, `catalogNs.mappings[].pageSlug`,
//!   `productSlug`, `keyImages[]{type, url}` ;
//! - obtention : la page officielle `store.epicgames.com/en-US/p/<slug>` dans une fenêtre de Frogtend (stockage du
//!   navigateur PROPRE AU PROFIL : chacun son compte Epic), et le script `ressources/gratuits/epic.js`, qui rend son
//!   résultat par le titre de la page. Méthode inspirée de vogler/free-games-claimer (AGPL : rien n'est copié).
//!
//! **PlayStation Plus** (demande de Seb, 02/10 : optionnel par profil, jamais dans la ludothèque) : la liste des jeux
//! du mois n'est lisible que sur le Store connecté. La page de la catégorie PS Plus s'ouvre CACHÉE (connexion Sony
//! propre au profil), le script `ressources/gratuits/psplus.js` visite chaque jeu et ne clique QUE sur « Ajouter à la
//! bibliothèque » (il ne peut rien acheter).

use crate::erreurs::{Erreur, Resultat};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const SCRIPT_EPIC: &str = include_str!("../ressources/gratuits/epic.js");
pub const SCRIPT_PSPLUS: &str = include_str!("../ressources/gratuits/psplus.js");
/// La catégorie « nouveautés PS Plus » du Store (lien de la page officielle playstation.com/fr-fr/ps-plus/whats-new/,
/// relevé le 02/10).
pub const PAGE_PSPLUS: &str = "https://store.playstation.com/fr-fr/category/b3915b25-f581-43dd-95dd-a4ec50dbabe6/1";
pub const CONNEXION_PLAYSTATION: &str = "https://store.playstation.com/fr-fr/pages/latest";
pub const LISTE_EPIC: &str = "https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions?locale=en-US&country=FR&allowCountries=FR";

/// Un jeu offert en ce moment.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct JeuOffert {
    pub boutique: String,
    pub titre: String,
    /// Le nom de la page (Epic : `/p/<slug>`).
    pub slug: String,
    /// Fin de l'offre (texte ISO).
    pub fin: String,
    pub image: Option<String>,
    /// L'espace de noms Epic du jeu (le même que dans le catalogue du lanceur : un jeu offert déjà possédé y est
    /// reconnu sans rien cliquer, Seb 19/11). Vide s'il manque.
    #[serde(default)]
    pub namespace: String,
}

/// Les jeux GRATUITS en ce moment dans la réponse publique d'Epic (`now` : date ISO, pour comparer).
pub fn lire_offerts_epic(v: &Value, now: &str) -> Vec<JeuOffert> {
    let mut l = Vec::new();
    for e in v["data"]["Catalog"]["searchStore"]["elements"].as_array().cloned().unwrap_or_default() {
        if e["price"]["totalPrice"]["discountPrice"].as_i64() != Some(0) {
            continue;
        }
        let offres = e["promotions"]["promotionalOffers"].as_array().cloned().unwrap_or_default();
        let Some(o) = offres.iter().flat_map(|x| x["promotionalOffers"].as_array().cloned().unwrap_or_default()).find(|o| {
            let (d, f) = (o["startDate"].as_str().unwrap_or(""), o["endDate"].as_str().unwrap_or(""));
            !d.is_empty() && d <= now && now < f
        }) else {
            continue;
        };
        let slug = e["catalogNs"]["mappings"]
            .as_array()
            .and_then(|m| m.iter().find_map(|x| x["pageSlug"].as_str().map(String::from)))
            .or_else(|| e["productSlug"].as_str().map(|s| s.trim_end_matches("/home").to_string()))
            .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
        let Some(slug) = slug else { continue };
        let image = e["keyImages"].as_array().and_then(|k| {
            k.iter()
                .find(|i| i["type"] == "OfferImageTall")
                .or_else(|| k.first())
                .and_then(|i| i["url"].as_str().map(String::from))
        });
        l.push(JeuOffert {
            boutique: "epic".into(),
            titre: e["title"].as_str().unwrap_or("?").into(),
            slug,
            fin: o["endDate"].as_str().unwrap_or("").into(),
            image,
            namespace: e["namespace"].as_str().filter(|n| !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or("").into(),
        });
    }
    l
}

pub async fn offerts_epic() -> Resultat<Vec<JeuOffert>> {
    let v: Value = reqwest::Client::builder()
        .user_agent("Frogtend")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|_| Erreur::Reseau("Connexion impossible.".into()))?
        .get(LISTE_EPIC)
        .send()
        .await
        .map_err(|e| Erreur::Reseau(format!("Epic ne répond pas ({e}).")))?
        .json()
        .await
        .map_err(|_| Erreur::Serveur("Réponse d'Epic illisible.".into()))?;
    Ok(lire_offerts_epic(&v, &maintenant_iso()))
}

/// L'heure UTC au format ISO (comparable aux dates d'Epic).
pub fn maintenant_iso() -> String {
    let s = crate::noyau::maintenant().parse::<i64>().unwrap_or(0);
    let (jours, reste) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // Jours depuis 1970 → date civile (H. Hinnant).
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let doe = z - ere * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + ere * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", reste / 3600, reste % 3600 / 60, reste % 60)
}

/// Le résultat rendu par le script (titre « FROGTEND:… »).
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "etat", content = "motif", rename_all = "snake_case")]
pub enum Obtention {
    Obtenu,
    Deja,
    Connexion,
    Captcha,
    /// Fenêtre de connexion : la boutique montre le compte connecté.
    Connecte,
    /// `<étape> | <textes des boutons visibles>` (l'étape où le script s'est arrêté).
    Erreur(String),
}

pub fn lire_titre(titre: &str) -> Option<Obtention> {
    let r = titre.strip_prefix("FROGTEND:")?;
    Some(match r {
        "OBTENU" => Obtention::Obtenu,
        "DEJA" => Obtention::Deja,
        "CONNEXION" => Obtention::Connexion,
        "CAPTCHA" => Obtention::Captcha,
        "CONNECTE" => Obtention::Connecte,
        autre => Obtention::Erreur(autre.strip_prefix("ERREUR:").unwrap_or(autre).to_string()),
    })
}

/// Le script de la fenêtre « Se connecter à Epic » : le même, en mode connexion (il ne clique sur RIEN et dit
/// seulement « CONNECTE » quand la boutique montre le compte connecté).
pub fn script_epic_connexion() -> String {
    format!("window.__frogtendMode = 'connexion';\n{SCRIPT_EPIC}")
}

/// Le script de la vérification CACHÉE du compte Epic (à l'ouverture de 🛒 Boutiques, Seb 20/11) : aucun clic ; il dit
/// « CONNECTE » ou « CONNEXION », rien s'il n'est pas sûr.
pub fn script_epic_verification() -> String {
    format!("window.__frogtendMode = 'verification';\n{SCRIPT_EPIC}")
}

/// Le script du CONTRÔLE après une commande (Seb 20/11) : la page du jeu rechargée dit « DEJA » (In Library) ou une
/// erreur ; aucun clic.
pub fn script_epic_controle() -> String {
    format!("window.__frogtendMode = 'controle';\n{SCRIPT_EPIC}")
}

/// Le verdict après une commande : « obtenu » SEULEMENT si la page rechargée montre le jeu dans la bibliothèque ;
/// sinon l'erreur dite par la page, ou « pas de preuve » (jamais « pas vu = obtenu »).
pub fn apres_controle(preuve: Option<Obtention>) -> Obtention {
    match preuve {
        Some(Obtention::Deja) => Obtention::Obtenu,
        Some(Obtention::Erreur(m)) => Obtention::Erreur(m),
        _ => Obtention::Erreur("pas de preuve d'Epic que le jeu est dans ta bibliothèque".into()),
    }
}

/// Ce qu'une vérification a appris du compte Epic : vrai = connecté, faux = pas connecté, None = pas sûr.
pub fn compte_epic_vu(o: &Obtention) -> Option<bool> {
    match o {
        Obtention::Connecte => Some(true),
        Obtention::Connexion => Some(false),
        _ => None,
    }
}

/// Le bilan d'un passage sur les jeux PS Plus.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum RecoltePsPlus {
    Faite { ajoutes: u32, deja: u32, vus: u32 },
    Connexion,
    Erreur { motif: String },
}

pub fn lire_titre_psplus(titre: &str) -> Option<RecoltePsPlus> {
    let r = titre.strip_prefix("FROGTEND:")?;
    if r == "CONNEXION" {
        return Some(RecoltePsPlus::Connexion);
    }
    if let Some(n) = r.strip_prefix("PSPLUS:") {
        let v: Vec<u32> = n.split(':').filter_map(|x| x.parse().ok()).collect();
        if let [ajoutes, deja, vus] = v[..] {
            return Some(RecoltePsPlus::Faite { ajoutes, deja, vus });
        }
    }
    Some(RecoltePsPlus::Erreur { motif: r.strip_prefix("ERREUR:").unwrap_or(r).to_string() })
}

/// GOG (Seb, 02/10 : « mêmes principes » qu'Epic) : la page officielle, cachée, avec la connexion propre au profil ;
/// le script rend un bilan JSON par le titre. Amazon Prime a sa propre voie depuis le lot LU1 (Luna, plus bas) : le
/// script de 0.36.0 visait gaming.amazon.com en anglais et se taisait sur Luna.
pub const SCRIPT_GOG: &str = include_str!("../ressources/gratuits/gog.js");

/// (page de connexion, page de récupération, script) d'une boutique.
pub fn boutique_offerte(b: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match b {
        "gog" => Some(("https://www.gog.com/en", "https://www.gog.com/en", SCRIPT_GOG)),
        _ => None,
    }
}

/// Le bilan d'un passage sur GOG.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Recolte {
    /// `faite`, `connexion`, `aucun` (pas de jeu offert en ce moment), `pas_abonne` (Prime), `erreur`.
    pub etat: String,
    #[serde(default)]
    pub obtenus: Vec<String>,
    #[serde(default)]
    pub deja: u32,
    /// Prime : les offres d'autres boutiques (code à activer, compte à relier) à finir sur la page.
    #[serde(default)]
    pub a_finir: u32,
    #[serde(default)]
    pub motif: Option<String>,
}

pub fn lire_titre_recolte(titre: &str) -> Option<Recolte> {
    let j = titre.strip_prefix("FROGTEND:")?;
    Some(serde_json::from_str::<Recolte>(j).unwrap_or(Recolte { etat: "erreur".into(), motif: Some(j.chars().take(120).collect()), ..Default::default() }))
}

/// Le script de la fenêtre de connexion à Steam (lot C1) : il dit seulement si la boutique montre un compte connecté,
/// et son `steamid` (jamais le jeton de la page).
pub const SCRIPT_STEAM: &str = include_str!("../ressources/gratuits/steam.js");

/// Le script de la fenêtre cachée ouverte sur la boutique (lot C2, 0.283.0) : CONSTANT, il ne remet que l'état du
/// compte que la page affiche (voir `lire_remise_steam`). Plus de `fetch`, plus de jeton lu dans la page : le jeton vient
/// du cookie `steamLoginSecure`, lu par le cœur (`crate::boutiques::jeton_du_cookie_steam`).
pub const SCRIPT_STEAM_JETON: &str = include_str!("../ressources/gratuits/steam-jeton.js");

/// Ce que la page de la boutique dit du compte (0.283.0) : une liste FERMÉE, jamais un texte venu de la page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatPageSteam {
    Connecte,
    Deconnecte,
    /// La page n'a pas sa configuration (maintenance, vérification, page changée), ou une remise inconnue.
    SansConfiguration,
}

/// Lot C3 : la page de Steam dit que le compte est connecté, mais Frogtend n'y trouve plus le jeton.
pub const MOTIF_PAGE_STEAM_CHANGEE: &str =
    "Steam a changé sa page : Frogtend n'arrive plus à lire tes jeux pour l'instant. Tes jeux restent dans ta ludothèque ; une mise à jour de Frogtend réglera ça.";
/// Lot C3 : la page de Steam n'a plus sa configuration (page changée, maintenance ou vérification) : pas « reconnecte-toi ».
pub const MOTIF_STEAM_INHABITUEL: &str =
    "Steam ne répond pas comme d'habitude (maintenance ou page changée) : réessaie plus tard. Tes jeux restent dans ta ludothèque.";

/// I3 (relecture 0.283.0) : la page dit le compte connecté, mais le jeton du cookie paraît expiré.
pub const MOTIF_HORLOGE_DECALEE: &str =
    "L'horloge de ton PC semble décalée : Frogtend ne peut pas lire tes jeux Steam. Remets ton PC à l'heure, puis réessaie.";

/// L'erreur d'un import Steam sans jeton (ou sans liste), d'après son étape FERMÉE (0.283.0, pur, testé) :
/// « reconnecte-toi » seulement quand la connexion est vraiment perdue (page déconnectée, cookie absent, jeton
/// expiré) ; page ou cookie de forme inattendue : Steam a changé quelque chose ; liste refusée avec un jeton valable :
/// un message à part, jamais « reconnecte-toi ».
pub fn erreur_sans_jeton_steam(etape: crate::boutiques::EtapeSteam) -> crate::erreurs::Erreur {
    use crate::boutiques::{EtapeSteam as E, MOTIF_LISTE_STEAM_REFUSEE, MOTIF_RECONNECTER};
    use crate::erreurs::Erreur;
    match etape {
        E::PagePasChargee => Erreur::Reseau("Steam n'a pas répondu à temps : vérifie ta connexion à Internet, puis réessaie.".into()),
        E::Deconnecte | E::CookieAbsent | E::JetonExpire => Erreur::Refus(MOTIF_RECONNECTER.into()),
        E::SansConfiguration => Erreur::Serveur(MOTIF_STEAM_INHABITUEL.into()),
        E::CookiesIllisibles => Erreur::Disque("Frogtend n'a pas pu lire ta connexion à Steam : réessaie dans un moment.".into()),
        E::CookieFormeInattendue => Erreur::Serveur(MOTIF_PAGE_STEAM_CHANGEE.into()),
        E::HorlogeDecalee => Erreur::Refus(MOTIF_HORLOGE_DECALEE.into()),
        E::JetonAutreCompte => {
            Erreur::Refus("Le compte Steam ouvert n'est pas celui connecté à Frogtend : reconnecte-toi avec le bon compte.".into())
        }
        E::ListeRefusee => Erreur::Refus(MOTIF_LISTE_STEAM_REFUSEE.into()),
        E::ListeIndisponible => Erreur::Reseau("Steam n'a pas rendu la liste de tes jeux : réessaie dans un moment.".into()),
    }
}

/// Le jeton selon ce que la page a dit (0.283.0, pur, testé) : déconnecté, on s'arrête (le cookie n'est même pas lu
/// par l'appelant) ; page sans configuration, le cookie est essayé quand même (le jeton ne dépend plus de la page), mais
/// son absence ou sa forme inattendue disent « réponse inhabituelle ». Connecté (I3, relecture) : la page dit la
/// connexion bonne, donc jamais « reconnecte-toi » : pas de cookie, c'est que Steam a changé quelque chose ; un jeton
/// expiré, que l'horloge du PC est décalée.
pub fn jeton_selon_la_page(
    etat: EtatPageSteam,
    cookie: Result<crate::boutiques::JetonSteam, crate::boutiques::EtapeSteam>,
) -> Result<crate::boutiques::JetonSteam, crate::boutiques::EtapeSteam> {
    use crate::boutiques::EtapeSteam as E;
    match etat {
        EtatPageSteam::Deconnecte => Err(E::Deconnecte),
        EtatPageSteam::Connecte => cookie.map_err(|e| match e {
            E::CookieAbsent => E::CookieFormeInattendue,
            E::JetonExpire => E::HorlogeDecalee,
            autre => autre,
        }),
        EtatPageSteam::SansConfiguration => cookie.map_err(|e| match e {
            E::CookieAbsent | E::CookieFormeInattendue => E::SansConfiguration,
            autre => autre,
        }),
    }
}

/// Une navigation vers `https://frogtend.invalid/…` : la remise de la page (que l'appelant ANNULE). Seule
/// `…/steam-etat#connecte` ou `#deconnecte` dit un état ; toute autre remise vers frogtend.invalid vaut
/// `SansConfiguration` (rien de la page n'est gardé). Toute autre adresse : None (navigation ordinaire).
pub fn lire_remise_steam(url: &tauri::Url) -> Option<EtatPageSteam> {
    if url.scheme() != "https" || url.host_str() != Some("frogtend.invalid") {
        return None;
    }
    Some(match (url.path(), url.fragment()) {
        ("/steam-etat", Some("connecte")) => EtatPageSteam::Connecte,
        ("/steam-etat", Some("deconnecte")) => EtatPageSteam::Deconnecte,
        _ => EtatPageSteam::SansConfiguration,
    })
}

/// La page officielle de connexion à Steam ; après la connexion, Steam ramène à la boutique (`/explore/`).
pub const CONNEXION_STEAM: &str = "https://store.steampowered.com/login/?redir=explore%2F";

/// Les seuls hôtes où la fenêtre de connexion à Steam peut aller (revue de l'expert, 19/11) : la boutique (page de
/// connexion et code Steam Guard y sont), le service de connexion, l'aide (mot de passe oublié, Steam Guard perdu) et
/// la communauté (connexion par l'application Steam). Tout autre lien est refusé.
const HOTES_STEAM: [&str; 4] = ["store.steampowered.com", "login.steampowered.com", "help.steampowered.com", "steamcommunity.com"];

/// La fenêtre de connexion à Steam peut-elle aller à cette adresse ? HTTPS, port normal, hôte EXACT de `HOTES_STEAM`.
pub fn navigation_steam(url: &tauri::Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.host_str().is_some_and(|h| HOTES_STEAM.contains(&h.to_ascii_lowercase().as_str()))
}

/// Est-ce une page de la boutique Steam elle-même (seule origine dont le titre « FROGTEND:STEAM » est cru) ?
pub fn page_de_la_boutique_steam(url: &tauri::Url) -> bool {
    url.scheme() == "https" && url.port().is_none() && url.username().is_empty() && url.host_str().is_some_and(|h| h.eq_ignore_ascii_case("store.steampowered.com"))
}

// ───────────────────────────── GOG : les jeux du compte (lot C4a) ─────────────────────────────

/// Le script de la fenêtre CACHÉE qui lit les jeux du compte GOG connecté dans le navigateur du profil (lot C4a) :
/// voir `lire_remise_gog`.
pub const SCRIPT_GOG_JEUX: &str = include_str!("../ressources/gratuits/gog-jeux.js");

/// La page où la fenêtre cachée lit les jeux GOG (la même boutique que la connexion et le jeu offert).
pub const PAGE_GOG: &str = "https://www.gog.com/en";

/// Le plus grand nombre de morceaux accepté pour une liste (50 jeux par morceau : 20 000 jeux, bien au-delà d'un vrai
/// compte ; le script plafonne de son côté à 100 pages de 100 jeux, jeux cachés compris).
pub const MORCEAUX_GOG_MAX: usize = 400;

/// Un jeu du compte GOG tel que la page le remet : seulement son numéro (chiffres), son titre et l'adresse brute de son
/// image (normalisée ensuite par `boutiques::image_gog`). Rien d'autre n'est jamais remis.
#[derive(Clone, Debug, PartialEq)]
pub struct JeuGogLu {
    pub id: String,
    pub titre: String,
    pub image: String,
}

/// Ce que la page de GOG remet au cœur par une navigation (annulée) vers `https://frogtend.invalid/…`.
#[derive(PartialEq)]
pub enum RemiseGog {
    /// Le compte connecté (`userId`, chiffres seulement).
    Compte(String),
    /// Le morceau `k` sur `n` de la liste des jeux.
    Morceau { k: usize, n: usize, jeux: Vec<JeuGogLu> },
    /// Pas de liste : l'étape, en quelques mots sûrs (lettres, chiffres, tirets), pour le journal et le message.
    Absent(String),
    /// La page avance (le nombre de pages déjà demandées à GOG) : le délai sans nouvelle repart de zéro.
    Progres(usize),
    /// Le bilan de la lecture (0.217.1, pour le journal) : des nombres et des numéros de jeux écartés, jamais le compte.
    Bilan(String),
}

impl std::fmt::Debug for RemiseGog {
    // Le numéro du compte ne s'écrit jamais (journal, message d'un test) ; d'un morceau, seulement sa place et sa taille.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemiseGog::Compte(_) => f.write_str("Compte(<caché>)"),
            RemiseGog::Morceau { k, n, jeux } => write!(f, "Morceau({k}/{n}, {} jeu(x))", jeux.len()),
            RemiseGog::Absent(e) => write!(f, "Absent({e})"),
            RemiseGog::Progres(n) => write!(f, "Progres({n})"),
            RemiseGog::Bilan(b) => write!(f, "Bilan({b})"),
        }
    }
}

/// Le compte remis par la page (0.218.2) : (numéro du site, numéro Galaxy) ; sans numéro Galaxy, le même deux fois.
pub fn separer_compte_gog(remis: &str) -> (String, String) {
    match remis.split_once('-') {
        Some((site, galaxy)) => (site.to_string(), galaxy.to_string()),
        None => (remis.to_string(), remis.to_string()),
    }
}

/// Un numéro GOG (compte ou jeu) : des chiffres seulement, 1 à 20.
pub fn numero_gog(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && s.bytes().all(|c| c.is_ascii_digit())
}

/// Lit un morceau de la liste (`<k>/<n>/<JSON en base64url>`, le JSON étant `[[id, titre, image], …]`). Tout morceau
/// d'une forme inattendue est refusé EN ENTIER (`None`) : un id qui n'est pas un numéro, un titre vide, un champ en trop
/// ou en moins veulent dire que la page a changé — jamais une liste devinée.
fn lire_morceau_gog(fragment: &str) -> Option<(usize, usize, Vec<JeuGogLu>)> {
    let (k, n, l) = decouper_morceau(fragment, MORCEAUX_GOG_MAX, 100)?;
    let mut jeux = Vec::with_capacity(l.len());
    for j in l {
        let a = j.as_array().filter(|a| a.len() == 3)?;
        let id = a[0].as_str().filter(|s| numero_gog(s))?;
        let titre = a[1].as_str().map(str::trim).filter(|t| !t.is_empty() && t.chars().count() <= 300)?;
        let image = a[2].as_str().filter(|i| i.len() <= 300)?;
        jeux.push(JeuGogLu { id: id.to_string(), titre: titre.to_string(), image: image.to_string() });
    }
    Some((k, n, jeux))
}

/// Le découpage commun d'un morceau remis par une page (GOG, Luna) : `<k>/<n>/<JSON en base64url>`, le JSON étant une
/// liste d'au plus `par_morceau` éléments ; `n` de 1 à `max_morceaux`, `k < n`. Toute autre forme : `None`.
fn decouper_morceau(fragment: &str, max_morceaux: usize, par_morceau: usize) -> Option<(usize, usize, Vec<Value>)> {
    let mut parts = fragment.splitn(3, '/');
    let k: usize = parts.next()?.parse().ok()?;
    let n: usize = parts.next()?.parse().ok()?;
    if n == 0 || n > max_morceaux || k >= n {
        return None;
    }
    let brut = crate::boutiques::base64url(parts.next()?)?;
    let v: Value = serde_json::from_slice(&brut).ok()?;
    let l = v.as_array()?;
    if l.len() > par_morceau {
        return None;
    }
    Some((k, n, l.clone()))
}

/// Une étape remise par une page, réduite à des caractères sûrs (lettres, chiffres, tirets), 60 au plus.
pub(crate) fn etape_sure(fragment: &str) -> String {
    let etape: String = fragment.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(60).collect();
    if etape.is_empty() {
        "sans-detail".into()
    } else {
        etape
    }
}

/// Une navigation vers `https://frogtend.invalid/gog-compte#<userId>`, `…/gog-jeux#<k>/<n>/<données>` ou
/// `…/gog-absent#<étape>` : la remise de la page (que l'appelant ANNULE). Toute autre adresse : `None` (navigation
/// ordinaire). Une remise de forme inattendue : `Absent` (jamais une valeur devinée).
pub fn lire_remise_gog(url: &tauri::Url) -> Option<RemiseGog> {
    if url.scheme() != "https" || url.host_str() != Some("frogtend.invalid") || url.port().is_some() {
        return None;
    }
    let fragment = url.fragment().unwrap_or("");
    Some(match url.path() {
        // « <userId> » ou « <userId>-<galaxyUserId> » (0.218.2) : des chiffres seulement.
        "/gog-compte" if fragment.split('-').count() <= 2 && fragment.split('-').all(numero_gog) => RemiseGog::Compte(fragment.to_string()),
        "/gog-compte" => RemiseGog::Absent("compte-de-forme-inattendue".into()),
        "/gog-progres" => RemiseGog::Progres(fragment.parse().unwrap_or(0)),
        "/gog-bilan" => RemiseGog::Bilan(fragment.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(900).collect()),
        "/gog-jeux" => match lire_morceau_gog(fragment) {
            Some((k, n, jeux)) => RemiseGog::Morceau { k, n, jeux },
            None => RemiseGog::Absent("morceau-de-forme-inattendue".into()),
        },
        _ => {
            let etape: String = fragment.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(60).collect();
            RemiseGog::Absent(if etape.is_empty() { "sans-detail".into() } else { etape })
        }
    })
}

/// Où en est la réception d'une liste GOG (pur, testé) : le compte d'abord, puis les morceaux 0, 1, … n-1 DANS L'ORDRE.
#[derive(Default)]
pub struct ReceptionGog {
    compte: Option<String>,
    n: Option<usize>,
    recus: usize,
    jeux: Vec<JeuGogLu>,
    bilan: Option<String>,
}

/// Ce que le cœur fait après une remise.
#[derive(Debug, PartialEq)]
pub enum SuiteGog {
    /// Demander à la page le morceau `k`.
    Demander(usize),
    /// Rien à faire : attendre la suite (la page avance).
    Attendre,
    /// Tout est reçu : (compte, jeux sans doublon).
    Fini(String, Vec<JeuGogLu>),
    /// La page dit pourquoi elle n'a rien (étape sûre).
    Absent(String),
    /// La remise ne suit pas le protocole (morceau manquant, désordre, compte absent) : échec, rien n'est écrit.
    Echec(String),
}

impl ReceptionGog {
    pub fn recevoir(&mut self, r: RemiseGog) -> SuiteGog {
        match r {
            RemiseGog::Absent(e) => SuiteGog::Absent(e),
            // Le bilan arrive juste avant le compte : gardé pour le journal, il ne change rien à la suite.
            RemiseGog::Bilan(b) => {
                self.bilan = Some(b);
                SuiteGog::Attendre
            }
            // La page avance encore (avant le compte) ; une fois les morceaux commencés, c'est une page rechargée.
            RemiseGog::Progres(_) if self.recus == 0 => SuiteGog::Attendre,
            RemiseGog::Progres(_) => SuiteGog::Echec("page-rechargee-pendant-la-remise".into()),
            RemiseGog::Compte(c) if self.compte.is_none() => {
                self.compte = Some(c);
                SuiteGog::Demander(0)
            }
            // La page www.gog.com s'est rechargée avant le premier morceau : son script, relancé, redonne le MÊME compte ;
            // le morceau 0 lui est redemandé (la liste de la page d'avant est oubliée avec elle).
            RemiseGog::Compte(c) if self.compte.as_ref() == Some(&c) && self.recus == 0 => SuiteGog::Demander(0),
            RemiseGog::Compte(c) if self.compte.as_ref() == Some(&c) => SuiteGog::Echec("page-rechargee-pendant-la-remise".into()),
            RemiseGog::Compte(_) => SuiteGog::Echec("autre-compte-pendant-la-lecture".into()),
            RemiseGog::Morceau { .. } if self.compte.is_none() => SuiteGog::Echec("morceau-avant-le-compte".into()),
            RemiseGog::Morceau { k, n, jeux } => {
                if self.n.is_some_and(|m| m != n) {
                    return SuiteGog::Echec("nombre-de-morceaux-change".into());
                }
                if k != self.recus {
                    return SuiteGog::Echec("morceau-dans-le-desordre".into());
                }
                self.n = Some(n);
                self.recus += 1;
                for j in jeux {
                    if !self.jeux.iter().any(|x| x.id == j.id) {
                        self.jeux.push(j);
                    }
                }
                if self.recus == n {
                    SuiteGog::Fini(self.compte.clone().unwrap_or_default(), std::mem::take(&mut self.jeux))
                } else {
                    SuiteGog::Demander(self.recus)
                }
            }
        }
    }

    /// Le nombre de morceaux reçus (journal).
    pub fn recus(&self) -> usize {
        self.recus
    }

    /// Le bilan de lecture remis par la page (journal), s'il est arrivé.
    pub fn bilan(&self) -> Option<String> {
        self.bilan.clone()
    }
}

/// Le message d'une lecture GOG sans liste, d'après l'étape remise (pur, testé). `None` : le compte n'est pas connecté
/// (« reconnecte-toi », dit par l'appelant). Seule la page qui DIT « pas connecté » mène à « reconnecte-toi ».
pub fn erreur_sans_jeux_gog(etape: &str) -> Option<crate::erreurs::Erreur> {
    use crate::erreurs::Erreur;
    match etape {
        "deconnecte" => None,
        "trop-de-demandes" => Some(Erreur::Reseau("GOG demande d'attendre un peu avant de réessayer : réessaie dans un moment. Tes jeux restent dans ta ludothèque.".into())),
        "erreur-reseau" => Some(Erreur::Reseau("GOG n'a pas répondu : vérifie ta connexion à Internet, puis réessaie.".into())),
        _ => Some(Erreur::Serveur(MOTIF_GOG_INHABITUEL.into())),
    }
}

/// GOG ne répond pas comme d'habitude (page changée, maintenance) : pas « reconnecte-toi ».
pub const MOTIF_GOG_INHABITUEL: &str =
    "GOG ne répond pas comme d'habitude (maintenance ou page changée) : réessaie plus tard. Tes jeux restent dans ta ludothèque.";

/// La fenêtre cachée de lecture des jeux GOG peut-elle aller à cette adresse ? HTTPS, port normal, sans identifiant,
/// hôte EXACT www.gog.com (jamais un sous-domaine, ni « www.gog.com.autre »).
pub fn navigation_gog(url: &tauri::Url) -> bool {
    url.scheme() == "https" && url.port().is_none() && url.username().is_empty() && url.password().is_none() && url.host_str().is_some_and(|h| h.eq_ignore_ascii_case("www.gog.com"))
}

/// Un identifiant Steam 64 bits d'une personne : 17 chiffres, dans la plage des comptes individuels
/// (76561197960265728 et au-delà, univers « public »). Tout le reste est refusé.
pub fn steamid_valide(s: &str) -> bool {
    s.len() == 17 && s.bytes().all(|c| c.is_ascii_digit()) && s.starts_with("7656119") && s.parse::<u64>().is_ok_and(|n| n >= 76_561_197_960_265_728)
}

/// Ce que le script de Steam a vu sur la page.
#[derive(Clone, Debug, PartialEq)]
pub enum ConnexionSteam {
    Connecte(String),
    PasConnecte,
}

/// Lit le titre posé par `steam.js` : `None` si ce n'est pas le sien, ou si le `steamid` n'est pas valide (le script
/// n'est jamais cru sur parole).
pub fn lire_titre_steam(titre: &str) -> Option<ConnexionSteam> {
    #[derive(Deserialize)]
    struct Vu {
        connecte: bool,
        #[serde(default)]
        steamid: String,
    }
    let v: Vu = serde_json::from_str(titre.strip_prefix("FROGTEND:STEAM:")?).ok()?;
    match v.connecte {
        true if steamid_valide(&v.steamid) => Some(ConnexionSteam::Connecte(v.steamid)),
        true => None,
        false => Some(ConnexionSteam::PasConnecte),
    }
}

/// Un jeton a-t-il la forme d'un JWT (trois morceaux en base64url, taille raisonnable) ?
pub fn forme_de_jwt(j: &str) -> bool {
    let morceaux: Vec<&str> = j.split('.').collect();
    j.len() <= 8192 && morceaux.len() == 3 && morceaux.iter().all(|m| !m.is_empty() && m.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'))
}

/// Les sites d'IDENTITÉ qu'une fenêtre de connexion peut ouvrir (connexion par Google, Apple, Microsoft, Steam, la
/// boutique elle-même…), en HTTPS seulement (revue des experts, 18/11 : jamais « tout site en https »).
pub fn site_d_identite(url: &tauri::Url) -> bool {
    if url.scheme() != "https" {
        return false;
    }
    let Some(h) = url.host_str().map(|h| h.trim_end_matches('.').to_ascii_lowercase()) else { return false };
    let sous = |d: &str| h == d || h.ends_with(&format!(".{d}"));
    // Steam (lot C1) : sa boutique, sa page de connexion et son aide (Steam Guard, compte perdu) ; rien d'autre.
    const EXACTS: [&str; 8] = [
        "accounts.google.com",
        "appleid.apple.com",
        "login.live.com",
        "login.microsoftonline.com",
        "steamcommunity.com",
        "store.steampowered.com",
        "login.steampowered.com",
        "help.steampowered.com",
    ];
    const DOMAINES: [&str; 10] = ["epicgames.com", "playstation.com", "sony.com", "gog.com", "facebook.com", "xbox.com", "nintendo.com", "disney.com", "lego.com", "amazon.com"];
    // Amazon : ses sites nationaux (`*.amazon.<pays>`), jamais un « amazon » au milieu d'un autre domaine.
    EXACTS.contains(&h.as_str()) || DOMAINES.iter().any(|d| sous(d)) || PAYS_AMAZON.iter().any(|p| sous(&format!("amazon.{p}")))
}

/// Les sites nationaux d'Amazon (`amazon.<pays>`), en plus d'`amazon.com`.
const PAYS_AMAZON: [&str; 14] = ["fr", "de", "it", "es", "nl", "se", "pl", "ca", "co.uk", "co.jp", "com.au", "com.br", "com.be", "com.mx"];

/// L'hôte (en minuscules, sans point final) d'une adresse https sans port ni identifiant ; sinon `None`.
pub(crate) fn hote_https(url: &tauri::Url) -> Option<String> {
    (url.scheme() == "https" && url.port().is_none() && url.username().is_empty() && url.password().is_none())
        .then(|| url.host_str().map(|h| h.trim_end_matches('.').to_ascii_lowercase()))
        .flatten()
}

/// `amazon.com`, `amazon.<pays>` ou l'un de leurs sous-domaines (jamais « amazon » au milieu d'un autre domaine).
pub(crate) fn hote_amazon(h: &str) -> bool {
    std::iter::once("com").chain(PAYS_AMAZON).any(|p| {
        let d = format!("amazon.{p}");
        h == d || h.ends_with(&format!(".{d}"))
    })
}

/// `luna.amazon.com` ou `luna.amazon.<pays>`, exactement.
pub(crate) fn hote_luna(h: &str) -> bool {
    std::iter::once("com").chain(PAYS_AMAZON).any(|p| h == format!("luna.amazon.{p}"))
}

// ───────────────────────────── Amazon Prime (Luna) : les offres (lot LU1, lecture seule) ─────────────────────────────

/// Le script de la fenêtre CACHÉE qui lit les offres d'Amazon Prime sur Luna (lot LU1) : voir `lire_remise_luna`.
pub const SCRIPT_LUNA: &str = include_str!("../ressources/gratuits/luna.js");

/// L'adresse d'entrée : gaming.amazon.com redirige vers la page Luna du pays du compte (relevé avec Seb le 19/12 :
/// `luna.amazon.fr`, liste « Récupérer des jeux »). Réglée ici seulement, jamais dans l'interface.
pub const ENTREE_LUNA: &str = "https://gaming.amazon.com/home";

/// Le plus grand nombre de morceaux accepté (25 offres par morceau : 1 000 offres, bien au-delà d'une vraie page).
pub const MORCEAUX_LUNA_MAX: usize = 40;
/// Le nombre d'offres d'un morceau (le même que `PAR_MORCEAU` de `luna.js`).
pub const OFFRES_PAR_MORCEAU_LUNA: usize = 25;

/// Le script de la fenêtre de CONNEXION à Amazon : le même, en mode connexion (il ne lit rien et dit seulement
/// « connecté » quand Luna montre un compte connecté).
pub fn script_luna_connexion() -> String {
    format!("window.__frogtendMode = 'connexion';\n{SCRIPT_LUNA}")
}

/// Les boutiques d'une offre Luna (la pastille de la vignette).
pub const BOUTIQUES_LUNA: [&str; 6] = ["amazon", "epic", "gog", "legacy", "luna", "inconnue"];
/// Les états d'une offre Luna (le bouton de la carte).
pub const ETATS_LUNA: [&str; 4] = ["a_recuperer", "recupere", "jouer", "inconnu"];

/// Une offre d'Amazon Prime telle que Frogtend la garde : seulement ces champs, jamais un autre texte de la page.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OffreLuna {
    pub titre: String,
    /// La vignette, seulement sous la forme stricte des images d'Amazon (`boutiques::image_autorisee`).
    #[serde(default)]
    pub image: Option<String>,
    /// `amazon`, `epic`, `gog`, `legacy`, `luna` ou `inconnue`.
    pub boutique: String,
    /// `a_recuperer`, `recupere`, `jouer` (jeu Luna en nuage) ou `inconnu`.
    pub etat: String,
    /// La fiche de l'offre sur Luna (https, hôte Luna exact, sans paramètre).
    #[serde(default)]
    pub lien: Option<String>,
    /// AAAA-MM-JJ, si la carte la montre.
    #[serde(default)]
    pub date_limite: Option<String>,
    /// Lot LU2a : la boutique SUPPOSÉE d'après la fin du nom de l'offre dans son adresse (`-epic`, `-gog`, `-aga` =
    /// Amazon, `-legacy`), toujours recalculée depuis `lien` (jamais crue d'un fichier ni de la page). Un indice
    /// seulement : la pastille « Epic ? » de l'interface, jamais une preuve.
    #[serde(default)]
    pub boutique_supposee: Option<String>,
    /// Lot LU2a : la boutique CONFIRMÉE sur la fiche de l'offre au moment de la récupérer (`amazon`, `epic`, `gog`,
    /// `legacy`), gardée dans la liste du profil (et reportée d'une lecture à la suivante, même adresse).
    #[serde(default)]
    pub boutique_confirmee: Option<String>,
    /// Lot LU2a : la fiche a dit « compte Epic pas relié » (« Ce jeu se récupère sur Epic ») ; gardé dans la liste.
    #[serde(default)]
    pub epic_non_relie: bool,
}

/// La dernière liste des offres lue pour un profil (`<profil>/gratuits/luna.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ListeLuna {
    /// Quand elle a été lue (secondes depuis 1970).
    pub lu_le: u64,
    /// Abonné à Prime : vrai, faux, ou `None` si la page ne permettait pas de le dire.
    #[serde(default)]
    pub prime: Option<bool>,
    #[serde(default)]
    pub offres: Vec<OffreLuna>,
}

/// Une adresse de fiche d'offre : https, hôte Luna exact, sans identifiant ni port ; rendue sans paramètre ni ancre.
pub fn lien_luna(brut: &str) -> Option<String> {
    let u = tauri::Url::parse(brut.trim()).ok()?;
    // L'adresse est RECONSTRUITE avec l'hôte nettoyé (minuscules, sans point final) : jamais l'hôte brut de la page.
    let h = hote_https(&u).filter(|h| hote_luna(h))?;
    let s = format!("https://{h}{}", u.path());
    (s.len() <= 500).then_some(s)
}

/// Une date limite AAAA-MM-JJ plausible (mois 1-12, jour 1-31), sinon `None`.
pub fn date_luna(brut: &str) -> Option<String> {
    let b = brut.as_bytes();
    let chiffres = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !chiffres(0..4) || !chiffres(5..7) || !chiffres(8..10) {
        return None;
    }
    let (m, j): (u32, u32) = (brut[5..7].parse().ok()?, brut[8..10].parse().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&j)).then(|| brut.to_string())
}

/// Une offre remise par la page (`[titre, image, boutique, etat, lien, date]`, des textes). `None` : forme inattendue
/// (le morceau entier est alors refusé). Une image, un lien ou une date d'une forme non permise sont seulement oubliés.
fn offre_luna(v: &Value) -> Option<OffreLuna> {
    let a = v.as_array().filter(|a| a.len() == 6)?;
    let s: Vec<&str> = a.iter().map(Value::as_str).collect::<Option<_>>()?;
    let titre = s[0].trim();
    if titre.is_empty() || titre.chars().count() > 300 || !BOUTIQUES_LUNA.contains(&s[2]) || !ETATS_LUNA.contains(&s[3]) {
        return None;
    }
    let lien = lien_luna(s[4]);
    Some(OffreLuna {
        titre: titre.to_string(),
        image: Some(s[1].trim()).filter(|i| crate::boutiques::image_luna_permise(i)).map(String::from),
        boutique: s[2].to_string(),
        etat: s[3].to_string(),
        boutique_supposee: lien.as_deref().and_then(crate::luna_action::boutique_supposee_luna).map(String::from),
        lien,
        date_limite: date_luna(s[5]),
        boutique_confirmee: None,
        epic_non_relie: false,
    })
}

/// Ce que la page de Luna remet au cœur par une navigation (annulée) vers `https://frogtend.invalid/…`.
#[derive(PartialEq)]
pub enum RemiseLuna {
    /// La page avance (le nombre de cartes vues) : le délai sans nouvelle repart de zéro.
    Progres(usize),
    /// La liste est prête : abonné à Prime (ou `None`), le nombre de morceaux, et le nombre de cartes vues avant et
    /// après le défilement (pour le journal).
    Entete { prime: Option<bool>, n: usize, cartes: (usize, usize) },
    /// Le morceau `k` sur `n`.
    Morceau { k: usize, n: usize, offres: Vec<OffreLuna> },
    /// Pas de liste : l'étape (caractères sûrs).
    Absent(String),
    /// Aucune carte reconnue : le repère de connexion était-il présent (`c1`) ? Puis le relevé : nos repères CONNUS
    /// (`REPERES_LUNA`) et leur nombre, rien d'autre.
    PageChangee { connecte: bool, reperes: Vec<(String, u32)> },
    /// Fenêtre de connexion : Luna montre un compte connecté.
    Connecte,
    /// Le relevé des pastilles (diagnostic, jamais journalisé).
    Releve(Vec<ReleveCarteLuna>),
}

impl std::fmt::Debug for RemiseLuna {
    // D'un morceau, seulement sa place et sa taille : jamais un titre ni une adresse (journal, message d'un test).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemiseLuna::Progres(n) => write!(f, "Progres({n})"),
            RemiseLuna::Entete { prime, n, cartes } => write!(f, "Entete(prime {prime:?}, {n} morceau(x), cartes {} puis {})", cartes.0, cartes.1),
            RemiseLuna::Morceau { k, n, offres } => write!(f, "Morceau({k}/{n}, {} offre(s))", offres.len()),
            RemiseLuna::Absent(e) => write!(f, "Absent({e})"),
            RemiseLuna::PageChangee { connecte, reperes } => write!(f, "PageChangee(connecté {connecte}, {})", diagnostic_luna(reperes)),
            RemiseLuna::Connecte => f.write_str("Connecte"),
            RemiseLuna::Releve(c) => write!(f, "Releve({} carte(s))", c.len()),
        }
    }
}

/// Le relevé de diagnostic en une ligne pour le journal : `nom:nombre, …` (des identifiants et des nombres seulement).
pub fn diagnostic_luna(d: &[(String, u32)]) -> String {
    if d.is_empty() {
        return "aucun repère data-a-target".into();
    }
    d.iter().map(|(n, c)| format!("{n}:{c}")).collect::<Vec<_>>().join(", ")
}

/// Les seuls noms qu'un relevé de diagnostic peut contenir : les clés de `SEL` dans `luna.js` (nos repères connus),
/// plus `total` (le nombre de tous les éléments `data-a-target`). Jamais un nom lu dans la page.
pub const REPERES_LUNA: [&str; 11] = ["connecte", "connexion", "ongletJeux", "liste", "offre", "commentJouer", "titre", "fiche", "essaiPrime", "bandeau", "total"];

/// Le relevé remis (`c<0|1>.` puis `[[nom, nombre], …]` en base64url) : (repère de connexion vu, relevé). Un nom qui
/// n'est pas dans `REPERES_LUNA` fait rejeter tout le relevé. Une forme inattendue : pas connecté, relevé vide (la
/// page a quand même changé).
fn lire_diagnostic_luna(fragment: &str) -> (bool, Vec<(String, u32)>) {
    let (connecte, reste) = match fragment.split_once('.') {
        Some(("c1", r)) => (true, r),
        Some(("c0", r)) => (false, r),
        _ => return (false, Vec::new()),
    };
    let lu = || -> Option<Vec<(String, u32)>> {
        let v: Value = serde_json::from_slice(&crate::boutiques::base64url(reste)?).ok()?;
        let l = v.as_array().filter(|l| l.len() <= REPERES_LUNA.len())?;
        l.iter()
            .map(|x| {
                let a = x.as_array().filter(|a| a.len() == 2)?;
                let nom = a[0].as_str().filter(|n| REPERES_LUNA.contains(n))?;
                let nombre = u32::try_from(a[1].as_u64()?).ok()?;
                Some((nom.to_string(), nombre))
            })
            .collect()
    };
    (connecte, lu().unwrap_or_default())
}

/// Une navigation vers `https://frogtend.invalid/luna-…` : la remise de la page (que l'appelant ANNULE). Toute autre
/// adresse : `None` (navigation ordinaire). Une remise de forme inattendue : `Absent` (jamais une valeur devinée).
pub fn lire_remise_luna(url: &tauri::Url) -> Option<RemiseLuna> {
    if url.scheme() != "https" || url.host_str() != Some("frogtend.invalid") || url.port().is_some() {
        return None;
    }
    let fragment = url.fragment().unwrap_or("");
    Some(match url.path() {
        "/luna-progres" => RemiseLuna::Progres(fragment.parse().unwrap_or(0)),
        "/luna-entete" => {
            let parties: Vec<&str> = fragment.split('-').collect();
            let lu = (parties.len() == 4).then_some(()).and_then(|_| {
                let prime = match parties[0] {
                    "1" => Some(true),
                    "0" => Some(false),
                    "x" => None,
                    _ => return None,
                };
                let n: usize = parties[1].parse().ok().filter(|n| (1..=MORCEAUX_LUNA_MAX).contains(n))?;
                let nombre = |t: &str| t.parse::<usize>().ok().filter(|c| *c <= 100_000);
                Some(RemiseLuna::Entete { prime, n, cartes: (nombre(parties[2])?, nombre(parties[3])?) })
            });
            lu.unwrap_or_else(|| RemiseLuna::Absent("entete-de-forme-inattendue".into()))
        }
        "/luna-offres" => {
            let lu = decouper_morceau(fragment, MORCEAUX_LUNA_MAX, OFFRES_PAR_MORCEAU_LUNA)
                .and_then(|(k, n, l)| Some(RemiseLuna::Morceau { k, n, offres: l.iter().map(offre_luna).collect::<Option<_>>()? }));
            lu.unwrap_or_else(|| RemiseLuna::Absent("morceau-de-forme-inattendue".into()))
        }
        "/luna-changee" => {
            let (connecte, reperes) = lire_diagnostic_luna(fragment);
            RemiseLuna::PageChangee { connecte, reperes }
        }
        "/luna-connecte" => RemiseLuna::Connecte,
        "/luna-releve" => RemiseLuna::Releve(lire_releve_luna(fragment)),
        _ => RemiseLuna::Absent(etape_sure(fragment)),
    })
}

/// Où en est la réception d'une liste Luna (pur, testé) : l'en-tête d'abord, puis les morceaux 0 … n-1 DANS L'ORDRE.
#[derive(Default)]
pub struct ReceptionLuna {
    entete: Option<(Option<bool>, usize)>,
    recus: usize,
    offres: Vec<OffreLuna>,
    /// Le nombre de cartes vues avant et après le défilement (en-tête ; pour le journal).
    cartes: Option<(usize, usize)>,
    /// Le relevé des pastilles, s'il est arrivé avant le premier morceau.
    releve: Option<Vec<ReleveCarteLuna>>,
}

/// Ce que le cœur fait après une remise de Luna.
#[derive(PartialEq)]
pub enum SuiteLuna {
    /// Demander à la page le morceau `k`.
    Demander(usize),
    /// Attendre la suite (la page avance).
    Attendre,
    /// Tout est reçu : (abonné à Prime, offres sans doublon).
    Fini(Option<bool>, Vec<OffreLuna>),
    /// La page dit pourquoi elle n'a rien (étape sûre).
    Absent(String),
    /// Aucune carte reconnue : (repère de connexion vu, relevé de diagnostic).
    PageChangee { connecte: bool, reperes: Vec<(String, u32)> },
    /// La remise ne suit pas le protocole : échec, rien n'est écrit.
    Echec(String),
}

impl std::fmt::Debug for SuiteLuna {
    // Écrit à la main : d'une liste finie, seulement des nombres, jamais un titre ni une adresse (journal, test).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SuiteLuna::Demander(k) => write!(f, "Demander({k})"),
            SuiteLuna::Attendre => f.write_str("Attendre"),
            SuiteLuna::Fini(prime, offres) => write!(f, "Fini(prime {prime:?}, {} offre(s) : {})", offres.len(), bilan_luna(offres)),
            SuiteLuna::Absent(e) => write!(f, "Absent({e})"),
            SuiteLuna::PageChangee { connecte, reperes } => write!(f, "PageChangee(connecté {connecte}, {})", diagnostic_luna(reperes)),
            SuiteLuna::Echec(e) => write!(f, "Echec({e})"),
        }
    }
}

impl ReceptionLuna {
    pub fn recevoir(&mut self, r: RemiseLuna) -> SuiteLuna {
        match r {
            RemiseLuna::Absent(e) => SuiteLuna::Absent(e),
            RemiseLuna::PageChangee { connecte, reperes } => SuiteLuna::PageChangee { connecte, reperes },
            // Une remise de la fenêtre de connexion n'a rien à faire ici.
            RemiseLuna::Connecte => SuiteLuna::Attendre,
            // Le relevé (diagnostic) : gardé s'il arrive avant le premier morceau, jamais une cause d'échec.
            RemiseLuna::Releve(c) => {
                if self.recus == 0 && !c.is_empty() {
                    self.releve = Some(c);
                }
                SuiteLuna::Attendre
            }
            RemiseLuna::Progres(_) if self.recus == 0 => SuiteLuna::Attendre,
            RemiseLuna::Progres(_) => SuiteLuna::Echec("page-rechargee-pendant-la-remise".into()),
            RemiseLuna::Entete { prime, n, cartes } => match self.entete {
                None => {
                    self.entete = Some((prime, n));
                    self.cartes = Some(cartes);
                    SuiteLuna::Demander(0)
                }
                // La page s'est rechargée avant le premier morceau : son script redonne le même en-tête.
                Some(e) if e == (prime, n) && self.recus == 0 => {
                    self.cartes = Some(cartes);
                    SuiteLuna::Demander(0)
                }
                Some(_) => SuiteLuna::Echec("page-rechargee-pendant-la-remise".into()),
            },
            RemiseLuna::Morceau { k, n, offres } => {
                let Some((prime, attendu)) = self.entete else { return SuiteLuna::Echec("morceau-avant-l-entete".into()) };
                if n != attendu {
                    return SuiteLuna::Echec("nombre-de-morceaux-change".into());
                }
                if k != self.recus {
                    return SuiteLuna::Echec("morceau-dans-le-desordre".into());
                }
                self.recus += 1;
                for o in offres {
                    if !self.offres.iter().any(|x| x.titre == o.titre && x.lien == o.lien) {
                        self.offres.push(o);
                    }
                }
                if self.recus == n {
                    SuiteLuna::Fini(prime, std::mem::take(&mut self.offres))
                } else {
                    SuiteLuna::Demander(self.recus)
                }
            }
        }
    }

    /// Le nombre de morceaux reçus (journal).
    pub fn recus(&self) -> usize {
        self.recus
    }

    /// Le relevé des pastilles reçu (rendu une fois).
    pub fn prendre_releve(&mut self) -> Option<Vec<ReleveCarteLuna>> {
        self.releve.take()
    }

    /// Le nombre de cartes vues avant et après le défilement, si l'en-tête est arrivé (journal).
    pub fn cartes(&self) -> Option<(usize, usize)> {
        self.cartes
    }
}

/// La fenêtre cachée de lecture des offres peut-elle aller à cette adresse ? HTTPS, port normal, sans identifiant, et
/// un site d'Amazon (`amazon.com`, `amazon.<pays>` et leurs sous-domaines : Luna, gaming.amazon.com et les pages de
/// connexion d'Amazon). Rien d'autre.
pub fn navigation_luna(url: &tauri::Url) -> bool {
    hote_https(url).is_some_and(|h| hote_amazon(&h))
}

/// Est-ce une page de Luna elle-même (seule origine où tourne le script) ?
pub fn page_luna(url: &tauri::Url) -> bool {
    hote_https(url).is_some_and(|h| hote_luna(&h))
}

/// Est-ce la page de connexion d'Amazon (`/ap/signin` d'un site Amazon) ? Dans la fenêtre cachée, elle veut dire « pas
/// connecté » (la page ne serait jamais montrée).
pub fn page_connexion_amazon(url: &tauri::Url) -> bool {
    hote_https(url).is_some_and(|h| hote_amazon(&h)) && url.path().starts_with("/ap/")
}

/// Ce que la fenêtre CACHÉE fait d'une page chargée (pur, testé).
#[derive(Debug, PartialEq)]
pub enum PageChargeeLuna {
    /// Une page de Luna : le script y tourne.
    Luna,
    /// L'adresse d'entrée (gaming.amazon.com, qui redirige vers Luna) : on attend la suite.
    Entree,
    /// La page de connexion d'Amazon : « pas connecté ».
    Connexion,
    /// Une autre page d'Amazon : « hors de Luna », tout de suite (jamais 60 s d'attente pour rien).
    HorsLuna,
}

/// Le sort d'une page chargée dans la fenêtre cachée (seules les pages d'Amazon y arrivent : `navigation_luna`).
pub fn page_chargee_luna(url: &tauri::Url) -> PageChargeeLuna {
    let entree = tauri::Url::parse(ENTREE_LUNA).ok().and_then(|e| e.host_str().map(str::to_string));
    if page_luna(url) {
        PageChargeeLuna::Luna
    } else if page_connexion_amazon(url) {
        PageChargeeLuna::Connexion
    } else if hote_https(url).is_some_and(|h| Some(h) == entree) {
        PageChargeeLuna::Entree
    } else {
        PageChargeeLuna::HorsLuna
    }
}

/// Le verrou d'Amazon (Luna) : une seule opération à la fois (lecture des offres OU ouverture de la connexion), pris
/// par `compare_exchange`, rendu à la fin de la garde (même sur une erreur ou une panique).
pub struct VerrouLuna(&'static std::sync::atomic::AtomicBool);

impl VerrouLuna {
    /// Prend le verrou ; `None` s'il est déjà pris.
    pub fn prendre(drapeau: &'static std::sync::atomic::AtomicBool) -> Option<VerrouLuna> {
        use std::sync::atomic::Ordering;
        drapeau.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).ok().map(|_| VerrouLuna(drapeau))
    }
}

impl Drop for VerrouLuna {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Le fichier de la dernière liste lue d'un profil.
pub fn fichier_luna(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("luna.json")
}

/// La dernière liste lue pour CE profil (jamais celle d'un autre : elle est rangée sous son dossier). Relue avec les
/// mêmes règles qu'à la remise (une image, un lien ou une date d'une forme non permise sont oubliés). `None` : pas
/// encore lue, ou illisible.
pub fn lire_luna(dossier_profil: &Path) -> Option<ListeLuna> {
    let mut l: ListeLuna = serde_json::from_slice(&std::fs::read(fichier_luna(dossier_profil)).ok()?).ok()?;
    // Les mêmes plafonds qu'à la remise : un titre de 300 caractères au plus, 1 000 offres au plus, sans doublon.
    l.offres.retain(|o| {
        let t = o.titre.trim();
        !t.is_empty() && t.chars().count() <= 300 && BOUTIQUES_LUNA.contains(&o.boutique.as_str()) && ETATS_LUNA.contains(&o.etat.as_str())
    });
    for o in &mut l.offres {
        o.titre = o.titre.trim().to_string();
        o.image = o.image.take().filter(|i| crate::boutiques::image_luna_permise(i));
        o.lien = o.lien.take().and_then(|x| lien_luna(&x));
        o.date_limite = o.date_limite.take().and_then(|x| date_luna(&x));
        // Lot LU2a : la boutique supposée est RECALCULÉE depuis l'adresse (jamais crue du fichier) ; la boutique
        // confirmée n'est gardée que si elle est l'une des quatre connues.
        o.boutique_supposee = o.lien.as_deref().and_then(crate::luna_action::boutique_supposee_luna).map(String::from);
        o.boutique_confirmee = o.boutique_confirmee.take().filter(|b| crate::luna_action::BOUTIQUES_CONFIRMEES.contains(&b.as_str()));
        if o.boutique_confirmee.as_deref() != Some("epic") {
            o.epic_non_relie = false;
        }
    }
    let mut vues = std::collections::HashSet::new();
    l.offres.retain(|o| vues.insert((o.titre.clone(), o.lien.clone())));
    l.offres.truncate(MORCEAUX_LUNA_MAX * OFFRES_PAR_MORCEAU_LUNA);
    Some(l)
}

/// Écrit la liste d'un profil par un fichier provisoire renommé ensuite (une coupure en pleine écriture ne laisse
/// jamais un fichier à moitié écrit).
pub fn ecrire_luna(dossier_profil: &Path, l: &ListeLuna) -> Resultat<()> {
    ecrire_json_atomique(&fichier_luna(dossier_profil), l)
}

/// Écrit un JSON par un fichier provisoire (`<nom>.provisoire`), posé sur le disque puis renommé.
pub(crate) fn ecrire_json_atomique<T: Serialize>(f: &Path, valeur: &T) -> Resultat<()> {
    let dossier = f.parent().ok_or_else(|| Erreur::Disque("Dossier du profil introuvable.".into()))?;
    std::fs::create_dir_all(dossier)?;
    let nom = f.file_name().and_then(|n| n.to_str()).ok_or_else(|| Erreur::Disque("Nom de fichier invalide.".into()))?;
    let provisoire = dossier.join(format!("{nom}.provisoire"));
    let octets = serde_json::to_vec_pretty(valeur).map_err(|_| Erreur::Disque("Fichier impossible à écrire.".into()))?;
    {
        // Écrit ET posé sur le disque avant le renommage (une coupure de courant ne laisse jamais un fichier vide).
        use std::io::Write;
        let mut fichier = std::fs::File::create(&provisoire)?;
        fichier.write_all(&octets)?;
        fichier.sync_all()?;
    }
    if let Err(e) = std::fs::rename(&provisoire, &f) {
        let _ = std::fs::remove_file(&provisoire);
        return Err(e.into());
    }
    Ok(())
}

// ───── Le relevé de diagnostic des pastilles (0.273.1) : `<profil>/gratuits/luna-releve.json`, jamais journalisé ─────

/// Le plus grand nombre de cartes d'un relevé.
pub const RELEVE_LUNA_CARTES_MAX: usize = 12;
/// Le plus grand nombre d'éléments relevés par carte (et de jetons, de data-*).
pub const RELEVE_LUNA_ELEMENTS_MAX: usize = 8;
/// La plus grande longueur d'un champ du relevé (en caractères).
pub const RELEVE_LUNA_CHAMP_MAX: usize = 80;

/// Un élément de la carte qui pourrait porter la pastille de boutique (image, svg, fond CSS, aria-label).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ElementPastilleLuna {
    pub balise: String,
    /// Le nom du FICHIER de l'image (dernier segment du chemin, sans requête).
    pub fichier: String,
    pub alt: String,
    pub aria_label: String,
    pub title: String,
    /// Le `<title>` d'un svg.
    pub svg_titre: String,
    /// Classes (`.nom`) et `data-*` (`nom=valeur`), 8 au plus.
    pub jetons: Vec<String>,
    /// La taille rendue, arrondie (`LxH`).
    pub taille: String,
}

/// Le relevé d'une carte.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ReleveCarteLuna {
    pub titre: String,
    /// La boutique trouvée par le script.
    pub boutique: String,
    /// Le chemin du lien de la carte (sans requête).
    pub lien: String,
    /// `button`, ou le chemin du lien de l'action.
    pub action: String,
    /// Les `data-*` de la carte elle-même.
    pub data: Vec<String>,
    pub elements: Vec<ElementPastilleLuna>,
}

/// Le fichier écrit pour le diagnostic.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ReleveLuna {
    pub lu_le: u64,
    pub cartes: Vec<ReleveCarteLuna>,
}

/// Un champ du relevé : un texte, coupé à `RELEVE_LUNA_CHAMP_MAX` caractères, sans caractère de contrôle.
fn champ_releve(v: &Value) -> Option<String> {
    Some(v.as_str()?.chars().filter(|c| !c.is_control()).take(RELEVE_LUNA_CHAMP_MAX).collect())
}

/// Une liste de champs (8 au plus ; les suivants sont oubliés).
fn champs_releve(v: &Value) -> Option<Vec<String>> {
    v.as_array()?.iter().take(RELEVE_LUNA_ELEMENTS_MAX).map(champ_releve).collect()
}

/// Le relevé remis (base64url d'un JSON) : 12 cartes au plus, 8 éléments par carte, des champs de 80 caractères au
/// plus. Une forme inattendue : relevé vide (la lecture des offres n'en souffre jamais).
fn lire_releve_luna(fragment: &str) -> Vec<ReleveCarteLuna> {
    let lu = || -> Option<Vec<ReleveCarteLuna>> {
        let v: Value = serde_json::from_slice(&crate::boutiques::base64url(fragment)?).ok()?;
        v.as_array()?
            .iter()
            .take(RELEVE_LUNA_CARTES_MAX)
            .map(|c| {
                let c = c.as_array().filter(|c| c.len() == 6)?;
                let elements = c[5]
                    .as_array()?
                    .iter()
                    .take(RELEVE_LUNA_ELEMENTS_MAX)
                    .map(|e| {
                        let e = e.as_array().filter(|e| e.len() == 8)?;
                        Some(ElementPastilleLuna {
                            balise: champ_releve(&e[0])?,
                            fichier: champ_releve(&e[1])?,
                            alt: champ_releve(&e[2])?,
                            aria_label: champ_releve(&e[3])?,
                            title: champ_releve(&e[4])?,
                            svg_titre: champ_releve(&e[5])?,
                            jetons: champs_releve(&e[6])?,
                            taille: champ_releve(&e[7])?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(ReleveCarteLuna {
                    titre: champ_releve(&c[0])?,
                    boutique: champ_releve(&c[1])?,
                    lien: champ_releve(&c[2])?,
                    action: champ_releve(&c[3])?,
                    data: champs_releve(&c[4])?,
                    elements,
                })
            })
            .collect()
    };
    lu().unwrap_or_default()
}

/// Le fichier du relevé d'un profil (diagnostic seulement : jamais montré dans l'interface).
pub fn fichier_releve_luna(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("gratuits").join("luna-releve.json")
}

/// Écrit le relevé (atomique, remplacé à chaque lecture) et rend la ligne du JOURNAL, qui ne dit que le nombre de
/// cartes : jamais un champ du relevé.
pub fn noter_releve_luna(dossier_profil: &Path, profil: &str, lu_le: u64, cartes: Vec<ReleveCarteLuna>) -> String {
    let n = cartes.len();
    match ecrire_json_atomique(&fichier_releve_luna(dossier_profil), &ReleveLuna { lu_le, cartes }) {
        Ok(()) => format!("offres Luna (profil {profil}) : relevé des pastilles écrit ({n} carte(s))"),
        Err(_) => format!("offres Luna (profil {profil}) : relevé des pastilles impossible à écrire ({n} carte(s))"),
    }
}

/// Le bilan d'une liste pour le journal : des nombres par état, jamais un titre.
pub fn bilan_luna(offres: &[OffreLuna]) -> String {
    ETATS_LUNA.iter().map(|e| format!("{e} {}", offres.iter().filter(|o| o.etat == *e).count())).collect::<Vec<_>>().join(", ")
}

/// Les fenêtres que la page d'une boutique ouvre elle-même dans une fenêtre de CONNEXION (connexion par Google, Apple,
/// Steam, Xbox… : une petite fenêtre à part) : permises seulement vers un site d'identité, avec le même navigateur
/// que la fenêtre de la boutique (sa connexion y reste). Sans elles, le bouton « Google » de la page d'Epic ne faisait
/// rien (Seb, 18/11).
pub fn fenetre_de_connexion<R: tauri::Runtime>(url: tauri::Url, _f: tauri::webview::NewWindowFeatures) -> tauri::webview::NewWindowResponse<R> {
    if site_d_identite(&url) {
        tauri::webview::NewWindowResponse::Allow
    } else {
        tauri::webview::NewWindowResponse::Deny
    }
}

/// Les fenêtres INVISIBLES d'automatisation (obtenir, récupérer, PS Plus) : aucune fenêtre nouvelle, jamais.
pub fn fenetre_d_automatisation<R: tauri::Runtime>(_url: tauri::Url, _f: tauri::webview::NewWindowFeatures) -> tauri::webview::NewWindowResponse<R> {
    tauri::webview::NewWindowResponse::Deny
}

/// Le dossier du navigateur d'un profil pour les boutiques (sa connexion Epic y reste).
pub fn dossier_navigateur(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("navigateur")
}

/// Les jeux offerts déjà obtenus (ou déjà possédés) par un profil : `gratuits.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Obtenus {
    pub jeux: Vec<(String, String, String)>, // (boutique, slug, date)
    #[serde(default)]
    pub derniere_verification: String,
    /// 2 depuis la 0.214.5 : les « obtenus » Epic sont prouvés par la page du jeu rechargée.
    #[serde(default)]
    pub version: u32,
}

/// La publication de la 0.214.4 (horodatage du commit) : ses « obtenus » Epic venaient d'une confirmation FAUSSE (Mark
/// of the Deep, 20/11 : « à toi » alors qu'Epic proposait encore « Obtenir »).
const PUBLICATION_0_214_4: u64 = 1_795_188_192;

/// Retire les « obtenus » Epic sans preuve (notés depuis la 0.214.4, avant la version 2 du fichier) : le jeu redevient
/// « à obtenir », et un nouvel essai le prouve. Rien d'autre n'est touché.
pub fn sans_obtenus_douteux(mut o: Obtenus) -> Obtenus {
    if o.version < 2 {
        o.jeux.retain(|(b, _, date)| b != "epic" || date.parse::<u64>().map_or(true, |d| d < PUBLICATION_0_214_4));
    }
    o
}

pub fn lire_obtenus(dossier_profil: &Path) -> Obtenus {
    sans_obtenus_douteux(std::fs::read(dossier_profil.join("gratuits.json")).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default())
}

pub fn ecrire_obtenus(dossier_profil: &Path, o: &Obtenus) -> Resultat<()> {
    std::fs::create_dir_all(dossier_profil)?;
    let o = Obtenus { version: 2, ..o.clone() };
    std::fs::write(dossier_profil.join("gratuits.json"), serde_json::to_vec_pretty(&o).unwrap_or_default())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn une_fenetre_de_connexion_n_ouvre_que_les_sites_d_identite_en_https() {
        let ok = |u: &str| site_d_identite(&tauri::Url::parse(u).unwrap());
        for u in [
            "https://accounts.google.com/o/oauth2/auth?x=1",
            "https://appleid.apple.com/auth/authorize",
            "https://login.live.com/oauth20_authorize.srf",
            "https://login.microsoftonline.com/common",
            "https://steamcommunity.com/openid/login",
            "https://www.epicgames.com/id/login",
            "https://my.account.sony.com/",
            "https://www.playstation.com/",
            "https://login.gog.com/auth",
            "https://www.facebook.com/dialog/oauth",
            "https://login.xbox.com/",
            "https://accounts.nintendo.com/",
            "https://login.disney.com/",
            "https://lego.com/",
            "https://identity.lego.com/",
            "https://www.amazon.com/ap/signin",
            "https://www.amazon.fr/ap/signin",
            "https://www.amazon.co.uk/ap/signin",
        ] {
            assert!(ok(u), "{u}");
        }
        for u in [
            "http://accounts.google.com/",
            "https://google.com/",
            "https://evil-epicgames.com/",
            "https://epicgames.com.evil.net/",
            "https://amazon.evil.com/",
            "https://www.amazon.fr.evil.net/",
            "https://exemple.com/",
            "https://store.steampowered.com.evil/",
            "http://store.steampowered.com/login/",
            "https://steampowered.com/",
            "https://api.steampowered.com/",
            "https://evil.store.steampowered.com/",
            "https://evilsteampowered.com/",
        ] {
            assert!(!ok(u), "{u}");
        }
    }

    #[test]
    fn la_connexion_steam_ouvre_la_boutique_et_ses_pages_d_identite_seulement() {
        let ok = |u: &str| site_d_identite(&tauri::Url::parse(u).unwrap());
        assert!(ok(CONNEXION_STEAM));
        for u in ["https://store.steampowered.com/explore/", "https://login.steampowered.com/jwt/finalizelogin", "https://help.steampowered.com/fr/wizard/HelpWithLogin", "https://steamcommunity.com/login/home/"] {
            assert!(ok(u), "{u}");
        }
    }

    #[test]
    fn la_fenetre_steam_ne_navigue_que_vers_les_pages_de_connexion_de_steam() {
        let ok = |u: &str| navigation_steam(&tauri::Url::parse(u).unwrap());
        assert!(ok(CONNEXION_STEAM));
        for u in [
            "https://store.steampowered.com/explore/",
            "https://STORE.steampowered.com/login/",
            "https://login.steampowered.com/jwt/finalizelogin",
            "https://help.steampowered.com/fr/wizard/HelpWithLoginInfo",
            "https://steamcommunity.com/login/home/",
        ] {
            assert!(ok(u), "{u}");
        }
        for u in [
            "http://store.steampowered.com/login/",
            "https://store.steampowered.com.evil.example/",
            "https://evil.store.steampowered.com/",
            "https://steampowered.com/",
            "https://api.steampowered.com/",
            "https://checkout.steampowered.com/",
            "https://www.valvesoftware.com/fr/privacy-policy",
            "https://store.steampowered.com:8443/",
            "https://seb@store.steampowered.com/",
            "https://accounts.google.com/",
            "file:///C:/Windows/",
        ] {
            assert!(!ok(u), "{u}");
        }
    }

    #[test]
    fn seule_la_boutique_steam_est_crue_quand_elle_dit_connecte() {
        let ok = |u: &str| page_de_la_boutique_steam(&tauri::Url::parse(u).unwrap());
        assert!(ok("https://store.steampowered.com/explore/"));
        assert!(ok(CONNEXION_STEAM));
        for u in ["https://steamcommunity.com/", "https://help.steampowered.com/", "http://store.steampowered.com/", "https://store.steampowered.com.evil.example/", "https://store.steampowered.com:444/"] {
            assert!(!ok(u), "{u}");
        }
    }

    #[test]
    fn un_steamid_valide_a_17_chiffres_d_un_compte_individuel() {
        assert!(steamid_valide("76561197960287930"));
        assert!(steamid_valide("76561198000000000"));
        for s in ["", "7656119796028793", "765611979602879301", "7656119796028793x", "76561197960265727", "12345678901234567", " 76561197960287930", "-6561197960287930"] {
            assert!(!steamid_valide(s), "{s:?}");
        }
    }

    #[test]
    fn le_titre_du_script_steam_se_lit_et_se_reverifie() {
        assert_eq!(lire_titre_steam(r#"FROGTEND:STEAM:{"connecte":true,"steamid":"76561197960287930"}"#), Some(ConnexionSteam::Connecte("76561197960287930".into())));
        assert_eq!(lire_titre_steam(r#"FROGTEND:STEAM:{"connecte":false}"#), Some(ConnexionSteam::PasConnecte));
        // Un steamid douteux, un titre d'une autre page ou d'un autre script : rien.
        assert_eq!(lire_titre_steam(r#"FROGTEND:STEAM:{"connecte":true,"steamid":"123"}"#), None);
        assert_eq!(lire_titre_steam(r#"FROGTEND:STEAM:{"connecte":true}"#), None);
        assert_eq!(lire_titre_steam("FROGTEND:STEAM:{pas du json"), None);
        assert_eq!(lire_titre_steam("FROGTEND:CONNECTE"), None);
        assert_eq!(lire_titre_steam("Bienvenue sur Steam"), None);
    }

    #[test]
    fn le_script_steam_ne_lit_ni_jeton_ni_cookie() {
        assert!(!SCRIPT_STEAM.contains("getAttribute('data-store_user_config"));
        assert!(!SCRIPT_STEAM.contains("document.cookie"));
        assert!(SCRIPT_STEAM.contains("data-userinfo"));
    }

    #[test]
    fn chaque_etape_steam_donne_le_bon_message() {
        use crate::boutiques::{EtapeSteam as E, MOTIF_LISTE_STEAM_REFUSEE, MOTIF_RECONNECTER};
        use crate::erreurs::Erreur;
        let reco = Erreur::Refus(MOTIF_RECONNECTER.into());
        // « Reconnecte-toi » seulement quand la connexion est vraiment perdue.
        assert_eq!(erreur_sans_jeton_steam(E::Deconnecte), reco);
        assert_eq!(erreur_sans_jeton_steam(E::CookieAbsent), reco);
        assert_eq!(erreur_sans_jeton_steam(E::JetonExpire), reco);
        assert_eq!(erreur_sans_jeton_steam(E::CookieFormeInattendue), Erreur::Serveur(MOTIF_PAGE_STEAM_CHANGEE.into()));
        assert_eq!(erreur_sans_jeton_steam(E::SansConfiguration), Erreur::Serveur(MOTIF_STEAM_INHABITUEL.into()));
        assert_eq!(erreur_sans_jeton_steam(E::ListeRefusee), Erreur::Refus(MOTIF_LISTE_STEAM_REFUSEE.into()));
        assert!(matches!(erreur_sans_jeton_steam(E::PagePasChargee), Erreur::Reseau(_)));
        assert!(matches!(erreur_sans_jeton_steam(E::ListeIndisponible), Erreur::Reseau(_)));
        assert!(matches!(erreur_sans_jeton_steam(E::CookiesIllisibles), Erreur::Disque(_)));
        assert!(matches!(erreur_sans_jeton_steam(E::JetonAutreCompte), Erreur::Refus(m) if m.contains("n'est pas celui connecté")));
        assert_eq!(erreur_sans_jeton_steam(E::HorlogeDecalee), Erreur::Refus(MOTIF_HORLOGE_DECALEE.into()));
        assert!(!MOTIF_HORLOGE_DECALEE.contains("reconnecte") && MOTIF_HORLOGE_DECALEE.contains("horloge"));
        // Seules ces trois étapes disent « reconnecte-toi » (et déclenchent le drapeau `reconnecter` de l'interface).
        for e in E::TOUTES {
            let reconnecter = crate::boutiques::connexion_a_refaire(&erreur_sans_jeton_steam(e));
            assert_eq!(reconnecter, matches!(e, E::Deconnecte | E::CookieAbsent | E::JetonExpire), "{e:?}");
        }
        // Aucun message rendu ne contient un steamid, une adresse ni un jeton.
        for e in E::TOUTES {
            let m = format!("{:?}", erreur_sans_jeton_steam(e));
            assert!(!m.contains("7656119") && !m.contains("http") && !m.contains("access_token") && !m.contains("eyJ"), "{m}");
        }
        // La liste refusée avec un jeton valable ne dit JAMAIS « reconnecte-toi » (ni l'interface ne le croit).
        assert!(!MOTIF_LISTE_STEAM_REFUSEE.contains("reconnecte"));
        assert_ne!(erreur_sans_jeton_steam(E::ListeRefusee), reco);
        // Chaque étape a un code sûr et distinct (le seul texte écrit au journal).
        let codes: Vec<&str> = E::TOUTES.iter().map(|e| e.code()).collect();
        for c in &codes {
            assert!(!c.is_empty() && c.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'), "{c}");
        }
        let mut uniques = codes.clone();
        uniques.sort();
        uniques.dedup();
        assert_eq!(uniques.len(), codes.len());
        assert_eq!(
            codes,
            [
                "page-pas-chargee",
                "deconnecte",
                "sans-configuration",
                "cookies-illisibles",
                "cookie-absent",
                "cookie-forme-inattendue",
                "jeton-autre-compte",
                "jeton-expire",
                "horloge-decalee",
                "liste-refusee",
                "liste-indisponible"
            ]
        );
    }

    #[test]
    fn la_remise_de_la_page_steam_ne_dit_qu_un_etat_ferme() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        assert_eq!(lire_remise_steam(&u("https://frogtend.invalid/steam-etat#connecte")), Some(EtatPageSteam::Connecte));
        assert_eq!(lire_remise_steam(&u("https://frogtend.invalid/steam-etat#deconnecte")), Some(EtatPageSteam::Deconnecte));
        assert_eq!(lire_remise_steam(&u("https://frogtend.invalid/steam-etat#sans-configuration")), Some(EtatPageSteam::SansConfiguration));
        // Toute autre remise vers frogtend.invalid (ancien jeton, texte, rien) : interceptée, sans rien garder.
        for autre in [
            "https://frogtend.invalid/steam-jeton#aaa.bbb.ccc",
            "https://frogtend.invalid/steam-absent#connecte-statut-200-pas-json",
            "https://frogtend.invalid/steam-etat#<script>",
            "https://frogtend.invalid/steam-etat#Connecte",
            "https://frogtend.invalid/steam-etat",
            "https://frogtend.invalid/autre#connecte",
        ] {
            assert_eq!(lire_remise_steam(&u(autre)), Some(EtatPageSteam::SansConfiguration), "{autre}");
        }
        // Une autre adresse : navigation ordinaire (jamais prise pour une remise).
        assert_eq!(lire_remise_steam(&u("https://store.steampowered.com/steam-etat#connecte")), None);
        assert_eq!(lire_remise_steam(&u("http://frogtend.invalid/steam-etat#connecte")), None);
        assert_eq!(lire_remise_steam(&u("https://frogtend.invalid.evil.com/steam-etat#connecte")), None);
    }

    #[test]
    fn le_script_de_la_boutique_steam_ne_remet_que_l_etat_du_compte() {
        let s = SCRIPT_STEAM_JETON;
        assert!(s.contains("location.replace") && s.contains("'steam-etat'") && s.contains("data-userinfo"));
        for interdit in ["fetch", "ajaxgetasyncconfig", "document.cookie", "document.title", "webapi_token", "store_user_config", "XMLHttpRequest", "steam-jeton#", "steam-absent"] {
            assert!(!s.contains(interdit), "{interdit}");
        }
    }

    #[test]
    fn un_jeton_a_la_forme_d_un_jwt_ou_il_est_refuse() {
        assert!(forme_de_jwt("eyJhbGciOiJFZERTQSJ9.eyJzdWIiOiI3NjU2MTE5Nzk2MDI4NzkzMCJ9.c2lnbmF0dXJl"));
        for douteux in ["", "abc", "a.b", "a.b.c.d", "a..c", "a.b.c d", "a.b.<script>", "a".repeat(9000).as_str()] {
            assert!(!forme_de_jwt(douteux), "{douteux:.20}");
        }
    }

    #[test]
    fn seuls_les_jeux_gratuits_en_ce_moment_sont_retenus() {
        let v = json!({"data": {"Catalog": {"searchStore": {"elements": [
            {"title": "System Shock 2", "price": {"totalPrice": {"discountPrice": 0}},
             "promotions": {"promotionalOffers": [{"promotionalOffers": [{"startDate": "2026-10-01T15:00:00.000Z", "endDate": "2026-10-08T15:00:00.000Z"}]}]},
             "namespace": "02d659f31e1c43a78c43fd9fd9edc089",
             "catalogNs": {"mappings": [{"pageSlug": "system-shock-2-25th-anniversary-remaster-cb94d9"}]},
             "keyImages": [{"type": "Thumbnail", "url": "a"}, {"type": "OfferImageTall", "url": "b"}]},
            {"title": "Payant", "price": {"totalPrice": {"discountPrice": 1999}}},
            {"title": "À venir", "price": {"totalPrice": {"discountPrice": 0}},
             "promotions": {"promotionalOffers": [], "upcomingPromotionalOffers": [{}]}},
            {"title": "Slug douteux", "price": {"totalPrice": {"discountPrice": 0}},
             "promotions": {"promotionalOffers": [{"promotionalOffers": [{"startDate": "2026-10-01T15:00:00.000Z", "endDate": "2026-10-08T15:00:00.000Z"}]}]},
             "catalogNs": {"mappings": [{"pageSlug": "../../evil"}]}}
        ]}}}});
        let l = lire_offerts_epic(&v, "2026-10-02T03:00:00.000Z");
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].slug, "system-shock-2-25th-anniversary-remaster-cb94d9");
        assert_eq!(l[0].image.as_deref(), Some("b"));
        assert_eq!(l[0].namespace, "02d659f31e1c43a78c43fd9fd9edc089", "l'espace de noms, pour reconnaître un jeu déjà possédé");
        assert!(lire_offerts_epic(&v, "2026-10-09T00:00:00.000Z").is_empty(), "offre terminée");
    }

    #[test]
    fn obtenu_seulement_avec_la_preuve_d_epic() {
        assert_eq!(apres_controle(Some(Obtention::Deja)), Obtention::Obtenu);
        assert!(matches!(apres_controle(None), Obtention::Erreur(_)));
        assert!(matches!(apres_controle(Some(Obtention::Obtenu)), Obtention::Erreur(_)), "un nouvel OBTENU n'est pas une preuve");
        assert_eq!(apres_controle(Some(Obtention::Erreur("x".into()))), Obtention::Erreur("x".into()));
        assert!(script_epic_controle().starts_with("window.__frogtendMode = 'controle';"));
    }

    #[test]
    fn les_obtenus_epic_de_la_0_214_4_sont_retires() {
        let o = Obtenus {
            jeux: vec![
                ("epic".into(), "mark-of-the-deep-f7dc08".into(), "1795188632".into()),
                ("epic".into(), "ancien".into(), "1795000000".into()),
                ("gog".into(), "recent".into(), "1795188632".into()),
            ],
            ..Default::default()
        };
        let l = sans_obtenus_douteux(o.clone());
        assert_eq!(l.jeux.iter().map(|j| j.1.as_str()).collect::<Vec<_>>(), vec!["ancien", "recent"]);
        // Version 2 (écrite depuis la 0.214.5) : rien n'est retiré.
        assert_eq!(sans_obtenus_douteux(Obtenus { version: 2, ..o.clone() }).jeux.len(), 3);
        let d = std::env::temp_dir().join(format!("frogtend-obtenus-{}", std::process::id()));
        ecrire_obtenus(&d, &l).unwrap();
        assert_eq!(lire_obtenus(&d).version, 2);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn la_verification_epic_ne_retient_que_connecte_ou_connexion() {
        assert_eq!(compte_epic_vu(&Obtention::Connecte), Some(true));
        assert_eq!(compte_epic_vu(&Obtention::Connexion), Some(false));
        assert_eq!(compte_epic_vu(&Obtention::Captcha), None);
        assert_eq!(compte_epic_vu(&Obtention::Erreur("x".into())), None);
        assert!(script_epic_verification().starts_with("window.__frogtendMode = 'verification';"));
    }

    #[test]
    fn le_titre_de_la_page_dit_le_resultat() {
        assert_eq!(lire_titre("FROGTEND:OBTENU"), Some(Obtention::Obtenu));
        assert_eq!(lire_titre("FROGTEND:CAPTCHA"), Some(Obtention::Captcha));
        assert_eq!(lire_titre("FROGTEND:ERREUR:délai dépassé"), Some(Obtention::Erreur("délai dépassé".into())));
        assert_eq!(lire_titre("Epic Games Store"), None);
        assert!(SCRIPT_EPIC.contains("purchase-cta-button") && SCRIPT_EPIC.contains("FROGTEND:"));
        // Nouvelle boutique (18/11) : DEJA, CONNECTE, et l'étape de l'erreur avec les boutons vus.
        assert_eq!(lire_titre("FROGTEND:DEJA"), Some(Obtention::Deja));
        assert_eq!(lire_titre("FROGTEND:CONNEXION"), Some(Obtention::Connexion));
        assert_eq!(lire_titre("FROGTEND:CONNECTE"), Some(Obtention::Connecte));
        assert_eq!(
            lire_titre("FROGTEND:ERREUR:pas de bouton d'achat | wishlist ; share"),
            Some(Obtention::Erreur("pas de bouton d'achat | wishlist ; share".into()))
        );
        assert_eq!(serde_json::to_value(Obtention::Connecte).unwrap(), json!({"etat": "connecte"}));
        assert_eq!(serde_json::to_value(Obtention::Erreur("pas de commande | x".into())).unwrap(), json!({"etat": "erreur", "motif": "pas de commande | x"}));
        // Le mode connexion ne clique sur rien : il est posé AVANT le script.
        assert!(script_epic_connexion().starts_with("window.__frogtendMode = 'connexion';") && script_epic_connexion().ends_with(SCRIPT_EPIC));
    }

    #[test]
    fn le_script_epic_ne_clique_que_par_sa_garde() {
        // Tous les clics passent par `cliquer`, qui refuse un bouton payant ; seule exception, la case du contrat.
        let s = SCRIPT_EPIC.replace("\r\n", "\n");
        assert_eq!(s.matches(".click()").count(), 2, "e.click() dans `cliquer`, c.click() pour la case du contrat");
        assert!(s.contains("if (payant(texte(e))) throw") && s.contains("c.click();"));
    }

    #[test]
    fn le_bilan_ps_plus_se_lit_dans_le_titre() {
        assert_eq!(lire_titre_psplus("FROGTEND:PSPLUS:2:3:7"), Some(RecoltePsPlus::Faite { ajoutes: 2, deja: 3, vus: 7 }));
        assert_eq!(lire_titre_psplus("FROGTEND:CONNEXION"), Some(RecoltePsPlus::Connexion));
        assert_eq!(lire_titre_psplus("FROGTEND:ERREUR:délai dépassé"), Some(RecoltePsPlus::Erreur { motif: "délai dépassé".into() }));
        assert_eq!(lire_titre_psplus("FROGTEND:PSPLUS:x"), Some(RecoltePsPlus::Erreur { motif: "PSPLUS:x".into() }));
        assert_eq!(lire_titre_psplus("PlayStation Store"), None);
    }

    #[test]
    fn le_script_ps_plus_ne_peut_rien_acheter() {
        // Un seul clic dans tout le script, sur « Ajouter à la bibliothèque », et seulement sur le Store officiel.
        assert!(SCRIPT_PSPLUS.contains("location.hostname !== 'store.playstation.com'"));
        assert_eq!(SCRIPT_PSPLUS.matches(".click()").count(), 1);
        assert!(SCRIPT_PSPLUS.replace("\r\n", "\n").contains("if (bouton && estAjout(bouton)) {\n        bouton.click();"));
        assert!(PAGE_PSPLUS.starts_with("https://store.playstation.com/"));
    }

    #[test]
    fn le_bilan_gog_ou_prime_se_lit_dans_le_titre() {
        let r = lire_titre_recolte(r#"FROGTEND:{"etat":"faite","obtenus":["Beyond Good & Evil"],"deja":0}"#).unwrap();
        assert_eq!((r.etat.as_str(), r.obtenus.len(), r.a_finir), ("faite", 1, 0));
        assert_eq!(lire_titre_recolte(r#"FROGTEND:{"etat":"connexion"}"#).unwrap().etat, "connexion");
        assert_eq!(lire_titre_recolte("FROGTEND:pas du json").unwrap().etat, "erreur");
        assert_eq!(lire_titre_recolte("GOG.com"), None);
        // Les scripts n'agissent que sur la page officielle, et GOG passe par l'adresse officielle de récupération.
        assert!(SCRIPT_GOG.contains("location.hostname !== 'www.gog.com'") && SCRIPT_GOG.contains("'/giveaway/claim'"));
        // Lot LU1 : plus de script Prime périmé ; Amazon passe par Luna (`SCRIPT_LUNA`).
        assert!(boutique_offerte("gog").is_some() && boutique_offerte("prime").is_none() && boutique_offerte("epic").is_none());
    }

    /// Encode en base64url sans remplissage (comme `gog-jeux.js`).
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

    fn morceau(k: usize, n: usize, jeux: serde_json::Value) -> tauri::Url {
        tauri::Url::parse(&format!("https://frogtend.invalid/gog-jeux#{k}/{n}/{}", b64(jeux.to_string().as_bytes()))).unwrap()
    }

    #[test]
    fn la_remise_de_gog_est_lue_strictement() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-compte#48628349957132247")), Some(RemiseGog::Compte("48628349957132247".into())));
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-compte#abc")), Some(RemiseGog::Absent("compte-de-forme-inattendue".into())));
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-compte")), Some(RemiseGog::Absent("compte-de-forme-inattendue".into())));
        // Un morceau juste : titres accentués gardés (UTF-8), espaces retirés.
        let m = lire_remise_gog(&morceau(0, 2, json!([["1207658924", " Unreal Tournament™ ", "//images-1.gog-statics.com/abc"], ["2", "Été", ""]])));
        assert_eq!(
            m,
            Some(RemiseGog::Morceau {
                k: 0,
                n: 2,
                jeux: vec![
                    JeuGogLu { id: "1207658924".into(), titre: "Unreal Tournament™".into(), image: "//images-1.gog-statics.com/abc".into() },
                    JeuGogLu { id: "2".into(), titre: "Été".into(), image: String::new() }
                ]
            })
        );
        // Une forme inattendue : tout le morceau est refusé (jamais une liste devinée).
        let refuse = Some(RemiseGog::Absent("morceau-de-forme-inattendue".into()));
        assert_eq!(lire_remise_gog(&morceau(0, 1, json!([["12a", "Jeu", ""]]))), refuse, "id non numérique");
        assert_eq!(lire_remise_gog(&morceau(0, 1, json!([[12, "Jeu", ""]]))), refuse, "id qui n'est pas un texte");
        assert_eq!(lire_remise_gog(&morceau(0, 1, json!([["12", "  ", ""]]))), refuse, "titre vide");
        assert_eq!(lire_remise_gog(&morceau(0, 1, json!([["12", "Jeu"]]))), refuse, "champ manquant");
        assert_eq!(lire_remise_gog(&morceau(0, 1, json!({"jeux": []}))), refuse, "pas une liste");
        assert_eq!(lire_remise_gog(&morceau(1, 1, json!([]))), refuse, "k >= n");
        assert_eq!(lire_remise_gog(&morceau(0, 0, json!([]))), refuse, "n = 0");
        assert_eq!(lire_remise_gog(&morceau(0, MORCEAUX_GOG_MAX + 1, json!([]))), refuse, "trop de morceaux");
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-jeux#0/1/%%%")), refuse, "pas du base64");
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-jeux#x/1/W10")), refuse);
        // Les étapes d'échec : seulement des caractères sûrs.
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-absent#deconnecte")), Some(RemiseGog::Absent("deconnecte".into())));
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-absent#<script>")), Some(RemiseGog::Absent("3Cscript3E".into())));
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-absent")), Some(RemiseGog::Absent("sans-detail".into())));
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-progres#15")), Some(RemiseGog::Progres(15)));
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid/gog-progres#x")), Some(RemiseGog::Progres(0)));
        // Pas une remise : navigation ordinaire.
        assert_eq!(lire_remise_gog(&u("https://www.gog.com/gog-compte#123")), None);
        assert_eq!(lire_remise_gog(&u("http://frogtend.invalid/gog-compte#123")), None);
        assert_eq!(lire_remise_gog(&u("https://frogtend.invalid:8443/gog-compte#123")), None);
        // Le numéro du compte ne s'écrit jamais (journal, message d'un test).
        assert_eq!(format!("{:?}", RemiseGog::Compte("48628349957132247".into())), "Compte(<caché>)");
        assert!(!format!("{:?}", lire_remise_gog(&morceau(0, 1, json!([["5", "Secret de titre", ""]])))).contains("Secret"));
    }

    #[test]
    fn le_compte_gog_peut_porter_son_numero_galaxy() {
        let u = |s: &str| lire_remise_gog(&tauri::Url::parse(s).unwrap());
        assert_eq!(u("https://frogtend.invalid/gog-compte#123-48628349957132247"), Some(RemiseGog::Compte("123-48628349957132247".into())));
        assert_eq!(u("https://frogtend.invalid/gog-compte#123-"), Some(RemiseGog::Absent("compte-de-forme-inattendue".into())));
        assert_eq!(u("https://frogtend.invalid/gog-compte#1-2-3"), Some(RemiseGog::Absent("compte-de-forme-inattendue".into())));
        assert_eq!(separer_compte_gog("123-456"), ("123".to_string(), "456".to_string()));
        assert_eq!(separer_compte_gog("123"), ("123".to_string(), "123".to_string()));
    }

    #[test]
    fn la_liste_gog_est_recue_en_entier_et_dans_l_ordre() {
        let jeu = |id: &str| JeuGogLu { id: id.into(), titre: format!("Jeu {id}"), image: String::new() };
        let m = |k, n, ids: &[&str]| RemiseGog::Morceau { k, n, jeux: ids.iter().map(|i| jeu(i)).collect() };
        // Le compte, puis les morceaux demandés un à un ; un jeu en double (visible ET caché) n'est gardé qu'une fois.
        let mut r = ReceptionGog::default();
        assert_eq!(r.recevoir(RemiseGog::Compte("42".into())), SuiteGog::Demander(0));
        assert_eq!(r.recevoir(m(0, 3, &["1", "2"])), SuiteGog::Demander(1));
        assert_eq!(r.recevoir(m(1, 3, &["3", "2"])), SuiteGog::Demander(2));
        assert_eq!(r.recevoir(m(2, 3, &["4"])), SuiteGog::Fini("42".into(), vec![jeu("1"), jeu("2"), jeu("3"), jeu("4")]));
        // Le bilan (0.217.1) : gardé pour le journal, sans rien changer à la suite ; filtré à des caractères sûrs.
        let mut r = ReceptionGog::default();
        let b = lire_remise_gog(&tauri::Url::parse("https://frogtend.invalid/gog-bilan#visibles-pages-1-gardes-88<x>").unwrap()).unwrap();
        assert_eq!(r.recevoir(b), SuiteGog::Attendre);
        assert_eq!(r.bilan().as_deref(), Some("visibles-pages-1-gardes-883Cx3E"));
        assert_eq!(r.recevoir(RemiseGog::Compte("42".into())), SuiteGog::Demander(0));
        // Un compte sans aucun jeu : un seul morceau vide.
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        assert_eq!(r.recevoir(m(0, 1, &[])), SuiteGog::Fini("42".into(), vec![]));
        // Morceau manquant ou dans le désordre, nombre de morceaux qui change, morceau avant le compte : échec.
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        r.recevoir(m(0, 3, &["1"]));
        assert_eq!(r.recevoir(m(2, 3, &["3"])), SuiteGog::Echec("morceau-dans-le-desordre".into()));
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        assert_eq!(r.recevoir(m(1, 2, &["1"])), SuiteGog::Echec("morceau-dans-le-desordre".into()));
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        r.recevoir(m(0, 3, &["1"]));
        assert_eq!(r.recevoir(m(1, 2, &["2"])), SuiteGog::Echec("nombre-de-morceaux-change".into()));
        let mut r = ReceptionGog::default();
        assert_eq!(r.recevoir(m(0, 1, &["1"])), SuiteGog::Echec("morceau-avant-le-compte".into()));
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        assert_eq!(r.recevoir(RemiseGog::Compte("43".into())), SuiteGog::Echec("autre-compte-pendant-la-lecture".into()));
        // La page rechargée avant le premier morceau : le même compte redonné, le morceau 0 redemandé, puis tout suit.
        let mut r = ReceptionGog::default();
        assert_eq!(r.recevoir(RemiseGog::Progres(5)), SuiteGog::Attendre);
        r.recevoir(RemiseGog::Compte("42".into()));
        assert_eq!(r.recevoir(RemiseGog::Progres(5)), SuiteGog::Attendre, "le script relancé avance");
        assert_eq!(r.recevoir(RemiseGog::Compte("42".into())), SuiteGog::Demander(0));
        assert_eq!(r.recevoir(m(0, 1, &["1"])), SuiteGog::Fini("42".into(), vec![jeu("1")]));
        // Rechargée APRÈS un morceau : échec clair (jamais deux listes mêlées).
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        r.recevoir(m(0, 2, &["1"]));
        assert_eq!(r.recevoir(RemiseGog::Compte("42".into())), SuiteGog::Echec("page-rechargee-pendant-la-remise".into()));
        let mut r = ReceptionGog::default();
        r.recevoir(RemiseGog::Compte("42".into()));
        r.recevoir(m(0, 2, &["1"]));
        assert_eq!(r.recevoir(RemiseGog::Progres(5)), SuiteGog::Echec("page-rechargee-pendant-la-remise".into()));
        // La page dit pourquoi elle n'a rien : remis tel quel.
        assert_eq!(ReceptionGog::default().recevoir(RemiseGog::Absent("deconnecte".into())), SuiteGog::Absent("deconnecte".into()));
    }

    #[test]
    fn une_lecture_gog_sans_liste_dit_le_bon_message() {
        use crate::erreurs::Erreur;
        assert!(erreur_sans_jeux_gog("deconnecte").is_none(), "seule la page qui dit « pas connecté » mène à « reconnecte-toi »");
        assert!(matches!(erreur_sans_jeux_gog("trop-de-demandes"), Some(Erreur::Reseau(m)) if m.contains("attendre")));
        assert!(matches!(erreur_sans_jeux_gog("erreur-reseau"), Some(Erreur::Reseau(m)) if m.contains("Internet")));
        for e in ["page-changee", "statut-500", "pas-json", "sans-detail", "compte-de-forme-inattendue"] {
            assert!(matches!(erreur_sans_jeux_gog(e), Some(Erreur::Serveur(m)) if m == MOTIF_GOG_INHABITUEL), "{e}");
        }
    }

    #[test]
    fn la_fenetre_cachee_de_gog_ne_va_que_sur_www_gog_com() {
        let ok = |s: &str| navigation_gog(&tauri::Url::parse(s).unwrap());
        assert!(ok("https://www.gog.com/en") && ok("https://www.gog.com/account/getFilteredProducts?page=1") && ok("https://WWW.GOG.COM/"));
        for piege in [
            "http://www.gog.com/en",
            "https://www.gog.com:8443/en",
            "https://www.gog.com.evil.example/",
            "https://evil.example/www.gog.com",
            "https://gog.com/",
            "https://login.gog.com/auth",
            "https://moi@www.gog.com/",
            "https://frogtend.invalid/gog-compte#1",
        ] {
            assert!(!ok(piege), "{piege}");
        }
        // Le script n'agit que sur la page officielle et ne parle qu'à la boutique elle-même.
        assert!(SCRIPT_GOG_JEUX.contains("location.hostname !== 'www.gog.com'") && SCRIPT_GOG_JEUX.contains("credentials: 'same-origin'"));
        assert!(navigation_gog(&tauri::Url::parse(PAGE_GOG).unwrap()));
    }

    // ───── Lot LU1 : les offres d'Amazon Prime sur Luna ─────

    const IMAGE_LUNA: &str = "https://m.media-amazon.com/images/I/71BlCQMmcSL._FMwebp_.jpg";

    fn morceau_luna(k: usize, n: usize, offres: serde_json::Value) -> tauri::Url {
        tauri::Url::parse(&format!("https://frogtend.invalid/luna-offres#{k}/{n}/{}", b64(offres.to_string().as_bytes()))).unwrap()
    }

    fn offre(titre: &str, etat: &str) -> OffreLuna {
        OffreLuna { titre: titre.into(), image: None, boutique: "amazon".into(), etat: etat.into(), lien: None, date_limite: None, boutique_supposee: None, boutique_confirmee: None, epic_non_relie: false }
    }

    #[test]
    fn la_remise_de_luna_est_lue_strictement() {
        let u = |s: &str| lire_remise_luna(&tauri::Url::parse(s).unwrap());
        assert_eq!(u("https://frogtend.invalid/luna-progres#12"), Some(RemiseLuna::Progres(12)));
        assert_eq!(u("https://frogtend.invalid/luna-progres#x"), Some(RemiseLuna::Progres(0)));
        assert_eq!(u("https://frogtend.invalid/luna-entete#1-2-12-30"), Some(RemiseLuna::Entete { prime: Some(true), n: 2, cartes: (12, 30) }));
        assert_eq!(u("https://frogtend.invalid/luna-entete#0-1-0-0"), Some(RemiseLuna::Entete { prime: Some(false), n: 1, cartes: (0, 0) }));
        assert_eq!(u("https://frogtend.invalid/luna-entete#x-1-3-3"), Some(RemiseLuna::Entete { prime: None, n: 1, cartes: (3, 3) }));
        let entete_refusee = Some(RemiseLuna::Absent("entete-de-forme-inattendue".into()));
        for f in ["1-0-1-1", "2-1-1-1", "1-41-1-1", "1-2", "1", "", "1-x-1-1", "oui-1-1-1", "1-1-x-1", "1-1-1-200000", "1-1-1-1-1", "1-1--1"] {
            assert_eq!(u(&format!("https://frogtend.invalid/luna-entete#{f}")), entete_refusee, "{f}");
        }
        // Un morceau juste : les trois états et les boutiques, titres accentués gardés, espaces retirés.
        let m = lire_remise_luna(&morceau_luna(
            0,
            1,
            json!([
                [" Été éternel ", IMAGE_LUNA, "epic", "a_recuperer", "https://luna.amazon.fr/claims/ete-eternel/dp/AMZN1?ref=x#y", "2027-01-20"],
                ["Arcadia Fallen", "", "luna", "jouer", "", ""],
                ["Jeu pris", "", "gog", "recupere", "", ""],
                ["Jeu Legacy", "", "legacy", "inconnu", "", ""]
            ]),
        ));
        let Some(RemiseLuna::Morceau { k: 0, n: 1, offres }) = m else { panic!("{m:?}") };
        assert_eq!(offres.len(), 4);
        assert_eq!(offres[0].titre, "Été éternel");
        assert_eq!(offres[0].image.as_deref(), Some(IMAGE_LUNA));
        assert_eq!(offres[0].lien.as_deref(), Some("https://luna.amazon.fr/claims/ete-eternel/dp/AMZN1"), "sans paramètre ni ancre");
        assert_eq!(offres[0].date_limite.as_deref(), Some("2027-01-20"));
        assert_eq!((offres[1].boutique.as_str(), offres[1].etat.as_str(), offres[1].image.as_ref()), ("luna", "jouer", None));
        // Une image, un lien ou une date hors forme sont seulement oubliés (l'offre reste).
        let m = lire_remise_luna(&morceau_luna(
            0,
            1,
            json!([["Jeu", "https://evil.example/images/I/71BlCQMmcSL.jpg", "amazon", "a_recuperer", "https://evil.example/claims/x", "20 janv. 2027"]]),
        ));
        let Some(RemiseLuna::Morceau { offres, .. }) = m else { panic!("{m:?}") };
        assert_eq!((offres[0].image.as_ref(), offres[0].lien.as_ref(), offres[0].date_limite.as_ref()), (None, None, None));
        // Une forme inattendue : tout le morceau est refusé (jamais une liste devinée).
        let refuse = Some(RemiseLuna::Absent("morceau-de-forme-inattendue".into()));
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!([["Jeu", "", "steam", "a_recuperer", "", ""]]))), refuse, "boutique inconnue");
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!([["Jeu", "", "amazon", "achete", "", ""]]))), refuse, "état inconnu");
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!([["  ", "", "amazon", "a_recuperer", "", ""]]))), refuse, "titre vide");
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!([["Jeu", "", "amazon", "a_recuperer", ""]]))), refuse, "champ manquant");
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!([["Jeu", "", "amazon", "a_recuperer", "", "", "compte"]]))), refuse, "champ en trop");
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!([["Jeu", 3, "amazon", "a_recuperer", "", ""]]))), refuse, "pas un texte");
        let trop: Vec<_> = (0..=OFFRES_PAR_MORCEAU_LUNA).map(|i| json!([format!("Jeu {i}"), "", "amazon", "a_recuperer", "", ""])).collect();
        assert_eq!(lire_remise_luna(&morceau_luna(0, 1, json!(trop))), refuse, "trop d'offres dans un morceau");
        assert_eq!(lire_remise_luna(&morceau_luna(1, 1, json!([]))), refuse, "k >= n");
        assert_eq!(lire_remise_luna(&morceau_luna(0, MORCEAUX_LUNA_MAX + 1, json!([]))), refuse, "trop de morceaux");
        assert_eq!(u("https://frogtend.invalid/luna-offres#0/1/%%%"), refuse, "pas du base64");
        // Les étapes et la connexion.
        assert_eq!(u("https://frogtend.invalid/luna-absent#deconnecte"), Some(RemiseLuna::Absent("deconnecte".into())));
        assert_eq!(u("https://frogtend.invalid/luna-absent#<script>"), Some(RemiseLuna::Absent("3Cscript3E".into())));
        assert_eq!(u("https://frogtend.invalid/luna-absent"), Some(RemiseLuna::Absent("sans-detail".into())));
        assert_eq!(u("https://frogtend.invalid/luna-connecte#1"), Some(RemiseLuna::Connecte));
        // Pas une remise : navigation ordinaire.
        assert_eq!(u("https://luna.amazon.fr/luna-entete#1-1-1-1"), None);
        assert_eq!(u("http://frogtend.invalid/luna-entete#1-1-1-1"), None);
        assert_eq!(u("https://frogtend.invalid:8443/luna-entete#1-1-1-1"), None);
        // Jamais un titre ni une adresse dans le journal (Debug).
        let m = lire_remise_luna(&morceau_luna(0, 1, json!([["Secret de titre", IMAGE_LUNA, "amazon", "a_recuperer", "", ""]]))).unwrap();
        let vu = format!("{m:?}");
        assert!(!vu.contains("Secret") && !vu.contains("media-amazon") && vu.contains("1 offre"), "{vu}");
    }

    #[test]
    fn une_page_luna_changee_ne_remet_que_des_noms_et_des_nombres() {
        let changee = |c: &str, d: serde_json::Value| {
            lire_remise_luna(&tauri::Url::parse(&format!("https://frogtend.invalid/luna-changee#{c}.{}", b64(d.to_string().as_bytes()))).unwrap())
        };
        let vide = |connecte| Some(RemiseLuna::PageChangee { connecte, reperes: vec![] });
        assert_eq!(
            changee("c1", json!([["liste", 0], ["connecte", 1], ["total", 7]])),
            Some(RemiseLuna::PageChangee { connecte: true, reperes: vec![("liste".into(), 0), ("connecte".into(), 1), ("total".into(), 7)] })
        );
        // Sans « c1 », jamais « connecté ».
        assert_eq!(changee("c0", json!([["total", 1]])), Some(RemiseLuna::PageChangee { connecte: false, reperes: vec![("total".into(), 1)] }));
        assert_eq!(lire_remise_luna(&tauri::Url::parse(&format!("https://frogtend.invalid/luna-changee#{}", b64(b"[]"))).unwrap()), vide(false));
        assert_eq!(changee("c2", json!([["total", 1]])), vide(false));
        // Un nom INCONNU (même sûr : « offer-list-FGWP_FULL », un nom lu dans la page), un nombre qui n'en est pas un, trop
        // d'entrées : relevé vide (la page a quand même changé).
        assert_eq!(changee("c1", json!([["offer-list-FGWP_FULL", 1]])), vide(true));
        assert_eq!(changee("c1", json!([["Bonjour Seb", 1]])), vide(true));
        assert_eq!(changee("c1", json!([["liste", "1"]])), vide(true));
        assert_eq!(changee("c1", json!([["liste", -1]])), vide(true));
        let trop: Vec<_> = (0..=REPERES_LUNA.len()).map(|_| json!(["total", 1])).collect();
        assert_eq!(changee("c1", json!(trop)), vide(true));
        assert_eq!(lire_remise_luna(&tauri::Url::parse("https://frogtend.invalid/luna-changee#c1.%%%").unwrap()), vide(true));
        // Les noms permis sont EXACTEMENT les clés de SEL dans luna.js (plus « total »).
        let s = SCRIPT_LUNA.replace("\r\n", "\n");
        let debut = s.find("const SEL = {").unwrap();
        let fin = debut + s[debut..].find("\n  };").unwrap();
        let cles: Vec<&str> = s[debut..fin]
            .lines()
            .filter_map(|l| l.strip_prefix("    ").and_then(|l| l.split_once(": ")).map(|(k, _)| k))
            .filter(|k| k.chars().all(|c| c.is_ascii_alphanumeric()))
            .collect();
        assert_eq!([cles, vec!["total"]].concat(), REPERES_LUNA.to_vec());
        assert_eq!(diagnostic_luna(&[("a".into(), 2), ("b-c".into(), 1)]), "a:2, b-c:1");
        assert_eq!(diagnostic_luna(&[]), "aucun repère data-a-target");
        // Le bilan du journal : des nombres par état, jamais un titre.
        let b = bilan_luna(&[offre("Secret", "a_recuperer"), offre("Autre", "a_recuperer"), offre("X", "jouer")]);
        assert_eq!(b, "a_recuperer 2, recupere 0, jouer 1, inconnu 0");
    }

    #[test]
    fn la_liste_luna_est_recue_en_entier_et_dans_l_ordre() {
        let m = |k, n, titres: &[&str]| RemiseLuna::Morceau { k, n, offres: titres.iter().map(|t| offre(t, "a_recuperer")).collect() };
        // L'en-tête, puis les morceaux demandés un à un ; une offre en double n'est gardée qu'une fois.
        let mut r = ReceptionLuna::default();
        assert_eq!(r.recevoir(RemiseLuna::Progres(3)), SuiteLuna::Attendre);
        assert_eq!(r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 2, cartes: (2, 3) }), SuiteLuna::Demander(0));
        assert_eq!(r.cartes(), Some((2, 3)), "les nombres de cartes pour le journal");
        assert_eq!(r.recevoir(m(0, 2, &["A", "B"])), SuiteLuna::Demander(1));
        assert_eq!(r.recevoir(m(1, 2, &["B", "C"])), SuiteLuna::Fini(Some(true), vec![offre("A", "a_recuperer"), offre("B", "a_recuperer"), offre("C", "a_recuperer")]));
        // Pas abonné : un morceau vide.
        let mut r = ReceptionLuna::default();
        r.recevoir(RemiseLuna::Entete { prime: Some(false), n: 1, cartes: (0, 0) });
        assert_eq!(r.recevoir(m(0, 1, &[])), SuiteLuna::Fini(Some(false), vec![]));
        // La page dit pourquoi elle n'a rien, ou qu'elle a changé : remis tel quel.
        assert_eq!(ReceptionLuna::default().recevoir(RemiseLuna::Absent("deconnecte".into())), SuiteLuna::Absent("deconnecte".into()));
        assert_eq!(
            ReceptionLuna::default().recevoir(RemiseLuna::PageChangee { connecte: true, reperes: vec![("total".into(), 1)] }),
            SuiteLuna::PageChangee { connecte: true, reperes: vec![("total".into(), 1)] }
        );
        // Morceau avant l'en-tête, dans le désordre, nombre qui change : échec (rien n'est écrit).
        assert_eq!(ReceptionLuna::default().recevoir(m(0, 1, &["A"])), SuiteLuna::Echec("morceau-avant-l-entete".into()));
        let mut r = ReceptionLuna::default();
        r.recevoir(RemiseLuna::Entete { prime: None, n: 3, cartes: (1, 1) });
        assert_eq!(r.recevoir(m(1, 3, &["A"])), SuiteLuna::Echec("morceau-dans-le-desordre".into()));
        let mut r = ReceptionLuna::default();
        r.recevoir(RemiseLuna::Entete { prime: None, n: 3, cartes: (1, 1) });
        assert_eq!(r.recevoir(m(0, 2, &["A"])), SuiteLuna::Echec("nombre-de-morceaux-change".into()));
        // La page rechargée avant le premier morceau redonne le même en-tête : le morceau 0 est redemandé.
        let mut r = ReceptionLuna::default();
        r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 1, cartes: (1, 1) });
        assert_eq!(r.recevoir(RemiseLuna::Progres(5)), SuiteLuna::Attendre);
        assert_eq!(r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 1, cartes: (1, 1) }), SuiteLuna::Demander(0));
        assert_eq!(r.recevoir(m(0, 1, &["A"])), SuiteLuna::Fini(Some(true), vec![offre("A", "a_recuperer")]));
        // Rechargée APRÈS un morceau, ou un autre en-tête : échec clair (jamais deux listes mêlées).
        let mut r = ReceptionLuna::default();
        r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 2, cartes: (1, 1) });
        r.recevoir(m(0, 2, &["A"]));
        assert_eq!(r.recevoir(RemiseLuna::Progres(5)), SuiteLuna::Echec("page-rechargee-pendant-la-remise".into()));
        let mut r = ReceptionLuna::default();
        r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 2, cartes: (1, 1) });
        assert_eq!(r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 3, cartes: (1, 1) }), SuiteLuna::Echec("page-rechargee-pendant-la-remise".into()));
        assert_eq!(r.recus(), 0);
        // Le journal d'une suite : jamais un titre (Debug écrit à la main).
        let vu = format!("{:?}", SuiteLuna::Fini(Some(true), vec![offre("Titre secret", "a_recuperer")]));
        assert!(!vu.contains("secret") && vu.contains("1 offre"), "{vu}");
    }

    #[test]
    fn le_releve_luna_est_borne_ecrit_dans_son_fichier_et_jamais_journalise() {
        let releve = |v: serde_json::Value| lire_remise_luna(&tauri::Url::parse(&format!("https://frogtend.invalid/luna-releve#{}", b64(v.to_string().as_bytes()))).unwrap());
        let long = "x".repeat(200);
        let element = json!(["img", "epic-games-logo.svg", "", "", "", "", [".pastille", "data-boutique=epic", "a", "b", "c", "d", "e", "f", "g"], "40x40"]);
        let carte = |t: &str| json!([t, "epic", "/claims/abriss/dp/X", "/claims/abriss", ["data-a-target=item-card"], vec![element.clone(); 10]]);
        let mut cartes: Vec<_> = (0..14).map(|i| carte(&format!("Jeu secret {i}"))).collect();
        cartes[0] = json!([long, "epic", "/a", "button", [], [element.clone()]]);
        let Some(RemiseLuna::Releve(c)) = releve(json!(cartes)) else { panic!() };
        // Borné : 12 cartes, 8 éléments par carte, 8 jetons, 80 caractères par champ.
        assert_eq!(c.len(), RELEVE_LUNA_CARTES_MAX);
        assert_eq!(c[1].elements.len(), RELEVE_LUNA_ELEMENTS_MAX);
        assert_eq!(c[1].elements[0].jetons.len(), RELEVE_LUNA_ELEMENTS_MAX);
        assert_eq!(c[0].titre.chars().count(), RELEVE_LUNA_CHAMP_MAX);
        assert_eq!((c[1].elements[0].fichier.as_str(), c[1].lien.as_str(), c[1].action.as_str()), ("epic-games-logo.svg", "/claims/abriss/dp/X", "/claims/abriss"));
        // Une forme inattendue : relevé vide, jamais un échec de la lecture.
        assert_eq!(releve(json!([["trop court"]])), Some(RemiseLuna::Releve(vec![])));
        assert_eq!(lire_remise_luna(&tauri::Url::parse("https://frogtend.invalid/luna-releve#%%%").unwrap()), Some(RemiseLuna::Releve(vec![])));
        // Le Debug (journal, message d'un test) : un nombre seulement.
        let vu = format!("{:?}", RemiseLuna::Releve(c.clone()));
        assert!(!vu.contains("secret") && !vu.contains("epic") && vu.contains("12 carte"), "{vu}");
        // Gardé par la réception avant le premier morceau, rendu une fois ; jamais une cause d'échec.
        let mut r = ReceptionLuna::default();
        assert_eq!(r.recevoir(RemiseLuna::Releve(c.clone())), SuiteLuna::Attendre);
        assert_eq!(r.recevoir(RemiseLuna::Entete { prime: Some(true), n: 1, cartes: (1, 1) }), SuiteLuna::Demander(0));
        assert_eq!(r.prendre_releve().map(|x| x.len()), Some(12));
        assert_eq!(r.prendre_releve(), None);
        // Écrit dans <profil>/gratuits/luna-releve.json (atomique) ; la ligne du journal ne contient aucun champ.
        let d = tempfile::tempdir().unwrap();
        let ligne = noter_releve_luna(d.path(), "seb", 7, c.clone());
        assert_eq!(ligne, "offres Luna (profil seb) : relevé des pastilles écrit (12 carte(s))");
        for interdit in ["secret", "epic", "claims", ".pastille", "data-boutique", "40x40"] {
            assert!(!ligne.contains(interdit), "{interdit}");
        }
        let f = fichier_releve_luna(d.path());
        assert_eq!(f, d.path().join("gratuits").join("luna-releve.json"));
        let lu: ReleveLuna = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!((lu.lu_le, lu.cartes.len(), lu.cartes[1].titre.as_str()), (7, 12, "Jeu secret 1"));
        assert!(!d.path().join("gratuits").join("luna-releve.json.provisoire").exists());
        // Réécrit à chaque lecture.
        noter_releve_luna(d.path(), "seb", 8, vec![]);
        let lu: ReleveLuna = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!((lu.lu_le, lu.cartes.len()), (8, 0));
    }

    #[test]
    fn le_verrou_luna_ne_laisse_passer_qu_une_operation_et_se_rend_seul() {
        static DRAPEAU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let premier = VerrouLuna::prendre(&DRAPEAU);
        assert!(premier.is_some());
        assert!(VerrouLuna::prendre(&DRAPEAU).is_none(), "une seconde opération est refusée");
        drop(premier);
        let apres = VerrouLuna::prendre(&DRAPEAU);
        assert!(apres.is_some(), "la garde rend le verrou");
        // Rendu aussi quand l'opération panique.
        let r = std::panic::catch_unwind(move || {
            let _garde = apres;
            panic!("essai");
        });
        assert!(r.is_err());
        assert!(VerrouLuna::prendre(&DRAPEAU).is_some());
        // Plusieurs fils en même temps : un seul l'obtient.
        static COURSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let barriere = std::sync::Arc::new(std::sync::Barrier::new(8));
        let gagnants: usize = (0..8)
            .map(|_| {
                let b = barriere.clone();
                std::thread::spawn(move || {
                    b.wait();
                    let g = VerrouLuna::prendre(&COURSE);
                    let ok = g.is_some();
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    drop(g);
                    usize::from(ok)
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|t| t.join().unwrap())
            .sum();
        assert_eq!(gagnants, 1);
    }

    #[test]
    fn une_page_chargee_hors_de_luna_s_arrete_tout_de_suite() {
        let p = |s: &str| page_chargee_luna(&tauri::Url::parse(s).unwrap());
        assert_eq!(p("https://luna.amazon.fr/claims/home"), PageChargeeLuna::Luna);
        assert_eq!(p(ENTREE_LUNA), PageChargeeLuna::Entree);
        assert_eq!(p("https://www.amazon.fr/ap/signin?x=1"), PageChargeeLuna::Connexion);
        for u in ["https://www.amazon.fr/", "https://www.amazon.com/gp/video", "https://evil.luna.amazon.fr/"] {
            assert_eq!(p(u), PageChargeeLuna::HorsLuna, "{u}");
        }
    }

    #[test]
    fn la_liste_luna_est_gardee_par_profil_et_ecrite_en_atomique() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("profils").join("seb"), d.path().join("profils").join("lea"));
        assert_eq!(lire_luna(&a), None, "pas encore lue");
        let l = ListeLuna {
            lu_le: 1_797_000_000,
            prime: Some(true),
            offres: vec![OffreLuna { image: Some(IMAGE_LUNA.into()), lien: Some("https://luna.amazon.fr/claims/x".into()), date_limite: Some("2027-01-20".into()), ..offre("Jeu", "a_recuperer") }],
        };
        ecrire_luna(&a, &l).unwrap();
        assert_eq!(fichier_luna(&a), a.join("gratuits").join("luna.json"));
        assert_eq!(lire_luna(&a), Some(l.clone()));
        assert!(!a.join("gratuits").join("luna.json.provisoire").exists(), "le fichier provisoire est renommé");
        // Jamais la liste d'un autre profil.
        assert_eq!(lire_luna(&b), None);
        // Réécrite : remplacée en entier.
        let l2 = ListeLuna { lu_le: 1_797_000_100, prime: None, offres: vec![] };
        ecrire_luna(&a, &l2).unwrap();
        assert_eq!(lire_luna(&a), Some(l2));
        // Relue avec les mêmes règles que la remise : une image, un lien ou une date hors forme sont oubliés ; une offre
        // d'une boutique ou d'un état inconnu est retirée.
        std::fs::write(
            fichier_luna(&a),
            json!({"lu_le": 5, "prime": true, "offres": [
                {"titre": "Jeu", "image": "https://evil.example/x.jpg", "boutique": "epic", "etat": "recupere", "lien": "javascript:alert(1)", "date_limite": "demain"},
                {"titre": "Autre", "boutique": "steam", "etat": "recupere"}
            ]})
            .to_string(),
        )
        .unwrap();
        let relue = lire_luna(&a).unwrap();
        assert_eq!(relue.offres.len(), 1);
        assert_eq!((relue.offres[0].image.as_ref(), relue.offres[0].lien.as_ref(), relue.offres[0].date_limite.as_ref()), (None, None, None));
        // Relue avec les plafonds et sans doublon : titre trop long retiré, doublon (titre et lien) gardé une fois, 1 000
        // offres au plus.
        let mut offres = vec![
            json!({"titre": "x".repeat(301), "boutique": "amazon", "etat": "a_recuperer"}),
            json!({"titre": " Jeu ", "boutique": "amazon", "etat": "a_recuperer", "lien": "https://luna.amazon.fr/claims/a"}),
            json!({"titre": "Jeu", "boutique": "amazon", "etat": "a_recuperer", "lien": "https://luna.amazon.fr/claims/a"}),
        ];
        offres.extend((0..1200).map(|i| json!({"titre": format!("Jeu {i}"), "boutique": "amazon", "etat": "a_recuperer"})));
        std::fs::write(fichier_luna(&a), json!({"lu_le": 5, "offres": offres}).to_string()).unwrap();
        let relue = lire_luna(&a).unwrap();
        assert_eq!(relue.offres.len(), MORCEAUX_LUNA_MAX * OFFRES_PAR_MORCEAU_LUNA);
        assert_eq!(relue.offres.iter().filter(|o| o.titre == "Jeu").count(), 1);
        assert!(relue.offres.iter().all(|o| o.titre.chars().count() <= 300));
        // Illisible : rien (jamais une erreur qui bloque la page).
        std::fs::write(fichier_luna(&a), b"{pas du json").unwrap();
        assert_eq!(lire_luna(&a), None);
    }

    #[test]
    fn les_liens_et_dates_luna_sont_stricts() {
        assert_eq!(lien_luna("https://luna.amazon.fr/claims/jeu/dp/X?ref=1").as_deref(), Some("https://luna.amazon.fr/claims/jeu/dp/X"));
        assert_eq!(lien_luna("https://LUNA.amazon.com/claims/home").as_deref(), Some("https://luna.amazon.com/claims/home"));
        assert_eq!(lien_luna("https://luna.amazon.co.uk/claims/x").as_deref(), Some("https://luna.amazon.co.uk/claims/x"));
        // L'hôte nettoyé : sans point final.
        assert_eq!(lien_luna("https://luna.amazon.fr./claims/x").as_deref(), Some("https://luna.amazon.fr/claims/x"));
        for piege in [
            "",
            "http://luna.amazon.fr/claims/x",
            "https://luna.amazon.fr.evil.example/claims/x",
            "https://evil.luna.amazon.fr/claims/x",
            "https://gaming.amazon.com/home",
            "https://luna.amazon.xyz/claims/x",
            "https://moi@luna.amazon.fr/claims/x",
            "https://luna.amazon.fr:8443/claims/x",
            "javascript:alert(1)",
        ] {
            assert_eq!(lien_luna(piege), None, "{piege}");
        }
        assert_eq!(date_luna("2027-01-20").as_deref(), Some("2027-01-20"));
        for piege in ["", "2027-1-20", "2027-13-01", "2027-00-10", "2027-01-32", "20 janv. 2027", "2027-01-20T00:00", "aaaa-bb-cc"] {
            assert_eq!(date_luna(piege), None, "{piege}");
        }
    }

    #[test]
    fn la_fenetre_luna_ne_va_que_sur_les_sites_d_amazon() {
        let ok = |s: &str| navigation_luna(&tauri::Url::parse(s).unwrap());
        for u in [ENTREE_LUNA, "https://luna.amazon.fr/claims/home", "https://luna.amazon.com/claims/home", "https://www.amazon.fr/ap/signin?x=1", "https://www.amazon.com/ap/signin", "https://LUNA.AMAZON.DE/"] {
            assert!(ok(u), "{u}");
        }
        for u in [
            "http://luna.amazon.fr/claims/home",
            "https://luna.amazon.fr:8443/",
            "https://moi@luna.amazon.fr/",
            "https://luna.amazon.fr.evil.example/",
            "https://evilamazon.fr/",
            "https://amazon.evil.com/",
            "https://accounts.google.com/",
            "https://frogtend.invalid/luna-entete#1-1",
            "file:///C:/Windows/",
        ] {
            assert!(!ok(u), "{u}");
        }
        let luna = |s: &str| page_luna(&tauri::Url::parse(s).unwrap());
        assert!(luna("https://luna.amazon.fr/claims/home") && luna("https://luna.amazon.com/"));
        assert!(!luna(ENTREE_LUNA) && !luna("https://www.amazon.fr/") && !luna("https://evil.luna.amazon.fr/") && !luna("http://luna.amazon.fr/"));
        let connexion = |s: &str| page_connexion_amazon(&tauri::Url::parse(s).unwrap());
        assert!(connexion("https://www.amazon.fr/ap/signin?openid=1") && connexion("https://www.amazon.com/ap/mfa"));
        assert!(!connexion("https://luna.amazon.fr/claims/home") && !connexion("https://evil.example/ap/signin"));
    }

    #[test]
    fn le_script_luna_ne_clique_que_l_onglet_et_ne_lit_aucun_compte() {
        let s = SCRIPT_LUNA.replace("\r\n", "\n");
        // Un seul clic dans tout le script : l'onglet « Récupérez Des Jeux », jamais une offre.
        assert_eq!(s.matches(".click()").count(), 1);
        assert!(s.contains("o.click();") && s.contains("const interdit = (b) =>") && s.contains("if (!o || o.getAttribute('aria-selected') === 'true') return;"));
        // Ni cookie, ni titre de la page, ni stockage ; la remise par navigation annulée.
        for interdit in ["document.cookie", "document.title", "localStorage", "sessionStorage", "fetch("] {
            assert!(!s.contains(interdit), "{interdit}");
        }
        assert!(s.contains("location.replace('https://frogtend.invalid/'"));
        // Le compte connecté se reconnaît à la PRÉSENCE de son élément, jamais à son texte.
        assert!(s.contains("!!document.querySelector(SEL.connecte)") && !s.contains("texte(document.querySelector(SEL.connecte))"));
        assert!(script_luna_connexion().starts_with("window.__frogtendMode = 'connexion';") && script_luna_connexion().ends_with(SCRIPT_LUNA));
        assert!(SCRIPT_LUNA.contains("PAR_MORCEAU = 25") && OFFRES_PAR_MORCEAU_LUNA == 25);
    }

    #[test]
    fn l_heure_iso_est_bien_formee() {
        let m = maintenant_iso();
        assert_eq!(m.len(), 24);
        assert!(m.starts_with("20") && m.ends_with(".000Z") && m.as_bytes()[10] == b'T');
    }
}

#[cfg(test)]
mod essais {
    /// La vraie liste publique d'Epic (lecture seule, sans compte).
    #[tokio::test]
    #[ignore]
    async fn essai_offerts_epic() {
        for j in super::offerts_epic().await.unwrap() {
            println!("{} | {} | fin {} | image {}", j.titre, j.slug, j.fin, j.image.is_some());
        }
    }
}
