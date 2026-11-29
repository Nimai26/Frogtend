<script lang="ts">
  // « 🕹 Serveurs » (contrat 1.56, lot Serveurs SV1 « Voir ») : les serveurs de jeux de la maison (Minecraft Hikari,
  // Palworld…), tels que Firehouse les montre à ce profil.
  import ListeServeurs from '$lib/serveurs/ListeServeurs.svelte';
</script>

<div class="page-serveurs">
  <header>
    <h1>🕹 Serveurs</h1>
    <p class="muted">Les serveurs de jeux de la maison : leur état, qui joue, et comment les rejoindre.</p>
  </header>
  <ListeServeurs />
</div>

<style>
  .page-serveurs {
    display: grid;
    gap: calc(14 * var(--u));
    padding: calc(20 * var(--u));
    max-width: calc(1200 * var(--u));
    margin: 0 auto;
    width: 100%;
    box-sizing: border-box;
    align-content: start;
    overflow: auto;
    height: 100%;
  }
  h1 {
    margin: 0;
  }
  header p {
    margin: calc(4 * var(--u)) 0 0;
  }
</style>
