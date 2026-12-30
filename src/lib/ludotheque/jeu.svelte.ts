// Les actions sur un jeu du PC : l'installer, choisir ce qui le lance, y jouer, régler l'émulateur de son système,
// mettre ses parties à l'abri, le retirer du PC. Chaque action qui touche au disque est expliquée et acceptée d'abord.

import { listen } from '@tauri-apps/api/event';
import { goto } from '$app/navigation';
import { isTauri } from '@tauri-apps/api/core';
import { api, duree, estErreurCoeur, taille, type ApercuNuage, type Candidat, type JeuPc, type EmulateurRecommande, type ModInstalle, type PatchsPs3, type PropositionsLancement, type ReglagesConseilles, type VerificationFiger } from '$lib/api';
import { accord, attendreTouche, choisir, confirmer, fermerToast, informer, majProgres, optionsLancement, reglagesConseilles as fenetreReglages, toast, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { detailOptions, elementsOptionsLiees, entreeOptionsVisible, phraseAntiTricheOption, phraseAvisOptions, proposables } from './optionsLancement';
import { detailReglages, entreeReglagesVisible } from './reglagesConseilles';
import { dossierDe, messageConfirmation } from '$lib/decompression/decompression';
import { motifDuRefus } from '$lib/dialogues/messages';
import { completerRetroArch, installerFirmwareSwitch, installerFirmwareVita, poserBios, reglerEmulateur } from '$lib/emulateurs/assistant.svelte';
import { avecConseil, biosADireOuPoser, biosPour, biosRetroArch, changementDeConseil, estConseille, firmwareSwitchServi, poidsBios, questionFirmwareSwitch, questionFirmwareVita } from '$lib/emulateurs/pret';
import { preparationEnCours, preparerPourJouer } from '$lib/emulateurs/pret.svelte';
import { emulateurSeul, emulateursOuvrables, ouvrirSeul, suivreEmulateurSeul } from '$lib/emulateurs/seul.svelte';
import { boutonSeulMontre, lancementImpossibleSelon, libelleSeul, raisonDAttente, refusDeJouer } from '$lib/emulateurs/seul';
import { partieServeurEnCours, raisonPendantPartieServeur, refusPendantPartieServeur, suivrePartieServeur } from '$lib/serveurs/partie-serveur.svelte';
import { libelleValeur, REGLAGES_IMAGE, reglagesMontres } from '$lib/emulateurs/imagePs3';
import { detailPatch, nomDuPatch, remarqueDuPatch, titreDuJeu } from '$lib/emulateurs/patchsPs3';
import { adresseWeb, avertissements, fichierInstallable, pageNexus, raisonSansClic, type ModJeu } from '$lib/mods/mods';
import { ouvrirSurNexus } from '$lib/mods/nexus.svelte';
import { avecProgres } from '$lib/mods/progres.svelte';
import { accordModSteam, surEvenementCheatEngine } from '$lib/mods/cheatengine';
import { groupeDe, libelleCopie } from '$lib/boutiques/copies';
import { nomPlateforme } from '$lib/boutiques/galaxy.svelte';
import { messageLancementBoutique, messageSecoursGalaxy, nomBoutique as nomDeBoutique } from '$lib/boutiques/jeu-boutique';
import { ouvrirPageWeb } from '$lib/web';
import { estRetroArch, normaliser, pourLeJeu } from '$lib/emulateurs/choix';
import { etat, reglerPc, reglerProfil } from '$lib/etat.svelte';
import { choixImagesParSeconde, type CommandesJeu } from '$lib/reglages/reglages';
import { GENRES_MANETTE, libelleCommandes } from './commandes';
import { apresUnePartie, attendreAbrisFinis, sauvegarde, suivreAbrisFinis } from '$lib/sauvegarde.svelte';
import { ludo, rechargerListe, rechargerPlateformes } from './ludotheque.svelte';
import { debitConnu, mettreDansLaLudotheque, rechargerJeuxDuPc, tele } from './telechargements.svelte';
import { aCartes, choixDeCartes } from './cartes';
import { estCourante, libelleVersion, nomDuFichier } from './versions';
import { plusRecente } from '$lib/emulateurs/versions';
import { libellePleinEcran, TOUCHES_PLEIN_ECRAN } from './plein-ecran';
import { BOUTONS, detailTouche, libelleClavier, memes, nettoyer, PREREGLAGES, toucheDepuisEvenement, TOUCHES, type Correspondance } from './clavier';
import { auCanape, seulementAuBureau } from '$lib/taodbox/canape';
import { messageModsEnRoute, refusModsEnRoute } from '$lib/contenus/mods';
import { nombreDeModsSwitch, nombreDeModsVu } from '$lib/contenus/pageMods';
import { boutiqueAccepteLesMods, ligneGardeDeCote } from '$lib/mods/modsPc';
import { adresseTrichesEtMods, detailTrichesEtMods, retenirRetourTriches, sorteTM } from '$lib/mods/pageTriches';
import { ligneAntiTriche, ligneLanceur, lireLanceur, outilsARetirerEnsemble, questionRetraitConfie, questionRetraitOutils, texteGesteRetraitConfie, texteLignesAbsentes, texteReglagesLaisses, texteRetraitConfie } from '$lib/mods/modsNexus';
import { outilPcRetirable, retirerOutilPc } from '$lib/mods/outilsPc';
import { nomAffiche } from './ludotheque.svelte';
import { EFFETS_IMAGE, libelleEffet } from './effetsImage';
import { proposerCopieAvantMod } from '$lib/mods/copieAvantMod';
import { blocVortexVisible } from '$lib/mods/vortex';
import { aDesEmplacements } from '$lib/parties/parties';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { direEvenementTrainer, preparerTrainer } from '$lib/mods/trainer.svelte';
import { choisirOuDefaire, OPTION_REFAIRE, refaire, refaireAVerifier } from './refaireInstallation';
import { commencerAttenteBoutique, direRefusDeJouer, surAttenteBoutique, type EvenementAttente } from './attente-boutique';

/** `affichee` : la fenêtre du jeu en cours est apparue (l'écran de lancement se cache, lot 4c). */
export const partie = $state<{ enJeu: number | null; installation: number | null; lancement: number | null; affichee: boolean; relance: boolean }>({
  enJeu: null,
  installation: null,
  lancement: null,
  affichee: true,
  /** « Relancer » en cours (✅ Seb 15/11) : le jeu se ferme puis repart ; l'écran de lancement reste. */
  relance: false,
});

/** Le dernier lancement, tel qu'il est parti (carte e-Reader choisie comprise) : « Relancer » le refait à l'identique,
 * sans reposer de question. */
let dernierLancement: { id: number; emulateur?: string; version?: string; carte?: number } | null = null;

/** Le début de la partie relancée a-t-il été vu ? */
let relanceDemarree = false;

/** Relance le jeu qui vient de se fermer à la demande de la personne (menu ▸ Relancer). */
async function relancer(id: number) {
  const l = dernierLancement;
  partie.relance = true;
  relanceDemarree = false;
  try {
    await rechargerJeuxDuPc();
    if (!l || l.id !== id) throw new Error('lancement inconnu');
    // Un jeu Jaguar à triche cochée : le rappel AVANT, le temps de le lire (comme à ▶ Jouer).
    if (await api.bigpemuTrichesCochees(id).catch(() => false)) {
      toast('🎯 Triches cochées : au démarrage, une petite fenêtre en anglais s’affiche. Attends quelques secondes, puis appuie sur A, puis sur B : le jeu démarre avec tes triches.', 'neutre');
      await new Promise((r) => setTimeout(r, 3000));
    }
    await jouer(l.id, l.emulateur, l.version, l.carte);
  } catch {
    // Le lancement inconnu (Frogtend redémarré entre-temps) : dit juste dessous.
    toast('Le jeu n’a pas pu repartir : relance-le avec ▶ Jouer.', 'erreur');
  } finally {
    // Le début de la partie arrive par un événement, parfois juste après le retour du lancement.
    if (!relanceDemarree) await new Promise((r) => setTimeout(r, 2000));
    partie.relance = false;
    // Pas reparti (refus, question à laquelle la personne a dit non, erreur déjà dite par le lancement) : la partie
    // est finie pour de bon, et la sauvegarde automatique a lieu.
    if (!relanceDemarree) {
      await api.menuJeuOublierRechargement().catch(() => {});
      if (partie.enJeu === id) partie.enJeu = null;
      await apresUnePartie();
    }
  }
}

/** L'écran de lancement est montré : la page dessous est inerte (lot 4c). */
export const attenteLancement = $state({ montre: false });

let ecoute: (() => void) | null = null;

/** Écoute les débuts et fins de partie (une seule fois). */
export async function suivreParties() {
  if (ecoute || !isTauri()) return;
  // L'émulateur ouvert seul : son ouverture et sa fermeture, à part des parties.
  await suivreEmulateurSeul();
  // SV5 : la partie d'un serveur (Minecraft lancé en place), à part des parties et des émulateurs.
  await suivrePartieServeur();
  // Un jeu en administrateur ne reçoit pas les touches de la manette : le dire (une fois par partie).
  await listen<{ message: string }>('clavier', (e) => toast(`🕹 ${e.payload.message}.`, 'alerte'));
  // Lot C4c-1 : un jeu GOG lancé par GOG Galaxy en secours (dit dès le lancement, avant l'attente du jeu).
  await listen<{ jeu: number }>('lancement-galaxy', () => toast(messageSecoursGalaxy(auCanape()), 'alerte'));
  // Attente des boutiques (30/11) : la boutique prépare le jeu (fenêtre « ⏳ … » avec « Arrêter d'attendre »).
  await listen<EvenementAttente>('attente-boutique', (e) => surAttenteBoutique(e.payload));
  // « Garder » l'effet choisi dans le menu en jeu (lot 2) : c'est cette fenêtre qui tient les réglages du profil.
  await listen<{ jeu: number; plateforme: string; effet: string; pour: 'jeu' | 'console' }>('menu-effet-garder', async (e) => {
    const { jeu, plateforme, effet, pour } = e.payload;
    const jeux = { ...etat.profil.image.jeux };
    const consoles = { ...etat.profil.image.consoles };
    if (pour === 'jeu') jeux[String(jeu)] = effet;
    else {
      delete jeux[String(jeu)];
      if (effet === 'aucun') delete consoles[plateforme];
      else consoles[plateforme] = effet;
    }
    await reglerProfil('image', { jeux, consoles });
  });
  // Le compteur d'images par seconde changé dans le menu en jeu : le choix de la personne pour tous ses jeux (✅ Seb 08/11).
  await listen<{ affiche: boolean }>('menu-fps-garder', async (e) => {
    await reglerProfil('imagesParSeconde', e.payload.affiche ? 'affichees' : 'cachees');
  });
  // M5a : le trainer de la partie (lancé, autorisation refusée par Windows, resté ouvert…) : le dire.
  await listen<{ jeu: number; etat: string; message: string | null }>('trainer', (e) => direEvenementTrainer(e.payload));
  // Le Cheat Engine branché par Frogtend est resté ouvert après la partie (jamais tué) : une fenêtre maison pour le
  // fermer (souris ou manette).
  await listen<{ jeu: number; etat: string; message: string | null }>('cheatengine', (e) => void surEvenementCheatEngine(e.payload));
  // L'effet d'image n'a pas pu être appliqué (le jeu s'est lancé sans) : le dire.
  await listen<{ jeu: number; message: string }>('effet-image', (e) => {
    const titre = tele.jeux[e.payload.jeu]?.titre ?? 'le jeu';
    toast(`🖼 « ${titre} » se lance sans effet d’image : ${e.payload.message}.`, 'alerte');
  });
  // ZR1-d/e : une option de lancement écartée (pas sûre), le fichier abîmé, ou des options non appliquées (voie sans
  // option, partie déjà lancée), dits une fois le jeu parti : une phrase COURTE (relecture du 18/12 : le jeu recouvre
  // vite le toast), redite au retour de la partie. Le cœur n'envoie qu'un mot fixe (jamais la valeur d'une option).
  await listen<{ jeu: number; avis: string }>('options-lancement', (e) => direAvisOptions(e.payload.jeu, e.payload.avis));
  // Le plein écran au lancement n'a pas pu être appliqué : le dire, avec la piste (l'autre façon).
  await listen<{ jeu: number; message: string }>('plein-ecran', (e) => {
    const titre = tele.jeux[e.payload.jeu]?.titre ?? 'le jeu';
    toast(`🖥 Frogtend n’a pas pu mettre « ${titre} » en plein écran (${e.payload.message}). Essaie l’autre façon dans ⚙ Gérer le jeu ▸ Plein écran.`, 'alerte');
  });
  // La fenêtre du jeu est apparue (ou la partie a fini, ou 3 minutes) : l'écran de lancement se cache.
  await listen<{ jeu: number }>('partie-affichee', (e) => {
    if (e.payload.jeu === partie.enJeu) partie.affichee = true;
  });
  // Les captures de la partie, rangées dans le dossier général (✅ Seb 04/11).
  await listen<{ jeu: number; nombre: number }>('captures-rangees', (e) => {
    const n = e.payload.nombre;
    toast(`📷 ${n} capture${n > 1 ? 's' : ''} d’écran rangée${n > 1 ? 's' : ''} dans ton dossier des captures.`, 'ok');
  });
  // Un émulateur resté figé a dû être arrêté de force : pas de relancement automatique.
  await listen('menu-relance-annulee', () => {
    toast('⚠ L’émulateur restait figé : Frogtend l’a fermé. Relance le jeu toi-même avec ▶ Jouer.', 'alerte');
  });
  // Lot S4 : la fin de l'abri automatique d'après une partie, écoutée AVANT les fins de partie (jamais perdue).
  await suivreAbrisFinis();
  ecoute = await listen<{ sorte: 'debut' | 'fin'; jeu: number; secondes?: number; carte_cedee?: boolean; relancer?: boolean; abri_apres?: boolean }>('partie', async (e) => {
    // Lot S4 : la sauvegarde se met en pause pendant la partie (et le dit).
    sauvegarde.partieEnCours = e.payload.sorte === 'debut';
    if (e.payload.sorte === 'debut') {
      partie.affichee = false;
      partie.enJeu = e.payload.jeu;
      const relance = partie.relance;
      relanceDemarree = true;
      if (e.payload.carte_cedee && !relance) toast('🎮 Session de jeu annoncée à Firehouse.', 'ok');
    } else if (e.payload.relancer) {
      // « Relancer » : l'écran de lancement reste (la page dessous inerte), pas de « Partie terminée » ni de sauvegarde
      // automatique entre les deux (elle aura lieu à la vraie fin).
      partie.affichee = false;
      void relancer(e.payload.jeu);
    } else {
      partie.enJeu = null;
      // Lot S4 : l'abri des parties qui suit (jeu PC) est attendu dès maintenant, avant toute attente (l'événement
      // de sa fin peut arriver très vite) ; la sauvegarde automatique part après lui.
      const abriApres = !!e.payload.abri_apres;
      const attente = abriApres ? attendreAbrisFinis(etat.profilOuvert?.id ?? '', e.payload.jeu) : undefined;
      const titre = tele.jeux[e.payload.jeu]?.titre ?? 'le jeu';
      toast(`🏁 Partie de « ${titre} » terminée (${duree(e.payload.secondes ?? 0)}).`);
      redireAvisOptions(e.payload.jeu);
      await rechargerJeuxDuPc();
      await apresUnePartie({ jeu: e.payload.jeu, abriApres, attente });
    }
  });
}

/** Choisir un fichier ou un dossier avec l'explorateur de Windows, ouvert par le cœur (qui retient le choix). */
async function parcourir(options: { dossier?: boolean; titre: string; extensions?: string[] }): Promise<string | null> {
  if (!isTauri()) return null;
  // L'explorateur de Windows se pilote à la souris : jamais ouvert en Taodbox.
  if (await seulementAuBureau(`Choisir « ${options.titre} »`)) return null;
  return api.parcourir(options);
}

async function apresChangement() {
  await rechargerJeuxDuPc();
  if (ludo.espace === 'ludotheque') {
    await rechargerPlateformes();
    await rechargerListe();
  }
}

/** Installer un jeu téléchargé : on explique ce qui va se passer (et ses notes), puis on attend l'accord. */
export async function installer(id: number): Promise<boolean> {
  let p;
  try {
    p = await api.preparerInstallation(id);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
  const notes = p.notes ? `\n\n📝 Notes de cette version :\n${p.notes}` : '';
  let automatique = true;

  if (p.methode.sorte === 'installeur') {
    const c = await choisir(
      `📦 Installer « ${p.titre} »`,
      [
        { valeur: 'auto', libelle: '⚙ Installation automatique (conseillée)', detail: `dans ${p.destination}` },
        // L'installeur de Windows se pilote à la souris : pas en Taodbox.
        ...(auCanape() ? [] : [{ valeur: 'guidee', libelle: '🧭 Installation guidée', detail: 'l’installeur s’ouvre, tu choisis toi-même' }]),
      ],
      `L’installeur (${p.methode.format === 'inno' ? 'Inno Setup' : 'NSIS'}) peut demander l’accord de Windows (droits administrateur).${notes}`,
    );
    if (!c) return false;
    automatique = c === 'auto';
  } else if (p.methode.sorte === 'installeur_guide') {
    if (await seulementAuBureau(`L’installeur de « ${p.titre} »`)) return false;
    const oui = await confirmer(`📦 Installer « ${p.titre} »`, {
      message: `L’installeur du jeu va s’ouvrir. Quand il demande où installer, choisis ce dossier :\n${p.destination}\n\nIl peut demander l’accord de Windows (droits administrateur).${notes}`,
      libelleValider: '📦 Ouvrir l’installeur',
    });
    if (!oui) return false;
  } else if (p.methode.sorte === 'archive') {
    const oui = await confirmer(`📦 Installer « ${p.titre} »`, {
      message: `L’archive va être décompressée dans :\n${p.destination}${notes}`,
      libelleValider: '📦 Installer',
    });
    if (!oui) return false;
  }
  // « aucune » : rien n'est écrit (ROM, image disque, jeu déjà prêt) ; on retient seulement comment le lancer.

  partie.installation = id;
  // Le programme est-il déjà choisi (jeu PC en archive : Firehouse dit lequel lancer, contrat 1.23) ?
  let lanceurDonne = false;
  try {
    // Lot S3 : une réinstallation met d'abord les parties à l'abri ; si c'est impossible, la personne choisit
    // (réessayer, OneDrive, continuer sans abri, annuler) — `undefined` : annulé, rien n'a été installé.
    const reinstallation = !!tele.jeux[id]?.installation;
    // L'abri à part d'abord (« 🛟 Tes parties d'abord… »), puis l'installation et son message (une seule fois).
    const avant = { jeuPc: reinstallation && aDesEmplacements(tele.jeux[id]?.plateforme) };
    let dit = false;
    const fait =
      p.methode.sorte === 'archive'
        ? // Un jeu en archive : la décompression montre son avancement (un gros jeu prend des minutes).
          await avecAbriAvant(id, 'avant_reinstallation', () => avecProgres(`📦 Installation de « ${p.titre} »`, false, (suivi) => api.installer(id, automatique, suivi)), avant)
        : await avecAbriAvant(
            id,
            'avant_reinstallation',
            () => {
              if (p.methode.sorte !== 'aucune' && !dit) toast(`📦 Installation de « ${p.titre} »… (ça peut prendre quelques minutes)`);
              dit = true;
              return api.installer(id, automatique);
            },
            avant,
          );
    if (fait === undefined) {
      partie.installation = null;
      return false;
    }
    lanceurDonne = !!fait?.lanceur;
  } catch (e) {
    partie.installation = null;
    if (estErreurCoeur(e) && e.motif.includes("rien n'est dans")) {
      // Installé ailleurs : la personne indique où (avec l'explorateur de Windows : pas en Taodbox).
      if (await seulementAuBureau(`Montrer où « ${p.titre} » a été installé`)) return false;
      const d = await confirmer('📂 Où le jeu a-t-il été installé ?', {
        message: `${e.motif}\n\nChoisis le dossier où l’installeur a mis le jeu.`,
        libelleValider: '📂 Choisir le dossier',
      });
      if (!d) return false;
      const dossier = await parcourir({ dossier: true, titre: 'Dossier du jeu installé' });
      if (!dossier) return false;
      try {
        await api.installeAilleurs(id, dossier);
      } catch (e2) {
        toast(`Refusé : ${motifDuRefus(e2)}`, 'erreur');
        return false;
      }
    } else {
      toast(`Échec de l’installation : ${motifDuRefus(e)}`, 'erreur');
      return false;
    }
  }
  partie.installation = null;
  await apresChangement();
  if (p.nature === 'rom' || p.nature === 'image_disque') {
    const plateforme = tele.jeux[id]?.plateforme;
    // Un jeu Switch servi avec ses mises à jour et DLC (contrat 1.23) : Eden ne les lit qu'après un oui, dans le bloc
    // « 📦 » de sa fiche (rien n'est écrit chez Eden sans lui).
    const avecContenus = plateforme === 'Nintendo Switch' && (tele.jeux[id]?.fichiers.length ?? 0) > 1;
    toast(
      `✅ « ${p.titre} » est prêt : il se lance par l’émulateur de son système.${avecContenus ? ' Ses mises à jour et DLC sont dans le bloc « 📦 » de sa fiche : un clic pour qu’Eden les lise.' : ''}`,
    );
    // Sa console n'a pas encore d'émulateur : le proposer tout de suite (un seul accord).
    if (plateforme) await preparerPourJouer(plateforme, 1);
    return true;
  }
  if (lanceurDonne) {
    toast(`✅ « ${p.titre} » est installé et prêt à jouer.`);
    return true;
  }
  toast(`✅ « ${p.titre} » est installé. Reste à choisir ce qui le lance.`);
  // 0.229.1 : sans lanceur choisi (« Annuler », Taodbox), l'installation tout juste notée est défaite — rien n'est
  // effacé, et « 📦 Installer » revient (sinon le jeu restait « installé » sans rien pour le lancer).
  return choisirOuDefaire(id, { choisirLanceur, installationDe: (x) => tele.jeux[x]?.installation, annuler: (x) => defaireLaNote(x, p.titre) });
}

/** Défait la note d'installation (le cœur refuse si elle a déjà mis le jeu en place) ; ses fichiers ne bougent pas. */
async function defaireLaNote(id: number, titre: string) {
  try {
    await api.installationAnnuler(id);
  } catch (e) {
    // Refusé (des parties posées dans le jeu dont l'abri a échoué…) : rien n'a changé, et la personne le sait.
    toast(`L’installation de « ${titre} » reste notée : ${motifDuRefus(e)}`, 'erreur');
    return;
  }
  await apresChangement();
  toast(`« ${titre} » n’est pas installé : rien n’a été effacé, « 📦 Installer » reste possible.`);
}

/** Choisir ce qui lance le jeu : les candidats trouvés dans son dossier, ou un autre programme. */
export async function choisirLanceur(id: number): Promise<boolean> {
  let candidats: Candidat[] = [];
  try {
    candidats = await api.candidatsLancement(id);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
  const titre = tele.jeux[id]?.titre ?? 'ce jeu';
  // En Taodbox, « un autre programme » ouvrirait l'explorateur de Windows : seulement les candidats trouvés.
  if (auCanape() && !candidats.length) {
    await seulementAuBureau(`Choisir ce qui lance « ${titre} »`);
    return false;
  }
  const c = await choisir<Candidat | 'autre'>(
    `🎯 Qu’est-ce qui lance « ${titre} » ?`,
    [
      ...candidats.slice(0, 8).map((c, i) => ({
        valeur: c as Candidat | 'autre',
        libelle: `${i === 0 ? '⭐ ' : ''}${c.relatif}`,
        detail: i === 0 ? 'le plus probable' : undefined,
      })),
      ...(auCanape() ? [] : [{ valeur: 'autre' as const, libelle: '📂 Un autre programme…', detail: 'le choisir avec l’explorateur' }]),
    ],
    'Frogtend retiendra ce choix. Les notes de la version disent souvent quoi lancer.',
  );
  if (!c) return false;
  let lanceur = c === 'autre' ? null : c.lanceur;
  if (c === 'autre') {
    const programme = await parcourir({ titre: 'Programme qui lance le jeu', extensions: ['exe', 'bat', 'cmd', 'lnk'] });
    if (!programme) return false;
    const dossier = programme.replace(/[\\/][^\\/]+$/, '');
    const bas = programme.toLowerCase();
    lanceur = bas.endsWith('.bat') || bas.endsWith('.cmd')
      ? { programme: 'cmd.exe', arguments: ['/C', programme], dossier }
      : bas.endsWith('.lnk')
        ? { programme: 'explorer.exe', arguments: [programme], dossier }
        : { programme, arguments: [], dossier };
  }
  try {
    await api.choisirLanceur(id, lanceur!);
    await rechargerJeuxDuPc();
    toast('Enregistré.');
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}

/** Les consoles dont le conseil a déjà été regardé pendant cette séance (une seule question par console ; un échec
 * hors ligne n'est retenté qu'à la séance suivante). */
const conseilsVus = new Set<string>();

/** ZR1-f1 : le menu ⚙ Gérer attend les options proposées par Firehouse au plus ce temps (sinon, l'entrée suit les
 * règles d'avant ; la fenêtre des options, elle, les relit). */
const DELAI_PROPOSITIONS_MS = 2000;

/** Une réponse attendue au plus `ms` : sinon `null` (le jeu ne doit jamais attendre le réseau pour démarrer). */
function auPlus<T>(ms: number, p: Promise<T>): Promise<T | null> {
  // Relecture M5 : la minuterie est annulée dès que la réponse gagne (rien ne traîne derrière).
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  const delai = new Promise<null>((r) => (minuterie = setTimeout(() => r(null), ms)));
  return Promise.race([p.catch(() => null), delai]).finally(() => clearTimeout(minuterie));
}

/** Relecture (délai de ⚙ Gérer) : les jeux dont les options proposées n'ont pas répondu à temps pendant cette séance,
 * comme `conseilsVus` : ⚙ Gérer ne les redemande plus (un réseau muet ne coûte pas 2 s à chaque ouverture). La fenêtre
 * des options, elle, les relit toujours (bornée), et une réponse efface la marque. Clé : profil + jeu (relecture ZR2 :
 * l'échec d'un profil ne vaut pas pour un autre, qui a son propre jeton). */
const propositionsMuettes = new Set<string>();
/** ZR2 : de même pour les réglages conseillés (Firehouse muet pour ce profil et ce jeu : seulement les réglages déjà
 * appliqués, lus sur ce PC, sans attendre le réseau). */
const reglagesMuets = new Set<string>();

/** La clé « profil + jeu » des marques de la séance. */
function cleMuette(id: number): string {
  return `${etat.profilOuvert?.id ?? ''}:${id}`;
}

/** Les options proposées par Firehouse pour ce jeu, attendues au plus `DELAI_PROPOSITIONS_MS` (`null` : pas de réponse
 * à temps, retenu pour la séance). `relire` : redemander même après un échec de la séance. */
async function propositionsBornees(id: number, relire = false): Promise<PropositionsLancement | null> {
  const cle = cleMuette(id);
  if (!relire && propositionsMuettes.has(cle)) return null;
  const p = await auPlus(DELAI_PROPOSITIONS_MS, api.optionsLancementPropositions(id));
  if (p) propositionsMuettes.delete(cle);
  else propositionsMuettes.add(cle);
  return p;
}

/** ZR2 : les réglages conseillés d'un jeu PC, attendus au plus `DELAI_PROPOSITIONS_MS`. Firehouse muet (pas de réponse
 * à temps, ou injoignable selon le cœur) : retenu pour la séance, et les réglages DÉJÀ APPLIQUÉS sont relus sur ce PC
 * seulement (`horsLigne`, sans attendre le réseau) — un réglage appliqué reste toujours visible et retirable. `null` :
 * même cette lecture a échoué (« ? »). `relire` : redemander Firehouse même après un échec de la séance. */
async function reglagesBornes(id: number, relire = false): Promise<ReglagesConseilles | null> {
  const cle = cleMuette(id);
  const ici = () => api.reglagesConseilles(id, true).catch(() => null);
  if (!relire && reglagesMuets.has(cle)) return ici();
  const r = await auPlus(DELAI_PROPOSITIONS_MS, api.reglagesConseilles(id));
  if (r && !r.injoignable) reglagesMuets.delete(cle);
  else reglagesMuets.add(cle);
  return r ?? ici();
}

/** ZR2 : ce que Firehouse propose pour ce jeu PC dans ⚙ Gérer — ses options de lancement (contrat 1.74) ET ses
 * réglages conseillés (contrat 1.76) —, chacun borné À PART (en même temps : le menu n'attend jamais plus de 2 s ; une
 * réponse de l'un n'efface jamais l'échec de l'autre). */
async function firehouseBorne(id: number): Promise<{ options: PropositionsLancement | null; reglages: ReglagesConseilles | null }> {
  const [options, reglages] = await Promise.all([propositionsBornees(id), reglagesBornes(id)]);
  return { options, reglages };
}

/** Pour les tests : oublie les échecs de la séance. */
export function oublierPropositionsMuettes() {
  propositionsMuettes.clear();
  reglagesMuets.clear();
}

/**
 * Le conseil de la maison pour cette console a-t-il changé depuis le réglage de son émulateur (contrat 1.8, `maj_le`) ?
 * Même émulateur : PROPOSER le nouveau réglage (un autre cœur, installé alors) ; autre émulateur : proposer de le
 * préparer (l'actuel reste). Une réponse, même « non », retient la date : la question ne revient pas pour ce conseil.
 * Hors ligne ou réglé à la main : rien.
 */
async function suivreConseil(id: number, plateforme: string | undefined, emulateur?: string) {
  if (!plateforme || conseilsVus.has(plateforme)) return;
  const s = normaliser(etat.pc.emulateurs[plateforme]);
  const e = (emulateur && s.liste.find((x) => x.cle === emulateur)) || pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, plateforme, id);
  if (!e?.conseil) {
    conseilsVus.add(plateforme);
    return;
  }
  // Une réponse qui n'arrive pas à temps (hors ligne, Firehouse lent) : rien n'est décidé, réessayé au lancement suivant
  // (une ligne à réparer ne reste pas en place pour toute la séance).
  const r = await auPlus(3000, api.emulateursRecommandes(plateforme));
  if (!r) return;
  const c = r.conseil ?? null;
  // Le conseillé comme le trouve « Prêt à jouer » (même absent de la liste, ou fork) : sa fiche Frogtend (lue dans le
  // catalogue de Frogtend, sans réseau ; `null` = émulateur que Frogtend ne connaît pas) donne les options de Frogtend
  // (plein écran…), sans lesquelles la ligne paraîtrait toujours changée.
  const rec = c ? avecConseil(r.emulateurs ?? [], c).find((x) => estConseille(x, c)) : undefined;
  const fiche = rec ? await api.emulateurFiche(rec.nom).catch(() => null) : null;
  conseilsVus.add(plateforme);
  if (!c) return;
  const ch = changementDeConseil(e, c, fiche?.ligne ?? '');
  if (!ch) return;
  // La date est retenue sur l'émulateur réglé (même si la maison en conseille un autre) : la question ne revient pas.
  const retenir = async (patch: { ligne?: string; nom?: string }) => {
    const sys = normaliser(etat.pc.emulateurs[plateforme]);
    const liste = sys.liste.map((x) => (x.cle === e.cle ? { ...x, ...patch, conseil: c.maj_le } : x));
    await reglerPc('emulateurs', { ...etat.pc.emulateurs, [plateforme]: { ...sys, liste } });
  };
  if (ch.sorte === 'date') return retenir({});
  // Une ligne doublée par Frogtend lui-même (contrat 1.16, avant l'adaptation) : remise d'aplomb sans question.
  if (ch.sorte === 'reparer') return retenir({ ligne: ch.ligne });
  if (ch.sorte === 'ligne') {
    const poids = poidsBios(c.bios);
    const oui = await confirmer(`🕹 Nouveau réglage conseillé pour ${nomAffiche(plateforme)}`, {
      message: `La maison a mis à jour son conseil pour ${e.nom}${c.coeur ? ` (cœur « ${c.coeur} », quelques Mo, vérifié)` : ''}${biosADireOuPoser(c.bios) && poids ? `, avec ses fichiers système (${taille(poids)})` : ''}.${c.note ? `\n\n${c.note}` : ''}\n\nL’appliquer maintenant ? Sinon, ${e.nom} garde son réglage actuel.`,
      libelleValider: '✅ Appliquer',
    });
    let nom: string | undefined;
    if (oui) {
      // Les fichiers système du conseil (vérifiés), puis le nouveau cœur, AVANT de changer le réglage : sinon rien ne change.
      if (biosADireOuPoser(c.bios)) await poserBios(plateforme, e.programme);
      if (estRetroArch(e.programme)) {
        const n = await completerRetroArch(e.programme, ch.ligne, rec ? biosRetroArch(rec, c) : [], plateforme, e.nom, true);
        if (!n) return;
        nom = n;
      }
    }
    return retenir(oui ? { ligne: ch.ligne, ...(nom ? { nom } : {}) } : {});
  }
  const nom = rec?.nom ?? c.emulateur;
  const oui = await confirmer(`🕹 La maison conseille maintenant ${nom} pour ${nomAffiche(plateforme)}`, {
    message: `Ton émulateur actuel (${e.nom}) reste disponible, et ce jeu se lance avec lui maintenant.${c.note ? `\n\n${c.note}` : ''}\n\nPréparer ${nom} pour plus tard ?`,
    libelleValider: `🕹 Préparer ${nom}`,
  });
  await retenir({});
  if (oui) await reglerEmulateur(plateforme);
}

/**
 * RetroArch ouvre son port de commandes à tout le réseau (RetroArch 1.22.2 : aucun réglage « sur la machine
 * seulement ») : Windows peut demander d'autoriser l'accès réseau. Décision de Seb (16/10) : garder le comportement
 * de RetroArch et PRÉVENIR, une fois par PC, avant le premier jeu RetroArch. Frogtend ne répond jamais à la place.
 */
async function prevenirPareFeu(id: number, plateforme: string | undefined, emulateur?: string) {
  if (etat.pc.avertiPareFeuRetroArch || !plateforme) return;
  const s = normaliser(etat.pc.emulateurs[plateforme]);
  const e = (emulateur && s.liste.find((x) => x.cle === emulateur)) || pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, plateforme, id);
  if (!e || !estRetroArch(e.programme)) return;
  await informer(
    '🛡 Une question de Windows va peut-être s’afficher',
    'Au premier jeu, Windows peut demander : « Voulez-vous autoriser les réseaux publics et privés à accéder à cette application ? » pour RetroArch.\n\nRéponds « Annuler » : Frogtend n’en a pas besoin, tout fonctionne quand même (le menu en jeu compris), et rien n’est ouvert aux autres appareils du réseau.\n\nSi tu joues sur la télé à la manette et ne peux pas y répondre, ce n’est pas grave : le jeu marche quand même, la question attendra sur l’écran du PC.',
  );
  await reglerPc('avertiPareFeuRetroArch', true);
}

/** À l'ouverture de Frogtend ou de Taodbox : le bouton Xbox ouvre la Game Bar de Windows (et ses jeux récents : un
 * appui sur A y a lancé RPCS3 pendant une partie SNES, essai de Seb du 28/10). Demandé UNE fois par PC (✅ Seb 28/10
 * soir « Demander à l'ouverture », même sans manette détectée : la page ne « voit » une manette qu'après un appui sur
 * un de ses boutons) : un réglage de Windows, changé seulement après le oui, réversible. */
let gameBarDemandee = false;

export async function proposerCouperGameBar() {
  // Jamais deux fois (l'effet du profil ouvert peut repasser avant la réponse), jamais pendant une partie (la fenêtre
  // serait derrière le jeu) : la question reviendra à la prochaine ouverture.
  if (etat.pc.questionGameBar || gameBarDemandee || lancementImpossible()) return;
  gameBarDemandee = true;
  const ouvre = await api.gameBarBouton().catch(() => null);
  if (ouvre !== true) return;
  await libererBoutonXbox(() => reglerPc('questionGameBar', true));
}

/** La question (danger : « Annuler » choisi d'office) puis, sur le oui, le réglage de Windows. `apresReponse` est
 * appelé quelle que soit la réponse. Rend vrai si le bouton est libéré. Aussi depuis ⚙ Options ▸ Émulateurs. */
export async function libererBoutonXbox(apresReponse?: () => Promise<unknown>): Promise<boolean> {
  const oui = await confirmer('🎮 Le bouton Xbox ouvre la Game Bar de Windows', {
    message:
      'Pendant une partie, un appui sur le bouton Xbox (le logo au milieu de la manette) ouvre la Game Bar de Windows par-dessus le jeu, et un appui sur A peut y lancer un autre programme.\n\nFrogtend peut couper ce bouton (un réglage de Windows : « Ouvrir la Game Bar avec ce bouton d’une manette »). La Game Bar reste disponible au clavier (touche Windows + G), et tu pourras remettre le bouton dans les paramètres de Windows (Jeux ▸ Game Bar).\n\nSi Steam est installé, ce bouton peut aussi ouvrir Steam : cela se règle dans les paramètres de Steam (rubrique Manette), Frogtend n’y touche pas.',
    libelleValider: '🎮 Couper le bouton',
    // Le focus sur « Annuler » : un A répété au canapé ne change jamais un réglage de Windows sans lecture.
    danger: true,
  });
  await apresReponse?.();
  if (!oui) return false;
  try {
    await api.gameBarBoutonRegler(false);
    toast('✅ Le bouton Xbox n’ouvre plus la Game Bar.');
    return true;
  } catch (e) {
    toast(`Le réglage de Windows n’a pas pu être changé : ${motifDuRefus(e)}. Tu peux le faire dans les paramètres de Windows (Jeux ▸ Game Bar).`, 'alerte');
    return false;
  }
}

/** Jouer. `emulateur` : la clé d'un émulateur du système, pour ce lancement seulement. Si un réglage manque
 * (émulateur, lanceur), on le demande puis on relance. */
/** La copie d'une CARTE à utiliser (A6c) : un jeu possédé sur plusieurs boutiques et installé de plusieurs côtés →
 * Frogtend DEMANDE laquelle, à chaque fois (Seb, 21/10) ; sinon la copie installée (ou le jeu lui-même). `null` :
 * annulé. */
export async function choisirCopie(id: number, quoi: 'jouer' | 'gerer'): Promise<number | null> {
  const groupes = await api.ludothequeGroupes().catch(() => [] as number[][]);
  const installees = groupeDe(id, groupes)
    .map((x) => tele.jeux[x])
    .filter((j): j is JeuPc => !!j?.installation && j.etat === 'telecharge');
  if (installees.length < 2) return installees[0]?.id ?? id;
  return choisir<number>(
    quoi === 'jouer' ? `▶ Jouer à « ${installees[0].titre} » avec…` : `⚙ Gérer « ${installees[0].titre} » : quelle copie ?`,
    installees.map((j) => ({ valeur: j.id, ...libelleCopie({ id: j.id, boutique: j.installation?.boutique?.source ?? '', temps_jeu: j.temps_jeu }, nomPlateforme, duree) })),
    'Ce jeu est installé par plusieurs boutiques : chacune a ses parties et ses mises à jour.',
  );
}

/** Jouer à une carte (A6c) : la copie choisie (voir `choisirCopie`). Rend l'id lancé. */
export async function jouerLaCarte(id: number): Promise<number | null> {
  const cible = await choisirCopie(id, 'jouer');
  if (cible === null) return null;
  await jouer(cible);
  return cible;
}

/** « ⚙ Gérer le jeu » d'une carte réunie : la copie d'abord, s'il y en a plusieurs installées. */
export async function gererLaCarte(id: number) {
  const cible = await choisirCopie(id, 'gerer');
  if (cible !== null) await gererJeu(cible);
}

/** Les firmwares Switch déjà proposés pendant cette séance (un « non » ne revient pas à chaque partie). */
const firmwaresProposes = new Set<string>();

/** Avant une partie Switch (Eden, Ryubing) ou Switch 2 (Eglantine) : clés posées mais pas de firmware, et Firehouse le
 * fournit → proposé (taille dite) ; ou un firmware posé par Frogtend plus ancien que celui servi → mise à jour proposée
 * (contrat 1.38). Ryubing : SES clés et SON firmware, ceux de son alternative (contrat 1.41), jamais ceux d'Eden.
 * Jamais bloquant : un souci ici n'empêche pas de lancer. */
async function firmwareSwitchAvant(id: number, plateforme: string | undefined, emulateur?: string) {
  if (plateforme !== 'Nintendo Switch' && plateforme !== 'Nintendo Switch 2') return;
  const s = normaliser(etat.pc.emulateurs[plateforme]);
  const e = (emulateur && s.liste.find((x) => x.cle === emulateur)) || pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, plateforme, id);
  if (!e || !/(^|[\\/])(eden|eglantine|lichii|ryujinx)[^\\/]*\.exe$/i.test(e.programme) || firmwaresProposes.has(e.programme)) return;
  const ryubing = /(^|[\\/])ryujinx[^\\/]*\.exe$/i.test(e.programme);
  if (ryubing && plateforme !== 'Nintendo Switch') return;
  let f = await api.edenFirmware(e.programme).catch(() => null);
  if (!f?.portable) return;
  const r = await auPlus(3000, api.emulateursRecommandes(plateforme));
  // Les fichiers de CET émulateur : ceux du conseil (famille d'Eden), ou ceux de l'alternative Ryubing.
  const bios = ryubing ? biosPour({ id: 'ryubing' } as EmulateurRecommande, r?.conseil, 'ryubing') : r?.conseil?.bios;
  // Les clés manquent et Firehouse les sert (contrat 1.38) : proposées d'abord (un seul accord).
  if (!f.cles && bios?.some((b) => /prod\.keys$/i.test(b.fichier) && b.disponible && !b.coffre)) {
    firmwaresProposes.add(e.programme);
    const oui = await confirmer('🔑 Il manque tes clés de la console', {
      message: 'Firehouse les fournit : Frogtend les pose dans le dossier de l’émulateur. Sans elles, les jeux ne démarrent pas.',
      libelleValider: '🔑 Les poser',
    });
    if (!oui) return;
    await poserBios(plateforme, e.programme);
    f = await api.edenFirmware(e.programme).catch(() => null);
    // Jamais un « oui » sans effet en silence (Lichii, 08/11 : la question revenait à chaque partie).
    if (!f?.cles) {
      await informer('🔑 Les clés n’ont pas pu être posées', 'Frogtend n’a pas réussi à les mettre dans le dossier de cet émulateur. Le jeu risque de ne pas démarrer.\n\nLe détail est dans le journal de Frogtend.');
      return;
    }
  }
  if (!f.cles) return;
  const servi = bios ? firmwareSwitchServi(bios) : undefined;
  if (!servi) return;
  const miseAJour = f.firmware && f.de_frogtend && !!servi.version && !!f.version && plusRecente(servi.version, f.version);
  if (f.firmware && !miseAJour) return;
  firmwaresProposes.add(e.programme);
  const oui = await confirmer(miseAJour ? `💿 Mettre à jour le logiciel système (${f.version ?? '?'} → ${servi.version}) ?` : '💿 Il manque le logiciel système de la console', {
    message: questionFirmwareSwitch(servi, debitConnu(), duree, plateforme === 'Nintendo Switch 2' ? 'Switch 2' : 'Switch') + (miseAJour ? '\nL’ancien est gardé à l’abri dans le dossier de l’émulateur.' : ''),
    libelleValider: miseAJour ? '💿 Mettre à jour puis jouer' : '💿 Installer puis jouer',
  });
  if (oui) await installerFirmwareSwitch(e.programme, miseAJour);
}

/** Avant une partie PS Vita (Vita3K) : le firmware de la Vita manque et Firehouse le fournit → proposé (taille et
 * durée dites), une fois par séance. Jamais bloquant : un souci ici n'empêche pas de lancer. */
async function firmwareVitaAvant(id: number, plateforme: string | undefined, emulateur?: string) {
  if (plateforme !== 'Sony Playstation Vita') return;
  const s = normaliser(etat.pc.emulateurs[plateforme]);
  const e = (emulateur && s.liste.find((x) => x.cle === emulateur)) || pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, plateforme, id);
  if (!e || !/(^|[\\/])vita3k[^\\/]*\.exe$/i.test(e.programme) || firmwaresProposes.has(e.programme)) return;
  const manque = await auPlus(3000, api.vita3kFirmwareManquant(e.programme));
  // Rien ne manque (ou Firehouse injoignable) : plus redemandé pendant cette séance.
  firmwaresProposes.add(e.programme);
  if (!manque?.length) return;
  const oui = await confirmer('💿 Il manque le logiciel système de la PS Vita', {
    message: questionFirmwareVita(manque, debitConnu(), duree),
    libelleValider: '💿 Installer puis jouer',
  });
  if (oui) await installerFirmwareVita(e.programme);
}

/** `carte` : la carte e-Reader à lire (sa version) ; sans elle, Frogtend demande laquelle s'il y en a plusieurs.
 * M5a : `trainer` — « 🎯 Jouer avec le trainer » (sans lui : le réglage « lancer le trainer avec le jeu » décide). */
export async function jouer(id: number, emulateur?: string, version?: string, carte?: number, trainer?: boolean) {
  // Un émulateur ouvert seul : il réécrirait ses réglages en quittant, aucune partie pendant ce temps (✅ Seb 17/11).
  const refus = refusDeLancer();
  if (refus) {
    toast(refus, 'alerte');
    return;
  }
  // Un seul lancement à la fois (un jeu de boutique peut mettre plusieurs minutes à démarrer).
  if (partie.lancement !== null) return;
  partie.lancement = id;
  // M5a : avec le trainer (le bouton 🎯, ou le réglage « lancer le trainer avec le jeu » d'un jeu PC) : préparé, parties
  // à l'abri et UNE fenêtre de questions AVANT tout le reste (avant l'attente d'une boutique).
  const avecTrainer = await trainerAvantDeJouer(id, emulateur, trainer).catch((): null => null);
  if (avecTrainer === 'annule') {
    partie.lancement = null;
    return;
  }
  // Un jeu de boutique : sa boutique le prépare (mise à jour…), on le dit tout de suite.
  const b = tele.jeux[id]?.installation?.boutique;
  // Le nom tiré de la boutique (lot A : Ubisoft, Amazon, Xbox… aussi), jamais écrit en dur.
  const nomBoutique = nomDeBoutique(b?.source);
  // UN seul toast ; au canapé (Taodbox), il dit aussi comment revenir si le lanceur prend la main.
  const auCanape = typeof document !== 'undefined' && document.documentElement.hasAttribute('data-taodbox');
  const attente = b ? toast(messageLancementBoutique(nomBoutique, tele.jeux[id]?.titre ?? 'le jeu', auCanape, b.source), 'neutre', { jusquaFermeture: true }) : null;
  // Attente des boutiques (30/11) : la fenêtre « ⏳ Steam prépare… » s'ouvre sur l'événement du cœur.
  const finAttente = b ? commencerAttenteBoutique(id, tele.jeux[id]?.titre ?? 'le jeu', nomBoutique, auCanape, attente) : null;
  try {
    await jouerSansAttente(id, emulateur, version, carte, avecTrainer);
  } finally {
    if (attente !== null) fermerToast(attente);
    finAttente?.();
    partie.lancement = null;
  }
}

/** M5a : le trainer d'un lancement : `trainer` (le bouton 🎯), sinon le réglage « lancer le trainer avec le jeu » d'un
 * jeu PC installé. Rend la préparation (`{admin}`), `null` (sans trainer) ou `annule`. */
async function trainerAvantDeJouer(id: number, emulateur: string | undefined, trainer: boolean | undefined): Promise<{ admin: boolean } | null | 'annule'> {
  const j = tele.jeux[id];
  const parReglage = trainer === undefined && j?.plateforme === 'Windows' && !!j?.installation && emulateur === undefined;
  if (!trainer && !(parReglage && (await api.trainerAvecLeJeu(id).catch(() => false)))) return null;
  const p = await preparerTrainer(id, j?.titre ?? 'Le jeu', !trainer);
  return p === 'sans' ? null : p;
}

async function jouerSansAttente(id: number, emulateur?: string, version?: string, carte?: number, avecTrainer: { admin: boolean } | null = null) {
  const j = tele.jeux[id];
  // Sa console se prépare encore (installation de l'émulateur après le oui) : on l'attend, puis on lance — jamais une
  // 2e préparation en même temps (essai de Seb, 28/10).
  const enPreparation = preparationEnCours(j?.plateforme);
  if (enPreparation && !(await enPreparation)) return;
  // Un jeu e-Reader : quelle carte lire, si plusieurs sont sur le PC (la liste se filtre au-delà de 20).
  if (carte === undefined && aCartes(j?.plateforme)) {
    const cartes = choixDeCartes(j);
    if (cartes.length > 1) {
      const c = await choisir<number>(`▶ « ${j?.titre ?? 'Le jeu'} » : quelle carte lire ?`, cartes, 'La carte est lue dans la cartouche e-Reader, comme sur la vraie console.');
      if (c === null) return;
      carte = c;
    }
  }
  // Des parties de ce jeu à l'abri (il a été retiré puis réinstallé) : les remettre, après un oui (lot 3). Une remise
  // ratée : on demande avant de lancer (le jeu pourrait créer une nouvelle partie à la même place).
  if (!(await proposerPartiesAbritees(id, j?.titre ?? 'Le jeu').catch(() => true))) return;
  // Un jeu rangé dans une archive avec une image disque (un .zip PS3…) : l'émulateur ne le lirait pas (essai de Seb,
  // 03/11 : RPCS3 « Invalid file or folder » sur le .zip de MGS4). Décompressé d'abord, après un oui.
  if (version === undefined && !(await decompresserAvantDeJouer(id, j?.titre ?? 'Le jeu'))) return;
  let compilationDite = false;
  for (let essai = 0; essai < 2; essai++) {
    // Un jeu PS3 qui va compiler (1re partie, ou RPCS3 mis à jour) : le dire AVANT (✅ Seb 30/10 : « ne quitte pas ») —
    // aussi au 2e tour, quand RPCS3 vient d'être installé par « Prêt à jouer ».
    if (!compilationDite) {
      const compile = await api.jeuCompilationPs3(id, emulateur, version).catch(() => null);
      if (compile) {
        compilationDite = true;
        if (!(await confirmer(`⏳ « ${j?.titre ?? 'Le jeu'} » va être long à démarrer`, { message: compile, libelleValider: '▶ Jouer quand même' }))) return;
      }
    }
    try {
      // Un souci ici n'empêche JAMAIS le jeu de se lancer.
      await suivreConseil(id, j?.plateforme, emulateur).catch(() => {});
      await firmwareSwitchAvant(id, j?.plateforme, emulateur).catch(() => {});
      await firmwareVitaAvant(id, j?.plateforme, emulateur).catch(() => {});
      await prevenirPareFeu(id, j?.plateforme, emulateur);
      const pe = etat.profil.pleinEcran[String(id)];
      dernierLancement = { id, emulateur, version, carte };
      // Un lancement à la main ne recharge jamais une sauvegarde par surprise (seule une relance le fait).
      if (!partie.relance) await api.menuJeuOublierRechargement().catch(() => {});
      await api.jouer(
        id,
        etat.profil.commandes[String(id)],
        emulateur,
        version,
        etat.profil.figer.includes(String(id)),
        typeof pe === 'string' ? pe : undefined,
        nettoyer(etat.profil.clavier[String(id)]),
        !etat.profil.sansRepetition.includes(String(id)),
        carte,
        effetImage(id, j?.plateforme),
        choixImagesParSeconde(etat.profil.imagesParSeconde),
        avecTrainer !== null,
        avecTrainer?.admin ?? false,
      );
      if (!partie.relance) toast(`▶ « ${j?.titre ?? 'Le jeu'} » se lance…`);
      return;
    } catch (e) {
      if (estErreurCoeur(e) && e.sorte === 'reglage' && j) {
        // Pas d'émulateur pour cette console : « Prêt à jouer » le prépare (un seul accord), puis on relance.
        if (!(await preparerPourJouer(j.plateforme, 1))) return;
      } else if (estErreurCoeur(e) && e.motif.startsWith('Choisis d')) {
        if (!(await choisirLanceur(id))) return;
      } else if (estErreurCoeur(e) && e.sorte === 'cartouche_absente' && e.cartouche) {
        // La cartouche e-Reader manque : la mettre sur le PC (récapitulatif chiffré et accord, comme tout jeu), puis
        // la personne relance la carte quand elle est arrivée.
        const oui = await confirmer('🎴 Il manque la cartouche e-Reader', {
          message: `${e.motif}\n\nUne carte se lit dans la cartouche, comme sur la vraie console. Frogtend peut la mettre sur ce PC : tu verras sa taille avant de dire oui.`,
          libelleValider: 'Voir la cartouche',
        });
        if (oui) await mettreDansLaLudotheque(e.cartouche);
        return;
      } else if (estErreurCoeur(e) && (e.sorte === 'prevenir' || e.sorte === 'perimee')) {
        // Refusé avant de lancer, avec ce qu'il faut faire (ou Frogtend a cessé d'attendre une boutique) : expliqué
        // dans une fenêtre, pas un message qui passe. « Arrêter d'attendre » (`perimee`) : rien à dire.
        await direRefusDeJouer(e, j?.titre ?? 'Le jeu', id);
        return;
      } else if (estErreurCoeur(e) && refusModsEnRoute(e)) {
        // Des mods de ce jeu arrivent (✅ Seb 18/11) : une attente, pas une panne ; au canapé, où la suivre.
        toast(messageModsEnRoute(e.motif, auCanape()), 'alerte');
        return;
      } else {
        toast(`Impossible de lancer le jeu : ${motifDuRefus(e)}`, 'erreur');
        return;
      }
    }
  }
}

/** « 🗜 Décompresser puis jouer » : comme le bloc de la fiche (taille, dossier, place libre, durée ; archive gardée),
 * mais depuis ▶ Jouer. Rend faux si la personne refuse ou si la décompression échoue (le jeu n'est pas lancé). */
async function decompresserAvantDeJouer(id: number, titre: string): Promise<boolean> {
  const a = await api.archiveDuJeu(id).catch(() => null);
  if (!a) return true;
  if (!a.deja) {
    const libre = await api.espaceLibre(dossierDe(a.archive)).catch(() => null);
    const oui = await confirmer(`🗜 « ${titre} » doit d’abord être décompressé`, {
      message: `L’émulateur ne sait pas lire un jeu rangé dans une archive : Frogtend le décompresse une fois, puis le lance.\n\n${messageConfirmation(a, libre)}`,
      libelleValider: '🗜 Décompresser puis jouer',
    });
    if (!oui) return false;
  }
  const t = toastProgres(`🗜 Décompression de « ${titre} »… Ne ferme pas Frogtend.`);
  const arreter = isTauri()
    ? await listen<{ jeu: number; ecrits: number; total: number }>('decompression', (e) => {
        if (e.payload.jeu !== id) return;
        const { ecrits, total } = e.payload;
        majProgres(t, { etape: 'Décompression', chiffres: `${taille(ecrits)} / ${taille(total)}`, pourcent: total ? Math.round((ecrits / total) * 100) : 0 });
      })
    : () => {};
  try {
    await api.decompresserJeu(id);
    await rechargerJeuxDuPc();
    return true;
  } catch (e) {
    toast(`Décompression impossible : ${motifDuRefus(e)}`, 'erreur');
    return false;
  } finally {
    arreter();
    fermerToast(t);
  }
}

export async function mettreALAbri(id: number) {
  try {
    const a = await api.mettreALAbri(id);
    if (a.fichiers === 0) toast('Rien de nouveau à mettre à l’abri : aucune partie n’a changé depuis l’installation.');
    else toast(`✅ ${a.fichiers} fichier(s) de parties (${taille(a.octets)}) mis à l’abri.`);
  } catch (e) {
    toast(`Échec de la mise à l’abri : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Les parties d'un jeu Steam (lot B2) : Frogtend montre d'abord ce qu'il a trouvé, ne refait pas un abri identique,
 * et demande avant une très grosse copie. Rien n'est écrit chez Steam. */
export async function mettreALAbriSteam(id: number) {
  const attente = toast('💾 Frogtend cherche les parties de ce jeu…', 'neutre', { jusquaFermeture: true });
  let a: ApercuNuage;
  try {
    a = await api.nuageSteamApercu(id);
  } catch (e) {
    fermerToast(attente);
    await informer('💾 Rien à mettre à l’abri', motifDuRefus(e));
    return;
  }
  fermerToast(attente);
  const reste = [
    a.introuvables ? `${a.introuvables} fichier(s) notés par Steam n’ont pas été retrouvés tels quels sur ce PC : pas copiés.` : '',
    a.en_ligne_seulement ? `${a.en_ligne_seulement} fichier(s) sont seulement dans ton nuage (OneDrive…), pas sur ce PC : pas copiés.` : '',
    a.en_attente ? `Steam n’a pas fini de synchroniser ${a.en_attente} fichier(s) : lance Steam un moment, puis recommence.` : '',
    a.modifies ? `${a.modifies} partie(s) plus récente(s) que la dernière synchronisation de Steam : copiées telles quelles.` : '',
    a.hors_nuage ? `${a.hors_nuage} fichier(s) pris hors du nuage de Steam, là où le jeu range ses parties (d’après PCGamingWiki).` : '',
    a.emplacements_illisibles ? `${a.emplacements_illisibles} emplacement(s) de parties indiqué(s) pour ce jeu ne se lisent pas : pas copiés.` : '',
  ].filter(Boolean);
  if (a.fichiers === 0) {
    await informer('💾 Aucune partie sur ce PC', ['Steam garde peut-être les parties de ce jeu seulement dans son nuage.', ...reste].join('\n'));
    return;
  }
  if (a.deja) {
    if (reste.length) await informer('✅ Déjà à l’abri', ['Rien n’a changé depuis le dernier abri.', ...reste].join('\n'));
    else toast('✅ Déjà à l’abri : rien n’a changé depuis le dernier abri.');
    return;
  }
  if (a.gros && !(await confirmer('💾 Grosse copie', { message: `${a.fichiers} fichier(s), ${taille(a.octets)} : c’est beaucoup pour des parties. Les copier quand même ?`, libelleValider: 'Copier' }))) return;
  try {
    const r = await api.nuageSteamAbriter(id, a.gros);
    toast(`✅ ${r.fichiers} fichier(s) de parties (${taille(r.octets)}) mis à l’abri.${reste.length ? ' ' + reste.join(' ') : ''}`);
  } catch (e) {
    toast(`Échec de la mise à l’abri : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Un jeu importé de ton disque (menu Importer) : Frogtend n'a rien installé, il n'efface rien. Reconnu à son NUMÉRO,
 * toujours négatif (un jeu de Firehouse est positif) — jamais à sa version : Firehouse sert de vraies versions
 * négatives, -1 compris (besoin 23, 19/10). */
export function estImporte(j: { id: number }): boolean {
  return j.id < 0;
}

/** Retirer un jeu du PC, après avoir dit exactement ce qui part et ce qui reste. */
export async function retirer(j: JeuPc) {
  if (estImporte(j)) {
    const oui = await confirmer(`Retirer « ${j.titre} » de ta ludothèque ?`, {
      message: `Ce jeu a été importé de ton disque : Frogtend l’oublie, mais ne touche à AUCUN fichier (${j.installation?.dossier ?? j.dossier}). Tu pourras le réimporter.`,
      libelleValider: 'Retirer de la ludothèque',
    });
    if (!oui) return;
    try {
      await api.retirer(j.id);
      toast(`✅ « ${j.titre} » retiré de ta ludothèque ; ses fichiers sont toujours sur le disque.`);
      if (ludo.selection?.id === j.id) ludo.selection = null;
      await apresChangement();
    } catch (e) {
      toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    }
    return;
  }
  const oui = await confirmer(`🗑 Retirer « ${j.titre} » de ce PC ?`, {
    message: [
      `Tes parties seront d’abord mises à l’abri (copie gardée par Frogtend). Si la copie échoue, Frogtend te demande quoi faire.`,
      ``,
      `Partira : l’installation${j.installation ? ` (${j.installation.dossier})` : ''}, les fichiers téléchargés (${taille(j.total)}), la fiche et les documents gardés.`,
      `Restera : les copies de tes parties, et tout fichier que tu aurais mis toi-même dans le dossier du jeu.`,
      ``,
      `Tu pourras le remettre dans ta ludothèque depuis le catalogue.`,
    ].join('\n'),
    danger: true,
    libelleValider: 'Retirer du PC',
  });
  if (!oui) return;
  try {
    // Lot S3 : les parties rangées hors du dossier du jeu, à l'abri d'abord ; si c'est impossible, la personne choisit.
    const a = await avecAbriAvant(j.id, 'avant_retrait', () => api.retirer(j.id), { jeuPc: aDesEmplacements(j.plateforme) });
    if (a === undefined) return;
    toast(a.fichiers ? `✅ « ${j.titre} » retiré. ${a.fichiers} fichier(s) de parties à l’abri.` : `✅ « ${j.titre} » retiré du PC.`);
    if (ludo.selection?.id === j.id) ludo.selection = null;
    await apresChangement();
    // Installé ailleurs que dans son dossier Frogtend : il reste installé. Son désinstalleur n'est lancé qu'après un oui
    // qui montre le dossier (ce pourrait être celui d'un autre logiciel).
    if (a.reste_installe) {
      const oui = await confirmer(`🗑 « ${j.titre} » est toujours installé`, {
        message: `Il était installé ailleurs que dans son dossier Frogtend :\n${a.reste_installe}\n\nFrogtend n’y a rien effacé. Lancer son désinstalleur (unins000.exe) ? Sa fenêtre s’ouvrira : vérifie que c’est bien ce jeu.`,
        libelleValider: '🗑 Lancer le désinstalleur',
      });
      if (oui) {
        try {
          await api.desinstallerReste(a.reste_installe);
          toast('✅ Désinstalleur terminé.');
        } catch (e) {
          toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
        }
      }
    }
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Les émulateurs réglés pour le système d'un jeu. */
export function emulateursDuJeu(plateforme: string) {
  return normaliser(etat.pc.emulateurs[plateforme]);
}

/** Une partie, un lancement, ou un émulateur ouvert seul (ou qui s'ouvre) : ▶ Jouer et tout autre lancement attendent. */
export function lancementImpossible(): boolean {
  // SV5 : la partie d'un serveur (Minecraft) aussi.
  return lancementImpossibleSelon(partie, emulateurSeul) || partieServeurEnCours();
}

/** « ▶ Ouvrir l'émulateur seul » est-il proposé pour ce jeu ? Un émulateur du système que Frogtend sait ouvrir sans
 * jeu ; jamais pour un jeu PC lancé sans émulateur. */
export function boutonEmulateurSeul(id: number, plateforme: string): boolean {
  return boutonSeulMontre(jeuPcSansEmulateur(id), emulateursOuvrables(plateforme).length);
}

/** Le libellé du bouton « ▶ Ouvrir l'émulateur seul » (« … » quand il y a un choix). */
export function libelleEmulateurSeul(id: number, plateforme: string): string {
  return libelleSeul(id, emulateurSeul, emulateursOuvrables(plateforme).length);
}

/** Pourquoi ▶ Jouer attend (un émulateur ouvert seul), ou `null`. */
export function attenteEmulateurSeul(): string | null {
  // SV5 : la partie d'un serveur (Minecraft) aussi, pour que l'infobulle du bouton grisé l'explique.
  return raisonDAttente(emulateurSeul) ?? raisonPendantPartieServeur();
}

/** Pourquoi rien ne se lance (un émulateur ouvert seul, ou la partie d'un serveur), à dire dans un toast ; `null` :
 * rien de tel (une partie ordinaire en cours ou qui se lance a déjà son écran). */
export function refusDeLancer(): string | null {
  return refusDeJouer(emulateurSeul) ?? refusPendantPartieServeur();
}

/** « ▶ Ouvrir l'émulateur seul » : un émulateur du système de ce jeu, sans jeu, avec le profil de la personne
 * (`$lib/emulateurs/seul.svelte`). */
export async function ouvrirEmulateurSeul(id: number) {
  const j = tele.jeux[id];
  if (!j || lancementImpossible()) return;
  await ouvrirSeul(id, j.plateforme);
}

/** Choisir une version (région) d'un jeu importé ; rend son chemin, `undefined` s'il n'y a pas le choix, `null` si
 * la personne renonce. */
async function choisirUneVersion(j: JeuPc, titre: string, aide: string): Promise<string | null | undefined> {
  const versions = j.installation?.versions ?? [];
  if (versions.length < 2 || !j.installation) return undefined;
  const i = j.installation;
  return choisir<string>(
    titre,
    versions.map((v) => ({
      valeur: v.chemin,
      libelle: `${estCourante(v, i) ? '⭐ ' : ''}${libelleVersion(v)}`,
      detail: nomDuFichier(v),
    })),
    aide,
  );
}

/** « ▶ Jouer avec… » : choisir, pour ce lancement seulement, parmi les émulateurs du système (ou en ajouter un). */
export async function jouerAvec(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  // D'abord la version (région), s'il y en a plusieurs.
  const version = await choisirUneVersion(j, `▶ Quelle version de « ${j.titre} » ?`, 'Pour cette partie seulement. ⭐ : celle d’habitude (⚙ Gérer le jeu ▸ 📀 Version).');
  if (version === null) return;
  const s = emulateursDuJeu(j.plateforme);
  if (version !== undefined && s.liste.length < 2) {
    await jouer(id, undefined, version);
    return;
  }
  const actuel = pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, j.plateforme, id);
  const c = await choisir<string>(
    `▶ Jouer à « ${j.titre} » avec…`,
    [
      ...s.liste.map((e) => ({
        valeur: e.cle,
        libelle: `${e.cle === actuel?.cle ? '⭐ ' : ''}${e.nom || e.programme}`,
        detail: e.cle === actuel?.cle ? 'celui d’habitude pour ce jeu' : undefined,
      })),
      // L'ajouter demande l'explorateur de Windows et une saisie : pas en Taodbox.
      ...(auCanape() ? [] : [{ valeur: '+', libelle: '➕ Un autre émulateur…', detail: `l’ajouter à ${nomAffiche(j.plateforme)}` }]),
    ],
    'Pour cette partie seulement. Le choix d’habitude se règle dans ⚙ Gérer le jeu ▸ 🕹 Émulateur.',
  );
  if (!c) return;
  const cle = c === '+' ? await reglerEmulateur(j.plateforme) : c;
  if (cle) await jouer(id, cle, version ?? undefined);
}

/** « 📀 Version » d'un jeu importé : celle qu'on lance d'habitude. */
export async function choisirVersionParDefaut(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  const v = await choisirUneVersion(j, `📀 Version de « ${j.titre} »`, 'Celle que ▶ Jouer lance (« Jouer avec… » en lance une autre pour une partie).');
  if (!v) return;
  try {
    await api.choisirVersion(id, v);
    await rechargerJeuxDuPc();
    toast('✅ Version retenue pour ce jeu.');
  } catch (e) {
    toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** « 🕹 Émulateur » d'un jeu : comme la console, ou un autre émulateur du système, par défaut pour ce jeu. */
export async function choisirEmulateurDuJeu(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  const s = emulateursDuJeu(j.plateforme);
  const duSysteme = s.liste.find((e) => e.cle === s.defaut);
  const propre = etat.pc.emulateursJeux[String(id)];
  const c = await choisir<string>(
    `🕹 Émulateur de « ${j.titre} »`,
    [
      { valeur: '', libelle: `${!propre ? '⭐ ' : ''}Comme la console`, detail: duSysteme ? duSysteme.nom || duSysteme.programme : 'aucun réglé' },
      ...s.liste.map((e) => ({ valeur: e.cle, libelle: `${propre === e.cle ? '⭐ ' : ''}${e.nom || e.programme}` })),
      // L'ajouter demande l'explorateur de Windows et une saisie : pas en Taodbox.
      ...(auCanape() ? [] : [{ valeur: '+', libelle: '➕ Un autre émulateur…', detail: `l’ajouter à ${nomAffiche(j.plateforme)}` }]),
    ],
    `Le choix de la console se règle dans ⚙ Options ▸ Émulateurs.`,
  );
  if (c === null) return;
  const cle = c === '+' ? await reglerEmulateur(j.plateforme) : c;
  if (cle === null) return;
  const jeux = { ...etat.pc.emulateursJeux };
  if (cle) jeux[String(id)] = cle;
  else delete jeux[String(id)];
  await reglerPc('emulateursJeux', jeux);
  const e = emulateursDuJeu(j.plateforme).liste.find((x) => x.cle === cle);
  toast(cle ? `🕹 « ${j.titre} » se lancera avec ${e?.nom || 'cet émulateur'}.` : `🕹 « ${j.titre} » suit la console.`);
}

/** L'émulateur d'un jeu sur ce PC (son identifiant Frogtend), s'il est connu de Frogtend. */
async function emulateurDuSysteme(plateforme: string, jeu: number): Promise<{ id: string; nom: string } | null> {
  const programme = pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, plateforme, jeu)?.programme;
  if (!programme) return null;
  const installes = await api.emulateursInstalles().catch(() => []);
  const e = installes.find((i) => i.programme.toLowerCase() === programme.toLowerCase());
  return e ? { id: e.id, nom: e.nom } : null;
}

/** « 🎮 Commandes » d'un jeu : automatique, clavier et souris, ou un réglage de manette de référence. */
export async function choisirCommandes(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  const emu = await emulateurDuSysteme(j.plateforme, id);
  const refs = emu ? await api.referencesManette(emu.id).catch(() => []) : [];
  const actuel = etat.profil.commandes[String(id)];
  const options: { valeur: CommandesJeu; libelle: string; detail?: string }[] = [
    { valeur: { mode: 'auto' }, libelle: '✨ Automatique', detail: 'la manette réglée par Frogtend (ou la tienne)' },
    { valeur: { mode: 'clavier' }, libelle: '⌨ Clavier et souris', detail: 'Frogtend ne règle pas de manette pour ce jeu' },
    ...refs.map((r) => ({
      valeur: { mode: 'reference' as const, genre: r.genre, reference: r.nom },
      libelle: `🎮 ${GENRES_MANETTE[r.genre] ?? r.genre} : ${r.nom}`,
      detail: r.livree ? 'réglage de départ de Frogtend' : 'réglage de référence de ce PC',
    })),
  ];
  const c = await choisir<CommandesJeu>(
    `🎮 Commandes de « ${j.titre} »`,
    options,
    `Actuellement : ${libelleCommandes(actuel)}.${emu ? '' : ' (Pas d’émulateur réglé pour ce système : seuls « Automatique » et « Clavier et souris » ont un sens.)'}`,
  );
  if (!c) return;
  const tous = { ...etat.profil.commandes };
  if (c.mode === 'auto') delete tous[String(id)];
  else tous[String(id)] = c;
  await reglerProfil('commandes', tous);
  toast(`🎮 « ${j.titre} » : ${libelleCommandes(c)}.`);
}

/** Le nom montré de la combinaison de la manette qui ouvre le menu (réglage du PC ; « Select + R1 » = View + RB). */
function nomCombinaison(): string {
  const c = etat.pc.menuJeu?.manette || 'Select + R1';
  return c.replace('Select', 'View').replace('R1', 'RB').replace('L1', 'LB');
}

/**
 * « 🕹 Jouer à la manette » (jeu PC lancé sans émulateur, fait pour le clavier) : Frogtend traduit les boutons en
 * touches pendant la partie. Un préréglage courant, ou bouton par bouton ; désactivé d'office.
 */
/** La touche d'un bouton : au bureau, en l'APPUYANT (IDEES 16/10), la liste en secours ; en Taodbox (pas de
 * clavier), la liste. Rend le nom de la touche, `''` (aucune), ou `null` (rien de changé). */
async function toucheDuBouton(nomBouton: string, bouton: string, actuelle: string | undefined): Promise<string | null> {
  const liste = () =>
    choisir<string>(`⌨ Quelle touche pour ${nomBouton} ?`, [
      { valeur: '', libelle: '⬜ Rien', detail: 'ce bouton n’envoie aucune touche' },
      ...TOUCHES.map((k) => ({ valeur: k, libelle: k, detail: detailTouche(k) })),
    ]);
  if (auCanape()) return liste();
  const lue = await attendreTouche(`⌨ Appuie sur la touche pour ${nomBouton}`, {
    message: `Actuellement : ${actuelle ?? 'rien'}.\nAppuie sur la touche voulue, sur ton clavier (Échap et Tab comptent aussi). Pour ne rien changer, clique sur « Annuler ».`,
    verifier: (t) => {
      const r = toucheDepuisEvenement(t);
      return 'refus' in r ? r.refus : null;
    },
  });
  if (lue === null) return null;
  if (lue === 'rien') return '';
  if (lue === 'liste') return liste();
  const r = toucheDepuisEvenement(lue);
  if (!('touche' in r)) return null;
  // Une lettre de déplacement (Z Q S D en français) : la LETTRE, ou la PLACE, qui marche avec tous les claviers. Pour
  // une direction de la manette, la place d'abord.
  if (r.position) {
    const direction = ['haut', 'bas', 'gauche', 'droite'].includes(bouton);
    const options = [
      { valeur: r.position, libelle: `🧭 ${r.position}`, detail: 'la touche à cette PLACE : marche avec tous les claviers (ZQSD ou WASD)' },
      { valeur: r.touche, libelle: `🔤 La lettre ${r.touche}`, detail: 'toujours cette lettre, où qu’elle soit sur le clavier' },
    ];
    return choisir<string>(`⌨ ${nomBouton} → ${r.touche}`, direction ? options : options.reverse(), 'Sur ton clavier, c’est la même touche ; ça change seulement d’un clavier français à un clavier anglais.');
  }
  const attention = detailTouche(r.touche);
  if (attention && !(await confirmer(`⌨ ${nomBouton} → ${r.touche} ?`, { message: `${r.touche} : ${attention}.`, libelleValider: 'Garder' }))) return null;
  return r.touche;
}

export async function choisirClavier(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  const actuel = nettoyer(etat.profil.clavier[String(id)]);
  const repete = !etat.profil.sansRepetition.includes(String(id));
  type Choix = 'non' | 'perso' | 'repetition' | `pre:${string}`;
  const c = await choisir<Choix>(
    `🕹 Jouer à « ${j.titre} » à la manette`,
    [
      { valeur: 'non', libelle: '⬜ Non', detail: 'le jeu voit ta manette lui-même (ou tu joues au clavier)' },
      ...PREREGLAGES.map((p) => ({ valeur: `pre:${p.id}` as Choix, libelle: p.nom, detail: p.detail })),
      {
        valeur: 'perso',
        libelle: '✏ Bouton par bouton…',
        detail: Object.keys(actuel).length ? 'en partant du réglage actuel' : 'en partant de « Flèches + Z X C »',
      },
      ...(Object.keys(actuel).length
        ? [
            {
              valeur: 'repetition' as Choix,
              libelle: `🔁 Un bouton tenu répète sa touche : ${repete ? 'oui' : 'non'}`,
              detail: repete
                ? 'comme une touche tenue sur un clavier (les menus défilent) ; « non » si le jeu fait l’action en boucle'
                : 'chaque appui du bouton = une seule touche',
            },
          ]
        : []),
    ],
    `Seulement pour un jeu fait pour le clavier, qui ne voit pas ta manette : Frogtend appuie sur les touches pour toi. Actuellement : ${libelleClavier(actuel)}. Le menu de Frogtend (${nomCombinaison()}) reste à sa place.`,
  );
  if (!c) return;
  if (c === 'repetition') {
    const l = etat.profil.sansRepetition.filter((x) => x !== String(id));
    await reglerProfil('sansRepetition', repete ? [...l, String(id)] : l);
    toast(`🔁 « ${j.titre} » : ${repete ? 'un bouton tenu n’envoie sa touche qu’une fois' : 'un bouton tenu répète sa touche, comme un clavier'}.`);
    return;
  }
  let nouvelle: Correspondance = {};
  if (c.startsWith('pre:')) nouvelle = { ...(PREREGLAGES.find((p) => `pre:${p.id}` === c)?.correspondance ?? {}) };
  if (c === 'perso') {
    const depart: Correspondance = { ...(Object.keys(actuel).length ? actuel : PREREGLAGES[0].correspondance) };
    nouvelle = { ...depart };
    for (;;) {
      const b = await choisir<string>(
        '✏ Quel bouton régler ?',
        [
          { valeur: 'fin', libelle: '✅ Terminé', detail: 'garder ce réglage' },
          ...BOUTONS.map((x) => ({ valeur: x.id, libelle: `🎮 ${x.nom}`, detail: nouvelle[x.id] ? `→ ${nouvelle[x.id]}` : '→ rien' })),
        ],
        'Choisis un bouton, puis sa touche. « Terminé » quand tout te va.',
      );
      if (b === 'fin') break;
      if (!b) {
        // Annulé : rien n'est changé — mais le dire, et ne jamais perdre des changements sans demander.
        if (!memes(nouvelle, depart) && !(await confirmer('Abandonner tes changements ?', { message: 'Les touches choisies ne seront pas gardées.', libelleValider: 'Abandonner', danger: true }))) continue;
        toast('Rien n’a changé.');
        return;
      }
      const nomBouton = BOUTONS.find((x) => x.id === b)?.nom ?? b;
      const t = await toucheDuBouton(nomBouton, b, nouvelle[b]);
      if (t === null || t === undefined) continue;
      if (t === '') delete nouvelle[b];
      else nouvelle[b] = t;
    }
  }
  const tous = { ...etat.profil.clavier };
  const desactive = c === 'non' || !Object.keys(nouvelle).length;
  if (desactive) delete tous[String(id)];
  else tous[String(id)] = nouvelle;
  await reglerProfil('clavier', tous);
  toast(`🕹 « ${j.titre} » : ${desactive ? 'la manette n’envoie plus de touches' : `manette — ${libelleClavier(nouvelle)}`}.`);
}

/** Un jeu réinstallé dont les parties sont à l'abri : la question, une fois par abri (✅ Seb 30/10 : « comme Steam »).
 * Rend `false` si le lancement doit s'arrêter (remise ratée et la personne ne veut pas jouer quand même). */
async function proposerPartiesAbritees(id: number, titre: string): Promise<boolean> {
  const a = await api.partiesAbriAReposer(id);
  if (!a) return true;
  const date = new Date(Number(a.date) * 1000).toLocaleString('fr-FR', { dateStyle: 'long', timeStyle: 'short' });
  const oui = await confirmer(`💾 Tes parties de « ${titre} » sont à l’abri`, {
    message: [
      `Frogtend les a gardées à l’abri (copie du ${date}) : ${a.fichiers} fichier(s) à remettre, ${taille(a.octets)}.`,
      'Les remettre dans le jeu ?',
      a.gardes ? `${a.gardes} fichier(s) que tu as déjà changé(s) depuis la réinstallation ne seront pas touchés.` : '',
      'La copie à l’abri reste, quoi que tu choisisses.',
    ]
      .filter(Boolean)
      .join('\n\n'),
    libelleValider: '💾 Les remettre',
  });
  if (!oui) {
    await api.partiesAbriIgnorer(id, a.date).catch(() => {});
    return true;
  }
  try {
    const n = await api.partiesAbriReposer(id);
    toast(`✅ ${n} fichier(s) de parties remis dans « ${titre} ».`);
    return true;
  } catch (e) {
    return confirmer('💾 Tes parties n’ont pas pu être remises', {
      message: `${motifDuRefus(e)}\n\nElles restent à l’abri. Si tu joues maintenant, le jeu peut créer une nouvelle partie à leur place.`,
      libelleValider: '▶ Jouer quand même',
    });
  }
}

/** « 💾 Remettre la fluidité d'origine » d'un jeu PS3 : retire le mode compatible de RPCS3 posé pour ce jeu (le clic
 * dans Gérer est l'accord ; le fichier d'avant est gardé à l'abri). */
async function choisirEtatsCompatibles(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  try {
    await api.rpcs3ReglerEtatsCompatibles(id, false);
    toast(`💾 « ${j.titre} » : fluidité d’origine remise. Sauvegarde dans le jeu, comme sur la console.`);
  } catch (e) {
    toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** L'effet d'image pour ce jeu : le sien, sinon celui de sa console (RetroArch ; BigPEmu pour ses effets `bigpemu:` —
 * chacun ignore ceux de l'autre). */
export function effetImage(id: number, plateforme: string | undefined): string | undefined {
  const im = etat.profil.image;
  return im?.jeux[String(id)] ?? (plateforme ? im?.consoles[plateforme] : undefined);
}

/** « 🖼 Effet d'image » (jeu lancé par RetroArch, lot 4a) : télé d'époque, image adoucie, pixels nets… — pour ce jeu,
 * ou pour toute sa console. Les effets viennent de RetroArch lui-même (rien n'est téléchargé) ; un effet réglé par la
 * personne dans RetroArch passe devant (gardé, jamais remplacé). */
async function choisirEffetImage(id: number, programme: string) {
  const j = tele.jeux[id];
  if (!j) return;
  let r: Awaited<ReturnType<typeof api.effetsImage>>;
  try {
    r = await api.effetsImage(programme, id);
  } catch (e) {
    toast(`Impossible de lire les effets d’image : ${motifDuRefus(e)}`, 'erreur');
    return;
  }
  if (r.impossible) {
    await informer('🖼 Effet d’image', r.impossible);
    return;
  }
  const presents = r.effets.filter((e) => e.present && EFFETS_IMAGE[e.id]);
  if (!presents.length) {
    await informer('🖼 Effet d’image', 'Cet émulateur n’a pas les effets d’image que Frogtend sait proposer.');
    return;
  }
  const duJeu = etat.profil.image.jeux[String(id)];
  const deLaConsole = etat.profil.image.consoles[j.plateforme];
  const estRyubing = /(^|[\\/])ryujinx[^\\/]*\.exe$/i.test(programme);
  type Choix = 'console' | 'aucun' | string;
  const options: { valeur: Choix; libelle: string; detail?: string }[] = [
    { valeur: 'console', libelle: `🎮 Comme la console (${libelleEffet(deLaConsole)})`, detail: duJeu === undefined ? 'choix actuel' : undefined },
    { valeur: 'aucun', libelle: '⬜ Aucun effet', detail: duJeu === 'aucun' ? 'choix actuel' : estRyubing ? 'tes réglages d’image de Ryubing' : 'l’image telle que la console la donne' },
    // Ryubing : des réglages d'image, pas des écrans de télé (pas de 📺).
    ...presents.map((e) => ({ valeur: e.id, libelle: `${estRyubing ? '✨' : '📺'} ${EFFETS_IMAGE[e.id].libelle}`, detail: duJeu === e.id ? `choix actuel — ${EFFETS_IMAGE[e.id].detail}` : EFFETS_IMAGE[e.id].detail })),
  ];
  const c = await choisir<Choix>(`🖼 Effet d’image de « ${j.titre} »`, options, 'Appliqué au prochain lancement.');
  if (c === null) return;
  const jeux = { ...etat.profil.image.jeux };
  const consoles = { ...etat.profil.image.consoles };
  if (c === 'console') {
    delete jeux[String(id)];
  } else {
    const pour = await choisir<'jeu' | 'console'>(`🖼 « ${libelleEffet(c)} »`, [
      { valeur: 'jeu', libelle: `Pour « ${j.titre} » seulement` },
      { valeur: 'console', libelle: `Pour tous les jeux ${nomAffiche(j.plateforme)}`, detail: 'un jeu réglé à part garde son choix' },
    ]);
    if (pour === null) return;
    if (pour === 'jeu') jeux[String(id)] = c;
    else {
      delete jeux[String(id)];
      if (c === 'aucun') delete consoles[j.plateforme];
      else consoles[j.plateforme] = c;
    }
  }
  await reglerProfil('image', { jeux, consoles });
  toast(`🖼 « ${j.titre} » : ${libelleEffet(effetImage(id, j.plateforme))} (au prochain lancement).`);
}

let recherchePleinEcran = false;

/** « 🖥 Plein écran au lancement » (jeu PC lancé sans émulateur) : rien, la touche du jeu (suggérée par ses textes),
 * ou sa fenêtre agrandie sans bordure. Généraliste (Seb, 16/10) : aucun jeu n'est traité à part. */
export async function choisirPleinEcran(id: number) {
  const j = tele.jeux[id];
  if (!j || recherchePleinEcran) return;
  // La lecture des textes du jeu peut prendre quelques secondes (un gros jeu) : on le dit, et un second clic n'ouvre
  // pas une seconde fenêtre.
  recherchePleinEcran = true;
  const attente = toast(`🖥 Frogtend lit le mode d’emploi de « ${j.titre} »…`, 'neutre');
  let suggeree: string | null;
  try {
    suggeree = await api.pleinEcranSuggestion(id).catch(() => null);
  } finally {
    fermerToast(attente);
    recherchePleinEcran = false;
  }
  const actuel = etat.profil.pleinEcran[String(id)];
  type Choix = 'aucun' | 'fenetre' | 'touche' | `touche:${string}`;
  const options: { valeur: Choix; libelle: string; detail?: string }[] = [
    { valeur: 'aucun', libelle: '⬜ Ne rien faire', detail: 'le jeu s’ouvre comme il veut' },
  ];
  if (suggeree) {
    options.push({
      valeur: `touche:${suggeree}`,
      libelle: `⌨ Frogtend appuie sur ${suggeree} pour toi`,
      detail: 'la touche plein écran que le jeu indique dans son mode d’emploi (Lisez-moi)',
    });
  }
  options.push(
    { valeur: 'touche', libelle: '⌨ Frogtend appuie sur une autre touche…', detail: 'choisis la touche qui met ce jeu en plein écran (F11, Alt+Entrée…)' },
    { valeur: 'fenetre', libelle: '🖥 Agrandir sa fenêtre à tout l’écran', detail: 'sans cadre ni barre de titre ; selon le jeu, l’image peut rester petite au milieu' },
  );
  let c = await choisir<Choix>(
    `🖥 Plein écran au lancement de « ${j.titre} »`,
    options,
    `Actuellement : ${libellePleinEcran(actuel)}. Si le jeu s’ouvre déjà en plein écran, choisis « Ne rien faire ».`,
  );
  if (!c) return;
  if (c === 'touche') {
    const t = await choisir<string>(
      '⌨ Quelle touche met ce jeu en plein écran ?',
      TOUCHES_PLEIN_ECRAN.map((k) => ({ valeur: k, libelle: k })),
      'Souvent écrite dans le fichier « Lisez-moi » du jeu ou dans ses options.',
    );
    if (!t) return;
    c = `touche:${t}`;
  }
  const tous = { ...etat.profil.pleinEcran };
  if (c === 'aucun') delete tous[String(id)];
  else tous[String(id)] = c;
  await reglerProfil('pleinEcran', tous);
  toast(`🖥 « ${j.titre} » : plein écran ${c === 'aucun' ? 'désactivé' : `— ${libellePleinEcran(c)}`}.`);
}

let verificationFiger = false;

/** « ❄ Figer le jeu pendant le menu » (jeu PC lancé sans émulateur) : désactivé d'office ; refusé si un anti-triche
 * est trouvé ; les risques sont dits avant d'activer (Seb, 05/10). */

export async function choisirFiger(id: number) {
  const j = tele.jeux[id];
  if (!j || verificationFiger) return;
  const cle = String(id);
  const actif = etat.profil.figer.includes(cle);
  if (actif) {
    await reglerProfil('figer', etat.profil.figer.filter((x) => x !== cle));
    toast(`❄ « ${j.titre} » : le menu de Frogtend ne fige plus le jeu.`);
    return;
  }
  // La recherche d'un anti-triche peut prendre quelques secondes (un gros dossier) : on le dit, et un second clic
  // n'ouvre pas une seconde fenêtre.
  verificationFiger = true;
  const attente = toast(`❄ Frogtend vérifie « ${j.titre} »…`, 'neutre');
  let v: VerificationFiger;
  try {
    v = await api.jeuAntiTriche(id);
  } catch (e) {
    toast(`❄ ${motifDuRefus(e)}`, 'erreur');
    return;
  } finally {
    fermerToast(attente);
    verificationFiger = false;
  }
  if (v.sorte !== 'aucun') {
    await informer(
      `❄ « ${j.titre} » ne peut pas être figé`,
      v.sorte === 'anti_triche'
        ? `Ce jeu est protégé par un anti-triche (${v.nom}). Le figer pourrait te faire déconnecter, voire signaler ton compte : Frogtend ne le figera donc pas. Le menu s’ouvre quand même par-dessus le jeu.`
        : 'Ce jeu a trop de fichiers pour que Frogtend vérifie qu’il n’a pas d’anti-triche : par prudence, il ne le figera pas. Le menu s’ouvre quand même par-dessus le jeu.',
    );
    return;
  }
  const ok = await confirmer(`❄ Figer « ${j.titre} » pendant le menu de Frogtend ?`, {
    message:
      'Quand tu ouvres le menu de Frogtend, le jeu se fige, comme une pause, et ne reçoit plus la manette ; il repart là où il était quand tu reprends. À utiliser pour un jeu solo qui ne se met pas en pause tout seul. Selon le jeu, le son peut grésiller pendant le menu ; un jeu en ligne perdrait sa connexion. Si Windows dit que le jeu « ne répond pas », attends : il repart quand tu reprends. (Frogtend n’a pas trouvé d’anti-triche dans ce jeu.)',
    libelleValider: 'Figer pendant le menu',
  });
  if (!ok) return;
  if (!etat.profil.figer.includes(cle)) await reglerProfil('figer', [...etat.profil.figer, cle]);
  toast(`❄ « ${j.titre} » sera figé pendant le menu de Frogtend.`, 'ok');
}

/**
 * Image et fluidité d'un jeu PS3 (RPCS3) : un sous-menu qui revient sur lui-même, une ligne par réglage avec sa valeur
 * actuelle ; un choix ne change QUE ce réglage pour CE jeu (le reste suit RPCS3). Prend effet au prochain lancement.
 */
async function choisirImagePs3(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  for (;;) {
    let r: Awaited<ReturnType<typeof api.rpcs3Image>>;
    try {
      r = await api.rpcs3Image(id);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
      return;
    }
    if (!r) {
      toast(`« ${j.titre} » ne se lance plus avec RPCS3 sur ce PC : rien à régler ici.`, 'erreur');
      return;
    }
    if (!r.numero) {
      await informer(
        '🎨 Image et fluidité',
        `Frogtend ne lit pas le numéro du disque de « ${j.titre} ».\n\nS’il est encore compressé (.zip), décompresse-le d’abord avec le bouton « 🗜 Décompresser pour jouer » ${auCanape() ? 'de son panneau, sur l’écran du PC (hors Taodbox)' : 'de son panneau, dans la ludothèque'} : RPCS3 en a besoin pour jouer, et Frogtend pour le régler.`,
      );
      return;
    }
    const valeurs = new Map(r.valeurs);
    const parJeu = new Set(r.par_jeu);
    type Ligne = string | 'defaut' | 'fini';
    const lignes: { valeur: Ligne; libelle: string; detail?: string }[] = reglagesMontres(valeurs).map((g) => ({
      valeur: g.cle,
      libelle: g.titre,
      detail: `${libelleValeur(g.cle, valeurs.get(g.cle) ?? '')}${parJeu.has(g.cle) ? ' — pour ce jeu' : ' — comme RPCS3'}`,
    }));
    if (parJeu.size)
      lignes.push({ valeur: 'defaut', libelle: '↩ Valeurs de RPCS3', detail: 'ce jeu reprend les réglages de RPCS3 (y compris ceux d’image faits pour lui dans RPCS3)' });
    lignes.push({ valeur: 'fini', libelle: '✅ Terminé' });
    const c = await choisir<Ligne>(
      `🎨 Image et fluidité — « ${j.titre} »`,
      lignes,
      `Ces réglages ne valent que pour ce jeu, pour tout le monde sur ce PC ; les autres jeux PS3 gardent ceux de RPCS3. Ils prennent effet au prochain lancement.` +
        (r.cache_coupe
          ? `\n\n⚠ RPCS3 est réglé pour oublier les effets déjà préparés (son cache de shaders est coupé) : le jeu doit les préparer de nouveau à chaque partie, et le début de chaque partie peut être plus lent. Pour le rétablir : dans les réglages de RPCS3 (ceux du jeu s’il a les siens), décoche « Disable On-Disk Shader Cache ».`
          : ''),
    );
    if (!c || c === 'fini') return;
    try {
      if (c === 'defaut') {
        await api.rpcs3ReglerImage(id, [], true);
        toast(`✅ « ${j.titre} » reprend les réglages de RPCS3 (au prochain lancement).`);
        continue;
      }
      const g = REGLAGES_IMAGE.find((x) => x.cle === c);
      if (!g) return;
      const actuelle = valeurs.get(c);
      const v = await choisir<string>(
        `${g.titre} — « ${j.titre} »`,
        g.valeurs.map((x) => ({ valeur: x.valeur, libelle: `${x.valeur === actuelle ? '⭐ ' : ''}${x.libelle}`, detail: x.detail })),
        'Pour ce jeu seulement. Prend effet au prochain lancement.',
      );
      // La valeur actuelle héritée de RPCS3, choisie exprès : elle est figée pour ce jeu.
      if (!v || (v === actuelle && parJeu.has(c))) continue;
      await api.rpcs3ReglerImage(id, [[c, v]]);
      toast(`✅ ${g.titre.replace(/^\S+\s/, '')} : ${libelleValeur(c, v)}, pour « ${j.titre} » (au prochain lancement).`);
    } catch (e) {
      toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
      return;
    }
  }
}

/**
 * Les retouches (patchs) d'un jeu PS3 (contrat 1.18 ; ✅ Seb 19/10 : « par Firehouse ») : celles de Firehouse pour
 * CE jeu et sa version, ✅/⬜ ; un choix active ou désactive (au prochain lancement). Seules celles du jeu lui-même
 * sont montrées (une démo a le même numéro, mais un autre programme : ses retouches ne s'appliquent pas). La remarque
 * de l'auteur est montrée AVANT d'activer. Au premier patch activé, la liste officielle des patchs de RPCS3 est
 * installée ou mise à jour — après un oui, taille annoncée. Hors ligne : seules les retouches actives, à désactiver.
 */
async function choisirPatchsPs3(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  const TITRE = '🩹 Retouches du jeu (patchs)';
  for (;;) {
    let r: PatchsPs3 | null;
    try {
      r = await api.rpcs3Patchs(id);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
      return;
    }
    if (!r) {
      toast(`« ${j.titre} » ne se lance plus avec RPCS3 sur ce PC : rien à régler ici.`, 'erreur');
      return;
    }
    if (!r.numero) {
      await informer(
        TITRE,
        `Frogtend ne lit pas le numéro du disque de « ${j.titre} ».\n\nS’il est encore compressé (.zip), décompresse-le d’abord avec le bouton « 🗜 Décompresser pour jouer » ${auCanape() ? 'de son panneau, sur l’écran du PC (hors Taodbox)' : 'de son panneau, dans la ludothèque'}.`,
      );
      return;
    }
    const titre = titreDuJeu(r.patchs, j.titre);
    const duJeu = r.patchs.filter((p) => p.titre === titre);
    const autres = r.patchs.length - duJeu.length;
    if (!duJeu.length) {
      await informer(TITRE, r.hors_ligne ? `Firehouse est injoignable, et aucune retouche n’est active pour « ${j.titre} ».` : `Aucune retouche connue pour « ${j.titre} »${r.version ? ` (version ${r.version})` : ''}.`);
      return;
    }
    const lignes: { valeur: number | 'fini'; libelle: string; detail?: string }[] = duJeu.map((p, i) => {
      const d = nomDuPatch(p);
      return { valeur: i, libelle: `${p.actif ? '✅' : '⬜'} ${d.texte}${d.anglais ? ' (en anglais)' : ''}`, detail: detailPatch(p) };
    });
    lignes.push({ valeur: 'fini', libelle: '✅ Terminé' });
    const message = [
      'Une retouche change le jeu pendant qu’il tourne (moins de flou, plus d’images par seconde…) ; tes fichiers ne sont pas modifiés. Elle vaut pour ce jeu, pour tout le monde sur ce PC, et prend effet au prochain lancement.',
      r.hors_ligne ? 'Firehouse est injoignable : seules les retouches actives sont montrées, pour les désactiver.' : '',
      !r.hors_ligne && !r.liste_a_jour ? `À la première retouche activée, Frogtend ${r.liste_presente ? 'met à jour' : 'installe'} la liste officielle des patchs de RPCS3 (${taille(r.taille_liste)}, depuis Firehouse).` : '',
      autres ? `${autres} autre(s) retouche(s) concernent une autre édition (démo…) : pas montrées, elles ne s’appliquent pas à ce jeu.` : '',
    ]
      .filter(Boolean)
      .join('\n\n');
    const c = await choisir<number | 'fini'>(`${TITRE} — « ${j.titre} »`, lignes, message);
    if (c === null || c === 'fini') return;
    const p = duJeu[c];
    const nom = nomDuPatch(p).texte;
    let liste = false;
    if (!p.actif) {
      // La remarque de l'auteur avant d'activer (souvent une mise en garde) : traduite par Firehouse (contrat 1.20),
      // sinon l'anglais marqué.
      const remarque = remarqueDuPatch(p);
      if (remarque && !(await confirmer(`🩹 « ${nom} »`, { message: `Remarque de l’auteur${remarque.anglais ? ' (en anglais)' : ''} :\n${remarque.texte}`, libelleValider: 'Continuer' }))) continue;
      if (!r.liste_a_jour) {
        liste = await confirmer(`🩹 Activer « ${nom} » ?`, {
          message: `Frogtend ${r.liste_presente ? 'met d’abord à jour' : 'installe d’abord'} la liste officielle des patchs de RPCS3 : ${taille(r.taille_liste)}, depuis Firehouse, vérifiée avant d’être posée.${r.liste_presente ? ' L’ancienne liste est gardée de côté.' : ''}`,
          libelleValider: '⬇ Installer et activer',
        });
        if (!liste) continue;
      }
    }
    try {
      await api.rpcs3PatchRegler(id, p, !p.actif, liste);
      toast(`🩹 « ${nom} » ${p.actif ? 'désactivée' : 'activée'} pour « ${j.titre} » (au prochain lancement).`);
    } catch (e) {
      toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
      return;
    }
  }
}

/**
 * Les mods d'un jeu PC (contrat 1.19 ; ✅ Seb 19/10) se gèrent sur leur PAGE (M2a, 03/12 ; TM1, 16/12 : la page
 * « 🎯 Triches et mods », `adresseTrichesEtMods`, au bureau et au canapé), pour n'importe quel jeu PC dont la boutique est acceptée par le cœur. Ici, les deux actions
 * qu'elle propose pour les mods de Frogtend, reprises de l'ancienne liste « 🧩 Mods » : retirer un mod posé, installer
 * un mod proposé par Firehouse (ou ouvrir sa page). Avant le oui : ce qu'il fait, sa taille, son partage, une version
 * d'essai, une page déplacée, une empreinte absente. Frogtend télécharge depuis la page GitHub de l'auteur, met à
 * l'abri tout ce qui est remplacé (et les parties), et peut tout retirer.
 */

/** Ce jeu peut-il recevoir des mods de Frogtend ? Un jeu PC installé, lancé sans émulateur, hors boutique ou d'une
 * boutique que le cœur accepte (`boutiqueAccepteLesMods`, le miroir de `jeu_pour_un_mod`). */
export function modsPcPossibles(id: number): boolean {
  const j = tele.jeux[id];
  return !!j?.installation && jeuPcSansEmulateur(id) && boutiqueAccepteLesMods(j.installation.boutique?.source);
}

/** Après le retrait d'un mod dans un jeu Epic mis à jour depuis : le geste de vérification d'Epic, dit simplement. */
export const TEXTE_VERIFIER_EPIC =
  'Epic Games a mis le jeu à jour depuis ce mod : certains fichiers remis peuvent dater d’avant. Si le jeu ne démarre plus, Epic Games peut vérifier ses fichiers : dans Epic Games, Bibliothèque ▸ « … » sur le jeu ▸ Gérer ▸ Vérifier.';

/** 🗑 Retire un mod posé par Frogtend (après confirmation ; parties à l'abri avant). `true` : retiré. */
export async function retirerModPose(id: number, m: ModInstalle): Promise<boolean> {
  const j = tele.jeux[id];
  if (!j) return false;
  // M3b : un mod CONFIÉ à Fluffy : le geste d'abord, puis un oui explicite ; rien n'est touché dans le jeu.
  if (m.archive_deposee) return retirerModConfie(id, m);
  // M3b : un outil installé pour tout le PC (Fluffy) : son propre retrait (refusé tant qu'un mod lui est confié).
  if (m.outil?.portee === 'pc')
    return retirerOutilPc({ cle: m.outil.cle, nom: m.mod_nom, utilise_par: m.utilise_par_pc ?? 0, ailleurs: false, interrompu: m.etat !== 'installe' });
  // Lot LO (Seb, 15/12) : le lanceur de la boutique, lu tout de suite (sans l'attendre), pour la ligne ℹ de l'accord.
  const pLanceur = lireLanceur(id, j.installation?.boutique?.source);
  // Un jeu Steam (lot B3) : après une mise à jour de Steam, il peut revérifier ses fichiers.
  const appidSteam = j.installation?.boutique?.source === 'steam' ? j.installation.boutique.cle : null;
  const jeuEpic = j.installation?.boutique?.source === 'epic';
  const message = m.steam_mis_a_jour
    ? 'La boutique a mis le jeu à jour depuis ce mod : les fichiers qu’elle a déjà changés restent tels quels ; les autres fichiers d’origine sont remis, et elle pourra ensuite tout revérifier.'
    : 'Les fichiers d’origine du jeu sont remis en place. Un fichier du mod que tu as modifié est gardé (et copié de côté).';
  // M2c : un mod posé d'après Firehouse dit ce que son retrait peut faire aux parties (noté à la pose : lu hors ligne).
  const parties = m.sauvegardes?.trim() ? `\n\n💾 Tes parties : ${m.sauvegardes.trim()}` : '';
  // M3a : un OUTIL (REFramework…) se dit comme tel ; le cœur refuse son retrait tant qu'un mod posé l'exige.
  const titre = m.outil ? `🧰 Retirer « ${m.mod_nom} » ?` : `🧩 Retirer « ${m.mod_nom} » ?`;
  const texte = m.outil ? 'Frogtend retire cet outil du dossier du jeu. Aucun mod de ce jeu ne s’en sert plus.' : message + parties;
  // Lot LO : le lanceur de la boutique ouvert, dit en une ligne (jamais un refus) ; « Remettre le jeu comme avant »
  // (une pose interrompue) est une remise en état.
  const lanceur = ligneLanceur(await pLanceur, m.etat === 'installe' ? 'retrait' : 'remise');
  if (!(await confirmer(titre, { message: lanceur ? `${texte}\n\n${lanceur}` : texte, libelleValider: 'Retirer' }))) return false;
  try {
    const r = await avecAbriAvant(id, 'avant_mod', () => api.modDesinstaller(id, m.cle), { jeuPc: aDesEmplacements(tele.jeux[id]?.plateforme) });
    if (r === undefined) return false;
    // M2c : un mod de Nexus (posé d'après Firehouse) se dit en nombres, jamais en noms de fichiers techniques ; les autres
    // gardent le compte rendu d'avant.
    if (m.domaine)
      toast(
        `🧩 « ${m.mod_nom} » retiré${r.gardes.length ? ` ; ${r.gardes.length} fichier(s) que tu avais modifié(s) gardé(s) de côté` : ''}${r.laisses_a_la_boutique.length ? ` ; ${r.laisses_a_la_boutique.length} fichier(s) laissé(s) à la boutique (sa mise à jour)` : ''}.`,
      );
    else
      toast(
        `🧩 « ${m.mod_nom} » retiré${r.gardes.length ? ` ; gardé(s) car modifié(s) : ${r.gardes.join(', ')}` : ''}${r.laisses_a_la_boutique.length ? ` ; laissé(s) à la boutique (sa mise à jour) : ${r.laisses_a_la_boutique.join(', ')}` : ''}.`,
      );
    // M2c : des réglages qui allumaient le mod avaient déjà disparu (dit simplement : leur nombre, jamais un nom technique).
    const absentes = texteLignesAbsentes(r.lignes_absentes?.length ?? 0);
    if (absentes) toast(absentes, 'alerte');
    // M3a : un réglage d'outil changé ou disparu entre-temps : rien n'y a été touché (dit, en nombre).
    const reglages = texteReglagesLaisses(r.ini_laissees ?? 0);
    if (reglages) toast(reglages, 'alerte');
    // M3a : le dernier mod qui exigeait un outil est retiré : l'outil reste, sauf si la personne dit oui.
    if (m.outils_requis?.length) await proposerRetraitOutils(id, m.outils_requis);
    // Après une mise à jour de Steam, les fichiers d'origine remis peuvent être d'une version d'avant : Steam les
    // répare (« Vérifier l'intégrité »), avec l'accord de la personne — au bureau (la fenêtre de Steam se pilote à
    // la souris).
    if (appidSteam && (m.steam_mis_a_jour || r.laisses_a_la_boutique.length)) {
      const texte = 'Steam a mis le jeu à jour depuis ce mod : certains fichiers remis peuvent dater d’avant. Steam peut les vérifier et remettre les siens (« Vérifier l’intégrité des fichiers »).';
      if (auCanape()) await informer('🛠 À faire sur l’écran du PC', `${texte} Dans Steam : clic droit sur le jeu ▸ Propriétés ▸ Fichiers installés ▸ Vérifier l’intégrité.`);
      else if (await confirmer('🛠 Faire vérifier le jeu par Steam ?', { message: texte, libelleValider: 'Ouvrir la vérification dans Steam' }))
        await api.steamOuvrir(appidSteam, 'verifier').catch((e) => toast(`Steam ne s’ouvre pas : ${motifDuRefus(e)}`, 'erreur'));
    }
    // Un jeu Epic : Epic n'a pas d'adresse « vérifier » connue — le geste est seulement dit (jamais inventé).
    if (jeuEpic && (m.steam_mis_a_jour || r.laisses_a_la_boutique.length)) await informer('🛠 Si le jeu ne démarre plus', TEXTE_VERIFIER_EPIC);
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}

/** M3b : retire un mod confié à Fluffy — le geste « désactive « X » dans Fluffy » montré d'abord (au canapé : à la souris,
 * sur l'écran du PC ; l'indice de Fluffy dit s'il y en a un), puis un OUI explicite ; jamais de retrait automatique. Le
 * cœur ne retire que l'archive déposée par Frogtend, si elle n'a pas changé. Pas d'abri : rien n'est touché au jeu. */
async function retirerModConfie(id: number, m: ModInstalle): Promise<boolean> {
  await informer('✋ D’abord, dans Fluffy Mod Manager', texteGesteRetraitConfie(m.mod_nom, auCanape(), !!m.indice_actif));
  const q = questionRetraitConfie(m.mod_nom);
  if (!(await confirmer(q.titre, { message: q.message, libelleValider: 'Oui, je l’ai désactivé' }))) return false;
  try {
    const r = await api.modDesinstaller(id, m.cle, true);
    toast(texteRetraitConfie(m.mod_nom, r), r.archive_changee ? 'alerte' : undefined);
    if (m.outils_requis?.length) await proposerRetraitOutils(id, m.outils_requis);
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}

/** M3a : après le retrait d'un mod, chaque outil qu'il exigeait et dont plus aucun mod ne se sert est PROPOSÉ au retrait
 * (jamais retiré sans le oui de la personne ; « Garder » le laisse, prêt pour un prochain mod). M3b : un outil installé
 * pour tout le PC (Fluffy) n'est proposé que si plus aucun mod ne lui est confié, dans AUCUN jeu. */
async function proposerRetraitOutils(id: number, cles: string[]) {
  const pc = await api.modsOutilsPc().catch(() => null);
  for (const o of (pc?.outils ?? []).filter((x) => cles.includes(x.cle) && outilPcRetirable(x))) {
    const oui = await confirmer(`🧰 Retirer aussi « ${o.nom} » ?`, {
      message: 'Plus aucun mod ne lui est confié, dans aucun jeu. Le retirer aussi ? Sinon, il reste installé pour tout le PC, prêt pour un prochain mod.',
      libelleValider: 'Retirer l’outil',
    });
    if (!oui) continue;
    try {
      await api.modsOutilPcRetirer(o.cle);
      toast(`🧰 « ${o.nom} » retiré ; son dossier reste, avec ses réglages.`);
    } catch (e) {
      toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    }
  }
  // M3c : les outils libérés partent ENSEMBLE, sur UNE question (« Tout retirer » / « Tout garder »), dans l'ordre des
  // dépendants (paquets d'effets, effets standards, puis ReShade), sous UN abri des parties : jamais d'effets orphelins.
  const poses = await api.modsInstalles(id).catch(() => null);
  if (!poses) return;
  const lot = outilsARetirerEnsemble(poses, cles);
  if (!lot.length) return;
  const q = questionRetraitOutils(lot);
  const c = await choisir<'tout' | 'garder'>(
    q.titre,
    [
      { valeur: 'tout', libelle: lot.length > 1 ? '🗑 Tout retirer' : '🗑 Retirer l’outil' },
      { valeur: 'garder', libelle: lot.length > 1 ? '✋ Tout garder' : '✋ Le garder' },
    ],
    q.message,
  );
  // Fermer la question = garder (jamais un retrait sans oui).
  if (c !== 'tout') return;
  let retires = 0;
  try {
    const r = await avecAbriAvant(
      id,
      'avant_mod',
      async () => {
        for (const o of lot) {
          await api.modDesinstaller(id, o.cle);
          retires++;
        }
        return true;
      },
      { jeuPc: aDesEmplacements(tele.jeux[id]?.plateforme) },
    );
    if (r !== undefined) toast(lot.length > 1 ? `🧰 ${lot.length} outils retirés.` : '🧰 Outil retiré.');
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}${retires ? ` (${retires} outil${retires > 1 ? 's' : ''} sur ${lot.length} déjà retiré${retires > 1 ? 's' : ''})` : ''}`, 'erreur');
  }
}

/** ⬇ Un mod proposé par Firehouse : installé d'un clic (accord chiffré), sinon sa page ouverte (au bureau). `true` :
 * installé. */
export async function installerModPropose(id: number, m: ModJeu): Promise<boolean> {
  const j = tele.jeux[id];
  if (!j) return false;
  // Un jeu de boutique (Steam, GOG) : posé dans son dossier chez la boutique, mais tout ce que Frogtend garde
  // (originaux, manifestes) reste dans ses données ; à la racine du jeu seulement ; risque d'un jeu en ligne demandé
  // avant (le cœur le revérifie).
  const boutique = j.installation?.boutique?.source ?? null;
  const f = fichierInstallable(m);
  const page = adresseWeb(m.consignes_url) ?? adresseWeb(m.page) ?? adresseWeb(m.url);
  if (!f) {
    // À la main : la page, au bureau (au canapé, le navigateur passerait derrière la télé).
    const nexus = pageNexus(m.url) ?? pageNexus(m.page);
    if (!page) {
      await informer(`🔗 ${m.nom}`, raisonSansClic(m));
    } else if (await seulementAuBureau(`Ouvrir la page de « ${m.nom} »`)) {
      // Dit par la fenêtre.
    } else if (nexus) {
      // Nexus (lot 0.82.0) : « Mod Manager Download » sur le site renvoie le fichier à Frogtend, pour CE jeu.
      if (
        await confirmer(`🔗 ${m.nom}`, {
          message: [
            m.description ? `Ce qu’il fait (en anglais) : ${m.description}` : '',
            'Ce mod est sur Nexus Mods : sur sa page, clique « Mod Manager Download » ; Frogtend le reçoit et te demande ton accord avant de l’installer dans ce jeu.',
          ]
            .filter(Boolean)
            .join('\n\n'),
          libelleValider: '🌐 Ouvrir sur Nexus',
        })
      )
        await ouvrirSurNexus(id, m.nom);
    } else if (
      await confirmer(`🔗 ${m.nom}`, {
        message: [m.description ? `Ce qu’il fait (en anglais) : ${m.description}` : '', raisonSansClic(m)].filter(Boolean).join('\n\n'),
        libelleValider: '🌐 Ouvrir la page',
      })
    ) {
      await ouvrirPageWeb(page);
    }
    return false;
  }
  // Un mod « à confirmer » : la page dit où le poser ; au canapé, à faire depuis l'écran du PC — dit AVANT le risque
  // (rien à lire pour un mod qui ne se posera pas d'ici). Lire les consignes ramène à la même question.
  if (f.a_confirmer && auCanape()) {
    await seulementAuBureau(`Installer « ${m.nom} » (la page dit où le poser)`);
    return false;
  }
  // Lot LO (Seb, 15/12) : un accord de pose suivra — le lanceur de la boutique est lu tout de suite (sans l'attendre).
  // Pas avant : une page à ouvrir, ou « au bureau seulement », n'écrit rien dans le jeu.
  const pLanceur = lireLanceur(id, boutique);
  // Tout jeu PC : le risque D'ABORD — un refus n'a pas à faire choisir l'emplacement pour rien. Un anti-triche connu
  // (Seb, 08/12) : permis, sa ligne dite dans l'accord ; un jeu de boutique en ligne ou inconnu : la question d'avant.
  const a = await accordModSteam(id, !!boutique);
  if (a === null) return false;
  const risque = a.accepte;
  let programme = false;
  while (f.a_confirmer) {
    const o = await choisir<'racine' | 'programme' | 'page'>(
      `🧩 Où poser « ${m.nom} » ?`,
      [
        { valeur: 'page', libelle: '📖 Lire les consignes de la page d’abord' },
        { valeur: 'racine', libelle: '📁 Dans le dossier du jeu' },
        // Un jeu de boutique : Frogtend ne connaît pas son programme (la boutique le lance) — la racine seulement.
        ...(boutique ? [] : [{ valeur: 'programme' as const, libelle: '🎮 À côté du programme du jeu', detail: 'si la page dit « à côté de l’exe »' }]),
      ],
      'La page du mod dit où le poser. En cas de doute, lis-la d’abord.',
    );
    if (!o) return false;
    if (o === 'page') {
      await ouvrirPageWeb(f.consignes_url ?? page);
      continue;
    }
    programme = o === 'programme';
    break;
  }
  // Lot LO : le lanceur de la boutique ouvert, dit en une ligne (jamais un refus) ; une erreur : rien.
  const lanceur = await pLanceur;
  const message = [
    m.description ? `Ce qu’il fait (en anglais) : ${m.description}` : '',
    `Taille : ${taille(f.taille)}, téléchargé depuis la page de l’auteur (GitHub).`,
    ...avertissements(f),
    ligneAntiTriche(a.ligne),
    // Seb (30/12) : un jeu dont on ne sait rien — une ligne discrète, plus de fenêtre.
    a.note ?? '',
    ligneGardeDeCote(boutique),
    ligneLanceur(lanceur),
  ]
    .filter(Boolean)
    .join('\n\n');
  // ZR1-f1 (point 6) : un mod qui demande aussi des options de lancement (`options_liees`, des ARGUMENTS) : une ligne
  // par option dans le MÊME accord, avec une case (cochée seulement si l'option est conseillée) quand elle peut être
  // ajoutée à cette copie ; sinon, le mod sera posé sans elle (dit). Rien n'est ajouté avant le oui, ni si la pose
  // échoue.
  // Relecture : l'accord n'attend jamais Firehouse plus de 2 s (sans réponse : le mod sera posé sans ses options, dit).
  const liees = m.options_liees?.length ? elementsOptionsLiees(m.options_liees, await propositionsBornees(id, true)) : null;
  let choisies: string[] = [];
  if (liees?.elements.length) {
    // Relecture I1 : comme `accordPropositions` — les pertes annoncées en alertes, l'anti-triche avec elles, et le focus
    // d'office sur « Annuler » dès qu'une alerte est dite ou qu'une case est cochée d'office.
    const antiTriche = ligneAntiTriche(a.ligne);
    const alertes = liees.alertes.length ? [antiTriche, ...liees.alertes].filter(Boolean) : [];
    const lignes = message.split('\n\n').filter((x) => !(alertes.length && antiTriche && x === antiTriche));
    const r = await accord<string>(`🧩 Installer « ${m.nom} » ?`, { lignes, alertes, elements: liees.elements, libelleValider: '⬇ Télécharger et installer', focusAnnuler: liees.focusAnnuler });
    if (r === null) return false;
    choisies = r;
  } else if (!(await confirmer(`🧩 Installer « ${m.nom} » ?`, { message, libelleValider: '⬇ Télécharger et installer' }))) return false;
  if (!(await proposerCopieAvantMod(id))) return false;
  try {
    const b = await avecAbriAvant(id, 'avant_mod', () => avecProgres(`Installation de « ${m.nom} » (ne ferme pas Frogtend)`, false, (suivi) => api.modInstaller(id, m.nom, f.nom, programme, suivi, risque)), {
      jeuPc: aDesEmplacements(tele.jeux[id]?.plateforme),
    });
    if (b === undefined) return false;
    toast(`🧩 « ${m.nom} » installé : ${b.ajoutes} fichier(s) ajouté(s), ${b.remplaces} remplacé(s) (gardés de côté).`);
    if (liees?.proposees.length) await poserOptionsLiees(id, liees.proposees, choisies, m.nom);
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}

/** ZR1-f1 (point 6) : après la pose d'un mod, ajoute les options qu'il demande et que la personne a cochées, par la
 * MÊME commande que la fenêtre des options (le cœur revérifie ; une décochée est notée « laissée de côté »). Un refus :
 * dit, le mod reste posé. */
async function poserOptionsLiees(id: number, proposees: string[], choisies: string[], modLie: string) {
  try {
    // Relecture I2 : le mod qui les demande est rangé avec elles.
    const l = await api.optionsLancementPoser(id, proposees, choisies, modLie);
    // Le résultat relu, pas le retour : seules les options vraiment rangées sont annoncées.
    const posees = choisies.filter((c) => l?.options.some((o) => o.valeur.toLowerCase() === c.toLowerCase()));
    if (posees.length) toast(posees.length > 1 ? `⌨ ${posees.length} options ajoutées au démarrage du jeu.` : `⌨ Option ${posees[0]} ajoutée au démarrage du jeu.`);
    else if (choisies.length) toast('Le mod est posé, mais l’option n’a pas pu être ajoutée.', 'erreur');
  } catch (e) {
    toast(`Le mod est posé, mais l’option n’a pas pu être ajoutée : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Un jeu PC lancé sans émulateur (ses mods, son plein écran, sa manette → clavier). */
export function jeuPcSansEmulateur(id: number): boolean {
  const j = tele.jeux[id];
  return !!j?.installation && !j.installation.fichier_du_jeu && !pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, j.plateforme, id);
}

/** Contrat 1.68 : peut-on POSER une table Cheat Engine dans ce jeu ? Le miroir de `dossier_tables_du_jeu` du cœur : un
 * jeu PC installé (pas un jeu d'émulateur), installé par Frogtend ou par Steam, GOG ou Epic. */
export function tablesCePossibles(id: number): boolean {
  const j = tele.jeux[id];
  return !!j?.installation && !j.installation.fichier_du_jeu && jeuPcSansEmulateur(id) && boutiqueAccepteLesMods(j.installation.boutique?.source);
}

/** Le menu « ⚙ Gérer le jeu » : toutes les actions possibles sur un jeu du PC, au même endroit, bien visibles. */
/** Lot M1 : ce jeu a-t-il des mods de Vortex à montrer (posés, retirés ou un retrait interrompu) ? Un échec : non. */
async function modsDeVortex(id: number): Promise<boolean> {
  try {
    return blocVortexVisible(await api.modsVortexEtat(id));
  } catch {
    return false;
  }
}

/** Revue TM1 : un jeu PC où Frogtend ne pose pas (encore) de mods, mais où restent des mods de Vortex à retirer — la
 * page « 🎯 Triches et mods » lui garde alors « 🧩 Installés » (le retrait du lot M1). Lecture locale, une fois ; un
 * échec : non. Les mods posés par Frogtend ne sont PAS lus ici : leur lecture par le cœur peut reprendre une mise à
 * jour abandonnée (une écriture dans le jeu), jamais faite pour un jeu où Frogtend ne pose pas de mods. */
export async function restesModsPc(id: number): Promise<boolean> {
  if (modsPcPossibles(id) || !jeuPcSansEmulateur(id)) return false;
  return modsDeVortex(id);
}

export async function gererJeu(id: number) {
  const j = tele.jeux[id];
  // Le jeu importé par une AUTRE personne de ce PC : elle seule le gère (✅ Seb 20/10).
  if (!j || j.d_un_autre) return;
  type Action = 'jouerAvec' | 'autreVersion' | 'installer' | 'refaire' | 'lanceur' | 'version' | 'emulateur' | 'image' | 'etats' | 'effet' | 'patchs' | 'triches' | 'succes' | 'boutons' | 'commandes' | 'figer' | 'pleinEcran' | 'clavier' | 'optionsLancement' | 'reglagesConseilles' | 'abri' | 'parties' | 'delier' | 'retirer' | 'reglagesSwitch';
  const options: { valeur: Action; libelle: string; detail?: string }[] = [];
  if (j.etat === 'telecharge' && !j.installation) options.push({ valeur: 'installer', libelle: '📦 Installer le jeu' });
  // 0.229.1 (MK8 Deluxe, 26/11) : un jeu d'émulateur pris pour un jeu PC (installation « aucune » sans lanceur) — la
  // refaire, sans rien retélécharger ni effacer. Le cœur relit sa fiche et décide.
  const aRefaire = refaireAVerifier(id, j) && (await api.installationRefaisable(id).catch(() => false));
  if (aRefaire) options.push({ valeur: 'refaire', ...OPTION_REFAIRE });
  // Un jeu d'une boutique (Steam) : c'est elle qui le lance, l'installe et le désinstalle ; Frogtend n'écrit rien dans
  // son dossier (ni mods, ni abri pour l'instant).
  const deBoutique = !!j.installation?.boutique;
  // (Pas pour un jeu d'émulateur à refaire : ses « programmes » ne le lanceraient pas.)
  if (j.installation && !j.installation.fichier_du_jeu && !deBoutique && !aRefaire)
    options.push({ valeur: 'lanceur', libelle: '🎯 Changer ce qui lance le jeu' });
  const versions = j.installation?.versions ?? [];
  // Au canapé, pas de bouton « Jouer avec… » : une autre version (ou un autre émulateur) pour CETTE partie, par Y.
  if (auCanape() && j.installation && !deBoutique && (versions.length > 1 || emulateursDuJeu(j.plateforme).liste.length > 1))
    options.push({ valeur: 'jouerAvec', libelle: '▶ Jouer avec…', detail: 'une autre version ou un autre émulateur, pour cette partie' });
  // Un jeu de Firehouse (ROM, image disque) : ses autres versions (régions) s'ajoutent depuis sa fiche.
  if (!auCanape() && id > 0 && !deBoutique && !aCartes(j.plateforme) && j.etat === 'telecharge' && !!j.installation?.fichier_du_jeu)
    options.push({ valeur: 'autreVersion', libelle: '➕ Ajouter une autre version', detail: 'sur la fiche du jeu, version par version' });
  if (versions.length > 1 && j.installation) {
    const courante = versions.find((v) => estCourante(v, j.installation!));
    options.push({ valeur: 'version', libelle: '📀 Version', detail: `${courante ? libelleVersion(courante) : '?'} (${versions.length} versions)` });
  }
  const s = emulateursDuJeu(j.plateforme);
  if (s.liste.length) {
    const e = pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, j.plateforme, id);
    options.push({
      valeur: 'emulateur',
      libelle: '🕹 Émulateur',
      detail: `${e?.nom || e?.programme || ''}${etat.pc.emulateursJeux[String(id)] ? ' (propre à ce jeu)' : ' (comme la console)'}`,
    });
    // Un jeu lancé par RetroArch, BigPEmu ou Ryubing (`Ryujinx.exe`) : son effet d'image (télé d'époque, image
    // adoucie… ; lot 4a, 11/11 ; Ryubing lot 5).
    if (/(^|[\\/])(retroarch|bigpemu|ryujinx)[^\\/]*\.exe$/i.test(e?.programme ?? '')) {
      const v = effetImage(id, j.plateforme);
      const exemples = /(^|[\\/])ryujinx[^\\/]*\.exe$/i.test(e?.programme ?? '') ? 'contours lissés, image plus nette…' : 'télé d’époque, pixels nets…';
      const origine = etat.profil.image.jeux[String(id)] !== undefined ? 'pour ce jeu' : v !== undefined ? 'comme la console' : exemples;
      options.push({ valeur: 'effet', libelle: '🖼 Effet d’image', detail: `${libelleEffet(v)} (${origine})` });
    }
    // Un jeu PS3 lancé par RPCS3 : son image et sa fluidité (✅ Seb 19/10 : « shaders = les deux »).
    if (j.installation && /(^|[\\/])rpcs3\.exe$/i.test(e?.programme ?? '')) {
      options.push({ valeur: 'image', libelle: '🎨 Image et fluidité', detail: 'résolution, saccades, netteté — pour ce jeu' });
      // Les sauvegardes rapides PS3 sont retirées (✅ Seb 03/11 : redémarrage puis écran noir) : seulement de quoi
      // remettre le réglage d'origine à un jeu où le mode compatible est encore posé.
      const ec = await api.rpcs3EtatsCompatibles(id).catch(() => null);
      if (ec?.[0] && ec[1]) options.push({ valeur: 'etats', libelle: '💾 Remettre la fluidité d’origine', detail: 'le mode « sauvegardes rapides » est encore actif pour ce jeu' });
      // Ses patchs (contrat 1.18 ; ✅ Seb 19/10).
      options.push({ valeur: 'patchs', libelle: '🩹 Retouches du jeu (patchs)', detail: 'moins de flou, plus d’images par seconde… — pour ce jeu' });
    }
  }
  // Un jeu lancé sans émulateur (jeu PC) : jouer à la manette, son plein écran au lancement, le figer pendant le menu.
  // « Commandes » ne concerne que les émulateurs : pas pour lui (deux entrées « manette » se confondraient).
  const pcSansEmulateur = jeuPcSansEmulateur(id);
  if (!pcSansEmulateur) options.push({ valeur: 'commandes', libelle: '🎮 Commandes', detail: libelleCommandes(etat.profil.commandes[String(id)]) });
  // Les boutons de la manette et ceux de la manette d'origine (lot 4d ; au bureau ET au canapé).
  // Un jeu PC : seulement s'il a une correspondance manette → clavier (sinon il lit la manette lui-même).
  const avecClavier = Object.values(nettoyer(etat.profil.clavier[String(id)]) ?? {}).some(Boolean);
  if ((j.installation || j.etat === 'telecharge') && (!pcSansEmulateur || avecClavier))
    options.push({ valeur: 'boutons', libelle: '🗺 Voir les boutons', detail: pcSansEmulateur ? 'ta manette et le clavier — pour ce jeu' : 'ta manette et celle d’origine — pour ce jeu' });
  // Au canapé, un jeu Switch : ses mises à jour, DLC et mods se règlent à la manette (✅ Seb 18/11 : « Il faut pouvoir
  // faire des réglages depuis le canapé voyons ») ; au bureau, c'est le panneau du jeu.
  // Les mods ont leur propre page (« 🎯 Triches et mods », ci-dessous) : ici, les mises à jour et DLC.
  if (auCanape() && j.installation && j.plateforme === 'Nintendo Switch')
    options.push({ valeur: 'reglagesSwitch', libelle: '⚙ Réglages du jeu (mises à jour, DLC)', detail: 'allumer ou éteindre les mises à jour et DLC — pour toute la maison' });
  // TM1 (décision de Seb, 16/12) : UNE seule entrée « 🎯 Triches et mods » pour tout jeu installé — jeu PC (mods,
  // packs, trainer, Cheat Engine) comme jeu d'émulateur (codes de triche ; un jeu Switch : ses mods aussi), au bureau ET
  // au canapé. Un jeu Switch : le nombre de mods vu en dernier par ce profil, sans jamais faire attendre le menu.
  if (j.installation) {
    const sorte = sorteTM(j, modsPcPossibles(id), await restesModsPc(id));
    let n: number | undefined;
    if (sorte === 'switch') {
      n = nombreDeModsVu(id);
      if (n === undefined) void nombreDeModsSwitch(id);
    }
    options.push({ valeur: 'triches', libelle: '🎯 Triches et mods', detail: detailTrichesEtMods(sorte, jeuPcSansEmulateur(id), n) });
  }
  // Lot S3 (Seb 23/11) : au canapé, un jeu PC — l'abri de ses parties après chaque partie se règle à la manette.
  if (auCanape() && aDesEmplacements(j.plateforme)) {
    // Lot M1 : les mods posés par Vortex s'y retirent et s'y remettent aussi, à la manette — dit seulement s'il y en a.
    const vortex = j.installation ? await modsDeVortex(id) : false;
    options.push({
      valeur: 'reglagesSwitch',
      libelle: '⚙ Réglages du jeu',
      detail: `${vortex ? '🧩 mods posés par Vortex · ' : ''}🛟 mettre mes parties à l’abri après chaque partie (pour tous tes jeux PC) : ${etat.profil.parties?.abriApresPartie !== false ? 'oui' : 'non'}`,
    });
  }
  if (pcSansEmulateur) {
    options.push({
      valeur: 'clavier',
      libelle: '🕹 Jouer à la manette (jeu fait pour le clavier)',
      detail: libelleClavier(nettoyer(etat.profil.clavier[String(id)])),
    });
    options.push({ valeur: 'pleinEcran', libelle: '🖥 Plein écran au lancement', detail: libellePleinEcran(etat.profil.pleinEcran[String(id)]) });
    options.push({
      valeur: 'figer',
      libelle: '❄ Figer le jeu pendant le menu de Frogtend',
      detail: etat.profil.figer.includes(String(id)) ? 'oui (le jeu s’arrête pendant le menu)' : 'non (le jeu continue derrière le menu)',
    });
    // ZR1-d/e (✅ Seb 18/12) : ses options de lancement (pour ce PC), au bureau ET au canapé ; le cœur dit si elles
    // peuvent s'appliquer à ce jeu. S1 (relecture du 18/12) : l'entrée n'apparaît que si le jeu en a, si le mode avancé
    // du profil est allumé (ou si leur fichier est abîmé) ; une lecture qui échoue : l'entrée, avec « ? ».
    // ZR1-f1 : visible AUSSI quand Firehouse propose une option applicable à cette copie (« 1 proposée ») ; Firehouse
    // injoignable ou lent (le menu n'attend jamais le réseau plus de 2 s) : l'entrée suit les règles d'avant.
    // ZR2 (✅ Seb 22/12) : ses réglages conseillés par Firehouse, juste dessous, lus dans la même attente bornée (au
    // bureau ET au canapé, par ce même menu). Visible s'il y a un réglage proposable ou appliqué ; une lecture qui
    // échoue : l'entrée, avec « ? ».
    const [opts, fh] = await Promise.all([api.optionsLancement(id).catch(() => null), firehouseBorne(id)]);
    const props = fh.options;
    if (entreeOptionsVisible(opts, props)) options.push({ valeur: 'optionsLancement', libelle: '⌨ Options de lancement', detail: detailOptions(opts, props) });
    if (entreeReglagesVisible(fh.reglages)) options.push({ valeur: 'reglagesConseilles', libelle: '🔧 Réglages conseillés', detail: detailReglages(fh.reglages) });
  }
  if (j.installation && !deBoutique)
    options.push({ valeur: 'abri', libelle: '🛟 Mettre mes parties à l’abri', detail: 'une copie de ce qui a changé depuis l’installation' });
  // Ses succès en détail (lot C ; au bureau ET au canapé, ✅ Seb 21/10) : un jeu Steam, ou un jeu d'émulateur
  // (RetroAchievements, lot C3).
  const ra = !!j.installation && !pcSansEmulateur ? await api.raEtat().catch(() => null) : null;
  const raRelie = !!ra?.cle_enregistree && !!ra?.compte;
  if (j.installation?.boutique?.source === 'steam' || j.installation?.boutique?.source === 'gog' || raRelie)
    options.push({ valeur: 'succes', libelle: '🏆 Succès', detail: 'la liste, obtenus et à obtenir' });
  // Un jeu Steam : ses parties que Steam garde pour son nuage (lot B2, lecture seule chez Steam).
  if (j.installation?.boutique?.source === 'steam')
    options.push({ valeur: 'abri', libelle: '🛟 Mettre mes parties à l’abri', detail: 'une copie de ses parties (nuage de Steam et dossiers du jeu)' });
  // Où sont ses parties (lot S1 ; au bureau ET au canapé, lecture seule) : un jeu PC, quelle que soit sa boutique.
  if (aDesEmplacements(j.plateforme))
    options.push({ valeur: 'parties', libelle: '📁 Où sont mes parties', detail: 'les dossiers où ce jeu range ses parties sur ce PC' });
  // Un jeu importé relié à une fiche de Firehouse (contrat 1.21) : le lien se défait d'ici aussi.
  if (estImporte(j) && j.fiche)
    options.push({ valeur: 'delier', libelle: '🔗 Ce n’est pas ce jeu (ne plus relier)', detail: 'ton fichier ne bouge pas : il perd seulement la fiche de Firehouse' });
  // Retirer (et désinstaller) reste au bureau (✅ Seb 19/10) : il efface, et le désinstalleur se pilote à la souris.
  if (j.etat === 'telecharge' && !auCanape() && !deBoutique)
    options.push(
      estImporte(j)
        ? { valeur: 'retirer', libelle: '🗑 Retirer de la ludothèque', detail: 'ses fichiers restent sur ton disque' }
        : { valeur: 'retirer', libelle: '🗑 Retirer du PC (désinstaller)', detail: 'tes parties sont copiées à l’abri d’abord' },
    );
  // Un chemin de dossier ne dit rien à 3 m de la télé.
  const c = await choisir<Action>(`⚙ Gérer « ${j.titre} »`, options, auCanape() ? undefined : `Rangé dans ${j.installation?.dossier ?? j.dossier}`);
  if (c === 'jouerAvec') await jouerAvec(id);
  // Vers les versions de SA fiche : la page y descend elle-même une fois chargée (`?vers=versions`).
  else if (c === 'autreVersion') await goto(`/jeu/${id}?vers=versions`);
  else if (c === 'installer') await installer(id);
  else if (c === 'refaire') {
    try {
      await refaire(id, { annuler: (x) => api.installationAnnuler(x), recharger: apresChangement, installer });
    } catch (e) {
      toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    }
  }
  else if (c === 'lanceur') await choisirLanceur(id);
  else if (c === 'version') await choisirVersionParDefaut(id);
  else if (c === 'emulateur') await choisirEmulateurDuJeu(id);
  else if (c === 'image') await choisirImagePs3(id);
  else if (c === 'etats') await choisirEtatsCompatibles(id);
  else if (c === 'effet') {
    const e = pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, j.plateforme, id);
    if (e?.programme) await choisirEffetImage(id, e.programme);
  }
  else if (c === 'patchs') await choisirPatchsPs3(id);
  else if (c === 'triches') {
    // Au bureau, le focus reviendra sur « 🎯 Triches et mods » (fiche ou panneau) ; au canapé, retour à la grille (elle
    // reprend sa place elle-même) : rien à retenir, sinon « Réglages du jeu » ouvert plus tard volerait le focus.
    if (!auCanape()) retenirRetourTriches(id);
    await goto(adresseTrichesEtMods(id, auCanape()));
  }
  else if (c === 'succes')
    // Au canapé, sous /taodbox : le mode canapé (manette, plein écran) reste actif. Le jeu DU PC : son jeu Steam, ou
    // RetroAchievements pour un jeu d'émulateur (le cœur choisit).
    await goto(`${auCanape() ? '/taodbox' : ''}/succes?jeu=${id}&titre=${encodeURIComponent(j.titre)}`);
  else if (c === 'reglagesSwitch') await goto(`/taodbox/reglages?jeu=${id}&titre=${encodeURIComponent(j.titre)}`);
  else if (c === 'parties') await goto(`${auCanape() ? '/taodbox' : ''}/parties?jeu=${id}&titre=${encodeURIComponent(j.titre)}`);
  else if (c === 'boutons') await goto(`${auCanape() ? '/taodbox' : ''}/boutons?jeu=${id}&titre=${encodeURIComponent(j.titre)}`);
  else if (c === 'commandes') await choisirCommandes(id);
  else if (c === 'figer') await choisirFiger(id);
  else if (c === 'pleinEcran') await choisirPleinEcran(id);
  else if (c === 'clavier') await choisirClavier(id);
  else if (c === 'optionsLancement') await ouvrirOptionsLancement(id);
  else if (c === 'reglagesConseilles') await ouvrirReglagesConseilles(id);
  else if (c === 'abri') await (deBoutique ? mettreALAbriSteam(id) : mettreALAbri(id));
  else if (c === 'delier') await delier(j);
  else if (c === 'retirer') await retirer(j);
}

/** ZR1-d/e (✅ Seb 18/12) : la fenêtre « ⌨ Options de lancement » d'un jeu PC (au bureau et au canapé). Le cœur dit si
 * elles peuvent s'appliquer et si le mode avancé de la personne est allumé ; l'anti-triche du jeu (lu dans son dossier)
 * est dit AVANT d'ajouter, sans bloquer. */
export async function ouvrirOptionsLancement(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  let liste;
  try {
    liste = await api.optionsLancement(id);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return;
  }
  // ZR1-f1 : les options proposées par Firehouse, attendues au plus 2 s (relecture I2) ; sans réponse, la fenêtre
  // s'ouvre sans elles et le dit (relecture I3).
  const propositions = await propositionsBornees(id, true);
  const aProposer = proposables(propositions).length > 0;
  // L2 : le risque croisé (détection locale ET Firehouse), comme pour Cheat Engine ; inconnu ou illisible : dit aussi.
  // ZR1-f1 : lu aussi quand Firehouse propose des options (dit DANS l'accord).
  const risque = (liste.mode_avance && liste.applicable) || aProposer ? phraseAntiTricheOption(await api.cheatengineRisque(id).catch(() => null)) : null;
  await optionsLancement(`⌨ Options de lancement de « ${j.titre} »`, {
    liste,
    antiTriche: liste.mode_avance && liste.applicable ? risque : null,
    canape: auCanape(),
    retirer: (v) => api.optionsLancementRetirer(id, v),
    ajouter: (v) => api.optionsLancementAjouter(id, v),
    repartir: () => api.optionsLancementRepartir(id),
    propositions,
    titreJeu: j.titre,
    antiTricheAccord: aProposer ? risque : null,
    poser: (proposees, choisies) => api.optionsLancementPoser(id, proposees, choisies),
    relirePropositions: () => api.optionsLancementPropositions(id).catch(() => null),
    propositionsInjoignables: propositions === null,
  });
}

/** ZR2 (✅ Seb 22/12) : la fenêtre « 🔧 Réglages conseillés » d'un jeu PC (au bureau et au canapé). Les réglages sont
 * relus (bornés) à l'ouverture ; sans réponse, la fenêtre s'ouvre et le dit. Appliquer ou remettre comme avant : les
 * parties à l'abri d'abord (`avant_reglage`, « 🛟 Tes parties d'abord… ») ; seulement des réglages laissés de côté (rien
 * de coché) : rien n'est écrit dans le jeu, donc pas d'abri. */
export async function ouvrirReglagesConseilles(id: number) {
  const j = tele.jeux[id];
  if (!j) return;
  // Relus à l'ouverture (bornés) ; Firehouse muet : les réglages déjà appliqués, lus sur ce PC (toujours retirables).
  const reglages = await reglagesBornes(id, true);
  await fenetreReglages(`🔧 Réglages conseillés de « ${j.titre} »`, {
    reglages,
    // `null` : même la lecture sur ce PC a échoué — « illisible », jamais « Firehouse ne répond pas ».
    injoignable: reglages?.injoignable ?? false,
    titreJeu: j.titre,
    canape: auCanape(),
    poser: (proposees, choisies) =>
      choisies.length ? avecAbriAvant(id, 'avant_reglage', () => api.reglagesConseillesPoser(id, proposees, choisies), { jeuPc: true }) : api.reglagesConseillesPoser(id, proposees, choisies),
    retirer: (cle) => avecAbriAvant(id, 'avant_reglage', () => api.reglagesConseillesRetirer(id, cle), { jeuPc: true }),
    // Relire après un échec : Firehouse d'abord, sinon ce PC seul (jamais une liste vide quand des réglages sont posés).
    relire: () => api.reglagesConseilles(id).catch(() => api.reglagesConseilles(id, true).catch(() => null)),
    mettreDeCote: () => api.reglagesConseillesMettreDeCote(id),
  });
}

/** U3 : les avis des options de lancement de la partie en cours, par jeu, redits à son retour. */
const avisOptionsEnAttente = new Map<number, string[]>();

/** Dit un avis des options de lancement (toast « erreur », 6 s) et le garde pour le redire à la fin de la partie. */
export function direAvisOptions(jeu: number, avis: string) {
  const phrase = phraseAvisOptions(avis, tele.jeux[jeu]?.titre ?? 'le jeu', auCanape());
  if (!phrase) return;
  toast(phrase, 'erreur');
  const deja = avisOptionsEnAttente.get(jeu) ?? [];
  if (!deja.includes(phrase)) avisOptionsEnAttente.set(jeu, [...deja, phrase]);
}

/** Au retour de la partie : redit (une fois) les avis gardés pour ce jeu. */
export function redireAvisOptions(jeu: number) {
  const phrases = avisOptionsEnAttente.get(jeu);
  avisOptionsEnAttente.delete(jeu);
  for (const p of phrases ?? []) toast(p, 'erreur');
}

/** Défait le lien d'un jeu importé avec sa fiche de Firehouse (le jeu et ses fichiers ne bougent pas). */
async function delier(j: JeuPc) {
  if (!(await confirmer(`Ne plus relier « ${j.titre} » à sa fiche ?`, { message: 'Ton jeu ne bouge pas : il perd seulement la fiche et les images de Firehouse.', libelleValider: 'Ne plus relier' }))) return;
  try {
    await api.rapprochementDefaire(j.id);
    await rechargerJeuxDuPc();
    await rechargerListe();
    await rechargerPlateformes();
    // La fiche n'est plus montrée : la sélection revient sur la ligne du jeu importé.
    ludo.selection = ludo.jeux.find((x) => x.id === j.id) ?? ludo.selection;
    toast(`« ${j.titre} » n’est plus relié à Firehouse.`);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
  }
}
