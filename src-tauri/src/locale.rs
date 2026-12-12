//! La ludothèque LOCALE : mettre un jeu sur le PC (ses fichiers ET ses médias), la file de téléchargements, et
//! tout ce qui rend un jeu de la ludothèque utilisable sans Internet (fiche, jaquette, documents).
//!
//! Médias d'un jeu : `medias/<id>/` dans le dossier de l'application — `fiche.json`, `jaquette.img` (en grand),
//! `jaquette-400.img` (miniature), `annexes/` (textes en JSON, fichiers tels quels).

use crate::erreurs::{Erreur, Resultat};
use crate::firehouse::{Client, Reponse};
use crate::jeux_pc::{
    nom_de_dossier, nom_de_fichier_sur, place_libre, proposer, Emplacements, EmplacementPropose, Etat, FichierJeu,
    JeuPc, MARGE_LIBRE,
};
use crate::noyau::{maintenant, Noyau, Session};
use crate::source::{encoder, Source};
use crate::telechargements::{telecharger_jeu, Issue, Progres};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Largeur de la miniature gardée pour la grille (hors ligne).
pub const LARGEUR_MINIATURE: u32 = 400;
/// La « grande » jaquette gardée pour le hors ligne : 1 000 pixels (la plus grande miniature de Firehouse). Depuis le
/// contrat 1.6 (Firehouse 2.41.0), sans largeur, Firehouse sert l'ORIGINAL (1 à 13 Mo) : jamais pour un affichage.
pub const LARGEUR_GRANDE: u32 = 1000;

/// Ce que l'interface reçoit de la file de téléchargements.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "sorte", rename_all = "snake_case")]
pub enum Evenement {
    Progres(Progres),
    Etat { jeu: i64, etat: Etat, message: Option<String> },
    /// Une version AJOUTÉE à un jeu du PC (la ligne du jeu, elle, ne change pas : il reste jouable).
    Version { jeu: i64, version: i64, etat: Etat, message: Option<String> },
    ProgresVersion { jeu: i64, version: i64, recus: u64, total: u64, debit: u64 },
}

/// Un jeu du PC tel que l'interface le voit : avec les octets déjà sur le disque.
#[derive(Debug, Clone, Serialize)]
pub struct JeuPcVu {
    #[serde(flatten)]
    pub jeu: JeuPc,
    pub recus: u64,
    /// La fiche de Firehouse que montre ce jeu pour CE profil (un jeu importé relié : celle de Firehouse ; contrat
    /// 1.21) ; `None` pour un import seul.
    pub fiche: Option<i64>,
    /// Le titre de cette fiche (catalogue du profil), pour l'afficher à la place de celui du fichier.
    pub titre_fiche: Option<String>,
    /// Le jeu a été importé par un AUTRE profil : ce profil peut seulement y jouer (✅ Seb 20/10).
    pub d_un_autre: bool,
}

/// L'extension d'un document : d'après son CONTENU d'abord (Firehouse peut l'envoyer sans type précis), sinon
/// d'après son type.
fn extension(octets: &[u8], type_contenu: Option<&str>) -> &'static str {
    if octets.starts_with(b"%PDF") {
        return "pdf";
    }
    if octets.starts_with(b"PK") {
        return "zip";
    }
    if octets.starts_with(b"Rar!") {
        return "rar";
    }
    if octets.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        return "7z";
    }
    if let Some(t) = crate::noyau::type_image(octets) {
        return match t.as_str() {
            "image/png" => "png",
            "image/jpeg" => "jpg",
            "image/webp" => "webp",
            _ => "gif",
        };
    }
    let t = type_contenu.unwrap_or("").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    match t.as_str() {
        "application/pdf" => "pdf",
        "application/zip" | "application/x-zip-compressed" => "zip",
        "application/x-7z-compressed" => "7z",
        "application/vnd.rar" | "application/x-rar-compressed" => "rar",
        "text/plain" => "txt",
        "text/html" => "html",
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "bin",
    }
}

fn client(s: &Session) -> Resultat<&Client> {
    match &s.source {
        Source::Firehouse(c) => Ok(c),
        Source::Simulee => Err(Erreur::Refus(
            "En mode simulé, on ne peut pas mettre de jeu sur le PC : il faut le vrai Firehouse.".into(),
        )),
    }
}

/// Où Frogtend range ce qu'il AJOUTE à un jeu (règle « pas de pieuvre » de Seb, 02/10) : `<dossier du jeu>\Frogtend\`.
/// Un jeu importé partage son dossier avec d'autres (1 000 ROM dans un dossier) : `<dossier>\Frogtend\<titre>\`.
pub fn dossier_frogtend(j: &JeuPc) -> PathBuf {
    let base = Path::new(&j.dossier).join("Frogtend");
    if crate::import_local::est_importe(j) {
        base.join(nom_de_dossier(&j.titre))
    } else {
        base
    }
}

/// Les parties (et réglages) d'un jeu installé : ce qui a changé dans `racine` depuis son installation, SAUF ce que
/// Frogtend range lui-même sous `<jeu>\Frogtend` (médias, copies avant mod) — ce ne sont pas des parties.
pub fn parties_changees(j: &JeuPc, racine: &Path, m: &crate::installation::Manifeste) -> Resultat<Vec<String>> {
    let frogtend = dossier_frogtend(j);
    Ok(crate::installation::changes_depuis(racine, m)?.into_iter().filter(|r| !racine.join(r).starts_with(&frogtend)).collect())
}

/// Les médias d'un jeu du PC (fiche, jaquette, documents, manifeste), copiés en local pour le hors-ligne.
pub fn medias_du_jeu(j: &JeuPc) -> PathBuf {
    dossier_frogtend(j).join("medias")
}

/// Copie un dossier entier, vérifie chaque fichier (même taille), puis seulement retire l'original. Rend le nombre de
/// fichiers. Si une copie diffère, rien n'est retiré.
pub fn deplacer_verifie(depuis: &Path, vers: &Path) -> Resultat<usize> {
    let fichiers = crate::installation::fichiers_de(depuis)?;
    crate::installation::copier(depuis, &fichiers, vers)?;
    for r in &fichiers {
        let a = std::fs::metadata(depuis.join(r)).map(|m| m.len()).ok();
        let b = std::fs::metadata(vers.join(r)).map(|m| m.len()).ok();
        if a.is_none() || a != b {
            return Err(Erreur::Disque(format!("La copie de « {r} » a échoué : l'original est gardé ({}).", depuis.display())));
        }
    }
    std::fs::remove_dir_all(depuis)?;
    Ok(fichiers.len())
}

/// Les fichiers d'une version de la fiche, notés sous `version` (`None` : la version de la ligne).
fn fichiers_de_version(v: &serde_json::Value, version: Option<i64>) -> Resultat<Vec<FichierJeu>> {
    let mut fichiers = Vec::new();
    for (n, f) in v["fichiers"].as_array().cloned().unwrap_or_default().iter().enumerate() {
        let nom = nom_de_fichier_sur(f["nom"].as_str().unwrap_or(""))?.to_string();
        // Un fichier dans un sous-dossier (contrat 1.13 : la CHD d'un jeu MAME, dans le dossier de son parent).
        let nom = match f["dossier"].as_str().filter(|d| !d.is_empty()) {
            Some(d) => format!("{}/{nom}", nom_de_fichier_sur(d)?),
            None => nom,
        };
        // L'empreinte (contrat 1.24), seulement si elle a la forme d'un sha1 : vérifiée à la fin du téléchargement.
        let sha1 = f["sha1"].as_str().filter(|h| h.len() == 40 && h.chars().all(|c| c.is_ascii_hexdigit())).map(str::to_lowercase);
        fichiers.push(FichierJeu { n: n as u32, nom, taille: f["taille"].as_u64().unwrap_or(0), sha1, version });
    }
    Ok(fichiers)
}

impl Noyau {
    /// Les médias d'un jeu : dans son dossier s'il est sur le PC ; sinon l'ancien emplacement (avant 0.30.0).
    pub fn dossier_medias(&self, id: i64) -> PathBuf {
        match self.registre().jeu(id).ok().flatten() {
            Some(j) => medias_du_jeu(&j),
            None => self.ancien_dossier_medias(id),
        }
    }

    /// Où étaient les médias avant la règle « pas de pieuvre » : `%APPDATA%\…\medias\<id>`.
    pub fn ancien_dossier_medias(&self, id: i64) -> PathBuf {
        self.dossier.join("medias").join(id.to_string())
    }

    /// Range dans le dossier de chaque jeu les médias gardés à l'ancien emplacement (copie vérifiée, puis l'ancienne
    /// copie est retirée). Un jeu dont le disque est absent est laissé pour plus tard. Rend le nombre de jeux migrés.
    pub fn migrer_medias(&self) -> Resultat<usize> {
        let mut n = 0;
        for j in self.registre().tous()? {
            let ancien = self.ancien_dossier_medias(j.id);
            let nouveau = medias_du_jeu(&j);
            if !ancien.is_dir() || nouveau.exists() || !Path::new(&j.dossier).is_dir() {
                continue;
            }
            match deplacer_verifie(&ancien, &nouveau) {
                Ok(f) => {
                    self.journaliser(&format!("médias du jeu {} rangés dans son dossier ({f} fichier(s))", j.id));
                    n += 1;
                }
                Err(e) => self.journaliser(&format!("médias du jeu {} : migration remise à plus tard ({e:?})", j.id)),
            }
        }
        Ok(n)
    }

    /// Les jeux du PC que le profil ouvert a le droit de voir (ceux de son catalogue), avec leur progression.
    pub async fn jeux_du_pc(&self) -> Resultat<Vec<JeuPcVu>> {
        let s = self.session().await?;
        self.jeux_du_pc_de(&s)
    }

    /// `jeux_du_pc` pour une session déjà lue (lot S4 : la sauvegarde ne lit la session qu'une fois).
    pub fn jeux_du_pc_de(&self, s: &crate::noyau::Session) -> Resultat<Vec<JeuPcVu>> {
        let tous = self.registre().tous()?;
        // Les jeux importés reliés à une fiche que ce profil voit (lu AVANT de prendre le verrou du cache).
        let reliees = self.reliees(&s)?;
        let c = s.verrou();
        let mut vus = Vec::new();
        for j in tous {
            let fiche_reliee = reliees.iter().find(|(l, _)| *l == j.id).map(|(_, f)| *f);
            // Visible par lui-même, ou par la fiche où il a été réuni (contrat 1.14, pas encore rattaché) ; ou un import
            // d'un autre profil relié à une fiche que ce profil voit (contrat 1.21 : il peut y jouer).
            let sien = c.visible_ou_reuni(j.id)?;
            if sien || fiche_reliee.is_some() {
                let recus = j.recus();
                let fiche = if j.id > 0 { Some(c.reuni_vers(j.id)?.unwrap_or(j.id)) } else { fiche_reliee };
                let titre_fiche = match fiche_reliee {
                    Some(f) => c.jeu(f)?.map(|x| x.titre),
                    None => None,
                };
                vus.push(JeuPcVu { jeu: j, recus, fiche, titre_fiche, d_un_autre: !sien });
            }
        }
        Ok(vus)
    }

    pub fn proposer_emplacements(&self, emplacements: &Emplacements, plateforme: &str, taille: u64) -> Vec<EmplacementPropose> {
        proposer(emplacements, plateforme, taille)
    }

    /// Met un jeu dans la ludothèque de ce PC : vérifie la version et la place, garde ses médias (fiche, jaquette,
    /// documents), puis le met en file de téléchargement. L'appelant lance ensuite la file.
    pub async fn ajouter(
        &self,
        id: i64,
        version: i64,
        emplacement: &str,
        emplacements: &Emplacements,
    ) -> Resultat<JeuPc> {
        self.ajouter_versions(id, version, &[], emplacement, emplacements).await
    }

    /// Pareil, avec d'AUTRES versions du même jeu sur la même ligne (régions d'une ROM, ✅ Seb 28/10 : « choisir sa
    /// version au lancement ») : un seul contrôle de place pour le tout, chaque fichier noté sous SA version, jamais un
    /// nom en double (jamais renommé), et seulement des ROM ou images disque simples (`version_simple`). `version` est
    /// celle lancée par défaut.
    pub async fn ajouter_versions(
        &self,
        id: i64,
        version: i64,
        autres: &[i64],
        emplacement: &str,
        emplacements: &Emplacements,
    ) -> Resultat<JeuPc> {
        // Un jeu de Firehouse a un numéro POSITIF : un numéro négatif est celui d'un jeu importé (`est_importe`), jamais
        // effacé du disque — il ne doit jamais entrer ici.
        if id <= 0 {
            return Err(Erreur::Refus("Ce jeu ne vient pas de Firehouse : il ne peut pas être téléchargé.".into()));
        }
        let s = self.session().await?;
        let c = client(&s)?;
        // Une fiche réunie à une autre (contrat 1.14 : une ancienne sauvegarde, un vieux lien) : la nouvelle — les
        // numéros de version sont gardés tels quels par Firehouse.
        // (`reuni_vers` laisse à une fiche vivante son numéro.)
        let id = s.verrou().reuni_vers(id)?.unwrap_or(id);
        // Déjà sur ce PC : une carte de plus (e-Reader) ou une AUTRE version (région) sur la même ligne ; la même
        // version : refusée.
        let existant = self.registre().jeu(id)?;
        if existant.as_ref().is_some_and(|e| !crate::jeux_pc::a_cartes(&e.plateforme) && e.fichiers.iter().any(|f| f.version.unwrap_or(e.version) == version)) {
            return Err(Erreur::Refus("Ce jeu est déjà dans la ludothèque de ce PC.".into()));
        }
        // La fiche d'abord : une fiche cachée à ce profil répond « inconnu » AVANT tout (jamais un indice qu'elle existe).
        let fiche = s.source.fiche(id).await?;
        // Un jeu importé de ce PC rattaché à cette fiche (contrat 1.21), y compris à une fiche depuis RÉUNIE à celle-ci
        // (contrat 1.14) : il est déjà là, jamais retéléchargé.
        let deja = {
            let c = s.verrou();
            let correspondances = self.registre().correspondances()?;
            correspondances.into_iter().find(|(_, media, _)| *media == id || c.reuni_vers(*media).ok().flatten() == Some(id)).map(|(local, _, _)| local)
        };
        if let Some(local) = deja {
            let titre = self.registre().jeu(local)?.map(|j| j.titre).unwrap_or_default();
            return Err(Erreur::Refus(format!("Ce jeu est déjà sur ce PC (importé de ton disque : « {titre} ») : rien à télécharger.")));
        }
        let titre = fiche["titre"].as_str().unwrap_or("Jeu").to_string();
        let plateforme = fiche["plateforme"].as_str().unwrap_or("Autres").to_string();
        // Une autre version d'un jeu déjà sur le PC : dans SON dossier (l'emplacement n'y change rien).
        if let Some(e) = existant.as_ref().filter(|e| !crate::jeux_pc::a_cartes(&e.plateforme)) {
            if !autres.is_empty() {
                return Err(Erreur::Refus("Une version à la fois pour un jeu déjà sur ce PC.".into()));
            }
            return self.ajouter_une_version(e.clone(), version, &fiche);
        }

        // L'emplacement doit être l'un de ceux réglés pour ce système : l'interface ne peut pas écrire ailleurs.
        if !emplacements.pour(&plateforme).iter().any(|e| e == emplacement) {
            return Err(Erreur::Reglage(format!(
                "« {emplacement} » n'est pas un emplacement réglé pour {plateforme}. Règle-le dans « Réglages »."
            )));
        }
        // Même réglé (avant la 0.128.0, l'interface l'acceptait) : jamais la racine d'un disque, Windows ou Documents.
        // Le réglage reste tel quel ; seule l'installation y est refusée, rien n'est créé.
        if let Some(m) = crate::commandes::refus_dossier_jeux(Path::new(emplacement)) {
            return Err(Erreur::Reglage(m));
        }
        let trouver = |numero: i64| {
            fiche["versions"]
                .as_array()
                .and_then(|l| l.iter().find(|v| v["telechargement_id"].as_i64() == Some(numero)))
                .ok_or_else(|| Erreur::Introuvable("Cette version n'existe plus dans Firehouse : relis la fiche.".into()))
        };
        let v = trouver(version)?;
        let mut fichiers = fichiers_de_version(v, None)?;
        if fichiers.is_empty() {
            return Err(Erreur::Refus("Cette version n'a aucun fichier à télécharger.".into()));
        }
        // Les autres versions cochées : seulement pour un jeu qui n'est pas encore sur le PC, et des ROM ou images disque
        // simples (rien n'y est décompressé : aucune version ne touche une autre).
        let mut vues = vec![version];
        let autres: Vec<i64> = autres.iter().copied().filter(|a| *a != version).collect();
        if !autres.is_empty() {
            if existant.is_some() || crate::jeux_pc::a_cartes(&plateforme) {
                return Err(Erreur::Refus("Plusieurs versions à la fois : seulement pour un jeu qui n'est pas encore sur ce PC.".into()));
            }
            if !crate::partie::version_simple(v) {
                return Err(Erreur::Refus("Plusieurs versions à la fois : seulement pour des ROM ou des images disque.".into()));
            }
        }
        for &a in &autres {
            if vues.contains(&a) {
                continue;
            }
            let va = trouver(a)?;
            if !crate::partie::version_simple(va) {
                return Err(Erreur::Refus("Plusieurs versions à la fois : seulement pour des ROM ou des images disque.".into()));
            }
            for f in fichiers_de_version(va, Some(a))? {
                // Deux versions qui ont un fichier du même nom : refusé (une ROM n'est jamais renommée).
                // (Sans casse, accents compris : comme NTFS.)
                if fichiers.iter().any(|x| x.nom.to_lowercase() == f.nom.to_lowercase()) {
                    return Err(Erreur::Refus(format!("Deux des versions choisies ont un fichier du même nom (« {} ») : choisis-en une seule.", f.nom)));
                }
                fichiers.push(f);
            }
            vues.push(a);
        }
        // Une carte de plus pour un jeu à cartes déjà sur ce PC : ajoutée à SA ligne, sous SA version.
        if let Some(e) = existant {
            return self.ajouter_une_carte(e, version, fichiers);
        }
        let total: u64 = fichiers.iter().map(|f| f.taille).sum();

        let libre = place_libre(Path::new(emplacement)).ok_or_else(|| {
            Erreur::Disque(format!("Dossier introuvable : {emplacement} (disque débranché ou partage absent ?)."))
        })?;
        if libre < total + MARGE_LIBRE {
            return Err(Erreur::Disque(format!(
                "Pas assez de place dans {emplacement} : il faut {} Mo (plus 1 Go de marge), il en reste {} Mo.",
                total / 1_000_000,
                libre / 1_000_000
            )));
        }

        let nom = match fiche["annee"].as_i64() {
            Some(a) => format!("{titre} ({a})"),
            None => titre.clone(),
        };
        // Un emplacement PROPRE à ce système (ex. E:JeuxMS-DOS) reçoit les jeux directement ; un emplacement par
        // défaut, partagé par tous les systèmes, les range dans un sous-dossier au nom du système.
        let propre_au_systeme = emplacements.systemes.get(&plateforme).is_some_and(|l| l.iter().any(|e| e == emplacement));
        let base = if propre_au_systeme {
            Path::new(emplacement).to_path_buf()
        } else {
            Path::new(emplacement).join(nom_de_dossier(&plateforme))
        };
        let mut dossier = base.join(nom_de_dossier(&nom));
        let occupe = |d: &Path| std::fs::read_dir(d).is_ok_and(|mut l| l.next().is_some());
        if occupe(&dossier) {
            dossier = base.join(nom_de_dossier(&format!("{nom} [{id}]")));
            if occupe(&dossier) {
                return Err(Erreur::Refus(format!(
                    "Le dossier {} existe déjà et n'est pas vide : Frogtend n'écrit pas par-dessus.",
                    dossier.display()
                )));
            }
        }

        let jeu = JeuPc {
            id,
            version,
            titre,
            plateforme,
            dossier: dossier.to_string_lossy().into(),
            etat: Etat::Attente,
            total,
            fichiers,
            message: None,
            ajoute_le: maintenant(),
            ajoute_par: s.profil.id.clone(),
            installation: None,
            temps_jeu: 0,
            derniere_partie: None,
        };
        self.garder_medias(&s, c, id, &fiche, &medias_du_jeu(&jeu)).await?;
        self.registre().ajouter(&jeu)?;
        Ok(jeu)
    }

    /// Ajoute les fichiers d'une carte (version) à la ligne d'un jeu à cartes déjà sur ce PC, puis la remet en file. Une
    /// carte déjà là, un nom déjà pris (jamais rien par-dessus) ou pas assez de place : refusé.
    fn ajouter_une_carte(&self, e: JeuPc, version: i64, fichiers: Vec<FichierJeu>) -> Resultat<JeuPc> {
        let de = |f: &FichierJeu| f.version.unwrap_or(e.version);
        if e.fichiers.iter().any(|f| de(f) == version) {
            return Err(Erreur::Refus("Cette carte est déjà sur ce PC.".into()));
        }
        if let Some(f) = fichiers.iter().find(|f| e.fichiers.iter().any(|x| x.nom.eq_ignore_ascii_case(&f.nom))) {
            return Err(Erreur::Refus(format!("Un fichier « {} » est déjà dans le dossier du jeu : Frogtend n'écrit pas par-dessus.", f.nom)));
        }
        let ajout: u64 = fichiers.iter().map(|f| f.taille).sum();
        let libre = place_libre(Path::new(&e.dossier)).or_else(|| Path::new(&e.dossier).parent().and_then(place_libre));
        if libre.is_some_and(|l| l < ajout + MARGE_LIBRE) {
            return Err(Erreur::Disque("Pas assez de place sur ce disque pour cette carte.".into()));
        }
        let mut tous = e.fichiers.clone();
        tous.extend(fichiers.into_iter().map(|f| FichierJeu { version: Some(version), ..f }));
        self.registre().changer_fichiers(e.id, &tous, true)?;
        Ok(self.registre().jeu(e.id)?.unwrap_or(e))
    }

    /// Ajoute une AUTRE version (région) à un jeu de Firehouse déjà sur le PC (✅ Seb 28/10) : ses fichiers sur la même
    /// ligne, sous SA version, avec SON état (`versions_pc`) — la ligne reste « téléchargée », le jeu jouable pendant
    /// l'arrivée. Seulement des ROM ou images disque simples (la version de la ligne aussi), jamais un nom déjà pris
    /// (registre, disque ou fichier décompressé : jamais rien par-dessus, jamais renommé). La fiche gardée sur le PC
    /// est complétée (la nouvelle, plus les versions de l'ancienne qu'elle n'a plus).
    fn ajouter_une_version(&self, e: JeuPc, version: i64, fiche: &Value) -> Resultat<JeuPc> {
        if e.etat != Etat::Telecharge {
            return Err(Erreur::Refus("Ce jeu n'a pas fini d'arriver : ajoute une autre version quand il sera là.".into()));
        }
        if e.installation.as_ref().is_some_and(|i| i.boutique.is_some() || i.lanceur.is_some()) {
            return Err(Erreur::Refus("Ce jeu ne se lance pas par un émulateur : une seule version possible.".into()));
        }
        if self.registre().versions_ajoutees(e.id)?.iter().any(|v| v.version == version) {
            return Err(Erreur::Refus("Cette version est déjà en route vers ce PC.".into()));
        }
        let trouver = |f: &Value, n: i64| f["versions"].as_array().and_then(|l| l.iter().find(|v| v["telechargement_id"].as_i64() == Some(n)).cloned());
        let v = trouver(fiche, version).ok_or_else(|| Erreur::Introuvable("Cette version n'existe plus dans Firehouse : relis la fiche.".into()))?;
        let locale = self.fiche_locale(e.id).unwrap_or(Value::Null);
        let de_la_ligne = trouver(&locale, e.version).or_else(|| trouver(fiche, e.version)).unwrap_or(Value::Null);
        if !crate::partie::version_simple(&v) || !crate::partie::version_simple(&de_la_ligne) {
            return Err(Erreur::Refus("Plusieurs versions : seulement pour des ROM ou des images disque.".into()));
        }
        let fichiers = fichiers_de_version(&v, Some(version))?;
        if fichiers.is_empty() {
            return Err(Erreur::Refus("Cette version n'a aucun fichier à télécharger.".into()));
        }
        let dossier = Path::new(&e.dossier);
        let extraits = e.installation.as_ref().map(|i| i.extraits.clone()).unwrap_or_default();
        for f in &fichiers {
            let bas = f.nom.to_lowercase();
            let pris = e.fichiers.iter().any(|x| x.nom.to_lowercase() == bas)
                || extraits.iter().any(|x| x.to_lowercase() == bas)
                || crate::jeux_pc::chemin_de_fichier_sur(&f.nom).is_ok_and(|r| dossier.join(&r).exists() || PathBuf::from(format!("{}.part", dossier.join(&r).to_string_lossy())).exists());
            if pris {
                return Err(Erreur::Refus(format!("Un fichier « {} » est déjà dans le dossier du jeu : Frogtend n'écrit pas par-dessus.", f.nom)));
            }
        }
        let ajout: u64 = fichiers.iter().map(|f| f.taille).sum();
        let libre = place_libre(dossier).or_else(|| dossier.parent().and_then(place_libre));
        if libre.is_some_and(|l| l < ajout + MARGE_LIBRE) {
            return Err(Erreur::Disque("Pas assez de place sur ce disque pour cette version.".into()));
        }
        // La fiche gardée : la nouvelle, plus les versions de l'ancienne qu'elle n'a plus (toujours sur le PC).
        let mut nouvelle = fiche.clone();
        if let (Some(l), Some(anciennes)) = (nouvelle["versions"].as_array_mut(), locale["versions"].as_array()) {
            for a in anciennes {
                if !l.iter().any(|x| x["telechargement_id"] == a["telechargement_id"]) {
                    l.push(a.clone());
                }
            }
        }
        let medias = medias_du_jeu(&e);
        std::fs::create_dir_all(&medias)?;
        crate::medias::ecrire(&medias.join("fiche.json"), &serde_json::to_vec_pretty(&nouvelle).unwrap_or_default())?;
        // Sous le verrou des jeux occupés (celui des retraits et de la file) : jamais pendant une partie ou un retrait ;
        // la ligne RELUE juste avant d'écrire, et écrite sans relâcher le verrou (une version ajoutée ou retirée entre
        // temps n'est jamais écrasée).
        let o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
        if o.get(&e.id).copied().unwrap_or(0) > 0 {
            return Err(Erreur::Refus("Ce jeu est en cours (une partie, ou une autre action) : réessaie quand il aura fini.".into()));
        }
        let actuelle = self.registre().jeu(e.id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est plus sur ce PC.".into()))?;
        if let Some(f) = fichiers.iter().find(|f| actuelle.fichiers.iter().any(|x| x.nom.to_lowercase() == f.nom.to_lowercase())) {
            return Err(Erreur::Refus(format!("Un fichier « {} » est déjà dans le dossier du jeu : Frogtend n'écrit pas par-dessus.", f.nom)));
        }
        let mut tous = actuelle.fichiers.clone();
        tous.extend(fichiers);
        self.registre().changer_fichiers(e.id, &tous, false)?;
        self.registre().ajouter_version(e.id, version, &maintenant())?;
        drop(o);
        self.journaliser(&format!("jeu {} : version {version} ajoutée ({} fichier(s))", e.id, tous.len() - actuelle.fichiers.len()));
        Ok(self.registre().jeu(e.id)?.unwrap_or(e))
    }

    /// Retire UNE version AJOUTÉE (région) d'un jeu, reçue ou pas encore : ses fichiers seulement (et leurs `.part`),
    /// jamais la version de la ligne (retirer le jeu, alors), jamais pendant une partie. Les parties restent chez
    /// l'émulateur. Si c'était la version ⭐, celle de la ligne le redevient. Rend la ligne à jour.
    pub async fn retirer_version(&self, id: i64, version: i64) -> Resultat<JeuPc> {
        let e = self.registre().jeu(id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est pas sur ce PC.".into()))?;
        if crate::jeux_pc::a_cartes(&e.plateforme) {
            return self.retirer_carte(id, version).await;
        }
        if version == e.version {
            return Err(Erreur::Refus("C'est la version d'origine de ce jeu : elle ne se retire pas seule. Retire le jeu entier si tu n'en veux plus.".into()));
        }
        if e.etat != Etat::Telecharge {
            return Err(Erreur::Refus("Ce jeu n'a pas fini d'arriver : annule son téléchargement, ou attends qu'il soit là.".into()));
        }
        // Sous le verrou des jeux occupés (le même que la file prend avant une version) : une partie en cours → refus ;
        // sinon la version en attente passe en pause, la file ne la prendra plus.
        let en_route = {
            let o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
            if o.get(&id).copied().unwrap_or(0) > 0 {
                return Err(Erreur::Refus("Ce jeu est en cours (une partie, ou une autre action) : réessaie quand il aura fini.".into()));
            }
            let l = self.registre().versions_ajoutees(id)?;
            if l.iter().any(|v| v.version == version && v.etat == Etat::Attente) {
                self.registre().noter_version(id, version, Etat::Pause, None)?;
            }
            l.iter().any(|v| v.version == version && v.etat == Etat::EnCours)
        };
        // Elle arrive en ce moment : arrêtée d'abord (au plus 10 s) ; ses `.part` partent ensuite avec elle.
        if en_route {
            self.attendre_arret(id).await;
        }
        let _occupe = self.occuper(id);
        // Relue APRÈS l'attente : une version ajoutée entre-temps n'est jamais effacée de la ligne.
        let e = self.registre().jeu(id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est plus sur ce PC.".into()))?;
        let de = |f: &FichierJeu| f.version.unwrap_or(e.version);
        let (partent, restent): (Vec<FichierJeu>, Vec<FichierJeu>) = e.fichiers.iter().cloned().partition(|f| de(f) == version);
        if partent.is_empty() {
            self.registre().oublier_version(id, version)?;
            return Err(Erreur::Introuvable("Cette version n'est pas sur ce PC.".into()));
        }
        let dossier = Path::new(&e.dossier);
        for f in &partent {
            let p = dossier.join(crate::jeux_pc::chemin_de_fichier_sur(&f.nom)?);
            if crate::garde::sous(&p, dossier) && !crate::garde::lien_entre(dossier, &p) {
                let _ = std::fs::remove_file(format!("{}.part", p.to_string_lossy()));
                // Un fichier qui ne part pas (ouvert ailleurs) : rien n'est changé (pas d'orphelin).
                if p.is_file() {
                    std::fs::remove_file(&p).map_err(|_| Erreur::Disque(format!("« {} » ne peut pas être retiré (ouvert ailleurs ?) : rien n'a changé.", f.nom)))?;
                }
            }
        }
        self.registre().changer_fichiers(id, &restent, false)?;
        self.registre().oublier_version(id, version)?;
        // L'installation : la version retirée sort du choix ; si elle était ⭐, celle de la ligne le redevient. (Lue
        // d'abord : jamais le verrou du registre tenu pendant qu'on y réécrit.)
        let lue = self.registre().jeu(id)?;
        if let Some(j) = lue {
            if let Some(mut i) = j.installation.clone() {
                let retires: Vec<PathBuf> = partent.iter().filter_map(|f| crate::jeux_pc::chemin_de_fichier_sur(&f.nom).ok().map(|r| dossier.join(r))).collect();
                if i.fichier_du_jeu.as_ref().is_some_and(|f| retires.contains(&Path::new(&i.dossier).join(f))) {
                    i.fichier_du_jeu = None;
                }
                i.versions.retain(|v| !retires.contains(&PathBuf::from(&v.chemin)));
                if i.fichier_du_jeu.is_none() {
                    if let Some(v) = i.versions.first() {
                        let p = Path::new(&v.chemin);
                        i.dossier = p.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
                        i.fichier_du_jeu = p.file_name().map(|n| n.to_string_lossy().to_string());
                    }
                }
                if i.versions.len() < 2 {
                    i.versions.clear();
                }
                self.registre().changer_installation(id, Some(&i))?;
            }
        }
        self.journaliser(&format!("jeu {id} : version {version} retirée ({} fichier(s))", partent.len()));
        Ok(self.registre().jeu(id)?.unwrap_or(e))
    }

    /// Retire UNE carte (version) d'un jeu à cartes : ses fichiers seulement (et leurs `.part`), jamais rien d'autre du
    /// dossier, jamais la dernière carte (retirer le jeu, alors). Rend la ligne à jour.
    pub async fn retirer_carte(&self, id: i64, version: i64) -> Resultat<JeuPc> {
        let e = self.registre().jeu(id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est pas sur ce PC.".into()))?;
        if !crate::jeux_pc::a_cartes(&e.plateforme) {
            return Err(Erreur::Refus("Ce jeu n'a pas de cartes : retire le jeu entier.".into()));
        }
        // Jamais pendant un téléchargement ou une partie de ce jeu : un fichier ouvert ne part pas, et la file finirait
        // avec l'ancienne liste.
        if e.etat == Etat::EnCours || self.utilise(id) {
            return Err(Erreur::Refus("Ce jeu est en cours (téléchargement ou partie) : réessaie quand il aura fini.".into()));
        }
        let _occupe = self.occuper(id);
        // La 1re carte porte la version de la ligne (notes, sauvegarde) : elle ne se retire pas seule.
        if version == e.version {
            return Err(Erreur::Refus("C'est la première carte de ce jeu : elle ne se retire pas seule. Retire le jeu entier si tu n'en veux plus.".into()));
        }
        let de = |f: &FichierJeu| f.version.unwrap_or(e.version);
        let (partent, restent): (Vec<FichierJeu>, Vec<FichierJeu>) = e.fichiers.iter().cloned().partition(|f| de(f) == version);
        if partent.is_empty() {
            return Err(Erreur::Introuvable("Cette carte n'est pas sur ce PC.".into()));
        }
        let dossier = Path::new(&e.dossier);
        for f in &partent {
            let rel = crate::jeux_pc::chemin_de_fichier_sur(&f.nom)?;
            let p = dossier.join(&rel);
            if crate::garde::sous(&p, dossier) && !crate::garde::lien_entre(dossier, &p) {
                let _ = std::fs::remove_file(format!("{}.part", p.to_string_lossy()));
                // Un fichier qui ne part pas (ouvert ailleurs) : la ligne n'est PAS changée (pas d'orphelin).
                if p.is_file() {
                    std::fs::remove_file(&p).map_err(|_| Erreur::Disque(format!("« {} » ne peut pas être retiré (ouvert ailleurs ?) : rien n'a changé.", f.nom)))?;
                }
            }
        }
        self.registre().changer_fichiers(id, &restent, false)?;
        // Ses bandes décompressées (dossier propre à Frogtend, refait à la prochaine lecture si besoin).
        let bandes = crate::ereader::dossier_des_bandes(&dossier_frogtend(&e), version);
        if bandes.starts_with(dossier.join("Frogtend")) && bandes.is_dir() && !crate::garde::lien_entre(dossier, &bandes) {
            let _ = std::fs::remove_dir_all(&bandes);
        }
        // Tout ce qui reste est là, à la bonne taille (la carte fautive retirée) : le jeu redevient jouable.
        let complet = restent.iter().all(|f| crate::jeux_pc::chemin_de_fichier_sur(&f.nom).is_ok_and(|r| std::fs::metadata(dossier.join(r)).is_ok_and(|m| m.len() == f.taille)));
        if complet && e.etat != Etat::Telecharge {
            self.registre().changer_etat(id, Etat::Telecharge, None)?;
        }
        self.journaliser(&format!("jeu {id} : carte {version} retirée ({} fichier(s))", partent.len()));
        Ok(self.registre().jeu(id)?.unwrap_or(e))
    }

    /// Garde sur le PC tout ce qui sert au jeu hors ligne : fiche, jaquette (en grand et en miniature), documents.
    async fn garder_medias(&self, s: &Session, c: &Client, id: i64, fiche: &Value, dossier: &Path) -> Resultat<()> {
        let dossier = dossier.to_path_buf();
        std::fs::create_dir_all(dossier.join("annexes"))?;
        std::fs::write(dossier.join("fiche.json"), serde_json::to_vec_pretty(fiche).unwrap())?;
        if let Some(img) = s.source.media(id, "jaquette", Some(LARGEUR_GRANDE)).await? {
            std::fs::write(dossier.join("jaquette.img"), &img.octets)?;
        }
        if let Some(img) = s.source.media(id, "jaquette", Some(LARGEUR_MINIATURE)).await? {
            std::fs::write(dossier.join(format!("jaquette-{LARGEUR_MINIATURE}.img")), &img.octets)?;
        }
        for a in fiche["annexes"].as_array().cloned().unwrap_or_default() {
            let (Some(i), Some(cle)) = (a["i"].as_u64(), a["cle"].as_str()) else { continue };
            let route = format!("/annexe/{id}/{i}?cle={}", encoder(cle));
            if a["texte"].as_bool() == Some(true) {
                let v: Value = c.obtenir_json(&route).await?;
                std::fs::write(dossier.join("annexes").join(format!("{i}.json")), serde_json::to_vec_pretty(&v).unwrap())?;
            } else if let Reponse::Corps { octets, type_contenu, .. } = c.obtenir(&route, None).await? {
                let titre = nom_de_dossier(a["titre"].as_str().unwrap_or("Document"));
                let nom = format!("{i} - {titre}.{}", extension(&octets, type_contenu.as_deref()));
                std::fs::write(dossier.join("annexes").join(nom), &octets)?;
            }
        }
        Ok(())
    }

    /// Fait tourner la file : télécharge les jeux en attente l'un après l'autre, avec le jeton de la session donnée.
    /// Ne fait rien si la file tourne déjà.
    pub async fn executer_file(&self, s: Arc<Session>, emettre: &(dyn Fn(Evenement) + Send + Sync)) -> Resultat<()> {
        // La demande est notée AVANT de regarder si la file tourne : une file qui se termine au même instant la voit
        // forcément (jamais un réveil perdu entre « elle tourne » et « elle vient de finir »).
        self.relance_demandee.store(true, Ordering::SeqCst);
        if self.file_active.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let mut deja_retentee = false;
        loop {
            // Chaque tour prend en compte les demandes faites jusqu'ici.
            self.relance_demandee.store(false, Ordering::SeqCst);
            let resultat = self.boucle_file(&s, emettre).await;
            let erreur = resultat.is_err();
            if !self.finir_tour(erreur, deja_retentee) {
                return resultat;
            }
            // Une erreur avec une demande en attente : UN seul tour de plus (jamais une boucle sur une erreur).
            deja_retentee |= erreur;
        }
    }

    /// La fin d'un tour de la file : elle est rendue ; `true` s'il faut refaire un tour (une demande est arrivée pendant
    /// celui-ci, et ce tour a repris la file). Après une erreur déjà retentée une fois : jamais.
    pub(crate) fn finir_tour(&self, erreur: bool, deja_retentee: bool) -> bool {
        self.file_active.store(false, Ordering::SeqCst);
        if !self.relance_demandee.load(Ordering::SeqCst) || (erreur && deja_retentee) {
            return false;
        }
        !self.file_active.swap(true, Ordering::SeqCst)
    }

    async fn boucle_file(&self, s: &Session, emettre: &(dyn Fn(Evenement) + Send + Sync)) -> Resultat<()> {
        let c = client(s)?;
        loop {
            // Les jeux entiers d'abord ; puis les versions ajoutées à un jeu déjà là (jamais à la place d'un jeu). Un jeu
            // occupé (partie, pose de mod) est sauté : il reste en attente ; quand il est rendu, `liberer` redemande la
            // file (qui refait un tour si elle tourne encore), sauf si la partie va être relancée depuis le menu en jeu.
            let occupes = self.ids_occupes();
            let Some(jeu) = self.registre().prochain_hors(&occupes)? else {
                // (Lue avant : le verrou du registre n'est jamais tenu pendant le téléchargement.)
                let suivante = self.registre().prochaine_version_hors(&occupes)?;
                match suivante {
                    Some((id, version)) => {
                        self.telecharger_une_version(c, id, version, emettre).await?;
                        continue;
                    }
                    None => return Ok(()),
                }
            };
            let arret = Arc::new(AtomicBool::new(false));
            {
                // Sous le verrou des jeux occupés (celui du rattachement) : un jeu rattaché entre-temps est repris au
                // tour suivant sous son nouveau numéro.
                let o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
                // Occupé entre-temps : laissé en attente (le tour suivant le saute, sans boucler à vide).
                if o.contains_key(&jeu.id) || self.registre().jeu(jeu.id)?.is_none() {
                    continue;
                }
                *self.en_cours.lock().unwrap_or_else(|e| e.into_inner()) = Some((jeu.id, arret.clone()));
            }
            self.registre().changer_etat(jeu.id, Etat::EnCours, None)?;
            emettre(Evenement::Etat { jeu: jeu.id, etat: Etat::EnCours, message: None });

            let issue = telecharger_jeu(c, &jeu, &arret, &|p| emettre(Evenement::Progres(p))).await;
            *self.en_cours.lock().unwrap_or_else(|e| e.into_inner()) = None;
            // Une fiche réunie pendant l'attente (contrat 1.14) : le jeu est rattaché à la nouvelle (mêmes versions,
            // mêmes fichiers) et reprend sa place dans la file sous son nouveau numéro, le reçu gardé.
            if let Err(Erreur::Fusionne { nouveau, .. }) = &issue {
                let f = crate::ludotheque::Fusion { ancien: jeu.id, nouveau: *nouveau, le: None };
                // Le 410 prouve que l'ancien numéro n'est plus une fiche vivante : il sort du catalogue gardé.
                let garde = {
                    let mut c = s.verrou();
                    c.retirer_reunie(jeu.id).and_then(|_| c.garder_fusions(&[f], false))
                };
                // Plus « en cours » (un jeu en cours n'est jamais rattaché) : en attente, comme avant d'être pris.
                self.registre().changer_etat(jeu.id, Etat::Attente, None)?;
                if garde.is_ok() && self.appliquer_fusions(s).await.contains(&(jeu.id, *nouveau)) {
                    self.registre().changer_etat(*nouveau, Etat::Attente, None)?;
                    emettre(Evenement::Etat { jeu: *nouveau, etat: Etat::Attente, message: None });
                    continue;
                }
            }
            let (etat, message) = match issue {
                Ok(Issue::Termine) => (Etat::Telecharge, None),
                Ok(Issue::Pause) => (Etat::Pause, None),
                Err(e) => {
                    self.journaliser(&format!("téléchargement du jeu {} : {e:?}", jeu.id));
                    (Etat::Erreur, Some(e.to_string()))
                }
            };
            // Un jeu annulé pendant le téléchargement n'est plus dans le registre : on n'y réécrit rien.
            if self.registre().jeu(jeu.id)?.is_some() {
                self.registre().changer_etat(jeu.id, etat, message.as_deref())?;
            }
            // Une ROM ou une image disque (rien à installer) : prête à jouer dès maintenant, AVANT de le dire.
            if etat == Etat::Telecharge {
                self.installer_a_l_arrivee(jeu.id, &s.profil.id).await;
            }
            emettre(Evenement::Etat { jeu: jeu.id, etat, message });
        }
    }

    /// Télécharge UNE version ajoutée à un jeu du PC : ses fichiers seulement, son état à elle (la ligne du jeu n'est
    /// jamais touchée : il reste jouable) ; reçue, elle entre dans le choix au lancement s'il est installé.
    async fn telecharger_une_version(&self, c: &Client, id: i64, version: i64, emettre: &(dyn Fn(Evenement) + Send + Sync)) -> Resultat<()> {
        let arret = Arc::new(AtomicBool::new(false));
        // Prise sous le verrou des jeux occupés (celui de `retirer_version`) : seulement si elle est TOUJOURS en attente
        // (retirée ou mise en pause entre-temps : laissée).
        let j = {
            let o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
            // Le jeu est occupé (partie, pose de mod) : la version reste en attente ; `liberer` relance la file.
            if o.contains_key(&id) {
                return Ok(());
            }
            let Some(j) = self.registre().jeu(id)? else {
                self.registre().oublier_version(id, version)?;
                return Ok(());
            };
            let toujours = self.registre().versions_ajoutees(id)?.iter().any(|v| v.version == version && v.etat == Etat::Attente);
            if !toujours {
                return Ok(());
            }
            self.registre().noter_version(id, version, Etat::EnCours, None)?;
            *self.en_cours.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, arret.clone()));
            j
        };
        // Quoi qu'il arrive ensuite (même une erreur), le jeu n'est plus « en cours de téléchargement » en sortant.
        struct Liberer<'a>(&'a Noyau);
        impl Drop for Liberer<'_> {
            fn drop(&mut self) {
                *self.0.en_cours.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
        let liberer = Liberer(self);
        emettre(Evenement::Version { jeu: id, version, etat: Etat::EnCours, message: None });
        let mut seule = j.clone();
        seule.fichiers.retain(|f| f.version.unwrap_or(j.version) == version);
        // Le total vérifié à la fin : celui de CETTE version.
        seule.total = seule.fichiers.iter().map(|f| f.taille).sum();
        let issue = if seule.fichiers.is_empty() {
            Err(Erreur::Introuvable("Cette version n'a plus de fichiers sur ce PC.".into()))
        } else {
            telecharger_jeu(c, &seule, &arret, &|p| emettre(Evenement::ProgresVersion { jeu: id, version, recus: p.recus, total: p.total, debit: p.debit })).await
        };
        drop(liberer);
        // Retirée pendant le téléchargement : rien n'est réécrit (et `noter_version` ne la recrée jamais).
        let _occupe = self.occuper(id);
        if !self.registre().versions_ajoutees(id)?.iter().any(|v| v.version == version) {
            return Ok(());
        }
        let (etat, message) = match issue {
            Ok(Issue::Termine) => (Etat::Telecharge, None),
            Ok(Issue::Pause) => (Etat::Pause, None),
            Err(e) => {
                self.journaliser(&format!("téléchargement de la version {version} du jeu {id} : {e:?}"));
                (Etat::Erreur, Some(e.to_string()))
            }
        };
        self.registre().noter_version(id, version, etat, message.as_deref())?;
        // Reçue, et le jeu est installé : elle S'AJOUTE au choix au lancement (les autres entrées, y compris un fichier
        // décompressé pour jouer, et la version ⭐ ne changent pas).
        if etat == Etat::Telecharge {
            // (Lue d'abord : le verrou du registre n'est jamais tenu pendant qu'on y réécrit.)
            let lue = self.registre().jeu(id)?;
            if let Some(j) = lue.filter(|j| j.installation.as_ref().is_some_and(|i| i.boutique.is_none() && i.lanceur.is_none())) {
                if let Err(e) = self.ajouter_version_au_choix(&j, version) {
                    self.journaliser(&format!("jeu {id} : version {version} reçue mais pas ajoutée au choix ({e:?})"));
                }
            }
        }
        emettre(Evenement::Version { jeu: id, version, etat, message });
        Ok(())
    }

    /// Attend (au plus 10 s) que le téléchargement en cours de ce jeu se soit arrêté et ait lâché ses fichiers.
    async fn attendre_arret(&self, id: i64) {
        if let Some((en_cours, arret)) = self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            if *en_cours == id {
                arret.store(true, Ordering::SeqCst);
            }
        }
        for _ in 0..100 {
            if self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i) != Some(id) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }

    /// Avant de retirer un jeu entier : ses versions ajoutées en route sont mises en pause (la file ne les reprend
    /// plus) et celle qui arrive est arrêtée.
    pub(crate) async fn arreter_versions(&self, id: i64) -> Resultat<()> {
        // Sous le verrou des jeux occupés (celui que la file prend avant une version) : rien n'est pris entre la
        // lecture et la mise en pause ; « en route » = le téléchargement en cours est celui de ce jeu.
        let en_route = {
            let _o = self.occupes.lock().unwrap_or_else(|e| e.into_inner());
            let versions = self.registre().versions_ajoutees(id)?;
            for v in versions {
                if matches!(v.etat, Etat::Attente | Etat::EnCours) {
                    self.registre().noter_version(id, v.version, Etat::Pause, None)?;
                }
            }
            self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|(i, _)| *i == id)
        };
        if en_route {
            self.attendre_arret(id).await;
        }
        Ok(())
    }

    /// Met un téléchargement en pause (il reprendra où il en était).
    pub fn mettre_en_pause(&self, id: i64) -> Resultat<()> {
        if let Some((en_cours, arret)) = self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            if *en_cours == id {
                arret.store(true, Ordering::SeqCst);
            }
        }
        let j = self.registre().jeu(id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est pas sur ce PC.".into()))?;
        if matches!(j.etat, Etat::Attente | Etat::EnCours) {
            self.registre().changer_etat(id, Etat::Pause, None)?;
        }
        // Ses versions ajoutées en route aussi. (Lues d'abord : jamais le verrou du registre tenu dans la boucle.)
        let versions = self.registre().versions_ajoutees(id)?;
        for v in versions {
            if matches!(v.etat, Etat::Attente | Etat::EnCours) {
                self.registre().noter_version(id, v.version, Etat::Pause, None)?;
            }
        }
        Ok(())
    }

    /// Remet un téléchargement en pause ou en erreur dans la file (l'appelant relance la file).
    pub fn reprendre(&self, id: i64) -> Resultat<()> {
        let j = self.registre().jeu(id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est pas sur ce PC.".into()))?;
        if matches!(j.etat, Etat::Pause | Etat::Erreur) {
            self.registre().changer_etat(id, Etat::Attente, None)?;
        }
        let versions = self.registre().versions_ajoutees(id)?;
        for v in versions {
            if matches!(v.etat, Etat::Pause | Etat::Erreur) {
                self.registre().noter_version(id, v.version, Etat::Attente, None)?;
            }
        }
        Ok(())
    }

    /// Annule le téléchargement d'un jeu PAS ENCORE téléchargé : ses fichiers (et eux seuls), ses médias, sa place
    /// dans le registre. Un jeu complet ne s'enlève pas ici : ses sauvegardes de parties passent avant (lot 3).
    pub async fn annuler(&self, id: i64) -> Resultat<()> {
        let _occupe = self.occuper(id);
        let j = self.registre().jeu(id)?.ok_or_else(|| Erreur::Introuvable("Ce jeu n'est pas sur ce PC.".into()))?;
        if j.etat == Etat::Telecharge {
            return Err(Erreur::Refus(
                "Ce jeu est complet : on ne l'enlève pas d'ici (ses sauvegardes de parties d'abord, bientôt).".into(),
            ));
        }
        self.mettre_en_pause(id)?;
        // Attendre que le téléchargement ait lâché ses fichiers (au plus 10 s).
        for _ in 0..100 {
            if self.en_cours.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(i, _)| *i) != Some(id) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        let dossier = Path::new(&j.dossier);
        // Un jeu à cartes déjà là (une carte AJOUTÉE est en file) : seules les cartes pas encore reçues partent ; le jeu,
        // ses autres cartes, ses médias et son installation restent — jamais tout effacé pour une carte annulée.
        if crate::jeux_pc::a_cartes(&j.plateforme) {
            let complet = |f: &FichierJeu| {
                crate::jeux_pc::chemin_de_fichier_sur(&f.nom).is_ok_and(|r| std::fs::metadata(dossier.join(r)).is_ok_and(|m| m.len() == f.taille))
            };
            let (gardes, partent): (Vec<FichierJeu>, Vec<FichierJeu>) = j.fichiers.iter().cloned().partition(complet);
            if !gardes.is_empty() {
                for f in &partent {
                    let p = dossier.join(crate::jeux_pc::chemin_de_fichier_sur(&f.nom)?);
                    let _ = std::fs::remove_file(format!("{}.part", p.to_string_lossy()));
                    if p.is_file() {
                        std::fs::remove_file(&p)?;
                    }
                }
                self.registre().changer_fichiers(id, &gardes, false)?;
                self.registre().changer_etat(id, Etat::Telecharge, None)?;
                self.journaliser(&format!("jeu {id} : {} carte(s) en attente annulée(s), les autres gardées", partent.len()));
                return Ok(());
            }
        }
        for f in &j.fichiers {
            let rel = crate::jeux_pc::chemin_de_fichier_sur(&f.nom)?;
            let mut part = rel.clone().into_os_string();
            part.push(".part");
            for chemin in [dossier.join(&rel), dossier.join(part)] {
                if chemin.is_file() {
                    std::fs::remove_file(&chemin)?;
                }
            }
            // Un sous-dossier reçu (CHD MAME), seulement s'il est vide.
            if rel.components().count() > 1 {
                if let Some(d) = dossier.join(&rel).parent() {
                    let _ = std::fs::remove_dir(d);
                }
            }
        }
        // Les médias gardés par Frogtend (dans `<jeu>\Frogtend\medias`, ou l'ancien emplacement), puis le dossier du jeu
        // s'il est vide (rien d'autre n'y est effacé).
        self.retirer_medias(&j)?;
        let _ = std::fs::remove_dir(dossier);
        self.registre().retirer(id)
    }

    /// Retire les médias que Frogtend a gardés pour ce jeu, et SEULEMENT eux : `<jeu>\Frogtend\medias` (puis
    /// `Frogtend` s'il est vide), et l'ancien emplacement s'il existe encore.
    pub(crate) fn retirer_medias(&self, j: &JeuPc) -> Resultat<()> {
        let medias = medias_du_jeu(j);
        // Les pages rendues de ses documents (livret, annexes décompressées) ne se servent plus.
        crate::documents::oublier_pages_sous(&medias);
        crate::documents::oublier_pages_sous(&self.ancien_dossier_medias(j.id));
        if medias.starts_with(Path::new(&j.dossier).join("Frogtend")) && medias.is_dir() {
            std::fs::remove_dir_all(&medias)?;
        }
        // Les bandes des cartes e-Reader décompressées par Frogtend (rien d'autre : les parties sont chez mGBA).
        let cartes = dossier_frogtend(j).join("cartes");
        if cartes.starts_with(Path::new(&j.dossier).join("Frogtend")) && cartes.is_dir() && !crate::garde::lien_entre(Path::new(&j.dossier), &cartes) {
            std::fs::remove_dir_all(&cartes)?;
        }
        let mut d = medias.parent().map(Path::to_path_buf);
        while let Some(p) = d {
            if !p.starts_with(Path::new(&j.dossier).join("Frogtend")) || std::fs::remove_dir(&p).is_err() {
                break;
            }
            d = p.parent().map(Path::to_path_buf);
        }
        let ancien = self.ancien_dossier_medias(j.id);
        if ancien.starts_with(self.dossier.join("medias")) && ancien.is_dir() {
            std::fs::remove_dir_all(&ancien)?;
        }
        Ok(())
    }

    /// La fiche gardée sur le PC d'un jeu de la ludothèque (hors ligne), si elle y est.
    pub fn fiche_locale(&self, id: i64) -> Option<Value> {
        let t = std::fs::read(self.dossier_medias(id).join("fiche.json")).ok()?;
        serde_json::from_slice(&t).ok()
    }

    /// La jaquette gardée sur le PC : la miniature pour une petite largeur, sinon la grande.
    pub fn jaquette_locale(&self, id: i64, largeur: Option<u32>) -> Option<Vec<u8>> {
        let d = self.dossier_medias(id);
        let mini = d.join(format!("jaquette-{LARGEUR_MINIATURE}.img"));
        let grande = d.join("jaquette.img");
        let ordre: [&Path; 2] = if largeur.is_some_and(|l| l <= LARGEUR_MINIATURE) { [&mini, &grande] } else { [&grande, &mini] };
        ordre.iter().find_map(|p| std::fs::read(p).ok())
    }

    /// Une annexe texte gardée sur le PC.
    pub fn annexe_texte_locale(&self, id: i64, i: u32) -> Option<Value> {
        let t = std::fs::read(self.dossier_medias(id).join("annexes").join(format!("{i}.json"))).ok()?;
        serde_json::from_slice(&t).ok()
    }

    /// Le chemin d'une annexe FICHIER gardée sur le PC (lue ensuite DANS Frogtend : `annexes.rs`). Un FICHIER
    /// seulement : le dossier où son archive a été décompressée (« 0 - Manuel de Dune ») porte le même début de nom.
    pub fn annexe_fichier_locale(&self, id: i64, i: u32) -> Option<PathBuf> {
        let d = self.dossier_medias(id).join("annexes");
        let mut l: Vec<PathBuf> = std::fs::read_dir(&d)
            .ok()?
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(&format!("{i} - "))))
            .collect();
        l.sort();
        l.into_iter().next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;
    use crate::noyau::Connexion;
    use httpmock::prelude::*;
    use serde_json::json;
    use std::sync::Mutex;

    /// Un Firehouse simulé avec Dune : catalogue, fiche (1 version, 2 fichiers, 1 annexe texte, 1 annexe fichier),
    /// jaquettes et fichiers.
    fn serveur_dune() -> MockServer {
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "MS-DOS", "jeux": 2}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [
                {"id": 110, "titre": "Dune", "plateforme": "MS-DOS", "jaquette": true},
                {"id": 111, "titre": "Dune II", "plateforme": "MS-DOS"}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/110");
            t.status(200).json_body(json!({"ok": true, "jeu": {
                "id": 110, "titre": "Dune", "annee": 1992, "plateforme": "MS-DOS",
                "versions": [{"telechargement_id": 200, "qualite": "Jeu — prêt à jouer",
                              "fichiers": [{"nom": "Dune (1992) [MS-DOS].exe", "taille": 6}, {"nom": "LISEZ-MOI.txt", "taille": 3}]}],
                "annexes": [{"i": 0, "cle": "af:manuel:Manuel", "type": "manuel", "titre": "Manuel de Dune", "taille": 4, "texte": false},
                            {"i": 1, "cle": "af:lancement:DOSBox", "type": "lancement", "titre": "Lancement", "taille": 9, "texte": true}]}}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/110/jaquette").query_param("largeur", "400");
            t.status(200).body([0xFFu8, 0xD8, 0xFF, 4]);
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/media/110/jaquette").query_param("largeur", "1000");
            t.status(200).body([0xFFu8, 0xD8, 0xFF, 1, 2, 3]);
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/annexe/110/0").query_param("cle", "af:manuel:Manuel");
            t.status(200).header("content-type", "application/pdf").body(b"%PDF");
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/annexe/110/1");
            t.status(200).json_body(json!({"ok": true, "titre": "Lancement", "texte": "Lance DUNE.BAT"}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/fichier/110/200/0");
            t.status(200).body(b"DUNE!!");
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/fichier/110/200/1");
            t.status(200).body(b"lis");
        });
        s
    }

    async fn noyau_ouvert(s: &MockServer) -> (tempfile::TempDir, Noyau, Emplacements) {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(&d.path().join("app"), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, Some("j")).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: s.base_url(), simule: false }).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        let jeux = d.path().join("Jeux");
        std::fs::create_dir_all(&jeux).unwrap();
        let e = Emplacements { defaut: vec![jeux.to_string_lossy().into()], ..Default::default() };
        (d, n, e)
    }

    #[tokio::test]
    async fn les_cartes_d_un_jeu_e_reader_s_ajoutent_a_la_meme_ligne_et_se_retirent_une_par_une() {
        use sha1::{Digest, Sha1};
        // Le relevé RÉEL du 25/10 (Pokemon-e TCG, 3 cartes sur 661) ; les contenus servis ici sont des faux, leurs
        // empreintes remplacent celles du relevé.
        let reel: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/simule/ereader-125.json")).unwrap()).unwrap();
        let mut fiche = reel["pokemon"].clone();
        let contenu = |i: usize| format!("carte {i}").into_bytes();
        let sha = |o: &[u8]| Sha1::digest(o).iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut versions = Vec::new();
        for (i, v) in fiche["jeu"]["versions"].as_array_mut().unwrap().iter_mut().enumerate() {
            let c = contenu(i);
            v["fichiers"][0]["sha1"] = json!(sha(&c));
            v["fichiers"][0]["taille"] = json!(c.len());
            versions.push(v["telechargement_id"].as_i64().unwrap());
        }
        let s = MockServer::start();
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "Nintendo e-Reader", "jeux": 1}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 29704, "titre": "Pokemon-e TCG", "plateforme": "Nintendo e-Reader"}]}));
        });
        let f2 = fiche.clone();
        s.mock(move |w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/29704");
            t.status(200).json_body(f2.clone());
        });
        for (i, v) in versions.iter().enumerate() {
            let c = contenu(i);
            let route = format!("/api/jeux/v1/fichier/29704/{v}/0");
            s.mock(move |w, t| {
                w.method(GET).path(route.clone());
                t.status(200).body(c.clone());
            });
        }
        let (_d, n, e) = noyau_ouvert(&s).await;
        let empl = e.defaut[0].clone();
        // La 1re carte crée la ligne ; la 2e s'y AJOUTE (sous SA version) au lieu d'être refusée.
        let j = n.ajouter(29704, versions[0], &empl, &e).await.unwrap();
        let j2 = n.ajouter(29704, versions[1], &empl, &e).await.unwrap();
        assert_eq!(j2.dossier, j.dossier, "même dossier, même ligne");
        assert_eq!(j2.fichiers.len(), 2);
        assert_eq!(j2.fichiers[1].version, Some(versions[1]));
        assert!(matches!(n.ajouter(29704, versions[1], &empl, &e).await, Err(Erreur::Refus(_))), "une carte déjà là : refusée");
        // La file télécharge chacune sous SA version, empreinte vérifiée.
        let session = n.session().await.unwrap();
        n.executer_file(session, &|_| {}).await.unwrap();
        let dossier = Path::new(&j.dossier);
        for (i, f) in j2.fichiers.iter().enumerate() {
            assert_eq!(std::fs::read(dossier.join(&f.nom)).unwrap(), contenu(i));
        }
        // Retirer une carte : ses fichiers seulement ; la dernière ne se retire pas (retirer le jeu, alors).
        let apres = n.retirer_carte(29704, versions[1]).await.unwrap();
        assert_eq!(apres.fichiers.len(), 1);
        assert!(!dossier.join(&j2.fichiers[1].nom).exists() && dossier.join(&j2.fichiers[0].nom).exists());
        assert!(matches!(n.retirer_carte(29704, versions[0]).await, Err(Erreur::Refus(_))), "jamais la 1re carte seule");
        assert_eq!(n.registre().jeu(29704).unwrap().unwrap().etat, Etat::Telecharge, "le jeu reste jouable");
        // Une carte AJOUTÉE puis annulée avant d'arriver : elle seule part ; le jeu, sa carte reçue et ses médias
        // restent, et il redevient jouable (jamais tout effacé pour une carte annulée).
        n.ajouter(29704, versions[2], &empl, &e).await.unwrap();
        assert_eq!(n.registre().jeu(29704).unwrap().unwrap().etat, Etat::Attente);
        n.annuler(29704).await.unwrap();
        let apres = n.registre().jeu(29704).unwrap().expect("le jeu est toujours là");
        assert_eq!((apres.etat, apres.fichiers.len()), (Etat::Telecharge, 1));
        assert!(dossier.join(&j2.fichiers[0].nom).exists() && n.fiche_locale(29704).is_some(), "carte et médias gardés");
        // Un jeu SANS cartes déjà sur le PC reste refusé comme avant (testé par les autres essais d'ajout).
    }

    /// Super Mario World en trois régions (essai de Seb, 28/10), plus un « prêt à jouer » et une version au même nom de
    /// fichier, servis par un faux Firehouse.
    fn serveur_mario() -> (MockServer, Vec<i64>) {
        let s = MockServer::start();
        let v = |id: i64, nom: &str, qualite: &str, fichier: &str| {
            json!({"telechargement_id": id, "nom": nom, "qualite": qualite, "type_source": "ddl", "range_le": "2026-10-01T00:00:00",
                   "fichiers": [{"nom": fichier, "taille": fichier.len()}], "notes": ""})
        };
        let fiche = json!({"ok": true, "jeu": {"id": 300, "titre": "Super Mario World", "annee": 1990, "plateforme": "Super Nintendo Entertainment System",
            "versions": [
                v(31, "USA", "Jeu — ROM", "Super Mario World (USA).sfc"),
                v(32, "Japon", "Jeu — ROM", "Super Mario World - Super Mario Bros. 4 (Japan).sfc"),
                v(33, "Europe Rev 1", "Jeu — ROM", "Super Mario World (Europe) (Rev 1).sfc"),
                v(34, "Pack prêt à jouer", "Jeu — prêt à jouer", "Mario pret.exe"),
                v(35, "USA (copie)", "Jeu — ROM", "Super Mario World (USA).sfc"),
                // Servie sans fichier (le serveur répond 404) : une version en erreur.
                v(36, "Brésil", "Jeu — ROM", "Super Mario World (Brazil).sfc"),
            ], "annexes": []}});
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/plateformes");
            t.status(200).json_body(json!({"ok": true, "plateformes": [{"nom": "Super Nintendo Entertainment System", "jeux": 1}]}));
        });
        s.mock(|w, t| {
            w.method(GET).path("/api/jeux/v1/catalogue");
            t.status(200).json_body(json!({"ok": true, "suivante": null, "jeux": [{"id": 300, "titre": "Super Mario World", "plateforme": "Super Nintendo Entertainment System"}]}));
        });
        s.mock(move |w, t| {
            w.method(GET).path("/api/jeux/v1/jeu/300");
            t.status(200).json_body(fiche.clone());
        });
        for (id, f) in [(31, "Super Mario World (USA).sfc"), (32, "Super Mario World - Super Mario Bros. 4 (Japan).sfc"), (33, "Super Mario World (Europe) (Rev 1).sfc")] {
            let route = format!("/api/jeux/v1/fichier/300/{id}/0");
            s.mock(move |w, t| {
                w.method(GET).path(route.clone());
                t.status(200).body(f);
            });
        }
        (s, vec![31, 32, 33, 34, 35])
    }

    #[tokio::test]
    async fn plusieurs_regions_d_une_rom_sur_la_meme_ligne_puis_choisies_au_lancement() {
        let (s, v) = serveur_mario();
        let (_d, n, e) = noyau_ouvert(&s).await;
        let empl = e.defaut[0].clone();
        // Refus : un « prêt à jouer » parmi elles ; deux versions au même nom de fichier (jamais renommé).
        assert!(matches!(n.ajouter_versions(300, v[0], &[v[3]], &empl, &e).await, Err(Erreur::Refus(_))));
        let r = n.ajouter_versions(300, v[0], &[v[4]], &empl, &e).await.err().unwrap().to_string();
        assert!(r.contains("même nom"), "{r}");
        assert!(n.registre().jeu(300).unwrap().is_none(), "rien d'ajouté après un refus");
        // USA (par défaut), Japon et Europe : une ligne, chaque fichier sous SA version, un seul total.
        let j = n.ajouter_versions(300, v[0], &[v[1], v[2], v[1]], &empl, &e).await.unwrap();
        assert_eq!(j.fichiers.len(), 3);
        assert_eq!(j.fichiers.iter().map(|f| f.version).collect::<Vec<_>>(), [None, Some(32), Some(33)]);
        assert_eq!(j.total, j.fichiers.iter().map(|f| f.taille).sum::<u64>());
        // Un jeu déjà là : plusieurs versions refusées (l'ajout à un jeu installé viendra à part).
        assert!(matches!(n.ajouter_versions(300, v[0], &[v[1]], &empl, &e).await, Err(Erreur::Refus(_))));
        let session = n.session().await.unwrap();
        n.executer_file(session, &|_| {}).await.unwrap();
        let dossier = Path::new(&j.dossier);
        assert!(j.fichiers.iter().all(|f| dossier.join(&f.nom).is_file()), "les trois ROM reçues, sous leur nom");
        // L'installation : USA lancée d'habitude, les trois proposées au lancement (chacune SON fichier).
        let i = n.installer(300, true).await.unwrap();
        assert_eq!(i.fichier_du_jeu.as_deref(), Some("Super Mario World (USA).sfc"));
        assert_eq!(i.versions.len(), 3, "{:?}", i.versions);
        assert!(i.versions[0].chemin.ends_with("Super Mario World (USA).sfc") && i.versions[1].chemin.ends_with("(Japan).sfc"));
        assert!(i.versions.iter().any(|x| x.libelle.contains("Europe")), "{:?}", i.versions);
        // Au lancement : la version Japon choisie pour cette partie → l'émulateur reçoit SON fichier.
        let japon = i.versions[1].chemin.clone();
        let f = n.fichier_pour_l_emulateur(300, Some(&japon)).await.unwrap().unwrap();
        assert!(f.to_string_lossy().ends_with("(Japan).sfc"), "{f:?}");
        assert!(n.fichier_pour_l_emulateur(300, None).await.unwrap().unwrap().to_string_lossy().ends_with("(USA).sfc"));
        // ⭐ Japon choisie d'habitude : une réinstallation la garde.
        n.choisir_version(300, &japon).await.unwrap();
        let i = n.installer(300, true).await.unwrap();
        assert!(i.fichier_du_jeu.as_deref().is_some_and(|f| f.ends_with("(Japan).sfc")), "{i:?}");
        assert_eq!(i.versions.len(), 3);
        // La sauvegarde retiendra les trois versions pour une restauration.
        assert!(crate::partie::plusieurs_versions(&n.registre().jeu(300).unwrap().unwrap()));
        // L'avis du cœur avant de cocher (une seule règle) : le « prêt à jouer » ne se coche pas ; l'Europe passe
        // avant les USA, puis le Japon.
        let fiche: Value = n.session().await.unwrap().source.fiche(300).await.unwrap();
        let avis = crate::partie::avis_versions(&fiche);
        let de = |id: i64| avis.iter().find(|a| a.telechargement_id == id).unwrap();
        assert!(de(31).cochable && de(32).cochable && !de(34).cochable);
        assert!(de(33).rang < de(31).rang && de(31).rang < de(32).rang, "{avis:?}");
        assert_eq!(de(35).fichiers, ["Super Mario World (USA).sfc"]);
    }

    /// Contre-relecture M2c (I1) : une version ajoutée d'un jeu OCCUPÉ (partie, pose de mod) ne démarre pas — elle reste
    /// en attente, la file ne boucle pas à vide, et rendre le jeu relance la file.
    #[tokio::test]
    async fn une_version_d_un_jeu_occupe_attend_qu_il_soit_rendu() {
        let (s, _) = serveur_mario();
        let (_d, n, e) = noyau_ouvert(&s).await;
        let empl = e.defaut[0].clone();
        n.ajouter(300, 31, &empl, &e).await.unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        n.installer(300, true).await.unwrap();
        n.ajouter(300, 32, &empl, &e).await.unwrap();
        let relances = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let r2 = relances.clone();
        *n.relance_file.lock().unwrap() = Some(std::sync::Arc::new(move || {
            r2.fetch_add(1, Ordering::SeqCst);
        }));
        let occupe = n.occuper_si_libre(300).expect("libre");
        // La file tourne, saute le jeu occupé et s'arrête (jamais une boucle à vide).
        tokio::time::timeout(std::time::Duration::from_secs(20), n.executer_file(n.session().await.unwrap(), &|_| {})).await.expect("pas de boucle").unwrap();
        assert_eq!(n.registre().versions_ajoutees(300).unwrap()[0].etat, Etat::Attente, "rien ne démarre pendant que le jeu est occupé");
        assert_eq!(n.registre().prochaine_version_hors(&[300]).unwrap(), None);
        assert_eq!(n.registre().prochaine_version().unwrap(), Some((300, 32)));
        assert!(n.registre().a_un_telechargement_en_attente(300).unwrap());
        assert_eq!(relances.load(Ordering::SeqCst), 0);
        // Rendu : la file est relancée (une fois), et la version se télécharge.
        drop(occupe);
        assert_eq!(relances.load(Ordering::SeqCst), 1);
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert_eq!(n.registre().versions_ajoutees(300).unwrap()[0].etat, Etat::Telecharge);
        assert!(!n.registre().a_un_telechargement_en_attente(300).unwrap());
        // Rien n'attend : rendre le jeu ne relance rien.
        drop(n.occuper_si_libre(300).unwrap());
        assert_eq!(relances.load(Ordering::SeqCst), 1);
    }

    /// Contre-relecture M2c : une demande de la file pendant qu'elle tourne n'est jamais perdue (elle est notée, et la file
    /// refait un tour en finissant).
    #[tokio::test]
    async fn une_demande_pendant_que_la_file_tourne_est_retenue() {
        let (s, _) = serveur_mario();
        let (_d, n, e) = noyau_ouvert(&s).await;
        // L'ordre perdant d'avant : A tourne ; B demande (drapeau posé, A tient encore la file) ; A rend la file : il
        // VOIT la demande et refait un tour.
        n.file_active.store(true, Ordering::SeqCst);
        n.relance_demandee.store(false, Ordering::SeqCst);
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert!(n.relance_demandee.load(Ordering::SeqCst), "la demande est notée");
        assert!(n.finir_tour(false, false), "A refait un tour");
        assert!(n.file_active.load(Ordering::SeqCst), "A a repris la file");
        // Une erreur déjà retentée une fois : jamais une boucle.
        assert!(!n.finir_tour(true, true));
        assert!(n.finir_tour(true, false), "une erreur avec une demande : un tour de plus");
        // Pas de demande : fini.
        n.relance_demandee.store(false, Ordering::SeqCst);
        assert!(!n.finir_tour(false, false));
        assert!(!n.file_active.load(Ordering::SeqCst));
        // La file tourne pour de bon (le jeu en attente arrive), et la demande notée est consommée.
        n.ajouter(300, 31, &e.defaut[0].clone(), &e).await.unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert!(!n.relance_demandee.load(Ordering::SeqCst) && !n.file_active.load(Ordering::SeqCst));
        assert_eq!(n.registre().jeu(300).unwrap().unwrap().etat, Etat::Telecharge);
    }

    #[tokio::test]
    async fn une_autre_version_s_ajoute_a_un_jeu_installe_qui_reste_jouable() {
        let (s, _) = serveur_mario();
        let (_d, n, e) = noyau_ouvert(&s).await;
        let empl = e.defaut[0].clone();
        // Mario USA seul, reçu et installé (comme chez Seb).
        let j = n.ajouter(300, 31, &empl, &e).await.unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        // Une ROM : prête à jouer dès son arrivée, sans « Installer » (rien n'est écrit).
        let i = n.registre().jeu(300).unwrap().unwrap().installation.expect("installée à l'arrivée");
        assert_eq!(i.fichier_du_jeu.as_deref(), Some("Super Mario World (USA).sfc"));
        n.installer(300, true).await.unwrap();
        let dossier = Path::new(&j.dossier).to_path_buf();
        // La même version : refusée ; un « prêt à jouer » : refusé.
        assert!(matches!(n.ajouter(300, 31, &empl, &e).await, Err(Erreur::Refus(_))));
        assert!(matches!(n.ajouter(300, 34, &empl, &e).await, Err(Erreur::Refus(_))));
        // Le Japon ajouté : la ligne reste « téléchargée » (jouable), la version a SON état.
        let apres = n.ajouter(300, 32, &empl, &e).await.unwrap();
        assert_eq!(apres.etat, Etat::Telecharge, "le jeu reste jouable");
        assert_eq!(n.registre().versions_ajoutees(300).unwrap()[0].etat, Etat::Attente);
        assert!(matches!(n.ajouter(300, 32, &empl, &e).await, Err(Erreur::Refus(_))), "déjà en route");
        // Pause puis reprise d'une version (jamais de blocage : le registre n'est pas tenu dans la boucle).
        n.mettre_en_pause(300).unwrap();
        assert_eq!(n.registre().versions_ajoutees(300).unwrap()[0].etat, Etat::Pause);
        assert_eq!(n.registre().jeu(300).unwrap().unwrap().etat, Etat::Telecharge, "le jeu, lui, reste là");
        n.reprendre(300).unwrap();
        assert_eq!(n.registre().versions_ajoutees(300).unwrap()[0].etat, Etat::Attente);
        // Le Brésil (404 chez Firehouse) : SEULE cette version passe en erreur.
        n.ajouter(300, 36, &empl, &e).await.unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        let v = n.registre().versions_ajoutees(300).unwrap();
        let etat = |x: i64| v.iter().find(|a| a.version == x).unwrap().etat;
        assert_eq!((etat(32), etat(36)), (Etat::Telecharge, Etat::Erreur), "{v:?}");
        let j = n.registre().jeu(300).unwrap().unwrap();
        assert_eq!(j.etat, Etat::Telecharge);
        // Le Japon est entré dans le choix au lancement ; ⭐ reste USA ; le Brésil n'y est pas.
        let i = j.installation.clone().unwrap();
        assert_eq!(i.fichier_du_jeu.as_deref(), Some("Super Mario World (USA).sfc"));
        assert_eq!(i.versions.len(), 2, "{:?}", i.versions);
        // La fiche gardée sur le PC connaît les nouvelles versions (notes, nature).
        assert!(n.fiche_locale(300).unwrap()["versions"].as_array().unwrap().iter().any(|x| x["telechargement_id"] == 32));
        // Retirer le Brésil en erreur, puis le Japon : leurs fichiers seulement ; jamais l'USA (version d'origine).
        n.retirer_version(300, 36).await.unwrap();
        assert!(!dossier.join("Super Mario World (Brazil).sfc.part").exists());
        assert!(matches!(n.retirer_version(300, 31).await, Err(Erreur::Refus(_))));
        n.choisir_version(300, &i.versions[1].chemin).await.unwrap();
        let j = n.retirer_version(300, 32).await.unwrap();
        assert!(!dossier.join("Super Mario World - Super Mario Bros. 4 (Japan).sfc").exists());
        assert!(dossier.join("Super Mario World (USA).sfc").is_file());
        let i = j.installation.unwrap();
        assert_eq!(i.fichier_du_jeu.as_deref(), Some("Super Mario World (USA).sfc"), "la ⭐ retirée : l'USA le redevient");
        assert!(i.versions.is_empty() && n.registre().versions_ajoutees(300).unwrap().is_empty());
        assert_eq!(j.fichiers.len(), 1);
        // Une version en attente, puis le jeu entier retiré : elle est arrêtée, ses restes partent, rien d'orphelin.
        n.ajouter(300, 33, &empl, &e).await.unwrap();
        std::fs::write(dossier.join("Super Mario World (Europe) (Rev 1).sfc.part"), b"debut").unwrap();
        n.retirer_du_pc(300).await.unwrap();
        assert!(n.registre().jeu(300).unwrap().is_none() && n.registre().versions_ajoutees(300).unwrap().is_empty());
        assert!(!dossier.join("Super Mario World (Europe) (Rev 1).sfc.part").exists() && !dossier.join("Super Mario World (USA).sfc").exists());
    }

    #[tokio::test]
    async fn ajouter_un_jeu_garde_ses_medias_puis_le_telecharge() {
        let s = serveur_dune();
        let (d, n, e) = noyau_ouvert(&s).await;
        let empl = e.defaut[0].clone();

        // Avant : la ludothèque locale est vide, le catalogue a 2 jeux.
        let filtre = |ludotheque| crate::ludotheque::Filtre { ludotheque, ..Default::default() };
        assert_eq!(n.lister(&filtre(true)).await.unwrap().total, 0);
        assert_eq!(n.lister(&filtre(false)).await.unwrap().total, 2);

        let j = n.ajouter(110, 200, &empl, &e).await.unwrap();
        assert_eq!(j.total, 9);
        assert!(j.dossier.ends_with("MS-DOS\\Dune (1992)") || j.dossier.ends_with("MS-DOS/Dune (1992)"));
        // Le jeu apparaît tout de suite dans la ludothèque (en attente de téléchargement).
        assert_eq!(n.lister(&filtre(true)).await.unwrap().jeux[0].id, 110);

        // Médias gardés : fiche, jaquettes, documents — DANS le dossier du jeu (règle « pas de pieuvre »), pas dans
        // les données de Frogtend.
        let m = n.dossier_medias(110);
        assert_eq!(m, Path::new(&j.dossier).join("Frogtend").join("medias"));
        assert!(!n.dossier.join("medias").exists(), "rien dans %APPDATA%");
        assert_eq!(n.fiche_locale(110).unwrap()["titre"], "Dune");
        assert_eq!(n.jaquette_locale(110, Some(200)).unwrap(), vec![0xFF, 0xD8, 0xFF, 4]);
        assert_eq!(n.jaquette_locale(110, Some(800)).unwrap().len(), 6);
        assert_eq!(n.annexe_texte_locale(110, 1).unwrap()["texte"], "Lance DUNE.BAT");
        assert!(m.join("annexes").join("0 - Manuel de Dune.pdf").is_file());
        assert!(n.annexe_fichier_locale(110, 0).is_some());

        // La file télécharge.
        let evenements = Mutex::new(Vec::new());
        let session = n.session().await.unwrap();
        n.executer_file(session, &|ev| evenements.lock().unwrap().push(ev)).await.unwrap();
        let dossier = Path::new(&j.dossier);
        assert_eq!(std::fs::read(dossier.join("Dune (1992) [MS-DOS].exe")).unwrap(), b"DUNE!!");
        assert_eq!(std::fs::read(dossier.join("LISEZ-MOI.txt")).unwrap(), b"lis");
        let vu = &n.jeux_du_pc().await.unwrap()[0];
        assert_eq!((vu.jeu.etat, vu.recus), (Etat::Telecharge, 9));
        assert!(evenements
            .lock()
            .unwrap()
            .iter()
            .any(|ev| matches!(ev, Evenement::Etat { etat: Etat::Telecharge, .. })));
        drop(d);
    }

    #[tokio::test]
    async fn un_numero_negatif_ou_nul_n_entre_jamais_comme_jeu_de_firehouse() {
        // Négatif = jeu importé (jamais effacé du disque) : un tel numéro ne doit jamais être téléchargé.
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        for id in [-5, 0] {
            assert!(matches!(n.ajouter(id, 200, &e.defaut[0], &e).await, Err(Erreur::Refus(_))));
        }
        assert!(n.registre().tous().unwrap().is_empty());
    }

    #[tokio::test]
    async fn sans_internet_la_ludotheque_reste_utilisable() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();

        // Firehouse devient injoignable (même profil, sans redemander de PIN).
        n.reconnecter(&Connexion { adresse: "http://127.0.0.1:9".into(), simule: false }).await.unwrap();
        let f = crate::ludotheque::Filtre { ludotheque: true, ..Default::default() };
        assert_eq!(n.lister(&f).await.unwrap().jeux[0].titre, "Dune");
        assert_eq!(n.plateformes(true).await.unwrap()[0].nom, "MS-DOS");
        let fiche = n.fiche(110).await.unwrap();
        assert!(fiche.locale);
        assert_eq!(fiche.fiche["versions"][0]["telechargement_id"], 200);
        assert!(n.jaquette(110, Some(200)).await.unwrap().is_some());
        assert_eq!(n.annexe_texte(110, 1, "af:lancement:DOSBox").await.unwrap()["texte"], "Lance DUNE.BAT");
        // Ce qui demande Firehouse (un jeu hors de la ludothèque) le dit clairement.
        assert!(matches!(n.fiche(111).await, Err(Erreur::Reseau(_))));
    }

    #[tokio::test]
    async fn un_emplacement_propre_au_systeme_ne_recoit_pas_de_sous_dossier_en_double() {
        let s = serveur_dune();
        let (d, n, mut e) = noyau_ouvert(&s).await;
        let dos = d.path().join("Jeux-DOS");
        std::fs::create_dir_all(&dos).unwrap();
        e.systemes.insert("MS-DOS".into(), vec![dos.to_string_lossy().into()]);
        let j = n.ajouter(110, 200, &dos.to_string_lossy(), &e).await.unwrap();
        assert_eq!(PathBuf::from(&j.dossier), dos.join("Dune (1992)"), "pas de « MS-DOS » en double");
    }

    #[tokio::test]
    async fn un_emplacement_par_defaut_range_par_systeme() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        let j = n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        assert_eq!(PathBuf::from(&j.dossier), PathBuf::from(&e.defaut[0]).join("MS-DOS").join("Dune (1992)"));
    }

    #[tokio::test]
    async fn un_emplacement_non_regle_est_refuse() {
        let s = serveur_dune();
        let (d, n, e) = noyau_ouvert(&s).await;
        let ailleurs = d.path().join("Ailleurs");
        std::fs::create_dir_all(&ailleurs).unwrap();
        let r = n.ajouter(110, 200, &ailleurs.to_string_lossy(), &e).await;
        assert!(matches!(r, Err(Erreur::Reglage(_))));
        assert!(n.registre().ids().unwrap().is_empty());
    }

    #[tokio::test]
    async fn une_version_inconnue_ou_un_doublon_sont_refuses() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        assert!(matches!(n.ajouter(110, 999, &e.defaut[0], &e).await, Err(Erreur::Introuvable(_))));
        n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        assert!(matches!(n.ajouter(110, 200, &e.defaut[0], &e).await, Err(Erreur::Refus(_))));
    }

    #[tokio::test]
    async fn annuler_efface_seulement_les_fichiers_du_jeu() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        let j = n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        let dossier = PathBuf::from(&j.dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(dossier.join("Dune (1992) [MS-DOS].exe.part"), b"DU").unwrap();
        // Un fichier qui n'est pas à Frogtend, dans le même dossier : il ne doit pas être touché.
        std::fs::write(dossier.join("SAUVEGARDE.SAV"), b"partie").unwrap();

        assert!(dossier.join("Frogtend").join("medias").join("fiche.json").is_file());
        n.annuler(110).await.unwrap();
        assert!(!dossier.join("Dune (1992) [MS-DOS].exe.part").exists());
        assert!(dossier.join("SAUVEGARDE.SAV").is_file(), "rien d'autre n'est effacé");
        assert!(!dossier.join("Frogtend").exists(), "les médias gardés par Frogtend partent avec le jeu");
        assert!(n.registre().jeu(110).unwrap().is_none());
    }

    #[tokio::test]
    async fn les_medias_de_l_ancien_emplacement_rejoignent_le_dossier_du_jeu() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        let j = n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        // Comme avant la 0.30.0 : les médias dans %APPDATA%, rien dans le dossier du jeu.
        let nouveau = Path::new(&j.dossier).join("Frogtend").join("medias");
        let ancien = n.ancien_dossier_medias(110);
        std::fs::create_dir_all(ancien.parent().unwrap()).unwrap();
        std::fs::rename(&nouveau, &ancien).unwrap();
        assert_eq!(n.migrer_medias().unwrap(), 1);
        assert!(nouveau.join("fiche.json").is_file() && nouveau.join("annexes").join("0 - Manuel de Dune.pdf").is_file());
        assert!(!ancien.exists(), "l'ancienne copie est retirée APRÈS vérification");
        assert_eq!(n.fiche_locale(110).unwrap()["titre"], "Dune");
        assert_eq!(n.migrer_medias().unwrap(), 0, "rien à refaire");
    }

    #[test]
    fn un_deplacement_qui_echoue_garde_l_original() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a");
        std::fs::create_dir_all(a.join("sous")).unwrap();
        std::fs::write(a.join("sous").join("x.txt"), b"123").unwrap();
        // La destination est un FICHIER : la copie ne peut pas se faire.
        std::fs::write(d.path().join("b"), b"").unwrap();
        assert!(deplacer_verifie(&a, &d.path().join("b")).is_err());
        assert!(a.join("sous").join("x.txt").is_file(), "l'original est gardé");
        assert_eq!(deplacer_verifie(&a, &d.path().join("c")).unwrap(), 1);
        assert!(!a.exists() && d.path().join("c").join("sous").join("x.txt").is_file());
    }

    #[tokio::test]
    async fn un_jeu_complet_ne_s_annule_pas() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert!(matches!(n.annuler(110).await, Err(Erreur::Refus(_))));
    }

    #[tokio::test]
    async fn pause_puis_reprise() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        n.mettre_en_pause(110).unwrap();
        // En pause, la file ne le prend pas.
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert_eq!(n.registre().jeu(110).unwrap().unwrap().etat, Etat::Pause);
        n.reprendre(110).unwrap();
        n.executer_file(n.session().await.unwrap(), &|_| {}).await.unwrap();
        assert_eq!(n.registre().jeu(110).unwrap().unwrap().etat, Etat::Telecharge);
    }

    #[tokio::test]
    async fn un_autre_profil_ne_voit_pas_un_jeu_du_pc_qui_ne_lui_est_pas_visible() {
        let s = serveur_dune();
        let (_d, n, e) = noyau_ouvert(&s).await;
        n.ajouter(110, 200, &e.defaut[0], &e).await.unwrap();
        // Léa n'a jamais reçu le jeu 110 dans son catalogue (son cache est vide) : il ne lui est pas visible.
        let lea = n.creer_profil("Léa", None, None).unwrap().id;
        n.ouvrir(&lea, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        assert!(n.jeux_du_pc().await.unwrap().is_empty());
        let f = crate::ludotheque::Filtre { ludotheque: true, ..Default::default() };
        assert_eq!(n.lister(&f).await.unwrap().total, 0);
    }

    #[tokio::test]
    async fn en_mode_simule_on_ne_met_pas_de_jeu_sur_le_pc() {
        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(d.path(), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Seb", None, None).unwrap().id;
        n.ouvrir(&id, None, &Connexion { adresse: String::new(), simule: true }).await.unwrap();
        let e = Emplacements { defaut: vec![d.path().to_string_lossy().into()], ..Default::default() };
        assert!(matches!(n.ajouter(110, 200, &e.defaut[0], &e).await, Err(Erreur::Refus(_))));
    }

    /// Essai RÉEL (jamais lancé par la suite) : met un jeu dans une ludothèque de TEST, dans un dossier temporaire
    /// effacé à la fin, avec le jeton d'un profil lu dans le coffre. Télécharge vraiment : seulement avec l'accord
    /// de Seb. `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_JEU_ESSAI=110 cargo test essai_ajout_reel -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_ajout_reel() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeu: i64 = std::env::var("FROGTEND_JEU_ESSAI").expect("FROGTEND_JEU_ESSAI").parse().unwrap();
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton pour ce profil");

        let d = tempfile::tempdir().unwrap();
        let n = Noyau::nouveau(&d.path().join("app"), Box::new(CoffreMemoire::default())).unwrap();
        let id = n.creer_profil("Essai", None, Some(&jeton)).unwrap().id;
        let c = Connexion { adresse: "https://jeux.hikari-no-sekai.fr".into(), simule: false };
        n.ouvrir(&id, None, &c).await.unwrap();
        n.synchroniser(|_, _| {}).await.unwrap();
        let jeux = d.path().join("Jeux");
        std::fs::create_dir_all(&jeux).unwrap();
        let e = Emplacements { defaut: vec![jeux.to_string_lossy().into()], ..Default::default() };

        let fiche = n.fiche(jeu).await.unwrap().fiche;
        let version = fiche["versions"][0]["telechargement_id"].as_i64().expect("aucune version");
        let debut = std::time::Instant::now();
        let j = n.ajouter(jeu, version, &e.defaut[0], &e).await.unwrap();
        println!("AJOUT « {} » : {} octets, {} fichier(s), dossier {}", j.titre, j.total, j.fichiers.len(), j.dossier);
        println!("MÉDIAS : {:?}", std::fs::read_dir(n.dossier_medias(jeu)).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>());
        println!("DOCUMENTS : {:?}", std::fs::read_dir(n.dossier_medias(jeu).join("annexes")).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>());

        let dernier = Mutex::new(std::time::Instant::now());
        n.executer_file(n.session().await.unwrap(), &|ev| {
            if let Evenement::Progres(p) = &ev {
                let mut t = dernier.lock().unwrap();
                if t.elapsed().as_secs() >= 5 {
                    println!("  {} / {} octets, {} Ko/s", p.recus, p.total, p.debit / 1024);
                    *t = std::time::Instant::now();
                }
            } else {
                println!("  {ev:?}");
            }
        })
        .await
        .unwrap();
        let vu = &n.jeux_du_pc().await.unwrap()[0];
        println!("FIN : état {:?}, {} octets sur le disque sur {}, en {} s", vu.jeu.etat, vu.recus, vu.jeu.total, debut.elapsed().as_secs());
        for f in &vu.jeu.fichiers {
            let sur_disque = std::fs::metadata(Path::new(&vu.jeu.dossier).join(&f.nom)).unwrap().len();
            println!("  « {} » : {} octets (attendu {})", f.nom, sur_disque, f.taille);
            assert_eq!(sur_disque, f.taille);
        }
        assert_eq!(vu.jeu.etat, Etat::Telecharge);
        // Hors ligne ensuite :
        n.reconnecter(&Connexion { adresse: "http://127.0.0.1:9".into(), simule: false }).await.unwrap();
        assert!(n.fiche(jeu).await.unwrap().locale);
        assert!(n.jaquette(jeu, Some(200)).await.unwrap().is_some());
        println!("HORS LIGNE : fiche et jaquette lues sur le disque.");
        drop(d); // tout est effacé
    }

    /// Essai RÉEL (lecture seule) : la nature d'un document de Firehouse, d'après ses premiers octets.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_document_reel -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_document_reel() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let route = format!("/annexe/110/0?cle={}", encoder("abandonware_france:manuel:Manuel de Dune"));
        if let Reponse::Corps { octets, type_contenu, .. } = c.obtenir(&route, None).await.unwrap() {
            println!("MANUEL : {} octets, type {:?}, début {:02X?} → .{}", octets.len(), type_contenu, &octets[..8], extension(&octets, type_contenu.as_deref()));
        }
    }

    /// Contrat 1.6 (Firehouse 2.41.0) en RÉEL, lecture seule : un jeu SNES du catalogue, sa jaquette en miniature
    /// (WebP attendu), et le poids de l'original annoncé par `/jeu/{id}/medias` (jamais téléchargé).
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_medias_reels -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_medias_reels() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let cat: Value = c.obtenir_json("/catalogue?plateforme=Super%20Nintendo%20Entertainment%20System&page=1").await.unwrap();
        let j = cat["jeux"].as_array().unwrap().iter().find(|j| !j["jaquette_empreinte"].is_null()).expect("aucun jeu avec jaquette sur la page 1");
        let id = j["id"].as_i64().unwrap();
        println!("JEU {} « {} » jaquette_empreinte={} images={}", id, j["titre"], j["jaquette_empreinte"], j["images"]);
        for l in [200, 400, 1000] {
            if let Reponse::Corps { octets, type_contenu, .. } = c.obtenir(&format!("/media/{id}/jaquette?largeur={l}"), None).await.unwrap() {
                println!("MINIATURE {l} : {} octets, type {:?}, reconnu {:?}", octets.len(), type_contenu, crate::noyau::type_image(&octets));
            }
        }
        let m: Value = c.obtenir_json(&format!("/jeu/{id}/medias")).await.unwrap();
        let tailles: Vec<String> = m["medias"].as_array().map(|l| l.iter().take(6).map(|x| format!("{}:{}", x["type"], x["taille"])).collect()).unwrap_or_default();
        println!("MEDIAS {} : {:?}", m["medias"].as_array().map_or(0, |l| l.len()), tailles);
    }

    /// Contrat 1.9 en RÉEL : télécharge le micrologiciel PS3 servi (≈ 206 Mo) dans un dossier de BROUILLON et vérifie
    /// son SHA-1 (RPCS3 n'est pas lancé : son installation sans fenêtre est déjà vérifiée).
    /// `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_BROUILLON=<dossier> cargo test essai_micrologiciel_servi -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_micrologiciel_servi() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let brouillon = std::path::PathBuf::from(std::env::var("FROGTEND_BROUILLON").expect("FROGTEND_BROUILLON"));
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let s = crate::source::Source::Firehouse(Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap());
        let v = s.emulateurs("Sony Playstation 3").await.unwrap();
        let bios = crate::bios::lire_bios(&v["conseil"]["bios"], &mut Default::default());
        let f = crate::bios::firmware_servi(&bios).unwrap();
        println!("SERVI {} {:?} octets, note {:?}", f.fichier, f.taille, f.note);
        let debut = std::time::Instant::now();
        let p = crate::bios::telecharger_firmware(&s, f, &brouillon, &|_, _| {}).await.unwrap();
        println!("RECU {} : {} octets en {:?}, SHA-1 vérifié", p.display(), std::fs::metadata(&p).unwrap().len(), debut.elapsed());
    }

    /// Contrat 1.9–1.11 en RÉEL : pose les BIOS obligatoires du conseil PS2 (4 Mo) dans un PCSX2 de BROUILLON
    /// (`FROGTEND_BROUILLON=<dossier vide>`), vérifiés, puis règle son PCSX2.ini. Aucun vrai émulateur touché.
    /// `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_BROUILLON=<dossier> cargo test essai_bios_reels -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_bios_reels() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let brouillon = std::path::PathBuf::from(std::env::var("FROGTEND_BROUILLON").expect("FROGTEND_BROUILLON"));
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let s = crate::source::Source::Firehouse(Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap());
        let v = s.emulateurs("Sony Playstation 2").await.unwrap();
        let bios: Vec<crate::bios::BiosConseil> = serde_json::from_value(v["conseil"]["bios"].clone()).unwrap();
        let emu = brouillon.join("PCSX2");
        std::fs::create_dir_all(&emu).unwrap();
        let bilan = crate::bios::poser(&s, &bios, &emu, false).await;
        println!("BILAN {bilan:?}");
        println!("PCSX2.ini réglé : {}", crate::bios::regler_pcsx2(&emu, &bios).unwrap());
        for f in crate::installation::fichiers_de(&brouillon).unwrap() {
            let p = brouillon.join(&f);
            println!("FICHIER {f} : {} octets, sha1 {}", std::fs::metadata(&p).unwrap().len(), crate::bios::sha1_fichier(&p).unwrap());
        }
    }

    /// Contrat 1.12 en RÉEL : installe le cœur Snes9x servi par Firehouse dans un RetroArch de BROUILLON
    /// (`FROGTEND_BROUILLON=<dossier vide>`), vérifié zip puis dll. ~1 Mo téléchargé, aucun vrai RetroArch touché.
    /// `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_BROUILLON=<dossier> cargo test essai_coeur_servi -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_coeur_servi() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let brouillon = std::path::PathBuf::from(std::env::var("FROGTEND_BROUILLON").expect("FROGTEND_BROUILLON"));
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let s = crate::source::Source::Firehouse(Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap());
        let liste = s.coeurs_retroarch().await.unwrap();
        println!("COEURS SERVIS : {}", liste.len());
        let p = crate::commandes::installer_coeur_servi(&s, &brouillon.join("RetroArch"), "snes9x_libretro.dll").await.unwrap();
        let m = std::fs::metadata(&p).unwrap();
        println!("COEUR POSE : {} ({} octets, empreinte {})", p, m.len(), crate::sauvegarde::empreinte(std::path::Path::new(&p)).unwrap());
    }

    /// Contrat 1.13 en RÉEL : télécharge les fichiers de « Street Fighter III » (Europe, sfiii : zip 132 Ko + CHD 35 Mo
    /// dans `sfiii/`) dans un dossier de BROUILLON, par le vrai code de téléchargement (sous-dossier compris).
    /// `FROGTEND_PROFIL_ESSAI=<id> FROGTEND_BROUILLON=<dossier> cargo test essai_romset_sfiii -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_romset_sfiii() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let brouillon = std::path::PathBuf::from(std::env::var("FROGTEND_BROUILLON").expect("FROGTEND_BROUILLON"));
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let j: Value = c.obtenir_json("/jeu/12258").await.unwrap();
        let v = j["jeu"]["versions"].as_array().unwrap().iter().find(|v| v["mame"]["nom"] == "sfiii").unwrap().clone();
        let version = v["telechargement_id"].as_i64().unwrap();
        let arret = std::sync::atomic::AtomicBool::new(false);
        for (n, f) in v["fichiers"].as_array().unwrap().iter().enumerate() {
            let nom = match f["dossier"].as_str().filter(|d| !d.is_empty()) {
                Some(d) => format!("{d}/{}", f["nom"].as_str().unwrap()),
                None => f["nom"].as_str().unwrap().to_string(),
            };
            let route = format!("/fichier/12258/{version}/{n}");
            let r = crate::telechargements::telecharger_fichier(&c, &route, &brouillon, &nom, f["taille"].as_u64().unwrap(), None, &arret, 0, 0, 12258, &|_| {}).await;
            println!("FICHIER {nom} : {:?}", r.map(|_| "ok"));
        }
    }

    /// Contrat 1.13 en RÉEL, lecture seule : le conseil Arcade, une fiche Arcade (mame{}, fichiers avec `dossier`) et le
    /// paquet MAME annoncé. Rien n'est téléchargé.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_mame -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_mame() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        let v: Value = c.obtenir_json("/emulateurs?plateforme=Arcade").await.unwrap();
        println!("CONSEIL {}", v["conseil"]);
        println!("LISTE {:?}", v["emulateurs"].as_array().into_iter().flatten().map(|e| e["id"].to_string()).collect::<Vec<_>>());
        let p: Value = c.obtenir_json("/emulateurs/mame/paquet").await.unwrap_or(Value::Null);
        println!("PAQUET {p}");
        let j: Value = c.obtenir_json("/jeu/12258").await.unwrap();
        let jeu = &j["jeu"];
        println!("FICHE {} « {} » plateforme {} versions {}", jeu["id"], jeu["titre"], jeu["plateforme"], jeu["versions"].as_array().map_or(0, |l| l.len()));
        for x in jeu["versions"].as_array().into_iter().flatten().take(3) {
            println!("VERSION {}", serde_json::json!({"telechargement_id": x["telechargement_id"], "nom": x["nom"], "qualite": x["qualite"], "mame": x["mame"], "fichiers": x["fichiers"], "type_source": x["type_source"]}));
        }
        let cat: Value = c.obtenir_json("/catalogue?plateforme=Arcade&page=1&par_page=3").await.unwrap();
        println!("CATALOGUE total={} premiers {:?}", cat["total"], cat["jeux"].as_array().into_iter().flatten().map(|j| j["titre"].to_string()).collect::<Vec<_>>());
    }

    /// Contrat 1.8 en RÉEL, lecture seule : le `conseil` de quelques plateformes (RetroArch, autonome, sans conseil),
    /// pour le lot « Contrat 1.13 ». Rien n'est téléchargé.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_conseils -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_conseils() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        for p in ["Super Nintendo Entertainment System", "Sony Playstation", "MS-DOS", "Sony Playstation 3", "Nintendo Switch", "Sega Naomi", "Windows"] {
            let v: Value = c.obtenir_json(&format!("/emulateurs?plateforme={}", crate::source::encoder(p))).await.unwrap();
            println!("CONSEIL {p} : {}", v["conseil"]);
            let ids: Vec<String> = v["emulateurs"].as_array().into_iter().flatten().map(|e| format!("{}({})", e["id"], e["recommande"])).collect();
            println!("LISTE {p} : {ids:?}");
        }
    }

    /// Contrat 1.6 en RÉEL, lecture seule : la forme exacte de `images` (catalogue) et de `/jeu/{id}/medias` (types,
    /// champs), pour le fond du menu en jeu (OSD, étape g). Télécharge trois visuels en 1 000 px (~150 Ko).
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_types_medias -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_types_medias() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let c = Client::nouveau("https://jeux.hikari-no-sekai.fr", &jeton).unwrap();
        // `FROGTEND_JEU=<id>` : ce jeu seulement (sinon le plus fourni de quelques plateformes).
        let impose = std::env::var("FROGTEND_JEU").ok().and_then(|v| v.parse::<i64>().ok());
        let plateformes: &[&str] = if impose.is_some() { &["-"] } else { &["Super%20Nintendo%20Entertainment%20System", "Sony%20Playstation%203", "Windows"] };
        for plateforme in plateformes {
            let id = match impose {
                Some(id) => id,
                None => {
                    let cat: Value = c.obtenir_json(&format!("/catalogue?plateforme={plateforme}&page=1&par_page=50")).await.unwrap();
                    let Some(j) = cat["jeux"].as_array().and_then(|l| l.iter().max_by_key(|j| j["medias_nb"].as_i64().unwrap_or(0))) else { continue };
                    println!("JEU « {} » ({plateforme}) medias_nb={} medias_empreinte={}", j["titre"], j["medias_nb"], j["medias_empreinte"]);
                    println!("IMAGES {}", j["images"]);
                    j["id"].as_i64().unwrap()
                }
            };
            println!("JEU {id}");
            let m: Value = c.obtenir_json(&format!("/jeu/{id}/medias")).await.unwrap();
            let cles: Vec<String> = m.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
            println!("MEDIAS clés={cles:?}");
            let mut types: std::collections::BTreeMap<String, usize> = Default::default();
            for x in m["medias"].as_array().into_iter().flatten() {
                *types.entry(x["type"].to_string()).or_default() += 1;
            }
            println!("TYPES {types:?}");
            if let Some(x) = m["medias"].as_array().and_then(|l| l.first()) {
                println!("PREMIER {x}");
            }
            // Le fond du menu en jeu, comme le demande Frogtend (1 000 px au plus).
            for sorte in ["fond", "capture", "ecran_titre"] {
                match c.obtenir(&format!("/media/{id}/{sorte}?largeur=1000"), None).await {
                    Ok(Reponse::Corps { octets, type_contenu, .. }) => {
                        println!("VISUEL {sorte} : {} octets, type {:?}, reconnu {:?}", octets.len(), type_contenu, crate::noyau::type_image(&octets))
                    }
                    autre => println!("VISUEL {sorte} : {:?}", autre.map(|_| ())),
                }
            }
        }
    }

    /// Reconnaissance RÉELLE en lecture seule, pour le lot 3 : notice de lancement, début du fichier d'une version
    /// (type d'installeur), émulateurs recommandés. Ne télécharge que 1 Mo du fichier.
    /// `FROGTEND_PROFIL_ESSAI=<id> cargo test essai_reconnaissance -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn essai_reconnaissance_lot3() {
        use crate::coffre::Coffre as _;
        let profil = std::env::var("FROGTEND_PROFIL_ESSAI").expect("FROGTEND_PROFIL_ESSAI");
        let jeton = crate::coffre::CoffreWindows.lire(&profil).unwrap().expect("pas de jeton");
        let base = "https://jeux.hikari-no-sekai.fr";
        let c = Client::nouveau(base, &jeton).unwrap();
        let route = format!("/annexe/110/1?cle={}", encoder("abandonware_france:lancement:Lancement sous DOSBox"));
        let v: Value = c.obtenir_json(&route).await.unwrap();
        println!("NOTICE DE LANCEMENT :\n{}\n", v["texte"].as_str().unwrap_or("?"));

        let http = reqwest::Client::new();
        let rep = http
            .get(format!("{base}/api/jeux/v1/fichier/110/200/0"))
            .bearer_auth(&jeton)
            .header("Range", "bytes=0-1048575")
            .send()
            .await
            .unwrap();
        println!("FICHIER : statut {}, {:?}", rep.status(), rep.headers().get("content-range"));
        let o = rep.bytes().await.unwrap();
        println!("  {} octets lus, début {:02X?}", o.len(), &o[..4]);
        for marque in ["Inno Setup", "Nullsoft", "7z\u{BC}\u{AF}", "WinRAR", "Setup Factory", "InstallShield", "7-Zip", "DOSBox", "rDlPtS", "zlb"] {
            if let Some(p) = o.windows(marque.len()).position(|w| w == marque.as_bytes()) {
                println!("  « {marque} » trouvé à l'octet {p}");
            }
        }
        if let Some(p) = o.windows(6).position(|w| w == [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
            println!("  signature 7z trouvée à l'octet {p}");
        }
        // Les chaînes lisibles les plus longues (version, nom du produit…).
        let mut lisibles: Vec<String> = o
            .split(|b| !(0x20..0x7F).contains(b))
            .filter(|s| s.len() >= 18)
            .map(|s| String::from_utf8_lossy(s).to_string())
            .collect();
        lisibles.dedup();
        println!("  chaînes : {:?}", lisibles.iter().take(40).collect::<Vec<_>>());

        for p in ["MS-DOS", "Super Nintendo", "Nintendo 64", "Sony Playstation", "Windows"] {
            match c.obtenir_json::<Value>(&format!("/emulateurs?plateforme={}", encoder(p))).await {
                Ok(v) => println!("\nÉMULATEURS {p} : {}", serde_json::to_string(&v["emulateurs"]).unwrap_or_default().chars().take(900).collect::<String>()),
                Err(e) => println!("\nÉMULATEURS {p} : {e:?}"),
            }
        }
    }

    #[test]
    fn l_extension_d_un_document_vient_de_son_type() {
        assert_eq!(extension(b"", Some("application/pdf")), "pdf");
        assert_eq!(extension(b"", Some("text/plain; charset=utf-8")), "txt");
        assert_eq!(extension(b"", None), "bin");
        assert_eq!(extension(b"", Some("application/x-7z-compressed")), "7z");
        assert_eq!(extension(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C], None), "7z");
        // Le contenu l'emporte sur un type trop vague.
        assert_eq!(extension(b"%PDF-1.4 ...", Some("application/octet-stream")), "pdf");
        assert_eq!(extension(b"PK...", None), "zip");
        assert_eq!(extension(&[0xFF, 0xD8, 0xFF, 0], None), "jpg");
    }
}
