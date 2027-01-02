# Notes de version de Frogtend

## 0.294.0 (en préparation)

- **Cheat Engine : moins d'avertissements** (ta réponse du 02/01) : quand Frogtend ne sait pas si un jeu se joue en
  ligne, plus de fenêtre « ⚠ Risque de bannissement » avant de brancher Cheat Engine. Une petite note ℹ s'affiche sans
  rien bloquer. La fenêtre reste pour un jeu qui se joue en ligne ou qui a un anti-triche. Les trainers, eux,
  n'avaient déjà pas de fenêtre dans ce cas.
- **Vérification Steam : Frogtend voit enfin quand Steam a fini** (ton essai KH) : Steam n'écrit pas la vérification là
  où Frogtend la cherchait, d'où l'attente sans fin et le « Confirmer quand même ». Frogtend lit maintenant le journal
  de Steam (seulement les lignes écrites après ton clic, et seulement pour ce jeu) : « ⏳ Steam vérifie… » puis
  « ✅ Steam a fini » tout seul. Une vérification ratée n'est jamais prise pour une réussite. La confirmation par toi
  reste possible après 10 minutes, comme avant.
- **« 🗑 Retirer » sur la carte d'un mod gardé posé** (ta remarque sur « MP Cost Reduction ») : le même retrait que dans
  « 🧩 Installés » (accord, parties mises à l'abri), au bureau et dans Taodbox.
- **« 📦 Installer les deux » sur la ligne du pack** (tu ne le trouvais pas) : « ⭐ Conseillé (admins) » porte
  directement ce bouton dans la liste des packs, à la place de « Installer ce pack ». Pour l'installer seul, ouvre sa
  fiche : « 📦 Installer ce pack seul ». Même chose dans Taodbox.
- **L'avertissement antivirus d'un outil n'est dit qu'une fois** : l'accord d'un script KH ne redit plus « un
  antivirus peut signaler le fichier de LuaBackend » quand LuaBackend est déjà installé. Il reste dit quand l'outil
  est à installer.
- **Jeu offert GOG : le bouton sous le jeu** (ta remarque) : « 🎁 Récupérer » est maintenant sous la carte du jeu
  offert, et devient « ✅ Dans ta bibliothèque » une fois le jeu pris (Frogtend s'en souvient). Quand GOG n'offre
  rien, il n'y a pas de bouton. Même chose dans Taodbox.
- **Epic : « 🎁 Tout obtenir » n'est plus vert quand tout est déjà pris** : il reste là, mais n'est mis en avant que
  s'il reste un jeu à obtenir.

## 0.293.1

- **Un script déjà dans tes scripts, identique, est repris tel quel** (ton essai de « 100% Drop Rate ») : Frogtend
  refusait de l'installer parce qu'un fichier du même nom était déjà là — c'était exactement le même, octet pour octet.
  Il est maintenant noté comme installé sans rien réécrire, et le retirer depuis Frogtend ne l'effacera jamais (il
  était à toi avant). Un fichier du même nom mais différent reste, lui, laissé tel quel, avec un refus.

## 0.293.0

- **« 📦 Installer les deux » apparaît enfin** (ton essai de Kingdom Hearts) : la liste des packs gardée par une
  version précédente de Frogtend, qui ne lisait pas encore le lien entre « ⭐ Conseillé (admins) » et « ⭐ Conseillé »,
  était confirmée telle quelle par Firehouse à chaque ouverture (« rien n'a changé »), et le bouton ne venait jamais.
  Désormais une liste, une page de mods ou le registre des outils gardés par une autre version sont relus en entier
  une fois après une mise à jour.
- **Tes parties d'abord, sans faux échec** (ton essai de Kingdom Hearts) : en installant un mod d'un jeu Steam, la
  fenêtre « 🛟 Tes parties d'abord » disait « Un abri de ce jeu vient d'être fait : réessaie dans une seconde », et le
  mod ne se posait pas — deux mises à l'abri (tes parties, puis celles du nuage Steam) tombaient dans la même seconde.
  Désormais la seconde prend simplement le nom suivant : les deux abris sont faits, aucun n'en écrase un autre, et
  chaque copie reste vérifiée fichier par fichier.
- **Les scripts et les patchs de Kingdom Hearts s'installent** (ton essai de « 100% Drop Rate ») : après ton oui,
  Frogtend répondait « Ce mod s'installera dans une prochaine version », car son téléchargement n'acceptait que les
  archives. Il prend maintenant un script ou un patch quand Firehouse le sert bien comme tel.

## 0.292.0

- **« 📦 Gardés par Firehouse » replié** (remarque de Seb) : la section ne repousse plus les filtres (Recommandés,
  Essentiels, Tous) tout en bas. Une seule ligne « 📦 Gardés par Firehouse (19) ▾ » : un clic, ou A à la manette, la
  déplie ; Échap ou B la replie quand tu es dedans. Frogtend s'en souvient pour ce jeu jusqu'à sa fermeture. Pendant une
  installation ou une vérification en cours, elle reste ouverte.
- **Moins d'avertissements de bannissement** (Seb : « perturbant pour les débutants ») : quand Frogtend ne sait pas si un
  jeu se joue en ligne, plus de fenêtre « ⚠ Risque de bannissement » avant d'installer un mod, un pack ou un mod gardé
  par Firehouse : une simple ligne « ℹ » dans l'accord. La fenêtre reste pour un jeu qui se joue en ligne. Cheat Engine
  et les trainers ne changent pas (en attente de ta réponse).
- **« 📦 Installer les deux »** (ta décision, besoin 97, Firehouse 4.160.0) : sur un pack qui en complète un autre
  (« ⭐ Conseillé (admins) » → « ⭐ Conseillé »), un bouton pose les deux packs avec UN seul accord, la taille totale
  comprise. Si deux mods des deux packs ne vont pas ensemble, Frogtend te montre les deux et la raison, et tu choisis
  celui que tu gardes, à chaque fois. Au bureau et dans Taodbox (croix, A).
- **Jeu offert GOG réparé** (ton essai d'Anna's Quest) : GOG a refait son site, et Frogtend croyait ton compte
  déconnecté (il t'ouvrait la page d'accueil de GOG). Il lit maintenant la connexion comme pour tes jeux GOG. La
  récupération automatique ne part plus que si Firehouse annonce un jeu offert GOG en cours : jamais de fenêtre GOG
  qui s'ouvre toute seule un jour sans jeu offert.
- **Patchs KH : tes fichiers d'origine reconnus par Firehouse** (besoin 96, ton accord du 30/12) : après une
  vérification de Steam vue en entier, Frogtend envoie à Firehouse les empreintes de tes fichiers d'origine (noms,
  tailles, empreintes ; un numéro tiré au hasard pour le PC, jamais un chemin ni un nom). Sur un autre PC, des fichiers
  identiques octet pour octet n'ont plus besoin de « Vérifier l'intégrité ». Dans le doute, rien ne change. (Toujours
  fermé jusqu'à notre essai des patchs.)

## 0.291.0 — 🧩 Patchs Kingdom Hearts et scripts LuaBackend, prêts pour l'essai (contrat 1.79, parties B et C)

- **Encore fermé** : rien ne s'installe tant que Firehouse ne sert pas KHPCPatchManager et LuaBackend, ce qu'il ne fera
  qu'après un premier essai fait avec Seb (Kingdom Hearts à réinstaller d'abord).
- Les patchs de ton lot (voix VF, textures HD…) se poseront par KHPCPatchManager, lancé par Frogtend lui-même. Avant :
  l'accord dit la taille, la place disque (copie d'origine comprise) et la durée ; Frogtend te demande de faire vérifier
  les fichiers du jeu par Steam (il suit la vérification et passe seul à la suite), puis garde une copie d'origine des
  fichiers que les patchs modifient. Il ne croit pas le « Done! » de l'outil : il vérifie lui-même chaque fichier.
  Au moindre échec, les fichiers d'origine reviennent. Retirer le dernier patch remet le jeu d'origine.
- Les scripts `.lua` se posent un par un dans le dossier des scripts du jeu ; un LuaBackend déjà posé à la main et
  identique est repris tel quel (jamais effacé), un script à toi n'est jamais touché.
- Tes parties sont mises à l'abri avant chaque geste ; une coupure de courant est rattrapée au démarrage suivant.
- Téléchargement suivi (octets, débit, temps restant) avec « Annuler » ; au bureau comme au canapé.
- Corrigé pour tous les mods : un dossier marqué « ne jamais écraser » protège maintenant tout ce qu'il contient.

## 0.290.0 — 📦 Les mods de ton lot Kingdom Hearts, gardés par Firehouse (contrat 1.79, partie D)

- Dans l'écran des mods d'un jeu de la collection (ex. KH II Final Mix ▸ Recommandés), une nouvelle section
  « 📦 Gardés par Firehouse » montre les mods de ton lot que Firehouse garde pour toi : nom, version, sorte, taille.
- Les archives se poseront dès que Firehouse saura où les mettre pour ce jeu ; pour l'instant Frogtend le dit
  honnêtement (« Impossible de le dire avant d'avoir vu les fichiers du mod. »). Les patchs Kingdom Hearts et les
  scripts affichent « 🕓 Ce mod s'installera dans une prochaine version de Frogtend. », sans bouton.
- Quand une version plus récente existe sur Nexus Mods (choisie par un administrateur), « ⬆ Prendre la nouvelle
  version » ouvre l'accord habituel, avec la taille ; rien ne se télécharge avant ton oui.
- Un mod réservé aux adultes reste dans le dossier de ton profil ; la liste commune du PC n'en montre jamais le nom
  (« Mod réservé »), et c'est désormais vrai aussi, dans le doute, pour les mods Nexus.
- Au bureau comme au canapé ; hors ligne, la dernière liste reste visible, sans pose possible.
- 🛒 Boutiques : après « Obtenir », la sélection passe au jeu suivant (ou à « Tout obtenir ») au lieu de se perdre,
  au bureau comme à la manette.

## 0.289.1 — 🧊 Frogtend ne peut plus se figer en ouvrant deux fois la même fiche

- Un défaut rare pouvait figer une partie de Frogtend pour toujours : ouvrir la fiche d'un jeu pendant que Frogtend
  signalait encore son moteur à Firehouse (ou cherchait l'emplacement de ses parties, ou les mettait à l'abri). Il
  avait figé trois livraisons ; il est corrigé à la racine, avec un test.
- Même famille de défaut dans le menu en jeu : appuyer deux fois très vite sur « sauvegarde rapide » pouvait laisser
  une 3e action (chargement, triche) chevaucher la sauvegarde en cours. Corrigé : une seule à la fois, vraiment.
- Une livraison dont un test se fige s'arrête maintenant toute seule en disant lequel.

## 0.289.0 — 🎮 Une fiche, plusieurs jeux : les collections Kingdom Hearts (contrat 1.79, partie A)

- Une fiche comme **Kingdom Hearts HD 1.5+2.5 ReMIX** contient quatre jeux (Final Mix, Re:Chain of Memories, II Final
  Mix, Birth by Sleep). L'écran des mods demande maintenant « 🎮 Quel jeu de la collection ? » : chaque jeu a ses
  propres mods, ses packs, son trainer et sa demande à Firehouse. Frogtend ne choisit jamais à ta place ; ton choix
  est gardé pour ton profil (chaque personne choisit le sien). Au bureau comme au canapé (croix puis A).
- Un jeu simple (Arkham Knight, Skyrim…) ne change pas : aucune question.
- Demander les mods d'un jeu de la collection ne touche que ce jeu ; le programme lancé et la version du jeu restent
  ceux du jeu principal de la collection.
- Corrigé au passage : un ancien réglage « trainer avec le jeu » ne peut plus lancer le trainer d'un autre jeu Nexus.
- Les mods de ton lot Kingdom Hearts (gardés par Firehouse) et les patchs KH viendront dans une prochaine version.

## 0.288.0 — 🧰 Frogtend lance lui-même BodySlide, et installe UE4SS (contrat 1.77)

- **Encore éteint** : ces deux outils ne seront proposés qu'après un essai fait avec Seb (Firehouse les ouvre ensuite).
- **BodySlide** (corps et tenues des mods de Skyrim) : après la pose d'un mod qui le demande, Frogtend règle BodySlide
  puis le lance tout seul (une fenêtre s'ouvre quelques instants sur l'écran du PC : n'y touche pas). Il vérifie dans
  le journal de BodySlide que tout a été construit. Au moindre doute, il défait ce que BodySlide a fait et dit
  « posé, à activer », jamais « réussi ». L'accord dit d'avance la fenêtre, la durée maximale et la place des copies.
- Les fichiers que BodySlide réécrit sont copiés avant ; au retrait du mod, les originaux reviennent. Un retrait qui
  ferait revenir un mauvais fichier (un autre mod a reconstruit par-dessus) est refusé, avec la raison.
- Frogtend ne lance BodySlide que s'il est exactement celui qu'il a posé (empreinte vérifiée juste avant), sans aucun
  autre programme ajouté dans son dossier, jamais avec les droits administrateur, et jamais si Frogtend lui-même tourne
  en administrateur. Une coupure de courant pendant la construction est rattrapée à la prochaine opération sur les mods.
- **UE4SS pour Palworld** : Frogtend sait l'installer à sa place (dossier du programme du jeu), et refuse s'il y a
  déjà un UE4SS ou un fichier du même nom qui ne vient pas de lui.
- Nouveau réglage typé « valeur XML » (fichier de réglage d'un outil), avec copie avant et remise au retrait.

## 0.287.1 — 🎮 Le bouton A coche les cases au canapé

- Dans Taodbox, le bouton A de la manette ne cochait ni ne décochait une case (par exemple « Les obtenir tout seul »
  sur la page 🛒 Boutiques). Il la coche ou la décoche maintenant, comme un clic de souris. Vaut pour toutes les cases
  du canapé.

## 0.287.0 — 🛒 Une carte par boutique, au bureau et au canapé

- La page 🛒 Boutiques est rangée en **une carte par boutique** : Epic Games, PlayStation Plus, Amazon Prime, Steam,
  GOG. Chacune montre son état de connexion, ses boutons et ses jeux offerts. Epic a enfin sa propre carte (ses jeux
  étaient sous le titre général « Jeux offerts »). La date de la liste de Firehouse est en haut de la page, car elle
  vaut pour toutes les boutiques. Chez GOG, le jeu offert, « Récupérer » et sa case sont ensemble, avant les comptes.
- **Au canapé** (Taodbox) : le bouton « 🎁 Offres Prime » de la barre devient « 🛒 Boutiques ». La page montre Epic,
  PS Plus, Amazon Prime et GOG, à la manette : voir les jeux offerts, « Obtenir », « Ajouter », « Récupérer », et les
  cases « tout seul ». Les connexions aux comptes se font au bureau.
- Au canapé, aucune fenêtre de boutique ne s'ouvre : si une boutique demande quelque chose (connexion, vérification),
  Frogtend ferme sa page et te dit de finir au bureau.
- PS Plus : un jeu ajouté reste « ✅ Dans ta bibliothèque » après une mise à jour ou un redémarrage (il était oublié).

## 0.286.1 — 🎮 PS Plus : plus de « Connecté » à tort

- Après « Ajouter » sous un jeu PS Plus, Frogtend pouvait afficher « Connecté à PlayStation » alors que tu ne l'étais
  pas (la barre du Store se dessine tard). Il attend maintenant cette barre avant de juger, et une fiche sans bouton
  ne compte plus comme une connexion. Le message dit alors « Es-tu connecté ? » et te renvoie à « Se connecter à
  PlayStation ».

## 0.286.0 — 🎁 Les jeux offerts viennent de Firehouse

- La liste des jeux offerts (Epic, GOG, PS Plus) est maintenant relevée par Firehouse toutes les deux heures (et à
  17 h 05 pendant les fêtes) : plus fiable, et elle reste affichée hors ligne (« liste du … »). Les jeux mystère et
  les offres à venir d'Epic s'affichent à part.
- PS Plus : Frogtend lisait par erreur une page de promotions PAYANTES (aucun achat n'était possible : il ne clique que
  sur « Ajouter à la bibliothèque »). Il montre maintenant les VRAIS jeux du mois, avec « Ajouter les jeux du mois »
  ET un bouton « Ajouter » sous chaque jeu. L'ajout automatique est retiré jusqu'après la bêta.
- Amazon Prime (Luna) : une question te demande si tu veux partager avec Firehouse la liste des offres Prime (titres,
  images, dates, liens ; rien de ton compte), pour toute la famille. Sans ton oui, rien n'est envoyé.
- Des messages plus justes quand il n'y a rien à afficher (« Pas de jeu offert Epic en ce moment »).
- Les versions de Frogtend se construisent maintenant deux fois plus vite.

## 0.285.0 — 🔑 Epic : Frogtend confirme ton compte tout seul, pour de vrai

- Grâce au relevé du 29/12, Frogtend connaît maintenant la vraie carte de ton compte sur la page « Ravis de vous
  retrouver » d'Epic. Quand Epic demande de confirmer ton compte, Frogtend clique dessus tout seul, sans mot de passe
  et sans rien lire de ton compte.
- Il ne clique que si la carte a exactement la forme relevée et qu'elle est la seule chose cliquable à cet endroit.
  Jamais « Utiliser un autre compte », « Gérer les comptes » ni un « Continuer… ».
- Si Epic t'envoie ensuite sur sa boutique sans t'avoir reconnecté, Frogtend clique une fois sur « Sign in »
  (ta décision du 29/12). Il ne se dit « connecté » que si Epic a vraiment ouvert ta session.
- Si ça n'a pas pris, un seul message te le dit clairement et te renvoie à « Confirmer mon compte Epic ». L'essai dure
  deux minutes au plus, jamais pendant une partie ni dans Taodbox.

## 0.284.0 — 🔑 Epic : Frogtend apprend la vraie page de confirmation

- Le premier essai réel de la confirmation automatique (27/12) n'a rien cliqué : la page d'Epic n'a pas la forme que
  Frogtend attendait. Il s'est arrêté sans rien toucher et t'a dit d'utiliser « Confirmer mon compte Epic » : c'était
  le bon comportement.
- À la prochaine demande d'Epic, Frogtend relève la FORME de la page (quels éléments, lesquels sont cliquables), sans
  jamais lire ton nom ni ton adresse. C'est ce relevé qui permettra de faire marcher le clic à la version suivante.
- En attendant, Frogtend ne clique sur rien : il te renvoie au bouton « Confirmer mon compte Epic », comme ce soir.
  Les gardes du futur clic sont aussi renforcées (jamais un « Continuer… », jamais un bouton d'envoi).
- Quand Frogtend découvre qu'Epic demande une confirmation, il s'en occupe 2 minutes plus tard, au lieu d'attendre
  une demi-heure.

## 0.283.0 — 🎮 Steam : la mise à jour de tes jeux remarche

- Depuis la mi-décembre, « Mettre à jour mes jeux Steam » échouait (« Steam a changé sa page ») : Steam a cessé de
  donner à ses pages le laissez-passer qui permettait de lire ta liste de jeux. Frogtend le reprend maintenant dans
  ta connexion à Steam (un seul cookie, gardé en mémoire, jamais écrit ni affiché). Ni mot de passe ni clé d'API.
- Les nouveaux jeux de ton compte Steam entrent de nouveau dans ta ludothèque. Ceux qui y étaient déjà n'ont jamais
  bougé.
- Si Steam refusait quand même de donner la liste, Frogtend le dit clairement, sans te demander de te reconnecter
  pour rien.

## 0.282.0 — 🔑 Epic : la confirmation du compte se fait toute seule

- Quand Epic demande de confirmer ton compte (environ toutes les 8 heures), Frogtend le fait maintenant tout seul,
  si la case « Les obtenir tout seul » d'Epic est cochée : il ouvre la page d'Epic en coulisse, attend qu'elle soit
  chargée, marque une courte pause, puis clique sur ta carte de compte. Rien ne s'affiche à l'écran.
- Il ne clique que sur la page exacte qu'Epic montre d'habitude (« Ravis de vous retrouver », une seule carte de
  compte). Il ne lit jamais ni ton nom ni ton adresse, et ne tape jamais rien.
- Au moindre doute (mot de passe ou captcha demandé, plusieurs comptes, page différente), il ne clique pas et te le
  dit une seule fois ; le bouton « 🔑 Confirmer mon compte Epic » reste là. Après deux essais sans succès, il arrête
  de le faire tout seul jusqu'à ce que tu te sois reconnecté toi-même une fois.
- Une réussite ne fait pas de message : une petite ligne grise dans le bloc Epic de 🛒 Boutiques le dit, et les jeux
  offerts en attente partent juste après.
- Jamais pendant une partie ni dans Taodbox. Pendant l'essai (une minute et demie au plus), 🛒 Boutiques l'indique.

## 0.281.0 — 🔑 Epic : un état honnête et « Confirmer mon compte Epic »

- Epic garde ta connexion environ 8 heures. Ensuite, il ne redemande pas ton mot de passe : il demande seulement de
  confirmer ton compte (en général, un clic sur « Continuer »). Frogtend le dit maintenant clairement dans
  🛒 Boutiques, une seule fois par expiration, et ne t'affiche plus jamais « connecté » à tort.
- Nouveau bouton « 🔑 Confirmer mon compte Epic » : il ouvre la page d'Epic, tu cliques « Continuer », c'est tout.
  Il apparaît aussi quand un « Obtenir » ou « Tout obtenir » tombe sur une connexion expirée.
- Juste après ta confirmation, les jeux Epic en attente sont récupérés tout seuls (si la case « Les obtenir tout
  seul » est cochée), sans attendre le lendemain.
- Quand Frogtend vérifie ton compte (30 secondes au plus), le bouton le dit (« ⏳ Vérification du compte… ») et le
  jeu demandé est obtenu juste après.
- Corrigé : deux vérifications du compte Epic pouvaient se croiser ; l'une des deux bloquait alors les suivantes pour
  6 heures et Frogtend ne disait pas que la connexion avait expiré (c'est ce qui s'était passé le 26/12).
- Préparation du clic automatique sur « Continuer » (prochaine version) : à la prochaine expiration, Frogtend regarde
  une fois, en coulisse, la forme de la page de confirmation d'Epic. Il ne clique sur rien, ne lit rien de ton
  compte, et seulement si Epic se souvient de toi ; jamais pendant une partie ni dans Taodbox.

## 0.280.0 — ⏱ Jeux offerts : jamais pendant une partie

- Les récupérations automatiques des jeux offerts (Epic, PlayStation Plus, GOG) ne partent plus seulement à
  l'ouverture : Frogtend vérifie toutes les 30 minutes s'il y a quelque chose à faire, tant qu'il est ouvert.
- Elles ne partent **jamais** pendant une partie lancée par Frogtend, ni dans Taodbox, ni pendant un jeu en plein
  écran lancé ailleurs (Steam, Epic…) : Frogtend attend que tu reviennes au bureau. Aucune fenêtre de boutique ne
  passe plus devant un jeu.
- Un message arrivé pendant ta partie t'attend : il s'affiche à ton retour, précédé de « Pendant ta partie : ».
- Un compte déconnecté n'ouvre plus de page de connexion toute seule : Frogtend te le dit une fois, la boutique se met
  en pause, et tout reprend dès que tu te reconnectes.
- Un passage qui échoue (pas de réseau…) n'est plus perdu pour la journée : il est réessayé quelques heures plus tard.
- Si quelqu'un d'autre ouvre son profil pendant un passage, celui-ci s'arrête : rien ne se fait ni ne s'affiche sur le
  compte de l'autre.

## 0.279.0 — 🎁 Offres Amazon Prime : « Tout prendre »

- Sur la page des offres Amazon Prime (Luna), « 🎁 Tout prendre » récupère d'un coup les offres Amazon et Epic (compte
  Epic relié à Amazon). Frogtend annonce d'abord combien de jeux il va prendre et en combien de temps (10 au plus par
  passage), et ne commence qu'après ton oui. Il les prend un par un, sans rien t'afficher.
- « ⏹ Arrêter » l'arrête à tout moment. Frogtend s'arrête aussi tout seul au premier souci (page changée,
  déconnexion, résultat qu'il n'a pas pu vérifier) : il n'enchaîne jamais sur l'offre suivante dans le doute.
- À la fin, un bilan : récupérées, envoyées à Epic, à vérifier, offres GOG à faire à la main, offres Epic qui
  attendent que tu relies ton compte Epic à Amazon.
- Un jeu envoyé à Epic apparaîtra dans ta ludothèque quand le lanceur Epic l'aura vu.
- Même page au canapé, à la manette.

## 0.278.1 — 🔎 Epic : une trace pour trouver pourquoi la connexion se perd

- Ta connexion à Epic s'est encore perdue cette nuit, alors que tu avais coché « Se souvenir de moi » : la cause
  supposée n'est donc pas la seule. À chaque vérification, Frogtend note maintenant dans son journal quels repères
  connus d'Epic sont présents dans son navigateur (leur nom seulement, pris dans une courte liste ; jamais leur
  contenu, ni rien d'un autre site), même quand Epic dit « pas connecté ».

## 0.278.0 — 🔑 Epic : Frogtend te dit si ta connexion va tenir

- Ta connexion à Epic dans Frogtend se perdait avant le lendemain : c'est le cas quand la case « Se souvenir de moi »
  n'est pas cochée (par exemple avec une connexion par Google). Frogtend regarde maintenant si Epic a retenu ta
  connexion — il ne lit que le NOM d'un seul repère d'Epic, jamais son contenu ni rien d'un autre site.
- Si elle n'est pas retenue, une phrase le dit sous « ✅ Connecté à Epic », avec un bouton « 🔑 Me reconnecter » :
  après ton accord, Frogtend ferme ta connexion à Epic dans Frogtend seulement (tes autres boutiques restent
  connectées), puis ouvre la page d'Epic pour que tu te reconnectes en cochant la case.
- Pendant la connexion, un message rappelle de cocher « Se souvenir de moi » et que, si Epic t'envoie un code, c'est à
  toi de le taper : Frogtend ne voit jamais ce code ni ton mot de passe.

## 0.277.2 — 🔧 Réglages conseillés : l'entrée revient pour les jeux de boutique

- La trace de la 0.277.1 a trouvé la cause : pour un jeu de boutique relié à une fiche de Firehouse (ton Skyrim
  Special Edition Epic), la fiche répondait sans aucun réglage, alors que Firehouse en a pour ce jeu. Frogtend va
  maintenant chercher les réglages conseillés de ce jeu quand la fiche n'en donne pas ; le reste de la fiche ne change
  pas. Firehouse est prévenu pour corriger sa fiche.

## 0.277.1 — 🔎 Réglages conseillés : une trace pour trouver pourquoi l'entrée manque

- Ton essai sur Skyrim Special Edition (copie Epic) a montré que l'entrée « 🔧 Réglages conseillés » n'apparaît pas,
  alors que Firehouse sert bien ses deux réglages. Cette version note dans le journal de Frogtend, à chaque ouverture
  de ⚙ Gérer, par où passe la lecture et ce qu'elle trouve (des nombres seulement), pour corriger la cause exacte.

## 0.277.0 — 🔧 Les réglages conseillés d'un jeu

- Firehouse peut maintenant conseiller des réglages pour un jeu PC, relevés sur les wikis de référence : par exemple
  « Passer les vidéos d'introduction » sur Skyrim Special Edition, ou « Couper l'anticrénelage TAA » sur
  Cyberpunk 2077. Ils sont dans ⚙ Gérer le jeu ▸ « 🔧 Réglages conseillés », au bureau comme au canapé, avec ce
  qu'ils font et ce qu'ils changent.
- Rien n'est modifié sans ton oui : une fenêtre d'accord, avec une case par réglage (cochée d'avance seulement si
  Firehouse le conseille). « 📋 Voir le détail » montre le fichier touché et la valeur avant et après.
- Frogtend garde une copie de chaque fichier avant d'y toucher, met tes parties à l'abri, et ne change que sa ligne.
  « ↩ Remettre comme avant » défait un réglage, même si Firehouse ne le conseille plus ou ne répond pas. Si tu as
  changé la valeur toi-même depuis, Frogtend n'y touche pas.
- Un réglage impossible (fichier en lecture seule, ligne déjà réglée autrement par un mod, jeu jamais lancé) est
  montré en gris avec la raison, et n'empêche jamais les autres.

## 0.276.0 — ⚡ « Trouver des mods » ne retélécharge plus une liste inchangée

- Quand tu rouvres « Trouver des mods », Frogtend demande d'abord à Firehouse si la liste a changé. Si rien n'a
  bougé, il réaffiche celle qu'il a déjà, sans la retélécharger : c'est plus léger, surtout loin de la maison. La
  liste affichée dit alors l'heure de cette vérification.
- Même chose pour la liste des packs et pour les informations d'un jeu (où poser les mods, anti-triche) à
  l'ouverture de l'écran. La pose d'un mod relit toujours tout, sans raccourci.
- Sécurité : une liste reçue pour une personne ne peut plus rester rangée pour la personne suivante si l'on change
  de profil au mauvais moment.

## 0.275.1 — ⌨ Options proposées par Firehouse : le bouton « Ajouter » revient

- Ton essai sur Cyberpunk 2077 a montré que les options proposées par Firehouse s'affichaient sans bouton pour les
  ajouter, et que l'entrée « ⌨ Options de lancement » restait cachée sans le mode avancé : le cœur et l'interface
  ne donnaient pas le même nom à l'état « à proposer ». C'est corrigé, et un test vérifie désormais que les deux
  côtés parlent pareil.

## 0.275.0 — ⌨ Les options de lancement proposées par Firehouse

- Firehouse peut maintenant proposer des options de démarrage pour un jeu (par exemple « Passer les vidéos
  d'introduction » sur Age of Empires IV, « Passer l'écran de démarrage » sur Cyberpunk 2077). Elles apparaissent
  dans ⚙ Gérer le jeu ▸ « ⌨ Options de lancement », dans la partie « Proposées par Firehouse », avec ce qu'elles
  font et ce qu'elles font perdre.
- Rien n'est ajouté sans ton oui : une fenêtre d'accord, avec une case par option (cochées d'avance seulement si
  Firehouse les conseille). Si tu refuses, Frogtend ne te redemande pas, sauf si Firehouse change l'option.
- Une option qui ne vaut pas pour ta copie (un jeu Epic ou Steam, par exemple) ou pour ta version du jeu est
  montrée en gris, avec la raison.
- Quand un mod a besoin d'une option de démarrage, elle est demandée dans le même accord que le mod, et ajoutée
  seulement si le mod s'est bien installé.
- Si Firehouse ne répond pas, la fenêtre s'ouvre quand même au bout de 2 secondes et le dit.
- La version de Skyrim SE sur Epic est maintenant la bonne (1.7.104.0, celle du jeu et non celle de son petit
  lanceur) : Frogtend retient quel programme est le vrai jeu dès qu'il le lit.
- Après la pose d'un mod, les gestes à faire ensuite (« Après la pose, il faudra aussi : … ») sont répétés dans la
  fenêtre « ✋ posé, à activer », plus seulement avant le oui.

## 0.274.5 — 🎁 Offres Prime : la récupération marche

- J'ai examiné moi-même la vraie page d'une offre (avec ton accord, sur une copie de la connexion de ton profil, sans
  lire aucun nom de compte) : le bon bouton est celui du bloc « Obtenir le jeu » de la fiche ; l'autre était la carte
  d'un carrousel en bas de page. Frogtend clique maintenant le bouton de ce bloc, et lui seul.
- Essai réel : The Coma 2B: Catacomb a été récupéré, et la fiche rechargée le confirme.
- Une offre déjà prise est reconnue d'après ce même bloc : Frogtend ne clique jamais deux fois.
- Après le clic, Luna affiche une page de remerciement : Frogtend la reconnaît comme une preuve, puis revérifie en
  rechargeant la fiche.

## 0.274.4 — 🎁 Offres Prime : la copie du bouton est reconnue

- Ton essai a montré que la seconde copie du bouton « Obtenir le jeu » porte bien le titre de l'offre, mais avec un
  autre style : Frogtend ne compare plus le style, seulement la nature du bouton. Il clique celui qui est à l'écran,
  une seule fois.

## 0.274.3 — 🎁 Offres Prime : la récupération devrait aboutir

- La page d'une offre affiche deux fois son bouton « Obtenir le jeu » : Frogtend clique maintenant l'un des deux
  (une seule fois), mais seulement si chacun porte exactement le titre de l'offre, n'est relié à aucune autre offre
  et ne parle ni d'achat ni d'abonnement. Un bouton d'un autre jeu (une suite, une édition Deluxe, un carrousel)
  est toujours refusé.
- La vérification après le clic est plus stricte : « récupéré » seulement si chaque marque « Récupéré » de la page
  porte le titre de l'offre ; sinon Frogtend dit qu'il ne sait pas, et tu vérifies dans Epic.

## 0.274.2 — 🎁 Offres Prime : deuxième diagnostic

- Ton deuxième essai a montré pourquoi le clic était refusé : la page de l'offre contient PLUSIEURS boutons
  « Obtenir le jeu », et Frogtend ne clique que s'il n'y en a qu'un (pour ne jamais prendre la mauvaise offre). Le
  relevé dit maintenant combien il y en a et où ils sont (sur la même offre ou sur une autre), sans aucun texte de la
  page, pour choisir le bon sans risque à la version suivante.

## 0.274.1 — 🎁 Offres Prime : diagnostic du premier essai

- Au premier essai, Frogtend a bien reconnu l'offre Epic et ton compte relié, mais un de ses garde-fous a refusé le
  clic (rien n'a été récupéré). Le relevé (sans aucun nom de compte) dit maintenant LEQUEL, pour le corriger.

## 0.274.0 — 🎁 Récupérer les offres Amazon Prime d'un clic

- Sur la page des offres, chaque jeu Amazon ou Epic a son bouton « 🎁 Récupérer » : Frogtend ouvre l'offre en
  coulisse, clique « Obtenir le jeu », puis recharge la page pour VÉRIFIER qu'il est bien récupéré.
- Pour une offre Epic, il le fait seulement si ton compte Epic est déjà relié à Amazon (la carte dit alors « ✅ Envoyé
  à Epic ») ; sinon : « 🎁 Sur Epic », et rien n'est tenté. Frogtend ne relie jamais un compte.
- La boutique s'affiche maintenant : « Epic ? » en pointillés quand elle est devinée d'après l'adresse de l'offre,
  « Epic » plein une fois vérifiée.
- Sécurité : Frogtend ne clique que sur « Obtenir le jeu » / « Récupérer le jeu », jamais sur un bouton qui parle
  d'achat, d'abonnement, d'essai Prime, de prix ou de liaison de compte, et une seule fois. Si Luna demande une étape
  qu'il ne connaît pas, il s'arrête et le dit.
- Pas encore : GOG et Legacy (bouton « bientôt »), « Tout prendre » et la récupération automatique chaque semaine.

## 0.273.1 — 📦 Offres Amazon Prime : corrections après ton premier essai

- Au canapé, la manette descend enfin jusqu'à « ✅ Déjà récupérés » ; Ⓐ l'ouvre, et la page suit la sélection.
- Les vignettes ne sont plus rognées : les cartes ont le format large des images de Luna.
- Plus de pastille « Autre boutique » fausse : la boutique n'est affichée que si Frogtend en est sûr (sur Luna, le
  logo Epic ou GOG est dessiné dans l'image). Elle sera connue au moment de récupérer, dans la prochaine version.
- La partie « en nuage » s'appelle « ☁ Offerts ce mois-ci, à jouer en nuage » : le catalogue complet des jeux Luna
  viendra plus tard.

## 0.273.0 — 📦 Les offres Amazon Prime (Luna) dans Frogtend

- Prime Gaming est devenu Luna : Frogtend lit maintenant la nouvelle page des jeux offerts, en coulisse, sans
  t'afficher le site d'Amazon.
- 🛒 Boutiques ▸ « 📦 Amazon Prime (Luna) » ▸ « 🎁 Voir les offres » : les jeux du mois rangés en trois parties
  (🎁 à récupérer, ☁ à jouer en nuage, ✅ déjà récupérés), avec leur vignette et leur boutique (Amazon, Epic, GOG,
  Legacy). La même page existe au canapé (« 🎁 Offres Prime » dans la barre).
- La dernière liste est gardée pour ton profil : elle s'affiche tout de suite, même sans Internet, et n'est relue
  d'elle-même qu'au-delà de 6 heures (« 🔄 Relire » pour forcer).
- Après la connexion à Amazon, Frogtend voit enfin que tu es connecté.
- Ce n'est que la lecture : « Récupérer » et « Tout prendre » arrivent dans la prochaine version. L'ancienne
  récupération automatique de Prime Gaming (qui ne marchait plus) est arrêtée en attendant.
- Ni le nom de ton compte Amazon ni celui de ton compte Epic ne sont lus ni écrits nulle part.

## 0.272.0 — ⌨ Options de lancement et 🧪 mode avancé

- Nouveau réglage « 🧪 Mode avancé » dans ⚙ Réglages ▸ 👤 Mon profil, éteint par défaut : pour les connaisseurs. Allumé,
  ⚙ Gérer le jeu d'un jeu PC propose « ⌨ Options de lancement » : des mots ajoutés au démarrage du jeu (par exemple
  « -nomovies » pour passer les vidéos du début).
- Les options valent pour tout le PC ; on voit qui les a posées, et chacun peut les retirer (une question est posée si
  elle vient de quelqu'un d'autre).
- Frogtend vérifie chaque option, à l'ajout et à chaque lancement, et ne la passe qu'au programme du jeu. Pour les
  jeux lancés par Steam, Epic, Amazon, Ubisoft, Xbox ou GOG Galaxy, la fenêtre explique pourquoi ce n'est pas possible.
- Au canapé, le clavier à la manette a maintenant les majuscules (⇧ Maj) et les signes = . : _ + / pour écrire une
  option.
- Si le jeu est protégé contre la triche (ou si Frogtend n'a pas pu le vérifier), il le dit avant l'ajout.
- Rien de ce que tu tapes n'est envoyé à Firehouse ni écrit dans le journal.

## 0.271.0 — ⚡ « Trouver des mods » s'ouvre plus vite

- La deuxième fois, la liste des mods (et les packs) s'affiche tout de suite : Frogtend garde la dernière liste vue,
  la montre avec sa date (« 🕘 Liste du … »), puis vérifie auprès de Firehouse en fond — sans faire bouger la liste ni
  ta sélection si rien n'a changé.
- Même la première fois, c'est plus rapide : Frogtend pose ses questions à Firehouse en même temps, ne les pose plus en
  double, les reçoit compressées, et ne charge « Tous » que quand tu l'ouvres.
- Firehouse injoignable : la liste gardée reste visible, et Frogtend réessaie tout seul.
- Pendant la vérification, « ⬇ Installer » est grisé avec la raison, et reste sélectionnable à la manette.
- Chaque profil a sa propre liste gardée ; elle est effacée si le jeton change de compte ou si Firehouse la refuse.
- Avant d'installer un mod, Frogtend relit toujours l'anti-triche chez Firehouse (jamais une réponse gardée).

## 0.270.0 — 🧹 Plus de réglages en anglais à faire soi-même

- « 📚 Trouver des mods » ne montre plus que ce que Frogtend pose d'un clic (ou, s'il est refusé, pourquoi, en
  français). Fini les « réglages à faire » en anglais avec « 🔗 Voir la page » (« Bypass REDlauncher », « -nomovies »…) :
  ils reviendront traduits, et faits par Frogtend après ton accord. Le lien PCGamingWiki reste en bas de la page.
- Triches d'un jeu émulé : plus la phrase sur les tables Cheat Engine (qui ne le concerne pas), et le nombre de codes
  s'écrit « 4 codes », ou rien s'il n'est pas connu (plus de « ? code(s) »).

## 0.269.0 — 🎯 Une seule page « Triches et mods »

- Un seul bouton « 🎯 Triches et mods », partout (⚙ Gérer le jeu, le panneau — même hors partie —, la fiche, le
  canapé) ; il ouvre UNE page à onglets : 🧩 Installés · 📚 Trouver des mods · 📦 Packs · 🎯 Triches.
- Les onglets s'adaptent au jeu : un jeu émulé n'a que « 🎯 Triches » (ses codes), un jeu Switch « 🧩 Mods · 🎯
  Triches ». Au canapé, les jeux émulés ont enfin accès à leurs codes de triche.
- L'onglet « 🎯 Triches » d'un jeu PC : le trainer, puis les tables Cheat Engine, puis l'outil Cheat Engine. Plus de
  bloc Cheat Engine pour un jeu émulé.
- Au canapé, LB / RB changent d'onglet ; B quitte la page d'un seul appui.
- Le lien PCGamingWiki est en bas de « 📚 Trouver des mods ».
- Chacun ne voit que ses propres jeux de boutique (plus rien sur ceux des autres membres de la famille).
- Corrigé : un jeu tout juste acheté ne pouvait, dans un cas rare, pas retrouver sa fiche Firehouse.

## 0.268.0 — 📇 Tes jeux Epic, GOG et Steam ont leur fiche Firehouse

- Firehouse a maintenant une fiche pour chaque jeu que la famille possède dans une boutique. Frogtend les relie à
  tes cartes : sur un jeu de boutique, « 📄 Voir la fiche » (résumé, genres…), et ses triches et tables Cheat Engine
  viennent de sa fiche (par exemple la table de Kingdom Come: Deliverance).
- L'assistant et l'annonce d'une partie à Firehouse connaissent aussi ces jeux.
- Les jeux possédés seulement par d'autres ne sont pas mêlés au « Catalogue Firehouse » : on les trouve dans
  « Demander un jeu », avec « 📨 Demander une copie à Firehouse ». Un jeu que tu as déjà dit « 🛒 Dans ta
  bibliothèque Epic Games » au lieu de proposer une demande.
- La première synchronisation après la mise à jour relit tout le catalogue (un peu plus longue, une seule fois).
- Corrigé : un titre Epic abîmé (« Cyberpunk 2077? ») n'est plus renvoyé à Firehouse.
- Corrigé : les opérations sur les anciens mods de Vortex vérifient que le jeu est fermé, même pour un jeu sans
  boutique.

## 0.267.0 — ℹ Le lanceur de la boutique ouvert : Frogtend prévient, sans bloquer

- Avant d'installer un mod ou un pack dans un jeu Steam, Epic ou GOG, si le lanceur de CE jeu est ouvert, l'accord le
  dit en une ligne : « ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant l'installation. » On
  installe quand même, et c'est toujours « Installer » qui est sélectionné.
- Même ligne pour retirer un mod (« … pendant le retrait ») ou remettre le jeu comme avant.
- GOG Galaxy ouvert ne bloque plus rien : plus de « ⛔ Ferme GOG Galaxy d'abord » dans la page des mods ; installer,
  retirer et ranger restent possibles. Seule une remise en état automatique (faite sans te demander) attend encore
  que Galaxy soit fermé.

## 0.266.0 — 🧩 Les mods, en plus simple (3e partie, c) : le pack conseillé, adapté à ta copie

- Une carte « ⭐ Pack conseillé pour ta copie » en tête des Packs et des Recommandés : Firehouse adapte le pack à ta
  boutique (Epic, Steam, GOG) et remplace ou laisse de côté ce qui ne marche pas sur ta copie. Pour l'instant :
  Skyrim (Epic), Resident Evil 4 (Steam) et Cyberpunk 2077 (GOG).
- Quand Firehouse prépare encore le pack, la carte le dit et se met à jour toute seule ; sinon, c'est le pack de base
  (ce qui ne marche pas est sauté, avec la raison).
- Avant l'accord : « 🎨 Quel style d'image veux-tu ? », avec des images, ou « Garder l'image d'origine ».
- Un accord court, comme pour un mod seul : combien, quelle taille, quelle durée, ce qui a été adapté ; les mods
  facultatifs en cases décochées ; le reste dans « 📋 Voir le détail ».
- Plus de copie du jeu avant un pack : tes parties sont mises à l'abri avant, et une réinstallation répare le jeu.
- Une seule fenêtre suit l'installation (« Téléchargement : 3 sur 10 — SkyUI »), avec « Annuler » qui s'arrête entre
  deux mods ; le bilan dit ce qui est posé et comment le retirer.
- Un mod n'est jamais posé si un mod dont il a besoin n'a pas pu l'être.
- Corrigé : « Recommandés » garde son nombre quand on change de type.

## 0.265.0 — 🧩 Les mods, en plus simple (3e partie, b) : chercher et trier, même au canapé

- Un clavier à la manette, lettres dans l'ordre ABC avec les accents : A tape, B efface (et ferme quand c'est vide),
  LB / RB déplacent, Y met une espace, Start valide. Au bureau, le clavier du PC marche aussi (flèches dans la grille).
- Au canapé, dans « 📚 Trouver des mods ▸ Tous » : « 🔎 Chercher » ouvre ce clavier ; la recherche part quand tu
  valides, et ✕ l'efface.
- Un bouton « 🏷 Type : Tous » range les mods par type (Graphismes, Correctifs, Interface, Façon de jouer…), dans les
  trois listes, au bureau comme au canapé. Chaque mod porte une petite étiquette avec son type.
- Un type sans aucun mod pour ce jeu le dit, avec « Voir tous les types ».
- Corrigé : le détail de l'accord redit la même durée que le haut (il disait « environ 4 min » pour un preset de 4 Mo).

## 0.264.0 — 🧩 Les mods, en plus simple (3e partie, a) : un seul oui, court et vrai

- L'accord d'un mod tient en quelques lignes : ce qui est téléchargé (taille et durée), les mods ajoutés avec lui par
  leur nom, et seulement les avertissements qui comptent (anti-triche, antivirus, programme du jeu modifié,
  administrateur…). Le reste est dans « 📋 Voir le détail ».
- Les mods facultatifs (ceux qu'un preset ReShade cite) sont des cases DÉCOCHÉES : sans eux, le preset s'installe
  quand même. Ceux qui ne marchent pas sur ta copie (SKSE sur Epic…) sont dits, avec la raison.
- Un mod qui ne peut pas s'installer est dit AVANT le oui, avec la raison : rien n'est préparé ni téléchargé.
- « Tes parties » n'est dit que si le mod y touche ; elles sont mises à l'abri avant chaque mod, comme toujours.
- Durée juste, en secondes pour un petit mod.
- Quand l'accord contient un avertissement, la manette part sur « Annuler » (un A par réflexe n'installe rien).
- Le Trainer FLiNG pas encore installé est dans « 📚 Trouver des mods » ; une fois posé, dans « 🧩 Installés ».
- Corrigés : replier les anciens mods ramène sur « Tout » ; la phrase « version du jeu non reconnue » n'est plus
  répétée ; un titre de jeu Epic n'arrive plus chez Firehouse avec un « ? » à la place de ™.

## 0.263.0 — 🧩 Les mods, en plus simple (2e partie) : l'écran d'arrivée

- La page des mods d'un jeu a trois vrais onglets en haut : « 🧩 Installés | 📚 Trouver des mods | 📦 Packs ».
- Elle s'ouvre sur « Trouver des mods ▸ ⭐ Recommandés » quand aucun mod n'est encore dans le jeu, sur « Installés »
  sinon.
- « Installés » ne montre que ce qui est dans le jeu. Les mods que Firehouse propose d'installer d'un clic sont en
  tête des Recommandés, même si la liste de Nexus ne répond pas.
- Plus de liens « Sur Nexus Mods » ni de bouton « Voir sur Nexus Mods » : tout s'installe depuis Frogtend.
- Les anciens mods (Vortex, anciens téléchargements) sont rangés dans une section repliée en bas de « Installés » ;
  rien n'est effacé. Une alerte qui empêche le jeu de démarrer reste en haut.
- Au canapé : la croix monte jusqu'aux onglets du haut (A pour choisir), LB / RB changent les onglets de la liste, et
  le tri (appréciés, téléchargés, récents) est là aussi.
- Une seule installation à la fois sur la page.

## 0.262.0 — 🧩 Les mods, en plus simple (1re partie)

- Les mods qu'un autre mod demande sont nommés par leur nom, jamais par un numéro ; si Firehouse ne connaît pas le nom,
  Frogtend le dit simplement.
- « 📚 Tous les mods (28 717) » devient « 📚 Trouver des mods » : le grand nombre ne reste que dans l'onglet « Tous ».
- Un preset ReShade n'affiche plus l'avertissement sur les parties : il n'y touche pas. Dans le doute, l'avertissement
  reste.
- Les packs disent une seule fois qui les a faits et combien ils contiennent ; un pack partagé propose « 🔒 Ne plus
  partager ».
- Quand Firehouse ne reconnaît pas la version du jeu, c'est dit une fois en haut de la liste, au lieu de chaque ligne.
- Triches Cheat Engine : l'aide du bas nomme LB / RB au bureau aussi.

## 0.261.2 — 🧰 Les nombres des triches se règlent vraiment

- Régler un nombre (◀ ▶, LB/RB) écrivait 0 dans le jeu au lieu du nombre choisi : corrigé. Frogtend écrit maintenant
  comme quand on tape le nombre dans Cheat Engine, puis le relit : s'il n'a pas pris, l'ancien est remis et l'écran le
  dit (« Cheat Engine n'a pas pu écrire ce nombre dans le jeu »), au lieu de faire croire que c'est réglé.
- Un nombre qui ne rentre pas dans la valeur (−1 sur un compteur qui ne descend pas sous 0…) est refusé, sans rien
  écrire.
- La croix ◀ ▶ de la manette change bien le nombre, même quand le menu en jeu s'ouvre sans le premier plan ; même
  correction pour le choix de l'emplacement de sauvegarde et pour le dessin de la manette (🎮 Boutons).
- La phrase du haut dit LESQUELLES des valeurs ne se lisent pas encore ; l'aide du bas ne parle des nombres que s'il y
  en a à l'écran.

## 0.261.1 — 🧰 Les triches qui ne marchent pas sont expliquées

- Le menu en jeu n'a plus qu'une ligne « 🧰 Cheat Engine » : elle ouvre l'écran des triches, qui propose selon le cas
  d'ouvrir les triches du jeu ou Cheat Engine seul.
- Une valeur qui ne se lit pas n'affiche plus « ?? » : « pas encore lisible » (joue un peu, puis reviens), puis
  « valeur illisible » si ça dure. A sur une valeur rangée sous une triche éteinte allume toujours celle du dessus
  d'abord.
- Quand beaucoup de triches ne marchent pas, une ligne le dit en haut de l'écran : elles semblent faites pour une
  autre version du jeu.
- Les noms passent en français tout seuls dès qu'ils arrivent ; plus de message d'échec en double ; les flèches ◀ ▶
  sont dans la ligne, autour du nombre.

## 0.261.0 — 🧰 Les triches Cheat Engine dans le menu en jeu

- Pendant une partie, le menu en jeu (bouton Xbox) a un nouveau bouton « 🧰 Triches Cheat Engine » : la liste des
  triches de la table du jeu, en français (les noms traduits par Firehouse), un écran par niveau, tout à la manette.
- A allume ou éteint une triche. Une triche rangée sous une autre qui est éteinte : Frogtend allume d'abord celle du
  dessus et le dit.
- Une valeur (argent, points…) : ◀ ▶ change le nombre de 1, LB/RB de 100 (au bureau : Page préc. / Page suiv.), et A
  la fige à ce nombre ou la libère.
- Les triches pas encore ouvertes : « 🧰 Ouvrir les triches de ce jeu » directement dans le menu, avec les mêmes
  questions qu'au bureau.
- Sans Internet, les noms français déjà vus restent, pour chaque profil.
- Changer le jeton d'un profil pendant une partie est refusé : quitte d'abord le jeu.

## 0.260.0 — 📖 Les manuels PDF s'ouvrent dans Frogtend

- Un manuel ou un document de Firehouse rangé dans une archive (.7z, .zip) ne t'ouvre plus 7-Zip ni aucun autre
  programme : Frogtend le prépare une fois à côté du jeu (la première fois, ça peut prendre un moment), puis l'ouvre
  lui-même.
- Un PDF se lit dans le lecteur de Frogtend, page par page, à la souris, au clavier ou à la manette — au bureau, au
  canapé et dans le menu en jeu. Dans le menu en jeu au bureau, la fenêtre s'agrandit pendant la lecture puis reprend
  sa taille.
- Plusieurs documents dans la même archive (Dune a deux manuels et un Lisez-Moi) : Frogtend te laisse choisir.
- Un Lisez-Moi en texte se lit comme une astuce ou une solution, avec ses dessins en caractères intacts.
- Retirer un jeu pendant qu'une partie tourne ou qu'un document se prépare est refusé avec une explication :
  réessaie quand c'est fini.

## 0.259.0 — 🕹 Le stick droit fait défiler

- Au canapé (Taodbox), dans les fenêtres de Frogtend et dans le menu en jeu, le stick DROIT fait défiler la page ou la
  fenêtre : on atteint enfin ce qui n'a pas de bouton (le haut d'une page, un long texte). Plus on pousse, plus ça va
  vite ; un petit coup fait défiler doucement.
- Le bouton choisi ne bouge pas pendant le défilement. S'il est sorti de l'écran, la croix repart d'un bouton visible,
  et A le ramène d'abord sous tes yeux sans appuyer dessus : jamais un clic sur un bouton que tu ne vois pas.
- Dans le livret, le stick droit fait défiler la page ; sur les images, captures et vidéos, il ne fait rien.
- Avec « Animations réduites » (réglage de Frogtend ou de Windows), la page avance par grands pas au lieu de glisser.

## 0.258.3 — 🎮 Les questions du menu en jeu à la manette

- Au bureau, dans le menu en jeu, une question comme « ⏹ Quitter le jeu ? » montre maintenant quel bouton est choisi
  dès son ouverture (« Annuler » d'office), la croix change de bouton (gauche, droite, haut ou bas), A valide le
  bouton choisi et B annule. Avant, rien ne se voyait et A tombait toujours sur « Annuler ».
- Après une question annulée, le bouton du menu d'où elle venait reste choisi.

## 0.258.2 — 🎯 Les triches atteignables pendant la partie

- Pendant une partie, le panneau de la ludothèque montre « 🎯 Triches et mods » sous « 🎮 Partie en cours… » : on y
  ouvre une table dans Cheat Engine, même pour un jeu sans fiche Firehouse (« ⚙ Gérer le jeu » reste grisé pendant
  la partie).

## 0.258.1 — 🟦 Le nouveau lanceur Epic

- Epic a remplacé son lanceur le 10/12 : il range ses jeux ailleurs et autrement. Frogtend ne voyait plus rien
  d'Epic (jeux installés, Jouer, mods, installation suivie, jeux possédés), et n'envoyait plus ta bibliothèque PC à
  Firehouse. Il lit maintenant le nouveau lanceur, et toujours l'ancien pour les PC qui ne l'ont pas encore.
- Un jeu installé par Epic apparaît de nouveau prêt à jouer ; une installation lancée depuis Frogtend se suit de
  nouveau jusqu'à « ▶ Jouer ».
- Les titres des jeux Epic possédés sont maintenant lus tels quels, avec leurs accents : certains peuvent changer
  une fois.
- Si la liste de tes jeux possédés d'une boutique chute d'un coup de plus de moitié, Frogtend attend de la
  confirmer avant de l'envoyer à Firehouse (comme pour une liste vide).

## 0.258.0 — 🧰 Tables Cheat Engine de Firehouse

- Dans 🎯 Triches et mods, une table Cheat Engine servie par Firehouse (une liste de triches toute prête pour le jeu)
  se pose maintenant avec le jeu : « ⬇ Poser » montre sa taille et attend ton accord. Frogtend vérifie qu'elle est
  arrivée entière et intacte avant de la garder. Quand Firehouse en sert une version plus récente, « ⬆ Poser la
  version plus récente » la pose à côté de l'ancienne, qui n'est jamais effacée.
- Pendant une partie de ce jeu, « 🧰 Ouvrir dans Cheat Engine » branche Cheat Engine sur le jeu et charge la table
  (après la mise à l'abri de tes parties, comme avant). Frogtend relit la table juste avant de l'ouvrir : si elle a
  changé sur le disque, elle ne s'ouvre pas, et « ⬇ Poser de nouveau » la remplace (l'ancienne est mise de côté,
  jamais effacée).
- Une version plus ancienne déjà posée s'ouvre toujours (« 🧰 Ouvrir la version 1 »), même quand Firehouse ne répond
  pas.
- Une table qui contient un script (un petit programme qui se lance avec elle) pose d'abord une question en français,
  avec ce que Firehouse en a vérifié ; « Annuler » est choisi par défaut. Le script ne se lance que si tu as dit oui ;
  Frogtend regarde aussi lui-même dans le fichier s'il y a un script. Cheat Engine ne pose plus sa question en anglais.
- Cheat Engine sur un jeu à anti-triche n'est plus refusé (décision de Seb) : la question « ⚠ Risque de
  bannissement » s'affiche, comme pour les mods : « Si l'anti-triche voit Cheat Engine, ton compte peut être bloqué
  pour de bon. Si tu continues, joue seul. » Les trainers, eux, restent refusés sur ces jeux.
- Cheat Engine lit maintenant ce que Firehouse sait de l'anti-triche du jeu, comme les mods : sur Cyberpunk 2077
  (« aucun anti-triche »), plus de question « Risque de bannissement ».
- « ⬇ Installer Cheat Engine » installe seulement : il ne l'ouvre plus tout seul ensuite (« 🧰 Lancer » le fait).
- Une table que Firehouse refuse de servir est affichée avec son refus, sans bouton pour la poser ni l'ouvrir. Une
  table trop récente pour ton Cheat Engine le dit, avec un bouton pour mettre à jour les outils.
- Au canapé (Taodbox), la page 🎯 Triches et mods s'ouvre maintenant à la manette (⚙ Gérer le jeu ▸ 🧰 Triches et
  Cheat Engine) : on y pose les tables. Les ouvrir pendant la partie passera par le menu en jeu (prochaine étape).

## 0.257.3 — 🛟 « Réessayer » sans quitter le jeu

- Avant de brancher Cheat Engine, si tes parties n'ont pas pu être mises à l'abri, le bouton « Réessayer » dit
  maintenant « dans une minute, sans quitter le jeu » (il disait « quitte-le d'abord », ce qui faisait réécrire ses
  fichiers au jeu relancé, et revenir au même refus).

## 0.257.2 — 🛟 Tes parties à l'abri avant Cheat Engine, pendant le jeu

- Correction : dans le menu en jeu, « 🧰 Cheat Engine » refusait de mettre tes parties à l'abri (« Ce jeu est occupé
  par autre chose que la partie ») alors que seule ta partie tournait. Frogtend comptait la partie deux fois ; elle ne
  compte plus qu'une fois, et l'abri se fait avant de brancher Cheat Engine.

## 0.257.1 — 🧰 Cheat Engine sans questions en anglais

- Les deux questions de Cheat Engine à son premier lancement (le tutoriel, et CEShare, qui interroge le site de Cheat
  Engine avec le nom du jeu) ne s'affichent plus : Frogtend répond « non » aux deux, une fois pour chaque profil
  (décision de Seb). Tu peux toujours activer CEShare dans les réglages de Cheat Engine : ton choix est gardé.

## 0.257.0 — 🧰 Cheat Engine proposé d'office

- Au démarrage, Frogtend propose dans UNE seule fenêtre les outils utiles pour tes jeux (aujourd'hui Cheat Engine),
  avec leur taille. Un oui et tout s'installe, sans autre question, dans le dossier des outils (réglé tout seul à côté
  des émulateurs, modifiable dans ⚙ Options ▸ 📁 Emplacements). « Plus tard » : la fenêtre revient à la prochaine
  version de Frogtend s'il manque encore un outil.
- Un outil corrigé par Firehouse (même numéro de version) est maintenant proposé en mise à jour : ton Cheat Engine
  recevra ainsi la version sans le message d'erreur « FontSizeAllForms.lua » au démarrage.
- Au canapé, rien ne s'ouvre d'office : « 🧰 Installer les outils » dans les réglages d'un jeu PC, à la manette.
- Les fenêtres du démarrage (mise à jour de Frogtend, sauvegarde à restaurer, Game Bar, outils, émulateurs) passent
  l'une après l'autre, jamais deux à la fois.

## 0.256.2 — 🧩 Des mods pour les très gros jeux (XCOM 2)

- Décision de Seb : un jeu Steam, GOG ou Epic trop gros pour que Frogtend vérifie tout son dossier (XCOM 2 et ses
  86 000 fichiers) n'est plus refusé. Frogtend pose la question « ⚠ Risque de bannissement » et installe le mod si tu
  dis oui (y compris le trainer qu'un pack fournirait). Si Firehouse sait que le jeu n'a pas d'anti-triche, aucune
  question.

## 0.256.1 — 🛡 Des mods aussi dans les jeux à anti-triche, hors ligne

- Décision de Seb : dans un jeu qui a un anti-triche (Elden Ring par exemple), Frogtend installe maintenant les mods
  et les packs au lieu de les refuser. La fenêtre d'accord le rappelle sur une ligne : « Ce jeu a un anti-triche :
  les mods sont à réserver au jeu hors ligne. » La même phrase est en tête de la page Mods, dans les trois onglets.
- Vaut aussi pour les jeux installés depuis Firehouse, pas seulement Steam, GOG ou Epic.
- Joue ces jeux-là hors ligne tant qu'un mod est posé : en ligne, ton compte pourrait être banni.
- Cheat Engine et les trainers : rien ne change (toujours refusés sur ces jeux). Un trainer fourni dans un pack est
  refusé et dit, les mods du pack s'installent quand même.
- Préparé pour les tables Cheat Engine de Firehouse (4.62.0) : 🎯 Triches et mods affiche leur nom, la version visée
  et leur origine (FearLess Revolution, Firehouse) avec « 🌐 Voir ».

## 0.256.0 — 🛡 Plus de « Risque de bannissement » à chaque mod de Cyberpunk

- Firehouse dit maintenant si un jeu a un anti-triche (contrat 1.67, d'après PCGamingWiki). Pour un jeu sans
  anti-triche ni jeu en ligne (Cyberpunk 2077, Skyrim SE, Resident Evil 2 et 4), la question « ⚠ Risque de
  bannissement » ne se pose plus avant un mod ou un pack.
- Un jeu dont on ne sait rien (XCOM 2, jeu en ligne) garde la question ; un anti-triche trouvé dans le dossier du jeu
  refuse toujours le mod. Un jeu à anti-triche affiche la phrase de Firehouse en tête de sa page Mods.
- Si Firehouse ne répond pas au moment d'installer, Frogtend dit la vraie raison (connexion, limite d'appels…) au lieu
  de demander une confirmation impossible.
- Cheat Engine et les trainers : rien ne change.

## 0.255.0 — 🧰 Cheat Engine plus sûr

- Avant de brancher Cheat Engine sur un jeu, tes parties sont mises à l'abri (même pendant la partie, seulement si le
  jeu n'a rien écrit depuis une minute ; sinon Frogtend dit pourquoi et te laisse choisir). S'il n'y a aucune
  sauvegarde connue, Frogtend te demande, et ta réponse se défait par « 🛟 Me redemander pour les sauvegardes ».
- Cheat Engine se ferme avec le jeu, poliment (il peut te proposer d'enregistrer ta table). S'il reste ouvert, une
  fenêtre propose « 🧰 Fermer Cheat Engine », aussi à la manette.
- Le jeu revient au premier plan après le branchement (Alt+Tab pour voir Cheat Engine au bureau).
- Un seul branchement à la fois ; au canapé, B et le bouton Xbox n'interrompent plus « Tes parties d'abord… ».
- Préparé pour les tables de Firehouse : seules les tables posées par Frogtend avec le jeu seront ouvertes.

## 0.254.1 — 🐉 Accord des packs Epic sans fausse alerte

- L'accord d'un pack ou d'un mod de Skyrim Epic ne dit plus « ce pack a besoin de SKSE64… il ne marchera pas » :
  Firehouse refuse maintenant un par un les mods qui ont besoin de SKSE64 (« Il attendra »), et ceux qui restent
  marchent sans lui (essai de Seb, 07/12).

## 0.254.0 — 🐉 Les mods de Skyrim Special Edition version Epic

- Les jeux Epic sont reconnus par Nexus Mods grâce à leur identifiant Epic (contrat 1.66 de Firehouse). Quand Firehouse
  hésite entre plusieurs jeux, c'est toi qui choisis, et ton choix lui est proposé pour toute la famille.
- Frogtend dit à Firehouse de quelle boutique vient ton jeu : un Skyrim Epic reçoit les dossiers de la version Epic
  (« Skyrim Special Edition EPIC »), jamais ceux de Steam. Si Firehouse ne connaît pas encore cette version, il le dit
  et rien n'est installé.
- Tes parties : le dossier de sauvegardes donné par Firehouse (ex. Documents\My Games\…\Saves) est mis à l'abri avant
  chaque pose ou retrait de mod, en plus des emplacements déjà connus.
- « Plugins.txt » garde son nom exact quand Frogtend y active un mod.
- Quand un mod a besoin d'un outil que Frogtend ne sait pas encore installer (SKSE64 pour Skyrim), c'est dit avant
  l'accord.

## 0.253.0 — 📖 La fiche des mods posés, et « Tes parties d'abord » qui ne bloque plus

- « 🧩 Mes mods » : un mod posé depuis Nexus montre sa fiche en français (« Ce qu'il fait », « Ce que ça change en
  jouant »), comme dans « Tous les mods ». Notée à la pose ; pour un mod posé avant, relue chez Firehouse. Une fiche
  réservée (adulte, ado) n'est jamais montrée à un autre profil sans que Firehouse le permette.
- « 🛟 Tes parties d'abord… » ne peut plus rester affiché sans fin (06/12 : bloqué pendant un redémarrage de
  Firehouse). Une copie lente qui avance n'est jamais un échec ; si plus rien n'avance pendant 2 minutes, Frogtend le
  dit : « Réessayer », « Continuer sans abri », ou « ⏳ Attendre encore » si la copie a déjà commencé.
- Corrigé dans le cœur : deux opérations pouvaient s'attendre l'une l'autre sans fin (ordre des verrous) ; une copie de
  parties restée bloquée ne peut plus reprendre pendant un retrait de mod.

## 0.252.1 — 🧩 « Mes mods » à jour après une installation

- Un mod installé depuis « 📚 Tous les mods » apparaît tout de suite en revenant sur « 🧩 Mes mods » (avec le filtre
  « ✅ Posés par Frogtend »). Avant, il fallait rouvrir la page.
- Trainer : le texte des touches est juste (on voit le trainer par Alt+Tab ; chez FLiNG, surtout le pavé numérique,
  seul ou avec Ctrl ou Alt), au lieu de « souvent F1, F2… ».

## 0.252.0 — 🧩 Les mods dans les jeux Epic

- La page Mods, les packs et les presets ReShade marchent aussi pour les jeux Epic Games (avant : Steam et GOG
  seulement). Avant d'écrire dans le jeu, Frogtend vérifie qu'Epic ne le prépare pas (installation, mise à jour,
  vérification) et que le jeu est fermé ; le lanceur Epic peut rester ouvert.
- Si Epic met le jeu à jour pendant que tu choisis, rien n'est fait : réessaie. Après le retrait d'un mod, Frogtend
  explique comment faire vérifier le jeu par Epic si besoin.
- Plus sûr pour tous les jeux de boutique : la vérification se fait juste avant d'écrire, même si tu as mis du temps
  à répondre à une question.
- Skyrim SE d'Epic : les mods qui ajoutent un plugin (.esp) attendent que Firehouse connaisse les dossiers propres à
  la version Epic (demande envoyée).

## 0.251.1 — ⬇ La barre d'une installation Steam avance enfin

- Steam ne dit pas sa progression pendant un téléchargement : Frogtend restait à 0 % puis annonçait à tort « ⏸ ne
  bouge plus ». Il lit maintenant l'avancement dans les fichiers de travail de Steam (« environ N % », une
  estimation), et le bouton passe en ▶ Jouer quelques secondes après la fin, sans attendre une minute.
- Si Steam change un jour ces fichiers, Frogtend dit « ⬇ Steam télécharge le jeu… » sans pourcentage, jamais un faux
  « à l'arrêt ».

## 0.251.0 — 🎮 Firehouse connaît tes jeux PC

- Frogtend envoie en silence à Firehouse la liste des jeux PC du profil (Steam, Epic, GOG, Ubisoft, Amazon, Xbox,
  Battle.net ; possédés et installés, avec la version du jeu quand elle est connue). Firehouse s'en sert pour préparer
  les trainers et les mods de tes jeux. Jamais envoyés : dossiers, temps de jeu, comptes, images.
- Seulement quand la liste a changé, au plus une fois par heure. Si un lanceur ne se lit pas un instant, rien ne part
  (la liste de Firehouse n'est jamais vidée par erreur).

## 0.250.0 — ⬇ Suivre une installation Epic ou Steam dans Frogtend

- Après « ⬇ Installer (Epic Games) » ou « (Steam) », Frogtend suit l'installation : « ⏳ … s'ouvre : valide
  l'installation dans sa fenêtre », puis une barre (« environ 42 % » pour Epic, une estimation ; le vrai pourcentage
  pour Steam), sur la fiche, sur la carte de la grille et dans Taodbox.
- Pendant l'installation, le bouton devient « Voir dans Epic Games / Steam » : il ramène le lanceur, il ne relance
  jamais l'installation.
- « ⏸ L'installation ne bouge plus depuis une minute » si elle est en pause dans le lanceur.
- À la fin : « ✅ « Titre » est installé : ▶ Jouer. », et le jeu passe en ▶ Jouer tout seul.
- Une installation lancée avant d'ouvrir Frogtend est retrouvée dès qu'elle avance.

## 0.249.1 — ⬇ Installer un jeu Epic pour de vrai

- « ⬇ Installer (Epic Games) » lance maintenant l'installation du jeu dans Epic (sa licence, puis son dossier), au
  lieu d'ouvrir seulement la boutique d'Epic.

## 0.249.0 — 🎯 Les trainers FLiNG

- Page Mods d'un jeu PC : une section « 🎯 Trainer », avec le trainer retenu pour ta version, ce qu'on sait de lui
  (confirmé, prévu pour ta version, pas encore essayé…) et ses touches en français. « Installer le trainer » : un seul
  accord.
- « 🎯 Jouer avec le trainer » (fiche du jeu, page Mods) ou le réglage « Lancer le trainer avec le jeu » : tes parties
  sont mises à l'abri, puis UNE fenêtre dit tout (avertissements, autorisation de Windows, touches) : « Jouer avec le
  trainer » / « Jouer sans le trainer » / « Annuler ».
- Le trainer démarre une fois le jeu affiché, rend la main au jeu, et se ferme avec lui (Frogtend te le dit s'il n'y
  arrive pas).
- Menu en jeu : une page « 🎯 Trainer » rappelle les touches.
- Un trainer qui demande les droits administrateur se lance depuis le bureau, pas au canapé. Sur un jeu à
  anti-triche, seulement si un admin l'a permis, et hors ligne.

## 0.248.0 — 📦 Les packs de mods

- Dans la page Mods d'un jeu PC, un nouveau bouton « 📦 Packs » : les packs « ⭐ Conseillé par Firehouse », les tiens,
  et ceux que la famille partage.
- « 📦 Installer ce pack » : un seul accord qui dit tout (mods, outils, taille, place, durée, ce qui sera sauté et
  pourquoi, la copie du jeu proposée dans la même question). Les téléchargements se font d'abord, le jeu n'est bloqué
  que le temps de poser, tes parties sont mises à l'abri une seule fois, et un bilan dit tout à la fin.
- « 💾 Garder ma sélection comme pack » (dans « Mes mods »), « 📋 Copier dans mes packs », « 👪 Partager avec la
  famille », « 🗑 Supprimer » (les mods installés restent), « ✏ Renommer » (au bureau).
- Au canapé : tout à la manette, sauf renommer.
- Les options d'un mod (installeur) sont gardées dans le pack : choisies une fois, plus jamais redemandées. (Les mods
  posés avant cette version les redemanderont une fois.)

## 0.247.0 — 🎨 Les presets ReShade

- Un preset ReShade (Skyrim SE…) s'installe d'un seul accord : Frogtend pose ReShade, ses effets standards et les
  paquets d'effets dont le preset a besoin, puis choisit le preset tout seul. L'accord dit tout : taille, place, et
  l'avertissement « jeu en ligne : l'anti-triche peut refuser ReShade ».
- Seulement pour les jeux 64 bits. Un seul preset à la fois par jeu (le dire avant de télécharger quoi que ce soit).
- Retirer un preset : une seule question, « Retirer aussi ReShade et ses effets d'image ? » ; le jeu redevient comme
  avant, au fichier près.
- Tes réglages de ReShade sont respectés lors d'une mise à jour de ReShade.

## 0.246.3 — 🛠 Correctif : la recherche des mods

- Quand Nexus ne répond pas à une recherche, seule cette recherche attend 5 minutes : la liste sans recherche et les
  autres tris marchent toujours. Une erreur ne vide plus jamais la liste affichée.
- La recherche part à partir de 3 lettres, quand tu t'arrêtes de taper (ou sur Entrée). Elle cherche le MOT ENTIER :
  « archive » trouve ArchiveXL, « arch » non. Une aide le rappelle sous le champ.

## 0.246.2 — 🛠 Correctif : les tris de « Tous les mods »

- Changer de tri (« Les plus téléchargés », « Les plus récents ») ne vide plus la liste : ce qui vient d'être reçu
  reste affiché, et la compatibilité se met à jour toute seule quelques secondes plus tard.

## 0.246.1 — 🛠 Correctif : la liste des outils de mods

- Si Firehouse sert un outil avec une information manquante, Frogtend l'écarte simplement : les autres outils
  (REFramework, Fluffy…) restent installables. Avant, toute la liste devenait illisible.
- Petit détail : une espace manquait avant la raison de la compatibilité d'un mod (« Marche avec ta version — … »).

## 0.246.0 — 🧰 Fluffy Mod Manager

- Nouveau réglage (Emplacements, et au canapé) : « Dossier des outils de mods », où vont les outils qui servent à tout
  le PC. Il ne change pas tant qu'un outil y est installé.
- Quand un jeu est confié à Fluffy Mod Manager (choix d'un admin dans Firehouse), Frogtend installe Fluffy et y dépose
  le mod tel quel ; il te dit ensuite le geste à faire dans Fluffy (« ✋ posé, à activer »). Frogtend ne touche jamais
  aux réglages de Fluffy ni à ses jeux.
- Le conseil « avant une mise à jour du jeu, désactive ses mods dans Fluffy » est dit à l'accord et rappelé sur la ligne
  du mod.
- Retirer un mod confié à Fluffy : Frogtend montre d'abord le geste, puis te demande si tu l'as bien désactivé dans
  Fluffy ; il ne retire jamais seul.
- Prudence : Fluffy doit être fermé pour être installé ou mis à jour ; un mélange des deux façons de poser les mods sur
  un même jeu est refusé avant tout téléchargement.

## 0.245.0 — 🧰 Les outils de mods : REFramework installé tout seul

- Resident Evil 4 (2023), Resident Evil 2 (2019) : quand un mod a besoin de REFramework, Frogtend l'installe d'office,
  règle lui-même son « Loose File Loader » (jeu fermé), puis pose le mod. Un seul accord dit tout (outil ajouté, taille,
  place, durée, avertissement antivirus).
- Si un autre programme du même genre est déjà là, Frogtend refuse plutôt que de le remplacer.
- « Mes mods » gagne un onglet « 🧰 Outils » : un outil ne se retire pas tant qu'un mod en a besoin ; après le dernier
  mod, Frogtend propose de le retirer (jamais sans ton oui). Le réglage remis comme avant, seulement s'il n'a pas changé.
- Frogtend dit à Firehouse si une pose a réussi ou échoué (sans rien de personnel) : Firehouse s'en sert pour
  améliorer ses façons de poser les mods.
- Au canapé : tout à la manette.

## 0.244.1 — 🖼 Images des serveurs gardées sur le PC

- Les images des serveurs de jeux (Minecraft, Palworld…) sont gardées sur le PC, pour chaque profil : elles restent
  visibles sans réseau, et se mettent à jour quand Firehouse les change.
- Prudence : quand un profil change de compte Firehouse, ces images et les vignettes de mods reçues par l'ancien
  compte sont effacées.
- Demande de mods : la nouvelle étape de Firehouse « vérification sur les mods les plus utilisés » est dite.

## 0.244.0 — 📨 Demander les mods d'un jeu à Firehouse

- Un jeu PC dont Firehouse n'a pas encore les mods : « 📨 Demander à Firehouse de préparer les mods de ce jeu ». Rien
  ne se télécharge sur le PC ; Frogtend montre l'avancement (« Firehouse prépare les mods… environ N min »), même après
  avoir été fermé puis rouvert, et la liste arrive toute seule.
- Un jeu dont les mods passent par un outil (Kingdom Hearts) : Firehouse dit pourquoi, la liste et les fiches restent
  visibles, « Installer » est grisé ; « 🔁 Redemander à Firehouse » plus tard.
- Un avertissement propre à un jeu (Resident Evil : REFramework et son « Loose File Loader ») est montré en tête des
  mods et dans l'accord.
- Un mod qui a besoin d'un outil à installer à la main (Fluffy) : Frogtend le dit clairement, rien n'est installé.
- Si tu avais choisi toi-même le jeu Nexus, Firehouse ne le remplace jamais sans te demander.
- Au canapé : tout à la manette.

## 0.243.0 — 📚 Tous les mods d'un jeu PC, installés par Frogtend

- Page « 🧩 Mods » d'un jeu PC : un choix en tête, « 🧩 Mes mods » (comme avant) ou « 📚 Tous les mods ».
- « Tous les mods » : les mods recommandés, les essentiels, et TOUS les mods du jeu servis par Firehouse, avec leur
  vignette, leur fiche en français et, pour chacun, s'il marche avec ta version du jeu (« ⏳ Vérification en cours… »
  au début : la réponse arrive d'elle-même, sans que la liste bouge). Recherche et tris au bureau.
- « Installer » : un seul accord qui dit tout (taille, mods dont il a besoin, ajoutés d'office, avertissement si la
  façon de poser a été préparée par l'IA et pas encore relue, ce que le mod peut faire aux parties). Les mods dont il a
  besoin sont posés AVANT. Si l'auteur propose des options, une fenêtre les montre en français, étape par étape.
- Tes parties sont mises à l'abri avant de poser ou de retirer un mod. Frogtend garde de côté tout ce qu'il remplace
  et peut tout retirer ; un mod que tu as éteint toi-même n'est jamais rallumé.
- Un mod qui ne marche pas avec ta version ne s'installe pas ; un mod qui s'installe à la main est expliqué, jamais
  lancé.
- Au canapé : tout à la manette (sans recherche).
- Prudence en plus : une partie, la pose d'un mod et le téléchargement d'une nouvelle version d'un même jeu ne peuvent
  plus se croiser (la version attend la fin de la partie).

## 0.242.0 — 🔎 Reconnaître ses anciens mods (tous les jeux PC)

- Nouveau réglage (Emplacements) : le dossier où un ancien gestionnaire de mods (Vortex) a gardé ses téléchargements.
  Frogtend ne fait que le LIRE.
- Dans la page « 🧩 Mods » d'un jeu : « 🔎 Reconnaître mes anciens mods ». Frogtend annonce d'abord combien
  d'archives, combien de Go à lire et combien de questions à Nexus, puis calcule une signature de chaque archive et
  demande à Firehouse de quel mod il s'agit. Rien n'est téléchargé, seules les signatures partent. On peut arrêter à
  tout moment ; ce qui est su est gardé.
- Nouvel onglet « 🗂 Anciens téléchargements » : chaque archive est « reconnue » (nom du mod, ancien mod rangé
  correspondant) ou « non reconnue ».
- Prudent : une archive gardée par OneDrive n'est jamais lue ; le quota de Nexus de la maison est respecté (Frogtend
  s'arrête et dit quand réessayer) ; aucune partie ne se lance pendant la lecture.
- Au canapé : tout à la manette, choix du dossier compris.

## 0.241.1 — 🧩 Page « Mods » : la ligne reste à sa place

- Corrigé (essai de Seb) : après « 🧹 Ranger » un ancien mod remis, sa ligne sautait plus bas dans l'onglet « Tout »
  et sortait de l'écran ; elle garde maintenant sa place et le curseur, jusqu'à ce que tu changes d'onglet ou de
  recherche (vaut pour toutes les listes de mods, Switch comprise).
- Le bouton et sa fenêtre disent tous deux « Ranger » (la fenêtre disait « Retirer »).

## 0.241.0 — 🧩 Une page « Mods » pour tous les jeux PC

- Nouveau : chaque jeu PC (hors boutique, Steam, GOG) a sa page « 🧩 Mods », au bureau et dans Taodbox, avec
  recherche (au bureau), onglets et manette : les mods posés par Frogtend, ceux que Firehouse propose, et les anciens
  mods de Vortex (ranger, remettre, bilan du déménagement).
- La fiche du jeu ne garde qu'un résumé et le bouton « 🧩 Gérer les mods » (fini la longue liste dans la bande de
  droite).
- Les jeux GOG ont enfin leur entrée « 🧩 Mods » ; la question du risque (jeu en ligne) leur est posée comme à Steam,
  ce qui empêchait jusqu'ici toute pose. Quand GOG Galaxy est ouvert, les boutons des mods sont grisés et disent
  pourquoi.
- La page des mods Switch (Mario Kart…) repose sur la même base, sans changement pour toi.

## 0.240.0 — 📦 Ranger Minecraft Hikari dans Frogtend (préparé, pas encore ouvert)

- Préparé : Frogtend saura déplacer une installation Minecraft Hikari déjà présente dans ses propres dossiers, sans
  rien perdre (connexion Microsoft, mondes, cartes, captures, réglages), avec une copie de sécurité vérifiée, un retour
  arrière et une reprise si Frogtend est fermé en route. Cette fonction reste CACHÉE : elle sera ouverte après un essai
  réel avec Seb.
- Fenêtres de choix : le choix prudent peut être sélectionné d'office (utile à la manette).
- Installation de Minecraft Hikari : messages plus précis quand le dossier des jeux a changé depuis l'accord.

## 0.239.0 — ⬇ Installer Minecraft Hikari depuis Frogtend

- Nouveau : sur un PC où Minecraft Hikari n'est pas encore installé, la carte du serveur Minecraft propose
  « ⬇ Installer Minecraft Hikari ». Une fenêtre demande l'accord et annonce les tailles (installeur, place une fois
  installé), le dossier choisi par Frogtend, et l'autorisation de Java au premier lancement.
- Frogtend télécharge l'installeur depuis Firehouse (reprise si la connexion coupe, empreinte vérifiée), l'installe
  sans mot de passe administrateur, et ne le déclare réussi qu'avec trois preuves. Puis « ▶ Jouer » apparaît.
- Jamais d'installation si Minecraft Hikari est déjà sur ce compte Windows : on le lance là où il est.
- Les raccourcis du Bureau et du menu Démarrer sont posés par l'installeur, comme une installation à la main.
- ⚠ Pas encore essayé sur un vrai PC (aucun PC sans Minecraft Hikari disponible) : prouvé par des tests seulement.

## 0.238.0 — 🎮 Jouer à Minecraft Hikari depuis Frogtend

- Nouveau : sur la carte du serveur Minecraft « Hikari no Sekai », Frogtend repère Minecraft Hikari s'il est déjà
  installé sur le PC et le lance d'un clic (« ▶ Jouer ») : Minecraft s'ouvre et rejoint le serveur tout seul.
  Frogtend ne change rien à l'installation.
- La partie est suivie : la carte dit « ▶ En cours », Firehouse est prévenu (il libère la carte graphique), et la
  partie finit quand Minecraft se ferme, même si Prism Launcher reste ouvert.
- Minecraft ouvert sans Frogtend : « ▶ Reprendre la partie ».
- Pas encore installé : la carte le dit (Frogtend saura bientôt l'installer). Installation abîmée : la carte le dit
  aussi, sans rien lancer.
- Au canapé : « ▶ Jouer » est proposé, avec l'avertissement que Minecraft se joue au clavier et à la souris.
- Pendant une partie de Minecraft, la ludothèque et Taodbox disent pourquoi un autre jeu ne se lance pas, et la liste
  des serveurs n'est pas remise à jour.

## 0.237.2 — la carte d'un serveur après une partie

- Corrigé : après avoir quitté le jeu d'un serveur, sa carte proposait « ▶ Reprendre la partie » d'un jeu déjà fermé,
  jusqu'à la relecture suivante de la liste. Elle revient maintenant tout de suite à « ▶ Jouer ».

## 0.237.1 — une partie qui ne finissait jamais, après une mise à jour de Frogtend

- Corrigé : juste après une mise à jour de Frogtend, la partie d'un jeu pouvait rester « en cours » pour toujours
  (Windows avait redonné au jeu le numéro de l'installeur de la mise à jour, et Frogtend se croyait lancé par le jeu).
  Frogtend ne se compte plus jamais dans une partie, et un programme né avant le jeu n'en fait jamais partie.
- Corrigé : pendant une partie, l'onglet « Serveurs » restait bloqué sur « Lecture des serveurs… ». Il lit la liste
  une fois, avec la mention « Pendant ta partie, la liste n'est pas remise à jour ».
- Corrigé : pendant la partie d'un autre jeu, la carte d'un serveur disait « ▶ En cours ». Elle dit maintenant
  « ⏸ Une autre partie est en cours » (ou « ⏸ Un émulateur est ouvert »), et « ▶ En cours » seulement quand c'est son
  jeu qui tourne, même lancé depuis la ludothèque.

## 0.237.0 — ⏳ Frogtend attend que Steam ait fini de préparer un jeu

- Corrigé : au premier lancement d'un jeu de boutique (Steam, Epic, GOG…), la boutique installe parfois d'abord ce dont
  le jeu a besoin (composants Microsoft, DirectX…). Frogtend abandonnait au bout de 3 minutes, sans rien dire, et la
  partie n'était pas comptée. Il attend maintenant tant que la boutique travaille (20 minutes au plus).
- Pendant l'attente, une fenêtre « ⏳ Steam prépare « le jeu »… » avec le temps écoulé et « Arrêter d'attendre ».
- Si le jeu ne s'ouvre vraiment pas, une fenêtre l'explique (au lieu d'un message qui disparaît).
- Un jeu de boutique ouvert sans Frogtend se reprend : appuyer sur « ▶ Jouer » (ou « ▶ Reprendre la partie » sur la
  carte d'un serveur) compte la partie à partir de là et prévient Firehouse.
- Serveurs : quand Firehouse corrige la consigne pour rejoindre un serveur, Frogtend la relit.

## 0.236.0 — 🎮 jouer à Palworld depuis la carte du serveur

- Nouveau : sur la carte d'un serveur Palworld, un bloc « 🎮 Pour jouer » : « ⬇ Installer Palworld » (par Steam, qui
  annonce la taille et demande de confirmer) ou « ▶ Jouer ».
- « ▶ Jouer » ouvre d'abord une fenêtre « Comment rejoindre » : les étapes dans le jeu, l'adresse et le mot de passe en
  grand (et « Copier l'adresse » au bureau), puis lance Palworld par Steam. La partie est suivie comme les autres jeux
  (Firehouse est prévenu, temps de jeu compté).
- Si Steam télécharge ou met le jeu à jour, la carte le dit ; sans Steam, elle explique quoi faire (rien ne se
  télécharge).
- Au premier lancement, seul Palworld est ajouté à la ludothèque, jamais les autres jeux Steam.
- « ▶ Jouer » n'est proposé que quand le serveur est allumé (ou en train de démarrer).

## 0.235.0 — 🕹 éteindre et redémarrer un serveur (admins)

- Nouveau pour les admins : sur un serveur allumé, « 🔄 Redémarrer » et « ⏹ Éteindre ». Une fenêtre demande de
  confirmer et dit qui est connecté ; « Annuler » est choisi d'office (deux appuis sur A n'éteignent jamais).
- Firehouse prévient les joueurs en jeu et sauvegarde le monde avant d'éteindre. Pendant ce temps, la carte dit
  « ⏹ Il s'arrête… » ou « 🔄 Il redémarre… », même si on change d'onglet ; un message dit quand c'est fini.
- Un seul geste à la fois sur un serveur. Si Firehouse ne répond pas, Frogtend le dit honnêtement et relit l'état,
  sans jamais renvoyer le geste tout seul.
- Au canapé : les mêmes boutons à la manette.

## 0.234.0 — 🕹 demander qu'on allume un serveur

- Nouveau : quand un serveur est éteint, sa carte propose « ▶ Demander à l'allumer ». La demande part à Firehouse, et
  « Annuler ma demande » permet de la retirer.
- Pour un avancé ou un admin : « ▶ Allumer le serveur » l'allume tout de suite ; sur la demande de quelqu'un d'autre,
  « ✅ Accepter et allumer » ou « ✖ Refuser » (avec un mot facultatif, montré à la personne qui a demandé).
- La personne qui a demandé voit sur la carte si sa demande n'a pas été acceptée (avec le mot laissé), ou si le serveur
  n'a pas pu démarrer.
- Au canapé : les mêmes boutons à la manette ; pour refuser, un motif se choisit dans une courte liste.
- Sans connexion à Firehouse : pas de boutons (« Les boutons reviennent quand Firehouse répond »).
- Le nom du jeu affiché est maintenant celui donné par Firehouse.

## 0.233.0 — 🕹 les serveurs de jeux de la maison

- Nouveau : un onglet « 🕹 Serveurs » montre les serveurs de jeux de la famille (Minecraft Hikari no Sekai, Palworld) :
  allumé ou éteint et depuis quand, combien de joueurs, ses caractéristiques, l'adresse à recopier et, pour Palworld,
  le mot de passe (caché, à afficher ou copier). L'état se met à jour tout seul. Chacun voit ce que Firehouse lui
  permet de voir.
- Au canapé : « 🕹 Serveurs » dans la rangée des consoles de Taodbox, avec les mêmes cartes en grand ; B revient aux
  jeux.
- Hors ligne : le dernier état connu reste affiché, avec l'heure où il a été vu (jamais en vert).
- Demander qu'on allume un serveur, installer et lancer le jeu : dans les prochaines versions.

## 0.232.0 — une fenêtre d'attente pendant la lecture d'un compte GOG

- Nouveau : quand Frogtend lit tes jeux GOG (« ➕ Ajouter un compte GOG », « 🔄 Mettre à jour mes jeux GOG », ou juste
  après t'être connecté), une fenêtre « ⏳ Lecture de tes jeux GOG… » montre que le travail avance. Tant que la page de
  connexion de GOG est ouverte, elle dit « 🔑 Connexion à GOG ». La lecture discrète à l'ouverture d'un profil reste
  sans fenêtre.
- Son bouton « Annuler » (souris, clavier, Échap, ou B à la manette) ARRÊTE vraiment la lecture : les jeux déjà lus
  restent dans ta ludothèque, les autres arriveront à la prochaine mise à jour. Pendant la connexion, Annuler ferme la
  page de GOG et rien ne change. Un compte qu'on ajoute et dont on arrête la lecture est gardé avec ses jeux déjà lus.
- Corrigé : le journal disait « rattrapée sous un autre profil » pour une installation GOG lancée avant la 0.231.4 ;
  il dit maintenant « profil inconnu ».

## 0.231.4 — une installation GOG finie est toujours rattachée

- Corrigé : quand un jeu GOG s'est installé mais que Frogtend ne l'a pas su (installeur qui plante en sortant, Frogtend
  fermé pendant l'installation), la carte montrait bien ▶ Jouer, mais l'installeur téléchargé restait sur le disque et
  le jeu n'était pas noté « installé par Frogtend ». À chaque relecture des jeux du PC (ouverture d'un profil), Frogtend
  retrouve maintenant ces installations et les VÉRIFIE : le journal de l'installeur dit « réussi », le jeu est dans
  l'emplacement des jeux, et le dossier, le fichier de GOG et le registre de Windows le confirment. Alors seulement il
  note le jeu, garde le journal de l'installeur avec lui (jamais par-dessus un autre) et efface l'installeur (seulement
  ses fichiers, à la taille exacte). Sinon, rien n'est touché. Les parties restaurées ne sont reposées que pour la
  personne qui avait lancé l'installation.

## 0.231.3 — correctifs de l'installation GOG (essai réel d'Another World)

- Corrigé : un jeu GOG bien installé était annoncé « arrêté avant la fin (code inconnu) ». L'installeur de GOG finit
  son travail (« Installation process succeeded » dans son journal), prévient GOG Galaxy s'il est présent, puis plante
  en sortant. Frogtend accepte maintenant le jeu quand le journal de l'installeur dit que c'est réussi ET que sa propre
  vérification le retrouve (dossier, fichier de GOG, registre) ; sinon, l'échec reste dit comme avant. Même règle pour
  les DLC.
- Corrigé : pendant l'étape « Installation », la barre restait vide et immobile (l'installeur de GOG ne dit pas où il
  en est). Elle montre maintenant un mouvement continu, au bureau comme au canapé (une respiration douce si Windows
  demande moins d'animations).
- Un jeu resté installé mais pas rattaché (comme Another World le 28/11) : « ⬇ Installer » le retrouve, le vérifie et
  le rattache sans rien retélécharger.

## 0.231.2 — correctif : l'autorisation de Windows pour un jeu GOG

- Corrigé : c'est maintenant FROGTEND qui demande l'autorisation de Windows avant d'installer un jeu GOG. Les
  installeurs de GOG démarrent sans droits et la demandaient eux-mêmes : leur invite n'était pas rattachée à Frogtend
  (gênant au canapé), et répondre Non donnait « l'installation a été annulée, code 2 » au lieu du message prévu. Une
  seule invite, celle de Frogtend ; Non donne « Installation annulée : tu as répondu Non à Windows ».

## 0.231.1 — correctif : l'installeur GOG était refusé à tort

- Corrigé : « L'installeur téléchargé n'est pas signé par GOG » sur un vrai installeur de GOG. La signature était
  valide, mais le certificat de GOG écrit son nom « GOG  sp. z o.o » (deux espaces, sans point final) et Frogtend
  attendait l'orthographe exacte « GOG Sp. z o.o. ». La comparaison ignore maintenant les majuscules, les espaces en
  trop et le point final ; une signature invalide est toujours refusée. L'installeur déjà téléchargé resservira.

## 0.231.0 — ⬇ Installer un jeu GOG sans GOG Galaxy

- Nouveau : « ⬇ Installer » un jeu GOG possédé télécharge l'INSTALLEUR OFFICIEL de GOG (hors ligne) et installe le jeu
  tout seul, sans GOG Galaxy. Une seule fenêtre d'accord dit tout avant : la taille exacte, la durée estimée, la langue
  (« le jeu est en français », « contient le français » ou « en anglais »), le dossier, et que Windows demandera une
  autorisation (droits administrateur : répondre Oui).
- Les DLC que tu possèdes sur ce compte et qui s'installent sont proposés dans la même fenêtre, cochés d'office.
- Le téléchargement se vérifie morceau par morceau et reprend là où il s'était arrêté (coupure, arrêt, Frogtend
  fermé) ; « ⏹ Arrêter l'installation » pendant le téléchargement garde ce qui est reçu.
- Avant de lancer quoi que ce soit, Frogtend vérifie que l'installeur est bien signé par GOG. Après, il vérifie que le
  jeu est vraiment là (sans se fier au « tout va bien » de l'installeur) ; alors seulement l'installeur est effacé et
  ▶ Jouer marche aussitôt (lancement direct de la 0.228.0). Un échec n'efface rien et dit quoi faire.
- Au canapé : même chose depuis la carte « ⬇ À installer » ; l'accord prévient qu'il faudra un clavier ou la souris
  pour répondre Oui à Windows (décision de Seb).
- Corrigé : un envoi de mise à jour ou DLC Switch vers Firehouse n'est plus arrêté pour de bon quand le disque de
  Firehouse est plein : il attend et reprend (Firehouse 4.0.1).
- Corrigé : plus jamais « environ moins d'une minute » ; et plus de durée quand aucun mod n'est coché.

## 0.230.0 — 🧩 Une page pour les mods d'un jeu

- Nouveau : les mods d'un jeu Switch ont leur PAGE (« 🧩 Ouvrir les mods (N) » sur la fiche, ou « ⚙ Gérer le jeu ▸
  🧩 Mods »), au bureau comme dans Taodbox. Fini de faire défiler des centaines de mods dans la petite bande de droite.
- Des onglets par type (⭐ recommandés, technique, apparence, contenu, triche, 🎵 musiques…), des filtres (allumés,
  téléchargés, à télécharger, mises à jour…), une recherche (au bureau), les mods par paquets, et le détail de chaque
  mod (description, auteur, licence, ce qu'il change). Un conflit avec un autre mod allumé est dit AVANT d'appuyer.
- « Tout télécharger » ne prend que l'onglet ou le filtre affiché ; seuls les ⭐ recommandés sont cochés d'office ;
  « Tout cocher / Tout décocher » ; la taille totale est dite.
- Au canapé : LB/RB changent d'onglet, A déplie un mod, B revient. L'entrée « 🧩 Mises à jour, DLC et mods » devient
  « ⚙ Réglages du jeu (mises à jour, DLC) ».
- La bande de droite de la fiche ne garde qu'un résumé (combien de mods, allumés, musiques) et le bouton.

## 0.229.2 — 🎵 La version d'un jeu Switch « tout-en-un » est reconnue

- Corrigé : pour un jeu Switch dont le fichier contient AUSSI sa mise à jour (un « SuperXCI », comme Mario Kart 8
  Deluxe 3.0.1 chez Seb), Frogtend ne savait pas quelle version l'émulateur utilise : les musiques des mods restaient
  bloquées (« la version du jeu utilisée n'est pas connue »). Il la lit maintenant dans le fichier, comme Eden.
- Plus juste : une mise à jour installée dans Eden lui-même, ou coupée dans Eden, est prise en compte ; chez Ryubing,
  la version n'est plus jamais devinée d'après le nom du fichier.
- La fiche (📦) dit quand la mise à jour est comprise dans le fichier du jeu.

## 0.229.1 — 📦 Un jeu Switch n'est plus pris pour un jeu PC

- Corrigé : un jeu de console servi sans sa nature (« nature non dite ») mais dont le fichier est une image de jeu de
  sa console (par exemple un .xci de Switch, un .iso ou .chd de PS2) se prépare pour son émulateur, comme les autres.
  Un .exe ou une archive reste un jeu PC.
- Corrigé : « Annuler » à la question « 🎯 Qu'est-ce qui lance… ? », juste après « 📦 Installer », ne laisse plus un
  jeu à moitié installé. Le jeu redevient « téléchargé, pas installé » ; rien n'est effacé, et « 📦 Installer » revient.
  Pareil au canapé.
- Pour un jeu déjà pris pour un jeu PC (Mario Kart 8 Deluxe chez Seb) : « ⚙ Gérer le jeu ▸ 📦 Refaire l'installation
  (rien n'est retéléchargé) ». Le jeu se prépare alors pour son émulateur ; aucun fichier n'est effacé.

## 0.229.0 — 🎵 Les musiques des mods de Mario Kart 8 Deluxe

- Nouveau (essai avec Seb d'abord, pas encore pour la famille) : les mods Switch qui changent des musiques de
  Mario Kart 8 Deluxe marchent ensemble. Firehouse prépare UN fichier de musiques pour la version servie du jeu, avec
  les musiques de tous tes mods allumés ; Frogtend le pose dans un dossier à part (« !Firehouse - musiques ») chez
  Ryubing comme chez Eden, avant de lancer le jeu.
- La taille (≈ 39 Mo) est annoncée avant le moindre téléchargement ; rien ne se télécharge sans ton oui (ou le réglage
  « mettre à jour les mods tout seul »). Un bouton « 🎵 Préparer les musiques » sur la fiche quand il le faut.
- Si ton émulateur n'utilise pas exactement la version du jeu servie, le jeu garde ses musiques d'origine et la fiche
  dit pourquoi.
- Deux mods qui changent la même musique : Frogtend demande lequel garder.
- Tes parties sont mises à l'abri quand les musiques changent. Hors ligne, les musiques déjà posées restent si rien n'a
  changé.

## 0.228.0 — ▶ Les jeux GOG se lancent directement, sans GOG Galaxy

- Nouveau : « ▶ Jouer » sur un jeu GOG lance le jeu lui-même (comme LaunchBox), sans ouvrir GOG Galaxy ni le lanceur
  de l'éditeur. Par exemple Cyberpunk 2077 démarre sans l'écran noir du lanceur de CD Projekt.
- Contrepartie dite sur la fiche : pas de sauvegardes dans le nuage de GOG ni de succès Galaxy pour un jeu lancé
  ainsi ; Frogtend met tes parties à l'abri après chaque partie quand il sait où elles sont (et le dit s'il ne le sait
  pas, ou si la mise à l'abri est éteinte).
- Si un jeu ne dit pas quel programme lancer, Frogtend passe par GOG Galaxy en secours, et le dit tout de suite.
- Un jeu qui demande les droits d'administrateur : Frogtend le dit et propose de le lancer depuis GOG Galaxy.
- Corrigé : avec certains petits lanceurs, la partie pouvait être crue finie trop tôt.
- Comme GOG Galaxy ne s'ouvre plus, il ne bloque plus les mods après une partie.

## 0.227.1 — 🧩 Les mods remis se voient

- Nouveau : une partie « 🧩 Dans le jeu » liste les mods remis, chacun avec « 🧹 Retirer » pour le ranger de nouveau,
  et « 🧹 Tout ranger de nouveau » pour tous. Ça marche même quand le dossier de Vortex a été supprimé.
- La barre de progression montre l'étape et le compteur dès le départ (« Vérification des fichiers des mods »,
  puis « N fichiers sur 2 014 »).
- Quand les boutons sont grisés (GOG Galaxy ou Vortex ouvert, jeu en cours), la raison s'affiche juste au-dessus des
  listes, avec « 🔁 C'est fait, revérifier ».
- Les messages disent ce qui s'est vraiment passé (« resté dans le jeu », « en partie retiré »).
- Plus sûr : Frogtend n'installe jamais un mod par-dessus un mod remis, et refuse de « retirer du PC » un jeu qui garde
  des mods rangés (c'en est la seule copie).
- Les listes se parcourent à la manette dans Taodbox, même quand les boutons sont grisés.

## 0.227.0 — 🧩 Les mods de Vortex retirés proprement (jeux PC)

- Nouveau : sur la fiche d'un jeu PC dont les mods ont été posés par Vortex, un bloc « 🧩 Mods » dit ce qui cloche
  après une mise à jour du jeu (par exemple Cyberpunk 2077 : « mis à jour 2.21 → 2.50 », « Cyber Engine Tweaks ne
  marche pas avec cette version », « RED4ext s'arrête en chargeant ArchiveXL »).
- « 🧹 Retirer les mods de Vortex » : tes parties sont mises à l'abri d'abord, puis les fichiers des mods sont rangés à
  part dans le dossier du jeu, en quelques secondes, sans rien effacer ni copier. Le jeu démarre alors sans mods. Les
  réglages écrits par tes mods restent en place, et le dossier de Vortex n'est jamais touché.
- Chaque mod retiré peut être remis (« ↩ Remettre »), ou tout d'un coup (« ↩ Tout remettre comme avant »). Si
  Frogtend est coupé en plein retrait, il propose de reprendre ou de tout remettre.
- Jamais pendant une partie, ni quand GOG Galaxy ou Vortex est ouvert (Frogtend dit lequel fermer).
- La même chose à la manette dans Taodbox (⚙ Réglages du jeu).
- Les jeux GOG peuvent maintenant recevoir des mods (avant : Steam seul).
- Corrigé (mods Switch) : un mod dont Firehouse ne connaît pas encore la version visée n'est plus grisé à tort ; il
  est dit « pas vérifié ».
- Le journal ne garde plus le nom des mods ni le titre des jeux (seulement des numéros).

## 0.226.0 — 🛟 Les parties jouées hors de Frogtend sont rattrapées

- Nouveau : à l'ouverture de Frogtend, les parties des jeux PC joués SANS Frogtend (lancés depuis Steam, Epic, GOG
  Galaxy, un raccourci…) sont mises à l'abri si elles ont changé depuis le dernier abri. Un court message le dit
  (« 🛟 2 jeux rattrapés ») ; la fiche dit « Dernier abri : …, rattrapé ». Rien si rien n'a changé. Jamais pendant qu'un
  jeu tourne ou vient d'écrire.
- S'il y a plusieurs profils Frogtend sur ce PC, Frogtend demande « C'est toi qui as joué à … ? » avant d'envoyer une
  partie rattrapée chez Firehouse (jamais pendant une partie). Sans réponse, elle reste sur ce PC.
- Nouvel interrupteur « 🛟 Rattraper les parties jouées hors de Frogtend », allumé d'office, dans Options ▸
  Sauvegarde et les réglages de Taodbox.

## 0.225.1 — 🎮 Le moteur reconnu est signalé à Firehouse

- Nouveau : quand Frogtend reconnaît le moteur d'un jeu que Firehouse ne connaissait pas (ou pour lequel il disait
  « aucune partie »), il le lui signale (le numéro du jeu, le moteur et le nom lu, jamais un chemin de ton PC). Les
  autres PC de la famille en profitent. Une seule fois par jeu ; rien ne bloque pendant ce temps.

## 0.225.0 — 🎮 Les parties des jeux Ren'Py, RPG Maker, Unity et Unreal

- Nouveau : quand Firehouse ne sait pas encore où un jeu range ses parties, Frogtend reconnaît son MOTEUR (Ren'Py,
  RPG Maker, Unity, Unreal, Wolf RPG, Tyrano) d'après les règles de Firehouse, lit dans les fichiers du jeu le nom de
  son dossier de parties (sans jamais lancer le jeu), et met ces parties à l'abri comme pour un jeu connu. La fiche le
  dit : « 📁 d'après le moteur Ren'Py ».
- Les parties rangées DANS le dossier du jeu (RPG Maker, Ren'Py…) sont aussi mises à l'abri, envoyées chez Firehouse
  et reprises par « 📥 Reprendre mes parties de Firehouse ».
- Corrigé : pour un jeu installé depuis une archive (le jeu dans un sous-dossier), Frogtend cherchait les parties un
  niveau trop haut.
- Plus sûr : jamais les parties d'un autre jeu (dossiers communs par défaut refusés), jamais une partie d'un jeu
  réservé aux admins visible d'un autre profil.

## 0.224.0 — 📥 Reprendre tes parties depuis Firehouse

- Nouveau : sur la fiche d'un jeu PC (📁 Où sont mes parties), « 📥 Reprendre mes parties de Firehouse » remet sur ce
  PC les parties gardées chez Firehouse. Aussi dans Taodbox, à la manette. Frogtend annonce d'abord combien de fichiers
  et de Mo, puis ne télécharge que ce jeu.
- Une partie qui manque sur ce PC est simplement remise. Une partie identique ne bouge pas. Une partie DIFFÉRENTE n'est
  jamais écrasée : une fenêtre te montre les deux (« Sur ce PC » / « Chez Firehouse », dates et tailles) et te laisse
  choisir ; « Garder celle de ce PC » est choisi d'office. Si tu reprends celle de Firehouse, celle de ce PC est d'abord
  mise à l'abri.
- Après une restauration complète (nouveau PC, reformatage), les parties de tes jeux PC sont remises toutes seules
  là où elles manquent, avec un bilan ; celles d'un jeu pas encore installé attendent son installation.
- Les parties du nuage Steam ne sont pas remises par Frogtend : Steam s'en charge.
- Plus sûr : un téléchargement coupé ne pose jamais une partie incomplète ; un remplacement interrompu est défait.

## 0.223.1 — Sauvegarde : ce qui est déjà chez Firehouse est reconnu

- Corrigé : chaque sauvegarde comptait tous les fichiers comme « envoyés », même ceux déjà chez Firehouse (rien
  n'était renvoyé pour autant, mais le message était faux). Frogtend relit maintenant bien la liste de ce qui est
  déjà chez Firehouse : « rien n'avait changé » quand rien n'a changé.
- Plus solide : toute réponse compressée de Firehouse est désormais lue correctement, même quand Frogtend ne l'a pas demandée.

## 0.223.0 — ☁ Les parties de tous tes jeux PC chez Firehouse

- Nouveau : la sauvegarde envoie maintenant chez Firehouse les parties de TOUS tes jeux PC mises à l'abri (à la main
  ou après une partie), pas seulement celles des émulateurs. Après un reformatage ou sur un autre PC, elles pourront
  revenir (la restauration arrive au prochain lot).
- Seuls les fichiers qui ont changé repartent : la première fois est la plus longue, les suivantes sont rapides.
- Avant d'envoyer, Frogtend vérifie la place qu'il te reste chez Firehouse et te dit ce qui manque, au lieu d'échouer
  au milieu. Options ▸ Sauvegarde montre la place utilisée (pour tous tes profils et tous tes PC).
- Un fichier qui ne peut pas partir (verrouillé, abîmé en route…) n'arrête plus tout : il est compté, dit, et
  réessayé à la prochaine sauvegarde ; sa copie déjà chez Firehouse reste.
- Des parties restées seulement dans OneDrive ne sont jamais téléchargées pour l'envoi : leurs anciennes copies
  restent chez Firehouse.
- L'envoi se met en pause pendant que tu joues, et la sauvegarde d'après une partie attend la fin de l'abri.
- Une sauvegarde automatique plus grosse que ton seuil (200 Mo d'office) n'envoie rien : elle te demande de la lancer
  toi-même.

## 0.222.0 — 🛟 Tes parties mises à l'abri toutes seules

- Nouveau : après chaque partie d'un jeu PC, Frogtend attend que le jeu ait fini d'écrire (jusqu'à 10 minutes), puis
  met tes parties à l'abri sur ce PC. Si rien n'a changé, il ne fait rien et ne dit rien. Sur la fiche : « 🛟 Dernier
  abri : … ». S'il n'a pas pu (parties seulement dans OneDrive, plus de 2 Go, jeu inconnu de Firehouse…), une ligne
  le dit sur la fiche, et il réessaie à la partie suivante. Rien ne se télécharge depuis OneDrive sans ton oui.
- Nouveau : avant de retirer, réinstaller ou modder un jeu PC, Frogtend met d'abord ses parties à l'abri (aussi celles
  rangées dans Documents ou AppData). Si c'est impossible, une fenêtre te laisse choisir : réessayer, continuer sans
  abri (avec une seconde confirmation) ou annuler.
- Nouveau : un interrupteur « Mettre mes parties à l'abri sur ce PC après chaque partie », allumé d'office, dans
  Options ▸ Sauvegarde et dans les réglages de Taodbox.
- Nouveau : « 🛟 Mes abris » dit pourquoi chaque abri a été fait (à la main, après une partie, avant un mod…) ; une
  longue liste montre les plus récents et « Voir les N plus anciens ».
- Changé : on ne peut plus changer de profil pendant qu'un jeu tourne.
- Ces abris restent sur ce PC : l'envoi chez Firehouse viendra au prochain lot.

## 0.221.1 — ☁ Parties dans OneDrive, et l'affiche de TerraScape

- Nouveau : des parties seulement dans ton nuage OneDrive ? « 🛟 Mettre mes parties à l'abri » propose de les
  télécharger d'abord (nombre de fichiers et taille annoncés, progression affichée), puis les met à l'abri ; ou de
  mettre à l'abri sans elles. Rien ne se télécharge sans ton oui. « 📁 Où sont mes parties » dit maintenant quand des
  fichiers sont seulement dans ton nuage.
- Corrigé : TerraScape (et tout jeu Epic installé) perdait son affiche à chaque ouverture de Taodbox ou de la page
  Boutiques, puis la retrouvait à l'ouverture du profil. Une carte garde désormais son image.

## 0.221.0 — 🛟 Mettre mes parties à l'abri (lot S, étape 2)

- Nouveau : « 🛟 Mettre mes parties à l'abri » dans « 📁 Où sont mes parties », pour tout jeu PC, aussi dans Taodbox à
  la manette. Frogtend compte d'abord tes parties (rien n'est copié avant ton accord), annonce combien de fichiers et
  quelle taille, dit dans quel profil elles seront rangées, puis copie et vérifie chaque fichier. Si rien n'a changé
  depuis ta dernière copie, il ne recopie rien — mais il te dit toujours ce qu'il n'a jamais pu copier.
- Un endroit qui ne peut pas être copié (fichier utilisé, dossier trop gros) est signalé, les autres sont quand même
  mis à l'abri. Les fichiers OneDrive « en ligne seulement » ne sont jamais téléchargés pour l'occasion. Refusé tant
  que le jeu tourne, ou si ses parties ont été écrites il y a moins d'une minute.
- La liste « 🛟 Mes abris » montre tes copies de ce jeu (date, fichiers, taille). Les copies des autres profils n'y
  apparaissent jamais.
- Jeux Steam : les parties prises hors du nuage de Steam gardent désormais leur endroit d'origine, pour pouvoir être
  remises plus tard. Chacun garde sa dernière copie à lui dans sa sauvegarde chez Firehouse, même si un autre profil
  joue au même jeu ; une copie incomplète ne fait jamais disparaître la précédente.
- Les copies faites par Frogtend avant un mod, une réinstallation ou un retrait sont maintenant notées à ton profil.

## 0.220.1 — 📁 Où sont mes parties : les dossiers rangés par numéro de compte

- Corrigé : chez Seb, Age of Empires IV montrait « …\Users\(UserID)\Savegames », un repère que la source n'avait pas
  remplacé (corrigé aussi chez Firehouse, contrat 1.50). Frogtend ne prend plus jamais un repère entre parenthèses ou
  crochets pour un nom de dossier, et trouve maintenant les dossiers rangés par numéro de compte Steam (le numéro long
  de 17 chiffres comme le court), en ne gardant que celui de TON compte quand il le reconnaît.
- Les fiches déjà vues sont relues une fois, pour profiter des corrections de Firehouse.
- L'abri des parties Steam ne prend jamais le dossier d'un autre compte Steam.

## 0.220.0 — 📁 Où sont mes parties (lot S, étape 1)

- Nouveau : pour chaque jeu PC, quelle que soit sa boutique (Steam, GOG, Epic, Xbox, Ubisoft, Amazon, jeux importés
  ou de Firehouse), la fiche du jeu montre « 📁 Où sont mes parties » : les dossiers où le jeu range ses parties sur ce
  PC, combien de fichiers et quelle taille, et un bouton pour ouvrir le dossier. Aussi dans Taodbox (⚙ Gérer), en
  lecture seule, à la manette.
- L'information vient de Firehouse, qui reconnaît maintenant chaque jeu par le numéro de sa boutique (GOG), son
  identifiant (Xbox) ou le nom de son dossier d'installation (Epic, Ubisoft, Amazon), toujours vérifié avec son titre.
  Quand Firehouse ne connaît pas un jeu, Frogtend le dit au lieu de deviner. Firehouse n'est interrogé qu'à
  l'ouverture de la fiche d'un jeu, au plus une fois par mois, et chaque personne garde sa propre liste.
- Rien n'est copié pour l'instant : c'est la base des prochaines étapes (mise à l'abri, envoi chez Firehouse,
  restauration, futur éditeur de sauvegardes).
- Corrigé : les dossiers rangés dans OneDrive (Documents redirigé) étaient pris pour des raccourcis et jamais lus ;
  la mise à l'abri des parties Steam hors nuage les manquait aussi.
- Les triches, mods et avis anti-triche des jeux de boutique et importés profitent de la même reconnaissance.

## 0.219.2 — 🟣 GOG : les cartes « Jeu GOG 1234… » partent vraiment

- Corrigé : en 0.219.1, ton compte affichait bien 197 jeux, mais les 10 cartes à numéro restaient dans la ludothèque
  (Frogtend garde toujours une carte déjà rangée). Maintenant, une carte GOG que GOG classe à coup sûr comme pas un jeu
  (code de réduction, extension, paquet, avatar) est retirée à la mise à jour, seulement si elle n'est ni installée,
  ni jouée, ni réunie à une autre copie.

## 0.219.1 — 🟣 GOG : plus de cartes « Jeu GOG 1234… »

- Corrigé : chez Seb, après l'ajout du compte de GOG Galaxy, 11 cartes n'avaient qu'un numéro (« Jeu GOG 1182612231 »).
  La base de fiches de GOG ne les connaissait pas ; Frogtend demande maintenant aussi au catalogue public de GOG ce que
  c'est. Les codes de réduction, extensions (DLC), avatars et paquets Amazon ne font plus de carte ; un vrai jeu
  (Dragons of Flame) prend son nom et sa vignette. Résultat attendu : le même nombre de jeux que dans GOG Galaxy.

## 0.219.0 — 🟣 GOG : plusieurs comptes par profil (lot C4b)

- Nouveau : tu avais deux comptes GOG sans le savoir, celui de GOG Galaxy (Cyberpunk, Horizon…) et celui de Frogtend
  (les jeux Prime). Dans 🛒 Boutiques, « ➕ Ajouter un compte GOG » ouvre la page de connexion de GOG : les jeux des
  comptes sont réunis dans ta ludothèque, avec une seule carte pour un jeu que tu as deux fois.
- Chaque compte a sa ligne (ton pseudo GOG, ou « Compte GOG 1, 2… » ; jamais ton numéro) et son bouton « Oublier » :
  Frogtend ne lit plus ce compte et oublie sa connexion ; tes jeux restent dans la ludothèque, les jeux installés ne
  bougent pas. « 🔄 Mettre à jour mes jeux GOG » relit tous les comptes, avec un seul message à la fin.
- Frogtend te dit quand GOG Galaxy est ouvert sur un autre compte. Pour installer un jeu de l'autre compte, il te
  prévient avant d'ouvrir Galaxy (« Ouvrir quand même » ou « Annuler »). Un jeu installé de l'autre compte se lance
  directement, seulement quand Frogtend en est sûr ; dans le doute, il passe toujours par Galaxy (sauvegardes dans le
  nuage).
- Compte lié à Google : si Google refuse la fenêtre de connexion, Frogtend te dit de définir un mot de passe sur gog.com
  et de te connecter avec ton adresse et ce mot de passe.
- Corrigé : sur un PC où deux personnes utilisent GOG Galaxy, leurs jeux ne se mélangent plus.
- ⚠ Revenir à la 0.218 ferait perdre la liste des comptes GOG ajoutés : les jeux restent dans la ludothèque, mais il
  faudrait rajouter ces comptes.

## 0.218.2 — 🟣 GOG : ton compte reconnu par la connexion façon Galaxy

- Corrigé : après ta reconnexion, Frogtend refusait la connexion façon Galaxy en la croyant « d'un autre compte ». GOG
  donne en fait deux numéros au même compte (celui du site et celui de Galaxy) ; Frogtend comparait les mauvais. Il
  compare maintenant le bon, et lit ta bibliothèque avec le numéro Galaxy.

## 0.218.1 — 🟣 GOG : la connexion façon Galaxy depuis « Mettre à jour »

- Corrigé : chez Seb, GOG demandait de confirmer la connexion façon Galaxy, mais sa page ne pouvait s'afficher que juste
  après « Se connecter à GOG » ; « 🔄 Mettre à jour mes jeux GOG » abandonnait donc en silence et gardait 88 jeux.
  Maintenant, ce bouton ouvre aussi la page de GOG quand elle est nécessaire (jamais à l'ouverture de Frogtend ni
  pendant une partie). Une fois connecté, les lectures suivantes se font seules.
- La ligne « liste partielle » de 🛒 Boutiques dit quoi faire.

## 0.218.0 — 🟣 GOG : tous tes jeux, comme dans GOG Galaxy (lot C5)

- Nouveau : Frogtend se connecte à GOG comme GOG Galaxy. Il voit donc les MÊMES jeux que Galaxy (chez Seb : environ
  197 au lieu de 88), par exemple Horizon Zero Dawn et Cyberpunk 2077, même si GOG Galaxy n'est pas installé sur ce PC.
- Si tu es déjà connecté à GOG dans Frogtend, il n'y a rien à faire : ça se fait tout seul, sans fenêtre (la première
  fois, jusqu'à quelques minutes : Frogtend lit la fiche de chaque jeu). Sinon, « 🔑 Se connecter à GOG » : la page
  officielle de GOG s'ouvre, comme avant ; si GOG te redemande de te connecter, sa fenêtre s'affiche et Frogtend te le dit.
- Les jaquettes des jeux GOG sont maintenant les vraies jaquettes (verticales), comme dans Galaxy.
- Les licences offertes par Amazon Prime / Luna, les DLC et les anciennes éditions remplacées ne font pas de carte à
  part (comme dans Galaxy) ; un jeu n'a qu'une seule carte.
- Ta connexion est gardée dans le coffre de Windows, jamais dans un fichier ; Frogtend ne voit jamais ton mot de passe.
- Un jeu que la page « Mes jeux » de gog.com montre reste toujours dans ta ludothèque.
- Si GOG ne répond pas (ou seulement en partie), Frogtend garde tous les jeux déjà connus : aucun jeu ne disparaît, et
  🛒 Boutiques dit « liste partielle de GOG pour l'instant » ; il réessaie à la lecture suivante.

## 0.217.3 — 🟣 GOG : sonder la bibliothèque de GOG Galaxy

- En cours : les 72 numéros en plus vus la dernière fois sont surtout des licences « Amazon Prime / Luna ». GOG Galaxy
  (197 jeux) lit SA bibliothèque, pas la liste du site (88). Cette version essaie de lire cette bibliothèque avec ta
  connexion GOG et note dans le journal combien de jeux elle contient et de quel type. Le jeton de ta session reste en
  mémoire le temps de la lecture : jamais écrit ni noté. Rien ne change dans ta ludothèque.

## 0.217.2 — 🟣 GOG : chercher la liste complète

- En cours : la liste de gog.com utilisée jusqu'ici n'annonce que 88 jeux (GOG Galaxy en montre 197). Cette version
  interroge, en plus, la liste complète des jeux possédés de GOG et note dans le journal seulement des nombres, pour
  choisir la bonne source. Rien ne change dans ta ludothèque.

## 0.217.1 — 🟣 GOG : comprendre les jeux qui manquent

- En cours : Seb a 197 jeux GOG, Frogtend n'en a lu que 88. Cette version écrit dans le journal le bilan de chaque
  lecture (combien de jeux GOG annonce, combien de pages, quels numéros de jeux ont été écartés), pour trouver la cause.
  Jamais ton compte, ton nom ni un cookie.

## 0.217.0 — 🟣 Tous tes jeux GOG dans ta ludothèque (lot C4a)

- Nouveau : une fois connecté à GOG dans Frogtend (la connexion faite pour le jeu offert compte aussi), TOUS les jeux
  de ton compte GOG entrent dans ta ludothèque, même ceux qui ne sont pas installés, et même ceux que tu as cachés sur
  gog.com. Ils sont marqués « pas installés » ; « ⬇ Installer » passe par GOG Galaxy. Pas besoin de GOG Galaxy pour
  les voir (sans lui, le message le dit : « installe GOG Galaxy pour les installer »).
- Tes jeux GOG sont relus tout seuls à chaque ouverture de Frogtend, sans message sauf s'il y a des jeux nouveaux. À
  la main : 🛒 Boutiques ▸ 🟣 Mon compte GOG ▸ « 🔄 Mettre à jour mes jeux GOG ». Juste après la connexion (quand tu
  fermes la fenêtre de GOG, celle de la connexion ou celle du jeu offert qui te demandait de te connecter), tes jeux
  sont lus aussitôt.
- Si ta connexion à GOG a expiré, Frogtend le dit (une fois par jour, jamais pendant une partie) ; tes jeux restent
  dans ta ludothèque.
- Un seul bloc « 🟣 Mon compte GOG » dans 🛒 Boutiques, juste sous celui de Steam : la connexion, tes jeux, puis le jeu
  offert du moment (« 🎁 Récupérer », comme avant).
- Un jeu que GOG Galaxy montrait déjà n'apparaît qu'une fois, avec le titre, le temps de jeu et les succès que Galaxy
  connaît. Taodbox montre aussi ces jeux « à installer ».
- Un jeu GOG installé reste « installé » même si Frogtend n'arrive pas à relire les jeux GOG de ce PC un jour.
- Frogtend ne garde que le numéro de ton compte GOG : jamais ton mot de passe, ton nom, ton adresse e-mail ni un
  cookie.

## 0.216.1 — 🛒 Boutiques : Steam avec les autres comptes

- Changé (demandé par Seb) : « Mon compte Steam » est maintenant avec Epic, PlayStation Plus, GOG et Prime Gaming,
  au lieu d'être isolé sous « Mes jeux installés ».
- Confirmé par Seb le 21/11 : « Oublier ce compte » puis « Se connecter à Steam » redemande bien un compte.

## 0.216.0 — 🎮 Steam : changer de compte (lot C3)

- Nouveau : « Oublier ce compte » est aussi dans 🛒 Boutiques ▸ Mon compte Steam. Il oublie ton compte ET te
  déconnecte de Steam dans Frogtend (pas dans l'application Steam) : à la connexion suivante, Steam demande vraiment
  un compte, tu peux en prendre un autre. Tes jeux restent dans ta ludothèque ; ta connexion à Epic ne bouge pas.
- Si Frogtend n'a pas pu vérifier la déconnexion, il le dit et explique quoi faire sur la page de Steam.
- Messages plus justes : « reconnecte-toi » seulement quand Steam dit que tu n'es plus connecté. Si Steam a changé sa
  page ou est en maintenance, Frogtend le dit au lieu de te faire te reconnecter pour rien.

## 0.215.3 — 🛋 Taodbox : « À installer » lisible

- Corrigé : en taille Grande, la pastille des jeux à installer était coupée (« À in… »). Elle s'adapte maintenant à
  la largeur de la jaquette et se lit en entier.
- Confirmé par Seb le 21/11 : les 142 jeux de son compte Steam sont dans la ludothèque, et « ⬇ Installer » ouvre
  Steam.

## 0.215.2 — 🎮 Steam : lire ses jeux autrement

- Corrigé (à confirmer) : Steam refusait la demande faite par Frogtend lui-même (journal : « statut 302 »). C'est
  maintenant la page de la boutique, dans ton navigateur Frogtend, qui donne le jeton de ton compte, comme Steam le
  fait pour lui-même. Le jeton n'est toujours ni gardé, ni écrit, ni noté.

## 0.215.1 — 🎮 Steam : « connexion expirée » à tort

- Corrigé (à confirmer) : l'import des jeux Steam disait « connexion expirée » alors que tu venais de te connecter.
  Frogtend ouvre maintenant la vraie page de la boutique Steam (cachée, sans rien cliquer) pour que Steam renouvelle
  ta connexion, avant de lire tes jeux.
- Le journal dit à quelle étape ça bloque (sans jamais aucun mot de passe, cookie ni jeton).

## 0.215.0 — 🎮 Tous tes jeux Steam dans ta ludothèque (lot C2)

- Nouveau : une fois connecté à Steam, TOUS les jeux de ton compte entrent dans ta ludothèque, même ceux qui ne sont
  pas installés (« ⬇ Installer » ouvre Steam). Sans clé d'API, et même si ton profil Steam est privé.
- Quand : juste après la connexion, à chaque ouverture de Frogtend (discrètement : un message seulement s'il y a de
  nouveaux jeux), et à la main avec « 🔄 Mettre à jour mes jeux Steam » dans 🛒 Boutiques.
- Taodbox : tes jeux Steam pas installés y apparaissent « à installer ».
- Si ta connexion à Steam expire, Frogtend le dit (« 🔑 Connexion expirée », bouton « Me reconnecter à Steam ») ; tes
  jeux déjà importés restent.
- « Oublier ma connexion Steam » ne retire plus aucun jeu de ta ludothèque. Si un profil se connecte à un AUTRE compte
  Steam, les jeux de l'ancien compte jamais installés ni joués s'en vont ; les autres restent (ta décision).
- Sécurité : le jeton de Steam n'est jamais gardé (relu à chaque fois par Frogtend lui-même, jamais écrit ni noté), et il
  doit appartenir au compte connecté.

## 0.214.6 — 🎁 La fenêtre du droit de rétractation d'Epic

- Corrigé : après « Add to library », Epic ouvre une fenêtre « droit de rétractation » (« I Accept » / « J'accepte »).
  Frogtend ne la cliquait pas, et la commande n'aboutissait jamais. Il l'accepte maintenant (jamais « Annuler »).
- La page de commande d'Epic est aussi reconnue en français (« Ajouter à la bibliothèque », « C'est gratuit… »).
- Le remerciement d'Epic ne compte que s'il est vraiment affiché, et « à toi » demande toujours la preuve d'Epic.

## 0.214.5 — 🎁 « À toi » seulement avec la preuve d'Epic

- Corrigé (important) : la 0.214.4 a dit « Mark of the Deep est à toi ! » alors que le jeu n'était PAS dans ta
  bibliothèque Epic. Désormais, après la commande, Frogtend recharge la page du jeu et ne dit « à toi » que si Epic
  y montre « In Library ». Sinon, la page s'affiche et tu finis toi-même.
- Le faux « obtenu » noté par la 0.214.4 est retiré tout seul : Mark of the Deep redevient « à obtenir ».

## 0.214.4 — 🎁 « Add to library » d'Epic, pour de bon

- Corrigé : la commande de Mark of the Deep était encore refusée, parce que le prix d'origine (19,50 €) reste écrit dans
  la fenêtre. Pour « Add to library », c'est maintenant la phrase d'Epic « This is free » qui décide (un achat payant
  passe toujours par « Place Order » et un moyen de paiement). Un « Total » non nul fait toujours tout refuser, et le
  journal dit les montants vus quand une commande est refusée.

## 0.214.3 — 🎁 La nouvelle page de commande d'Epic

- Corrigé : après « Get », Epic montre maintenant une nouvelle fenêtre « This is free… Add to library ». Frogtend la
  prenait pour une vérification humaine (elle contient un contrôle invisible qui ne demande rien) et s'arrêtait.
  Il reconnaît désormais « Add to library » et le clique seulement si Epic écrit « This is free » et que tous les prix
  affichés sont à 0 €. Seule une vraie vérification affichée à l'écran l'arrête encore.

## 0.214.2 — 🎁 Obtenir un jeu offert d'Epic, et prévenu quand la connexion expire

- Corrigé : « Obtenir » sur Mark of the Deep s'arrêtait sur « pas gratuit » et montrait la page sans cliquer « Get ».
  Frogtend voyait un prix (le prix barré, ou un contenu additionnel payant) avant que le bouton « Get » n'apparaisse.
  Il attend maintenant que la page soit complète, ignore les autres produits (éditions, contenus additionnels), et ne
  clique toujours JAMAIS sur un bouton payant.

- Nouveau : si ta connexion à Epic expire (Epic la coupe de temps en temps), Frogtend te le dit à l'ouverture de ton
  profil ou de 🛒 Boutiques : « Ta connexion à Epic a expiré… ». Un clic sur « Se connecter à Epic », puis sur ton
  compte, suffit en général. Seuls les profils déjà connectés à Epic sont vérifiés.

## 0.214.1 — 🎁 Epic reconnu connecté

- Corrigé : dans 🛒 Boutiques, Epic proposait encore « 🔑 Se connecter à Epic » alors que tu l'étais déjà (connexion
  faite avant que Frogtend sache la retenir). Maintenant, à l'ouverture de 🛒 Boutiques, Frogtend regarde discrètement
  la boutique d'Epic (sans rien cliquer, sans fenêtre visible) et affiche le vrai état : « ✅ Connecté à Epic » ou
  « Se connecter ». S'il n'est pas sûr, il garde ce qu'il savait.

## 0.214.0 — 🔑 Se connecter à Steam par sa vraie page (lot C1)

- Nouveau : dans 🛒 Boutiques ▸ Mes jeux installés, « 🔑 Se connecter à Steam » ouvre la vraie page de connexion de
  Steam (avec Steam Guard). Ton mot de passe ne passe jamais par Frogtend ; seul ton numéro de compte Steam est gardé.
  Une fois connecté : « ✅ Connecté à Steam ». La liste de tes jeux possédés viendra à l'étape suivante (C2).
- La fenêtre de connexion ne peut aller QUE sur les pages de Steam ; le fichier des boutiques de ton profil est écrit
  de façon sûre (jamais à moitié, jamais écrasé s'il est illisible).
- La clé d'API Steam reste possible en secours ; si elle appartient à un autre compte que celui connecté, Frogtend le
  dit au lieu de mélanger les deux.

## 0.213.2 — 🎁 Un jeu offert déjà à toi n'est plus « à obtenir »

- Corrigé : dans 🛒 Boutiques ▸ Jeux offerts, un jeu Epic que tu as DÉJÀ (Knightica) proposait encore « Obtenir ». Il
  est maintenant marqué « ✅ Dans ta bibliothèque » tout seul, d'après le compte Epic de ce PC — seulement si ton profil
  a accepté « les jeux de mes comptes » (un autre membre de la famille, avec son propre compte Epic, n'est pas
  concerné).

## 0.213.1 — 🏷 Les icônes de Firehouse et du Disque

- Nouveau : les jeux venus de Firehouse portent son logo, et ceux importés du disque une petite icône de disque dur
  (aux couleurs du thème), au lieu des mots « Firehouse » et « Disque ».

## 0.213.0 — 🏷 Les icônes des boutiques

- Nouveau : sur les jeux, la pastille de la boutique (Steam, Epic, GOG, Ubisoft, EA…) montre maintenant la petite icône
  du lanceur installé sur ce PC, prise par Windows dans le lanceur lui-même (Frogtend n'embarque aucun logo). Sans
  lanceur (ou pour Xbox, Firehouse, Disque), le nom reste écrit. Plus tard, Firehouse pourra servir les icônes
  manquantes (demande transmise).
- Taodbox : la taille « Petite » est celle d'office (les trois restent au choix avec le bouton « 🔍 Taille »).

## 0.212.4 — 🔍 Taodbox : le cadre de sélection en entier

- Corrigé : dans Taodbox, le cadre orange du jeu choisi était coupé en bas de la grille ; il se voit maintenant en
  entier, et la grille défile en le gardant visible.

## 0.212.3 — 🔍 Taodbox : le bouton Taille compte vraiment

- Corrigé : les jaquettes de Taodbox restaient petites (environ 80 px), et le bouton « 🔍 Taille » ne changeait
  presque rien. La taille vient maintenant de ce bouton : environ 115 px de large en Petite, 140 en Moyenne, 180 en
  Grande (écran 1080p) ; une rangée entière tient toujours, la grille défile avec la manette.

## 0.212.2 — 🔍 Taodbox : des jaquettes ni trop grandes ni trop petites

- Corrigé : en 0.212.1, les jaquettes de Taodbox étaient devenues minuscules. Elles sont plus grandes : la boutique
  d'origine (Steam, Epic…) est maintenant dans le coin de la jaquette, la ligne d'état n'apparaît que si elle dit
  quelque chose, et le bandeau du haut est plus fin. La pastille « ⬇ À installer » tient sur une ligne.

## 0.212.1 — 🔍 Taodbox à la bonne taille

- Corrigé : dans Taodbox, tout était beaucoup trop gros sur un écran 1080p (4 jaquettes par ligne, qui dépassaient le
  bas de l'écran). Les tailles suivent maintenant la hauteur de l'écran : plus de jeux par ligne, et au moins deux
  rangées entières visibles, titre compris. Le menu en jeu suit la même taille.
- Nouveau : le bouton « 🔍 Taille : Moyenne » en haut de Taodbox (A pour passer à Petite, Moyenne ou Grande, tout de
  suite à l'écran). Aussi dans ⚙ Options ▸ Apparence. « Grande » pour une télé regardée de loin.

## 0.212.0 — 🛒 Les jeux de tes comptes Epic et Ubisoft, même pas installés

- Nouveau : Frogtend retrouve aussi les jeux que tu POSSÈDES sur Epic Games et Ubisoft Connect (d'après ce que leurs
  lanceurs gardent sur ce PC), sans connexion. Ils viennent du compte ouvert sur ce PC : chaque profil choisit UNE fois
  s'il les veut dans sa ludothèque (changeable dans ⚙ Options ▸ Comptes ▸ 🛒 Mes jeux installés). Ils arrivent
  « pas installés », avec ⬇ Installer par la boutique ; un jeu qui disparaît d'un compte reste dans ta ludothèque.
- Taodbox : les jeux à installer sont dans la grille (pastille « ⬇ À installer ») ; A lance l'installation par la
  boutique, dont la fenêtre peut demander la souris (⊞/Guide pour revenir à Frogtend).
- Les jaquettes des boutiques sont gardées en petite taille (plus de grandes images qui remplissent le disque).
- À savoir : le lanceur Epic écrit certains titres sans leurs signes (« Les Sims? 4 ») ; Frogtend en répare la plupart.

## 0.211.1 — Les jeux Xbox suivis, et le message des nouveaux jeux

- Corrigé : un jeu Xbox / Microsoft Store (Minecraft…) se lançait, mais Frogtend ne le voyait pas (« Lancement… » sans
  fin, menu en jeu inactif) : son dossier annoncé n'est qu'un renvoi vers le vrai dossier du jeu, que Frogtend suit
  maintenant jusqu'au bout.
- Corrigé : le message « 🎮 N nouveaux jeux trouvés sur ce PC » s'affiche bien, et la barre des systèmes (le nombre de
  jeux Windows) se met à jour après l'import.

## 0.211.0 — 🛒 Tes jeux PC installés entrent tout seuls

- Nouveau : à chaque ouverture de ton profil, Frogtend retrouve tout seul les jeux INSTALLÉS sur ce PC par Steam, Epic,
  GOG (même sans GOG Galaxy), Ubisoft Connect, Amazon Games, Xbox et Battle.net — sans clé d'API ni compte à relier. Un
  seul message, et seulement s'il y a du nouveau. Jouer et Installer passent par le lanceur de la boutique. Un jeu
  désinstallé ne disparaît pas : il reste, « pas installé », avec son temps de jeu. Désactivable : ⚙ Options ▸ Comptes
  ▸ 🛒 Mes jeux installés.
- 🛒 Boutiques : une ligne par boutique (jeux trouvés, ou lanceur absent) ; GOG Galaxy et la clé Steam restent en
  secours. Taodbox : les jeux des boutiques sont dans la grille principale ; un jeu pas installé n'y est plus proposé.
- Jeux offerts d'Epic : un jeu déjà dans ta bibliothèque est reconnu (« ✅ Dans ta bibliothèque ») ; « ✅ Connecté » au
  lieu de « Se connecter » ; la connexion par Google (ou Apple, Xbox…) marche dans la fenêtre d'Epic. Prudence : le jeu
  n'est commandé que si le total affiché vaut exactement 0 €.
- Corrigé : une partie lancée par une boutique dont le chemin s'écrit avec des « / » (Ubisoft) est bien suivie.

## 0.210.0 — 📊 Les images par seconde pour plus d'émulateurs, les DLC en français

- Nouveau : « Compteur de fluidité » dans le menu en jeu (bouton Xbox) aussi pour DuckStation, PCSX2, Dolphin, PPSSPP,
  Cemu et Vita3K. Ton choix vaut pour tous tes jeux, à partir de la partie suivante (aucun de ces émulateurs ne sait le
  changer pendant le jeu). Impossible chez Ryubing, Azahar, xemu, Xenia, mGBA, DOSBox et BigPEmu : leur compteur n'existe
  pas dans l'image du jeu (barre d'état cachée en plein écran, titre de fenêtre…) ; la couche de performances de la
  carte graphique (NVIDIA : Alt+R) marche partout.
- Nouveau : les mises à jour et DLC Switch portent leur nom FRANÇAIS officiel (« Nouvelles tenues », « Quêtes
  additionnelles », « Mise à jour 1.2.0 »…), donné par Firehouse ; sinon leur nom d'origine.
- Ryubing : la fenêtre noire de la console ne s'ouvre plus au lancement d'un jeu (cachée une fois pour chaque personne ;
  rallumée dans Ryubing, elle reste rallumée).

## 0.209.0 — 🧩 Les fiches des mods Switch, et des noms de DLC lisibles

- Nouveau : chaque mod Switch montre sa description en français, sa sorte (amélioration technique, contenu, apparence,
  triche) et « ⭐ Recommandé » pour les plus utiles ; la liste commence par eux.
- Confidentialité : un mod réservé aux adultes, téléchargé par un admin, n'existe que pour les profils à qui Firehouse le
  sert — jamais montré, jamais nommé au journal, jamais utilisé en jeu pour les autres (dans Eden, commun à la maison, il
  est coupé et porte un nom neutre ; s'il ne peut pas l'être, la partie ne se lance pas). Par prudence, un mod dont
  Firehouse n'a pas encore écrit la fiche est traité de la même façon.
- Corrigé : les DLC Switch portent leur vrai nom (« Additional Quests », « New Attire »… au lieu du titre du jeu partout),
  et la mise à jour s'appelle « Version 1.2.0 ».
- Corrigé : « certains dossiers sont trop profonds » ne s'affiche plus pour tous les jeux Switch dès qu'un mod est
  téléchargé.
- Tes parties : la mise à l'abri n'en refait plus une copie quand elles n'ont pas changé depuis la précédente (comparées
  octet par octet) — le disque ne se remplit plus à chaque changement de profil.
- Pour comprendre une partie qui resterait « en cours » : le journal dit, toutes les 10 minutes, quels programmes la
  gardent ouverte.

## 0.208.1 — Fin de partie plus sûre, et mieux notée

- Corrigé : l'annonce de fin de partie à Firehouse ne peut plus retenir la fin d'une partie (au plus 90 s) ; la partie
  se termine toujours.
- Le journal note maintenant chaque étape de la fin d'une partie, et la mise à l'abri des parties faite avant de
  changer les mods Switch (pour comprendre une partie restée « en cours », vue le 18/11 avec Eden).

## 0.208.0 — 🧩 Les mods Switch, choisis par Firehouse, réglables jusque dans le canapé

- Nouveau : dans le panneau 📦 d'un jeu Switch, une partie « 🧩 Mods » montre les mods que Firehouse propose pour ce
  jeu (validés par un admin) : ce qu'ils font, leur auteur, leur licence. « ⬇ Télécharger (X Mo) » après ton accord ;
  ensuite, un interrupteur par mod, pour ce jeu et toute la maison, avec Ryubing comme avec Eden.
- Un mod qui ne va pas avec la version de ton jeu est grisé, avec la raison : il n'est jamais mis en place. Deux mods
  qui ne vont pas ensemble ne s'allument jamais ensemble.
- Prudence : avant la première partie qui change quoi que ce soit aux mods, tes parties de ce jeu sont mises à l'abri ;
  si c'est impossible, rien ne change et la fiche dit pourquoi. Un jeu attend que ses mods aient fini d'arriver.
- Quand Firehouse a une nouvelle version d'un mod, Frogtend la propose (« Mettre à jour ») ; tu peux choisir « à
  l'avenir, tout seul ».
- Nouveau dans Taodbox : Y sur un jeu Switch ▸ « 🧩 Mises à jour, DLC et mods » — tout se règle à la manette, depuis le
  canapé. En revenant, tu retombes sur le jeu que tu réglais.
- Corrigé : dans le panneau 📦, les noms longs ne sont plus coupés sur trois lignes à côté des interrupteurs.

## 0.207.0 — 📤 Partager avec la famille : les mises à jour et DLC Switch envoyés à Firehouse

- Nouveau : dans le panneau 📦 d'un jeu Switch, Frogtend dit ce que Firehouse n'a pas encore (« 📤 Firehouse n'a pas
  2 contenus de ce jeu (1,4 Go) ») et propose de les lui envoyer, pour qu'il les serve ensuite à toute la famille.
  Rien ne part sans ton accord : combien de fichiers, leur poids et la durée estimée sont annoncés ; tu peux aussi
  choisir « à l'avenir, envoyer tout seul » (⚙ Options ▸ 💾 Sauvegarde ▸ 📤 Partager avec la famille).
- L'envoi se fait en arrière-plan, un fichier à la fois, avec la moitié de ta connexion d'office (réglable « sans
  limite ») ; il se met en pause pendant une partie, reprend après une coupure ou un redémarrage, et « ✋ Arrêter
  l'envoi » l'arrête à tout moment.
- Jamais envoyés : le jeu lui-même, les clés, le logiciel de la console, tes parties, un fichier lié à un compte ou une
  console, un fichier que Firehouse a déjà refusé. Aucun chemin de ton PC ni nom de profil ne part.
- Nouveau : les mises à jour et DLC en forme compressée (.nsz) sont reconnus. Eden et Ryubing ne savent pas encore les
  utiliser : ils sont montrés sur la fiche avec cette raison, et peuvent être envoyés à Firehouse.
- Corrigé : un fichier ouvert par un autre programme pendant la lecture n'est plus noté « abîmé » pour toujours.

## 0.206.1 — 📦 Eden : le panneau dit ce qui se passe vraiment

- Corrigé : avec Eden, un DLC éteint alors qu'un autre reste allumé est quand même utilisé (Eden ne sait couper que
  tous les DLC ensemble). Le panneau affichait « Pas utilisé » ; il dit maintenant « ⚠ Éteint, mais Eden l'utilise »,
  et l'en-tête « 3 utilisés (dont 1 éteint qu'Eden garde) ». Avec Ryubing, rien ne change.

## 0.206.0 — 📦 Switch : c'est Frogtend qui choisit les mises à jour et DLC

- Nouveau : dans le panneau 📦 d'un jeu Switch, chaque mise à jour et chaque DLC a son interrupteur (« ✅ Utilisé » /
  « ⬜ Pas utilisé »), allumé d'office. Ton choix vaut pour ce jeu, avec Eden comme avec Ryubing, pour toute la
  maison : à chaque partie, Frogtend le remet en place. Un changement fait dans l'émulateur ne compte plus.
- Eden ne sait couper que tous les DLC ensemble : avec lui, ils restent tous actifs tant qu'un seul est allumé (la
  fiche le dit).
- Les retraits que tu avais déjà faits dans Ryubing ou Eden sont repris une fois : ils apparaissent éteints.
- Prudence : en éteignant un contenu, Frogtend te prévient, puis met tes parties de ce jeu à l'abri avant la partie
  suivante. Une mise à jour plus récente que tu aurais choisie dans Ryubing n'est jamais remplacée par une plus
  ancienne.

## 0.205.0 — ▶ Ouvrir l'émulateur seul

- Nouveau : sur la fiche d'un jeu et dans le panneau de la ludothèque, à côté de « ▶ Jouer avec… », le bouton
  « ▶ Ouvrir l'émulateur seul » ouvre l'émulateur SANS jeu, avec TON profil (tes réglages, tes parties, ta manette) et
  sans plein écran : pour gérer les DLC, les manettes ou les réglages directement dans l'émulateur. Pour l'instant :
  Ryubing, Eden, DuckStation, PCSX2 et Dolphin. Pas en Taodbox (l'interface d'un émulateur se pilote à la souris).
- Sa liste de jeux est remplie avec tes emplacements de la console.
- Pendant qu'il est ouvert, ▶ Jouer attend (« 🕹 … est ouvert : ferme-le pour jouer ») et on ne change pas de profil ;
  Firehouse est prévenu pour laisser la carte graphique. Le temps passé n'est compté à aucun jeu ; à la fermeture, tes
  parties sont sauvegardées comme après une partie.
- Corrigé : DuckStation, PCSX2 et Dolphin remplaçaient leur liste de dossiers de jeux à chaque partie (un dossier que
  tu y ajoutais disparaissait). Maintenant Frogtend n'ajoute que ce qui manque, garde tes dossiers, et ne remet jamais
  un dossier que tu as retiré. Dolphin cherche aussi dans les sous-dossiers (un dossier par jeu), sauf si tu as réglé
  ce point toi-même.

## 0.204.0 — 📦 Eden aussi : mises à jour et DLC tout seuls

- Avec Eden, la mise à jour et les DLC d'un jeu Switch sont maintenant donnés automatiquement au lancement, comme avec
  Ryubing : plus de cases à cocher ni de bouton « Installer » pour la Switch. Ils sont cherchés à côté du jeu et dans
  tes emplacements Switch (par exemple un dossier « Maj & DLC »), et reconnus à leur contenu, jamais à leur nom.
- Un même DLC rangé à deux endroits ne compte qu'une fois ; ce que tu retires toi-même dans Eden ou Ryubing reste
  retiré.
- La lecture des emplacements reste rapide (1,5 s au plus par lancement, la suite au lancement suivant) ; sa durée est
  notée dans le journal.
- Corrigé : la case à cocher géante dans la fiche d'un jeu (et sur quatre autres écrans) ; la ligne entière d'un
  contenu PS3 se coche en cliquant sur son nom.

## 0.203.0 — 📦 Ryubing : mises à jour et DLC utilisés tout seuls

- Avec Ryubing, la mise à jour la plus récente et les DLC rangés à côté d'un jeu Switch sont utilisés automatiquement,
  à chaque partie, sans rien demander (ta décision du 16/11). Frogtend vérifie chaque fichier en lisant son contenu
  (jamais d'après son nom) : seul ce qui appartient vraiment au jeu est utilisé.
- Ce que tu retires ou coupes toi-même dans Ryubing reste comme tu l'as laissé.
- La fiche du jeu (📦 Mises à jour et DLC) montre ce qui est utilisé, et pourquoi un fichier ne l'est pas.
- Corrigé : les DLC de Zelda Breath of the Wild (fichiers « T.L.O.Z.BOTW… ») n'étaient pas reconnus comme ceux du jeu.
- Plus sûr : Frogtend reconnaît les programmes d'une partie à leur heure de démarrage exacte (et plus à la seconde
  près) ; un autre programme qui reprenait le même numéro ne peut plus faire croire que la partie continue.

## 0.202.1 — Ryubing : le son et la photo du menu partent vraiment

- Corrigé : avec Ryubing, 🔇 Son et 📷 Photo du menu en jeu ne faisaient rien, sans le dire, et la fenêtre de Frogtend
  pouvait rester devant le jeu (qui restait en pause). Frogtend envoie maintenant toutes les touches de fonction, et
  rend toujours la main au jeu, même quand une action ne peut pas se faire (l'échec est noté dans son journal).
- Corrigé : ⏩ l'avance rapide de Ryubing n'accélérait rien (un Ryubing neuf règle sa vitesse à 0). Elle est mise à
  2 fois plus vite ; une vitesse que tu as choisie toi-même dans Ryubing est gardée.

## 0.202.0 — 🎮 Ryubing, l'autre émulateur Switch, tout réglé

- Ryubing (l'autre émulateur Switch, à côté d'Eden) s'installe sur accord depuis Firehouse, prêt à jouer sans rien
  toucher : clés posées, firmware de la console posé par Frogtend (sans clic), en français, région Europe, plein écran,
  pas de question en quittant, pas de recherche de mise à jour, ta manette Xbox au joueur 1.
- Chaque personne a son propre Ryubing : ses parties, ses réglages, ses captures, ses caches. Les parties partent dans
  ta sauvegarde chez Firehouse (jamais les clés) et reviennent sur un PC neuf, en bloc et sans rien écraser.
- Menu en jeu : 📷 Photo de l'écran, 🔇 Son coupé, ⏩ Avance rapide, 🔄 Recommencer (le jeu se ferme et repart), et
  🖼 effets d'image au prochain lancement (contours lissés, image adoucie, plus nette, pixels nets). Ton propre réglage
  d'image fait dans Ryubing passe avant.
- Pas de sauvegardes rapides (Ryubing n'en a pas) ; triches reportées (pas encore de source de triches Switch).
- Une autre manette que la Xbox One (dont celle du streaming) : le jeu se joue au clavier pour l'instant, et Frogtend le
  dit (elle sera ajoutée après un relevé).

## 0.201.0 — ⚡ Raccourcis en jeu, à la manette et au clavier

- ⚙ Options ▸ **⚡ Raccourcis en jeu** (nouvelle rubrique, après Émulateurs) : tous les raccourcis de Frogtend pendant
  une partie, à la manette ET au clavier. Ceux d'avant restent par défaut. Un choix déjà pris par un autre raccourci est
  grisé, et un bouton remet tout d'origine.
- 🎮 Manette : la sauvegarde et le chargement rapides se choisissent (Vue + LT, LB, RB, RT, Menu, ou aucun).
- ⌨ Clavier, nouveau : **Ctrl + Maj + F5** sauve, **Ctrl + Maj + F9** recharge, pendant la partie (pour les jeux dont
  le menu sait sauver). Si tu avais coupé les raccourcis de sauvegarde, ils restent coupés.
- L'image « 🎮 Les touches » du menu en jeu montre toujours ce qui est réglé.
- Corrigé : Ctrl + Maj + M n'est plus proposé pour ouvrir le menu (c'est aussi le son coupé de la PS3) ; deux
  sauvegardes rapides ne peuvent plus partir en même temps (DuckStation, PCSX2, Dolphin).

## 0.200.0 — Après « Sauver puis relancer », ta sauvegarde revient toute seule

- 💾 Après « Sauver puis relancer » (RetroArch, MAME, Jaguar), Frogtend demande à recharger ta sauvegarde dès que le
  jeu est prêt : tu reprends là où tu étais, avec tes changements. Si tu ouvres le menu avant, ou si le jeu met plus
  d'une minute à démarrer, rien n'est rechargé dans ton dos : le menu te dit de faire 📂 Charger.
- Jeu Jaguar avec une triche cochée : sa petite fenêtre des triches attend au démarrage, donc Frogtend ne charge pas à
  l'aveugle ; le menu te dit de faire 📂 Charger toi-même.
- 🔄 Recommencer repart toujours du début.

## 0.199.0 — 🔄 Relancer le jeu pour voir tes changements

- 🎮 Un réglage qui ne vaut qu'à la prochaine partie (effet d'image ou triches d'un jeu Jaguar, compteur de fluidité
  de la PS3…) : le menu en jeu propose « 🔄 Relancer le jeu pour voir tes changements ». Frogtend ferme le jeu et le
  relance tout seul, comme tu l'avais lancé.
- 💾 « Sauver puis relancer » quand l'émulateur le permet en sécurité (RetroArch, Jaguar, MAME) : la sauvegarde
  rapide est vérifiée sur le disque avant de fermer.
- 🔄 Recommencer pour les émulateurs qui n'en avaient pas (Switch, Switch 2, PSP, Wii U…) : le jeu se ferme et repart.
- Si l'émulateur restait figé et que Frogtend a dû le fermer, il ne relance pas tout seul : il te le dit.

## 0.198.0 — Switch 2 : Quitter ne laisse plus l'émulateur figé

- 🎮 Eden, Eglantine, Lichii : quand l'émulateur reste figé (« ne répond pas ») après ▶ Quitter, Frogtend l'arrête
  tout seul, au bout de 20 à 30 secondes. Seulement s'il est figé depuis 20 secondes ET n'écrit plus rien depuis
  10 secondes (sa dernière sauvegarde a donc fini de s'écrire). S'il pose une question, Frogtend n'y touche pas.

## 0.197.0 — La photo qu'on vient de prendre est tout de suite dans la galerie

- 📷 Pendant une partie, 📷 Mes captures montre aussi la photo prise juste avant (il fallait parfois en prendre une
  autre pour voir la précédente, vu par Seb avec Lichii).

## 0.196.0 — Switch 2 : Recommencer retiré

- 🎮 Eden, Eglantine, Lichii : 🔄 Recommencer est retiré du menu en jeu. Le redémarrage d'Eglantine la faisait
  planter. Pour recommencer : quitte le jeu et relance-le.
- Photo de l'écran, Son coupé et Turbo restent, dans ⚙ Options du jeu.

## 0.195.0 — Jaguar : 🔄 Recommencer dans le menu en jeu

- 🎮 Le menu en jeu de BigPEmu gagne 🔄 Recommencer, comme les autres consoles : Frogtend lie une touche (F16) à son
  action « Reload Image », en plus de tes touches (jamais à la place). Le bouton apparaît dès que la touche est en
  place, à partir de ta prochaine partie.

## 0.194.0 — Switch 2 (Eglantine, Lichii) : plus d'actions dans le menu en jeu

- 🎮 Le menu en jeu d'Eden, d'Eglantine et de Lichii gagne 📷 Photo de l'écran, 🔇 Son coupé, ⏩ Turbo et
  🔄 Recommencer, comme les autres consoles. Chacune n'apparaît que si son raccourci est encore celui d'origine
  (Frogtend ne devine jamais une touche que tu as changée).
- 📷 La photo arrive dans 📷 Mes captures. Frogtend retire une fois la fenêtre « Enregistrer sous » qu'Eden ouvrait
  à chaque photo.
- 🔇 Le son coupé par le menu revient tout seul à la partie suivante.
- Pas de sauvegardes rapides : ces émulateurs n'en ont pas.

## 0.193.0 — Tes captures d'écran dans ta sauvegarde

- 📷 La sauvegarde chez Firehouse emporte maintenant tes captures d'écran (seulement les tiennes), avec leur jeu,
  leur console et leur date. Seules les nouvelles partent à chaque sauvegarde.
- Sur un PC neuf, la restauration les remet dans ton dossier des captures, rangées comme avant, et elles
  reviennent dans 📷 Mes captures (ton fond choisi aussi). Jamais par-dessus une image déjà là. Sans dossier des
  captures, Frogtend te dit qu'elles attendent : elles arrivent dès que tu le choisis.
- Déplacer le dossier des captures ne les fait plus disparaître de 📷 Mes captures.
- Un disque des captures débranché ne fait plus rien oublier : les captures reviennent quand il est rebranché.

## 0.192.0 — BigPEmu : la photo d'écran arrive vraiment dans 📷 Mes captures

- 📷 Jeux Jaguar : BigPEmu donne le même nom à la première photo de chaque partie, par-dessus celle de la fois
  d'avant. Frogtend la prenait pour l'ancienne et ne la rangeait pas. Il regarde maintenant aussi l'heure à laquelle
  la photo a été écrite : une photo prise pendant la partie est rangée, même sous un nom déjà vu.

## 0.191.0 — BigPEmu : les photos d'écran dans 📷 Mes captures

- 📷 Jeux Jaguar : une photo prise pendant la partie (menu ▸ ⚙ Options du jeu ▸ Photo de l'écran) arrive dans ton
  dossier des captures et dans 📷 Mes captures, comme pour les autres émulateurs. BigPEmu les enregistre en TGA,
  un format que Frogtend ne sait pas afficher : elles sont converties en BMP, sans perte.
- Une photo prise avant cette version reste où BigPEmu l'a mise (Frogtend ne touche pas ce qui existait avant la
  partie).

## 0.190.0 — BigPEmu : le rappel des triches AVANT de jouer

- 🎯 Un jeu Jaguar avec une triche cochée : sous ▶ Jouer (fiche du jeu et panneau de la ludothèque), Frogtend
  rappelle quoi faire au démarrage : attendre quelques secondes la petite fenêtre en anglais, puis A, puis B.
- Taodbox : le même rappel s'affiche 3 secondes avant le lancement.
- Le rappel au lancement (invisible : le jeu couvrait l'écran) est retiré.

## 0.189.0 — BigPEmu : la fenêtre de triches laissée à toi, et expliquée

- 🎮 Jeux Jaguar avec une triche cochée : Frogtend n'appuie plus de touches à ta place dans la fenêtre de triches de
  BigPEmu (elle met de 2 à 11 secondes à répondre, impossible à deviner sans risque). Au lancement, Frogtend te
  rappelle quoi faire : **attendre qu'elle réponde, puis A, puis B**. Aussi dans 🎯 Triches et dans l'Aide.
- Rappel : cette fenêtre ne s'ouvre que pour un jeu où une triche est cochée.

## 0.188.0 — BigPEmu : la fenêtre de triches se ferme vraiment seule

- 🎮 Jeux Jaguar avec une triche cochée : Frogtend passe l'écran « Press A/S » de BigPEmu (la touche de ton bouton B
  Jaguar, S d'origine) puis ferme la liste (Échap), environ 4 s après l'apparition du jeu — l'enchaînement relevé
  par Seb. Tes triches restent actives. Laisse faire : si tu passes la fenêtre toi-même avant, l'Échap de Frogtend
  ouvrira le menu de BigPEmu (B pour le refermer).

## 0.187.0 — BigPEmu : plus de fenêtre de triches à chaque lancement

- 🎮 Jeux Jaguar : la fenêtre de triches de BigPEmu ne s'ouvre plus que pour un jeu où tu as coché une triche dans le
  menu de Frogtend (🎯 Triches). Pour les autres jeux, le jeu se lance directement.
- Quand une triche est cochée, BigPEmu montre encore sa fenêtre au démarrage (c'est elle qui active les codes) :
  Frogtend la ferme tout seul après un instant, tes triches restent cochées.
- Les triches se choisissent dans le menu de Frogtend ; le module de triches de BigPEmu est désormais tenu par
  Frogtend (même si tu l'avais activé toi-même), tes choix sont gardés.
- Conséquence : les triches des jeux **Jaguar CD** ne sont plus proposées (Frogtend ne sait pas encore reconnaître un
  jeu CD dans la liste de BigPEmu) ; leurs choix restent enregistrés.

## 0.186.0 — BigPEmu : 10 emplacements de sauvegarde par jeu, comme la SNES

- 🎮 Jeux Jaguar : le menu propose maintenant les **10 emplacements de sauvegarde rapide**, comme pour la SNES (choisis
  l'emplacement avec gauche / droite, sa date est affichée, Frogtend demande avant de remplacer une sauvegarde et garde
  l'ancienne à côté). Les raccourcis Vue + LT / Vue + RT sauvent et chargent dans l'emplacement choisi.
- **Chaque jeu a ses 10 emplacements** : une sauvegarde de Tempest 2000 ne remplace jamais celle de Bubsy.
- BigPEmu ne sait pas changer d'emplacement en cours de jeu : Frogtend fait passer la sauvegarde par celui de BigPEmu,
  puis la range à la bonne place. **BigPEmu affiche donc toujours « slot 0 »** : c'est normal.
- Si un raccourci de la manette échoue, le menu s'ouvre et dit pourquoi.
- La fenêtre des triches de BigPEmu au démarrage : appuie sur **B** pour lancer le jeu (A ouvre la liste, la gâchette
  droite change une triche) — le texte du menu le dit maintenant.
- La sauvegarde rapide faite avec la 0.185.0 reste dans l'emplacement de BigPEmu ; elle n'apparaît pas dans les 10
  emplacements du jeu.

## 0.185.0 — BigPEmu : sauvegardes rapides, effets d'écran et triches dans le menu

- 🎮 Jeux Jaguar (BigPEmu), dans le menu de Frogtend (bouton Xbox) :
  - **💾 Sauvegarde et chargement rapides**, aussi avec tes raccourcis de la manette (Vue + LT pour sauver, Vue + RT
    pour charger) ;
  - **📷 Photo de l'écran** (dans ⚙ Options du jeu ; rangée par BigPEmu, pas encore dans 📷 Mes captures) ;
  - **🖼 Effet d'image** : 8 effets livrés avec BigPEmu (télé d'époque, lignes de télé, écran bombé, contours
    lissés…). BigPEmu ne change pas d'effet en cours de jeu : ton choix vaut **dès ta prochaine partie**, pour ce jeu
    ou pour toute la console. Aussi depuis la fiche du jeu ▸ Gérer ce jeu ▸ 🖼 Effet d'image ;
  - **🎯 Triches** (si tu en as activé dans BigPEmu lui-même, Frogtend n'y touche pas) : celles livrées avec BigPEmu pour chaque jeu en cartouche (vies infinies, invincibilité…). Coche ou
    décoche : ça vaut dès ta prochaine partie. Avant de jouer avec une triche, Frogtend garde une copie de ta partie
    de ce jeu. Au démarrage, BigPEmu montre sa petite fenêtre (en anglais) avec tes triches cochées : appuie sur B
    pour lancer le jeu (A ouvre la liste, la gâchette droite change une triche). Sans triche cochée, cette fenêtre ne s'ouvre plus.
- Ces touches et réglages sont posés au lancement, BigPEmu fermé ; rien de ce que tu as réglé toi-même dans BigPEmu
  n'est retiré.
- Pas encore : les triches des jeux Jaguar CD, et 11 triches dont le nom a un signe (-, /, parenthèses) — à vérifier
  d'abord.

## 0.184.0 — BigPEmu (Atari Jaguar) connu de Frogtend

- 🎮 BigPEmu, l'émulateur conseillé pour la Jaguar et le Jaguar CD, a maintenant sa fiche dans Frogtend :
  - sa taille est annoncée avant ton accord (10,8 Mo), et le paquet reçu doit avoir exactement cette taille ;
  - **chaque personne a ses propres parties** (mémoire des cartouches, du Jaguar CD, sauvegardes d'état, réglages),
    rangées dans son dossier et sauvegardées chez Firehouse comme les autres ; les parties faites avant cette version
    sont copiées chez la première personne qui joue (l'ancien dossier est gardé, renommé « avant Frogtend ») ;
  - la manette Xbox : BigPEmu la règle seul si elle est branchée au lancement ; Frogtend lui demande aussi de prendre
    une manette branchée plus tard ;
  - le bouton Xbox ouvre le menu de Frogtend, et BigPEmu est mis en pause pendant ce menu ;
  - 🎮 « Les touches » montre la manette Jaguar (A, B, C, Pause, Option, et le pavé numérique) ;
  - les mises à jour de BigPEmu sont proposées par Frogtend.
- Pour tous les émulateurs servis par Firehouse : un paquet qui n'a pas la taille annoncée n'est jamais installé.
- Ryubing (Switch) : pas encore (prochaine version).

## 0.183.0 — Eden avec une manette PlayStation

- 🎮 Eden, Eglantine et Lichii (Switch) : une manette PlayStation (DualShock 4 ou DualSense) branchée seule est
  maintenant réglée dès la première partie, comme une manette Xbox (avant : le jeu restait au clavier). Rangée par
  position comme sur une Switch ; le bouton PS ouvre le menu de Frogtend.
- Frogtend demande à SDL (qu'il embarque déjà) comment il voit la manette, sans rien lui envoyer : il n'écrit la
  manette que si SDL la décrit exactement comme Eden la lira.
- Pas encore essayé avec une vraie manette PlayStation (à faire quand tu en auras une).
- Cemu avec une manette PlayStation seule : toujours rien d'écrit (Cemu 2.6 la nomme autrement, par SDL2 : à
  relever avec une vraie manette avant de l'écrire).

## 0.182.0 — L'image des touches de la Wii, et Eden au clavier

- 🕹 Wii (Dolphin) : le menu en jeu et la fiche montrent les touches de la Wiimote de Frogtend : « Wiimote +
  Nunchuk » (d'office) ou « Wiimote tenue à l'horizontale » (si tu l'as choisie pour le jeu). Le bouton Home est sur
  le clic du stick droit ; le bouton Xbox ouvre le menu de Frogtend. Une Wiimote que tu as retouchée : rien de dessiné.
- 🎮 Eden (Switch) : sans manette Xbox branchée au lancement, le jeu se joue au clavier ; l'écran des touches le dit
  maintenant, au lieu de dessiner une manette qui ne marche pas.
- Correctif Eden : après un jeu réglé sur « ⌨ Clavier et souris », la manette pouvait rester coupée aux parties
  suivantes (Frogtend croyait sa manette encore en place). Elle est remise à la partie suivante.
- La fiche d'un jeu Switch, 3DS ou PS3 réglé sur « ⌨ Clavier et souris » dit que tu as choisi le clavier pour lui.

## 0.181.0 — L'image des touches de MAME et de DOSBox

- 🕹 MAME (arcade) : le menu en jeu montre à quoi sert chaque bouton de ta manette Xbox : Back met une pièce, Start
  lance la partie, A, B, X, Y, LB, RB, L3 et R3 sont les boutons 1 à 8 de la borne.
- 🕹 DOSBox (jeux DOS) : A, B, X et Y sont les 4 boutons du joystick du PC, le stick gauche le joystick. Seulement
  dans les jeux qui se jouent au joystick ; les autres se jouent au clavier.
- Si tu as changé toi-même les touches, ou si le jeu se lance autrement (son propre lanceur, plusieurs manettes pour
  DOSBox, une manette PlayStation), Frogtend ne dessine rien plutôt que de te montrer quelque chose de faux.
- Par prudence : si MAME est réglé sur un autre pilote de manette que celui d'origine, Frogtend ne prend plus le
  bouton Xbox (on ne sait pas ce que MAME en fait) ; le menu de Frogtend reste sur Select + RB tenus.

## 0.180.0 — Azahar réglé : la manette, la langue et l'image des touches de la 3DS

- 🎮 Azahar (3DS) : ta manette marche dès la première partie (avant, ses touches étaient au clavier). N'importe quelle
  manette, Xbox ou PlayStation, rangée comme sur la 3DS. Si tu as déjà réglé ta manette dans Azahar, elle est gardée.
- 🌍 Les jeux s'affichent dans la langue de Windows (le français chez toi) au lieu de l'anglais, à partir de la
  DEUXIÈME partie (Azahar crée la mémoire de sa console à la première), une fois pour chaque profil.
- 🕹 Le menu en jeu montre l'image des touches de la 3DS ; le bouton Xbox ouvre le menu de Frogtend.

## 0.179.0 — xemu réglé : la langue et l'image des touches de la Xbox

- 🌍 xemu (Xbox) : les jeux s'affichent dans la langue de Windows (le français chez toi) au lieu de l'anglais, à
  partir de la DEUXIÈME partie (xemu crée la mémoire de sa console à la première ; Frogtend ne l'invente pas). Une
  seule fois : si tu remets une autre langue, elle est gardée.
- 🕹 Le menu en jeu montre l'image des touches de la Xbox : LB et RB y sont les boutons Blanc et Noir de la manette
  d'origine. Ta manette (Xbox ou PlayStation) marchait déjà d'office.
- Le bouton Xbox ouvre le menu d'xemu (c'est fixé dans xemu) ; le menu de Frogtend reste sur Select + RB tenus.

## 0.178.0 — Le logiciel système de la PS Vita s'installe aussi sur un Vita3K tout neuf

- 🛠 Essayé en vrai (avec ton accord) sur un Vita3K neuf, dans un dossier à part effacé ensuite : le premier des trois
  fichiers échouait, parce que Vita3K, au tout premier démarrage, ne retrouve pas encore son propre dossier.
  Frogtend fait maintenant d'abord créer à Vita3K sa configuration (sans fenêtre, une seconde), puis installe : les
  trois fichiers passent, en une quinzaine de secondes en tout.
- L'échec avait bien été repéré (rien n'avait été noté comme installé à tort).

## 0.177.0 — Le logiciel système de la PS Vita, installé pour toi

- 💿 Firehouse fournit maintenant le logiciel système de la PS Vita (environ 305 Mo), dont beaucoup de jeux ont
  besoin. Frogtend l'installe avec Vita3K : annoncé dans l'accord quand Vita3K s'installe, ou proposé avant une
  partie PS Vita s'il manque (taille et durée dites). Vita3K le met en place sans aucune fenêtre.
- Une fois installé, la fenêtre d'accueil de Vita3K (en anglais) ne s'ouvre plus.

## 0.176.0 — Xenia réglé : la langue et le bouton Xbox

- 🌍 Xenia (Xbox 360) : les jeux s'affichent dans la langue de Windows (le français chez toi) au lieu de l'anglais, à
  partir de la DEUXIÈME partie (Xenia crée les réglages de sa console à la première ; Frogtend ne les invente pas).
  Une seule fois : si tu remets une autre langue dans Xenia, elle est gardée.
- 🎮 Pendant un jeu Xenia, le bouton Xbox ouvre maintenant le menu de Frogtend (avant, il partait au jeu).
- 🕹 Le menu en jeu montre l'image des touches de la Xbox 360. Ta manette marchait déjà d'office.

## 0.175.0 — Vita3K réglé dès sa première partie

- 🌍 Vita3K (PS Vita) : les jeux s'affichent dans la langue de Windows (le français chez toi) au lieu de l'anglais.
  Une seule fois : si tu choisis une autre langue dans Vita3K, elle est gardée.
- La fenêtre d'accueil de Vita3K (en anglais, à chaque démarrage, devant le jeu) ne s'ouvre plus dès que le logiciel
  système de la Vita est installé (avant, c'est elle qui dit où le trouver).
- 🕹 Le menu en jeu montre l'image des touches de la PS Vita. Ta manette (Xbox ou PlayStation) marche d'office ; le
  bouton du milieu met le jeu en pause dans Vita3K.
- ⚠ Le logiciel système de la PS Vita (le firmware), dont beaucoup de jeux ont besoin, n'est pas encore installé par
  Frogtend : demandé à Firehouse.

## 0.174.0 — Cemu réglé dès sa première partie, et l'image des touches de la PSP

- 🎮 Cemu (Wii U) : ta manette marche dès la toute première partie (avant, Cemu n'en avait aucune tant qu'on ne
  l'avait pas réglée dans ses options). Les boutons sont placés comme sur la Wii U, et le bouton Xbox ouvre le menu
  de Frogtend.
- 🌍 Cemu : les jeux Wii U s'affichent dans la langue de Windows (le français chez toi) au lieu de l'anglais, et
  l'assistant de premier démarrage de Cemu (en anglais) ne s'ouvre plus. Une seule fois : si tu choisis une autre
  langue dans Cemu, elle est gardée.
- 🕹 Le menu en jeu montre l'image des touches pour la Wii U (Cemu) et pour la PSP (PPSSPP).
- PPSSPP prend déjà tout seul la langue de Windows et ta manette Xbox : rien à faire. Chez lui, le bouton Xbox ouvre
  son propre menu de pause (comme LT) ; RT accélère le jeu tant qu'il est tenu.

## 0.173.0 — La langue de Dolphin et de RPCS3 dès leur première partie

- 🌍 Dolphin : les jeux GameCube s'affichent dans la langue de Windows (le français chez toi) dès leur première partie,
  au lieu de l'anglais. Une seule fois par personne : si tu remets une autre langue dans Dolphin, elle est gardée.
- 🌍 RPCS3 : sur une installation neuve, la langue, le clavier et la zone de la console sont pris de Windows dès la
  toute première partie (avant, ça pouvait attendre la deuxième).
- RetroArch prend déjà tout seul la langue de Windows : rien à faire.
- « Prêt à jouer » n'annonce plus « manette réglée » quand elle ne l'a pas été (elle le sera à la première partie).

## 0.172.0 — PCSX2 et DuckStation réglés dès leur première partie

- 🎮 Une installation neuve de PCSX2 (PS2) ou de DuckStation (PS1) est réglée par Frogtend AVANT sa première
  ouverture comme l'émulateur l'aurait fait lui-même : PCSX2 ne pose plus de question en anglais et ne remet plus tout
  à zéro (manette et dossiers des cartes mémoire de ton profil compris) ; DuckStation n'ouvre plus son assistant de
  première configuration. Le clavier et les raccourcis d'origine sont là, ta manette en plus.
- Un réglage que tu as déjà dans l'émulateur n'est jamais changé.

## 0.171.0 — Les images par seconde depuis le menu

- 📊 Dans le menu en jeu (bouton Xbox) ▸ ⚙ Options du jeu : « Images par seconde » montre ou cache le compteur de
  l'émulateur. Ton choix est retenu pour TOUS tes jeux (chaque personne a le sien).
- Tout de suite pendant la partie avec Eglantine, Lichii, Eden et RetroArch ; avec RPCS3, à la prochaine partie (il
  ne sait pas le changer en cours de jeu, le menu le dit). MAME bascule aussi, mais ne retient pas encore ton choix.
- Le même choix dans ⚙ Options ▸ 🎮 Ludothèque : « Comme l’émulateur le fait », « Affiché » ou « Caché ».
- La question du logiciel système dit « Switch 2 » pour un jeu Switch 2.

## 0.170.0 — Les clés et le logiciel système aussi pour Lichii

- 🔑 Lichii reçoit enfin tes clés de la Switch 2 (servies par Firehouse) quand tu dis « Les poser » : avant, Frogtend
  ne les posait que pour Eglantine, l'émulateur conseillé, et la question revenait à chaque partie sans rien faire.
  Le logiciel système de la Switch 2 est proposé juste après.
- Si les clés n'ont vraiment pas pu être posées, Frogtend te le dit au lieu de lancer le jeu en silence.

## 0.169.0 — Lichii réglé dès sa première partie

- 🎮 Un émulateur Switch ou Switch 2 tout juste installé (Lichii, Eglantine, Eden) a ta manette, le français, le
  bouton Xbox pour le menu de Frogtend et la sortie sans question DÈS sa première partie (avant, seulement à la
  seconde : son fichier de réglages n'existait pas encore). Ton Lichii déjà installé est réglé à la prochaine partie.

## 0.168.0 — Les mises à jour d'émulateurs, à vue

- ⬆ **Au démarrage**, si des émulateurs installés par Frogtend ont une nouvelle version, Frogtend te le dit (une fois
  par jour) et te propose de tout mettre à jour d'un coup, avec la taille. « Plus tard » : rien ne bouge, et c'est
  toujours possible dans ⚙ Réglages ▸ Émulateurs.
- 📊 **L'avancement se voit** : pendant une installation ou une mise à jour d'émulateur, un message avec sa barre (Mo
  reçus sur le total), et la barre dans la ligne de l'émulateur. Les autres boutons ⬆ attendent qu'elle finisse ;
  « ⬆ Tout mettre à jour » les fait l'une après l'autre.
- 🛡 Pendant la mise à jour d'un émulateur, un jeu qui l'utilise ne se lance pas (« attends la fin ») ; et une mise à
  jour de Frogtend acceptée attend la fin de celle de l'émulateur avant de redémarrer. Au démarrage, la question des
  émulateurs attend que les autres questions soient fermées.
- 📁 Un dossier laissé hors du dossier des émulateurs et partagé par plusieurs d'entre eux (Eden, Eglantine, Lichii)
  n'est plus listé qu'une fois.

## 0.167.0 — Lichii, et Eglantine en version stable

- 🎮 **Lichii**, un second émulateur Switch 2, fourni par Firehouse. Si un jeu passe mal avec Eglantine (Zelda Ocarina of
  Time, par exemple), installe Lichii (⚙ Réglages ▸ Émulateurs ▸ Nintendo Switch 2) et choisis-le pour ce jeu seulement :
  les autres jeux gardent Eglantine. Frogtend le règle comme Eglantine (ta manette, le français, tes clés et le
  firmware). Lichii garde ses propres parties : celles faites avec Eglantine restent dans Eglantine.
- ⬆ **Eglantine passe en version stable** (0.1.0-rc3, plus rapide, avec des correctifs de fermeture) : ⚙ Réglages ▸
  Émulateurs ▸ « Chercher les mises à jour ». La nouvelle version remplace l'ancienne ; tes parties, tes clés, ton
  firmware et tes réglages ne sont jamais touchés, et l'ancienne version est gardée à l'abri dans son dossier.

## 0.166.0 — Eglantine : quitter sans question

- 🚪 « Quitter le jeu » du menu de Frogtend (et la croix d'Eglantine) ne passe plus par la question « Voulez-vous
  vraiment arrêter ? » d'Eglantine : Frogtend te l'a déjà demandé. Eglantine ne la pose plus que si le jeu est en
  train d'écrire (sa sauvegarde par exemple), pour ne jamais l'abîmer. Réglé une seule fois : si tu remets
  « Toujours demander » dans Eglantine, ton choix est gardé.

## 0.165.0 — Eglantine : ses réglages recommandés, sans clic

- 🎮 Eglantine demande à chaque démarrage s'il doit utiliser ses « réglages recommandés » pour Zelda Ocarina of Time
  (ou Mario Kart World), dans une fenêtre qu'on ne peut fermer qu'à la souris. Frogtend y répond **Oui** pour toi :
  les meilleurs réglages, choisis par l'équipe d'Eglantine, et tout se joue à la manette. Rien n'est enregistré dans
  Eglantine (ils valent pour la partie).

## 0.164.0 — Eden et Eglantine : ta manette et le français, tout seuls

- 🎮 Au lancement d'un jeu Switch ou Switch 2, Frogtend règle ta manette pour le joueur 1 (la disposition par
  position, comme sur une Switch : le A de la Switch est le B de ta manette Xbox). Il la règle pour la manette
  BRANCHÉE à ce moment-là : ta manette Xbox, ou la manette virtuelle quand tu joues en streaming sur la télé.
- Une manette que tu as réglée toi-même dans Eden ou Eglantine n'est jamais remplacée (sauf avec « Remettre la
  manette par défaut »). L'ancienne configuration est toujours gardée à l'abri.
- 🇫🇷 La console est mise en français et en Europe (d'après la langue de Windows), seulement si tu n'as pas choisi
  toi-même.
- Le bouton Xbox ouvre le menu de Frogtend pendant la partie (il n'est plus le bouton Home de la Switch) ; l'écran
  « 🎮 Boutons » du menu montre la correspondance avec la manette de la Switch.

## 0.163.0 — Un dossier pour chaque nouveau système

- 📁 Le premier jeu d'un système qui n'a pas encore ses propres dossiers : Frogtend te dit où il ira (ton dossier par
  défaut) et te propose d'en choisir un autre, rien que pour ce système. Ton choix est gardé dans ⚙ Options ▸
  Emplacements (on peut le changer plus tard).

## 0.162.0 — La Switch 2, avec Eglantine

- 🎮 Les jeux Switch 2 de Firehouse (au format .nup) se jouent avec **Eglantine** : « ▶ Prêt à jouer » l'installe
  (taille annoncée, empreinte vérifiée), en mode portable (ses réglages et tes parties restent dans son dossier), puis
  pose tes clés et le logiciel système de la Switch 2 (23.0.1), après ton accord.
- Eglantine est traité comme Eden : un utilisateur Switch par profil, **tes parties mises à l'abri et sauvegardées**
  (les parties communes des jeux Switch 2 aussi), le jeu en pause derrière le menu de Frogtend, le bouton Xbox.
- ⬆ Ses mises à jour suivent celles que Firehouse retient, et s'installent à sa place.
- 💿 Le logiciel système : quand Firehouse en sert un plus récent que celui posé par Frogtend, il est proposé au
  lancement d'un jeu ; l'ancien est gardé à l'abri, et il revient si la mise à jour échoue.
- 🔑 Eden et Eglantine déjà réglés : s'il manque tes clés, elles sont proposées avant la partie.
- À savoir : l'Eglantine que tu as installé toi-même (Bureau) n'est pas géré par Frogtend ; Frogtend installe le sien,
  et tes parties actuelles restent où elles sont (%APPDATA%\eden).

## 0.161.0 — Prêt pour les clés et les jeux Switch 2

- 🔑 Firehouse sert maintenant les clés Switch : Frogtend ne les pose jamais dans un Eden (ou un Eglantine) installé
  hors mode portable — ça lui ferait perdre de vue ses réglages et ses parties. Il te dit de les poser toi-même.
- 🎮 Un jeu Switch 2 (.nup) n'est jamais lu en entier pour être reconnu (25 Go), ni pris pour un installeur : il se
  lance tel quel.
- Eglantine lui-même (installation, mises à jour, firmware, clés, profils par personne) arrive dans la version suivante.

## 0.160.2 — Les boutons restent visibles sous une capture

- 📷 Dans le menu en jeu, une grande capture poussait les boutons de la visionneuse hors de la fenêtre : l'image
  s'adapte maintenant toujours à la place entre le titre et les boutons.

## 0.160.1 — Les captures s'affichent

- 📷 La galerie affichait « Cette capture ne s'affiche pas » : la règle de sécurité de l'application ne permettait pas
  encore leurs images. Corrigé, et un test vérifie maintenant que chaque image servie par Frogtend y est permise.

## 0.160.0 — Tes captures en galerie

- 📷 Tes captures d'écran se regardent maintenant dans Frogtend : dans la fiche du jeu (« 📷 Mes captures »), depuis le
  menu en jeu (« 📷 Mes captures », sans quitter la partie) et dans ⚙ Options ▸ « 📷 Captures d'écran » (toutes, par
  console puis par jeu).
- Dans la visionneuse : ◀ ▶ pour passer de l'une à l'autre, « ▶ Diaporama » (elles défilent toutes seules, B ou Échap
  pour arrêter), « 🖼 En faire le fond du jeu » (pour toi seulement : le fond du menu en jeu, de l'écran de lancement et
  de Taodbox), « 📂 Ouvrir le dossier » et « 🗑 Supprimer » (après confirmation).
- Chacun ne voit que SES captures : Frogtend note qui a pris chaque capture et pour quel jeu. Les captures prises avant
  cette version ne sont pas notées : elles restent dans le dossier, mais pas dans la galerie.

## 0.159.0 — Tes émulateurs suivent leur nouveau dossier

- 📦 Changer le dossier des émulateurs (ou des outils) propose maintenant de DÉPLACER ceux que Frogtend a installés,
  avec leurs réglages, profils et parties : sur le même disque c'est instantané (un simple renommage) ; sinon chaque
  fichier est copié et comparé avant que l'ancien dossier ne soit retiré.
- Tout ce qui retenait leur ancien chemin suit : la liste des émulateurs de Frogtend, tes émulateurs réglés par console,
  ses notes (langue PS3, préparation PS3, contenus Switch), et leurs propres réglages quand ils y avaient écrit leur
  chemin complet (une copie de chaque fichier modifié est gardée à côté).
- Refusé s'ils sont ouverts, pendant une partie, un retrait ou une installation ; un émulateur installé à la main ne
  bouge jamais. L'ancien dossier, s'il est vide ensuite, est retiré.
- ⚙ Réglages ▸ Emplacements : si des émulateurs sont restés hors du dossier réglé (chez toi, RetroArch et RPCS3 dans
  `E:\Emulateurs`), un bouton « 📦 Les y déplacer » le propose directement.

## 0.158.0 — Changer un dossier sans rien casser

- 💾 Changer le dossier des **abris de parties** : Frogtend y déplace tes abris (combien de fichiers, quelle taille,
  quelle durée : annoncé avant). Chaque fichier est comparé à l'original avant d'être retiré de l'ancien dossier ; rien
  n'est écrit par-dessus ; seuls les abris de Frogtend bougent, jamais un autre fichier du dossier. Ce qui ne peut pas
  partir reste lu à l'ancienne place.
- 📷 Changer le dossier des **captures** : tu choisis de déplacer les captures déjà prises ou de les laisser.
- 🕹 Changer le dossier des **émulateurs** ou des **outils** : ceux déjà installés restent où ils sont, continuent de
  marcher et s'y mettent à jour ; seuls les prochains vont au nouveau dossier (Frogtend te le dit avant).
- 🔧 Une mise à jour d'émulateur ou d'outil se fait toujours dans SON dossier (avant : une copie neuve, sans ta
  configuration, pouvait apparaître dans le dossier réglé s'il avait changé).

## 0.157.0 — Toutes tes captures d'écran au même endroit

- 📷 ⚙ Réglages ▸ Emplacements ▸ « Captures d'écran » : choisis un dossier, et chaque capture prise pendant une partie
  (par le menu de Frogtend ou par la touche de l'émulateur) y est déplacée, rangée en
  `<dossier>\<Système>\<nom du jeu>\<date heure>.png`. Pour l'instant : RetroArch, PS3 (RPCS3) et Game Boy Advance
  (mGBA) ; les autres émulateurs suivront.
- Une capture qui était déjà là avant la partie n'est jamais touchée ; deux captures de la même seconde ne s'écrasent
  jamais (« -2 »). À la fin de la partie, Frogtend dit combien de captures il a rangées.
- PS3 : l'« Avance rapide » est retirée du menu en jeu (les jeux PS3 ne vont pas plus vite pour autant).

## 0.156.0 — Un jeu en archive se décompresse avant de jouer

- 🗜 Un jeu importé rangé dans une archive avec une image disque (un .zip PS3, par exemple) : ▶ Jouer propose d'abord
  « Décompresser puis jouer », avec la taille, le dossier, la place libre et la durée. La décompression montre sa
  progression, puis le jeu se lance. L'archive est gardée.
- Avant, ▶ Jouer donnait l'archive telle quelle à l'émulateur (RPCS3 : « Invalid file or folder »).

## 0.155.0 — Les boutons de la PS3, sans sauvegardes rapides

- 🗺 « Les boutons » d'un jeu PS3 montre enfin ta manette : A → Croix, B → Rond, X → Carré, Y → Triangle, Vue → Select…
- 💾 Les sauvegardes rapides PS3 sont retirées (ton essai : le mode compatible a fait redémarrer Asura's Wrath, puis
  écran noir). Sauvegarde dans le jeu, comme sur la console. Avance rapide, capture et son restent dans le menu.
- Un jeu PS3 où ce mode avait été activé : ⚙ Gérer le jeu ▸ « 💾 Remettre la fluidité d'origine ».

## 0.154.0 — Les sauvegardes rapides PS3, jeu par jeu

- 💾 ⚙ Gérer le jeu (PS3) ▸ « Sauvegardes rapides » : « Les rendre possibles (mode compatible) » — le jeu peut être un
  peu moins fluide — ou « Fluidité maximale » (le réglage d'origine de RPCS3 : il refuse alors le plus souvent les
  sauvegardes rapides). Pour ce jeu seulement.
- Si RPCS3 refuse une sauvegarde rapide pour cette raison, le menu en jeu le dit et indique où l'activer.

## 0.153.0 — La PS3 dans ta langue, toute seule

- 🌍 RPCS3 : la langue, le clavier et la zone de la console sont pris de Windows (français, clavier français, Europe
  chez toi), une seule fois. Un réglage que tu as fait toi-même n'est jamais changé (les tiens sont gardés tels quels).
- 🇯🇵 Un jeu PS3 japonais se valide avec le bouton Rond, comme sur une console japonaise (réglé pour ce jeu seulement).
- Les autres émulateurs suivront, une fois leurs réglages vérifiés dans leur documentation.

## 0.152.0 — Tes parties reviennent quand tu réinstalles un jeu

- 💾 Un jeu PC retiré puis réinstallé : à son premier lancement, Frogtend te dit qu'il a tes parties à l'abri (date,
  nombre de fichiers, taille) et propose de les remettre — comme Steam.
- Il ne remplace JAMAIS une partie à laquelle tu as joué depuis la réinstallation ; un fichier d'origine remplacé est
  gardé à côté ; un ancien programme (mod, .dll) n'est pas remis dans une autre version du jeu ; la copie à l'abri reste.
- Si tu dis non, la question ne revient pas (sauf pour une copie plus récente).

## 0.151.0 — L'effet d'image depuis le menu en jeu

- 🖼 Menu en jeu (RetroArch) ▸ « Effet d'image » : choisis un effet (télé d'époque, pixels nets…) ou « Aucun effet » ;
  le menu se ferme et le jeu repart avec. Pour comparer, rouvre le menu.
- 💾 « Garder pour ce jeu » ou « pour toute la console » : retenu pour les prochaines parties.
- Si tu as réglé toi-même un effet dans RetroArch, tu peux en essayer un autre, mais le tien revient à la prochaine
  partie.

## 0.150.0 — Prévenu avant un long démarrage PS3

- ⏳ Avant de lancer un jeu PS3 qui va être long à démarrer (sa première partie, ou RPCS3 vient d'être mis à jour),
  Frogtend le dit : « cela peut prendre plusieurs minutes, ne quitte pas avant d'arriver au jeu ». Tu choisis « ▶ Jouer
  quand même ».
- Si la partie a été arrêtée pendant cette préparation, le message revient la fois suivante ; après une partie d'au
  moins 6 minutes, il ne revient plus (jusqu'à la prochaine mise à jour de RPCS3).

## 0.149.0 — Le menu de Frogtend aussi dans les jeux PS3

- 🎮 Jeux PS3 (RPCS3) : le bouton Xbox ouvre maintenant le menu de Frogtend, plus celui de RPCS3 (son bouton PS est
  retiré dans le profil de manette que Frogtend écrit ; un profil que tu aurais réglé toi-même n'est pas touché).
- 💾 Le menu en jeu sait désormais, pour la PS3 : **sauvegarde rapide** (le jeu s'arrête un instant puis repart de la
  sauvegarde), **charger la dernière sauvegarde rapide**, avance rapide, photo de l'écran, son coupé. Les raccourcis
  Vue + LT / Vue + RT marchent aussi.
- 🛡 Avant de charger : tes sauvegardes du jeu sont mises à l'abri ; Frogtend ne recharge que TA dernière sauvegarde
  rapide (RPCS3 les garde pour toute la maison, 4 par jeu, et efface lui-même les plus anciennes) ; une sauvegarde faite
  avec une ancienne version de RPCS3 est refusée (elle arrêterait le jeu). Avant de sauver : assez de place sur le
  disque, sinon RPCS3 ferait repartir le jeu du début.
- Pas de « Recommencer » pour la PS3 : celui de RPCS3 recharge en fait la dernière sauvegarde rapide.

## 0.148.0 — En Taodbox, le jeu reste visible derrière le menu

- 📺 Taodbox : le menu en jeu n'occupe plus tout l'écran. Il s'ouvre dans une grande fenêtre au centre, toujours à la
  taille de la télé, et le jeu reste visible tout autour, comme au bureau.

## 0.147.0 — Le menu en jeu en boucle, et des fonds plus nets

- 🔁 Menu en jeu : tout en haut, « haut » passe au dernier bouton ; tout en bas, « bas » revient au premier.
- 🖼 Un jeu sans vraie image de fond n'affiche plus une petite capture d'écran étirée sur toute la télé (l'« énorme
  image zoomée ») : le fond de ton thème à la place. Menu en jeu, écran de lancement et Taodbox.

## 0.146.0 — Taodbox à la manette, et un petit mot dans « À propos »

- 🎮 Taodbox : la sélection se voit toujours à la manette, même après un clic ou au retour d'une autre fenêtre (avant,
  elle bougeait sans contour tant qu'on n'avait pas tapé une flèche au clavier). Le haut de l'écran (systèmes, Changer
  de joueur, Bureau) et la fenêtre « Gérer le jeu » se pilotent donc normalement.
- Après un clic, la croix, A et Y repartent du dernier élément choisi au lieu de sauter en haut de la page.
- ℹ « À propos » : « Made with ❤️ by Nimai, Shyrka & Claude ».

## 0.145.0 — Les boutons, en grand, avec les raccourcis de Frogtend

- 🗺 Menu en jeu ▸ « Les boutons » : la fenêtre s'agrandit (le dessin à gauche, la liste à droite), le dessin est
  plus contrasté ; elle reprend sa taille au retour.
- ⚡ Les raccourcis de Frogtend pendant une partie y sont listés, d'après tes réglages : le bouton du milieu, la
  combinaison du menu, la touche du clavier, la sauvegarde et le chargement rapides — avec les noms de ta manette.

## 0.144.0 — Les effets d'image

- 📺 ⚙ Gérer le jeu ▸ **« 🖼 Effet d'image »** (jeux lancés par RetroArch) : télé d'époque (simple ou détaillée),
  image adoucie, pixels nets, écran de console portable — pour ce jeu, ou pour tous les jeux de sa console. Appliqué
  au prochain lancement.
- Les effets sont ceux livrés avec RetroArch : rien n'est téléchargé. Si tu as déjà réglé un effet toi-même dans
  RetroArch, il est gardé.
- Les **cadres** autour de l'image ne sont pas encore là : ceux livrés avec RetroArch ne marchent pas bien avec ta
  carte graphique réglée comme elle l'est (Direct3D 11), et ils demandent de changer le format d'image. On en reparle.

## 0.143.0 — L'écran de lancement

- ⏳ Un jeu qui met du temps à s'ouvrir : après 2 secondes, Frogtend montre son fond, son nom et « se lance… »,
  jusqu'à ce que la fenêtre du jeu apparaisse. Un jeu rapide ne le voit jamais.
- « Revenir à Frogtend » (ou B / Échap) cache cette attente ; le jeu continue de se lancer.
- L'attente ne prend jamais la main au jeu : il passe devant dès qu'il est prêt.

## 0.142.0 — Les boutons de la manette d'origine

- 🗺 **« Les boutons »** : un dessin de ta manette et la liste « bouton de ta manette → bouton de la manette
  d'origine » (A de la manette Xbox = B de la Super Nintendo, Croix de la PlayStation…). Le bouton choisi dans la liste
  s'allume sur le dessin.
- Où le trouver : dans le menu en jeu, sur le panneau d'un jeu du PC, et dans ⚙ Gérer le jeu (aussi en Taodbox).
- Consoles connues : Super Nintendo, NES, Game Boy, GBA, Mega Drive, Master System, Nintendo 64, PlayStation (1 et 2),
  PC Engine, Saturn, Dreamcast, PSP, DS, Atari 2600, arcade, GameCube. Une manette PlayStation branchée : ses noms
  (Croix, Rond…).
- Un jeu PC joué à la manette « comme un clavier » : les touches de chaque bouton.
- Si tu as changé toi-même les boutons d'un jeu, ou si Frogtend ne connaît pas l'émulateur, il le dit plutôt que de
  dessiner quelque chose de faux.

## 0.141.0 — Les triches dans le menu en jeu

- 🎯 Menu en jeu (jeux lancés par RetroArch) : **« Triches »** liste les triches de ton jeu, avec ✅ pour celles qui
  sont actives. Choisis-en une : le menu se ferme, et le jeu l'active ou la coupe. RetroArch le confirme en haut de
  l'écran.
- 🛡 Avant la première triche d'une partie, Frogtend garde une copie de ta partie et de tes sauvegardes rapides de ce
  jeu, à côté (`.avant-triche-…`), et te prévient une fois. Les triches restées actives d'une partie à l'autre
  s'appliquent dès le lancement : la copie est alors faite avant.
- Les triches s'ajoutent toujours hors partie, sur la fiche du jeu ▸ 🎯 Triches et mods. Pour RetroArch, le fichier
  porte maintenant le nom du jeu lancé, pour que RetroArch le charge tout seul (et il est repris pour une autre version
  du même jeu).
- Pas de triches avec les succès en mode « hardcore » : RetroArch te ferait perdre ce mode.
- Dolphin : ajouter des codes ne remplace plus tout le fichier de réglages du jeu ; seules les sections de codes
  changent (l'ancien fichier est gardé à côté).

## 0.140.0 — Le bouton Xbox ouvre le menu en jeu

- 🎮 Pendant une partie, un **appui court sur le bouton Xbox** (ou PS, ou Home) ouvre le menu de Frogtend ; menu
  ouvert, il rend la main au jeu. Vue + RB tenus marche toujours.
- Seulement si la Game Bar de Windows ne prend pas ce bouton. ⚙ Options ▸ Émulateurs le dit, et propose
  « 🎮 Libérer le bouton Xbox » si besoin. Le réglage « Bouton Xbox » permet aussi de le couper.
- Tenu longtemps (pour éteindre la manette), avec un autre bouton, ou pour allumer la manette : il n'ouvre rien.
- Pas pendant un jeu PlayStation 3, Xbox, Xbox 360, Switch, Wii U, Vita ou PSP (par PPSSPP) : leur émulateur peut se
  servir de ce bouton.

## 0.139.0 — Les sauvegardes rapides

- 💾 Menu en jeu (RetroArch et MAME) : choisis l'**emplacement** de ta sauvegarde rapide (1 à 10) — sélectionne la
  ligne « ◀ Emplacement N ▶ » puis gauche / droite ; chaque emplacement dit « vide » ou « sauvé le … ». Avant de
  remplacer une sauvegarde, Frogtend te le demande, et l'ancienne est gardée à côté. « Charger » est grisé pour un
  emplacement vide.
- 🛡 RetroArch : avant chaque sauvegarde, TOUTES les sauvegardes du jeu sont mises à l'abri, puis Frogtend vérifie
  laquelle a vraiment changé (si RetroArch avait changé d'emplacement de son côté, il le dit, rien n'est perdu). En
  mode « hardcore » des succès, les sauvegardes rapides ne sont pas proposées (RetroArch les refuse).
- 🎮 Sans ouvrir le menu : **Affichage (⧉) + LT** tenus une demi-seconde sauvent, **Affichage + RT** tenus une
  seconde rechargent, dans l'emplacement choisi (RetroArch l'affiche à l'écran). Attention : le jeu voit aussi ces
  boutons pendant ce temps ; si un de tes jeux s'en sert, coupe ces raccourcis dans ⚙ Options ▸ Émulateurs.
- Dolphin dont les raccourcis sont réglés sur une manette : le menu ne propose plus de boutons qui ne marcheraient pas.
- DuckStation, PCSX2, Dolphin : la sauvegarde rapide reste celle de l'émulateur (choisir l'emplacement viendra après
  un essai, leurs raccourcis par emplacement étant à vérifier).

## 0.138.0 — Les corrections de la séance du 28/10

- ▶ Une ROM ou une image disque est prête à jouer dès son arrivée : plus de « 📦 Installer » inutile (rien n'est
  copié). Les jeux déjà arrivés le deviennent à l'ouverture de ton profil. « Installer » reste pour les jeux qui
  demandent un vrai travail (disques à décompresser, installeurs).
- 🎮 Livret, musique, vidéo et images à la manette : la croix reste au contenu (pages, piste, volume), et **LB / RB**
  passent d'un bouton à l'autre de la barre ; A appuie sur le bouton choisi. La ligne d'aide le dit.
- 📦 « Gérer ▸ Ajouter une autre version » descend bien jusqu'aux versions (la galerie ne la repousse plus).

## 0.137.4 — Le bouton « Ajouter cette version »

- ➕ Sur la fiche d'un jeu déjà sur le PC, « Ajouter cette version » s'affiche enfin (il était caché, comme
  « Ajouter cette carte » pour les jeux e-Reader) ; « ⚙ Gérer le jeu ▸ Ajouter une autre version » descend jusqu'aux
  versions de la fiche.
- 🎮 Un bouton B (ou Échap) TENU ne compte plus pour plusieurs retours.

## 0.137.3 — Le bouton Xbox, demandé à l'ouverture

- 🎮 La question « le bouton Xbox ouvre la Game Bar de Windows : le couper ? » est maintenant posée une fois, à
  l'ouverture de Frogtend ou de Taodbox (elle ne venait pas si le jeu était lancé à la souris). Elle dit aussi où
  régler Steam, qui peut s'ouvrir avec ce même bouton.

## 0.137.2 — Les jaquettes qui disparaissaient (pour de bon)

- 🖼 La vraie cause trouvée grâce à ton essai (« là une fraction de seconde, puis disparues ») : au retour vers la
  ludothèque, la liste des jeux est relue, et chaque jaquette recevait ses informations d'image toutes neuves (mais
  identiques) — ce qui la recachait sans jamais la recharger. Elles restent maintenant affichées.

## 0.137.1 — Les jaquettes qui disparaissaient

- 🖼 En revenant à la ludothèque (depuis une fiche ou les Options), les jaquettes pouvaient rester vides jusqu'au
  redémarrage : chaque affichage demande maintenant ses images sous une adresse neuve (le navigateur intégré ne
  ressert plus un échec gardé), et Frogtend réessaie plusieurs fois, patiemment, au lieu d'abandonner tout de suite.

## 0.137.0 — Plusieurs versions d'un jeu (2)

- ➕ Un jeu déjà sur le PC (Super Mario World USA, par exemple) peut recevoir une AUTRE version : sur sa fiche, chaque
  version a son bouton « ➕ Ajouter cette version » (aussi par « ⚙ Gérer le jeu ▸ ➕ Ajouter une autre version »).
  Le jeu reste jouable pendant qu'elle arrive ; son avancement s'affiche sur la fiche et compte dans la pastille des
  téléchargements.
- Une version qui n'arrive pas (erreur) ne bloque qu'elle-même : « ▶ Reprendre » ou « ✖ Annuler l'arrivée ».
- 🗑 Une version ajoutée se retire seule (ses fichiers seulement ; tes parties restent). Si c'était ta version
  d'habitude, celle d'origine le redevient.
- Retirer le jeu entier arrête d'abord une version en route, sans laisser de fichier derrière.

## 0.136.0 — Plusieurs versions d'un jeu (1)

- 📦 Quand un jeu de Firehouse existe en plusieurs ROM ou images disque (USA, Japon, Europe…), tu peux en COCHER
  plusieurs en le mettant dans ta ludothèque (la plus récente est cochée d'office ; le poids total est affiché). Elles
  arrivent ensemble, dans le même dossier, sans jamais être renommées.
- ▶ Au moment de jouer, « Jouer avec… » te laisse choisir la version ; la première cochée est celle d'habitude (⭐),
  que tu peux changer dans « ⚙ Gérer le jeu ».
- Pas encore : ajouter une autre version à un jeu DÉJÀ sur le PC (prochaine étape).
- 🎮 Le bouton Xbox n'ouvre plus le menu de RetroArch (ta décision : RetroArch ne sert qu'à travers Frogtend ; F1 au
  clavier l'ouvre encore).

## 0.135.0 — Les corrections de la séance d'essais

- 🎮 Menu en jeu et Taodbox : chaque appui de la manette ne compte plus qu'une fois, même quand Steam est ouvert (Steam
  transforme la manette en touches du clavier : la croix sautait un élément sur deux, et « Options du jeu »
  s'ouvrait puis validait aussitôt sa première option).
- ⏳ Quand Frogtend prépare une console (installation de RetroArch…), le bouton « ▶ Jouer » le dit, avec
  l'avancement ; un clic pendant ce temps attend la fin puis lance le jeu, au lieu de recommencer l'installation à
  côté. Deux installations ne peuvent plus se gêner dans le même dossier.
- 🔁 RetroArch : « Recommencer » et « Quitter » du menu en jeu marchent du premier coup (plus de « appuie une nouvelle
  fois pour confirmer »).
- 💿 « Disque suivant » n'est plus proposé pour un jeu qui n'a qu'un disque ou une cartouche.
- 🛑 RPCS3 ne pose plus sa question de mise à jour en démarrant (sauf si tu as choisi toi-même autre chose dans
  RPCS3).
- 🎮 À ton premier jeu à la manette, Frogtend propose de couper le bouton Xbox qui ouvre la Game Bar de Windows (un
  réglage de Windows, changé seulement si tu dis oui ; « Annuler » est choisi d'office).
- Un problème de disque est dit simplement (« un fichier est utilisé par un autre programme… »), au lieu du message
  technique de Windows.

## 0.134.0 — Finitions invisibles (2)

- 🏷 Deux systèmes qui auraient le même nom court sont montrés sous leur nom complet : on ne les confond plus.
- 📁 Frogtend refuse aussi la racine d'un disque, Windows ou Documents comme dossier des émulateurs, des outils ou
  des abris de parties (comme pour les jeux), et le cœur de Frogtend le revérifie au moment d'installer. Un ancien
  réglage de ce genre n'est ni effacé ni bloquant : il est simplement laissé de côté.
- 🎮 Switch : Frogtend n'ajoute plus les contenus d'un jeu pendant qu'Eden est ouvert (Eden les aurait effacés en se
  fermant). Quand tu retires un jeu Switch, le dossier de ses contenus que Frogtend avait donné à Eden quitte sa
  liste ; un dossier que tu y avais mis toi-même n'est jamais touché.
- 💾 Deux restaurations de suite ne se gênent plus : les parties de la première retrouvent encore leur émulateur.
- La sauvegarde à ton nom est reconnue par le même calcul que l'envoi (un nom de profil avec un point final, par
  exemple, la retrouve).

## 0.133.0 — Finitions invisibles

- 🛡 Un jeu protégé par plusieurs anti-triches les cite tous (avant Cheat Engine ou un mod) ; un jeu dont Firehouse
  dit « aucun anti-triche » n'est plus traité comme « inconnu ».
- 📀 Un fichier système livré en archive (par exemple pour le MSX) n'est plus retéléchargé à chaque fois : tant que
  tous ses fichiers sont là, rien ne part sur Internet.

## 0.132.0 — Les options du menu en jeu pour MAME

- 🕹 Menu en jeu de MAME : « Compteur de fluidité », « Avance rapide », « Capture d'écran » et « Couper le son »,
  comme pour RetroArch (la capture est rangée par MAME dans son dossier « snap »).
- 🛠 Correction : quand Frogtend règle ses raccourcis dans DuckStation, PCSX2 ou Dolphin, ceux que tu avais choisis
  sont GARDÉS (Frogtend ajoute les siens à côté) ; les touches d'origine de DuckStation (F1 charger, F2 sauver),
  effacées par les versions d'avant, sont remises. Dans Dolphin, un réglage des raccourcis sur une manette est gardé.

## 0.131.0 — Le crédit des images

- 🖼 Dans la visionneuse des images d'un jeu, une image qui ne vient pas de LaunchBox dit d'où elle vient
  (« Image : IGDB.com », « Image : libretro-thumbnails »), avec son auteur et sa licence quand Firehouse les donne.

## 0.130.0 — Les jeux importés aussi hors ligne

- 📴 Un jeu de ton disque relié à une fiche de Firehouse montre sa fiche même hors ligne : Frogtend la garde à
  l'avance, petit à petit après chaque synchronisation (150 fiches au plus à chaque fois, en arrière-plan).
- 🛋 Taodbox hors ligne : le fond et le logo des jeux importés reliés que tu as déjà lancés sont gardés aussi (pas
  ceux des milliers de jeux jamais lancés : la place du disque est gardée pour ce qui sert).
- Le menu en jeu d'un jeu importé relié a maintenant son fond d'écran.

## 0.129.0 — Le livret qui avance

- 📖 Le livret, la musique ou la vidéo d'un jeu : pendant leur téléchargement, le bouton montre où il en est
  (« 35 % (12 Mo sur 34 Mo) ») et un bouton « ⏹ Arrêter » apparaît à côté (aussi dans le menu en jeu, à la
  manette). Ce qui est déjà reçu est gardé : le clic suivant reprend où il en était.
- Tourner les pages du livret d'avant en arrière est plus rapide : les dernières pages vues sont gardées en mémoire.

## 0.128.0 — Petites finitions

- 📁 Le dossier de tes jeux ne peut plus être la racine d'un disque, un dossier de Windows ou Documents : Frogtend le
  dit et propose un sous-dossier (par exemple « D:\Jeux »), puis repose la question.
- 🎮 Eden, Cemu, Vita3K : la reprise de tes parties d'avant Frogtend, si elle a été interrompue, est retentée aux
  parties suivantes (trois fois au plus), et jamais depuis l'utilisateur ou le compte d'une autre personne.
- mGBA déjà ouvert (une carte e-Reader ou sa cartouche) : Frogtend refuse d'en ouvrir un second, qui écrirait la même
  sauvegarde.
- « Lire la suite » n'apparaît plus sous une description courte.

## 0.127.0 — Les parties restaurées en double

- 💾 Après une restauration, une partie d'émulateur que tu avais effacée ne revient plus toute seule à chaque
  émulateur installé (elle reste dans ta sauvegarde chez Firehouse).
- Une partie restaurée qui existe déjà sur ce PC avec un autre contenu : Frogtend te le dit UNE fois, avec l'endroit
  de la copie restaurée, et te propose « ♻ Remplacer ma partie » (ta partie actuelle est d'abord mise à l'abri).
  Si tu fermes la question, tu la retrouves dans ⚙ Options ▸ Sauvegarde ▸ « Voir les parties en double ».
- Un émulateur réinstallé à un autre endroit reçoit de nouveau ses parties ; une nouvelle restauration remet tout en
  jeu.
- Les longs chemins de dossier passent à la ligne dans les fenêtres de Frogtend.

## 0.126.0 — Le logiciel système de la Switch fourni par Firehouse

- 💿 Eden (Switch) : le logiciel système (« firmware ») que Firehouse fournit est maintenant installé par Frogtend,
  dès que tes clés sont dans Eden — au moment de « Prêt à jouer », ou avant ta première partie Switch (une question,
  avec la taille et la durée). Il n'est jamais posé par-dessus un logiciel système déjà là, ni hors du dossier d'Eden,
  et jamais à moitié : au moindre souci, rien ne reste.

## 0.125.0 — Vita3K en plein écran, installation qui avance

- 🎮 Les jeux PS Vita (Vita3K) s'ouvrent maintenant en plein écran, comme les autres émulateurs (Vita3K ne lisait
  plus l'ancienne option : Frogtend active UNE fois son réglage « jeux en plein écran », l'ancien fichier gardé ; si
  tu le désactives ensuite dans Vita3K, Frogtend n'y touche plus).
- 📦 L'installation d'un jeu PC en archive montre son avancement (combien de Go sur combien, vitesse, temps restant) :
  un gros jeu ne semble plus figé pendant des minutes.

## 0.124.0 — Arrêter le pack MAME tout de suite

- ⏸ « Arrêter » le pack MAME s'arrête maintenant tout de suite, même au milieu d'un gros fichier (un disque CHD peut
  prendre des heures) : ce qui est déjà reçu est gardé, et la reprise repart de là.
- L'écran du pack dit s'il reste des fichiers à moitié reçus d'une ancienne version de MAME (et lesquels supprimer).
- 🔞 Import MAME sans Firehouse (avec le MAME.xml de LaunchBox) : pour un profil qui n'est pas admin, les jeux pour
  adultes sont toujours écartés.

## 0.123.0 — La mise à jour du pack MAME

- 🕹 Quand Firehouse passe à une nouvelle version de MAME, l'écran du pack l'annonce (combien de fichiers ont changé,
  combien de Go, combien de temps) et propose « ⬆ Mettre à jour le pack ». Après ton accord, chaque fichier changé est
  remplacé ; l'ancien n'est jamais effacé : il est gardé à part, dans le dossier « .frogtend-ancien » du pack.
- Un fichier que tu as changé toi-même, ou que MAME tient ouvert, est laissé tel quel (et dit) ; une coupure reprend
  où elle en était, sans rien perdre.
- Les fichiers que Firehouse ne sert plus restent où ils sont : Frogtend le dit, sans les déplacer.

## 0.122.0 — RetroArch servi par Firehouse

- 🎮 Quand Frogtend installe RetroArch, il le prend maintenant chez Firehouse (version 1.22.2, celle de ses cœurs),
  avec son empreinte vérifiée ; si Firehouse ne le sert pas, le site officiel de RetroArch, comme avant.
- La question avant l'installation annonce la version et la taille de CE paquet, et dit qu'il vient de Firehouse ;
  la mise à jour de RetroArch n'est plus proposée en boucle quand le site officiel a une version plus récente.

## 0.121.0 — Les jeux du pack MAME avec leur fiche

- 🕹 « Mettre ces jeux dans ma ludothèque » (pack MAME) ajoute maintenant chaque jeu AVEC sa fiche de Firehouse
  (jaquette, résumé, genres) : un jeu par fiche, ses variantes (clones) rangées comme des versions, la machine
  d'origine par défaut.
- Frogtend dit si ton MAME n'est pas à la version du pack (sinon certains jeux ne démarreraient pas).

## 0.120.0 — Tout MAME depuis Firehouse

- 🕹 📥 Importer ▸ MAME Arcade Full Set ▸ « Tout MAME depuis Firehouse » : Frogtend propose de recevoir tout le
  romset de Firehouse (MAME 0.289, environ 40 Go) dans un dossier à lui (proposé sur le disque qui a le plus de place,
  modifiable). Il annonce d'abord combien de fichiers, combien de Go, combien de temps et la place libre, et ne
  commence qu'après ton accord.
- Tu peux arrêter quand tu veux (après le fichier en cours) : la suite reprend où elle en était. Les disques (CHD) de
  quelques jeux se proposent à part. Rien n'est jamais effacé ni remplacé ; un dossier qui contient déjà autre chose est
  refusé (jamais ton dossier de ROM).
- À la fin, « Mettre ces jeux dans ma ludothèque » trie le dossier avec la liste MAME, comme un import.

## 0.119.0 — Manettes RetroArch servies par Firehouse

- 🎮 Les profils de manettes de RetroArch viennent maintenant de Firehouse, dans une version stable (1.22.0) dont
  l'empreinte est vérifiée ; ils complètent ceux déjà là sans jamais les remplacer.
- MAME 0.289 est désormais hébergé par Firehouse (vérifié : il s'installe comme avant).

## 0.118.0 — La liste MAME vient de Firehouse

- 🕹 📥 Importer ▸ MAME Arcade Full Set n'a plus besoin du fichier MAME.xml de LaunchBox : Firehouse donne la liste
  MAME (version 0.289), qui dit pour chaque zip si c'est un jeu, un clone, un BIOS, s'il marche… Elle est gardée sur
  le PC pour la suite (et hors ligne).
- Le fichier de LaunchBox reste possible en secours, si Firehouse ne répond pas et que la liste n'a jamais été reçue.

## 0.117.0 — Tes jeux importés trouvent leur jaquette

- 🔎 Les jeux importés de ton disque qui n'avaient pas de fiche peuvent maintenant être cherchés dans la base de
  Firehouse (📥 Importer ▸ Reconnaître mes jeux importés, en bas : « Chercher mes jeux sans fiche ») : Frogtend
  annonce d'abord combien, et seuls leurs noms partent (aucun fichier n'est lu ni modifié).
- Un jeu trouvé à coup sûr reçoit sa jaquette et son résumé tout seul ; quand Firehouse hésite, c'est toi qui
  choisis parmi ses propositions (ou « aucun de ceux-là »). S'il est déjà dans ta ludothèque, ton jeu y est relié.
- Le résumé apparaît dans le panneau du jeu ; s'il n'existe qu'en anglais, Frogtend le dit et le replie.

## 0.116.0 — Petits restes avant la bêta

- 🎮 mGBA : les triches de chaque personne sont rangées dans son dossier, comme ses parties.
- 💾 Switch : les parties communes à tous (quelques jeux en ont, comme sur la vraie console) partent aussi dans ta
  sauvegarde, et reviennent sur un nouveau PC si elles y manquent.

## 0.115.0 — Vita plus rapide, sauvegardes annoncées

- ⚡ Un jeu PS Vita déjà installé dans Vita3K se lance directement : il n'est plus réinstallé à chaque partie.
- 💾 Une grosse sauvegarde est annoncée avant d'être envoyée : au-delà de 200 Mo de parties nouvelles (réglable dans
  ⚙ Options ▸ Emplacements), Frogtend te demande d'abord ; une sauvegarde automatique attend que tu la lances toi-même.

## 0.114.0 — Chacun ses parties PS Vita

- 🎮 Dans Vita3K (PS Vita), chaque personne a maintenant son propre utilisateur Vita, créé par Frogtend la première
  fois qu'elle joue : ses parties sont à elle, et partent dans SA sauvegarde chez Firehouse.
- Les parties PS Vita d'avant sont recopiées pour la première personne qui joue (l'originale reste).
- Sur un nouveau PC, la restauration recrée ton utilisateur Vita et y remet tes parties, sans jamais écraser.
- (Seulement pour un Vita3K installé par Frogtend, dit « portable ».)
- 🛠 Le suivi d'une partie ne prend plus jamais un programme étranger pour un morceau du jeu (cas rare sur un PC très
  chargé, où la partie ne semblait jamais finie).

## 0.113.0 — Chacun ses parties Wii U

- 🎮 Dans Cemu (Wii U), chaque personne a maintenant son propre compte Wii U, créé par Frogtend la première fois
  qu'elle joue : ses parties sont à elle, et partent dans SA sauvegarde chez Firehouse (avec les données communes de
  ses jeux, comme sur la vraie console).
- Les parties Wii U que tu avais avant sont recopiées pour la première personne qui joue (l'originale reste).
- Sur un nouveau PC, la restauration recrée ton compte Wii U et y remet tes parties, sans jamais écraser une partie
  différente.
- (Seulement pour un Cemu installé par Frogtend, dit « portable » ; un Cemu installé à la main reste comme avant.)

## 0.112.0 — Chacun ses parties Switch

- 🎮 Dans Eden (Switch), chaque personne a maintenant son propre utilisateur Switch, créé par Frogtend la première
  fois qu'elle joue : ses parties sont à elle, et partent dans SA sauvegarde chez Firehouse.
- Les parties Switch que tu avais avant sont recopiées pour la première personne qui joue (l'originale reste).
- Sur un nouveau PC, la restauration recrée ton utilisateur Switch et y remet tes parties, sans jamais écraser une
  partie différente.
- (Seulement pour un Eden installé par Frogtend, dit « portable » ; un Eden installé à la main reste comme avant.)

## 0.111.0 — Tes parties PS3 dans ta sauvegarde

- 💾 Ta sauvegarde chez Firehouse garde maintenant tes parties PS3 et tes trophées (ceux de ton compte dans RPCS3).
  Tes licences de DLC, elles, ne quittent jamais le PC.
- Sur un nouveau PC, la restauration les remet dans ton compte RPCS3 (créé s'il manque), sans jamais écraser une
  partie différente déjà là.

## 0.110.0 — Les mises à jour PS3, dans l'ordre

- 🔄 Les mises à jour d'un jeu PS3 servies par Firehouse (par exemple les 18 de Gran Turismo 5) apparaissent
  chacune avec son numéro (« Mise à jour 01.05 »…), dans l'ordre où elles doivent s'installer. Avant, Frogtend les
  confondait toutes en une seule.
- Cocher une mise à jour coche aussi celles qui doivent passer avant ; une mise à jour n'est jamais installée sans
  les précédentes, et la suite s'arrête si l'une d'elles échoue.
- Une mise à jour déjà dépassée par celle qui est installée est marquée installée, et n'est jamais renvoyée.
- 💾 Avant la première mise à jour, les parties de ce jeu (celles de tous les comptes de la maison) sont copiées à
  l'abri, dans le dossier de RPCS3 (« .frogtend-sauvegardes ») ; sans cette copie, rien n'est installé.

## 0.109.0 — Avant la bêta (5) : lire une carte e-Reader

- 🃏 Une carte e-Reader se lit maintenant, comme sur la vraie console : « ▶ Jouer » (ou « ▶ Lire cette carte » sur la
  fiche) demande quelle carte lire s'il y en a plusieurs, puis mGBA ouvre la cartouche e-Reader et y passe la carte.
  Les cartes japonaises vont dans la cartouche japonaise, les autres dans l'américaine.
- 🎴 S'il manque la cartouche e-Reader sur le PC, Frogtend le dit et propose de l'y mettre (tu vois sa taille avant de
  dire oui).
- 🎮 mGBA (Game Boy Advance) rejoint les émulateurs que Frogtend installe et règle : les parties de chaque personne
  sont rangées à part, et ta sauvegarde chez Firehouse les garde. Une partie que mGBA avait déjà écrite à côté d'un
  jeu est recopiée pour toi au premier lancement (l'originale reste où elle était).
- ⏸ Le menu en jeu fige mGBA pendant qu'il est ouvert.
- Hors ligne, une carte se lit quand même : Frogtend garde la liste des cartouches de Firehouse.

## 0.108.0 — Une synchronisation bien plus rapide

- ⚡ Firehouse a corrigé sa lenteur (contrat 1.30) : la synchronisation complète de ta ludothèque prend maintenant
  environ 16 secondes au lieu de 10 minutes, et celle de tous les jours environ 1 seconde (mesuré depuis Venkman).
- Frogtend demande en plus les listes compressées (plus légères, utile chez une connexion modeste). Les fichiers de
  jeux, eux, ne le sont jamais : leur reprise et leur vérification restent exactes.

## 0.107.0 — Avant la bêta (4) : les cartes e-Reader

- 🃏 Un jeu e-Reader (Pokemon-e TCG a 661 cartes) garde plusieurs cartes sur ton PC : sur la fiche du jeu, chaque
  carte a « ➕ Ajouter cette carte » ou, si elle est déjà là, « 🗑 Retirer cette carte ». Chaque carte est
  téléchargée et vérifiée à part ; en retirer une ne touche pas aux autres.
- Annuler une carte en cours d'ajout ne retire qu'elle : le jeu et ses autres cartes restent jouables.
- Ta sauvegarde chez Firehouse garde toutes tes cartes, et une restauration les remet toutes.
- (Le lancement d'une carte dans mGBA arrive quand Firehouse servira la liste des cartouches e-Reader.)

## 0.106.0 — Avant la bêta (3) : chaque fichier vérifié

- 🔒 Chaque fichier téléchargé depuis Firehouse est maintenant vérifié par son empreinte : un fichier arrivé abîmé est
  écarté (jamais gardé), et c'est dit. La vérification se fait pendant le téléchargement, même après une reprise ;
  la relecture d'un gros début déjà reçu se met en pause et montre sa progression. (Les jeux téléchargés avant cette
  version ne sont pas revérifiés.)
- 🔎 Les longues listes de choix (plus de 20 : par exemple les 661 cartes de Pokemon-e TCG) ont un champ « Chercher ».

## 0.105.0 — Avant la bêta (2) : la place des images, Taodbox hors ligne

- 💾 Nouveau réglage (⚙ Options ▸ Emplacements) : la place au plus des images gardées par profil (2 Go d'office).
  Au-delà, les moins vues partent après une synchronisation — jamais celles des jeux de ce PC, jamais tes livrets.
- 🛋 Taodbox hors ligne : la photo et le logo des consoles de tes jeux sont gardés à l'avance, comme les fonds des
  jeux. Les images d'une console qui n'est plus servie à ton profil partent au ménage.
- 📖 La liste des documents d'un jeu (livrets, musiques) n'est redemandée à Firehouse que si elle a changé, et elle
  est oubliée quand le jeu n'est plus visible pour ton profil (les fichiers téléchargés restent).

## 0.104.0 — Avant la bêta (1) : mods, contenus, GameCube

- 🧩 Un mod rangé dans un seul dossier (« MonMod/… ») : après le téléchargement, Frogtend te demande s'il faut poser
  son contenu directement dans le jeu ou le dossier tel quel ; rien n'est posé avant ta réponse.
- 🧩 Avant d'installer un mod (GitHub ou Nexus), Frogtend propose une copie du jeu — une fois par jeu, la place
  vérifiée avant, le jeu bloqué pendant la copie. Les messages ne promettent plus que tes parties sont à l'abri
  quand Frogtend ne sait pas où elles sont.
- 📦 Un DLC PS3 de Firehouse illisible (abîmé au téléchargement) est signalé au lieu d'être ignoré en silence.
- 💿 GameCube : Dolphin change de disque tout seul pour les jeux en plusieurs disques (sauf si tu l'as désactivé).
- Une archive 7z d'un format que Frogtend ne lit pas le dit clairement, avec quoi faire.

## 0.103.1 — Le menu en jeu ne touche qu'au jeu

- 🛡 Quand le menu en jeu fige le jeu, ferme ses fenêtres, lui rend le premier plan ou y branche Cheat Engine,
  Frogtend ne touche plus jamais à lui-même ni à ce qui l'a lancé (Steam, l'explorateur, Sunshine) — la même
  protection que pour « Quitter » (0.99.2).

## 0.103.0 — Les icônes des consoles

- 🎮 Dans la liste des plateformes, chaque console a sa petite icône (celles de libretro, servies par Firehouse),
  de la couleur du texte de ton thème : elle s'adapte au clair, au sombre et à chaque skin.
- Une console sans icône garde sa place : les noms restent bien alignés.

## 0.102.0 — Les consoles dans Taodbox

- 🛋 Dans Taodbox, les boutons des consoles portent leur logo (sinon leur bannière, sinon leur nom).
- Choisis une console : sa photo s'affiche en fond d'écran (le fond du jeu choisi passe devant quand il en a un).
- « ⓘ Crédits » montre, sans navigateur, l'auteur, la licence et l'adresse des images libres affichées.

## 0.101.0 — La fiche de chaque console

- 🕹 Choisis une console dans la liste : le panneau de droite montre sa bannière (ou son logo), son fabricant, son
  année de sortie et sa description en français, servis par Firehouse.
- Les images et les textes venus de sources libres (Wikipédia, Wikimedia Commons, libretro) portent leurs crédits :
  auteur, licence, et un lien « source » vers l'original, comme leurs licences le demandent.
- Les images sont gardées sur le PC pour ton profil : elles restent visibles hors ligne, et ne sont retéléchargées
  que si Firehouse les change.

## 0.100.0 — Les noms courts des consoles

- 🎮 Les consoles portent maintenant les noms courts que tu as choisis dans Firehouse : « Mega Drive » au lieu de
  « Sega Genesis », « Super Nintendo », « PC Engine »… Partout : la liste des plateformes (rangée à la bonne lettre),
  les fiches, les cartes, Taodbox, les téléchargements, les réglages et les messages de « Prêt à jouer ».
- Rien d'autre ne change : tes réglages par console (émulateurs, dossiers, plateformes masquées) restent attachés
  au nom d'origine, et une console sans nom court garde son nom habituel.

## 0.99.2 — Quitter un jeu ne ferme jamais autre chose que ce jeu

- 🛡 Quand tu quittes un jeu et que son émulateur refuse de se fermer, Frogtend termine les programmes de CE jeu.
  Il les reconnaissait par le « numéro de parent » que Windows donne à chaque programme ; or Windows réutilise ces
  numéros : dans de rares cas, un programme sans rapport (et même Frogtend lui-même) pouvait passer pour un morceau
  du jeu. C'est corrigé : un vrai programme du jeu est né APRÈS lui, et Frogtend ne se ferme jamais lui-même.
- C'est ce qui avait coupé la suite de tests pendant la livraison de la 0.99.1.

## 0.99.1 — Les dernières finitions avant la bêta

- 📥 Après une restauration, les parties de tes émulateurs retrouvent leur émulateur même s'il a changé de dossier
  (installé à la main sur l'ancien PC, autre version…) : Frogtend le reconnaît à son programme, sans jamais deviner
  (dans le doute, il ne repose rien, et jamais les mêmes parties chez deux émulateurs). Elles sont aussi reposées
  quand tu règles un émulateur depuis les Options.
- 💾 Un disque dur USB externe n'est plus proposé d'office pour tes jeux s'il y a un disque interne (on peut le
  débrancher) ; s'il est le seul, c'est dit : « garde-le branché ».
- 🛋 Taodbox lancé sur un PC sans profil : un écran clair « Crée ton profil à l'écran du PC », avec « ⌨ Créer au
  clavier » et « ⏻ Quitter » (plus d'impasse en plein écran).
- Le mode simulé (des exemples pour le développement) n'est plus proposé à la famille.

## 0.99.0 — Prêt pour un PC neuf (ou formaté)

- 📁 Ton premier jeu sur un PC neuf : Frogtend te PROPOSE où le ranger (sur le disque qui a le plus de place, avec la
  place libre affichée), un seul oui suffit. Fini le « va dans les Options ».
- 🎮 Les émulateurs s'installent sur un disque qui existe vraiment sur ce PC (`Frogtend\Emulateurs`), plus jamais
  sur un disque « E: » supposé. Si l'installation échoue, rien n'est retenu.
- 📥 PC formaté ou nouveau PC : avec ton jeton (même un nouveau), Frogtend te propose de restaurer les sauvegardes de
  ton compte, même sous un autre nom de profil. Si tes anciens dossiers n'existent plus, il te demande où ranger tes
  jeux au lieu de les oublier. Les parties de tes émulateurs sont reposées dès que l'émulateur est réinstallé.
- 🛡 Ta sauvegarde chez Firehouse n'est plus jamais vidée par un profil recréé : tant qu'elle n'est ni restaurée ni
  écartée par toi, rien n'est envoyé — Frogtend te demande : la restaurer, la remplacer, ou plus tard. Ce qui attend
  encore d'une restauration (jeux pas remis, émulateurs pas installés) reste protégé chez Firehouse.

## 0.98.0 — Les DLC et licences de tes jeux PS3 de Firehouse

- 📦 Un jeu PS3 téléchargé depuis Firehouse avec ses contenus (God of War III et ses 12 paquets, par exemple)
  propose maintenant TOUS ses DLC, mises à jour et licences dans « Contenus additionnels », même ceux d'une autre
  édition du jeu. Chaque licence va avec son paquet, reconnu par son contenu et pas par son nom.
- Une licence servie sans son paquet est proposée seule. Une licence déjà dans ton compte RPCS3 n'est JAMAIS
  remplacée par une autre.
- Frogtend vérifie que RPCS3 a vraiment installé quelque chose avant de le noter, et refuse si RPCS3 est ouvert.
- 💾 GTA V : les parties de ton profil Rockstar (dans tes Documents) sont maintenant trouvées et mises à l'abri.

## 0.97.0 — Les parties de tes jeux Steam, même hors du nuage

- 💾 Mettre mes parties à l'abri (jeu Steam) copie maintenant AUSSI les parties que le jeu range hors du nuage de
  Steam, aux endroits connus de PCGamingWiki (par Firehouse) : par exemple les 25 parties d'XCOM 2 dans tes
  Documents (OneDrive), que Steam ne gardait pas.
- Frogtend ne devine jamais : un endroit qu'il ne sait pas lire est compté et dit, un dossier trop grand ou trop
  général (le dossier du jeu entier, tes Documents…) n'est jamais copié.
- Refusé pendant une partie, même lancée depuis Steam. Rien n'est écrit chez Steam ni dans tes dossiers.

## 0.96.0 — La fiche de tes jeux de boutique

- Le panneau d'un jeu de tes boutiques montre maintenant sa fiche : résumé, genres, développeur, éditeur, date de
  sortie et captures d'écran.
- Pour un jeu Steam : la fiche EN FRANÇAIS de la boutique Steam (gardée une semaine). Pour les autres (GOG, Epic,
  Xbox…) : ce que GOG Galaxy en sait sur ton PC, en anglais (c'est dit).
- Rien n'est écrit chez les boutiques.

## 0.95.0 — Tes jeux Epic, lancés par Epic et suivis

- Un jeu installé par l'Epic Games Launcher (TerraScape…) devient un vrai jeu de ta ludothèque : ▶ Jouer demande à
  Epic de le lancer (exactement comme le raccourci qu'Epic pose sur ton Bureau), puis Frogtend suit la partie (menu
  en jeu, manette → clavier, temps de jeu, pause des travaux de Firehouse).
- Il est dans ta ludothèque et en Taodbox, avec sa pastille « Epic ». Unreal Engine et ses plugins ne sont jamais
  pris pour des jeux.
- Si Epic ne voit plus le jeu installé, Frogtend le dit au lieu de lancer quoi que ce soit.
- Frogtend n'écrit rien dans le dossier d'un jeu Epic et ne le désinstalle jamais.

## 0.94.0 — Un jeu, une carte, et d'où il vient

- Un jeu que tu possèdes sur plusieurs boutiques (GTA V sur Steam et Epic, Age of Empires IV sur Steam et Xbox…)
  n'a plus qu'UNE carte dans ta ludothèque et en Taodbox. Frogtend s'appuie sur GOG Galaxy pour savoir que ce sont
  les mêmes jeux (jamais sur le seul titre).
- S'il est installé de plusieurs côtés, ▶ Jouer (et ⚙ Gérer le jeu) te demande à chaque fois laquelle utiliser :
  chacune a ses parties et ses mises à jour.
- Le panneau montre toutes ses boutiques, où il est installé, et le temps de jeu en somme avec le détail.
- Chaque jeu porte de petites pastilles qui disent d'où il vient : Steam, GOG, Epic, Xbox…, Firehouse, ou Disque
  pour un jeu importé.
- Pour réunir tes jeux déjà importés : ⚙ Options ▸ Boutiques ▸ GOG Galaxy ▸ relire tes jeux une fois.

## 0.93.0 — Tes jeux GOG, lancés par GOG Galaxy et suivis

- Un jeu GOG installé sur ce PC (Horizon Zero Dawn, Cyberpunk 2077…) devient un vrai jeu de ta ludothèque, comme
  tes jeux Steam : ▶ Jouer demande à GOG Galaxy de le lancer (son nuage, ses succès et son temps de jeu suivent),
  puis Frogtend suit la partie (menu en jeu, manette → clavier, temps de jeu, Firehouse met ses travaux en pause).
- En Taodbox, tes jeux GOG installés sont dans la grille.
- ⚙ Gérer le jeu ▸ 🏆 Succès pour un jeu GOG, et dans le menu en jeu.
- Frogtend n'écrit rien dans le dossier d'un jeu GOG et ne le désinstalle jamais.

## 0.92.0 — Les succès RetroAchievements en détail

- Pour tes jeux d'émulateur (compte RetroAchievements relié) : 🏆 Voir les succès dans le panneau du jeu, ⚙ Gérer le
  jeu ▸ 🏆 Succès (bureau et Taodbox), et le menu en jeu. Chaque succès avec son badge (gris tant qu'il n'est pas
  obtenu), ce qu'il demande, ses points, la date où tu l'as eu et sa rareté.
- Hors ligne, Frogtend dit que RetroAchievements ne répond pas, au lieu de dire qu'il n'y a pas de succès.

## 0.91.0 — Les jeux PC de fans, prêts à jouer

- Firehouse sert maintenant des jeux PC « de fans » (Mega Man, MUGEN…) dans une archive. Frogtend l'installe en
  entier (dossiers compris) dans le dossier du jeu, choisit tout seul le programme à lancer que Firehouse indique,
  et le jeu est prêt : ▶ Jouer.
- Il n'écrit jamais par-dessus un jeu déjà installé ; s'il manque de place ou si l'archive est douteuse, il le dit et
  ne laisse rien à moitié.

## 0.90.0 — Tes succès en détail

- 🏆 Voir les succès : la liste complète d'un jeu de tes boutiques — icône (grise tant qu'il n'est pas obtenu), nom,
  description, date d'obtention, et sa rareté en mots (« 4 % des joueurs : très rare »). Ceux que tu as obtenus
  d'abord, les plus récents en tête ; puis les plus faciles à obtenir.
- Un succès secret garde sa description cachée tant que tu ne l'as pas ; choisis-le pour la montrer quand même.
- Dans le panneau d'un jeu GOG Galaxy (bouton « Voir les succès »), dans ⚙ Gérer le jeu ▸ 🏆 Succès d'un jeu Steam
  (au bureau et en Taodbox), et dans le menu en jeu, à la manette.
- Pour l'instant, le détail vient de GOG Galaxy (lu sur ce PC, sans rien y écrire), y compris pour tes jeux Steam :
  ses textes sont en anglais. Les succès de Steam en français viendront quand ton compte Steam sera relié dans
  Frogtend (⚙ Options ▸ Boutiques ▸ Steam, avec une nouvelle clé).

## 0.89.0 — Des mods dans tes jeux Steam

- ⚙ Gérer le jeu ▸ 🧩 Mods : maintenant aussi pour tes jeux Steam, ceux de Firehouse (GitHub) comme ceux de Nexus
  Mods. Le mod se pose dans le dossier du jeu ; les fichiers d'origine qu'il remplace sont gardés dans les données
  de Frogtend, et il se retire proprement.
- Comme pour Cheat Engine : un jeu protégé par un anti-triche n'a jamais de mod ; un jeu en ligne, ou dont on ne
  sait rien, demande d'abord ton accord (« risque de bannissement »).
- Avant un mod, les parties que Steam garde pour son nuage sont mises à l'abri. Rien ne se fait pendant que Steam
  met le jeu à jour, ni pendant une partie.
- Si Steam met ensuite le jeu à jour, le mod est marqué ⚠ (il a pu être défait). Le retirer laisse les nouveaux
  fichiers de Steam en place, puis propose d'ouvrir « Vérifier l'intégrité des fichiers » dans Steam.
- Un mod se pose à la racine du jeu Steam (Frogtend ne sait pas quel programme Steam lance).

## 0.88.0 — Les jeux Switch avec leurs mises à jour et DLC

- Firehouse sert maintenant certains jeux Switch avec leur dernière mise à jour et leurs DLC. Frogtend lance
  toujours le jeu lui-même (jamais une mise à jour ou un DLC à sa place), et le bloc « 📦 » de la fiche propose
  ensuite, en un clic, qu'Eden les lise.
- Ce clic ne fait rien d'autre qu'ajouter le dossier du jeu à la liste des contenus d'Eden (copie de sauvegarde de
  ses réglages avant). Il faut Eden, installé par Frogtend : avec un autre émulateur Switch, le bloc le dit.

## 0.87.0 — Les parties de tes jeux Steam à l'abri

- ⚙ Gérer le jeu ▸ 💾 Mettre mes parties à l'abri : maintenant aussi pour tes jeux Steam. Frogtend copie les
  parties que Steam garde pour son nuage, où que le jeu les range (dossier de Steam, tes Documents même dans
  OneDrive, AppData…), chacune vérifiée. Rien n'est jamais écrit chez Steam.
- Une partie jouée depuis la dernière synchronisation de Steam est copiée telle quelle (jamais perdue).
- Un fichier qui n'est que dans ton nuage OneDrive (pas sur ce PC) n'est pas copié : Frogtend te le dit.
- Si rien n'a changé depuis le dernier abri, il n'en refait pas un.
- Ces abris partent aussi chez Firehouse avec la sauvegarde de ton profil (accord de Seb du 21/10). Les remettre en
  place viendra plus tard.

## 0.86.0 — Triches et Cheat Engine pour tes jeux Steam

- ⚙ Gérer le jeu ▸ 🧰 Triches et Cheat Engine : maintenant aussi pour tes jeux Steam (et tous tes jeux PC), au bureau.
  Frogtend demande à Firehouse ce qu'il connaît du jeu par son numéro Steam.
- Avant de brancher Cheat Engine sur un jeu en cours (page des triches ou menu en jeu) :
  - un jeu protégé par un anti-triche (GTA V : BattlEye…) : c'est refusé, ton compte pourrait être banni ;
  - un jeu qui se joue aussi en ligne, ou dont on ne sait rien : un avertissement « risque de bannissement », puis
    c'est toi qui choisis.
- La page des triches montre ce que dit PCGamingWiki du jeu : anti-triche, jeu en ligne.
- Cheat Engine se branche sur le bon programme même quand le jeu s'est relancé tout seul (cas fréquent avec Steam).
- Les mods des jeux Steam arrivent dans une prochaine version : ils poseront leurs fichiers dans le dossier du jeu,
  en gardant les fichiers remplacés dans les données de Frogtend (accord de Seb du 21/10). Un jeu de boutique n'est
  jamais copié en entier : Steam sait le réparer.

## 0.85.1 — Les jeux sur plusieurs disquettes zippées

- Les jeux d'ordinateurs japonais et Amstrad sur plusieurs disquettes (PC-8801, CPC… 387 jeux chez Firehouse) :
  Firehouse range chaque disquette dans un zip, que l'émulateur ne sait pas ouvrir. À l'installation, Frogtend
  décompresse maintenant chaque disquette à côté de la liste des disques, puis lance la liste : l'émulateur passe
  d'une disquette à l'autre tout seul.
- Avant de lancer, Frogtend vérifie que chaque disque de la liste est bien là ; sinon il le dit au lieu de lancer un
  jeu qui ne démarrerait pas.
- Une disquette dans laquelle le jeu a écrit ta partie est mise à l'abri avant que le jeu soit retiré ou
  réinstallé, et elle n'est jamais écrasée.

## 0.85.0 — Tes jeux Steam deviennent des jeux de Frogtend

- Un jeu Steam installé sur ce PC est maintenant un vrai jeu de ta ludothèque : ▶ Jouer demande à Steam de le lancer
  (mises à jour et sauvegardes dans le nuage comprises), puis Frogtend suit la partie comme pour ses propres jeux :
  menu en jeu, manette → clavier, plein écran, temps de jeu, et Firehouse met ses travaux en pause pendant que tu
  joues.
- En Taodbox, tes jeux Steam installés sont dans la grille avec les autres.
- Pendant que Steam prépare le jeu (une mise à jour peut prendre quelques minutes), un message le dit, et un second
  appui ne lance rien de plus.
- Frogtend n'écrit jamais rien dans le dossier d'un jeu Steam et ne le désinstalle jamais : c'est Steam qui s'en
  charge. Les mods des jeux de tes boutiques viendront ensuite.
- GOG, Epic et les autres boutiques : toujours ouverts par GOG Galaxy pour l'instant.

## 0.84.2 — Tes jeux MAME reconnus un par un

- 🔗 Reconnaître mes jeux importés reconnaît maintenant tes jeux d'arcade MAME même si ton romset est « fusionné »
  (les variantes rangées dans le zip du jeu principal) : essai sur tes 30 premiers zips, 16 reconnus à coup sûr au
  lieu de 4.
- Frogtend te prévient quand il manque, à côté du jeu, ce dont MAME aura besoin pour le lancer : un BIOS (neogeo…),
  un périphérique, ou un disque (CHD).
- Les disques CHD d'un jeu d'arcade sont reconnus eux aussi (Frogtend ne lit que leur en-tête).

## 0.84.1 — Un jeu importé relié prend la fiche de Firehouse

- Un jeu de ton disque relié à Firehouse montre maintenant SA fiche : jaquette, résumé, genres, documents, triches et
  mods. Il n'apparaît qu'une fois dans ta ludothèque, marqué « installé » ; ▶ Jouer lance toujours TON fichier.
- Les autres personnes de ce PC qui ont le droit de voir ce jeu chez Firehouse le voient aussi « sur ce PC » et
  peuvent y jouer (avec leurs propres sauvegardes) ; seule la personne qui l'a importé peut le gérer.
- ⚙ Gérer le jeu ▸ « 🔗 Ce n'est pas ce jeu (ne plus relier) ».
- Retirer un jeu importé relié garde son lien en sommeil : si tu réimportes le même fichier, il retrouve sa fiche ;
  en attendant, rien n'empêche de télécharger ce jeu depuis Firehouse.

## 0.84.0 — Firehouse reconnaît tes jeux importés

- 📥 Importer ▸ **🔗 Reconnaître mes jeux importés** : Firehouse compare les jeux que tu as ajoutés depuis ton
  disque (ROM, MAME…) avec les siens. Avant de lancer, Frogtend te dit combien de fichiers il va lire et combien ça
  pèse. Tes fichiers sont lus sans rien modifier ; seuls leurs NOMS et leurs empreintes partent vers Firehouse, jamais
  l'endroit où ils sont rangés.
- Les jeux reconnus à coup sûr sont reliés tout seuls à leur fiche de Firehouse. Pour les autres, Frogtend te montre
  ce que propose Firehouse : « C'est ce jeu » ou « Ce n'est pas lui ». Tu peux toujours défaire un lien.
- Un jeu relié n'est jamais retéléchargé depuis Firehouse : il est déjà sur ton PC.
- Un disque réseau n'est lu en entier que si tu le demandes.
- À venir : la fiche, les images et les triches de Firehouse affichées sur un jeu relié.

## 0.83.0 — Frogtend sait où sont tes jeux Steam et GOG

- Un jeu Steam n'est plus dit « installé » pendant qu'il se télécharge ou se met à jour : seulement quand il est prêt
  à jouer.
- Frogtend connaît maintenant le dossier de tes jeux Steam et GOG installés (il le lit, sans jamais rien y écrire).
  C'est la première marche pour suivre tes parties de ces jeux, puis pour leurs mods et leurs triches.
- Un chemin de Steam avec des accents est maintenant lu correctement.

## 0.82.3 — On voit où en est l'installation d'un mod

- Pendant l'installation d'un mod, le message en bas de l'écran montre maintenant l'étape (téléchargement,
  décompression, pose dans le jeu), une barre de progression, la vitesse et le temps restant. Il ne se ferme plus
  par un clic malencontreux.
- Pour un mod de Nexus, la taille est « environ » (Nexus ne donne qu'une taille arrondie).

## 0.82.2 — Les mods en .7z aussi

- Les mods en archive **.7z** s'installent maintenant comme les .zip, depuis Nexus Mods ou depuis la liste de
  Firehouse : même accord, mêmes vérifications, fichiers remplacés gardés de côté, retirables pareil.
- Ils sont lus par le petit Frogtend à part de la 0.82.1 : un .7z abîmé ou piégé est écarté sans rien toucher au jeu.
- Les .rar ne sont pas encore pris en charge : Frogtend te le dit, et tu peux choisir un autre fichier ou l'installer
  à la main.

## 0.82.1 — Les archives 7z ne peuvent plus fermer Frogtend

- Une archive .7z abîmée ou piégée (jeu, émulateur, ROM pour les succès) pouvait faire fermer Frogtend d'un coup.
  Elle est maintenant lue par un petit Frogtend à part, à la mémoire limitée par Windows : s'il échoue, Frogtend te
  dit que l'archive est abîmée et reste ouvert.
- Rien ne change pour toi : décompresser un jeu, installer un émulateur ou vérifier une ROM se fait comme avant.

## 0.82.0 — Les mods de Nexus Mods

- ⚙ Options ▸ Comptes ▸ **🧩 Nexus Mods** : colle ta clé d'API personnelle (gratuite, dans ton compte Nexus). Frogtend
  la vérifie auprès de Nexus, la range dans le coffre de Windows et ne l'affiche plus jamais. Chaque profil a la sienne.
- ⚙ Gérer le jeu ▸ 🧩 Mods : un mod marqué 🌐 est sur Nexus. **Ouvrir sur Nexus** ouvre sa page ; clique « Mod
  Manager Download » sur le fichier voulu : Frogtend le reçoit, te demande où le poser et ton accord, puis
  l'installe dans CE jeu (parties à l'abri, fichiers remplacés gardés de côté, retirable comme les autres mods).
- Nexus ne donne pas d'empreinte : Frogtend vérifie la taille, puis demande à Nexus de reconnaître le fichier reçu ;
  sinon rien n'est installé.
- Pour l'instant, seulement les mods en archive **.zip** (les .7z et .rar viendront ensuite).
- Frogtend prend en charge les liens « Mod Manager Download » (une seule fois, à cette mise à jour ou à la première
  installation : jamais repris ensuite).
  Si Vortex ou Mod Organizer les avait, ils leur sont rendus quand tu désinstalles Frogtend.
- Rien ne s'ouvre pendant une partie ni en Taodbox : le lien attend que tu reviennes au bureau.

## 0.81.2 — Les retouches PS3 en français

- 🩹 Retouches du jeu : les noms et les remarques des retouches arrivent maintenant **traduits en français** par
  Firehouse (« Désactiver le flou de mouvement », la mise en garde de « Débloquer les FPS »…). Un texte pas encore
  traduit reste en anglais, marqué comme tel.

## 0.81.1 — Codes et mods pour tes jeux importés

- Un jeu que tu as ajouté depuis ton disque (sans fiche Firehouse) a maintenant ses codes de triche et ses mods : 🎯
  Triches et mods sur sa fiche, et 🧩 Mods dans ⚙ Gérer le jeu (jeu PC).
- Frogtend les cherche chez Firehouse d'après le titre, la console, le NOM du fichier du jeu (jamais son chemin) et,
  pour un jeu PS3, son numéro de disque.

## 0.81.0 — Les mods des jeux PC, d'un clic

- ⚙ Gérer le jeu ▸ **🧩 Mods** (jeu PC) : les mods connus pour ce jeu. ⬇ s'installe d'un clic ; 🔗 se fait à la
  main (la page du mod l'explique) ; ✅ est installé (choisis-le pour le retirer).
- Avant ton oui : ce que fait le mod (en anglais pour l'instant), sa taille, s'il est libre de partage, si c'est une
  version d'essai, si sa page a déménagé, et si son empreinte manque.
- Frogtend le télécharge depuis la page de l'auteur (GitHub), vérifie qu'il a la bonne taille et la bonne empreinte,
  met tes parties à l'abri, garde de côté tout fichier du jeu qu'il remplace, puis l'installe. **Retirer** remet le jeu
  comme avant ; un réglage du mod que tu as changé est gardé (et copié de côté).
- Jamais de mod dans un jeu protégé contre la triche en ligne.

## 0.80.0 — Les scores d'arcade de chacun, et sauvegardés

- Dans les jeux d'arcade (MAME), ce que le jeu retient — meilleurs scores, réglages de la borne, tes touches, tes
  sauvegardes — est maintenant rangé dans TON profil : chaque personne de la maison a les siens, et ils partent avec
  la sauvegarde du profil.
- La première fois, ce que MAME avait déjà est recopié dans ton profil (rien n'est déplacé ni effacé).
- Aucun fichier de réglages de MAME n'est modifié ; un dossier que tu aurais réglé toi-même dans MAME est respecté.
- Correction : un jeu lancé par un « .bat » (qui rend la main aussitôt) pouvait, sur un PC très occupé, sembler ne
  jamais se terminer. Frogtend voit maintenant toujours la fin de la partie.

## 0.79.0 — Sauver ta partie dans les jeux d'arcade

- Pendant un jeu d'arcade (MAME), le menu en jeu propose enfin **💾 Sauver**, **📂 Charger** et **🔄 Recommencer**,
  comme pour les autres consoles.
- La sauvegarde rapide est la TIENNE : rangée dans ton profil (chaque personne de la maison a la sienne), et
  sauvegardée avec lui. Une sauvegarde ratée ne remplace jamais la bonne ; la précédente est gardée.
- Un jeu qui gère mal les sauvegardes (MAME le dit lui-même) : Sauver et Charger ne sont pas proposés, pour ne jamais
  te faire perdre une partie. Recommencer reste.

## 0.78.0 — Les patchs de tes jeux PS3

- ⚙ Gérer le jeu ▸ **🩹 Retouches du jeu (patchs)**, pour un jeu PS3 lancé par RPCS3 : les retouches connues pour
  CE jeu et SA version (Asura's Wrath : sans flou de mouvement, sans halo, sans flou d'arrière-plan, débloquer les
  images par seconde…). Un choix active ou désactive ; ça prend effet au prochain lancement. Tes fichiers de jeu ne
  sont pas modifiés : RPCS3 applique la retouche pendant que le jeu tourne.
- La remarque de l'auteur (souvent une mise en garde) est montrée AVANT d'activer. Les retouches d'une démo du même
  jeu ne sont pas montrées (elles ne s'appliquent pas à ton jeu).
- Sans Internet, ou si Firehouse retire une retouche : tu peux toujours désactiver celles qui sont actives.
- La liste vient de **Firehouse** (la liste officielle de RPCS3, vérifiée chaque jour). Au premier patch activé,
  Frogtend l'installe dans RPCS3 après ton oui (1,2 Mo), vérifiée avant d'être posée ; l'ancienne est gardée de côté.
  Tes propres patchs (`imported_patch.yml`) ne sont jamais touchés.
- Les retouches les plus courantes sont dites en français ; les autres restent en anglais (marqués), en attendant que
  Firehouse les traduise.
- La version du jeu est celle que RPCS3 lance vraiment (sa mise à jour installée, sinon le disque).

## 0.77.0 — Manette → clavier, plus simple

- « Jouer à la manette » (jeu fait pour le clavier) ▸ ✏ Bouton par bouton : au lieu de chercher dans une liste de 70
  touches, **appuie sur la touche voulue** sur ton clavier. « 📋 Dans la liste… » reste possible, et en Taodbox (sans
  clavier) c'est la liste.
- Une lettre de déplacement (Z Q S D) : Frogtend te demande si tu veux la LETTRE ou la PLACE de la touche (la place
  marche aussi sur un clavier anglais).
- **Un bouton tenu répète sa touche**, comme une touche tenue sur un clavier : les vieux menus qui ne défilent que
  touche tenue défilent enfin. Même délai et même vitesse que ton clavier dans Windows. Maj, Ctrl et Alt ne se
  répètent pas. Un jeu qui ferait l'action en boucle : « 🔁 Un bouton tenu répète sa touche : non » pour ce jeu.
- ⚠ Pour les jeux déjà réglés aussi : un bouton relié à Échap ou Entrée, s'il est TENU, envoie maintenant sa touche
  en boucle (comme une touche tenue). Appuie-le brièvement, ou coupe la répétition pour ce jeu.

## 0.76.0 — Gérer un jeu depuis le canapé

- En Taodbox, le bouton **Y** de la manette ouvre « ⚙ Gérer le jeu » sur la jaquette choisie (au clavier : la touche
  Menu ≣ ; à la souris : clic droit). Tu y règles l'émulateur, les commandes, la version, le plein écran, l'image et
  la fluidité d'un jeu PS3, « Figer pendant le menu », jouer à la manette un jeu fait pour le clavier, ou tu mets tes
  parties à l'abri.
- Tout se fait à la manette. Ce qui demande la souris (choisir un fichier dans l'explorateur de Windows, écrire une
  ligne de commande, l'installation guidée) n'est pas proposé en Taodbox ; si on y arrive quand même, Frogtend dit de
  le faire depuis le bureau.
- Retirer un jeu du PC reste au bureau.
- Quand le menu se ferme, la jaquette du jeu reste choisie.

## 0.75.0 — Les jeux Xbox : prévenu avant de lancer

- Avant de lancer un jeu Xbox dans l'émulateur xemu, Frogtend regarde la forme de son image disque. xemu ne lit
  qu'une image « XISO » : une copie complète du disque (image « Redump ») ne se lancerait pas. Frogtend te
  l'explique dans une fenêtre au lieu de lancer pour rien (en Taodbox aussi, et elle se ferme à la manette).
- Un jeu Xbox encore compressé (.zip, .7z, .rar) : Frogtend te dit de le décompresser d'abord. Quand il sait le
  faire, il te dit où : sélectionne le jeu dans la ludothèque, puis « 🗜 Décompresser pour jouer » dans son panneau.
- Frogtend ne lit que deux petits morceaux de l'image (quelques kilo-octets), jamais le fichier entier, et n'écrit
  rien.

## 0.74.1 — Un avertissement pour les jeux PS3

- 🎨 Image et fluidité prévient si RPCS3 est réglé pour oublier les effets déjà préparés (son « cache de shaders » est
  coupé) : le début de chaque partie peut alors être plus lent. Frogtend dit comment le rétablir, sans y toucher
  lui-même.

## 0.74.0 — L'image et la fluidité de tes jeux PS3

- ⚙ Gérer le jeu ▸ **🎨 Image et fluidité**, pour un jeu PS3 lancé par RPCS3 : la fluidité (sans saccades, rapide ou le
  plus sûr), la résolution (100 % à 300 %, avec ce que ça demande au PC), l'agrandissement plus net et sa netteté, la
  netteté des sols et des murs au loin, les bords lissés.
- Pour CE jeu seulement : les autres jeux PS3 gardent les réglages de RPCS3, et un réglage que tu ne touches pas suit
  toujours RPCS3. « Valeurs de RPCS3 » fait tout revenir. Prend effet au prochain lancement.
- Un jeu encore compressé (.zip) se décompresse d'abord, avec le bouton « 🗜 Décompresser pour jouer » de sa fiche :
  Frogtend le dit.
- Sûreté : un disque abîmé ne peut pas fermer Frogtend, le fichier de réglages du jeu n'est jamais laissé vide, et
  une configuration de RPCS3 illisible est signalée au lieu d'afficher des valeurs fausses.

## 0.73.0 — Frogtend vérifie aussi où il écrit

- Un émulateur ne s'installe que dans ton dossier des émulateurs (ou des outils) réglé.
- Les fichiers système (BIOS), cœurs RetroArch, réglages de manette et triches ne sont posés que dans le dossier d'un
  émulateur réglé, connu de Frogtend ou que tu viens de choisir.
- Un jeu importé n'est copié que dans un de tes emplacements de jeux ; un jeu DOS ne s'installe que dans le dossier que
  tu as choisi ; le dossier des abris de parties est celui que tu as réglé.
- Avant de chercher des jeux dans un dossier réseau, Frogtend te prévient que ce peut être long.

## 0.72.0 — Frogtend n'accepte un chemin que si tu l'as choisi

- Les fenêtres « Choisir un fichier / un dossier » sont maintenant ouvertes par le cœur de Frogtend lui-même : il sait
  ainsi ce que TU as choisi. Un programme pris ailleurs que dans le dossier du jeu, un dossier « installé ailleurs », un
  émulateur adopté ou un jeu importé ne sont acceptés que s'ils viennent de ce choix (ou d'un endroit déjà sûr : le
  dossier du jeu, le dossier des émulateurs réglé…).
- Un jeu DOS installé n'est importé qu'avec exactement les commandes DOSBox que Frogtend a préparées.
- Pour toi, rien ne change à l'usage : les mêmes fenêtres s'ouvrent, aux mêmes moments.
- Correctif : un jeu importé par son raccourci (.lnk) se lance maintenant (Windows l'ouvre), comme un .bat.
- Correctif : la fin d'une partie est mieux vue. Windows réutilise les numéros de processus : un autre programme qui
  reprenait celui du jeu pouvait faire croire la partie toujours en cours (et compter du temps de jeu en trop).

## 0.71.0 — Frogtend vérifie ce qu'il lance et ce qu'il efface

- Frogtend ne lance plus que des émulateurs et des outils réglés sur ce PC (Cheat Engine, RPCS3, DOSBox…). Un autre
  programme est refusé, avec la raison.
- Un jeu lancé par un fichier .bat n'ouvre que ce fichier, dans le dossier du jeu ; un raccourci, celui du jeu, du
  Bureau ou du menu Démarrer ; jamais une commande libre.
- « Le jeu est installé ailleurs » refuse un dossier qui ne peut pas être celui d'un jeu (la racine d'un disque,
  Windows, Program Files, ton dossier personnel, un dossier de jeux réglé, un dossier qui contient d'autres jeux…).
- Quand tu retires un jeu : rien n'est effacé hors du dossier du jeu, même par un raccourci de dossier (jonction).
  Un jeu installé ailleurs que dans son dossier Frogtend reste installé : Frogtend te le dit et te propose de lancer
  son désinstalleur (sa fenêtre s'ouvre, tu vérifies que c'est bien ce jeu).
- Ce qui est déjà réglé chez toi n'est pas touché : seuls les nouveaux choix sont vérifiés.

## 0.70.1 — Un jeu de Firehouse n'est jamais pris pour un jeu importé

- Correctif : Frogtend reconnaissait un jeu importé de ton disque à un numéro de version que Firehouse peut aussi
  donner à un vrai jeu. Un tel jeu aurait été traité comme importé (retiré de la ludothèque sans être désinstallé, ses
  images rangées ailleurs). Frogtend le reconnaît maintenant autrement, sans risque de confusion. Chez toi, rien ne
  change (vérifié sur tes 9 jeux).

## 0.70.0 — La fiche du jeu dit sa date de sortie, l'âge conseillé et l'avis des joueurs

- Dans la fiche d'un jeu : la date de sortie précise (« 28 février 1992 »), l'âge conseillé (« 18 ans et plus
  (PEGI) », quand il est connu) et l'avis des joueurs (« ★ 4,3 / 5 »).
- Un jeu qui n'est pas sorti normalement (accès anticipé, jamais sorti, version amateur, ROM modifiée…) le dit
  d'emblée, à côté de ses genres.
- Pour un jeu de ton PC, ces infos sont relues en direct chez Firehouse à chaque ouverture (un admin peut les
  corriger) ; sans Internet, celles déjà vues.

## 0.69.0 — Les émulateurs suivent les nouveaux réglages de la maison

- Firehouse donne maintenant la ligne de commande complète de chaque émulateur (Dolphin, PCSX2, RPCS3, Cemu, Eden,
  Xenia, xemu, MAME, BigPEmu…), vérifiée dans leurs sources. Frogtend la suit telle quelle, sans jamais doubler ses
  propres options.
- Un émulateur préparé dans la nuit du 19/10 avec une ligne en double est remis d'aplomb tout seul, sans question.
- Les machines de salon lancées par MAME (RCA Studio II, VTech CreatiVision, V.Smile…) reçoivent leur cartouche
  même zippée ; l'arcade garde sa commande habituelle.
- Une ligne de commande avec un mot inconnu (`%quelque_chose%`) n'est jamais lancée : Frogtend dit lequel et où le
  corriger.

## 0.68.2 — Une apostrophe ou une virgule dans un dossier ne casse plus un émulateur

- Correctif : un dossier comme « Jeux d'émulation » ou un profil « D'Aquin » rendait illisibles les réglages de xemu
  (Xbox) préparés par Frogtend ; un dossier comme « Zelda, TOTK » était compris par Eden (Switch) et Azahar (3DS) comme
  deux dossiers. Les chemins sont maintenant écrits comme ces émulateurs les attendent.
- Correctif Eden (Switch) : les dossiers de mises à jour et de DLC que Frogtend lui donnait étaient rangés au mauvais
  endroit de ses réglages, et Eden ne les voyait pas. Ils vont maintenant là où Eden les lit (vérifié dans ses
  sources) ; ceux déjà donnés sont repris au prochain ajout.
- MAME : un dossier de jeu dont le nom contient « ; » est refusé avec une explication (MAME le couperait en deux) ;
  le nom de la ROM ne change jamais.

## 0.68.1 — La sauvegarde n'envoie que les parties des jeux que tu vois

- Correctif de confidentialité : les parties mises à l'abri sur le PC (avant de retirer ou réinstaller un jeu) sont
  celles de TOUT le PC. La sauvegarde d'un profil n'envoie plus que celles des jeux que ce profil a le droit de voir
  chez Firehouse. Les autres restent sur le PC, rien n'est effacé ; ce qui en avait déjà été envoyé reste aussi chez
  Firehouse, tel quel (il n'est simplement plus mis à jour). Le message de fin de sauvegarde dit combien de jeux sont
  dans ce cas, sans jamais les nommer.
- Une ludothèque jamais synchronisée (profil tout neuf, ou jeton d'un autre compte) n'est pas sauvegardée : Frogtend
  te demande de synchroniser d'abord.

## 0.68.0 — Un nouveau jeton d'une autre personne ne voit rien de l'ancienne

- Quand tu remplaces le jeton Firehouse d'un profil (👤 Mon profil ▸ 🔑 Remplacer le jeton) par celui d'un AUTRE
  compte, Frogtend oublie aussitôt tout ce qui avait été reçu pour l'ancien : catalogue, fiches, images. La nouvelle
  personne ne voit que ce que Firehouse lui montre, après une synchronisation complète (environ 3 minutes).
- Pareil si le compte change de grade (un admin devenu mineur), si le jeton est changé ailleurs (Frogtend le voit à
  la synchronisation suivante), ou en mode simulé (dans le doute) ; et même sans Internet, à l'ouverture du profil.
- Une synchronisation déjà en route avec l'ancien jeton s'arrête d'elle-même : rien de ce qu'elle reçoit n'est gardé.
- Un jeton changé en mode simulé ne peut pas être vérifié : dans le doute, la vraie ludothèque du profil est vidée, et
  tout est relu (images comprises) au retour sur le vrai Firehouse.
- Un jeton renouvelé du même compte ne change rien. Tes jeux installés, tes jeux Steam/GOG et les documents déjà
  téléchargés restent.

## 0.67.1 — Le mode simulé ne touche plus à ta vraie ludothèque

- Correctif : un profil passé en mode simulé (Réglages ▸ Firehouse, pour une démonstration) rangeait ses jeux
  d'exemple à la place de ta vraie ludothèque, jusqu'à la synchronisation suivante. Le mode simulé a maintenant son
  propre rangement : revenu au vrai Firehouse, ta ludothèque est là, intacte, sans rien relire.
- ⏳ Pour nettoyer une ludothèque déjà mélangée, la PREMIÈRE synchronisation après cette mise à jour relit tout le
  catalogue une fois (environ 3 minutes) ; Frogtend reste utilisable pendant ce temps.

## 0.67.0 — Tes images aussi sans Internet, et un cache qui se range seul

- Taodbox garde à l'avance le fond et le logo de tes jeux installés (après chaque synchronisation, quelques centaines
  de Ko par jeu) : sans Internet, ils s'affichent quand même.
- Sans Internet, une jaquette ou une image déjà gardée à une autre taille s'affiche, au lieu d'une case vide.
- Après chaque synchronisation, Frogtend retire de son cache les images des jeux que Firehouse ne te montre plus.
  Les documents que tu as téléchargés (livrets, musiques, vidéos) ne sont jamais effacés, ni rien de tes jeux
  installés.

## 0.66.0 — Taodbox montre le fond et le logo de tes jeux

- Dans Taodbox, quand tu t'arrêtes sur un jeu, **son grand fond** apparaît derrière la grille et **son logo** s'affiche
  en haut (son titre, s'il n'a pas de logo). Rien ne change pendant que tu fais défiler avec la croix.
- Un jeu sans fond chez Firehouse montre une image du jeu, sinon le fond habituel du skin.
- Tout se coupe dans Réglages ▸ Ludothèque : **Fonds et logos des jeux dans Taodbox**.
- Avec les animations réduites, le fond et le logo apparaissent sans fondu (aussi dans le menu en jeu).

## 0.65.0 — Tes jeux suivent leur fiche quand Firehouse en réunit deux

- Quand Firehouse réunit deux fiches d'un même jeu, un jeu de ton PC rangé sous l'ancienne est **rattaché tout seul à
  la nouvelle** à la synchronisation : rien n'est retéléchargé, rien n'est effacé. Ton installation, ton temps de jeu,
  tes sauvegardes de parties et tes réglages (émulateur, commandes, plein écran, manette → clavier) suivent.
- Frogtend ne rattache que si tout concorde : même version, mêmes fichiers. Sinon il ne touche à rien, et le jeu reste
  jouable depuis sa fiche comme avant.
- Jamais pendant une partie, une installation ou un téléchargement : ce sera fait à la synchronisation suivante.
- Un téléchargement en attente dont la fiche vient d'être réunie reprend sous la nouvelle fiche, sans perdre ce qui
  était déjà reçu.
- Un vieux lien vers l'ancienne fiche ouvre la nouvelle.

## 0.64.1 — Un téléchargement à moitié reçu n'est plus jamais perdu

- Correctif important : quand Firehouse refusait la reprise d'un téléchargement (jeu introuvable, fiche réunie à une
  autre, Firehouse en maintenance…), Frogtend effaçait ce qu'il avait déjà reçu et recommençait de zéro. Désormais, le
  morceau reçu est TOUJOURS gardé ; il n'est recommencé que si Firehouse dit vraiment qu'il ne correspond plus.
- Une fiche réunie à une autre chez Firehouse est dite clairement (« réuni à la fiche N ») ; son rattachement
  automatique arrive dans une prochaine version.

## 0.64.0 — La galerie d'images du jeu

- Dans la fiche d'un jeu : **🖼 Images du jeu** — boîte en relief, dos, tranche, cartouche, écrans titre, images du
  jeu, logos… Un clic (ou A) ouvre la visionneuse : ◀ ▶ d'une image à l'autre, B ou Échap pour revenir.
- Les logos transparents se lisent sur un damier ; les petites images d'époque gardent leurs gros pixels.
- Chaque image n'est téléchargée qu'une fois (en petite taille, jamais l'original) ; une image retirée chez Firehouse
  disparaît aussi du PC.

## 0.63.0 — Choisis l'image de tes jeux

- Dans la barre de la ludothèque (🎨) et dans Réglages ▸ Ludothèque : **l'image des jeux** — jaquette, boîte en
  relief, cartouche, écran titre ou image du jeu. Aussi dans Taodbox. Un jeu qui n'a pas cette image montre sa jaquette.
- La place de chaque image est réservée d'emblée : plus rien ne bouge pendant le chargement. Les petites images
  d'époque gardent leurs gros pixels.
- Une image changée ou retirée chez Firehouse est relue ou effacée du cache.
- ⏳ La PREMIÈRE synchronisation après cette mise à jour relit tout le catalogue une fois (environ 3 minutes) ;
  Frogtend reste utilisable pendant ce temps.

## 0.62.0 — Les conseils de la maison suivis, DOSBox préparé d'un clic

- Quand la maison (Firehouse) change son conseil pour une console, Frogtend le propose au lancement d'un jeu : un
  nouveau réglage pour le même émulateur (un autre cœur, ses fichiers système, installés vérifiés), ou un autre
  émulateur à préparer (l'actuel reste). Une seule question par conseil ; jamais d'attente pour lancer le jeu.
- Installer un jeu DOS alors que MS-DOS se joue avec RetroArch : un bouton « 📀 Préparer DOSBox » l'installe (un
  accord, taille annoncée) au lieu de renvoyer vers les réglages.

## 0.61.1 — Prévenu avant la question du pare-feu

- Avant le premier jeu lancé avec RetroArch sur un PC, Frogtend prévient (une seule fois) que Windows va peut-être
  demander d'autoriser l'accès réseau de RetroArch : répondre « Annuler » ne gêne rien, tout marche quand même.

## 0.61.0 — Les options du jeu dans le menu en jeu

- Avec RetroArch, le menu en jeu (View+RB1) a un écran **⚙ Options du jeu** : compteur de fluidité (images par
  seconde), avance rapide, photo de l'écran, couper ou remettre le son. Le menu se ferme et le jeu reprend avec
  l'option. Si l'avance rapide est activée, le menu le rappelle.
- La fenêtre du menu est un peu plus haute : toutes les entrées tiennent sans défiler.

## 0.60.0 — Les manettes PlayStation et Switch ouvrent le menu en jeu

- Pendant une partie, une manette **PlayStation** (DualShock 4, DualSense) ou **Switch** (Pro, Joy-Con), et d'autres
  comme certaines 8BitDo, ouvrent maintenant le menu de Frogtend (Select + R1, soit Share/Create + R1 ou − + R) et le
  pilotent, comme une manette Xbox. Le bouton du BAS valide (Croix, ou B sur une manette Nintendo).
- Elles servent aussi à « manette → clavier » des jeux PC.
- Lu par SDL3, compilé dans Frogtend (aucun fichier à part). À savoir : en USB, une manette PlayStation peut changer de
  couleur de barre lumineuse, et une manette Switch éteindre ses voyants de joueur, pendant la partie.

## 0.59.0 — Le menu en jeu met en pause les consoles récentes

- **Switch (Eden) et 3DS (Azahar)** : ouvrir le menu de Frogtend met le jeu en pause (leur propre réglage, activé par
  Frogtend), le refermer le fait repartir.
- **Wii U (Cemu), Xbox 360 (Xenia), Xbox (xemu) et PS Vita (Vita3K)** n'ont aucune pause : Frogtend les **fige**
  pendant le menu (comme l'option ❄ des jeux PC) — vraie pause, la manette n'agit plus sur le jeu. Le son peut
  grésiller un instant à la reprise.
- Azahar ne bascule plus en « mode portable » sans le dire ; un « pas de pause » que tu aurais réglé dans Eden ou
  Azahar est respecté (l'émulateur est alors figé à la place).

## 0.58.0 — MAME se met en pause au menu

- Pendant un jeu d'arcade (MAME), ouvrir le menu de Frogtend (View+RB1) met le jeu **en pause** ; le refermer le fait
  repartir. Une pause que tu as faite toi-même (touche P) n'est jamais défaite.
- Si ton MAME a déjà son propre script de démarrage, Frogtend n'y touche pas (et le menu ne promet alors pas de pause).

## 0.57.1 — Pas de musique par-dessus le jeu

- Dans le menu en jeu, la musique et la vidéo du jeu ne sont proposées que si le jeu est en pause (le livret, lui,
  est toujours là). Si le jeu repart, elles s'arrêtent. Le menu dit pourquoi elles manquent.

## 0.57.0 — La musique et les vidéos du jeu

- À côté du livret, sur la fiche d'un jeu et dans le menu en jeu : **🎵 Musique** et **🎬 Vidéo**, avec leur durée et
  leur taille. Un clic les télécharge (vérifiées), puis elles se lisent dans Frogtend, aux couleurs de ton thème.
- Le lecteur se pilote à la manette : ◀ ▶ reculer ou avancer de 10 s, A lecture/pause, ▲ ▼ volume, B revenir. On
  peut avancer où on veut dans une vidéo.
- Une seule lecture à la fois ; elle s'arrête en fermant, en changeant de fiche, ou quand le menu en jeu se ferme.

## 0.56.0 — Le livret du jeu, à lire dans Frogtend

- Sur la fiche d'un jeu, et dans le menu en jeu (« 📖 Manuel et documents ») : **📖 Livret (scan)**, avec son nombre
  de pages et sa taille. Un clic le télécharge (vérifié : rien d'abîmé n'est gardé), puis il s'ouvre dans Frogtend.
- Le lecteur se pilote à la **manette** comme au clavier : ◀ ▶ pages, ▲ ▼ défiler, A agrandir (les livrets en
  doubles pages se lisent mieux agrandis), B revenir.
- Le livret est gardé avec le jeu s'il est sur le PC, sinon dans le profil de la personne seulement.

## 0.55.0 — L'arcade (MAME) depuis Firehouse

- Les **jeux d'arcade** de Firehouse (3 082 aujourd'hui) se téléchargent et se lancent : chaque jeu arrive avec ses
  fichiers à la bonne place (les disques CHD dans le dossier de leur jeu), et Frogtend lance MAME comme il le faut
  (par le nom court du jeu), avec **MAME 0.289, la même version que le romset** — préparé tout seul par
  « Prêt à jouer » (MAME est sorti de son paquet officiel sans être exécuté).
- Une version que Firehouse a incomplète (un disque CHD manque) est signalée avant l'installation.
- Un MAME déjà sur le PC dans une autre version que celle des jeux de Firehouse : c'est dit avant de jouer. Les
  dossiers de ROM déjà réglés dans MAME restent utilisés (les jeux importés du disque y retrouvent leurs disques).

## 0.54.0 — Jouer à la manette aux jeux faits pour le clavier

- Nouveau dans **⚙ Gérer le jeu** (jeux PC) : **🕹 Jouer à la manette (jeu fait pour le clavier)**. Pour un jeu qui ne
  voit pas ta manette, Frogtend appuie sur les touches pour toi pendant la partie. Trois préréglages prêts à l'emploi :
  - **Flèches + Z X C** (jeux rétro, jeux de fans comme Mega Man Rock Force) ;
  - **Touches de déplacement + Espace** (jeux PC) : marche avec un clavier français (ZQSD) comme anglais (WASD) ;
  - **Flèches + Entrée** (jeux simples, aventures) ;
  - ou **bouton par bouton**, à ta façon.
- Garde-fous : les touches ne partent que vers le jeu quand il est devant (jamais vers une autre fenêtre) ; jamais
  pendant le menu de Frogtend ; la combinaison du menu (View + RB) n'envoie rien au jeu ; tout est relâché quand le
  menu s'ouvre, quand tu quittes, et même si Frogtend plantait. Désactivé d'office.
- Dans « Gérer le jeu », « 🎮 Commandes » (qui ne sert qu'aux émulateurs) n'apparaît plus pour les jeux PC.

## 0.53.0 — Le plein écran au lancement des jeux PC

- Nouveau dans **⚙ Gérer le jeu** (jeux PC) : **🖥 Plein écran au lancement**, au choix pour chaque jeu :
  - **Frogtend appuie sur la touche plein écran du jeu** (F4, F11, Alt+Entrée…) dès que sa fenêtre est prête. Frogtend
    la cherche dans le mode d'emploi du jeu et te la propose (par exemple F4 pour Mega Man Rock Force, F11 pour
    Minecraft) ;
  - **ou il agrandit la fenêtre du jeu à tout l'écran**, sans cadre (selon le jeu, l'image peut rester petite au
    milieu : essaie alors l'autre façon).
- Désactivé d'office. Garde-fous : seulement les fenêtres du jeu lui-même ; jamais si le jeu est déjà en plein écran
  (une touche qui bascule ne le remet jamais en fenêtre) ; jamais pendant le menu en jeu ; si tu remets le jeu en
  fenêtre toi-même, Frogtend ne défait pas ton choix. Si ça n'a pas marché, Frogtend te le dit.
- Note : certains jeux retiennent la taille de leur fenêtre à la fermeture ; en mode « agrandir », ils peuvent ensuite
  s'ouvrir en grand d'eux-mêmes.

## 0.52.0 — Le micrologiciel PS3 vient de Firehouse

- **⚙ Options ▸ 🕹 Émulateurs ▸ 💿 Micrologiciel PS3** propose maintenant le micrologiciel fourni par Firehouse
  (version 4.93, environ 197 Mo) : téléchargé avec reprise, son avancement affiché, **vérifié**, puis installé par
  RPCS3 sans aucune fenêtre. S'il est déjà à jour, rien n'est téléchargé.
- **« Prêt à jouer » pour la PS3** l'installe aussi s'il manque (c'est dit dans l'accord unique).
- Garde-fous : RPCS3 doit être fermé (pas pendant une partie) ; la place sur le disque est vérifiée avant ; Frogtend
  vérifie que la bonne version est bien installée (RPCS3 seul ne le dit pas) ; tes jeux et tes parties ne sont pas
  touchés.

## 0.51.0 — Les fichiers système (BIOS) se posent tout seuls

- Quand une console est préparée, Frogtend pose maintenant **les fichiers système obligatoires que Firehouse
  fournit** (le BIOS de la PS2, ceux de la PlayStation pour RetroArch, de la Naomi…), là où l'émulateur les cherche.
  Chacun est **vérifié** (son empreinte) avant d'être posé ; un fichier déjà là n'est **jamais remplacé**. Le poids
  est annoncé dans l'accord unique.
- PCSX2 : son BIOS par défaut est réglé pour toi (seulement si tu n'en avais pas choisi un).
- Ce que Firehouse ne fournit pas encore est dit clairement ; pour la Switch, Frogtend dit que tes clés manquent
  (personne ne peut les fournir).

## 0.50.0 — Les cœurs RetroArch viennent de Firehouse, vérifiés

- Quand RetroArch a besoin d'un cœur (Snes9x pour la Super Nintendo, par exemple), Frogtend le prend maintenant chez
  **Firehouse** : la version stable assortie à RetroArch, téléchargée avec reprise si la connexion coupe, et
  **vérifiée deux fois** (le paquet, puis le cœur lui-même) avant d'être posé. Rien de vérifié à moitié n'arrive dans
  RetroArch, et un cœur déjà présent n'est jamais remplacé.
- Avant, il venait du site de libretro, en version de développement et sans vérification. Un cœur que Firehouse ne
  fournit pas est maintenant refusé avec un message clair (rien n'est pris ailleurs).

## 0.49.0 — « Prêt à jouer » suit le conseil de la maison

- Quand une console est préparée pour la première fois, Frogtend choisit l'émulateur **conseillé par Firehouse**
  (le « conseil de la maison »), avec SA façon de lancer les jeux (le bon cœur RetroArch, par exemple), et non plus
  l'avis de LaunchBox. Exemples : Super Nintendo → RetroArch avec Snes9x ; PlayStation → RetroArch avec Mednafen ;
  MS-DOS → RetroArch avec DOSBox Pure ; PS3 → RPCS3 ; Switch → Eden.
- L'accord unique dit aussi quels fichiers système il faudra, et, pour la Switch, que tes clés (prod.keys) sont à toi
  seul : personne ne peut les fournir.
- **Rien ne change pour une console déjà réglée** : tes émulateurs actuels restent tels quels.
- Installer un jeu DOS se fait toujours avec DOSBox, même si la console MS-DOS joue avec RetroArch.
- Encore à venir dans ce lot : les cœurs RetroArch et les fichiers système posés par Frogtend depuis Firehouse (le cœur
  vient encore du site officiel de libretro).

## 0.48.0 — Le menu en jeu prend le visuel du jeu en fond

- **Le fond du menu** : derrière le menu (View + RB, ou Pause), le visuel du jeu fourni par Firehouse — son image de
  fond, sinon une capture, sinon son écran titre — légèrement flouté et assombri. Le menu lui-même ne change pas :
  la même carte, au centre, pour tous les jeux. Sans visuel (jeu importé, ou que Firehouse n'a pas illustré), le
  fond du skin reste.
- Les visuels sont gardés sur le PC pour ton profil (environ 100 Ko par jeu) : hors ligne, le dernier reçu s'affiche.

## 0.47.0 — Figer un jeu PC pendant le menu (au choix, jeu par jeu)

- **Nouveau dans « ⚙ Gérer le jeu »** (jeux PC) : « ❄ Figer le jeu pendant le menu de Frogtend ». Activé, le jeu
  s'arrête comme une pause quand tu ouvres le menu, ne reçoit plus la manette, et repart là où il était quand tu
  reprends. **Désactivé d'office** : le menu s'ouvre par-dessus le jeu sans le figer, comme avant.
- Avant d'activer, Frogtend vérifie le dossier du jeu : s'il y trouve un anti-triche (Easy Anti-Cheat, BattlEye…), il
  refuse — le figer pourrait te faire déconnecter, voire signaler ton compte. Les risques (son qui grésille, jeu en
  ligne déconnecté) sont dits avant d'activer.
- Sûreté : seuls les programmes du dossier du jeu sont figés ; le jeu repart toujours quand le menu se ferme, même
  par Alt+F4, et quand Frogtend se ferme. Si Frogtend s'arrêtait brutalement, le jeu repart au démarrage suivant de
  Frogtend.

## 0.46.3 — Le menu met le jeu en pause, et c'est le seul menu

- **RPCS3** : quand le menu de Frogtend s'ouvre, le jeu se met en PAUSE et ne reçoit plus les boutons de la manette ;
  il reprend tout seul quand tu refermes le menu. Ce sont deux réglages de RPCS3 lui-même (« pause quand il n'est pas
  au premier plan », « manette ignorée en arrière-plan »), mis par Frogtend avant chaque partie ; l'original est copié
  à l'abri.
- **Un seul menu, partout** : View + RB tenus 1 seconde ouvre le menu de Frogtend dans tous les émulateurs. Les
  raccourcis manette qui ouvraient le menu propre d'un émulateur (Select + Start dans DuckStation et PCSX2, L3 + R3
  dans RetroArch) sont retirés ; ceux du clavier restent. Seule exception connue : dans RetroArch, le bouton Xbox
  (Guide) ouvre encore son propre menu (ses profils de manette officiels l'imposent).

## 0.46.2 — RPCS3 s'arrête proprement, et le menu montre clairement le bouton choisi

- **RPCS3** : la vraie cause des soucis à la fermeture était son écran d'accueil « Welcome to RPCS3 », ouvert à
  chaque lancement mais INVISIBLE derrière le jeu en plein écran : il bloquait RPCS3 (programme caché qui ne répond
  plus, puis plantage « fenêtres encore ouvertes » à l'arrêt). Frogtend le désactive maintenant avant chaque partie
  (ainsi que la question « Exit Game? ») ; seules ces lignes du réglage de RPCS3 changent, l'original est copié à
  l'abri.
- **Le menu en jeu** : tous les boutons ont le même aspect, et SEUL le bouton choisi se remplit de couleur (avant,
  « Reprendre » restait orange et le contour de sélection passait derrière les boutons voisins).

## 0.46.1 — « Quitter le jeu » ferme vraiment l'émulateur

- **Le problème** : après « ⏹ Quitter le jeu », RPCS3 fermait l'écran du jeu mais son programme restait en vie, caché
  (« ne répond pas ») ; Frogtend restait sur « partie en cours » et RPCS3 refusait de se relancer.
- **Maintenant** : si, 10 secondes après « Quitter », l’émulateur tourne encore SANS aucune fenêtre visible,
  Frogtend l'arrête. Garde-fous : seulement les programmes du dossier de l'émulateur de la partie (jamais un jeu PC, ni
  Steam, ni un autre programme), et jamais un émulateur qui a encore sa fenêtre (il enregistre peut-être ta partie).

## 0.46.0 — le menu en jeu s'ouvre et se pilote à la manette (OSD, étape 3)

- **Select + R1 tenus 1 seconde** (View + RB sur une manette Xbox) ouvrent le menu en jeu, quel que soit l'émulateur.
  La combinaison se change dans ⚙ Options ▸ Émulateurs (Select + L1, L3 + R3, Select + Start).
- **La manette navigue enfin dans le menu** : croix ou stick pour choisir, A pour valider, B pour revenir ou reprendre.
  C'est maintenant Frogtend lui-même qui lit la manette pendant la partie (la fenêtre du menu n'y arrivait pas : ton
  essai de la 0.45.0).
- Les boutons encore tenus quand le menu s'ouvre ne font rien (pas de validation par erreur) ; A et B agissent quand
  tu les relâches, pour que le bouton qui ferme le menu n'arrive pas au jeu.
- Dans « Quitter le jeu ? », c'est **Annuler** qui est sélectionné d'abord : deux appuis sur A ne ferment pas le jeu par
  erreur. Après un retour (B), la sélection revient sur le premier bouton.
- Limite connue : une manette PS4/PS5 branchée telle quelle (sans mode Xbox, Steam ou DS4Windows) n'ouvre pas encore le
  menu ; elle viendra avec le module SDL (prochaine étape).

## 0.45.0 — le menu en jeu à la manette, au clavier et à la souris (OSD, étape 2)

- Le menu en jeu (touche Pause/Attn pendant une partie) se pilote maintenant **à la manette** (croix ou stick pour
  choisir, A pour valider, B pour revenir ou reprendre le jeu), **au clavier** (flèches, Entrée, Échap) et **à la
  souris** (le survol déplace la sélection). La sélection se voit toujours.
- **En Taodbox**, le menu s'ouvre en plein écran, à la taille de la télé.
- Corrigé au passage (relecture de l'expert) : dans une question comme « Quitter le jeu ? », B ou Échap ferment la
  question SANS reprendre le jeu, et la croix reste dans la question (le même défaut existait en Taodbox) ; une
  fenêtre qui n'est pas au premier plan ignore la manette (un appui ne compte jamais dans deux fenêtres).
- Une seule façon de naviguer pour Taodbox et le menu en jeu. Prochaine étape : ouvrir le menu à la manette
  (Select + R1 tenus 1 seconde) et retirer les anciens menus des émulateurs.

## 0.44.4 — RPCS3 : la manette (et le clavier) remarchent

- **Le problème de la 0.44.3** : le nom de la manette écrit pour RPCS3 (« XInput Pad #1 ») était mal lu par RPCS3, qui
  ne voyait que « XInput Pad » (dans ce format de fichier, « #1 » après une espace est un commentaire). Ne trouvant
  rien, RPCS3 mettait le joueur 1 sur « aucune entrée » : ni manette, ni clavier. Le nom est maintenant écrit entre
  guillemets.
- Vérifié dans le code de RPCS3 : avec ce nom, il accepte la manette même éteinte au lancement et la prend dès qu'elle
  s'allume.

## 0.44.3 — RPCS3 : n'importe quelle manette, même réveillée après le lancement

- **Le problème** : au clic sur ▶ Jouer, ta manette sans fil était en veille ; Frogtend ne la voyait pas et donnait le
  CLAVIER à RPCS3. Ta manette ne pouvait donc pas marcher.
- **Maintenant** : Frogtend donne à RPCS3 la manette branchée (Xbox et compatibles, PS4, PS5) ; si aucune ne répond, la
  dernière vue sur ce PC (sinon une manette Xbox). RPCS3 la prend dès qu'elle se réveille, sans relancer le jeu. Le
  clavier seulement si tu le choisis pour un jeu (⚙ Gérer le jeu ▸ 🎮 Commandes).
- Les autres modèles (manette Switch Pro, 8BitDo hors mode Xbox…) viendront avec le module SDL (lot OSD).

## 0.44.2 — la manette dans RPCS3, et les traductions de fan

- **RPCS3 : ta manette marche enfin.** La 0.44.0 annonçait la manette réglée à chaque partie, mais ce réglage n'était
  en fait jamais appelé au lancement (mon oubli). Maintenant, à chaque partie : ta manette Xbox si elle est branchée,
  sinon le clavier. Un réglage que tu fais toi-même dans RPCS3 n'est jamais défait ; et si le réglage ne peut pas être
  écrit, le jeu se lance quand même.
- **Traductions de fan** : un fichier « [T-Fr by groupe] » compte comme une version française (juste après la
  française officielle, avant l'Europe), « [T-En by groupe] » comme anglaise ; c'est dit en clair : « FR (trad.) »,
  « Traduction française par … ». (Un jeu déjà importé avant cette version garde son ancien classement : retire-le
  et réimporte-le si besoin — aucun chez toi pour l'instant.)

## 0.44.1 — les nouvelles images de Firehouse, légères

- Firehouse sert maintenant de nombreuses images par jeu (boîtes, cartouches, logos, captures…), et la jaquette
  d'origine peut peser jusqu'à 13 Mo. Frogtend ne demande plus jamais l'original : au plus une version de
  1 000 pixels (environ 56 Ko au lieu de 605 Ko pour un jeu Super Nintendo essayé), y compris pour la copie gardée
  avec un jeu installé (hors ligne).
- Ta prochaine synchronisation relira une fois les jeux Super Nintendo (Firehouse vient de mettre à jour leurs fiches).

## 0.44.0 — Prêt à jouer

- **Une console sans émulateur se prépare toute seule, après un seul « oui »** : quand tu importes des jeux,
  télécharges un jeu de console, ou cliques ▶ Jouer, Frogtend propose l'émulateur recommandé par Firehouse et dit
  tout dans une seule fenêtre (taille, dossier, manette, première partie plus longue). Puis il installe, règle la
  manette et retient l'émulateur. Le dossier des émulateurs est proposé d'office, à côté de tes jeux.
- **RPCS3 (PS3) : la manette est réglée à chaque partie** : ta manette Xbox si elle est branchée, sinon le clavier
  (✕ = X, Start = Entrée). Un réglage que tu fais toi-même dans RPCS3 n'est jamais défait.
- **Micrologiciel PS3 installé en quelques secondes, sans aucune fenêtre ni question** ; Frogtend vérifie la version
  vraiment installée et te la dit (le bouton 💿 montre aussi la version actuelle).
- **« Sur ce PC »** (⚙ Options ▸ Émulateurs) montre l'émulateur dès qu'il vient d'être installé.

## 0.43.4 — régler un émulateur sans attendre d'avoir les jeux

- **⚙ Options ▸ Émulateurs ▸ Régler un autre système** propose maintenant TOUTES les plateformes connues : d'abord
  celles qui ont des jeux (sur ce PC, importés compris, ou dans le catalogue), avec leur nombre, puis les autres. Avant,
  seules celles du catalogue de Firehouse apparaissaient : impossible de régler RPCS3 pour tes jeux PS3 importés.

## 0.43.3 — l'import qui marche, sans rien taper

- **Le bouton « Ajouter » de l'import ne bloque plus** : il lisait en entier chaque fichier du dossier (196 Go pour
  tes jeux PS3) avant de proposer où les garder. Il ne lit plus que leur taille : moins d'une seconde.
- **Plus d'extension à taper** : choisis le dossier, Frogtend propose la plateforme d'après son nom
  (« Playstation 3 » → « Sony Playstation 3 ») et montre les types de fichiers trouvés, avec leur nombre ; ceux des
  jeux sont déjà cochés (les vidéos, images, textes et pistes .bin d'un .cue ne le sont pas). La plateforme se choisit
  dans une liste.
- **Plus de fenêtres noires** qui s'ouvrent et se ferment (en ouvrant « Importer », par exemple).

## 0.43.2 — les vrais messages d'erreur, une barre du haut qui tient dans la fenêtre

- **Les erreurs disent enfin leur motif** : depuis le début, toute erreur venue du cœur de Frogtend s'affichait
  « motif inconnu » (jeton refusé, création de compte, installation…). Elles disent maintenant ce qui se passe.
- **Plus de barres de défilement autour de la fenêtre** : la barre du haut ne dépasse plus ; s'il y a trop
  d'onglets pour la largeur, ils défilent dans la barre, et les boutons Réduire / Agrandir / Fermer restent visibles.
- **Désinstallation** : si la case « Supprimer les données de l'application » est cochée, une copie de tes données
  est d'abord mise de côté (`%APPDATA%\fr.hikari-no-sekai.frogtend.avant-desinstallation`).

## 0.43.1 — contrôle de sécurité et corrections

Une relecture complète du code (sécurité, puis les lots 0.36 à 0.43) a trouvé des défauts avant tes essais. Corrigés :

- **Sécurité**
  - Une archive .7z piégée ne peut plus écrire hors du dossier du jeu (elle est refusée entière).
  - Ta connexion RetroAchievements ne part plus dans la sauvegarde chez Firehouse ; « Oublier ce compte » et la
    suppression d'un profil la retirent aussi des émulateurs (RetroArch, PCSX2, DuckStation).
  - Une connexion faite dans PCSX2 avant Frogtend est copiée à l'abri avant d'être remplacée.
  - Une fiche de triche ne peut plus faire écrire ailleurs que dans le dossier de l'émulateur.
  - Un profil ne peut plus lire les contenus ou succès d'un jeu qu'il ne voit pas.
- **Décompresser pour jouer**
  - Plus jamais proposé pour l'arcade (MAME) ni pour une cartouche zippée en .bin.
  - La place libre s'affiche bien avant de décompresser ; les fichiers vides d'un .7z sont recréés ; les autres
    disques d'un jeu multi-disques sont gardés.
- **Import**
  - Ajouter une autre région à un jeu importé seul ne fait plus disparaître sa version d'origine.
  - Une ROM différente de même taille n'est plus prise pour la même ; une copie interrompue ne laisse plus de faux
    « déjà là ».
  - La copie d'un jeu multi-disques (.m3u) emporte bien toutes les pistes.
  - Les feuilles .cue en ANSI (accents) ou avec marque UTF-8 sont lues.
- **Stabilité** : un fichier .cso ou .nsp abîmé, ou une image disque bizarre, ne peut plus fermer Frogtend ni le
  faire chercher des heures ; un jeu DS zippé est dit « pas vérifiable » au lieu de « pas compatible ».
- **DLC** : les dossiers ajoutés à Eden sont écrits avec des « / » (format des réglages Qt) ; les licences PS3 vont
  dans le même compte RPCS3 que celui du jeu, et regarder la liste ne crée plus de compte.
- **Confort** : régler le dossier des abris et le démarrage de Frogtend ne figent plus la fenêtre pendant les copies.

## 0.43.0 — décompresser pour jouer, et une vraie page d'aide

- Un jeu à disque rangé dans un **.zip** ou un **.7z** (tes jeux PS3, par exemple) : le panneau du jeu propose
  **🗜 Décompresser pour jouer**. Taille, dossier et durée annoncés ; rien ne se fait sans ton oui ; l'archive est
  gardée ; ▶ Jouer lance ensuite le jeu décompressé.
- **❓ Aide** explique maintenant tout Frogtend : versions d'un jeu, succès, mises à jour et DLC, jeux offerts, le
  menu en jeu, Taodbox, et où Frogtend range les choses.

## 0.42.0 — Wii U : les mises à jour et DLC d'un .wua

- Le panneau d'un jeu Wii U montre les **mises à jour et DLC** contenus dans son fichier .wua (Cemu les charge tout
  seul : rien à installer). Chez toi : 35 jeux avec mise à jour, 12 avec DLC.

## 0.41.0 — mises à jour et DLC Switch dans Eden

- Frogtend trouve les **mises à jour et DLC Switch** (.nsp) et les rattache à leur jeu.
- Dans le panneau du jeu, **📦 Contenus additionnels** ▸ **Rendre disponible** : Eden lit directement le dossier
  (rien n'est copié), seulement si tu dis oui.
- À l'import, une mise à jour ou un DLC n'est plus pris pour un jeu.

## 0.40.0 — les DLC et contenus additionnels (PS3)

- Frogtend **trouve** les DLC, avatars et thèmes PS3 (.pkg et licences .rap, même zippés) et les **rattache** à leur
  jeu.
- Dans le panneau du jeu, **📦 Contenus additionnels** : ce qui est disponible et ce qui est installé pour toi ; tu
  coches, Frogtend annonce la taille, et **installe seulement si tu dis oui** (par RPCS3, licence dans TON compte).
- À l'import, un zip de DLC n'est plus pris pour un jeu : il est annoncé comme contenu additionnel.

## 0.39.0 — succès : PS3, Jaguar CD et PSP compressé

- RetroAchievements sait maintenant vérifier les jeux **PS3** (.iso, .chd, ou jeu en dossier), **Jaguar CD** et les
  **PSP compressés (.cso)**.
- Un jeu zippé trop gros pour être lu tel quel (tes .iso PS3) : Frogtend te dit de le décompresser d'abord.
- Avec ça, toutes les consoles de RetroAchievements que tu peux avoir sont couvertes.

## 0.38.0 — succès : PS2, PSP, DS, PC Engine CD, PC-FX, Neo Geo CD

- RetroAchievements sait maintenant vérifier les jeux **PlayStation 2**, **PSP**, **Nintendo DS**, **PC Engine CD**,
  **PC-FX** et **Neo Geo CD**.
- Les images de CD à plusieurs pistes (.cue) sont lues piste par piste.
- Pas de jeux de ces consoles sur ton disque : vérifié par les tests seulement, à confirmer avec de vrais jeux.

## 0.37.0 — succès : 3DO, PC Engine, GameCube et Wii

- RetroAchievements reconnaît maintenant tes jeux **3DO**, **PC Engine** (même en .7z), **GameCube** et **Wii** (même
  en .rvz). Chez toi : 3DO 200/200, PC Engine 455/455, GameCube 81/81, Wii 99/99.
- Une version vérifiée l'est une fois pour toutes : Frogtend s'en souvient même après un redémarrage (un jeu Wii
  demande ~30 s la première fois).
- La liste des tests (docs/A-TESTER.md) commence par un parcours conseillé.

## 0.36.0 — GOG, Prime Gaming et les succès par GOG Galaxy

- **🛒 Boutiques ▸ 🎁 Jeux offerts** : **GOG** (le jeu offert du moment) et **Prime Gaming** (les jeux offerts aux
  membres Prime) se récupèrent tout seuls, sur leurs pages officielles, avec ta connexion à toi. Ce qui demande un code
  ou un compte à relier s'ouvre pour que tu finisses.
- Cases « les récupérer tout seul » : GOG une fois par jour, Prime une fois par semaine.
- Les jeux GOG, Xbox et EA importés par GOG Galaxy montrent leurs **succès** (Galaxy ne connaît pas ceux d'Epic).

## 0.35.0 — les .chd et la Dreamcast

- Frogtend lit les images **.chd** : tes **135 jeux Dreamcast** sont reconnus par RetroAchievements (chez toi : 135
  sur 135), et les CD Sega CD, Saturn et PlayStation en .chd aussi.
- Une empreinte calculée n'est pas recalculée tant que le fichier ne change pas.

## 0.34.0 — les succès des jeux sur CD

- RetroAchievements reconnaît maintenant tes jeux **Sega CD, Saturn et PlayStation** (images .cue/.bin, .ccd/.img,
  .iso, listes .m3u) : Frogtend lit le disque comme RetroAchievements le fait.
- Chez toi : les 56 jeux Sega CD sont lus.
- Pas encore : les .chd (tes jeux Dreamcast) ; Frogtend le dit au lieu de prétendre que ta version n'est pas reconnue.

## 0.33.0 — gagner les succès en jouant

- ⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements ▸ **🎮 Connecter mes émulateurs** : ton mot de passe une seule fois ;
  Frogtend garde le jeton de connexion dans le coffre de Windows et oublie le mot de passe.
- À chaque partie, **RetroArch et PCSX2 jouent avec le compte du profil qui joue**. DuckStation demande la connexion
  une fois ; Frogtend la garde ensuite pour ton profil.
- Un profil sans compte a les succès coupés : personne ne joue avec le compte d'un autre.

## 0.32.0 — les succès

- **⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements** : ton compte et ta clé (vérifiés, puis rangés dans le coffre de
  Windows ; chaque profil a le sien).
- Dans le panneau d'un jeu émulé : **ta version est-elle compatible RetroAchievements ?** Sinon, Frogtend te dit
  quelle version l'est — une de tes autres versions, ou celle qui manque (à demander à Firehouse). Et tes succès
  obtenus.
- Les jeux Steam montrent leurs **succès Steam** (obtenus / total).
- Pas encore : les jeux sur CD (PlayStation…), et gagner les succès en jouant (le compte à régler dans RetroArch).

## 0.31.0 — une fiche par jeu, toutes ses versions

- À l'import, les ROM d'un même jeu (France, Europe, USA, Japon, révisions…) sont réunies sous **une seule fiche**.
- Ses versions sont rangées dans ton ordre : **français, européen, américain/anglais, puis les autres** ; à région
  égale, la meilleure copie d'abord ([!]). Les disques d'un même jeu restent ensemble.
- **▶ Jouer** lance la version préférée ; **▶ Jouer avec…** en propose une autre pour la partie ; ⚙ Gérer le jeu ▸
  **📀 Version** change celle d'habitude.
- Une nouvelle région importée plus tard rejoint la fiche existante. Chez toi : 1 086 ROM NES → 828 fiches.

## 0.30.0 — pas de pieuvre : rien d'éparpillé sur le disque

- Ce que Frogtend ajoute à un jeu (jaquette, fiche, documents, copie avant un mod) va **dans le dossier du jeu**, sous
  « Frogtend ». Les jeux déjà sur le PC sont rangés tout seuls au démarrage (copie vérifiée).
- ⚙ Options ▸ Emplacements ▸ **Les autres dossiers de Frogtend** : émulateurs, **outils** (Cheat Engine…) et **abris
  de parties**. Sans dossier des abris, Frogtend refuse de retirer un jeu qui a des parties : elles ne se perdent pas.
- 📥 Importer : **laisser** les jeux où ils sont (le dossier devient une source du système) ou **les copier** dans
  l'emplacement du système (pistes de CD et CHD compris ; les originaux restent).

## 0.29.0 — installer un jeu DOS

- **📥 Importer ▸ Installer un jeu DOS** : depuis le dossier d'un CD, une image (.iso, .cue) ou une disquette (.img).
  DOSBox s'ouvre avec le disque en D: et le dossier du jeu en C: ; tu installes, tu tapes EXIT, et Frogtend te propose
  le programme qui lance le jeu.
- Le jeu se relance ensuite directement, avec ses chemins d'installation.
- Le menu « Importer » contient maintenant toutes les entrées de LaunchBox.

## 0.28.0 — MAME Arcade Full Set

- **📥 Importer ▸ MAME Arcade Full Set** : Frogtend trie ton dossier MAME avec la liste MAME de ton LaunchBox
  (choisie une fois) et garde les vrais jeux d'arcade jouables, comme LaunchBox : sans clones, BIOS, machines à sous,
  mahjong, machines mécaniques, jeux qui ne marchent pas… Chaque catégorie se coche si tu la veux quand même.
- L'année, l'éditeur et le genre de chaque jeu viennent avec.
- Chez toi : 14 191 zips → 4 526 jeux, en 3 secondes.

## 0.27.0 — importer les jeux déjà sur ton disque

- **📥 Importer ▸ Fichiers ROM** : choisis un dossier et une plateforme ; Frogtend propose les extensions de ses
  émulateurs, liste les jeux trouvés (un jeu par disque, pas par piste), tu coches, il les ajoute.
- **Jeux MS-DOS** (un sous-dossier par jeu, avec le programme qui le lance), **Jeux Windows** (le .exe) et
  **Ajouter un jeu manuellement**.
- Rien n'est copié, déplacé ni renommé. Retirer un jeu importé l'enlève de Frogtend, **jamais de ton disque**.
- Filtre « Boutique ▸ Importés de mon disque » dans la ludothèque.
- Encore à venir : MAME Arcade Full Set, Installer un jeu DOS, et les jaquettes des jeux importés.

## 0.26.0 — les jeux PS Plus du mois, sans les oublier

- **🛒 Boutiques ▸ 🎁 Jeux offerts ▸ 🎮 PlayStation Plus** : connecte-toi une fois au PlayStation Store (chaque
  profil a sa connexion ; Frogtend ne voit jamais ton mot de passe), puis « Ajouter les jeux du mois ».
- Frogtend parcourt les jeux PS Plus sans fenêtre et ne clique que sur « Ajouter à la bibliothèque » : il ne peut rien
  acheter. Les jeux vont dans ta bibliothèque PlayStation, pas dans la ludothèque de Frogtend.
- Case **« J'ai PS Plus »** (désactivée par défaut) : une fois par semaine, à l'ouverture de ton profil.
- Première version : à régler avec toi au premier essai.

## 0.25.0 — le menu « Importer », comme LaunchBox

- **📥 Importer ▾** dans la barre du haut : la même liste que LaunchBox (Fichiers ROM, MS-DOS, MAME, Amazon, EA,
  Epic, GOG, Steam, Ubisoft, Windows, Xbox, ajout manuel, installation DOS).
- Chaque boutique a sa fenêtre : Steam par ton compte (ou GOG Galaxy) ; Amazon, EA, Epic, GOG, Ubisoft et Xbox par
  **GOG Galaxy**, qui regroupe les comptes que tu y as reliés. Frogtend dit combien de jeux il a trouvés pour chacune.
- **❓ Aide** et **⚙ Options ▸ Comptes ▸ GOG Galaxy** expliquent comment relier tes comptes dans Galaxy.
- Les imports de jeux locaux (ROM, MS-DOS, MAME, Windows…) arrivent au prochain lot : ils sont déjà dans le menu,
  marqués « prochain lot ».

## 0.24.0 — les jeux offerts d'Epic, obtenus tout seuls

- **🛒 Boutiques ▸ 🎁 Jeux offerts** : les jeux gratuits d'Epic de la semaine, avec leur date de fin.
- **🎁 Obtenir** : Frogtend ouvre la page officielle d'Epic sans la montrer et clique pour toi (« Get », puis la
  commande à 0 €). Si Epic demande une connexion ou une vérification, sa page s'affiche et tu finis toi-même.
- **🔑 Se connecter à Epic** une fois : chaque profil a sa propre connexion ; Frogtend ne voit jamais ton mot de passe.
- Case **« Les obtenir tout seul »** : une fois par jour, à l'ouverture de ton profil.

## 0.23.0 — tes jeux de boutiques dans la ludothèque

- Les jeux de tes boutiques (Steam, et par GOG Galaxy : GOG, Epic, Xbox, Ubisoft, EA), **installés ou non**, sont
  maintenant **dans « Ma ludothèque », avec les autres**, sous **Windows**.
- Deux nouveaux filtres : **Boutique** et **Installés / Pas installés**.
- Un jeu de boutique se lance (▶ Jouer) ou s'installe (⬇ Installer) par Steam ou GOG Galaxy, depuis le panneau de
  droite ou d'un double-clic.
- Le Catalogue Firehouse reste celui de Firehouse : les jeux de tes boutiques n'y apparaissent pas.

## 0.22.0 — GOG Galaxy : GOG, Epic, Xbox, Ubisoft et EA

- **🛒 Boutiques ▸ GOG Galaxy** : Frogtend lit (sans rien y changer) la bibliothèque de GOG Galaxy, qui regroupe tes
  jeux GOG et ceux des boutiques que tu y as reliées : **Epic, Xbox, Ubisoft, EA**… Sur ton PC : 324 jeux, avec leurs
  jaquettes. Aucune connexion à donner : Galaxy est déjà connecté.
- Filtre par boutique, recherche, « installés sur ce PC » ; un clic ouvre le jeu dans GOG Galaxy pour y jouer ou
  l'installer.
- **Taodbox** montre aussi tes jeux installés via GOG Galaxy.

## 0.21.0 — tes jeux Steam en jaquettes, et dans Taodbox

- **🛒 Boutiques** montre tes jeux Steam en **grandes jaquettes** (les images officielles de Steam, gardées sur ce PC).
  Un clic : ▶ Jouer s'il est installé, sinon ⬇ Installer (par Steam).
- **Taodbox** : tes jeux Steam installés apparaissent dans une section « Steam », jouables à la manette.

## 0.20.0 — tes jeux Steam (lot 9, début)

- **⚙ Options ▸ Comptes ▸ Steam** : l'URL de ton profil Steam et ta propre clé d'API Steam (comme dans LaunchBox).
  Frogtend vérifie le compte auprès de Steam avant de l'enregistrer ; la clé va dans le coffre de Windows et ne
  s'affiche plus jamais. Chaque profil a son compte.
- **🛒 Boutiques** (barre du haut) : importe la liste de tes jeux Steam (si ton compte n'est pas encore réglé,
  Frogtend te le demande d'abord), cherche, filtre les jeux installés sur ce PC, **▶ Jouer** ou **⬇ Installer** :
  Steam fait le reste.
- Ces jeux restent dans ton Frogtend, jamais dans Firehouse.

## 0.19.1 — Cheat Engine s'installe depuis Firehouse

- **Cheat Engine 7.7** (la version propre préparée par Seb, avec ses extensions) est maintenant servi par Firehouse :
  **⬇ Installer Cheat Engine** le télécharge depuis Firehouse (avec reprise si la connexion coupe), vérifie qu'il
  est intact, puis l'installe.

## 0.19.0 — Cheat Engine se branche tout seul sur le jeu

- Pendant une partie, **🧰 Cheat Engine** dans le menu en jeu (touche Pause/Attn), ou **🧰 Brancher Cheat Engine sur
  le jeu** dans 🎯 Triches et mods : Cheat Engine s'ouvre déjà branché sur le jeu, sans chercher le jeu dans une
  liste. Pratique pour tous, enfants compris.
- Firehouse ajoutera à Cheat Engine des extensions choisies (mémoire des émulateurs, jeux MS-DOS, texte plus grand).

## 0.18.0 — Cheat Engine, chacun ses réglages

- **🧰 Cheat Engine** (🎯 Triches et mods, sur la fiche d'un jeu) : Frogtend l'installe depuis Firehouse (la version
  propre préparée par Seb, sans logiciels en plus) et le lance.
- **Chacun ses réglages** : Cheat Engine range les siens dans le registre de Windows. Frogtend remet ceux de TON profil
  avant de le lancer et les range dans ton profil quand il se ferme : le registre reste propre, et rien n'est jamais
  retiré sans copie (la clé d'avant Frogtend est gardée à part).

## 0.17.1 — avec les vraies données de Firehouse

- Les **triches, mods** et **émulateurs décrits par Firehouse** fonctionnent avec ses routes, en service depuis
  Firehouse 2.26.0 : 36 000 codes (RetroArch, DuckStation, PPSSPP, PCSX2, Dolphin), 23 émulateurs, dont pour la
  Switch **Eden**, **Citron Neo** et **Ryujinx (Ryubing)**.
- Le programme d'un émulateur est trouvé même dans un sous-dossier de son paquet (Cemu).
- RetroArch : les codes vont dans le dossier du cœur choisi pour le jeu.
- Quand une source ne répond pas (Ryubing aujourd'hui), Frogtend propose d'ouvrir la page officielle pour l'installer
  soi-même.
- Si des codes ont été trouvés par le titre (autre région possible), Frogtend le dit et garde le nom de la base.

## 0.17.0 — triches et mods, émulateurs décrits par Firehouse (lot 8, 1re partie)

- **🎯 Triches et mods**, sur la fiche d'un jeu : les codes de triche de l'émulateur du jeu, les tables Cheat Engine
  et les mods connus, **fournis par Firehouse** jeu par jeu (ils arriveront quand Firehouse les servira). Un code
  s'ajoute dans le dossier de TON profil, sur ta demande.
- Avant d'aller chercher un mod, Frogtend **propose de copier le jeu** (taille annoncée) ; si tu refuses, il te
  prévient.
- Frogtend peut installer **n'importe quel émulateur que Firehouse décrit**, forks compris (Switch : Ryubing,
  Citron…), depuis sa source officielle, vérifié avant installation.

## 0.16.0 — Taodbox, le mode canapé (lot 5)

- **🛋 Taodbox** (barre du haut) : plein écran, tout en grand pour être lu de loin, tes jeux en grandes jaquettes
  (les derniers joués d'abord), filtre par console.
- **Tout se fait à la manette** : la croix ou le stick pour choisir, A pour valider, B pour revenir. Ça marche aussi
  pour choisir son profil (pavé du PIN à l'écran) et pour toutes les fenêtres de confirmation. Les flèches du
  clavier font pareil.
- A sur un jeu le lance (et l'installe d'abord s'il le faut) ; à la fin de la partie, Taodbox revient tout seul.
- Pour Sunshine/Apollo : `Frogtend.exe --taodbox` ouvre directement Taodbox, et « ⏻ Quitter » ferme tout.

## 0.15.0 — la Switch (Eden)

- **Nintendo Switch** : Frogtend sait installer **Eden** (depuis son site officiel, en mode portable) et lancer les
  jeux en plein écran. Firehouse ne recommandant aucun émulateur Switch, Frogtend propose Eden.
- **Chacun ses parties** : Frogtend démarre Eden avec l'utilisateur Switch qui porte le nom de ton profil. Crée-le
  une fois dans Eden (même nom que ton profil Frogtend).
- Frogtend ne fournit jamais les clés ni le micrologiciel de la console : ils viennent de ta Switch.

## 0.14.0 — l'assistant jeux (lot 7)

- **💬 Demander à l'assistant**, sur la fiche d'un jeu, ou **Assistant** dans la barre du haut : pose une question
  (lancement, réglages, astuces, solution…), l'assistant de Firehouse répond en quelques secondes, sources à l'appui.
- Quand il **propose une action** (lancer le jeu, l'installer, ouvrir une page…), Frogtend te la montre avec son
  risque et ne la fait qu'après ton **oui**. Ce qu'il ne sait pas encore faire sans risque (régler un émulateur,
  triches, mods) est montré mais refusé, avec la raison.
- La conversation reste en mémoire le temps de la session, n'est jamais écrite sur le disque, et s'efface quand on
  change de profil.

## 0.13.0 — les consoles récentes (lot 4d)

- Frogtend sait maintenant **installer et lancer** (sur ton accord, depuis leur source officielle, en mode portable) :
  **Xenia Canary** (Xbox 360), **xemu** (Xbox), **RPCS3** (PS3), **Cemu** (Wii U), **Azahar** (3DS), **Vita3K**
  (PS Vita). Comme pour les autres, il propose celui que Firehouse recommande, au premier jeu de la console.
- **Chacun ses parties** sur Xbox 360, Xbox (un disque dur virtuel par profil), PS3 (un compte RPCS3 par profil) et
  3DS. Sur Wii U et PS Vita, les parties sont encore communes à tous les profils du PC.
- **💿 Micrologiciel PS3…** (⚙ Options ▸ Émulateurs, sur RPCS3) : montre le fichier PS3UPDAT.PUP téléchargé sur le
  site de PlayStation, RPCS3 l'installe. Frogtend ne télécharge jamais les fichiers de console (BIOS, clés,
  micrologiciels).
- La Switch arrive plus tard (choix de l'émulateur à finir).

## 0.12.0 — demander un jeu (lot 6)

- **Demander un jeu**, dans la barre du haut : cherche un jeu dans toute la base LaunchBox de Firehouse (titre,
  console, année, studio). S'il n'est pas encore dans le Catalogue Firehouse, **📨 Demander** l'envoie à Firehouse,
  qui le fait valider, le cherche et le télécharge ; il apparaîtra ensuite dans le catalogue.
- Un jeu déjà dans le catalogue, ou déjà demandé, est signalé et ne se redemande pas.

## 0.11.0 — le menu en jeu, au clavier

- **Pendant une partie, la touche Pause/Attn ouvre le menu de Frogtend par-dessus le jeu** (réglable dans ⚙ Options
  ▸ Émulateurs : Arrêt défil, ou Ctrl+Maj+M). Le jeu se met en pause pendant que le menu est ouvert (émulateurs), et
  le menu propose, selon ce que l'émulateur sait faire :
  - ▶ **Reprendre** (ou Échap) ;
  - 💾 **Sauvegarde rapide** et 📂 **Charger la sauvegarde rapide** ;
  - 💿 **Disque suivant** (jeux sur plusieurs CD) ;
  - 📖 **Manuel et documents** du jeu (lus sans quitter le jeu pour les textes) ;
  - 🔄 **Recommencer** et ⏹ **Quitter le jeu** (toujours après une confirmation).
- Les flèches ↑ ↓ et Entrée suffisent : pas besoin de souris. La touche n'est prise qu'**pendant une partie** : le
  reste du temps, elle reste aux autres programmes.
- Pour un jeu PC, le menu propose Reprendre, les documents et Quitter (le jeu, lui, continue : il n'existe pas de
  pause sûre pour tous les jeux PC).
- La manette (Select + Start tenus) viendra après l'essai de la sonde.

## 0.10.0 — plusieurs émulateurs par console, au choix

- **Autant d'émulateurs que tu veux par console** (par exemple plusieurs cœurs RetroArch pour la Super Nintendo) :
  **⚙ Options ▸ Émulateurs** les liste par console, ⭐ celui par défaut (un clic sur l'étoile pour changer),
  ➕ pour en ajouter, ✕ pour en retirer (rien n'est désinstallé).
- **Un émulateur propre à un jeu** : **⚙ Gérer le jeu ▸ 🕹 Émulateur** (« Comme la console », ou un autre).
- **▶ Jouer avec…** à côté de ▶ Jouer (quand la console en a plusieurs) : un autre émulateur pour cette partie
  seulement.
- Tes réglages d'avant sont repris tels quels (un émulateur par console devient une liste d'un seul).
- **Préparation du menu en jeu** (à venir) : les émulateurs lancés par Frogtend se mettent maintenant **en pause
  quand tu passes à une autre fenêtre** (Alt+Tab), et Dolphin se met en plein écran sans bordure. Frogtend leur
  règle aussi des touches F13 à F16, que ton clavier n'a pas, pour les piloter bientôt depuis son menu. Tes propres
  raccourcis sont gardés.

## 0.9.1 — les parties à l'abri partent aussi dans la sauvegarde

- Correction importante : les parties **mises à l'abri** (avant de retirer ou réinstaller un jeu) n'entraient pas dans
  la sauvegarde du profil. Un jeu retiré du PC, ou téléchargé mais pas encore réinstallé (comme Dune), pouvait donc
  perdre ses parties après un reformatage. Maintenant, la copie la plus récente de chaque jeu part avec la
  sauvegarde, et elle est reposée quand le jeu est réinstallé.

## 0.9.0 — tes réglages de manette, jeu par jeu (lot 4c)

- **🎮 Commandes, jeu par jeu** (⚙ Gérer le jeu ▸ 🎮 Commandes) : **Automatique**, **Clavier et souris** (Frogtend ne
  règle alors aucune manette pour ce jeu), ou un **réglage de manette de référence** (par exemple « Wiimote
  horizontale » pour un jeu Wii qui se joue la Wiimote couchée).
- **📌 Réglages de référence** (Options ▸ Émulateurs, pour Dolphin, DuckStation et PCSX2) : règle une manette dans
  l'émulateur, enregistre-la comme profil avec son bouton « Enregistrer », puis fais-en une référence. Elle est
  proposée pour chaque jeu, et on la retrouve dans les profils de l'émulateur de chacun. Garde le nom d'une
  référence existante pour la remplacer.
- **Wii** : deux réglages de départ sur manette Xbox, **« Wiimote + Nunchuk »** (utilisé d'office : stick gauche =
  Nunchuk, stick droit = pointeur, RB = secouer) et **« Wiimote horizontale »** (croix ou stick gauche, A = 2,
  X = 1, gâchettes = pencher). Ce sont des départs : tu les remplaceras par les tiens. Une Wiimote que tu as retouchée
  à la main dans Dolphin n'est jamais défaite.
- **DS** (par RetroArch et son cœur melonDS DS) : l'écran tactile suit la souris au bureau, ou un stick à la
  manette, tout seul.
- Messages plus clairs quand Firehouse est plein (sauvegarde), en maintenance, ou quand le jeton est refusé (il se
  crée maintenant dans 👤 Mon compte ▸ 🔌 Mes jetons).

## 0.8.0 — la manette marche d'emblée (fin du lot 4)

- **Branche ta manette, joue** : au premier lancement d'un jeu, Frogtend règle la manette du joueur 1 dans
  l'émulateur si elle ne l'est pas encore. DuckStation et PCSX2 : manettes Xbox, PlayStation, Switch Pro, 8BitDo et
  génériques ; **Select + Start** ouvre leur menu de pause. Dolphin : manette GameCube sur une manette Xbox.
  RetroArch : ses profils de manette officiels (ajoutés s'ils manquent) ; **L3 + R3** ouvre son menu. PPSSPP et
  DOSBox Staging reconnaissent déjà les manettes tout seuls.
- **Rien n'est défait** : une manette que tu as réglée toi-même dans un émulateur n'est jamais touchée, et les
  touches du clavier sont gardées. **Options ▸ Émulateurs ▸ 🎮 Manette par défaut** remet le réglage de Frogtend, sur
  ton accord ; la configuration d'avant est copiée à part.
- Correction : « Chercher des mises à jour » des émulateurs ne voyait jamais de nouvelle version.
- **Sauvegarde et restauration du profil** (Options ▸ Sauvegarde) : prêtes, elles fonctionneront dès que Firehouse
  ouvrira ses routes de sauvegarde. D'ici là, la sauvegarde automatique se tait et le bouton explique que Firehouse
  ne la propose pas encore.

## 0.7.1 — une seule barre, des Options rangées

- **Une seule barre fine en haut**, comme LaunchBox : Frogtend dessine sa propre barre de titre (logo, menus en
  petites capitales, compte des jeux, profil, Options) avec les boutons réduire / agrandir / fermer. On la saisit
  pour déplacer la fenêtre ; un double-clic l'agrandit. Plus de double barre.
- **⚙ Options** remplace « Réglages » et « À propos » : une arborescence à gauche (Général ▸ Apparence, Mon profil ;
  Ludothèque ▸ Affichage ; Jeux ▸ Emplacements, Émulateurs ; Connexion ▸ Firehouse ; Frogtend ▸ À propos et mises
  à jour), une seule rubrique à droite. Prêt pour tout ce qui va s'ajouter.

## 0.7.0 — chacun ses parties, rien qui déborde (lot 4, suite)

- **Chaque profil a ses propres parties** dans les émulateurs : parties, états, codes de triche et cartes mémoire
  sont rangés dans `<émulateur>\Profils\<ton profil>\`, à côté de l'émulateur. Personne n'écrase la partie d'un
  autre (RetroArch, DuckStation, PCSX2, Dolphin, PPSSPP). Pour PPSSPP, un dossier `memstick` déjà rempli est mis
  de côté sous `memstick (avant Frogtend)` : rien n'est effacé.
- **Les dossiers de jeux des émulateurs** pointent vers tes emplacements Frogtend.
- **Pas d'« effet pieuvre »** : DOSBox Staging s'installe maintenant vraiment en mode portable, PPSSPP ne part plus
  dans Documents. **Réglages ▸ Émulateurs** signale les dossiers qu'un émulateur aurait laissés dans ton dossier
  utilisateur Windows (sans les toucher).
- Toute configuration d'émulateur modifiée par Frogtend est d'abord copiée dans `.frogtend-sauvegardes`.
- Les jeux PC et DOS natifs (comme Dune) gardent leurs parties dans leur propre dossier, commun au PC : la
  sauvegarde du profil (lot 3 bis) les couvrira.

## 0.6.0 — les émulateurs (lot 4, 1re partie)

- **Frogtend installe les émulateurs pour toi**, sur accord : au premier lancement d'un jeu qui en a besoin, il
  propose l'émulateur recommandé par Firehouse, annonce sa taille et sa source officielle, puis l'installe dans ton
  dossier « Émulateurs » (choisi la première fois). Émulateurs connus : **RetroArch**, **DOSBox Staging**,
  **DuckStation**, **PCSX2**, **Dolphin**, **PPSSPP**. Chacun est installé en **mode portable** : sa configuration
  reste dans son dossier.
- **Déjà installé à la main ?** Frogtend le retrouve dans ses dossiers habituels (sans fouiller tout le disque) et
  s'en sert.
- **RetroArch** : le cœur qui manque pour une console s'installe sur accord ; un **BIOS** manquant est signalé avec
  le dossier où le mettre (Frogtend ne télécharge pas les BIOS).
- **Réglages ▸ Émulateurs** : le dossier des émulateurs, ceux installés et leur version, **« Chercher des mises à
  jour »** puis « ⬆ » pour mettre à jour. Une mise à jour garde ta configuration ; un fichier de réglages remplacé
  est d'abord copié à part.
- Lignes de commande (plein écran, fermeture avec le jeu) relevées dans les sources officielles de chaque émulateur.
- Pas encore : les profils de manette (2e partie du lot 4).

## 0.5.1 — plus facile à trouver

- **« ⚙ Gérer le jeu »**, bien visible sous « ▶ Jouer » (et sur la fiche du jeu) : installer, changer ce qui lance
  le jeu, mettre tes parties à l'abri, **retirer du PC (désinstaller)**. Ces actions étaient cachées dans une ligne
  repliée « Autres actions ».
- **Fiche d'un jeu de ta ludothèque** : « 📦 Installer » ou « ▶ Jouer » directement en haut.
- **Emplacement propre à un système** (ex. `E:JeuxMS-DOS`) : les jeux y vont directement, sans sous-dossier
  « MS-DOS » en double.
- Au lancement d'un jeu sur Venkman : « 🎮 Session de jeu annoncée à Firehouse ».

## 0.5.0 — installer et jouer (lot 3)

- **📦 Installer** un jeu téléchargé, selon sa nature :
  - installeur Inno Setup ou NSIS (comme les jeux « prêts à jouer » d'Abandonware France) : **installation
    automatique** dans le dossier du jeu, ou guidée si tu préfères ;
  - archive zip ou 7z : décompressée ;
  - ROM ou image disque : rien à installer, le fichier n'est jamais renommé ;
  - repack ou installeur d'origine : l'installeur s'ouvre, Frogtend te dit quel dossier choisir.
  Les notes de LA version sont montrées avant, et Frogtend prévient si Windows va demander son accord.
- **🎯 Ce qui lance le jeu** : Frogtend propose ce qu'il a trouvé (le plus probable en premier), tu confirmes une fois.
- **▶ Jouer** : en natif, ou par l'émulateur du système. Le premier lancement d'une ROM propose l'émulateur
  recommandé par Firehouse (RetroArch et sa ligne de commande), il suffit de montrer où il est installé. Le temps de
  jeu est compté.
- **Firehouse est prévenu** du début et de la fin de chaque partie (et toutes les 10 minutes pendant) : sur Venkman,
  il libère la carte graphique pendant que tu joues.
- **💾 Tes parties sont protégées** : à l'installation, Frogtend relève les fichiers du jeu ; avant de retirer un jeu
  (ou à la demande), tout ce qui a changé depuis — tes parties — est copié à l'abri. Les abris ne s'effacent jamais.
- **🗑 Retirer du PC** : parties à l'abri d'abord (sinon rien n'est retiré), puis le désinstalleur du jeu, puis
  seulement ce que Frogtend a mis sur le disque.
- **Réglages ▸ Émulateurs** : l'émulateur de chaque système.

## 0.4.0 — ta ludothèque, sur ton PC

- **« 🎮 Ma ludothèque » ne montre que les jeux de ce PC.** Les autres se parcourent dans le **« 🛒 Catalogue
  Firehouse »**, d'où l'on choisit ce qu'on met dans sa ludothèque.
- **Mettre un jeu dans sa ludothèque** : choisis la version, l'emplacement (seuls ceux qui ont la place sont
  proposés), lis le récapitulatif (taille, place restante, durée estimée) et accepte : le téléchargement commence.
  Il reprend où il en était s'il est coupé, et chaque fichier est vérifié à l'octet près.
- **Page « ⬇ Téléchargements »** : progression, débit, temps restant, pause, reprise, annulation (qui n'efface que
  les fichiers du jeu).
- **Sans Internet**, ta ludothèque reste utilisable : la fiche, la jaquette et les documents (solution, astuces,
  manuel…) de chaque jeu sont gardés sur le PC. Sans connexion, on perd seulement l'ajout de nouveaux jeux.
- **Réglages ▸ Emplacements des jeux** : un ou plusieurs dossiers par défaut, et des dossiers propres à un système
  (SNES, MS-DOS…), dans l'ordre de préférence. **À régler avant le premier ajout.**
- Chaque profil ne voit que les jeux du PC que Firehouse lui montre.
- Jaquettes plus fiables (un échec est retenté ; plus d'icône d'image cassée) ; journal des échecs pour comprendre
  un problème.
- Pas encore : installer et lancer un jeu (lot 3).

## 0.3.0 — plus léger, plus rapide, à jour avec Firehouse

- **Jaquettes allégées** : Frogtend demande des miniatures à la taille affichée (par exemple 200 pixels de large au
  lieu de l'image complète de 3 Mo), et ne retélécharge une jaquette que si elle a changé dans Firehouse.
- **Synchronisation rapide** : après la première, seuls les jeux modifiés sont relus ; un jeu qui n'est plus
  visible pour ton profil disparaît de ta ludothèque.
- **Le développeur sous chaque jaquette** (réglable : éditeur, année, plateforme ou rien), et dans les détails.
- **Tes skins dès l'accueil** : l'écran « Qui joue ? » prend les vrais skins de Firehouse, avec le **fond vidéo**
  du skin Firehouse (désactivable dans « Réglages »).
- **Enregistrer ton skin** dans ton compte Firehouse, depuis « Réglages » : il te suit aussi dans le cockpit.
- **Le jeton est vérifié** auprès de Firehouse avant d'être rangé (« Jeton vérifié : Seb (admin) ») ; « Mon profil »
  affiche le compte Firehouse du profil.
- **Versions incompatibles** : si Firehouse et Frogtend ne parlent plus la même version, Frogtend le dit clairement
  (« mets Frogtend à jour » ou « Firehouse doit être mis à jour »).
- Les cases à cocher et curseurs prennent la couleur du skin.

## 0.2.0 — la ludothèque (lot 1)

Première version utilisable : Frogtend affiche la ludothèque de Firehouse.

- **Qui joue ?** Au lancement, chacun choisit son profil. Un profil peut être protégé par un **code PIN**
  (après 5 erreurs, il est bloqué une minute). Chaque profil a son **jeton Firehouse**, rangé dans le coffre de
  Windows, jamais affiché.
- **La ludothèque, façon LaunchBox** : les plateformes à gauche (classées par catégorie), les jaquettes au centre,
  les détails du jeu choisi à droite, avec « 🎲 Jeu au hasard ». La recherche ignore les accents ; un filtre par
  genre et trois tris (titre, année). En haut : « Affichage de X jeux sur Y ».
- **La fiche d'un jeu** : le résumé, les informations, les documents à lire (lancement, solution, astuces…), puis
  chaque version avec ses fichiers, leur taille et ses notes.
- **Hors ligne** : la ludothèque déjà synchronisée et les fiches déjà lues restent consultables.
- **Les skins de Firehouse** : Frogtend applique celui que tu as choisi dans Firehouse ; tu peux en prendre un
  autre dans « Réglages ».
- **Réglages de la ludothèque** : taille des jaquettes, ligne sous le titre, tri, colonnes affichées, plateformes
  masquées. **Mon profil** : nom, code PIN, jeton, suppression.
- **Adresse de Firehouse** par défaut : `https://jeux.hikari-no-sekai.fr` (HTTPS obligatoire hors de la maison).
  Un mode simulé (des exemples, sans connexion) reste disponible.
- Pas encore : télécharger, installer et lancer un jeu (lot 2 et lot 3).

## 0.1.0 — le socle (lot 0)

Premier Frogtend installable. Il n'affiche pas encore de jeux : c'est le lot 1.

- **Installation** : un installateur Windows en français, sans droits administrateur. Au premier lancement, Windows
  peut afficher « éditeur inconnu » (pas de certificat, c'est voulu) : « Informations complémentaires » puis
  « Exécuter quand même ».
- **Mises à jour** : au démarrage, Frogtend regarde s'il existe une nouvelle version. S'il y en a une, il la
  propose et ne l'installe qu'après ton accord. La recherche se lance aussi à la main depuis « À propos ».
- **Skins** : les 44 skins de Firehouse. Par défaut, Frogtend suivra celui choisi dans ton compte Firehouse (quand
  l'API sera prête) ; tu peux en choisir un autre dans « Réglages ».
- **Réglages** : taille du texte, animations, adresse de Firehouse (par défaut `https://jeux.hikari-no-sekai.fr`).
  Chaque réglage peut revenir à sa valeur d'origine.
- **Mode simulé** : tant que l'API de Firehouse pour Frogtend est en construction, Frogtend ne se connecte à rien.
