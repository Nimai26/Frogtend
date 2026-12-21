<script lang="ts">
  // ZR1-d/e (✅ Seb 18/12) : le contenu de la fenêtre maison « ⌨ Options de lancement » (posé par `Dialogues.svelte`,
  // qui tient le voile, le titre, le focus retenu et « Fermer »). Sous le titre, ce que sont les options ; la liste,
  // « 🗑 Retirer » par ligne (une option d'un autre : une question courte d'abord) ; en tête, pourquoi les options ne
  // s'appliquent pas, et un fichier abîmé (que chacun peut mettre de côté) ; mode avancé allumé : au bureau un champ et
  // « ➕ Ajouter », au canapé « ⌨ Écrire à la manette » (le clavier à la manette, grille étendue). Au clavier, à la
  // souris et à la manette ; jamais rien de branché sur `onfocus`.
  // Focus d'arrivée (U1, relecture du 18/12) : JAMAIS « 🗑 Retirer » ; le champ (bureau) ou « ⌨ Écrire à la manette »
  // (canapé) si l'on peut ajouter, sinon « Fermer » (marqué dans `Dialogues.svelte`). Après un retrait, le focus va à
  // la ligne voisine, sinon au même bouton d'arrivée.
  // ZR1-f1 (✅ Seb 21/12) : une section « Proposées par Firehouse » — titre, pourquoi et effets TOUJOURS visibles,
  // l'argument et sa source, « ⭐ conseillée » / « au choix » en mots ; une ligne qui n'est pas pour cette copie ou cette
  // version est grisée (classe du thème), jamais focalisable. « ✅ Ajouter au lancement… » ouvre UN SEUL accord à cases
  // (conseillées pré-cochées, focus d'office sur « Annuler ») ; rien n'est ajouté sans le oui. Jamais d'arrivée sur ce
  // bouton (le focus d'arrivée reste celui d'avant).
  import { tick } from 'svelte';
  import { accord, confirmer, saisir, type Dialogue } from './fenetres.svelte';
  import { motifDuRefus } from './messages';
  import {
    accordPropositions,
    PHRASE_PROPOSITIONS_INJOIGNABLES,
    ajoutPossible,
    dateOption,
    LIBELLE_AJOUTER_PROPOSEES,
    libelleConseil,
    libelleEtatProposition,
    libelleSource,
    propositionGrisee,
    proposables,
    LIBELLE_REPARTIR,
    ligneApresRetrait,
    PHRASE_GARDEES,
    PHRASE_INTRO,
    phraseModeAvance,
    phrasesEnTete,
    questionRetrait,
    quiAPose,
    verifierOption,
  } from '$lib/ludotheque/optionsLancement';

  let { d }: { d: Extract<Dialogue, { sorte: 'optionsLancement' }> } = $props();

  let texte = $state('');
  let conteneur: HTMLElement | undefined = $state();

  const l = $derived(d.liste);
  const enTete = $derived(phrasesEnTete(l));
  const proposees = $derived(d.propositions?.propositions ?? []);
  const aAjouter = $derived(proposables(d.propositions));
  // La phrase d'une copie qui ne reçoit aucune option (Epic…), si l'en-tête ne la dit pas déjà.
  const phraseCopie = $derived(d.propositions?.phrase && !enTete.includes(d.propositions.phrase) ? d.propositions.phrase : null);
  const peutAjouter = $derived(ajoutPossible(l));
  // L'erreur de la règle, dite pendant la saisie (avant tout envoi) ; rien tant que le champ est vide.
  const erreurSaisie = $derived(texte.trim() === '' ? null : verifierOption(texte.trim(), l.longueur_max));

  /** Donne le focus à un élément de la fenêtre (le marquage pour la manette suit le focus : `retenirFocus`). */
  function focaliser(e: HTMLElement | null | undefined) {
    e?.focus({ focusVisible: true } as FocusOptions);
  }

  /** Le « bouton suivant » quand il ne reste plus de ligne : le bouton d'ajout de l'endroit (champ au bureau, « ⌨ Écrire
   * à la manette » au canapé), sinon « Fermer » (dans les actions). */
  function suivant(): HTMLElement | null {
    const ajout = conteneur?.querySelector<HTMLElement>(d.canape ? '[data-ecrire-option]' : '[data-champ-option]');
    if (ajout) return ajout;
    return conteneur?.closest('.boite')?.querySelector<HTMLElement>('[data-fermer-options]') ?? null;
  }

  async function retirer(i: number) {
    if (d.enCours) return;
    const o = l.options[i];
    if (!o) return;
    // U2 : l'option d'un autre (un autre profil, ou Frogtend) : une question courte d'abord (elle vaut pour tout le PC).
    const question = questionRetrait(o);
    if (question && !(await confirmer(question, { libelleValider: '🗑 Retirer', danger: true }))) return;
    d.enCours = true;
    d.refus = null;
    try {
      d.liste = await d.retirer(o.valeur);
      // ZR1-f1 : une option de Firehouse retirée redevient « laissée de côté » dans la section.
      if (o.proposee_par_firehouse) d.propositions = await d.relirePropositions().catch(() => d.propositions);
    } catch (e) {
      d.refus = motifDuRefus(e);
    } finally {
      d.enCours = false;
    }
    await tick();
    const k = ligneApresRetrait(i, d.liste.options.length);
    focaliser(k === null ? suivant() : conteneur?.querySelector<HTMLElement>(`[data-option-retirer="${k}"]`));
  }

  /** Envoie une option au cœur (dite AVANT si la règle la refuse ; le cœur revalide quand même). `dejaDite` : l'erreur
   * est déjà affichée sous le champ (jamais deux fois la même phrase). */
  async function envoyer(v: string, dejaDite: boolean) {
    const erreur = verifierOption(v, l.longueur_max);
    if (erreur) {
      d.refus = dejaDite ? null : erreur;
      return false;
    }
    d.enCours = true;
    d.refus = null;
    let ok = false;
    try {
      d.liste = await d.ajouter(v);
      ok = true;
    } catch (e) {
      d.refus = motifDuRefus(e);
    } finally {
      d.enCours = false;
    }
    return ok;
  }

  async function ajouter() {
    if (d.enCours) return;
    if (await envoyer(texte.trim(), !!erreurSaisie)) texte = '';
    await tick();
    // Le focus reste au champ (pour en ajouter une autre) ; plein : « Fermer ».
    focaliser(suivant());
  }

  /** S3 : au canapé, le clavier à la manette (grille étendue : ⇧ Maj et = . : _ + /), puis la règle, puis l'ajout. */
  async function ecrireALaManette() {
    if (d.enCours) return;
    const v = await saisir('Nouvelle option de lancement', {
      etendu: true,
      max: l.longueur_max,
      libelleValider: 'Ajouter',
      aide: 'Lettres sans accent, chiffres et - _ = . : + / (sans espace).',
    });
    if (v !== null && v.trim() !== '') await envoyer(v.trim(), false);
    await tick();
    focaliser(suivant());
  }

  /** ZR1-f1 : l'accord UNIQUE des options proposées, puis la pose des cochées par le cœur (qui revérifie tout) ; une
   * décochée est notée « laissée de côté ». Annuler : rien. Le focus revient ensuite au bouton (ou à « Fermer »). */
  async function ajouterProposees() {
    if (d.enCours || !d.propositions) return;
    const a = accordPropositions(d.titreJeu, d.propositions, d.antiTricheAccord);
    const montrees = a.elements.map((e) => e.valeur);
    const choisies = await accord<string>(a.titre, a);
    if (choisies === null) {
      await tick();
      focaliser(conteneur?.querySelector<HTMLElement>('[data-ajouter-proposees]') ?? suivant());
      return;
    }
    d.enCours = true;
    d.refus = null;
    try {
      d.liste = await d.poser(montrees, choisies);
    } catch (e) {
      d.refus = motifDuRefus(e);
    } finally {
      d.propositions = await d.relirePropositions().catch(() => d.propositions);
      d.enCours = false;
    }
    await tick();
    focaliser(conteneur?.querySelector<HTMLElement>('[data-ajouter-proposees]') ?? suivant());
  }

  /** L1 : met le fichier abîmé de côté (gardé, jamais effacé) et repart à neuf — permis à tous. */
  async function repartir() {
    if (d.enCours) return;
    d.enCours = true;
    d.refus = null;
    try {
      d.liste = await d.repartir();
    } catch (e) {
      d.refus = motifDuRefus(e);
    } finally {
      d.enCours = false;
    }
    await tick();
    focaliser(suivant());
  }

  function surToucheChamp(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      void ajouter();
    }
  }
</script>

<div class="options-lancement" bind:this={conteneur} aria-busy={d.enCours ? 'true' : undefined}>
  <p class="muted intro">{PHRASE_INTRO}</p>
  {#each enTete as p (p)}<p class="en-tete">{p}</p>{/each}
  {#if l.abime}
    <button class="btn" data-repartir-options aria-disabled={d.enCours ? 'true' : undefined} onclick={repartir}>{LIBELLE_REPARTIR}</button>
  {/if}

  {#if l.options.length === 0}
    {#if !l.abime}<p class="muted">Aucune option de lancement pour ce jeu.</p>{/if}
  {:else}
    <ul class="lignes" aria-label="Options de lancement">
      {#each l.options as o, i (o.valeur)}
        <li class="ligne">
          <span class="textes">
            <code class="valeur">{o.valeur}</code>
            <span class="muted">{quiAPose(o)}{!o.proposee_par_firehouse && dateOption(o.date) ? `, ${dateOption(o.date)}` : ''}</span>
            {#if !o.valide}<span class="alerte">⚠ pas sûre : ignorée au lancement, à retirer</span>{/if}
          </span>
          <button
            class="btn petit danger"
            data-option-retirer={i}
            aria-disabled={d.enCours ? 'true' : undefined}
            aria-label="Retirer l’option {o.valeur}"
            onclick={() => retirer(i)}>🗑 Retirer</button
          >
        </li>
      {/each}
    </ul>
    <p class="muted">{PHRASE_GARDEES}</p>
  {/if}

  {#if proposees.length}
    <section class="proposees" aria-labelledby="titre-proposees-{d.id}">
      <h3 class="sous-titre" id="titre-proposees-{d.id}">Proposées par Firehouse</h3>
      {#if phraseCopie}<p class="en-tete">{phraseCopie}</p>{/if}
      <ul class="lignes">
        {#each proposees as x (x.argument)}
          {@const etat = libelleEtatProposition(x)}
          {@const source = libelleSource(x)}
          <li class="ligne proposee" class:grisee={propositionGrisee(x)} data-proposition={x.argument}>
            <span class="textes">
              <span class="titre-proposee">{x.titre_fr}</span>
              {#if x.pourquoi_fr}<span>{x.pourquoi_fr}</span>{/if}
              {#each x.effets_fr as e, k (k)}<span class="effet">⚠ {e}</span>{/each}
              <span class="muted"><code class="valeur">{x.argument}</code> · {libelleConseil(x)}{source ? ` · ${source}` : ''}</span>
              {#if etat}<span class="etat">{etat}</span>{/if}
            </span>
          </li>
        {/each}
      </ul>
      {#if aAjouter.length}
        <button class="btn" data-ajouter-proposees aria-disabled={d.enCours ? 'true' : undefined} onclick={ajouterProposees}>{LIBELLE_AJOUTER_PROPOSEES}</button>
      {/if}
    </section>
  {:else if d.propositionsInjoignables && !d.propositions}
    <p class="muted" data-propositions-injoignables>{PHRASE_PROPOSITIONS_INJOIGNABLES}</p>
  {/if}

  {#if l.applicable && !l.mode_avance}
    <p class="muted">{phraseModeAvance(d.canape)}</p>
  {:else if peutAjouter}
    {#if d.antiTriche}<p class="alerte" role="note">{d.antiTriche}</p>{/if}
    {#if d.canape}
      <button class="btn primary" data-ecrire-option data-premier aria-disabled={d.enCours ? 'true' : undefined} onclick={ecrireALaManette}>⌨ Écrire à la manette</button>
    {/if}
    <div class="ajout">
      <input
        type="text"
        data-champ-option
        data-premier={d.canape ? undefined : ''}
        aria-label="Nouvelle option de lancement"
        aria-invalid={erreurSaisie ? 'true' : undefined}
        placeholder="-nomovies"
        maxlength={l.longueur_max}
        autocomplete="off"
        spellcheck="false"
        bind:value={texte}
        oninput={() => (d.refus = null)}
        onkeydown={surToucheChamp}
      />
      <button class={d.canape ? 'btn' : 'btn primary'} aria-disabled={d.enCours || !!erreurSaisie || texte.trim() === '' ? 'true' : undefined} onclick={ajouter}>➕ Ajouter</button>
    </div>
    {#if erreurSaisie}<p class="refus" aria-live="polite">{erreurSaisie}</p>{/if}
  {:else if l.applicable && l.mode_avance}
    <p class="muted">Ce jeu a déjà {l.max} options : retires-en une pour en ajouter une autre.</p>
  {/if}

  {#if d.refus && d.refus !== erreurSaisie}<p class="refus" role="alert">{d.refus}</p>{/if}
</div>

<style>
  .options-lancement {
    margin: 0 0 calc(14 * var(--u));
    display: grid;
    gap: calc(10 * var(--u));
  }
  .options-lancement p {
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
  .valeur {
    font-family: var(--mono);
    font-weight: 600;
  }
  .proposees {
    display: grid;
    gap: calc(8 * var(--u));
  }
  .sous-titre {
    margin: 0;
    font-size: calc(14 * var(--u));
  }
  .titre-proposee {
    font-weight: 600;
  }
  .effet {
    color: var(--warn-texte);
  }
  /* ZR1-f1 : une proposition qui n'est pas pour cette copie ou cette version : estompée par la couleur du thème (le
     motif est dit en mots, jamais par la couleur seule). */
  .grisee,
  .grisee .effet {
    color: var(--dim);
  }
  .ajout {
    display: flex;
    gap: calc(8 * var(--u));
    align-items: center;
  }
  .ajout input {
    flex: 1;
    min-width: 0;
    font-family: var(--mono);
  }
  /* Charte § jetons : une couleur d'état employée comme TEXTE passe par sa variante lisible (`-texte`). */
  .alerte {
    color: var(--warn-texte);
  }
  .refus {
    color: var(--err-texte);
  }
  [aria-disabled='true'] {
    opacity: 0.6;
  }
</style>
