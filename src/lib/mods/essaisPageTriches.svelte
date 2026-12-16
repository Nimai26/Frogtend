<script lang="ts">
  // 🧪 Pour les tests seulement : une page « 🎯 Triches » factice, montée par la coquille `PageTrichesEtMods` à la place
  // de `PageTriches` (vi.mock), quand un test ne parle que des mods. Elle dit ce que la coquille lui donne, et se branche
  // sur l'Échap de la coquille comme la vraie (`essais.trichesOccupe` : une action en route).
  import { getContext } from 'svelte';
  import { CLE_ECHAP_TM, type EchapTM } from './pageTriches';

  let { focusArrivee = true, actif = true, antiTriche = 'libre', versTrouver }: { focusArrivee?: boolean; barre?: boolean; actif?: boolean; antiTriche?: string; versTrouver?: () => void } = $props();
  const echap = getContext<EchapTM | undefined>(CLE_ECHAP_TM);
  $effect(() => {
    if (!echap) return;
    return echap.brancher({ occupe: () => !!(globalThis as { essaisTrichesOccupe?: boolean }).essaisTrichesOccupe });
  });
</script>

<section aria-label="Triches factices" data-focus-arrivee={focusArrivee ? '' : undefined} data-actif={actif ? '' : undefined} data-anti-triche={antiTriche}>
  <button>🎯 Une triche factice</button>
  {#if versTrouver}<button onclick={versTrouver}>📚 Choisir le jeu dans « Trouver des mods »</button>{/if}
</section>
