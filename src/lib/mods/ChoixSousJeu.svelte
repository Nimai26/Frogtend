<script lang="ts">
  // 🎮 Contrat 1.79 (partie A) : le choix du jeu d'une COLLECTION (une fiche à plusieurs jeux de Nexus : Kingdom Hearts
  // HD 1.5+2.5 ReMIX = quatre jeux, chacun ses mods), en tête de la page des mods d'un jeu PC — le MÊME composant au
  // bureau et au canapé. Une rangée de boutons (`aria-pressed`) ; rien n'est deviné : sans choix gardé pour ce profil,
  // aucun n'est enfoncé et la page ne montre que la question. À la manette : la croix va d'un jeu à l'autre, A choisit
  // (aucun écouteur de B ici : le retour reste celui de la coquille). Un jeu que Firehouse prépare encore est grisé
  // (`aria-disabled`, jamais `disabled` : la manette ne le saute pas) et désigne sa phrase.
  import type { EntreeCollectionPc } from '$lib/api';
  import { EXPLICATION_SOUS_JEU, libelleSousJeu, QUESTION_SOUS_JEU, SOUS_JEU_EN_PREPARATION, sousJeuIndisponible } from './modsNexus';

  let {
    entrees,
    choisi,
    titre,
    occupe = false,
    onchoisir,
  }: {
    /** Les jeux de la collection, dans l'ordre servi (le principal en premier) : deux au moins. */
    entrees: EntreeCollectionPc[];
    /** Le jeu choisi par ce profil (`null` : pas encore choisi). */
    choisi: string | null;
    /** Le titre de la fiche (le repli d'un jeu sans sous-titre). */
    titre: string;
    /** Une action en cours sur la page (installation, partie…) : rien ne change. */
    occupe?: boolean;
    onchoisir: (domaine: string, nom: string) => void;
  } = $props();

  /** Des `id` propres à CE sélecteur (jamais deux fois le même dans la page, même si deux sont montés). */
  const uid = $props.id();

  /** Le premier jeu choisissable reçoit la sélection d'ouverture au canapé tant que rien n'est choisi. */
  const premier = $derived(choisi ? null : (entrees.find((e) => !sousJeuIndisponible(e))?.domaine ?? null));
</script>

<section class="sous-jeux" aria-labelledby={`${uid}-question`}>
  <h2 class="question" id={`${uid}-question`}>{QUESTION_SOUS_JEU}</h2>
  <p class="muted">{EXPLICATION_SOUS_JEU}</p>
  <div class="choix" role="group" aria-labelledby={`${uid}-question`}>
    {#each entrees as e, i (e.domaine)}
      {@const indispo = sousJeuIndisponible(e)}
      {@const nom = libelleSousJeu(e, i, titre)}
      <button
        class="btn petit"
        class:primary={choisi === e.domaine}
        data-sous-jeu={e.domaine}
        data-focus-premier={premier === e.domaine ? '' : undefined}
        aria-pressed={choisi === e.domaine}
        aria-disabled={indispo || occupe ? 'true' : undefined}
        aria-describedby={indispo ? `${uid}-prepare-${i}` : undefined}
        onclick={() => {
          // Grisé mais focalisable : le geste est refusé ici (et par le cœur pour un jeu hors de la collection).
          if (indispo || occupe || choisi === e.domaine) return;
          onchoisir(e.domaine, nom);
        }}>🎮 {nom}</button
      >
    {/each}
  </div>
  {#each entrees as e, i (e.domaine)}
    {#if sousJeuIndisponible(e)}<p class="muted" id={`${uid}-prepare-${i}`}>{libelleSousJeu(e, i, titre)} : {SOUS_JEU_EN_PREPARATION}</p>{/if}
  {/each}
</section>

<style>
  /* Jetons de la charte seulement (aucune couleur en dur). */
  .sous-jeux {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(10 * var(--u)) calc(12 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    background: var(--panel);
    overflow-wrap: anywhere;
  }
  .question {
    margin: 0;
    font-size: calc(15 * var(--u));
  }
  .choix {
    display: flex;
    gap: calc(6 * var(--u));
    flex-wrap: wrap;
  }
  p {
    margin: 0;
  }
  /* La cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
</style>
