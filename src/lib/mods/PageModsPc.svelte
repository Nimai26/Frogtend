<script lang="ts">
  // 🧩 La page des mods d'un jeu PC (M2a, 03/12 ; ✅ Seb 26/11 « une fenêtre dédiée aux mods d'un jeu ») :
  // `?jeu=<id>&titre=…&sorte=pc`, servie par `/mods` (bureau) et `/taodbox/mods` (canapé, à la manette). La liste
  // commune `ListeMods` (onglets, filtres, recherche, paquets, clavier, manette, focus) avec la source `ModsPcJeu` :
  // les mods posés par Frogtend, ceux que Firehouse propose, et les anciens mods de Vortex (remis, rangés).
  // Pour N'IMPORTE QUEL jeu PC : rien ici n'est propre à un jeu. Le retrait de Vortex lui-même (Vortex encore là, un
  // retrait interrompu, un refus) reste le bloc du lot M1, montré en tête seulement dans ce cas.
  // M2b (03/12) : les anciennes archives de mods (onglet « 🗂 Anciens téléchargements ») et « 🔎 Reconnaître mes anciens
  // mods », au bureau comme au canapé (au canapé, le dossier se choisit dans une liste à la manette), « ⏹ Arrêter » la
  // lecture, « 🔁 Changer de jeu Nexus ».
  // M2c (04/12) : un sélecteur en tête, « 🧩 Mes mods | 📚 Tous les mods (total) » : « Mes mods » est la liste d'avant,
  // inchangée ; « Tous les mods » est servie page par page par Firehouse (contrat 1.62 : Recommandés, Essentiels, Tous,
  // compatibilité avec la version du jeu, fiche, vignette, installation avec ses choix), au bureau comme au canapé.
  // M4a (04/12, contrat 1.64) : un troisième mode, « 📦 Packs » (⭐ conseillés par Firehouse, les miens, ceux de la
  // famille ; installer, copier, renommer, partager, supprimer), et « 💾 Garder ma sélection comme pack » dans « Mes
  // mods » — au bureau comme au canapé (renommer, qui demande un champ de texte, se fait à l'écran du PC).
  // M5a (04/12, contrat 1.63 lot 4a) : la section « 🎯 Trainer » (BlocTrainer), dans « 🧩 Installés » une fois posé (MS3a).
  // MS2 (13/12, décision de Seb) : une vraie barre d'onglets « 🧩 Installés | 📚 Trouver des mods | 📦 Packs » ; la page
  // s'ouvre sur « Trouver des mods ▸ ⭐ Recommandés » quand rien n'est dans le jeu, sur « Installés » sinon (décidé une
  // fois par jeu et profil, jamais par-dessus un choix de la personne). « Installés » ne montre que ce qui est DANS le jeu ;
  // les mods proposés par Firehouse (d'un clic, par leur page, refusés) sont en tête de « ⭐ Recommandés », sans les liens
  // « Sur Nexus Mods » ; le passé de Vortex est dans une section repliée en bas (jamais effacé), sauf l'urgence (bloc du
  // lot M1) qui reste en tête.
  // MS3c (15/12, contrat 1.71) : la carte « ⭐ Pack conseillé pour ta copie » en tête de « 📦 Packs », et en version
  // compacte en tête de « Trouver des mods ▸ ⭐ Recommandés » : UN bouton « ⭐ Installer le pack conseillé » (le preset au
  // choix, puis l'accord court) ; « ⏳ Firehouse prépare le pack pour ta copie… » (bouton grisé, relu tout seul) ; le
  // pack de base sinon. Même rendu au bureau et au canapé.
  import { page } from '$app/state';
  import { adresseVignetteMod, taille } from '$lib/api';
  import { BandeauAntiTriche } from './bandeauAntiTriche.svelte';
  import { motifIncomplet, resumeAnciens } from './anciens';
  import type { ModPcVu } from './modsPc';
  import BarreOnglets from '$lib/contenus/BarreOnglets.svelte';
  import ListeMods from '$lib/contenus/ListeMods.svelte';
  import { ident, type CtxLigne } from '$lib/contenus/sourceMods';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { etat } from '$lib/etat.svelte';
  import { lancementImpossible, modsPcPossibles } from '$lib/ludotheque/jeu.svelte';
  import { tele } from '$lib/ludotheque/telechargements.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { tick, untrack } from 'svelte';
  import BlocModsVortex from './BlocModsVortex.svelte';
  import BlocTrainer from './BlocTrainer.svelte';
  import { TrainerJeu } from './trainer.svelte';
  import { trainerPose } from './trainer';
  import { blocVortexEnTete, commandePc, detailPc, estDuPasse, libelleCommandePc, libellePasse, modsSeulement, ONGLETS_PAGE_PC, ouvertureModsPc, resumeDansLeJeu } from './modsPc';
  import { ModsPcJeu } from './modsPc.svelte';
  import { encoreOuvert, lignesRetrait, nb } from './vortex';
  import { blocsFiche, libelleCompat, mentionsNexus, raisonCompatDansFiche, REPLI_ELEMENT_PACK, type ModNexusVu } from './modsNexus';
  import { ModsNexusJeu } from './modsNexus.svelte';
  import { garderSelectionCommePack, PACKS_HORS_LIGNE, PacksJeu } from './packs.svelte';
  import { lignePack, MOTIF_PREPARATION, TITRE_CONSEILLE, type PackLigne } from './packs';

  const jeu = $derived(Number(page.url.searchParams.get('jeu')));
  const titre = $derived(page.url.searchParams.get('titre') ?? '');
  const canape = $derived(page.url.pathname.startsWith('/taodbox'));
  const profil = $derived(etat.profilOuvert?.id ?? null);

  const ms = new ModsPcJeu();
  const idMotif = 'mods-pc-motif';
  /** M2c : « Tous les mods » (servis par Firehouse), ouverte au premier passage sur ce mode. */
  const nx = new ModsNexusJeu();
  const idMotifNx = 'mods-nx-motif';
  type Mode = 'mes' | 'tous' | 'packs';
  let mode = $state<Mode>('mes');
  /** MS2 : l'onglet d'ouverture est décidé (après la lecture de « Installés ») ; avant : « Chargement… », pas de barre. */
  let modeDecide = $state(false);
  /** MS2 (revue interface) : un onglet a déjà été décidé pour ce jeu et ce profil : la barre reste à l'écran même pendant
   * qu'une décision est reprise (jamais une barre qui disparaît sous la sélection). */
  let barreDecidee = $state(false);
  /** MS2 : la personne a choisi un onglet elle-même : plus jamais de décision par-dessus son choix (même jeu, profil). */
  let choixFait = false;
  /** Le jeu et le profil de l'ouverture en cours (`jeu:profil`). */
  let cleOuverte = '';
  /** MS2 : le panneau (role="tabpanel") de l'onglet choisi de la barre du haut. */
  const ID_PANNEAU = 'mods-haut-panneau';
  let nxOuverte = false;
  /** M4a : « 📦 Packs », ouverte au premier passage sur ce mode. */
  const pk = new PacksJeu();
  let pkOuverte = false;
  // Après l'installation d'un pack : « Mes mods » est relu, et les Recommandés (leurs « ✅ Installé ») s'ils sont ouverts.
  pk.apres = () => {
    void ms.relire();
    if (nxOuverte) void nx.relire();
  };
  const idMotifPk = 'mods-pk-motif';
  // MS2 (revue interface) : une seule installation à la fois sur la page (un mod proposé par Firehouse, un mod de Nexus).
  // MS3c : le pack conseillé s'installe aussi depuis « Trouver des mods » : lui aussi, un à la fois.
  ms.autreAction = () => nx.action !== null || pk.action !== null;
  nx.autreAction = () => ms.action !== null || pk.action !== null;
  pk.autreAction = () => ms.action !== null || nx.action !== null;
  // On quitte la page : plus aucune relecture des verdicts.
  $effect(() => () => {
    nx.fermer();
    // MS3c : plus aucune relecture du pack conseillé en préparation.
    pk.fermer();
    // « Mes mods » : les fiches en cours de lecture s'arrêtent aussi.
    ms.fermer();
  });
  let boutonVerifier = $state<HTMLButtonElement | null>(null);
  let boutonArreter = $state<HTMLButtonElement | null>(null);
  // La lecture commence : « ⏹ Arrêter » prend la sélection (à la manette comme au clavier).
  $effect(() => {
    if (ms.enLecture && boutonArreter) untrack(() => selectionner(boutonArreter!));
  });
  /** « 📋 Ce que le retrait de Vortex a fait » : replié d'office (✅ Seb 25/11 : le long bilan ne reste pas affiché). */
  let bilanOuvert = $state(false);

  // Un autre jeu, un autre profil, ou le jeu qui devient (ou cesse d'être) modifiable — la liste des jeux du PC arrivée,
  // un émulateur choisi : tout est relu (la liste commune remet sa vue à zéro de son côté).
  const possibles = $derived(modsPcPossibles(jeu));

  /** Seb, 08/12 : la phrase d'un jeu à anti-triche, fabriquée par le cœur (`mods_risque`), en tête des trois onglets ;
   * repli sur la phrase du savoir de « Tous les mods » (contrat 1.67) seulement quand le cœur n'a pas répondu. */
  const bandeau = new BandeauAntiTriche();
  const antiTriche = $derived(bandeau.texte(nx.antiTricheTexte));

  /** MS3a (y, Seb 14/12) : le trainer du jeu, lu par la page (jamais celui d'un autre profil) : montré dans « 🧩 Installés »
   * seulement une fois posé, sinon dans « 📚 Trouver des mods ». */
  const trainer = new TrainerJeu();
  const trainerEstPose = $derived(trainerPose(trainer.vu));
  /** Le trainer vient d'être posé depuis « Trouver des mods » (après un SUCCÈS seulement) : il y reste le temps de dire
   * où il est (le focus ne se perd pas) ; oublié en changeant d'onglet, de jeu ou de profil. */
  let trainerGardeIci = $state(false);
  /** Une installation lancée depuis « Trouver des mods » est en cours : le bloc reste où il est jusqu'à sa fin. */
  let trainerEnPose = $state(false);

  $effect(() => {
    const [j, p, ok] = [jeu, profil, possibles];
    untrack(() => {
      bandeau.lire(j, ok);
      ms.ouvrir(j, titre, ok);
      const cle = `${j}:${p ?? ''}`;
      // Un autre jeu ou un autre profil : le trainer est relu (jamais celui d'un autre profil) ; même jeu, même profil :
      // jamais pendant une action sur le trainer (une installation en cours garde son bloc et son focus).
      if (cle !== cleOuverte || !trainer.occupe) {
        trainerGardeIci = false;
        if (ok) void trainer.ouvrir(j);
        else trainer.vu = null;
      }
      if (cle !== cleOuverte) {
        cleOuverte = cle;
        // Un autre jeu ou un autre profil : « Tous les mods » repart de zéro (jamais la liste d'un autre profil).
        nx.fermer();
        nxOuverte = false;
        // M4a : jamais les packs d'un autre profil ; relus au prochain passage.
        pkOuverte = false;
        pk.fermer();
        mode = 'mes';
        // MS2 : l'onglet d'ouverture sera décidé après la lecture.
        modeDecide = false;
        barreDecidee = false;
        choixFait = false;
      } else if (!choixFait) {
        // MS2 : le même jeu devient (ou cesse d'être) modifiable avant tout choix de la personne : la décision est
        // reprise après la relecture. Un choix de la personne n'est jamais défait (seulement « Installés » d'office si
        // le jeu n'est plus modifiable : la barre n'existe plus).
        modeDecide = false;
      }
      if (!ok) mode = 'mes';
    });
  });

  // MS2 : l'onglet d'ouverture, UNE fois par jeu et profil, après la lecture de « Installés » (et la liste des jeux du
  // PC lue : avant, rien n'est affirmé sur le jeu).
  $effect(() => {
    if (modeDecide || !ms.charge || (!ms.possibles && !tele.charge)) return;
    untrack(() => {
      const m = ouvertureModsPc({
        possibles: ms.possibles,
        urgence: blocVortexEnTete(ms.vortex),
        erreurPoses: ms.erreurPoses,
        proposes: ms.proposes,
        poses: ms.poses.length,
        remis: ms.vortex?.remis?.length ?? 0,
      });
      modeDecide = true;
      barreDecidee = true;
      if (m !== mode) void changerMode(m, false);
    });
  });

  // MS3c : « Trouver des mods » lit aussi les packs (la carte du pack conseillé, en tête des Recommandés), avec le jeu de
  // Nexus déjà lu par cet onglet (jamais une seconde lecture) ; un autre jeu de Nexus choisi : les packs sont relus.
  $effect(() => {
    const d = nx.domaine;
    if (mode !== 'tous' || !d) return;
    untrack(() => {
      if (pkOuverte && pk.domaine === d) return;
      pk.ouvrir(jeu, titre, d);
      pkOuverte = true;
    });
  });

  /** Un onglet de la barre du haut : la liste change, le focus reste sur l'onglet (choisi par la personne) ; `parLaPersonne`
   * faux : l'onglet d'ouverture décidé par la page (aucune sélection posée ici : la liste la pose sur sa première ligne
   * au canapé). */
  async function changerMode(m: Mode, parLaPersonne = true) {
    if (parLaPersonne) choixFait = true;
    if (m === mode) return;
    if (m === 'packs' && !pkOuverte) {
      pk.ouvrir(jeu, titre);
      pkOuverte = true;
    } else if (m === 'packs') void pk.relire();
    if (m === 'tous' && !nxOuverte) {
      nx.ouvrir(jeu, titre, canape);
      nxOuverte = true;
    } else if (m === 'tous') {
      // La liste remonte avec un champ de recherche vide : la recherche d'avant est oubliée (jamais ses résultats seuls).
      nx.rechercher('');
    }
    // Retour sur « Mes mods » : relue (un mod posé depuis « Tous les mods », un pack, un retrait… — Seb 06/12 : Cyber
    // Engine Tweaks posé, absent de « Mes mods »).
    if (m === 'mes' && parLaPersonne) void ms.relire();
    trainerGardeIci = false;
    mode = m;
    if (!parLaPersonne) return;
    await tick();
    selectionner(document.querySelector<HTMLElement>(`[role="tab"][data-mode="${m}"]`));
  }

  /** MS2 : un mod proposé par Firehouse, dans « Trouver des mods » : la même action qu'avant (`ModsPcJeu.agir`). Posé, il
   * quitte cette liste (il est dans « Installés ») : la sélection va au proposé suivant, sinon au premier mod de la liste,
   * jamais dans le vide. */
  async function agirPropose(x: ModPcVu) {
    const i = ms.aTrouver.findIndex((y) => y.cle === x.cle);
    await ms.agir(x);
    // Les mods posés vus par « Trouver des mods » (Nexus) aussi.
    if (nxOuverte) void nx.relire();
    await tick();
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const l = ms.aTrouver;
    const suivant = l.length ? l[Math.min(Math.max(i, 0), l.length - 1)] : null;
    const cible =
      (suivant ? document.querySelector<HTMLElement>(`[data-propose-commande="${suivant.cle}"]:not(:disabled)`) : null) ??
      document.querySelector<HTMLElement>('li[data-cle] [data-sorte="nom"]') ??
      document.querySelector<HTMLElement>('[role="tab"][data-mode="tous"]');
    if (cible) selectionner(cible);
  }

  /** MS2 : « 🕰 Anciens mods » replié / déplié (le même bouton garde la sélection) ; déplié, la sélection va à la première
   * ancienne ligne de la liste (si elle est affichée). Rien n'est effacé : seulement montré ou caché. */
  async function basculerPasse() {
    ms.passeDeplie = !ms.passeDeplie;
    if (!ms.passeDeplie) {
      // Replié : un onglet du passé resté choisi (« Anciens mods rangés (0) ») revient sur « Tout ».
      ms.retourTout++;
      return;
    }
    await tick();
    const premier = ms.mods.find(estDuPasse);
    const e = premier ? document.querySelector<HTMLElement>(`li[data-cle="${premier.cle}"] [data-sorte="nom"]`) : null;
    if (e) {
      selectionner(e);
      e.scrollIntoView?.({ block: 'nearest' });
    }
  }

  // Une partie finie : tout est relu (le jeu a pu changer, GOG Galaxy a pu s'ouvrir). Une valeur simple (leçon 28/10).
  const partieEnCours = $derived(lancementImpossible());
  let partieAvant = false;
  $effect(() => {
    const p = partieEnCours;
    if (partieAvant && !p)
      untrack(() => {
        void ms.relire();
        if (nxOuverte) void nx.relire();
        if (pkOuverte) void pk.relire();
        // Le trainer a pu être confirmé, ou retiré.
        if (ms.possibles) void trainer.relire();
      });
    partieAvant = p;
  });

  const enTete = $derived(blocVortexEnTete(ms.vortex));

  /** M4a : « 💾 Garder ma sélection comme pack » : seulement quand Frogtend a posé des mods de Nexus dans ce jeu. */
  const peutGarderSelection = $derived(ms.possibles && ms.poses.some((m) => m.etat === 'installe' && !!m.domaine && typeof m.mod_id === 'number' && !m.outil));
  let gardeEnCours = $state(false);
  async function garderSelection() {
    if (gardeEnCours) return;
    gardeEnCours = true;
    try {
      // Un pack gardé : la liste des packs sera relue au prochain passage.
      if ((await garderSelectionCommePack(jeu, titre, canape)) && pkOuverte) void pk.relire();
    } finally {
      gardeEnCours = false;
    }
    await tick();
    selectionner(document.querySelector<HTMLElement>('[data-cle="garder-pack"]'));
  }

  /** M4a : « 📋 Voir ce qu'il contient » / « Masquer le contenu » : le focus reste sur ce bouton. */
  async function basculerContenu(x: PackLigne) {
    await pk.basculerContenu(x);
    await tick();
    selectionner(document.querySelector<HTMLElement>(`[data-contenu="${x.cle}"]`));
  }

  /** MS1 (o) : « 👪 Partager avec la famille » / « 🔒 Ne plus partager » : le même bouton garde la sélection (grisé pendant
   * l'action, il a pu la perdre : elle lui est rendue). */
  async function partager(x: PackLigne) {
    await pk.partager(x);
    await tick();
    const b = document.querySelector<HTMLElement>(`[data-partage="${x.cle}"]`);
    if (b) selectionner(b);
  }

  function agir(x: ModPcVu, c: CtxLigne<ModPcVu>) {
    c.garder([x.cle]);
    return ms.agir(x);
  }

  /** « 🔁 C'est fait, revérifier » (GOG Galaxy ou Vortex fermé) : tout est relu ; s'il bloque encore, c'est dit. */
  async function reverifier() {
    await ms.relire();
    await tick();
    const reste = encoreOuvert(ms.vortex?.verrou ?? null);
    if (reste) {
      toast(reste, 'alerte');
      if (boutonVerifier?.isConnected) selectionner(boutonVerifier);
    }
  }
</script>

{#snippet commande(x: ModPcVu, c: CtxLigne<ModPcVu>)}
  {#if commandePc(x)}
    <!-- Une commande grisée (partie en cours, GOG Galaxy ouvert, retrait interrompu) désigne son motif, toujours présent
         en tête de page. Le nom du mod est dans le nom du bouton (le lecteur d'écran dit sur quoi il agit). -->
    <button
      class="btn petit"
      class:danger={commandePc(x) === 'retirer'}
      data-commande
      data-sorte="commande"
      tabindex={c.tab(x, 'commande')}
      aria-label={`${libelleCommandePc(x)} : ${x.nom}`}
      aria-describedby={ms.motifDe(x) ? idMotif : x.sorte === 'outil' && ms.desactivee(x) ? ident('etat', x) : undefined}
      disabled={ms.desactivee(x)}
      onclick={() => agir(x, c)}
      onfocus={() => c.surFocus(x, 'commande')}
      onkeydown={(e) => c.surTouche(e, x, 'commande')}>{libelleCommandePc(x)}</button
    >
  {/if}
{/snippet}

{#snippet sousLigne(x: ModPcVu)}
  <p class="muted" id={ident('etat', x)}>{detailPc(x)}</p>
{/snippet}

{#snippet fiche(x: ModPcVu, ou: 'ligne' | 'detail')}
  <!-- Le détail d'un mod : jamais un chemin, une clé ni un nom de fichier technique. -->
  {#if ou === 'detail'}<h2>{x.nom}</h2>{/if}
  {#if ou === 'detail'}<p>{detailPc(x)}</p>{/if}
  {#if x.fiche}
    <!-- Un mod de Nexus posé : sa fiche française, comme dans « Tous les mods » (notée à la pose, sinon lue chez Firehouse). -->
    {#each blocsFiche(x.fiche) as b (b.titre)}
      <p class="description"><strong>{b.titre} :</strong> {b.texte}</p>
    {/each}
  {:else if x.description}<p class="description">Ce qu’il fait (en anglais) : {x.description}</p>{/if}
  {#if x.sorte === 'remis'}<p class="muted">Posé autrefois par Vortex, remis dans le jeu par Frogtend. « 🧹 Ranger » le remet à part, dans le dossier du jeu : rien n’est effacé.</p>{/if}
  {#if x.sorte === 'range'}<p class="muted">Posé autrefois par Vortex, rangé à part dans le dossier du jeu (rien n’est effacé). « ↩ Remettre » le remet dans le jeu.</p>{/if}
  {#if x.sorte === 'archive' && x.archive}<p class="muted">Ancienne archive de {taille(x.archive.taille)}, laissée par un ancien gestionnaire de mods. Frogtend ne fait que la lire : rien n’est téléchargé, rien n’est écrit dans le jeu.</p>{/if}
  {#if x.sorte === 'pose'}<p class="muted">Frogtend a gardé de côté les fichiers du jeu qu’il remplace : le retirer remet le jeu comme avant.</p>{/if}
  {#if x.sorte === 'outil'}
    <!-- M3a : un outil de mods posé par Frogtend (jamais un nom de fichier technique). -->
    {#if x.pose?.outil?.portee === 'pc'}
      <!-- M3b : un outil installé pour tout le PC (Fluffy), dans le dossier des outils de mods réglé. -->
      <p class="muted">🧰 Un gestionnaire de mods installé par Frogtend pour tout le PC{x.pose?.outil?.version ? ` (version ${x.pose.outil.version})` : ''}, dans le dossier des outils de mods (⚙ Réglages ▸ Emplacements). Il ne se retire que lorsque plus aucun mod ne lui est confié, dans aucun jeu.</p>
    {:else}
      <p class="muted">🧰 Un outil dont des mods de ce jeu ont besoin, posé par Frogtend{x.pose?.outil?.version ? ` (version ${x.pose.outil.version})` : ''}. Il ne se retire que lorsque plus aucun mod ne s’en sert.</p>
    {/if}
  {/if}
{/snippet}

{#snippet bandeauAntiTriche()}
  {#if antiTriche}
    <!-- Seb, 08/12 : le jeu a un anti-triche — la phrase, en tête des trois onglets (bureau et canapé ; jamais à
         focaliser : un simple paragraphe). -->
    <p class="bord alerte"><span aria-hidden="true">🛡 </span>{antiTriche}</p>
  {/if}
{/snippet}

{#snippet etatPc()}
  <section class="etat" aria-label="Où en sont les mods">
    {@render bandeauAntiTriche()}
    <!-- MS2 : ce qui est DANS le jeu ; le passé (rangés, anciens téléchargements) est dit sur la section repliée en bas. -->
    <p class="resume">🧩 <span aria-live="polite">{resumeDansLeJeu(modsSeulement(ms.poses).length, ms.vortex)}</span></p>
    {#if !ms.possibles}
      <!-- Tant que la liste des jeux de ce PC n'est pas lue, rien n'est affirmé. -->
      {#if tele.charge}<p class="muted">Frogtend ne sait pas encore poser de mods dans ce jeu (sa boutique, ou un jeu lancé par un émulateur).</p>{/if}
    {:else}
      {#if ms.erreurPoses}<p class="muted">⚠ Les mods posés par Frogtend n’ont pas pu être lus : {ms.erreurPoses}</p>{/if}
      {#if ms.proposes === null}<p class="muted">📴 Firehouse ne répond pas : tu peux retirer un mod, pas en ajouter.</p>{/if}
      <p class="muted">Un mod est un ajout fait par des joueurs (image plus large, plus fluide, corrections…). Frogtend garde de côté tout ce qu’il remplace et peut tout retirer.</p>
    {/if}
    {#if ms.motifLignes}
      <!-- Le motif d'un verrou ou d'un retrait interrompu : toujours présent, les boutons grisés le désignent. Quand le
           bloc du lot M1 est en tête, il le dit déjà à l'écran : ici, seulement pour le lecteur d'écran. -->
      <p class={enTete ? 'annonce' : 'bord err'} id={idMotif}>{ms.motifLignes}</p>
    {/if}
    {#if ms.vortex?.verrou && !enTete}
      <div class="actions"><button class="btn petit" bind:this={boutonVerifier} onclick={reverifier} disabled={ms.action !== null}>🔁 C’est fait, revérifier</button></div>
    {/if}
    {#if enTete}
      <!-- Vortex encore là, un retrait interrompu ou un refus : le bloc du lot M1 (retrait, reprise, diagnostic), déplié,
           TOUJOURS en tête (MS2 : une urgence, le jeu peut ne plus démarrer) ; les mods remis sont dans la liste
           ci-dessous, les rangés dans la section repliée « 🕰 Anciens mods » en bas. -->
      <BlocModsVortex id={jeu} {titre} deplie listes={false} onchange={() => ms.relire()} />
    {/if}
    <!-- M5a : le trainer FLiNG du jeu (contrat 1.63 lot 4a), au bureau comme au canapé. -->
    {#if ms.possibles && trainerEstPose && !trainerGardeIci && !trainerEnPose}<BlocTrainer t={trainer} {jeu} {canape} lieu="installes" />{/if}
    <!-- Le lecteur d'écran n'annonce que l'ÉTAPE puis la fin, jamais le pourcentage qui bouge. -->
    <span class="annonce" aria-live="polite">{ms.annonce}</span>
  </section>
{/snippet}

{#snippet outils()}
  {#if peutGarderSelection || ms.peutToutRanger}
    <div class="actions">
      {#if peutGarderSelection}
        <!-- M4a : les mods de Nexus posés par Frogtend, gardés comme un pack (au canapé : le nom proposé). -->
        <button class="btn petit" data-cle="garder-pack" onclick={garderSelection} disabled={ms.bloque || gardeEnCours}>💾 Garder ma sélection comme pack</button>
      {/if}
      {#if ms.peutToutRanger}
        <!-- Les anciens mods REMIS sont dans le jeu (donc dans « Installés ») : hors de la section repliée du passé. -->
        {@const n = ms.vortex?.remis?.length ?? 0}
        <button class="btn petit" onclick={() => ms.toutRanger()} disabled={ms.bloque || !!ms.verrouVortex} aria-describedby={ms.verrouVortex ? idMotif : undefined}
          >🧹 Tout ranger de nouveau ({nb(n)})</button
        >
      {/if}
    </div>
  {/if}
{/snippet}

{#snippet passe()}
  <!-- MS2 (relevés p/t, Seb 13/12 : la page ouvrait sur le passé Vortex, 284 anciens mods) : le passé, replié en bas de
       « Installés ». Un bouton (aria-expanded) et non <details> : la croix de la manette n'atteint pas <summary>. Rien
       n'est effacé : seulement montré ou caché (les lignes rangées et les archives entrent dans la liste au dépliage). -->
  <section class="passe" aria-label="Anciens mods">
    {#if ms.enLecture}
      <!-- Joignable à la manette, même section repliée : il prend la sélection dès le début de la lecture. -->
      <div class="actions"><button class="btn petit" bind:this={boutonArreter} onclick={() => void ms.arreterLecture()}>⏹ Arrêter la lecture</button></div>
    {/if}
    <div class="actions">
      <button class="btn petit" data-cle="passe" aria-expanded={ms.passeDeplie} aria-controls="mods-pc-passe mods-pc-liste" onclick={basculerPasse}
        >{libellePasse(ms.vortex, ms.anciens)} {ms.passeDeplie ? '▴' : '▾'}</button
      >
    </div>
    <div class="anciens" id="mods-pc-passe" hidden={!ms.passeDeplie}>
      {#if ms.passeDeplie}
        {@render contenuPasse()}
      {/if}
    </div>
  </section>
{/snippet}

{#snippet contenuPasse()}
  <!-- M2b : les anciens téléchargements de mods (lecture seule). -->
  {#if ms.anciens?.archives.length}<p class="muted">🗂 {resumeAnciens(ms.anciens)}.</p>{/if}
  {#if motifIncomplet(ms.anciens)}<p class="bord err">⚠ La dernière reconnaissance n’est pas allée au bout, {motifIncomplet(ms.anciens)}</p>{/if}
  {#if !etat.pc.dossierAnciensMods}
    <p class="muted">🗂 Des mods téléchargés autrefois (par exemple par Vortex) ? Frogtend peut les reconnaître sur Nexus Mods : il te demandera d’abord leur dossier.</p>
  {/if}
  <div class="actions">
    <button class="btn petit" data-cle="reconnaitre" onclick={() => ms.reconnaitre(canape)} disabled={ms.bloque}>🔎 Reconnaître mes anciens mods</button>
    {#if ms.anciens}
      <button class="btn petit" onclick={() => ms.reconnaitre(canape, true)} disabled={ms.bloque}>🔁 Changer de jeu Nexus</button>
    {/if}
  </div>
  {#if ms.peutToutRemettre}
    {@const n = ms.vortex?.retires.length ?? 0}
    <div class="actions">
      <button class="btn petit" onclick={() => ms.toutRemettre()} disabled={ms.bloque || !!ms.verrouVortex} aria-describedby={ms.verrouVortex ? idMotif : undefined}
        >↩ Tout remettre comme avant ({nb(n)})</button
      >
    </div>
  {/if}
  {#if ms.vortex?.retires.length && ms.vortex.retrait}
    {@const r = ms.vortex.retrait}
    <!-- Le bilan du retrait (lot M1) : atteignable, jamais affiché en permanence. -->
    <div class="actions">
      <button class="btn petit" aria-expanded={bilanOuvert} aria-controls="mods-pc-bilan" onclick={() => (bilanOuvert = !bilanOuvert)}
        >📋 Ce que le retrait de Vortex a fait {bilanOuvert ? '▴' : '▾'}</button
      >
    </div>
    {#if bilanOuvert}
      <div class="bilan" id="mods-pc-bilan">
        {#each lignesRetrait({ mods: ms.vortex.retires.length, laisses: r.laisses, laisses_rompus: r.laisses_rompus, sauvegardes_vortex: r.sauvegardes_vortex }) as l, i (i)}
          <p class:muted={i > 0 && !l.startsWith('⚠') && !l.startsWith('Désinstalle')}>{l}</p>
        {/each}
      </div>
    {/if}
  {/if}
{/snippet}

{#snippet selecteur()}
  {#if ms.possibles && (modeDecide || barreDecidee)}
    <!-- MS2 (relevé r, Seb 13/12 : le sélecteur d'avant ne se remarquait pas) : une vraie barre d'onglets, un seul à la
         fois. Au canapé : la croix l'atteint, A choisit l'onglet (LB / RB restent aux onglets de la liste). -->
    <BarreOnglets
      grande
      onglets={ONGLETS_PAGE_PC}
      choisi={mode}
      etiquette="Mods de ce jeu"
      {canape}
      choisir={(c) => changerMode(c as Mode)}
      attribut="mode"
      prefixeId="mods-haut"
      idPanneau={ID_PANNEAU}
    />
  {/if}
{/snippet}

{#snippet carteConseille(compacte: boolean)}
  <!-- MS3c : le pack conseillé, adapté à la copie. Hors ligne : en tête des Packs seulement (bouton grisé, motif en tête). -->
  {#if pk.carte && !(compacte && pk.horsLigne)}
    {@const c = pk.carte}
    <!-- Hors ligne d'abord : le motif de la page (rien ne s'écrit chez Firehouse) ; puis la préparation. -->
    {@const motif = pk.horsLigne ? idMotifPk : c.etat === 'en_preparation' ? 'pack-conseille-motif' : undefined}
    <section class="conseille" class:compacte aria-labelledby="pack-conseille-titre">
      <h2 class="sous-titre" id="pack-conseille-titre">{TITRE_CONSEILLE}</h2>
      <!-- Une région permanente : « ⏳ Firehouse prépare… » puis « ✅ Prêt… » est annoncé au lecteur d'écran. -->
      <p class="etat-conseille" aria-live="polite">{#if c.phrase}{c.phrase}{/if}</p>
      {#if !compacte}
        {#each c.lignes as l (l)}<p class="muted">{l}</p>{/each}
      {/if}
      <div class="actions">
        <button
          class="btn petit primary"
          data-conseille-installer
          aria-describedby={motif}
          disabled={c.etat === 'en_preparation' || pk.sansAction}
          aria-disabled={pk.bloque ? 'true' : undefined}
          onclick={() => void pk.installerConseille(() => document.querySelector<HTMLElement>('[data-conseille-installer]'))}>⭐ Installer le pack conseillé</button
        >
      </div>
      {#if c.etat === 'en_preparation'}<p class="muted" id="pack-conseille-motif">{MOTIF_PREPARATION}</p>{/if}
    </section>
  {/if}
{/snippet}

{#snippet entetePk()}
  {@render carteConseille(false)}
{/snippet}

{#snippet enteteNx()}
  <!-- MS2 (revue interface) : en tête de « Trouver des mods », HORS du bloc d'état de Nexus : le bandeau anti-triche et
       les mods proposés par Firehouse restent visibles pendant que Nexus charge ou s'il échoue (ils n'en dépendent pas). -->
  {@render bandeauAntiTriche()}
  {#if nx.onglet === 'recommandes'}{@render carteConseille(true)}{/if}
  {@render proposesFirehouse()}
  <!-- MS3a (y) : un trainer PAS ENCORE posé se trouve ici (un outil non installé n'est pas « dans le jeu ») ; juste posé
       d'ici, il y reste le temps de dire où il est, avec « 🧩 Voir dans Installés ». -->
  {#if ms.possibles && (!trainerEstPose || trainerGardeIci || trainerEnPose)}
    <BlocTrainer
      t={trainer}
      {jeu}
      {canape}
      lieu="trouver"
      avantInstaller={() => (trainerEnPose = true)}
      apresInstaller={(ok) => ([trainerGardeIci, trainerEnPose] = [ok, false])}
      versInstalles={() => void changerMode('mes')}
    />
  {/if}
{/snippet}

{#snippet proposesFirehouse()}
  {#if nx.onglet === 'recommandes' && ms.aTrouver.length}
    <!-- MS2 (décision de Seb, 13/12) : les mods proposés par Firehouse pas encore posés (contrat 1.19 : d'un clic, par leur
         page, ou refusés avec leur motif) quittent « Installés » et viennent ici, en tête des Recommandés ; même action
         qu'avant (`ModsPcJeu.agir`). Jamais les liens « Sur Nexus Mods » (relevé q). -->
    <section class="proposes" aria-labelledby="mods-proposes-titre">
      <h2 class="sous-titre" id="mods-proposes-titre">⬇ Proposés par Firehouse ({nb(ms.aTrouver.length)})</h2>
      <ul class="proposes-liste">
        {#each ms.aTrouver as x (x.cle)}
          <li data-propose={x.cle}>
            <div class="tete-propose">
              <strong>{x.nom}</strong>
              {#if commandePc(x)}
                <button
                  class="btn petit"
                  data-propose-commande={x.cle}
                  data-focus-tete
                  aria-label={`${libelleCommandePc(x)} : ${x.nom}`}
                  aria-describedby={ident('propose', x)}
                  disabled={ms.desactivee(x)}
                  onclick={() => agirPropose(x)}>{libelleCommandePc(x)}</button
                >
              {/if}
            </div>
            <p class="muted" id={ident('propose', x)}>{detailPc(x)}</p>
            {#if x.description}<p class="description replie">{x.description}</p>{/if}
          </li>
        {/each}
      </ul>
    </section>
  {/if}
{/snippet}

{#snippet commandeNx(x: ModNexusVu, c: CtxLigne<ModNexusVu>)}
  <!-- Installer (accord chiffré d'abord) ou retirer un mod posé par Frogtend ; une commande grisée désigne son motif. -->
  <button
    class="btn petit"
    class:danger={!!x.pose}
    data-commande
    data-sorte="commande"
    tabindex={c.tab(x, 'commande')}
    aria-label={`${x.pose ? '🗑 Retirer' : '⬇ Installer'} : ${x.nom}`}
    aria-describedby={!x.pose && nx.motifSansPose ? idMotifNx : !x.pose && nx.desactivee(x) ? ident('etat', x) : undefined}
    disabled={nx.desactivee(x)}
    onclick={() => {
      c.garder([x.cle]);
      // MS2 (revue interface) : après, « Installés » est relu aussi (un prérequis posé, un mod retiré).
      void nx.agir(x).then(() => ms.relire());
    }}
    onfocus={() => c.surFocus(x, 'commande')}
    onkeydown={(e) => c.surTouche(e, x, 'commande')}>{x.pose ? '🗑 Retirer' : '⬇ Installer'}</button
  >
{/snippet}

{#snippet sousLigneNx(x: ModNexusVu)}
  <div class="ligne-nx">
    {#if x.mod.image_empreinte && nx.domaine}
      <!-- Une vignette de taille fixe, décorative ; absente ou introuvable : rien. -->
      <img
        class="vignette"
        src={adresseVignetteMod(nx.domaine, x.mod.mod_id, x.mod.image_empreinte, 160)}
        alt=""
        loading="lazy"
        onerror={(e) => ((e.currentTarget as HTMLImageElement).hidden = true)}
      />
    {/if}
    <p class="muted" id={ident('etat', x)}>
      {#if x.pose}<span>✅ Posé par Frogtend</span>{/if}
      {#if libelleCompat(x.mod.compatibilite)}<span class="compat">{libelleCompat(x.mod.compatibilite)}</span>{/if}
      {#each mentionsNexus(x.mod) as m (m)}<span>{m}</span>{/each}
      <!-- MS3b : le type du mod (servi par Firehouse), discret ; pas quand la liste est déjà filtrée par type. -->
      {#if x.mod.categorie_nom?.trim() && !nx.categorie}<span class="type-mod">🏷 {x.mod.categorie_nom.trim()}</span>{/if}
    </p>
  </div>
{/snippet}

{#snippet ficheNx(x: ModNexusVu, ou: 'ligne' | 'detail')}
  <!-- La fiche d'un mod : jamais un chemin ni un nom de fichier technique. -->
  {#if ou === 'detail'}<h2>{x.nom}</h2>{/if}
  {#if ou === 'detail' && x.mod.image_empreinte && nx.domaine}
    <img
      class="vignette grande"
      src={adresseVignetteMod(nx.domaine, x.mod.mod_id, x.mod.image_empreinte, 320)}
      alt=""
      loading="lazy"
      onerror={(e) => ((e.currentTarget as HTMLImageElement).hidden = true)}
    />
  {/if}
  {#if libelleCompat(x.mod.compatibilite)}
    <!-- MS1 : la raison commune des verdicts inconnus (version du jeu non reconnue) est dite UNE fois, en tête ; une
         autre raison reste dite ici. -->
    {@const raison = raisonCompatDansFiche(x.mod.compatibilite, nx.raisonEnTete)}
    <p>{libelleCompat(x.mod.compatibilite)}{#if raison}{' — '}{raison}{/if}</p>
  {/if}
  {#each blocsFiche(x.mod.fiche_fr) as b (b.titre)}
    <p class="description"><strong>{b.titre} :</strong> {b.texte}</p>
  {/each}
  {#if !x.mod.fiche_fr && ou === 'detail'}<p class="muted">Pas encore de fiche en français.</p>{/if}
  {#if x.mod.auteur || x.mod.version}
    <p class="muted">{x.mod.auteur ? `Par ${x.mod.auteur}` : ''}{x.mod.auteur && x.mod.version ? ' · ' : ''}{x.mod.version ? `version ${x.mod.version}` : ''}</p>
  {/if}
  {#if x.pose}<p class="muted">Frogtend a gardé de côté les fichiers du jeu qu’il remplace : le retirer remet le jeu comme avant.</p>{/if}
{/snippet}

{#snippet demandeNx()}
  <!-- M2d : le jeu n'a pas encore ses mods chez Firehouse : la demande (accord simple, rien n'est téléchargé sur le PC),
       puis son avancement (une région permanente : seul son texte change, le lecteur d'écran l'annonce). -->
  <!-- Sans bouton (demande en route), ce paragraphe reçoit la sélection (`data-focus-premier`, focalisable sans être
       dans l'ordre de tabulation) : la manette et le clavier ne tombent jamais dans le vide. -->
  <p class="muted" aria-live="polite" tabindex="-1" data-focus-premier={nx.peutDemander ? undefined : ''}>{nx.texteDemande ?? ''}</p>
  {#if nx.erreurDemande}<p class="bord err">⚠ {nx.erreurDemande}</p>{/if}
  {#if nx.peutDemander}
    <div class="actions">
      <button class="btn petit" data-focus-premier onclick={() => nx.demander()} disabled={nx.bloque}>📨 Demander à Firehouse de préparer les mods de ce jeu</button>
    </div>
  {/if}
{/snippet}

{#snippet etatNx()}
  <section class="etat" aria-label="Où en sont les mods de Nexus Mods">
    {#if nx.avertissementPose}
      <!-- M2d (4.42.3) : la phrase de Firehouse, TELLE QUELLE, en tête (bureau et canapé). -->
      <p class="bord alerte"><span aria-hidden="true">⚠ </span>{nx.avertissementPose}</p>
    {/if}
    {#if nx.sansDomaine || nx.jeu?.etat === 'inconnu'}
      {#if nx.sansDomaine && nx.erreurJeu}<p class="muted">⚠ {nx.erreurJeu}</p>{/if}
      {#if !nx.sansDomaine}<p>Firehouse n’a pas encore préparé les mods de ce jeu.</p>{/if}
      {@render demandeNx()}
    {:else if nx.jeu?.etat === 'a_choisir'}
      <p>Firehouse n’est pas sûr du jeu de Nexus Mods qui correspond à celui-ci.</p>
      <div class="actions"><button class="btn petit" onclick={() => nx.choisirJeu()} disabled={nx.bloque}>🔎 Choisir le jeu sur Nexus Mods</button></div>
    {:else if nx.jeu?.etat === 'pret'}
      <p class="resume">🧩 Les mods de Nexus Mods{nx.jeu.nom ? ` pour ${nx.jeu.nom}` : ''}, préparés par Firehouse.</p>
      {#if nx.savoir?.etat === 'a_confirmer' && !nx.motifSansPose}
        <p class="muted">🤖 La façon de poser les mods de ce jeu a été préparée par l’IA, pas encore relue par un admin.</p>
      {/if}
      {#if nx.motifSansPose}
        <!-- `pose_automatique: false` : le motif de Firehouse, tel quel (une précaution) ; sinon un refus. -->
        <div class={nx.motifSansPoseDeFirehouse ? 'bord alerte' : 'bord err'}>
          <p id={idMotifNx}>{nx.motifSansPose}</p>
          {#if nx.peutRedemander}
            <div class="actions"><button class="btn petit" onclick={() => nx.demander()} disabled={nx.bloque}>🔁 Redemander à Firehouse</button></div>
          {/if}
        </div>
      {/if}
      {#if nx.domainePropose}
        <!-- Une demande prête sous un autre jeu de Nexus que celui retenu : proposé, jamais pris en silence. -->
        <div class="bord alerte">
          <p>📦 Firehouse a préparé les mods de ce jeu sous « {nx.domainePropose} ».</p>
          {#if nx.demande?.jeu_motif?.trim()}<p>{nx.demande.jeu_motif.trim()}</p>{/if}
          <div class="actions"><button class="btn petit" onclick={() => nx.proposerDomaine()} disabled={nx.bloque}>✅ Utiliser « {nx.domainePropose} »</button></div>
        </div>
      {/if}
      {#if nx.aPreparer}{@render demandeNx()}{/if}
      <!-- MS1 : la version du jeu non reconnue, dite une fois ici (chaque ligne ne garde que « ❔ Compatibilité inconnue »). -->
      {#if nx.versionEnTete}<p class="muted">{nx.versionEnTete}</p>{/if}
      <!-- Une région permanente : seul son texte change (le lecteur d'écran l'annonce). -->
      <p class="muted" aria-live="polite">{nx.onglet === 'tous' && (nx.verificationsEnCours > 0 || nx.verificationEnAttente) ? '⏳ Vérification de la compatibilité en cours chez Firehouse…' : ''}</p>
      <!-- 0.246.3 : une recherche ou un tri en échec : le motif, au-dessus de la liste d'avant (gardée, jamais vidée). -->
      {#if nx.messageErreurTous}<p class="bord err" role="status">{nx.messageErreurTous}</p>{/if}
      <p class="muted">Frogtend garde de côté tout ce qu’un mod remplace et peut tout retirer.</p>
      <!-- U3 (contrat 1.66) : le choix gardé ici que Firehouse n'a pas reçu : une ligne qui reste. -->
      {#if nx.correspondanceEchec}<p class="bord alerte" role="status">{nx.correspondanceEchec}</p>{/if}
      <div class="actions"><button class="btn petit" onclick={() => nx.choisirJeu(true)} disabled={nx.bloque}>🔁 Changer de jeu Nexus</button></div>
    {/if}
  </section>
{/snippet}

{#snippet commandePk(x: PackLigne, c: CtxLigne<PackLigne>)}
  <!-- M4a : installer le pack (accord unique d'abord) ; grisé hors ligne ou pendant une action (motif en tête). -->
  <button
    class="btn petit"
    data-commande
    data-sorte="commande"
    tabindex={c.tab(x, 'commande')}
    aria-label={`📦 Installer ce pack : ${x.nom}`}
    aria-describedby={pk.horsLigne ? idMotifPk : undefined}
    disabled={pk.bloque || pk.sansAction}
    onclick={() => {
      c.garder([x.cle]);
      void pk.installer(x);
    }}
    onfocus={() => c.surFocus(x, 'commande')}
    onkeydown={(e) => c.surTouche(e, x, 'commande')}>📦 Installer ce pack</button
  >
{/snippet}

{#snippet sousLignePk(x: PackLigne)}
  <!-- MS1 (n) : qui l'a fait et combien, UNE fois sur la carte (jamais redit en description repliée). -->
  <p class="muted" id={ident('etat', x)}>{lignePack(x.pack)}</p>
{/snippet}

{#snippet fichePk(x: PackLigne, ou: 'ligne' | 'detail', c: CtxLigne<PackLigne>)}
  <!-- La fiche d'un pack : qui l'a fait, ce qu'il contient (lu à la demande), et les gestes permis. -->
  {#if ou === 'detail'}<h2>{x.nom}</h2>{/if}
  {#if ou === 'detail'}<p>{lignePack(x.pack)}</p>{/if}
  {#if x.pack.adulte}<p class="muted">🔞 Il contient un mod réservé aux adultes.</p>{/if}
  {#if pk.contenus[x.pack.id]}
    <ol class="contenu-pack" aria-label={`Ce que contient « ${x.nom} », dans l’ordre d’installation`}>
      {#each pk.contenus[x.pack.id].elements as e, i (i)}
        <li>
          {#if e.sorte === 'mod'}🧩 {e.nom?.trim() || REPLI_ELEMENT_PACK}{#if e.choix?.length}<span class="muted"> · choix d’installation gardés</span>{/if}{#if e.file_id !== null}<span class="muted"> · version épinglée</span>{/if}
          {:else if e.sorte === 'outil'}🧰 {e.nom ?? e.cle}
          {:else}❔ {e.nom ?? 'Un élément'}<span class="muted"> · Frogtend ne sait pas encore l’installer (il sera sauté)</span>{/if}
        </li>
      {/each}
    </ol>
  {/if}
  <div class="actions" role="group" aria-label={`Ce que tu peux faire du pack « ${x.nom} »`}>
    <!-- Un seul bouton, dont le libellé change : le focus ne se perd jamais. -->
    <button class="btn petit" data-contenu={x.cle} aria-expanded={!!pk.contenus[x.pack.id]} onclick={() => basculerContenu(x)} disabled={pk.bloque || (pk.sansAction && !pk.contenus[x.pack.id])}
      >📋 {pk.contenus[x.pack.id] ? 'Masquer le contenu' : 'Voir ce qu’il contient'}</button
    >
    {#if !x.pack.a_moi}
      <button
        class="btn petit"
        onclick={() => {
          c.garder([x.cle]);
          void pk.copier(x);
        }}
        disabled={pk.bloque || pk.sansAction}>📋 Copier dans mes packs</button
      >
    {:else}
      {#if !canape}
        <!-- Renommer demande un champ de texte : au bureau seulement (au canapé, le bouton n'est pas proposé). -->
        <button
          class="btn petit"
          onclick={() => {
            c.garder([x.cle]);
            void pk.renommer(x);
          }}
          disabled={pk.bloque || pk.sansAction}>✏ Renommer</button
        >
      {/if}
      <!-- MS1 (o, Seb 13/12) : un seul bouton dont le libellé dit ce qu'il FERA (« 👪 Partager avec la famille », puis
           « 🔒 Ne plus partager ») : le même élément, la sélection manette ne saute pas ; l'état présent est dit au lecteur
           d'écran dans le nom du bouton (qui commence par le texte visible). -->
      {@const partage = x.pack.partage === 'famille'}
      <button
        class="btn petit"
        data-partage={x.cle}
        aria-label={partage ? '🔒 Ne plus partager : ce pack est partagé avec la famille' : '👪 Partager avec la famille : ce pack est privé'}
        onclick={() => {
          c.garder([x.cle]);
          void partager(x);
        }}
        disabled={pk.bloque || pk.sansAction}>{partage ? '🔒 Ne plus partager' : '👪 Partager avec la famille'}</button
      >
      {#if x.pack.auteur.sorte === 'personne'}
        <button
          class="btn petit danger"
          onclick={() => {
            c.garder([x.cle]);
            void pk.supprimer(x);
          }}
          disabled={pk.bloque || pk.sansAction}>🗑 Supprimer</button
        >
      {/if}
    {/if}
  </div>
{/snippet}

{#snippet etatPk()}
  <section class="etat" aria-label="Les packs de mods de ce jeu">
    {@render bandeauAntiTriche()}
    <p class="resume">📦 Les packs de mods de ce jeu : choisis-en un, Frogtend installe tout ce qu’il faut.</p>
    {#if pk.horsLigne}<p class="bord alerte" id={idMotifPk}>{PACKS_HORS_LIGNE}</p>{/if}
    {#if pk.erreur && pk.packs.length}<p class="bord err">⚠ {pk.erreur}</p>{/if}
    <p class="muted">Un pack, c’est une liste de mods et d’outils gardée avec un nom. Avant d’installer, Frogtend dit tout ce qu’il va faire, avec la taille et la durée, et ne demande qu’un seul oui, sauf si un mod propose des options à choisir une fois.</p>
    {#if canape}<p class="muted">✏ Pour renommer un de tes packs, passe par l’écran du PC (il faut un clavier).</p>{/if}
  </section>
{/snippet}

{#if mode === 'packs'}
  <!-- Ce que la source annonce (copié, partagé…) : une région permanente hors de la liste (toujours rendue). -->
  <span class="annonce" aria-live="polite">{pk.annonce}</span>
  <ListeMods
    source={pk}
    {titre}
    {canape}
    ouverture={`${jeu}:${profil ?? ''}:packs`}
    placeholder="🔎 Chercher un pack (nom, auteur)…"
    aide="🎮 Croix pour choisir (la barre du haut aussi : Installés, Trouver des mods, Packs) · A pour choisir, installer ou voir le pack · LB / RB pour les onglets de la liste · B pour revenir"
    etat={etatPk}
    entete={entetePk}
    commande={commandePk}
    sousLigne={sousLignePk}
    fiche={fichePk}
    {selecteur}
    pret={modeDecide}
    panneau={ms.possibles && (modeDecide || barreDecidee) ? { id: ID_PANNEAU, onglet: `mods-haut-onglet-${mode}` } : undefined}
  />
{:else if mode === 'tous'}
  <!-- M2d : ce que la source annonce (demande prête, échec…) : une région permanente hors de la liste. -->
  <span class="annonce" aria-live="polite">{nx.annonce}</span>
  <ListeMods
    source={nx}
    {titre}
    {canape}
    ouverture={`${jeu}:${profil ?? ''}:tous`}
    placeholder="🔎 Chercher un mod par son nom…"
    aide="🎮 Croix pour choisir (la barre du haut et le tri aussi) · A pour choisir, trier, installer ou lire la fiche · LB / RB pour les onglets de la liste · B pour revenir"
    etat={etatNx}
    entete={enteteNx}
    commande={commandeNx}
    sousLigne={sousLigneNx}
    fiche={ficheNx}
    {selecteur}
    pret={modeDecide}
    panneau={ms.possibles && (modeDecide || barreDecidee) ? { id: ID_PANNEAU, onglet: `mods-haut-onglet-${mode}` } : undefined}
  />
{:else}
  <ListeMods
    source={ms}
    {titre}
    {canape}
    ouverture={`${jeu}:${profil ?? ''}`}
    placeholder="🔎 Chercher un mod (nom, ce qu’il fait)…"
    aide="🎮 Croix pour choisir (la barre du haut aussi : Installés, Trouver des mods, Packs) · A pour choisir, agir, déplier ou lire la fiche · LB / RB pour les onglets de la liste · B pour revenir"
    etat={etatPc}
    {outils}
    pied={passe}
    idListe="mods-pc-liste"
    {commande}
    {sousLigne}
    {fiche}
    {selecteur}
    pret={modeDecide}
    panneau={ms.possibles && (modeDecide || barreDecidee) ? { id: ID_PANNEAU, onglet: `mods-haut-onglet-${mode}` } : undefined}
  />
{/if}

<style>
  h2 {
    margin: 0;
    font-size: calc(17 * var(--u));
    overflow-wrap: anywhere;
  }
  .etat {
    display: grid;
    gap: calc(4 * var(--u));
  }
  .resume {
    font-weight: 600;
  }
  .actions {
    display: flex;
    gap: calc(6 * var(--u));
    flex-wrap: wrap;
  }
  /* MS2 : les mods proposés par Firehouse, en tête des Recommandés (jetons de la charte seulement). */
  .proposes {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(10 * var(--u)) calc(12 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    background: var(--panel);
  }
  .sous-titre {
    font-size: calc(14 * var(--u));
  }
  /* MS3c : la carte du pack conseillé (jetons de la charte seulement ; la bordure d'accent la distingue). */
  .conseille {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(10 * var(--u)) calc(12 * var(--u));
    border: 1px solid var(--line);
    border-left: calc(3 * var(--u)) solid var(--accent);
    border-radius: calc(10 * var(--u));
    background: var(--panel);
    overflow-wrap: anywhere;
  }
  .conseille.compacte {
    gap: calc(4 * var(--u));
    padding: calc(8 * var(--u)) calc(12 * var(--u));
  }
  .proposes-liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: calc(8 * var(--u));
  }
  .proposes-liste li {
    display: grid;
    gap: calc(2 * var(--u));
    padding-bottom: calc(6 * var(--u));
    border-bottom: 1px solid var(--line);
  }
  .proposes-liste li:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }
  .tete-propose {
    display: flex;
    gap: calc(8 * var(--u));
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    overflow-wrap: anywhere;
  }
  .replie {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    color: var(--dim);
  }
  /* MS2 : la section repliée du passé (Vortex, anciens téléchargements). */
  .passe {
    display: grid;
    gap: calc(6 * var(--u));
    padding-top: calc(8 * var(--u));
    border-top: 1px solid var(--line);
  }
  .ligne-nx {
    display: flex;
    gap: calc(8 * var(--u));
    align-items: center;
  }
  .ligne-nx p {
    display: flex;
    flex-wrap: wrap;
    gap: calc(4 * var(--u)) calc(10 * var(--u));
  }
  .compat {
    font-weight: 600;
    color: var(--ink);
  }
  /* MS3b : le type du mod, discret (la couleur atténuée de la charte). */
  .type-mod {
    color: var(--dim);
  }
  /* La vignette : une boîte de taille fixe (16:9), rien ne bouge quand elle arrive. */
  .vignette {
    flex: none;
    width: calc(96 * var(--u));
    height: calc(54 * var(--u));
    object-fit: cover;
    border-radius: calc(6 * var(--u));
    background: var(--bg2);
  }
  .vignette.grande {
    width: 100%;
    height: auto;
    aspect-ratio: 16 / 9;
  }
  /* M4a : le contenu d'un pack, dans l'ordre d'installation. */
  .contenu-pack {
    margin: 0;
    padding-left: calc(20 * var(--u));
    display: grid;
    gap: calc(2 * var(--u));
    overflow-wrap: anywhere;
  }
  .bilan,
  .anciens:not([hidden]) {
    display: grid;
    gap: calc(4 * var(--u));
  }
  .description {
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  /* Un paragraphe d'alerte : une bordure à gauche, aux couleurs du thème (jamais une couleur en dur). */
  .bord {
    padding: calc(6 * var(--u)) calc(10 * var(--u));
    border-left: calc(3 * var(--u)) solid var(--line);
    border-radius: calc(4 * var(--u));
  }
  .bord.err {
    border-left-color: var(--err);
    background: color-mix(in srgb, var(--err) 10%, transparent);
  }
  /* M2d : l'avertissement de pose de Firehouse (une précaution, pas une erreur). */
  .bord.alerte {
    border-left-color: var(--warn);
    background: color-mix(in srgb, var(--warn) 10%, transparent);
    overflow-wrap: anywhere;
  }
  /* Les petits boutons de la page : la cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
  /* Lu par un lecteur d'écran, jamais affiché. */
  .annonce {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  p {
    margin: 0;
  }
</style>
