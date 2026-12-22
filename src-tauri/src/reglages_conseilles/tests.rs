//! ZR2 : les tests des réglages conseillés (lecture stricte sur les relevés RÉELS de Firehouse, états, moteur des
//! fichiers de réglages, pose et retrait dans des dossiers temporaires — jamais les vraies données de Seb).

use super::*;
use crate::jeux_pc::{Etat, Installation, LancementBoutique};
use serde_json::json;

/// Relevés réels du 22/12 (contrat 1.76) : Skyrim SE (2 réglages × 3 actions, une par boutique, cp1252, « = ») et
/// Cyberpunk 2077 (1 réglage, 2 actions, base `jeu`, « = » avec espaces) ; AoE IV (contrat 1.74) : `[]`.
const SKYRIM: &str = include_str!("../../../fixtures/contrat176/recherche-skyrimse.json");
const CYBERPUNK: &str = include_str!("../../../fixtures/contrat176/recherche-cyberpunk.json");
const AOE4: &str = include_str!("../../../fixtures/contrat174/recherche-aoe4.json");

fn reel(t: &str) -> Value {
    serde_json::from_str(t).unwrap()
}

/// Un réglage servi valable (forme du contrat 1.76) ; `x` remplace ou ajoute des champs du réglage, `a` de son action.
fn json_reglage(x: Value, a: Value) -> Value {
    let mut action = json!({"type": "ini_cle", "base": "documents_my_games", "chemin": "Jeu Exemple/Jeu.ini", "section": "General", "cle": "sIntro",
        "valeur": "0", "separateur": "=", "encodage": "cp1252", "si_absent": "creer", "boutiques": []});
    for (k, v) in a.as_object().unwrap() {
        action[k] = v.clone();
    }
    let mut r = json!({"cle_reglage": "jeu.intro", "titre_fr": "Passer l'intro", "pourquoi_fr": "Plus vite.", "effets_fr": [], "conseille": true,
        "boutiques": [], "version_jeu_min": null, "version_jeu_max": null, "verifie_sur": null,
        "source": "https://www.pcgamingwiki.com/wiki/X", "revision": 1, "actions": [action]});
    for (k, v) in x.as_object().unwrap() {
        r[k] = v.clone();
    }
    r
}

fn servis_de(r: Value) -> Vec<ReglageServi> {
    reglages_servis(&json!({ "reglages_conseilles": [r] }))
}

/// Un dossier temporaire sous `D:/temp-tests-frogtend` (TMP) : la base « jeu », `My Games` et la garde.
struct Bac {
    _d: tempfile::TempDir,
    jeu: PathBuf,
    my_games: PathBuf,
    garde: PathBuf,
}

impl Bac {
    fn nouveau() -> Bac {
        let d = tempfile::tempdir().unwrap();
        let (jeu, my_games, garde) = (d.path().join("Jeu"), d.path().join("Documents").join("My Games"), d.path().join("donnees").join("mods"));
        for x in [&jeu, &my_games, &garde] {
            std::fs::create_dir_all(x).unwrap();
        }
        Bac { _d: d, jeu, my_games, garde }
    }

    fn racines(&self) -> Racines {
        Racines { jeu: self.jeu.clone(), documents_my_games: Some(self.my_games.clone()), appdata_local: None }
    }
}

fn jeu_pc(boutique: Option<&str>, dossier: &Path) -> JeuPc {
    JeuPc {
        id: 110,
        version: 200,
        titre: "Skyrim".into(),
        plateforme: "Windows".into(),
        dossier: dossier.to_string_lossy().into(),
        etat: Etat::Telecharge,
        total: 0,
        fichiers: vec![],
        message: None,
        ajoute_le: "1".into(),
        ajoute_par: "seb".into(),
        installation: Some(Installation {
            dossier: dossier.to_string_lossy().into(),
            methode: crate::installation::Methode::Aucune,
            lanceur: None,
            fichier_du_jeu: None,
            installe_le: "1".into(),
            versions: vec![],
            boutique: boutique.map(|s| LancementBoutique { source: s.into(), cle: "x".into() }),
            extraits: vec![],
        }),
        temps_jeu: 0,
        derniere_partie: None,
    }
}

fn sans_nom(_: &str) -> Option<String> {
    None
}

fn ctx<'a>(copie: Option<&str>, racines: &'a Racines) -> Contexte<'a> {
    Contexte { copie: Ok(copie.map(String::from)), version: None, racines: Some(racines), moi: "seb", noms: &sans_nom, mods: &[] }
}

fn etats(p: &[PropositionReglage]) -> Vec<(&str, EtatReglage)> {
    p.iter().map(|x| (x.cle_reglage.as_str(), x.etat)).collect()
}

/// Pose tout ce qui est proposable (coché) pour cette copie.
fn poser_tout(b: &Bac, servis: &[ReglageServi], copie: Option<&str>, choisies: &[&str], date: &str) -> Resultat<Bilan> {
    let r = b.racines();
    let p = propositions(servis, &lire(&b.garde), &ctx(copie, &r));
    let proposees: Vec<(String, u64)> = servis.iter().map(|s| (s.cle_reglage.clone(), s.revision)).collect();
    let choisies: Vec<String> = choisies.iter().map(|c| c.to_string()).collect();
    poser(&b.garde, &r, servis, &p, copie, &DemandePose { source: "firehouse:1", proposees: &proposees, choisies: &choisies, auteur: "seb", date })
}

// --- 1. Lecture sur les relevés réels ---

#[test]
fn les_releves_reels_se_lisent() {
    let s = reglages_servis(&reel(SKYRIM));
    assert_eq!(s.len(), 2);
    assert_eq!((s[0].cle_reglage.as_str(), s[0].conseille, s[0].revision), ("skyrim.sintrosequence", true, 2));
    assert_eq!((s[1].cle_reglage.as_str(), s[1].conseille), ("skyrim.balwaysactive", false));
    assert_eq!(s[0].actions.len(), 3);
    assert!(s.iter().all(|r| r.actions.len() == 3 && r.arguments.is_empty() && r.source_nom.as_deref() == Some("PCGamingWiki")));
    assert!(s[0].actions.iter().all(|a| a.encodage == Encodage::Cp1252 && a.separateur == "=" && a.base == "documents_my_games" && a.section.as_deref() == Some("General")));
    assert_eq!(s[0].actions.iter().map(|a| a.boutiques.clone()).collect::<Vec<_>>(), vec![vec!["gog".to_string()], vec!["steam".into()], vec!["epic".into()]]);
    let c = reglages_servis(&reel(CYBERPUNK));
    assert_eq!(c.len(), 1);
    assert_eq!((c[0].cle_reglage.as_str(), c[0].revision, c[0].verifie_sur.as_deref()), ("user.antialiasing", 1, Some("GOG v1.04")));
    assert_eq!(c[0].actions.len(), 2);
    assert!(c[0].actions.iter().all(|a| a.separateur == " = " && a.base == "jeu" && a.chemin == "engine/config/platform/pc/user.ini" && a.boutiques.is_empty()));
    assert!(reglages_servis(&reel(AOE4)).is_empty());
    assert!(reglages_servis(&json!({})).is_empty());
    assert!(reglages_servis(&json!({"reglages_conseilles": "x"})).is_empty());
}

#[test]
fn le_nom_de_la_source_et_verifie_sur() {
    assert_eq!(nom_de_source("https://www.pcgamingwiki.com/wiki/X").as_deref(), Some("PCGamingWiki"));
    assert_eq!(nom_de_source("https://exemple.org/a").as_deref(), Some("exemple.org"));
    assert_eq!(nom_de_source("http://exemple.org/a"), None);
    assert_eq!(verifie_sur_court("GOG v1.04").as_deref(), Some("GOG v1.04"));
    assert_eq!(verifie_sur_court("Steam 1.6.1170").as_deref(), Some("Steam 1.6.1170"));
    assert_eq!(verifie_sur_court("tested on my machine with GOG v1.04"), None);
    assert_eq!(verifie_sur_court("GOG version récente"), None);
}

// --- 2. Refus par champ (réglage refusé EN ENTIER) ---

#[test]
fn le_reglage_valable_de_reference_est_lu() {
    assert_eq!(servis_de(json_reglage(json!({}), json!({}))).len(), 1);
}

#[test]
fn chaque_champ_retire_refuse_le_reglage() {
    for k in ["cle_reglage", "titre_fr", "pourquoi_fr", "effets_fr", "conseille", "boutiques", "version_jeu_min", "version_jeu_max", "verifie_sur", "source", "revision", "actions"] {
        let mut r = json_reglage(json!({}), json!({}));
        r.as_object_mut().unwrap().remove(k);
        assert!(servis_de(r).is_empty(), "réglage sans {k} : refusé");
    }
    for k in ["type", "base", "chemin", "section", "cle", "valeur", "separateur", "encodage", "si_absent", "boutiques"] {
        let mut r = json_reglage(json!({}), json!({}));
        r["actions"][0].as_object_mut().unwrap().remove(k);
        assert!(servis_de(r).is_empty(), "action sans {k} : réglage refusé");
    }
}

#[test]
fn chaque_regle_refuse_le_reglage_en_entier() {
    let refuses_action = [
        json!({"type": "json_cle"}),
        json!({"base": "appdata_local"}),
        json!({"base": "localappdata"}),
        json!({"chemin": "../Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/../../Jeu.ini"}),
        json!({"chemin": "C:/Jeu.ini"}),
        json!({"chemin": "/Jeu Exemple/Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/"}),
        json!({"chemin": ""}),
        json!({"chemin": "Jeu Exemple\\Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/Jeu\r.ini"}),
        json!({"chemin": "Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/Jeu.txt"}),
        json!({"chemin": "Jeu Exemple/Saves/Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/save/Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/partie.ess/Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/Jeu.ini.sav"}),
        json!({"section": "Gen\neral"}),
        json!({"section": "[General]"}),
        json!({"section": 3}),
        json!({"cle": "sIn\ntro"}),
        json!({"cle": " sIntro"}),
        json!({"cle": "sIn=tro"}),
        json!({"cle": ""}),
        json!({"valeur": "0\r"}),
        json!({"valeur": " 0"}),
        json!({"valeur": 0}),
        json!({"separateur": ""}),
        json!({"separateur": "========="}),
        json!({"separateur": "=\n"}),
        json!({"separateur": "  "}),
        json!({"encodage": "latin1"}),
        json!({"encodage": "cp1252", "valeur": "é"}),
        json!({"encodage": "cp1252", "section": "Général"}),
        json!({"si_absent": "peut_etre"}),
        json!({"boutiques": "steam"}),
        json!({"boutiques": ["st eam"]}),
    ];
    for a in refuses_action {
        assert!(servis_de(json_reglage(json!({}), a.clone())).is_empty(), "action {a} : réglage refusé");
    }
    let refuses = [
        json!({"revision": "2"}),
        json!({"revision": 2.5}),
        json!({"revision": -1}),
        json!({"boutiques": "steam"}),
        json!({"source": "http://www.pcgamingwiki.com/wiki/X"}),
        json!({"source": {"nom": "pcgamingwiki", "url": "https://x"}}),
        json!({"conseille": "oui"}),
        json!({"effets_fr": "un effet"}),
        json!({"titre_fr": ""}),
        json!({"cle_reglage": ""}),
        json!({"cle_reglage": "a\nb"}),
        json!({"version_jeu_min": "récente"}),
        json!({"verifie_sur": 3}),
        json!({"actions": []}),
        json!({"actions": "x"}),
    ];
    for x in refuses {
        assert!(servis_de(json_reglage(x.clone(), json!({}))).is_empty(), "{x} : réglage refusé");
    }
    // Ce qui reste permis : utf-8 avec accents, encodage utf-8-bom, si_absent refuser, une base jeu à la racine.
    for a in [json!({"encodage": "utf-8", "valeur": "é"}), json!({"encodage": "utf-8-bom"}), json!({"si_absent": "refuser"}), json!({"base": "jeu", "chemin": "user.ini"}), json!({"section": null})] {
        assert_eq!(servis_de(json_reglage(json!({}), a.clone())).len(), 1, "{a} : permis");
    }
}

#[test]
fn au_plus_huit_et_un_doublon_est_laisse() {
    let mut l: Vec<Value> = (0..10).map(|i| json_reglage(json!({"cle_reglage": format!("r{i}")}), json!({}))).collect();
    l.insert(1, json_reglage(json!({"cle_reglage": "r0", "titre_fr": "Doublon"}), json!({})));
    let s = reglages_servis(&json!({ "reglages_conseilles": l }));
    assert_eq!(s.len(), REGLAGES_MAX);
    assert_eq!(s[0].titre_fr, "Passer l'intro");
    assert_eq!(s.iter().filter(|x| x.cle_reglage == "r0").count(), 1);
}

// --- 3. Argument seul écarté, mixte lu ---

#[test]
fn un_reglage_fait_seulement_d_arguments_est_ecarte_un_mixte_est_lu() {
    let seul = json_reglage(json!({"actions": [{"type": "argument_lancement", "argument": "-nomovies"}]}), json!({}));
    assert!(servis_de(seul).is_empty());
    let mut mixte = json_reglage(json!({}), json!({}));
    mixte["actions"].as_array_mut().unwrap().push(json!({"type": "argument_lancement", "argument": "-nomovies"}));
    let s = servis_de(mixte);
    assert_eq!(s.len(), 1);
    assert!(s[0].mixte());
    // Un argument hors règle 1.62 : tout le réglage est refusé.
    let mut douteux = json_reglage(json!({}), json!({}));
    douteux["actions"].as_array_mut().unwrap().push(json!({"type": "argument_lancement", "argument": "-a b"}));
    assert!(servis_de(douteux).is_empty());
    // Un mixte est montré « pas encore géré », jamais proposé.
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Jeu Exemple")).unwrap();
    let r = b.racines();
    assert_eq!(etats(&propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r))), vec![("jeu.intro", EtatReglage::PasEncoreGere)]);
}

// --- 4. Boutiques par action ---

#[test]
fn chaque_copie_ne_recoit_que_son_action() {
    let s = reglages_servis(&reel(SKYRIM));
    let epic = actions_de_la_copie(&s[0], Some("epic"));
    assert_eq!(epic.iter().map(|a| a.chemin.as_str()).collect::<Vec<_>>(), vec!["Skyrim Special Edition EPIC/Skyrim.ini"]);
    assert_eq!(actions_de_la_copie(&s[0], Some("steam"))[0].chemin, "Skyrim Special Edition/Skyrim.ini");
    // Une copie Firehouse (clé `firehouse`) : aucune action de Skyrim ne vaut pour elle.
    assert!(actions_de_la_copie(&s[0], None).is_empty());
    let b = Bac::nouveau();
    let r = b.racines();
    let p = propositions(&s, &Lecture::default(), &ctx(None, &r));
    assert!(p.iter().all(|x| x.etat == EtatReglage::PasPourTaCopie && x.motif.as_deref() == Some("Firehouse") && x.lignes.is_empty()));
    // Cyberpunk (`boutiques: []`) vaut pour toutes les copies, Firehouse comprise.
    let c = reglages_servis(&reel(CYBERPUNK));
    assert_eq!(actions_de_la_copie(&c[0], None).len(), 2);
    // xboxone = xbox, par action.
    let x = servis_de(json_reglage(json!({}), json!({"boutiques": ["xbox"]})));
    assert_eq!(actions_de_la_copie(&x[0], Some("xboxone")).len(), 1);
    assert!(actions_de_la_copie(&x[0], Some("steam")).is_empty());
}

#[test]
fn les_copies_qui_recoivent_des_reglages() {
    let d = Path::new("X:/Jeux/Skyrim");
    assert_eq!(copie_du_jeu(&jeu_pc(Some("epic"), d)), Ok(Some("epic".into())));
    assert_eq!(copie_du_jeu(&jeu_pc(None, d)), Ok(None));
    assert_eq!(copie_du_jeu(&jeu_pc(Some("amazon"), d)), Err("Amazon Games".into()));
    let mut emu = jeu_pc(None, d);
    emu.installation.as_mut().unwrap().fichier_du_jeu = Some("jeu.sfc".into());
    assert!(copie_du_jeu(&emu).unwrap_err().contains("émulateur"));
    let mut pas_installe = jeu_pc(None, d);
    pas_installe.installation = None;
    assert!(copie_du_jeu(&pas_installe).unwrap_err().contains("Installe"));
    // La garde en lecture : celle des mods (boutique : données de Frogtend du jeu ; Firehouse : dans le jeu).
    assert_eq!(garde_en_lecture(&jeu_pc(Some("steam"), d)), Some(d.join("mods")));
    assert_eq!(garde_en_lecture(&jeu_pc(None, d)), Some(crate::mods::dossier_mods(d)));
    assert_eq!(garde_en_lecture(&jeu_pc(Some("amazon"), d)), None);
}

// --- 5. Bornes de version ---

#[test]
fn les_bornes_de_version() {
    let s = servis_de(json_reglage(json!({"version_jeu_min": "1.6"}), json!({})));
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Jeu Exemple")).unwrap();
    let r = b.racines();
    let mut c = ctx(Some("steam"), &r);
    let p = propositions(&s, &Lecture::default(), &c);
    assert_eq!((p[0].etat, p[0].motif.as_deref()), (EtatReglage::PasPourTaVersion, Some("inconnue")));
    c.version = Some("1.5.97");
    assert_eq!(propositions(&s, &Lecture::default(), &c)[0].etat, EtatReglage::PasPourTaVersion);
    c.version = Some("1.6.1170");
    assert_eq!(propositions(&s, &Lecture::default(), &c)[0].etat, EtatReglage::AProposer);
}

// --- 6. cp1252 : octets conservés, UTF-8 invalide refusé ---

#[test]
fn cp1252_garde_les_octets_non_utf8_a_l_identique() {
    let a = &servis_de(json_reglage(json!({}), json!({"cle": "sIntroSequence", "valeur": "0"})))[0].actions[0];
    let avant: &[u8] = b"; R\xe9glages de l'\xe9t\xe9\r\n[General]\r\nsIntroSequence=1\r\nsNom=Caf\xe9\r\n";
    let c = calculer_pose(Some(avant), a).unwrap();
    assert_eq!(c.octets.as_deref(), Some(&b"; R\xe9glages de l'\xe9t\xe9\r\n[General]\r\nsIntroSequence=0\r\nsNom=Caf\xe9\r\n"[..]));
    assert_eq!(c.valeur_avant.as_deref(), Some("1"));
    // Jamais de BOM ajouté ; un en-tête non UTF-8 (`[Général]` en cp1252) compte comme une section : la clé de la section
    // suivante n'est jamais prise pour la nôtre.
    let deux: &[u8] = b"[General]\r\nbX=1\r\n[G\xe9n\xe9ral]\r\nsIntroSequence=5\r\n";
    let c = calculer_pose(Some(deux), a).unwrap();
    assert_eq!(c.octets.as_deref(), Some(&b"[General]\r\nbX=1\r\nsIntroSequence=0\r\n[G\xe9n\xe9ral]\r\nsIntroSequence=5\r\n"[..]));
    assert!(!c.octets.unwrap().starts_with(BOM));
    // En utf-8, un fichier qui n'est pas de l'UTF-8 valide est refusé (rien n'est touché).
    let u = &servis_de(json_reglage(json!({}), json!({"encodage": "utf-8", "cle": "sIntroSequence"})))[0].actions[0];
    assert!(matches!(calculer_pose(Some(avant), u), Err(Erreur::Refus(m)) if m.contains("encodage")));
    assert!(valeur_actuelle(Some(avant), u).is_err());
}

// --- 7. Séparateur tolérant (pose ET retrait) ---

#[test]
fn une_ligne_existante_est_retrouvee_avec_ou_sans_espaces_jamais_une_seconde_ligne() {
    let c = reglages_servis(&reel(CYBERPUNK));
    let a = &c[0].actions[0];
    for (avant, apres) in [
        (&b"[Developer/FeatureToggles]\r\nAntialiasing=true\r\n"[..], &b"[Developer/FeatureToggles]\r\nAntialiasing=false\r\n"[..]),
        (b"[Developer/FeatureToggles]\r\nantialiasing = true\r\n", b"[Developer/FeatureToggles]\r\nantialiasing = false\r\n"),
        (b"[developer/featuretoggles]\nAntialiasing\t=  true  \n", b"[developer/featuretoggles]\nAntialiasing\t=  false  \n"),
    ] {
        let p = calculer_pose(Some(avant), a).unwrap();
        assert_eq!(p.octets.as_deref(), Some(apres), "{}", String::from_utf8_lossy(avant));
        assert_eq!(p.valeur_avant.as_deref(), Some("true"));
        // Le retrait retrouve la même ligne et remet « true » (jamais une seconde ligne).
        let posee = ActionPosee { base: a.base.clone(), chemin: a.chemin.clone(), section: a.section.clone(), cle: a.cle.clone(), separateur: a.separateur.clone(), encodage: a.encodage, valeur_avant: Some("true".into()), valeur_posee: "false".into(), cree: false, section_ajoutee: false };
        match calculer_retrait(Some(apres), &posee) {
            IniRetrait::Ecrire(o) => assert_eq!(String::from_utf8_lossy(&o).matches("ntialiasing").count(), 1),
            x => panic!("{x:?}"),
        }
    }
    // Déjà la bonne valeur (casse de clé différente) : rien à écrire.
    assert_eq!(calculer_pose(Some(b"[Developer/FeatureToggles]\r\nANTIALIASING = false\r\n"), a).unwrap().octets, None);
    // Une clé en double (casse ignorée) : refusé.
    assert!(calculer_pose(Some(b"[Developer/FeatureToggles]\r\nAntialiasing=true\r\nantialiasing = false\r\n"), a).is_err());
    // Un commentaire n'est jamais la clé.
    let p = calculer_pose(Some(b"[Developer/FeatureToggles]\r\n;Antialiasing = true\r\n"), a).unwrap();
    assert_eq!(p.octets.as_deref(), Some(&b"[Developer/FeatureToggles]\r\n;Antialiasing = true\r\nAntialiasing = false\r\n"[..]));
}

// --- 8. Fichier absent créé, dossier absent jamais créé ---

#[test]
fn fichier_absent_cree_et_dossier_absent_jamais_cree() {
    let b = Bac::nouveau();
    let c = reglages_servis(&reel(CYBERPUNK));
    let r = b.racines();
    let dossier = b.jeu.join("engine/config/platform/pc");
    // Dossier absent : « lance le jeu une fois », et rien n'est créé.
    let p = propositions(&c, &Lecture::default(), &ctx(Some("gog"), &r));
    assert_eq!(etats(&p), vec![("user.antialiasing", EtatReglage::DossierAbsent)]);
    assert!(!dossier.exists(), "le dossier n'est jamais créé");
    assert!(poser_tout(&b, &c, Some("gog"), &["user.antialiasing"], "100").unwrap().posees == 0);
    assert!(!dossier.exists() && !fichier(&b.garde).exists(), "rien de proposable : rien n'est écrit");
    // Dossier présent, fichier absent : créé avec sa section et ses deux lignes.
    std::fs::create_dir_all(&dossier).unwrap();
    let p = propositions(&c, &Lecture::default(), &ctx(Some("gog"), &r));
    assert_eq!(p[0].etat, EtatReglage::AProposer);
    assert!(p[0].lignes.iter().all(|l| !l.fichier_present && l.dossier_present && l.actuelle.is_none() && l.fichier == "user.ini" && l.lieu == "dossier du jeu ▸ engine ▸ config ▸ platform ▸ pc"));
    let bilan = poser_tout(&b, &c, Some("gog"), &["user.antialiasing"], "100").unwrap();
    assert_eq!((bilan.posees, bilan.refusees, bilan.ecartees), (1, 0, 0));
    assert_eq!(std::fs::read(dossier.join("user.ini")).unwrap(), b"[Developer/FeatureToggles]\r\nAntialiasing = false\r\nScreenSpaceReflection = false\r\n");
    let lu = lire(&b.garde);
    assert!(lu.rangement.poses[0].actions.iter().all(|a| a.cree && a.section_ajoutee && a.valeur_avant.is_none()));
    assert_eq!(etats(&propositions(&c, &lu, &ctx(Some("gog"), &r))), vec![("user.antialiasing", EtatReglage::Posee)]);
    // `si_absent: refuser` : un fichier absent n'est pas créé.
    let a = &servis_de(json_reglage(json!({}), json!({"si_absent": "refuser"})))[0].actions[0];
    assert!(calculer_pose(None, a).is_err());
}

#[test]
fn les_lignes_disent_le_lieu_en_mots_jamais_un_chemin() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition EPIC")).unwrap();
    std::fs::write(b.my_games.join("Skyrim Special Edition EPIC/Skyrim.ini"), b"[General]\r\nsIntroSequence=1\r\n").unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    let r = b.racines();
    let p = propositions(&s, &Lecture::default(), &ctx(Some("epic"), &r));
    let l = &p[0].lignes[0];
    assert_eq!((l.fichier.as_str(), l.lieu.as_str(), l.actuelle.as_deref(), l.valeur.as_str(), l.documents), ("Skyrim.ini", "Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC", Some("1"), "0", true));
    let texte = serde_json::to_string(&p).unwrap();
    assert!(!texte.contains(":\\\\") && !texte.contains(&*b.my_games.to_string_lossy().replace('\\', "\\\\")), "jamais un chemin : {texte}");
}

// --- 9. Retrait ---

#[test]
fn le_retrait_ne_touche_pas_une_valeur_changee_et_retire_un_fichier_cree_vide() {
    let b = Bac::nouveau();
    let s = reglages_servis(&reel(SKYRIM));
    let ini = b.my_games.join("Skyrim Special Edition EPIC/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[Display]\r\nfGamma=1.0\r\n[General]\r\nsIntroSequence=1\r\n").unwrap();
    let r = b.racines();
    poser_tout(&b, &s, Some("epic"), &["skyrim.sintrosequence", "skyrim.balwaysactive"], "100").unwrap();
    assert_eq!(std::fs::read(&ini).unwrap(), b"[Display]\r\nfGamma=1.0\r\n[General]\r\nsIntroSequence=0\r\nbAlwaysActive=1\r\n");
    // Une copie de sécurité du fichier d'avant est gardée.
    let copies: Vec<_> = std::fs::read_dir(b.garde.join(DOSSIER).join("copies")).unwrap().flatten().collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(std::fs::read(copies[0].path()).unwrap(), b"[Display]\r\nfGamma=1.0\r\n[General]\r\nsIntroSequence=1\r\n");
    // La personne change bAlwaysActive elle-même : le retrait n'y touche pas (« changé depuis »).
    std::fs::write(&ini, b"[Display]\r\nfGamma=1.0\r\n[General]\r\nsIntroSequence=0\r\nbAlwaysActive=0\r\n").unwrap();
    let p = propositions(&s, &lire(&b.garde), &ctx(Some("epic"), &r));
    assert_eq!(etats(&p), vec![("skyrim.sintrosequence", EtatReglage::Posee), ("skyrim.balwaysactive", EtatReglage::ChangeDepuis)]);
    let bilan = retirer(&b.garde, &r, "skyrim.balwaysactive", "200").unwrap();
    assert_eq!((bilan.remises, bilan.laissees), (0, 1));
    assert_eq!(std::fs::read(&ini).unwrap(), b"[Display]\r\nfGamma=1.0\r\n[General]\r\nsIntroSequence=0\r\nbAlwaysActive=0\r\n");
    let bilan = retirer(&b.garde, &r, "skyrim.sintrosequence", "200").unwrap();
    assert_eq!((bilan.remises, bilan.laissees), (1, 0));
    assert_eq!(std::fs::read(&ini).unwrap(), b"[Display]\r\nfGamma=1.0\r\n[General]\r\nsIntroSequence=1\r\nbAlwaysActive=0\r\n");
    assert!(retirer(&b.garde, &r, "skyrim.sintrosequence", "300").is_err(), "plus posé");
    // Remis comme avant : noté refusé à sa révision (reproposé décoché, jamais d'office).
    let p = propositions(&s, &lire(&b.garde), &ctx(Some("epic"), &r));
    assert_eq!(etats(&p), vec![("skyrim.sintrosequence", EtatReglage::Refusee), ("skyrim.balwaysactive", EtatReglage::Refusee)]);
    // Un fichier CRÉÉ par Frogtend et resté vide est retiré.
    let c = reglages_servis(&reel(CYBERPUNK));
    std::fs::create_dir_all(b.jeu.join("engine/config/platform/pc")).unwrap();
    poser_tout(&b, &c, Some("epic"), &["user.antialiasing"], "400").unwrap();
    let user = b.jeu.join("engine/config/platform/pc/user.ini");
    assert!(user.is_file());
    assert_eq!(retirer(&b.garde, &r, "user.antialiasing", "500").unwrap().remises, 2);
    assert!(!user.exists(), "créé par Frogtend, resté vide : retiré");
    assert!(b.jeu.join("engine/config/platform/pc").is_dir(), "le dossier n'est jamais retiré");
}

#[test]
fn le_retrait_est_refuse_si_documents_a_change_de_place() {
    let b = Bac::nouveau();
    let s = reglages_servis(&reel(SKYRIM));
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition")).unwrap();
    poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    let ailleurs = b.jeu.parent().unwrap().join("OneDrive").join("My Games");
    std::fs::create_dir_all(&ailleurs).unwrap();
    let r2 = Racines { documents_my_games: Some(ailleurs), ..b.racines() };
    assert!(matches!(retirer(&b.garde, &r2, "skyrim.sintrosequence", "200"), Err(Erreur::Refus(m)) if m.contains("changé de place")));
    assert_eq!(lire(&b.garde).rangement.poses.len(), 1, "rien n'est touché");
}

#[test]
fn un_fichier_en_lecture_seule_n_est_jamais_touche() {
    let b = Bac::nouveau();
    let s = reglages_servis(&reel(SKYRIM));
    let ini = b.my_games.join("Skyrim Special Edition/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[General]\r\nsIntroSequence=1\r\n").unwrap();
    let mut perm = std::fs::metadata(&ini).unwrap().permissions();
    perm.set_readonly(true);
    std::fs::set_permissions(&ini, perm).unwrap();
    let r = b.racines();
    let p = propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r));
    // Montré AVANT tout geste : l'état « impossible » (jamais coché), le motif sans « Rien n'est changé ».
    assert_eq!(p[0].etat, EtatReglage::Impossible);
    let motif = p[0].motif.clone().unwrap();
    assert!(motif.contains("lecture seule") && !motif.contains("Rien n'est changé"), "{motif}");
    let e = poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    assert_eq!((e.posees, e.ecartees), (0, 1));
    assert_eq!(std::fs::read(&ini).unwrap(), b"[General]\r\nsIntroSequence=1\r\n");
    assert!(std::fs::metadata(&ini).unwrap().permissions().readonly(), "l'attribut n'est jamais retiré");
    assert!(!fichier(&b.garde).exists());
    // Nettoyage du test seulement (dossier temporaire).
    let mut perm = std::fs::metadata(&ini).unwrap().permissions();
    perm.set_readonly(false);
    std::fs::set_permissions(&ini, perm).unwrap();
}

// --- 10. Conflit avec un mod, dans les deux sens ---

fn manifeste_avec_cle(b: &Bac, valeur: &str) {
    let m = crate::mods::Manifeste {
        cle: "0123456789abcdef".into(),
        mod_nom: "Un mod".into(),
        etat: "installe".into(),
        ini: vec![crate::mods_outils::IniPosee {
            racine: "documents_my_games".into(),
            chemin: "Skyrim Special Edition/Skyrim.ini".into(),
            cle: "sIntroSequence".into(),
            separateur: "=".into(),
            valeur_avant: Some("1".into()),
            valeur_posee: valeur.into(),
            section: Some("General".into()),
            ..Default::default()
        }],
        ..Default::default()
    };
    std::fs::write(b.garde.join("0123456789abcdef.json"), serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(crate::mods::installes_dans(&b.garde).len(), 1, "manifeste de test lisible");
}

#[test]
fn un_reglage_refuse_une_cle_tenue_par_un_mod_avec_une_autre_valeur() {
    let b = Bac::nouveau();
    let s = reglages_servis(&reel(SKYRIM));
    let ini = b.my_games.join("Skyrim Special Edition/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[General]\r\nsIntroSequence=7\r\n").unwrap();
    manifeste_avec_cle(&b, "7");
    let r = b.racines();
    let mods = cles_des_mods(&b.garde);
    let c = Contexte { mods: &mods, ..ctx(Some("steam"), &r) };
    let p = propositions(&s, &Lecture::default(), &c);
    assert_eq!((p[0].etat, p[0].motif.as_deref()), (EtatReglage::Impossible, Some(MOTIF_CONFLIT_MOD)), "connu AVANT la pose");
    assert_eq!(p[1].etat, EtatReglage::AProposer, "l'autre réglage reste proposable");
    // Même si l'écran ne le savait pas (états calculés sans les mods), la pose l'écarte seul et pose l'autre.
    let bilan = poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence", "skyrim.balwaysactive"], "100").unwrap();
    assert_eq!((bilan.posees, bilan.impossibles), (1, 1));
    assert_eq!(std::fs::read(&ini).unwrap(), b"[General]\r\nsIntroSequence=7\r\nbAlwaysActive=1\r\n");
    assert_eq!(lire(&b.garde).rangement.poses.iter().map(|x| x.cle_reglage.as_str()).collect::<Vec<_>>(), vec!["skyrim.balwaysactive"]);
    retirer(&b.garde, &r, "skyrim.balwaysactive", "101").unwrap();
    std::fs::remove_dir_all(b.garde.join(DOSSIER)).unwrap();
    // La même valeur : permis (le fichier l'a déjà).
    manifeste_avec_cle(&b, "0");
    std::fs::write(&ini, b"[General]\r\nsIntroSequence=0\r\n").unwrap();
    assert_eq!(propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r))[0].etat, EtatReglage::DejaAinsi);
}

#[test]
fn un_mod_refuse_une_cle_tenue_par_un_reglage_avec_une_autre_valeur() {
    let b = Bac::nouveau();
    let s = reglages_servis(&reel(SKYRIM));
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition")).unwrap();
    poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    let r = b.racines();
    let cible = |valeur: &str| crate::mods::IniCible {
        racine: "documents_my_games".into(),
        chemin: "Skyrim Special Edition/Skyrim.ini".into(),
        ic: crate::mods_outils::IniCle::depuis(&json!({"racine": "documents_my_games", "chemin": "Skyrim Special Edition/Skyrim.ini", "section": "General",
            "cle": "SINTROSEQUENCE", "valeur": valeur, "separateur": "=", "encodage": "utf-8", "si_absent": "creer"}))
        .unwrap(),
    };
    let e = crate::mods::verifier_ini_a_blanc(&r, &b.garde, &[cible("5")]);
    assert!(matches!(&e, Err(Erreur::Refus(m)) if m.contains("réglage conseillé")), "{e:?}");
    assert!(crate::mods::verifier_ini_a_blanc(&r, &b.garde, &[cible("0")]).is_ok(), "la même valeur va ensemble");
}

// --- 11. Révisions ---

#[test]
fn une_revision_plus_haute_est_reproposee_le_non_tient_a_revision_egale() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition")).unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    let r = b.racines();
    // Le conseillé coché, l'autre décoché : noté « laissé de côté » à sa révision (2).
    let bilan = poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    assert_eq!((bilan.posees, bilan.refusees), (1, 1));
    assert_eq!(lire(&b.garde).rangement.refus, vec![RefusReglage { cle_reglage: "skyrim.balwaysactive".into(), revision: 2, date: "100".into() }]);
    assert_eq!(propositions(&s, &lire(&b.garde), &ctx(Some("steam"), &r))[1].etat, EtatReglage::Refusee);
    // Révision plus haute : reproposé.
    let mut v = reel(SKYRIM);
    v["reglages_conseilles"][1]["revision"] = json!(3);
    let s3 = reglages_servis(&v);
    assert_eq!(propositions(&s3, &lire(&b.garde), &ctx(Some("steam"), &r))[1].etat, EtatReglage::AProposer);
    // Repris ensuite (coché) : le « non » est levé.
    poser_tout(&b, &s3, Some("steam"), &["skyrim.balwaysactive"], "200").unwrap();
    assert!(lire(&b.garde).rangement.refus.is_empty());
}

// --- 12. Test croisé des noms d'états avec l'interface ---

/// Le corps d'un type TS de `api.ts` (`export interface Nom { … }`).
fn type_ts<'a>(api: &'a str, nom: &str) -> &'a str {
    let debut = api.find(&format!("export interface {nom} {{")).unwrap_or_else(|| panic!("type {nom} de l'interface"));
    let reste = &api[debut..];
    &reste[..reste.find("\n}").expect("fin du type")]
}

/// Les champs d'un objet sérialisé sont-ils tous nommés dans ce type TS (`nom:` ou `nom?:`), et rien de plus ?
fn champs_croises(v: &Value, corps: &str, nom: &str) {
    let rust: std::collections::BTreeSet<String> = v.as_object().unwrap().keys().cloned().collect();
    let ts: std::collections::BTreeSet<String> = corps
        .lines()
        .skip(1)
        .filter_map(|l| {
            let l = l.trim();
            if l.starts_with("//") || l.starts_with('*') || l.starts_with("/*") {
                return None;
            }
            let k = l.split([':', '?']).next()?.trim();
            (!k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| k.to_string())
        })
        .collect();
    assert_eq!(rust, ts, "champs de {nom} : Rust et api.ts divergent");
}

/// Leçon 0.275.1 : chaque côté avait ses fixtures et les noms divergeaient. Les noms envoyés doivent être EXACTEMENT
/// ceux du type `EtatReglage` de l'interface (src/lib/api.ts), relu ici ; `EtatReglage::nom` est un match exhaustif (un
/// état ajouté sans nom ne compile pas) ; les NOMS DE CHAMPS des réglages, lignes et bilans sont croisés aussi.
#[test]
fn les_etats_envoyes_sont_ceux_de_l_interface() {
    let api = include_str!("../../../src/lib/api.ts");
    let ligne = api.lines().find(|l| l.starts_with("export type EtatReglage =")).expect("type EtatReglage de l'interface");
    let attendus: Vec<&str> = ligne.split('\'').skip(1).step_by(2).collect();
    let envoyes: Vec<String> = EtatReglage::TOUS.iter().map(|e| serde_json::to_value(e).unwrap().as_str().unwrap().to_string()).collect();
    assert_eq!(envoyes, attendus);
    assert!(EtatReglage::TOUS.iter().all(|e| serde_json::to_value(e).unwrap() == e.nom()), "serde et nom() disent la même chose");
    assert_eq!(envoyes[0], "a_proposer");
    // Les champs.
    let l = DetailLigne { fichier: "a".into(), lieu: "b".into(), section: None, cle: "c".into(), valeur: "d".into(), actuelle: None, fichier_present: false, dossier_present: false, documents: false, probleme: None };
    let p = PropositionReglage {
        cle_reglage: "k".into(),
        titre_fr: "t".into(),
        pourquoi_fr: "p".into(),
        effets_fr: vec![],
        conseille: true,
        verifie_sur: None,
        source_nom: None,
        revision: 1,
        etat: EtatReglage::AProposer,
        motif: None,
        lignes: vec![l.clone()],
        posee_le: None,
        auteur: None,
        de_moi: false,
        plus_servi: false,
        mise_a_jour: false,
    };
    champs_croises(&serde_json::to_value(&l).unwrap(), type_ts(api, "LigneReglage"), "LigneReglage");
    champs_croises(&serde_json::to_value(&p).unwrap(), type_ts(api, "PropositionReglage"), "PropositionReglage");
    champs_croises(&serde_json::to_value(Bilan::default()).unwrap(), type_ts(api, "BilanReglages"), "BilanReglages");
    champs_croises(&serde_json::to_value(Reglages::default()).unwrap(), type_ts(api, "ReglagesConseilles"), "ReglagesConseilles");
}

// --- 13. La pose ne fait que ce que le /triche RELU propose ---

#[test]
fn la_pose_ne_touche_jamais_a_ce_qui_n_est_plus_propose() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition")).unwrap();
    let r = b.racines();
    // L'écran avait montré les deux ; le /triche relu n'en sert plus qu'un : l'autre est écarté, jamais posé.
    let mut v = reel(SKYRIM);
    v["reglages_conseilles"].as_array_mut().unwrap().remove(1);
    let relu = reglages_servis(&v);
    let p = propositions(&relu, &lire(&b.garde), &ctx(Some("steam"), &r));
    let proposees = vec![("skyrim.sintrosequence".to_string(), 2), ("skyrim.balwaysactive".to_string(), 2)];
    let choisies = vec!["skyrim.sintrosequence".to_string(), "skyrim.balwaysactive".to_string()];
    let bilan = poser(&b.garde, &r, &relu, &p, Some("steam"), &DemandePose { source: "firehouse:1", proposees: &proposees, choisies: &choisies, auteur: "seb", date: "1" }).unwrap();
    assert_eq!((bilan.posees, bilan.ecartees), (1, 1));
    assert_eq!(std::fs::read(b.my_games.join("Skyrim Special Edition/Skyrim.ini")).unwrap(), b"[General]\r\nsIntroSequence=0\r\n");
    // Déjà posé : jamais reposé (état `posee`, pas touchable).
    let p = propositions(&relu, &lire(&b.garde), &ctx(Some("steam"), &r));
    let bilan = poser(&b.garde, &r, &relu, &p, Some("steam"), &DemandePose { source: "firehouse:1", proposees: &proposees, choisies: &choisies, auteur: "seb", date: "2" }).unwrap();
    assert_eq!((bilan.posees, bilan.ecartees), (0, 2));
    // Une demande douteuse : refusée sans rien écrire.
    let trop: Vec<(String, u64)> = (0..=PROPOSEES_MAX).map(|i| (format!("r{i}"), 1)).collect();
    assert!(poser(&b.garde, &r, &relu, &p, Some("steam"), &DemandePose { source: "s", proposees: &trop, choisies: &[], auteur: "seb", date: "3" }).is_err());
    assert!(poser(&b.garde, &r, &relu, &p, Some("steam"), &DemandePose { source: "s", proposees: &[], choisies: &choisies, auteur: "seb", date: "3" }).is_err());
    let double = vec![("skyrim.sintrosequence".to_string(), 2), ("skyrim.sintrosequence".to_string(), 2)];
    assert!(poser(&b.garde, &r, &relu, &p, Some("steam"), &DemandePose { source: "s", proposees: &double, choisies: &[], auteur: "seb", date: "3" }).is_err(), "un doublon");
}

#[test]
fn un_rangement_abime_ne_change_rien_et_reste_tel_quel() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition")).unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    std::fs::create_dir_all(b.garde.join(DOSSIER)).unwrap();
    std::fs::write(fichier(&b.garde), b"pas du json").unwrap();
    let r = b.racines();
    let lu = lire(&b.garde);
    assert!(lu.abime);
    let e = poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "1");
    assert!(matches!(&e, Err(Erreur::Refus(m)) if m.contains("abîmé")), "{e:?}");
    assert_eq!(std::fs::read(fichier(&b.garde)).unwrap(), b"pas du json", "le fichier abîmé est gardé tel quel");
    assert!(!b.my_games.join("Skyrim Special Edition/Skyrim.ini").exists());
    assert!(reglages_du_jeu(Some(&reel(SKYRIM)), Some(&b.garde), &ctx(Some("steam"), &r)).abime);
}

// --- 14. Journal : des nombres seulement ---

#[test]
fn le_journal_ne_dit_que_des_nombres() {
    let b = Bilan { posees: 1, refusees: 1, ecartees: 0, remises: 2, laissees: 1, changees: 1, impossibles: 0, gardees_mod: 1 };
    let p = journal_pose(110, &b);
    let r = journal_retrait(110, &b);
    assert_eq!(p, "jeu 110 : réglages conseillés de Firehouse, 1 posé(s), 1 laissé(s) de côté, 0 écarté(s), 1 changé(s) depuis l'accord, 0 impossible(s)");
    assert_eq!(r, "jeu 110 : réglage conseillé remis comme avant (2 ligne(s) remise(s), 1 laissée(s), 1 gardée(s) pour un mod)");
    for t in [p, r] {
        assert!(!t.contains('\\') && !t.contains('/') && !t.contains('=') && !t.contains("ini") && !t.contains("skyrim"), "{t}");
    }
}

// --- Anti-triche, phrase de l'accord ---

#[test]
fn l_anti_triche_connu_de_triche_est_dit() {
    assert_eq!(anti_triche_de(&reel(SKYRIM)), None);
    assert_eq!(anti_triche_de(&json!({"en_ligne": {"anticheat": "false", "anticheats": []}})), None);
    let t = anti_triche_de(&json!({"en_ligne": {"anticheat": "BattlEye", "anticheats": ["battleye", "Easy Anti-Cheat"]}})).unwrap();
    assert!(t.contains("BattlEye, Easy Anti-Cheat") && t.starts_with('⚠'), "{t}");
}

#[test]
fn deja_ainsi_sans_frogtend_et_les_lignes_de_la_copie() {
    let b = Bac::nouveau();
    let ini = b.my_games.join("Skyrim Special Edition GOG/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[General]\r\nsintrosequence = 0\r\n").unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    let r = b.racines();
    let p = propositions(&s, &Lecture::default(), &ctx(Some("gog"), &r));
    assert_eq!(etats(&p), vec![("skyrim.sintrosequence", EtatReglage::DejaAinsi), ("skyrim.balwaysactive", EtatReglage::AProposer)]);
    assert_eq!(p[0].lignes.len(), 1, "seulement la ligne de la copie GOG");
}

// --- 15. Relecture du 22/12 : contenu de ligne strict (sécurité I4), lecteur ---

#[test]
fn le_contenu_d_une_ligne_est_strict() {
    let refuses_action = [
        // Flux NTFS, nom réservé, nom court 8.3, caractères de format Unicode dans le chemin.
        json!({"chemin": "Jeu Exemple/Jeu.ini:flux.ini"}),
        json!({"chemin": "Jeu Exemple/CON.ini"}),
        json!({"chemin": "Jeu Exemple/con.ini"}),
        json!({"chemin": "JEUEXE~1/Jeu.ini"}),
        json!({"chemin": "Jeu Exemple/JEU~1.INI"}),
        json!({"chemin": "Jeu Exemple/Jeu\u{202E}ini.cfg"}),
        json!({"chemin": "Jeu\u{200B}Exemple/Jeu.ini"}),
        // Unicode trompeur ou caractère de contrôle dans la section, la clé, la valeur.
        json!({"section": "Gene\u{202E}ral"}),
        json!({"section": "General\u{FEFF}"}),
        json!({"encodage": "utf-8", "cle": "sIntro\u{200B}"}),
        json!({"encodage": "utf-8", "valeur": "0\u{2066}"}),
        json!({"valeur": "0\t1"}),
        json!({"cle": "s\u{7}Intro"}),
        // Clé avec un blanc, séparateur douteux.
        json!({"cle": "s Intro"}),
        json!({"cle": "sIntro:x", "separateur": "="}),
        json!({"separateur": "=="}),
        json!({"separateur": "=:"}),
        json!({"separateur": " = = "}),
        json!({"separateur": "->"}),
        json!({"separateur": ";"}),
        // Une valeur qui ressemble à un chemin ou à une adresse.
        json!({"valeur": "C:\\Jeux"}),
        json!({"valeur": "D:"}),
        json!({"valeur": "\\\\serveur\\partage"}),
        json!({"valeur": "..\\x"}),
        json!({"valeur": "https://exemple.org"}),
        json!({"valeur": "file://x"}),
    ];
    for a in refuses_action {
        assert!(servis_de(json_reglage(json!({}), a.clone())).is_empty(), "action {a} : réglage refusé");
    }
    // Ce qui reste permis (données réelles : « = », « = » avec espaces, 0/1/false ; « : » d'un seul tenant).
    for a in [json!({"separateur": " = "}), json!({"separateur": ":"}), json!({"separateur": "\t=\t"}), json!({"valeur": "false"}), json!({"valeur": "1.5"}), json!({"valeur": ""}), json!({"valeur": "a/b"})] {
        assert_eq!(servis_de(json_reglage(json!({}), a.clone())).len(), 1, "{a} : permis");
    }
    // Le lecteur : pourquoi et source obligatoires, au plus trois effets (refusé au-delà, jamais coupé).
    for x in [json!({"pourquoi_fr": null}), json!({"source": null}), json!({"effets_fr": ["a", "b", "c", "d"]}), json!({"cle_reglage": "a\u{202E}b"})] {
        assert!(servis_de(json_reglage(x.clone(), json!({}))).is_empty(), "{x} : réglage refusé");
    }
    assert_eq!(servis_de(json_reglage(json!({"effets_fr": ["a", "b", "c"]}), json!({})))[0].effets_fr.len(), 3);
}

// --- 16. Un réglage posé est TOUJOURS listé, et retirable ---

#[test]
fn un_reglage_pose_puis_plus_servi_reste_liste_et_retirable() {
    let b = Bac::nouveau();
    let ini = b.my_games.join("Skyrim Special Edition/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[General]\r\nsIntroSequence=1\r\n").unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    let r = b.racines();
    poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    // Firehouse ne le sert plus (`/triche` vide) : listé depuis le rangement, avec son titre, « plus servi ».
    let x = reglages_du_jeu(Some(&json!({"reglages_conseilles": []})), Some(&b.garde), &ctx(Some("steam"), &r));
    assert!(!x.injoignable);
    assert_eq!(etats(&x.propositions), vec![("skyrim.sintrosequence", EtatReglage::Posee)]);
    let p = &x.propositions[0];
    assert!(p.plus_servi && p.de_moi, "{p:?}");
    assert_eq!(p.titre_fr, s[0].titre_fr);
    assert_eq!(p.lignes[0].actuelle.as_deref(), Some("0"));
    // Firehouse injoignable : même chose, avec `injoignable`.
    let x = reglages_du_jeu(None, Some(&b.garde), &ctx(Some("steam"), &r));
    assert!(x.injoignable && x.anti_triche.is_none());
    assert_eq!(etats(&x.propositions), vec![("skyrim.sintrosequence", EtatReglage::Posee)]);
    // Et il se remet comme avant sans Firehouse.
    assert_eq!(retirer(&b.garde, &r, "skyrim.sintrosequence", "200").unwrap().remises, 1);
    assert_eq!(std::fs::read(&ini).unwrap(), b"[General]\r\nsIntroSequence=1\r\n");
    assert!(reglages_du_jeu(None, Some(&b.garde), &ctx(Some("steam"), &r)).propositions.is_empty());
}

#[test]
fn une_revision_plus_haute_d_un_reglage_pose_est_signalee() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Skyrim Special Edition")).unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    let r = b.racines();
    poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    assert!(!propositions(&s, &lire(&b.garde), &ctx(Some("steam"), &r))[0].mise_a_jour);
    let mut v = reel(SKYRIM);
    v["reglages_conseilles"][0]["revision"] = json!(3);
    let p = &propositions(&reglages_servis(&v), &lire(&b.garde), &ctx(Some("steam"), &r))[0];
    assert!(p.mise_a_jour && !p.plus_servi && p.etat == EtatReglage::Posee, "{p:?}");
}

// --- 17. Le oui porte sur le contenu (la révision montrée) ---

#[test]
fn une_revision_changee_entre_l_accord_et_la_pose_est_ecartee() {
    let b = Bac::nouveau();
    let ini = b.my_games.join("Skyrim Special Edition/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    let r = b.racines();
    // L'écran a montré la révision 2 ; le `/triche` relu sert la révision 3 (contenu changé).
    let mut v = reel(SKYRIM);
    v["reglages_conseilles"][0]["revision"] = json!(3);
    v["reglages_conseilles"][0]["actions"][1]["valeur"] = json!("5");
    let relu = reglages_servis(&v);
    let p = propositions(&relu, &lire(&b.garde), &ctx(Some("steam"), &r));
    let proposees = vec![("skyrim.sintrosequence".to_string(), 2), ("skyrim.balwaysactive".to_string(), 2)];
    let choisies = vec!["skyrim.sintrosequence".to_string()];
    let bilan = poser(&b.garde, &r, &relu, &p, Some("steam"), &DemandePose { source: "firehouse:1", proposees: &proposees, choisies: &choisies, auteur: "seb", date: "1" }).unwrap();
    assert_eq!((bilan.posees, bilan.changees, bilan.ecartees, bilan.refusees), (0, 1, 0, 1));
    assert!(!ini.exists(), "rien n'est écrit dans le jeu");
    // Le changé n'est pas noté « laissé de côté » (la personne ne l'a pas vu) ; le décoché l'est.
    assert_eq!(lire(&b.garde).rangement.refus.iter().map(|x| x.cle_reglage.as_str()).collect::<Vec<_>>(), vec!["skyrim.balwaysactive"]);
}

// --- 18. Un réglage à problème n'empêche jamais les autres ---

#[test]
fn un_reglage_a_probleme_n_est_jamais_propose_et_ne_bloque_pas_les_autres() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Jeu Exemple")).unwrap();
    let a = json_reglage(json!({"cle_reglage": "a"}), json!({"chemin": "Jeu Exemple/A.ini", "cle": "x", "valeur": "1"}));
    let ok = json_reglage(json!({"cle_reglage": "ok"}), json!({"chemin": "Jeu Exemple/B.ini", "cle": "y", "valeur": "1"}));
    let r = b.racines();
    let lister = |x: Vec<Value>| reglages_servis(&json!({ "reglages_conseilles": x }));
    // Valeur actuelle qui n'est pas de l'UTF-8 (cp1252 « é ») : impossible (connu avant le geste).
    std::fs::write(b.my_games.join("Jeu Exemple/A.ini"), b"[General]\r\nx=caf\xe9\r\n").unwrap();
    let s = lister(vec![a.clone(), ok.clone()]);
    let p = propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r));
    assert_eq!(etats(&p), vec![("a", EtatReglage::Impossible), ("ok", EtatReglage::AProposer)]);
    assert!(p[0].motif.as_deref().is_some_and(|m| m.contains("valeur") && !m.contains("Rien n'est changé")));
    // Section en double, ligne en double : impossible aussi.
    for contenu in [&b"[General]\r\nx=0\r\n[general]\r\nz=1\r\n"[..], b"[General]\r\nx=0\r\nX = 2\r\n"] {
        std::fs::write(b.my_games.join("Jeu Exemple/A.ini"), contenu).unwrap();
        assert_eq!(propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r))[0].etat, EtatReglage::Impossible);
    }
    // Les deux cochés : le bon est posé, l'impossible écarté seul.
    let bilan = poser_tout(&b, &s, Some("steam"), &["a", "ok"], "100").unwrap();
    assert_eq!((bilan.posees, bilan.ecartees), (1, 1));
    assert_eq!(std::fs::read(b.my_games.join("Jeu Exemple/B.ini")).unwrap(), b"[General]\r\ny=1\r\n");
    assert_eq!(std::fs::read(b.my_games.join("Jeu Exemple/A.ini")).unwrap(), b"[General]\r\nx=0\r\nX = 2\r\n");
}

#[test]
fn deux_reglages_sur_la_meme_ligne_avec_deux_valeurs() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Jeu Exemple")).unwrap();
    let un = json_reglage(json!({"cle_reglage": "un"}), json!({"valeur": "1"}));
    let deux = json_reglage(json!({"cle_reglage": "deux"}), json!({"valeur": "2", "cle": "SINTRO"}));
    let s = reglages_servis(&json!({ "reglages_conseilles": [un, deux] }));
    let r = b.racines();
    let p = propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r));
    assert_eq!(etats(&p), vec![("un", EtatReglage::AProposer), ("deux", EtatReglage::Impossible)]);
    assert_eq!(p[1].motif.as_deref(), Some(MOTIF_CONFLIT_REGLAGE));
    // Le premier posé : le second reste impossible (la ligne est tenue par un réglage posé).
    poser_tout(&b, &s, Some("steam"), &["un"], "100").unwrap();
    let s2 = reglages_servis(&json!({ "reglages_conseilles": [json_reglage(json!({"cle_reglage": "deux"}), json!({"valeur": "2"}))] }));
    let p = propositions(&s2, &lire(&b.garde), &ctx(Some("steam"), &r));
    assert_eq!(p[0].etat, EtatReglage::Impossible);
    // Même si l'écran ne le savait pas : la pose de deux cochés contradictoires n'en pose qu'un.
    let b2 = Bac::nouveau();
    std::fs::create_dir_all(b2.my_games.join("Jeu Exemple")).unwrap();
    let r2 = b2.racines();
    let mut p = propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r2));
    p[1].etat = EtatReglage::AProposer;
    let proposees = vec![("un".to_string(), 1), ("deux".to_string(), 1)];
    let choisies = vec!["un".to_string(), "deux".to_string()];
    let bilan = poser(&b2.garde, &r2, &s, &p, Some("steam"), &DemandePose { source: "s", proposees: &proposees, choisies: &choisies, auteur: "seb", date: "1" }).unwrap();
    assert_eq!((bilan.posees, bilan.impossibles), (1, 1));
    assert_eq!(std::fs::read(b2.my_games.join("Jeu Exemple/Jeu.ini")).unwrap(), b"[General]\r\nsIntro=1\r\n");
}

#[test]
fn si_absent_refuser_avec_un_fichier_absent_attend_le_premier_lancement() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.my_games.join("Jeu Exemple")).unwrap();
    let s = servis_de(json_reglage(json!({}), json!({"si_absent": "refuser"})));
    let r = b.racines();
    assert_eq!(propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r))[0].etat, EtatReglage::DossierAbsent);
    std::fs::write(b.my_games.join("Jeu Exemple/Jeu.ini"), b"[General]\r\n").unwrap();
    assert_eq!(propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r))[0].etat, EtatReglage::AProposer);
}

#[test]
fn des_racines_introuvables_ou_en_jonction_disent_le_vrai_motif() {
    let b = Bac::nouveau();
    let s = servis_de(json_reglage(json!({}), json!({})));
    let r = Racines { documents_my_games: None, ..b.racines() };
    let p = propositions(&s, &Lecture::default(), &ctx(Some("steam"), &r));
    assert_eq!((p[0].etat, p[0].motif.as_deref()), (EtatReglage::Impossible, Some(MOTIF_DOCUMENTS)));
}

// --- 19. Sans section : seulement le haut du fichier ; en-tête suivi d'un commentaire ---

#[test]
fn une_cle_sans_section_ne_prend_jamais_celle_d_une_section() {
    let a = &servis_de(json_reglage(json!({}), json!({"section": null, "cle": "bX", "valeur": "1"})))[0].actions[0];
    // La clé existe seulement dans une section : jamais prise ; la ligne va en haut, avant le premier en-tête.
    let o: &[u8] = b"; haut\r\n\r\n[General]\r\nbX=0\r\n";
    assert_eq!(valeur_actuelle(Some(o), a).unwrap(), None);
    let c = calculer_pose(Some(o), a).unwrap();
    assert_eq!(c.octets.as_deref(), Some(&b"; haut\r\nbX=1\r\n\r\n[General]\r\nbX=0\r\n"[..]));
    let posee = ActionPosee { base: a.base.clone(), chemin: a.chemin.clone(), section: None, cle: "bX".into(), separateur: "=".into(), encodage: a.encodage, valeur_avant: None, valeur_posee: "1".into(), cree: false, section_ajoutee: false };
    assert_eq!(calculer_retrait(c.octets.as_deref(), &posee), IniRetrait::Ecrire(o.to_vec()));
    // Un fichier qui commence par un en-tête : la ligne est insérée tout en haut (après le BOM).
    let bom: &[u8] = b"\xef\xbb\xbf[General]\nbX=0\n";
    assert_eq!(calculer_pose(Some(bom), a).unwrap().octets.as_deref(), Some(&b"\xef\xbb\xbfbX=1\n[General]\nbX=0\n"[..]));
    // Présente en haut : remplacée là, la section intacte.
    let haut: &[u8] = b"bX=0\r\n[General]\r\nbX=0\r\n";
    assert_eq!(calculer_pose(Some(haut), a).unwrap().octets.as_deref(), Some(&b"bX=1\r\n[General]\r\nbX=0\r\n"[..]));
    // Sans aucun en-tête : comme avant (à la suite).
    assert_eq!(calculer_pose(Some(b"bY=2\r\n"), a).unwrap().octets.as_deref(), Some(&b"bY=2\r\nbX=1\r\n"[..]));
}

#[test]
fn un_en_tete_suivi_d_un_commentaire_est_un_en_tete() {
    let a = &servis_de(json_reglage(json!({}), json!({"cle": "sIntro", "valeur": "0"})))[0].actions[0];
    let o: &[u8] = b"[General] ; les reglages\r\nsIntro=1\r\n[Autre]\t# x\r\nsIntro=5\r\n";
    assert_eq!(valeur_actuelle(Some(o), a).unwrap().as_deref(), Some("1"));
    assert_eq!(calculer_pose(Some(o), a).unwrap().octets.as_deref(), Some(&b"[General] ; les reglages\r\nsIntro=0\r\n[Autre]\t# x\r\nsIntro=5\r\n"[..]));
    // Un texte après le crochet qui n'est pas un commentaire : pas un en-tête.
    let l = crate::mods_outils::lignes(b"[General] x\n");
    assert!(entete(b"[General] x\n", &l[0]).is_none());
}

// --- 20. Le fichier des réglages posés est revérifié à chaque lecture ---

/// Écrit un `etat.json` piégé (comme une archive pourrait en déposer un) d'après un rangement valable.
fn rangement_piege(b: &Bac, changer: impl Fn(&mut Value)) {
    let mut v = json!({"version": 1, "poses": [{"cle_reglage": "x", "titre_fr": "X", "pourquoi_fr": "", "revision": 1, "auteur": "seb", "date": "1", "source": "firehouse:1",
        "bases": {"documents_my_games": b.my_games.to_string_lossy()},
        "actions": [{"base": "documents_my_games", "chemin": "Jeu Exemple/Jeu.ini", "section": "General", "cle": "sIntro", "separateur": "=", "encodage": "cp1252",
            "valeur_avant": "1", "valeur_posee": "0", "cree": false, "section_ajoutee": false}]}], "refus": []});
    changer(&mut v);
    std::fs::create_dir_all(b.garde.join(DOSSIER)).unwrap();
    std::fs::write(fichier(&b.garde), serde_json::to_vec(&v).unwrap()).unwrap();
}

#[test]
fn un_etat_json_piege_est_abime_et_ne_fait_rien_ecrire() {
    let b = Bac::nouveau();
    rangement_piege(&b, |_| {});
    assert!(!lire(&b.garde).abime, "la forme de référence est saine");
    let hors = b.jeu.parent().unwrap().join("hors.ini");
    std::fs::write(&hors, b"[General]\r\nsIntro=0\r\n").unwrap();
    let pieges: Vec<Box<dyn Fn(&mut Value)>> = vec![
        Box::new(|v| v["poses"][0]["actions"][0]["chemin"] = json!(hors.to_string_lossy().replace('\\', "/"))),
        Box::new(|v| v["poses"][0]["actions"][0]["chemin"] = json!("../../hors.ini")),
        Box::new(|v| v["poses"][0]["actions"][0]["chemin"] = json!("Jeu Exemple/Jeu.exe")),
        Box::new(|v| v["poses"][0]["actions"][0]["base"] = json!("appdata_local")),
        Box::new(|v| v["poses"][0]["actions"][0]["base"] = json!("jeu")),
        Box::new(|v| v["poses"][0]["bases"] = json!({})),
        Box::new(|v| v["poses"][0]["actions"][0]["valeur_posee"] = json!("C:\\x")),
        Box::new(|v| v["poses"][0]["actions"][0]["valeur_avant"] = json!("1\r\n[Autre]")),
        Box::new(|v| v["poses"][0]["actions"][0]["separateur"] = json!("==")),
        Box::new(|v| v["poses"][0]["actions"][0]["cle"] = json!("s Intro")),
        Box::new(|v| v["poses"][0]["actions"] = json!([])),
        Box::new(|v| v["poses"][0]["cle_reglage"] = json!("a\u{202E}b")),
        Box::new(|v| {
            let x = v["poses"][0].clone();
            v["poses"].as_array_mut().unwrap().push(x);
        }),
    ];
    let r = b.racines();
    for (i, p) in pieges.iter().enumerate() {
        rangement_piege(&b, p);
        assert!(lire(&b.garde).abime, "piège {i} : abîmé");
        assert!(matches!(retirer(&b.garde, &r, "x", "2"), Err(Erreur::Refus(m)) if m.contains("abîmé")), "piège {i}");
        assert_eq!(std::fs::read(&hors).unwrap(), b"[General]\r\nsIntro=0\r\n", "piège {i} : rien hors du jeu");
        assert!(cles_tenues(&b.garde).is_err());
    }
}

#[test]
fn un_rangement_abime_refuse_les_mods_qui_ecrivent_un_fichier_de_reglages_et_se_met_de_cote() {
    let b = Bac::nouveau();
    std::fs::create_dir_all(b.garde.join(DOSSIER)).unwrap();
    std::fs::write(fichier(&b.garde), b"pas du json").unwrap();
    let r = b.racines();
    let cible = crate::mods::IniCible {
        racine: "documents_my_games".into(),
        chemin: "Skyrim Special Edition/Skyrim.ini".into(),
        ic: crate::mods_outils::IniCle::depuis(&json!({"racine": "documents_my_games", "chemin": "Skyrim Special Edition/Skyrim.ini", "section": "General",
            "cle": "sIntroSequence", "valeur": "0", "separateur": "=", "encodage": "utf-8", "si_absent": "creer"}))
        .unwrap(),
    };
    let e = crate::mods::verifier_ini_a_blanc(&r, &b.garde, &[cible]);
    assert!(matches!(&e, Err(Erreur::Refus(m)) if m.contains("abîmé") && m.contains("mets-le de côté")), "{e:?}");
    assert!(crate::mods::verifier_ini_a_blanc(&r, &b.garde, &[]).is_ok(), "un mod sans fichier de réglages passe");
    // La mise de côté : renommé (jamais effacé), puis tout repart à neuf.
    mettre_abime_de_cote(&b.garde, "42").unwrap();
    assert_eq!(std::fs::read(b.garde.join(DOSSIER).join("etat.abime-42.json")).unwrap(), b"pas du json");
    assert!(!lire(&b.garde).abime && !fichier(&b.garde).exists());
    assert!(mettre_abime_de_cote(&b.garde, "43").is_err(), "pas abîmé : refusé");
}

// --- 21. Retrait : une ligne qu'un mod exige reste ---

#[test]
fn le_retrait_laisse_une_ligne_dont_un_mod_a_besoin() {
    let b = Bac::nouveau();
    let ini = b.my_games.join("Skyrim Special Edition/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[General]\r\nsIntroSequence=1\r\n").unwrap();
    let s = reglages_servis(&reel(SKYRIM));
    let r = b.racines();
    poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    // Un mod posé ensuite exige la même ligne avec la même valeur (permis) : le retrait la laisse.
    manifeste_avec_cle(&b, "0");
    let bilan = retirer(&b.garde, &r, "skyrim.sintrosequence", "200").unwrap();
    assert_eq!((bilan.remises, bilan.gardees_mod), (0, 1));
    assert_eq!(std::fs::read(&ini).unwrap(), b"[General]\r\nsIntroSequence=0\r\n");
    assert!(lire(&b.garde).rangement.poses.is_empty());
}

// --- 22. L'écriture : provisoire propre, fichier changé pendant la pose, défait, copies ---

#[test]
fn un_provisoire_qui_n_est_pas_a_frogtend_n_est_jamais_efface() {
    let b = Bac::nouveau();
    let ini = b.my_games.join("Skyrim Special Edition/Skyrim.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    std::fs::write(&ini, b"[General]\r\nsIntroSequence=1\r\n").unwrap();
    // Des fichiers du joueur aux noms des provisoires d'avant et de Frogtend : intacts.
    let autres = [b.my_games.join("Skyrim Special Edition/Skyrim.ini.tmp"), b.my_games.join("Skyrim Special Edition/Skyrim.ini.frogtend-0.tmp")];
    for f in &autres {
        std::fs::write(f, b"a moi").unwrap();
    }
    let s = reglages_servis(&reel(SKYRIM));
    poser_tout(&b, &s, Some("steam"), &["skyrim.sintrosequence"], "100").unwrap();
    assert_eq!(std::fs::read(&ini).unwrap(), b"[General]\r\nsIntroSequence=0\r\n");
    for f in &autres {
        assert_eq!(std::fs::read(f).unwrap(), b"a moi");
    }
    assert!(!b.my_games.join("Skyrim Special Edition/Skyrim.ini.frogtend-1.tmp").exists(), "le provisoire de Frogtend est parti (renommé)");
}

#[test]
fn un_fichier_change_pendant_la_pose_defait_ce_qui_a_ete_ecrit() {
    let b = Bac::nouveau();
    let (f1, f2) = (b.jeu.join("a.cfg"), b.jeu.join("b.ini"));
    std::fs::write(&f1, b"x=1\r\n").unwrap();
    std::fs::write(&f2, b"y=1\r\n").unwrap();
    let fp = |f: &Path, avant: &[u8], apres: &[u8]| FichierPose { base: b.jeu.clone(), f: f.to_path_buf(), avant: Some(avant.to_vec()), sha_avant: Some(empreinte(avant)), apres: Some(apres.to_vec()) };
    // Le second a changé depuis sa lecture (le jeu l'a réécrit) : refus, et le premier est DÉFAIT.
    let fichiers = vec![fp(&f1, b"x=1\r\n", b"x=0\r\n"), fp(&f2, b"y=0\r\n", b"y=2\r\n")];
    let e = ecrire_les_fichiers(&b.garde, &fichiers, "100");
    assert!(matches!(&e, Err(Erreur::Refus(m)) if m.contains("a changé pendant la pose")), "{e:?}");
    assert_eq!(std::fs::read(&f1).unwrap(), b"x=1\r\n", "défait");
    assert_eq!(std::fs::read(&f2).unwrap(), b"y=1\r\n", "jamais touché");
    // Les copies de sécurité gardent l'extension d'origine (.cfg).
    let copies: Vec<String> = std::fs::read_dir(b.garde.join(DOSSIER).join("copies")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(copies, vec!["100-0-0.cfg".to_string()]);
    // Défaire ne touche jamais un fichier qui porte autre chose que ce que la pose y a mis.
    std::fs::write(&f1, b"x=9\r\n").unwrap();
    defaire(&fp(&f1, b"x=1\r\n", b"x=0\r\n"));
    assert_eq!(std::fs::read(&f1).unwrap(), b"x=9\r\n");
}

// --- 23. Contre-relecture du 22/12 : ce que Frogtend range, il le relit toujours sain ---

/// Pose un réglage sur un fichier dont la ligne vaut `contenu`, puis relit : le rangement doit rester sain et le
/// réglage retirable (ou ne pas être posé du tout).
fn poser_puis_relire(contenu: &str, titre: &str, pourquoi: &str) -> (Bilan, bool) {
    let b = Bac::nouveau();
    let ini = b.my_games.join("Jeu Exemple/Jeu.ini");
    std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
    let avant = format!("[General]\r\nsIntro={contenu}\r\n");
    std::fs::write(&ini, avant.as_bytes()).unwrap();
    let s = servis_de(json_reglage(json!({"titre_fr": titre, "pourquoi_fr": pourquoi}), json!({"encodage": "utf-8"})));
    assert_eq!(s.len(), 1, "le réglage est lu");
    let bilan = poser_tout(&b, &s, Some("steam"), &["jeu.intro"], "100").unwrap();
    let sain = !lire(&b.garde).abime;
    if sain && bilan.posees == 1 {
        assert_eq!(retirer(&b.garde, &b.racines(), "jeu.intro", "200").unwrap().remises, 1, "retirable");
        assert_eq!(std::fs::read(&ini).unwrap(), avant.as_bytes(), "remis exactement comme avant");
    }
    (bilan, sain)
}

#[test]
fn poser_puis_relire_donne_toujours_un_rangement_sain() {
    // Les quatre sondes : valeur d'avant avec ZWJ, avec une tabulation, de 600 octets ; titre et pourquoi avec U+00AD / U+200B.
    for (contenu, titre, pourquoi) in [
        ("a\u{200D}b", "Passer l'intro", "Plus vite."),
        ("a\tb", "Passer l'intro", "Plus vite."),
        (&*"x".repeat(600), "Passer l'intro", "Plus vite."),
        ("1", "Passer l\u{00AD}intro", "Plus\u{200B} vite."),
    ] {
        let (bilan, sain) = poser_puis_relire(contenu, titre, pourquoi);
        assert!(sain, "rangement sain après la pose ({contenu:?}, {titre:?})");
        assert_eq!(bilan.posees, 1, "posé ({contenu:?})");
    }
    // Une valeur d'avant démesurée (au-delà de VALEUR_AVANT_MAX) : jamais rangée — le réglage est impossible, rien n'est écrit.
    let (bilan, sain) = poser_puis_relire(&"x".repeat(VALEUR_AVANT_MAX + 1), "T", "P");
    assert!(sain);
    assert_eq!((bilan.posees, bilan.impossibles), (0, 1));
}

/// Propriété simple : quelle que soit la valeur d'avant (caractères variés, tirés de façon déterministe), une pose
/// réussie laisse un rangement sain, et le retrait remet le fichier à l'identique.
#[test]
fn propriete_toute_valeur_d_avant_rangee_se_relit() {
    let alphabet: Vec<char> = "ab0 \t=:;#[]\\/é\u{200B}\u{200D}\u{202E}\u{FEFF}\u{00AD}~".chars().collect();
    let mut graine: u64 = 0x5eed;
    for _ in 0..40 {
        let mut v = String::new();
        let n = (graine % 24) as usize + 1;
        for _ in 0..n {
            graine = graine.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            v.push(alphabet[(graine >> 33) as usize % alphabet.len()]);
        }
        // La ligne existante est relue sans blancs autour ; le séparateur « = » de la valeur ne change pas la clé.
        let v = v.trim_matches([' ', '\t']).to_string();
        if v.is_empty() || v == "0" {
            continue;
        }
        let (bilan, sain) = poser_puis_relire(&v, "T", "P");
        assert!(sain, "rangement sain pour {v:?}");
        assert!(bilan.posees + bilan.impossibles + bilan.ecartees == 1, "{v:?} : {bilan:?}");
    }
}
