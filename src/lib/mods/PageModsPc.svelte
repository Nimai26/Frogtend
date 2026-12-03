<script lang="ts">
  // 🧩 La page des mods d'un jeu PC (M2a, 03/12 ; ✅ Seb 26/11 « une fenêtre dédiée aux mods d'un jeu ») :
  // `?jeu=<id>&titre=…&sorte=pc`, servie par `/mods` (bureau) et `/taodbox/mods` (canapé, à la manette). La liste
  // commune `ListeMods` (onglets, filtres, recherche, paquets, clavier, manette, focus) avec la source `ModsPcJeu` :
  // les mods posés par Frogtend, ceux que Firehouse propose, et les anciens mods de Vortex (remis, rangés).
  // Pour N'IMPORTE QUEL jeu PC : rien ici n'est propre à un jeu. Le retrait de Vortex lui-même (Vortex encore là, un
  // retrait interrompu, un refus) reste le bloc du lot M1, montré en tête seulement dans ce cas.
  // M2b (03/12) : les anciennes archives de mods (onglet « 🗂 Anciens téléchargements ») et « 🔎 Reconnaître mes anciens
  // mods », au bureau comme au canapé (au canapé, le dossier se choisit dans une liste à la manette), « ⏹ Arrêter » la
  // lecture, « 🔁 Changer de jeu Nexus ».
  import { page } from '$app/state';
  import { taille } from '$lib/api';
  import { motifIncomplet, resumeAnciens } from './anciens';
  import type { ModPcVu } from './modsPc';
  import ListeMods from '$lib/contenus/ListeMods.svelte';
  import { ident, type CtxLigne } from '$lib/contenus/sourceMods';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { etat } from '$lib/etat.svelte';
  import { lancementImpossible, modsPcPossibles } from '$lib/ludotheque/jeu.svelte';
  import { tele } from '$lib/ludotheque/telechargements.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { tick, untrack } from 'svelte';
  import BlocModsVortex from './BlocModsVortex.svelte';
  import { blocVortexEnTete, commandePc, detailPc, libelleCommandePc, resumeModsPc } from './modsPc';
  import { ModsPcJeu } from './modsPc.svelte';
  import { encoreOuvert, lignesRetrait, nb } from './vortex';

  const jeu = $derived(Number(page.url.searchParams.get('jeu')));
  const titre = $derived(page.url.searchParams.get('titre') ?? '');
  const canape = $derived(page.url.pathname.startsWith('/taodbox'));
  const profil = $derived(etat.profilOuvert?.id ?? null);

  const ms = new ModsPcJeu();
  const idMotif = 'mods-pc-motif';
  let boutonVerifier = $state<HTMLButtonElement | null>(null);
  let boutonArreter = $state<HTMLButtonElement | null>(null);
  // La lecture commence : « ⏹ Arrêter » prend la sélection (à la manette comme au clavier).
  $effect(() => {
    if (ms.enLecture && boutonArreter) untrack(() => selectionner(boutonArreter!));
  });
  /** « 📋 Ce que le retrait de Vortex a fait » : replié d'office (✅ Seb 25/11 : le long bilan ne reste pas affiché). */
  let bilanOuvert = $state(false);

  // Un autre jeu, un autre profil, ou le jeu qui devient (ou cesse d'être) modifiable — la liste des jeux du PC arrivée,
  // un émulateur choisi : tout est relu (la liste commune remet sa vue à zéro de son côté).
  const possibles = $derived(modsPcPossibles(jeu));
  $effect(() => {
    const [j, p, ok] = [jeu, profil, possibles];
    void p;
    untrack(() => ms.ouvrir(j, titre, ok));
  });

  // Une partie finie : tout est relu (le jeu a pu changer, GOG Galaxy a pu s'ouvrir). Une valeur simple (leçon 28/10).
  const partieEnCours = $derived(lancementImpossible());
  let partieAvant = false;
  $effect(() => {
    const p = partieEnCours;
    if (partieAvant && !p) untrack(() => void ms.relire());
    partieAvant = p;
  });

  const enTete = $derived(blocVortexEnTete(ms.vortex));

  function agir(x: ModPcVu, c: CtxLigne<ModPcVu>) {
    c.garder([x.cle]);
    return ms.agir(x);
  }

  /** « 🔁 C'est fait, revérifier » (GOG Galaxy ou Vortex fermé) : tout est relu ; s'il bloque encore, c'est dit. */
  async function reverifier() {
    await ms.relire();
    await tick();
    const reste = encoreOuvert(ms.vortex?.verrou ?? null);
    if (reste) {
      toast(reste, 'alerte');
      if (boutonVerifier?.isConnected) selectionner(boutonVerifier);
    }
  }
</script>

{#snippet commande(x: ModPcVu, c: CtxLigne<ModPcVu>)}
  {#if commandePc(x)}
    <!-- Une commande grisée (partie en cours, GOG Galaxy ouvert, retrait interrompu) désigne son motif, toujours présent
         en tête de page. Le nom du mod est dans le nom du bouton (le lecteur d'écran dit sur quoi il agit). -->
    <button
      class="btn petit"
      class:danger={commandePc(x) === 'retirer'}
      data-commande
      data-sorte="commande"
      tabindex={c.tab(x, 'commande')}
      aria-label={`${libelleCommandePc(x)} : ${x.nom}`}
      aria-describedby={ms.motifDe(x) ? idMotif : undefined}
      disabled={ms.desactivee(x)}
      onclick={() => agir(x, c)}
      onfocus={() => c.surFocus(x, 'commande')}
      onkeydown={(e) => c.surTouche(e, x, 'commande')}>{libelleCommandePc(x)}</button
    >
  {/if}
{/snippet}

{#snippet sousLigne(x: ModPcVu)}
  <p class="muted" id={ident('etat', x)}>{detailPc(x)}</p>
{/snippet}

{#snippet fiche(x: ModPcVu, ou: 'ligne' | 'detail')}
  <!-- Le détail d'un mod : jamais un chemin, une clé ni un nom de fichier technique. -->
  {#if ou === 'detail'}<h2>{x.nom}</h2>{/if}
  {#if ou === 'detail'}<p>{detailPc(x)}</p>{/if}
  {#if x.description}<p class="description">Ce qu’il fait (en anglais) : {x.description}</p>{/if}
  {#if x.sorte === 'remis'}<p class="muted">Posé autrefois par Vortex, remis dans le jeu par Frogtend. « 🧹 Ranger » le remet à part, dans le dossier du jeu : rien n’est effacé.</p>{/if}
  {#if x.sorte === 'range'}<p class="muted">Posé autrefois par Vortex, rangé à part dans le dossier du jeu (rien n’est effacé). « ↩ Remettre » le remet dans le jeu.</p>{/if}
  {#if x.sorte === 'archive' && x.archive}<p class="muted">Ancienne archive de {taille(x.archive.taille)}, laissée par un ancien gestionnaire de mods. Frogtend ne fait que la lire : rien n’est téléchargé, rien n’est écrit dans le jeu.</p>{/if}
  {#if x.sorte === 'pose'}<p class="muted">Frogtend a gardé de côté les fichiers du jeu qu’il remplace : le retirer remet le jeu comme avant.</p>{/if}
{/snippet}

{#snippet etatPc()}
  <section class="etat" aria-label="Où en sont les mods">
    <p class="resume">🧩 <span aria-live="polite">{resumeModsPc(ms.poses.length, ms.vortex, ms.anciens)}</span></p>
    {#if !ms.possibles}
      <!-- Tant que la liste des jeux de ce PC n'est pas lue, rien n'est affirmé. -->
      {#if tele.charge}<p class="muted">Frogtend ne sait pas encore poser de mods dans ce jeu (sa boutique, ou un jeu lancé par un émulateur).</p>{/if}
    {:else}
      {#if ms.erreurPoses}<p class="muted">⚠ Les mods posés par Frogtend n’ont pas pu être lus : {ms.erreurPoses}</p>{/if}
      {#if ms.proposes === null}<p class="muted">📴 Firehouse ne répond pas : tu peux retirer un mod, pas en ajouter.</p>{/if}
      <p class="muted">Un mod est un ajout fait par des joueurs (image plus large, plus fluide, corrections…). Frogtend garde de côté tout ce qu’il remplace et peut tout retirer.</p>
    {/if}
    {#if ms.motifLignes}
      <!-- Le motif d'un verrou ou d'un retrait interrompu : toujours présent, les boutons grisés le désignent. Quand le
           bloc du lot M1 est en tête, il le dit déjà à l'écran : ici, seulement pour le lecteur d'écran. -->
      <p class={enTete ? 'annonce' : 'bord err'} id={idMotif}>{ms.motifLignes}</p>
    {/if}
    {#if ms.vortex?.verrou && !enTete}
      <div class="actions"><button class="btn petit" bind:this={boutonVerifier} onclick={reverifier} disabled={ms.action !== null}>🔁 C’est fait, revérifier</button></div>
    {/if}
    {#if enTete}
      <!-- Vortex encore là, un retrait interrompu ou un refus : le bloc du lot M1 (retrait, reprise, diagnostic), déplié ;
           les mods remis et rangés sont dans la liste ci-dessous. -->
      <BlocModsVortex id={jeu} {titre} deplie listes={false} onchange={() => ms.relire()} />
    {/if}
    {#if ms.vortex?.retires.length && ms.vortex.retrait}
      {@const r = ms.vortex.retrait}
      <!-- Le bilan du retrait (lot M1) : atteignable, jamais affiché en permanence. -->
      <div class="actions">
        <button class="btn petit" aria-expanded={bilanOuvert} aria-controls="mods-pc-bilan" onclick={() => (bilanOuvert = !bilanOuvert)}
          >📋 Ce que le retrait de Vortex a fait {bilanOuvert ? '▴' : '▾'}</button
        >
      </div>
      {#if bilanOuvert}
        <div class="bilan" id="mods-pc-bilan">
          {#each lignesRetrait({ mods: ms.vortex.retires.length, laisses: r.laisses, laisses_rompus: r.laisses_rompus, sauvegardes_vortex: r.sauvegardes_vortex }) as l, i (i)}
            <p class:muted={i > 0 && !l.startsWith('⚠') && !l.startsWith('Désinstalle')}>{l}</p>
          {/each}
        </div>
      {/if}
    {/if}
    <!-- M2b : les anciens téléchargements de mods (lecture seule). -->
    <div class="anciens">
      {#if ms.anciens?.archives.length}<p class="muted">🗂 {resumeAnciens(ms.anciens)}.</p>{/if}
      {#if motifIncomplet(ms.anciens)}<p class="bord err">⚠ La dernière reconnaissance n’est pas allée au bout, {motifIncomplet(ms.anciens)}</p>{/if}
      {#if !etat.pc.dossierAnciensMods}
        <p class="muted">🗂 Des mods téléchargés autrefois (par exemple par Vortex) ? Frogtend peut les reconnaître sur Nexus Mods : il te demandera d’abord leur dossier.</p>
      {/if}
      <div class="actions">
        {#if ms.enLecture}
          <!-- Joignable à la manette : il prend la sélection dès le début de la lecture. -->
          <button class="btn petit" bind:this={boutonArreter} onclick={() => void ms.arreterLecture()}>⏹ Arrêter la lecture</button>
        {/if}
        <button class="btn petit" data-cle="reconnaitre" onclick={() => ms.reconnaitre(canape)} disabled={ms.bloque}>🔎 Reconnaître mes anciens mods</button>
        {#if ms.anciens}
          <button class="btn petit" onclick={() => ms.reconnaitre(canape, true)} disabled={ms.bloque}>🔁 Changer de jeu Nexus</button>
        {/if}
      </div>
    </div>
    <!-- Le lecteur d'écran n'annonce que l'ÉTAPE puis la fin, jamais le pourcentage qui bouge. -->
    <span class="annonce" aria-live="polite">{ms.annonce}</span>
  </section>
{/snippet}

{#snippet outils()}
  {#if ms.peutToutRanger || ms.peutToutRemettre}
    <div class="actions">
      {#if ms.peutToutRanger}
        {@const n = ms.vortex?.remis?.length ?? 0}
        <button class="btn petit" onclick={() => ms.toutRanger()} disabled={ms.bloque || !!ms.verrouVortex} aria-describedby={ms.verrouVortex ? idMotif : undefined}
          >🧹 Tout ranger de nouveau ({nb(n)})</button
        >
      {/if}
      {#if ms.peutToutRemettre}
        {@const n = ms.vortex?.retires.length ?? 0}
        <button class="btn petit" onclick={() => ms.toutRemettre()} disabled={ms.bloque || !!ms.verrouVortex} aria-describedby={ms.verrouVortex ? idMotif : undefined}
          >↩ Tout remettre comme avant ({nb(n)})</button
        >
      {/if}
    </div>
  {/if}
{/snippet}

<ListeMods
  source={ms}
  {titre}
  {canape}
  ouverture={`${jeu}:${profil ?? ''}`}
  placeholder="🔎 Chercher un mod (nom, ce qu’il fait)…"
  aide="🎮 Croix pour choisir · A pour agir ou lire la fiche · LB / RB pour changer d’onglet · B pour revenir"
  etat={etatPc}
  {outils}
  {commande}
  {sousLigne}
  {fiche}
/>

<style>
  h2 {
    margin: 0;
    font-size: calc(17 * var(--u));
    overflow-wrap: anywhere;
  }
  .etat {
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
  .bilan,
  .anciens {
    display: grid;
    gap: calc(4 * var(--u));
  }
  .description {
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  /* Un paragraphe d'alerte : une bordure à gauche, aux couleurs du thème (jamais une couleur en dur). */
  .bord {
    padding: calc(6 * var(--u)) calc(10 * var(--u));
    border-left: calc(3 * var(--u)) solid var(--line);
    border-radius: calc(4 * var(--u));
  }
  .bord.err {
    border-left-color: var(--err);
    background: color-mix(in srgb, var(--err) 10%, transparent);
  }
  /* Les petits boutons de la page : la cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
  /* Lu par un lecteur d'écran, jamais affiché. */
  .annonce {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  p {
    margin: 0;
  }
</style>
