<script lang="ts">
  // 🕹 La carte d'un serveur de jeux (contrat 1.56, SV1 « Voir ») : la même au bureau et au canapé (`canape` : à
  // l'échelle télé, sans « Copier », l'adresse et le mot de passe en grand). Aucune action sur le serveur ici : seulement
  // afficher ou copier le mot de passe et copier l'adresse. `vuLe` : l'état montré est ANCIEN (hors ligne, relecture
  // ratée) — jamais en vert, jamais « depuis ».
  //
  // SV2 : une rangée d'actions sous la ligne d'état (demander, allumer, accepter, refuser, annuler), calculée par
  // `actionsServeur` depuis la DONNÉE servie. Pendant l'envoi : « ⏳ Envoi… », `aria-busy`, `aria-disabled` (un bouton
  // `disabled` sortirait de la navigation manette) et une garde contre le double appui. Après : un toast, puis la liste
  // est relue (`relire`). Le focus est remis sur le bouton qui remplace (sinon sur la carte) quand celui qui l'avait
  // disparaît.
  //
  // SV3 (admin) : « 🔄 Redémarrer » puis « ⏹ Éteindre » (en dernier, rouge) dans la même rangée, seulement avec
  // `droits.piloter` sur un serveur allumé ou qui démarre. Confirmés par une fenêtre maison, puis confiés à
  // `pilotage.svelte.ts` (le geste survit à la carte) ; pendant le geste, la pastille dit « Il s'arrête… ».
  //
  // SV4 : un bloc « 🎮 Pour jouer » à part, sous la ligne d'état et AVANT la rangée du serveur, calculé par `blocJouer`
  // depuis la recette servie et l'état du jeu sur ce PC (relu à chaque relevé, au retour sur la fenêtre, et toutes les
  // 5 s pendant que Steam installe). UN SEUL bouton principal sur toute la carte. « ▶ Jouer » ouvre d'abord la fenêtre
  // « Comment rejoindre » (adresse et mot de passe en grand), puis lance le jeu par le chemin normal d'un jeu Steam.
  //
  // SV5 : une recette « programme » (Minecraft) donne le même bloc, calculé par `blocMinecraft` depuis l'état de
  // Minecraft Hikari sur ce PC (absent, abîmé, prêt, déjà ouvert, Prism seul) ; « ▶ Jouer » ouvre la fenêtre
  // « 🎮 Rejoindre » puis le cœur lance Prism Launcher en place (`minecraft.svelte.ts`). La partie d'un serveur
  // (`partie-serveur.svelte.ts`) : « ▶ En cours » sur SA carte, « ⏸ Une autre partie est en cours » ailleurs.
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { api, estErreurCoeur } from '$lib/api';
  import { choisir, confirmer, demander, toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import {
    ACTION_HORS_LIGNE,
    actionsServeur,
    blocJouer,
    blocMinecraft,
    partieVueDuServeur,
    LIBELLE_UN_INSTANT,
    messageBoutonInactif,
    RELECTURE_ETAT_JEU_MS,
    type BoutonJeu,
    type GesteJeu,
    adresseImageServeur,
    avecMajuscule,
    confirmationPilotage,
    copier,
    demandeTexte,
    demarrageLance,
    depuisTexte,
    derniereDemandeTexte,
    estPilotage,
    joueursTexte,
    ATTENTE_RELECTURE_MS,
    LIBELLE_ENVOI,
    messageApresGeste,
    MOTIF_MAX,
    motifDeRefus,
    MOTIFS_CANAPE,
    nomsTexte,
    pilotable,
    statutAffiche,
    statutPendantGeste,
    type ActionServeur,
    type GestePilotage,
    type ResultatDemande,
    type ResultatGeste,
    type Serveur,
  } from './serveurs';
  import { piloter, pilotageEnCours } from './pilotage.svelte';
  import { etatJeu, expliquerSteam, gestesJeu, installerJeu, jouerAuServeur, relireEtatJeu, reprendreAuServeur } from './jouer.svelte';
  import { lancementImpossible, partie } from '$lib/ludotheque/jeu.svelte';
  import {
    effacerAbriMinecraft,
    enInstallationHikari,
    enRangementHikari,
    etatMinecraft,
    expliquerMinecraftAbime,
    finirRangement,
    horsFrogtend,
    installerMinecraft,
    interrupteurRangement,
    jouerMinecraft,
    lireInterrupteurRangement,
    lectureRateeMinecraft,
    nouvelleVersionMinecraft,
    rangementMinecraft,
    rangementRefuse,
    rangerMinecraft,
    relireEtatMinecraft,
    remettreRangement,
    reprendreMinecraft,
  } from './minecraft.svelte';
  import { messageInstallationEnCours, messageRangementEnCours, nomHikari } from './serveurs';
  import { partieServeur } from './partie-serveur.svelte';

  let {
    serveur,
    canape = false,
    maintenant,
    vuLe = null,
    profil = null,
    relire = () => {},
    jetonRefuse = () => {},
  }: {
    serveur: Serveur;
    canape?: boolean;
    maintenant: number;
    vuLe?: number | null;
    /** Le profil qui a lu la liste (le cœur refuse un geste si un autre est ouvert). Sans profil : aucun bouton. */
    profil?: string | null;
    /** Relire la liste tout de suite (`demarrage` : forcer le relevé rapide de 20 s) ; la promesse se résout à la fin
     * du relevé (la garde contre le double appui tient jusque-là). */
    relire?: (o?: { demarrage?: boolean }) => Promise<unknown> | void;
    /** Un 401 sur une action : la liste arrête ses relevés et le dit une fois. */
    jetonRefuse?: (motif: string) => void;
  } = $props();

  let article = $state<HTMLElement | null>(null);
  let rangee = $state<HTMLElement | null>(null);
  /** Le geste en cours d'envoi (garde contre le double appui). */
  let enCours = $state<ActionServeur['geste'] | null>(null);
  let detruit = false;
  onDestroy(() => (detruit = true));
  // SV7 (I-a) : l'interrupteur du rangement, lu une fois (fermé : « ▶ Finir » n'est jamais proposé avant le retrait).
  onMount(() => {
    void lireInterrupteurRangement();
  });

  /** SV3 : le geste de pilotage en cours sur ce serveur (état de module : il survit à la carte), quel que soit le profil
   * qui l'a lancé. */
  const pilotage = $derived(pilotageEnCours(serveur.cle));
  const actions = $derived(profil ? actionsServeur(serveur, vuLe, pilotage) : { actions: [], horsLigne: false });
  /** Une clé SIMPLE (texte) des boutons montrés : les effets de focus n'en dépendent que par elle. */
  const cleActions = $derived(actions.actions.map((a) => a.geste).join(','));

  // --- SV4 : « 🎮 Pour jouer » ---
  let blocJeu = $state<HTMLElement | null>(null);
  /** L'état du jeu sur ce PC, lu pour CE profil (jamais celui lu pour un autre). */
  const jeuEtat = $derived(etatJeu(serveur.cle, profil));
  /** SV5 : l'état de Minecraft Hikari sur ce PC (recette « programme »), lu pour CE profil. */
  const minecraftEtat = $derived(etatMinecraft(serveur.cle, profil));
  /** Une partie (ou un lancement, un émulateur ouvert seul, la partie d'un serveur) : aucun autre lancement. */
  const occupe = $derived(lancementImpossible());
  // « ▶ En cours » seulement pour la partie du jeu de CE serveur (01/12, id local calculé par le cœur ; SV5 : la partie
  // de CE serveur) ; une autre : « ⏸ Une autre partie… » ; un émulateur ouvert seul : « ⏸ Un émulateur est ouvert ».
  // Pendant l'ouverture de CE serveur (avant l'événement de début) : aucune partie montrée ici, le bouton dit
  // « ⏳ Un instant… » (le geste en cours) ; les autres cartes disent déjà « Une autre partie ».
  const ouvertureIci = $derived(partieServeur.cle === null && partieServeur.ouverture === serveur.cle);
  const partieVue = $derived(
    ouvertureIci ? null : partieVueDuServeur(serveur.jouer?.id_jeu, partie, occupe, { cle: serveur.cle, enCours: partieServeur.cle ?? partieServeur.ouverture }),
  );
  const bloc = $derived.by(() => {
    if (!profil) return null;
    const primaireAilleurs = actions.actions.some((a) => a.primaire);
    if (serveur.programme)
      return blocMinecraft({
        s: serveur,
        etat: minecraftEtat,
        vuLe,
        partie: partieVue,
        primaireAilleurs,
        installation: enInstallationHikari(serveur.cle),
        nouvelleVersion: nouvelleVersionMinecraft(serveur.cle, profil),
        // SV7 : le rangement (le cœur ne dit jamais « hors de Frogtend » tant que c'est caché) ; au canapé, une ligne.
        horsFrogtend: horsFrogtend(serveur.cle, profil),
        nePlusProposer: rangementRefuse(serveur.cle),
        rangement: rangementMinecraft(serveur.cle, profil),
        rangementEnCours: enRangementHikari(serveur.cle),
        canape,
        lectureRatee: lectureRateeMinecraft(serveur.cle, profil),
        rangementOuvert: interrupteurRangement.ouvert,
      });
    return blocJouer({ s: serveur, etat: jeuEtat, vuLe, partie: partieVue, primaireAilleurs });
  });
  /** Relit l'état du jeu de ce serveur sur ce PC (Steam ou Minecraft, selon la recette). */
  function relireEtat(p: string, s: Serveur) {
    if (s.programme) void relireEtatMinecraft(p, s.cle);
    else if (s.jouer) void relireEtatJeu(p, s.cle);
  }
  const cleJeu = $derived(bloc ? bloc.boutons.map((b) => b.geste).join(',') : '');
  const gesteJeuEnCours = $derived(!!gestesJeu[serveur.cle]);

  // L'état du jeu relu à chaque relevé de la liste (un nouvel objet `serveur` : voulu ici), seulement avec une recette
  // de SV4 (ou SV5 : un programme), un profil et un état du jour.
  $effect(() => {
    const s = serveur;
    const p = profil;
    if (!p || vuLe !== null || !(s.jouer || s.programme)) return;
    untrack(() => relireEtat(p, s));
  });
  // Au retour sur la fenêtre de Frogtend (Steam a pu installer ou fermer le jeu, Minecraft a pu être fermé entre-temps).
  $effect(() => {
    const p = profil;
    const s = serveur;
    if (!p || vuLe !== null || !(s.jouer || s.programme)) return;
    const surFocus = () => relireEtat(p, s);
    window.addEventListener('focus', surFocus);
    return () => window.removeEventListener('focus', surFocus);
  });
  // À la fin d'une partie (ou d'un émulateur ouvert seul, ou de la partie d'un serveur) : l'état lu PENDANT la partie
  // (« ouvert ») est relu, sinon la carte proposait « ▶ Reprendre la partie » d'un jeu déjà fermé jusqu'au relevé
  // suivant (essai de Seb, 01/12).
  let occupeAvant = false;
  $effect(() => {
    const maintenantOccupe = occupe;
    const fini = occupeAvant && !maintenantOccupe;
    occupeAvant = maintenantOccupe;
    if (!fini) return;
    const relire = () =>
      untrack(() => {
        if (profil && vuLe === null) relireEtat(profil, serveur);
      });
    relire();
    // Encore une fois 5 s plus tard : Steam ou un programme annexe du jeu peut mettre quelques secondes à se fermer.
    const t = setTimeout(relire, RELECTURE_ETAT_JEU_MS);
    return () => clearTimeout(t);
  });
  // Pendant que Steam installe : relu toutes les 5 s, tant que la carte est là et la page visible.
  $effect(() => {
    const p = profil;
    const cle = serveur.cle;
    if (!p || vuLe !== null || jeuEtat !== 'en_telechargement') return;
    const t = setInterval(() => {
      if (!document.hidden) void relireEtatJeu(p, cle);
    }, RELECTURE_ETAT_JEU_MS);
    return () => clearInterval(t);
  });

  /** Remet le focus (et la sélection manette au canapé) dans le bloc « Pour jouer » — sur le bouton du geste voulu, sinon
   * le premier, sinon la carte — seulement s'il s'est perdu (jamais repris à un autre endroit choisi entre-temps). */
  function rendreFocusJeu(prefere: GesteJeu | null = null) {
    const a = document.activeElement;
    // Au canapé, une fenêtre refermée rend le focus sans le contour de la manette : il est reposé (sinon « rien ne
    // semble bouger »).
    if (canape && a instanceof HTMLElement && article?.contains(a)) {
      selectionner(a);
      return;
    }
    if (a && a !== document.body && a !== document.documentElement) return;
    const bouton =
      (prefere && blocJeu?.querySelector<HTMLElement>(`[data-geste-jeu="${prefere}"]`)) || blocJeu?.querySelector<HTMLElement>('button') || article;
    if (!bouton) return;
    if (canape) selectionner(bouton);
    else bouton.focus();
  }

  // Un bouton du bloc qui change (Installer → « Steam installe… » → Jouer) : le focus ne repart pas en haut de la page.
  let focusDansBloc = false;
  $effect.pre(() => {
    void cleJeu;
    untrack(() => {
      const a = typeof document !== 'undefined' ? document.activeElement : null;
      focusDansBloc = !!(a && blocJeu?.contains(a));
    });
  });
  $effect(() => {
    void cleJeu;
    untrack(() => {
      if (!focusDansBloc) return;
      focusDansBloc = false;
      rendreFocusJeu();
    });
  });

  /** SV5 : un bouton du bloc d'une recette « programme » (Minecraft). */
  async function agirMinecraft(p: string, b: BoutonJeu) {
    if (b.inactif) {
      // SV6 : pendant l'installation, un appui explique (jamais le message de Steam).
      if (b.geste === 'installation_en_cours') toast(messageInstallationEnCours(nomHikari(serveur.jeu_nom)), 'neutre');
      else if (b.geste === 'rangement_en_cours') toast(messageRangementEnCours(nomHikari(serveur.jeu_nom)), 'neutre');
      else toast(messageBoutonInactif(b.geste, serveur.jeu_nom || 'Minecraft'), 'neutre');
      return;
    }
    // SV7 : l'état n'a pas pu être relu : relire (jamais un « ⏳ » pour toujours).
    if (b.geste === 'relire_etat') {
      await relireEtatMinecraft(p, serveur.cle);
      await tick();
      rendreFocusJeu();
      return;
    }
    // SV7 : ranger, finir, remettre, effacer la copie — le focus revient ensuite sur « ▶ Jouer » (sinon le premier).
    if (b.geste === 'ranger' || b.geste === 'finir_rangement' || b.geste === 'remettre' || b.geste === 'effacer_abri') {
      if (gesteJeuEnCours) return;
      const relireListe = () => relire();
      const r =
        b.geste === 'ranger'
          ? await rangerMinecraft(p, serveur, relireListe)
          : b.geste === 'finir_rangement'
            ? await finirRangement(p, serveur, relireListe)
            : b.geste === 'remettre'
              ? await remettreRangement(p, serveur, relireListe)
              : await effacerAbriMinecraft(p, serveur);
      if (detruit) return;
      if (r === 'refus') void relire();
      await tick();
      rendreFocusJeu('jouer');
      return;
    }
    if (gesteJeuEnCours) return;
    if (b.geste === 'aide') await expliquerMinecraftAbime(serveur.jeu_nom);
    else if (b.geste === 'installer') {
      // SV6 : le statut du serveur est relu À LA FIN (la carte a pu être relue pendant l'installation) ; un refus du
      // cœur relit la liste.
      // (Un nouvel installeur : la liste est relue par `installerMinecraft`, AVANT de le dire.)
      const r = await installerMinecraft(p, serveur, canape, () => serveur.statut === 'en_ligne', () => relire());
      if (detruit) return;
      if (r === 'refus') void relire();
      await tick();
      rendreFocusJeu(r === 'installe' ? 'jouer' : b.geste);
      return;
    } else if (b.geste === 'jouer') {
      // Un refus du cœur (serveur éteint entre-temps, Minecraft ouvert ailleurs…) : la liste est relue tout de suite.
      if ((await jouerMinecraft(p, serveur, canape)) === 'refus' && !detruit) void relire();
    } else if (b.geste === 'reprendre') {
      if ((await reprendreMinecraft(p, serveur)) === 'refus' && !detruit) void relire();
    }
    if (detruit) return;
    await tick();
    rendreFocusJeu(b.geste);
  }

  async function agirJeu(b: BoutonJeu) {
    const p = profil;
    if (p && vuLe === null && serveur.programme) return agirMinecraft(p, b);
    const j = serveur.jouer;
    if (!p || !j || vuLe !== null) return;
    const jeu = j.jeu || serveur.jeu_nom;
    if (b.inactif) {
      toast(messageBoutonInactif(b.geste, jeu), 'neutre');
      return;
    }
    if (gesteJeuEnCours) return;
    if (b.geste === 'aide') await expliquerSteam(jeu);
    else if (b.geste === 'installer') await installerJeu(p, serveur, canape);
    else if (b.geste === 'jouer') {
      // Un refus du cœur (serveur éteint entre-temps, jeu déjà ouvert…) : la liste est relue tout de suite.
      if ((await jouerAuServeur(p, serveur, canape, jeuEtat === 'mise_a_jour')) === 'refus' && !detruit) void relire();
    } else if (b.geste === 'reprendre') {
      // Le jeu est ouvert mais pas suivi : repris par le cœur, sans « Comment rejoindre ».
      if ((await reprendreAuServeur(p, serveur)) === 'refus' && !detruit) void relire();
    }
    if (detruit) return;
    await tick();
    rendreFocusJeu(b.geste);
  }

  /** Remet le focus (et la sélection manette au canapé) sur le premier bouton de la rangée, sinon sur la carte. */
  function rendreLeFocus(prefere: ActionServeur['geste'] | null = null) {
    const bouton =
      (prefere && rangee?.querySelector<HTMLElement>(`[data-geste="${prefere}"]`)) || rangee?.querySelector<HTMLElement>('button') || article;
    if (!bouton) return;
    if (canape) selectionner(bouton);
    else bouton.focus();
  }

  // Une relecture qui fait disparaître le bouton qui avait le focus : la manette ne repart pas en haut de la page.
  // Les deux effets ne dépendent QUE de `cleActions` (texte) : `rangee` est lu sans abonnement (`untrack`), sinon sa
  // remise à `null` (rangée retirée) relancerait l'effet « avant » APRÈS le retrait et effacerait ce qu'il a vu.
  let focusDansRangee = false;
  $effect.pre(() => {
    void cleActions;
    untrack(() => {
      const a = typeof document !== 'undefined' ? document.activeElement : null;
      focusDansRangee = !!(a && rangee?.contains(a));
    });
  });
  $effect(() => {
    void cleActions;
    untrack(() => {
      if (!focusDansRangee) return;
      focusDansRangee = false;
      const a = document.activeElement;
      if (!a || !article?.contains(a)) rendreLeFocus();
    });
  });

  /** Le motif d'un refus : au bureau, un champ facultatif ; au canapé (pas de clavier virtuel), des motifs tout faits.
   * `null` = on ne refuse pas ; `""` = refuser sans motif. */
  async function motifDuRefusDemande(): Promise<string | null> {
    if (canape) {
      const c = await choisir<string | null>('✖ Refuser la demande', MOTIFS_CANAPE, 'Le motif choisi sera montré à la personne qui a demandé.');
      return c === null ? null : motifDeRefus(c);
    }
    const saisie = await demander('✖ Refuser la demande', {
      message: `Un mot pour expliquer (facultatif, ${MOTIF_MAX} caractères au plus) : il sera montré à la personne qui a demandé.`,
      libelleValider: 'Refuser',
      longueurMax: MOTIF_MAX,
    });
    return motifDeRefus(saisie);
  }

  /** SV3 : une fenêtre de confirmation est ouverte depuis cette carte (jamais une deuxième par-dessus). */
  let confirmation = false;

  /** SV3 : Éteindre ou Redémarrer — un chemin à part (pas de demande en jeu). Une confirmation (focus sur « Annuler » :
   * un double appui sur A n'éteint jamais), puis tout est revérifié (un relevé a pu passer pendant la fenêtre) ; le
   * geste part dans l'état de module (`piloter`) : il survit à la carte. Un geste lancé entre-temps (un autre profil,
   * une autre vue) : `piloter` refuse et le dit. */
  async function piloterDepuisCarte(g: GestePilotage) {
    const p = profil;
    if (confirmation || enCours !== null || !p || vuLe !== null || pilotage !== null || !pilotable(serveur)) return;
    // Levé AVANT d'ouvrir la fenêtre : un 2e appui pendant son ouverture n'en ouvre pas une autre.
    confirmation = true;
    let oui = false;
    try {
      const c = confirmationPilotage(g, serveur);
      oui = await confirmer(c.titre, { message: c.message, libelleValider: c.libelleValider, danger: true });
    } finally {
      confirmation = false;
    }
    if (detruit) return;
    await tick();
    rendreLeFocus(g);
    if (!oui) return;
    if (enCours !== null || profil !== p || vuLe !== null || !pilotable(serveur)) return;
    piloter(p, serveur.cle, g);
  }

  async function agir(a: ActionServeur) {
    if (estPilotage(a.geste)) return piloterDepuisCarte(a.geste);
    // Le profil et l'état vus à l'appui : c'est en leur nom que le geste part (jamais celui d'un profil ouvert depuis).
    const p = profil;
    if (enCours !== null || !p || vuLe !== null) return;
    const id = serveur.demande?.id ?? null;
    // Le focus n'est rendu que s'il était dans cette carte (jamais repris à un autre endroit choisi entre-temps).
    const avaitLeFocus = !!(document.activeElement && article?.contains(document.activeElement));
    let motif: string | null = null;
    if (a.geste === 'refuser') {
      motif = await motifDuRefusDemande();
      if (detruit) return;
      await tick();
      rendreLeFocus(a.geste);
      if (motif === null) return;
      // Pendant la fenêtre : un autre appui a pu partir, le profil changer, l'état devenir ancien, la demande partir.
      if (enCours !== null || profil !== p || vuLe !== null || (serveur.demande?.id ?? null) !== id) return;
    }
    if (a.geste !== 'demander' && id === null) return;
    enCours = a.geste;
    let demarrage = false;
    try {
      const r: ResultatDemande | ResultatGeste =
        a.geste === 'demander' ? await api.serveurDemander(p, serveur.cle) : await api.serveurDemandeGeste(p, id!, a.geste, motif || null);
      if (detruit) return;
      demarrage = demarrageLance(a.geste, r);
      const m = messageApresGeste(a.geste, r);
      // « Demande refusée » n'est pas un échec : un ton neutre (jamais deviné depuis le mot « refus »).
      toast(m, m.startsWith('✅') ? 'ok' : 'neutre');
    } catch (e) {
      if (detruit) return;
      if (estErreurCoeur(e) && e.sorte === 'perimee') {
        // Le profil a changé : rien à dire, la liste se relit (et se vide).
      } else if (estErreurCoeur(e) && e.sorte === 'jeton_refuse') {
        enCours = null;
        jetonRefuse(e.motif);
        return;
      } else {
        toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
      }
    }
    if (detruit) return;
    // La garde tient jusqu'à la fin de la relecture : entre la réponse et la liste relue, les boutons montrent encore
    // l'état d'AVANT (un 2e appui renverrait le geste). Jamais plus de 15 s (la carte ne reste pas bloquée).
    let minuteur: ReturnType<typeof setTimeout> | undefined;
    await Promise.race([Promise.resolve(relire({ demarrage })), new Promise<void>((r) => (minuteur = setTimeout(r, ATTENTE_RELECTURE_MS)))]);
    clearTimeout(minuteur);
    if (detruit) return;
    enCours = null;
    await tick();
    const actif = document.activeElement;
    const perdu = !actif || actif === document.body || actif === document.documentElement;
    if (!detruit && (avaitLeFocus || perdu) && !(actif && article?.contains(actif))) rendreLeFocus(a.geste);
  }

  let motDePasseVisible = $state(false);
  let imageEnEchec = $state(false);
  let codeAdresse = $state<HTMLElement | null>(null);
  let codeMotDePasse = $state<HTMLElement | null>(null);
  // Pendant un pilotage, la liste sert encore l'état d'AVANT : la pastille dit le geste (même si une relecture rate).
  const statut = $derived(pilotage ? statutPendantGeste(pilotage) : statutAffiche(serveur.statut, vuLe));
  const depuis = $derived(vuLe === null && !pilotage ? depuisTexte(serveur.depuis, maintenant) : '');
  const joueurs = $derived(joueursTexte(serveur.joueurs));
  const noms = $derived(nomsTexte(serveur.joueurs));
  const demande = $derived(demandeTexte(serveur.demande));
  const derniere = $derived(derniereDemandeTexte(serveur, vuLe));
  const image = $derived(imageEnEchec ? null : adresseImageServeur(serveur, canape ? 800 : 600));
  // Une autre image servie (relecture) : on la réessaie.
  $effect(() => {
    void serveur.image;
    void serveur.image_empreinte;
    imageEnEchec = false;
  });

  /** Copie (jamais journalisée, jamais répétée dans le message). Si rien ne marche : le texte est montré et sélectionné,
   * pour le copier à la main. */
  async function copierTexte(texte: string, quoi: 'adresse' | 'mot_de_passe') {
    if (await copier(texte)) {
      toast('✅ Copié');
      return;
    }
    if (quoi === 'mot_de_passe') motDePasseVisible = true;
    await tick();
    const el = quoi === 'adresse' ? codeAdresse : codeMotDePasse;
    if (el) globalThis.getSelection?.()?.selectAllChildren(el);
    toast('⚠ Copie impossible : sélectionne le texte et copie-le à la main.', 'alerte');
  }
</script>

<!-- Au canapé, la carte elle-même est atteinte par la croix (une carte sans bouton resterait sinon inatteignable) ; au
     bureau, `tabindex="-1"` : hors de la tabulation, mais focalisable par le code (quand un bouton disparaît). -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<article bind:this={article} class="cx-card serveur" class:canape data-cle={serveur.cle} aria-label={serveur.nom} tabindex={canape ? 0 : -1}>
  <div class="visuel">
    {#if image}
      <img src={image} alt="" onerror={() => (imageEnEchec = true)} />
    {:else}
      <div class="bandeau" aria-hidden="true">{serveur.jeu_nom || serveur.nom}</div>
    {/if}
  </div>
  <div class="corps">
    <header>
      <h2>{serveur.nom}</h2>
      {#if serveur.jeu_nom && serveur.jeu_nom !== serveur.nom}<span class="jeu muted">{serveur.jeu_nom}</span>{/if}
    </header>
    <p class="etat">
      <!-- Seule la pastille est annoncée (« Il s'arrête… ») : jamais « depuis N min » à chaque relevé. -->
      <span class="tag {statut.ton}" aria-live="polite">{statut.texte}</span>
      {#if depuis}<span class="muted">{depuis}</span>{/if}
    </p>
    {#if bloc}
      <!-- SV4 : « 🎮 Pour jouer », à part de la rangée du serveur. Jamais `disabled` (la manette doit l'atteindre). -->
      <section class="jouer" aria-label="Pour jouer" bind:this={blocJeu}>
        <h3>🎮 Pour jouer</h3>
        <!-- SV7 : la ligne peut en porter deux (rangé hors de Frogtend + nouvelle version) : sauts de ligne gardés. -->
        {#if bloc.ligne}<p class="ligne-bloc">{bloc.ligne}</p>{/if}
        {#if bloc.boutons.length}
          <div class="actions">
            {#each bloc.boutons as b (b.geste)}
              <button
                class="btn"
                class:primary={b.primaire}
                data-geste-jeu={b.geste}
                aria-disabled={b.inactif || gesteJeuEnCours ? 'true' : undefined}
                aria-busy={gesteJeuEnCours && !b.inactif ? 'true' : undefined}
                onclick={() => agirJeu(b)}
              >
                {gesteJeuEnCours && !b.inactif ? LIBELLE_UN_INSTANT : b.libelle}
              </button>
            {/each}
          </div>
        {/if}
      </section>
    {/if}
    {#if actions.actions.length}
      <div class="actions" bind:this={rangee}>
        {#each actions.actions as a (a.geste)}
          <button
            class="btn"
            class:primary={a.primaire}
            class:danger={a.danger}
            data-geste={a.geste}
            aria-disabled={enCours !== null ? 'true' : undefined}
            aria-busy={enCours === a.geste ? 'true' : undefined}
            onclick={() => agir(a)}
          >
            {enCours === a.geste ? LIBELLE_ENVOI : a.libelle}
          </button>
        {/each}
      </div>
    {:else if actions.horsLigne}
      <p class="muted">{ACTION_HORS_LIGNE}</p>
    {/if}
    {#if joueurs}<p class="joueurs">{joueurs}</p>{/if}
    {#if noms}<p class="noms">{noms}</p>{/if}
    {#if demande}<p class="demande">{demande}</p>{/if}
    {#if derniere}<p class="derniere">{derniere}</p>{/if}
    {#if serveur.description}<p class="muted">{serveur.description}</p>{/if}
    {#if serveur.motd}<p class="message muted">« {serveur.motd} »</p>{/if}

    {#if serveur.adresse}
      <div class="ligne">
        <span class="libelle">Adresse :</span>
        <code class="valeur" bind:this={codeAdresse}>{serveur.adresse}</code>
        {#if !canape}<button class="btn" onclick={() => copierTexte(serveur.adresse!, 'adresse')}>📋 Copier l’adresse</button>{/if}
      </div>
    {/if}
    {#if serveur.mot_de_passe}
      <div class="ligne">
        <span class="libelle">Mot de passe :</span>
        <code class="valeur" bind:this={codeMotDePasse}>{motDePasseVisible ? serveur.mot_de_passe : '••••••'}</code>
        <button class="btn" aria-pressed={motDePasseVisible} onclick={() => (motDePasseVisible = !motDePasseVisible)}>
          {motDePasseVisible ? '🙈 Cacher' : '👁 Afficher'}
        </button>
        {#if !canape}<button class="btn" onclick={() => copierTexte(serveur.mot_de_passe!, 'mot_de_passe')}>📋 Copier</button>{/if}
      </div>
    {:else if serveur.a_mot_de_passe}
      <!-- Hors ligne : le mot de passe n'est jamais gardé sur ce PC. -->
      <p class="ligne"><span class="libelle">Mot de passe :</span> <span class="muted">visible quand Firehouse répond</span></p>
    {/if}

    {#if serveur.caracteristiques.length}
      <details>
        <!-- Au canapé, le résumé doit être atteint par la croix (la navigation suit les éléments focalisables). -->
        <summary tabindex="0">Caractéristiques</summary>
        <dl class="cx-kv">
          {#each serveur.caracteristiques as [libelle, valeur], i (i)}
            <dt>{libelle}</dt>
            <dd title={valeur}>{valeur}</dd>
          {/each}
        </dl>
      </details>
    {/if}
  </div>
</article>

<style>
  .serveur {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .visuel {
    height: calc(120 * var(--u));
    flex: none;
    background: var(--bg);
  }
  .visuel img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  /* Sans image : un fond plein et une bordure d'accent (le contraste du texte est celui du thème, garanti). */
  .bandeau {
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0 calc(16 * var(--u));
    box-sizing: border-box;
    text-align: center;
    font-size: calc(22 * var(--u));
    font-weight: 700;
    color: var(--ink);
    background: var(--bg2);
    border-bottom: calc(3 * var(--u)) solid var(--accent);
    overflow: hidden;
  }
  .corps {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(12 * var(--u)) calc(14 * var(--u)) calc(14 * var(--u));
  }
  header {
    display: flex;
    align-items: baseline;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  h2 {
    margin: 0;
    font-size: calc(17 * var(--u));
  }
  p {
    margin: 0;
  }
  .etat {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .jouer {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(8 * var(--u)) 0;
    border-top: 1px solid var(--line);
    border-bottom: 1px solid var(--line);
  }
  .jouer h3 {
    margin: 0;
    font-size: calc(14 * var(--u));
    color: var(--dim);
  }
  .ligne-bloc {
    white-space: pre-line;
  }
  .canape .jouer h3 {
    font-size: calc(18 * var(--u));
  }
  .actions,
  .ligne {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .libelle {
    color: var(--dim);
  }
  .valeur {
    font-family: var(--mono);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: calc(6 * var(--u));
    padding: calc(2 * var(--u)) calc(6 * var(--u));
    user-select: all;
    overflow-wrap: anywhere;
  }
  /* Au canapé : l'adresse et le mot de passe se lisent de loin (rien à copier). */
  .canape .visuel {
    height: calc(150 * var(--u));
  }
  .canape .valeur {
    font-size: calc(22 * var(--u));
  }
  .canape h2 {
    font-size: calc(22 * var(--u));
  }
</style>
