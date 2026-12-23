<script lang="ts">
  // Lot LU1 : le bloc « 📦 Amazon Prime (Luna) » de 🛒 Boutiques — le résumé de la liste gardée du profil ouvert (sans
  // réseau), l'état de la connexion, et « 🎁 Voir les offres », qui ouvre la PAGE des offres (décision de Seb, 19/12).
  // Au retour de cette page, le focus revient sur « 🎁 Voir les offres ». La case « tout seul » est masquée jusqu'au
  // lot LU2 (son réglage est gardé).
  import { goto } from '$app/navigation';
  import { onMount, tick } from 'svelte';
  import { etat } from '$lib/etat.svelte';
  import { chargerListeLuna, connexionLuna, lectureLunaEnCours, lotLunaEnCours, luna, recuperationLunaEnCours, reprendreRetourLuna, resumeLuna } from '$lib/boutiques/luna.svelte';

  let boutonOffres = $state<HTMLButtonElement | null>(null);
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
  <h3>📦 Amazon Prime (Luna)</h3>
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

<style>
  .tete {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u));
    flex-wrap: wrap;
    margin-top: calc(14 * var(--u));
  }
  h3 {
    margin: 0;
  }
  .espace {
    flex: 1;
  }
</style>
