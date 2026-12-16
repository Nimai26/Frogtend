<script lang="ts">
  // 🧩 L'ancienne adresse des mods d'un jeu, au canapé (TM1, 16/12 : une seule page « 🎯 Triches et mods ») : remplacée,
  // sans page d'historique de plus, par `/taodbox/triches` (le mode canapé reste actif).
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { adresseDepuisAncienneRouteMods } from '$lib/mods/pageTriches';

  $effect(() => {
    void goto(adresseDepuisAncienneRouteMods(page.url), { replaceState: true });
  });
</script>
