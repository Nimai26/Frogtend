<script lang="ts">
  // 📦 Les offres d'Amazon Prime sur Luna : le MÊME composant au bureau (`/boutiques/luna`) et au canapé
  // (`/taodbox/luna`, à la manette). Trois sections ; la connexion à Amazon au BUREAU seulement (décision de Seb,
  // 19/12). Une seule ligne `role="status"` ; la liste gardée reste affichée en dessous. Lot LU2a : « 🎁 Récupérer »
  // par carte pour les offres Amazon et Epic (le bouton reste sur place : « ⏳ Récupération… » en aria-disabled, puis
  // l'état) ; GOG, Legacy et boutique inconnue disent « bientôt » (aria-disabled : ils gardent le focus), comme une
  // offre Epic au compte non relié (« 🎁 Sur Epic »). La récupération continue si l'on quitte la page (son état est
  // dans le module). Lot LU2b-2 : « 🎁 Tout prendre » (annonce chiffrée, puis les offres une par une) ; pendant le
  // passage, le MÊME bouton devient « ⏹ Arrêter » (il garde le focus), les « Récupérer » des cartes et « 🔄 Relire »
  // sont refusés (aria-disabled + gardien), la ligne d'état dit « ⏳ 2 sur 5 : « Titre »… » avec une barre, puis le bilan.
  import { onMount, tick } from 'svelte';
  import { adresseImageParUrl, type OffreLuna } from '$lib/api';
  import { toast } from '$lib/dialogues/fenetres.svelte';
  import { etat } from '$lib/etat.svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import {
    arreterToutPrendreLuna,
    chargerListeLuna,
    compteARecuperer,
    connexionLuna,
    dateCourte,
    libelleEtat,
    ligneEtatLuna,
    ligneLot,
    lireOffresLuna,
    luna,
    ariaNonRecuperable,
    boutiqueEffective,
    messageNonRecuperable,
    pastilleBoutique,
    faitesLot,
    progresLot,
    texteBarreLot,
    recuperable,
    recupAnnoncee,
    recuperationLunaEnCours,
    recupererOffreLuna,
    relectureNecessaire,
    sectionsLuna,
    selectionToutPrendre,
    texteNonRecuperable,
    texteRecuperation,
    toutPrendreLuna,
  } from '$lib/boutiques/luna.svelte';

  let { canape = false }: { canape?: boolean } = $props();

  let racine = $state<HTMLElement | null>(null);
  let boutonRelire = $state<HTMLButtonElement | null>(null);
  /** « ✅ Déjà récupérés » : repliée par défaut. */
  let recuperesOuverts = $state(false);

  // Seulement l'état du profil ouvert (jamais la liste lue pour un autre).
  const miens = $derived(luna.profil === (etat.profilOuvert?.id ?? null));
  const liste = $derived(miens ? luna.liste : null);
  const etatLu = $derived(miens ? luna.etat : 'inconnu');
  const enLecture = $derived(etatLu === 'lecture');
  const sections = $derived(sectionsLuna(liste));
  const compte = $derived(compteARecuperer(liste));
  /** Lot LU2a : les récupérations de CE profil (jamais celles d'un autre) ; la dernière s'annonce dans la ligne d'état
   * (`role="status"` : « ⏳ Récupération de « X »… », puis son résultat). */
  const recup = $derived(miens ? luna.recup : {});
  const clics = $derived(miens ? luna.recupClics : {});
  /** Lot LU2b-2 : le passage de « Tout prendre » de CE profil (en cours, ou fini avec son bilan). */
  const lot = $derived(miens && luna.lot?.profil === (etat.profilOuvert?.id ?? null) ? luna.lot : null);
  const lotEnCours = $derived(!!lot?.enCours);
  const aPrendre = $derived(selectionToutPrendre(liste).offres.length);
  const ligne = $derived(ligneEtatLuna(etatLu, liste, canape, luna.motif, miens ? luna.cartes : null, miens ? recupAnnoncee() : null, ligneLot(lot)));
  const enRecuperation = $derived(miens && Object.values(luna.recup).includes('en_cours'));
  let boutonTout = $state<HTMLButtonElement | null>(null);

  /** Au canapé, la sélection de la manette (marque visible même sans premier plan) ; au bureau, le focus. */
  function focaliser(e: HTMLElement | null | undefined) {
    if (!e) return;
    if (canape) selectionner(e);
    else e.focus();
  }

  /** Le focus est-il encore là où Frogtend l'avait mis (rien ne l'a déplacé pendant la lecture) ? */
  function focusLibre(): boolean {
    const a = document.activeElement;
    return !a || a === document.body || a === boutonRelire;
  }

  async function relire() {
    if (enLecture) return;
    if (lotEnCours) {
      toast('⏳ Frogtend prend les offres une par une : attends la fin (ou appuie sur « ⏹ Arrêter »), puis relis.');
      return;
    }
    if (enRecuperation) {
      toast('⏳ Frogtend récupère une offre : attends la fin, puis relis.');
      return;
    }
    focaliser(boutonRelire);
    await lireOffresLuna();
    await tick();
    // La liste reçue : sur la première carte à récupérer ; sinon sur « 🔄 Relire ».
    if (focusLibre()) focaliser(racine?.querySelector<HTMLElement>('[data-a-recuperer]') ?? boutonRelire);
  }

  /** Le bouton de tête : « 🎁 Tout prendre », ou « ⏹ Arrêter » pendant le passage (le MÊME élément : il garde le
   * focus). Les gardiens sont dans le module (lecture, récupération, passage en cours, rien à prendre). */
  function tout() {
    if (lotEnCours) {
      void arreterToutPrendreLuna();
      return;
    }
    // La fenêtre d'annonce fermée (oui ou non) : le focus revient sur ce bouton.
    void toutPrendreLuna(() => void tick().then(() => focaliser(boutonTout)));
  }

  /** « 🎁 Récupérer » d'une carte. Gardien : jamais pendant une lecture ni une autre récupération (aria-disabled, jamais
   * `disabled` : le bouton garde le focus). Après un succès, la carte quitte « À récupérer » : le focus va sur le
   * bouton « Récupérer » suivant, sinon sur « 🔄 Relire ». */
  async function recuperer(o: OffreLuna, e: MouseEvent) {
    const bouton = e.currentTarget as HTMLElement;
    if (!recuperable(o)) {
      toast(messageNonRecuperable(o));
      return;
    }
    if (enLecture) {
      toast('⏳ Frogtend lit les offres : attends la fin, puis réessaie.');
      return;
    }
    // Lot LU2b-2 : pendant « Tout prendre », la boucle a la main (le module refuse aussi).
    if (lotEnCours) {
      toast('⏳ Frogtend prend les offres une par une : attends la fin, ou appuie sur « ⏹ Arrêter ».');
      return;
    }
    if (enRecuperation || recuperationLunaEnCours()) {
      if (recup[o.lien ?? ''] !== 'en_cours') toast('⏳ Frogtend récupère déjà une autre offre : attends la fin.');
      return;
    }
    const avant = [...(racine?.querySelectorAll<HTMLElement>('[data-a-recuperer]') ?? [])];
    const i = avant.indexOf(bouton);
    const r = await recupererOffreLuna(o);
    await tick();
    // La page a été quittée pendant la récupération : rien à déplacer (elle remontrera l'état au retour).
    if (!racine?.isConnected || (r !== 'recupere' && r !== 'deja_recupere')) return;
    const a = document.activeElement;
    if (a && a !== document.body && a !== bouton && a.isConnected) return;
    const apres = [...racine.querySelectorAll<HTMLElement>('[data-a-recuperer]')];
    focaliser(i >= 0 ? (apres[i] ?? boutonRelire) : (apres[0] ?? boutonRelire));
  }

  /** Lot LU2b-2 : pendant un passage, les cartes sont en aria-disabled : le focus va sur « ⏹ Arrêter », jamais sur elles. */
  function focusDArrivee(): HTMLElement | null {
    if (lotEnCours) return boutonTout;
    return racine?.querySelector<HTMLElement>('[data-a-recuperer]') ?? boutonRelire;
  }

  // Lot LU2b-2 : une carte récupérée pendant le passage quitte « À récupérer » ; si le focus était dessus (il tombe sur
  // le corps de la page, ou sur un élément détaché), il revient sur « ⏹ Arrêter ». Dépend d'un NOMBRE seulement (leçon
  // du 28/10 : jamais d'un objet dérivé).
  const faites = $derived(lot?.classes.length ?? 0);
  $effect(() => {
    void faites;
    if (!lotEnCours) return;
    void tick().then(() => {
      const a = document.activeElement;
      if (lotEnCours && (!a || a === document.body || !a.isConnected)) focaliser(boutonTout);
    });
  });

  onMount(async () => {
    await tick();
    focaliser(lotEnCours ? boutonTout : boutonRelire);
    // La liste gardée tout de suite (sans réseau) ; la relecture seulement si elle manque ou a plus de 6 h
    // (« 🔄 Relire » force toujours une lecture).
    await chargerListeLuna();
    // Jamais de relecture pendant une récupération ni un passage (revenue sur la page) : son état se remontre tel quel.
    if (relectureNecessaire(miens ? luna.liste : null) && !enRecuperation && !lotEnCours) {
      await relire();
    } else {
      await tick();
      if (focusLibre()) focaliser(focusDArrivee());
    }
  });
</script>

{#snippet carte(o: OffreLuna, aRecuperer: boolean)}
  <!-- Chaque carte a un élément focalisable : son bouton « Récupérer » (à récupérer), sinon la carte elle-même (la croix
       de la manette doit pouvoir s'y arrêter pour la lire et faire défiler la page). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <article class="carte" tabindex={aRecuperer ? undefined : 0} aria-label={aRecuperer ? undefined : `${o.titre} — ${libelleEtat(o.etat, o.boutique)}`}>
    <span class="image">
      <span class="remplacement">{o.titre}</span>
      {#key o.image}
        {#if o.image}
          <!-- Une seule largeur (400) au bureau et au canapé : une seule image réduite gardée par vignette. -->
          <img src={adresseImageParUrl(o.image, 400)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />
        {/if}
      {/key}
    </span>
    <span class="pastilles">
      {#if pastilleBoutique(o)}
        {@const pb = pastilleBoutique(o)!}
        <span class="tag" class:suppose={pb.supposee} aria-hidden={pb.supposee ? 'true' : undefined}>{pb.texte}</span>
        {#if pb.masque}<span class="texte-masque">{pb.masque}</span>{/if}
      {/if}
      {#if o.etat === 'recupere'}<span class="tag ok">✅ {libelleEtat(o.etat)}</span>{:else if o.etat === 'inconnu'}<span class="tag warn">{libelleEtat(o.etat)}</span>{/if}
    </span>
    <span class="nom" title={o.titre}>{o.titre}</span>
    {#if o.etat === 'a_recuperer' || o.etat === 'jouer'}<span class="muted">{libelleEtat(o.etat, o.boutique)}</span>{/if}
    {#if o.date_limite && dateCourte(o.date_limite)}<span class="muted">⏳ jusqu’au {dateCourte(o.date_limite)}</span>{/if}
    {#if aRecuperer}
      {@const r = o.lien ? recup[o.lien] : undefined}
      {#if o.epic_non_relie && r !== 'en_cours'}<p class="muted etat-recup">Ce jeu se récupère sur Epic</p>{/if}
      {#if r && r !== 'en_cours' && r !== 'epic_non_relie'}
        {@const t = texteRecuperation(r, boutiqueEffective(o), canape, o.lien ? (clics[o.lien] ?? 0) : 0)}
        <p class="muted etat-recup" class:ok={t.ton === 'ok'} class:warn={t.ton === 'warn'}>{t.texte}</p>
      {/if}
      {#if recuperable(o)}
        <button
          class="btn petit primary"
          data-a-recuperer
          aria-disabled={r === 'en_cours' || enRecuperation || enLecture || lotEnCours}
          aria-label={r === 'en_cours' ? `Récupération de « ${o.titre} » en cours` : `Récupérer « ${o.titre} »`}
          onclick={(e) => recuperer(o, e)}
        >
          {r === 'en_cours' ? '⏳ Récupération…' : '🎁 Récupérer'}
        </button>
      {:else}
        <button class="btn petit primary" data-a-recuperer aria-disabled="true" aria-label={ariaNonRecuperable(o)} onclick={(e) => recuperer(o, e)}>
          🎁 <span class="bientot">{texteNonRecuperable(o)}</span>
        </button>
      {/if}
    {/if}
  </article>
{/snippet}

<div class="offres-luna" class:canape bind:this={racine}>
  <div class="tete">
    <!-- Garde le focus pendant la lecture (aria-disabled ; le gardien est dans relire). -->
    <button class="btn" bind:this={boutonRelire} aria-disabled={enLecture || lotEnCours} onclick={relire}>{enLecture ? '⏳ Lecture…' : '🔄 Relire'}</button>
    <!-- Lot LU2b-2 : un SEUL bouton, « 🎁 Tout prendre » puis « ⏹ Arrêter » pendant le passage (jamais remplacé par un
         autre élément : il garde le focus et la sélection de la manette). -->
    <button
      class="btn"
      class:primary={!lotEnCours}
      data-tout-prendre
      bind:this={boutonTout}
      aria-disabled={lotEnCours ? !!lot?.arret : enLecture || enRecuperation || aPrendre === 0}
      onclick={tout}
    >
      {lotEnCours ? (lot?.arret ? '⏳ Arrêt…' : '⏹ Arrêter') : aPrendre ? `🎁 Tout prendre (${aPrendre})` : '🎁 Tout prendre'}
    </button>
  </div>

  <div class="ligne-etat" class:alerte={ligne.ton === 'alerte'} class:ok={ligne.ton === 'ok'}>
    <p role="status">{ligne.texte}</p>
    {#if enLecture}<div class="bar indeterminee" aria-hidden="true"><span></span></div>{/if}
    {#if lotEnCours && lot}
      <div class="bar" role="progressbar" aria-label="Tout prendre" aria-valuemin="0" aria-valuemax={lot.offres.length} aria-valuenow={faitesLot(lot)} aria-valuetext={texteBarreLot(lot)}>
        <span style="width: {progresLot(lot)}%"></span>
      </div>
    {/if}
    {#if ligne.connexion && !canape}<button class="btn" onclick={connexionLuna}>🔑 Se connecter</button>{/if}
  </div>

  <section aria-labelledby="luna-a-recuperer">
    <h2 id="luna-a-recuperer">🎁 À récupérer ({compte.total}{compte.aVerifier ? `, dont ${compte.aVerifier} à vérifier` : ''})</h2>
    {#if liste?.prime === false}
      <p class="muted">Ce compte Amazon n’est pas abonné à Prime : les jeux offerts sont réservés aux membres Prime.</p>
    {:else if sections.aRecuperer.length}
      <div class="grille">
        {#each sections.aRecuperer as o, i (`${o.titre}|${o.lien ?? i}`)}{@render carte(o, true)}{/each}
      </div>
    {:else}
      <p class="muted">{liste ? 'Rien à récupérer pour l’instant.' : 'Aucune liste lue pour l’instant.'}</p>
    {/if}
  </section>

  <section aria-labelledby="luna-nuage">
    <!-- LU1 ne lit que l'onglet « Récupérez des jeux » : seuls les jeux en nuage OFFERTS ce mois-ci y sont (le catalogue
         complet, onglet « Jouer Maintenant », viendra dans un lot à part). -->
    <h2 id="luna-nuage">☁ Offerts ce mois-ci, à jouer en nuage ({sections.nuage.length})</h2>
    <p class="muted note">Le catalogue complet des jeux Luna en nuage arrivera dans une prochaine version.</p>
    {#if sections.nuage.length}
      <div class="grille">
        {#each sections.nuage as o, i (`${o.titre}|${o.lien ?? i}`)}{@render carte(o, false)}{/each}
      </div>
    {:else}
      <p class="muted">Aucun jeu à jouer en nuage pour l’instant.</p>
    {/if}
  </section>

  <!-- Repliée par défaut. Un BOUTON (aria-expanded) et non <details> : au canapé, la croix de la manette n'atteint pas
       <summary> (même constat que la page des mods, PageModsPc ; essai de Seb du 20/12 sur cette page : bloqué sur la
       dernière carte, « Déjà récupérés » jamais atteint). A l'ouvre ; ses cartes entrent alors dans la navigation. -->
  <section class="recuperes" aria-labelledby="luna-recuperes">
    <h2>
      <button class="btn" id="luna-recuperes" data-recuperes aria-expanded={recuperesOuverts} aria-controls="luna-recuperes-liste" onclick={() => (recuperesOuverts = !recuperesOuverts)}
        >✅ Déjà récupérés ({sections.recuperes.length}) {recuperesOuverts ? '▴' : '▾'}</button
      >
    </h2>
    <div id="luna-recuperes-liste" hidden={!recuperesOuverts}>
      {#if recuperesOuverts}
        {#if sections.recuperes.length}
          <div class="grille">
            {#each sections.recuperes as o, i (`${o.titre}|${o.lien ?? i}`)}{@render carte(o, false)}{/each}
          </div>
        {:else}
          <p class="muted">Aucun jeu récupéré dans cette liste.</p>
        {/if}
      {/if}
    </div>
  </section>
</div>

<style>
  .offres-luna {
    display: grid;
    gap: calc(14 * var(--u));
    min-width: 0;
  }
  .tete,
  .ligne-etat {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u));
    flex-wrap: wrap;
  }
  .ligne-etat p {
    margin: 0;
    flex: 1 1 calc(240 * var(--u));
    min-width: 0;
  }
  .ligne-etat.alerte p {
    color: var(--warn-texte);
  }
  /* Lot LU2b-2 : un bilan sans souci. */
  .ligne-etat.ok p {
    color: var(--ok-texte);
  }
  .ligne-etat .bar {
    flex: 1 1 100%;
  }
  .bar.indeterminee > span {
    width: 30%;
    animation: en-cours 1.6s ease-in-out infinite;
  }
  @keyframes en-cours {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(340%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar.indeterminee > span {
      width: 100%;
      animation: respire 2.4s ease-in-out infinite;
    }
    @keyframes respire {
      0%,
      100% {
        opacity: 0.35;
      }
      50% {
        opacity: 0.8;
      }
    }
  }
  /* Le résultat d'une récupération : une phrase entière (jamais dans une pastille), dans le ton du résultat. */
  .etat-recup {
    margin: 0;
  }
  .etat-recup.ok {
    color: var(--ok-texte);
  }
  .etat-recup.warn {
    color: var(--warn-texte);
  }
  .bientot {
    font-weight: 400;
    font-size: 0.85em;
  }
  h2 {
    margin: 0 0 calc(8 * var(--u));
    font-size: calc(16 * var(--u));
  }
  .note {
    margin: 0 0 calc(8 * var(--u));
  }
  /* La grille des offres Luna : des vignettes en LARGEUR (16/9, comme les images de Luna ; 0.273.1), donc des cartes
     plus larges et moins de colonnes que les autres grilles de Boutiques (qui gardent leur 2/3). */
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(260 * var(--u)), 1fr));
    gap: calc(14 * var(--u));
  }
  .carte {
    display: grid;
    gap: calc(4 * var(--u));
    align-content: start;
    padding: calc(4 * var(--u));
    border: calc(2 * var(--u)) solid transparent;
    border-radius: calc(8 * var(--u));
    color: var(--ink);
    min-width: 0;
  }
  .carte:focus-visible,
  .carte:focus-within {
    border-color: var(--accent);
  }
  .image {
    position: relative;
    aspect-ratio: 16 / 9;
    border-radius: calc(6 * var(--u));
    overflow: hidden;
    background: color-mix(in srgb, var(--ink) 8%, transparent);
  }
  .image img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Le titre est DERRIÈRE l'image : visible tant qu'elle n'est pas là (ou s'il n'y en a pas). */
  .remplacement {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: calc(8 * var(--u));
    text-align: center;
    color: var(--dim);
    overflow-wrap: anywhere;
  }
  .pastilles {
    display: flex;
    gap: calc(4 * var(--u));
    flex-wrap: wrap;
  }
  .nom {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Au canapé : des cartes plus larges (lisibles à 3 m) ; le focus fort vient de la charte (base.css). */
  .canape .grille {
    grid-template-columns: repeat(auto-fill, minmax(calc(320 * var(--u)), 1fr));
  }
  /* Au canapé, le titre entier sur deux lignes (pas d'infobulle à la manette) ; l'ellipse sur une ligne reste au bureau. */
  .canape .nom {
    white-space: normal;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
  }
</style>
