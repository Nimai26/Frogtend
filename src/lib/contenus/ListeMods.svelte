<script lang="ts" generics="M extends ModListe">
  // 🧩 La liste commune des pages de mods d'un jeu (✅ Seb 26/11 : « une fenêtre dédiée pour les mods d'un jeu, avec une
  // barre de recherche et un classement par type » ; M2a, 03/12 : la même page pour les jeux PC). Elle ne connaît que
  // la « source de mods » (`sourceMods.ts`) : les mods Switch (`PageMods.svelte`) ou ceux d'un jeu PC
  // (`$lib/mods/PageModsPc.svelte`) y branchent leur commande de ligne, leur fiche et leur bloc d'état.
  // Onglets (LB / RB au canapé), filtres d'état, recherche (au canapé, MS3b : par le clavier à la manette), filtre par type
  // de mods servi par Firehouse (MS3b : un seul bouton « 🏷 Type », la liste dans la fenêtre maison), paquets de 50 (bureau) ou 25 (canapé),
  // une commande par ligne ; le détail en colonne au bureau, la ligne dépliée au canapé (A déplie, B replie). Une ligne
  // sur laquelle on agit reste affichée, à sa place (`gardes`, `ordreFige`), et le focus ne remonte jamais en haut après une action.
  import type { Snippet } from 'svelte';
  import { tick, untrack } from 'svelte';
  import { compteRecherche } from '$lib/dialogues/filtre';
  import { fenetreOuverte, prendreLaMain, selectionner } from '$lib/taodbox/manette.svelte';
  import { choisir, saisir } from '$lib/dialogues/fenetres.svelte';
  import { libelleVoirPlus, PAQUET_BUREAU, PAQUET_CANAPE } from './mods';
  import BarreOnglets from './BarreOnglets.svelte';
  import {
    AIDE_RECHERCHE_SERVEUR,
    chercherDans,
    figer,
    ident,
    libelleChoix,
    libelleType,
    nombresPar,
    RECHERCHE_SERVEUR_MIN,
    RECHERCHE_SERVEUR_MS,
    rechercheAEnvoyer,
    TOUS_LES_TYPES,
    VOIR_TOUS_LES_TYPES,
    type CtxLigne,
    type CtxOutils,
    type ModListe,
    type SourceMods,
  } from './sourceMods';

  let {
    source,
    titre,
    canape,
    ouverture,
    placeholder = '🔎 Chercher un mod (nom, description, auteur)…',
    aide,
    etat,
    outils,
    commande,
    apresNom,
    sousLigne,
    fiche,
    selecteur,
    pied,
    entete,
    pret = true,
    panneau,
    idListe,
  }: {
    source: SourceMods<M>;
    titre: string;
    canape: boolean;
    /** Change à chaque autre jeu ou autre profil : tout ce que la vue retient est remis à zéro. */
    ouverture: string;
    placeholder?: string;
    /** La ligne d'aide du canapé (les boutons de la manette). */
    aide: string;
    /** Le bloc « où en sont les mods », au-dessus de la recherche. */
    etat?: Snippet;
    /** Les actions de toute la liste affichée (sous les filtres). */
    outils?: Snippet<[CtxOutils<M>]>;
    /** La commande de la ligne (une seule). */
    commande: Snippet<[M, CtxLigne<M>]>;
    /** Ce qui suit le nom dans son bouton (🎵…). */
    apresNom?: Snippet<[M]>;
    /** Les lignes sous la tête (sorte, conflit, raison…). */
    sousLigne?: Snippet<[M]>;
    /** La fiche du mod : en colonne au bureau (`detail`), dans la ligne dépliée au canapé (`ligne`). */
    fiche: Snippet<[M, 'ligne' | 'detail', CtxLigne<M>]>;
    /** M2c : ce qui vient juste sous le titre, avant tout le reste (le choix « Mes mods | Tous les mods »). */
    selecteur?: Snippet;
    /** MS2 : ce qui vient sous la liste (la section repliée des anciens mods de Vortex). */
    pied?: Snippet;
    /** MS2 (revue interface) : ce qui vient en tête du contenu, AVANT le « Chargement… » et le message sans liste de la
     * source (les mods proposés par Firehouse dans « Trouver des mods » : ils ne dépendent pas de Nexus). */
    entete?: Snippet;
    /** MS2 : l'identifiant de la liste (un bouton hors de la liste peut la désigner par aria-controls). */
    idListe?: string;
    /** MS2 : faux tant que la page n'a pas décidé ce qu'elle montre (« Chargement… », aucune sélection posée). */
    pret?: boolean;
    /** MS2 : le contenu sous `selecteur` est le panneau (role="tabpanel") de l'onglet choisi de la barre du haut. */
    panneau?: { id: string; onglet: string };
  } = $props();

  const paquet = $derived(canape ? PAQUET_CANAPE : PAQUET_BUREAU);
  /** M2c : une liste servie page par page par Firehouse (onglets, recherche, tri et pages chez lui). */
  const srv = $derived(source.serveur ?? null);
  /** La recherche part chez Firehouse ≈ 800 ms après la dernière frappe (0.246.3 : à partir de 3 caractères), ou sur Entrée. */
  let minuterieRecherche: ReturnType<typeof setTimeout> | null = null;
  $effect(() => () => {
    if (minuterieRecherche) clearTimeout(minuterieRecherche);
  });

  let onglet = $state('tout');
  let filtre = $state<string | null>(null);
  let recherche = $state('');
  /** 0.246.3 : l'aide sous le champ de recherche servie par Firehouse (lue par le lecteur d'écran avec le champ). */
  const uidListe = $props.id();
  const idAideRecherche = `aide-recherche-${uidListe}`;
  let limite = $state(PAQUET_BUREAU);
  /** Les mods sur lesquels la personne vient d'agir : ils restent affichés, avec leur nouvel état, jusqu'au prochain
   * changement d'onglet, de filtre ou de recherche (jamais une ligne qui disparaît sous le doigt). */
  let gardes = $state<string[]>([]);
  /** L'ordre affiché au moment de la première action (A-TESTER 0.241.0, étape 4) : tant que des lignes sont gardées,
   * chacune garde sa PLACE, pas seulement sa présence (un mod remis puis « rangé » ne saute pas dans le groupe des rangés,
   * loin sous le doigt). Effacé avec `gardes`. */
  let ordreFige = $state.raw<string[] | null>(null);
  /** Au bureau : le mod dont la fiche est dans la colonne de droite. */
  let choisi = $state<string | null>(null);
  /** Au canapé : les lignes dépliées (A sur le nom). */
  let deplies = $state<string[]>([]);
  /** Au bureau, le focus « en roulement » : la seule commande de la liste qui reçoit Tab. */
  let arret = $state<{ cle: string; sorte: 'nom' | 'commande' } | null>(null);
  let premierFocus = $state(false);

  let page_ = $state<HTMLElement | null>(null);
  let liste_ = $state<HTMLElement | null>(null);
  let retourBtn = $state<HTMLButtonElement | null>(null);
  let champ = $state<HTMLInputElement | null>(null);
  let boutonPlus = $state<HTMLButtonElement | null>(null);
  /** MS3b : au canapé, « 🔎 Chercher » (le clavier à la manette). */
  let boutonChercher = $state<HTMLButtonElement | null>(null);
  /** MS3b : ce que le canapé dit d'une recherche qui n'est pas partie (trop courte). */
  let avisRecherche = $state('');
  /** MS3b : « 🏷 Type : … » (le filtre par type de mods) et « Voir tous les types » (sous une liste vide filtrée). */
  let boutonType = $state<HTMLButtonElement | null>(null);
  let boutonVoirTous = $state<HTMLButtonElement | null>(null);
  /** MS3b : les types servis par Firehouse (`null` : aucun filtre à proposer), et le nom du type filtré. */
  const types = $derived(srv?.filtrerCategorie && srv.categories?.length ? srv.categories : null);
  const nomType = $derived(srv?.categorie ? (types?.find((t) => t.cle === srv.categorie)?.libelle ?? null) : null);

  // Calculés une fois par lecture de la liste (363 mods pour Mario Kart 8 Deluxe).
  const mods = $derived(source.mods);
  const index = $derived(source.indexRecherche(mods));
  const nombres = $derived(nombresPar(mods, source.onglets, (m, o) => source.dansOnglet(m, o)));

  const dansLOnglet = $derived(srv ? mods : mods.filter((x) => source.dansOnglet(x, onglet)));
  const nombresFiltres = $derived(nombresPar(dansLOnglet, source.filtres, (m, f) => source.repondAuFiltre(m, f)));
  const filtres = $derived(filtre ? dansLOnglet.filter((x) => source.repondAuFiltre(x, filtre!)) : dansLOnglet);
  const trouves = $derived(!srv && !canape && recherche.trim() ? chercherDans(index, recherche) : null);
  const repondent = $derived(trouves ? filtres.filter((x) => trouves.has(x.cle)) : filtres);
  const visibles = $derived.by(() => {
    if (!gardes.length) return repondent;
    const ok = new Set(repondent.map((x) => x.cle));
    return figer(mods.filter((x) => ok.has(x.cle) || gardes.includes(x.cle)), ordreFige);
  });
  const montres = $derived(srv ? visibles : visibles.slice(0, limite));
  const partiel = $derived(onglet !== 'tout' || !!filtre || !!trouves);
  const ongletsMontres = $derived(srv ? source.onglets : source.onglets.filter((o) => o.cle === 'tout' || o.cle === onglet || nombres[o.cle] > 0));
  /** Le libellé d'un onglet : avec son nombre (servi : seulement quand Firehouse l'a dit). */
  function libelleOnglet(cle: string): string {
    if (!srv) return libelleChoix(source.onglets, cle, nombres[cle]);
    const n = srv.nombre(cle);
    const l = source.onglets.find((x) => x.cle === cle)?.libelle ?? cle;
    return n === null ? l : libelleChoix(source.onglets, cle, n);
  }
  const filtresMontres = $derived(source.filtres.filter((f) => f.cle === filtre || nombresFiltres[f.cle] > 0));
  // Le mod choisi vient de la liste AFFICHÉE : sa ligne existe toujours (la fiche y renvoie par aria-describedby).
  const detailMod = $derived(canape ? null : (montres.find((x) => x.cle === choisi) ?? montres[0] ?? null));

  // La source rend le focus dans la liste AFFICHÉE (filtrée), sinon sur l'action proposée en tête (`data-focus-premier`,
  // M2d), sinon sur « ← Retour ».
  $effect.pre(() => {
    source.brancher({
      ordreVisible: () => visibles.map((x) => x.cle),
      lieuDuFocus: () => ({ conteneur: liste_, secours: page_?.querySelector<HTMLElement>('[data-focus-premier]:not(:disabled)') ?? retourBtn }),
    });
  });

  // Un autre jeu ou un autre profil : tout est remis à zéro (jamais les mods d'un autre profil).
  $effect(() => {
    void ouverture;
    untrack(() => {
      onglet = source.serveur?.onglet ?? 'tout';
      filtre = null;
      recherche = '';
      avisRecherche = '';
      choisi = null;
      deplies = [];
      arret = null;
      premierFocus = false;
      remettre();
    });
  });

  // MS2 (revue interface) : la source apprend quelles lignes sont gardées (elle ne les cache jamais, même repliées).
  $effect(() => {
    const g = gardes;
    untrack(() => source.suivreGardes?.(g));
  });

  // MS2 (essai de Seb du 14/12) : des lignes viennent d'être cachées (le passé replié) : un onglet devenu vide n'est
  // jamais laissé choisi, la vue revient sur « Tout ». Seulement à ce signal : ailleurs, un onglet vidé par une action
  // reste (jamais un onglet qui disparaît sous le doigt).
  $effect(() => {
    if (!source.retourTout) return;
    untrack(() => {
      if (!srv && onglet !== 'tout' && !(nombres[onglet] > 0)) changerOnglet('tout');
    });
  });

  // MS2 (revue interface) : la page redemande « Chargement… » (onglet d'ouverture à redécider) : la sélection sera reposée
  // quand elle sera prête (l'élément qui l'avait a pu disparaître).
  $effect(() => {
    if (!pret) untrack(() => (premierFocus = false));
  });

  // Au canapé : la sélection sur l'élément de tête désigné (`data-focus-tete`, MS2 : le premier mod proposé par
  // Firehouse), sinon le premier mod une fois la liste lue ; sans liste, sur l'action proposée en tête
  // (`data-focus-premier`, M2d : « 📨 Demander… ») ; sinon « ← Retour » — pour la manette. MS2 : jamais quand la
  // sélection est déjà dans une barre d'onglets (la personne vient d'y choisir un onglet : elle y reste).
  $effect(() => {
    if (!canape || !source.charge || !pret || premierFocus) return;
    premierFocus = true;
    tick().then(() => {
      if ((document.activeElement as HTMLElement | null)?.closest?.('[role="tablist"]')) return;
      selectionner(
        page_?.querySelector<HTMLElement>('[data-focus-tete]:not(:disabled)') ??
          page_?.querySelector<HTMLElement>('li[data-cle] [data-sorte="nom"]') ??
          page_?.querySelector<HTMLElement>('[data-focus-premier]:not(:disabled)') ??
          retourBtn,
      );
    });
  });

  // Au canapé : LB / RB changent d'onglet (en boucle) ; le reste va à la navigation habituelle.
  $effect(() => {
    if (!canape) return;
    return prendreLaMain((c) => {
      if (c !== 'precedent' && c !== 'suivant') return false;
      const l = ongletsMontres;
      const i = l.findIndex((o) => o.cle === onglet);
      const o = l[(i + (c === 'suivant' ? 1 : -1) + l.length) % l.length];
      changerOnglet(o.cle);
      tick().then(() => selectionner(page_?.querySelector<HTMLElement>(`[role="tab"][data-onglet="${o.cle}"]`)));
      return true;
    });
  });

  /** Un autre onglet, filtre ou texte : la liste repart du premier paquet, les mods gardés s'en vont. */
  function remettre() {
    limite = paquet;
    gardes = [];
    ordreFige = null;
  }
  function changerOnglet(o: string) {
    onglet = o;
    if (srv) {
      // Un autre onglet chez Firehouse : la recherche repart de zéro.
      recherche = '';
      avisRecherche = '';
      if (minuterieRecherche) clearTimeout(minuterieRecherche);
      srv.changerOnglet(o);
    }
    remettre();
  }

  /** M2c : la recherche chez Firehouse (la source jette les réponses dépassées). 0.246.3 : Nexus prend le mot entier,
   * donc jamais une question par lettre : rien avant 3 caractères, puis ≈ 800 ms après la dernière frappe ; un champ
   * vidé (✕, Échap) réaffiche tout de suite la liste sans recherche. */
  function surRecherche() {
    remettre();
    if (!srv) return;
    if (minuterieRecherche) clearTimeout(minuterieRecherche);
    minuterieRecherche = null;
    const q = rechercheAEnvoyer(recherche);
    if (q === null) return;
    if (q === '') {
      srv.rechercher('');
      return;
    }
    minuterieRecherche = setTimeout(() => {
      minuterieRecherche = null;
      srv?.rechercher(q);
    }, RECHERCHE_SERVEUR_MS);
  }

  /** 0.246.3 : Entrée lance la recherche chez Firehouse tout de suite (au moins 3 caractères). */
  function surEntreeRecherche(e: KeyboardEvent) {
    if (e.key !== 'Enter' || !srv) return;
    e.preventDefault();
    const q = rechercheAEnvoyer(recherche);
    if (q === null) return;
    if (minuterieRecherche) clearTimeout(minuterieRecherche);
    minuterieRecherche = null;
    srv.rechercher(q);
  }

  /** MS3b : au canapé, la recherche chez Firehouse par le clavier à la manette. Au retour, elle part TOUT DE SUITE
   * (jamais la minuterie de la frappe) ; trop courte, rien ne part et c'est dit ; annulée, rien ne change. La sélection
   * revient sur « 🔎 Chercher » (jamais sur le premier mod : la liste arrive après). */
  async function chercherAuCanape() {
    if (!srv) return;
    const t = await saisir('Chercher un mod', { valeur: recherche, libelleValider: 'Chercher', aide: AIDE_RECHERCHE_SERVEUR, max: 100 });
    if (t !== null && srv) {
      const q = rechercheAEnvoyer(t);
      if (q === null) avisRecherche = `« ${t.trim()} » est trop court : il faut au moins ${RECHERCHE_SERVEUR_MIN} caractères. Rien n’a été cherché.`;
      else lancerRecherche(q);
    }
    await tick();
    selectionner(boutonChercher);
  }

  /** MS3b : « ✕ » au canapé : la liste sans recherche, la sélection sur « 🔎 Chercher » (le ✕ disparaît). */
  async function effacerRechercheCanape() {
    lancerRecherche('');
    await tick();
    selectionner(boutonChercher);
  }

  function lancerRecherche(q: string) {
    avisRecherche = '';
    recherche = q;
    remettre();
    if (minuterieRecherche) clearTimeout(minuterieRecherche);
    minuterieRecherche = null;
    srv?.rechercher(q);
  }

  /** MS3b : « 🏷 Type » ouvre la fenêtre maison des types (« Tous les types », puis les types dans l'ordre servi), au
   * bureau comme au canapé (A ouvre, la croix choisit). Un choix relit la liste depuis la page 1, la recherche gardée ;
   * la sélection revient sur « 🏷 Type » (jamais sur le premier mod : la liste arrive après) — au canapé, sur « Voir tous
   * les types » si la liste filtrée est déjà là, vide. */
  async function choisirType() {
    if (!types) return;
    const actuel = srv?.categorie ?? null;
    const c = await choisir<string>('🏷 Quel type de mods ?', [
      { valeur: '', libelle: TOUS_LES_TYPES, premier: actuel === null },
      ...types.map((t) => ({ valeur: t.cle, libelle: t.libelle, premier: t.cle === actuel })),
    ]);
    if (c !== null) appliquerType(c || null);
    await tick();
    selectionner(canape && boutonVoirTous ? boutonVoirTous : boutonType);
  }

  /** MS3b : « Voir tous les types » : le filtre retiré, la sélection sur « 🏷 Type ». */
  async function voirTousLesTypes() {
    appliquerType(null);
    await tick();
    selectionner(boutonType);
  }

  /** MS3b : le type part chez Firehouse ; une recherche tapée dont la minuterie attendait part AVEC (une seule question). */
  function appliquerType(c: string | null) {
    if (!srv?.filtrerCategorie) return;
    const enAttente = minuterieRecherche ? rechercheAEnvoyer(recherche) : null;
    if (minuterieRecherche) clearTimeout(minuterieRecherche);
    minuterieRecherche = null;
    remettre();
    srv.filtrerCategorie(c, enAttente ?? undefined);
  }

  // MS3b : au canapé, une liste filtrée arrivée vide : la sélection va sur « Voir tous les types » (seulement si elle
  // était sur « 🏷 Type » ou nulle part : jamais arrachée d'un onglet ou d'un autre bouton).
  $effect(() => {
    const b = boutonVoirTous;
    if (!canape || !b) return;
    untrack(() => {
      const a = document.activeElement;
      if (!a || a === document.body || !a.isConnected || a === boutonType) selectionner(b);
    });
  });

  /** M2c : « Voir N de plus » chez Firehouse : le focus va au premier mod ajouté. */
  async function voirPlusServeur() {
    if (!srv || srv.enChargement) return;
    const premier = visibles.length;
    const n = await srv.chargerSuite();
    await tick();
    const cle = n > 0 ? visibles[premier]?.cle : null;
    const e = cle ? liste_?.querySelector<HTMLElement>(`li[data-cle="${cle}"] [data-sorte="nom"]`) : null;
    if (e) selectionner(e);
  }
  function changerFiltre(f: string) {
    filtre = filtre === f ? null : f;
    remettre();
  }

  function garder(cles: string[]) {
    // Appelé AVANT l'action : la liste affichée a encore son ordre d'avant, c'est lui qui est figé.
    if (!ordreFige) ordreFige = visibles.map((x) => x.cle);
    const n = cles.filter((c) => !gardes.includes(c));
    if (n.length) gardes = [...gardes, ...n];
  }

  /** « Voir 50 de plus » : le focus va au premier mod ajouté (le clavier et la manette continuent de là). */
  async function voirPlus() {
    const premier = limite;
    limite += paquet;
    await tick();
    const cle = visibles[premier]?.cle;
    const e = cle ? liste_?.querySelector<HTMLElement>(`li[data-cle="${cle}"] [data-sorte="nom"]`) : null;
    if (e) selectionner(e);
  }

  const arretEffectif = $derived.by(() => {
    const a = arret && montres.some((x) => x.cle === arret!.cle) ? arret : montres[0] ? { cle: montres[0].cle, sorte: 'nom' as const } : null;
    if (!a || a.sorte === 'nom') return a;
    const x = montres.find((y) => y.cle === a.cle)!;
    return source.commandeActive(x) ? a : { cle: a.cle, sorte: 'nom' as const };
  });
  /** Au bureau, une seule commande de la liste reçoit Tab ; au canapé, la croix suit la géométrie. */
  function tab(x: M, sorte: 'nom' | 'commande'): number | undefined {
    if (canape) return undefined;
    return arretEffectif?.cle === x.cle && arretEffectif.sorte === sorte ? 0 : -1;
  }

  function surFocus(x: M, sorte: 'nom' | 'commande') {
    arret = { cle: x.cle, sorte };
    if (!canape) choisi = x.cle;
  }

  const elementDe = (cle: string, sorte: 'nom' | 'commande') =>
    liste_?.querySelector<HTMLElement>(`li[data-cle="${cle}"] [data-sorte="${sorte}"]:not([disabled])`) ?? null;

  /** Au bureau : haut / bas d'un mod à l'autre (la même colonne ; sous le dernier, « Voir N de plus »), Début / Fin au
   * premier et au dernier affichés, gauche / droite entre le nom et la commande. */
  function surTouche(e: KeyboardEvent, x: M, sorte: 'nom' | 'commande') {
    if (canape) return;
    let cible: HTMLElement | null = null;
    const viser = (y: M | undefined) => (y ? (elementDe(y.cle, sorte) ?? elementDe(y.cle, 'nom')) : null);
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      const i = montres.findIndex((y) => y.cle === x.cle);
      const suivant = montres[i + (e.key === 'ArrowDown' ? 1 : -1)];
      cible = suivant ? viser(suivant) : e.key === 'ArrowDown' ? boutonPlus : null;
    } else if (e.key === 'Home') cible = viser(montres[0]);
    else if (e.key === 'End') cible = viser(montres[montres.length - 1]);
    else if (e.key === 'ArrowRight' && sorte === 'nom') cible = elementDe(x.cle, 'commande');
    else if (e.key === 'ArrowLeft' && sorte === 'commande') cible = elementDe(x.cle, 'nom');
    else return;
    e.preventDefault();
    if (cible) {
      cible.focus();
      cible.scrollIntoView?.({ block: 'nearest' });
    }
  }

  const ctx: CtxLigne<M> = { tab, surFocus, surTouche, garder };
  const ctxOutils = $derived<CtxOutils<M>>({ repondent, partiel, garder });

  function surNom(x: M) {
    if (!canape) {
      choisi = x.cle;
      return;
    }
    deplies = deplies.includes(x.cle) ? deplies.filter((c) => c !== x.cle) : [...deplies, x.cle];
  }

  async function replier(cle: string) {
    deplies = deplies.filter((c) => c !== cle);
    await tick();
    selectionner(elementDe(cle, 'nom'));
  }

  /** Échap (ou B à la manette) : replier la ligne dépliée (canapé), vider la recherche (bureau), sinon revenir — jamais
   * par-dessus une fenêtre maison (elle se ferme d'abord). */
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' || fenetreOuverte()) return;
    e.preventDefault();
    if (!canape && e.target === champ && recherche) {
      recherche = '';
      surRecherche();
      return;
    }
    if (canape) {
      const cle = (document.activeElement as HTMLElement | null)?.closest<HTMLElement>('li[data-cle]')?.dataset.cle;
      if (cle && deplies.includes(cle)) {
        replier(cle);
        return;
      }
    }
    history.back();
  }
</script>

<svelte:window onkeydown={touche} />

{#snippet ligne(x: M)}
  {@const ouverte = canape && deplies.includes(x.cle)}
  <!-- `tabindex="-1"` : le focus y revient après une action qui fait disparaître le bouton choisi. -->
  <li class:grise={source.grise(x)} class:choisi={!canape && detailMod?.cle === x.cle} data-cle={x.cle} tabindex="-1">
    <div class="tete">
      <button
        class="nom"
        data-sorte="nom"
        tabindex={tab(x, 'nom')}
        aria-expanded={canape ? ouverte : undefined}
        aria-controls={canape && ouverte ? ident('fiche', x) : undefined}
        aria-current={!canape && detailMod?.cle === x.cle ? 'true' : undefined}
        onclick={() => surNom(x)}
        onfocus={() => surFocus(x, 'nom')}
        onkeydown={(e) => surTouche(e, x, 'nom')}
      >
        {x.nom}{#if apresNom}{@render apresNom(x)}{/if}
      </button>
      <span class="action">{@render commande(x, ctx)}</span>
    </div>
    {#if sousLigne}{@render sousLigne(x)}{/if}
    {#if ouverte}
      <div class="fiche" id={ident('fiche', x)}>{@render fiche(x, 'ligne', ctx)}</div>
    {:else if x.description.trim()}
      <p class="description replie">{x.description}</p>
    {/if}
  </li>
{/snippet}

<div class="page-mods" class:canape bind:this={page_}>
  <header>
    <button class="btn" bind:this={retourBtn} onclick={() => history.back()}>← Retour</button>
    <h1>🧩 Mods{titre ? ` — ${titre}` : ''}</h1>
  </header>
  {#if selecteur}{@render selecteur()}{/if}
  {#if panneau}
    <!-- MS2 : tout ce qui suit la barre du haut est le panneau de son onglet choisi. -->
    <div class="panneau" role="tabpanel" id={panneau.id} aria-labelledby={panneau.onglet}>{@render contenu()}</div>
  {:else}
    {@render contenu()}
  {/if}
  {#if canape}
    <footer class="aide">{aide}</footer>
  {/if}
</div>

{#snippet contenu()}
  {#if entete && pret}{@render entete()}{/if}
  {#if !source.charge || !pret}
    <p class="muted">Chargement…</p>
  {:else if source.messageSansListe !== null}
    <p class="muted">{source.messageSansListe}</p>
  {:else}
    {#if etat}{@render etat()}{/if}

    {#if mods.length || srv}
      {#if !canape && (!srv || srv.recherchable)}
        <div class="recherche">
          <input class="filtre" type="search" bind:this={champ} {placeholder} aria-label="Chercher un mod" bind:value={recherche} oninput={surRecherche} onkeydown={surEntreeRecherche} aria-describedby={srv ? idAideRecherche : undefined} />
          {#if srv}<p class="muted aide-recherche" id={idAideRecherche}>{AIDE_RECHERCHE_SERVEUR}</p>{/if}
          <!-- Sans résultat, un seul message : celui de la liste vide (qui dit pourquoi). -->
          <p class="muted" aria-live="polite">{trouves && repondent.length ? compteRecherche(repondent.length, filtres.length) : ''}</p>
        </div>
      {:else if canape && srv?.recherchable}
        <!-- MS3b : au canapé, la recherche par le clavier à la manette ; le texte cherché, et « ✕ » pour l'effacer. -->
        <div class="recherche-canape">
          <button class="btn" bind:this={boutonChercher} onclick={chercherAuCanape}>🔎 Chercher</button>
          {#if recherche}
            <span class="cherche">Recherche : « {recherche} »</span>
            <button class="btn petit" aria-label="Effacer la recherche « {recherche} »" onclick={effacerRechercheCanape}>✕</button>
          {/if}
          <p class="muted avis" aria-live="polite">{avisRecherche}</p>
        </div>
      {/if}
      <BarreOnglets onglets={ongletsMontres} choisi={onglet} etiquette="Sortes de mods" {canape} choisir={changerOnglet} libelle={(o) => libelleOnglet(o.cle)} />
      {#if types}
        <!-- MS3b : le filtre par type de mods, servi par Firehouse : UN bouton (la liste dans la fenêtre maison), pas une
             rangée de puces (11 types, dont certains vides pour ce jeu). -->
        <div class="filtres">
          <button class="btn petit" bind:this={boutonType} class:actif={!!srv?.categorie} aria-haspopup="dialog" onclick={choisirType}>{libelleType(nomType)}</button>
        </div>
      {/if}
      {#if srv && srv.tris.length}
        <!-- M2c : le tri chez Firehouse (un seul à la fois). MS2 (13/12, Seb : « au canapé il n'y a ni recherche ni tri ») :
             au canapé aussi, des boutons que la croix atteint et que A choisit — seulement là où Firehouse sert un tri. -->
        <div class="filtres" role="group" aria-label="Trier">
          {#each srv.tris as t (t.cle)}
            <button class="btn petit" aria-pressed={srv.tri === t.cle} onclick={() => srv?.trier(t.cle)}>{t.libelle}</button>
          {/each}
        </div>
      {/if}
      {#if filtresMontres.length}
        <div class="filtres" role="group" aria-label="Filtrer par état">
          {#each filtresMontres as f (f.cle)}
            <button class="btn petit" aria-pressed={filtre === f.cle} onclick={() => changerFiltre(f.cle)}>{libelleChoix(source.filtres, f.cle, nombresFiltres[f.cle])}</button>
          {/each}
        </div>
      {/if}
      {#if outils}{@render outils(ctxOutils)}{/if}
    {/if}

    <div class="corps">
      <div class="colonne">
        {#if !visibles.length}
          <p class="muted">{source.pourquoiVide(onglet, filtre, recherche, mods.length)}</p>
          {#if types && srv?.categorie && !srv.enChargement}
            <!-- MS3b : une liste vide à cause du type choisi : de quoi retirer le filtre, sans remonter le chercher. -->
            <button class="btn petit voir-tous" bind:this={boutonVoirTous} onclick={voirTousLesTypes}>{VOIR_TOUS_LES_TYPES}</button>
          {/if}
        {:else}
          <ul bind:this={liste_} id={idListe} aria-label="Mods">
            {#each montres as x (x.cle)}{@render ligne(x)}{/each}
          </ul>
          {#if srv}
            {#if srv.auPlafond && srv.encore > 0}
              <p class="muted">{canape ? 'Tu as vu les mods les plus appréciés de ce jeu.' : 'D’autres mods existent : affine la recherche pour les trouver.'}</p>
            {:else if srv.encore > 0}
              <button class="btn petit" bind:this={boutonPlus} aria-disabled={srv.enChargement ? 'true' : undefined} onclick={voirPlusServeur}
                >{srv.enChargement ? 'Chargement…' : libelleVoirPlus(0, srv.encore, srv.paquet)}</button
              >
            {/if}
          {:else if visibles.length > limite}
            <button class="btn petit" bind:this={boutonPlus} onclick={voirPlus}>{libelleVoirPlus(limite, visibles.length, paquet)}</button>
          {/if}
        {/if}
      </div>
      {#if detailMod}
        <aside class="detail" aria-label="Fiche du mod">{@render fiche(detailMod, 'detail', ctx)}</aside>
      {/if}
    </div>
    {#if pied}{@render pied()}{/if}
  {/if}
{/snippet}

<style>
  .page-mods {
    display: grid;
    gap: calc(12 * var(--u));
    padding: calc(20 * var(--u));
    max-width: calc(1200 * var(--u));
    margin: 0 auto;
    width: 100%;
    box-sizing: border-box;
    align-content: start;
    overflow: auto;
    height: 100%;
  }
  /* Au canapé : marge de sécurité de la télé (charte § 7) ; la page défile, la manette suit le focus. */
  .page-mods.canape {
    padding: 5vh 5vw;
    height: 100vh;
    max-width: calc(1000 * var(--u));
  }
  /* MS2 : le panneau de l'onglet choisi garde l'espacement de la page. */
  .panneau {
    display: grid;
    gap: calc(12 * var(--u));
    min-width: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: calc(14 * var(--u));
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: calc(22 * var(--u));
    overflow-wrap: anywhere;
  }
  .filtre {
    width: 100%;
    box-sizing: border-box;
    min-height: var(--cible-min);
  }
  .recherche {
    display: grid;
    gap: calc(4 * var(--u));
  }
  .recherche-canape {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: calc(8 * var(--u));
  }
  .cherche {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .avis {
    flex-basis: 100%;
  }
  .voir-tous {
    justify-self: start;
  }
  .aide-recherche {
    margin: 0;
    font-size: calc(12 * var(--u));
  }
  .filtres {
    display: flex;
    gap: calc(6 * var(--u));
    flex-wrap: wrap;
  }
  /* Le filtre ou le tri allumé : la sélection de la charte (jamais la couleur seule : aria-pressed est dit, et le contour
     reste celui du focus ; MS3b : « 🏷 Type » allumé dit son type dans son texte). L'onglet choisi : dans `BarreOnglets`. */
  [aria-pressed='true'],
  .actif {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    border-color: var(--accent);
    font-weight: 600;
  }
  .corps {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 0.8fr);
    gap: calc(16 * var(--u));
    align-items: start;
  }
  .canape .corps {
    grid-template-columns: minmax(0, 1fr);
  }
  .colonne {
    display: grid;
    gap: calc(10 * var(--u));
    min-width: 0;
  }
  /* La fiche du mod choisi reste en vue pendant que la liste défile. */
  .detail {
    position: sticky;
    top: 0;
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(12 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    background: var(--panel);
    min-width: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: calc(8 * var(--u));
  }
  li {
    display: grid;
    gap: calc(4 * var(--u));
    padding: calc(6 * var(--u)) calc(8 * var(--u)) calc(8 * var(--u));
    border-bottom: 1px solid var(--line);
    border-left: calc(3 * var(--u)) solid transparent;
  }
  li:last-child {
    border-bottom: none;
  }
  li.choisi {
    border-left-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 8%, transparent);
  }
  li:focus {
    outline: calc(2 * var(--u)) solid var(--accent);
    outline-offset: calc(2 * var(--u));
  }
  .tete {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: calc(8 * var(--u));
    align-items: center;
  }
  /* Le nom : un bouton qui se lit comme un titre (la fiche au bureau, la ligne dépliée au canapé). */
  .nom {
    justify-self: start;
    background: none;
    border: none;
    padding: calc(4 * var(--u)) 0;
    min-height: var(--cible-min);
    color: var(--ink);
    font: inherit;
    font-weight: 600;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .nom:focus-visible {
    outline: calc(2 * var(--u)) solid var(--accent);
    outline-offset: calc(2 * var(--u));
  }
  .action {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: calc(6 * var(--u));
  }
  .grise .nom {
    color: var(--dim);
  }
  .description {
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  .replie {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    color: var(--dim);
  }
  .fiche {
    display: grid;
    gap: calc(4 * var(--u));
  }
  /* Les petits boutons de la liste : la cible garde 40 px au moins (charte § 4). */
  .petit {
    min-height: var(--cible-min);
    padding: calc(5 * var(--u)) calc(11 * var(--u));
    font-size: calc(12 * var(--u));
  }
  .aide {
    color: var(--dim);
    text-align: center;
  }
  p {
    margin: 0;
  }
</style>
