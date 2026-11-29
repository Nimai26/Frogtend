<script lang="ts" module>
  /** Le refus du jeton a-t-il déjà été dit par un toast ? (Commun à toutes les listes : un aller-retour Tout → Serveurs
   * ne le redit pas. Oublié à la première lecture réussie.) */
  let jetonRefuseDit = false;
</script>

<script lang="ts">
  // 🕹 La liste des serveurs de jeux (contrat 1.56, SV1 « Voir »), au bureau et au canapé : lue à l'ouverture, puis
  // relevée toutes les 60 s tant que la page est visible (20 s pendant un démarrage, 5 min au plus), le délai doublant
  // après un échec (plafond 5 min) ; rien quand la page est cachée ou pendant une partie. Les données restent montrées
  // pendant une relecture (jamais un « Chargement… » qui remplace tout). 401 : dit une fois, plus aucun relevé.
  import { onDestroy, onMount } from 'svelte';
  import { api, estErreurCoeur } from '$lib/api';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { partie } from '$lib/ludotheque/jeu.svelte';
  import CarteServeur from './CarteServeur.svelte';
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

  const ligneEtat = $derived(etatAffiche(lecture, erreurRelecture, maintenant));
  /** L'état montré est ancien (hors ligne, relecture ratée) : l'heure où il a été vu, sinon `null`. */
  const vuLe = $derived(lecture && (lecture.etat !== 'ok' || erreurRelecture) ? lecture.vue_le : null);

  function enPause() {
    return (typeof document !== 'undefined' && document.hidden) || partie.enJeu !== null;
  }

  function planifier() {
    clearTimeout(minuteur);
    if (detruit || arrete) return;
    const p = prochainReleve({
      demarrage: lecture?.serveurs.some((s) => s.statut === 'demarre') ?? false,
      echecs,
      rapideDepuis,
      maintenant: Date.now(),
    });
    rapideDepuis = p.rapideDepuis;
    minuteur = setTimeout(relever, p.delai);
  }

  async function relever() {
    if (detruit || arrete || enCours) return;
    // Page cachée ou partie en cours : aucun relevé ; on regarde de nouveau plus tard.
    if (enPause()) {
      clearTimeout(minuteur);
      minuteur = setTimeout(relever, RELEVE.normal);
      return;
    }
    enCours = true;
    try {
      const l = await api.serveursLister();
      if (detruit) return;
      maintenant = Date.now();
      if (l.etat === 'ok') {
        jetonRefuseDit = false;
        echecs = 0;
        erreurRelecture = false;
        erreur = null;
        lecture = l;
      } else {
        echecs++;
        // Une liste fraîche déjà montrée (avec ce qui ne se garde pas sur le disque) reste, marquée « il y a N min ».
        if (lecture?.etat === 'ok') erreurRelecture = true;
        else {
          lecture = l;
          erreur = null;
        }
      }
    } catch (e) {
      if (detruit) return;
      maintenant = Date.now();
      // Le profil ou son jeton a changé pendant la lecture : rien de ce qui était montré ne reste.
      if (estErreurCoeur(e) && e.sorte === 'perimee') {
        lecture = null;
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
      planifier();
    }
  }

  function surVisibilite() {
    // Après des échecs, le délai qui double est gardé (jamais une relecture à chaque retour sur la page).
    if (!document.hidden && !arrete && !detruit && echecs === 0) {
      clearTimeout(minuteur);
      relever();
    }
  }

  onMount(() => {
    document.addEventListener('visibilitychange', surVisibilite);
    relever();
  });
  onDestroy(() => {
    detruit = true;
    clearTimeout(minuteur);
    if (typeof document !== 'undefined') document.removeEventListener('visibilitychange', surVisibilite);
  });
</script>

<section class="serveurs" class:canape aria-label="Serveurs de jeux">
  {#if ligneEtat}<p class="ligne-etat" role="status">{ligneEtat}</p>{/if}
  {#if lecture === null && erreur === null}
    <p class="muted">Lecture des serveurs…</p>
  {:else if lecture === null}
    <p class="vide">{erreur}</p>
  {:else if lecture.serveurs.length === 0 && lecture.etat === 'ok'}
    <p class="vide">Aucun serveur de jeux pour l’instant.</p>
  {:else}
    <div class="grille">
      {#each lecture.serveurs as s (s.cle)}
        <CarteServeur serveur={s} {canape} {maintenant} {vuLe} />
      {/each}
    </div>
  {/if}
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
  .vide {
    color: var(--dim);
  }
</style>
