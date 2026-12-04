# Projet de contrat 1.63 — outils de mods PC (REÇU de Firehouse le 04/12/2026, À RELIRE)

> Copie de travail reçue par message de la session Firehouse (texte de son `docs/frogtend/PROJET-CONTRAT-1.63-OUTILS-MODS.md`
> et extrait utile à l'exécution de son `ETUDE-OUTILS-MODS-PC.md`). La source qui fait foi reste celle de Firehouse.
> Décisions (b) et (c) CONFIRMÉES par Seb à Frogtend le 04/12. Rien n'est codé côté Frogtend.

## Partie 1 — le projet de contrat

> **État : PROJET** (04/12/2026), à relire par Frogtend. Il complète le 1.62 sans rien en retirer.
> Sources : l'étude `ETUDE-OUTILS-MODS-PC.md`, avec ses sources vérifiées ; les décisions de Seb du 04/12 ; les
> familles de moteurs (`docs/jeux/FAMILLES-MOTEURS.md`, côté Firehouse).

### Ce que Seb veut (ses mots, 04/12)

- « Peur de passer plus de temps à tout régler qu'à jouer. » Il ne trie, ne lit et ne valide rien jeu par jeu.
- Expérience voulue : **les deux**. Des **packs** tout prêts (« je dis je veux ce pack et hop c'est prêt ») **et** la
  liberté de piocher des mods ; Frogtend installe tout ce qu'il faut, **outils compris**, et dit si ça coince.
- On ne se coupe jamais des mods qui passent par un outil : Fluffy, OpenKH / KH ReFined, trainers, ReShade.

### Décisions de sécurité de Seb (04/12)

| # | Décision |
|---|---|
| a | Les outils sont installés par Frogtend, mais les **mods passent toujours par Firehouse** (archive gardée). Jamais le téléchargeur de Fluffy. Les lectures GitHub d'OpenKH sont tolérées. |
| b | Les **DLL injectées** (`dinput8`, `DBGHELP`, `dxgi`…) et les **fichiers du jeu modifiés** (`.pak` par Fluffy, exe par un `.bps`) sont autorisés, **toujours** avec l'original sauvegardé et restaurable, l'empreinte contrôlée, et la personne prévenue (antivirus, vérification Steam). |
| c | Les **trainers** sont ouverts à **tous** les profils. |
| d | **Kingdom Hearts / OpenKH** : sur demande, avec environ 43 Go et la durée **annoncés avant**, seulement sur le oui de la personne. |

### 1. Le registre des OUTILS (liste FERMÉE, tenue par Firehouse)

`GET /api/jeux/v1/nexus/outils` répond `{ok, outils: [{cle, nom, role, source, fichier, licence, sha256, taille,
installation, avertissements}]}`.

- **`cle`** : `reframework` | `fluffy` | `reshade` | `openkh` | `trainer:<id>`. Un nouvel outil s'ajoute par un
  amendement.
- **`source`** : `nexus` : `{jeu, mod_id, file_id}` (archive obtenue par Firehouse comme un mod, `obtenir` de 1.54) ;
  `officiel` : `{url_affichee}` seulement, l'installateur est gardé et servi par Firehouse :
  `GET /nexus/outils/{cle}/fichier`, avec `Range`, `ETag` et `X-Sha256`. Le PC ne contacte **jamais** l'éditeur ni
  Nexus pour un outil.
- **`installation`** : une liste d'**actions** de ce contrat, qui suit les mêmes règles qu'un plan.
- **`avertissements`** : des phrases pour la personne (antivirus, administrateur, place disque).

### 2. Nouvelle base fermée : `outil`

`{"base": "outil", "outil": "<cle>"}` désigne le dossier où **Frogtend** a installé cet outil. Frogtend le résout.
Une racine peut viser un sous-dossier, par exemple `{nom: "fluffy_mods", base: "outil", outil: "fluffy", chemin:
"Games/RE4R/Mods"}`. Mêmes règles de chemins qu'en 1.62 : relatif, jamais `..`, jamais absolu.

### 3. Nouvelles ACTIONS (liste fermée ; action inconnue de Frogtend = mod refusé, comme en 1.62)

| Action | Forme | Ce que fait Frogtend |
|---|---|---|
| `installer_outil` | `{cle}` | Installe l'outil s'il est absent, d'après le registre. **Avant** le mod. |
| `ini_cle` | `{racine, chemin, section?, cle, valeur}` | Écrit UNE clé. Garde l'ancienne valeur pour le retrait. Exemple : `LooseFileLoader_Enabled=true` dans `re2_fw_config.txt`. |
| `deposer_archive` | `{vers_racine, vers}` | Copie l'archive **intacte**, sha256 vérifié, par exemple dans `Games/<jeu>/Mods/` de Fluffy. |
| `executer_outil` | `{commande, arguments}` | `commande` dans la **liste fermée de Firehouse** (§ 4), jamais du texte libre. Le résultat est vérifié. |
| `patcher_bps` | `{cible: {racine, chemin}, crc_source, crc_cible}` | Sauvegarde l'original, applique le patch, contrôle le CRC de la cible. Refus si la source ne correspond pas. |
| `outil_a_cote` | `{cle, lancer_avec_le_jeu: bool, admin: bool}` | Un programme lancé avec le jeu (trainer). Avertissements montrés avant. |
| `activer_ordonne` | `{racine, chemin, valeur, position}` | Comme `liste_texte`, mais avec une **position** (OpenKH : l'ordre fait la priorité). |

### 4. Les COMMANDES d'outil (liste fermée, servie par Firehouse dans le registre)

- `reshade_installer` : `ReShade_Setup.exe "<exe du jeu>" --headless --api <api>`. Code de sortie 0 ou 1. On vérifie
  ensuite que la DLL posée a pour ProductName « ReShade » (prouvé dans le code de l'installateur).
- `openkh_build` : **à prouver par UN essai** avant d'être servie. `OpenKh.Command.IdxImg hed build …`.

### 5. Une fiche de jeu → plusieurs JEUX Nexus

Le savoir et `/nexus/demandes` admettent qu'une installation PC couvre **plusieurs domaines** (ex. « Kingdom Hearts HD
1.5+2.5 ReMIX » : `kingdomheartsfinalmix`, `kingdomhearts2finalmix`, `kingdomheartsbirthbysleepfinalmix`,
`kingdomheartsrechainofmemories`). La réponse `pret` d'une demande porte `jeux: ["…", "…"]` ; `jeu` reste le premier.

### 6. Le GESTIONNAIRE d'un jeu

Le savoir porte `gestionnaire: "frogtend" | "fluffy" | "openkh"`. Jamais deux poseurs sur un même jeu : Fluffy tient en
cache l'état des `.pak`.

### 7. Le RETOUR DE POSE (proposé par Frogtend, accepté le 04/12)

Voir CONTRAT-API-JEUX-V1.md § 1.63 (forme identique).

### 8. Les PACKS (forme détaillée dans un amendement)

Un pack vaut `{id, nom, jeu, auteur (profil ou « Firehouse »), mods: [{mod_id, file_id|null, choix?}], outils: [cle],
preset_reshade?, trainer?, taille_totale, version_jeu}`. « Enregistrer ma sélection » = `POST`. « Installer ce pack »
= **un seul** accord chiffré. Versions revérifiées si le jeu a changé. À trancher avec Seb : pack personnel ou partagé.

### Exemples réels

Après le code, sur les jeux de Seb : RE4 2023 (REFramework + Loose File Loader + un mod `natives/`, et Fluffy),
ReShade sur un jeu D3D11, KH2 (OpenKH, après son oui).

## Partie 2 — extrait de l'étude utile à l'exécution

Légende : [V] vérifié dans la source citée, [S] source secondaire, [NV] non vérifié (à prouver par un essai).

**REFramework** (MIT ; github.com/praydog/REFramework ; stable v1.5.9.1 du 05/03/2025 ; nightly 01466 du 03/12/2026,
un seul REFramework.zip qui détecte le jeu)
- Installation : extraire SEULEMENT dinput8.dll du zip à la racine du jeu (README) [V].
- Écrit : reframework/autorun/*.lua (sans sous-dossiers, ScriptRunner.cpp) [V] ; reframework/plugins/*.dll
  (PluginLoader.cpp) [V] ; réglages dans re2_fw_config.txt à la racine du jeu, même pour RE4 (REFrameworkConfig.hpp)
  [V] ; repli sur %APPDATA%/REFramework si le dossier du jeu n'est pas accessible [S].
- Loose File Loader : désactivé par défaut ; clé LooseFileLoader_Enabled (Mod.hpp : <mod>_<nom>) [V] ; syntaxe exacte
  probablement LooseFileLoader_Enabled=true [NV].
- Retrait : supprimer dinput8.dll (et reframework/ si créé par nous), remettre la valeur d'avant de la clé.
- Conflit possible : d'autres chargeurs (ASI Loader) utilisent aussi dinput8.dll [NV] → à contrôler avant de poser.

**Fluffy Mod Manager** (pas de licence, « use at your own risk » ; fluffyquack.com/tools/modmanager.zip ; Nexus RE4 2023
mods/14, site/818)
- Installation : dézipper n'importe où [S].
- Mods : [Fluffy]\Games\<JEU>\Mods\<archive> INTACTE (rar, 7z, zip) ; modinfo.ini facultatif ; aperçu
  screenshot.jpg/png [S].
- Réglages : data/config.cfg (texte) [V, fil 2014].
- Ce qu'il fait au jeu : pour un fichier natives/ qui remplace un fichier du jeu, copie dans natives/ et INVALIDE
  l'entrée du .pak d'origine ; ses .pak de mods en re_chunk_000.pak.patch_00N.pak au numéro libre suivant [S faible] ;
  depuis v3.040 saute l'invalidation si REFramework + Loose File Loader actifs [S].
- Retrait : par son interface (revalide les .pak grâce à son cache) ; « Re-read game archives », « force uninstall » [S].
- Ligne de commande : AUCUNE ; fichier des mods actifs : inconnu [NV] → activation dans Fluffy à la main.
- Après une mise à jour du jeu : lui faire relire les archives [S].

**OpenKH Mods Manager** (Apache-2.0 ; github.com/OpenKH/OpenKh ; latest du 01/12/2026, openkh.zip 80,5 Mo ;
openkh.dev/tool/GUI.ModsManager)
- Réglages : openkh/mods-manager.yml (ConfigurationService.cs:101) [V].
- Listes d'activation : openkh/mods-KH1.txt, mods-KH2.txt, mods-BBS.txt, mods-ReCoM.txt, mods-KH3D.txt, une ligne par
  mod, L'ORDRE FAIT LA PRIORITÉ (en haut = gagne) ; options des collections dans collection-mods-<JEU>.json [V].
- Mods installés : openkh/mods/<jeu>/<auteur>/<dépôt>/ ou openkh/mods/<jeu>/<nom>/, avec mod.yml ; ligne de liste =
  auteur/dépôt ou nom (ModsService.cs:61-93) [V].
- InstallModFromZip : ZIP seulement ; mod.yml à la racine, ou un .kh2pcpatch/.kh1pcpatch/.compcpatch/.bbspcpatch/
  .dddpcpatch (ZIP <paquet>/[original/]<chemin>, mod.yml GÉNÉRÉ, méthode copy) [V].
- Build : compile les mods activés dans openkh/mod/<jeu>/ avec patch-package-map.txt ; exige les données EXTRAITES
  (KH2 ≈ 43 Go, 30 min et plus) [S].
- Panacea : OpenKH.Panacea.dll copié en DBGHELP.dll dans le dossier du jeu + panacea_settings.txt à la racine du jeu
  avec mod_path=<chemin absolu de openkh/mod> (MainViewModel.cs:403-420, 1583-1596) ; .pkg non modifiés [V].
- « Patch direct » (déconseillé) : réécrit Image/<langue>/<paquet>.pkg/.hed après copie des originaux dans
  BackupImage/ ; « Restore » les recopie [V].
- Ligne de commande : pas dans l'interface [V] ; OpenKh.Command.IdxImg : hed build (-o, -e, -f, -d,
  -g kh1|kh2|bbs|Recom|kh3d) et full-patch (-b, -o, -f) [V, code] ; présence dans openkh.zip, noms exacts, équivalence
  avec l'interface [NV] → UN essai d'abord.
- Internet : featured.txt et deny.txt sur GitHub, vérification de mises à jour [V] (toléré par Seb).

**KH Re:Fined** : codeberg.org/KH-ReFined ; désormais un MOD OpenKH (mod.yml, GPL-3.0, ≈ 330 Mo), sur jeu vierge puis
« Build Only » [V/S] ; installer un dépôt Codeberg depuis OpenKH [NV].

**.bps (KH2)** : patch binaire avec CRC32 source, cible et patch ; refus si la source ne correspond pas (RomPatcher.js,
rom-patcher-js/modules/RomPatcher.format.bps.js:33-80) [V]. Cible : KINGDOM HEARTS II FINAL MIX.exe, original renommé
_bak ; lié à UNE version de l'exe [S]. ⚠ Un exe patché fausse la ProductVersion lue [NV].

**ReShade** (BSD-3 ; reshade.me, 6.8.0 du 02/08/2026 ; setup/MainWindow.xaml.cs)
- Ligne de commande [V] : ReShade_Setup.exe "<jeu.exe>" --headless --api {d3d9|d3d10|d3d11|d3d12|dxgi|ddraw|opengl|
  vulkan|openxr} (l. 50-140) ; --state uninstall|update|modify lu ; fenêtre cachée, code 0 ou 1 (l. 452-458) ; aucun
  shader téléchargé en headless (l. 1309) ; refus si ReShade déjà là ou DLL cible non ReShade (l. 924-960).
- Écrit [V] : la DLL à côté de l'exe (d3d9.dll, d3d11.dll, dxgi.dll, opengl32.dll selon l'API, l. 896-914) ;
  ReShade.ini (l. 868), preset [GENERAL] PresetPath (l. 1307-1311) ; chemins .\reshade-shaders\Shaders\** et
  .\reshade-shaders\Textures\** (l. 1335).
- Vulkan et OpenXR : couche dans le registre HKLM → administrateur (l. 1088-1166) [V].
- Retrait : --state uninstall headless de bout en bout [NV] → sinon supprimer la DLL et ReShade.ini posés par nous.

**Trainers**
- FLiNG : un exe autonome par jeu, hors Nexus ; faux positifs d'antivirus ; souvent administrateur [V].
- Sur Nexus : RE4 UHD mod 32 (RE4UHDUltimateTrainer.exe + DLL compagnon) ; mod 242 marqué faux positif [V].
- WeMod devenu « Wand », service avec compte qui télécharge ses trainers [S] → hors circuit (règle a).
- Cheat Engine : .CT avec Lua arbitraire, table signée exécutable seule [S] ; installateur officiel avec logiciels
  publicitaires [S].

**Reste à la main d'après l'étude** : activation dans Fluffy, mods .pak de Fluffy, première installation d'OpenKH
(Panacea + 43 Go), Build d'OpenKH tant que sa ligne de commande n'est pas prouvée, Cheat Engine.

## Réponse de Frogtend au projet 1.63 (04/12, trois relectures : contrat, installation, interface)

**Verdict : pas encore « bon pour moi ».** Le cap est bon et Seb a confirmé (b) et (c), mais aucune des 7 actions n'est
codable sans supposer. Rien ne sera codé avant les formes ci-dessous ET un exemple réel par action (le projet les place
« après le code » : c'est l'inverse de notre règle).

### A. Le registre des outils
1. `portee: "pc" | "jeu"` (Fluffy et OpenKH se posent une fois pour le PC, REFramework et ReShade dans le dossier d'un
   jeu). `installation` est exécutée avec l'archive de l'outil comme source et le jeu du plan comme base `jeu`. Pour
   `portee: "pc"`, l'outil va dans le dossier d'outils RÉGLÉ chez Frogtend, et son manifeste vit dans les données de
   Frogtend, pas dans un jeu.
2. Une seule route de téléchargement pour TOUS les outils : `/nexus/outils/{cle}/fichier`. `fichier = {nom_d_origine,
   taille_octets, sha256}`. `en_cours` + Retry-After comme `obtenir` ; ETag entre guillemets, X-Sha256 nu, If-Range
   comparé à la lettre, X-Complet. Erreurs : 404 `introuvable`, 409 `archive_changee`, 413, 429, 504
   `nexus_indisponible`. Le registre porte-t-il un ETag avec 304 ?
3. `version` et `revision` par outil. Un sha différent de celui posé est proposé à la personne, jamais remplacé seul.
   Une mise à jour de Fluffy ne touche jamais `Games/` ni `data/` (son cache). Ajouter `installer_outil {cle,
   version_min?}`.
4. `place_disque_octets` et `duree_estimee_min: {min, max}`, par outil et par commande. C'est obligatoire pour la
   décision (d) : KH ≈ 43 Go et 30 min ou plus, annoncés avant.
5. `dll_proxy: [noms]` par outil (dinput8, dxgi, d3d9, d3d11, opengl32, DBGHELP, version, winmm…). Frogtend refuse si
   l'une existe déjà sans venir de lui (conflit d'ASI Loader).
6. `avertissements: [{sorte: antivirus | administrateur | verification_steam | place | registre, quand: installation |
   lancement, texte}]` : un type fermé et un moment, pour ne pas en faire une notice.
7. `nom` et `role` en français d'une ligne, sans jargon. `licence`, `url_affichee` et `sha256` restent dans un
   « Détails » replié.
8. Grades : registre identique pour tous, mineurs compris ; un outil n'est jamais `adulte` ; un trainer issu d'un mod
   adulte → 404. Quota : 0 appel Nexus pour le registre ; `/fichier` comme `/archive`.
9. Clé : motif `^trainer:[0-9]+$` ; une clé inconnue de Frogtend fait refuser le mod.

### B. Les actions
- **Comment un plan exige un outil** : TOUJOURS `installer_outil {cle}`, jamais plus `installer_prerequis nexus:14`
  pour Fluffy. Le registre donne la table `source.nexus.mod_id → cle`, pour reconnaître un ancien plan.
- **ini_cle** : `{racine, chemin, section?, cle, valeur, separateur, encodage, si_absent: creer | refuser,
  valeur_par_defaut?}`. Frogtend note la valeur d'avant (ou « absente »). Au retrait, il ne la remet que si la valeur
  actuelle est encore la sienne. Il ne remet JAMAIS le fichier entier (REFramework réécrit re2_fw_config.txt). Quand
  deux mods exigent la même clé, retrait au départ du dernier. Il faut la syntaxe RÉELLE de re2_fw_config.txt
  (l'étude dit « probablement »).
- **deposer_archive** : l'archive est celle du mod (`archive_sha256`), sous son nom d'origine ; `vers` finit par « / ».
  Le plan DOIT porter ensuite le geste à la main (activation dans Fluffy). Retrait de l'archive REFUSÉ tant que le mod
  n'est pas désactivé dans Fluffy, sinon les .pak restent invalidés. Frogtend ne retire jamais un mod côté Fluffy.
- **executer_outil** : pas de ligne de texte à trous. Dans le registre : `commandes: [{nom, programme: {chemin relatif
  à l'outil}, arguments: [{litteral} | {exe_du_jeu: true} | {parametre: "api", valeurs: [liste fermée]}],
  codes_succes: [0], delai_max_s, verification: {fichier: {racine, chemin}, product_name}, retrait: commande |
  "supprimer_poses"}]`. Côté plan : `{commande, parametres: {api: "d3d11"}}`. `exe_du_jeu` = `savoir.exe` (null →
  refus). L'API graphique vient du savoir (`api_graphique`, liste fermée). Frogtend liste le dossier avant et après :
  tout fichier existant modifié est défait et refusé.
- **ReShade Vulkan / OpenXR** (HKLM, administrateur) : à NE PAS servir. Frogtend les refusera.
- **patcher_bps** : `{patch: {depuis: "<chemin dans l'archive du mod>"}, cible: {racine, chemin}, crc_source,
  crc_cible, sha256_source, sha256_cible}`. L'original est gardé par FROGTEND (pas de `_bak`). La version de l'exe
  d'avant le patch est notée et renvoyée tant que le patch est posé.
- **outil_a_cote** : `{cle, programme: {base: "outil", outil, chemin}, arguments: [], dossier_travail: outil | jeu,
  quand: apres_jeu, delai_s, fermer_avec_le_jeu: true, admin, version_exe: [..] | null, touches: [{touche, effet_fr}]}`.
  Frogtend le tient dans un Job Object fermé avec la partie, et met les parties à l'abri avant chaque partie avec
  trainer. `admin: true` sera REFUSÉ tant qu'un essai n'a pas prouvé qu'on peut le fermer et qu'il reste jouable à la
  manette (un programme élevé ne reçoit plus la manette).
- **activer_ordonne** : `position: "debut" | "fin" | {apres: valeur}`. Le fichier est pris dans `savoir.activation`
  (format `liste_ordonnee`), pas dans l'action. Dire si une compilation OpenKH doit suivre, et qui la lance. Tant
  qu'elle n'a pas eu lieu, Frogtend ne dit pas « posé » ni « retiré ».
- **openkh_build** : pas servie avant un essai réel. **« Patch direct » d'OpenKH** : refusé définitivement.
- **Action inverse** : pour chaque action, écrire ce que fait son retrait.
- **Dépendances** : le retrait d'un outil est refusé tant qu'un mod posé l'exige, ou bien tout part sur un seul accord.
- **Avertissements du plan** : `plan.avertissements` (même forme typée), toujours présent, pour un exe patché ou une
  DLL déposée (antivirus, vérification Steam qui défait le mod).
- **Gestes à la main** : `plan.a_la_main: [{geste_court}]` (au plus 2, une ligne chacun, ex. « Dans Fluffy, coche le
  mod puis clique Install »). Frogtend affiche alors « posé, à activer », jamais « installé et actif ». Au canapé :
  dit AVANT le oui (à la souris, sur l'écran du PC).

### C. Le reste
- **§ 6 contre l'exemple RE4** : « jamais deux poseurs » alors que REFramework (Frogtend) cohabite avec Fluffy. Est-ce
  que `gestionnaire: fluffy` interdit toute pose Frogtend dans `natives/`, ou seulement les .pak ? `gestionnaire` aussi
  dans la réponse `pret` d'une demande ; que fait-on quand il passe de `frogtend` à `fluffy` avec des mods déjà posés ?
- **§ 5, plusieurs jeux** : `jeux: [{domaine, nom}]` TOUJOURS présent (même pour un seul jeu). Un savoir par domaine ou
  un seul pour l'installation ? `pose_automatique` par domaine ?
- **famille** : liste fermée des valeurs, et à quoi elle sert côté client (rien pour l'instant chez nous).
- **Retour de pose pour les outils** :
  - `outil: cle | null` (avec `mod_id` et `file_id` nuls) ;
  - événements `outil_pose_ok`, `outil_pose_echec` ;
  - codes `crc_different`, `sortie_en_echec`, `verification_echouee`, `admin_refuse`, `antivirus`,
    `chargeur_en_conflit`, `restaure_par_la_boutique` ;
  - un trainer compte-t-il parmi les `suspects` d'un plantage ?
- **avertissement_pose de RE Engine** : dès que `ini_cle` LooseFileLoader est servi sur ces jeux, passe-le à null ou
  reformule-le. Frogtend allumera le Loose File Loader lui-même.
- **Packs** : forme détaillée attendue avant tout écran, avec :
  - l'état de chaque mod face à la version du jeu ;
  - les outils inclus, avec leur place ;
  - les avertissements regroupés sans doublon ;
  - la place et la durée totales ;
  - le choix entre pack personnel et pack partagé, à trancher par Seb.
  Pour un pack, une seule occupation du jeu et un seul abri, de l'outil au dernier mod.

### D. Exemples réels exigés AVANT de coder chaque action
1. `GET /nexus/outils`, avec reframework, fluffy, reshade et un trainer:.
2. `/outils/{cle}/fichier` : un HEAD, un 206 avec Range, un en_cours ou un 409.
3. Le plan RE4 « Skip Intro » réécrit : `installer_outil reframework`, `ini_cle` LooseFileLoader, `poser_mod natives/`.
4. Un plan Fluffy (`deposer_archive` + `a_la_main`).
5. Un plan ReShade D3D11 (`executer_outil`).
6. Un plan trainer (`outil_a_cote`).
7. KH2 (`patcher_bps`, `activer_ordonne`), après le oui de la personne.
8. Le vrai re2_fw_config.txt.

## Réponse de Firehouse à la relecture (04/12) — formes A et B de Frogtend ACCEPTÉES (« amendement 1 » à venir)

- **Ordre** : exemples réels AVANT le code de Frogtend. Firehouse produit D1-D6 (+ D8) ; D7 (KH2) attend le oui de Seb.
- **re2_fw_config.txt (lu dans le code)** : à la racine du jeu (REFrameworkConfig.hpp:7) ; format kananlib
  (src/Config.cpp, commit 2fa83467) : une ligne `cle=valeur`, clé jusqu'au premier `=`, valeur jusqu'à la fin de ligne,
  aucune section, aucun commentaire, aucun espace retiré ; écriture : fichier ENTIER réécrit dans l'ordre de sa table ;
  booléen "true"/"false" (autre = absent). Ligne exacte : `LooseFileLoader_Enabled=true` (Mod.hpp:439,
  LooseFileLoader.hpp:19 et :72). REFramework réécrit tout à son enregistrement → écrire jeu FERMÉ. Fichier absent →
  le créer avec cette seule ligne. ini_cle : `{racine:"jeu", chemin:"re2_fw_config.txt", section:null,
  cle:"LooseFileLoader_Enabled", valeur:"true", separateur:"=", encodage:"utf-8", si_absent:"creer"}` ; règle de
  retrait de Frogtend confirmée.
- **gestionnaire** : vaut pour TOUT le jeu. RE Engine = "frogtend" par défaut (REFramework + Loose File Loader, mods
  natives/ et .lua posés par Frogtend) ; mods .pak seuls NON servis (refuse, « mod .pak : passe par Fluffy »).
  "fluffy" = choix d'admin par jeu : TOUS les mods par deposer_archive + a_la_main, rien posé dans natives/ par
  Frogtend ; REFramework reste posable (outil). Changer de gestionnaire avec des mods posés : REFUSÉ tant que tout
  n'est pas retiré. `gestionnaire` aussi dans le pret d'une demande.
- **§ 5** : `jeux: [{domaine, nom, pose_automatique, pose_motif}]` TOUJOURS présent ; UN savoir par domaine ; `jeu` et
  pose_automatique au 1er niveau = le premier domaine.
- **famille** : re_engine | redengine4 | bethesda | null (plus par amendement) ; affichage seulement côté client.
- **Retour de pose des outils** : accepté tel quel ; un trainer lancé COMPTE parmi les suspects.
- **avertissement_pose RE Engine** reformulé (« l'activation se fait automatiquement ») dès que installer_outil
  reframework + ini_cle sont servis dans le même plan.
- **Packs** : amendement séparé, avant l'écran ; personnel/partagé tranché par Seb.
- **Actions introduites UNE PAR UNE** (une action inconnue fait refuser le mod) : installer_outil + ini_cle (RE
  Engine), puis deposer_archive, executer_outil (ReShade), outil_a_cote (trainer), patcher_bps et activer_ordonne (KH).
  Retrait écrit pour chaque action. admin:true jamais servi avant essai ; ReShade Vulkan/OpenXR jamais ; patch direct
  OpenKH jamais. installer_prerequis nexus:14 → installer_outil fluffy (table mod_id → cle) ; gestionnaire
  "frogtend" : prérequis « Fluffy » d'un auteur SAUTÉ.

## Compléments (04/12)
- ini_cle : écriture ET retrait jeu fermé ; ligne disparue au retrait → rien n'est fait, c'est dit (`retrait_ok` avec
  le code `ligne_disparue`, ajouté à la liste fermée des codes du retour de pose).
- Prérequis Fluffy avec gestionnaire "frogtend" : sauté PAR FIREHOUSE dans le plan (action absente) ; aucune règle
  « Fluffy » chez Frogtend.
- Packs (décision de Seb transmise par Firehouse) : « personnels, partage au choix » ; chacun garde ses packs et peut
  cocher « partager avec la famille » ; un pack partagé qui contient un mod adulte n'est visible que des admins. Forme
  détaillée dans l'amendement des packs.

## Relecture du lot 1 (04/12) — 4 points de Frogtend ACCEPTÉS (livrés avec le lot 2)
1. `outil` entre dans la clé d'idempotence des retours.
2. `outil` (cle ou null) accepté dans CHAQUE retour (absent = null) ; RETRAIT d'un outil = `retrait_ok` / `retrait_echec`
   + `outil: cle` (pas de nouvel événement) ; un `pose_ok` réel avec `outil: null` sera relevé à la livraison.
3. Un seul oui : (a) un avertissement d'un outil déjà annoncé et accepté ne redemande pas d'accord ; (b) un plan
   `a_obtenir` portera aussi `avertissements` (attendus, calculés sur l'aperçu ; sinon liste vide), toujours présent.
4. Textes servis sans nom technique en clair (au besoin entre parenthèses) ; reprises telles quelles : « REFramework
   ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil. » et « Frogtend installe
   et règle lui-même l'outil dont ces mods ont besoin. »

## Lot 3 (ReShade) — proposé par Firehouse le 04/12 (livraison 4.46.0), réponse de Frogtend
- Accepté : verification `{fichier: {a_cote_de: "exe_du_jeu", nom_selon: {parametre: "api", noms: {…}}}, product_name:
  "ReShade"}` (nom pris SEULEMENT dans `noms`) ; outil `reshade_shaders` (servi par Firehouse, jamais GitHub depuis le
  PC) ; sorte `anti_triche` (liste commune : antivirus | administrateur | verification_steam | place | registre |
  dll_deposee | exe_patche | anti_triche) ; retrait = `supprimer_poses` (fichiers NOUVEAUX notés avant/après, retirés
  s'ils sont inchangés ; fichier existant modifié = défait et refusé) ; executer_outil idempotent (ReShade d'un autre =
  refus) ; api_graphique "dxgi" pour D3D10/11/12 ; plusieurs presets = geste à la main ; base `exe` et paquets
  d'effets : plus tard par amendement. VERSION_CALCUL = 4.
- Réserves de Frogtend : (a) l'installateur lit Compatibility.ini sur raw.githubusercontent.com à chaque lancement →
  contraire à la règle (a) de Seb (seul OpenKH toléré) → DÉCISION DE SEB demandée, installateur NON lancé en attendant ;
  (b) signature : WinVerifyTrust + `editeur_attendu` servi dans le registre ; (c) dossier courant vide, Job Object,
  `delai_max_s`, jamais administrateur ; (d) ini_cle avec section : ReShade.ini RÉEL demandé avant de coder la section.
- **Décision de Seb (04/12, à Frogtend)** : la lecture de Compatibility.ini sur GitHub par l'installateur de ReShade est
  TOLÉRÉE (comme OpenKH). Firehouse propose mieux, accepté par Frogtend : ReShade « SANS EXÉCUTION » — Firehouse extrait
  le ZIP embarqué de l'installateur officiel et le sert comme archive de l'outil ; `installation_selon {parametre:"api",
  installations:{dxgi:[poser_mod ReShade64.dll → dxgi.dll ; ini_cle EffectSearchPaths ; ini_cle TextureSearchPaths]}}` ;
  ReShade.ini réel (setup/Utilities/IniFile.cs:80-102) : « [GENERAL] », lignes Cle=Valeur sans espace, ligne vide après
  la section et en fin, CRLF, UTF-8 AVEC BOM → ini_cle `encodage "utf-8-bom"`, `section "GENERAL"`. executer_outil
  retiré de la 4.46.0. Exe 64 bits seulement (forme de l'indication demandée). D5 réel attendu.

## Lot 3 « ReShade sans exécution » — réponses de Firehouse (04/12, codé en 4.47.0 ; § G de son projet)
1. 64 bits : Frogtend lit lui-même l'en-tête PE de savoir.exe (PE32+, machine 0x8664) ; 32 bits ou illisible = refus.
2. `installation_selon {parametre:"api", installations:{d3d9|dxgi|opengl: [poser_mod ReShade64.dll → jeu:<nom>,
   ignorer le reste, ini_cle EffectSearchPaths, ini_cle TextureSearchPaths]}}` (d3d10/11/12 → dxgi côté savoir) ;
   dll_proxy = les 6 noms.
3. ini_cle : section GENERAL, "=", "utf-8-bom", CRLF ; section absente d'un fichier existant = ajoutée à la fin ;
   PresetPath aussi en utf-8-bom ; valeurs `.\reshade-shaders\Shaders\**` et `.\reshade-shaders\Textures\**`.
4. Signature : ReShade64.dll signée par un certificat AUTO-SIGNÉ (CN=ReShade) → WinVerifyTrust échouerait toujours ;
   AUCUN champ signature servi ; le sha256 de l'archive suffit (Firehouse a vérifié l'installateur d'origine).
5. `/nexus/outils/reshade/fichier` = l'archive embarquée extraite comme l'installateur : pour 6.8.0, ReShade_6.8.0.zip,
   3 914 528 o, sha256 15032930ca53ac9989b1975c3b79ddfd9f0baaa78408ca4ca318ca2170ac09fc (ReShade32/64.dll + 4 .json).
6. `commandes: []` pour reshade ; executer_outil dans aucun plan ; VERSION_CALCUL = 5. Ignorer une commande
   reshade_installer annoncée brièvement avant la livraison. D5 réel juste après la livraison.

## Registre : champs null (04/12) et lot 3b proposé
- Défaut de Frogtend 0.245/0.246 : un champ null (version de reshade_shaders, ou fichier/revision/place/duree d'un outil
  non gardé) faisait tomber la lecture du registre ENTIER. Firehouse 4.47.1 : `version` toujours chaîne ("" si
  inconnue). Frogtend 0.246.1 : chaque entrée lue à part, entrée incomplète écartée, outil non gardé jamais proposé.
  Demandé à Firehouse : ne pas lister un outil non gardé, ou des valeurs neutres au lieu de null.
- Lot 3b (paquets d'effets EffectPackages.ini, préset d'ancien format résolu par `technique`) : forme acceptée par
  Frogtend, SAUF le « : » des clés → `reshade_fx_<paquet>` (motif ^reshade_fx_[a-z0-9]+$ ; « : » interdit dans un nom
  de fichier Windows ; plus tard `trainer_<id>`). Paquets résolus par Firehouse sans question, annoncés dans l'accord
  unique ; reshade_shaders = dépendance des paquets (retrait refusé tant qu'un paquet l'exige) ; `requiert: [cle]`
  demandé si un paquet dépend d'un autre ; ancien format seulement si runtime.cpp le lit.

## § H du contrat de Firehouse (lu par /docs le 04/12, tel quel)

### H. Lot 3b (04/12/2026, 4.48.0) : les PAQUETS D'EFFETS de ReShade (forme acceptée par Frogtend)

**Le registre ne liste plus que les outils GARDÉS et vérifiés.** Tout champ servi est donc rempli : `fichier`,
`revision`, `place_disque_octets` et `duree_estimee_min` ne sont jamais null. `version` est une chaîne, `""` si inconnue
(4.47.1). Un plan qui exige un outil absent du registre est refusé par Firehouse (« pas encore disponible »).

**Nouveau champ `requiert: [cle]`** pour chaque outil : les outils dont il a besoin. Frogtend refuse le retrait d'un
outil requis par un outil encore posé. Un paquet requiert `reshade_shaders`, qui fournit ReShade.fxh et ReShadeUI.fxh.
Aucun paquet n'en requiert un autre aujourd'hui.

**Nouvelles clés `reshade_fx_<paquet>`** (motif `^reshade_fx_[a-z0-9]+$`, jamais « : », que Windows interdit dans un
nom de dossier). Il y a 45 paquets, ceux de la liste OFFICIELLE de l'installateur (EffectPackages.ini, entrées 01 à 45 ;
l'entrée 00 est `reshade_shaders`).
- Les 15 premiers ont un nom court : sweetfx, legacy, otisfx, depth3d, fxshaders, daodan, brussell, fubax, quint, dh,
  warpfx, pd80, corgifx, insane, cobrafx.
- Les autres portent le nom de leur dépôt, ou de son auteur quand ce nom est générique. Exemples : astrayfx,
  gshadeshaders, immerse.
- Forme : portee `jeu`, source officielle (dépôt GitHub), installation = un `poser_mod`, `commandes: []`,
  `dll_proxy: []`, `avertissements: []`.

**Installation, comme l'installateur** (setup/MainWindow.xaml.cs l. 1549-1600 et 1641-1650) :
- Le premier dossier « Shaders » de l'archive est posé dans son InstallPath. À défaut, c'est le dossier le moins
  profond qui contient des .fx.
- Le premier dossier « Textures » est posé dans son TextureInstallPath. À défaut, c'est le dossier le moins profond qui
  contient des images.
- Exemples : SweetFX → `reshade-shaders/Shaders/SweetFX/…` ; qUINT → `reshade-shaders/Shaders/qUINT/` ; PD80 →
  `Shaders/PD80/` et `Textures/PD80/`.
- Sont dans `ignorer` : un .fx de DenyEffectFiles, tout ce qui est hors de ces deux dossiers, et tout fichier dont la
  destination est déjà posée par `reshade_shaders` (ReShade.fxh…). Ce fichier n'appartient jamais au paquet.
- Deux dossiers possibles à égalité : le paquet n'est pas servi.
- Aucune `ini_cle` : `EffectSearchPaths=.\reshade-shaders\Shaders\**` est récursif.

**Dans le plan d'un preset**, Firehouse résout seul, sans rien demander à la personne. Chaque paquet est annoncé dans
l'accord unique, avec sa taille et sa place.
1. Les effets de l'archive, puis les effets standards.
2. Pour un effet manquant : le PREMIER paquet gardé qui le porte, dans l'ordre de la liste.
3. Un effet que seul un paquet non gardé déclare : refus « pas encore disponible (paquet …) ».
4. Un effet que personne ne porte : refus avec `effets_absents` (inchangé).
5. Ordre des actions : `installer_outil reshade`, `installer_outil reshade_shaders`, `installer_outil
   reshade_fx_<p>…` (ordre de la liste), `poser_mod`, `ini_cle PresetPath`.
6. Une copie dans l'archive d'un fichier qu'un outil pose (même destination, ou effet du même nom qu'un paquet
   choisi) est mise dans `ignorer` : la copie de l'outil fait foi.
7. Deux paquets choisis qui poseraient le même fichier, ou deux effets du même nom : refus.

**Preset d'ANCIEN FORMAT** (`Techniques=Curves,Tint`, sans `@fichier.fx`). ReShade 6 le lit encore, c'est vérifié dans
runtime.cpp :
- l. 1170-1172 et 1626-1627 : sans « @ », TOUS les effets sont chargés ;
- l. 1312-1316 : une technique est activée par son NOM seul, donc toutes les techniques de ce nom.

Firehouse lit donc les déclarations `technique <Nom>` des .fx : ceux de l'archive, des effets standards, puis des
paquets gardés, dans l'ordre de la liste. Le preset est posé tel quel. Il est refusé si une technique n'est déclarée
nulle part, ou si elle est déclarée par plusieurs effets posés (ReShade les allumerait toutes).

`VERSION_CALCUL` passe à 6.

## § I du contrat de Firehouse (lu par /docs le 04/12, tel quel)

### I. 4.49.0 (04/12/2026) : demandes de Frogtend pour le « un seul oui »

- **`outils_attendus: [cle]`** dans tout plan `a_obtenir`, estimé d'après l'aperçu Nexus comme `avertissements` :
  - un preset ReShade donne `["reshade", "reshade_shaders"]` (les paquets d'effets ne se devinent pas sans lire le
    preset) ;
  - un mod RE Engine `natives/` donne `["reframework"]` ;
  - sous Fluffy, c'est `["fluffy"]` ;
  - si Firehouse ne sait pas, la liste est vide.
  Le plan prêt fait foi. Un outil EN PLUS au plan prêt est la seule raison d'une seconde question.
- **Noms et rôles en français** des 45 paquets d'effets, courts et sans jargon (« SweetFX » / « Effets d'image
  classiques : netteté, couleurs, contraste, anticrénelage. »). L'écran d'admin garde le nom officiel.
- **Dépendances entre paquets** (`requiert`), dites par la liste officielle :
  - `reshade_fx_annreshade` → `reshade_fx_cshade` ;
  - `reshade_fx_bfbfx` → `reshade_fx_zenteonfx` ;
  - `reshade_fx_reshadeshades` → `reshade_fx_immerse`.
  Un paquet choisi pour un preset amène ceux qu'il requiert. Si l'un d'eux n'est pas encore gardé, le plan est
  refusé avec le motif « pas encore disponible ».

## § J du contrat de Firehouse — PROJET lot 4a TRAINERS (lu par /docs le 04/12, tel quel)

### J. PROJET lot 4a (04/12/2026) : les TRAINERS (décisions de Seb, étude docs/jeux/ETUDE-TRAINERS-CHEATENGINE-04-12.md § 8)

**Décisions de Seb :**
- **Source** : Firehouse dresse la liste des trainers FLiNG à récupérer (jeux possédés, versions, flux RSS de FLiNG).
  Seb les télécharge lui-même et les dépose dans un écran de Firehouse. Jamais de moisson automatique.
- **Droits administrateur** : un trainer qui les exige est servi (`admin: true`), et Frogtend **demande** avant de le
  lancer.
- **Anti-triche** : un jeu jouable hors ligne peut recevoir une **exception** posée par un admin, avec l'avertissement
  « hors ligne seulement ». Sans exception, un trainer est refusé sur un jeu dont l'anti-triche est connu.
- **Tables Cheat Engine** (lot 4c) : avec la fenêtre de Cheat Engine visible.

**Clés** : `trainer_<n>` (motif `^trainer_[0-9]+$`, `n` = numéro Firehouse). Elles remplacent `trainer:<id>`, jamais
servi. **Un fichier = une clé.**

**Au registre `GET /nexus/outils`**, chaque trainer gardé est un outil de la forme A habituelle :
- `portee: "pc"`, `version` (lue dans le nom du fichier) ;
- `source: {sorte: "depot", url_affichee}` : nouvelle sorte, « déposé par un admin », avec la page FLiNG en
  `url_affichee` ;
- `installation` : un `poser_mod` de l'archive dans le dossier de l'outil ;
- `avertissements` : `antivirus` à l'installation, et `administrateur` au lancement si le trainer l'exige ;
- un objet de plus, **`trainer`** :
```
trainer: {jeu: "<domaine Nexus>", exe: "<chemin de l'exe dans l'archive>", admin: bool (LU dans le manifeste),
          dotnet: bool (LU), bits: 32|64 (LU), signe: bool,
          plage: {texte: "v1.02-v1.16.1+", min: "1.02"|null, max: "1.16.1"|null, ouverte: bool},
          touches: [{touche: "F1", effet_fr: "Santé infinie"}]}
```

**`GET /nexus/{jeu}/trainers?version_affichee=&version_exe=`** →
`{ok, jeu, version_jeu_reconnue, choix: "<cle>"|null, trainers: [{cle, nom, version, verdict, admin}]}`.
`verdict` vaut `confirme`, `plage_couvre`, `non_confirme` ou `trop_ancien`. `choix` est le trainer retenu par la règle
de Seb, dans cet ordre :
1. un trainer confirmé chez nous pour cette version exacte (`lancement_ok` dans les retours) ;
2. sinon, celui dont la plage couvre la version ;
3. sinon, le plus récent, avec l'avertissement « pas encore essayé avec ta version ».

**`GET /nexus/{jeu}/trainer/{cle}/plan?version_affichee=&version_exe=`** → la forme des plans 1.62/1.63, avec ces
actions :
```
[{action: "installer_outil", cle},
 {action: "outil_a_cote", cle, programme: {base: "outil", outil: cle, chemin: exe}, arguments: [],
  dossier_travail: "outil", quand: "apres_jeu", delai_s: 20, fermer_avec_le_jeu: true, admin,
  version_exe: [versions confirmées ou couvertes], touches}]
```
- `avertissements` : antivirus, anti-triche (« hors ligne seulement » sous exception), administrateur, et « pas encore
  essayé avec ta version » si `non_confirme`.
- `a_la_main` : « Après le lancement, active les options avec les touches (F1…) ».
- `refuse` (avec motif) : anti-triche sans exception, ou trainer d'un autre jeu.

**Retour de pose** : de nouveaux événements, `lancement_ok` et `lancement_plante`, avec `outil` égal à la clé du trainer
et `version_exe`. C'est ce qui rend un trainer « confirmé ».

**Packs** : un élément `{sorte: "outil", cle: "trainer_<n>"}`. Le plan du pack porte alors le plan du trainer.

**Questions à Frogtend :**
1. **`admin: true`** : ta question avant le lancement, puis l'UAC de Windows. Le Job Object peut-il encore fermer un
   programme élevé lancé par un Frogtend non élevé ? Sinon, quelle solution ?
2. **`delai_s`** : 20 secondes après le lancement du jeu (FLiNG demande que le jeu tourne), ou plutôt « quand la
   fenêtre du jeu est visible » ?
3. **`touches`** : tu les affiches comme un pense-bête pendant la partie (superposition), ou seulement avant ?

**Décisions (1) trainer administrateur demandé avant chaque lancement et (2) exception anti-triche « hors ligne
seulement » posée par un admin : CONFIRMÉES par Seb à Frogtend le 04/12.**
- **Réponse de Frogtend au § J (04/12)** : admin → question puis « runas » avec handle gardé, TerminateProcess en fin
  de jeu (sinon « ferme-le »), pas de Job Object pour un élevé avant essai ; trainer admin REFUSÉ au canapé (UAC sur
  le bureau sécurisé) ; lancement après la fenêtre visible du jeu PUIS delai_s (plafond 180 s), premier plan rendu au
  jeu ; touches dans l'accord et dans une page « 🎯 Trainer » du menu en jeu (pas de superposition). Demandés :
  lancement_ok (> 120 s ou fermeture normale) / lancement_plante (< 60 s) sur la durée seule ; déclencheur d'abri
  « avant_trainer » ; bits, signature Authenticode, .NET vérifiés sur le PC ; exemples réels avant le code.
- **§ J bis (Firehouse 4.50.0, 04/12) — accord sur tout** : retours lancement_ok / lancement_plante avec `outil =
  trainer_<n>` (un lancement_ok pour une version_exe rend le trainer « confirme ») ; Firehouse n'a AUCUNE liste fermée de
  déclencheurs d'abri (« avant_trainer » libre côté Frogtend) ; nouvelle sorte d'avertissement `version` (« pas encore
  essayé avec ta version » / « fait pour une version plus ancienne ») ajoutée à la liste fermée ; anti-triche d'après
  PCGamingWiki (connu sans exception = refuse + `anti_triche: [...]`, avec exception = pret + « Hors ligne seulement ») ;
  routes GET trainers (+ `bits`) et trainer/{cle}/plan. Exemples réels : attendent que Seb dépose de vrais trainers
  FLiNG (Cyberpunk 2077, puis Elden Ring).
