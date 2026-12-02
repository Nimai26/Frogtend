<script lang="ts" module>
  /** Le refus du jeton a-t-il déjà été dit par un toast ? (Commun à toutes les listes : un aller-retour Tout → Serveurs
   * ne le redit pas. Oublié à la première lecture réussie.) */
  let jetonRefuseDit = false;
</script>

<script lang="ts">
  // 🕹 La liste des serveurs de jeux (contrat 1.56, SV1 « Voir »), au bureau et au canapé : lue à l'ouverture, puis
  // relevée toutes les 60 s tant que la page est visible (20 s pendant un démarrage, 5 min au plus), le délai doublant
  // après un échec (plafond 5 min) ; rien quand la page est cachée ; pendant une partie, une seule lecture si rien
  // n'est encore montré, puis plus aucun relevé (la page le dit). Les données restent montrées
  // pendant une relecture (jamais un « Chargement… » qui remplace tout). 401 : dit une fois, plus aucun relevé.
  import { onDestroy, onMount } from 'svelte';
  import { api, estErreurCoeur } from '$lib/api';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { partie } from '$lib/ludotheque/jeu.svelte';
  import { partieServeur } from './partie-serveur.svelte';
  import { etat } from '$lib/etat.svelte';
  import CarteServeur from './CarteServeur.svelte';
  import ReglageRangement from './ReglageRangement.svelte';
  import { brancherListe, listeLue } from './pilotage.svelte';
  import { etatAffiche, prochainReleve, RELEVE, type LectureServeurs } from './serveurs';

  let { canape = false }: { canape?: boolean } = $props();

  let lecture = $state<LectureServeurs | null>(null);
  /** Le motif à dire quand il n'y a rien à montrer (404, refus…). */
  let erreur = $state<string | null>(null);
  let erreurRelecture = $state(false);
  let maintenant = $state(Date.now());
  let echecs = 0;
  let rapideDepuis: number | null = null;
  let minuteur: ReturnType<typeof setTimeout> | undefined;
  let arrete = false;
  let detruit = false;
  let enCours = false;
  /** SV2 : une relecture demandée (après un geste) pendant un relevé déjà en cours : refaite juste après. */
  let aRelire = false;
  /** SV2 : après un démarrage lancé, le relevé rapide (20 s) est forcé jusqu'à cette heure (ms). */
  let rapideForceJusqua = 0;
  /** Le profil qui a lu la liste montrée (les gestes partent en son nom ; le cœur refuse si un autre est ouvert). */
  let profilLu = $state<string | null>(null);

  const ligneEtat = $derived(etatAffiche(lecture, erreurRelecture, maintenant));
  /** L'état montré est ancien (hors ligne, relecture ratée) : l'heure où il a été vu, sinon `null`. */
  const vuLe = $derived(lecture && (lecture.etat !== 'ok' || erreurRelecture) ? lecture.vue_le : null);

  /** Page cachée : jamais de lecture, même au montage. Pendant une partie : aucun relevé quand une liste est déjà
   * montrée ; sinon UNE lecture (01/12 : montée pendant une partie, la liste restait « Lecture des serveurs… » pour
   * toujours). */
  function enPause() {
    if (typeof document !== 'undefined' && document.hidden) return true;
    return enPartie() && lecture !== null;
  }
  /** Une partie suivie : celle d'un jeu, ou (SV5) celle d'un serveur (Minecraft lancé en place). */
  function enPartie() {
    return partie.enJeu !== null || partieServeur.cle !== null;
  }
  /** Pendant une partie, la liste montrée n'est plus relevée : on le dit. */
  const figeeParLaPartie = $derived(enPartie() && lecture !== null);

  function planifier() {
    clearTimeout(minuteur);
    if (detruit || arrete) return;
    const p = prochainReleve({
      demarrage: (lecture?.serveurs.some((s) => s.statut === 'demarre') ?? false) || Date.now() < rapideForceJusqua,
      echecs,
      rapideDepuis,
      maintenant: Date.now(),
    });
    rapideDepuis = p.rapideDepuis;
    minuteur = setTimeout(relever, p.delai);
  }

  async function relever() {
    if (enCours) return;
    if (detruit || arrete) {
      resoudreAttentes();
      return;
    }
    // Page cachée, ou partie en cours avec une liste déjà montrée : aucun relevé ; on regarde de nouveau plus tard.
    if (enPause()) {
      clearTimeout(minuteur);
      minuteur = setTimeout(relever, RELEVE.normal);
      resoudreAttentes();
      return;
    }
    enCours = true;
    const profil = etat.profilOuvert?.id ?? null;
    /** SV3 : une VRAIE lecture (état du jour) a-t-elle eu lieu dans ce relevé ? */
    let lu = false;
    try {
      const l = await api.serveursLister();
      if (detruit) return;
      maintenant = Date.now();
      if (l.etat === 'ok') {
        lu = true;
        listeLue();
        jetonRefuseDit = false;
        echecs = 0;
        erreurRelecture = false;
        erreur = null;
        lecture = l;
        profilLu = profil;
      } else {
        echecs++;
        // Une liste fraîche déjà montrée (avec ce qui ne se garde pas sur le disque) reste, marquée « il y a N min ».
        if (lecture?.etat === 'ok') erreurRelecture = true;
        else {
          lecture = l;
          erreur = null;
          profilLu = profil;
        }
      }
    } catch (e) {
      if (detruit) return;
      maintenant = Date.now();
      // Le profil ou son jeton a changé pendant la lecture : rien de ce qui était montré ne reste.
      if (estErreurCoeur(e) && e.sorte === 'perimee') {
        lecture = null;
        profilLu = null;
        erreurRelecture = false;
        return;
      }
      if (estErreurCoeur(e) && e.sorte === 'jeton_refuse') {
        // Règle du jeton : dit une fois, aucun relevé de plus. Sans carte à l'écran, le motif s'écrit dans la page (pas
        // de toast en plus) ; avec des cartes, un seul toast.
        arrete = true;
        if (lecture && !jetonRefuseDit) toast(`⛔ ${e.motif}`, 'erreur');
        jetonRefuseDit = true;
      }
      echecs++;
      if (lecture) erreurRelecture = true;
      else erreur = motifDuRefus(e);
    } finally {
      enCours = false;
      // Un geste a demandé une relecture pendant ce relevé : refaite tout de suite (l'état d'avant le geste vient
      // d'être lu).
      if (aRelire && !detruit && !arrete) {
        aRelire = false;
        clearTimeout(minuteur);
        queueMicrotask(relever);
      } else {
        planifier();
        // La liste relue est à l'écran : les gestes qui l'attendaient rendent leurs boutons.
        resoudreAttentes(lu);
      }
    }
  }

  /** SV2 : après un geste, relire la liste aussitôt (`demarrage` : forcer le relevé rapide de 20 s, 5 min au plus). Un
   * relevé déjà en cours : la relecture est refaite juste après. La promesse rend VRAI si une vraie lecture a eu lieu
   * (faux : liste en pause — page cachée, partie en cours —, arrêtée ou détruite). */
  function relireApresGeste(o: { demarrage?: boolean } = {}): Promise<boolean> {
    if (detruit || arrete) return Promise.resolve(false);
    if (o.demarrage) {
      rapideForceJusqua = Date.now() + RELEVE.rapideMax;
      rapideDepuis = null;
    }
    const fin = new Promise<boolean>((r) => attentes.push(r));
    if (enCours) aRelire = true;
    else {
      clearTimeout(minuteur);
      relever();
    }
    return fin;
  }

  /** Les gestes qui attendent la fin d'un relevé (voir `relireApresGeste`). */
  let attentes: ((lu: boolean) => void)[] = [];
  function resoudreAttentes(lu = false) {
    const a = attentes;
    attentes = [];
    for (const r of a) r(lu);
  }

  /** SV2 : un 401 sur une action — le même traitement que la liste : plus aucun relevé, dit une fois ; l'état montré
   * devient ancien (plus aucun bouton). */
  function jetonRefuseSurAction(motif: string) {
    arrete = true;
    clearTimeout(minuteur);
    if (!jetonRefuseDit) toast(`⛔ ${motif}`, 'erreur');
    jetonRefuseDit = true;
    if (lecture) erreurRelecture = true;
    resoudreAttentes();
  }

  function surVisibilite() {
    // Après des échecs, le délai qui double est gardé (jamais une relecture à chaque retour sur la page).
    if (!document.hidden && !arrete && !detruit && echecs === 0) {
      clearTimeout(minuteur);
      relever();
    }
  }

  // SV3 : un geste de pilotage (qui survit à la vue) relit la liste montée et lui confie un 401.
  let debrancher: (() => void) | null = null;
  onMount(() => {
    document.addEventListener('visibilitychange', surVisibilite);
    debrancher = brancherListe({ relire: relireApresGeste, jetonRefuse: jetonRefuseSurAction });
    relever();
  });
  onDestroy(() => {
    detruit = true;
    debrancher?.();
    clearTimeout(minuteur);
    resoudreAttentes();
    if (typeof document !== 'undefined') document.removeEventListener('visibilitychange', surVisibilite);
  });
</script>

<section class="serveurs" class:canape aria-label="Serveurs de jeux">
  {#if ligneEtat}<p class="ligne-etat" role="status">{ligneEtat}</p>{/if}
  {#if figeeParLaPartie}<p class="ligne-etat fige" role="status">Pendant ta partie, la liste n’est pas remise à jour.</p>{/if}
  {#if lecture === null && erreur === null}
    <p class="muted">Lecture des serveurs…</p>
  {:else if lecture === null}
    <p class="vide">{erreur}</p>
  {:else if lecture.serveurs.length === 0 && lecture.etat === 'ok'}
    <p class="vide">Aucun serveur de jeux pour l’instant.</p>
  {:else}
    <div class="grille">
      {#each lecture.serveurs as s (s.cle)}
        <CarteServeur serveur={s} {canape} {maintenant} {vuLe} profil={profilLu} relire={relireApresGeste} jetonRefuse={jetonRefuseSurAction} />
      {/each}
    </div>
  {/if}
  <!-- SV7 : au canapé, « ne plus me proposer de ranger » se réactive ici, à la manette (règle « réglages au canapé ») ;
       rien n'apparaît tant que rien n'a été refusé. -->
  {#if canape}<ReglageRangement canape />{/if}
</section>

<style>
  .serveurs {
    display: grid;
    gap: calc(12 * var(--u));
    align-content: start;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(300 * var(--u)), 1fr));
    gap: calc(16 * var(--u));
    align-items: start;
  }
  .canape .grille {
    grid-template-columns: repeat(auto-fill, minmax(calc(380 * var(--u)), 1fr));
  }
  .ligne-etat,
  .vide {
    margin: 0;
  }
  .vide,
  .fige {
    color: var(--dim);
  }
</style>
