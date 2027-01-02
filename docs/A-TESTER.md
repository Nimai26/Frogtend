# À tester par Seb à son retour

> Tenu à jour au fil du travail. Chaque ligne dit **quoi faire** et **ce qu'on doit voir**. Coche (`[x]`) ce qui
> marche ; pour ce qui ne marche pas, un mot ou une capture suffit.

> ⏸ Séance du 29/10 arrêtée (batterie de la manette) : bouton Xbox fait ; REPRENDRE aux triches (0.141.0), étape
> « fiche de Super Mario World ▸ 🎯 Triches et mods ».

## 🧹 Moins d'avertissements, Steam, GOG (0.294.0) — une étape à la fois

- [ ] 1. 🛒 Boutiques ▸ bloc GOG : le jeu offert du moment (s'il y en a un) a « 🎁 Récupérer » SOUS sa carte ; plus de
      bouton dans la tête du bloc. Sans jeu offert : « pas de jeu offert GOG en ce moment », aucun bouton. Un jeu déjà
      pris (après un Récupérer) : « ✅ Dans ta bibliothèque ». Même chose dans Taodbox ▸ 🛒 Boutiques.
- [ ] 2. 🛒 Boutiques ▸ Epic : quand tous les jeux offerts sont « ✅ Dans ta bibliothèque », « 🎁 Tout obtenir » n'est
      plus vert (il reste cliquable). Même chose dans Taodbox.
- [ ] 3. KH ▸ Triches et mods ▸ Kingdom Hearts II Final Mix ▸ 📦 Packs : la ligne « ⭐ Conseillé (admins) » porte
      « 📦 Installer les deux » (ne pas cliquer) ; sa fiche (panneau de droite) propose « 📦 Installer ce pack seul ».
- [ ] 4. (Plus tard, avec l'agent.) Cheat Engine sur un jeu dont Frogtend ne sait pas s'il se joue en ligne : plus de
      fenêtre « ⚠ Risque de bannissement », une note ℹ en bas de l'écran.
- [ ] 5. (Au prochain patch KH.) « 🛠 Vérifier avec Steam » : « ⏳ Steam vérifie… » puis « ✅ Steam a fini » tout seul,
      sans attendre 10 minutes. L'agent vérifie le journal.
- [ ] 6. (Au prochain mod gardé de sorte archive posé.) « 🗑 Retirer » sur sa carte dans « 📦 Gardés par Firehouse ».

## 🔧 Scripts KH, « Installer les deux », abris (0.293.0) — une étape à la fois

- [x] 1. KH II ▸ Gardés par Firehouse ▸ « 100% Drop Rate » ▸ Installer : l'accord annonce LuaBackend ; après le oui,
      le script s'installe (plus de « prochaine version »), sans fenêtre « un abri vient d'être fait ». L'agent vérifie
      lui-même les fichiers posés.
      ❌ en 0.293.0 : « un script du même nom est déjà là » (le sien, identique) — LuaBackend posé quand même.
      0.293.1 : un script identique est repris tel quel ; à refaire.
      ✅ 31/12 (Seb, 0.293.1) : « est installé », script adopté sans rien écrire. Essai KH complet vérifié par
      l'agent (empreintes) : patch FixSoraCrownSteam posé puis retiré (12 fichiers kh2 identiques à l'origine),
      script retiré (le fichier de Seb reste), MP Cost Reduction retiré (0 fichier), LuaBackend retiré (racine du jeu
      identique à avant l'essai). Défauts vus : le suivi de la vérification Steam ne voit jamais la fin (repli des
      10 min) ; pas de « Retirer » sur la carte d'un gardé posé de sorte archive (il est dans 🧩 Installés).
- [x] 2. KH II ▸ Packs : « ⭐ Conseillé (admins) » montre « 📦 Installer les deux ».
      ✅ 31/12 (Seb) : présent dans le panneau de droite une fois le pack choisi ; à mettre aussi sur sa ligne (0.294.0).

## 🧭 Gardés repliés et moins d'avertissements (0.292.0) — une étape à la fois

- [x] 1. KH ▸ 🎯 Triches et mods ▸ Kingdom Hearts II Final Mix ▸ Trouver des mods : « 📦 Gardés par Firehouse (19) ▾ »
      tient sur une ligne, les filtres Recommandés / Essentiels / Tous juste en dessous. Un clic la déplie ; dans
      Taodbox, A la déplie et B (la sélection dedans) la replie, la sélection revient sur la ligne.
      ✅ 30/12 (Seb, 0.292.0) : une ligne, filtres juste dessous ; « idem Taodbox ».
- [ ] 2. Un mod d'un jeu de boutique dont Firehouse ne sait rien (ou KH avant son correctif) : « ⬇ Installer » ouvre
      directement l'accord, avec la ligne « ℹ Frogtend ne sait pas si ce jeu se joue en ligne… » ; aucune fenêtre
      « ⚠ Risque de bannissement » avant. Répondre Annuler.
- [ ] 3. (Besoin 97, Firehouse 4.160.0.) KH II Final Mix ▸ Trouver des mods ▸ 📦 Packs ▸ « ⭐ Conseillé (admins) » :
      la phrase « 📦 Il complète « ⭐ Conseillé » » et le bouton « 📦 Installer les deux ». Un clic : si deux mods ne
      vont pas ensemble, la fenêtre « ⚖ Deux mods ne vont pas ensemble » nomme les deux et la raison ; choisis-en un.
      Puis UN accord « 📦 Installer « … » et « … » ? » avec la taille totale → réponds Annuler (rien ne se télécharge).
      Même chose dans Taodbox (croix, A ; B annule).
- [x] 4. 🛒 Boutiques ▸ GOG ▸ « 🎁 Récupérer » (Anna's Quest, si encore offert) : la page reste cachée, le jeu est
      ajouté (« 🎁 1 jeu récupéré »), sans page d'accueil de GOG ouverte. (Ton compte : c'est toi qui cliques.)
      ✅ 30/12 17:40 (Seb, 0.292.0) : « un jeu récupéré » (journal : 1 obtenu, état faite). Remarque UI de Seb : le bouton
      « Récupérer » est loin du jeu (tout à droite) → sous la carte du jeu, et la carte dit ensuite « ✅ Dans ta bibliothèque » (PLAN).
      ❌ Bouton « Installer les deux » absent : Firehouse sert `complete: null` sur conseille_admin (KH2) → signalé.

## 🧩 Patchs KH et scripts (0.291.0) — essai AVEC l'agent, quand KH sera réinstallé et les outils ouverts

- [ ] 1. KH II Final Mix ▸ 📦 Gardés par Firehouse : seules les sortes ouvertes ont un bouton. Ouvre l'accord de
  « Texture HD KH2 » : taille, place, durée → refuse.
- [ ] 2. Accepte : la langue est demandée une fois, puis la vérification Steam (Frogtend la suit et passe seul à la
  suite). Puis la pose (⏳). Lance le jeu à la main : les textures sont là, tes parties aussi.
- [ ] 3. Un script `.lua` : « à activer » tant que LuaBackend manque ; avec LuaBackend, il marche en jeu.
- [ ] 4. Un 2ᵉ patch, puis retire les deux un par un : après le dernier, Steam « Vérifier » ne trouve rien à réparer.
- À relever ensemble : ce que Steam écrit pendant une vérification (StateFlags), la forme des restes de
  KHPCPatchManager, et le contenu de `Image\en\backup\` s'il existe déjà chez toi.
- [ ] 5. (Besoin 96, Firehouse 4.159.0.) Après l'étape 2 avec la vérification Steam VUE jusqu'au bout : l'agent lit au
  journal « empreintes d'origine reçues par Firehouse (nouvelle) » ; puis, sur un 2ᵉ PC (ou après avoir retiré la
  ligne de test, avec l'agent), un patch KH2 : la fenêtre « 🔎 Fichiers d'origine » puis « Fichiers d'origine reconnus
  par Firehouse : pas besoin de vérifier l'intégrité », sans passer par Steam. Avec le repli des 10 minutes : envoyé
  « aucune » (jamais une référence).

## 📦 Mods gardés par Firehouse (0.290.0) — une étape à la fois

- [x] 1. KH 1.5+2.5 ▸ 🎯 Triches et mods ▸ choisis « Kingdom Hearts II Final Mix » ▸ Recommandés. On doit voir
  « 📦 Gardés par Firehouse (18) » : deux lignes « MP Cost Reduction », les patchs et scripts avec « 🕓 … » sans
  bouton, « Texture HD KH2 » à 5,1 Go.
      ✅ 30/12 (Seb) : 19 gardés (un de plus chez Firehouse), deux MP Cost Reduction, Texture HD KH2 5,1 Go, patchs « 🕓 ».
      Remarque de Seb : la section est AU-DESSUS des filtres (Recommandés tout en bas) → repliée par défaut (PLAN, 30/12).
- [x] 2. « MP Cost Reduction » (Archive 1.1) : « 📦 Installer » grisé avec la raison ; « ⬆ Prendre la nouvelle
  version » ouvre l'accord du mod Nexus 269 → réponds Annuler : rien ne doit se télécharger.
      ✅ 30/12 (Seb) : accord du mod Nexus (576 o, parties à l'abri), Annuler → rien téléchargé. « Installer » pas grisé : plan prêt chez Firehouse
      entre-temps (normal). ❌ Avant l'accord, « ⚠ Risque de bannissement » à tort (anti-triche KH inconnu chez Firehouse) → Firehouse 4.160.1 + fenêtre retirée quand on ne sait pas (0.292.0).
- [x] 3. Même chose dans Taodbox à la manette (croix, A ouvre l'accord, B annule).
      ✅ 30/12 (Seb) : « C'est tout bon » ; le focus revient sur « ⬆ Prendre la nouvelle version ».
- [x] 4. 🛒 Boutiques, un jeu Epic à prendre : « Obtenir » → la sélection passe au suivant (ou à « Tout obtenir »).
  Même essai à la manette dans Taodbox.
      ⏸ 30/12 (Seb) : aucun jeu Epic à prendre (The Survivalists déjà obtenu) → à refaire après 17 h (Mystery Game 15).
      Vu : « 🎁 Tout obtenir » reste vert alors qu'il n'y a rien à prendre (à regarder).
      ✅ 30/12 17:10 (Seb, bureau) : Another Crab's Treasure obtenu, « ça a fonctionné ». Manette : à refaire au prochain jeu Epic (31/12 17 h).
- [ ] 5. (si la page Prime ou Boutiques est encore coupée à gauche) : dis-le-moi tout de suite, on mesure ensemble
  pendant que tu l'as sous les yeux.

## 🎮 Collections Kingdom Hearts (0.289.0) — une étape à la fois

- [x] 1. Fiche **Kingdom Hearts HD 1.5+2.5 ReMIX** ▸ 🎯 Triches et mods, au bureau. On doit voir seulement
  « 🎮 Quel jeu de la collection ? » et quatre boutons, aucun enfoncé, aucune liste. Choisis Final Mix : ses mods
  s'affichent (peut-être aucun pour l'instant).
      ✅ 30/12 (Seb, 0.291.0, carte Steam) : la question et 4 boutons ; Final Mix montre ses 4 mods gardés par Firehouse.
      ❌ d'abord : carte Steam non reliée (Firehouse ne lisait pas son rapprochement des bibliothèques PC) → corrigé côté Firehouse (4.159.1), pour tous les jeux.
- [x] 2. Même page dans **Taodbox** : la croix passe d'un jeu à l'autre, A choisit. Passe à KH II Final Mix : les
  onglets Installés et Packs se relisent pour ce jeu.
      ✅ 30/12 (Seb) : « ça fonctionne bien » (choix repris du bureau, KH II choisi à la manette). Question de Seb sur le pack admin → PLAN.
- [x] 3. Ferme puis rouvre Frogtend : ton choix revient. Un autre profil a de nouveau la question.
      ✅ 30/12 (Seb) : « Oui c'est bon » (choix revenu après réouverture).
- [x] 4. Un jeu simple (Arkham Knight) : aucune question, tout comme avant.
      ✅ 30/12 (Seb, 0.291.0) : Installés, Trouver des mods (pack conseillé Steam, 2 597 mods), Packs, Triches ; aucune question.

## 🧰 BodySlide et UE4SS (0.288.0) — essai AVEC l'agent, quand Firehouse les aura ouverts
- [ ] 1. (Firehouse ouvre `bodyslide` et `ue4ss_palworld` pour l'essai.) Skyrim SE : poser un mod de corps (CBBE)
      puis une tenue qui demande BodySlide : l'accord annonce la fenêtre BodySlide, la durée maximale, la place des
      copies ; dire oui ; une fenêtre BodySlide s'ouvre puis se ferme ; le mod est « installé » (pas « à activer »).
      L'agent lit le journal (codes seulement) et Log_BS.txt.
- [ ] 2. Retirer la tenue : les .nif d'avant reviennent (l'agent compare les empreintes).
- [ ] 3. Palworld : poser un mod qui exige UE4SS : UE4SS s'installe dans Pal/Binaries/Win64 ; le mod marche en jeu.

## 🛒 Une carte par boutique (0.287.0) — une étape à la fois
- [x] 1. Mettre à jour Frogtend, ouvrir 🛒 Boutiques : une carte par boutique, dans l'ordre Epic Games, PlayStation
      Plus, Amazon Prime, Steam, GOG, puis « Mes jeux installés ». Rien ne déborde à gauche.
      ✅ 29/12 20:00 (Seb). Les jeux PS Plus ajoutés AVANT la 0.287.0 restent « Ajouter » (jamais enregistrés) : un
      clic sur « Ajouter » de chacun les enregistre (étape 2).
- [x] 2. PS Plus : cliquer « 🎮 Ajouter » sous Amnesia : « déjà dans ta bibliothèque » ; fermer et rouvrir Frogtend :
      Amnesia et Dragon Ball restent « ✅ Dans ta bibliothèque ».
      ✅ 29/12 (Seb) : « rien de nouveau, déjà dans ta bibliothèque » ; profil : psplusBiblio = 2 jeux ; gardés après
      fermeture et réouverture.
- [x] 3. Taodbox (manette) : « 🛒 Boutiques » dans la barre ; les cartes Epic, PS Plus, Amazon Prime, GOG ; la croix
      atteint chaque bouton et chaque case ; « 🎁 Voir les offres Prime » ouvre la page Prime, B revient sur ce bouton,
      B encore revient sur « 🛒 Boutiques » de la barre.
      ✅ 29/12 (Seb) : « Tout fonctionne ».
- [x] 4. Taodbox : cocher puis décocher « tout seul » d'Epic à la manette ; au bureau, la case a suivi.
      ❌ 29/12 (Seb) : A ne changeait pas la case (il envoyait Entrée) → corrigé en 0.287.1 : refaire cette étape.
      ✅ 29/12 (Seb, 0.287.1) : A coche et décoche ; au bureau, la case a suivi.

## 🎁 Jeux offerts servis par Firehouse (0.286.0) — une étape à la fois
- [x] 1. Mettre à jour Frogtend, ouvrir 🛒 Boutiques : Epic montre le jeu offert du jour (ou « Pas de jeu offert Epic
      en ce moment ») et, à part, « À venir » (jeu mystère) ; PS Plus montre les jeux du mois avec leur jaquette.
      ✅ 29/12 : The Survivalists + « À venir » Mystery Game 15 ; PS Plus Tony Hawk 3+4, Dragon Ball Xenoverse 2, Amnesia.
- [x] 2. PS Plus : cliquer « 🎮 Ajouter » sous UN jeu (connecté à PlayStation) : la carte dit « ✅ Dans ta
      bibliothèque » ; l'agent vérifie au journal qu'une seule fiche a été ouverte.
      ✅ 29/12 18:51 (après connexion PlayStation) : « ajoutes: 1, vus: 1 ». ❌ d'abord : « Connecté » à tort sans
      connexion (barre du Store dessinée tard) → corrigé en 0.286.1.
      ✅ 0.286.1 (29/12 19:00) : Dragon Ball ajouté (« 1 jeu ajouté ») ; Seb a vérifié sur son compte PlayStation :
      les jeux y sont. ❌ Amnesia redevenu « Ajouter » après la mise à jour (état en mémoire seulement) → gardé dans
      le profil dans la version suivante (3110ef7).
- [x] 3. Bloc Amazon Prime : la question « Partager avec Firehouse… » ; répondre « Oui, partager », puis « 🔄 Relire » :
      l'agent vérifie au journal l'envoi (nombres seulement) et Firehouse ce qu'il a gardé.
      ✅ 29/12 18:53 : « 6 offre(s) envoyée(s), HTTP 200 (6 reçues, 6 gardées) » ; relecture 20 s après : pas d'envoi (heure).
      NB : « 🔄 Relire » est sur la page « 🎁 Voir les offres », pas dans le bloc.

## 🔑 Epic : le clic automatique pour de vrai (0.285.0) — une étape à la fois
- [ ] 1. Mettre à jour Frogtend, case « Les obtenir tout seul » d'Epic cochée, Frogtend ouvert au bureau sans jouer.
      À la prochaine expiration d'Epic (~8 h après la dernière confirmation) : AUCUNE fenêtre, aucun message ; le bloc
      Epic redevient « Connecté » avec la ligne grise « … Frogtend l'a fait tout seul ». L'agent lit au journal
      « confirmation Epic … » (et, si « Sign in » a servi, « où doc/shadow »).
- [ ] 2. Si ça n'a pas marché : un seul message clair (« … ne t'a pas reconnecté … » ou « page … pas celle que Frogtend
      connaît ») et « Confirmer mon compte Epic » ; le dire à l'agent.

## 🔑 Epic : relevé de la vraie page de confirmation (0.284.0) — une étape à la fois
- [x] 1. Mettre à jour Frogtend, laisser la case « Les obtenir tout seul » d'Epic cochée et Frogtend ouvert au
      bureau. À la prochaine expiration d'Epic (~8 h après la dernière confirmation) : le message « Epic demande de
      confirmer ton compte… il n'a rien touché » (voulu : aucun clic dans cette version) ; puis « Confirmer mon compte
      Epic ». L'agent lit au journal « structure de la confirmation Epic … » (codes seulement) pour la 0.285.0.
      ✅ 29/12 14:07 : structure relevée (12 nœuds) : la carte est un div role=button à 3 enfants, chevron en IMG
      (pas svg) → 0.285.0.

## 🎮 Steam : la mise à jour des jeux remarche (0.283.0) — une étape à la fois
- [x] 1. Mettre à jour Frogtend, puis 🛒 Boutiques ▸ « 🔄 Mettre à jour mes jeux Steam » : plus de ligne orange
      « Steam a changé sa page » ; le nombre de jeux Steam s'affiche (l'agent lit au journal « jeton lu (cookie) » ou
      le code d'échec : `liste-refusee` = Steam refuse ce laissez-passer → plan B).
      ✅ 27/12 : « jeton lu (cookie) », 142 jeux lus, ligne verte.
- [x] 2. Le lendemain (plus de 24 h après), ouvrir Frogtend : la mise à jour Steam marche encore toute seule.
      ✅ 28/12 15:08 (21 h après, au redémarrage de la 0.284.0) : « jeton lu (cookie) », 142 jeux, tout seul.

## 🔑 Epic : confirmation automatique du compte (0.282.0) — une étape à la fois
- [x] 1. Mettre à jour Frogtend ; laisser la case « Les obtenir tout seul » d'Epic cochée ; 🛒 Boutiques : le texte
      de la case dit que Frogtend confirme aussi le compte tout seul.
- [ ] 2. À la prochaine expiration d'Epic (~8 h après la dernière connexion), Frogtend ouvert au bureau, sans jouer :
      aucune fenêtre ne s'affiche ; l'agent lit au journal « confirmation Epic … » (le résultat) ; si c'est réussi,
      le bloc Epic dit « Connecté » avec la ligne grise « Epic a demandé de confirmer ton compte … : Frogtend l'a
      fait tout seul. », sans message.
- [x] 3. Si ça n'a pas marché : un seul message qui reste jusqu'à ce qu'on le ferme, et le bouton « Confirmer mon
      compte Epic » ; le dire à l'agent, qui lira le relevé (codes seulement) pour corriger.
      ✅ 27/12 18:51 : message juste (« … pas celle que Frogtend connaît : il n'a rien touché … »), rien cliqué ;
      relevé : page à /id/login/switch-account (même page visuelle, dit Seb), 0 carte reconnue → 0.284.0 (relevé de
      structure). Confirmation manuelle faite à 19:02 (connecté). Étape 2 à refaire après la 0.285.0.

## 🔑 Epic : état honnête et « Confirmer mon compte Epic » (0.281.0) — une étape à la fois
- [x] 1. Mettre à jour, ouvrir 🛒 Boutiques sans se reconnecter à Epic : le bloc Epic dit que la connexion a expiré et
      montre « 🔑 Confirmer mon compte Epic » (étiquette orange), « Changer de compte » caché ; une capture.
      ✅ 27/12 (capture de Seb) : étiquette « Epic demande une confirmation », phrase d'avertissement, bouton
      « Confirmer mon compte Epic », « Changer de compte » caché ; page plus coupée à gauche à cette taille de fenêtre.
- [x] 2. Cliquer « 🔑 Confirmer mon compte Epic » : la page d'Epic s'ouvre ; cliquer « Continuer » (sans mot de passe,
      normalement) ; Frogtend affiche « Connecté ». Si la case « Les obtenir tout seul » est cochée, le jeu offert de
      la semaine est récupéré ~2 min après (l'agent le lit au journal).
      ✅ 27/12 : la page d'Epic n'est PAS « Confirmez votre compte / Continuer » mais « Ravis de vous retrouver » :
      une carte du compte retenu (avec une flèche), « Utiliser un autre compte », « Gérer les comptes ». Un clic sur
      la carte → connecté sans mot de passe ; Frogtend dit « Connecté » ; journal : épisode du relevé rendu (connexion
      prouvée), puis passage Epic 105 s après (« Deja » : UNBEATABLE déjà possédé).
- [ ] 3. Pendant la vérification à l'ouverture de 🛒 Boutiques, cliquer « Obtenir » : le bouton dit « ⏳ Vérification
      du compte… » puis « En cours… » ; aucune fenêtre ne clignote.
- [x] 4. Le lendemain d'une expiration (Frogtend ouvert, case cochée, au bureau) : l'agent lit au journal une ligne
      « relevé de la confirmation Epic (profil …) : … » ; aucune fenêtre ne s'est montrée. Ce relevé sert à coder le
      clic automatique (0.282.0).
      ✅ 27/12 09:16 (case cochée, 2e redémarrage) : relevé fait, rien de montré : hôte www, chemin id_login (PAS
      /id/login/switch-account), requête oui, boutons « Continuer » 0, défis aucun, langue fr, stable en 1688 ms.
      Au 1er redémarrage il avait été sauté : Epic n'était pas encore « en pause » (case décochée jusque-là) ; le
      passage « Connexion » de 09:11 l'a mis en pause, le relevé est parti au tour suivant.

## ⏱ Passages automatiques jamais pendant une partie (0.280.0, lot LU2b-4a) — une étape à la fois
- [x] 1. Mettre à jour et ouvrir Frogtend : 🛒 Boutiques, les textes d'Epic, PS Plus et GOG disent « quand Frogtend est
      ouvert ; jamais pendant une partie ni dans Taodbox ». Les passages cochés partent toujours ~10 s après l'ouverture
      (l'agent le lit au journal).
      ✅ 26/12 (capture de Seb) : textes d'Epic et PS Plus justes ; le bloc Epic dit honnêtement « Se connecter à
      Epic » (journal 20:19 : « pas connecté », Se souvenir de moi présent), mais AUCUNE phrase d'expiration ni de
      pause → cause trouvée, corrigée en 0.281.0 ; le texte « sa page s'ouvre » est faux, retiré en 0.281.0.
- [ ] 2. Lancer un jeu par Frogtend et le laisser ouvert plus de 30 min : aucune fenêtre de boutique ne s'ouvre ni ne
      passe devant le jeu ; à la sortie du jeu, un message éventuel commence par « Pendant ta partie : ».
- [ ] 3. Lancer un jeu en plein écran HORS de Frogtend (Steam, Epic) : même chose (l'agent lit au journal le motif
      « plein_ecran » ; à essayer aussi avec un jeu en fenêtre sans bordure, puis un jeu Game Pass).
- [ ] 4. Démarrer Frogtend dans Taodbox : rien ne part tant qu'on est au canapé ; en revenant au bureau, les passages dus
      partent environ 2 min après.
- [ ] 5. (si un compte est déconnecté) Aucune page de connexion ne s'ouvre seule : un message une fois, une phrase dans
      le bloc de la boutique ; après reconnexion, les passages reprennent.

## 🎁 « Tout prendre » des offres Amazon Prime (0.279.0, lot LU2b-2) — une étape à la fois
- [x] 1. 🛒 Boutiques ▸ 🎁 Voir les offres ▸ « 🎁 Tout prendre » : s'il n'y a rien à prendre, une phrase le dit (et
      compte les offres GOG / Epic à relier) ; sinon une fenêtre annonce combien de jeux et combien de minutes.
      « Annuler » d'abord : rien ne part.
- [ ] 2. (dès qu'une nouvelle offre Amazon ou Epic arrive) Oui : la progression « 1 sur N » s'affiche, le bouton devient
      « ⏹ Arrêter » ; à la fin, un bilan court en message et le détail sur la page. L'agent lit au journal le résultat
      (et, pour une offre Epic, l'étape de la relecture de la fiche).
- [ ] 3. (au canapé) Même chose dans Taodbox ▸ offres Amazon : la fenêtre d'annonce se pilote à la manette.

## 🔎 Trace de la connexion Epic (0.278.1) — une étape à la fois
- [x] 1. Mettre à jour, ouvrir 🛒 Boutiques (l'agent lit la ligne « vérification du compte Epic … [cookies Epic : …] »).
- [x] 2. Se connecter à Epic par « Se connecter à Epic » en cochant « Se souvenir de moi » ; rouvrir 🛒 Boutiques
      (nouvelle ligne au journal, connecté).
- [ ] 3. Le lendemain : rouvrir 🛒 Boutiques ; l'agent compare les repères présents la veille et le lendemain.

## 🔑 Connexion Epic retenue ou non (0.278.0, lot LU2b-1) — une étape à la fois
- [ ] 1. 🛒 Boutiques, bloc Epic : « ✅ Connecté à Epic » SANS phrase « ⚠ … quelques heures » (ta connexion du 22/12
      a la case cochée). L'agent lit au journal « Se souvenir de moi : présent ».
- [ ] 2. (seulement si la phrase ⚠ apparaît) « 🔑 Me reconnecter » : une fenêtre de Frogtend demande ton accord
      (« Annuler » d'abord : rien ne change), puis oui : la page de connexion d'Epic s'ouvre AVEC le formulaire et la
      case « Se souvenir de moi » ; un message reste affiché pendant la connexion.
- [ ] 3. (si l'étape 2 a eu lieu) Connexion faite, case cochée : la phrase ⚠ disparaît ; tes autres boutiques
      (Steam, GOG, Amazon) sont toujours connectées.

## 🔑 Connexion Epic qui se perd (étude du 22/12) — une étape à la fois
- [x] 1. (22/12 vers 17:25 : reconnecté par adresse + mot de passe Epic, « Se souvenir de moi » cochée, code reçu par SMS
      demandé par Epic ; journal 17:26 « vérification du compte Epic : connecté ») Se reconnecter sans Google.
- [ ] 2. Le 23/12 au soir ou plus tard (plus de 24 h après) : rouvrir Frogtend ; l'agent lit « vérification du compte Epic »
      dans le journal. « connecté » = cause confirmée (connexion Google non retenue).

## 🦇 Essai du savoir d'Arkham Knight pour Firehouse (avenant 1.78, « dossier_englobant ») — une étape à la fois
Contexte (22/12) : Seb confie l'essai à Frogtend ; copie STEAM dans D:\LaunchBox\Games\Steam\steamapps\common\Batman Arkham
Knight (carte -4164761619595859). Déjà présent avant l'essai, à NE PAS écraser sans le dire : un ReShade dans Binaries\Win64
(dxgi.dll, ReShade.ini, ReShadePreset.ini, reshade-shaders) ; le dossier DLC\356474\ existe (Content\).
- [x] 1. (22/12 : trouvé par Seb) Batman: Arkham Knight ▸ 🎯 Triches et mods ▸ Trouver des mods : trouver un mod de costume (« Earth 2 Dark Knight
      Skin », mod 55, ou « The Batman 2022 New Suit Slot », mod 787).
- [x] 2. (22/12 : Earth 2 Dark Knight Skin, « 8 fichiers ajoutés, 0 remplacé » ; relu : DLC\356474\Earth2Suit\BmGame\Config\BmGame.ini + 7 fichiers dans BmGame\CookedPCConsole, rien ailleurs) L'installer (accord de téléchargement) : Frogtend le pose dans DLC\356474\<NomDuDossier>\… (relu par l'agent).
- [x] 3. (22/12 : costume Earth 2 vu en jeu par Seb) Lancer le jeu : le costume est proposé.
- [ ] 4. (REPORTÉ par Seb le 22/12 : son ReShade actuel reste tel quel) (selon le savoir) un mod ReShade (AGIAK, mod 33) : dxgi.dll / reshade-shaders dans Binaries\Win64 — l'existant doit
      être mis de côté et dit, jamais écrasé en silence.
- [ ] 5. (plus tard) (si un mod en livre un) BmGame\Config\BmInput.ini à la racine du jeu, pas dans le DLC.
Retour à Firehouse : réussi / destination fausse / plante.

## 🔧 Réglages conseillés (0.277.0, lot ZR2) — une étape à la fois
- [x] 1. (22/12, 0.277.2 : entrée « 1 conseillé », les 2 réglages en français, ⭐ conseillé / au choix, source PCGamingWiki ; en 0.277.0 l'entrée manquait : fiche de boutique servie sans réglage → contournement 0.277.2 + Firehouse 4.123.2) Fiche de Skyrim Special Edition (ta copie Epic) ▸ ⚙ Gérer le jeu : l'entrée « 🔧 Réglages conseillés » est là
      (« 1 conseillé » ou proche). Elle ouvre une fenêtre avec « Passer les vidéos d'introduction » (⭐ conseillé) et
      « Ne pas mettre le jeu en pause… » (au choix), en français, avec leurs effets.
- [x] 2. (22/12, 0.277.2 : accord conforme, détail exact ; après Annuler, Skyrim.ini inchangé — 1858 octets, date du 05/12, aucune des deux lignes — et aucun rangement créé) « ✅ Appliquer des réglages… » ▸ une fenêtre d'accord à cases, la sélection sur « Annuler » ; « 📋 Voir le détail » dit
      Skyrim.ini (Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC), sIntroSequence : absente → 0. Annuler
      d'abord : rien n'est changé.
- [x] 3. (22/12, 0.277.2 : « 1 réglage appliqué, 1 laissé de côté » ; Skyrim.ini relu : une seule ligne sIntroSequence=0 ajoutée sous [General], CRLF gardé, reste identique ; copie d'avant rangée ; vidéos du début disparues en jeu) Appliquer le réglage conseillé, puis lancer Skyrim : les vidéos du début ne passent plus.
- [x] 4. (22/12, 0.277.2 : « Remettre comme avant » ; Skyrim.ini relu IDENTIQUE à l'octet près à la copie d'avant, 1858 octets) Revenir dans la fenêtre : le réglage est « appliqué » ; « ↩ Remettre comme avant » ▸ relancer Skyrim : les
      vidéos reviennent.
- [x] 5. (22/12, 0.277.2 : « Désactiver l'anti-aliasing TAA », au choix, source PCGamingWiki, « vérifié sur GOG v1.04 » ; rien appliqué) Cyberpunk 2077 ▸ ⚙ Gérer ▸ 🔧 : « Couper l'anticrénelage TAA » au choix (non coché d'avance). Rien à
      appliquer si tu n'en veux pas.
- [x] 6. (22/12, 0.277.2 : « nickel », tout à la manette) Au canapé (Taodbox), sur Skyrim : Ⓨ ▸ « 🔧 Réglages conseillés » s'ouvre et se manie à la manette.

## ⚡ Listes de mods non retéléchargées (0.276.0, lot ZR1-f2) — une étape à la fois
- [x] 1. (22/12, 0.276.0 : liste revenue, rapide. La ligne « liste du JJ/MM à HHhMM » n'apparaît que PENDANT une
      relecture ou si Firehouse ne répond pas : avec « rien n'a changé », elle s'efface aussitôt — l'étape la promettait à tort)
      Cyberpunk 2077 ▸ 🎯 Triches et mods ▸ Trouver des mods : la liste s'affiche comme avant. Ferme, attends une
      minute, rouvre : la même liste revient, vite.
- [—] 2. (22/12 : pas essayable, un seul profil sur le PC de Seb ; couvert par les tests) Change de joueur (un autre profil), puis reviens au tien : chacun voit sa propre liste, rien d'un autre.

## ⌨ Options de lancement proposées par Firehouse (0.275.0, lot ZR1-f1) — une étape à la fois
- [x] 1. (21/12, 0.275.1 : entrée et bouton « ✅ Ajouter au lancement… » vus sans mode avancé ; 0.275.0 : entrée absente sans mode avancé ; avec, les 2 options visibles mais SANS bouton « Ajouter » : nom d'état différent entre cœur et interface → 0.275.1) Fiche de Cyberpunk 2077 (ou d'Age of Empires IV) ▸ ⚙ Gérer le jeu : l'entrée « ⌨ Options de lancement » est
      là, même sans mode avancé. Elle ouvre la fenêtre avec la partie « Proposées par Firehouse » : titre en
      français, à quoi ça sert, ce qu'on perd, et « ⭐ conseillée » ou « au choix » écrit en mots.
- [x] 2. (21/12, 0.275.1, copie GOG de Cyberpunk : accord à cases, conseillée cochée d'avance, sélection sur Annuler ; Annuler n'ajoute rien) Si ta copie est Epic ou Steam : les options sont en gris avec la raison, sans bouton pour les ajouter. Si
      c'est une copie GOG ou installée par Frogtend : « ✅ Ajouter au lancement… » ▸ une fenêtre d'accord à cases ;
      la sélection arrive sur « Annuler », pas sur « Ajouter ».
- [x] 3. (21/12, 0.275.1 : -skipStartScreen posée « proposée par Firehouse », -modded « laissée de côté » ; Cyberpunk lancé directement au menu, ligne relue : « bin\x64\Cyberpunk2077.exe -skipStartScreen ») Annuler : rien n'est ajouté. Recommence, coche une option, valide : elle apparaît dans la liste, « posée par
      Firehouse ». ▶ Jouer : le jeu démarre avec elle.
- [—] 4. (21/12 : PAS ESSAYABLE aujourd'hui — le seul « mod » servi avec options_liees, « Bypass REDlauncher or GOG Galaxy », est une consigne PCGamingWiki SANS fichier (fichiers: []), donc sans bouton Installer ; Frogtend lance déjà Cyberpunk sans le lanceur. À reprendre quand Firehouse servira un vrai mod à fichier avec options_liees ; couvert par les tests) Dans un mod qui demande une option (Cyberpunk : « Bypass REDlauncher or GOG Galaxy ») : l'accord du mod
      montre aussi l'option, avec une case, et ce qu'elle fait perdre. La sélection est sur « Annuler ».
- [x] 5. (21/12, 0.275.1 : défilement au stick droit, sélection sur Fermer, accord et cases à la manette, Seb : « c'est tout bon ») Au canapé : Ⓨ sur le jeu ▸ ⚙ ▸ ⌨ Options de lancement : la partie « Proposées par Firehouse » se lit en
      entier au stick droit, et l'accord se fait à la manette.
- [x] 6. (21/12, 0.275.1 : SkyrimSE.exe retenu ; envoi de 20:04 ; Firehouse a reçu version_exe 1.7.104.0, plus de 1.0.0.0) Ouvre une fois « Trouver des mods » de Skyrim SE (Epic). Après la synchronisation suivante, la version de Skyrim SE (Epic) que voit Firehouse est 1.7.104.0 (je
      peux le demander à Firehouse).

## 🎁 Récupérer une offre Amazon Prime (0.274.0, lot LU2a) — une étape à la fois
- [x] 1. (20/12 ; « Epic ? » et « 🎁 Récupérer » vus sur The Coma 2B ; aucune offre GOG à récupérer ce mois-ci, « bientôt » non vu) « 🎁 Voir les offres » ▸ 🔄 Relire : chaque carte a sa pastille devinée en pointillés (« Epic ? », « GOG ? »,
      « Amazon ? ») ; The Coma 2B a « 🎁 Récupérer » ; une offre GOG ou Legacy dit « bientôt » (un message au clic).
- [~] 2. (20/12, 0.274.0 : « Frogtend ne reconnaît pas la page de cette offre : rien n'a été récupéré » ; relevé : lecture epic / à récupérer / relié, clic REFUSÉ par un garde-fou du script, cause non gardée → 0.274.1 la note ; 21/12, 0.274.1 : même message, relevé « refus-pas-unique » = plusieurs boutons « Obtenir le jeu » sur la page → 0.274.2 dit combien et où ; 21/12, 0.274.2 : deux boutons sûrs sur deux cartes, aucun relié à une autre offre → 0.274.3 clique l'un des deux s'ils portent le titre exact ; 21/12, 0.274.3 : même message, la copie (hors écran) porte le titre exact mais un autre style → 0.274.4 ne compare plus le style ; 21/12, 0.274.4 : même message ; l'agent examine LUI-MÊME la vraie page (accord de Seb, Edge caché sur une copie du profil) : le bon bouton est dans le bloc d'achat, l'autre est une carte de carrousel → 0.274.5 ; The Coma 2B RÉCUPÉRÉ par l'essai de l'agent (fiche rechargée : « Récupéré »). Le parcours complet DANS Frogtend s'essaiera à la prochaine offre Prime) (AVEC moi) « 🎁 Récupérer » sur The Coma 2B : « ⏳ Récupération… » (une minute et demie au plus), puis
      « ✅ Envoyé à Epic » et la carte passe dans « Déjà récupérés » ; ou un message clair si Luna demande autre chose.
      Puis je lis le relevé (sans nom de compte) et tu vérifies dans Epic que le jeu est dans ta bibliothèque.
- [x] 2 bis. (21/12, Seb : « ça a fonctionné ») (0.274.5) Dans Frogtend : « 🎁 Voir les offres » ▸ 🔄 Relire : The Coma 2B passe dans « ✅ Déjà récupérés » ;
      et dans Epic : The Coma 2B: Catacomb est dans ta bibliothèque.
- [ ] 3. Au canapé : « 🎁 Offres Prime » ▸ la pastille et le bouton se voient et se choisissent à la manette ; après une
      récupération, la sélection passe au bouton suivant (ou à « 🔄 Relire »).

## 📦 Offres Amazon Prime : corrections (0.273.1) — une étape à la fois
- [x] 1. (20/12) « 🎁 Voir les offres » ▸ 🔄 Relire : les vignettes sont entières (format large), plus aucune pastille
      « Autre boutique » ; la partie nuage s'appelle « ☁ Offerts ce mois-ci, à jouer en nuage », avec une ligne qui
      annonce le catalogue complet plus tard.
- [x] 2. (20/12) Au canapé : depuis « Arcadia Fallen », la croix vers le bas va sur « ✅ Déjà récupérés (6) » (la page défile) ;
      Ⓐ l'ouvre ; bas entre dans ses cartes ; Ⓑ revient sur « 🎁 Offres Prime ».

## 📦 Les offres Amazon Prime (Luna) dans Frogtend (0.273.0, lot LU1) — une étape à la fois
- [x] 1. (19/12) 🛒 Boutiques : le bloc s'appelle « 📦 Amazon Prime (Luna) » (plus de case « tout seul », plus de « code GOG,
      compte Epic à relier »). Clique « 🎁 Voir les offres » : une page s'ouvre, « ⏳ Frogtend lit les offres sur
      Luna… » (moins d'une minute), SANS que la page d'Amazon s'affiche.
- [~] 2. (19/12 ; 8 jeux sur 8 bien rangés, MAIS boutique « Autre boutique » partout au lieu d'Epic/GOG, et vignettes très rognées) La liste arrive en trois parties : « 🎁 À récupérer » (The Coma 2B), « ☁ À jouer en nuage » (Arcadia
      Fallen), « ✅ Déjà récupérés » repliée. Ouvre-la : il y a AUTANT de jeux que sur la page Luna (Abriss, Space
      Marine, Bloodshed, Werewolf, CLeM, WarBreeds…), avec leur vignette, leur titre et leur boutique (Epic, GOG).
- [x] 3. (19/12) Le bloc des Boutiques dit « ✅ Connecté » et le même nombre de jeux à récupérer que la page. « Récupérer »
      et « 🎁 Tout prendre » sont grisés avec « bientôt ».
- [x] 4. (19/12) Échap : retour aux Boutiques, sélection sur « 🎁 Voir les offres ». Rouvre : la liste s'affiche TOUT DE SUITE
      (gardée), sans nouvelle lecture ; « 🔄 Relire » relance la lecture.
- [~] 5. (19/12 ; BLOQUÉ : impossible de descendre sous la dernière carte « en nuage », ni croix ni sticks → « Déjà récupérés » inatteignable ; corrigé en 0.273.1) Au canapé : « 🎁 Offres Prime » dans la barre du haut ; la page se parcourt à la manette, Ⓐ ouvre « ✅ Déjà
      récupérés », Ⓑ revient sur « 🎁 Offres Prime ».

## ⌨ Options de lancement et 🧪 mode avancé (0.272.0, lots ZR1-d et ZR1-e) — une étape à la fois
- [x] 1. (19/12) ⚙ Réglages ▸ 👤 Mon profil : « 🧪 Mode avancé » est décoché, avec sa phrase. Sur un jeu PC sans option,
      ⚙ Gérer le jeu n'a PAS d'entrée « ⌨ Options de lancement ».
- [—] 2. (19/12, passé par Seb : « on passe cette partie expert ») Coche le mode avancé. Sur un jeu PC installé par Frogtend (un .exe) : ⚙ Gérer ▸ « ⌨ Options de lancement —
      aucune ». La fenêtre explique ce que c'est, le curseur est dans le champ. Tape « -a b » : une erreur, une seule
      fois. Puis « -nomovies » ▸ ➕ Ajouter : la ligne « posée par toi » apparaît.
- [—] 3. (19/12, passé par Seb : « on passe cette partie expert ») ▶ Jouer : le jeu démarre avec l'option (Gestionnaire des tâches ▸ Détails ▸ colonne « Ligne de commande » : «
      -nomovies » à la fin). Si le jeu est protégé contre la triche, la phrase anti-triche s'est affichée avant l'ajout.
- [—] 4. (19/12, passé par Seb : « on passe cette partie expert ») Un jeu Epic ou Steam : la fenêtre dit pourquoi les options ne s'appliquent pas, sans champ.
- [—] 5. (19/12, passé par Seb : « on passe cette partie expert ») Au canapé : Ⓨ sur le jeu ▸ ⚙ ▸ ⌨ Options de lancement : la sélection est sur « ⌨ Écrire à la manette »
      (jamais sur « 🗑 Retirer »). Écris « -DX11 » avec ⇧ Maj : il apparaît dans la liste. Retire-le à la manette : la
      sélection reste dans la fenêtre.
- [—] 6. (19/12, passé par Seb : « on passe cette partie expert ») Au canapé, une recherche de mods : le clavier n'a ni ⇧ Maj ni signes, comme avant.
- [—] 7. (19/12, passé par Seb : « on passe cette partie expert ») Retire « -nomovies », décoche le mode avancé : l'entrée disparaît de ⚙ Gérer.

## ⚡ « Trouver des mods » plus rapide (0.271.0, lot CL) — une étape à la fois
- [x] 1. (18/12, « c'est plus rapide ») Cyberpunk 2077 ▸ 🎯 Triches et mods ▸ 📚 Trouver des mods, une première fois : la liste arrive (plus vite
      qu'avant ?). Pendant que Frogtend vérifie, « ⬇ Installer » est grisé avec « ⏳ Frogtend vérifie comment poser… ».
- [x] 2. (18/12 ; liste tout de suite, ligne de date pas vue : relecture trop rapide) Retour, puis rouvrir : les recommandés s'affichent TOUT DE SUITE avec « 🕘 Liste du JJ/MM à HHhMM… », puis
      la ligne s'efface sans que la liste saute ni que la sélection bouge.
- [x] 3. (18/12) Onglet « Tous » : sans nombre tant qu'il n'a jamais été ouvert ; ouvert, la liste arrive ; sa largeur ne
      saute pas quand le nombre apparaît.
- [x] 4. (18/12) « 📦 Packs » une deuxième fois : les packs s'affichent tout de suite (« 🕘 Les packs vus la dernière fois… »,
      boutons grisés), puis deviennent utilisables.
- [x] 5. (18/12) Au canapé : même chose, la sélection reste sur la ligne quand la liste se met à jour ; un « Installer » grisé
      reste sélectionnable.
- [ ] 6. (facultatif) Réseau coupé puis rouvrir : la liste gardée avec « 📴 … Frogtend réessaie tout seul » ;
      réseau rebranché : elle se met à jour seule en moins d'une minute.

## 🧹 Plus de réglages en anglais (0.270.0, lot ZR1-c) — une étape à la fois
- [x] 1. (18/12) Cyberpunk 2077 ▸ 🎯 Triches et mods ▸ 📚 Trouver des mods : plus de « Bypass REDlauncher or GOG Galaxy » ni de
      « 🔗 Voir la page » ; le lien PCGamingWiki est toujours en bas.
- [ ] 2. Super Mario World ▸ 🎯 Triches et mods : plus la phrase « Les tables Cheat Engine arrivent… », et plus de
      « ? code(s) » (à la place : « 4 codes · … », ou seulement la source).

## 🎯 Une seule page « Triches et mods » (0.269.0, lots TM1 et TM2) — une étape à la fois
- [x] 1. (17/12) Cyberpunk 2077 ▸ ⚙ Gérer le jeu : UNE seule entrée « 🎯 Triches et mods » (plus « 🧩 Mods » ni « 🧰 Triches et
      Cheat Engine »). Elle ouvre la page avec la barre 🧩 Installés · 📚 Trouver des mods · 📦 Packs · 🎯 Triches.
- [x] 2. (17/12) Onglet « 🎯 Triches » de Cyberpunk : le trainer FLiNG d'abord, puis les tables Cheat Engine, puis l'outil
      Cheat Engine en bas ; l'alerte anti-triche une seule fois. « ← Retour » ramène d'où tu venais.
- [x] 3. (17/12 ; la phrase « Les tables Cheat Engine arrivent… » et « ? code(s) » corrigés pour la prochaine version) Un jeu émulé (ex. Super Mario World) ▸ ⚙ Gérer ▸ 🎯 Triches et mods : PAS de barre d'onglets, seulement les
      codes de triche, AUCUN bloc Cheat Engine.
- [x] 4. (17/12) Au canapé (Taodbox), Cyberpunk ▸ Y ▸ 🎯 Triches et mods : LB / RB passent d'onglet en onglet ; B quitte la page
      en UN appui ; même chose pour un jeu émulé (ses codes sont maintenant atteignables au canapé).
- [x] 5. (18/12) Le panneau de la ludothèque (hors partie) a un bouton « 🎯 Triches et mods » ; au retour, la sélection revient
      dessus.

## 📇 Fiches des jeux de boutique (0.268.0, lot ZR1 1re brique) — une étape à la fois
> Ne marche qu'après que Firehouse a reçu le numéro 0.268.0 (je le lui envoie à la livraison).
- [x] 1. (27 453 jeux annoncés, 16/12) Après la mise à jour, laisse la synchronisation finir : le toast annonce à peu près le même nombre de jeux
      qu'avant (les fiches de boutique ne sont pas comptées dans le Catalogue).
- [x] 2. (16/12 « nickel ») Ma ludothèque ▸ Kingdom Come: Deliverance (Epic) : dans le panneau, « 📄 Voir la fiche » ; la fiche
      s'ouvre (résumé, « Possédé par : toi (Epic) ») avec « ▶ Aller au jeu », qui ramène à la carte.
- [x] 3. (16/12) Kingdom Come ▸ 🎯 Triches et mods : la table Cheat Engine « ce_1 » est proposée.
- [x] 4. (16/12) Demander un jeu ▸ cherche « kingdom come » : « 🛒 Dans ta bibliothèque Epic Games », SANS bouton de
      demande. Puis un jeu de boutique d'un autre membre (s'il y en a) : « 📨 Demander une copie à Firehouse ».
- [x] 5. (16/12) Le Catalogue Firehouse ne montre AUCUN jeu « de boutique » sans version (pas de Kingdom Come dedans).

## ℹ Lanceur ouvert (0.267.0, lot LO) — une étape à la fois
- [x] 1. Epic Games Launcher OUVERT : Skyrim ▸ 🧩 Mods ▸ ⭐ Installer le pack conseillé ▸ Garder l'image d'origine :
      l'accord finit par « ℹ Epic Games Launcher est ouvert : évite de mettre le jeu à jour dans Epic Games Launcher
      pendant l'installation. » ; « Installer » reste sélectionné. ANNULER.
- [x] 2. Ferme Epic Games Launcher, refais la même chose : la ligne ℹ n'est plus là. ANNULER.
- [x] 3. GOG Galaxy OUVERT : Cyberpunk 2077 ▸ 🧩 Mods : plus aucun « ⛔ Ferme GOG Galaxy d'abord » ; les boutons
      Installer / Retirer ne sont pas grisés. Un accord ouvert (ANNULER ensuite) porte la ligne « ℹ GOG Galaxy est
      ouvert… ».
- [x] 4. (Tenu pour bon par Seb le 15/12, couvert par les tests) (Facultatif) Steam ouvert, un mod d'un jeu Epic ou GOG : aucune ligne sur Steam (seul le lanceur du jeu compte).

## 🧩 Mods simples, 3e partie c (0.266.0, lot MS3c) — une étape à la fois
- [x] 1. Skyrim (Epic) ▸ 🧩 Mods ▸ 📦 Packs : en tête, la carte « ⭐ Pack conseillé pour ta copie » (adapté à Epic) ;
      la même carte, plus petite, en tête de « 📚 Trouver des mods ▸ ⭐ Recommandés ».
- [x] 2. « ⭐ Installer le pack conseillé » : d'abord « 🎨 Quel style d'image veux-tu ? » avec des images (Sharp and
      Colorful est déjà posé : choisis « Garder l'image d'origine » pour ne pas en changer). Plus aucune question de
      copie du jeu.
- [x] 3. L'accord est court (combien de mods, taille, durée, « 🔁 Adapté à ta copie Epic… ») ; « 📋 Voir le détail »
      donne les noms ; s'il y a un avertissement, la manette part sur « Annuler ». ANNULER (ne rien installer).
- [x] 4. Au canapé (Taodbox), même chemin à la manette : la carte se choisit à la croix, le choix du style et l'accord
      se pilotent à la manette, la sélection revient sur la carte après Annuler.
- [—] 5. (Non faite : Seb s'est arrêté à l'étape 4, MS3c validé le 15/12.) (Seulement si tu veux installer le pack) Valide : une seule fenêtre « Préparation / Téléchargement / Pose :
      N sur M — nom », puis le bilan ; « 🧩 Installés » montre les mods posés.

## 🧩 Mods simples, 3e partie b (0.265.0, lot MS3b) — une étape à la fois
- [x] 1. (✅ Seb 15/12, capture : « 🏷 Type : Tous » sous les sous-onglets, étiquette « Outils pour les mods » sur CET et RED4ext) Au bureau, Cyberpunk ▸ 🧩 Mods ▸ 📚 Trouver des mods : un bouton « 🏷 Type : Tous » sous les onglets ; chaque
      mod a une petite étiquette de type (Outils pour les mods…).
- [x] 2. (✅ Seb 15/12, deux captures : Tous 28 809 → 10 597, AMM / Equipment-EX / ACU sans étiquette ; Recommandés (0) dit « Aucun mod de type « Personnages et tenues » ici. » + « Voir tous les types ») « 🏷 Type » ▸ « Personnages et tenues » dans l'onglet Tous : la liste se filtre, le nombre baisse, les
      étiquettes disparaissent (inutiles), le bouton dit « 🏷 Type : Personnages et tenues ».
- [x] 3. (✅ Seb 15/12, deux captures : Tous (0) « Aucun mod de type « Correctifs » ici. » ; « Voir tous les types » → Tous (28 809), « 🏷 Type : Tous », étiquettes revenues ; remarque : « Recommandés » perd son nombre jusqu’à sa réouverture) « 🏷 Type » ▸ « Correctifs » (Cyberpunk n'en a aucun) : « Aucun mod de type « Correctifs » ici. » et un bouton
      « Voir tous les types » qui remet tout.
- [x] 4. (✅ Seb 15/12, deux captures : clavier ABC « archive » 7 / 100, aide « LB / RB : déplacer » ; résultat « Recherche : « archive » » + ✕, Tous (2 349), ArchiveXL en tête) Au canapé (Taodbox), même page ▸ Tous : « 🔎 Chercher » ouvre le clavier ABC ; à la manette, taper « archive »
      (A tape, B efface une lettre, LB/RB déplacent), Start valide : la liste montre les mods trouvés et « ✕ » efface.
- [x] 5. (✅ Seb 15/12 : « ça fonctionne ») Au canapé, B sur un texte VIDE ferme le clavier sans rien chercher ; la sélection revient sur « 🔎 Chercher ».
- [x] 6. (✅ Seb 15/12, capture : « archive » gardée + « 🏷 Type : Graphismes » → Tous (1), CyberArchive ; sélection sur « 🏷 Type » ; le contour de « h » au clavier était la souris) Au canapé, « 🏷 Type » à la manette : la croix choisit un type, A valide, la sélection revient sur « 🏷 Type ».
- [x] 7. (✅ Seb 15/12 : non revu à l’écran — preset déjà posé, Seb préfère ne pas le retirer ; correctif vérifié par un test qui échoue sans lui) Skyrim ▸ « Sharp and Colorful » ▸ Installer, « 📋 Voir le détail » : la durée du détail est la même qu'en haut
      (plus « environ 4 min »). Annuler.

## 🧩 Mods simples, 3e partie a (0.264.0, lot MS3a) — une étape à la fois
- [x] 1. (✅ Seb 15/12, capture : 4,2 Mo à télécharger · moins d'une minute, aucune phrase sur les parties) Skyrim (Epic) ▸ 🧩 Mods ▸ Trouver des mods ▸ « Sharp and Colorful » ▸ Installer : l'accord tient en 3-4 lignes
      (« … à télécharger », durée en secondes, « au plus » si ReShade est déjà là) ; pas de phrase sur tes parties.
- [x] 2. (✅ Seb 15/12, capture : cases décochées avec leur taille, Community Shaders refusé avec sa raison, détail ouvert puis replié ; DÉFAUT relevé : le détail disait « environ 4 min » contre « moins d’une minute » en tête, corrigé pour la prochaine version) Même accord : Azurite et Lux en cases DÉCOCHÉES (avec leur taille) ; Community Shaders dit refusé, avec sa raison,
      sans case. « 📋 Voir le détail » s'ouvre et se referme.
- [x] 3. (✅ Seb 15/12 : « ça a fonctionné », pose trop rapide pour une capture) Sans rien cocher : « ⬇ Télécharger et installer » : le preset se pose, sans Azurite ni Lux ; en jeu, l'image change.
- [x] 4. (✅ Seb 15/12, capture : SkyUI, une seule fenêtre « Firehouse refuse de poser ce mod… SKSE… Epic », bouton OK) Un mod que Firehouse refuse sur Epic (un mod qui demande SKSE, par ex. SkyUI) : UNE fenêtre qui dit pourquoi,
      rien de téléchargé.
- [x] 5. (✅ Seb 15/12, même capture : sélection sur « Annuler » à l'ouverture, avec les deux avertissements ReShade) Un accord avec un avertissement (antivirus de ReShade, anti-triche…) : à la manette, la sélection part sur
      « Annuler ».
- [x] 6. (✅ Seb 15/12, deux captures : Trainer FLiNG (49 options) « Pas encore installé » dans Trouver des mods ; Installés = CET + RED4ext seulement) Cyberpunk ▸ 📚 Trouver des mods : le bloc Trainer FLiNG y est (plus dans « Installés » tant qu'il n'est pas
      posé).
- [x] 7. (✅ Seb 15/12, capture après le repli : plus d’onglet « Anciens mods rangés », retour sur « Tout (2) ») Cyberpunk ▸ Installés ▸ déplier « Anciens mods », choisir l'onglet « 📦 Anciens mods rangés », replier : retour
      sur « Tout ».

## 🧩 Mods simples, 2e partie (0.263.0, lot MS2) — une étape à la fois
- [x] 1. (✅ Seb 14/12, capture : ouverture sur « 🧩 Installés », barre d'onglets nette) Cyberpunk ▸ 🧩 Mods (des mods posés) : la page s'ouvre sur « 🧩 Installés » ; la barre du haut se voit
      nettement comme des onglets.
- [x] 2. (✅ Seb 14/12, même capture : CET + RED4ext posés, aucune ligne « Sur Nexus Mods », « Anciens mods … : 284 rangés » replié en bas ; relevé (y) au PLAN) Dans « Installés » : seulement les mods posés, les outils et les mods remis ; aucune ligne « Sur Nexus Mods ».
- [x] 3. (✅ Seb 14/12 ; défaut vu au repli : l'onglet « 📦 Anciens mods rangés (0) » restait choisi, « Aucun mod dans … » → corrigé (retour sur « Tout »), dans la prochaine version ; captures : dépliage OK, sélection sur le 1er ancien, les anciens arrivent par 50 (« Voir 50 de plus ») ; sous le bouton : « 🔎 Reconnaître mes anciens mods », « ↩ Tout remettre comme avant (284) », « 📋 Ce que le retrait de Vortex a fait » ; repli à confirmer) En bas, « 🕰 Anciens mods … » est replié ; un clic le déplie (les anciens mods s'ajoutent à la liste) ; Reconnaître,
      Tout remettre et le bilan y sont ; un second clic replie, rien n'a disparu.
- [x] 4. (✅ vu sur capture 14/12 : section en tête des Recommandés, plus de « Voir sur Nexus Mods » dans la fiche ; relevé (z) au PLAN) « 📚 Trouver des mods » : « ⬇ Proposés par Firehouse » en tête des Recommandés (s'il y en a pour ce jeu) ; la
      fiche d'un mod n'a plus « 🌐 Voir sur Nexus Mods ».
- [x] 5. (✅ Seb 14/12, capture Age of Empires IV : ouverture sur « Trouver des mods » ; Recommandés (0) car Firehouse ne sait pas encore poser ses mods ; le proposé « Skip intro video » (-nomovies) confirme le relevé (z)) Un jeu PC sans aucun mod : la page s'ouvre d'elle-même sur « Trouver des mods ▸ ⭐ Recommandés ».
- [x] 6. (✅ Seb 14/12, capture Taodbox AoE IV : ouverture sur « Trouver des mods », sélection sur « 🔗 Voir la page » du proposé) Taodbox, même jeu sans mod : ouverture sur les Recommandés, la sélection sur le premier mod (ou le premier
      proposé).
- [x] 7. (✅ Seb 14/12 : A sur « 🧩 Installés » change l'onglet, la sélection reste sur la barre ; LB/RB « c'est bon ») Taodbox : croix vers le haut jusqu'à la barre, A sur « 🧩 Installés » : l'onglet change et la sélection reste sur
      la barre ; LB / RB changent seulement les onglets de la liste.
- [x] 8. (✅ Seb 14/12, capture Cyberpunk : « Les plus appréciés / téléchargés / récents » atteints à la croix, A trie ; relevés : la phrase du haut redisait « version du jeu non reconnue » entre parenthèses → corrigé pour la prochaine version ; Cyberpunk 2.51 non reconnu par Firehouse → signalé) Taodbox, « 📚 Tous » : les boutons de tri s'atteignent à la croix, A trie.
- [x] 9. (✅ Seb 14/12, capture : déplié à A, sélection sur « (4k) Immersive Bullet Holes ») Taodbox, Cyberpunk ▸ Installés : croix vers le bas jusqu'à « 🕰 Anciens mods », A : la section se déplie et la
      sélection va au premier mod rangé.

## 🧩 Mods simples, 1re partie (0.262.0, lot MS1) — une étape à la fois
- [x] 1. (✅ Seb 13/12, capture : « Trouver des mods » sans nombre, « Tous (28717) » ; relevé : « 🌐 Voir sur Nexus Mods » encore dans la fiche → retiré en MS2) Cyberpunk ▸ 🧩 Mods : le sélecteur dit « 📚 Trouver des mods » (sans nombre) ; dedans, l'onglet « Tous » garde
      son nombre.
- [x] 2. (✅ Seb 13/12 : « tout fonctionne ») Skyrim ▸ 🧩 Mods ▸ 📦 Packs : chaque carte dit UNE fois « 17 éléments » (plus de « Conseillé par Firehouse »
      répété) ; copie un pack, partage-le : le bouton devient « 🔒 Ne plus partager » ; re-clique : il redevient
      « 👪 Partager avec la famille » ; supprime la copie.
- [x] 3. (✅ Seb 13/12, capture : plus de ligne « 💾 Tes parties » ; l'accord avant le oui ne cite que ReShade + effets standards + 2 paquets d'effets ; ⚠ Firehouse (13/12) : plan_preset sert ENCORE Azurite/Community Shaders/Lux en installer_prerequis APRÈS le oui (défaut à son ROADMAP, pas corrigé) → ne pas valider ce preset sur Epic ; le nommage des prérequis reste à voir ; relevés (w) (x) au PLAN) Skyrim ▸ Trouver des mods ▸ « Sharp and Colorful » ▸ Installer (NE PAS valider) : plus de « 💾 Tes parties » ;
      les mods demandés sont nommés (Azurite, Community Shaders, Lux) — plus jamais « mod 42731 ». Annuler.
- [x] 4. (✅ Seb 13/12, capture Batman AK : « LB / RB ou Page préc. / Page suiv. (±100) ») Un écran de triches Cheat Engine avec un nombre, au bureau : l'aide dit « LB / RB ou Page préc. / Page suiv. ».

## 🧰 Les nombres des triches (0.261.2) — une étape à la fois
- [x] 1. (✅ Seb 13/12 : « ça fonctionne nickel ! ») Batman AK, menu en jeu ▸ 🧰 Cheat Engine ▸ « Points d'amélioration Waynetech » (ligne libre) : ◀ ▶ à la croix
      de la MANETTE changent le nombre (« 11 … » puis 11) ; en jeu, le menu des améliorations montre le même nombre.
- [x] 2. (✅ Seb 13/12, capture 112 « figée » : LB/RB marchent ; relevé : l'aide du bas dit « Page préc. / Page suiv. » au bureau même à la manette, LB/RB jamais nommés → à corriger) LB / RB : ±100 ; A fige ; ◀ ▶ sur la ligne figée : elle reste figée au nouveau nombre.
- [x] 3. (✅ Seb 13/12 : « ça fonctionne ») Descendre sous 0 (◀ sur 0) : la phrase « Ce nombre ne rentre pas dans cette valeur. » (ou le nombre négatif si
      la valeur l'accepte) — jamais un nombre géant.
- [x] 4. (✅ Seb 13/12 : « nickel ça fonctionne ») Menu en jeu ▸ Sauvegardes : ◀ ▶ à la manette changent bien l'emplacement ; 🎮 Boutons : le dessin s'allume en
      parcourant les lignes à la croix.
- [x] 5. (✅ Seb 13/12 : phrase du haut par le mot, capture ; aide « Choisir : A » sur l'écran d'ouverture, confirmée) KCD « Position sur la carte » : la phrase du haut nomme les lignes par leur mot (« pas encore lisible » /
      « valeur illisible ») ; sur l'écran « Ouvrir les triches de ce jeu », l'aide du bas dit seulement « Choisir : A ».

## 🧰 Triches expliquées (0.261.1) — une étape à la fois
- [x] 1. (✅ Seb 13/12, captures : une ligne, « Ouvrir les triches de ce jeu » / « Ouvrir Cheat Engine seul ») Menu en jeu : UNE seule ligne « 🧰 Cheat Engine » ; elle ouvre l'écran des triches (ou propose de les ouvrir).
- [x] 2. (✅ Seb 13/12, capture : liste en français dès l'ouverture) KCD, à la première ouverture : les noms passent en français TOUT SEULS après « Recherche des noms français… ».
- [x] 3. (✅ Seb 13/12, captures : « Position sur la carte » allumée d'abord ; la 1re valeur, devenue lisible (0.0), figée à sa valeur ; 2 autres « pas encore lisible » en gris) KCD : « Position du joueur » coupée ▸ 3 triches ▸ A sur un nombre : « Position du joueur » s'allume d'abord, la
      ligne dit « pas encore lisible » (pas de « ?? », pas de flèches) ; un seul message, pas deux.
- [x] 4. (✅ Seb 13/12, capture : après une minute, les 2 valeurs grises passent à « valeur illisible », ligne d'en-tête au pluriel ; PAS de ligne « autre version » : 2 échecs seulement, sous le seuil de 3 — attendu ; les 3 valeurs lisibles ne bougent pas en marchant : elles lisent la mauvaise case, ce que Frogtend ne peut pas deviner) KCD : après une minute de jeu et quelques échecs, la ligne « ⚠ Ces triches semblent faites pour une autre
      version du jeu » apparaît en haut de l'écran.
- [x] 5. (✅ fait sur Batman AK en 0.261.2, étapes 1 à 3 de cette version ; ◐ Seb 13/12 : Cyberpunk mis à jour en 2.51, table ce_2 « jeu v2.51 » de Firehouse posée : 5 triches en français, « Munitions infinies » allumée, effet vu en jeu, éteinte — « tout semble fonctionner ». MAIS cette table n'a AUCUNE valeur (5 scripts) : les nombres restent à essayer sur une table qui en a ; Batman AK ce_3 : « Points d'amélioration Waynetech » lue (4), mais ◀ ▶ manette/clavier sans effet et, à la souris, Frogtend écrit 0 ; tapé dans Cheat Engine, 10 reste et le jeu l'affiche → défaut Frogtend, correctif 0.261.2 en cours) Cyberpunk : une valeur lisible (argent, points…) ; ◀ ▶ et LB/RB changent le nombre (les flèches sont dans la
      ligne), A le fige ; en jeu, le nombre est bien celui choisi. Un nombre à virgule s'affiche et se règle aussi.

## 🧰 Triches Cheat Engine dans le menu en jeu (0.261.0) — ENSEMBLE, une étape à la fois
- [x] 1. (✅ Seb 12/12, ouvert depuis le menu en jeu ; question « Risque de bannissement » posée pour KCD) Kingdom Come, fiche ▸ 🎯 Triches et mods ▸ ouvrir la table dans Cheat Engine, comme avant : Cheat Engine
      s'ouvre et se branche AUSSI VITE qu'en 0.260.0, sans message d'alerte (rien ne doit avoir changé ici).
- [x] 2. (✅ Seb 12/12 : le canal marche dans la vraie Cheat Engine ; noms anglais pendant « Recherche des noms français… », puis FR à la réouverture) En jeu, bouton Xbox ▸ « 🧰 Triches Cheat Engine » : après au plus quelques secondes de « Cheat Engine se
      prépare… », la liste des triches s'affiche, en français. (Sinon : le message qui s'affiche, en capture.)
- [x] 3. (✅ Seb 12/12, Crochetage facile, captures) Allumer une triche simple (A) : ✅ ; revenir au jeu et voir son effet ; la rééteindre.
- [x] 4. (✅ Seb 12/12 : « Position du joueur » (pc coords) allumée d'abord par Frogtend, cochée dans Cheat Engine ; ses nombres restent « ?? » même en jouant, dans Cheat Engine aussi → la table ne colle pas à cette version de KCD ; « quick unlock » refusé par Cheat Engine lui-même) Une triche sous une autre éteinte : les deux s'allument, une ligne le dit.
- [x] 5. (✅ fait sur Batman AK en 0.261.2 ; ⏸ KCD : la table ne colle pas à sa version, toutes les valeurs « ?? » même dans Cheat Engine → à refaire sur Cyberpunk) Une valeur : ◀ ▶ et LB/RB changent le nombre, A la fige ; en jeu, le nombre est bien celui choisi.
- [x] 6. (✅ Seb 12/12 : « les menus fonctionnent bien niveau UI ») B remonte d'un niveau, jusqu'au menu ; la croix ne saute jamais toute seule d'une ligne à l'autre.
- [x] 7. (✅ Seb 12/12) Fermer Cheat Engine à la main pendant la partie, puis rouvrir l'écran : il dit que Cheat Engine s'est fermé
      et propose de rouvrir les triches.

## 📖 Manuels PDF dans Frogtend (0.260.0) — une étape à la fois
- [x] 1. (✅ Seb 12/12 : « parfait ») Lance Dune, bouton Xbox ▸ 📖 Manuel et documents ▸ le manuel : la première fois, « Frogtend prépare ce
      document… » peut s'afficher un moment, puis Frogtend te demande LEQUEL ouvrir (deux manuels et un Lisez-Moi).
      Choisis un manuel : le PDF s'affiche dans la fenêtre du menu, agrandie ; aucune fenêtre 7-Zip ni autre programme.
- [x] 2. (✅ Seb 12/12) Dans le PDF : croix ◀ ▶ = page précédente / suivante, croix ▲ ▼ ou stick droit = défiler, B referme ; la
      fenêtre du menu reprend sa taille et la sélection revient sur le manuel dans la liste.
- [x] 3. (✅ Seb 12/12 : « nickel ») Même chemin, choisis le Lisez-Moi : un texte lisible, ses cadres en caractères bien droits (pas coupés).
- [x] 4. (✅ Seb 12/12) Hors du jeu, fiche de Dune ▸ le manuel : même choix, le PDF s'ouvre dans Frogtend.
- [x] 5. (✅ Seb 12/12 : « nickel ») Au canapé (Taodbox), fiche de Dune ▸ le manuel : même chose, tout à la manette.

## 🕹 Le stick droit fait défiler (0.259.0) — une étape à la fois
- [x] 1. (✅ Seb 12/12 : « parfait ») Au canapé : Kingdom Come ▸ Y ▸ « 🧰 Triches et Cheat Engine » ; descendre à la croix jusqu'en bas, puis
      pousser le stick DROIT vers le haut : la page remonte jusqu'à son titre, doucement si on pousse peu, vite à fond ;
      la sélection ne bouge pas.
- [x] 2. (✅ Seb 12/12) Page remontée (le bouton choisi hors de l'écran) : croix bas → la sélection part d'un bouton visible en haut ;
      ou A → la page revient sur le bouton choisi, SANS l'activer ; un second A l'active.
- [x] 3. (✅ Seb 12/12) Au canapé, 🧩 Mods d'un jeu PC : le stick droit fait défiler la liste ; LB/RB marchent toujours.
- [x] 4. (✅ Seb 12/12 sur Dune : la solution défile ; MAIS le manuel, une archive .7z, a ouvert 7-Zip — voir IDEES) Menu en jeu (bouton Xbox) au bureau ▸ 📖 Manuel et documents ▸ un texte long (astuce, solution) : le stick
      droit le fait défiler. Le jeu derrière ne reçoit rien de Frogtend (la caméra peut quand même tourner si le jeu
      lit la manette lui-même et n'est pas figé).
- [x] 5. (✅ Seb 12/12, captures) Une image ou une vidéo ouverte : le stick droit ne fait rien.

## 🟦 Nouveau lanceur Epic (0.258.1) — avant les tables, une étape à la fois
- [x] 1. (✅ Seb 10/12) Après la mise à jour : la fiche de Kingdom Come montre « ▶ Jouer » (installé), sans rien faire d'autre
  qu'attendre une minute.
- [x] 2. (✅ Seb 10/12) ▶ Jouer sur Kingdom Come : Epic lance le jeu (premier essai réel du lancement par le nouveau lanceur).
- [x] 3. (✅ Seb 10/12) Skyrim et TerraScape : toujours « ▶ Jouer » ; les mods de Skyrim se gèrent (🎯 Triches et mods), sans
  « Epic prépare le jeu ».
- [x] 4. (✅ Seb 10/12) Les jeux Epic possédés non installés sont toujours là (dont Warhammer 40,000: Space Marine).

## 🧰 Tables Cheat Engine de Firehouse (0.258.0) — à faire ENSEMBLE, une étape à la fois
Jeu d'essai : Kingdom Come: Deliverance (Epic), installé. La table servie : « Kingdom Come: Deliverance — table »
(90 Ko, sans script).
- [x] 1. (✅ Seb 10/12) Au bureau, jeu FERMÉ : fiche de Kingdom Come ▸ 🎯 Triches et mods ▸ section « Tables Cheat Engine » : la table,
      « jeu v1.9.6 · Firehouse », et le bouton « ⬇ Poser (90 Ko) ». Pas de bouton « Ouvrir » (le jeu n'est pas lancé).
- [ ] 2. « ⬇ Poser (90 Ko) » : une fenêtre dit la taille et attend ton accord. « Annuler » : rien ne se passe.
- [x] 3. (✅ Seb 10/12 ; 92 390 o, sha256 de Firehouse vérifiés sur le disque) Recommencer et « ⬇ Poser » : « ✅ Table posée », la ligne dit « ✅ Posée avec le jeu » et le focus reste sur la
      ligne de la table.
- [x] 4. (✅ Seb 12/12 : Cheat Engine branché sur 00001878 = PID 6264 de KingdomCome.exe, table chargée, aucune question en anglais ; les noms des entrées restent ceux du .CT, en anglais) Lancer Kingdom Come, revenir dans Frogtend (Alt+Tab) ▸ panneau de droite ▸ « 🎯 Triches et mods » (0.258.2, sous « 🎮 Partie en cours… ») : « 🧰 Ouvrir dans Cheat
      Engine ». Comme le jeu est sur Epic, la question « ⚠ Risque de bannissement » peut venir (Frogtend ne sait pas
      s'il se joue en ligne) : accepter. Puis « 🛟 Tes parties d'abord… », et Cheat Engine s'ouvre DERRIÈRE le jeu,
      branché dessus, la table chargée (Alt+Tab : la liste « base Pointer », « god mode »…). AUCUNE question en anglais.
- [x] 5. (✅ Seb 12/12, vérifié : plus aucun processus) Quitter le jeu : Cheat Engine se ferme avec lui (ou propose d'enregistrer la table : répondre « Non »).
- [x] 6 bis-0. (✅ Seb 12/12, 0.258.3) Au bureau, jeu lancé, menu en jeu (bouton Xbox) ▸ « ⏹ Quitter le jeu » ▸ A : « Annuler » est
      entouré dès l'ouverture ; la croix déplace le contour ; B annule et « ⏹ Quitter le jeu » reste choisi ; A sur
      « Quitter » ferme le jeu.
- [~] 6. (RETIRÉE le 12/12 : au bureau, Frogtend ne se pilote pas à la manette hors du menu en jeu) Au bureau, À LA MANETTE (sans souris) : dans 🎯 Triches et mods, aller sur « ⬇ Poser » / « 🧰 Ouvrir dans
      Cheat Engine » avec la croix, A : les fenêtres de Frogtend se répondent à la manette. B revient à la fiche, le
      focus sur « 🎯 Triches et mods ».
- [x] 6 bis. (✅ Seb 12/12) AU CANAPÉ (Taodbox), jeu fermé : Kingdom Come ▸ Y (⚙ Gérer le jeu) ▸ « 🧰 Triches et Cheat Engine » : la
      page s'ouvre en plein écran, le focus sur le premier bouton utile, une ligne dit qu'ici on POSE les tables (les
      ouvrir pendant la partie viendra par le menu en jeu). Pas de bouton « 🌐 Voir » ni « 🧰 Lancer Cheat Engine ».
      Si la table est déjà posée : « ✅ Posée avec le jeu ». B : retour à la grille.
- [ ] 6 ter. (quand un autre jeu PC installé a une table servie pas encore posée) Au canapé, sur ce jeu : « ⬇ Poser » :
      la fenêtre de Frogtend à la manette (A sur ⬇ Poser), puis « ✅ Posée avec le jeu ». Pendant la pose, B ne ferme
      pas la page.
- [x] 7. (✅ Seb 12/12 : pas de question de risque ; abri « moins d'une minute » ▸ Continuer sans abri ▸ Cheat Engine branché) Cyberpunk 2077 : menu en jeu ▸ 🧰 Cheat Engine : PLUS de question « Risque de bannissement » (Firehouse dit
      « aucun anti-triche »).
- [~] 8. (PASSÉE le 12/12 : aucun jeu à anti-triche installé ; à refaire à l'occasion) (si un jeu à anti-triche est installé, Elden Ring par exemple) 🎯 Triches et mods ▸ 🧰 Brancher Cheat Engine
      pendant une partie : plus de refus, la question « ⚠ Risque de bannissement » avec « la triche est à réserver au
      jeu hors ligne » ; Annuler. Un trainer y reste refusé.

## 🧰 Outils proposés d'office (0.257.0)
- [x] 1. (✅ Seb 08/12 : fenêtre vue, « ⬆ Tout mettre à jour (40 Mo) » ; vérifié sur le disque : FontSizeAllForms.lua
      sans U+00A0, empreinte fcd8c009… notée, aucun témoin d'inachevé) Après la mise à jour, au démarrage (au bureau) : la fenêtre « 🧰 Des outils utiles pour tes jeux » propose
      Cheat Engine (version vérifiée par Firehouse qui remplace la tienne, ≈ 40 Mo). ⬇ Tout installer : un seul message
      de progression, aucune autre question.
- [x] 2. Relancer Cheat Engine (🎯 Triches et mods ▸ 🧰 Lancer Cheat Engine) : PLUS de message « FontSizeAllForms.lua ».
      → ✅ 08/12 : plus d'erreur. MAIS deux questions anglaises de Cheat Engine au 1er lancement : « Enable the use of
      CEShare table lookups? » (Seb : Yes) et « try out the tutorial? » (Seb : No) → à pré-répondre par Frogtend.
- [x] 2 bis. (✅ Seb, 09/12 : aucune question) (0.257.1) Fermer Cheat Engine, mettre à jour Frogtend, relancer Cheat Engine : AUCUNE question en anglais.
- [x] 3. (✅ Seb, 09/12 : tout étant installé, « ✅ Tes outils sont à jour », OK à la manette ; le cas « Plus tard » reviendra à la prochaine version d'un outil) Au canapé : réglages d'un jeu PC ▸ « 🧰 Installer les outils » : la fenêtre, focus sur « Plus tard ».

## 🛡 Anti-triche dans les mods (0.256.0 et 0.256.1)
- [x] 1. (✅ Seb, 08/12, 0.256.1 : ArchiveXL, accord direct) Cyberpunk ▸ 🧩 Mods ▸ Tous les mods ▸ ⬇ Installer un petit mod : AUCUNE question « Risque de bannissement »
      (l'accord du mod s'ouvre directement). Tu peux annuler à l'accord.
- [ ] 2. XCOM 2 ▸ 🧩 Mods ▸ un mod : la question « Risque de bannissement » est toujours là (jeu en ligne). Annuler.
      → ❌ 08/12 (0.256.1) : refus « trop de fichiers pour vérifier… » (≈ 86 000 entrées dans XCOM 2, plafond de
      l'inspection 50 000) — refus présent depuis la 0.86.0, pas une régression ; Seb : « A » → 0.256.2.
- [x] 2 bis. (✅ Seb, 08/12 : la question, « Ce jeu se joue aussi en ligne ») (0.256.2) XCOM 2 ▸ 🧩 Mods ▸ ⬇ Installer un mod : la question « ⚠ Risque de bannissement » (pas de
      refus) ; Annuler.
- [ ] 3. (0.256.1) Un jeu à anti-triche (Elden Ring, s'il est installé) ▸ 🧩 Mods : la phrase 🛡 « Ce jeu a un
      anti-triche… hors ligne » en tête des onglets ; ⬇ Installer un mod : PAS de refus, l'accord s'ouvre avec la ligne 🛡.
      Annuler. Même chose au canapé (Taodbox) à la manette.

## 🧰 Cheat Engine plus sûr (0.255.0) — à faire ENSEMBLE, une étape à la fois
- [x] 0. Avant tout : ouvrir Cheat Engine (Firehouse 7.7) seul, et vérifier dans ses réglages que les options « mode
      noyau » / DBVM sont DÉSACTIVÉES (le pilote DBK ne doit pas se charger).
      → 08/12 : installé par ⬇ Installer Cheat Engine (E:\Frogtend\Outils\Cheat Engine) ; Extra : les 3 routines noyau
      et le Process Watcher DÉCOCHÉS ✅ ; erreur FontSizeAllForms.lua (U+00A0 dans le paquet de Firehouse, signalée) ;
      Debugger Options : « Windows debugger » choisi, débogueur noyau grisé (exige DBVM) ✅.
- [x] 1. ✅ 09/12 (0.257.2, Cyberpunk 2077 GOG) : abri passé (aucun nouvel abri sur le disque : rien de neuf depuis le
      06/12), Cheat Engine branché sur « 00002EAC-Cyberpunk2077.exe » = PID 11948, le jeu. Avant : refus « enregistré il
      y a moins d'une minute » (EnabledMods.json et HDRUserSettings.json réécrits au démarrage du jeu) — attendu ; MAIS
      le bouton « Réessayer — si le jeu est ouvert, quitte-le d'abord » a fait quitter le jeu à Seb (donc réécriture) :
      phrase à corriger pour l'abri d'avant Cheat Engine (le jeu reste ouvert).
      → ❌ 09/12 (0.257.1, Cyberpunk 2077) : question « Risque de bannissement » (attendue : jeu non renseigné),
      puis « Ce jeu est occupé par autre chose que la partie » : une partie comptait DEUX occupations (lancement +
      suivi) → corrigé en 0.257.2, à refaire.
      Un jeu solo Steam, GOG ou Epic (pas en ligne) : lancer, menu en jeu ▸ 🧰 Cheat Engine : « 🛟 Tes parties
      d'abord… » se termine, Cheat Engine s'ouvre DERRIÈRE le jeu, branché sur lui (Alt+Tab : le jeu est choisi).
- [x] 2. (✅ Seb, 09/12, Cyberpunk : Cheat Engine fermé après un petit délai, « pas gênant ») Quitter le jeu : Cheat Engine se ferme seul (ou propose d'enregistrer) ; sinon la fenêtre « Fermer Cheat
      Engine » apparaît et le ferme.
- [x] 3. (✅ Seb, 09/12, Cyberpunk) Au canapé : pendant « Tes parties d'abord… », B et Xbox ne ferment pas le menu.
- [ ] 4. (0.257.3, à l'occasion) Menu en jeu ▸ 🧰 Cheat Engine dans les 60 s qui suivent le lancement : la fenêtre « Tes
      parties d'abord » ; le bouton Réessayer dit « dans une minute, sans quitter le jeu ». Attendre une minute, Réessayer :
      Cheat Engine se branche.

## 🐉 Mods de Skyrim Special Edition Epic (0.254.0)
> ⏸ 07/12 : étapes 1 (jeu reconnu seul, 146 463 mods) et affichage du pack (18 éléments) VUS par Seb. NE PAS
> installer le pack ni SKSE64 : Firehouse poserait le build STEAM de SKSE64 (Nexus n'a pas de build Epic) ; correction
> annoncée par Firehouse (éléments SKSE refusés/écartés sur Epic), puis outil SKSE64 Epic (besoin 76).
- [x] 1. Skyrim Special Edition (Epic) ▸ 🧩 Mods : la page dit le jeu Nexus « Skyrim Special Edition » (ou te le fait
      choisir) — plus de « Firehouse n'a pas encore préparé les mods de ce jeu ».
> ✅ 07/12 (Firehouse 4.60.4) : accord du pack Epic VU par Seb — 17 éléments, 9 « Il attendra » (SKSE64 et ce qui en
> dépend), 8 posables (1,3 Go). Pose NON faite : Seb ne veut pas modifier son Skyrim (07/12). Fausse alerte SKSE
> retirée en 0.254.1.
- [x] 2. Onglet Packs : les packs de Skyrim s'affichent ; l'accord d'un pack dit « Tes parties d'abord » et, si besoin,
      l'avertissement SKSE64.
- [ ] 3. (plus tard, si Seb le veut) Pose du preset ReShade « Sharp and Colorful » : il est posé, le jeu se lance avec, tes parties Epic sont
      dans l'abri.
- [ ] 4. Cyberpunk (GOG) ▸ 🧩 Mods : tout marche comme avant (Mes mods, Tous les mods, trainer).

## 📖 Fiche des mods posés et « Tes parties d'abord » (0.253.0)
- [x] 1. (✅ Seb 13/12, capture : CET et RED4ext « Posé par Frogtend », « Ce qu'il fait » et « Ce que ça change en jouant » en français. RELEVÉS (p) pour la simplicité : la page ouvre sur le passé Vortex (« 284 anciens mods rangés », « Ce que le retrait de Vortex a fait », « Reconnaître mes anciens mods », « Tout remettre comme avant (284) », « Tout (302) ») ; des fiches restent en anglais ; « s'installe après « Mod Manager Download » sur sa page » est technique ; rien ne signale que CET/RED4ext sont peut-être périmés après le passage en 2.51 (le trainer, lui, le dit)) Cyberpunk ▸ 🧩 Mods ▸ Mes mods : Cyber Engine Tweaks et RED4ext montrent « Ce qu'il fait » (la liste
      s'affiche d'abord, les fiches arrivent ensemble quelques secondes après).
- [x] 2. (✅ 13/12 : ArchiveXL retiré 15 s après la fin de partie, abri des parties fait, retrait sans attente) Joue 1 minute à Cyberpunk, quitte, puis retire tout de suite un mod : « 🛟 Tes parties d'abord… » se termine
      (quelques secondes), puis le retrait. S'il bloque : attendre 2 minutes, la fenêtre doit s'ouvrir ; noter ce
      qu'elle propose et envoyer la fin du journal.

## 🧩 « Mes mods » relu (0.252.1)
- [ ] 1. Installe un mod depuis « 📚 Tous les mods », puis clique « 🧩 Mes mods » : il est là, et le filtre
      « ✅ Posés par Frogtend » aussi, sans rouvrir la page.

## 🧩 Les mods dans les jeux Epic (0.252.0)
- [x] 1. Skyrim SE (Epic) ▸ ⚙ Gérer le jeu ▸ Triches et Cheat Engine : le bouton « 🧩 Voir, installer ou retirer les
      mods » est là (avant : « ne sait pas encore poser de mods dans les jeux de cette boutique »).
- [ ] 2. Page Mods ▸ « 📦 Packs » : la liste s'affiche.
- [ ] 3. Un preset ReShade (« Sharp and Colorful ») : l'accord, puis l'installation ; en jeu, l'image change.
- [ ] 4. Un mod qui ajoute un .esp : refusé proprement (en attente de Firehouse, besoin 74), jamais posé ailleurs.

## ⬇ La barre d'une installation Steam (0.251.1)
- [x] 1. Un jeu Steam non installé ▸ « ⬇ Installer (Steam) », valide dans Steam : la barre « environ N % » avance au
      même rythme que celle de Steam (à quelques % près), jamais « ⏸ ne bouge plus » pendant qu'il télécharge.
- [ ] 2. Pause dans Steam : au bout d'une minute « ⏸ L'installation ne bouge plus… ». Reprise : la barre repart.
- [x] 3. Fin : ▶ Jouer quelques secondes après Steam (plus de délai d'une minute).
      ✅ 06/12 : Dead Rising 4 (48 Go) — 3 % comme Steam, ~92 %, puis ▶ Jouer.

## 🎮 Bibliothèque PC envoyée à Firehouse (0.251.0)
- [ ] 1. Ouvre Frogtend (ton profil) : rien ne s'affiche. Dans Firehouse ▸ Mods PC (écran admin), tes jeux PC
      apparaissent (Steam, Epic, GOG…), installés et possédés.

## ⬇ Suivre une installation Epic ou Steam (0.250.0)
- [ ] 1. Un petit jeu Epic non installé ▸ « ⬇ Installer (Epic Games) » : tout de suite « ⏳ Epic Games s'ouvre :
      valide l'installation dans sa fenêtre » et le bouton « Voir dans Epic Games ».
- [ ] 2. Après avoir validé dans Epic : une barre « environ N % » qui avance (fiche, carte de la grille).
- [ ] 3. Pause dans Epic : au bout d'une minute « ⏸ L'installation ne bouge plus… ». Reprise : la barre repart.
- [ ] 4. Fin : « ✅ « Titre » est installé : ▶ Jouer. » et le bouton ▶ Jouer, sans repasser par « Installer ».
- [x] 5. Même chose avec un petit jeu Steam (vrai pourcentage).
- [ ] 6. Taodbox : la pastille de la carte suit l'installation ; A pendant l'installation ramène le lanceur.

## ⬇ Installer un jeu Epic (0.249.1)
- [ ] 1. Skyrim SE ▸ « ⬇ Installer (Epic Games) » : Epic ouvre l'installation de Skyrim (licence, puis dossier), pas
      seulement sa boutique.

## 🎯 Trainers FLiNG (0.249.0, lot M5a) — au bureau, Cyberpunk 2077
- [x] 1. 🧩 Mods ▸ « 🎯 Trainer » : « Sa plage de versions couvre ta version (v2.0-v2.5) », les touches.
- [x] 2. « ⬇ Installer le trainer » : un seul accord (taille, antivirus, administrateur) ; il va dans le dossier des
      outils.
- [x] 3. « 🎯 Jouer avec le trainer » : abri des parties, puis UNE fenêtre ; « Jouer avec le trainer ».
- [x] 4. Le jeu démarre ; ~20 s après sa fenêtre, Windows demande l'autorisation : Oui. Le jeu revient-il au premier
      plan ?
- [ ] 5. Menu en jeu ▸ page « 🎯 Trainer » ; essaie une touche du trainer (FLiNG : pavé numérique, Ctrl/Alt + pavé).
      ✅ 06/12 (Seb, 0.252.0) : 1-4 et 6 OK (jeu resté devant ; trainer fermé avec la partie, 178 s). Pas de F1 : FLiNG = pavé.
- [x] 6. Quitte le jeu : le trainer se ferme seul (sinon Frogtend dit « Le trainer est resté ouvert »).
- [ ] 7. Refais en répondant Non à Windows : le jeu continue sans trainer, et c'est dit.

## 📦 Packs de mods (0.248.0, lot M4a)
- [x] 1. (✅ Seb 13/12, capture : 1 pack « Conseillé par Firehouse », 17 éléments, contenu affiché. RELEVÉ (n) : « Conseillé par Firehouse » écrit 3 fois dans la même carte (titre, sous-ligne, ligne) et encore en tête du contenu → une fois suffit) Skyrim SE ▸ 🧩 Mods ▸ « 📦 Packs » : la liste (⭐ Conseillé par Firehouse, 18 mods).
- [x] 2. (✅ Seb 13/12, capture : « Conseillé par Firehouse (copie) », « À toi (privé) · 17 éléments », filtre « Mes packs (1) ». Relevé (n) bis : la ligne « … · 17 éléments » est affichée DEUX fois, petite puis grande, sur chaque carte) « 📋 Voir ce qu'il contient », puis « 📋 Copier dans mes packs ».
- [ ] 3. « 🧩 Mes mods » ▸ « 💾 Garder ma sélection comme pack » : garder le nom proposé.
- [x] 4. (✅ Seb 13/12, capture : renommé « Mon Skyrim », « À toi, partagé avec la famille ». Relevé (o) : le bouton dit encore « Partager avec la famille » une fois partagé → « Ne plus partager ». Remarque de Seb : AUCUN preset ReShade dans le pack conseillé, et 9 de ses 17 mods demandent SKSE, impossible sur Epic → transmis à Firehouse) Un de tes packs : « 👪 Partager avec la famille », « ✏ Renommer » (bureau).
- [ ] 5. « 📦 Installer ce pack » : UNE question (copie du jeu comprise) qui dit tout ; puis le bilan à la fin.
- [ ] 6. Au canapé : installer et copier un pack à la manette ; « Renommer » n'apparaît pas.
- [x] 7. (✅ Seb 13/12 : « supprimer fonctionne » ; aucun mod installé. Étapes 3, 5, 6 non faites : aucun mod posé par Frogtend dans Skyrim, et le pack conseillé n'est pas posable en entier sur Epic → à refaire avec le pack corrigé par Firehouse) « 🗑 Supprimer » un de tes packs : les mods installés restent.

## 🎨 Presets ReShade (0.247.0, lot M3c)
- [x] 1. (✅ Seb 13/12, capture : UN accord, ReShade + effets standards + « Effets d'image pour ce preset (2 paquets) » en une ligne, un seul ⚠ antivirus, un seul ⚠ anti-triche. RELEVÉS : (k) « 💾 Tes parties : Un mod qui ajoute un .esp entre dans les sauvegardes… » affiché pour un preset ReShade qui n'ajoute aucun .esp (texte `sauvegardes` servi par Firehouse) → hors sujet, inquiète un novice ; (l) « Durée d'installation : environ 4 min » pour 4,2 Mo (somme des `duree_max` servis) → à vérifier ; (m) fenêtre très longue pour un novice) Skyrim SE ▸ 🧩 Mods ▸ 📚 Tous les mods ▸ « Sharp and Colorful » ▸ Installer : UN accord qui annonce ReShade,
      les effets d'image (une ligne), un seul avertissement antivirus et un seul anti-triche, la ligne du preset.
- [ ] 2. (✗ Seb 13/12, captures : après l'accord, DEUX nouvelles questions une par une « a besoin de « mod 42731 » (94,4 Mo) » puis « mod 86492 » (71,6 Mo) — des numéros, pas des noms, et absents de l'accord qui annonçait 4,2 Mo ; préparation chez Firehouse de chacun ; puis « Il a besoin de « mod 86492 », que Frogtend ne peut pas installer seul : rien n'a été installé » (journal : plan de 86492 « arrêté »). Rien de posé (vérifié : aucun mod noté pour Skyrim). Question posée à Firehouse sur ces prérequis) Oui : tout se pose, prérequis compris ; « Mes mods » montre le preset et l'onglet Outils les outils.
- [ ] 3. Lance Skyrim : menu de ReShade (touche Début), le preset est choisi.
- [ ] 4. « Ubermut » ▸ Installer : refusé tout de suite (« un autre preset est déjà choisi »), rien téléchargé.
- [ ] 5. Retire « Sharp and Colorful » : UNE question « Retirer aussi ReShade et ses effets d'image ? » ▸ Tout retirer.
- [ ] 6. Dossier du jeu : plus de dxgi.dll, ReShade.ini ni reshade-shaders.

## 🧰 Fluffy Mod Manager (0.246.0, lot M3b) — à faire quand un admin aura confié un jeu à Fluffy
- [ ] 1. ⚙ Réglages ▸ Emplacements : le bloc « 🧰 Outils de mods pour tout le PC » montre le dossier proposé.
- [ ] 2. RE4 2023 confié à Fluffy (dans Firehouse) ▸ « Skip Intro Movies » ▸ Installer : UN seul oui (Fluffy, ses
      avertissements dont « avant une mise à jour du jeu… », le geste).
- [ ] 3. Après la pose : « ✋ posé, à activer » ; l'archive est dans `<dossier des outils>\fluffy\Games\RE4R\Mods\`.
- [ ] 4. Ouvre Fluffy : le mod y apparaît-il ? (ça confirme le nom « RE4R ») Active-le, joue.
- [ ] 5. Désactive-le dans Fluffy, puis retire-le dans Frogtend (geste, puis question).
- [ ] 6. Retire Fluffy depuis Emplacements : `Data\config.cfg` et `Games\` restent.
- [ ] 7. L'étape 2 au canapé.

## 🧰 Outils de mods : REFramework (0.245.0, lot M3a) — ⚠ première pose d'un outil
- [ ] 1. Vérifie que le dossier de RE4 (2023) n'a pas déjà de `dinput8.dll`. RE4 ▸ 🧩 Mods ▸ 📚 Tous les mods ▸
      « Skip Intro Movies » ▸ ⬇ Installer.
- [ ] 2. UN SEUL accord : « 🧰 REFramework, ajouté d'office », taille, place, avertissement antivirus. Dis oui.
- [ ] 3. Dossier du jeu : `dinput8.dll`, `natives\…`, `re2_fw_config.txt` avec `LooseFileLoader_Enabled=true`.
- [ ] 4. Lance RE4 : les vidéos d'intro ne passent plus.
- [ ] 5. « 🧰 Outils » : REFramework « utilisé par 1 mod », Retirer grisé.
- [ ] 6. Retire le mod : Frogtend propose de retirer aussi REFramework ; « Garder » une fois, puis retire l'outil.
      Le dossier du jeu est comme avant.
- [ ] 7. Au canapé : les mêmes étapes à la manette.

## 🖼 Images des serveurs hors ligne (0.244.1)
- [ ] 1. Page des serveurs avec Internet : images de Minecraft et Palworld. Ferme Frogtend, coupe le réseau, rouvre la
      page : les images sont toujours là (bureau et Taodbox).

## 📨 Demander les mods d'un jeu (0.244.0, lot M2d)
- [ ] 1. Resident Evil 4 (2023) ▸ 🧩 Mods ▸ « 📚 Tous les mods » : la phrase sur REFramework et son « Loose File
      Loader » est en tête.
- [ ] 2. « Skip Intro Movies » ▸ ⬇ Installer : l'accord contient la même phrase (⚠). Dis oui ; attendu : « Il a besoin
      de « Fluffy Mod Manager »… rien n'a été installé. » ; le dossier `natives` du jeu n'a pas bougé.
- [ ] 3. Un jeu PC dont Firehouse n'a pas les mods ▸ « Tous les mods » ▸ « 📨 Demander… » : accord, puis « ⏳
      Firehouse prépare les mods… environ N min ». Ferme et rouvre Frogtend : l'avancement est toujours là.
- [ ] 4. Page laissée ouverte jusqu'à la fin : la liste s'affiche toute seule.
- [ ] 5. Kingdom Hearts II Final Mix ▸ « Tous les mods » : le motif de Firehouse en encadré, « Installer » grisé, la
      liste visible ; « 🔁 Redemander à Firehouse » marche.
- [ ] 6. Au canapé : l'essai 3 à la manette ; après « Demander », la sélection se pose sur la ligne d'avancement.

## 📚 Tous les mods d'un jeu PC (0.243.0, lot M2c) — ⚠ premières vraies poses par Frogtend
> ✅ 13/12 (Seb, 0.261.2) : Cyberpunk 2.51 ▸ 📚 Tous les mods ▸ Recommandés ▸ ArchiveXL ▸ Installer : UN accord clair (1 Mo, « Déjà là : RED4ext », 3,4 Mo, parties) ; posé (journal : 29 fichiers ajoutés, 0 remplacé, abri des parties « depuis la fenêtre d'échec » — éclairci : c'est l'abri fait juste avant par « Tes parties d'abord » (accord ABRI_DEJA_FAIT, commandes.rs ~l.12618), le libellé du journal est trompeur, aucune fenêtre vue) ; RETRAIT ✅ juste après la partie : « mod retiré (0 fichier gardé) », dossier vérifié : plus aucun fichier d'ArchiveXL posé, seuls restent les journaux et le marqueur __folder_managed_by_vortex d'avant (24/11–06/12, 2025) ; le jeu démarre et va en partie. Au canapé ✅ (13/12) : pose et retrait d'ArchiveXL à la manette seule ; relevé (v) : ni recherche, ni tri, ni type dans Tous les mods au canapé. Relevés : (u) rien ne dit si le mod est compatible avec la version du jeu ; « Tes parties » reste un texte général.
(Une étape à la fois. Les « savoirs » de Firehouse sont encore « préparés par l'IA, pas encore relus ».)
- [x] 1. (validé par Seb le 04/12 : Tous les mods (28 212), Recommandés (3) avec vignettes et fiche) Cyberpunk 2077 ▸ ⚙ Gérer le jeu ▸ 🧩 Mods : le choix « 🧩 Mes mods | 📚 Tous les mods » est en tête ;
      « Mes mods » est comme avant ; « Tous les mods » montre les Recommandés avec leurs vignettes.
- [x] 2. (validé par Seb le 04/12 : « ⏳ Vérification en cours… » puis « ✅ Marche avec ta version » sans que la liste bouge, après liaison de l'exe « 2.5 » à 2.50 dans Firehouse) Onglet « Tous » : le total s'affiche ; les lignes disent « ⏳ Vérification en cours… » puis, ~30 s après,
      leur verdict, sans que la liste bouge. (Tant que la version de ton exe n'est pas reliée à « 2.50 » dans
      Firehouse, tout peut rester « ❔ Compatibilité inconnue ».)
- [x] 3. (validé par Seb le 06/12 : onglet Tous, « archive » → 2 342, tri « Les plus récents » relu sans vider) Rechercher « archive », changer de tri : la liste est relue. (Seb 04/12 : recherche à 0 = défaut Firehouse corrigé en 4.47.2 ; tris qui vidaient la liste = défaut Frogtend corrigé en 0.246.2 → à refaire)
- [x] 4. (validé par Seb le 06/12 : question du risque, accord, 19 fichiers posés, vu dans Mes mods) Installer « Cyber Engine Tweaks » : lire l'accord (taille, mention de l'IA, parties), puis « préparation chez
      Firehouse », puis la pose ; le voir dans « Mes mods ».
- [x] 5. (validé par Seb le 06/12 : RED4ext ajouté d'office dans l'accord, 3 mods posés) Installer « ArchiveXL » : RED4ext annoncé dans le même accord et posé AVANT.
- [ ] 6. Skyrim SE ▸ « Immersive Citizens » : la fenêtre des options ; essayer deux options du groupe « une au plus »
      (refusé, dit dans la fenêtre), puis valider ; le mod est allumé dans le jeu.
- [ ] 7. Retirer un mod posé : le texte sur les parties est dit ; le jeu revient comme avant.
- [ ] 8. Les étapes 1 à 6 au canapé, à la manette (croix, A, B, LB/RB ; pas de recherche).
- [ ] 9. Pendant le téléchargement d'une nouvelle version d'un jeu, lancer ce jeu : la version attend, puis repart à la
      fin de la partie.

## 🔎 Reconnaître ses anciens mods (0.242.0, lot M2b) — ⚠ premières vraies questions au relais Nexus de Firehouse
(Seb 03/12 : essais ARRÊTÉS après l'étape 1, on repartira d'une installation propre.)
- [x] 1. (validé par Seb le 03/12) Réglages ▸ Emplacements : choisir le dossier des anciens téléchargements de mods (chez toi :
      D:\LaunchBox\Modding\VortexDownload) ; « lu seulement ».
- [ ] 2. Page Mods de Cyberpunk ▸ « 🔎 Reconnaître mes anciens mods » : la fenêtre d'accord annonce les archives
      (≈ 287), les Go (≈ 6,1), le nombre de questions et le quota ; d'abord « Annuler » (rien ne se passe).
- [ ] 3. Relancer et accepter : progression en Mo, « ⏹ Arrêter » possible ; à la fin, onglet « 🗂 Anciens
      téléchargements » : reconnus (nom, ancien mod rangé correspondant) / non reconnus.
- [ ] 4. XCOM 2 : même chose ; le sous-dossier `xcom2-wotc` (War of the Chosen) : Frogtend propose de choisir.
- [ ] 5. Canapé : la reconnaissance à la manette, et le choix du dossier.

## 🧩 Page « Mods » des jeux PC (0.241.0, lot M2a)
- [x] 1. (validé par Seb le 03/12) Fiche de Cyberpunk 2077 (GOG) : la bande de droite montre un résumé (« N mods posés · N anciens mods
      rangés ») et « 🧩 Gérer les mods » ; plus de longue liste.
- [ ] 2. « 🧩 Gérer les mods » ouvre la page : onglets, recherche, tes anciens mods Vortex (rangés / remis), le bilan
      replié « 📋 Ce que le retrait de Vortex a fait ». Retour : le focus revient sur le bouton.
- [x] 3. (validé par Seb le 03/12) GOG Galaxy ouvert : les boutons sont grisés et disent pourquoi ; Galaxy fermé puis « 🔁 Revérifier » : ils
      se rallument.
- [x] 4 bis. (validé par Seb le 03/12) (0.241.1) Onglet « Tout » : remettre un ancien mod (il passe en tête), puis « 🧹 Ranger » : la ligne
      reste à sa place avec le curseur ; la fenêtre dit « Ranger ». Changer d'onglet puis revenir : ordre normal.
- [x] 4. (Seb 03/12 : remettre OK ; ranger OK mais la ligne sautait → 4 bis) Remettre puis re-ranger UN ancien mod depuis la page : la ligne reste à sa place, le focus aussi.
- [x] 5. (validé par Seb le 03/12, XCOM 2) Un autre jeu PC (Steam ou hors boutique) : même page, sans rien de propre à Cyberpunk.
- [x] 6. (validé par Seb le 03/12) Mario Kart 8 Deluxe : la page des mods Switch marche comme avant.
- [x] 7. (validé par Seb le 03/12) Canapé (Taodbox) : « Gérer le jeu » → Mods, tout à la manette (LB/RB, A, B).

## 📦 Ranger Minecraft Hikari (0.240.0, lot Serveurs SV7) — ⚠ CACHÉ, JAMAIS ESSAYÉ EN VRAI
Codé et testé, mais l'interrupteur `RANGEMENT_OUVERT` est fermé : rien n'est visible. À ouvrir seulement pour un
essai réel avec toi, sur une installation Hikari qu'on accepte de déplacer (copie complète vérifiée d'abord).
- [x] 0. Sur Venkman, rien ne change (validé par Seb le 03/12) : la carte Minecraft dit « ▶ Jouer », aucun « 📦 Ranger », aucun nouveau réglage.
- [ ] 1. (essai réel, interrupteur ouvert) « 📦 Ranger dans Frogtend » : fenêtre d'accord (place ≈ 5,8 Go, durée,
      dossiers, pare-feu Java), « Le laisser où il est » sélectionné d'office.
- [ ] 2. Rangement : copie de sécurité, retrait de l'ancien dossier (moins de 120 s), installation, remise des
      affaires ; Alt+F4 refusé après le retrait (« ⏳ Attends la fin »).
- [ ] 3. Après : connexion Microsoft, mondes, cartes, captures gardés ; Java autorisé au 1er lancement ; raccourcis
      vers le nouveau dossier ; puis « 🗑 Effacer la copie de sécurité » proposé après une partie réussie.
- [ ] 4. Arrêt volontaire en plein rangement, puis « ▶ Finir » ou « ↩ Remettre comme avant ».

## ⬇ Installer Minecraft Hikari (0.239.0, lot Serveurs SV6) — ⚠ JAMAIS ESSAYÉ EN VRAI
Impossible sur Venkman (Hikari déjà installé, une seule installation par compte Windows) : à faire sur un PC SANS
Hikari (chez ta sœur ou tes nièces, ou un compte Windows d'essai), le jour où il y en a un.
- [x] 0. Sur Venkman, rien ne change : la carte Minecraft dit toujours « ▶ Jouer », jamais « ⬇ Installer ».
- [ ] 1. Sur un PC sans Hikari : la carte propose « ⬇ Installer Minecraft Hikari ». La fenêtre annonce l'installeur
      (≈ 29 Mo), la place une fois installé (≈ 1,2 Go), le dossier choisi, « pas de mot de passe administrateur ».
- [ ] 2. « ⬇ Installer » : barre de progression (téléchargement puis installation), AUCUNE fenêtre Windows de droits
      administrateur, puis « ✅ Minecraft Hikari est installé. » et « ▶ Jouer ». Raccourcis sur le Bureau et dans le menu
      Démarrer.
- [ ] 3. « ▶ Jouer » : Prism demande le compte Microsoft, Windows peut demander d'autoriser Java, puis arrivée sur le
      serveur. (Je regarde ensuite le journal : HEAD, téléchargement, installeur, preuve.)

## 🎮 Minecraft Hikari depuis Frogtend (0.238.0, lot Serveurs SV5)
Sur Venkman, l'installation détectée est ton installation d'essai (`_essais\hikari-frogtend`) : Frogtend ne fait que
la lancer, comme ton raccourci du Bureau.
- [x] 1. Minecraft et Prism FERMÉS, serveur Minecraft allumé : la carte « Hikari no Sekai » a un bloc « 🎮 Pour jouer »
      avec « ▶ Jouer ».
- [x] 2. « ▶ Jouer » : une fenêtre explique (rejoint tout seul, mise à jour d'une minute, compte Microsoft la 1re fois),
      « ▶ Lancer Minecraft » : Prism s'ouvre, se met à jour, puis Minecraft arrive DIRECTEMENT sur le serveur
      (vérifie l'adresse avec le port, besoin 68). La carte dit « ▶ En cours ».
- [x] 3. Pendant la partie : carte Palworld « ⏸ Une autre partie est en cours » ; mention « Pendant ta partie… » sur la
      liste ; dans la ludothèque, le ▶ d'un jeu est grisé avec son explication au survol.
- [x] 4. Quitte Minecraft : la carte revient à « ▶ Jouer » (au plus ~1 min après, la grâce de 60 s) ; si Prism reste
      ouvert, un message « Tu peux fermer la fenêtre de Prism Launcher ». (Je regarde ensuite le journal : java apparu,
      jeu lancé, fin, session début/fin.) Pendant cette minute, un nouveau « ▶ Jouer » peut être refusé
      (« Minecraft est en cours ») : c'est voulu, Firehouse est encore prévenu de la fin.
- [x] 5. Prism ouvert SEUL (sans jeu) : la carte dit « Prism Launcher est déjà ouvert : ferme-le, puis relance. »
- [x] 6. Minecraft lancé par ton raccourci du Bureau : la carte propose « ▶ Reprendre la partie » ; un clic → « ▶ En
      cours » ; quitte → « ▶ Jouer ».
- [ ] 7. (au canapé, plus tard) la fenêtre dit « Appuie sur… » et prévient « clavier et souris » ; retour à Taodbox.

## ⏳ Attente des boutiques et reprise d'une partie (0.237.0)
Steam a déjà installé les composants de Palworld sur Venkman : l'attente longue ne se reproduira pas avec lui (elle a
été essayée en simulation). Ce qui reste à voir chez toi :
- [x] 1. Carte Palworld (serveur allumé) ▸ « ▶ Jouer » ▸ « ▶ Lancer Palworld » : Palworld s'ouvre en quelques secondes,
      la carte dit « ▶ En cours ». Rejoins le serveur, puis quitte le jeu : la carte revient à « ▶ Jouer ». (Je regarde
      ensuite le journal : partie suivie, début et fin annoncés à Firehouse.) — 01/12 : lancement immédiat ✅, mais la
      partie n'a jamais fini (Frogtend pris pour un enfant du jeu, corrigé en 0.237.1). Refait le 01/12 avec la 0.237.1
      ✅ : partie finie et comptée (103 s), juste après la mise à jour.
- [x] 1 bis. (0.237.1) Pendant la partie de Palworld, onglet « Serveurs » : la liste s'affiche (jamais bloquée sur
      « Lecture des serveurs… ») avec « Pendant ta partie, la liste n'est pas remise à jour » ; la carte Palworld dit
      « ▶ En cours ». Après avoir quitté le jeu, la mention disparaît et la carte revient à « ▶ Jouer ». — 01/12 ✅,
      sauf la fin : la carte proposait « ▶ Reprendre la partie » d'un jeu fermé (corrigé en 0.237.2).
- [ ] 1 ter. (0.237.2) Lance Palworld depuis la carte, puis quitte-le : la carte revient TOUT DE SUITE à « ▶ Jouer »
      (jamais « ▶ Reprendre la partie »).
- [x] 2. Reprise : ouvre Palworld DEPUIS STEAM (pas depuis Frogtend). La carte du serveur propose « ▶ Reprendre la
      partie » ; un clic : la carte passe à « ▶ En cours ». Quitte le jeu : elle revient à « ▶ Jouer ». — 01/12 ✅
      (journal : partie rattrapée, finie et comptée) ; « Reprendre » restait ~1 min à la fin, car encore en 0.237.1.
- [ ] 3. (plus tard, avec un jeu qui installe des composants au premier lancement) la fenêtre « ⏳ Steam prépare… »
      apparaît, le temps avance, et le jeu est suivi quand il s'ouvre.

## 🎮 Serveurs de jeux : installer et jouer à Palworld (0.236.0, lot Serveurs SV4)
Toujours avec toi devant l'écran : Frogtend ouvre Steam et le jeu.
- [x] 1. Serveur Palworld allumé : la carte a un bloc « 🎮 Pour jouer » avec « ▶ Jouer » (ou « ⬇ Installer Palworld »
      si le jeu n'est pas installé sur ce PC). Un seul bouton principal sur la carte.
- [x] 1 bis. « ⬇ Installer Palworld » → confirmation → Steam installe ; la carte dit « ⏳ Steam installe Palworld… »
      puis passe seule à « ▶ Jouer » (validé par Seb le 30/11 sur Venkman).
- [x] 2. « ▶ Jouer » : une fenêtre « Comment rejoindre » montre les étapes, l'adresse et le mot de passe EN CLAIR, en
      grand, avec « ▶ Lancer » choisi d'office et « 📋 Copier l'adresse ». « Annuler » ne lance rien.
- [~] 3. (30/11 : rejoindre le serveur MARCHE ; mais 1er lancement > 3 min à cause de l'installation de VC++ par
      Steam → partie non suivie ; à refaire après la correction) « ▶ Lancer » : Palworld s'ouvre par Steam (moins de 3 minutes) ; la carte dit « ▶ En cours ». Dans le jeu :
      « Rejoindre une partie multijoueur », coller l'adresse, taper le mot de passe : tu arrives sur le serveur.
      Quitter le jeu : la carte revient à « ▶ Jouer ». (Je regarde ensuite le journal : début et fin de session.)
- [ ] 4. Palworld apparaît dans la ludothèque (jeux du PC), SEUL : aucun autre jeu Steam n'est ajouté.
- [ ] 5. Serveur éteint : pas de « ▶ Jouer » ; « ▶ Allumer le serveur » reste le bouton principal.
- [ ] 6. (canapé, plus tard) Taodbox ▸ « 🕹 Serveurs » ▸ Palworld : « ▶ Jouer » à la manette, fenêtre lisible de loin,
      « Lancer » avec A, B annule.

## 🕹 Serveurs de jeux : éteindre, redémarrer (0.235.0, lot Serveurs SV3)
- [x] 1. En admin, serveur allumé (personne dessus) : « 🔄 Redémarrer » et « ⏹ Éteindre » sous l'état. « ⏹ Éteindre » :
      une fenêtre dit « Personne n'est connecté… » et « Annuler » est choisi d'office. Confirmer : la carte dit
      « ⏹ Il s'arrête… », puis « ✅ Serveur éteint. » et « Éteint » (moins d'une minute).
- [x] 2. « ▶ Allumer le serveur » pour le rallumer, puis « 🔄 Redémarrer » : « 🔄 Il redémarre… », puis « Il démarre… »
      et « Allumé ».
- [x] 3. Pendant un arrêt, aller dans un autre onglet puis revenir : la carte dit toujours « Il s'arrête… », et le
      message de fin s'affiche quand même.
- [ ] 4. (canapé, plus tard) Taodbox ▸ « 🕹 Serveurs » : les mêmes boutons à la manette ; deux appuis rapides sur A
      dans la fenêtre n'éteignent pas.

## 🕹 Serveurs de jeux : demander, accepter, refuser (0.234.0, lot Serveurs SV2)
Il faut un serveur ÉTEINT (l'arrêter depuis le cockpit de Firehouse) et, pour les étapes 2 à 4, un deuxième compte
qui n'est ni avancé ni admin (un profil de la famille).
- [x] 1. En admin, serveur éteint : la carte montre « ▶ Allumer le serveur ». Cliquer : « ✅ Le serveur s'allume »,
      la carte passe à « Il démarre… » puis « Allumé » (en une ou deux minutes).
- [ ] 2. Avec l'autre compte, serveur éteint : « ▶ Demander à l'allumer » → « ✅ Demande envoyée… », la carte dit
      « ⏳ Tu as demandé le démarrage » avec « Annuler ma demande ». Annuler : la demande disparaît.
- [ ] 3. Redemander avec l'autre compte, puis en admin : la carte montre la demande avec « ✅ Accepter et allumer » et
      « ✖ Refuser ». Refuser avec un petit mot : chez l'autre compte, « ✖ Ta demande n'a pas été acceptée : <le mot> ».
- [ ] 4. Redemander, puis en admin « ✅ Accepter et allumer » : le serveur démarre.
- [ ] 5. (canapé, plus tard) Taodbox ▸ « 🕹 Serveurs » : les mêmes boutons à la manette ; « ✖ Refuser » ouvre une liste
      dont le premier choix est « Ne pas refuser ».

## 🕹 Serveurs de jeux : voir (0.233.0, lot Serveurs SV1)
- [x] 1. Mettre à jour. Onglet « 🕹 Serveurs » (3e onglet) : deux cartes, Minecraft « Hikari no Sekai » et Palworld,
      avec leur image, « Allumé » ou « Éteint » et depuis quand, le nombre de joueurs.
- [x] 2. Ouvrir « Caractéristiques » d'une carte : la liste s'affiche dans l'ordre (Version, Mode, Difficulté…).
- [x] 3. Palworld : « 👁 Afficher » montre le mot de passe, « 📋 Copier » le copie (coller dans le Bloc-notes pour
      vérifier) ; « 📋 Copier l'adresse » copie pal-1.ecto1.me:8211.
- [x] 4. En admin : les pseudos des joueurs connectés s'affichent sous le nombre (s'il y en a).
- [ ] 5. (canapé, plus tard) Taodbox ▸ « 🕹 Serveurs » dans la rangée des consoles : les cartes en grand, la croix
      passe d'une carte à l'autre, B revient aux jeux.

- [x] 1. Mettre à jour. Page Boutiques ▸ « 🔄 Mettre à jour mes jeux GOG » : une fenêtre « ⏳ Lecture de tes jeux
      GOG… » apparaît avec une barre qui bouge et le bouton « Annuler » déjà choisi ; elle se ferme seule à la fin,
      puis le message habituel.
- [x] 2. Recommencer et appuyer sur « Annuler » pendant la lecture : le bouton dit « Arrêt… », la fenêtre se ferme
      peu après, message « Lecture de tes jeux GOG arrêtée… » ; aucune ligne « Liste partielle » ; les jeux sont
      toujours là ; un nouveau « Mettre à jour » marche normalement.
- [x] 3. « ➕ Ajouter un compte GOG », puis « Annuler » dans Frogtend AVANT de te connecter : la page de GOG se ferme,
      message « Ajout annulé : aucun compte GOG ajouté. »
- [x] 4. Cliquer à côté de la fenêtre d'attente : rien ne se passe (seul Annuler arrête).
- [ ] 5. (canapé, plus tard) Au bureau à la manette : B arrête comme Annuler.

- [x] 1. Mettre à jour. Sur la carte d'un PETIT jeu GOG possédé et pas installé (Another World 20th), « ⬇ Installer » :
      la fenêtre d'accord dit la taille, la langue, le dossier et l'autorisation de Windows ; Annuler ne fait rien.
- (28/11 : 1er essai refusé « pas signé par GOG » à tort — corrigé en 0.231.1, sujet réel « GOG  sp. z o.o ».)
- (28/11, 0.231.1 : Non à Windows donnait « annulée, code 2 » : invite de l'installeur lui-même, asInvoker, Inno 5.6.2 — corrigé en 0.231.2, toujours « runas ».)
- [x] 2. Refaire « ⬇ Installer », accepter, puis répondre NON à Windows : « Installation annulée : tu as répondu Non… »,
      rien n'est installé, l'installeur est gardé.
- (28/11, 0.231.2 : Oui → jeu installé (journal « succeeded »), puis plantage 0xC000041D de l'installeur après « Notify launcher » Galaxy → annoncé à tort comme échoué ; barre immobile — corrigés en 0.231.3. Another World reste à rattacher par ⬇ Installer.)
- (28/11, 0.231.3 : la carte montrait déjà ▶ Jouer (relue du registre) ; installeur de 123 Mo resté, pas de marque — rattrapage à la relecture du PC en 0.231.4.)
- [x] 3. Recommencer et répondre OUI : progression, « Installation… », puis « ✅ … est installé : ▶ Jouer » ; aucune
      fenêtre de l'installeur à cliquer ; ▶ Jouer lance le jeu directement, sans Galaxy.
- [x] 4. Le dossier du jeu existe là où l'accord l'a dit ; l'installeur a été effacé. (vérifié le 28/11 après le rattrapage 0.231.4 : marque et journal d'Inno dans .frogtend-gog, dossier des installeurs retiré)
- [ ] 5. (Plus tard) Un jeu plus gros : « ⏹ Arrêter l'installation » pendant le téléchargement, fermer Frogtend,
      rouvrir, « ⬇ Installer » : ça reprend là où c'était.
- [ ] 6. (Plus tard) Un jeu avec un DLC possédé : proposé et coché, installé après le jeu.
- [ ] 7. (Canapé, plus tard) La carte « ⬇ À installer » : l'accord prévient pour le clavier ou la souris ; l'invite de
      Windows passe devant.

## 🧩 La page des mods d'un jeu (0.230.0)
- [x] 1. Mettre à jour. Fiche de Mario Kart 8 Deluxe : la bande ne montre qu'un résumé et « 🧩 Ouvrir les mods (363) » ;
      le clic ouvre la page ; Échap revient, et le bouton est de nouveau choisi.
- [x] 2. Page : les onglets avec leur nombre ; un filtre, puis le même bouton pour l'enlever ; taper « donkey » dans la
      recherche ; Échap vide le champ.
- [x] 3. Flèches haut/bas dans la liste, le détail à droite suit ; « Voir 50 de plus ».
- [x] 4. « Tout télécharger ici » sur un onglet : seuls les ⭐ cochés, « Tout cocher / Tout décocher », le total change ;
      Annuler.
- [ ] 5. (Canapé, plus tard) Y ▸ « 🧩 Mods » : s'ouvre tout de suite ; LB/RB ; A déplie, B replie puis revient.

## 🎵 Version d'un jeu Switch tout-en-un (0.229.2)
- [x] 1. Mettre à jour. Fiche de Mario Kart 8 Deluxe : la ligne « 🎵 La version du jeu utilisée n'est pas connue… » a
      disparu ; le bloc 📦 dit « Mise à jour comprise dans le fichier du jeu, utilisée par Eden ».
- [x] 2. Éteindre puis rallumer DK Summit : la fenêtre annonce « + 39,1 Mo de musiques ». (Suite : bloc 0.229.0.)

## 📦 Mario Kart 8 Deluxe pris pour un jeu PC (0.229.1)
- [x] 1. Mettre à jour. Fiche de Mario Kart 8 Deluxe ▸ ⚙ Gérer le jeu : la ligne « 📦 Refaire l'installation (rien
      n'est retéléchargé) » est là, et « 🎯 Changer ce qui lance le jeu » n'y est plus.
- [x] 2. La choisir : aucune fenêtre « Qu'est-ce qui lance… ? » ; le message « ✅ … est prêt : il se lance par
      l'émulateur de son système ». La fiche ne dit plus « Le fichier de ce jeu est introuvable ».
- [ ] 3. Le fichier .xci est toujours là, même nom, même taille (12 Go) ; ▶ Jouer lance le jeu dans l'émulateur.
- [ ] 4. ⚙ Gérer le jeu : « Refaire l'installation » n'y est plus.

## 🎵 Musiques des mods de Mario Kart 8 Deluxe (0.229.0, contrat 1.55) — essai avec Seb
- [x] 1. Mettre à jour. Fiche de Mario Kart 8 Deluxe ▸ Mods : « DK Summit » ; l'allumer (ou le télécharger) : la
      fenêtre annonce « + 39,1 Mo de musiques ». Oui.
- [x] 2. Lancer le jeu dans EDEN (c'est l'émulateur réglé chez Seb) : il démarre ; l'agent vérifie le dossier « !Firehouse -
      musiques » (fichier, taille, empreinte) et la version 3.0.1 lue.
- [x] 3. Faire une course sur GCN ROYAUME SORBET (Coupe Feuille, 2e course) : c'est le circuit DK Summit, avec SA
      musique dès la première seconde ; passer le « dernier tour » ; menus et résultats sans plantage.
- [ ] 4. Fiche : « 🎵 Musiques de 1 mod, préparées par Firehouse ».
- [x] 5. Éteindre DK Summit, relancer : musique d'origine, le dossier « !Firehouse - musiques » a disparu.
- [ ] 6. (Plus tard) La même chose dans Ryubing, et au canapé.

## ▶ Jeux GOG lancés sans Galaxy (0.228.0, lot C4c-1)
- [x] 1. Mettre à jour, GOG Galaxy FERMÉ. Fiche de Cyberpunk : sous ▶ Jouer, la phrase « Lancé directement, sans GOG
      Galaxy… ». ▶ Jouer : le jeu démarre SANS l'écran noir du lanceur de CD Projekt, et Galaxy ne s'ouvre pas.
- [x] 2. Pendant la partie : le menu en jeu s'ouvre ; « Quitter » ferme bien le jeu (ou quitter depuis le jeu).
- [x] 3. Après la partie : Galaxy toujours fermé ; le bloc 🧩 Mods n'est PAS bloqué ; l'agent regarde le journal
      (temps de jeu, fin de session, abri des parties) et si un service de Galaxy s'est réveillé.
- [x] 4. Un autre jeu GOG (Horizon Zero Dawn par exemple) : il démarre directement aussi.
- [ ] 5. (Canapé, plus tard) Les étapes 1 à 3 depuis Taodbox, à la manette.

## 🧩 Les mods remis se voient (0.227.1)
- [x] 1. Mettre à jour, GOG Galaxy fermé. Fiche de Cyberpunk ▸ 🧩 Mods : une partie « 🧩 Dans le jeu (1) » avec
      « (4k) Immersive Bullet Holes », puis « Mods retirés (283) ».
- [x] 2. « 🧹 Retirer » sur « (4k) Immersive Bullet Holes » : il quitte « Dans le jeu » et revient dans « Mods retirés ».
      La barre montre l'étape et le compteur dès le départ.
- [x] 3. Ouvrir GOG Galaxy, revenir sur la fiche : la raison (« Ferme GOG Galaxy d'abord ») est juste au-dessus des
      listes ; fermer Galaxy, « 🔁 C'est fait, revérifier » : les boutons reviennent.

## 🧩 Retirer les mods de Vortex (0.227.0, lot M1) — banc d'essai : Cyberpunk 2077
- [x] 1. Mettre à jour Frogtend. Vortex et GOG Galaxy FERMÉS. Fiche de Cyberpunk 2077 : un bloc « 🧩 Mods : 284 mods
      posés par Vortex · ⚠ le jeu ne démarre plus » ; en l'ouvrant : « mis à jour (2.21 → 2.50) », « Cyber Engine
      Tweaks » refusé, « RED4ext » s'arrête en chargeant « ArchiveXL », puis le bouton « 🧹 Retirer les mods de Vortex ».
- [x] 2. Cliquer « 🧹 Retirer les mods de Vortex » : la fenêtre explique tout, « Annuler » est choisi d'office.
      Confirmer : parties à l'abri, puis « N fichiers sur 2 014 » ; à la fin « ✅ 284 mods retirés », « 1 fichier laissé
      tel quel », et le rappel de désinstaller Vortex. Plus aucune alerte « ne démarre plus ».
- [x] 3. Lancer Cyberpunk : il démarre, SANS mods. (Ne pas écraser une partie faite avec des mods : en créer une neuve.)
- [x] 4. Revenir sur la fiche ▸ « ↩ Remettre » sur un petit mod : il revient dans le jeu (le bloc le
      dit). Pour le re-retirer : « ↩ Tout remettre », puis de nouveau « 🧹 Retirer » (rien de plus fin en M1).
- [ ] 5. Désinstaller Vortex (Paramètres de Windows ▸ Applications ▸ Vortex ▸ Désinstaller). Son dossier
      « D:\LaunchBox\Modding\Vortex Mods » reste là.
- [ ] 6. (Canapé, plus tard) Taodbox ▸ Y ▸ ⚙ Réglages du jeu de Cyberpunk : le même bloc, à la manette.

## 🛟 Rattrapage des parties jouées hors de Frogtend (0.226.0, lot S7)
- [x] 1. Options ▸ Sauvegarde : l'interrupteur « 🛟 Rattraper les parties jouées hors de Frogtend » est allumé.
- [ ] 2. FERMER Frogtend. Lancer Cyberpunk depuis sa boutique (pas depuis Frogtend), sauvegarder en jeu, quitter.
      Rouvrir Frogtend : « 🛟 1 jeu rattrapé » ; s'il y a plusieurs profils sur ce PC, la question « C'est toi qui as joué
      à « Cyberpunk 2077 » ? » (répondre Oui) ; fiche ▸ 📁 : « Dernier abri : aujourd'hui à HH:MM, rattrapé ».
- [ ] 3. Fermer et rouvrir Frogtend sans jouer : aucun message, aucun nouvel abri.

## 🎮 Moteur signalé à Firehouse (0.225.1)
- [x] 1. Mettre à jour, ouvrir la fiche de What a Legend! ▸ 📁 Où sont mes parties : rien de visible ne change ; le
      journal dit « moteur renpy signalé à Firehouse : retenu » (vérifié par l'agent).

## 🎮 Parties selon le moteur du jeu (0.225.0, lot S6)
- [x] 1. Fiche de What a Legend! ▸ 📁 Où sont mes parties : « d'après le moteur Ren'Py », deux endroits (un dans
      AppData\Roaming\RenPy, un dans le dossier game\saves du jeu).
- [x] 2. Jouer à What a Legend!, sauvegarder en jeu, quitter, attendre 1 à 2 minutes : « 🛟 Tes parties de « What a
      Legend! » sont à l'abri » ; un abri 🏁 dans « 🛟 Mes abris ».
- [x] 3. Fiche de Cyberpunk ▸ 📁 : rien n'a changé (mêmes endroits qu'avant, pas de moteur affiché).
- [x] 4. Options ▸ Sauvegarde ▸ « 💾 Sauvegarder maintenant » : quelques fichiers envoyés, aucun « À réessayer ».

## 📥 Reprendre ses parties depuis Firehouse (0.224.0, lot S5)
- [x] 1. Fiche de Cyberpunk ▸ 📁 Où sont mes parties : un bouton « 📥 Reprendre mes parties de Firehouse ». Le cliquer :
      une fenêtre annonce le nombre de fichiers et de Mo ; accepter : « tes parties sont déjà à leur place » (rien
      n'a changé depuis la dernière sauvegarde), aucun fichier touché.
- [x] 2. Options ▸ Sauvegarde : éteindre « 🛟 Mettre mes parties à l'abri sur ce PC après chaque partie » ; jouer à
      Cyberpunk, sauvegarder en jeu, quitter ; rallumer l'interrupteur.
- [x] 3. Fiche de Cyberpunk ▸ 📁 ▸ « 📥 Reprendre mes parties de Firehouse » : la fenêtre de CONFLIT montre « Sur ce
      PC » et « Chez Firehouse » (dates, tailles, aucun chemin), le focus est sur « Garder celle de ce PC » ; choisir
      « Garder celle de ce PC » : ta nouvelle partie est toujours là dans le jeu. (Cyberpunk crée un NOUVEAU dossier à
      chaque sauvegarde : pour un conflit, sauvegarder PAR-DESSUS une sauvegarde manuelle déjà envoyée.)
- [ ] 4. (reportée par Seb le 24/11, à faire à la prochaine session canapé) Taodbox ▸ Cyberpunk ▸ parties : le même bouton se choisit à la manette, la fenêtre de conflit se pilote à la
      croix, A valide, B = « Décider plus tard ».

## ☁ Parties des jeux PC chez Firehouse (0.223.0, lot S4)
- [x] 1. Options ▸ Sauvegarde : « Place chez Firehouse » montre environ 30,7 Mo sur 100 Go, « pour tous tes profils et
      tous tes PC ».
- [x] 2. « 💾 Sauvegarder maintenant » : une fenêtre demande « Envoyer … de parties à Firehouse ? » avec environ
      435 Mo et le nombre de fichiers, et la place chez Firehouse ; « Envoyer ».
- [x] 3. À la fin : « ✅ Sauvegardé : N fichier(s) envoyé(s)… » ; la place a monté d'environ 435 Mo ; ni « À
      réessayer » ni « Clé du profil » dans Options ▸ Sauvegarde.
- [x] 4. « 💾 Sauvegarder maintenant » une seconde fois : vite fini, « rien n'avait changé ».
- [x] 5. Jouer un peu à Cyberpunk, sauvegarder en jeu, quitter : l'abri se fait, puis la sauvegarde automatique
      n'envoie que la nouvelle partie, sans rien demander.

## 🛟 Abri automatique des parties (0.222.0, lot S3)
- [x] (validé par Seb le 23/11) 1. Options ▸ Sauvegarde : l'interrupteur « 🛟 Mettre mes parties à l'abri sur ce PC après chaque partie (pour
      tous tes jeux PC) » est allumé.
- [x] (validé par Seb le 23/11 ; vérifié sur le disque : fiche emplacements/apres_partie, complète, 192 fichiers, sans nom d utilisateur) 2. Jouer quelques minutes à Cyberpunk (sauvegarder en jeu), quitter, attendre 1 à 2 minutes : un court message
      « 🛟 Tes parties de « Cyberpunk 2077 » sont à l'abri. » ; sur la fiche ▸ 📁 : « 🛟 Dernier abri : aujourd'hui à
      HH:MM, après une partie », et un abri 🏁 dans « 🛟 Mes abris ».
- [x] (validé par Seb le 23/11) 3. Relancer Cyberpunk et quitter SANS sauvegarder : aucun message, aucun nouvel abri.
- [x] (validé par Seb le 23/11) 4. Pendant que le jeu tourne : « 👥 Changer de joueur » est refusé avec un message clair.
- [x] (validé par Seb le 23/11) 5. Taodbox ▸ un jeu PC ▸ ⚙ : l'interrupteur se règle à la manette ; l'éteindre, jouer, quitter : aucun abri ;
      le rallumer.
- [ ] (reporté le 23/11 : les mods PC (0.81 à 0.89) n'ont jamais été essayés avec Seb ; à faire avec la séance « Mods dans les jeux Steam » ; couvert par les tests) 6. Un jeu PC qui a un mod (ou un mod à installer) : ajouter/retirer un mod ▸ « 🛟 Tes parties d'abord… » puis le
      mod ; un abri 🛠 « avant un changement de mod » apparaît.
- [x] (validé par Seb le 23/11) 7. Age of Empires IV, parties remises « en ligne seulement » par OneDrive : après une partie, pas de
      téléchargement ; une ligne sur la fiche dit que des fichiers sont dans ton nuage (le message, une seule fois).

## ☁ Parties dans OneDrive et affiches (0.221.1)
- [x] 1. Fiche d'Age of Empires IV ▸ 📁 : « 9 fichiers · 180,2 Mo — dans ton nuage OneDrive, pas sur ce PC ».
- [x] 2. 🛟 : la fenêtre propose « ☁ Télécharger depuis OneDrive puis mettre à l'abri (9 fichiers · 180,2 Mo) » et
      « Annuler » ; choisir Télécharger : « Téléchargement depuis OneDrive… N/9 », puis « … (dont 9 téléchargés depuis
      OneDrive) » et un abri daté ; la ligne 📁 ne dit plus « dans ton nuage ».
- [x] 3. Ouvrir Taodbox puis revenir à la ludothèque : TerraScape garde son affiche (après une ouverture du profil
      pour qu'elle revienne une première fois).

## 🛟 Mettre mes parties à l'abri (0.221.0, lot S2)
- [x] (validé par Seb le 22/11 ; vérifié sur le disque : 189 fichiers, 253 Mo, fiche sans chemin du PC ni nom d utilisateur) 1. Fiche de Cyberpunk ▸ 📁 ▸ 🛟 « Mettre mes parties à l'abri » : « Frogtend compte tes parties… », puis l'annonce
      (N fichiers, taille, « rangées dans ton profil »), puis après ton oui « Copie en cours… » et un abri daté dans
      « 🛟 Mes abris ».
- [x] (validé par Seb le 22/11) 2. Recommencer tout de suite : « Déjà à l'abri », aucune nouvelle date dans la liste.
- [x] (validé par Seb le 22/11 : refus pendant le jeu ; après la fermeture, il a fallu attendre un peu plus) 3. Jeu lancé (ou fermé il y a moins d'une minute), puis 🛟 : refus clair ; une minute après la fermeture : ça passe.
- [x] (validé par Seb le 22/11) 4. Taodbox ▸ même jeu ▸ 📁 : la croix atteint 🛟, A ouvre la fenêtre, B annule sans rien copier, A sur « Mettre à
      l'abri » copie.
- [x] (validé par Seb le 23/11 en 0.221.1 : rapatriement proposé, 9/9 téléchargés, abri daté) (22/11 : 9 fichiers seulement dans OneDrive, « Rien à mettre à l'abri » ; Seb : proposer de les rapatrier → 0.221.1) 5. Age of Empires IV (parties sous OneDrive) ▸ 🛟 : annonce correcte ; des fichiers « en ligne seulement » sont
      signalés et non copiés.
- [ ] (sauté le 23/11 : aucun ancien abri Steam sur Venkman, seuls Dune et les abris du 22/11 ; couvert par les tests) 6. Un jeu Steam déjà mis à l'abri avant cette version ▸ 📁 : l'ancien abri porte « Frogtend ne sait plus d'où
      venaient N de ces fichiers… ».

## 📁 Où sont mes parties (0.220.0, lot S1)
- [x] (validé par Seb le 22/11) 1. Fiche de Cyberpunk 2077 ▸ « 📁 Où sont mes parties » : le dossier Saved Games\CD Projekt Red\Cyberpunk 2077,
      ses fichiers et leur taille, « d'après Firehouse ».
- [x] (validé par Seb le 22/11) 2. « 📂 Ouvrir le dossier » : l'Explorateur s'ouvre sur ce dossier.
- [x] (validé par Seb le 22/11 en 0.220.1 ; en 0.220.0 « Users\(UserID)\Savegames » était affiché) 3. Un jeu qui range ses parties dans Documents\My Games (sous OneDrive, ex. Age of Empires IV) : le dossier et ses
      fichiers sont comptés (pas « vide »).
- [ ] 4. Refermer puis rouvrir la fiche : la section revient tout de suite.
- [x] (validé par Seb le 22/11 : 3 dossiers, 1 fichier .save trouvé sans avoir joué) 5. Un jeu Epic installé (TerraScape) : ses dossiers LocalLow\Bitfall Studios\TerraScape.
- [x] (validé par Seb le 22/11 : Palindrome Syndrome) 6. Un jeu inconnu de Firehouse : la phrase « Firehouse ne connaît pas encore… ».
- [x] (validé par Seb le 22/11) 7. Un jeu d'émulateur (SNES…) : aucune section « 📁 Où sont mes parties ».
- [x] (validé par Seb le 22/11) 8. Taodbox ▸ un jeu PC ▸ ⚙ Gérer ▸ « 📁 Où sont mes parties » : la croix passe d'une ligne à l'autre, B revient.
- [ ] (sauté le 22/11 : pas d'autre profil sous la main ; couvert par les tests « deux profils ») 9. Changer de profil et ouvrir la même fiche : l'autre profil n'a rien hérité.

## 🟣 Plusieurs comptes GOG (0.219.0, lot C4b)
- [x] (validé par Seb le 22/11 : pseudo lu, 88 jeux, « celui du jeu offert », ligne « Galaxy sur un autre compte ») 1. 🛒 Boutiques ▸ 🟣 Mon compte GOG : ton compte actuel est une ligne (pseudo ou « Compte GOG 1 », environ 88
      jeux, « celui du jeu offert ») ; AUCUN numéro affiché.
- [x] (validé par Seb le 22/11 : compte Hotmail ajouté, 207 jeux lus, 295 en tout ; Google pas encore essayé) 2. « ➕ Ajouter un compte GOG », te connecter avec le compte de GOG Galaxy (Google). Si Google refuse : le message
      « définis un mot de passe sur gog.com » apparaît.
- [x] (validé par Seb le 22/11 en 0.219.2 : plus de carte à numéro, 197 jeux sur le compte Galaxy, jaquettes) 3. (0.219.1 : plus aucune carte « Jeu GOG <numéro> » ; le compte Galaxy compte 197 jeux comme GOG Galaxy) Après l'ajout : « ✅ Compte GOG « … » ajouté », environ 197 jeux ; Cyberpunk et Horizon avec leur jaquette, une
      seule carte chacun ; la ligne « GOG Galaxy est ouvert sur un autre compte » disparaît.
- [x] (validé par Seb le 22/11) 4. Ajouter le même compte une 2e fois : « Ce compte GOG est déjà dans Frogtend ».
- [x] (validé par Seb le 22/11 : « Rien de nouveau », 2 comptes lus, 285 jeux ; rien à la réouverture) 5. « 🔄 Mettre à jour mes jeux GOG » : UN seul message ; fermer et rouvrir Frogtend : aucune fausse « connexion
      expirée ».
- [x] (validé par Seb le 22/11 : avertissement sur Brigador ; A Plague Tale, du compte Galaxy, ouvre Galaxy sans avertir) 6. « ⬇ Installer » un jeu du compte Hotmail : fenêtre « Installer avec GOG Galaxy ? » ; « Annuler » ne fait rien ;
      même essai à la manette dans Taodbox.
- [ ] (22/11 : Cyberpunk lancé par Galaxy PUIS le lanceur de CD Projekt, écran noir ; Seb veut le lancement direct → nouveau C4c) 7. « ▶ Jouer » un jeu installé du compte Galaxy : il se lance comme avant, par Galaxy.
- [x] (validé par Seb le 22/11 : oubli puis ajout de nouveau ; demande : une fenêtre d'attente pendant la lecture) 8. « Oublier » le compte ajouté : confirmation, message, le focus va sur « ➕ Ajouter » ; les jeux restent ; puis
      le rajouter.
- [x] (vérifié le 22/11 sur le journal de Seb : aucun pseudo, numéro de compte ni jeton ; dossier navigateurs-gog vide) 9. Le journal (« import GOG ») : aucun pseudo, aucun jeton, aucun numéro de compte ; plus de dossier
      `navigateurs-gogjout-…` dans le profil.

## 🟣 GOG comme dans GOG Galaxy (0.218.0, lot C5)
- [ ] 1. Ouvrir Frogtend (déjà connecté à GOG) : dans les minutes qui suivent (la première fois, Frogtend lit la fiche
      de chaque jeu : jusqu'à ~3 minutes ; s'il n'a pas fini, il continue à l'ouverture suivante), un message « 🎮 N jeux
      de ton compte GOG ajoutés… » ; AUCUNE fenêtre ne s'ouvre.
- [ ] 2. Ma ludothèque, filtre GOG : environ **197 jeux** (le nombre de GOG Galaxy, filtre GOG.com, possédés) ; dis-moi
      le nombre exact.
- [ ] 3. **Horizon Zero Dawn** et **Cyberpunk 2077** sont là, une seule carte chacun, avec leur jaquette VERTICALE
      (comme dans Galaxy) ; aucun « … - Amazon Prime » ni DLC en carte à part.
- [ ] 4. Pas de doublon avec tes jeux GOG installés ; ceux-ci restent « installés ».
- [ ] 5. 🛒 Boutiques ▸ « 🔄 Mettre à jour mes jeux GOG » : « Rien de nouveau ». Fermer et rouvrir Frogtend : pas de
      message.
- [ ] 6. Le journal (« import GOG (bibliothèque Galaxy) ») : envoie-moi la ligne entière (types, gardés, écartés et
      leurs titres) pour la comparer avec les 197 de Galaxy. Il ne contient ni ton compte ni aucun jeton.
- [ ] 7. Si « connexion façon Galaxy : pas de code » apparaît au journal : « 🔑 Me reconnecter » dans 🛒 Boutiques, te
      connecter, fermer la fenêtre ; si GOG te redemande de te connecter, sa fenêtre s'affiche au premier plan avec le
      message « 🔑 Connecte-toi à GOG dans sa fenêtre… » : t'y connecter (Google, Discord, Steam ou Xbox marchent aussi).
- [ ] 8. Les 88 jeux de la page « Mes jeux » de gog.com sont TOUS dans la ludothèque (aucun n'est retiré par Frogtend).
- [ ] 9. Si la ligne du bloc GOG dit « Liste partielle de GOG pour l'instant… » : rouvrir Frogtend plus tard ; aucun jeu
      ne doit avoir disparu entre-temps.

## 🟣 Tous les jeux GOG du compte (0.217.0, lot C4a)
> Avant : sur gog.com (connecté), note le nombre de jeux de « Mes jeux » (jeux cachés compris : ils entrent aussi).
- [x] (validé par Seb le 21/11 : pas connecté au départ, donc rien à l'ouverture — normal ; après « Se connecter à GOG » et fermeture de la fenêtre : « 88 jeux ajoutés ») 1. Au premier lancement après la mise à jour (déjà connecté à GOG pour le jeu offert) : après la récupération
      du jeu offert (si elle est cochée), un message « 🎮 N jeux de ton compte GOG ajoutés à ta ludothèque » ; N =
      le nombre de gog.com moins les jeux que GOG Galaxy montrait déjà. Si rien n'arrive : le journal (« import GOG »)
      et une capture.
- [ ] 2. 🛒 Boutiques ▸ « 🟣 Mon compte GOG » (juste sous Steam) : « ✅ Connecté à GOG » ; la ligne dit « N jeu(x) de
      ton compte GOG dans ta ludothèque » ; N = le nombre de gog.com (jeux cachés compris). Prime Gaming garde son
      propre bloc au-dessus, GOG n'y est plus.
- [ ] 3. « 🔄 Mettre à jour mes jeux GOG » : « ⏳ Lecture de tes jeux GOG… » puis « Rien de nouveau : tes jeux GOG
      sont déjà dans ta ludothèque. »
- [ ] 4. Ma ludothèque, filtre GOG : les jeux GOG pas installés sont là, avec leur jaquette (une vignette de GOG si
      Galaxy n'en avait pas) ; AUCUN jeu en double avec ceux de GOG Galaxy ; un jeu GOG installé est « installé ».
- [ ] 5. Un jeu GOG pas installé ▸ « ⬇ Installer » : GOG Galaxy s'ouvre sur le jeu (sans Galaxy : un message le dit,
      et le message des jeux nouveaux finit par « Installe GOG Galaxy pour les installer »).
- [ ] 6. Taodbox : les jeux GOG pas installés sont « ⬇ À installer », jaquettes visibles, sans doublon avec les
      installés.
- [ ] 7. « 🎁 Récupérer » (jeu offert) marche comme avant ; pendant « Lecture… », il attend (grisé, sans perdre le
      focus).
- [ ] 7 bis. Tes 2 jeux GOG installés : leur fiche (panneau des détails) montre TOUJOURS « 🏆 Succès (GOG Galaxy) »
      avec leur nombre, et « 🏆 Voir les succès » ouvre la liste ; leur titre est celui de GOG Galaxy (sans ™).
- [ ] 8. Fermer et rouvrir Frogtend : pas de message (rien de nouveau), les jeux sont toujours là.
- [ ] 9. Connexion expirée (pour l'essayer : « Me reconnecter », te déconnecter sur gog.com dans la fenêtre, la
      fermer) : message « 🔑 GOG ne te montre pas connecté : clique « 🔑 Me reconnecter à GOG »… » ; le bloc montre « 🔑 Connexion
      expirée » et « 🔑 Me reconnecter à GOG » ; tes jeux GOG restent dans la ludothèque. Fermer et rouvrir Frogtend :
      « 🔑 Ta connexion à GOG a expiré… » une fois ; rouvrir encore le même jour : plus de message. Te reconnecter
      puis fermer la fenêtre : « ✅ Connecté à GOG. Rien de nouveau… ».

## 🎮 Steam : oublier et changer de compte (0.216.0, lot C3)
- [x] (validé par Seb le 21/11, 0.216.0) 🛒 Boutiques ▸ Mon compte Steam ▸ « Oublier ce compte » ▸ « Oublier » : message « ✅ Compte Steam oublié… » ; le
      bloc affiche « 🔑 Se connecter à Steam » ; tes 142 jeux Steam sont TOUJOURS dans la ludothèque.
- [x] (validé par Seb le 21/11 : formulaire de connexion affiché, reconnecté) Puis « 🔑 Se connecter à Steam » : la page de Steam demande un compte (formulaire de connexion), elle ne te
      reconnecte PAS toute seule. Te reconnecter avec ton compte : « ✅ Connecté à Steam », aucun jeu perdu.
- [x] (validé par Seb le 21/11) Epic n'a pas bougé : toujours « ✅ Connecté à Epic ».
- [x] (validé par Seb le 21/11) (0.216.1) 🛒 Boutiques : « 🎮 Mon compte Steam » est sous Prime Gaming, avec les autres comptes (plus sous « Mes
      jeux installés ») ; ses boutons marchent comme avant.
- [ ] (si tu as un deuxième compte Steam, plus tard) se connecter avec : ses jeux arrivent, les jeux jamais installés
      ni joués de l'ancien compte partent, les installés/joués restent.

## 🎮 Tous les jeux Steam possédés (0.215.0, lot C2)
- [x] (validé par Seb le 21/11 avec la 0.215.2 : 142 jeux dans la ludothèque) Au premier lancement après la mise à jour (déjà connecté à Steam) : en quelques secondes, un message « 🎮 N jeux de
      ton compte Steam ajoutés à ta ludothèque » ; la grille montre des jeux Steam « pas installés ». Si « 🔑 Connexion
      expirée » apparaît alors que tu es connecté : le journal (« import Steam ») et une capture.
- [x] (validé par Seb le 21/11 : « rien de nouveau », 142 jeux) 🛒 Boutiques ▸ « 🔄 Mettre à jour mes jeux Steam » : « Rien de nouveau » (ou les nouveaux).
- [x] (validé par Seb le 21/11 ; un « Pas de connexion Internet » venait du client Steam lui-même, réglé en relançant Steam) Un jeu Steam pas installé ▸ « ⬇ Installer » : Steam ouvre sa fenêtre d'installation (rien n'est installé sans toi).
- [x] (validé par Seb le 21/11) (0.215.3) Taodbox, taille Grande : la pastille dit « ⬇ À installer » en entier (avant : « À in… »).
- [x] (validé par Seb le 21/11) Taodbox : les jeux Steam pas installés sont « à installer », sans doublon avec les installés ; les jaquettes
      s'affichent.
- [x] (validé par Seb le 21/11) Fermer et rouvrir Frogtend : pas de nouveau message (rien de nouveau), les jeux sont toujours là.

## 🎁 Epic reconnu connecté sans se reconnecter (0.214.1)
- [x] La vérification dit le VRAI état : le 20/11, « pas connecté » était juste (session Epic expirée, Epic demandait
      un clic sur « Ravis de vous retrouver ») ; reconnecté par « 🔑 Se connecter à Epic » : « ✅ Connecté à Epic ».
- [x] Fermer complètement Frogtend, le rouvrir, 🛒 Boutiques, attendre ~20 s : toujours « ✅ Connecté à Epic »
      (la session d'Epic survit à la fermeture). (validé par Seb le 20/11)
- [x] (validé par Seb le 20/11 avec la 0.214.6 : obtenu tout seul, vraiment dans la bibliothèque) 🎁 Mark of the Deep ▸ « Obtenir » (0.214.5) : soit « à toi ! » ET le jeu est vraiment dans la bibliothèque Epic,
      soit la page du jeu s'affiche avec un message « pas pu être obtenu tout seul » (JAMAIS « à toi » sans le jeu).
      0.214.4 : faux « à toi » (corrigé).
- [x] (validé par Seb le 21/11 : Frogtend l'a prévenu, reconnecté) (0.214.2, quand la session Epic expirera un jour) : à l'ouverture du profil, le message « Ta connexion à Epic a
      expiré… » s'affiche ; « Se connecter à Epic » puis un clic sur le compte la rétablit.

## 🔑 Connexion à Steam par sa vraie page (0.214.0, lot C1)
- [x] 🛒 Boutiques ▸ Mes jeux installés ▸ « 🔑 Se connecter à Steam » : la page de Steam s'ouvre ; connexion (code
      Steam Guard si demandé) ; la fenêtre se ferme seule et « ✅ Connecté à Steam » s'affiche. Si une page reste
      bloquée, le journal dit « connexion Steam : page refusée sur « … » ». (validé par Seb le 20/11)
- [ ] Fermer puis rouvrir 🛒 Boutiques (et Frogtend) : toujours « ✅ Connecté à Steam » ; le bloc Secours ne dit plus
      « compte pas encore réglé ».

## 🎁 Jeux offerts déjà possédés (0.213.2)
- [x] (Seb 19/11 : « C'est bon ») 🛒 Boutiques ▸ Jeux offerts : Knightica (et tout jeu offert déjà dans ton compte Epic) montre « ✅ Dans ta
      bibliothèque », plus de bouton « Obtenir ».

## 🏷 Les icônes des boutiques (0.213.0)
- [x] (Seb 19/11 : « Nickel ») Ma ludothèque (Windows) : les pastilles montrent l'icône de Steam, Epic, GOG, Ubisoft, EA au lieu du nom ; Xbox et
      Disque gardent leur nom ; en survolant, « Vient de Steam ».
- [x] (Seb 19/11 : « Nickel ») Le panneau des détails d'un jeu, et Taodbox (coin de la jaquette) : icônes lisibles, ni floues ni minuscules.
- [x] (Seb 19/11 : « Nickel ») (0.213.1) Un jeu de Firehouse : le logo de Firehouse ; un jeu importé du disque : l'icône du disque dur.

## 🔍 Taodbox à la bonne taille (0.212.1, puis 0.212.2)
- [x] (Seb 19/11, 0.212.4 : « Nickel » ; 0.212.1 : deux rangées, mais jaquettes minuscules, ~75 px, 16 par ligne ; en 0.212.2 : la boutique dans le coin, mais images encore ~82 px, 3 rangées, et le bouton Taille écrasé par la règle des deux rangées ; 0.212.3 : 115/140/180 px selon le bouton — « c'est pas mal », mais le cadre orange coupé en bas, corrigé en 0.212.4) Ouvrir Taodbox (écran 1080p) : environ 9 jaquettes par ligne en Moyenne, presque deux rangées visibles, la pastille
      « ⬇ À installer » lisible en entier, la barre des consoles sur une ligne si elle tient.
- [x] (Seb 19/11 : « j'aime les trois », selon l'écran ; Petite d'office ensuite) « 🔍 Taille : Moyenne » en haut : A → Grande → Petite → Moyenne, tout change aussitôt ; le choix est gardé après
      avoir quitté Taodbox ; le même réglage dans ⚙ Options ▸ Apparence.
- [ ] Le menu en jeu (Pause) dans Taodbox : lisible, ni minuscule ni énorme.

## 🛒 Jeux de tes comptes Epic et Ubisoft (0.212.0, lot B)
- [x] (Seb 19/11 : 520, tout bon) Ouvrir ton profil : une fenêtre demande « Ajouter les 500 jeux du compte Epic Games connecté sur ce PC (et 4
      d'Ubisoft) à ta ludothèque ? » ; Oui → un message « 🎮 … jeux de tes comptes … ajoutés » ; la barre Windows passe à
      environ 520 ; filtre « Pas installés » : Epic et Ubisoft (Assassin's Creed III, Splinter Cell…).
- [x] (Seb 19/11 : Epic s'ouvre sur SA bibliothèque filtrée sur le jeu, « Installer » à un clic — noté dans IDEES) Un jeu Epic pas installé ▸ ⬇ Installer : Epic ouvre sa fenêtre d'installation.
- [x] (Seb 19/11 : la fenêtre d'installation d'Epic s'ouvre ; clavier et souris pour la valider, « on fera avec ») Taodbox : les jeux à installer avec la pastille « ⬇ À installer » ; A ouvre l'installation (message ⊞/Guide).
- [x] (Seb 19/11, vu) 🛒 Boutiques : « Epic Games : 500 jeux dans ton compte, dont 1 installé ».
- [x] (Seb 19/11 : seul « Les Sims » vu) Les titres : en survolant la liste, peu de « ? » (21 attendus, ex. « Les Sims? 4 »).

## 🎮 Tes jeux installés entrent seuls (import automatique, lot A) et jeux offerts d'Epic
- [~] (Seb 18/11, 0.211.0 : les 15 jeux SONT entrés — Steam 10, GOG 2, Xbox 3, TerraScape déjà là — MAIS aucun message et la barre de gauche restait à « 2 jeux Windows » : corrigé dans la version suivante, message d'abord puis grille ET barre relues) Ouvrir ton profil, sans rien toucher : un seul message « 🎮 … nouveaux jeux trouvés sur ce PC (…) » ; dans Ma
      ludothèque (Windows), filtre Boutique : **Steam 10** (Age of Empires IV, Batman Arkham Knight, Ghostbusters, GTA V
      Legacy, Mega Man Legacy Collection, MiniRoyale, Resident Evil Village, TerraTech Legion Demo, Disney Afternoon,
      XCOM 2), **Epic 1** (TerraScape), **GOG 2** (Cyberpunk 2077, Horizon Zero Dawn Complete Edition), **Xbox 3**
      (Minecraft for Windows, Minecraft Launcher, Minecraft: Java Edition). Aucun « Steamworks Common Redistributables ».
- [ ] Fermer puis rouvrir ton profil : AUCUN nouveau message (rien de nouveau), et l'ouverture n'est pas plus lente.
- [ ] 🛒 Boutiques : une ligne par boutique (« Epic Games : 1 jeu sur ce PC, relus au démarrage », « Amazon Games :
      lanceur absent »…) ; la clé Steam et GOG Galaxy sont dans « 🛟 Secours », replié.
- [ ] ⚙ Options ▸ Comptes ▸ « 🛒 Mes jeux installés » : la case est cochée ; la décocher puis rouvrir le profil : plus de
      message, rien n'est ajouté.
- [x] (✅ Seb 18/11, 0.211.1 : menu en jeu, quitter, fin comptée ; la manette agit aussi sur le jeu derrière le menu → « ❄ Figer » jeu par jeu, laissé ainsi, noté dans IDEES) (✗ en 0.211.0 : lancé mais jamais vu — dossier WindowsApps = jonction vers D:\LaunchBox\Games\Windows\Minecraft for Windows\Content) Minecraft for Windows ▸ ▶ Jouer : il s'ouvre ; à sa fermeture, « Partie terminée » et du temps de jeu compté (suivi
      de la partie par son dossier, jamais essayé avant).
- [ ] Cyberpunk 2077 ▸ ▶ Jouer (par GOG Galaxy) : le jeu démarre et la partie est suivie.
- [ ] Taodbox : les jeux Steam et Galaxy sont DANS la grille, avec leur pastille (« Steam », « Epic »…), plus de rangées
      à part ; au lancement d'un jeu de boutique, UN seul message, qui dit « appuie sur ⊞/Guide pour revenir à Frogtend ».
- [ ] 🛒 Boutiques ▸ 🎁 Jeux offerts : Knightica affiche « ✅ Dans ta bibliothèque » (plus de « délai dépassé »).
- [ ] « 🔑 Se connecter à Epic » : la fenêtre s'ouvre ; dès que tu es connecté, Frogtend dit « ✅ Connecté à Epic » ; pour
      GOG, Prime et PlayStation, « ✅ Connecté » apparaît après un premier passage (Récupérer / Ajouter les jeux du mois).
- [ ] Dans la fenêtre d'Epic, « Se connecter avec Google » : la petite fenêtre de Google s'ouvre et la connexion
      aboutit (seuls les sites de connexion connus peuvent s'ouvrir ; un autre lien ne fait rien).

## 📊 Compteur d'images, DLC en français, console de Ryubing (0.210.0)
- [ ] Zelda avec Ryubing : plus de fenêtre noire de console au lancement.
- [x] (✅ Seb 18/11) Fire Emblem ▸ 📦 : « Histoire additionnelle - Ombres embrasées », « Nouvelles tenues »… et « Mise à jour 1.2.0 ».
- [ ] Un jeu PS1 (DuckStation) ou PS2 (PCSX2) : bouton Xbox ▸ « Compteur de fluidité » ▸ l'afficher ; quitter puis
      relancer : le compteur est à l'écran ; le cacher de même.

## 🧩 Fiches des mods, confidentialité, noms des DLC (0.209.0)
- [x] (✅ Seb 18/11 ; noms en français demandés à Firehouse, besoin 54) Fire Emblem ▸ 📦 : les DLC s'appellent « Additional Quests », « New Attire »… ; la mise à jour « Version 1.2.0 » ;
      plus de message « dossiers trop profonds ».
- [ ] Zelda ▸ 🧩 Mods : descriptions en français, « ⭐ Recommandé » sur les plus utiles (quand Firehouse a écrit leurs
      fiches).
- [ ] Zelda avec Eden, 1080p allumé : le journal dit que son dossier est renommé (nom neutre « Mod … ») ; le correctif
      est toujours appliqué en jeu.
- [ ] Rejouer sans rien changer : le journal ne fait pas de nouvelle copie des parties.

## 🧩 Mods Switch (0.208.0) — d'abord valider les mods de Zelda dans Firehouse
- [x] (✅ Seb 18/11 : 4 mods) Zelda BotW ▸ panneau 📦 : la partie « 🧩 Mods : … » apparaît sous les mises à jour et DLC, avec les mods validés
      (nom, auteur, licence, description). (Relever la réponse RÉELLE de la route 1.44 pour la doc.)
- [x] (✅ Seb 18/11, rangé et vérifié sur le disque) « ⬇ Télécharger » un mod (ex. 1080p) : la fenêtre annonce la taille ; oui → % visible, puis « 🧩 1 mod prêt ».
- [x] (✅ 18/11 : journal Ryubing « Matching IPSwitch patch '1.6.0.pchtxt' in '1080p' », patch appliqué) Le mod a un interrupteur « ✅ Allumé » ; ▶ Jouer avec Ryubing : le journal dit les parties mises à l'abri, et le
      mod est en place (Ryubing ▸ clic droit sur Zelda ▸ Gérer les mods : coché).
- [x] (✅ 18/11 : journal Eden « Patching NSO for name=main, build_id=8E9978D5… », 1080p ; parties à l'abri) Même chose avec Eden.
- [x] (✅ 18/11, Eden : patch plus appliqué, dossier retiré, parties à l'abri) Éteindre le mod ▸ ▶ Jouer : il n'est plus utilisé (dans l'émulateur : décoché).
- [x] (0.208.1, ✅ Seb 18/11 : fin vue, journal complet — PAS reproduit ; à surveiller : si ça revient, le journal dira où) ⚠ 18/11 : après « Quitter » (menu Frogtend) d'Eden, la partie est restée « en cours » (rien au journal, temps pas compté). Refaire : éteindre/rallumer un mod ▸ Eden ▸ Quitter par le menu → « Partie terminée » ; sinon, m'envoyer les dernières lignes du journal.
- [x] (✅ Seb 18/11 : tout à la manette, retour sur Zelda ; mod éteint puis partie Eden : retiré, abri, fin vue) Taodbox : Y sur Zelda ▸ « 🧩 Mises à jour, DLC et mods » : tout se fait à la croix, A, B ; en revenant, la
      sélection est toujours sur Zelda.
- [ ] Le panneau 📦 de Fire Emblem : les noms des DLC ne sont plus coupés sur trois lignes.

## 📤 Envoi des mises à jour et DLC Switch à Firehouse (0.207.0) — PREMIER ENVOI RÉEL, à faire ensemble
- [x] (✅ Seb 18/11) Fire Emblem et Zelda : AUCUNE ligne 📤, et c'est juste — leur mise à jour et leurs DLC font partie
      de la version servie par Firehouse (il les a déjà ; ce qui vient de Firehouse ne repart jamais).
- [ ] Un jeu Switch dont Firehouse n'a pas un contenu (une mise à jour ou un DLC que TU as posé à côté du jeu, absent
      de Firehouse) ▸ panneau 📦 : la ligne « 📤 Firehouse n'a pas N contenus de ce jeu (X) » et « Les envoyer… ».
      (Relever la réponse RÉELLE de la route 1 pour la doc : elle n'a pas encore de relevé.)
- [ ] « Les envoyer… » : la fenêtre annonce le nombre, le poids et la durée ; choisir « Les envoyer ».
- [ ] Pendant l'envoi : fichier, %, débit, temps restant ; lancer un jeu → « ⏸ En pause pendant la partie », puis
      reprise après.
- [ ] « ✋ Arrêter l'envoi » : il s'arrête ; « Les envoyer… » revient.
- [ ] À la fin : « ✅ Firehouse l'a rangé » ; rouvrir la fiche : le contenu n'est plus proposé. Rapporter le résultat
      à Firehouse (premier envoi réel du contrat 1.42).
- [ ] Un profil MINEUR : aucune proposition d'envoi.

## Switch : le panneau d'Eden dit la vérité (0.206.1)
- [x] (✅ Seb 17/11) Zelda (Eden) ▸ 📦, Pack 1 allumé et Pack 2 éteint : le Pack 2 dit « ⚠ Éteint, mais Eden l'utilise », l'en-tête
      « 3 utilisés (dont 1 éteint qu'Eden garde) ».
- [x] (✅ Seb 17/11) Les deux DLC éteints : « ⬜ Pas utilisé » sur les deux ; ▶ Jouer avec Eden : plus de ligne « DLC Ver. » à
      l'écran titre.

## Switch : interrupteurs des mises à jour et DLC (0.206.0)
- [x] (✅ Seb 17/11) Zelda BotW ▸ panneau 📦 : le DLC Pack 1 (décoché dans Ryubing le 17/11) est « ⬜ Pas utilisé », le Pack 2 et la
      mise à jour « ✅ Utilisé » ; en-tête « 2 utilisés, 1 éteint ».
- [x] (✅ Seb 17/11) Rallumer le Pack 1 : il passe à « ✅ Utilisé » ; ▶ Jouer avec Ryubing : les deux DLC sont là.
- [x] (✅ Seb 17/11 ; Zelda : ses deux DLC ne marchent qu'ensemble, voir IDEES) Éteindre un DLC : une fenêtre de Frogtend prévient ; ▶ Jouer : le DLC n'est plus là (Ryubing) ; le journal dit
      que les parties ont été mises à l'abri.
- [ ] Même jeu avec Eden, un seul DLC éteint : la fiche dit qu'Eden les garde tous ; tous éteints : Eden n'en a plus.
- [ ] Ouvrir Ryubing seul, recocher un DLC éteint dans « Manage DLC », fermer, ▶ Jouer : il est de nouveau retiré
      (c'est le panneau qui décide).

## ▶ Ouvrir l'émulateur seul (0.205.0)
- [x] (✅ Seb 17/11) Zelda BotW ▸ fiche : sous « ▶ Jouer avec… », le bouton « ▶ Ouvrir l'émulateur seul… » ; il demande Eden ou
      Ryubing (⭐ sur celui du jeu).
- [x] (✅ Seb 17/11) Ryubing : il s'ouvre en fenêtre (pas en plein écran), en français, et sa liste montre tes jeux Switch.
- [x] (✅ Seb 17/11, mais notre panneau restait coché → 0.206.0 : Frogtend décide) Clic droit sur Zelda ▸ « Manage DLC » : décocher un DLC, fermer Ryubing, ▶ Jouer : le DLC reste retiré en jeu
      (puis le recocher de la même façon).
- [ ] Pendant qu'il est ouvert : ▶ Jouer grisé avec « 🕹 Ryubing est ouvert : ferme-le pour jouer ».
- [x] (✅ Seb 17/11) Eden seul : fenêtre, ta liste de jeux Switch (et les entrées SD / NAND toujours là).
- [ ] Un jeu PS1 (DuckStation), PS2 (PCSX2) ou GameCube (Dolphin) : l'émulateur seul montre tes jeux ; un dossier
      que tu ajoutes dans sa liste est toujours là après une partie lancée par Frogtend. Dolphin : dis-moi s'il pose
      une question (mise à jour, statistiques) en s'ouvrant.

## Eden : mises à jour et DLC tout seuls (0.204.0)
- [x] (✅ Seb 17/11) Un jeu Switch lancé par Eden qui a une mise à jour ou des DLC (ex. Fire Emblem Three Houses, dont les contenus
      sont dans `D:\LaunchBox\Games\Nintendo Switch Maj & DLC`) : sa fiche ▸ 📦 montre la liste ✅, sans case ni bouton.
      Journal relu : « 1 mise(s) à jour, 6 DLC », contenus lus en 0 ms (cache).
- [x] (✅ Seb 17/11) ▶ Jouer : dans Eden, la colonne « Add-Ons » (ou l'écran titre) montre la mise à jour et les DLC.
- [x] (✅ Seb 17/11) Le lancement n'est pas plus lent ; le journal de Frogtend dit « contenus Switch lus en … ms ».
- [x] (✅ Seb 17/11) Une case à cocher ailleurs (📥 Importer, boutiques) : taille normale, la ligne se coche en cliquant sur son texte.

## Ryubing : mises à jour et DLC tout seuls (0.203.0)
- [ ] Fiche de Zelda BotW ▸ 📦 Mises à jour et DLC : la mise à jour et les 2 DLC (Master Trials, Champions' Ballad)
      sont listés ✅ « utilisés à chaque partie », sans bouton d'accord.
- [x] (✅ Seb 16/11 : écran titre « 1.6.0 » et « DLC Ver 3.0 » ; journal : « mise à jour … ; 2 DLC » ; updates.json et dlc.json relus) ▶ Jouer par Ryubing : le jeu démarre en version 1.5.0 (écran titre, en bas à droite) ; le journal de Frogtend dit
      « Ryubing : mises à jour et DLC du jeu … : mise à jour … ; 2 DLC ».
- [x] (✅ Seb 16/11 : DLC Ver 3.0) En jeu : les DLC sont là (ex. Master Trials : au réveil, quête « EX… » dans le journal des quêtes / objets
      de la Grande Épreuve).
- [ ] (⏳ attend le bouton « Ouvrir l'émulateur seul » : Ryubing lancé seul n'ouvre pas le dossier de la personne) Ryubing ouvert par Frogtend sans jeu : clic droit sur Zelda ▸ Gérer les DLC ▸ en retirer un ; relancer Zelda par Frogtend : il reste retiré.

## Ryubing : son, photo et avance rapide du menu (0.202.1)
- [x] (✅ Seb 16/11, 0.202.1) Zelda BotW par Ryubing ▸ menu ▸ 🔇 Son : le son se coupe, et c'est le JEU qui revient devant (jamais la fenêtre
      de Frogtend) ; recommencer : il revient.
- [x] (✅ Seb 16/11, 0.202.1) ⏩ Avance rapide : le jeu va nettement plus vite ; recommencer : vitesse normale.
- [x] (✅ Seb 16/11, 0.202.1 : la photo arrive bien par le menu) 📷 Photo : elle arrive dans 📷 Mes captures (si une action ne se fait pas, le menu ne le dit pas encore : le
      journal de Frogtend le note, « menu en jeu : action … non faite »). ⚠ Lancé seul, Ryubing 1.3.3 n'a écrit AUCUNE photo avec F8 (dossier
      `screenshots` créé, vide, rien au journal) : si elle n'arrive pas non plus par le menu, la photo sera retirée du
      menu de Ryubing (une fonction qui ne marche pas n'y reste pas).

## Ryubing (0.202.0) — essayé avec Seb le 16/11 (Zelda Breath of the Wild)
- [x] (✅ Seb 16/11) Nintendo Switch ▸ ➕ Ajouter Ryubing : UN accord (Ryubing, clés, firmware) ; après : aucune fenêtre
      « Keys not found », clés et firmware 18.1.0 posés (relu : 229 NCA au bon format).
- [x] (✅ Seb 16/11) Un jeu : en français, la manette Xbox One marche tout de suite, pas de question en quittant ; le menu en jeu met en
      pause. Réglages relus dans `Profils\Sebastien\Config.json` (français, Europe, fr_FR, pause au premier plan perdu,
      Discord coupé, manette au joueur 1).
- [x] Menu : 📷 photo, 🔇 son, ⏩ avance rapide → ❌ en 0.202.0 (corrigé en 0.202.1, voir au-dessus) ; 🔄 Recommencer ✅
      (Seb 16/11 : ferme et relance l'émulateur).
- [ ] 🖼 effet d'image, puis 🔄 Relancer : le jeu repart avec l'effet.
- [ ] Une partie sauvegardée dans le jeu, puis Options ▸ Sauvegarde : les parties de Ryubing partent (jamais les clés).
- [x] (✅ Seb 16/11) Eden en installation NEUVE (premier jeu Switch : Eden, le conseil de la maison, préparé seul) :
      Zelda démarre (premier chargement long, ~1 min) ; l'ancien `AppData\Roaming\eden` mis à la Corbeille à la demande
      de Seb (aucune partie dedans, seulement un account.sav de 320 octets).
- [ ] En streaming (Sunshine) : la manette n'est pas encore connue → au clavier (relevé à faire ensemble).

## Raccourcis en jeu (0.201.0)
- [x] (✅ Seb 15/11) ⚙ Options ▸ ⚡ Raccourcis en jeu : la rubrique est là, avec tes réglages d'avant. Choisir « Vue + RB » pour charger
      est grisé (« déjà : ouvrir le menu »).
- [x] (✅ Seb 15/11) Bubsy : Ctrl + Maj + F5 sauve, Ctrl + Maj + F9 recharge (sans ouvrir le menu).
- [x] (✅ Seb 15/11) Changer la sauvegarde à la manette pour Vue + LB : en jeu, Vue + LB tenus ½ s sauve ; l'image « 🎮 Les touches »
      du menu le montre.

## Recharger après une relance (0.200.0)
- [x] (sans objet, Seb 15/11) Super Mario World (RetroArch) : ses effets, triches et compteur s'appliquent EN DIRECT, donc jamais de ligne « Relancer » (rien n'attend le prochain lancement).
- [x] (✅ Seb 15/11, 0.200.0) Bubsy (Jaguar, sans triche) : même chose, le jeu revient à l'endroit sauvé environ 3 s après son démarrage.
- [x] (✅ Seb 15/11, 0.200.0) Bubsy avec une triche cochée : PAS de chargement tout seul ; en ouvrant le menu, il dit de faire 📂 Charger.

## Relancer pour appliquer (0.199.0)
- [x] (✅ Seb 15/11, 0.200.0) Bubsy (Jaguar) : menu ▸ ⚙ Options ▸ effet d'image, en choisir un autre ; revenir au menu : la ligne
      « 🔄 Relancer le jeu pour voir tes changements (effet d'image) » est sous ▶ Reprendre. La choisir ▸ « Sauver
      puis relancer » : le jeu se ferme, l'écran « se ferme puis repart… » reste, Bubsy repart avec le nouvel effet, et
      ta sauvegarde rapide est dans l'emplacement choisi.
- [x] (✅ Seb 15/11, 0.200.0) Même chose avec une triche cochée : le rappel « attends, puis A, puis B » s'affiche avant que le jeu reparte.
- [ ] Remettre l'effet d'avant : la ligne Relancer disparaît.
- [x] (✅ Seb 15/11, 0.200.0) Eglantine : menu ▸ 🔄 Recommencer ▸ « Relancer sans sauver » : le jeu se ferme et repart tout seul.

## Switch 2 : Quitter sans émulateur figé (0.198.0)
- [x] (✅ Seb 15/11) Eglantine (ou Lichii) : ▶ Quitter ; si la fenêtre reste figée — vu en vrai le 15/11 à 11 h 06 (journal : « restait figé, 20 s sans répondre… 1 processus terminé ») après un Recommencer (« ne répond pas »), elle disparaît seule en 20
      à 30 s environ (le journal de Frogtend dit « quitter : l'émulateur restait figé… »). Relance le jeu : ta partie
      sauvegardée juste avant de quitter est bien là.

## Galerie à jour pendant la partie (0.197.0)
- [ ] Lichii : 📷 Photo de l'écran, puis tout de suite 📷 Mes captures depuis le menu : la photo qu'on vient de prendre
      y est (avant : il manquait toujours la dernière).

## Jaguar : Recommencer (0.195.0)
- [ ] Bubsy (BigPEmu déjà lancé une fois) : le menu montre 🔄 Recommencer. ⚠ NON VÉRIFIÉ : « Reload Image » de BigPEmu
      recharge-t-il le jeu, ou ouvre-t-il une fenêtre de fichier ? (si une fenêtre s'ouvre : Échap, et dis-le-moi.)
      Avec une triche cochée, la question de Recommencer prévient que la petite fenêtre des triches reviendra.

## Switch 2 : le menu en jeu complété (0.194.0)
- [x] (✅ Seb 15/11) Un jeu Eglantine (ou Lichii), menu en jeu ▸ ⚙ Options du jeu : on voit 📷 Photo de l'écran, 🔇 Son, ⏩ avance
      rapide (et le compteur d'images, comme avant).
- [x] (✅ Seb 15/11, Lichii, 3 photos rangées) 📷 Photo de l'écran : AUCUNE fenêtre « Enregistrer sous » ; en quittant, « capture rangée » ; 📷 Mes captures
      la montre (Nintendo Switch 2 ▸ le jeu).
- [x] (✅ Seb 15/11) 🔇 Son coupé : plus de son ; une 2e fois : il revient. Coupe-le, quitte, relance : le son est là.
- [x] (✅ Seb 15/11) ⏩ Turbo : le jeu va plus vite ; une 2e fois : vitesse normale.
- [x] ❌ (Seb 15/11) 🔄 Recommencer : Eglantine a planté (journal coupé pendant son arrêt forcé) → retiré en 0.196.0.
- [x] (✅ Seb 15/11 : « tout au même endroit dans Frogtend, c'est parfait ») Une photo prise par le JEU lui-même (l'album de la Switch) arrive dans le même dossier ; Frogtend
      la range aussi dans 📷 Mes captures, donc elle quitte l'album d'Eden. D'accord, ou faut-il laisser l'album ?

## Les captures d'écran dans la sauvegarde (0.193.0)
- [ ] Options ▸ Sauvegarde : le texte dit « … et tes captures d'écran ». 💾 Sauvegarder maintenant : le nombre de
      fichiers grandit de 2 par capture (l'image et sa fiche) ; une 2e sauvegarde juste après n'envoie rien de neuf.
- [ ] (plus tard, sur un PC neuf ou chez ta sœur) Restaurer la sauvegarde : le message de fin dit « 📷 N capture(s)
      d'écran remise(s) dans Mes captures », et 📷 Mes captures les montre, avec leur jeu et leur date d'origine.
- [ ] (si tu déplaces le dossier des captures, Options ▸ Emplacements) : 📷 Mes captures les montre toujours toutes.

## BigPEmu : photos d'écran (0.192.0)
- [x] (✅ Seb 12/11 en 0.192.0 ; ❌ en 0.191.0 : pas rangée, même nom que la photo d'avant) Bubsy, menu ▸ ⚙ Options du jeu ▸ 📷 Photo de l'écran, puis quitter : un message dit que la capture est rangée ;
      📷 Mes captures la montre (Atari Jaguar ▸ Bubsy), image correcte (ni retournée, ni aux couleurs inversées).

## BigPEmu : rappel des triches avant de jouer (0.190.0)
- [x] (✅ Seb 12/11) Bubsy (« Infinite lives » cochée) : sous ▶ Jouer, la ligne « 🎯 Triches cochées… » est là (fiche et panneau).
- [x] (✅ Seb 12/11) Un autre jeu Jaguar sans triche : pas de ligne.
- [ ] Taodbox, A sur Bubsy : le rappel s'affiche, le jeu se lance 3 s après.
- [ ] Décocher la triche dans le menu en jeu, quitter : la ligne disparaît sous ▶ Jouer.

## BigPEmu : fenêtre de triches laissée à la personne (0.189.0)
- [x] (✗ Seb 11/11 : rappel invisible, BigPEmu couvre l'écran → 0.190.0) Bubsy, « Infinite lives » cochée : au lancement, Frogtend affiche le rappel « attends…, puis A, puis B » ;
      aucune touche n'est envoyée seule (rien ne s'ouvre en plus). A puis B : le jeu démarre avec les vies infinies.
- [ ] ❓ Aide ▸ Pendant une partie : la ligne des jeux Jaguar est là.
- [x] (✗ 0.188.0, Seb 11/11 : l'écran met ~11 s à accepter S — envoi automatique retiré)

## BigPEmu : fenêtre de triches (0.187.0)
- [ ] Bubsy (« Infinite lives » cochée) : la fenêtre de triches s'ouvre puis se ferme seule après ~3 s ; le jeu
      démarre (pas figé) avec les vies infinies. Le menu principal de BigPEmu ne doit PAS s'ouvrir.
- [ ] Ouvrir le menu de Frogtend (bouton Xbox) dans les 3 premières secondes : rien ne part dans BigPEmu.
- [ ] 🎯 Triches : tout décocher, quitter, relancer : plus aucune fenêtre, le jeu démarre directement.
- [ ] Recocher « Infinite lives », relancer : la fenêtre revient, se ferme seule, la triche agit.

## BigPEmu : 10 emplacements par jeu (0.186.0)
- [x] (✅ Seb 11/11) Bubsy, menu (bouton Xbox) : la ligne « Emplacement 1 » est là ; gauche / droite → emplacement 3 ; 💾 Sauver ;
      rouvrir le menu : l'emplacement 3 a la date du jour.
- [x] (✅ Seb 11/11, aussi l'emplacement 4) Bouger un peu, menu, emplacement 3 ▸ 📂 Charger : la partie revient au moment sauvé (attendre ~2 s).
- [ ] Sauver à nouveau dans l'emplacement 3 : Frogtend demande avant de remplacer.
- [x] (✅ Seb 11/11) Vue + LT / Vue + RT (menu fermé) : sauvent / chargent dans l'emplacement choisi.
- [x] (✅ Seb 12/11) Un autre jeu Jaguar : ses emplacements sont vides (ceux de Bubsy ne s'y voient pas).
- [ ] À savoir : la sauvegarde faite en 0.185.0 n'est pas dans ces 10 emplacements (elle reste celle de BigPEmu,
      `state000.bigpstate`, jamais effacée).

## BigPEmu : sauvegardes rapides, effets, triches (0.185.0)
- [ ] Un jeu Jaguar (Bubsy) : dans le menu (bouton Xbox), 💾 Sauvegarde rapide, puis plus tard 📂 Charger la sauvegarde rapide :
      la partie revient. Pareil avec Vue + LT (sauver) et Vue + RT (charger), menu fermé.
- [x] (✅ Seb 12/11 : UserData de Frogtend → 0.191.0) ⚙ Options du jeu ▸ 📷 Photo de l'écran : BigPEmu dit en bas de l'écran où il l'a rangée — me dire où (elle
      n'arrive pas encore dans 📷 Mes captures : son dossier n'est pas relevé).
- [ ] 🖼 Effet d'image ▸ « Télé d'époque » : le menu dit « dès ta prochaine partie » ; quitter et relancer : l'effet
      est là. Dire si les noms des effets correspondent à ce que tu vois.
- [ ] 🎯 Triches : ta triche « Infinite lives » est déjà cochée ; en décocher / cocher une ; relancer : la fenêtre de
      BigPEmu montre le bon choix ; ✅ 11/11 : A ouvre la liste, gâchette droite change, B valide et lance ; la triche agit.
- [ ] Tout décocher, relancer : plus de fenêtre de triches au démarrage.

## BigPEmu, Atari Jaguar (0.184.0)
- [ ] Un jeu Jaguar ▸ 🎮 Préparer : la taille (10,8 Mo) est annoncée ; BigPEmu s'installe ; le jeu se lance en
      plein écran.
- [ ] Manette Xbox branchée avant : elle marche tout de suite ; 🎮 « Les touches » montre la manette Jaguar
      (A = bouton B de la manette, B = A, C = X, Pause = Vue, Option = Menu).
- [ ] Bouton Xbox : le menu de Frogtend s'ouvre, le jeu est en pause ; « Quitter » ferme BigPEmu.
- [ ] Sauvegarder une partie (un jeu qui en a : Tempest 2000 garde ses records), quitter, changer de profil : l'autre
      personne ne la voit pas ; revenir : elle est là.
- [ ] Lancer un jeu manette débranchée, puis la brancher et relancer : la manette marche.

## Eden avec une manette PlayStation (0.183.0) — quand une manette PlayStation sera là
- [ ] Brancher seulement la manette PlayStation (en USB, puis en Bluetooth), lancer un jeu Switch : la manette
      marche tout de suite ; 🎮 « Les touches » la montre ; le bouton PS ouvre le menu de Frogtend.
- [ ] Puis une manette Xbox à la place : Frogtend la reprend à la partie suivante.
- [ ] Cemu : avec la manette PlayStation, noter ce que montrent ses réglages de manette (pour l'écrire ensuite).

## Wii et Eden au clavier (0.182.0)
- [ ] Un jeu Wii, manette Xbox : 🎮 « Les touches » montre la Wiimote + Nunchuk ; R3 = Home ; le bouton Xbox ouvre
      le menu de Frogtend.
- [ ] ⚙ Gérer le jeu ▸ 🎮 Commandes ▸ « Wiimote horizontale » : la fiche le montre tout de suite, et la partie aussi.
- [ ] Un jeu Switch (Eden) lancé SANS manette branchée : « Les touches » dit qu'il se joue au clavier.
- [ ] Un jeu Switch réglé sur « Clavier et souris », puis remis en « Automatique » : la manette remarche à la partie
      suivante.

## MAME et DOSBox : l'image des touches (0.181.0)
- [ ] Un jeu d'arcade dans MAME, manette Xbox : 🎮 « Les touches » ; Back met bien une pièce, A = bouton 1.
- [ ] Ouvrir le menu de Frogtend par Select + RB dans MAME : est-ce que ça met aussi une pièce (et appuie sur le
      bouton 6) dans le jeu ? (pas vérifié)
- [ ] Un jeu DOS au joystick dans DOSBox Staging : A = bouton 1, le stick gauche bouge.

## Azahar (0.180.0)
- [ ] Un jeu 3DS avec un Azahar jamais installé : la manette marche tout de suite ; 🎮 « Les touches » montre la 3DS.
- [ ] Le bouton Xbox ouvre le menu de Frogtend.
- [ ] Quitter, relancer le jeu : il est en français (s'il a le français).

## xemu (0.179.0)
- [ ] Un jeu Xbox : la manette marche ; 🎮 « Les touches » montre la Xbox (Blanc et Noir sur LB et RB).
- [ ] Quitter, relancer le jeu : il est en français (s'il a le français).
- [ ] Le bouton Xbox ouvre le menu d'xemu ; Select + RB tenus ouvrent celui de Frogtend.

## Le logiciel système de la PS Vita (0.177.0, corrigé en 0.178.0)
> Déjà essayé par Claude le 11/11 sur un Vita3K neuf à part : les trois fichiers s'installent. Reste à le voir chez toi.
- [ ] Un jeu PS Vita avec un Vita3K jamais installé : l'accord annonce le logiciel système (305 Mo) ; après le oui,
      il s'installe (avancement en %), sans fenêtre ; le jeu démarre, sans accueil en anglais, en français.
- [ ] (Si Vita3K était déjà là) Avant la partie, la question « 💿 Il manque le logiciel système de la PS Vita » donne
      la taille et la durée ; « Installer puis jouer » → installé, puis le jeu se lance.

## Xenia (0.176.0)
- [ ] Un jeu Xbox 360 avec un Xenia jamais installé : la manette marche, le bouton Xbox ouvre le menu de Frogtend.
- [ ] Quitter, relancer le jeu : il est en français (s'il a le français).

## Vita3K (0.175.0)
- [ ] Un jeu PS Vita avec un Vita3K jamais installé : sans le logiciel système de la Vita (pas encore servi par
      Firehouse, besoin 48), l'accueil de Vita3K s'ouvre encore et beaucoup de jeux ne démarrent pas : l'essai
      complet attend le besoin 48 (ou un jeu qui démarre sans). Avec : pas d'accueil, le jeu en français (s'il l'a),
      la manette marche ; 🎮 « Les touches » montre la manette de la PS Vita.
- [ ] Le bouton Xbox met le jeu en pause dans Vita3K (Select + RB tenus : le menu de Frogtend).

## Cemu et PPSSPP (0.174.0)
- [ ] Un jeu Wii U avec un Cemu jamais installé (Frogtend l'installe) : pas d'assistant en anglais, la manette marche
      tout de suite, le jeu est en français (s'il a le français).
- [ ] Pendant ce jeu, le bouton Xbox ouvre le menu de Frogtend ; 🎮 « Les touches » montre la manette de la Wii U.
- [ ] Un jeu PSP (PPSSPP) : 🎮 « Les touches » montre la manette de la PSP ; le bouton Xbox ouvre le menu de PPSSPP.

## La langue de Dolphin et de RPCS3 (0.173.0)
- [ ] Un jeu GameCube européen (PAL) multilingue : il s'affiche en français dès la première partie.
- [ ] Dans Dolphin, remettre une autre langue (Config ▸ GameCube ▸ Langue système), relancer le jeu depuis
      Frogtend : ta langue est gardée.

## PCSX2 et DuckStation réglés dès leur première partie (0.172.0)
- [ ] Un jeu PS2 avec un PCSX2 jamais installé (Frogtend l'installe) : la partie démarre sans question en anglais ni
      assistant, la manette marche tout de suite, et ta partie se sauvegarde (carte mémoire dans ton profil).
- [ ] Pareil pour un jeu PS1 avec un DuckStation jamais installé : aucun assistant, la manette marche.

## Les images par seconde depuis le menu (0.171.0)
- [x] (✅ Seb 09/11) Zelda avec Lichii, bouton Xbox ▸ ⚙ Options du jeu ▸ « 📊 Images par seconde » : le menu se ferme et le compteur
      apparaît en haut de l'écran ; le refaire : il disparaît.
- [x] (✅ Seb 09/11, 60 i/s) Le laisser affiché, quitter, relancer le jeu (ou un autre jeu Switch 2 / Switch) : le compteur est là dès le début.
- [ ] Un jeu PS3 : l'entrée dit « à la prochaine partie » ; relancer : le compteur de RPCS3 est là.
- [ ] ⚙ Options ▸ 🎮 Ludothèque ▸ « Compteur de fluidité » : le choix fait dans le menu y apparaît ; « Comme l’émulateur
      le fait » rend la main à l'émulateur.

## Les clés et le logiciel système pour Lichii (0.170.0)
- [ ] Mettre à jour Frogtend, ▶ Jouer à Zelda avec Lichii : « 🔑 Les poser » → les clés posées, puis la question
      du logiciel système de la Switch 2 → l'installer ; à la partie suivante, plus aucune question.
- [ ] Avec clés et logiciel système, l'écran noir après l'intro revient-il ? Combien d'images par seconde ?

## Lichii réglé dès sa première partie (0.169.0)
- [ ] Mettre à jour Frogtend, ▶ Jouer à Zelda avec Lichii : la manette répond (A de la Switch = B de la Xbox), le jeu
      est en français, le bouton Xbox ouvre le menu de Frogtend et « 🎮 Boutons » montre la Switch 2 ; Quitter : sans
      question.
- [ ] Les images par seconde avec Lichii, et l'écran noir après l'intro ?

## Les mises à jour d'émulateurs, à vue (0.168.0)
- [ ] Au prochain démarrage de Frogtend (profil ouvert) : si un émulateur a une nouvelle version, une question les
      liste avec leur taille ; « ⬆ Mettre à jour » les fait l'une après l'autre, avec une barre d'avancement.
- [ ] ⚙ Réglages ▸ Émulateurs ▸ un ⬆ : la barre avance dans la ligne de l'émulateur ; les autres ⬆ sont grisés
      pendant ce temps.
- [ ] « Hors du dossier des émulateurs » : C:\Users\nimai\AppData\Roaming\eden n'apparaît plus qu'une fois
      (« Eden / Eglantine / Lichii »).

## Lichii, et Eglantine en version stable (0.167.0)
- [x] Mises à jour faites (RPCS3 et Eglantine, Seb 08/11 ; deux à la fois : « une installation est en cours », bien géré).
- [ ] ⚙ Réglages ▸ Émulateurs ▸ « Chercher les mises à jour » : Eglantine propose ⬆ v0.1.0-rc3 ; l'accord dit
      « Mettre à jour » et que tes parties ne sont pas touchées (69,8 Mo).
- [ ] Après la mise à jour : ▶ Jouer à Zelda (Switch 2) : ta partie est là, la manette et le français aussi ;
      les images par seconde (bas de la fenêtre) : mieux qu'avant ?
- [ ] Quitter (bouton Xbox ▸ Quitter le jeu) : Eglantine se ferme sans question et sans se figer ?
- [ ] ⚙ Réglages ▸ Émulateurs ▸ Nintendo Switch 2 : installer Lichii (87,3 Mo) ; puis Zelda ▸ choisir Lichii pour
      ce jeu ; ▶ Jouer : tes clés et le firmware sont posés, la manette répond, le jeu est en français.
- [ ] Avec Lichii : l'écran noir après l'intro a-t-il disparu, et combien d'images par seconde ?

## Eglantine : quitter sans question (0.166.0)
- [ ] Mettre à jour Frogtend, ▶ Jouer à Zelda (Switch 2), puis bouton Xbox ▸ Quitter le jeu : Eglantine se ferme
      sans poser de question (si une question apparaît encore, le jeu était peut-être en train d'écrire : dis-le-moi).
- [ ] Après la fermeture : Eglantine se ferme vraiment (pas de fenêtre figée ; sinon, combien de temps attendu ?).

## Eglantine : ses réglages recommandés, sans clic (0.165.0)
- [x] La fenêtre « Recommended Ocarina of Time settings » se ferme seule (journal, Seb 08/11).
- [ ] En bas d'Eglantine pendant la partie : VULKAN, DOCKED, SCALEFORCE, FXAA.

## Eden et Eglantine : ta manette et le français (0.164.0)
- [ ] Manette Xbox branchée, ▶ Jouer à Zelda (Switch 2) : la manette répond dès le début, A de la Switch = B de la
      manette Xbox ; le jeu est en français.
- [ ] Le bouton Xbox ouvre le menu de Frogtend ; « 🎮 Boutons » montre la disposition de la Switch 2.
- [ ] Plus tard, en streaming (Moonlight) : la manette de la télé répond aussi (Frogtend la règle au lancement).

## Un dossier pour chaque nouveau système (0.163.0)
- [x] 🔄 Synchroniser : la Switch 2 apparaît dans le catalogue (Seb, 08/11).
- [x] Zelda (Switch 2) ▸ mettre dans la ludothèque : la question est posée, « 📂 Un autre dossier… » choisi,
      téléchargement lancé (Seb, 08/11).
- [ ] ⚙ Options ▸ Emplacements montre ce dossier pour Switch 2.

## La Switch 2, avec Eglantine (0.162.0)
- [ ] Catalogue ▸ Zelda Ocarina of Time (Nintendo Switch 2) dans ta ludothèque (25,6 Go, durée annoncée).
- [ ] ▶ Jouer : « Prêt à jouer » propose Eglantine (taille ~110 Mo), tes clés et le logiciel système 23.0.1 en un
      accord ; Eglantine s'installe dans E:\Frogtend\Emulateurs\Eglantine avec un dossier `user` ; le jeu se lance.
- [ ] Une partie sauvegardée dans le jeu ; quitter : elle est dans Eglantine\user\nand\user\save… (ton profil).
- [ ] ⚙ Réglages ▸ Émulateurs : Eglantine (daily-20261107) ; « Chercher les mises à jour » : à jour.
- [ ] Le menu de Frogtend en jeu (bouton Xbox) : le jeu se met en pause derrière.

## Prêt pour les clés et les jeux Switch 2 (0.161.0)
- [x] Sans essai propre : protections reprises par la 0.162.0.

## Tes captures en galerie (0.160.0)
- [x] (✅ 08/11, 0.160.2) Super Mario World : deux nouvelles captures ; menu de Frogtend ▸ « 📷 Mes captures » : elles s'ouvrent en grand ;
      ◀ ▶ ; « ▶ Diaporama » défile, B l'arrête ; B ferme et revient au menu (le jeu ne reprend pas tout seul).
- [ ] « 🖼 En faire le fond du jeu » : rouvrir le menu en jeu → le fond est ta capture ; « Rendre le fond d'origine ».
- [ ] Fiche de Super Mario World : section « 📷 Mes captures » ; « 📂 Ouvrir le dossier » ; « 🗑 Supprimer » (confirmé).
- [ ] ⚙ Options ▸ « 📷 Captures d'écran » : Super Nintendo ▸ Super Mario World (déplier) ; à la manette aussi.
- [ ] Avec un autre profil : ses Options ne montrent AUCUNE de tes captures.

## Tes émulateurs suivent leur nouveau dossier (0.159.0) — ✅ Seb 06/11
- [x] RetroArch et RPCS3 fermés. ⚙ Réglages ▸ Emplacements, ligne « 🕹 Émulateurs » : « RetroArch, RPCS3 sont restés
      ailleurs (E:\Emulateurs) » ▸ « 📦 Les y déplacer » ; la question dit « Même disque : instantané » ; Déplacer.
- [x] Ils sont dans le nouveau dossier, `E:\Emulateurs` a disparu ; ⚙ Réglages ▸ Émulateurs montre les nouveaux chemins.
- [x] Super Mario World et Asura's Wrath se lancent ; Asura's Wrath ne recompile pas (la note a suivi) ; tes parties
      sont là.

## Changer un dossier sans rien casser (0.158.0)
- [x] (✅ 04/11) ⚙ Réglages ▸ Emplacements ▸ « 💾 Abris de parties » ▸ Choisir un autre dossier : « Déplacer tes abris ? » avec le
      nombre de fichiers et la taille ; « Déplacer et changer » : tout est dans le nouveau dossier (Dune compris), l'ancien
      a disparu s'il est vide.
- [x] (✅ 04/11) « 📷 Captures d'écran » ▸ un autre dossier : « Et les captures déjà prises ? » ; essayer « Les déplacer ».
- [x] (✅ 04/11) « 🕹 Émulateurs » ▸ un autre dossier : le message dit que RetroArch et RPCS3 restent dans E:\Emulateurs ;
      « Annuler » (ne change rien).

## Toutes tes captures au même endroit (0.157.0)
- [x] (✅ 04/11) ⚙ Réglages ▸ Emplacements ▸ « 📷 Captures d'écran » ▸ Choisir (par exemple `E:\Captures`).
- [x] (✅ 04/11) Super Mario World : deux captures (menu ▸ Options du jeu ▸ Photo de l'écran) ; quitter : « 📷 2 captures d'écran
      rangées… » ; elles sont dans `E:\Captures\<Super Nintendo…>\Super Mario World\` avec la date et l'heure ; plus
      dans le dossier de RetroArch.
- [ ] Asura's Wrath : une capture par le menu, une par F12 au clavier : les deux rangées ; le menu n'a plus « Avance
      rapide ».

## Un jeu en archive se décompresse avant de jouer (0.156.0)
- [x] (✅ 03/11) Metal Gear Solid 4 : ▶ Jouer → « 🗜 … doit d'abord être décompressé » (32,7 Go, place libre, durée) ; « Décompresser
      puis jouer » : la barre avance, puis l'avertissement du long démarrage PS3, puis le jeu se lance.
- [x] (✅ 03/11) Relancer : plus aucune question de décompression ; l'archive .zip est toujours là.

## Les boutons PS3, sans sauvegardes rapides (0.155.0) — ✅ Seb 03/11
- [x] Asura's Wrath : ⚙ Gérer le jeu ▸ « 💾 Remettre la fluidité d'origine » (l'entrée disparaît ensuite).
- [x] Lancer : le jeu démarre normalement (plus d'écran noir).
- [x] En jeu, menu de Frogtend ▸ « 🗺 Les boutons » : la manette est dessinée (A → Croix…), plus seulement les raccourcis.
- [x] Le menu en jeu ne propose plus Sauvegarder / Charger ; avance rapide, capture, son toujours là.

## La PS3 dans ta langue (0.153.0)
- [x] (✅ 03/11) Rien ne change chez toi (tes réglages de RPCS3 sont les tiens) : Asura's Wrath reste en français.
- [ ] (Si un jeu japonais est là) : A (Croix) et B (Rond) sont inversés pour valider, comme au Japon.

## Les parties d'un jeu réinstallé (0.152.0)
- [x] (✅ 03/11) Un petit jeu PC (Dune) : jouer et sauvegarder ; ⚙ Gérer ▸ « Retirer du PC » ; le remettre dans la ludothèque et
      l'installer ; ▶ Jouer : « 💾 Tes parties de « Dune » sont à l'abri » ; « Les remettre » ; la partie est là en jeu.
- [x] (✅ 03/11) Relancer : la question ne revient pas. Plein écran de Dune (Alt+Entrée) aussi validé.

## L'effet d'image depuis le menu en jeu (0.151.0)
- [x] (✅ Seb 30/10) Super Mario World : menu ▸ « 🖼 Effet d'image » ▸ « Télé d'époque (simple) » : le menu se ferme, les lignes
      apparaissent ; rouvrir le menu : ✅ sur cet effet ; « Aucun effet » : l'image redevient normale.
- [x] (✅ 03/11) « Garder pour ce jeu », quitter, relancer : l'effet est là dès le lancement.
- [x] (✅ 03/11) Après la partie, un autre jeu RetroArch sans effet : image normale (rien de collé).

## Prévenu avant un long démarrage PS3 (0.150.0)
- [x] (✅ 03/11) Un jeu PS3 jamais lancé : avant de jouer, « ⏳ … va être long à démarrer » ; « ▶ Jouer quand même » lance.
- [x] (✅ 03/11) Asura's Wrath (déjà compilé, partie de plus de 6 min faite) : aucun message.

## Le menu de Frogtend dans les jeux PS3 (0.149.0)
- [x] Asura's Wrath : le bouton Xbox ouvre le menu de Frogtend (plus celui de RPCS3, en anglais). ✅ 03/11
- [~] SANS OBJET depuis la 0.155.0 (sauvegardes rapides PS3 retirées) : « 💾 Sauvegarde rapide (le jeu repart un instant) » : le jeu s'arrête une seconde et repart au même endroit ;
      puis « 📂 Charger la dernière sauvegarde rapide » : on revient à ce moment-là.
- [~] SANS OBJET depuis la 0.155.0 : ⚠ À vérifier d'abord À LA MAIN, clavier français : dans RPCS3, Ctrl + Alt + & (la touche du 1) recharge-t-il ?
      Si non, « Charger » ne marchera pas non plus (à corriger).
- [x] (✅ 04/11) Photo de l'écran, son coupé ; avance rapide ❌ → retirée en 0.157.0.

## Le jeu visible derrière le menu en Taodbox (0.148.0)
- [x] (✅ Seb 30/10) Super Mario World lancé depuis Taodbox : le menu en jeu s'ouvre en grand au centre, le jeu visible autour ; texte
      lisible de loin ; « 🗺 Les boutons » ne rapetisse pas la fenêtre.

## Le menu en jeu en boucle (0.147.0)
- [x] (✅ Seb 30/10) Menu en jeu sur « ▶ Reprendre » : « haut » va à « ⏹ Quitter le jeu » ; « bas » revient à « Reprendre ».
- [x] (✅ Seb 30/10) Super Mario World lancé depuis Taodbox : le menu en jeu n'a plus l'énorme image zoomée (fond du thème).

## Taodbox à la manette (0.146.0)
- [x] (✅ Seb 30/10) Taodbox : cliquer une fois dans la fenêtre, puis la croix vers le haut : un contour apparaît sur un bouton du haut
      (systèmes, Changer de joueur, Bureau) ; A l'ouvre.
- [x] (✅ Seb 30/10) Y sur un jeu : « Gérer le jeu » s'ouvre, le contour est sur la 1re ligne, la croix descend, B ferme.
- [x] (✅ Seb 30/10) Revenir d'une autre fenêtre (Alt+Tab) : la croix repart du jeu choisi.
- [x] (✅ Seb 30/10) Options ▸ À propos : « Made with ❤️ by Nimai, Shyrka & Claude ».

## Les boutons en grand (0.145.0)
- [x] (✅ Seb 29/10) Super Mario World : menu ▸ « 🗺 Les boutons » : la fenêtre s'agrandit, dessin lisible, la liste à côté ; plus
      bas, « ⚡ Les raccourcis de Frogtend » (bouton du milieu, Vue + RB, touche Pause/Attn, Vue + LT, Vue + RT).
- [x] (✅ Seb 29/10) B, puis rouvrir le menu : il a repris sa taille normale.

## Les effets d'image (0.144.0)
- [x] (✅ Seb 29/10, application) Super Mario World : ⚙ Gérer le jeu ▸ « 🖼 Effet d'image » ▸ « Télé d'époque (simple) » ▸ « Pour ce jeu » ;
      lancer : de fines lignes horizontales. Revenir à « Comme la console » : l'image normale.
- [ ] « Télé d'époque (détaillée) » pour toute la Super Nintendo : un autre jeu SNES l'a aussi ; le démarrage reste
      rapide.
- [x] (✅ Seb 29/10) Après une partie avec effet, un jeu sans effet : l'image est normale (rien n'est resté collé).

## L'écran de lancement (0.143.0)
- [x] (✅ Seb 29/10, Asura's Wrath) Un jeu lent (PS3 par RPCS3, ou un gros jeu PC) : après 2 s, son fond et « se lance… » ; il disparaît quand le
      jeu s'affiche, et le jeu a bien la main (manette, clavier).
- [ ] Super Mario World (rapide) : aucune attente visible.
- [ ] Pendant l'attente : « Revenir à Frogtend » (souris), puis Échap, puis B en Taodbox — l'attente se cache.
- [ ] Relancer le même jeu ensuite : l'attente revient.

## Les boutons de la manette d'origine (0.142.0)
- [x] (✅ Seb 30/10) Super Mario World : menu en jeu ▸ « 🗺 Les boutons » : le dessin, puis « A → B », « B → A », « X → Y »… ; la croix
      descend dans la liste et allume chaque bouton sur le dessin ; B revient au menu.
- [x] (✅ Seb 30/10) Le même depuis le panneau du jeu (bureau), et depuis ⚙ Gérer le jeu en Taodbox (B revient).
- [ ] Un jeu PlayStation (DuckStation) : « A → Croix »… ; avec une manette PS5 seule branchée, les noms Croix / Rond.
- [ ] Un jeu PC joué « comme un clavier » : les touches de chaque bouton ; sans correspondance : la phrase « Ce jeu lit
      ta manette lui-même ».

## Les triches dans le menu en jeu (0.141.0)
- [x] (✅ Seb 29/10) Super Mario World : fiche ▸ 🎯 Triches et mods ▸ ajouter une liste de codes RetroArch (Snes9x). Lancer le jeu,
      menu ▸ « 🎯 Triches » : la liste s'affiche, toutes ⬜.
- [x] (✅ Seb 29/10) Choisir la 1re triche : question « Activer… ? » (une fois), le menu se ferme, RetroArch écrit en haut « Cheat:
      #0 … ON » et la triche agit. Dans `saves`, une copie `….srm.avant-triche-…` est là.
- [ ] Puis la 5e triche : RetroArch annonce bien le **n° 4** (Frogtend avance son index pas à pas — s'il annonce un
      autre numéro, le noter : c'est le point non vérifié). Rouvrir le menu : ✅ sur les deux.
- [ ] Une longue liste (30e triche ou plus) sur un jeu lourd : le bon numéro est-il annoncé ?
- [x] (✅ Seb 29/10) Quitter, relancer : les triches actives le sont toujours (✅ dans le menu, et en jeu).
- [ ] Avec les succès en mode « hardcore » : pas d'entrée « Triches ».

## Le bouton Xbox ouvre le menu en jeu (0.140.0)
- [x] (✅ Seb 29/10) Super Mario World : un appui court sur le bouton Xbox → le menu de Frogtend s'ouvre (et rien d'autre : ni Game
      Bar, ni Steam) ; un nouvel appui → retour au jeu.
- [x] (✅ Seb 29/10) Le bouton Xbox avec un autre bouton : rien ne s'ouvre. Tenu 2 s : le menu de Frogtend ne s'ouvre
      pas, mais WINDOWS ouvre son « Affichage des tâches » (changement de Microsoft de 2025 : appui long = Task View ;
      aucun réglage connu pour le couper — limite notée).
- [x] (✅ Seb 29/10) Manette éteinte pendant la partie, rallumée par le bouton Xbox : le menu ne s'ouvre pas
      (l'extinction ouvre l'Affichage des tâches de Windows : voir plus haut).
- [ ] ⚙ Options ▸ Émulateurs ▸ « Bouton Xbox » : « n'ouvre pas le menu » → à la partie suivante, il n'ouvre plus rien.
- [ ] Plus tard, par Moonlight (Freebox Player) : le bouton Accueil / Xbox de la manette ouvre-t-il le menu ?

## Les sauvegardes rapides (0.139.0)
- [x] (✅ Seb 29/10) Super Mario World (RetroArch) : menu en jeu ▸ « ◀ Emplacement 0 · … ▶ » ; aller à l'emplacement 3, « 💾
      Sauvegarde rapide (emplacement 3) » ; rouvrir le menu : « sauvé le … » ; sauver encore → question « Remplacer… ».
- [x] (✅ Seb 29/10) Revenir à l'emplacement 0, sauver, puis charger l'emplacement 3 : on revient bien à la partie de l'emplacement 3.
- [x] (✅ Seb 29/10) Sans menu : View + LT tenus ½ s → message « Sauvegarde rapide : emplacement N » à l'écran ; View + RT tenus 1 s
      → la partie revient. Les jeux qui utilisent View + gâchette : le dire (le réglage peut couper ces raccourcis).
- [ ] Mode « hardcore » des succès RetroArch : la sauvegarde est refusée, et Frogtend le dit.

## Les corrections de la séance (0.138.0)
- [x] (✅ Seb 29/10) Super Mario All-Stars (arrivé, montrait « Installer ») : après l'ouverture de ton profil, il montre « ▶ Jouer ».
- [x] (✅ Seb 30/10) Un nouveau jeu SNES : à l'arrivée, « ✅ … est arrivé : ▶ Jouer » (jamais « Installer »).
- [x] (✅ Seb 29/10) Menu en jeu ▸ Manuel et documents : livret, musique, vidéo — la croix bouge la page / la piste, LB et RB
      passent d'un bouton à l'autre (jusqu'à « ✕ Fermer »), A appuie dessus.
- [x] (✅ Seb 29/10) Gérer ▸ « Ajouter une autre version » : la fiche descend jusqu'aux versions, sélection sur un « ➕ ».

## Plusieurs versions d'un jeu (2) (0.137.0)
- [x] (✅ Seb 28/10, 0.137.4) Super Mario World (déjà installé) : sa fiche ▸ « ➕ Ajouter cette version » sur la version Japon → récapitulatif
      → la fiche montre « ⬇ En cours d'arrivée — N % », la pastille du haut compte 1 ; le jeu se lance pendant ce temps.
- [x] (✅ Seb 28/10, 0.137.4) À l'arrivée : « ✅ … est arrivée » ; « ▶ Jouer avec… » propose USA et Japon ; chacune lance sa ROM.
- [x] (✅ Seb 29/10) « 🗑 Retirer cette version » sur le Japon : seul son fichier part ; USA reste ⭐.
- [x] (✅ Seb 29/10) Fermer Frogtend pendant qu'une version arrive, le rouvrir : « ⏸ En pause » + « ▶ Reprendre » repart où elle en était.

## Plusieurs versions d'un jeu (0.136.0)
- [x] (✅ Seb 28/10) Un jeu SNES pas encore sur le PC avec plusieurs ROM : « ➕ Mettre dans ma ludothèque » → des cases à cocher
      (la plus récente cochée), le poids total change ; en cocher 2 ; le récapitulatif liste les deux et ⭐ celle
      d'habitude.
- [x] (✅ Seb 28/10) Après l'installation : « ▶ Jouer avec… » propose les deux versions ; chacune lance SA ROM.
- [x] (✅ Seb 29/10) ⚙ Gérer le jeu ▸ 📀 Version : changer celle d'habitude.

## Les corrections de la séance d'essais (0.135.0) — À REFAIRE ENSEMBLE (Super Mario World)
- [x] (✅ Seb 28/10) Au lancement du jeu, manette branchée : la question « 🎮 Le bouton Xbox ouvre la Game Bar » (« Annuler »
      choisi d'office) ; « Couper le bouton » → en jeu, le bouton Xbox n'ouvre plus la Game Bar (sans redémarrer ?
      la clé vient de tutoriels, pas de Microsoft). Plus tard : le même essai par Moonlight (manette de Sunshine).
- [x] (✅ Seb 29/10 : il ouvre celui de Frogtend) (0.136.0) Le bouton Xbox n'ouvre plus le menu de RetroArch (coupé, ✅ Seb 28/10 ; F1 au clavier l'ouvre
      encore).
- [x] (✅ Seb 28/10) Menu en jeu (Vue + RB 1 s), Steam OUVERT : la croix avance d'UN élément à la fois ; « Options du jeu » ouvre
      bien ses 4 lignes ; essayer avance rapide, photo, son.
- [x] (✅ Seb 28/10) Pas de « Disque suivant » pour la cartouche.
- [x] (✅ Seb 28/10) « Recommencer » et « Quitter » : un seul appui (après la confirmation de Frogtend), pas de message de RetroArch.
- [x] (✅ Seb 30/10, Game Boy : arrivée, livret, boutons, sauvegarde rapide) Un AUTRE système jamais préparé (ex. Game Boy) : « Mettre dans ma ludothèque », oui à la préparation, puis
      cliquer « ▶ Jouer » PENDANT l'installation → le bouton dit « ⏳ Préparation de RetroArch… », aucune 2e question,
      le jeu se lance tout seul à la fin.
- [x] (✅ Seb 30/10) Ouvrir RPCS3 à la main : aucune question de mise à jour.

## Finitions invisibles (0.134.0)
- [x] (✅ Seb 28/10) Réglages ▸ Emplacements ▸ dossier des émulateurs : choisir `D:\` → une fenêtre dit qu'il ne convient pas et
      propose `D:\Emulateurs` ; rien n'est enregistré.
- [ ] (Si Eden est réglé) un jeu Switch avec contenus : les installer avec Eden ouvert → refusé (« ferme-le ») ; Eden
      fermé → ajoutés ; retirer le jeu → le dossier de ses contenus n'est plus dans la liste des dossiers de
      contenus d'Eden, et tes propres dossiers y sont encore.

## Les options du menu en jeu pour MAME (0.132.0)
- [ ] Un jeu MAME : menu en jeu ▸ « Compteur de fluidité » (le compteur s'affiche), « Avance rapide » (le jeu file),
      « Couper le son », « Capture d'écran » (une image dans le dossier `snap` de MAME).
- [ ] Quitter puis relancer le jeu : l'avance rapide et le son coupé NE restent PAS (non vérifié dans MAME).
- [ ] DuckStation : F1/F2 (charger/sauver) marchent de nouveau, et le menu en jeu sauve/charge toujours.

## Les jeux importés aussi hors ligne (0.130.0)
- [ ] Un jeu importé relié à sa fiche, déjà lancé une fois : synchroniser, couper Internet, ouvrir sa fiche et Taodbox
      → la fiche, le fond et le logo sont là.
- [ ] Le menu en jeu de ce jeu montre son fond.

## Le livret qui avance (0.129.0)
- [ ] Ouvrir le livret d'un jeu jamais ouvert : le bouton montre le pourcentage ; « ⏹ Arrêter » l'interrompt (message
      neutre) ; un nouveau clic reprend sans repartir de zéro.
- [ ] Dans le menu en jeu, à la manette : la sélection va sur « Arrêter » pendant le téléchargement, puis revient.
- [ ] Feuilleter le livret : revenir à une page déjà vue est instantané.

## Petites finitions (0.128.0)
- [ ] ⚙ Options ▸ Emplacements ▸ ajouter « D:\ » ou Documents : refusé, avec un sous-dossier proposé.
- [ ] Une console à description courte (Options ▸ fiche d'un système) : pas de « Lire la suite ».

## Les parties restaurées en double (0.127.0) — à faire ensemble, sur un PC d'essai
- [ ] Restaurer une sauvegarde sur un PC où une partie d'émulateur existe déjà, différente : la question « Une partie
      existe en deux versions » apparaît une fois ; « Remplacer ma partie » → la restaurée est en place, l'ancienne
      dans le dossier d'abri annoncé.
- [ ] Fermer la question sans répondre : ⚙ Options ▸ Sauvegarde montre « Voir les parties en double ».
- [ ] Effacer une partie restaurée, puis installer un autre émulateur : elle ne revient pas.

## Le logiciel système de la Switch (0.126.0)
- [ ] Eden SANS firmware mais avec tes clés (prod.keys dans `user\keys`) : lancer un jeu Switch → la question « Il
      manque le logiciel système de la Switch » (321 Mo, durée) → « Installer puis jouer » → le jeu démarre.
- [ ] Eden qui a DÉJÀ un firmware : aucune question, rien n'est touché.

## Vita3K en plein écran, installation qui avance (0.125.0)
- [ ] Lancer un jeu PS Vita : il s'ouvre en plein écran.
- [ ] Installer un jeu PC livré en archive (.zip/.7z) : une barre montre l'avancement de la décompression.

## Arrêter le pack MAME tout de suite (0.124.0)
- [ ] Pendant la réception du pack (cocher les CHD aide : gros fichiers) : « ⏸ Arrêter » → ça s'arrête en quelques
      secondes ; « Recevoir le pack » ensuite → la réception reprend où elle en était (pas depuis le début du fichier).

## La mise à jour du pack MAME (0.123.0)
- [ ] Rien à voir tant que Firehouse est en MAME 0.289 : l'écran du pack dit toujours « complet » (ou ce qu'il reste).
- [ ] Le jour où Firehouse passe en 0.290 : l'écran annonce « Mise à jour vers MAME 0.290 : N fichier(s) ont changé » ;
      après « ⬆ Mettre à jour le pack », les anciens sont dans `.frogtend-ancien\0.289\` du pack et les jeux démarrent
      (avec MAME mis à jour lui aussi).

## RetroArch servi par Firehouse (0.122.0)
- [ ] Sur un PC sans RetroArch : préparer une plateforme qui l'utilise (PlayStation, Super Nintendo…) : la question
      dit « fourni par Firehouse » avec environ 193 Mo ; après le oui, RetroArch démarre un jeu.
- [ ] ⚙ Options ▸ 🕹 Émulateurs : RetroArch ne propose PAS une mise à jour juste après son installation.

## Les jeux du pack MAME avec leur fiche (0.121.0)
- [ ] Après avoir reçu (une partie) du pack : « Mettre ces jeux dans ma ludothèque » : les jeux apparaissent avec leur
      jaquette ; Pac-Man et ses variantes ne font qu'UN jeu (les variantes dans « Versions »).
- [ ] Jouer à un jeu du pack depuis sa fiche : il démarre.
- [ ] L'écran du pack dit si ton MAME n'est pas en 0.289.

## Tout MAME depuis Firehouse (0.120.0)
- [ ] 📥 Importer ▸ MAME Arcade Full Set : la section « Tout MAME depuis Firehouse » annonce le nombre de fichiers, les
      Go, la durée et la place libre, dans un dossier « Frogtend\MAME » proposé.
- [ ] « Changer » vers ton dossier de ROM actuel : Frogtend doit REFUSER (il contient déjà autre chose).
- [ ] Recevoir, puis ⏸ Arrêter après quelques fichiers ; relancer : la suite reprend (les fichiers reçus ne sont pas
      redemandés).
- [ ] À la fin (ou après un arrêt), « Mettre ces jeux dans ma ludothèque », puis jouer à un jeu du pack.

## La liste MAME vient de Firehouse (0.118.0)
- [ ] 📥 Importer ▸ MAME Arcade Full Set, ton dossier de ROM MAME, **🔍 Trier le dossier** (sans choisir de fichier
      MAME.xml) : le tri doit se faire, avec les jeux retenus et les écartés par motif.
- [ ] Le refaire hors ligne (câble débranché) : la liste gardée doit servir.

## Tes jeux importés trouvent leur jaquette (0.117.0)
- [ ] 📥 Importer ▸ Reconnaître mes jeux importés, en bas : « Chercher mes jeux sans fiche » annonce un nombre ;
      lance la recherche : un message dit combien sont trouvés, à choisir, inconnus.
- [ ] Un jeu trouvé (par exemple un jeu Steam importé) : sa jaquette apparaît dans la grille, son résumé dans le
      panneau.
- [ ] « À choisir » : « Choisir » montre les propositions (titre, année, console) et « Aucun de ceux-là ».
- [ ] Tes jeux PS3 importés : Firehouse propose les éditions (pas d'image PS3 par cette voie, c'est normal).

## Vita plus rapide, sauvegardes annoncées (0.115.0)
- [ ] Lancer deux fois un jeu PS Vita : la seconde fois, il doit démarrer tout de suite (sans réinstallation).
- [ ] Mettre le seuil à 50 Mo (⚙ Options ▸ Emplacements), jouer à un jeu PS3, puis **💾 Sauvegarder** : Frogtend doit
      annoncer la taille et demander avant d'envoyer.

## Chacun ses parties PS Vita (0.114.0)
- [ ] (Avec le Vita3K installé par Frogtend.) Jouer à un jeu PS Vita avec ton profil : dans Vita3K, l'utilisateur à
      ton nom doit être celui de la partie, et ta partie d'avant doit être là (recopiée).
- [ ] Un autre profil lance le même jeu : il commence une partie neuve ; la tienne reste intacte.

## Chacun ses parties Wii U (0.113.0)
- [ ] (Avec le Cemu installé par Frogtend.) Jouer à un jeu Wii U avec ton profil : dans Cemu (Options ▸ Réglages
      généraux ▸ Compte), un compte à ton nom doit exister, et ta partie d'avant doit être là (recopiée).
- [ ] Un autre profil lance le même jeu : il commence une partie neuve ; la tienne reste intacte.
- [ ] Dans le journal de Cemu (`log.txt`), la ligne « using account <ton nom> » confirme le bon compte.

## Chacun ses parties Switch (0.112.0)
- [ ] Jouer à un jeu Switch avec ton profil : dans Eden (Émulation ▸ Configurer ▸ Profils), un utilisateur à ton nom
      doit exister, et ta partie d'avant doit être là (recopiée).
- [ ] Un autre profil de la famille lance le même jeu : il doit commencer une partie neuve, et la tienne rester intacte.
- [ ] **💾 Sauvegarder** : ta sauvegarde compte tes parties Switch.

## Les parties PS3 dans la sauvegarde (0.111.0)
- [ ] Après avoir joué à un jeu PS3, **💾 Sauvegarder** : la sauvegarde chez Firehouse doit compter des fichiers de
      plus (tes parties PS3).
- [ ] Sur le PC de test (ou après une restauration) : relancer le jeu PS3 ; ta partie doit être là. (À vérifier :
      RPCS3 accepte une partie revenue sous un autre numéro de compte.)

## Les mises à jour PS3 dans l'ordre (0.110.0)
- [ ] Sur un jeu PS3 servi avec ses mises à jour (Gran Turismo 5, God of War: Ascension…), une fois le jeu installé :
      le bloc **📦 Contenus** liste « Mise à jour 01.05 », « 01.06 »… dans l'ordre.
- [ ] Cocher seulement la dernière : les précédentes doivent se cocher seules ; en décocher une : les suivantes se
      décochent.
- [ ] Installer (RPCS3 fermé) : à la fin, toutes notées installées ; dans RPCS3, le jeu affiche la dernière version.
- [ ] Dans le dossier de RPCS3, `.frogtend-sauvegardes` contient une copie de tes parties de ce jeu (si tu en avais).

## Lire une carte e-Reader (0.109.0)
- [ ] **⚙ Options ▸ Émulateurs** : pour « e-Reader », choisir **mGBA** (Frogtend propose de l'installer, avec sa
      taille). Faire de même pour « Game Boy Advance » si tu veux.
- [ ] Mettre une carte sur le PC (par exemple **Air Hockey-e**), puis **▶ Jouer**. On doit voir la fenêtre « Il manque
      la cartouche e-Reader » ; **Voir la cartouche** doit montrer « e-Reader (USA) » et sa taille.
- [ ] Une fois la cartouche arrivée, **▶ Jouer** à nouveau : mGBA s'ouvre en plein écran sur l'e-Reader, et la carte
      doit être lue (l'e-Reader demande de « scanner » : la carte est déjà glissée). Dis-moi ce que tu vois.
- [ ] Avec deux cartes de **Pokemon-e TCG** : **▶ Jouer** doit demander laquelle lire.
- [ ] Dans Taodbox, le même parcours à la manette : **la manette marche-t-elle dans mGBA** sans rien régler ?
- [ ] Pendant la carte, **Pause/Attn** (menu en jeu) : mGBA doit s'arrêter derrière le menu, et « Quitter » le fermer.
- [ ] Avec un profil qui a un accent (par exemple « Zoé ») : la carte se lit, et la partie de l'e-Reader se retrouve
      au lancement suivant.

## Par où commencer (parcours conseillé, 03/10)
Dans cet ordre, chaque étape prépare la suivante ; le détail de chacune est plus bas, dans sa section.
0. ✅ **Fait le 03/10** : Asura's Wrath décompressé et lancé dans RPCS3 — « ça fonctionne nickel » (Seb).
1. **Installer la dernière version** (⚙ Options ▸ À propos ▸ Chercher une mise à jour).
2. **⚙ Options ▸ Emplacements ▸ Les autres dossiers de Frogtend** : choisir le dossier des **abris** (ton abri de
   Dune y est rangé) et celui des **outils** — section « Pas de pieuvre ».
3. **📥 Importer ▸ Fichiers ROM** sur ton dossier NES (laisser les fichiers où ils sont) — sections « Importer » et
   « Une fiche par jeu ».
4. **⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements**, puis **🎮 Connecter mes émulateurs** ; regarder le panneau d'un jeu
   NES, Sega CD, Dreamcast, 3DO, PC Engine, GameCube ou Wii — sections « Les succès ».
5. **Jouer** à un jeu NES par RetroArch : il doit te saluer par ton nom (succès) ; essayer **Pause/Attn** (menu en
   jeu).
6. **Comptes des boutiques** : régénérer la clé Steam puis l'importer ; lire GOG Galaxy ; se connecter à Epic, GOG,
   Prime Gaming, PlayStation et récupérer les jeux offerts.
7. Le reste à ton rythme : Taodbox et manettes (sonde), MAME, DOS, Cheat Engine, assistant, consoles récentes.

## Décompresser pour jouer (0.43.0) — ✅ RÉUSSI le 03/10
> **Pourquoi c'est bloquant (décision de Seb, 03/10) :** tout le travail sur la PS3 (jeux, DLC déjà livrés, succès)
> repose sur une hypothèse : **RPCS3 démarre directement un .iso PS3 déchiffré**. La presse le dit, mais personne ne
> l'a vu marcher chez toi. On n'avance sur rien d'autre (DLC Xbox 360 et Vita, profils de manette par jeu, manettes
> PlayStation dans Dolphin) avant ce résultat.
>
> **Ce que la réponse implique :**
> - ✅ **Le jeu démarre** : l'approche est validée. Les 6 autres jeux PS3 peuvent être décompressés (≈ 208 Go en
>   tout : vérifier la place sur E: avant), et on reprend les lots en attente.
> - ⚠️ **RPCS3 refuse l'.iso** : d'abord, mettre RPCS3 à jour (⚙ Options ▸ Émulateurs) — la lecture des .iso est un
>   ajout récent. S'il refuse encore, Frogtend changera d'approche : extraire le CONTENU de l'.iso (le dossier
>   `PS3_GAME`, format que RPCS3 lit depuis toujours) au lieu de l'.iso seul. Frogtend sait déjà lire l'intérieur d'un
>   .iso. Ce changement prendra une livraison, et le même essai sera à refaire.
> - ❌ **Le jeu démarre puis plante ou affiche un écran noir** : c'est un souci de RPCS3 ou de ce jeu, pas de
>   Frogtend. Note ce que dit RPCS3 (ou envoie une capture) ; on regardera sa liste de compatibilité.
>
> Dans tous les cas, l'archive .zip reste intacte : rien n'est perdu, et le dossier décompressé peut être supprimé
> par toi si l'essai échoue.

- [x] Importe tes jeux PS3 (`E:\Games\Playstation 3`, « zip ») et sélectionne **Asura's Wrath** (le plus petit :
      6,7 Go). **Attendu :** « 🗜 Ce jeu est rangé dans une archive » et le bouton **🗜 Décompresser pour jouer**.
- [ ] Clique : la fenêtre annonce la taille, le dossier (`E:\Games\Playstation 3\Asuras Wrath (Europe)
      (EnJaFrDeEsIt)`), la place libre et la durée. Dis oui : la barre avance. **Attendu à la fin :** le message
      « est prêt », le zip toujours là, l'.iso dans le nouveau dossier.
- [x] ✅ **▶ Jouer** : RPCS3 démarre le jeu depuis l'.iso (60 i/s, Seb 03/10). **Dis-moi lequel des trois cas ci-dessus tu as obtenu**
      (démarre / refuse l'.iso / plante), avec la version de RPCS3 (affichée dans sa fenêtre).
- [ ] Le bloc 🏆 RetroAchievements ne parle plus de « version zippée ».
- [ ] Un jeu NES zippé ne propose PAS de décompresser (les émulateurs lisent les cartouches zippées).

## Cartes e-Reader (0.107.0)
- [ ] Fiche de « Pokemon-e TCG » : « 🔎 Chercher » une carte ; « ➕ Ajouter cette carte » sur deux cartes ; elles
      arrivent dans le même dossier ; « 🗑 Retirer » l'une : l'autre reste.

## Avant la bêta (2) (0.105.0)
- [ ] ⚙ Options ▸ Emplacements : « Place au plus des images gardées » (500 Mo à 10 Go).
- [ ] Taodbox après une synchronisation, puis Internet coupé : photos et logos des consoles toujours là.

## Avant la bêta (1) (0.104.0)
- [ ] Un mod Nexus rangé dans un seul dossier : « 🧩 Où poser… ? » (contenu / dossier tel quel) ; fermer = rien posé.
- [ ] Installer un mod GitHub ou Nexus sur un jeu installé par Frogtend : « 💾 Copier le jeu ? » (taille annoncée) ;
      un 2e mod du même jeu ne le redemande pas.
- [ ] Un jeu GameCube en 2 disques dans Dolphin : au changement de disque, Dolphin passe seul au disque 2.

## Icônes des consoles (0.103.0)
- [ ] Liste des plateformes : une icône devant chaque console, de la couleur du texte ; changer de skin (clair /
      sombre) : elles suivent.

## Consoles dans Taodbox (0.102.0)
- [ ] Taodbox (au moins deux consoles) : les boutons portent les logos ; un logo absent → le nom.
- [ ] Choisir une console : sa photo en fond, sous un voile (texte lisible) ; s'arrêter sur un jeu qui a un fond :
      le fond du jeu passe devant, sans clignoter d'un jeu à l'autre.
- [ ] « ⓘ Crédits » (à la manette) : auteur, licence, adresse.

## Fiche de chaque console (0.101.0)
- [ ] Après une synchronisation, choisir « 3DO » (ou une autre console) : bannière ou logo, fabricant · année,
      description (« Lire la suite »), et sous l'image / le texte les crédits avec « source » (ouvre la page).
- [ ] Débrancher Internet : la fiche et son image restent là.

## Noms courts des consoles (0.100.0)
- [ ] Après une synchronisation : « Mega Drive », « Super Nintendo »… dans la colonne des plateformes (à la bonne
      lettre), la fiche d'un jeu, Taodbox (boutons des consoles).
- [ ] Tes réglages par console (émulateur, dossier, plateformes masquées) sont toujours là.

## Finitions avant la bêta (0.99.1)
- [ ] Moonlight ▸ Taodbox sur un PC sans profil : « 👋 Bienvenue ! », boutons atteints à la manette ; « ⌨ Créer
      au clavier » ramène au bureau.
- [ ] Un disque USB externe branché : « Où ranger tes jeux ? » propose un disque INTERNE (non vérifié en vrai :
      Venkman n'avait aucun disque USB branché).
- [ ] Après une restauration, un émulateur réglé par ⚙ Options ▸ Émulateurs : « N partie(s) restaurée(s) reposée(s) ».

## PC neuf ou formaté (0.99.0) — À FAIRE ENSEMBLE à l'installation neuve
- [ ] Profil neuf, premier « Mettre dans ma ludothèque » : « 📁 Où ranger tes jeux ? » propose `<disque>\Frogtend\Jeux`
      avec la place libre ; un oui → le jeu se télécharge là.
- [ ] Premier jeu d'une console sans émulateur : « Prêt à jouer » propose `<disque>\Frogtend\Emulateurs`.
- [ ] Profil recréé au MÊME nom : « 📥 Une sauvegarde existe » ; répondre Annuler → aucune sauvegarde ne part
      (« Restaurer / Remplacer / Plus tard » proposé une fois).
- [ ] Restaurer : anciens dossiers absents → « Tes jeux étaient rangés dans … : où les ranger ? » ; puis une console
      réinstallée par Prêt à jouer → « N partie(s) restaurée(s) reposée(s) ».
- [ ] Après restauration, jouer une partie (sauvegarde auto) : chez Firehouse, les parties des jeux PAS encore remis
      sont toujours là.

## Contenus PS3 de Firehouse (0.98.0)
- [ ] Un jeu PS3 téléchargé depuis Firehouse avec ses DLC (God of War III) ▸ 📦 Contenus additionnels : la liste
      montre les paquets (DLC) et leurs licences ; « Tout cocher » ▸ Installer, RPCS3 FERMÉ : chaque contenu
      installé ; le jeu les voit en jeu.
- [ ] RPCS3 ouvert pendant l'installation : refusé (« ferme-le d'abord »).
- [ ] Réinstaller un contenu déjà installé : message clair, rien d'abîmé.
- [ ] GTA V ▸ 💾 Mettre mes parties à l'abri : le dossier `Profiles\<ton profil>` est dans l'abri.

## Parties Steam hors du nuage (0.97.0)
- [ ] XCOM 2 ▸ ⚙ Gérer le jeu ▸ 💾 Mettre mes parties à l'abri : le message compte des fichiers « pris hors du
      nuage » ; dans l'abri, un dossier `hors-nuage` avec les parties de `Documents\My Games\XCOM2\…\SaveData`.
- [ ] Pendant une partie lancée depuis Steam : refusé (« quitte-le d'abord »).

## Fiches des jeux de boutique (0.96.0)
- [ ] Ludothèque ▸ XCOM 2 (Steam) : le panneau montre le résumé en français, « Stratégie », Firaxis Games, la date
      et des captures.
- [ ] Horizon Zero Dawn (GOG) : le résumé en anglais, avec « En anglais : la boutique n'a pas de texte français ».
- [ ] Faire défiler vite la grille au clavier : la fiche n'arrive que sur la carte où l'on s'arrête.

## Jeux Epic lancés par Epic (0.95.0) — À ESSAYER AVEC MOI
- [x] (✅ Seb 18/11 : lancé par Epic, menu en jeu de Frogtend, quitté par lui, fin comptée 38 s) Ludothèque : TerraScape a sa carte (pastille « Epic ») ; ▶ Jouer : « Epic Games lance… », Epic s'ouvre et le
      jeu démarre ; menu en jeu, « Quitter », temps de jeu.
- [ ] En Taodbox : TerraScape est dans la grille.

## Un jeu, une carte (0.94.0)
- [ ] D'abord : ⚙ Options ▸ Boutiques ▸ GOG Galaxy ▸ relire tes jeux (les cartes se réunissent à cette lecture).
- [ ] Ludothèque : GTA V n'apparaît qu'une fois, avec les pastilles « Steam » et « Epic » ; filtre « Epic » : il est
      là aussi.
- [ ] Un jeu installé des deux côtés (s'il y en a un) : ▶ Jouer demande « avec… Steam / GOG » ; Annuler ne lance
      rien ; ⚙ Gérer le jeu demande aussi la copie.
- [ ] Pastilles sur toutes les cartes : « Firehouse » pour un jeu de Firehouse, « Disque » pour un jeu importé.
- [ ] En Taodbox : une carte par jeu, ses pastilles, la croix et A pour choisir la copie.

## Jeux GOG lancés par Galaxy (0.93.0) — À ESSAYER AVEC MOI
- [ ] Ludothèque ▸ Horizon Zero Dawn (GOG) : ▶ Jouer (pas « Jouer (GOG Galaxy) ») ; le message « GOG Galaxy
      lance… » ; Galaxy s'ouvre et le jeu démarre (la commande de Galaxy n'est pas documentée : c'est LE test) ;
      menu en jeu, « Quitter », temps de jeu.
- [ ] Cyberpunk 2077 : son prélanceur, puis le jeu — la partie reste-t-elle suivie jusqu'au jeu, et se finit-elle
      quand on quitte ?
- [ ] En Taodbox : les deux jeux GOG sont dans la grille.

## Succès RetroAchievements en détail (0.92.0)
- [ ] Il faut ton compte RetroAchievements relié (⚙ Options ▸ Succès).
- [ ] Un jeu d'émulateur reconnu (panneau : « x / y succès ») ▸ 🏆 Voir les succès : badges, points, dates, rareté.
- [ ] Pendant une partie : menu en jeu ▸ 🏆 Succès, à la manette.
- [ ] Sans Internet : « RetroAchievements ne répond pas ».

## Jeux PC de fans en archive (0.91.0)
- [ ] Ludothèque ▸ Windows ▸ « Megaman's Christmas Carol 3 » (60 Mo) : télécharger, installer ; aucun choix de
      programme demandé ; ▶ Jouer lance le jeu.
- [ ] Retirer le jeu : son dossier disparaît entièrement.

## Succès en détail (0.90.0)
- [ ] Ludothèque ▸ un jeu GOG avec succès ▸ panneau ▸ 🏆 Voir les succès : la liste, obtenus d'abord, icônes,
      dates, rareté ; ← Retour (ou Échap) revient.
- [ ] Un jeu Steam installé (Final Fantasy VIII…) ▸ ⚙ Gérer le jeu ▸ 🏆 Succès : 34 succès, 29 obtenus.
- [ ] En Taodbox, même chemin à la manette : on reste en plein écran, la croix parcourt la liste, B revient.
- [ ] Pendant une partie d'un jeu Steam : menu en jeu ▸ 🏆 Succès, à la manette ; la ligne choisie reste lisible.

## Mods dans les jeux Steam (0.89.0) — À ESSAYER AVEC MOI
- [ ] GTA V ▸ ⚙ Gérer le jeu ▸ 🧩 Mods ▸ un mod : REFUSÉ d'abord (BattlEye), sans choisir où le poser.
- [ ] Un jeu solo (Skyrim SE, XCOM 2) ▸ 🧩 Mods : l'avertissement « Risque de bannissement » (Annuler d'abord) ;
      un mod installable d'un clic ou par Nexus (« Mod Manager Download ») : il s'installe ; dans le dossier du jeu
      chez Steam, AUCUN dossier « Frogtend » n'apparaît.
- [ ] Le retirer : le jeu redevient comme avant (Steam ▸ Vérifier l'intégrité : rien à réparer).
- [ ] Pendant que Steam met le jeu à jour, ou pendant une partie : refusé, avec la raison.
- [ ] Après une vraie mise à jour Steam d'un jeu moddé : le mod est marqué ⚠ ; le retirer propose « Vérifier
      l'intégrité » et ouvre bien la vérification dans Steam.

## Jeux Switch avec mises à jour et DLC (0.88.0)
- [ ] Il faut Eden installé par Frogtend (⚙ Options ▸ Émulateurs).
- [ ] Un jeu Switch servi avec contenus (Fire Emblem Three Houses : 16 Go + 1,7 Go) : télécharger, installer ;
      le message dit que les mises à jour et DLC sont dans le bloc « 📦 ».
- [ ] Bloc « 📦 » : 1 mise à jour et 6 DLC listés ; les cocher ▸ Eden ferme ▸ « Rendre disponible ».
- [ ] ▶ Jouer : Eden démarre le jeu en v1.2.0, et les DLC (Cindered Shadows…) sont dans le jeu.

## Parties des jeux Steam à l'abri (0.87.0)
- [ ] XCOM 2 ▸ ⚙ Gérer le jeu ▸ 💾 Mettre mes parties à l'abri : « 42 fichier(s) de parties (environ 94 Mo) mis à
      l'abri ». Dans ton dossier des abris : un dossier du jeu avec `nuage-steam\…\Documents\my games\…`.
- [ ] Recommencer tout de suite : « Déjà à l'abri ».
- [ ] Jouer une partie, sauvegarder, quitter, recommencer : un nouvel abri.
- [ ] Pendant une partie : refusé (« quitte-le d'abord »).
- [ ] Sauvegarde du profil chez Firehouse : les parties XCOM 2 y sont.

## Triches et Cheat Engine pour les jeux Steam (0.86.0)
- [ ] Ludothèque ▸ un jeu Steam installé ▸ ⚙ Gérer le jeu ▸ 🧰 Triches et Cheat Engine : la page s'ouvre, avec
      « Anti-triche » et « Jeu en ligne » (GTA V : BattlEye, oui ; XCOM 2 : en partie).
- [ ] Lancer GTA V par Frogtend, puis « Brancher Cheat Engine » : REFUSÉ, avec la raison (BattlEye). (Ne lance PAS
      Cheat Engine sur GTA V autrement.)
- [ ] Un jeu solo (XCOM 2 en solo, ou Skyrim SE) : « Brancher Cheat Engine » → l'avertissement « Risque de
      bannissement » ; « Annuler » ne lance rien ; « Lancer quand même » → Cheat Engine s'ouvre, déjà branché sur le
      jeu (son nom en haut de Cheat Engine).
- [ ] Même chose depuis le menu en jeu, à la manette : l'avertissement se pilote à la manette, « Annuler » choisi
      d'abord.

## Jeux sur plusieurs disquettes zippées (0.85.1)
- [ ] Ludothèque ▸ NEC PC-8801 ▸ « Xak » : télécharger (moins de 1 Mo), installer : à côté des 4 zips, 4 fichiers
      .d88 apparaissent dans le dossier du jeu.
- [ ] ▶ Jouer : le jeu démarre sur le disque 1 ; quand il demande le disque 2, le changer par le menu de RetroArch
      (Disc Control) marche.
- [ ] Retirer le jeu : tout le dossier disparaît ; si tu as sauvegardé une partie, elle est dans tes abris.

## Jeux Steam suivis par Frogtend (0.85.0) — À ESSAYER AVEC MOI
- [ ] Ma ludothèque : un jeu Steam installé (GTA V, XCOM 2…) a « ▶ Jouer » (pas « Jouer (Steam) ») ; « Sur ce PC »
      montre son dossier Steam.
- [ ] ▶ Jouer : le message « Steam lance… » s'affiche ; le jeu démarre ; la touche du menu en jeu marche ;
      « Quitter » ferme le jeu ; le temps de jeu augmente. Essayer aussi avec Steam FERMÉ au départ.
- [ ] Un second clic sur Jouer pendant le démarrage ne lance rien de plus.
- [ ] En Taodbox : le jeu est dans la grille, une seule fois.
- [ ] Ouvrir un profil sans compte Steam, puis revenir : le jeu et son temps de jeu sont toujours là.

## MAME reconnu un par un (0.84.2)
- [ ] 📥 Importer ▸ 🔗 Reconnaître mes jeux importés après avoir importé ton MAME : la plupart des jeux MAME passent
      en « Reconnus » ; un jeu Neo-Geo dit « il manque à côté du jeu : neogeo (BIOS) » si le BIOS n'est pas dans le
      même dossier.

## Un jeu importé relié (0.84.1)
- [ ] Après une reconnaissance : un jeu NES reconnu apparaît UNE fois dans Ma ludothèque, avec la jaquette de
      Firehouse ; « 📄 Voir la fiche » ouvre sa fiche ; ▶ Jouer lance ton fichier.
- [ ] Ouvrir le profil d'une autre personne qui voit ce jeu : il est « sur ce PC », ▶ Jouer marche, ⚙ Gérer n'est
      pas proposé.
- [ ] ⚙ Gérer le jeu ▸ « Ce n'est pas ce jeu » : il redevient ton jeu importé, sans fiche.

## Reconnaître mes jeux importés (0.84.0)
- [ ] 📥 Importer ▸ 🔗 Reconnaître mes jeux importés : l'annonce dit combien de fichiers seront lus et leur poids.
      Lancer : la barre avance, puis le compte rendu (reconnus, à vérifier, inconnus). Essai réel du 20/10 sur 90 de
      tes fichiers : ~85 % des NES/SNES reconnus à coup sûr ; MAME surtout « à vérifier » (ton romset est fusionné).
- [ ] « À vérifier » : « C'est ce jeu » sur un jeu, « Ce n'est pas lui » sur un autre ; relancer la reconnaissance :
      le second ne revient pas.
- [ ] « Ne plus relier » sur un jeu reconnu : il revient dans « À vérifier ».
- [ ] Un jeu relié : « Mettre dans ma ludothèque » depuis le catalogue de Firehouse refuse de le retélécharger.

## Jeux Steam et GOG (0.83.0)
- [ ] 🛒 Boutiques ▸ Steam : un jeu en cours de téléchargement dans Steam n'apparaît PAS comme installé ; il le
      devient quand Steam a fini.

## Progression d'un mod (0.82.3)
- [ ] Installer un mod un peu gros (quelques dizaines de Mo) : en bas, l'étape change (Téléchargement →
      Décompression → Pose dans le jeu), la barre avance, la vitesse et « encore … » s'affichent ; un clic ne ferme
      pas le message ; il disparaît à la fin, remplacé par « installé ».

## Mods en .7z (0.82.2)
- [ ] Sur Nexus, « Mod Manager Download » sur un fichier **.7z** (petit) depuis ⚙ Gérer le jeu ▸ 🧩 Mods ▸ 🌐 :
      Frogtend demande où le poser puis ton accord ; le mod devient ✅ ; Retirer remet le jeu comme avant.
- [ ] Un fichier .rar : Frogtend dit poliment qu'il ne sait pas encore le poser.

## Archives 7z lues à part (0.82.1)
- [ ] Décompresser un jeu en .7z (⚙ Gérer le jeu ▸ Décompresser) : la barre de progression avance, le jeu se lance.
- [ ] Un jeu PC Engine en .7z : son panneau RetroAchievements dit toujours si ta version est compatible.
- [ ] Pendant une décompression, regarde le Gestionnaire des tâches : un 2e « Frogtend » apparaît le temps de la
      lecture, sans fenêtre, puis disparaît. Rien d'autre ne doit s'ouvrir.

## Les mods de Nexus Mods (0.82.0)
> La mise à jour vers 0.82.0 prend les liens « Mod Manager Download » (une seule fois : si tu les rends ensuite à un
> autre programme, Frogtend ne les reprend jamais). Si Vortex ou Mod Organizer est installé chez toi, Frogtend prend
> leur place pour ces liens (et les leur rend si tu désinstalles Frogtend).
- [ ] ⚙ Options ▸ Comptes ▸ 🧩 Nexus Mods ▸ **🌐 Trouver ma clé** : la page de la clé s'ouvre (sinon, dis-moi
      l'adresse où tu la trouves). Colle ta « Personal API Key » : on doit voir ton nom de compte Nexus.
- [ ] Un jeu PC installé qui a des mods 🌐 (Skyrim ?) ▸ ⚙ Gérer le jeu ▸ 🧩 Mods ▸ un mod 🌐 ▸ **Ouvrir sur Nexus** :
      la page s'ouvre. Clique « Mod Manager Download » sur un fichier **.zip** (petit, pour l'essai) : Frogtend
      revient avec « Où poser … ? » puis l'accord ; après le oui, le mod est ✅ installé dans la liste.
- [ ] Même chose avec Frogtend FERMÉ : le clic sur le site doit ouvrir Frogtend, puis la fenêtre arrive une fois ton
      profil ouvert.
- [ ] Un clic pendant que Frogtend est déjà ouvert : pas de 2e fenêtre de Frogtend.
- [ ] Un fichier .rar : Frogtend dit poliment qu'il ne sait pas encore le poser (les .7z passent depuis 0.82.2).
- [ ] Retirer le mod (🧩 Mods ▸ ✅ le mod ▸ Retirer) : le jeu redevient comme avant.
- [ ] Pendant une partie, cliquer « Mod Manager Download » : rien ne s'ouvre avant la fin de la partie.
- [ ] À vérifier par moi avec toi : l'adresse du serveur de téléchargement de Nexus, la forme exacte de la clé du lien.

## Retouches PS3 en français (0.81.2)
- [ ] Asura's Wrath ▸ 🩹 Retouches du jeu : les noms sont en français ; « Menu développeur » montre sa remarque en
      français avant d'activer.
- [ ] Une retouche activée marche toujours en jeu (RPCS3 reçoit le nom anglais d'origine).
- [ ] Hors ligne : les retouches actives restent affichées (nom de Frogtend, ou anglais marqué) et se désactivent.

## Codes et mods des jeux importés (0.81.1)
- [ ] Un jeu importé de ton disque (une ROM, ou Mega Man Rock Force) ▸ sa fiche ▸ 🎯 Triches et mods : des codes
      apparaissent (s'il y en a pour ce jeu).
- [ ] Pose un code dans l'émulateur : il marche en jeu.

## Les mods des jeux PC (0.81.0)
- [ ] Un jeu PC installé ▸ ⚙ Gérer ▸ 🧩 Mods : la liste (⬇ d'un clic, 🔗 à la main).
- [ ] ⬇ un mod : la fenêtre dit sa taille et son partage ; oui → « installé : N ajouté(s), M remplacé(s) ».
- [ ] Lance le jeu : le mod marche (ex. Ultimate Spider-Man + Fusion Fix : écran large).
- [ ] 🧩 Mods ▸ ✅ le mod ▸ Retirer : le jeu redevient comme avant.
- [ ] 🔗 un mod : « Ouvrir la page » ouvre le navigateur (au bureau) ; au canapé, Frogtend dit de le faire à l'écran
      du PC.

## Les scores d'arcade de chacun (0.80.0)
- [ ] Un jeu d'arcade qui garde ses meilleurs scores : fais un score, quitte, relance : le score est là.
- [ ] Change de profil, lance le même jeu : pas le score de l'autre (au tout premier lancement, le profil reçoit une
      copie de ce que MAME avait avant).
- [ ] Dans le dossier de MAME : `Profils\<ton profil>
vram` et `cfg` contiennent le jeu.

## Sauver dans les jeux d'arcade (0.79.0)
- [ ] Un jeu d'arcade (MAME) ▸ menu en jeu : 💾 Sauver, 📂 Charger, 🔄 Recommencer sont là.
- [ ] 💾 Sauver, joue un peu, 📂 Charger : tu reviens au moment sauvé.
- [ ] 🔄 Recommencer : le jeu redémarre ; le menu marche encore ensuite (pause, sauver).
- [ ] Un autre profil de la maison : son 📂 Charger dit « aucune sauvegarde rapide » (chacun la sienne).

## Les patchs PS3 (0.78.0)
- [ ] Asura's Wrath ▸ ⚙ Gérer ▸ 🩹 Retouches du jeu : 6 retouches ; le texte dit que 2 autres (la démo) ne sont pas
      montrées.
- [ ] « Sans flou de mouvement » : Frogtend demande d'installer la liste (1,2 Mo) ; oui → ✅ devant la retouche.
- [ ] « Débloquer les images par seconde » : la remarque de l'auteur (en anglais) s'affiche avant d'activer.
- [ ] Débranche Internet, rouvre l'écran : seules les retouches actives, et on peut les désactiver.
- [ ] Lance le jeu : le flou de mouvement a disparu. Dans RPCS3 ▸ Gestionnaire de patchs, le patch est coché.
- [ ] Re-choisis-le : ⬜ ; relance : le flou revient.
- [ ] « Débloquer les images par seconde » seul ne suffit peut-être pas : la remarque dit que le plafond dépend du
      « Vblank » de RPCS3 (non réglé par Frogtend) ; à essayer.

## Manette → clavier, plus simple (0.77.0)
- [ ] Un jeu PC fait pour le clavier ▸ ⚙ Gérer ▸ 🕹 Jouer à la manette ▸ ✏ Bouton par bouton ▸ A : la fenêtre
      « Appuie sur la touche » ; appuie sur Espace : A → Espace.
- [ ] Appuie sur Z : Frogtend demande « 🧭 Déplacement haut » ou « 🔤 La lettre Z ».
- [ ] Échap : il demande confirmation (« quitte certains jeux ») ; la touche Windows : « pas encore possible ».
- [ ] « 📋 Dans la liste… », « ⬜ Aucune touche », « Annuler » marchent à la souris.
- [ ] En jeu, un bouton TENU dans un menu (liste d'options, inventaire) : ça défile comme une touche tenue.
- [ ] « 🔁 Un bouton tenu répète sa touche : non » : chaque appui = une seule touche.

## Gérer un jeu depuis le canapé (0.76.0)
- [ ] Taodbox, une jaquette choisie, **Y** : « ⚙ Gérer » s'ouvre ; la croix et A choisissent, B revient.
- [ ] 🕹 Émulateur, 🎮 Commandes, 📀 Version (Dune ou un jeu à plusieurs versions), 🎨 Image et fluidité (Asura's
      Wrath) : chacun se règle à la manette, sans souris.
- [ ] Il n'y a ni « 🗑 Retirer », ni « ➕ Un autre émulateur… », ni « 📂 Un autre programme… ».
- [ ] Le menu fermé, la même jaquette reste choisie (A la lance).
- [ ] Au clavier en Taodbox : la touche Menu (≣) fait pareil ; à la souris, le clic droit.
- [ ] Au bureau : « ⚙ Gérer le jeu » est comme avant (Retirer, Un autre émulateur… sont là).
- [ ] Par Moonlight (manette de la box) : Y marche aussi (non vérifié avec la manette virtuelle de Sunshine).

## Jeux Xbox : prévenu avant de lancer (0.75.0)
- [ ] (Quand un jeu Xbox sera là : aucun au stock ni chez toi au 19/10.) Une image XISO se lance dans xemu comme avant.
- [ ] Une image « Redump » (≈ 7 Go) : ▶ Jouer ouvre une fenêtre qui explique pourquoi elle ne se lance pas ; xemu
      ne s'ouvre pas. Pareil depuis Taodbox : la fenêtre se ferme à la manette.
- [ ] Un jeu Xbox encore en .zip : la fenêtre renvoie au bouton « 🗜 Décompresser pour jouer ».

## Image et fluidité d'un jeu PS3 (0.74.0)
- [ ] Asura's Wrath ▸ ⚙ Gérer le jeu ▸ 🎨 Image et fluidité : les 5 lignes (la 6e, netteté, apparaît avec
      « Plus net »), chacune « — comme RPCS3 ».
- [ ] Résolution ▸ 200 % ; Agrandissement ▸ Plus net ; puis joue : l'image est plus fine (et le jeu un peu plus lourd).
      Dans RPCS3, clic droit sur le jeu ▸ « Change Custom Configuration » : ces deux réglages y sont.
- [ ] Un autre jeu PS3 : il garde ses réglages habituels.
- [ ] ↩ Valeurs de RPCS3 : le jeu redevient comme avant.
- [ ] Un jeu encore en .zip (God of War III…) : Frogtend dit de le décompresser d'abord.
- [ ] (0.74.1) Chez toi le cache de shaders est allumé : AUCUN avertissement « ⚠ RPCS3 est réglé pour oublier… » sous
      le titre du menu. (Si tu veux voir l'avertissement : coche « Disable On-Disk Shader Cache » dans RPCS3, rouvre
      le menu, puis décoche-le.)

## Où Frogtend écrit (0.73.0)
- [ ] (Si tu prépares un nouvel émulateur avec « Prêt à jouer » ou l'assistant) : il s'installe comme avant, ses
      fichiers système et son cœur sont posés.
- [ ] Réglages ▸ Emplacements ▸ Abris de parties ▸ un dossier : réglé comme avant.
- [ ] Importer ▸ chercher dans un dossier réseau (\\…) : Frogtend prévient d'abord que ce peut être long.

## Les choix de fichiers par le cœur (0.72.0) — ⚠️ À ESSAYER EN PREMIER
Toutes les fenêtres « Choisir un fichier / un dossier » de Frogtend passent désormais par le cœur : je n'ai pas pu
l'essayer moi-même (il faut un clic). Si l'une ne s'ouvre pas, dis-le-moi tout de suite.
- [ ] Réglages ▸ Emplacements ▸ Ajouter ▸ « 📂 Choisir un dossier » : la fenêtre de Windows s'ouvre, au-dessus de
      Frogtend ; le dossier choisi s'ajoute.
- [ ] Bon à savoir : un choix ne sert qu'une fois, pendant 10 minutes. Si un import ou « installé ailleurs » refuse
      avec « choisis-le avec l'explorateur », refais simplement le choix.
- [ ] Importer ▸ un jeu Windows ▸ un raccourci (.lnk) : le jeu se lance (avant, un raccourci importé ne démarrait
      pas).
- [ ] Importer ▸ un jeu Windows ▸ « Choisir le programme » : la fenêtre s'ouvre ; l'import réussit.
- [ ] (Si tu l'utilises) ⚙ Gérer ▸ « Un autre programme… » : la fenêtre s'ouvre ; le choix est enregistré.

## Ce que Frogtend lance et efface (0.71.0)
- [ ] Un jeu PS3 : il se lance comme avant (RPCS3 est réglé).
- [ ] RPCS3 ▸ installer le micrologiciel (si on te le propose) : accepté comme avant.
- [ ] Un jeu PC lancé par un .bat : il se lance comme avant.
- [ ] (Facultatif) « Le jeu est installé ailleurs » ▸ choisis C:\ ou ton dossier « Documents » : refusé avec une
      explication ; un vrai dossier de jeu : accepté.
- [ ] (Facultatif) ⚙ Gérer ▸ Changer ce qui lance le jeu ▸ « Un autre programme… » ▸ un raccourci du Bureau :
      accepté.
- [ ] (Si un jour tu retires un jeu installé par un installeur ailleurs) : Frogtend dit qu'il reste installé et
      propose son désinstalleur ; refuse, rien ne se passe ; accepte, la fenêtre du désinstalleur s'ouvre.

## Les infos dans la fiche du jeu (0.70.0)
- [ ] Ouvre la fiche de Contra III (ou d'un jeu SNES) : « Sortie : 28 février 1992 » et « Avis des joueurs :
      ★ 4,3 / 5 » dans les informations.
- [ ] La fiche d'un de tes jeux installés : les mêmes lignes apparaissent (relues en direct).
- [ ] Un jeu sans ces infos : aucune ligne vide, rien d'anglais.

## Les lignes de commande de la maison (0.69.0)
- [ ] Un jeu PS3 : il se lance comme avant (ton RPCS3 réglé à la main n'est pas touché, aucune question au lancement).
- [ ] (Si un jour tu prépares Dolphin, PCSX2 ou un autre émulateur avec « Prêt à jouer ») : le jeu démarre en plein
      écran, directement.
- [ ] Une machine de salon par MAME (RCA Studio II…) : le jeu démarre ; le menu en jeu ne promet PAS de pause pour
      elles (seulement pour l'arcade).

## Apostrophes et virgules dans les dossiers (0.68.2)
- [ ] Rien à faire chez toi aujourd'hui (aucun de tes dossiers n'en a). Si un jour tu ranges des émulateurs dans un
      dossier comme « Jeux d'émulation » : xemu, Eden et Azahar démarrent normalement depuis Frogtend.

## La sauvegarde et les jeux visibles (0.68.1)
- [ ] 👤 Mon profil ▸ Sauvegarder maintenant : la sauvegarde se fait comme avant (le nombre de fichiers envoyés ne baisse pas : ton seul abri concerne un jeu
      que tu vois).

## Un jeton d'un autre compte (0.68.0)
- [ ] Rien à faire au quotidien : ta ludothèque ne doit pas se vider toute seule après la mise à jour (ton compte
      est simplement retenu à la première synchronisation).
- [ ] Si un jour tu renouvelles ton jeton (même compte « sebastien ») : la ludothèque reste, rien n'est relu.
- [ ] (Facultatif) Sur un profil d'essai, colle le jeton d'un autre compte (par exemple un compte mineur) : la
      ludothèque se vide aussitôt, puis ne montre que ce que ce compte a le droit de voir.

## Le mode simulé à part (0.67.1)
- [ ] Réglages ▸ Firehouse ▸ coche le mode simulé, synchronise : une trentaine de jeux d'exemple.
- [ ] Décoche-le : ta vraie ludothèque revient tout de suite (même nombre de jeux qu'avant), sans attendre.

## Images hors ligne et ménage (0.67.0)
Chez toi le ménage ne retire rien (vérifié le 18/10 sur une copie de tes données : 66 jaquettes, toutes gardées).
- [ ] Synchronise, attends une minute, puis coupe Internet (débranche le câble ou coupe le Wi-Fi) et ouvre Taodbox :
      les fonds et les logos de tes jeux installés s'affichent toujours.
- [ ] Toujours sans Internet, la ludothèque : les jaquettes déjà vues s'affichent.
- [ ] Rebranche Internet : tout refonctionne comme avant.

## Fonds et logos dans Taodbox (0.66.0)
- [ ] Taodbox : arrête-toi sur un jeu (par exemple Contra III ou un jeu SNES) : son fond apparaît derrière, flouté et
      assombri, et son logo en haut. Le texte reste lisible.
- [ ] Fais défiler vite avec la croix : rien ne clignote ; le fond change quand tu t'arrêtes.
- [ ] Un jeu sans logo (un jeu importé du disque, par exemple) : son titre en haut à la place.
- [ ] Change de console en haut : l'ancien fond disparaît.
- [ ] Passe d'un jeu à l'autre : jamais d'éclair (l'image reste toujours assombrie sous le texte).
- [ ] Une carte Steam ou GOG : le fond habituel du skin.
- [ ] Réglages ▸ Apparence ▸ Animations « Réduites » : le fond et le logo apparaissent d'un coup, sans fondu.
- [ ] Réglages ▸ Ludothèque ▸ décoche « Fonds et logos des jeux dans Taodbox » : Taodbox redevient comme avant.
- [ ] En streaming sur la télé : le flou du fond te plaît-il ? Dis-le-moi.

## Les fiches réunies (0.65.0)
Aucun de tes 9 jeux installés n'a de fiche réunie (vérifié le 18/10) : rien ne doit changer chez toi.
- [ ] Synchronise la ludothèque : aucun message « rattaché », tes jeux installés sont tous là et se lancent.
- [ ] Le temps de jeu de tes jeux est le même qu'avant la mise à jour.
- [ ] Si un jour un message « 🔗 jeu(x) de ton PC rattaché(s) » apparaît : le jeu est toujours là, il se lance, son
      temps de jeu est gardé. Dis-le-moi.

## La galerie d'images (0.64.0)
- [ ] Fiche de 3x3 Eyes (ou un autre jeu SNES) ▸ 🖼 Images du jeu : des vignettes de même taille (boîte, dos,
      tranche, cartouche, images du jeu…), libellées en français.
- [ ] Clic (ou A) sur une vignette : la visionneuse ; ◀ ▶ (ou ← →) changent d'image ; B / Échap : retour sur la
      vignette de la dernière image vue.
- [ ] Une fiche MS-DOS (pas d'images chez Firehouse) : pas de section Images.

## L'image des jeux (0.63.0)
- [ ] Après la mise à jour : la première synchronisation dure ~3 minutes (une fois), Frogtend reste utilisable.
- [ ] Ludothèque ▸ 🎨 : Boîte en relief, Cartouche, Écran titre, Image du jeu : la grille reste régulière ; un jeu
      sans cette image montre sa jaquette ; rien ne « saute » pendant le chargement.
- [ ] Écran titre / Image du jeu sur un jeu SNES : gros pixels nets (pas flous).
- [ ] Taodbox : les cartes suivent le même choix.

## Conseils suivis et DOSBox d'un clic (0.62.0)
- [ ] 📥 Importer ▸ Installer un jeu DOS, avec MS-DOS préparé par « Prêt à jouer » (RetroArch) : le bouton
      « 📀 Préparer DOSBox » ; un accord, puis l'installation du jeu se fait. Les jeux DOS se lancent toujours comme avant.
- [ ] Quand Firehouse changera un conseil (par exemple un autre cœur pour une console), au lancement d'un jeu de cette
      console : la question arrive une fois ; « Appliquer » installe ce qu'il faut ; le jeu démarre ensuite.

## Les options du jeu (0.61.0)
- [ ] Un jeu RetroArch ▸ View+RB1 ▸ ⚙ Options du jeu ▸ 📊 : le compteur s'affiche en haut à droite ; refais-le : il
      disparaît.
- [ ] ⏩ Avance rapide : le jeu va plus vite ; rouvre le menu : il le rappelle ; « Couper l'avance rapide » le remet.
- [ ] 📷 Photo de l'écran : une image arrive dans le dossier « screenshots » de RetroArch.
- [ ] 🔇 Son : coupé, puis remis.
- [ ] (0.61.1) Sur un PC qui n'a jamais lancé de jeu RetroArch par Frogtend (chez ta sœur, par exemple) : avant le
      premier jeu, Frogtend prévient de la question du pare-feu ; « Annuler » à la question de Windows, puis le menu en
      jeu (Options du jeu) marche toujours ? Le message ne revient plus ensuite.

## Les manettes PlayStation et Switch (0.60.0)
- [ ] Une manette PlayStation (USB, puis Bluetooth) pendant un jeu (RetroArch, RPCS3, DuckStation…) : Share/Create + R1
      tenus 1 s ouvrent le menu ? La croix et Croix/Rond le pilotent ? Le jeu garde la manette (et sa vibration)
      après « ▶ Reprendre » ? La barre lumineuse change-t-elle de couleur ?
- [ ] Une manette Switch Pro (ou Joy-Con) avec Eden : − + R ouvrent le menu ? Eden garde la manette ? Les voyants ?
- [ ] Une 8BitDo : en mode X (Xbox), et en mode D si tu l'utilises (en mode D, elle n'ouvre PAS le menu : voulu, pour
      ne jamais la retirer à l'émulateur).
- [ ] Un jeu PC réglé « manette → clavier » avec une manette PlayStation.
- [ ] Après la partie, dans le journal de Frogtend : les lignes « manette : … lue par SDL / laissée à XInput ».

## Les consoles récentes en pause au menu (0.59.0)
- [ ] Un jeu Switch (Eden) ou 3DS (Azahar) ▸ View+RB1 : le jeu se met en pause ? « ▶ Reprendre » le relance ?
- [ ] Un jeu Wii U (Cemu), Xbox 360 (Xenia), Xbox (xemu) ou PS Vita (Vita3K), en plein écran ▸ View+RB1 : le menu
      s'affiche par-dessus ? Le jeu est figé (image arrêtée, la manette ne fait plus rien dans le jeu) ? Après
      « ▶ Reprendre » : le jeu repart, le son revient (un petit grésillement possible) ?
- [ ] Menu ouvert plus de 5 secondes sur un émulateur figé : Windows affiche-t-il « Ne répond pas » ?

## MAME en pause au menu (0.58.0)
- [ ] Un jeu d'arcade de Firehouse (Street Fighter III…) ▸ ▶ Jouer, en PLEIN ÉCRAN (le réglage normal de MAME) ▸
      View+RB1 : le menu s'affiche-t-il par-dessus ? Le jeu est-il en pause (le menu dit « ⏸ Le jeu est en pause ») ?
- [ ] ▶ Reprendre : le jeu repart, l'image revient en plein écran ?
- [ ] Mets le jeu en pause toi-même (P), ouvre puis ferme le menu : le jeu doit rester en pause.

## La musique et les vidéos du jeu (0.57.0)
- [ ] Fiche de Zelda : Ocarina of Time ▸ 🎵 Musique (2 min 33) : elle se télécharge puis joue toute seule ? (Sinon le
      lecteur dit « Appuie sur ▶ Lecture » : dis-le-moi.) La jaquette s'affiche au milieu.
- [ ] 🎬 Vidéo (37 s) : elle joue ; ◀ ▶ (ou ← →) avancent et reculent de 10 s, même vers la fin de la vidéo.
- [ ] À la manette SEULE, dans le menu en jeu (View+RB1 ▸ 📖 Manuel et documents ▸ 🎵) : A lance-t-il la musique ?
- [ ] Ferme le jeu pendant que la musique joue dans le menu : la musique doit s'arrêter.
- [ ] (0.57.1) Menu en jeu d'un jeu NON en pause : seul le livret est proposé ; jeu en pause (RetroArch, ou jeu PC
      figé) : musique et vidéo sont là.

## Le livret du jeu (0.56.0)
- [ ] Ouvre la fiche de Zelda : Ocarina of Time ▸ 📚 Documents du jeu ▸ « 📖 Livret (scan) · 23 pages · 8,2 Mo » :
      il se télécharge (quelques secondes), puis la première page s'affiche.
- [ ] À la manette (Taodbox ou menu en jeu) : ◀ ▶ changent de page, A agrandit (◀ ▶ défilent alors sur le côté),
      ▲ ▼ défilent, B referme. Au clavier sur la fiche : flèches, Page préc./suiv., Échap.
- [ ] En jeu : View+RB1 ▸ 📖 Manuel et documents ▸ le livret : lisible dans la petite fenêtre ? (sinon A pour agrandir)
- [ ] Rouvre le même livret : plus de taille sur le bouton, il s'ouvre aussitôt (déjà sur le PC).

## L'arcade MAME (0.55.0)
- [ ] Catalogue ▸ Arcade ▸ un jeu (par exemple Street Fighter III) ▸ télécharger, installer ; ▶ Jouer : l'accord unique
      propose MAME (environ 84 Mo) ; après, le jeu démarre dans MAME.
- [ ] Un jeu marqué incomplet : l'avertissement apparaît avant l'installation.
- [ ] Le menu Frogtend (View+RB1) par-dessus MAME en plein écran : il s'affiche ? (MAME ne se met PAS en pause.)
- [ ] Un jeu MAME importé du disque (MAME Arcade Full Set) se lance toujours.

## Jouer à la manette aux jeux clavier (0.54.0)
- [ ] Mega Man Rock Force : ⚙ Gérer le jeu ▸ 🕹 Jouer à la manette ▸ « Flèches + Z X C ». ▶ Jouer : la croix déplace,
      A saute, X tire, B glisse, Start met en pause, LB/RB changent d'arme.
- [ ] Pendant la partie, View + RB 1 s : le menu s'ouvre, Mega Man ne continue PAS à marcher tout seul ; « Reprendre » :
      la manette repilote le jeu.
- [ ] Alt+Tab vers une autre fenêtre en tenant la croix : rien ne s'écrit dans l'autre fenêtre.
- [ ] Note : si le jeu voit aussi ta manette lui-même, choisis « Non » (sinon il reçoit tout en double).

## Le plein écran au lancement (0.53.0)
- [ ] Mega Man Rock Force : ⚙ Gérer le jeu ▸ 🖥 Plein écran au lancement ▸ « Frogtend appuie sur F4 pour toi ». ▶ Jouer :
      quelques secondes après l'ouverture, le jeu passe en plein écran. Relance-le : toujours en plein écran.
- [ ] Un autre jeu Windows : « Agrandir sa fenêtre à tout l'écran » ; dis-moi si l'image suit ou reste petite.
- [ ] Pendant ces quelques secondes, ouvre le menu (View + RB) : le menu reste devant.

## Le micrologiciel PS3 de Firehouse (0.52.0)
- [ ] RPCS3 FERMÉ : ⚙ Options ▸ 🕹 Émulateurs ▸ 💿 Micrologiciel PS3 → « Installé : version 4.91 », proposition de la
      4.93 (≈ 197 Mo) → ⬇ Installer : l'avancement s'affiche, puis « ✅ Micrologiciel PS3 4.93 installé ». Recliquer
      sur 💿 : « déjà à jour ». Un jeu PS3 se lance (la première partie de chaque jeu prépare RPCS3 un moment).
- [ ] RPCS3 OUVERT (un jeu PS3 en cours) : 💿 → message « RPCS3 est ouvert : ferme-le ».

## Les fichiers système (0.51.0)
- [ ] Préparer une console qui en a besoin (PS2 avec PCSX2, ou PlayStation avec RetroArch) : l'accord annonce les
      fichiers système et leur poids ; après, « 📀 Fichier système posé » ; un jeu démarre sans demander de BIOS.

## Les cœurs RetroArch de Firehouse (0.50.0)
- [ ] En préparant une console jouée par RetroArch (Super Nintendo…), le cœur s'installe sans erreur ; le jeu se lance.

## Le conseil de la maison (0.49.0)
- [ ] Une console que tu n'as PAS encore réglée (par exemple Super Nintendo, avec un jeu importé) : ▶ Jouer → l'accord
      unique propose RetroArch (le conseil de Firehouse) ; après « Tout préparer », le jeu se lance en plein écran.
- [ ] Tes consoles déjà réglées (PS3) : rien n'a changé.

## Le fond du menu en jeu (0.48.0)
- [ ] Un jeu venu de Firehouse (pas un jeu importé) : ouvre le menu en jeu. Derrière la carte du menu, l'image du jeu,
      floutée et assombrie ; la carte est la même qu'avant, au centre. ⚠️ Tes jeux actuels sont des jeux importés (PS3,
      Mega Man) ou Dune, que Firehouse n'illustre plus : ils gardent le fond du skin — c'est normal.
- [ ] En Taodbox : le menu laisse un bord libre autour de lui (environ 5 % de l'écran).

## Figer un jeu PC pendant le menu (0.47.0)
- [ ] D'abord l'importer (il n'est pas encore dans Frogtend) : 📥 Importer ▸ 🪟 Jeux Windows ▸ « Choisir le programme
      (.exe) » ▸ `E:\Games\Windows\Mega Man Rock Force\Mega Man Rock Force.exe` ▸ Ajouter.
- [ ] Puis ce jeu : ⚙ Gérer le jeu ▸ ❄ Figer le jeu pendant le menu
      de Frogtend ▸ lis la fenêtre, puis « Figer pendant le menu ». Lance le jeu, ouvre le menu (View + RB 1 s) :
      l'image s'arrête, le menu dit « ⏸ Le jeu est en pause », et la manette ne bouge plus rien dans le jeu.
      « Reprendre » : le jeu repart là où il était. Dis-moi si le son grésille ou boucle pendant le menu.
- [ ] Même jeu, menu ouvert, puis ⏹ Quitter le jeu : il se ferme normalement.
- [ ] Sans l'option (d'office) : le menu s'ouvre par-dessus le jeu, qui continue derrière.

## Le menu met en pause (0.46.3)
- [ ] Dans Asura's Wrath, ouvre le menu (View + RB 1 s) : la croix et A ne font plus rien DANS le jeu (seulement
      dans le menu) ; l'image et le son s'arrêtent **au bout d'environ une seconde** (délai de RPCS3 lui-même).
      « Reprendre » : le jeu repart là où il était.
- [ ] Menu ▸ ⏹ Quitter le jeu pendant cette pause : RPCS3 se ferme quand même.
- [ ] Pendant une partie normale (menu fermé), la manette pilote bien le jeu (RPCS3 ignore maintenant la manette quand
      il n'est pas au premier plan : si le jeu ne répond plus, le dire).
- [ ] Plus tard, avec DuckStation / PCSX2 / RetroArch installés : Select + Start et L3 + R3 n'ouvrent plus leur menu,
      View + RB ouvre celui de Frogtend. ⚠️ Dans RetroArch, le bouton Xbox (Guide) ouvre encore SON menu (voir
      SUIVI) : regarder si Windows (Game Bar) le capte avant.

## RPCS3 et le menu (0.46.2)
- [ ] Lance Asura's Wrath, ouvre le menu (View + RB 1 s) : un seul bouton est coloré, celui qui est choisi ; la croix
      déplace la couleur.
- [ ] ⏹ Quitter le jeu ▸ Quitter, **deux fois de suite** (relance entre les deux) : RPCS3 se ferme, aucune boîte
      d'erreur, ▶ Jouer relance sans « une instance est en cours ».

## « Quitter le jeu » (0.46.1)
- [ ] Dans Asura's Wrath : menu ▸ **⏹ Quitter le jeu** ▸ Quitter. **Attendu :** au plus ~10 secondes après, Frogtend
      n'affiche plus « partie en cours » et ▶ Jouer relance le jeu sans message « une instance est en cours ».

## Le menu en jeu à la manette (0.46.0)
- [ ] Dans une partie (Asura's Wrath, par exemple), tiens **Select + R1** (View + RB) **1 seconde** : le menu s'ouvre
      par-dessus le jeu, et le jeu se met en pause.
- [ ] À la manette : la croix (ou le stick) change la sélection, **A** valide, **B** reprend le jeu.
- [ ] Un appui bref sur Select + R1, ou Select seul, ou Select + Start : le menu ne s'ouvre PAS.
- [ ] ⚙ Options ▸ Émulateurs ▸ **Combinaison de la manette** : choisis L3 + R3, relance une partie : c'est elle qui
      ouvre le menu.
- [ ] Dans « ⏹ Quitter le jeu ? », c'est **Annuler** qui est sélectionné d'abord ; B referme la question, le jeu continue.
- [ ] 📖 Manuel et documents, puis B : on revient au menu, et un bouton est sélectionné (A agit tout de suite).
- [ ] Si le menu s'ouvre mais que la manette pilote encore le jeu derrière, dis-le-moi (c'est noté dans le journal de
      Frogtend : « sans le premier plan »).

## Le menu en jeu à la manette, au clavier et à la souris (0.45.0) — ✅ clavier et souris (Seb 05/10) ; manette : 0.46.0
- [ ] Dans une partie, **Pause/Attn** ouvre le menu. À la **manette** : la croix (ou le stick) change la sélection, **A**
      valide, **B** reprend le jeu. Au **clavier** : flèches, Entrée, Échap. À la **souris** : le survol déplace la
      sélection, le clic valide. La sélection est toujours entourée.
- [ ] **📖 Manuel et documents** puis **B** : on revient au menu (pas au jeu). **⏹ Quitter le jeu** puis **B** dans la
      question : la question se ferme, le jeu continue.
- [ ] **En Taodbox** (manette, télé) : le menu s'ouvre en plein écran, en grand.

## La manette dans RPCS3 (0.44.4 — la 0.44.3 cassait tout : nom mal lu par RPCS3)
- [x] ✅ (Seb 05/10, 0.44.4) Manette Xbox **éteinte**, clique ▶ Jouer sur Asura's Wrath, PUIS allume la manette : en 2 secondes elle marche
      dans le jeu (✕ = A, ◯ = B, Start = Start), sans relancer.
- [ ] Une manette PS4 ou PS5 (si tu en as une, branchée en USB ou Bluetooth) : elle marche aussi.
- [ ] ⚙ Gérer le jeu ▸ 🎮 Commandes ▸ Clavier : à la partie suivante, le clavier marche (✕ = X, Start = Entrée).

## Prêt à jouer (0.44.0)
- [ ] **Une console sans émulateur** (par exemple la **Sega CD** : importe `E:\Games\Sega CD`) : après l'import,
      UNE fenêtre « 🎮 Préparer Sega CD pour jouer ? » dit l'émulateur, sa taille, le dossier, la manette. **Tout
      préparer** : il s'installe sans autre question ; un jeu se lance ensuite par ▶ Jouer.
- [ ] Dis **non** une fois : rien n'est installé ; ▶ Jouer sur un jeu de cette console repose la question.
- [ ] **RPCS3 et une manette Xbox** : branche-la AVANT de lancer Asura's Wrath : elle marche (✕ = A, ◯ = B). Débranche-la
      et relance : le clavier marche (✕ = X). *(Le cas « manette branchée » n'a pas pu être essayé ici : aucune
      manette n'était branchée.)*
- [ ] **💿 Micrologiciel** : sur la ligne de RPCS3, la fenêtre dit « Installé : version 4.91 ». Avec un PS3UPDAT.PUP
      plus récent (4.93), l'installation se fait en quelques secondes, sans aucune fenêtre de RPCS3, puis « ✅
      Micrologiciel PS3 4.93 installé ».

## Régler un émulateur pour n'importe quel système (0.43.4)
- [ ] **⚙ Options ▸ 🕹 Émulateurs ▸ Régler un autre système…** : en tête, **Sony Playstation 3 — 7 jeu(x)** ; plus
      bas, toutes les autres consoles (même sans jeux).

## Import sans rien taper (0.43.3)
- [x] **📥 Importer ▸ Fichiers ROM** : aucune fenêtre noire ne s'ouvre.
- [ ] **📂 Choisir le dossier** `E:\Games\Playstation 3`. **Attendu :** plateforme « Sony Playstation 3 » déjà
      choisie ; « Types de fichiers trouvés » : .zip (77) coché, .mkv (1) pas coché.
- [ ] **🔍 Chercher** : 7 jeux, et « 70 contenus additionnels » écartés. **➕ Ajouter 7 jeux** : la question
      « Où garder ces 7 jeux ? » arrive en moins d'une seconde ; **📌 Les laisser où ils sont** ; les 7 fiches
      apparaissent dans la ludothèque, rubrique Sony Playstation 3.
- [ ] Un autre dossier (ex. `E:\Games\Sega CD`) : la plateforme est devinée, .cue coché, .bin pas coché.

## Corrections de la 0.43.2
- [ ] Un jeton refusé (ou une autre erreur) affiche son vrai motif, plus jamais « motif inconnu ».
- [ ] Fenêtre étroite : pas de barre de défilement autour de la fenêtre ; les onglets du haut défilent à la molette ;
      Réduire / Agrandir / Fermer toujours visibles.

## Corrections de la 0.43.1 (à voir au passage, pas d'essai spécial)
- [ ] **⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements ▸ Oublier** (sur un profil d'essai) : ensuite, dans le dossier de
      RetroArch, `Profils\<profil>\frogtend.cfg` ne contient plus de ligne `cheevos_token`. Puis reconnecte-toi.
- [ ] Un jeu **MAME** zippé ne propose PAS « 🗜 Décompresser pour jouer ».
- [ ] La fenêtre de « 🗜 Décompresser pour jouer » affiche bien la **place libre** du disque.
- [ ] Switch : après « Rendre disponible », Eden voit les contenus (les dossiers sont maintenant écrits avec des « / »
      dans ses réglages). Le panneau les montre ✅ ensuite.

## L'aide (0.43.0)
- [ ] **❓ Aide** : le sommaire en haut mène aux rubriques (versions, succès, DLC, jeux offerts, en jeu, Taodbox,
      rangement). Dis-moi ce qui n'est pas clair pour quelqu'un qui découvre Frogtend.

## Machine
- [x] Disque D: plein (670 Mo libres le 02/10) : **Seb a fait de la place** (02/10). Le cache de construction de
      Frogtend est maintenant allégé (il avait atteint 61 Go).

## Tout de suite : installer la dernière version
- [ ] Frogtend propose la mise à jour au démarrage (ou ⚙ Options ▸ À propos ▸ Chercher une mise à jour).
      **Attendu :** la version la plus récente de [NOTES-DE-VERSION.md](NOTES-DE-VERSION.md).

## Triches, mods et émulateurs via Firehouse (0.17.1) — routes EN SERVICE (Firehouse 2.26.0)
- [ ] Fiche de **Dune** ▸ **🎯 Triches et mods**. **Attendu :** une note (pas encore de tables Cheat Engine), et
      **🌐 Page des mods et correctifs** (PCGamingWiki). Sur Dune installé, Frogtend propose d'abord une **copie du
      jeu** (taille annoncée) ; si tu refuses, un avertissement.
- [ ] Un jeu d'émulateur avec des codes (PS1, PS2, SNES…) : « 🎯 Ajouter » pose le fichier dans le dossier de ton
      profil. Si la correspondance n'est pas sûre, Frogtend le dit (charger le fichier soi-même dans l'émulateur).
- [ ] Switch ▸ ➕ Ajouter un émulateur : **Eden**, **Citron Neo** et **Ryujinx (Ryubing)** apparaissent.
      **Citron Neo** s'installe tout seul (vérifié par son empreinte). **Ryubing** : sa source ne répond pas, Frogtend
      propose d'ouvrir sa page officielle.

## Les succès (0.32.0)
- [ ] ⚙ Options ▸ Comptes ▸ **🏆 RetroAchievements** : ton nom et ta clé d'API Web (site ▸ Settings ▸ Keys).
      **Attendu :** « compte vérifié et enregistré » ; la clé n'apparaît plus jamais.
- [ ] Sélectionne un jeu NES importé (par exemple Super Mario Bros) : le panneau montre **🏆 RetroAchievements**,
      « ✅ Ta version est compatible » et tes succès. Sur un jeu dont ta version n'est pas reconnue : Frogtend dit
      laquelle l'est (ou qu'elle manque).
- [ ] Un jeu Steam : **🏆 Succès Steam x / y**.
- [ ] (0.33.0) ⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements ▸ **🎮 Connecter mes émulateurs** (ton mot de passe, une
      fois). **Attendu :** « Émulateurs : ✅ ». Lance un jeu NES par RetroArch : la notification RetroAchievements de
      RetroArch te salue par ton nom, et un succès débloqué apparaît sur le site.
- [ ] Un jeu PlayStation par DuckStation : il demande de te connecter la 1re fois ; connecte-toi. Ensuite, joue avec un
      autre profil (sans compte), puis reviens au tien : **tu es toujours connecté**, l'autre profil ne l'était pas.

## Wii U : ce que contient un .wua (0.42.0)
- [ ] Importe tes jeux Wii U (`E:\Games\Nintendo Wii U`, « wua ») et sélectionne **Adventure Time Explore the
      Dungeon** : **📦 Contenus additionnels** montre « Mise à jour v16 » ✅, « inclus dans le fichier .wua ». Un jeu avec
      DLC en montre aussi (12 de tes jeux en ont).

## Mises à jour et DLC Switch dans Eden (0.41.0)
- [ ] Il faut Eden réglé pour la Switch. **Ferme Eden** avant d'activer des contenus (il réécrit ses réglages en se
      fermant).
- [ ] Importe tes jeux Switch (`D:\LaunchBox\Games\Nintendo Switch`, « xci, nsp ») : les .nsp de mises à jour et DLC
      ne sont pas pris pour des jeux.
- [ ] Ajoute `D:\LaunchBox\Games\Nintendo Switch Maj & DLC` comme source de la Switch (⚙ Options ▸ Emplacements),
      puis sélectionne **Fire Emblem Three Houses** : **📦 Contenus additionnels : 7 disponible(s)** (6 DLC + la mise à
      jour). Coche, **Rendre disponible** : le dossier est ajouté à Eden. **Attendu dans Eden :** la colonne
      « Add-Ons » du jeu montre la mise à jour et les DLC ; le jeu démarre en v1.2.0.
- [ ] Un jeu au nom bizarre (« v-luigi3 », c'est Luigi's Mansion 3) : ses contenus ne se rattachent que si le jeu
      porte son identifiant [0100…] dans son nom (un .xci ne le dit pas) — dis-moi si c'est gênant.

## DLC et contenus additionnels PS3 (0.40.0)
- [ ] Il faut RPCS3 réglé pour la PS3 (⚙ Options ▸ Émulateurs).
- [ ] 📥 Importer ▸ Fichiers ROM sur `E:\Games\Playstation 3`, plateforme « Sony Playstation 3 », extension « zip ».
      **Attendu :** 7 jeux, et le message « 📦 70 contenu(s) additionnel(s) trouvé(s)… ce ne sont pas des jeux ».
- [ ] Sélectionne **God of War - Ascension** : le panneau montre **📦 Contenus additionnels : 13 disponible(s)**.
      Ouvre, coche-en 1 ou 2, **📦 Installer** : la confirmation annonce la taille ; dis oui. **Attendu :** « ✅ …
      installé(s) » ; ils passent en ✅. Dans RPCS3, le contenu est là (avatar/DLC visible dans le jeu).
- [ ] Change de profil, même jeu : les contenus avec **licence** ne sont pas ✅ pour lui ; s'il les installe, le paquet
      n'est pas réinstallé, seule SA licence est posée (rapide).
- [ ] Rien d'extrait ne reste : `<données de Frogtend>\travail\contenus` est vide ou absent après.

## Succès : PS3, Jaguar CD, PSP compressé (0.39.0)
- [ ] Un jeu PS3 de `E:\Games\Playstation 3` importé tel quel (.zip) : le panneau dit **« Ta version est zippée :
      décompresse-la »**. Décompresse-en un (l'.iso), importe l'.iso : **🏆 RetroAchievements** dit s'il est compatible.
      (Vérifié le 03/10, en lecture seule dans les zips : tes **7 jeux PS3 sont DÉCHIFFRÉS** — EBOOT.BIN lisible
      (« SCE ») là où un disque d'origine serait chiffré — donc lisibles par RPCS3 une fois décompressés.)
- [x] **« Animaniacs - The Great Edgar Hunt »** (jeu **PlayStation 2**, rangé par erreur dans `E:\Games\Playstation 3`) :
      **déplacé dans `E:\Games\Playstation 2`** (dossier créé) à ta demande le 03/10 ; empreinte SHA-256 identique
      avant/après ; aucune entrée LaunchBox ne pointait vers l'ancien emplacement.
- [ ] Les 70 autres zips sont des **DLC et avatars** (.pkg, avec leur licence .rap pour 50 d'entre eux) : ils
      s'installent dans RPCS3 (Fichier ▸ Installer des paquets/raps). Dis-moi si tu veux que Frogtend le fasse.
- [ ] Un PSP en .cso, ou une Jaguar CD en .cue (si tu en as) : le panneau ne montre jamais d'erreur.

## Succès : PS2, PSP, DS, PC Engine CD, PC-FX, Neo Geo CD (0.38.0)
- [ ] Tu n'as pas de jeux de ces consoles sur E: : je n'ai pu les vérifier qu'avec des images fabriquées. **Dès que tu
      en as un** (Firehouse, ou ailleurs : .iso/.chd pour PS2, .iso/.pbp pour PSP, .nds pour la DS, .cue/.chd pour
      PC Engine CD, PC-FX et Neo Geo CD), importe-le et regarde **🏆 RetroAchievements** dans son panneau.
      **Attendu :** « compatible », « pas reconnue, mais … l'est » ou « version manquante » — jamais une erreur.

## Succès : 3DO, PC Engine, GameCube et Wii (0.37.0)
- [ ] Importe (📥 Importer ▸ Fichiers ROM) et sélectionne un jeu de chaque : **3DO** (`E:\Games\3DO`, « chd »),
      **PC Engine** (`E:\Games\NEC PC Engine TurboGrafx 16`, plateforme « NEC TurboGrafx-16 », « 7z »),
      **GameCube** et **Wii** (« rvz »). **Attendu :** **🏆 RetroAchievements** dit si ta version est compatible.
- [ ] Un jeu Wii : la 1re fois, « ~30 s » s'affiche puis le résultat ; **ferme et rouvre Frogtend**, re-sélectionne le
      jeu : le résultat est immédiat (empreinte gardée).

## GOG, Prime Gaming et succès Galaxy (0.36.0)
- [ ] 🛒 Boutiques ▸ 🎁 ▸ **🟣 GOG ▸ 🔑 Se connecter**, puis **🎁 Récupérer**. **Attendu :** « pas de jeu offert en ce
      moment » ou « 1 jeu récupéré » (vérifie dans ta bibliothèque GOG). Dis-moi si GOG t'a inscrit à sa lettre
      d'information et si tu veux que Frogtend t'en désinscrive tout seul.
- [ ] **📦 Prime Gaming ▸ 🔑 Se connecter** (compte Amazon), puis **🎁 Récupérer** : les offres « sur Amazon » sont
      prises ; pour les autres (codes, comptes à relier), la page s'ouvre avec le nombre à finir.
- [ ] Un jeu GOG importé par Galaxy : le panneau montre **🏆 Succès x / y (GOG Galaxy)** (pas pour Epic : Galaxy ne les
      a pas).

## Succès des jeux sur CD (0.34.0)
- [ ] Importe tes jeux Sega CD (`E:\Games\Sega CD`, extension « cue », sous-dossiers cochés) ; sélectionne Sonic CD :
      **🏆 RetroAchievements** dit si ta version est compatible. (Les 56 empreintes se calculent déjà chez toi.)
- [ ] (0.35.0) Un jeu Dreamcast (.chd) : **🏆 RetroAchievements** dit si ta version est compatible (les 135 empreintes
      se calculent chez toi ; la 1re fois ~1 s, ensuite c'est immédiat).

## Une fiche par jeu, plusieurs versions (0.31.0)
- [ ] 📥 Importer ▸ Fichiers ROM sur `E:\Games\Nintendo Entertainement System` : **attendu ~828 fiches** au lieu de
      1 086 lignes (les versions d'un même jeu réunies).
- [ ] Une fiche avec plusieurs versions (par exemple « Batman ») : le panneau montre « Versions : 3 (EU, US/EN, US/EN) » ;
      ▶ Jouer lance l'européenne ; **▶ Jouer avec…** propose les autres ; ⚙ Gérer le jeu ▸ **📀 Version** la change.
- [ ] Un jeu sur plusieurs disques (PS1) : une seule version, pas une par disque.

## Pas de pieuvre (0.30.0)
- [ ] Au démarrage, les médias de Dune passent de `%APPDATA%` à `<dossier de Dune>\Frogtend\medias` (copie vérifiée).
      **Attendu :** la jaquette et la fiche de Dune s'affichent toujours, hors ligne aussi.
- [ ] ⚙ Options ▸ Emplacements ▸ **Les autres dossiers de Frogtend** : choisis le **dossier des abris** de parties.
      **Attendu :** « 1 abri(s) rangé(s) » (celui de Dune, 21 Ko) et plus rien dans `%APPDATA%\…\sauvegardes`.
- [ ] Choisis aussi le **dossier des outils** ; ⬇ Installer Cheat Engine doit y aller (plus dans les émulateurs).
- [ ] Un jeu installé ▸ 🎯 Triches et mods ▸ accepte la **copie avant mod** : elle va dans
      `<dossier du jeu>\Frogtend\copies\avant-mod-<date>\` (plus à côté du dossier du jeu).
- [ ] 📥 Importer ▸ Fichiers ROM, sur un petit dossier : **« Les laisser où ils sont »** → le dossier apparaît dans
      Emplacements, sous le système ; refais avec **« Les copier »** → copie dans l'emplacement du système, originaux
      intacts.
- [x] `%APPDATA%\com.frogtend.app` et `com.frogtend.appmedia` (ancien essai de mars 2026, 3,3 Go) : supprimés à ta
      demande le 02/10.

## Installer un jeu DOS (0.29.0)
- [ ] Il faut un DOSBox réglé pour MS-DOS (⚙ Options ▸ Émulateurs).
- [ ] 📥 Importer ▸ **Installer un jeu DOS** : choisis le dossier d'un CD (ou une image .iso/.cue, ou une disquette
      .img), un titre, l'endroit. **Attendu :** DOSBox s'ouvre sur D: (ou A:) ; tape INSTALL, installe sur C:, puis EXIT.
      Frogtend propose alors le programme du jeu ; ajoute-le et ▶ Jouer : le jeu démarre directement dans DOSBox.

## MAME Arcade Full Set (0.28.0)
- [ ] 📥 Importer ▸ **MAME Arcade Full Set** : dossier `E:\Games\MAME`, liste `D:\LaunchBox\Metadata\MAME.xml`,
      🔍 Trier. **Attendu :** ~4 526 jeux retenus, et le détail des écartés (mécaniques, hors arcade, non jouables…).
- [ ] (Plus tard) Le lancement des jeux MAME se réglera avec le MAME et les packs **fournis par Firehouse** (versions
      assorties, avec ou sans CHD) : rien à essayer de ce côté-là pour l'instant.

## Importer tes jeux du disque (0.27.0)
- [ ] 📥 Importer ▸ **Fichiers ROM** : dossier `E:\Games\Nintendo Entertainement System`, plateforme « Nintendo
      Entertainment System », extensions « nes ». **Attendu :** ~1 086 jeux listés (titres sans « (U) », « [!] »).
      Décoche-en quelques-uns, ajoute : ils apparaissent dans la ludothèque (filtre Boutique ▸ « Importés de mon
      disque »), et ▶ Jouer les lance par ton émulateur NES.
- [ ] Un système sur CD (`E:\Games\3DO`, extensions « chd, cue ») : un jeu par disque, pas un par piste.
- [ ] **Jeux MS-DOS** : un dossier avec un sous-dossier par jeu ; vérifie le programme proposé pour chacun.
- [ ] **Jeux Windows** : choisis un .exe ; le jeu se lance par ▶ Jouer.
- [ ] ⚙ Gérer le jeu ▸ **Retirer de la ludothèque** : le jeu disparaît de Frogtend, **ses fichiers restent** (vérifie
      dans l'explorateur).

## PlayStation Plus : les jeux du mois (0.26.0)
- [ ] 🛒 Boutiques ▸ 🎁 ▸ **🔑 Se connecter à PlayStation** : clique « Se connecter » en haut du Store, connecte-toi,
      ferme la fenêtre.
- [ ] **🎮 Ajouter les jeux du mois** (quelques minutes, sans fenêtre). **Attendu :** « N jeu(x) ajouté(s) » ou « déjà
      dans ta bibliothèque ». Vérifie sur ta PS5 / l'appli PlayStation que les jeux du mois y sont. Si la fenêtre du
      Store s'ouvre à la place, dis-moi ce qu'elle montre (c'est là qu'on règle le script ensemble).
- [ ] Coche « J'ai PS Plus » si tu veux que ça se fasse tout seul chaque semaine.

## Menu « Importer » (0.25.0)
- [ ] Barre du haut ▸ **📥 Importer ▾** : la même liste que LaunchBox (13 entrées), toutes utilisables depuis la 0.29.0.
- [ ] **Jeux Epic Games** (puis Amazon, EA, Ubisoft, Xbox) : l'explication GOG Galaxy, et le nombre de jeux lus pour
      CETTE boutique. **Attendu chez toi :** Epic 43, Xbox 6, Ubisoft 4, EA 4 ; Amazon 0 → le message « compte sans
      doute pas relié » (relie-le dans Galaxy ▸ Paramètres ▸ Intégrations si tu veux tes jeux Prime Gaming).
- [ ] **❓ Aide** (barre du haut) et **⚙ Options ▸ Comptes ▸ GOG Galaxy** : l'explication est claire pour la famille ?

## Jeux offerts Epic (0.24.0)
- [ ] 🛒 Boutiques ▸ **🎁 Jeux offerts** : la liste de la semaine (System Shock 2, BURIED STARS jusqu'au 8 octobre).
- [ ] **🔑 Se connecter à Epic** : connecte-toi dans la fenêtre (page officielle), puis ferme-la.
- [ ] **🎁 Obtenir** sur un jeu. **Attendu :** « 🎁 … est à toi ! » sans rien faire ; sinon la page Epic s'ouvre
      (captcha, connexion) et tu finis toi-même. Me dire ce qui s'est passé (c'est l'essai du « B »).
- [ ] Case « Les obtenir tout seul » : au prochain démarrage (après 24 h), Frogtend le fait discrètement.

## Tes boutiques dans la ludothèque (0.23.0)
- [ ] Après « Lire mes jeux GOG Galaxy » (et/ou l'import Steam), **Ma ludothèque ▸ Windows**. **Attendu :** tes jeux
      de boutiques, en jaquettes, avec les autres.
- [ ] Filtres en haut : **Boutique** (Epic Games par exemple) et **Installés / Pas installés**.
- [ ] Un jeu de boutique : le panneau de droite propose ▶ Jouer (installé) ou ⬇ Installer, par Steam ou GOG Galaxy ;
      un double-clic fait pareil.
- [ ] Le **Catalogue Firehouse** ne montre PAS ces jeux.

## GOG Galaxy (0.22.0) — Epic, Xbox, Ubisoft, EA compris
- [ ] 🛒 Boutiques ▸ **⬇ Lire mes jeux GOG Galaxy**. **Attendu :** environ 324 jeux en jaquettes ; le menu « Toutes
      les boutiques » filtre GOG, Epic Games, Xbox, Ubisoft Connect, EA ; Cyberpunk 2077 et Horizon Zero Dawn
      marqués ✅ installés.
- [ ] Un clic sur un jeu : **GOG Galaxy s'ouvre sur sa page** (jouer ou installer).
- [ ] Taodbox : une section « GOG Galaxy » avec tes jeux installés.

## Steam (0.20.0)
- [ ] **Régénère d'abord ta clé d'API Steam** (elle est apparue dans une capture) : steamcommunity.com/dev/apikey.
- [ ] ⚙ Options ▸ **Comptes ▸ Steam** ▸ ✏ Régler mon compte Steam : ton URL personnalisée (NimaiTakahashi), puis
      ta NOUVELLE clé. **Attendu :** « Compte Steam vérifié et enregistré » ; la clé n'apparaît plus jamais.
- [ ] Barre du haut ▸ **Boutiques** ▸ ⬇ Importer mes jeux Steam. **Attendu :** ta liste de jeux Steam (tous ?),
      les installés marqués ✅. **▶ Jouer** lance le jeu par Steam ; **⬇ Installer** ouvre l'installation Steam.
- [ ] (0.21.0) Les jeux s'affichent en **jaquettes** Steam ; dans **Taodbox**, une section « Steam » avec tes jeux
      installés, lancés par A.
- [ ] Un autre profil : Boutiques ▸ Importer **sans réglage** → Frogtend demande d'abord le compte et la clé.

## Cheat Engine (0.18.0 – 0.19.1) — ton zip est sur Firehouse (Cheat Engine 7.7, 41,8 Mo)
- [ ] Fiche d'un jeu PC ▸ 🎯 Triches et mods ▸ **⬇ Installer Cheat Engine**. **Attendu :** installé depuis Firehouse.
- [ ] **🧰 Lancer Cheat Engine**, change un réglage (thème, raccourci), ferme-le. **Attendu :** la clé
      `HKCU\Software\Cheat Engine` n'est plus dans le registre ; tes réglages sont dans
      `<dossier Cheat Engine>\Profils\<toi>\cheatengine.reg` ; la clé d'avant Frogtend est dans
      `<dossier Cheat Engine>\.frogtend-sauvegardes\registre-avant-frogtend.reg`.
- [ ] Relance-le : **tes réglages reviennent**. Un autre profil : les siens (vierges au début).
- [ ] **Jeu lancé** (Dune par exemple) ▸ Pause/Attn ▸ **🧰 Cheat Engine** (ou 🎯 Triches et mods ▸ **🧰 Brancher
      Cheat Engine sur le jeu**). **Attendu :** Cheat Engine s'ouvre DÉJÀ branché sur le jeu (son nom en haut), sans
      passer par « Ouvrir un processus ». Avec les extensions de Firehouse : la zone de mémoire de l'émulateur réglée seule.

## Taodbox, le mode canapé (0.16.0)
- [ ] Barre du haut ▸ **🛋 Taodbox**. **Attendu :** plein écran, tout en grand, tes jeux en grandes jaquettes.
- [ ] Une manette branchée : la **croix** (ou le stick) déplace le cadre de sélection, **A** lance le jeu, **B**
      revient. **Attendu :** jamais bloqué dans un coin ; les fenêtres de confirmation se pilotent aussi.
- [ ] **👥 Changer de joueur**, puis ton profil et ton PIN **avec la manette** (pavé à l'écran).
- [ ] Lancer un jeu puis le quitter. **Attendu :** Taodbox revient tout seul au premier plan.
- [ ] **Sunshine/Apollo** (quand tu voudras) : dans Sunshine ▸ Applications ▸ Ajouter : nom « Taodbox », commande
      `"%LOCALAPPDATA%\Frogtend\Frogtend.exe" --taodbox` (vérifie le chemin de Frogtend.exe sur ton PC).
      **Attendu :** depuis Moonlight, « Taodbox » ouvre directement le mode canapé ; ⏻ Quitter ferme la session.
- [ ] Me dire quelles manettes marchent dans Taodbox (Xbox, PS4/PS5, Switch Pro, 8BitDo).

## Assistant jeux (0.14.0)
- [ ] Fiche de Dune ▸ **💬 Demander à l'assistant** ▸ « Comment je lance ce jeu ? ».
      **Attendu :** « L'assistant réfléchit… », puis une réponse mise en forme (titres, listes), et un bouton
      **▶ Lancer — …** (ou « 📦 Installer puis jouer »). Il demande confirmation avant de lancer.
- [ ] Barre du haut ▸ **Assistant** : une question générale. **Attendu :** une réponse, sans jeu précis.
- [ ] Changer de profil puis revenir : les conversations ont été oubliées (rien ne reste d'une personne).

## Consoles récentes (0.13.0)
Aucun de ces émulateurs n'a été installé ni lancé par l'agent. Pour chacun (si tu as un jeu de la console) :
- [ ] Lancer un jeu : Frogtend propose l'émulateur recommandé, annonce la taille, l'installe, le lance en plein
      écran. **Attendu :** le jeu démarre ; rien de nouveau dans Documents ni AppData (Options ▸ Émulateurs le dit).
- [ ] **Xbox 360 (Xenia)** : rien d'autre à fournir. Parties dans `Xenia Canary\Profils\<toi>\content`.
- [ ] **Xbox (xemu)** : au 1er lancement, xemu demande ses fichiers (MCPX, BIOS, disque dur, EEPROM) : les régler
      dans xemu. *Point à vérifier :* les réglages vont dans `xemu\Profils\<toi>\xemu.toml` ; un 2e profil devra
      peut-être les refaire (dis-moi).
- [ ] **PS3 (RPCS3)** : ⚙ Options ▸ Émulateurs ▸ 💿 Micrologiciel PS3… avec le PS3UPDAT.PUP du site de Sony.
      **Attendu :** RPCS3 l'installe. Puis un jeu : chaque profil a son compte RPCS3 (00000002, 00000003…).
- [ ] **Wii U (Cemu)** : clés de ta Wii U à mettre dans Cemu (keys.txt). Parties communes aux profils pour l'instant.
- [ ] **3DS (Azahar)** : un jeu .3ds/.cci ; écran tactile à la souris. Parties dans `Azahar\Profils\<toi>`.
- [ ] **PS Vita (Vita3K)** : micrologiciel de Sony à installer dans Vita3K ; un .vpk s'installe puis se lance.
- [ ] **Switch (Eden, 0.15.0)** : clés (prod.keys) et micrologiciel de TA Switch à mettre dans Eden (son menu).
      Puis, dans Eden, **créer un utilisateur au nom exact de ton profil Frogtend** (« Sebastien ») : Frogtend lance
      Eden avec cet utilisateur, donc tes parties à toi. *Point à vérifier :* le programme s'appelle bien `eden.exe`.
- [ ] La manette marche-t-elle d'emblée dans chacun ? (sinon : lesquels)

## Demander un jeu (0.12.0)
- [ ] Barre du haut ▸ **Demander un jeu** ▸ chercher « zelda ocarina ».
      **Attendu :** une liste (titre, console, année, studio) ; Ocarina of Time N64 marqué « ⏳ Déjà demandé ».
- [ ] Demander un jeu qui n'y est pas encore (confirmer). **Attendu :** « 📨 Demande envoyée », et la demande
      apparaît dans Firehouse (à vérifier côté cockpit).

## Menu en jeu (0.11.0)
- [ ] Installer Dune si besoin, le lancer, appuyer sur **Pause/Attn**.
      **Attendu :** le menu Frogtend apparaît PAR-DESSUS le jeu ; le jeu est figé.
      *Si le jeu continue :* Dune lance peut-être sa propre copie de DOSBox (pas réglée par Frogtend) : me le dire.
- [ ] ▶ Reprendre (ou Échap). **Attendu :** le menu disparaît, le jeu repart.
- [ ] 📖 Manuel et documents : ouvrir un texte. **Attendu :** lisible dans le menu ; Échap revient.
- [ ] ⏹ Quitter le jeu (confirmer). **Attendu :** le jeu se ferme proprement, Frogtend compte le temps de jeu.
- [ ] Hors partie, la touche Pause/Attn ne fait rien de spécial (elle reste aux autres programmes).
- [ ] ⚙ Options ▸ Émulateurs ▸ « Touche du menu en jeu » : essayer Arrêt défil à la partie suivante.

## Sonde manette (lot 4 ter)
- [ ] Lancer `D:\Frogtend\outils\sonde-manette\target\release\sonde-manette.exe`, appuyer sur chaque manette
      (Xbox, PS4, PS5, Switch Pro, 8BitDo…), puis lancer un jeu (au premier plan) et appuyer encore ; laisser finir
      les 3 minutes. **Attendu :** le bilan de `sonde-manette.txt` (à côté du programme). Me le donner.

## Plusieurs émulateurs par console (0.10.0)
- [ ] ⚙ Options ▸ Émulateurs : chaque console montre sa liste, ⭐ par défaut, ➕ Ajouter, ✕ Retirer.
- [ ] Un jeu : ⚙ Gérer le jeu ▸ 🕹 Émulateur ▸ en choisir un autre que celui de la console.
- [ ] Avec deux émulateurs sur une console : le bouton **▶ Jouer avec…** apparaît à côté de ▶ Jouer.

## Manettes (0.8.0 – 0.9.0)
- [ ] Un jeu PS1/PS2/GameCube/Wii (si tu en as) : la manette marche sans rien régler.
- [ ] ⚙ Options ▸ Émulateurs ▸ 🎮 Manette par défaut (sur un émulateur installé) : message de réussite.
- [ ] Wii : tes profils Wiimote. Dans Dolphin, régler la Wiimote, « Enregistrer » le profil, puis ⚙ Options ▸
      Émulateurs ▸ 📌 Réglages de référence ▸ le reprendre (garde le nom « Wiimote + Nunchuk » pour remplacer le
      mien). Me dire lesquels intégrer à Frogtend pour tous les PC.
- [ ] ⚙ Gérer le jeu ▸ 🎮 Commandes : Automatique / Clavier et souris / une référence.

## Émulateurs (0.6.0 – 0.7.0), jamais essayés en vrai
- [ ] Lancer un jeu d'une console sans émulateur : Frogtend propose le recommandé, annonce la taille, l'installe
      dans le dossier « Émulateurs », puis lance le jeu.
- [ ] ⚙ Options ▸ Émulateurs ▸ 🔎 Chercher des mises à jour.
- [ ] Deux profils, le même jeu d'émulateur : chacun retrouve SES parties.

## Sauvegarde (0.9.1)
- [x] Première vraie sauvegarde : faite et vérifiée le 30/09 (DUNE37S0.SAV chez Firehouse, identique).
