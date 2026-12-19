<script lang="ts">
  // 📦 Amazon Prime (Luna), au bureau (lot LU1 ; décision de Seb du 19/12 : une PAGE à part, ouverte par « 🎁 Voir les
  // offres » du bloc Amazon de 🛒 Boutiques). « ← Retour » ramène à 🛒 Boutiques, le focus sur le bouton qui l'a ouverte.
  import { goto } from '$app/navigation';
  import OffresLuna from '$lib/boutiques/OffresLuna.svelte';
  import { retenirRetourLuna } from '$lib/boutiques/luna.svelte';
  import { fenetreOuverte } from '$lib/taodbox/manette.svelte';

  function retour() {
    retenirRetourLuna('bureau');
    void goto('/boutiques');
  }

  /** Échap : retour à 🛒 Boutiques (le focus sur « 🎁 Voir les offres »), sauf si une fenêtre maison est ouverte. */
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.defaultPrevented || fenetreOuverte()) return;
    e.preventDefault();
    retour();
  }
</script>

<svelte:window onkeydown={touche} />

<div class="page-luna">
  <header>
    <button class="btn" onclick={retour}>← Retour aux boutiques</button>
    <h1>📦 Amazon Prime (Luna)</h1>
  </header>
  <p class="muted">Les jeux offerts aux membres Amazon Prime, lus sur Luna avec ton compte. Frogtend ne voit jamais ton mot de passe.</p>
  <OffresLuna />
</div>

<style>
  .page-luna {
    display: grid;
    gap: calc(14 * var(--u));
    padding: calc(20 * var(--u));
    width: 100%;
    box-sizing: border-box;
    align-content: start;
    overflow: auto;
    height: 100%;
  }
  header {
    display: flex;
    align-items: center;
    gap: calc(14 * var(--u));
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
  }
  p {
    margin: 0;
  }
</style>
