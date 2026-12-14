<script lang="ts">
  // 🎯 M5a (04/12, contrat 1.63 lot 4a) : la section « 🎯 Trainer » de la page des mods d'un jeu PC, au bureau comme au
  // canapé (à la manette : de simples boutons). Le trainer retenu par Firehouse, son verdict en mots simples, ses
  // touches (touche → effet), « Installer le trainer » (un accord unique), le retirer, « Lancer le trainer avec le jeu »
  // (oui/non), et « 🎯 Jouer avec le trainer ». Jamais un chemin ni un nom de fichier technique ; aucune couleur en dur.
  // MS3a (y, Seb 14/12) : le trainer (`TrainerJeu`) appartient à la page, qui le lit et le relit ; ce bloc ne fait que le
  // montrer — dans « 🧩 Installés » une fois posé (`lieu: 'installes'`), sinon dans « 📚 Trouver des mods ». Juste posé
  // depuis « Trouver des mods », il y reste le temps de dire où il est, avec « 🧩 Voir dans Installés » (le focus va
  // sur ce bouton : jamais perdu à la manette).
  import { tick } from 'svelte';
  import { jouer, lancementImpossible } from '$lib/ludotheque/jeu.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { CLAVIER_AU_CANAPE, libelleInstaller, lignesTouches, nomTrainer, REFUS_CANAPE, resumeTrainer, SANS_JEU_NEXUS, SANS_TOUCHES, trainerPose } from './trainer';
  import type { TrainerJeu } from './trainer.svelte';

  /** `avantInstaller` : appelé juste avant l'installation (la page garde alors le bloc où il est) ; `apresInstaller` :
   * appelé après, avec sa réussite ; `versInstalles` : passer à « 🧩 Installés ». */
  let {
    t,
    jeu,
    canape = false,
    lieu = 'installes',
    avantInstaller,
    apresInstaller,
    versInstalles,
  }: {
    t: TrainerJeu;
    jeu: number;
    canape?: boolean;
    lieu?: 'installes' | 'trouver';
    avantInstaller?: () => void;
    apresInstaller?: (ok: boolean) => void;
    versInstalles?: () => void;
  } = $props();

  // Grisé comme « ▶ Jouer » : une partie, un lancement ou un émulateur ouvert seul (`lancementImpossible`).
  const partieEnCours = $derived(lancementImpossible());

  /** ⬇ Installer (ou ⬆ mettre à jour) : la page garde le bloc ici le temps de l'installation (`apresInstaller` dit si
   * elle a réussi). Ensuite, le focus va sur « 🧩 Voir dans Installés » (depuis « Trouver des mods »), sinon sur
   * « 🎯 Jouer avec le trainer » (une mise à jour depuis « Installés »), sinon sur l'onglet choisi : jamais perdu. */
  async function installer() {
    avantInstaller?.();
    const ok = await t.installer();
    apresInstaller?.(ok);
    if (!ok) return;
    await tick();
    const cible =
      document.querySelector<HTMLElement>('[data-action="trainer-voir-installes"]') ??
      document.querySelector<HTMLElement>('[data-action="trainer-jouer"]') ??
      document.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]');
    if (cible) selectionner(cible);
  }

  /** 🗑 Retirer : retiré, le bloc quitte « Installés » ; la sélection va à l'onglet en cours (jamais dans le vide). */
  async function retirer() {
    if (!(await t.retirer())) return;
    await tick();
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const cible = document.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]');
    if (cible) selectionner(cible);
  }

  const v = $derived(t.vu);
  const pose = $derived(trainerPose(v));
  const touches = $derived(v ? lignesTouches(v.touches) : []);
</script>

{#if v?.etat === 'sans_jeu_nexus'}
  <!-- Le jeu de Nexus pas encore connu : dit (jamais une section cachée en silence) ; il se choisit dans cet onglet. -->
  <p class="muted">{SANS_JEU_NEXUS}</p>
{:else if v && v.etat !== 'aucun' && lieu === 'trouver' && pose}
  <!-- Juste posé depuis « Trouver des mods » : dit où il est, le bouton prend la place de « Installer ». -->
  <div class="actions trainer-ligne">
    <p>🎯 « {nomTrainer(v)} » est installé : il est dans « 🧩 Installés », avec « 🎯 Jouer avec le trainer ».</p>
    {#if versInstalles}<button class="btn petit" data-action="trainer-voir-installes" onclick={versInstalles}>🧩 Voir dans Installés</button>{/if}
  </div>
{:else if v && v.etat !== 'aucun'}
  <section class="trainer" aria-label="Trainer">
    <p class="resume">🎯 {v.etat === 'pret' ? nomTrainer(v) : 'Trainer'}</p>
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
      <div class="actions">
        {#if v.outil?.etat !== 'deja_pose'}
          <button class="btn petit" data-action="trainer-installer" onclick={installer} disabled={t.occupe || !!v.probleme_pc || partieEnCours}>{libelleInstaller(v)}</button>
        {/if}
        {#if pose}
          <button
            class="btn petit"
            data-action="trainer-jouer"
            onclick={() => jouer(jeu, undefined, undefined, undefined, true)}
            disabled={t.occupe || partieEnCours || !!v.probleme_pc || (canape && v.refuse_au_canape)}>🎯 Jouer avec le trainer</button
          >
          <button
            class="btn petit"
            aria-pressed={v.avec_le_jeu}
            data-action="trainer-avec-le-jeu"
            onclick={() => t.basculerAvecLeJeu()}
            disabled={t.occupe || (canape && v.refuse_au_canape)}>{v.avec_le_jeu ? '☑' : '☐'} Lancer le trainer avec le jeu</button
          >
          {#if v.sans_sauvegarde}
            <button class="btn petit" data-action="trainer-sans-sauvegarde" onclick={() => t.basculerSansSauvegarde()} disabled={t.occupe}
              >🛟 Me redemander pour les sauvegardes</button
            >
          {/if}
          <button class="btn petit danger" data-action="trainer-retirer" onclick={retirer} disabled={t.occupe || partieEnCours}>🗑 Retirer le trainer</button>
        {/if}
      </div>
    {/if}
  </section>
{:else if t.erreur}
  <p class="muted">🎯 Trainer : {t.erreur}</p>
{/if}

<style>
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
  .trainer-ligne {
    align-items: center;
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
