# Frogtend — plan en lots

> Proposé le 29/09/2026, **à valider par Seb**. Un lot se termine (tests verts, version livrée, notes de version)
> avant que le suivant commence. Les idées en cours de route vont dans `docs/IDEES.md`.

## Décisions déjà prises (Seb, 29/09/2026)

> ⚠ **Règle « pas de pieuvre » (Seb, 02/10, non négociable).** Frogtend ne s'éparpille JAMAIS sur le disque :
> - **les jeux** vont dans les dossiers de jeux définis dans les réglages (⚙ Options ▸ Emplacements), et nulle part
>   ailleurs — sauf les jeux PC des boutiques officielles, qui restent dans les dossiers de Steam, Epic, GOG… ;
> - **les émulateurs** vont dans le dossier des émulateurs défini dans les réglages ;
> - **tout ce qui sert à UN jeu installé reste avec lui** : ses médias (jaquette, fiche, manuel, documents) **copiés
>   en local** pour l'affichage hors ligne, ses dossiers mods, triches (cheats), etc. — dans son dossier
>   d'installation ;
> - **les outils et ajouts** (Cheat Engine et tout autre) s'installent dans un dossier défini dans les réglages, jamais
>   ailleurs ;
> - « C: » dans DOSBox = le lecteur VIRTUEL de DOSBox, monté sur le dossier du jeu ; jamais le C:\ de Windows.
> Avant d'écrire où que ce soit : est-ce dans le dossier du jeu, ou dans un dossier défini dans les réglages ? Sinon,
> on ne l'écrit pas.
>
> **Décisions de Seb (02/10) pour l'appliquer :**
> 1. Jeu Firehouse installé : tout ce que Frogtend ajoute va dans **`<dossier du jeu>\Frogtend\`** (`medias\`,
>    `mods\`, `triches\`), séparé des fichiers du jeu. Les médias de jeux déjà installés sont migrés (copie
>    vérifiée, puis l'ancienne copie de `%APPDATA%` retirée).
> 2. Import de ROM : **la personne choisit** — les **laisser où elles sont** (le dossier est alors **ajouté
>    automatiquement aux sources (emplacements) du système** dans les réglages) ou les **copier** dans l'emplacement
>    du système (taille et place annoncées ; jamais déplacées : rien ne s'efface). Leurs médias vont dans
>    `<source>\Frogtend\<titre>\`.
> 3. Les **abris de parties** (copie avant retrait d'un jeu) vont dans un **nouveau réglage « dossier des abris »**
>    (⚙ Options ▸ Emplacements) ; ceux déjà dans `%APPDATA%\Frogtend\sauvegardes` sont migrés (copie vérifiée).
> 4. **Cheat Engine et les outils** (trainers, gestionnaires de mods…) vont dans un **nouveau réglage « dossier des
>    outils »**, séparé du dossier des émulateurs.
> **✅ 0.30.0** : médias des jeux du PC dans `<jeu>\Frogtend\medias` (importés : `<dossier>\Frogtend\<titre>\medias`),
> migrés au démarrage (copie vérifiée, puis l'ancienne retirée ; un disque absent attend) ; abris dans le réglage
> « dossier des abris » (sans lui, retirer un jeu qui a des parties est REFUSÉ ; anciens abris rangés à son réglage,
> lecture des deux endroits en attendant, la plus récente l'emporte) ; Cheat Engine et outils dans « dossier des
> outils » ; copie avant mod dans `<jeu>\Frogtend\copies\` ; le dossier `Frogtend` d'un jeu n'est jamais pris pour
> des parties ; import : « laisser » (source ajoutée aux emplacements du système) ou « copier » (pistes .cue/.m3u/.gdi
> et CHD MAME compris, place vérifiée, jamais par-dessus, originaux gardés). Les triches des émulateurs restent dans le
> dossier de l'émulateur (dossier des émulateurs : c'est là qu'ils les lisent).
> ⚠ Trouvé chez Seb (lecture seule, 02/10) : `%APPDATA%\com.frogtend.app` (8 Mo) et `com.frogtend.appmedia` (**3,1 Go**
> de packs de médias NES EmuMovies), datés de **mars 2026** : un ancien essai, pas le Frogtend actuel. **Supprimés à la
> demande de Seb (02/10)**, après vérification (aucun programme ouvert dessus ; 15 fichiers, 3,3 Go).
> Restent dans `%APPDATA%\Frogtend` : les données de Frogtend LUI-MÊME (profils, réglages, caches du catalogue et
> des skins, connexions des boutiques par profil, références de manettes) — rien qui appartienne à un jeu.

- **Pile : Tauri 2.** Cœur en Rust (processus, fichiers, téléchargements, coffre Windows) et interface en
  **Svelte 5 + Vite + TypeScript**.
- **Identifiant de l'application** : `fr.hikari-no-sekai.frogtend` (définitif).
- **Dépôt** : https://github.com/Nimai26/Frogtend (public, licence Apache 2.0). Les **mises à jour** sont publiées
  dans les « releases » GitHub de ce dépôt : un installateur et un `latest.json` signés.
- **Pas de certificat de signature de code** : à la première installation, Windows affichera « éditeur inconnu ».
  C'est accepté. Les mises à jour, elles, restent signées par la clé propre à Tauri.
- **Profils protégés par un code PIN** (stocké sous forme d'empreinte, jamais en clair).
- **Charte graphique de Firehouse et ses skins** (`docs/CHARTE-GRAPHIQUE.md`) : tous les skins de Firehouse sont
  proposés (44 aujourd'hui). Ils sont téléchargés depuis Firehouse et gardés en cache, jamais recopiés. Le skin par
  défaut est celui que la personne a choisi dans Firehouse. Les cinq outils maison (Confirmer, Demander, Choisir,
  Informer, Toast), les composants et le ton suivent la charte.
- **Beaucoup d'éléments modifiables dans l'interface** (exigence de Seb). Voir « Personnalisation » plus bas.
- **Deux façons de piloter** (Seb, 29/09) : **Frogtend** (le mode bureau) se pilote **au clavier et à la souris**,
  comme une application normale ; **Taodbox** (le mode canapé) se pilote **à la manette** de préférence. Le bureau
  n'a pas à être pensé pour la manette, seulement à rester utilisable au clavier (focus visible, Tab, Entrée, Échap).
- **Frogtend n'est pas lié à Venkman.** Il s'installe sur n'importe quel PC Windows 10/11 par un **installateur**
  (NSIS, par utilisateur, sans droits administrateur ; WebView2 installé s'il manque). Il **se met à jour** lui-même
  par des mises à jour **signées**. Rien ne suppose une machine, un disque ou un réseau précis.
- **Adresse de Firehouse** réglable dans les options. Par défaut : `https://jeux.hikari-no-sekai.fr` (publique, HTTPS, ne publie que l'API jeux ; décision de Seb le 29/09, qui remplace `core.`). HTTPS obligatoire hors du réseau local.
- **Plusieurs profils** sur un même PC : chacun a son jeton (dans le coffre Windows), son cache, ses sauvegardes et
  ses réglages. Rien n'est partagé entre profils de ce qui vient de Firehouse.
- **On part de zéro** : pas d'import de LaunchBox.
- **Manettes** de la famille : Xbox (360 et suivantes), PS4, PS5, Switch Pro, 8BitDo, génériques. Les profils des
  émulateurs visent la manette XInput standard (§ 4 bis du brief), avec un profil « physique » possible à côté.
- Les essais en streaming (Sunshine + Moonlight) auront lieu plus tard, quand on pourra lancer des jeux.
- **« On complexifie le code pour simplifier l'utilisation »** (Seb, 30/09). Le but : que tout le monde, **même un
  enfant**, profite de tout sans jamais passer par les menus compliqués des émulateurs. Frogtend fait le travail
  (réglages, manettes, disques, triches…), la personne n'a qu'un menu simple, le même partout (voir le lot 4 ter).
- **Souplesse des émulateurs** (Seb, 30/09) : jamais un seul émulateur ou cœur imposé. Chaque système peut en avoir
  **plusieurs** (dont plusieurs cœurs RetroArch), avec **un par défaut pour le système**, **un par défaut par jeu**
  (différent de celui de la console), et un **choix au lancement** (« ▶ Jouer avec… »). Réglable facilement depuis
  l'interface du système (⚙ Options ▸ Émulateurs) et du jeu (⚙ Gérer le jeu ▸ 🕹 Émulateur). ✅ fait en 0.10.0.
- **Les réglages de référence de Seb** (30/09) : au fil du temps, Seb peaufinera lui-même des réglages dans les
  émulateurs (profils de manette, options…) pour qu'ils deviennent ceux **par défaut** de Frogtend. Frogtend doit
  donc savoir **reprendre un réglage fait par Seb** et le livrer à tous, sans que personne ait à le refaire.

## Outils présents sur Venkman (vérifié le 29/09)

git 2.51, Node 24.11, pnpm 10.32, Rust 1.94 (stable, MSVC), Visual Studio Build Tools 2022, WebView2 153.
**Rien à installer en global.** Les dépendances du projet restent dans le projet (`node_modules`, `target`).

> ⚠ **Règle « réglé à l'installation » (Seb, 08/11).** Tout émulateur que Frogtend installe ou lance est réglé SEUL
> pour la personne : **la manette** (XInput standard, joueur 1) et **la langue en français** (d'après Windows), sauf
> indication contraire — « le même principe que RPCS3 ». Jamais par-dessus un choix fait par la personne.
> État au 08/11 : manette réglée pour RetroArch, DuckStation, PCSX2, Dolphin, RPCS3 ; langue pour RPCS3 seulement.
> Eden/Eglantine : en cours (0.164.0). Restent à passer en revue : DOSBox Staging, PPSSPP, Xenia, xemu, Cemu, Azahar,
> Vita3K, mGBA (et la langue de DuckStation, PCSX2, Dolphin, RetroArch).
> **Rappel de Seb (08/11, après Lichii, réglé seulement à la 2e partie) :** « frogtend DOIT configurer TOUS les
> émulateurs avec les langues, touches, etc. à chaque nouvelle installation. C'est très important pour être users
> friendly. Également il doit avoir son image des touches dans le menu. » → pour CHAQUE émulateur : manette, langue,
> bouton du menu de Frogtend, dès la PREMIÈRE partie d'une installation neuve (fichier de config pas encore créé),
> et son schéma « 🎮 Boutons » dans le menu en jeu. Testé sur une installation neuve à chaque fois.
>
> ⚠ **Tout ce que l'émulateur propose, dans le menu en jeu (Seb, 11/11, après l'essai de BigPEmu 0.184.0 : « pas de
> quick save et load, pas de touche non plus en raccourci, pas d'option pour shaders, pas de code triches […] quand un
> émulateur propose ce genre de chose et que c'est possible, il faut à tout prix que ce soit systématiquement inclus
> dans notre menu »).** Pour CHAQUE émulateur : sauvegarde et chargement rapides (avec leur raccourci), effets d'écran
> (shaders), codes de triche, et le reste de ce qu'il offre, dans le menu de Frogtend dès qu'il le permet ; relevé
> AVANT de livrer une fiche ; ce qui est impossible est dit à Seb avec sa raison. Audit de tous les émulateurs à faire
> (colonnes « États rapides », « Effets d'écran », « Triches » dans AUDIT-REGLAGES-EMULATEURS.md).
> Les raccourcis manette de sauvegarde rapide de Frogtend (Vue + LT sauver, Vue + RT charger, déjà décidés et montrés
> sous l'image de la manette) valent pour tout émulateur dont le menu sait sauver/charger.
> **Menus normalisés (Seb, 11/11, après BigPEmu 0.185.0 sans les emplacements) :** « quand cela est possible nos menus
> et actions doivent être normalisés ; ils sont différents uniquement quand des fonctions sont indisponibles sur
> certains émulateurs ». Référence : le menu de RetroArch (SNES) — sauvegarde/chargement rapides ET choix de
> l'emplacement (0 à 9), effets, triches, capture.
>
> ✅ **Décision de Seb (15/11)** : au clavier, des touches par défaut pour sauver et charger : Ctrl + Maj + F5 et Ctrl + Maj + F9 (modifiables) ; rubrique « ⚡ Raccourcis en jeu » après Émulateurs.
> ⚠ **Raccourcis réglables (Seb, 11/11) :** « ce sera cool que ce soit les réglages par défaut, mais qu'il y ait une
> rubrique dans les options pour définir les raccourcis manette ET clavier, et qu'ils restent tout de même à jour dans
> le menu des manettes ». → une rubrique des Réglages : les raccourcis de Frogtend (menu, sauvegarde et chargement
> rapides…) à la manette ET au clavier, ceux d'aujourd'hui par défaut ; l'image « 🎮 Les touches » du menu en jeu
> montre toujours les raccourcis réellement réglés. À faire après les états/effets/triches de BigPEmu.
>
> ⚠ **Relancer pour appliquer, et Reset partout (Seb, 12/11, après l'effet BigPEmu validé) :** « pour tout émulateur
> le supportant, un truc qui dit quand un restart est nécessaire, demander de confirmer et on restart auto pour la
> prise en compte des modifications ; en plus de quitter, un bouton reset éventuellement ; comme toujours normalisé
> avec tous les systèmes compatibles ». → (1) un réglage qui ne vaut qu'au prochain lancement (effet, triches de
> BigPEmu, compteur d'images de RPCS3…) propose « 🔄 Relancer maintenant », avec confirmation (la partie non
> sauvegardée serait perdue : proposer une sauvegarde rapide d'abord quand l'émulateur en a) ; Frogtend quitte
> proprement et relance le même jeu. (2) « Recommencer » (Reset) dans le menu pour TOUS les émulateurs qui le
> permettent (déjà : RetroArch, DuckStation, Dolphin, PCSX2, MAME, DOSBox Staging ; BigPEmu : son action « Reload
> Image » à relever ; les autres à l'audit).
>
> ⚠ **Mises à jour des émulateurs (Seb, 08/11, après l'essai de la 0.167.0 : « les mises à jour ont l'air bonnes et
> faites »).** (1) **L'avancement se voit** pendant une mise à jour lancée depuis ⚙ Réglages ▸ Émulateurs (« pas de
> suivi de l'avancement ») ; une seconde demande pendant qu'une autre tourne est dite clairement (essai : RPCS3 et
> Eglantine à la fois → « une installation est en cours », bien géré). (2) **Au démarrage**, si des émulateurs installés
> par Frogtend ont une nouvelle version, un message le dit et propose la mise à jour (toujours avec l'accord de la
> personne qui utilise le PC ; jamais en Taodbox ; hors ligne : rien).
>
> ⚠ **Afficher les images par seconde depuis le menu en jeu (Seb, 08/11, après Zelda OoT encore lent avec Eglantine
> 0.1.0-rc3 : « une option pour afficher ou non les FPS »).** Une entrée du menu de Frogtend (bouton Xbox) qui montre ou
> cache le compteur d'images par seconde DE L'ÉMULATEUR (son propre affichage), pour chaque émulateur qui le permet ;
> le choix est retenu. Les émulateurs qui ne le permettent pas : l'entrée n'apparaît pas.
> **Décision de Seb (08/11) : le choix vaut PAR PERSONNE, pour tous ses jeux** (ni par jeu, ni par PC).
> 0.171.0 : RetroArch, MAME (bascule), Eden/Eglantine/Lichii (clé au lancement + Ctrl+V), RPCS3 (au prochain lancement).
> RPCS3 par jeu : son réglage propre au jeu (custom_configs) est montré, jamais écrasé.
> **Seb, 18/11 (à l'essai des mods Switch sous Ryubing) : TOUS les émulateurs, quand c'est possible.** Codé le 18/11
> (pas encore livré ; relevés et sources dans `images_par_seconde.rs`) — tous « à ta prochaine partie » (aucun n'a de
> touche d'origine pour basculer en jouant), seulement en mode portable, émulateur fermé, fichier copié à l'abri,
> jamais créé : **DuckStation** (`[Display] ShowFPS`), **PCSX2** (`[EmuCore/GS] OsdShowFPS`), **Dolphin**
> (`-C Graphics.Settings.ShowFPS=…` sur la ligne de commande : rien d'écrit, vaut dès la 1re partie ; un `-C …ShowFPS`
> déjà dans sa ligne de lancement l'emporterait, il décide alors et le nôtre n'est pas ajouté), **PPSSPP**
> (`iShowStatusFlags`, celui du profil), **Cemu** (`<Overlay>` : `FPS`), **Vita3K** (`performance-overlay`, posé avant
> la fin de document `...`). PCSX2 et Cemu : une position d'affichage « aucune » passe à 3 seulement si aucune autre
> ligne des performances n'est cochée (sinon pas d'entrée, raison au journal), et Frogtend la remet à 0 en cachant
> (marque `Profils\.compteur-position-frogtend`).
> **Impossibles (pas d'entrée, raison à dire à Seb)** : **Ryubing** (les FPS ne sont que dans sa barre d'état, cachée
> en plein écran ; F4 la remontre avec la barre de menus et rétrécit l'image ; aucune clé — lu dans le miroir du code
> au 30/07/2026, plus récent non lisible), **Azahar** (barre d'état seulement, cachée en plein écran), **xemu** (une
> fenêtre de débogage à ouvrir à la main dans son menu, sans clé ni raccourci), **Xenia Canary** (aucun compteur : son
> profileur est retiré des versions publiées), **mGBA** (titre de la fenêtre seulement), **DOSBox Staging** (aucun
> compteur), **BigPEmu** (rien dans sa documentation officielle).
> RESTE : MAME au lancement (témoin) ; un réglage PROPRE à un jeu dans PPSSPP, PCSX2, DuckStation ou Dolphin (rare)
> passe devant et n'est pas lu (le menu pourrait alors se tromper).

## Les lots

### Lot 0 — Le socle (✅ construit en 0.1.0, jamais publié : remplacé par la 0.2.0)
- Squelette Tauri 2 + Svelte 5 + TypeScript. Tests : Vitest (interface) et `cargo test` (cœur), lancés ensemble par
  une seule commande.
- `VERSION`, `docs/NOTES-DE-VERSION.md`, script de livraison (vérifie les tests, monte la version, construit
  l'installateur).
- **Installateur Windows et mises à jour dès le départ** : l'installateur NSIS et le module de mise à jour de Tauri,
  avec une clé de signature des mises à jour rangée hors du dépôt. Il est plus simple de le faire au début que d'y
  revenir.
- Le moteur de skins : il applique les 11 jetons de base, les jetons communs et les encres résolues. Pour coder hors
  ligne, il lit l'instantané `docs/charte/themes.instantane.json`, qui n'est qu'une fixture. Un nom inconnu retombe
  sur `firehouse`. Le fond vidéo est réservé au skin `firehouse`. Le crédit Theme.Park figure dans « À propos ».
- Les cinq outils maison (Confirmer, Demander, Choisir, Informer, Toast) : ils retiennent le focus à l'intérieur de la
  fenêtre et le rendent à l'élément d'origine en fermant.
- Les composants de base de la charte (§ 5) et un focus visible partout.
- Le magasin de réglages, par profil, qui sert à la personnalisation.

### Lot 1 — Voir la ludothèque (✅ livré en 0.2.0 le 29/09/2026, vérifié sur le vrai Firehouse)
- Client de l'API `/api/jeux/v1/` avec un **mode simulé** (fixtures tirées du brief) et un mode réel, qu'on change
  dans les options.
- Premier lancement : création d'un profil, adresse de Firehouse, collage du jeton (qui va dans le coffre, n'est
  jamais affiché ni journalisé). Un 401 est dit clairement et on ne réessaie pas en boucle.
- Synchronisation du catalogue (paginée et incrémentale avec `depuis`), avec un cache local **par profil** (SQLite).
- Jaquettes en cache, par profil.
- Écrans : plateformes, puis une grille de jeux, une recherche et des filtres (genre, année, statut). Une fiche jeu
  à **deux niveaux** : le jeu d'un côté, ses versions avec leurs fichiers et leurs notes de l'autre. Les annexes se
  lisent sur la fiche.
- Changer de profil vide l'affichage et n'utilise jamais les données d'un autre profil.

**L'interface de la ludothèque (Seb, 29/09).** On s'inspire de **LaunchBox** (le mode bureau, pas Big Box) sans le
copier : elle doit être **plaisante et facile**, car des personnes qui ne sont pas expertes doivent s'y retrouver.
- **Trois colonnes** :
  - **à gauche**, la recherche (avec un bouton de filtres), puis l'arbre des plateformes regroupées par catégorie
    (Tout, Arcade, Consoles, Ordinateurs, Portables…), chacune avec son icône et son nombre de jeux ;
  - **au centre**, la grille des jaquettes, avec sous chacune le titre et le développeur (ou un autre champ, au
    choix) ;
  - **à droite**, un panneau de détails. Quand rien n'est sélectionné, il présente la plateforme (logo, image,
    année, fabricant) et propose un bouton « 🎲 Jeu au hasard ». Quand un jeu est sélectionné, il montre sa jaquette,
    ses informations et ses boutons « ▶ Jouer » / « ⬇ Installer ».
- **Une barre du haut** discrète : les menus et « Affichage de 794 jeux sur 20 682 », pour savoir où l'on en est
  d'un coup d'œil.
- Les jaquettes occupent l'essentiel de l'écran, et le reste de l'interface reste sobre.
- **Pour les non-experts** : des mots simples plutôt que des termes techniques, une action principale évidente par
  écran, un état vide qui explique quoi faire (« Aucun jeu ici : choisis une autre plateforme »). Aucune fonction
  ne se cache derrière un clic droit ou un survol : il y a toujours un bouton visible.
- Les colonnes peuvent être repliées ou élargies, et la taille des jaquettes se règle (voir « Personnalisation »).
- Le tout reste **dans la charte** : les couleurs viennent des skins. Pilotage au clavier et à la souris (la manette,
  c'est pour Taodbox).
- La barre de navigation actuelle du lot 0 (Ludothèque / Réglages / À propos) sera remplacée par cette mise en page,
  avec les réglages dans le menu du haut.

### Version 0.3.0 — le contrat 1.3 de Firehouse (✅ livrée le 29/09/2026, décision de Seb : avant le lot 2)
`/moi`, `X-Api-Jeux-Version`, `PUT /theme`, skins et vidéo sans jeton, miniatures, empreintes de jaquette,
synchronisation incrémentale (`depuis` + `ids_visibles`), développeur et éditeur.

### Changement de fonctionnement demandé par Seb (29/09, 23 h) — à valider avant le lot 2

1. **La ludothèque ne montre QUE les jeux présents sur ce PC** (ceux que la personne a choisi d'y mettre). Le
   catalogue de Firehouse se parcourt dans un espace À PART (« 🛒 Catalogue Firehouse »), d'où l'on choisit ce qu'on
   met dans sa ludothèque.
2. **Frogtend est utilisable sans Internet.** Tout ce qui sert à un jeu de la ludothèque est sur le PC : fiche,
   jaquette (en grand), documents à lire, et plus tard les autres médias. Sans connexion, on perd seulement l'ajout
   de nouveaux jeux et l'assistant.
3. Conséquence : le lot 2 (télécharger) devient « **mettre un jeu dans sa ludothèque** » (choisir la version et
   l'emplacement, télécharger le jeu ET tous ses médias).

**Réponses de Seb (30/09)** :
- **Ajouter = télécharger tout de suite** : choix de la version et de l'emplacement, taille annoncée, puis
  téléchargement du jeu ET de ses médias. Pendant le téléchargement, le jeu apparaît dans la ludothèque avec sa
  progression ; jamais avant d'avoir été choisi.
- **Le catalogue est un écran dans la fenêtre** (« 🛒 Catalogue Firehouse » dans la barre du haut), même présentation
  en trois colonnes, « ← Ma ludothèque » pour revenir.
- **Tous les documents sont gardés** avec le jeu (textes et fichiers comme les manuels) : tout est consultable hors
  ligne.
- **La version se choisit à chaque fois** (nature, taille, notes ; la plus récente présélectionnée).

**Décidé par l'agent, d'après les règles** : un jeu téléchargé est rangé UNE fois sur le PC ; chaque profil ne voit
dans sa ludothèque que les jeux du PC que Firehouse lui montre (son propre catalogue). Un jeu réservé aux admins,
téléchargé par un admin, reste invisible aux autres profils, même hors ligne.

### Lot 2 — Mettre un jeu dans sa ludothèque (✅ livré en 0.4.0 le 30/09/2026 ; vérifié : Dune, 237 887 038 octets, à l’octet près, puis hors ligne)
- **Deux espaces** : « Ma ludothèque » (les jeux du PC, visibles pour ce profil) et « 🛒 Catalogue Firehouse »
  (tout ce que Firehouse montre à ce profil, d'où l'on ajoute).
- **Emplacements par système** (réglages du PC, voir plus haut).
- **Ajouter** : choix de la version, de l'emplacement (le premier qui a la place), récapitulatif chiffré (taille,
  place libre, durée estimée au débit mesuré) et accord.
- **File de téléchargements** dans le cœur : reprise `Range`, fichiers `.part`, taille vérifiée, pause / reprise /
  annulation, progression et débit affichés, 409 dit clairement sans boucler. Aucun nom de fichier modifié (ROM,
  images disque).
- **Médias gardés sur le PC** pour chaque jeu : fiche complète, jaquette en grand, documents (textes et fichiers).
  La ludothèque, les fiches et les documents marchent hors ligne.
- L'installation (décompresser, lancer un `setup.exe`…) et le lancement : lot 3.

### Lot 3 — Installer et lancer (✅ livré en 0.5.0 le 30/09/2026 ; à essayer par Seb sur ses jeux)
L'installation suit la **qualité** de la version (prêt à jouer, repack, installeur d'origine, ROM, image disque),
sans jamais renommer une ROM ni une image. Le lancement se fait en natif ou par émulateur. Les sauvegardes de
parties sont localisées et sauvegardées avant toute réinstallation. Le début et la fin de chaque session sont
annoncés à Firehouse (`/session`).

### Lot 3 bis — Sauvegarder « tout ce qui ne se retélécharge pas » (Seb, 30/09)

**Décision de Seb (30/09, après l'essai réel du partage SMB, réussi mais joignable seulement à la maison) : la
sauvegarde passe PAR L'API FIREHOUSE, PARTOUT** (HTTPS, jeton du profil), pour que les autres foyers (la sœur de Seb…)
puissent aussi sauvegarder. Firehouse l'écrit dans le même dossier sur Shyrka (`<username>/<profil>/<PC>/`, historique
par instantanés ZFS). Frogtend n'utilise plus le partage SMB. Routes demandées à Firehouse le 30/09 (liste,
documents, fichiers par morceaux avec reprise et sha256, suppression). Codé sur réponses simulées (contrat 1.5, 30/09) : contenu, envoi incrémental par morceaux avec reprise, sauvegarde
automatique (après chaque partie / chaque jour / jamais), restauration (réglages, parties d'émulateurs, parties des jeux
reposées à leur réinstallation, jeux remis sur accord chiffré). Publié dans 0.8.0/0.9.0. **✅ Essai réel réussi le
30/09/2026** sur Firehouse 2.21.0, avec l'accord de Seb, dans un dossier d'essai (« Essai-Frogtend / Venkman-essai »,
fichiers fabriqués) : 3 fichiers envoyés (20 979 726 octets, dont 20 Mo en 3 morceaux), 2e envoi sans rien renvoyer,
reprise après coupure (`HEAD` → `X-Recu` 8 388 608, seule la fin renvoyée), nom à parenthèses et chemin accentué
relus identiques (sha256), puis tout retiré (`DELETE` du couple → 200, absent de la liste). **Reste : la première
vraie sauvegarde, faite par Seb** (Options ▸ Sauvegarde ▸ 💾 Sauvegarder maintenant).
**But : pouvoir reformater son PC, réinstaller Frogtend, et TOUT retrouver.** Par profil, une sauvegarde
**automatique ou manuelle** (au choix de la personne) de :
- la **configuration de Frogtend** (réglages du profil et du PC, emplacements, émulateurs réglés) ;
- la **bibliothèque** : la LISTE des jeux, avec la version choisie et l'emplacement. PAS les jeux ni les médias, ni
  les émulateurs : tout cela se retélécharge ;
- les **parties sauvegardées et les codes de triche de TOUS les jeux**, quel que soit l'émulateur : jeux PC natifs
  (dossier du jeu, Documents, AppData…), DOSBox, RetroArch (`saves`, `states`, `cheats`), etc.

À la restauration, Frogtend remet la configuration et les parties, puis propose de retélécharger les jeux de la
liste (annoncé et chiffré d'abord : combien de jeux, combien de Go).

**Ryubing, la fiche complète (Seb, 15/11 : « le b »)** — plan de l'expert lancement (code de Ryubing 1.3.3 lu) :
lot 0 relevé réel SANS jeu (Config.json v70 modèle, Profiles.json, arborescence, identifiant SDL2 de la manette) ;
lot 1 fiche + clés de l'ALTERNATIVE (`portable\system\`, jamais celles d'Eden) + firmware ; lot 2 réglé dès la 1re
partie (French/fr_FR, show_confirm_exit false, PauseEmulation, update Off, Discord off ; Config.json écrit Ryubing
FERMÉ, à l'abri avant, relu après) ; lot 3 une personne = ses données (voie A `-p <nom>` ou B `-r <dossier>`) ; lot 4
sauvegarde Firehouse (⚠ parties indexées par LibHac : jamais partie par partie) ; lot 5 menu (capture F8, muet F2,
turbo F13 posé, effets au prochain lancement ; triches REPORTÉES : pas encore de source de triches Switch ; pas de sauvegardes rapides ni de Recommencer natif) ; lot 6
mises à jour et DLC (`updates.json`, `dlc.json` dans `games\<id base x16>\` de la personne : Ryubing les lit à chaque lancement par `-f`, sans fenêtre ; `autoload_dirs` ne sert PAS dans ce cas et ouvre une fenêtre) ; ✅ Seb 16/11 : mises à jour et DLC en AUTOMATIQUE partout (plus d'accord « Rendre disponible ») ; un contenu que Firehouse n'a pas lui est ENVOYÉ pour qu'il le serve ensuite à tous (besoin 51) — ✅ contrat 1.42 servi le 16/11 : lot 7 de Ryubing = l'envoi (après l'essai de la 0.203.0) ; ✅ Seb 17/11 (avis des experts contrat et lancement) : lot 7 = détection à l'ouverture du panneau 📦 (route 1 « ce que Firehouse a », jamais dans le lancement), ACCORD CHIFFRÉ demandé à la personne à chaque fois (combien, Go, durée) avec une case « À l'avenir, envoyer tout seul » ; envoi en arrière-plan, un fichier à la fois, reprenable, en PAUSE pendant une partie ou un émulateur ouvert seul ; DÉBIT plafonné à la moitié du débit mesuré, réglage « sans limite » ; jamais le jeu, les clés, le firmware, les parties, ni chemin ni nom de profil ; ✅ Seb 17/11 : le format .nsz AJOUTÉ (lu, utilisé si l'émulateur le sait, envoyé) ; précisions demandées à Firehouse (besoin 52) avant le PREMIER envoi réel ; ✅ Seb 16/11 : AVANT l'envoi, un petit lot « ▶ Ouvrir l'émulateur seul » : sous « Lancer avec » (fiche d'un jeu), un bouton qui ouvre chaque émulateur du système SANS jeu, AVEC le profil de la personne (Ryubing `-r Profils\<nom>`, Eden et les autres : leur dossier de personne), pour gérer DLC, manettes, réglages là où ils servent vraiment (Ryubing lancé seul ouvre sa config commune, pas celle de la personne) ; suivi comme une partie (pas de réglage réécrit pendant qu'il est ouvert) ; et la LISTE DE JEUX de l'émulateur remplie (Seb 16/11 : « il n'y a pas de liste de jeux » — Ryubing `game_dirs` vide, idem Eden `Paths\gamedirs`) avec les emplacements de la plateforme, dans le profil de la personne ; ✅ Seb 17/11 (avis des experts lancement et interface) : bouton « ▶ Ouvrir l'émulateur seul » à côté de « ▶ Jouer avec… » (fiche et panneau de la ludothèque), jamais en Taodbox (interface à la souris) ; un émulateur réglé → ouvert tout de suite, plusieurs → choix avec ⭐ sur celui du jeu, aucun → « Prêt à jouer » ; sans plein écran ; pas de menu en jeu ; session Firehouse sans media_id (début, vivant, fin) ; ✅ Seb 17/11 : le temps passé n'est compté à AUCUN jeu ; ✅ Seb 17/11 : à la fermeture, sauvegarde automatique des parties vers Firehouse comme après une partie ; ✅ Seb 17/11 (après l'essai « Manage DLC » de Ryubing) : FROGTEND EST LA SOURCE DE VÉRITÉ des mises à jour et DLC Switch — un interrupteur par contenu dans le panneau 📦 de la fiche, allumé d'office (automatique), valable pour CE JEU quel que soit l'émulateur (Eden, Ryubing) et pour TOUTE LA MAISON (pas par personne) ; à chaque lancement Frogtend remet l'émulateur d'accord avec ce choix (un retrait fait dans l'émulateur ne compte plus : fin de la règle « retiré par la personne dans l'émulateur reste retiré » pour les contenus Switch) ; la mise à jour reste « la plus récente » (désactivable, pas de choix de version) ; ✅ Seb 17/11 : Eden ne sait couper que TOUS les DLC ensemble (`[DisabledAddOns]` : `DLC`, `Update` — source officielle) → dans Eden, tous les DLC restent actifs tant qu'au moins un est allumé (remarque visible sur la fiche), coupés quand tous sont éteints ; ✅ Seb 17/11 : les retraits déjà faits dans les émulateurs (dlc_refuses Ryubing, is_enabled:false, selected vide, refus Eden) sont REPRIS UNE FOIS comme « éteints » (migration), les anciens fichiers jamais effacés ; prudence : avertissement en éteignant un contenu et mise à l'abri des parties de ce jeu avant la partie suivante ; choix rangé dans `contenus-switch.json` du dossier de Frogtend, clé = title id de base ; listes de jeux FUSIONNÉES (jamais un dossier de la personne retiré, jamais remis un dossier qu'elle a retiré) — corrige aussi DuckStation, PCSX2, Dolphin qui REMPLAÇAIENT la liste à chaque partie ; ordre : Ryubing (`game_dirs`), Eden (`Paths\gamedirs`, commun à la maison, relire qt_config d'Eden avant), DuckStation/PCSX2/Dolphin ; plus tard RPCS3, Azahar, PPSSPP, RetroArch ; exclus DOSBox, xemu, MAME, BigPEmu, Cemu ; ✅ Seb 16/11 : ENSUITE, les MODS SWITCH avec Zelda BotW comme banc d'essai (jeu choisi exprès : mods, shaders, 4K, 60 i/s), « gérés de façon simple par Firehouse » — à concevoir avec Seb et Firehouse (le contrat 1.19 ne sert de mods qu'aux jeux PC) ; ✅ Seb 18/11 (recherche des sources officielles de Ryubing et Eden + avis de l'expert lancement) : les mods Switch sont SERVIS PAR FIREHOUSE (il les cherche, un admin les valide un par un, il les range et les sert avec reprise ; Frogtend ne cherche ni ne télécharge jamais un mod Switch ailleurs — différent des mods PC du contrat 1.19) ; choix 1a : Firehouse sert AUSSI les mods sans licence (usage familial, validés par un admin) ; choix 2a : un mod vaut pour TOUTE LA MAISON (comme les DLC), Frogtend source de vérité (un interrupteur par mod dans le panneau du jeu ; une case cochée dans l'émulateur ne compte pas) ; choix 3a : un mod qui ne va pas avec la version de mise à jour utilisée reste VISIBLE, grisé avec sa raison (jamais posé : l'émulateur l'ignorerait en silence) ; les mods sont gardés À CÔTÉ DU JEU (`<dossier Frogtend du jeu>\mods-switch\<TID>\<cle>\` — pas `mods\`, déjà celui des mods PC ; avis de l'expert lancement 18/11) ; COPIÉS (jamais de jonction) dans la racine Ryubing de la personne qui lance et mis en place à chaque partie dans l'émulateur choisi (Ryubing : `<racine de la personne>\mods\contents\<tid>\<nom>\` + `games\<tid>\mods.json` ; Eden : `user\load\<TID>\<nom>\` + `[DisabledAddOns]` par nom de dossier, noms « Update », « DLC », « SDMC » refusés) ; parties mises à l'abri avant la première partie qui suit un changement de mod ; demande à Firehouse = besoin 53 (✅ servi en contrat 1.44, 18/11) ; ✅ Seb 18/11 : Ryubing — la fenêtre de la CONSOLE cachée par défaut (`show_console: false`, une fois par personne ; « c'est moche et ça peut faire peur à ceux qui n'y connaissent rien ») ; ✅ Seb 18/11 (après l'avis des trois experts) : choix 1a — une NOUVELLE RÉVISION d'un mod posé est PROPOSÉE (accord chiffré, taille) avec une case « À l'avenir, mettre à jour tout seul » (comme les envois), jamais pendant un lancement, l'ancienne gardée tant que la nouvelle n'est pas vérifiée ; choix 2b — les mods se règlent AUSSI DANS TAODBOX, à la manette (« Il faut pouvoir faire des réglages depuis le canapé voyons ») : principe général, les interrupteurs des mises à jour et DLC Switch y vont avec (même panneau) ; règles des experts : conflits = allumer l'un éteint l'autre (après confirmation), `reglage_requis` jamais posé seul, abri des parties à TOUT changement de mod (allumé, éteint, révision, retrait), version inconnue = pas grisé mais « version pas vérifiée », Ryubing non portable ou émulateur ouvert = rien posé (raison sur la fiche), noms Update/Update@…/DLC/SDMC refusés sans casse, un nom déjà pris par la personne reçoit un suffixe ; piste vue par Seb (16/11) : le réglage « Autoload DLC/Updates Directories » de Ryubing (`autoload_dirs` du Config.json) — sans lui, Zelda BotW démarre en 1.0.0 sous Ryubing alors qu'Eden trouve seul la mise à jour 1.5.0. ✅ Décisions de Seb (15/11) : relevé réel SANS jeu accordé (dossier d'essai D:\temp-tests-frogtend) ; firmware POSÉ PAR FROGTEND (Ryubing fermé, vérifié, sans clic) ; UN DOSSIER PAR PERSONNE (`-r`, voie B). ✅ Seb 15/11 : `games\` = CHACUN LE SIEN (pas de jonction ; caches recompilés pour chaque personne ; un `games\<id>\Config.json` de la personne n'est jamais écrit par Frogtend, la pause y est lue). Plus tard (lots 2-3 relus) : le recours quand une restauration Ryubing reste en attente (la personne a déjà des parties ici) ; les mods et amiibo par personne ; relever la manette de Sunshine et le Bluetooth (seule la manette Xbox One 045e:02ff en USB est posée).

**PS4 et PS5 (Seb, 15/11 : « l'émulation PS4 et PS5 commence à bien fonctionner, nous allons donc devoir
l'intégrer ») :** à faire après les raccourcis réglables. D'abord une recherche dans les sources OFFICIELLES (quels
émulateurs, leur état, leur ligne de commande, leurs dossiers, manettes, langue, sauvegardes, firmware et clés
demandés), puis, comme pour toute console : fiche servie par Firehouse (besoin d'API si elle manque), installation sur
accord, réglage dès la première partie, menu en jeu complet et normalisé, sauvegardes chez Firehouse.

✅ FAIT (0.200.0) : **Recharger après « Sauver puis relancer » (✅ Seb 15/11 : « oui quand cela est possible ») :** après une relance
avec sauvegarde, Frogtend charge seul l'emplacement sauvé dès que le jeu est prêt (RetroArch, Jaguar, MAME) ; sinon,
menu ▸ 📂 Charger. À faire après la 0.199.0 (avis de l'expert lancement : quand le jeu est-il « prêt » ? Jaguar :
la fenêtre des triches au démarrage).

**Quitter Eglantine et Lichii en sécurité (Seb, 15/11) :** « souvent le logiciel plante après la fermeture du jeu,
donc peut-être attendre 5 secondes puis le tuer ». Aujourd'hui (`lancement::finir_la_partie`) : 10 s, puis arrêt
seulement si l'émulateur n'a PLUS de fenêtre visible (une fenêtre figée peut écrire une sauvegarde : jamais touchée).
À faire : pour la famille d'Eden, arrêt aussi d'une fenêtre restée figée après Quitter (sortie déjà acceptée par
Eden : `confirmStop=1` refuse tant que le jeu écrit) ; avis de l'expert lancement d'abord (parties sacrées).

**Les captures d'écran dans la sauvegarde (Seb, 12/11 : « il faut que les screens, comme les saves, soient
sauvegardés par Firehouse et proposés à la restauration lors d'une nouvelle installation d'un user »).** À faire :
vérifié le 12/11, elles n'y sont PAS (ni les images de 📷 Mes captures, ni l'index `captures.json` qui dit à quel
profil et à quel jeu chacune appartient). Prévu : les captures DU PROFIL (jamais celles d'un autre) partent avec ses
parties (`captures/…` dans la sauvegarde, seul ce qui a changé est renvoyé, taille comptée dans l'annonce) avec leur
fiche (jeu, titre, console, date) ; à la restauration, remises dans le dossier des captures choisi sur ce PC
(`<Système>\<jeu>\`), notées pour le nouveau profil, jamais par-dessus une image existante. Une capture
supprimée dans Frogtend sort de la version courante (l'historique de Firehouse la garde).

Le lot 3 en pose la base : relevé des fichiers à l'installation, mise à l'abri de ce qui a changé (les parties)
avant tout retrait ou réinstallation. **Questions pour Seb** (avant de coder ce lot) : où ranger la sauvegarde
(dossier au choix, disque externe, NAS, ou Firehouse lui-même ?) ; fréquence de l'automatique ; combien de
versions garder.

**Décision de Seb (30/09)** : un **dossier réseau créé spécialement pour Frogtend**, avec un **sous-dossier par
personne**, mis en place avec l'agent Firehouse (transmis le 30/09). En attente : chemin du partage et moyen pour
Frogtend de le connaître (proposé : champ `sauvegarde` dans `/moi`), droits d'accès, conduite hors de la maison
(sauvegarde locale en attente, envoyée au retour), nombre de versions gardées.

**Proposition de Firehouse (30/09, soumise à Seb)** : espace ZFS dédié `Egon/frogtend`, partagé en SMB
`\10.10.0.1Frogtend<username>` ; chemin donné par `/moi` (`sauvegarde: {partage, disponible}`, contrat 1.4) ;
un compte SMB PAR PERSONNE (`frogtend-<username>`, droits 700), mot de passe demandé une fois par Frogtend et rangé
dans le coffre Windows ; hors de la maison, file locale envoyée au retour ; versions gardées côté serveur par
instantanés ZFS nocturnes (30 derniers) : Frogtend écrit seulement la version courante sous
`<personne>/<nom du PC>/` (configuration.json, bibliotheque.json, parties/ + manifeste sha256).

*(Proposition écartée par Seb : Nextcloud via Firehouse.)* ranger la sauvegarde chez la personne, dans son
**Nextcloud** (stockage maître de la maison, déjà couvert par les sauvegardes 3-2-1 chiffrées hors site), en passant
par Firehouse avec le jeton du profil : `PUT /api/jeux/v1/sauvegarde` (archive + manifeste : PC, date, jeux, taille,
empreinte) et `GET /api/jeux/v1/sauvegarde` (liste, téléchargement). Déposée dans « Frogtend/<nom du PC>/ » chez le
propriétaire du jeton, invisible des autres ; les N dernières gardées. Avantages : un seul chemin authentifié, aucun
identifiant Nextcloud dans Frogtend, restauration après reformatage avec le seul jeton. Taille attendue : de
quelques Mo (jeux rétro) à quelques centaines de Mo par profil (parties de jeux PC récents, états d'émulateurs),
parfois plus de 1 Go : envoi par morceaux avec reprise.

### Lot 4 — Les émulateurs
**Décisions de Seb (30/09)** :
- **Frogtend installe et met à jour les émulateurs, sur accord** : quand un système n'en a pas, il propose le
  recommandé (téléchargé depuis sa source OFFICIELLE, taille annoncée), l'installe dans un dossier « Émulateurs »
  réglable, et propose ses mises à jour. Les cœurs RetroArch manquants aussi.
- **Manettes : profils XInput standard** (manette Xbox, ce que Moonlight recrée en streaming) ; un profil par jeu
  possible ensuite. Pas de profil par modèle physique pour l'instant.
- **Priorités : RetroArch** (consoles rétro), **DOSBox** (MS-DOS), **consoles récentes** (Dolphin, PCSX2,
  DuckStation, PPSSPP… selon les recommandations de Firehouse).

**Exigence de Seb (30/09) : pas d'« effet pieuvre ».** (✅ en 0.7.0, avec les parties séparées par profil — décision de Seb) Pour simplifier l'entretien :
- TOUS les émulateurs (et outils du même genre) sont installés dans le **dossier « Émulateurs »** réglable dans
  l'interface (fait en 0.6.0) ;
- chacun est en **mode portable** : rien dans le dossier utilisateur de Windows (AppData, Documents). Relevé dans les
  sources officielles : `portable.txt` (DuckStation, Dolphin), `portable.ini` (PCSX2), `dosbox-staging.conf` à côté
  du programme (DOSBox Staging), pas d'`installed.txt` (PPSSPP), paquet .7z (RetroArch). Après un premier
  lancement, Frogtend VÉRIFIE que rien n'est parti dans les dossiers utilisateur habituels, et le signale sinon ;
- leurs **dossiers de jeux** (ROM, images) sont réglés sur les **emplacements de Frogtend** ;
- **parties, états, codes de triche, mods… restent à côté de l'émulateur**, et entrent dans la **sauvegarde du
  profil** (lot 3 bis).

Découpage : **4a** (✅ livré en 0.6.0 le 30/09/2026 ; installer, détecter, mettre à jour les émulateurs et les cœurs ; vérifier les BIOS ; régler
chaque système tout seul d'après Firehouse) puis **4b** (profils de manette XInput, profils par jeu, copie de
sauvegarde de toute configuration modifiée).

**4b, profils standard : ✅ livré en 0.8.0.** Relevé dans les sources officielles : DuckStation et PCSX2 lisent les
manettes par SDL (Xbox, PlayStation, Switch Pro, 8BitDo, génériques) → Frogtend écrit le joueur 1 en `SDL-0/…` en
gardant le clavier, plus Select + Start pour le menu de pause ; Dolphin → manette GameCube sur `XInput/0/Gamepad`
(dans le dossier utilisateur du profil) ; RetroArch → ses profils officiels `autoconfig` (ajoutés s'ils manquent)
et L3 + R3 pour son menu ; PPSSPP et DOSBox Staging reconnaissent déjà les manettes. Règle : une manette déjà
réglée par la personne n'est jamais touchée, sauf « 🎮 Manette par défaut » (Options ▸ Émulateurs), sur accord.
Les **profils par jeu** viendront avec Taodbox (lot 5), quand on jouera vraiment à la manette.

**4c — reste à faire (Seb, 30/09)** :
- **Wiimote (Dolphin, Wii)** : Seb réglera lui-même un ou deux profils à mettre par défaut : Wiimote **à la
  verticale** ou **à l'horizontale**, **avec ou sans Nunchuk**. Frogtend doit pouvoir les reprendre (réglages de
  référence, voir « Décisions ») et choisir le bon selon le jeu.
- **Consoles tactiles** (DS, 3DS…) : il faut penser l'écran tactile. Au bureau, la souris joue le stylet. À la
  manette et à la télé, il faut une solution (un stick qui déplace un pointeur, la disposition des deux écrans…).
  Pistes à relever dans la documentation officielle des émulateurs concernés avant de choisir.
- **Clavier et souris en jeu, au choix par jeu** (Seb, 30/09) : la manette n'est pas imposée. Pour certains jeux, on
  doit pouvoir choisir de jouer au **clavier et à la souris** (jeux PC et DOS, jeux à pointer, stylet de la DS à la
  souris, pointeur de la Wiimote…). Réglage « Commandes » par jeu : automatique, manette, ou clavier et souris. Les
  touches du clavier déjà réglées dans les émulateurs sont toujours gardées (fait en 0.8.0).
- **Les réglages de référence** : un moyen simple pour Seb de dire « ce réglage devient celui par défaut » ;
  Frogtend le range (avec le numéro de version de l'émulateur) et l'applique ensuite partout, profil par profil,
  sans écraser ce que chacun a réglé lui-même.

**4c : ✅ livré en 0.9.0** (sauf les profils Wiimote définitifs, que Seb réglera) :
- **Réglages de référence** : on s'appuie sur les profils propres aux émulateurs (relevé dans les sources : Dolphin
  `Config\Profiles\<Wiimote|GCPad>\*.ini` section `[Profile]` ; DuckStation et PCSX2 `inputprofiles\*.ini`). Seb
  règle et enregistre un profil dans l'émulateur, puis **Options ▸ Émulateurs ▸ 📌 Réglages de référence** le reprend
  (rangé dans `<données>\references\`). Les références sont déposées dans les profils de chacun et proposées jeu par
  jeu. Pour qu'une référence reprise sur Venkman parte avec Frogtend sur les autres PC, l'agent l'intègre au dépôt
  (`src-tauri/references/`) dans la version suivante. *Le numéro de version de l'émulateur n'est pas encore retenu.*
- **Wii** : deux références de départ, sur manette Xbox, à remplacer par celles de Seb (même nom) : « Wiimote +
  Nunchuk » (d'office pour la Wii) et « Wiimote horizontale ». La référence d'office ne défait jamais une Wiimote
  retouchée à la main (Frogtend retient une empreinte de ce qu'il a écrit).
- **Commandes par jeu** (⚙ Gérer le jeu ▸ 🎮 Commandes) : Automatique, Clavier et souris (aucune manette réglée par
  Frogtend), ou une référence. Rangé dans les réglages du profil (`commandes`), donc dans sa sauvegarde.
- **DS** : relevé dans les sources du cœur RetroArch **melonDS DS** : `melonds_touch_mode` vaut `auto` par défaut
  (le stylet suit la souris OU un stick, selon ce qu'on a touché en dernier). Rien à régler : au bureau la souris, à
  la télé le stick. **3DS** : à étudier plus tard (émulateur à choisir avec Seb).

**4d — les consoles récentes (Seb, 30/09 : « tu ne me parles jamais de Xbox, Xbox 360, Switch, PS3… »)**. Frogtend
sait aujourd'hui INSTALLER six émulateurs (RetroArch, DOSBox Staging, DuckStation, PCSX2, Dolphin, PPSSPP) ; pour les
autres, il demande déjà où est le programme (installé à la main). Relevé le 30/09 sur le vrai Firehouse
(`/emulateurs`, base LaunchBox), l'émulateur recommandé :

| Console | Recommandé par Firehouse | Ce qu'il faut en plus (jamais téléchargé par Frogtend) |
|---|---|---|
| Xbox | **xemu** (autre : Cxbx-Reloaded) | fichiers de la console (BIOS, EEPROM, disque dur) — tirés de sa propre Xbox |
| Xbox 360 | **Xenia** | rien |
| PS3 | **RPCS3** | le micrologiciel PS3, téléchargeable sur le site officiel de Sony |
| Wii U | **Cemu** | les clés de la console (tirées de sa propre Wii U) |
| 3DS | **Azahar** | selon les jeux, fichiers système de sa propre console |
| PS Vita | **Vita3K** | le micrologiciel, site officiel de Sony |
| Switch | **aucun** (Firehouse n'en propose pas) | les clés de sa propre Switch ; les émulateurs principaux ont été arrêtés après des actions de Nintendo — **décision de Seb** avant tout travail |

**✅ 0.13.0 (01/10)** : Frogtend sait installer **Xenia Canary, xemu, RPCS3, Cemu, Azahar et Vita3K** (relevé dans
leurs sources : paquet officiel GitHub, mode portable, ligne de commande plein écran). Parties **par profil** :
Xenia (`--content_root`), xemu (un fichier de réglages et un disque dur virtuel par profil, `-config_path`), RPCS3
(un compte RPCS3 par profil, `--user-id`), Azahar (NAND et carte SD du profil). **Limites** : Cemu et Vita3K gardent
des parties communes au PC (leurs comptes demandent d'écrire des fichiers internes : à faire après un essai réel) ;
pas encore de pause automatique ni de raccourcis pour le menu en jeu sur ces six ; manettes non réglées par
Frogtend (leurs défauts). Bouton **💿 Micrologiciel PS3…** (RPCS3 `--installfw`, fichier choisi par la personne).
**Seb (02/10)** : les sites de **Ryubing** et **Citron** fonctionnent → à proposer aussi (plusieurs émulateurs par
console). **Référence émulateurs** : [emu-france.com](https://www.emu-france.com/emulateurs/) (toutes les consoles,
souvent à jour) ; demandé à l'agent Firehouse de fournir, par plateforme, les sites officiels et sources de
téléchargement des émulateurs (besoin n° 14).

**Switch ✅ 0.15.0 : Eden.** Relevé le 01/10 : seul des trois candidats dont le dépôt officiel répond d'ici
(git.eden-emu.dev, Forgejo, v0.2.1 du 01/06/2026, paquet `Eden-Windows-…-amd64-msvc-standard.zip` hébergé sur
stable.eden-emu.dev) ; mode portable par un dossier `user` à côté du programme ; `-f -g <jeu>` ; **`-u <nom>`**
choisit l'utilisateur Switch par son nom → un utilisateur Eden par profil Frogtend (à créer une fois dans Eden, du
même nom), donc des parties par profil. Ryubing/Kenji-NX (git.ryujinx.app) et Citron (git.citron-emu.org) : leurs
serveurs n'ont pas répondu le 01/10 ; à réexaminer si Eden déçoit. Firehouse ne recommandant rien pour la Switch,
Frogtend propose Eden d'office.
Collection actuelle de Seb (30/09) : MS-DOS et Nintendo 64 seulement ; elle guidera les priorités.

**Switch — Seb est d'accord (30/09)** et donne les candidats actuels, à départager en lisant leurs sources officielles
(dépôts, dernières versions, mode portable, clés) avant de choisir :
- **Eden** : issu de l'écosystème de yuzu, réputé le plus stable et le plus compatible (PC et Android) ;
- **Ryubing / Kenji-NX** : les forks qui reprennent Ryujinx (réputé pour la précision de son émulation) ;
- **Citron** : autre fork de yuzu, avec gestionnaire de mods et de sauvegardes ; ses versions changent vite.

Frogtend ne fournit jamais les clés ni le micrologiciel : ils viennent de la Switch de la personne.

### Lot 4 ter — Le menu universel en jeu (OSD) (demandé par Seb le 30/09)
**Une combinaison de touches universelle** (à la manette, et au clavier), la même dans **tous les jeux et tous les
émulateurs**, en **Frogtend comme en Taodbox**, ouvre un menu simple de Frogtend par-dessus le jeu. On n'a plus
besoin des menus des émulateurs. Actions voulues :
- **reprendre** / **réinitialiser** (reset) / **arrêter** le jeu (retour à la ludothèque, parties mises à l'abri) ;
- **lire les livrets et informations** du jeu : manuel, solution, astuces, fiche — déjà gardés en local (lot 2) ;
- **activer ou couper des codes de triche** (lien avec le lot 8) ;
- **changer de CD / de disque** (jeux sur plusieurs disques) ;
- plus tard, selon les besoins : sauvegarde et chargement rapides, choix du profil de manette (Wiimote verticale ou
  horizontale…), etc.

Pistes techniques, **à vérifier dans la documentation officielle avant de coder** :
- Frogtend lit lui-même la manette en fond pendant la partie (pour reconnaître la combinaison quel que soit
  l'émulateur) et affiche une fenêtre par-dessus le jeu. Il faudra sans doute un plein écran « fenêtré sans
  bordure » dans les émulateurs, pour qu'une fenêtre puisse passer au-dessus.
- Pour agir dans l'émulateur : RetroArch accepte des commandes par le réseau local (réinitialiser, quitter,
  changer de disque, triches…) ; pour les autres, les raccourcis que Frogtend leur aura réglés ; sinon, fermer
  proprement le processus.
- La combinaison doit éviter les conflits avec celles déjà posées en 0.8.0 (Select + Start, L3 + R3) : elle les
  remplacera sans doute.

Ordre proposé : **avant Taodbox** (lot 5), qui s'en sert. À valider avec Seb.

**Recherche faite le 30/09** : voir [RECHERCHE-MENU-EN-JEU.md](RECHERCHE-MENU-EN-JEU.md) (possible / impossible,
émulateur par émulateur, avec les preuves). Point bloquant à mesurer en premier : **Frogtend lit-il la manette quand
le jeu a le focus ?** (XInput, et SDL pour les manettes PlayStation/Switch).

**Décisions de Seb (30/09)** : combinaison ~~Select + Start~~ → **Select + R1 tenus 1 s** (changée par Seb le 04/10 : Select + Start sert dans certains jeux) à la manette, touche **Pause/Attn** au
clavier (réglables dans les Options) ; SDL3 embarqué (compilé dans le programme, aucune DLL).

**Avancement** : ✅ réglages de pilotage des émulateurs (0.10.0) ; ✅ **menu au clavier** (0.11.0) : touche
Pause/Attn (réglable : Arrêt défil, Ctrl+Maj+M), armée pendant la partie seulement ; fenêtre « menu-jeu » toujours
au-dessus : reprendre, sauvegarde et chargement rapides, disque suivant, manuel et documents, recommencer, quitter
(confirmés). À vérifier en vrai avec Seb (aucun jeu lancé par l'agent). Reste : la **manette** (après la sonde),
les triches (lot 8), et le choix de la manette (Wiimote…) depuis le menu.

**⏳ En attente de Seb : l'essai de la sonde avec les vraies manettes** (il ne peut pas tout de suite).
`outils/sonde-manette` (construite le 30/09) : la lancer, appuyer sur chaque manette, puis dans un jeu au premier
plan, et laisser finir les 3 minutes ; le journal `sonde-manette.txt` dit quelles manettes restent lisibles en
arrière-plan. En attendant, on avance sur tout ce qui n'en dépend pas : déclenchement au CLAVIER, fenêtre du menu
par-dessus le jeu, réglages de pilotage des émulateurs (pause à la perte du focus, plein écran sans bordure,
raccourcis F13–F24, commandes réseau de RetroArch).

### Lot 5 — Taodbox
Démarrage avec `--taodbox`, plein écran, entièrement à la manette. Déclaration comme application Sunshine/Apollo.
La sortie est propre : le jeu est fermé, le bureau rendu et la fin de session signalée. Premier essai mesuré avec
Seb.

**✅ Première version en 0.16.0** (à essayer sur la télé avec Seb) :
- **🛋 Taodbox** dans la barre du haut, ou **`Frogtend.exe --taodbox`** (pour Sunshine/Apollo) : plein écran,
  barre de titre cachée, **échelle ×2** (charte § 7), marge de 5 % pour la télé.
- **La manette pilote TOUS les écrans** (choix du joueur et pavé du PIN, fenêtres de confirmation, Taodbox) : croix
  ou stick gauche = déplacement selon la géométrie (jamais piégé), A = valider, B = Échap. Lu par l'API Gamepad de
  WebView2 (Taodbox est au premier plan) ; les flèches du clavier font pareil.
- Les jeux de CE PC en grandes jaquettes, les plus récemment joués d'abord, filtre par console ; A lance (installe
  d'abord si besoin) ; à la fin du jeu, Taodbox revient au premier plan tout seul.
- Lancé par `--taodbox` : bouton **⏻ Quitter** (ferme Frogtend, donc la session Sunshine se termine) ; sinon
  **🖥 Bureau**. **👥 Changer de joueur**.
- **Pas encore** : la combinaison manette du menu en jeu (attend la sonde), la déclaration automatique dans Sunshine
  (Frogtend n'écrit pas dans sa configuration : à faire par Seb, mode d'emploi dans A-TESTER), la mesure de latence.

### Lot 6 — Demander un jeu absent
Recherche dans la base LaunchBox (`/recherche`) et envoi de la demande (`/demandes`). La réponse est neutre si la
demande est refusée.

**✅ Livré en 0.12.0** : menu « Demander un jeu » ; recherche dans toute la base LaunchBox (forme de `/recherche` relevée
sur le vrai Firehouse le 30/09 : `{ok, resultats: [{launchbox_id, titre, titre_fr, plateforme, annee, genres,
developpeur, jaquette, deja}]}`) ; un jeu déjà possédé ou déjà cherché ne se redemande pas ; demande confirmée,
puis `POST /demandes {launchbox_id}`. Les jaquettes LaunchBox (site extérieur) ne s'affichent pas : la politique de
sécurité de l'application n'autorise que les images de Frogtend. **Pas encore essayé en vrai** (une vraie demande
crée une entrée chez Firehouse : à faire par Seb).

### Lot 7 — L'assistant jeux
Une conversation avec l'assistant de Firehouse. Il **propose** des actions locales, que l'utilisateur voit et
accepte avant qu'elles s'exécutent ; chaque action est journalisée et, si possible, réversible.

**✅ Livré en 0.14.0** : menu « Assistant » (conversation générale) et « 💬 Demander à l'assistant » sur la fiche d'un jeu
(conversation de ce jeu). Essai réel le 01/10 : « Comment je lance ce jeu ? » sur Dune → réponse en 5 s, Markdown,
action `lancer` avec `{emulateur, fichier, media_id}`. Conversations gardées en mémoire seulement (jamais sur le
disque), oubliées à la fermeture du profil ; 40 derniers messages envoyés, 4 000 caractères chacun. Actions
**exécutées après un oui** : lancer (installer d'abord si besoin), installer, voir la fiche pour l'ajouter, demander
un jeu, ouvrir une page (http/https seulement). **Refusées pour l'instant** : configurer, cheat, mod (lot 8). Chaque
décision (acceptée/refusée) est notée au journal. Réponse rendue par un Markdown simple et sûr (aucun HTML exécuté).

### Lot 8 — Mods et outils
Cheat Engine et les tables FearLess, Nexus Mods (par son API), les trainers, les autres sources du brief § 1.5.

**Décisions de Seb (02/10)** :
- ~~**Pas d'API Nexus Mods** (trop chère).~~ Remplacé le 19/10 : la clé d'API PERSONNELLE de chaque
  utilisateur est gratuite et « ne demande aucune approbation » (annonce officielle de Nexus) ; voie `nxm://`
  enregistrée par l'installeur, livrée en 0.82.0.
- **Cheat Engine : Frogtend peut l'installer**, mais **une version propre** (sans les logiciels en plus que propose
  son installeur officiel) : trouver la source ou la méthode (installation silencieuse qui refuse les offres, paquet
  sans offres…) en lisant la doc et les sources officielles.
- **Frogtend ne télécharge PAS lui-même** les bases de triche (libretro, autres émulateurs) ni les listes de mods :
  ces informations seront **fournies par Firehouse, jeu par jeu** (besoin n° 13 de BESOINS-API.md).
- **Copie de sauvegarde du jeu avant un mod : proposée** (pas obligatoire), avec un **avertissement** si on la refuse.

**Cheat Engine, relevé le 02/10** : le dépôt GitHub officiel ne publie que les sources (aucun paquet) ; le site
officiel dit lui-même que **l'installeur sans logiciels en plus est réservé aux membres de son Patreon**. Pistes (à
choisir avec Seb) : (a) Seb récupère l'installeur propre (Patreon) et le confie à Firehouse, qui le sert à Frogtend ;
(b) installation silencieuse de l'installeur public en refusant les offres : impossible à garantir sans essai.

**✅ Décision de Seb (02/10, finale)** : les mises à jour de Cheat Engine sont rares → **Seb l'installe lui-même sans
les logiciels en plus, en fait un zip et le confie à Firehouse**, qui le **distribue** à tous (contrat 14, `type:
direct`, `sha256`). Firehouse **prévient Seb** quand une nouvelle version sort ; Seb met à jour le zip sur Firehouse,
qui le transmet à tous les Frogtend. (Ce qui suit est la réflexion qui a mené là.)

**Relevé dans les sources de Cheat Engine (02/10, `Cheat Engine/ceregistry.pas`)** : ses réglages vont dans le
**registre** (`HKCU\Software\Cheat Engine`), sans option portable. La copie zippée marche, mais laisse des réglages
dans le registre (« effet pieuvre »). Piste, **à annoncer à Seb avant tout (registre)** : Frogtend exporterait cette
clé par profil après usage et la remettrait avant (`reg export` / `reg import`), ce qui donnerait aussi des réglages
Cheat Engine par profil. **✅ 0.18.0–0.19.0** : réglages par profil (registre), et **🧰 Brancher Cheat Engine sur le
jeu** (fiche du jeu et menu en jeu) par un script `autorun\frogtend.lua` posé par Frogtend (fonctions relevées dans
celua.txt : getCheatEngineDir, fileExists, openProcess, loadTable, createTimer). Extensions du forum
(*Set Memory Region for Emulator*, *Dosbox base finder*, taille du texte) : à ajouter au zip par l'agent Firehouse,
à la demande de Seb (02/10). **✅ Accord de Seb (02/10) pour le registre** : Frogtend sauvegarde d'abord la clé existante
(jamais rien effacé sans copie vérifiée), puis la remet par profil avant de lancer Cheat Engine et la range à sa
fermeture.

**Proposition de Seb (02/10)** : Firehouse fournit à Frogtend un Cheat Engine **portable et propre**, de deux façons
possibles : (1) chaque semaine, vérifier la version ; si nouvelle, l'**installer dans un bac à sable**, puis zipper
SEULEMENT son dossier d'installation ; (2) le **construire depuis le dépôt git** officiel. (Pas de version portable
officielle gratuite : copier le dossier installé en donne une.) Côté Frogtend : il le reçoit comme un émulateur
décrit (contrat 14 : `type: direct`, `programme`, `sha256`), sans rien de plus à coder. Avis de l'agent : voir la
réponse du 02/10 (bac à sable d'abord ; points à vérifier : réglages dans le registre, pilote noyau).

**✅ 0.17.0 (partie 1, contre le contrat 13/14, routes Firehouse à venir)** :
- écran **🎯 Triches et mods** sur la fiche d'un jeu : codes de l'émulateur du jeu (correspondance incertaine
  signalée), posés sur demande dans le dossier du **profil** (`nom_fichier`/`dossier`/`base` de Firehouse, chemin
  vérifié, fichier différent gardé à côté) ; tables Cheat Engine et mods ouverts dans le navigateur ; **copie du jeu
  proposée avant un mod** (taille annoncée), avertissement si refusée ;
- **émulateurs décrits par Firehouse** (forks compris : Ryubing, Citron…) installables : Firehouse résout le paquet,
  Frogtend vérifie l'empreinte, crée le marqueur portable, trouve le programme (ou le fait choisir).

### Lot 9 — Jeux gratuits des boutiques

**Décision de Seb (02/10)** : les jeux possédés des boutiques (installés ou non) vont **dans la ludothèque principale,
avec les autres** (probablement sous la plateforme PC), **filtrables** par boutique et par « installé ou non ». Pas
d'écran à part au final (« 🛒 Boutiques » sert à régler et importer).
**✅ 0.23.0** : les jeux de Steam et de GOG Galaxy entrent dans la ludothèque (cache local du profil) sous la plateforme
**Windows**, avec un **id négatif** stable (`boutique:clé`, le même jeu vu par Steam et par Galaxy n'apparaît qu'une
fois) ; le catalogue de Firehouse ne les montre jamais ; une synchronisation de Firehouse ne les retire jamais.
Filtres de « Ma ludothèque » : **Boutique** (Firehouse, Steam, GOG, Epic, Xbox, Ubisoft, EA) et **Installés / Pas
installés** (jeux de Firehouse : installés sur ce PC). Panneau : ▶ Jouer / ⬇ Installer par Steam ou GOG Galaxy ;
double-clic pareil ; jaquettes de boutique par le protocole des jaquettes.

**Récupération automatique des jeux offerts — recherche GitHub (02/10, demande de Seb)** : la référence est
**vogler/free-games-claimer** (4 238 ★, actif au 01/10/2026, AGPL-3.0, JavaScript + Playwright) : Epic, Prime Gaming,
GOG. Méthode : un navigateur automatisé connecté UNE fois à chaque compte (session gardée dans son profil), qui passe
sur les pages des jeux offerts et clique « Obtenir ». Limites qu'il dit lui-même : captcha d'Epic (problème #183
ouvert), double authentification à saisir. Variante Python : P-Adamiec/Free-Games-Claimer-Remaster (374 ★).
**Licence AGPL : s'inspirer de la méthode, ne pas copier son code** (Frogtend est en Apache 2.0). Risque : les conditions
d'utilisation des boutiques (automatisation) — à dire à Seb. Piste Frogtend : une fenêtre WebView2 où la personne se
connecte elle-même (pages officielles, Frogtend ne voit pas le mot de passe), puis des clics automatisés ; si un
captcha apparaît, la fenêtre se montre. La liste des jeux offerts d'Epic est publique (sans compte).
**Décision de Seb (02/10)** : on essaie **B (récupération automatique)** ; en cas d'échec, **A** (Frogtend montre les jeux
offerts de la semaine et ouvre la page officielle ; la personne clique « Obtenir »).
**Décision de Seb (20/11)** : l'obtention automatique est ouverte à TOUS les profils, mineurs compris, tant que le jeu
est gratuit (« peu importe ») — même si « Add to library » d'Epic vaut déclaration d'avoir plus de 18 ans.
**✅ 0.24.0 (Epic)** : liste publique (`freeGamesPromotions`, vérifiée le 02/10 : System Shock 2 25th Anniversary
Remaster et BURIED STARS jusqu'au 08/10) ; « 🔑 Se connecter à Epic » (page officielle, navigateur PROPRE AU PROFIL dans
`profils\<id>\navigateur`) ; « 🎁 Obtenir » ouvre la page `/en-US/p/<slug>` CACHÉE, le script `ressources/gratuits/
epic.js` clique Get → licence → Place Order → I Agree et rend le résultat par le titre ; connexion requise, captcha ou
échec → la fenêtre s'affiche (repli A) ; case « les obtenir tout seul » (par profil, 1 fois par jour, désactivée par
défaut). **Pas encore essayé en vrai** (compte Epic de Seb). ~~Reste : Prime Gaming, GOG~~ **✅ 0.36.0** : GOG (bannière
du jeu offert, puis l'adresse officielle `/giveaway/claim` : « {} » = ajouté, « Already claimed » = déjà) et Prime
Gaming (offres « Claim » prises sur Amazon ; offres d'autres boutiques — code GOG/Legacy, compte Epic/EA à relier —
COMPTÉES et laissées à finir sur la page affichée) ; méthode relevée dans vogler/free-games-claimer (rien n'est copié) ;
connexion propre au profil ; cases « tout seul » (GOG chaque jour, Prime chaque semaine). GOG inscrit à sa lettre
d'information quand on prend un jeu offert : Frogtend NE change PAS les réglages du compte (à décider avec Seb). Pas de
jeu offert GOG le 02/10 : la bannière n'a pas pu être vue en vrai (script tolérant aux noms de classes).
**📌 Rappel de Seb (13/12) — à ne pas oublier, à reprendre après le lot en cours** : (1) les jeux offerts d'**Amazon** (récupération comme avec Epic) : Prime Gaming a DÉMÉNAGÉ sous **Luna** — page officielle `luna.amazon.fr/claims/home`, onglets « Tous / Récupérez des jeux / Jouer maintenant » ; les offres sont presque toutes des clés EPIC (« Récupéré » puis « Comment jouer ») ou des jeux Amazon (« Jouer ») → le script Prime de 0.36.0 est sans doute périmé, à revoir sur la nouvelle page ; (2) les **jeux Luna** (jeu en nuage, « Jouez avec Prime ») dans la ludothèque ; (3) **Legacy Games Launcher** (Seb l'a) : importer ses jeux ; (4) **ses jeux Microsoft / Xbox** hors Minecraft : il pense n'en posséder qu'un, **Eiyuden Chronicle: Rising** (capture de l'application Xbox, 13/12 : « Xbox Play Anywhere », bouton « Installer » = possédé mais pas installé ; « L'approbation de l'administrateur est requise pour l'installation » → droits admin à annoncer). Rien d'essayé ; comptes de Seb : annoncer avant, jamais sans lui. **Cadrage Amazon/Luna (19/12, lecture seule)** : le script Prime de 0.36.0 (`ressources/gratuits/prime.js`, `gratuits.rs` ~208-216) vise `gaming.amazon.com` et des textes ANGLAIS → périmé (sur Luna il se tait, attente de 300 s puis échec) ; projets libres (vogler `dev`, Remaster) : adresse `luna.amazon.com/claims/home`, `data-a-target` presque inchangés (`offer-list-FGWP_FULL`, `FGWPOffer` bouton = Amazon / lien = autre boutique, + `item-how-to-play`), liste chargée au défilement ; clés Epic = compte à relier ; boutiques tierces de Luna retirées en 2026 (presse). Amazon Games INSTALLÉS : lecture de `GameInstallInfo.sqlite` + `amazon-games://` déjà codée (`boutiques_pc.rs`), jamais essayée (lanceur absent de Venkman). Bibliothèque Amazon possédée : non lue (Lot D jamais commencé). Luna en nuage : navigateur seulement (appli Windows arrêtée en 2023), adresse d'un jeu non vérifiée. Legacy : `%APPDATA%\legacy-games-launcher\app-state.json` (12 cadeaux Prime ; contient un JETON EN CLAIR et l'adresse mail : ne jamais lire ces champs). Découpage proposé : L1 relevé de la page Luna avec Seb (sans clic) ; L2 script Luna lecture + connexion détectée, sans dépendre de la langue ; L3 récupérer (offres Amazon seulement ; Epic = ouvrir la page de liaison ; codes montrés en fenêtre) ; L4 Amazon Games installés (essai réel) ; L5 bibliothèque possédée ; L6 cartes Luna en nuage ; L7 Legacy ; puis Xbox. **Décisions de Seb (19/12)** : (1) ordre = offres Luna d'abord (L1-L3), puis Amazon installé et possédé, puis cartes Luna en nuage, puis Legacy, puis Xbox ; (2) Frogtend RÉCUPÈRE lui-même les offres Amazon (bouton + case « tout seul » décochée par défaut, offres Amazon seulement) ; (3) offres Epic (compte à relier) : Frogtend NE FAIT RIEN de plus que dire « ce jeu se récupère sur Epic » (pas de page de liaison ouverte) ; (4) jeux Luna en nuage : OUI plus tard, carte « ☁ Luna », ▶ Jouer dans Edge ; à la télé, l'appli Luna de la box. **Relevé L1 avec Seb (19/12)** : `gaming.amazon.com/home` redirige vers Luna, page en FRANÇAIS (fil « luna › Récupérer des jeux », langue « FR », nom du compte en haut à droite) ; la connexion dans la fenêtre du profil marche (WebView2, sans captcha vu) ; le vieux script Prime reste « En cours… » 5 min puis la fenêtre s'ouvre (comme prévu) ; « 🔑 Se connecter » ne disparaît jamais ; libellés vus : bandeau « Obtenir le jeu », onglets « Tous / Récupérez Des Jeux / Jouer Maintenant », rubrique « Les Meilleurs Jeux À Récupérer », pastille EPIC sur les vignettes des offres Epic. **Relevé L1, étape 2 (19/12)** : onglet « Récupérez Des Jeux » = grille de cartes (titre, pastille de boutique en bas à droite de la vignette : EPIC, gog.com, couronne = jeu Luna) ; bouton sous la carte : « Récupérer le jeu » (pas encore pris), « ✔ Récupéré » (déjà pris), « Jouer » (jeu Luna en nuage, ex. Arcadia Fallen) ; fiche d'une offre (clic sur la carte) : fil « luna › Récupérer des jeux › <titre> », « Disponible via <date> (en N jours) », pastille « Nouveau », « Envoyer dans votre bibliothèque Epic Games Store : <compte Epic relié> » (NOM DU COMPTE AFFICHÉ : jamais lu ni journalisé par Frogtend), bouton « Obtenir le jeu ». Compte Epic de Seb DÉJÀ relié à Amazon. **Souvenirs de Seb (19/12) — 4 sortes d'offres** : Amazon = un clic suffit ; Epic (compte relié) = un clic mène à une page où l'on clique « Obtenir le jeu » ; GOG = un clic mène à une autre page où il faut encore cliquer pour récupérer ; Legacy Games = saisir DEUX FOIS l'adresse mail du compte Legacy et le code fourni. **Décisions de Seb (19/12, après le relevé)** : (1) offre EPIC : si la page dit le compte Epic DÉJÀ relié, Frogtend clique « Obtenir le jeu » et vérifie « Récupéré » ; non relié = « ce jeu se récupère sur Epic » (jamais de liaison de compte) ; (2) offre GOG : Frogtend suit la page GOG et fait le dernier clic, vérifie ; connexion GOG demandée = la fenêtre s'affiche ; (3) **VISION de Seb** : « automatiser le plus possible » — les offres listées dans UNE FENÊTRE DE FROGTEND, un clic « Récupérer » sur un jeu ou « Tout prendre », et Frogtend fait tout le reste, Legacy Games COMPRIS (adresse mail du compte Legacy + code) ; et une récupération automatique PROGRAMMABLE de tous les jeux (par ex. une fois par semaine). Conséquence à cadrer : l'adresse Legacy est demandée une fois à la personne et rangée dans le coffre de Windows du profil (jamais journalisée ni affichée en entier), jamais lue dans `app-state.json` du lanceur Legacy. **Découpage (19/12)** : LU1 = la liste des offres dans Frogtend + connexion détectée (lecture seule) ; LU2 = Récupérer / Tout prendre (Amazon, Epic relié, GOG) + récupération programmée ; LU3 = Legacy (adresse au coffre). **Cadrage UI de LU1 (19/12, expert interface)** : composant partagé `OffresLuna.svelte`, page bureau `/boutiques/luna` + sous-page Taodbox `/taodbox/luna` (pas une fenêtre 440 px) ; 3 sections « 🎁 À récupérer » (date limite la plus proche d'abord) / « ☁ À jouer en nuage » / « ✅ Déjà récupérés » repliée ; pastille de boutique en `.tag` texte ; jamais le nom des comptes Amazon/Epic ; boutons de LU2 présents en aria-disabled ; une ligne `role=status` (lecture, non connecté, page changée, hors ligne, pas Prime) ; lecture en WebView cachée SANS jamais afficher la page Amazon (délai ~60 s relancé à chaque progrès), remise par la voie `frogtend.invalid` découpée de GOG (`lire_remise_gog`) ; dernière liste gardée PAR PROFIL avec sa date ; connexion détectée par script + `gratuits-connecte` comme Epic, sur repère non textuel ; vignettes par `boutique.localhost/image/` → BLOQUANT : ajouter l'hôte des images Luna à `image_autorisee` (forme stricte) et passer `?largeur=` à `image_reduite` ; bloc Boutiques → « 📦 Amazon Prime (Luna) » + résumé + « 🎁 Voir les offres » ; case « tout seul » Prime masquée et son appel hebdomadaire NEUTRALISÉ en LU1 (relançait le script périmé). Non vérifié : hôte des images, chargement au défilement dans une WebView cachée. **Décisions de Seb (19/12)** : (1) une PAGE à part (« 🎁 Voir les offres » depuis le bloc Amazon, même page dans Taodbox) ; (2) connexion à Amazon au BUREAU seulement, comme Steam et GOG (Taodbox le dit ; voir et récupérer marchent au canapé). **Relevé (19/12)** : vignette d'une offre = `https://m.media-amazon.com/images/I/71BlCQMmcSL._FMwebp_.jpg` (hôte `m.media-amazon.com`, chemin `/images/I/<id>.<modificateurs>.jpg`). ✅ **LU1 codé, relu (experts interface + sécurité : B1 clic d'onglet gardé, diagnostic sans nom, connexion prouvée par c1, verrou, remise acceptée seulement depuis Luna…), corrigé : 0.273.0 (19/12), essais de Seb à faire.** **1er essai (19/12)** : lecture en coulisse OK, les 8 offres lues et rangées (1 à récupérer, 1 en nuage, 6 récupérées : le défilement marche en WebView cachée) ; DÉFAUTS : pastille « Autre boutique » partout (la pastille EPIC/gog.com de la vignette n'est pas reconnue) ; vignettes en largeur rognées en 2/3. Remarque de Seb (19/12) : « j'ai bien plus de jeux en cloud qu'un seul » → LU1 ne lit QUE l'onglet « Récupérez Des Jeux » (où un seul jeu se joue en nuage) ; le catalogue en nuage de Prime est dans l'onglet « Jouer Maintenant » : c'est le lot L6 « cartes Luna en nuage » (décision du 19/12 : oui, plus tard). Section de LU1 à renommer pour ne pas laisser croire que c'est tout. À regarder au 1er essai : nombre de cartes avant/après défilement dans le journal (WebView cachée), redirection de l'entrée (« hors-luna » au journal = une page Amazon intermédiaire), format des vignettes. **Relevé réel des pastilles (20/12, `luna-releve.json`, 8 cartes)** : la boutique n'est PAS dans la page (aucun alt, title ni repère), mais l'adresse de chaque offre se termine par elle : `/claims/<nom>-epic/…`, `-gog`, `-aga` (Arcadia Fallen, offre Luna/Amazon). Indice à brancher avec LU2 (pastille « supposée » d'après l'adresse, CONFIRMÉE sur la fiche au moment de récupérer) ; le relevé masque aussi des titres de jeux (masquage trop large, sans gravité : jamais affiché). **Cadrage LU2 (20/12, experts interface + sécurité)** puis **décisions de Seb (20/12)** : (1) **en deux temps** : **LU2a** = pastille « supposée » d'après l'adresse + « Récupérer » pour Amazon et Epic relié, avec un relevé sûr au 1er essai réel sur The Coma 2B (repères et nombres seulement, aucun texte de compte) ; **LU2b** = GOG + « Tout prendre » + récupération programmée ; (2) en mode PROGRAMMÉ, si GOG (ou une page) demande une connexion ou une saisie : **la fenêtre s'ouvre** (choix de Seb, contre la recommandation « noter seulement ») — Frogtend n'y saisit jamais rien ; à cadrer en LU2b : pas par-dessus un jeu ni Taodbox (attendre la sortie) ; (3) l'interrupteur « Récupérer tout seul les nouvelles offres (une fois par semaine) » est **sur la page des offres** (même composant au bureau et au canapé), éteint par défaut, par profil, sur une CLÉ NEUVE (jamais l'ancienne `gratuits.prime`, qui pourrait déjà valoir oui) ; le bloc Boutiques n'en montre que l'état ; (4) pastille supposée = « Epic ? » neutre en pointillés (`var(--line)`), pleine une fois confirmée sur la fiche. Garde-fous retenus (sécurité) : liste blanche d'action à part (`luna.amazon.<pays>` `/claims/home` et `/claims/<slug>/dp/amzn1.pg.item.<uuid>` seulement ; `/ap/*` = déconnecté ; tout autre chemin Amazon, `epicgames.com` = refus et arrêt) ; un seul `cliquer(b)` : repère non textuel + libellé exact (« Obtenir le jeu », « Récupérer le jeu », « Get game », « Claim game »), unique, mots interdits FR/EN sur le bouton et ses ancêtres (achat, abonnement, essai Prime, prix, lier/connecter…), un clic par élément ; Epic relié = ligne « Envoyer dans votre bibliothèque Epic Games Store » testée par préfixe, jamais capturée ; preuve = fiche rechargée sans clic qui montre « Récupéré » ; Epic : dire « envoyé à Epic », pas « dans ta bibliothèque » ; Legacy et cartes en nuage jamais touchées ; vrai drapeau d'annulation ; focus repris sur la carte suivante après une récupération. ✅ **LU2a codé, relu (sécurité : 0 bloquant, 7 importants — fiche liée à l'offre demandée, jamais « rien n'a été fait » après un clic, preuve dans le bloc du bouton ×2 lectures, mots interdits en racines, nonce, gardes testées ; interface : 6 importants), corrigé, 15 mutations rouges : 0.274.0 (20/12).** Écart accepté pour le 1er essai : bouton de fiche reconnu au libellé exact seulement (repère relevé, à exiger ensuite). « Epic non relié » n'est pas reporté d'une lecture à l'autre (la personne a pu relier son compte). Bouton « Arrêter » : avec « Tout prendre » (LU2b). **Demande de Seb (21/12)** : la connexion de Frogtend à **EPIC** se perd tout le temps (contrairement à Amazon et GOG, qui tiennent) : « c'est pénible, et surtout un gros frein pour la récupération automatique ». À étudier (documentation d'Epic d'abord, lecture seule) AVANT LU2b : pourquoi la session Epic de la fenêtre du profil expire (cookies de session non persistants ? jeton court sans rafraîchissement ? WebView2 qui efface ?), et comment la garder sans jamais toucher aux secrets ; cadrer avec les experts, puis proposer à Seb. **Étude (22/12, lecture seule)** : le magasin de cookies du navigateur du profil EST gardé (`profils/<id>/navigateur`, Cookies modifié le 22/12, dossier jamais recréé depuis le 18/11 ; aucun effacement ; l'oubli Steam/GOG ne vise que ses domaines exacts) ; la connexion survit aux redémarrages ≥ 2 h 45 puis meurt avant le lendemain (journal : 04/12, 10/12, 19/12) = signature d'une connexion Epic NON RETENUE (~8 h sans le cookie « remember me » `EPIC_SSO_RM`, source tierce : fork feldorn de free-games-claimer #168 ; aide Epic « Remember me ») ; GOG tient grâce au jeton au coffre, Amazon par des cookies longs. Piste : connexion par Google (pas de « Se souvenir de moi »). Solutions : (1) se reconnecter par adresse + mot de passe Epic avec « Se souvenir de moi » (essai : journal le lendemain) ; (2) Frogtend lit les seuls NOMS des cookies .epicgames.com (comme `CookieSansValeur` de l'oubli Steam) et dit « connecté pour quelques heures seulement » si `EPIC_SSO_RM` manque ; (3) guider dans les toasts ; (4) récupérer juste après la vérification au démarrage. Écartés : visites de maintien, jetons OAuth hors navigateur. **Réponses de Seb (22/12)** : il se connecte à Epic par le bouton GOOGLE (cause très probable : pas de « Se souvenir de moi ») ; OUI à la solution (2) avec LU2b (lecture des seuls NOMS des cookies Epic + phrase « connexion retenue quelques heures seulement » + toasts qui conseillent « Se souvenir de moi »). Essai d'abord : reconnexion par adresse + mot de passe Epic avec la case cochée, puis journal le lendemain. Fait le 22/12 vers 17:25 (Epic a demandé un code par SMS : à dire dans la phrase d'aide de LU2b — une vérification en deux étapes peut être demandée, Frogtend n'y touche jamais) ; relecture du journal après le 23/12 17:30. **Cadrage LU2b (22/12, experts interface + sécurité, lecture seule)** : socle présent (verrou, annulation, ligne d'état, focus, barre) ; à créer : fenêtre VISIBLE distincte pour GOG (la fenêtre d'action Luna reste invisible, testée), 3e liste blanche GOG liée à l'offre (`/redeem` seulement, login = déconnecté), code GOG = secret jamais affiché/noté/journalisé ; noms des cookies Epic par `CookieManager().GetCookies` de WebView2 (jamais `Value`, jamais les autres domaines), booléen « Se souvenir de moi » ; boucle « Tout prendre » côté interface avec annonce chiffrée (N par boutique, ~M min), plafond 10, arrêt au 1er signal anormal (y compris un clic sans preuve), résultat « à vérifier » en plus ; fenêtre jamais par-dessus un jeu ni Taodbox (vérifiée dans le cœur avant de la montrer, sinon reportée) ; clé neuve `gratuits.lunaHebdo`, l'ancienne `gratuits.prime` jamais relue. **Décisions de Seb (22/12, formulaire)** : (1) LU2b en QUATRE versions essayées l'une après l'autre : **LU2b-1** alerte connexion Epic non retenue ; **LU2b-2** « Tout prendre » + « Arrêter » + bilan (Amazon et Epic) ; **LU2b-3** GOG (après un relevé du parcours avec Seb) ; **LU2b-4** récupération hebdomadaire ; (2) si GOG demande le code, **Frogtend le TAPE lui-même** (seulement le code de l'offre, jamais un mot de passe ni une adresse ; jamais affiché ni noté) ; (3) hebdomadaire = à l'ouverture ET par un minuteur quand Frogtend reste ouvert, jamais pendant un jeu ni dans Taodbox. Choix par défaut annoncés à Seb : confirmation chiffrée et plafond 10 avant « Tout prendre » ; en passage programmé, une fenêtre à ouvrir n'arrête pas les offres Amazon/Epic, elle est reportée au bureau. ✅ **LU2b-1 codé, relu (interface : toasts trop courts, « demain » faux, focus, alerte effacée sans preuve ; sécurité : « Me reconnecter » sur un compte déjà connecté ne montrerait pas la case → déconnexion d'Epic dans le navigateur du profil SEULEMENT, après accord, preuve par relecture des noms ; union de 3 adresses), contre-relecture (0 bloquant ; 4 importants corrigés : garde de la fenêtre Epic à chaque passe et refus croisés, refus ≠ non prouvé, profil passé au cœur, numéro d'ouverture ; 19/28 mutations tuées puis tests ajoutés) : 0.278.0 (22/12).** À vérifier au 1er essai : domaine réel de `EPIC_SSO_RM` (journal « présent » attendu), formulaire Epic après effacement. ✅ **LU2b-2 codé (« Tout prendre » Amazon + Epic relié, annonce chiffrée, plafond 10, arrêt au 1er signal anormal, bilan, étape gardée dans toutes les phases + forme d'adresse fermée pour le diagnostic d'Unrailed!), relu (interface : 5 importants — focus au retour et carte qui sort, toast court, Epic à relier compté à part, aria-valuetext ; sécurité : 0 bloquant, 2 importants — profil passé à recupererUne, compteur d'ouvertures de profil contre A→B→A ; 21/26 mutations puis tests ajoutés), corrigé : 0.279.0 (23/12).** Diagnostic du 23/12 (Unrailed!) : clic réussi (page de remerciement vue), relecture de la fiche finie en « absent » sans étape gardée → étape et forme de page désormais au journal. **Demande de Seb (23/12)** : les offres Luna doivent aussi être RELUES (lecture seule, sans rien récupérer) à l'ouverture de Frogtend ET par une minuterie quand il reste ouvert — constaté : le bloc Amazon disait « rien à récupérer » (liste du 21/12) alors qu'Unrailed! était arrivé ; seule l'ouverture de la page relisait (> 6 h). À faire avec LU2b-4 (même minuterie que la récupération hebdomadaire ; jamais pendant un jeu ni dans Taodbox ; lecture en coulisse invisible), le bloc Boutiques montrant alors une liste à jour. **Ordre changé (Seb, 23/12)** : LU2b-4 passe AVANT LU2b-3 — aucun exemple GOG chez Seb (ses 8 offres récupérées sont toutes Epic, rien à récupérer) ; LU2b-3 attend la prochaine offre GOG réelle : LU2b-4 la repérera, elle sera gardée SANS être récupérée et le relevé du parcours (où Luna range le code, page `gog.com/redeem`) se fera avec Seb. **Cadrage LU2b-4 (23/12, experts UI, lancement, sécurité ; fichiers `cadrage-lu2b4-*.md` du scratchpad) et décisions de Seb** : (1) une offre NOUVELLE en cours de semaine est signalée (pastille sur l'onglet Boutiques et « 🎁 Offres Prime » au canapé, toast court une fois) et prise au passage de la semaine, jamais tout de suite ; (2) ajouter la détection Windows du plein écran / « ne pas déranger » (`SHQueryUserNotificationState`, sans registre ni droits admin) pour ne rien lancer pendant un jeu lancé HORS de Frogtend ; fiabilité à vérifier en vrai (jeux sans bordure) ; (3) un profil mineur peut cocher lui-même la récupération hebdomadaire, comme les autres ; (4) les passages automatiques Epic, GOG et PS Plus sont corrigés dans le même lot : même garde « pas pendant un jeu ni dans Taodbox » (dans le cœur, avant chaque passage et chaque `show()`), même minuterie (un tour toutes les 30 min, une seule chaîne l'un après l'autre car ils partagent le dossier du navigateur du profil), plus de fenêtre qui prend le premier plan pendant une partie, date notée seulement après un passage abouti. Règles retenues : accord hebdo rangé par le CŒUR dans le dossier du profil (jamais seulement dans les réglages restaurables ; restauré ou illisible = à redonner), lié à la connexion Amazon du moment (compteur de connexions, jamais d'empreinte du compte) ; jamais pour un profil non ouvert ; passage = relecture fraîche puis la boucle de LU2b-2 sans la fenêtre de confirmation (fonction distincte, jamais un booléen « sans confirmer ») ; plafonds tenus par le cœur (10 offres, 7 jours) ; arrêt `pause` si une partie démarre (l'offre en cours finit invisible) ; bilan gardé jusqu'au retour au bureau ; relecture en coulisse au plus toutes les 6 h, qui n'efface pas le bilan et ne récupère jamais ; déconnecté = plus d'essai jusqu'à une reconnexion ; GOG jamais récupéré, seulement compté au journal. **Découpage** : LU2b-4a = garde commune + détection plein écran + minuterie + corrections Epic/GOG/PS Plus ; LU2b-4b = relecture Luna en coulisse, accord et passage hebdomadaire, pastille. **LU2b-4a codé, relu (UI, lancement, sécurité + contre-relecture, B1 « fenêtre reportée montrée à un autre profil » corrigé en fermant la page) et livré en 0.280.0 (23/12).** **Epic : session de 8 h (Seb, 26/12)** : le relevé du 26/12 montre la session Epic perdue après 3 jours Frogtend fermé (passage automatique « Connexion » sur Unbeatable, vérification « pas sûr » car la fenêtre du passage était ouverte → l'état « connecté » gardé à tort). Sources (LootBunny PR #6, free-games-claimer #162-#168) : la connexion « compte » d'Epic (EPIC_SSO, EPIC_BEARER_TOKEN) dure 8 h ; « Se souvenir de moi » (EPIC_SSO_RM, ~1 an) ne la prolonge pas seul, il mène à la page « Confirmez votre compte » (`/id/login/switch-account`) où il faut cliquer « Continuer » (sans mot de passe) ; visiter la boutique ne renouvelle rien. **Décisions de Seb** : (1) Frogtend TENTE lui-même le clic « Continuer » sur cette page seule (une fois par reconnexion, délai naturel de quelques secondes, jamais en boucle ; toute autre page — Cloudflare, captcha, mot de passe, double authentification — : il ne touche à rien) ; (2) sinon, bouton « Confirmer mon compte Epic » au retour au bureau, un clic de la personne ; (3) les récupérations en attente partent juste après une reconnexion ; (4) état honnête : un passage qui répond « Connexion » fait passer Epic à « déconnecté », et la vérification ne tourne jamais pendant qu'une fenêtre de passage Epic est ouverte. **Cadrage (26/12, experts UI et sécurité ; `cadrage-epic-confirmation-*.md` du scratchpad) et décisions** : la page « Confirmez votre compte » n'a jamais été relevée chez Seb → deux versions : **0.281.0** = état honnête (un seul message par expiration, `epicExpiree` aussi après un passage « Connexion », report « fenêtre ouverte » au lieu de « pas sûr » sans consommer les 6 h), bouton « 🔑 Confirmer mon compte Epic » (fenêtre de connexion visible, la personne clique ; cœur rend `confirmable` si EPIC_SSO_RM vu), relance d'un tour juste après une reconnexion, « Tout obtenir » cliqué qui tombe sur « Connexion » ouvre la confirmation visible, et RELEVÉ SANS CLIC de la page (repères en liste fermée : hôte, chemin, bouton « Continue/Continuer » présent, défis captcha/Cloudflare/2FA/champ de saisie ; aucun texte de compte) ; **0.282.0** = clic automatique (`element.click()` seul, délai 2,5-4,5 s après page stable, une tentative par déconnexion gardée sur disque par le cœur, arrêt sur toute autre page). **Seb (26/12)** : la confirmation automatique est couverte par la case « Les obtenir tout seul » d'Epic (texte qui le dit) ; une réussite automatique ne fait pas de message, seulement une ligne discrète dans le bloc Epic ; un échec fait un seul message au bureau. **Précision (26/12, relecture UI de 0.281.0)** : tant que le clic automatique n'existe pas (0.282.0), le texte de la case ne PROMET pas la confirmation automatique ; il dit qu'un clic sur « Confirmer mon compte Epic » suffit en général ; la phrase « la case couvre aussi la confirmation » arrive avec le clic. **Premier relevé réel (27/12 09:16, 0.281.0)** : la page cachée arrive sur `www.epicgames.com/id/login?…` (pas `switch-account`), 0 bouton « Continuer », aucun défi, langue fr, « stable » en 1,7 s — soit la page n'avait pas fini (application qui se charge), soit Epic montre autre chose qu'en fenêtre visible ; à comparer avec ce que Seb voit en cliquant « Confirmer » (sans capture du nom de compte) AVANT de coder le clic de 0.282.0 (sans doute : attente plus longue que 800 ms de calme, et relevé du chemin final). **Page réelle vue par Seb (27/12, fenêtre visible)** : « Ravis de vous retrouver » = un CHOIX DE COMPTE (carte du compte retenu avec chevron, « Utiliser un autre compte », « Gérer les comptes ») ; un clic sur la carte connecte sans mot de passe ni défi. ⇒ le clic de 0.282.0 vise la carte du compte (seule carte, reconnue par sa FORME, jamais par son texte), pas un bouton « Continuer » ; relevé à refaire avec les repères de cette page (titre en liste fermée, nombre de cartes, bouton « autre compte ») et une attente plus longue. **Seb (27/12, formulaire, cadrage 0.282.0)** : (1) le clic part DÈS la 0.282.0, seulement sur la page exacte vue chez lui (titre « Ravis de vous retrouver » en liste fermée, exactement une carte, « Utiliser un autre compte » une fois), arrêt au moindre doute — pas de version « relevé seul » avant ; (2) deux échecs de suite coupent le clic automatique jusqu'à une connexion faite par la personne. Cadrages : `cadrage-0282-securite.md` (aucun textContent : libellés fixes par XPath constant ; le cœur décide, deux scripts constants ; EPIC_SSO et EPIC_BEARER_TOKEN tous deux absents avant ; délai 2,5-4,5 s par tranches avec arrêts relus ; preuve par cookies + boutique) et `cadrage-0282-ui.md` (silence avant l'essai si la case est cochée ; issue fermée rendue à l'interface ; ligne discrète de réussite ; un message d'échec par cause, gardé jusqu'à fermeture). **Relecture de sécurité de 0.282.0 (27/12)** : bloquant trouvé (sur une page factice, le clic partait sur « Continuer », un lien ou « Retour » quand la carte manquait) → la carte doit contenir un svg (chevron) et au moins 3 éléments, aucun « Continuer » sur la page ; un défi vu AVANT le clic prend l'épisode (pas de nouvelle visite avant une connexion) ; deux pages muettes de suite aussi. **Cause du 26/12 trouvée** : deux vérifications Epic en même temps (ouverture de 🛒 Boutiques + chaîne), la seconde « pas sûr » muette consommait les 6 h et `epicExpiree` n'était pas posé → aucune phrase d'expiration (corrigé en 0.281.0, test qui rejoue la séquence). **Contrat 1.77 (outils lancés après la pose : BodySlide ; besoin 95, forme tranchée le 21/12)** : ordre PROPOSÉ (à valider par Seb) = ZR1-f → 1.76 → LU2b → 1.77 ; Firehouse écrit sa part au même moment — le PRÉVENIR quand le 1.77 commence ; essai réel avec Seb (accord pour télécharger BodySlide). **Famille « unreal » (Firehouse, décision de Seb du 21/12 par formulaire)** : Palworld sur PC d'abord (serveur pal-1 sans mods) ; UE4SS installé PAR FROGTEND après accord de téléchargement ; Unity/BepInEx écrite mais pas servie. Savoir Palworld lisible TEL QUEL (famille gardée brute, « ~mods » accepté, activation `aucun`, vérifié le 21/12). **Avenant UE4SS** : `installer_outil` vers une RACINE NOMMÉE du savoir (ue_binaires, base jeu seulement), `requis` vérifiés dans l'archive, contrôle « déjà un UE4SS » servi en donnée `refuser_si_present` (Palworld : `{racine: "jeu", chemin: "Mods/NativeMods/UE4SS"}`, à la RACINE du jeu à côté de Pal/, d'après la doc PalworldModUploader ; à CONSTATER à l'essai réel ; accepté par Firehouse le 21/12, servi en 4.116.0 pour Palworld), avertissement `dll_deposee` (dwmapi.dll) ; place PROPOSÉE à Seb : avec le 1.77. **Décision de Seb (22/12) : UE4SS AVEC le 1.77** (même lot que BodySlide ; essai réel Palworld avec Seb, accord de téléchargement demandé). **Projet de contrat 1.79 (Firehouse, 22/12 : collections de jeux `jeux_nexus` + patchs Kingdom Hearts sans clic + mods locaux)** — cadrage des experts contrat et lancement (lecture seule) : `jeux_nexus` est un ajout toléré, mais Frogtend retient UN domaine par (profil, jeu) à au moins 5 endroits (choix gardé, demande, versions, programme rangé, trainer, cache des anciens mods) → tout passer en (profil, jeu, domaine) avant l'écran « Quel jeu de la collection ? » ; mods posés, outil partagé et ETag déjà par domaine ; demander `jeux_nexus` aussi dans le suivi des demandes et `/nexus/jeux` (jeux Epic/Steam sans fiche), `etat` fermé, un seul `principal` (seul programme pour 1.65 et options), exemples réels ; patchs sans clic (`patcher_collection`, sortie standard lue) APRÈS le 1.77 ; abri des parties à étendre aux sauvegardes KH sous Epic (Documents) avant toute pose ; mods locaux = identifiant `mod_local` à part (jamais dans `mod_id`), plan de même forme que Nexus, lien explicite de remplacement, public servi. **Décisions de Seb (22/12, formulaire)** : (1) écriture dans Documents hors My Games : OUI, RESTREINTE (seulement le dossier propre au jeu désigné par Firehouse sous une racine nommée du savoir, jamais Documents entier ni My Games ni la base nue, abri des parties avant) ; (2) remplacement d'un mod local par sa version Nexus : par un RÉGLAGE « mettre à jour tout seul » (comme les mods Switch), ÉTEINT par défaut, sinon accord chiffré ; (3) originaux des .pkg gardés DANS le dossier du jeu (sous-dossier Frogtend), place annoncée avant la pose ; (4) patch adulte posé par un admin : RIEN de visible pour les autres profils (nom jamais gardé dans le manifeste commun). Rien à coder avant le 1.77. **Réponse acceptée par Firehouse (22/12)** : conditions reprises telles quelles ; servira E1 (jeux_nexus aussi dans le suivi et /nexus/jeux) puis E5 (mods locaux) puis E4 (base documents + emplacement réel des parties KH Epic/Steam), et me préviendra ; les parties B et C (patcher_collection) attendent le 1.77 de Frogtend. **E4, emplacements des parties KH (Firehouse, 22/12, manifeste Ludusavi)** : Epic = `Documents\<dossier du jeu>\Epic Games Store\<id>\` (1.5+2.5, 2.8, KH III) ; Steam = `Documents\My Games\<dossier du jeu>\Steam\<id>\` → Steam tient dans `documents_my_games`, seul Epic a besoin de la base `documents` restreinte ; l'abri doit prendre TOUT le dossier du jeu (id variable). **Relevé chez Seb (22/12, noms seuls)** : KH 1.5+2.5 et 2.8 sur STEAM seulement (OneDrive\Documents\My Games\…) ; à côté de `Steam\<id>` il y a un dossier `scripts\` (bbs, kh1, kh2, kh3d, invincibility.lua = scripts LuaBackend déjà posés à la main) → les scripts Lua partagent le dossier du jeu avec les parties : l'abri avant pose et le retrait ne doivent jamais toucher `Steam\` ; aucun KH Epic sur Venkman. jeux_nexus (E1) codé chez Firehouse, en service avec 4.124.1 après l'accord de Seb. **Règles de la partie B acceptées par Firehouse (22/12)** : (1) scripts Lua sous `My Games\<jeu>\scripts\` sur Steam ; Epic confirmé plus tard par LuaBackend.toml, aucun savoir KH Epic servi d'ici là ; (2) `Steam\` en `ne_jamais_ecraser` (parties) ; (3) un script présent non posé par Frogtend reste tel quel, jamais écrasé ni retiré ; un mod qui veut le même nom est REFUSÉ avec la raison dite ; (4) Documents résolu par le dossier connu de Windows (déjà le cas : SHGetKnownFolderPath, mods.rs ~922). **1.79 E1 EN SERVICE (Firehouse 4.124.1, 22/12)** : `jeux_nexus` dans `/jeu/{id}`, `POST /nexus/demandes` et `GET /nexus/demandes/{id}` (tout état) ; dans `/nexus/jeux` seulement sur un candidat de collection ; un seul `principal: true`, toujours la 1re entrée ; `etat` ∈ en_preparation | pret | attente_accord | echec ; `exe` null ou `{racine: "jeu", chemin}` ; ≤ 12 entrées (409 `collection_pleine`), `sous_titre_fr` texte simple ≤ 80 (vide si non nommé) ; exemples réels (KH 1.5+2.5 à 4 jeux, Arkham Knight simple) à la fin de EXEMPLES-API-JEUX-V1.md. Côté Frogtend : à coder après le 1.77 (rangement par domaine d'abord). Firehouse enchaîne sur E5. **Essai réel du clic Epic (27/12 18:51, 0.282.0)** : aucun clic, message juste ; la page d'expiration était à `/id/login/switch-account` (ce matin `/id/login`), MÊME page visuelle (Seb), sans « Continuer » ; titre, « autre compte », « gérer » et conteneur trouvés, mais 0 carte : la carte n'est pas un `button`/`a`/role → **0.284.0** : relevé de STRUCTURE du conteneur (codes, aucun texte), switch-account traité comme /id/login (mêmes gardes), relance 2 min après une vérification « à confirmer » ; la forme de la carte n'est corrigée qu'à la 0.285.0, sur la foi du relevé (on ne devine pas). Steam 0.283.0 : jeton du cookie accepté par GetOwnedGames (142 jeux, 27/12). **Relevé de structure réel (29/12, 0.284.0)** : la carte est un `div[role=button]` à 3 enfants (avatar, bloc nom/adresse, chevron en IMG, pas svg), seul cliquable entre le titre et « autre compte » → **0.285.0** : forme stricte relevée + unicité, garde levée. **Décision de Seb (29/12)** : si le clic sur la carte mène à la boutique NON connectée (vu le 28/12), Frogtend PEUT cliquer « Sign in » (une fois, même épisode, égalité stricte, aucun défi) ; Seb n'est prévenu que si la connexion n'a toujours pas pris. **BÊTA — décisions de Seb (29/12 ~17:10, formulaire Firehouse, confirmé à l'agent « j'ai validé côté firehouse »)** : (1) la LISTE des jeux offerts des 4 boutiques (Epic, GOG, PS Plus, Prime/Luna) est relevée chaque jour par Firehouse et servie à Frogtend (contrat 1.81 à venir, `GET /api/jeux/v1/offres-gratuites`) ; Frogtend garde seulement la RÉCUPÉRATION (session de l'utilisateur). (2) REPORTÉ après la bêta : GOG par Luna (LU2b-3), PS Plus automatique, Xbox/Legacy, carte « déjà possédé », restes mineurs (page coupée, Arkham 4-5, ZR3, e-Reader). Reste avant la bêta : clic Epic (essai 29/12 soir), outillage des livraisons, 1.77 (BodySlide + UE4SS), 1.79, premiers appels réels (nexus_demandes, bonus, envois_switch, serveurs 1.56, sauvegardes 56) avec Seb, essai d'installation neuve, puis 1.81. **Streaming télé — décision de Seb (29/12 ~17:10, relayée par Firehouse, APRÈS la bêta)** : le plus simple possible : au 1er lancement la télé affiche un CODE (PIN Moonlight), on l'entre dans Frogtend sur le PC (page « 📺 Jouer sur la télé », aussi à la manette dans Taodbox) → `POST https://localhost:47990/api/pin` de Sunshine (identifiant admin créé par Frogtend, au coffre) ; ensuite connexion + Taodbox en streaming tout seuls (appli Sunshine « Taodbox » = `frogtend.exe --taodbox`, sous l'utilisateur). Sunshine/Apollo sur Venkman ; l'appli télé de Firehouse ouvre Moonlight par l'Intent ShortcutTrampoline. Manettes : branchée sur la box (Xbox 360 virtuelle, retard à MESURER avec Seb) ou Bluetooth direct sur le PC, sans réglage. Contrat 1.81-bis (Firehouse) : demande de jeu précis (jeton Venkman + profil, expire en 2 min, consommée une fois, jeu non installé = fiche sans téléchargement), `session` avec `streaming: true`. **Accord de Seb (29/12) : « ok pour fournir la liste »** : Frogtend envoie à Firehouse la liste Luna lue avec la session de la personne (`POST /api/jeux/v1/offres-gratuites/prime`, contrat 1.81) — seulement titre, image, boutique, lien, date limite ; jamais l'état « récupéré », l'abonnement, le pays ni rien du compte. **PS Plus, décision de Seb (29/12) : « avoir les deux »** : le bouton « Ajouter les jeux du mois » (tous d'un coup) ET un bouton « Ajouter » sous chaque jeu de la liste Firehouse (0.286.0) ; l'automatique reste après la bêta. **Seb (29/12) : la page 🛒 Boutiques passe à « une carte par boutique » (Epic, PS Plus, Amazon Prime, Steam, GOG), chacune avec état de connexion, boutons et jeux offerts ; « Mes jeux installés » à part ; même forme au canapé — dans la version qui suit la 0.286.1.** **Seb (29/12, « même version stp ») : les pages canapé d'Epic, PS Plus et GOG (Taodbox) sortent DANS la même version que la nouvelle page 🛒 Boutiques.** **Seb (29/12 ~20:40) : « tu as mon accord pour TOUT les téléchargements nécessaires » au lot 1.77 + UE4SS (archives BodySlide, UE4SS Palworld, par Firehouse et par Frogtend). Lancer un outil ou modifier un vrai jeu de Seb (Skyrim, Palworld) reste un essai AVEC lui.** **Décisions de Seb (30/12, patchs KH)** : originaux gardés dans `<jeu>\Frogtend\patchs_kh\` (confirmé) ; un patch adulte garde son identifiant et son empreinte dans la ligne commune du PC, sans son nom (suffisant) ; besoin 96 (empreintes des originaux remontées à Firehouse) accepté. **Décisions de Seb (30/12, page des mods)** : (a) pack réservé → bouton « 📦 Installer les deux » (pack réservé + pack de base, UN accord, plan commun calculé par Firehouse : besoin 97 ; un conflit entre les deux packs se DEMANDE à la personne à chaque fois, décision de Seb chez Firehouse le 30/12) ; (b) « 📦 Gardés par Firehouse » replié par défaut (une ligne avec le nombre), pour que les filtres Recommandés / Essentiels / Tous restent en haut, au bureau et dans Taodbox (proposé à Seb, sans objection) ; (c) Taodbox : recherche, tri, filtres (IDEES, après le lot en cours). **Décision de Seb (30/12, avertissements de bannissement)** : « Il faut vraiment virer le plus possible ces avertissements de bannissement, c'est perturbant pour les débutants » (vu à tort sur KH II, jeu solo). Mise en œuvre : (1) Firehouse renseigne l'anti-triche / le jeu en ligne de TOUS les jeux à mods (solo connu → aucun) ; (2) Frogtend : plus de fenêtre séparée quand on ne sait pas, une ligne discrète dans l'accord ; la fenêtre « ⚠ Risque de bannissement » seulement pour un jeu en ligne ou un anti-triche CONNUS. Remplace la règle du 21/10 (« on ne sait rien → la question ») pour les mods ; Cheat Engine et trainers : même chose, à confirmer avec Seb. **Remarque de Seb (30/12, carte GOG)** : « le bouton Récupérer est loin du jeu » → le bouton va SOUS la carte du jeu offert (comme « Obtenir » d'Epic), absent quand Firehouse n'annonce aucun jeu GOG, et la carte dit « ✅ Dans ta bibliothèque » une fois pris (même forme au canapé).

**PS Plus (Seb, 02/10)** : ajouter aux récupérations automatiques les **jeux mensuels réservés aux membres PS Plus**
(Seb est abonné Premium et oublie souvent de les ajouter). **Optionnel** pour chaque profil (case à cocher, avec le
compte PlayStation de la personne) ; ces jeux **ne vont PAS dans la ludothèque** de Frogtend (ce sont des jeux de
console) : on les ajoute seulement à la bibliothèque du compte PlayStation. À étudier (page officielle des jeux du
mois, PlayStation Store, connexion au compte PSN) avant de coder ; même principe que pour Epic (automatique, sinon la
page s'affiche).
**Recherche (02/10)** : un seul projet GitHub (bnowakow/ps-plus-claimer, essai inachevé, Selenium sur la page du
Store). Ce qui est vérifié sur les pages publiques : la page produit d'un jeu du mois a un identifiant dédié (ex.
`UP9000-PPSA30630_00-MLBTHESHOW26PLUS`), une offre `PS_PLUS_FREE` et un bouton d'action principal
`data-qa="mfeCtaMain#cta#action"` (hors connexion : « UPSELL_PS_PLUS_FREE », s'abonner). La LISTE des jeux du mois
n'est pas publique en clair (pages du Store construites dans le navigateur ; la page playstation.com/fr-fr/ps-plus/
whats-new/ ne donne qu'une partie des liens). Donc : connexion Sony par profil (page officielle, navigateur propre au
profil), fenêtre cachée sur le Store connecté qui lit les jeux du mois et clique « Ajouter à la bibliothèque » ;
repli : la page s'affiche. Les sélecteurs se règlent AVEC Seb connecté (un compte membre est indispensable).
**✅ 0.26.0 (à essayer avec Seb)** : 🛒 Boutiques ▸ 🎁 Jeux offerts ▸ 🎮 PlayStation Plus : « 🔑 Se connecter à
PlayStation » (Store officiel, navigateur du profil), « 🎮 Ajouter les jeux du mois » (fenêtre cachée sur la catégorie
PS Plus, 30 jeux au plus, script `ressources/gratuits/psplus.js` : UN SEUL clic possible, sur « Ajouter à la
bibliothèque », vérifié par un test), case « J'ai PS Plus » par profil (désactivée par défaut, une fois par semaine).
Rien dans la ludothèque. Incertain tant que pas essayé : que la catégorie relevée soit bien celle des jeux du mois (elle
peut contenir aussi des jeux du catalogue Extra/Premium : les ajouter est sans risque) et les libellés exacts des
boutons pour un membre connecté.

**Menu « Importer » comme LaunchBox (Seb, 02/10, capture)** : la MÊME liste : Fichiers ROM (sous-menu), Jeux MS-DOS,
MAME Arcade Full Set, Amazon Games, EA, Jeux Epic Games, Jeux GOG, Jeux Steam, Uplay/Ubisoft Connect, Jeux Windows,
Jeux Xbox/Microsoft Store, Ajouter un jeu manuellement, Installer un jeu DOS. **Le regroupement par GOG Galaxy** (une
boutique reliée dans Galaxy arrive par Galaxy) doit être **expliqué** : dans l'aide, dans la fenêtre d'import de chaque
boutique, et dans les Options (partie « lier les comptes »).
**✅ 0.25.0** : bouton « 📥 Importer ▾ » dans la barre (les 13 entrées de LaunchBox, même ordre) ; page `/importer`
(une fenêtre par source : Steam par son compte OU Galaxy ; Amazon, EA, Epic, GOG, Ubisoft, Xbox par Galaxy, avec le
nombre de jeux de CETTE boutique lus dans Galaxy et « compte sans doute pas relié » s'il n'y en a aucun) ; page
« ❓ Aide » ; ⚙ Options ▸ Comptes ▸ GOG Galaxy (lier les comptes : Galaxy ▸ Paramètres ▸ Intégrations). Une seule
explication (`src/lib/import/sources.ts`) reprise aux trois endroits. **Reste (prochain lot, « jeux locaux »)** :
Fichiers ROM, Jeux MS-DOS, MAME Arcade Full Set, Jeux Windows, Ajouter un jeu manuellement, Installer un jeu DOS —
marqués « bientôt » dans le menu.
**✅ 0.27.0 — jeux locaux** (`src-tauri/src/import_local.rs`, `src/lib/import/`) : Fichiers ROM (dossier + plateforme +
extensions proposées d'après les émulateurs de Firehouse, sous-dossiers ; les pistes désignées par un .cue/.m3u/.gdi ne
comptent pas à part ; titres sans étiquettes No-Intro/Redump, FICHIER jamais renommé ; liste à cocher, titres
modifiables, confirmation chiffrée avant l'ajout), Jeux MS-DOS (un sous-dossier = un jeu, programme probable
proposé, lancé par l'émulateur MS-DOS), Jeux Windows (le .exe), Ajouter un jeu manuellement (titre, plateforme,
fichier). Un jeu importé : id négatif « local », dans la ludothèque du profil (filtre Boutique ▸ « Importés de mon
disque ») ET dans le registre du PC (`VERSION_IMPORTEE` = -1) pour « Jouer ». **Le retirer ne touche à AUCUN fichier**
(ni désinstalleur, ni suppression : vérifié par un test). Essayé en lecture seule sur le disque de Seb : E:\Games\NES
→ 1 086 jeux en 0,16 s ; E:\Games\3DO → 200 .chd. **✅ 0.28.0 — MAME Arcade Full Set** (`src-tauri/src/mame.rs`) : tri
d'après la liste MAME de LaunchBox (`Metadata\MAME.xml`, lue en lecture seule, choisie une fois, réglage PC
`listeMame`) ; mêmes cases que LaunchBox (imparfaits et quiz gardés par défaut ; clones, non jouables, contrefaçons,
prototypes, hacks, casino/mahjong, mécaniques, hors arcade, adultes écartés) ; un zip absent de la liste (BIOS,
appareil) est écarté ; année, éditeur et genre repris. Essai réel en lecture seule : E:\Games\MAME, 14 191 zips →
**4 526 jeux** en 3 s. **✅ 0.29.0 — Installer un jeu DOS** (comme LaunchBox) : source = dossier du CD, image .iso/.cue
(lecteur D:) ou disquette .img/.ima (A:) ; destination = un sous-dossier NEUF au nom du jeu dans l'emplacement MS-DOS
(jamais par-dessus un dossier non vide) monté en C: ; DOSBox (celui réglé pour MS-DOS) s'ouvre, la personne installe,
puis Frogtend propose le programme du jeu ; le jeu se relance par DOSBox avec C: au même endroit et `cd` dans son
dossier (il retrouve ses chemins). **Le menu « Importer » est complet** (13 entrées de LaunchBox). **Reste** : jaquettes et fiches des jeux importés (chercher
le jeu dans la base LaunchBox de Firehouse, `/recherche`).

**✅ Accord de Seb (02/10)** : Frogtend peut LIRE (lecture seule) les fichiers des lanceurs installés (GOG Galaxy, Epic,
EA app). Ses installations sont personnalisées (GOG Galaxy dans `D:\LaunchBox\Games\GOG Galaxy`) : chercher les
lanceurs par le registre, pas les dossiers par défaut.

**✅ GOG Galaxy en 0.22.0** : relevé dans sa base (02/10) — Galaxy 2.0 regroupe GOG ET les boutiques reliées : sur Venkman
324 jeux hors DLC (GOG 197, Steam 70, Epic 43, Xbox 6, Ubisoft 4, EA 4), 323 avec jaquette (`verticalCover` sur
images.gog.com). Lu sur une COPIE de `C:\ProgramData\GOG.com\Galaxy\storage\galaxy-2.0.db` (+ wal/shm), copie effacée
après lecture ; DLC et jeux cachés écartés ; installés : `InstalledBaseProducts` (GOG) et `InstalledExternalProducts`.
Jouer / installer : `goggalaxy://openGameView/<releaseKey>`. **Epic, Xbox, Ubisoft et EA viennent donc de Galaxy, sans
connexion dans Frogtend** (y compris les jeux non installés). La connexion directe à Epic (comme LaunchBox, peu fiable
selon Seb) n'est plus nécessaire tant que Galaxy est relié.
Epic, Amazon Prime Gaming, Xbox Game Pass, PlayStation Plus. Ils restent dans le Frogtend de l'utilisateur et ne
remontent pas dans Firehouse.

**Décision de Seb (02/10)** : les jeux gratuits vont **avec la détection des jeux déjà possédés** sur les comptes de
la personne : **Amazon, Epic, GOG, Steam, EA Play** (et les autres boutiques du brief). Chacun devra entrer les clés
d'API ou secrets de ses comptes (dans le coffre de Windows, jamais affichés ni journalisés). **S'inspirer des
méthodes de LaunchBox** pour l'import de ces boutiques (à étudier dans sa documentation avant de coder).

**Seb (02/10), captures de LaunchBox à l'appui** :
- LaunchBox : **Outils ▸ Importer ▸** Amazon Games, EA, Epic Games, GOG, Steam, Uplay/Ubisoft Connect, Jeux Windows,
  Xbox/Microsoft Store. **Options ▸ Intégrations ▸** GOG, Steam… Pour Steam : l'**URL personnalisée** du profil
  (`steamcommunity.com/id/<nom>`) et une **clé d'API personnelle** (Steam révoque celles de LaunchBox : chacun crée
  la sienne sur `steamcommunity.com/dev/apikey`).
- **Règle de Seb** : les comptes se règlent **dans les Options**, OU **au moment d'un import** si rien n'est encore
  réglé (Frogtend ouvre alors le réglage avant d'importer).
- **Ordre retenu** : Steam d'abord (API officielle : ResolveVanityURL, GetOwnedGames), puis les autres après étude.
- ⚠ La clé Steam de Seb est apparue en clair dans une capture (02/10) : à régénérer ; jamais recopiée par l'agent.
- **Epic dans LaunchBox (captures de Seb, 02/10)** : « Assistant d'importation de jeux Epic » ; s'il n'est pas connecté,
  il ouvre une **fenêtre avec la page de connexion OFFICIELLE d'Epic** (e-mail, ou Google, Steam, PlayStation, Xbox,
  Nintendo…), puis analyse la bibliothèque. **Seb : « ça ne fonctionne pas très bien »**. En revanche LaunchBox
  **propose d'installer les jeux Steam (et normalement Epic) depuis son interface** → à reproduire (Steam : fait en
  0.20.0 par `steam://install`).

**✅ Steam en 0.20.0** : ⚙ Options ▸ **Comptes ▸ Steam** (compte = URL personnalisée ou identifiant à 17 chiffres ;
clé d'API personnelle, **vérifiée auprès de Steam avant d'être enregistrée**, rangée dans le coffre de Windows sous
`jeton:<profil>#steam`, jamais réaffichée ; erreurs rendues sans l'adresse qui contient la clé). **🛒 Boutiques** :
import (réglage demandé d'abord s'il manque), liste filtrable, installés sur CE PC (`libraryfolders.vdf` +
`appmanifest_<id>.acf`, registre lu seulement), ▶ Jouer / ⬇ Installer par `steam://`. Profil Steam privé : Frogtend dit
quoi changer. Supprimer un profil retire aussi sa clé Steam. **0.21.0** : jaquettes officielles de Steam (protocole `boutique://`, cache sur ce PC), grille, et section Steam dans
Taodbox. **Reste** : mêler ces jeux à la ludothèque principale, puis Epic, GOG, Amazon, EA, Ubisoft, Xbox (étude de LaunchBox d'abord), et les jeux gratuits.

**✅ Seb 18/11 — IMPORT AUTOMATIQUE des jeux PC des boutiques** (sans clé d'API ni GOG Galaxy à installer/relier ;
étude en lecture seule du 18/11 sur Venkman + méthode de Playnite, sans recopier son code) : découpage ACCEPTÉ
(choix 1) — **Lot A** : jeux INSTALLÉS de toutes les boutiques (Steam `libraryfolders.vdf`/`appmanifest` ; Epic
`Manifests\*.item` + `LauncherInstalled.dat` ; GOG registre `GOG.com\Games` ; Ubisoft `Launcher\Installs` ; Amazon
`GameInstallInfo.sqlite` ; Xbox paquets AppX à `MicrosoftGame.config` ; Battle.net `product.db`), relus À CHAQUE
DÉMARRAGE, Jouer/Installer par les protocoles officiels ; **Lot B** : jeux POSSÉDÉS sans connexion — Epic par
`Data\Catalog\catcache.bin` (510 jeux chez Seb contre 43 par Galaxy ; ✅ Seb 18/11 : « ça me semble probable »,
format non documenté → tolérant) et Ubisoft par son cache `configurations` ; **Lot C** : connexion par la PAGE OFFICIELLE
(fenêtre, jeton au coffre, jamais de mot de passe dans Frogtend) pour Steam (remplace la clé d'API) puis GOG ; **Lot D** :
même connexion pour Amazon, Xbox, Battle.net — ✅ Seb 18/11 (choix 2 : « oui bien sûr ») : Frogtend PEUT se présenter
comme le lanceur officiel (identifiant client du lanceur, API non publiques, comme Playnite) ; **Lot E** : EA plus tard
(fichier `IS` illisible ; GOG Galaxy reste le secours). L'import par Galaxy et la clé Steam restent possibles. ✅ Seb 18/11 (après la relecture du lot B) : (1) les jeux POSSÉDÉS lus sur ce PC (compte Epic/Ubisoft connecté sur
Windows) n'entrent dans un profil qu'après SON ACCORD, demandé UNE fois (« Ajouter les N jeux du compte Epic connecté sur ce
PC à ta ludothèque ? » ; non = jamais pour lui, changeable dans les Options) — les jeux INSTALLÉS restent pour tous ; (2) un
jeu possédé qui disparaît du catalogue (changement de compte…) est TOUJOURS GARDÉ, « pas installé » ; (3) Taodbox MONTRE
aussi les jeux possédés pas installés, et l'installation se LANCE depuis le canapé (par le lanceur de la boutique ; sa
fenêtre de confirmation peut demander la souris : le dire au moment du lancement).

**✅ Seb 19/11 — LOT C, découpage et règle** (étude en lecture seule du 19/11, méthode de Playnite relue sans recopier) :
**C1** connexion Steam par sa page officielle (fenêtre avec le navigateur PROPRE AU PROFIL, Steam Guard sur la vraie
page, « ✅ Connecté » quand `#application_config` dit `logged_in`, seul le `steamid` gardé) ; **C2** import des jeux
Steam POSSÉDÉS (fenêtre cachée, `webapi_token` relu à chaque fois et JAMAIS écrit ni journalisé, `IPlayerService/
GetOwnedGames`) ; la clé d'API reste en secours ; **C3** « Oublier ma connexion Steam » et messages clairs (page
changée, trop de demandes, profil privé) ; **C4** connexion et import GOG par les cookies du profil (sans Galaxy) ;
C5 (OAuth de Galaxy) seulement si besoin. **Règle** : SE CONNECTER VAUT ACCORD — les jeux possédés du compte connecté
entrent dans la ludothèque du profil, « pas installés », et RESTENT même après une déconnexion. Une livraison par étape.
**Seb 20/11 — C2** : les jeux Steam possédés se récupèrent À L'OUVERTURE DE FROGTEND (en arrière-plan) et À LA MAIN
depuis l'interface (« 🔄 Mettre à jour mes jeux Steam »), plus une fois juste après la connexion. Le `webapi_token` dure
environ un jour : il n'est JAMAIS gardé, il est relu à chaque import grâce à la connexion du navigateur du profil ; si
cette connexion expire, Frogtend le dit (« reconnecte-toi ») et les jeux déjà importés restent. Le jeton doit être
celui du compte connecté (son `sub` = le `steamid` rangé), sinon refus. Taodbox montre aussi ces jeux « à installer ».
**Seb 20/11 — changement de compte Steam sur un profil** : les jeux de l'ANCIEN compte jamais installés ni joués
quittent la ludothèque ; ceux installés, joués ou réunis à une autre copie restent. « Oublier ma connexion » n'efface
AUCUNE carte (revue de l'expert du lancement : `boutique_steam_oublier` vidait toutes les cartes Steam).
**21/11 — C2 validé par Seb (142 jeux, 0.215.3). C3 (« oui » de Seb)** : « Oublier ce compte » (aussi dans 🛒 Boutiques)
déconnecte AUSSI Steam du navigateur du profil — seuls les cookies des domaines Steam, jamais le dossier ni les autres
boutiques (Epic, PlayStation y vivent) ; la déconnexion n'est dite que PROUVÉE par relecture ; « reconnecte-toi »
seulement si la page dit le compte déconnecté, sinon « page changée » / « réponse inhabituelle ».
**Seb 21/11 (interface)** : le bloc « Mon compte Steam » va AVEC les autres comptes (Epic, PS Plus, GOG, Prime Gaming)
dans 🛒 Boutiques, pas isolé sous « Mes jeux installés ».
**✅ 21/11 — C3 validé par Seb (0.216.1). C4 GOG, décisions de Seb (21/11)** : (1) la connexion GOG déjà faite pour
les jeux offerts VAUT ACCORD (même navigateur du profil) : les jeux du compte entrent à l'ouverture suivante, avec le
message habituel ; (2) les jeux CACHÉS sur gog.com entrent AUSSI (tous les jeux possédés) ; (3) sans GOG Galaxy,
« ⬇ Installer » PROPOSE d'installer Galaxy depuis sa source officielle (taille et durée dites, rien sans un oui), puis
Galaxy installe le jeu — Frogtend ne télécharge jamais le jeu lui-même. Découpage (avis des experts) : **C4a** lecture
par la page (fenêtre cachée sur www.gog.com, étiquette à part, remise par morceaux numérotés demandés par le cœur),
`userId` gardé, `fusion_gog` dans la relecture du PC (même id `gog_<id>` que Galaxy, le compte passe avant Galaxy
comme pour Steam), bloc « 🟣 Mon compte GOG » unique (jeu offert + jeux du compte), import après connexion / à
l'ouverture / à la main, Taodbox relit ; **C4b** changement de compte et « Oublier » (cookies gog.com seulement) ;
**C4c** installer Galaxy après accord.
**21/11 — C4a essayé par Seb : 88 jeux lus, GOG Galaxy en montre 197.** Sondes (0.217.1-3) : la liste du site
(`getFilteredProducts`) annonce 88 ; `/user/data/games` donne 160 numéros (72 en plus, surtout des licences « Amazon
Prime / Luna », type `spam` dans gamesdb) ; la bibliothèque de Galaxy (`galaxy-library.gog.com/users/<id>/releases`)
REFUSE le jeton du site (403). **Décision de Seb (21/11) : C5 « connexion façon Galaxy »** — OAuth de GOG avec
l'identifiant public de GOG Galaxy (méthode de Heroic, Playnite, Lutris), dans la fenêtre officielle et le navigateur
du profil (silencieuse si la session GOG est ouverte) ; jeton de renouvellement dans le coffre de Windows, jamais écrit
ni journalisé ; lecture de la bibliothèque de Galaxy + base publique gamesdb pour titres, types et jaquettes. Marche
sur tous les PC, Galaxy installé ou non. D'abord une sonde (types réels des 197), puis le rangement.
**22/11 — 0.218.2 essayée : la connexion façon Galaxy MARCHE (160 licences lues, 88 jeux + 72 licences Amazon
« spam » invisibles, écartées à raison).** La cause des 197 : une COPIE de la base de GOG Galaxy
(`C:\ProgramData\GOG.com\Galaxy\storage\galaxy-2.0.db`) montre que Galaxy est connecté à un AUTRE compte GOG
(197 jeux possédés, visibles, hors DLC, dont Cyberpunk et Horizon ; aucun jeu en commun avec les 160). Seb ne le
savait pas : un compte lié à Google, l'autre à une adresse Hotmail (celui de Frogtend reçoit les jeux Prime).
**Décision de Seb (22/11) : « les deux comptes »** — Frogtend accepte PLUSIEURS comptes GOG par profil, chacun
avec sa connexion et son jeton de renouvellement (coffre de Windows), et réunit leurs jeux dans la ludothèque
(un jeu possédé deux fois = une seule carte) ; « ➕ Ajouter un compte GOG » et « Oublier ce compte » par compte.
Intégré au lot **C4b** (qui portait déjà le changement de compte et « Oublier »). Idée à vérifier sur la
documentation : Frogtend pourrait DIRE qu'un autre compte est ouvert dans Galaxy (lire sa base en lecture seule).
**22/11 — C4b livré (0.219.0-0.219.2) et essayé par Seb** : 2 comptes, 88 + 197 = 285 jeux, cartes « non-jeux »
retirées, garde du compte en double et avertissement d'installation validés. **Décision de Seb (22/11) : EXCEPTION
GOG à la règle « les jeux ne viennent que de Firehouse »** — pour un jeu GOG d'un compte connecté, Frogtend peut
TÉLÉCHARGER L'INSTALLEUR OFFICIEL depuis GOG (jeux sans DRM, connexion façon Galaxy du compte qui le possède) et
l'installer lui-même, toujours après l'accord de la personne (taille et durée annoncées, reprise des
téléchargements). Contrepartie dite à l'écran : pas de sauvegardes dans le nuage ni de succès de GOG Galaxy pour un jeu
installé ainsi. Ce lot **remplace le C4c** (« proposer d'installer Galaxy »). L'exception vaut pour GOG seulement.
**Décision de Seb (22/11, essai de Cyberpunk) : LANCER LES JEUX DIRECTEMENT, COMME LAUNCHBOX, sans passer par les
lanceurs.** Chez Seb, « ▶ Jouer » sur Cyberpunk passait par GOG Galaxy (`runGame`) puis le lanceur de CD Projekt
(REDprelauncher, tâche « principale » du `goggame-<id>.info`), écran noir avant le jeu. Pour GOG (sans DRM) : lancer la
tâche de catégorie « game » du `goggame-<id>.info` (Cyberpunk : `bin\x64\Cyberpunk2077.exe`), avec ses arguments et
son dossier de travail ; Galaxy seulement en secours si aucune tâche « game » n'est lisible. Contrepartie : pas de
synchronisation des sauvegardes dans le nuage de GOG ni des succès de Galaxy. ⚠ Vérifié le 22/11 (expert lancement) :
la sauvegarde vers Firehouse n'emporte AUJOURD'HUI PAS les parties d'un jeu GOG rangées hors du dossier du jeu
(`Saved Games`, Documents, AppData) — seul le nuage Steam y passe (`plan_nuage`, `nuage_steam::emplacements` filtré sur
« Steam »). **Le C4c doit donc d'abord faire partir les parties des jeux GOG chez Firehouse** : emplacements servis par
Firehouse (`sauvegardes`, d'après PCGamingWiki) avec la plateforme « Windows » sans exiger Steam, gardés en cache pour
le hors ligne, mise à l'abri dans `abris/<id>/` après chaque partie et avant toute réinstallation, mise à jour ou
retrait, restauration vers le bon dossier sur un nouveau PC. Intégré au **nouveau C4c** (installer et lancer les jeux
GOG sans Galaxy).
Steam et les jeux Epic protégés exigent leur lanceur : la règle ne s'y applique pas telle quelle (IDEES.md).
**Décision de Seb (22/11) : c'est un DÉFAUT — les parties de TOUS les jeux PC, de TOUTES les boutiques (Steam hors
nuage compris, Epic, GOG, Ubisoft, Amazon, Xbox, jeux importés du disque), partent chez Firehouse, « y compris les jeux
pénibles qui cachent leurs parties dans Mes documents, AppData, etc. »** Lot **S** (sauvegardes de tous les jeux PC),
à faire AVANT le C4c (les parties sont sacrées) : emplacements servis par Firehouse (`sauvegardes`, PCGamingWiki) pour
chaque jeu PC de la ludothèque quelle que soit sa boutique (plateforme « Windows »), cache hors ligne, mise à l'abri
après chaque partie et avant réinstallation / mise à jour / retrait, envoi par la sauvegarde existante, restauration
au bon endroit sur un autre PC. Un jeu dont Firehouse ne connaît pas les emplacements : le dire (besoin d'API si
nécessaire), jamais deviner en copiant tout un dossier Documents.
**Précisions de Seb (22/11)** : (1) les JEUX POUR ADULTES servis par Firehouse (F95zone, admins seulement) sont
concernés aussi — souvent des moteurs que PCGamingWiki ne connaît pas (Ren'Py, RPG Maker, Unity…) : il faudra savoir
où ils rangent leurs parties (règles par moteur, documentation officielle de chaque moteur) ; leurs parties ne vont
qu'au profil admin qui y joue (jamais montrées, mises en cache ni journalisées pour un autre profil). (2) Savoir où sont
les parties de chaque jeu est la base de **l'éditeur de sauvegardes prévu dans Frogtend** : le lot S doit ranger ces
emplacements de façon réutilisable (par jeu : dossier, fichiers, moteur), pas seulement pour la copie.
**Lot S — plan des experts lancement et contrat (22/11, avant codage).** Constats : Firehouse ne reconnaît un jeu que
par fiche ou par `titre/plateforme/rom/serial/steam_appid` (aucun identifiant GOG/Epic/Ubisoft/Amazon/Xbox) → besoin
d'API 56 ; ⚠ DÉFAUT DÉJÀ PRÉSENT : les parties Steam « hors nuage » mises à l'abri ne sont PAS restaurables (chemin
d'origine non gardé, `nuage_steam.rs:238-239`, `:578-581` ; remise sautée, `partie.rs:74-75`) ; les abris sont ceux du
PC, pas du profil (seul Steam filtre par compte) ; une erreur sur un seul fichier arrête toute la sauvegarde
(`sauvegarde.rs:278`) ; le quota Firehouse (100 Go par personne) n'est jamais lu. Règles : emplacements rangés PAR
PROFIL (`profils/<id>/emplacements-parties.json` : chemin NON résolu avec jetons, nature, origine
firehouse/moteur/manifeste, preuve, moteur, `lu_le`) — jamais dans un dossier commun (un chemin révèle le titre d'un
jeu réservé aux admins) ; chaque abri a sa fiche (profil propriétaire, chemins non résolus, SHA1) sous un préfixe
propre (`jeux/<id>/emplacements/<n°>/…`) ; envoi DEPUIS l'abri ; restauration avec `reposer_sauf` (jamais écraser une
partie différente : conflit proposé), JAMAIS `reposer_parties_du_jeu` (écrase) ; registre refusé dans S ; journal :
l'id et le code seulement, jamais un chemin ni un titre ; un fichier en échec est sauté et compté (sauf 401/507).
Sous-lots, chacun livré et essayé seul : **S0** relevé réel en lecture seule (titres GOG/Epic de Seb demandés à
`/triche/recherche`, combien se résolvent ; fixture) ; **S1** modèle + cache par profil + « 📁 Où sont mes parties »
sur la fiche (aussi dans Taodbox) ; **S2** abri à la main pour tout jeu PC + correction du défaut Steam hors nuage ;
**S3** abri automatique après une partie (temps de calme, jamais pendant que le jeu écrit) et avant réinstallation /
mise à jour / retrait / mod ; **S4** envoi chez Firehouse filtré par propriétaire, quota lu et annoncé ; **S5**
restauration au bon endroit avec conflits, aussi à la manette ; **S6** règles par moteur (Ren'Py, RPG Maker, Unity,
Unreal, Godot) après lecture des documentations officielles, et test « une partie de jeu admin n'apparaît jamais pour
un mineur » ; **S7** rattrapage des parties jouées hors de Frogtend. Piège : plusieurs profils Frogtend sur un même
compte Windows partagent `%APPDATA%` → un abri appartient au profil qui a lancé la partie (fichiers modifiés après son
départ), un abri sans propriétaire n'est jamais envoyé sans demander.
**S0 fait le 22/11 (accord de Seb, lecture seule, essai `essai_sauvegardes_s0`)** : 40 jeux GOG et 40 jeux Epic de Seb
demandés à `/triche/recherche` par le TITRE et la plateforme Windows (400 ms entre deux). GOG : 33 avec emplacements,
1 `[]`, 6 `null` (pas encore lus) ; Epic : 16 avec emplacements, 1 `[]`, 23 `null`. Valeurs de `os` vues : Windows
48, Linux 10, OS X 10, Microsoft Store 8, DOS 3, Epic Games Store 1, Epic Games Launcher 1, GOG.com 1, Steam 1.
Cyberpunk : `%USERPROFILE%\Saved Games\CD Projekt Red\Cyberpunk 2077` (dossier), le bon (réponse rangée en fixture
`src-tauri/fixtures/triche-cyberpunk-sauvegardes.json`). Compte transmis à Firehouse. Besoin 56 REÇU par Firehouse. ⚠ Firehouse (22/11) : ce rythme (~2 demandes/s) a fait
refuser PCGamingWiki (Cloudflare, 429) depuis 13:56 → les `null` NE VEULENT RIEN DIRE (« PCGamingWiki muet »).
Relevé à refaire après 30 min au moins, à UNE demande toutes les 5 s au plus (essai corrigé) ; Firehouse ajoute un
frein sur ses appels à PCGamingWiki dans la livraison du besoin 56.
**S1 livré en 0.220.0 (22/11)** : contrats 1.48 et 1.49 servis par Firehouse le jour même (index Ludusavi, gog_id,
xbox_pfn, dossier vérifié par le titre, références fermées) ; relevé réel : GOG 39/41, Epic 33/40 ; relu par les trois
experts (18 corrections, dont les dossiers OneDrive jamais parcourus — essai réel : 166 fichiers vus dans
Documents\My Games\Age of Empires IV sous OneDrive —, une course entre profils, des racines interdites).
**S2 livré en 0.221.0 (22/11)** : abri À LA MAIN de tout jeu PC (module abri_parties.rs : clé du chemin NON résolu,
fiche à côté de l'abri avec profil propriétaire et SHA1, tout ou rien, refus si le jeu tourne ou a écrit depuis moins
de 60 s) ; défaut Steam hors nuage corrigé pour les nouveaux abris ; relu par les trois experts (15 corrections, dont
une régression de la sauvegarde entre profils : chaque profil envoie SA dernière copie, fusion par emplacement, et la
fiche part chez Firehouse en jeux/<id>/emplacements/fiche.json). À régler au S5 : le sel des empreintes d'identifiant
vit dans les données du profil (sur un autre PC, ré-énumérer) ; un parent qui échoue à la COPIE fait perdre cette
fois-là les emplacements qu'il contient (seul l'échec au plan est géré).
**Décision de Seb (22/11, essai d'Age of Empires IV : 9 fichiers, 180 Mo seulement dans OneDrive) : PROPOSER DE LES
RAPATRIER.** Quand des parties ne sont que dans le nuage (OneDrive « en ligne seulement »), la fenêtre d'abri propose
« Télécharger depuis OneDrive puis mettre à l'abri » avec la taille annoncée ; rien sans le oui de la personne ;
jamais automatiquement. « 📁 Où sont mes parties » dit aussi tout de suite que ces fichiers sont dans le nuage.
**Lot S3 — décisions de Seb (23/11, après l'avis des experts lancement et interface)** : (1) si l'abri d'avant
retrait / réinstallation / mise à jour / mod ÉCHOUE, la fenêtre maison propose PARTOUT « 🔁 Réessayer », « Continuer
sans abri » (seconde confirmation, focus sur Annuler) et « Annuler » ; l'option OneDrive (télécharger puis réessayer)
quand c'est la cause ; (2) après une partie, attendre le CALME (au moins 60 s sans écriture, aucun programme du dossier
du jeu) jusqu'à 10 MINUTES au plus, puis abandonner sans bruit inutile et réessayer à la partie suivante (repère « abri
à faire » par profil, id et date seulement) ; (3) INTERDIRE de changer de profil Frogtend pendant qu'un jeu tourne (comme
pour l'émulateur ouvert seul) ; (4) l'abri APRÈS UNE PARTIE se coupe par un interrupteur du profil, ALLUMÉ d'office, dans
Options ▸ Sauvegarde ET dans les réglages de Taodbox ; l'abri AVANT un retrait / une réinstallation / un mod ne se coupe
jamais. Règles des experts retenues : fiche de sorte `emplacements` gardée, avec un champ `declencheur` (main,
apres_partie, avant_retrait, avant_reinstallation, avant_mise_a_jour, avant_mod) — jamais une nouvelle sorte (la remise
d'après réinstallation poserait `emplacements/` dans le jeu) ; en automatique jamais de téléchargement OneDrive ni de
copie au-delà de 2 Go sans question (signalé, ligne persistante sur la fiche) ; « rien de neuf » = aucun abri et aucun
message ; un abri réussi = un toast court, et « 🛟 Dernier abri : … » sur la fiche ; abri avant le désinstalleur au
retrait, avant l'installeur à la réinstallation, et pour les mods de jeux non-Steam et Steam (cache S1, hors ligne) ;
aucun abri effacé (rétention = idée à part) ; le relevé du calme par dates et tailles seulement, jamais un SHA1 en
boucle. Les abris automatiques ne partent chez Firehouse qu'au S4.
**S3 livré en 0.222.0 (23/11)** : abri automatique après une partie (attente du calme, repère « abri à faire » et
dernier état par profil), avant retrait / réinstallation / mod (abri à part, fenêtre Réessayer / Continuer sans abri /
Annuler, accord sans abri par profil et pour une minute), changement de profil interdit pendant une partie,
interrupteur bureau + Taodbox ; relu par les experts lancement et interface (1 bloquant corrigé : sans cache S1 l'abri
d'avant passait en silence → Frogtend demande d'abord à Firehouse, sinon cause « inconnu » ; plus 9 importants et les
mineurs). Reste : `avant_mise_a_jour` défini mais non branché (aucun parcours de mise à jour distinct de la
réinstallation pour un jeu PC) ; après un redémarrage, la ligne d'échec revient sans sa raison.
**Lot S4 — décisions de Seb (23/11, après l'avis des experts lancement et contrat)** : (1) TOUS les abris de sorte
`emplacements` partent chez Firehouse, ceux faits à la main compris (fusion par emplacement : la copie la plus récente
du profil propriétaire, chemin `jeux/<id>/emplacements/<clé>/…` — la clé, pas un numéro) ; (2) le SEL des empreintes
d'identifiant (`profils/<id>/abris-sel.txt`) est ENVOYÉ dans l'espace du profil (restauration sur un autre PC sans
question ; contrepartie dite à Seb : Firehouse pourrait retrouver l'identifiant du compte Steam) ; (3) un emplacement dont
des fichiers ne sont que dans OneDrive GARDE leurs anciennes copies chez Firehouse (réunion avec la copie précédente,
`partiel` marqué ; une partie effacée par le jeu peut revenir à la restauration) ; (4) relevé réel accordé et fait
(23/11, lecture seule, essai `essai_quota_s4`) : `/moi ▸ sauvegarde` = `quota_octets` 107374182400, `morceau_max`
8388608, `document_max_octets` 5242880, documents `configuration.json`, `bibliotheque.json`, `manifeste.json`,
`derniere-sauvegarde.json` et le motif `manifeste-<clé du jeu>.json` ; `GET /sauvegarde` = `utilise_octets` et
`quota_octets` à la racine, `profils[{profil, pc, derniere, octets, manifestes_jeux}]` (Seb : 30,7 Mo utilisés). Le
quota est donc lisible ; précisions demandées (besoin 57). Règles des experts retenues : la sauvegarde d'après partie
attend la fin de l'abri automatique (événement `parties-abris-finis`, toujours émis) ; un verrou côté cœur et un
« à refaire » au lieu d'un abandon muet ; un fichier en échec est SAUTÉ ET COMPTÉ en gardant sa ligne de l'ancien
manifeste (jamais supprimé chez Firehouse) — arrêt sur 401, 507, réseau, 503 ; la fiche part AVANT ses fichiers ;
manifestes par jeu (`manifeste-<clé>.json`) si le manifeste approche 5 Mo ; sha256 des abris mis en cache (un abri ne
change jamais) ; place libre vérifiée AVANT l'envoi (quota − utilisé) et annoncée ; pause de l'envoi pendant une partie
(`Cadence`) ; le journal commun ne reçoit plus aucun chemin relatif (id, nombres et classe d'erreur seulement) ; le
compteur « N jeux non envoyés » ne compte que les jeux de CE profil ; les abris de sorte `jeu` filtrés par propriétaire.
**S4 codé le 23/11, NON LIVRÉ (décision de Seb : attendre que Firehouse annonce la 1.51 en service)** : relu par les
experts contrat et lancement (1 bloquant corrigé : sel envoyé sous le mauvais nom → `abris-sel.json` ; un important :
un abri `jeu`/`nuage-steam` d'un autre profil faisait reculer ou retirer la copie de ce profil → protégé par `gardes`).
Comptage local (essai `essai_abris_s4`, lecture seule) : 3 jeux, 203 fichiers, 434,8 Mo au premier envoi. À la mise en
service de la 1.51 : retirer `MARGE_REMPLACES`, construire et livrer, premier envoi avec l'accord de Seb.
**S4 livré en 0.223.0 (23/11)** : Firehouse a annoncé la 1.51 en service (3.316.0) ; formes comparées au code, aucun
écart ; la marge du double compte (`MARGE_REMPLACES`) est retirée (calcul de place prudent : la place rendue par un
fichier remplacé n'est pas comptée, le 507 chiffré tranche). Le premier envoi réel (environ 435 Mo, 203 fichiers,
3 jeux) se fait à la main, avec l'accord de Seb (son seuil de 200 Mo remet toute sauvegarde automatique plus grosse à
plus tard).
**0.223.1 (24/11)** : premier envoi réel fait par Seb (415 fichiers, 463,9 Mo ; place 464,2 Mo), mais la 2e
sauvegarde disait « 415 envoyés, 0 à jour » (0 octet parti). Essai réel en lecture seule (accord de Seb,
`essai_manifeste_s4`) : Firehouse compresse le manifeste même sans `Accept-Encoding`, et le canal « fichiers » de
Frogtend (`no_gzip`) le lisait illisible → manifeste vide. Corrigé : toute réponse brute annoncée gzip est décompressée
(`firehouse::degonfler`, plafond 256 Mo), les documents de la sauvegarde se lisent par le canal JSON, un document
illisible est une erreur (jamais un manifeste vide en silence). La place libre (`lire_place`, petite réponse non compressée) était, elle, bien lue ;
elle profite aussi de la correction si la liste grossit. Besoin 58 (compression non demandée) transmis à Firehouse.
**S4 validé par Seb (24/11, 0.223.1)** : les 5 étapes de A-TESTER cochées ; journal : 2e sauvegarde 0 envoyé / 415
inchangés ; après une partie de Cyberpunk, 5 fichiers envoyés (1,6 Mo), 413 inchangés, aucun sauté. Prochain : S5 (restauration).
**Lot S5 — décisions de Seb (24/11, après l'avis des trois experts)** : (1) un CONFLIT (partie de ce PC différente de
celle de Firehouse) est TOUJOURS une question, jamais un choix par les dates : fenêtre maison à deux colonnes (« Sur ce
PC » / « Chez Firehouse » : date, taille, ⭐ la plus récente ; aucun chemin), boutons « Garder celle de ce PC » (focus
d'office), « Reprendre celle de Firehouse » (celle du PC mise à l'abri d'abord, abri relu) et « Décider plus tard » ;
groupé au-delà de 3 ; (2) sur un PC neuf / après un reformatage, ce qui n'existe pas encore sur ce PC est reposé
D'OFFICE après un oui global annoncé (jeux, Mo), avec un bilan (posé / en attente : jeu non installé, identifiant non
retrouvé) ; (3) le nuage Steam (`nuage-steam/`) n'est PAS restauré : Steam s'en charge (gardé chez Firehouse en
secours) ; (4) Taodbox : « 📥 Reprendre mes parties de Firehouse » sur un jeu (BlocParties, mode canapé) et la fenêtre
de conflit à la manette ; la restauration complète reste au bureau. Règles des experts retenues : le SEL se relit chez
Firehouse (`_profil/abris-sel.json`) AVANT tout abri sur ce PC (un 404 = sel inconnu, jamais « on en crée un » qui
écraserait l'ancien chez Firehouse) ; rangé dans `profils/<id>/abris-sel.txt` seulement s'il manque (un sel local
différent n'est jamais écrasé : écart dit) ; jamais journalisé ni dans une erreur ; un sel neuf n'est créé QUE sur un 404 `document absent` (hors ligne, 401 ou
réponse illisible : aucun sel créé, les emplacements à identifiant attendent — règle des experts, relecture S5) ; pose
par `poser_absents` (mêmes règles que `reposer_sauf` sans ses restes d'anciennes restaurations, copie relue ; SHA1 de
chaque fichier vérifié, un emplacement incomplet reste en attente), jamais `reposer_parties_du_jeu` ; identifiant (`<identifiant …>`) retrouvé par `empreinte_identifiant(nom, sel)` parmi
les dossiers qui existent, sinon en attente (ou choix À LA MAIN), jamais deviné ; jeu non installé : en attente, posé
à la fin de son installation (à côté de `partie.rs:924`) ; jeu en cours : refusé ; emplacement `partiel` dit ; jeux
invisibles du profil filtrés, journal = id et nombres ; restaurer UN jeu = filtre du manifeste `jeux/<id>/` (manifeste
par jeu `manifeste-jeu-<id>.json`), jamais tout télécharger ; plusieurs PC du profil : la personne choisit le PC
(`derniere.date` pour aider) ; défaut de reprise corrigé (`.part-frogtend` AJOUTÉ au nom, plus `with_extension`).
**S5 codé le 24/11 (0.224.0)** : module `reprise_parties.rs` (pose par `poser_absents`, SHA1 de chaque fichier,
fiche téléchargée en DERNIER, remplacement défait s'il échoue au milieu, abri `avant_restauration` puis `restauree`,
la sauvegarde n'envoie jamais un `avant_restauration` plus récent qu'un remplacement), sel relu chez Firehouse avant
tout abri (créé seulement sur 404 `document absent`), fenêtre de conflit maison (`X-Modifie` du contrat 1.52, sinon
`derniere.date`), bouton au bureau et au canapé, pose en fin d'installation, choix du PC au démarrage ; relu par les
trois experts (1 bloquant — reprise coupée posée incomplète — et 8 importants corrigés). Non fait : choix À LA MAIN de
l'identifiant ; parties rangées dans le dossier du jeu hors `emplacements/` (reprise d'un jeu) ; restauration complète
non essayée sur un vrai PC neuf.
**S5 validé par Seb (24/11, 0.224.0)** : reprise d'un jeu (Cyberpunk, 196 fichiers, 255,9 Mo) et fenêtre de conflit
essayées ; l'étape Taodbox à la manette est reportée à la prochaine session canapé. Prochain : S6 (règles par moteur).
**Lot S6 — décisions de Seb (24/11, après l'avis de l'expert lancement et la recherche `docs/MOTEURS-PARTIES.md`)** :
(1) quand Firehouse ne connaît pas l'emplacement et que Frogtend reconnaît le moteur avec DEUX preuves (un fichier du
moteur au premier niveau du dossier du jeu + le nom lu dans UN fichier du jeu, lecture plafonnée, jamais d'exécution
ni de « dé-pickle »), la règle s'applique D'OFFICE et la fiche l'affiche (« 📁 d'après le moteur Unity ») ; sans les
deux preuves, rien ; (2) Firehouse dit « aucune partie » (`Vide`) mais le moteur est prouvé et des parties existent :
le MOTEUR l'emporte, le désaccord est noté et transmis ; (3) les parties rangées DANS le dossier du jeu (RPG Maker
XP/VX/Ace/MV/MZ, Ren'Py `game/saves`) : ABRI ET REPRISE dès S6 (la reprise S5 ne posait que `emplacements/` hors du
dossier du jeu) ; (4) le moteur reconnu est REMONTÉ à Firehouse : numéro du jeu, moteur et nom lu seulement, jamais un
chemin (besoin 60). Règles retenues : les RÈGLES viennent de Firehouse (contrat 1.48 : `moteur`, `emplacements_moteur`
{moteur_nom, sauvegardes, nom_a_lire, certitude}, `/sauvegardes/references ▸ moteurs` et leurs fichiers de
reconnaissance) — Frogtend ne recopie aucune règle en dur, il reconnaît et LIT le nom ; ordre : `personne` > Firehouse
`Lu` > moteur prouvé ; doublons retirés ; jamais le registre (PlayerPrefs Unity), jamais un disque parcouru, jamais un
dossier commun seul (`%APPDATA%\RenPy`, `LocalLow\<société>`, `%APPDATA%\RenPy	okens` exclus) ; valeur lue refusée si
vide, avec `\`, `..`, caractère interdit ou racine ; journal = id du jeu, jamais un nom lu ; corriger `retirer_si`
(emplacements_parties.rs ~485) qui garde les emplacements non-Firehouse d'un jeu devenu invisible ; test « une partie
de jeu admin n'apparaît jamais pour un mineur » (cache par profil, `retirer_si`, abri auto, Mes abris, envoi, reprise,
Taodbox).
Précision (24/11, relecture S6) : pour un gabarit SANS nom à lire, rangé DANS le dossier du jeu (RPG Maker, Wolf RPG,
Tyrano, `game\saves` de Ren'Py), la seconde preuve est le chemin lui-même (aucun nom à lire, aucun risque de toucher un
autre jeu) : le marqueur suffit. Essai réel du 24/11 (lecture seule, jeu Ren'Py de Seb installé depuis une archive) :
reconnaissance juste et `options.rpy` lu sur le dossier de l'EXÉCUTABLE, mais « aucun » sur `installation.dossier`
→ `<dossier du jeu>` = dossier du lanceur quand il est dans le dossier d'installation (corrigé dans S6, vaut aussi pour
S1). Refus ajoutés : Unity « DefaultCompany / My project », tout chemin moteur déjà pris par un autre jeu du profil,
journaux Unity (`*.log`) non comptés comme parties.
**S6 codé le 24/11 (0.225.0)** : module `moteurs_parties.rs` (règles des références de Firehouse, reconnaissance au
premier niveau avec budget par règle, lecteurs Ren'Py `options.rpy`/`.rpyc` sans dé-pickle avec budget global 64 Mo,
Unity `app.info`, Unreal dossier voisin d'`Engine`), ordre personne > Firehouse > moteur, désaccords notés (`Vide`
renversé seulement par de vraies parties, journaux exclus ; `moteur_contredit`) pour la remontée de la 1.53 (besoin 60),
`retirer_si` corrigé (jeu invisible : tout part sauf `personne`), test « admin jamais vu par un mineur » sur tous les
parcours ; `<dossier du jeu>` = dossier d'installation, descendu à travers les ENVELOPPES d'archive (aucun fichier, un
seul sous-dossier, 3 niveaux, contrôlé par le lanceur) — relevé réel : 1 jeu sur 35 change (le jeu Ren'Py), aucun jeu
de boutique ; relu par les experts lancement et contrat (aucun bloquant, 6 importants corrigés). Non fait : Godot et
GameMaker reconnus mais non appliqués (nom illisible sans risque), archives `.rpa` de Ren'Py, stockage NW.js de RPG
Maker MV/MZ, remontée à Firehouse (1.53).
**S6 validé par Seb (24/11, 0.225.0)** : What a Legend! (Ren'Py, archive enveloppée) — deux endroits d'après le
moteur, abri automatique après une partie (8 fichiers), envoi chez Firehouse par la sauvegarde d'après partie,
Cyberpunk inchangé. **0.225.1** : remontée du moteur (contrat 1.53, `POST /jeu/{id}/moteur`, une fois par (jeu, moteur,
nom lu), `nom_lu` omis sans nom, `desaccord` seulement sur `Vide`, jamais un nom de forme chemin, 400/404 jamais
rejoués, hors ligne/5xx réessayés à l'ouverture suivante). Prochain : S7 (rattrapage des parties jouées hors de Frogtend).
**Lot S7 — décisions de Seb (24/11, après l'avis de l'expert lancement)** : (1) le rattrapage des parties jouées HORS
de Frogtend (jeu lancé depuis Steam, Epic, un raccourci…) se fait SEULEMENT AU DÉMARRAGE de Frogtend (ouverture du
profil) ; (2) propriétaire : un seul profil Frogtend sur ce compte Windows → l'abri rattrapé part d'office ; plusieurs →
mis à l'abri tout de suite au nom du profil ouvert mais marqué « à confirmer », envoyé chez Firehouse seulement après
« C'est toi qui as joué à … ? » (fenêtre maison) ; (3) un court message « 🛟 N jeux rattrapés » et, sur la fiche,
« Dernier abri : …, rattrapé » ; rien si rien de neuf ; (4) un interrupteur à part « 🛟 Rattraper les parties jouées
hors de Frogtend », ALLUMÉ d'office, dans Options ▸ Sauvegarde et les réglages de Taodbox. Règles de l'expert retenues :
« du neuf » = relevé dates/tailles (jamais un SHA en boucle) comparé au dernier abri du profil, SHA seulement pour un jeu
qui a changé ; jeux lus depuis le cache des emplacements du profil, jamais de question à Firehouse pendant le
rattrapage ; un seul relevé des processus par tour ; plafond de jeux par tour ; jeu qui tourne ou écrit → « abri à
faire », jamais de copie ; calme et refus d'`abriter_auto` réutilisés ; déclencheur `rattrapage` ; OneDrive jamais
téléchargé, plus de 2 Go jamais copié sans question ; test « jamais vu par un mineur » étendu ; journal = id et nombres.
**S7 codé le 24/11 (0.226.0)** : tour de rattrapage à l'ouverture du profil (jeux visibles du cache des emplacements,
aucune question à Firehouse, un seul relevé des processus, dossier de boutique contrôlé pour un jeu non installé par
Frogtend), « du neuf » = relevé dates/tailles comparé au dernier abri de CHAQUE profil (date gardée par la copie,
vérifiée), SHA seulement pour un jeu qui a bougé, signature du relevé notée, plafond 50 avec départ tournant,
déclencheur `rattrapage`, `a_confirmer` / `pas_a_moi` jamais envoyés, question « C'est toi ? » jamais pendant une
partie, interrupteur `parties.rattrapage` au bureau et dans Taodbox ; relu par les experts lancement et interface
(1 bloquant — question en pleine partie — et 8 importants corrigés). Limite acceptée et testée : même taille, date à 2 s
près, autre contenu = non vu.
**Demande de Seb (22/11, après « Ajouter un compte GOG ») : une FENÊTRE D'ATTENTE pendant la lecture d'un compte.**
Après la connexion, la lecture prend du temps et le seul signe d'activité est le bouton « Connexion… » ; le message
« Connecte-toi… dans la fenêtre qui s'ouvre » laisse croire que rien ne se passe ou que c'est raté. Voulu : une petite
fenêtre maison BLOQUANTE (« ⏳ Lecture de tes jeux GOG… »), avec un bouton « Annuler » qui arrête vraiment l'opération,
pour l'ajout d'un compte et la mise à jour à la main. Intégré au nouveau C4c.

**✅ Décision de Seb (25/11) : S7 MIS DE CÔTÉ, on attaque le MODDING DES JEUX PC, avec Cyberpunk 2077 comme cobaye.** S7 : étape 1 validée (interrupteur allumé), étapes 2–3 à reprendre plus tard (A-TESTER). Déclencheur : la mise à jour de Cyberpunk (GOG, 2.50, exe 3.0.88) l'empêche de démarrer à cause de mods périmés (relevé en lecture seule le 25/11 : CET 1.35 « Only 2.21 is supported », RED4ext 1.27 plante en chargeant ArchiveXL). 284 mods installés par VORTEX (`vortex.deployment.json`, liens durs, dépôt `D:\LaunchBox\Modding\Vortex Mods\Cyberpunk 2077`, noms de dossier avec l'id Nexus et la version). Existant dans Frogtend : liens `nxm://` + API Nexus par clé personnelle (`nexus.rs`), pose avec manifeste et désinstallation avec preuve (`mods.rs`).

**✅ Décisions de Seb (25/11) sur le modding PC** :
- **Repartir de zéro** : Frogtend ne gère que les mods qu'il installe lui-même ; les mods posés par Vortex, **c'est Frogtend qui les retire** (avec copie et preuve), à la place de Seb ; puis Frogtend réinstalle, à jour, ceux que la personne choisit.
- **Premier lot** : repérer les mods périmés, proposer de les couper pour jouer tout de suite, puis les mettre à jour depuis Nexus.
- **Nexus Premium** : Seb a un compte Premium (téléchargement direct par l'API, sans clic sur le site, pour son profil ; les comptes gratuits gardent la voie `nxm://`).
- **Le savoir** (quel mod va avec quelle version du jeu, dépendances) : **Nexus d'abord** ; en cas de doute, **Firehouse se renseigne et l'enregistre** pour les fois suivantes (besoin d'API à écrire).
- **La clé Nexus vient de Firehouse** (Seb, 25/11) : c'est Firehouse qui la fournit à chaque Frogtend de la famille (interface dans Firehouse pour la saisir) ; **la clé Premium de Seb sert à TOUT LE FOYER**, en connaissance de cause (Nexus : « NEVER share your personal API keys with any other user », règles d'usage de l'API : risque de blocage ; Seb : « on est le même foyer », deux personnes au plus s'en serviront). **Forme B retenue** (confirmée par Seb à Firehouse, 25/11) : la clé se saisit dans Firehouse et n'en sort JAMAIS ; Firehouse relaie l'API de Nexus (fichiers, mises à jour, md5_search, prérequis GraphQL v2) et rend le `download_link` signé, que Frogtend télécharge sans clé (besoin 61). La saisie par profil dans Frogtend reste un repli tant que la route n'existe pas.
- **Vortex** (Seb, 25/11) : après le retrait de ses mods par Frogtend, **Seb désinstalle Vortex lui-même** ; son dossier `D:\LaunchBox\Modding\Vortex Mods` n'est jamais touché par Frogtend. Raison (relevé de l'expert lancement dans le code de Vortex 1.13.7) : sinon il reposerait les 284 mods, ou sa fenêtre « External Changes » proposerait « Save », qui effacerait son dépôt.
- **Rangement des fichiers retirés DANS le jeu** (Seb, 25/11) : `<jeu>\Frogtend\vortex\…`, par renommage (même disque : instantané, 0 octet copié, lien dur gardé = preuve), réversible.

**📌 Décision de Seb (13/12) — FINIR LE MODDING avant Amazon/Luna** : « tentons de finir le modding alors car c'est clairement la chose qui doit être simplifiée au possible. Avec de configuration optimale faite par IA en interrogeant firehouse en cas de doute ». Donc : (1) tournée d'essais avec Seb, une étape à la fois, de tout ce qui est codé mais jamais essayé (ReShade M3c d'abord, puis outils M3a/M3b, packs M4a, Tous les mods M2c, demandes M2d, trainers M5a, anciennes sections Nexus/Steam), chaque défaut corrigé au fil de l'eau ; (2) viser le « zéro réglage » pour un novice : Frogtend choisit seul la configuration optimale (mods, ReShade, réglages) et, en cas de doute, la DEMANDE à Firehouse (assistant `POST /api/jeux/v1/assistant` ou savoir des mods), puis montre UN accord ; à concevoir après la tournée d'essais, avec les experts et Seb (jamais d'action sans accord, toujours réversible). Ensuite seulement : Amazon/Luna, Legacy Games, Xbox.

  **Lot « Mods simples » — découpage proposé à Seb (13/12, après les experts interface et contrat)** :
  - **MS1 « Moins de texte, rien en double »** (✅ codé 13/12, 0.262.0 ; finalement aussi un peu de Rust : nom des prérequis par la route 2, plus aucun numéro de mod dans les messages) : carte de pack qui dit UNE fois qui l'a fait et combien
    (n) ; « Ne plus partager » une fois partagé (o) ; plus de « 💾 Tes parties » pour un preset ReShade ni des outils seuls
    (k, en attendant Firehouse) ; le sélecteur dit « 📚 Trouver des mods », le total seulement dans l'onglet « Tous » (s) ;
    les prérequis sous leur NOM (fiche, puis route 2 `mod/{id}?prerequis=1`), plus jamais « mod 42731 » ; « compatibilité
    inconnue » dite une fois en tête au lieu de chaque ligne.
  - ✅ **MS2 « L'écran d'arrivée »** (0.263.0, validé par Seb le 14/12, 9 étapes) : vraie barre d'onglets « 🧩 Installés | 📚 Trouver des mods | 📦 Packs » (📚 gardé : ⭐ est déjà « Recommandés ») ; **décision de Seb (13/12)** : « Installés » ne montre QUE ce qui est dans le jeu (posés, outils, remis) ; les mods non installés de l'ancienne liste (GitHub d'un clic, « Voir la page », refus) passent dans « Trouver des mods » (avec les Recommandés) ; « Vortex encore là » et un refus de lancement restent en tête comme le retrait interrompu (urgences : le jeu ne démarre plus) ; au canapé la barre du haut se prend à la croix + A (LB/RB gardent les sous-onglets ; LT/RT non lus, hors lot) ; ouverture
    sur « Trouver des mods ▸ Recommandés » sans mod posé, sur « Installés » sinon ; le passé Vortex relégué dans une
    section repliée en bas (jamais effacé ; reste en tête seulement en cas d'urgence : retrait interrompu) (p/t) ; les
    lignes « Sur Nexus Mods » de l'ancienne liste retirées (les mods GitHub d'un clic et le signal « Firehouse
    injoignable » gardés) (q) ; tri au canapé.
  - ✅ **MS3a « Un seul oui, court et vrai »** (0.264.0, validé par Seb le 15/12, 7 étapes) : accord court + détail, facultatifs décochés, refus avant le oui (SkyUI sur Epic vu en vrai), parties dites selon le besoin 88, durée en secondes, trainer non posé dans « Trouver des mods ». Défaut relevé et corrigé (b1b62fe, à livrer avec MS3b) : le détail disait « environ 4 min » contre « moins d'une minute » en tête. Restent **MS3b** (clavier à la manette, recherche, catégories) puis **MS3c** (pack conseillé adapté, contrat 1.71). **Décision de Seb (15/12) pour MS3b** : clavier à la manette en disposition **ABC** (ordre alphabétique, accents sur une ligne à part), pas AZERTY ; accord donné pour relever 7 réponses réelles (lecture seule) des listes de mods de Cyberpunk avec catégories — le jeton de l'agent n'ouvre que /docs, relevé demandé à Firehouse.
  - ✅ **MS3b « Chercher et trier, même au canapé »** (0.265.0, validé par Seb le 15/12, 7 étapes) : clavier à la manette ABC (fenêtre `saisir`, Start lu), « 🔎 Chercher » au canapé, filtre « 🏷 Type » (contrat 1.70 § 1, un seul bouton, 11 types servis), étiquette de type. Relevé mineur : après un changement de type, « Recommandés » perd son nombre jusqu'à sa réouverture (les autres onglets sont relus à l'ouverture) — à corriger au passage. Reste **MS3c** (pack conseillé adapté, contrat 1.71).
  - ✅ **MS3c « Le pack conseillé, adapté à ta copie »** (0.266.0, validé par Seb le 15/12, étapes 1 à 4 ; l'étape 5 facultative, poser le pack en vrai, non faite à sa demande). Relevés de l'essai dans IDEES : raisons « laissés de côté » à regrouper, Recommandés qui propose SKSE sur une copie Epic. Précision donnée à Seb : « Annuler » n'est pris d'office que s'il y a une alerte ⚠ (la ligne « 💾 Tes parties » n'en est pas une). Cadrage ( le 15/12 par les experts interface et contrat) : carte « ⭐ Pack conseillé pour ta copie » en tête des Packs et des Recommandés ; `?boutique=` sur liste, pack, plan et copie (cache des packs par boutique) ; `adapte` (pret / en_preparation : relire au rythme de Retry-After, plafond ~90 s puis pack de base / indisponible : une phrase), `retires` et remplaçants en UNE ligne + détail ; choix du preset (au plus 3 + « Pas de preset ») en fenêtre `choisir` avec vignette ; accord COURT du pack (forme de MS3a, facultatifs en cases décochées, `focusAnnuler` si alerte) ; une seule fenêtre de progression « 3 sur 10 » avec Annuler (entre deux mods) ; révision comparée par `pack_revision_base`. **Décision de Seb (15/12)** : **jamais de copie du jeu** avant un pack (« on a déjà la copie, on a les saves, dans le pire des cas une réinstallation fixera sans perte des saves ») → l'accord court du pack n'a qu'un bouton « Installer », la question « copier puis tout installer » disparaît. Relevé réel (lecture seule) accordé par Seb, demandé à Firehouse (RELEVE-MS3C.md).
  - ✅ **LO « Lanceur ouvert : prévenir »** (0.267.0, validé par Seb le 15/12, étapes 1 à 3 vues, la 4 tenue pour bonne) (décisions de Seb du 15/12) : avant de poser un mod, un pack ou ses outils dans un jeu de boutique, si le lanceur DE CE JEU est ouvert (Steam `steam.exe`, Epic `EpicGamesLauncher.exe`, GOG Galaxy `GalaxyClient.exe`), l'accord court le dit en une ligne ℹ (jamais une alerte ⚠, le focus reste sur Installer) ; on installe quand même, jamais de fermeture du lanceur. **« Prévenir seulement, partout »** : le refus de pose quand GOG Galaxy est ouvert (lot M1, 25/11) est retiré. **Précisions de Seb (15/12, après la revue des experts)** : (1) RETIRER un mod (et « remettre le jeu comme avant », opérations Vortex) avec Galaxy ouvert : **prévenir aussi**, plus aucun refus ni « ⛔ Ferme GOG Galaxy » dans la page des mods ; seule la remise SILENCIEUSE d'un ancien outil (sans accord, donc sans ligne possible) attend que Galaxy soit fermé. (2) Texte retenu : « ℹ <Lanceur> est ouvert : évite de mettre le jeu à jour dans <Lanceur> pendant l'installation. » (pour un retrait : « … pendant le retrait. »).
  - **Cadrage du « zéro réglage » (15/12, experts contrat et lancement), VALIDÉ par Seb (« ok alors go »)** :
    - État : Frogtend sait déjà écrire une clé de réglage de façon sûre et réversible (`ini_cle`, M3a) ; il refuse `argument_lancement` (contrat 1.62, jamais d'exemple réel) ; les « réglages proposés » (Bypass REDlauncher, -nomovies) ne sont que du texte PCGamingWiki en anglais, sans action, parfois abîmé (balisage wiki) → jamais rien déduire du texte. L'assistant ne rend que du texte et des `details` libres (aucun `configurer` réel). Rien n'est lu du matériel (carte graphique, écran). Contrat 1.69 `origine` servi mais NON lu : 788 fiches « boutique » cachées à Frogtend tant que le numéro de version n'est pas envoyé. 1.72 servi, rien de codé.
    - Découpage proposé : **ZR1 « Options de lancement sûres »** (lire 1.69 et prévenir Firehouse ; brancher `argument_lancement` contre la liste fermée du savoir, rangé par jeu dans Frogtend et retirable ; ne plus proposer un réglage en anglais avec un lien ; Steam/Epic : voie officielle des arguments à lire d'abord, refus clair sinon) ; **ZR2 « Réglages conseillés d'un jeu »** (nouvelle route Firehouse typée : `titre_fr`, `pourquoi_fr`, actions fermées `ini_cle`/`argument_lancement`, un seul accord à cases ; + 1.72 § 4) ; **ZR3 « Émulateurs par jeu, et pour ce PC »** (besoin 47 ; matériel envoyé à Firehouse seulement si Seb l'accepte : vie privée).
    - **Décisions de Seb (18/12)** : (1) la mention de la boutique d'une fiche (`origine`) RESTE visible des autres membres (seuls les possesseurs sont masqués) ; (2) **le zéro réglage garde un MODE AVANCÉ** : Frogtend règle tout seul pour le novice, mais un expert doit pouvoir voir et faire ses propres réglages (arguments de lancement, clés de configuration…) — jamais de réglage caché ou verrouillé.
    - **Suite de ZR1 (cadrage des experts lancement et contrat, 18/12)** : aucun argument de lancement aujourd'hui (refusé dans `analyser_actions` nexus_relais.rs ~1905 et `choisir_lanceur` partie.rs ~1627) ; boutiques lancées par adresse sans argument ; Firehouse n'a jamais servi un argument réel (`arguments_lancement: []` partout) → besoin 91. Voies : exe installé par Frogtend et GOG direct = possibles ; Steam = adresse officielle à essayer avec Seb (fenêtre d'avertissement ?) ; Epic, Amazon, Ubisoft, Xbox, Galaxy = refus clair ; jamais écrire `localconfig.vdf` de Steam. Jamais d'argument sur un lanceur `cmd /C .bat` ni `.lnk` ; GOG direct passe en `raw_arg` → caractères sûrs seulement. **Lots** : **ZR1-c** plus de réglage en anglais dans « Trouver des mods » (proposés sans fichier ni action retirés ; lien PCGamingWiki du pied gardé) ; **ZR1-d** ⚙ Gérer ▸ « ⌨ Options de lancement » (cœur : rangement par jeu, origine Frogtend/personne, validation à chaque lancement ; bureau ET canapé) ; **ZR1-e** mode avancé (saisie libre, anti-triche dit avant) ; **ZR1-f** `argument_lancement` d'un plan (après un exemple réel de Firehouse) ; **ZR1-g** Steam (doc Valve puis essai). ✅ **ZR1-d + ZR1-e codés, relus, corrigés : 0.272.0 (18/12) ; étape 1 validée par Seb (19/12), étapes 2 à 7 (mode avancé) PASSÉES par Seb : « On passe cette partie expert, continuons la suite ».** **Contrat 1.76 (besoins 93 + 94) accepté le 20/12, à servir ; décision de Seb (20/12) : validation AUTOMATIQUE aussi pour les réglages conseillés (93) ; 94 validé par un admin.** Ordre : LU2a (essai) → ZR1-f + ETag → ZR2/ZR3 (1.76) → LU2b. **Contrat 1.76 SERVI le 20/12 22:57 (Firehouse 4.113.1)** : ZR2/ZR3 branchables après ZR1-f. **Défaut relevé par Firehouse (21/12), à corriger avec ZR1-f** : pour un jeu Epic, `version_exe` (PUT /pc/bibliotheque) est lue sur le `launchExecutable` du manifeste Epic (bibliotheque_pc.rs `complements_du_pc`) ; pour Skyrim SE c'est `SkyrimSELauncher.exe` = 1.0.0.0, alors que `SkyrimSE.exe` = 1.7.104.0 → lire d'abord l'`exe` du savoir quand il est connu (même règle que les Mods PC), le lanceur seulement en repli. **Aussi avec ZR1-f (Firehouse, 21/12, contrat 1.63)** : nouvelle sorte d'avertissement `apres_pose` (quand `installation`, texte « Après la pose, il faudra aussi : … », servie quand un 3e geste ne tient pas dans `a_la_main`) → l'ajouter aux sortes connues et RÉPÉTER son texte dans la fenêtre « ✋ posé, à activer » (et le bilan d'un pack) ; aujourd'hui il n'est dit qu'avant le oui (sorte inconnue avec texte = alerte). **Cadrage ZR1-f (21/12, experts contrat + lancement + interface)** : `/triche` circule en `Value` brute (source.rs ~862) : `options_lancement[]` et `options_liees` passent sans rien casser mais ne sont lus nulle part ; le LANCEMENT est prêt (`jouer` → `options_du_lancement` → `lanceur_natif_de_la_partie`, partie.rs ~1736/1751) ; `poser_frogtend` (options_lancement.rs ~333) est écrit mais jamais appelé. À faire : (1) lecteur pur `options_servies` (règle 1.62 STRICTE : préfixe -/--/+, sans « / » ; option entière refusée ; ≤ 8 ; doublons et retraits SANS casse ; plafond 64/65 à trancher, côté sûr) ; (2) `OptionRangee` + `revision` et révision acceptée (serde default) ; source `firehouse:<media_id>` ; une révision plus haute redemande l'accord, un « non » est gardé tant qu'elle ne bouge pas ; fichier commun au PC = argument + révision seulement (titres et effets relus dans le /triche du profil actif) ; (3) filtre `boutiques[]` (clés boutiques_pc.rs ~29 ; copie Firehouse = seulement `[]`, à confirmer par Firehouse) + `applicabilite` (Epic/Amazon/Ubisoft/Xbox/Battle.net : rien proposé, rien rangé, une phrase) + bornes de version (version inconnue = non proposée) ; (4) VERSION durable : ranger par profil le chemin `exe` résolu du savoir, relire `version_produit` dessus dans `complements_du_pc` avant le lanceur Epic (corrige Skyrim SE 1.0.0.0) ; (5) interface : section « Proposées par Firehouse » dans FenetreOptionsLancement (titre, pourquoi, effets TOUJOURS visibles, argument, source ; « ⭐ conseillée » / « au choix » en mots), un seul accord à cases (`accord()`, conseillées pré-cochées), focus jamais sur « Ajouter », alerte si perte et anti-triche dit dans l'accord ; phrase d'intro « Frogtend les pose seul » À CORRIGER ; entrée ⚙ Gérer visible aussi s'il y a une proposition applicable ; (6) `options_liees` dans l'accord d'un mod (lien mod–option à ranger) ; (7) ETag 1.75 : `appeler_brut_entetes` (nexus_relais.rs ~626) perd l'ETag → le rendre ; ranger avec la 1re page des mods et le fichier des packs (`{etag, packs}`, ancienne forme relue ; `majer_pack_garde` efface l'ETag) ; savoir en mémoire courte ; 304 accepté seulement à ETag identique (aligner `outils()` qui accepte tout 304) ; (8) `apres_pose` répété après la pose. Fixtures réelles à relever (lecture seule, accord de Seb) : AoE IV 31497, Cyberpunk 31613 (dont la forme de `options_liees`), un 304 `/mods`. **Décisions de Seb (21/12)** : (1) ZR1-f en DEUX versions : **ZR1-f1** = options servies + accord + rangement par révision + version Epic durable + `apres_pose` répété ; **ZR1-f2** = ETag 1.75 ; (2) lecture réelle en LECTURE SEULE de `/jeu/31497/triche` et `/jeu/31613/triche` autorisée (exemples de test sans secret) ; (3) ordre confirmé : ZR1-f → 1.76 → LU2b (connexion Epic d'abord) → 1.77. **Relectures de ZR1-f1 (21/12, sécurité + lancement + interface)** : 0 bloquant ; importants en correction (accord d'un mod avec `options_liees` qui doit dire les effets et l'anti-triche, focus sur Annuler ; exe du savoir retenu dès sa lecture, sans attendre la version ; attente de Firehouse plafonnée ; « Firehouse ne répond pas » dit ; échec retenu pour la séance dans ⚙ Gérer). **Reporté (décision d'organisation, 21/12)** : le RETRAIT automatique d'une option liée quand on retire le mod qui l'a apportée ; ZR1-f1 range seulement le lien (champ `mod_lie` = nom du mod, dans `options-lancement`), le retrait viendra avec un lot mods ultérieur. **ZR1-f2 (ETag 1.75, 21/12)** : codé, relu (contrat + sécurité : 0 bloquant ; importants en correction : écriture des packs sous verrou de session, 304 accepté SEULEMENT avec le même ETag, tests manquants). **Hors lot, noté (21/12)** : le § 4 du 1.75 (`count=0` = compteur de « Tous » léger, `total` et `mods: []`, sans vérifications) n'est pas branché ; Frogtend ramène encore `count=0` à 1. À faire quand le compteur « Tous (N) » sera retravaillé (petit lot, contrat déjà servi). **Firehouse 4.112.0 (20/12) sert les contrats 1.74 (options de lancement : AoE IV 31497, Cyberpunk 31613) et 1.75 (ETag/304). Décisions de Seb (20/12)** : (1) brancher ZR1-f + l'ETag (CL) **juste après LU2a** (avant LU2b) ; (2) la validation **AUTOMATIQUE** des options rédigées par l'IA de Firehouse lui va (Frogtend revérifie la forme et demande toujours l'accord avant d'appliquer). **Décision de Seb (19/12) : demander à Firehouse ce qu'il faut pour ZR2 (besoin 93, réglages conseillés typés) et ZR3 (besoin 94, relance du 47 : réglages d'émulateur par jeu), puis passer à AMAZON/LUNA en attendant ; retour au zéro réglage dès les exemples réels servis (ZR1-f avec le besoin 91 ; ZR1-g Steam plus tard).** **Décisions de Seb (18/12, après relecture de ZR1-d/e)** : (1) l'entrée « ⌨ Options de lancement » de ⚙ Gérer n'apparaît que s'il y a au moins une option OU si le mode avancé est allumé (le profil le dit ; rien n'est caché : le réglage reste visible) ; (2) les options ne vont qu'à un programme rangé DANS le dossier du jeu (un lanceur choisi ailleurs ne les reçoit pas, dit clairement) ; (3) le clavier à la manette est COMPLÉTÉ (majuscules et « = . : _ + / ») pour ajouter une option au canapé. **Décision de Seb (18/12) : ZR1-d et ZR1-e codés ENSEMBLE** (sans option servie par Firehouse, seul le mode avancé rend ZR1-d essayable). **Décisions de Seb (18/12)** : les options de lancement valent **pour le PC** (pas par personne ; l'auteur est noté) ; le **mode avancé** s'allume **par chacun dans son profil**, éteint par défaut. **Cadrage du contrat 1.76 (22/12, experts contrat + lancement + interface, lecture seule)** : `reglages_conseilles[]` arrive DÉJÀ dans le `/triche` brut (source.rs ~862) ; réutilisables de ZR1-f1 : `texte_servi`, bornes, révision entière, `copie_acceptee` (à appliquer PAR ACTION, l'union `boutiques` du réglage recalculée), `dans_les_bornes` ; PAS `applicabilite` (refuse Epic : faux pour un .ini) ; `source` = CHAÎNE (lecteur à part). Moteur `ini_cle` 1.63 B réutilisable (calcul pur, retrait seulement si valeur encore la nôtre, CRLF/BOM gardés, dossier absent refusé, lecture seule/lien/OneDrive en ligne refusés, Documents par SHGetKnownFolderPath — Seb : redirigé OneDrive, vu) ; MANQUE : champs `type`/`base` (lecteur 1.76 à part, bases jeu|documents_my_games seules), **cp1252** (refusé aujourd'hui ; comparer en octets, ASCII seul pour section/clé/valeur), **ligne retrouvée avec ou sans espaces** autour du « = » (aujourd'hui littérale : Cyberpunk « = » doublerait la ligne ; mode 1.76 seulement), boutiques par action, rangement HORS manifeste de mod (fichier des réglages posés : clé, révision, refus, IniPosee, base résolue), contrôle croisé réglage ↔ mod sur la même clé, phrases propres (celles du cœur disent « l'outil »). Garde-fous : `.ini`/`.cfg` seulement, jamais un chemin passant par Saves/Save ni une extension de partie ; jeu fermé ; abri des parties existant réutilisable (nouveau déclencheur) ; au lancement : vérifier seulement, jamais réécrire. Relevé réel (lecture seule) : Skyrim.ini Epic de Seb (OneDrive, ASCII, CRLF, sans sIntroSequence), user.ini de Cyberpunk absent mais dossier présent. Fixture réelle Skyrim à relever (aucune) ; relevé Cyberpunk : cp1252, `effets_fr: []`, `cle_reglage` opaque. Interface : entrée à part « 🔧 Réglages conseillés » dans ⚙ Gérer (même fonction au canapé), fenêtre maison sur le modèle de FenetreOptionsLancement, un seul `accord()` à cases, fichier et valeur avant → après dans « 📋 Voir le détail », « ↩ Remettre comme avant », états en plus : dossier absent (grisé « lance le jeu une fois »), déjà ainsi, changé depuis ; une seule lecture bornée de /triche pour options ET réglages ; `verifie_sur` montré seulement en forme courte. **ZR3 : écart à signaler à Firehouse** — la famille d'Eden n'a PAS de dossier de données par personne chez Frogtend (un seul `<émulateur>/user/`, personnes = utilisateurs Switch `-u`) : `config/custom/<TITRE_ID>.ini` vaut pour toute la maison ; `citron_neo` inconnu de Frogtend ; rien servi (`[]`) → recommandation : ZR3 reporté (au plus le lecteur strict + tests). **Décisions de Seb (22/12, formulaire)** : (1) **ZR2 SEUL** (une version, bureau + canapé) ; ZR3 attend un premier réglage Switch servi ; (2) lecture réelle en LECTURE SEULE du `/triche` de Skyrim SE et de Cyberpunk autorisée (fixtures) ; (3) prévenir Firehouse de l'écart ZR3 (pas de dossier par personne pour la famille d'Eden ; citron_neo inconnu). ✅ **ZR2 codé, relu (contrat + lancement + interface + sécurité : 1 bloquant commun — un réglage posé doit rester listé et retirable sans Firehouse —, importants : oui sur la révision, etat.json revérifié, état « impossible » jamais coché, retrait qui garde la ligne d'un mod, section null, contenu de ligne strict, provisoire à soi), corrigé ; contre-relecture : 1 bloquant nouveau (rangement rendu « abîmé » par la pose elle-même) corrigé + invariant pose_saine ; 12/15 mutations attrapées puis les 3 des commandes couvertes : 0.277.0 (22/12).** Ajout du codeur accepté : « 🗂 Mettre ce fichier de côté » (renomme etat.json abîmé, jamais d'effacement). Hors lot : vérification au lancement, ZR3, argument_lancement mixte (« pas encore géré »).
    - **Demande de Seb (18/12, essai 0.270.0) : « 📚 Trouver des mods » toujours très lent → un cache local, ne recharger qu'en cas de nouveauté.** Diagnostic de l'expert contrat (lecture seule, rien mesuré) : rien n'est gardé d'une ouverture à l'autre (`nx`/`ms`/`pk` recréés et vidés au démontage) ; chaîne en série demande → jeu Nexus → savoir → recommandés (+ `/triche` avant si l'onglet n'est pas imposé) ; listes du relais SANS gzip (`Client::brute` → `http_flux` `.no_gzip()`, firehouse.rs ~286) ; `/triche` ×2 et `/savoir` ×2 à chaque ouverture ; « Tous » page 1 et ses relectures (31 s) même sur « Recommandés ». Le contrat n'a ni ETag/304 sur `/nexus/{jeu}/mods`, `/savoir`, `/packs` (seulement `revision`, `maj_le`, `maj?periode=`). **Décision de Seb (18/12) : « fais CL » MAINTENANT, avant ZR1-d.** ✅ **CL validé par Seb (0.271.0, 18/12, étapes 1 à 5 : « c'est plus rapide » ; étape 6 hors ligne facultative non faite ; ETag/304 à brancher quand Firehouse aura confirmé le besoin 92).** **Lot « CL »** : (1) sans besoin API : paralléliser, supprimer les doubles, gzip pour les réponses JSON du relais (jamais l'archive), « Tous » seulement à l'affichage ; (2) cache du PROFIL des premières pages (`<profil>/mods-pc/listes/<domaine>/…`), affiché tout de suite avec sa date puis revalidé en fond (rien ne bouge si identique) ; packs gardés affichés d'abord ; savoir jamais écrit sur disque ; seulement repris en RAM ≤ 15 s POUR L'ÉCRAN (règle de Frogtend, mods_pc.rs) ; **décision (18/12) : la POSE relit toujours `/triche` et le savoir chez Firehouse, jamais depuis la mémoire courte** ; changer de jeton efface les listes et packs gardés ; un 401/404 efface la page gardée ; (3) besoin API : ETag/304 sur ces routes ou une route d'empreintes par jeu.
    - ✅ **ZR1, 1re brique : lire le contrat 1.69 (0.268.0, validée par Seb le 16/12, 5 étapes ; V_ORIGINE = 0.268.0 posé chez Firehouse ; contrat 1.73 : `possesseurs` = lignes du jeton seulement)** (`origine`, `boutiques`, `deja.origine`, `possesseurs`)**. Cadrage de l'expert contrat (15/12) : User-Agent `Frogtend/<version>` déjà envoyé partout (test à ajouter) ; le cache réécrit `JeuResume` → champs `origine`/`boutiques` + `SCHEMA_CATALOGUE` 3→4 (relecture complète) ; fiche `boutique` = aucune version → plus de « ➕ Mettre dans ma ludothèque » ni « pas encore téléchargé » ; lien carte du PC ↔ fiche par `id_boutique(source, id)` dans le cache du PROFIL (jamais dans le registre partagé), branché sur triches (`/jeu/{f}/triche`, tables ce_1 de KCD), session (`media_id`), assistant, jaquette ; `/recherche` : `deja.origine = boutique` → « 📨 Demander une copie à Firehouse ». Relevés réels demandés à Firehouse (RELEVE-1.69.md). À la publication : donner V_ORIGINE à Firehouse. **Décisions de Seb (15/12)** : (1) mes jeux de boutique gagnent la fiche SUR LEUR CARTE du PC, sans doublon ; les fiches `boutique` possédées seulement par d'autres ne sont PAS mêlées au « Catalogue Firehouse » (trouvables par la recherche, avec « 📨 Demander une copie ») ; (2) la carte reliée prend la JAQUETTE de Firehouse (celle de la boutique si Firehouse n'en a pas encore). **Décision de Seb (16/12, essai ZR1 étape 3) : UNE SEULE PAGE « 🎯 Triches et mods »** — **Cadrage UI (16/12) et choix de Seb : onglets À PLAT « 🧩 Installés · 📚 Trouver des mods · 📦 Packs · 🎯 Triches »** (Triches = trainer + tables Cheat Engine + l'outil Cheat Engine ; jeu émulé : codes seuls, sans Cheat Engine ; Switch : 🧩 Mods · 🎯 Triches ; barre seulement s'il y a ≥ 2 onglets). Page coquille `/triches?jeu=&onglet=` qui embarque PageModsPc / PageMods / PageTriches (sans titre, retour ni Échap à elles), anciennes routes `/mods` redirigées (replaceState), une seule entrée « 🎯 Triches et mods » partout (Gérer, panneau hors partie aussi, fiche, Taodbox, jeu émulé au canapé), un seul retour de focus, LB/RB = barre du haut. ✅ **TM1 + TM2 validés par Seb (0.269.0, 17-18/12, 5 étapes ; deux défauts de l'étape 3 corrigés pour la version suivante : note « tables Cheat Engine » sur un jeu émulé, « ? code(s) »)**. **Lot TM1** = une seule porte (navigation) ; **lot TM2** = ranger « 🎯 Triches » (trainer déplacé, ordre Trainer/Tables/Codes/outil, pas de CE pour un émulé, lien PCGamingWiki dans Trouver, section Mods supprimée, relire après une partie). — aujourd'hui le menu « ⚙ Gérer » a « 🧩 Mods » ET « 🧰 Triches et Cheat Engine », qui ouvre une page « Triches et mods » contenant aussi une partie Mods : confus. À faire (lot à part, après les essais ZR1) : un seul bouton « 🎯 Triches et mods » partout (menu Gérer, panneau, fiche, canapé) qui mène à UNE page à onglets (Mods, Packs, Triches, Cheat Engine). **Décision de Seb (16/12, essai ZR1 étape 2) : CHACUN NE VOIT QUE SES PROPRES JEUX DE BOUTIQUE** — Frogtend n'affiche plus rien sur les jeux des autres (ni « aussi chez quelqu'un d'autre », ni « un autre membre de la famille l'a ») ; seulement « toi (Epic) », admin compris ; demandé à Firehouse de ne plus envoyer les lignes `possesseurs` des autres. À part, en commit séparé : titre Epic « Cyberpunk 2077? » gardé à tort par `fusion_installes` (noyau.rs ~1556) — ne garder le titre de la carte que s'il n'est pas lui-même réparable.
  - **MS3 « Trouver au canapé, un seul oui »** : clavier maison à la manette (aucun n'existe) pour la recherche servie
    (`q`), réutilisable (renommer un pack…) ; filtre « mis à jour pour ta version » (`a_jour=1`, servi, pas utilisé) ;
    accord unique COURT (3-4 lignes + « Voir le détail ») ; (w) la phrase de fin de l'accord (`ligneGardeDeCote`, modsPc.ts) parle encore de « tes parties […] mises à l'abri » pour un preset ReShade, qui n'y touche pas → la dire selon ce que le mod touche (avec le besoin 88) ; (y) MS2, Cyberpunk (Seb, 14/12) : « Installés » montre en tête le bloc du Trainer FLiNG « Pas encore installé … ⬇ Installer le trainer » : un outil NON installé dans l'onglet « ce qui est dans le jeu » → le passer dans « Trouver des mods » (ou ne le montrer dans Installés qu'une fois posé) ; (z) MS2, Cyberpunk : le seul « ⬇ Proposé par Firehouse » est « Bypass REDlauncher or GOG Galaxy » : texte en ANGLAIS, « Pas de fichier à installer : c'est un réglage à faire », bouton « 🔗 Voir la page » (site extérieur) — le contraire de « tout s'installe depuis Frogtend » pour un novice → un réglage proposé doit être traduit et fait PAR Frogtend après un oui (option de lancement), sinon ne pas être proposé ; à voir avec Firehouse (fiche FR) ; 2e cas (Age of Empires IV, 14/12) : « Skip intro video — Use the -nomovies command line argument » : un argument de lancement que Frogtend sait poser lui-même (options de lancement du jeu) après un oui ; (x) « Durée d'installation : environ 4 min » pour 4,2 Mo : réponse de Firehouse (13/12) : la durée est PAR outil, plancher 1 min, et Firehouse additionne aussi dans un pack → la somme de `dureeOutils` est juste, l'excès vient du plancher (besoin 89, côté Firehouse) : rien à changer chez Frogtend ; un plan `refuse`/`inconnu` dit AVANT le oui, pour le mod et
    chaque prérequis, sans rien préparer chez Firehouse (défaut : `mods_pc_preparer` ne s'arrête pas sur `refuse`).
  - **Attend Firehouse (besoins 86-89)** : catégories par mod (types), prérequis connus avant le oui avec
    « facultatif » (case décochée), « touche aux parties » par mod, durée d'installation définie.
  - Écarts de doc à corriger au passage : `tendances` est une `liste=`, pas un `tri=` (CONTRAT l.1043, nexus_relais.rs
    l.1846/1978) ; `outils_attendus` est servi (nexus_relais.rs l.1556) ; CONTRAT l.1191 « RIEN codé » périmé.

  **Tournée d'essais — relevés à corriger (13/12)** : ReShade Skyrim (preset 102004) : Firehouse recopiait les prérequis Nexus du preset (42731 Azurite, 86492 Community Shaders, 43158 Lux) en `installer_prerequis` ; ils ne sont QUE recommandés (l'archive n'a qu'un .ini, effets couverts par reshade_fx_sweetfx/astrayfx) et Community Shaders (SKSE) est impossible sur Epic → défaut chez Firehouse, correction proposée à Seb (prérequis d'un preset facultatifs, retrait sur Epic de ceux qui dépendent de SKSE). Côté Frogtend, À CORRIGER quoi qu'il serve : (1) les prérequis doivent figurer DANS l'accord unique, sous leur NOM (jamais « mod 42731 »), avec la taille totale ; (2) un prérequis impossible (plan arrêté) se dit AVANT le oui, sans rien préparer chez Firehouse ; (3) un prérequis facultatif se propose en case à cocher, décochée par défaut. Relevés d'interface (k) (l) (m) (n) : voir A-TESTER. Remarque de Seb (13/12) : aucun preset ReShade dans le pack conseillé de Skyrim, et la moitié du pack demande SKSE (impossible sur Epic) → un pack conseillé doit être posable EN ENTIER sur la copie de la personne (par boutique), preset ReShade compris ; transmis à Firehouse, première brique du « zéro réglage ». Autres relevés de simplicité (13/12, Cyberpunk) : (q) « Mes mods » garde l'ancienne liste « Proposés par Firehouse » (16 liens « Sur Nexus Mods : s'installe après Mod Manager Download ») à côté du vrai « 📚 Tous les mods » (installation d'un clic) : deux façons, la vieille est le contraire du simple ; (r) le sélecteur « Mes mods | Tous les mods | Packs » ne se remarque pas (Seb ne l'a pas trouvé) ; (s) « Tous les mods (28 717) » : « c'est de la folie » (Seb) — pour un novice, mettre en avant les Recommandés et une recherche, le chiffre et la liste complète en retrait ; (t) la page ouvre sur le passé Vortex (284 anciens mods). (v) Taodbox (13/12, Seb) : pose et retrait d'ArchiveXL à la manette ✅ « techniquement c'est bon et simple MAIS » dans « 📚 Tous les mods » au canapé il n'y a NI recherche, NI tri, NI filtre par type : un mod en bas de liste serait introuvable → recherche à la manette (clavier virtuel), tri (recommandés, populaires, récents) et types (outils, visuels, gameplay, correctifs…), au bureau comme au canapé.

**Lot M — modding des jeux PC (✅ découpage validé par Seb le 25/11, M1 lancé)** :
- **M1 (sans Nexus)** : (a) les jeux GOG acceptés pour les mods (aujourd'hui Steam seul : `jeu_pour_un_mod`, `garde_mods`), jeu ET GOG Galaxy au repos vérifiés avant d'écrire ; (b) **retrait des mods de Vortex** : preuve par fichier (listé dans `vortex.deployment.json`, chemins vérifiés, même volume + même index de fichier que le dépôt, ≥ 2 liens, pas de point de réanalyse), DÉPLACÉ sous `<jeu>\Frogtend\vortex\<date>\` (jamais effacé), manifeste du retrait écrit avant, reprise après coupure ; lien rompu (`options.json`) jamais touché, `.vortex_backup` jamais remis ; marqueur retiré seulement dans un dossier vide ; données des mods hors manifeste (configs CET, AMM, sqlite) laissées en place ; `vortex.deployment.json` déplacé en dernier ; opération annoncée et chiffrée (2015 fichiers, 4,1 Go par renommage, 284 mods) ; (c) **recoller** par mod (`source`), réversible ; (d) **abri des parties avant** (déclencheur `avant_mod`, aussi pour un jeu GOG) et avertissement « parties faites avec des mods » ; (e) **repérer les mods périmés** : version du jeu (journal RED4ext « Product version », exe), refus de CET, greffon RED4ext qui n'a jamais fini de charger, changement de version entre deux journaux ; (f) un mod Frogtend ne s'installe jamais par-dessus un fichier encore lié à Vortex ; (g) couper/recoller aussi dans Taodbox ; (h) journal : ids et nombres seulement (corriger aussi `nexus_installer`).
- **M1 codé le 25/11 (0.227.0)** : `mods_vortex.rs` (preuve par fichier, rangement par renommage sous
  `<jeu>\Frogtend\vortex\<secondes>\`, `retrait.json` + copie dans la garde du jeu, reprise, remise par mod ou totale
  sur tous les retraits, marqueurs vides seulement, `.vortex_backup` jamais remis), jeux GOG acceptés pour les mods
  (`gog_pret_a_ecrire`, verrous Galaxy et Vortex ouverts), diagnostic REDengine (3 derniers journaux, ignorés s'ils
  précèdent le retrait), `BlocModsVortex.svelte` au bureau et dans Taodbox. Revues des experts lancement et UI : 2
  bloquants + 10 importants corrigés. Essai réel en LECTURE SEULE (accord de Seb) : 2 014 fichiers prouvés, 1 laissé
  (`options.json`, lien rompu), 284 mods, 4 110 194 748 octets, bon diagnostic. Aucun retrait réel avant l'essai de Seb.
  **Essai réel de Seb (25/11)** : retrait fait (2 014 fichiers rangés, liens gardés, chargeurs partis, 368 dossiers vides retirés, 81 marqueurs gardés avec les réglages des mods, dépôt Vortex intact, vérifié sur le disque) ; Cyberpunk 2.50 démarre sans mods. **À corriger** : pendant le retrait, la barre de progression est restée vide, sans « N fichiers sur 2 014 ».
  Étape 4 (remettre « (4k) Immersive Bullet Holes ») : remis, vérifié sur le disque. **Retours de Seb à corriger** : (1) un mod remis DISPARAÎT de la liste et n'apparaît nulle part : il faut une partie « 🧩 Dans le jeu » (mods remis, puis ceux installés par Frogtend en M2) ; (2) les boutons grisés quand Galaxy est ouvert ne disent pas pourquoi à hauteur de la liste ; (3) Frogtend lance les jeux GOG PAR Galaxy (C4c pas fait), donc Galaxy reste ouvert après une partie et bloque le bloc Mods : avancer C4c, ou proposer « Fermer GOG Galaxy » avec accord ; (4) « je ne me souviens pas avoir installé 284 mods » : beaucoup sont des pièces (prérequis comme ArchiveXL/Codeware/TweakXL, patchs de compatibilité, variantes, traductions) ; Vortex ne garde pas qui a été choisi à la main.
  **✅ Décisions de Seb (25/11)** : (a) une **0.227.1 d'abord** (partie « 🧩 Dans le jeu », compteur du retrait, motif du verrou près des boutons) ; (b) pour Galaxy laissé ouvert : **avancer C4c** (lancement direct des jeux GOG, sans Galaxy) ; ordre : 0.227.1, puis C4c, puis M2.
  **0.227.1 codée le 25/11** : partie « 🧩 Dans le jeu » (re-ranger un mod remis, preuve par l'identité notée, sans
  dépôt ni 2 liens ; « 🧹 Tout ranger de nouveau »), progression dès la vérification, motif du verrou près des listes,
  messages vrais. Revues lancement + UI : 0 bloquant ; corrigés : garde-fou `installer_dans` contre un fichier remis,
  `retirer_du_pc` refusé si des mods sont rangés dans le jeu, recalage écrit après coupure, état `Parti`, total global
  de la progression. Cause de la barre vide : rien n'était émis pendant l'abri et la preuve ; l'absence d'affichage
  pendant les 5 s de rangement reste NON expliquée (à regarder au prochain essai). Essai réel en lecture seule après
  le retrait de Seb : état lu sans rien écrire (1 mod remis, 283 retirés, 0 posé, plus d'alerte).
  **✅ M1 VALIDÉ par Seb le 25/11** (0.227.0 étapes 1–4, 0.227.1 étapes 1–3 ; étape 6, Taodbox, à la prochaine séance canapé).
  **25/11, Seb** : Vortex désinstallé ET son dépôt « Vortex Mods » supprimé (« au moins on pourra vérifier que tout vient bien de Firehouse »). Constat : les 2 013 fichiers rangés ont encore 2 liens (dépôt sans doute dans la Corbeille) ; le dossier du retrait dans le jeu devient la SEULE copie des mods de Vortex (3,98 Go) : jamais effacé. « VortexDownload » (les archives) existe toujours : utile en M2 pour reconnaître les mods par md5. Remise et re-retrait ne doivent jamais exiger le dépôt (0.227.1). **Vision de Seb** : à la fin, un grand ménage pour ne plus dépendre de l'ancien système (LaunchBox / Vortex) : tout vient de Firehouse et passe par Frogtend.
  **✅ Précisé par Seb (25/11) — le « grand ménage » (lot à venir, après M2, à découper avec lui)** : plus de LaunchBox comme système, plus de Vortex installé ; les mods ET les outils (Cheat Engine, Special K, ReShade, etc.) sont **gérés par Firehouse** et installés **proprement dans des dossiers de Frogtend** (règle « pas de pieuvre » : dossiers réglés, jamais éparpillés). Point de départ : ce qui existe déjà sous `D:\LaunchBox\Modding` (Cheat Engine 7.5, Special K, ReShade 6.3/6.4, trainers, KHPCPatchManager, RE2Mods…) — inventaire chiffré et accord avant tout retrait. Cheat Engine : déjà servi par Firehouse (lot 8, 02/10).
- **✅ Seb (25/11), après l'essai de la 0.227.1** : « tout ce texte qui parle de retiré / remettre, c'est étrange » : le bloc Vortex est un DÉMÉNAGEMENT unique (mods posés hors de Frogtend, ce qui ne doit plus arriver). À partir de M2, le bloc « 🧩 Mods » montre les mods GÉRÉS PAR FROGTEND (Firehouse/Nexus) ; la partie Vortex **disparaît de la fiche une fois le déménagement fini** (mods reconnus et réinstallés depuis Firehouse) ; la copie rangée reste sur le disque tant que Seb ne demande pas de l'effacer. Le long bilan du retrait ne doit pas rester affiché en permanence.
- **M2 (relais Nexus de Firehouse, besoin 61 A)** : identifier les archives de Vortex (`md5_search`), proposer les mises à jour (prérequis d'abord), télécharger en Premium sans clic, réinstaller ; .rar (29 archives) et archives > 2 Go à traiter.
- **M2 — avis des experts contrat, lancement, interface (03/12) et choix de Seb** : côté client, AUCUNE route `/nexus/`
  de 1.54 (seule la voie nxm + clé personnelle, `nexus.rs`) ; erreurs Nexus à traduire par leur `code` (429 attendre
  `Retry-After`/`reprise_*`, 502/503 jamais rejoués seuls, 504 une fois / 5 min, 409 `archive_changee` → relire
  `obtenir`) ; `fichier.url` relative sous `/api/jeux/v1/nexus/fichier/` seulement ; adulte = « non reconnu » ;
  téléchargeur `source.rs` (Range, If-Range, sha256) à compléter (arrêt, `.part` nommé par la clé, simulé) ; pose
  `mods.rs` : zip/7z seulement, 2 Go, rien de propre à Cyberpunk → rejouer le PLACEMENT noté par M1 (retrait Vortex :
  chemin par fichier et source avec l'id Nexus), décalé par analogie pour une nouvelle version, refus sinon ; page
  `contenus/PageMods.svelte` (Switch) rendue générique ; BLOQUANT : pas d'entrée « 🧩 Mods » pour un jeu GOG
  (`jeu.svelte.ts:1823`). Relevé en lecture seule (03/12) : archives Vortex de Cyberpunk = 287 (245 zip, 29 rar, 13 7z),
  6,08 Go, aucune > 2 Go ; le dossier se RÈGLE dans l'interface (jamais en dur), lu et listé seulement. Firehouse :
  au plus 60 `obtenir` par heure (≈ 5 h pour tout, annoncé avant).
  **✅ Choix de Seb (03/12)** : réinstaller la version la PLUS RÉCENTE, avec la compatibilité 2.50 affichée (la route
  `compatibilite` de M3 entre dès M2 ; « inconnue » jamais « compatible ») ; plan = TOUT, décochable, prérequis ajoutés
  d'office, « pas compatible » décoché d'office, un seul oui chiffré ; .rar par un LECTEUR INTÉGRÉ (UnRAR officiel,
  dans un Frogtend enfant) ; archives NON gardées sur le PC (Firehouse les garde : réinstaller = retélécharger depuis
  Firehouse). REDmod hors de M2 (M2-bis). Découpage : M2a page générique + entrée GOG + résumé dans la fiche (bureau et
  canapé) → M2b reconnaissance (md5 locaux, `/nexus/jeux`, `md5`, lecture seule) → M2c plan chiffré + compatibilité +
  obtenir/archive + pose par placement repris, prérequis d'abord, abri des parties une fois, Galaxy relu avant chaque
  mod → M2d mises à jour + disparition de la partie Vortex.
- **✅ Seb (03/12) : les mods de TOUS les jeux PC**, pas seulement Cyberpunk (banc d'essai) : trouver, poser, expliquer,
  mettre à jour, même pour un jeu ajouté demain. Le savoir (où poser, chargeurs, activation, fiche en français, plan de
  pose par mod) vient de FIREHOUSE, qui parle à Nexus (besoin 71, envoyé le 03/12) ; Frogtend n'a AUCUNE règle par jeu
  en dur. En attendant : M2 réinstalle les anciens mods de Vortex (tous les jeux) au placement relevé, et dit « pas
  encore de mods proposés pour ce jeu » ailleurs. Écriture hors du dossier du jeu : SEULEMENT la base fermée
  Documents\My Games\<sous-dossier servi> (copie avant modification, retrait prouvé), accord de Seb du 03/12.
- **M2a codé le 03/12 (0.241.0)** : `contenus/ListeMods.svelte` + `sourceMods.ts` (liste générique ; `PageMods.svelte`
  = source Switch, ses 30 tests inchangés) ; source PC pour TOUT jeu PC (`mods/modsPc.ts`, `modsPc.svelte.ts`,
  `PageModsPc.svelte`, `actionsVortex.ts`) ; `choisirMods` supprimé (→ `retirerModPose`, `installerModPropose`) ;
  entrée « 🧩 Mods » ouverte aux jeux GOG (`BOUTIQUES_MODS`, recopie de `jeu_pour_un_mod`, test qui relit
  commandes.rs) ; question de risque pour toute boutique (aussi par lien Nexus : `InfosNexus.boutique`) ; verrou
  Galaxy lu pour tout jeu GOG (`verrou_a_lire`) ; bande de droite et canapé = `ResumeModsPc`. Revues lancement + UI :
  0 bloquant ; 4 importants (verrou GOG sans Vortex, Nexus GOG, bilan du retrait inatteignable, « Revérifier » sans
  relecture) et 10 mineurs corrigés. Coût noté : relevé des processus à chaque lecture d'un jeu GOG.
  **✅ M2a VALIDÉ par Seb le 03/12** (0.241.0 étapes 1-3, 5-7 ; 0.241.1 étape 4 bis : la ligne garde sa place).
- **✅ Seb (03/12, relayé par Firehouse, amendement 2 de 1.62)** : « les recommandés c'est bien, mais il faut SURTOUT
  présenter TOUS les mods dispo pour la version du jeu possédée ; et en cas de nouvelle installation, vérifier la
  compatibilité si la version du jeu a changé ». Côté Frogtend : liste complète paginée avec verdict par mod (inconnu
  jamais « compatible ») ; version du jeu notée à chaque pose ; si elle change, revérifier les mods posés AVANT de
  relancer, prévenir pour chaque false/null, ne rien retirer sans accord ; hors ligne ou réseau lent (attente
  plafonnée) → le jeu part quand même avec « compatibilité pas revérifiée ». Précisions envoyées à Firehouse (total, q=,
  ordre stable, version exe seule → version_jeu_reconnue).
- **M2b codé le 03/12 (0.242.0)** : `nexus_relais.rs` (1.54 : etat, jeux, md5 par lots, mod ; erreurs par `code`, garde
  429/504 commune ; critère suivant seulement sur 400/404) ; `mods_anciens.rs` (dossier RÉGLÉ `dossierAnciensMods`,
  lu seulement, liens/jonctions refusés, OneDrive jamais lu, md5 par Mo avec arrêt, départage par nom puis taille,
  cache PAR PROFIL, quota comparé avant les lots et avant les fiches, premium vérifié, jeu occupé pendant la lecture,
  verrou par (profil, jeu), sous-dossier au choix, « changer de jeu Nexus ») ; page Mods : onglet « 🗂 Anciens
  téléchargements », lien par nom exact puis id Nexus ; dossier choisi aussi au canapé. Route `fichiers` laissée à M2c
  (quota). Revues contrat, lancement, interface : 2 bloquants (OneDrive lu = téléchargé ; media_id négatif envoyé) +
  importants corrigés ; contre-relecture : 0 bloquant, 2 importants corrigés (quota affiché « inconnu », quota non
  comparé dans l'accord). JAMAIS ESSAYÉ EN VRAI (vrai relais, vrai OneDrive).
- **✅ Seb (03/12), après l'étape 1 de la 0.242.0** : « l'ancienne installation LaunchBox va disparaître ; on s'en
  fiche un peu des anciens mods : une fois le dev terminé, on partira d'une installation PROPRE (sans Vortex, sans mods
  non installés par Frogtend) ». Donc : M2b (reconnaissance) LAISSÉ tel quel, essais arrêtés (étape 1 validée), plus
  rien ajouté ; il disparaîtra au grand ménage avec le reste de Vortex/LaunchBox. Plus AUCUN effort de migration
  depuis Vortex (placement rejoué, M2d « disparition du bloc Vortex » abandonnés). Suite choisie par Seb : PRÉPARER LA
  POSE générique en attendant 1.62 (télécharger une archive préparée par Firehouse : obtenir/archive 1.54 avec reprise
  et sha256 ; lecteur .rar intégré ; pose dans plusieurs racines du jeu et dans Documents\My Games ; activation
  ini_liste/liste_texte), rien montré tant que 1.62 n'est pas servi.
- **M2c-prépa codée le 03/12 (commit, SANS version : rien de visible)** : `nexus_relais.rs` obtenir (rappels au
  Retry-After, 504 rejoué au plus 1 fois / 5 min, abandon après 30 min sans progrès de `recus`, arrêt) + archive (url
  relative seule, ETag de la 1re réponse gardé et renvoyé tel quel, X-Sha256 comparé d'emblée, sha256 final, `.part`
  nommé par la clé, 409 → relire obtenir, archive effacée après pose réussie) ; `source.rs` `telecharger_avec` ;
  `lecteur_rar.rs` (crate unrar 0.5.8, licence UnRAR : lecture libre ; dans l'enfant isolé ; chiffré, multi-volumes,
  redirections RAR5 refusés via unrar_sys) — .rar PAS ouvert par la voie nxm/GitHub ; `mods.rs` pose à RACINES fermées
  (`jeu`, `documents_my_games` par FOLDERID_Documents ; base et Documents jamais un lien ; chemin résolu noté, retrait
  refusé s'il a bougé), règles `depuis/vers_racine/vers/ignorer`, fichier non couvert = refus, plafond en paramètre ;
  `mods_activation.rs` (ini_liste, liste_texte, aucun ; octets conservés, copie avant, relu avant d'écrire, seule la
  ligne de Frogtend retirée). Retrait tout ou rien, OneDrive jamais lu. Revues lancement + contrat : 0 bloquant,
  importants corrigés. Formes 1.62 SUPPOSÉES (activation.format, ignorer, depuis "") à revoir sur les exemples réels.
- **Règle de Seb sur les IMAGES (04/12, transmise par Firehouse, tel quel)** : « pour tout ce qui est images,
  également celles des jeux, il faudrait qu'elles soient téléchargées en local chez le user pour éviter d'avoir une UI
  sans aucune image en cas de perte de réseau. Bien entendu une mise à jour d'image se répercute chez le user, à moins
  que ce soit lui qui ait choisi une image personnelle. » → toute image servie par Firehouse est gardée PAR PROFIL et
  montrée hors ligne ; empreinte changée ou ETag (If-None-Match → 304 garde, 200 remplace) ; image désignée par id =
  immuable ; image personnelle jamais remplacée. État (04/12) : jaquettes, galerie, visuels déjà conformes (par profil,
  sous empreinte, repli hors ligne) ; images des serveurs FAITES le 04/12 (commit a0b14e9 : par profil, sous l'empreinte, hors ligne ; plafond/ménage pas inclus, cf. IDEES),
  vignettes des mods PC (route Firehouse 4.41.5 ; `image_empreinte` demandée dans les listes et la fiche).
- **M2c LIVRÉ en 0.243.0 (04/12)** : cœur (commit « M2c cœur », revues contrat + lancement, contre-relecture) puis
  orchestration et interface (`commandes/mods_pc.rs`, `installNexus.ts`, `modsNexus*.ts`, fenêtre `fomod`, ListeMods
  paginée par le serveur, protocole `vignette.localhost`), revues interface + contrat + lancement ; courses
  jeu/téléchargement/mod fermées (une version ajoutée attend la fin de partie). Restes connus : place dans le jeu pas
  dite à l'accord (connue au plan seulement), préparation chez Firehouse sans « Arrêter », abri proposé à chaque mod
  du parcours (prérequis compris), fiche complète (`mods_pc_fiche`) pas encore affichée (fiche_fr des listes),
  POST /nexus/demandes pas codé (pas d'exemple réel).
- **Chantier MODS PC en autonomie (Seb, 04/12 ~05:00, TRANSMIS PAR FIREHOUSE)** : Seb demande d'avancer « le plus
  possible en toute autonomie » en partageant les tâches. Voulu : PACKS tout prêts ET liberté de piocher ; une sélection
  s'enregistre en pack nommé par jeu (depuis Firehouse ou Frogtend), « je veux ce pack et hop » ; Frogtend installe tout,
  outils compris, et dit si ça coince ; Seb ne trie, ne lit ni ne valide jamais jeu par jeu, il ne dit « oui » que quand
  ça coûte (place, téléchargement, argent). Sécurité des outils (1.63) : (a) mods toujours par Firehouse, jamais le
  téléchargeur de Fluffy, lectures GitHub d'OpenKH tolérées ; (b) DLL injectées et fichiers du jeu modifiés AUTORISÉS
  avec original sauvegardé/restaurable, empreinte contrôlée, personne prévenue ; (c) TRAINERS ouverts à TOUS les
  profils ; (d) OpenKH/KH : ~43 Go et durée annoncés, seulement sur le oui de la personne. ✅ (b) et (c) CONFIRMÉS par Seb
  à Frogtend le 04/12 (« Je confirme ce que t'as transmis firehouse »). Partage accepté : Firehouse F1 familles de moteurs +
  auto-vérification, F2 contrat 1.63 outils, F3 packs côté serveur, F4 étude « Cheat Engine piloté par IA » ;
  Frogtend G1 (M2d ci-dessous), G2 retour de pose (proposition envoyée le 04/12 : POST /nexus/retours, événements
  fermés pose/retrait/lancement_ok/lancement_plante, codes fermés, aucun chemin ni texte libre), G3 interface des
  packs (sur la forme F3 seulement), G4 essais réels avec Seb.
- **SKSE64 et Skyrim Epic (07/12)** : SKSE64 n'existe pas pour la version Epic (site officiel) → besoin 76 en pause
  (Seb) ; les mods SKSE sont refusés sur Skyrim Epic par Firehouse (4.60.5), phrase montrée telle quelle.
- **1.67 côté Frogtend (0.256.0, 07/12)** : règle des mods et packs PC (Cheat Engine et trainers inchangés) —
  anti-triche local ou nommé par /triche → refus ; dossier trop grand refusé à la pose → refus dit dès l'écran ;
  savoir `aucun` (domaine POSÉ, boutique du jeu) et /triche lu et pas « en ligne » → plus de question ; `present` →
  refus B3 + phrase de Firehouse (bandeau page Mods) ; sinon la règle d'avant. À la pose, une erreur de Firehouse se dit
  telle quelle. **Question ouverte à Seb** : permettre un jour les mods « hors ligne seulement » dans un jeu à
  anti-triche (Elden Ring) ? Refus gardé en attendant.
  **Réponse relayée par FIREHOUSE (08/12)** : « Oui on permet la triche hors ligne. » → pour `present`, les mods ne
  sont plus refusés : permis, avec la phrase `texte` en tête de la page Mods et sur une ligne dans chaque accord de
  pose ; trainers inchangés (1.63). **✅ Confirmé par Seb directement (08/12, « Confirmé A »)** : la même règle quelle
  que soit la source de l'anti-triche (savoir `present`, dossier du jeu, /triche), pour TOUT jeu PC (boutique ou
  Firehouse) : mod et pack permis, accord de pose obligatoire avec la ligne anti-triche, aucune fenêtre de plus (même
  si le jeu se joue en ligne) ; bandeau en tête des 3 onglets de la page Mods (bureau et canapé). Inchangés : Cheat
  Engine et trainers (refus), dossier de boutique trop grand pour être inspecté (refus), refus d'un mod par Firehouse
  dans /triche (dit tel quel). Livré en 0.256.1.
  **Seb, 08/12 (« A », après l'essai XCOM 2)** : un dossier de boutique trop grand pour être inspecté (plafond 50 000
  entrées ; XCOM 2 ≈ 86 000) n'est plus un refus : question « Risque de bannissement » (risque inconnu), sauf savoir
  `aucun`. Livré en 0.256.2. Un trainer fourni par un pack ou un plan s'y pose aussi après le oui (comme un trainer
  seul, que seul le plan de Firehouse peut refuser). Figer garde le refus du doute (Cheat Engine pose déjà la question).
- **Avenant 1.67 `anti_triche` (projet reçu le 07/12, docs/PROJET-CONTRAT-1.67-RECU.md)** : réponses de Frogtend —
  forme acceptée ; `aucun` (lue ou déduite) → plus de question « Risque de bannissement » sur les mods du jeu ;
  `present` → la phrase de Firehouse en tête de la page Mods (bureau et canapé) + une ligne dans chaque accord, sans
  fenêtre de plus ; clé absente/illisible/hors liste → `inconnu` (comportement actuel). Codé seulement sur relevés réels.
- **✅ Outils installés d'office (Seb, 08/12)** : Cheat Engine (et chaque outil GLOBAL prévu) est proposé au 1er
  lancement de Frogtend — et après une mise à jour si un outil manque — dans UNE seule fenêtre d'accord (liste, tailles,
  un oui = tout s'installe, aucune autre question). Dossier par défaut sans question : `…\Frogtend\Outils` à côté des
  émulateurs (disque des jeux ; chez Seb E:\Frogtend\Outils, déjà réglé), modifiable dans les réglages. Jamais dans le
  dossier du programme. À faire dans le lot Cheat Engine, avant les tables.
  Dans le même travail : un paquet d'outil REPUBLIÉ à version égale (sha256 servi ≠ celui de l'installation : ex. CE
  7.7.0.10621 corrigé le 08/12, FontSizeAllForms.lua sans U+00A0 et ses trois « > » remis, 41 956 164 o, sha256 fcd8c009…, 53 .lua passés par
  luac5.4 -p) doit être proposé en mise à jour —
  noter le sha256 du paquet à l'installation ; aujourd'hui seule la version compte, donc rien n'est proposé.
- **Cheat Engine, premier lancement (Seb, 08/12)** : « non » au tutoriel et à CEShare pour tout le monde, posé une
  fois par profil (`First Time User`=0, `ceshare\enabled`="0"), choix ultérieurs respectés. Livré en 0.257.1.
- **Contrat 1.68 tables CE FIGÉ (08/12)** : ouverture par l'autorun de Frogtend (PID, `processus` = vérification),
  rangement `<cle>-r<revision>-<nom_fichier>`, sha256 + taille vérifiés, entrée `valeur` figée à sa valeur actuelle,
  retours mesurés depuis l'accusé de l'autorun (120 s / 60 s). **À demander à Seb en codant** : (1) la question Lua
  de Cheat Engine (anglaise) gardée, ou remplacée par une question de Frogtend en français (chargement par flux) ;
  (2) Cheat Engine reste refusé sur un jeu à anti-triche : une table servie avec l'exception d'un admin ne s'ouvre
  pas, sauf décision contraire ; (3) où ranger la table d'un jeu émulé (jamais à côté d'une ROM importée).
  **✅ Seb (09/12)** : (1) **question en FRANÇAIS** par Frogtend avant d'ouvrir une table à script (« Cette table
  contient un script… »), puis Frogtend répond à Cheat Engine : plus de question anglaise ; (2) Cheat Engine sur un
  jeu à anti-triche connu : **plus de refus, la question « Risque de bannissement » comme pour les mods** (tables ET
  Cheat Engine seul) ; trainers inchangés (toujours refusés). (3) reste ouvert (jeux émulés : plus tard).
  Relevé du 09/12 : Cheat Engine sur Cyberpunk 2077 a posé « Frogtend ne sait pas si ce jeu se joue en ligne » alors
  que le savoir dit `aucun` (décision du 07/12) : à vérifier en codant (le parcours Cheat Engine lit-il le savoir ?).
  **Plan du lot (09/12, après les trois experts)** — étape 1 = 0.258.0 : (a) risque Cheat Engine calculé comme celui des
  mods (savoir 1.67 lu ; Cyberpunk `aucun` → plus de question), refus → question « ⚠ Risque de bannissement » (jeux de
  boutique pour « en ligne/inconnu », comme aujourd'hui pour tous), phrase propre à Cheat Engine ; (b) types 1.68 complets
  ; poser une table (accord + taille, `/triche/tables/{cle}/fichier` avec reprise, taille + sha256, rangée
  `<cle>-r<revision>-<nom_fichier>` dans le dossier des tables du jeu, nouvelle révision proposée, l'ancienne jamais
  effacée sans preuve) ; (c) ouvrir : relecture du sha256 juste avant, question EN FRANÇAIS si `securite.lua` ou
  `lua_global` (avec `appels_sensibles` en mots simples), puis l'autorun charge par flux `loadTable(flux, false, true)` —
  ✅ relu dans les sources de Cheat Engine (OpenSave.pas `LoadXML(doc, merge, isTrainer)`) : `true` EXÉCUTE le script sans
  question, et une erreur Lua FERME Cheat Engine (`Application.Terminate`) → « non » = table pas ouverte ; (d) `refus`
  servi montré tel quel (besoin 80). Au bureau et au canapé (même page /triches). Étape 2 = 0.259.0 : canal nommé
  Frogtend ↔ Cheat Engine (nom aléatoire par partie, secret, PID vérifié, commandes fermées `liste`/`activer`) et menu en
  jeu à la manette, un écran par niveau (4 niveaux dans KCD), parent mis en route d'abord.
  **✅ Seb (09/12)** : la page « 🎯 Triches et mods » devient disponible AU CANAPÉ dès l'étape 1 (route sous /taodbox,
  manette, liens navigateur « au bureau seulement ») : poser une table au canapé ; l'ouvrir pendant la partie passe par
  le menu en jeu (étape 2), Taodbox étant derrière le jeu.
  **À trancher avec Seb** : une table posée que Firehouse ne sert plus (retirée, ou cachée à ce profil) reste ouvrable
  (fichier vérifié à la pose) ; seul un `refus` servi, relu à chaque ouverture, la bloque. Si Firehouse retire une table
  parce que son script est jugé dangereux, faut-il bloquer aussi les copies posées ?
  **✅ Seb (12/12)** : OUI — une table retirée par Firehouse parce que dangereuse est retirée aussi chez Frogtend
  (plus ouvrable ni pilotable depuis le menu ; le fichier posé est rangé à l'écart, jamais effacé sans preuve, et la
  personne est prévenue en mots simples). Une table seulement absente (cachée à ce profil, plus servie) n'est pas
  bloquée. Il faut que Firehouse le DISE pour la clé posée (besoin 83). Petit lot après l'essai de la 0.261.0.
  **Étape 2 — décisions de Seb (12/12, après les trois experts) ; lot 0.261.0** :
  (1) une `valeur` : A la FIGE à son niveau actuel ou la libère, ET ◀ ▶ change le nombre (±1, LB/RB ±100) avant de
  figer → 3e commande fermée du canal `valeur <id> <nombre>`, nombres seulement (type lu dans Cheat Engine) ; (2) hors
  ligne : les noms français notés PAR PROFIL (dossier du profil, jamais dans le manifeste commun du jeu), rattachés à
  (cle, revision, sha256) du fichier posé ; jamais les textes d'une révision sur une autre (sinon noms de Cheat Engine,
  avec une ligne qui le dit) ; (3) une entrée sous un parent coupé : Frogtend allume le parent puis l'entrée et le dit
  en une ligne ; (4) table pas encore ouverte : bouton « 🧰 Ouvrir la table » DANS le menu en jeu, mêmes questions
  qu'au bureau (script, risque, parties à l'abri).
  Choix techniques (experts) : canal nommé ouvert par l'autorun SEULEMENT quand le fichier de lancement est valide
  (nom et secret aléatoires passés par ce fichier, effacé à la lecture ; un seul client ; secret faux = canal fermé ;
  commandes fermées `liste`/`activer`/`valeur`, aucun Lua reçu exécuté ; `pcall` partout ; `thread.synchronize`) ;
  côté Rust : PID du serveur vérifié dans le job de Cheat Engine, délai borné, `liste` rend le PID ouvert + IDs +
  descriptions + parents (contrôle contre les `entrees` servies) ; accusé du canal = vrai « branché ». Dépendance :
  fonction `Win32_System_Pipes` du paquet `windows` déjà utilisé (rien d'installé sur le PC). Essais : faux serveur
  dans les tests ; avec Seb seulement, la vraie Cheat Engine (createPipe jamais essayé), d'abord sur un jeu sans
  enjeu.
  ✅ Codé en 0.261.0 (bouton nommé « 🧰 Triches Cheat Engine », et « 🧰 Ouvrir les triches de ce jeu » au lieu de
  « Ouvrir la table », plus clair pour un novice) — essai avec Seb à faire.
  **Relevé de l'essai (Seb 12/12)** : deux lignes « 🧰 Cheat Engine » et « 🧰 Triches Cheat Engine » dans le menu =
  doublon → n'en garder qu'UNE (« 🧰 Cheat Engine ») qui ouvre l'écran des triches ; sans triches posées, cet écran
  propose « Ouvrir Cheat Engine seul ». À faire juste après l'essai.
  Autres relevés (12/12, KCD) à corriger dans le même petit lot : (a) une valeur illisible (« ?? », pointeur pas
  résolu) : ne pas montrer « ◀ ?? ▶ » ni proposer de la figer ; dire « Valeur pas encore lisible : joue un peu puis
  reviens » et ne pas parler de « version du jeu » ; si le parent a ÉCHOUÉ, l'enfant le dit (« « X » n'a pas pu
  s'allumer ») ; (b) le toast d'échec s'affiche EN DOUBLE ; (c) les flèches cliquables ◀ ▶ posées hors du bouton,
  de chaque côté de la ligne : à mettre dans la ligne, discrètes ; (d) un premier affichage en anglais pendant
  « Recherche des noms français… » : la relecture automatique doit basculer en français sans rouvrir l'écran
  (vérifier) ; (e) Cheat Engine refuse une entrée en silence (« quick unlock ») : Frogtend le dit bien, garder.
  **Seb (12/12)** : « la table n'est pas bonne, et ce qui ne fonctionne pas n'est pas bien remonté à Frogtend et à
  l'UI ». → (f) Frogtend doit DIRE clairement quand la table ne colle pas au jeu : une entrée refusée par Cheat Engine
  (script qui ne s'allume pas) et une valeur qui reste illisible après l'allumage de son parent sont comptées ; au-delà
  de quelques échecs, une ligne en tête de l'écran : « Ces triches semblent faites pour une autre version du jeu :
  beaucoup ne marchent pas. » ; (g) le REMONTER à Firehouse : les retours 1.68 § 5 ne connaissent que
  `lancement_ok` / `lancement_plante` — une table qui s'ouvre mais dont les entrées échouent serait comptée « ok » pour
  cette version_exe (faux) → besoin 84. Les retours ne sont pas encore codés chez Frogtend : les coder avec le 84.
  ✅ (a) à (f) faits en 0.261.1 (compteurs par partie et par table ; une valeur illisible ne compte qu'après 60 s ;
  cause du toast en double non prouvée — anti-doublon et anti-rebond posés).
  Relevés de l'essai 0.261.1 (13/12, petit correctif à faire) : (h) la ligne d'en-tête « Valeur pas encore lisible »
  reste au singulier et sans dire LAQUELLE : posée juste au-dessus d'une ligne figée et lisible, elle prête à confusion
  → dire « 2 valeurs en gris pas encore lisibles » ; (i) l'aide du bas parle de « Changer un nombre » dès l'écran
  « Ouvrir les triches de ce jeu », où aucune triche n'est affichée → l'aide doit suivre l'écran.
  ✅ (h) (i) faits en 0.261.2, avec le défaut trouvé sur Batman AK (13/12) : ◀ ▶ écrivait 0 (écriture par `NumericalValue`, désormais par `Value` + relecture, remise relue, refigée seulement si juste — décision prise pour Seb : sinon laissée LIBRE ; `err bornes`) et la croix ◀ ▶ morte sans premier plan (prise sur `onfocus`).
  Relevé de l'essai 0.261.2 (13/12) : (j) au bureau, l'aide du bas ne nomme que « Page préc. / Page suiv. » même quand on joue à la manette (le menu en jeu est ouvert à la manette) : dire « LB / RB ou Page préc. / Page suiv. » (ou suivre la dernière source utilisée). ✅ corrigé le 13/12 (dans la prochaine version) : « LB / RB ou Page préc. / Page suiv. ».
- **✅ Lot « tables Cheat Engine » choisi par Seb (07/12)** : poser la table avec le jeu, l'ouvrir en un clic dans
  Cheat Engine branché sur le jeu, et au canapé cocher ses entrées à la manette depuis le menu en jeu (pipe Lua :
  `createPipe`, `MemoryRecord.Active` — faisable d'après celua.txt 7.7, NON essayé). État : le contrat 13 n'a que des
  liens et Firehouse sert `cheat_engine: []` partout → **besoin 77** envoyé (07/12). Étapes : (1) **Cheat Engine sûr**
  sans attendre Firehouse : abri des parties avant de le brancher, table acceptée seulement depuis le dossier où
  Frogtend la pose, premier plan rendu au jeu, fermeture avec le jeu par handle, fichier de lancement qui expire,
  élévation (740) dite ; (2) tables servies (après la réponse de Firehouse au besoin 77) : poser / ouvrir ; (3) menu
  en jeu à la manette. À dire à Seb avant tout essai : pilote noyau DBK dans Cheat Engine, scripts Lua d'une table.
  **✅ Seb (07/12, formulaire Firehouse)** : ORDRE = besoin 76 (SKSE64) et avenant `anti_triche` d'abord, PUIS les
  tables ; un COMPTE FearLess pour Firehouse (coffre, création validée par Seb), les tables viendront par Firehouse.
  Projet de contrat 77 à recevoir (penchant de Firehouse : `/jeu/{id}/triche` par media_id). Cheat Engine servi :
  7.7.0.10621 (`CheatEngine-7.7-frogtend.zip`, 41 773 161 o) ; il CONTIENT `dbk64.cepack`/`dbk32.cepack` (paquets, pas
  de .sys installé) ; DBK chargé seulement si les options noyau/DBVM sont activées (non vérifié sur le paquet : à
  regarder dans les réglages de CE au premier lancement avec Seb).
  **✅ Seb (07/12) pour l'étape 1** : abri des parties copiées PENDANT la partie juste avant le branchement (seulement
  si la partie est la seule occupation du jeu et que rien n'a été écrit depuis 60 s) ; jeu remis au premier plan
  PARTOUT, comme le trainer (au bureau : Alt+Tab pour voir Cheat Engine). Relevé du 07/12 : les exe de Cheat Engine 7.7
  (Program Files) sont `asInvoker` (le 7.5 de LaunchBox était `requireAdministrator`) → aucune élévation touchée.
- **Décisions de Seb du 07/12 (formulaire Firehouse)** : OUI à SKSE64 comme outil du registre 1.63 (installé d'office
  après accord, besoin 76) ; OUI à un avenant `anti_triche` dans le savoir de tous les jeux (Cyberpunk 2077 = « aucun »,
  plus de question « Risque de bannissement » sur chaque mod). Projet d'avenant attendu de Firehouse ; aucune déduction
  d'un champ absent d'ici là.
- **Contrat 1.66 côté Frogtend (0.254.0, 07/12)** : jeux Epic reconnus par `epic_app` (+ namespace, item, titre) ;
  `?boutique=` envoyé au savoir et aux plans (mod, pack) pour toute boutique de la liste fermée, jamais aux trainers ;
  réponse d'une autre boutique refusée, réponse SANS boutique acceptée seulement pour steam/gog (défaut d'avant 1.66),
  sinon « Firehouse trop ancien ». POST /nexus/correspondances seulement au choix d'un candidat « moyenne » d'un jeu
  Epic, une fois, échec dit sans défaire le choix. `parties` du savoir ajouté à TOUS les abris automatiques du jeu pour
  le profil (choix validé : plus protecteur), chemin revérifié à chaque relecture. Le motif brut de Firehouse ne va
  jamais à l'écran (phrase à nous). SKSE64 : Frogtend ne sait pas l'installer → avertissement clair, besoin 76
  (outil du registre 1.63). Revues contrat / lancement / UI : 0 bloquant, tous les importants corrigés.
- **Mods dans les jeux EPIC LIVRÉS en 0.252.0 (06/12)** (Seb, Skyrim SE Epic : « je ne vois rien concernant mod ni
  pack ») : Epic devient la 3e boutique acceptée (Steam B3, GOG M1). Prêt à écrire = manifeste Epic au même dossier,
  ni `bIsIncompleteInstall` ni `bNeedsValidation`, aucune fiche `Pending` pour cet AppName, jeu fermé ; version
  `AppVersionString` notée au manifeste du mod et revérifiée juste avant chaque écriture. Choix : le lanceur Epic N'A
  PAS à être fermé (les jeux Epic se lancent par lui ; public novice). Le savoir de Firehouse ne distingue pas la
  boutique (plugins.txt de Skyrim Epic dans `Skyrim Special Edition EPIC`, relevé réel) → besoin 74, reçu par
  Firehouse (projet 1.66) ; rien d'inventé côté client. Revue de l'expert : 0 bloquant, 3 importants corrigés
  (revérification APRÈS la question « où poser », aussi pour Steam/GOG ; reprise d'un outil abandonné seulement si le
  jeu est prêt ; fiche Pending comptée seulement pour ce dossier, message avec une issue) + 4 mineurs.
- **Progression Steam corrigée en 0.251.1 (06/12)** (Seb : « on reste à 0 % alors que Steam indique 11 % ») : Steam
  n'écrit PAS `BytesDownloaded` dans l'acf pendant le téléchargement (relevé réel LEGO Star Wars, 39 Go) et préalloue
  tout. Estimation = morceaux reçus (`steamapps\downloading\state_<appid>_<dépôt>.patch`, en-tête MO42 + 24 o par
  morceau, format NON documenté) / total des morceaux (`logs\content_log.txt`, « Downloading N chunks for depot D »
  après le dernier « AppID X update started » ; dépôts annoncés un par un). Format inconnu → « Steam télécharge… »
  sans pourcentage, jamais « à l'arrêt » tant qu'un .patch bouge. Vérifié sur le vrai téléchargement (compte régulier
  jusqu'au total) ; pas encore vu dans l'application.
- **Bibliothèque PC LIVRÉE en 0.251.0 (05/12) — contrat 1.65** : envoi silencieux à la fin de chaque relecture complète
  des boutiques (et à l'ouverture d'un profil sans import automatique) ; empreinte, ≤ 1 tentative/h ; boutique
  illisible → rien ne part ; une chute (source à 0, possédés disparus, liste vide) doit se confirmer 10 min plus tard ;
  versions gardées par jeu ; 401 bloqué par (profil, empreinte du jeton). Revue contrat : 1 bloquant (liste partielle
  en remplacement complet) corrigé. Pas encore de vrai envoi vérifié.
- **Suivi des installations Epic/Steam LIVRÉ en 0.250.0 (05/12)** (Seb : « avoir le suivi de l'installation dans
  Frogtend » ; « le plus directement possible ») : Epic = fiche `Manifests\Pending\<x>.item` + taille du dossier /
  InstallSize (estimation, ≤ 99 %), fin = la fiche passe dans `Manifests\` sous le même nom (relevé réel Skyrim SE,
  05/12) ; Steam = BytesDownloaded/BytesToDownload de l'appmanifest, fin = StateFlags 4 + dossier présent. Lancement :
  déjà le plus direct par voie officielle (Epic `apps/<ns>%3A<item>%3A<app>?action=install`, Steam
  `steam://install/<appid>` : un clic de confirmation dans le lanceur) ; aller plus loin (SteamCMD avec identifiants,
  fichiers internes de Steam) déconseillé à Seb le 05/12. Rythme réel des compteurs Steam : à voir au premier essai.
- **Décision de Seb (05/12) — la bibliothèque PC remonte à Firehouse, AUTOMATIQUEMENT et sans question** : « Firehouse
  peut avoir accès à la liste des jeux de tous les users qui utilisent Frogtend, puisque c'est ainsi qu'il peut aider au
  modding ; chaque jeu ajouté par un user part automatiquement en analyse silencieuse à Firehouse pour qu'il puisse
  préparer ce qu'il faut. » Donc PAS d'accord par personne (exception voulue à la règle « accord de l'utilisateur ») :
  jeux possédés ET installés, toutes boutiques, avec version_exe quand l'exe est connu. Jamais : dossiers, temps de
  jeu, noms de comptes. Usage Firehouse : liste FLiNG « à récupérer », veille des trainers, préparer les Mods PC.
  Forme proposée à Firehouse le 05/12 (PUT /pc/bibliotheque, remplacement complet par jeton + PC) : besoin 73, à coder
  seulement sur la forme SERVIE.
  **Précisé par Seb (05/12)** : les jeux POSSÉDÉS Epic et Ubisoft partent « dans tous les cas », même si le profil
  n'a pas accepté les possédés : cet accord ne règle plus que l'AFFICHAGE dans la ludothèque.
- **M5a LIVRÉ en 0.249.0 (05/12) — trainers (1.63 lot 4a)** : section Trainer, accord unique, lancement après la fenêtre
  du jeu (runas avec handle pour un admin, refusé au canapé), une seule fenêtre avant de jouer (avec / sans trainer),
  « aucune sauvegarde » retenu par jeu, fermeture avec le jeu et à la sortie de Frogtend, retours lancement_ok/plante
  sur la vie du trainer (> 120 s et vivant à la fin / mort avant 60 s), page OSD. Revues : 1 bloquant (trainer resté
  ouvert en fin de partie) corrigé, importants corrigés. Essai réel indispensable (UAC, TerminateProcess sur élevé).
- **M4a LIVRÉ en 0.248.0 (04/12) — packs 1.64** : liste par profil, garder ma sélection (choix FOMOD notés au
  manifeste), installer d'un seul accord (copie et mises à jour d'outils dans l'accord, éléments sautés avec leur vraie
  raison dans le bilan), archives téléchargées avant d'occuper le jeu, une occupation et un abri pour tout le pack
  (abandon après 1 h sans geste), copier/renommer/partager/supprimer. Revues contrat, lancement, interface : 0
  bloquant, importants corrigés. Ensuite : trainers (lot 4a du 1.63) dès que Seb a déposé de vrais trainers FLiNG.
- **Décisions de Seb (04/12) sur les TRAINERS (lot 4a du 1.63)** : (1) un trainer administrateur est proposé, Frogtend
  demande avant chaque lancement (puis UAC) ; (2) un admin peut poser une exception anti-triche « hors ligne
  seulement » pour un jeu jouable hors ligne ; (3) avant une partie avec trainer, si AUCUNE sauvegarde n'est trouvée à
  mettre à l'abri : DEMANDER (« Lancer quand même avec le trainer ? »), et RETENIR la réponse PAR JEU (Seb 05/12 ;
  modifiable dans les réglages du jeu ; un abri impossible n'est jamais retenu). Trainer admin refusé au canapé (UAC).
- **M3c LIVRÉ en 0.247.0 (04/12) — lots 3/3b du 1.63 (ReShade)** : installation_selon (api du savoir), jeu 64 bits lu dans
  l'en-tête PE, ini_cle avec section et utf-8-bom (format réel de ReShade.ini), paquets reshade_fx_* et `requiert`, un
  seul PresetPath par jeu (refusé dès le plan), un seul oui (outils_attendus toléré), retrait groupé, réglages de la
  personne respectés à la mise à jour. Revues contrat, lancement, interface : 0 bloquant, importants corrigés.
  Prochain : 1.64 PACKS (accord du 04/12, exemples réels attendus).
- **M3b LIVRÉ en 0.246.0 (04/12) — lot 2 du 1.63** : dossier des outils réglé (bureau et canapé, figé tant qu'un outil
  y est), Fluffy de portée pc (Data/ : seuls ses fichiers ; config.cfg, GameInfo.bin, Games/ jamais), deposer_archive
  (intacte, nom d'origine, jamais d'écrasement), gestionnaire fluffy (voie vérifiée avant l'accord), gestes à la main,
  retrait sur oui explicite, installed.ini en simple indice, Fluffy fermé exigé, registre abîmé écartable. Revues
  contrat, lancement, interface : 0 bloquant, importants corrigés. Nom court « RE4R » à confirmer en vrai.
- **Décision de Seb (04/12)** : la lecture de Compatibility.ini sur GitHub par l'installateur de ReShade est TOLÉRÉE (comme OpenKH) ; sans objet tant que ReShade est servi « sans exécution » (version retenue avec Firehouse).
- **M3a LIVRÉ en 0.245.0 (04/12) — lot 1 du 1.63** : registre des outils (ETag/304, par profil), fichier d'outil (202,
  206 + X-Complet, 404, 409), installer_outil portée « jeu » (REFramework), ini_cle (Loose File Loader : valeur
  d'avant, retrait seulement si inchangée, jamais le fichier entier), DLL proxy jamais écrasée, outil = fichiers
  ajoutés seulement, dépendances outil ↔ mods, mise à jour d'outil gardée sur le disque, un seul oui, onglet Outils,
  retours de pose (pose/retrait/outil ; lancement_ok/plante PAS encore). Revues contrat, lancement, interface : 0
  bloquant, importants corrigés. Portée « pc » (Fluffy) au lot 2.
- **M2d LIVRÉ en 0.244.0 (04/12)** : demandes (POST/GET, suivi ≤ 1/min par profil, reprise au redémarrage, page
  ouverte seulement), avertissement_pose, prérequis bloqué par cause, pose_automatique:false (garde dans les 5
  commandes), savoir `verifie`, besoin 72 (`jeu` envoyé, jamais d'écrasement en silence). Revues contrat, lancement,
  interface : 0 bloquant, importants corrigés. Description d'origine :
- **M2d (partie G1 du chantier)** : afficher `avertissement_pose` du savoir tel quel avant la pose et sur
  la fiche du jeu (servi en 4.42.3 ; 0.243.0 l'ignore sans erreur) ; « demander les mods d'un jeu » (POST/GET
  /nexus/demandes, exemples réels complets reçus le 04/12 : en préparation, prêt, échec ; `pose_automatique: false` →
  montrer `pose_motif`) ; prérequis refusé (outil comme Fluffy) → « à installer à la main », rien posé.
- **M2c (04/12) — consommer 1.62 sur ses exemples réels** (Firehouse 4.41.3 ; Seb a confirmé la base
  `appdata_local`, SEULEMENT pour le fichier d'activation). Experts consultés (contrat, lancement, interface).
  Partie CŒUR confiée à un agent : types serde sur les 11 exemples, routes savoir / mods?liste=tous / fiche / plan
  (400 choix_invalide et 409 plan_change lus), base appdata_local (jamais destination), plusieurs activations, racine =
  racine du savoir OU base, `ne_jamais_ecraser`, `activation.extensions` + valeur liée à un fichier posé, plugins.txt
  (ligne désactivée par la personne jamais réécrite), ids Nexus et `sauvegardes` au manifeste, retrait tout ou rien
  (lecture seule vérifiée avant), `occuper_si_libre` atomique (jeu ↔ mod). Refus prudent « pas encore géré » :
  `installer_prerequis`, `argument_lancement`, états de plan sans exemple. Questions envoyées à Firehouse (04/12) :
  version du jeu PC à envoyer (Frogtend n'en lit AUCUNE aujourd'hui ; liste=tous en exige une), vignettes (image
  Nexus en direct = hors contrat), corps du 409, exemple d'installer_prerequis, règle extensions/valeur, quota.
  Ensuite : interface (sélecteur « Mes mods | Tous les mods », ListeMods paginée par le serveur, fiche FR, fenêtre
  maison de choix d'options pour les installeurs, même chose au canapé), abri des parties avant pose ET retrait
  (`abriter_tout_avant_mod`), texte `sauvegardes` montré à l'accord. La demande (POST /nexus/demandes) attend son
  exemple réel.
- **M3 (savoir de Firehouse, besoin 61 B)** : compatibilité par version du jeu affichée (« compatibilité inconnue » jamais « compatible »).


### Prochains lots (décisions de Seb, 02/10)

**✅ Ordre (Seb, 25/11)** : M1 validé → **C4c-1** (lancer les jeux GOG SANS Galaxy : tâche « game » du goggame-<id>.info ; à défaut, la tâche principale FileTask du dossier, comme Heroic et Playnite, pour les jeux Unreal à petit programme de démarrage — décision de Seb 25/11 ; Galaxy en tout dernier secours) → **C4c-2** (installer les jeux GOG sans Galaxy) → **C4c-3** (fenêtre d'attente pendant la lecture d'un compte GOG) → **M2**. Avis de l'expert lancement (25/11) : suivi de partie, abri, session Firehouse marchent déjà en direct ; à vérifier en vrai : le service GalaxyCommunication réveillé par le jeu (rouvrirait le verrou des mods) ; REDmod/-modded renvoyé à M2.

**C4c-1 codé le 25/11 (0.228.0)** : `boutiques_pc::tache_jeu_gog` (goggame-<id>.info plafonné à 1 Mo ; tâche « game »
64 bits puis 32 bits, langue du jeu, principale préférée ; à défaut la principale FileTask, langue d'abord ; chemins
sûrs, jonctions refusées, arguments en chaîne seulement), `partie::plan_gog` (direct → Galaxy → registre → refus, jamais
Galaxy après un échec direct), pid suivi directement, `Suivi::nouveau` prend l'heure notée d'une racine fermée, 740 →
message vers Galaxy (aucune élévation), secours Galaxy dit AVANT l'attente (bureau / canapé), contrepartie honnête sur
la fiche (`gog_lancement_direct`). Revue de l'expert lancement : 0 bloquant, 5 importants corrigés. Incident : un test
du codeur a ouvert 2 fenêtres d'erreur Windows chez Seb (`cmd /C start` mal formé) — test réécrit sans processus ;
leçon : jamais de `start`, ShellExecute ni explorer dans un test.
**✅ C4c-1 VALIDÉ par Seb le 26/11** (étapes 1–4 : Cyberpunk lancé par sa tâche game, 175 s, 203 fichiers à l'abri et envoyés ; HZD lancé directement, 86 s, 5 fichiers à l'abri ; aucun processus ni service Galaxy ; étape 5 Taodbox à la prochaine séance canapé). Remarque de Seb : le menu de ReShade s'affiche au lancement de HZD (ReShade posé à la main dans le dossier du jeu) — à recenser dans l'inventaire du « grand ménage » (outils gérés par Firehouse).
**✅ Lot « Serveurs Firehouse » (Seb, 26/11, relayé par Firehouse ; ordre choisi par Seb : APRÈS MK8 (1.55) et C4c-2, avant M2 ; et « avant le transmedia »)** : « nos serveurs directement intégrés dans Frogtend, une partie Serveurs Firehouse, un peu la même interface que le cockpit, par user les mêmes choses (arrêt, démarrage, demande de démarrage, et pour un user simple juste installer / lancer le jeu) ». Serveurs : Minecraft (Hikari, Fabric) et Palworld. Droits (Seb, 17/11, ceux du cockpit, jamais plus) : TOUS voient serveurs, état, NOMBRE de joueurs (noms = admin) et DEMANDENT un démarrage ; avancé/admin valident ou refusent (et démarrent aussitôt s'ils demandent) ; seuls les admins démarrent/arrêtent/redémarrent et règlent. Partage proposé par Firehouse : Firehouse = contrat 1.56 sous /api/jeux/v1/serveurs (liste + droits du jeton, demander/valider/refuser/annuler, piloter, « recette » client par serveur) ; session Minecraft = contenu du pack client ; Frogtend = la partie Serveurs (cartes, boutons selon droits, suivi des demandes, Installer/Lancer selon la recette).
**Précisions de Firehouse (26/11, avant le contrat 1.56)** : recette = `actions` en liste FERMÉE (installer_jeu, poser_fichiers à destination relative, lanceur, lancer, executer_installeur en dernier recours), avec `revision` (empreinte du contenu servi) et `adresses` {maison, exterieur} (aujourd'hui les mêmes noms, résolus vers Louis par le DNS local). Minecraft, 1er pas = [executer_installeur, lancer] : Hikari-Setup.exe (sha256 cd9d346d…2428, 30 334 034 o, version 20261124-1737, admin: false, /VERYSILENT /SUPPRESSMSGBOXES /NORESTART à confirmer à l'essai, signature: null) pose Prism Launcher 11.1.1 portable + instance Hikari (MC 26.3, Fabric 0.20.1) dans %LOCALAPPDATA%\HikariNoSekai ; le pack se met à jour par Prism à chaque lancement (adresse du pack jamais servie) ; lancer = prismlauncher.exe --launch Hikari --server <adresse> ; 1er lancement : connexion Microsoft et Java par Prism. Palworld = [installer_jeu (boutique), lancer + adresse:port]. Mineurs : mêmes cartes, sans noms des joueurs, sans piloter. **Question à poser à Seb au début du lot** : Prism s'installe dans %LOCALAPPDATA%\HikariNoSekai, hors des dossiers de Frogtend (règle « pas de pieuvre ») — accepté tel quel, ou dossier réglé par Frogtend (si l'installeur accepte /DIR=) ? **✅ Réponse de Seb (26/11)** : « si possible on garde tout dans Frogtend, sinon on garde LOCALAPPDATA » → demander à Firehouse/Minecraft si Hikari-Setup.exe accepte /DIR= (et si Prism portable reste juste ailleurs) ; sinon %LOCALAPPDATA%\HikariNoSekai.
**✅ Seb (26/11) — installations Hikari DÉJÀ PRÉSENTES (chez ses nièces, par exemple)** : Frogtend doit les DÉTECTER (dossier enregistré par l'installeur Inno, prismlauncher.exe, instance « Hikari ») et, si possible, les DÉPLACER dans le dossier de Frogtend, sans rien casser (monde, captures, réglages, connexion Microsoft de Prism, Java) et de façon TRANSPARENTE pour les utilisateurs : mettre à jour aussi le RACCOURCI DU BUREAU (et du menu Démarrer) et l'enregistrement de l'installeur (désinstallation Windows). Aucun déplacement sans l'accord de la personne, avec taille et preuve ; sinon, laisser en place et lancer depuis là. À étudier au début du lot Serveurs (Prism portable déplaçable ? chemins absolus dans prismlauncher.cfg / instance ?).
**✅ Seb (29/11) — accord du DÉPLACEMENT d'une installation Hikari existante** : c'est la PERSONNE QUI UTILISE CE PC
qui décide (règle « accord de l'utilisateur »), pas Seb en plus (le contrat 1.56 écrivait « son accord ET celui de
Seb » : tranché par Seb, à signaler à Firehouse).
**✅ Seb (29/11) — DOSSIER de Minecraft Hikari** : un EMPLACEMENT DES JEUX PC « Windows » (choisi par la place libre,
comme GOG), sous `serveurs\minecraft-hikari` ; le chemin choisi est NOTÉ (avec version et sha256 installés), jamais
redeviné. Pas de nouveau réglage.
**Découpage du lot Serveurs (avis des experts contrat, installation, interface, 29/11 ; présenté à Seb)** : SV1 Voir
(onglet « 🕹 Serveurs » après Catalogue Firehouse + entrée « 🕹 Serveurs » dans la rangée des consoles de Taodbox ;
cartes : statut en mots simples, joueurs, caractéristiques repliées, mot de passe masqué/afficher/copier ; relevé 60 s
écran visible, 20 s pendant un démarrage, plafond 5 min ; cache PAR PROFIL sans noms ni demandeur ni mot de passe ;
hors ligne : dernier état vu, boutons désactivés) → SV2 Demander/valider/refuser/annuler (bureau + manette) → SV3
Piloter (admin, confirmation) → SV4 Palworld (Steam installer/lancer, adresse en grand + copier) → SV5 Hikari existant
détecté (HKCU {6F1B…}_is1) et lancé en place (repli si_risque ; essai sur l'installation d'essai de Venkman, lecture
seule) → SV6 Minecraft neuf (téléchargement vérifié sha256+taille, Inno NON ÉLEVÉ pour admin:false — l'exécuteur GOG
élève toujours, à doubler —, arguments en liste blanche, /DIR et /LOG posés par Frogtend, preuve journal + exe +
InstallLocation, session sans jeu suivie depuis prismlauncher) → SV7 Déplacement (abri vérifié de a_garder,
accounts.json = secret, désinstallation prouvée par l'état, réinstallation, restauration, retour arrière vers l'ancien
dossier si échec, abri jamais effacé seul). Pas de « Déplacer » au canapé (pare-feu à la souris). Réponses de Firehouse
au besoin 63 : CONTRAT § 1.56 (complément du 29/11).
**SV1 codé le 29/11 (0.233.0)** : serveurs.rs (lecture tolérante, statut fermé + inconnu, caractéristiques ordonnées,
dates avec ou sans fuseau, adresse extérieure, cache par profil SANS noms/demandeur/mot de passe mais avec
`a_mot_de_passe`, image par le protocole `serveur` : forme EXACTE /api/jeux/v1/serveurs/{cle}/image de CE serveur,
plafond 5 Mo, image/* exigé) ; onglet 🕹 Serveurs + entrée Taodbox (B revient) ; relevé 60 s / 20 s / 5 min. Tests sur
le JSON BRUT RÉEL de Firehouse 4.16.0 (src-tauri/src/serveurs_exemple_reel.json). Relu par les experts contrat et
interface (1 bloquant : B au canapé ; importants corrigés : image non bornée, état ancien en vert, copie du mot de
passe masqué, carte inatteignable à la manette). Reste : `jeu` servi en clé (« minecraft ») montré avec majuscule ;
nom lisible demandé à Firehouse → servi en 4.16.1 (`jeu_nom`) : à lire dans SV2 (repli : clé avec majuscule).
**✅ SV1 VALIDÉ par Seb le 29/11** (0.233.0 étapes 1–4 ; étape 5, Taodbox, à la prochaine séance canapé).
**SV2 — avis des experts contrat et interface (29/11), avant codage** : POST par `Client::envoyer_json` (aucun réessai ;
panne réseau sur un POST = résultat INCONNU → « je relis la liste », jamais renvoyé) ; erreurs propres à ces routes (404
= « ce serveur ou cette demande n'existe plus », 429 réécrit, 200 `ok:false` = refus) ; la commande reçoit le PROFIL de
l'écran et refuse s'il n'est plus actif ; clé par `cle_sure`, id = entier > 0 pris dans la dernière liste de CE profil
avec le droit lu dans la donnée ; état LOCAL par carte après un geste (jamais sur disque) jusqu'à confirmation par la
liste (cache Firehouse 20 s), relevé rapide forcé ; journal : clé, id, résultat — jamais demandeur ni motif ; motif
servi montré en texte, borné à l'écran ; `jeu_nom` lu par le cœur avec `#[serde(default)]` (ancien cache lisible) ;
focus remis à la main après un geste (bouton qui disparaît → la manette repartirait en haut). Besoin 64 envoyé à
Firehouse (réponses brutes des POST, cache après POST, qui annule, longueur et retour du motif).
**Choix par défaut pris pour SV2 (29/11, à corriger par Seb s'il le veut)** : libellés « ▶ Demander à l'allumer »
(peut demander) / « ▶ Allumer le serveur » (peut valider : Firehouse allume aussitôt) / « Annuler ma demande » /
« ✅ Accepter et allumer » / « ✖ Refuser » ; pas de fenêtre de confirmation pour demander, annuler, accepter ; refuser
ouvre une fenêtre avec un mot facultatif (« il sera montré à la personne qui a demandé ») ; au CANAPÉ, pas de clavier
virtuel : le motif se choisit dans une courte liste toute faite (ou « sans motif ») ; HORS LIGNE ou état ancien : les
actions sont CACHÉES (un bouton désactivé est invisible à la manette) avec la ligne « possible quand Firehouse répond »
(le découpage disait « boutons désactivés »).
**SV2 codé le 29/11 (0.234.0)** sur les formes BRUTES du besoin 64 (serveurs_demandes_exemple_reel.json) et
`derniere_demande` (4.17.0, motif jamais sur disque ni au journal) : POST sans réessai, « résultat inconnu » honnête
(réseau, 5xx, version reçue après l'envoi), profil vérifié avant et après, droits lus dans la dernière liste EN MÉMOIRE
de ce profil (fichier en repli), carte en envoi jusqu'à la relecture (15 s au plus), focus rendu après un geste,
« Ne pas refuser » en premier au canapé, `demander()` accepte `longueurMax`. Relu par les experts contrat et interface
(0 bloquant ; 4 importants corrigés : liste en cache non à jour, version après envoi, double envoi avant relecture,
double A = refus). Limite connue : en mode simulé, la demande reste affichée après « Annuler » (réponse figée).
**✅ SV2 accepté par Seb le 29/11** (étape 1 : admin « Allumer le serveur » → Il démarre… ; étapes 2–4 sans
deuxième compte : gardées pour plus tard, « le POC est bon » ; étape 5 au canapé). Suite : SV3 Piloter (admin).
**SV3 codé le 29/11 (0.235.0)** sur les formes BRUTES du besoin 65 (serveurs_pilotage_exemple_reel.json) : arreter et
redemarrer seulement (« Allumer » reste `demander` d'un valideur) ; canal à part `poster_long` (délai par requête 420 s :
pire cas 120 + 180 + 90 s ; proxy public 3600 s ; `brute` inchangé à 90 s) ; contrôle droits.piloter + statut
en_ligne|demarre avant envoi (arrêter un serveur arrêté répond 200) ; verrou par serveur dans le cœur ET dans
l'interface (état de module qui survit à la vue, montré à tous les profils) ; confirmation `danger` (Annuler d'office) ;
« non envoyé » (connexion impossible) distinct de « résultat inconnu » ; journal sans detail (texte ssh). Relu par les
experts contrat et interface (0 bloquant ; importants corrigés : refus muet d'un 2e profil, aria-live trop large).
**✅ SV3 accepté par Seb le 30/11** (étapes 1 à 3 au bureau : éteindre, rallumer puis redémarrer, arrêt suivi en
changeant d'onglet ; étape 4 au canapé plus tard). Trouvé pendant l'essai : « Éteint depuis 9 h » juste après un arrêt
= défaut de Firehouse (besoin 66, correction annoncée en 4.20.2), rien à changer côté Frogtend. Suite : SV4 Palworld.
**SV4 — avis des experts (30/11, avant de coder)** : recette `/serveurs/{cle}/client` déjà relevée BRUTE
(serveurs_exemple_reel.json, clés palworld et minecraft-hikari ; `steam_appid` et `boutiques.steam` sont des CHAÎNES) ;
lecture à écrire (`Source::recette_serveur`, URL construite depuis `cle_sure` et comparée à celle servie, tout ou rien :
action ou boutique inconnue = recette refusée ; `{adresse}` = adresses.exterieur ; cache PAR PROFIL sans mot de passe ;
relue quand `recette.revision` change). Lancer par le chemin NORMAL d'un jeu Steam (`relire_pc(["steam"])` puis
`jeu_jouer(id_boutique("steam", appid))`) : suivi, session Firehouse sans media_id, menu en jeu, temps de jeu ; jamais un
simple `steamOuvrir`. Nouvel état Steam d'une app (`etat_app_steam` : steam absent, pas installé, téléchargement, mise à
jour, prêt, déjà ouvert). Pas de connexion directe connue pour Palworld (`a_la_main`) : lancer puis guider. Interface :
bloc « 🎮 Pour jouer » à part (un seul bouton principal sur la carte), fenêtre « Comment rejoindre » AVANT le lancement
(au canapé, le jeu cache la carte), jamais `disabled`, Jouer seulement si le serveur est `en_ligne`, appid jamais en dur
(lu dans la recette). Pas de « figer » conseillé pour une partie en ligne (non vérifié). Risque : délai de 180 s avant
que le jeu apparaisse (premier lancement Steam). Idée à part (IDEES) : Frogtend tape l'adresse dans le jeu.
**✅ Seb (30/11) — SV4** : (1) la fenêtre « Comment rejoindre » (ouverte par « ▶ Jouer ») montre le mot de passe EN
CLAIR, au bureau comme au canapé ; sur la carte il reste masqué par défaut. (2) Steam absent : la carte EXPLIQUE
seulement (« Il faut Steam pour jouer à Palworld »), rien ne se télécharge ; installer Steam par Frogtend → IDEES.
**✅ Seb (30/11) — SV4, import Steam** : au premier « Jouer », Frogtend range la SEULE carte du jeu du serveur
(`ranger_un_jeu_steam`), même import automatique de Steam décoché ; jamais les autres jeux Steam.
**SV4 codé le 30/11 (0.236.0)** : recette lue tout ou rien (serveurs.rs, `Source::recette_serveur`, URL construite et
comparée, cache PAR PROFIL `serveurs-recettes.json` relu quand la révision ou `LECTEUR_RECETTE` change, refus stables
non redemandés) ; `etat_app_steam` ; commandes serveur_etat_jeu / serveur_installer_jeu / serveur_preparer_partie ;
bloc « 🎮 Pour jouer » (un seul principal sur la carte ; Jouer aussi pendant `demarre`, jamais principal ; jamais sur
un serveur éteint) ; fenêtre maison `rejoindre` (mot de passe en clair, Copier l'adresse au bureau) ; lancement par le
chemin normal `jouer(id)` ; la carte Steam est toujours re-rangée avant de jouer (installation et dossier à jour).
Relu par les experts contrat, interface, lancement (0 bloquant). Limites connues : attente de 180 s de
`lancer_par_la_boutique` (une longue mise à jour Steam → partie non suivie ; lot lancement) ; mise à jour en pause
affichée « Steam installe… » ; carte rangée seule jamais réécrite si elle existait (« pas installé » possible dans la
ludothèque) ni réunie à une copie GOG/Xbox jusqu'à la prochaine relecture ; besoin 67 (revision_textes).
**Essai SV4 avec Seb (30/11)** : installation par Steam ✅, fenêtre Comment rejoindre ✅, rejoindre le serveur ✅. Mais
au 1er lancement Steam a installé VC++ (VC_redist.x86, ~5 min) : `lancer_par_la_boutique` a cessé d'attendre à 180 s,
Palworld s'est ouvert ensuite SANS suivi (pas de session Firehouse, pas de temps de jeu) et le message de Frogtend a
disparu. Processus du jeu relevés : Palworld.exe et Palworld-Win64-Shipping.exe. → correction dans la version suivante :
attendre tant que Steam prépare le jeu.
**Attente des boutiques — avis de l'expert lancement (30/11)** : VC_redist est lancé par Steam depuis
`steamapps\common\Steamworks Shared\_CommonRedist`, HORS du dossier du jeu (invisible pour `processus_du_dossier`) ;
l'abandon rendait `Refus` (toast de 6 s, rien au journal). Plan : P1 erreur `Prevenir` + journal, décision pure
`decider_attente`, signal `est_preparation` (chemin _CommonRedist ou nom connu, lancé après le clic ; StateFlags pour
Steam), un seul relevé par tour ; P2 événement `attente-boutique` + fenêtre `attente` « Steam prépare le jeu… » avec
« Arrêter d'attendre », programmes de préparation exclus de `racine_du_dossier` ; P3 rattrapage à la demande, sonde au
journal. Registre `Running`/`Updating` et fenêtre de Steam : non documentés, jamais décisifs.
**✅ Seb (30/11) — attente des boutiques** : (1) plafond absolu 20 min (sans aucun signal : abandon à 3 min, chaque
signal repousse de 3 min) ; (2) RATTRAPAGE : « ▶ Jouer » sur un jeu de boutique déjà ouvert et non suivi le reprend
(session Firehouse, menu en jeu, temps de jeu à partir de là) au lieu de « Ce jeu tourne déjà ».
**Essai 0.237.1 (01/12) → 0.237.2** : partie finie et comptée ✅ ; mais l'état du jeu lu PENDANT la partie
(`deja_ouvert`) n'était relu qu'au relevé suivant ou au focus → « ▶ Reprendre la partie » d'un jeu fermé. Corrigé :
la carte relit l'état du jeu à la transition occupé → libre de `lancementImpossible()` (test : partie simulée
réactive, `ListeServeurs.svelte.test.ts`).
**SV5 — avis des experts contrat, lancement, interface (02/12) et choix de Seb** : détection SERVIE
(`infos.existant.detecter_existant` : clé HKCU …\Uninstall\{appid}_is1, valeur InstallLocation ; liste blanche, jamais
d'AppId en dur), lue par `registre::lire_texte_hkcu` (lecture seule), EN DIRECT (jamais en cache ni au journal : le
chemin contient le nom du compte) ; validation : chemin absolu local, pas de lien/jonction, ni dossier système,
`prismlauncher.exe` (vrai fichier) ET `instances\Hikari\` ; lancement EN PLACE par `lancement::demarrer` (sans
shell) : `<install>\prismlauncher.exe` + [--launch, Hikari, --server, adresse extérieure vérifiée], dossier de travail =
install ; `LECTEUR_RECETTE` → 2, nouvelle forme « programme » (programme = nom simple .exe = detecter_installe ; seul
`{adresse}` remplacé) ; `executer_installeur` lu, JAMAIS exécuté (SV6). Partie : modèle d'`emulateur_ouvrir_seul`
(verrou, `annoncer_sans_jeu` début / vivant 10 min / fin même en cas d'erreur), id `id_boutique("serveur", cle)`,
temps de jeu NON compté ; règle de fin : en cours tant qu'un java/javaw de la partie vit ; avant le 1er java, tant que
Prism vit (connexion Microsoft) ; java vu puis tous fermés → 60 s de grâce (pré-lancement `hikari-lanceur.jar`), puis
fin même si Prism reste ouvert ; Frogtend ne ferme JAMAIS Prism. « Déjà ouvert » : java du dossier → « ▶ Reprendre la
partie » ; Prism seul → refus « ferme-le, puis relance ». Rien écrit dans le dossier, aucun abri en SV5 (l'abri de
`a_garder` = SV7). `instance.cfg` contient l'adresse PRIVÉE du pack : jamais lu en entier, jamais au journal ;
`accounts.json` jamais lu. Besoin 68 (dossier "", port dans --server, liste blanche de la clé). Installation de
Venkman détectée : `_essais\hikari-frogtend\` (déplacement d'essai du 26/11 ; `hikari-setup` n'existe plus) —
intouchable, essai de lancement AVEC Seb.
**SV5 codé le 02/12 (0.238.0)** : `serveurs_minecraft.rs` (hikari_existant : lettre de lecteur FIXE, garde::cle,
pas de dossier système, aucun lien/jonction jusqu'au dossier ni sur instances\Hikari, prismlauncher.exe vrai fichier ;
détection Absent/Abime/Pret/DejaOuvert/PrismSeul, registre et processus injectés ; RegleFin : Java « vu » après 120 s
vivant de suite, avant cela en cours tant que Prism vit, puis grâce 60 s, fin immédiate si Java ET Prism fermés ;
reprise : départ (pid + heure) revérifié ; session `annoncer_session_sans_jeu` début / vivant 10 min / fin toujours,
événement de fin émis dès la fin du suivi, verrou rendu après l'annonce) ; recette « programme » (LECTEUR_RECETTE 2) ;
interface : `blocMinecraft`, `fenetreMinecraft`, `partie-serveur.svelte.ts` (événement `partie-serveur`),
ludothèque/Taodbox disent la raison (`refusDeLancer`), liste figée pendant Minecraft. Relu par les trois experts
(0 bloquant ; corrigés : grâce trop courte face à la mise à jour de Prism, chemin dans l'erreur de lancement, jonction
non prouvée, message « émulateur seul », révision simulée, ludothèque et Taodbox muettes, liste non figée, « Clique »
au canapé, tests manquants). Non vérifié : `--server hôte:port`, ordre réel pré-lancement/jeu, Prism qui quitte ou
reste après le jeu, retour ⊞/Guide au canapé.
**SV6 — avis des experts contrat, lancement, interface (02/12) et choix de Seb** : Absent PROUVÉ seulement (clé
HKCU `{appid}_is1` lue et absente ; AppId non servi → pas d'installation) ; Pret/DejaOuvert/PrismSeul/partie en cours →
jamais d'installation ; Abime → refus sans bouton (réinstaller = SV7, unins000 efface tout). Recette : garder sha256,
taille, version, arguments, dossier (LECTEUR_RECETTE 3) ; liste blanche `arguments_silencieux` ⊂ {/VERYSILENT, /SILENT,
/SUPPRESSMSGBOXES, /NORESTART, /SP-, /NOCANCEL}, `argument_dossier` == `/DIR="{dossier}"` exactement, `admin` false,
`signature` null, sinon recette refusée ; /DIR et /LOG posés par Frogtend (`parametres_inno`, `raw_arg`). Dossier :
emplacement des jeux PC « Windows » (`jeux_pc::proposer` + règle GOG) + `serveurs\minecraft-hikari`, contrôlé AVANT
avec les règles de `hikari_existant` (lecteur fixe, pas de lien, pas de dossier système, vide ou absent) et la place.
Téléchargement : HEAD (X-Sha256, Content-Length = recette) puis `telecharger_plafonne(sha256, plafond taille)`, fichier
nommé d'après le sha256, dans `<emplacement>\Installeurs Frogtend\serveurs\minecraft-hikari\`, sha256 recalculé juste
avant de lancer. Exécuteur NON ÉLEVÉ (`CreateProcess`, trait `PcInno` simulable), 740 = refus, délai 10 min sans tuer
l'installeur (note « en cours » + rattrapage). Preuve : `inno_a_reussi` + InstallLocation HKCU = dossier choisi +
`hikari_existant` Pret ; puis note PAR PC (`serveurs-installations.json` : clé, version, sha256, date), installeur
effacé seulement après la preuve. Interface : « ⬇ Installer Minecraft Hikari », fenêtre d'accord (29 Mo + ≈ 1,2 Go au
1er lancement, dossier, pas de mot de passe administrateur, pare-feu Java possible), progression (toast + bouton
« ⏳ Installation de Minecraft Hikari… »), état dans un module (survit au changement d'onglet), avertissement à la
fermeture ; au canapé aussi. Besoin 69 (taille installée, en-têtes, DisplayVersion, installation par-dessus).
**✅ Choix de Seb (02/12)** : raccourcis Bureau et menu Démarrer de l'installeur GARDÉS ; PAS D'ESSAI RÉEL possible pour
l'instant (aucun PC sans Hikari disponible) → SV6 livré prouvé par tests (faux PC), marqué « non essayé en vrai ».
**SV7 — avis des experts contrat, lancement, interface (02/12) et choix de Seb** : « 📦 Ranger dans Frogtend »,
bouton SECONDAIRE sur la carte (« ▶ Jouer » reste primaire), état `pret` + installation hors des emplacements
« Windows » (booléen `hors_frogtend` du cœur, jamais le chemin), serveur allumé ou non, JAMAIS au canapé (ligne
d'information seulement). Listes de fichiers : JAMAIS analyser les textes `a_garder`/`ne_pas_restaurer` ; lire les
champs structurés du besoin 70 (`garder`, `exclure`, `methode` fermée) — absents ou invalides → aucun déplacement
(si_risque : jouer en place), la recette n'est jamais refusée pour autant. Automate noté sur disque
(`serveurs-deplacements.json`, par PC, écrit AVANT chaque geste) : 0 accord (lié aux deux dossiers + sha256 ; place
mesurée sur le VRAI contenu : abri + installeur + taille_installee + restauration + marge) → 1 installeur téléchargé et
vérifié AVANT tout geste destructeur → 2 abri = copie de TOUT l'ancien dossier sauf instance.cfg (unins000 efface tout,
captures et autres instances comprises), vérifiée octet par octet, manifeste (chemin, taille, sha256 ; accounts.json :
empreinte seule), aucun lien suivi → 3 dernier relevé (jeu fermé, abri toujours fidèle) puis `unins000` par `PcInno`
(jamais élevé ; arguments de Frogtend en liste blanche {/VERYSILENT, /SILENT, /SUPPRESSMSGBOXES, /NORESTART} + /LOG ;
désinstalleur = `unins\d{3}.exe` vrai fichier dans InstallLocation) → 4 preuve PAR L'ÉTAT (clé `_is1` absente,
unins000/prismlauncher disparus, plus de désinstalleur vivant ; restes notés, jamais effacés) → 5 installation SV6 dans
le nouveau dossier → 6 restauration de `garder` sauf `exclure`, jamais par-dessus un fichier que l'installeur n'a pas
posé, relançable → 7 note d'installation. Échec après la désinstallation : retour arrière (réinstaller dans l'ancien
dossier + restaurer, s'il est vide). Reprise au redémarrage : « ▶ Finir le rangement » / « ↩ Remettre comme avant ».
Abri dans `<emplacement>\Installeurs Frogtend\serveurs\minecraft-hikari\abri-<date>\`. Aucune session Firehouse
pendant le rangement ; garde `InstallationEnCours` tenue tout du long. Mesuré sur l'installation d'essai : 1 835 Mo,
7 623 fichiers, aucun lien ; place nécessaire ≈ 5,8 Go. Avec les 5 mineurs « À faire au début de SV7 » (ci-dessous).
**✅ Choix de Seb (02/12, soir)** : SV7 livré CODÉ MAIS CACHÉ (interrupteur dans le code, ouvert seulement après un essai réel
avec Seb) ; copie de sécurité effacée seulement APRÈS une partie réussie ET sur un oui de la personne ; temps de jeu de
Prism NON recopié (instance.cfg jamais lu) ; 3e choix « Le laisser où il est (ne plus me le proposer) », noté par PC,
réactivable dans les Réglages (bureau ET canapé).
**✅ Seb (03/12)** : étape 0 validée (rien de visible) ; écart ACCEPTÉ : si le rangement s'arrête AVANT le retrait
de l'ancienne installation, Frogtend efface sa propre copie de sécurité après avoir vérifié l'original (la règle « après
une partie réussie, sur un oui » vaut dès que le retrait a eu lieu). Lot Serveurs terminé (SV1 à SV7) ; on enchaîne M2.
**SV7 codé le 02/12 (0.240.0), CACHÉ** : `serveurs_rangement.rs` (interrupteur `RANGEMENT_OUVERT = false` ; note
`serveurs-deplacements.json` revalidée à chaque lecture ; copie de TOUT l'ancien dossier sauf instance.cfg, manifeste
sha256 ; `retrait_lance` noté avant le désinstalleur : après lui, la copie n'est JAMAIS effacée ni refaite, retour à
« Abri » seulement si aucun désinstalleur vivant ET ancien dossier identique au manifeste ; installeur revérifié ou
retéléchargé AVANT le retrait ; preuve de désinstallation clé absente + dossier disparu sous 120 s ; restauration de
`garder` sauf `exclure`, jamais par-dessus ; « Remettre » refusé après réinstallation dans le nouveau dossier ; Finir et
Remettre indépendants de la recette ; fichiers seulement dans la copie comptés avant tout effacement ; fermeture
(Alt+F4 et Quitter de Taodbox) refusée seulement après le retrait). Relu par les trois experts : 3 bloquants corrigés
(copie effacée pendant une désinstallation lente, reprise sans installeur vérifié, « Remettre » en impasse), puis
contre-relecture : 0 bloquant (corrigés : « Finir » interrupteur fermé, blocage SV6 retiré pour revenir au comportement
de 0.239.0). JAMAIS ESSAYÉ EN VRAI ; à ouvrir après un essai avec Seb.
**SV6 codé le 02/12 (0.239.0)** : `serveurs_installation.rs` (absence PROUVÉE par la clé `_is1`, rejouée avec le
dossier juste avant le lancement ; accord = dossier + sha256 acceptés, sinon accord redemandé ; HEAD X-Sha256 +
Content-Length, téléchargement plafonné avec reprise et If-Range, fichier nommé par le sha ; exécuteur `PcInno` NON
ÉLEVÉ (Command + raw_arg) ; preuve à trois points ; note PAR PC `serveurs-installations.json`, restes notés, installeur
effacé seulement s'il est exactement dans son dossier) ; une recette d'installeur hors liste blanche laisse « ▶ Jouer »
intact et refuse seulement l'installation ; recette réelle du 02/12 en fixture (`serveurs_recette_minecraft_20261202.json`).
Relu par les trois experts (2 bloquants corrigés : absence non revérifiée avant le lancement, accord non relié à ce qui
s'installe ; puis contre-relecture : 0 bloquant, 0 important). JAMAIS ESSAYÉ EN VRAI (choix de Seb).
**À faire au début de SV7 (mineurs de la contre-relecture SV6)** : recalculer l'empreinte juste avant le lancement (ou
garder le fichier ouvert) ; `rattraper` vérifie `cle_sure(e.cle)` et `e.cle == cle` ; issue distincte « accord à
redemander » quand seul le dossier change (aujourd'hui « nouvel installeur ») ; recette simulée Minecraft à jour (02/12) ;
`serveur_minecraft_installation` appelle `profil_ouvert`.
**✅ SV5 VALIDÉ par Seb le 02/12** (0.238.0 étapes 1–6 : bloc « Pour jouer », lancement en place arrivé DIRECTEMENT sur
le serveur avec `--server hôte:port` (besoin 68 prouvé), carte en cours / autre partie / liste figée / ludothèque
expliquée, fin à la fermeture de Java (Prism se ferme seul : QuitAfterGameStop), reprise d'un Minecraft lancé par le
raccourci, Prism seul refusé ; étape 7 au canapé plus tard). Observé : un seul Java (pas de pré-lancement séparé vu),
« jeu lancé » à 124 s ; Prism annonce « Release 12.0.0 available » (signalé à Firehouse, le pack fixe 11.1.1).
**✅ Choix de Seb (02/12)** : rien d'installé → ligne « Minecraft Hikari n'est pas encore sur ce PC : Frogtend saura
bientôt l'installer pour toi. » (sans bouton) ; au CANAPÉ, « ▶ Jouer » proposé AVEC l'avertissement « clavier et souris
nécessaires » ; temps de jeu de Minecraft NON compté en SV5 (idée d'une fiche ludothèque dans IDEES).
**Incident du 01/12 (essai 0.237.0) → 0.237.1** : Palworld lancé en quelques secondes, mais la partie n'a jamais
fini. Cause : Frogtend relancé par l'installeur de sa mise à jour (parent mort, numéro 36652) ; Windows a redonné ce
numéro à Palworld ; `descend_avant` acceptait un enfant d'un parent VIVANT de même heure sans vérifier qu'il était né
après lui → Frogtend (et ses webview) « lancé par la partie ». Corrigé : `pas_apres(t, debut)` dans cette branche,
`adoptable` (Frogtend jamais racine, adopté, vivant de la partie, ni pris dans `du_dossier_dans`), `pas_avant_la_racine`,
racine refusée notée au journal. Interface : l'onglet Serveurs lit la liste une fois au montage pendant une partie
(« Pendant ta partie, la liste n'est pas remise à jour ») ; « ▶ En cours » seulement si la partie suivie est le jeu du
serveur (`jouer.id_jeu` calculé par le cœur, `id_boutique("steam", appid)`, recalculé aussi hors ligne), sinon
« ⏸ Une autre partie est en cours » / « ⏸ Un émulateur est ouvert ». Relu par les experts lancement et interface
(0 bloquant ; corrigés : id du cache hors ligne, message du bouton inactif, role=status, Frogtend dans le dossier d'un
jeu, journal de la racine refusée). Limite connue : un Palworld rattaché un jour à une fiche Firehouse (id positif)
ferait dire « Une autre partie » à la carte (à vérifier si cela arrive).
**Attente des boutiques et besoin 67 codés le 30/11 (0.237.0)** : `decider_attente` (180 s sans signal, +180 s par
signal, 1200 s au plus), `est_programme_de_preparation` (chemin _CommonRedist OU nom connu ; un chemin _CommonRedist
compte même lancé avant le clic), signal Steam = `EnTelechargement` ou StateFlags qui CHANGENT (une mise à jour figée
n'est pas un signal), un seul relevé par tour, racine jamais un installeur, abandon `Prevenir` + journal, événement
`attente-boutique` + fenêtre « ⏳ » avec « Arrêter d'attendre » (`jeu_arreter_attente`), rattrapage d'un jeu de
boutique ouvert et non suivi (réservé sous verrou : jamais deux fois), « ▶ Reprendre la partie » sur la carte d'un
serveur, sonde StateFlags au journal ; `recette.revision_textes` lue (relecture si l'une OU l'autre révision change).
Relu par les trois experts (0 bloquant ; corrigés : installeur pris pour le jeu, mise à jour figée = 20 min, pas de
reprise depuis la carte serveur, toast sous la fenêtre, textes pour novices, perimee tu à tort).
**Fait en 0.237.0 (était « à faire juste après 0.236.0 »)** : lire `recette.revision_textes` (Firehouse 4.22.1, besoin 67) et relire /client quand
`revision` OU `revision_textes` change (null = recette illisible).
**Test rouge `quitter_termine…` — avis de l'expert lancement (30/11)** : l'hypothèse ci-dessus est cohérente avec le
code mais non prouvée ; 2e cause possible : sysinfo 0.32.1 tue par `taskkill.exe` et lit son code de sortie (échec sous
charge → 0). Défaut réel possible dans l'application, du côté SÛR (« Quitter » laisserait l'émulateur caché en vie, puis
« déjà ouvert »). Corrections proposées : heure 0 = inconnue dans `descendants` ; `noter_depart` relit avant le repli ;
relevé vide confirmé avant de rendre 0 ; `terminer` vérifié par un nouveau relevé ; message d'échec du test enrichi
(temps écoulé : < 1,5 s = relevé vide, ≥ 1,5 s = taskkill). À faire dans un lot lancement, pas dans SV4.
**⚠ Test rouge pendant la livraison 0.235.0 (29/11), à traiter avec l'expert lancement** :
`lancement::tests::quitter_termine_un_emulateur_reste_en_vie_sans_fenetre` a rendu 0 au lieu de 1 dans la suite
complète (vert 3 fois sur 3 seul, puis relivré). Sans rapport avec SV3 (lancement.rs non touché depuis 0.228.0).
Hypothèse NON prouvée : sous charge, `noter_depart` ne voit pas encore le processus et note « maintenant − 5 s » ; cette
heure ne correspond jamais à l'heure réelle, donc `descendants` croit le numéro REPRIS et écarte la racine →
`finir_la_partie` ne trouve rien. Si c'est bien ça, le même cas existe dans l'application (« Quitter » ne finirait pas
un émulateur resté en vie quand le relevé du départ a raté).

**✅ Priorité (Seb, 26/11)** : l'essai des MUSIQUES de Mario Kart 8 Deluxe (contrat 1.55 de Firehouse : amorces + BGM.bars fabriqué par Firehouse, posé à romfs/Audio/Static/BGM.bars dans UN dossier de mod commun « !Firehouse - musiques » (le premier dossier dans l'ordre des noms gagne chez Ryubing et Eden : code ouvert relu le 26/11) ; 1er mod DK Summit gamebanana-ee3c0683c3f6 ; version servie 3.0.1 = 1179648) passe AVANT la suite de C4c-2 ; le relevé GOG en lecture seule (Another World, accord de Seb) se finit d'abord. Texte complet du 1.55 reçu et recopié (CONTRAT § 1.55). **✅ Décisions de Seb (26/11)** : les 41 Mo du BGM.bars sont ANNONCÉS dans la fenêtre d'accord (une refabrication due à une nouvelle version servie suit le réglage « mettre à jour les mods tout seul ») ; si la version utilisée n'est pas EXACTEMENT celle du fichier (X-Version-Jeu), PAS de musique de mod, la fiche dit pourquoi. Avis de l'expert lancement (26/11) : refabriquer au lancement (HEAD 5 s, X-Sha256), précharger à l'allumage dans un cache ; hors ligne, garder si l'ensemble n'a pas changé, sinon retirer ; refuser un BGM.bars venu du dossier d'un mod ; accepter une archive vide quand amorces n'est pas vide ; profils et mods réservés jamais mêlés ; abri des parties quand le BGM change.
**1.55 codé le 26/11 (0.229.0)** : amorces lues ; dossier commun « !Firehouse - musiques » (Ryubing par profil,
Eden commun, note .frogtend-musiques.json, cache <stock>\.musiques\BGM-<sha12>.bars, 3 gardés) ; règle de version
stricte ; HEAD 5 s + X-Sha256 ; X-Code ; ACCORD noté à part (.musiques\accord.json : oui à l'allumage, au
téléchargement, ou bouton « 🎵 Préparer les musiques ») — jamais de téléchargement sans accord ni « tout seul » ;
budget de 30 s au lancement ; BGM.bars d'un mod de musique jamais posé ; pose atomique avec sha attendu noté ; abri
des parties quand le BGM change ; journal en nombres. Revues lancement + UI : 3 bloquants (téléchargements non
annoncés ×2, BGM.bars de mod) + 9 importants corrigés.
**✅ 1.55 VALIDÉ par Seb le 26/11 dans Eden** (après 0.229.1 et 0.229.2) : DK Summit à la place de GCN Royaume Sorbet avec SA musique, dernier tour, menus et résultats sans plantage ; fichier commun posé (empreinte 34f63d9a… juste, version 3.0.1 confirmée par le build id dans le journal d'Eden), puis RETIRÉ quand le mod est éteint (dossier vide chez Eden, musique d'origine revenue). Reste : la fiche « 🎵 Musiques de 1 mod » (pas regardée), Ryubing et le canapé (plus tard).
**✅ Seb (26/11)** : les mods de musique de MK8D sont ouverts à toute la famille (« tout est ouvert à la famille sauf le NSFW »). **Suite choisie par Seb** : la FENÊTRE DÉDIÉE aux mods d'un jeu (recherche, classement par type ; IDEES « fenêtre dédiée »), puis C4c-2.
**✅ Décisions de Seb (26/11) pour la page des mods** : la bande de droite ne montre TOUJOURS qu'un résumé et le bouton « 🧩 Ouvrir les mods (N) », même pour un jeu à 2 mods ; « Tout télécharger » ne vaut que pour l'ONGLET ou le FILTRE affiché, seuls les ⭐ recommandés cochés d'office, taille totale dite. Avis de l'expert UI : une vraie page commune PageMods.svelte servie par /mods?jeu= (bureau) et /taodbox/mods?jeu= (canapé), modèle PageSucces ; logique de BlocMods sortie dans une classe partagée modsSwitch.svelte.ts ; onglets par type (technique, contenu, apparence, triche, autre, 🎵 musiques, ⭐ recommandés, pas encore décrit) avec LB/RB au canapé ; filtres d'état ; recherche au bureau seulement ; paquets de 50 (bureau) / 25 (canapé), pas de virtualisation ; détail en colonne (bureau) ou ligne dépliée (canapé) ; flèches haut/bas au bureau ; focus rendu sur la liste filtrée ; jamais sha, clé, révision ni amorces à l'écran.
**Page des mods codée le 26/11 (0.230.0)** : classe partagée modsSwitch.svelte.ts (logique de l'ancien BlocMods, remise
à zéro par profil, une seule mise à jour auto, rien n'est écrit si le jeu ou le profil a changé pendant une fenêtre),
PageMods.svelte (/mods et /taodbox/mods), bande réduite au résumé, « 🧩 Mods (N) » dans « Gérer le jeu » sans attente,
« Tout cocher / Tout décocher » dans la fenêtre maison cocher. Revue UI : 0 bloquant, 4 importants + mineurs corrigés.

**0.229.2 (26/11)** : version d'une mise à jour EMBARQUÉE dans un XCI (SuperXCI MK8D 3.0.1) lue dans le `.cnmt` du
NCA Meta (clés de zone de prod.keys, AES-CTR, lectures bornées), règles d'Eden v0.2.1 (PACKED / fournisseur manuel,
NAND et SD, coupures « Update », « Update (NAND) », « Update (SDMC) », « Update@v » : un seul chemin coupé → inconnue),
cache par fichier, Ryubing lu dans les méta-contenus quand `selected` vise le .xci, `version_du_nom` refuse « v3.01 ».
Essai réel en lecture seule : Eden, version 1179648. Revue de l'expert lancement : 0 bloquant, 6 importants corrigés.

**✅ Décisions de Seb pour C4c-2 (26/11)** : voie (a) = l'INSTALLEUR HORS LIGNE OFFICIEL (setup_*.exe Inno + .bin), « comme GOG » : droits administrateur ANNONCÉS dans la fenêtre d'accord, écritures normales de l'installeur acceptées (registre GOG.com\Games, menu Démarrer, désinstallation par Windows) ; installeur EFFACÉ après une installation vérifiée (retéléchargé pour réinstaller) ; langue : FRANÇAIS sinon anglais, dit dans l'accord ; DLC possédés PROPOSÉS et cochés d'office dans la même fenêtre (décochables). Voie (b) content system : notée pour plus tard (mises à jour différentielles). **Relevé RÉEL du 26/11 (accord de Seb, lecture seule, Another World 20th, compte « Profil », essai_gog_installeur)** : jeton renouvelé et rangé au coffre, expires_in 3600 ; products?expand=downloads SANS jeton → 200, 3 installeurs (Windows : seulement « en » pour ce jeu → le repli anglais sert), clés de l'installeur {id, language, language_full, name, os, total_size, version, files[{id, size, downlink}]}, bonus_content 17, patches 0, dlcs [] ; downlink (jeton Bearer, api.gog.com, sans redirection) → 200 {downlink, checksum}, tous deux sur gog-cdn-fastly.gog.com avec un JETON DANS LE CHEMIN (secret) ; XML de contrôle <file name md5 chunks timestamp total_size available notavailablemsg> + 12 <chunk id from to method=md5> de 10 Mo ; ⚠ total_size du XML = 123 571 824 ≠ size/total_size de products = 122 683 392 (arrondi) : la taille EXACTE vient du XML ou du Content-Range, jamais de products ; CDN : Range 0-0 → 206, Accept-Ranges bytes, Content-Range bytes 0-0/123571824, ETag = md5 du fichier, pas de Content-Disposition (nom pris dans le XML) ; validité du lien « nva » ≈ 24 h. Avant de coder : relevé RÉEL en lecture seule sur un petit jeu (products?expand=downloads, downlink, XML de contrôle, en-têtes du CDN, sans télécharger), avec l'accord de Seb. Avis des experts (26/11) : réutiliser jeton_acces_gog (renouvellement sous le verrou COMPTES_GOG), un téléchargeur GOG sur le modèle de mods::telecharger_depuis (MD5 calculé pendant la réception, lien redemandé à chaque reprise, .part lié à l'installeur/version), jeton seulement vers api.gog.com, client CDN sans jeton, lien signé jamais journalisé, signature Authenticode « GOG » vérifiée avant d'exécuter, marque « installé par Frogtend », abri avant mise à jour, reposer_parties_restaurees après installation.
**✅ Décisions de Seb pour C4c-2 (27/11)** : (1) Taodbox : PRÉVENIR puis installer (l'accord dit « Windows va demander une autorisation : il faudra un clavier ou la souris pour répondre Oui ») ; (2) le RETRAIT d'un jeu GOG (désinstalleur officiel après abri) vient PLUS TARD, pas dans ce lot ; (3) relevé RÉEL des DLC en lecture seule sur Cyberpunk 2077 (Phantom Liberty) : accord donné. Avis des experts (27/11) : nouveau module gog_installeur.rs ; téléchargeur sur le modèle de telechargements::telecharger_fichier (MD5 par morceau de 10 Mo pendant la réception, reprise à la dernière frontière vérifiée, lien redemandé à chaque reprise, .part écarté si md5/taille du XML changent) ; client CDN sans jeton et sans timeout global ; Inno SANS /CURRENTUSER (Frogtend lit HKLM) et sans /LANG (installeur fr choisi dans products, sinon en) ; élévation par ShellExecuteExW (1223 = refus UAC, jamais par PowerShell Start-Process) ; signature Authenticode GOG avant d'exécuter ; vérification goggame-<id>.info + tache_jeu_gog + entree_gog avant tout rattachement (relire_pc gog, reposer_parties_restaurees) ; jeu déjà présent = refus dans ce lot ; accord = fenêtre cocher (le jeu en 1re case, DLC cochés), environDuree, place = 2 × taille exacte + marge sur les deux disques ; suivi avecProgres + étapes Vérification/Installation + Annuler pendant le téléchargement seulement ; fin : relire les listes (bureau et Taodbox).
**Relevé RÉEL des DLC (27/11, accord de Seb, lecture seule, UNE requête products?expand=downloads,expanded_dlcs sans jeton, Cyberpunk 1423049311, compte n° 2)** : les DLC sont dans la MÊME réponse que le jeu : `expanded_dlcs[]` (4 ici, sur 11 `dlcs.products`), chacun avec ses `downloads.installers[]` (mêmes clés que le jeu : files[{downlink, id, size}], id, language, language_full, name, os, total_size, version) ; un DLC peut n'avoir AUCUN installeur Windows (objets en jeu : Quadra, carte interactive) → rien à installer, ne pas le proposer. Possession = `ids_lus` du compte (REDmod 1597316373 possédé ; Phantom Liberty 1256837418 non possédé par ce compte). Cyberpunk n'a qu'un installeur Windows « en » (version 2.5_RedModFix, 9 fichiers de ≈ 4 Go, 114 852 626 432 octets annoncés) alors que le jeu contient le français : la langue à DIRE vient du champ `languages` de products, pas de la langue de l'installeur. Aussi dans la réponse : `downloads.patches` (22), `language_packs` (0), `bonus_content` (19, extrait sans liens envoyé à Firehouse pour le 1.57/1.60).
**C4c-2 codé le 27/11 (0.231.0)** : module gog_installeur.rs (fiche products, compte possesseur, XML de contrôle,
téléchargeur GOG à MD5 par morceau et reprise, client CDN sans jeton, signature Authenticode « GOG Sp. z o.o. », Inno
/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCANCEL /DIR /LOG sans /CURRENTUSER ni /LANG, ShellExecuteExW avec la
fenêtre de Frogtend pour parent, 1223 = refus, vérification goggame + registre, marque dest\.frogtend-gog\, rattrapage
d'une installation finie Frogtend fermé, DLC dans le même /DIR, occuper(id) pendant l'installation) ; commandes
gog_installation_preparer / gog_installer / gog_installation_annuler ; interface installer-gog.svelte.ts (accord cocher,
Arrêter au bureau et au canapé, avertissement à la fermeture par le bouton Fermer). Décisions prises par l'agent et
gardées : langue dite « contient le français » quand l'installeur est « en » mais languages a fr ; tout télécharger
avant le 1er installeur (annulation possible jusque-là) ; débit estimé = celui de Firehouse. Restes notés : Alt+F4 sans
avertissement (rattrapage au prochain Installer) ; « Réessayer les DLC » / « Effacer les installeurs gardés » pas faits ;
focus d'office sur la 1re case (le jeu) dans l'accord ; profil changé pendant l'installation = parties non reposées.
**Essai réel du 28/11 (Another World 20th, 0.231.1 → 0.231.4)** : étapes 1 à 4 validées par Seb, ▶ Jouer lance le jeu
sans Galaxy. Relevés : sujet du certificat « GOG  sp. z o.o » (comparaison normalisée) ; installeurs `asInvoker`
(Inno 5.6.2) qui s'élèvent seuls → toujours « runas » ; plantage 0xC000041D APRÈS « Installation process succeeded »
(prévient GOG Galaxy en sortant) → journal d'Inno + vérification font foi ; installation finie sans « ⬇ Installer »
possible → rattrapage à la relecture du PC (relu par l'expert installation). Reste : libellé du journal « rattrapée
sous un autre profil » quand la note est d'avant la 0.231.4 (dire « profil inconnu ») ; étapes 5 à 7 plus tard.
**✅ C4c-3 lancé par Seb (28/11) — fenêtre d'attente de la lecture d'un compte GOG.** Avis de l'expert interface
(28/11) : nouvelle sorte de fenêtre maison « attente » (barre animée, un seul bouton « Annuler » focalisé d'office,
Entrée/A/Échap/B l'appuient, clic sur le voile sans effet, Annuler ignoré 0,5 s après l'ouverture), en deux temps :
« 🔑 Connexion à GOG » tant que la page de GOG est ouverte (Annuler la ferme, rien ne change), puis « ⏳ Lecture de tes
jeux GOG… » (Annuler → « Arrêt… », fenêtre fermée seulement quand le cœur s'est arrêté). Arrêt RÉEL dans le cœur
(drapeau sous garde retirée par Drop, comme l'installation GOG) : entre deux fiches, entre deux comptes, avant le
rangement ; ce qui est lu reste, la suite à la prochaine mise à jour ; la file des lectures vidée. Déclencheurs :
« ➕ Ajouter un compte GOG », « 🔄 Mettre à jour mes jeux GOG », retour de connexion (Se connecter, Me reconnecter,
jeu offert). La lecture DISCRÈTE à l'ouverture du profil reste sans fenêtre. **Décision de Seb (28/11)** : un ajout
annulé PENDANT la lecture GARDE le compte avec les jeux déjà lus (« Compte GOG ajouté, lecture de ses jeux arrêtée »),
la suite à la prochaine « Mettre à jour mes jeux GOG ». Suite possible notée : la même fenêtre pour « Lire mes jeux
par GOG Galaxy » (/importer).
**C4c-3 codé le 28/11 (0.232.0)** : garde LECTURES_GOG (drapeau transmis à chaque étape, jamais repris dans la liste),
commande boutique_gog_lecture_annuler, attente par tranches de 250 ms des fenêtres de GOG, fiches sorties dans
lire_fiches_gog (arrêt relu après la pause), événement gog-lecture-commence, champ `annule` ; fenêtre maison
« attente » (Dialogues). Relu par les experts interface et installation (0 bloquant ; 4 importants corrigés : erreurs
avalées après arrêt, drapeau de la dernière garde, « connecté » noté sans rien lu, « Liste partielle » après arrêt).
Choix gardé (approuvé par l'expert interface) : Annuler arrête AUSSI une lecture discrète qui tournait devant.

**Ordre en cours (Seb, 22/11)** : lot **S** (S1 livré en 0.220.0-0.220.1 ; puis S2 à S7) → lot **R** (recompilations,
ci-dessous) → **C4c** (installer et lancer les jeux GOG sans Galaxy, fenêtre d'attente GOG).

**Dépôt GitHub bientôt PRIVÉ (Seb, 22/11).** ⚠ AVANT de le passer en privé : la mise à jour en un clic de Frogtend lit
`https://github.com/Nimai26/Frogtend/releases/latest/download/latest.json` (src-tauri/tauri.conf.json, `endpoints`) et
télécharge l'installeur sur les releases du même dépôt. Un dépôt privé rend ces adresses inaccessibles sans compte : plus
aucune mise à jour chez la famille (règle « mise à jour simple »). Choisir d'abord un autre point de distribution (par
exemple un dépôt PUBLIC qui ne contient que les releases, ou Firehouse qui sert les mises à jour — besoin d'API),
livrer une version qui le lit, attendre qu'elle soit installée partout, puis seulement passer le dépôt en privé.
**Décision de Seb (22/11) : c'est FIREHOUSE qui livrera les mises à jour ET le téléchargement du logiciel complet**
(premier installeur). Plus tard : écrire le besoin d'API (latest.json signé, installeur, reprise), adapter
`endpoints`, livrer, attendre que la famille soit à jour, puis dépôt privé.

**R. Les RECOMPILATIONS (« recomps ») dans Frogtend (Seb, 22/11 : « il faut à tout prix »)** — vu sur
recomplauncher.com (RecompLauncher, GPL v3, Tauri, github.com/elripalda/RecompLauncher ; détail dans IDEES.md). Une recomp
est un jeu de console reconstruit en programme PC natif (Zelda 64: Recompiled, Ship of Harkinian, Starship,
SpaghettiKart, Banjo: Recompiled…), publié par son auteur sur GitHub, qui exige la ROM ou le disque ORIGINAL. Dans
Frogtend : un « émulateur » de plus pour un jeu dont Firehouse sert la ROM (le jeu vient toujours de Firehouse ; le
programme vient du GitHub officiel de son auteur, après accord et taille annoncée) ; « ▶ Jouer en version PC
(recompilée) » sur la fiche ; vérification de la ROM (`dumps` du format `recomplauncher.json`) ; parties par le lot S
(champ `saves`) ; Taodbox par `RECOMPLAUNCHER_MODE=bigpicture` ; manette réglée dès la 1re partie (`config`) ; liste des
recomps demandée à Firehouse (besoin d'API à écrire au début du lot). **Décision de Seb (22/11) sur le code de
RecompLauncher** : usage privé et familial — on peut examiner son code et en reprendre des parties si cela fait gagner du
temps, en l'adaptant à Frogtend. ⚠ À garder en tête (dit à Seb le 22/11) : la GPL v3 n'impose rien pour un usage privé,
mais Frogtend est distribué (dépôt GitHub PUBLIC Nimai26/Frogtend, installé chez la famille) : du code GPL repris
obligerait Frogtend entier à suivre la GPL (sources publiées sous GPL, mention des auteurs). Chaque reprise est notée
(fichier d'origine, commit, auteur) pour pouvoir s'y conformer.

**D. Les DLC et contenus additionnels (Seb, 03/10)** : « la gestion de ce genre de chose, DLC et autres, doit pouvoir
être **détectée, gérée, proposée et installée si l'utilisateur est d'accord** ». Règle générale, pour toutes les
consoles (DLC, mises à jour, avatars, thèmes…), jamais d'installation sans un oui. ⚠ Précision de Seb : l'accord est
celui de **la personne qui utilise Frogtend sur SON PC** (Frogtend sera installé par d'autres, ailleurs) — jamais un
réglage décidé pour tous par Seb. Vérifié le 03/10 : les 70 .pkg de Seb ont un en-tête valide (0x7F « PKG ») et leur
content ID se lit dans les zips (ex. EP0102-**BLES01227**_00-DLCS12… = Asura's Wrath) → rattachement sûr au jeu :
- **détecter** : à l'import et dans les dossiers des systèmes, repérer les contenus additionnels et les RATTACHER à
  leur jeu (par l'identifiant du jeu quand le fichier le porte — PS3 : « content ID » EP9000-BCES01741_00-… dans
  l'en-tête du .pkg et le nom du .rap ; sinon par le titre) ;
- **gérer** : dans le panneau du jeu, la liste de ses contenus (disponibles / installés) ;
- **proposer / installer** : cases à cocher, taille annoncée, confirmation, puis installation par l'émulateur lui-même ;
- PS3 (relevé dans les sources de RPCS3, 03/10) : `rpcs3 --installpkg <fichier>` installe un .pkg (contenu commun à
  tous) ; une licence .rap se copie dans `dev_hdd0\home\<compte>\exdata\<content id>.rap` = **par compte
  RPCS3**, donc dans le compte DU PROFIL qui installe. Chez Seb : 70 zips de DLC/avatars (.pkg, 50 avec .rap).
- **✅ 0.40.0 (PS3)** (`src-tauri/src/contenus.rs`, `src/lib/contenus/`) : détection des .pkg/.rap isolés ou dans des
  zips (en-tête et sommaire seulement : 70 contenus chez Seb en 0,3 s, les 50 licences rattachées) dans le dossier du
  jeu, son installation et les emplacements de la PS3 ; rattachement par TITLE_ID (PARAM.SFO de l'.iso/du dossier) ou
  par le titre ; panneau du jeu « 📦 Contenus additionnels » (disponibles/installés pour CE profil, cases, taille,
  confirmation) ; installation : extraction temporaire dans `<données de Frogtend>\travail\contenus` (retirée
  ensuite), `rpcs3 --headless --installpkg` une seule fois par PC (registre `<rpcs3>\.frogtend-contenus.json`), licence
  copiée dans le compte RPCS3 du profil ; à l'import, un zip qui ne contient que des .pkg/.rap n'est PAS un jeu
  (dossier PS3 de Seb : 7 jeux, 70 contenus écartés et annoncés).
- **✅ 0.41.0 (Switch / Eden)** : mises à jour et DLC .nsp détectés (identifiant dans le nom « [0100…] », sinon dans
  le ticket « <rights id>.tik » de l'en-tête PFS0, sans rien déchiffrer) et classés (…800 = mise à jour ; DLC = jeu +
  0x1000 + n) ; « installer » = AJOUTER LE DOSSIER à `[Paths] external_content_dirs` de `<eden>\user\config\qt-config.ini`
  (relevé dans les sources d'Eden ; config copiée à l'abri avant ; rien n'est copié ; résultat relu) ; un .nsp de mise
  à jour ou de DLC n'est pas pris pour un jeu à l'import. Chez Seb (lecture seule) : 24 contenus sur 25 en 0,2 s
  (Luigi's Mansion 3 et les DLC de Zelda BOTW reconnus par leur ticket). Limite : les jeux .xci ne disent pas leur
  identifiant sans les clés de la console → rattachement par le titre pour eux.
- **✅ 0.42.0 (Wii U / Cemu)** : un .wua (ZArchive, relevé dans les sources officielles : fin de fichier de 144 octets,
  arbre d'entrées de 16 octets, table des noms non compressée) contient ses mises à jour et DLC dans des dossiers
  « <id>_v<version> » (00050000 jeu, 0005000E mise à jour, 0005000C DLC) : le panneau les MONTRE, rien à installer
  (Cemu lit le .wua entier). Chez Seb (lecture seule) : 58 .wua lus, 35 avec mise à jour, 12 avec DLC. **Reste** :
  Xbox 360 (Xenia), PS Vita (Vita3K) — pas de jeux chez Seb pour l'instant.
- **✅ 0.43.0 (décompresser pour jouer)** : un jeu importé rangé dans un .zip/.7z qui contient une image disque (ou un
  jeu PS3 en dossier) : le panneau propose « 🗜 Décompresser pour jouer » (taille, dossier, place libre et durée
  annoncés ; oui de la personne). Décompression À CÔTÉ de l'archive (dossier de la console, choisi par la personne),
  dans un dossier provisoire, chaque fichier vérifié à sa taille, puis renommé ; jamais par-dessus un fichier
  existant ; l'archive est GARDÉE (rien ne s'efface sans preuve). Le jeu se lance ensuite par l'image (nom gardé).
  RPCS3 lit les .iso PS3 DÉCHIFFRÉS (ajout récent de RPCS3, d'après la presse : à vérifier au premier essai) ; ceux de
  Seb le sont. Chez Seb (lecture seule) : 7 jeux PS3 reconnus (6,7 à 47 Go), aucun DLC ni avatar pris pour un jeu.
- **✅ 0.43.1 (contrôle de sécurité et relecture, 03/10)** : 9 constats de sécurité et 17 de relecture, vérifiés
  dans le code puis corrigés avec leurs tests (7z sans contrôle de chemin, jetons RetroAchievements dans la
  sauvegarde et après « Oublier », chemin de triche enraciné, MAME pris pour un disque, versions perdues, .cso/.nsp
  abîmés qui fermaient Frogtend — `panic = "abort"` en version livrée —, Eden en « / », compte RPCS3…). **Pas
  corrigé, noté** : le cœur ne recompare pas aux réglages les dossiers que l'interface lui donne (emplacements,
  émulateurs, outils) — défense en plus, à faire dans un lot « durcissement » ; la recherche ISO 9660 n'exige pas
  « CD001 » (plafonnée à la place, pour ne pas risquer les empreintes déjà vérifiées chez Seb).
- **Stock de départ de Firehouse (cadrage du 03/10, demandé par Firehouse)** : ~1,9 To de Venkman (E:\Games) va
  entrer dans le stock de Firehouse. Réponses de Frogtend transmises : cartouches zippées OK, disques JAMAIS zippés
  (CHD, RVZ, .wua, PS3 selon l'essai RPCS3), noms No-Intro/Redump gardés tels quels (titre clair dans l'API), MAME
  non-merged + CHD dans le dossier du jeu + mises à jour par différence, DLC séparés annoncés par version (besoin 18
  à écrire après accord), MUGEN = nouveau lot, réconciliation des fichiers déjà sur Venkman (ne pas retélécharger).
  **À faire côté Frogtend une fois l'étiquette décidée** : une fantrad « [T-Fr…] » doit compter comme une version
  FRANÇAISE (rang 0, choix de Seb « fantrad FR sinon EN ») ; aujourd'hui toute étiquette « [T…] » est pénalisée
  comme un hack.
  **Décisions de Seb du 03/10, transmises par Firehouse (à confirmer par Seb avant de coder)** : noms No-Intro /
  Redump EXACTS, jamais renommés ; une fantrad reçoit seulement « [T-Fr by <groupe>] » (ou « [T-En by <groupe>] »),
  à compter comme version française (resp. anglaise) et plus comme un hack ; le titre clair vient de l'API. MAME :
  romset NON-MERGED + CHD dans le dossier du jeu, même version que le paquet MAME servi. Le stock va sur Egon
  (« Jeux vidéo »). La liste « contenus » devient le besoin API n° 18 (écrit). Restent à cadrer : réconciliation des
  jeux déjà sur Venkman (nom ou empreinte), format PS3 après l'essai RPCS3, MUGEN.
- **Incident du 03/10 (mise à jour 0.9.1 → 0.43.1)** : les données de Seb (profil « Sebastien », ludothèque) ont été
  effacées par la désinstallation de l'ancienne version (case « Supprimer les données de l'application » de
  l'installeur Tauri). Restaurées depuis la sauvegarde faite juste avant (`E:\Frogtend-sauvegarde-avant-0.43.1`,
  empreintes vérifiées). 0.43.2 : copie de côté avant tout effacement par la désinstallation (crochet NSIS
  `src-tauri/windows/crochets.nsh`). **Règle** : avant toute installation chez Seb, sauvegarder ses données.
- **Essais du 03/10 avec Seb (0.43.3)** : le bouton « Ajouter » de l'import lisait chaque fichier en entier
  (`pistes_designees` lisait avant de regarder l'extension : 196 Go pour le dossier PS3) → corrigé, test avec un
  fichier creux de 4 Go, et **répétition du parcours complet sur le vrai dossier** (1,2 s : 7 jeux, 70 contenus
  écartés, 7 fiches, décompression proposée). Extensions à taper → types trouvés cochés d'office + plateforme devinée
  (53 des 60 dossiers de Seb reconnus). Fenêtres de console (reg.exe) masquées. **Méthode désormais** : répéter
  chaque parcours sur les vrais fichiers avant de livrer.
- **DÉCISION DE SEB (03/10) — Frogtend pour des novices** : « destiné à des gens qui veulent juste jouer et ne
  connaissent vraiment pas l'émulation ». Toute étape technique se fait seule, après UN accord simple. Lot à venir
  (« Prêt à jouer »), juste après l'essai RPCS3 :
  1. **À l'ajout de jeux d'une plateforme sans émulateur** (import, téléchargement depuis Firehouse) : proposer
     d'installer automatiquement l'émulateur recommandé ET ses fichiers système, en une seule confirmation (taille,
     durée annoncées).
  2. **BIOS et micrologiciels fournis par Firehouse, toujours à jour** (ex. PS3UPDAT.PUP pour RPCS3, BIOS PS1/PS2,
     Saturn…) : installés automatiquement dans l'émulateur avec son installation (besoin API n° 19). Plus jamais de
     fichier à chercher soi-même ; le bouton 💿 actuel reste en secours. Firehouse (03/10) : besoin reçu, À CADRER
     (source et mise à jour de chaque fichier, stockage sur Egon, accord chiffré de Seb pour chaque rapatriement) ;
     contrat publié plus tard dans EXEMPLES-API-JEUX-V1.md → d'ici là, ne PAS coder contre la route : la SIMULER.
     Annoncé aussi : un contrat 1.6 pour les médias des jeux (visuels par type, empreintes, synchronisation).
  3. Revoir chaque écran avec la question « un novice saurait-il quoi faire ? » (déjà fait : extensions → types
     cochés d'office, plateforme devinée, toutes les plateformes proposées pour un émulateur).
- **✅ ESSAI RPCS3 RÉUSSI (03/10, Seb)** : Asura's Wrath décompressé par Frogtend (0.43.4) démarre dans RPCS3
  0.0.43-20192 directement depuis l'.iso déchiffré, à 60 i/s (écran d'installation des données du jeu). L'approche
  PS3 est VALIDÉE : .iso déchiffré non zippé. → Format PS3 du stock de Firehouse : .iso déchiffré. La pause est levée.
  Vu pendant l'essai, à mettre dans le lot « Prêt à jouer » : RPCS3 n'a AUCUNE manette réglée par Frogtend (pas de
  `config/input_configs/…`) → régler une manette XInput standard à l'installation ; l'installation du micrologiciel
  pose des questions (à rendre silencieuse si RPCS3 le permet : vérifier sa documentation) ; le PUP de Seb est ancien
  (Firehouse le fournira à jour, besoin 19) ; la 1re compilation PPU est longue (une seule fois : le dire avant).
  Corrigé localement, à livrer : « Sur ce PC » relu après l'installation d'un émulateur.
  Seb (03/10, après l'essai) : « ça fonctionne nickel ; il manque encore la gestion des mods, shaders, cheats, l'OSD »
  → pour RPCS3 (et les émulateurs récents) : cache de shaders, codes de triche (patches RPCS3), mods, affichage à
  l'écran (OSD : performances, menu) — à intégrer aux lots « Prêt à jouer » et « Triches et mods ».
- **✅ 0.44.0 « Prêt à jouer » (03/10, en autonomie)** : `preparerPourJouer` (src/lib/emulateurs/pret*.ts) appelé
  après un import, après l'installation d'un jeu de console et quand ▶ Jouer manque d'émulateur : choix seul de
  l'émulateur (déjà là > installable par Frogtend > par Firehouse ; recommandé d'abord ; sinon l'assistant), UN accord
  qui dit tout, installation sans autre question, cœur RetroArch sans question, manette réglée, retenue pour la
  console. RPCS3 (relevé dans son code) : `config\input_configs\global\Default.yml`, joueur 1 = manette XInput
  branchée (XInputGetState) sinon clavier, à chaque partie, seulement si le fichier porte la marque de Frogtend ;
  micrologiciel par `--headless --installfw` (essayé en vrai sur une copie neuve : 3,4 s, aucune fenêtre, version
  relue dans `dev_flash\vsh\etc\version.txt` + `liblv2.sprx`). Reste (besoin 19) : fichiers système fournis par
  Firehouse et installés d'office ; première compilation PPU annoncée mais pas précompilable (aucune option de RPCS3).
- **Contrat 1.6 de Firehouse (2.41.0, 03/10) : les médias des jeux.** `/catalogue` porte `images` (mises en avant
  par type : empreinte, largeur, hauteur, région), `medias_nb`, `medias_empreinte` ; `/jeu/{id}/medias` liste tout ;
  `/media/{id}/{type}?id=&largeur=` (100 à 1000, WebP). Sans largeur = ORIGINAL (1 à 13 Mo). **0.44.1** : Frogtend ne
  demande jamais l'original (affichage et copie hors ligne en 1 000 px ; essai réel : 56 Ko au lieu de 605 Ko).
  **Lot à venir « Médias »** : réserver la place au vrai ratio de la boîte (plus de saut à l'affichage), choisir le
  visuel (jaquette, boîte 3D, cartouche…) dans l'affichage de la ludothèque, logos et fonds pour Taodbox, galerie
  (captures, dos, disque) dans la fiche, garder hors ligne les visuels choisis. Firehouse (03/10) : un admin pourra
  mettre en avant, retirer ou ajouter des images ; chaque geste change `medias_empreinte` et `maj_le` (la synchro par
  `depuis` le voit) ; une image retirée disparaît de `/jeu/{id}/medias` → le lot « Médias » doit aussi RETIRER du
  cache (et de la copie hors ligne) une image qui n'est plus servie.
- **Traductions de fan (Seb, 04/10 : « oui, mais il faudra le préciser »)** : « [T-Fr by <groupe>] » = version
  française (juste après le français officiel, avant l'Europe), « [T-En by …] » = anglaise ; affiché « FR (trad.) »
  et « FR (traduction de fan) — …, Traduction française par <groupe> ». Fait (0.44.2).
- **LOT OSD — le menu en jeu universel (Seb, 04/10)** : « servira pour Frogtend et Taodbox » ; « manette ET clavier
  souris » ; « il doit être le MÊME pour tous [les émulateurs], seul le fond peut être différent en fonction des jeux ou
  systèmes, et certaines options bien sûr ». Principe (déjà celui du menu en jeu, lot 4 ter) : UNE fenêtre de
  Frogtend par-dessus le jeu, identique pour tous ; derrière, un « adaptateur » par émulateur traduit l'ordre choisi
  (pause, sauvegarde rapide, disque…). Une action qu'un émulateur ne sait pas faire n'apparaît pas.
  Étapes :
  1. Ouvrir le menu à la manette (combinaison réglable) en plus du clavier ; lire la manette pendant la partie
     (XInput, déjà utilisé pour RPCS3) ; retirer les menus propres aux émulateurs (combinaisons Select + Start de
     DuckStation/PCSX2, L3 + R3 de RetroArch) pour qu'il n'y ait qu'UN menu.
  2. Se déplacer dans le menu à la manette (croix/stick, A valider, B retour), au clavier et à la souris ; même menu
     en Taodbox (échelle ×2).
  3. Le fond : visuel du jeu (médias du contrat 1.6 : fond, capture, logo), sinon du système, sinon du skin.
  4. Adaptateurs manquants : RPCS3, Cemu, Eden, Xenia… (documentation de chacun d'abord).
  5. Options propres à certains émulateurs (affichage des performances, résolution…), dans le même menu.
- **(levée le 03/10) PAUSE jusqu'à l'essai de Seb (décision du 03/10)** : décompresser Asura's Wrath et le lancer dans RPCS3
  (docs/A-TESTER.md, « Décompresser pour jouer »). S'il démarre : approche validée, on reprend. Si RPCS3 refuse l'.iso
  (même à jour) : extraire le contenu de l'.iso (dossier PS3_GAME) au lieu de l'.iso, une livraison de plus. En
  attente derrière cet essai : DLC Xbox 360 (Xenia) et PS Vita (Vita3K), profils de manette par jeu, manettes
  PlayStation dans Dolphin.

**MAME vient de Firehouse (Seb, 02/10)** : ni l'émulateur MAME ni les ROM ne sont « ceux de Seb ». **Firehouse
fournira MAME à jour (avec ses mises à jour) et les packs de ROM**, au choix **avec ou sans CHD** (les images de
disques durs / CD de certains jeux, rangées dans un sous-dossier au nom du jeu). Conséquences :
- la version du romset doit correspondre à la version de MAME : Frogtend installe les deux ENSEMBLE depuis Firehouse
  et les met à jour ensemble (annoncer la taille avant ; un pack MAME fait des dizaines, avec CHD des centaines de Go) ;
- la liste MAME (clones, BIOS, statut) doit venir de Firehouse, pour la MÊME version (besoin API n° 15) ; la lecture du
  `MAME.xml` d'un LaunchBox (0.28.0) n'est qu'un dépannage en attendant ;
- le lancement passe par le MAME fourni, avec son `rompath` réglé sur le dossier du pack (et des CHD).

**A. Les fichiers du disque rejoindront Firehouse.** Les jeux trouvés par les imports locaux (ROM, MAME, DOS…) vont
probablement entrer dans le stock TÉLÉCHARGEABLE de Firehouse, avec même des **packs téléchargeables** (par exemple
une saga entière). Conséquences pour Frogtend :
- un jeu importé du disque et le même jeu chez Firehouse doivent pouvoir se **rapprocher** (même jeu, même version :
  plateforme + nom de fichier officiel / empreinte), sans doublon dans la ludothèque ;
- prévoir l'affichage et le téléchargement d'un **pack** (plusieurs jeux d'un coup : annoncer le nombre, les Go et la
  durée avant, comme toute opération de masse) — contrat à demander à Firehouse quand il sera prêt.

**B. Les succès, partout où c'est possible** : Steam, Epic, et **RetroAchievements** pour l'émulation.
- Dans la fiche d'un jeu : dire si la **version choisie** (la ROM, son empreinte) est **compatible RetroAchievements** ;
  sinon, quelle version l'est et **la demander** à Firehouse si elle y est disponible, ou **indiquer la version
  compatible comme manquante** si Firehouse ne l'a pas.
- À étudier d'abord (documentation officielle) : l'API de RetroAchievements (compte et clé de la personne, dans le
  coffre ; liste des empreintes reconnues par jeu), les succès Steam (API Web, clé déjà réglée par profil), Epic.
- **✅ 0.32.0** (`src-tauri/src/succes.rs`, `src/lib/succes/`) : ⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements (nom +
  clé d'API Web, VÉRIFIÉS par `API_GetUserProfile` avant d'être gardés ; clé dans le coffre, jamais dans un message ni
  le cache ; partie avec le profil). Empreintes selon « Game Identification » / rcheevos (en-têtes NES/FDS/Lynx/7800/
  SNES/PC Engine, ordre des octets N64, arcade = nom du fichier, ROM dans un .zip) ; numéros de console de
  `rc_consoles.h` ; liste d'une console (`API_GetGameList`, `h=1`) en cache une semaine (`cache\retroachievements`
  dans les données de Frogtend) ; panneau du jeu : « ✅ compatible », « ⚠ pas reconnue, mais <autre version> l'est »,
  ou « version compatible manquante : <nom officiel> → Demander à Firehouse » (`API_GetGameHashes`) ; progression
  (`API_GetGameInfoAndUserProgress`). Steam : x / y succès (`GetPlayerAchievements`). Essai réel (lecture seule) :
  Super Mario Bros (JU) (PRG 0) → `8e3630186e35d477231bf8fd50e54cdd`, l'empreinte sans en-tête connue de
  « Super Mario Bros. (Japan, USA) ». ~~jeux sur CD~~ **✅ 0.34.0** (`src-tauri/src/disque.rs`, logique de
  rcheevos `cdreader.c`/`hash_disc.c`) : lecture de la 1re piste (.cue/.bin, .ccd/.img, .iso, liste .m3u → 1er
  disque), taille de secteur devinée (synchro + « CD001 »), fichiers ISO 9660 ; Sega CD et Saturn (512 octets du
  secteur 0), PlayStation (nom du programme de SYSTEM.CNF + son contenu). Essai réel (lecture seule) : E:\Games\Sega CD
  → **56 empreintes sur 56**. Une version illisible (.chd) est dite « pas vérifiable », jamais « pas reconnue ».
  **✅ 0.35.0** : .chd lus (bibliothèque `chd` = chd-rs, Rust pur, BSD-3 : pistes des métadonnées CHT2/CHGD, 2448
  octets par secteur, pistes alignées sur 4, adresse absolue lue dans l'en-tête du secteur) ; Dreamcast (IP.BIN de la
  piste 3 + programme de démarrage, MIL-CD par la 1re piste de données) ; les CD Sega CD/Saturn/PlayStation en .chd
  passent aussi ; empreintes gardées en mémoire (fichier, taille, date). Essai réel (lecture seule) :
  E:\Games\Sega Dreamcast → **135 empreintes sur 135**, 0 erreur, ~0,7 s par jeu. **✅ 0.37.0** : 3DO (volume Opera +
  LaunchMe), ROM dans un .7z (un seul fichier), PC Engine SuperGrafx, GameCube et Wii par la bibliothèque `nod` 1.4
  (MIT/Apache : .iso, .rvz, .wia, .gcz, .wbfs, .ciso, lus comme un .iso brut, données Wii RECHIFFRÉES comme le disque
  d'origine) ; empreintes gardées sur le disque (`cache\retroachievements\empreintes.json`, par fichier/taille/date).
  Essais réels (lecture seule) : 3DO 200/200 (31 s), PC Engine .7z 455/455 (26 s), GameCube .rvz 81/81 (6 s), Wii .rvz
  99/99 (~30 s par jeu, une seule fois grâce au cache). **✅ 0.38.0** : PS2 (BOOT2/cdrom0:), PSP (.pbp entier, ou
  PARAM.SFO + EBOOT.BIN), Nintendo DS (en-tête, arm9, arm7, icône ; en-tête SuperCard ignoré), PC Engine CD (1re piste de
  données : en-tête du secteur 1 + programme, ou BOOT.BIN), PC-FX (plus grande piste de données ou piste 2), Neo Geo CD
  (les .PRG d'IPL.TXT) ; feuilles .cue à plusieurs pistes (toutes lues, piste choisie : n°, 1re de données, plus grande
  de données, dernière). **Aucun jeu de ces consoles sur le disque de Seb** : vérifié seulement par les tests (images
  fabriquées) — à confirmer avec de vrais jeux (Firehouse). **✅ 0.39.0** : PS3 (.iso/.chd : PS3_GAME\PARAM.SFO +
  USRDIR\EBOOT.BIN ; jeu en dossier : son EBOOT.BIN + le PARAM.SFO de son dossier), Jaguar CD (.cue à deux sessions,
  « REM SESSION 02 » : en-tête Atari dans la 1re piste de la 2e session, octets échangés ou non, cas « homebrew » par
  la piste 2), .cso (PSP compressé, lu bloc par bloc, `flate2`). Les .iso PS3 de Seb sont ZIPPÉS (78 zips de 1,5 Go
  et plus, un .iso chacun) : pas lisibles sans tout décompresser → le panneau dit « décompresse-la » (RPCS3 en a
  besoin aussi). Vérifié le 03/10 (lecture seule, dans les zips) : les **7 .iso PS3 sont DÉCHIFFRÉS** (EBOOT.BIN
  « SCE » et PARAM.SFO « PSF » lisibles dans la zone chiffrée d'origine ; README « decrypted ISO ») ; « Animaniacs »
  est un jeu **PS2** mal rangé ; 70 zips de DLC/avatars (.pkg + .rap) — idée : les installer dans RPCS3 (à décider avec
  Seb). **Toutes les consoles de RetroAchievements que Frogtend peut rencontrer sont couvertes** (sauf
  Wii U : pas de succès RetroAchievements) ;
  ~~brancher le compte dans les émulateurs~~ **✅ 0.33.0** : « 🎮 Connecter mes émulateurs » (mot de passe UNE fois →
  jeton `login2` comme rcheevos, au coffre ; mot de passe jamais gardé) ; à chaque partie, le compte DU PROFIL QUI JOUE :
  RetroArch (`cheevos_*` dans le fichier `--appendconfig` du profil), PCSX2 (`[Achievements]` + jeton dans
  `inis\secrets.ini`, jamais copié dans les sauvegardes de config), DuckStation (jeton chiffré par lui → connexion
  faite une fois DANS DuckStation, gardée par profil dans `<émulateur>\Profils\<profil>\cheevos-duckstation.json` et
  remise à chaque partie) ; un profil sans compte : succès coupés (jamais le compte d'un autre). Mode hardcore : laissé
  au réglage de l'émulateur ;
  **Epic** : pas d'API publique de succès, et **GOG Galaxy ne les synchronise pas** (vérifié le 02/10 sur une copie de
  sa base : succès GOG 557 jeux, Steam 47, Xbox 5, EA 1, Epic 0) → **✅ 0.36.0** : succès des jeux importés par Galaxy
  (GOG, Xbox, EA, Steam) lus dans `UserAchievements`, affichés « x / y (GOG Galaxy) » ; Epic reste sans succès ; demander à
  Firehouse une version manquante par son nom/empreinte (besoin API à écrire quand le cas se présente).

**C. Une fiche par jeu et par système, plusieurs versions de ROM.** Sur un même système, un jeu = UNE fiche ; ses
ROM (régions, révisions) en sont les **versions**, présentées dans cet **ordre de préférence : fr, puis eu, puis us
ou en, puis les autres**. Conséquence : l'import local (0.27.0) crée aujourd'hui une ligne par fichier ; il faudra
**regrouper** les versions d'un même jeu (titre nettoyé + système) sous une seule fiche, la version préférée étant
lancée par défaut, les autres au choix (« Jouer avec… »).
**✅ 0.31.0** : les étiquettes (No-Intro, Redump, TOSEC, GoodTools) donnent la région (fr : France/Fr/F ; eu : Europe/E/
langues européennes/pays d'Europe ; us/en : USA/U/World/En ; autres) et la qualité ([!] d'abord, [a] [o] [h] [t] [b],
bêta/proto en dernier) ; les disques d'une même version restent ensemble ; import regroupé par (système, titre
nettoyé), une version d'une autre région s'ajoute à la fiche existante sans changer celle lancée ; fichiers déjà
importés jamais en double (y compris ceux importés un par un en 0.27–0.30). ▶ Jouer lance la version préférée, « Jouer
avec… » propose les versions (pour cette partie), ⚙ Gérer le jeu ▸ 📀 Version la change d'habitude. Essai réel
(lecture seule) : E:\Games\NES, 1 086 fichiers → 828 fiches.

**Icônes des boutiques sur les pastilles** (✅ Seb 19/11, « les deux ») : à la place du texte « Steam », « Epic »… sur
les pastilles des jeux, une petite icône : (1) celle du lanceur INSTALLÉ sur ce PC, lue par Windows dans son programme
(rien n'est embarqué dans Frogtend, jamais un logo de marque copié) ; (2) en secours, celle servie par Firehouse
(BESOINS-API n° 55) ; (3) le texte en dernier recours. ✅ Fait en 0.213.0 pour (1) et (3) (module
`icones_lanceurs.rs` : Steam, Epic, GOG, Ubisoft, EA relevés sur Venkman ; Amazon et Battle.net non essayés) ; (2) attend
Firehouse (point d'entrée `iconeFirehouse` dans `src/lib/boutiques/icones.svelte.ts`). ✅ Seb 19/11 : le DISQUE a une icône dessinée par
Frogtend (un disque dur, couleur du thème) ; FIREHOUSE a son logo (celui que Seb utilise, une marque d'un tiers) :
EXCEPTION décidée par Seb (« si Sony veut nous faire un procès on avisera, c'est ma décision ») — livré dans
l'application ET gardé dans le dépôt (`static/icones/firehouse.png`, 64 px ; l'original `docs/logo/FireHouse.png`) —
Seb 19/11 : « je me fiche qu'il soit dans le dépôt », l'application n'est pas destinée au public, ne sert à rien sans
Firehouse, et le dépôt repassera en privé à la fin du développement ; absent d'une fabrication, la pastille écrit
« Firehouse ». Cette exception
ne vaut que pour ce logo : la règle « jamais un logo de marque copié » reste pour tout le reste.

**Nouveau lanceur Epic (relevé du 10/12 sur Venkman, à corriger AVANT les essais des tables)** : la mise à jour
d'Epic du 10/12 (lanceur « eglv2 », version 0.133.0) remplace TOUT ce que Frogtend lisait : plus de
`HKLM\SOFTWARE\Epic Games\EpicGamesLauncher` (AppDataPath est désormais dans HKCU :
`%LOCALAPPDATA%\com.epicgames.eglv2`), plus de `C:\ProgramData\Epic\EpicGamesLauncher` (ni Manifests, ni Pending,
ni LauncherInstalled.dat, ni catcache.bin), programme dans `%LOCALAPPDATA%\Epic Games\Launcher`. Nouvelles sources :
`installations.jsonl` (une ligne d'en-tête puis une ligne par installation : `complete`, `dir`, `namespace`, `itemId`,
`artifactId` = l'ancien AppName, `launchExecutable`, `parentInstallationId` pour un DLC, `pendingVersion` en cours),
`download\queue.json` (`operations[]` : `app_id.appName`, `kind: Install`, `state: Active`, `dir`,
`expected_bytes`), `cache\prod\catalog-cache.json`. Le lien `com.epicgames.launcher://` marche toujours. Frogtend
doit lire les DEUX formats (les autres PC de la famille gardent peut-être l'ancien lanceur). ✅ Fait en 0.258.1 (suites dans IDEES).

**Stick droit = défilement (✅ Seb 12/12, après les essais des tables)** : partout où la manette pilote (Taodbox,
fenêtres maison, menu en jeu), le stick DROIT fait défiler la page ou la fenêtre, pour atteindre ce qui n'a pas de
bouton (le haut d'une page). Petite version à part, AVANT l'étape 2 des tables (menu en jeu). ✅ Fait en 0.259.0.

**Les PDF et archives des documents s'ouvrent DANS Frogtend (✅ Seb 12/12)** : « il faut pouvoir ouvrir les pdf depuis
Frogtend et, dans des cas comme celui-ci ou deux manuels dispo, laisser choisir ». Une annexe-fichier (manuel,
solution…) en archive (.7z/.zip…) est décompressée une fois à côté du jeu ; un PDF s'affiche dans un lecteur maison
pilotable à la manette (menu en jeu, canapé, bureau) ; un .txt se lit comme une annexe texte ; plusieurs documents
dans l'archive : Frogtend laisse choisir. Jamais un programme externe ouvert depuis le menu en jeu. Lot 0.260.0,
AVANT l'étape 2 des tables Cheat Engine. ✅ Fait en 0.260.0.

## Personnalisation (« beaucoup d'éléments modifiables »)

Les couleurs appartiennent aux skins : on ne crée jamais de couleur hors de ceux de Firehouse. Tout le reste se règle
dans l'interface, par profil, avec un bouton « Revenir au réglage d'origine » :

- **Apparence** : le skin (parmi ceux de Firehouse, avec l'option de l'enregistrer dans Firehouse), la taille du
  texte (échelle globale), la densité (compacte ou aérée), les animations (activées ou réduites), le fond vidéo du
  skin `firehouse` (oui ou non).
- **Ludothèque** : l'affichage (grille de jaquettes ou liste), la taille des jaquettes, les informations montrées sur
  une carte (titre, année, plateforme, genres…), le tri par défaut, les filtres mémorisés, l'ordre et la visibilité
  des plateformes dans la barre latérale.
- **Fiche jeu** : les blocs affichés et leur ordre (résumé, versions, annexes, informations…).
- **Commandes** : les raccourcis clavier et les boutons de la manette, réaffectables.
- **Taodbox** : l'échelle (×2 proposé en 1080p), la marge de sécurité de la télé, l'écran d'accueil.
- **Chemins et réseau** : l'adresse de Firehouse, les dossiers de jeux (voir ci-dessous), les plafonds de
  téléchargement.

### Les emplacements de jeux, par système (Seb, 29/09)

Une collection peut être énorme et répartie sur plusieurs disques :
- chaque système (SNES, PC, MS-DOS…) a **un ou plusieurs emplacements**, dans l'ordre de préférence ;
- un emplacement **par défaut** sert aux systèmes qui n'en ont pas ;
- à l'installation, Frogtend **propose** le premier emplacement du système qui a assez de place. La taille nécessaire
  et la place libre sont affichées, on peut en choisir un autre, et rien ne s'écrit sans accord ;
- chaque jeu installé retient son emplacement. Un disque débranché ou un partage réseau absent est **signalé** (« Disque
  introuvable : E:\Jeux »), jamais interprété comme une désinstallation ;
- ajouter un emplacement ne lance pas de parcours du disque. Un parcours à la recherche de jeux déjà présents serait
  une opération de masse : il est annoncé et chiffré avant d'être lancé.

Les emplacements sont **propres au PC**, pas au profil, puisque les disques appartiennent à la machine.

## Décision de Seb du 02/01/2027 : moins d'avertissements aussi pour Cheat Engine

- Il a répondu « oui si possible pour moins d'avertissement ». Comme pour les mods depuis le 30/12, un jeu dont on ne
  sait pas s'il se joue en ligne ne montre plus la fenêtre « ⚠ Risque de bannissement » avant de brancher Cheat Engine :
  une simple note ℹ s'affiche, sans bloquer. La fenêtre reste pour un jeu connu pour se jouer en ligne ou pour un jeu
  qui a un anti-triche. Les trainers n'avaient pas de fenêtre pour un jeu inconnu : ils ne changent pas. (0.294.0)
- Epic au canapé : Seb a récupéré le jeu du 31/12 autrement. L'essai à la manette attend le prochain jeu offert.

## Contrat jeux 1.82 : `jeu_id` (annoncé le 31/12, LIVRÉ par Firehouse 4.169.0 le 31/12 à 23:38 ; accord de Seb)

> Texte complet : `docs/frogtend/PROJET-CONTRAT-1.82-NOTRE-BASE.md`, à lire par l'API docs. Le résumé suit.
> - `jeu_id` est servi dans chaque ligne du catalogue, dans `/jeu/{media_id}` (`jeu.jeu_id`), dans `/base/{launchbox_id}`
>   et dans `/identifier` (résultats et candidats). Il suit les fusions de jeux.
> - Nouvelles routes : `GET /base/jeu/{jeu_id}` et `/base/jeu/{jeu_id}/media/{type}`. Un numéro absorbé par une fusion
>   répond le jeu gardé, avec `renvoi_de` (l'ancien numéro). Un numéro inconnu, annulé ou caché répond le même 404.
> - `POST /demandes {jeu_id}` :
>   - si le jeu a un numéro LaunchBox, la demande suit le chemin habituel ;
>   - si une fiche visible existe déjà, la réponse est `{ok:false, deja:true, media_id}` ;
>   - sans numéro LaunchBox ni fiche, la réponse est 400 ;
>   - si le jeu est caché ou absent, la réponse est un 403 neutre.
> - `POST /nexus/demandes` accepte aussi `jeu_id` : 404 si le jeu est caché, 400 si ce n'est pas un nombre.
> - Les anciennes clés restent acceptées, sans date de retrait.
> - ⚠ Il faudra UNE synchronisation complète du catalogue (sans `depuis`) à la mise à jour de Frogtend. Sans elle, les
>   lignes qui n'ont pas changé n'apporteront jamais leur `jeu_id`.

- Le `jeu_id` de la base de Firehouse devient la clé stable d'un jeu. Il sera servi partout, avec une nouvelle
  route `GET /base/jeu/{jeu_id}` qui répond 404 de la même façon partout.
- `launchbox_id` reste servi comme alias, mais il peut valoir null. Les anciens appels qui passent par
  `launchbox_id` restent acceptés pendant la transition.
- Ce qu'il faudra faire dans Frogtend à la livraison :
  - garder `jeu_id` comme clé ;
  - pour l'identification d'un jeu importé, utiliser `/base/jeu/{jeu_id}` quand il n'y a pas de `launchbox_id` (un « exact » sans `launchbox_id` est ignoré aujourd'hui) ;
  - demander un jeu sans `launchbox_id` : `POST /demandes` et `/nexus/demandes` accepteront `{jeu_id}` ou `{launchbox_id}`, l'un ou l'autre suffit (Firehouse l'a confirmé le 31/12).

## Questions ouvertes pour Seb

- (la liste « Personnalisation » est validée le 29/09)
- ✅ Répondu le 02/10 (voir les lots 8 et 9). *Questions d'origine :*
- **Lot 8 (mods, triches, outils), avant de commencer (01/10)** :
  1. Nexus Mods : as-tu une **clé d'API** Nexus (compte Nexus ▸ API) ? Elle irait dans le coffre de Windows.
  2. **Cheat Engine** : Frogtend peut-il l'installer (programme tiers, avec installeur) dans le dossier des
     émulateurs, sur ton accord à chaque fois ? (Attention : son installeur officiel propose des logiciels en plus.)
  3. **Triches des consoles** : télécharger la base officielle de libretro (codes pour RetroArch, sur accord, une
     fois) et proposer les codes dans le menu en jeu ?
  4. **Mods qui modifient le jeu** : toujours une copie de sauvegarde du jeu avant ? (proposé : oui, des fichiers
     touchés seulement).
- **Lot 9 (jeux gratuits des boutiques)** : il touche à tes **comptes** Epic, Amazon, Xbox, PlayStation (brief :
  à annoncer avant). Lesquels veux-tu en premier ? Accepte-tu que Frogtend t'ouvre la page de connexion officielle
  de chaque boutique (jamais de mot de passe saisi dans Frogtend) ?
