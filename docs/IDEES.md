# Idées notées (à ne pas démarrer avant la fin du lot en cours)

- **Piloter le trainer depuis le menu en jeu** (Seb, 06/12 : « pouvoir gérer les trainers depuis notre ui in game »,
  en craignant un modèle par trainer). À ANALYSER : pas besoin d'un modèle par trainer — Frogtend n'a pas à comprendre
  le trainer, seulement à appuyer SES touches à la place de la personne. Les trainers FLiNG ont tous le même principe
  (une option = une touche ou une combinaison, surtout le pavé numérique avec Ctrl/Alt) et Firehouse sert déjà la
  liste des touches (affichée en lecture dans la page 🎯 Trainer du menu en jeu, quand elle est traduite). Idée : chaque
  option devient un bouton du menu en jeu (manette comprise) qui envoie la touche au jeu (SendInput), puis rend la main.
  À vérifier AVANT : qu'un trainer lancé en administrateur reçoit bien une touche simulée par Frogtend non élevé (UIPI),
  que la touche part quand le jeu a le premier plan (le menu doit s'effacer d'abord), et le format exact des touches
  dans le contrat (combinaisons, touches « basculer » vs « maintenir »). Premier essai : Cyberpunk + FLiNG.
- **Taodbox : refaire toute l'interface pour la version définitive** (Seb, 19/11 : « c'est un prototype l'ui de
  Taodbox, il faudra complètement la revoir en version définitive pour la rendre plus belle »). En attendant (0.212.1),
  seule la taille est corrigée : jaquettes d'après l'écran, réglage « Taille de Taodbox ».
  **La direction voulue par Seb** (19/11, deux captures d'un thème de Big Box en exemple, à s'en INSPIRER sans rien
  recopier : ni images, ni logos, ni mise en page à l'identique) :
  - **choix du système** : une roue VERTICALE de logos de systèmes (à gauche), le système choisi agrandi au centre de la
    roue, flèches haut/bas ; derrière, un **fond propre au système** (la console, ses manettes, une vieille télé) et son
    année de sortie ;
  - **choix du jeu** : une roue verticale des LOGOS des jeux (à droite), la fiche courte du jeu choisi (genres, mode de
    jeu, état), sa jaquette, son résumé ; le fond change avec le système ;
  - **des vidéos qui jouent DANS les écrans du décor** : la vidéo du système ou du jeu est placée dans la télé dessinée
    sur le fond, pour qu'on ait l'impression que le jeu tourne dans cette télé. Il faut donc, pour chaque fond, la
    position de son « écran » (un rectangle, voire un coin incliné) ;
  - à prévoir : d'où viennent les fonds de systèmes, les vidéos de systèmes et de jeux et les logos (Firehouse :
    médias EmuMovies/LaunchBox, contrat 1.6 — vérifier ce qui est déjà servi, sinon une demande dans BESOINS-API) ;
    le poids des vidéos (cache, mode hors ligne) ; la fluidité à la manette avec des milliers de jeux ; la charte de
    Firehouse et ses skins (aucune couleur en dur) ; tout réglable au canapé.
- **Epic : ouvrir directement la fenêtre d'installation** (essai de Seb, 19/11) : `apps/<AppName>?action=install`
  ouvre la bibliothèque d'Epic filtrée sur le jeu (un clic de plus sur « Installer ») ; essayer la forme longue
  `apps/<namespace>%3A<item>%3A<app>?action=install` (celle du lancement), à vérifier avec Seb.
- **Arrêt d'une partie : reconnaître les programmes au dix-millionième de seconde** (expert lancement, 16/11) :
  `processus_de_la_partie` / `descendants` (lancement.rs), qui choisissent ce que « Quitter » et l'arrêt de sécurité
  d'Eden/Eglantine vont TERMINER, comparent encore l'heure de démarrage à la seconde (un numéro repris dans la même
  seconde serait pris pour le jeu). `Suivi` est passé aux heures précises en 0.203.0 : faire de même ici.
- **Micrologiciel PS3 : proposé comme une mise à jour** (Seb, 16/11) : le bouton « 💿 Micrologiciel PS3… » toujours
  affiché prête à confusion (on croit à une mise à jour en attente). Le remplacer par la même logique que les mises à
  jour d'émulateurs : au démarrage, si Firehouse sert une version plus récente que celle de RPCS3, le proposer (taille
  dite) ; sinon un simple état « ✅ à jour (version …) ». Même idée pour le firmware Switch d'Eden/Ryubing et Vita3K.
- **Profils de manette par jeu** (lot 5, Taodbox) : RetroArch a ses « remaps » par jeu, DuckStation et PCSX2 leurs
  réglages par jeu (`gamesettings\`), Dolphin ses profils (`Config\Profiles\GCPad\`).
- **Dolphin et les manettes PlayStation** : Frogtend règle Dolphin sur XInput ; une manette PS4/PS5 n'y marche que
  par Steam ou DS4Windows. Piste : la source SDL de Dolphin (le nom de l'appareil y dépend du modèle).
- ✅ (fait en 0.76.0, bouton Y) **« ⚙ Gérer le jeu » à la manette en Taodbox** (expert interface, 05/10) : Commandes, Émulateur, Figer pendant le
  menu, Plein écran au lancement, Jouer à la manette (jeu fait pour le clavier)… ne se règlent aujourd'hui qu'au bureau (le réglage s'applique ensuite en Taodbox).
- ✅ (fait en 0.77.0) **Manette → clavier** (expert interface, 16/10) : choisir une touche en l'APPUYANT (« appuie sur la touche
  voulue ») plutôt que dans une liste de 70 ; répétition automatique d'une touche tenue (vieux menus qui ne défilent
  que par répétition).
- ~~Wii dans Dolphin~~ → passé dans le plan (lot 4c, profils Wiimote réglés par Seb).

## Cheat Engine : ce que propose le forum « Extensions » (analysé le 02/10, demande de Seb)
Source : https://forum.cheatengine.org/viewforum.php?f=130 (≈ 230 sujets, scripts Lua de la communauté, dont
beaucoup écrits avec l'aide d'une IA : qualité variable). Mécanisme commun : un script `.lua` posé dans le dossier
`autorun\` de Cheat Engine s'exécute à son démarrage. **Règle** : rien n'est téléchargé du forum par Frogtend ; les
extensions retenues par Seb iraient dans SON zip (Firehouse les distribue), après relecture.
- ✅ *Fait en 0.19.0.* **« Lancer avec Cheat Engine » en un clic** (inspiré de *automatic game launcher* et *Auto-Load Corresponding Cheat
  Table On Attach*) : Frogtend poserait SON propre petit script `autorun\frogtend.lua` qui lit un fichier écrit par
  Frogtend (processus du jeu, table à charger) et s'attache tout seul au jeu. Idéal pour les enfants : pas de menu
  « Ouvrir un processus ».
- **Set Memory Region for Emulator** (v1.5.1, 14/08/2026) : reconnaît PCSX2, Cemu, DOSBox, PPSSPP, DuckStation,
  melonDS, DeSmuME, Mupen64/RMG ; règle seul la zone de recherche sur la mémoire du jeu émulé. Rend Cheat Engine
  utilisable sur nos jeux d'émulateurs.
- **Dosbox base finder** : trouve la base de la mémoire émulée de DOSBox (toutes versions) → Cheat Engine sur les jeux
  MS-DOS (Dune !).
- **Serveurs MCP pour Cheat Engine** (*Native Cheat Engine MCP server*, *Simple MCP Server*) : un assistant IA peut
  piloter Cheat Engine. Piste pour l'assistant de Firehouse (actions « cheat » du lot 7), à étudier avec prudence
  (serveur local, droits).
- **Confort** : *Edit CE all forms font size* (texte plus grand : Taodbox/télé), *Compact Mode*, *Table Hotkeys
  Manager* (raccourcis des tables).
- Peu utile pour nous : outils de développeurs (dumpers Unreal/Godot/IL2CPP, assembleur, structures).

- ✅ (fait en 0.79.0) (16/10, expert lancement) MAME : sauver / charger / recommencer depuis le menu en jeu par le même script Lua (un
  fichier de commande lu par le script : `manager.machine:soft_reset()`, `:save(nom)`, `:load(nom)` — à vérifier dans
  luaengine.cpp), plus sûr que des touches (MAME demande un emplacement après Maj+F7 / F7).
- (16/10, expert lancement) MAME : témoin « vivant » (réécrit par Frogtend toutes les quelques secondes ; le script
  relance le jeu s'il cesse de changer) pour qu'un plantage de Frogtend menu ouvert ne laisse pas le jeu en pause.
- (16/10) Vider tout seul `target\debug` quand il dépasse 30 Go (outil de développement, pas Frogtend lui-même).
- (16/10, expert lancement) Manettes Nintendo : une « disposition Nintendo » (A à droite valide) par
  `SDL_GetGamepadButtonLabel`, si Seb la veut ; aujourd'hui le bouton du BAS valide partout (comme Taodbox).
- (18/10, experts, lot 1.14) Petits restes du rattachement : un exemple de fiche réunie dans le mode simulé ; retenir
  un rattachement refusé (cas douteux) pour ne pas relire la nouvelle fiche ni réécrire le journal à chaque
  synchronisation ; un jeu rattaché garde sa fiche locale d'avant (une annexe absente du PC, demandée avec l'ancienne
  `cle`, répond 409 : relire alors la fiche) ; les documents et visuels gardés sous l'ancien numéro restent orphelins
  (à purger avec le lot Médias M4).
- (18/10, expert contrat, lot M4) Petits restes : une jaquette notée « absente » à une taille reste invisible hors ligne
  7 jours même gardée à une autre ; le ménage lit le disque dans une tâche asynchrone (à passer en `spawn_blocking`
  si des milliers d'images) ; le préchargement des fonds de Taodbox (au plus 50 jeux, ~100 Ko chacun) se fait sans
  annonce, suivant le réglage « Fonds et logos » : à confirmer avec Seb pour une connexion limitée (chez sa sœur).
- (18/10, expert contrat, 0.67.1) En mode simulé, les jeux Steam/GOG importés du vrai profil n'apparaissent pas, et
  un import fait en simulé reste dans le cache simulé : le dire dans l'interface du mode simulé, ou refuser l'import.
- (19/10, expert lancement, contrat 1.16) ScummVM n'est pas branché : un jeu ScummVM se lance par son exécutable
  (prêt à jouer) ; s'il passait un jour par un émulateur, `%rom%` doit être le DOSSIER du jeu (`-p "%rom%"`), pas le
  fichier — à faire avec un test avant de promettre ScummVM.
- (0.75.0 : le « prévenir » est fait ; RESTE la conversion `xdvdfs pack`, avec accord et taille annoncée) (19/10, Firehouse) xemu exige une image XISO : prévenir la personne AVANT de lancer un .iso Redump d'un jeu Xbox (la
  `note` du conseil Xbox le dit) ; proposer plus tard une conversion (`xdvdfs pack`) avec son accord. Aucun jeu Xbox au
  stock au 19/10.
- (19/10, expert lancement) La dépendance JavaScript `@tauri-apps/plugin-dialog` n'est plus importée (les fenêtres de
  choix passent par le cœur depuis 0.72.0) : la retirer de package.json au prochain renouvellement des dépendances.
- (19/10, expert lancement, durcissement) Restes mineurs : filtrer les commandes par fenêtre (déclarer les ~130
  commandes dans `build.rs` avec `AppManifest::commands`, puis une capacité `menu-jeu` restreinte — gain faible, la
  fenêtre charge le même code) ; annoncer aussi un lecteur réseau MONTÉ (`Z:`), pas seulement un chemin `\…`, avant
  une recherche d'import (une petite commande « ce disque est-il sur le réseau ? »).
- ✅ (fait en 0.74.1) (19/10, expert lancement, 0.74.0) « 🎨 Image et fluidité » : lire `Video ▸ Disable On-Disk Shader Cache` et avertir
  s'il vaut `true` (« Sans saccades » ne tiendrait plus d'une partie à l'autre), sans y toucher.
- (21/10, Seb, lot C) Une alerte « 🏆 Succès obtenu ! » de Frogtend pendant la partie (Steam, Galaxy, RetroArch
  l'affichent déjà chacun à leur façon) : plus tard, dans un lot à part.
- (03/11, essai de Seb) « Retirer du PC » refusé tant que le dossier des abris de parties n'est pas réglé : pour un
  novice, proposer à ce moment-là un dossier tout prêt (« E:\Abris de parties » sur le disque des jeux) en un clic,
  au lieu de l'envoyer dans Réglages ▸ Emplacements.
- (04/11, Seb + avis lancement) Déplacer un émulateur ou un outil déjà installé vers le nouveau dossier des émulateurs,
  émulateur par émulateur, accord chiffré : renommage sur le même disque, sinon copie vérifiée (contenu) qui recrée les
  dossiers vides et ne suit pas les jonctions ; puis réécrire emulateurs.json, pc.json ▸ emulateurs, les notes
  (langues-posees, rpcs3-compile, eden-contenus), xemu.toml, Eden nand_directory, la jonction PPSSPP ; refus si ouvert,
  partie en cours, Cheat Engine suivi, installation en cours.
- (04/11, relecture lancement) Un abri déplacé à moitié (un fichier en échec) existe dans deux dossiers à la même date :
  la sauvegarde vers Firehouse (sauvegarde.rs:520-529) n'en garde qu'un ; réunir les dossiers de même date.
- (05/11, Seb : vidéo « Tuto Emulation Switch 2 » https://www.youtube.com/watch?v=UXpQFE8CvYo) Émulation Switch 2 : à ce
  jour (relevé 05/11) un fork EXPÉRIMENTAL d'Eden, « Eden-NX2 » (apparu le 29/10, Mario Kart World et DK Bananza
  démarrent mais saccadent ; d'autres forks : Eglantine, nxnative) ; disponibilité contradictoire (sorti / archivé
  après 3 jours), risque de retrait par Nintendo. Frogtend connaît déjà Eden (profils, firmware, contenus) : l'intégrer
  serait proche, MAIS seulement quand (1) une version stable existe à une source officielle ou servie par Firehouse,
  (2) Firehouse sert une plateforme Switch 2 et ses jeux (les jeux ne viennent que de Firehouse). À revoir avec Seb.
  Relevé 05/11 (lovegame.space, mis à jour le 03/11) : l'émulation Switch 2 n'utilise PAS de prod.keys ; eden-nx2 /
  Eglantine chargent un jeu DÉJÀ déchiffré sur une Switch 2 (firmware 23.0.1 : exefs/main décompressé + romfs/) ; pas de
  support dans Eden officiel (PR en brouillon au 01/11) ; 16 Go de RAM, GPU Vulkan 8 Go. Les clés de Seb
  (Bureau\switch 2, vérifiées sans lire les valeurs) ont la forme d'un dump Switch 1 par Lockpick_RCM (mariko/tsec/keyblob,
  master_key 00-16, 170 title.keys) : utiles pour Eden (Switch 1), pas pour la Switch 2.
- (08/11, Firehouse contrat 1.39, Firehouse 3.126.0) `/plateformes` gagne `marque` (Nintendo, Sega, Sony, PC, Arcade,
  MSX…) et `type_machine` (salon | portable | ordinateur | arcade | mobile) ; ordre conseillé : marque, type,
  `date_sortie` ; `fabricant` (souvent l'usine : Switch 2 et Wii sous « Foxconn ») ne doit plus servir à ranger ;
  corrigeables par un admin. Frogtend range aujourd'hui avec des listes en dur (`categories.ts` : Arcade / Consoles /
  Portables / Ordinateurs) et montre `fabricant` dans la fiche système (`systemes.ts:29`) → utiliser `type_machine`
  pour les catégories (listes en dur en repli) et `marque` + date pour l'ordre et la fiche. À proposer à Seb.

- **Suivi d'une partie plus sûr** (08/11, après un test rouge sous charge) : reconnaître un processus par son heure de
  création EXACTE (GetProcessTimes, au 100 ns) plutôt qu'à la seconde, et/ou rattacher la partie à un « job » Windows
  (ses enfants y entrent seuls) : plus jamais un programme étranger adopté par un numéro repris.

- **Émulateur figé après « Quitter »** (08/11, Eglantine daily-20261107 chez Seb ; avis de l'expert lancement) : si
  sa fenêtre « ne répond plus » (IsHungAppWindow, déjà utilisé dans `plein_ecran.rs`) bien après le délai de
  fermeture, une fenêtre maison pilotable à la manette : « Eglantine ne répond plus — Attendre / Forcer la fermeture »
  (Attendre par défaut ; dire que les sauvegardes déjà écrites restent). Avant de forcer : mettre à l'abri le dossier
  des parties de l'émulateur ; ne terminer que les programmes de son dossier. À décider après l'essai de la rc3
  (besoin 44), qui corrige la fermeture.

- **Montrer l'émulateur « alternatif » sur la fiche du jeu** (08/11, contrat 1.40 : le conseil Switch 2 a Lichii en
  alternative, « si un jeu ne passe pas avec Eglantine ») : aujourd'hui l'interface ne lit pas `conseil.alternatives` ;
  il faut passer par ⚙ Réglages ▸ Émulateurs puis choisir l'émulateur pour le jeu. Pour un novice : un bouton « Essayer
  avec Lichii » sur la fiche (installation sur accord, choix pour CE jeu).
- **Visual C++ pour Lichii sur un autre PC** (08/11) : le zip de Lichii porte `vc_redist.x64.exe` (Lichii est compilé
  avec MSVC) ; sans le runtime Visual C++ 2015-2022 x64, lichii.exe ne démarre pas. Venkman l'a (14.51). À faire :
  le détecter (registre, lecture) et proposer de l'installer (droits administrateur : à annoncer, accord de la personne).
- **Parties entre Eglantine et Lichii** (08/11, avis lancement) : deux dossiers `user\`, rien de partagé. Proposer une
  copie unique sur accord (jamais par-dessus), après avoir vérifié sur un vrai jeu que le format est le même.
- **Abris des anciennes versions d'émulateurs** (08/11) : chaque mise à jour d'Eden, Eglantine ou Lichii garde
  l'ancienne version (environ 100 à 200 Mo) dans `.frogtend-sauvegardes` ; rien ne fait le ménage. Montrer leur
  taille et proposer de les retirer (accord, jamais seul).
- **Mises à jour et DLC des jeux Switch 2** (08/11) : `contexte_switch` ne les gère que pour Eden (Switch).
- **Vita3K `--frontend sdl`** (10/11, vu dans config.cpp) : une simple fenêtre qui lance le jeu donné par `-r` et
  se ferme avec lui, sans l'interface Qt (ni accueil, ni liste de jeux). À essayer pour les parties lancées par
  Frogtend : plein écran, pause et manette à vérifier d'abord.
- **lichii-updater.exe** (08/11) : à vérifier dans les sources de Lichii s'il se met à jour seul au démarrage (il
  écrirait hors de Frogtend, et la version notée serait fausse).
- BigPEmu : relever l'empreinte des jeux Jaguar CD (cheat_codes.json les couvre, ReadMe l.28) pour proposer leurs triches dans le menu (noté 11/11, 0.187.0).

- **Relancer puis recharger tout seul (15/11) — ✅ Seb 15/11 : « oui quand cela est possible » → PLAN** : après « 💾 Sauver puis relancer », le jeu repart du
  début ; il faut aujourd'hui faire menu ▸ 📂 Charger. Frogtend pourrait charger seul l'emplacement sauvé dès que le jeu
  est prêt (RetroArch, Jaguar, MAME). À décider par Seb.

- **Zelda lent sous Eglantine (Seb, 15/11) — ⏸ Seb 15/11 : « c'est Eglantine qui bug, t'en occupe pas pour le moment, l'émulation Switch 2 n'est pas totalement au point »** : « le jeu est toujours lent avec Eglantine (Zelda) ». À comprendre : lent
  aussi lancé hors de Frogtend ? (sinon, un réglage posé par Frogtend : pause, turbo, compteur…) ; journal d'Eglantine
  (compilation des shaders, `Shader precache build` vu le 15/11), réglages graphiques. Ne rien changer chez Eglantine
  sans l'accord de Seb.

- **Triches Switch pour Ryubing (lot 5, 15/11) — reporté : pas encore de source de triches Switch.** Ryubing lit
  `<racine>\mods\contents\<jeu>\cheats\<BuildId>.txt` (format Atmosphère, entrées `[Nom]`) et `enabled.txt`
  (ModLoader.cs L740-768) ; il écrit le BuildId de l'exécutable dans son journal (L730) et ignore un fichier qui ne
  correspond pas. À faire quand Firehouse servira des triches Switch : poser au prochain lancement, parties à l'abri
  avant (`menu_jeu::mettre_a_l_abri_fichiers`).
- **Changer de profil pendant une partie** (relevé le 17/11, lot « émulateur seul ») : rien ne l'empêche aujourd'hui pendant une partie ordinaire (seul l'émulateur ouvert seul le bloque) ; la sauvegarde de fin de partie irait alors au mauvais profil. À trancher avec Seb.
- **Ouvrir seul les autres émulateurs** (17/11) : RPCS3 (sans `--no-gui`), Azahar, PPSSPP, RetroArch (pas de liste de dossiers) ; plus tard MAME (`-rompath`), BigPEmu, Cemu.
- **Eden ouvert seul** (17/11) : ne remet pas les choix de mises à jour et DLC en place (il faudrait relire les DLC de chaque jeu) ; seul le lancement d'un jeu le fait. Eglantine et Lichii (Switch 2) pas encore branchés sur les choix.
- **DLC liés entre eux** (Seb 17/11, Zelda BotW) : le Pack 2 (119 Ko, la « clé » du Pass d'extension) et le Pack 1 (1,3 Go, les données) ne marchent qu'ensemble : en éteindre un seul coupe tout dans le jeu. Piste : dans la fenêtre de prudence, dire qu'un jeu peut avoir besoin de tous ses DLC ; repérer un tout petit DLC (quelques Ko) comme « clé » probable.
- **ReShade, DLSS, OptiScaler, DXVK par jeu PC — inspiration : RHI** (Seb 17/11 : https://github.com/rankftw/rhi, « ReShade HDR Installer », C# .NET 8, très actif, 2 638 étoiles). ⚠ Licence **GPL-3.0** : ne JAMAIS recopier son code ni son `manifest.json` (Frogtend deviendrait GPL) ; s'en INSPIRER et réécrire. Idées relevées (étude du 17/11, lecture seule) :
  - **Lire l'exe d'un jeu** (sans risque, petit) : 32/64 bits par l'en-tête PE (`0x3C` → champ machine `0x14C`/`0x8664`) ; l'API graphique par les DLL importées (d3d8/9/10/11/12, vulkan-1, opengl32 ; `dxgi` seul → DX12) ; Unity : `*_Data/boot.config` `gfx-device-type`. Utile aussi pour Cheat Engine (bon nombre de bits), trainers, DXVK. Choix de l'exe : chercher aussi `Binaries/Win64` (Unreal), la personne peut corriger.
  - **Détecter les jeux des boutiques** (lot « jeux des boutiques ») : Steam (registre `SteamPath`, `libraryfolders.vdf`, `appmanifest_*.acf`), GOG (`HKLM\SOFTWARE\GOG.com\Games`), EA (`installerdata.xml`), Ubisoft (`Launcher\Installs`), Battle.net/Rockstar (`Uninstall` + éditeur) — lecture seule, jamais de scan de disque.
  - **ReShade par jeu, réversible** : nom de DLL selon l'API (DX10-12 `dxgi.dll`, DX9 `d3d9.dll`, DX8 `d3d8.dll`, OpenGL `opengl32.dll`) ; un fichier inconnu déjà là renommé `.original` (refus si un `.original` existe) ; registre des installations ; désinstallation qui remet tout ; `ReShadePreset.ini` jamais touché. Vulkan = couche GLOBALE en HKLM + droits admin → à écarter ou annoncer (Venkman calcule pour Firehouse).
  - **Anti-triche** : RHI n'a qu'une liste de 8 jeux et avertit seulement → Frogtend devrait REFUSER par défaut s'il voit EasyAntiCheat, BattlEye, vgk… dans le dossier du jeu.
  - **Source** : RHI lit le HTML de reshade.me sans vérifier ni signature ni empreinte → Frogtend : Firehouse le sert (besoin d'API), sinon reshade.me avec signature Authenticode vérifiée, après accord avec la taille.
  - Plus loin : versions DLSS/Streamline par jeu (original gardé), OptiScaler, DXVK, profils du pilote NVIDIA (admin), paquets de shaders et préréglages, données PCGamingWiki (à faire passer par Firehouse).
- **Eden et les .nsz** (17/11) : Eden v0.2.1 ne lit pas les NCZ (`registered_cache.cpp` `ScanDirectory` : nsp, xci) ; sa branche principale les lit déjà (sauf « solid NCZ ») → à la prochaine version publiée d'Eden, revérifier et lui donner les .nsz. Ryubing 1.3.3 ne les lit pas.
- **Exécuter les plans d'installation des mods (contrat 1.45, 18/11)** : prérequis servis, `regler_emulateur` traduit vers des réglages connus (jamais à l'aveugle), `desactiver_mod`, `a_la_main` seul montré ; et la vision citée par Firehouse (« Frogtend fait tout tout seul, comprend les demandes en langage simple », mods, triches, ReShade) — À CONFIRMER avec Seb et à découper en lots après la fin du lot mods Switch.
- **⚠ Partie restée « en cours » (18/11)** : vue chez Seb (Eden quitté par le menu, 0.208.0) et dans la suite de tests (0.209.0, `jouer_suit_la_partie_et_compte_le_temps` : 26 min, non reproduit seul ni à la relance). Piste : un programme sans rapport pris pour un descendant (numéro réutilisé par Windows, fermeture vue avec ~2 s de retard sans poignée). Repères au journal depuis 0.208.1/0.209.0 (« toujours en cours : <programmes> ») : à relire au prochain cas.
- **⚠ Mise à jour 0.210.0 (18/11)** : l'installeur n'a pas pu écrire frogtend.exe (« Erreur lors de l'ouverture du fichier en écriture ») : un Frogtend ouvert à 15 h 13 (fenêtre « Frogtend », répondait) ; « Recommencer » après sa fermeture a marché. Seb : lancée par ⚙ Options (le bouton), Frogtend s'est bien fermé à la validation. Relevé : le greffon de mise à jour (tauri-plugin-updater 2.13.0, updater.rs L938-979) lance l'installeur puis `exit(0)` — le `relaunch()` de mises-a-jour.ts n'est donc jamais atteint sous Windows ; un NOUVEAU frogtend.exe est né à 15:13:30, son parent déjà disparu ; le journal d'Application de Windows montre une session du Gestionnaire de redémarrage (Restart Manager) à 15:13:05. Cause non prouvée (redémarrage par Windows, ou ouverture par la personne). Pistes : un crochet NSIS (`NSIS_HOOK_PREINSTALL`) qui attend la fin de TOUT frogtend.exe du dossier d'installation avant de copier ; refuser un 2e Frogtend (instance unique) pendant une mise à jour. Si la mise à jour en un clic laisse Frogtend ouvert (ou le relance avant la copie), à corriger (règle « mise à jour simple »).
- **Import automatique, suites notées pendant le lot A (18/11)** :
  - **Filtre « Nouveaux »** dans la ludothèque : retrouver les jeux arrivés seuls au dernier démarrage (le toast dit combien, sans lien vers eux).
  - **Un jeu de Firehouse installé AUSSI par Steam** : Firehouse donne `steam_appid` pour certains jeux, mais rien ne relie aujourd'hui la carte Firehouse et la copie Steam du PC (deux cartes) ; même idée pour GOG et Epic.
  - **Installer un lanceur absent** (Ubisoft Connect, Amazon Games, Epic, Battle.net…) : aujourd'hui Frogtend dit « Ce jeu a besoin du lanceur X, absent de ce PC » et ne télécharge RIEN ; plus tard, le proposer (source officielle, taille annoncée, accord de la personne).
  - **Battle.net : bouton Jouer** : aucune adresse ni ligne de commande prouvée par une source lue (`--exec="launch <code>"`, `battlenet://<code>` circulent, non vérifiés) ; à prouver avant de l'ajouter.
  - **Xbox et GOG Galaxy** : Galaxy note les jeux Xbox par un numéro (`xboxone_1755599316`), Frogtend par le nom de famille du paquet (`Microsoft.MinecraftUWP_8wekyb3d8bbwe`) : un jeu Xbox vu des deux côtés a deux cartes. À relier (le `MicrosoftGame.config` donne `TitleId` et `StoreId`).
- **Connexion repérée dans la fenêtre « Se connecter » de GOG, Prime Gaming et PlayStation (18/11)** (✅ fait pour Amazon/Luna en 0.273.0, `luna.js` mode connexion ; reste GOG et PS Plus) : pour Epic, la fenêtre de connexion fait tourner `epic.js` en mode connexion et l'interface passe à « ✅ Connecté » dès que la boutique montre le compte. Pour GOG, Prime et PS Plus, l'état « ✅ Connecté » ne vient pour l'instant que d'un passage réussi (`faite`, `aucun`, `pas_abonne`) et repasse à « 🔑 Se connecter » sur `connexion` : leurs fenêtres de connexion n'ont pas de script. À faire : un mode connexion pour `gog.js` (`#menuUsername`), `prime.js` (`user-dropdown-first-name-text`) et `psplus.js`, sur le modèle d'Epic (aucun clic, événement `gratuits-connecte`).
- **Relecture des boutiques et disque réseau injoignable (relecture lancement, 18/11)** : `synchroniser_registre` (commandes.rs) tourne hors `spawn_blocking` et appelle `is_dir()` par jeu (noyau.rs `synchroniser_boutique`) : un partage réseau qui ne répond pas peut faire attendre l'échéance de Windows pour chaque jeu, RELECTURE tenu, un fil de tokio bloqué. Aucune donnée perdue. À faire : vérifier la présence des dossiers dans la phase de lecture (déjà en `spawn_blocking`) ou passer un AppHandle pour synchroniser hors du fil.
- **Figer d'office les jeux PC sans anti-triche (Seb 18/11 : « laissons ainsi pour le moment mais notons-le si jamais le cas pose vraiment problème »)** : vu avec Minecraft (Xbox, 0.211.1) — la manette agit sur le jeu DERRIÈRE le menu de Frogtend (un jeu PC lit la manette lui-même). Aujourd'hui « ❄ Figer le jeu pendant le menu » est désactivé d'office, jeu par jeu (décision du 05/10 : jeux en ligne, anti-triche). Piste si ça gêne : figer d'office quand aucun anti-triche n'est trouvé, en gardant le choix jeu par jeu.
- **Vrais titres des jeux Epic (18/11)** : le catcache d'Epic écrit les titres en ASCII (« ? » à la place de ™, é…) ; 21/500 gardent un « ? » chez Seb. Piste : demander à Firehouse le titre par l'id Epic (ou relier la carte à sa fiche LaunchBox), ou relire le titre au manifeste quand le jeu s'installe (déjà fait).

- **Réunir / séparer des copies à la main** (Seb, 21/11, après C4a) : un même jeu possédé sur plusieurs boutiques
  (Steam + GOG, GOG + Epic, Amazon + Steam…) n'est réuni sur une carte que si GOG Galaxy relie les copies (jamais par le
  titre, décision du 21/10). Quand Galaxy ne le fait pas : bouton « 🔗 Réunir avec… » dans le panneau du jeu (choisir
  l'autre carte), et « Séparer » pour défaire une réunion fausse (Galaxy comprise). Retenu par profil, jamais effacé par
  une relecture ; aussi à la manette dans Taodbox (règle des réglages au canapé). À faire APRÈS le lot C4.

- **Lancer sans lanceur, au-delà de GOG** (Seb 22/11 : « comme LaunchBox, on ne passe pas par les launchers ») : pour
  Epic, Ubisoft, Amazon, Xbox, voir jeu par jeu ce qui se lance directement sans protection (Epic : jeux sans EOS ni
  DRM ; Steam : la plupart exigent Steam). À étudier sur documentation avant tout essai.

- **Éditeur de sauvegardes** (Seb 22/11 : « la partie éditeur de save prévue dans Frogtend ») : s'appuiera sur les
  emplacements de parties relevés par le lot S (par jeu : dossier, fichiers, moteur). À concevoir avec Seb après le S.

- **Titres Epic abîmés** (vu le 22/11 pendant le relevé S0) : dans la ludothèque de Seb, « Hogwarts Legacy: L'H?ritage de
  Poudlard » est rangé avec un « ? » à la place du « é » (titre du catalogue Epic mal décodé ; le code connaît déjà les
  « titres douteux » d'Epic). Chercher d'où vient la mauvaise conversion et relire ces titres ; ils partent aussi chez
  Firehouse dans les recherches par titre.

- **Affiches des jeux Steam installés sans image** (vu le 22/11 : TerraTech Legion Demo, appid 3729960) : les deux
  adresses du CDN de Steam (library_600x900.jpg, header.jpg) n'ont rien donné, mais le client Steam a déjà l'image en
  local : `<Steam>\appcache\librarycache\<appid>\<empreinte>\library_600x900.jpg` (aussi library_header.jpg). Lire d'abord
  ce cache (lecture seule, taille plafonnée, hors ligne), puis le CDN ; journaliser l'échec du CDN (sans adresse
  sensible). Enquête : `Noyau::jaquette` (noyau.rs), `image_steam` (boutiques.rs).

- **Les RECOMPILATIONS (« recomps ») dans Frogtend** (Seb 22/11 : « il faut à tout prix », vu sur recomplauncher.com).
  Une recomp = un jeu de console reconstruit en programme PC natif (Zelda 64: Recompiled, Ship of Harkinian, Starship,
  SpaghettiKart, Banjo: Recompiled…), publié par son auteur sur GitHub, qui a besoin de la ROM ou de l'image ORIGINALE.
  RecompLauncher (GPL v3, Tauri, github.com/elripalda/RecompLauncher) ne fournit aucun jeu ; son format ouvert
  `recomplauncher.json` (docs/DEVELOPERS.md) décrit tout : `inputs` (fichier attendu, `dumps` name/size/crc32 pour le
  vérifier), `start` (programme, arguments, env), `prepare`, `saves` (jetons {install} {data} {local} {documents}…),
  `config` / `settings`, Big Picture par `RECOMPLAUNCHER_MODE` / `RECOMPLAUNCHER_PAD`. Idée d'intégration : une recomp
  est un « émulateur » de plus pour un jeu dont Firehouse sert déjà la ROM (le jeu vient toujours de Firehouse ; le
  programme vient du GitHub officiel de son auteur, après accord et taille annoncée, comme un émulateur) ; « ▶ Jouer
  en version PC (recompilée) » à côté de l'émulateur ; vérification de la ROM par `dumps` ; parties via `saves`
  (lot S) ; Taodbox par `RECOMPLAUNCHER_MODE=bigpicture` ; manette réglée dès la 1re partie par `config`. Catalogue :
  à demander à Firehouse (un seul cerveau) plutôt que de lire le site ; ne JAMAIS copier le code GPL de RecompLauncher,
  seulement lire son format documenté. À faire après le lot S (et le C4c), avec l'avis des experts.
- (23/11, essai S4) Options ▸ Sauvegarde : afficher « moins de 1 % » au lieu de « 0 % » quand la place utilisée est faible mais pas nulle (29,3 Mo sur 100 Go).
- (24/11, essai S5) « 📥 Reprendre mes parties » télécharge tout (256 Mo pour Cyberpunk) même quand tout est identique : comparer d'abord le SHA des fichiers du PC à ceux du manifeste (sha256) et ne télécharger que ce qui manque ou diffère ; annoncer alors la vraie taille.
- **Mods Switch : lire le Build ID de l'exécutable installé** (main du jeu, celui que l'émulateur compare) : une entrée de `versions` au même `build_id` vaudrait « compatible » même sans `version_brute` (conseil de Firehouse, 25/11, besoin 53). À proposer à Seb après le lot S.
- **Mods d'un jeu PC périmés après une mise à jour du jeu** (Cyberpunk 2.50, 25/11 : CET 1.35 « Only 2.21 is supported », RED4ext 1.27 plante au chargement d'ArchiveXL, le jeu ne démarre plus) : Frogtend pourrait le repérer (version du jeu contre celle que déclarent les mods ou leurs journaux) et proposer de couper les mods ou de les mettre à jour, avant le lancement. À proposer à Seb.
- **Poser la règle Windows de mise à jour automatique de l'extension « Firehouse DL »** (demande de Seb relayée par Firehouse, 25/11, Firehouse 3.343.0) : valeur "<n>"="<identifiant>;<update_url>" dans ExtensionInstallForcelist sous HKLM\SOFTWARE\Policies (Chrome, Edge, Brave), premier numéro libre, mise à jour de l'entrée du même identifiant, jamais d'écrasement ; droits administrateur et REGISTRE : annoncer et demander l'accord de la personne. Valeurs à lire chez Firehouse, jamais en dur (GET /api/dl/extension/auto, jeton de l'EXTENSION : Frogtend ne l'a pas, et seul /api/jeux/v1/ est publié dehors → une route sous /api/jeux/v1/ est à demander). Après C4c et M2, à valider avec Seb.
- **GOG par le « content system » (voie de gogdl/Heroic)** : fichiers posés directement, mises à jour différentielles, sans administrateur ; mais dépendances, scripts et détection du jeu installé à refaire. Écarté pour C4c-2 (Seb, 26/11 : installeur officiel), à reconsidérer pour les mises à jour.
- **DÉFAUT vu le 26/11 (à corriger dans le prochain lot)** : Seb avait fermé Frogtend, mais le processus restait vivant (démarré à 12:13, fenêtre invisible, rien près de l'horloge) ; il a dû l'arrêter par le Gestionnaire des tâches. Chercher pourquoi la fermeture de la fenêtre ne quitte pas l'application (fenêtre cachée au lieu de fermée ? tâche qui retient la sortie ?).
- **Bonus GOG (idée de Seb, 26/11)** : les « bonus_content » d'un jeu GOG (manuels, bandes-son, artbooks… ; 17 pour Another World au relevé du 26/11) intégrés à Frogtend (fiche du jeu, comme les annexes) ET signalés à Firehouse pour COMPLÉTER SA BASE : Firehouse les télécharge et les garde comme annexes du jeu, utiles en cas de besoin ou pour une version du jeu qui ne vient pas de GOG. À découper avec Seb après C4c-2 (besoin d'API à écrire : comment Frogtend signale un bonus — id GOG du jeu et du bonus, nom, type, taille, jamais de lien signé ni de jeton ; Firehouse télécharge par ses propres moyens ou reçoit le fichier). Rappel : les jeux eux-mêmes des boutiques ne remontent PAS dans le stock de Firehouse (décision de Seb du 29/09) ; ici il ne s'agit que des bonus.
- ✅ **Corrigé en 0.229.1** — **DÉFAUT vu le 26/11** : une version « nature non dite » d'un jeu Switch (MK8D v3.01 SuperXCI) est installée comme un jeu PC (« Qu'est-ce qui lance… ? »). Firehouse a corrigé la qualité (« Jeu — image disque ») et la cause chez lui. Robustesse côté Frogtend : nature NonDite + plateforme d'émulateur + fichiers .xci/.nsp/.iso/.chd/… → par l'émulateur (voir empreintes::nature(plateforme, nom)).
- **✅ Demande de Seb (26/11) : une FENÊTRE DÉDIÉE aux mods d'un jeu** (essai MK8D, 363 mods) : la petite bande de droite de la fiche est ingérable avec plus de 300 mods. Voulu : une page/fenêtre « 🧩 Mods de <jeu> » avec une BARRE DE RECHERCHE et un CLASSEMENT PAR TYPE de mod (le type, l'intérêt et le public sont servis par Firehouse dans la fiche IA de chaque mod, contrat 1.46), tenue au clavier et à la manette (Taodbox) ; la bande de droite ne garde qu'un résumé (N mods, N allumés, musiques) et un bouton pour ouvrir la fenêtre. Vaut aussi pour les mods PC (M2). À faire juste après l'essai MK8D, avant C4c-2 si Seb le veut.
- **Remarque de Seb (26/11)** : la récupération du jeu gratuit de la semaine d'Epic a marché, mais seulement APRÈS s'être reconnecté à Epic. Vérifier que Frogtend DIT clairement quand la session Epic a expiré (« reconnecte-toi à Epic ») plutôt qu'un échec muet, et si une reconnexion silencieuse est possible.
- **Transmedia (contrat 1.58, en service le 26/11)** : afficher sous la fiche d'un jeu « 🔗 Œuvres liées » et « 🌌 Univers » (repliable) ; un jeu lié ouvre sa fiche Frogtend, le reste ouvre la Médiathèque de Firehouse dans le navigateur. Après MK8, C4c-2 et serveurs (ordre de Seb) ; à confirmer avec Seb.
- **Collection (contrat 1.59, en service le 26/11)** : sous la fiche d'un jeu, « 🧸 Dans ta collection : … · chez <proprietaire> : … » (objets du jeu, puis ceux de l'univers avec les personnages) ; un clic ouvre l'objet dans la Collection de Firehouse (navigateur). À faire avec la 1.58, même ordre ; à confirmer avec Seb.
- **Icône près de l'horloge (Seb, 27/11 : « pourquoi pas plus tard »)** : Frogtend réduit dans la zone de notification (suivi des téléchargements et des envois en arrière-plan, Quitter clair). À ne pas confondre avec le défaut du processus resté vivant après fermeture (26/11).

- **Installer Steam par Frogtend** (30/11, SV4) : quand Steam manque et qu'un serveur en a besoin (Palworld), le
  télécharger depuis le site officiel de Valve après un accord avec la taille annoncée (l'installeur demande les droits
  administrateur : à annoncer). Pour l'instant, la carte explique seulement (choix de Seb).
- **Une fiche Minecraft Hikari dans la ludothèque** (02/12, SV5) : pour compter le temps de jeu de Minecraft comme
  celui des autres jeux (aujourd'hui Prism le compte seul ; Frogtend annonce seulement la partie à Firehouse).
- **Un mod de manette dans le pack Hikari** (02/12, SV5) : le pack n'en a aucun ; au canapé Minecraft se joue au
  clavier et à la souris. À proposer à Firehouse/Minecraft (mod côté pack, pas côté Frogtend).
- **Frogtend tape l'adresse du serveur dans le jeu** (30/11, avis de l'expert lancement) : au canapé, la saisie de
  l'adresse et du mot de passe dans Palworld à la manette est le point faible. Piste : clavier à l'écran de Steam
  (Big Picture, non vérifié) ou saisie simulée par Frogtend. À étudier, pas dans SV4.
- (04/12) Images des serveurs gardées par profil : les faire entrer dans le plafond des images et le ménage (serveurs retirés de la liste), comme les jaquettes. Volume faible aujourd'hui.
- (04/12) vignette.localhost sert une vignette déjà gardée par ce profil sans revérifier que le mod est encore dans ses listes (même compte). Risque faible (dossier du profil, oublié au changement de compte) ; à revoir si un mod peut devenir caché pour un même compte.
- (04/12) Fluffy : le retirer au canapé ailleurs que depuis la page des mods d'un jeu (aujourd'hui, après un « Garder », seulement au bureau).
- (04/12) Demander à Firehouse une sorte d'avertissement dédiée `avant_mise_a_jour` (geste à faire avant une mise à jour du jeu), pour ne plus dépendre du texte.
- (05/12) Test intermittent `figer::tests::apres_un_arret_brutal_la_note_relance_le_jeu` (figer.rs:433, « resté figé ») : rouge une fois SOUS FORTE CHARGE (cargo test en même temps que vitest), vert seul 5/5 et vert en suite complète. Piste : délai de 300 ms trop court quand les fils sont suspendus. À analyser.
- (06/12) Mods Epic : une « Vérifier » d'Epic ne change pas la version (seule surveillée) ; un mod qui a remplacé un fichier d'origine de Data (.bsa) serait remis d'origine en silence. Comparer à l'affichage l'empreinte des fichiers « remplacés », comme pour Steam (relevé expert lancement, lot 1.66).
- (06/12) OneDrive « fichiers à la demande » : vérifier chez Seb si Documents / Documents\My Games portent l'attribut point de réparation (0x400) ; si oui, `base_sure` refuserait toute racine `documents_my_games`.
- (06/12) Firehouse : la question « Risque de bannissement » revient sur chaque mod de Cyberpunk (anti-triche inconnu) — le signaler à FIREHOUSE.
- (07/12) Parties du savoir avec la racine `<dossier du jeu>` : un chemin hors du dossier des parties (ex. dossier des parties = sous-dossier bind) est écarté de l'abri (journal seulement). Pas une régression (rien avant 1.66), mais à revoir : garder ce chemin résolu sur le dossier d'installation.
- (07/12) Savoir quel mod a vraiment besoin du chargeur (SKSE64) : aujourd'hui l'avertissement s'affiche pour tout mod du jeu ; à demander à Firehouse (dépendances du mod).

- **Trainer seul et anti-triche vu dans le dossier (08/12, revue 0.256.1)** : un trainer SEUL ne consulte que le plan
  de Firehouse (exception « hors ligne seulement » d'un admin possible), jamais la détection locale ni le savoir
  `present` ; un trainer fourni par un PACK est refusé dès que l'anti-triche est connu, sans exception. À aligner avec
  Seb (le trainer seul vérifie aussi le dossier, ou le pack honore l'exception de l'admin).
- **Attente d'une installation Epic/Steam sans issue visible (10/12, Seb)** : après « ⬇ Installer », la fiche reste
  « ⏳ Epic Games s'ouvre : valide l'installation dans sa fenêtre » jusqu'à 10 min (`DELAI_DEMARRAGE`) sans bouton pour
  renoncer, et Seb l'a vécue comme « bloquée » (Epic en pleine mise à jour, vérification de ses jeux). Pistes : un
  bouton « Ne plus attendre », dire combien de temps l'attente dure encore, et relancer le suivi si le lanceur
  commence plus tard.
- **Nouveau lanceur Epic, suites (10/12, revue 0.258.1)** : (1) choisir le dossier et le format d'Epic UNE fois par
  relecture et le passer aux lectures (installés, catalogue, possédés) ; (2) croiser les possédés avec
  `cache\prodccount\<compte>\library-cache.json` (seulement `appId` et `owned`), le catalogue n'étant qu'un cache
  partagé entre comptes — fichier de compte : à valider avec Seb ; (3) relever la forme d'une DÉSINSTALLATION et d'une
  MISE À JOUR dans `installations.jsonl` / `download\queue.json`, et un eglv2 neuf sans aucun jeu.
- **Test `figer::tests::un_vrai_programme_se_fige_puis_repart` rouge une fois (10/12, livraison 0.258.1)** : « au moins
  un fil suspendu » pendant `npm run livrer` (suite complète, machine chargée) ; vert 3 fois sur 3 seul, et à la
  relance complète. Cause non trouvée (la reprise d'un numéro de processus est déjà écartée par `intouchables`) :
  hypothèse d'un `CreateToolhelp32Snapshot`/`OpenThread` en échec passager. S'il revient : faire réessayer
  `suspendre` dans le test, et journaliser la cause côté code.
- **Page Triches, finitions (12/12, revue 0.258.2)** : au retour du bouton « 🎯 Triches et mods » du panneau, le focus
  ne revient pas sur lui (comme « 🗺 Les boutons ») ; un seul libellé pour la page (« 🎯 Triches et mods » sur la fiche
  et le panneau, « 🧰 Triches et Cheat Engine » dans ⚙ Gérer).
- **Noms des entrées d'une table en français (12/12, essai 0.258.2)** : Cheat Engine montre les noms du fichier .CT
  (« base Pointer », « max stats »…, en anglais), pas les textes retraduits par Firehouse. L'étape 2 (menu en jeu à la
  manette) affichera les textes français de Firehouse ; réécrire les descriptions dans le fichier posé serait le
  modifier (empreinte, « version plus récente ») : à voir avec Seb seulement s'il le demande.
- **Jeu en plein écran EXCLUSIF et menu en jeu au bureau (12/12, relevé sur Kingdom Come Epic, 3 écrans)** : le menu
  prend la main, le jeu se réduit (normal) ; à la restauration, C'EST LE JEU qui se replace sur l'écran 1
  (-1920,0)-(0,1080) alors que son placement mémorisé était l'écran principal (0,0)-(1920,1080) — il fait pareil avec
  Alt+Tab sans Frogtend (vérifié par Seb). Relevé : fenêtre exstyle TOPMOST (0x40008), style 0x14000000. Pistes : (1)
  détecter un jeu en plein écran exclusif (fenêtre TOPMOST qui couvre son écran et se réduit au premier menu) et
  proposer « 🖥 Agrandir sa fenêtre à tout l'écran » (mode fenêtré du jeu) ; (2) après « Reprendre », remettre la
  fenêtre sur son écran d'avant si le jeu l'a déplacée (à essayer avec Seb : un jeu exclusif peut refuser). Essai Seb 12/12 : jeu en FENÊTRE + « 🖥 Agrandir sa fenêtre à tout l'écran » → le jeu reste sur l'écran
  principal ✅, mais se réduit encore pendant le menu (le jeu lui-même, à la perte du premier plan ; « pas grave »).
- **Stick droit = défilement (Seb, 12/12, au canapé sur 🎯 Triches et mods)** : la croix va de bouton en bouton, mais le
  haut d'une page sans bouton (titre, explications) ne s'atteint plus une fois descendu. Seb propose que le stick
  DROIT fasse défiler la page (et les fenêtres maison longues), partout où la manette pilote : Taodbox (Gamepad API,
  axes 2 et 3 dans `taodbox/manette.svelte.ts`) et le menu en jeu (manette lue par le cœur, `osd_manette`).
- **Annexe-fichier ouverte par Windows depuis le menu en jeu (12/12, Seb, Dune)** : « Manuel de Dune » d'Abandonware
  France est une archive `.7z` (2 PDF + Lisez-Moi.txt) ; `annexe_ouvrir` (commandes.rs ~654) la confie au programme
  de Windows → une fenêtre 7-Zip à la souris s'ouvre par-dessus le jeu, même au canapé. Existe depuis le début (pas une
  régression). À décider avec Seb : dans le menu en jeu, ouvrir dans Frogtend (archive décompressée à côté, PDF lu
  dans un lecteur maison pilotable à la manette, .txt lu comme une annexe texte) ; à défaut, ne jamais lancer un
  programme externe depuis le menu (« à ouvrir au bureau »).
- **Signaler les mises à jour disponibles des jeux** (Seb, 13/12 : « firehouse ne signale pas si des MAJ sont disponibles pour les jeux, c'est dommage. Bien sûr ne pas installer en auto, vérifier et prévenir si quelqu'un veut lancer une MAJ »). JAMAIS d'installation automatique : seulement un signe sur la fiche (« mise à jour disponible : 2.5 → 2.51 »). Et quand quelqu'un lance une mise à jour, PRÉVENIR d'abord de ce qu'elle risque : parties à sauvegarder (sacrées, copie avant), mods qui peuvent casser (voir l'idée « Mods périmés après une mise à jour »), table Cheat Engine ou trainer faits pour l'ancienne version. Deux cas : jeux des BOUTIQUES (GOG, Epic, Steam : la version installée se lit sur le PC, la dernière version chez la boutique — à étudier dans leur documentation) et jeux de FIREHOUSE (une version plus récente rangée ou connue : à demander à Firehouse, besoin 85). Cas vécu : Cyberpunk GOG 2.5 mis à jour à la main en 2.51 pour coller à une table Cheat Engine.
- **Lanceur de la boutique au repos avant de poser des mods** (relevé de l'expert lancement, revue MS3c, 15/12) : avant de poser un mod ou un pack, Frogtend vérifie que le JEU est au repos (processus du dossier du jeu, partie du menu en jeu) mais pas que Steam, Epic ou GOG Galaxy sont fermés (`jeu_libre_pour_une_pose`, mods.rs). Pas une régression. **Décision de Seb (15/12) : PRÉVENIR seulement** — si le lanceur du jeu est ouvert, l'accord le dit en une ligne (« Steam est ouvert : évite de lancer une mise à jour pendant la pose ») ; on peut installer quand même. À faire juste après MS3c. **Précision (cadrage de l'expert lancement, 15/12)** : pour GOG, le code REFUSAIT déjà la pose si Galaxy est ouvert (lot M1, 25/11, `refus_gog`), refus qui n'arrivait qu'après le oui. **Décision de Seb (15/12) : « prévenir seulement, partout »** — le refus GOG est retiré, Galaxy ouvert ne fait qu'une ligne d'avertissement comme Steam et Epic.
- **Vraie barre de progression dans la fenêtre d'attente d'un pack** (relevé UI, revue MS3c) : la fenêtre `attente` montre une barre animée sans valeur alors que le pourcentage du téléchargement est connu (`etatProgres`) ; ajouter un `pourcent` facultatif à `attente`.
- **Focus sur « Annuler » pour presque tous les packs conseillés** (relevé UI, revue MS3c) : les relevés réels portent un avertissement « dll_deposee » (ReShade), d'où `focusAnnuler`. Cohérent avec MS3a, à faire valider par Seb pendant les essais de MS3c.
- **Détail du pack : regrouper les « laissés de côté » qui ont la même raison** (essai MS3c étape 3, 15/12, Skyrim Epic) : les 7 mods laissés de côté répètent chacun la même phrase (« Ce mod a besoin du chargeur de scripts du jeu (SKSE)… »). Plus lisible : une seule phrase, puis la liste des noms.
- **Recommandés propose des mods qui ne marchent pas sur la copie** (essai MS3c, 15/12, Skyrim Epic) : le pack laisse de côté SKSE, Address Library, PapyrusUtil… car ils ne marchent pas sur une copie Epic, mais « ⭐ Recommandés » les montre avec « ⬇ Installer ». À voir avec Firehouse (la liste reçoit `?boutique=` : marque-t-elle un mod incompatible ?) avant de coder quoi que ce soit côté Frogtend.
- ✅ corrigé (à livrer) — **Opérations Vortex sur un jeu sans boutique : le jeu lancé n'est pas vérifié par le cœur** (contre-relecture de l'expert lancement, lot LO, 15/12 ; PRÉEXISTANT, hors du lot) : `operer_vortex` (commandes.rs ~14888) n'appelle jamais `jeu_libre_maintenant`, et `jeu_pour_un_mod_avec` rend la main sans relever les processus pour un jeu sans boutique ; seul l'écran grise (verrou « partie »). Correction proposée : `jeu_libre_maintenant` juste après `occuper_si_libre` puis après `abriter_tout_avant_mod`, comme `mod_desinstaller`, avec un test. Corrigé : les deux appels sont posés dans `operer_vortex`, test `operer_vortex_verifie_le_jeu_libre_avant_et_apres_l_abri`.
- **Jeu GOG lancé hors de Frogtend : plus grisé d'avance** (lot LO) : le verrou « partie » n'était lu que pour GOG à cause de Galaxy ; désormais refus « quitte-le d'abord » après l'accord, comme Steam et Epic. Si on veut le grisage d'avance, le faire pour les trois boutiques.
- **Fiche d'une carte de boutique au canapé** (lot ZR1, 15/12) : la carte reliée à sa fiche Firehouse (contrat 1.69) montre « 📄 Voir la fiche » au bureau ; à faire aussi dans Taodbox, à la manette (résumé, triches de la fiche).
- **Relevé `boutiques` pour Xbox et Ubisoft** (lot ZR1, 15/12) : le relevé 1.69 ne montre que Epic, GOG et Steam ; demander à Firehouse une ligne réelle `xboxone` et `uplay` pour vérifier que `id_boutique(source, id)` tombe sur l'id de la carte du PC.
- ✅ corrigé (à livrer) — **Drapeau `catalogue-a-relire` perdu en cas de course** (contre-relecture ZR1, 15/12, IMPORTANT, à corriger juste après la 0.268.0) : l'envoi de la bibliothèque PC (tâche de fond, commandes.rs ~6941) pose le drapeau (bibliotheque_pc.rs ~488) pendant qu'une relecture complète tourne ; la fin de la relecture (noyau.rs ~1004) l'efface sans condition → les nouvelles `boutiques` peuvent manquer jusqu'au besoin 90. Correction : contenu unique (heure en ms) écrit dans le drapeau, lu au début de la synchro, effacé seulement s'il n'a pas changé ; journaliser un échec d'effacement ; test.
- **Purge des copies de sécurité des réglages conseillés** (relecture ZR2, 22/12) : chaque pose et chaque retrait gardent une copie du fichier de réglages d'avant dans `<garde>/reglages-conseilles/copies/`, jamais effacée. Rien ne les purge : à décider avec Seb (garder les N dernières par fichier ? les montrer ?), jamais sans preuve de ce qu'on efface.
- **Moteur 1.63 des outils de mods : une ligne posée par un réglage conseillé peut être doublée** (relecture ZR2, 22/12) : le moteur `ini_cle` des outils de mods (contrat 1.63, `mods_outils`) cherche la clé avec son séparateur LITTÉRAL ; une ligne `sIntro = 0` posée par un réglage (séparateur tolérant) n'est pas retrouvée par un outil qui écrit `sIntro=0` → une seconde ligne. Le contrôle croisé empêche deux VALEURS différentes, pas ce doublon de même valeur. À traiter sans changer le comportement 1.63 des poses existantes.
- **Tests de délai fragiles sous charge (22/12)** : `abri_parties::tests_s3::le_calme_vient_apres_le_delai_sans_ecriture` (< 400 ms) et `commandes::tests_abri_auto::une_copie_lente_qui_avance_n_est_jamais_un_echec` (« bloqué 1 s ») rouges une fois quand la suite a pris 2× son temps (PC chargé), verts seuls et à la relance complète ; comme `lancement::tests::quitter_termine_un_emulateur_reste_en_vie_sans_fenetre`. À rendre indépendants de l'horloge.
- **Toasts Epic en Taodbox** (relecture LU2b-1, 22/12) : `verifierEpic` tourne aussi à l'ouverture du profil (`+layout.svelte` ~103), donc le toast « session Epic perdue » peut sortir en Taodbox en renvoyant à « 🛒 Boutiques », que la manette n'atteint pas (déjà le cas avant LU2b-1). À traiter avec LU2b-4 (rien par-dessus Taodbox) : différer le toast, ou un texte propre au canapé.
- **Passages automatiques Epic et GOG pendant une partie** (cadrage LU2b, 22/12) : ils ne vérifient pas qu'une partie est en cours ; à aligner sur la règle de LU2b-4.
- **Jeu Epic récupéré par Luna absent de la ludothèque** (essai de Seb, 23/12, Unrailed!) : les jeux Epic possédés ne
  sont lus que dans le cache du catalogue du lanceur Epic (`boutiques_pc::catalogue_epic`), mis à jour seulement quand
  le lanceur Epic se synchronise ; Frogtend ne contacte pas Epic pour ça. À cadrer avec LU2b-2 : soit dire après une
  récupération « il apparaîtra quand le lanceur Epic l'aura vu », soit ranger tout de suite une carte « possédé » (comme
  les jeux offerts Epic obtenus ? à vérifier dans `gratuits` ~9939).
- **Interblocage rare des tests des moteurs de jeu** (livraison 0.279.0, 23/12) : dans la suite complète, 8 tests de
  `commandes::tests_moteurs` et `tests_signalement_moteur` sont restés figés 2 h (jamais vu sur les 8 livraisons
  d'avant) ; seuls, ils passent en 2,6 s (3 fois), et la suite relancée est passée. Piste : les tâches et
  `spawn_blocking` sur le runtime global de Tauri (`SIGNALEMENTS_LANCES`, `attendre_signalements`) partagé avec les
  autres tests. À chercher ; en attendant, `livrer` gagnerait une limite de temps par test. Journal gardé :
  `D:\temp-tests-frogtend\livrer-0.279.0-fige.log`.
  **Revu le 27/12 (livraison 0.282.0)** : mêmes tests figés (moteurs + signalement), binaire de test coupé puis
  livraison relancée ; journal `D:\temp-tests-frogtend\livrer-0.282.0-fige.log`. Deux fois en 4 livraisons : à
  traiter dans un prochain lot (après Steam).
  ✅ **Corrigé en 0.289.1 (30/12)** : auto-interblocage des gardes `SignalementEnCours`, `DemandeParties`, `AbriEnCours`
  (`then_some` lâchait la garde refusée sous le verrou encore tenu) ; limite par test dans `scripts/tests.mjs`.
- **Page des offres Prime coupée à gauche** (capture de Seb, 23/12, 0.279.0, skin de Noël) : le texte de la page
  `/boutiques/luna` déborde à gauche de la fenêtre (« es jeux offerts… », « iste lue… », « ien à récupérer… ») ; les
  boutons et la carte aussi sont collés au bord. Marge ou défilement horizontal de la page à vérifier.
  Même défaut sur 🛒 Boutiques (capture du 26/12, skin de Noël) : la ligne sous « Mes boutiques » commence par
  « es jeux installés… ».
- **Restes de la relecture de 0.281.0** (26/12) : (m5, ancien) le focus se perd quand « Obtenir » devient « ✅ Dans
  ta bibliothèque » — le replier vers « Tout obtenir » ou la carte suivante ; (L2) `w.close()` est asynchrone :
  `remove_dir_all` du profil supprimé peut encore buter sur le dossier WebView2 d'une page cachée (attendre la
  fermeture) ; (m-e) course très courte entre relevé et vérification lancés au même instant sur deux fils (l'interface
  les sérialise déjà) ; Taodbox : repère discret « Epic demande une confirmation : à faire au bureau » si le clic
  automatique de 0.282.0 échoue ; la case « Les obtenir tout seul » n'existe pas au canapé (écart ancien, à trancher
  par Seb).
- **Test sensible à la charge** : `src/lib/mods/PageModsPc.test.ts` a eu 2 échecs dans un vitest complet lancé
  pendant `cargo test` (26/12) ; seul, 74/74 trois fois. À rendre indépendant du temps.
- **Mise à jour des jeux Steam en panne** (capture de Seb, 26/12) : le journal répète depuis sa 26e ligne (mi-décembre)
  « import Steam (connexion) : pas de jeton (connecte-statut-200-pas-json) » ; la page dit « Steam a changé sa
  page ». La boutique répond 200 sans JSON alors que Steam se dit connecté : relever la nouvelle forme (documentation
  et code de référence d'abord), après la 0.281.0. Les jeux Steam déjà là restent dans la ludothèque.
  **Cadrage du 27/12** : depuis début décembre, Steam ne donne plus `webapi_token` aux pages (`ajaxgetasyncconfig`
  rend de l'HTML) ; correctif des projets libres : le jeton JWT du cookie `steamLoginSecure` (store.steampowered.com).
  **Seb (27/12, formulaire)** : OUI, Frogtend peut relire la valeur de CE SEUL cookie, en mémoire seulement (jamais
  écrite, affichée ni journalisée), comme en 0.215 (décision C2). Non vérifié : que `GetOwnedGames` accepte ce
  jeton (premier essai réel avec Seb). Cadrage : `scratchpad/cadrage-steam-panne.md`. → lot 0.283.0.
- **Restes de la relecture de LU2b-4a** (0.280.0, 23/12) : (M3) le drapeau global de fermeture GOG peut être pris par
  la page d'un ancien profil (course étroite) ; (M4) au changement de profil, les pages de connexion Galaxy, ajout de
  compte GOG, Prime et Steam ne sont pas fermées (pour Galaxy, lever aussi le drapeau d'arrêt de la lecture) ; (M6)
  `verifierEpic({ programme? })` garde une option facultative ; (M7) une page Epic montrée (captcha) n'arrête pas la
  chaîne : PS Plus ou GOG peuvent montrer leur page par-dessus.
- **Jeu offert Epic déjà pris, montré « Obtenir »** (Seb, 28/12, Monument Valley 3) : pris la veille, mais tant que la
  connexion Epic était expirée la carte disait « Obtenir » et le passage de 10:21 a tenté de le récupérer
  (« Connexion ») ; « Dans ta bibliothèque » n'est revenu qu'une fois reconnecté. Croiser avec la ludothèque Epic déjà
  importée (même déconnecté) avant de proposer « Obtenir » ou de compter le jeu comme « à récupérer ».
- **« Sign in » suffit à reconnecter Epic** (Seb, 28/12 15:10) : la fenêtre « Confirmer mon compte Epic » s'est ouverte
  sur la boutique (anglais, « Sign in ») ; un clic sur « Sign in » a reconnecté sans repasser par la carte (Epic se
  souvient du compte). Piste pour la 0.285.0, à comparer avec le relevé de structure de la carte.
- **Outillage plus rapide (accord de Seb, 29/12)** — ✅ MESURÉ le 29/12 : `cargo-nextest` 62 s contre 53 s pour
  `cargo test` (plus lent sous Windows, non retenu) ; `rust-lld` 27 s contre 27 s (aucun gain, non retenu) ;
  `debug = "line-tables-only"` déjà en place ; compilation finale LTO thin + 16 unités : 13 min 10 → 5 min 31, exe
  37,8 Mo au lieu de 34,9 Mo → RETENU (Cargo.toml). Reste : regrouper plusieurs corrections par version.
- **⚠️ PS Plus : mauvaise catégorie** (Firehouse, 29/12 17:20) : `PAGE_PSPLUS` (catégorie b3915b25…) = 2 603 articles
  en PROMOTION PAYANTE, pas les jeux du mois. Aucun achat possible (le script ne clique que « Ajouter à la
  bibliothèque ») et jamais lancé chez Seb (`psplus: false`, `psplusDernier: 0`). À FAIRE dans la prochaine version :
  retirer bouton + case PS Plus jusqu'au contrat 1.81 (source publique `playstation.com/fr-fr/ps-plus/whats-new/`, bloc
  `monthly-games`, servie par Firehouse, `abonnement = essential`) ; ne jamais ouvrir une fiche hors de cette liste.
- **Question du partage Prime au canapé** (0.286.0) : posée seulement au bureau (🛒 Boutiques), pas sur
  `/boutiques/luna` dans Taodbox ; sans « oui », rien ne part. À ajouter au canapé.
- ✅ **(fait en 0.287.0) 🛒 Boutiques : une rubrique par boutique** (Seb, 29/12, captures de la 0.286.0) : la page n'est pas assez claire.
  Epic n'a pas de rubrique à lui : ses jeux offerts sont dans la rubrique générale « 🎁 Jeux offerts », alors que
  PS Plus, Amazon, Steam et GOG ont chacun la leur. À faire : une carte par boutique (Epic, PS Plus, Amazon Prime,
  Steam, GOG…), chacune avec son en-tête, son état de connexion, ses boutons et ses jeux offerts, bien séparées ;
  « Mes jeux installés » à part. Même ordre et même forme au canapé (Taodbox). Avis de l'expert UI avant de coder.
- **✅ Répondu par Seb le 30/12 : suffisant, et originaux confirmés dans `<jeu>\Frogtend\patchs_kh\`** — ~~Question pour Seb (patchs KH, 30/12)~~ : la liste des patchs posés sur un jeu est COMMUNE au PC (les fichiers du jeu le
  sont). Pour un patch réservé aux adultes posé par un admin, elle garde son identifiant et son empreinte (jamais son
  nom), lisibles par les autres profils du PC. Suffisant, ou faut-il cacher aussi l'empreinte (au prix de ne plus
  pouvoir vérifier ce patch depuis un autre profil) ? Et : les originaux KH sont gardés dans `<jeu>\Frogtend\patchs_kh\`
  (ta décision du 22/12) et non dans les données de Frogtend (ta règle du 21/10) — à confirmer.
- **🔎 Taodbox : recherche, tri et filtres (Seb, 30/12)** : « c'est pénible dans Taodbox il n'y a pas de recherche, pas de
  choix de tri ou de filtre » — il n'a pas retrouvé KH (installé) dans la grille Windows, longue, où les jeux installés
  passent avant les « À installer ». À faire à la manette : recherche par le clavier virtuel (comme « Trouver des mods »
  au canapé), tri (nom, récemment joué, ajouté), filtres (installés / à installer, boutique). Avis de l'expert UI avant
  de coder. À caser après le lot en cours, avant la bêta si Seb le veut.
- **☁ Fichier « en ligne seulement » (OneDrive) : proposer de le rapatrier (essai KH, 30/12)** : un mod qui remplacerait
  un fichier « en ligne seulement » est refusé (juste : Frogtend ne met jamais de côté ce qu'il ne peut pas lire). Mieux
  pour un novice : proposer, après un accord, de rapatrier CE fichier (ou son dossier) puis de reprendre, pour tous les
  jeux. Cas réel : `Documents\My Games\KINGDOM HEARTS HD 1.5+2.5 ReMIX\scripts\` (vieux scripts de 2025, sous OneDrive).
- **🏷 Deux versions d'un même mod gardé (Seb, 30/12)** : « MP Cost Reduction » apparaît deux fois (archive 1.1 et script)
  sans dire ce qui les distingue → demander à Firehouse un libellé parlant (« version script, avec LuaBackend »…).
- **0.294.0 (Seb, 31/12)** : « 📦 Installer les deux » aussi sur la ligne du pack dans la liste, pas seulement dans le panneau de droite (Seb ne l'a pas trouvé sans aide). Même chose au canapé.
