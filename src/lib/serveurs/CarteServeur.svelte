<script lang="ts">
  // 🕹 La carte d'un serveur de jeux (contrat 1.56, SV1 « Voir ») : la même au bureau et au canapé (`canape` : à
  // l'échelle télé, sans « Copier », l'adresse et le mot de passe en grand). Aucune action sur le serveur ici : seulement
  // afficher ou copier le mot de passe et copier l'adresse. `vuLe` : l'état montré est ANCIEN (hors ligne, relecture
  // ratée) — jamais en vert, jamais « depuis ».
  import { tick } from 'svelte';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import {
    adresseImageServeur,
    copier,
    demandeTexte,
    depuisTexte,
    jeuAffiche,
    joueursTexte,
    nomsTexte,
    statutAffiche,
    type Serveur,
  } from './serveurs';

  let {
    serveur,
    canape = false,
    maintenant,
    vuLe = null,
  }: { serveur: Serveur; canape?: boolean; maintenant: number; vuLe?: number | null } = $props();

  let motDePasseVisible = $state(false);
  let imageEnEchec = $state(false);
  let codeAdresse = $state<HTMLElement | null>(null);
  let codeMotDePasse = $state<HTMLElement | null>(null);
  const statut = $derived(statutAffiche(serveur.statut, vuLe));
  const depuis = $derived(vuLe === null ? depuisTexte(serveur.depuis, maintenant) : '');
  const joueurs = $derived(joueursTexte(serveur.joueurs));
  const noms = $derived(nomsTexte(serveur.joueurs));
  const demande = $derived(demandeTexte(serveur.demande));
  const image = $derived(imageEnEchec ? null : adresseImageServeur(serveur, canape ? 800 : 600));
  // Une autre image servie (relecture) : on la réessaie.
  $effect(() => {
    void serveur.image;
    imageEnEchec = false;
  });

  /** Copie (jamais journalisée, jamais répétée dans le message). Si rien ne marche : le texte est montré et sélectionné,
   * pour le copier à la main. */
  async function copierTexte(texte: string, quoi: 'adresse' | 'mot_de_passe') {
    if (await copier(texte)) {
      toast('✅ Copié');
      return;
    }
    if (quoi === 'mot_de_passe') motDePasseVisible = true;
    await tick();
    const el = quoi === 'adresse' ? codeAdresse : codeMotDePasse;
    if (el) globalThis.getSelection?.()?.selectAllChildren(el);
    toast('⚠ Copie impossible : sélectionne le texte et copie-le à la main.', 'alerte');
  }
</script>

<!-- Au canapé, la carte elle-même est atteinte par la croix (une carte sans bouton resterait sinon inatteignable). -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<article class="cx-card serveur" class:canape data-cle={serveur.cle} aria-label={serveur.nom} tabindex={canape ? 0 : undefined}>
  <div class="visuel">
    {#if image}
      <img src={image} alt="" onerror={() => (imageEnEchec = true)} />
    {:else}
      <div class="bandeau" aria-hidden="true">{jeuAffiche(serveur.jeu) || serveur.nom}</div>
    {/if}
  </div>
  <div class="corps">
    <header>
      <h2>{serveur.nom}</h2>
      {#if jeuAffiche(serveur.jeu) && jeuAffiche(serveur.jeu) !== serveur.nom}<span class="jeu muted">{jeuAffiche(serveur.jeu)}</span>{/if}
    </header>
    <p class="etat">
      <span class="tag {statut.ton}">{statut.texte}</span>
      {#if depuis}<span class="muted">{depuis}</span>{/if}
    </p>
    {#if joueurs}<p class="joueurs">{joueurs}</p>{/if}
    {#if noms}<p class="noms">{noms}</p>{/if}
    {#if demande}<p class="demande">{demande}</p>{/if}
    {#if serveur.description}<p class="muted">{serveur.description}</p>{/if}
    {#if serveur.motd}<p class="message muted">« {serveur.motd} »</p>{/if}

    {#if serveur.adresse}
      <div class="ligne">
        <span class="libelle">Adresse :</span>
        <code class="valeur" bind:this={codeAdresse}>{serveur.adresse}</code>
        {#if !canape}<button class="btn" onclick={() => copierTexte(serveur.adresse!, 'adresse')}>📋 Copier l’adresse</button>{/if}
      </div>
    {/if}
    {#if serveur.mot_de_passe}
      <div class="ligne">
        <span class="libelle">Mot de passe :</span>
        <code class="valeur" bind:this={codeMotDePasse}>{motDePasseVisible ? serveur.mot_de_passe : '••••••'}</code>
        <button class="btn" aria-pressed={motDePasseVisible} onclick={() => (motDePasseVisible = !motDePasseVisible)}>
          {motDePasseVisible ? '🙈 Cacher' : '👁 Afficher'}
        </button>
        {#if !canape}<button class="btn" onclick={() => copierTexte(serveur.mot_de_passe!, 'mot_de_passe')}>📋 Copier</button>{/if}
      </div>
    {:else if serveur.a_mot_de_passe}
      <!-- Hors ligne : le mot de passe n'est jamais gardé sur ce PC. -->
      <p class="ligne"><span class="libelle">Mot de passe :</span> <span class="muted">visible quand Firehouse répond</span></p>
    {/if}

    {#if serveur.caracteristiques.length}
      <details>
        <!-- Au canapé, le résumé doit être atteint par la croix (la navigation suit les éléments focalisables). -->
        <summary tabindex="0">Caractéristiques</summary>
        <dl class="cx-kv">
          {#each serveur.caracteristiques as [libelle, valeur], i (i)}
            <dt>{libelle}</dt>
            <dd title={valeur}>{valeur}</dd>
          {/each}
        </dl>
      </details>
    {/if}
  </div>
</article>

<style>
  .serveur {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .visuel {
    height: calc(120 * var(--u));
    flex: none;
    background: var(--bg);
  }
  .visuel img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  /* Sans image : un fond plein et une bordure d'accent (le contraste du texte est celui du thème, garanti). */
  .bandeau {
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0 calc(16 * var(--u));
    box-sizing: border-box;
    text-align: center;
    font-size: calc(22 * var(--u));
    font-weight: 700;
    color: var(--ink);
    background: var(--bg2);
    border-bottom: calc(3 * var(--u)) solid var(--accent);
    overflow: hidden;
  }
  .corps {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(12 * var(--u)) calc(14 * var(--u)) calc(14 * var(--u));
  }
  header {
    display: flex;
    align-items: baseline;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  h2 {
    margin: 0;
    font-size: calc(17 * var(--u));
  }
  p {
    margin: 0;
  }
  .etat {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .libelle {
    color: var(--dim);
  }
  .valeur {
    font-family: var(--mono);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: calc(6 * var(--u));
    padding: calc(2 * var(--u)) calc(6 * var(--u));
    user-select: all;
    overflow-wrap: anywhere;
  }
  /* Au canapé : l'adresse et le mot de passe se lisent de loin (rien à copier). */
  .canape .visuel {
    height: calc(150 * var(--u));
  }
  .canape .valeur {
    font-size: calc(22 * var(--u));
  }
  .canape h2 {
    font-size: calc(22 * var(--u));
  }
</style>
