<script lang="ts">
  // 🎯 M5a (04/12, contrat 1.63 lot 4a) : la section « 🎯 Trainer » de la page des mods d'un jeu PC, au bureau comme au
  // canapé (à la manette : de simples boutons). Le trainer retenu par Firehouse, son verdict en mots simples, ses
  // touches (touche → effet), « Installer le trainer » (un accord unique), le retirer, « Lancer le trainer avec le jeu »
  // (oui/non), et « 🎯 Jouer avec le trainer ». Jamais un chemin ni un nom de fichier technique ; aucune couleur en dur.
  // MS3a (y, Seb 14/12) : le trainer (`TrainerJeu`) appartient à la page, qui le lit et le relit ; ce bloc ne fait que le
  // montrer. TM2 (16/12) : un seul endroit, l'onglet « 🎯 Triches » de la page « 🎯 Triches et mods » (PageTriches), posé
  // ou non — la section y porte son titre « 🎯 Trainer ». Après une installation, le focus va sur « 🎯 Jouer avec le
  // trainer » (jamais perdu à la manette).
  // Revue TM2 : pendant une action, les boutons restent focalisables (`aria-disabled`, jamais `disabled` : la manette ne
  // perd pas la sélection) ; après une action, réussie ou non, le focus est rendu dans le bloc. Le jeu de Nexus pas
  // encore connu : la page le demande elle-même au cœur (`nexus`) ; à choisir, « 📚 Choisir le jeu dans « Trouver des
  // mods » » (`versTrouver`).
  import { tick } from 'svelte';
  import { jouer, lancementImpossible } from '$lib/ludotheque/jeu.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { CLAVIER_AU_CANAPE, libelleInstaller, lignesTouches, NEXUS_A_CHOISIR, NEXUS_INCONNU, NEXUS_SOUS_JEU_A_CHOISIR, nomTrainer, REFUS_CANAPE, resumeTrainer, SANS_JEU_NEXUS, SANS_TOUCHES, trainerPose } from './trainer';
  import type { TrainerJeu } from './trainer.svelte';

  let {
    t,
    jeu,
    canape = false,
    nexus = null,
    versTrouver,
  }: {
    t: TrainerJeu;
    jeu: number;
    canape?: boolean;
    /** Ce que le cœur a répondu sur le jeu de Nexus (`null` : pas encore demandé, ou en échec). */
    nexus?: 'a_choisir' | 'a_choisir_sous_jeu' | 'inconnu' | null;
    /** L'onglet « 📚 Trouver des mods » de la même page (où le jeu de Nexus se choisit). */
    versTrouver?: () => void;
  } = $props();

  let racine = $state<HTMLElement | null>(null);

  // Grisé comme « ▶ Jouer » : une partie, un lancement ou un émulateur ouvert seul (`lancementImpossible`).
  const partieEnCours = $derived(lancementImpossible());

  const ACTIFS = 'button:not(:disabled):not([aria-disabled="true"])';
  /** Rend le focus dans le bloc : `cible` (un sélecteur), sinon le premier bouton actif du bloc, sinon l'onglet choisi.
   * `forcer` faux : seulement si le focus est perdu (sur la page, ou sur un élément disparu). */
  async function rendreFocus(cible: string | null, forcer: boolean) {
    await tick();
    const a = document.activeElement;
    if (!forcer && a && a !== document.body && a.isConnected) return;
    const e =
      (cible ? racine?.querySelector<HTMLElement>(cible) : null) ??
      racine?.querySelector<HTMLElement>(ACTIFS) ??
      document.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]');
    if (e) selectionner(e);
  }

  /** ⬇ Installer (ou ⬆ mettre à jour) : ensuite (relu par `TrainerJeu.installer`), le focus va sur le premier bouton
   * actif du bloc (« 🎯 Jouer avec le trainer ») ; en échec, il reste (ou revient) dans le bloc : jamais perdu. */
  async function installer() {
    if (t.occupe) return;
    const ok = await t.installer();
    await rendreFocus(null, ok);
  }

  /** 🗑 Retirer : retiré, ses boutons « posé » disparaissent ; la sélection va à « ⬇ Installer le trainer », sinon au
   * premier bouton actif du bloc ; refusé : elle reste (ou revient) dans le bloc. */
  async function retirer() {
    if (t.occupe) return;
    await t.retirer();
    await rendreFocus(`[data-action="trainer-installer"]:not(:disabled)`, false);
  }

  async function basculer(f: () => Promise<void>) {
    if (t.occupe) return;
    await f();
    await rendreFocus(null, false);
  }

  function jouerAvec() {
    if (t.occupe) return;
    void jouer(jeu, undefined, undefined, undefined, true);
  }

  const v = $derived(t.vu);
  const pose = $derived(trainerPose(v));
  const touches = $derived(v ? lignesTouches(v.touches) : []);
</script>

<div class="bloc-trainer" bind:this={racine}>
{#if v?.etat === 'sans_jeu_nexus'}
  <!-- Le jeu de Nexus pas encore connu : dit (jamais une section cachée en silence). -->
  {#if nexus === 'inconnu'}
    <p class="muted">{NEXUS_INCONNU}</p>
  {:else if nexus === 'a_choisir' || nexus === 'a_choisir_sous_jeu'}
    <p class="muted">{nexus === 'a_choisir_sous_jeu' ? NEXUS_SOUS_JEU_A_CHOISIR : NEXUS_A_CHOISIR}</p>
    {#if versTrouver}
      <div class="actions"><button class="btn petit" data-action="trainer-vers-trouver" onclick={versTrouver}>📚 Choisir le jeu dans « Trouver des mods »</button></div>
    {/if}
  {:else}
    <p class="muted">{SANS_JEU_NEXUS}</p>
  {/if}
{:else if v && v.etat !== 'aucun'}
  <div class="trainer">
    {#if v.etat === 'pret'}<p class="resume">{nomTrainer(v)}</p>{/if}
    {#if v.etat === 'refuse'}
      <p class="bord alerte">{v.message}</p>
    {:else}
      {#each resumeTrainer(v) as l (l)}<p class="muted">{l}</p>{/each}
      {#if v.probleme_pc}<p class="bord err">⚠ {v.probleme_pc}</p>{/if}
      {#if canape && v.refuse_au_canape}<p class="bord alerte">🖥 {REFUS_CANAPE}</p>{/if}
      {#if canape}<p class="muted">{CLAVIER_AU_CANAPE}</p>{/if}
      <div class="touches">
        <p class="muted">🎮 Ses touches :</p>
        {#if touches.length}
          <!-- Chaque ligne se sélectionne à la manette (lisible, rien à déclencher). -->
          <ul>
            {#each touches as l (l)}
              <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
              <li tabindex="0">{l}</li>
            {/each}
          </ul>
        {:else}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <p class="muted" tabindex="0">{SANS_TOUCHES}</p>
        {/if}
      </div>
      <!-- Pendant une action : `aria-disabled` (le bouton garde la sélection) ; une impossibilité durable : `disabled`. -->
      <div class="actions">
        {#if v.outil?.etat !== 'deja_pose'}
          <button class="btn petit" data-action="trainer-installer" onclick={installer} aria-disabled={t.occupe} disabled={!!v.probleme_pc || partieEnCours}>{libelleInstaller(v)}</button>
        {/if}
        {#if pose}
          <button
            class="btn petit"
            data-action="trainer-jouer"
            onclick={jouerAvec}
            aria-disabled={t.occupe}
            disabled={partieEnCours || !!v.probleme_pc || (canape && v.refuse_au_canape)}>🎯 Jouer avec le trainer</button
          >
          <button
            class="btn petit"
            aria-pressed={v.avec_le_jeu}
            data-action="trainer-avec-le-jeu"
            onclick={() => basculer(() => t.basculerAvecLeJeu())}
            aria-disabled={t.occupe}
            disabled={canape && v.refuse_au_canape}>{v.avec_le_jeu ? '☑' : '☐'} Lancer le trainer avec le jeu</button
          >
          {#if v.sans_sauvegarde}
            <button class="btn petit" data-action="trainer-sans-sauvegarde" onclick={() => basculer(() => t.basculerSansSauvegarde())} aria-disabled={t.occupe}
              >🛟 Me redemander pour les sauvegardes</button
            >
          {/if}
          <button class="btn petit danger" data-action="trainer-retirer" onclick={retirer} aria-disabled={t.occupe} disabled={partieEnCours}>🗑 Retirer le trainer</button>
        {/if}
      </div>
    {/if}
  </div>
{:else if t.erreur}
  <p class="muted">⚠ {t.erreur}</p>
{/if}
</div>

<style>
  .bloc-trainer,
  .trainer {
    display: grid;
    gap: calc(4 * var(--u));
  }
  .resume {
    font-weight: 600;
  }
  .actions {
    display: flex;
    gap: calc(6 * var(--u));
    flex-wrap: wrap;
  }
  .touches ul {
    margin: 0;
    padding-left: calc(20 * var(--u));
    display: grid;
    gap: calc(2 * var(--u));
    overflow-wrap: anywhere;
  }
  .bord {
    padding: calc(6 * var(--u)) calc(10 * var(--u));
    border-left: calc(3 * var(--u)) solid var(--line);
    border-radius: calc(4 * var(--u));
    overflow-wrap: anywhere;
  }
  .bord.err {
    border-left-color: var(--err);
    background: color-mix(in srgb, var(--err) 10%, transparent);
  }
  .bord.alerte {
    border-left-color: var(--warn);
    background: color-mix(in srgb, var(--warn) 10%, transparent);
  }
  [aria-disabled='true'] {
    opacity: 0.6;
    cursor: default;
  }
  /* La cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
  p {
    margin: 0;
  }
</style>
