<script lang="ts">
  // 🎯 Triches et mods d'un jeu (lot 8), servie par `/triches` (bureau) et `/taodbox/triches` (canapé, à la manette —
  // Seb, 09/12). Décision de Seb (02/10) : Frogtend ne télécharge pas lui-même les bases de triche ni les listes de
  // mods ; Firehouse les fournit, jeu par jeu (contrat 13). Frogtend pose un fichier de codes dans le dossier du profil
  // de l'émulateur, sur demande ; les pages de mods s'ouvrent dans le navigateur (au bureau seulement), avec une copie du
  // jeu PROPOSÉE avant de modder.
  // Les tables Cheat Engine servies (contrat 1.68, étape 1 du lot, 09/12) se POSENT avec le jeu (accord avec la taille)
  // au bureau comme au canapé, et s'ouvrent dans Cheat Engine pendant une partie de ce jeu — au bureau ; au canapé,
  // l'ouverture passera par le menu en jeu (étape 2). Une version plus ancienne posée et intacte s'ouvre encore, même
  // quand Firehouse ne répond pas.
  // TM1 (16/12, décision de Seb : une seule page « 🎯 Triches et mods ») : toujours dans la coquille
  // `PageTrichesEtMods` (onglet « 🎯 Triches ») — ni titre ni « ← Retour » ni écouteur d'Échap à elle (ceux de la
  // coquille, qui respecte `occupe`), et le focus d'arrivée seulement si la coquille le lui laisse (`focusArrivee`).
  // TM2 (16/12, cadrage validé par Seb) : l'onglet rangé. Un jeu PC : (a) 🎯 Trainer (déplacé depuis les mods : là où
  // Frogtend pose des mods), (b) Tables Cheat Engine, (c) l'outil Cheat Engine en bas (installer, lancer, brancher,
  // « 🛟 Me redemander ») — pas de section « Codes de triche » vide. Un jeu émulé : les codes de triche SEULS (aucun
  // Cheat Engine). La section « Mods » est partie (la page des mods est dans les onglets voisins ; le lien PCGamingWiki
  // est en pied de « 📚 Trouver des mods »). L'étiquette anti-triche ne se montre que si la coquille n'a pas son bandeau.
  // À la fin d'une partie de ce jeu : triches, tables posées et trainer relus.
  import { estTableServie, etatTableCe, poseesSansService, tableCeAffichee, type TableServieComplete } from './tableCe';
  import { page } from '$app/state';
  import { getContext, tick, untrack } from 'svelte';
  import { api, taille, type TableCeServie, type TablePoseeCe, type TrichesJeu } from '$lib/api';
  import { pourLeJeu } from '$lib/emulateurs/choix';
  import { proposerOutils } from '$lib/emulateurs/outils.svelte';
  import { installerParFirehouse } from '$lib/emulateurs/assistant.svelte';
  import { confirmer, toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { etat } from '$lib/etat.svelte';
  import { tele } from '$lib/ludotheque/telechargements.svelte';
  import { jeuPcSansEmulateur, modsPcPossibles, partie, tablesCePossibles } from '$lib/ludotheque/jeu.svelte';
  import BlocTrainer from './BlocTrainer.svelte';
  import { proposerCopieAvantMod } from './copieAvantMod';
  import { TrainerJeu } from './trainer.svelte';
  import { brancherCheatEngine, messageBranchement, ouvrirTable, poserTable, redemanderSansSauvegarde } from './cheatengine';
  import { seulementAuBureau } from '$lib/taodbox/canape';
  import { CLE_ECHAP_TM, focusApresAction, type EchapTM, type EtatAntiTriche } from './pageTriches';
  import { selectionner } from '$lib/taodbox/manette.svelte';

  let {
    focusArrivee: prendreFocus = true,
    barre = false,
    actif = true,
    antiTriche = 'libre',
    versTrouver,
  }: {
    /** La coquille a une barre d'onglets (l'aide de la manette cite alors LB / RB). */
    barre?: boolean;
    /** Le focus d'arrivée est-il pour cette page ? (Faux : ouverte par un onglet, le focus reste sur l'onglet.) */
    focusArrivee?: boolean;
    /** TM2 : l'onglet « 🎯 Triches » est à l'écran (la page reste montée, cachée, sur les autres onglets). */
    actif?: boolean;
    /** TM2 : l'anti-triche vu par la coquille (son bandeau, sa lecture en cours, « aucun ») : une seule mention. */
    antiTriche?: EtatAntiTriche;
    /** TM2 (revue) : l'onglet « 📚 Trouver des mods » de la même page, où se choisit le jeu de Nexus du trainer. */
    versTrouver?: () => void;
  } = $props();
  const id = $derived(Number(page.url.searchParams.get('jeu')));
  const canape = $derived(page.url.pathname.startsWith('/taodbox'));
  const jeu = $derived(tele.jeux[id]);
  let t = $state<TrichesJeu | null>(null);
  let erreur = $state<string | null>(null);
  let page_ = $state<HTMLElement | null>(null);

  /** La lecture en cours des triches (une réponse arrivée après une lecture plus récente est ignorée). */
  let lectureTriches = 0;
  /** Lit les triches du jeu chez Firehouse ; `garder` : une relecture (après une partie) — ce qui est affiché reste
   * jusqu'à la réponse, et un échec ne l'efface pas. */
  function lireTriches(n: number, garder = false): Promise<unknown> {
    const g = ++lectureTriches;
    if (!garder) {
      t = null;
      erreur = null;
    }
    return api
      .jeuTriches(n)
      .then((r) => {
        if (g !== lectureTriches) return;
        [t, erreur] = [r, null];
      })
      .catch((e) => {
        if (g !== lectureTriches || (garder && t)) return;
        erreur = motifDuRefus(e);
      });
  }

  $effect(() => {
    const n = id;
    const liste = untrack(() => lireTriches(n));
    // Le focus attend aussi Cheat Engine et les tables posées (lus une première fois) : sans eux, il pourrait tomber sur
    // un bouton qui disparaît aussitôt (« ⬇ Installer Cheat Engine », « ⬇ Poser »…).
    // (`tick` : la lecture des tables posées est lancée par un effet déclaré plus bas.)
    // Le trainer est attendu au plus 1,5 s (il passe par Firehouse) : la sélection n'attend jamais plus longtemps.
    untrack(() =>
      tick()
        .then(() => Promise.allSettled([liste, premiereRecherche, premieresPosees, Promise.race([premierTrainer, new Promise((r) => setTimeout(r, 1500))])]))
        .then(() => focusArrivee()),
    );
  });

  /** Un jeu PC (lancé sans émulateur ; un jeu pas encore installé de la plateforme Windows aussi) : trainer, tables et
   * Cheat Engine. Sinon (jeu émulé, ou jeu inconnu de ce PC) : les codes de triche seuls (jamais Cheat Engine). */
  const pc = $derived(jeuPcSansEmulateur(id) || (!!jeu && !jeu.installation && jeu.plateforme === 'Windows'));

  /** TM2 : le trainer du jeu (lu par cette page, jamais celui d'un autre profil), là où Frogtend pose des mods. */
  const trainer = new TrainerJeu();
  const trainerPossible = $derived(modsPcPossibles(id));
  let premierTrainer: Promise<void> = Promise.resolve();
  /** Le jeu et le profil pour lesquels le trainer est ouvert (`''` : aucun). */
  let cleTrainer = '';
  $effect(() => {
    const [j, p, ok] = [id, etat.profilOuvert?.id ?? '', trainerPossible];
    untrack(() => {
      const cle = `${j}:${p}`;
      if (!ok) {
        // Plus de trainer possible ici : oublié, et une lecture en cours ignorée à son retour.
        cleTrainer = '';
        trainer.vider();
        return;
      }
      // Même jeu, même profil : jamais relu (ni effacé) ; un autre jeu ou un autre profil : ouvert (jamais celui d'un
      // autre profil).
      if (cle === cleTrainer) return;
      cleTrainer = cle;
      nexus = null;
      nexusDemande = '';
      premierTrainer = trainer.ouvrir(j);
    });
  });

  /** Revue TM2 : le jeu de Nexus pas encore retenu (`sans_jeu_nexus`) — la page le demande elle-même au cœur, UNE fois
   * par jeu et profil (le cœur retient le jeu que Firehouse donne avec certitude) ; retenu : le trainer est relu ; à
   * choisir : la personne le choisit dans « 📚 Trouver des mods » ; inconnu : c'est dit. */
  let nexus = $state<'a_choisir' | 'a_choisir_sous_jeu' | 'inconnu' | null>(null);
  let nexusDemande = '';
  $effect(() => {
    const sans = trainer.vu?.etat === 'sans_jeu_nexus';
    if (!sans) return;
    untrack(() => {
      const cle = cleTrainer;
      if (!cle || nexusDemande === cle) return;
      nexusDemande = cle;
      const n = id;
      Promise.resolve()
        .then(() => api.modsPcJeuNexus(n))
        .then((r) => {
          if (cleTrainer !== cle) return;
          if (r.etat === 'pret') {
            nexus = null;
            if (!trainer.occupe) void trainer.relire(true);
          } else nexus = r.etat;
        })
        .catch(() => {});
    });
  });
  /** La section « 🎯 Trainer » a-t-elle quelque chose à dire (un trainer, « pas encore de jeu Nexus », une erreur) ? */
  const trainerMontre = $derived(trainerPossible && ((!!trainer.vu && trainer.vu.etat !== 'aucun') || !!trainer.erreur));

  // TM2 : l'onglet revient à l'écran (après un passage par « 📚 Trouver des mods », où le jeu de Nexus a pu être choisi,
  // ou par « 📦 Packs ») : le trainer est relu — jamais pendant une action.
  let actifAvant = untrack(() => actif);
  $effect(() => {
    const a = actif;
    untrack(() => {
      if (a && !actifAvant && trainerPossible && !trainer.occupe) {
        // Le jeu de Nexus a pu être choisi dans « Trouver des mods » : redemandé si besoin.
        nexusDemande = '';
        void trainer.relire(true);
      }
      actifAvant = a;
    });
  });

  // TM2 : une partie de CE jeu finie : les triches, les tables posées, la réponse « sans sauvegarde » et le trainer sont
  // relus (une table posée ou ouverte, un trainer confirmé ou retiré). Une valeur simple (leçon 28/10).
  const enPartieIci = $derived(partie.enJeu === id);
  let partieAvant = untrack(() => enPartieIci);
  $effect(() => {
    const p = enPartieIci;
    untrack(() => {
      if (partieAvant && !p) relireApresPartie();
      partieAvant = p;
    });
  });
  function relireApresPartie() {
    const n = id;
    void lireTriches(n, true);
    void relirePosees();
    void chercherCheatEngine();
    api.cheatengineSansSauvegardeLu(n).then((r) => (sansSauvegarde = r)).catch(() => {});
    if (trainerPossible && !trainer.occupe) void trainer.relire(true);
  }

  /** À l'arrivée (une fois tout lu, ou en échec) : le premier bouton utile prend le focus (à la manette comme au
   * clavier) — jamais « ← Retour » s'il y a mieux. */
  let arrivee = false;
  async function focusArrivee() {
    if (arrivee) return;
    arrivee = true;
    if (!prendreFocus) return;
    await tick();
    const l = [...(page_?.querySelectorAll<HTMLElement>('button:not([disabled]):not([aria-disabled="true"])') ?? [])];
    selectionner(l.find((b) => !b.classList.contains('retour')) ?? l[0]);
  }

  /** L'émulateur de ce jeu sur ce PC (et son identifiant Frogtend, pour ne montrer que ses codes). */
  const emulateur = $derived(jeu ? pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, jeu.plateforme, id) : null);
  let idEmulateur = $state<string | null>(null);
  $effect(() => {
    const prog = emulateur?.programme?.toLowerCase();
    idEmulateur = null;
    if (prog) api.emulateursInstalles().then((l) => (idEmulateur = l.find((e) => e.programme.toLowerCase() === prog)?.id ?? null)).catch(() => {});
  });
  /** Cheat Engine sur ce PC (fourni par Firehouse, id « cheatengine ») et sa version (`null` : inconnue). */
  let cheatEngine = $state<string | null>(null);
  let versionCe = $state<string | null>(null);
  async function chercherCheatEngine() {
    const l = await api.emulateursInstalles().catch(() => []);
    const ce = l.find((e) => e.id === 'cheatengine');
    cheatEngine = ce?.programme ?? null;
    versionCe = ce?.version ?? null;
  }
  /** La première recherche de Cheat Engine (le focus d'arrivée l'attend). */
  const premiereRecherche = chercherCheatEngine();

  /** Une action en route (lancement de Cheat Engine, pose ou ouverture d'une table) : les boutons gardent le focus
   * (aria-disabled), un second appui ne relance rien, et B ne ferme pas la page (revue 07/12, U1). */
  let occupe = $state(false);

  async function installerCheatEngine(): Promise<boolean> {
    // La même fenêtre que celle du démarrage (Seb, 08/12) : les outils, leur taille, leur dossier, un oui. Si Firehouse
    // ne décrit pas le paquet (taille absente…), l'ancienne installation reste possible — au bureau (dossier demandé).
    const decrit = await Promise.resolve()
      .then(() => api.outilPaquet('cheatengine'))
      .catch(() => null);
    if (decrit) {
      await proposerOutils();
      await chercherCheatEngine();
    } else {
      if (await seulementAuBureau('Choisir où installer Cheat Engine')) return false;
      cheatEngine = (await installerParFirehouse('cheatengine', 'Cheat Engine', true))?.programme ?? null;
    }
    return !!cheatEngine;
  }

  /** « ⬇ Installer Cheat Engine » : un geste à lui. Cheat Engine n'est JAMAIS ouvert ensuite (au canapé, il passerait
   * par-dessus Taodbox et demanderait la souris) : c'est dit, et « 🧰 Lancer » / « 🧰 Brancher » viennent ensuite. */
  async function installerSeul() {
    if (occupe) return;
    occupe = true;
    try {
      if (await installerCheatEngine()) toast('✅ Cheat Engine est installé.');
    } catch (e) {
      toast(`Impossible d’installer Cheat Engine : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      occupe = false;
    }
  }

  async function mettreAJourCheatEngine() {
    if (occupe) return;
    occupe = true;
    try {
      await proposerOutils();
      await chercherCheatEngine();
    } finally {
      occupe = false;
    }
  }

  async function lancerCheatEngine(brancher = false) {
    if (occupe) return;
    occupe = true;
    try {
      if (!cheatEngine && !(await installerCheatEngine())) return;
      if (!cheatEngine) return;
      if (brancher) {
        // Le risque, puis les parties du jeu à l'abri AVANT de brancher (sacrées), comme pour le trainer.
        await brancherCheatEngine(id, jeu?.plateforme === 'Windows', cheatEngine, canape);
        sansSauvegarde = await api.cheatengineSansSauvegardeLu(id).catch(() => false);
        return;
      }
      const issue = await api.cheatengineLancer(cheatEngine, undefined, false, false);
      const m = messageBranchement(issue, canape);
      toast(m.texte, m.type);
    } catch (e) {
      toast(`Impossible de lancer Cheat Engine : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      occupe = false;
    }
  }

  /** 🛟 La réponse « brancher quand même sans sauvegarde » retenue pour ce jeu : elle se défait ici (U4). */
  let sansSauvegarde = $state(false);
  $effect(() => {
    const n = id;
    sansSauvegarde = false;
    api.cheatengineSansSauvegardeLu(n).then((r) => (sansSauvegarde = r)).catch(() => {});
  });
  async function redemander() {
    if (occupe) return;
    occupe = true;
    try {
      if (await redemanderSansSauvegarde(id)) sansSauvegarde = false;
    } finally {
      occupe = false;
    }
  }

  const codes = $derived((t?.codes ?? []).filter((c) => !idEmulateur || c.emulateur === idEmulateur));

  /** Les tables posées par Frogtend pour ce jeu (lues sur le disque) ; `null` : la lecture a échoué (état inconnu : rien
   * ne se pose tant qu'on ne sait pas ce qui est déjà là). */
  let posees = $state<TablePoseeCe[] | null>([]);
  async function relirePosees() {
    posees = await api.cheatengineTablesPosees(id).catch(() => null);
  }
  let premieresPosees: Promise<void> = Promise.resolve();
  $effect(() => {
    void id;
    posees = [];
    premieresPosees = untrack(() => relirePosees());
  });
  /** La table en cours de pose ou d'ouverture (sa clé). */
  let actionTable = $state<string | null>(null);
  /** Les tables posées dont Firehouse ne dit rien (plus servies, ou Firehouse injoignable) : elles s'ouvrent quand même. */
  const autresPosees = $derived(posees ? poseesSansService(posees, t ? t.cheat_engine : null) : []);
  /** Une table s'ouvre-t-elle d'ici ? Au bureau, pendant une partie de CE jeu, Cheat Engine installé. */
  const ouvrable = $derived(!canape && !!cheatEngine && partie.enJeu === id);

  async function rendreFocus(cle: string) {
    await tick();
    const ligne = page_?.querySelector<HTMLElement>(`[data-table-ce="${CSS.escape(cle)}"]`) ?? null;
    selectionner(focusApresAction(ligne, page_));
  }

  async function poserLaTable(ce: TableServieComplete, nouvelle: boolean) {
    if (actionTable || occupe) return;
    actionTable = ce.cle;
    occupe = true;
    try {
      if (await poserTable(id, ce, nouvelle)) await relirePosees();
    } finally {
      actionTable = null;
      occupe = false;
    }
    // Le focus revient sur la ligne de la table (son premier bouton : le geste suivant, à la manette comme au clavier).
    await rendreFocus(ce.cle);
  }

  async function ouvrirLaTable(p: TablePoseeCe, servie: TableServieComplete | null) {
    if (actionTable || occupe || !cheatEngine) return;
    actionTable = p.cle;
    occupe = true;
    try {
      await ouvrirTable(id, jeu?.plateforme === 'Windows', cheatEngine, p, servie, versionCe, canape);
      sansSauvegarde = await api.cheatengineSansSauvegardeLu(id).catch(() => false);
      await chercherCheatEngine();
      await relirePosees();
    } finally {
      actionTable = null;
      occupe = false;
    }
  }

  /** « 3 codes », « 1 code », ou rien quand Firehouse ne connaît pas le nombre (jamais « ? code(s) »). */
  function nombreCodes(n: number | null | undefined, virgule = false): string {
    if (typeof n !== 'number' || n < 0) return '';
    return `${n} code${n > 1 ? 's' : ''}${virgule ? ', ' : ''}`;
  }

  async function poser(c: TrichesJeu['codes'][number]) {
    if (!emulateur) return;
    const oui = await confirmer(`🎯 Ajouter « ${c.titre} » ?`, {
      message: [
        `${nombreCodes(c.nb_codes, true) || ''}${nombreCodes(c.nb_codes) ? 'format' : 'Format'} ${c.format}${c.source ? `, source : ${c.source}` : ''}.`,
        c.confiance !== undefined && c.confiance < 1
          ? `⚠ Trouvé par ${c.correspondance === 'titre' ? 'le titre' : c.correspondance} (${Math.round(c.confiance * 100)} %) : les codes peuvent viser une autre région du jeu.${c.emulateur === 'retroarch' ? '' : ' Le fichier garde le nom de la base : charge-le toi-même dans le menu de l’émulateur.'}`
          : '',
        `Le fichier ira dans le dossier de TON profil pour ${emulateur.nom || 'l’émulateur'} ; un fichier différent déjà là est gardé à côté.`,
        c.emulateur === 'retroarch'
          ? 'Pendant la partie, ouvre le menu de Frogtend (bouton Xbox, ou Affichage + RB tenus) ▸ 🎯 Triches : ta partie est gardée à côté avant la première. Pas avec les succès en mode « hardcore ».'
          : 'Les codes s’activent ensuite dans le menu de l’émulateur.',
      ]
        .filter(Boolean)
        .join('\n'),
      libelleValider: '🎯 Ajouter',
    });
    if (!oui) return;
    try {
      const ou = await api.tricheInstaller(id, c.cle, emulateur.programme, emulateur.ligne);
      toast(`✅ Codes ajoutés : ${ou}`);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** « 🎯 Ajouter » des codes : sous garde (`occupe`), de la question jusqu'à la fin de la pose. */
  async function ajouterCodes(c: TrichesJeu['codes'][number]) {
    if (!emulateur || occupe) return;
    occupe = true;
    try {
      await poser(c);
    } finally {
      occupe = false;
    }
  }

  /** Revue TM2 : un jeu PC sans onglet « Trouver des mods » (Frogtend n'y pose pas de mods) garde ici le lien
   * PCGamingWiki, au bureau ; une copie du jeu PROPOSÉE d'abord. */
  let pageEnRoute = $state(false);
  async function ouvrirPageMods() {
    const u = t?.page_mods;
    if (!u || canape || occupe || pageEnRoute) return;
    pageEnRoute = true;
    try {
      if (!(await proposerCopieAvantMod(id))) return;
      await ouvrirPage(u);
    } finally {
      pageEnRoute = false;
    }
  }

  /** 🌐 Une page web : au bureau seulement. */
  async function voir(u: string | undefined) {
    if (!u || (await seulementAuBureau('Ouvrir la page de cette table'))) return;
    await ouvrirPage(u);
  }

  async function ouvrirPage(u: string | undefined) {
    if (!u || !/^https?:\/\//.test(u)) return;
    try {
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      await openUrl(u);
    } catch (e) {
      toast(`Impossible d’ouvrir la page : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Une table servie de même clé que `p` (ou `null`). */
  function servieDe(p: TablePoseeCe): TableServieComplete | null {
    const s = (t?.cheat_engine ?? []).find((x): x is TableServieComplete => estTableServie(x) && x.cle === p.cle);
    return s ?? null;
  }

  /** Pourquoi une table ne se pose pas sur ce jeu (`null` : elle se pose). */
  function pourquoiPasDePose(brute: TableCeServie): string | null {
    if (brute.cible?.emule) return 'Les tables des jeux d’émulateur viendront plus tard.';
    if (!jeu?.installation) return 'Installe d’abord le jeu pour y poser cette table.';
    if (!tablesCePossibles(id)) return 'Frogtend ne sait pas encore poser de tables dans les jeux de cette boutique.';
    if (posees === null) return 'Frogtend n’a pas pu lire les tables déjà posées pour ce jeu : rien ne se pose pour l’instant.';
    return null;
  }

  // TM1 : l'unique écouteur d'Échap / B est celui de la coquille : il ne quitte pas la page pendant une action.
  const echapTM = getContext<EchapTM | undefined>(CLE_ECHAP_TM);
  $effect(() => {
    if (!echapTM) return;
    return echapTM.brancher({ occupe: () => occupe || !!actionTable || trainer.occupe || pageEnRoute });
  });
</script>

<div class="triches" class:canape bind:this={page_}>
  <header>
    <p class="muted">Fournis par Firehouse, jeu par jeu. Rien n’est installé sans ton accord.</p>
    {#if pc && t?.en_ligne}
      {@const enLigne = ({ true: 'oui', limited: 'en partie', false: 'non' } as Record<string, string>)[t.en_ligne.online ?? ''] ?? 'inconnu'}
      <p class="etiquettes">
        <!-- TM2 : l'anti-triche n'est dit ici que si la coquille n'a pas son bandeau (jamais deux fois), une fois sa
             lecture finie (aucun clignotement), et jamais « inconnu » quand le cœur a répondu « aucun ». -->
        {#if antiTriche === 'libre' || antiTriche === 'aucun'}
          {#if t.en_ligne.anticheat}
            <span class="tag warn" data-anti-triche>🛡 Anti-triche : {t.en_ligne.anticheat} — la triche est à réserver au jeu hors ligne</span>
          {:else if antiTriche === 'libre'}
            <span class="tag" data-anti-triche>🛡 Anti-triche : inconnu</span>
          {/if}
        {/if}
        <span class="tag {enLigne === 'oui' || enLigne === 'en partie' ? 'warn' : ''}">🌐 Jeu en ligne : {enLigne}</span>
        {#if t.en_ligne.source === 'pcgamingwiki'}<span class="muted">(source : PCGamingWiki)</span>{/if}
      </p>
    {/if}
  </header>

  {#if erreur}
    <p class="muted">⚠ {erreur}</p>
  {:else if !t}
    <p class="muted">Chargement…</p>
  {/if}
  <!-- La note de Firehouse ne parle que des tables Cheat Engine : un jeu émulé n'en a pas (essai de Seb, 17/12). -->
  {#if pc && t?.note}<p class="muted">ℹ {t.note}</p>{/if}

  {#if pc}
    {#if trainerMontre}
      <!-- (a) TM2 : le trainer FLiNG du jeu (contrat 1.63 lot 4a), posé ou non, au bureau comme au canapé. -->
      <section class="cx-block" data-section="trainer" aria-labelledby="triches-trainer">
        <h2 id="triches-trainer">🎯 Trainer</h2>
        <BlocTrainer t={trainer} jeu={id} {canape} {nexus} {versTrouver} />
      </section>
    {/if}

    {#if (t && t.cheat_engine.length) || autresPosees.length}
      <section class="cx-block" data-section="tables">
        <h2>Tables Cheat Engine</h2>
        <p class="muted">Une table, c’est une liste de triches toute prête pour ce jeu. Elle se pose avec le jeu, puis s’ouvre dans Cheat Engine pendant une partie.</p>
        {#if canape}
          <p class="muted">Ici, au canapé, tu poses les tables. Pour t’en servir pendant la partie, ce sera par le menu du jeu (bientôt).</p>
        {/if}
        <ul>
          {#each t?.cheat_engine ?? [] as brute, i (i)}
            {@const ce = tableCeAffichee(brute)}
            {#if estTableServie(brute)}
              {@const e = etatTableCe(brute, posees ?? [], versionCe)}
              {@const pasDePose = pourquoiPasDePose(brute)}
              <li class="table-ce" data-table-ce={brute.cle}>
                <div class="infos">
                  <span><strong>{ce.titre}</strong> <span class="muted">{[ce.version ? `jeu ${ce.version}` : '', ce.origine].filter(Boolean).join(' · ')}</span></span>
                  {#if e.refus}
                    <span class="tag warn">⛔ {e.refus}</span>
                  {:else if e.posee && !e.abimee}
                    <span class="tag">✅ Posée avec le jeu</span>
                  {:else if e.nouvelleRevision}
                    <span class="tag">Une version plus récente de la table est prête</span>
                  {/if}
                  {#each e.avertissements as a, j (j)}
                    <span class="tag warn">⚠ {a}</span>
                  {/each}
                  {#if !e.refus && pasDePose}
                    <span class="muted">{pasDePose}</span>
                  {:else if !e.refus && !canape && e.posee && !e.abimee && !cheatEngine}
                    <span class="muted">Installe Cheat Engine pour l’ouvrir.</span>
                  {:else if !e.refus && !canape && e.posee && !e.abimee && partie.enJeu !== id}
                    <span class="muted">Lance le jeu pour l’ouvrir dans Cheat Engine.</span>
                  {/if}
                </div>
                <div class="gestes">
                  {#if !e.refus && !pasDePose}
                    {#if !e.posee || e.abimee}
                      <button class="btn petit" aria-disabled={occupe} onclick={() => poserLaTable(brute, e.nouvelleRevision)}>
                        {actionTable === brute.cle
                          ? 'Pose…'
                          : `${e.abimee ? '⬇ Poser de nouveau' : e.nouvelleRevision ? '⬆ Poser la version plus récente' : '⬇ Poser'} (${taille(brute.taille)})`}
                      </button>
                    {/if}
                    {#if ouvrable && e.posee && !e.abimee}
                      <button class="btn petit primary" aria-disabled={occupe} onclick={() => ouvrirLaTable(e.posee!, brute)}>
                        {actionTable === brute.cle ? 'Ouverture…' : '🧰 Ouvrir dans Cheat Engine'}
                      </button>
                    {:else if ouvrable && e.ancienne}
                      <button class="btn petit" aria-disabled={occupe} onclick={() => ouvrirLaTable(e.ancienne!, brute)}>🧰 Ouvrir la version {e.ancienne.revision}</button>
                    {/if}
                  {/if}
                  {#if e.ceTropAncien && !canape}
                    <button class="btn petit" aria-disabled={occupe} onclick={mettreAJourCheatEngine}>🧰 Mettre à jour Cheat Engine</button>
                  {/if}
                  {#if ce.page && !canape}<button class="btn petit" onclick={() => voir(ce.page ?? undefined)}>🌐 Voir</button>{/if}
                </div>
              </li>
            {:else}
              <li>
                <span><strong>{ce.titre}</strong> <span class="muted">{[ce.version, ce.origine].filter(Boolean).join(' · ')}</span></span>
                {#if ce.page && !canape}<button class="btn petit" onclick={() => voir(ce.page ?? undefined)}>🌐 Voir</button>{/if}
              </li>
            {/if}
          {/each}
          {#each autresPosees as p (p.cle)}
            <li class="table-ce" data-table-ce={p.cle}>
              <div class="infos">
                <span><strong>Table posée</strong> <span class="muted">version {p.revision}</span></span>
                <span class="muted">{t ? 'Firehouse ne la sert plus, mais elle reste avec le jeu.' : 'Firehouse ne répond pas : la table déjà posée reste utilisable.'}</span>
              </div>
              <div class="gestes">
                {#if ouvrable}
                  <button class="btn petit" aria-disabled={occupe} onclick={() => ouvrirLaTable(p, servieDe(p))}>{actionTable === p.cle ? 'Ouverture…' : `🧰 Ouvrir la version ${p.revision}`}</button>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {:else if t}
      <section class="cx-block" data-section="tables">
        <h2>Tables Cheat Engine</h2>
        <p class="muted">Firehouse ne connaît encore aucune table Cheat Engine pour ce jeu.</p>
      </section>
    {/if}


    {#if t || erreur}
      <!-- (d) TM2 : l'outil Cheat Engine, en bas (installer, lancer, brancher, « 🛟 Me redemander »). -->
      <section class="cx-block" data-section="cheatengine">
        <h2>Cheat Engine</h2>
        <p class="muted">Modifier des valeurs en mémoire pendant la partie. Fourni par Firehouse, sans logiciels en plus ; chaque profil garde ses réglages.</p>
        <div class="gestes">
          {#if !cheatEngine}
            <button class="btn petit" aria-disabled={occupe} onclick={installerSeul}>⬇ Installer Cheat Engine</button>
          {:else if !canape}
            <!-- Au canapé : jamais Cheat Engine seul (il demande la souris) ; branché sur le jeu, par le menu en jeu. -->
            <button class="btn petit" aria-disabled={occupe} onclick={() => lancerCheatEngine()}>🧰 Lancer Cheat Engine</button>
          {/if}
          {#if cheatEngine && partie.enJeu === id}
            <button class="btn petit primary" aria-disabled={occupe} onclick={() => lancerCheatEngine(true)}>🧰 Brancher Cheat Engine sur le jeu</button>
          {/if}
          {#if sansSauvegarde}
            <button class="btn petit" data-action="cheatengine-sans-sauvegarde" aria-disabled={occupe} onclick={redemander}>🛟 Me redemander pour les sauvegardes</button>
          {/if}
        </div>
      </section>
    {/if}
    {#if !trainerPossible && t?.page_mods && !canape}
      <!-- Revue TM2 : pas d'onglet « 📚 Trouver des mods » pour ce jeu : le lien PCGamingWiki reste ici, au bureau. -->
      <section class="cx-block" data-section="page-mods">
        <p class="muted">{jeu?.installation ? 'Frogtend ne sait pas encore poser de mods dans les jeux de cette boutique.' : 'Installe d’abord le jeu pour y ajouter des mods.'}</p>
        <p><button class="btn petit" aria-disabled={occupe || pageEnRoute} onclick={ouvrirPageMods}>🌐 Plus de mods et correctifs (PCGamingWiki)</button></p>
      </section>
    {/if}
  {:else if t}
    <!-- (c) Un jeu émulé : les codes de triche seuls (TM2 : jamais Cheat Engine). -->
    <section class="cx-block" data-section="codes">
      <h2>Codes de triche{emulateur ? ` (${emulateur.nom || 'émulateur'})` : ''}</h2>
      {#if !t.codes.length}
        <p class="muted">Firehouse ne connaît encore aucun code de triche pour ce jeu.</p>
      {:else if !emulateur}
        <p class="muted">Aucun émulateur n’est choisi pour ce jeu sur ce PC : choisis-le dans ⚙ Gérer le jeu ▸ 🕹 Émulateur, puis reviens ici.</p>
      {:else if !codes.length}
        <p class="muted">Aucun code pour cet émulateur.</p>
      {:else}
        <ul>
          {#each codes as c (c.cle)}
            <li>
              <span><strong>{c.titre}</strong> <span class="muted">{[nombreCodes(c.nb_codes), c.source].filter(Boolean).join(' · ')}</span></span>
              <button class="btn petit" aria-disabled={occupe} onclick={() => ajouterCodes(c)}>🎯 Ajouter</button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
  {#if canape}<footer class="aide muted">{barre ? '🎮 LB / RB pour la barre du haut · Croix pour choisir · A pour valider · B pour revenir' : '🎮 Croix pour choisir · A pour valider · B pour revenir'}</footer>{/if}
</div>

<style>
  /* TM1 : la coquille porte les marges (celle de la télé au canapé), la hauteur et le défilement. */
  .triches {
    display: grid;
    gap: calc(14 * var(--u));
    width: 100%;
    box-sizing: border-box;
    align-content: start;
  }
  h2 {
    margin: 0;
  }
  header p {
    margin: calc(4 * var(--u)) 0 0;
  }
  ul {
    list-style: none;
    margin: calc(8 * var(--u)) 0 0;
    padding: 0;
    display: grid;
    gap: calc(8 * var(--u));
  }
  li {
    display: flex;
    gap: calc(10 * var(--u));
    align-items: center;
    justify-content: space-between;
  }
  .table-ce {
    flex-wrap: wrap;
  }
  .table-ce .infos {
    display: grid;
    gap: calc(4 * var(--u));
    flex: 1 1 calc(300 * var(--u));
    justify-items: start;
  }
  .etiquettes {
    display: flex;
    flex-wrap: wrap;
    gap: calc(6 * var(--u));
    align-items: center;
  }
  .gestes {
    display: flex;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
    align-items: center;
  }
</style>
