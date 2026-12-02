//! SV5 (lot Serveurs, ✅ Seb 02/12) : jouer au Minecraft d'un serveur avec une installation Hikari DÉJÀ présente sur ce
//! PC (Prism Launcher posé par Hikari-Setup.exe), lancée EN PLACE. Pas d'installation (SV6), pas de déplacement (SV7) :
//! `executer_installeur` est lu et validé par `serveurs::lire_recette`, JAMAIS exécuté.
//!
//! Détection SERVIE (`infos.existant.detecter_existant`, liste blanche : `serveurs::detection_servie`) : la valeur
//! `InstallLocation` de la clé de désinstallation de CE compte Windows, lue EN DIRECT (jamais en cache ni au journal :
//! le chemin contient le nom du compte), puis vérifiée (`hikari_existant`). Lancement par `lancement::demarrer` (sans
//! shell) : `<install>\prismlauncher.exe` + les arguments de la recette (`{adresse}` = l'adresse extérieure vérifiée),
//! dossier de travail = l'installation. Rien n'est écrit dans le dossier de l'installation ; `instance.cfg` et
//! `accounts.json` ne sont JAMAIS lus.
//!
//! La partie : le verrou d'un émulateur ouvert seul (aucune autre partie, aucun changement de profil pendant ce temps),
//! la session Firehouse SANS jeu (« debut », « vivant » toutes les 10 min, « fin » même en cas d'erreur), temps de jeu
//! NON compté (✅ Seb 02/12). Fin : `RegleFin`. Frogtend ne ferme JAMAIS Prism.
//!
//! Journal : la clé du serveur, des mots et des nombres — jamais le dossier, la commande, l'adresse.

use crate::erreurs::{Erreur, Resultat};
use crate::installation::Lanceur;
use crate::lancement::ProcessusVu;
use crate::noyau::Noyau;
use crate::serveurs::{cle_desinstallation, cle_sure, session_perimee, ProgrammeServeur, Serveur, VALEUR_EXISTANT};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Le nom de l'instance de Prism posée par Hikari-Setup.exe (`instances\Hikari\`, contrat : réponses du 26/11).
pub const INSTANCE_HIKARI: &str = "Hikari";

/// Après le dernier Java de la partie, le temps laissé à Prism pour en lancer un autre (le pré-lancement
/// `hikari-lanceur.jar`, puis le jeu) avant de dire la partie finie.
pub const GRACE_JAVA_S: u64 = 60;

/// « vivant » annoncé à Firehouse toutes les 10 min pendant la partie (la session expire seule au bout de 30 min).
pub const INTERVALLE_VIVANT_S: u64 = 10 * 60;

/// L'état de Minecraft Hikari sur ce PC. Le dossier n'est JAMAIS montré ni journalisé (`mot` seulement).
#[derive(Debug, Clone, PartialEq)]
pub enum EtatHikari {
    /// Pas de valeur `InstallLocation`. SV6 : rendu par `serveur_etat_minecraft` SEULEMENT si l'absence est PROUVÉE (la
    /// clé `{appid}_is1` lue et introuvable : `prouver_absence`) — c'est le seul état qui propose « ⬇ Installer ».
    Absent,
    /// SV6 : on ne peut pas savoir (pas de détection servie, ou le registre ne répond pas) : jamais d'installation
    /// proposée (la ligne « bientôt » de SV5 reste).
    Inconnu,
    /// SV6 : une installation de Minecraft Hikari par Frogtend est en cours sur ce PC (ou son installeur tourne encore).
    Installation,
    /// Une clé, mais l'installation ne passe pas le contrôle (chemin, programme, instance).
    Abime,
    /// Prête à lancer.
    Pret(PathBuf),
    /// Minecraft (un Java de l'installation) tourne déjà : « ▶ Reprendre la partie ».
    DejaOuvert(PathBuf),
    /// Seul Prism Launcher est ouvert (pas de Java) : refusé, « ferme-le, puis réessaie ».
    PrismSeul(PathBuf),
}

impl EtatHikari {
    /// Le mot donné à l'interface.
    pub fn mot(&self) -> &'static str {
        match self {
            EtatHikari::Absent => "absent",
            EtatHikari::Inconnu => "inconnu",
            EtatHikari::Installation => "installation",
            EtatHikari::Abime => "abime",
            EtatHikari::Pret(_) => "pret",
            EtatHikari::DejaOuvert(_) => "deja_ouvert",
            EtatHikari::PrismSeul(_) => "prism_seul",
        }
    }
}

/// Le programme est-il un vrai fichier d'un disque LOCAL (jamais un lien qui mènerait ailleurs) ?
#[cfg(windows)]
fn programme_vrai(p: &Path) -> bool {
    !crate::garde::est_un_lien(p) && crate::icones_lanceurs::programme_local(p)
}

#[cfg(not(windows))]
fn programme_vrai(p: &Path) -> bool {
    !crate::garde::est_un_lien(p) && p.is_file()
}

/// Le lecteur `lettre` est-il un disque FIXE de ce PC (`GetDriveTypeW`) ? Jamais un lecteur réseau, amovible ou absent.
#[cfg(windows)]
pub(crate) fn lecteur_fixe(lettre: char) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDriveTypeW;
    const DRIVE_FIXED: u32 = 3;
    if !lettre.is_ascii_alphabetic() {
        return false;
    }
    // SAFETY: lecture du type d'un lecteur, chaîne terminée par HSTRING.
    (unsafe { GetDriveTypeW(&HSTRING::from(format!("{lettre}:\\"))) }) == DRIVE_FIXED
}

#[cfg(not(windows))]
pub(crate) fn lecteur_fixe(lettre: char) -> bool {
    lettre.is_ascii_alphabetic()
}

/// Contrôle une installation Hikari d'après la valeur `InstallLocation` lue dans le registre (`None` : pas de clé),
/// `programme` étant le nom simple servi par la recette (« prismlauncher.exe »). Rend `Absent`, `Abime` ou `Pret` (les
/// processus sont vus à part : `avec_processus`). Lecture seule.
///
/// Règles : le « \ » final enlevé ; un chemin ABSOLU sur une lettre de lecteur (jamais un partage réseau, jamais
/// relatif, jamais « .. ») ; jamais un dossier système (`garde::dossier_systeme`) ; aucun lien ni jonction sur le
/// chemin ; `<install>\<programme>` vrai fichier local ; `<install>\instances\Hikari\` dossier.
pub fn hikari_existant(install_location: Option<String>, programme: &str) -> EtatHikari {
    let Some(brut) = install_location.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else { return EtatHikari::Absent };
    let t = brut.trim_end_matches(['\\', '/']);
    let o = t.as_bytes();
    if !(o.len() > 3 && o[0].is_ascii_alphabetic() && o[1] == b':' && (o[2] == b'\\' || o[2] == b'/')) || t.contains('%') || t.split(['\\', '/']).any(|m| m.is_empty() || m == "." || m == "..") {
        return EtatHikari::Abime;
    }
    // Le lecteur doit être FIXE, vu avant tout accès au disque (jamais un lecteur réseau mappé ou absent qui ferait
    // attendre des secondes).
    if !lecteur_fixe(o[0] as char) {
        return EtatHikari::Abime;
    }
    let dossier = PathBuf::from(t);
    if crate::garde::cle(&dossier).is_none() || crate::garde::dossier_systeme(&dossier) {
        return EtatHikari::Abime;
    }
    // Aucun lien ni jonction de la racine du disque jusqu'à l'installation (le dossier lui-même compris).
    let racine = PathBuf::from(&t[..3]);
    if crate::garde::lien_entre(&racine, &dossier) || !dossier.is_dir() {
        return EtatHikari::Abime;
    }
    if !crate::serveurs::nom_programme_sur(programme) || !programme_vrai(&dossier.join(programme)) {
        return EtatHikari::Abime;
    }
    let instance = dossier.join("instances").join(INSTANCE_HIKARI);
    if crate::garde::lien_entre(&dossier, &instance) || !instance.is_dir() {
        return EtatHikari::Abime;
    }
    EtatHikari::Pret(dossier)
}

/// Un Java (« java.exe », « javaw.exe ») ?
pub fn est_java(nom: &str) -> bool {
    nom.eq_ignore_ascii_case("java.exe") || nom.eq_ignore_ascii_case("javaw.exe")
}

/// Ce qui tourne déjà de cette installation, dans UN relevé : `DejaOuvert` si un Java du dossier vit (ou un Java lancé
/// par un Prism du dossier) ; sinon `PrismSeul` si Prism du dossier vit ; sinon l'état reste `Pret`. Frogtend lui-même
/// n'est jamais compté (`du_dossier_dans`).
pub(crate) fn avec_processus(etat: EtatHikari, releve: &[ProcessusVu], programme: &str) -> EtatHikari {
    let EtatHikari::Pret(dossier) = etat else { return etat };
    let du_dossier = crate::lancement::du_dossier_dans(releve, &dossier);
    let vus: Vec<&ProcessusVu> = releve.iter().filter(|p| du_dossier.contains(&p.pid)).collect();
    let prisms: Vec<&&ProcessusVu> = vus.iter().filter(|p| p.nom.eq_ignore_ascii_case(programme)).collect();
    let moi = std::process::id();
    // Un Java de l'installation, ou un Java (d'ailleurs) lancé par un Prism de l'installation, né après lui.
    let java = vus.iter().any(|p| est_java(&p.nom))
        || releve.iter().any(|p| {
            p.pid != moi && est_java(&p.nom) && prisms.iter().any(|q| Some(q.pid) == p.parent && (q.depart == 0 || p.depart >= q.depart))
        });
    if java {
        EtatHikari::DejaOuvert(dossier)
    } else if !prisms.is_empty() {
        EtatHikari::PrismSeul(dossier)
    } else {
        EtatHikari::Pret(dossier)
    }
}

/// L'état de Minecraft Hikari pour ce programme de serveur : `lire` lit une valeur texte sous HKCU (clé SANS
/// « HKCU\ » : `registre::lire_texte_hkcu`), `releve` relève les processus (`lancement::releve_complet`) — injectés
/// pour les tests (jamais le vrai registre ni de vrai processus dans un test). Sans détection servie (ou un AppId
/// douteux) : `Inconnu` (SV6 : jamais une installation proposée sans pouvoir prouver l'absence).
pub(crate) fn detecter(p: &ProgrammeServeur, lire: &dyn Fn(&str, &str) -> Option<String>, releve: &dyn Fn() -> Vec<ProcessusVu>) -> EtatHikari {
    // L'AppId est revalidé ici (un cache modifié n'en décide jamais) avant de construire la clé.
    let Some(appid) = p.appid_existant.as_deref().filter(|a| crate::serveurs::appid_guid_sur(a)) else { return EtatHikari::Inconnu };
    match hikari_existant(lire(&cle_desinstallation(appid), VALEUR_EXISTANT), &p.programme) {
        e @ EtatHikari::Pret(_) => avec_processus(e, &releve(), &p.programme),
        e => e,
    }
}

/// SV6 : `Absent` (pas de valeur `InstallLocation`) ne vaut que si la CLÉ `{appid}_is1` est introuvable (`existe` :
/// `registre::cle_hkcu_existe`, injecté) — une clé présente mais sans dossier est abîmée ; un registre qui ne répond pas
/// laisse l'état inconnu. Tout autre état passe tel quel.
pub(crate) fn prouver_absence(etat: EtatHikari, p: &ProgrammeServeur, existe: &dyn Fn(&str) -> Option<bool>) -> EtatHikari {
    if etat != EtatHikari::Absent {
        return etat;
    }
    let Some(appid) = p.appid_existant.as_deref().filter(|a| crate::serveurs::appid_guid_sur(a)) else { return EtatHikari::Inconnu };
    match existe(&cle_desinstallation(appid)) {
        Some(false) => EtatHikari::Absent,
        Some(true) => EtatHikari::Abime,
        None => EtatHikari::Inconnu,
    }
}

/// Ce que Frogtend lance : `<install>\<programme>`, les arguments de la recette, le dossier de travail = l'installation.
pub fn lanceur(p: &ProgrammeServeur, install: &Path) -> Lanceur {
    Lanceur { programme: install.join(&p.programme).to_string_lossy().into_owned(), arguments: p.arguments.clone(), dossier: install.to_string_lossy().into_owned() }
}

/// La règle de fin d'une partie de Minecraft, sur des relevés (fonction pure, testée) :
/// - en cours tant qu'un Java de la partie vit ;
/// - avant le 1er Java : en cours tant que Prism vit (connexion Microsoft, téléchargement de Java) ;
/// - Java vu puis tous fermés : `GRACE_JAVA_S` de grâce (Prism lance le pré-lancement, puis le jeu), un nouveau Java
///   relance ; la grâce passée, fin MÊME si Prism reste ouvert ; Prism fermé aussi : fin tout de suite (plus rien ne
///   peut relancer de Java).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RegleFin {
    /// Un Java est resté vivant `JAVA_VU_S` de suite (le jeu, pas le pré-lancement).
    java_vu: bool,
    /// L'instant (secondes depuis le début du suivi) du dernier relevé où un Java vivait.
    dernier_java: u64,
    /// Depuis quand un Java vit sans interruption (`None` : aucun Java au dernier relevé).
    java_depuis: Option<u64>,
    /// Le dernier changement vu (pour le journal : des mots et des nombres), pris par `changement`.
    changement: Option<String>,
}

/// Un Java ne compte comme « vu » (le jeu lancé) qu'après ce temps sans interruption (I1, expert lancement, 02/12) : le
/// pré-lancement `hikari-lanceur.jar` est bref, et Prism peut ensuite mettre longtemps à se mettre à jour.
pub const JAVA_VU_S: u64 = 120;

impl RegleFin {
    /// Un relevé à l'instant `t` (secondes) : rend vrai si la partie est encore en cours.
    pub fn tour(&mut self, java: bool, prism: bool, t: u64) -> bool {
        if java {
            let depuis = *self.java_depuis.get_or_insert_with(|| {
                self.changement = Some(format!("java apparu à {t} s"));
                t
            });
            if !self.java_vu && t.saturating_sub(depuis) >= JAVA_VU_S {
                self.java_vu = true;
                self.changement = Some(format!("java vivant depuis {} s à {t} s : jeu lancé", t - depuis));
            }
            self.dernier_java = t;
            return true;
        }
        if self.java_depuis.take().is_some() {
            self.changement = Some(format!("java disparu à {t} s"));
        }
        if !self.java_vu {
            return prism;
        }
        prism && t.saturating_sub(self.dernier_java) < GRACE_JAVA_S
    }

    /// SV7 : un Java est-il resté vivant `JAVA_VU_S` de suite (le jeu lancé : une partie RÉUSSIE) ?
    pub fn java_vu(&self) -> bool {
        self.java_vu
    }

    /// Le dernier changement (« java apparu à 12 s »…), une seule fois.
    pub fn changement(&mut self) -> Option<String> {
        self.changement.take()
    }
}

/// Dans les noms des programmes vivants de la partie : un Java ? Prism (`programme`) ?
pub fn java_et_prism(noms: &[String], programme: &str) -> (bool, bool) {
    (noms.iter().any(|n| est_java(n)), noms.iter().any(|n| n.eq_ignore_ascii_case(programme)))
}

// --- La partie en cours d'un serveur, par dossier de données (un Noyau) ---

/// La partie d'un serveur en cours (ce que l'interface relit après un rechargement). Rien de privé.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PartieServeurVue {
    pub cle: String,
    /// Le nom du jeu (« Minecraft »).
    pub nom: String,
    /// `serveurs::id_partie_serveur(cle)`.
    pub id: i64,
}

static PARTIES_SERVEUR: std::sync::Mutex<std::collections::BTreeMap<PathBuf, PartieServeurVue>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// La partie de serveur en cours pour ces données (`Noyau::dossier`), s'il y en a une.
pub fn partie_en_cours(donnees: &Path) -> Option<PartieServeurVue> {
    PARTIES_SERVEUR.lock().unwrap_or_else(|e| e.into_inner()).get(donnees).cloned()
}

/// Réserve la partie (une seule à la fois pour ces données) : faux si une partie de serveur est déjà notée.
fn reserver_partie(donnees: &Path, p: PartieServeurVue) -> bool {
    let mut l = PARTIES_SERVEUR.lock().unwrap_or_else(|e| e.into_inner());
    if l.contains_key(donnees) {
        return false;
    }
    l.insert(donnees.to_path_buf(), p);
    true
}

fn oublier_partie(donnees: &Path) {
    PARTIES_SERVEUR.lock().unwrap_or_else(|e| e.into_inner()).remove(donnees);
}

/// Une partie lancée (ou reprise) : de quoi la suivre. Le dossier ne quitte jamais le cœur.
#[derive(Debug)]
pub struct PartieMinecraft {
    pub cle: String,
    pub nom: String,
    pub pid: u32,
    pub dossier: PathBuf,
    /// Programme à reconnaître dans les relevés (« prismlauncher.exe »).
    pub programme: String,
    /// Prism a été ouvert par Frogtend (pas une reprise) : à la fin, s'il reste ouvert, on le dit.
    pub lance_par_frogtend: bool,
    /// Reprise : le programme suivi (numéro, heure de départ du relevé), revérifié au début du suivi.
    pub depart: Option<(u32, u64)>,
}

/// La fin d'une partie de Minecraft.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FinMinecraft {
    pub secondes: u64,
    /// Prism, ouvert par Frogtend, est resté ouvert : « Tu peux fermer la fenêtre de Prism Launcher. »
    pub prism_reste: bool,
}

/// Le message quand Prism est ouvert seul.
pub const PRISM_SEUL: &str = "Prism Launcher est déjà ouvert : ferme-le, puis relance.";

/// Le message d'un lancement impossible (jamais le chemin : il contient le nom du compte Windows).
pub const LANCEMENT_IMPOSSIBLE: &str = "Prism Launcher n'a pas pu s'ouvrir.";

impl Noyau {
    /// Le serveur `cle` et son programme, tels que la dernière liste de CE profil les a montrés. Refusé si un autre
    /// profil est ouvert, ou si ce serveur n'a pas de programme jouable.
    pub(crate) async fn programme_du_serveur(&self, profil: &str, cle: &str) -> Resultat<(Serveur, ProgrammeServeur)> {
        let pas_prise = || Erreur::Refus("Frogtend ne sait pas préparer le jeu de ce serveur : la liste est relue.".into());
        if !cle_sure(cle) {
            return Err(Erreur::Refus("Ce serveur n'est pas reconnu.".into()));
        }
        let s = self.session().await?;
        if s.profil.id != profil || s.est_perimee() {
            return Err(session_perimee());
        }
        let srv = self.liste_vue(&s.dossier).into_iter().find(|x| x.cle == cle).ok_or_else(pas_prise)?;
        let p = srv.programme.clone().ok_or_else(pas_prise)?;
        Ok((srv, p))
    }

    /// SV5 : l'état de Minecraft Hikari sur ce PC pour le serveur `cle` (EN DIRECT : jamais gardé). SV6 : `existe` prouve
    /// l'absence (`prouver_absence`) ; une installation en cours (ici, ou un installeur qui tourne encore après le délai)
    /// donne `Installation` ; une installation finie pendant que Frogtend attendait est rattrapée ici (preuve exigée :
    /// `serveurs_installation::rattraper`).
    pub(crate) async fn serveur_etat_minecraft<L, E, R>(&self, profil: &str, cle: &str, lire: L, existe: E, releve: R) -> Resultat<EtatHikari>
    where
        L: Fn(&str, &str) -> Option<String> + Send + 'static,
        E: Fn(&str) -> Option<bool> + Send + 'static,
        R: Fn() -> Vec<ProcessusVu> + Send + 'static,
    {
        let (_, p) = self.programme_du_serveur(profil, cle).await?;
        let donnees = self.dossier.clone();
        let cle = cle.to_string();
        tokio::task::spawn_blocking(move || crate::serveurs_installation::etat_complet(&donnees, &cle, &p, &lire, &existe, &releve))
            .await
            // Jamais un état deviné : une erreur, l'état d'avant reste.
            .map_err(|_| Erreur::Disque("La lecture de Minecraft sur ce PC s'est arrêtée brutalement.".into()))
    }

    /// SV5 : « ▶ Jouer » (`reprise` faux : lance Prism en place) ou « ▶ Reprendre la partie » (`reprise` vrai : Minecraft
    /// déjà ouvert, suivi sans rien relancer). Serveur allumé (ou qui démarre) ; état relu en direct ; sous le verrou
    /// d'un émulateur ouvert seul (`partie_en_cours` : le menu en jeu suit une partie). `demarrer` : `lancement::demarrer`
    /// (injecté : jamais un vrai processus dans un test). Rend de quoi suivre la partie (`mener_partie_minecraft`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn serveur_jouer_minecraft<L, R, D>(&self, profil: &str, cle: &str, reprise: bool, partie_en_cours: bool, lire: L, releve: R, demarrer: D) -> Resultat<PartieMinecraft>
    where
        L: Fn(&str, &str) -> Option<String> + Send + 'static,
        R: Fn() -> Vec<ProcessusVu> + Send + Sync + Clone + 'static,
        D: FnOnce(&Lanceur) -> Resultat<u32>,
    {
        let (srv, p) = self.programme_du_serveur(profil, cle).await?;
        let nom = if srv.jeu_nom.trim().is_empty() { "Minecraft".to_string() } else { srv.jeu_nom.clone() };
        // Le serveur allumé (ou qui démarre) n'est exigé que pour LANCER : une partie déjà ouverte se reprend même si le
        // serveur s'est éteint entre-temps (relecture de l'expert contrat, 02/12).
        if !reprise && !matches!(srv.statut.as_str(), "en_ligne" | "demarre") {
            return Err(Erreur::Refus("Le serveur n'est pas allumé : la liste est relue.".into()));
        }
        // SV6 : jamais pendant une installation de Minecraft Hikari par Frogtend (ni pendant son installeur).
        if crate::serveurs_installation::installation_en_cours(&self.dossier, cle) {
            return Err(Erreur::Refus(format!("{} s’installe : attends la fin.", crate::serveurs_installation::nom_hikari(&srv.jeu_nom))));
        }
        let (p2, r2) = (p.clone(), releve.clone());
        let etat = tokio::task::spawn_blocking(move || detecter(&p2, &lire, &r2))
            .await
            .map_err(|_| Erreur::Disque("La lecture de Minecraft sur ce PC s'est arrêtée brutalement.".into()))?;
        let dossier = match (etat, reprise) {
            (EtatHikari::Pret(d), false) | (EtatHikari::DejaOuvert(d), true) => d,
            (EtatHikari::DejaOuvert(_), false) => return Err(Erreur::Refus(format!("{nom} est déjà ouvert."))),
            (EtatHikari::Pret(_), true) => return Err(Erreur::Refus(format!("{nom} n'est plus ouvert : utilise ▶ Jouer."))),
            (EtatHikari::PrismSeul(_), _) => return Err(Erreur::Refus(PRISM_SEUL.into())),
            (EtatHikari::Absent | EtatHikari::Inconnu, _) => return Err(Erreur::Refus("Minecraft Hikari n'est pas encore sur ce PC.".into())),
            (EtatHikari::Installation, _) => return Err(Erreur::Refus("Minecraft Hikari s’installe : attends la fin.".into())),
            (EtatHikari::Abime, _) => return Err(Erreur::Refus("Minecraft Hikari est abîmé sur ce PC.".into())),
        };
        // Reprise : rien n'est relancé ; la partie est suivie depuis un programme de l'installation (un Java d'abord),
        // reconnu à son numéro ET à son heure de départ (revérifiés au début du suivi : `verifier_reprise`).
        let repris = if reprise {
            let d = dossier.clone();
            let choisi = tokio::task::spawn_blocking(move || {
                let r = releve();
                let du = crate::lancement::du_dossier_dans(&r, &d);
                r.iter().filter(|x| du.contains(&x.pid)).min_by_key(|x| (!est_java(&x.nom), x.pid)).map(|x| (x.pid, x.depart))
            })
            .await
            .map_err(|_| Erreur::Disque("La lecture de Minecraft sur ce PC s'est arrêtée brutalement.".into()))?;
            Some(choisi.ok_or_else(|| Erreur::Refus(format!("{nom} n'est plus ouvert : utilise ▶ Jouer.")))?)
        } else {
            None
        };
        let vue = PartieServeurVue { cle: cle.to_string(), nom: nom.clone(), id: crate::serveurs::id_partie_serveur(cle) };
        let programme = p.programme.clone();
        let d = dossier.clone();
        let donnees = self.dossier.clone();
        // La partie est réservée APRÈS le verrou (un émulateur déjà ouvert seul est alors nommé, jamais « Minecraft est en
        // cours ») ; un échec dans le verrou le rend aussitôt.
        let r = self
            .ouvrir_sous_verrou(&dossier, &nom, partie_en_cours, || async {
                if !reserver_partie(&donnees, vue) {
                    return Err(Erreur::Refus(format!("{nom} est déjà en cours.")));
                }
                let r = match repris {
                    Some((pid, _)) => Ok(pid),
                    // Un refus (droits administrateur) passe tel quel ; toute autre erreur : un message SANS chemin (le
                    // dossier contient le nom du compte).
                    None => demarrer(&lanceur(&p, &d)).map_err(|e| {
                        self.journaliser(&format!("serveurs : jouer {cle} → lancement impossible"));
                        match e {
                            Erreur::Refus(m) => Erreur::Refus(m),
                            _ => Erreur::Disque(LANCEMENT_IMPOSSIBLE.into()),
                        }
                    }),
                };
                if r.is_err() {
                    oublier_partie(&donnees);
                }
                r
            })
            .await;
        let pid = match r {
            Ok(pid) => pid,
            Err(e) => return Err(e),
        };
        self.journaliser(&format!("serveurs : jouer {cle} → {}", if reprise { "partie reprise (déjà ouverte)" } else { "lancé en place" }));
        Ok(PartieMinecraft { cle: cle.to_string(), nom, pid, dossier, programme, lance_par_frogtend: !reprise, depart: repris })
    }

    /// Reprise : le programme choisi (numéro et heure de départ) tourne-t-il encore, au début du suivi ? Sinon (fermé, ou
    /// numéro repris par un autre programme) : refusé, le verrou et la partie sont rendus. Rien à vérifier pour un
    /// lancement par Frogtend.
    pub(crate) fn verifier_reprise(&self, partie: &PartieMinecraft, releve: &[ProcessusVu]) -> Resultat<()> {
        let Some((pid, depart)) = partie.depart else { return Ok(()) };
        if releve.iter().any(|x| x.pid == pid && x.depart == depart) {
            return Ok(());
        }
        self.liberer_emulateur_seul(&partie.dossier);
        oublier_partie(&self.dossier);
        self.journaliser(&format!("serveurs : jouer {} → reprise refusée (le programme a changé)", partie.cle));
        Err(Erreur::Refus(format!("{} n'est plus ouvert : utilise ▶ Jouer.", partie.nom)))
    }

    /// SV5 : mène la partie jusqu'au bout — session Firehouse « debut » (sans jeu), suivi (`tour` : un relevé, rend
    /// (Java vivant, Prism vivant) ; « vivant » toutes les 10 min), puis TOUJOURS « fin » (même si le suivi échoue :
    /// sinon les travaux de Firehouse attendraient 30 min), le verrou rendu, la partie oubliée. Temps NON compté.
    /// `horloge` : les secondes écoulées depuis le début (`Instant` en vrai ; simulée dans les tests).
    pub async fn mener_partie_minecraft<T, Fut, H, F>(&self, partie: &PartieMinecraft, tour: T, pause: Duration, mut horloge: H, a_la_fin: F) -> FinMinecraft
    where
        T: FnMut() -> Fut,
        Fut: std::future::Future<Output = Resultat<(bool, bool)>>,
        H: FnMut() -> u64 + Send,
        F: FnOnce(&FinMinecraft),
    {
        self.annoncer_session_sans_jeu("debut", "sans jeu").await;
        let r = self.suivre_minecraft(&partie.cle, tour, pause, &mut horloge).await;
        let secondes = horloge();
        let prism_reste = match &r {
            Ok((prism, java_vu)) => {
                // SV7 : une partie RÉUSSIE (Java vu) après un rangement : la copie de sécurité peut être effacée, sur un
                // « oui » de la personne (jamais seule).
                if *java_vu {
                    crate::serveurs_rangement::noter_partie_reussie(&self.dossier, &partie.cle);
                }
                *prism && partie.lance_par_frogtend
            }
            Err(e) => {
                self.journaliser(&format!("serveurs : suivi de la partie {} arrêté ({})", partie.cle, crate::serveurs::mot_erreur(e)));
                false
            }
        };
        let fin = FinMinecraft { secondes, prism_reste };
        // Dite à l'interface TOUT DE SUITE (elle relit la carte), sans attendre la réponse de Firehouse à « fin ».
        a_la_fin(&fin);
        if tokio::time::timeout(Duration::from_secs(90), self.annoncer_session_sans_jeu("fin", "sans jeu")).await.is_err() {
            self.journaliser(&format!("serveurs : session « fin » de la partie {} sans réponse en 90 s", partie.cle));
        }
        self.liberer_emulateur_seul(&partie.dossier);
        oublier_partie(&self.dossier);
        self.journaliser(&format!("serveurs : partie {} finie ({secondes} s, non comptée){}", partie.cle, if prism_reste { ", Prism resté ouvert" } else { "" }));
        fin
    }

    /// Le suivi : rend si Prism vivait au dernier relevé, et si un Java a été vu (`RegleFin::java_vu`).
    async fn suivre_minecraft<T, Fut, H>(&self, cle: &str, mut tour: T, pause: Duration, horloge: &mut H) -> Resultat<(bool, bool)>
    where
        H: FnMut() -> u64 + Send,
        T: FnMut() -> Fut,
        Fut: std::future::Future<Output = Resultat<(bool, bool)>>,
    {
        let mut regle = RegleFin::default();
        let mut dernier_vivant = horloge();
        loop {
            let (java, prism) = tour().await?;
            let t = horloge();
            let en_cours = regle.tour(java, prism, t);
            if let Some(c) = regle.changement() {
                self.journaliser(&format!("serveurs : partie {cle} : {c}"));
            }
            if !en_cours {
                return Ok((prism, regle.java_vu()));
            }
            if t.saturating_sub(dernier_vivant) >= INTERVALLE_VIVANT_S {
                self.journaliser(&format!("serveurs : partie {cle} toujours en cours ({t} s)"));
                self.annoncer_session_sans_jeu("vivant", "sans jeu").await;
                dernier_vivant = t;
            }
            tokio::time::sleep(pause).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vu(pid: u32, parent: Option<u32>, depart: u64, nom: &str, programme: Option<PathBuf>) -> ProcessusVu {
        ProcessusVu { pid, parent, depart, nom: nom.into(), programme }
    }

    /// Une installation Hikari de test dans un dossier temporaire : `prismlauncher.exe` (un fichier vide) et
    /// `instances\Hikari\`. Jamais la vraie.
    fn installation(d: &Path) -> PathBuf {
        let i = d.join("Hikari no Sekai");
        std::fs::create_dir_all(i.join("instances").join(INSTANCE_HIKARI)).unwrap();
        std::fs::write(i.join("prismlauncher.exe"), b"").unwrap();
        i
    }

    #[test]
    fn une_installation_complete_avec_ou_sans_barre_finale_est_prete() {
        let d = tempfile::tempdir().unwrap();
        let i = installation(d.path());
        let avec = format!("{}\\", i.display());
        assert_eq!(hikari_existant(Some(avec), "prismlauncher.exe"), EtatHikari::Pret(i.clone()));
        assert_eq!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Pret(i.clone()));
        assert_eq!(hikari_existant(Some(i.display().to_string()), "PrismLauncher.exe"), EtatHikari::Pret(i.clone()), "Windows : sans casse");
    }

    #[test]
    fn pas_de_cle_ou_une_valeur_vide_c_est_absent() {
        assert_eq!(hikari_existant(None, "prismlauncher.exe"), EtatHikari::Absent);
        assert_eq!(hikari_existant(Some(String::new()), "prismlauncher.exe"), EtatHikari::Absent);
        assert_eq!(hikari_existant(Some("   ".into()), "prismlauncher.exe"), EtatHikari::Absent);
    }

    #[test]
    fn un_chemin_douteux_ou_une_installation_incomplete_est_abimee() {
        let d = tempfile::tempdir().unwrap();
        let i = installation(d.path());
        for mauvais in [
            r"Hikari no Sekai\".to_string(),
            r"\Hikari".to_string(),
            r"C:Hikari".to_string(),
            r"\\serveur\partage\Hikari\".to_string(),
            r"//serveur/partage/Hikari".to_string(),
            format!(r"{}\..\Hikari no Sekai\", d.path().display()),
            format!(r"{}\.\Hikari no Sekai", d.path().display()),
            r"%APPDATA%\Hikari".to_string(),
            r"D:\".to_string(),
            r"C:\Windows\System32\".to_string(),
        ] {
            assert_eq!(hikari_existant(Some(mauvais.clone()), "prismlauncher.exe"), EtatHikari::Abime, "{mauvais}");
        }
        if let Some(u) = std::env::var_os("USERPROFILE") {
            assert_eq!(hikari_existant(Some(u.to_string_lossy().into_owned()), "prismlauncher.exe"), EtatHikari::Abime, "le dossier de l'utilisateur");
        }
        // Un dossier qui n'existe pas.
        assert_eq!(hikari_existant(Some(d.path().join("absent").display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        // Un autre nom de programme que le fichier présent.
        assert_eq!(hikari_existant(Some(i.display().to_string()), "autre.exe"), EtatHikari::Abime);
        // Un nom de programme qui n'est pas simple.
        assert_eq!(hikari_existant(Some(i.display().to_string()), r"..\prismlauncher.exe"), EtatHikari::Abime);
        // Le programme absent.
        std::fs::remove_file(i.join("prismlauncher.exe")).unwrap();
        assert_eq!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        // Le programme est un DOSSIER.
        std::fs::create_dir(i.join("prismlauncher.exe")).unwrap();
        assert_eq!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        std::fs::remove_dir(i.join("prismlauncher.exe")).unwrap();
        std::fs::write(i.join("prismlauncher.exe"), b"").unwrap();
        assert!(matches!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Pret(_)));
        // L'instance absente, ou un fichier à sa place.
        std::fs::remove_dir(i.join("instances").join(INSTANCE_HIKARI)).unwrap();
        assert_eq!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        std::fs::write(i.join("instances").join(INSTANCE_HIKARI), b"").unwrap();
        assert_eq!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
    }

    /// Un lien symbolique sur le chemin de l'installation : refusé (aucun processus lancé ; sans le droit de créer un
    /// lien sur ce PC, le contrôle est sauté et le dit).
    #[cfg(windows)]
    #[test]
    fn un_lien_sur_le_chemin_est_refuse() {
        let d = tempfile::tempdir().unwrap();
        let vrai = d.path().join("vrai");
        std::fs::create_dir_all(&vrai).unwrap();
        installation(&vrai);
        let lien = d.path().join("lien");
        if std::os::windows::fs::symlink_dir(&vrai, &lien).is_err() {
            eprintln!("lien impossible ici (droit de créer un lien absent) : contrôle sauté");
            return;
        }
        assert_eq!(hikari_existant(Some(lien.join("Hikari no Sekai").display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        assert!(matches!(hikari_existant(Some(vrai.join("Hikari no Sekai").display().to_string()), "prismlauncher.exe"), EtatHikari::Pret(_)));
        std::fs::remove_dir(&lien).unwrap();
    }

    /// I2 : une JONCTION (sans droits administrateur) à la place du dossier de l'installation, ou de `instances\Hikari` :
    /// abîmé. Précédent : `boutiques_pc::tests::un_programme_derriere_une_jonction_est_refuse`.
    #[cfg(windows)]
    #[test]
    fn une_jonction_sur_le_dossier_ou_sur_l_instance_est_refusee() {
        let jonction = |lien: &Path, cible: &Path| {
            crate::lancement::outil_sans_fenetre("cmd").args(["/C", "mklink", "/J"]).arg(lien).arg(cible).output().is_ok_and(|o| o.status.success())
        };
        let d = tempfile::tempdir().unwrap();
        // 1. Le dossier de l'installation est une jonction.
        let vrai = d.path().join("vrai");
        std::fs::create_dir_all(&vrai).unwrap();
        let i = installation(&vrai);
        let lien = d.path().join("Hikari jonction");
        assert!(jonction(&lien, &i), "jonction impossible ici");
        assert!(crate::garde::est_un_lien(&lien));
        assert_eq!(hikari_existant(Some(lien.display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        assert!(matches!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Pret(_)));
        std::fs::remove_dir(&lien).unwrap();
        // 2. `instances\Hikari` est une jonction vers un autre dossier.
        let autre = d.path().join("ailleurs");
        std::fs::create_dir_all(&autre).unwrap();
        std::fs::remove_dir(i.join("instances").join(INSTANCE_HIKARI)).unwrap();
        assert!(jonction(&i.join("instances").join(INSTANCE_HIKARI), &autre));
        assert_eq!(hikari_existant(Some(i.display().to_string()), "prismlauncher.exe"), EtatHikari::Abime);
        std::fs::remove_dir(i.join("instances").join(INSTANCE_HIKARI)).unwrap();
        assert!(autre.is_dir(), "la cible d'une jonction n'est jamais touchée");
    }

    /// Le lecteur est vérifié FIXE avant tout accès au disque (jamais un lecteur réseau ou absent qui bloquerait).
    #[cfg(windows)]
    #[test]
    fn un_lecteur_absent_ou_non_fixe_est_refuse_avant_tout_acces() {
        let d = tempfile::tempdir().unwrap();
        let lettre = d.path().to_string_lossy().chars().next().unwrap();
        assert!(lecteur_fixe(lettre));
        let absente = ('D'..='Z').rev().find(|l| !Path::new(&format!("{l}:\\")).exists()).expect("une lettre libre");
        assert!(!lecteur_fixe(absente));
        assert_eq!(hikari_existant(Some(format!(r"{absente}:\Hikari no Sekai")), "prismlauncher.exe"), EtatHikari::Abime);
    }

    #[test]
    fn deja_ouvert_prism_seul_ou_libre_selon_un_releve() {
        let d = tempfile::tempdir().unwrap();
        let i = installation(d.path());
        let pret = || EtatHikari::Pret(i.clone());
        let prism = vu(100, Some(1), 10, "prismlauncher.exe", Some(i.join("prismlauncher.exe")));
        let java_dossier = vu(101, Some(100), 11, "javaw.exe", Some(i.join("java").join("java-runtime-epsilon").join("bin").join("javaw.exe")));
        let java_systeme = vu(102, Some(100), 12, "javaw.exe", Some(PathBuf::from(r"C:\Program Files\Java\bin\javaw.exe")));
        let java_etranger = vu(103, Some(5), 12, "java.exe", Some(PathBuf::from(r"C:\Program Files\Java\bin\java.exe")));
        let autre = vu(104, None, 1, "explorer.exe", Some(PathBuf::from(r"C:\Windows\explorer.exe")));
        assert_eq!(avec_processus(pret(), &[autre.clone()], "prismlauncher.exe"), pret(), "libre");
        assert_eq!(avec_processus(pret(), &[autre.clone(), java_etranger.clone()], "prismlauncher.exe"), pret(), "un Java d'ailleurs ne compte pas");
        assert_eq!(avec_processus(pret(), &[prism.clone()], "prismlauncher.exe"), EtatHikari::PrismSeul(i.clone()));
        assert_eq!(avec_processus(pret(), &[prism.clone(), java_dossier.clone()], "prismlauncher.exe"), EtatHikari::DejaOuvert(i.clone()));
        assert_eq!(avec_processus(pret(), &[java_dossier.clone()], "prismlauncher.exe"), EtatHikari::DejaOuvert(i.clone()), "Prism fermé, le jeu ouvert");
        assert_eq!(avec_processus(pret(), &[prism.clone(), java_systeme.clone()], "prismlauncher.exe"), EtatHikari::DejaOuvert(i.clone()), "un Java lancé par Prism");
        // Un Java né AVANT ce Prism (numéro de parent repris) n'en vient pas.
        let ancien = vu(105, Some(100), 5, "javaw.exe", Some(PathBuf::from(r"C:\Java\javaw.exe")));
        assert_eq!(avec_processus(pret(), &[prism.clone(), ancien], "prismlauncher.exe"), EtatHikari::PrismSeul(i.clone()));
        // Un état autre que prêt n'est jamais changé.
        assert_eq!(avec_processus(EtatHikari::Abime, &[prism.clone()], "prismlauncher.exe"), EtatHikari::Abime);
        assert_eq!(avec_processus(EtatHikari::Absent, &[prism], "prismlauncher.exe"), EtatHikari::Absent);
        // Frogtend lui-même, rangé dans le dossier et nommé javaw.exe, n'ouvre jamais la partie.
        let moi = vu(std::process::id(), None, 1, "javaw.exe", Some(i.join("javaw.exe")));
        assert_eq!(avec_processus(pret(), &[moi], "prismlauncher.exe"), pret());
    }

    #[test]
    fn la_detection_lit_la_cle_construite_depuis_l_appid_et_jamais_sans_detection_servie() {
        let d = tempfile::tempdir().unwrap();
        let i = installation(d.path());
        let p = ProgrammeServeur { programme: "prismlauncher.exe".into(), appid_existant: Some("{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}".into()), ..Default::default() };
        let lu = std::sync::Mutex::new(Vec::new());
        let valeur = format!("{}\\", i.display());
        let lire = |c: &str, v: &str| {
            lu.lock().unwrap().push((c.to_string(), v.to_string()));
            Some(valeur.clone())
        };
        assert_eq!(detecter(&p, &lire, &Vec::new), EtatHikari::Pret(i.clone()));
        assert_eq!(
            lu.lock().unwrap().as_slice(),
            [(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}_is1".to_string(), "InstallLocation".to_string())]
        );
        let releve = || vec![vu(7, None, 1, "javaw.exe", Some(i.join("java").join("javaw.exe")))];
        assert_eq!(detecter(&p, &lire, &releve), EtatHikari::DejaOuvert(i.clone()));
        assert_eq!(detecter(&p, &|_: &str, _: &str| None, &Vec::new), EtatHikari::Absent);
        // Un AppId abîmé (cache modifié) : revalidé avant de construire la clé, jamais lu.
        let jamais_lu = |_: &str, _: &str| -> Option<String> { panic!("jamais lu avec un AppId douteux") };
        let douteux = ProgrammeServeur { appid_existant: Some(r"x}_is1\..\Run\{".into()), ..p.clone() };
        // SV6 : sans détection servie (ou un AppId douteux), l'état est INCONNU — jamais « absent » (rien d'installé).
        assert_eq!(detecter(&douteux, &jamais_lu, &Vec::new), EtatHikari::Inconnu);
        let sans = ProgrammeServeur { appid_existant: None, ..p.clone() };
        let jamais = |_: &str, _: &str| -> Option<String> { panic!("jamais lu sans détection servie") };
        assert_eq!(detecter(&sans, &jamais, &Vec::new), EtatHikari::Inconnu);
        // SV6 : l'absence n'est prouvée que par la clé lue et introuvable.
        let cles = std::sync::Mutex::new(Vec::new());
        let existe = |c: &str| {
            cles.lock().unwrap().push(c.to_string());
            Some(false)
        };
        assert_eq!(prouver_absence(EtatHikari::Absent, &p, &existe), EtatHikari::Absent);
        assert_eq!(cles.lock().unwrap().as_slice(), [r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}_is1".to_string()]);
        assert_eq!(prouver_absence(EtatHikari::Absent, &p, &|_: &str| Some(true)), EtatHikari::Abime, "clé présente sans dossier");
        assert_eq!(prouver_absence(EtatHikari::Absent, &p, &|_: &str| None), EtatHikari::Inconnu, "registre muet");
        let jamais_vue = |_: &str| -> Option<bool> { panic!("jamais lue sans AppId sûr") };
        assert_eq!(prouver_absence(EtatHikari::Absent, &sans, &jamais_vue), EtatHikari::Inconnu);
        assert_eq!(prouver_absence(EtatHikari::Absent, &douteux, &jamais_vue), EtatHikari::Inconnu);
        assert_eq!(prouver_absence(EtatHikari::Pret(i.clone()), &p, &jamais_vue), EtatHikari::Pret(i.clone()), "un autre état passe tel quel");
    }

    #[test]
    fn la_commande_construite_est_exacte_avec_le_dossier_de_travail() {
        let p = ProgrammeServeur { programme: "prismlauncher.exe".into(), arguments: vec!["--launch".into(), "Hikari".into(), "--server".into(), "mc1.hikari-no-sekai.fr:25565".into()], ..Default::default() };
        let l = lanceur(&p, Path::new(r"D:\Jeux\Hikari no Sekai"));
        assert_eq!(l.programme, r"D:\Jeux\Hikari no Sekai\prismlauncher.exe");
        assert_eq!(l.arguments, ["--launch", "Hikari", "--server", "mc1.hikari-no-sekai.fr:25565"]);
        assert_eq!(l.dossier, r"D:\Jeux\Hikari no Sekai");
    }

    /// I1 (expert lancement) : un Java bref (le pré-lancement `hikari-lanceur.jar`), puis une longue mise à jour de Prism
    /// sans Java, puis le Java du jeu : la partie n'a jamais fini.
    #[test]
    fn un_pre_lancement_court_puis_une_longue_mise_a_jour_ne_finissent_jamais_la_partie() {
        let mut r = RegleFin::default();
        assert!(r.tour(false, true, 0));
        for t in (10..=30).step_by(2) {
            assert!(r.tour(true, true, t), "pré-lancement à {t} s");
        }
        for t in (32..=160).step_by(2) {
            assert!(r.tour(false, true, t), "mise à jour de Prism sans Java à {t} s");
        }
        assert!(r.tour(true, true, 162), "le Java du jeu");
        // Le Java du jeu reste 120 s : il compte comme « vu » ; ensuite la grâce de 60 s s'applique.
        assert!(r.tour(true, true, 282));
        assert!(r.tour(false, true, 300));
        assert!(r.tour(false, true, 341));
        assert!(!r.tour(false, true, 342), "grâce de 60 s passée après un Java vu");
        // Un Java bref puis Prism fermé : fin (la règle d'avant le 1er Java vu).
        let mut r = RegleFin::default();
        assert!(r.tour(true, true, 0));
        assert!(!r.tour(false, false, 5));
    }

    #[test]
    fn la_regle_de_fin() {
        // Avant le 1er Java : en cours tant que Prism vit (connexion Microsoft, Java téléchargé).
        let mut r = RegleFin::default();
        assert!(r.tour(false, true, 0));
        assert!(r.tour(false, true, 600), "la connexion Microsoft peut durer");
        assert!(!r.tour(false, false, 601), "Prism fermé avant tout Java : fin");
        // Java vu (120 s de suite), puis tous fermés : 60 s de grâce ; un nouveau Java relance.
        let mut r = RegleFin::default();
        assert!(r.tour(false, true, 0));
        assert!(r.tour(true, true, 5), "hikari-lanceur.jar");
        assert_eq!(r.changement().as_deref(), Some("java apparu à 5 s"));
        assert!(r.tour(false, true, 10));
        assert_eq!(r.changement().as_deref(), Some("java disparu à 10 s"));
        assert!(r.tour(true, true, 64), "le jeu");
        assert!(r.tour(true, true, 184));
        assert_eq!(r.changement().as_deref(), Some("java vivant depuis 120 s à 184 s : jeu lancé"));
        assert!(r.changement().is_none(), "une seule fois");
        assert!(r.tour(true, false, 3000), "en cours tant qu'un Java vit, même Prism fermé");
        assert!(r.tour(false, true, 3001));
        assert!(r.tour(true, true, 3030), "un nouveau Java pendant la grâce relance");
        assert!(r.tour(false, true, 3031));
        assert!(r.tour(false, true, 3089));
        assert!(!r.tour(false, true, 3090), "la grâce passée : fin MÊME si Prism reste ouvert");
        // Java vu puis fermé, et Prism fermé : fin tout de suite (plus rien ne relance de Java).
        let mut r = RegleFin::default();
        assert!(r.tour(true, true, 0));
        assert!(r.tour(true, true, 120));
        assert!(!r.tour(false, false, 122));
        // Le premier relevé : rien du tout (Prism déjà refermé) → fin.
        assert!(!RegleFin::default().tour(false, false, 0));
        // Les noms d'un relevé.
        let noms = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(java_et_prism(&noms(&["PrismLauncher.exe", "JAVAW.EXE"]), "prismlauncher.exe"), (true, true));
        assert_eq!(java_et_prism(&noms(&["java.exe"]), "prismlauncher.exe"), (true, false));
        assert_eq!(java_et_prism(&noms(&["prismlauncher.exe", "javaws.exe", "conhost.exe"]), "prismlauncher.exe"), (false, true));
        assert_eq!(java_et_prism(&[], "prismlauncher.exe"), (false, false));
    }

    #[test]
    fn l_id_de_la_partie_est_stable_et_jamais_celui_d_un_jeu_steam() {
        let id = crate::serveurs::id_partie_serveur("minecraft-hikari");
        assert_eq!(id, crate::ludotheque::id_boutique("serveur", "minecraft-hikari"));
        assert_eq!(id, crate::serveurs::id_partie_serveur("minecraft-hikari"), "stable");
        assert!(id < 0, "négatif : jamais une fiche de Firehouse");
        assert_ne!(id, crate::ludotheque::id_boutique("steam", "minecraft-hikari"));
        assert_ne!(id, crate::ludotheque::id_boutique("steam", "1623730"));
        assert_ne!(id, crate::serveurs::id_partie_serveur("palworld"));
    }

    // --- La partie, de bout en bout, sans aucun vrai processus (lancement et relevés simulés) ---

    use crate::coffre::CoffreMemoire;
    use crate::noyau::Connexion;
    use httpmock::prelude::*;
    use serde_json::json;

    /// Un Noyau relié à un faux Firehouse qui sert la liste simulée (Minecraft allumé) et la recette RÉELLE de Minecraft.
    async fn noyau_firehouse(d: &Path, m: &MockServer) -> (Noyau, String) {
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs");
            t.status(200).body(crate::serveurs::REPONSE_SIMULEE);
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/minecraft-hikari/client");
            t.status(200).body(crate::serveurs::RECETTE_SIMULEE_MINECRAFT);
        });
        m.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/serveurs/palworld/client");
            t.status(404).json_body(json!({"ok": false, "code": "introuvable"}));
        });
        let n = Noyau::nouveau(d, Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, Some("jeton-test")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: m.base_url(), simule: false }).await.unwrap();
        n.serveurs().await.unwrap();
        (n, id)
    }

    #[tokio::test]
    async fn jouer_lance_prism_en_place_puis_la_session_finit_meme_si_le_suivi_echoue() {
        let m = MockServer::start();
        let debut = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session").json_body(json!({"etat": "debut"}));
            t.status(200).json_body(json!({"ok": true, "session": null}));
        });
        let fin = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session").json_body(json!({"etat": "fin"}));
            t.status(200).json_body(json!({"ok": true}));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, profil) = noyau_firehouse(&d.path().join("donnees"), &m).await;
        let i = installation(d.path());
        let valeur = format!("{}\\", i.display());
        let lire = move |_: &str, _: &str| Some(valeur.clone());
        // L'état : prêt (registre et relevé simulés).
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", lire.clone(), absente, Vec::new).await.unwrap(), EtatHikari::Pret(i.clone()));
        // Pas de programme pour Palworld (recette absente) ; une clé douteuse ; un autre profil.
        assert!(matches!(n.serveur_etat_minecraft(&profil, "palworld", lire.clone(), absente, Vec::new).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.serveur_etat_minecraft(&profil, "../x", lire.clone(), absente, Vec::new).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.serveur_etat_minecraft("autre", "minecraft-hikari", lire.clone(), absente, Vec::new).await, Err(Erreur::Perimee(_))));
        // Jouer : la commande exacte, sans shell, dossier de travail = l'installation.
        let lance = std::sync::Mutex::new(None);
        let partie = n
            .serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |l: &Lanceur| {
                *lance.lock().unwrap() = Some(l.clone());
                Ok(4_000_000_000)
            })
            .await
            .unwrap();
        let l = lance.lock().unwrap().clone().unwrap();
        assert_eq!(l.programme, i.join("prismlauncher.exe").to_string_lossy());
        assert_eq!(l.arguments, ["--launch", "Hikari", "--server", "mc1.hikari-no-sekai.fr:25565"]);
        assert_eq!(l.dossier, i.to_string_lossy());
        assert!(partie.lance_par_frogtend && partie.pid == 4_000_000_000);
        // Pendant la partie : la partie est connue, aucune autre partie ni émulateur seul, ni changement de profil.
        assert_eq!(partie_en_cours(&n.dossier).map(|p| (p.cle, p.id)), Some(("minecraft-hikari".to_string(), crate::serveurs::id_partie_serveur("minecraft-hikari"))));
        assert!(matches!(n.commencer_lancement(), Err(Erreur::Refus(m)) if m.contains("Minecraft est en cours")));
        assert!(matches!(n.refuser_si_emulateur_seul("change de profil"), Err(Erreur::Refus(m)) if m.contains("Minecraft est en cours")));
        let deux = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |_: &Lanceur| -> Resultat<u32> { panic!("jamais deux") }).await;
        assert!(matches!(deux, Err(Erreur::Refus(_))));
        // Le suivi échoue : la session finit quand même, le verrou est rendu, la partie oubliée.
        let f = n.mener_partie_minecraft(&partie, || async { Err::<(bool, bool), _>(Erreur::Disque("relevé impossible".into())) }, Duration::from_millis(1), horloge(1), |_: &FinMinecraft| {}).await;
        assert!(!f.prism_reste);
        debut.assert_hits(1);
        fin.assert_hits(1);
        assert!(partie_en_cours(&n.dossier).is_none());
        assert!(n.commencer_lancement().is_ok() && n.emulateur_seul_nom().is_none());
        // Le journal : la clé, des mots, des nombres — jamais le dossier, la commande ni l'adresse.
        let journal = std::fs::read_to_string(d.path().join("donnees").join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : jouer minecraft-hikari → lancé en place"), "{journal}");
        assert!(journal.contains("serveurs : partie minecraft-hikari finie"), "{journal}");
        for interdit in ["Hikari no Sekai", "prismlauncher", "mc1.", "25565", "--launch", "InstallLocation", "temp-tests", r"\"] {
            assert!(!journal.lines().filter(|l| l.contains("serveurs")).any(|l| l.contains(interdit)), "{interdit} : {journal}");
        }
    }

    #[tokio::test]
    async fn une_partie_suivie_finit_par_la_regle_et_dit_si_prism_reste_ouvert() {
        let m = MockServer::start();
        let vivant = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session").json_body(json!({"etat": "vivant"}));
            t.status(200).json_body(json!({"ok": true}));
        });
        let session = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session");
            t.status(200).json_body(json!({"ok": true}));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, profil) = noyau_firehouse(&d.path().join("donnees"), &m).await;
        let i = installation(d.path());
        let valeur = i.display().to_string();
        let lire = move |_: &str, _: &str| Some(valeur.clone());
        let lancer = |pid: u32| move |_: &Lanceur| -> Resultat<u32> { Ok(pid) };
        // 1. Prism seul (connexion), puis Java, puis Java ET Prism fermés : fin tout de suite, Prism pas resté.
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, lancer(4_000_000_001)).await.unwrap();
        let f = n.mener_partie_minecraft(&partie, suite(&[(false, true), (true, true), (false, false)]), Duration::from_millis(1), horloge(10), |_: &FinMinecraft| {}).await;
        assert!(!f.prism_reste);
        session.assert_hits(2);
        // 2. Java fermé, Prism resté ouvert : la grâce passée (horloge simulée, 30 s par relevé), fin MÊME si Prism
        // reste ouvert ; ouvert par Frogtend → dit à l'interface. Une partie longue : « vivant » toutes les 10 min.
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, lancer(4_000_000_002)).await.unwrap();
        let mut releves = vec![(false, true), (true, true)];
        releves.extend(std::iter::repeat_n((true, true), 40));
        releves.extend([(false, true), (false, true), (false, true), (false, true)]);
        let reste = std::sync::Arc::new(std::sync::Mutex::new(releves.clone().into_iter()));
        let r2 = reste.clone();
        let f = n.mener_partie_minecraft(&partie, move || { let r = r2.clone(); async move { Ok(r.lock().unwrap().next().expect("la partie aurait dû finir")) } }, Duration::from_millis(1), horloge(30), |_: &FinMinecraft| {}).await;
        assert!(f.prism_reste, "Prism ouvert par Frogtend, resté ouvert");
        assert_eq!(reste.lock().unwrap().len(), 2, "fin au 2e relevé sans Java (60 s de grâce écoulées), jamais avant");
        assert!(vivant.hits() >= 2, "« vivant » pendant une partie de plus de 20 min");
        // 3. Un Java revenu pendant la grâce (le jeu après le pré-lancement) relance la partie.
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, lancer(4_000_000_003)).await.unwrap();
        let seq = [(true, true), (true, true), (true, true), (true, true), (true, true), (false, true), (true, true), (false, true), (false, true), (false, true)];
        let reste = std::sync::Arc::new(std::sync::Mutex::new(seq.to_vec().into_iter()));
        let r3 = reste.clone();
        let f = n.mener_partie_minecraft(&partie, move || { let r = r3.clone(); async move { Ok(r.lock().unwrap().next().expect("fin attendue")) } }, Duration::from_millis(1), horloge(30), |_: &FinMinecraft| {}).await;
        assert!(f.prism_reste && reste.lock().unwrap().len() == 1, "fin à la grâce passée après le 2e Java");
        // 4. Reprise : Minecraft déjà ouvert (un Java de l'installation) ; ▶ Jouer refusé, rien n'est lancé ; reprendre
        // suit sans relancer ; Prism resté ouvert n'est JAMAIS signalé (Frogtend ne l'a pas ouvert).
        let java = i.join("java").join("javaw.exe");
        let releve = move || vec![vu(4242, None, 1, "javaw.exe", Some(java.clone())), vu(4241, None, 1, "prismlauncher.exe", Some(PathBuf::from("x")))];
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", lire.clone(), absente, releve.clone()).await.unwrap().mot(), "deja_ouvert");
        let jamais = |_: &Lanceur| -> Resultat<u32> { panic!("jamais lancé") };
        assert!(matches!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), releve.clone(), jamais).await, Err(Erreur::Refus(_))));
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", true, false, lire.clone(), releve.clone(), jamais).await.unwrap();
        assert!(!partie.lance_par_frogtend && partie.pid == 4242);
        let f = n.mener_partie_minecraft(&partie, suite(&[(true, true), (true, true), (true, true), (true, true), (true, true), (false, true), (false, true), (false, true)]), Duration::from_millis(1), horloge(30), |_: &FinMinecraft| {}).await;
        assert!(!f.prism_reste, "reprise : Prism n'a pas été ouvert par Frogtend");
        // Reprendre quand rien n'est ouvert : refusé.
        assert!(matches!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", true, false, lire.clone(), Vec::new, jamais).await, Err(Erreur::Refus(_))));
        // 5. Prism seul : refusé, avec le message prévu.
        let prism = i.join("prismlauncher.exe");
        let seul = move || vec![vu(5000, None, 1, "prismlauncher.exe", Some(prism.clone()))];
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", lire.clone(), absente, seul.clone()).await.unwrap().mot(), "prism_seul");
        match n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), seul, jamais).await {
            Err(Erreur::Refus(m)) => assert_eq!(m, PRISM_SEUL),
            autre => panic!("{autre:?}"),
        }
        // 6. Une partie suivie par le menu en jeu, ou un lancement qui se prépare : refusé, rien de lancé, rien de réservé.
        assert!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, true, lire.clone(), Vec::new, jamais).await.is_err());
        assert!(partie_en_cours(&n.dossier).is_none(), "réservation rendue après un refus");
        let lancement = n.commencer_lancement().unwrap();
        assert!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, jamais).await.is_err());
        drop(lancement);
        // 7. Un lancement qui échoue : rien ne reste réservé ni verrouillé.
        assert!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |_: &Lanceur| Err(Erreur::Disque("x".into()))).await.is_err());
        assert!(partie_en_cours(&n.dossier).is_none() && n.emulateur_seul_nom().is_none());
        // 8. Absent, abîmé : refusés.
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", |_: &str, _: &str| None, absente, Vec::new).await.unwrap(), EtatHikari::Absent);
        // SV6 : sans InstallLocation mais avec la clé présente : abîmé ; registre muet : inconnu (jamais « absent »).
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", |_: &str, _: &str| None, |_: &str| Some(true), Vec::new).await.unwrap(), EtatHikari::Abime);
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", |_: &str, _: &str| None, |_: &str| None, Vec::new).await.unwrap(), EtatHikari::Inconnu);
        assert!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, |_: &str, _: &str| None, Vec::new, jamais).await.is_err());
        let abime = |_: &str, _: &str| Some(r"\\serveur\partage\Hikari".to_string());
        assert_eq!(n.serveur_etat_minecraft(&profil, "minecraft-hikari", abime, absente, Vec::new).await.unwrap(), EtatHikari::Abime);
    }

    /// I3 : un lancement impossible ne montre jamais le dossier (le nom du compte) ; un refus « droits administrateur »
    /// passe tel quel. I1/M1 : un émulateur déjà ouvert seul est nommé, jamais « Minecraft est en cours ».
    #[tokio::test]
    async fn les_refus_au_lancement_ne_montrent_aucun_chemin_et_nomment_l_emulateur_ouvert() {
        let m = MockServer::start();
        let d = tempfile::tempdir().unwrap();
        let (n, profil) = noyau_firehouse(&d.path().join("donnees"), &m).await;
        let i = installation(d.path());
        let valeur = i.display().to_string();
        let lire = move |_: &str, _: &str| Some(valeur.clone());
        let chemin = i.join("prismlauncher.exe").display().to_string();
        let c2 = chemin.clone();
        match n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, move |_: &Lanceur| Err(Erreur::Disque(format!("Impossible de lancer « {c2} » (os error 2)."))) ).await {
            Err(e) => {
                let texte = format!("{e:?}");
                assert!(texte.contains("Prism Launcher n'a pas pu s'ouvrir."), "{texte}");
                assert!(!texte.contains(&chemin) && !texte.contains("temp-tests") && !texte.contains("Hikari no Sekai"), "{texte}");
            }
            Ok(_) => panic!("refusé attendu"),
        }
        let journal = std::fs::read_to_string(d.path().join("donnees").join("journal.txt")).unwrap();
        assert!(journal.contains("serveurs : jouer minecraft-hikari → lancement impossible"), "{journal}");
        let admin = Erreur::Refus("Ce jeu demande les droits administrateur : Frogtend ne les prend pas tout seul.".into());
        let a2 = || Erreur::Refus("Ce jeu demande les droits administrateur : Frogtend ne les prend pas tout seul.".into());
        assert_eq!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, move |_: &Lanceur| Err(a2())).await.unwrap_err(), admin);
        // Un émulateur ouvert seul : il est nommé, et rien n'est réservé.
        n.marquer_emulateur_seul(&d.path().join("Eden"), "Eden", false).unwrap();
        match n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |_: &Lanceur| -> Resultat<u32> { panic!("jamais") }).await {
            Err(Erreur::Refus(m)) => assert_eq!(m, "Eden est déjà ouvert seul : ferme-le d'abord."),
            autre => panic!("{autre:?}"),
        }
        assert!(partie_en_cours(&n.dossier).is_none(), "réservation rendue");
        assert!(matches!(n.commencer_lancement(), Err(Erreur::Refus(m)) if m.contains("Eden est ouvert seul")));
        n.liberer_emulateur_seul(&d.path().join("Eden"));
    }

    /// Reprise : le programme choisi (numéro ET heure de départ) doit être le même au début du suivi ; sinon refusé, et
    /// tout est rendu. La reprise est permise même si le serveur n'est plus allumé (seul « ▶ Jouer » l'exige).
    #[tokio::test]
    async fn la_reprise_garde_le_depart_choisi_et_marche_serveur_eteint() {
        let m = MockServer::start();
        let d = tempfile::tempdir().unwrap();
        let (n, profil) = noyau_firehouse(&d.path().join("donnees"), &m).await;
        let i = installation(d.path());
        let valeur = i.display().to_string();
        let lire = move |_: &str, _: &str| Some(valeur.clone());
        let java = i.join("java").join("javaw.exe");
        let j2 = java.clone();
        let releve = move || vec![vu(4242, None, 77, "javaw.exe", Some(j2.clone()))];
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", true, false, lire.clone(), releve.clone(), |_: &Lanceur| -> Resultat<u32> { panic!("jamais") }).await.unwrap();
        assert_eq!(partie.depart, Some((4242, 77)));
        assert!(n.verifier_reprise(&partie, &releve()).is_ok());
        // Le numéro repris par un autre programme (autre heure) : refusé, tout est rendu.
        let autre = vec![vu(4242, None, 99, "javaw.exe", Some(java.clone()))];
        assert!(matches!(n.verifier_reprise(&partie, &autre), Err(Erreur::Refus(_))));
        assert!(partie_en_cours(&n.dossier).is_none() && n.emulateur_seul_nom().is_none());
        // Serveur éteint : la reprise reste permise ; « ▶ Jouer » est refusé.
        let mut l = n.liste_vue(&n.session().await.unwrap().dossier);
        for s in &mut l {
            s.statut = "arrete".into();
        }
        crate::serveurs::poser_liste_pour_test(&n.session().await.unwrap().dossier, l);
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", true, false, lire.clone(), releve.clone(), |_: &Lanceur| -> Resultat<u32> { panic!("jamais") }).await;
        assert!(partie.is_ok(), "{partie:?}");
        n.liberer_emulateur_seul(&i);
        oublier_partie(&n.dossier);
        assert!(n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |_: &Lanceur| -> Resultat<u32> { panic!("jamais") }).await.is_err());
    }

    /// La fin est dite à l'interface AVANT d'attendre la réponse de Firehouse à « fin » ; un échec de session est noté
    /// « (sans jeu) », jamais « (émulateur ouvert seul) » ; les changements de Java sont au journal.
    #[tokio::test]
    async fn la_fin_est_dite_avant_la_reponse_de_firehouse_et_le_journal_dit_sans_jeu() {
        let m = MockServer::start();
        let fin = m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session").json_body(json!({"etat": "fin"}));
            t.status(503).json_body(json!({"ok": false}));
        });
        m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session");
            t.status(503).json_body(json!({"ok": false}));
        });
        let d = tempfile::tempdir().unwrap();
        let (n, profil) = noyau_firehouse(&d.path().join("donnees"), &m).await;
        let i = installation(d.path());
        let valeur = i.display().to_string();
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, move |_: &str, _: &str| Some(valeur.clone()), Vec::new, |_: &Lanceur| Ok(4_000_000_009)).await.unwrap();
        let dite = std::sync::Mutex::new(None);
        let f = n
            .mener_partie_minecraft(&partie, suite(&[(true, true), (false, false)]), Duration::from_millis(1), horloge(10), |x: &FinMinecraft| {
                *dite.lock().unwrap() = Some((x.clone(), fin.hits()));
            })
            .await;
        assert_eq!(dite.lock().unwrap().clone(), Some((f, 0)), "dite une fois, avant « fin »");
        assert_eq!(fin.hits(), 1);
        let journal = std::fs::read_to_string(d.path().join("donnees").join("journal.txt")).unwrap();
        assert!(journal.contains("session « debut » (sans jeu)") && journal.contains("session « fin » (sans jeu)"), "{journal}");
        assert!(!journal.contains("émulateur ouvert seul"), "{journal}");
        assert!(journal.contains("serveurs : partie minecraft-hikari : java apparu à 20 s") && journal.contains("java disparu à 30 s"), "{journal}");
    }

    /// Pendant un changement de profil, ni émulateur seul ni Minecraft ne s'ouvre (le verrou est refusé).
    #[tokio::test]
    async fn rien_ne_s_ouvre_pendant_un_changement_de_profil() {
        let m = MockServer::start();
        let d = tempfile::tempdir().unwrap();
        let (n, profil) = noyau_firehouse(&d.path().join("donnees"), &m).await;
        let i = installation(d.path());
        let valeur = i.display().to_string();
        let changement = n.changer_de_profil(false, "change de profil").unwrap();
        assert!(matches!(n.marquer_emulateur_seul(&d.path().join("Eden"), "Eden", false), Err(Erreur::Refus(m)) if m.contains("profil")));
        let r = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, move |_: &str, _: &str| Some(valeur.clone()), Vec::new, |_: &Lanceur| -> Resultat<u32> { panic!("jamais") }).await;
        assert!(r.is_err());
        assert!(partie_en_cours(&n.dossier).is_none() && n.emulateur_seul_nom().is_none());
        drop(changement);
    }

    /// SV6 : la clé de désinstallation lue et introuvable (absence prouvée).
    fn absente(_: &str) -> Option<bool> {
        Some(false)
    }

    /// Une horloge simulée : `pas` secondes de plus à chaque lecture.
    fn horloge(pas: u64) -> impl FnMut() -> u64 {
        let mut t = 0;
        move || {
            t += pas;
            t
        }
    }

    /// SV7 : seule une partie RÉUSSIE (Java vu `JAVA_VU_S`) rend la copie de sécurité d'un rangement fini effaçable —
    /// une partie trop courte (pré-lancement, connexion) ne compte pas ; jamais rien d'effacé ici.
    #[tokio::test]
    async fn sv7_une_partie_reussie_rend_la_copie_effacable() {
        let m = MockServer::start();
        m.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/session");
            t.status(200).json_body(json!({"ok": true}));
        });
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        let (n, profil) = noyau_firehouse(&donnees, &m).await;
        let i = installation(d.path());
        let valeur = i.display().to_string();
        let lire = move |_: &str, _: &str| Some(valeur.clone());
        let note = crate::serveurs_rangement::note_pour_test("minecraft-hikari", crate::serveurs_rangement::Etape::Fini, &d.path().join("Jeux"), &d.path().join("Ancien"));
        let abri = PathBuf::from(&note.abri);
        std::fs::create_dir_all(&abri).unwrap();
        crate::serveurs_rangement::poser_note_pour_test(&donnees, &note);
        let effacable = || crate::serveurs_rangement::note(&donnees, "minecraft-hikari").unwrap().partie_reussie;
        // Une partie courte (Java 10 s) : pas réussie.
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |_: &Lanceur| Ok(4_000_000_011)).await.unwrap();
        n.mener_partie_minecraft(&partie, suite(&[(false, true), (true, true), (false, false)]), Duration::from_millis(1), horloge(10), |_: &FinMinecraft| {}).await;
        assert!(!effacable());
        // Java vivant 120 s et plus : réussie.
        let partie = n.serveur_jouer_minecraft(&profil, "minecraft-hikari", false, false, lire.clone(), Vec::new, |_: &Lanceur| Ok(4_000_000_012)).await.unwrap();
        n.mener_partie_minecraft(&partie, suite(&[(true, true), (true, true), (true, true), (true, true), (true, true), (false, false)]), Duration::from_millis(1), horloge(30), |_: &FinMinecraft| {}).await;
        assert!(effacable());
        assert!(abri.is_dir(), "jamais effacée par la partie");
    }

    /// Une suite de relevés simulés (Java vivant, Prism vivant) ; au-delà, le test échoue (la partie aurait dû finir).
    fn suite(l: &[(bool, bool)]) -> impl FnMut() -> std::future::Ready<Resultat<(bool, bool)>> {
        let mut it = l.to_vec().into_iter();
        move || std::future::ready(Ok(it.next().expect("la partie aurait dû finir")))
    }

    /// LECTURE SEULE, sur la vraie installation de ce PC (jamais lancée) : la détection par la clé servie. À lancer
    /// SEUL, par son nom exact. Ne dit au terminal que l'état, jamais le chemin.
    #[test]
    #[ignore]
    fn essai_detection_reelle_en_lecture_seule() {
        let corps: serde_json::Value = serde_json::from_str(crate::serveurs::RECETTE_SIMULEE_MINECRAFT).unwrap();
        let crate::serveurs::RecetteLue::Programme(p) = crate::serveurs::lire_recette(corps.to_string().as_bytes(), "minecraft-hikari") else { panic!("forme") };
        let e = detecter(&p, &crate::registre::lire_texte_hkcu, &crate::lancement::releve_complet);
        println!("état détecté : {}", e.mot());
    }
}
