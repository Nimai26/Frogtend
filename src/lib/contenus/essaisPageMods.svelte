<script lang="ts">
  // 🧪 Pour les tests seulement : une page « 🧩 Mods » (Switch) factice, montée par la coquille `PageTrichesEtMods` à
  // la place de `PageMods` (vi.mock) — distincte de la page Triches factice, pour qu'un test sache lequel est affiché.
  let { titre = '' }: { titre?: string } = $props();
</script>

<section aria-label="Mods Switch factices" data-titre={titre}>
  <button>🧩 Un mod factice</button>
</section>
