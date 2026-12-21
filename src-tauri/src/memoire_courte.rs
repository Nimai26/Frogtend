//! CL-a (18/12, lot « CL ») : une mémoire COURTE (quelques secondes) des réponses de Firehouse, PAR PROFIL, pour qu'une
//! même ouverture d'écran ne pose pas deux fois la même question (« 🎯 Triches et mods » lisait `/jeu/{f}/triche` deux
//! fois et `/nexus/{d}/savoir` deux fois à chaque ouverture).
//!
//! Règles :
//! - la clé contient TOUJOURS le dossier du profil : jamais une réponse reçue pour une personne n'est rendue à une autre
//!   (un jeton admin peut recevoir des mods adultes) ;
//! - rien n'est gardé si la session a été remplacée pendant la question (`garder` faux) ;
//! - une erreur n'est jamais gardée (la question suivante repart chez Firehouse) ;
//! - deux questions identiques en même temps n'en font qu'une : la seconde attend la première (un verrou par clé), puis
//!   lit sa réponse ;
//! - rien sur le disque : la mémoire meurt avec le programme, et chaque entrée au bout de sa durée (choisie par
//!   l'appelant, jamais plus de [`DUREE_MAX`]).

use crate::erreurs::Resultat;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Au-delà, une réponse n'est plus « de la même ouverture » : jamais gardée plus longtemps, quoi que demande l'appelant.
pub const DUREE_MAX: Duration = Duration::from_secs(30);

type Case<T> = Arc<tokio::sync::Mutex<Option<(Instant, T)>>>;

/// Une mémoire courte de réponses de type `T`, rangées par (dossier du profil, clé).
pub struct MemoireCourte<T> {
    cases: std::sync::Mutex<BTreeMap<(PathBuf, String), Case<T>>>,
}

impl<T: Clone> MemoireCourte<T> {
    pub const fn nouvelle() -> Self {
        MemoireCourte { cases: std::sync::Mutex::new(BTreeMap::new()) }
    }

    fn case(&self, dossier: &Path, cle: &str, maintenant: Instant) -> Case<T> {
        let mut c = self.cases.lock().unwrap_or_else(|e| e.into_inner());
        // Le ménage : une case libre (personne ne l'attend) dont la réponse est trop vieille, ou vide, s'en va.
        c.retain(|_, v| match v.try_lock() {
            Ok(g) => g.as_ref().is_some_and(|(t, _)| maintenant.saturating_duration_since(*t) < DUREE_MAX),
            Err(_) => true,
        });
        c.entry((dossier.to_path_buf(), cle.to_string())).or_default().clone()
    }

    /// La réponse gardée pour ce profil et cette clé si elle a moins de `duree`, sinon celle de `lire` (gardée seulement
    /// si elle a réussi ET si `garder()` le permet encore à son retour).
    pub async fn obtenir<F, Fut>(&self, dossier: &Path, cle: &str, duree: Duration, garder: impl Fn() -> bool, lire: F) -> Resultat<T>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Resultat<T>>,
    {
        let duree = duree.min(DUREE_MAX);
        let case = self.case(dossier, cle, Instant::now());
        let mut g = case.lock().await;
        if let Some((t, v)) = g.as_ref() {
            if Instant::now().saturating_duration_since(*t) < duree {
                return Ok(v.clone());
            }
        }
        let r = lire().await;
        match &r {
            Ok(v) if garder() => *g = Some((Instant::now(), v.clone())),
            _ => *g = None,
        }
        r
    }

    /// Oublie tout ce qui a été gardé pour ce profil (ex. : après un geste qui change la réponse).
    pub fn oublier_profil(&self, dossier: &Path) {
        self.cases.lock().unwrap_or_else(|e| e.into_inner()).retain(|(d, _), _| d != dossier);
    }
}

/// Au plus ce nombre d'entrées dans une [`MemoireEtag`] (les plus anciennes partent d'abord).
pub const ETAG_ENTREES_MAX: usize = 64;

/// ZR1-f2 (contrat 1.75) : une mémoire de l'ETag d'une réponse et de cette réponse, rangés par (place de la session, clé)
/// — en mémoire seulement, jamais sur le disque, chaque entrée au plus la durée donnée par l'appelant. Elle ne sert qu'à
/// envoyer `If-None-Match` : la réponse gardée n'est rendue qu'après un 304 de Firehouse (rien n'a changé).
pub struct MemoireEtag<T> {
    cases: std::sync::Mutex<BTreeMap<(PathBuf, String), (Instant, String, T)>>,
}

impl<T: Clone> MemoireEtag<T> {
    pub const fn nouvelle() -> Self {
        MemoireEtag { cases: std::sync::Mutex::new(BTreeMap::new()) }
    }

    fn verrou(&self) -> std::sync::MutexGuard<'_, BTreeMap<(PathBuf, String), (Instant, String, T)>> {
        self.cases.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// L'ETag et la réponse gardés pour cette place et cette clé, s'ils ont moins de `duree`.
    pub fn lire(&self, place: &Path, cle: &str, duree: Duration) -> Option<(String, T)> {
        let c = self.verrou();
        let (t, e, v) = c.get(&(place.to_path_buf(), cle.to_string()))?;
        (Instant::now().saturating_duration_since(*t) < duree).then(|| (e.clone(), v.clone()))
    }

    /// Range l'ETag `etag` et sa réponse (la plus ancienne entrée part au-delà de [`ETAG_ENTREES_MAX`]).
    pub fn ranger(&self, place: &Path, cle: &str, etag: &str, v: &T) {
        let mut c = self.verrou();
        c.insert((place.to_path_buf(), cle.to_string()), (Instant::now(), etag.to_string(), v.clone()));
        while c.len() > ETAG_ENTREES_MAX {
            let Some(plus_vieille) = c.iter().min_by_key(|(_, (t, _, _))| *t).map(|(k, _)| k.clone()) else { break };
            c.remove(&plus_vieille);
        }
    }

    /// Oublie l'ETag de cette place et de cette clé.
    pub fn oublier(&self, place: &Path, cle: &str) {
        self.verrou().remove(&(place.to_path_buf(), cle.to_string()));
    }

    /// Oublie tout ce qui a été rangé sous ce dossier de profil (toutes ses places : tous ses jetons).
    pub fn oublier_sous(&self, dossier: &Path) {
        self.verrou().retain(|(place, _), _| !place.starts_with(dossier));
    }
}

/// La place d'une session dans une mémoire courte : le dossier de son profil ET l'empreinte de son jeton (un autre jeton
/// posé sur le même profil, peut-être d'un autre grade, ne relit jamais ce que l'ancien avait reçu). L'empreinte n'est
/// qu'une clé en mémoire : jamais écrite, jamais journalisée.
pub fn place_de_session(s: &crate::noyau::Session) -> PathBuf {
    let jeton = match &s.source {
        crate::source::Source::Firehouse(c) => c.empreinte_jeton().unwrap_or_default(),
        _ => "simule".into(),
    };
    place(&s.dossier, &jeton)
}

fn place(dossier: &Path, jeton: &str) -> PathBuf {
    dossier.join(format!("#jeton-{jeton}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::erreurs::Erreur;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const LONGTEMPS: Duration = Duration::from_secs(20);

    #[tokio::test]
    async fn une_reponse_recente_est_rendue_sans_reposer_la_question() {
        let m = MemoireCourte::<u32>::nouvelle();
        let n = AtomicUsize::new(0);
        let lire = || async {
            n.fetch_add(1, Ordering::SeqCst);
            Ok(7)
        };
        let d = Path::new("profil-a");
        assert_eq!(m.obtenir(d, "triche:1", LONGTEMPS, || true, lire).await.unwrap(), 7);
        assert_eq!(m.obtenir(d, "triche:1", LONGTEMPS, || true, lire).await.unwrap(), 7);
        assert_eq!(n.load(Ordering::SeqCst), 1, "une seule question");
        // Une durée écoulée (zéro) : la question repart.
        assert_eq!(m.obtenir(d, "triche:1", Duration::ZERO, || true, lire).await.unwrap(), 7);
        assert_eq!(n.load(Ordering::SeqCst), 2);
        // Une autre clé : une autre question.
        m.obtenir(d, "triche:2", LONGTEMPS, || true, lire).await.unwrap();
        assert_eq!(n.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn jamais_la_reponse_d_un_autre_profil() {
        let m = MemoireCourte::<&'static str>::nouvelle();
        m.obtenir(Path::new("admin"), "savoir:x", LONGTEMPS, || true, || async { Ok("reçu pour l'admin") }).await.unwrap();
        let v = m.obtenir(Path::new("mineur"), "savoir:x", LONGTEMPS, || true, || async { Ok("reçu pour le mineur") }).await.unwrap();
        assert_eq!(v, "reçu pour le mineur");
        // Oublier un profil ne touche pas l'autre.
        m.oublier_profil(Path::new("mineur"));
        let v = m.obtenir(Path::new("admin"), "savoir:x", LONGTEMPS, || true, || async { Ok("relu") }).await.unwrap();
        assert_eq!(v, "reçu pour l'admin");
        let v = m.obtenir(Path::new("mineur"), "savoir:x", LONGTEMPS, || true, || async { Ok("relu") }).await.unwrap();
        assert_eq!(v, "relu");
    }

    /// Le même profil avec un autre jeton : une autre place (jamais ce que l'ancien jeton avait reçu).
    #[test]
    fn un_autre_jeton_sur_le_meme_profil_a_une_autre_place() {
        let d = Path::new("profils").join("seb");
        assert_ne!(place(&d, "aaa"), place(&d, "bbb"));
        assert_eq!(place(&d, "aaa"), place(&d, "aaa"));
        assert_ne!(place(&d, "aaa"), place(&Path::new("profils").join("sœur"), "aaa"));
    }

    #[tokio::test]
    async fn ni_une_erreur_ni_une_session_remplacee_ne_sont_gardees() {
        let m = MemoireCourte::<u32>::nouvelle();
        let d = Path::new("p");
        assert!(m.obtenir(d, "k", LONGTEMPS, || true, || async { Err(Erreur::Reseau("coupé".into())) }).await.is_err());
        assert_eq!(m.obtenir(d, "k", LONGTEMPS, || true, || async { Ok(1) }).await.unwrap(), 1);
        // Une session remplacée en route : rendu à l'appelant (qui refuse ensuite), jamais gardé.
        let m2 = MemoireCourte::<u32>::nouvelle();
        assert_eq!(m2.obtenir(d, "k", LONGTEMPS, || false, || async { Ok(5) }).await.unwrap(), 5);
        assert_eq!(m2.obtenir(d, "k", LONGTEMPS, || true, || async { Ok(6) }).await.unwrap(), 6);
    }

    #[tokio::test]
    async fn la_duree_est_plafonnee() {
        let m = MemoireCourte::<u32>::nouvelle();
        let d = Path::new("p");
        m.obtenir(d, "k", Duration::from_secs(3600), || true, || async { Ok(1) }).await.unwrap();
        // Une entrée posée il y a plus que le plafond : jamais rendue, même si l'appelant demande une heure.
        {
            let case = m.case(d, "k", Instant::now());
            let mut g = case.lock().await;
            if let Some(passe) = Instant::now().checked_sub(DUREE_MAX + Duration::from_secs(1)) {
                g.as_mut().unwrap().0 = passe;
            } else {
                // Leçon du 15/12 : un PC démarré depuis moins de 31 s n'a pas assez de recul ; la vérification est sautée.
                eprintln!("PC démarré trop récemment : vérification du plafond sautée");
                return;
            }
        }
        assert_eq!(m.obtenir(d, "k", Duration::from_secs(3600), || true, || async { Ok(2) }).await.unwrap(), 2);
    }

    #[tokio::test]
    async fn deux_questions_en_meme_temps_n_en_font_qu_une() {
        let m = MemoireCourte::<u32>::nouvelle();
        let n = AtomicUsize::new(0);
        let lire = || async {
            n.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(50)).await;
            Ok(3)
        };
        let d = Path::new("p");
        let (a, b) = tokio::join!(m.obtenir(d, "k", LONGTEMPS, || true, lire), m.obtenir(d, "k", LONGTEMPS, || true, lire));
        assert_eq!((a.unwrap(), b.unwrap()), (3, 3));
        assert_eq!(n.load(Ordering::SeqCst), 1);
    }

    /// ZR1-f2 : la mémoire des ETag rend ce qui a été rangé pour CETTE place, pas au-delà de sa durée, oublie sur demande
    /// et ne dépasse jamais `ETAG_ENTREES_MAX` entrées (la plus ancienne part).
    #[test]
    fn la_memoire_des_etag_est_par_place_bornee_et_oubliable() {
        let m = MemoireEtag::<u32>::nouvelle();
        let (a, b) = (Path::new("admin#jeton-a"), Path::new("mineur#jeton-b"));
        m.ranger(a, "savoir:x", "\"e1\"", &1);
        assert_eq!(m.lire(a, "savoir:x", LONGTEMPS), Some(("\"e1\"".to_string(), 1)));
        assert_eq!(m.lire(b, "savoir:x", LONGTEMPS), None, "jamais l'ETag d'une autre place");
        assert_eq!(m.lire(a, "savoir:y", LONGTEMPS), None);
        assert_eq!(m.lire(a, "savoir:x", Duration::ZERO), None, "trop vieux");
        m.oublier(a, "savoir:x");
        assert_eq!(m.lire(a, "savoir:x", LONGTEMPS), None);
        for i in 0..(ETAG_ENTREES_MAX as u32 + 5) {
            m.ranger(a, &format!("k{i}"), "\"e\"", &i);
        }
        assert_eq!(m.verrou().len(), ETAG_ENTREES_MAX);
        assert_eq!(m.lire(a, "k0", LONGTEMPS), None, "la plus ancienne est partie");
        assert!(m.lire(a, &format!("k{}", ETAG_ENTREES_MAX as u32 + 4), LONGTEMPS).is_some());
    }
}
