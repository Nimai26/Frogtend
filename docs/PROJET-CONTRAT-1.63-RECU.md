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
