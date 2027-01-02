//! Contrat 1.79 parties B et C, DERNIÈRE étape (30/12) : les patchs de Kingdom Hearts (`patch_kh`) et les scripts
//! `.lua` (`script_lua`) BRANCHÉS aux commandes et à l'interface — le code relu des étapes précédentes (`patchs_kh`,
//! `lua_kh`, `mods_construction`) appelé depuis l'action de la personne (« 📦 Installer », « 🗑 Retirer » de la section
//! « 📦 Gardés par Firehouse »).
//!
//! LE VERROU (règle qui prime) : rien ne s'exécute tant que Firehouse ne sert pas les outils. Une sorte `patch_kh` ou
//! `script_lua` ne s'ouvre ([`local_kh_posable`], [`analyser_plan_kh`]) QUE si l'outil demandé (`khpcpatchmanager`,
//! `luabackend_*`) est présent dans le registre LU CHEZ FIREHOUSE et que le plan du mod est `pret`. Aujourd'hui les deux
//! outils sont absents du registre et les plans répondent `refuse` : tout reste fermé, sans aucun appel au plan. La voie
//! ordinaire des mods (`nexus_relais::analyser_actions`) refuse toujours `patcher_collection` et `poser_fichier` : seule
//! cette voie-ci, gardée par le verrou, les lit.
//!
//! Les verrous de toute pose restent : une action à la fois par (profil, jeu) (`TravailPc`), `occuper_si_libre`, le jeu
//! fermé (revérifié après l'abri), l'abri des parties avant tout geste ([`crate::patchs_kh::AbriFait`]). AUCUN retour de
//! pose pour un mod local. Le journal ne dit que des identifiants et des nombres.

use super::*;
use crate::lua_kh;
use crate::nexus_relais as nr;
use crate::patchs_kh as pk;
use std::path::{Path, PathBuf};

/// La sorte d'un patch de Kingdom Hearts.
pub const SORTE_PATCH: &str = "patch_kh";
/// La sorte d'un script `.lua` seul.
pub const SORTE_SCRIPT: &str = "script_lua";

/// La langue n'est pas encore choisie (les deux conviennent) : la question est posée avant la pose.
pub const LANGUE_A_CHOISIR: &str = "Choisis d'abord la langue des fichiers du jeu à patcher : rien n'est fait.";

/// La ligne posée a changé entre sa relecture et la pose (un autre geste) : rien n'est fait.
pub const LIGNE_CHANGEE: &str = "Les patchs posés dans ce jeu ont changé pendant la préparation : relance l'installation. Rien n'est fait.";

/// Retrait d'un patch qui n'est pas dans la ligne de ce PC.
pub const PAS_POSE: &str = "Ce mod n'est pas posé par Frogtend dans ce jeu : rien n'est fait.";

/// Retrait d'un patch quand d'autres restent, mais que Firehouse ne sert plus l'outil : rien n'est rejoué.
pub const OUTIL_PAS_SERVI: &str = "Firehouse ne sert pas l'outil des patchs en ce moment : les autres patchs de ce jeu ne peuvent pas être reposés. Rien n'est changé.";

/// « C'est fini » pour un jeu qui n'est ni Steam ni Epic.
pub const INTEGRITE_SANS_BOUTIQUE: &str = "Ce jeu ne vient pas d'une boutique qui sait vérifier ses fichiers : Frogtend ne peut pas garder ses fichiers d'origine. Rien n'est noté.";

/// « C'est fini » sans changement vu de l'appmanifest depuis l'ouverture de la vérification.
pub const STEAM_PAS_VERIFIE: &str = "Steam n'a pas encore vérifié le jeu : lance la vérification dans Steam et attends qu'elle finisse. Rien n'est noté.";

/// « C'est fini » pendant que Steam travaille encore sur le jeu.
pub const STEAM_VERIFIE_ENCORE: &str = "Steam vérifie encore le jeu : attends qu'il ait fini. Rien n'est noté.";

/// Un retrait qui doit retélécharger une archive, sans l'accord chiffré de la personne (ou pour une autre taille).
pub const RETRAIT_A_TELECHARGER: &str = "Pour reposer les autres patchs, Frogtend doit retélécharger une archive : relis la taille annoncée et redis oui. Rien n'est téléchargé.";

/// Ce qu'écrit le journal à la place de l'identifiant d'un mod local réservé.
pub const RESERVE_AU_JOURNAL: &str = "réservé";

/// L'identifiant d'un mod local tel que le journal peut l'écrire : jamais celui d'un mod RÉSERVÉ.
pub fn id_journal(mod_local: &str, reserve: bool) -> &str {
    if reserve {
        RESERVE_AU_JOURNAL
    } else {
        mod_local
    }
}

/// Deux dossiers sur le même disque (la même lettre de lecteur, ou le même partage) ?
pub fn meme_disque(a: &Path, b: &Path) -> bool {
    let tete = |p: &Path| p.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
    tete(a).is_some() && tete(a) == tete(b)
}

/// La place libre d'un dossier qui n'existe pas encore (un dossier de téléchargement neuf) : celle de son plus proche
/// parent existant.
pub fn verifier_place_avant(dossier: &Path, besoin: u64) -> Resultat<()> {
    let existant = dossier.ancestors().find(|d| d.is_dir()).unwrap_or(dossier);
    pk::verifier_place(existant, besoin)
}

/// L'accord chiffré d'un retrait qui retélécharge : `a_telecharger` octets manquent ; `accepte` : la taille à laquelle
/// la personne a dit oui. Rien ne se télécharge sans un oui pour CETTE taille.
pub fn accord_retrait(a_telecharger: u64, accepte: Option<u64>) -> Resultat<()> {
    if a_telecharger == 0 || accepte == Some(a_telecharger) {
        return Ok(());
    }
    Err(crate::mods::code("accord_retrait", Erreur::Conflit(RETRAIT_A_TELECHARGER.into())))
}

// ---------------------------------------------------------------------------------------------------------------
// 1 bis. L'annulation d'un téléchargement en cours (« Annuler » pendant ⏳) et le suivi de la vérification Steam.
// ---------------------------------------------------------------------------------------------------------------

/// Les interrupteurs des téléchargements suivis, rangés par (profil, jeu, suivi) : « Annuler » ne vise jamais le geste
/// d'un autre profil ni d'un autre jeu.
type CleArret = (String, i64, u32);
static ARRETS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<CleArret, std::sync::Arc<std::sync::atomic::AtomicBool>>>> = std::sync::LazyLock::new(Default::default);

/// L'interrupteur d'un téléchargement suivi (`suivi` de l'interface), retiré du registre à la fin du geste.
pub struct ArretSuivi {
    cle: CleArret,
    pub drapeau: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl ArretSuivi {
    pub fn prendre(profil: &str, jeu: i64, suivi: u32) -> Self {
        let drapeau = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cle = (profil.to_string(), jeu, suivi);
        if suivi != 0 {
            ARRETS.lock().unwrap_or_else(|e| e.into_inner()).insert(cle.clone(), drapeau.clone());
        }
        ArretSuivi { cle, drapeau }
    }
}

impl Drop for ArretSuivi {
    fn drop(&mut self) {
        if self.cle.2 != 0 {
            ARRETS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.cle);
        }
    }
}

/// « Annuler » : met `arret` à vrai pour le téléchargement suivi (sans effet une fois l'outil lancé : son appel ne
/// s'interrompt pas). Seulement celui de CE profil et de CE jeu. `true` : un téléchargement suivi a été prévenu ;
/// `false` : trop tard (le téléchargement est fini, l'installation continue).
pub fn annuler_suivi(profil: &str, jeu: i64, suivi: u32) -> bool {
    match ARRETS.lock().unwrap_or_else(|e| e.into_inner()).get(&(profil.to_string(), jeu, suivi)) {
        Some(d) => {
            d.store(true, std::sync::atomic::Ordering::SeqCst);
            true
        }
        None => false,
    }
}

/// L'empreinte d'un `appmanifest_<appid>.acf` (une par bibliothèque) : taille, date, `StateFlags`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmpreinteManifeste {
    pub taille: u64,
    pub modifie_ms: u128,
    pub etat: u64,
}

/// Les empreintes des manifestes du jeu `appid` dans toutes les bibliothèques de Steam (mêmes gardes que
/// `boutiques::drapeaux_app_steam` : 1 Mo au plus, `installdir` sûr). Lecture seule.
pub fn empreintes_manifeste(dossier_steam: &Path, appid: &str) -> Vec<EmpreinteManifeste> {
    if appid.is_empty() || appid.len() > 12 || !appid.bytes().all(|b| b.is_ascii_digit()) {
        return vec![];
    }
    let mut l: Vec<EmpreinteManifeste> = crate::boutiques::bibliotheques_steam(dossier_steam)
        .into_iter()
        .filter_map(|b| {
            let f = b.join("steamapps").join(format!("appmanifest_{appid}.acf"));
            let md = std::fs::metadata(&f).ok().filter(|m| m.is_file() && m.len() <= 1024 * 1024)?;
            let m = std::fs::read(&f).ok().and_then(|o| crate::boutiques::lire_manifeste_steam(&String::from_utf8_lossy(&o)))?;
            if m.appid != appid || crate::jeux_pc::nom_de_fichier_sur(&m.installdir).is_err() {
                return None;
            }
            let modifie_ms = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis()).unwrap_or(0);
            Some(EmpreinteManifeste { taille: md.len(), modifie_ms, etat: m.etat })
        })
        .collect();
    l.sort_by_key(|e| (e.etat, e.taille, e.modifie_ms));
    l
}

/// Après 10 minutes sans que la vérification ait été vue, la personne peut confirmer quand même (second oui qui dit le
/// risque).
pub const REPLI_SUIVI_S: u64 = 600;

/// Un suivi ouvert depuis plus de 2 heures expire : il faut relancer la vérification.
pub const SUIVI_EXPIRE_S: u64 = 7_200;

/// Le bit « vérification en cours » de `StateFlags` (EAppState de SteamKit, 131072). ⚠ MESURÉ le 30/12 (essai KH) :
/// Steam ne l'écrit JAMAIS dans l'appmanifest pendant une vérification (relu toutes les 2 s : toujours « 4 »). Gardé au
/// cas où une autre version de Steam l'écrirait ; la source fiable est son journal (`logs\content_log.txt`, ci-dessous).
pub const BIT_VERIFICATION: u64 = 131_072;

/// Au plus ce qu'on lit du journal de Steam à chaque relecture (toutes les 3 s) : une vérification y écrit quelques
/// lignes ; au-delà, on reprend à la relecture suivante.
pub const JOURNAL_STEAM_MAX: u64 = 1024 * 1024;

/// Ce que le journal de contenu de Steam (`<Steam>\logs\content_log.txt`) dit d'un jeu. Lignes réelles relevées le
/// 30/12 (KH, appid 2552430) :
/// `[2026-12-30 19:20:46] Start validating appID 2552430 on BuildID 15194255`, puis
/// `[2026-12-30 19:22:35] AppID 2552430 scheduler finished : removed from schedule (result No Error, state 0xc)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvenementJournalSteam {
    /// « Start validating appID X » : la vérification commence.
    Debut,
    /// « AppID X scheduler finished : … (result …) » : Steam a fini ; `ok` seulement pour « No Error ».
    Fin { ok: bool },
}

/// Les événements du jeu `appid` dans des lignes du journal de Steam (seulement des lignes COMPLÈTES). L'horodatage
/// n'est pas lu (heure locale) : seul l'ordre compte, et seules les lignes écrites APRÈS l'ouverture du suivi sont lues.
pub fn evenements_journal_steam(texte: &str, appid: &str) -> Vec<EvenementJournalSteam> {
    let debut = format!("Start validating appID {appid} ");
    let fin = format!("AppID {appid} scheduler finished :");
    texte
        .lines()
        .filter_map(|l| {
            let corps = l.split_once("] ").map(|(_, c)| c).unwrap_or(l);
            if corps.starts_with(&debut) {
                Some(EvenementJournalSteam::Debut)
            } else if corps.starts_with(&fin) {
                Some(EvenementJournalSteam::Fin { ok: corps.contains("(result No Error") })
            } else {
                None
            }
        })
        .collect()
}

/// La taille actuelle du journal de Steam (`None` : absent) : la position d'où le suivi lira.
pub fn position_journal_steam(journal: &Path) -> Option<u64> {
    std::fs::metadata(journal).ok().filter(|m| m.is_file()).map(|m| m.len())
}

/// Ce que Steam a ajouté à son journal depuis `pos` : les événements de `appid` et la nouvelle position (jusqu'à la
/// dernière ligne COMPLÈTE). Un journal plus court qu'avant (Steam l'a recommencé) : relu depuis le début. Lecture seule.
pub fn lire_journal_steam(journal: &Path, pos: u64, appid: &str) -> (Vec<EvenementJournalSteam>, u64) {
    use std::io::{Read, Seek, SeekFrom};
    let Some(taille) = position_journal_steam(journal) else { return (Vec::new(), pos) };
    let depart = if taille < pos { 0 } else { pos };
    if taille == depart {
        return (Vec::new(), depart);
    }
    let Ok(mut f) = std::fs::File::open(journal) else { return (Vec::new(), pos) };
    let mut tampon = Vec::new();
    if f.seek(SeekFrom::Start(depart)).is_err() || f.take(JOURNAL_STEAM_MAX).read_to_end(&mut tampon).is_err() {
        return (Vec::new(), pos);
    }
    let Some(fin) = tampon.iter().rposition(|&o| o == b'\n') else { return (Vec::new(), depart) };
    let texte = String::from_utf8_lossy(&tampon[..=fin]);
    (evenements_journal_steam(&texte, appid), depart + fin as u64 + 1)
}

/// Le journal de contenu de Steam.
pub fn chemin_journal_steam(dossier_steam: &Path) -> PathBuf {
    dossier_steam.join("logs").join("content_log.txt")
}

/// Le suivi a expiré.
pub const SUIVI_EXPIRE: &str = "Le suivi de la vérification a expiré (plus de 2 heures) : relance « Vérifier avec Steam ». Rien n'est noté.";

/// Ce que l'interface montre du suivi de la vérification Steam.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum EtatSuiviSteam {
    /// La vérification n'a pas été vue ; `repli_permis` après [`REPLI_SUIVI_S`].
    Attente { secondes: u64, repli_permis: bool },
    /// Steam travaille sur le jeu (bit de vérification vu, ou un autre état pas prêt) : « ⏳ Steam vérifie… ».
    EnCours { secondes: u64 },
    /// Le bit de vérification a été vu, puis `StateFlags` est revenu à « installé » (« ✅ Steam a fini »).
    Fini,
    /// Plus aucun manifeste du jeu : Steam ne le voit plus.
    Introuvable,
    /// Plus de 2 heures : à relancer.
    Expire,
}

/// Le suivi d'une vérification Steam, ouvert juste AVANT `steam://validate`.
///
/// ⚠ Ce que Steam écrit pendant une vérification N'EST PAS VÉRIFIÉ (aucune documentation de Valve) : on suppose qu'il
/// réécrit `appmanifest_<appid>.acf` avec le bit [`BIT_VERIFICATION`] de `StateFlags`, puis 4. Seul ce bit vu, puis le
/// retour à « installé », fait dire « fini » — jamais un simple changement de taille ou de date. D'où le REPLI : après
/// [`REPLI_SUIVI_S`] sans que la vérification ait été vue, la personne peut confirmer elle-même, après un second oui
/// qui dit le risque. Mieux vaut un repli honnête qu'un faux « fini ».
#[derive(Debug, Clone, PartialEq)]
pub struct SuiviSteam {
    pub base: Vec<EmpreinteManifeste>,
    pub debut_s: u64,
    pub change_vu: bool,
    /// Le bit [`BIT_VERIFICATION`] a été vu dans `StateFlags` depuis l'ouverture.
    pub verification_vue: bool,
    /// Besoin 96 : la taille et la date des fichiers de cible relevées au PREMIER « fini » vu (jamais au clic, qui peut
    /// venir des heures après) ; c'est ce relevé que la copie compare.
    pub releve_fini: Option<Vec<pk::ReleveFichier>>,
    /// Le journal de Steam dit qu'une vérification a commencé et n'a pas encore fini.
    pub journal_en_cours: bool,
    /// Le journal de Steam et la position d'où le relire (sa taille à l'ouverture du suivi) ; `None` : pas de journal.
    pub journal: Option<(PathBuf, u64)>,
}

impl SuiviSteam {
    pub fn nouveau(base: Vec<EmpreinteManifeste>, debut_s: u64) -> Self {
        SuiviSteam { base, debut_s, change_vu: false, verification_vue: false, releve_fini: None, journal_en_cours: false, journal: None }
    }

    /// Le suivi lira aussi le journal de Steam `chemin`, seulement ce qui y sera écrit APRÈS maintenant.
    pub fn avec_journal(mut self, chemin: PathBuf) -> Self {
        self.journal = position_journal_steam(&chemin).map(|p| (chemin, p));
        self
    }

    /// Relit ce que Steam a ajouté à son journal pour `appid` depuis la dernière fois (lecture seule).
    pub fn relire_journal(&mut self, appid: &str) {
        let Some((chemin, pos)) = self.journal.clone() else { return };
        let (evts, p) = lire_journal_steam(&chemin, pos, appid);
        self.journal = Some((chemin, p));
        self.noter_journal(&evts);
    }

    /// Ce que le journal de Steam a dit depuis la relecture d'avant (dans l'ordre) : un début vaut vérification vue (en
    /// cours) ; une fin « No Error » la termine ; une fin en erreur l'annule (la personne relance « Vérifier avec
    /// Steam », ou passe par le repli des 10 minutes) — jamais un « fini » sur une vérification ratée.
    pub fn noter_journal(&mut self, evts: &[EvenementJournalSteam]) {
        for e in evts {
            match e {
                EvenementJournalSteam::Debut => {
                    self.verification_vue = true;
                    self.journal_en_cours = true;
                }
                EvenementJournalSteam::Fin { ok } if self.journal_en_cours => {
                    self.journal_en_cours = false;
                    if !ok {
                        self.verification_vue = false;
                    }
                }
                // Une fin sans début vu depuis l'ouverture (une autre tâche de Steam) : ignorée.
                EvenementJournalSteam::Fin { .. } => {}
            }
        }
    }

    /// [`SuiviSteam::observer`], et au PREMIER « fini » vu, le relevé des fichiers (`relever`), gardé tel quel ensuite.
    pub fn observer_avec(&mut self, vu: &[EmpreinteManifeste], maintenant_s: u64, relever: &dyn Fn() -> Vec<pk::ReleveFichier>) -> EtatSuiviSteam {
        let e = self.observer(vu, maintenant_s);
        if e == EtatSuiviSteam::Fini && self.releve_fini.is_none() {
            self.releve_fini = Some(relever());
        }
        e
    }

    /// Une relecture de l'appmanifest (toutes les 3 s pendant le suivi, et au « C'est fini »).
    pub fn observer(&mut self, vu: &[EmpreinteManifeste], maintenant_s: u64) -> EtatSuiviSteam {
        let secondes = maintenant_s.saturating_sub(self.debut_s);
        if secondes > SUIVI_EXPIRE_S {
            return EtatSuiviSteam::Expire;
        }
        if vu.is_empty() {
            return EtatSuiviSteam::Introuvable;
        }
        if vu != self.base.as_slice() {
            self.change_vu = true;
        }
        if vu.iter().any(|e| e.etat & BIT_VERIFICATION != 0) {
            self.verification_vue = true;
        }
        let installes: Vec<&EmpreinteManifeste> = vu.iter().filter(|e| crate::boutiques::steam_installe(e.etat)).collect();
        // Le journal dit encore « en cours » : jamais « fini », même si l'appmanifest paraît prêt (Steam ne le réécrit
        // qu'à la fin).
        let pret = !installes.is_empty() && installes.iter().all(|e| crate::boutiques::steam_pret(e.etat)) && !self.journal_en_cours;
        match (self.verification_vue, pret) {
            (true, true) => EtatSuiviSteam::Fini,
            (true, false) => EtatSuiviSteam::EnCours { secondes },
            // Steam travaille sur le jeu sans le bit de vérification (une mise à jour…) : en cours, jamais « fini ».
            (false, false) if self.change_vu => EtatSuiviSteam::EnCours { secondes },
            (false, _) => EtatSuiviSteam::Attente { secondes, repli_permis: secondes >= REPLI_SUIVI_S },
        }
    }
}

/// « C'est fini » pour un jeu Steam : accepté seulement si le suivi a vu la vérification puis Steam finir ; ou, `forcer`
/// (le second oui), après [`REPLI_SUIVI_S`] sans vérification vue et le jeu prêt. Expiré : à relancer. Rend VRAI quand
/// la vérification a été VUE en entier (besoin 96 : seule celle-là fait une référence chez Firehouse).
pub fn accepter_integrite(suivi: Option<&mut SuiviSteam>, vu: &[EmpreinteManifeste], maintenant_s: u64, forcer: bool) -> Resultat<bool> {
    accepter_integrite_avec(suivi, vu, maintenant_s, forcer, &Vec::new)
}

/// [`accepter_integrite`], avec le relevé des fichiers fait au premier « fini » ([`SuiviSteam::observer_avec`]).
pub fn accepter_integrite_avec(suivi: Option<&mut SuiviSteam>, vu: &[EmpreinteManifeste], maintenant_s: u64, forcer: bool, relever: &dyn Fn() -> Vec<pk::ReleveFichier>) -> Resultat<bool> {
    let Some(s) = suivi else { return Err(Erreur::Refus(STEAM_PAS_VERIFIE.into())) };
    match s.observer_avec(vu, maintenant_s, relever) {
        EtatSuiviSteam::Fini => Ok(true),
        EtatSuiviSteam::Attente { repli_permis: true, .. } if forcer && vu.iter().any(|e| crate::boutiques::steam_pret(e.etat)) => Ok(false),
        EtatSuiviSteam::EnCours { .. } => Err(Erreur::Refus(STEAM_VERIFIE_ENCORE.into())),
        EtatSuiviSteam::Introuvable => Err(Erreur::Refus("Steam ne voit plus ce jeu : ouvre Steam, puis réessaie. Rien n'est noté.".into())),
        EtatSuiviSteam::Expire => Err(Erreur::Refus(SUIVI_EXPIRE.into())),
        EtatSuiviSteam::Attente { .. } => Err(Erreur::Refus(STEAM_PAS_VERIFIE.into())),
    }
}

static SUIVIS_STEAM: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<(String, i64), SuiviSteam>>> = std::sync::LazyLock::new(Default::default);

/// Besoin 96 (contrat 1.79 § F.9) : la boutique d'un jeu pour les empreintes d'origine. Firehouse 4.159.0 ne sert le
/// savoir KH que pour STEAM (Epic : 404 `savoir_inconnu`) : un jeu Epic n'envoie ni ne lit rien (« pas de référence »,
/// la vérification par la boutique comme aujourd'hui).
pub fn boutique_originaux(steam: bool, _epic: bool) -> Option<&'static str> {
    steam.then_some("steam")
}

/// Besoin 96 : les fichiers d'origine voulus pour ce patch (ceux de la ligne et ceux de l'action), reconnus par les
/// références `sure` de Firehouse ET valant chacun la sienne sur le disque, recalculée à l'instant. `None` : le parcours
/// d'aujourd'hui (vérification par la boutique).
pub fn reconnaitre_par_references(jeu: &Path, ligne: &pk::LigneKh, a: &pk::PatcherCollection, refs: &[crate::originaux_kh::Reference]) -> Option<Vec<pk::EmpreinteFichier>> {
    let langue = ligne.langue.as_deref()?;
    let voulus = pk::fichiers_de(&cibles_avec(ligne, &a.cibles));
    let sures = crate::originaux_kh::references_sures(refs, &voulus)?;
    crate::originaux_kh::fichiers_conformes(jeu, langue, &sures).then_some(sures)
}

/// Besoin 96 : renvoie (en tâche de fond, jamais bloquant) l'envoi d'empreintes en attente d'un sous-jeu. Reçu, ou
/// refusé pour de bon (400, 404) : la note est retirée ; une panne : gardée pour la prochaine fois.
pub fn envoyer_originaux_en_attente(noyau: &Noyau, s: std::sync::Arc<crate::noyau::Session>, jeu: PathBuf, domaine: String) {
    if !pk::sous_jeu_connu(&domaine) {
        return;
    }
    let donnees = noyau.dossier.clone();
    let profil = s.profil.id.clone();
    let Some(libere) = reserver_envoi(&profil, (jeu.clone(), domaine.clone())) else { return };
    tauri::async_runtime::spawn(async move {
        let _libere = libere;
        let Ok(client) = client_relais(&s) else { return };
        if s.est_perimee() {
            return;
        }
        let Some(issue) = envoyer_en_attente_avec(client, &donnees, &jeu, &domaine).await else { return };
        if matches!(issue, Ok(crate::originaux_kh::IssueEnvoi::Interdit(_))) {
            INTERDITS.lock().unwrap_or_else(|e| e.into_inner()).insert(profil);
        }
    });
}

/// Les envois d'empreintes en route, par (jeu, sous-jeu) : un seul à la fois.
static EN_COURS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<(PathBuf, String)>>> = std::sync::LazyLock::new(Default::default);

/// La place d'un envoi en route, rendue à la fin (même sur une panne).
pub struct EnvoiReserve((PathBuf, String));

impl Drop for EnvoiReserve {
    fn drop(&mut self) {
        EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

/// Réserve l'envoi d'un sous-jeu pour ce profil : `None` si le jeton de CE profil a été refusé (401, 403 : plus rien
/// pour la session) — testé AVANT de réserver, pour ne jamais bloquer un autre profil — ou si un envoi est déjà en route.
pub fn reserver_envoi(profil: &str, cle: (PathBuf, String)) -> Option<EnvoiReserve> {
    if INTERDITS.lock().unwrap_or_else(|e| e.into_inner()).contains(profil) {
        return None;
    }
    if !EN_COURS.lock().unwrap_or_else(|e| e.into_inner()).insert(cle.clone()) {
        return None;
    }
    Some(EnvoiReserve(cle))
}

/// Les profils dont le jeton a reçu un 401 ou un 403 pour un envoi d'empreintes (pour cette session de Frogtend).
static INTERDITS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::LazyLock::new(Default::default);

/// Le cœur de [`envoyer_originaux_en_attente`] (testé avec un faux Firehouse) : `None` s'il n'y a rien à envoyer (ou
/// pas d'identifiant de PC). Reçu, 400 ou 404 : la note est retirée ; une réponse illisible : comptée (abandon au 3ᵉ) ;
/// 401, 403, une panne : la note est gardée. Le journal ne dit que des codes.
pub async fn envoyer_en_attente_avec(client: &crate::firehouse::Client, donnees: &Path, jeu: &Path, domaine: &str) -> Option<Resultat<crate::originaux_kh::IssueEnvoi>> {
    use crate::originaux_kh as ok;
    let e = ok::envoi_en_attente(jeu, domaine)?;
    let pc = ok::identifiant_pc(donnees)?;
    let issue = ok::envoyer(client, &pc, &e).await;
    let texte = match &issue {
        Ok(ok::IssueEnvoi::Recu(r)) => format!("patchs KH {domaine} : empreintes d'origine reçues par Firehouse ({r})"),
        Ok(ok::IssueEnvoi::Rejete(st)) => format!("patchs KH {domaine} : empreintes d'origine refusées par Firehouse (statut {st}), abandon"),
        Ok(ok::IssueEnvoi::Interdit(st)) => format!("patchs KH {domaine} : envoi des empreintes d'origine refusé au jeton (statut {st}), plus rien pour cette session"),
        Ok(ok::IssueEnvoi::Illisible) => format!("patchs KH {domaine} : réponse illisible aux empreintes d'origine (essai {})", e.essais_illisibles + 1),
        Err(x) => format!("patchs KH {domaine} : envoi des empreintes d'origine remis à plus tard (code {})", crate::retours_pose::code_de(x)),
    };
    crate::noyau::journaliser_dans(donnees, &texte);
    match &issue {
        Ok(ok::IssueEnvoi::Recu(_) | ok::IssueEnvoi::Rejete(_)) => ok::envoi_fait(jeu, &e),
        Ok(ok::IssueEnvoi::Illisible) => ok::envoi_illisible(jeu, &e),
        _ => {}
    }
    Some(issue)
}

// ---------------------------------------------------------------------------------------------------------------
// 1. Le verrou (pur).
// ---------------------------------------------------------------------------------------------------------------

/// La clé de l'outil que Firehouse SERT pour cette sorte (présent dans le registre lu chez lui) ; absent : `None`, la
/// sorte reste fermée. Une autre sorte : `None`.
pub fn outil_servi(sorte: &str, registre: &nr::RegistreOutils) -> Option<&'static str> {
    match sorte {
        SORTE_PATCH => registre.outil(pk::CLE_OUTIL).map(|_| pk::CLE_OUTIL),
        SORTE_SCRIPT => lua_kh::CLES_LUABACKEND.into_iter().find(|c| registre.outil(c).is_some()),
        _ => None,
    }
}

/// La sorte est-elle ouverte par le registre du moment ?
pub fn sorte_ouverte(sorte: &str, registre: &nr::RegistreOutils) -> bool {
    outil_servi(sorte, registre).is_some()
}

/// Le mod local de la liste gardée pour ce profil, s'il est un patch KH ou un script `.lua` OUVERT par le registre et
/// prêt chez Firehouse ; sinon le refus, SANS AUCUN appel au plan (une archive passe par la voie ordinaire,
/// `local_posable`).
pub fn local_kh_posable(dossier_profil: &Path, domaine: &str, mod_local: &str, registre: &nr::RegistreOutils) -> Resultat<nr::ModLocal> {
    if !nr::mod_local_valable(mod_local) {
        return Err(Erreur::Refus(nr::MOD_LOCAL_INVALIDE.into()));
    }
    let m = super::mods_pc::lire_locaux_gardes(dossier_profil, domaine)
        .and_then(|(l, _)| l.into_iter().find(|m| m.mod_local == mod_local))
        .ok_or_else(|| Erreur::Refus(super::mods_pc::LOCAL_A_RELIRE.into()))?;
    if (m.sorte != SORTE_PATCH && m.sorte != SORTE_SCRIPT) || !sorte_ouverte(&m.sorte, registre) {
        return Err(Erreur::Refus(nr::LOCAL_PLUS_TARD.into()));
    }
    if !m.fichier_pret() {
        return Err(Erreur::Refus(nr::LOCAL_EN_PREPARATION.into()));
    }
    Ok(m)
}

/// L'action d'un plan KH ouvert.
#[derive(Debug, Clone, PartialEq)]
pub enum ActionKh {
    Patch(pk::PatcherCollection),
    Script(lua_kh::PoserFichierSeul),
}

/// Un plan KH ouvert, revérifié.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanKh {
    /// L'outil exigé (`installer_outil`), présent dans le registre.
    pub cle_outil: String,
    pub action: ActionKh,
    pub revision_plan: String,
    /// Les textes des avertissements du plan (dits dans l'accord).
    pub avertissements: Vec<String>,
    /// Ceux qui parlent du FICHIER que l'outil dépose (« antivirus », « dll_deposee ») : dits seulement quand l'outil est
    /// à installer (Seb, 31/12 : l'avertissement antivirus de LuaBackend redit alors qu'il était déjà posé).
    pub avertissements_outil: Vec<String>,
    /// `duree_estimee_s` du plan.
    pub duree: Option<nr::DureeEstimee>,
}

fn hors_regles() -> Erreur {
    crate::mods_outils::commande_hors_regles()
}

fn ferme() -> Erreur {
    Erreur::Refus(nr::LOCAL_PLUS_TARD.into())
}

/// Lit un plan de mod local KH : le verrou ne se lève QUE si le plan est `pret` ET que l'outil qu'il installe est
/// servi par le registre. Forme exigée (Firehouse 4.158.1, fixtures réelles « ouvertes ») : EXACTEMENT
/// `[installer_outil {cle}, patcher_collection | poser_fichier]`, l'action qui va avec la sorte, son outil, l'archive
/// de CE mod local (identifiant, taille, empreinte de la liste gardée). Un plan `refuse` : fermé (« prochaine
/// version ») ; un autre arrêt : son motif ; toute autre forme : refus du plan entier, rien n'est téléchargé.
/// Un avertissement qui parle du fichier déposé par l'outil (même idée que `ideeAvertissement` de l'interface).
pub fn avertissement_de_l_outil(sorte: &str) -> bool {
    matches!(sorte, "antivirus" | "dll_deposee")
}

pub fn analyser_plan_kh(r: &nr::ReponsePlan, m: &nr::ModLocal, registre: &nr::RegistreOutils) -> Resultat<PlanKh> {
    outil_servi(&m.sorte, registre).ok_or_else(ferme)?;
    let p = match r {
        nr::ReponsePlan::Pret(p) => p,
        nr::ReponsePlan::PlanChange { .. } => return Err(crate::mods::code("plan_change", Erreur::Conflit(pk::NOUVEL_ACCORD.into()))),
        nr::ReponsePlan::Arret { etat, .. } if etat == "refuse" => return Err(ferme()),
        arret @ nr::ReponsePlan::Arret { .. } => {
            return Err(Erreur::Refus(match super::mods_pc::vu_du_plan_local(arret.clone()) {
                super::mods_pc::PlanVu::Arret { message, .. } => message,
                _ => nr::LOCAL_PLUS_TARD.into(),
            }))
        }
        _ => return Err(Erreur::Refus("Ce mod demande des choix d'installation que Frogtend ne sait pas faire pour un patch de Kingdom Hearts : rien n'est installé.".into())),
    };
    if p.etat != "pret" || p.mod_local.as_deref() != Some(m.mod_local.as_str()) || p.fomod.is_some() || p.p170.prerequis_attendus.as_ref().is_some_and(|l| !l.is_empty()) {
        return Err(hors_regles());
    }
    let revision_plan = p.revision_plan.clone().filter(|r| !r.trim().is_empty() && r.len() <= 64).ok_or_else(hors_regles)?;
    let [a0, a1] = p.actions.as_slice() else { return Err(hors_regles()) };
    let o0 = a0.as_object().ok_or_else(hors_regles)?;
    if o0.len() != 2 || o0.get("action").and_then(serde_json::Value::as_str) != Some("installer_outil") {
        return Err(hors_regles());
    }
    let cle = o0.get("cle").and_then(serde_json::Value::as_str).ok_or_else(hors_regles)?;
    // Le verrou : l'outil NOMMÉ par le plan doit être servi par le registre du moment.
    if registre.outil(cle).is_none() {
        return Err(ferme());
    }
    let f = m.fichier.as_ref().ok_or_else(|| Erreur::Refus(nr::LOCAL_EN_PREPARATION.into()))?;
    let autre_archive = || crate::mods::code("plan_change", Erreur::Conflit(pk::NOUVEL_ACCORD.into()));
    let action = match m.sorte.as_str() {
        SORTE_PATCH => {
            if cle != pk::CLE_OUTIL {
                return Err(hors_regles());
            }
            let a = pk::PatcherCollection::depuis(a1)?;
            if a.cle != cle || p.jeu.as_deref() != Some(a.sous_jeu.as_str()) {
                return Err(hors_regles());
            }
            if a.patch.mod_local != m.mod_local || !a.patch.sha256.eq_ignore_ascii_case(&f.sha256) || a.patch.taille_octets != f.taille_octets {
                return Err(autre_archive());
            }
            ActionKh::Patch(a)
        }
        SORTE_SCRIPT => {
            if !lua_kh::est_luabackend(cle) {
                return Err(hors_regles());
            }
            let a = lua_kh::PoserFichierSeul::depuis(a1, Some(&m.mod_local))?;
            if !a.sha256.eq_ignore_ascii_case(&f.sha256) || a.taille_octets != f.taille_octets {
                return Err(autre_archive());
            }
            ActionKh::Script(a)
        }
        _ => return Err(ferme()),
    };
    let (outil, autres): (Vec<_>, Vec<_>) =
        nr::avertissements_lus(&p.avertissements).into_iter().filter(|a| !a.texte.trim().is_empty()).partition(|a| avertissement_de_l_outil(&a.sorte));
    let textes = |l: Vec<nr::AvertissementFh>| l.into_iter().map(|a| a.texte).collect::<Vec<_>>();
    Ok(PlanKh { cle_outil: cle.into(), action, revision_plan, avertissements: textes(autres), avertissements_outil: textes(outil), duree: p.p170.duree_estimee_s.clone() })
}

// ---------------------------------------------------------------------------------------------------------------
// 2. Ce que l'interface reçoit.
// ---------------------------------------------------------------------------------------------------------------

/// Un outil à installer avant la pose, tel que l'accord le dit.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct OutilKhVu {
    pub cle: String,
    pub nom: String,
    pub revision: String,
    pub taille_octets: u64,
    pub place_octets: u64,
}

/// Ce qui reste à faire par la personne avant la pose.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "quoi", rename_all = "snake_case")]
pub enum AFaireKh {
    /// Rien : l'accord peut être demandé.
    Rien,
    /// Les deux langues conviennent : la question est posée une fois, puis gardée pour ce PC.
    Langue { langues: Vec<String> },
    /// Avant la première copie des fichiers d'origine : « Vérifier l'intégrité » (Steam : `steam_appid` ; Epic : son
    /// lanceur), puis « C'est fini ».
    Integrite { steam_appid: Option<String>, epic: bool },
    /// Le jeu a été mis à jour depuis la copie : la même vérification, puis « C'est fini ».
    VersionChangee { steam_appid: Option<String>, epic: bool },
}

/// La préparation d'un patch ou d'un script, prête pour l'accord.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PretKh {
    pub sorte: String,
    pub revision_plan: String,
    /// Ce qui sera téléchargé (l'archive si elle n'est pas déjà sur le PC, et l'outil s'il est à installer).
    pub telechargement_octets: u64,
    /// La place disque nécessaire sur le disque du JEU (copie d'origine comprise ; l'archive aussi si elle va sur le
    /// même disque).
    pub place_octets: u64,
    /// La place nécessaire sur le disque où va l'archive (la garde), quand ce n'est pas celui du jeu ; sinon 0.
    pub place_garde_octets: u64,
    pub duree_estimee_s: Option<nr::DureeEstimee>,
    pub avertissements: Vec<String>,
    pub outil: Option<OutilKhVu>,
    pub a_faire: AFaireKh,
    /// Les octets gardés dans les restes des patchs de ce sous-jeu (jamais vidés seuls).
    pub restes_octets: u64,
}

/// La préparation : fermée (le motif), ou prête.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum PreparationKh {
    Ferme { message: String },
    Pret(PretKh),
}

/// Le bilan d'une pose ou d'un retrait.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct ResultatKh {
    pub fait: bool,
    /// La raison d'un échec, en mots simples.
    pub message: Option<String>,
    /// Les dernières lignes de l'écran de l'outil (échec seulement ; JAMAIS pour une ligne avec un patch réservé).
    pub ecran: Vec<String>,
    /// Posé, mais « à activer » (la raison).
    pub a_activer: Option<String>,
}

/// Ce que la section montre des sortes KH d'un jeu : ouvertes ou non (registre du moment), l'état de la ligne des
/// patchs sur ce PC (nombres seulement), les scripts posés « à activer ».
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct OuvertsKh {
    pub patch_kh: bool,
    pub script_lua: bool,
    pub patchs: usize,
    pub a_rejouer: bool,
    pub interrompu: bool,
    pub restes_octets: u64,
    /// Les `mod_local` des scripts posés qui attendent LuaBackend.
    pub a_activer: Vec<String>,
}

// ---------------------------------------------------------------------------------------------------------------
// 3. La préparation (lit le disque, n'écrit rien).
// ---------------------------------------------------------------------------------------------------------------

fn secondes() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Une confirmation d'intégrité fraîche pour la version vue (la même règle que `patchs_kh`).
pub fn integrite_fraiche(ligne: &pk::LigneKh, vu: &pk::VersionJeu) -> bool {
    let n = secondes();
    ligne.integrite.as_ref().is_some_and(|i| i.buildid == vu.buildid && i.le_s > 0 && i.le_s <= n.saturating_add(60) && n.saturating_sub(i.le_s) <= pk::INTEGRITE_VALABLE_S)
}

/// Les cibles d'une ligne (d'après ses originaux), puis celles de l'action, sans doublon.
pub fn cibles_avec(ligne: &pk::LigneKh, action: &[String]) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    let de_la_ligne = ligne.originaux.iter().filter_map(|o| o.fichier.strip_suffix(".pkg").or_else(|| o.fichier.strip_suffix(".hed")).map(String::from));
    for c in de_la_ligne.chain(action.iter().cloned()) {
        if !r.iter().any(|x| x.eq_ignore_ascii_case(&c)) {
            r.push(c);
        }
    }
    r
}

/// Ce qui reste à faire avant la pose d'un patch, et la langue retenue (ou seule possible). Aucune langue ne contient
/// les cibles : refus, avec la raison.
pub fn a_faire_patch(jeu: &Path, ligne: &pk::LigneKh, a: &pk::PatcherCollection, vu: &pk::VersionJeu, steam_appid: Option<String>, epic: bool) -> Resultat<(AFaireKh, Option<String>)> {
    let langue = match pk::choisir_langue(jeu, &a.choix, &a.cibles, ligne.langue.as_deref())? {
        pk::ChoixLangue::AChoisir { langues } => return Ok((AFaireKh::Langue { langues }, None)),
        pk::ChoixLangue::Choisie { langue } => langue,
    };
    let quoi = match pk::etat_originaux(ligne, &a.cibles, vu) {
        pk::EtatOriginaux::Gardes | pk::EtatOriginaux::ACopier { .. } => AFaireKh::Rien,
        pk::EtatOriginaux::IntegriteAVerifier => AFaireKh::Integrite { steam_appid, epic },
        // Besoin 96 : une reconnaissance par Firehouse ne couvre que ses fichiers (sinon : à vérifier de nouveau).
        pk::EtatOriginaux::VersionChangee if integrite_fraiche(ligne, vu) && pk::confirmation_couvre(ligne, &pk::fichiers_de(&cibles_avec(ligne, &a.cibles))) => AFaireKh::Rien,
        pk::EtatOriginaux::VersionChangee => AFaireKh::VersionChangee { steam_appid, epic },
    };
    Ok((quoi, Some(langue)))
}

/// La place à annoncer pour un patch : la copie d'origine des cibles (si elle reste à faire), deux fois la plus grosse
/// cible, et l'archive à télécharger.
pub fn place_patch(jeu: &Path, langue: &str, ligne: &pk::LigneKh, a: &pk::PatcherCollection, a_telecharger: u64, copie_a_faire: bool) -> Resultat<u64> {
    let tailles: Vec<u64> = pk::mesurer_cibles(jeu, langue, &cibles_avec(ligne, &a.cibles))?.into_iter().map(|(_, t)| t).collect();
    Ok(pk::place_necessaire(&tailles, a_telecharger, copie_a_faire))
}

/// La préparation d'un plan ouvert. `archive_la` : l'archive du mod est déjà sur le PC (taille) ; `outil` : l'outil à
/// installer (sinon `None`).
#[allow(clippy::too_many_arguments)]
pub fn preparer_kh(jeu: &Path, plan: &PlanKh, m: &nr::ModLocal, vu: &pk::VersionJeu, archive_la: bool, outil: Option<OutilKhVu>, steam_appid: Option<String>, epic: bool, meme_disque: bool) -> Resultat<PretKh> {
    let taille = m.fichier.as_ref().map(|f| f.taille_octets).unwrap_or(0);
    let a_telecharger = if archive_la { 0 } else { taille };
    // L'archive (et celle de l'outil) va dans la garde : comptée sur le disque du jeu seulement s'il est le même.
    let (sur_le_jeu, sur_la_garde) = if meme_disque { (a_telecharger, 0) } else { (0, a_telecharger) };
    let (outil_o, outil_place) = outil.as_ref().map(|o| (o.taille_octets, o.place_octets)).unwrap_or((0, 0));
    let (a_faire, place, restes, sorte) = match &plan.action {
        ActionKh::Patch(a) => {
            let ligne = pk::lire_ligne(jeu, &a.sous_jeu)?.unwrap_or_else(|| pk::nouvelle_ligne(&a.sous_jeu));
            let (quoi, langue) = a_faire_patch(jeu, &ligne, a, vu, steam_appid, epic)?;
            let mesure = langue.or_else(|| match &quoi {
                AFaireKh::Langue { langues } => langues.first().cloned(),
                _ => None,
            });
            let copie = pk::etat_originaux(&ligne, &a.cibles, vu) != pk::EtatOriginaux::Gardes;
            let place = match mesure {
                Some(l) => place_patch(jeu, &l, &ligne, a, sur_le_jeu, copie)?,
                None => sur_le_jeu,
            };
            (quoi, place, pk::taille_restes(jeu, &a.sous_jeu), SORTE_PATCH)
        }
        ActionKh::Script(a) => (AFaireKh::Rien, a.taille_octets.saturating_add(sur_le_jeu), 0, SORTE_SCRIPT),
    };
    Ok(PretKh {
        sorte: sorte.into(),
        revision_plan: plan.revision_plan.clone(),
        telechargement_octets: a_telecharger.saturating_add(outil_o),
        place_octets: place.saturating_add(outil_place),
        place_garde_octets: if meme_disque { 0 } else { sur_la_garde.saturating_add(outil_o) },
        duree_estimee_s: plan.duree.clone(),
        // L'outil déjà posé (rien à installer) : son fichier est déjà là, l'avertissement antivirus n'est pas redit.
        avertissements: plan.avertissements.iter().chain(if outil.is_some() { plan.avertissements_outil.iter() } else { [].iter() }).cloned().collect(),
        outil,
        a_faire,
        restes_octets: restes,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// 4. La pose et le retrait d'un patch (bloquants ; le lanceur est injecté : jamais le vrai dans un test).
// ---------------------------------------------------------------------------------------------------------------

/// Ce que demande la pose d'un patch.
pub struct PosePatch<'a> {
    pub jeu: &'a Path,
    pub jeu_id: i64,
    pub action: &'a pk::PatcherCollection,
    pub vu: &'a pk::VersionJeu,
    /// Le patch servi par ce plan, posé par ce profil.
    pub nouveau: pk::PatchPose,
    /// Les AUTRES patchs de la ligne, relus chez Firehouse (rangs relus).
    pub relus: &'a [pk::PatchPose],
    pub defauts: &'a [PathBuf],
    pub pret_a_ecrire: &'a dyn Fn() -> bool,
    /// La boutique du jeu pour les empreintes d'origine (besoin 96 ; `None` : rien n'est noté pour Firehouse).
    pub boutique: Option<&'a str>,
}

fn ids_sans(l: &[pk::PatchPose], sauf: &str) -> Vec<String> {
    let mut v: Vec<String> = l.iter().filter(|p| p.mod_local != sauf).map(|p| p.mod_local.clone()).collect();
    v.sort();
    v
}

/// Après un appel qui n'a pas abouti : l'ANCIENNE ligne revient (rien de neuf n'est noté posé). L'appel commencé a
/// remis les cibles depuis l'original : l'ancienne ligne est alors « à rejouer ».
fn revenir(jeu: &Path, ligne: &mut pk::LigneKh, ancienne: Vec<pk::PatchPose>, a_rejouer_avant: bool, commence: bool) {
    ligne.patchs = ancienne;
    ligne.a_rejouer = if commence { !ligne.patchs.is_empty() } else { a_rejouer_avant };
    let _ = pk::ecrire_ligne(jeu, ligne);
}

/// Pose un patch : la langue (seule possible, ou celle gardée pour ce PC), les originaux gardés (copie après une
/// confirmation d'intégrité fraîche, renouvelés après une mise à jour du jeu), la place, le patch AJOUTÉ à la ligne,
/// puis [`pk::appeler_ligne`] (remise depuis l'original et UN appel avec toute la ligne). Un appel qui n'aboutit pas
/// laisse l'ancienne ligne.
pub fn poser_patch_bloquant(
    p: &PosePatch,
    abri: pk::AbriFait,
    outil: &dyn Fn() -> Option<PathBuf>,
    archive: &dyn Fn(&pk::PatchPose) -> Option<PathBuf>,
    lanceur: &dyn crate::mods_construction::LanceurDialogue,
) -> Resultat<pk::FinAppel> {
    let a = p.action;
    let mut ligne = pk::lire_ligne(p.jeu, &a.sous_jeu)?.unwrap_or_else(|| pk::nouvelle_ligne(&a.sous_jeu));
    if ids_sans(&ligne.patchs, &p.nouveau.mod_local) != ids_sans(p.relus, &p.nouveau.mod_local) {
        return Err(Erreur::Refus(LIGNE_CHANGEE.into()));
    }
    match pk::choisir_langue(p.jeu, &a.choix, &a.cibles, ligne.langue.as_deref())? {
        pk::ChoixLangue::AChoisir { .. } => return Err(Erreur::Refus(LANGUE_A_CHOISIR.into())),
        pk::ChoixLangue::Choisie { langue } => {
            if ligne.langue.is_none() {
                pk::retenir_langue(p.jeu, &mut ligne, &a.choix, &a.cibles, &langue)?;
            }
        }
    }
    let copie = match pk::etat_originaux(&ligne, &a.cibles, p.vu) {
        pk::EtatOriginaux::Gardes => false,
        pk::EtatOriginaux::ACopier { .. } => {
            pk::garder_originaux(p.jeu, &mut ligne, &a.cibles, p.vu)?;
            true
        }
        pk::EtatOriginaux::VersionChangee => {
            pk::renouveler_originaux(p.jeu, &mut ligne, &a.cibles, p.vu)?;
            true
        }
        pk::EtatOriginaux::IntegriteAVerifier => return Err(Erreur::Refus(pk::INTEGRITE_A_VERIFIER.into())),
    };
    if copie {
        // Les empreintes des originaux à peine gardés, notées pour Firehouse (jamais bloquant).
        crate::originaux_kh::noter_apres_copie(p.jeu, &ligne, p.boutique);
    }
    let langue = ligne.langue.clone().ok_or_else(|| Erreur::Refus(LANGUE_A_CHOISIR.into()))?;
    pk::verifier_place(p.jeu, place_patch(p.jeu, &langue, &ligne, a, 0, false)?)?;
    let (ancienne, a_rejouer_avant) = (ligne.patchs.clone(), ligne.a_rejouer);
    ligne.patchs = pk::ligne_apres_ajout(p.relus, p.nouveau.clone())?;
    let d = pk::DemandeAppel { jeu: p.jeu, jeu_id: p.jeu_id, action: a, vu: p.vu, defauts: p.defauts, pret_a_ecrire: p.pret_a_ecrire };
    let r = pk::appeler_ligne(&d, &mut ligne, abri, outil, archive, lanceur);
    if !matches!(&r, Ok(f) if f.reussi) {
        revenir(p.jeu, &mut ligne, ancienne, a_rejouer_avant, r.is_ok());
    }
    r
}

/// Ce que demande le retrait d'un patch.
pub struct RetraitPatch<'a> {
    pub jeu: &'a Path,
    pub jeu_id: i64,
    pub sous_jeu: &'a str,
    pub mod_local: &'a str,
    pub vu: &'a pk::VersionJeu,
    /// Les patchs qui RESTENT, relus chez Firehouse (rangs relus), et l'action d'un de leurs plans (question, réussite,
    /// échecs) ; `None` : il n'en reste aucun.
    pub reste: Option<(&'a pk::PatcherCollection, &'a [pk::PatchPose])>,
    pub defauts: &'a [PathBuf],
    pub pret_a_ecrire: &'a dyn Fn() -> bool,
}

/// Retire un patch : la ligne REJOUÉE sans lui (remise depuis l'original puis un appel) ; une ligne VIDE = les cibles
/// remises depuis l'original, sans rien lancer. Un échec laisse l'ancienne ligne (à rejouer si les cibles ont été
/// remises).
pub fn retirer_patch_bloquant(
    p: &RetraitPatch,
    abri: pk::AbriFait,
    outil: &dyn Fn() -> Option<PathBuf>,
    archive: &dyn Fn(&pk::PatchPose) -> Option<PathBuf>,
    lanceur: &dyn crate::mods_construction::LanceurDialogue,
) -> Resultat<pk::FinAppel> {
    let mut ligne = pk::lire_ligne(p.jeu, p.sous_jeu)?.ok_or_else(|| Erreur::Refus(PAS_POSE.into()))?;
    let reste = pk::ligne_apres_retrait(&ligne.patchs, p.mod_local)?;
    let (ancienne, a_rejouer_avant) = (ligne.patchs.clone(), ligne.a_rejouer);
    match p.reste {
        None => {
            if !reste.is_empty() {
                return Err(Erreur::Refus(LIGNE_CHANGEE.into()));
            }
            ligne.patchs = Vec::new();
            match pk::remettre_cibles(p.jeu, p.jeu_id, &mut ligne, p.vu, abri) {
                Ok(n) => Ok(pk::FinAppel { reussi: true, remis: n, journal: vec![format!("{} ligne vide, {n} remis", p.sous_jeu)], ..Default::default() }),
                Err(e) => {
                    // Avant la marque : rien n'a bougé, l'ancienne ligne revient. Après : la reprise finira la remise.
                    if ligne.en_cours.is_none() {
                        revenir(p.jeu, &mut ligne, ancienne, a_rejouer_avant, false);
                    }
                    Err(e)
                }
            }
        }
        Some((action, relus)) => {
            if ids_sans(&reste, "") != ids_sans(relus, "") || action.sous_jeu != p.sous_jeu {
                return Err(Erreur::Refus(LIGNE_CHANGEE.into()));
            }
            ligne.patchs = relus.to_vec();
            let d = pk::DemandeAppel { jeu: p.jeu, jeu_id: p.jeu_id, action, vu: p.vu, defauts: p.defauts, pret_a_ecrire: p.pret_a_ecrire };
            let r = pk::appeler_ligne(&d, &mut ligne, abri, outil, archive, lanceur);
            if !matches!(&r, Ok(f) if f.reussi) {
                revenir(p.jeu, &mut ligne, ancienne, a_rejouer_avant, r.is_ok());
            }
            r
        }
    }
}

/// Le bilan d'un appel pour l'interface.
pub fn resultat_de(fin: pk::FinAppel, steam: bool) -> ResultatKh {
    if fin.reussi {
        return ResultatKh { fait: true, ..Default::default() };
    }
    ResultatKh { fait: false, message: Some(pk::message_echec(fin.code.unwrap_or(""), steam).to_string()), ecran: fin.ecran, a_activer: None }
}

// ---------------------------------------------------------------------------------------------------------------
// 5. Les commandes.
// ---------------------------------------------------------------------------------------------------------------

/// L'archive d'un patch déjà sur le PC (taille seulement : jamais 5 Go relus pour un affichage).
fn archive_deja_la(dossier_profil: &Path, garde: &Path, m: &nr::ModLocal, p: &pk::PatchPose, extension: &str) -> bool {
    let Some(nom) = pk::nom_patch(p, extension) else { return false };
    let f = super::mods_pc::dossier_de_travail(dossier_profil, garde, Some(m)).join(nom);
    std::fs::metadata(&f).is_ok_and(|x| x.is_file() && x.len() == p.taille_octets)
}

/// Le dossier réservé du profil (archives des patchs réservés).
fn dossier_reserve(dossier_profil: &Path) -> PathBuf {
    dossier_profil.join(super::mods_pc::DOSSIER_JEUX_NEXUS).join("telechargements")
}

/// L'outil à installer (absent, ou interrompu : refus) ; déjà posé : `None`.
fn outil_a_installer(o: &nr::OutilNexus, garde: &Path, op: Option<&crate::mods::OutilsPc>) -> Resultat<Option<OutilKhVu>> {
    let g = crate::mods::garde_de_l_outil(o, garde, op)?;
    Ok((crate::mods::besoin_outil(g, o, false)? != crate::mods::BesoinOutil::Rien).then(|| OutilKhVu {
        cle: o.cle.clone(),
        nom: o.nom.trim().chars().take(80).collect(),
        revision: o.revision.clone(),
        taille_octets: o.fichier.taille_octets,
        place_octets: o.place_disque_octets,
    }))
}

/// LE VERROU, côté réseau : le mod local ouvert par le registre ([`local_kh_posable`]) PUIS, seulement alors, son plan
/// demandé à Firehouse et revérifié ([`analyser_plan_kh`]). Une sorte fermée : refus SANS AUCUN appel au plan.
/// `_preparer`, `_poser`, `_langue`, `_integrite` et le suivi Steam passent tous par ici.
pub async fn plan_kh_verrouille(
    relais: &nr::Relais<'_>,
    dossier_profil: &Path,
    domaine: &str,
    mod_local: &str,
    registre: &nr::RegistreOutils,
    version: &nr::VersionJeu,
    revision: Option<&str>,
) -> Resultat<(nr::ModLocal, PlanKh)> {
    let local = local_kh_posable(dossier_profil, domaine, mod_local, registre)?;
    let r = relais.plan_cible(domaine, &nr::Cible::Local { mod_local: mod_local.into() }, None, &[], revision, version).await?;
    let plan = analyser_plan_kh(&r, &local, registre)?;
    Ok((local, plan))
}

/// Le registre, le mod local ouvert et son plan revérifié (le plan n'est demandé QUE si le registre ouvre la sorte).
async fn plan_ouvert(s: &crate::noyau::Session, relais: &nr::Relais<'_>, domaine: &str, mod_local: &str, version: &nr::VersionJeu, revision: Option<&str>) -> Resultat<(nr::ModLocal, nr::RegistreOutils, PlanKh)> {
    let registre = super::mods_pc::registre_outils(s, relais).await?;
    let (local, plan) = plan_kh_verrouille(relais, &s.dossier, domaine, mod_local, &registre, version, revision).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    Ok((local, registre, plan))
}

/// La version du jeu pour le relais, d'après son savoir (lu à l'instant).
async fn version_du_jeu(relais: &nr::Relais<'_>, domaine: &str, j: &crate::jeux_pc::JeuPc, dossier: &Path) -> Resultat<nr::VersionJeu> {
    let (_, vu_s) = super::mods_pc::lire_savoir(relais, domaine, Some(crate::mods::Racines::du_systeme(dossier)), super::mods_pc::boutique_nexus(j).as_deref()).await?;
    Ok(nr::VersionJeu { boutique: super::mods_pc::boutique_nexus(j), affichee: None, exe: vu_s.version_exe.clone() })
}

/// L'action d'un patch OUVERT (verrou du registre ET plan prêt) ; sinon le refus.
async fn patch_ouvert(s: &crate::noyau::Session, relais: &nr::Relais<'_>, j: &crate::jeux_pc::JeuPc, dossier: &Path, domaine: &str, mod_local: &str) -> Resultat<pk::PatcherCollection> {
    let version = version_du_jeu(relais, domaine, j, dossier).await?;
    let (_, _, plan) = plan_ouvert(s, relais, domaine, mod_local, &version, None).await?;
    match plan.action {
        ActionKh::Patch(a) => Ok(a),
        ActionKh::Script(_) => Err(hors_regles()),
    }
}

/// Le numéro Steam d'un jeu (son `appid`), s'il vient de Steam.
fn appid_steam(j: &crate::jeux_pc::JeuPc) -> Option<String> {
    j.installation.as_ref()?.boutique.as_ref().filter(|b| b.source == "steam").map(|b| b.cle.clone())
}

/// Les empreintes de l'appmanifest du jeu, lues hors du fil principal.
async fn empreintes_du_jeu(appid: String) -> Vec<EmpreinteManifeste> {
    tauri::async_runtime::spawn_blocking(move || crate::boutiques::dossier_steam().map(|d| empreintes_manifeste(&d, &appid)).unwrap_or_default()).await.unwrap_or_default()
}

/// 📦 Les sortes KH ouvertes par le registre du moment, et l'état des patchs de ce jeu sur ce PC (nombres seulement).
/// Firehouse injoignable : tout reste fermé.
#[tauri::command]
pub async fn mods_pc_kh_ouverts(noyau: State<'_, Noyau>, id: i64, domaine: String, profil: Option<String>) -> Resultat<OuvertsKh> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    let j = noyau.jeu_visible(id).await?;
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let registre = super::mods_pc::registre_outils(&s, &relais).await.ok();
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let (patch_kh, script_lua) = registre.as_ref().map(|r| (sorte_ouverte(SORTE_PATCH, r), sorte_ouverte(SORTE_SCRIPT, r))).unwrap_or_default();
    let dossier = j.installation.as_ref().filter(|i| i.fichier_du_jeu.is_none()).map(|i| PathBuf::from(&i.dossier)).filter(|d| d.is_dir());
    let garde = garde_mods(&j);
    let d2 = domaine.clone();
    // Besoin 96 : un envoi d'empreintes resté en attente repart (en tâche de fond, jamais bloquant).
    if let Some(d) = &dossier {
        envoyer_originaux_en_attente(&noyau, s.clone(), d.clone(), domaine.clone());
    }
    let mut v = tauri::async_runtime::spawn_blocking(move || {
        let mut v = OuvertsKh::default();
        if let Some(e) = dossier.filter(|_| pk::sous_jeu_connu(&d2)).and_then(|d| pk::etat_sous_jeu(&d, &d2).ok()) {
            (v.patchs, v.a_rejouer, v.interrompu, v.restes_octets) = (e.patchs, e.a_rejouer, e.interrompu, e.restes_octets);
        }
        v.a_activer = garde
            .map(|g| crate::mods::installes_dans(&g).into_iter().filter(|m| m.etat == "installe" && m.domaine.as_deref() == Some(d2.as_str()) && !m.a_activer.is_empty()).filter_map(|m| m.mod_local).collect())
            .unwrap_or_default();
        v
    })
    .await
    .unwrap_or_default();
    (v.patch_kh, v.script_lua) = (patch_kh, script_lua);
    Ok(v)
}

/// 📦 Prépare l'accord d'un patch ou d'un script : fermé (le motif, SANS appel au plan tant que le registre ne sert pas
/// l'outil), ou prêt (taille, place du jeu et de la garde, durée, avertissements, outil à installer, ce qui reste à
/// faire).
#[tauri::command]
pub async fn mods_pc_kh_preparer(app: AppHandle, noyau: State<'_, Noyau>, id: i64, domaine: String, mod_local: String, profil: Option<String>) -> Resultat<PreparationKh> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    super::mods_pc::refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let registre = super::mods_pc::registre_outils(&s, &relais).await?;
    // Fermé : dit tout de suite, sans lire le savoir ni le plan.
    if let Err(e) = local_kh_posable(&s.dossier, &domaine, &mod_local, &registre) {
        return match e {
            Erreur::Refus(message) => Ok(PreparationKh::Ferme { message }),
            e => Err(e),
        };
    }
    let PourMod { j, dossier, garde, steam, epic } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    let racines = crate::mods::Racines::du_systeme(&dossier);
    let (_, vu_s) = super::mods_pc::lire_savoir(&relais, &domaine, Some(racines), super::mods_pc::boutique_nexus(&j).as_deref()).await?;
    if !vu_s.utilisable() {
        return Ok(PreparationKh::Ferme { message: vu_s.motif_sans_pose() });
    }
    let version = nr::VersionJeu { boutique: super::mods_pc::boutique_nexus(&j), affichee: None, exe: vu_s.version_exe.clone() };
    let (local, plan) = match plan_kh_verrouille(&relais, &s.dossier, &domaine, &mod_local, &registre, &version, None).await {
        Ok(x) => x,
        Err(Erreur::Refus(message)) => {
            noyau.journaliser(&format!("mod local {domaine} : plan KH fermé"));
            return Ok(PreparationKh::Ferme { message });
        }
        Err(e) => return Err(e),
    };
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let o = registre.outil(&plan.cle_outil).ok_or_else(ferme)?;
    let op = outils_pc(&app).ok();
    let outil = outil_a_installer(o, &garde, op.as_ref())?;
    let archive_la = match &plan.action {
        ActionKh::Patch(a) => archive_deja_la(&s.dossier, &garde, &local, &pk::patch_pose(&a.patch, &s.profil.id, local.reserve()), &a.extension),
        ActionKh::Script(_) => false,
    };
    let meme = meme_disque(&dossier, &super::mods_pc::dossier_de_travail(&s.dossier, &garde, Some(&local)));
    let appid = appid_steam(&j);
    let (buildid, epic) = (steam.clone().flatten(), epic.is_some());
    let (plan2, reserve) = (plan.clone(), local.reserve());
    let p = tauri::async_runtime::spawn_blocking(move || {
        let sous_jeu = match &plan2.action {
            ActionKh::Patch(a) => a.sous_jeu.clone(),
            ActionKh::Script(_) => domaine.clone(),
        };
        let vu = pk::version_du_sous_jeu(&dossier, &sous_jeu, buildid);
        preparer_kh(&dossier, &plan2, &local, &vu, archive_la, outil, appid, epic, meme)
    })
    .await
    .map_err(|_| Erreur::Disque("La préparation s'est arrêtée brutalement.".into()))?;
    match p {
        Ok(p) => {
            noyau.journaliser(&format!("mod local {} : plan KH prêt, révision {}", id_journal(&mod_local, reserve), plan.revision_plan));
            Ok(PreparationKh::Pret(p))
        }
        Err(Erreur::Refus(message)) => Ok(PreparationKh::Ferme { message }),
        Err(e) => Err(e),
    }
}

/// La langue choisie par la personne (les deux conviennent), gardée pour ce PC.
#[tauri::command]
pub async fn mods_pc_kh_langue(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_local: String, langue: String, profil: Option<String>) -> Resultat<()> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    if !pk::LANGUES.contains(&langue.as_str()) {
        return Err(Erreur::Refus(pk::LANGUE_INTROUVABLE.into()));
    }
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let PourMod { j, dossier, .. } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let a = patch_ouvert(&s, &relais, &j, &dossier, &domaine, &mod_local).await?;
    let _occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    let l2 = langue.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut ligne = pk::lire_ligne(&dossier, &a.sous_jeu)?.unwrap_or_else(|| pk::nouvelle_ligne(&a.sous_jeu));
        pk::retenir_langue(&dossier, &mut ligne, &a.choix, &a.cibles, &l2)
    })
    .await
    .map_err(|_| Erreur::Disque("Le choix de la langue s'est arrêté brutalement.".into()))??;
    noyau.journaliser(&format!("jeu {id} : patchs KH {domaine}, langue {langue} gardée pour ce PC"));
    Ok(())
}

/// 🛠 Le suivi de la vérification Steam : `debut` (juste AVANT d'ouvrir `steam://validate`) relève l'appmanifest du jeu
/// — seulement si la sorte `patch_kh` est OUVERTE (verrou du registre et plan prêt) ; ensuite, toutes les 3 s,
/// l'interface relit l'état (« ⏳ Steam vérifie… », « ✅ Steam a fini »). Lecture seule : rien n'est écrit.
#[tauri::command]
pub async fn mods_pc_kh_suivre_steam(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_local: String, debut: bool, profil: Option<String>) -> Resultat<EtatSuiviSteam> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let j = noyau.jeu_visible(id).await?;
    let appid = appid_steam(&j).ok_or_else(|| Erreur::Refus(INTEGRITE_SANS_BOUTIQUE.into()))?;
    if debut {
        let PourMod { j, dossier, .. } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
        let relais = nr::Relais::nouveau(client_relais(&s)?);
        patch_ouvert(&s, &relais, &j, &dossier, &domaine, &mod_local).await?;
    }
    let vu = empreintes_du_jeu(appid.clone()).await;
    let cle = (s.profil.id.clone(), id);
    let mut suivis = SUIVIS_STEAM.lock().unwrap_or_else(|e| e.into_inner());
    if debut {
        // Le journal de Steam (seule trace fiable d'une vérification, mesuré le 30/12) : lu depuis sa taille actuelle.
        let journal = crate::boutiques::dossier_steam().map(|d| chemin_journal_steam(&d));
        let suivi = SuiviSteam::nouveau(vu, secondes());
        suivis.insert(cle, match journal { Some(c) => suivi.avec_journal(c), None => suivi });
        return Ok(EtatSuiviSteam::Attente { secondes: 0, repli_permis: false });
    }
    let suivi = suivis.get_mut(&cle).ok_or_else(|| Erreur::Refus(STEAM_PAS_VERIFIE.into()))?;
    suivi.relire_journal(&appid);
    // Besoin 96 : au premier « fini » vu, la taille et la date des fichiers de cible sont relevées (lecture seule).
    let dossier = j.installation.as_ref().filter(|i| i.fichier_du_jeu.is_none()).map(|i| PathBuf::from(&i.dossier));
    let relever = || dossier.as_deref().map(|d| pk::relever_apres_verification(d, &domaine)).unwrap_or_default();
    Ok(suivi.observer_avec(&vu, secondes(), &relever))
}

/// « C'est fini » : la personne a fait vérifier les fichiers du jeu par sa boutique. Refusé si la sorte `patch_kh` n'est
/// pas ouverte (rien n'est écrit tant que c'est fermé). Steam : accepté seulement si le suivi a vu l'appmanifest changer
/// puis Steam finir (ou, `forcer`, après 10 min sans changement : second oui qui dit le risque), et le jeu prêt
/// (`StateFlags`). Epic : son lanceur ne laisse aucune trace lisible, la parole de la personne fait foi (dit dans le
/// texte). Frogtend ne prouve PAS que les fichiers sont d'origine : il croit la boutique.
#[tauri::command]
pub async fn mods_pc_kh_integrite(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_local: String, forcer: Option<bool>, profil: Option<String>) -> Resultat<()> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    if !pk::sous_jeu_connu(&domaine) {
        return Err(Erreur::Refus(PAS_POSE.into()));
    }
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    // Steam relu À L'INSTANT (`steam_pret_a_ecrire` : `StateFlags` installé et rien en cours, jeu fermé).
    let PourMod { j, dossier, steam, epic, .. } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    if steam.is_none() && epic.is_none() {
        return Err(Erreur::Refus(INTEGRITE_SANS_BOUTIQUE.into()));
    }
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    patch_ouvert(&s, &relais, &j, &dossier, &domaine, &mod_local).await?;
    let mut par = pk::ParIntegrite::Personne;
    let mut releve = Vec::new();
    if let Some(appid) = appid_steam(&j) {
        let vu = empreintes_du_jeu(appid.clone()).await;
        let cle = (s.profil.id.clone(), id);
        let mut suivis = SUIVIS_STEAM.lock().unwrap_or_else(|e| e.into_inner());
        let relever = || pk::relever_apres_verification(&dossier, &domaine);
        if let Some(suivi) = suivis.get_mut(&cle) {
            suivi.relire_journal(&appid);
        }
        if accepter_integrite_avec(suivis.get_mut(&cle), &vu, secondes(), forcer.unwrap_or(false), &relever)? {
            par = pk::ParIntegrite::Steam;
            // Le relevé du PREMIER « fini » vu (jamais celui du clic).
            releve = suivis.get(&cle).and_then(|s| s.releve_fini.clone()).unwrap_or_default();
        }
        suivis.remove(&cle);
    }
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    let _occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    let (d2, quand) = (domaine.clone(), crate::noyau::maintenant());
    tauri::async_runtime::spawn_blocking(move || {
        let vu = pk::version_du_sous_jeu(&dossier, &d2, steam.flatten());
        let mut ligne = pk::lire_ligne(&dossier, &d2)?.unwrap_or_else(|| pk::nouvelle_ligne(&d2));
        // Besoin 96 : une vérification Steam vue en entier, avec le relevé des fichiers fait à son premier « fini ».
        match par {
            pk::ParIntegrite::Steam => pk::confirmer_integrite_steam(&dossier, &mut ligne, &vu, &quand, secondes(), releve),
            _ => pk::confirmer_integrite_par(&dossier, &mut ligne, &vu, &quand, secondes(), par, Vec::new()),
        }
    })
    .await
    .map_err(|_| Erreur::Disque("La confirmation s'est arrêtée brutalement.".into()))??;
    noyau.journaliser(&format!("jeu {id} : patchs KH {domaine}, intégrité confirmée{}", if forcer.unwrap_or(false) { " (repli des 10 minutes)" } else { "" }));
    Ok(())
}

/// Besoin 96 : la clé de la lecture des références — la FileVersion de l'exe (lue par `version`) et la langue (celle
/// gardée, ou la seule possible ; deux possibles et rien de gardé : `None`).
pub fn cle_de_lecture(jeu: &Path, a: &pk::PatcherCollection, version: &dyn Fn() -> Option<String>) -> Option<(String, String)> {
    let ligne = pk::lire_ligne(jeu, &a.sous_jeu).ok()?.unwrap_or_else(|| pk::nouvelle_ligne(&a.sous_jeu));
    let langue = match pk::choisir_langue(jeu, &a.choix, &a.cibles, ligne.langue.as_deref()).ok()? {
        pk::ChoixLangue::Choisie { langue } => langue,
        pk::ChoixLangue::AChoisir { .. } => return None,
    };
    Some((version()?, langue))
}

/// Ce qui a été lu chez Firehouse pour une reconnaissance (et la clé qui a servi).
pub struct Lecture {
    pub buildid: Option<String>,
    pub version: String,
    pub langue: String,
    pub refs: Vec<crate::originaux_kh::Reference>,
}

/// Besoin 96 : la reconnaissance elle-même, jeu occupé (bloquante). Seulement quand la vérification est DUE (jamais
/// par-dessus une confirmation fraîche qui couvre ces fichiers, ni des originaux gardés) et si la version de l'exe,
/// RELUE ici, est encore celle de la lecture ; puis chaque fichier `sure` et identique. `true` : notée « par
/// Firehouse ».
pub fn reconnaitre_bloquant(jeu: &Path, a: &pk::PatcherCollection, lu: &Lecture, quand: &str, maintenant: u64, version: &dyn Fn() -> Option<String>) -> Resultat<bool> {
    let vu = pk::version_du_sous_jeu(jeu, &a.sous_jeu, lu.buildid.clone());
    let mut ligne = pk::lire_ligne(jeu, &a.sous_jeu)?.unwrap_or_else(|| pk::nouvelle_ligne(&a.sous_jeu));
    let due = match pk::etat_originaux_a(&ligne, &a.cibles, &vu, maintenant) {
        pk::EtatOriginaux::IntegriteAVerifier => true,
        pk::EtatOriginaux::VersionChangee => !(integrite_fraiche(&ligne, &vu) && pk::confirmation_couvre(&ligne, &pk::fichiers_de(&cibles_avec(&ligne, &a.cibles)))),
        _ => false,
    };
    if !due || version().as_deref() != Some(lu.version.as_str()) {
        return Ok(false);
    }
    let mut avec_langue = ligne.clone();
    avec_langue.langue = Some(lu.langue.clone());
    let Some(sures) = reconnaitre_par_references(jeu, &avec_langue, a, &lu.refs) else { return Ok(false) };
    if ligne.langue.is_none() {
        pk::retenir_langue(jeu, &mut ligne, &a.choix, &a.cibles, &lu.langue)?;
    }
    pk::confirmer_integrite_par(jeu, &mut ligne, &vu, quand, maintenant, pk::ParIntegrite::Firehouse, sures)?;
    Ok(true)
}

/// 🔎 Besoin 96 (contrat 1.79 § F.9) : AVANT de demander « Vérifier l'intégrité », les empreintes de référence de
/// Firehouse sont lues ; si CHAQUE fichier d'origine voulu y est `sure` et vaut, sur le disque et recalculé à l'instant,
/// sa taille et son sha256, la confirmation d'intégrité est notée « par Firehouse » — liée à ces empreintes, que chaque
/// copie d'original exigera, avec la même durée (6 heures, une seule copie). Sinon (`desaccord`, rien, 404, panne, un
/// seul écart) : `false`, et le parcours d'aujourd'hui (la vérification par la boutique). Rien n'est noté tant que
/// l'outil n'est pas ouvert (verrou du registre et plan prêt).
#[tauri::command]
pub async fn mods_pc_kh_reconnaitre(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_local: String, profil: Option<String>) -> Resultat<bool> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    if !pk::sous_jeu_connu(&domaine) {
        return Err(Erreur::Refus(PAS_POSE.into()));
    }
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let PourMod { j, dossier, steam, epic, .. } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    let Some(boutique) = boutique_originaux(steam.is_some(), epic.is_some()) else { return Ok(false) };
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let a = patch_ouvert(&s, &relais, &j, &dossier, &domaine, &mod_local).await?;
    if a.sous_jeu != domaine {
        return Ok(false);
    }
    // La clé de la lecture : le buildid Steam, la FileVersion de l'exe du sous-jeu et la langue (gardée, ou la seule).
    let buildid = steam.clone().flatten();
    let Some(bid) = crate::originaux_kh::buildid_de(buildid.as_deref()) else { return Ok(false) };
    let (d2, a2) = (dossier.clone(), a.clone());
    let cle = tauri::async_runtime::spawn_blocking(move || cle_de_lecture(&d2, &a2, &|| crate::originaux_kh::version_fichier_du_sous_jeu(&d2, &a2.sous_jeu))).await.ok().flatten();
    let Some((version, langue)) = cle else { return Ok(false) };
    let Some(code) = crate::originaux_kh::code_de(&langue) else { return Ok(false) };
    let refs = match crate::originaux_kh::references(client_relais(&s)?, &domaine, boutique, Some(bid), &version, code).await {
        Ok(Some(r)) => r,
        Ok(None) => return Ok(false),
        Err(e) => {
            noyau.journaliser(&format!("jeu {id} : patchs KH {domaine}, empreintes d'origine pas lues (code {})", crate::retours_pose::code_de(&e)));
            return Ok(false);
        }
    };
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    let _occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    let (d2, quand) = (dossier.clone(), crate::noyau::maintenant());
    let lu = Lecture { buildid, version, langue, refs };
    let reconnu = tauri::async_runtime::spawn_blocking(move || {
        let sj = a.sous_jeu.clone();
        reconnaitre_bloquant(&d2, &a, &lu, &quand, secondes(), &|| crate::originaux_kh::version_fichier_du_sous_jeu(&d2, &sj))
    })
    .await
    .map_err(|_| Erreur::Disque("La comparaison des fichiers d'origine s'est arrêtée brutalement.".into()))??;
    noyau.journaliser(&format!("jeu {id} : patchs KH {domaine}, fichiers d'origine {}", if reconnu { "reconnus par les empreintes de Firehouse" } else { "pas reconnus par Firehouse (vérification par la boutique)" }));
    Ok(reconnu)
}

/// « Annuler » pendant ⏳ : arrête le téléchargement suivi (sans effet pendant l'appel de l'outil, qui ne s'interrompt
/// pas). `true` : un téléchargement en cours a été prévenu.
#[tauri::command]
pub async fn mods_pc_kh_annuler(noyau: State<'_, Noyau>, id: i64, suivi: u32, profil: Option<String>) -> Resultat<bool> {
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    Ok(annuler_suivi(&s.profil.id, id, suivi))
}

/// 📦 Pose un patch KH ou un script `.lua` (après l'accord, à la révision `revision_plan`) : le plan relu (verrou), la
/// place de la garde contrôlée, l'outil téléchargé s'il est à installer (accepté `cle@revision`), l'archive du mod
/// (annulable : `suivi`), puis — jeu occupé, fermé, parties à l'abri — l'outil installé et le mod posé. Aucun retour
/// de pose.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_kh_poser(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    mod_local: String,
    revision_plan: String,
    outils_acceptes: Option<Vec<String>>,
    risque_accepte: Option<bool>,
    suivi: u32,
    profil: Option<String>,
) -> Resultat<ResultatKh> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let PourMod { j, dossier, garde, steam, epic } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    super::mods_pc::refuser_si_pose_manuelle(&s, id, &domaine)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let racines = crate::mods::Racines::du_systeme(&dossier);
    let (savoir, vu_s) = super::mods_pc::lire_savoir(&relais, &domaine, Some(racines.clone()), super::mods_pc::boutique_nexus(&j).as_deref()).await?;
    risque_mod_avec_savoir(&noyau, id, Ok(savoir.anti_triche_servi().cloned()), risque_accepte.unwrap_or(false)).await?;
    if !vu_s.utilisable() {
        return Err(Erreur::Refus(vu_s.motif_sans_pose()));
    }
    let version = nr::VersionJeu { boutique: super::mods_pc::boutique_nexus(&j), affichee: None, exe: vu_s.version_exe.clone() };
    let (local, registre, plan) = plan_ouvert(&s, &relais, &domaine, &mod_local, &version, Some(&revision_plan)).await?;
    if plan.revision_plan != revision_plan {
        return Err(crate::mods::code("plan_change", Erreur::Conflit(pk::NOUVEL_ACCORD.into())));
    }
    let journal_id = id_journal(&mod_local, local.reserve()).to_string();
    let o = registre.outil(&plan.cle_outil).cloned().ok_or_else(ferme)?;
    let op = outils_pc(&app).ok();
    let arret = ArretSuivi::prendre(&s.profil.id, id, suivi);
    let progres = suivi_mod(&app, suivi);
    let outil_vu = outil_a_installer(&o, &garde, op.as_ref())?;
    // La place des disques où vont les archives (la garde, ou le dossier réservé du profil), AVANT tout téléchargement.
    let travail = super::mods_pc::dossier_de_travail(&s.dossier, &garde, Some(&local));
    verifier_place_avant(&travail, local.fichier.as_ref().map(|f| f.taille_octets).unwrap_or(0))?;
    if let Some(ov) = &outil_vu {
        verifier_place_avant(&garde.join("telechargements"), ov.taille_octets)?;
    }
    // L'outil : téléchargé (et vérifié) seulement s'il est à installer ET accepté à CETTE révision.
    let archive_outil = if outil_vu.is_some() {
        if !outils_acceptes.unwrap_or_default().contains(&format!("{}@{}", o.cle, o.revision)) {
            return Err(Erreur::Conflit(format!("L'outil « {} » a changé chez Firehouse depuis ton accord : relis ce qui sera posé et redis oui.", o.nom.trim())));
        }
        match relais.telecharger_outil(&s.source, &o, &garde.join("telechargements"), &arret.drapeau, &progres).await {
            Ok(a) => Some(a),
            Err(e) => {
                if matches!(&e, Erreur::Conflit(m) if m == nr::OUTIL_CHANGE) {
                    super::mods_pc::oublier_registre(&s.dossier);
                }
                return Err(e);
            }
        }
    } else {
        None
    };
    let (quand, profil_id, dossier_profil) = (crate::noyau::maintenant(), s.profil.id.clone(), s.dossier.clone());
    let est_steam = steam.is_some();
    let epic_la = epic.is_some();
    // Le téléchargement du mod (avant toute occupation, comme une pose ordinaire), puis la ligne relue.
    enum Prepare {
        Patch(pk::PatcherCollection, pk::PatchPose, Vec<pk::PatchPose>),
        Script(lua_kh::PoserFichierSeul, nr::ArchiveObtenue),
    }
    let prepare = match plan.action.clone() {
        ActionKh::Patch(a) => {
            let nouveau = pk::patch_pose(&a.patch, &profil_id, local.reserve());
            pk::telecharger_patch(&relais, &s.source, &domaine, &nouveau, &a.extension, &local, &s.dossier, &garde, &arret.drapeau, &progres).await?;
            let (d2, sj) = (dossier.clone(), a.sous_jeu.clone());
            let posee = tauri::async_runtime::spawn_blocking(move || pk::lire_ligne(&d2, &sj)).await.map_err(|_| Erreur::Disque("La lecture des patchs s'est arrêtée brutalement.".into()))??;
            let autres: Vec<pk::PatchPose> = posee.map(|l| l.patchs).unwrap_or_default().into_iter().filter(|p| p.mod_local != nouveau.mod_local).collect();
            let relus = pk::relire_ligne_chez(&relais, &domaine, &autres, &version).await?;
            Prepare::Patch(a, nouveau, relus)
        }
        ActionKh::Script(a) => {
            let cible = nr::Cible::Local { mod_local: mod_local.clone() };
            let recu = relais.telecharger_archive_de_sorte(&s.source, &domaine, &cible, SORTE_SCRIPT, Some(&local.public), None, &travail, &arret.drapeau, &progres).await?;
            if recu.taille != a.taille_octets || !recu.sha256.eq_ignore_ascii_case(&a.sha256) {
                return Err(crate::mods::code("sha_different", Erreur::Conflit(lua_kh::SCRIPT_RECU_DIFFERENT.into())));
            }
            Prepare::Script(a, recu)
        }
    };
    // Les téléchargements sont finis : plus d'annulation possible (l'interface le dit, avec la durée maximale).
    drop(arret);
    progres("installation", 0, 0);
    let admin = noyau.est_admin().await;
    let nom_manifeste = super::mods_pc::noms_pour_le_manifeste(&local.nom, "", None, Some(&local), None, admin).0;
    // Le jeu occupé d'un seul tenant, fermé, ses parties à l'abri, puis revérifié fermé (l'abri a pu durer).
    let _occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    let abri = pk::AbriFait::faire(&noyau, id, est_steam).await?;
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé depuis ton accord : rien n'est installé.".into()));
    }
    boutique_inchangee(&j, &dossier, &steam, &epic)?;
    let (d2, g2, dom2, rev2, cle_outil) = (dossier.clone(), garde.clone(), domaine.clone(), revision_plan.clone(), plan.cle_outil.clone());
    let fourni = archive_outil.as_ref().map(|a| crate::mods::OutilFourni { outil: o.clone(), archive: Some(a.chemin.clone()) });
    let (buildid, version_epic, version_jeu) = (steam.clone().flatten(), epic.clone().flatten(), vu_s.version_exe.clone());
    let j2 = j.clone();
    let p2 = progres.clone();
    let jid2 = journal_id.clone();
    let r = tauri::async_runtime::spawn_blocking(move || -> Resultat<(ResultatKh, Vec<String>)> {
        let mut suivi = crate::mods::SuiviPose::default();
        match prepare {
            Prepare::Patch(a, nouveau, relus) => {
                let op = op.ok_or_else(|| Erreur::Refus(crate::mods::SANS_DOSSIER_OUTILS.into()))?;
                if let Some(f) = &fourni {
                    crate::mods::installer_outil_pc_seul(&op, f, false, &dom2, &quand, &mut suivi, &p2)?;
                }
                let vu = pk::version_du_sous_jeu(&d2, &a.sous_jeu, buildid);
                let defauts = pk::candidats_du_systeme();
                let pret = || reprise_permise(&j2, &d2, false);
                let (commun, reserve) = (g2.join("telechargements"), dossier_reserve(&dossier_profil));
                let archive = |p: &pk::PatchPose| pk::chemin_archive(p, &a.extension, &commun, &profil_id, &reserve);
                let outil = || pk::outil_pc_intact(&op, pk::CLE_OUTIL);
                let pose = PosePatch { jeu: &d2, jeu_id: id, action: &a, vu: &vu, nouveau, relus: &relus, defauts: &defauts, pret_a_ecrire: &pret, boutique: boutique_originaux(est_steam, epic_la) };
                let fin = poser_patch_bloquant(&pose, abri, &outil, &archive, &crate::mods_construction::LanceurDialogueReel)?;
                let journal = fin.journal.clone();
                Ok((resultat_de(fin, est_steam), journal))
            }
            Prepare::Script(a, recu) => {
                if let Some(f) = fourni {
                    let d = crate::mods::DemandeNexus { domaine: dom2.clone(), outils: vec![f], quand: quand.clone(), steam_buildid: buildid, version_epic, version_jeu, outils_pc: op, ..Default::default() };
                    crate::mods::installer_outils_seuls(&racines, &g2, &savoir, &d, &mut suivi, &p2)?;
                }
                let sv = crate::mods::verifier_savoir(&savoir)?;
                let sp = lua_kh::ScriptAPoser { action: &a, domaine: &dom2, mod_nom: &nom_manifeste, cle_outil: &cle_outil, quand: &quand, revision_plan: Some(&rev2) };
                let pose = lua_kh::poser_script_lua(&racines, &g2, id, abri, &sv.racines, &sv.ne_jamais_ecraser, &recu.chemin, &sp);
                let _ = recu.retirer_apres_pose(pose.is_ok());
                let pose = pose?;
                Ok((ResultatKh { fait: true, a_activer: pose.a_activer.map(String::from), ..Default::default() }, vec![format!("script {jid2} posé")]))
            }
        }
    })
    .await
    .map_err(|_| Erreur::Disque("La pose s'est arrêtée brutalement.".into()))?;
    if let Some(a) = &archive_outil {
        let _ = a.retirer_apres_pose(r.is_ok());
    }
    match &r {
        Ok((res, journal)) => noyau.journaliser(&format!("mod local {journal_id} : pose KH {}, jeu {id}, révision {revision_plan} ({})", if res.fait { "faite" } else { "pas faite" }, journal.join(", "))),
        Err(e) => noyau.journaliser(&format!("mod local {journal_id} : pose KH refusée, jeu {id} (code {})", crate::retours_pose::code_de(e))),
    }
    // Besoin 96 : les empreintes des originaux gardés (même si l'appel n'a pas abouti : la copie est faite AVANT lui).
    envoyer_originaux_en_attente(&noyau, s.clone(), dossier.clone(), domaine.clone());
    r.map(|(res, _)| res)
}

/// L'action d'un patch qui reste, d'après son plan RELU passé par [`analyser_plan_kh`] (clé de l'outil servie,
/// `mod_local`, archive de la liste gardée). `m` absent (un patch réservé d'un autre profil, hors de la liste de
/// celui-ci) : `None`, son rang seul est relu ([`pk::rang_relu`]).
pub fn action_rejeu(r: &nr::ReponsePlan, m: Option<&nr::ModLocal>, registre: &nr::RegistreOutils) -> Option<Resultat<(pk::PatcherCollection, Option<nr::DureeEstimee>)>> {
    let m = m?;
    Some(analyser_plan_kh(r, m, registre).and_then(|p| match p.action {
        ActionKh::Patch(a) => Ok((a, p.duree)),
        ActionKh::Script(_) => Err(hors_regles()),
    }))
}

/// La ligne à rejouer après un retrait : l'action (d'un plan revérifié), les patchs qui restent (rangs relus), ceux dont
/// l'archive manque (à retélécharger, après l'accord chiffré), et la durée estimée de l'appel.
struct Rejeu {
    action: pk::PatcherCollection,
    relus: Vec<pk::PatchPose>,
    manquants: Vec<(pk::PatchPose, nr::ModLocal)>,
    duree: Option<nr::DureeEstimee>,
}

/// Où ira VRAIMENT chaque archive à retélécharger (le dossier du profil pour un patch réservé, la garde sinon), et la
/// place qu'il y faut, par dossier.
pub fn places_des_archives(dossier_profil: &Path, garde: &Path, manquants: &[(pk::PatchPose, nr::ModLocal)]) -> Vec<(PathBuf, u64)> {
    let mut l: Vec<(PathBuf, u64)> = Vec::new();
    for (p, m) in manquants {
        let d = super::mods_pc::dossier_de_travail(dossier_profil, garde, Some(m));
        match l.iter_mut().find(|(x, _)| *x == d) {
            Some((_, n)) => *n = n.saturating_add(p.taille_octets),
            None => l.push((d, p.taille_octets)),
        }
    }
    l
}

impl Rejeu {
    fn a_telecharger(&self) -> u64 {
        self.manquants.iter().map(|(p, _)| p.taille_octets).sum()
    }
}

/// Prépare le rejeu d'une ligne sans le patch retiré (seulement si Firehouse sert l'outil) : rien n'est téléchargé.
async fn preparer_rejeu(s: &crate::noyau::Session, relais: &nr::Relais<'_>, j: &crate::jeux_pc::JeuPc, dossier: &Path, garde: &Path, domaine: &str, reste: &[pk::PatchPose]) -> Resultat<Rejeu> {
    let registre = super::mods_pc::registre_outils(s, relais).await?;
    if !sorte_ouverte(SORTE_PATCH, &registre) {
        return Err(Erreur::Refus(OUTIL_PAS_SERVI.into()));
    }
    let version = version_du_jeu(relais, domaine, j, dossier).await?;
    let gardes = super::mods_pc::lire_locaux_gardes(&s.dossier, domaine).map(|(l, _)| l).unwrap_or_default();
    let mut action: Option<(pk::PatcherCollection, Option<nr::DureeEstimee>)> = None;
    let mut relus = Vec::with_capacity(reste.len());
    for p in reste {
        let r = relais.plan_cible(domaine, &nr::Cible::Local { mod_local: p.mod_local.clone() }, None, &[], None, &version).await;
        if let Ok(plan) = &r {
            if matches!(plan, nr::ReponsePlan::Pret(_)) {
                if let Some(a) = action_rejeu(plan, gardes.iter().find(|m| m.mod_local == p.mod_local), &registre) {
                    let a = a?;
                    action.get_or_insert(a);
                }
            }
        }
        relus.push(pk::PatchPose { rang: pk::rang_relu(p, r)?, ..p.clone() });
    }
    let (action, duree) = action.ok_or_else(|| Erreur::Refus(pk::PATCH_INDISPONIBLE.into()))?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé.".into()));
    }
    let commun = garde.join("telechargements");
    let mut manquants = Vec::new();
    for p in &relus {
        if pk::chemin_archive(p, &action.extension, &commun, &s.profil.id, &dossier_reserve(&s.dossier)).is_some() {
            continue;
        }
        let m = gardes.iter().find(|m| m.mod_local == p.mod_local && (p.profil == s.profil.id || !m.reserve())).ok_or_else(|| Erreur::Refus(pk::PATCH_AUTRE_PROFIL.into()))?;
        manquants.push((p.clone(), m.clone()));
    }
    Ok(Rejeu { action, relus, manquants, duree })
}

/// Ce que le retrait d'un patch demande avant le oui : les archives à retélécharger (octets) et la durée estimée de
/// l'appel de l'outil.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct RetraitKhVu {
    /// D'autres patchs restent : la ligne est rejouée par l'outil.
    pub rejeu: bool,
    pub a_telecharger_octets: u64,
    pub duree_estimee_s: Option<nr::DureeEstimee>,
}

/// La ligne de patchs de ce jeu (aucune pour un autre domaine).
async fn ligne_du_jeu(dossier: &Path, domaine: &str) -> Resultat<Option<pk::LigneKh>> {
    let (d2, dom2) = (dossier.to_path_buf(), domaine.to_string());
    tauri::async_runtime::spawn_blocking(move || if pk::sous_jeu_connu(&dom2) { pk::lire_ligne(&d2, &dom2) } else { Ok(None) })
        .await
        .map_err(|_| Erreur::Disque("La lecture des patchs s'est arrêtée brutalement.".into()))?
}

/// 🗑 Avant le oui d'un retrait : ce qu'il faudra retélécharger (rien ne l'est ici) et la durée de l'appel.
#[tauri::command]
pub async fn mods_pc_kh_retrait_preparer(noyau: State<'_, Noyau>, id: i64, domaine: String, mod_local: String, profil: Option<String>) -> Resultat<RetraitKhVu> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    if !nr::mod_local_valable(&mod_local) {
        return Err(Erreur::Refus(nr::MOD_LOCAL_INVALIDE.into()));
    }
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let PourMod { j, dossier, garde, .. } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    let Some(ligne) = ligne_du_jeu(&dossier, &domaine).await?.filter(|l| l.patchs.iter().any(|p| p.mod_local == mod_local)) else { return Ok(RetraitKhVu::default()) };
    let reste = pk::ligne_apres_retrait(&ligne.patchs, &mod_local)?;
    if reste.is_empty() {
        return Ok(RetraitKhVu::default());
    }
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let r = preparer_rejeu(&s, &relais, &j, &dossier, &garde, &domaine, &reste).await?;
    Ok(RetraitKhVu { rejeu: true, a_telecharger_octets: r.a_telecharger(), duree_estimee_s: r.duree })
}

/// 🗑 Retire un patch KH (la ligne rejouée sans lui ; vide : cibles remises depuis l'original) ou un script `.lua`
/// (seulement s'il vaut encore notre empreinte). Une archive à retélécharger : seulement avec l'accord chiffré
/// (`telechargement_accepte` = la taille annoncée par [`mods_pc_kh_retrait_preparer`]), annulable (`suivi`).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mods_pc_kh_retirer(
    app: AppHandle,
    noyau: State<'_, Noyau>,
    id: i64,
    domaine: String,
    mod_local: String,
    telechargement_accepte: Option<u64>,
    suivi: Option<u32>,
    profil: Option<String>,
) -> Resultat<ResultatKh> {
    super::mods_pc::verifier_domaine_pc(&domaine)?;
    if !nr::mod_local_valable(&mod_local) {
        return Err(Erreur::Refus(nr::MOD_LOCAL_INVALIDE.into()));
    }
    let s = noyau.session().await?;
    super::mods_pc::meme_profil(&s, &profil)?;
    let PourMod { j, dossier, garde, steam, epic } = jeu_pour_un_mod_avec(&noyau, id, false).await?;
    let _travail = super::mods_pc::TravailPc::prendre(&s.dossier, id)?;
    super::mods_pc::refuser_si_pose_manuelle(&s, id, &domaine)?;
    let est_steam = steam.is_some();
    let racines = crate::mods::Racines::du_systeme(&dossier);
    let ligne = ligne_du_jeu(&dossier, &domaine).await?;
    let pose = ligne.as_ref().and_then(|l| l.patchs.iter().find(|p| p.mod_local == mod_local).cloned());
    let Some(pose) = pose else {
        // Un script : son manifeste dans la garde du jeu.
        let cle = crate::mods::cle_local(&domaine, &mod_local);
        if !crate::mods::installes_dans(&garde).iter().any(|m| m.cle == cle) {
            return Err(Erreur::Refus(PAS_POSE.into()));
        }
        let reserve = super::mods_pc::lire_locaux_gardes(&s.dossier, &domaine).and_then(|(l, _)| l.into_iter().find(|m| m.mod_local == mod_local)).is_none_or(|m| m.reserve());
        let _occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
        super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
        let _abri = pk::AbriFait::faire(&noyau, id, est_steam).await?;
        // L'abri a pu durer : le jeu revérifié fermé, le profil toujours le même.
        super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
        if s.est_perimee() {
            return Err(Erreur::Perimee("Le profil a changé : rien n'est retiré.".into()));
        }
        boutique_inchangee(&j, &dossier, &steam, &epic)?;
        let g2 = garde.clone();
        let r = tauri::async_runtime::spawn_blocking(move || lua_kh::retirer_script_lua(&racines, &g2, &cle)).await.map_err(|_| Erreur::Disque("Le retrait s'est arrêté brutalement.".into()))??;
        noyau.journaliser(&format!("mod local {} : script retiré {}", id_journal(&mod_local, reserve), if r.retire { "oui" } else { "non (modifié, laissé)" }));
        return Ok(ResultatKh { fait: r.retire, message: r.laisse.map(String::from), ..Default::default() });
    };
    let journal_id = id_journal(&mod_local, pose.reserve).to_string();
    let ligne = ligne.unwrap_or_default();
    let reste: Vec<pk::PatchPose> = pk::ligne_apres_retrait(&ligne.patchs, &mod_local)?;
    let relais = nr::Relais::nouveau(client_relais(&s)?);
    let op = outils_pc(&app).ok();
    // D'autres patchs restent : la ligne sera REJOUÉE — seulement si Firehouse sert l'outil, chaque plan relu (rangs,
    // action revérifiée) et chaque archive présente (celle d'un patch de ce profil, retéléchargée après l'accord).
    let mut rejeu: Option<(pk::PatcherCollection, Vec<pk::PatchPose>)> = None;
    if !reste.is_empty() {
        let r = preparer_rejeu(&s, &relais, &j, &dossier, &garde, &domaine, &reste).await?;
        accord_retrait(r.a_telecharger(), telechargement_accepte)?;
        let arret = ArretSuivi::prendre(&s.profil.id, id, suivi.unwrap_or(0));
        let progres = suivi_mod(&app, suivi.unwrap_or(0));
        for (dossier_archive, besoin) in places_des_archives(&s.dossier, &garde, &r.manquants) {
            verifier_place_avant(&dossier_archive, besoin)?;
        }
        for (p, m) in &r.manquants {
            pk::telecharger_patch(&relais, &s.source, &domaine, p, &r.action.extension, m, &s.dossier, &garde, &arret.drapeau, &progres).await?;
        }
        drop(arret);
        progres("installation", 0, 0);
        rejeu = Some((r.action, r.relus));
    }
    let _occupe = noyau.occuper_si_libre(id).ok_or_else(|| Erreur::Refus("Le jeu est en cours (partie, téléchargement ou installation) : réessaie après.".into()))?;
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    let abri = pk::AbriFait::faire(&noyau, id, est_steam).await?;
    super::mods_pc::jeu_libre_maintenant(&app, &dossier, id).await?;
    if s.est_perimee() {
        return Err(Erreur::Perimee("Le profil a changé : rien n'est retiré.".into()));
    }
    boutique_inchangee(&j, &dossier, &steam, &epic)?;
    let (profil_id, dossier_profil, m2, d2, g2) = (s.profil.id.clone(), s.dossier.clone(), mod_local.clone(), dossier.clone(), garde.clone());
    let (dom2, j2, buildid) = (domaine.clone(), j.clone(), steam.clone().flatten());
    let r = tauri::async_runtime::spawn_blocking(move || -> Resultat<pk::FinAppel> {
        let vu = pk::version_du_sous_jeu(&d2, &dom2, buildid);
        let defauts = pk::candidats_du_systeme();
        let pret = || reprise_permise(&j2, &d2, false);
        let extension = rejeu.as_ref().map(|(a, _)| a.extension.clone()).unwrap_or_default();
        let (commun, reserve) = (g2.join("telechargements"), dossier_reserve(&dossier_profil));
        let archive = |p: &pk::PatchPose| pk::chemin_archive(p, &extension, &commun, &profil_id, &reserve);
        let outil = || op.as_ref().and_then(|op| pk::outil_pc_intact(op, pk::CLE_OUTIL));
        let reste = rejeu.as_ref().map(|(a, l)| (a, l.as_slice()));
        let rp = RetraitPatch { jeu: &d2, jeu_id: id, sous_jeu: &dom2, mod_local: &m2, vu: &vu, reste, defauts: &defauts, pret_a_ecrire: &pret };
        retirer_patch_bloquant(&rp, abri, &outil, &archive, &crate::mods_construction::LanceurDialogueReel)
    })
    .await
    .map_err(|_| Erreur::Disque("Le retrait s'est arrêté brutalement.".into()))?;
    match &r {
        Ok(f) => noyau.journaliser(&format!("mod local {journal_id} : retrait KH {}, jeu {id} ({})", if f.reussi { "fait" } else { "pas fait" }, f.journal.join(", "))),
        Err(e) => noyau.journaliser(&format!("mod local {journal_id} : retrait KH refusé, jeu {id} (code {})", crate::retours_pose::code_de(e))),
    }
    r.map(|f| resultat_de(f, est_steam))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mods_construction::{Ecoute, FinDialogue, Flux, LanceurDialogue, Reponse};
    use std::ffi::OsString;
    use std::sync::Mutex;
    use std::time::Duration;

    const LOCAUX: &str = include_str!("../../fixtures/nexus179/locaux-kh2fm.json");
    /// Le registre RÉEL d'aujourd'hui (Firehouse 4.157.0) : ni khpcpatchmanager, ni luabackend_*.
    const REGISTRE_AUJOURD_HUI: &str = include_str!("../../fixtures/nexus177/registre-outils-4.157.0.json");
    /// Les outils KH tels que Firehouse les servira une fois ouverts.
    const OUTILS_OUVERTS: &str = include_str!("../../fixtures/nexus179/outils-kh-ouverts.json");
    const PATCH_OUVERT: &str = include_str!("../../fixtures/nexus179/plan-patch-kh2-ouvert-89238d08e12a3c09.json");
    const PATCH_FERME: &str = include_str!("../../fixtures/nexus179/plan-patch-kh2-ferme-89238d08e12a3c09.json");
    const LUA_OUVERT: &str = include_str!("../../fixtures/nexus179/plan-lua-ouvert-0e3bb6ad0c159c72.json");
    const LUA_FERME: &str = include_str!("../../fixtures/nexus179/plan-lua-ferme-0e3bb6ad0c159c72.json");
    const KH2: &str = "kingdomhearts2finalmix";
    /// « Texture HD KH2 » (patch_kh) et « 100% Drop Rate » (script_lua) de la liste réelle.
    const PATCH: &str = "89238d08e12a3c09";
    const SCRIPT: &str = "0e3bb6ad0c159c72";

    fn session(dossier: &Path) -> std::sync::Arc<crate::noyau::Session> {
        crate::noyau::Session::nouvelle(
            crate::profils::ProfilVisible { id: "seb".into(), nom: "seb".into(), protege: false },
            dossier.to_path_buf(),
            crate::source::Source::Simulee,
            crate::ludotheque::Cache::en_memoire().unwrap(),
        )
    }

    fn registre(v: serde_json::Value) -> nr::RegistreOutils {
        serde_json::from_value(v).unwrap()
    }

    /// Les entrées réelles servies par Firehouse 4.157.0 (extrait rangé par clé), en registre.
    fn aujourd_hui() -> nr::RegistreOutils {
        let v: serde_json::Value = serde_json::from_str(REGISTRE_AUJOURD_HUI).unwrap();
        let l: Vec<serde_json::Value> = v.as_object().unwrap().values().cloned().collect();
        registre(serde_json::json!({ "outils": l }))
    }

    fn ouverts() -> nr::RegistreOutils {
        let l: serde_json::Value = serde_json::from_str(OUTILS_OUVERTS).unwrap();
        registre(serde_json::json!({ "outils": l }))
    }

    fn plan(json: &str) -> nr::ReponsePlan {
        nr::lire_plan_cible(&serde_json::from_str(json).unwrap(), KH2, &nr::Cible::Local { mod_local: serde_json::from_str::<serde_json::Value>(json).unwrap()["mod_local"].as_str().unwrap().into() }).unwrap()
    }

    /// La liste réelle gardée pour le profil (comme après « 📦 Gardés par Firehouse »).
    fn liste_gardee(d: &Path) -> Vec<nr::ModLocal> {
        let l = nr::lire_locaux(&serde_json::from_str(LOCAUX).unwrap(), KH2).unwrap();
        super::super::mods_pc::resultat_locaux(&session(d), KH2, Ok(Some(l.clone())), 1_000, &[]).unwrap();
        l
    }

    fn le(l: &[nr::ModLocal], id: &str) -> nr::ModLocal {
        l.iter().find(|m| m.mod_local == id).unwrap().clone()
    }

    #[test]
    fn le_registre_reel_d_aujourd_hui_ne_sert_aucun_outil_kh() {
        let r = aujourd_hui();
        assert!(r.outil("bodyslide").is_some() && r.outil("ue4ss_palworld").is_some(), "le registre réel est lu, ses outils sains");
        assert!(r.outil(pk::CLE_OUTIL).is_none() && lua_kh::CLES_LUABACKEND.iter().all(|c| r.outil(c).is_none()));
        let o = ouverts();
        assert!(o.outil(pk::CLE_OUTIL).is_some(), "khpcpatchmanager (portée pc) est sain tel que servi");
        assert!(lua_kh::CLES_LUABACKEND.iter().all(|c| o.outil(c).is_some()));
    }

    /// LE VERROU : avec le registre réel d'aujourd'hui, rien ne s'ouvre (ni la sorte, ni le plan, même « ouvert ») ; avec
    /// les outils ouverts, un plan `refuse` reste fermé ; seuls l'outil servi ET le plan `pret` ouvrent — et la voie
    /// ordinaire des mods refuse toujours `patcher_collection` et `poser_fichier`.
    #[test]
    fn le_verrou_ne_se_leve_que_si_l_outil_est_servi_et_le_plan_pret() {
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        let (patch, script) = (le(&l, PATCH), le(&l, SCRIPT));
        let ferme = |e: Erreur| matches!(e, Erreur::Refus(m) if m == nr::LOCAL_PLUS_TARD);

        // 1. Aujourd'hui : registre sans les outils.
        let r = aujourd_hui();
        assert!(r.outil("bodyslide").is_some(), "un vrai registre, pas un registre vide");
        assert!(!sorte_ouverte(SORTE_PATCH, &r) && !sorte_ouverte(SORTE_SCRIPT, &r));
        assert!(ferme(local_kh_posable(d.path(), KH2, PATCH, &r).unwrap_err()), "refusé sans appel au plan");
        assert!(ferme(local_kh_posable(d.path(), KH2, SCRIPT, &r).unwrap_err()));
        for (p, m) in [(PATCH_OUVERT, &patch), (LUA_OUVERT, &script), (PATCH_FERME, &patch), (LUA_FERME, &script)] {
            assert!(ferme(analyser_plan_kh(&plan(p), m, &r).unwrap_err()), "même un plan « ouvert » reste fermé sans l'outil au registre");
        }

        // 2. Outils servis, plans encore `refuse` : fermé.
        let o = ouverts();
        assert_eq!(local_kh_posable(d.path(), KH2, PATCH, &o).unwrap().mod_local, PATCH);
        assert_eq!(local_kh_posable(d.path(), KH2, SCRIPT, &o).unwrap().mod_local, SCRIPT);
        assert!(ferme(analyser_plan_kh(&plan(PATCH_FERME), &patch, &o).unwrap_err()));
        assert!(ferme(analyser_plan_kh(&plan(LUA_FERME), &script, &o).unwrap_err()));

        // 3. Outils servis ET plans `pret` : ouvert.
        let pp = analyser_plan_kh(&plan(PATCH_OUVERT), &patch, &o).unwrap();
        assert_eq!((pp.cle_outil.as_str(), pp.revision_plan.as_str()), (pk::CLE_OUTIL, "45f280db"));
        let ActionKh::Patch(a) = &pp.action else { panic!() };
        assert_eq!((a.sous_jeu.as_str(), a.patch.mod_local.as_str()), (KH2, PATCH));
        assert_eq!(pp.duree, Some(nr::DureeEstimee { min: 519, max: 2610 }));
        assert_eq!(pp.avertissements.len(), 2);
        let ps = analyser_plan_kh(&plan(LUA_OUVERT), &script, &o).unwrap();
        assert_eq!(ps.cle_outil, "luabackend_steam");
        assert!(matches!(&ps.action, ActionKh::Script(s) if s.vers == "100% Drop Rate.lua"));

        // 4. Un seul des deux outils servi : seule sa sorte s'ouvre.
        let mut sans_kh = ouverts();
        sans_kh.outils.retain(|x| x.cle != pk::CLE_OUTIL);
        assert!(ferme(local_kh_posable(d.path(), KH2, PATCH, &sans_kh).unwrap_err()));
        assert!(ferme(analyser_plan_kh(&plan(PATCH_OUVERT), &patch, &sans_kh).unwrap_err()));
        assert!(analyser_plan_kh(&plan(LUA_OUVERT), &script, &sans_kh).is_ok());
        let mut sans_lua = ouverts();
        sans_lua.outils.retain(|x| x.cle == pk::CLE_OUTIL);
        assert!(ferme(local_kh_posable(d.path(), KH2, SCRIPT, &sans_lua).unwrap_err()));

        // 5. La voie ordinaire ne les exécute jamais, quel que soit le registre.
        for p in [PATCH_OUVERT, LUA_OUVERT] {
            let v: serde_json::Value = serde_json::from_str(p).unwrap();
            let e = nr::analyser_actions(v["actions"].as_array().unwrap()).unwrap_err();
            assert!(e.to_string().contains("pas encore") || e.to_string().contains("Frogtend"), "{e}");
        }
        assert!(matches!(super::super::mods_pc::local_posable(d.path(), KH2, PATCH, None), Err(Erreur::Refus(m)) if m == nr::LOCAL_PLUS_TARD));
    }

    #[test]
    fn un_plan_ouvert_d_une_autre_forme_est_refuse_en_entier() {
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        let (patch, script, o) = (le(&l, PATCH), le(&l, SCRIPT), ouverts());
        let avec = |json: &str, f: &dyn Fn(&mut serde_json::Value)| {
            let mut v: serde_json::Value = serde_json::from_str(json).unwrap();
            f(&mut v);
            plan(&v.to_string())
        };
        // Une action de plus, une action en moins, l'outil d'une autre sorte, un outil absent du registre.
        assert!(analyser_plan_kh(&avec(PATCH_OUVERT, &|v| v["actions"].as_array_mut().unwrap().push(serde_json::json!({"action": "activer", "valeur": "x"}))), &patch, &o).is_err());
        assert!(analyser_plan_kh(&avec(PATCH_OUVERT, &|v| { v["actions"].as_array_mut().unwrap().remove(0); }), &patch, &o).is_err());
        assert!(analyser_plan_kh(&avec(PATCH_OUVERT, &|v| v["actions"][0]["cle"] = serde_json::json!("luabackend_steam")), &patch, &o).is_err());
        assert!(analyser_plan_kh(&avec(LUA_OUVERT, &|v| v["actions"][0]["cle"] = serde_json::json!("ue4ss_palworld")), &script, &o).is_err());
        // Le patch d'une autre archive que celle de la liste gardée : nouvel accord.
        let mut autre = patch.clone();
        autre.fichier.as_mut().unwrap().sha256 = "0".repeat(64);
        assert!(matches!(analyser_plan_kh(&plan(PATCH_OUVERT), &autre, &o), Err(Erreur::Conflit(_))));
        // Un patch pris pour un script (sorte de la liste gardée) : refus.
        assert!(analyser_plan_kh(&plan(PATCH_OUVERT), &script, &o).is_err());
    }

    /// Les noms d'états envoyés à l'interface sont ceux de `src/lib/api.ts` (leçon du 21/12).
    #[test]
    fn les_etats_envoyes_sont_ceux_de_l_interface() {
        let api = include_str!("../../../src/lib/api.ts");
        let etats = [
            serde_json::to_value(PreparationKh::Ferme { message: String::new() }).unwrap()["etat"].clone(),
            serde_json::to_value(AFaireKh::Rien).unwrap()["quoi"].clone(),
            serde_json::to_value(AFaireKh::Langue { langues: vec![] }).unwrap()["quoi"].clone(),
            serde_json::to_value(AFaireKh::Integrite { steam_appid: None, epic: false }).unwrap()["quoi"].clone(),
            serde_json::to_value(AFaireKh::VersionChangee { steam_appid: None, epic: false }).unwrap()["quoi"].clone(),
            serde_json::to_value(EtatSuiviSteam::Attente { secondes: 0, repli_permis: false }).unwrap()["etat"].clone(),
            serde_json::to_value(EtatSuiviSteam::EnCours { secondes: 0 }).unwrap()["etat"].clone(),
            serde_json::to_value(EtatSuiviSteam::Fini).unwrap()["etat"].clone(),
            serde_json::to_value(EtatSuiviSteam::Introuvable).unwrap()["etat"].clone(),
            serde_json::to_value(EtatSuiviSteam::Expire).unwrap()["etat"].clone(),
        ];
        for e in etats {
            let n = e.as_str().unwrap();
            assert!(api.contains(&format!("'{n}'")), "« {n} » absent de api.ts");
        }
        let p = PretKh { sorte: SORTE_PATCH.into(), revision_plan: "r".into(), telechargement_octets: 1, place_octets: 2, place_garde_octets: 0, duree_estimee_s: None, avertissements: vec![], outil: None, a_faire: AFaireKh::Rien, restes_octets: 0 };
        let v = serde_json::to_value(PreparationKh::Pret(p)).unwrap();
        assert_eq!(v["etat"], "pret");
        assert!(api.contains("'pret'"));
        for champ in ["telechargement_octets", "place_octets", "duree_estimee_s", "a_faire", "restes_octets", "patch_kh", "script_lua", "a_rejouer", "a_activer", "ecran", "place_garde_octets", "repli_permis", "a_telecharger_octets", "rejeu"] {
            assert!(api.contains(champ), "« {champ} » absent de api.ts");
        }
    }

    // ----- La pose et le retrait, par le faux KHPCPatchManager (jamais le vrai) -----

    /// Un faux KHPCPatchManager : pose la question sans fin de ligne, attend le dossier, écrit chaque cible patchée (ou
    /// une erreur), puis « Done! ».
    struct FauxOutil {
        echoue: bool,
        appels: Mutex<Vec<Vec<OsString>>>,
    }

    impl FauxOutil {
        fn new(echoue: bool) -> Self {
            FauxOutil { echoue, appels: Mutex::new(Vec::new()) }
        }
    }

    impl LanceurDialogue for FauxOutil {
        fn lancer(&self, _programme: &Path, arguments: &[OsString], _dossier: &Path, _delai: Duration, e: &mut dyn Ecoute) -> FinDialogue {
            self.appels.lock().unwrap().push(arguments.to_vec());
            let mut recu = Vec::new();
            for r in e.recu(Flux::Sortie, b"If you want to patch KH1, KH2, Recom or BBS, please drag your Image folder here: ") {
                if let Reponse::Ecrire(b) = r {
                    recu.extend(b);
                }
            }
            let Some(im) = String::from_utf8(recu).ok().and_then(|t| t.strip_suffix("\r\n").map(PathBuf::from)) else { return FinDialogue::Delai };
            if self.echoue {
                e.recu(Flux::Sortie, b"There was an error! boom\r\n");
                return FinDialogue::Fini;
            }
            let n = arguments.len() - 1;
            for f in ["kh2_first.pkg", "kh2_first.hed"] {
                std::fs::write(im.join(f), format!("patché {f} par {n} patch(s)")).unwrap();
            }
            e.recu(Flux::Sortie, b"Done!\r\n");
            FinDialogue::Fini
        }
        fn jeu_ouvert(&self, _jeu: &Path) -> bool {
            false
        }
        fn frogtend_eleve(&self) -> bool {
            false
        }
    }

    struct Banc {
        _d: tempfile::TempDir,
        jeu: PathBuf,
        commun: PathBuf,
        reserve: PathBuf,
        exe: PathBuf,
        action: pk::PatcherCollection,
        vu: pk::VersionJeu,
    }

    const ID: i64 = 110;

    fn banc() -> Banc {
        let d = tempfile::tempdir().unwrap();
        let jeu = d.path().join("KH");
        let image = jeu.join("Image").join("en");
        std::fs::create_dir_all(&image).unwrap();
        for f in ["kh2_first.pkg", "kh2_first.hed"] {
            std::fs::write(image.join(f), format!("origine {f}")).unwrap();
        }
        let (commun, reserve) = (d.path().join("garde").join("telechargements"), d.path().join("profil").join("telechargements"));
        std::fs::create_dir_all(&commun).unwrap();
        std::fs::create_dir_all(&reserve).unwrap();
        let outil = d.path().join("outils").join("khpcpatchmanager");
        std::fs::create_dir_all(&outil).unwrap();
        let exe = outil.join("KHPCPatchManager.exe");
        std::fs::write(&exe, "MZ faux").unwrap();
        let v: serde_json::Value = serde_json::from_str(PATCH_OUVERT).unwrap();
        let mut action = pk::PatcherCollection::depuis(&v["actions"][1]).unwrap();
        action.cibles = vec!["kh2_first".into()];
        Banc { _d: d, jeu, commun, reserve, exe, action, vu: pk::VersionJeu { buildid: Some("42".into()), version_exe: None } }
    }

    /// Un patch servi dont l'archive est dans le dossier commun.
    fn patch(b: &Banc, m: &str, rang: u64) -> pk::PatchPose {
        let p0 = pk::PatchPose { mod_local: m.into(), rang, sha256: String::new(), taille_octets: 0, profil: "seb".into(), reserve: false };
        let f = b.commun.join(pk::nom_patch(&p0, ".kh2pcpatch").unwrap());
        std::fs::write(&f, format!("archive {m}")).unwrap();
        pk::PatchPose { sha256: crate::sauvegarde::empreinte(&f).unwrap(), taille_octets: std::fs::metadata(&f).unwrap().len(), ..p0 }
    }

    fn confirmer(b: &Banc) {
        let mut l = pk::lire_ligne(&b.jeu, KH2).unwrap().unwrap_or_else(|| pk::nouvelle_ligne(KH2));
        pk::confirmer_integrite(&b.jeu, &mut l, &b.vu, "2026-12-30T10:00:00+01:00").unwrap();
    }

    fn poser(b: &Banc, nouveau: pk::PatchPose, relus: &[pk::PatchPose], f: &FauxOutil) -> Resultat<pk::FinAppel> {
        let pret = || true;
        let p = PosePatch { jeu: &b.jeu, jeu_id: ID, action: &b.action, vu: &b.vu, nouveau, relus, defauts: &[], pret_a_ecrire: &pret, boutique: Some("steam") };
        let exe = b.exe.clone();
        poser_patch_bloquant(&p, pk::AbriFait::pour_test(ID), &move || Some(exe.clone()), &|p| pk::chemin_archive(p, ".kh2pcpatch", &b.commun, "seb", &b.reserve), f)
    }

    fn retirer(b: &Banc, m: &str, reste: Option<(&pk::PatcherCollection, &[pk::PatchPose])>, f: &FauxOutil) -> Resultat<pk::FinAppel> {
        let pret = || true;
        let p = RetraitPatch { jeu: &b.jeu, jeu_id: ID, sous_jeu: KH2, mod_local: m, vu: &b.vu, reste, defauts: &[], pret_a_ecrire: &pret };
        let exe = b.exe.clone();
        retirer_patch_bloquant(&p, pk::AbriFait::pour_test(ID), &move || Some(exe.clone()), &|p| pk::chemin_archive(p, ".kh2pcpatch", &b.commun, "seb", &b.reserve), f)
    }

    fn cible(b: &Banc) -> String {
        std::fs::read_to_string(b.jeu.join("Image").join("en").join("kh2_first.pkg")).unwrap()
    }

    #[test]
    fn sans_confirmation_d_integrite_rien_n_est_copie_ni_lance() {
        let b = banc();
        let f = FauxOutil::new(false);
        let e = poser(&b, patch(&b, PATCH, 1), &[], &f).unwrap_err();
        assert_eq!(e.to_string(), pk::INTEGRITE_A_VERIFIER);
        assert!(f.appels.lock().unwrap().is_empty());
        assert_eq!(cible(&b), "origine kh2_first.pkg");
        // La préparation le dit (Steam : son numéro).
        let l = pk::lire_ligne(&b.jeu, KH2).unwrap().unwrap_or_else(|| pk::nouvelle_ligne(KH2));
        let (quoi, langue) = a_faire_patch(&b.jeu, &l, &b.action, &b.vu, Some("2552430".into()), false).unwrap();
        assert_eq!((quoi, langue.as_deref()), (AFaireKh::Integrite { steam_appid: Some("2552430".into()), epic: false }, Some("Image/en")));
    }

    #[test]
    fn deux_langues_la_question_est_posee_puis_gardee_pour_le_pc() {
        let b = banc();
        let dt = b.jeu.join("Image").join("dt");
        std::fs::create_dir_all(&dt).unwrap();
        for f in ["kh2_first.pkg", "kh2_first.hed"] {
            std::fs::write(dt.join(f), "jp").unwrap();
        }
        let l = pk::nouvelle_ligne(KH2);
        let (quoi, _) = a_faire_patch(&b.jeu, &l, &b.action, &b.vu, None, true).unwrap();
        assert_eq!(quoi, AFaireKh::Langue { langues: vec!["Image/en".into(), "Image/dt".into()] });
        assert_eq!(poser(&b, patch(&b, PATCH, 1), &[], &FauxOutil::new(false)).unwrap_err().to_string(), LANGUE_A_CHOISIR);
        let mut l = pk::nouvelle_ligne(KH2);
        pk::retenir_langue(&b.jeu, &mut l, &b.action.choix, &b.action.cibles, "Image/dt").unwrap();
        let (quoi, langue) = a_faire_patch(&b.jeu, &l, &b.action, &b.vu, None, true).unwrap();
        assert_eq!((quoi, langue.as_deref()), (AFaireKh::Integrite { steam_appid: None, epic: true }, Some("Image/dt")));
    }

    #[test]
    fn pose_puis_ajout_puis_retraits_par_le_faux_outil() {
        let b = banc();
        confirmer(&b);
        let f = FauxOutil::new(false);
        // 1. Le premier patch : originaux gardés, ligne d'un patch, un appel (`-nobackup` + l'archive).
        let p1 = patch(&b, PATCH, 2);
        let fin = poser(&b, p1.clone(), &[], &f).unwrap();
        assert!(fin.reussi, "{fin:?}");
        assert_eq!(cible(&b), "patché kh2_first.pkg par 1 patch(s)");
        let l = pk::lire_ligne(&b.jeu, KH2).unwrap().unwrap();
        assert_eq!(l.patchs.iter().map(|p| p.mod_local.as_str()).collect::<Vec<_>>(), [PATCH]);
        assert_eq!((l.langue.as_deref(), l.originaux.len(), l.integrite.is_none()), (Some("Image/en"), 2, true));
        assert_eq!(f.appels.lock().unwrap()[0][0], OsString::from("-nobackup"));
        // La préparation suivante n'a plus rien à demander.
        assert_eq!(a_faire_patch(&b.jeu, &l, &b.action, &b.vu, None, false).unwrap().0, AFaireKh::Rien);
        // 2. Un second patch (rang 1) : toute la ligne rejouée, rangée par rang (le dernier argument gagne).
        let p2 = patch(&b, SCRIPT, 1);
        let fin = poser(&b, p2.clone(), std::slice::from_ref(&p1), &f).unwrap();
        assert!(fin.reussi);
        assert_eq!(cible(&b), "patché kh2_first.pkg par 2 patch(s)");
        let args = f.appels.lock().unwrap()[1].clone();
        assert!(args[1].to_string_lossy().contains(SCRIPT) && args[2].to_string_lossy().contains(PATCH), "{args:?}");
        // 3. Retrait de l'un : la ligne rejouée sans lui.
        let fin = retirer(&b, SCRIPT, Some((&b.action, std::slice::from_ref(&p1))), &f).unwrap();
        assert!(fin.reussi);
        assert_eq!(cible(&b), "patché kh2_first.pkg par 1 patch(s)");
        // 4. Retrait du dernier : ligne vide = cibles remises depuis l'original, rien n'est lancé.
        let n = f.appels.lock().unwrap().len();
        let fin = retirer(&b, PATCH, None, &f).unwrap();
        assert!(fin.reussi && fin.remis == 2, "{fin:?}");
        assert_eq!(f.appels.lock().unwrap().len(), n, "aucun appel pour une ligne vide");
        assert_eq!(cible(&b), "origine kh2_first.pkg");
        assert!(pk::lire_ligne(&b.jeu, KH2).unwrap().unwrap().patchs.is_empty());
        // Un patch qui n'est plus posé : refus.
        assert!(retirer(&b, PATCH, None, &f).is_err());
    }

    #[test]
    fn un_appel_qui_echoue_laisse_l_ancienne_ligne_et_les_originaux() {
        let b = banc();
        confirmer(&b);
        let p1 = patch(&b, PATCH, 1);
        assert!(poser(&b, p1.clone(), &[], &FauxOutil::new(false)).unwrap().reussi);
        let fin = poser(&b, patch(&b, SCRIPT, 2), std::slice::from_ref(&p1), &FauxOutil::new(true)).unwrap();
        assert!(!fin.reussi);
        let r = resultat_de(fin, true);
        assert_eq!(r.message.as_deref(), Some(pk::APPEL_ECHOUE));
        assert!(r.ecran.iter().any(|l| l.contains("There was an error")), "un patch public : l'écran est rendu");
        let l = pk::lire_ligne(&b.jeu, KH2).unwrap().unwrap();
        assert_eq!(l.patchs.iter().map(|p| p.mod_local.as_str()).collect::<Vec<_>>(), [PATCH], "le patch refusé n'est jamais noté posé");
        assert!(l.a_rejouer, "les cibles ont été remises : l'ancienne ligne est à rejouer");
        assert_eq!(cible(&b), "origine kh2_first.pkg");
        // La ligne relue d'une autre façon que sur le disque : refus, rien n'est lancé.
        let f = FauxOutil::new(false);
        assert_eq!(poser(&b, patch(&b, SCRIPT, 2), &[], &f).unwrap_err().to_string(), LIGNE_CHANGEE);
        assert!(f.appels.lock().unwrap().is_empty());
    }

    #[test]
    fn un_patch_reserve_ne_rend_jamais_l_ecran() {
        let b = banc();
        confirmer(&b);
        let p = pk::PatchPose { reserve: true, ..patch(&b, PATCH, 1) };
        let fin = poser(&b, p, &[], &FauxOutil::new(true)).unwrap();
        assert!(!fin.reussi && fin.ecran.is_empty());
        assert!(resultat_de(fin, true).ecran.is_empty());
    }

    #[test]
    fn la_place_annoncee_compte_la_copie_d_origine() {
        let b = banc();
        let l = pk::nouvelle_ligne(KH2);
        let t = std::fs::metadata(b.jeu.join("Image/en/kh2_first.pkg")).unwrap().len() + std::fs::metadata(b.jeu.join("Image/en/kh2_first.hed")).unwrap().len();
        let gros = t.max(1);
        let avec = place_patch(&b.jeu, "Image/en", &l, &b.action, 1000, true).unwrap();
        let sans = place_patch(&b.jeu, "Image/en", &l, &b.action, 1000, false).unwrap();
        assert_eq!(avec - sans, t, "la copie d'origine est comptée une fois");
        assert!(sans >= 1000 && gros > 0);
    }

    // ----- Relecture de sécurité (30/12) : chaque correction a son test -----

    /// Le texte du module hors de ses tests (les tests d'ordre lisent le code des commandes).
    fn code_des_commandes() -> &'static str {
        let t = include_str!("mods_kh.rs");
        &t[..t.find("#[cfg(test)]\nmod tests {").unwrap()]
    }

    /// Le corps d'une commande (de sa signature à la suivante).
    fn corps(nom: &str) -> &'static str {
        let t = code_des_commandes();
        let debut = t.find(&format!("async fn {nom}(")).unwrap_or_else(|| panic!("{nom} introuvable"));
        let reste = &t[debut + 10..];
        // La fin : le premier élément suivant (une commande, ou une fonction documentée).
        let fin = [reste.find("\n#[tauri::command]"), reste.find("\n/// ")].into_iter().flatten().min().map(|f| debut + 10 + f).unwrap_or(t.len());
        &t[debut..fin]
    }

    fn avant(corps: &str, a: &str, b: &str) -> bool {
        matches!((corps.find(a), corps.find(b)), (Some(x), Some(y)) if x < y)
    }

    /// LE VERROU par le réseau : sans l'outil au registre (celui d'aujourd'hui), `_preparer` et `_poser` (qui passent
    /// par `plan_kh_verrouille`, `plan_ouvert`) n'appellent JAMAIS le plan ; un faux Firehouse compte les appels.
    #[tokio::test]
    async fn sans_outil_servi_le_plan_n_est_jamais_demande() {
        use httpmock::prelude::*;
        let d = tempfile::tempdir().unwrap();
        liste_gardee(d.path());
        let fh = MockServer::start();
        let aujourd = serde_json::json!({ "outils": serde_json::to_value(&aujourd_hui().outils).unwrap() });
        let mut outils = fh.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils");
            t.status(200).json_body(aujourd.clone());
        });
        let plan_vu = fh.mock(|w, t| {
            w.method(GET).path_contains("/plan");
            t.status(200).json_body(serde_json::from_str::<serde_json::Value>(PATCH_OUVERT).unwrap());
        });
        let c = crate::firehouse::Client::nouveau(&fh.base_url(), "j").unwrap();
        let g = Mutex::new(nr::Garde::default());
        let relais = nr::Relais::avec(&c, &g, || 1_795_618_800);
        let version = nr::VersionJeu { boutique: Some("steam".into()), affichee: None, exe: None };
        let ferme = |e: Erreur| matches!(e, Erreur::Refus(m) if m == nr::LOCAL_PLUS_TARD);
        // `_preparer` : le registre déjà lu, puis le plan seulement si la sorte est ouverte.
        for m in [PATCH, SCRIPT] {
            assert!(ferme(plan_kh_verrouille(&relais, d.path(), KH2, m, &aujourd_hui(), &version, None).await.unwrap_err()));
        }
        // `_poser`, `_langue`, `_integrite`, le suivi Steam : le registre relu chez Firehouse, puis le verrou.
        let s = session(d.path());
        for m in [PATCH, SCRIPT] {
            assert!(ferme(plan_ouvert(&s, &relais, KH2, m, &version, Some("45f280db")).await.unwrap_err()));
        }
        plan_vu.assert_hits(0);
        assert!(outils.hits() >= 1, "le registre a bien été lu chez Firehouse");
        // Le compteur compte : outils ouverts, le plan est demandé (une fois).
        outils.delete();
        super::super::mods_pc::oublier_registre(d.path());
        let ouv = serde_json::json!({ "outils": serde_json::from_str::<serde_json::Value>(OUTILS_OUVERTS).unwrap() });
        fh.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/nexus/outils");
            t.status(200).json_body(ouv.clone());
        });
        let _ = plan_ouvert(&s, &relais, KH2, PATCH, &version, None).await;
        plan_vu.assert_hits(1);
    }

    /// `servi: false` (si Firehouse en publie un un jour) fait refuser l'outil, donc fermer la sorte.
    #[test]
    fn un_outil_servi_faux_ferme_la_sorte() {
        let mut v: Vec<serde_json::Value> = serde_json::from_str(OUTILS_OUVERTS).unwrap();
        for o in v.iter_mut() {
            o["servi"] = serde_json::json!(false);
        }
        let r = registre(serde_json::json!({ "outils": v }));
        assert!(r.outil(pk::CLE_OUTIL).is_none());
        assert!(!sorte_ouverte(SORTE_PATCH, &r) && !sorte_ouverte(SORTE_SCRIPT, &r));
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        assert!(analyser_plan_kh(&plan(PATCH_OUVERT), &le(&l, PATCH), &r).is_err());
        // `servi: true` ou absent : servi.
        assert!(sorte_ouverte(SORTE_PATCH, &ouverts()));
    }

    fn e(taille: u64, ms: u128, etat: u64) -> EmpreinteManifeste {
        EmpreinteManifeste { taille, modifie_ms: ms, etat }
    }

    /// Besoin 96 : les fichiers voulus (ligne et action) sont reconnus seulement si CHACUN a une référence `sure` ET la
    /// vaut sur le disque ; un octet d'écart, un `desaccord`, un fichier sans référence : le parcours d'aujourd'hui.
    #[test]
    fn la_reconnaissance_exige_chaque_fichier_sur_et_identique() {
        let b = banc();
        let mut l = pk::nouvelle_ligne("kingdomhearts2finalmix");
        l.langue = Some("Image/en".into());
        let im = b.jeu.join("Image").join("en");
        let r = |f: &str| {
            let p = im.join(f);
            crate::originaux_kh::Reference { nom: f.into(), sure: Some((std::fs::metadata(&p).unwrap().len(), crate::sauvegarde::empreinte(&p).unwrap())) }
        };
        let refs = vec![r("kh2_first.pkg"), r("kh2_first.hed")];
        let sures = reconnaitre_par_references(&b.jeu, &l, &b.action, &refs).unwrap();
        assert_eq!(sures.iter().map(|e| e.fichier.as_str()).collect::<Vec<_>>(), ["kh2_first.pkg", "kh2_first.hed"]);
        // Sans langue : rien.
        assert_eq!(reconnaitre_par_references(&b.jeu, &pk::nouvelle_ligne("kingdomhearts2finalmix"), &b.action, &refs), None);
        // Un désaccord, un fichier sans référence : rien.
        let mut d = refs.clone();
        d[1].sure = None;
        assert_eq!(reconnaitre_par_references(&b.jeu, &l, &b.action, &d), None);
        assert_eq!(reconnaitre_par_references(&b.jeu, &l, &b.action, &refs[..1]), None);
        // Un octet changé (même taille) : rien.
        let mut o = std::fs::read(im.join("kh2_first.hed")).unwrap();
        o[0] ^= 1;
        std::fs::write(im.join("kh2_first.hed"), &o).unwrap();
        assert_eq!(reconnaitre_par_references(&b.jeu, &l, &b.action, &refs), None);
    }

    /// Besoin 96 (relecture, défaut 6) : la reconnaissance qui TOURNE — due, version relue, chaque fichier identique —
    /// note « par Firehouse » ; ensuite elle n'est plus due ; une version relue différente, un désaccord : rien.
    #[test]
    fn la_reconnaissance_tourne_et_ne_s_applique_que_si_due() {
        let b = banc();
        let v = || Some("1.0.0.10".to_string());
        let (version, langue) = cle_de_lecture(&b.jeu, &b.action, &v).unwrap();
        assert_eq!((version.as_str(), langue.as_str()), ("1.0.0.10", "Image/en"));
        assert_eq!(cle_de_lecture(&b.jeu, &b.action, &|| None), None);
        let im = b.jeu.join("Image").join("en");
        let r = |f: &str| {
            let p = im.join(f);
            crate::originaux_kh::Reference { nom: f.into(), sure: Some((std::fs::metadata(&p).unwrap().len(), crate::sauvegarde::empreinte(&p).unwrap())) }
        };
        let lu = |refs| Lecture { buildid: Some("42".into()), version: "1.0.0.10".into(), langue: "Image/en".into(), refs };
        let bonnes = vec![r("kh2_first.pkg"), r("kh2_first.hed")];
        // La version relue n'est plus celle de la lecture : rien.
        assert!(!reconnaitre_bloquant(&b.jeu, &b.action, &lu(bonnes.clone()), "x", secondes(), &|| Some("1.0.0.11".into())).unwrap());
        // Un désaccord : rien.
        let mut d = bonnes.clone();
        d[0].sure = None;
        assert!(!reconnaitre_bloquant(&b.jeu, &b.action, &lu(d), "x", secondes(), &v).unwrap());
        assert_eq!(pk::lire_ligne(&b.jeu, &b.action.sous_jeu).unwrap().and_then(|l| l.integrite), None);
        // Tout concorde : noté par Firehouse, avec la langue retenue.
        assert!(reconnaitre_bloquant(&b.jeu, &b.action, &lu(bonnes.clone()), "x", secondes(), &v).unwrap());
        let l = pk::lire_ligne(&b.jeu, &b.action.sous_jeu).unwrap().unwrap();
        assert_eq!(l.integrite.as_ref().map(|i| i.par), Some(pk::ParIntegrite::Firehouse));
        assert_eq!(l.langue.as_deref(), Some("Image/en"));
        // Plus due (à copier) : rien de plus.
        assert!(!reconnaitre_bloquant(&b.jeu, &b.action, &lu(bonnes), "x", secondes(), &v).unwrap());
    }

    /// Besoin 96 (relecture, défaut 6) : l'envoi en attente — reçu, 400 ou 404 : la note est retirée ; une panne, un
    /// 401 : gardée ; rien en attente : rien ne part.
    #[tokio::test]
    async fn l_envoi_en_attente_retire_la_note_selon_l_issue() {
        use crate::originaux_kh as ok;
        use httpmock::prelude::*;
        let sha = "a".repeat(64);
        let e = ok::EnvoiOriginaux {
            domaine: "kingdomhearts2finalmix".into(), boutique: "steam".into(), buildid: Some(42), version_exe: "1.0.0.10".into(), langue: "en".into(),
            apres_verification: true, fichiers: vec![ok::FichierOriginal { nom: "kh2_first.pkg".into(), taille_octets: 5, sha256: sha }], essais_illisibles: 0,
        };
        let s = MockServer::start();
        let c = crate::firehouse::Client::nouveau(&s.base_url(), "j").unwrap();
        let donnees = tempfile::tempdir().unwrap();
        for (statut, corps, retiree) in [
            (200u16, serde_json::json!({"ok": true, "recus": 1, "sous_jeu": "kh2", "reference": "nouvelle"}), true),
            (400, serde_json::json!({"ok": false}), true),
            (404, serde_json::json!({"ok": false, "code": "savoir_inconnu"}), true),
            (500, serde_json::json!({}), false),
            (401, serde_json::json!({}), false),
        ] {
            let jeu = tempfile::tempdir().unwrap();
            assert!(envoyer_en_attente_avec(&c, donnees.path(), jeu.path(), "kingdomhearts2finalmix").await.is_none(), "rien en attente");
            ok::noter_envoi(jeu.path(), &e).unwrap();
            let mut m = s.mock(|w, t| {
                w.method(PUT).path("/api/jeux/v1/nexus/kingdomhearts2finalmix/originaux");
                t.status(statut).json_body(corps.clone());
            });
            assert!(envoyer_en_attente_avec(&c, donnees.path(), jeu.path(), "kingdomhearts2finalmix").await.is_some());
            m.assert();
            m.delete();
            assert_eq!(ok::envoi_en_attente(jeu.path(), "kingdomhearts2finalmix").is_none(), retiree, "statut {statut}");
        }
    }

    /// Besoin 96 : seul un jeu Steam envoie ou lit des empreintes d'origine (Firehouse ne sert le savoir KH que pour
    /// Steam : Epic serait un 404 `savoir_inconnu`).
    #[test]
    fn seul_un_jeu_steam_parle_des_originaux_a_firehouse() {
        assert_eq!(boutique_originaux(true, false), Some("steam"));
        assert_eq!(boutique_originaux(false, true), None);
        assert_eq!(boutique_originaux(false, false), None);
    }

    /// « C'est fini » n'est accepté que si l'appmanifest a changé puis Steam a fini ; le repli des 10 minutes demande
    /// `forcer` (le second oui) et le jeu prêt.
    #[test]
    fn c_est_fini_exige_un_changement_vu_de_l_appmanifest() {
        let base = vec![e(500, 1, 4)];
        let refus = |r: Resultat<bool>, m: &str| matches!(r, Err(Erreur::Refus(x)) if x == m);
        // Aucun suivi ouvert : refusé.
        assert!(refus(accepter_integrite(None, &base, 10, false), STEAM_PAS_VERIFIE));
        // Rien n'a changé : refusé, même `forcer` avant 10 minutes.
        let mut s = SuiviSteam::nouveau(base.clone(), 1_000);
        assert!(refus(accepter_integrite(Some(&mut s), &base, 1_010, false), STEAM_PAS_VERIFIE));
        assert!(refus(accepter_integrite(Some(&mut s), &base, 1_000 + REPLI_SUIVI_S - 1, true), STEAM_PAS_VERIFIE));
        // Le repli : 10 minutes sans changement, second oui.
        assert!(refus(accepter_integrite(Some(&mut s), &base, 1_000 + REPLI_SUIVI_S, false), STEAM_PAS_VERIFIE));
        // Besoin 96 : le repli n'est PAS une vérification vue (jamais une référence chez Firehouse).
        assert_eq!(accepter_integrite(Some(&mut s), &base, 1_000 + REPLI_SUIVI_S, true).unwrap(), false);
        // Steam vérifie (bit 131072) : « en cours », refusé ; puis revenu à 4 : accepté.
        let mut s = SuiviSteam::nouveau(base.clone(), 1_000);
        let verifie = vec![e(520, 2, 4 | 131072)];
        assert_eq!(s.observer(&verifie, 1_003), EtatSuiviSteam::EnCours { secondes: 3 });
        assert!(refus(accepter_integrite(Some(&mut s), &verifie, 1_006, false), STEAM_VERIFIE_ENCORE));
        assert_eq!(accepter_integrite(Some(&mut s), &[e(530, 3, 4)], 1_009, false).unwrap(), true, "vue en entier");
        // Un changement de taille ou de date seul (le manifeste réécrit), état 4 : JAMAIS « fini » ; seul le repli.
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        assert!(matches!(s.observer(&[e(510, 9, 4)], 3), EtatSuiviSteam::Attente { repli_permis: false, .. }));
        assert!(refus(accepter_integrite(Some(&mut s), &[e(510, 9, 4)], 6, false), STEAM_PAS_VERIFIE));
        assert!(accepter_integrite(Some(&mut s), &[e(510, 9, 4)], REPLI_SUIVI_S, true).is_ok(), "le repli reste l'issue");
        // Une mise à jour (pas le bit de vérification), puis 4 : en cours, puis toujours pas « fini ».
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        assert_eq!(s.observer(&[e(520, 9, 4 | 1024)], 3), EtatSuiviSteam::EnCours { secondes: 3 });
        assert!(matches!(s.observer(&[e(530, 10, 4)], 6), EtatSuiviSteam::Attente { .. }));
        // Plus de 2 heures : expiré, refusé même avec la vérification vue.
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        s.observer(&[e(501, 1, 4 | BIT_VERIFICATION)], 3);
        assert_eq!(s.observer(&base, SUIVI_EXPIRE_S + 1), EtatSuiviSteam::Expire);
        assert!(refus(accepter_integrite(Some(&mut s), &base, SUIVI_EXPIRE_S + 1, true), SUIVI_EXPIRE));
        // Un changement vu, même revenu à l'identique : « vu » reste vrai.
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        s.observer(&[e(501, 1, 4 | 131072)], 3);
        assert_eq!(s.observer(&base, 6), EtatSuiviSteam::Fini);
        // Plus de manifeste : introuvable, refusé.
        assert_eq!(SuiviSteam::nouveau(base, 0).observer(&[], 3), EtatSuiviSteam::Introuvable);
    }

    /// Besoin 96 (contre-relecture) : le relevé des fichiers se fait au PREMIER « fini » vu, une seule fois ; le clic
    /// (des heures après) ne le refait pas.
    #[test]
    fn le_releve_se_fait_au_premier_fini_et_une_seule_fois() {
        let base = vec![e(500, 1, 4)];
        let appels = std::cell::Cell::new(0u32);
        let releve = |n: u64| vec![pk::ReleveFichier { langue: "Image/en".into(), fichier: "kh2_first.pkg".into(), taille: n, modifie_ms: 1 }];
        let relever = || { appels.set(appels.get() + 1); releve(appels.get() as u64) };
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        // Pas encore fini : aucun relevé.
        assert!(matches!(s.observer_avec(&[e(520, 2, 4 | BIT_VERIFICATION)], 3, &relever), EtatSuiviSteam::EnCours { .. }));
        assert_eq!((appels.get(), s.releve_fini.clone()), (0, None));
        // Le premier « fini » : relevé.
        assert_eq!(s.observer_avec(&[e(530, 3, 4)], 6, &relever), EtatSuiviSteam::Fini);
        assert_eq!((appels.get(), s.releve_fini.clone()), (1, Some(releve(1))));
        // Les « fini » suivants, puis le clic une heure après : le relevé du premier reste.
        assert_eq!(s.observer_avec(&[e(530, 3, 4)], 9, &relever), EtatSuiviSteam::Fini);
        assert!(accepter_integrite_avec(Some(&mut s), &[e(530, 3, 4)], 3_600, false, &relever).unwrap());
        assert_eq!((appels.get(), s.releve_fini.clone()), (1, Some(releve(1))));
        // Le repli (aucune vérification vue) ne relève rien.
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        assert!(!accepter_integrite_avec(Some(&mut s), &base, REPLI_SUIVI_S, true, &relever).unwrap());
        assert_eq!((appels.get(), s.releve_fini), (1, None));
    }

    /// Les lignes RÉELLES du journal de Steam pendant la vérification de KH (30/12, appid 2552430), avec celles d'un
    /// autre jeu et d'une autre tâche autour.
    const JOURNAL_KH: &str = "[2026-12-30 19:20:46] Start validating appID 2552430 on BuildID 15194255
[2026-12-30 19:20:46] AppID 2552430 scheduler update : Priority First, not played for 66775848 seconds, update disabled for 0 seconds
[2026-12-30 19:20:46] AppID 2552430 App update changed : Running Update,Verifying Installed,
[2026-12-30 19:21:00] Start validating appID 25524300 on BuildID 1
[2026-12-30 19:21:01] AppID 620 scheduler finished : removed from schedule (result No Error, state 0xc)
[2026-12-30 19:22:35] AppID 2552430 App update changed : None
[2026-12-30 19:22:35] AppID 2552430 scheduler finished : removed from schedule (result No Error, state 0xc)
";

    /// Mesure du 30/12 : l'appmanifest reste à « 4 » pendant toute la vérification ; seul le journal de Steam la voit.
    #[test]
    fn le_journal_de_steam_voit_la_verification_que_l_appmanifest_tait() {
        use EvenementJournalSteam::*;
        assert_eq!(evenements_journal_steam(JOURNAL_KH, "2552430"), vec![Debut, Fin { ok: true }]);
        assert_eq!(evenements_journal_steam(JOURNAL_KH, "620"), vec![Fin { ok: true }]);
        assert_eq!(evenements_journal_steam("[x] AppID 1 scheduler finished : removed from schedule (result Disk Write Failure, state 0x4)", "1"), vec![Fin { ok: false }]);
        let base = vec![e(500, 1, 4)];
        // Le journal dit « début » : en cours, refusé, même si l'appmanifest est « prêt ».
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        s.noter_journal(&[Debut]);
        assert_eq!(s.observer(&base, 3), EtatSuiviSteam::EnCours { secondes: 3 });
        assert!(matches!(accepter_integrite(Some(&mut s), &base, 6, false), Err(Erreur::Refus(m)) if m == STEAM_VERIFIE_ENCORE));
        // Puis « No Error » : fini, et c'est une vérification VUE en entier (besoin 96).
        s.noter_journal(&[Fin { ok: true }]);
        assert_eq!(s.observer(&base, 9), EtatSuiviSteam::Fini);
        assert!(accepter_integrite(Some(&mut s), &base, 12, false).unwrap());
        // Une fin en erreur : jamais « fini », retour à l'attente (relancer, ou le repli).
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        s.noter_journal(&[Debut, Fin { ok: false }]);
        assert!(matches!(s.observer(&base, 3), EtatSuiviSteam::Attente { .. }));
        // Une fin sans début (une autre tâche de Steam) : ignorée.
        let mut s = SuiviSteam::nouveau(base.clone(), 0);
        s.noter_journal(&[Fin { ok: true }]);
        assert!(matches!(s.observer(&base, 3), EtatSuiviSteam::Attente { .. }));
        // Une vérification ratée puis relancée et réussie : fini.
        s.noter_journal(&[Debut, Fin { ok: false }, Debut, Fin { ok: true }]);
        assert_eq!(s.observer(&base, 6), EtatSuiviSteam::Fini);
    }

    /// Le journal est lu seulement APRÈS l'ouverture du suivi, par lignes complètes ; recommencé par Steam : relu du début.
    #[test]
    fn le_journal_de_steam_est_lu_depuis_l_ouverture_par_lignes_completes() {
        use std::io::Write;
        let d = tempfile::tempdir().unwrap();
        let steam = d.path();
        std::fs::create_dir_all(steam.join("logs")).unwrap();
        let j = chemin_journal_steam(steam);
        // Une ancienne vérification réussie, AVANT l'ouverture : jamais comptée.
        std::fs::write(&j, JOURNAL_KH).unwrap();
        let base = vec![e(500, 1, 4)];
        let mut s = SuiviSteam::nouveau(base.clone(), 0).avec_journal(j.clone());
        s.relire_journal("2552430");
        assert!(matches!(s.observer(&base, 3), EtatSuiviSteam::Attente { .. }), "l'ancienne vérification n'est pas lue");
        // Steam commence : une ligne complète, puis une ligne coupée au milieu (pas encore lue).
        let mut f = std::fs::OpenOptions::new().append(true).open(&j).unwrap();
        write!(f, "[2026-12-31 10:00:00] Start validating appID 2552430 on BuildID 15194255\n[2026-12-31 10:01:00] AppID 2552430 scheduler fin").unwrap();
        s.relire_journal("2552430");
        assert_eq!(s.observer(&base, 6), EtatSuiviSteam::EnCours { secondes: 6 });
        write!(f, "ished : removed from schedule (result No Error, state 0xc)\n").unwrap();
        drop(f);
        s.relire_journal("2552430");
        assert_eq!(s.observer(&base, 9), EtatSuiviSteam::Fini);
        // Steam recommence son journal (plus court qu'avant) : relu depuis le début.
        let mut s = SuiviSteam::nouveau(base.clone(), 0).avec_journal(j.clone());
        std::fs::write(&j, "[2026-12-31 11:00:00] Start validating appID 2552430 on BuildID 1\n").unwrap();
        s.relire_journal("2552430");
        assert_eq!(s.observer(&base, 3), EtatSuiviSteam::EnCours { secondes: 3 });
        // Pas de journal : rien ne change (le suivi par l'appmanifest et le repli restent).
        let mut s = SuiviSteam::nouveau(base.clone(), 0).avec_journal(steam.join("logs/absent.txt"));
        assert_eq!(s.journal, None);
        s.relire_journal("2552430");
        assert!(matches!(s.observer(&base, 3), EtatSuiviSteam::Attente { .. }));
    }

    /// Contre-relecture : un profil dont le jeton a été refusé ne réserve RIEN — il ne bloque jamais l'envoi d'un autre
    /// profil pour le même sous-jeu ; et une réservation rendue (fin, panne) libère la place.
    #[test]
    fn un_profil_interdit_ne_bloque_pas_un_autre_profil() {
        let cle = (PathBuf::from("D:/faux/kh-contre-relecture"), "kingdomhearts2finalmix".to_string());
        INTERDITS.lock().unwrap().insert("profil-interdit-cr".into());
        assert!(reserver_envoi("profil-interdit-cr", cle.clone()).is_none());
        assert!(!EN_COURS.lock().unwrap().contains(&cle), "rien de réservé par le profil interdit");
        let r = reserver_envoi("profil-valable-cr", cle.clone()).expect("l'autre profil envoie");
        assert!(reserver_envoi("profil-valable-cr", cle.clone()).is_none(), "un seul envoi à la fois");
        drop(r);
        assert!(reserver_envoi("profil-valable-cr", cle.clone()).is_some(), "libéré à la fin");
        INTERDITS.lock().unwrap().remove("profil-interdit-cr");
    }

    /// Les empreintes de l'appmanifest lues dans une bibliothèque Steam (dossier temporaire, jamais celui du PC).
    #[test]
    fn l_appmanifest_est_relu_taille_date_et_etat() {
        let steam = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(steam.path().join("steamapps/common/KH")).unwrap();
        let f = steam.path().join("steamapps/appmanifest_2552430.acf");
        let manifeste = |etat: u64| format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"2552430\"\n\t\"StateFlags\"\t\t\"{etat}\"\n\t\"installdir\"\t\t\"KH\"\n}}\n");
        std::fs::write(&f, manifeste(4)).unwrap();
        let avant = empreintes_manifeste(steam.path(), "2552430");
        assert_eq!(avant.len(), 1);
        assert_eq!(avant[0].etat, 4);
        let mut s = SuiviSteam::nouveau(avant.clone(), 0);
        assert!(matches!(s.observer(&empreintes_manifeste(steam.path(), "2552430"), 3), EtatSuiviSteam::Attente { .. }));
        std::fs::write(&f, manifeste(131076)).unwrap();
        assert!(matches!(s.observer(&empreintes_manifeste(steam.path(), "2552430"), 6), EtatSuiviSteam::EnCours { .. }));
        std::fs::write(&f, manifeste(4)).unwrap();
        assert_eq!(s.observer(&empreintes_manifeste(steam.path(), "2552430"), 9), EtatSuiviSteam::Fini);
        assert!(empreintes_manifeste(steam.path(), "../1").is_empty());
    }

    /// `_integrite` : le verrou (sorte ouverte, plan prêt) AVANT tout ; Steam : le suivi accepté AVANT d'écrire la ligne.
    /// Le suivi Steam ne s'ouvre qu'avec le même verrou.
    #[test]
    fn l_integrite_ne_s_ecrit_que_derriere_le_verrou_et_le_suivi() {
        let c = corps("mods_pc_kh_integrite");
        assert!(avant(c, "patch_ouvert(", "confirmer_integrite_par("), "le verrou avant toute écriture");
        assert!(avant(c, "accepter_integrite_avec(", "confirmer_integrite_par("), "le suivi Steam avant toute écriture");
        assert!(avant(c, "accepter_integrite_avec(", "confirmer_integrite_steam("), "le suivi Steam avant toute écriture");
        // Contre-relecture : le relevé est celui du premier « fini » (gardé dans le suivi), jamais refait au clic.
        assert!(c.contains("releve_fini.clone()"));
        assert!(corps("mods_pc_kh_suivre_steam").contains("observer_avec("));
        // Besoin 96 : la reconnaissance par Firehouse, derrière le même verrou, la lecture des références et le jeu
        // occupé, seulement quand la vérification est due.
        let r = corps("mods_pc_kh_reconnaitre");
        assert!(avant(r, "patch_ouvert(", "originaux_kh::references("), "le verrou avant toute lecture");
        assert!(avant(r, "originaux_kh::references(", "occuper_si_libre("));
        assert!(avant(r, "occuper_si_libre(", "reconnaitre_bloquant("), "le jeu occupé avant la comparaison et l'écriture");
        // La reconnaissance elle-même (due, version relue, identique) est testée en vrai :
        // `la_reconnaissance_tourne_et_ne_s_applique_que_si_due`.
        assert!(!c.contains("ParIntegrite::Firehouse"), "« C'est fini » ne note jamais « par Firehouse »");
        let p = corps("patch_ouvert");
        assert!(p.contains("plan_ouvert("));
        let o = corps("plan_ouvert");
        assert!(o.contains("plan_kh_verrouille("));
        let sv = corps("mods_pc_kh_suivre_steam");
        assert!(avant(sv, "if debut {", "patch_ouvert("));
        assert!(!sv.contains("confirmer_integrite") && !sv.contains("ecrire_ligne"), "le suivi n'écrit rien");
    }

    /// Le retrait d'un script : après l'abri, le jeu revérifié fermé et le profil vérifié ; la pose manuelle refusée.
    #[test]
    fn le_retrait_reverifie_apres_l_abri_et_refuse_la_pose_manuelle() {
        let c = corps("mods_pc_kh_retirer");
        assert!(c.contains("refuser_si_pose_manuelle("));
        let script = &c[c.find("let _abri = pk::AbriFait::faire").unwrap()..c.find("retirer_script_lua").unwrap()];
        assert!(script.contains("jeu_libre_maintenant(") && script.contains("est_perimee()"), "{script}");
        // Rien ne se télécharge avant l'accord chiffré.
        assert!(avant(c, "accord_retrait(", "telecharger_patch("));
    }

    #[test]
    fn un_retrait_qui_retelecharge_demande_un_oui_pour_cette_taille() {
        assert!(accord_retrait(0, None).is_ok());
        assert!(matches!(accord_retrait(5_000, None), Err(Erreur::Conflit(m)) if m == RETRAIT_A_TELECHARGER));
        assert!(accord_retrait(5_000, Some(4_999)).is_err());
        assert!(accord_retrait(5_000, Some(5_000)).is_ok());
    }

    /// Le plan relu d'un patch qui reste passe par `analyser_plan_kh` : un autre outil, un autre mod local : refus.
    #[test]
    fn le_rejeu_reverifie_chaque_plan_relu() {
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        let (patch, o) = (le(&l, PATCH), ouverts());
        let (a, duree) = action_rejeu(&plan(PATCH_OUVERT), Some(&patch), &o).unwrap().unwrap();
        assert_eq!((a.patch.mod_local.as_str(), duree), (PATCH, Some(nr::DureeEstimee { min: 519, max: 2610 })));
        let mut v: serde_json::Value = serde_json::from_str(PATCH_OUVERT).unwrap();
        v["actions"][0]["cle"] = serde_json::json!("luabackend_steam");
        assert!(action_rejeu(&plan(&v.to_string()), Some(&patch), &o).unwrap().is_err(), "un autre outil : refusé");
        assert!(action_rejeu(&plan(PATCH_OUVERT), Some(&le(&l, "18825de98ba8319d")), &o).unwrap().is_err(), "le plan d'un autre mod local : refusé");
        let mut sans = ouverts();
        sans.outils.retain(|x| x.cle != pk::CLE_OUTIL);
        assert!(action_rejeu(&plan(PATCH_OUVERT), Some(&patch), &sans).unwrap().is_err(), "outil plus servi : refusé");
        assert!(action_rejeu(&plan(PATCH_OUVERT), None, &o).is_none());
    }

    /// Le journal n'écrit jamais l'identifiant d'un mod réservé.
    #[test]
    fn le_journal_ne_dit_pas_un_mod_reserve() {
        assert_eq!(id_journal(PATCH, true), RESERVE_AU_JOURNAL);
        assert_eq!(id_journal(PATCH, false), PATCH);
        let t = code_des_commandes();
        assert!(!t.contains("mod local {mod_local}") && !t.contains("{domaine}/{mod_local}"), "un journal écrit encore le mod_local brut");
        for c in ["mods_pc_kh_poser", "mods_pc_kh_retirer", "mods_pc_kh_preparer"] {
            assert!(corps(c).contains("id_journal("), "{c}");
        }
    }

    /// Seb (31/12) : l'avertissement antivirus du fichier déposé par LuaBackend n'est dit que si l'outil est À INSTALLER ;
    /// déjà posé, l'accord du script ne le redit pas. Les autres avertissements restent toujours.
    #[test]
    fn l_avertissement_antivirus_n_est_dit_que_si_l_outil_est_a_installer() {
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        let m = le(&l, SCRIPT);
        let mut pp = analyser_plan_kh(&plan(LUA_OUVERT), &m, &ouverts()).unwrap();
        assert!(pp.avertissements.is_empty());
        assert_eq!(pp.avertissements_outil.len(), 1);
        assert!(pp.avertissements_outil[0].contains("antivirus"));
        let jeu = d.path().join("jeu");
        let vu = pk::VersionJeu::default();
        let outil = || Some(OutilKhVu { cle: "luabackend_steam".into(), nom: "LuaBackend (Steam)".into(), revision: "r".into(), taille_octets: 1, place_octets: 1 });
        let deja_pose = preparer_kh(&jeu, &pp, &m, &vu, true, None, None, false, true).unwrap();
        assert!(deja_pose.avertissements.is_empty(), "outil déjà posé : rien sur l'antivirus");
        let a_installer = preparer_kh(&jeu, &pp, &m, &vu, true, outil(), None, false, true).unwrap();
        assert_eq!(a_installer.avertissements, pp.avertissements_outil);
        // Un autre avertissement du plan reste dit dans les deux cas, en premier.
        pp.avertissements.push("Autre chose.".into());
        assert_eq!(preparer_kh(&jeu, &pp, &m, &vu, true, None, None, false, true).unwrap().avertissements, vec!["Autre chose.".to_string()]);
        assert_eq!(preparer_kh(&jeu, &pp, &m, &vu, true, outil(), None, false, true).unwrap().avertissements.len(), 2);
        assert!(avertissement_de_l_outil("antivirus") && avertissement_de_l_outil("dll_deposee") && !avertissement_de_l_outil("place"));
    }

    /// La place : le disque du jeu et celui de la garde annoncés à part quand ils diffèrent ; contrôlée avant tout
    /// téléchargement.
    #[test]
    fn la_place_de_la_garde_est_annoncee_a_part() {
        assert!(meme_disque(Path::new(r"D:\Jeux\KH"), Path::new(r"d:\Frogtend\garde")));
        assert!(!meme_disque(Path::new(r"D:\Jeux\KH"), Path::new(r"C:\Users\x\AppData")));
        let b = banc();
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        let m = le(&l, PATCH);
        let taille = m.fichier.as_ref().unwrap().taille_octets;
        let pp = analyser_plan_kh(&plan(PATCH_OUVERT), &m, &ouverts()).unwrap();
        let mut pp2 = pp.clone();
        if let ActionKh::Patch(a) = &mut pp2.action {
            a.cibles = b.action.cibles.clone();
        }
        let meme = preparer_kh(&b.jeu, &pp2, &m, &b.vu, false, None, None, false, true).unwrap();
        let autre = preparer_kh(&b.jeu, &pp2, &m, &b.vu, false, None, None, false, false).unwrap();
        assert_eq!(meme.place_garde_octets, 0);
        assert_eq!(autre.place_garde_octets, taille);
        assert_eq!(meme.place_octets - autre.place_octets, taille, "l'archive comptée sur le disque du jeu seulement s'il est le même");
        assert!(avant(corps("mods_pc_kh_poser"), "verifier_place_avant(", "telecharger_outil("));
        assert!(avant(corps("mods_pc_kh_poser"), "verifier_place_avant(", "telecharger_patch("));
        // Un dossier qui n'existe pas encore : la place de son parent.
        assert!(verifier_place_avant(&d.path().join("pas").join("encore"), 1).is_ok());
    }

    /// La place d'un retrait : le disque où ira VRAIMENT chaque archive (profil pour un patch réservé, garde sinon).
    #[test]
    fn la_place_d_un_retrait_vise_le_vrai_dossier_de_chaque_archive() {
        let d = tempfile::tempdir().unwrap();
        let l = liste_gardee(d.path());
        let (profil, garde) = (d.path().join("profil"), d.path().join("garde"));
        let p = |m: &str, t: u64| pk::PatchPose { mod_local: m.into(), rang: 1, sha256: String::new(), taille_octets: t, profil: "seb".into(), reserve: false };
        let tous = le(&l, PATCH);
        let mut reserve = le(&l, "18825de98ba8319d");
        reserve.public = "admin".into();
        let places = places_des_archives(&profil, &garde, &[(p(PATCH, 10), tous.clone()), (p("18825de98ba8319d", 20), reserve.clone()), (p("a3837c5800c68907", 5), le(&l, "a3837c5800c68907"))]);
        let attendu_tous = super::super::mods_pc::dossier_de_travail(&profil, &garde, Some(&tous));
        let attendu_reserve = super::super::mods_pc::dossier_de_travail(&profil, &garde, Some(&reserve));
        assert_ne!(attendu_tous, attendu_reserve);
        assert!(attendu_reserve.starts_with(&profil) && attendu_tous.starts_with(&garde));
        assert_eq!(places, vec![(attendu_tous, 15), (attendu_reserve, 20)]);
        assert!(corps("mods_pc_kh_retirer").contains("places_des_archives("));
    }

    /// « Annuler » met `arret` à vrai pour le téléchargement suivi ; fini, il n'est plus dans le registre.
    #[test]
    fn annuler_arrete_le_telechargement_suivi() {
        let a = ArretSuivi::prendre("seb", ID, 987_654);
        assert!(!a.drapeau.load(std::sync::atomic::Ordering::SeqCst));
        // Un autre profil, un autre jeu : jamais visés.
        assert!(!annuler_suivi("lea", ID, 987_654));
        assert!(!annuler_suivi("seb", ID + 1, 987_654));
        assert!(!a.drapeau.load(std::sync::atomic::Ordering::SeqCst));
        assert!(annuler_suivi("seb", ID, 987_654));
        assert!(a.drapeau.load(std::sync::atomic::Ordering::SeqCst));
        drop(a);
        assert!(!annuler_suivi("seb", ID, 987_654), "le geste fini : trop tard, l'installation continue");
        assert!(!annuler_suivi("seb", ID, 1));
    }
}
