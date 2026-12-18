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
  import { tick } from 'svelte';
  import { confirmer, saisir, type Dialogue } from './fenetres.svelte';
  import { motifDuRefus } from './messages';
  import {
    ajoutPossible,
    dateOption,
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
            <span class="muted">{quiAPose(o)}{dateOption(o.date) ? `, ${dateOption(o.date)}` : ''}</span>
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
