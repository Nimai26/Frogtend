# Contrat de l'API jeux v1 (Firehouse 2.16.1, `X-Api-Jeux-Version` 1.3 ; ajouts jusqu'à la 1.13 en fin de fichier)

> Reçu le 29/09/2026 de la session Firehouse (Shyrka), copié de son `docs/frogtend/BRIEF-AGENT-FROGTEND.md` § 3–4.
> C'est la référence de Frogtend pour l'API. Les réponses réelles relevées sont dans `EXEMPLES-API-JEUX-V1.md`.
> Les tests de Frogtend ne parlent jamais au vrai serveur (fixtures).

**Base** : `https://jeux.hikari-no-sekai.fr/api/jeux/v1/`

## Authentification

Jeton d'appareil (un par PC, créé dans le cockpit : ⬇️ DL ▸ 🧩 Extension navigateur ▸ « + Nouveau jeton »), en-tête
`Authorization: Bearer <jeton>`, rangé dans le coffre de Windows, jamais en clair ni au journal. **401** = révoqué ou
expiré : le dire, ne pas boucler. `/moi` le vérifie.

Chaque réponse porte **`X-Api-Jeux-Version`** (majeure = rupture, mineure = ajout compatible) : si la majeure diffère,
dire « serveur trop ancien » ou « trop récent ».

## Règles générales

- Un jeu caché à ce grade répond **404**, exactement comme un jeu inexistant (jamais 403).
- Un corps de requête qui n'est pas un objet JSON : **400**.
- **Sans jeton** : seulement `GET /themes` et `GET /skin/{nom}/video`. Tout le reste exige le jeton.

## Routes

| Route | Réponse et règles |
|---|---|
| `GET /moi` | `{ok, username, nom, grade, via, api: {version, firehouse}}` |
| `GET /plateformes` | `{ok, plateformes: [{nom, jeux}]}` |
| `GET /catalogue?plateforme=&depuis=&page=&par_page=` | `par_page` ≤ 500 (défaut 200). `{ok, total, page, par_page, suivante, jeux: [{id, titre, annee, plateforme, genres, statut, maj_le, jaquette (bool), jaquette_empreinte, versions (nombre), developpeur, editeur}]}`. Avec `depuis` (date ISO) : seulement ce qui a changé ; la **page 1** ajoute `ids_visibles` = TOUS les ids encore visibles pour ce jeton (le reste sort du cache). `jaquette_empreinte` change quand la jaquette change. |
| `GET /jeu/{id}` | `{ok, jeu: {…}}` (fiche à deux niveaux, voir plus bas) |
| `GET /media/{id}/jaquette?largeur=N` | L'image. `largeur` de 100 à 1000 (arrondie à la centaine) = miniature WebP, jamais agrandie. `ETag` + `Last-Modified` ; `Cache-Control: private` 7 jours. |
| `GET /skin/{nom}/video` | La vidéo de fond (webm), **sans jeton**, reprise `Range` (206). ⚠️ `video_api` (dans `/themes` et `/theme`) est un chemin depuis la **racine du serveur** : `https://jeux.hikari-no-sekai.fr` + `video_api`, jamais derrière la base de l'API. |
| `GET /fichier/{id}/{version}/{n}` | Le n-ième fichier d'une version, en flux, reprise `Range` (206), jusqu'à 150 Go. **409** si le fichier n'a plus la taille notée (ne pas boucler). `version` = `telechargement_id` ; une version trouvée au recensement a `telechargement_id` **0** (`type_source` « recensement ») : c'est un vrai numéro, pas une absence. |
| `GET /annexe/{id}/{i}?cle=<cle>` | Texte : `{ok, titre, texte}` (Markdown simple) ; fichier : flux. **409** si les annexes ont changé depuis la lecture de la fiche (la relire). |
| `POST /demandes {launchbox_id}` | Demander un jeu absent (admin et avancé ; réponse neutre si refusé). |
| `GET /recherche?texte=` | La base LaunchBox en plein texte, pour trouver un jeu à demander. |
| `GET /themes` (sans jeton) | Les 44 skins, jetons communs, encres résolues, `video`/`video_api` ; `ETag` faible → `If-None-Match` = 304. |
| `GET /theme` | Le skin de la personne : `{theme, demande, remplace, version, resolus_ok, video, video_api, jetons}` ; `remplace: true` = son thème enregistré n'existe pas, on applique `firehouse`. |
| `PUT /theme {"theme": "<nom>"}` | L'enregistre dans son compte ; nom inconnu = 400. |
| `POST /session {etat: "debut"\|"vivant"\|"fin", media_id?, streaming?}` | « vivant » toutes les 10 min pendant le jeu (expire seule à 30 min), « fin » à la sortie. Depuis n'importe quel PC : Firehouse reconnaît la machine et ne cède la carte graphique que si elle calcule pour lui ; sinon `{ok, session: null, machine: "autre", note}`. Finir la session d'un autre : 403 sauf admin. |
| `GET /emulateurs?plateforme=` | `{ok, plateforme, emulateurs: [{nom, site, recommande, ligne_de_commande, extensions: [..], bios}]}` (le recommandé d'abord ; MS-DOS : « DOSBox intégré ») ; 400 sans plateforme. |
| `POST /assistant {question, media_id?, historique?}` | `{ok, texte, actions_proposees: [{type, titre, details, risque}], outils, confidentialite}`. `type` ∈ installer, lancer, configurer, cheat, mod, telecharger, ouvrir_url, demander_jeu (liste fermée). `risque` ∈ aucun, faible, « modifie la configuration », « modifie le jeu ». Frogtend reste juge : il montre chaque action, ne l'exécute qu'après un oui, sauvegarde toute configuration avant. `historique` gardé côté Frogtend (20 derniers échanges ; rôles user/assistant ; 4 000 car. par message). Réponse en 10–40 s. 400 = question vide ; 404 = jeu inconnu/caché ; 429 = une question à la fois par personne ; 503 = modèle indisponible, réessayer. |

## La fiche d'un jeu — deux niveaux (décision de Seb)

Le **JEU** (vrai quelle que soit la version) et les **VERSIONS** (chacune SES fichiers et SES notes). Forme :
voir `EXEMPLES-API-JEUX-V1.md`, `GET /jeu/110`.

Qualités (la nature, qui décide de l'installation) : prêt à jouer (préinstallé, DOSBox inclus), ROM (nom No-Intro),
image disque (ISO/CHD, nom Redump), repack (installeur FitGirl/DODI : `setup.exe`, suivre les notes), installeur
d'origine, nature non dite. ⚠️ **Ne jamais renommer une ROM ni une image disque.**

## À venir (annoncé par Firehouse, pas encore dans l'API)

La base de jeux de Firehouse (188 792 jeux, un par système, titres français Wikidata, noms de ROM LaunchBox, résumés
français en cours de traduction) nourrira `/recherche`, `/jeu` et une recherche par **nom de ROM** (utile au
recensement). `launchbox_id` reste le contrat ; un `jeu_id` s'ajoutera à côté, jamais à sa place.

## Précisions sur `/catalogue?depuis=` (Firehouse, 29/09/2026)

- **Valeur** : le plus grand `maj_le` déjà reçu, recopié TEL QUEL (`YYYY-MM-DDTHH:MM:SS`, heure locale du serveur,
  sans décalage). Ne jamais le recalculer depuis l'horloge du PC ni le convertir en UTC. Le serveur compare des chaînes.
- **Comparaison** : `maj_le >= depuis` à partir de Firehouse 2.16.2 (`>` avant). Le dernier jeu reçu revient donc à
  chaque synchronisation : la mise à jour par id doit être idempotente (elle l'est : `INSERT OR REPLACE`).
- **Ce qui modifie `maj_le`** : un changement de jaquette (et de `jaquette_empreinte`), l'ajout ou la modification de
  versions, les métadonnées de la fiche.
- **Ce qui ne le modifie PAS** : un jeu qui redevient visible pour ce jeton (changement de grade). D'où la comparaison
  d'`ids_visibles` (page 1) avec le cache : un id visible inconnu déclenche une synchronisation complète, un id absent
  sort du cache.
- Un changement d'heure (été/hiver) peut renvoyer une heure de jeux en double, jamais en faire perdre.

## Précisions sur `POST /session` (Firehouse, 30/09/2026)

- PC qui calcule pour Firehouse (Venkman), `debut` ou `vivant` → `{ok, session: {par, machine: "venkman",
  media_id, streaming, debut, vu_le, expire_le}}`. **`session` non nulle = la carte graphique est cédée** (les
  travaux GPU de Firehouse se retirent tant que la session vit). Frogtend l'affiche.
- Autre PC → `{ok, session: null, machine: "autre" (ou son nom), note: "…rien à céder"}`.
- `fin` → `{ok, session: null}`.
- 403 : grade non permis (`jeux.session_grades`) ou session de quelqu'un d'autre. Ne pas réessayer (Frogtend note
  l'échec dans son journal et ne bloque jamais le jeu).

## Sauvegarde des profils (Firehouse 2.19.0, contrat 1.4, 30/09/2026)

> ⚠ **Remplacé par décision de Seb (30/09)** : Frogtend ne passe plus par le partage SMB (joignable seulement à la
> maison) mais par l'API (routes `/sauvegarde…` demandées à Firehouse). Ce qui suit reste pour mémoire : l'essai réel
> du partage a réussi (SMB 3.1.1 chiffré AES-128-GCM, signé, dossier en 0700).

> **Firehouse 2.20.0 (30/09/2026)** : le partage `[Frogtend]` et les comptes `frogtend-*` sont SUPPRIMÉS ;
> `GET /sauvegarde/identifiants` répond 503. Frogtend ne s'en sert plus.

- **Partage** : `\10.10.0.2\Frogtend` (ZFS de Shyrka, décision de Seb). Ouvrir DIRECTEMENT
  `\10.10.0.2\Frogtend\<username>` : la racine est illisible par conception.
- `GET /moi` → `sauvegarde: {partage, compte: "frogtend-<username>", disponible}`.
- `GET /sauvegarde/identifiants` → `{ok, compte, mot_de_passe, partage}` : réservé au JETON d'appareil (403 depuis
  le cockpit), 503 si le serveur ne gère pas les comptes. Compte créé à la demande. Mot de passe généré par
  Firehouse, jamais affiché : rangé dans le coffre Windows ; en cas d'échec d'authentification, le redemander UNE fois.
- **SMB 3.1.1 minimum, chiffrement et signature obligatoires** ; réseau de la maison seulement (hors de la maison :
  file locale envoyée au retour).
- **Arborescence** (plusieurs profils par compte) : `<username>/<profil>/<nom du PC>/` → `configuration.json`,
  `bibliotheque.json`, `parties/` + manifeste sha256. Frogtend écrit la version courante ; l'historique est gardé par
  les instantanés ZFS (horaires 24 h, quotidiens 14 j, hebdomadaires 8 sem.), copie hors site chiffrée chaque nuit.
- Premier essai réel : lecture/écriture d'un petit fichier dans `sebastien/<profil>/<PC>/`, avec l'accord de Seb.

## Sauvegarde par l'API (Firehouse 2.21.0, contrat 1.5, 30/09/2026) — EN SERVICE

Remplace le partage SMB (supprimé en 2.20.0). Relu par l'expert infra de Firehouse.

- **Jeton** : se crée dans 👤 Mon compte ▸ 🔌 Mes jetons, usage « 🎮 Frogtend » (valable sur `/api/jeux/v1/*`
  seulement, 401 ailleurs). Les jetons créés avant le 30/09 gardent leurs deux usages.
- `GET /moi` → `sauvegarde: {api: "/api/jeux/v1/sauvegarde", quota_octets, morceau_max: 8388608, documents: [...]}`
  et `avatar` (adresse, ou `""`). `GET /avatar` → PNG carré 512 px, 404 sans image.
- `GET /sauvegarde` → `{profils: [{profil, pc, derniere, octets}]}`.
- `GET|PUT /sauvegarde/{profil}/{pc}/document/{nom}` : JSON, 5 Mo au plus.
- `PUT /sauvegarde/{profil}/{pc}/fichier?chemin=` : par morceaux de **8 Mo au plus** (`Content-Range`), avec
  `X-Contenu-Sha256` (empreinte du fichier entier). Le `total` et l'empreinte sont **figés au 1er morceau** : un
  morceau qui annonce autre chose reçoit **409 `{recu: 0}`** → reprendre à zéro. Morceau mal placé : 409 `{recu}`.
  Dernier morceau renvoyé après une coupure sur un fichier déjà complet et identique : `{complet: true}`.
  `HEAD` → `X-Recu` (ce qui est déjà reçu). `GET` avec `Range`. `DELETE` retire le fichier. `DELETE /sauvegarde/{profil}/{pc}` retire tout le couple, documents compris (pas de DELETE pour un document seul : un PUT le remplace).
- **Noms** : `profil` et `pc` en ASCII `[A-Za-z0-9 ._-]`, 64 au plus (« Zoé » est refusé : Frogtend translittère en
  « Zoe »). `chemin` : normalisé en NFC, 240 octets au plus par segment, sensible à la casse (éviter deux noms qui ne
  diffèrent que par la casse : Windows les confondrait).
- ⚠️ **Encoder ENTIÈREMENT `chemin`** (« ( » → `%28`, « / » → `%2F`, espace → `%20`) : le proxy public filtre la
  chaîne de requête brute, un nom comme « concat (1).sav » non encodé serait bloqué (403 du proxy). Frogtend le fait
  (`source::encoder`, testé).
- **Plafond** : 100 Go par personne par défaut, vérifié à chaque morceau, documents compris ; 1 To pour tout l'espace.
- **Codes** : 400 refus (nom, en-tête), 404 absent, 409 `{recu}`, 413 morceau > 8 Mo ou document > 5 Mo, 503 migration
  en cours (réessayer dans une minute), 507 plein.

## Sources des émulateurs, triches et mods (Firehouse, contrat FIGÉ le 02/10/2026, routes à venir)

Besoins n° 13 et 14 (BESOINS-API.md). Implémentation côté Firehouse après l'accord de Seb ; **un champ absent =
« pas encore »**.

**14 — émulateurs** :
- `GET /emulateurs?plateforme=` : chaque émulateur gagne `id` (clé stable), `site_officiel`, `telechargement:
  {type: github|forgejo|gitlab|direct|page, depot, hote, url, motif_paquet (glob du paquet Windows), format:
  zip|7z|exe|msi}`, `forks: [même forme + actif, note]`, `source_info: emu-france|manuel`, `verifie_le`.
- `GET /emulateurs/catalogue` → `{maj_le, plateformes: [{plateforme, emulateurs: [...]}]}` (à garder en cache ;
  `maj_le` change seulement quand la base change).
- `GET /emulateurs/{id}/paquet` → Firehouse résout la dernière version : `{id, version, nom_fichier, url, taille,
  sha256|null, format, publie_le, page_release}` (cache 6 h). **409** (raison dite) si `type = page` : installation
  à la main ; **502** si la forge ne répond pas. Frogtend ne parle alors à aucune forge.
- Base modifiable dans Firehouse, amorcée depuis emu-france.com ; les forks Switch (Eden, Ryubing, Citron) y sont.

**13 — triches et mods, par jeu** :
- `GET /jeu/{media_id}/triche` → `{codes: [{cle, emulateur, format: cht|pnach|ini|gecko…, titre, nb_codes, source,
  correspondance: serial|crc|titre, confiance: 0–1, fichier}], cheat_engine: [{titre, version_jeu, source, page,
  fichier|null}], mods: [{nom, description, auteur, version, source, page, maj_le}], maj_le}`. Jeu caché → 404.
- `GET /jeu/{media_id}/triche/{cle}/fichier` → le fichier brut, prêt à poser dans le dossier de l'émulateur.
- Sources chez Firehouse : libretro-database (cheats), bases PCSX2, DuckStation, Dolphin (GeckoCodes) ; Cheat Engine :
  liens (fichier seulement s'il est librement téléchargeable) ; mods : PCGamingWiki (API gratuite), liens ModDB/GitHub ;
  Nexus : liens seulement.

**Précisions acceptées par Firehouse (02/10)** :
- `codes[]` : + `nom_fichier` (nom exact attendu par l'émulateur, ex. `SLUS-20946_1A2B3C4D.pnach`,
  `Crash Bandicoot (USA).cht`), `dossier` (relatif, séparateur « / », ex. `cheats/Beetle PSX HW`), `base`
  (`donnees` = dossier de données/portable de l'émulateur, cas courant ; `programme` = à côté de l'exe). La route
  fichier envoie aussi `Content-Disposition: attachment; filename="…"`. RetroArch : cœur = nom de son dossier, jeu =
  nom du fichier de jeu sans extension.
- émulateurs et forks (`/emulateurs`, `/emulateurs/catalogue`, `/emulateurs/{id}/paquet`) : + `programme` (exe à
  lancer, relatif à la racine décompressée, « / ») et `portable: {type: fichier|dossier|aucun, nom}`. Repli de
  Frogtend : chercher l'exe dans l'archive, demander s'il y en a plusieurs.

## Contrat 1.7 → 1.13 (reçu le 16/10/2026 de la session Firehouse, texte de son brief § 3)

> Reçu par message de la session Firehouse « FIREHOUSE 2 » (nuit du 15 au 16/10). Les exemples réels suivront ;
> d'ici là, un champ absent de ce texte n'existe pas.

### 1.6 (03/10) — les visuels des jeux
Voir l'exemple réel consigné dans `EXEMPLES-API-JEUX-V1.md` (15/10). Depuis la 1.6, Firehouse ne sert plus que les
images RAPATRIÉES sur son disque (avant : à la volée depuis LaunchBox). Un jeu dont les images ne sont pas encore
rapatriées a `/jeu/{id}/medias` → `[]` et `/media/{id}/…` → 404 : c'est le cas de Dune (110) et de tout MS-DOS au
16/10 (rapatriement = téléchargement, soumis à l'accord chiffré de Seb).

### 1.7 (04/10) — les documents
- `/catalogue` : chaque jeu porte `documents` (comptes par type, ex. `{"livret": 1, "musique": 1, "video": 2}`) et
  `documents_empreinte` (change dès qu'un document est ajouté, retiré ou remplacé → relire `/jeu/{id}/documents` ;
  À PART de `medias_empreinte`, qui ne concerne que les images).
- `GET /jeu/{id}/documents` → `[{id, type, langue, format, taille, pages, duree_s, empreinte (sha256), source}]` +
  `documents_empreinte` — jamais un chemin. Types : `livret` (PDF, pages), `musique` (MP3, duree_s), `video` (MP4,
  duree_s), `video_theme` (MP4 : la vidéo plein écran de LaunchBox/Big Box). `langue` vide = inconnue. Un document
  retiré de la source reste listé et servi. (2.57.0, sans changement de contrat) `source` peut valoir `emumovies` à
  côté de `launchbox_local` ; jamais deux documents du même type pour un jeu : celui de LaunchBox prime.
- `GET /jeu/{id}/document/{doc}` → un document DE CE jeu (sinon 404), reprise `Range` ; `Content-Type` du format
  VÉRIFIÉ (`application/pdf`, `audio/mpeg`, `video/mp4`), `ETag` = empreinte, `Cache-Control: immutable` (un contenu
  nouveau = un nouvel id).

### 1.8 (04/10) — le conseil par système
- `GET /emulateurs?plateforme=` : `conseil` = le choix PAR DÉFAUT de la maison — `{plateforme, emulateur (id des
  sources), coeur ("xxx_libretro" si RetroArch, sinon null), ligne_de_commande (la SIENNE), alternatives [{nom,
  emulateur, coeur, quand, site}], bios [{fichier, racine, chemin, facultatif, coffre, note}], version_attendue, note,
  origine, maj_le}` ou `null` (plateforme sans conseil : jamais deviné). Le `conseil` PRIME ; ensuite la liste
  LaunchBox (`recommande` = avis LaunchBox, informatif). Ne JAMAIS reprendre la ligne de commande d'une ligne
  LaunchBox pour appliquer le conseil.
- `GET /emulateurs/catalogue` : chaque plateforme porte aussi son `conseil` ; `maj_le` change aussi quand un conseil
  est corrigé.
- `type` d'un BIOS (sens fixé) : `fichier` = nom EXACT ; `dossier` = dossier à poser tel quel (aucun servi ainsi) ;
  `motif` (`scph*.bin`) ; `installation` = firmware à installer par le MENU de l'émulateur (jamais déposé, chemin
  vide) ; `archive` (1.11) = ZIP à extraire dans racine/chemin (blueMSX.zip → `Machines/` et `Databases/` dans
  `system/`).
- `ligne_de_commande` vide (autonomes : Dolphin, PCSX2, RPCS3, Eden, BigPEmu, MAME…) : lancer le programme de la
  source avec le fichier du jeu en argument.
- `racine` : `system_retroarch` (`system/` de RetroArch, chemin relatif ex. `dc/naomi.zip`) | `dossier_emulateur`
  (PCSX2 : `bios/`) | `installation_par_l_emulateur` (PS3UPDAT.PUP dans RPCS3, firmware Switch dans Eden « Install
  Firmware »).
- `coffre: true` (Wii U `keys.txt`, Switch `prod.keys`) : un SIGNAL ; les clés ne sont JAMAIS servies ; Frogtend dit
  qu'elles manquent.
- `facultatif` = ce que demande la plateforme, pas ce que déclare le cœur.
- `version_attendue` (MAME = celle du romset, 0.289) : `/emulateurs/mame/paquet` sert CETTE version, jamais « la
  dernière ». `/emulateurs/{id}/paquet` : toujours la version STABLE.

### 1.9 (04/10) — les BIOS (besoin 19, FIGÉ ; précisé en 1.10–1.11)
- `GET /bios` → les BIOS SERVIS : `[{sha1, md5, taille, noms [{nom (chemin libretro, ex. "dc/naomi.zip"), systeme}],
  verification}]` — jamais un chemin.
- `GET`, `HEAD /bios/{sha1}?nom=` → UN BIOS servi, reprise `Range` (le firmware PS3 pèse 206 Mo) ; `nom` = l'un de SES
  noms (sinon son premier) en `Content-Disposition` ; `Cache-Control: private, immutable`. 404 = inconnu OU pas
  (encore) servi.
- Dans le conseil (`GET /emulateurs?plateforme=`), chaque BIOS dit s'il est `disponible` (calculé à chaque lecture) :
  type `fichier`, `installation` ou `archive` → disponible, et s'il l'est `sha1`, `taille`, `url`
  (`/api/jeux/v1/bios/{sha1}?nom=…`) à télécharger puis déposer sous racine/chemin (une archive : à EXTRAIRE dans
  racine/chemin, chemin vide = la racine même) ; type `motif` → disponible + `fichiers [{nom, sha1, taille, url}]` =
  tous les BIOS servis du système ; type `dossier` → `disponible: false` ; une CLÉ (`coffre: true`) → toujours
  `disponible: false`, sans url. Rapprochement par le CHEMIN puis par le nom DANS le système de la plateforme — jamais
  par un nom d'origine.
- `verification` (1.10) : `system_dat` | `source_officielle` (firmware PS3 Sony) | `nca_contentid` (firmware Switch) |
  `aucune` (gardé à la main).

### 1.10 (04/10) — le firmware Switch
`firmware-switch.zip` (type `installation`) = zip REPRODUCTIBLE des NCA, chacun vérifié par son ContentId ;
« Install Firmware » d'Eden ; version « 18.1.0 » d'après le nom du dossier (non vérifiable sans clés) ; ⚠️ Eden
REFUSE l'installation sans `prod.keys` : le dire avant de proposer. `verification: nca_contentid`.

### 1.11 (04/10) — archives et PS2
Type `archive` (blueMSX). PS2 = 3 BIOS (Europe par défaut, USA et Japon facultatifs) dans `bios/` de PCSX2 ; un seul
suffit (PCSX2 reconnaît le contenu) ; modifier `PCSX2.ini` clé par clé (`[Filenames] BIOS =
ps2-0250e-20100415.bin`, `[Folders] Bios = bios`, `[EmuCore] EnableFastBoot = true` ; à la création ajouter `[UI]
SettingsVersion = 1`) ; ne jamais toucher aux `.nvm`. BIOS « admin » (gardés à la main avec nom + système)
rapprochables.

### 1.12 (05/10) — les cœurs RetroArch servis
- `GET /emulateurs/retroarch/coeurs` → `{coeurs: [{coeur, source, version, version_retroarch, build_le, sha256_zip,
  sha256_dll, taille, recupere_le, url}]}`.
- `GET|HEAD …/retroarch/coeurs/{coeur}/fichier` = un zip avec `<coeur>.dll` à la racine : DÉZIPPER dans `cores\` de
  RetroArch, vérifier `sha256_zip` (et `sha256_dll` après extraction). Reprise `Range` ; `ETag` = `sha256_zip` ; PAS
  immuable (revérifier l'empreinte publiée).
- `source` `stable` = paquet stable RetroArch (`version` = `version_retroarch` = « 1.22.2 ») ; `source` `nightly` = pris
  une fois et FIGÉ (« nightly 2026-10-04 », `version_retroarch` null : applewin, emuscv, hatarib).
- Le conseil porte `paquet {url, sha256, taille, version, source}` sur son cœur principal ET sur chaque alternative qui
  a un cœur (null si non servi : RetroArch l'installe lui-même). Aucun `.info` servi.

### 1.13 (05/10) — le romset MAME
Plateforme « Arcade », MAME 0.289 (`version_attendue`). Chaque version d'une fiche Arcade porte `mame {nom (NOM
COURT, ex. « mslug »), version, parent, complet}` et ses fichiers : le zip AUTONOME du jeu (BIOS et devices DEDANS)
et, s'il en a, ses CHD. Chaque fichier porte `dossier` : vide = à plat dans le rompath ; non vide = dans
`<rompath>/<dossier>/` (une CHD vit dans le dossier de son PARENT). Lancer `mame <nom> -rompath "<rompath>"` (pas le
chemin du zip). `complet: false` = une CHD manque encore : dire « incomplet ». Les clones sont des VERSIONS de la
fiche du parent.

### 1.14 (18/10, Firehouse 2.72.1, en-tête `X-Api-Jeux-Version: 1.14`) — fiche réunie : « fusionné dans N »
Reçu par message de la session Firehouse (besoin 22 de Frogtend, demandé par Seb le 18/10).
- `GET /jeu/{ancien}` et TOUTES les routes d'un jeu (`/medias`, `/documents`, `/media`, `/fichier`, `/annexe`,
  `/triche`, `POST /assistant` avec un ancien `media_id`) → **410** `{ok: false, fusionne_dans: N, le, detail}` ; une
  chaîne A→B→C donne directement C.
- Page 1 de `/catalogue` : `fusions: [{ancien, nouveau, le}]`, TOUJOURS présente (aussi sans `depuis` ; filtrée par
  `le >= depuis` si donné ; jamais par `plateforme`).
- Fail-closed : jeu caché à ce jeton, ou ancienne fiche cachée/réservée sans droit → 404, identique à un numéro
  inconnu. Un numéro repris par une fiche vivante sert cette fiche (200).
- Les `telechargement_id` des versions sont GARDÉS tels quels sur la nouvelle fiche ; exceptions : 3 versions de stock
  déplacées plus tard vers une troisième fiche (repli : chercher par `sha1`/`crc32`), et deux versions de recensement
  `telechargement_id: 0`.
- Exemple réel (Firehouse) : `GET /jeu/1927` → 410 `{ok: false, fusionne_dans: 324, le: "2026-10-05T14:02:37"}` ;
  154 fusions au 18/10. Un client < 1.14 peut traiter le 410 comme un 404.

Précisions de Firehouse (19/10, besoin 23) : `fusions` est filtrée par grade, fail-closed (les deux fiches visibles à
ce jeton, jamais un ancien numéro repris par une fiche vivante). Un `telechargement_id` négatif est une vraie version :
`-<n° de ROM du stock>` (-1 existe), `-(10¹⁵ + …)` pour une version MAME ; `0` = recensement.

### 1.15 (18/10, Firehouse 2.76.0, en-tête `X-Api-Jeux-Version: 1.15`) — les infos du jeu
Reçu par message de la session Firehouse (sur demande de Seb), en service depuis le 18/10 à 22 h 37. Ajout compatible :
un client < 1.15 ignore le champ.
- `GET /jeu/{id}` porte `infos: {date_sortie, type_sortie, esrb, pegi, note, joueurs_min, joueurs_massif}` :
  - `date_sortie` : `AAAA`, `AAAA-MM` ou `AAAA-MM-JJ`, `""` si inconnue ;
  - `type_sortie` : `Released`, `Unreleased`, `Early Access`, `Homebrew`, `ROM Hack`, `Unlicensed`, `DLC` ou `""` ;
  - `esrb` : libellé LaunchBox (`E - Everyone`, `E10+ - Everyone 10+`, `T - Teen`, `M - Mature`, `AO - Adults Only`,
    `EC - Early Childhood`, `RP - Rating Pending`, `Not Rated`) ou `""` ;
  - `pegi` : 3, 7, 12, 16, 18 ou `null` (aucun jeu n'en a encore : seulement par une correction d'admin) ;
  - `note` : 0 à 5 (0 est une vraie note) ou `null`, NON arrondie (ex. 3.93827160493827) ;
  - `joueurs_min` : entier ou `null` ; `joueurs_massif` : booléen.
- `joueurs` et `cooperatif` restent à leur place. `/catalogue` ne change pas : `infos` n'est qu'au détail.
- Corrigeables par un admin (verrouillé contre la mise à jour LaunchBox de la semaine, appliqué aux fiches publique et
  réservée) ; une correction fait bouger `maj_le`.
- ⚠️ Lues EN DIRECT dans la base des jeux : la mise à jour LaunchBox de la semaine peut changer une info NON corrigée
  sans faire bouger `maj_le` → pour un écran qui s'en sert, relire le détail à l'ouverture de la fiche.
- Exemple réel (Dune, `launchbox_id` 14133) : `"infos": {"date_sortie": "1992", "type_sortie": "Released", "esrb":
  "Not Rated", "pegi": null, "note": 3.93827160493827, "joueurs_min": null, "joueurs_massif": false}`.
- Côté Frogtend : pas encore affiché (à proposer à Seb : fiche du jeu — date, classement d'âge, note).

### 1.16 (19/10, Firehouse 2.78.0, en-tête `X-Api-Jeux-Version: 1.16`) — lignes de commande des autonomes, plateformes
Reçu par message de la session Firehouse (sur demande de Seb), en service le 19/10 à 0 h 11. Ajout compatible.
- `conseil.ligne_de_commande` d'un émulateur AUTONOME est maintenant remplie (avant : toujours vide) : les ARGUMENTS
  après le `programme` de la source, vérifiés dans les sources ou la doc officielle de chaque émulateur :
  Dolphin `-b -e "%rom%"` ; PCSX2 `-batch -fullscreen -- "%rom%"` ; RPCS3 `--no-gui --fullscreen "%rom%"` ; Cemu et
  Eden `-f -g "%rom%"` ; xemu `-full-screen -dvd_path "%rom%"` (non vérifié : XISO peut-être exigé) ; Xenia Canary
  `--fullscreen "%rom%"` ; EKA2L1 `-f --mount "%rom%"` ; BigPEmu `"%rom%" -localdata` (l'image EN PREMIER) ; MAME
  (Arcade) `%rom_nom% -rompath "%rom_dossier%"` ; ScummVM `-f -p "%rom%" --auto-detect` (ici `%rom%` = le DOSSIER du
  jeu) ; machines de salon par MAME `studio2 -cart "%rom%"` (crvision, apfm1000, vsmile, pv1000 : même forme ; gamecom
  `-cart1 "%rom%"`). Vide = non fournie (Azahar, Vita3K, shadPS4, Apple I) : programme + fichier, comme avant.
- Règles : remplacer `%rom%` (le fichier), `%rom_nom%` (son nom sans extension), `%rom_dossier%` (son dossier, SANS
  barre finale) ; une variable inconnue = ne pas lancer ; jamais de shell ; MAME : dossier de travail = dossier de MAME
  (une machine de salon cherche ses ROM système dans `roms/`).
- 21 plateformes de plus au conseil : Casio PV-1000, RCA Studio II, VTech CreatiVision, Tiger Game.com, APF
  Imagination Machine, VTech V.Smile, Apple I, Fairchild Channel F, Watara Supervision, Mega Duck, NEC PC-9801, Sharp
  X1, Sega Dreamcast VMU, Bandai Sufami Turbo, J2ME ; d'avance : Nintendo 3DS, Sony Playstation Vita, Sony Playstation
  4, SNK Neo Geo CD, Atari 800, Sharp X68000.
- BIOS des machines MAME de salon : un zip système dans `roms/` de MAME (`racine: dossier_emulateur`, `chemin:
  roms/studio2.zip`…), servis : studio2, crvision, gamecom, apfm1000, vsmile (apple1 non servi, incomplet).
- Valeurs changées : Emerson Arcadia 2001 → cœur `amiarcadia_libretro` ; clés Wii U `chemin: portable/keys.txt`
  (toujours `coffre: true`) ; 10 cœurs de plus servis (freechaf, potator, sameduck, np2kai, x1, vemulator, squirreljme,
  neocd, atari800, px68k).
- Exemple réel (19/10) : `GET /emulateurs?plateforme=Nintendo GameCube` → `conseil.emulateur: "dolphin"`,
  `conseil.ligne_de_commande: "-b -e \"%rom%\""`.
- ⚠️ Côté Frogtend (relevé du 19/10, avant adaptation) : `ligneDe` (src/lib/emulateurs/pret.ts) colle les options de
  Frogtend devant `%rom%` de la ligne du conseil → options EN DOUBLE pour un autonome (Dolphin `-b -e … -b -e`) ;
  `%rom_nom%`/`%rom_dossier%` ne sont pas remplacés ; MAME construit sa propre commande. ✅ Adapté en 0.69.0.
- Réponses de Firehouse (19/10) : `%rom_dossier%` à la racine d'un disque — correction de Seb : PAS d'exception au
  contrat (les jeux sont dans les dossiers de jeux choisis, la racine n'est pas un cas prévu ; si quelqu'un la choisit
  quand même, c'est accepté sans règle). Frogtend y garde `D:\` (« D: » seul voudrait dire le dossier courant de D:). xemu : XISO EXIGÉ (doc officielle « Disc Images » : un ISO Redump n'est pas
  compatible ; conversion `xdvdfs pack jeu.iso`, sans le correctif média des .xbe) ; la `note` du conseil Xbox le dit
  (Firehouse 2.78.2) ; aucun jeu Xbox au stock au 19/10. Le `username` d'un compte ne change jamais (seul le grade).

### 1.18 (19/10, Firehouse 2.81.2, en service le 19/10 à 16 h 37) — patchs RPCS3 (besoin 24)
Reçu par message de la session Firehouse, sur décision de Seb (un essai, puis une vérification par jour). Ajout
compatible.
- Firehouse garde la liste officielle `patch.yml`, prise comme RPCS3 la prend (rpcs3.net, moteur 1.2) et contrôlée
  comme lui (moteur, sha256, YAML lu, taille) ; vérifiée chaque jour, l'ancienne copie reste servie si une nouvelle est
  refusée. Au 19/10 : 1,2 Mo, 4 204 patchs pour 1 088 numéros de série.
- **État de la liste** : `GET /api/jeux/v1/emulateurs/rpcs3/patchs[?v=1.2]` → `{version_moteur, sha256, taille,
  maj_le, vu_le, fichier}` ; 404 si ce moteur n'a pas de copie ; `v` invalide → 404.
- **Le fichier** : `GET …/rpcs3/patchs/fichier?v=1.2` → `patch.yml` brut ; reprise `Range`, `HEAD`, `ETag` = sha256 ;
  **503** pendant un remplacement (réessayer plus tard). Vérifier le sha256 AVANT de remplacer
  `<config RPCS3>/patches/patch.yml`. Ne JAMAIS toucher `imported_patch.yml` (à l'utilisateur) ; `patch_config.yml` seulement pour activer un patch,
  à la demande de la personne, après une copie de sauvegarde (lecture côté Frogtend, 19/10 : les deux phrases du
  message de Firehouse se lisent ainsi).
- **Par jeu** : `GET …/rpcs3/patchs?serial=BLES00932[&version_jeu=01.02]` → `{patchs: [{hash, description, titre,
  versions_du_jeu, auteur, notes, patch_version, groupe}]}`. `serial` : 9 lettres ou chiffres (TITLE_ID du PARAM.SFO),
  `version_jeu` = APP_VER ; serial invalide → 400. `versions_du_jeu` : une liste, ou `"All"`. `hash` = clé de RPCS3
  (`PPU-…`, `SPU-…`, `PRX-…`, `OVL-…`). Les patchs génériques (titre et série « All ») ne se cherchent pas par série :
  ils sont dans le fichier et RPCS3 les applique lui-même.
- **Activer un patch** : écrire SON `patch_config.yml` (après une copie de sauvegarde).
- Exemple réel : BLES00932 (Demon's Souls) → 5 patchs (Aspect Ratio, Disable Motion Blur, Enable FreeCam, Skip Intro
  Videos…) ; relevés complets à la fin de EXEMPLES-API-JEUX-V1.md (côté Firehouse).
- **Besoin 25 (mods), décisions de Seb** : Nexus SANS clé d'API (payante, et interdite pour une application partagée ;
  ⚠ décision du 19/10 remplacée : clé PERSONNELLE de chaque utilisateur, gratuite, voie `nxm://`, livrée en 0.82.0)
  — Frogtend montre le LIEN de la page Nexus, chacun télécharge avec son compte ; un mod servi en FICHIER à tous :
  seulement sous licence libre explicite (GitHub d'abord), empreinte vérifiée, validé un par un par un admin, jamais
  pour un jeu en ligne, jamais mis à jour sans nouvelle validation. Rien de livré pour le 25 au 19/10 (annoncé en 1.19).

### 1.19 (19/10, Firehouse 2.82.0, en service le 19/10 à 17 h 50) — codes et mods (besoin 25)
Reçu par message de la session Firehouse ; détail dans son BRIEF § 1.5 et § 3 (« Codes et mods (1.19) »), relevés
réels à la fin de son EXEMPLES-API-JEUX-V1.md. Décisions de Seb (19/10) :
1. **Frogtend télécharge les MODS lui-même** (exception au « jamais sur Internet », limitée aux mods ; Firehouse n'en
   garde aucune copie). GitHub : `fichiers[].url`, sha256 vérifié quand il est donné (différent : rien installé, liste
   redemandée — relue chaque jour). Nexus : la voie OFFICIELLE `nxm://` (s'enregistrer pour les liens « Mod Manager
   Download », puis demander le lien à l'API Nexus avec la clé d'API PERSONNELLE de l'utilisateur — gratuite, dans les
   réglages de son compte Nexus ; chacun son compte et sa clé, rangés chez lui). JAMAIS d'automate sur les pages de
   Nexus (conditions d'usage art. 11 : robots interdits, compte suspendu).
2. Aucune validation par un admin ni filtre adulte sur les mods. Seul refus de principe : `refus: "anti_triche"` (jeu
   à anti-triche : le lien reste, aucun fichier). `licence`, `licence_libre`, `pre_version`, `depot_deplace` : AFFICHÉS
   avant le oui, jamais bloquants. Autres refus = Firehouse ne sait pas QUEL fichier donner (`sans_release_precise`,
   `liens_contradictoires`, `github_indisponible`…).
3. `a_confirmer: false` seulement quand la consigne PCGamingWiki dit d'extraire à la racine du jeu, pour une release
   précise et (si elle en nomme un) pour CE fichier ; sinon montrer `consignes_url` et demander où poser. Frogtend
   choisit ajouter ou remplacer en comparant l'archive au dossier du jeu (sauvegarde avant).
4. Nouveau `references` : liens seulement CITÉS par la page, jamais à télécharger. `liens` garde son sens (1.18).
5. Jeu sans fiche (25a) : `GET /api/jeux/v1/triche/recherche?titre=&plateforme=&rom=&serial=&steam_appid=` (au moins
   un) → même forme que `/jeu/{id}/triche` + `patchs_rpcs3` (null hors numéro PS3, [] sans patch ; tiret accepté).
   Sans plateforme : seul le numéro rapproche, aucun mod (mods seulement pour une plateforme PC ou un `steam_appid`).
   Même réponse quel que soit le grade, jeu connu de Firehouse ou non. Fichier d'un code :
   `GET /api/jeux/v1/triche/{cle}/fichier[?rom=]`, en reprenant le `fichier` de la liste tel quel.
6. ⚠️ Les clés de code changent de forme PARTOUT (y compris `/jeu/{id}/triche`) : `source-<16 hexa>`, stables d'une
   semaine à l'autre ; une ancienne clé numérique → 404 : toujours reprendre la clé dans la liste.
7. Un identifiant PPSSPP partagé par deux jeux (19 cas, dont ULES-00301) → UN seul .ini qui contient les deux blocs.
- Côté Frogtend (relevé du 19/10) : les clés de code sont lues dans la liste à chaque fois (`codes[].cle`, texte) et
  jamais gardées : la nouvelle forme passe telle quelle. ✅ Mods GitHub adaptés en 0.81.0 : un fichier n'est installé
  d'un clic que si `methode: extraire`, `cible.base: jeu`, archive `.zip`, `taille` donnée, `refus` nul ; `a_confirmer`
  respecté (consignes, choix racine / dossier du programme, jamais au canapé) ; `licence`, `licence_libre`,
  `pre_version`, `depot_deplace`, empreinte absente AFFICHÉS avant le oui ; `references` montrées comme pages citées,
  jamais téléchargées ; `sources_url` et les autres méthodes ignorés (la page reste). Recherche d'un jeu sans fiche :
  ✅ 0.81.1 (jeu importé : `titre`, `plateforme` toujours, `rom` = nom du fichier seul, `serial` PS3 ; le `fichier` d'un
  code repris tel quel, seule une route `/triche/<clé>/fichier` admise ; relevé réel : Sonic → 8 codes RetroArch,
  Super Mario World avec `rom` → 1 code, `fichier` avec `?rom=`). Nexus (`nxm://`, enregistré par l'installeur, ✅ Seb) : 0.82.0.

### 1.20 (19/10, Firehouse 2.84.0, en service le 19/10 à 21 h 37) — patchs RPCS3 en français (besoin 26)
Reçu par message de la session Firehouse ; accord chiffré de Seb après un échantillon de 3. Ajout compatible.
- Chaque patch de `GET …/rpcs3/patchs?serial=` (et de `patchs_rpcs3` dans `/triche/recherche`) porte en plus
  `description_fr` et `notes_fr`, traduits UNE fois par Firehouse (touches, chiffres, versions, sigles laissés tels
  quels). `null` = pas encore traduit (montrer l'anglais, marqué « en anglais ») ; `""` = texte d'origine vide.
- `description` et `notes` restent l'anglais d'ORIGINE : c'est `description` que RPCS3 attend dans
  `patch_config.yml` — n'y écrire JAMAIS la traduction.
- Relevé réel (BLES01227) : « Boot to title screen » → « Démarrage jusqu'à l'écran titre » ; « Developer Menu » →
  « Menu développeur » (note : « Appuyez sur la croix directionnelle gauche à tout moment pour accéder au menu
  développeur. ») ; « Disable Ambient Occlusion » → « Désactiver l'occlusion ambiante ».

### 1.21 (20/10, Firehouse 2.89.0, en service le 20/10 à 15 h 22, en-tête `X-Api-Jeux-Version: 1.21`) — réconciliation (besoin 28)
Reçu par message de la session Firehouse (référence : `docs/frogtend/BRIEF-AGENT-FROGTEND.md` § 3 « Réconciliation
(1.21) » du dépôt Firehouse). La route ne fait que LIRE.
- `POST /api/jeux/v1/reconcilier` `{"fichiers": [{cle, groupe?, plateforme, nom, taille, sha1?, crc32?, entrees?:
  [{nom, crc32, taille}]}]}`.
  - Lots ≤ 500 fichiers (413 au-delà, la limite est dans le message), ≤ 4 096 entrées par fichier, ≤ 50 000 entrées
    par appel (réglables par l'admin : `jeux.reconcilier.lot_max` / `entrees_max` / `entrees_lot_max`).
  - `nom` = nom SEUL, jamais un chemin (400) ; `cle` = la nôtre, unique dans l'appel, rendue telle quelle ; `groupe`
    relie les fichiers d'un même jeu (.cue + .bin, .m3u + disques).
  - `plateforme` (nom LaunchBox) INDISPENSABLE au rapprochement par contenu et par nom (sans elle : seuls sha1 et
    signature MAME répondent).
- Sens des empreintes : `sha1` = le fichier TEL QU'IL EST sur le disque (un .7z entier) ; `entrees` = nom SANS
  dossier + crc32 + taille lus dans le répertoire du zip/7z (sans décompresser) ; fichier en clair (.nes, .sfc,
  .lnx) : `crc32` + `taille` du fichier ENTIER, en-tête compris.
- MAME : nom court (.zip) + l'ENSEMBLE des entrées ; « exact » seulement si l'ensemble (crc, taille) = celui du
  romset 0.289 de Firehouse (zips autonomes, BIOS et parent inclus) ; split ou autre version = « probable » (motif
  « autre version du romset MAME ») ; zip MAME SANS entrées = « probable » par le nom court.
- Réponse, une entrée par fichier : `{cle, statut: exact|probable|inconnu, correspondance:
  sha1|contenu|mame_ensemble|nom_taille|nom|null, confiance (1,0 exact ; 0,6 probable 1 candidat ; 0,5 plusieurs ; 0
  inconnu), media_id, telechargement_id, motif, candidats: [{media_id, telechargement_id}] (≤ 10 ; plusieurs = jamais
  exact), groupe?}` + `groupes: [{groupe, statut, media_id, telechargement_id, manquants}]` (exact seulement si TOUS
  les fichiers du groupe le sont). « exact » par contenu = MÊME ensemble d'entrées (partiel ou augmenté = probable).
  Plages de `telechargement_id` : stock = -<n° de ROM>, MAME ≤ -10^15.
- Règles : Frogtend ne rattache SEUL que les « exact » ; le reste est MONTRÉ à la personne. Seules les fiches que CE
  jeton voit sont cherchées (un jeu réservé ou caché répond comme un inconnu). 1re version (décision de Seb) :
  cartouches (stock No-Intro) + MAME ; disques / PS3 / PC = au mieux « probable ».
- État de l'index au 20/10 ~16 h 30 : sha1 des cartouches prêt ; le CONTENU des 16 512 archives du stock en lecture
  (fin vers 20 h 05), puis les signatures MAME (dans la soirée). Premier vrai essai APRÈS ~20 h 30 : Firehouse
  confirmera la fin des deux passages, avec un relevé réel.
- Aussi (2.90.0, 20/10) : une fiche de la bibliothèque RÉSERVÉE (admin seul) a `launchbox_id: null` au détail (clé
  LaunchBox interne) ; le sens du champ ne change pas — ne pas en déduire « jeu inconnu ».

### 1.22 (20/10, Firehouse 2.92.0, en service le 20/10 vers 18 h 25, en-tête `X-Api-Jeux-Version: 1.22`) — MAME par machine et CHD (besoin 29)
Reçu par message de la session Firehouse (référence : BRIEF § « 1.22 » et `docs/frogtend/EXEMPLES-API-JEUX-V1.md`
§ 1.22 du dépôt Firehouse). Index : 8 326 machines servies, 124 726 ROM requises, 298 avec un disque.
- Pour une requête 1.21 (sans `chd_sha1`), le HAUT de chaque réponse est INCHANGÉ. S'ajoute, pour un fichier
  Arcade : `machines: [{nom_court, statut: exact|probable, correspondance: mame_requis|chd_sha1, media_id,
  telechargement_id, manquantes, dependances: [{nom_court, type: bios|device}], disques: [{nom, chd_sha1, present}],
  complet_chez_nous}]`.
- Ce que MAME peut lancer avec CE zip : zip du PARENT (fusionné ou non) → le parent ET ses clones ; zip d'un CLONE →
  ce clone SEUL.
- exact = TOUTES les ROM requises de la machine (listxml 0.289, hors BIOS et ROM optionnelles) dans `entrees` ;
  probable = au moins la MOITIÉ ET, pour un clone, au moins une de ses ROM PROPRES ; sinon pas listée. Envoyer TOUTES
  les entrées (noms et sous-dossiers ignorés, doublons permis).
- `dependances` (précisé par Firehouse le 20/10 : SEULEMENT ce qui a des ROM à soi — le BIOS en remontant `romof`,
  puis les devices avec au moins une ROM, parcours récursif, sans doublon : tout ce qui est listé et absent est un
  vrai manque) : BIOS / devices à avoir À CÔTÉ (ex. neogeo) — la machine est exacte quand même ; à Frogtend de
  vérifier qu'ils sont chez la personne.
- CHD : champ `chd_sha1` (40 hexa) = SHA1 GLOBAL de l'en-tête (v5 offset 84, v4 48, v3 80) ; JAMAIS dans `sha1`.
  Rend toutes les machines qui demandent ce disque ; au fichier : exact si une seule, sinon probable + candidats —
  SAUF si le zip du MÊME `groupe` désigne l'une d'elles : alors exact sur elle. Nouvelle `correspondance` au
  fichier : `chd_sha1`. `disques[].present` : vrai/faux si le CHD est dans le même `groupe` que le zip, sinon null ;
  `complet_chez_nous` : faux si la version de Firehouse n'a pas tous ses disques.
- ⚠️ Le verdict de GROUPE reste calculé sur le haut de réponse (sémantique 1.21) : pour l'arcade, LIRE `machines`
  (exact au niveau machine), pas `groupes`.
- Limite connue : un set SPLIT n'est jamais exact pour un clone seul (chaque zip est jugé seul).
- Relevé réel (identifiants) : 2020bb.zip fusionné → machines 2020bb, 2020bba, 2020bbh exact ×3, dépendance neogeo
  (bios), haut probable / nom ; 2020bba.zip → 2020bba seul exact ; CHD seul 015cb0e6… → raycrisj exact (bios
  coh3002t) ; groupe fbaitmca.zip + CHD 0b567bf2… → CHD tranché sur fbaitmca, present = true, groupe probable.
  media_id : 2020bb 12984 (telechargement_id parent -1234836732104409, 2020bba -1047494276407722, 2020bbh
  -1195061964255313) ; raycrisj 12484 / -1281373763000399 ; fbaitmca 15103 / -1218799250261530. JSON exact reçu le
  20/10 : `src-tauri/fixtures/simule/reconcilier-122.json`.

### 1.23 (20/10, Firehouse 2.94.0, en service le 20/10 à 22 h 29, en-tête `X-Api-Jeux-Version: 1.23`) — rôles des fichiers, forme d'installation, multi-disques
Reçu par message de la session Firehouse (BRIEF § 1.23 du dépôt Firehouse). Contexte : Seb fait rapatrier les jeux de
Venkman dans Firehouse (4 392 jeux d'ordinateurs/portables rangés le 20/10 ; puis CPC, consoles à disques, Wii/Wii
U/PS3/Switch, PC) ; les consoles récentes vont dans une 2ᵉ bibliothèque « Jeux vidéo — récents » (Stay-Puft) : même
API. Ajouts COMPATIBLES au détail `/jeu/{id}` :
- `versions[].fichiers[].role` : `jeu` (défaut), `liste_disques` (le .m3u d'un multi-disques), `maj`, `dlc`,
  `licence` (.rap PS3, servi avec son DLC), `archive_a_extraire` (ZIP64 « stocké », sans compression).
- `versions[].installation = {forme, extraire_dans, lancer, arguments}` — forme : `fichier` (défaut : tout se pose
  dans le dossier de jeux choisi), `archive` (extraire dans `extraire_dans`, relatif au dossier choisi),
  `installeur` (lancer l'installeur d'origine), `contenus_emulateur` (poser le jeu de base puis installer
  maj/dlc/licence DANS l'émulateur : Eden pour la Switch, « Install Packages/Raps » de RPCS3) ; `lancer` = le
  fichier à ouvrir.
- MULTI-DISQUES : un jeu en plusieurs disques est UNE version. ⚠️ Son fichier n=0 est le .m3u : ne JAMAIS supposer
  que n=0 est le disque 1 — lancer `installation.lancer` (le .m3u ; tous les disques dans le même dossier, le .m3u
  ne contient que leurs noms nus). Une version réunie porte `disques: [{disque, telechargement_id}]` et N'A PAS
  d'empreinte de version (`sha1`/`crc32` vides).
- `/reconcilier` : un disque d'une version réunie rend le `telechargement_id` de SA VERSION + `disque: N` (un groupe
  disque 1 + disque 2 est « exact ») ; `/fichier/{id}/{version}/{n}` accepte aussi l'identifiant d'un disque ;
  3ᵉ exception à « les telechargement_id des versions sont gardés » (le disque 1 garde le sien et devient celui de
  la version).
- Relevé réel n° 1 (20/10, Firehouse 2.94.1, Xak PC-8801) : `.m3u` (role `liste_disques`) + 4 `.zip` TOSEC (role
  `archive_a_extraire`, un .d88 dans chacun) ; le .m3u liste les noms INTERNES (.d88) — corrigé à la demande de
  Frogtend (doc libretro : QUASI88 ne lit ni .zip ni un .zip nommé par un .m3u). Forme `fichier` tant qu'il y a un
  `liste_disques` ; `archive` seulement pour un `archive_a_extraire` SANS liste. Rangé :
  `src-tauri/fixtures/simule/version-multidisques-123.json`.
- Côté Frogtend (0.85.1) : `installation.lancer` suivi s'il est l'un des fichiers reçus (forme vide ou `fichier`),
  sinon le choix d'avant (.m3u d'abord) ; chaque `archive_a_extraire` décompressée À CÔTÉ d'elle (sans sous-dossier,
  doublons entre archives refusés, jamais par-dessus un fichier existant, place vérifiée, taille annoncée jamais
  dépassée) ; les zips sont GARDÉS (réinstallation, fichiers reçus complets) ; les fichiers posés retenus
  (`Installation.extraits`), relevés au manifeste (une partie écrite dans un disque part à l'abri) et effacés au
  retrait ; tout .m3u lancé est vérifié avant (chaque disque présent, chemin sûr, ≤ 64 Ko). Rôles `maj`/`dlc`/
  `licence` et formes `archive`/`installeur`/`contenus_emulateur` : pas encore lus (pas servis).
- Aujourd'hui SEUL `liste_disques` est posé ; `maj`/`dlc`/`licence`/`archive_a_extraire` et les formes
  archive/installeur/contenus_emulateur arriveront avec les lots Switch, PS3 et PC (contrat fixé d'avance).

### Note 2.58.0 (contrat inchangé)
Un jeu peut SORTIR du catalogue (absent de `ids_visibles`) parce que sa fiche a été RÉUNIE à celle du même jeu
(« Probotector 2 » → « Super C ») : ses versions sont sur l'autre fiche ; les données locales liées à l'ancien id ne
sont pas redirigées (une indication « fusionné dans N » serait un ajout 1.14 — à demander à Seb si gênant).

### 1.61 (27/11, Firehouse 4.7.0, EN SERVICE, `X-Api-Jeux-Version: 1.61`) — 🎁 BONUS GOG, 2e moitié (lot B2) : annonces, envois, lecture
Reçu par message de la session Firehouse (27/11), Seb d'accord. Ajout compatible ; la 1.60 ne change pas.
1. `POST /bonus/annonces` — ADMIN seul (403 sinon). Corps `{gog_id, launchbox_id?, titre?, possesseur?, boutique?,
   compte_boutique?, bonus}` ; `bonus` = la liste `bonus_content` TELLE QUE GOG LA DONNE (`{id, name, type,
   files:[{id,size}]}`), ou nos noms (`gog_bonus_id, nom, type_gog, fichiers:[{gog_file_id, taille, nom?}]`). `count`
   jamais lu ; seuls les numéros comptent (deux « wallpapers (en) » = deux bonus). Sans `launchbox_id`, le jeu doit être
   reconnu « exact », sinon 409 `{code:"ambigu", candidats}` ou 404 `{code:"introuvable"}`.
   Réponse `{ok, media_id, launchbox_id, fiche_creee, reserve, bonus:[{gog_bonus_id, type, etat:
   deja_la|a_envoyer|refuse, motif, fichiers:[{gog_file_id, etat, envoi?, motif?}]}]}`. Fiche retrouvée ou créée
   « possédé » ; possesseur noté (par défaut le compte du jeton) ; ré-annoncer ne change rien.
   Types : audio → `bande_son` ; guides & reference → `guide` (`manuel` si le nom contient « manual ») ; wallpapers →
   `fond_ecran` ; artworks → `artbook` (`livre` si le nom contient « comic ») ; avatars → `avatar` ; inconnu → `autre` ;
   « game add-ons » et « codes » → `etat: refuse`, `type: null` (le jeu lui-même, une clé : jamais servi).
2. `POST /bonus/envois` — ADMIN. Corps `{media_id, gog_bonus_id, gog_file_id, nom, taille, sha256, md5?}` : `taille`
   = taille EXACTE du fichier téléchargé (celle de GOG est arrondie au Mo), `nom` = son vrai nom. Réponses :
   `{deja_la:true, motif}` ; `{deja_la:false, refuse:true, motif}` (refus qui tient au fichier : ne JAMAIS le renvoyer) ;
   `{envoi, recu, taille, etat}`. Idempotent (même admin + même sha256 = même envoi). Pas de plafond : seule la place
   réelle refuse (507 chiffré) ; 503 + Retry-After si le stockage est démonté ; 404 si le bonus n'a pas été annoncé ou
   si la fiche est cachée à ce jeton.
   Puis `PUT|HEAD|GET /bonus/envois/{id}` EXACTEMENT comme les envois Switch 1.42 : morceaux ≤ 8 Mo avec Content-Range ;
   409 `{recu}` = reprendre à `recu` ; HEAD → `X-Recu`, `X-Etat` ; `etat` en_cours → verification → range | refuse.
   Firehouse vérifie taille, sha256, md5 s'il est donné (md5 faux = refus PASSAGER, renvoyable), le FORMAT lu dans le
   fichier (pdf, epub, zip, 7z, jpg, png, webp, mp4, mkv, mp3, flac, ogg, txt) et le contenu LISTÉ d'une archive (un
   exécutable fait refuser l'archive ; un .bin seul refusé, un .bin avec son .cue accepté). Même sha256 déjà rangé sous
   un autre numéro → `deja_la`.
3. Lecture, pour tous ceux qui voient la fiche :
   - `GET /jeu/{id}/bonus` → `{ok, bonus_empreinte, bonus:[{id, type, nom, langue, format, taille, sha256,
     source:"gog", gog_bonus_id, nom_fichier, album:null}]}` ; seuls les bonus RANGÉS y figurent ; `album` viendra
     avec B3 (album BO-Jeux construit depuis le FLAC seul).
   - `GET|HEAD /jeu/{id}/bonus/{bid}/fichier` : Range, ETag = sha256, Content-Disposition attachment, CSP sandbox,
     nosniff.
   - Catalogue : chaque jeu porte `bonus` (un nombre) et `bonus_empreinte` (null sans bonus) ; empreinte changée =
     relire `/jeu/{id}/bonus`. Un bonus rangé change `maj_le` de la fiche (la synchro incrémentale le voit).
   - `/moi.edition.bonus` = `{types, formats}` pour un admin, `false` sinon.
- Exemple (tests de Firehouse, aucun bonus réel encore envoyé) : annonce de Soundtrack (FLAC) 87262 →
  `{gog_bonus_id:"87262", type:"bande_son", etat:"a_envoyer", fichiers:[{gog_file_id:"87262", etat:"a_envoyer"}]}` ;
  Legacy 1.63 95863 → `{gog_bonus_id:"95863", type:null, etat:"refuse", motif:"type de bonus refusé : « game add-ons »
  (le jeu lui-même ou une clé personnelle — jamais servi)"}`.
- Le premier envoi réel (Cyberpunk) se fera quand Seb le voudra : rien ne se lance sans son accord.
- Complément (28/11, Firehouse 4.8.0, contrat toujours 1.61, rien de nouveau à appeler) : `album` est REMPLI dans
  `GET /jeu/{id}/bonus` pour chaque bande-son : `{media_id, titre}` quand elle est devenue un album de la médiathèque
  BO-Jeux, `null` sinon. Construit en fond quelques minutes après le rangement du ZIP, depuis le FLAC seul (même si le
  MP3 est arrivé avant), jamais pour un jeu réservé. Ce `media_id` est une fiche MUSIQUE, à ouvrir dans Firehouse, pas
  comme un jeu. Le reste ne change pas (ZIP toujours servi par `…/bonus/{bid}/fichier`) ; `bonus_empreinte` ne change
  PAS quand l'album apparaît : relire `/jeu/{id}/bonus` après un envoi pour le voir arriver.

### 1.60 (27/11, Firehouse 4.6.0, EN SERVICE, `X-Api-Jeux-Version: 1.60`) — 🎁 BONUS GOG, 1re moitié (projet « 1.57 »)
Reçu par message de la session Firehouse (27/11). Ajout compatible.
1. `GET /jeu/gog/{gog_id}` → `{ok, media_id, launchbox_id}` ou 404 `{ok:false, code:"introuvable"}` (comme
   `/jeu/steam` ; un jeu caché = absent). Le numéro GOG n'est posé chez Firehouse qu'à la 1re annonce de bonus : avant, 404.
2. `POST /bonus/identifier {gog_id, titre, dossier?, steam_appid?}` → `{ok, statut: exact|probable|inconnu,
   launchbox_id, media_id (null = pas encore de fiche), titre, plateforme:"Windows", reconnu_par:
   gog_id|steam_appid|ludusavi|titre, candidats [{launchbox_id, titre, plateforme, annee, media_id}], motif}`.
   Lecture seule, tous les grades. Ordre : numéro GOG déjà posé → steam_appid → manifeste Ludusavi → titre
   (« probable » au mieux). Jeux Windows seulement ; plusieurs jeux = « probable », jamais le premier d'office ;
   `gog_id` non numérique = 400 `{code:"type"}`. Exemple réel : `{"gog_id":"1423049311","titre":"Cyberpunk 2077"}` →
   `{"statut":"exact","launchbox_id":14517,"media_id":null,"titre":"Cyberpunk 2077","reconnu_par":"ludusavi",…}`.
3. `GET /jeu/{id}` gagne `possesseurs`, toujours présent : jeton ADMIN `[{username, boutique, compte_boutique, depuis}]`,
   autres `[{boutique}]` (jamais un nom). Vide tant que personne n'est noté. Jamais gardé en cache d'un profil à l'autre.
4. `POST /nexus/{jeu}/mod/{id}/fichier/{fid}/obtenir?launchbox_id=<lb>` (facultatif) : le fichier gardé est rattaché
   au jeu PC ; pour un ADMIN, la fiche est créée « possédé » si elle manque. Sans `launchbox_id`, rien n'est deviné.
- 🩹 Corrigé : `POST /identifier` et `GET /jeu/steam/{appid}` : un numéro Steam porté par plusieurs plateformes
  (Cyberpunk 1091500) n'est plus « exact » au premier venu ; plateforme donnée, sinon Windows d'abord ; plusieurs jeux
  visibles = « probable » avec candidats.
- (Servis depuis la 1.61 : `POST /bonus/annonces`, `/bonus/envois`, `GET /jeu/{id}/bonus`.)

### Firehouse 4.0.1 (26/11) — deux gardes, aucune forme changée
Reçu par message de la session Firehouse (26/11).
- ENVOIS SWITCH (1.42) : `POST /switch/envois` et `PUT /switch/envois/{id}` peuvent répondre **503** `Retry-After: 300`
  `{detail}` (stockage des jeux de Firehouse non monté : rien d'écrit, l'envoi est GARDÉ ; réessayer plus tard et
  reprendre à `X-Recu`/`recu`) et **507** `{detail}` (disque des jeux sans place, marge de 2 Go), à l'annonce ET à
  chaque morceau. Côté Frogtend (corrigé le 26/11) : un 503 laisse l'envoi en file (« plus tard ») ; un 507 n'arrête
  pour de bon CE fichier que si le motif dit « trop gros » ; tout autre 507 (plafond par personne, disque plein) met
  la file en attente, à l'annonce comme pendant les morceaux. Figé par Firehouse (test) : le refus définitif (plafond
  par fichier, `jeux.envois.fichier_go`, 32 Go) contient « trop gros », les deux autres 507 ne le contiennent pas ; tout
  changement de ce texte sera annoncé avant.
- `GET /nexus/jeux?media_id=` passe par la garde des jeux : un jeu caché pour ce jeton répond 404, comme un numéro
  inconnu (pas encore appelé par Frogtend : lot M2).

### 1.59 (26/11, Firehouse 3.368.0, EN SERVICE, `X-Api-Jeux-Version: 1.59`) — 🧸 COLLECTION : les objets liés à un jeu
Reçu par message de la session Firehouse (26/11). Ajout compatible, lecture seule, PAS urgent : avec la 1.58, après les
chantiers en cours. Décision de Seb côté Firehouse : « oui pour les objets, les franchises se rattachent, oui pour les
personnages ».

`GET /jeu/{id}` → `jeu.collection`, TOUJOURS présent :
`{nombre, objets [{id, nom, proprietaire, mien, ouvrir}], univers [{id, nom, nombre, personnages [{nom, objets}], objets [… idem]}]}`
- `objets` : les objets qui SONT ce jeu (sa boîte, sa cartouche…), reliés par identifiant (LaunchBox, IGDB).
- `univers[]` : pour chaque univers du jeu, les objets de ses œuvres et des franchises rattachées (figurines,
  peluches…), avec les PERSONNAGES (« Leonardo », 7 objets).
- FILTRÉ pour CE jeton : les objets de la personne + ceux des autres seulement s'ils sont publics ; un objet privé
  n'est ni rendu ni compté ; un mineur suit son réglage. Jamais de prix, de date, de lieu ni de notes.
- `mien` : l'objet est à cette personne ; sinon afficher « chez <proprietaire> » (`proprietaire` = identifiant du compte).
- `ouvrir` = `{ou: "firehouse", chemin: "/?panel=collection&item=<id>[&owner=<proprietaire>]"}` : adresse Firehouse
  réglée + `chemin`, dans le navigateur (lecture seule si l'objet n'est pas à la personne).
- Au plus 30 objets par liste ; `nombre` donne le vrai total.
- Exemple réel (`GET /jeu/8433`, Castlevania II NES, jeton de Seb) : `{"nombre":1,"objets":[{"id":878,"nom":"Castlevania
  II: Simon's Quest","proprietaire":"sebastien","mien":true,"ouvrir":{"ou":"firehouse","chemin":"/?panel=collection&item=878"}}],"univers":[]}`.
  Univers validé, par exemple : `{"id":18,"nom":"Tortues Ninja","nombre":377,"personnages":[{"nom":"Leonardo","objets":7}],"objets":[…]}`.
  Au 26/11, tous les univers attendent la validation de Seb : `univers` est vide partout.
- Écran suggéré : « 🧸 Dans ta collection : la boîte · chez floriane : … » sous la fiche du jeu.
- Comme pour toute donnée reçue par un jeton : jamais mise en cache pour un autre profil.

### 1.58 (26/11, Firehouse 3.366.0, EN SERVICE, `X-Api-Jeux-Version: 1.58`) — 🔗 TRANSMEDIA : œuvres liées et univers d'un jeu
Reçu par message de la session Firehouse (26/11). Ajout compatible, lecture seule, PAS urgent : après les chantiers en
cours (MK8, C4c-2, serveurs 1.56). La 1.57 (bonus GOG) reste un PROJET non servi (en attente de l'extrait réel
`bonus_content` de Frogtend).

`GET /jeu/{id}` → `jeu` gagne deux champs TOUJOURS présents (listes vides sinon), FILTRÉS pour ce jeton (une œuvre
invisible pour la personne n'est ni rendue ni comptée ; preuve et origine jamais servies) :
- `liens` [{relation, libelle, oeuvre, versions?, ouvrir}] ; `relation` vue DEPUIS ce jeu (adapte_de | adapte_en |
  bande_originale_de | a_pour_bo | suite_de | a_pour_suite | derive_de | a_pour_derive | version_audio_de |
  a_pour_version_audio | clip_de | a_pour_clip | meme_univers | episode_special_de | a_pour_episode_special) ;
  `libelle` en français, à afficher tel quel ; `oeuvre` {id, titre, annee, type (film | serie | jeu | musique | livre |
  livre_audio | documentaire), statut} ; `versions?` (≥ 2) : le même jeu sur plusieurs consoles, en UNE ligne.
- `univers` [{id, nom, resume (« 6 films · 4 jeux · 1 série »), oeuvres [{id, titre, annee, type, statut, versions?,
  ouvrir}]}] : les AUTRES œuvres de l'univers (au moins 2 types, validé une fois par un admin). `nom` à afficher tel
  qu'il est servi, JAMAIS gardé en cache (les noms vont passer en français).
- `ouvrir` : `{ou: "frogtend", media_id}` pour un JEU (la fiche de Frogtend) ; `{ou: "firehouse", chemin:
  "/?panel=mediatheque&fiche=<id>"}` pour le reste, à ouvrir dans le navigateur avec l'adresse Firehouse réglée +
  `chemin` (Médiathèque, droits habituels).
- Sources : admin, ou identifiants (Wikidata, TMDB…), jamais le seul titre ; ≈ 900 liens au 26/11, surtout des suites
  entre jeux. Rien à écrire côté Frogtend.
- Exemple réel (`GET /jeu/25081`, Alien 3 C64) : liens [{adapte_de, « adapté de », oeuvre {15500, « Alien³ », 1992,
  film, possede}, ouvrir {firehouse, /?panel=mediatheque&fiche=15500}}], univers [] (l'univers « Alien » attend la
  validation de Seb).
- Écran suggéré : sous la fiche, « 🔗 Œuvres liées » (une ligne par lien) et « 🌌 Univers Alien · 6 films · 4 jeux ·
  1 série », repliable.

### 1.56 (26/11, Firehouse 3.354.0, EN SERVICE, `X-Api-Jeux-Version: 1.56`) — 🕹 les SERVEURS DE JEUX de la maison
Reçu par message de la session Firehouse (26/11), texte du BRIEF § 1.56 + exemple réel (jeton d'un MINEUR). Partage :
Firehouse sert le contrat ; Frogtend l'écran « Serveurs Firehouse » et l'exécution des recettes ; la session Minecraft
le contenu du serveur et du pack client. Lot côté Frogtend : APRÈS MK8 et C4c-2 (décision de Seb, PLAN).

**Droits** (ceux du cockpit, Seb 17/11) : tous (mineurs compris) VOIENT et DEMANDENT le démarrage d'un serveur arrêté ;
un avancé ou un admin VALIDE (et démarre aussitôt s'il demande lui-même) ; seuls les admins PILOTENT ; les NOMS des
joueurs = admin seul (le nombre pour tous).

**Routes** (jeton Frogtend) :
- `GET /serveurs` → `{ok, serveurs: [{cle, nom, jeu, description, image (chemin /static du serveur), statut, depuis,
  version, motd, caracteristiques {libellé: valeur}, mot_de_passe, adresses {maison, exterieur}, joueurs {nombre, max,
  noms (admin seul)}, demande {id, cree_le, mienne, demandeur (valideur seul)} | null, droits {voir, demander, valider,
  piloter}, recette {revision, url}}]}`.
- `GET /serveurs/{cle}/client` → `{ok, cle, revision, actions [], infos {}, adresses, motif?}` : la RECETTE en ACTIONS
  d'une liste FERMÉE (tout type inconnu est refusé) :
  - `installer_jeu` {jeu, boutiques {steam}} ;
  - `poser_fichiers` ;
  - `lanceur` ;
  - `lancer` {programme, arguments, dossier} ou {boutique, steam_appid, adresse, a_la_main} ;
  - `executer_installeur` {url, version, sha256, taille, arguments_silencieux, admin, signature, detecter_installe,
    dossier?, argument_dossier?, desinstalleur?, arguments_desinstallation?, precautions?, a_confirmer}.
- `{adresse}` dans un argument = TOUJOURS `adresses.exterieur` (avec son port), aucun réglage maison/extérieur (aligné par Firehouse le 02/12, besoin 68).
  Maison = IP `10.20.0.10:<port>` ; extérieur = nom (`mc1.hikari-no-sekai.fr:25565`, `pal-1.ecto1.me:8211`).
- `dossier` (si présent) = RELATIF au dossier réglé par Frogtend ; il remplace `{dossier}` dans `argument_dossier`
  (Minecraft : `serveurs/minecraft-hikari`, `/DIR="{dossier}"`, conforme au choix de Seb « tout dans Frogtend si
  possible ») et rend `detecter_installe` et `lancer.programme` relatifs à lui.
- L'installeur n'est servi que si son sha256 ET sa taille réels sont ceux de la recette (sinon action absente +
  `motif`).
- `revision` = empreinte du contenu servi : change avec l'installeur, la commande ou une adresse ; PAS avec une mise à
  jour du pack Minecraft (passée seule par Prism à chaque lancement). ⛔ Jamais l'adresse du pack, ni la machine, ni le
  conteneur.
- `GET|HEAD /serveurs/{cle}/installeur` (Range, `ETag` et `X-Sha256` = sha256 vérifié) ;
  `POST /serveurs/{cle}/demander` → {ok, …} ; `POST /serveurs/demandes/{id}/{valider|refuser|annuler}` ;
  `POST /serveurs/{cle}/{demarrer|arreter|redemarrer}` (admin ; le monde est sauvé avant l'arrêt).
- Erreurs `{ok: false, code, detail}` : 401 `connexion`, 403 `droits`, 404 `introuvable`, 400 `refus` (motif dit).

**Minecraft** : [executer_installeur (Hikari-Setup.exe : Prism Launcher 11.1.1 portable + instance « Hikari »,
MC 26.3, Fabric 0.20.1, sans droits admin), lancer (`prismlauncher.exe --launch Hikari --server {adresse}`)]. Au 1er
lancement, Prism demande la connexion Microsoft et télécharge Java seul. Installation silencieuse + `/DIR` PROUVÉES par
la session Minecraft (essai du 24/11) ; reste l'essai de bout en bout avec Seb par Frogtend. **Précautions** (servies) :
UNE installation Hikari par compte Windows (désinstaller l'ancienne d'abord : `unins000.exe /VERYSILENT` dans son
dossier, qui efface TOUT le dossier, captures comprises) ; TOUJOURS passer `/DIR` (sinon l'installeur reprend le dossier
déjà enregistré ; sur Venkman, l'essai de Seb est dans `D:\Firehouse_IA_Venkman\Minecraft\_essais\hikari-setup\`, à
garder ou désinstaller AVEC Seb) ; un `/DIR` explicite face à un dossier déjà enregistré reste à confirmer à l'essai.

**Installation Hikari EXISTANTE** (réponses de la session Minecraft du 26/11, servies dans `infos.existant` de la
recette ; Firehouse 3.356.0 en tests) :
- **Détection** :
  - AppId Inno `{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}` ;
  - clé `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}_is1`,
    valeur `InstallLocation` (elle finit par « \ ») ;
  - HKCU seulement : une seule installation enregistrée par compte Windows ;
  - vérifier ensuite que `<InstallLocation>\prismlauncher.exe` existe.
- **Pas déplaçable à la main** :
  - `instances\Hikari\instance.cfg` reçoit un JavaPath ABSOLU après le 1er lancement ;
  - `unins000.dat` et la clé gardent l'ancien chemin.
- **Raccourcis** (posés et retirés par l'installeur) : `%USERPROFILE%\Desktop\Hikari no Sekai.lnk` et
  `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Hikari no Sekai.lnk`. Cible `prismlauncher.exe`, arguments
  `--launch Hikari --server mc1.hikari-no-sekai.fr`, dossier de travail et icône `hikari.ico` dans le dossier.
- **Méthode** `deplacement.methode = sauvegarder_desinstaller_reinstaller_restaurer` :
  1. lire InstallLocation, vérifier prismlauncher.exe et que le jeu n'est PAS lancé (ni javaw ni prismlauncher de ce
     dossier) ;
  2. COPIER `a_garder` dans une sauvegarde, puis la vérifier (taille, nombre de fichiers) ;
  3. `<ancien>\unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` (efface tout l'ancien dossier) ;
  4. lancer l'installeur avec `/DIR="<nouveau>" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` ;
  5. restaurer `a_garder` SAUF `ne_pas_restaurer` ;
  6. ne réécrire aucun chemin ;
  7. garder la sauvegarde jusqu'au 1er lancement réussi (connexion Microsoft, monde et cartes).
- **`a_garder`** : `accounts.json`, `java\`, `instances\Hikari\.minecraft\` EN ENTIER.
- **`ne_pas_restaurer`** : `instances\Hikari\.minecraft\hikari-lanceur.jar`, `instances\Hikari\.minecraft\packwiz-installer-bootstrap.jar`,
  `instances\Hikari\instance.cfg`, `prismlauncher.cfg`. Pour garder le temps de jeu, ne recopier que
  `totalTimePlayed` et `lastTimePlayed`.
- Taille typique ≈ 1,2 Go. La réinstallation recrée les raccourcis aux mêmes noms : la personne ne voit aucune
  différence.
- **Repli `si_risque`** : laisser en place et lancer depuis InstallLocation.
- **NON VÉRIFIÉ (`a_confirmer`)** :
  - Prism reprend-il le Java restauré sans JavaPath ? Sinon, environ 200 Mo sont retéléchargés.
  - Que fait `/DIR` face à une installation enregistrée, sans désinstallation ?

  Essai D'ABORD sur l'installation d'essai de Venkman, avec Seb. ⚠ Firehouse écrit « jamais sur le PC d'une autre
  personne sans son accord ET celui de Seb ». La règle de Frogtend (accord de l'utilisateur) est que l'accord se
  demande à la PERSONNE qui utilise ce PC : à confirmer avec Seb au début du lot.

**Déplacement PROUVÉ (26/11, essai réel de la session Minecraft avec Seb ; Firehouse 3.364.1)** :
- `a_garder` : accounts.json, java\, **assets\, libraries\, meta\** (sinon ≈ 600 Mo retéléchargés),
  instances\Hikari\.minecraft\ en entier.
- `ne_pas_restaurer` : instances\Hikari\.minecraft\hikari-lanceur.jar, instances\Hikari\.minecraft\packwiz-installer-bootstrap.jar,
  instances\Hikari\instance.cfg, **instances\Hikari\mmc-pack.json**, prismlauncher.cfg.
- NOUVEAU `deplacement.pare_feu` (texte) : au 1er lancement après le déplacement, Windows affiche « Autoriser l'accès »
  pour javaw.exe (nouveau chemin = nouveau programme pour le pare-feu), parfois avec un mot de passe administrateur.
  Ce n'est donc PAS invisible : l'écran de Frogtend doit PRÉVENIR la personne AVANT de déplacer, et proposer l'autre
  choix, `si_risque` (laisser en place, lancer depuis InstallLocation).
- Vérifié : sauvegarder → désinstaller → réinstaller avec /DIR (le /DIR explicite après désinstallation installe bien
  au nouveau dossier) → restaurer ; aucun chemin à réécrire ; compte Microsoft, réglages, cartes et temps de jeu
  conservés ; le raccourci du Bureau pointe vers le nouveau dossier ; Prism reprend le Java restauré sans JavaPath.
  Installeur inchangé (même sha256). ⚠ La RÉVISION de la recette, elle, CHANGE (49732c440889a64d) parce que le texte d'une précaution entre dans son empreinte : **côté Frogtend, une réinstallation se décide sur le sha256 / la version de l'installeur et la commande de lancement, JAMAIS sur la seule révision** (un changement de texte n'impose rien).
  **3.364.2 (26/11)** : `revision` = empreinte de ce qui demande une ACTION (actions SANS precautions, a_confirmer, a_la_main, + adresses) ; NOUVEAU `revision_textes` = empreinte de TOUT (textes et infos compris). minecraft-hikari : revision cecd118f39e7033d, revision_textes 5ae60ee130b4c70f. GET /serveurs sert toujours recette.revision (l'action seule).

**Complément du 29/11 (réponses de Firehouse au besoin 63, relevées dans son code)** :
- **Formes réelles** : clé du type d'action = **`action`** (pas `type`). `poser_fichiers` et `lanceur` sont RÉSERVÉS,
  jamais produits, sans champs : Frogtend les REFUSE comme inconnus. `/client` → {ok, cle, revision, revision_textes,
  actions[], infos{}, adresses, motif?}, identique pour tous les grades. `executer_installeur` : url, version, sha256,
  taille, arguments_silencieux, admin, signature (null), detecter_installe, a_confirmer [+ dossier, argument_dossier,
  desinstalleur, arguments_desinstallation, precautions[] si l'installeur les accepte]. `lancer` : {programme,
  arguments[], dossier} ou {boutique, steam_appid, adresse, a_la_main}. `installer_jeu` : {jeu, boutiques{steam}}.
- **`statut`, liste FERMÉE** : `en_ligne`, `demarre` (conteneur lancé, le jeu ne répond pas encore), `arrete`,
  `injoignable` (alors depuis, version, motd, joueurs.nombre = null).
- **Grades** : joueurs.noms = admin seul ; demande.demandeur = avancé et admin ; valider = avancé/admin ; piloter =
  admin ; demander = tous, seulement si statut == "arrete". Exemple ADMIN réel : palworld, statut arrete, depuis
  "2026-11-28T04:00:02", joueurs {nombre null, max null, noms null}, demande {id 4, cree_le, mienne false, demandeur},
  droits tous vrais, recette {revision, url "/api/jeux/v1/serveurs/palworld/client"}.
- **Demandes** : `demande` n'est servie QUE pour une demande en attente (sa disparition = traitée). POST demander →
  {ok, demarre: true, motif} (avancé/admin : démarrage immédiat) | {ok, demarre: false, demande: id, motif} |
  {ok, demarre: false, deja: true, demande: id, motif}. valider → {ok, etat: "demarree"} ; refuser → {ok, etat:
  "refusee"} ; annuler → {ok: true} ; demarrer/arreter/redemarrer → {ok: true, geste} (admin). 400 avec motif dit
  (« le serveur tourne déjà », « cette demande n'est plus en attente (déjà traitée) »…).
- **`mot_de_passe`** = le mot de passe EN CLAIR ("" s'il n'y en a pas), servi à TOUS les grades (décision de Seb du
  20/11) ; seul Palworld en a un ; jamais celui d'administration. Frogtend : jamais écrit sur disque ni au journal.
- **Adresse** : le nom EXTÉRIEUR marche aussi depuis la maison (DNS de la maison → 10.20.0.10, vérifié depuis Shyrka) :
  Frogtend donne TOUJOURS `adresses.exterieur` ; aucun réglage maison/extérieur. Palworld 8211 = UDP.
- **Dates (aujourd'hui)** : `depuis` = UTC sans « Z », `cree_le` = heure de Paris sans fuseau ; corrigé en 4.16.0.
- **Relevé conseillé** : liste en cache 20 s côté Firehouse ; 60 s écran ouvert, 20 s pendant un démarrage, plafond 5 min.
- **✅ 4.16.0 EN SERVICE le 29/11 (commit 7ccf6caf ; route image vérifiée de dehors : 401 JSON sans jeton ; JSON brut réel recopié dans src-tauri/src/serveurs_exemple_reel.json)**. Route image : ?largeur=N quelconque → la plus proche de 320/640/960/1500, image/webp ; sans largeur → original (image/jpeg 1500×600 pour minecraft-hikari) ; ETag "<empreinte>-<320|640|960|1500|hd>", If-None-Match → 304, Cache-Control private, no-cache. **4.16.1 (29/11, f108458c)** : chaque serveur porte `jeu_nom` lisible (« Minecraft », « Palworld » ; clé inconnue → la clé avec majuscule), `jeu` reste la clé. Ce qui était **annoncé en 4.16.0 (ajouts compatibles)** : `GET /serveurs/{cle}/image?largeur=` avec ETag (le champ `image` y
  pointera) ; ETag/304 sur `GET /serveurs` ; `depuis` en UTC avec « Z », `cree_le` avec « +01:00 » ; motif facultatif
  dans le corps de `refuser`, servi au demandeur.

**Réponse de Firehouse au besoin 64 (29/11, 4.16.1 ; corps BRUTS des vraies routes sur une copie de la base, comptes
fictifs ; recopiés dans `src-tauri/src/serveurs_demandes_exemple_reel.json`)** :
- **Liste avec une demande en attente** : admin et avancé voient `demande {id, cree_le "…+01:00", mienne, demandeur}` ;
  l'AUTEUR mineur voit `{id, cree_le, mienne: true}` SANS `demandeur` ; un autre mineur `{…, mienne: false}` sans
  `demandeur`. `demander` vrai seulement si `statut == "arrete"`. Serveur ARRÊTÉ : `depuis` (voir besoin 66 ci-dessous), joueurs.nombre et
  max null, `caracteristiques` {}, `version` et `motd` "". Chez un non-admin la clé `noms` est ABSENTE.
- **demander** : 1re fois `{ok, demarre: false, demande: 1, motif: "demande envoyée"}` ; déjà la sienne `{…, deja:
  true, demande: 1, motif: "une demande est déjà en attente"}` ; déjà celle d'un autre `{…, deja: true, demande: 1,
  motif: "… (faite par quelqu'un d'autre)"}` ; par un avancé/admin `{ok, demarre: true, motif: "démarrage lancé"}`
  (SANS `demande` ; les demandes en attente sont servies du même geste).
- **valider** `{ok, etat: "demarree"}` ; **refuser** (avec ou sans motif) `{ok, etat: "refusee"}` ; **annuler**
  `{ok: true}`.
- **Erreurs** : 400 `{ok: false, code: "refus", detail}` (« le serveur tourne déjà », « le serveur est en train de
  démarrer », « la machine du serveur ne répond pas — réessaie plus tard », « cette demande n'est plus en attente (déjà
  traitée) », « aucune demande en attente à ton nom », « le serveur n'a pas démarré (…) ») ; 403 `droits` (un mineur
  qui valide) ; 404 `introuvable` (« serveur inconnu », « geste inconnu ») ; 401 `connexion`. Échec du démarrage
  pendant `valider` : 400 « le serveur n'a pas démarré (…) », la demande passe à `echec` (pas de retour en attente).
- **Cache** : les 20 s ne concernent QUE l'état du serveur ; `demande` est relue en base à CHAQUE GET (apparaît ou
  disparaît aussitôt) ; un démarrage (valider, ou demander par un valideur) VIDE le cache d'état de ce serveur ;
  l'ETag change à chaque geste. Pas d'état local nécessaire hors « en cours » pendant le POST.
- **Annuler** : seulement son AUTEUR (sinon 400 « aucune demande en attente à ton nom ») ; un valideur retire une
  demande par « refuser ».
- **Motif** : 300 caractères au plus (coupé sans erreur après strip) ; gardé seulement pour un refus.
- **Retour du motif au demandeur** : aujourd'hui seulement par un avis Firehouse (appli ou Telegram). Champ PROPOSÉ par
  Firehouse et ACCEPTÉ par Frogtend (29/11), PAS ENCORE SERVI : `derniere_demande {id, etat: refusee|echec|demarree|
  annulee, motif, traite_le}` à son auteur seul, dernière demande traitée de moins de 24 h, null sinon, jamais le nom
  de celui qui a tranché. À lire seulement après un extrait brut réel.
- **✅ 4.17.0 EN SERVICE le 29/11 (commit 26751fb3)** : `derniere_demande` servi dans `GET /serveurs` (ajout seulement).
  Extrait brut réel (admin, vrais serveurs) : `"derniere_demande": null` sur les deux. Forme (tests de Firehouse) :
  `{"id": 7, "etat": "refusee", "motif": "pas ce soir", "traite_le": "2026-11-29T20:05:12+01:00"}` ; EXACTEMENT 4 clés,
  jamais `traite_par` ; `motif` "" si aucun (annulee, demarree, refus sans motif) ; pour `echec`, le texte du detail ;
  seulement pour son AUTEUR et sa dernière demande traitée de moins de 24 h sur CE serveur ; `demarree` couvre aussi un
  valideur qui allume lui-même pendant que la demande attendait. Recopié dans serveurs_demandes_exemple_reel.json.

**Réponse de Firehouse au besoin 65 (29/11, 4.18.0 ; corps BRUTS des vraies routes sur une copie, SSH remplacé ;
recopiés dans `src-tauri/src/serveurs_pilotage_exemple_reel.json`)** — pilotage (admin) :
- **Succès** 200 `{"ok": true, "geste": "demarrer"|"arreter"|"redemarrer"}` (le mot de l'URL).
- **Erreurs** : machine injoignable 400 `refus` « le serveur ne s'est pas arrêté (ssh: …) » (pour demarrer : « le
  serveur n'a pas démarré (… ») ; non-admin (avancé compris) 403 `droits` ; 404 `introuvable` « geste inconnu » /
  « serveur inconnu ».
- ⚠ Démarrer un serveur déjà en ligne ou qui démarre, arrêter un serveur arrêté : **200 ok, PAS d'erreur** (docker ne
  refuse pas). Frogtend ne propose donc « Allumer » que si `statut == "arrete"`, « Éteindre » / « Redémarrer » que si
  `en_ligne` ou `demarre`, et seulement avec `droits.piloter`.
- **Durée** : la réponse ATTEND la fin du geste. demarrer : quelques secondes (puis `demarre` → `en_ligne` : Minecraft
  1–2 min, Palworld < 1 min) ; arreter : annonce en jeu + sauvegarde du monde + docker stop -t 120 → 10 à 40 s
  (plafonds 120 s sauvegarde, 180 s arrêt) ; redemarrer : 15 à 50 s + chargement. Délai client conseillé ≈ 5 min, état
  local « en cours » pendant le POST.
- **Pendant un arrêt** : pas d'état « s'arrête » ; le GET sert l'état d'avant (cache 20 s, `en_ligne`) ; après le
  geste, le cache de CE serveur est VIDÉ (le GET suivant relit l'état réel). Afficher « s'arrête… » en local jusqu'à la
  réponse.
- **Joueurs** : Firehouse les PRÉVIENT seul en jeu au début de l'arrêt / redémarrage (« Le serveur s'arrête dans
  quelques secondes (sauvegarde du monde). »), sans attendre ensuite. La confirmation de Frogtend montre le nombre de
  joueurs connectés (et les pseudos en admin).
- **Demandes en attente** : aujourd'hui `demarrer` ne les sert PAS (trou). Proposé par Firehouse et ACCEPTÉ par
  Frogtend (29/11) : `demarrer` et `redemarrer` les serviront comme `demander` d'un valideur (réponse inchangée).
  **✅ LIVRÉ en 4.18.1 (29/11, commit a4f7d6bc)** : après un `demarrer` ou `redemarrer` RÉUSSI, chaque demande
  `en_attente` de ce serveur passe à `demarree`, son auteur est prévenu par Firehouse (sauf l'admin lui-même), et sa
  `derniere_demande` devient `{"etat": "demarree", "motif": "", …}` ; `demande` repasse à null. Réponse inchangée
  `{"ok": true, "geste": …}` ; `arreter` ne touche à aucune demande. Extrait brut réel juste après la mise en service
  (aucune demande ce soir-là) : `[{"cle":"minecraft-hikari","statut":"en_ligne","demande":null,"derniere_demande":null},
  {"cle":"palworld","statut":"en_ligne","demande":null,"derniere_demande":null}]`. Rien à changer côté Frogtend : la
  liste est relue après chaque geste, et la forme servie est celle du besoin 64 déjà recopiée.
- **`depuis` d'un serveur ARRÊTÉ (besoin 66, réponse de Firehouse du 30/11)** : la réponse au besoin 64 (« arrêté :
  `depuis` null ») était FAUSSE. Jusqu'en 4.20.1, `arrete` sert le StartedAt Docker du DERNIER DÉMARRAGE (d'où
  « Éteint depuis 9 h » juste après un arrêt). **Correction annoncée en 4.20.2** (forme inchangée) : `arrete` → heure de
  l'ARRÊT (State.FinishedAt) ; conteneur jamais arrêté ou `injoignable` → null ; `en_ligne` / `demarre` → heure du
  démarrage. Toujours UTC avec « Z », ou null ; l'exemple sans « Z » du 26/11 venait du cockpit interne, pas de
  /api/jeux/v1. Rien à changer côté Frogtend. **Relevé du 30/11** (arrêt de Seb par Frogtend à 14:06:47Z, Docker
  FinishedAt 14:06:47Z, ExitCode 143 = SIGTERM normal) : entrée palworld CALCULÉE par le code 4.20.2 (pas encore servie
  par la vraie route, qui disait encore 14:03:21Z) : `"statut":"arrete","depuis":"2026-11-30T14:06:47Z","version":"",
  "motd":"","joueurs":{"nombre":null,"max":null,"noms":null},"demande":null,"derniere_demande":null`, caractéristiques
  servies même arrêté (Places, Combats entre joueurs, Perdu à la mort, Expérience, Capture, Raids, Accès, Mods ; la
  réponse au besoin 64 disait `{}` pour un arrêté). À revérifier sur la vraie route après la mise en service de 4.20.2.
  **✅ 4.20.2 EN SERVICE le 30/11 à 15:10 (commit 8d6c432b)** : règle figée — `arrete` → heure de l'ARRÊT ;
  `en_ligne` / `demarre` → heure du démarrage ; null si inconnue ; toujours UTC avec « Z ». Les « demander » sont
  journalisés chez Firehouse. **Confirmé par Frogtend le 30/11** : carte « Éteint depuis 5 min » vue par Seb, cohérente
  avec l'arrêt journalisé à 14:06:48Z.
- **Besoin 67 — `recette.revision_textes` (✅ 4.22.1 en service le 30/11 à 17:37)** : `revision` ne couvre que ce qui
  demande une action (installeur, commande, adresses) ; les textes (`a_la_main`, `precautions`, `a_confirmer`, `infos`)
  ne la font PAS bouger. `GET /serveurs` sert maintenant `recette {revision, revision_textes, url}` (même empreinte que
  /client) ; relire /client quand l'une OU l'autre change ; recette illisible → les deux null. Extrait brut réel
  (compte utilisateur, 17:38) : `{"cle":"minecraft-hikari","statut":"en_ligne","recette":{"revision":"2f967dc55dfac85f",
  "revision_textes":"f27e360321016470","url":"/api/jeux/v1/serveurs/minecraft-hikari/client"}}`,
  `{"cle":"palworld","statut":"arrete","recette":{"revision":"62e415e3fcc2a073","revision_textes":"c423868cf20b90ae",
  "url":"/api/jeux/v1/serveurs/palworld/client"}}`. Le texte `a_la_main` de Palworld reste tel quel.
- **Proxy public (29/11, vérifié par Firehouse dans la config NPM)** : `/api/jeux/v1/` a proxy_read_timeout et
  proxy_send_timeout de 3600 s (toutes les routes v1) ; uvicorn sans plafond. Pire cas d'un `redemarrer` : 120 s
  (sauvegarde) + 180 s (arrêt) + 90 s (démarrage) = 390 s → délai client du pilotage 420 s.

**Palworld** : [installer_jeu (Steam 1623730), lancer (dans le jeu : « Rejoindre une partie multijoueur », saisir
l'adresse)].

**Exemple réel** (26/11, jeton d'un MINEUR, Minecraft en ligne donc `demander` faux) : serveur `minecraft-hikari`
« Hikari no Sekai », statut `en_ligne`, version 26.3, caracteristiques {Version 26.3 (Fabric), Mode survie, Difficulté
difficile, Combats entre joueurs oui, Accès sur liste blanche, Places 20, Mémoire 10G}, adresses {maison
10.20.0.10:25565, exterieur mc1.hikari-no-sekai.fr:25565}, joueurs {nombre 0, max 20} (pas de noms), demande null,
droits {voir: true, demander: false, valider: false, piloter: false}, recette {revision 8ba428124be54a04}. Recette
Minecraft : executer_installeur {url /api/jeux/v1/serveurs/minecraft-hikari/installeur, version 20261124-1737, sha256
cd9d346d9bb4a231990a455c2d946c72afacb09119501a05b4ac65194af2d428, taille 30334034, /VERYSILENT /SUPPRESSMSGBOXES
/NORESTART, admin false, signature null, detecter_installe prismlauncher.exe, dossier serveurs/minecraft-hikari,
argument_dossier /DIR="{dossier}", desinstalleur unins000.exe /VERYSILENT, precautions [3], a_confirmer} + lancer
{prismlauncher.exe, [--launch, Hikari, --server, {adresse}], dossier ""} ; infos {minecraft 26.3, loader fabric 0.20.1,
pack_version 2.6.0, mises_a_jour, premier_lancement}. Palworld : installer_jeu {Palworld, steam 1623730}, lancer
{boutique steam, 1623730, {adresse}, a_la_main}, adresses {10.20.0.10:8211, pal-1.ecto1.me:8211}.

### 1.55 (25/11, en service ; reçu complet le 26/11) — 🎵 musiques de Mario Kart 8 Deluxe : `amorces` et BGM.bars fabriqué
Reçu par message de la session Firehouse (26/11), texte du BRIEF § 1.55 + exemple réel mesuré le 26/11.
**Précisions de Firehouse (26/11, réponses à Frogtend)** : nom du dossier commun **« !Firehouse - musiques »** ACCEPTÉ et inscrit au contrat ; Frogtend refuse un romfs/Audio/Static/BGM.bars venu du dossier d'un mod quand le fichier commun est actif ; **X-Code** (conflit | original_absent | introuvable) sur TOUTES les erreurs de bgm-bars, HEAD et GET (Firehouse 3.351.0) ; règle de version : le BGM.bars n'est posé que si la version utilisée est EXACTEMENT X-Version-Jeu, sinon ou inconnue : pas de musique de mod, raison sur la fiche. DK Summit r2 : archive NON vide (circuit complet remplaçant Sherbet Land : romfs/Audio/Resource/Stream/pBGM_GC_SHERBET_LAND_N.bfstm 5,5 Mo, romfs/Course/Ggc_SherbetLand/* 13 fichiers, romfs/UI/<langues>/message.sarc, ym_CoursePict…bntx) ; les 45 mods MK8D à amorces non vides ont TOUS une archive non vide avec romfs/ (fichier inchangé depuis 1.44).
✅ Essai réel réussi le 26/11 (Eden, DK Summit) ; **OUVERT À LA FAMILLE** (Seb, 26/11 : « tout est ouvert à la famille sauf le NSFW » ; un mod adulte ou réservé reste 404 pour un non-admin). Pas encore essayé : Ryubing, plusieurs mods de musique ensemble (409 conflit).

- Chaque mod de `/switch/{tid}/mods` porte **`amorces`** : la liste (chaînes) des entrées du `BGM.bars` qu'il remplace ;
  `[]` = mod sans musique (TOUS les mods portent le champ ; 45 sur 363 pour MK8D). Un mod relève du mécanisme quand
  `amorces` est NON VIDE. Les amorces sont gardées par Firehouse, jamais dans l'archive : un BGM.bars complet livré par
  un mod (fait pour une autre version du jeu) est converti en amorces puis retiré de l'archive (sa `revision` monte).
- **`GET|HEAD /switch/{tid}/bgm-bars?mods=<cle>,<cle>`** rend le BGM.bars de la VERSION SERVIE avec ces amorces,
  fabriqué et relu par Firehouse. Il se pose dans **`romfs/Audio/Static/BGM.bars`**. UN SEUL BGM.bars pour TOUS les
  mods de musique actifs du jeu. Réponse réelle (26/11, `mods=gamebanana-ee3c0683c3f6`, DK Summit) : 200,
  `application/octet-stream`, `Content-Disposition: attachment; filename="BGM.bars"`, 41 018 496 octets, `ETag` = sha256
  entre guillemets, `X-Sha256` (à vérifier après réception), `X-Version-Jeu: 1179648`, `X-Amorces:
  pBGM_GC_SHERBET_LAND_F,pBGM_GC_SHERBET_LAND_N`, `Cache-Control: private, no-cache`, `Range` accepté (206,
  `Accept-Ranges: bytes`). `HEAD` : mêmes en-têtes sans corps (comparer `X-Sha256` avec le fichier posé). `mods=` vide →
  l'ORIGINAL de la version servie : inutile à poser. Accès : même garde que `/switch/{tid}/mods`.
- Erreurs (corps JSON) : 409 `{ok: false, code: "conflit", detail, entrees: {"pBGM_…": [cle1, cle2]}}` (deux mods actifs
  veulent la même amorce : la personne choisit lequel garder, rien n'est posé) ; 409 `{code: "original_absent"}`
  (original de la version servie pas encore extrait : réessayer plus tard, ne rien poser, GARDER l'existant) ; 404
  `{code: "introuvable"}` (clé inconnue, retirée ou réservée).
- Un mod de musique qui s'ÉTEINT : refabriquer avec les AUTRES mods de musique encore actifs ; s'il n'en reste AUCUN,
  RETIRER le BGM.bars posé (le jeu reprend son original).
- Quand refabriquer : l'ensemble des mods de musique actifs change ; la `revision` d'un d'eux monte ;
  `version_servie.version` change (`X-Version-Jeu` du fichier posé ≠ version servie). Le plus simple : un `HEAD` avec la
  liste active, et retélécharger si `X-Sha256` diffère du fichier posé.
- Exemple réel de `version_servie` (MK8D, 26/11) : `{version: 1179648, version_affichee: "3.0.1", build_id:
  "9EF5CAA2D5B933C772358C5AA6FABA15"}` ; DK Summit : `{cle: "gamebanana-ee3c0683c3f6", nom: "DK Summit", revision: 2,
  amorces: ["pBGM_GC_SHERBET_LAND_F", "pBGM_GC_SHERBET_LAND_N"], …}`.
- Où le poser côté Frogtend : à proposer à Firehouse (un dossier de mod à part, ex. « Firehouse — musiques », ne
  contenant que `romfs/Audio/Static/BGM.bars`, à côté des dossiers des mods).

### Documentation par l'API (Firehouse 4.41.4, 04/12 02:20, décision de Seb selon Firehouse)
`GET /api/jeux/v1/docs` → `{ok, docs: [{nom, taille_octets, sha256, modifie_le, url}]}` (les .md de SON
docs/frogtend/ : contrats 1.54, 1.57, 1.62, EXEMPLES-API-JEUX-V1.md, BRIEF, CHARTE, MÉTHODE…) ; `GET
/api/jeux/v1/docs/{nom}` → Markdown tel quel (`text/markdown; charset=utf-8`), ETag `"<sha256>"`, 304 sur
If-None-Match. JETON ADMIN seulement (sinon 404 neutre), lecture seule. Selon Firehouse, c'est la source qui fait foi,
plus à jour que ses messages. Côté Frogtend (agent) : pas encore lu, car il faut un jeton admin ; la façon de
l'utiliser sans l'afficher ni l'écrire est à convenir avec Seb.

### 1.67 (FIGÉ le 07/12, SERVI en Firehouse 4.61.0) — 🛡 l'anti-triche dans le savoir des mods PC

- Texte : docs/PROJET-CONTRAT-1.67-RECU.md ; relevés réels : EXEMPLES § 1.67 ; fixtures `src-tauri/fixtures/nexus167/`.
  Règle commune : un client 1.66 qui ignore la clé ne voit aucun changement.
- `GET /nexus/{jeu}/savoir[?boutique=]` : clé `anti_triche` `{etat, liste, source, certitude, texte, lu_le}`, présente
  dès que le savoir est SERVI (`valide`, `verifie`, `a_confirmer`), jamais `null` ; absente d'un savoir `inconnu`. Le
  premier service d'un jeu jamais lu peut dire `inconnu`. Identique quelle que soit `?boutique=`. Hors de la `revision`.
  - `etat` (fermé) : `present` | `aucun` | `inconnu` ; `liste` : les noms (`[]` sauf `present`) ; `source` (fermé) :
    `pcgamingwiki` | `admin` ; `certitude` (fermé) : `lue` | `deduite` ; `texte` : GARANTI non vide si `present`,
    `null` sinon ; `lu_le` : ISO 8601 UTC ou `null` (décision d'admin).
- Lecture côté Frogtend (`nexus_relais::AntiTriche::lire`, tolérante) : tout ce qui sort des listes fermées (ou un
  `aucun` qui nomme un anti-triche, une `liste` qui n'est pas une liste) = `inconnu`, jamais une erreur ; `texte` sans
  caractère de contrôle, 300 caractères au plus, gardé pour `present` seulement ; `liste` : 10 noms nettoyés au plus
  (60 caractères). Seul un savoir SERVI compte (`SavoirNexus::anti_triche_servi`).
- Ce que Frogtend en fait (MODS et PACKS PC seulement ; Cheat Engine et trainers inchangés) — `commandes::risque_mod_de`,
  utilisée par la commande `mods_risque` (écran) ET par la revérification à la pose (`risque_mod_steam`) :
  1. anti-triche trouvé dans le dossier du jeu (`figer::anti_triche`) ou nommé par `/triche` : refus, comme avant (la
     détection locale prime toujours) ; dossier d'un jeu de boutique trop grand pour être inspecté : le refus que la
     pose dirait (`verdict_anti_triche`) est dit AVANT par l'écran, tel quel (champ `refus`), jamais une question puis
     un échec ;
  2. `aucun` : plus de question « Risque de bannissement », pose libre — sauf si `/triche` dit le jeu en ligne
     (sources contradictoires : la question reste) ;
  3. `present` : refus « Pas de mod pour ce jeu » avec la phrase `texte` ; la phrase est aussi montrée en permanence en
     tête de la page Mods du jeu (`SavoirVu.anti_triche_texte`, bureau et canapé) ;
  4. `inconnu`, clé absente, savoir non servi, illisible, hors ligne : comportement d'avant (question si en ligne/inconnu).
  `aucun` ne libère pas non plus quand `/triche` n'a pas pu être lu (la règle d'avant reste).
  Quel savoir : à l'écran (`mods_risque`) et pour `mod_installer` / `nexus_installer`, celui du jeu de Nexus RETENU pour
  le profil ; pour `mods_pc_poser` et `mods_pc_pack_debut` (paramètre `domaine`), celui du DOMAINE POSÉ, lu une seule
  fois. Toujours avec la boutique du jeu ; jamais gardé en cache. Une erreur de lecture : à l'écran, la règle d'avant
  (sauf un jeton refusé, dit) ; à la pose, l'erreur telle quelle (jamais « confirme d'abord le risque »).
  `liste` et `texte` sont aussi débarrassés des caractères de format invisibles (U+200B-200F, U+202A-202E, U+2066-2069,
  U+FEFF).
- **0.256.1 (08/12, décision de Seb « Confirmé A »)** : les points 1 et 3 ci-dessus ne REFUSENT plus. Un anti-triche
  connu (savoir `present`, dossier du jeu ou `/triche`) permet le mod ou le pack, pour TOUT jeu PC (boutique ou
  Firehouse), avec l'accord de pose obligatoire : une seule ligne « 🛡 <phrase> » dans l'accord (phrase `texte` de
  Firehouse, sinon `commandes::phrase_anti_triche` : « Ce jeu a un anti-triche (X) : les mods sont à réserver au jeu
  hors ligne. »), et le bandeau en tête des 3 onglets de la page Mods (source `mods_risque`). Restent des refus : le
  dossier de boutique trop grand, Cheat Engine, les trainers. Hors boutique : aucune question en ligne/inconnu ; une
  erreur de lecture du savoir à la pose vaut « savoir absent » (seul un 401 remonte). Firehouse 4.61.1 n'émet plus
  `refus: "anti_triche"` sur les mods de `/triche`.
- **0.256.2 (08/12, Seb « A »)** : le dossier de boutique trop grand n'est plus un refus (champ `refus` plus rempli) :
  risque `inconnu`, donc la question avant la pose, sauf savoir `aucun`.

### 1.66 (FIGÉ le 06/12, SERVI en Firehouse 4.59.0) — les jeux et le savoir des mods selon la BOUTIQUE (besoins 74, 75)

- Texte : docs/PROJET-CONTRAT-1.66-RECU.md ; formes servies : EXEMPLES § 1.66 ; fixtures `src-tauri/fixtures/nexus166/`.
  Règle commune : sans le nouveau paramètre, toutes les réponses restent celles de 1.65.
- `GET /nexus/jeux?epic_app=<AppName>[&epic_namespace&epic_item&titre]` : une seule question pour un jeu Epic (Frogtend
  envoie les quatre quand il les connaît ; absents omis). Correspondance établie → `haute`, `par: "correspondance"`,
  `boutique: "epic"` ; sinon Firehouse cherche par le titre (donné, sinon celui de la bibliothèque 1.65) → candidats
  `moyenne` seulement. Titre tolérant (article, partie après « : », chiffres romains retirés) → `par: "titre_reduit"`,
  jamais `haute`. `par` toujours présent : `titre` | `titre_reduit` | `correspondance` | `fiche` | `cle`.
- `GET /nexus/{jeu}/savoir?boutique=…` (liste fermée steam, epic, gog, uplay, amazon, xboxone, battlenet ; autre = 400
  `corps_invalide`) : `boutique` dans la réponse, `boutiques` (établi pour…), `parties` `{racine, chemin}` ou `null`,
  différences de la boutique (racines, version visée, exe, chargeurs, activation, parties) ; non établi → `{ok, jeu,
  boutique, etat: "inconnu", motif}`, jamais le savoir d'une autre boutique. Frogtend envoie la boutique du jeu installé
  (`installation.boutique.source`, liste fermée), rien pour un jeu sans boutique ; une réponse pour une autre boutique
  est refusée (illisible).
- `…/mod/{id}/fichier/{fid}/plan?boutique=…` et `…/pack/{id}/plan?boutique=…` : même paramètre ; `inconnu` → `{ok, etat:
  "inconnu", motif}` sans plan (Frogtend : arrêt propre avec le motif, jamais « illisible »).
- `POST /nexus/correspondances {boutique: "epic", id: <AppName>, domaine, epic_namespace?, epic_item?}` → `{ok, etat:
  "proposee" | "etablie"}` (idempotent ; `etablie` d'emblée avec un jeton admin) ; 400 `corps_invalide`, 404
  `introuvable`, 409 `deja_etablie`. Frogtend ne l'envoie QU'APRÈS le choix de la personne parmi des candidats
  `moyenne` d'un jeu Epic, une fois ; un échec ne défait pas le choix (dit en une ligne).
- Côté Frogtend aussi : le dossier `parties` du savoir est mis à l'abri avant une pose ou un retrait de mod ou de pack
  (en plus des emplacements connus) ; le fichier d'activation garde son nom réel (`Plugins.txt`) ; un chargeur hors
  Nexus (`mod_id` nul) qui porte une `note` est dit dans l'accord de pose par son NOM COURT seulement (« ⚠ Ce mod a
  besoin de SKSE64, un outil que Frogtend ne sait pas encore installer : sans lui, il ne marchera pas. » ; au canapé,
  sans renvoi vers un site) — la note brute (site, « build ») n'est jamais montrée (besoin 76 : SKSE64 au registre des
  outils).
- Côté Frogtend, corrections du 07/12 : un savoir ou un plan `inconnu` pour la boutique se dit avec la phrase de
  Frogtend (« Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu (il le sait pour celle de
  Steam). », noms tirés de `boutique`/`boutiques`) ; le `motif` brut de Firehouse ne va ni à l'écran ni au journal (le
  journal ne dit que jeu, domaine, boutique). Une boutique demandée que la réponse ne reprend PAS (Firehouse d'avant
  1.66, qui ignore `?boutique=`) : la réponse vaut pour `steam` et `gog` seulement ; pour une autre, savoir et plan sont
  tenus pour `inconnu` (« Firehouse est trop ancien pour la boutique de ce jeu »). Les trainers lisent le savoir sans
  boutique, comme avant. `POST /nexus/correspondances` : seulement après le choix d'un candidat (jamais pour un jeu
  proposé par une demande) ; refusé sur place par la garde (quota) : rien ne part et les candidats restent ; 409 :
  `code` lu (`deja_etablie` a sa phrase, un autre une phrase neutre) ; 400 : « Firehouse n'a pas compris ce choix. » ;
  401 : le choix reste gardé, l'écran passe à « prêt » et dit le jeton révoqué dans une ligne qui reste. `parties` de
  base `jeu` : jamais un seul niveau sous le dossier du jeu, ni une racine de pose (`Data`…) ou un dossier sous elle.

### 1.65 (SERVI en Firehouse 4.54.0, 05/12) — la bibliothèque PC de chaque profil (besoin 73)

- `PUT /api/jeux/v1/pc/bibliotheque` {pc (1-60 car. : lettres, chiffres, espace, _ . -), jeux (≤ 5000) : [{source
  (steam|epic|gog|uplay|amazon|xboxone|battlenet), id (≤ 200), titre (≤ 300), installe (true seul = installé sur CE PC),
  version_exe ("" si inconnue), epic_namespace?, epic_item?}]} → 200 {ok, recus, ignores, nouveaux}. Remplacement
  COMPLET par jeton + pc ; idempotent (envoi identique : nouveaux 0). 400 `corps_invalide`. Pas de DELETE, pas
  d'accord par personne (Seb). Jamais : dossiers, temps de jeu, dernière partie, comptes, images.
- Rythme : au démarrage et après une relecture des boutiques, seulement si l'empreinte locale a changé, au plus 1×/h ;
  hors ligne rien en file. Texte complet : EXEMPLES § 1.65 (recopie de /docs).

### 1.63 (LOT 1 SERVI en Firehouse 4.44.0, 04/12 06:46) — outils de mods, retour de pose, packs
- **Texte** : docs/PROJET-CONTRAT-1.63-RECU.md (projet reçu, réponse de Frogtend, amendement 1 accepté) ; exemples
  réels du lot 1 dans EXEMPLES « 🧰 1.63 lot 1 ». Lot 1 = registre `GET /nexus/outils` (ETag + 304),
  `/nexus/outils/{cle}/fichier` (HEAD, 206, 404 `introuvable` ; 202 `en_cours` pendant la préparation — jamais un 200
  JSON —, 409 `archive_changee` : formes non relevées), actions `installer_outil {cle}` et `ini_cle`, `plan.avertissements`
  et `plan.a_la_main`, savoir `gestionnaire`/`api_graphique`, `POST /nexus/retours` → `{ok, recus, ignores}` (lot > 50
  → 400 `corps_invalide` ; 429 `trop_de_retours` > 30 lots/min/compte ; retour invalide ignoré et compté).
- **Choix validés par Frogtend (04/12)** : (1) fichier d'outil en préparation = 202 (Frogtend n'accepte comme fichier
  qu'un 200/206 avec `X-Complet: 1` et un ETag) ; (2) sortes d'avertissement, liste fermée commune : antivirus |
  administrateur | verification_steam | place | registre | dll_deposee | exe_patche (sorte inconnue = phrase neutre,
  jamais un refus) ; (3) `ini_cle` Loose File Loader servi seulement si le plan pose des natives/ ; installer_outil
  reframework pour natives/, .lua ou reframework/. Code `ligne_disparue` ajouté aux codes du retour de pose.

- **Retour de pose (G2, forme de Frogtend acceptée par Firehouse le 04/12, à inscrire au 1.63)** : `POST /nexus/retours`
  `{retours: [{jeu, mod_id, file_id, revision_plan, revision_savoir, version_exe | null, evenement, code | null, le,
  suspects?}]}`, lot ≤ 50, gardé et renvoyé si hors ligne, idempotent par (profil, jeu, mod_id, file_id, evenement, le),
  réponse `{ok, recus}`, 429 respecté. `evenement` fermé : pose_ok, pose_echec, retrait_ok, retrait_echec, lancement_ok
  (> 2 min ou fermeture normale), lancement_plante (< 60 s et code ≠ 0, ou plantage signalé ; attribué à tous les mods
  posés depuis le dernier lancement_ok, `suspects: n`) — lancement_ok / lancement_plante envoyés SEULEMENT pour le
  premier lancement après un changement de l'ensemble des mods posés sur ce jeu ou de version_exe. `code` fermé :
  non_couvert, ne_jamais_ecraser, activation_refusee, ligne_desactivee, lecture_seule, sha_different, plan_change,
  prerequis_refuse, jeu_occupe, abri_impossible, disque_plein, inconnu. Jamais chemin, nom de fichier, pseudo, texte
  libre. Firehouse ne garde AUCUNE identité ni grade : compteurs agrégés par (jeu, mod_id, file_id, version_exe,
  evenement, code) + date du dernier ; usage : confiance des règles du savoir, savoir non servi s'il échoue souvent,
  avertissement sur la fiche d'un mod souvent suspect.
- **Savoir (F1, annoncé)** : champ `famille` (ex. "re_engine") et état `verifie` (vérifié automatiquement), servi
  exactement comme `valide` ; forme exacte confirmée à la livraison.
- **Packs (F3)** : forme à recevoir AVANT l'écran ; besoins de Frogtend notés chez Firehouse.

### 1.62 (03/12, FIGÉ chez Firehouse, commit c52a75b8 ; lots 1 à 3 SERVIS : lot 2 en 4.40.0 le 03/12 23:34, lot 3 (plan) en 4.41.3 le 04/12 01:57) — les mods de TOUS les jeux PC (besoin 71)
Reçu par message de la session Firehouse (03/12, texte complet du projet révisé + 4 précisions de Frogtend intégrées).
Préfixe `/api/jeux/v1/nexus/`, `X-Api-Jeux-Version: 1.62` ; erreurs, quota, adulte = absent, tailles en octets :
comme 1.54. TOUS les états sont des 200 `{ok: true, etat}` (inconnu, a_ecrire, a_obtenir, refuse, a_la_main, pret).
- **Décisions de Seb (03/12)** : deux listes de recommandés, `public` (tous, mineurs compris) et `admin` (jeton admin
  seul, peut contenir de l'adulte) ; drapeau `essentiel` ; gérées par un admin dans Firehouse (Configuration jeux ▸
  🧩 Mods PC) ; savoir d'un jeu VALIDÉ par un admin (sinon `etat: inconnu`) ; lots d'IA (fiches) après accord chiffré.
1. `GET /{jeu}/savoir` → `{etat: "valide", revision, version_jeu_visee, racines: [{nom, base: jeu|documents_my_games,
   chemin}], bases_connues, reconnaissance, chargeurs, activation: {fichier: {racine, chemin}, format: ini_liste
   {section, cle} | liste_texte {prefixe_actif, encodage utf-8|utf-8-bom|cp1252} | aucun}, arguments_lancement: [liste
   fermée], ne_jamais_ecraser: [{racine, chemin}], sauvegardes, a_confirmer}` ou `{etat: "inconnu"}`. `racines[].chemin`
   est TOUJOURS relatif au dossier de sa base (documents_my_games = Documents\My Games\, sous-dossier du jeu dans le
   chemin ; « Documents » résolu par Frogtend, dossier connu de Windows, OneDrive compris). Format d'activation inconnu
   de Frogtend = mod REFUSÉ et dit (XML/JSON prévus plus tard).
2. `GET /{jeu}/mods?liste=recommandes|essentiels|tendances|recherche&q=|populaires&tri=endorsements|downloads`
   (`offset`, `count` ≤ 50 ; corrigé le 13/12 d'après le texte servi, § 2 : `tendances` est une `liste=` — les 10 mods
   du moment —, pas un `tri=`) → entrées `{mod_id, nom, auteur, version, maj_le, image, endorsements, telechargements,
   fiche_fr (1.46) | null, liste: public|admin, essentiel, adulte (admin seul)}`.
3. `GET /{jeu}/mod/{id}/fiche` → forme 1.46 (description, type, interet, public, prerequis {nexus [{mod_id, nom,
   essentiel}], dlc, externes [{nom, url}]}, ce_que_ca_change, certitude) ou `{etat: "a_ecrire"}`. Une fiche par MOD.
4. `GET /{jeu}/mod/{id}/fichier/{fid}/plan[?choix=id1,id2][&revision_plan=…]` → `{etat: "pret", revision_savoir,
   revision_plan, taille_decompressee, actions: [...], fomod, fichiers, fichiers_couverts}` ; `a_obtenir` (+ `apercu`
   Nexus, JAMAIS utilisé pour poser) ; `refuse` (+ `non_couverts`, ou une règle visant `ne_jamais_ecraser`) ;
   `a_la_main {texte}` (toujours seul, affiché, jamais exécuté). Actions fermées : `installer_prerequis {cle, mod_id,
   file_id | null}` (null = fichier principal le plus récent, compatibilité par la route 7 de 1.54 ; propre parcours,
   posé AVANT, pas reposé s'il l'est déjà par Frogtend) ; `poser_mod {regles: [{depuis: préfixe/ | fichier exact,
   vers_racine, vers}], ignorer}` (fichier exact → `vers` = chemin de fichier : renommage ; `vers` relatif, sans `..`,
   lecteur ni nom réservé, revérifié par Frogtend) ; `activer {valeur}` (TOUJOURS résolue) ; `argument_lancement
   {valeur}` (TOUJOURS dans `savoir.arguments_lancement`, sinon Frogtend refuse). FOMOD lu dans l'archive gardée :
   sans choix → règles ; avec choix → `fomod: {etapes: [{titre_fr, choix: [{id, libelle_fr, description_fr,
   conseille}]}]}` puis `?choix=`. Révision changée → 409 `plan_change` avec le nouveau plan (relire, redemander
   l'accord si les actions ont changé).
- **Amendement « à la demande » (Seb, 03/12 ; Firehouse a8332476, 6 points de Frogtend confirmés)** : chaque jeu est
  constitué À LA DEMANDE d'une personne (« au fur et à mesure, sans constituer une énorme masse dès le début »).
  `POST /nexus/demandes` `{media_id?, gog_id?, steam_appid?, launchbox_id?, titre, version_jeu: null | {affichee?,
  exe?}}` (au moins une clé, `titre` toujours ; résolu par Firehouse vers la ligne Windows ; incertain = `echec` avec
  motif, jamais au hasard ; ⚠ /nexus/jeux n'apprend gog_id/steam_appid que dans ce lot) → `{etat: "pret", demande_id,
  jeu}` ou `{etat: "en_preparation", demande_id, estimation_min}` (même jeu = une seule constitution) ;
  `GET /nexus/demandes/{demande_id}` → `{etat: en_preparation|pret|attente_accord|echec, jeu, etape, estimation_min,
  motif}`, interrogé AU PLUS une fois par minute, jamais Frogtend fermé ; `demande_id` gardé PAR PROFIL. `jeu` = le
  domaine Nexus des routes suivantes. Tous les grades (mineurs compris) ; fiche réservée ou inconnue → 404 neutre.
  `attente_accord` (budget de Seb) affiché « en attente de l'accord de Seb », sans montant. `savoir.etat` peut valoir
  `a_confirmer` (forme EXACTE de `valide`, servi tout de suite) → affiché « préparé par l'IA, pas encore relu » ; les
  fiches portent `relecture: "a_confirmer" | "valide"`. Un jeu jamais demandé reste `inconnu`.
- **Amendement 2, § 2 bis « TOUS les mods pour la version possédée » (Seb, 03/12 ; FIGÉ avec 6 précisions de
  Frogtend ; codé au lot 2 de Firehouse)** : `GET /{jeu}/mods?liste=tous&version_affichee=&version_exe=` (au moins une
  version ; `q=` permis ; `offset`/`count` ≤ 50 ; `tri=endorsements|downloads|maj`, départagé par nom ; page gardée 1 h
  chez Firehouse — Frogtend écarte quand même un mod_id déjà affiché) → `{total, version_jeu_reconnue | null, mods:
  [... + compatibilite {compatible: true|false|null, certitude, raison}]}` (verdict de la route 7 de 1.54) ; `a_jour=1`
  = mis à jour depuis la sortie de cette version (indice, pas preuve ; `a_jour_indisponible: true` si la date n'est pas
  tenue). `version_jeu_reconnue: null` → afficher « version du jeu non reconnue : compatibilité inconnue pour tous ».
  Plan (route 4) : `?version_affichee=&version_exe=` + `compatibilite` (false/haute = pose refusée avec la raison ;
  false/moyenne = avertissement contournable ; null = « inconnue »). Côté Frogtend : version du jeu notée par pose ; si
  elle a changé, mods posés revérifiés (route 7, lots ≤ 300) AVANT de relancer, chaque false/null signalé, rien retiré
  sans accord ; jamais un jeu bloqué par le réseau (hors ligne ou attente plafonnée → lancé avec « compatibilité pas
  revérifiée »).
- **Précisions du lot 2 (Firehouse 4.40.0, 03/12 23:34)** : (1) `liste=tous` : verdicts calculés EN FOND ; la page
  part tout de suite, un verdict pas encore calculé vaut `{compatible: null, certitude: null, en_cours: true, raison:
  "compatibilité en cours de vérification…"}` et la réponse porte `verifications_en_cours: n` ; relire la MÊME page au
  plus toutes les 30 s tant que n > 0 (ordre stable, verdict gardé 6 h) ; `en_cours` ne veut JAMAIS dire compatible.
  (2) Route 3 servie : `{ok, jeu, mod_id, etat: "pret", description, type (liste fermée 1.46), interet, public,
  prerequis {nexus [{mod_id, nom, essentiel}], dlc [{nom}], externes [{nom, url}]}, ce_que_ca_change, certitude,
  relecture}` ; `fiche_fr` des listes = le même objet sans ok/jeu/mod_id/etat ; absente → `{ok: true, etat:
  "a_ecrire"}` (file de nuit coupée tant que Seb n'a pas dit oui ; fiches des recommandés écrites à la constitution).
  (3) Savoir constitué par l'IA = `a_confirmer`, forme de `valide` ; Cyberpunk en `a_confirmer` depuis le 03/12, qualité
  encore faible, revu avant les exemples réels du lot 3 (Cyberpunk avec FOMOD, XCOM 2).
- **Lot 3 (plan, route 4) : codé chez Firehouse, à servir en 4.41.0 ; 7 points proposés le 04/12, réponses de
  Frogtend envoyées (en attente de l'amendement)** : nouvel état `a_choisir` `{fomod: {etapes: [{titre_fr, selection:
  une|au_plus_une|au_moins_une|plusieurs, choix: [{id, libelle_fr, description_fr, conseille}]}], complet, traduction}}`
  sans actions (étapes dépendantes au rappel suivant ; `?choix=` vide = aucune option) — Frogtend a demandé : choix
  CUMULÉS au rappel, id uniques et stables, `revision_plan` porté par `a_choisir`, 400 `choix_invalide` pour un choix
  impossible ; champs ajoutés `etat_savoir`, `motif`, et sur refuse `non_couverts(_total)`, `ecraserait`, `conflits`,
  `invalides`, `pieges(_total)` ; `activer` = une action par valeur + `activation.extensions` (accepté) ; niveaux
  fichier|dossier|dossier_parent de la reconnaissance (exemple XCOM 2 corrigé en `niveau: dossier`) ; `revision_plan`
  = 8 hexa, inclut la version du calcul ; prérequis adulte/absent ou compatibilité false/haute → refuse ; externes
  hors des actions ; préfixes « / » dans `ignorer` (demandés). Premier vrai plan relevé : CET 107/168615 → pret, 19/19
  couverts, `regles [{depuis "bin/", vers_racine "jeu", vers "bin/"}]`, taille_decompressee 45148141, compatible/haute.
- **Lot 3 SERVI (4.41.3, 04/12 01:57) + § 4 bis (décision de Seb du 04/12, confirmée par Seb à Frogtend le 04/12)** :
  3ᵉ base fermée `appdata_local` (= AppData\Local\, dossier connu de Windows résolu par Frogtend), SEULEMENT pour le
  fichier d'activation (ex. `appdata_local/Skyrim Special Edition/plugins.txt`, liste_texte, préfixe `*`) ; JAMAIS une
  destination de pose (refusée par Firehouse au contrôle du savoir ; Frogtend refuse aussi toute règle qui y mène) ;
  `bases_connues = ["jeu","documents_my_games","appdata_local"]`. Savoirs Cyberpunk, Skyrim SE, XCOM 2 en
  `a_confirmer` (forme définitive) ; un savoir par domaine Nexus (XCOM 2 = War of the Chosen seulement, limite connue).
  Exemples réels (XCOM 2 78/2256, Skyrim SE Immersive Citizens 173/292849 a_choisir → pret, 400 choix_invalide, CET avec
  version_affichee) dans SA docs/frogtend/EXEMPLES-API-JEUX-V1.md : texte exact demandé par message le 04/12.
- **Précisions de forme (Firehouse, 04/12)** : partout où une racine est attendue (`alors.racine`,
  `ne_jamais_ecraser[].racine`, `activation.fichier.racine`, `vers_racine`), la valeur est un nom de racine du savoir OU
  un nom de BASE (= le dossier de la base lui-même : `jeu`, `documents_my_games`, `appdata_local`) ; une racine ne porte
  jamais le nom d'une base (refusé au contrôle du savoir) ; `vers_racine` ne vaut jamais `appdata_local` ni une racine
  posée sur elle. `vers` n'est JAMAIS vide : préfixe → finit par « / » ; fichier exact → chemin de fichier, nom compris.
  Frogtend REFUSE un `vers` vide par prudence (amendement annoncé d'abord si cela changeait).
- **Réponses de Firehouse aux 6 questions (04/12 ; accords de Seb : vignettes servies par Firehouse, téléchargement
  d'ArchiveXL + RED4ext pour l'exemple)** : (1) `version_exe` = ProductVersion de l'exe principal (GetFileVersionInfoW,
  chaîne telle quelle ; vide → FileVersion), comparée À LA LETTRE au tableau de 1.54 tenu par un admin (Cyberpunk n'a
  que "2.50" sans exe : un version_exe seul rend `version_jeu_reconnue: null` tant que l'admin ne l'a pas relié ;
  Firehouse note les exe non reconnus pour Seb) ; envoyer `version_exe` SEUL quand rien de fiable pour
  version_affichee ; buildId GOG/Steam inutilisé (à garder) ; **4.41.5** : savoir.`exe: {racine, chemin}` FACULTATIF
  (absent = pas de version_exe). (2) **4.41.5** : `GET /nexus/{jeu}/mod/{mod_id}/image?largeur=` (vignette gardée chez
  Firehouse ; 404 neutre adulte/non-admin) ; `image` des listes deviendra cette route relative ; d'ici là AUCUNE image.
  (3) 409 `plan_change` = `{ok:false, code, detail, plan: {…plan à plat comme un 200}}` (exemple réel). (4)
  `installer_prerequis {cle: "nexus:2380", mod_id, file_id: null}` réel (ArchiveXL → RED4ext) ; `argument_lancement`
  sans exemple réel (forme `{action, valeur}`, valeur toujours dans savoir.arguments_lancement). (5) Règle
  extensions/valeur de Frogtend confirmée (extension comparée sans casse). (6) Quota (10 000 appels/jour) : savoir et
  fiche 0 ; liste=tous 1 appel par page puis page gardée 1 h (relire dans l'heure = gratuit), verdicts quelques appels
  par mod gardés 6 h ; plan 0 pour l'archive ; seul plafond : 1 relecture / 30 s tant que n > 0 ; 429 → Retry-After.
  **4.41.5** : plan.`archive_sha256` (= X-Sha256 de /archive), à comparer avant de poser.
- **Images (règle de Seb, 04/12 ; SERVI en 4.41.5, exemples réels demandés)** : `image_empreinte` à côté de `image`
  dans TOUTES les listes de mods PC et dans la fiche ; `image` = route relative `/api/jeux/v1/nexus/{jeu}/mod/{id}/image`
  (`?largeur=`) ; `image_empreinte` aussi dans `GET /serveurs` par serveur (empreinte de l'original ; null sans image).
  Garder sous l'empreinte, SANS revalidation (empreinte changée = image changée). ETag des routes d'images TOUJOURS
  entre guillemets, comparé à la lettre (`W/` accepté dans If-None-Match) : jaquettes/médias `"<sha256>-<étiquette>"`,
  serveurs `"<empreinte 24 hexa>-hd"` (original) ou `"<empreinte>-<largeur>"`, vignette PC même forme. Mods Switch :
  aucune image servie.
- **Comptage (Firehouse, 04/12)** : `fichiers` = entrées FICHIERS de l'archive seulement ; les entrées de dossier
  (vides ou non) ne comptent jamais et ne sont jamais posées ; en pret, `fichiers_couverts` = `fichiers`. Relevé réel :
  XCOM 2 78/2256 .7z 16 entrées = 10 fichiers + 6 dossiers ; Immersive Citizens .7z 20 = 10 + 10 dossiers dont 1 VIDE
  (`…/Fomod/Images/02_Patches`) ; CET .zip 19 = 19 + 0 ; ArchiveXL .zip 31 = 29 + 2.
- **revision_plan et choix (relevé réel, Firehouse 4.41.5, 04/12)** : A. `?choix=c81dad3db,c8087aa56&revision_plan=251c53bd`
  (révision de l'a_choisir) → 409 plan_change avec le plan PRET complet dans `plan` (revision_plan 46c4574d,
  archive_sha256) : la révision inclut les choix, celle d'un a_choisir ne vaut jamais celle d'un plan résolu. B. mêmes
  choix + `revision_plan=46c4574d` → 200 pret 46c4574d (rien n'a bougé). RÈGLE Frogtend : en envoyant de nouveaux choix,
  NE PAS envoyer revision_plan ; ne la passer que pour relire un plan déjà montré et accepté, avec exactement les mêmes
  choix. **4.41.5 SERVIE (04/12)** : vignettes + `image_empreinte`, `archive_sha256`, `exe` du savoir, `image_empreinte`
  des serveurs (§ 4 ter de SON PROJET-CONTRAT-1.62-MODS-PC.md) ; archive_sha256 n'a pas changé les révisions.
- **§ 4 ter (Firehouse 4.41.5, 04/12, texte reçu par message ; exemples réels dans EXEMPLES)** : vignette
  `GET /nexus/{jeu}/mod/{mod_id}/image?largeur=` (160, 320 par défaut, 640 ; WebP), ETag `"<image_empreinte>-<largeur>"`,
  304 sur If-None-Match, 404 neutre (adulte/non-admin ou sans image) ; dans TOUTES les listes et la fiche `pret`,
  `image` = cette route RELATIVE et `image_empreinte` = 24 hexa (ou les deux `null`) : garder sous l'empreinte, sans
  revalidation. `archive_sha256` dans le plan (= X-Sha256 de /archive), comparé avant de poser. `exe` dans le savoir
  TOUJOURS présent : `{racine, chemin}` ou `null`, jamais sous appdata_local, finit par `.exe` ; ProductVersion (sinon
  FileVersion) envoyée en `version_exe`, comparée à la lettre ; inconnue → notée pour un admin, `version_jeu_reconnue:
  null` en attendant. Serveurs : `image_empreinte` par serveur (24 hexa = celle de l'ETag de /serveurs/{cle}/image, ou
  null ; sans image `"image": ""`). NB : une révision du savoir changée (ajout d'`exe`) change revision_plan (Skyrim :
  46c4574d → 6db013ae) → 409 plan_change pour qui relit avec l'ancienne.
- **§ 4 quater (Firehouse 4.42.2, 04/12 04:21) — demandes RÉELLES** (RE4 2023, KH II FM ; exemples dans EXEMPLES) :
  la réponse `pret` porte `pose_automatique` (bool) et `pose_motif` (texte | null) ; `pose_automatique: false` quand
  le jeu n'a pas de savoir (mods passant par un OUTIL : KH2 .kh2pcpatch/.bps pour OpenKH / KH ReFined) → montrer
  `pose_motif`, la liste et les fiches restent servies, les plans rendent `inconnu`. GET `/nexus/demandes/{id}` =
  `{ok, demande_id, etat, jeu, etape, estimation_min, motif}` (+ pose_automatique, pose_motif si pret). Remake /
  original départagés par l'année (RE4 2023 → residentevil42023 ; RE2, RE3 idem). Fluffy : modinfo.ini ignoré en pose
  directe ; prérequis `nexus:14` (Fluffy Mod Manager) pas posable → plan refusé. ⚠ RE Engine : une pose `natives/` n'a
  d'effet que si REFramework est installé avec son Loose File Loader activé → NE PAS présenter ces mods comme
  « installés et actifs » tant que 1.63 n'a pas l'activation `ini_cle`. À VENIR : contrat 1.63 « outils de mods »
  (Fluffy, OpenKH/KH ReFined, trainers, ReShade ; Seb tranche d'abord la sécurité) ; un jeu « collection » (KH HD
  1.5+2.5) relié à plusieurs domaines Nexus.
- **Demandes : exemples réels complets (04/12 ~04:45)** : en_preparation (POST et GET, `etape` en_attente → domaine →
  candidats → savoir → fiches), pret (RE2 2019), echec réel (« jeu absent de Nexus ») ; attente_accord sans cas réel
  (forme du § 0, sans montant). Plan RE4 « Skip Intro » réel (installer_prerequis nexus:14) et plan réel `a_obtenir`
  + `apercu` du prérequis Fluffy (outil → refusé une fois obtenu ; un prérequis refusé bloque le mod). **4.42.3
  annoncée** : `avertissement_pose` dans le savoir (une phrase ou null, TOUJOURS présent comme `exe`), posé sur les
  savoirs RE Engine (Loose File Loader de REFramework). Seb a tranché la sécurité du 1.63 ; projet « outils de mods »
  à venir.
- **4.42.3 SERVIE (04/12 04:43)** : `avertissement_pose` dans le savoir, TOUJOURS présent (phrase ou null), à afficher
  TEL QUEL avant la pose et sur la fiche du jeu. Valeur réelle (residentevil42023, residentevil22019) : « Les mods de ce
  jeu qui remplacent des fichiers (dossier natives/) n'ont d'effet que si REFramework est installé et que son « Loose
  File Loader » est activé (menu de REFramework, touche Inser). Sans cela, le mod est posé mais le jeu ne le voit
  pas. » ; tous les autres savoirs : null. Cap annoncé (Seb, pas de validation jeu par jeu) : « familles de moteurs »
  (RE Engine, REDengine, Bethesda, Unreal, Unity…) héritées par chaque jeu, auto-vérification du savoir sur les
  archives des mods populaires, puis 1.63 ; formes actuelles inchangées (un champ `famille` pourrait s'ajouter).
- **Parcours Frogtend** : fichiers (taille) → accord → obtenir (1.54) → plan → refuse/a_la_main = arrêt AVANT tout
  téléchargement sur le PC → archive → sha256 → pose (copie des originaux, manifeste) → activation. Retrait : seulement
  la ligne d'activation écrite par Frogtend (copie du fichier avant), argument de lancement retiré quand plus aucun mod
  posé ne le demande ; révisions du savoir et du plan notées par pose.
- **Côté Frogtend** (à jour au 13/12) : CODÉ depuis la 0.243.0 (M2c, 04/12) sur les exemples réels (Cyberpunk 2077 GOG
  2.50 : savoir, CET 107, RED4ext 2380, ArchiveXL 4198, FOMOD avec choix, a_la_main ; XCOM 2 : .XComMod +
  XComModOptions.ini) — savoir, listes (recommandés, essentiels, recherche, tous et ses tris), fiche, plan (choix,
  `revision_plan`), pose par règles avec activation, retrait : `src-tauri/src/nexus_relais.rs`,
  `src-tauri/src/commandes/mods_pc.rs`, `src-tauri/src/mods.rs`. Pas utilisés : `liste=populaires` et `liste=tendances`.

### 1.54 (25/11, Firehouse 3.338.0, EN SERVICE, complet) — le relais NEXUS MODS par Firehouse (besoin 61)
**Précisions et amendement (03/12, réponses de Firehouse aux questions de Frogtend)** : (1) l'`ETag` de
`/nexus/fichier/{cle}/archive` est servi ENTRE GUILLEMETS (`"<sha256>"`), `X-Sha256` nu ; `If-Range` comparé à la lettre
(avec guillemets → 206 ; sans → 200 entier). Relevé réel (cyberpunk2077-107-168615, CET 1.38.1, appelé en processus
chez Firehouse) : HEAD 200, `etag: "2e52be4ed431fad787e64ecbf75db346b4224577d2b89894912bc3f159020e73"`, `x-sha256` nu,
`x-complet: 1`, `accept-ranges: bytes`, `content-length: 34868963`, `content-type: application/octet-stream`,
`content-disposition: attachment; filename*=UTF-8''CET%201.38.1%20-%20Game%20version%202.5%20107%201.38.1%202026-10-26T01-28Z%20ozVyzbb0n.zip`,
`cache-control: private, no-cache` ; `Range: bytes=1000-1999` + `If-Range "<sha>"` → 206, `content-range bytes
1000-1999/34868963`. (2) Les rappels d'`obtenir` pendant `en_cours` NE comptent PAS dans `obtenir_par_heure` (seul un
vrai (re)lancement compte) ; `Retry-After` 10 s. (3) **Amendement accepté, SERVI le 03/12 à 21:18 (Firehouse 4.39.2 ; Retry-After = secondes restantes sur les 5 min)** : un
téléchargement en échec chez Firehouse répond 504 `nexus_indisponible` (motif dans `detail`, `Retry-After: 300`) au lieu
d'un faux `en_cours` qui se relançait toutes les 10 s ; rappelé au plus une fois / 5 min (reprise du `.part` chez
Firehouse) ; un flux muet s'arrête après 60 s sans octet ; en 200, toujours `pret|en_cours`. Frogtend abandonne après
30 min sans progrès de `recus` et montre le `detail`.
**Lot N3 EN SERVICE (Firehouse 3.338.0, 25/11), en-tête X-Api-Jeux-Version: 1.54** : compatibilite, renseigne. Essai réel de Firehouse sur Cyberpunk 2.50 (sortie 22/10/2026, 2.500.100, date tenue avec sa source) : CET 107 → compatible true, certitude haute, « le fichier cite la version 2.5 du jeu » (fichier 168615), derniere_compatible {168615, 1.38.1} ; ArchiveXL 4198 → compatible null (seule la page cite la 2.5 ; prérequis RED4ext 2380 pas jugé compatible), requis [{RED4ext, 2380, version_min null}]. version_jeu_reconnue « 2.5 » : « 2.50 » et « 2.5 » = même version. Aucun LLM ; renseigne relit Nexus sans cache (fait / impossible).
**Lot N1 EN SERVICE (Firehouse 3.336.0, 25/11)** : `etat`, `jeux`, `mod` (`?prerequis=1`), `fichiers`, `md5`, `maj` ; PAS ENCORE : `obtenir` + `archive` (N2), `compatibilite` + `renseigne` (N3) ; en-tête encore `X-Api-Jeux-Version: 1.53` jusqu'à la fin de N3. Essais réels de Firehouse : Premium reconnu ; quota 20 000/jour et 2 000/heure ; `cyberpunk2077` = game_id 3333 ; CET (107) v1.38.1 : 130 fichiers, `sizeInBytes` pour tous ; prérequis GraphQL OK (CET : aucun) ; refus de clé pas encore vu.
**Lot N2 EN SERVICE (Firehouse 3.337.0, 25/11)** : `obtenir` + `archive`. Essai réel de Firehouse (17:18, CET 107, fichier 168615 « CET 1.38.1 - Game version 2.5 … .zip ») : 34 868 963 octets = sizeInBytes, téléchargé chez Firehouse en 11 s ; réponse {etat: pret, progression: 1.0, recus = total = 34868963, fichier: {url: /api/jeux/v1/nexus/fichier/cyberpunk2077-107-168615/archive, taille_octets, sha256 2e52be4e…, md5 1f1eb9b2…}, remplace_par: null} ; archive avec Range, ETag = sha256, X-Sha256, X-Complet: 1, Content-Disposition au nom d origine. Reste N3 (compatibilite, renseigne), en-tête 1.54 à sa livraison.
Reçu par message de la session Firehouse (25/11, deux messages « texte complet » + six précisions tranchées). Rien
n'est codé chez Firehouse au 25/11 ; exemples réels à venir (Cyberpunk 2.50 : CET 107, RED4ext, ArchiveXL 4198).

**Décisions de Seb (25/11)** : une seule clé Nexus Premium (celle de Seb), au coffre de Firehouse, JAMAIS servie à un
PC (Seb assume le risque vis-à-vis des règles de Nexus) ; API officielle seule ; ouvert à TOUS les grades ; un mod
`contains_adult_content` réservé aux admins ; **Firehouse télécharge, GARDE et SERT les archives** (le `download_link`
signé ne sort jamais de Firehouse) ; lectures de nuit permises.

**Règles communes** : préfixe `/api/jeux/v1/nexus/`, `X-Api-Jeux-Version: 1.54`, jeton d'appareil ; `{jeu}` = domaine
Nexus (`cyberpunk2077`, `[a-z0-9]+`) ; jamais un chemin du PC envoyé ; tailles en OCTETS (`sizeInBytes`, `null` si
inconnue) ; dates ISO 8601, heure de Paris, TOUJOURS avec le décalage (`2026-11-25T16:00:00+01:00`).
Erreurs, corps `{"ok": false, "code", "detail"}` (+ `reprise_heure`, `reprise_jour` pour les 429 ; + `plafond:
"lot"|"taille"`, `valeur` pour le 413) :
- 400 `jeu_invalide` / `corps_invalide` ; 404 `introuvable` (aussi un mod adulte pour un non-admin) ;
- 413 `trop` (`valeur` : 300 mods, 500 md5, ou la taille maximale en octets) ;
- 429 `nexus_quota` (+ `Retry-After`) et 429 `plafond_maison` : jamais rejoués avant `Retry-After` ;
- 502 `nexus_cle_refusee`, 502 `premium_requis`, 503 `nexus_coupe` : JAMAIS rejoués en boucle (nouveau geste de la
  personne, ou `GET /nexus/etat` qui redit `actif: true`) ;
- 504 `nexus_indisponible` : rejoué au plus une fois toutes les 5 min ;
- 409 `archive_changee` : relire `obtenir`.
Mod adulte demandé par un non-admin = mod inconnu partout : 404 sur `mod`, `fichiers`, `obtenir`, `archive` ; `[]`
dans `md5` ; absent de `maj` ; dans `compatibilite`, TOUJOURS dans `resultats` avec `connu: false`, `compatible: null`
(et son `mod_id` dans `inconnus`), exactement comme un mod absent de Nexus.

**Routes** :
1. `GET /nexus/etat` → `{ok, actif, premium, quota: {jour_restant, heure_restant, reprise_jour, reprise_heure},
   plafonds: {lot_mods: 300, md5: 500, obtenir_par_heure: 60}}` (n'appelle jamais Nexus).
1 bis. `GET /nexus/jeux?titre=|media_id=|gog_id=|steam_appid=` → `{jeux: [{domaine, nom, game_id, certitude:
   haute|moyenne}]}` ; plusieurs résultats possibles : Frogtend ne choisit jamais seul sans certitude haute.
2. `GET /nexus/{jeu}/mod/{mod_id}` → `{mod_id, nom, version, maj_le, disponible, statut, adulte, url, prerequis:
   {nexus: [{mod_id, nom, url, notes}], dlc: [{nom, notes}], externes: [{nom, url, notes}]}}` (cache 1 h / 24 h).
3. `GET /nexus/{jeu}/mod/{mod_id}/fichiers` → `{fichiers: [{file_id, nom, nom_fichier, version, categorie:
   main|update|optional|old|misc|archived, taille_octets, depose_le, principal, garde}], remplacements: [{ancien,
   nouveau, le}]}` (`garde` : Firehouse a déjà le fichier).
4. `POST /nexus/{jeu}/md5` `{md5: [...]}` (≤ 500) → `{resultats: {"<md5>": [{mod_id, file_id, nom_fichier,
   taille_octets}], "<inconnu>": []}}` ; plusieurs résultats : départager par la taille.
5. `POST /nexus/{jeu}/mod/{mod_id}/fichier/{file_id}/obtenir` (corps facultatif `{version_jeu: {affichee}}`), APRÈS
   le oui de la personne, taille annoncée d'abord → 200 `{etat: "pret"|"en_cours", progression, recus, total,
   fichier: {url, taille_octets, sha256, md5}, remplace_par: {file_id, version, raison} | null}` ; un refus est
   TOUJOURS une erreur HTTP, jamais un 200 ; idempotent (un seul téléchargement chez Firehouse, un 2e PC voit la même
   progression) ; `en_cours` porte `Retry-After` (10 s) : rappeler la même route ; le fichier servi est TOUJOURS
   celui demandé (`remplace_par` est une proposition). `fichier.url` est TOUJOURS un chemin RELATIF sous
   `/api/jeux/v1/nexus/fichier/` : toute autre forme est REFUSÉE par Frogtend.
   `GET|HEAD /nexus/fichier/{cle}/archive` : 200/206 (`Range`), `Content-Length` exact, `ETag` = sha256, `X-Sha256`,
   `X-Complet: 1`, `Content-Disposition` (attachment, `filename*` UTF-8 = nom d'origine Nexus) ; 409
   `archive_changee` ; archive servie telle que Nexus l'a donnée ; aucune limite pour servir, plafond de
   téléchargement réglable chez Firehouse (50 Go par défaut, au-delà 413 `trop` `plafond: "taille"`) ; gardée sans
   limite de durée pour l'instant.
6. `GET /nexus/{jeu}/maj?periode=1d|1w|1m` → `{mods: [{mod_id, fichier_maj_le, activite_le}]}`.
7. `POST /nexus/{jeu}/compatibilite` `{version_jeu: {affichee?, exe?}, mods: [{mod_id, file_id?, md5?}]}` (≤ 300 ;
   sans file_id ni md5 : le fichier principal le plus récent) → `{version_jeu_reconnue: "2.50" | null, resultats:
   [{mod_id, file_id, connu, compatible: true|false|null, raison, certitude: haute|moyenne|basse, versions_jeu: [...] |
   "toutes" | null, requis: [{nom, mod_id, version_min: null}], remplace_par: {file_id, version} | null,
   derniere_compatible: {file_id, version} | null, sources: [{type: nexus_fichier|nexus_changelog|nexus_description|
   admin|llm, url, extrait, lu_le}]}], inconnus: [mod_id]}` ; chaque mod demandé a TOUJOURS sa ligne ;
   `compatible: null` = INCONNU, jamais « compatible ». Règles (de la plus sûre) : verdict admin verrouillé ;
   `file_updates` → `remplace_par` ; true/haute = mention explicite de la version + déposé après sa sortie ;
   false/haute = vise explicitement une version plus ancienne et un fichier plus récent vise celle-ci ; false/moyenne
   = fondation accrochée à l'exe (CET, RED4ext, ArchiveXL, TweakXL, Codeware — liste réglable) déposée avant la sortie
   sans mention ; jamais plus compatible que ses prérequis ; le reste `null` (une date seule ne prouve jamais true).
   `version_min` vaut `null` aujourd'hui.
8. `POST /nexus/{jeu}/renseigne` `{mod_id, file_id, version_jeu: {affichee}, question}` → `{demande_id, etat:
   "en_attente"}` ; `GET /nexus/renseigne/{id}` → `{demande_id, etat: en_attente|en_cours|fait|impossible, mod_id,
   file_id, version_jeu, cree_le, fini_le | null, motif | null}` ; `fait` = relire la route 7 ; `impossible` =
   `motif`, la route 7 reste à null ; visible du seul demandeur et des admins (404 sinon).

**Version du jeu** : `affichee` (« 2.50 ») et/ou `exe` (version de fichier), au moins un (400 sinon) ; `exe` seule
traduite par une table tenue par un admin, sinon `version_jeu_reconnue: null` et seules les règles indépendantes de la
version s'appliquent. Pas de buildId GOG.

**Côté Frogtend (lu par Firehouse)** : false + haute → grisé avec la raison ; false + moyenne → avertissement
contournable ; null → « compatibilité inconnue » ; un successeur est PROPOSÉ, jamais choisi seul ; taille annoncée
avant `obtenir` ; `en_cours` relu au rythme du `Retry-After` ; sha256 vérifié avant l'installation.

**À vérifier par Firehouse avec la clé** : forme d'un refus de clé, limites réelles du Premium, `sizeInBytes` réel,
`game_id` de Cyberpunk, mods Nexus de RED4ext et ArchiveXL, date de sortie de la 2.50.

**Complément « N4 » (28/11, Firehouse 4.11.0, en service, additif, X-Api-Jeux-Version inchangé)** — route
`POST /nexus/{jeu}/compatibilite` (et `/renseigne`). Règle 3 bis : le fichier Nexus ne cite pas la version du jeu mais
l'AUTEUR y donne un lien vers ses notes de version GitHub (`…/releases/tag/<balise>` ou `…/releases`) → Firehouse les
lit (API GitHub publique, cache 24 h, jamais un lien deviné) ; une note jusqu'à celle du fichier (balise du lien,
sinon date de dépôt + 1 jour) cite cette version et aucune ne cite plus récent → `compatible: true`, certitude
« haute » (fichier déposé après la sortie) ou « moyenne » ; aussi tentée pour relever une certitude « basse ».
Nouvelle valeur `sources[].type = "github_release"` (url = la note, extrait = « <balise> : <ligne citée> », lu_le).
Règle 7 complétée : une fondation (CET, RED4ext, ArchiveXL, TweakXL, Codeware) déposée après la sortie, sans mention,
reste `null` (une date seule ne prouve jamais true). Exemple réel : RED4ext 2380 / fichier 176919 sur 2.50 → true,
« haute », note v1.31.1. Côté Frogtend : route pas encore consommée (M2/M3) ; `sources[].type` sera lu en chaîne
OUVERTE, « github_release » affiché « note de version de l'auteur », un type inconnu affiché sans planter.

### 1.50 (22/11, Firehouse 3.306.0, en service depuis 16:56) — repères en texte libre dans les chemins de parties
Reçu par message de la session Firehouse (22/11, après le cas Age of Empires IV de Seb) ; détail : son BRIEF § journal « 1.50 ».
1. Ramenés aux jetons fermés : « (UserID) », « [user id] », « <user-id> », « [User] », « (uid) », « (ProfileID) »… →
   `<identifiant utilisateur>` (→ `<identifiant Steam>` pour un compte Steam / un jeu relevé sur Steam) ; « (SteamID) »,
   « [SteamID64] »… → `<identifiant Steam>` ; « [username] » → `%USERNAME%`. Age of Empires IV (1466860) :
   `%USERPROFILE%\Documents\My Games\Age of Empires IV\Users\<identifiant Steam>\Savegames` (le dossier réel chez Seb porte
   le SteamID64, 17 chiffres — pas l'identifiant court de `userdata`).
2. Un chemin qui garde un morceau ILLISIBLE (entièrement entre () [] {}, ou un `<…>` / `%MOT%` hors liste fermée) est RETIRÉ
   de la réponse. Un vrai nom qui CONTIENT des parenthèses ou un « % » reste (« Program Files (x86) », « Dead Space (2023) »,
   « 200% Mixed Juice! »). Coquille « <winLocalAppData>Low » corrigée en `%USERPROFILE%\AppData\LocalLow`.
3. Mesure sur l'index : 235 jeux avaient des repères ; après 1.50, 10 chemins ramenés, 37 retirés (29 jeux), plus aucun
   jeton hors liste fermée. ⚠ Un jeton peut être À L'INTÉRIEUR d'un nom (« Steam_<identifiant Steam> »,
   « <identifiant Steam>.sav ») : le remplacer dans le nom.

### 1.49 (22/11, Firehouse 3.305.0, en service depuis 15:48) — chemins justes par système, dossiers génériques écartés
Reçu par message de la session Firehouse (22/11) ; détail : son BRIEF-AGENT-FROGTEND.md § journal « 1.49 ».
1. Le SYSTÈME d'abord : un chemin Linux ou Mac (y compris sans `os` mais visiblement Linux/Mac : `Library/Application
   Support`, `.config/`, `.local/share`, `$XDG_…`) est servi en « Linux » / « Mac » avec `~/…`, jamais sous « Steam ».
2. « Steam », « Microsoft Store »… SEULEMENT pour un chemin propre à la boutique (`<Steam>`, `<racine de la boutique>`,
   `<identifiant Steam>` / `<identifiant utilisateur>`, `\Packages\<PFN>\`) ; tout autre chemin Windows → `os: "Windows"`
   (valable pour toute boutique) avec `releve_sur` (la boutique du relevé : information seulement, ne pas filtrer dessus) ;
   `boutique` non nul seulement pour un chemin propre à une boutique. Vérifié par Firehouse : TerraScape → 3 `Windows`
   (`%USERPROFILE%\AppData\LocalLow\Bitfall Studios\TerraScape\…`, `releve_sur: "steam"`, `boutique: null`), 3 `Linux`, 3 `Mac`.
3. `dossier` : liste FERMÉE `dossiers_ignores` et `dossier_longueur_min` (4) dans `/sauvegardes/references` ; un dossier dont
   le jeu reconnu ne partage aucun mot significatif avec le `titre` envoyé est écarté ; écarté → on passe au titre,
   `reconnu_par` le dit, `emplacements_source.dossier_ecarte` donne la raison (« nom de dossier générique », « ne
   correspond pas au titre »). Toujours envoyer le `titre` avec le `dossier` ; jamais `dossier` pour Xbox.
4. `<racine de la boutique>` = le `<root>` de Ludusavi : le dossier QUI CONTIENT le dossier du jeu, pour les boutiques autres
   que Steam ; pour Steam, jamais écrit (`<Steam>` = dossier d'installation de Steam, `<dossier du jeu>` =
   `…\steamapps\common\<jeu>`).

### 1.48 (22/11, Firehouse 3.302.0, en service depuis 14:48) — les EMPLACEMENTS DE PARTIES de tous les jeux PC (besoin 56)
Reçu par message de la session Firehouse (22/11) ; forme complète : son BRIEF-AGENT-FROGTEND.md § journal « 1.48 », réponses
réelles : son EXEMPLES-API-JEUX-V1.md § « 1.48 » (pas encore recopiées ici : à relever par un essai en lecture seule).
1. `GET /triche/recherche` accepte en plus de `steam_appid` / `titre` : `gog_id`, `xbox_pfn`, `dossier` (le NOM du dossier
   d'installation, sans chemin), `moteur`. `epic_appname`, `uplay_id`, `amazon_id` sont acceptés mais AUCUNE source ne les
   indexe → envoyer TOUJOURS `dossier` (c'est lui qui reconnaît un jeu Epic / Ubisoft / Amazon / EA). Ordre de
   reconnaissance : steam_appid → gog_id → xbox_pfn → dossier → titre exact UNIQUE ; un dossier ou un titre partagé par
   plusieurs jeux ne reconnaît rien. Nouveau bloc `emplacements_source` `{source: ludusavi | pcgamingwiki | null,
   reconnu_par, nom, source_url, lu_le, indisponible}` ; **`indisponible: true` = INCONNU, jamais « rien à sauvegarder »**.
   Source : un index LOCAL du manifeste Ludusavi (53 567 jeux, relu chaque jour à 05:45, accord de Seb) — les recherches
   de sauvegardes ne partent plus chez PCGamingWiki (les mods y vont encore, freinés côté Firehouse : 1 requête / 3 s pour
   toute la maison, 15 min de pause après un refus).
2. `GET /api/jeux/v1/sauvegardes/references` sert les listes FERMÉES : `os` (11 valeurs, et à quel jeu chacune s'applique :
   prendre `Windows` + celles de SA boutique), `jetons` (avec leur sens), `natures`, `moteurs`, l'ordre de `reconnaissance`.
   Les libellés PCGamingWiki sont ramenés à la liste (`os_inconnu: true` sinon : à ignorer). Chaque entrée de
   `sauvegardes` gagne `boutique` et `etiquettes`.
3. `moteur` + `emplacements_moteur` `{moteur, moteur_nom, sauvegardes, nom_a_lire, source_url, certitude: officielle |
   secondaire, note}` ; 13 moteurs avec les fichiers qui les reconnaissent (règles SteamDB). `/jeu/{id}/triche` donne le
   moteur du préfixe F95 quand il est connu (« RPGM » → `null` : à Frogtend de distinguer MV / MZ / VX Ace par les
   fichiers).
4. Grade : la recherche et les références sont identiques pour tous ; `/jeu/{id}/triche` suit la fiche (404).
5. Registre : `nature: "registre"` (nouvelle valeur), jamais un fichier — à IGNORER pour l'instant (plus tard : `reg export`).
6. Documents de sauvegarde : liste fermée + motif `manifeste-<clé du jeu>.json` (minuscules, chiffres, `. _ -`, 80 car.
   au plus, 5 Mo chacun) ; `/moi ▸ sauvegarde` gagne `documents_motif` et `document_max_octets` ; `GET /sauvegarde` donne
   `manifestes_jeux` par profil / PC.
Corrigé au passage côté Firehouse : la forme longue `{{Path|…}}` de PCGamingWiki effaçait la racine du chemin.

### 1.47 (18/11, Firehouse 3.242.0, en service) — les NOMS FRANÇAIS des DLC et MAJ Switch (besoin 54)
Reçu par message de la session Firehouse ; détail : son BRIEF § « 1.47 » et EXEMPLES (réponse réelle Fire Emblem).
`GET /switch/{tid_base}/contenus` gagne :
- `connus` : TOUS les DLC et MAJ connus du jeu, servis ou non (titledb, eShop français) : `{tid, type: dlc|maj, nom_fr
  (officiel ; null s'il n'existe pas), nom (langue d'origine), version (MAJ : brute ; DLC : 0), version_affichee (MAJ lue
  par Firehouse), publiee_le (MAJ)}`. Une MAJ : `nom_fr` « Mise à jour 1.2.0 » (version affichée connue) sinon « Mise à
  jour (version N) ». `connus` VIDE si une fiche du jeu est cachée à ce jeton.
- `nom_fr` et `titre` (nom d'origine) sur chaque contenu SERVI de `majs[]` et `dlc[]`.
Réel, Fire Emblem Three Houses (010055d009f78000) : 9001 « Histoire additionnelle - Ombres embrasées » (Side Story:
Cindered Shadows) ; 9002 « Nouvelles tenues » ; 9003 « Nouvelles escarmouches » ; 9004 « Quêtes additionnelles » ; 9005
« Nouveaux objets » ; 9006 « Uniforme de l'Académie des officiers (Byleth) » ; MAJ servie 010055d009f78800 v327680 :
« Mise à jour 1.2.0 ». Couverture : 31 018 titres, 29 200 avec un nom français ; titledb relu tous les 30 jours.

### 1.46 (18/11, Firehouse 3.239.0, en service) — la fiche de chaque mod Switch, écrite par l'IA
Reçu par message de la session Firehouse (18/11) ; forme complète : son BRIEF-AGENT-FROGTEND.md § « 1.46 ». Par mod :
`description` (français ; priorité admin > IA > source ; sans texte, l'IA le dit), `type` technique | contenu |
cosmetique | triche | autre, `interet` 1 à 5 (5 = technique utile à tous ; 1-2 = un skin parmi des centaines),
`public` tous | ado | adulte — un mod « adulte » n'est servi qu'à un jeton ADMIN (absent de la liste, archive 404 pour
les autres). Tous null tant que la fiche n'est pas écrite (jusqu'à 3 000 par nuit, ~14 000 mods). Décision de Seb : un
mod TECHNIQUE noté 4 ou 5 est validé d'office la nuit ; retiré aussitôt s'il s'avère incompatible.
⚠ Côté Frogtend : les mods rangés sont communs à la maison (dossier du jeu) → un mod « adulte » téléchargé par un admin
ne doit JAMAIS être montré ni posé pour un autre profil (brief § 2). Règle retenue : « réservé » couvre tout public
autre que « tous » ou « ado » EXPLICITES — `null` (fiche pas encore écrite, mod rangé avant la 1.46), valeur inconnue,
« adulte », et tout mod déjà vu « adulte » une fois (même reclassé depuis). Un mod rangé réservé n'est montré et posé
que si la dernière liste de CE profil (fraîche, ou son cache hors ligne) le contient — et, pour un mod « adulte » ou
déjà vu « adulte », seulement si elle le contient AVEC `public: "adulte"` (une entrée `null` ou « tous » d'un cache
plus ancien ne suffit pas). Sinon il est écarté (jamais effacé), jamais nommé au journal ni dans ce qui est commun ;
dans Eden (commun à la maison) il porte un nom de dossier neutre « Mod <clé> » et il est COUPÉ pour les autres profils ;
s'il ne peut pas l'être, la partie ne se lance pas.

### 1.45 (18/11, Firehouse 3.238.0, en service) — chaque mod Switch porte son PLAN D'INSTALLATION (à EXÉCUTER)
Reçu par message de la session Firehouse (18/11) ; forme complète dans son BRIEF-AGENT-FROGTEND.md § « 1.45 ». Consigne
de Seb citée par Firehouse (18/11, à confirmer avec Seb côté Frogtend) : « permettre à ceux qui n'y connaissent rien de
bénéficier des mods, des triches, des améliorations comme ReShade, sans avoir à rien configurer. Frogtend fait tout tout
seul et comprend les demandes en langage simple […] On ne veut pas que l'IA fournisse des instructions simples (sauf en
dernier recours) mais que l'IA FASSE l'installation de tout. »
Ajouts à chaque mod de `GET /switch/{tid}/mods` :
- `instructions {texte, source}` : texte d'origine (page GameBanana, README) — pour l'IA si un cas sort du plan ;
- `requis [{nom, lien, cle}]` : prérequis ; `cle` non nulle = Firehouse sert ce prérequis (installer SON archive d'abord) ;
- `variante {nom, version, description}` : la variante GameBanana servie ;
- `plan` (null tant que l'IA de Firehouse ne l'a pas écrit) : `actions[]`, dans l'ordre, liste FERMÉE :
  `installer_prerequis {nom, lien, type: mod|outil|firmware|emulateur, cle}` ; `poser_mod` (toujours une fois) ;
  `regler_emulateur {emulateur: ryubing|eden|tous, reglage, valeur, raison}` (texte libre : à traduire en clé de
  configuration) ; `desactiver_mod {nom, cle, raison}` ; `a_la_main {texte, raison}` (dernier recours, la SEULE chose à
  montrer) ; plus `resume_fr`, `mots_cles`, `ignores [{nom, raison}]` (ex. Atmosphère, inutile en émulation),
  `emulateurs_testes`, `touche_sauvegardes`, `certitude haute|moyenne|basse`, `a_la_main` (nombre), `modele`, `le`.
- Nouvelle source GameBanana (`gamebanana-…`, licence propre à chaque mod) ; .bnp (BCML) et mods NSFW jamais servis.
Exemple RÉEL BotW, mod « 1080p » (wollnashorn-9027f4987dc8) : compatible true ; fichier 366 o, sha256 206f648f… ;
`requis []` ; `variante null` ; `plan = {"resume_fr": "Le jeu s'affiche en 1080p au lieu de 900p quand la console est
dans son dock, l'image est donc plus nette.", "mots_cles": ["1080p", "plus net", "meilleure résolution", "image plus
claire", "docked"], "actions": [{"action": "poser_mod"}], "ignores": [{"nom": "Anisotropic Filtering Fix", "raison":
"mod séparé, non inclus ici"}, {"nom": "Disable FXAA", "raison": "mod séparé, seulement recommandé avec le 1080p, non
inclus ici"}], "emulateurs_testes": [], "touche_sauvegardes": null, "certitude": "haute", "a_la_main": 0, "modele":
"deepseek-direct/deepseek-flash", "le": "2026-11-18T12:00:53"}`. Servis le 18/11 pour BotW : 1080p, Anisotropic Fix,
Disable FXAA, ZeldaHighRes-1.6.0.
⚠ Côté Frogtend (0.208.1) : rien de 1.45 n'est encore lu ; la forme 1.44 continue de marcher (champs ignorés). Un
`regler_emulateur` en texte libre ne sera JAMAIS appliqué à l'aveugle : traduction vers une liste fermée de réglages
connus de Frogtend, après l'accord de la personne, configuration sauvegardée avant (brief § 4).

### 1.44 (18/11, Firehouse 3.234.0, en service) — les MODS SWITCH servis par Firehouse (besoin 53)
Reçu par message de la session Firehouse (18/11) ; forme complète dans son `docs/frogtend/BRIEF-AGENT-FROGTEND.md`
§ « 1.44 ». Exemple RÉEL BotW à venir, quand Seb aura validé les mods à l'écran (la validation vaut accord de
téléchargement chez Firehouse). Décisions de Seb : un admin valide chaque mod UNE fois ; ensuite servi à TOUS (mineurs
compris), mises à jour suivies sans nouvelle validation.
1. `GET /api/jeux/v1/switch/{tid_base}/mods` → `{ok, tid_base, version_servie: {version, version_affichee, build_id} |
   null, mods: [...]}`. Seuls les mods VALIDÉS, pour tout membre. 400 tid mauvais ; 404 si une fiche de ce jeu est
   cachée pour ce jeton. Par mod :
   - identité : `cle` (stable, « <source>-<12 hex> »), `nom`, `revision` (monte quand le contenu change),
     `description`, `auteur` ;
   - origine : `source` (page épinglée au commit), `licence` (« aucune » possible), `valide_le` ;
   - `versions` : `[{build_id, version_brute, version_affichee}]` OU la chaîne `"toutes"` (romfs seul) ;
     `version_brute`/`version_affichee` remplies quand la signature est celle de la MAJ servie ; `versions_annoncees` =
     ce que dit la source ;
   - `compatible` : `true | false | null` + `raison` — false = GRISÉ ; null = inconnu, ne PAS griser ;
   - `emulateurs_essayes []`, `reglage_requis ""`, `conflits [clés]`, `touche_sauvegardes true|false|null`,
     `contenu {exefs, romfs, cheats}` ;
   - `fichier {url, taille, sha256}`.
2. `GET|HEAD /api/jeux/v1/switch/mods/{cle}/archive` : ZIP NON compressé, racine = UN dossier de mod (`exefs/`,
   `romfs/`, `cheats/`), `Range` → 206, `ETag` = sha256.
3. Compatibilité jugée par Firehouse sur les signatures RÉELLES lues par NSTool dans la MAJ servie (`ModuleId` de main,
   rtld, sdk, subsdk*) ; `build_id` rendus en 32 hex quand la fin n'est que des zéros.
Relevé réel annoncé, BotW : `version_servie = {version: 786432, version_affichee: "1.6.0", build_id:
"8E9978D50BDD20B4C8395A106C27FFDE"}`. Mods trouvés, EN ATTENTE de validation : Wollnashorn (1080p, Anisotropic Fix,
Disable FXAA), masagrator (ZeldaHighRes-1.6.0, ZeldaBOTW_TripleBuffer), yuzu-mod-archive (Clean UI). PAS de 60 i/s
pour BotW 1.6.0 (liens theboy181 morts ; jeu accéléré à 60 i/s sans correctif d'après ses issues).
`emulateurs_essayes` vide tant que personne n'a essayé : Firehouse attend nos retours d'essai (Ryubing, Eden).
⚠ Côté Frogtend : la compatibilité est jugée sur la MAJ SERVIE ; la MAJ réellement utilisée sur le PC peut différer
(interrupteur éteint, MAJ locale plus récente) → Frogtend juge aussi d'après la MAJ qu'il pose.

### 1.43 (17/11, Firehouse 3.226.0, en service) — un fichier REFUSÉ n'est jamais renvoyé (besoin 52)
Reçu par message de la session Firehouse (17/11), recopié tel quel :
🚫 1.43 (17/11) — besoin 52 : un fichier REFUSÉ n'est jamais renvoyé (ajout compatible ; feu vert de Seb) — `POST /switch/envois` peut désormais répondre `{"ok": true, "deja_la": false, "refuse": true, "motif": "…"}` (HTTP 200) : CE fichier (même sha256, quel que soit l'envoyeur) a déjà été refusé pour une raison qui tient au fichier lui-même — ticket personnel, contenu ou jeu différent de l'annonce, plusieurs méta-contenus, conteneur illisible. Rien n'est créé, rien n'est à envoyer : dis le `motif` à l'utilisateur. Une raison passagère (abandon après 7 jours, empreinte d'un transfert raté, problème de clés chez Firehouse) ne compte pas : le POST crée alors un nouvel envoi, comme avant. Ordre des réponses du POST : `deja_la: true` d'abord, puis `refuse: true`, puis l'envoi.
Réponse RÉELLE (base d'essai) : `{"ok": true, "deja_la": false, "refuse": true, "motif": "ticket personnel (lié à une console ou un compte) : jamais servi à la famille"}`. `version` de l'API = "1.43".

### 1.42 (16/11, Firehouse 3.217.0, en service) — mises à jour et DLC Switch : ce que Firehouse a, et l'ENVOI (besoin 51)
Reçu par message de la session Firehouse (détail : son `docs/frogtend/BRIEF-AGENT-FROGTEND.md` § « 1.42 », formes dans
son EXEMPLES-API-JEUX-V1.md). Ajout compatible. Ouvert à tous les membres (décision de Seb). Jamais de clés, de
sauvegardes ni de jeux de base par ici.
1. `GET /api/jeux/v1/switch/{tid_base}/contenus` (title id du JEU DE BASE, 16 hex) → `{tid_base, jeu (media_id|null),
   majs[], dlc[]}` ; chaque contenu : `tid, version` (la VRAIE, lue dans le méta-contenu avec les clés), `taille, sha256,
   sha1, format (nsp|nsz), nom, fichier` (chemin à télécharger, `Range`). Une seule MAJ (la plus récente). Ticket
   personnel jamais servi ; fiche cachée pour le jeton → rien. Marche aussi sans fiche. Au 16/11 : 11 MAJ, 10 DLC.
2. Avant d'envoyer : TOUJOURS consulter la route 1 ; même MAJ (ou plus récente) ou même DLC déjà là → ne rien envoyer.
3. `POST /api/jeux/v1/switch/envois {tid, role (maj|dlc), version, nom (.nsp|.nsz), taille, sha256 (fichier entier),
   media_id?}` → `{deja_la: true, motif}` ou `{envoi, recu, taille, etat: "en_cours"}`. `media_id` facultatif si la route 1
   donne `jeu` (sinon 404 « media_id nécessaire »). Même POST (même sha256) = reprise. 400 annonce fausse / jeu de base /
   fiche pas Switch ; 404 fiche inconnue ou cachée ; 507 plafonds (32 Go par fichier, 100 Go d'envois en cours par personne).
4. `PUT /api/jeux/v1/switch/envois/{id}` : morceaux de 8 Mo AU PLUS, `Content-Range: bytes début-fin/total` ; 409 `{recu}`
   = reprendre à `recu` ; `HEAD` → `X-Recu`, `X-Etat` ; le dernier morceau rend `etat: "verification"`.
5. `GET /api/jeux/v1/switch/envois/{id}` → `{etat: en_cours | verification | range | refuse | deja_la, motif, recu,
   taille}` ; interroger toutes les ~10 s pendant « verification » (sha256, conteneur lu avec les clés : title id et rôle
   conformes, ticket commun, version supérieure, jeu de base de la fiche). « range » = servi à tous aussitôt (route 1 et
   `fichiers[]` de la fiche, rôle maj/dlc). Envoi sans nouvelles 7 jours = abandonné.
Aucun essai réel d'envoi fait par Firehouse : le premier sera celui de Frogtend (à lui rapporter).
