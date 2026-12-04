<script lang="ts">
  // 🧩 Le résumé des mods d'un jeu PC (M2a, 03/12 ; ✅ Seb 26/11 : « la bande de droite ne garde qu'un résumé et un
  // bouton pour ouvrir la fenêtre ») : sur la fiche (bureau) et dans « ⚙ Réglages du jeu » (canapé, à la manette).
  // « N mods posés par Frogtend · N anciens mods rangés », ce qui ne peut pas attendre (Vortex encore là, un retrait
  // interrompu), et « 🧩 Gérer les mods », qui ouvre la page des mods du jeu. Pour n'importe quel jeu PC ; invisible
  // s'il n'y a rien à gérer (ni mods possibles, ni anciens mods de Vortex).
  import { goto } from '$app/navigation';
  import { api, type EtatVortex } from '$lib/api';
  import { adressePageModsPc, reprendreRetourMods, retenirRetourMods } from '$lib/contenus/pageMods';
  import { etat } from '$lib/etat.svelte';
  import { lancementImpossible, modsPcPossibles } from '$lib/ludotheque/jeu.svelte';
  import { auCanape } from '$lib/taodbox/canape';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { tick, untrack } from 'svelte';
  import { modsSeulement, resumeModsPc, urgenceVortex } from './modsPc';
  import { blocVortexVisible } from './vortex';

  let { id, titre }: { id: number; titre: string } = $props();

  let poses = $state<number | null>(null);
  let vortex = $state<EtatVortex | null>(null);
  let possibles = $state(false);
  let charge = $state(false);
  let bouton = $state<HTMLButtonElement | null>(null);
  // Au retour de la page des mods : le focus revient sur « Gérer les mods » (consommé une seule fois).
  let retour = $state(reprendreRetourMods(untrack(() => id)));

  /** Chaque lecture (autre jeu, autre profil, fin de partie) : ce qui arrive d'une lecture d'avant est jeté. */
  let lecture = 0;
  async function lire() {
    const g = ++lecture;
    const jeu = id;
    const ok = modsPcPossibles(jeu);
    const [n, e] = await Promise.all([
      // Un échec, même immédiat, ne casse jamais le résumé.
      // M3a : les outils posés (REFramework…) ne sont pas comptés parmi les mods.
      ok ? Promise.resolve().then(() => api.modsInstalles(jeu)).then((l) => modsSeulement(l).length, () => null) : Promise.resolve(0),
      Promise.resolve()
        .then(() => api.modsVortexEtat(jeu))
        .catch(() => null),
    ]);
    if (g !== lecture) return;
    possibles = ok;
    poses = n;
    vortex = e;
    charge = true;
  }

  $effect(() => {
    // `modsPcPossibles` se relit aussi quand le jeu arrive dans la liste du PC (ou change d'émulateur).
    void [id, etat.profilOuvert?.id, modsPcPossibles(id)];
    untrack(() => {
      charge = false;
      void lire();
    });
  });

  // Une partie finie : relu (le jeu a pu changer, GOG Galaxy a pu s'ouvrir). Une valeur simple (leçon du 28/10).
  const partieEnCours = $derived(lancementImpossible());
  let partieAvant = false;
  $effect(() => {
    const p = partieEnCours;
    if (partieAvant && !p) untrack(() => void lire());
    partieAvant = p;
  });

  $effect(() => {
    if (!retour || !bouton) return;
    retour = false;
    const b = bouton;
    tick().then(() => {
      const a = document.activeElement as HTMLElement | null;
      // Jamais volé à ce que la personne a choisi entre-temps (sauf « ← Retour », posé d'office au canapé).
      if (a && a !== document.body && a !== document.documentElement && a.textContent?.trim() !== '← Retour') return;
      if (auCanape()) selectionner(b);
      else b.focus();
    });
  });

  const visible = $derived(charge && (possibles || blocVortexVisible(vortex)));
  const urgence = $derived(urgenceVortex(vortex));

  function ouvrirPage() {
    retenirRetourMods(id);
    goto(adressePageModsPc(id, titre, auCanape()));
  }
</script>

{#if visible}
  <div class="mods cx-block">
    <p class="titre">🧩 Mods : <span aria-live="polite">{poses === null ? 'les mods posés n’ont pas pu être lus' : resumeModsPc(poses, vortex)}</span></p>
    {#if urgence}<p class="bord">{urgence}</p>{/if}
    <div class="actions">
      <button class="btn" bind:this={bouton} onclick={ouvrirPage}>🧩 Gérer les mods</button>
    </div>
  </div>
{/if}

<style>
  .mods {
    display: grid;
    gap: calc(6 * var(--u));
  }
  .titre {
    font-weight: 600;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  /* Ce qui ne peut pas attendre : une bordure à gauche, aux couleurs du thème (jamais une couleur en dur). */
  .bord {
    padding: calc(6 * var(--u)) calc(10 * var(--u));
    border-left: calc(3 * var(--u)) solid var(--warn);
    border-radius: calc(4 * var(--u));
    background: color-mix(in srgb, var(--warn) 10%, transparent);
  }
  .actions {
    display: flex;
    gap: calc(6 * var(--u));
    flex-wrap: wrap;
  }
</style>
