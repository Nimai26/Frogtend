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
  // M5a (04/12, contrat 1.63 lot 4a) : la section « 🎯 Trainer » (BlocTrainer) — TM2 (16/12) : déplacée dans l'onglet
  // « 🎯 Triches » de la coquille (PageTriches) ; plus aucun trainer ici.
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
  // TM1 (16/12, décision de Seb : une seule page « 🎯 Triches et mods ») : cette page est EMBARQUÉE dans la coquille
  // `PageTrichesEtMods` (`/triches?jeu=…&onglet=installes|trouver|packs`), qui porte le titre, « ← Retour », Échap / B, le
  // bandeau anti-triche et la barre du haut (« 🧩 Installés · 📚 Trouver des mods · 📦 Packs · 🎯 Triches »). Elle reste
  // montée pendant ses trois onglets (états gardés, lectures paresseuses intactes) : la coquille lui donne le `mode`
  // choisi par la personne ; sa décision d'ouverture remonte par `decider`.
  // TM2 (16/12) : le lien « 🌐 Plus de mods et correctifs (PCGamingWiki) » (venu de l'ancienne section « Mods » de la page
  // Triches) est en pied de « 📚 Trouver des mods », au bureau seulement (au canapé, le navigateur passerait derrière la
  // télé), avec la copie du jeu PROPOSÉE avant de modder.
  // Contrat 1.79 (partie A, 29/12) : une fiche à PLUSIEURS jeux de Nexus (une collection : Kingdom Hearts HD 1.5+2.5
  // ReMIX) — le sélecteur « 🎮 Quel jeu de la collection ? » (`ChoixSousJeu`, le même au bureau et au canapé) en tête des
  // trois onglets, seulement à partir de deux jeux. Rien n'est deviné : sans choix gardé pour ce profil, la question seule.
  // Un autre jeu choisi : « Trouver des mods » est remis à zéro et relu pour lui, « Installés » et les Packs relus.
  // Contrat 1.79 (partie D, 30/12) : la section « 📦 Gardés par Firehouse » (`GardesFirehouse`, le même composant au
  // bureau et au canapé) en tête des Recommandés : les mods LOCAUX du jeu de Nexus affiché (le lot Kingdom Hearts de
  // Seb), relus quand ce jeu change ; une seule action à la fois sur la page.
  import { page } from '$app/state';
  import { adresseVignetteMod, api, taille, type JeuNexusPc } from '$lib/api';
  import ChoixSousJeu from './ChoixSousJeu.svelte';
  import GardesFirehouse from './GardesFirehouse.svelte';
  import { ModsLocauxJeu } from './modsLocaux.svelte';
  import { motifIncomplet, resumeAnciens } from './anciens';
  import type { ModPcVu } from './modsPc';
  import ListeMods from '$lib/contenus/ListeMods.svelte';
  import { ident, type CtxLigne } from '$lib/contenus/sourceMods';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { proposerCopieAvantMod } from './copieAvantMod';
  import { etat } from '$lib/etat.svelte';
  import { lancementImpossible, modsPcPossibles } from '$lib/ludotheque/jeu.svelte';
  import { tele } from '$lib/ludotheque/telechargements.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { tick, untrack } from 'svelte';
  import { estAffiche, type ModePc } from './pageTriches';
  import BlocModsVortex from './BlocModsVortex.svelte';
  import { blocVortexEnTete, commandePc, detailPc, estDuPasse, libelleCommandePc, libellePasse, modsSeulement, ouvertureModsPc, resumeDansLeJeu } from './modsPc';
  import { ModsPcJeu } from './modsPc.svelte';
  import { encoreOuvert, lignesRetrait, nb } from './vortex';
  import { blocsFiche, libelleCompat, mentionsNexus, raisonCompatDansFiche, REPLI_ELEMENT_PACK, sousJeuxAProposer, type ModNexusVu } from './modsNexus';
  import { ModsNexusJeu } from './modsNexus.svelte';
  import { CONSEILLE_PROVISOIRE, garderSelectionCommePack, PacksJeu } from './packs.svelte';
  import { lignePack, MOTIF_PREPARATION, TITRE_CONSEILLE, type PackLigne } from './packs';

  type Mode = ModePc;
  let {
    titre,
    mode: modeImpose = null,
    decider,
    repliAntiTriche,
  }: {
    /** Le titre du jeu (lu par la coquille). */
    titre: string;
    /** Le mode choisi par la personne (onglet de la coquille, ou `?onglet=`) ; `null` : la page décide elle-même. */
    mode?: Mode | null;
    /** La page a décidé son onglet d'ouverture (jamais par-dessus un choix de la personne). */
    decider?: (m: Mode) => void;
    /** La phrase anti-triche du savoir de « Tous les mods » (contrat 1.67), repli du bandeau de la coquille. */
    repliAntiTriche?: (t: string | null) => void;
  } = $props();
  const jeu = $derived(Number(page.url.searchParams.get('jeu')));
  const canape = $derived(page.url.pathname.startsWith('/taodbox'));
  const profil = $derived(etat.profilOuvert?.id ?? null);

  const ms = new ModsPcJeu();
  const idMotif = 'mods-pc-motif';
  /** M2c : « Tous les mods » (servis par Firehouse), ouverte au premier passage sur ce mode. */
  const nx = new ModsNexusJeu();
  const idMotifNx = 'mods-nx-motif';
  /** CL-b : la ligne « liste du JJ/MM à HHhMM » d'une liste gardée. */
  const idGardeeNx = 'mods-nx-gardee';
  let mode = $state<Mode>('mes');
  /** MS2 : l'onglet d'ouverture est décidé (après la lecture de « Installés ») ; avant : « Chargement… ». */
  let modeDecide = $state(false);
  /** MS2 : la personne a choisi un onglet elle-même : plus jamais de décision par-dessus son choix (même jeu, profil). */
  let choixFait = false;
  /** Le jeu et le profil de l'ouverture en cours (`jeu:profil`). */
  let cleOuverte = '';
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
  /** Contrat 1.79 partie D : les mods LOCAUX gardés par Firehouse pour le jeu de Nexus affiché. */
  const lx = new ModsLocauxJeu();
  lx.apres = () => {
    void ms.relire();
    if (nxOuverte) void nx.relire();
  };
  ms.autreAction = () => nx.action !== null || pk.action !== null || lx.action !== null;
  nx.autreAction = () => ms.action !== null || pk.action !== null || lx.action !== null;
  pk.autreAction = () => ms.action !== null || nx.action !== null || lx.action !== null;
  lx.autreAction = () => ms.action !== null || nx.action !== null || pk.action !== null;
  // On quitte la page : plus aucune relecture des verdicts.
  $effect(() => () => {
    nx.fermer();
    // Contrat 1.79 partie D : plus aucun plan de mod local lu en fond.
    lx.fermer();
    // MS3c : plus aucune relecture du pack conseillé en préparation.
    pk.fermer();
    // « Mes mods » : les fiches en cours de lecture s'arrêtent aussi.
    ms.fermer();
  });
  let boutonVerifier = $state<HTMLButtonElement | null>(null);
  let boutonArreter = $state<HTMLButtonElement | null>(null);
  // La lecture commence : « ⏹ Arrêter » prend la sélection (à la manette comme au clavier).
  $effect(() => {
    // Jamais dans un panneau caché de la coquille (revue TM1).
    if (ms.enLecture && boutonArreter && estAffiche(boutonArreter)) untrack(() => selectionner(boutonArreter!));
  });
  /** « 📋 Ce que le retrait de Vortex a fait » : replié d'office (✅ Seb 25/11 : le long bilan ne reste pas affiché). */
  let bilanOuvert = $state(false);

  // Un autre jeu, un autre profil, ou le jeu qui devient (ou cesse d'être) modifiable — la liste des jeux du PC arrivée,
  // un émulateur choisi : tout est relu (la liste commune remet sa vue à zéro de son côté).
  const possibles = $derived(modsPcPossibles(jeu));

  /** Seb, 08/12 : la phrase d'un jeu à anti-triche est en tête de la coquille (TM1 : au-dessus de la barre, Triches
   * compris) ; la phrase du savoir de « Tous les mods » (contrat 1.67) lui sert de repli. */
  $effect(() => {
    const t = nx.antiTricheTexte;
    untrack(() => repliAntiTriche?.(t));
  });

  $effect(() => {
    const [j, p, ok] = [jeu, profil, possibles];
    untrack(() => {
      ms.ouvrir(j, titre, ok);
      const cle = `${j}:${p ?? ''}`;
      if (cle !== cleOuverte) {
        cleOuverte = cle;
        // Contrat 1.79 : jamais la collection (ni le choix) d'un autre jeu ou d'un autre profil.
        jeuCollection = null;
        // Un autre jeu ou un autre profil : « Tous les mods » repart de zéro (jamais la liste d'un autre profil).
        nx.fermer();
        nxOuverte = false;
        // M4a : jamais les packs d'un autre profil ; relus au prochain passage.
        pkOuverte = false;
        pk.fermer();
        mode = 'mes';
        // MS2 : l'onglet d'ouverture sera décidé après la lecture.
        modeDecide = false;
        choixFait = false;
        // TM1 : un onglet choisi par la personne (ou demandé par l'adresse) vaut aussi pour ce jeu et ce profil.
        if (modeImpose) void changerMode(modeImpose, true);
      } else if (!choixFait) {
        // MS2 : le même jeu devient (ou cesse d'être) modifiable avant tout choix de la personne : la décision est
        // reprise après la relecture. Un choix de la personne n'est jamais défait (seulement « Installés » d'office si
        // le jeu n'est plus modifiable : la barre n'existe plus).
        modeDecide = false;
      }
      if (!ok) mode = 'mes';
      // CL-a (18/12) : sans onglet imposé, l'onglet d'ouverture attend « Installés » (dont `/triche`) ; « 📚 Trouver des
      // mods » commence donc à lire DÈS MAINTENANT, en fond (sa liste gardée s'affiche tout de suite s'il est choisi).
      // Jamais pour un jeu où Frogtend ne pose pas de mods ; jamais par-dessus un onglet choisi par la personne.
      if (ok && !nxOuverte && !modeImpose && !choixFait) {
        nx.ouvrir(j, titre, canape);
        nxOuverte = true;
      }
    });
  });

  // Contrat 1.79 partie D : le jeu de Nexus affiché (le sous-jeu choisi d'une collection) change, ou le jeu cesse d'être
  // modifiable, ou un autre profil s'ouvre : les mods locaux sont relus pour lui (rien sans jeu de Nexus prêt ; jamais
  // la liste d'un autre profil, vidée aussitôt).
  $effect(() => {
    const [j, d, ok, p] = [jeu, nx.domaine, possibles, profil];
    untrack(() => void lx.ouvrir(j, ok ? d : null, p));
  });

  /** Contrat 1.79 : le dernier jeu de Nexus lu pour ce jeu et ce profil (« Trouver des mods » ou les Packs) : il garde le
   * sélecteur de la collection à l'écran pendant une relecture (jamais un bouton qui disparaît sous la sélection). */
  let jeuCollection = $state<JeuNexusPc | null>(null);
  // Deux effets (le dernier lu l'emporte) : un jeu de Nexus resté d'une ouverture d'avant ne revient jamais (il ne change
  // plus, donc ne réécrit rien).
  $effect(() => {
    const j = nx.jeu;
    if (j) untrack(() => (jeuCollection = j));
  });
  $effect(() => {
    const j = pk.jeuNexus;
    if (j) untrack(() => (jeuCollection = j));
  });
  const sousJeux = $derived(sousJeuxAProposer(jeuCollection));
  /** Un autre jeu de la collection est en train d'être retenu. */
  let sousJeuEnCours = $state(false);
  const occupeSousJeu = $derived(sousJeuEnCours || ms.bloque || nx.bloque || pk.bloque || lx.action !== null);
  /** L'aide de la manette (canapé) : le sélecteur s'y ajoute quand il est là. */
  const aideSousJeu = $derived(sousJeux.length ? ' · Croix puis A pour choisir le jeu de la collection' : '');

  /** 🎮 Un autre jeu de la collection : gardé par le cœur pour ce profil ; « Trouver des mods » est remis à zéro et relu
   * pour lui, « Installés » et les Packs sont relus ; la sélection reste sur son bouton (jamais dans le vide). */
  async function choisirSousJeu(d: string) {
    if (occupeSousJeu) return;
    sousJeuEnCours = true;
    try {
      let j: JeuNexusPc | null = null;
      if (nxOuverte && nx.sousJeux.length) j = await nx.choisirSousJeu(d);
      else {
        try {
          j = await api.modsPcJeuNexus(jeu, d, null);
        } catch (e) {
          toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
        }
        if (j && nxOuverte) nx.ouvrir(jeu, titre, canape, j);
      }
      if (!j) return;
      jeuCollection = j;
      if (pkOuverte) pk.ouvrir(jeu, titre, null, j);
      void ms.relire();
    } finally {
      sousJeuEnCours = false;
    }
    await tick();
    const b = document.querySelector<HTMLElement>(`[data-sous-jeu="${d}"]`);
    if (b && estAffiche(b)) selectionner(b);
  }

  // TM1 : la personne a choisi un des trois onglets dans la barre de la coquille (ou l'adresse l'a demandé) : c'est son
  // choix, jamais défait par une décision de la page.
  $effect(() => {
    const m = modeImpose;
    if (m) untrack(() => void changerMode(m, true));
  });

  // MS2 : l'onglet d'ouverture, UNE fois par jeu et profil, après la lecture de « Installés » (et la liste des jeux du
  // PC lue : avant, rien n'est affirmé sur le jeu).
  $effect(() => {
    if (modeDecide || !ms.charge || (!ms.possibles && !tele.charge)) return;
    untrack(() => {
      modeDecide = true;
      // TM1 : un choix de la personne (onglet de la coquille, `?onglet=`) n'est jamais défait.
      if (choixFait) return;
      const m = ouvertureModsPc({
        possibles: ms.possibles,
        urgence: blocVortexEnTete(ms.vortex),
        erreurPoses: ms.erreurPoses,
        proposes: ms.proposes,
        poses: ms.poses.length,
        remis: ms.vortex?.remis?.length ?? 0,
      });
      if (m !== mode) void changerMode(m, false);
      decider?.(m);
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

  /** Un onglet de la barre du haut : la liste change (le focus, lui, est l'affaire de la coquille : il reste sur l'onglet
   * choisi par la personne) ; `parLaPersonne` faux : l'onglet d'ouverture décidé par la page (aucune sélection posée ici :
   * la liste la pose sur sa première ligne au canapé). */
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
    mode = m;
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
      document.querySelector<HTMLElement>('[role="tab"][data-tm="trouver"]');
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

  // Une partie finie : tout est relu (le jeu a pu changer). Une valeur simple (leçon 28/10).
  const partieEnCours = $derived(lancementImpossible());
  let partieAvant = false;
  $effect(() => {
    const p = partieEnCours;
    if (partieAvant && !p)
      untrack(() => {
        void ms.relire();
        if (nxOuverte) void nx.relire();
        if (pkOuverte) void pk.relire();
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

  /** TM2 : « 🌐 Plus de mods et correctifs (PCGamingWiki) » — au bureau seulement ; une copie du jeu PROPOSÉE d'abord
   * (pas obligatoire, avec un avertissement), puis la page dans le navigateur. */
  /** Revue TM2 : la proposition de copie (puis l'ouverture) en route : un second appui ne relance rien. */
  let pageEnRoute = $state(false);
  async function ouvrirPageMods() {
    const u = ms.pageMods;
    if (pageEnRoute || canape || !u || !/^https?:\/\//.test(u)) return;
    pageEnRoute = true;
    try {
      if (!(await proposerCopieAvantMod(jeu))) return;
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      await openUrl(u);
    } catch (e) {
      toast(`Impossible d’ouvrir la page : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      pageEnRoute = false;
    }
  }

  /** « 🔁 C'est fait, revérifier » (Vortex fermé) : tout est relu ; s'il bloque encore, c'est dit. */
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
    <!-- Une commande grisée (partie en cours, retrait interrompu) désigne son motif, toujours présent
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

{#snippet etatPc()}
  <section class="etat" aria-label="Où en sont les mods">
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

{#snippet carteConseille(compacte: boolean)}
  <!-- MS3c : le pack conseillé, adapté à la copie. Hors ligne : en tête des Packs seulement (bouton grisé, motif en tête). -->
  {#if pk.carte && !(compacte && pk.horsLigne)}
    {@const c = pk.carte}
    <!-- Hors ligne ou liste gardée pas encore relue d'abord : dans les Packs, le motif de la page ; dans « Trouver des
         mods » (lot CL, U1 : le motif des Packs n'y existe pas), celui de la carte ; puis la préparation. -->
    {@const motif = pk.horsLigne || pk.provisoire ? (compacte ? 'pack-conseille-attente' : idMotifPk) : c.etat === 'en_preparation' ? 'pack-conseille-motif' : undefined}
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
          aria-disabled={c.etat === 'en_preparation' || pk.sansAction || pk.bloque ? 'true' : undefined}
          onclick={() => {
            // Lot CL (U5) : grisé mais focalisable (la manette ne le saute pas) ; le geste est refusé ici et par la source.
            if (c.etat === 'en_preparation' || pk.sansAction || pk.bloque) return;
            void pk.installerConseille(() => document.querySelector<HTMLElement>('[data-conseille-installer]'));
          }}>⭐ Installer le pack conseillé</button
        >
      </div>
      <!-- Dans « Trouver des mods » (compacte, jamais hors ligne) : sa propre ligne ; dans les Packs, celle de la page. -->
      {#if compacte && pk.provisoire}<p class="muted" id="pack-conseille-attente">{CONSEILLE_PROVISOIRE}</p>
      {:else if c.etat === 'en_preparation'}<p class="muted" id="pack-conseille-motif">{MOTIF_PREPARATION}</p>{/if}
    </section>
  {/if}
{/snippet}

{#snippet entetePk()}
  {@render carteConseille(false)}
{/snippet}

{#snippet enteteNx()}
  <!-- MS2 (revue interface) : en tête de « Trouver des mods », HORS du bloc d'état de Nexus : les mods proposés par
       Firehouse restent visibles pendant que Nexus charge ou s'il échoue (ils n'en dépendent pas). -->
  {#if nx.onglet === 'recommandes'}{@render carteConseille(true)}{/if}
  {@render proposesFirehouse()}
  {#if nx.onglet === 'recommandes'}<GardesFirehouse {lx} />{/if}
{/snippet}

{#snippet piedNx()}
  <!-- TM2 : la page « mods et correctifs » du jeu (PCGamingWiki…), en pied de « Trouver des mods », au bureau seulement. -->
  {#if !canape && ms.pageMods}
    <div class="actions pied-nx"><button class="btn petit" data-action="page-mods" aria-disabled={pageEnRoute} onclick={ouvrirPageMods}>🌐 Plus de mods et correctifs (PCGamingWiki)</button></div>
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
    aria-describedby={!x.pose && nx.motifSansPose ? idMotifNx : !x.pose && nx.ligneEtat ? idGardeeNx : !x.pose && nx.desactivee(x) ? ident('etat', x) : undefined}
    aria-disabled={nx.desactivee(x) ? 'true' : undefined}
    onclick={() => {
      // Lot CL (U5) : grisé mais focalisable (la manette ne le saute pas) ; refusé ici (et par `agir`).
      if (nx.desactivee(x)) return;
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
      <!-- CL-b : la liste gardée pour ce profil, affichée avant sa relecture : sa date (discrète) ; hors ligne, qu'on ne
           peut pas installer ; avant le retour du savoir, que Frogtend vérifie comment poser (lot CL, U5). Les
           « Installer » grisés désignent cette ligne. U3 : le paragraphe est TOUJOURS là (sa hauteur réservée, sa région
           annoncée montée une fois) : seul son texte change, la liste ne saute pas. -->
      <p class="muted ligne-reservee" id={idGardeeNx} role="status">{nx.ligneEtat ?? ''}</p>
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
      <!-- Contrat 1.79 : une collection change de jeu par le sélecteur en tête, jamais par ce bouton. -->
      {#if !sousJeux.length}
        <div class="actions"><button class="btn petit" onclick={() => nx.choisirJeu(true)} disabled={nx.bloque}>🔁 Changer de jeu Nexus</button></div>
      {/if}
    {/if}
  </section>
{/snippet}

{#snippet selecteurSousJeu()}
  <!-- Contrat 1.79 : le jeu de la collection, en tête des trois onglets (bureau et canapé : le même composant). -->
  {#if sousJeux.length}
    <ChoixSousJeu entrees={sousJeux} choisi={jeuCollection?.sous_jeu ?? null} {titre} occupe={occupeSousJeu} onchoisir={(d) => void choisirSousJeu(d)} />
  {/if}
{/snippet}

{#snippet commandePk(x: PackLigne, c: CtxLigne<PackLigne>)}
  <!-- M4a : installer le pack (accord unique d'abord) ; grisé hors ligne ou pendant une action (motif en tête).
       Seb (31/12) : un pack qui en complète un autre porte « 📦 Installer les deux » SUR SA LIGNE (il ne le trouvait pas
       dans le panneau de droite) ; « Installer ce pack seul » reste dans sa fiche. Un seul bouton par ligne : la
       navigation au clavier et à la manette ne change pas. -->
  {@const base = pk.packComplete(x)}
  <button
    class="btn petit"
    data-commande
    data-sorte="commande"
    data-les-deux={base ? x.cle : undefined}
    tabindex={c.tab(x, 'commande')}
    aria-label={base ? `📦 Installer les deux : « ${x.nom} » et « ${base.nom} »` : `📦 Installer ce pack : ${x.nom}`}
    aria-describedby={pk.ligneListe ? idMotifPk : undefined}
    aria-disabled={pk.bloque || pk.sansAction ? 'true' : undefined}
    onclick={() => {
      // Lot CL (U5) : grisé mais focalisable (la manette ne le saute pas) ; refusé ici (et par la source).
      if (pk.bloque || pk.sansAction) return;
      c.garder([x.cle]);
      void (base ? pk.installerLesDeux(x) : pk.installer(x));
    }}
    onfocus={() => c.surFocus(x, 'commande')}
    onkeydown={(e) => c.surTouche(e, x, 'commande')}>{base ? '📦 Installer les deux' : '📦 Installer ce pack'}</button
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
  {#if pk.packComplete(x)}<p class="muted">📦 Il complète « {pk.packComplete(x)?.nom} » : « Installer les deux », sur sa ligne, pose les deux packs avec un seul accord.</p>{/if}
  <div class="actions" role="group" aria-label={`Ce que tu peux faire du pack « ${x.nom} »`}>
    <!-- Un seul bouton, dont le libellé change : le focus ne se perd jamais. -->
    <button class="btn petit" data-contenu={x.cle} aria-expanded={!!pk.contenus[x.pack.id]} onclick={() => {
        if (!(pk.bloque || (pk.sansAction && !pk.contenus[x.pack.id]))) void basculerContenu(x);
      }}
      aria-disabled={pk.bloque || (pk.sansAction && !pk.contenus[x.pack.id]) ? 'true' : undefined}
      aria-describedby={pk.sansAction && pk.ligneListe ? idMotifPk : undefined}
      >📋 {pk.contenus[x.pack.id] ? 'Masquer le contenu' : 'Voir ce qu’il contient'}</button
    >
    <!-- Besoin 97 (Seb, 30/12) : un pack qui en complète un autre (« ⭐ Conseillé (admins) » → « ⭐ Conseillé ») s'installe
         AVEC lui, en un plan commun et UN accord ; chaque conflit entre eux est demandé (même bouton au canapé). -->
    {#if pk.packComplete(x)}
      <!-- Seb (31/12) : « Installer les deux » est sur la ligne du pack ; ici, l'installer SEUL. -->
      <button
        class="btn petit"
        data-seul={x.cle}
        aria-label={`📦 Installer ce pack seul : ${x.nom}`}
        onclick={() => {
          if (pk.bloque || pk.sansAction) return;
          c.garder([x.cle]);
          void pk.installer(x);
        }}
        aria-disabled={pk.bloque || pk.sansAction ? 'true' : undefined}
        aria-describedby={pk.sansAction && pk.ligneListe ? idMotifPk : undefined}>📦 Installer ce pack seul</button
      >
    {/if}
    {#if !x.pack.a_moi}
      <button
        class="btn petit"
        onclick={() => {
          if (pk.bloque || pk.sansAction) return;
          c.garder([x.cle]);
          void pk.copier(x);
        }}
        aria-disabled={pk.bloque || pk.sansAction ? 'true' : undefined}
        aria-describedby={pk.sansAction && pk.ligneListe ? idMotifPk : undefined}>📋 Copier dans mes packs</button
      >
    {:else}
      {#if !canape}
        <!-- Renommer demande un champ de texte : au bureau seulement (au canapé, le bouton n'est pas proposé). -->
        <button
          class="btn petit"
          onclick={() => {
            if (pk.bloque || pk.sansAction) return;
            c.garder([x.cle]);
            void pk.renommer(x);
          }}
          aria-disabled={pk.bloque || pk.sansAction ? 'true' : undefined}
          aria-describedby={pk.sansAction && pk.ligneListe ? idMotifPk : undefined}>✏ Renommer</button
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
          if (pk.bloque || pk.sansAction) return;
          c.garder([x.cle]);
          void partager(x);
        }}
        aria-disabled={pk.bloque || pk.sansAction ? 'true' : undefined}
        aria-describedby={pk.sansAction && pk.ligneListe ? idMotifPk : undefined}>{partage ? '🔒 Ne plus partager' : '👪 Partager avec la famille'}</button
      >
      {#if x.pack.auteur.sorte === 'personne'}
        <button
          class="btn petit danger"
          onclick={() => {
            if (pk.bloque || pk.sansAction) return;
            c.garder([x.cle]);
            void pk.supprimer(x);
          }}
          aria-disabled={pk.bloque || pk.sansAction ? 'true' : undefined}
          aria-describedby={pk.sansAction && pk.ligneListe ? idMotifPk : undefined}>🗑 Supprimer</button
        >
      {/if}
    {/if}
  </div>
{/snippet}

{#snippet etatPk()}
  <section class="etat" aria-label="Les packs de mods de ce jeu">
    <p class="resume">📦 Les packs de mods de ce jeu : choisis-en un, Frogtend installe tout ce qu’il faut.</p>
    <!-- Lot CL (U3) : TOUJOURS là (hauteur réservée, région annoncée montée une fois) : seul son texte (et son cadre hors
         ligne) change ; la liste ne saute pas. Hors ligne, gardée pendant sa relecture, ou gardée après un refus. -->
    <p class={pk.horsLigne ? 'bord alerte ligne-reservee' : 'muted ligne-reservee'} id={idMotifPk} role="status">{pk.ligneListe ?? ''}</p>
    {#if pk.erreur && pk.packs.length && !pk.provisoire}<p class="bord err">⚠ {pk.erreur}</p>{/if}
    <p class="muted">Un pack, c’est une liste de mods et d’outils gardée avec un nom. Avant d’installer, Frogtend dit tout ce qu’il va faire, avec la taille et la durée, et ne demande qu’un seul oui, sauf si un mod propose des options à choisir une fois.</p>
    {#if canape}<p class="muted">✏ Pour renommer un de tes packs, passe par l’écran du PC (il faut un clavier).</p>{/if}
  </section>
{/snippet}

{#if mode === 'packs'}
  <!-- Ce que la source annonce (copié, partagé…) : une région permanente hors de la liste (toujours rendue). -->
  <span class="annonce" aria-live="polite">{pk.annonce}</span>
  <ListeMods
    source={pk}
    {canape}
    ouverture={`${jeu}:${profil ?? ''}:packs`}
    placeholder="🔎 Chercher un pack (nom, auteur)…"
    aide={`🎮 LB / RB pour la barre du haut (Installés, Trouver des mods, Packs, Triches) · Croix pour choisir (les sortes de packs aussi) · A pour choisir, installer ou voir le pack${aideSousJeu} · B pour revenir`}
    selecteur={selecteurSousJeu}
    etat={etatPk}
    entete={entetePk}
    commande={commandePk}
    sousLigne={sousLignePk}
    fiche={fichePk}
    pret={modeDecide}
  />
{:else if mode === 'tous'}
  <!-- M2d : ce que la source annonce (demande prête, échec…) : une région permanente hors de la liste. -->
  <span class="annonce" aria-live="polite">{nx.annonce}</span>
  <ListeMods
    source={nx}
    {canape}
    ouverture={`${jeu}:${profil ?? ''}:tous`}
    placeholder="🔎 Chercher un mod par son nom…"
    aide={`🎮 LB / RB pour la barre du haut (Installés, Trouver des mods, Packs, Triches) · Croix pour choisir (les sortes de mods et le tri aussi, les mods gardés par Firehouse compris) · A pour choisir, trier, installer ou lire la fiche${aideSousJeu} · B pour revenir`}
    selecteur={selecteurSousJeu}
    etat={etatNx}
    entete={enteteNx}
    pied={piedNx}
    commande={commandeNx}
    sousLigne={sousLigneNx}
    fiche={ficheNx}
    pret={modeDecide}
  />
{:else}
  <ListeMods
    source={ms}
    {canape}
    ouverture={`${jeu}:${profil ?? ''}`}
    placeholder="🔎 Chercher un mod (nom, ce qu’il fait)…"
    aide={`🎮 LB / RB pour la barre du haut (${possibles ? 'Installés, Trouver des mods, Packs, Triches' : 'Installés, Triches'}) · Croix pour choisir (les sortes de mods aussi) · A pour choisir, agir, déplier ou lire la fiche${possibles ? aideSousJeu : ''} · B pour revenir`}
    selecteur={possibles ? selecteurSousJeu : undefined}
    etat={etatPc}
    {outils}
    pied={passe}
    idListe="mods-pc-liste"
    {commande}
    {sousLigne}
    {fiche}
    pret={modeDecide}
  />
{/if}

<style>
  /* Lot CL (U3) : une ligne d'état qui reste à sa place, vide ou non (la liste en dessous ne saute pas). */
  .ligne-reservee {
    min-height: 1lh;
  }
  /* Lot CL : l'onglet « 📚 Tous » garde sa largeur quand son nombre arrive (« 📚 Tous » puis « 📚 Tous (1 234) »). */
  :global([role='tab'][data-onglet='tous']) {
    min-width: calc(130 * var(--u));
  }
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
