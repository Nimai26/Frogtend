<script lang="ts">
  // 📦 SV7 (✅ Seb) : « Le laisser où il est (ne plus me le proposer) » est un réglage de CE PC (`rangementsRefuses`,
  // la clé et le NOM du serveur), réactivable ici — au bureau (⚙ Réglages, « 📁 Emplacements des jeux ») et au canapé
  // (vue des serveurs de Taodbox, règle « réglages au canapé »), à la manette (croix, A pour basculer). Rien n'est
  // rendu tant que l'interrupteur du rangement est fermé dans le cœur (codé mais caché), ni tant que rien n'a été
  // refusé. Les serveurs vus à l'ouverture restent montrés, pour qu'un appui ne fasse pas disparaître l'interrupteur.
  import { onMount } from 'svelte';
  import { etat } from '$lib/etat.svelte';
  import { interrupteurRangement, lireInterrupteurRangement, refuserRangement } from './minecraft.svelte';

  let { canape = false }: { canape?: boolean } = $props();

  onMount(() => {
    void lireInterrupteurRangement();
  });

  const refuses = $derived(etat.pc?.rangementsRefuses ?? []);
  /** Les serveurs montrés : ceux refusés à l'ouverture, et ceux refusés depuis. */
  let vus = $state<{ cle: string; nom: string }[]>([]);
  $effect(() => {
    for (const r of refuses) if (!vus.some((v) => v.cle === r.cle)) vus = [...vus, r];
  });
  let enregistrement = $state(false);

  async function basculer(cle: string, nom: string) {
    if (enregistrement) return;
    enregistrement = true;
    try {
      await refuserRangement(cle, nom, !refuses.some((r) => r.cle === cle));
    } finally {
      enregistrement = false;
    }
  }
</script>

{#if interrupteurRangement.ouvert}
  {#each vus as v (v.cle)}
    {@const propose = !refuses.some((r) => r.cle === v.cle)}
    <div class="reglage-rangement" class:canape>
      <span id="rangement-{v.cle}">📦 Me proposer de ranger le jeu de « {v.nom} » dans Frogtend</span>
      <button
        class="btn"
        role="switch"
        aria-checked={propose}
        aria-labelledby="rangement-{v.cle}"
        aria-disabled={enregistrement}
        data-cle-rangement={v.cle}
        onclick={() => basculer(v.cle, v.nom)}
      >
        {propose ? '✅ Oui' : '⬜ Non : ne plus me le proposer'}
      </button>
    </div>
  {/each}
{/if}

<style>
  .reglage-rangement {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: calc(10 * var(--u));
    align-items: center;
  }
</style>
