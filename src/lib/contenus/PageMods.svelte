<script lang="ts">
  // 🧩 La page des mods d'un jeu Switch (✅ Seb 26/11 : « une fenêtre dédiée pour les mods d'un jeu, avec une barre de
  // recherche et un classement par type ») : `?jeu=<id>&titre=…`, onglet « 🧩 Mods » de `/triches` (bureau) et
  // `/taodbox/triches` (canapé : l'adresse garde le mode Taodbox, sa manette et son plein écran). Modèle : PageSucces.
  // M2a (03/12) : la liste elle-même (onglets, filtres, recherche, paquets, clavier, manette, focus) est la liste
  // commune `ListeMods` ; cette page en est la SOURCE Switch : ses onglets par sorte, ses filtres d'état, sa commande de
  // ligne (interrupteur, Télécharger, Mettre à jour, ⛔) et sa fiche. La logique (accords, musiques, conflits,
  // téléchargements, mises à jour, retraits) est celle de `ModsSwitchJeu`.
  // TM1 (16/12) : toujours dans la page « 🎯 Triches et mods » (onglet « 🧩 Mods ») : la coquille porte le titre,
  // « ← Retour », Échap / B et LB / RB.
  import { page } from '$app/state';
  import { taille, type ModSwitchVu } from '$lib/api';
  import { etat } from '$lib/etat.svelte';
  import { attenteEmulateurSeul } from '$lib/ludotheque/jeu.svelte';
  import { untrack } from 'svelte';
  import { lignesRemarque, motifInterrupteursBloques } from './contenus';
  import ListeMods from './ListeMods.svelte';
  import { ModsSwitchJeu } from './modsSwitch.svelte';
  import {
    FILTRES,
    ONGLETS,
    aTelecharger,
    dansOnglet,
    estMusique,
    etapeModsAnnoncee,
    indexRecherche,
    libellePreparer,
    libelleToutTelecharger,
    ligneAuteur,
    ligneConflitAvant,
    ligneEtatListe,
    ligneMusiques,
    ligneProgresMods,
    ligneSorte,
    lignesDernierePose,
    lignesFinMods,
    mentions,
    pasEncoreEssaye,
    pourcentEnCours,
    pourquoiVide,
    preparerVisible,
    raisonGrise,
    repondAuFiltre,
    resumeMods,
    tableConflits,
    texteInterrupteurMod,
    type FiltreEtat,
    type Onglet,
  } from './mods';
  import { ident, type CtxLigne, type CtxOutils, type SourceMods } from './sourceMods';

  let { titre: titreDonne }: { titre?: string } = $props();
  const jeu = $derived(Number(page.url.searchParams.get('jeu')));
  const titre = $derived(titreDonne ?? page.url.searchParams.get('titre') ?? '');
  // Le canapé se lit dans l'adresse (comme le mode Taodbox lui-même, posé par la mise en page).
  const canape = $derived(page.url.pathname.startsWith('/taodbox'));
  const profil = $derived(etat.profilOuvert?.id ?? null);

  const ms = new ModsSwitchJeu();

  // Calculé une fois par lecture de la liste.
  const mods = $derived(ms.mods);
  const conflits = $derived(tableConflits(mods));

  // Un autre jeu ou un autre profil : la liste est relue (la liste commune remet sa vue à zéro de son côté).
  $effect(() => {
    const [j, p] = [jeu, profil];
    untrack(() => ms.ouvrir(j, titre, p));
  });

  // Pendant un téléchargement : relu toutes les 2 s ; `actif` ne change qu'au début et à la fin (une seule minuterie).
  $effect(() => {
    if (!ms.actif) return;
    const g = untrack(() => ms.debutSuivi());
    const minuterie = setInterval(() => ms.releverSuivi(g), 2000);
    return () => clearInterval(minuterie);
  });

  type Commande = 'interrupteur' | 'telecharger' | 'maj' | 'grise' | 'encours' | 'attente' | null;
  /** UNE commande par ligne : l'interrupteur, « Télécharger », « Mettre à jour », ou ⛔ (et, pendant un
   * téléchargement, où il en est). */
  function commandeDe(x: ModSwitchVu): Commande {
    if (x.etat === 'incompatible') return 'grise';
    if (x.etat === 'telecharge') return 'interrupteur';
    if (ms.enCours(x)) return 'encours';
    if (ms.dansLaFile(x)) return 'attente';
    if (x.etat === 'revision_dispo') return x.servi ? 'maj' : 'interrupteur';
    return x.servi ? 'telecharger' : null;
  }
  /** La commande se prend-elle au clavier maintenant ? (Sinon Tab va au nom de la ligne.) */
  function commandeActive(x: ModSwitchVu, c: Commande): boolean {
    if (c === 'grise') return true;
    if (c === 'interrupteur') return !ms.bloque && (ms.basculement === null || ms.basculement === x.cle);
    if (c === 'telecharger' || c === 'maj') return !(ms.occupe || ms.bloque || ms.horsLigne);
    return false;
  }

  /** La source Switch de la liste commune. */
  const source: SourceMods<ModSwitchVu> = {
    get charge() {
      return ms.charge;
    },
    get messageSansListe() {
      if (!ms.liste) return '📴 La liste des mods n’a pas pu être lue.';
      if (ms.liste.etat === 'rien') return 'Ce jeu n’a pas de mods sur ce PC.';
      return null;
    },
    get mods() {
      return ms.mods;
    },
    onglets: ONGLETS,
    dansOnglet: (m, o) => dansOnglet(m, o as Onglet),
    filtres: FILTRES,
    repondAuFiltre: (m, f) => repondAuFiltre(m, f as FiltreEtat),
    indexRecherche,
    pourquoiVide: (o, f, r, total) => pourquoiVide(o as Onglet, f as FiltreEtat | null, r, total),
    commandeActive: (x) => commandeActive(x, commandeDe(x)),
    grise: (x) => x.etat === 'incompatible',
    brancher(v) {
      // La classe rend le focus dans la liste AFFICHÉE (filtrée), sinon sur « ← Retour » (après « Préparer » aussi).
      ms.ordreVisible = v.ordreVisible;
      ms.lieuDuFocus = v.lieuDuFocus;
    },
  };

  function basculer(x: ModSwitchVu, c: CtxLigne<ModSwitchVu>) {
    c.garder([x.cle]);
    return ms.basculer(x);
  }
  function proposer(x: ModSwitchVu, c: CtxLigne<ModSwitchVu>) {
    c.garder([x.cle]);
    return ms.proposer(x);
  }
  function proposerMiseAJour(x: ModSwitchVu, c: CtxLigne<ModSwitchVu>) {
    c.garder([x.cle]);
    return ms.proposerMiseAJour(x);
  }
  function retirer(x: ModSwitchVu, c: CtxLigne<ModSwitchVu>) {
    c.garder([x.cle]);
    return ms.retirer(x);
  }
  /** « Tout télécharger » : seulement l'onglet ou le filtre affiché ; les ⭐ recommandés cochés d'office. */
  function toutTelecharger(o: CtxOutils<ModSwitchVu>) {
    const vus = aTelecharger(o.repondent);
    o.garder(vus.map((x) => x.cle));
    return ms.proposerTout(vus);
  }
</script>

{#snippet interrupteur(x: ModSwitchVu, ou: 'ligne' | 'detail', c: CtxLigne<ModSwitchVu>)}
  <!-- Un interrupteur : son texte dit l'état (jamais la couleur seule). Celui qui s'enregistre garde le focus
       (aria-disabled) ; les autres sont désactivés pendant ce temps. Le conflit est dit d'avance (aria-describedby). -->
  <button
    class="btn petit"
    role="switch"
    aria-checked={x.allume}
    aria-label={x.nom}
    aria-describedby={[ident(`etat-${ou}`, x), ligneConflitAvant(x, conflits.get(x.cle)) ? ident('conflit', x) : ''].filter(Boolean).join(' ')}
    aria-disabled={ms.bloque || ms.basculement !== null}
    disabled={ms.bloque || (ms.basculement !== null && ms.basculement !== x.cle)}
    data-commande={ou === 'ligne' ? '' : undefined}
    data-sorte={ou === 'ligne' ? 'commande' : undefined}
    tabindex={ou === 'ligne' ? c.tab(x, 'commande') : undefined}
    onclick={() => basculer(x, c)}
    onfocus={ou === 'ligne' ? () => c.surFocus(x, 'commande') : undefined}
    onkeydown={ou === 'ligne' ? (e) => c.surTouche(e, x, 'commande') : undefined}
  >
    <span id={ident(`etat-${ou}`, x)}>{texteInterrupteurMod(x, ms.pose)}</span>
  </button>
{/snippet}

{#snippet fiche(x: ModSwitchVu, ou: 'ligne' | 'detail', c: CtxLigne<ModSwitchVu>)}
  <!-- Le détail d'un mod : jamais d'empreinte, de révision, de clé, de contenu technique ni d'amorces. -->
  {#if ou === 'detail'}
    <h2>{x.nom}{estMusique(x) ? ' 🎵' : ''}</h2>
    {#if ligneSorte(x)}<p class="sorte">{ligneSorte(x)}</p>{/if}
  {/if}
  {#if estMusique(x)}<p class="muted">🎵 Il change des musiques du jeu.</p>{/if}
  {#if x.description.trim()}<p class="description">{x.description}</p>{/if}
  <p class="muted">{ligneAuteur(x)}</p>
  {#each mentions(x) as l (l)}<p class="muted">{l}</p>{/each}
  {#if pasEncoreEssaye(x)}<p class="muted discret">pas encore essayé dans un émulateur</p>{/if}
  {#if ou === 'detail' && ligneConflitAvant(x, conflits.get(x.cle))}<p>{ligneConflitAvant(x, conflits.get(x.cle))}</p>{/if}
  {#if ou === 'detail' && x.etat === 'incompatible'}<p>{raisonGrise(x)}</p>{/if}
  {#if x.etat === 'revision_dispo' && x.servi}
    <!-- La ligne propose la mise à jour ; l'interrupteur de ce mod est ici. -->
    <div class="actions">{@render interrupteur(x, 'detail', c)}</div>
  {/if}
  {#if !x.servi}
    <div class="actions">
      <button class="btn petit danger" onclick={() => retirer(x, c)} disabled={ms.bloque || ms.occupe || ms.retrait !== null}>🗑 Retirer</button>
    </div>
  {/if}
{/snippet}

{#snippet apresNom(x: ModSwitchVu)}
  {#if estMusique(x)}<span aria-hidden="true">{' 🎵'}</span><span class="annonce">{' (mod de musique)'}</span>{/if}
{/snippet}

{#snippet sousLigne(x: ModSwitchVu)}
  {@const conflit = ligneConflitAvant(x, conflits.get(x.cle))}
  {#if ligneSorte(x)}<p class="sorte">{ligneSorte(x)}</p>{/if}
  {#if conflit}<p id={ident('conflit', x)}>{conflit}</p>{/if}
  {#if x.etat === 'incompatible'}<p id={ident('raison', x)}>{raisonGrise(x)}</p>{/if}
{/snippet}

{#snippet commande(x: ModSwitchVu, c: CtxLigne<ModSwitchVu>)}
  {@const k = commandeDe(x)}
  {@const conflit = ligneConflitAvant(x, conflits.get(x.cle))}
  {#if k === 'interrupteur'}
    {@render interrupteur(x, 'ligne', c)}
  {:else if k === 'telecharger'}
    <button
      class="btn petit"
      data-commande
      data-sorte="commande"
      tabindex={c.tab(x, 'commande')}
      aria-describedby={conflit ? ident('conflit', x) : undefined}
      onclick={() => proposer(x, c)}
      onfocus={() => c.surFocus(x, 'commande')}
      onkeydown={(e) => c.surTouche(e, x, 'commande')}
      disabled={ms.occupe || ms.bloque || ms.horsLigne}>⬇ Télécharger ({taille(x.taille)})</button
    >
  {:else if k === 'maj'}
    <!-- L'état se lit aussi (sans être une commande : l'interrupteur est dans la fiche). -->
    <span class="muted etat-maj">{texteInterrupteurMod(x, ms.pose)}</span>
    <button
      class="btn petit"
      data-commande
      data-sorte="commande"
      tabindex={c.tab(x, 'commande')}
      onclick={() => proposerMiseAJour(x, c)}
      onfocus={() => c.surFocus(x, 'commande')}
      onkeydown={(e) => c.surTouche(e, x, 'commande')}
      disabled={ms.occupe || ms.bloque || ms.horsLigne}>⬇ Mettre à jour ({taille(x.taille)})</button
    >
  {:else if k === 'grise'}
    <!-- Jamais posé (l'émulateur l'ignorerait en silence) : un bouton focalisable qui dit pourquoi. -->
    <button
      class="btn petit"
      data-commande
      data-sorte="commande"
      tabindex={c.tab(x, 'commande')}
      aria-disabled="true"
      aria-describedby={ident('raison', x)}
      onfocus={() => c.surFocus(x, 'commande')}
      onkeydown={(e) => c.surTouche(e, x, 'commande')}>⛔ Ne va pas avec ta version</button
    >
  {:else if k === 'encours'}
    <span>⬇ {pourcentEnCours(ms.suivi)} %</span>
  {:else if k === 'attente'}
    <span class="muted">⏳ En attente</span>
  {/if}
{/snippet}

{#snippet etatSwitch()}
  {#if ms.liste}
    <section class="etat" aria-label="Où en sont les mods">
      <p class="resume">🧩 <span aria-live="polite">{resumeMods(mods)}</span></p>
      {#if ligneEtatListe(ms.liste)}<p class="muted">{ligneEtatListe(ms.liste)}</p>{/if}
      {#each lignesRemarque(ms.liste.remarque) as l (l)}<p class="muted">{l}</p>{/each}
      {#each lignesDernierePose(ms.pose) as l, i (i)}<p class={i ? 'muted' : ''}>{l}</p>{/each}
      <p class="muted">Ces mods viennent de Firehouse. Chacun vaut pour ce jeu, avec Eden comme avec Ryubing, pour toute la maison.</p>
      {#if ms.bloque}<p class="muted">{motifInterrupteursBloques(attenteEmulateurSeul())}</p>{/if}
      {#if ligneMusiques(ms.liste)}<p>{ligneMusiques(ms.liste)}</p>{/if}
      <p class="muted" aria-live="polite">{ms.regardeTaille ? '⏳ Je regarde la taille des musiques…' : ''}</p>
      {#if preparerVisible(ms.liste)}
        <div class="actions">
          <button class="btn petit" onclick={() => ms.preparer()} disabled={ms.bloque || ms.preparation || ms.occupe || ms.regardeTaille}>
            {libellePreparer(ms.liste.musiques?.taille_connue)}
          </button>
        </div>
      {/if}
      <!-- Le lecteur d'écran n'annonce que l'ÉTAPE (le mod en cours) puis la fin, jamais le pourcentage qui bouge. -->
      <span class="annonce" aria-live="polite">{etapeModsAnnoncee(ms.suivi) || ms.annonceFin}</span>
      {#if ligneProgresMods(ms.suivi)}<p>{ligneProgresMods(ms.suivi)}</p>{/if}
      {#each lignesFinMods(ms.suivi) as l, i (i)}<p class="muted">{l}</p>{/each}
    </section>
  {/if}
{/snippet}

{#snippet outils(o: CtxOutils<ModSwitchVu>)}
  {@const ici = aTelecharger(o.repondent)}
  {#if ici.length >= 2 && !ms.horsLigne}
    <div class="actions">
      <button class="btn petit" onclick={() => toutTelecharger(o)} disabled={ms.occupe || ms.bloque}>{libelleToutTelecharger(ici, o.partiel)}</button>
    </div>
  {/if}
{/snippet}

<ListeMods
  {source}
  {canape}
  ouverture={`${jeu}:${profil ?? ''}`}
  aide="🎮 LB / RB pour la barre du haut (Mods, Triches) · Croix pour choisir (les sortes de mods aussi) · A pour allumer, télécharger ou lire la fiche · B pour revenir"
  etat={etatSwitch}
  {outils}
  {commande}
  {apresNom}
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
  .sorte {
    font-weight: 600;
  }
  .description {
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  .discret {
    font-style: italic;
  }
  /* Les petits boutons de la page : la cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
  /* Un bouton « aria-disabled » reste focalisable (il dit pourquoi) mais se montre éteint. */
  button[aria-disabled='true']:not([role='switch']) {
    opacity: 0.6;
    cursor: default;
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
