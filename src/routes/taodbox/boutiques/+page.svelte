<script lang="ts">
  // 🛒 Les boutiques au canapé (0.287.0, Seb 29/12 « même version stp ») : une carte par boutique, comme au bureau
  // (Epic, PS Plus, Amazon Prime, GOG), entièrement à la manette : croix, A, B = retour. On y voit les jeux offerts, on
  // coche « tout seul » et on clique « Obtenir », « Ajouter » ou « Récupérer ». La CONNEXION à un compte se fait au
  // bureau seulement (clavier) ; une page de boutique n'est jamais montrée dans Taodbox (le cœur la ferme,
  // `passages::sort_de_la_page`, et l'interface dit de finir au bureau). Sous /taodbox, le mode canapé reste actif.
  import { goto } from '$app/navigation';
  import { onMount, tick } from 'svelte';
  import { adresseImageParUrl, adresseJaquetteOffre, type OffreGratuite } from '$lib/api';
  import {
    confirmationEpicEnCoursDuProfil,
    etatEpicDuProfil,
    gratuits,
    jeuxDuMoisPsPlus,
    lireGratuits,
    obtenir,
    obtenirTout,
    offresEpicAVenir,
    offresGog,
    phraseDateOffre,
    phraseListeDu,
    phraseListeEpic,
    psplusDansBibliotheque,
    gogDansBibliotheque,
    resteAObtenir,
    reconnexionEpicEnCours,
    recolterPsPlus,
    recuperer,
    reglerToutSeul,
    sourcesEnPanne,
  } from '$lib/boutiques/gratuits.svelte';
  import { gogOccupe } from '$lib/boutiques/gog.svelte';
  import { reprendreRetourLuna, retenirRetourLuna } from '$lib/boutiques/luna.svelte';
  import { etat } from '$lib/etat.svelte';
  import { fenetreOuverte, selectionner } from '$lib/taodbox/manette.svelte';

  const offresVues = $derived(gratuits.offres?.offres ?? []);
  const aVenirEpic = $derived(offresEpicAVenir(offresVues));
  const moisPsPlus = $derived(jeuxDuMoisPsPlus(offresVues));
  const offreGog = $derived(offresGog(offresVues));
  const listeDu = $derived(phraseListeDu(gratuits.offres));
  const pannes = $derived(sourcesEnPanne(gratuits.offres));
  const sansJeuEpic = $derived(phraseListeEpic(gratuits.liste.length, gratuits.offres, gratuits.erreurListe));
  const connectes = $derived(etat.profil.gratuits.connectes);
  const epicConnecte = $derived(etatEpicDuProfil().etat === 'connecte');
  // Les mêmes attentes qu'au bureau (aria-disabled, jamais disabled : la sélection de la manette reste) ; les gardiens
  // sont aussi dans le module (obtenir, recolterPsPlus, recuperer).
  const epicOccupe = $derived(gratuits.enCours !== null || gratuits.toutEpic || reconnexionEpicEnCours() || confirmationEpicEnCoursDuProfil());

  let racine = $state<HTMLElement | null>(null);
  let boutonToutEpic = $state<HTMLButtonElement | null>(null);
  let grilleEpic = $state<HTMLElement | null>(null);

  /** m5 (relecture de 0.281.0), comme au bureau : « 🎁 Obtenir » réussi devient « ✅ Dans ta bibliothèque » ; la
   * sélection, perdue avec le bouton, va sur le « Obtenir » suivant (à la même place), sinon sur « 🎁 Tout obtenir ».
   * Rien ne bouge si elle est ailleurs ou si le bouton est encore là (échec, attente). */
  async function obtenirPuisSelection(j: (typeof gratuits.liste)[number], bouton: HTMLElement) {
    const avant = [...(grilleEpic?.querySelectorAll<HTMLElement>('[data-obtenir]') ?? [])];
    const i = avant.indexOf(bouton);
    await obtenir(j, false);
    await tick();
    if (bouton.isConnected) return;
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const apres = [...(grilleEpic?.querySelectorAll<HTMLElement>('[data-obtenir]') ?? [])];
    selectionner(apres[Math.max(i, 0)] ?? boutonToutEpic);
  }

  onMount(async () => {
    lireGratuits();
    await tick();
    // Au retour des offres Prime : sur leur bouton ; sinon sur le premier bouton de la page.
    const prime = reprendreRetourLuna('taodbox') ? racine?.querySelector<HTMLElement>('[data-luna]') : null;
    selectionner(prime ?? racine?.querySelector<HTMLElement>('main button, main input') ?? null);
  });

  function retour() {
    // Au retour, la sélection revient sur « 🛒 Boutiques » de la barre de Taodbox.
    retenirRetourLuna('taodbox');
    history.back();
  }

  function ouvrirPrime() {
    void goto('/taodbox/luna');
  }

  /** Échap (ou B à la manette) : revenir à la grille, sauf si une fenêtre maison est ouverte (elle se ferme d'abord). */
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' || fenetreOuverte()) return;
    e.preventDefault();
    retour();
  }
</script>

<svelte:window onkeydown={touche} />

{#snippet etatCompte(connecte: boolean, nom: string)}
  {#if connecte}
    <span class="tag ok">✅ Connecté à {nom}</span>
  {:else}
    <span class="tag warn">🔑 Connecte-toi à {nom} depuis le bureau</span>
  {/if}
{/snippet}

{#snippet carteOffre(o: OffreGratuite, action?: import('svelte').Snippet<[OffreGratuite]>)}
  <div class="carte">
    <span class="image">
      <span class="remplacement">{o.titre}</span>
      {#if o.jaquette}<img src={adresseJaquetteOffre(o.jaquette)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />{/if}
    </span>
    <span class="nom" title={o.titre}>{o.titre}</span>
    {#if phraseDateOffre(o)}<span class="muted">{phraseDateOffre(o)}</span>{/if}
    {#if action}{@render action(o)}{/if}
  </div>
{/snippet}

{#snippet gogAction(o: OffreGratuite)}
  <!-- Seb (30/12) : comme au bureau — sous la carte du jeu, « ✅ Dans ta bibliothèque » une fois pris. -->
  {#if gogDansBibliotheque(o)}
    <span class="tag ok">✅ Dans ta bibliothèque</span>
  {:else}
    <button class="btn primary" data-recuperer-gog aria-disabled={gratuits.boutique !== null || gogOccupe()} onclick={() => gratuits.boutique === null && !gogOccupe() && recuperer('gog', false)}>
      {gratuits.boutique === 'gog' ? 'En cours…' : '🎁 Récupérer'}
    </button>
  {/if}
{/snippet}

{#snippet psplusAction(o: OffreGratuite)}
  {#if psplusDansBibliotheque(o.ids.ps_concept_id)}
    <span class="tag ok">✅ Dans ta bibliothèque</span>
  {:else if o.ids.ps_concept_id}
    <button class="btn primary" aria-disabled={gratuits.psplusEnCours} onclick={() => o.ids.ps_concept_id && recolterPsPlus(false, o.ids.ps_concept_id)}>
      {gratuits.psplusEnCours && gratuits.psplusConcept === o.ids.ps_concept_id ? 'En cours…' : '🎮 Ajouter'}
    </button>
  {/if}
{/snippet}

<div class="page-boutiques" bind:this={racine}>
  <header>
    <button class="btn" onclick={retour}>← Retour</button>
    <h1>🛒 Mes boutiques</h1>
  </header>
  {#if listeDu}<p class="muted">{listeDu}</p>{/if}
  {#each pannes as p (p)}<p class="muted">{p}</p>{/each}

  <main>
    <section class="cx-block boutique" aria-labelledby="canape-epic">
      <div class="tete">
        <h2 id="canape-epic">🎁 Epic Games</h2>
        {@render etatCompte(epicConnecte, 'Epic')}
        <span class="espace"></span>
        <!-- Seb (30/12) : vert seulement s'il reste un jeu à obtenir. -->
        <button class="btn" class:primary={resteAObtenir(gratuits.liste)} data-tout-epic bind:this={boutonToutEpic} aria-disabled={epicOccupe} onclick={() => !epicOccupe && obtenirTout(false)}>🎁 Tout obtenir</button>
      </div>
      <label class="auto">
        <input type="checkbox" checked={etat.profil.gratuits.auto} onchange={(e) => reglerToutSeul('epic', e.currentTarget.checked)} />
        Les obtenir tout seul (une fois par jour, quand Frogtend est ouvert au bureau ; jamais pendant une partie ni dans Taodbox).
      </label>
      {#if gratuits.liste.length}
        <div class="grille" bind:this={grilleEpic}>
          {#each gratuits.liste as j (j.slug)}
            <div class="carte">
              <span class="image">
                <span class="remplacement">{j.titre}</span>
                {#if j.jaquette}<img src={adresseJaquetteOffre(j.jaquette)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />
                {:else if j.image}<img src={adresseImageParUrl(j.image)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />{/if}
              </span>
              <span class="nom" title={j.titre}>{j.titre}</span>
              {#if j.obtenu}
                <span class="tag ok">✅ Dans ta bibliothèque</span>
              {:else}
                <button class="btn primary" data-obtenir aria-disabled={epicOccupe} onclick={(e) => !epicOccupe && obtenirPuisSelection(j, e.currentTarget)}>
                  {gratuits.enCours === j.slug ? 'En cours…' : '🎁 Obtenir'}
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {:else if sansJeuEpic}
        <p class="muted">{sansJeuEpic}</p>
      {/if}
      {#if aVenirEpic.length}
        <h3 class="a-venir">À venir sur Epic</h3>
        <div class="grille">
          {#each aVenirEpic as o, i (i)}{@render carteOffre(o)}{/each}
        </div>
      {/if}
    </section>

    <section class="cx-block boutique" aria-labelledby="canape-psplus">
      <div class="tete">
        <h2 id="canape-psplus">🎮 PlayStation Plus</h2>
        {@render etatCompte(connectes.psplus, 'PlayStation')}
        <span class="espace"></span>
        <button class="btn primary" aria-disabled={gratuits.psplusEnCours} onclick={() => recolterPsPlus(false)}>
          {gratuits.psplusEnCours ? 'En cours… (quelques minutes)' : '🎮 Ajouter les jeux du mois'}
        </button>
      </div>
      <p class="muted">Ajoutés à ton compte PlayStation (pas à la ludothèque). Frogtend ne clique que sur « Ajouter à la bibliothèque » : il ne peut rien acheter.</p>
      {#if moisPsPlus.length}
        <div class="grille">
          {#each moisPsPlus as o, i (i)}{@render carteOffre(o, psplusAction)}{/each}
        </div>
      {:else}
        <p class="muted">Aucun jeu du mois lu pour l’instant.</p>
      {/if}
    </section>

    <section class="cx-block boutique" aria-labelledby="canape-prime">
      <div class="tete">
        <h2 id="canape-prime">📦 Amazon Prime (Luna)</h2>
        {@render etatCompte(connectes.prime, 'Amazon')}
        <span class="espace"></span>
        <button class="btn primary" data-luna onclick={ouvrirPrime}>🎁 Voir les offres Prime</button>
      </div>
    </section>

    <section class="cx-block boutique" aria-labelledby="canape-gog">
      <div class="tete">
        <h2 id="canape-gog">🟣 GOG</h2>
        {@render etatCompte(connectes.gog, 'GOG')}
      </div>
      <label class="auto">
        <input type="checkbox" checked={etat.profil.gratuits.gog} onchange={(e) => reglerToutSeul('gog', e.currentTarget.checked)} />
        Le récupérer tout seul (une fois par jour, quand Frogtend est ouvert au bureau ; jamais pendant une partie ni dans Taodbox).
      </label>
      {#if offreGog.length}
        <div class="grille">
          {#each offreGog as o, i (i)}{@render carteOffre(o, gogAction)}{/each}
        </div>
      {:else}
        <p class="muted">Pas de jeu offert GOG en ce moment.</p>
      {/if}
    </section>
  </main>
  <footer class="aide">🎮 Croix pour choisir · A pour valider · B pour revenir · Les connexions aux comptes se font au bureau.</footer>
</div>

<style>
  /* Marge de sécurité de la télé (charte § 7) ; la page défile, la manette suit la sélection. */
  .page-boutiques {
    display: grid;
    gap: calc(14 * var(--u));
    padding: 5vh 5vw;
    width: 100%;
    box-sizing: border-box;
    align-content: start;
    overflow: auto;
    height: 100vh;
  }
  header,
  .tete {
    display: flex;
    align-items: center;
    gap: calc(14 * var(--u));
    flex-wrap: wrap;
  }
  main {
    display: grid;
    gap: calc(16 * var(--u));
  }
  h1,
  h2,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  h1 {
    font-size: calc(22 * var(--u));
  }
  h2 {
    font-size: calc(20 * var(--u));
  }
  .espace {
    flex: 1;
  }
  .boutique {
    display: grid;
    gap: calc(10 * var(--u));
  }
  .auto {
    display: flex;
    gap: calc(10 * var(--u));
    align-items: center;
  }
  .a-venir {
    margin: calc(6 * var(--u)) 0 0;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(170 * var(--u)), 1fr));
    gap: calc(16 * var(--u));
  }
  .carte {
    display: grid;
    gap: calc(6 * var(--u));
    align-content: start;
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
  .remplacement {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: calc(8 * var(--u));
    text-align: center;
    color: var(--dim);
  }
  .nom {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .page-boutiques :global(.btn[aria-disabled='true']) {
    opacity: 0.45;
    cursor: default;
  }
  .aide {
    color: var(--dim);
    text-align: center;
  }
</style>
