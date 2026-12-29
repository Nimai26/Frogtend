<script lang="ts">
  // Lot LU1 : le bloc « 📦 Amazon Prime (Luna) » de 🛒 Boutiques — le résumé de la liste gardée du profil ouvert (sans
  // réseau), l'état de la connexion, et « 🎁 Voir les offres », qui ouvre la PAGE des offres (décision de Seb, 19/12).
  // Au retour de cette page, le focus revient sur « 🎁 Voir les offres ». La case « tout seul » est masquée jusqu'au
  // lot LU2 (son réglage est gardé).
  import { goto } from '$app/navigation';
  import { onMount, tick } from 'svelte';
  import { etat } from '$lib/etat.svelte';
  import { reglerPartagePrime } from '$lib/boutiques/gratuits.svelte';
  import { chargerListeLuna, connexionLuna, lectureLunaEnCours, lotLunaEnCours, luna, recuperationLunaEnCours, reprendreRetourLuna, resumeLuna } from '$lib/boutiques/luna.svelte';

  let boutonOffres = $state<HTMLButtonElement | null>(null);
  // 0.286.0 (relecture de sécurité) : le partage de la liste Prime avec Firehouse se demande à la personne de CE profil.
  // « Changer d'avis » rouvre la question ; après un choix, le focus va au lien (aucune action branchée sur le focus).
  const partage = $derived(etat.profil.gratuits.partagePrime);
  let redemander = $state(false);
  let lienPartage = $state<HTMLButtonElement | null>(null);
  let boutonOui = $state<HTMLButtonElement | null>(null);
  async function choisir(v: 'oui' | 'non') {
    await reglerPartagePrime(v);
    redemander = false;
    await tick();
    lienPartage?.focus();
  }
  async function changerAvis() {
    redemander = true;
    await tick();
    boutonOui?.focus();
  }
  // Seulement la liste du profil ouvert (jamais celle d'un autre) ; une lecture ou une récupération en cours se dit
  // (lot LU2b-2 : un passage de « Tout prendre » aussi, entre deux offres comprises).
  const resume = $derived(
    resumeLuna(luna.profil === (etat.profilOuvert?.id ?? null) ? luna.liste : null, lectureLunaEnCours(), recuperationLunaEnCours() || lotLunaEnCours(), lotLunaEnCours()),
  );

  onMount(async () => {
    const revenu = reprendreRetourLuna('bureau');
    if (revenu) {
      await tick();
      boutonOffres?.focus();
    }
    await chargerListeLuna();
  });
</script>

<div class="tete">
  <h2>📦 Amazon Prime (Luna)</h2>
  <span class="muted" data-resume-luna>{resume}</span>
  <span class="espace"></span>
  {#if etat.profil.gratuits.connectes.prime}
    <span class="tag ok">✅ Connecté</span>
    <button class="btn petit" onclick={connexionLuna}>Changer de compte</button>
  {:else}
    <button class="btn" onclick={connexionLuna}>🔑 Se connecter</button>
  {/if}
  <button class="btn primary" bind:this={boutonOffres} onclick={() => goto('/boutiques/luna')}>🎁 Voir les offres</button>
</div>
{#if partage === '' || redemander}
  <div class="partage" data-partage-prime>
    <span>Partager avec Firehouse la liste des offres Prime que Frogtend lit (titres, images, dates, liens ; rien de ton compte), pour toute la famille ?</span>
    <button class="btn petit primary" bind:this={boutonOui} onclick={() => choisir('oui')}>Oui, partager</button>
    <button class="btn petit" onclick={() => choisir('non')}>Non</button>
  </div>
{:else}
  <p class="muted partage">
    {partage === 'oui' ? 'La liste des offres Prime (sans rien de ton compte) est partagée avec Firehouse.' : 'La liste des offres Prime n’est pas partagée avec Firehouse.'}
    <button class="lien" bind:this={lienPartage} onclick={changerAvis}>Changer d’avis</button>
  </p>
{/if}

<style>
  .tete {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u));
    flex-wrap: wrap;
  }
  /* 0.287.0 : le bloc remplit sa propre carte de 🛒 Boutiques (même taille de titre que les autres boutiques). */
  h2 {
    margin: 0;
    font-size: calc(20 * var(--u));
    overflow-wrap: anywhere;
  }
  .espace {
    flex: 1;
  }
  .partage {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
    margin: calc(6 * var(--u)) 0 0;
  }
  .lien {
    background: none;
    border: none;
    padding: 0;
    color: inherit;
    text-decoration: underline;
    cursor: pointer;
    font: inherit;
  }
</style>
