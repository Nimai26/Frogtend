<script lang="ts">
  // 🧪 Pour les tests seulement : une page des mods d'un jeu PC factice (vi.mock de `PageModsPc`), pour la coquille
  // `PageTrichesEtMods` : elle montre le mode reçu et décide son onglet d'ouverture comme la vraie (`essais.decisionModsPc`).
  import { onMount } from 'svelte';
  import type { ModePc } from './pageTriches';

  let { mode = null, decider }: { titre: string; mode?: ModePc | null; decider?: (m: ModePc) => void; versOnglet?: (m: ModePc) => void; repliAntiTriche?: (t: string | null) => void } = $props();
  onMount(() => {
    const d = (globalThis as { essaisDecisionModsPc?: ModePc }).essaisDecisionModsPc;
    if (d) queueMicrotask(() => decider?.(d));
  });
</script>

<section aria-label="Mods factices" data-mode={mode ?? ''}>
  <button>🧩 Un mod factice</button>
</section>
