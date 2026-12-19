<script lang="ts">
  // 📦 Les offres d'Amazon Prime sur Luna (lot LU1, lecture seule) : le MÊME composant au bureau (`/boutiques/luna`) et
  // au canapé (`/taodbox/luna`, à la manette). Trois sections ; les boutons de la récupération (lot LU2) sont déjà là,
  // désactivés (aria-disabled : ils gardent le focus et disent « bientôt ») ; la connexion à Amazon au BUREAU seulement
  // (décision de Seb, 19/12). Une seule ligne `role="status"` ; la liste gardée reste affichée en dessous.
  import { onMount, tick } from 'svelte';
  import { adresseImageParUrl, type OffreLuna } from '$lib/api';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { etat } from '$lib/etat.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import {
    chargerListeLuna,
    compteARecuperer,
    connexionLuna,
    dateCourte,
    libelleBoutique,
    libelleEtat,
    ligneEtatLuna,
    lireOffresLuna,
    luna,
    MESSAGE_BIENTOT,
    relectureNecessaire,
    sectionsLuna,
  } from '$lib/boutiques/luna.svelte';

  let { canape = false }: { canape?: boolean } = $props();

  let racine = $state<HTMLElement | null>(null);
  let boutonRelire = $state<HTMLButtonElement | null>(null);

  // Seulement l'état du profil ouvert (jamais la liste lue pour un autre).
  const miens = $derived(luna.profil === (etat.profilOuvert?.id ?? null));
  const liste = $derived(miens ? luna.liste : null);
  const etatLu = $derived(miens ? luna.etat : 'inconnu');
  const enLecture = $derived(etatLu === 'lecture');
  const sections = $derived(sectionsLuna(liste));
  const compte = $derived(compteARecuperer(liste));
  const ligne = $derived(ligneEtatLuna(etatLu, liste, canape, luna.motif, miens ? luna.cartes : null));

  /** Au canapé, la sélection de la manette (marque visible même sans premier plan) ; au bureau, le focus. */
  function focaliser(e: HTMLElement | null | undefined) {
    if (!e) return;
    if (canape) selectionner(e);
    else e.focus();
  }

  /** Le focus est-il encore là où Frogtend l'avait mis (rien ne l'a déplacé pendant la lecture) ? */
  function focusLibre(): boolean {
    const a = document.activeElement;
    return !a || a === document.body || a === boutonRelire;
  }

  async function relire() {
    if (enLecture) return;
    focaliser(boutonRelire);
    await lireOffresLuna();
    await tick();
    // La liste reçue : sur la première carte à récupérer ; sinon sur « 🔄 Relire ».
    if (focusLibre()) focaliser(racine?.querySelector<HTMLElement>('[data-a-recuperer]') ?? boutonRelire);
  }

  function bientot() {
    toast(MESSAGE_BIENTOT);
  }

  onMount(async () => {
    await tick();
    focaliser(boutonRelire);
    // La liste gardée tout de suite (sans réseau) ; la relecture seulement si elle manque ou a plus de 6 h
    // (« 🔄 Relire » force toujours une lecture).
    await chargerListeLuna();
    if (relectureNecessaire(miens ? luna.liste : null)) {
      await relire();
    } else {
      await tick();
      if (focusLibre()) focaliser(racine?.querySelector<HTMLElement>('[data-a-recuperer]') ?? boutonRelire);
    }
  });
</script>

{#snippet carte(o: OffreLuna, aRecuperer: boolean)}
  <!-- Chaque carte a un élément focalisable : son bouton « Récupérer » (à récupérer), sinon la carte elle-même (la croix
       de la manette doit pouvoir s'y arrêter pour la lire et faire défiler la page). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <article class="carte" tabindex={aRecuperer ? undefined : 0} aria-label={aRecuperer ? undefined : `${o.titre} — ${libelleEtat(o.etat, o.boutique)}`}>
    <span class="image">
      <span class="remplacement">{o.titre}</span>
      {#key o.image}
        {#if o.image}
          <!-- Une seule largeur (400) au bureau et au canapé : une seule image réduite gardée par vignette. -->
          <img src={adresseImageParUrl(o.image, 400)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />
        {/if}
      {/key}
    </span>
    <span class="pastilles">
      <span class="tag">{libelleBoutique(o.boutique)}</span>
      {#if o.etat === 'recupere'}<span class="tag ok">✅ {libelleEtat(o.etat)}</span>{:else if o.etat === 'inconnu'}<span class="tag warn">{libelleEtat(o.etat)}</span>{/if}
    </span>
    <span class="nom" title={o.titre}>{o.titre}</span>
    {#if o.etat === 'a_recuperer' || o.etat === 'jouer'}<span class="muted">{libelleEtat(o.etat, o.boutique)}</span>{/if}
    {#if o.date_limite && dateCourte(o.date_limite)}<span class="muted">⏳ jusqu’au {dateCourte(o.date_limite)}</span>{/if}
    {#if aRecuperer}
      <button class="btn petit primary" data-a-recuperer aria-disabled="true" aria-label={`Récupérer « ${o.titre} » (bientôt)`} title="Bientôt" onclick={bientot}>
        🎁 Récupérer <span class="bientot">bientôt</span>
      </button>
    {/if}
  </article>
{/snippet}

<div class="offres-luna" class:canape bind:this={racine}>
  <div class="tete">
    <!-- Garde le focus pendant la lecture (aria-disabled ; le gardien est dans relire). -->
    <button class="btn" bind:this={boutonRelire} aria-disabled={enLecture} onclick={relire}>{enLecture ? '⏳ Lecture…' : '🔄 Relire'}</button>
    <button class="btn primary" aria-disabled="true" title="Bientôt" onclick={bientot}>🎁 Tout prendre <span class="bientot">bientôt</span></button>
  </div>

  <div class="ligne-etat" class:alerte={ligne.ton === 'alerte'}>
    <p role="status">{ligne.texte}</p>
    {#if enLecture}<div class="bar indeterminee" aria-hidden="true"><span></span></div>{/if}
    {#if ligne.connexion && !canape}<button class="btn" onclick={connexionLuna}>🔑 Se connecter</button>{/if}
  </div>

  <section aria-labelledby="luna-a-recuperer">
    <h2 id="luna-a-recuperer">🎁 À récupérer ({compte.total}{compte.aVerifier ? `, dont ${compte.aVerifier} à vérifier` : ''})</h2>
    {#if liste?.prime === false}
      <p class="muted">Ce compte Amazon n’est pas abonné à Prime : les jeux offerts sont réservés aux membres Prime.</p>
    {:else if sections.aRecuperer.length}
      <div class="grille">
        {#each sections.aRecuperer as o, i (`${o.titre}|${o.lien ?? i}`)}{@render carte(o, true)}{/each}
      </div>
    {:else}
      <p class="muted">{liste ? 'Rien à récupérer pour l’instant.' : 'Aucune liste lue pour l’instant.'}</p>
    {/if}
  </section>

  <section aria-labelledby="luna-nuage">
    <h2 id="luna-nuage">☁ À jouer en nuage (Luna) ({sections.nuage.length})</h2>
    {#if sections.nuage.length}
      <div class="grille">
        {#each sections.nuage as o, i (`${o.titre}|${o.lien ?? i}`)}{@render carte(o, false)}{/each}
      </div>
    {:else}
      <p class="muted">Aucun jeu à jouer en nuage pour l’instant.</p>
    {/if}
  </section>

  <!-- Repliée par défaut ; son en-tête est focalisable (A l'ouvre à la manette). -->
  <details class="recuperes">
    <summary tabindex="0">✅ Déjà récupérés ({sections.recuperes.length})</summary>
    {#if sections.recuperes.length}
      <div class="grille">
        {#each sections.recuperes as o, i (`${o.titre}|${o.lien ?? i}`)}{@render carte(o, false)}{/each}
      </div>
    {:else}
      <p class="muted">Aucun jeu récupéré dans cette liste.</p>
    {/if}
  </details>
</div>

<style>
  .offres-luna {
    display: grid;
    gap: calc(14 * var(--u));
    min-width: 0;
  }
  .tete,
  .ligne-etat {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u));
    flex-wrap: wrap;
  }
  .ligne-etat p {
    margin: 0;
    flex: 1 1 calc(240 * var(--u));
    min-width: 0;
  }
  .ligne-etat.alerte p {
    color: var(--warn-texte);
  }
  .ligne-etat .bar {
    flex: 1 1 100%;
  }
  .bar.indeterminee > span {
    width: 30%;
    animation: en-cours 1.6s ease-in-out infinite;
  }
  @keyframes en-cours {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(340%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar.indeterminee > span {
      width: 100%;
      animation: respire 2.4s ease-in-out infinite;
    }
    @keyframes respire {
      0%,
      100% {
        opacity: 0.35;
      }
      50% {
        opacity: 0.8;
      }
    }
  }
  .bientot {
    font-weight: 400;
    font-size: 0.85em;
  }
  h2 {
    margin: 0 0 calc(8 * var(--u));
    font-size: calc(16 * var(--u));
  }
  .recuperes > summary {
    font-weight: 600;
  }
  .recuperes[open] > .grille,
  .recuperes[open] > p {
    margin-top: calc(8 * var(--u));
  }
  /* La grille des boutiques (vignette 2/3, titre en ellipse). */
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(150 * var(--u)), 1fr));
    gap: calc(14 * var(--u));
  }
  .carte {
    display: grid;
    gap: calc(4 * var(--u));
    align-content: start;
    padding: calc(4 * var(--u));
    border: calc(2 * var(--u)) solid transparent;
    border-radius: calc(8 * var(--u));
    color: var(--ink);
    min-width: 0;
  }
  .carte:focus-visible,
  .carte:focus-within {
    border-color: var(--accent);
  }
  .image {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: calc(6 * var(--u));
    overflow: hidden;
    background: color-mix(in srgb, var(--ink) 8%, transparent);
  }
  .image img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Le titre est DERRIÈRE l'image : visible tant qu'elle n'est pas là (ou s'il n'y en a pas). */
  .remplacement {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: calc(8 * var(--u));
    text-align: center;
    color: var(--dim);
    overflow-wrap: anywhere;
  }
  .pastilles {
    display: flex;
    gap: calc(4 * var(--u));
    flex-wrap: wrap;
  }
  .nom {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Au canapé : des cartes plus larges (lisibles à 3 m) ; le focus fort vient de la charte (base.css). */
  .canape .grille {
    grid-template-columns: repeat(auto-fill, minmax(calc(190 * var(--u)), 1fr));
  }
  /* Au canapé, le titre entier sur deux lignes (pas d'infobulle à la manette) ; l'ellipse sur une ligne reste au bureau. */
  .canape .nom {
    white-space: normal;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
  }
</style>
