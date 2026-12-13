<script lang="ts">
  // 🗂 Une barre d'onglets (modèle ARIA « tablist »), extraite de la liste commune des mods (`ListeMods.svelte`, MS2,
  // 13/12) pour servir aussi à la barre du haut de la page des mods d'un jeu PC (« 🧩 Installés | 📚 Trouver des mods |
  // 📦 Packs »). Au bureau : gauche / droite (en boucle), Début / Fin ; l'onglet atteint est choisi tout de suite, et seul
  // l'onglet choisi reçoit Tab. Au canapé : la croix atteint chaque onglet (navigation par la géométrie), A le choisit
  // (un clic) — jamais rien sur le focus seul (leçon 13/12 : pas d'action sur `onfocus`).
  import { tick } from 'svelte';
  import type { ChoixListe } from './sourceMods';

  let {
    onglets,
    choisi,
    etiquette,
    canape,
    choisir,
    libelle = (o: ChoixListe) => o.libelle,
    attribut = 'onglet',
    prefixeId,
    idPanneau,
    grande = false,
  }: {
    onglets: ChoixListe[];
    /** La clé de l'onglet choisi. */
    choisi: string;
    /** Le nom de la barre, dit par le lecteur d'écran (« Sortes de mods »). */
    etiquette: string;
    canape: boolean;
    /** Un onglet est choisi (clic, A, ou flèche au bureau). */
    choisir: (cle: string) => unknown;
    /** Le texte d'un onglet (avec son nombre, par exemple). */
    libelle?: (o: ChoixListe) => string;
    /** Le nom de l'attribut `data-…` qui porte la clé de l'onglet (`onglet` : `data-onglet="…"`). */
    attribut?: string;
    /** Donné : chaque onglet a l'identifiant `<prefixeId>-onglet-<clé>` (le panneau s'y rattache par aria-labelledby). */
    prefixeId?: string;
    /** L'identifiant du panneau (role="tabpanel") que l'onglet choisi commande. */
    idPanneau?: string;
    /** La barre du haut d'une page : l'allure d'onglets (texte plus grand, filet dessous, l'onglet choisi souligné). */
    grande?: boolean;
  } = $props();

  let racine = $state<HTMLElement | null>(null);

  /** Au bureau, la barre suit le modèle ARIA : gauche / droite (en boucle), Début / Fin ; l'onglet atteint est choisi
   * tout de suite et reçoit le focus (même si la barre a été redessinée entre-temps). */
  async function surTouche(e: KeyboardEvent) {
    if (canape) return;
    const l = onglets;
    const i = l.findIndex((o) => o.cle === choisi);
    const j =
      e.key === 'ArrowRight' ? (i + 1) % l.length : e.key === 'ArrowLeft' ? (i - 1 + l.length) % l.length : e.key === 'Home' ? 0 : e.key === 'End' ? l.length - 1 : -1;
    if (j < 0) return;
    e.preventDefault();
    const o = l[j];
    await choisir(o.cle);
    await tick();
    const ou: ParentNode = racine?.isConnected ? racine : document;
    ou.querySelector<HTMLElement>(`[role="tab"][data-${attribut}="${o.cle}"]`)?.focus();
  }
</script>

<div class="onglets" class:grande role="tablist" aria-label={etiquette} bind:this={racine}>
  {#each onglets as o (o.cle)}
    <button
      class={grande ? 'onglet' : 'btn petit'}
      role="tab"
      {...{ [`data-${attribut}`]: o.cle }}
      id={prefixeId ? `${prefixeId}-onglet-${o.cle}` : undefined}
      aria-selected={choisi === o.cle}
      aria-controls={idPanneau && choisi === o.cle ? idPanneau : undefined}
      tabindex={canape ? undefined : choisi === o.cle ? 0 : -1}
      onclick={() => choisir(o.cle)}
      onkeydown={surTouche}
    >
      {libelle(o)}
    </button>
  {/each}
</div>

<style>
  .onglets {
    display: flex;
    gap: calc(6 * var(--u));
    flex-wrap: wrap;
  }
  /* L'onglet choisi : la sélection de la charte (jamais la couleur seule : aria-selected est dit, et le contour reste
     celui du focus). */
  [role='tab'][aria-selected='true'] {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    border-color: var(--accent);
    font-weight: 600;
  }
  /* Les petits boutons : la cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
  /* MS2 : la barre du haut, en vrais onglets — un filet sous la barre, l'onglet choisi souligné de l'accent (jetons de la
     charte seulement : --line, --accent, --ink, --dim). */
  .grande {
    gap: 0 calc(4 * var(--u));
    border-bottom: 1px solid var(--line);
  }
  .onglet {
    min-height: var(--cible-min);
    padding: calc(8 * var(--u)) calc(16 * var(--u));
    margin-bottom: -1px;
    background: none;
    border: none;
    border-bottom: calc(3 * var(--u)) solid transparent;
    border-radius: calc(6 * var(--u)) calc(6 * var(--u)) 0 0;
    color: var(--dim);
    font: inherit;
    font-size: calc(16 * var(--u));
    font-weight: 600;
    cursor: pointer;
  }
  .onglet:hover {
    color: var(--ink);
    border-bottom-color: var(--line);
  }
  .grande [role='tab'][aria-selected='true'] {
    color: var(--ink);
    border-bottom-color: var(--accent);
  }
</style>
