//! M3a (04/12) : le RETOUR DE POSE (contrat 1.63, forme proposée par Frogtend et acceptée par Firehouse le 04/12 ;
//! exemple réel `POST /nexus/retours` → `{ok, recus, ignores}`).
//!
//! Après chaque pose ou retrait d'un mod (ou d'un outil) d'après Firehouse, Frogtend note un retour : des identifiants,
//! des révisions, un événement et un code — JAMAIS un chemin, un nom de fichier, un pseudo ni un texte libre. Les retours
//! sont gardés dans le dossier du PROFIL (`<profil>/mods-pc/retours.json`), envoyés par lots de 50 au plus, et renvoyés
//! plus tard s'ils n'ont pas pu partir (hors ligne). Idempotents par (jeu, mod_id, file_id, outil, evenement, le) : un
//! retour déjà dans la file n'y entre pas deux fois. Un 429 `trop_de_retours` fait attendre (`Retry-After`).
//!
//! Événements : pose_ok, pose_echec, retrait_ok, retrait_echec, outil_pose_ok, outil_pose_echec ; M5a (contrat 1.63
//! lot 4a, § J bis) : `lancement_ok` / `lancement_plante`, seulement pour un TRAINER (`outil` = `trainer_<n>`, avec
//! `version_exe` exigée) — ce qui le rend « confirmé » chez Firehouse.

use crate::erreurs::{Erreur, Resultat};
use crate::nexus_relais::{EnvoiRetours, Relais, Retour, LOT_RETOURS};
use std::path::{Path, PathBuf};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// Les événements envoyés (liste fermée du contrat) ; ceux du lancement : un trainer seulement.
pub const EVENEMENTS: [&str; 8] = ["pose_ok", "pose_echec", "retrait_ok", "retrait_echec", "outil_pose_ok", "outil_pose_echec", "lancement_ok", "lancement_plante"];

/// M5a : les événements d'une partie avec le trainer.
pub const EVENEMENTS_LANCEMENT: [&str; 2] = ["lancement_ok", "lancement_plante"];

/// Les codes (liste fermée du contrat 1.63 et de son amendement).
pub const CODES: [&str; 24] = [
    "non_couvert",
    "ne_jamais_ecraser",
    "activation_refusee",
    "ligne_desactivee",
    "lecture_seule",
    "sha_different",
    "plan_change",
    "prerequis_refuse",
    "jeu_occupe",
    "abri_impossible",
    "disque_plein",
    "inconnu",
    "crc_different",
    "sortie_en_echec",
    "verification_echouee",
    "admin_refuse",
    "antivirus",
    "chargeur_en_conflit",
    "restaure_par_la_boutique",
    "ligne_disparue",
    // Lot 1.77 : la construction par l'outil (BodySlide) n'a pas abouti (le mod reste posé, « à activer »).
    "outil_echec",
    "outil_delai",
    "outil_hors_liste",
    "outil_version",
];

/// Au plus ce nombre de retours gardés (les plus anciens partent d'abord) : jamais une file sans fin.
pub const FILE_MAX: usize = 500;

/// Les lectures et écritures de la file (tous profils : chacun son fichier, une seule main à la fois).
static FILE: Mutex<()> = Mutex::new(());
/// Un envoi à la fois par profil (son dossier).
static EN_ENVOI: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
/// Après un 429, par profil : rien avant cette heure (secondes depuis 1970).
static PAS_AVANT: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());

/// Le fichier de la file d'un profil.
pub fn chemin(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join("mods-pc").join("retours.json")
}

fn cle(r: &Retour) -> (String, Option<u64>, Option<u64>, Option<String>, String, String) {
    (r.jeu.clone(), r.mod_id, r.file_id, r.outil.clone(), r.evenement.clone(), r.le.clone())
}

/// Un retour qu'on peut envoyer : un événement et un code de la liste fermée, un jeu de Nexus valable, un outil de
/// forme sûre (avec `mod_id`/`file_id` nuls) ou un mod (avec ses numéros), des révisions courtes.
pub fn valable(r: &Retour) -> bool {
    let court = |x: &Option<String>| x.as_deref().is_none_or(|t| t.len() <= 64 && !t.chars().any(char::is_control));
    let qui = match &r.outil {
        Some(o) => crate::mods_outils::cle_outil_sure(o) && r.mod_id.is_none() && r.file_id.is_none(),
        None => r.mod_id.is_some() && r.file_id.is_some(),
    };
    // M5a : `lancement_ok` / `lancement_plante` : un trainer seulement, avec la version de son programme du jeu.
    let lancement = EVENEMENTS_LANCEMENT.contains(&r.evenement.as_str());
    let lancement_ok = !lancement || (r.outil.as_deref().is_some_and(crate::mods_outils::cle_trainer_sure) && r.code.is_none() && r.version_exe.as_deref().is_some_and(|v| !v.trim().is_empty()));
    crate::nexus_relais::domaine_valable(&r.jeu)
        && EVENEMENTS.contains(&r.evenement.as_str())
        && lancement_ok
        && r.code.as_deref().is_none_or(|c| CODES.contains(&c))
        && qui
        && court(&r.revision_plan)
        && court(&r.revision_savoir)
        && court(&r.version_exe)
        && crate::nexus_relais::iso_vers_unix(&r.le).is_some()
}

/// La file d'un profil (illisible : vide).
pub fn lire(dossier_profil: &Path) -> Vec<Retour> {
    let _g = FILE.lock().unwrap_or_else(|e| e.into_inner());
    lire_sans_verrou(dossier_profil)
}

fn lire_sans_verrou(dossier_profil: &Path) -> Vec<Retour> {
    let f = chemin(dossier_profil);
    if std::fs::metadata(&f).is_ok_and(|m| m.len() > 4 * 1024 * 1024) {
        return Vec::new();
    }
    std::fs::read(&f).ok().and_then(|o| serde_json::from_slice::<Vec<Retour>>(&o).ok()).unwrap_or_default().into_iter().filter(valable).collect()
}

fn ecrire_sans_verrou(dossier_profil: &Path, l: &[Retour]) -> Resultat<()> {
    let f = chemin(dossier_profil);
    if let Some(p) = f.parent() {
        std::fs::create_dir_all(p)?;
    }
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(l).map_err(|e| Erreur::Disque(e.to_string()))?)?;
    std::fs::rename(&tmp, &f)?;
    Ok(())
}

/// Ajoute un retour à la file du profil (un retour pas valable : ignoré ; déjà dans la file : une seule fois).
pub fn ajouter(dossier_profil: &Path, r: Retour) -> Resultat<()> {
    if !valable(&r) {
        return Ok(());
    }
    let _g = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let mut l = lire_sans_verrou(dossier_profil);
    if l.iter().any(|x| cle(x) == cle(&r)) {
        return Ok(());
    }
    l.push(r);
    if l.len() > FILE_MAX {
        let trop = l.len() - FILE_MAX;
        l.drain(..trop);
    }
    ecrire_sans_verrou(dossier_profil, &l)
}

/// Retire de la file les retours envoyés (reçus ou ignorés par Firehouse : jamais renvoyés).
fn retirer(dossier_profil: &Path, envoyes: &[Retour]) -> Resultat<()> {
    let _g = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let mut l = lire_sans_verrou(dossier_profil);
    l.retain(|x| !envoyes.iter().any(|e| cle(e) == cle(x)));
    ecrire_sans_verrou(dossier_profil, &l)
}

/// Ce qu'un envoi de la file a donné (des nombres seulement, pour le journal).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BilanEnvoi {
    /// Retours retirés de la file (reçus ou ignorés par Firehouse).
    pub envoyes: usize,
    pub recus: u64,
    pub ignores: u64,
    /// Retours d'un lot refusé tel quel (400 `corps_invalide`) : écartés, jamais renvoyés sans fin.
    pub ecartes: usize,
}

impl BilanEnvoi {
    /// La ligne du journal : « retours : n reçus, m ignorés » (et les lots écartés) ; `None` : rien n'est parti.
    pub fn ligne_journal(&self) -> Option<String> {
        if self.envoyes == 0 && self.ecartes == 0 {
            return None;
        }
        let mut t = format!("retours : {} reçus, {} ignorés", self.recus, self.ignores);
        if self.ecartes > 0 {
            t.push_str(&format!(", {} écartés (lot refusé : 400)", self.ecartes));
        }
        Some(t)
    }
}

/// Envoie la file du profil par lots (≤ 50), jusqu'à ce qu'elle soit vide, ou à un 429 (rien avant `Retry-After`), ou à
/// une erreur (hors ligne : tout reste, renvoyé plus tard). Un lot refusé tel quel (400) est ÉCARTÉ de la file (compté) :
/// jamais renvoyé sans fin. Jamais deux envois à la fois pour un profil.
pub async fn envoyer(relais: &Relais<'_>, dossier_profil: &Path, maintenant: u64) -> Resultat<BilanEnvoi> {
    let mut bilan = BilanEnvoi::default();
    let profil = dossier_profil.to_path_buf();
    if PAS_AVANT.lock().unwrap_or_else(|e| e.into_inner()).get(&profil).is_some_and(|t| *t > maintenant) {
        return Ok(bilan);
    }
    if !EN_ENVOI.lock().unwrap_or_else(|e| e.into_inner()).insert(profil.clone()) {
        return Ok(bilan);
    }
    struct Fin(PathBuf);
    impl Drop for Fin {
        fn drop(&mut self) {
            EN_ENVOI.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
        }
    }
    let _fin = Fin(profil.clone());
    // Au plus autant de tours qu'il y a de lots dans une file pleine (jamais une boucle sans fin).
    for _ in 0..(FILE_MAX / LOT_RETOURS + 1) {
        let l = lire(dossier_profil);
        if l.is_empty() {
            break;
        }
        let lot: Vec<Retour> = l.into_iter().take(LOT_RETOURS).collect();
        match relais.envoyer_retours(&lot).await? {
            EnvoiRetours::Recus(r) => {
                retirer(dossier_profil, &lot)?;
                bilan.envoyes += lot.len();
                bilan.recus += r.recus;
                bilan.ignores += r.ignores;
            }
            EnvoiRetours::Rejete => {
                retirer(dossier_profil, &lot)?;
                bilan.ecartes += lot.len();
            }
            EnvoiRetours::Attendre(s) => {
                PAS_AVANT.lock().unwrap_or_else(|e| e.into_inner()).insert(profil.clone(), maintenant + s);
                break;
            }
        }
    }
    Ok(bilan)
}

/// Le code d'un échec quand AUCUN code n'a été noté là où le refus s'est produit (`SuiviPose::code`,
/// `mods::avec_code`) : toujours `inconnu` (jamais deviné d'après un texte).
pub fn code_de(_e: &Erreur) -> &'static str {
    "inconnu"
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

    fn retour(evenement: &str, le: &str) -> Retour {
        Retour {
            jeu: "residentevil42023".into(),
            mod_id: Some(3169),
            file_id: Some(17791),
            outil: None,
            revision_plan: Some("9a5c84bd".into()),
            revision_savoir: Some("2026-12-04.10".into()),
            version_exe: None,
            evenement: evenement.into(),
            code: None,
            le: le.into(),
        }
    }

    #[test]
    fn le_corps_reel_a_la_forme_d_un_retour() {
        // Le corps RÉEL envoyé par Firehouse pour son essai (événement volontairement hors liste) se relit en `Retour`.
        let v: serde_json::Value = serde_json::from_str(include_str!("../fixtures/nexus163/retours-post-corps.json")).unwrap();
        let r: Retour = serde_json::from_value(v["retours"][0].clone()).unwrap();
        assert_eq!((r.jeu.as_str(), r.mod_id, r.file_id, r.evenement.as_str()), ("residentevil42023", Some(3169), Some(17791), "essai_de_forme"));
        // Hors liste : jamais envoyé par Frogtend.
        assert!(!valable(&r));
        let ok = Retour { evenement: "pose_ok".into(), ..r };
        assert!(valable(&ok));
        // Sérialisé : les champs de la forme réelle, `outil` en plus (null pour un mod), rien d'autre.
        let s = serde_json::to_value(&ok).unwrap();
        let mut cles: Vec<&str> = s.as_object().unwrap().keys().map(String::as_str).collect();
        cles.sort();
        assert_eq!(cles, ["code", "evenement", "file_id", "jeu", "le", "mod_id", "outil", "revision_plan", "revision_savoir", "version_exe"]);
        let r: crate::nexus_relais::RetoursRecus = serde_json::from_str(include_str!("../fixtures/nexus163/retours-post-reponse.json")).unwrap();
        assert_eq!((r.ok, r.recus, r.ignores), (true, 0, 1));
    }

    #[test]
    fn un_retour_d_outil_n_a_ni_mod_ni_fichier() {
        let o = Retour { outil: Some("reframework".into()), mod_id: None, file_id: None, evenement: "outil_pose_ok".into(), ..retour("pose_ok", "2026-12-04T07:00:00+01:00") };
        assert!(valable(&o));
        assert!(!valable(&Retour { mod_id: Some(1), ..o.clone() }));
        assert!(!valable(&Retour { outil: Some("../x".into()), ..o.clone() }));
        assert!(!valable(&Retour { code: Some("texte libre".into()), ..o.clone() }));
        assert!(valable(&Retour { code: Some("chargeur_en_conflit".into()), evenement: "outil_pose_echec".into(), ..o }));
        // M5a : `lancement_ok` / `lancement_plante` : seulement pour un trainer (jamais pour un mod, ni un autre outil).
        assert!(!valable(&retour("lancement_ok", "2026-12-04T07:00:00+01:00")));
        let t = Retour { outil: Some("trainer_1".into()), mod_id: None, file_id: None, version_exe: Some("2.5".into()), evenement: "lancement_ok".into(), ..retour("pose_ok", "2026-12-04T07:00:00+01:00") };
        assert!(valable(&t));
        assert!(valable(&Retour { evenement: "lancement_plante".into(), ..t.clone() }));
        assert!(!valable(&Retour { outil: Some("reframework".into()), ..t.clone() }));
        assert!(!valable(&Retour { code: Some("inconnu".into()), ..t.clone() }));
        assert!(!valable(&Retour { version_exe: None, ..t.clone() }), "la version du jeu est exigée");
        assert!(!valable(&Retour { version_exe: Some(" ".into()), ..t.clone() }));
        assert!(!valable(&Retour { evenement: "lancement_douteux".into(), ..t }));
        assert!(!valable(&retour("pose_ok", "hier")));
    }

    #[test]
    fn la_file_est_gardee_par_profil_sans_doublon() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("profil-a"), d.path().join("profil-b"));
        ajouter(&a, retour("pose_ok", "2026-12-04T07:00:00+00:00")).unwrap();
        ajouter(&a, retour("pose_ok", "2026-12-04T07:00:00+00:00")).unwrap();
        ajouter(&a, retour("retrait_ok", "2026-12-04T07:05:00+00:00")).unwrap();
        ajouter(&a, retour("essai", "2026-12-04T07:05:00+00:00")).unwrap();
        assert_eq!(lire(&a).len(), 2);
        assert!(lire(&b).is_empty(), "jamais la file d'un autre profil");
        // Jamais un chemin ni un nom de fichier dans la file.
        let t = std::fs::read_to_string(chemin(&a)).unwrap();
        assert!(!t.contains('\\') && !t.contains(".txt") && !t.contains(".dll"));
    }

    #[test]
    fn la_file_est_plafonnee() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..(FILE_MAX + 3) {
            ajouter(d.path(), retour("pose_ok", &crate::mods_outils::iso_utc(1_795_618_800 + i as u64))).unwrap();
        }
        let l = lire(d.path());
        assert_eq!(l.len(), FILE_MAX);
        assert_eq!(l[0].le, crate::mods_outils::iso_utc(1_795_618_800 + 3), "les plus anciens partent d'abord");
    }

    #[tokio::test]
    async fn la_file_part_par_lots_et_reste_si_firehouse_ne_repond_pas() {
        let s = MockServer::start();
        let d = tempfile::tempdir().unwrap();
        for i in 0..(LOT_RETOURS + 5) {
            ajouter(d.path(), retour("pose_ok", &crate::mods_outils::iso_utc(1_795_618_800 + i as u64))).unwrap();
        }
        let m = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/retours").header("authorization", "Bearer j").matches(|r| {
                let v: serde_json::Value = serde_json::from_slice(r.body.as_deref().unwrap_or_default()).unwrap_or_default();
                v["retours"].as_array().is_some_and(|l| !l.is_empty() && l.len() <= LOT_RETOURS)
            });
            t.status(200).json_body(serde_json::json!({"ok": true, "recus": 50, "ignores": 0}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(crate::nexus_relais::Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let b = envoyer(&r, d.path(), 1_795_618_800).await.unwrap();
        assert_eq!((b.envoyes, b.recus, b.ignores, b.ecartes), (LOT_RETOURS + 5, 100, 0, 0));
        assert_eq!(b.ligne_journal().as_deref(), Some("retours : 100 reçus, 0 ignorés"));
        m.assert_hits(2);
        assert!(lire(d.path()).is_empty());
        // Firehouse injoignable : la file reste, intacte.
        ajouter(d.path(), retour("retrait_ok", "2026-12-04T08:00:00+00:00")).unwrap();
        let c2 = crate::firehouse::Client::nouveau("http://127.0.0.1:9", "j").unwrap();
        let r2 = Relais::avec(&c2, &g, || 1_795_618_800);
        assert!(envoyer(&r2, d.path(), 1_795_618_800).await.is_err());
        assert_eq!(lire(d.path()).len(), 1);
    }

    #[tokio::test]
    async fn un_429_fait_attendre_sans_toucher_au_quota_de_nexus() {
        let s = MockServer::start();
        let d = tempfile::tempdir().unwrap();
        ajouter(d.path(), retour("pose_ok", "2026-12-04T07:00:00+00:00")).unwrap();
        let m = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/retours");
            t.status(429).header("Retry-After", "120").json_body(serde_json::json!({"ok": false, "code": "trop_de_retours"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(crate::nexus_relais::Garde::default());
        let r = Relais::avec(&c, &g, || 2_000_000_000);
        assert_eq!(envoyer(&r, d.path(), 2_000_000_000).await.unwrap(), BilanEnvoi::default());
        assert_eq!(lire(d.path()).len(), 1, "gardé pour plus tard");
        assert!(g.lock().unwrap().quota.is_none(), "le quota de Nexus n'est pas touché");
        // Avant la reprise : rien ne part.
        assert_eq!(envoyer(&r, d.path(), 2_000_000_060).await.unwrap().envoyes, 0);
        m.assert_hits(1);
    }

    #[test]
    fn le_repli_ne_devine_jamais_un_code() {
        assert_eq!(code_de(&Erreur::Refus(crate::mods_outils::CHARGEUR_EN_CONFLIT.into())), "inconnu");
        assert_eq!(code_de(&Erreur::Disque("Pas assez de place sur le disque pour ce mod.".into())), "inconnu");
        for c in CODES {
            assert!(c.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
        }
    }

    #[tokio::test]
    async fn un_lot_refuse_400_est_ecarte_et_jamais_renvoye() {
        let s = MockServer::start();
        let d = tempfile::tempdir().unwrap();
        ajouter(d.path(), retour("pose_ok", "2026-12-04T07:00:00+00:00")).unwrap();
        let m = s.mock(|w, t| {
            w.method(POST).path("/api/jeux/v1/nexus/retours");
            t.status(400).json_body(serde_json::json!({"ok": false, "code": "corps_invalide", "detail": "corps invalide"}));
        });
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let g = Mutex::new(crate::nexus_relais::Garde::default());
        let r = Relais::avec(&c, &g, || 1_795_618_800);
        let b = envoyer(&r, d.path(), 1_795_618_800).await.unwrap();
        assert_eq!((b.envoyes, b.ecartes), (0, 1));
        assert_eq!(b.ligne_journal().as_deref(), Some("retours : 0 reçus, 0 ignorés, 1 écartés (lot refusé : 400)"));
        assert!(lire(d.path()).is_empty(), "écarté de la file");
        envoyer(&r, d.path(), 1_795_618_800).await.unwrap();
        m.assert_hits(1);
    }
}
