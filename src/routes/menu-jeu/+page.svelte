<script lang="ts">
  // Le menu universel en jeu (lot 4 ter, lot OSD) : ouvert par-dessus le jeu par la touche du menu (Pause/Attn par
  // défaut) ou la manette. LE MÊME pour tous les émulateurs (Seb, 04/10) ; à la manette (croix, A, B), au clavier
  // (flèches, Entrée, Échap) et à la souris. Pensé pour tous, enfants compris : de gros boutons, peu de mots.
  import { onMount, tick } from 'svelte';
  import { isTauri } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { assezGrandPourUnFond } from '$lib/taodbox/fond';
  import { adresseFondDuJeu, adressePageAnnexe, api, type Annexe, type DocumentJeu, type EtatMenuJeu } from '$lib/api';
  import LecteurLivret from '$lib/ludotheque/LecteurLivret.svelte';
  import LecteurMedia from '$lib/ludotheque/LecteurMedia.svelte';
  import VisionneuseCaptures from '$lib/captures/VisionneuseCaptures.svelte';
  import type { Capture } from '$lib/captures/captures';
  import { documentsDuMenu, documentsMontres, libelleDocument, ouvrirAnnexeFichier, ouvrirDocument, texteChargement, type AnnexeOuverte, type DocumentOuvert } from '$lib/ludotheque/documents';
  import { arreterDocument, suiviDocument } from '$lib/ludotheque/documentsProgres.svelte';
  import { annulerDessus, choisir, confirmer, toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { brancherCheatEngine as brancherSurLeJeu, brancherEnCours } from '$lib/mods/cheatengine';
  import { lignesTouches, SANS_TOUCHES } from '$lib/mods/trainer';
  import ListeSucces from '$lib/succes/ListeSucces.svelte';
  import SchemaManette from '$lib/manette/SchemaManette.svelte';
  import { EFFETS_IMAGE, libelleEffet } from '$lib/ludotheque/effetsImage';
  /** Le nom des émulateurs dont un réglage d'image de la personne passe avant ceux de Frogtend. */
  const NOMS_EMULATEURS: Record<string, string> = { retroarch: 'RetroArch', ryubing: 'Ryubing', bigpemu: 'BigPEmu' };
  import { emit } from '@tauri-apps/api/event';
  import type { InfosBoutons } from '$lib/manette/boutons';
  import type { ListeSucces as ListeSuccesDuJeu } from '$lib/succes/liste';
  import { appliquerManette, arreterManette, defiler, demarrerManette, fenetreOuverte, prendreLaMain, selectionner } from '$lib/taodbox/manette.svelte';
  import { auCanape, poserModeCanape } from '$lib/taodbox/canape';
  import type { Commande } from '$lib/taodbox/navigation';
  import { defilementRecu } from '$lib/taodbox/defilementRecu';

  let menu = $state<EtatMenuJeu | null>(null);
  /** Le fond du menu : un visuel du jeu (Seb, 04/10 : « seul le fond peut être différent en fonction des jeux ») ;
   * sans visuel (jeu importé, hors ligne sans copie), celui du skin. */
  let fondJeu = $state<string | null>(null);
  /** Le visuel n'apparaît (en fondu, avec son voile) qu'une fois chargé : jamais celui du jeu précédent, ni un voile
   * noir sur le skin le temps d'apprendre qu'il n'y en a pas. */
  let fondCharge = $state(false);
  let documents = $state<Annexe[] | null>(null);
  // Les succès du jeu (lot C5), lus à la demande.
  let succes = $state<ListeSuccesDuJeu | null>(null);
  let chargementSucces = $state(false);
  // L'écran des options propres à l'émulateur (lot OSD, i : images par seconde, avance rapide…).
  let options = $state(false);
  // L'écran des triches du jeu (lot 3, RetroArch).
  let triches = $state(false);
  // M5a : la page « 🎯 Trainer » (ses touches), seulement quand un trainer tourne pour cette partie.
  let trainer = $state(false);
  // L'écran des effets d'image (lot 2, RetroArch).
  let effets = $state(false);

  /** Poser un effet : le menu se ferme et le jeu repart avec (pour comparer, on rouvre le menu). BigPEmu (pas en
   * direct) : le choix est gardé pour ce jeu et vaut dès la prochaine partie ; le menu reste ouvert. */
  async function poserEffet(id: string) {
    try {
      await api.menuJeuEffet(id);
      if (menu?.effets && !menu.effets.en_direct) {
        menu = { ...menu, effets: { ...menu.effets, actuel: id === 'aucun' ? null : id } };
        await emit('menu-effet-garder', { jeu: menu.jeu, plateforme: menu.plateforme, effet: id, pour: 'jeu' });
        toast(`🖼 C’est noté : « ${libelleEffet(id)} » pour ce jeu, dès ta prochaine partie (ou 🔄 Relancer, en haut du menu).`, 'ok');
        await relireRelance();
      }
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Garder l'effet en cours : réglé par la fenêtre principale (elle tient les réglages du profil). */
  async function garderEffet(pour: 'jeu' | 'console') {
    if (!menu) return;
    await emit('menu-effet-garder', { jeu: menu.jeu, plateforme: menu.plateforme, effet: menu.effets?.actuel ?? 'aucun', pour });
    toast(`🖼 « ${libelleEffet(menu.effets?.actuel ?? undefined)} » gardé ${pour === 'jeu' ? 'pour ce jeu' : 'pour toute la console'}${menu.effets?.en_direct === false ? ', dès ta prochaine partie' : ''}.`);
  }

  // L'écran des boutons de la manette (lot 4d), lu à la demande.
  let boutons = $state<InfosBoutons | null>(null);
  // Les captures de ce jeu prises par CE profil (✅ Seb 06/11), dans la visionneuse (fenêtre agrandie).
  let captures = $state<Capture[] | null>(null);
  const trichesActives = $derived(menu?.triches?.filter((t) => t.active).length ?? 0);
  // L'avance rapide demandée depuis ce menu, pour CE jeu (une bascule : Frogtend ne connaît pas l'état réel de
  // l'émulateur ; il rappelle seulement ce qui a été demandé ici, pour qu'elle ne soit pas oubliée).
  let rapidePour = $state<number | null>(null);
  const rapide = $derived(!!menu && rapidePour === menu.jeu);
  // `fixe` : un texte tiré d'une annexe-fichier (un vieux lisez-moi, souvent dessiné en caractères) : police à chasse fixe.
  // `i` : l'annexe d'où vient le texte (la sélection y revient au retour).
  let lecture = $state<{ titre: string; texte: string; fixe?: boolean; i?: number } | null>(null);
  // Le PDF d'une annexe-fichier (manuel…), lu dans le lecteur du livret (✅ Seb 12/12 : jamais un programme de Windows).
  let annexePdf = $state<Extract<AnnexeOuverte, { sorte: 'pdf' }> | null>(null);
  // Les documents du jeu (contrat 1.7 : livret, musique, vidéo), lus dans les lecteurs maison (pilotables à la manette).
  let docs = $state<DocumentJeu[]>([]);
  let ouvert = $state<DocumentOuvert | null>(null);
  let ouverture = $state<number | null>(null);
  let liste = $state<HTMLElement | null>(null);
  /** Cheat Engine sur ce PC (fourni par Firehouse) : le menu propose de le brancher sur le jeu. */
  let cheatEngine = $state<string | null>(null);

  /** « Le jeu est figé » reçu du cœur pendant ce chargement : appliqué même si l'état lu est arrivé après. */
  let pauseRecue = false;

  // Le menu est-il montré ? (Un document qui arrive après sa fermeture ne s'ouvre pas dans une fenêtre cachée.)
  let visible = true;

  async function charger() {
    visible = true;
    menu = await api.menuJeuEtat().catch(() => null);
    if (menu && pauseRecue) menu.en_pause = true;
    if (menu?.message) toast(menu.message, 'erreur');
    void relireEmplacements();
    // Le fond du jeu : sa fiche (un import relié montre celle de Firehouse).
    const fiche = menu ? (menu.fiche ?? (menu.jeu > 0 ? menu.jeu : null)) : null;
    const adresse = fiche ? adresseFondDuJeu(fiche) : null;
    if (adresse !== fondJeu) fondCharge = false;
    fondJeu = adresse;
    // À la toute première ouverture, l'événement du cœur peut arriver avant la page : l'état dit aussi le mode.
    if (menu) modeTaodbox(menu.taodbox);
    cheatEngine = (await api.emulateursInstalles().catch(() => [])).find((e) => e.id === 'cheatengine')?.programme ?? null;
    documents = null;
    succes = null;
    lecture = null;
    ouvert = null;
    annexePdf = null;
    options = false;
    triches = false;
    trainer = false;
    boutons = null;
    effets = false;
    captures = null;
    await tick();
    selectionner(liste?.querySelector<HTMLButtonElement>('button'));
  }

  /** En Taodbox, le menu est à l'échelle de la télé (tailles d'après la hauteur de l'écran, comme la grille). */
  function modeTaodbox(actif: boolean) {
    poserModeCanape(actif);
  }

  /** Les flèches du clavier ; la MANETTE vient du cœur (événement `menu-manette`) : la Gamepad API ne répond pas dans
   * une fenêtre qui vient d'apparaître par-dessus un jeu (essai de Seb, 0.45.0). */
  function relancerManette() {
    arreterManette();
    demarrerManette({ manette: false, boucle: true });
  }

  /** Le stick droit, lu par le cœur (événement `menu-defiler`) : la page défile dans sa propre boucle tant qu'il est
   * poussé et que le menu est montré (✅ Seb 12/12). Pas de remise à zéro à l'ouverture (`menu-jeu`) : le cœur marque le
   * menu ouvert AVANT d'émettre `menu-jeu`, un premier `menu-defiler` pourrait arriver avant et serait effacé ; la
   * fermeture (`menu-jeu-cache`) remet déjà à zéro, et le cœur ignore un stick tenu à l'ouverture. */
  const defilement = defilementRecu(defiler, () => visible);
  const vitesseRecue = (v: number) => defilement.recevoir(v);

  onMount(() => {
    charger();
    demarrerManette({ manette: false, boucle: true });
    if (!isTauri()) return arreterManette;
    const arrets = [
      listen<{ taodbox?: boolean } | null>('menu-jeu', (e) => {
        pauseRecue = false;
        fondJeu = null;
        fondCharge = false;
        modeTaodbox(!!e.payload?.taodbox);
        relancerManette();
        charger();
      }),
      // La manette lue par le cœur pendant la partie (étape 3 de l'OSD) : les mêmes commandes.
      // Le bouton Xbox, menu ouvert : retour au jeu, jamais quand une question attend sa réponse.
      listen<Commande | 'reprendre'>('menu-manette', (e) => {
        if (e.payload !== 'reprendre') appliquerManette(e.payload);
        // Pas pendant un branchement de Cheat Engine (« 🛟 Tes parties d'abord… ») : le menu garde la main.
        else if (!fenetreOuverte() && !brancherEnCours()) reprendre();
      }),
      // Le stick droit (le cœur n'envoie que menu ouvert, et seulement quand la vitesse change ; 0 au relâchement).
      listen<number>('menu-defiler', (e) => vitesseRecue(e.payload)),
      // Un jeu PC figé par le cœur (option du jeu) : il est vraiment en pause.
      listen<boolean>('menu-jeu-pause', (e) => {
        pauseRecue = e.payload;
        if (menu) menu.en_pause = e.payload;
      }),
      // Le menu est caché par le cœur (le jeu s'est fermé, Alt+F4…) : rien ne doit continuer de jouer derrière.
      listen('menu-jeu-cache', () => {
        // Une question restée ouverte ne doit jamais revenir dans le menu du jeu SUIVANT.
        annulerDessus();
        vitesseRecue(0);
        visible = false;
        ouvert = null;
        annexePdf = null;
        documents = null;
        succes = null;
        lecture = null;
        options = false;
        triches = false;
        trainer = false;
        boutons = null;
        effets = false;
        captures = null;
      }),
    ];
    return () => {
      vitesseRecue(0);
      arreterManette();
      arrets.forEach((a) => a.then((f) => f()));
    };
  });

  async function reprendre() {
    await api.menuJeuReprendre().catch((e) => toast(`Impossible de reprendre : ${motifDuRefus(e)}`, 'erreur'));
  }

  /** Les sauvegardes rapides du jeu (emplacement → date, `null` : vide), quand Frogtend choisit l'emplacement. */
  let emplacements = $state<[number, number | null][]>([]);
  /** La liste a-t-elle été relue pour CETTE ouverture ? (Sinon : « … », jamais les dates d'une autre partie.) */
  let emplacementsLus = $state(false);
  const dateEmplacement = (n: number | null | undefined) => (n === null || n === undefined ? null : emplacements.find(([e]) => e === n)?.[1] ?? null);
  const quand = (s: number) => new Date(s * 1000).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' });
  /** Les emplacements sont numérotés de 1 à 10 pour la personne (0 à 9 dans le cœur). */
  const numero = (n: number) => n + 1;

  async function relireEmplacements() {
    emplacementsLus = false;
    emplacements = [];
    if (menu?.emplacement === null || menu?.emplacement === undefined) return;
    emplacements = await api.menuJeuEmplacements().catch(() => []);
    emplacementsLus = true;
  }

  async function changerEmplacement(sens: number) {
    const n = await api.menuJeuEmplacement(sens).catch(() => null);
    if (menu && n !== null) menu.emplacement = n;
  }

  // La ligne de l'emplacement, choisie : la croix gauche / droite (ou les flèches) change l'emplacement ; A passe au
  // suivant (en boucle de 1 à 10). Une seule ligne sélectionnable : la croix haut / bas l'atteint comme les autres.
  let rendreEmplacement: (() => void) | null = null;
  function prendreEmplacement() {
    rendreEmplacement?.();
    rendreEmplacement = prendreLaMain((c) => {
      if (c === 'gauche' || c === 'droite') {
        void changerEmplacement(c === 'droite' ? 1 : -1);
        return true;
      }
      return false;
    });
  }
  function lacherEmplacement() {
    rendreEmplacement?.();
    rendreEmplacement = null;
  }

  /** Sauver : l'emplacement choisi, et la question s'il contient déjà une partie (l'ancienne est gardée à côté). */
  async function sauver() {
    const n = menu?.emplacement;
    const d = dateEmplacement(n);
    if (n !== null && n !== undefined && d !== null) {
      const oui = await confirmer(`💾 Remplacer la sauvegarde de l’emplacement ${numero(n)} (du ${quand(d)}) ?`, {
        message: 'L’ancienne est gardée à côté, au cas où.',
        libelleValider: '💾 Remplacer',
      });
      if (!oui) return;
    }
    await action('sauver');
  }

  /** Après un réglage qui ne vaut qu'au prochain lancement : la ligne « Relancer » suit ce qui attend (décocher ce
   * qu'on vient de cocher la fait disparaître). */
  async function relireRelance() {
    const e = await api.menuJeuEtat().catch(() => null);
    if (e && menu && e.jeu === menu.jeu) menu = { ...menu, a_relancer: e.a_relancer };
  }

  /** Relancer le jeu (✅ Seb 15/11) : pour voir tout de suite un changement, ou pour recommencer un jeu dont
   * l'émulateur n'a pas de Recommencer. La sauvegarde rapide d'abord, seulement là où elle est vérifiée. */
  let relanceEnCours = $state(false);

  async function relancer(pourRecommencer = false) {
    if (!menu || relanceEnCours) return;
    const n = menu.emplacement;
    const d = dateEmplacement(n);
    const titre = pourRecommencer ? `🔄 Recommencer « ${menu.titre} » ?` : `🔄 Relancer « ${menu.titre} » ?`;
    // Recommencer : toujours du début. Relancer avec une sauvegarde : rechargée seule dès que le jeu est prêt
    // (✅ Seb 15/11), sauf jeu Jaguar avec triches (sa fenêtre de triches attend la personne).
    const rechargeSeule = !pourRecommencer && !(menu.emulateur === 'bigpemu' && trichesActives > 0);
    const debut = pourRecommencer
      ? 'Le jeu se ferme et repart depuis le début (ça peut prendre une minute).'
      : `Le jeu se ferme et repart avec tes changements (${menu.a_relancer.join(', ')}). Ça peut prendre une minute. Annuler : ils vaudront à ta prochaine partie.`;
    let v: boolean | null;
    if (menu.sauver_avant && a('sauver')) {
      const ou = n !== null && n !== undefined ? `l’emplacement ${numero(n)}` : 'ta sauvegarde rapide';
      // « Sauver puis relancer » en premier : un A réflexe sauve d'abord.
      v = await choisir<boolean>(
        titre,
        [
          {
            valeur: true,
            libelle: '💾 Sauver puis relancer',
            detail: `dans ${ou}${d !== null ? ` (remplace celle du ${quand(d)}, gardée à côté)` : ''} ; ${rechargeSeule ? 'Frogtend demande à la recharger dès que le jeu est prêt (sinon : menu ▸ 📂 Charger)' : 'pour y revenir ensuite : menu ▸ 📂 Charger'}`,
          },
          { valeur: false, libelle: '🔄 Relancer sans sauver', detail: 'le jeu repart du début ; ce que tu n’as pas sauvegardé sera perdu' },
        ],
        debut,
      );
    } else {
      // Une seule voie, qui perd ce qui n'est pas sauvegardé : une vraie confirmation (Annuler choisi d'abord, comme Quitter).
      v = (await confirmer(titre, {
        message: `${debut}\n\nPense à sauvegarder ta partie dans le jeu avant : ce qui n’est pas sauvegardé sera perdu.`,
        libelleValider: '🔄 Relancer sans sauver',
        danger: true,
      }))
        ? false
        : null;
    }
    if (v === null) return;
    relanceEnCours = true;
    try {
      const k = await api.menuJeuRelancer(menu.jeu, v, v && rechargeSeule);
      if (k === 0) toast('La fenêtre du jeu est introuvable : ferme-le toi-même.', 'alerte');
    } catch (e) {
      toast(`Impossible de relancer : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      relanceEnCours = false;
    }
  }

  async function action(nom: string, question?: string) {
    if (question && !(await confirmer(question, { libelleValider: 'Oui' }))) return;
    try {
      await api.menuJeuAction(nom);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Le compteur d'images par seconde (✅ Seb 08/11 : le choix vaut pour tous les jeux de la personne). En direct : le
   * menu se ferme et le jeu bascule. Sinon (RPCS3) : rien n'est envoyé, le choix vaut à la prochaine partie, dit ici. */
  async function basculerFps() {
    const f = menu?.fps;
    if (!menu || !f) return;
    if (f.en_direct) return action('fps');
    const afficher = !f.affiche;
    try {
      await api.menuJeuFps(afficher);
      menu = { ...menu, fps: { ...f, affiche: afficher } };
      toast(`📊 C’est noté : compteur ${afficher ? 'affiché' : 'caché'} dès ta prochaine partie (ou 🔄 Relancer, en haut du menu).`, 'ok');
      await relireRelance();
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Activer ou couper une triche : le menu se ferme et le jeu la reçoit (RetroArch la confirme en haut de l'écran).
   * La première activation de la partie : une mise en garde (la partie est d'abord mise à l'abri par le cœur, qui dit
   * si c'est déjà fait pour cette partie). */
  // Une bascule de triche en cours (BigPEmu : des appuis répétés ne font qu'un choix à la fois).
  let basculeEnCours = false;
  async function basculerTriche(i: number) {
    const t = menu?.triches?.[i];
    if (!menu || !t || basculeEnCours) return;
    // BigPEmu : le choix vaut au prochain lancement (il ne lit ses triches qu'au démarrage) ; le menu reste ouvert.
    if (!menu.triches_en_direct) {
      if (!t.active && !menu.triches?.some((x) => x.active)) {
        const oui = await confirmer(`🎯 Cocher « ${t.titre} » ?`, {
          message:
            'Une triche peut abîmer une partie ou bloquer un jeu. Au prochain lancement, avant de jouer, Frogtend garde une copie de ta partie de ce jeu, à côté.\n\nLa triche vaut dès ta prochaine partie. Au démarrage, une petite fenêtre en anglais montre tes triches déjà cochées : attends quelques secondes qu’elle réponde, puis A, puis B pour lancer le jeu.',
          libelleValider: '🎯 Cocher',
        });
        if (!oui) return;
      }
      basculeEnCours = true;
      try {
        await api.menuJeuTriche(i);
        if (!menu) return;
        const l = menu.triches?.map((x, k) => (k === i ? { ...x, active: !x.active } : x)) ?? null;
        menu = { ...menu, triches: l };
        toast(`🎯 C’est noté : « ${t.titre} » ${t.active ? 'coupée' : 'cochée'} dès ta prochaine partie (ou 🔄 Relancer, en haut du menu).`, 'ok');
        await relireRelance();
      } catch (e) {
        toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
      } finally {
        basculeEnCours = false;
      }
      return;
    }
    if (!t.active && !menu.abri_triches) {
      const oui = await confirmer(`🎯 Activer « ${t.titre} » ?`, {
        message:
          'Une triche peut abîmer une partie ou bloquer un jeu. Avant la première, Frogtend garde une copie de ta partie et de tes sauvegardes rapides de ce jeu, à côté.\n\nLe menu se ferme et le jeu reçoit la triche : RetroArch le confirme en haut de l’écran.',
        libelleValider: '🎯 Activer',
      });
      if (!oui) return;
    }
    try {
      await api.menuJeuTriche(i);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  async function voirCaptures() {
    if (!menu) return;
    const l = await api.capturesListe(menu.jeu).catch(() => []);
    if (!l.length) {
      toast('📷 Aucune capture de ce jeu pour l’instant : Options du jeu ▸ Photo de l’écran (ou la touche de l’émulateur).', 'neutre');
      return;
    }
    await api.menuJeuAgrandir(true).catch(() => {});
    captures = l;
  }

  /** Le fond a peut-être changé (une capture choisie, ou supprimée) : l'image du fond est redemandée. */
  async function rafraichirFond() {
    const a = fondJeu;
    if (!a) return;
    fondJeu = null;
    fondCharge = false;
    await tick();
    fondJeu = a;
  }

  function fermerCaptures() {
    captures = null;
    void api.menuJeuAgrandir(false).catch(() => {});
    premierBouton('[data-ecran="captures"]');
  }

  function fermerBoutons() {
    boutons = null;
    void api.menuJeuAgrandir(false).catch(() => {});
  }

  async function voirBoutons() {
    try {
      const i = await api.boutonsDuJeu(null);
      if (!i) {
        toast('Les boutons de ce jeu sont inconnus.', 'neutre');
        return;
      }
      // La fenêtre s'agrandit d'abord (le dessin se lit), puis l'écran s'affiche.
      await api.menuJeuAgrandir(true).catch(() => {});
      boutons = i;
      await premierBouton();
    } catch (e) {
      toast(`Impossible de lire les boutons : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Un branchement de Cheat Engine en route : le bouton est grisé, B et le bouton Xbox ne referment pas le menu. */
  let branchement = $state(false);

  async function brancherCheatEngine() {
    if (!cheatEngine || !menu || branchement) return;
    // Le risque, puis les parties du jeu à l'abri AVANT de brancher (fenêtres maison, à la manette), comme le trainer.
    branchement = true;
    try {
      await brancherSurLeJeu(menu.jeu, menu.plateforme === 'Windows', cheatEngine, auCanape());
    } finally {
      branchement = false;
    }
  }

  async function quitter() {
    if (!(await confirmer(`⏹ Quitter « ${menu?.titre} » ?`, { message: 'Pense à sauvegarder ta partie dans le jeu si besoin.', libelleValider: 'Quitter', danger: true })))
      return;
    try {
      const n = await api.menuJeuQuitter();
      if (n === 0) toast('La fenêtre du jeu est introuvable : ferme-le toi-même.', 'alerte');
    } catch (e) {
      toast(`Impossible de quitter : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Les succès du jeu en détail (lot C5) : lus à la demande (rien pendant la partie sans qu'on le demande). */
  async function voirSucces() {
    if (!menu || chargementSucces) return;
    chargementSucces = true;
    try {
      const l = await api.succesJeu(menu.jeu);
      if (!l) {
        toast('Aucun succès connu pour ce jeu sur ce PC.', 'neutre');
        return;
      }
      succes = l;
      await tick();
      selectionner(liste?.querySelector<HTMLButtonElement>('button'));
    } catch (e) {
      toast(`Impossible de lire les succès : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      chargementSucces = false;
    }
  }

  async function voirDocuments() {
    if (!menu) return;
    try {
      const r = await api.fiche(menu.jeu);
      docs = documentsMontres(await api.documents(menu.jeu).catch(() => []));
      documents = r.fiche.annexes ?? [];
      await tick();
      selectionner(liste?.querySelector<HTMLButtonElement>('button'));
    } catch (e) {
      toast(`Impossible de lire les documents : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** « Arrêter » cliqué pendant le téléchargement : l'arrêt voulu n'est pas une erreur. */
  let arretDemande = false;
  function arreterDoc(jeu: number, doc: number) {
    arretDemande = true;
    arreterDocument(jeu, doc);
  }

  async function ouvrirDoc(d: DocumentJeu) {
    if (!menu || ouverture !== null) return;
    const jeu = menu.jeu;
    ouverture = d.id;
    arretDemande = false;
    // Le bouton du document est désactivé pendant le téléchargement : la sélection va sur « Arrêter » (manette).
    if (!d.garde) {
      await tick();
      const arret = liste?.querySelector<HTMLButtonElement>('[data-arret]');
      if (arret) selectionner(arret);
    }
    let lecteur = false;
    try {
      const o = await ouvrirDocument(jeu, d);
      // Revenu au menu (ou une autre partie) pendant le téléchargement : on n'ouvre rien par-dessus.
      if (!visible || !documents || menu?.jeu !== jeu) return;
      ouvert = o;
      lecteur = true;
      docs = docs.map((x) => (x.id === d.id ? { ...x, garde: true } : x));
    } catch (e) {
      if (arretDemande) toast('⏹ Téléchargement arrêté : il reprendra où il en était.', 'neutre');
      else toast(`Impossible d’ouvrir ce document : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      ouverture = null;
      // Rien d'ouvert (arrêt, erreur) : la sélection revient sur le bouton du document.
      if (!lecteur && visible && documents) {
        await tick();
        selectionner(liste?.querySelector<HTMLButtonElement>(`[data-doc="${d.id}"]`) ?? liste?.querySelector<HTMLButtonElement>('button'));
      }
    }
  }

  /** Le lecteur se ferme : la sélection revient sur le bouton du document. */
  async function fermerDocument() {
    const doc = ouvert?.doc;
    ouvert = null;
    await tick();
    selectionner(liste?.querySelector<HTMLButtonElement>(`[data-doc="${doc}"]`) ?? liste?.querySelector<HTMLButtonElement>('button'));
  }

  const docsMenu = $derived(documentsDuMenu(docs, !!menu?.en_pause));

  // Un PDF (livret ou annexe) ou un lisez-moi dessiné, lu au bureau : la fenêtre du menu prend 90 % de la hauteur de
  // l'écran, puis reprend sa taille à la fermeture (en Taodbox, le cœur ne change rien).
  const lectureLarge = $derived(!!(ouvert?.livret || annexePdf || lecture?.fixe));
  let lectureMontree = false;
  $effect(() => {
    const l = lectureLarge;
    if (l === lectureMontree) return;
    lectureMontree = l;
    if (isTauri()) api.menuJeuLecture(l).catch(() => {});
  });

  // Le jeu repart (plus en pause) pendant une musique ou une vidéo : elle s'arrête (décision de Seb, 16/10).
  $effect(() => {
    if (ouvert && !ouvert.livret && !menu?.en_pause) ouvert = null;
  });

  async function ouvrir(a: Annexe) {
    if (!menu) return;
    try {
      if (a.texte) {
        const r = await api.annexeTexte(menu.jeu, a.i, a.cle);
        lecture = { titre: r.titre ?? a.titre, texte: r.texte ?? '', i: a.i };
        await premierBouton();
      } else {
        // Lu DANS Frogtend (PDF, texte, archive de ceux-ci), jamais par un programme ouvert par-dessus le jeu.
        const jeu = menu.jeu;
        const o = await ouvrirAnnexeFichier(jeu, a, () => visible && !!documents && menu?.jeu === jeu);
        // Revenu au jeu (ou une autre partie) pendant la préparation : rien ne s'ouvre par-dessus.
        if (!o || !visible || !documents || menu?.jeu !== jeu) {
          if (visible && documents) await premierBouton(`[data-annexe="${a.i}"]`);
          return;
        }
        if (o.sorte === 'texte') {
          lecture = { titre: o.titre, texte: o.texte, fixe: true, i: a.i };
          await premierBouton();
        } else {
          annexePdf = o;
        }
      }
    } catch (e) {
      toast(`Impossible d’ouvrir « ${a.titre} » : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Un texte d'annexe se ferme (← Retour, Échap, B) : la sélection revient sur le bouton de l'annexe. */
  function fermerLecture() {
    const i = lecture?.i;
    revenir(() => (lecture = null), i !== undefined ? `[data-annexe="${i}"]` : undefined);
  }

  /** Le PDF d'une annexe se ferme : la sélection revient sur le bouton de l'annexe. */
  async function fermerAnnexePdf() {
    const i = annexePdf?.i;
    annexePdf = null;
    await premierBouton(`[data-annexe="${i}"]`);
  }

  /** Échap (ou B) : revenir en arrière, ou reprendre le jeu. Les flèches sont gérées par le module de la manette
   * (une seule navigation, la même qu'en Taodbox). */
  function touche(e: KeyboardEvent) {
    if (fenetreOuverte()) return; // une fenêtre de confirmation a la main (Échap/B la ferme, sans reprendre le jeu)
    if (e.key !== 'Escape') return;
    // Un branchement de Cheat Engine en route (« 🛟 Tes parties d'abord… ») : B ne referme rien (revue 07/12, U1).
    if (branchement || brancherEnCours()) {
      e.preventDefault();
      return;
    }
    e.preventDefault();
    if (lecture) fermerLecture();
    else if (succes) revenir(() => (succes = null), '[data-ecran="succes"]');
    else if (documents) revenir(() => (documents = null), '[data-ecran="documents"]');
    else if (options) revenir(() => (options = false), '[data-ecran="options"]');
    else if (triches) revenir(() => (triches = false), '[data-ecran="triches"]');
    else if (trainer) revenir(() => (trainer = false), '[data-ecran="trainer"]');
    else if (boutons) revenir(fermerBoutons, '[data-ecran="boutons"]');
    else if (effets) revenir(() => (effets = false), '[data-ecran="effets"]');
    else reprendre();
  }

  /** Le premier bouton de la liste affichée (ou celui que désigne `cible`) devient la sélection. */
  async function premierBouton(cible?: string) {
    await tick();
    selectionner((cible ? liste?.querySelector<HTMLButtonElement>(cible) : null) ?? liste?.querySelector<HTMLButtonElement>('button'));
  }

  /** Revenir à l'écran précédent, avec une sélection (sinon plus rien n'est choisi et le 1er A ne fait rien) : le
   * bouton d'où l'on venait s'il est donné (sinon « Reprendre », et un A réflexe relancerait le jeu). */
  function revenir(retour: () => void, cible?: string) {
    retour();
    premierBouton(cible);
  }

  /** La souris : un VRAI mouvement déplace la sélection (pas le contenu qui bouge sous un curseur immobile). */
  function survol(e: PointerEvent) {
    if (!e.movementX && !e.movementY) return;
    const b = (e.target as HTMLElement).closest<HTMLElement>('.liste .btn');
    if (b && b !== document.activeElement) selectionner(b);
  }

  const a = (nom: string) => menu?.actions.includes(nom);
</script>

<svelte:window onkeydown={touche} />

{#if fondJeu}
  <!-- Le visuel du jeu derrière le menu, sous le voile de lisibilité de la charte ; absent, l'image s'efface et le
       fond du skin reste. Le menu, lui, garde toujours la même forme. -->
  <img
    class="fond-jeu"
    class:visible={fondCharge}
    src={fondJeu}
    alt=""
    onload={(e) => {
      const i = e.currentTarget as HTMLImageElement;
      // Trop petite (une capture : énorme zoom flou) : le fond du thème.
      if (assezGrandPourUnFond(i.naturalWidth, i.naturalHeight)) fondCharge = true;
      else fondJeu = null;
    }}
    onerror={() => ((fondJeu = null), (fondCharge = false))}
  />
  {#if fondCharge}<div class="voile-jeu" aria-hidden="true"></div>{/if}
{/if}
<!-- Le survol ne fait que déplacer la sélection : le clavier et la manette ont déjà leur propre navigation. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_mouse_events_have_key_events -->
<div class="menu cx-card" class:large={!!boutons} onpointermove={survol}>
  {#if !menu}
    <p class="muted">Aucune partie en cours.</p>
  {:else if lecture}
    <header>
      <h1>📖 {lecture.titre}</h1>
    </header>
    <div class="lecture" class:fixe={lecture.fixe}>{lecture.texte}</div>
    <div class="liste" bind:this={liste}>
      <button class="btn" onclick={fermerLecture}>← Retour</button>
    </div>
  {:else if options}
    <header>
      <h1>⚙ Options du jeu</h1>
      <p class="muted">
        Chaque option se fait dans le jeu : le menu se ferme et le jeu reprend.{menu.fps && !menu.fps.en_direct
          ? ' Le compteur de fluidité, lui, change à ta prochaine partie : cet émulateur ne sait pas le faire en jouant.'
          : ''}
      </p>
    </header>
    <div class="liste" bind:this={liste}>
      {#if menu.fps}
        <!-- En direct : sans état (la personne a pu le basculer dans l'émulateur lui-même). Sinon : un CHOIX pour la
             prochaine partie, exact, dit à côté (le jeu en cours ne change pas). -->
        <button class="btn" onclick={basculerFps}>
          {#if menu.fps.en_direct}
            📊 Compteur de fluidité (images par seconde) : afficher ou cacher
          {:else}
            📊 Compteur de fluidité : {menu.fps.affiche ? 'affiché (le cacher)' : 'caché (l’afficher)'} <span class="muted">(à ta prochaine partie)</span>
          {/if}
        </button>
      {/if}
      {#if a('rapide')}
        <button class="btn" onclick={async () => { const jeu = menu?.jeu ?? null; await action('rapide'); rapidePour = rapide ? null : jeu; }}>
          {rapide ? '⏩ Couper l’avance rapide' : '⏩ Avance rapide (le jeu va plus vite)'}
        </button>
      {/if}
      {#if a('capture')}<button class="btn" onclick={() => action('capture')}>📷 Photo de l’écran</button>{/if}
      {#if a('muet')}<button class="btn" onclick={() => action('muet')}>🔇 Son : couper ou remettre</button>{/if}
      <button class="btn" onclick={() => revenir(() => (options = false), '[data-ecran="options"]')}>← Retour</button>
    </div>
  {:else if effets && menu.effets}
    <header>
      <h1>🖼 Effet d’image</h1>
      {#if menu.effets.en_direct}
        <p class="muted">Choisis un effet : le menu se ferme et le jeu repart avec. Pour comparer, rouvre le menu.</p>
      {:else}
        <p class="muted">Choisis un effet pour ce jeu : il vaut dès ta prochaine partie (cet émulateur ne le change pas en cours de jeu).</p>
      {/if}
      {#if menu.effets.de_la_personne}<p class="muted">Ton réglage d’image fait dans {NOMS_EMULATEURS[menu.emulateur ?? ''] ?? 'l’émulateur'} passe avant : il est gardé à la prochaine partie.</p>{/if}
    </header>
    <div class="liste" bind:this={liste}>
      <button class="btn" aria-pressed={menu.effets.actuel === null} onclick={() => poserEffet('aucun')}>
        <span aria-hidden="true">{menu.effets.actuel === null && !menu.effets.de_la_personne ? '✅' : '⬜'}</span> Aucun effet
        {#if menu.emulateur === 'ryubing'}<span class="muted">— tes réglages d’image de Ryubing</span>{/if}
      </button>
      {#each menu.effets.presents.filter((e) => EFFETS_IMAGE[e]) as e (e)}
        <button class="btn" aria-pressed={menu.effets.actuel === e} onclick={() => poserEffet(e)}>
          <span aria-hidden="true">{menu.effets.actuel === e ? '✅' : '⬜'}</span> {EFFETS_IMAGE[e].libelle}
          <span class="muted">— {EFFETS_IMAGE[e].detail}</span>
        </button>
      {/each}
      {#if !menu.effets.de_la_personne}
        {#if menu.effets.en_direct}
          <button class="btn" onclick={() => garderEffet('jeu')}>💾 Garder « {libelleEffet(menu.effets.actuel ?? undefined)} » pour ce jeu</button>
        {/if}
        <button class="btn" onclick={() => garderEffet('console')}>💾 Le garder pour toute la console</button>
      {/if}
      <button class="btn" onclick={() => revenir(() => (effets = false), '[data-ecran="effets"]')}>← Retour</button>
    </div>
  {:else if boutons}
    <header>
      <h1>🗺 Les boutons</h1>
      <p class="muted">{menu.titre}</p>
    </header>
    <div class="liste" bind:this={liste}>
      <button class="btn" onclick={() => revenir(fermerBoutons, '[data-ecran="boutons"]')}>← Retour</button>
      <SchemaManette infos={boutons} />
      <button class="btn" onclick={() => revenir(fermerBoutons, '[data-ecran="boutons"]')}>← Retour</button>
    </div>
  {:else if triches && menu.triches}
    <header>
      <h1>🎯 Triches</h1>
      {#if menu.triches_en_direct}
        <p class="muted">Choisis une triche : le menu se ferme, et le jeu l’active ou la coupe.</p>
      {:else}
        <p class="muted">
          Coche ou décoche : ton choix vaut dès ta prochaine partie. Au démarrage, une petite fenêtre en anglais montre tes
          triches cochées : attends quelques secondes qu’elle réponde, puis A, puis B pour lancer le jeu.
        </p>
      {/if}
    </header>
    <div class="liste" bind:this={liste}>
      {#if menu.triches.length > 8}
        <button class="btn" onclick={() => revenir(() => (triches = false), '[data-ecran="triches"]')}>← Retour</button>
      {/if}
      {#each menu.triches as t, i (i)}
        <button class="btn" aria-pressed={t.active} onclick={() => basculerTriche(i)}>
          <span aria-hidden="true">{t.active ? '✅' : '⬜'}</span> {t.titre}
        </button>
      {:else}
        {#if menu.triches_en_direct}
          <p class="muted">Aucune triche pour ce jeu. Tu peux en ajouter hors partie : sa fiche ▸ 🎯 Triches et mods.</p>
        {:else}
          <p class="muted">L’émulateur n’a pas de triche pour ce jeu.</p>
        {/if}
      {/each}
      <button class="btn" onclick={() => revenir(() => (triches = false), '[data-ecran="triches"]')}>← Retour</button>
    </div>
  {:else if trainer && menu.trainer}
    <!-- M5a : le pense-bête des touches du trainer (touche → effet), jamais une superposition sur le jeu. -->
    <header>
      <h1>🎯 Trainer</h1>
      <p class="muted">Ses touches se pressent dans le jeu, au clavier. Reprends le jeu, puis presse la touche de l’option voulue.</p>
    </header>
    <div class="liste" bind:this={liste}>
      <!-- Chaque ligne se sélectionne à la manette (lisible une à une, rien à déclencher). -->
      {#each lignesTouches(menu.trainer) as l (l)}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <p class="touche-trainer" tabindex="0">{l}</p>
      {:else}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <p class="muted" tabindex="0">{SANS_TOUCHES}</p>
      {/each}
      <button class="btn" onclick={() => revenir(() => (trainer = false), '[data-ecran="trainer"]')}>← Retour</button>
    </div>
  {:else if succes}
    <header>
      <h1>🏆 Succès</h1>
      <p class="muted">{menu.titre}</p>
    </header>
    <div class="liste" bind:this={liste}>
      <button class="btn" onclick={() => revenir(() => (succes = null), '[data-ecran="succes"]')}>← Retour</button>
      <ListeSucces liste={succes} />
      <button class="btn" onclick={() => revenir(() => (succes = null), '[data-ecran="succes"]')}>← Retour</button>
    </div>
  {:else if documents}
    <header>
      <h1>📖 Documents</h1>
      <p class="muted">{menu.titre}</p>
      {#if docsMenu.length < docs.length}
        <p class="muted">🎵 La musique et la vidéo du jeu : seulement quand le jeu est en pause.</p>
      {/if}
    </header>
    <div class="liste" bind:this={liste}>
      {#each docsMenu as d (d.id)}
        {@const l = libelleDocument(d)}
        <button class="btn" data-doc={d.id} disabled={ouverture !== null} onclick={() => ouvrirDoc(d)}>
          {l.titre} <span class="muted">{ouverture === d.id ? texteChargement(suiviDocument.courant) : l.detail}</span>
        </button>
        {#if ouverture === d.id && !d.garde && menu}
          <button class="btn" data-arret onclick={() => menu && arreterDoc(menu.jeu, d.id)}>⏹ Arrêter</button>
        {/if}
      {/each}
      {#each documents as d (d.i)}
        <button class="btn" data-annexe={d.i} onclick={() => ouvrir(d)}>{d.titre}</button>
      {:else}
        {#if !docs.length}<p class="muted">Aucun document pour ce jeu.</p>{/if}
      {/each}
      <button class="btn" onclick={() => revenir(() => (documents = null), '[data-ecran="documents"]')}>← Retour</button>
    </div>
  {:else}
    <header>
      <h1>{menu.titre}</h1>
      <p class="muted">
        {menu.en_pause ? '⏸ Le jeu est en pause.' : 'Le jeu continue pendant que ce menu est ouvert.'}
        {#if rapide}<br />⏩ L’avance rapide est activée (Options du jeu pour la couper).{/if}
      </p>
    </header>
    <div class="liste" bind:this={liste}>
      <button class="btn" onclick={reprendre}>▶ Reprendre</button>
      {#if menu?.relancer_possible && menu.a_relancer.length}
        <!-- Sous Reprendre (le premier choix reste Reprendre : un A réflexe ne relance rien). -->
        <button class="btn" disabled={relanceEnCours} onclick={() => relancer()}>
          🔄 Relancer le jeu pour voir tes changements <span class="muted">({menu.a_relancer.join(', ')})</span>
        </button>
      {/if}
      {#if (a('sauver') || a('charger')) && menu?.emplacement !== null && menu?.emplacement !== undefined}
        <!-- L'emplacement des sauvegardes rapides (1 à 10), choisi ici (✅ Seb 28/10) ; aussi celui des raccourcis Affichage + LT / RT. -->
        {@const d = dateEmplacement(menu.emplacement)}
        <button
          class="btn emplacement"
          aria-label="Emplacement de sauvegarde {numero(menu.emplacement)} sur 10, {!emplacementsLus ? 'lecture' : d !== null ? `sauvé le ${quand(d)}` : 'vide'} — gauche ou droite pour en changer"
          onfocus={prendreEmplacement}
          onblur={lacherEmplacement}
          onclick={() => changerEmplacement(1)}
        >
          <span aria-hidden="true">◀</span>
          <span aria-live="polite">Emplacement {numero(menu.emplacement)} · {!emplacementsLus ? '…' : d !== null ? `sauvé le ${quand(d)}` : 'vide'}</span>
          <span aria-hidden="true">▶</span>
        </button>
      {/if}
      {#if a('sauver')}<button class="btn" disabled={menu?.emplacement != null && !emplacementsLus} onclick={sauver}>💾 Sauvegarde rapide{menu?.emplacement != null ? ` (emplacement ${numero(menu.emplacement)})` : ''}</button>{/if}
      {#if a('charger')}
        {@const vide = menu?.emplacement != null && emplacementsLus && dateEmplacement(menu.emplacement) === null}
        <button
          class="btn"
          disabled={vide || (menu?.emplacement != null && !emplacementsLus)}
          onclick={() =>
            action(
              'charger',
              menu?.emplacement != null
                ? `📂 Revenir à la sauvegarde de l’emplacement ${numero(menu.emplacement)}${dateEmplacement(menu.emplacement) !== null ? ` (du ${quand(dateEmplacement(menu.emplacement)!)})` : ''} ? Ce qui s’est passé depuis sera perdu.`
                : '📂 Revenir à la sauvegarde rapide ? Ce qui s’est passé depuis sera perdu.',
            )}
        >
          📂 Charger la sauvegarde rapide{menu?.emplacement != null ? ` (emplacement ${numero(menu.emplacement)}${vide ? ', vide' : ''})` : ''}
        </button>
      {/if}
      {#if a('disque')}<button class="btn" onclick={() => action('disque')}>💿 Disque suivant</button>{/if}
      <button class="btn" data-ecran="documents" onclick={voirDocuments}>📖 Manuel et documents</button>
      <button class="btn" data-ecran="boutons" onclick={voirBoutons}>🗺 Les boutons</button>
      <button class="btn" data-ecran="captures" onclick={voirCaptures}>📷 Mes captures</button>
      <!-- Un jeu Steam (Galaxy en attendant Steam), ou un jeu d'émulateur (RetroAchievements, lot C3). -->
      {#if (menu.jeu < 0 && menu.plateforme === 'Windows') || menu.plateforme !== 'Windows'}<button class="btn" data-ecran="succes" disabled={chargementSucces} onclick={voirSucces}>🏆 Succès{chargementSucces ? ' (chargement…)' : ''}</button>{/if}
      {#if menu.effets}
        <button class="btn" data-ecran="effets" onclick={() => revenir(() => (effets = true))}>🖼 Effet d’image <span class="muted">({libelleEffet(menu.effets.actuel ?? undefined)})</span></button>
      {/if}
      {#if menu.fps || ['rapide', 'capture', 'muet'].some((o) => a(o))}
        <button class="btn" data-ecran="options" onclick={() => revenir(() => (options = true))}>⚙ Options du jeu</button>
      {/if}
      {#if menu.triches}
        <button class="btn" data-ecran="triches" onclick={() => revenir(() => (triches = true))}>
          🎯 Triches{trichesActives
            ? ` (${trichesActives} ${menu.triches_en_direct ? 'active' : 'cochée'}${trichesActives > 1 ? 's' : ''})`
            : ''}
        </button>
      {/if}
      {#if menu.trainer}
        <button class="btn" data-ecran="trainer" onclick={() => revenir(() => (trainer = true))}>🎯 Trainer</button>
      {/if}
      {#if cheatEngine}<button class="btn" onclick={brancherCheatEngine} disabled={branchement}>🧰 Cheat Engine</button>{/if}
      {#if a('reset')}
        <!-- BigPEmu : sa fenêtre de triches revient à chaque rechargement du jeu (ReadMe : « any time a software image is loaded »). -->
        <button
          class="btn"
          onclick={() =>
            action(
              'reset',
              '🔄 Recommencer le jeu depuis le début ? La partie non sauvegardée sera perdue.' +
                (menu?.emulateur === 'bigpemu' && trichesActives ? ' 🎯 Tes triches : la petite fenêtre en anglais reviendra ; attends quelques secondes, puis A, puis B.' : ''),
            )}
        >
          🔄 Recommencer
        </button>
      {/if}
      {#if !a('reset') && menu?.relancer_possible}
        <!-- Un émulateur sans Recommencer (Eden, PPSSPP…) : recommencer = fermer puis relancer (normalisé, ✅ Seb 15/11). -->
        <button class="btn" disabled={relanceEnCours} onclick={() => relancer(true)}>🔄 Recommencer</button>
      {/if}
      <button class="btn" onclick={quitter}>⏹ Quitter le jeu</button>
    </div>
    <p class="aide muted">
      Choisir : croix ou ↑ ↓ · Valider : A ou Entrée · Reprendre : B ou Échap
    </p>
  {/if}
</div>

{#if captures && menu}
  <VisionneuseCaptures {captures} depart={captures[0].id} titre={menu.titre} onfermer={fermerCaptures} onchange={rafraichirFond} />
{:else if ouvert?.livret && menu}
  <LecteurLivret jeu={menu.jeu} doc={ouvert.doc} pages={ouvert.pages} titre={menu.titre} onfermer={fermerDocument} />
{:else if ouvert && !ouvert.livret && menu}
  <LecteurMedia jeu={menu.jeu} doc={ouvert.doc} video={ouvert.video} titre={menu.titre} onfermer={fermerDocument} />
{:else if annexePdf && menu}
  {@const pdf = annexePdf}
  {@const jeu = menu.jeu}
  <LecteurLivret
    nom="document"
    {jeu}
    doc={pdf.n}
    pages={pdf.pages}
    titre={pdf.titre}
    adresse={(page, largeur) => adressePageAnnexe(jeu, pdf.i, pdf.n, page, largeur)}
    onfermer={fermerAnnexePdf}
  />
{/if}

<style>
  /* M5a : une touche du trainer (« F1 → Santé infinie »), lisible à la télé. */
  .touche-trainer {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .fond-jeu {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    background: var(--fond-media);
    /* 1 000 px au plus, étirés sur la télé : un léger flou le fait paraître voulu. */
    filter: blur(calc(4 * var(--u)));
    opacity: 0;
    /* Coupé avec les animations réduites (Réglages ▸ Apparence). */
    transition: opacity calc(var(--duree) * 2);
    pointer-events: none;
  }
  .fond-jeu.visible {
    opacity: 1;
  }
  .voile-jeu {
    position: fixed;
    inset: 0;
    background: var(--voile);
    pointer-events: none;
  }
  /* Le menu est TOUJOURS la même carte du thème, au centre, avec la même marge des quatre côtés (Seb, 04/10 : « le
   * MÊME pour tous ») ; autour, le visuel du jeu ou, à défaut, le fond du skin. */
  .menu {
    --marge: calc(16 * var(--u));
    position: relative;
    box-sizing: border-box;
    width: min(calc(640 * var(--u)), calc(100% - 2 * var(--marge)));
    height: calc(100vh - 2 * var(--marge));
    margin: var(--marge) auto;
    padding: calc(24 * var(--u));
    display: flex;
    flex-direction: column;
    gap: calc(16 * var(--u));
    overflow: hidden;
  }
  /* L'écran des boutons : la carte prend la largeur de la fenêtre agrandie (dessin et liste côte à côte). */
  .menu.large {
    width: calc(100% - 2 * var(--marge));
  }
  :global([data-taodbox]) .menu {
    --marge: max(calc(16 * var(--u)), 5vh);
  }
  header h1 {
    margin: 0;
    font-size: calc(22 * var(--u));
  }
  header p {
    margin: calc(4 * var(--u)) 0 0;
  }
  .liste {
    display: grid;
    gap: calc(8 * var(--u));
    overflow: auto;
  }
  /* ◀ Emplacement N · sauvé le … ▶ : UNE ligne (la croix gauche / droite change l'emplacement quand elle est choisie). */
  .emplacement {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: calc(8 * var(--u));
    text-align: center;
  }
  /* Tous les boutons ont le même style au repos ; SEUL le bouton choisi se remplit de la couleur d'accent (Seb, 05/10 :
   * le contour passait derrière les boutons voisins, et « Reprendre », orange par son style, semblait toujours choisi).
   * Le remplissage est à l'intérieur du bouton : la liste qui défile ne peut pas le cacher. */
  .liste .btn:focus,
  .liste .btn:focus-visible {
    outline: none;
  }
  .liste .btn:focus,
  .liste :global(.btn[data-choisi]) {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    box-shadow: inset 0 0 0 calc(2 * var(--u)) var(--on-accent);
  }
  .liste .btn {
    min-height: calc(48 * var(--u));
    font-size: calc(17 * var(--u));
    justify-content: flex-start;
    text-align: left;
  }
  .lecture {
    flex: 1;
    overflow: auto;
    white-space: pre-wrap;
    line-height: 1.5;
  }
  /* Un vieux lisez-moi dessiné en caractères (Dune, 12/12) : chasse fixe, un peu plus petit pour tenir sa largeur. */
  .lecture.fixe {
    font-family: var(--mono, monospace);
    white-space: pre;
    overflow-x: auto;
    font-size: calc(13 * var(--u));
    line-height: 1.25;
  }
  .aide {
    margin: auto 0 0;
    text-align: center;
  }
  /* La sélection de la manette dans une fenêtre maison ouverte par le menu (« ⏹ Quitter le jeu ? »…), visible même
   * quand la fenêtre n'a pas le premier plan de Windows : ni `:focus` ni `:focus-visible` n'y sont alors dessinés
   * (essai de Seb, 12/12). Le même contour que le focus ; au canapé, base.css le fait déjà. */
  :global(.boite [data-choisi]) {
    outline: calc(2 * var(--u)) solid var(--accent);
    outline-offset: calc(3 * var(--u));
  }
</style>
