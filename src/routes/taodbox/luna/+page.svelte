<script lang="ts">
  // 📦 Les offres d'Amazon Prime (Luna), au canapé (lot LU1 ; décision de Seb du 19/12 : la même page que le bureau,
  // ouverte par « 🎁 Offres Prime » de la barre de Taodbox). Entièrement à la manette : croix, A, B = retour. La
  // connexion à Amazon se fait au bureau seulement (la page le dit). Sous /taodbox, le mode canapé reste actif.
  import OffresLuna from '$lib/boutiques/OffresLuna.svelte';
  import { retenirRetourLuna } from '$lib/boutiques/luna.svelte';
  import { fenetreOuverte } from '$lib/taodbox/manette.svelte';

  function retour() {
    // Au retour (0.287.0 : sur la page 🛒 Boutiques du canapé), la sélection revient sur « 🎁 Voir les offres Prime ».
    retenirRetourLuna('taodbox');
    history.back();
  }

  /** Échap (ou B à la manette) : revenir à la grille, sauf si une fenêtre maison est ouverte (elle se ferme d'abord). */
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' || fenetreOuverte()) return;
    e.preventDefault();
    retour();
  }
</script>

<svelte:window onkeydown={touche} />

<div class="page-luna">
  <header>
    <button class="btn" onclick={retour}>← Retour</button>
    <h1>📦 Amazon Prime (Luna)</h1>
  </header>
  <OffresLuna canape />
  <footer class="aide">🎮 Croix pour choisir · A pour ouvrir ou valider · B pour revenir</footer>
</div>

<style>
  /* Marge de sécurité de la télé (charte § 7) ; la page défile, la manette suit le focus. */
  .page-luna {
    display: grid;
    gap: calc(14 * var(--u));
    padding: 5vh 5vw;
    width: 100%;
    box-sizing: border-box;
    align-content: start;
    overflow: auto;
    height: 100vh;
  }
  header {
    display: flex;
    align-items: center;
    gap: calc(14 * var(--u));
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: calc(22 * var(--u));
    overflow-wrap: anywhere;
  }
  .aide {
    color: var(--dim);
    text-align: center;
  }
</style>
