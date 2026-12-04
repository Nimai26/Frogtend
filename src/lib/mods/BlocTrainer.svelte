<script lang="ts">
  // 🎯 M5a (04/12, contrat 1.63 lot 4a) : la section « 🎯 Trainer » de la page des mods d'un jeu PC, au bureau comme au
  // canapé (à la manette : de simples boutons). Le trainer retenu par Firehouse, son verdict en mots simples, ses
  // touches (touche → effet), « Installer le trainer » (un accord unique), le retirer, « Lancer le trainer avec le jeu »
  // (oui/non), et « 🎯 Jouer avec le trainer ». Jamais un chemin ni un nom de fichier technique ; aucune couleur en dur.
  import { untrack } from 'svelte';
  import { jouer, lancementImpossible } from '$lib/ludotheque/jeu.svelte';
  import { libelleInstaller, lignesTouches, nomTrainer, resumeTrainer, SANS_TOUCHES } from './trainer';
  import { TrainerJeu } from './trainer.svelte';

  let { jeu, profil, canape = false }: { jeu: number; profil: string | null; canape?: boolean } = $props();

  const t = new TrainerJeu();
  // Un autre jeu ou un autre profil : tout est relu (jamais le trainer d'un autre profil).
  $effect(() => {
    const [j, p] = [jeu, profil];
    void p;
    untrack(() => void t.ouvrir(j));
  });

  // Une partie finie : relu (le trainer a pu être confirmé, ou retiré).
  const partieEnCours = $derived(lancementImpossible());
  let avant = false;
  $effect(() => {
    const p = partieEnCours;
    if (avant && !p) untrack(() => void t.relire());
    avant = p;
  });

  const v = $derived(t.vu);
  const pose = $derived(!!v?.outil && v.outil.etat !== 'a_poser');
  const touches = $derived(v ? lignesTouches(v.touches) : []);
</script>

{#if v && v.etat !== 'sans_jeu_nexus' && v.etat !== 'aucun'}
  <section class="trainer" aria-label="Trainer">
    <p class="resume">🎯 {v.etat === 'pret' ? nomTrainer(v) : 'Trainer'}</p>
    {#if v.etat === 'refuse'}
      <p class="bord alerte">{v.message}</p>
    {:else}
      {#each resumeTrainer(v) as l (l)}<p class="muted">{l}</p>{/each}
      {#if v.probleme_pc}<p class="bord err">⚠ {v.probleme_pc}</p>{/if}
      {#if canape && v.refuse_au_canape}<p class="bord alerte">🖥 Ce trainer demande une autorisation de Windows qu’on ne donne pas à la manette : lance-le depuis le bureau.</p>{/if}
      <div class="touches">
        <p class="muted">🎮 Ses touches :</p>
        {#if touches.length}
          <ul>
            {#each touches as l (l)}<li>{l}</li>{/each}
          </ul>
        {:else}
          <p class="muted">{SANS_TOUCHES}</p>
        {/if}
      </div>
      <div class="actions">
        {#if v.outil?.etat !== 'deja_pose'}
          <button class="btn petit" data-cle="trainer-installer" onclick={() => t.installer()} disabled={t.occupe || !!v.probleme_pc || partieEnCours}>{libelleInstaller(v)}</button>
        {/if}
        {#if pose}
          <button
            class="btn petit"
            data-cle="trainer-jouer"
            onclick={() => jouer(jeu, undefined, undefined, undefined, true)}
            disabled={t.occupe || partieEnCours || !!v.probleme_pc || (canape && v.refuse_au_canape)}>🎯 Jouer avec le trainer</button
          >
          <button class="btn petit" aria-pressed={v.avec_le_jeu} data-cle="trainer-avec" onclick={() => t.basculerAvecLeJeu()} disabled={t.occupe}
            >{v.avec_le_jeu ? '☑' : '☐'} Lancer le trainer avec le jeu</button
          >
          <button class="btn petit danger" data-cle="trainer-retirer" onclick={() => t.retirer()} disabled={t.occupe || partieEnCours}>🗑 Retirer le trainer</button>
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
