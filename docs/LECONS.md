# Frogtend — les leçons

> Méthode : [METHODE-DE-TRAVAIL.md](METHODE-DE-TRAVAIL.md) § 5. Chaque erreur qui a coûté du temps entre ici le jour
> même. À relire au début de chaque session et avant de toucher au domaine d'une leçon.

## 26/11 — Une installation notée AVANT la dernière question de la personne
Ce qui s'est passé : « 📦 Installer » de Mario Kart 8 Deluxe (servi « nature non dite ») l'a noté installé comme un
jeu PC, PUIS a demandé « Qu'est-ce qui lance… ? » ; Seb a annulé, mais la note restait : « ▶ Jouer » sans rien pour le
lancer, et la seule sortie, « Retirer du PC », aurait effacé 12 Go. · Comment l'appliquer : toute étape qui se finit
sur une question doit savoir se DÉFAIRE si la personne annule (ici `installation_annuler`, qui ne touche aucun
fichier) ; et un état faux laissé par une version passée doit avoir une sortie qui n'efface rien (« Refaire
l'installation »). Une nature « non dite » se juge aussi aux fichiers et à la plateforme.

## 11/11 — Une dépendance réservée aux tests passe les tests ciblés, pas la livraison
Ce qui s'est passé : xemu.rs (0.179.0) lisait le TOML avec `toml`, qui n'est qu'une dépendance de TEST : `cargo test
--lib xemu` passait, la livraison a échoué à la compilation du programme. Vu avant de publier. · Comment
l'appliquer : avant de lancer la livraison, compiler toutes les cibles (`cargo test --all-targets --no-run`) ; une
crate nouvelle dans le code du programme se vérifie dans [dependencies] de Cargo.toml.

## 11/11 — Un outil en ligne de commande peut se comporter autrement à son tout premier démarrage
Ce qui s'est passé : `Vita3K --firmware` (0.177.0), relu dans le code et testé avec des imitations, plantait sur un
Vita3K neuf : au premier démarrage, il crée sa configuration sans la relire. Seul l'essai réel l'a montré ; le
contrôle « dossier apparu » a empêché de noter un faux succès. · Comment l'appliquer : un émulateur piloté en ligne
de commande s'essaie en vrai sur une installation NEUVE (dossier à part, accord de Seb) avant de dire « vérifié » ;
et on juge toujours sur ce qui est apparu sur le disque, jamais sur le code de retour.

## 07/11 — Un nouveau protocole d'images oublié dans la CSP
Ce qui s'est passé : la galerie (0.160.0) servait ses images par `capture.localhost`, mais `tauri.conf.json` ne le
permettait pas en `img-src` : « Cette capture ne s'affiche pas » chez Seb. Ni les tests ni les relectures ne lisent
la CSP. · Comment l'appliquer : un test (lib.rs, `tests_csp`) compare maintenant chaque protocole déclaré à la CSP ;
tout nouveau protocole doit y être ajouté dans le même commit.

## 04/11 — Déplacer « tout le contenu » d'un dossier réglé, c'est déplacer des fichiers qui ne sont pas à Frogtend
Ce qui s'est passé : la 1re version du changement de dossier des abris déplaçait TOUT l'ancien dossier ; un ancien
réglage sur Documents (permis avant la 0.134) l'aurait vidé. Vu par la relecture, avant livraison. · Comment
l'appliquer : un déplacement ou un effacement ne vise que ce que Frogtend a écrit lui-même, reconnu à sa forme
(`<numéro>\…`), et un dossier qui ne serait plus admis aujourd'hui n'est jamais vidé. Et un script de retouche se
passe par un FICHIER (Write), jamais par un heredoc dans le shell (deux échecs de guillemets ce jour).

## 03/11 — Une option « qui peut aider » d'un émulateur n'est pas une solution vérifiée
Ce qui s'est passé : RPCS3 conseillait dans son journal d'activer le « Compatible Savestate Mode » ; livré en 0.154.0
sur la foi de ce message, il a fait redémarrer Asura's Wrath puis écran noir. Une version livrée pour rien. · Comment
l'appliquer : une fonction d'émulateur marquée expérimentale ou coupée d'office (sauvegardes d'état PS3, PS Vita,
Switch…) se propose seulement après un essai réel AVEC Seb sur un jeu, avant d'écrire du code autour. Et l'écran « Les
boutons » se vérifie pour CHAQUE émulateur pilotable, pas seulement ceux de la table.

## 19/10 — Le même test rouge pendant la livraison : un 2e défaut du suivi des parties
Ce qui s'est passé : en livrant la 0.80.0, `un_jeu_lance_par_un_intermediaire…` a de nouveau échoué. Cause réelle :
sous charge, le lanceur (.bat) finit AVANT le premier relevé ; son heure de démarrage était notée « 0 », et tout vieux
processus orphelin dont le parent mort portait ce numéro passait pour un enfant du jeu (partie jamais finie). ·
Comment l'appliquer : une valeur « inconnue » ne doit jamais valoir « depuis toujours » (0) dans une comparaison de
dates ; prendre la borne sûre (l'instant du lancement). La leçon du 19/10 a payé : on a cherché, pas relancé.

## 19/10 — La lettre M refusée sur un clavier français
Ce qui s'est passé : « appuie sur la touche » n'acceptait une lettre que si son `code` commençait par `Key` ; en AZERTY,
M a le code `Semicolon` (la place du « ; » anglais). Les tests, écrits en pensant QWERTY, figeaient même ce refus. Vu
par l'expert interface avant livraison. · Comment l'appliquer : pour le clavier, tester AUSSI la disposition de Seb
(AZERTY) — `code` = la place sur un clavier anglais, `key` = ce qui est écrit sur la touche ; jamais l'un pour l'autre.

## 19/10 — Un test rouge seulement pendant la livraison était un vrai défaut
Ce qui s'est passé : le test du suivi d'un jeu lancé par un .bat passait seul, et a échoué dans la suite complète de
la livraison (machine plus chargée). Ce n'était pas « un test capricieux » : le suivi reconnaissait les processus à
leur seul numéro, que Windows réutilise. · Comment l'appliquer : un test qui échoue « de temps en temps » s'analyse
comme un vrai défaut (ici : numéro + heure de démarrage) ; la livraison qui s'arrête sur un test rouge a bien fait.

## 18/10 — Eden ne lisait pas les dossiers que Frogtend lui donnait
Ce qui s'est passé : depuis le lot des contenus Switch, Frogtend écrivait la liste des dossiers de mises à jour et
DLC d'Eden dans une section `[Paths]` ; Eden la lit dans `[UI]` sous `Paths\…` (groupe imbriqué dans `qt_config.cpp`).
Les tests vérifiaient que Frogtend relisait ce qu'il avait écrit — un contrôle circulaire —, jamais la forme qu'Eden
attend. · Comment l'appliquer : pour un fichier de réglages d'émulateur, tester contre un VRAI fichier de l'émulateur
(ou de sa famille) et sa source, pas contre ce que Frogtend écrit lui-même ; un « vérifié en relisant » qui relit sa
propre écriture ne prouve rien.

## 18/10 — Des octets nuls bruts glissés dans le code par un script d'écriture
Ce qui s'est passé : en écrivant des tests Rust par un script Python, l'échappement `\0` d'une chaîne d'octets est
devenu un vrai octet nul dans `noyau.rs` (livré ainsi en 0.67.0). Rust l'accepte, mais les outils de recherche
voient alors le fichier comme binaire (le même piège a ensuite glissé un octet nul et un saut de ligne dans cette
leçon même, écrite par script). · Comment l'appliquer : pour un texte qui contient des barres obliques inverses
(`\0`, `\n` voulus en toutes lettres), écrire avec l'outil d'écriture ou d'édition, jamais par un script ; après une
écriture scriptée, vérifier qu'aucun octet nul n'est apparu (`git diff` puis un compte des octets nuls).
19/10 : revenu deux fois (un `.join('\n\n')` devenu un vrai retour à la ligne dans `jeu.svelte.ts`, vu par
svelte-check ; un remplacement introuvable). Le code écrit par script passe désormais par un FICHIER de script dans le
scratchpad avec des chaînes brutes, ou par l'outil d'édition — jamais par un script tapé dans le shell.
19/10 (3e fois, lot 0.80.0, une chaîne de test cassée) : la règle devient stricte — tout texte de CODE qui contient
une barre oblique inverse s'écrit avec l'outil d'édition, sans exception (les scripts gardent les seuls documents).
20/10 (4e fois, lot 0.82.0) : un `sed` sur `crochets.nsh` (code NSIS : des chemins du registre) a mangé les
barres obliques inverses (`Classes` + retour à la ligne + `xm`). Vu aussitôt en relisant, fichier réécrit en entier
par l'outil d'écriture et vérifié octet par octet. Un fichier d'INSTALLEUR est du code : même règle, aucun `sed`.
21/10 (5e fois, lot B2) : un script python tapé dans le shell (heredoc) a encore changé un `'\n'` de `jeu.svelte.ts`
en vrai retour à la ligne ; vu en relisant la ligne (`cat -A`), réparé par l'outil d'édition. La règle tient telle
quelle : du code avec une barre oblique inverse = l'outil d'édition, même pour « une petite retouche ».
20/10 (lot 0.84.1) : `sed -i` dans le Git Bash de Windows RETIRE les fins de ligne Windows (CRLF → LF) de TOUT le
fichier : `GrilleJeux.svelte` montrait 452 lignes changées pour 4. Vu par la relecture de l'expert, réparé octet par
octet. Comment l'appliquer : jamais `sed -i` sur un fichier du projet ; un script de remplacement garde les fins de
ligne (lire, remplacer, réécrire à l'identique) ; avant chaque livraison, comparer les fins de ligne à HEAD (script
`eol.py` du brouillon).

## 18/10 — Un test vert parce que son serveur simulé était plus simple que la vraie vie
Ce qui s'est passé : le rattachement depuis la file de téléchargement (fiche réunie découverte par un 410) passait son
test, mais ne pouvait jamais marcher en vrai. Le catalogue simulé ne servait plus l'ancien numéro, alors qu'un vrai
profil le garde jusqu'à la synchronisation suivante. L'expert contrat l'a vu en relisant les corrections. · Pourquoi
c'est grave : un test vert faisait croire à un correctif. · Comment l'appliquer : un serveur simulé reproduit l'ÉTAT
RÉEL au moment visé (ce que le cache contient déjà, pas seulement la réponse du jour) ; toujours faire relire les
corrections d'un lot, pas seulement le lot.

## 18/10 — Une release publiée alors que le commit avait échoué
Ce qui s'est passé : `git add` contenait `CLAUDE.md`, ignoré par git : la commande a échoué, le commit (enchaîné par
`&&`) n'a pas eu lieu, mais la publication, sur une AUTRE ligne, est partie quand même — étiquette v0.63.0 posée sur
le commit de la 0.62.0. Rattrapé aussitôt (commit, push, étiquette recalée). · Comment l'appliquer : n'ajouter que
des fichiers suivis par git (`CLAUDE.md` est volontairement ignoré) ; enchaîner commit, push et release en UNE seule
chaîne `&&`, pour qu'un échec arrête tout ; vérifier que l'étiquette pointe sur HEAD (`git ls-remote`).

## 16/10 — Un réglage « sur la machine seulement » que RetroArch n'a jamais eu
Ce qui s'est passé : depuis la 0.8, Frogtend écrivait `network_cmd_bind_address = "127.0.0.1"` et le code affirmait
que les commandes de RetroArch restaient sur la machine. Le réglage n'existe pas : RetroArch 1.22.2 ouvre son port sur
tout le réseau, d'où la question du pare-feu que Seb avait déjà vue. Je l'ai découvert seulement grâce à un essai
réel (la fenêtre de Windows) puis en lisant `command.c`. · Comment l'appliquer : toute clé de réglage écrite dans un
émulateur se vérifie dans SON code (le nom exact, et qu'elle est bien lue) avant d'être écrite ; un commentaire qui
promet une garantie de sécurité cite la ligne de code qui la prouve.

## 16/10 — Le disque D: de Venkman était plein, par MA faute
Ce qui s'est passé : une compilation a échoué faute de place (96 Mo libres). Le cache de compilation de Frogtend
(`src-tauri\target\debug`) pesait 65,8 Go : il regrossit à chaque session, malgré `debug = "line-tables-only"` (même
cas le 02/10). Venkman sert aussi à Firehouse : un disque plein peut gêner ses travaux. Vidé par `cargo clean
--profile dev` (notre cache seulement, reconstructible) → 59,7 Go libres. Autre leçon du même essai : un abonnement Lua
de MAME (`emu.add_machine_*_notifier`) non gardé dans une variable est retiré par le ramasse-miettes. · Comment
l'appliquer : regarder la place libre de D: au début de chaque session et avant une grosse compilation ; vider
`target\debug` dès qu'il dépasse 30 Go ; dans un script Lua de MAME, garder chaque abonnement (ou utiliser
`register_periodic`, permanent).
20/10 (3e fois, livraison 0.82.1) : D: à 0 octet libre, `target\debug` à 65,7 Go ; je n'avais PAS regardé la place
au début de la session malgré la règle. Une règle qui dépend de ma mémoire ne tient pas : `scripts/livrer.mjs`
mesure désormais la place de D: et la taille de `target\debug` avant de compiler, et s'arrête en le disant.

## 16/10 — J'avais imaginé la forme du document au lieu de la regarder
Ce qui s'est passé : j'ai écrit le lecteur du livret pour des pages en hauteur (largeur = hauteur × 0,75). La
première page réelle rendue (Zelda) était une DOUBLE page à l'italienne : le lecteur l'aurait demandée trop petite,
et « Agrandir » n'aurait rien agrandi. Je ne l'ai vu qu'en ouvrant l'image. · Comment l'appliquer : avant de coder un
affichage, regarder au moins un vrai exemple du contenu (une page, une image, une vidéo), pas seulement sa
description dans le contrat.

## 16/10 — J'ai remplacé un réglage de l'émulateur au lieu de m'y ajouter
Ce qui s'est passé : pour lancer les jeux MAME, j'ai passé `-rompath <dossier du jeu>`, qui REMPLACE les dossiers
réglés dans `mame.ini` ; les jeux importés du disque, dont les CHD ou BIOS sont ailleurs, ne les auraient plus
trouvés. J'avais aussi toléré une entrée 7z sans nom sans lire son flux, au risque de décaler tout le bloc. L'expert
lancement l'a vu. · Comment l'appliquer : une option de ligne de commande qui a aussi un réglage dans l'émulateur
s'AJOUTE à ce réglage (relu dans son fichier), sauf raison écrite ; une entrée d'archive qu'on saute se lit quand même
jusqu'au bout, ou l'archive se refuse.

## 16/10 — Un essai réel dans un dossier temporaire a menti
Ce qui s'est passé : l'installation du micrologiciel sur une copie de RPCS3 plantait (0xC0000409). Ce n'était pas
Frogtend : RPCS3 refuse de tourner depuis un dossier temporaire, et mon brouillon était dans Temp. L'essai, refait
dans un dossier ordinaire, a montré deux vérités utiles : RPCS3 plante en se fermant APRÈS avoir installé (son code
de sortie ne vaut rien), et il garde la date d'origine des fichiers (une comparaison de dates aurait menti). ·
Comment l'appliquer : un essai réel d'émulateur se fait dans un dossier ordinaire (pas Temp), et sa sortie console
se lit avant de conclure ; on vérifie le RÉSULTAT par le contenu, pas par une date ni un code de sortie.

## 16/10 — J'avais le relevé réel qui montrait le cas, et je ne l'ai pas croisé avec le code
Ce qui s'est passé : pour le conseil de Firehouse, j'avais relevé en réel que MS-DOS conseille RetroArch alors que la
liste ne donne que DOSBox Staging. Mon code ne cherchait le conseillé QUE dans la liste : il aurait été ignoré sans un
mot. Les deux experts l'ont vu. · Comment l'appliquer : après un relevé réel, passer CHAQUE cas relevé dans le code (ou
mieux, en faire un test) avant de demander la relecture — un relevé qui n'est pas devenu un test ne protège de rien.

## 05/10 — Suspendre un programme : penser à TOUTES les sorties
Ce qui s'est passé : la première version du gel des jeux PC (0.47.0) ne dégelait qu'en passant par « Reprendre »,
« Quitter » ou la fin de partie. L'expert a trouvé les autres sorties : menu fermé par Alt+F4, Frogtend fermé pendant
le gel, Frogtend tué ; et un jeu lancé par raccourci n'était jamais figé alors que le menu disait « en pause ». ·
Comment l'appliquer : tout état « suspendu » (jeu figé, manette prise, fichier verrouillé) a un dégel sur CHAQUE
sortie (fermeture de fenêtre, sortie de l'application, plantage, arrêt brutal → note relue au démarrage) ; et
l'interface n'annonce un état que s'il est VÉRIFIÉ, pas seulement demandé.

## 05/10 — Le menu affichait « en pause » sans que rien ne le garantisse
Ce qui s'est passé : RPCS3 a été branché au menu (0.46.0) sans son adaptateur de pause (étape h encore à faire) ;
le jeu continuait et recevait la manette pendant que le menu était ouvert. Seb l'a vu. · Comment l'appliquer : avant
de brancher le menu sur un émulateur, vérifier dans son code les DEUX points de base — il se met en pause quand le
menu passe devant, et il ignore la manette en arrière-plan — et les régler par ses propres réglages.

## 05/10 — Chercher la cause dans le code de l'émulateur avant de forcer
Ce qui s'est passé : RPCS3 restait caché après « Quitter », puis plantait à l'arrêt. La 0.46.1 a ajouté un arrêt forcé
(un pansement). La lecture du code de RPCS3 a donné la VRAIE cause : son écran d'accueil, ouvert à chaque lancement,
invisible derrière le jeu en plein écran (`infoBoxEnabledWelcome`). · Comment l'appliquer : un émulateur qui se
comporte mal en plein écran sans interface → chercher dans son code les boîtes qu'il ouvre (accueil, confirmations,
mises à jour) et les désactiver par ses propres réglages ; l'arrêt forcé reste un dernier recours.

## 05/10 — « Quitter » ne vérifiait pas que le jeu était vraiment fermé
Ce qui s'est passé : « Quitter le jeu » envoyait la demande polie (comme la croix) et s'arrêtait là ; RPCS3 a fermé son
écran mais gardé son programme en vie, caché : Frogtend bloqué sur « partie en cours », RPCS3 impossible à relancer. Le
premier correctif (tout arrêter après 10 s) a été BLOQUÉ par l'expert : il pouvait tuer un programme étranger (numéro
de processus réutilisé, Steam relancé par un jeu) et couper une sauvegarde. · Comment l'appliquer : après toute
demande d'arrêt, VÉRIFIER que le processus est parti ; un arrêt forcé ne vise que ce qui est sûrement à nous (dossier de
l'émulateur) et seulement s'il a abandonné (plus de fenêtre, ou bloqué) ; faire relire tout ce qui termine des
processus.

## 05/10 — Livrer en comptant sur ce qu'un expert a signalé « non vérifié »
Ce qui s'est passé : les deux experts avaient prévenu (04/10) que la Gamepad API d'une fenêtre qui apparaît par-dessus
un jeu n'est pas fiable et recommandé que le cœur soit la seule source de la manette ; la 0.45.0 a quand même été
livrée avec la manette lue par la page du menu. Seb : « la manette ne fonctionne pas pour naviguer dans le menu ».
· Pourquoi c'est grave : une livraison et un essai de Seb pour rien. · Comment l'appliquer : un point « non vérifié »
d'un expert sur le cœur de la fonction se TRANCHE avant de livrer (essai réel, ou la voie qu'il recommande) ; sinon la
livraison annonce clairement que ce point n'est pas couvert.

## 04/10 — Un fichier de configuration écrit « à la main » sans en respecter le format
Ce qui s'est passé : Frogtend écrivait `Device: XInput Pad #1` dans un fichier YAML de RPCS3 ; en YAML, « #1 » après une
espace est un COMMENTAIRE : RPCS3 a lu « XInput Pad », n'a rien trouvé et a mis le joueur 1 sur « aucune entrée »
(manette ET clavier morts). Troisième échec de suite sur la manette RPCS3. Les tests vérifiaient le TEXTE écrit
(`contains`), jamais ce que l'émulateur en LIT. · Pourquoi c'est grave : Seb a perdu trois essais ; une livraison a
rendu le jeu injouable. · Comment l'appliquer : toute valeur écrite dans un format (YAML, INI, JSON, TOML) passe par les
règles de ce format (guillemets, échappements) ; les tests relisent le fichier COMME l'émulateur (`valeur_yaml`) ;
après un échec chez Seb, LIRE LE JOURNAL de l'émulateur avant toute hypothèse (il donnait la cause exacte).

## 04/10 — Détecter une manette une seule fois, au lancement
Ce qui s'est passé : la 0.44.2 regardait la manette au clic sur ▶ Jouer ; la manette sans fil de Seb était en veille,
Frogtend a donné le clavier à RPCS3. · Pourquoi c'est grave : deuxième échec de suite chez Seb ; contraire au principe
« n'importe quelle manette doit être automatiquement configurée et reconnue ». · Comment l'appliquer : une manette peut
arriver ou se réveiller APRÈS le lancement : régler l'émulateur sur un nom générique qui se reconnecte seul (lu dans
sa documentation), retenir la dernière manette vue, ne retomber sur le clavier que si la personne le choisit ; penser
aussi aux manettes PlayStation, Switch, génériques.

## 04/10 — Écrit mais pas branché : la manette RPCS3 de la 0.44.0
Ce qui s'est passé : `manettes::regler_rpcs3` était écrit et testé, mais `emulateurs_profils::preparer` (le lancement
d'une partie) ne l'appelait pas pour RPCS3 ; seul « Prêt à jouer » l'appelait, à l'installation. Les notes de version
disaient « réglée à chaque partie ». Seb : manette Xbox sans effet dans Asura's Wrath. · Pourquoi c'est grave : une
promesse fausse dans les notes, et Seb bloqué. · Comment l'appliquer : pour toute nouvelle fonction, suivre le chemin
RÉEL depuis l'action de la personne (commande Tauri → … → la fonction) et le tester PAR CE CHEMIN (ici :
`preparer("rpcs3", …)` écrit `Default.yml`) ; faire relire « écrit / branché » par l'expert avant de livrer.

## 04/10 — Une décision de Seb redemandée
Ce qui s'est passé : pour l'OSD, l'agent a demandé à Seb quelle combinaison de la manette ouvre le menu ; Seb l'avait
DÉJÀ décidée le 30/09 (Select + Start tenus 1 s, Pause/Attn au clavier, SDL3 embarqué), écrit dans `PLAN.md` § lot 4 ter.
· Pourquoi c'est grave : Seb perd du temps et doute que ses décisions soient retenues.
· Comment l'appliquer : avant toute question à Seb, chercher la réponse dans `docs/SUIVI.md` puis `docs/PLAN.md`
(`grep` sur le sujet). Une décision de Seb s'écrit dans SUIVI.md (« ✅ décidé par Seb le … »).

## 03/10 — La mise à jour a effacé les données de Seb
Ce qui s'est passé : passage de 0.9.1 à 0.43.1 par l'installeur ; la désinstallation de l'ancienne version (case
« Supprimer les données de l'application ») a effacé le profil et la ludothèque. Restaurés depuis une copie faite par
l'agent juste avant ; jeton à refaire. · Pourquoi c'est grave : données perdues sans l'agent ; Seb : « une update ne
doit jamais être aussi complexe ». · Comment l'appliquer : une mise à jour = un clic dans Frogtend (mise à jour
automatique) ; copie de côté avant tout effacement (crochet NSIS `src-tauri/windows/crochets.nsh`) ; l'agent
sauvegarde les données de Seb (avec empreintes) avant toute installation chez lui.

## 03/10 — « Motif inconnu » sur toutes les erreurs depuis le lot 0
Ce qui s'est passé : le cœur envoie `{sorte, motif}`, l'interface ne lisait pas `motif` ; un jeton refusé, une
création de compte… s'affichaient « motif inconnu ». · Pourquoi c'est grave : Seb ne pouvait pas comprendre ni
corriger seul. · Comment l'appliquer : un test d'interface qui reçoit la VRAIE forme d'erreur du cœur
(`messages.test.ts`) ; à chaque nouvelle forme de réponse, un test avec un exemple réel.

## 03/10 — « Ajouter » lisait 196 Go : les tests ne couvraient que de petits fichiers
Ce qui s'est passé : `pistes_designees` lisait chaque fichier EN ENTIER avant de regarder son extension ; sur le dossier
PS3 de Seb, Frogtend montait à 9,7 Go de mémoire et rien ne se passait. Le bug a traversé trois livraisons.
· Pourquoi c'est grave : bouton mort en vrai, tests verts. · Comment l'appliquer : pour toute fonction qui lit un
fichier : « et sur 50 Go ? » → test avec un fichier creux (`set_len`) ; avant de livrer un parcours, le RÉPÉTER sur
les vrais fichiers de Seb en lecture seule (`repetition_reelle` dans import_local.rs).

## 03/10 — Les scripts en ligne abîment les « \ » et les fins de ligne
Ce qui s'est passé : des scripts passés par heredoc (bash) ont réduit les « \\ » à « \ » (regex cassée dans
BlocDecompression, chemins de test vides de sens, « \n » devenus de vrais retours à la ligne) et converti des fichiers
CRLF en LF. · Pourquoi c'est grave : bugs invisibles (un test passait à vide) et diffs illisibles.
· Comment l'appliquer : pour tout texte qui contient « \ », l'outil Edit, ou un script écrit avec l'outil Write ;
avant chaque commit, comparer `git diff --stat` et `git diff --ignore-cr-at-eol --stat`.

## 03/10 — Décompression proposée pour MAME : livrée sans relecture
Ce qui s'est passé : « décompresser pour jouer » considérait les `.bin` d'un zip d'arcade comme une image disque ; au
oui, le jeu MAME ne se lançait plus. Trouvé par la relecture d'un expert, après la livraison. · Pourquoi c'est grave :
un jeu cassé chez la personne. · Comment l'appliquer : relecture par un expert AVANT chaque livraison, même petite ;
penser aux autres systèmes (arcade, cartouches) quand on écrit une règle pour un seul.

## 03/10 — Un écran qui ne se relit pas après une action
Ce qui s'est passé : après l'installation de RPCS3, « Sur ce PC » restait vide (liste lue une seule fois à
l'ouverture) ; la liste des systèmes ne venait que du catalogue de Firehouse. · Pourquoi c'est grave : Seb bloqué en
plein essai. · Comment l'appliquer : après toute action qui change une liste affichée, la relire ; se demander
« d'où vient cette liste, et que manque-t-il ? » (jeux importés, systèmes sans jeux).

## 30/09 — Une suppression pendant que le Frogtend de Seb était ouvert
Ce qui s'est passé : un test a effacé puis restauré `%APPDATA%\fr.hikari-no-sekai.frogtend` alors que le Frogtend
installé de Seb était ouvert. · Pourquoi c'est grave : fichiers verrouillés, risque de perte. · Comment l'appliquer :
`tasklist` avant ; sauvegarde + empreintes ; restaurer en copiant, jamais `rm -rf` ; préférer des tests `#[ignore]`
qui travaillent dans un dossier temporaire.

## Avant — Corriger un commentaire a cassé un test (0.38)
Ce qui s'est passé : une retouche de commentaire a modifié une chaîne d'octets de test. · Comment l'appliquer : après
TOUTE modification, relancer la suite complète ; ne jamais modifier le code pendant une construction.

21/10 (0.88.0) : `lancement::tests::un_jeu_lance_par_un_intermediaire_est_suivi_jusqu_a_sa_fin` a échoué une fois
pendant une passe complète anormalement lente (21 s au lieu de 8 : PC chargé) ; analysé tout de suite : fichier non
touché par le lot, 3 passes seules et 2 passes complètes vertes. Test dépendant du temps (un `ping` de ~2 s) : s'il
rougit encore, le rendre robuste à la charge plutôt que de relancer jusqu'au vert.
21/10 (0.90.0) : rouge à nouveau pendant `livrer` (« la fin est bien vue » : 20 s sans fin) ; rendu robuste : le .bat
vit ~1 s de plus, le premier relevé connaît l'heure EXACTE du lanceur (plus de marge de 5 s qui laissait passer le
processus d'un autre test). 3 passes complètes vertes, puis la livraison.

21/10 (0.90.0-0.92.0) : `sed -i` utilisé DEUX fois de plus (menu-jeu, succes.rs) malgré la règle — sans dégât cette
fois (fichiers en LF, diff vérifié aussitôt), mais c'est un réflexe à casser : un remplacement d'une ligne de code
passe par l'outil d'édition, toujours.
21/10 (0.92.0) : `tests/sept_z.rs` (7z piégé) rouge pendant `livrer` : l'octet 0x0C était cherché dès le début d'un
en-tête qui contient des dates et des CRC (un 0x0C par hasard → mauvaise place modifiée). Corrigé : chercher après
le codeur. Un test qui « fabrique » un fichier binaire ne cherche jamais un octet seul sans ancrage.

## 24/10 — Des messages à Seb écrits en anglais

Après une longue suite de messages de Firehouse, plusieurs réponses à Seb (et deux messages à Firehouse) sont
parties en ANGLAIS. Seb ne répond qu'aux messages en français, pour être sûr de bien comprendre. Règle : relire
CHAQUE message avant de l'envoyer — à Seb comme à Firehouse — et vérifier qu'il est en français, sans exception,
même après un long travail ou un résumé de contexte.

## 26/10 — `sed -i` a retourné un fichier CRLF entier (contenus.rs)

Un `sed -i` d'une ligne sur `contenus.rs` (fins de ligne CRLF dans Git) a réécrit TOUT le fichier en LF : le diff
montrait 2 858 lignes changées au lieu de 170. Repéré par `git diff --stat`, réparé en remettant les CRLF. La règle
existait déjà (« jamais `sed -i` pour du code ») : un remplacement passe par l'outil d'édition, ou par un script qui
garde les fins de ligne d'origine ; et `git diff --stat` après chaque changement d'un fichier CRLF.
Même jour : le nom du programme d'un émulateur (« mGBA.exe » écrit avec des majuscules) cassait toute sa recherche,
alors que le test d'un seul morceau restait vert — un test doit passer par le même chemin que le vrai code (ici la
recherche du programme dans le catalogue), pas appeler la fonction du bout directement.
26/10 (0.111.0) : un `\r` d'un chemin Windows écrit dans un script Python en ligne est devenu un VRAI retour
chariot dans un test Rust (`RetroArch\retroarch.exe`) ; le compilateur l'a refusé. Les chemins Windows dans du code
passent par l'outil d'édition ; un script ne s'écrit qu'en fichier (outil d'écriture), jamais en ligne de commande.

## 26/10 (0.113.0) — Commit et envoi faits sur une construction ÉCHOUÉE

Le résultat de `npm run livrer` n'a pas été lu avant le commit et l'envoi : la construction avait échoué (un test
rouge), aucun installeur n'existait, et le commit « version 0.113.0 » est parti quand même (aucune release publiée,
donc rien de proposé aux PC). Règle : AVANT le commit d'une livraison, vérifier « ✅ Livraison X prête » dans le
journal ET la présence de `Frogtend_X_x64-setup.exe` ; sinon, rien ne part.
Le test rouge (`un_jeu_lance_par_un_intermediaire…`, attente de 60 s jusqu'au bout) : un programme d'un autre test,
enfant d'un numéro REPRIS (son nouveau propriétaire vite refermé), était adopté comme morceau de la partie. Corrigé
dans le suivi lui-même (un processus de la partie vu fermé n'a pu lancer que des enfants nés AVANT) — le même trou
pouvait faire suivre un programme étranger dans une vraie partie.

27/10 (6e et 7e fois, tests du pack MAME et d'Eden) : deux scripts python tapés dans le shell ont encore abîmé des
barres obliques inverses dans du code de test (un chemin de test vidé, un littéral Rust cassé qui ne compilait plus,
vu par l'expert). · Garde-fou ajouté : tout script de retouche vit dans un FICHIER du scratchpad (jamais un heredoc),
et dès qu'un nouveau texte contient une barre oblique inverse, la retouche passe par l'outil d'édition ; après chaque
script, compiler et lancer les tests du module AVANT d'appeler un expert.

27/10 (0.128.0) : une livraison arrêtée par 3 tests de l'interface rouges (le faux Firehouse d'un test ne
connaissait pas la nouvelle commande `dossierJeuxRefus`) : après avoir retouché un fichier de l'interface, je n'avais
relancé que les tests du dossier voisin. · Comment l'appliquer : après toute retouche de l'interface, `npx vitest run`
EN ENTIER avant d'appeler un expert ou de construire. (La chaîne de livraison a bien arrêté tout : rien n'est parti.)

27/10 (8e fois, 0.132.0) : un heredoc python tapé dans le shell a mis de VRAIS retours chariot dans une chaîne de test
Rust (pilotage.rs devenu « mixed ») ; la compilation et les tests passaient, seule la vérification des fins de ligne
l'a vu. · Garde-fou : la règle « jamais de heredoc python pour du code » vaut AUSSI pour les petites retouches de
tests ; la vérification des fins de ligne est faite AVANT la construction, et son résultat est lu avant de continuer.

28/10 (9e et 10e fois, 0.134.0) : deux scripts de retouche ÉCRITS PAR `cat <<EOF` (donc encore un heredoc, même si le
script finit dans un fichier) contenaient des barres obliques inverses : leurs vérifications ont refusé la retouche
(rien d'abîmé), mais les retouches d'avant dans le même script étaient déjà écrites (moitié appliquée). Et l'outil
d'édition a réécrit contenus.rs (CRLF dans le dépôt) entièrement en LF : vu par `git ls-files --eol` (« i/crlf
w/lf ») et un diff de 3 600 lignes ; remis en CRLF. · Garde-fous : un script de retouche s'écrit avec l'outil
d'écriture (jamais `cat <<EOF`), vérifie TOUTES ses retouches avant d'en écrire une ; la vérification des fins de
ligne regarde aussi « i/crlf w/lf » et `git diff --stat` (un fichier entier changé = fins de ligne).

28/10 (séance d'essais réelle avec Seb, SNES de A à Z) : cinq défauts que 600 tests ne voyaient pas, tous à la
frontière avec le vrai PC : Steam ouvert transforme la manette en touches (chaque appui compté deux fois) ; une
longue préparation sans rien qui bloque « Jouer » (deux installations en même temps) ; un réglage de RetroArch
(`quit_press_twice`) et un profil de manette livré par RetroArch (Guide → son menu) ; la Game Bar de Windows qui lance
un autre émulateur. · Comment l'appliquer : un parcours entier (installer → préparer → jouer → menu en jeu → quitter)
se rejoue EN VRAI avec Seb avant toute bêta ; et chaque attente longue (installation, téléchargement) se demande :
« que se passe-t-il si on clique ailleurs pendant ce temps ? ». (Et `confirmer` n'a PAS d'option `libelleAnnuler` :
2e fois que je l'écris ; relire la signature d'une fonction avant de lui passer une option.)

28/10 (étape 2 des versions) : un test bloqué sans fin — interblocage. `if let Some(j) = self.registre().jeu(id)? { …
self.retenir_versions(…) }` : le verrou pris par `self.registre()` VIT jusqu'à la fin du bloc `if let` (de même pour
`match self.registre()…`), et la fonction appelée le reprend. · Garde-fous : toujours `let lue =
self.registre().…?;` AVANT un `if let` / `match` dont le bloc touche encore au registre (ou attend, `.await`) ; et
lancer les tests avec une limite (`timeout 400 cargo test …`) pour qu'un blocage se voie au lieu d'attendre.

28/10 (jaquettes vides au retour vers la ludothèque, deux versions pour trouver) : j'ai d'abord cherché un échec de
CHARGEMENT (0.137.1, sans effet) ; Seb a précisé « là une fraction de seconde, puis disparues » — c'était un
MASQUAGE. Cause : en Svelte 5, un `$effect` qui lit `obj.champ` d'un `$derived` qui rend un OBJET est abonné à
l'objet entier ; un objet recalculé (même contenu) relance l'effet. · Garde-fous : (1) demander d'abord à Seb CE
QU'IL VOIT, précisément (jamais là / là puis parti / vide puis là) ; (2) un effet de remise à zéro ne dépend que de
valeurs simples (une chaîne, un nombre), jamais d'un objet dérivé ; (3) un test de correctif doit ÉCHOUER sur
l'ancien code (le vérifier en remettant l'ancien fichier un instant).

28/10 (0.138.0, livraison arrêtée par un test rouge) : un verrou `static` commun à tout le programme (installations
en cours, par numéro de jeu) faisait se bloquer entre eux des tests parallèles qui installent tous Dune (110), chacun
dans SES données. · Garde-fou : un état global se range par dossier de données (`self.dossier`) ou dans le `Noyau`,
jamais par un simple numéro ; après un ajout de ce genre, lancer la suite du cœur deux ou trois fois de suite.

28/10 (0.141.0, SUIVI.md passé de LF à CRLF sans le voir) : une retouche rapide par `pathlib.Path.write_text` en Python
sous Windows convertit chaque fin de ligne en CRLF (mode texte). La vérification des fins de ligne ne regarde que
l'écart index / disque : un fichier COMMITÉ en CRLF ne s'y voit plus. · Garde-fous : toujours `write_bytes` (ou
`newline=""`), comme les scripts de retouche ; avant chaque commit, compter les CRLF des fichiers touchés et comparer
avec la version précédente (`git show HEAD:fichier`).

08/11 (0.165.0) : `un_jeu_lance_par_un_intermediaire…` rouge UNE fois pendant la livraison (suite de 62 s au lieu de
12 s : PC très chargé), vert 5 fois seul. Rien de ce lot ne touche au suivi. Analyse : le suivi ne connaît l'heure de
démarrage qu'à la SECONDE près, et l'instant de la mort d'un processus de la partie est celui où le suivi la VOIT
(relevé en retard sous charge) — un processus d'un autre test, enfant d'un numéro repris dans cette fenêtre, peut être
adopté. Piste notée dans IDEES (heure de création exacte, GetProcessTimes ; ou un « job » Windows). · Règle gardée :
la livraison est relancée en entier, jamais de commit sur une construction rouge.

08/11 (0.166.0) : deux retouches ratées, rattrapées avant toute construction. (1) Un script Python de retouche du
code Rust avec des chaînes `'''…'''` NON brutes : `\r\n` des tests et `\default` sont devenus de vrais retours à la
ligne dans le .rs → fichiers remis par `git checkout`, script réécrit en chaînes brutes `r'''…'''`. (2) `read_text`
/ `write_text` sur Windows ont changé TOUTES les fins de ligne de SUIVI.md (LF → CRLF, 4 841 lignes au diff) →
remis en LF. · Règles : retouches par `read_bytes`/`write_bytes` et chaînes brutes ; `git diff --stat` après chaque
retouche (un diff énorme = fins de ligne).

08/11 (0.169.0) : Lichii réglé seulement à sa 2e partie : la condition « fichier de config déjà créé par
l'émulateur » (prudente) rendait le réglage muet sur une installation NEUVE, le cas le plus important pour un novice ;
aucun test ne couvrait « installé puis lancé une fois ». Seb l'avait déjà demandé (règle du 08/11). · Règle : chaque
émulateur a un test « installation neuve, première partie » (dossier portable vide, pas de fichier de config), et la
répétition avant livraison fait ce premier lancement.

08/11 (0.170.0) : « oui » sans effet : bios_poser rendait un bilan vide sans rien dire quand le programme n'était pas
celui du conseil (Lichii, alternative), donc l'accord de Seb ne servait à rien et la question revenait. · Règle : une
action acceptée qui ne fait rien le DIT (journal + fenêtre) ; et chaque émulateur ajouté se répète jusqu'au bout
(clés, firmware, première partie) sur une installation neuve, pas seulement « il se lance ».
- 10/11 (0.173.0) : JAMAIS `cargo fmt` dans ce projet — le code n'a jamais été mis en forme par rustfmt : la commande
  (même suivie d'un seul fichier) reformate TOUTE la caisse (68 fichiers, 35 000 lignes). Rattrapé avant tout commit :
  fichiers non concernés remis par git, modifications refaites sur la base propre.

- **16/11 — Identifier un processus à la seconde ne suffit pas.** Le suivi d'une partie reconnaissait un programme par (numéro, heure de démarrage de sysinfo en SECONDES) : sous charge, le test `un_jeu_lance_par_un_intermediaire…` attendait parfois 60 s (rouge le 19/10, 21/10, 25/10 et deux fois le 16/11). Correctif : heures précises de Windows (100 ns, GetProcessTimes), poignée gardée sur chaque processus de la partie (Windows ne redonne pas son numéro, heure de fin exacte), et une heure connue seulement à la seconde garde l'ancienne règle. La cause exacte n'a pas été reproduite : le message d'échec du test liste désormais ce qui tenait la partie. Un test rouge « par la charge » se creuse, il ne se rallonge pas.
- **16/11 — Une table de correspondance doit être testée pour TOUS ses utilisateurs.** `menu_jeu::code()` ne connaissait ni F2 ni F8 : son et photo de Ryubing ne partaient jamais, sans message (menu déjà caché). Le test existant ne couvrait que 4 émulateurs. Et une action refusée doit quand même rendre la main au jeu.
- **16/11 — Le NCA Program d'une mise à jour Switch porte l'identifiant du JEU** (…000) ; seul son NCA Meta porte +0x800. Classer par les Meta (jeu, puis mise à jour, puis DLC), jamais par le nom de fichier.
- **16/11 — `cargo test --lib` ne prouve pas que la version livrée compile.** Une fonction marquée `#[cfg(test)]` (`switch_nca::chiffrer_entete`) servait aussi au code réel (empreinte du cache) : tous les tests verts, mais `npm run livrer` a échoué à la compilation. Un agent qui ne lance que `cargo test --lib` doit aussi lancer `cargo build` (ou `cargo check` sans tests) avant de rendre son travail.
- **Jamais `cargo test -- --ignored` avec un filtre large (18/11)** : `--ignored essai_` a lancé 112 essais réels (dont des frappes clavier envoyées à la fenêtre au premier plan et des téléchargements d'émulateurs dans un dossier temporaire) — sans l'accord de Seb. Un essai ignoré se lance SEUL, par son nom EXACT (`-- --ignored --exact chemin::nom`), après avoir lu ce qu'il fait ; à rappeler dans chaque consigne donnée à un agent.
- **22/11 — Un relevé « en lecture seule » chez Firehouse n'est pas sans effet.** Chaque `/triche/recherche` pas encore
  en cache part chez PCGamingWiki : 80 demandes à 400 ms d'écart ont fait refuser Firehouse par Cloudflare (429), et
  les résultats (`null`) étaient faux. Avant un relevé réel, demander à Firehouse ce que la route déclenche derrière et
  le rythme supportable ; par défaut, UNE demande toutes les 5 s au plus.
- **22/11 — Jamais d’accents graves dans un texte passé au terminal entre guillemets doubles.** Deux fois le même jour, des noms entre accents graves (runGame, start, inputs…) ont été EXÉCUTÉS comme des commandes ; « start » a pu ouvrir une fenêtre chez Seb. Tout texte de documentation s’écrit avec l’outil d’édition, ou dans un script écrit avec Write puis lancé par python -I.

- **25/11 — Un test ne doit JAMAIS ouvrir de fenêtre chez Seb.** Un test de C4c-1 passait à `cmd /C` une ligne `start "" /b …` : Rust protège les guillemets par `\"`, que cmd ne comprend pas, et `start` a demandé à Windows d'ouvrir `\` (fenêtre « Impossible de trouver »). Règle : dans un test, jamais `start`, ShellExecute ni explorer ; des processus lancés par `std::process::Command` avec `outil_sans_fenetre`, ou mieux, un calcul testé sans processus.

- **04/12 — Jamais `git worktree remove --force` sur une copie qui contient des JONCTIONS.** Pour livrer la 0.246.3 à part,
  une copie de travail (`git worktree`) avait `node_modules` relié par jonction au vrai projet. Sa suppression forcée a
  suivi la jonction et effacé une partie du vrai `node_modules` (`.bin`, des paquets) : vitest et svelte-check ne
  démarraient plus. Réparé sans téléchargement (`pnpm install --frozen-lockfile --offline --force`). Règle : retirer
  d'abord les jonctions avec `rmdir` (qui n'enlève que le lien), vérifier qu'il n'en reste aucune, ET SEULEMENT ENSUITE
  supprimer la copie — ou mieux, ne pas relier par jonction : faire `pnpm install --offline` dans la copie.


- **Tests minutés : des marges larges (08/12).** `une_copie_lente_qui_avance_n_est_jamais_un_echec` rougissait sous la
  charge de la suite complète (pouls 100 ms pour un délai de 300 ms : un fil endormi plus de 300 ms). Un test qui
  mesure le temps garde au moins un facteur 10 entre le rythme et le délai ; « vert relancé seul » n'est pas une
  analyse.
- **Un délai d'inactivité ne court qu'au point voulu (09/12).** `un_abri_debloque_pendant_l_operation_renonce_sans_copier`
  rougissait sous la charge : son délai de 300 ms « sans progrès » tombait AVANT que l'abri n'atteigne le point bloquant
  testé. Attendre d'abord (borné, 10 s) que le test soit au point voulu, PUIS faire courir le délai court.
- **Simuler l'état RÉEL, pas l'état supposé (09/12).** Le test de l'abri d'avant Cheat Engine simulait UNE occupation
  pour la partie ; la vraie partie en portait deux (lancement + suivi) : vert en test, refus chez Seb. Avant d'écrire un
  état simulé, relever ce que le parcours réel pose (ici : chaque `occuper`/`marquer_occupe` de `jeu_jouer` au suivi).

- **Une sélection doit se VOIR partout où la manette navigue (12/12, 0.258.3)** : dans le menu en jeu au bureau, la
  fenêtre n'a pas le premier plan Windows, donc ni `:focus` ni `:focus-visible` ne se dessinent ; seule la marque
  `data-choisi` peut se voir, et elle n'avait de style qu'au canapé et dans la liste du menu. Une fenêtre maison s'y
  ouvrait sans aucune sélection visible : Seb a cru la croix morte. Toute nouvelle surface pilotable à la manette :
  vérifier le style de `data-choisi` DANS CETTE FENÊTRE, sans premier plan, et le limiter aux fenêtres pilotées à la
  manette (sinon un contour reste après un clic de souris au bureau).

- **Sans premier plan, pas d'événement `focus` (13/12, 0.261.2)** : dans le menu en jeu, la croix ◀ ▶ d'une valeur était prise sur `onfocus` du bouton ; la fenêtre ouverte sans le premier plan Windows ne le reçoit pas (haut/bas marchaient : `selectionner` n'en a pas besoin) → ◀ ▶ morts à la manette. Ne jamais brancher une action manette sur `onfocus`/`onblur` : lire la sélection (`elementChoisi` : focus, sinon `data-choisi`) au moment de la commande.
- **Écrire dans Cheat Engine par `Value`, jamais par `NumericalValue` (13/12, 0.261.2)** : `mr.NumericalValue = 5` sur un 4 Bytes a écrit 0 sans erreur (hypothèse : un double de 8 octets, qui déborde sur la case voisine) ; le pcall n'échouait pas, donc le repli ne servait jamais, et le journal disait « réglée ». Toute écriture : RELIRE ensuite, et ne dire « fait » que sur la relecture.

## Un `Instant` ne remonte pas avant le démarrage du PC (15/12/2026)
Après une coupure de courant, `cargo test` est passé au rouge : `Instant::now() - PACK_DUREE_MAX` (1 h) panique
(« overflow when subtracting duration from instant ») quand le PC tourne depuis moins d'une heure. Toujours
`checked_sub` (dans le code comme dans les tests) ; un test qui simule un instant ancien saute la vérification, en le
disant, s'il n'a pas assez de recul.

## Lancer vitest depuis `D:\Frogtend`, jamais `d:\Frogtend` (17/12/2026)
Lancée depuis `d:\Frogtend` (lettre en minuscule, celle de VS Code), la suite a sorti 2 tests rouges dans
`PageModsPc.test.ts` : vitest chargeait DEUX FOIS `pageTriches.ts` (une fois par `$lib/…`, une fois par `./…`), donc
deux `Symbol` de contexte différents, et la liste des mods ne recevait plus la garde d'Échap de la coquille. Depuis
`D:\Frogtend` (`cd /D/Frogtend`), tout passe. Ce n'est pas un défaut de l'application (un seul paquet en production),
mais un test rouge se relance d'abord depuis `D:` avant toute autre piste.
- **Au canapé, jamais `<details>/<summary>` (19/12, Luna 0.273.0)** : la croix de la manette n'atteint pas `<summary>` dans WebView2 (déjà noté dans PageModsPc, oublié pour Luna) → une section repliable = un bouton `aria-expanded` + zone `hidden`. Relire les pièges déjà écrits dans le code avant un nouvel écran Taodbox.

## Un nom d'état différent entre le cœur et l'interface (21/12/2026, 0.275.0)
Les options proposées par Firehouse n'apparaissaient pas chez Seb : le cœur envoyait l'état `a_propose` (variante
Rust `APropose` en `snake_case`), et l'interface attendait `a_proposer`. Les tests passaient des deux côtés, parce que
chacun utilisait SON nom (fixtures TypeScript écrites à la main). Toute valeur de texte qui traverse de Rust vers
l'interface (énumération, état) a un test Rust qui relit le type de `src/lib/api.ts` et compare les noms sérialisés
(modèle : `les_etats_envoyes_sont_ceux_de_l_interface`, options_lancement.rs).

## Steam n'écrit jamais le bit « vérification » dans l'appmanifest (30/12/2026, essai KH)
Relu toutes les 2 s pendant toute une vérification des fichiers : `StateFlags` est resté à "4". Le fichier n'a été
réécrit qu'à la fin. Le suivi de Frogtend, fondé sur ce bit, n'a donc rien vu, et Seb a dû passer par « Confirmer
quand même ». La source fiable est `<Steam>\logs\content_log.txt` : « Start validating appID X », puis
« scheduler finished : removed from schedule (result No Error…) ». À faire en 0.294.0. Avant de suivre l'état d'un
programme tiers, mesurer ce qu'il écrit vraiment pendant l'opération.
