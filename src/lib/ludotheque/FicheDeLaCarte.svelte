<script lang="ts">
  // Contrat 1.69 : la fiche de Firehouse d'une carte de boutique du PC (Kingdom Come chez Epic…), trouvée par le cœur
  // dans le cache du profil (`boutiques` de la fiche). À la sélection, seul le NUMÉRO de la fiche est lu (dans le cache,
  // sans Firehouse), après une courte attente : « 📄 Voir la fiche » (la page lit la fiche au clic). Le résumé de
  // Firehouse n'est montré que si la boutique n'en a pas donné (`resumeBoutique` : jamais deux résumés).
  import { goto } from '$app/navigation';
  import { api } from '$lib/api';

  let { carte, resumeBoutique = 'sans' }: { carte: number; resumeBoutique?: 'attente' | 'avec' | 'sans' } = $props();
  let ficheId = $state<number | null>(null);
  let resume = $state<string | null>(null);

  $effect(() => {
    const id = carte;
    ficheId = null;
    let annule = false;
    // Une courte attente : en parcourant la grille, seule la carte où l'on s'arrête est lue.
    const minuterie = setTimeout(() => {
      api
        .ficheDeLaCarte(id)
        .then((f) => {
          if (!annule) ficheId = f;
        })
        .catch(() => {});
    }, 300);
    return () => {
      annule = true;
      clearTimeout(minuterie);
    };
  });

  // Le résumé de Firehouse, seulement quand la boutique n'en a pas (la fiche complète n'est lue que dans ce cas).
  $effect(() => {
    const f = ficheId;
    const besoin = resumeBoutique === 'sans';
    resume = null;
    if (f === null || !besoin) return;
    let annule = false;
    api
      .fiche(f)
      .then((lue) => {
        if (!annule) resume = lue.fiche.resume || null;
      })
      .catch(() => {});
    return () => {
      annule = true;
    };
  });
</script>

{#if ficheId !== null}
  <div class="fiche">
    {#if resume}<p class="resume">{resume}</p>{/if}
    <button class="btn grand" onclick={() => ficheId !== null && goto(`/jeu/${ficheId}`)}>📄 Voir la fiche</button>
  </div>
{/if}

<style>
  .fiche {
    display: grid;
    gap: calc(6 * var(--u));
  }
  .fiche p {
    margin: 0;
  }
  .resume {
    white-space: pre-line;
  }
  .grand {
    min-height: calc(44 * var(--u));
    font-size: calc(14 * var(--u));
  }
</style>
