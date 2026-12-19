<script lang="ts">
  // ❓ Aide : les réponses aux questions qu'on se pose en s'en servant, pour toute personne qui utilise Frogtend
  // (pas seulement Seb). Les libellés cités sont ceux de l'interface : les garder à jour avec elle.
  import { explicationGalaxy, SOURCES } from '$lib/import/sources';

  const SOMMAIRE = [
    ['importer', '📥 Importer'],
    ['galaxy', '🟣 GOG Galaxy'],
    ['versions', '📀 Versions'],
    ['succes', '🏆 Succès'],
    ['contenus', '📦 Mises à jour et DLC'],
    ['mods-switch', '🧩 Mods Switch'],
    ['offerts', '🎁 Jeux offerts'],
    ['jouer', '🕹 En jeu'],
    ['taodbox', '🛋 Taodbox'],
    ['rangement', '📁 Rangement'],
  ];
</script>

<div class="aide">
  <h1>❓ Aide</h1>

  <nav class="sommaire" aria-label="Sommaire">
    {#each SOMMAIRE as [ancre, libelle] (ancre)}<a href="#{ancre}">{libelle}</a>{/each}
  </nav>

  <section class="cx-block" id="importer">
    <h2>📥 Importer des jeux</h2>
    <p>Le menu « 📥 Importer » reprend la liste de LaunchBox. Chaque boutique a sa voie :</p>
    <ul>
      {#each SOURCES as s (s.id)}
        <li><a href="/importer?source={s.id}">{s.icone} {s.libelle}</a> — {s.resume}{s.voie === 'bientot' ? ' (prochain lot)' : ''}</li>
      {/each}
    </ul>
    <p>Les jeux INSTALLÉS de tes boutiques (Steam, Epic, GOG, Ubisoft Connect, Amazon Games, Xbox, Battle.net) entrent seuls dans ta ludothèque, à chaque ouverture de ton profil, sans compte ni clé (<a href="/reglages?rubrique=jeux-installes">⚙ Options ▸ Comptes ▸ Mes jeux installés</a>).</p>
    <p>Les jeux importés des boutiques rejoignent ta ludothèque, rubrique Windows ; les filtres « Boutique » et « Installés » les retrouvent. Ils restent dans ton Frogtend et ne remontent jamais dans Firehouse.</p>
  </section>

  <section class="cx-block" id="galaxy">
    <h2>🟣 GOG Galaxy : toutes tes boutiques d’un coup</h2>
    {#each explicationGalaxy() as p (p)}<p>{p}</p>{/each}
    <p>
      Pourquoi Galaxy, en plus ? Tes jeux installés entrent déjà seuls ; Galaxy sert de secours pour voir AUSSI les
      jeux que tu possèdes sans les avoir installés (Epic, Amazon, EA, Ubisoft, Xbox n’offrent pas d’API ouverte pour
      lire ta liste). Ton mot de passe ne passe jamais par Frogtend. Steam, lui, a une API : ta clé Steam fait pareil.
    </p>
    <p>Réglages : <a href="/reglages?rubrique=galaxy">⚙ Options ▸ Comptes ▸ GOG Galaxy</a>.</p>
  </section>

  <section class="cx-block" id="versions">
    <h2>📀 Plusieurs versions d’un même jeu</h2>
    <p>
      Une seule fiche par jeu et par console, même si tu as plusieurs ROM (France, Europe, USA…). Frogtend les range
      dans cet ordre : <strong>FR, puis EU, puis US/EN, puis les autres</strong>.
    </p>
    <ul>
      <li>Au moment de jouer, il te demande laquelle, pour cette partie seulement.</li>
      <li>Celle d’habitude (⭐) se choisit dans <strong>⚙ Gérer le jeu ▸ 📀 Version</strong>.</li>
      <li>Les jeux sur plusieurs disques restent ensemble : le disque 2 n’est pas une autre version.</li>
    </ul>
  </section>

  <section class="cx-block" id="succes">
    <h2>🏆 Les succès</h2>
    <ul>
      <li><strong>Steam</strong> : les succès de tes jeux Steam, avec ton compte (<a href="/reglages?rubrique=steam">⚙ Options ▸ Comptes ▸ Steam</a>).</li>
      <li><strong>GOG Galaxy</strong> : les succès que Galaxy connaît (GOG et les boutiques reliées).</li>
      <li>
        <strong>RetroAchievements</strong> pour les jeux émulés : Frogtend calcule l’empreinte de TA version du jeu et
        dit si elle est reconnue. Si elle ne l’est pas, il le dit aussi, pour que tu demandes une version compatible.
        Règle ton compte dans <a href="/reglages?rubrique=retroachievements">⚙ Options ▸ Comptes ▸ 🏆 RetroAchievements</a>,
        puis <strong>🎮 Connecter mes émulateurs</strong> : RetroArch, PCSX2 et DuckStation gagnent alors les succès
        pendant que tu joues.
      </li>
      <li>La première fois, un gros jeu (Wii, GameCube) peut prendre ~30 secondes à vérifier ; ensuite c’est immédiat.</li>
    </ul>
  </section>

  <section class="cx-block" id="contenus">
    <h2>📦 Mises à jour et DLC</h2>
    <p>
      Dans le panneau d’un jeu installé, <strong>📦 Contenus additionnels</strong> montre ce que Frogtend a trouvé sur ton
      disque pour ce jeu. Pour la <strong>Switch</strong>, tout se fait seul à chaque partie ; pour la
      <strong>PS3</strong>, rien ne s’installe sans ton oui : tu coches, tu confirmes.
    </p>
    <ul>
      <li><strong>PS3 (RPCS3)</strong> : les .pkg et leurs licences (.rap) s’installent par RPCS3, dans le compte de ton profil.</li>
      <li>
        <strong>Switch (Eden et Ryubing)</strong>, quand l’émulateur a été installé par Frogtend : <strong>tout se fait
        seul</strong>. À chaque partie, Frogtend trouve la mise à jour la plus récente et les DLC du jeu (dans son dossier
        ou dans les emplacements de la Switch) et les donne à l’émulateur, sans rien copier.
      </li>
      <li>
        Switch : <strong>c’est Frogtend qui décide</strong>. Dans le panneau 📦 du jeu, chaque contenu a son interrupteur
        (<strong>✅ Utilisé</strong> / <strong>⬜ Pas utilisé</strong>), allumé d’office. Ces choix valent pour ce jeu, avec
        Eden comme avec Ryubing, pour toute la maison. À chaque partie, Frogtend les remet en place : un changement fait
        dans l’émulateur ne compte pas. Eden ne sait couper que tous les DLC ensemble : avec lui, ils restent tous actifs
        tant qu’un seul est allumé. Éteindre un contenu demande ta confirmation, et tes parties de ce jeu sont mises à
        l’abri avant la partie suivante. Les choix attendent pendant une partie ou un émulateur ouvert seul.
      </li>
      <li><strong>Wii U (Cemu)</strong> : un .wua contient déjà ses mises à jour et DLC ; Frogtend les montre, il n’y a rien à faire.</li>
      <li>
        Switch : s’il y a beaucoup de fichiers, la lecture se termine au fil des parties.
      </li>
      <li>À l’import, une mise à jour ou un DLC n’est jamais pris pour un jeu.</li>
      <li>
        <strong>📤 Partager avec la famille</strong> (Switch) : quand tu ouvres le panneau 📦 d’un jeu, Frogtend regarde ce
        que Firehouse a déjà. Si ton PC a une mise à jour ou un DLC que Firehouse n’a pas, le panneau le dit (« Firehouse
        n’a pas… ») avec le poids et la durée. Avec <strong>Les envoyer…</strong>, ils partent en arrière-plan, un à la
        fois, en pause pendant tes parties, avec la moitié de ta connexion d’office. Firehouse les vérifie, puis les
        donne à toute la famille. Seuls des mises à jour et des DLC partent : jamais le jeu lui-même, tes clés, le
        logiciel de la console ni tes parties. <strong>✋ Arrêter l’envoi</strong> l’arrête à tout moment. Tu peux
        choisir « envoyer tout seul » et régler le débit dans ⚙ Options ▸ 💾 Sauvegarde.
      </li>
      <li>
        Certaines mises à jour ou DLC sont dans une forme <strong>compressée</strong> : la fiche les montre, ils peuvent
        être envoyés à Firehouse, mais ni Eden ni Ryubing ne savent encore jouer avec. Garde la version normale pour jouer.
      </li>
    </ul>
  </section>

  <section class="cx-block" id="mods-switch">
    <h2>🧩 Mods Switch</h2>
    <p>
      Pour certains jeux Switch, Firehouse propose des <strong>mods</strong> (image plus fine, interface plus propre…),
      choisis et validés par un admin de Firehouse. Ils se trouvent dans la page <strong>🎯 Triches et mods</strong> du jeu
      (bouton du panneau du jeu, ou ⚙ Gérer le jeu), onglet <strong>🧩 Mods</strong>.
    </p>
    <ul>
      <li><strong>⬇ Télécharger</strong> : Frogtend dit d’abord le poids et le temps ; rien ne part sans ton accord.</li>
      <li>
        Ensuite, un <strong>interrupteur</strong> par mod : allumé ou éteint, pour ce jeu, avec Eden comme avec Ryubing,
        pour toute la maison. Frogtend le met en place à chaque partie ; une case cochée dans l’émulateur ne compte pas.
      </li>
      <li>Deux mods qui ne vont pas ensemble : en allumer un éteint l’autre, après ta confirmation.</li>
      <li>À chaque changement de mod, tes parties de ce jeu sont mises à l’abri avant la partie suivante.</li>
      <li>
        <strong>⛔ Ne va pas avec ta version</strong> : ce mod est fait pour une autre version du jeu ; il reste visible,
        avec la raison, mais il n’est jamais mis en place.
      </li>
      <li>
        Une nouvelle version d’un mod est proposée (<strong>⬇ Mettre à jour</strong>) ; tu peux choisir « à l’avenir,
        mettre à jour tout seul », désactivable dans ⚙ Options ▸ 💾 Sauvegarde (au canapé : en haut de « Réglages du
        jeu »).
      </li>
      <li>Pendant qu’un mod arrive, le jeu attend : il se lance dès que ses mods sont installés.</li>
      <li>
        Au canapé (Taodbox) : sur un jeu Switch, appuie sur <strong>Y</strong> puis choisis <strong>🎯 Triches et
        mods</strong> (LB / RB pour passer de 🧩 Mods à 🎯 Triches) ou <strong>⚙ Réglages du jeu (mises à jour, DLC)</strong> ; tout se règle à la
        manette (A pour allumer ou éteindre, B pour revenir).
      </li>
    </ul>
  </section>

  <section class="cx-block" id="offerts">
    <h2>🎁 Les jeux offerts</h2>
    <p>
      Page <a href="/boutiques">Boutiques</a> : Epic (chaque semaine), GOG et PlayStation Plus (les jeux du mois).
      Connecte-toi une fois à chaque boutique (🔑) ; Frogtend ne voit jamais ton mot de passe. Coche « tout seul » pour
      qu’il les récupère à l’ouverture de ton profil. Il ne peut rien acheter : il clique seulement sur « Obtenir » ou
      « Ajouter à la bibliothèque ».
    </p>
    <p>
      Amazon Prime (Luna) : « 🎁 Voir les offres » montre les jeux offerts aux membres Prime (à récupérer, à jouer en
      nuage, déjà récupérés), au bureau comme dans Taodbox. Pour l’instant, Frogtend les affiche seulement ; la connexion
      à Amazon se fait une fois, au bureau.
    </p>
  </section>

  <section class="cx-block" id="jouer">
    <h2>🕹 Pendant une partie</h2>
    <ul>
      <li>
        D’origine, la touche <strong>Pause/Attn</strong>, le bouton Xbox ou Vue + RB tenus 1 s ouvrent le menu de Frogtend
        par-dessus le jeu : reprendre, sauvegarde rapide, manuel, quitter… Sans ouvrir le menu, pour les jeux qui le
        permettent : Vue + LT ou <strong>Ctrl + Maj + F5</strong> sauvent, Vue + RT ou <strong>Ctrl + Maj + F9</strong>
        rechargent. Tout se règle dans
        <a href="/reglages?rubrique=raccourcis">⚙ Options ▸ ⚡ Raccourcis en jeu</a>.
      </li>
      <li><strong>⚙ Gérer le jeu</strong> : changer d’émulateur pour ce jeu seulement, les commandes, ce qui lance le jeu.</li>
      <li>
        <strong>▶ Ouvrir l’émulateur seul</strong> (fiche du jeu, sur l’écran du PC) : l’émulateur s’ouvre sans jeu, avec
        ton profil, pour régler sa manette ou ses réglages ; sa liste de jeux contient déjà tes emplacements (les
        mises à jour et DLC Switch, eux, se choisissent dans le panneau 📦 du jeu).
        Tant qu’il est ouvert, aucun jeu ne se lance ; à sa fermeture, tes parties sont sauvegardées comme après une
        partie (le temps passé n’est compté à aucun jeu).
      </li>
      <li>Les triches et les mods d’un jeu sont dans sa page <strong>🎯 Triches et mods</strong> (panneau du jeu, sa fiche, ou ⚙ Gérer le jeu) ; avant de modder, Frogtend propose une copie du jeu. Son onglet <strong>🎯 Triches</strong> : pour un jeu PC, le trainer, les tables et Cheat Engine ; pour un jeu d’émulateur, les codes de triche.</li>
      <li>
        Jeux Jaguar (BigPEmu) : les triches se cochent dans le menu en jeu (🎯 Triches) et valent dès la partie suivante.
        Au démarrage d’un jeu à triche cochée, BigPEmu montre sa fenêtre de triches : attends quelques secondes qu’elle
        réponde, puis <strong>A</strong> (ouvre la liste), puis <strong>B</strong> (lance le jeu, triches gardées).
      </li>
      <li>
        Un jeu à disque rangé dans un .zip ou un .7z (PS3, PS2, GameCube…) : l’émulateur ne le lit pas tel quel. Le
        panneau du jeu propose <strong>🗜 Décompresser pour jouer</strong>, avec la taille et la durée annoncées ;
        l’archive est gardée.
      </li>
    </ul>
  </section>

  <section class="cx-block" id="taodbox">
    <h2>🛋 Taodbox : jouer depuis le canapé</h2>
    <p>
      Le mode plein écran, tout à la manette (croix, A, B). Ouvre-le par le menu, ou lance Frogtend avec
      <code>--taodbox</code> : c’est ainsi qu’on l’ajoute comme application dans Sunshine, pour jouer sur la télé avec
      Moonlight. Jouer sur l’écran du PC reste le mode normal.
    </p>
  </section>

  <section class="cx-block" id="rangement">
    <h2>📁 Où Frogtend range les choses</h2>
    <p>Frogtend n’écrit que dans le dossier d’un jeu et dans les dossiers que tu as choisis (<a href="/reglages?rubrique=emplacements">⚙ Options ▸ Emplacements</a>) :</p>
    <ul>
      <li>les images, mods et triches d’un jeu : dans le sous-dossier <code>Frogtend</code> de ce jeu (pour l’afficher même hors ligne) ;</li>
      <li>🧰 <strong>Outils</strong> : Cheat Engine, trainers, gestionnaires de mods ;</li>
      <li>💾 <strong>Abris de parties</strong> : la copie de tes parties, faite avant de retirer ou de réinstaller un jeu ;</li>
      <li>les jeux des boutiques PC (Steam, Epic…) restent dans les dossiers de leur boutique.</li>
    </ul>
    <p>
      Un jeu importé de ton disque n’est jamais effacé : « Retirer de la ludothèque » l’enlève de la liste, ses fichiers
      restent. Tes parties sont copiées à l’abri avant toute désinstallation, et tu peux le faire toi-même :
      <strong>⚙ Gérer le jeu ▸ 💾 Mettre mes parties à l’abri</strong>.
    </p>
  </section>
</div>

<style>
  .aide {
    display: grid;
    gap: calc(14 * var(--u));
    padding: calc(20 * var(--u));
    max-width: calc(900 * var(--u));
  }
  h1,
  h2,
  p {
    margin: 0;
  }
  .cx-block {
    display: grid;
    gap: calc(10 * var(--u));
  }
  .sommaire {
    display: flex;
    flex-wrap: wrap;
    gap: calc(6 * var(--u)) calc(14 * var(--u));
  }
  ul {
    margin: 0;
    display: grid;
    gap: calc(4 * var(--u));
  }
</style>
