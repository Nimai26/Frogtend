<script lang="ts">
  // La grille des jaquettes. Un clic (ou Entrée) sélectionne un jeu ; les flèches se déplacent dans la grille ;
  // le reste de la liste se charge en arrivant en bas.
  import { goto } from '$app/navigation';
  import { estJeuDeBoutique } from '$lib/boutiques/jeu-boutique';
  // Lot C4c-2 : le double-clic passe par le même chemin que le bouton (erreur dite, listes relues après une installation).
  import { ouvrirParLaBoutique } from '$lib/boutiques/boutiques-pc.svelte';
  import { installationDe, pastilleInstallation } from '$lib/boutiques/installations-boutiques.svelte';
  import type { JeuResume } from '$lib/api';
  import { etat } from '$lib/etat.svelte';
  import Jaquette from './Jaquette.svelte';
  import { chargerSuite, ludo, nomAffiche } from './ludotheque.svelte';
  import { jeuSurPc } from './telechargements.svelte';
  import IconesBoutiques from '$lib/boutiques/IconesBoutiques.svelte';
  import { originesCarte } from '$lib/boutiques/copies';

  /** La copie de cette carte installée sur ce PC (un jeu réuni, A6c : peut-être une autre que la carte). */
  function surPcCarte(j: JeuResume) {
    return jeuSurPc(j.id)?.installation ? jeuSurPc(j.id) : j.copies?.map((c) => jeuSurPc(c.id)).find((x) => !!x?.installation);
  }
  import { jouerLaCarte } from './jeu.svelte';

  const pourcent = (recus: number, total: number) => (total > 0 ? Math.floor((recus / total) * 100) : 0);

  /** Ce qu'on écrit sous la jaquette d'un jeu pas encore complet. */
  function libelleEtat(etat: string, p: number): string {
    if (etat === 'en_cours') return '⬇ ' + p + ' %';
    if (etat === 'pause') return '⏸ En pause';
    if (etat === 'attente') return '⏳ En attente';
    return '⛔ Échec';
  }

  let grille = $state<HTMLElement>();
  let sentinelle = $state<HTMLElement>();

  const r = $derived(etat.profil.ludotheque);

  function sousTitre(j: JeuResume): string {
    switch (r.sousTitre) {
      case 'developpeur':
        return j.developpeur ?? '';
      case 'editeur':
        return j.editeur ?? '';
      case 'annee':
        return j.annee ? String(j.annee) : '';
      case 'plateforme':
        return nomAffiche(j.plateforme);
      default:
        return '';
    }
  }

  // Chargement du lot suivant quand la fin de la grille devient visible.
  $effect(() => {
    if (!sentinelle) return;
    const obs = new IntersectionObserver((e) => e[0].isIntersecting && chargerSuite(), { rootMargin: '600px' });
    obs.observe(sentinelle);
    return () => obs.disconnect();
  });

  /** Nombre de cartes par ligne, d'après leur position à l'écran. */
  function colonnes(cartes: HTMLElement[]): number {
    if (cartes.length === 0) return 1;
    const haut = cartes[0].offsetTop;
    const n = cartes.findIndex((c) => c.offsetTop !== haut);
    return n === -1 ? cartes.length : n;
  }

  function surTouche(e: KeyboardEvent, index: number) {
    const pas: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1 };
    const cartes = Array.from(grille?.querySelectorAll<HTMLElement>('.carte') ?? []);
    const n = colonnes(cartes);
    const deplacement = pas[e.key] ?? (e.key === 'ArrowDown' ? n : e.key === 'ArrowUp' ? -n : 0);
    if (!deplacement) return;
    e.preventDefault();
    const cible = cartes[Math.min(cartes.length - 1, Math.max(0, index + deplacement))];
    cible?.focus();
    cible?.scrollIntoView({ block: 'nearest' });
  }
</script>

<section class="zone" aria-label="Jeux">
  {#if ludo.jeux.length === 0 && !ludo.chargement}
    <div class="vide">
      {#if ludo.totalLudotheque === 0 && ludo.espace === 'ludotheque'}
        <p class="grand">📭 Ta ludothèque est vide pour l’instant.</p>
        <p class="muted">Ouvre le « 🛒 Catalogue Firehouse », choisis un jeu et « ➕ Mets-le dans ta ludothèque ».</p>
        <a class="btn primary" href="/catalogue">🛒 Ouvrir le catalogue Firehouse</a>
      {:else if ludo.totalLudotheque === 0}
        <p class="grand">📭 Le catalogue n’a pas encore été lu.</p>
        <p class="muted">
          {ludo.synchro.enCours
            ? 'Lecture du catalogue de Firehouse en cours…'
            : 'Clique sur « 🔄 Synchroniser », en haut (il faut une connexion à Internet).'}
        </p>
      {:else}
        <p class="grand">🔍 Aucun jeu ne correspond.</p>
        <p class="muted">Essaie un autre mot, une autre plateforme, ou retire le filtre de genre.</p>
      {/if}
    </div>
  {:else}
    <ul
      class="grille"
      bind:this={grille}
      style="--taille: {r.tailleJaquette}"
      data-densite={etat.profil.apparence.densite}
    >
      {#each ludo.jeux as j, i (j.id)}
        <!-- Seb 05/12 : l'installation Epic ou Steam suivie de cette carte (un seul calcul par carte). -->
        {@const ib = estJeuDeBoutique(j) ? installationDe(j) : null}
        <li>
          <button
            class="carte"
            class:selectionnee={ludo.selection?.id === j.id}
            aria-pressed={ludo.selection?.id === j.id}
            onclick={() => (ludo.selection = j)}
            ondblclick={() => (estJeuDeBoutique(j) && !surPcCarte(j) ? ouvrirParLaBoutique(j) : j.id > 0 ? goto(`/jeu/${j.id}`) : surPcCarte(j) && jouerLaCarte(j.id))}
            onfocus={() => (ludo.selection = j)}
            onkeydown={(e) => surTouche(e, i)}
          >
            <Jaquette
              id={j.id}
              titre={j.titre}
              plateforme={j.plateforme}
              disponible={j.jaquette}
              largeur={r.tailleJaquette}
              visuel={r.visuel}
              images={j.images}
            />
            {#if jeuSurPc(j.id) && jeuSurPc(j.id)?.etat !== 'telecharge'}
              {@const t = jeuSurPc(j.id)!}
              <span class="progres" title="{pourcent(t.recus, t.total)} %">
                <span class="bar"><span style="width: {pourcent(t.recus, t.total)}%"></span></span>
                <span class="muted">{libelleEtat(t.etat, pourcent(t.recus, t.total))}</span>
              </span>
            {:else if ib}
              <!-- Seb 05/12 : Epic ou Steam installe ce jeu ; même mini-barre que le téléchargement Firehouse. -->
              {@const pastille = pastilleInstallation(ib)}
              <span class="progres" title={pastille}>
                {#if !ib.sans_pourcentage}<span class="bar"><span style="width: {ib.pourcent}%"></span></span>{/if}
                <span class="muted">{pastille}</span>
              </span>
            {:else if ludo.espace === 'catalogue' && jeuSurPc(j.id)}
              <span class="tag ok badge">{(jeuSurPc(j.id)?.id ?? 0) < 0 ? '✅ Déjà sur ce PC' : '✅ Dans ta ludothèque'}</span>
            {/if}
            <span class="titre">{j.titre}</span>
            {#if sousTitre(j)}<span class="sous-titre">{sousTitre(j)}</span>{/if}
            {#if ludo.espace !== 'catalogue'}<IconesBoutiques origines={originesCarte(j)} />{/if}
          </button>
        </li>
      {/each}
    </ul>
    <div bind:this={sentinelle} class="sentinelle" aria-hidden="true"></div>
    {#if ludo.jeux.length < ludo.total}
      <p class="muted suite">
        {(ludo.total - ludo.jeux.length).toLocaleString('fr-FR')} autre(s) jeu(x) — fais défiler pour les voir.
      </p>
    {/if}
  {/if}
</section>

<style>
  .zone {
    overflow-y: auto;
    min-height: 0;
    padding: calc(6 * var(--u)) calc(10 * var(--u)) calc(20 * var(--u));
  }
  .grille {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--taille) * var(--u)), 1fr));
    gap: calc(26 * var(--u)) calc(22 * var(--u));
  }
  .grille[data-densite='compacte'] {
    gap: calc(12 * var(--u)) calc(10 * var(--u));
  }
  .carte {
    font: inherit;
    color: var(--ink);
    background: transparent;
    border: 1px solid transparent;
    border-radius: calc(12 * var(--u));
    padding: calc(8 * var(--u));
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: calc(4 * var(--u));
    text-align: left;
    cursor: pointer;
    transition:
      transform var(--duree),
      background var(--duree),
      border-color var(--duree);
  }
  .carte:hover {
    background: color-mix(in srgb, var(--ink) 5%, transparent);
    transform: translateY(-3px);
  }
  .carte.selectionnee {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    border-color: var(--accent);
  }
  .progres {
    display: grid;
    gap: calc(3 * var(--u));
    margin-top: calc(4 * var(--u));
    font-size: calc(11 * var(--u));
  }
  .badge {
    justify-self: start;
    margin-top: calc(4 * var(--u));
  }
  .titre {
    margin-top: calc(6 * var(--u));
    font-size: calc(14 * var(--u));
    line-height: 1.25;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sous-titre {
    font-size: calc(12 * var(--u));
    color: var(--dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .vide {
    height: 100%;
    display: grid;
    place-content: center;
    text-align: center;
    gap: calc(6 * var(--u));
  }
  .grand {
    font-size: calc(18 * var(--u));
    margin: 0;
  }
  .sentinelle {
    height: 1px;
  }
  .suite {
    text-align: center;
  }
</style>
