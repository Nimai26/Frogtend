<script lang="ts">
  // ZR2 (contrat 1.76, ✅ Seb 22/12) : le contenu de la fenêtre maison « 🔧 Réglages conseillés » (posé par
  // `Dialogues.svelte`, qui tient le voile, le titre, le focus retenu et « Fermer »). Par réglage : le titre en gras, le
  // pourquoi, les effets en « ⚠ » toujours visibles, « ⭐ conseillé » / « au choix » en mots, la source en mots (jamais une
  // adresse) et l'état ; une ligne pas proposable ici est estompée (classe du thème), jamais focalisable.
  // « ✅ Appliquer des réglages… » ouvre UN SEUL accord à cases (conseillés pré-cochés, focus d'office sur « Annuler ») ;
  // « ↩ Remettre comme avant » par réglage appliqué (celui d'un autre profil : une question d'abord, en danger). Au
  // clavier, à la souris et à la manette (A appuie) ; aucune saisie ; rien de branché sur `onfocus` ; boutons
  // `aria-disabled` (jamais `disabled` : le focus reste). Focus d'arrivée : « Fermer » (marqué dans `Dialogues.svelte`).
  import { tick } from 'svelte';
  import { accord, confirmer, type Dialogue } from './fenetres.svelte';
  import { motifDuRefus } from './messages';
  import {
    accordReglages,
    estPose,
    LIBELLE_APPLIQUER,
    LIBELLE_DE_COTE,
    LIBELLE_REMETTRE,
    libelleConseil,
    libelleEtat,
    libelleSource,
    mentionMiseAJour,
    PHRASE_ABIME,
    PHRASE_INTRO,
    phraseBilan,
    phraseInjoignable,
    proposables,
    QUESTION_DE_COTE,
    questionRetrait,
    reglageGrise,
  } from '$lib/ludotheque/reglagesConseilles';

  let { d }: { d: Extract<Dialogue, { sorte: 'reglagesConseilles' }> } = $props();

  let conteneur: HTMLElement | undefined = $state();

  const liste = $derived(d.reglages?.propositions ?? []);
  const aAppliquer = $derived(proposables(d.reglages));
  /** Firehouse n'a pas servi la liste (injoignable, jeton refusé) : dit en une ligne, les réglages appliqués restent. */
  const muet = $derived(phraseInjoignable(d.reglages, d.injoignable));
  const injoignable = $derived(!d.reglages || d.reglages.injoignable);

  function focaliser(e: HTMLElement | null | undefined) {
    e?.focus({ focusVisible: true } as FocusOptions);
  }

  /** Après un geste : « Appliquer » s'il reste quelque chose à appliquer, sinon « Fermer ». */
  function apresGeste(): HTMLElement | null {
    return conteneur?.querySelector<HTMLElement>('[data-appliquer-reglages]') ?? conteneur?.closest('.boite')?.querySelector<HTMLElement>('[data-fermer-reglages]') ?? null;
  }

  /** L'accord UNIQUE, puis la pose des cochés par le cœur (qui relit tout) ; un décoché est noté « laissé de côté ».
   * Annuler : rien. */
  async function appliquer() {
    if (d.enCours || !d.reglages) return;
    const a = accordReglages(d.titreJeu, d.reglages);
    // Le oui porte sur le CONTENU montré : chaque réglage avec sa révision (le cœur écarte une révision changée).
    const montres = a.montres;
    const choisis = await accord<string>(a.titre, a);
    if (choisis !== null) {
      d.enCours = true;
      d.refus = null;
      d.info = null;
      try {
        const r = await d.poser(montres, choisis);
        if (r) {
          d.reglages = r;
          d.info = phraseBilan(r.bilan, 'pose');
        }
      } catch (e) {
        d.refus = motifDuRefus(e);
        d.reglages = (await d.relire().catch(() => null)) ?? d.reglages;
      } finally {
        d.enCours = false;
      }
    }
    await tick();
    focaliser(apresGeste());
  }

  /** Remet comme avant un réglage appliqué (celui d'un autre profil : une question d'abord). */
  async function remettre(i: number) {
    if (d.enCours || d.reglages?.abime) return;
    const x = liste[i];
    if (!x || !estPose(x)) return;
    const question = questionRetrait(x);
    if (question && !(await confirmer(question, { libelleValider: LIBELLE_REMETTRE, danger: true }))) {
      await tick();
      focaliser(conteneur?.querySelector<HTMLElement>(`[data-reglage-remettre="${i}"]`));
      return;
    }
    d.enCours = true;
    d.refus = null;
    d.info = null;
    try {
      const r = await d.retirer(x.cle_reglage);
      if (r) {
        d.reglages = r;
        d.info = phraseBilan(r.bilan, 'retrait');
      }
    } catch (e) {
      d.refus = motifDuRefus(e);
      // La liste relue : ce qui est vraiment appliqué maintenant (jamais l'état d'avant le geste).
      d.reglages = (await d.relire().catch(() => null)) ?? d.reglages;
    } finally {
      d.enCours = false;
    }
    await tick();
    focaliser(apresGeste());
  }

  /** Met de côté le fichier abîmé (une question d'abord, en danger : ce qui reste dans le jeu est dit). */
  async function mettreDeCote() {
    if (d.enCours || !d.reglages?.abime) return;
    if (!(await confirmer(QUESTION_DE_COTE, { libelleValider: LIBELLE_DE_COTE, danger: true }))) {
      await tick();
      focaliser(conteneur?.querySelector<HTMLElement>('[data-reglages-de-cote]'));
      return;
    }
    d.enCours = true;
    d.refus = null;
    d.info = null;
    try {
      const r = await d.mettreDeCote();
      if (r) {
        d.reglages = r;
        d.info = '🗂 Le fichier abîmé est mis de côté : Frogtend repart à neuf.';
      }
    } catch (e) {
      d.refus = motifDuRefus(e);
      // La liste relue : l'état réel après l'échec (mis de côté ou non).
      d.reglages = (await d.relire().catch(() => null)) ?? d.reglages;
    } finally {
      d.enCours = false;
    }
    await tick();
    focaliser(apresGeste());
  }
</script>

<div class="reglages-conseilles" bind:this={conteneur} aria-busy={d.enCours ? 'true' : undefined}>
  <p class="muted intro">{PHRASE_INTRO}</p>
  {#if d.reglages?.abime}
    <p class="en-tete">{PHRASE_ABIME}</p>
    <button class="btn" data-reglages-de-cote aria-disabled={d.enCours ? 'true' : undefined} onclick={mettreDeCote}>{LIBELLE_DE_COTE}</button>
  {/if}
  {#if muet}<p class="muted" data-reglages-injoignables>{muet}</p>{/if}

  {#if !d.reglages}
    <!-- Rien de lisible (ni Firehouse, ni ce PC) : la phrase ci-dessus suffit. -->
  {:else if liste.length === 0}
    {#if !muet}<p class="muted">Aucun réglage conseillé pour ce jeu.</p>{/if}
  {:else}
    <ul class="lignes" aria-label="Réglages conseillés">
      {#each liste as x, i (x.cle_reglage)}
        {@const etat = libelleEtat(x, injoignable)}
        {@const source = libelleSource(x)}
        {@const majour = mentionMiseAJour(x)}
        <li class="ligne" class:grisee={reglageGrise(x)} data-reglage={x.cle_reglage}>
          <span class="textes">
            <span class="titre-reglage">{x.titre_fr}</span>
            {#if x.pourquoi_fr}<span>{x.pourquoi_fr}</span>{/if}
            {#each x.effets_fr as e, k (k)}<span class="effet">⚠ {e}</span>{/each}
            {#if !x.plus_servi}<span class="muted">{libelleConseil(x)}{source ? ` · ${source}` : ''}</span>{/if}
            {#if etat}<span class="etat">{etat}</span>{/if}
            {#if majour}<span class="etat">{majour}</span>{/if}
          </span>
          {#if estPose(x)}
            <button
              class="btn petit"
              data-reglage-remettre={i}
              aria-disabled={d.enCours || d.reglages.abime ? 'true' : undefined}
              aria-label="{LIBELLE_REMETTRE} : {x.titre_fr}"
              onclick={() => remettre(i)}>{LIBELLE_REMETTRE}</button
            >
          {/if}
        </li>
      {/each}
    </ul>
    {#if aAppliquer.length && !d.reglages.abime}
      <button class="btn" data-appliquer-reglages aria-disabled={d.enCours ? 'true' : undefined} onclick={appliquer}>{LIBELLE_APPLIQUER}</button>
    {/if}
  {/if}

  {#if d.info}<p class="info" role="status">{d.info}</p>{/if}
  {#if d.refus}<p class="refus" role="alert">{d.refus}</p>{/if}
</div>

<style>
  .reglages-conseilles {
    margin: 0 0 calc(14 * var(--u));
    display: grid;
    gap: calc(10 * var(--u));
  }
  .reglages-conseilles p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .en-tete {
    padding: calc(8 * var(--u)) calc(10 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(8 * var(--u));
    background: var(--bg2);
  }
  .lignes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: calc(6 * var(--u));
  }
  .ligne {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: calc(10 * var(--u));
    padding: calc(6 * var(--u)) calc(8 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(8 * var(--u));
  }
  .textes {
    display: grid;
    gap: calc(2 * var(--u));
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .titre-reglage {
    font-weight: 600;
  }
  /* Charte § jetons : une couleur d'état employée comme TEXTE passe par sa variante lisible (`-texte`). */
  .effet {
    color: var(--warn-texte);
  }
  /* Une ligne pas proposable ici : estompée par la couleur du thème (le motif est dit en mots). */
  .grisee,
  .grisee .effet {
    color: var(--dim);
  }
  .refus {
    color: var(--err-texte);
  }
  [aria-disabled='true'] {
    opacity: 0.6;
  }
</style>
