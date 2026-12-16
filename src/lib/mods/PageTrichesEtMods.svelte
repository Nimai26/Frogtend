<script lang="ts">
  // 🎯 Triches et mods d'un jeu — UNE seule page (TM1, décision de Seb du 16/12 pendant l'essai ZR1 : avant, « ⚙ Gérer
  // le jeu » avait « 🧩 Mods » ET « 🧰 Triches et Cheat Engine », deux pages qui se renvoyaient l'une à l'autre).
  // `/triches?jeu=<id>&onglet=installes|trouver|packs|mods|triches` au bureau, `/taodbox/triches?…` au canapé.
  // Cette coquille porte SEULE le titre, « ← Retour », le bandeau anti-triche, la barre d'onglets du haut et l'écouteur
  // d'Échap / B ; elle embarque les pages d'avant (PageModsPc, PageMods, PageTriches), chacune montée au PREMIER passage
  // sur son onglet puis gardée cachée (ses états, ses lectures paresseuses, sa sélection restent).
  // TM2 (16/12) : l'onglet « 🎯 Triches » porte le trainer, les tables et l'outil Cheat Engine (jeu PC), les codes de
  // triche (jeu émulé) ; le bandeau anti-triche de la coquille y remplace l'étiquette anti-triche de la page Triches.
  // Onglets selon le jeu (décidés en local, sans réseau ; choix de Seb : À PLAT) : un jeu PC où Frogtend pose des mods
  // « 🧩 Installés · 📚 Trouver des mods · 📦 Packs · 🎯 Triches » ; un jeu PC où il n'en pose pas mais où restent des
  // mods de Vortex « 🧩 Installés · 🎯 Triches » (leur retrait, lot M1) ; un jeu Switch « 🧩 Mods · 🎯 Triches » ; tout
  // autre jeu « 🎯 Triches » seul (pas de barre). Changer d'onglet remplace `?onglet=` (aucune page d'historique en plus) : B /
  // Échap quitte la page en un seul appui. Au canapé, LB / RB parcourent la barre du haut (en boucle).
  import { page } from '$app/state';
  import { replaceState } from '$app/navigation';
  import { setContext, tick, untrack } from 'svelte';
  import BarreOnglets from '$lib/contenus/BarreOnglets.svelte';
  import PageMods from '$lib/contenus/PageMods.svelte';
  import { etat } from '$lib/etat.svelte';
  import { modsPcPossibles, partie, restesModsPc } from '$lib/ludotheque/jeu.svelte';
  import { tele } from '$lib/ludotheque/telechargements.svelte';
  import { fenetreOuverte, prendreLaMain, selectionner } from '$lib/taodbox/manette.svelte';
  import { BandeauAntiTriche } from './bandeauAntiTriche.svelte';
  import PageModsPc from './PageModsPc.svelte';
  import PageTriches from './PageTriches.svelte';
  import {
    CLE_ECHAP_TM,
    gardesEchap,
    libelleOngletTM,
    modePcDe,
    ongletDemande,
    ongletDuModePc,
    ongletOuverture,
    ongletsTM,
    etatAntiTriche,
    sorteTM,
    type GardeEchap,
    type ModePc,
    type OngletTM,
  } from './pageTriches';

  type Contenu = 'pc' | 'mods' | 'triches';
  const contenuDe = (o: OngletTM | null): Contenu => (o === 'mods' ? 'mods' : o === 'triches' ? 'triches' : 'pc');

  const id = $derived(Number(page.url.searchParams.get('jeu')));
  const canape = $derived(page.url.pathname.startsWith('/taodbox'));
  const jeu = $derived(tele.jeux[id]);
  const titre = $derived(jeu?.titre ?? page.url.searchParams.get('titre') ?? '');
  const possibles = $derived(modsPcPossibles(id));
  /** Revue TM1 : un jeu PC sans mods possibles où restent des mods de Vortex (lu UNE fois par jeu, avant l'ouverture ;
   * `null` : pas encore lu). Un retrait fini en cours de route ne retire pas l'onglet sous les yeux de la personne. */
  let restes = $state<boolean | null>(null);
  let restesDe: string | null = null;
  $effect(() => {
    const [j, ok, installe] = [id, possibles, !!jeu?.installation];
    untrack(() => {
      const cle = `${j}:${ok}:${installe}`;
      if (cle === restesDe) return;
      restesDe = cle;
      if (ok || !installe) {
        restes = false;
        return;
      }
      restes = null;
      void restesModsPc(j)
        .catch(() => false)
        .then((r) => {
          if (restesDe === cle) restes = r;
        });
    });
  });
  const sorte = $derived(sorteTM(jeu, possibles, restes === true));
  const onglets = $derived(ongletsTM(sorte));
  const choix = $derived(onglets.map((o) => ({ cle: o, libelle: libelleOngletTM(o) })));
  const avecBarre = $derived(onglets.length >= 2);

  /** L'onglet affiché ; `null` : la page des mods d'un jeu PC décide encore (elle s'affiche, « Chargement… »). */
  let onglet = $state<OngletTM | null>(null);
  /** La personne (ou l'adresse) a choisi un onglet : la décision de la page des mods ne passe plus par-dessus. */
  let choixPersonne = false;
  /** Le mode donné à PageModsPc : le dernier de ses onglets CHOISI par la personne (`null` : elle décide). */
  let modePc = $state<ModePc | null>(null);
  /** Les contenus déjà montés (au premier passage sur leur onglet), gardés cachés ensuite. */
  let montes = $state<Record<Contenu, boolean>>({ pc: false, mods: false, triches: false });
  /** Le contenu ouvert à l'arrivée : lui seul pose le focus d'arrivée (les autres, ouverts par un onglet, le laissent
   * sur l'onglet). */
  let premier = $state<Contenu | null>(null);
  /** L'ouverture est décidée (la liste des jeux du PC lue : avant, rien n'est affirmé sur le jeu). */
  let pret = $state(false);
  let cleOuverte: number | null = null;
  let sorteOuverte: string | null = null;
  let barre = $state<HTMLElement | null>(null);

  const affiche = $derived<Contenu>(contenuDe(onglet));

  // L'ouverture, une fois par jeu : l'onglet de l'adresse, Triches pendant une partie de ce jeu, sinon la règle du jeu.
  // Le jeu change de sorte avant tout choix de la personne (la liste du PC relue, un émulateur choisi) : l'ouverture est
  // reprise ; après un choix, un onglet qui n'existe plus n'est jamais laissé choisi.
  $effect(() => {
    const [j, s, charge, connu, lu] = [id, sorte, tele.charge, !!jeu, restes !== null];
    untrack(() => {
      if (j === cleOuverte && (s === sorteOuverte || choixPersonne)) {
        if (onglet && !ongletsTM(s).includes(onglet)) void choisirOnglet(ongletsTM(s)[0], false);
        return;
      }
      if ((!charge && !connu) || !lu) return;
      cleOuverte = j;
      sorteOuverte = s;
      // L'onglet retenu dans l'état de l'historique (`replaceState`) d'abord : le routeur peut garder l'ancienne adresse
      // dans `page.url` après un `replaceState` ; sinon `?onglet=` de l'adresse.
      const retenu = (page.state as { onglet?: string } | undefined)?.onglet;
      const demande = ongletDemande(s, retenu ?? page.url.searchParams.get('onglet'));
      const o = ongletOuverture(s, demande, partie.enJeu === j);
      onglet = o;
      choixPersonne = !!demande;
      modePc = modePcDe(demande ?? o);
      premier = contenuDe(o);
      montes = { pc: false, mods: false, triches: false, [premier]: true };
      pret = true;
    });
  });

  /** Un onglet choisi (clic, A, flèches au bureau, LB / RB au canapé, un geste d'un contenu) : son contenu monté au
   * premier passage, l'adresse remplacée (jamais une page d'historique de plus) ; `focus` : la sélection va (ou reste)
   * sur l'onglet — jamais sur le nouveau contenu (choisi par la personne, l'onglet garde la main). */
  async function choisirOnglet(o: OngletTM, parLaPersonne = true, focus = false) {
    if (!onglets.includes(o)) return;
    if (parLaPersonne) choixPersonne = true;
    onglet = o;
    const m = modePcDe(o);
    if (m && parLaPersonne) modePc = m;
    const c = contenuDe(o);
    if (!montes[c]) montes[c] = true;
    remplacerAdresse(o);
    if (!focus) return;
    await tick();
    selectionner(barre?.querySelector<HTMLElement>(`[role="tab"][data-tm="${o}"]`));
  }

  /** `?onglet=` remplacé dans l'adresse du navigateur, et l'onglet retenu dans l'état de cette entrée de l'historique
   * (aucune page d'historique de plus). SvelteKit ne met pas forcément `page.url` à jour après un `replaceState` : à la
   * réouverture de cette entrée, l'onglet est relu dans `page.state` d'abord. */
  function remplacerAdresse(o: OngletTM) {
    try {
      const u = new URL(page.url);
      u.searchParams.set('onglet', o);
      replaceState(u, { onglet: o });
    } catch {
      // Pas de routeur (tests) : l'onglet change quand même à l'écran.
    }
  }

  /** La page des mods d'un jeu PC a décidé son onglet d'ouverture : appliqué tant que la personne n'a rien choisi. */
  function decider(m: ModePc) {
    // Seul un jeu PC où Frogtend pose des mods laisse sa page décider (aux restes de Vortex : « 🧩 Installés »).
    if (choixPersonne || sorte !== 'pcMods') return;
    onglet = ongletDuModePc(m);
  }

  // Le bandeau d'un jeu à anti-triche (Seb, 08/12), en tête de tous les onglets — la phrase du cœur (`mods_risque`), sinon
  // celle du savoir de « Tous les mods » ; jamais celle d'un autre jeu ou d'un autre profil.
  const bandeau = new BandeauAntiTriche();
  let repli = $state<string | null>(null);
  $effect(() => {
    const [j, ok] = [id, sorte === 'pcMods', etat.profilOuvert?.id];
    untrack(() => {
      repli = null;
      bandeau.lire(j, ok);
    });
  });
  const antiTriche = $derived(sorte === 'pcMods' ? bandeau.texte(repli) : null);
  /** TM2 : dit à l'onglet Triches (une seule mention de l'anti-triche, sans clignotement). */
  const antiTricheTriches = $derived(etatAntiTriche(antiTriche, bandeau.lu, bandeau.coeur, sorte === 'pcMods'));

  // L'UNIQUE écouteur d'Échap / B de la page : un contenu embarqué y branche son geste local (replier une ligne, vider la
  // recherche) et son action en route (on ne quitte pas la page pendant une pose).
  const gardes = gardesEchap();
  let versionGardes = $state(0);
  setContext(CLE_ECHAP_TM, {
    // Appelé dans l'effet d'un contenu : le compteur est changé sans y abonner cet effet (sinon il se relancerait sans fin).
    brancher(g: GardeEchap) {
      untrack(() => versionGardes++);
      const d = gardes.ctx.brancher(g);
      return () => {
        untrack(() => versionGardes++);
        d();
      };
    },
  });
  const occupe = $derived((void versionGardes, gardes.occupe()));

  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' || fenetreOuverte()) return;
    e.preventDefault();
    if (gardes.local(e) || gardes.occupe()) return;
    history.back();
  }

  function revenir() {
    if (gardes.occupe()) return;
    history.back();
  }

  // Au canapé : LB / RB parcourent la barre du haut (en boucle), la sélection sur l'onglet.
  $effect(() => {
    if (!canape || !avecBarre) return;
    return prendreLaMain((c) => {
      if (c !== 'precedent' && c !== 'suivant') return false;
      const l = onglets;
      const i = Math.max(0, l.indexOf(onglet ?? l[0]));
      void choisirOnglet(l[(i + (c === 'suivant' ? 1 : -1) + l.length) % l.length], true, true);
      return true;
    });
  });

  /** L'onglet de la page des mods d'un jeu PC qui la désigne (pour aria-labelledby, même cachée). */
  const ongletPc = $derived(onglet && modePcDe(onglet) ? onglet : ongletDuModePc(modePc ?? 'mes'));
  const idOnglet = (o: OngletTM) => `tm-onglet-${o}`;
  const idPanneau = (c: Contenu) => `tm-panneau-${c}`;
</script>

<svelte:window onkeydown={touche} />

<div class="tm" class:canape>
  <header>
    <button class="btn retour" data-retour-tm aria-disabled={occupe} onclick={revenir}>← Retour</button>
    <h1>🎯 Triches et mods{titre ? ` — ${titre}` : ''}</h1>
  </header>
  {#if antiTriche}
    <!-- Seb, 08/12 : le jeu a un anti-triche — la phrase, en tête de tous les onglets (bureau et canapé ; jamais à
         focaliser : un simple paragraphe). -->
    <p class="bord alerte"><span aria-hidden="true">🛡 </span>{antiTriche}</p>
  {/if}
  {#if !pret}
    <p class="muted">Chargement…</p>
  {:else}
    {#if avecBarre}
      <div bind:this={barre}>
        <BarreOnglets
          grande
          onglets={choix}
          choisi={onglet ?? ongletDuModePc(modePc ?? 'mes')}
          etiquette="Triches et mods de ce jeu"
          {canape}
          choisir={(c) => choisirOnglet(c as OngletTM)}
          attribut="tm"
          prefixeId="tm"
          idPanneau={idPanneau(affiche)}
        />
      </div>
    {/if}
    {#if montes.pc}
      <div class="panneau" role={avecBarre ? 'tabpanel' : undefined} id={idPanneau('pc')} aria-labelledby={avecBarre ? idOnglet(ongletPc) : undefined} hidden={affiche !== 'pc'}>
        <PageModsPc
          {titre}
          mode={modePc}
          {decider}
          repliAntiTriche={(t) => (repli = t)}
        />
      </div>
    {/if}
    {#if montes.mods}
      <div class="panneau" role={avecBarre ? 'tabpanel' : undefined} id={idPanneau('mods')} aria-labelledby={avecBarre ? idOnglet('mods') : undefined} hidden={affiche !== 'mods'}>
        <PageMods {titre} />
      </div>
    {/if}
    {#if montes.triches}
      <div class="panneau" role={avecBarre ? 'tabpanel' : undefined} id={idPanneau('triches')} aria-labelledby={avecBarre ? idOnglet('triches') : undefined} hidden={affiche !== 'triches'}>
        <PageTriches barre={avecBarre} focusArrivee={premier === 'triches'} actif={affiche === 'triches'}
          antiTriche={antiTricheTriches}
          versTrouver={onglets.includes('trouver') ? () => void choisirOnglet('trouver', true, true) : undefined}
        />
      </div>
    {/if}
  {/if}
</div>

<style>
  .tm {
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
  .tm.canape {
    padding: 5vh 5vw;
    height: 100vh;
    max-width: calc(1000 * var(--u));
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
  .panneau:not([hidden]) {
    display: grid;
    gap: calc(12 * var(--u));
    min-width: 0;
  }
  /* Un paragraphe d'alerte : une bordure à gauche, aux couleurs du thème (jamais une couleur en dur). */
  .bord {
    margin: 0;
    padding: calc(6 * var(--u)) calc(10 * var(--u));
    border-left: calc(3 * var(--u)) solid var(--line);
    border-radius: calc(4 * var(--u));
  }
  .bord.alerte {
    border-left-color: var(--warn);
    background: color-mix(in srgb, var(--warn) 10%, transparent);
    overflow-wrap: anywhere;
  }
  .retour[aria-disabled='true'] {
    opacity: 0.6;
    cursor: default;
  }
</style>
