//! Le noyau : les profils de ce PC, le profil ouvert et sa ludothèque.
//!
//! Tout ce qui a été reçu pour un profil vit dans SON dossier (`profils/<id>/`) et dans SA session. Fermer ou
//! changer de profil jette la session : rien n'en reste en mémoire pour le suivant.

use crate::coffre::Coffre;
use crate::erreurs::{Erreur, Resultat};
use crate::firehouse::{origine, Client, Reponse};
use crate::ludotheque::{lire_page, lire_plateformes, Cache, Filtre, JeuResume, Liste, Plateforme};
use crate::profils::{Profils, ProfilVisible};
use crate::source::{Image, Source};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Les visuels d'un jeu que Frogtend demande en plus de la jaquette (types du contrat 1.6).
pub const SORTES_VISUELS: &[&str] =
    &["fond", "capture", "ecran_titre", "logo", "boite_3d", "cartouche", "cartouche_3d", "dos", "tranche", "autre_image"];

/// Garde-fou : jamais plus de pages que ça pour une synchronisation (200 000 jeux à 500 par page = 400).
const PAGES_MAX: u32 = 5_000;

/// Les réglages du PC dont le noyau a besoin (lus dans `pc.json`).
#[derive(Debug, Clone)]
pub struct Connexion {
    pub adresse: String,
    pub simule: bool,
}

pub struct Session {
    pub profil: ProfilVisible,
    pub dossier: PathBuf,
    pub source: Source,
    pub cache: std::sync::Mutex<Cache>,
    /// Levé quand la session est remplacée (autre profil, autre jeton, autre connexion) : une opération encore en cours
    /// avec elle (synchronisation, image en route) n'écrit alors PLUS RIEN — jamais ce qu'un compte a reçu dans le
    /// cache d'un autre.
    pub(crate) perimee: std::sync::atomic::AtomicBool,
}

impl Session {
    pub(crate) fn nouvelle(profil: ProfilVisible, dossier: PathBuf, source: Source, cache: Cache) -> Arc<Self> {
        Arc::new(Session { profil, dossier, source, cache: std::sync::Mutex::new(cache), perimee: Default::default() })
    }

    /// Le cache du profil. Si une opération précédente a échoué en plein travail, le verrou reste utilisable :
    /// le cache SQLite, lui, est protégé par ses transactions.
    pub fn verrou(&self) -> std::sync::MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Le cache pour y ÉCRIRE : refusé si la session a été remplacée (vérifié sous le verrou, que `perimer` prend aussi :
    /// une écriture est soit faite avant, et alors effacée par le vidage qui suit, soit jamais).
    pub fn verrou_vivant(&self) -> Resultat<std::sync::MutexGuard<'_, Cache>> {
        let c = self.verrou();
        if self.est_perimee() {
            return Err(perimee());
        }
        Ok(c)
    }

    pub fn est_perimee(&self) -> bool {
        self.perimee.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Plus aucune écriture par cette session (voir `perimee`).
    pub(crate) fn perimer(&self) {
        let _c = self.verrou();
        self.perimee.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// Garde un fichier de cache (image, liste) seulement si la session est toujours la bonne, sous son verrou ;
    /// écrit à côté puis renommé. Session remplacée : `Erreur::Perimee`, et ce qui a été reçu n'est pas rendu non plus
    /// (jamais montré une fois ce qu'un autre compte avait reçu).
    pub(crate) fn garder_fichier(&self, fichier: &Path, octets: &[u8]) -> Resultat<bool> {
        let _c = self.verrou();
        if self.est_perimee() {
            return Err(perimee());
        }
        if let Some(d) = fichier.parent() {
            std::fs::create_dir_all(d)?;
        }
        crate::medias::ecrire(fichier, octets)?;
        Ok(true)
    }
}

fn perimee() -> Erreur {
    Erreur::Perimee("Le profil ou son jeton a changé pendant l'opération : rien de ce qui a été reçu n'est gardé.".into())
}

/// Pour `garder_fichier` quand garder est un plus : un disque plein n'empêche pas de rendre l'image (faux), une session
/// remplacée, si (l'erreur remonte).
/// Le dossier des images d'un système dans le profil : une empreinte de son nom (un nom peut porter « / », comme
/// « Thomson MO/TO »).
/// Une image gardée vient d'être montrée : sa date passe à maintenant (le plafond des images retire les MOINS vues ;
/// une image à empreinte n'est jamais réécrite). Sans importance si ça échoue.
pub(crate) fn vue(p: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(p) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

pub(crate) fn cle_systeme(nom: &str) -> String {
    use sha1::{Digest, Sha1};
    Sha1::digest(nom.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn perimee_seulement(e: Erreur) -> Resultat<bool> {
    match e {
        Erreur::Perimee(_) => Err(e),
        _ => Ok(false),
    }
}

/// La clé du compte d'un jeton (`/moi`) : `username#grade` (un grade baissé, admin → mineur, compte comme un autre
/// compte : ce qui a été reçu au grade d'avant part). `None` sans `username`.
pub(crate) fn cle_compte(moi: &Value) -> Option<String> {
    let u = moi["username"].as_str().filter(|u| !u.trim().is_empty())?;
    Some(format!("{u}#{}", moi["grade"].as_str().unwrap_or("")))
}

/// Le grade d'un compte retenu (`username#grade`) est-il « admin » ?
pub(crate) fn compte_admin(compte: Option<&str>) -> bool {
    compte.and_then(|c| c.rsplit_once('#')).is_some_and(|(_, g)| g == "admin")
}

/// Taille au-delà de laquelle le journal est mis de côté (`journal.1.txt`) et recommencé.
const TAILLE_MAX_JOURNAL: u64 = 512 * 1024;

#[derive(Debug, Serialize, PartialEq)]
pub struct BilanSynchro {
    /// Jeux du PC rattachés à leur nouvelle fiche pendant cette synchronisation (contrat 1.14) : (ancien, nouveau).
    pub rattaches: Vec<(i64, i64)>,
    /// Jeux dans la ludothèque après la synchronisation.
    pub jeux: usize,
    pub plateformes: usize,
    pub pages: u32,
    pub simule: bool,
    /// `complete` (tout relu) ou `increment` (seulement ce qui a changé).
    pub mode: &'static str,
    /// Jeux reçus (tous en complète, les changés en incrément).
    pub recus: usize,
    /// Jeux sortis de la ludothèque (plus visibles pour ce profil).
    pub retires: usize,
    /// La lecture s'est arrêtée au plafond de pages (catalogue peut-être incomplet : aucun ménage).
    pub tronque: bool,
    /// Le ménage des caches d'images (lot Médias M4).
    pub menage: crate::medias::Menage,
}

/// Écrit une ligne dans le journal du PC rangé dans `dossier` (celui du noyau) : pour une tâche de fond qui ne tient
/// pas le noyau (le signalement du moteur, contrat 1.53). Mêmes règles : jamais de jeton, de chemin ni de secret.
pub(crate) fn journaliser_dans(dossier: &std::path::Path, message: &str) {
    use std::io::Write;
    let fichier = dossier.join("journal.txt");
    if std::fs::metadata(&fichier).is_ok_and(|m| m.len() > TAILLE_MAX_JOURNAL) {
        let _ = std::fs::rename(&fichier, dossier.join("journal.1.txt"));
    }
    let _ = std::fs::create_dir_all(dossier);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&fichier) {
        let _ = writeln!(f, "{} {message}", maintenant());
    }
}

pub struct Noyau {
    pub(crate) dossier: PathBuf,
    pub profils: Profils,
    pub(crate) coffre: Box<dyn Coffre>,
    pub(crate) session: Mutex<Option<Arc<Session>>>,
    /// Les jeux présents sur CE PC (tous profils confondus).
    pub(crate) registre: std::sync::Mutex<crate::jeux_pc::Registre>,
    /// Le téléchargement en cours : (jeu, drapeau d'arrêt).
    pub(crate) en_cours: std::sync::Mutex<Option<(i64, Arc<std::sync::atomic::AtomicBool>)>>,
    /// Vrai tant que la file de téléchargements tourne.
    pub(crate) file_active: std::sync::atomic::AtomicBool,
    /// La file a été demandée pendant qu'elle tournait (un jeu rendu par `liberer` juste après qu'elle l'a sauté) : elle
    /// refait un tour en finissant, jamais un réveil perdu.
    pub(crate) relance_demandee: std::sync::atomic::AtomicBool,
    /// La dernière partie MAME lancée a reçu le script de pause du menu en jeu (sinon, le menu ne promet aucune pause).
    pub(crate) pause_mame: std::sync::atomic::AtomicBool,
    /// Le dossier des abris de parties (réglage du PC « dossierAbris », règle « pas de pieuvre »). `None` : pas réglé.
    pub(crate) abris: std::sync::Mutex<Option<PathBuf>>,
    /// Les anciens dossiers d'abris où il reste des abris (un changement de dossier qui n'a pas pu tout déplacer) :
    /// toujours LUS, jamais écrits (`pc.json` ▸ `anciensDossiersAbris`).
    pub(crate) abris_anciens: std::sync::Mutex<Vec<PathBuf>>,
    /// Les jeux du PC en cours d'utilisation (partie, installation) : jamais rattachés à une autre fiche pendant ce
    /// temps (contrat 1.14 : la fin de partie compterait le temps sous un numéro qui n'existe plus).
    /// Un compteur par jeu : plusieurs gardes peuvent se chevaucher (lancement puis suivi de la partie).
    pub(crate) occupes: std::sync::Mutex<std::collections::HashMap<i64, u32>>,
    /// Les émulateurs ouverts SEULS (« ▶ Ouvrir l'émulateur seul », ✅ Seb 17/11), par dossier normalisé : de leur
    /// lancement à leur fermeture, aucune partie ne se lance et leurs réglages ne s'écrivent pas.
    /// (dossier normalisé, nom affiché).
    pub(crate) emulateurs_seuls: std::sync::Mutex<Vec<(String, String)>>,
    /// Les lancements de partie en préparation (`jeu_jouer`, jusqu'à son retour) : aucun émulateur ne s'ouvre seul.
    pub(crate) lancements: std::sync::atomic::AtomicUsize,
    /// Attente des boutiques (30/11) : les jeux de boutique dont Frogtend attend l'ouverture, avec leur drapeau
    /// « Arrêter d'attendre » (`jeu_arreter_attente`), lu à chaque tour de l'attente.
    pub(crate) attentes_boutique: std::sync::Mutex<std::collections::HashMap<i64, std::sync::Arc<std::sync::atomic::AtomicBool>>>,
    /// Attente des boutiques (m2) : les jeux de boutique adoptés (lancés ou rattrapés), jusqu'à ce qu'ils ne soient plus
    /// occupés (`liberer` à zéro). Verrou pris APRÈS celui d'`occupes`.
    pub(crate) parties_boutique: std::sync::Mutex<std::collections::HashSet<i64>>,
    /// Les désinstalleurs d'un jeu retiré qui restait installé ailleurs, proposés à la personne (dossier normalisé →
    /// quand) : lançables UNE fois, peu après, par `desinstaller_reste` (durcissement : jamais un chemin libre).
    pub(crate) desinstalleurs: std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>>,
    /// Les chemins choisis par la personne dans une fenêtre de choix ouverte PAR LE CŒUR (`parcourir`) : (dossier ?,
    /// chemin normalisé, quand). Une commande sensible n'accepte un chemin libre que s'il en vient (durcissement,
    /// étape 4) ; chacun ne sert qu'une fois, dans les 10 minutes.
    pub(crate) choix: std::sync::Mutex<Vec<(bool, String, std::time::Instant)>>,
    /// Relance la file de téléchargements (posée au démarrage de l'application) : appelée quand `liberer` rend un jeu
    /// qui a un téléchargement en attente (la file l'a sauté pendant qu'il était occupé).
    pub(crate) relance_file: std::sync::Mutex<Option<std::sync::Arc<dyn Fn() + Send + Sync>>>,
}

/// Un lancement de partie en préparation tant que cette garde vit (`Noyau::commencer_lancement`).
pub(crate) struct LancementEnCours<'a>(pub(crate) &'a Noyau);

impl Drop for LancementEnCours<'_> {
    fn drop(&mut self) {
        self.0.lancements.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Un jeu marqué « occupé » tant que cette garde vit.
pub(crate) struct Occupe<'a>(&'a Noyau, i64);

impl Drop for Occupe<'_> {
    fn drop(&mut self) {
        self.0.liberer(self.1);
    }
}

impl Occupe<'_> {
    /// Garde le jeu « occupé » au-delà de cette garde (à rendre par `liberer`) : une partie, du lancement jusqu'à la fin
    /// de son suivi, qui se passent dans deux tâches différentes.
    pub(crate) fn garder(self) {
        std::mem::forget(self);
    }
}

pub(crate) fn maintenant() -> String {
    // Date ISO sans dépendance : secondes depuis 1970, lisibles par l'interface.
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    s.to_string()
}

impl Noyau {
    pub fn nouveau(dossier: &Path, coffre: Box<dyn Coffre>) -> Resultat<Self> {
        let registre = crate::jeux_pc::Registre::ouvrir(&dossier.join("jeux.db"))?;
        // Un téléchargement interrompu par la fermeture de Frogtend ne reprend qu'à la demande.
        registre.interrompus_en_pause()?;
        Ok(Noyau {
            dossier: dossier.into(),
            profils: Profils::charger(&dossier.join("profils.json"))?,
            coffre,
            session: Mutex::new(None),
            registre: std::sync::Mutex::new(registre),
            en_cours: std::sync::Mutex::new(None),
            file_active: std::sync::atomic::AtomicBool::new(false),
            relance_demandee: std::sync::atomic::AtomicBool::new(false),
            pause_mame: std::sync::atomic::AtomicBool::new(false),
            occupes: std::sync::Mutex::new(Default::default()),
            emulateurs_seuls: std::sync::Mutex::new(Vec::new()),
            lancements: std::sync::atomic::AtomicUsize::new(0),
            attentes_boutique: std::sync::Mutex::new(Default::default()),
            parties_boutique: std::sync::Mutex::new(Default::default()),
            desinstalleurs: std::sync::Mutex::new(Default::default()),
            choix: std::sync::Mutex::new(Default::default()),
            relance_file: std::sync::Mutex::new(None),
            abris: std::sync::Mutex::new(None),
            abris_anciens: std::sync::Mutex::new(Vec::new()),
        })
    }

    /// Règle le dossier des abris de parties (vide : aucun).
    pub fn regler_abris(&self, dossier: Option<PathBuf>) {
        *self.abris.lock().unwrap_or_else(|e| e.into_inner()) = dossier.filter(|d| !d.as_os_str().is_empty());
    }

    /// Les anciens dossiers d'abris encore à lire (voir `abris_anciens`).
    pub fn regler_abris_anciens(&self, dossiers: Vec<PathBuf>) {
        *self.abris_anciens.lock().unwrap_or_else(|e| e.into_inner()) = dossiers;
    }

    /// Le dossier des abris de parties ; refusé s'il n'est pas réglé (Frogtend n'écrit pas ailleurs).
    pub fn dossier_abris(&self) -> Resultat<PathBuf> {
        let d = self.abris.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| {
            crate::erreurs::Erreur::Reglage(
                "Choisis d'abord le dossier des abris de parties (⚙ Options ▸ Emplacements) : Frogtend y copie tes parties avant de retirer un jeu.".into(),
            )
        })?;
        // Un ancien réglage (avant 0.134.0) à la racine d'un disque, sous Windows ou dans Documents : jamais écrit
        // là (pas de pieuvre). Le réglage reste ; la lecture des abris déjà là reste permise (`dossiers_abris_a_lire`).
        if let Some(m) = crate::commandes::refus_dossier(&d, "abris") {
            return Err(crate::erreurs::Erreur::Reglage(format!("{m} (⚙ Options ▸ Emplacements)")));
        }
        Ok(d)
    }

    /// Où lire les abris : le dossier réglé, et l'ancien emplacement (`%APPDATA%\…\sauvegardes`, avant 0.30.0) tant
    /// qu'il en reste.
    pub fn dossiers_abris_a_lire(&self) -> Vec<PathBuf> {
        let mut l: Vec<PathBuf> = self.abris.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect();
        l.extend(self.abris_anciens.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|d| d.is_dir()).cloned());
        l.push(self.dossier.join("sauvegardes"));
        l
    }

    /// Range dans le dossier des abris réglé ceux de l'ancien emplacement (copie vérifiée, puis l'ancienne copie est
    /// retirée ; un abri déjà présent à la même date n'est pas écrasé). Rend le nombre d'abris rangés.
    pub fn migrer_abris(&self) -> Resultat<usize> {
        let Ok(cible) = self.dossier_abris() else { return Ok(0) };
        let ancien = self.dossier.join("sauvegardes");
        let Ok(jeux) = std::fs::read_dir(&ancien) else { return Ok(0) };
        let mut n = 0;
        for jeu in jeux.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            let Some(id) = jeu.file_name().map(|x| x.to_os_string()) else { continue };
            for date in std::fs::read_dir(&jeu)?.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
                let Some(nom) = date.file_name() else { continue };
                let vers = cible.join(&id).join(nom);
                if vers.exists() {
                    continue;
                }
                crate::locale::deplacer_verifie(&date, &vers)?;
                n += 1;
            }
            let _ = std::fs::remove_dir(&jeu); // seulement s'il est vide
        }
        let _ = std::fs::remove_dir(&ancien);
        if n > 0 {
            self.journaliser(&format!("{n} abri(s) de parties rangé(s) dans {}", cible.display()));
        }
        Ok(n)
    }

    /// Écrit une ligne dans le journal de ce PC (`journal.txt`). Jamais de jeton ni de secret : seulement ce qui
    /// aide à comprendre un échec (quelle jaquette, quel motif).
    pub fn journaliser(&self, message: &str) {
        journaliser_dans(&self.dossier, message);
    }

    fn dossier_profil(&self, id: &str) -> PathBuf {
        self.dossier.join("profils").join(id)
    }

    /// Le dossier des caches d'une session (catalogue, jaquettes, visuels, documents) : celui du profil, ou, en mode
    /// simulé, un dossier À PART (`simule`) — les jeux d'exemple ne remplacent jamais le vrai catalogue du profil, ni
    /// leurs images les vraies (les numéros se recouvrent : Dune est 110 des deux côtés).
    fn dossier_session(&self, id: &str, connexion: &Connexion) -> PathBuf {
        let d = self.dossier_profil(id);
        if connexion.simule { d.join("simule") } else { d }
    }

    /// Crée un profil. Le jeton (facultatif en mode simulé) part dans le coffre.
    pub fn creer_profil(&self, nom: &str, pin: Option<&str>, jeton: Option<&str>) -> Resultat<ProfilVisible> {
        let jeton = jeton.map(str::trim).filter(|j| !j.is_empty());
        let p = self.profils.creer(nom, pin)?;
        if let Some(j) = jeton {
            if let Err(e) = self.coffre.ranger(&p.id, j) {
                let _ = self.profils.supprimer(&p.id);
                return Err(e);
            }
        }
        Ok(p)
    }

    /// Vérifie un jeton auprès de Firehouse (`/moi`) AVANT de le ranger : rend qui le porte.
    pub async fn verifier_jeton(connexion: &Connexion, jeton: &str) -> Resultat<Value> {
        Client::nouveau(&connexion.adresse, jeton.trim())?.obtenir_json("/moi").await
    }

    pub fn a_un_jeton(&self, id: &str) -> Resultat<bool> {
        Ok(self.coffre.lire(id)?.is_some())
    }

    /// Ouvre un profil (après son PIN) : la session précédente est jetée.
    pub async fn ouvrir(&self, id: &str, pin: Option<&str>, connexion: &Connexion) -> Resultat<ProfilVisible> {
        self.profils.verifier_pin(id, pin)?;
        let complet = self.profils.trouver(id)?;
        let profil = ProfilVisible::from(&complet);
        let source = self.source_pour(id, connexion)?;
        let dossier = self.dossier_session(id, connexion);
        let mut cache = Cache::ouvrir(&dossier.join("ludotheque.db"))?;
        if !connexion.simule {
            self.verifier_compte_attendu(id, &dossier, &mut cache)?;
        }
        self.installer_session(Some(Session::nouvelle(profil.clone(), dossier, source, cache))).await;
        Ok(profil)
    }

    /// Le cache RÉEL d'un profil dont le compte retenu n'est pas celui attendu par le profil (jeton changé : vu même
    /// hors ligne, avant de rien montrer) est vidé. Un profil d'avant la 0.68.0 (aucun compte attendu) : rien.
    fn verifier_compte_attendu(&self, id: &str, dossier: &Path, cache: &mut Cache) -> Resultat<()> {
        if let Some(attendu) = self.profils.trouver(id)?.compte {
            let retenu = cache.meta("compte")?;
            if retenu.as_deref() != Some(attendu.as_str()) {
                if retenu.is_none() && cache.nombre_de_jeux()? == 0 {
                    // Un cache neuf (profil tout juste créé) : rien à oublier, le compte est seulement retenu.
                    cache.ecrire_meta("compte", &attendu)?;
                } else {
                    self.oublier(id, dossier, cache, &attendu)?;
                }
            }
        }
        Ok(())
    }

    /// Remplace la session ouverte ; l'ancienne n'écrit plus rien (voir `Session::perimee`).
    async fn installer_session(&self, nouvelle: Option<Arc<Session>>) {
        let ancienne = std::mem::replace(&mut *self.session.lock().await, nouvelle);
        if let Some(a) = ancienne {
            a.perimer();
            // ZR1-f2 : les ETag de savoir gardés en mémoire pour l'ancienne session partent avec elle.
            crate::commandes::mods_pc::oublier_savoirs_etag(&a.dossier);
        }
    }

    fn source_pour(&self, id: &str, connexion: &Connexion) -> Resultat<Source> {
        if connexion.simule {
            return Ok(Source::Simulee);
        }
        let jeton = self.coffre.lire(id)?.ok_or_else(|| {
            Erreur::JetonRefuse("Ce profil n'a pas encore de jeton Firehouse. Ajoute-le dans « Mon profil ».".into())
        })?;
        Ok(Source::Firehouse(Client::nouveau(&connexion.adresse, &jeton)?))
    }

    pub async fn fermer(&self) {
        self.installer_session(None).await;
    }

    pub async fn actif(&self) -> Option<ProfilVisible> {
        self.session.lock().await.as_ref().map(|s| s.profil.clone())
    }

    pub async fn session(&self) -> Resultat<Arc<Session>> {
        self.session
            .lock()
            .await
            .clone()
            .ok_or_else(|| Erreur::Profil("Aucun profil n'est ouvert.".into()))
    }

    /// Le cache d'un profil appartient à UN compte Firehouse (`username` de `/moi`, retenu dans le cache). Si le compte
    /// du jeton n'est plus celui-là, tout ce qui a été reçu pour l'ancien compte part AVANT d'être montré (brief § 2 :
    /// un admin remplacé par un mineur ne laisse rien derrière lui) : catalogue, fiches, jaquettes, visuels, listes de
    /// documents. Les fichiers de documents téléchargés avec l'accord de la personne restent (ils ne sont plus montrés :
    /// leur liste est partie). `inconnu_change` : un cache qui n'a encore retenu aucun compte compte comme un autre
    /// (changement de jeton : dans le doute, on vide). Rend vrai si le cache a été vidé.
    pub(crate) fn suivre_compte(&self, s: &Session, compte: &str, inconnu_change: bool) -> Resultat<bool> {
        let mut c = s.verrou_vivant()?;
        let change = match c.meta("compte")?.as_deref() {
            Some(r) => r != compte,
            None => inconnu_change,
        };
        if change {
            self.oublier(&s.profil.id, &s.dossier, &mut c, compte)?;
        } else {
            c.ecrire_meta("compte", compte)?;
        }
        // Sous le verrou : un changement de jeton passé entre-temps ne fait jamais retenir l'ancien compte.
        self.profils.retenir_compte(&s.profil.id, compte)?;
        drop(c);
        Ok(change)
    }

    /// Oublie tout ce que Firehouse a envoyé à un profil dans `dossier` (catalogue, fiches, fusions, jaquettes, visuels,
    /// listes de documents, résumé de la dernière sauvegarde) et retient `compte` dans la même transaction. Les fichiers
    /// de documents téléchargés avec l'accord de la personne restent, sans liste ils ne sont plus montrés. Un dossier
    /// d'images qui ne part pas (fichier ouvert) est noté au journal, sans faire échouer : ses images ne sont plus
    /// montrées (le catalogue est vide) et le ménage de la synchronisation suivante les retire.
    fn oublier(&self, id: &str, dossier: &Path, cache: &mut Cache, compte: &str) -> Resultat<()> {
        cache.vider_firehouse(compte)?;
        // La liste MAME reçue par l'ancien jeton (contrat 1.33 : elle dépend du grade).
        for f in ["mame-machines.json", "mame-machines.etag"] {
            let _ = std::fs::remove_file(dossier.join(f));
        }
        // `mods-switch` : les listes de mods Switch reçues par l'ancien jeton (contrat 1.44, cache hors ligne).
        // `contenus-switch-noms` : les noms des DLC et MAJ Switch reçus par l'ancien jeton (contrat 1.47).
        // `mods-anciens` (M2b) : ce que Nexus a dit des anciennes archives de mods (un mod adulte n'est reçu que par un
        // admin).
        // `images-serveurs` (4.41.5) : les images des serveurs vus par l'ancien jeton ; `vignettes-mods` (4.41.5) : les
        // vignettes des mods PC reçues par l'ancien jeton (un mod adulte n'est montré qu'à un admin).
        let sous_dossiers = [
            "jaquettes",
            "visuels",
            "systemes",
            "base",
            "mods-switch",
            crate::noms_switch::DOSSIER_CACHE,
            crate::mods_anciens::DOSSIER_CACHE,
            crate::serveurs::DOSSIER_IMAGES,
            crate::nexus_relais::DOSSIER_VIGNETTES,
            // Lot 0.261.0 : les noms français des tables Cheat Engine reçus par l'ancien jeton.
            crate::tables_ce::DOSSIER_NOMS,
            // Lot CL : les premières pages de « Trouver des mods » et la liste des packs reçues par l'ancien jeton (un mod
            // adulte n'est reçu que par un admin). Ces deux dossiers ne contiennent QUE ces listes ; le reste de
            // `mods-pc` (retours, correspondances, candidats) n'est pas une réponse de Firehouse et reste.
            "mods-pc/listes",
            "mods-pc/packs",
            // 0.286.0 : les jaquettes des jeux offerts reçues par l'ancien jeton (contrat 1.81).
            "gratuits/jaquettes",
        ];
        for sous in sous_dossiers {
            let d = dossier.join(sous);
            if std::fs::symlink_metadata(&d).is_ok_and(|m| m.is_dir()) {
                if let Err(e) = std::fs::remove_dir_all(&d) {
                    self.journaliser(&format!("profil {id} : {sous} pas entièrement retiré ({e})"));
                }
            }
        }
        for e in std::fs::read_dir(dossier.join("documents")).into_iter().flatten().flatten() {
            let _ = std::fs::remove_file(e.path().join("documents.json"));
        }
        let _ = std::fs::remove_file(dossier.join("derniere-sauvegarde.json"));
        let _ = std::fs::remove_file(dossier.join("sauvegarde-reprise.json"));
        // Contrat 1.56 : la dernière liste des serveurs de jeux (ce qu'un grade voit dépend du jeton).
        let _ = std::fs::remove_file(crate::serveurs::fichier_cache(dossier));
        // SV4 : les recettes reçues par l'ancien jeton.
        let _ = std::fs::remove_file(crate::serveurs::fichier_recettes(dossier));
        crate::serveurs::oublier_compte(dossier);
        // 0.286.0 : la liste des jeux offerts reçue par l'ancien jeton (contrat 1.81). La liste Luna du profil et ses
        // « obtenus » ne sont PAS des réponses de Firehouse : ils restent.
        let _ = std::fs::remove_file(crate::offres_gratuites::fichier(dossier));
        self.journaliser(&format!("profil {id} : jeton d'un autre compte Firehouse, ce qui avait été reçu est oublié"));
        Ok(())
    }

    /// Le profil ouvert est-il celui d'un ADMIN de Firehouse (son compte retenu à la synchronisation) ? Inconnu (mode
    /// simulé, jamais synchronisé) : non — dans le doute, rien de réservé.
    pub async fn est_admin(&self) -> bool {
        let Ok(s) = self.session().await else { return false };
        let compte = s.verrou().meta("compte").ok().flatten();
        compte_admin(compte.as_deref())
    }

    /// Remplace le jeton du profil ouvert, puis rouvre la session avec lui. `compte` : la clé du compte du nouveau jeton
    /// (`cle_compte` de son `/moi` vérifié) ; `None` (mode simulé, compte sans nom) : inconnu, et dans le doute le cache
    /// réel du profil est vidé. L'ancienne session n'écrit plus rien dès le début ; le jeton n'est rangé qu'une fois le
    /// cache vidé.
    pub async fn changer_jeton(&self, jeton: &str, connexion: &Connexion, compte: Option<&str>) -> Resultat<()> {
        let s = self.session().await?;
        let id = s.profil.id.clone();
        let jeton = jeton.trim();
        if jeton.is_empty() {
            return Err(Erreur::Coffre("Le jeton est vide.".into()));
        }
        let source = if connexion.simule { Source::Simulee } else { Source::Firehouse(Client::nouveau(&connexion.adresse, jeton)?) };
        let cle = compte.filter(|c| !c.trim().is_empty()).unwrap_or("?");
        s.perimer();
        let vider = || -> Resultat<()> {
            let reel = self.dossier_profil(&id);
            let mut c = Cache::ouvrir(&reel.join("ludotheque.db"))?;
            if cle == "?" || c.meta("compte")?.as_deref() != Some(cle) {
                self.oublier(&id, &reel, &mut c, cle)?;
            }
            Ok(())
        };
        if let Err(e) = vider().and_then(|_| self.profils.retenir_compte(&id, cle)).and_then(|_| self.coffre.ranger(&id, jeton)) {
            // Le jeton n'a pas changé : l'ancienne session reprend. Si le cache a déjà été vidé (échec du coffre), il
            // est simplement relu, et la synchronisation suivante — faite avec l'ancien jeton — retient de nouveau son
            // compte (`/moi`) : rien de faux n'est jamais montré.
            s.perimee.store(false, std::sync::atomic::Ordering::SeqCst);
            return Err(e);
        }
        let dossier = self.dossier_session(&id, connexion);
        let cache = Cache::ouvrir(&dossier.join("ludotheque.db"))?;
        self.installer_session(Some(Session::nouvelle(s.profil.clone(), dossier, source, cache))).await;
        Ok(())
    }

    /// Refait la connexion du profil ouvert avec les réglages actuels (adresse, mode simulé), sans redemander son PIN.
    pub async fn reconnecter(&self, connexion: &Connexion) -> Resultat<()> {
        let s = self.session().await?;
        let source = self.source_pour(&s.profil.id, connexion)?;
        let dossier = self.dossier_session(&s.profil.id, connexion);
        let mut cache = Cache::ouvrir(&dossier.join("ludotheque.db"))?;
        if !connexion.simule {
            self.verifier_compte_attendu(&s.profil.id, &dossier, &mut cache)?;
        }
        self.installer_session(Some(Session::nouvelle(s.profil.clone(), dossier, source, cache))).await;
        Ok(())
    }

    /// Supprime un profil de ce PC : son jeton, son cache, ses jaquettes. Demande son PIN.
    pub async fn supprimer_profil(&self, id: &str, pin: Option<&str>) -> Resultat<()> {
        self.profils.verifier_pin(id, pin)?;
        if self.actif().await.is_some_and(|p| p.id == id) {
            self.fermer().await;
        }
        self.coffre.oublier(id)?;
        // Les secrets des boutiques du profil (lot 9) partent avec lui.
        for boutique in ["steam", "retroachievements", "retroachievements-jeton", "nexus", crate::gog_galaxy::SECRET] {
            self.coffre.oublier(&crate::boutiques::nom_secret(id, boutique))?;
        }
        let dossier = self.dossier_profil(id);
        // Lot C4b : les jetons des comptes GOG ajoutés, lus dans sa liste AVANT que son dossier parte.
        let comptes = crate::boutiques::lire_source(&dossier, "gog").map(|c| crate::boutiques::comptes_gog_lus(&c)).unwrap_or_default();
        for c in comptes.iter().filter(|c| !c.id_galaxy.is_empty()) {
            self.coffre.oublier(&crate::boutiques::secret_gog_ajoute(id, &c.id_galaxy))?;
        }
        // Vérifier ce qu'on supprime : uniquement le dossier de CE profil, sous le dossier de l'application.
        if dossier.starts_with(self.dossier.join("profils")) && dossier.is_dir() {
            std::fs::remove_dir_all(&dossier)?;
        }
        self.profils.supprimer(id)
    }

    /// Synchronise la ludothèque du profil ouvert avec Firehouse.
    ///
    /// Première fois (cache vide) : TOUT le catalogue, qui remplace le cache d'un coup. Ensuite : seulement ce qui
    /// a changé depuis la dernière modification connue (`depuis`), et la page 1 donne `ids_visibles` : tout ce qui
    /// n'y est plus sort du cache. Si un jeu visible est inconnu du cache (il vient de redevenir visible), on
    /// refait une synchronisation complète. `progres(page, jeux)` est appelé après chaque page reçue.
    pub async fn synchroniser(&self, progres: impl Fn(u32, usize)) -> Resultat<BilanSynchro> {
        let mut fusions = None;
        // UNE session pour tout : un changement de profil pendant la synchronisation n'écrit jamais les fusions d'un
        // profil dans le cache d'un autre.
        let s = self.session().await?;
        // Le compte du jeton (`/moi`) : un autre que celui retenu (jeton changé ailleurs, par exemple en mode simulé)
        // vide d'abord ce qui avait été reçu. Un `/moi` qui échoue n'empêche rien (la synchronisation dira l'erreur).
        if !s.source.est_simulee() {
            if let Ok(moi) = s.source.moi().await {
                if let Some(cle) = cle_compte(&moi) {
                    self.suivre_compte(&s, &cle, false)?;
                }
            }
        }
        let mut bilan = self.synchroniser_catalogue(&s, progres, &mut fusions).await?;
        // Les fiches réunies (contrat 1.14) : jamais une raison d'échouer la synchronisation.
        bilan.rattaches = self.suivre_fusions(&s, fusions, bilan.mode == "complete").await;
        // Le ménage des caches d'images (lot Médias M4) : seulement face au VRAI Firehouse (le mode simulé range ses
        // exemples dans le même cache), sur un catalogue lu en entier ; jamais une raison d'échouer.
        if !bilan.simule && !bilan.tronque {
            match self.menage_caches(&s) {
                Ok(m) => {
                    if m.elements > 0 {
                        self.journaliser(&format!("ménage des images : {} élément(s), {} octets", m.elements, m.octets));
                    }
                    bilan.menage = m;
                }
                Err(e) => self.journaliser(&format!("ménage des images impossible : {e:?}")),
            }
        }
        Ok(bilan)
    }

    /// Marque un jeu « occupé » (partie, installation) tant que la garde vit.
    /// Retient un chemin choisi par la personne dans une fenêtre de choix ouverte par le cœur (voir `choix`).
    pub(crate) fn retenir_choix(&self, dossier: bool, p: &Path) {
        let Some(k) = crate::garde::cle(p) else { return };
        let mut c = self.choix.lock().unwrap_or_else(|e| e.into_inner());
        c.retain(|(_, _, q)| q.elapsed() < std::time::Duration::from_secs(600));
        c.push((dossier, k, std::time::Instant::now()));
    }

    /// Ce chemin a-t-il été choisi par la personne (du bon genre, il y a moins de 10 minutes), SANS consommer le choix :
    /// pour les écritures qui suivent un choix d'émulateur (BIOS, cœur, réglages), plusieurs à la suite.
    pub(crate) fn a_ete_choisi(&self, dossier: bool, p: &Path) -> bool {
        let Some(k) = crate::garde::cle(p) else { return false };
        self.choix
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .any(|(d, x, q)| *d == dossier && *x == k && q.elapsed() < std::time::Duration::from_secs(600))
    }

    /// Ce chemin vient-il d'un choix de la personne, du bon genre, il y a moins de 10 minutes ? Le choix est alors
    /// CONSOMMÉ (une seule fois).
    pub(crate) fn consommer_choix(&self, dossier: bool, p: &Path) -> bool {
        let Some(k) = crate::garde::cle(p) else { return false };
        let mut c = self.choix.lock().unwrap_or_else(|e| e.into_inner());
        c.retain(|(_, _, q)| q.elapsed() < std::time::Duration::from_secs(600));
        match c.iter().position(|(d, x, _)| *d == dossier && *x == k) {
            Some(i) => {
                c.remove(i);
                true
            }
            None => false,
        }
    }

    /// M2c (course jeu/mod) : marque le jeu « occupé » SEULEMENT s'il est libre, sous le même verrou que la
    /// vérification (jamais un lancement et une pose de mod qui passent tous les deux entre « libre ? » et « occupé »).
    /// `None` : déjà occupé (partie, lancement, téléchargement, installation, pose). Le téléchargement en cours est lu
    /// sous le verrou des jeux occupés, dans le même ordre que partout (`occupes` puis `en_cours`).
    pub(crate) fn occuper_si_libre(&self, id: i64) -> Option<Occupe<'_>> {
        let mut o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
        let telechargement = self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i) == Some(id);
        if o.contains_key(&id) || telechargement {
            return None;
        }
        o.insert(id, 1);
        drop(o);
        Some(Occupe(self, id))
    }

    /// Marque le jeu « occupé » SEULEMENT s'il ne l'est pas (partie, pose, installation), sous le même verrou que la
    /// vérification ; un téléchargement de ce jeu en cours ne compte pas (il ne touche pas aux parties). Pour l'abri des
    /// parties (incident du 06/12) : un abri resté bloqué puis débloqué pendant une opération choisie « sans abri » ne
    /// copie jamais pendant elle. `None` : déjà occupé.
    pub(crate) fn occuper_si_pas_occupe(&self, id: i64) -> Option<Occupe<'_>> {
        let mut o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
        if o.contains_key(&id) {
            return None;
        }
        o.insert(id, 1);
        drop(o);
        Some(Occupe(self, id))
    }

    pub(crate) fn occuper(&self, id: i64) -> Occupe<'_> {
        self.marquer_occupe(id);
        Occupe(self, id)
    }

    /// Marque un jeu « occupé » sans garde (à rendre par `liberer`) : du lancement d'une partie jusqu'à la fin de son
    /// suivi, qui se passent dans deux tâches différentes.
    pub(crate) fn marquer_occupe(&self, id: i64) {
        *self.occupes.lock().unwrap_or_else(|e| e.into_inner()).entry(id).or_insert(0) += 1;
    }

    pub(crate) fn liberer(&self, id: i64) {
        self.liberer_avec(id, true);
    }

    /// `liberer`, en disant si la file de téléchargements peut repartir pour ce jeu (`false` : la partie va être relancée
    /// depuis le menu en jeu — la file repartira à la fin de celle-là).
    pub(crate) fn liberer_avec(&self, id: i64, relancer_file: bool) {
        let mut o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
        let mut rendu = false;
        if let Some(n) = o.get_mut(&id) {
            *n -= 1;
            if *n == 0 {
                o.remove(&id);
                rendu = true;
                // Plus occupé : sa partie de boutique n'est plus suivie (verrou pris après `occupes`, comme partout).
                self.parties_boutique.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            }
        }
        drop(o);
        // Un téléchargement de ce jeu attendait (sauté par la file pendant qu'il était occupé) : la file repart. Le
        // registre est essayé sans attendre (une garde rendue pendant qu'il est tenu ne se bloque jamais) : tenu
        // ailleurs, la file est relancée quand même (elle ne fait rien s'il n'y a rien à prendre).
        let attend = || match self.registre.try_lock() {
            Ok(r) => r.a_un_telechargement_en_attente(id).unwrap_or(false),
            Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner().a_un_telechargement_en_attente(id).unwrap_or(false),
            Err(std::sync::TryLockError::WouldBlock) => true,
        };
        if rendu && relancer_file && attend() {
            let relance = self.relance_file.lock().unwrap_or_else(|e| e.into_inner()).clone();
            if let Some(r) = relance {
                r();
            }
        }
    }

    /// Les jeux occupés en ce moment (la file de téléchargements les saute).
    pub(crate) fn ids_occupes(&self) -> Vec<i64> {
        self.occupes.lock().unwrap_or_else(|e| e.into_inner()).keys().copied().collect()
    }

    /// Contrat 1.14 : garde les fiches réunies de ce profil (rattrapage UNIQUE de celles d'avant, que `depuis` ne
    /// renvoie plus : une seule page 1 sans `depuis`, jamais une relecture complète), puis rattache les jeux du PC.
    async fn suivre_fusions(&self, s: &Session, recues: Option<Vec<crate::ludotheque::Fusion>>, complete: bool) -> Vec<(i64, i64)> {
        let deja = s.verrou().meta("fusions_lues").ok().flatten().as_deref() == Some("1.14");
        let mut fusions = recues;
        let mut completes = complete && fusions.is_some();
        // Seulement face à un Firehouse 1.14 (la page 1 porte `fusions`) : sinon, rien à rattraper.
        if !deja && !completes && fusions.is_some() {
            if let Ok(v) = s.source.catalogue(1, None).await {
                if let Some(l) = lire_page(&v, 1).fusions {
                    fusions = Some(l);
                    completes = true;
                }
            }
        }
        if let Some(l) = &fusions {
            let Ok(mut c) = s.verrou_vivant() else { return Vec::new() };
            if let Err(e) = c.garder_fusions(l, completes) {
                // Le rattrapage sera refait à la prochaine synchronisation.
                let _ = c.ecrire_meta("fusions_lues", "0");
                drop(c);
                self.journaliser(&format!("fusions non gardées : {e:?}"));
            } else if completes {
                let _ = c.ecrire_meta("fusions_lues", "1.14");
            }
        }
        self.appliquer_fusions(s).await
    }

    /// Rattache chaque jeu du PC dont la fiche a été réunie, SEULEMENT si tout concorde : le jeu n'est pas en cours
    /// d'utilisation (téléchargement, partie, installation), la nouvelle fiche est visible pour CE profil, elle n'est
    /// pas déjà sur le PC, et elle porte la même version avec les mêmes fichiers (nom et taille). Sinon rien n'est
    /// touché (le jeu reste visible et lançable par sa nouvelle fiche, `visible_ou_reuni`) et c'est noté au journal.
    pub(crate) async fn appliquer_fusions(&self, s: &Session) -> Vec<(i64, i64)> {
        let mut faits = Vec::new();
        let fusions = match s.verrou().fusions() {
            Ok(f) => f,
            Err(_) => return faits,
        };
        for (ancien, nouveau, le) in fusions {
            if ancien <= 0 {
                continue;
            }
            let Ok(Some(j)) = self.registre().jeu(ancien) else { continue };
            // Des médias (et le relevé des parties) encore à l'ancien emplacement, rangés sous l'ancien numéro : pas
            // de rattachement avant leur migration.
            if self.ancien_dossier_medias(ancien).is_dir() {
                continue;
            }
            if self.utilise(ancien) || j.etat == crate::jeux_pc::Etat::EnCours {
                continue; // réessayé à la prochaine synchronisation
            }
            // L'ancien numéro porté de nouveau par une fiche vivante : le jeu garde la sienne.
            if s.verrou().contient(ancien).unwrap_or(true) {
                continue;
            }
            if !s.verrou().contient(nouveau).unwrap_or(false) {
                continue;
            }
            if self.registre().jeu(nouveau).ok().flatten().is_some() {
                self.journaliser(&format!("jeu {ancien} réuni à {nouveau}, déjà sur ce PC : rien n'est fusionné tout seul"));
                continue;
            }
            let Ok(fiche) = s.source.fiche(nouveau).await else { continue };
            let version = fiche["versions"].as_array().and_then(|l| l.iter().find(|v| v["telechargement_id"].as_i64() == Some(j.version)).cloned());
            // 0 = une version de recensement (jamais arrivée) ; un numéro négatif est une vraie version (relevé réel du
            // 18/10 : la fiche 324 porte la version -602).
            let Some(version) = version.filter(|_| j.version != 0) else {
                self.journaliser(&format!("jeu {ancien} réuni à {nouveau} : sa version {} n'y est pas, rattachement à faire avec la personne", j.version));
                continue;
            };
            let mut attendus: Vec<(String, u64)> = version["fichiers"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|f| {
                    let nom = f["nom"].as_str().unwrap_or("").to_string();
                    let nom = match f["dossier"].as_str().filter(|d| !d.is_empty()) {
                        Some(d) => format!("{d}/{nom}"),
                        None => nom,
                    };
                    (nom, f["taille"].as_u64().unwrap_or(0))
                })
                .collect();
            let mut locaux: Vec<(String, u64)> = j.fichiers.iter().map(|f| (f.nom.clone(), f.taille)).collect();
            attendus.sort();
            locaux.sort();
            if attendus != locaux {
                self.journaliser(&format!("jeu {ancien} réuni à {nouveau} : fichiers différents, rattachement à faire avec la personne"));
                continue;
            }
            // Revérifié juste avant d'écrire, sans attente entre les deux, et sous le verrou des jeux occupés : une
            // partie ou un téléchargement lancé pendant la lecture de la nouvelle fiche l'emporte.
            let occupes = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
            let telechargement = self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i) == Some(ancien);
            let en_cours = self.registre().jeu(ancien).ok().flatten().map(|j| j.etat == crate::jeux_pc::Etat::EnCours).unwrap_or(true);
            if occupes.contains_key(&ancien) || telechargement || en_cours {
                continue;
            }
            let r = self.registre().rattacher(ancien, nouveau, le.as_deref(), &maintenant());
            drop(occupes);
            match r {
                Ok(true) => {}
                Ok(false) => continue,
                Err(e) => {
                    self.journaliser(&format!("rattachement {ancien} → {nouveau} impossible : {e:?}"));
                    continue;
                }
            }
            // La fiche gardée avec le jeu porte désormais le nouveau numéro ; l'ancienne est gardée à côté (rien ne
            // s'efface), notes et annexes de la version installée inchangées.
            if let Ok(Some(j)) = self.registre().jeu(nouveau) {
                let medias = crate::locale::medias_du_jeu(&j);
                let f = medias.join("fiche.json");
                if let Ok(o) = std::fs::read(&f) {
                    let avant = medias.join(format!("fiche-avant-reunion-{ancien}.json"));
                    if !avant.exists() {
                        let _ = std::fs::write(&avant, &o);
                    }
                    if let Ok(mut v) = serde_json::from_slice::<Value>(&o) {
                        v["id"] = Value::from(nouveau);
                        let _ = crate::medias::ecrire(&f, &serde_json::to_vec_pretty(&v).unwrap());
                    }
                }
            }
            self.journaliser(&format!("jeu du PC {ancien} rattaché à sa nouvelle fiche {nouveau} (fiches réunies chez Firehouse)"));
            faits.push((ancien, nouveau));
        }
        faits
    }

    /// Un jeu en cours de téléchargement, de partie ou d'installation.
    /// M4a : le jeu n'est occupé QUE par une seule occupation (celle de la pose d'un pack, qui le tient) — aucune autre
    /// occupation (partie, installation, autre pose), aucun téléchargement de ce jeu en cours. Lu dans le même ordre que
    /// partout (`occupes` puis `en_cours`).
    pub(crate) fn seul_le_pack(&self, id: i64) -> bool {
        let o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
        o.get(&id) == Some(&1) && self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i) != Some(id)
    }

    /// Les jeux que `utilise` dirait occupés (occupés, ou celui qui se télécharge), relevés d'un coup — à prendre AVANT le
    /// verrou du registre, jamais sous lui (ordre des verrous : `occupes`, puis `en_cours`, puis le registre).
    pub(crate) fn ids_utilises(&self) -> std::collections::BTreeSet<i64> {
        let o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
        let mut l: std::collections::BTreeSet<i64> = o.keys().copied().collect();
        l.extend(self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i));
        l
    }

    pub(crate) fn utilise(&self, id: i64) -> bool {
        self.occupes.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&id)
            || self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i) == Some(id)
    }

    /// La synchronisation du catalogue elle-même ; `fusions` reçoit celles de la page 1 (contrat 1.14).
    async fn synchroniser_catalogue(
        &self,
        s: &Session,
        progres: impl Fn(u32, usize),
        fusions: &mut Option<Vec<crate::ludotheque::Fusion>>,
    ) -> Resultat<BilanSynchro> {
        // Contrat 1.69 : un envoi de la bibliothèque PC qui a ajouté des jeux demande une relecture complète. Le
        // contenu du drapeau (unique à chaque pose) est lu MAINTENANT : seul ce drapeau-là sera retiré à la fin, pas
        // un drapeau reposé pendant la relecture (il vaudra pour la synchronisation suivante).
        let drapeau = s.dossier.join(crate::bibliotheque_pc::CATALOGUE_A_RELIRE);
        let relire = std::fs::read(&drapeau).ok();
        let mut depuis = {
            let c = s.verrou();
            // Un cache d'un schéma plus ancien (sans `images`…) : une relecture complète, une fois.
            let a_jour = c.meta("schema_catalogue")?.as_deref() == Some(crate::ludotheque::SCHEMA_CATALOGUE)
                && relire.is_none();
            if c.nombre_de_jeux()? > 0 && a_jour { c.derniere_modification()? } else { None }
        };
        let plateformes = lire_plateformes(&s.source.plateformes().await?);
        loop {
            let mut tronque = false;
            let mut jeux: Vec<JeuResume> = Vec::new();
            let mut ids_visibles: Option<Vec<i64>> = None;
            let mut page = 1;
            loop {
                // Profil ou jeton changé pendant la lecture : arrêtée tout de suite (rien ne serait gardé).
                drop(s.verrou_vivant()?);
                // Une page coupée par le réseau (la relecture complète dure quelques minutes) : un nouvel essai, pas
                // tout à recommencer.
                let v = match s.source.catalogue(page, depuis.as_deref()).await {
                    Err(Erreur::Reseau(_)) => s.source.catalogue(page, depuis.as_deref()).await?,
                    r => r?,
                };
                let p = lire_page(&v, page);
                if page == 1 {
                    ids_visibles = p.ids_visibles;
                    *fusions = p.fusions;
                }
                let vide = p.jeux.is_empty();
                jeux.extend(p.jeux);
                progres(page, jeux.len());
                match p.encore {
                    Some(true) => {}
                    Some(false) => break,
                    None if vide => break,
                    None => {}
                }
                if page >= PAGES_MAX {
                    tronque = true;
                    break;
                }
                page += 1;
            }
            // Un même jeu reçu deux fois (pages qui bougent pendant la lecture) n'est gardé qu'une fois.
            jeux.sort_by_key(|j| j.id);
            jeux.dedup_by_key(|j| j.id);
            let simule = s.source.est_simulee();

            if let (Some(_), Some(ids)) = (&depuis, ids_visibles) {
                let mut c = s.verrou_vivant()?;
                let recus: std::collections::HashSet<i64> = jeux.iter().map(|j| j.id).collect();
                let mut inconnu = false;
                for id in &ids {
                    if !recus.contains(id) && !c.contient(*id)? {
                        inconnu = true;
                        break;
                    }
                }
                if !inconnu {
                    let (recus, retires) = c.appliquer_increment(&plateformes, &jeux, &ids, &maintenant())?;
                    return Ok(BilanSynchro {
                        // Contrat 1.69 : le nombre annoncé est celui du « Catalogue Firehouse » (sans les fiches `boutique`).
                        jeux: c.nombre_au_catalogue()? as usize,
                        plateformes: plateformes.len(),
                        pages: page,
                        simule,
                        mode: "increment",
                        recus,
                        retires,
                        rattaches: vec![],
                        tronque,
                        menage: Default::default(),
                    });
                }
                // Un jeu visible nous est inconnu : on relit tout.
                drop(c);
                depuis = None;
                continue;
            }
            // Synchronisation complète (première fois, ou serveur sans `ids_visibles`).
            if depuis.is_some() {
                depuis = None;
                continue;
            }
            let mut c = s.verrou_vivant()?;
            let avant = c.nombre_de_jeux()? as usize;
            c.remplacer(&plateformes, &jeux, &maintenant())?;
            // La relecture complète demandée après un envoi de la bibliothèque PC est faite (jamais en mode simulé :
            // son dossier est à part) : le drapeau n'est retiré que s'il est toujours celui lu au début.
            if !simule && relire.is_some() && std::fs::read(&drapeau).ok() == relire && std::fs::remove_file(&drapeau).is_err() {
                self.journaliser("catalogue : drapeau de relecture complète pas retiré");
            }
            let apres = jeux.len();
            return Ok(BilanSynchro {
                // Contrat 1.69 : le nombre annoncé est celui du « Catalogue Firehouse » (sans les fiches `boutique`).
                jeux: c.nombre_au_catalogue()? as usize,
                plateformes: plateformes.len(),
                pages: page,
                simule,
                mode: "complete",
                recus: apres,
                retires: avant.saturating_sub(apres),
                rattaches: vec![],
                tronque,
                menage: Default::default(),
            });
        }
    }

    /// Qui porte le jeton du profil ouvert (`/moi`).
    pub async fn compte(&self) -> Resultat<Value> {
        self.session().await?.source.moi().await
    }

    /// Enregistre le skin dans le compte Firehouse de la personne du profil ouvert.
    pub async fn enregistrer_skin(&self, nom: &str) -> Resultat<()> {
        self.session().await?.source.enregistrer_theme(nom).await
    }

    /// Le registre des jeux du PC (utilisable même après une erreur en plein travail).
    pub(crate) fn registre(&self) -> std::sync::MutexGuard<'_, crate::jeux_pc::Registre> {
        self.registre.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `locale` : seulement les jeux du PC (« Ma ludothèque ») ; sinon tout le catalogue du profil.
    /// « Ma ludothèque » : les jeux de Firehouse du PC, plus la FICHE de chaque jeu importé relié que ce profil voit
    /// (et sa ligne locale masquée : un jeu, une ligne) ; `None` : tout le catalogue.
    fn restriction(&self, s: &Session, locale: bool) -> Resultat<Option<Vec<i64>>> {
        if !locale {
            return Ok(None);
        }
        let mut l: Vec<i64> = self.registre().ids()?.into_iter().filter(|id| *id > 0).collect();
        for (local, fiche) in self.reliees(s)? {
            l.push(fiche);
            l.push(local);
        }
        Ok(Some(l))
    }

    /// Les jeux importés du PC reliés à une fiche (contrat 1.21) que CE profil voit : (numéro local, fiche montrée).
    /// La fiche suit une réunion (contrat 1.14). Un profil qui ne voit pas la fiche n'en sait rien.
    pub(crate) fn reliees(&self, s: &Session) -> Resultat<Vec<(i64, i64)>> {
        let correspondances = self.registre().correspondances()?;
        let telecharges: std::collections::BTreeSet<i64> = self.registre().ids()?.into_iter().filter(|id| *id > 0).collect();
        let c = s.verrou();
        let mut l = Vec::new();
        for (local, media, _) in correspondances {
            let fiche = c.reuni_vers(media)?.unwrap_or(media);
            // La fiche est AUSSI téléchargée sur ce PC : elle garde sa ligne, et l'import reste un jeu à part (jamais
            // masqué : on peut toujours y jouer, le gérer ou le délier).
            if telecharges.contains(&fiche) {
                continue;
            }
            if c.contient(fiche)? {
                l.push((local, fiche));
            }
        }
        Ok(l)
    }

    /// Les fiches des imports reliés DÉJÀ JOUÉS sur ce PC (une partie retenue) : leurs fonds et logos de Taodbox sont
    /// gardés à l'avance et protégés du plafond des images — jamais ceux de milliers d'imports jamais lancés.
    pub(crate) fn fiches_reliees_jouees(&self, s: &Session) -> Resultat<Vec<i64>> {
        let mut l = Vec::new();
        for (local, fiche) in self.reliees(s)? {
            if self.registre().jeu(local)?.is_some_and(|j| j.derniere_partie.is_some()) && !l.contains(&fiche) {
                l.push(fiche);
            }
        }
        Ok(l)
    }

    /// Hors ligne (lot 4d) : les fiches des imports reliés jamais affichées sont lues à l'avance, au plus `plafond` par
    /// passage (les suivantes au passage d'après), gardées dans le cache du PROFIL (`verrou_vivant` : jamais pour une
    /// session remplacée). Hors ligne, serveur en panne ou jeton refusé : arrêt ; une fiche cachée ou réunie : la
    /// suivante. Un seul passage à la fois ; jamais une raison d'échouer. Rend le nombre de fiches gardées.
    pub async fn prelire_fiches_reliees(&self, plafond: usize) -> Resultat<usize> {
        static EN_COURS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if EN_COURS.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return Ok(0);
        }
        let r = async {
            let s = self.session().await?;
            if s.source.est_simulee() {
                return Ok(0);
            }
            let mut gardees = 0;
            for (_, fiche) in self.reliees(&s)? {
                if gardees >= plafond || s.est_perimee() {
                    break;
                }
                if s.verrou().fiche(fiche)?.is_some() {
                    continue;
                }
                match s.source.fiche(fiche).await {
                    Ok(f) => {
                        // Session remplacée entre-temps : le passage s'arrête (jamais gardé pour un autre jeton).
                        let Ok(c) = s.verrou_vivant() else { break };
                        c.garder_fiche(fiche, &f, &maintenant())?;
                        gardees += 1;
                    }
                    Err(Erreur::Introuvable(_) | Erreur::Fusionne { .. }) => continue,
                    Err(_) => break,
                }
            }
            if gardees > 0 {
                self.journaliser(&format!("hors ligne : {gardees} fiche(s) de jeux importés reliés gardée(s) à l'avance"));
            }
            Ok(gardees)
        }
        .await;
        EN_COURS.store(false, std::sync::atomic::Ordering::SeqCst);
        r
    }

    /// La fiche que montre un jeu du PC pour CE profil (un jeu de Firehouse : la sienne ; un import relié : celle de
    /// Firehouse s'il la voit ; sinon `None`).
    pub(crate) fn fiche_de(&self, s: &Session, id: i64) -> Resultat<Option<i64>> {
        if id > 0 {
            // Une fiche réunie (contrat 1.14) : la fiche finale.
            return Ok(Some(s.verrou().reuni_vers(id)?.unwrap_or(id)));
        }
        Ok(self.reliees(s)?.into_iter().find(|(l, _)| *l == id).map(|(_, f)| f))
    }

    /// Contrat 1.69 : la fiche de Firehouse d'une CARTE de boutique du PC (id négatif) pour CE profil, lue dans le cache
    /// du profil (`boutiques` des fiches : jamais le registre partagé du PC). Une carte qui réunit plusieurs copies (A6c)
    /// est reliée par l'une d'elles. Un jeu de Firehouse (id positif) ou une carte sans fiche : `None`. Volontairement
    /// à part de `fiche_de` / `reliees` (la carte garde son lancement par la boutique et son bouton Jouer).
    pub(crate) fn fiche_boutique_de(&self, s: &Session, id_carte: i64) -> Resultat<Option<i64>> {
        if id_carte >= 0 {
            return Ok(None);
        }
        let c = s.verrou();
        let liens = c.fiches_par_carte()?;
        if liens.is_empty() {
            return Ok(None);
        }
        let mut ids = vec![id_carte];
        if let Some(j) = c.jeu(id_carte)? {
            ids.extend(j.copies.iter().flatten().map(|x| x.id));
        }
        for id in ids {
            if let Some(&f) = liens.get(&id) {
                // Une fiche réunie à une autre (contrat 1.14) : la fiche finale.
                return Ok(Some(c.reuni_vers(f)?.unwrap_or(f)));
            }
        }
        Ok(None)
    }

    /// Contrat 1.69, l'inverse de `fiche_boutique_de` : les cartes de boutique du PC (montrées dans « Ma ludothèque ») que
    /// la fiche `fiche` relie pour CE profil. Une copie réunie sous une autre carte (A6c) rend sa carte maîtresse.
    pub(crate) fn cartes_de_la_fiche(&self, s: &Session, fiche: i64) -> Resultat<Vec<JeuResume>> {
        let c = s.verrou();
        let liens = c.fiches_par_carte()?;
        let groupes = c.groupes()?;
        let mut l: Vec<JeuResume> = Vec::new();
        for (&carte, &f) in liens.iter() {
            if c.reuni_vers(f)?.unwrap_or(f) != fiche {
                continue;
            }
            let Some(j) = c.jeu(carte)? else { continue };
            let j = if j.maitre == Some(false) {
                match groupes.iter().find(|g| g.contains(&carte)).and_then(|g| g.first()).map(|m| c.jeu(*m)).transpose()?.flatten() {
                    Some(m) => m,
                    None => continue,
                }
            } else {
                j
            };
            if !l.iter().any(|x| x.id == j.id) {
                l.push(j);
            }
        }
        Ok(l)
    }

    /// La fiche sous laquelle un jeu du PC parle à Firehouse (session de jeu, assistant) pour CE profil : `fiche_de`
    /// (jeu de Firehouse, import relié), sinon la fiche d'une carte de boutique (contrat 1.69) ; `None` sinon (jamais un
    /// id négatif envoyé).
    pub(crate) fn fiche_vue_par_le_profil(&self, s: &Session, id: i64) -> Resultat<Option<i64>> {
        match self.fiche_de(s, id)? {
            Some(f) => Ok(Some(f)),
            None => self.fiche_boutique_de(s, id),
        }
    }

    pub async fn plateformes(&self, locale: bool) -> Resultat<Vec<Plateforme>> {
        let s = self.session().await?;
        let seulement = self.restriction(&s, locale)?;
        let c = s.verrou();
        c.plateformes(seulement.as_deref())
    }

    pub async fn genres(&self, plateforme: Option<&str>, locale: bool) -> Resultat<Vec<String>> {
        let s = self.session().await?;
        let seulement = self.restriction(&s, locale)?;
        let c = s.verrou();
        c.genres(plateforme, seulement.as_deref())
    }

    pub async fn lister(&self, filtre: &Filtre) -> Resultat<Liste> {
        let s = self.session().await?;
        let seulement = self.restriction(&s, filtre.ludotheque)?;
        // Les jeux de Firehouse installés sur ce PC (filtre « installé ou non »).
        let mut installes: Vec<i64> = self.registre().tous()?.into_iter().filter(|j| j.installation.is_some()).map(|j| j.id).collect();
        // Un jeu importé relié est « installé » sous sa fiche (lu AVANT de prendre le verrou du cache : `reliees` le prend).
        installes.extend(self.reliees(&s)?.into_iter().map(|(_, f)| f));
        let c = s.verrou();
        c.lister(filtre, seulement.as_deref(), &installes)
    }

    pub async fn au_hasard(&self, plateforme: Option<&str>, locale: bool) -> Resultat<Option<JeuResume>> {
        let s = self.session().await?;
        let seulement = self.restriction(&s, locale)?;
        let c = s.verrou();
        c.au_hasard(plateforme, seulement.as_deref())
    }

    pub async fn synchronise_le(&self) -> Resultat<Option<String>> {
        let s = self.session().await?;
        let c = s.verrou();
        c.synchronise_le()
    }

    /// La fiche complète d'un jeu : de Firehouse si possible (et gardée), sinon celle du cache (hors ligne).
    pub async fn fiche(&self, id: i64) -> Resultat<FicheLue> {
        let s = self.session().await?;
        // Une fiche réunie (contrat 1.14) que ce profil connaît déjà, et qui n'est pas un jeu du PC pas encore rattaché
        // (celui-ci garde sa fiche) : la nouvelle, une seule fois (jamais de boucle).
        let du_pc = self.registre().jeu(id)?.is_some();
        if !du_pc {
            // `reuni_vers` laisse à une fiche vivante son numéro.
            let vers = s.verrou().reuni_vers(id)?;
            if let Some(n) = vers {
                let mut f = self.fiche_sans_reunion(&s, n).await?;
                f.reunie_dans = Some(n);
                return Ok(f);
            }
        }
        match self.fiche_sans_reunion(&s, id).await {
            // Réunie depuis la dernière synchronisation : la nouvelle, une seule fois.
            // Jamais pour un jeu du PC pas encore rattaché : il garde sa fiche (et son bouton « Jouer »).
            Err(Erreur::Fusionne { nouveau, .. }) if nouveau != id => {
                // Gardée pour la suite (plus d'aller-retour jusqu'à la prochaine synchronisation).
                if let Ok(mut c) = s.verrou_vivant() {
                    let f = crate::ludotheque::Fusion { ancien: id, nouveau, le: None };
                    let _ = c.retirer_reunie(id).and_then(|_| c.garder_fusions(&[f], false));
                }
                if du_pc {
                    // Un jeu du PC pas encore rattaché garde sa fiche (et son bouton « Jouer ») : relue sur le disque.
                    return self.fiche_sans_reunion(&s, id).await;
                }
                let mut f = self.fiche_sans_reunion(&s, nouveau).await?;
                f.reunie_dans = Some(nouveau);
                Ok(f)
            }
            r => r,
        }
    }

    /// Les infos d'un jeu (contrat 1.15 : date de sortie, classement d'âge, note…) RELUES EN DIRECT pour un jeu du PC,
    /// dont la fiche gardée avec lui date de son installation : Firehouse les lit dans sa base des jeux, et la mise à
    /// jour LaunchBox de la semaine peut les changer sans faire bouger `maj_le`. Seulement pour ce profil et un jeu
    /// qu'il voit ; hors ligne, celles de la fiche gardée pour ce profil, sinon de la fiche du jeu ; caché, réuni ou
    /// inconnu : rien.
    pub async fn infos_jeu(&self, id: i64) -> Resultat<Option<Value>> {
        let s = self.session().await?;
        if id <= 0 || !s.verrou().visible_ou_reuni(id)? {
            return Ok(None);
        }
        let infos = |f: &Value| Some(f["infos"].clone()).filter(Value::is_object);
        match s.source.fiche(id).await {
            Ok(f) => Ok(infos(&f)),
            Err(Erreur::Reseau(_) | Erreur::Serveur(_)) => {
                let gardee = s.verrou().fiche(id)?;
                Ok(gardee.as_ref().and_then(infos).or_else(|| self.fiche_locale(id).as_ref().and_then(infos)))
            }
            Err(Erreur::Introuvable(_) | Erreur::Fusionne { .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    async fn fiche_sans_reunion(&self, s: &Session, id: i64) -> Resultat<FicheLue> {
        // Un jeu de la ludothèque du PC : sa fiche est sur le disque (hors ligne), si ce profil a le droit de le voir.
        // Une fiche réunie (contrat 1.14) dont le jeu n'est pas encore rattaché compte aussi : il reste jouable.
        if s.verrou().visible_ou_reuni(id)? && self.registre().jeu(id)?.is_some() {
            if let Some(f) = self.fiche_locale(id) {
                return Ok(FicheLue { fiche: f, hors_ligne: false, locale: true, reunie_dans: None });
            }
        }
        match s.source.fiche(id).await {
            Ok(f) => {
                s.verrou_vivant()?.garder_fiche(id, &f, &maintenant())?;
                Ok(FicheLue { fiche: f, hors_ligne: false, locale: false, reunie_dans: None })
            }
            Err(Erreur::Reseau(motif)) => match s.verrou().fiche(id)? {
                Some(f) => Ok(FicheLue { fiche: f, hors_ligne: true, locale: false, reunie_dans: None }),
                None => Err(Erreur::Reseau(motif)),
            },
            Err(e) => Err(e),
        }
    }

    pub async fn annexe_texte(&self, id: i64, i: u32, cle: &str) -> Resultat<Value> {
        let s = self.session().await?;
        if s.verrou().contient(id)? {
            if let Some(v) = self.annexe_texte_locale(id, i) {
                return Ok(v);
            }
        }
        s.source.annexe_texte(id, i, cle).await
    }

    /// Les jeux Steam INSTALLÉS sur ce PC deviennent des jeux du PC (lot A, 20/10) : une ligne au registre (même numéro
    /// que dans la ludothèque), le dossier de Steam en lecture seule, `JeuPc.dossier` dans les données de Frogtend (les
    /// médias n'iront jamais chez Steam). Un jeu désinstallé par Steam : sa LIGNE seule part (jamais un fichier).
    /// Rend (ajoutés, retirés).
    /// `installes_pc` : les appid installés dans le Steam de CE PC (jamais la liste d'un profil : un profil sans Steam
    /// ne retire rien) ; une ligne qui a du temps de jeu n'est jamais retirée (il serait perdu).
    pub fn synchroniser_steam(&self, jeux: &[crate::boutiques::JeuBoutique], installes_pc: &std::collections::BTreeSet<String>) -> Resultat<(usize, usize)> {
        self.synchroniser_boutique("steam", jeux, installes_pc)
    }

    /// `synchroniser_steam` pour une boutique (`steam` : clé = l'appid ; `gog` : les jeux lus dans GOG Galaxy, clé
    /// « gog_<id> » → « <id> », A6 du 21/10). `installes_pc` : les clés (sans préfixe) installées sur CE PC. Le retrait ne
    /// touche que les lignes de CETTE boutique (une synchronisation GOG ne retire jamais un jeu Steam).
    pub fn synchroniser_boutique(&self, source: &str, jeux: &[crate::boutiques::JeuBoutique], installes_pc: &std::collections::BTreeSet<String>) -> Resultat<(usize, usize)> {
        let prefixe = format!("{source}_");
        let cle_de = |j: &crate::boutiques::JeuBoutique| -> Option<String> {
            if source == "steam" {
                Some(j.id.clone())
            } else {
                j.id.strip_prefix(&prefixe).filter(|c| !c.is_empty()).map(String::from)
            }
        };
        let installes: std::collections::BTreeMap<i64, (&crate::boutiques::JeuBoutique, String, String)> = jeux
            .iter()
            .filter_map(|j| {
                let cle = cle_de(j)?;
                let d = j.dossier.clone().filter(|d| j.installe && installes_pc.contains(&cle) && Path::new(d).is_dir())?;
                Some((crate::ludotheque::id_boutique(source, &cle), (j, cle, d)))
            })
            .collect();
        // Les jeux occupés (partie, pose, téléchargement) relevés AVANT de prendre le registre : jamais le verrou des jeux
        // occupés pris pendant qu'on tient celui du registre — la file et l'ajout d'une version les prennent dans l'autre
        // ordre (`occupes` puis registre, locale.rs) ; les deux à la fois s'attendraient sans fin (incident du 06/12 :
        // tout ce qui lit le registre, l'abri des parties d'abord, serait resté bloqué).
        let utilises = self.ids_utilises();
        let registre = self.registre();
        let mut retires = 0;
        for j in registre.tous()? {
            let appid = j.installation.as_ref().and_then(|i| i.boutique.as_ref()).filter(|b| b.source == source).map(|b| b.cle.clone());
            if let Some(appid) = appid {
                // Seulement s'il n'est plus installé ET que son dossier a disparu (une bibliothèque Steam illisible un
                // moment ne retire rien), et jamais pendant une partie. Un disque débranché (ou un partage réseau
                // absent) : « inconnu », pas « disparu » — rien ne bouge.
                let dossier = j.installation.as_ref().map(|i| i.dossier.clone()).unwrap_or_default();
                let dossier_present = Path::new(&dossier).is_dir();
                if installes_pc.contains(&appid) || dossier_present || !disque_present(Path::new(&dossier)) || utilises.contains(&j.id) {
                    continue;
                }
                if j.temps_jeu == 0 {
                    registre.retirer(j.id)?;
                    retires += 1;
                } else {
                    // Désinstallé hors de Frogtend, avec du temps de jeu : la ligne reste (le temps n'est jamais perdu),
                    // mais elle n'est plus jouable (lot A : Taodbox ne la montre plus ; la carte propose d'installer).
                    registre.changer_installation(j.id, None)?;
                }
            }
        }
        let mut ajoutes = 0;
        for (id, (b, cle, dossier)) in installes {
            if self.inscrire_installe(&registre, &utilises, source, id, &b.nom, cle, dossier)? {
                ajoutes += 1;
            }
        }
        Ok((ajoutes, retires))
    }

    /// Une ligne au registre du PC pour UN jeu installé d'une boutique (`cle` : sa clé dans la boutique, `dossier` : son
    /// dossier, déjà vérifié) : ajoutée si elle manque, son installation mise à jour si elle a changé (jamais pendant une
    /// partie). Rend vrai si la ligne a été AJOUTÉE. Ne touche à aucune autre ligne. `utilises` : les jeux occupés, relevés
    /// AVANT de prendre le registre (`ids_utilises`).
    #[allow(clippy::too_many_arguments)]
    fn inscrire_installe(&self, registre: &crate::jeux_pc::Registre, utilises: &std::collections::BTreeSet<i64>, source: &str, id: i64, nom: &str, cle: String, dossier: String) -> Resultat<bool> {
        let installation = crate::jeux_pc::Installation {
            dossier,
            methode: crate::installation::Methode::Aucune,
            lanceur: None,
            fichier_du_jeu: None,
            installe_le: String::new(),
            versions: vec![],
            boutique: Some(crate::jeux_pc::LancementBoutique { source: source.into(), cle }),
            extraits: vec![],
        };
        match registre.jeu(id)? {
            Some(j) if j.installation.as_ref().is_some_and(|i| meme_installation(i, &installation)) => Ok(false),
            // Jamais pendant une partie (le registre du jeu en cours ne bouge pas).
            Some(_) if utilises.contains(&id) => Ok(false),
            Some(_) => {
                registre.changer_installation(id, Some(&installation))?;
                Ok(false)
            }
            None => {
                registre.ajouter(&crate::jeux_pc::JeuPc {
                    id,
                    version: crate::import_local::VERSION_IMPORTEE,
                    titre: nom.to_string(),
                    plateforme: "Windows".into(),
                    dossier: self.dossier.join("boutiques").join(id.unsigned_abs().to_string()).to_string_lossy().into(),
                    etat: crate::jeux_pc::Etat::Telecharge,
                    total: 0,
                    fichiers: vec![],
                    message: None,
                    ajoute_le: maintenant(),
                    ajoute_par: source.into(),
                    installation: None,
                    temps_jeu: 0,
                    derniere_partie: None,
                })?;
                registre.changer_installation(id, Some(&installation))?;
                Ok(true)
            }
        }
    }

    /// SV4 (✅ Seb 30/11 : « Ajouter Palworld seul ») : range UN SEUL jeu Steam installé — sa ligne au registre du PC et
    /// sa carte dans la ludothèque du profil de la session `s` —, même si l'import automatique de Steam est décoché, SANS
    /// toucher aux autres jeux Steam (jamais `remplacer_boutique`). `jeu` : lu dans SON manifeste (`installdir` vérifié).
    /// Une carte déjà là (même numéro, quelle que soit sa source) n'est ni doublée ni réécrite. Rend vrai si la carte a
    /// été ajoutée. Session remplacée : rien n'est écrit dans la ludothèque.
    pub(crate) fn ranger_un_jeu_steam(&self, s: &Session, jeu: &crate::boutiques::JeuBoutique) -> Resultat<bool> {
        if s.est_perimee() {
            return Err(perimee());
        }
        let id = crate::ludotheque::id_boutique("steam", &jeu.id);
        let dossier = jeu.dossier.clone().filter(|d| jeu.installe && Path::new(d).is_dir()).ok_or_else(|| Erreur::Refus("Ce jeu Steam n'est pas installé sur ce PC.".into()))?;
        {
            // Relevés avant le registre (jamais `occupes` pris sous le registre : voir `synchroniser_boutique`).
            let utilises = self.ids_utilises();
            let registre = self.registre();
            // Revérifié juste avant d'écrire au registre (un profil a pu changer pendant la lecture du manifeste).
            if s.est_perimee() {
                return Err(perimee());
            }
            self.inscrire_installe(&registre, &utilises, "steam", id, &jeu.nom, jeu.id.clone(), dossier)?;
        }
        let mut c = s.verrou_vivant()?;
        if c.contient(id)? {
            return Ok(false);
        }
        c.ajouter_cartes(&[carte_de_boutique("steam", "steam".into(), jeu.id.clone(), jeu)])?;
        Ok(true)
    }

    /// Une jaquette du profil ouvert, en miniature si `largeur` est donnée : depuis son dossier si elle y est (et que
    /// son empreinte n'a pas changé), sinon depuis Firehouse (et gardée). Une absence est retenue une semaine.
    /// Range les jeux d'une source de boutique (\`steam\`, \`galaxy\`) dans la ludothèque du profil, sous la plateforme
    /// « Windows » (décision de Seb, 02/10 : avec les autres jeux, filtrables). Un jeu Steam vu aussi par GOG Galaxy
    /// garde le même id : il n'apparaît qu'une fois (Steam prime s'il est importé à part).
    pub async fn ranger_boutique(&self, source: &str, jeux: &[crate::boutiques::JeuBoutique]) -> Resultat<usize> {
        let s = self.session().await?;
        let mut c = s.verrou_vivant()?;
        ranger_dans(&mut c, source, jeux, true)
    }

    /// Import automatique (lot A, Seb 18/11) : range les jeux INSTALLÉS d'une boutique, lus sur ce PC, dans la
    /// ludothèque du profil ouvert, et ses jeux POSSÉDÉS pas installés (lot B : Epic, Ubisoft ; `installe: false`).
    /// Une carte déjà là dont le jeu n'est plus installé RESTE, « pas installé » (jamais retirée : son temps de jeu est
    /// gardé). Tout se fait sous UN verrou du cache. Rend les ids des cartes NOUVELLES (absentes de la ludothèque
    /// avant, installées ou non), pour le toast.
    /// `s` : la session prise AU DÉBUT de la relecture (un profil changé entre-temps : rien n'est écrit, chez personne).
    pub fn ranger_installes(&self, s: &Session, source: &str, installes: &[crate::boutiques::JeuBoutique]) -> Resultat<Vec<i64>> {
        self.ranger_installes_avec(s, source, installes, true)
    }

    /// `ranger_installes` SANS réunir les copies : la relecture des boutiques range ses 8 sources, puis réunit UNE fois
    /// (`reunir_copies`). Des cartes identiques à celles déjà rangées ne sont pas réécrites.
    pub fn ranger_installes_sans_reunir(&self, s: &Session, source: &str, installes: &[crate::boutiques::JeuBoutique]) -> Resultat<Vec<i64>> {
        self.ranger_installes_avec(s, source, installes, false)
    }

    /// Réunit les copies d'un même jeu dans la ludothèque de la session `s` (à la fin d'une relecture) ; seules les
    /// cartes qui changent sont réécrites. Rend leur nombre.
    pub fn reunir_copies(&self, s: &Session) -> Resultat<usize> {
        s.verrou_vivant()?.reunir_copies()
    }

    /// Le profil refuse ses jeux possédés (lot B) : retire de SA ludothèque les cartes de ces sources qui ne sont pas
    /// installées, sans temps de jeu, et sans ligne au registre du PC (un jeu installé ou joué n'est jamais retiré ; une
    /// carte réunie à une autre copie non plus). Rend leur nombre.
    pub fn retirer_possedes(&self, s: &Session, sources: &[&str]) -> Resultat<usize> {
        self.retirer_possedes_si(s, sources, |_| true)
    }

    /// 0.219.1 (Seb 22/11 : 10 cartes « Jeu GOG <numéro> » restaient après le bon tri) : retire les cartes « gog » que
    /// GOG a classées à coup sûr comme PAS des jeux (`ids` : codes de réduction, DLC, paquets…), avec les mêmes
    /// garde-fous que `retirer_possedes` (jamais une carte installée, jouée, au registre du PC ou réunie). Rend leur
    /// nombre.
    pub fn retirer_cartes_gog_ecartees(&self, s: &Session, ids: &std::collections::BTreeSet<i64>) -> Resultat<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        self.retirer_possedes_si(s, &["gog"], |id| ids.contains(&id))
    }

    fn retirer_possedes_si(&self, s: &Session, sources: &[&str], viser: impl Fn(i64) -> bool) -> Resultat<usize> {
        let mut candidats = vec![];
        {
            // Le verrou du cache est rendu AVANT de lire le registre (jamais deux verrous tenus ensemble).
            let c = s.verrou_vivant()?;
            for source in sources {
                for j in c.jeux_de_source(source)? {
                    // Réunie à une autre copie (elle en porte la liste, ou une AUTRE carte la rattache, Galaxy par
                    // exemple) : jamais retirée. Vu AVANT `sans_reunion`, qui efface ces marques.
                    if j.copies.is_some() || j.maitre.is_some() || !viser(j.id) {
                        continue;
                    }
                    let j = crate::ludotheque::sans_reunion(j);
                    if j.installe != Some(true) && j.minutes.unwrap_or(0) == 0 && j.releases.as_ref().is_none_or(|r| r.len() <= 1) {
                        candidats.push(j.id);
                    }
                }
            }
        }
        let mut ids = vec![];
        for id in candidats {
            let lu = self.registre().jeu(id)?;
            if lu.is_none() {
                ids.push(id);
            }
        }
        let mut c = s.verrou_vivant()?;
        let n = c.retirer_possedes_non_installes(&ids)?;
        c.reunir_copies()?;
        Ok(n)
    }

    /// Changement de compte Steam sur un profil (décision de Seb du 20/11) : les cartes Steam de l'ancien compte jamais
    /// installées ni jouées quittent la ludothèque ; celles installées, jouées, au registre du PC ou réunies à une
    /// autre copie restent (mêmes règles que `retirer_possedes`). Rend leur nombre.
    pub fn retirer_ancien_compte_steam(&self, s: &Session) -> Resultat<usize> {
        self.retirer_possedes(s, &["steam"])
    }

    fn ranger_installes_avec(&self, s: &Session, source: &str, installes: &[crate::boutiques::JeuBoutique], reunir: bool) -> Resultat<Vec<i64>> {
        let mut c = s.verrou_vivant()?;
        let avant = c.jeux_de_source(source)?;
        let l = fusion_installes(source, installes, &avant);
        let mut nouveaux = vec![];
        for j in installes {
            let id = id_carte(source, j);
            if !c.contient(id)? {
                nouveaux.push(id);
            }
        }
        ranger_dans(&mut c, source, &l, reunir)?;
        Ok(nouveaux)
    }
}

impl Noyau {
    /// Les titres des cartes déjà rangées d'une source dans la ludothèque de la session `s` (id de carte → titre non
    /// vide), pour qu'une lecture au titre douteux ne les remplace pas (`garder_titres_ranges`).
    pub fn titres_ranges(&self, s: &Session, source: &str) -> Resultat<std::collections::BTreeMap<i64, String>> {
        let c = s.verrou_vivant()?;
        Ok(c.jeux_de_source(source)?.into_iter().filter(|j| !j.titre.trim().is_empty()).map(|j| (j.id, j.titre)).collect())
    }
}

/// Un jeu lu au titre DOUTEUX (Epic : titre abîmé du catalogue, ou un AppName faute de catalogue) prend le titre de
/// sa carte déjà rangée, s'il y en a une — la même règle que `fusion_installes`, pour l'envoi de la bibliothèque PC à
/// Firehouse (jamais un titre égal à la clé quand la ludothèque en connaît un meilleur).
pub(crate) fn garder_titres_ranges(source: &str, jeux: &mut [crate::boutiques::JeuBoutique], titres: &std::collections::BTreeMap<i64, String>) {
    for j in jeux.iter_mut().filter(|j| j.titre_douteux) {
        if let Some(t) = titres.get(&id_carte(source, j)).filter(|t| !titre_range_reparable(t)) {
            j.nom = t.clone();
        }
    }
}

/// Le titre d'une carte rangée est-il lui-même un titre abîmé que la réparation d'Epic sait corriger (« Cyberpunk
/// 2077? », rangé avant la 0.264 depuis l'ancien `catcache.bin`) ? Alors il ne l'emporte pas sur la lecture réparée
/// (cadrage de l'expert contrat, 15/12 : Firehouse recevait « Cyberpunk 2077? »). Seul un « ? » compte : les espaces
/// que la réparation resserre ne rendent pas un titre « abîmé ».
fn titre_range_reparable(t: &str) -> bool {
    t.contains('?') && crate::boutiques_pc::reparer_titre_epic(t) != t
}

/// Le disque (ou le partage réseau) d'un chemin est-il là ? Absent : on ne sait rien du dossier (débranché).
pub(crate) fn disque_present(p: &Path) -> bool {
    p.is_absolute() && p.ancestors().last().is_some_and(|r| r.is_dir())
}

/// Deux installations de boutique identiques, le dossier comparé sous une seule forme (Galaxy et le registre de GOG
/// n'écrivent pas le même dossier pareil : sans cela, il basculerait à chaque relecture).
pub(crate) fn meme_installation(a: &crate::jeux_pc::Installation, b: &crate::jeux_pc::Installation) -> bool {
    let mut x = a.clone();
    x.dossier = b.dossier.clone();
    x == *b && crate::boutiques::cle_chemin(Path::new(&a.dossier)) == crate::boutiques::cle_chemin(Path::new(&b.dossier))
}

/// L'id de la carte d'un jeu de boutique (Steam : l'appid ; les autres : « <boutique>_<clé> »).
pub(crate) fn id_carte(source: &str, j: &crate::boutiques::JeuBoutique) -> i64 {
    if source == "steam" {
        crate::ludotheque::id_boutique("steam", &j.id)
    } else {
        let (b, c) = j.id.split_once('_').unwrap_or(("autre", &j.id));
        crate::ludotheque::id_boutique(b, c)
    }
}

/// Les jeux installés lus à l'instant, PLUS les cartes déjà rangées de cette source qui n'y sont plus (désinstallées
/// hors de Frogtend) : gardées, « pas installé », avec leur nom, leur image et leur temps de jeu.
pub(crate) fn fusion_installes(source: &str, installes: &[crate::boutiques::JeuBoutique], avant: &[JeuResume]) -> Vec<crate::boutiques::JeuBoutique> {
    let mut l = installes.to_vec();
    // Un titre du catalogue peut-être abîmé (Epic, lot B) ne remplace jamais celui d'une carte déjà rangée (le titre
    // juste du manifeste, lu quand le jeu était installé).
    for j in l.iter_mut().filter(|j| j.titre_douteux) {
        let id = id_carte(source, j);
        if let Some(c) = avant.iter().find(|c| c.id == id && !c.titre.trim().is_empty() && !titre_range_reparable(&c.titre)) {
            j.nom = c.titre.clone();
        }
    }
    // 0.221.1 (Seb 22/11 : TerraScape perdait son affiche) : une relecture des seuls jeux installés (Epic relu par GOG
    // Galaxy sans le catalogue des possédés, commandes.rs `synchroniser_epic`) n'a pas d'image ; la carte déjà rangée
    // garde alors la sienne (jamais une image effacée par une lecture qui n'en sait rien).
    for j in l.iter_mut().filter(|j| j.image.is_none()) {
        let id = id_carte(source, j);
        if let Some(img) = avant.iter().find(|c| c.id == id).and_then(|c| c.image.clone()).filter(|i| !i.is_empty()) {
            j.image = Some(img);
        }
    }
    let presents: std::collections::BTreeSet<i64> = installes.iter().map(|j| id_carte(source, j)).collect();
    for c in avant.iter().filter(|c| !presents.contains(&c.id)) {
        let Some(cle) = c.cle_boutique.clone().filter(|k| !k.is_empty()) else { continue };
        let minutes = c.propre.and_then(|p| p.1).or(c.minutes).unwrap_or(0);
        l.push(crate::boutiques::JeuBoutique {
            id: cle,
            nom: c.titre.clone(),
            minutes,
            derniere: 0,
            installe: false,
            plateforme: c.boutique.clone().unwrap_or_default(),
            image: c.image.clone(),
            dossier: None,
            pret: None,
            succes: c.succes,
            releases: c.releases.clone().unwrap_or_default(),
            titre_douteux: false,
        });
    }
    l
}

/// Lot C4a : les jeux GOG que la ludothèque montre déjà INSTALLÉS (cartes « gog », ou de Galaxy pour GOG), quand le
/// registre de GOG ne se lit pas : ils gardent leur état « installé » (jamais basculés « pas installé » sur une lecture
/// ratée). Une carte réunie à d'autres copies compte par sa valeur propre.
pub(crate) fn installes_gog_deja_ranges(cartes: &[JeuResume]) -> Vec<crate::boutiques::JeuBoutique> {
    cartes
        .iter()
        .cloned()
        .map(crate::ludotheque::sans_reunion)
        .filter(|j| j.installe == Some(true))
        .filter_map(|j| {
            let cle = j.cle_boutique.clone().filter(|k| k.strip_prefix("gog_").is_some_and(crate::gratuits::numero_gog))?;
            Some(crate::boutiques::JeuBoutique {
                id: cle,
                nom: j.titre.clone(),
                minutes: j.minutes.unwrap_or(0),
                derniere: 0,
                installe: true,
                plateforme: "gog".into(),
                image: j.image.clone(),
                dossier: None,
                pret: None,
                succes: j.succes,
                releases: j.releases.clone().unwrap_or_default(),
                titre_douteux: false,
            })
        })
        .collect()
}

/// La carte d'un jeu de boutique dans la ludothèque (`boutique`, `cle` : où il vit ; `source` : qui l'a lu).
fn carte_de_boutique(source: &str, boutique: String, cle: String, j: &crate::boutiques::JeuBoutique) -> JeuResume {
    JeuResume {
        id: crate::ludotheque::id_boutique(&boutique, &cle),
        titre: j.nom.clone(),
        plateforme: "Windows".into(),
        statut: Some("boutique".into()),
        jaquette: Some(true),
        source: Some(source.into()),
        boutique: Some(boutique),
        cle_boutique: Some(j.id.clone()),
        installe: Some(j.installe),
        image: j.image.clone(),
        minutes: Some(j.minutes),
        succes: j.succes,
        // A6c : les copies du même jeu que Galaxy relie (la ludothèque n'en montre qu'une carte).
        releases: Some(j.releases.clone()).filter(|r| !r.is_empty()),
        ..Default::default()
    }
}

/// Le corps de `ranger_boutique`, sous le verrou du cache déjà pris.
/// `reunir` : réunir les copies tout de suite (sinon l'appelant le fait une fois, à la fin).
fn ranger_dans(c: &mut crate::ludotheque::Cache, source: &str, jeux: &[crate::boutiques::JeuBoutique], reunir: bool) -> Resultat<usize> {
    {
        // Galaxy : une carte Steam qu'une source Steam montre déjà (même id) n'est pas reprise (Steam prime).
        let steam_a_part: std::collections::BTreeSet<i64> = if source == "galaxy" { c.ids_de_source("steam")? } else { Default::default() };
        // Lot C4a : de même, une carte GOG que la source « gog » montre déjà (jeux du compte GOG et jeux GOG installés,
        // même id « gog_<id> ») n'est pas reprise par Galaxy : la source « gog » passe AVANT Galaxy, comme Steam (sinon
        // ses cartes resteraient « galaxy » et jamais « à installer » au canapé).
        let gog_a_part: std::collections::BTreeSet<i64> = if source == "galaxy" { c.ids_de_source("gog")? } else { Default::default() };
        // Les sources lues sur le PC (Epic A6d, puis toutes au lot A) : une carte seulement pour un jeu que GOG Galaxy
        // ne montre pas déjà (même id) ; celles de Galaxy suivent l'état « installé » lu chez la boutique à l'instant.
        // GOG (lot C4a) n'est jamais écarté ainsi : il passe avant Galaxy (`gog_a_part`).
        let deja_galaxy = if source != "steam" && source != "galaxy" {
            let ids: std::collections::BTreeSet<i64> = jeux.iter().filter(|j| j.installe).map(|j| id_carte(source, j)).collect();
            c.marquer_installes_galaxy(source, &ids)?;
            if source == "gog" {
                Default::default()
            } else {
                c.ids_de_source("galaxy")?
            }
        } else {
            Default::default()
        };
        let resumes: Vec<JeuResume> = jeux
            .iter()
            .filter_map(|j| {
                // Steam : l'appid ; Galaxy : « gog_123 », « steam_620 »… → (boutique, id dans la boutique).
                let (boutique, cle) = if source == "steam" {
                    ("steam".to_string(), j.id.clone())
                } else {
                    let (b, c) = j.id.split_once('_').unwrap_or(("autre", &j.id));
                    (b.to_string(), c.to_string())
                };
                if boutique == "steam" && steam_a_part.contains(&crate::ludotheque::id_boutique(&boutique, &cle)) {
                    return None;
                }
                if boutique == "gog" && gog_a_part.contains(&crate::ludotheque::id_boutique(&boutique, &cle)) {
                    return None;
                }
                if deja_galaxy.contains(&crate::ludotheque::id_boutique(&boutique, &cle)) {
                    return None;
                }
                Some(carte_de_boutique(source, boutique, cle, j))
            })
            .collect();
        c.remplacer_boutique_sans_reunir(source, &resumes)?;
        if reunir {
            c.reunir_copies()?;
        }
        Ok(resumes.len())
    }
}

impl Noyau {
    pub async fn jaquette(&self, id: i64, largeur: Option<u32>) -> Resultat<Option<Image>> {
        let s = self.session().await?;
        let Some(jeu) = s.verrou().jeu(id)? else {
            return Ok(None); // un jeu qui n'est pas dans SA ludothèque : rien.
        };
        // Contrat 1.69 (décision de Seb, 15/12) : une carte de boutique reliée à une fiche que ce profil voit prend la
        // jaquette de Firehouse ; celle de la boutique si Firehouse n'en a pas (`jaquette: false` au catalogue, ou rien
        // reçu). Hors ligne : la jaquette de Firehouse gardée, sinon celle de la boutique.
        // Seulement une vraie carte de BOUTIQUE (jamais un import `local` : ROM, jeu du disque, qui a sa propre voie).
        let carte_de_boutique = jeu.boutique.is_some() && jeu.source.as_deref() != Some("local");
        if id < 0 && carte_de_boutique {
            if let Some(f) = self.fiche_boutique_de(&s, id)? {
                let a_une = s.verrou().jeu(f)?.is_some_and(|fj| fj.jaquette != Some(false));
                if a_une {
                    if let Ok(Some(img)) = Box::pin(self.jaquette(f, largeur)).await {
                        return Ok(Some(img));
                    }
                }
            }
        }
        // Un jeu de boutique : son image publique (GOG, Steam), gardée en cache sur ce PC.
        if id < 0 {
            let cache = self.dossier.join("images-boutiques");
            let octets = match (&jeu.image, jeu.boutique.as_deref(), jeu.cle_boutique.as_deref()) {
                // Réduite à la largeur affichée AVANT d'être gardée (comme les miniatures des autres jaquettes).
                (Some(url), _, _) => match largeur {
                    Some(l) => crate::boutiques::image_reduite(&cache, url, l.clamp(100, 1000).div_ceil(100) * 100).await,
                    None => crate::boutiques::image_par_adresse(&cache, url).await,
                },
                // Steam : réduite aussi quand une largeur est demandée (cartes « à installer » de Taodbox, lot C2).
                (None, Some("steam"), Some(cle)) => match largeur {
                    Some(l) => crate::boutiques::image_steam_reduite(&cache, cle.trim_start_matches("steam_"), l.clamp(100, 1000).div_ceil(100) * 100).await,
                    None => crate::boutiques::image_steam(&cache, cle.trim_start_matches("steam_")).await,
                },
                _ => None,
            };
            drop(s);
            // Sinon (jeu importé du disque) : celle de sa fiche de base, s'il a été identifié (contrat 1.32).
            return match octets {
                Some(o) => Ok(Some(Image { type_contenu: type_image(&o), octets: o })),
                None => self.jaquette_base(id, largeur).await,
            };
        }
        // Un jeu de la ludothèque du PC : sa jaquette est sur le disque (hors ligne).
        if let Some(octets) = self.jaquette_locale(id, largeur) {
            return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
        }
        if jeu.jaquette == Some(false) {
            return Ok(None); // Firehouse dit ne pas en avoir : inutile de demander.
        }
        // Jamais l'original (contrat 1.6 : 1 à 13 Mo) : au plus la grande miniature de 1 000 pixels.
        let largeur = Some(largeur.unwrap_or(crate::locale::LARGEUR_GRANDE).clamp(100, 1000).div_ceil(100) * 100);
        let taille = largeur.map_or("orig".to_string(), |l| l.to_string());
        let empreinte: String = jeu
            .jaquette_empreinte
            .as_deref()
            .unwrap_or("x")
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(32)
            .collect();
        let prefixe = format!("{id}-{taille}-");
        let dossier = s.dossier.join("jaquettes");
        let fichier = dossier.join(format!("{prefixe}{empreinte}.img"));
        let absent = dossier.join(format!("{prefixe}{empreinte}.absent"));
        if let Ok(octets) = std::fs::read(&fichier) {
            vue(&fichier); // pour le plafond des images : les plus vues restent
            return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
        }
        if let Ok(m) = std::fs::metadata(&absent) {
            if m.modified().ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < 7 * 24 * 3600) {
                return Ok(None);
            }
        }
        std::fs::create_dir_all(&dossier)?;
        let recue = match s.source.media(id, "jaquette", largeur).await {
            Ok(r) => r,
            // Hors ligne ou serveur en panne (jamais un jeton refusé, qui doit se dire) : la même jaquette gardée à une
            // autre taille, sinon rien (une vignette par erreur au journal, hors ligne, l'inonderait).
            Err(Erreur::Reseau(_) | Erreur::Serveur(_)) => {
                let o = crate::medias::autre_largeur(&dossier, &format!("{id}-"), &empreinte, largeur.unwrap_or(1000));
                return Ok(o.map(|octets| Image { type_contenu: type_image(&octets), octets }));
            }
            Err(e) => return Err(e),
        };
        // L'ancienne jaquette de ce jeu (autre empreinte) n'a plus lieu d'être.
        if let Ok(liste) = std::fs::read_dir(&dossier) {
            for e in liste.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with(&prefixe) && e.path() != fichier {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        match recue {
            Some(img) => {
                s.garder_fichier(&fichier, &img.octets)?;
                Ok(Some(Image { type_contenu: img.type_contenu.or_else(|| type_image(&img.octets)), octets: img.octets }))
            }
            None => {
                if !s.source.est_simulee() {
                    s.garder_fichier(&absent, b"")?;
                }
                Ok(None)
            }
        }
    }

    /// La fiche d'un système (contrat 1.28 : images avec leurs crédits, fabricant, date, description) telle que
    /// Firehouse l'a donnée à CE profil ; `None` avant une synchronisation qui l'a reçue.
    pub async fn fiche_systeme(&self, nom: &str) -> Resultat<Option<Value>> {
        let s = self.session().await?;
        let fiche = s.verrou().fiche_plateforme(nom)?;
        Ok(fiche)
    }

    /// Une image d'un système (`logo`, `banniere`, `fond`, `appareil`, `icone`) pour le profil OUVERT, gardée dans SON
    /// dossier (`systemes/<clé du nom>/<type>-<largeur>-<empreinte>.img` : jamais partagée, Firehouse répond selon le
    /// jeton) et relue seulement quand son empreinte change ; hors ligne, la même image à une autre largeur.
    pub async fn image_systeme(&self, nom: &str, sorte: &str, largeur: u32) -> Resultat<Option<Image>> {
        self.image_systeme_ou(nom, sorte, largeur, false).await
    }

    /// `image_systeme` ; `remonter` : hors ligne ou serveur en panne, l'erreur remonte (le préchargement s'arrête)
    /// au lieu de la même image gardée à une autre largeur.
    pub(crate) async fn image_systeme_ou(&self, nom: &str, sorte: &str, largeur: u32, remonter: bool) -> Resultat<Option<Image>> {
        const SORTES: [&str; 5] = ["logo", "banniere", "fond", "appareil", "icone"];
        if !SORTES.contains(&sorte) {
            return Ok(None);
        }
        let s = self.session().await?;
        let fiche = s.verrou().fiche_plateforme(nom)?;
        let Some(fiche) = fiche else { return Ok(None) };
        let largeur = largeur.clamp(100, 1000).div_ceil(100) * 100;
        let dossier = s.dossier.join("systemes").join(cle_systeme(nom));
        let purger = |garder: Option<&str>| {
            for e in std::fs::read_dir(&dossier).into_iter().flatten().flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with(&format!("{sorte}-")) && !garder.is_some_and(|g| n.ends_with(&format!("-{g}.img"))) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        };
        let image = &fiche["images"][sorte];
        let empreinte: String = image["empreinte"].as_str().unwrap_or("").chars().filter(char::is_ascii_alphanumeric).take(32).collect();
        if !image.is_object() || empreinte.is_empty() {
            purger(None); // le système n'a pas (ou plus) ce visuel
            return Ok(None);
        }
        let fichier = dossier.join(format!("{sorte}-{largeur}-{empreinte}.img"));
        if let Ok(octets) = std::fs::read(&fichier) {
            vue(&fichier); // pour le plafond des images : les plus vues restent
            return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
        }
        match s.source.image_systeme(nom, sorte, image["id"].as_i64(), largeur).await {
            Ok(Some(img)) => {
                if s.garder_fichier(&fichier, &img.octets).or_else(perimee_seulement)? {
                    purger(Some(&empreinte));
                }
                Ok(Some(Image { type_contenu: img.type_contenu.or_else(|| type_image(&img.octets)), octets: img.octets }))
            }
            Ok(None) => {
                if !s.source.est_simulee() {
                    purger(None); // plus servi à CE jeton : rien de gardé pour lui
                }
                Ok(None)
            }
            Err(Erreur::Reseau(_) | Erreur::Serveur(_)) if !remonter => {
                Ok(crate::medias::autre_largeur(&dossier, &format!("{sorte}-"), &empreinte, largeur).map(|octets| Image { type_contenu: type_image(&octets), octets }))
            }
            Err(e) => Err(e),
        }
    }

    /// Un visuel d'un jeu (contrat 1.6, relevé en réel le 15/10) : le premier des `sortes` que le jeu a, en 1 000 px au
    /// plus (jamais l'original). `jaquette` dans la liste passe par `jaquette` (son cache, les jeux de boutique, la
    /// copie hors ligne) : c'est le repli de la grille (`?visuel=boite_3d,jaquette`).
    ///
    /// Gardé pour ce PC et CE profil. Quand le catalogue donne le visuel et son empreinte (`images`) : rangé par jeu
    /// (`<profil>\visuels\<id>\<type>-<largeur>-<empreinte>.img`, écrit puis renommé : jamais un fichier tronqué
    /// gardé), sans durée — relu seulement quand l'empreinte change ; alors les anciennes versions partent, TOUTES
    /// largeurs de l'empreinte en cours gardées (la grille et Taodbox ne s'effacent pas l'une l'autre). Un type absent
    /// d'`images` n'est jamais demandé, et ce qui en était gardé part (image retirée par un admin). Sinon (catalogue
    /// pas encore relu, ou empreinte absente) : l'ancien fonctionnement, redemandé après 7 jours. Hors ligne : ce qui
    /// est gardé.
    pub async fn visuel(&self, id: i64, sortes: &[&str], largeur: u32) -> Resultat<Option<Image>> {
        let s = self.session().await?;
        let Some(jeu) = s.verrou().jeu(id)? else {
            return Ok(None); // un jeu qui n'est pas dans SA ludothèque : rien.
        };
        let largeur = largeur.clamp(100, 1000).div_ceil(100) * 100;
        let dossier = s.dossier.join("visuels");
        let recent = |p: &Path| {
            std::fs::metadata(p).ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < 7 * 24 * 3600)
        };
        let du_jeu = dossier.join(id.to_string());
        // Retire ce qui est gardé de ce jeu pour ce type : tout (`garder` = None), ou tout SAUF l'empreinte en cours
        // (toutes ses largeurs). Les anciens noms (`<id>-<type>-<largeur>.img` à la racine) partent aussi.
        let purger = |sorte: &str, garder: Option<&str>| {
            let prefixe = format!("{sorte}-");
            if let Ok(l) = std::fs::read_dir(&du_jeu) {
                for e in l.flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n.starts_with(&prefixe) && !garder.is_some_and(|g| n.ends_with(&format!("-{g}.img"))) {
                        let _ = std::fs::remove_file(e.path());
                    }
                }
            }
            for ancien in [format!("{id}-{sorte}-{largeur}.img"), format!("{id}-{sorte}-{largeur}.absent")] {
                let _ = std::fs::remove_file(dossier.join(ancien));
            }
        };
        for sorte in sortes {
            // Le fond choisi par la personne parmi SES captures (✅ Seb 06/11), avant ceux de Firehouse (jamais écrasés).
            if *sorte == "choisi" {
                let choisi = crate::captures::fonds_choisis(&self.dossier.join("profils").join(&s.profil.id)).get(&id.to_string()).cloned();
                if let Some(n) = choisi.and_then(|c| crate::captures::de_ce_profil(&self.dossier, &c, &s.profil.id)) {
                    // Trop petite pour un fond net : on passe aux visuels de Firehouse (jamais le fond du thème).
                    if let Some(octets) = std::fs::read(&n.chemin).ok().filter(|o| crate::captures::assez_grande_pour_un_fond(o)) {
                        return Ok(Some(Image { octets, type_contenu: Some(crate::captures::type_image(Path::new(&n.chemin)).into()) }));
                    }
                }
                continue;
            }
            if *sorte == "jaquette" {
                if let Some(img) = self.jaquette(id, Some(largeur)).await? {
                    return Ok(Some(img));
                }
                continue;
            }
            if id <= 0 || !SORTES_VISUELS.contains(sorte) {
                continue;
            }
            let connu = match &jeu.images {
                Some(images) => match images.get(*sorte) {
                    Some(i) => i.empreinte.as_deref().map(|e| e.chars().filter(char::is_ascii_alphanumeric).take(32).collect::<String>()).filter(|e| !e.is_empty()),
                    None => {
                        purger(sorte, None);
                        continue; // le jeu n'a pas ce visuel : rien à demander
                    }
                },
                None => None,
            };
            if let Some(empreinte) = connu {
                let fichier = du_jeu.join(format!("{sorte}-{largeur}-{empreinte}.img"));
                if let Ok(octets) = std::fs::read(&fichier) {
                    vue(&fichier); // pour le plafond des images : les plus vues restent
                    return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
                }
                match s.source.media(id, sorte, Some(largeur)).await {
                    Ok(Some(img)) => {
                        // Le garder est un plus (un disque plein n'empêche pas de montrer l'image reçue) : écrit à côté
                        // puis renommé ; les anciennes versions de ce visuel partent.
                        if s.garder_fichier(&fichier, &img.octets).or_else(perimee_seulement)? {
                            purger(sorte, Some(&empreinte));
                        }
                        return Ok(Some(Image { type_contenu: img.type_contenu.or_else(|| type_image(&img.octets)), octets: img.octets }));
                    }
                    Ok(None) => continue,
                    // Hors ligne : la même image gardée à une autre largeur, sinon le type suivant.
                    Err(e) if matches!(e, Erreur::Reseau(_) | Erreur::Serveur(_)) => {
                        if let Some(octets) = crate::medias::autre_largeur(&du_jeu, &format!("{sorte}-"), &empreinte, largeur) {
                            return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
                        }
                        continue;
                    }
                    Err(e) => return Err(e),
                }
            }
            // Catalogue pas encore relu : l'ancien fonctionnement (7 jours).
            let fichier = dossier.join(format!("{id}-{sorte}-{largeur}.img"));
            let absent = dossier.join(format!("{id}-{sorte}-{largeur}.absent"));
            if recent(&fichier) {
                if let Ok(octets) = std::fs::read(&fichier) {
                    return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
                }
            }
            if recent(&absent) {
                continue;
            }
            match s.source.media(id, sorte, Some(largeur)).await {
                Ok(Some(img)) => {
                    s.garder_fichier(&fichier, &img.octets).or_else(perimee_seulement)?;
                    let _ = std::fs::remove_file(&absent);
                    return Ok(Some(Image { type_contenu: img.type_contenu.or_else(|| type_image(&img.octets)), octets: img.octets }));
                }
                Ok(None) => {
                    if !s.source.est_simulee() {
                        s.garder_fichier(&absent, b"").or_else(perimee_seulement)?;
                    }
                }
                // Hors ligne ou serveur en panne : l'ancien visuel gardé, même vieux de plus de 7 jours ; sinon le type
                // suivant (un 503 sur le fond n'empêche pas d'essayer la capture).
                Err(e) => {
                    if let Ok(octets) = std::fs::read(&fichier) {
                        return Ok(Some(Image { type_contenu: type_image(&octets), octets }));
                    }
                    if !matches!(e, Erreur::Reseau(_) | Erreur::Serveur(_)) {
                        return Err(e);
                    }
                }
            }
        }
        Ok(None)
    }

    /// Les skins servis par Firehouse (`/themes`, SANS jeton : utilisable dès l'écran « Qui joue ? »), gardés en
    /// cache pour ce PC avec leur `ETag`. `None` en mode simulé. Hors ligne : ceux gardés.
    pub async fn skins(&self, connexion: &Connexion) -> Resultat<Option<Value>> {
        if connexion.simule {
            return Ok(None);
        }
        let fichier = self.dossier.join("skins.json");
        let garde = self.skins_gardes();
        let etag = garde.as_ref().and_then(|v| v["etag"].as_str().map(String::from));
        let catalogue_garde = garde.map(|v| v["catalogue"].clone());
        match Client::public(&connexion.adresse)?.obtenir("/themes", etag.as_deref()).await {
            Ok(Reponse::NonModifie) => Ok(catalogue_garde),
            Ok(Reponse::Corps { octets, etag, .. }) => {
                let catalogue: Value = serde_json::from_slice(&octets)
                    .map_err(|_| Erreur::Serveur("Firehouse a envoyé des skins illisibles.".into()))?;
                std::fs::create_dir_all(&self.dossier)?;
                std::fs::write(&fichier, serde_json::json!({"etag": etag, "catalogue": catalogue}).to_string())?;
                Ok(Some(catalogue))
            }
            Err(Erreur::Reseau(_)) if catalogue_garde.is_some() => Ok(catalogue_garde),
            Err(e) => Err(e),
        }
    }

    fn skins_gardes(&self) -> Option<Value> {
        let t = std::fs::read_to_string(self.dossier.join("skins.json")).ok()?;
        serde_json::from_str(&t).ok()
    }

    /// La vidéo de fond d'un skin (webm), gardée pour ce PC. Son adresse est `video_api`, un chemin depuis la
    /// RACINE du serveur (contrat 1.3) : on la joint à l'origine de l'adresse, jamais à la base de l'API.
    pub async fn video_skin(&self, connexion: &Connexion, nom: &str) -> Resultat<Option<Vec<u8>>> {
        if connexion.simule {
            return Ok(None);
        }
        let Some(catalogue) = self.skins_gardes().map(|v| v["catalogue"].clone()) else { return Ok(None) };
        let Some(chemin) = catalogue["themes"][nom]["video_api"].as_str().map(String::from) else { return Ok(None) };
        if !chemin.starts_with('/') {
            return Ok(None);
        }
        let version: String = catalogue["version"].as_str().unwrap_or("x").chars().filter(char::is_ascii_alphanumeric).take(32).collect();
        let nom_sur: String = nom.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        let dossier = self.dossier.join("videos");
        let fichier = dossier.join(format!("{nom_sur}-{version}.webm"));
        if let Ok(o) = std::fs::read(&fichier) {
            return Ok(Some(o));
        }
        let octets = Client::public(&connexion.adresse)?.obtenir_absolu(&format!("{}{chemin}", origine(&connexion.adresse)?)).await?;
        std::fs::create_dir_all(&dossier)?;
        // Les vidéos d'une ancienne version des skins partent.
        if let Ok(liste) = std::fs::read_dir(&dossier) {
            for e in liste.flatten() {
                if e.file_name().to_string_lossy().starts_with(&format!("{nom_sur}-")) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        std::fs::write(&fichier, &octets)?;
        Ok(Some(octets))
    }

    pub async fn skin_personnel(&self) -> Resultat<Option<Value>> {
        let s = self.session().await?;
        match s.source.theme().await {
            Err(Erreur::Reseau(_)) => Ok(None),
            r => r,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FicheLue {
    pub fiche: Value,
    /// Vrai si Firehouse était injoignable et que la fiche vient du cache.
    pub hors_ligne: bool,
    /// Vrai si la fiche vient des médias gardés sur le PC (jeu de la ludothèque).
    pub locale: bool,
    /// La fiche demandée a été RÉUNIE à celle-ci (contrat 1.14) : l'interface montre la nouvelle à son adresse.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reunie_dans: Option<i64>,
}

/// Le type d'une image d'après ses premiers octets.
pub fn type_image(o: &[u8]) -> Option<String> {
    let t = if o.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if o.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if o.len() > 12 && &o[0..4] == b"RIFF" && &o[8..12] == b"WEBP" {
        "image/webp"
    } else if o.starts_with(b"GIF8") {
        "image/gif"
    } else {
        return None;
    };
    Some(t.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use httpmock::prelude::*;
    use serde_json::json;

    const SIMULE: Connexion = Connexion { adresse: String::new(), simule: true };

    /// ZR1-f2 : remplacer la session (ouverture, changement de jeton, reconnexion, fermeture) vide les ETag de savoir
    /// gardés en mémoire pour l'ANCIENNE session (tous ses jetons), et ceux d'un autre profil restent.
    #[tokio::test]
    async fn remplacer_la_session_vide_les_etag_de_savoir_de_l_ancienne() {
        let (d, n) = noyau();
        let dossier = d.path().join("profils").join("seb-175");
        let autre = d.path().join("profils").join("lea-175");
        let session = |dossier: &Path| Session::nouvelle(ProfilVisible { id: "seb".into(), nom: "seb".into(), protege: false }, dossier.to_path_buf(), Source::Simulee, Cache::en_memoire().unwrap());
        n.installer_session(Some(session(&dossier))).await;
        let (a, b, c) = (dossier.join("#jeton-aaa"), dossier.join("#jeton-bbb"), autre.join("#jeton-ccc"));
        for p in [&a, &b, &c] {
            crate::commandes::mods_pc::ranger_savoir_etag(p, "savoir:xcom2@", "\"e\"");
        }
        // Le changement de jeton (même dossier) passe par `installer_session`.
        n.installer_session(Some(session(&dossier))).await;
        assert!(!crate::commandes::mods_pc::savoir_etag_garde(&a, "savoir:xcom2@"));
        assert!(!crate::commandes::mods_pc::savoir_etag_garde(&b, "savoir:xcom2@"));
        assert!(crate::commandes::mods_pc::savoir_etag_garde(&c, "savoir:xcom2@"), "un autre profil garde les siens");
        crate::commandes::mods_pc::ranger_savoir_etag(&a, "savoir:xcom2@", "\"e\"");
        n.fermer().await;
        assert!(!crate::commandes::mods_pc::savoir_etag_garde(&a, "savoir:xcom2@"), "la fermeture aussi");
    }

    /// Lot A des jeux de boutique : un jeu Steam installé (avec son dossier) devient un jeu du PC lancé par Steam ;
    /// désinstallé, sa LIGNE seule part (le dossier n'est jamais touché) ; ses médias iraient dans les données de
    /// Frogtend, jamais chez Steam.
    #[test]
    fn les_jeux_steam_installes_deviennent_des_jeux_du_pc_sans_jamais_toucher_a_leur_dossier() {
        let (d, n) = noyau();
        let steam = d.path().join("steamapps").join("common").join("Portal");
        std::fs::create_dir_all(&steam).unwrap();
        std::fs::write(steam.join("portal.exe"), b"jeu").unwrap();
        let jeu = |id: &str, installe: bool, dossier: Option<&std::path::Path>| crate::boutiques::JeuBoutique {
            id: id.into(),
            nom: format!("Jeu {id}"),
            minutes: 0,
            derniere: 0,
            installe,
            plateforme: String::new(),
            image: None,
            dossier: dossier.map(|p| p.to_string_lossy().into_owned()),
            pret: Some(true),
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let l = vec![jeu("400", true, Some(&steam)), jeu("620", false, None)];
        let pc: std::collections::BTreeSet<String> = ["400".to_string()].into();
        assert_eq!(n.synchroniser_steam(&l, &pc).unwrap(), (1, 0));
        assert_eq!(n.synchroniser_steam(&l, &pc).unwrap(), (0, 0), "rien à refaire");
        // Un AUTRE profil, sans compte Steam : il ne retire rien (le jeu est toujours installé sur ce PC).
        assert_eq!(n.synchroniser_steam(&[], &pc).unwrap(), (0, 0));
        let id = crate::ludotheque::id_boutique("steam", "400");
        let j = n.registre().jeu(id).unwrap().unwrap();
        let i = j.installation.clone().unwrap();
        assert_eq!(i.boutique, Some(crate::jeux_pc::LancementBoutique { source: "steam".into(), cle: "400".into() }));
        assert_eq!(std::path::PathBuf::from(&i.dossier), steam);
        assert!(std::path::Path::new(&j.dossier).starts_with(d.path().join("boutiques")), "les médias jamais chez Steam");
        assert_eq!(crate::partie::adresse_boutique(i.boutique.as_ref().unwrap()).as_deref(), Some("steam://rungameid/400"));
        assert_eq!(crate::partie::adresse_boutique(&crate::jeux_pc::LancementBoutique { source: "steam".into(), cle: "400;calc".into() }), None);
        // Désinstallé par Steam, avec du temps de jeu : la ligne reste (le temps n'est jamais perdu).
        n.registre().compter_partie(id, 60, "x").unwrap();
        let vide = std::collections::BTreeSet::new();
        assert_eq!(n.synchroniser_steam(&[jeu("400", false, None)], &vide).unwrap(), (0, 0));
        assert!(n.registre().jeu(id).unwrap().is_some());
        // Sans temps de jeu : la ligne part, le dossier reste.
        let autre = d.path().join("steamapps").join("common").join("Autre");
        std::fs::create_dir_all(&autre).unwrap();
        let pc2: std::collections::BTreeSet<String> = ["500".to_string()].into();
        n.synchroniser_steam(&[jeu("500", true, Some(&autre))], &pc2).unwrap();
        // Bibliothèque illisible un moment (le jeu n'est plus « vu », son dossier est toujours là) : rien ne part.
        assert_eq!(n.synchroniser_steam(&[], &vide).unwrap(), (0, 0));
        // Steam l'a vraiment désinstallé (son dossier a disparu) : la ligne part.
        std::fs::remove_dir_all(&autre).unwrap();
        assert_eq!(n.synchroniser_steam(&[], &vide).unwrap(), (0, 1));
        assert!(n.registre().jeu(crate::ludotheque::id_boutique("steam", "500")).unwrap().is_none());
        assert!(steam.join("portal.exe").is_file());

        // A6 : GOG (clés Galaxy « gog_<id> »), même règle ; une synchronisation GOG ne retire JAMAIS un jeu Steam.
        let gog = d.path().join("GOG Galaxy").join("Games").join("Horizon");
        std::fs::create_dir_all(&gog).unwrap();
        let pcg: std::collections::BTreeSet<String> = ["1209025141".to_string()].into();
        let lg = vec![jeu("gog_1209025141", true, Some(&gog)), jeu("steam_620", true, None), jeu("epic_x", true, None)];
        assert_eq!(n.synchroniser_boutique("gog", &lg, &pcg).unwrap(), (1, 0), "seulement le jeu GOG avec son dossier");
        let ig = n.registre().jeu(crate::ludotheque::id_boutique("gog", "1209025141")).unwrap().unwrap().installation.unwrap();
        assert_eq!(ig.boutique, Some(crate::jeux_pc::LancementBoutique { source: "gog".into(), cle: "1209025141".into() }));
        std::fs::remove_dir_all(&steam).unwrap();
        assert_eq!(n.synchroniser_boutique("gog", &[], &std::collections::BTreeSet::new()).unwrap(), (0, 0), "le jeu Steam (dossier parti, temps de jeu) n'est pas à GOG");
        assert!(n.registre().jeu(id).unwrap().is_some());
    }

    fn noyau() -> (tempfile::TempDir, Noyau) {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(CoffreMemoire::default())).unwrap();
        (d, n)
    }

    /// Incident du 06/12 (verrous) : la synchronisation d'une boutique ne prend JAMAIS le verrou des jeux occupés en
    /// tenant celui du registre. La file des téléchargements et l'ajout d'une version les prennent dans l'autre ordre
    /// (`occupes`, puis le registre : locale.rs) ; les deux à la fois s'attendaient sans fin, et tout ce qui lit le
    /// registre ensuite (l'abri « 🛟 Tes parties d'abord… » commence par lui) restait bloqué. Ici, un autre fil tient
    /// `occupes` (comme la file) pendant la synchronisation : le registre doit rester libre pour lui.
    #[test]
    fn la_synchronisation_d_une_boutique_ne_garde_jamais_le_registre_en_attendant_les_jeux_occupes() {
        let (d, n) = noyau();
        let steam = d.path().join("steamapps").join("common").join("Parti");
        std::fs::create_dir_all(&steam).unwrap();
        let jeu = crate::boutiques::JeuBoutique {
            id: "700".into(),
            nom: "Jeu 700".into(),
            minutes: 0,
            derniere: 0,
            installe: true,
            plateforme: String::new(),
            image: None,
            dossier: Some(steam.to_string_lossy().into_owned()),
            pret: Some(true),
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let pc: std::collections::BTreeSet<String> = ["700".to_string()].into();
        assert_eq!(n.synchroniser_steam(&[jeu], &pc).unwrap(), (1, 0));
        // Désinstallé hors de Frogtend (dossier parti, disque présent) : la synchronisation doit savoir s'il est occupé.
        std::fs::remove_dir_all(&steam).unwrap();
        let n = std::sync::Arc::new(n);
        let occupes = n.occupes.lock().unwrap();
        let n2 = n.clone();
        let fil = std::thread::spawn(move || n2.synchroniser_steam(&[], &std::collections::BTreeSet::new()));
        std::thread::sleep(std::time::Duration::from_millis(300));
        // Le fil qui tient `occupes` veut maintenant le registre (comme la file) : il doit l'obtenir.
        let libre = (0..30).any(|_| {
            let ok = n.registre.try_lock().is_ok();
            if !ok {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            ok
        });
        drop(occupes);
        let r = fil.join().unwrap();
        assert!(libre, "inter-blocage : la synchronisation tenait le registre en attendant les jeux occupés");
        assert_eq!(r.unwrap(), (0, 1), "la ligne part (jeu libre, dossier disparu, sans temps de jeu)");
    }

    /// M4a : la pose d'un pack n'est tolérée que si elle est la SEULE occupation du jeu.
    #[test]
    fn seul_le_pack_exige_une_seule_occupation_et_aucun_telechargement() {
        let (_d, n) = noyau();
        assert!(!n.seul_le_pack(4), "pas occupé : pas de pack");
        n.occuper_si_libre(4).unwrap().garder();
        assert!(n.seul_le_pack(4));
        let pose = n.occuper(4);
        assert!(!n.seul_le_pack(4), "une autre occupation en plus");
        drop(pose);
        assert!(n.seul_le_pack(4));
        *n.en_cours.lock().unwrap() = Some((4, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))));
        assert!(!n.seul_le_pack(4), "un téléchargement de ce jeu");
        *n.en_cours.lock().unwrap() = None;
        n.liberer(4);
        assert!(!n.utilise(4));
    }

    /// M2c (course jeu/mod) : « libre ? » et « occupé » d'un seul tenant ; la garde rend le jeu ; `garder` le laisse
    /// occupé jusqu'à `liberer` (le lancement) ; deux fils qui se disputent le même jeu : un seul gagne.
    #[test]
    fn occuper_si_libre_est_atomique() {
        let (_d, n) = noyau();
        let g = n.occuper_si_libre(5).expect("libre");
        assert!(n.utilise(5) && n.occuper_si_libre(5).is_none());
        drop(g);
        assert!(!n.utilise(5));
        // Occupé par une autre voie (un téléchargement) : refusé, et rendu tel quel.
        let autre = n.occuper(5);
        assert!(n.occuper_si_libre(5).is_none());
        drop(autre);
        assert!(!n.utilise(5));
        // Le lancement : gardé au-delà de la garde, rendu par `liberer`.
        n.occuper_si_libre(6).unwrap().garder();
        assert!(n.utilise(6) && n.occuper_si_libre(6).is_none());
        n.liberer(6);
        assert!(!n.utilise(6));
        // Un téléchargement en cours de ce jeu : refusé (un autre jeu, non).
        *n.en_cours.lock().unwrap() = Some((8, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))));
        assert!(n.occuper_si_libre(8).is_none() && n.utilise(8));
        assert!(n.occuper_si_libre(9).is_some());
        *n.en_cours.lock().unwrap() = None;
        assert!(n.occuper_si_libre(8).is_some());
        for _ in 0..50 {
            let gagnants = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|s| {
                for _ in 0..8 {
                    s.spawn(|| {
                        if let Some(o) = n.occuper_si_libre(7) {
                            gagnants.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                            o.garder();
                        }
                    });
                }
            });
            assert_eq!(gagnants.load(std::sync::atomic::Ordering::SeqCst), 1);
            n.liberer(7);
        }
    }

    #[test]
    fn un_ancien_dossier_d_abris_a_la_racine_n_est_jamais_ecrit() {
        let (d, n) = noyau();
        n.regler_abris(Some(PathBuf::from("D:\\")));
        let e = n.dossier_abris().unwrap_err().to_string();
        assert!(e.contains("abris de parties") && e.contains("Emplacements"), "{e}");
        n.regler_abris(Some(d.path().join("Abris")));
        assert_eq!(n.dossier_abris().unwrap(), d.path().join("Abris"));
    }

    #[test]
    fn un_dossier_d_abris_deja_regle_sous_le_programme_n_est_pas_bloque() {
        // Revue du 08/12 : le refus du dossier du programme vaut au CHOIX d'un dossier, jamais à l'usage d'un réglage.
        let (_d, n) = noyau();
        let sous = std::env::current_exe().unwrap().parent().unwrap().join("Abris de parties");
        n.regler_abris(Some(sous.clone()));
        assert_eq!(n.dossier_abris().unwrap(), sous);
    }

    /// Import automatique (lot A) : les jeux installés entrent seuls ; un jeu désinstallé hors de Frogtend RESTE (« pas
    /// installé ») ; un jeu que GOG Galaxy montre déjà n'a pas de deuxième carte ; seules les cartes NOUVELLES comptent.
    #[tokio::test]
    async fn les_jeux_installes_entrent_seuls_et_ne_disparaissent_jamais() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let jeu = |id: &str, nom: &str| crate::boutiques::JeuBoutique {
            id: id.into(),
            nom: nom.into(),
            minutes: 0,
            derniere: 0,
            installe: true,
            plateforme: id.split('_').next().unwrap().into(),
            image: None,
            dossier: Some(r"D:\Jeux\X".into()),
            pret: Some(true),
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let fc3 = jeu("uplay_46", "Far Cry 3");
        let s = n.session().await.unwrap();
        let nouveaux = n.ranger_installes(&s, "uplay", &[fc3.clone(), jeu("uplay_47", "Anno")]).unwrap();
        assert_eq!(nouveaux.len(), 2);
        assert_eq!(n.ranger_installes(&s, "uplay", &[fc3.clone(), jeu("uplay_47", "Anno")]).unwrap(), Vec::<i64>::new(), "rien de nouveau");
        // Anno désinstallé hors de Frogtend : sa carte reste, « pas installé ».
        assert!(n.ranger_installes(&s, "uplay", &[fc3]).unwrap().is_empty());
        let anno = s.verrou().jeu(crate::ludotheque::id_boutique("uplay", "47")).unwrap().unwrap();
        assert_eq!((anno.titre.as_str(), anno.installe), ("Anno", Some(false)));
        assert_eq!(anno.source.as_deref(), Some("uplay"));
        // Galaxy montre déjà un jeu Epic : pas de deuxième carte, et la sienne suit l'état lu chez Epic.
        s.verrou()
            .remplacer_boutique(
                "galaxy",
                &[JeuResume { id: crate::ludotheque::id_boutique("epic", "Fortnite"), titre: "Fortnite".into(), source: Some("galaxy".into()), boutique: Some("epic".into()), cle_boutique: Some("epic_Fortnite".into()), installe: Some(false), ..Default::default() }],
            )
            .unwrap();
        let nouveaux = n.ranger_installes(&s, "epic", &[jeu("epic_Fortnite", "Fortnite")]).unwrap();
        assert!(nouveaux.is_empty(), "Galaxy le montrait déjà : pas nouveau");
        let f = s.verrou().jeu(crate::ludotheque::id_boutique("epic", "Fortnite")).unwrap().unwrap();
        assert_eq!((f.source.as_deref(), f.installe), (Some("galaxy"), Some(true)), "une seule carte, celle de Galaxy, installée");
        // L'id d'une carte : l'appid pour Steam ; « boutique_clé » sinon (une clé Xbox contient elle-même un « _ »).
        assert_eq!(id_carte("steam", &jeu("620", "Portal 2")), crate::ludotheque::id_boutique("steam", "620"));
        assert_eq!(id_carte("xboxone", &jeu("xboxone_Microsoft.MinecraftUWP_8wekyb3d8bbwe", "Minecraft")), crate::ludotheque::id_boutique("xboxone", "Microsoft.MinecraftUWP_8wekyb3d8bbwe"));
    }

    /// Lot C4a : les jeux du compte GOG (source « gog ») passent AVANT GOG Galaxy, comme Steam : une seule carte par jeu
    /// (même id `gog_<id>`), celle de la source « gog » (« à installer » au canapé) ; les nouveaux sont comptés d'après ce
    /// qui est vraiment rangé ; une carte jouée qui n'est plus dans la liste reste.
    #[tokio::test]
    async fn les_jeux_du_compte_gog_passent_avant_galaxy_sans_doublon() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let gog = |cle: &str, nom: &str, installe: bool| crate::boutiques::JeuBoutique {
            id: format!("gog_{cle}"),
            nom: nom.into(),
            minutes: 0,
            derniere: 0,
            installe,
            plateforme: "gog".into(),
            image: None,
            dossier: None,
            pret: None,
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let id_gog = |cle: &str| crate::ludotheque::id_boutique("gog", cle);
        // Galaxy montrait déjà deux jeux GOG (dont un joué 90 min) et un jeu Steam.
        let mut joue = gog("2", "Beta", false);
        joue.minutes = 90;
        let mut steam_galaxy = gog("620", "Portal 2", false);
        steam_galaxy.id = "steam_620".into();
        n.ranger_boutique("galaxy", &[gog("1", "Alpha", false), joue, steam_galaxy.clone()]).await.unwrap();
        // Le compte GOG : Alpha et Beta (déjà là par Galaxy : pas nouveaux), Gamma et Delta (nouveaux, Delta installé).
        let compte = [gog("1", "Alpha", false), gog("2", "Beta", false), gog("3", "Gamma", false), gog("4", "Delta", true)];
        let nouveaux = n.ranger_installes(&s, "gog", &compte).unwrap();
        assert_eq!(nouveaux.len(), 2, "seuls Gamma et Delta sont nouveaux");
        let installes: Vec<crate::boutiques::JeuBoutique> = compte.to_vec();
        assert_eq!(crate::commandes::nouveaux_installes("gog", &installes, &nouveaux), 1, "Delta seul installé");
        // Une seule carte par jeu, celle de la source « gog » ; Portal 2 reste à Galaxy.
        let c = s.verrou();
        for cle in ["1", "2", "3", "4"] {
            let j = c.jeu(id_gog(cle)).unwrap().unwrap();
            assert_eq!((j.source.as_deref(), j.boutique.as_deref()), (Some("gog"), Some("gog")), "{cle}");
        }
        assert_eq!(c.ids_de_source("gog").unwrap().len(), 4);
        assert_eq!(c.ids_de_source("galaxy").unwrap().len(), 1);
        drop(c);
        // Galaxy relu ensuite : il ne reprend pas les cartes GOG que la source « gog » montre (pas de doublon, pas de bascule).
        n.ranger_boutique("galaxy", &[gog("1", "Alpha", false), gog("2", "Beta", false), steam_galaxy]).await.unwrap();
        let c = s.verrou();
        assert_eq!(c.jeu(id_gog("1")).unwrap().unwrap().source.as_deref(), Some("gog"));
        assert_eq!(c.ids_de_source("galaxy").unwrap().len(), 1, "seul Portal 2 reste à Galaxy");
        drop(c);
        // Une relecture sans nouveauté : rien de nouveau ; un jeu qui n'est plus dans la liste garde sa carte.
        assert!(n.ranger_installes(&s, "gog", &compte).unwrap().is_empty());
        assert!(n.ranger_installes(&s, "gog", &compte[..1]).unwrap().is_empty());
        assert_eq!(s.verrou().ids_de_source("gog").unwrap().len(), 4, "les cartes restent (se connecter vaut accord)");
        // Registre de GOG illisible à la lecture suivante : Delta, rangé installé, le RESTE (jamais basculé « pas
        // installé » sur une lecture ratée) ; les autres restent « pas installés ».
        n.ranger_installes(&s, "gog", &compte).unwrap();
        let cartes = s.verrou().jeux_de_source("gog").unwrap();
        let deja = installes_gog_deja_ranges(&cartes);
        assert_eq!(deja.iter().map(|j| j.id.as_str()).collect::<Vec<_>>(), ["gog_4"]);
        let l = crate::boutiques_pc::fusion_gog(compte.iter().map(|j| crate::boutiques::JeuBoutique { installe: false, ..j.clone() }).collect(), &deja, &[]);
        assert!(n.ranger_installes(&s, "gog", &l).unwrap().is_empty());
        let c = s.verrou();
        assert_eq!(c.jeu(id_gog("4")).unwrap().unwrap().installe, Some(true), "Delta toujours installé");
        assert_eq!(c.jeu(id_gog("3")).unwrap().unwrap().installe, Some(false));
    }

    /// Lot B : les jeux POSSÉDÉS entrent avec les installés, « pas installé » ; un jeu installé ET possédé n'a qu'une
    /// carte ; un jeu possédé qui s'installe passe « installé » à la relecture suivante ; le filtre les distingue.
    #[tokio::test]
    async fn les_jeux_possedes_entrent_pas_installes_et_ne_font_qu_une_carte_avec_l_installe() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let jeu = |cle: &str, nom: &str, installe: bool| crate::boutiques::JeuBoutique {
            id: format!("epic_{cle}"),
            nom: nom.into(),
            minutes: 0,
            derniere: 0,
            installe,
            plateforme: "epic".into(),
            image: (!installe).then(|| format!("https://cdn1.epicgames.com/item/ns/{cle}")),
            dossier: installe.then(|| r"D:\Jeux\X".into()),
            pret: installe.then_some(true),
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let installes = crate::boutiques_pc::lire_epic(Some(vec![crate::boutiques::JeuEpic { app: "6ef1".into(), namespace: "n".into(), item: "i".into(), nom: "TerraScape".into(), dossier: PathBuf::from(r"D:\J"), exe: String::new() }]));
        let possedes = Some(vec![jeu("6ef1", "TerraScape", false), jeu("Catnip", "Borderlands 3", false)]);
        let cartes = crate::boutiques_pc::fusion_possedes(installes, possedes).unwrap();
        let nouveaux = n.ranger_installes(&s, "epic", &cartes).unwrap();
        assert_eq!(nouveaux.len(), 2, "les possédés comptent aussi");
        assert_eq!(crate::commandes::nouveaux_installes("epic", &cartes, &nouveaux), 1, "dont 1 installé");
        let carte = |cle: &str| s.verrou().jeu(crate::ludotheque::id_boutique("epic", cle)).unwrap().unwrap();
        let t = carte("6ef1");
        assert_eq!((t.installe, t.image.as_deref()), (Some(true), Some("https://cdn1.epicgames.com/item/ns/6ef1")), "une carte, installée, avec la jaquette du catalogue");
        assert_eq!(carte("Catnip").installe, Some(false));
        assert_eq!(s.verrou().jeux_de_source("epic").unwrap().len(), 2, "TerraScape une seule fois");
        // Le filtre « Installés / Pas installés ».
        let filtre = |i: bool| s.verrou().lister(&crate::ludotheque::Filtre { installe: Some(i), boutique: Some("epic".into()), ..Default::default() }, Some(&[]), &[]).unwrap().jeux.iter().map(|j| j.titre.clone()).collect::<Vec<_>>();
        assert_eq!((filtre(true), filtre(false)), (vec!["TerraScape".to_string()], vec!["Borderlands 3".to_string()]));
        // Borderlands 3 s'installe : à la relecture suivante, il passe « installé », sans nouvelle carte.
        let mut b3 = jeu("Catnip", "Borderlands 3", true);
        b3.image = None;
        let cartes = crate::boutiques_pc::fusion_possedes(Some(vec![cartes.iter().find(|j| j.installe).unwrap().clone(), b3]), Some(vec![jeu("Catnip", "Borderlands 3", false)])).unwrap();
        assert!(n.ranger_installes(&s, "epic", &cartes).unwrap().is_empty());
        assert_eq!(carte("Catnip").installe, Some(true));
        assert!(carte("Catnip").image.is_some(), "la jaquette du catalogue reste");
    }

    fn possede_epic(cle: &str, nom: &str) -> crate::boutiques::JeuBoutique {
        crate::boutiques::JeuBoutique {
            id: format!("epic_{cle}"),
            nom: nom.into(),
            minutes: 0,
            derniere: 0,
            installe: false,
            plateforme: "epic".into(),
            image: None,
            dossier: None,
            pret: None,
            succes: None,
            releases: vec![],
            titre_douteux: false,
        }
    }

    /// ✅ Seb 20/11 : un changement de compte Steam retire les cartes de l'ancien compte jamais installées ni jouées ;
    /// les installées, jouées ou réunies restent, et aucune carte d'une autre source n'est touchée.
    #[tokio::test]
    async fn un_changement_de_compte_steam_ne_retire_que_les_jeux_jamais_installes_ni_joues() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let steam = |appid: &str, nom: &str| crate::boutiques::JeuBoutique { id: appid.into(), plateforme: String::new(), ..possede_epic("x", nom) };
        let mut installe = steam("620", "Portal 2");
        installe.installe = true;
        let mut joue = steam("400", "Portal");
        joue.minutes = 12;
        n.ranger_installes(&s, "steam", &[installe, joue, steam("70", "Half-Life"), steam("220", "Half-Life 2"), steam("10", "Counter-Strike")]).unwrap();
        // Un jeu Epic possédé, jamais joué : d'une autre source, jamais touché.
        n.ranger_installes(&s, "epic", &[possede_epic("B3", "Borderlands 3")]).unwrap();
        // GOG Galaxy relie SA copie à Half-Life 2 : réunie, elle reste.
        s.verrou()
            .remplacer_boutique(
                "galaxy",
                &[JeuResume {
                    id: crate::ludotheque::id_boutique("gog", "2"),
                    titre: "Half-Life 2".into(),
                    source: Some("galaxy".into()),
                    boutique: Some("gog".into()),
                    cle_boutique: Some("gog_2".into()),
                    installe: Some(false),
                    releases: Some(vec!["gog_2".into(), "steam_220".into()]),
                    ..Default::default()
                }],
            )
            .unwrap();
        assert_eq!(n.retirer_ancien_compte_steam(&s).unwrap(), 2, "Half-Life et Counter-Strike");
        let la = |b: &str, c: &str| s.verrou().contient(crate::ludotheque::id_boutique(b, c)).unwrap();
        assert!(la("steam", "620") && la("steam", "400") && la("steam", "220"), "l'installé, le joué et le réuni restent");
        assert!(!la("steam", "70") && !la("steam", "10"));
        assert!(la("epic", "B3") && la("gog", "2"), "les autres sources ne bougent pas");
    }

    /// Le ménage d'un changement de compte Steam, quand un AUTRE profil est ouvert entre-temps : rien chez personne, il
    /// reste en attente et se fait à la prochaine ouverture du bon profil.
    #[tokio::test]
    async fn le_menage_d_un_changement_de_compte_attend_le_bon_profil() {
        let (d, n) = noyau();
        let seb = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        let lea = n.creer_profil("Léa", Some("5678"), None).unwrap().id;
        let steam = |appid: &str, nom: &str| crate::boutiques::JeuBoutique { id: appid.into(), plateforme: String::new(), ..possede_epic("x", nom) };
        let dossier = d.path().join("profils").join(&seb);
        n.ouvrir(&seb, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        n.ranger_installes(&s, "steam", &[steam("70", "Half-Life")]).unwrap();
        crate::boutiques::noter_connexion_steam(&dossier, "76561197960287930", "t1").unwrap();
        // Rien en attente : rien à faire.
        assert!(crate::commandes::menage_ancien_compte_steam(&n, &seb).await);
        assert!(crate::boutiques::noter_connexion_steam(&dossier, "76561198000000000", "t2").unwrap());
        drop(s);
        // Léa est ouverte : le ménage de Seb attend.
        n.ouvrir(&lea, Some("5678"), &SIMULE).await.unwrap();
        assert!(!crate::commandes::menage_ancien_compte_steam(&n, &seb).await);
        assert!(crate::boutiques::lire(&dossier).unwrap().menage_ancien_compte);
        // Seb rouvert : fait, puis effacé.
        n.ouvrir(&seb, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        assert!(s.verrou().contient(crate::ludotheque::id_boutique("steam", "70")).unwrap());
        assert!(crate::commandes::menage_ancien_compte_steam(&n, &seb).await);
        assert!(!s.verrou().contient(crate::ludotheque::id_boutique("steam", "70")).unwrap());
        assert!(!crate::boutiques::lire(&dossier).unwrap().menage_ancien_compte);
    }

    /// « Oublier ma connexion Steam » oublie le compte et la clé, JAMAIS les cartes de la ludothèque (Seb 20/11).
    #[tokio::test]
    async fn oublier_le_compte_steam_garde_toutes_les_cartes() {
        let (d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let steam = |appid: &str, nom: &str| crate::boutiques::JeuBoutique { id: appid.into(), plateforme: String::new(), ..possede_epic("x", nom) };
        n.ranger_installes(&s, "steam", &[steam("70", "Half-Life"), steam("620", "Portal 2")]).unwrap();
        let dossier = d.path().join("profils").join(&id);
        crate::boutiques::noter_connexion_steam(&dossier, "76561197960287930", "t").unwrap();
        n.coffre.ranger(&crate::boutiques::nom_secret(&id, "steam"), "0123456789abcdef0123456789abcdef").unwrap();
        crate::commandes::oublier_compte_steam(&n, &id).unwrap();
        let c = crate::boutiques::lire(&dossier).unwrap();
        assert!(c.steamid.is_empty() && c.connecte_le.is_empty() && c.jeux.is_empty(), "le compte est oublié");
        assert_eq!(c.steamid_precedent, "76561197960287930", "seul le compte d'avant reste");
        assert_eq!(n.coffre.lire(&crate::boutiques::nom_secret(&id, "steam")).unwrap(), None, "la clé aussi");
        let la = |c: &str| s.verrou().contient(crate::ludotheque::id_boutique("steam", c)).unwrap();
        assert!(la("70") && la("620"), "les cartes restent");
    }

    /// Relecture : le titre juste d'une carte déjà rangée (manifeste, jeu installé) n'est jamais remplacé par un titre
    /// douteux du catalogue quand le jeu est désinstallé ; un jeu possédé qui disparaît du catalogue reste (B).
    #[tokio::test]
    async fn un_titre_douteux_ne_remplace_jamais_le_titre_juste_et_un_possede_disparu_reste() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let mut sims = possede_epic("Sims", "Les Sims™ 4");
        sims.installe = true;
        n.ranger_installes(&s, "epic", &[sims, possede_epic("Golf", "WHAT THE GOLF?")]).unwrap();
        // Désinstallé : le catalogue dit « Les Sims? 4 » (douteux).
        let mut abime = possede_epic("Sims", "Les Sims? 4");
        abime.titre_douteux = true;
        n.ranger_installes(&s, "epic", &[abime.clone()]).unwrap();
        let carte = |cle: &str| s.verrou().jeu(crate::ludotheque::id_boutique("epic", cle)).unwrap().unwrap();
        assert_eq!((carte("Sims").titre.as_str(), carte("Sims").installe), ("Les Sims™ 4", Some(false)), "le titre juste reste");
        // B : « WHAT THE GOLF? » a disparu du catalogue (autre compte) : sa carte reste, « pas installé ».
        assert_eq!((carte("Golf").titre.as_str(), carte("Golf").installe), ("WHAT THE GOLF?", Some(false)));
        // Un titre NON douteux (renommé chez Epic) est repris.
        n.ranger_installes(&s, "epic", &[possede_epic("Sims", "The Sims 4")]).unwrap();
        assert_eq!(carte("Sims").titre, "The Sims 4");
    }

    /// Une relecture sans nouveauté n'écrit RIEN ; la réunion des copies n'écrit que ce qui change.
    #[tokio::test]
    async fn une_relecture_sans_nouveaute_n_ecrit_rien() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let cartes = vec![possede_epic("A", "Jeu A"), possede_epic("B", "Jeu B")];
        n.ranger_installes_sans_reunir(&s, "epic", &cartes).unwrap();
        n.reunir_copies(&s).unwrap();
        let ecritures = || s.verrou().total_changements();
        let avant = ecritures();
        assert!(n.ranger_installes_sans_reunir(&s, "epic", &cartes).unwrap().is_empty());
        assert_eq!(n.reunir_copies(&s).unwrap(), 0, "rien à réunir de nouveau");
        assert_eq!(ecritures(), avant, "aucune ligne écrite");
        // Une carte qui change : écrite.
        n.ranger_installes_sans_reunir(&s, "epic", &[possede_epic("A", "Jeu A (nouveau nom)"), possede_epic("B", "Jeu B")]).unwrap();
        assert!(ecritures() > avant);
    }

    /// ✅ Seb 18/11 (A) : les possédés n'entrent qu'avec l'accord du profil ; refusés, les cartes possédées jamais
    /// installées et jamais jouées sont retirées, jamais une carte installée, jouée ou au registre du PC.
    #[tokio::test]
    async fn les_possedes_n_entrent_qu_avec_l_accord_et_un_refus_ne_retire_que_les_jamais_joues() {
        let installe = {
            let mut j = possede_epic("T", "TerraScape");
            j.installe = true;
            j.dossier = Some(r"D:\J".into());
            j
        };
        let possedes = Some(vec![possede_epic("T", "TerraScape"), possede_epic("B3", "Borderlands 3")]);
        assert_eq!(crate::commandes::cartes_pc(vec![installe.clone()], possedes.clone(), false).len(), 1, "sans accord : les installés seuls");
        assert_eq!(crate::commandes::cartes_pc(vec![installe.clone()], possedes, true).len(), 2, "avec accord : les possédés aussi");
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let mut joue = possede_epic("J", "Joué");
        joue.minutes = 30;
        n.ranger_installes(&s, "epic", &[installe, possede_epic("B3", "Borderlands 3"), joue]).unwrap();
        n.ranger_installes(&s, "uplay", &[crate::boutiques::JeuBoutique { id: "uplay_54".into(), plateforme: "uplay".into(), ..possede_epic("x", "Assassin's Creed III") }]).unwrap();
        assert_eq!(n.retirer_possedes(&s, &crate::boutiques_pc::BOUTIQUES_POSSEDES).unwrap(), 2, "Borderlands 3 et AC3");
        let la = |b: &str, c: &str| s.verrou().contient(crate::ludotheque::id_boutique(b, c)).unwrap();
        assert!(la("epic", "T") && la("epic", "J"), "l'installé et le joué restent");
        assert!(!la("epic", "B3") && !la("uplay", "54"));
    }

    /// 0.219.1 (Seb 22/11) : les cartes GOG classées PAS des jeux partent ; jamais une installée, jouée ou d'une autre
    /// source, ni une carte hors de la liste visée.
    #[tokio::test]
    async fn les_cartes_gog_qui_ne_sont_pas_des_jeux_partent_seules() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        let gog = |cle: &str, nom: &str| crate::boutiques::JeuBoutique { id: format!("gog_{cle}"), plateforme: "gog".into(), ..possede_epic("x", nom) };
        let mut installe = gog("3", "REDmod installé");
        installe.installe = true;
        let mut joue = gog("4", "Joué");
        joue.minutes = 5;
        n.ranger_installes(&s, "gog", &[gog("1", "Jeu GOG 1"), gog("2", "Vrai jeu"), installe, joue]).unwrap();
        n.ranger_installes(&s, "epic", &[possede_epic("1", "Epic")]).unwrap();
        let carte = |b: &str, c: &str| crate::ludotheque::id_boutique(b, c);
        let vises: std::collections::BTreeSet<i64> = [carte("gog", "1"), carte("gog", "3"), carte("gog", "4"), carte("epic", "1")].into();
        assert_eq!(n.retirer_cartes_gog_ecartees(&s, &vises).unwrap(), 1, "seulement la carte GOG jamais installée ni jouée");
        let la = |b: &str, c: &str| s.verrou().contient(carte(b, c)).unwrap();
        assert!(!la("gog", "1"));
        assert!(la("gog", "2") && la("gog", "3") && la("gog", "4") && la("epic", "1"));
        assert_eq!(n.retirer_cartes_gog_ecartees(&s, &Default::default()).unwrap(), 0);
    }

    /// Un refus ne retire jamais une carte possédée qu'une AUTRE carte rattache (Galaxy) ; et la suppression revérifie
    /// la source et l'état au moment de supprimer.
    #[tokio::test]
    async fn un_refus_ne_retire_jamais_une_carte_reunie_ni_une_carte_qui_a_change() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let s = n.session().await.unwrap();
        n.ranger_installes(&s, "epic", &[possede_epic("B3", "Borderlands 3"), possede_epic("Seul", "Jeu seul")]).unwrap();
        // GOG Galaxy relie SA copie à la carte Epic (la liste est sur la carte de Galaxy, pas sur celle d'Epic).
        s.verrou()
            .remplacer_boutique(
                "galaxy",
                &[JeuResume {
                    id: crate::ludotheque::id_boutique("gog", "1"),
                    titre: "Borderlands 3".into(),
                    source: Some("galaxy".into()),
                    boutique: Some("gog".into()),
                    cle_boutique: Some("gog_1".into()),
                    installe: Some(false),
                    releases: Some(vec!["gog_1".into(), "epic_B3".into()]),
                    ..Default::default()
                }],
            )
            .unwrap();
        let b3 = crate::ludotheque::id_boutique("epic", "B3");
        assert!(s.verrou().jeu(b3).unwrap().unwrap().maitre.is_some(), "réunie par la liste de Galaxy");
        assert_eq!(n.retirer_possedes(&s, &crate::boutiques_pc::BOUTIQUES_POSSEDES).unwrap(), 1, "le jeu seul seulement");
        assert!(s.verrou().contient(b3).unwrap());
        // La suppression revérifie : une carte installée, d'une autre source, ou de Galaxy n'est jamais retirée.
        let mut installe = possede_epic("I", "Installé");
        installe.installe = true;
        n.ranger_installes(&s, "epic", &[installe]).unwrap();
        n.ranger_installes(&s, "uplay", &[crate::boutiques::JeuBoutique { id: "uplay_9".into(), plateforme: "uplay".into(), ..possede_epic("x", "Ubi") }]).unwrap();
        let ids = [crate::ludotheque::id_boutique("epic", "I"), crate::ludotheque::id_boutique("gog", "1"), crate::ludotheque::id_boutique("uplay", "9")];
        assert_eq!(s.verrou().retirer_possedes_non_installes(&ids).unwrap(), 1, "seulement la carte Ubisoft pas installée");
        assert!(s.verrou().contient(ids[0]).unwrap() && s.verrou().contient(ids[1]).unwrap());
    }

    /// RÉEL, LECTURE SEULE : le coût du rangement des jeux possédés d'Epic (catalogue lu EN PLACE, ludothèque dans un
    /// dossier temporaire). La 1re fois = ce que coûtait CHAQUE ouverture avant (tout effacé, réécrit et réuni) ; la 2e
    /// = une ouverture sans nouveauté aujourd'hui.
    /// `cargo test --lib essai_rangement_possedes -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn essai_rangement_possedes() {
        let d = tempfile::tempdir().unwrap();
        let mut c = crate::ludotheque::Cache::ouvrir(&d.path().join("ludotheque.db")).unwrap();
        let t = std::time::Instant::now();
        let l = crate::boutiques_pc::possedes_epic(crate::boutiques_pc::catalogue_epic().as_deref()).expect("catalogue Epic");
        println!("lecture du catalogue : {} jeux en {:?}", l.len(), t.elapsed());
        for tour in 1..=3 {
            let t = std::time::Instant::now();
            ranger_dans(&mut c, "epic", &l, false).unwrap();
            let r = c.reunir_copies().unwrap();
            println!("rangement n° {tour} : {:?} ({r} carte(s) réécrite(s) par la réunion)", t.elapsed());
        }
        // L'ancienne façon, à chaque ouverture : tout effacé et réinséré, puis toutes les cartes réécrites.
        let t = std::time::Instant::now();
        c.remplacer_boutique_sans_reunir("epic", &[]).unwrap();
        ranger_dans(&mut c, "epic", &l, true).unwrap();
        println!("ancienne façon (effacer, réécrire, réunir) : {:?}", t.elapsed());
    }

    /// BLOQUANT des experts (18/11) : la session est prise AU DÉBUT ; un profil changé pendant la relecture ne reçoit
    /// rien (ni l'ancien, qui n'est plus ouvert).
    #[tokio::test]
    async fn un_profil_change_pendant_la_relecture_ne_recoit_pas_les_cartes_de_l_autre() {
        let (_d, n) = noyau();
        let a = n.creer_profil("A", Some("1234"), None).unwrap().id;
        let b = n.creer_profil("B", Some("5678"), None).unwrap().id;
        n.ouvrir(&a, Some("1234"), &SIMULE).await.unwrap();
        let sa = n.session().await.unwrap();
        n.ouvrir(&b, Some("5678"), &SIMULE).await.unwrap();
        let j = crate::boutiques::JeuBoutique { id: "uplay_46".into(), nom: "Far Cry 3".into(), minutes: 0, derniere: 0, installe: true, plateforme: "uplay".into(), image: None, dossier: None, pret: None, succes: None, releases: vec![], titre_douteux: false };
        assert!(n.ranger_installes(&sa, "uplay", &[j]).is_err(), "session de A périmée : rien n'est écrit");
        let sb = n.session().await.unwrap();
        assert_eq!(sb.profil.id, b);
        assert!(!sb.verrou().contient(crate::ludotheque::id_boutique("uplay", "46")).unwrap(), "rien chez B");
    }

    #[test]
    fn un_jeu_desinstalle_avec_du_temps_n_est_plus_jouable_et_un_disque_absent_ne_change_rien() {
        let (d, n) = noyau();
        let dossier = d.path().join("Ubisoft").join("Far Cry 3");
        std::fs::create_dir_all(&dossier).unwrap();
        let jeu = |dossier: &std::path::Path| crate::boutiques::JeuBoutique {
            id: "uplay_46".into(),
            nom: "Far Cry 3".into(),
            minutes: 0,
            derniere: 0,
            installe: true,
            plateforme: "uplay".into(),
            image: None,
            dossier: Some(dossier.to_string_lossy().into_owned()),
            pret: None,
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let pc: std::collections::BTreeSet<String> = ["46".to_string()].into();
        n.synchroniser_boutique("uplay", &[jeu(&dossier)], &pc).unwrap();
        let id = crate::ludotheque::id_boutique("uplay", "46");
        // Le même dossier écrit autrement (« / », majuscules) : aucune bascule.
        let autre_forme = std::path::PathBuf::from(dossier.to_string_lossy().replace('\\', "/").to_uppercase());
        n.synchroniser_boutique("uplay", &[jeu(&autre_forme)], &pc).unwrap();
        assert_eq!(n.registre().jeu(id).unwrap().unwrap().installation.unwrap().dossier, dossier.to_string_lossy(), "pas réécrit");
        n.registre().compter_partie(id, 60, "x").unwrap();
        // Désinstallé par Ubisoft (dossier parti), avec du temps de jeu : la ligne reste, plus jouable.
        std::fs::remove_dir_all(&dossier).unwrap();
        let vide = std::collections::BTreeSet::new();
        assert_eq!(n.synchroniser_boutique("uplay", &[], &vide).unwrap(), (0, 0));
        let j = n.registre().jeu(id).unwrap().unwrap();
        assert!(j.installation.is_none() && j.temps_jeu == 60, "gardée, temps compris, sans installation");
        // Réinstallé : de nouveau jouable.
        std::fs::create_dir_all(&dossier).unwrap();
        n.synchroniser_boutique("uplay", &[jeu(&dossier)], &pc).unwrap();
        assert!(n.registre().jeu(id).unwrap().unwrap().installation.is_some());
        // Un disque absent (lecteur débranché) : ni retrait, ni changement.
        // Une lettre de lecteur absente de CE PC (jamais un serveur réseau : son délai d'attente ralentirait le test).
        let lettre = ('D'..='Z').rev().find(|l| !std::path::Path::new(&format!(r"{l}:\")).exists()).expect("une lettre libre");
        let absent = std::path::PathBuf::from(format!(r"{lettre}:\Jeux\Anno"));
        assert!(!disque_present(&absent) && disque_present(d.path()));
        let j2 = crate::boutiques::JeuBoutique { id: "uplay_47".into(), ..jeu(&dossier) };
        let pc2: std::collections::BTreeSet<String> = ["47".to_string()].into();
        let d47 = d.path().join("Anno");
        std::fs::create_dir_all(&d47).unwrap();
        n.synchroniser_boutique("uplay", &[crate::boutiques::JeuBoutique { dossier: Some(d47.to_string_lossy().into_owned()), ..j2 }], &pc2).unwrap();
        let id47 = crate::ludotheque::id_boutique("uplay", "47");
        let mut i = n.registre().jeu(id47).unwrap().unwrap().installation.unwrap();
        i.dossier = absent.to_string_lossy().into_owned();
        n.registre().changer_installation(id47, Some(&i)).unwrap();
        n.synchroniser_boutique("uplay", &[], &vide).unwrap();
        assert!(n.registre().jeu(id47).unwrap().unwrap().installation.is_some(), "disque absent : « inconnu », rien ne bouge");
    }

    /// 0.221.1 (Seb 22/11, TerraScape) : une relecture des seuls installés (sans catalogue, donc sans image) ne fait
    /// jamais perdre l'image d'une carte installée déjà rangée ; une image lue à l'instant reste prioritaire.
    #[test]
    fn une_carte_installee_relue_sans_image_garde_la_sienne() {
        let avant = vec![JeuResume {
            id: crate::ludotheque::id_boutique("epic", "6ef17d9f"),
            titre: "TerraScape".into(),
            source: Some("epic".into()),
            boutique: Some("epic".into()),
            cle_boutique: Some("epic_6ef17d9f".into()),
            installe: Some(true),
            image: Some("https://cdn1.epicgames.com/terrascape.png".into()),
            ..Default::default()
        }];
        let lu = crate::boutiques::JeuBoutique {
            id: "epic_6ef17d9f".into(),
            nom: "TerraScape".into(),
            minutes: 0,
            derniere: 0,
            installe: true,
            plateforme: "epic".into(),
            image: None,
            dossier: Some(r"D:\Jeux\TerraScape".into()),
            pret: None,
            succes: None,
            releases: vec![],
            titre_douteux: false,
        };
        let l = fusion_installes("epic", std::slice::from_ref(&lu), &avant);
        assert_eq!((l.len(), l[0].image.as_deref(), l[0].installe), (1, Some("https://cdn1.epicgames.com/terrascape.png"), true));
        let neuve = crate::boutiques::JeuBoutique { image: Some("https://cdn1.epicgames.com/nouvelle.png".into()), ..lu };
        assert_eq!(fusion_installes("epic", &[neuve], &avant)[0].image.as_deref(), Some("https://cdn1.epicgames.com/nouvelle.png"));
    }

    /// Une carte rangée avant la 0.264 au titre abîmé (« Cyberpunk 2077? ») ne l'emporte plus sur la lecture réparée
    /// (douteuse) « Cyberpunk 2077 », à l'affichage comme à l'envoi ; une carte saine l'emporte toujours (15/12).
    #[test]
    fn une_carte_au_titre_abime_ne_l_emporte_pas_sur_la_lecture_reparee() {
        let carte = |cle: &str, titre: &str| JeuResume {
            id: crate::ludotheque::id_boutique("epic", cle),
            titre: titre.into(),
            source: Some("epic".into()),
            boutique: Some("epic".into()),
            cle_boutique: Some(format!("epic_{cle}")),
            ..Default::default()
        };
        let mut cyber = possede_epic("Cyber", &crate::boutiques_pc::reparer_titre_epic("Cyberpunk 2077?"));
        cyber.titre_douteux = true;
        let mut sims = possede_epic("Sims", "Les Sims? 4");
        sims.titre_douteux = true;
        let avant = vec![carte("Cyber", "Cyberpunk 2077?"), carte("Sims", "Les Sims™ 4"), carte("Golf", "WHAT THE GOLF?")];
        let mut golf = possede_epic("Golf", "WHAT THE GOLF?");
        golf.titre_douteux = true;
        let lus = vec![cyber, sims, golf];
        let noms = |l: &[crate::boutiques::JeuBoutique]| l.iter().map(|j| j.nom.clone()).collect::<Vec<_>>();
        let attendus = ["Cyberpunk 2077", "Les Sims™ 4", "WHAT THE GOLF?"];
        assert_eq!(noms(&fusion_installes("epic", &lus, &avant)), attendus);
        let titres: std::collections::BTreeMap<i64, String> = avant.iter().map(|j| (j.id, j.titre.clone())).collect();
        let mut envoi = lus.clone();
        garder_titres_ranges("epic", &mut envoi, &titres);
        assert_eq!(noms(&envoi), attendus, "Firehouse reçoit le titre réparé, jamais « Cyberpunk 2077? »");
    }

    /// Nouveau lanceur Epic sans catalogue (10/12) : le jeu lu porte son AppName pour nom (titre douteux) ; la carte
    /// déjà rangée garde son titre, à l'affichage (`fusion_installes`) comme à l'envoi (`garder_titres_ranges`).
    #[test]
    fn un_jeu_epic_lu_sans_catalogue_garde_le_titre_de_sa_carte() {
        let app = "ac82db5035584c7f8a2c548d98c86b2c";
        let dossier = tempfile::tempdir().unwrap();
        let jeu_epic = crate::boutiques::JeuEpic {
            app: app.into(),
            namespace: "c8738a4d".into(),
            item: "758ef611".into(),
            nom: app.into(),
            dossier: dossier.path().to_path_buf(),
            exe: "SkyrimSELauncher.exe".into(),
        };
        let lus = crate::boutiques_pc::lire_epic(Some(vec![jeu_epic])).unwrap();
        assert!(lus[0].titre_douteux, "nom = AppName : douteux");
        let avant = vec![JeuResume {
            id: crate::ludotheque::id_boutique("epic", app),
            titre: "The Elder Scrolls V: Skyrim Special Edition".into(),
            source: Some("epic".into()),
            boutique: Some("epic".into()),
            cle_boutique: Some(format!("epic_{app}")),
            installe: Some(true),
            ..Default::default()
        }];
        assert_eq!(fusion_installes("epic", &lus, &avant)[0].nom, "The Elder Scrolls V: Skyrim Special Edition");
        let titres: std::collections::BTreeMap<i64, String> = avant.iter().map(|j| (j.id, j.titre.clone())).collect();
        let mut envoi = lus.clone();
        garder_titres_ranges("epic", &mut envoi, &titres);
        assert_eq!(envoi[0].nom, "The Elder Scrolls V: Skyrim Special Edition", "jamais la clé envoyée à Firehouse");
        // Sans carte rangée : rien de mieux à envoyer ; un titre SÛR n'est jamais remplacé.
        let mut seul = lus.clone();
        garder_titres_ranges("epic", &mut seul, &Default::default());
        assert_eq!(seul[0].nom, app);
        let mut sur = lus.clone();
        sur[0].titre_douteux = false;
        sur[0].nom = "Skyrim (titre lu)".into();
        garder_titres_ranges("epic", &mut sur, &titres);
        assert_eq!(sur[0].nom, "Skyrim (titre lu)");
        // Le catalogue des possédés, lui, donne son titre sûr au jeu installé nommé par son AppName.
        let mut possede = lus[0].clone();
        possede.installe = false;
        possede.titre_douteux = false;
        possede.nom = "The Elder Scrolls V: Skyrim Special Edition".into();
        let f = crate::boutiques_pc::fusion_possedes(Some(lus), Some(vec![possede])).unwrap();
        assert_eq!((f.len(), f[0].nom.as_str(), f[0].titre_douteux, f[0].installe), (1, "The Elder Scrolls V: Skyrim Special Edition", false, true));
    }

    #[test]
    fn une_carte_desinstallee_garde_son_nom_son_image_et_son_temps() {
        let avant = vec![JeuResume {
            id: crate::ludotheque::id_boutique("gog", "1"),
            titre: "Cyberpunk 2077".into(),
            source: Some("gog".into()),
            boutique: Some("gog".into()),
            cle_boutique: Some("gog_1".into()),
            installe: Some(true),
            image: Some("https://images.gog.com/a.webp".into()),
            minutes: Some(999),
            propre: Some((Some(true), Some(92))),
            ..Default::default()
        }];
        let l = fusion_installes("gog", &[], &avant);
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].id.as_str(), l[0].nom.as_str(), l[0].installe, l[0].minutes), ("gog_1", "Cyberpunk 2077", false, 92), "le temps PROPRE à la copie");
        assert_eq!(l[0].image.as_deref(), Some("https://images.gog.com/a.webp"));
        // Toujours installé : la lecture du PC fait foi, pas de doublon.
        let lu = crate::boutiques::JeuBoutique { id: "gog_1".into(), nom: "Cyberpunk 2077".into(), minutes: 0, derniere: 0, installe: true, plateforme: "gog".into(), image: None, dossier: None, pret: None, succes: None, releases: vec![], titre_douteux: false };
        assert_eq!(fusion_installes("gog", &[lu], &avant).len(), 1);
    }

    #[tokio::test]
    async fn rien_n_est_lisible_sans_profil_ouvert() {
        let (_d, n) = noyau();
        assert!(matches!(n.lister(&Filtre::default()).await, Err(Erreur::Profil(_))));
    }

    #[tokio::test]
    async fn synchroniser_en_simule_remplit_la_ludotheque() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let pages = std::sync::Mutex::new(0);
        let b = n.synchroniser(|p, _| *pages.lock().unwrap() = p).await.unwrap();
        assert!(b.jeux > 30 && b.simule);
        assert_eq!(*pages.lock().unwrap(), b.pages);
        // Contrat 1.69 : la fiche `boutique` simulée (Kingdom Come) est gardée, mais ni montrée ni comptée au catalogue.
        assert_eq!(n.lister(&Filtre::default()).await.unwrap().total as usize, b.jeux);
        assert!(n.plateformes(false).await.unwrap().iter().any(|p| p.nom == "MS-DOS"));
    }

    #[tokio::test]
    async fn un_mauvais_pin_n_ouvre_rien() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        assert!(matches!(n.ouvrir(&id, Some("0000"), &SIMULE).await, Err(Erreur::Pin(_))));
        assert_eq!(n.actif().await, None);
    }

    #[tokio::test]
    async fn changer_de_profil_ne_montre_jamais_la_ludotheque_du_precedent() {
        let (_d, n) = noyau();
        let seb = n.creer_profil("Seb", None, None).unwrap().id;
        let lea = n.creer_profil("Léa", None, None).unwrap().id;
        n.ouvrir(&seb, None, &SIMULE).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        assert!(n.lister(&Filtre::default()).await.unwrap().total > 0);

        n.ouvrir(&lea, None, &SIMULE).await.unwrap();
        assert_eq!(n.lister(&Filtre::default()).await.unwrap().total, 0);
        assert!(n.jaquette(110, None).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn en_vrai_sans_jeton_le_profil_ne_s_ouvre_pas() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, None).unwrap().id;
        let vrai = Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false };
        assert!(matches!(n.ouvrir(&id, None, &vrai).await, Err(Erreur::JetonRefuse(_))));
    }

    #[tokio::test]
    async fn synchronisation_reelle_paginee_puis_jaquette_gardee() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!([{"nom": "MS-DOS", "jeux": 2}]));
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").query_param("page", "1");
            t.status(200).json_body(json!({"ok": true, "suivante": 2, "jeux": [{"id": 1, "titre": "A", "plateforme": "MS-DOS", "jaquette": true}]}));
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").query_param("page", "2");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 2, "titre": "B", "plateforme": "MS-DOS", "jaquette": false}]}));
        });
        let png = [0x89u8, b'P', b'N', b'G', 1, 2, 3];
        let media = serveur.mock(|w, t| {
            // Jamais l'original (contrat 1.6) : sans largeur demandée, la grande miniature de 1 000 pixels.
            w.method(GET).path("/api/jeux/v1/media/1/jaquette").query_param("largeur", "1000");
            t.status(200).body(png);
        });

        let (d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("jeton-test")).unwrap().id;
        let c = Connexion { adresse: serveur.base_url(), simule: false };
        n.ouvrir(&id, None, &c).await.unwrap();
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!((b.jeux, b.pages), (2, 2));

        let img = n.jaquette(1, None).await.unwrap().unwrap();
        assert_eq!(img.type_contenu.as_deref(), Some("image/png"));
        n.jaquette(1, None).await.unwrap().unwrap();
        media.assert_hits(1); // la seconde fois vient du disque
        // Le jeu 2 n'a pas de jaquette selon Firehouse : aucune requête.
        assert!(n.jaquette(2, None).await.unwrap().is_none());
        assert!(d.path().join("profils").join(&id).join("jaquettes").join("1-1000-x.img").is_file());
    }

    /// RÉEL, lecture seule chez Firehouse : une synchronisation COMPLÈTE du vrai catalogue dans un dossier TEMPORAIRE
    /// (jamais les données de Frogtend de Seb), chronométrée, avec le nombre de fiches réunies (e-Reader : ~3 300).
    /// Le jeton est lu dans le coffre et ne s'affiche jamais.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_synchro_complete -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_synchro_complete() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(&d.path().join("app"), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Essai", None, Some(&jeton)).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false }).await.unwrap();
        let debut = std::time::Instant::now();
        let b = n.synchroniser(|page, jeux| eprintln!("  page {page} : {jeux} jeux ({:.0} s)", debut.elapsed().as_secs_f64())).await.unwrap();
        let duree = debut.elapsed();
        let fusions = n.session().await.unwrap().verrou().fusions().unwrap_or_default().len();
        println!("synchro complète : {} jeux, {} plateformes, {} pages, {} fiches réunies gardées, en {:.1} s", b.jeux, b.plateformes, b.pages, fusions, duree.as_secs_f64());
        // Puis une synchro par incrément (rien n'a changé) : elle doit être courte.
        let debut = std::time::Instant::now();
        let b2 = n.synchroniser(|_, _| {}).await.unwrap();
        println!("synchro suivante ({}) : {} reçus, en {:.1} s", b2.mode, b2.recus, debut.elapsed().as_secs_f64());
    }

    #[tokio::test]
    async fn la_fiche_et_les_images_d_un_systeme_suivent_leur_empreinte_et_restent_hors_ligne() {
        // Le relevé RÉEL du 24/10 (contrat 1.28) : 3DO (toutes les images), e-Reader (icône seule).
        let reel: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/simule/plateformes-128.json")).unwrap()).unwrap();
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(reel.clone());
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 1, "titre": "A", "plateforme": "3DO Interactive Multiplayer"}]}));
        });
        let png = [0x89u8, b'P', b'N', b'G', 9];
        let fond = serveur.mock(|w, t| {
            // Le nom en PARAMÈTRE (encodé), l'`id` de l'image (immuable), la largeur arrondie à la centaine.
            w.method(GET).path("/api/jeux/v1/plateforme/media/fond").query_param("plateforme", "3DO Interactive Multiplayer").query_param("id", "201").query_param("largeur", "1000");
            t.status(200).body(png);
        });
        let (d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("jeton-test")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();

        let f = n.fiche_systeme("3DO Interactive Multiplayer").await.unwrap().unwrap();
        assert_eq!(f["images"]["fond"]["licence"], "CC BY-SA 3.0", "les crédits arrivent avec la fiche");
        assert!(n.image_systeme("3DO Interactive Multiplayer", "fond", 960).await.unwrap().is_some());
        n.image_systeme("3DO Interactive Multiplayer", "fond", 960).await.unwrap().unwrap();
        fond.assert_hits(1); // la seconde fois vient du disque du profil
        assert!(d.path().join("profils").join(&id).join("systemes").read_dir().unwrap().next().is_some());
        // Un type que le système n'a pas, un type inconnu, un système inconnu : rien demandé.
        assert!(n.image_systeme("Nintendo e-Reader", "fond", 400).await.unwrap().is_none());
        assert!(n.image_systeme("3DO Interactive Multiplayer", "../../x", 400).await.unwrap().is_none());
        assert!(n.image_systeme("Inconnue", "logo", 400).await.unwrap().is_none());
        // Un 404 pour CE jeton (plus aucun jeu de ce système visible) : ce qui était gardé pour lui part.
        let refus = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateforme/media/icone");
            t.status(404).json_body(json!({"ok": false}));
        });
        let dossier = d.path().join("profils").join(&id).join("systemes");
        let sys = dossier.read_dir().unwrap().next().unwrap().unwrap().path();
        std::fs::write(sys.join("icone-400-15ee829952fe576a5c5f8ad8b95e2fc5.img"), b"vieux").unwrap();
        std::fs::write(sys.join("icone-200-ancienne.img"), b"vieux").unwrap();
        assert!(n.image_systeme("3DO Interactive Multiplayer", "icone", 300).await.unwrap().is_none());
        refus.assert_hits(1);
        assert!(!sys.read_dir().unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("icone-")), "rien de gardé pour ce jeton");
        // Hors ligne : la même image, gardée à une autre largeur.
        n.ouvrir(&id, None, &Connexion { adresse: "http://127.0.0.1:9".into(), simule: false }).await.unwrap();
        assert!(n.image_systeme("3DO Interactive Multiplayer", "fond", 500).await.unwrap().is_some());
    }

    /// Contrat 1.69, sur le relevé réel : la carte Epic « Eel » de Seb est reliée à la fiche `boutique` 31850 (triches,
    /// session, assistant) et prend la jaquette de Firehouse quand il en a une ; deux profils = deux caches, et une
    /// fiche `boutique` n'entre pas au catalogue. La synchronisation d'un cache d'avant (schéma 3) relit tout.
    #[tokio::test]
    async fn une_carte_de_boutique_est_reliee_a_sa_fiche_dans_le_cache_du_profil() {
        let reel: Value = serde_json::from_str(include_str!("../fixtures/contrat169/catalogue-page1.json")).unwrap();
        let mut seb_page = reel.clone();
        seb_page["suivante"] = Value::Null;
        // Pour l'essai de la jaquette : Firehouse en a une pour Age of Empires II (le relevé dit `false` partout).
        seb_page["jeux"][2]["jaquette"] = json!(true);
        // Léa voit la fiche de Kingdom Come (tout le monde voit ces fiches) mais ne possède pas le jeu : `boutiques: []`.
        let mut kcd_lea = reel["jeux"][0].clone();
        kcd_lea["boutiques"] = json!([]);
        let lea_page = json!({"ok": true, "suivante": null, "jeux": [kcd_lea, reel["jeux"][3].clone()]});
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!([{"nom": "Windows", "jeux": 3}, {"nom": "MUGEN", "jeux": 1}]));
        });
        let cat_seb = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").header("authorization", "Bearer jeton-seb");
            t.status(200).json_body(seb_page.clone());
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").header("authorization", "Bearer jeton-lea");
            t.status(200).json_body(lea_page.clone());
        });
        let png = [0x89u8, b'P', b'N', b'G', 4];
        let media = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/31495/jaquette");
            t.status(200).body(png);
        });
        let kcd_media = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/31850/jaquette");
            t.status(200).body(png);
        });
        let (_d, n) = noyau();
        let seb = n.creer_profil("Seb", None, Some("jeton-seb")).unwrap().id;
        let lea = n.creer_profil("Léa", None, Some("jeton-lea")).unwrap().id;
        let c = Connexion { adresse: serveur.base_url(), simule: false };
        n.ouvrir(&seb, None, &c).await.unwrap();
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!((b.jeux, b.mode), (1, "complete"), "le bilan compte le Catalogue Firehouse, sans les fiches boutique");
        // Le « Catalogue Firehouse » : la seule ligne `firehouse`.
        assert_eq!(n.lister(&Filtre::default()).await.unwrap().jeux.iter().map(|j| j.id).collect::<Vec<_>>(), [24304]);
        // Les cartes du PC de Seb (Epic lu sur le PC, Steam, GOG par Galaxy) : l'id de la carte = `id_boutique`.
        let carte = |id: &str, nom: &str| crate::boutiques::JeuBoutique { id: id.into(), nom: nom.into(), minutes: 0, derniere: 0, installe: false, plateforme: String::new(), image: None, dossier: None, pret: None, succes: None, releases: vec![], titre_douteux: false };
        n.ranger_boutique("epic", &[carte("epic_Eel", "Kingdom Come: Deliverance")]).await.unwrap();
        n.ranger_boutique("steam", &[carte("813780", "Age of Empires II: Definitive Edition")]).await.unwrap();
        n.ranger_boutique("galaxy", &[carte("gog_1423049311", "Cyberpunk 2077")]).await.unwrap();
        let (eel, aoe, cp) = (crate::ludotheque::id_boutique("epic", "Eel"), crate::ludotheque::id_boutique("steam", "813780"), crate::ludotheque::id_boutique("gog", "1423049311"));
        let s = n.session().await.unwrap();
        assert_eq!(n.fiche_boutique_de(&s, eel).unwrap(), Some(31850));
        assert_eq!(n.fiche_boutique_de(&s, aoe).unwrap(), Some(31495));
        assert_eq!(n.fiche_boutique_de(&s, cp).unwrap(), Some(31613));
        assert_eq!(n.fiche_boutique_de(&s, crate::ludotheque::id_boutique("epic", "Autre")).unwrap(), None);
        assert_eq!(n.fiche_boutique_de(&s, 24304).unwrap(), None, "un jeu de Firehouse n'est pas une carte");
        // L'inverse (« ▶ Aller au jeu » depuis la fiche) : la carte Epic du PC.
        assert_eq!(n.cartes_de_la_fiche(&s, 31850).unwrap().iter().map(|j| j.id).collect::<Vec<_>>(), [eel]);
        assert!(n.cartes_de_la_fiche(&s, 24304).unwrap().is_empty());
        // Session et assistant : la fiche, jamais l'id négatif ; `fiche_de` (Jouer, restriction) n'est pas élargi.
        assert_eq!(n.fiche_vue_par_le_profil(&s, eel).unwrap(), Some(31850));
        assert_eq!(n.fiche_de(&s, eel).unwrap(), None);
        assert!(n.registre().jeu(eel).unwrap().is_none(), "rien d'écrit au registre partagé du PC");
        // La jaquette : celle de Firehouse s'il en a une (AoE) ; sinon rien de demandé à Firehouse (KCD, `false`).
        let img = n.jaquette(aoe, Some(200)).await.unwrap().unwrap();
        assert_eq!(img.octets, png);
        media.assert_hits(1);
        let _ = n.jaquette(eel, Some(200)).await.unwrap();
        kcd_media.assert_hits(0);
        drop(s);

        // Léa (autre profil, autre jeton) : la même fiche dans SON cache, sans ses `boutiques` : sa carte Epic n'est
        // pas reliée (rien de ce qui a été reçu pour Seb).
        n.ouvrir(&lea, None, &c).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        n.ranger_boutique("epic", &[carte("epic_Eel", "Kingdom Come: Deliverance")]).await.unwrap();
        let s = n.session().await.unwrap();
        assert!(s.verrou().contient(31850).unwrap());
        assert_eq!(n.fiche_boutique_de(&s, eel).unwrap(), None);
        drop(s);

        // De retour chez Seb, un cache d'un schéma d'avant 1.69 : la synchronisation relit TOUT (pas d'incrément).
        n.ouvrir(&seb, None, &c).await.unwrap();
        n.session().await.unwrap().verrou().ecrire_meta("schema_catalogue", "3").unwrap();
        let avant = cat_seb.hits();
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!(b.mode, "complete");
        assert_eq!(cat_seb.hits(), avant + 1);
        let s = n.session().await.unwrap();
        assert_eq!(n.fiche_boutique_de(&s, eel).unwrap(), Some(31850), "le lien survit à la relecture");
        // Sans changement : un incrément.
        drop(s);
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().mode, "increment");
        // Après un envoi de la bibliothèque PC qui a AJOUTÉ des jeux (drapeau posé par `bibliotheque_pc::envoyer`) :
        // une relecture complète, une fois, puis le drapeau est retiré.
        let drapeau = n.session().await.unwrap().dossier.join(crate::bibliotheque_pc::CATALOGUE_A_RELIRE);
        std::fs::write(&drapeau, b"1-0").unwrap();
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().mode, "complete");
        assert!(!drapeau.exists());
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().mode, "increment");
        // Course : un nouvel envoi repose le drapeau PENDANT la relecture complète (entre son début et sa fin) → le
        // drapeau tout neuf survit, et la synchronisation suivante relit tout puis le retire.
        std::fs::write(&drapeau, b"2-1").unwrap();
        let b = n.synchroniser(|_, _| std::fs::write(&drapeau, b"3-2").unwrap()).await.unwrap();
        assert_eq!(b.mode, "complete");
        assert_eq!(std::fs::read(&drapeau).unwrap(), b"3-2", "le drapeau reposé pendant la relecture survit");
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().mode, "complete");
        assert!(!drapeau.exists());
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().mode, "increment");
    }

    #[tokio::test]
    async fn hors_ligne_la_fiche_deja_lue_reste_consultable() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        // Un premier passage en ligne garde la fiche de Dune…
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "MS-DOS", "jeux": 1}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 110, "titre": "Dune", "plateforme": "MS-DOS"}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/110");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 110, "titre": "Dune", "plateforme": "MS-DOS"}}));
        });
        n.ouvrir(&id, None, &Connexion { adresse: s.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        assert!(!n.fiche(110).await.unwrap().hors_ligne);
        // … puis Firehouse injoignable.
        let panne = Connexion { adresse: "http://127.0.0.1:9".into(), simule: false };
        n.ouvrir(&id, None, &panne).await.unwrap();
        let f = n.fiche(110).await.unwrap();
        assert!(f.hors_ligne);
        assert_eq!(f.fiche["titre"], "Dune");
        assert!(n.lister(&Filtre::default()).await.unwrap().total > 0);
    }

    #[tokio::test]
    async fn supprimer_un_profil_efface_son_jeton_et_son_dossier_seulement() {
        let (d, n) = noyau();
        let seb = n.creer_profil("Seb", Some("1234"), Some("j1")).unwrap().id;
        let lea = n.creer_profil("Léa", None, Some("j2")).unwrap().id;
        for id in [&seb, &lea] {
            n.ouvrir(id, if id == &seb { Some("1234") } else { None }, &SIMULE).await.unwrap();
            n.synchroniser(|_, _| {}).await.unwrap();
        }
        // Les clés de ses comptes (Steam, RetroAchievements) partent avec lui ; celles de Léa restent.
        for b in ["steam", "retroachievements", "retroachievements-jeton", "nexus", "gog-renouvellement", "gog-renouvellement#7700"] {
            n.coffre.ranger(&crate::boutiques::nom_secret(&seb, b), "cle").unwrap();
            n.coffre.ranger(&crate::boutiques::nom_secret(&lea, b), "cle").unwrap();
        }
        // Lot C4b : un compte GOG ajouté chez Seb (son jeton `#7700`) part aussi ; celui de Léa reste.
        for (p, site) in [(&seb, "42"), (&lea, "43")] {
            let (c, _) = crate::boutiques::appliquer_import_gog_profil(None, "", &crate::boutiques::LectureCompteGog { id_site: site.into(), id_galaxy: format!("{site}00"), ..Default::default() }, "t").unwrap();
            let c = crate::boutiques::ajouter_compte_gog(Some(c), &crate::boutiques::LectureCompteGog { id_galaxy: "7700".into(), ..Default::default() }, false, "t").unwrap();
            crate::boutiques::ecrire_source(&d.path().join("profils").join(p), "gog", Some(&c)).unwrap();
        }
        assert!(n.supprimer_profil(&seb, Some("0000")).await.is_err());
        n.supprimer_profil(&seb, Some("1234")).await.unwrap();
        for b in ["steam", "retroachievements", "retroachievements-jeton", "nexus", "gog-renouvellement", "gog-renouvellement#7700"] {
            assert!(n.coffre.lire(&crate::boutiques::nom_secret(&seb, b)).unwrap().is_none(), "{b}");
            assert!(n.coffre.lire(&crate::boutiques::nom_secret(&lea, b)).unwrap().is_some(), "{b}");
        }
        assert!(!d.path().join("profils").join(&seb).exists());
        assert!(d.path().join("profils").join(&lea).join("simule").join("ludotheque.db").exists());
        assert!(!n.a_un_jeton(&seb).unwrap());
        assert!(n.a_un_jeton(&lea).unwrap());
    }

    #[tokio::test]
    async fn reconnecter_change_de_source_sans_redemander_le_pin() {
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", Some("1234"), None).unwrap().id;
        n.ouvrir(&id, Some("1234"), &SIMULE).await.unwrap();
        let vrai = Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false };
        // Sans jeton, le passage au vrai serveur est refusé, et le dit.
        assert!(matches!(n.reconnecter(&vrai).await, Err(Erreur::JetonRefuse(_))));
        n.reconnecter(&SIMULE).await.unwrap();
        assert!(n.session().await.unwrap().source.est_simulee());
    }

    #[tokio::test]
    async fn la_seconde_synchronisation_est_incrementale_et_retire_les_invisibles() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "MS-DOS", "jeux": 2}]}));
        });
        // Synchronisation incrémentale : seulement le jeu 1 a changé ; le jeu 2 n'est plus visible.
        let increment = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").query_param("depuis", "2026-09-29T10:00:00");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "ids_visibles": [1],
                "jeux": [{"id": 1, "titre": "A (nouvelle version)", "plateforme": "MS-DOS", "maj_le": "2026-09-30T08:00:00"}]}));
        });
        let complete = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "MS-DOS", "maj_le": "2026-09-29T10:00:00"},
                {"id": 2, "titre": "B", "plateforme": "MS-DOS", "maj_le": "2026-09-28T10:00:00"}]}));
        });
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();

        let b1 = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!((b1.mode, b1.jeux), ("complete", 2));
        let b2 = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!((b2.mode, b2.recus, b2.retires, b2.jeux), ("increment", 1, 1, 1));
        assert_eq!(n.lister(&Filtre::default()).await.unwrap().jeux[0].titre, "A (nouvelle version)");
        increment.assert_hits(1);
        complete.assert_hits(1);
    }

    #[tokio::test]
    async fn le_visuel_choisi_suit_son_empreinte_et_se_replie_sur_la_jaquette() {
        // Contrat 1.6 (relevé réel du 15/10) : le catalogue donne les visuels du jeu et leur empreinte.
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "SNES", "jeux": 2}]}));
        });
        let mut catalogue = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "SNES", "jaquette": true, "jaquette_empreinte": "j1",
                 "images": {"jaquette": {"empreinte": "j1", "largeur": 1281, "hauteur": 2311}, "boite_3d": {"empreinte": "b1", "largeur": 900, "hauteur": 1200}}},
                {"id": 2, "titre": "B (MS-DOS, aucun visuel)", "plateforme": "SNES", "jaquette": false, "images": {}}]}));
        });
        let boite = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/boite_3d").query_param("largeur", "400");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPVP8 b1".to_vec());
        });
        let jaquette = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/jaquette");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPVP8 j1".to_vec());
        });
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        let visuels = n.session().await.unwrap().dossier.join("visuels");

        // Le visuel choisi, gardé sous son empreinte, sans durée : redemandé jamais tant qu'elle ne change pas.
        assert!(n.visuel(1, &["boite_3d", "jaquette"], 400).await.unwrap().unwrap().octets.ends_with(b"b1"));
        assert!(n.visuel(1, &["boite_3d", "jaquette"], 400).await.unwrap().is_some());
        boite.assert_hits(1);
        assert!(visuels.join("1").join("boite_3d-400-b1.img").is_file());
        // Une autre largeur du même visuel (Taodbox, le menu en jeu) : gardée À CÔTÉ, jamais l'une efface l'autre.
        let mut boite_1000 = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/boite_3d").query_param("largeur", "1000");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPVP8 b1".to_vec());
        });
        assert!(n.visuel(1, &["boite_3d"], 1000).await.unwrap().is_some());
        assert!(n.visuel(1, &["boite_3d"], 400).await.unwrap().is_some());
        assert!(n.visuel(1, &["boite_3d"], 1000).await.unwrap().is_some());
        boite.assert_hits(1);
        boite_1000.assert_hits(1);
        boite_1000.delete();
        // Un type que le jeu n'a pas : JAMAIS demandé, repli sur la jaquette.
        let cartouche = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/cartouche");
            t.status(200).body(b"x".to_vec());
        });
        assert!(n.visuel(1, &["cartouche", "jaquette"], 400).await.unwrap().unwrap().octets.ends_with(b"j1"));
        cartouche.assert_hits(0);
        jaquette.assert_hits(1);
        // Un jeu sans aucun visuel (MS-DOS au 16/10) : aucune requête, rien à montrer.
        assert!(n.visuel(2, &["boite_3d", "jaquette"], 400).await.unwrap().is_none());
        cartouche.assert_hits(0);

        // L'admin change la boîte 3D (nouvelle empreinte) puis retire la cartouche… : la boîte est relue, l'ancienne
        // part ; plus tard la boîte retirée : son fichier part aussi.
        catalogue.delete();
        catalogue = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "SNES", "jaquette": true, "jaquette_empreinte": "j1", "maj_le": "2026-10-18T10:00:00",
                 "images": {"jaquette": {"empreinte": "j1"}, "boite_3d": {"empreinte": "b2", "largeur": 900, "hauteur": 1200}}},
                {"id": 2, "titre": "B", "plateforme": "SNES", "jaquette": false, "images": {}}], "ids_visibles": [1, 2]}));
        });
        n.synchroniser(|_, _| {}).await.unwrap();
        assert!(n.visuel(1, &["boite_3d"], 400).await.unwrap().is_some());
        boite.assert_hits(2);
        assert!(visuels.join("1").join("boite_3d-400-b2.img").is_file());
        assert!(!visuels.join("1").join("boite_3d-400-b1.img").exists(), "l'ancienne version part");
        assert!(!visuels.join("1").join("boite_3d-1000-b1.img").exists(), "toutes ses largeurs");
        catalogue.delete();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "SNES", "jaquette": true, "jaquette_empreinte": "j1", "maj_le": "2026-10-18T11:00:00",
                 "images": {"jaquette": {"empreinte": "j1"}}},
                {"id": 2, "titre": "B", "plateforme": "SNES", "jaquette": false, "images": {}}], "ids_visibles": [1, 2]}));
        });
        n.synchroniser(|_, _| {}).await.unwrap();
        assert!(n.visuel(1, &["boite_3d"], 400).await.unwrap().is_none());
        assert!(!visuels.join("1").join("boite_3d-400-b2.img").exists(), "un visuel retiré par un admin quitte le cache");
        boite.assert_hits(2);
    }

    /// Essai réel (lecture seule) : ce que Firehouse sert en triches/mods (contrat 13) pour des jeux PS3 de son stock.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_triches_ps3 -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_triches_ps3() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let cat: Value = c.obtenir_json("/catalogue?plateforme=Sony%20Playstation%203&page=1").await.unwrap();
        let jeux = cat["jeux"].as_array().cloned().unwrap_or_default();
        println!("PS3 au stock (page 1) : {} jeux", jeux.len());
        for j in jeux.iter().take(6) {
            let id = j["id"].as_i64().unwrap_or(0);
            let t: Value = c.obtenir_json(&format!("/jeu/{id}/triche")).await.unwrap_or(Value::Null);
            let codes: Vec<String> = t["codes"].as_array().into_iter().flatten().map(|x| format!("{}:{}:{}", x["emulateur"], x["format"], x["nom_fichier"])).collect();
            println!("TRICHES {id} « {} » : codes {codes:?} ; cheat_engine {} ; mods {}", j["titre"], t["cheat_engine"].as_array().map_or(0, |a| a.len()), t["mods"].as_array().map_or(0, |a| a.len()));
        }
    }

    /// Essai réel (lecture seule) : les `infos` (contrat 1.15) de quelques fiches.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_infos -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_infos() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        for id in [110, 324, 116, 1360] {
            let v: Value = c.obtenir_json(&format!("/jeu/{id}")).await.unwrap_or(Value::Null);
            let j = if v["jeu"].is_object() { &v["jeu"] } else { &v };
            println!("INFOS {id} « {} » : {}", j["titre"], j["infos"]);
        }
    }

    /// Essai réel : `/moi` donne bien `username` (le compte retenu par le cache d'un profil). Le jeton n'est jamais
    /// affiché. `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_compte -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_compte() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false };
        let moi = Noyau::verifier_jeton(&c, &jeton).await.unwrap();
        println!("MOI username={:?} grade={:?} clés={:?}", moi["username"], moi["grade"], moi.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()));
    }

    /// Essai réel du lot Médias M3 (Taodbox) : le logo seul et le fond d'un jeu qui en a (116), rien pour un jeu sans
    /// images (110, Dune), le second appel servi par le cache.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_taodbox -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_taodbox() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Essai", None, Some(&jeton)).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false }).await.unwrap();
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        println!("SYNCHRO {} jeux", b.jeux);
        for (jeu, sortes, largeur) in [(116, vec!["logo"], 600), (116, vec!["fond", "capture", "ecran_titre"], 1000), (110, vec!["logo"], 600), (110, vec!["fond", "capture", "ecran_titre"], 1000)] {
            for passage in 1..=2 {
                let debut = std::time::Instant::now();
                let img = n.visuel(jeu, &sortes, largeur).await.unwrap();
                println!(
                    "VISUEL {jeu} {sortes:?} passage {passage} : {:?} en {:?}",
                    img.as_ref().map(|i| (i.octets.len(), i.type_contenu.clone(), i.octets.get(8..12).map(|m| String::from_utf8_lossy(m).to_string()))),
                    debut.elapsed()
                );
            }
        }
        println!("FIN");
    }

    /// RÉEL, lecture seule chez Firehouse, dans un profil d'ESSAI (dossier temporaire ; le catalogue de Seb n'est pas
    /// touché) : synchronisation complète, `images` gardées, puis le visuel `FROGTEND_VISUEL` du jeu `FROGTEND_JEU`.
    /// `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_JEU=116 FROGTEND_VISUEL=boite_3d cargo test essai_visuels -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_visuels() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeu: i64 = std::env::var("FROGTEND_JEU").unwrap().parse().unwrap();
        let sorte = std::env::var("FROGTEND_VISUEL").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Essai", None, Some(&jeton)).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false }).await.unwrap();
        let debut = std::time::Instant::now();
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        println!("SYNCHRO {} jeux en {:?}", b.jeux, debut.elapsed());
        let s = n.session().await.unwrap();
        let (avec, vides, inconnues) = {
            let c = s.verrou();
            let tous = c.lister(&Filtre::default(), None, &[]).unwrap();
            let l: Vec<JeuResume> = tous.jeux;
            (l.iter().filter(|j| j.images.as_ref().is_some_and(|m| !m.is_empty())).count(), l.iter().filter(|j| j.images.as_ref().is_some_and(|m| m.is_empty())).count(), l.iter().filter(|j| j.images.is_none()).count())
        };
        println!("IMAGES : avec {avec}, vides {vides}, inconnues {inconnues} (sur la première page de la liste)");
        let j = s.verrou().jeu(jeu).unwrap().expect("jeu");
        println!("JEU {jeu} images = {:?}", j.images.as_ref().map(|m| m.iter().map(|(k, v)| format!("{k}:{:?}x{:?}", v.largeur, v.hauteur)).collect::<Vec<_>>()));
        let img = n.visuel(jeu, &[sorte.as_str(), "jaquette"], 400).await.unwrap();
        println!("VISUEL {sorte} : {:?} octets", img.as_ref().map(|i| i.octets.len()));
        for f in std::fs::read_dir(s.dossier.join("visuels")).into_iter().flatten().flatten() {
            println!("GARDÉ {}", f.file_name().to_string_lossy());
        }
        let schema = s.verrou().meta("schema_catalogue").unwrap();
        println!("SCHÉMA {schema:?}");
        // La galerie (M2) : la liste, puis la 2e capture par son id.
        let l = n.medias(jeu).await.unwrap();
        println!("GALERIE {} visuels", l.len());
        if let Some(m) = l.iter().filter(|m| m.sorte == "capture").nth(1) {
            let i = n.media_precis(jeu, m.id, 300).await.unwrap();
            println!("CAPTURE 2 (id {}) : {:?} octets", m.id, i.map(|i| i.octets.len()));
        }
        for f in std::fs::read_dir(s.dossier.join("visuels").join(jeu.to_string())).into_iter().flatten().flatten() {
            println!("GALERIE GARDÉE {}", f.file_name().to_string_lossy());
        }
    }

    /// RÉEL, lecture seule : la liste des visuels d'un jeu (`/jeu/{id}/medias`) et deux captures DIFFÉRENTES demandées
    /// par leur `id` (`/media/{id}/capture?id=<media>&largeur=300`).
    /// `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_JEU=116 cargo test essai_medias -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_medias() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeu: i64 = std::env::var("FROGTEND_JEU").unwrap().parse().unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let v: Value = c.obtenir_json(&format!("/jeu/{jeu}/medias")).await.unwrap();
        let l = v["medias"].as_array().cloned().unwrap_or_default();
        println!("MEDIAS {} ; empreinte {} ; premier {}", l.len(), v["medias_empreinte"], l.first().cloned().unwrap_or_default());
        let captures: Vec<&Value> = l.iter().filter(|m| m["type"] == "capture").collect();
        for m in captures.iter().take(2) {
            let r = c.obtenir(&format!("/media/{jeu}/capture?id={}&largeur=300", m["id"]), None).await;
            let o = match r {
                Ok(Reponse::Corps { octets, .. }) => { use sha2::Digest; format!("{} o, sha {:.12x}", octets.len(), sha2::Sha256::digest(&octets)) }
                autre => format!("{:?}", autre.map(|_| ())),
            };
            println!("CAPTURE id={} principal={} → {}", m["id"], m["principal"], o);
        }
        // Un numéro inconnu, et un numéro de capture demandé sous une autre sorte.
        let mid = captures.first().map(|m| m["id"].to_string()).unwrap_or_default();
        for route in [format!("/media/{jeu}/capture?id=1&largeur=300"), format!("/media/{jeu}/logo?id={mid}&largeur=300")] {
            let r = c.obtenir(&route, None).await;
            let o = match r {
                Ok(Reponse::Corps { octets, type_contenu, .. }) => { use sha2::Digest; format!("{} o {:?}, sha {:.12x}", octets.len(), type_contenu, sha2::Sha256::digest(&octets)) }
                autre => format!("{:?}", autre.map(|_| ())),
            };
            println!("ROUTE {route} → {o}");
        }
    }

    /// RÉEL, lecture seule : contrat 1.14 (« fusionné dans N ») — la réponse brute de `/jeu/1927` et la liste `fusions`
    /// de la page 1 du catalogue. `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_fusions -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_fusions() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let r = c.brute(reqwest::Method::GET, "/jeu/1927", None, &[]).await.unwrap();
        println!("JEU 1927 : {}, corps {}", r.statut, String::from_utf8_lossy(&r.octets));
        let v: Value = c.obtenir_json("/catalogue?page=1").await.unwrap();
        let f = v["fusions"].as_array().cloned().unwrap_or_default();
        println!("FUSIONS {} ; premières {:?}", f.len(), f.iter().take(3).collect::<Vec<_>>());
        let anciens: Vec<String> = f.iter().filter_map(|x| x["ancien"].as_i64()).map(|x| x.to_string()).collect();
        println!("ANCIENS {}", anciens.join(","));
    }

    /// Un jeu du PC (version 200, un fichier « jeu.exe » de 6 octets), dans le dossier donné.
    fn jeu_du_pc(id: i64, dossier: &Path) -> crate::jeux_pc::JeuPc {
        crate::jeux_pc::JeuPc {
            id,
            version: 200,
            titre: "Super C".into(),
            plateforme: "NES".into(),
            dossier: dossier.to_string_lossy().into(),
            etat: crate::jeux_pc::Etat::Telecharge,
            total: 6,
            fichiers: vec![crate::jeux_pc::FichierJeu { n: 0, nom: "jeu.exe".into(), taille: 6, ..Default::default() }],
            message: None,
            ajoute_le: "1".into(),
            ajoute_par: "seb".into(),
            installation: None,
            temps_jeu: 3600,
            derniere_partie: Some("2026-10-01".into()),
        }
    }

    /// Un Firehouse 1.14 : 324 visible, 1927 réuni à 324 (relevé réel du 18/10) ; la fiche 324 porte `fichiers_324`.
    fn serveur_reunion(fichiers_324: Value) -> MockServer {
        serveur_reunion_version(fichiers_324, 200)
    }

    fn serveur_reunion_version(fichiers_324: Value, version: i64) -> MockServer {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "NES", "jeux": 2}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null,
                "jeux": [{"id": 324, "titre": "Super C", "plateforme": "NES"}, {"id": 500, "titre": "Autre", "plateforme": "NES"}],
                "fusions": [{"ancien": 1927, "nouveau": 324, "le": "2026-10-05T14:02:37"}, {"ancien": 1, "nouveau": 1}, {"ancien": "x"}]}));
        });
        s.mock(move |w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/324");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 324, "titre": "Super C", "plateforme": "NES",
                "versions": [{"telechargement_id": version, "qualite": "ROM", "fichiers": fichiers_324}]}}));
        });
        s
    }

    async fn ouvert(s: &MockServer) -> (tempfile::TempDir, Noyau) {
        let (d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: s.base_url(), simule: false }).await.unwrap();
        (d, n)
    }

    #[tokio::test]
    async fn un_jeu_du_pc_dont_la_fiche_est_reunie_est_rattache_sans_rien_perdre() {
        let s = serveur_reunion(json!([{"nom": "jeu.exe", "taille": 6, "dossier": ""}]));
        let (d, n) = ouvert(&s).await;
        let dossier = d.path().join("Jeux").join("Probotector 2");
        std::fs::create_dir_all(dossier.join("Frogtend").join("medias")).unwrap();
        std::fs::write(dossier.join("Frogtend").join("medias").join("fiche.json"), json!({"id": 1927, "titre": "Probotector 2"}).to_string()).unwrap();
        n.registre().ajouter(&jeu_du_pc(1927, &dossier)).unwrap();
        n.registre().compter_partie(1927, 3600, "2026-10-01").unwrap();

        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!(b.rattaches, vec![(1927, 324)]);
        // Tout est là sous le nouveau numéro : version, dossier, temps de jeu ; l'ancien n'existe plus.
        let j = n.registre().jeu(324).unwrap().expect("rattaché");
        assert_eq!((j.version, j.temps_jeu, j.dossier.clone()), (200, 3600, dossier.to_string_lossy().to_string()));
        assert!(n.registre().jeu(1927).unwrap().is_none());
        assert_eq!(n.registre().reunions().unwrap(), vec![(1927, 324)]);
        // La fiche gardée porte le nouveau numéro ; l'ancienne est gardée à côté.
        let medias = dossier.join("Frogtend").join("medias");
        let f: Value = serde_json::from_slice(&std::fs::read(medias.join("fiche.json")).unwrap()).unwrap();
        assert_eq!(f["id"], 324);
        assert!(medias.join("fiche-avant-reunion-1927.json").is_file());
        // Il reste visible (Ma ludothèque, lancement).
        assert_eq!(n.jeux_du_pc().await.unwrap().len(), 1);
        assert!(n.jeu_visible(324).await.is_ok());
        // Les fusions mal formées sont laissées ; une seconde synchronisation ne refait rien.
        assert!(n.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());
    }

    #[tokio::test]
    async fn un_ancien_numero_rendu_a_une_fiche_vivante_reste_le_sien() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "NES", "jeux": 2}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null,
                "jeux": [{"id": 324, "titre": "Super C", "plateforme": "NES"}, {"id": 1927, "titre": "Probotector 2", "plateforme": "NES"}],
                "fusions": [{"ancien": 1927, "nouveau": 324}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/1927");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 1927, "titre": "Probotector 2"}}));
        });
        let (d, n) = ouvert(&s).await;
        n.registre().ajouter(&jeu_du_pc(1927, &d.path().join("A"))).unwrap();
        assert!(n.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());
        assert!(n.registre().jeu(1927).unwrap().is_some());
        assert_eq!(n.session().await.unwrap().verrou().reuni_vers(1927).unwrap(), None);
        let f = n.fiche(1927).await.unwrap();
        assert_eq!((f.fiche["id"].as_i64(), f.reunie_dans), (Some(1927), None));
    }

    #[tokio::test]
    async fn les_parties_de_l_ancien_et_du_nouveau_numero_sont_reunies() {
        let s = serveur_reunion(json!([{"nom": "jeu.exe", "taille": 6}]));
        let (d, n) = ouvert(&s).await;
        // La ludothèque synchronisée (324 visible) : seuls les abris des jeux visibles partent.
        n.synchroniser(|_, _| {}).await.unwrap();
        n.registre().ajouter(&jeu_du_pc(1927, &d.path().join("A"))).unwrap();
        assert!(n.registre().rattacher(1927, 324, None, "x").unwrap());
        // Un abri fait avant le rattachement (sous 1927), un autre après (sous 324).
        let vieux = d.path().join("sauvegardes").join("1927").join("100");
        let neuf = d.path().join("sauvegardes").join("324").join("200");
        std::fs::create_dir_all(&vieux).unwrap();
        std::fs::create_dir_all(&neuf).unwrap();
        std::fs::write(vieux.join("seule.dat"), b"seule").unwrap();
        std::fs::write(vieux.join("commun.dat"), b"vieux").unwrap();
        std::fs::write(neuf.join("commun.dat"), b"neuf").unwrap();
        let mut c: Vec<(String, Vec<u8>)> =
            n.contenu_sauvegarde(&[]).await.unwrap().parties.iter().map(|e| (e.relatif.clone(), std::fs::read(&e.source).unwrap())).collect();
        c.sort();
        // Rien ne sort de la sauvegarde ; pour un même fichier, la copie la plus récente.
        assert_eq!(c, vec![("jeux/324/commun.dat".into(), b"neuf".to_vec()), ("jeux/324/seule.dat".into(), b"seule".to_vec())]);

        // Un autre PC : le jeu y est ajouté directement sous 324 (jamais rattaché), ses parties restaurées attendent
        // sous 1927 — l'ancien numéro connu du profil suffit.
        let profil = n.session().await.unwrap().profil.id.clone();
        let zone = d.path().join("restauration").join(&profil).join("parties").join("jeux").join("1927");
        std::fs::create_dir_all(&zone).unwrap();
        std::fs::write(zone.join("save.dat"), b"partie").unwrap();
        let jeu = d.path().join("B");
        std::fs::create_dir_all(&jeu).unwrap();
        assert_eq!(n.reposer_parties_du_jeu(&profil, 324, &[1927], &jeu).unwrap().reposes, 1);
        assert_eq!(std::fs::read(jeu.join("save.dat")).unwrap(), b"partie");
    }

    #[tokio::test]
    async fn une_fiche_reunie_decouverte_a_l_ouverture_est_retenue() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "NES", "jeux": 2}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 324, "titre": "Super C", "plateforme": "NES"}, {"id": 1927, "titre": "Probotector 2", "plateforme": "NES"}]}));
        });
        let ancien = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/1927");
            t.status(410).json_body(json!({"ok": false, "fusionne_dans": 324, "detail": "réuni"}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/324");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 324, "titre": "Super C"}}));
        });
        let (_d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!(n.fiche(1927).await.unwrap().reunie_dans, Some(324));
        // Retenue : l'ancienne adresse mène à la nouvelle sans redemander l'ancienne.
        assert_eq!(n.fiche(1927).await.unwrap().reunie_dans, Some(324));
        ancien.assert_hits(1);
        // Une chaîne s'arrête sur une fiche vivante : 5 → 1927 (réunie) → 324 (vivante).
        let c = n.session().await.unwrap();
        c.verrou().garder_fusions(&[crate::ludotheque::Fusion { ancien: 5, nouveau: 1927, le: None }], false).unwrap();
        assert_eq!(c.verrou().reuni_vers(5).unwrap(), Some(324));
    }

    /// Un Firehouse avec deux jeux visibles (1 et 2) ; le jeu 1 a fond, logo et jaquette (empreintes connues).
    fn serveur_m4() -> MockServer {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "SNES", "jeux": 2}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "SNES", "jaquette": true, "jaquette_empreinte": "j1",
                 "images": {"jaquette": {"empreinte": "j1"}, "fond": {"empreinte": "f1"}, "logo": {"empreinte": "l1"}}},
                {"id": 2, "titre": "B", "plateforme": "SNES", "images": {}}]}));
        });
        s
    }

    #[tokio::test]
    async fn le_menage_retire_les_images_d_un_jeu_plus_visible_et_rien_d_autre() {
        let s = serveur_m4();
        let (d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        // Un jeu du PC dont la fiche n'est plus dans le catalogue (non rattaché) : ses images restent.
        n.registre().ajouter(&jeu_du_pc(77, &d.path().join("J"))).unwrap();
        let p = n.session().await.unwrap().dossier.clone();
        let ecrire = |r: &str| {
            let f = p.join(r);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, b"12345").unwrap();
        };
        for r in [
            "jaquettes/1-400-j1.img",
            "jaquettes/9-400-x.img",
            "jaquettes/9-400-x.absent",
            "jaquettes/77-400-x.img",
            "jaquettes/-5-400-x.img",
            "jaquettes/notes.txt",
            "visuels/1/fond-1000-f1.img",
            "visuels/9/fond-1000-f9.img",
            "visuels/9/medias.json",
            "visuels/9-logo-600.img",
            "documents/9/documents.json",
            "documents/9/3.pdf",
            // Un système dont la fiche n'est plus donnée (contrat 1.28), et un nom qui n'est pas une clé : jamais touché.
            "systemes/0123456789abcdef/fond-1000-x.img",
            "systemes/notes/x.txt",
        ] {
            ecrire(r);
        }
        let garde = format!("systemes/{}/fond-1000-x.img", cle_systeme("SNES"));
        ecrire(&garde);
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        // Retirés : la jaquette, son absence, le dossier des visuels et l'ancien nom plat du jeu 9, et la liste de ses
        // documents (5 éléments) ; jamais le fichier du document (accord de la personne), ni le reste.
        assert_eq!(b.menage.elements, 6, "{b:?}");
        assert!(b.menage.octets >= 5 * 5);
        for parti in ["jaquettes/9-400-x.img", "jaquettes/9-400-x.absent", "visuels/9", "visuels/9-logo-600.img", "documents/9/documents.json", "systemes/0123456789abcdef"] {
            assert!(!p.join(parti).exists(), "{parti}");
        }
        for reste in ["jaquettes/1-400-j1.img", "jaquettes/77-400-x.img", "jaquettes/-5-400-x.img", "jaquettes/notes.txt", "visuels/1/fond-1000-f1.img", "documents/9/3.pdf", "systemes/notes/x.txt", garde.as_str()] {
            assert!(p.join(reste).exists(), "{reste}");
        }
    }

    #[tokio::test]
    async fn le_mode_simule_a_son_propre_cache_et_ne_touche_jamais_au_vrai() {
        let s = serveur_m4();
        let (_d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        let vrai = n.session().await.unwrap().dossier.clone();
        std::fs::create_dir_all(vrai.join("jaquettes")).unwrap();
        std::fs::write(vrai.join("jaquettes").join("987654-400-x.img"), b"vraie").unwrap();
        // Passé en mode simulé (Réglages ▸ Firehouse) : un dossier à part, ses jeux d'exemple, aucun ménage.
        n.reconnecter(&Connexion { adresse: String::new(), simule: true }).await.unwrap();
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert!(b.simule);
        assert_eq!(b.menage, Default::default());
        let simule = n.session().await.unwrap().dossier.clone();
        assert_eq!(simule, vrai.join("simule"));
        assert!(b.jeux > 2, "les jeux d'exemple, dans le cache simulé");
        // Revenu au vrai Firehouse : le vrai catalogue est intact (sans resynchroniser), ses images aussi.
        n.reconnecter(&Connexion { adresse: s.base_url(), simule: false }).await.unwrap();
        assert_eq!(n.session().await.unwrap().verrou().nombre_de_jeux().unwrap(), 2);
        assert!(vrai.join("jaquettes").join("987654-400-x.img").exists());
    }

    #[tokio::test]
    async fn un_jeton_d_un_autre_compte_fait_oublier_tout_ce_qui_avait_ete_recu() {
        let s = serveur_m4();
        // `/moi` répond selon le jeton présenté, comme le vrai Firehouse.
        for (jeton, nom, grade) in [("j", "seb", "admin"), ("j2", "seb", "admin"), ("j3", "lea", "mineur"), ("j4", "lea", "admin")] {
            s.mock(move |w, t| {
                w.method(GET).path("/api/jeux/v1/moi").header("Authorization", format!("Bearer {jeton}"));
                t.status(200).json_body(json!({"ok": true, "username": nom, "grade": grade}));
            });
        }
        let (_d, n) = ouvert(&s).await;
        let id = n.session().await.unwrap().profil.id.clone();
        n.synchroniser(|_, _| {}).await.unwrap();
        let p = n.session().await.unwrap().dossier.clone();
        assert_eq!(n.session().await.unwrap().verrou().meta("compte").unwrap().as_deref(), Some("seb#admin"));
        assert_eq!(n.profils.trouver(&id).unwrap().compte.as_deref(), Some("seb#admin"), "retenu aussi dans le profil");
        assert!(n.est_admin().await);
        let remplir = || {
            for r in ["jaquettes/1-400-j1.img", "visuels/1/fond-1000-f1.img", "systemes/0123abcd/fond-1000-f1.img", "documents/1/documents.json", "documents/1/3.pdf", "derniere-sauvegarde.json", "mods-switch/01007EF00011E000.json", "contenus-switch-noms/010055D009F78000.json", "mods-pc/listes/cyberpunk2077/0123.json", "mods-pc/packs/cyberpunk2077.json", "mods-pc/retours.json", "gratuits/offres.json", "gratuits/jaquettes/3f2a0123456789abcdef0123", "gratuits/luna.json", "gratuits/obtenus.json"] {
                std::fs::create_dir_all(p.join(r).parent().unwrap()).unwrap();
                std::fs::write(p.join(r), b"x").unwrap();
            }
        };
        remplir();
        let conn = Connexion { adresse: s.base_url(), simule: false };
        // Un nouveau jeton du MÊME compte (renouvelé) : rien ne bouge.
        n.changer_jeton("j2", &conn, Some("seb#admin")).await.unwrap();
        assert_eq!(n.session().await.unwrap().verrou().nombre_de_jeux().unwrap(), 2);
        assert!(p.join("jaquettes/1-400-j1.img").exists());

        // Le jeton d'un AUTRE compte (l'admin remplacé par Léa, mineure) : tout ce qui avait été reçu part AVANT d'être
        // montré ; le fichier du document téléchargé reste, sa liste part. L'ancienne session n'écrit plus rien.
        let vieille = n.session().await.unwrap();
        n.changer_jeton("j3", &conn, Some("lea#mineur")).await.unwrap();
        let session = n.session().await.unwrap();
        assert_eq!(session.verrou().nombre_de_jeux().unwrap(), 0);
        assert_eq!(session.verrou().meta("compte").unwrap().as_deref(), Some("lea#mineur"));
        assert!(!n.est_admin().await, "Léa, mineure : pas admin");
        assert!(!p.join("jaquettes").exists() && !p.join("visuels").exists() && !p.join("derniere-sauvegarde.json").exists());
        assert!(!p.join("systemes").exists(), "les images des systèmes reçues pour l'ancien compte partent aussi");
        assert!(!p.join("mods-switch").exists(), "la liste des mods Switch reçue par l'ancien jeton part aussi");
        assert!(!p.join(crate::noms_switch::DOSSIER_CACHE).exists(), "les noms des DLC et MAJ Switch reçus par l'ancien jeton partent aussi");
        // Lot CL : les listes de mods et de packs PC gardées pour l'ancien jeton partent ; les retours de pose restent.
        assert!(!p.join("mods-pc").join("listes").exists(), "les premières pages de « Trouver des mods » de l'ancien jeton partent");
        assert!(!p.join("mods-pc").join("packs").exists(), "la liste des packs de l'ancien jeton part");
        assert!(p.join("mods-pc").join("retours.json").exists(), "le reste de mods-pc n'est pas une réponse de Firehouse");
        // 0.286.0 : la liste des jeux offerts et ses jaquettes partent ; la liste Luna et les obtenus du profil restent.
        assert!(!p.join("gratuits/offres.json").exists() && !p.join("gratuits/jaquettes").exists());
        assert!(p.join("gratuits/luna.json").exists() && p.join("gratuits/obtenus.json").exists());
        assert!(!p.join("documents/1/documents.json").exists());
        assert!(p.join("documents/1/3.pdf").exists());
        assert!(vieille.verrou_vivant().is_err(), "une synchronisation en cours avec l'ancien jeton n'écrit plus rien");
        assert!(matches!(vieille.garder_fichier(&p.join("jaquettes/1-400-j1.img"), b"x"), Err(Erreur::Perimee(_))));
        // La liste des mods Switch reçue par l'ancien jeton : refusée par `garder_fichier` (sous le verrou), même si la
        // vérification d'avant l'a laissée passer.
        let v2 = vieille.clone();
        let garder = move |f: &std::path::Path, o: &[u8]| v2.garder_fichier(f, o).map(|_| ());
        let lu = crate::mods_switch::lire(&vieille.source, &p, 0x0100_7EF0_0011_E000, &|| false, &garder).await;
        assert!(matches!(lu, Err(Erreur::Perimee(_))), "{lu:?}");
        assert!(!p.join("mods-switch").exists());
        assert!(!p.join("jaquettes").exists());
        drop((session, vieille));

        // Le même compte, grade changé (vu à la synchronisation : jeton modifié dans Firehouse) : comme un autre compte.
        n.synchroniser(|_, _| {}).await.unwrap();
        remplir();
        n.changer_jeton("j4", &conn, Some("lea#admin")).await.unwrap();
        assert!(!p.join("jaquettes").exists());

        // Hors ligne : un cache qui n'est pas celui du compte attendu par le profil est vidé à l'ouverture.
        n.synchroniser(|_, _| {}).await.unwrap();
        n.session().await.unwrap().verrou().ecrire_meta("compte", "quelqu-un#admin").unwrap();
        let panne = Connexion { adresse: "http://127.0.0.1:9".into(), simule: false };
        n.ouvrir(&id, None, &panne).await.unwrap();
        assert_eq!(n.session().await.unwrap().verrou().nombre_de_jeux().unwrap(), 0);

        // Un jeton changé en mode simulé (jamais vérifié) : dans le doute, le cache RÉEL est vidé.
        n.ouvrir(&id, None, &conn).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!(n.session().await.unwrap().verrou().nombre_de_jeux().unwrap(), 2);
        n.reconnecter(&Connexion { adresse: String::new(), simule: true }).await.unwrap();
        n.changer_jeton("j5", &Connexion { adresse: String::new(), simule: true }, None).await.unwrap();
        assert_eq!(n.profils.trouver(&id).unwrap().compte.as_deref(), Some("?"));
        n.reconnecter(&panne).await.unwrap();
        assert_eq!(n.session().await.unwrap().verrou().nombre_de_jeux().unwrap(), 0);
    }

    #[tokio::test]
    async fn un_ancien_cache_mele_de_jeux_d_exemple_est_relu_et_assaini() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "MS-DOS", "jeux": 1}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "ids_visibles": [110],
                "jeux": [{"id": 110, "titre": "Dune (Firehouse)", "plateforme": "MS-DOS", "maj_le": "2026-10-01T00:00:00"}]}));
        });
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        // Avant 0.67.1 : le mode simulé écrivait SES jeux (et la fiche d'exemple de Dune) dans le vrai cache.
        n.ouvrir(&id, None, &Connexion { adresse: s.base_url(), simule: false }).await.unwrap();
        {
            let session = n.session().await.unwrap();
            let mut c = session.verrou();
            let exemple: JeuResume = serde_json::from_value(json!({"id": 110, "titre": "Dune (exemple)", "plateforme": "MS-DOS"})).unwrap();
            c.remplacer(&[], &[exemple], "t").unwrap();
            c.garder_fiche(110, &json!({"id": 110, "titre": "Dune (exemple)"}), "t").unwrap();
            c.ecrire_meta("schema_catalogue", "2").unwrap();
        }
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!(b.mode, "complete", "un cache d'un ancien schéma est relu en entier");
        let session = n.session().await.unwrap();
        assert_eq!(session.verrou().jeu(110).unwrap().unwrap().titre, "Dune (Firehouse)");
        assert!(session.verrou().fiche(110).unwrap().is_none(), "la fiche d'exemple ne survit pas");
    }

    #[test]
    fn hors_ligne_la_meme_image_a_une_autre_largeur() {
        let d = tempfile::tempdir().unwrap();
        for (n, o) in [("fond-400-f1.img", "400"), ("fond-1000-f1.img", "1000"), ("fond-600-f2.img", "autre"), ("logo-800-f1.img", "logo")] {
            std::fs::write(d.path().join(n), o).unwrap();
        }
        let l = |largeur| crate::medias::autre_largeur(d.path(), "fond-", "f1", largeur).map(|o| String::from_utf8(o).unwrap());
        assert_eq!(l(600).as_deref(), Some("1000"), "la plus proche au-dessus");
        assert_eq!(l(300).as_deref(), Some("400"));
        assert_eq!(l(1200).as_deref(), Some("1000"), "sinon la plus grande au-dessous");
        assert_eq!(crate::medias::autre_largeur(d.path(), "fond-", "f3", 600), None, "jamais une autre empreinte");
    }

    #[tokio::test]
    async fn hors_ligne_jaquette_et_fond_gardes_a_une_autre_taille_sont_montres() {
        let s = serveur_m4();
        let (_d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        let p = n.session().await.unwrap().dossier.clone();
        std::fs::create_dir_all(p.join("jaquettes")).unwrap();
        std::fs::write(p.join("jaquettes").join("1-1000-j1.img"), b"RIFF\0\0\0\0WEBPj").unwrap();
        std::fs::create_dir_all(p.join("visuels").join("1")).unwrap();
        std::fs::write(p.join("visuels").join("1").join("fond-600-f1.img"), b"RIFF\0\0\0\0WEBPf").unwrap();
        // Firehouse en panne (un serveur simulé ne sait pas disparaître : il répondrait 404) : même branche que hors
        // ligne.
        s.mock(|w, t| {
            w.method(GET).path_matches(httpmock::Regex::new("^/api/jeux/v1/media/").unwrap());
            t.status(503);
        });
        assert!(n.jaquette(1, Some(400)).await.unwrap().unwrap().octets.ends_with(b"j"));
        assert!(n.visuel(1, &["fond"], 1000).await.unwrap().unwrap().octets.ends_with(b"f"));
        // Rien de gardé : rien, sans erreur.
        assert!(n.visuel(1, &["logo"], 600).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn taodbox_garde_a_l_avance_fond_et_logo_des_jeux_du_pc() {
        let s = serveur_m4();
        let fond = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/fond").query_param("largeur", "1000");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPf".to_vec());
        });
        let logo = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/logo").query_param("largeur", "600");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPl".to_vec());
        });
        let (d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        // Le jeu 1 (prêt), le jeu 2 (sans images) et un jeu en attente : seul le premier compte.
        n.registre().ajouter(&jeu_du_pc(1, &d.path().join("A"))).unwrap();
        n.registre().ajouter(&jeu_du_pc(2, &d.path().join("B"))).unwrap();
        let mut attente = jeu_du_pc(3, &d.path().join("C"));
        attente.etat = crate::jeux_pc::Etat::Attente;
        n.registre().ajouter(&attente).unwrap();
        assert_eq!(n.precharger_taodbox(50).await.unwrap(), 1);
        // Déjà gardés : rien n'est redemandé, et ils ne comptent pas.
        assert_eq!(n.precharger_taodbox(50).await.unwrap(), 0);
        fond.assert_hits(1);
        logo.assert_hits(1);
        // Rangés exactement là où Taodbox les lit (même hors ligne).
        assert!(n.visuel(1, &["fond", "capture", "ecran_titre"], 1000).await.unwrap().unwrap().octets.ends_with(b"f"));
        assert!(n.visuel(1, &["logo"], 600).await.unwrap().unwrap().octets.ends_with(b"l"));
        fond.assert_hits(1);
    }

    #[tokio::test]
    async fn le_prechargement_passe_un_jeu_sans_image_et_reprend_au_dela_du_plafond() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "SNES", "jeux": 3}]}));
        });
        let jeu = |id: i64| json!({"id": id, "titre": "J", "plateforme": "SNES", "images": {"fond": {"empreinte": format!("f{id}")}}});
        s.mock(move |w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [jeu(1), jeu(2), jeu(3)]}));
        });
        // Le catalogue annonce un fond pour le jeu 1, mais Firehouse ne l'a plus (404) : on passe au suivant.
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/fond");
            t.status(404);
        });
        let autres = s.mock(|w, t| {
            w.method(GET).path_matches(httpmock::Regex::new("^/api/jeux/v1/media/[23]/fond$").unwrap());
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPf".to_vec());
        });
        let (d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        for id in [1, 2, 3] {
            n.registre().ajouter(&jeu_du_pc(id, &d.path().join(id.to_string()))).unwrap();
        }
        // Plafond de 1 : le jeu 2 à ce passage, le jeu 3 au suivant (jamais toujours les mêmes).
        assert_eq!(n.precharger_taodbox(1).await.unwrap(), 1);
        assert_eq!(n.precharger_taodbox(1).await.unwrap(), 1);
        assert_eq!(n.precharger_taodbox(1).await.unwrap(), 0);
        autres.assert_hits(2);
    }

    #[tokio::test]
    async fn les_infos_d_un_jeu_sont_relues_en_direct_seulement_pour_un_jeu_visible() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "MS-DOS", "jeux": 1}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 110, "titre": "Dune", "plateforme": "MS-DOS"}]}));
        });
        let mut direct = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/110");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 110, "titre": "Dune",
                "infos": {"date_sortie": "1992", "type_sortie": "Released", "esrb": "Not Rated", "pegi": null, "note": 3.9, "joueurs_min": null, "joueurs_massif": false}}}));
        });
        let cache = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/999");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 999, "infos": {"note": 5}}}));
        });
        let (_d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        // Relues en direct (Firehouse : elles peuvent changer sans `maj_le`).
        assert_eq!(n.infos_jeu(110).await.unwrap().unwrap()["date_sortie"], "1992");
        // Un jeu que ce profil ne voit pas : rien, et rien n'est demandé.
        assert!(n.infos_jeu(999).await.unwrap().is_none());
        cache.assert_hits(0);
        // Hors ligne (Firehouse en panne) : celles de la fiche gardée pour ce profil.
        n.session().await.unwrap().verrou().garder_fiche(110, &json!({"id": 110, "infos": {"note": 4.5}}), "t").unwrap();
        direct.delete();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/110");
            t.status(503);
        });
        assert_eq!(n.infos_jeu(110).await.unwrap().unwrap()["note"], 4.5);
    }

    #[tokio::test]
    async fn une_liste_complete_de_fusions_remplace_l_ancienne() {
        let s = serveur_reunion(json!([]));
        let (_d, n) = ouvert(&s).await;
        let f = |a, b| crate::ludotheque::Fusion { ancien: a, nouveau: b, le: None };
        let session = n.session().await.unwrap();
        session.verrou().garder_fusions(&[f(7, 324)], false).unwrap();
        session.verrou().garder_fusions(&[f(8, 324)], false).unwrap();
        assert_eq!(session.verrou().fusions().unwrap().len(), 2, "une liste partielle s'ajoute");
        session.verrou().garder_fusions(&[f(8, 324)], true).unwrap();
        assert_eq!(session.verrou().fusions().unwrap(), vec![(8, 324, None)], "une liste complète remplace");
    }

    #[tokio::test]
    async fn un_jeu_occupe_n_est_jamais_rattache() {
        let s = serveur_reunion(json!([{"nom": "jeu.exe", "taille": 6}]));
        let (d, n) = ouvert(&s).await;
        n.registre().ajouter(&jeu_du_pc(1927, &d.path().join("A"))).unwrap();
        // Deux gardes sur le même jeu (celle gardée de `jeu_jouer`, puis celle de `jouer` pendant le lancement) : la
        // première qui tombe ne libère pas l'autre.
        n.marquer_occupe(1927);
        {
            let _g = n.occuper(1927);
        }
        assert!(n.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());
        n.liberer(1927);
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().rattaches, vec![(1927, 324)]);
    }

    #[tokio::test]
    async fn un_telechargement_tombe_sur_une_fiche_reunie_reprend_sous_le_nouveau_numero() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "NES", "jeux": 1}]}));
        });
        // Un catalogue d'avant la réunion (1927 encore vivant, pas de `fusions`) : seule la file la découvre.
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 324, "titre": "Super C", "plateforme": "NES"}, {"id": 1927, "titre": "Probotector 2", "plateforme": "NES"}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/324");
            t.status(200).json_body(json!({"ok": true, "jeu": {"id": 324, "titre": "Super C", "plateforme": "NES",
                "versions": [{"telechargement_id": 200, "qualite": "ROM", "fichiers": [{"nom": "jeu.exe", "taille": 6}]}]}}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/fichier/1927/200/0");
            t.status(410).json_body(json!({"ok": false, "fusionne_dans": 324, "detail": "ce jeu a été réuni à la fiche 324"}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/fichier/324/200/0");
            t.status(200).body("abcdef");
        });
        let (d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        let dossier = d.path().join("A");
        std::fs::create_dir_all(&dossier).unwrap();
        let mut j = jeu_du_pc(1927, &dossier);
        j.etat = crate::jeux_pc::Etat::Attente;
        n.registre().ajouter(&j).unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert!(n.registre().jeu(1927).unwrap().is_none());
        let j = n.registre().jeu(324).unwrap().expect("rattaché");
        assert_eq!(j.etat, crate::jeux_pc::Etat::Telecharge, "{:?}", j.message);
        assert_eq!(std::fs::read(dossier.join("jeu.exe")).unwrap(), b"abcdef");
        // L'ancien numéro est sorti du catalogue gardé ; sa réunion est connue.
        let c = n.session().await.unwrap();
        assert!(!c.verrou().contient(1927).unwrap());
        assert_eq!(c.verrou().reuni_vers(1927).unwrap(), Some(324));
    }

    #[tokio::test]
    async fn un_rattachement_douteux_ne_touche_a_rien_mais_le_jeu_reste_jouable() {
        // Fichiers différents sur la nouvelle fiche : pas de rattachement automatique.
        let s = serveur_reunion(json!([{"nom": "autre.exe", "taille": 9}]));
        let (d, n) = ouvert(&s).await;
        n.registre().ajouter(&jeu_du_pc(1927, &d.path().join("A"))).unwrap();
        assert!(n.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());
        assert!(n.registre().jeu(1927).unwrap().is_some(), "rien n'est touché");
        // … mais il reste visible et lançable par sa nouvelle fiche (ses parties continuent d'être sauvegardées).
        assert_eq!(n.jeux_du_pc().await.unwrap().len(), 1);
        assert!(n.jeu_visible(1927).await.is_ok());
        // Sa fiche reste la sienne, gardée avec lui (bouton « Jouer ») : jamais renvoyé vers la fiche 324.
        let medias = d.path().join("A").join("Frogtend").join("medias");
        std::fs::create_dir_all(&medias).unwrap();
        std::fs::write(medias.join("fiche.json"), json!({"id": 1927, "titre": "Probotector 2"}).to_string()).unwrap();
        let f = n.fiche(1927).await.unwrap();
        assert!(f.locale && f.reunie_dans.is_none(), "fiche locale, sans renvoi");
        assert_eq!(f.fiche["id"], 1927);

        // Le nouveau numéro est DÉJÀ sur le PC : rien n'est fusionné tout seul.
        let s = serveur_reunion(json!([{"nom": "jeu.exe", "taille": 6}]));
        let (d, n) = ouvert(&s).await;
        n.registre().ajouter(&jeu_du_pc(1927, &d.path().join("A"))).unwrap();
        n.registre().ajouter(&jeu_du_pc(324, &d.path().join("B"))).unwrap();
        assert!(n.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());
        assert!(n.registre().jeu(1927).unwrap().is_some() && n.registre().jeu(324).unwrap().is_some());

        // Une partie en cours : réessayé plus tard.
        let s = serveur_reunion(json!([{"nom": "jeu.exe", "taille": 6}]));
        let (d, n) = ouvert(&s).await;
        n.registre().ajouter(&jeu_du_pc(1927, &d.path().join("A"))).unwrap();
        {
            let _partie = n.occuper(1927);
            assert!(n.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());
        }
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().rattaches, vec![(1927, 324)], "après la partie");
    }

    #[tokio::test]
    async fn une_version_au_numero_negatif_se_rattache_et_ses_parties_suivent() {
        // Relevé réel du 18/10 : la fiche 324 porte la version -602 (seul 0 est une version de recensement).
        let s = serveur_reunion_version(json!([{"nom": "jeu.exe", "taille": 6}]), -602);
        let (d, n) = ouvert(&s).await;
        let mut j = jeu_du_pc(1927, &d.path().join("A"));
        j.version = -602;
        n.registre().ajouter(&j).unwrap();
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().rattaches, vec![(1927, 324)]);
        // Une version 0 (recensement, jamais arrivée) : jamais rattachée toute seule.
        let s0 = serveur_reunion_version(json!([{"nom": "jeu.exe", "taille": 6}]), 0);
        let (d0, n0) = ouvert(&s0).await;
        let mut j0 = jeu_du_pc(1927, &d0.path().join("A"));
        j0.version = 0;
        n0.registre().ajouter(&j0).unwrap();
        assert!(n0.synchroniser(|_, _| {}).await.unwrap().rattaches.is_empty());

        // La restauration retrouve les parties attendues sous l'ANCIEN numéro (sauvegarde d'avant le rattachement),
        // et la plus récente (sous le nouveau) l'emporte.
        let profil = n.session().await.unwrap().profil.id.clone();
        let zone = d.path().join("restauration").join(&profil).join("parties").join("jeux");
        std::fs::create_dir_all(zone.join("1927")).unwrap();
        std::fs::write(zone.join("1927").join("save.dat"), b"ancienne").unwrap();
        std::fs::write(zone.join("1927").join("seule.dat"), b"seule").unwrap();
        std::fs::create_dir_all(zone.join("324")).unwrap();
        std::fs::write(zone.join("324").join("save.dat"), b"recente").unwrap();
        let jeu = d.path().join("A");
        std::fs::create_dir_all(&jeu).unwrap();
        let r = n.reposer_parties_du_jeu(&profil, 324, &[], &jeu).unwrap();
        assert_eq!(std::fs::read(jeu.join("save.dat")).unwrap(), b"recente");
        assert_eq!(std::fs::read(jeu.join("seule.dat")).unwrap(), b"seule");
        assert!(r.reposes >= 2);
        assert!(!zone.join("1927").exists() && !zone.join("324").exists());
    }

    #[tokio::test]
    async fn les_fusions_d_avant_sont_rattrapees_une_seule_fois() {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "NES", "jeux": 1}]}));
        });
        // L'incrément (avec `depuis`) ne renvoie plus les fusions anciennes ; la page 1 complète, oui.
        let complet = s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").matches(|r| !r.query_params.as_ref().is_some_and(|q| q.iter().any(|(k, _)| k == "depuis")));
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 324, "titre": "Super C", "plateforme": "NES", "maj_le": "2026-10-01T00:00:00"}],
                "fusions": [{"ancien": 1927, "nouveau": 324, "le": "2026-10-05T14:02:37"}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").query_param_exists("depuis");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [], "ids_visibles": [324], "fusions": []}));
        });
        let (_d, n) = ouvert(&s).await;
        n.synchroniser(|_, _| {}).await.unwrap();
        complet.assert_hits(1);
        // Un profil d'AVANT la 1.14 (marque absente) : une seule page 1 sans `depuis`, puis plus jamais.
        n.session().await.unwrap().verrou().ecrire_meta("fusions_lues", "0").unwrap();
        n.session().await.unwrap().verrou().garder_fusions(&[], true).unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        complet.assert_hits(2);
        n.synchroniser(|_, _| {}).await.unwrap();
        complet.assert_hits(2);
        assert_eq!(n.session().await.unwrap().verrou().reuni_vers(1927).unwrap(), Some(324));
    }

    /// RÉEL, profil d'ESSAI temporaire (rien de Seb n'est touché) : un faux jeu du PC sous l'ancien numéro 1927, avec
    /// la vraie version et les vrais fichiers de la fiche 324 ; une vraie synchronisation doit le rattacher à 324.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_reunion -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_reunion() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(crate::coffre::CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Essai", None, Some(&jeton)).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false }).await.unwrap();
        let fiche = n.session().await.unwrap().source.fiche(324).await.unwrap();
        let v = fiche["versions"][0].clone();
        let mut j = jeu_du_pc(1927, &d.path().join("Jeu"));
        j.version = v["telechargement_id"].as_i64().unwrap();
        j.fichiers = v["fichiers"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let nom = f["nom"].as_str().unwrap().to_string();
                let nom = match f["dossier"].as_str().filter(|d| !d.is_empty()) {
                    Some(dd) => format!("{dd}/{nom}"),
                    None => nom,
                };
                crate::jeux_pc::FichierJeu { n: i as u32, nom, taille: f["taille"].as_u64().unwrap(), ..Default::default() }
            })
            .collect();
        println!("FICHE 324 « {} » : version {}, {} fichier(s)", fiche["titre"], j.version, j.fichiers.len());
        n.registre().ajouter(&j).unwrap();
        let debut = std::time::Instant::now();
        println!("SYNCHRO commence");
        let b = n.synchroniser(|p, j| if p % 10 == 0 { println!("page {p} : {j} jeux") }).await.unwrap();
        println!("SYNCHRO {} jeux en {:?} ; rattachés {:?}", b.jeux, debut.elapsed(), b.rattaches);
        // (Un verrou du registre à la fois : deux dans la même instruction se bloqueraient.)
        let ancien = n.registre().jeu(1927).unwrap().is_some();
        let nouveau = n.registre().jeu(324).unwrap().is_some();
        println!("REGISTRE 1927 : {ancien} ; 324 : {nouveau}");
        let fusions = n.session().await.unwrap().verrou().fusions().unwrap();
        println!("FUSIONS gardées : {}", fusions.len());
        // Un jeu du PC NON rattaché (version 0 : douteux) dont la fiche a été réunie : sa fiche reste la sienne.
        let (x, vers, _) = fusions.iter().find(|(a, _, _)| *a != 1927).cloned().unwrap();
        let mut k = jeu_du_pc(x, &d.path().join("Douteux"));
        k.version = 0;
        n.registre().ajouter(&k).unwrap();
        let m = d.path().join("Douteux").join("Frogtend").join("medias");
        std::fs::create_dir_all(&m).unwrap();
        std::fs::write(m.join("fiche.json"), json!({"id": x, "titre": "douteux"}).to_string()).unwrap();
        let f = n.fiche(x).await.unwrap();
        println!("DOUTEUX {x} (réuni à {vers}) : fiche {} locale {} renvoi {:?}", f.fiche["id"], f.locale, f.reunie_dans);
        println!("RATTACHES au second passage : {:?}", n.appliquer_fusions(&n.session().await.unwrap()).await);
        println!("FIN");
    }

    #[tokio::test]
    async fn un_ancien_catalogue_est_relu_en_entier_une_fois() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "SNES", "jeux": 1}]}));
        });
        // La relecture complète : SANS `depuis`.
        let complet = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").matches(|r| !r.query_params.as_ref().is_some_and(|q| q.iter().any(|(k, _)| k == "depuis")));
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "SNES", "maj_le": "2026-10-01T00:00:00", "images": {"jaquette": {"largeur": 10, "hauteur": 20}}}]}));
        });
        let increment = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").query_param_exists("depuis");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [], "ids_visibles": [1]}));
        });
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        complet.assert_hits(1);
        // Ensuite : l'incrément.
        n.synchroniser(|_, _| {}).await.unwrap();
        increment.assert_hits(1);
        complet.assert_hits(1);
        // Un cache d'avant (sans marqueur de schéma) : relu en entier UNE fois, puis l'incrément reprend.
        n.session().await.unwrap().verrou().ecrire_meta("schema_catalogue", "1").unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        complet.assert_hits(2);
        n.synchroniser(|_, _| {}).await.unwrap();
        complet.assert_hits(2);
        increment.assert_hits(2);
        let j = n.session().await.unwrap().verrou().jeu(1).unwrap().unwrap();
        assert_eq!(j.images.unwrap()["jaquette"].hauteur, Some(20));
    }

    #[tokio::test]
    async fn le_fond_du_menu_prend_le_premier_visuel_que_firehouse_a_et_le_garde() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "SNES", "jeux": 1}]}));
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 1, "titre": "A", "plateforme": "SNES"}]}));
        });
        // Pas de fond pour ce jeu, mais une capture (en 1 000 px au plus, jamais l'original).
        let fond = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/fond").query_param("largeur", "1000");
            t.status(404).json_body(json!({"ok": false}));
        });
        let capture = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/capture").query_param("largeur", "1000");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPVP8 ".to_vec());
        });
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();

        let img = n.visuel(1, &["fond", "capture"], 4000).await.unwrap().expect("la capture");
        assert!(img.octets.starts_with(b"RIFF"));
        // Une deuxième fois : tout vient du disque (absence du fond et capture retenues).
        assert!(n.visuel(1, &["fond", "capture"], 1000).await.unwrap().is_some());
        fond.assert_hits(1);
        capture.assert_hits(1);
        // Un type inconnu ou un chemin piégé n'est JAMAIS demandé à Firehouse ; un jeu hors de SA ludothèque : rien.
        let autre = serveur.mock(|w, t| {
            w.method(GET).path_contains("/api/jeux/v1/media/");
            t.status(200).body(b"x".to_vec());
        });
        assert!(n.visuel(1, &["../../moi", "boite_imaginaire"], 1000).await.unwrap().is_none());
        assert!(n.visuel(99, &["capture"], 1000).await.unwrap().is_none());
        assert!(n.visuel(-3, &["capture"], 1000).await.unwrap().is_none());
        autre.assert_hits(0);
        capture.assert_hits(1);
        // Sur le disque : seulement ces deux fichiers, dans le dossier du profil.
        let mut fichiers: Vec<String> = std::fs::read_dir(_d.path().join("profils").join(&id).join("visuels"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        fichiers.sort();
        assert_eq!(fichiers, ["1-capture-1000.img", "1-fond-1000.absent"]);
    }

    #[tokio::test]
    async fn hors_ligne_le_fond_garde_est_rendu_et_un_autre_profil_ne_le_voit_jamais() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "SNES", "jeux": 1}]}));
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 1, "titre": "A", "plateforme": "SNES"}]}));
        });
        // Le fond : en panne (503) ; la capture : servie.
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/fond");
            t.status(503).json_body(json!({"ok": false}));
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/capture");
            t.status(200).header("Content-Type", "image/webp").body(b"RIFF\0\0\0\0WEBPVP8 ".to_vec());
        });
        let (d, n) = noyau();
        let seb = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        let lea = n.creer_profil("Léa", None, Some("k")).unwrap().id;
        let co = Connexion { adresse: serveur.base_url(), simule: false };
        n.ouvrir(&seb, None, &co).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        // Un 503 sur le fond n'arrête pas la recherche : la capture vient.
        assert!(n.visuel(1, &["fond", "capture"], 1000).await.unwrap().is_some());
        // Vieillie de 8 jours, puis plus de serveur : la capture gardée est rendue quand même.
        let f = d.path().join("profils").join(&seb).join("visuels").join("1-capture-1000.img");
        let vieux = std::time::SystemTime::now() - std::time::Duration::from_secs(8 * 24 * 3600);
        std::fs::File::options().write(true).open(&f).unwrap().set_modified(vieux).unwrap();
        let hors_ligne = Connexion { adresse: "http://127.0.0.1:9".into(), simule: false };
        n.ouvrir(&seb, None, &hors_ligne).await.unwrap();
        assert!(n.visuel(1, &["capture"], 1000).await.unwrap().is_some(), "hors ligne : le visuel gardé");
        // Léa a le même jeu dans SA ludothèque : elle ne lit jamais le fichier de Seb (hors ligne, rien pour elle).
        n.ouvrir(&lea, None, &co).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        n.ouvrir(&lea, None, &hors_ligne).await.unwrap();
        assert!(n.visuel(1, &["capture"], 1000).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn un_jeu_redevenu_visible_declenche_une_synchronisation_complete() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": []}));
        });
        // L'incrément annonce l'id 3, visible mais ni changé ni connu : il faut tout relire.
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").query_param_exists("depuis");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "ids_visibles": [1, 3], "jeux": []}));
        });
        // Première synchronisation : seul le jeu 1 est visible.
        let mut premiere = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "PC", "maj_le": "2026-09-29T10:00:00"}]}));
        });
        let (_d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();
        assert_eq!(n.synchroniser(|_, _| {}).await.unwrap().jeux, 1);
        premiere.delete();
        // Puis le jeu 3 redevient visible (changement de grade), avec un maj_le ancien.
        let complete = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue").matches(|r| {
                !r.query_params.as_ref().is_some_and(|q| q.iter().any(|(k, _)| k == "depuis"))
            });
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "PC", "maj_le": "2026-09-29T10:00:00"},
                {"id": 3, "titre": "C", "plateforme": "PC", "maj_le": "2020-01-01T00:00:00"}]}));
        });
        let b = n.synchroniser(|_, _| {}).await.unwrap();
        assert_eq!((b.mode, b.jeux), ("complete", 2));
        complete.assert_hits(1);
    }

    #[tokio::test]
    async fn une_jaquette_changee_est_retelechargee_et_l_ancienne_effacee() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": []}));
        });
        let mut cat = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 1, "titre": "A", "plateforme": "PC", "jaquette": true, "jaquette_empreinte": "v1", "maj_le": "t1"}]}));
        });
        let media = serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/1/jaquette").query_param("largeur", "400");
            t.status(200).body([0xFFu8, 0xD8, 0xFF, 1]);
        });
        let (d, n) = noyau();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: serveur.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        // 350 est arrondi à la centaine supérieure : 400.
        n.jaquette(1, Some(350)).await.unwrap().unwrap();
        n.jaquette(1, Some(400)).await.unwrap().unwrap();
        media.assert_hits(1);

        // La jaquette change dans Firehouse : nouvelle empreinte (reçue par une synchronisation complète ici).
        cat.delete();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "ids_visibles": [1], "jeux": [
                {"id": 1, "titre": "A", "plateforme": "PC", "jaquette": true, "jaquette_empreinte": "v2", "maj_le": "t2"}]}));
        });
        n.synchroniser(|_, _| {}).await.unwrap();
        n.jaquette(1, Some(400)).await.unwrap().unwrap();
        media.assert_hits(2);
        let fichiers: Vec<String> = std::fs::read_dir(d.path().join("profils").join(&id).join("jaquettes"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(fichiers, vec!["1-400-v2.img".to_string()]);
    }

    #[tokio::test]
    async fn les_skins_se_lisent_sans_jeton_et_la_video_se_joint_a_l_origine() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/themes");
            t.status(200).header("etag", "W/\"s1\"").json_body(json!({"ok": true, "version": "s1", "themes": {
                "firehouse": {"base": {}, "resolus": {}, "video_api": "/api/jeux/v1/skin/firehouse/video"}}}));
        });
        let video = serveur.mock(|w, t| {
            // Le chemin est joint à l'ORIGINE : jamais /api/jeux/v1/api/jeux/v1/...
            w.method(GET).path("/api/jeux/v1/skin/firehouse/video");
            t.status(200).body(b"webm");
        });
        let (_d, n) = noyau();
        let c = Connexion { adresse: serveur.base_url(), simule: false };
        // Aucun profil ouvert : l'écran « Qui joue ? » a déjà ses skins.
        let s = n.skins(&c).await.unwrap().unwrap();
        assert_eq!(s["version"], "s1");
        assert_eq!(n.video_skin(&c, "firehouse").await.unwrap().unwrap(), b"webm");
        n.video_skin(&c, "firehouse").await.unwrap().unwrap();
        video.assert_hits(1); // gardée sur le disque
        assert_eq!(n.skins(&SIMULE).await.unwrap(), None);
    }

    #[tokio::test]
    async fn un_jeton_se_verifie_par_moi_avant_d_etre_range() {
        let serveur = MockServer::start();
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/moi").header("authorization", "Bearer bon");
            t.status(200).json_body(json!({"ok": true, "nom": "Seb", "grade": "admin"}));
        });
        serveur.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/moi");
            t.status(401).json_body(json!({"detail": "connexion requise"}));
        });
        let c = Connexion { adresse: serveur.base_url(), simule: false };
        assert_eq!(Noyau::verifier_jeton(&c, " bon ").await.unwrap()["grade"], "admin");
        assert!(matches!(Noyau::verifier_jeton(&c, "mauvais").await, Err(Erreur::JetonRefuse(_))));
    }

    /// Essai des MINIATURES sur le vrai Firehouse (lecture seule, jeton du profil lu dans le coffre).
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_miniatures -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_installation_cheatengine() {
        // Accord de Seb (02/10). Télécharge le paquet Cheat Engine servi par Firehouse dans un dossier TEMPORAIRE,
        // vérifie son empreinte, l'installe comme Frogtend le ferait, trouve le programme, puis tout est effacé.
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");
        let s = crate::source::Source::Firehouse(Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap());
        let p = s.paquet_emulateur("cheatengine").await.unwrap();
        let d = tempfile::tempdir().unwrap();
        let paquet = d.path().join("ce.paquet");
        let route = p["url"].as_str().unwrap().strip_prefix(crate::firehouse::PREFIXE).unwrap().to_string();
        let debut = std::time::Instant::now();
        let n = s.telecharger_route(&route, &paquet, &|_, _| {}).await.unwrap();
        println!("reçu {n} octets en {} s (annoncé {})", debut.elapsed().as_secs(), p["taille"]);
        let sha = crate::sauvegarde::empreinte(&paquet).unwrap();
        println!("empreinte {} (attendue {})", sha, p["sha256"]);
        assert_eq!(Some(sha.as_str()), p["sha256"].as_str());
        let r = crate::emulateurs::installer_paquet_decrit("Cheat Engine", &paquet, &d.path().join("Cheat Engine"), p["programme"].as_str(), None, None).unwrap();
        println!("programme : {r:?}");
        let ce = d.path().join("Cheat Engine");
        for f in ["autorun/SetMemoryRegion.lua", "autorun/FontSizeAllForms.lua", "LISEZMOI-FIREHOUSE.txt"] {
            println!("{f} : {}", if ce.join(f).is_file() { "présent" } else { "ABSENT" });
        }
    }

    #[tokio::test]
    #[ignore]
    async fn essai_contrat_13_14_sur_firehouse() {
        // LECTURE SEULE : les routes des besoins 13 et 14 (Firehouse 2.26.0). Rien n'est téléchargé ni installé.
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");
        let s = crate::source::Source::Firehouse(Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap());
        let e = s.emulateurs("Nintendo Switch").await.unwrap();
        for x in e["emulateurs"].as_array().cloned().unwrap_or_default() {
            println!("Switch : {} id={} programme={} portable={} telechargement={}", x["nom"], x["id"], x["programme"], x["portable"], x["telechargement"]);
        }
        println!("Switch autres : {}", e["autres"].to_string().chars().take(300).collect::<String>());
        if let crate::source::Source::Firehouse(c) = &s {
            for id in ["ryubing", "ef_ryu", "citron_neo"] {
                let b = c.brute(reqwest::Method::GET, &format!("/emulateurs/{id}/paquet"), None, &[]).await.unwrap();
                println!("brut {id} : {} {}", b.statut, String::from_utf8_lossy(&b.octets).chars().take(400).collect::<String>());
            }
        }
        // Contrat 1.38 (Switch 2, Eglantine).
        let e2 = s.emulateurs("Nintendo Switch 2").await.unwrap();
        for x in e2["emulateurs"].as_array().cloned().unwrap_or_default() {
            println!("Switch 2 : {} id={} programme={} portable={} ligne={}", x["nom"], x["id"], x["programme"], x["portable"], x["ligne_de_commande"]);
        }
        println!("conseil Switch 2 : recommande={} alternatives={}", e2["conseil"]["recommande"], e2["conseil"]["alternatives"]);
        for b in e2["bios"].as_array().cloned().unwrap_or_default() {
            // Jamais le contenu d'une clé : seulement sa fiche.
            println!("bios Switch 2 : {} type={} racine={} chemin={} dispo={} coffre={} version={} sha1?={}", b["fichier"], b["type"], b["racine"], b["chemin"], b["disponible"], b["coffre"], b["version"], b["sha1"].is_string());
        }
        for b in e2["conseil"]["bios"].as_array().cloned().unwrap_or_default() {
            // Jamais le contenu d'une clé : seulement sa fiche et son empreinte.
            println!("conseil Switch 2 bios : {} dispo={} chemin={} sha1={} version={}", b["fichier"], b["disponible"], b["chemin"], b["sha1"], b["version"]);
        }
        for id in ["eglantine", "lichii", "eden", "citron_neo", "ryubing", "xenia", "cemu", "cheatengine"] {
            match s.paquet_emulateur(id).await {
                Ok(p) => println!("paquet {id} : {} {} {} octets programme={} sha={}", p["version"], p["nom_fichier"], p["taille"], p["programme"], p["sha256"]),
                Err(err) => println!("paquet {id} : {err:?}"),
            }
        }
        for jeu in [110, 111] {
            let t = s.triches(jeu).await.unwrap();
            println!("triches {jeu} : {} code(s), {} mod(s), note={}, page_mods={}", t["codes"].as_array().map_or(0, |l| l.len()), t["mods"].as_array().map_or(0, |l| l.len()), t["note"], t["page_mods"]);
            for c in t["codes"].as_array().cloned().unwrap_or_default().iter().take(4) {
                println!("   {} | {} | {} | {} | dossier={} base={} confiance={} corresp={}", c["cle"], c["emulateur"], c["titre"], c["nom_fichier"], c["dossier"], c["base"], c["confiance"], c["correspondance"]);
            }
        }
    }

    #[tokio::test]
    #[ignore]
    async fn essai_assistant_sur_firehouse() {
        // UNE question, sur Dune : la forme réelle de la réponse (lot 7). Rien n'est exécuté.
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");
        let s = crate::source::Source::Firehouse(Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap());
        let debut = std::time::Instant::now();
        match s.assistant("Comment je lance ce jeu ?", Some(110), &[]).await {
            Ok(v) => {
                println!("en {} s", debut.elapsed().as_secs());
                println!("texte : {}", v["texte"].as_str().unwrap_or("").chars().take(600).collect::<String>());
                println!("actions : {}", v["actions_proposees"]);
                println!("clés : {:?}", v.as_object().map(|o| o.keys().collect::<Vec<_>>()));
            }
            Err(e) => println!("ERREUR {e:?} en {} s", debut.elapsed().as_secs()),
        }
    }

    #[tokio::test]
    #[ignore]
    async fn essai_recherche_sur_firehouse() {
        // LECTURE SEULE : la forme de GET /recherche (lot 6). Aucune demande n'est envoyée.
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        for texte in ["dune", "zelda ocarina", "xyzzyqq"] {
            let b = c.brute(reqwest::Method::GET, &format!("/recherche?texte={}", crate::source::encoder(texte)), None, &[]).await.unwrap();
            let t = String::from_utf8_lossy(&b.octets);
            println!("« {texte} » → {} : {}", b.statut, &t[..t.len().min(1500)]);
        }
    }

    #[tokio::test]
    #[ignore]
    async fn essai_plateformes_et_emulateurs_sur_firehouse() {
        // LECTURE SEULE : les plateformes du compte, et l'émulateur recommandé par Firehouse pour chacune.
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let s = crate::source::Source::Firehouse(c);
        for nom in std::env::var("FROGTEND_PLATEFORMES_ESSAI").unwrap_or_default().split(';').filter(|n| !n.is_empty()) {
            match s.emulateurs(nom).await {
                Ok(v) => {
                    let l: Vec<String> = v["emulateurs"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|e| format!("{}{}", e["nom"].as_str().unwrap_or("?"), if e["recommande"] == true { " (recommandé)" } else { "" }))
                        .collect();
                    println!("{nom:<30} → {}", l.join(", "));
                }
                Err(e) => println!("{nom:<30} → {e:?}"),
            }
        }
        let p = s.plateformes().await.unwrap();
        for pl in p["plateformes"].as_array().or(p.as_array()).cloned().unwrap_or_default() {
            let nom = pl["nom"].as_str().unwrap_or("?").to_string();
            let e = s.emulateurs(&nom).await.map(|v| {
                v["emulateurs"].as_array().cloned().unwrap_or_default().iter().take(3).map(|e| e["nom"].as_str().unwrap_or("?").to_string()).collect::<Vec<_>>().join(", ")
            });
            println!("{nom:<35} {:>5} jeu(x) — {}", pl["jeux"], e.unwrap_or_else(|e| format!("{e:?}")));
        }
    }

    #[tokio::test]
    #[ignore]
    async fn essai_miniatures_sur_firehouse() {
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        for id in [110, 111] {
            for largeur in ["", "?largeur=100", "?largeur=200", "?largeur=300", "?largeur=400", "?largeur=500", "?largeur=1000"] {
                let debut = std::time::Instant::now();
                match c.obtenir(&format!("/media/{id}/jaquette{largeur}"), None).await {
                    Ok(Reponse::Corps { octets, type_contenu, .. }) => println!(
                        "jeu {id} {largeur:<14} → {} octets, {:?}, {} ms",
                        octets.len(),
                        type_contenu,
                        debut.elapsed().as_millis()
                    ),
                    Ok(Reponse::NonModifie) => println!("jeu {id} {largeur:<14} → 304"),
                    Err(e) => println!("jeu {id} {largeur:<14} → ERREUR {e:?} ({} ms)", debut.elapsed().as_millis()),
                }
            }
        }
    }

    /// Essai des routes PUBLIQUES du vrai Firehouse (sans jeton), jamais lancé par la suite (`#[ignore]`).
    /// `cargo test essai_public -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_public_sur_firehouse() {
        let adresse =
            std::env::var("FROGTEND_ADRESSE_ESSAI").unwrap_or_else(|_| "https://jeux.hikari-no-sekai.fr".into());
        let (_d, n) = noyau();
        let c = Connexion { adresse, simule: false };
        let s = n.skins(&c).await.unwrap().expect("skins absents");
        let themes = s["themes"].as_object().unwrap();
        println!("SKINS sans jeton : {} (version {})", themes.len(), s["version"]);
        let avec_video: Vec<_> = themes.iter().filter(|(_, t)| t["video_api"].is_string()).map(|(k, t)| (k, &t["video_api"])).collect();
        println!("SKINS avec vidéo : {avec_video:?}");
        let v = n.video_skin(&c, "firehouse").await.unwrap().expect("vidéo absente");
        println!("VIDÉO firehouse : {} octets, début {:02X?}", v.len(), &v[..4]);
        assert_eq!(&v[..4], &[0x1A, 0x45, 0xDF, 0xA3], "un webm commence par l'en-tête EBML");
        let s2 = n.skins(&c).await.unwrap().unwrap();
        assert_eq!(s["version"], s2["version"]);
    }

    /// Essai sur le VRAI Firehouse, jamais lancé par la suite de tests (`#[ignore]`).
    /// Lecture seule. Jeton lu dans FROGTEND_JETON_ESSAI (jamais affiché), dossier temporaire effacé à la fin.
    /// `cargo test essai_reel -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_reel_sur_firehouse() {
        // Le jeton : FROGTEND_JETON_ESSAI, sinon celui du profil FROGTEND_PROFIL_ESSAI de l'application installée,
        // lu dans le coffre de Windows (ainsi, aucun jeton ne passe par une commande ni par un journal).
        let jeton = std::env::var("FROGTEND_JETON_ESSAI").unwrap_or_else(|_| {
            let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_JETON_ESSAI ou FROGTEND_PROFIL_ESSAI");
            crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil")
        });
        let adresse =
            std::env::var("FROGTEND_ADRESSE_ESSAI").unwrap_or_else(|_| "https://jeux.hikari-no-sekai.fr".into());
        let (_d, n) = noyau();
        let id = n.creer_profil("Essai", None, Some(&jeton)).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse, simule: false }).await.unwrap();

        let b = n.synchroniser(|p, j| println!("  page {p} : {j} jeux")).await.unwrap();
        println!("SYNCHRO : {} jeux, {} plateformes, {} page(s)", b.jeux, b.plateformes, b.pages);
        for p in n.plateformes(false).await.unwrap() {
            println!("  plateforme « {} » : {} jeu(x)", p.nom, p.jeux);
        }
        let liste = n.lister(&Filtre::default()).await.unwrap();
        for j in &liste.jeux {
            println!("  jeu {} « {} » ({:?}) jaquette={:?} versions={:?}", j.id, j.titre, j.annee, j.jaquette, j.versions);
        }
        if let Some(j) = liste.jeux.first() {
            let f = n.fiche(j.id).await.unwrap();
            println!(
                "FICHE {} : « {} », {} version(s), {} annexe(s), résumé de {} caractères",
                j.id,
                f.fiche["titre"].as_str().unwrap_or("?"),
                f.fiche["versions"].as_array().map_or(0, Vec::len),
                f.fiche["annexes"].as_array().map_or(0, Vec::len),
                f.fiche["resume"].as_str().map_or(0, |r| r.chars().count())
            );
            if let Some(a) = f.fiche["annexes"].as_array().and_then(|l| l.iter().find(|a| a["texte"] == true)) {
                let t = n.annexe_texte(j.id, a["i"].as_u64().unwrap() as u32, a["cle"].as_str().unwrap()).await.unwrap();
                println!("ANNEXE « {} » : {} caractères", a["titre"], t["texte"].as_str().map_or(0, |x| x.len()));
            }
            match n.jaquette(j.id, None).await.unwrap() {
                Some(img) => println!("JAQUETTE {} : {:?}, {} octets", j.id, img.type_contenu, img.octets.len()),
                None => println!("JAQUETTE {} : aucune", j.id),
            }
        }
        let c = Connexion { adresse: std::env::var("FROGTEND_ADRESSE_ESSAI").unwrap_or_else(|_| "https://jeux.hikari-no-sekai.fr".into()), simule: false };
        let skins = n.skins(&c).await.unwrap().expect("skins absents");
        println!("SKINS : {} (version {})", skins["themes"].as_object().map_or(0, |t| t.len()), skins["version"]);
        let deuxieme = n.skins(&c).await.unwrap().expect("skins absents au second appel");
        println!("COMPTE : {}", n.compte().await.unwrap());
        match n.video_skin(&c, "firehouse").await.unwrap() {
            Some(v) => println!("VIDÉO firehouse : {} octets", v.len()),
            None => println!("VIDÉO firehouse : aucune"),
        }
        if let Some(j) = liste.jeux.first() {
            match n.jaquette(j.id, Some(400)).await.unwrap() {
                Some(img) => println!("MINIATURE 400 : {:?}, {} octets", img.type_contenu, img.octets.len()),
                None => println!("MINIATURE 400 : aucune"),
            }
        }
        let b2 = n.synchroniser(|_, _| {}).await.unwrap();
        println!("2e SYNCHRO : mode {}, {} reçu(s), {} retiré(s), {} jeux", b2.mode, b2.recus, b2.retires, b2.jeux);
        assert_eq!(skins, deuxieme, "le cache ETag doit rendre les mêmes skins");
        println!("SKIN PERSONNEL : {:?}", n.skin_personnel().await.unwrap());
    }

    #[test]
    fn le_journal_ecrit_une_ligne_et_se_met_de_cote_quand_il_est_gros() {
        let (d, n) = noyau();
        n.journaliser("jaquette 110 : essai");
        let texte = std::fs::read_to_string(d.path().join("journal.txt")).unwrap();
        assert!(texte.trim_end().ends_with("jaquette 110 : essai"));
        std::fs::write(d.path().join("journal.txt"), vec![b'x'; (TAILLE_MAX_JOURNAL + 1) as usize]).unwrap();
        n.journaliser("suite");
        assert!(d.path().join("journal.1.txt").is_file());
        assert!(std::fs::read_to_string(d.path().join("journal.txt")).unwrap().contains("suite"));
    }

    #[test]
    fn le_cache_reste_utilisable_apres_une_erreur_en_plein_travail() {
        let s = Session {
            profil: ProfilVisible { id: "x".into(), nom: "X".into(), protege: false },
            dossier: std::env::temp_dir(),
            source: Source::Simulee,
            cache: std::sync::Mutex::new(Cache::en_memoire().unwrap()),
            perimee: Default::default(),
        };
        let s = std::sync::Arc::new(s);
        let s2 = s.clone();
        // Un travail qui échoue brutalement en tenant le verrou…
        let _ = std::thread::spawn(move || {
            let _garde = s2.verrou();
            panic!("échec simulé");
        })
        .join();
        // … n'empêche pas la suite de lire le cache.
        assert_eq!(s.verrou().nombre_de_jeux().unwrap(), 0);
    }

    #[test]
    fn reconnait_les_types_d_image() {
        assert_eq!(type_image(&[0xFF, 0xD8, 0xFF, 0]).as_deref(), Some("image/jpeg"));
        assert_eq!(type_image(b"RIFF\0\0\0\0WEBPVP8").as_deref(), Some("image/webp"));
        assert_eq!(type_image(b"xx"), None);
    }
}
