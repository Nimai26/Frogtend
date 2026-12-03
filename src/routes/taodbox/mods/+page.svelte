<script lang="ts">
  // 🧩 Les mods d'un jeu, au canapé (sous /taodbox, le mode canapé reste actif) — Switch par défaut (`PageMods`), ceux
  // d'un jeu PC avec `sorte=pc` (M2a, 03/12 : `PageModsPc`). La liste elle-même est commune (`ListeMods`).
  import { page } from '$app/state';
  import PageMods from '$lib/contenus/PageMods.svelte';
  import PageModsPc from '$lib/mods/PageModsPc.svelte';
</script>

{#if page.url.searchParams.get('sorte') === 'pc'}
  <PageModsPc />
{:else}
  <PageMods />
{/if}
