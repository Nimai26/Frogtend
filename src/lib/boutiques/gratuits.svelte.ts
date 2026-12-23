// Les jeux offerts (lot 9). Décision de Seb (02/10) : Frogtend essaie de les obtenir TOUT SEUL ; si ça bloque
// (connexion, captcha, page changée), la page de la boutique s'affiche et on finit soi-même. Epic pour commencer.
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type JeuOffert, type Recolte, type RecoltePsPlus } from '$lib/api';
import { confirmer, fermerToast, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat, reglerProfil } from '$lib/etat.svelte';
import { toujoursLeMeme } from './jeu-boutique';

export const gratuits = $state<{
  liste: JeuOffert[];
  enCours: string | null;
  psplusEnCours: boolean;
  boutique: 'gog' | null;
  lectureGog: boolean;
  gogDeconnecte: boolean;
  epicRetenue: { profil: string; retenue: boolean | null } | null;
  epicExpiree: string | null;
  reconnexionEpic: string | null;
}>({
  liste: [],
  enCours: null,
  psplusEnCours: false,
  boutique: null,
  // Lot C4a : une lecture des jeux du compte GOG tourne (`gog.svelte.ts`) : jamais de récupération GOG en même temps
  // (même compte, même navigateur). Ici plutôt que dans `gog.svelte.ts`, qui importe ce module (pas d'import circulaire).
  lectureGog: false,
  // La dernière récupération GOG a trouvé le compte déconnecté (sa fenêtre s'est affichée pour se connecter).
  gogDeconnecte: false,
  // Lot LU2b-1 (Seb 22/12) : la connexion Epic du profil est-elle retenue (« Se souvenir de moi ») ? Lu par la
  // vérification ; en mémoire seulement (jamais sur le disque), et pour CE profil : un autre profil ne le voit jamais.
  epicRetenue: null,
  // Le profil dont la session Epic a été trouvée expirée (la page le dit, le toast y renvoie) ; en mémoire seulement.
  epicExpiree: null,
  // Lot LU2b-1 : « Me reconnecter » tourne pour ce profil (déconnexion du navigateur) : les boutons d'Epic attendent.
  reconnexionEpic: null,
});

/** Ce que Frogtend conseille pour qu'Epic garde la connexion, et le code qu'Epic peut demander (lot LU2b-1). */
export const CONSEIL_SE_SOUVENIR_EPIC =
  'Sur la page d’Epic, coche la case « Se souvenir de moi » (« Remember me ») pour rester connecté. Si Epic te demande un code (reçu par SMS, e-mail ou dans une application), tape-le toi-même sur sa page : Frogtend ne voit jamais ce code, ni ton mot de passe.';

/** La phrase près de « ✅ Connecté à Epic » quand la connexion n'est pas retenue (lot LU2b-1). */
export const PHRASE_EPIC_NON_RETENUE =
  '⚠ Epic ne gardera ta connexion que quelques heures, puis il faudra te reconnecter. Pour l’éviter, clique « Me reconnecter » et coche « Se souvenir de moi » (« Remember me ») sur la page d’Epic.';

/** La phrase de la page quand la session Epic du profil a expiré (le toast y renvoie). */
export const PHRASE_EPIC_EXPIREE =
  '⚠ Ta connexion à Epic a expiré. Clique « Se connecter à Epic » (en général, un clic sur ton compte suffit) et coche « Se souvenir de moi » (« Remember me ») sur la page d’Epic, pour qu’elle dure.';

/** Faut-il prévenir que la connexion Epic ne tiendra que quelques heures (pur, testé) ? Seulement si le compte est
 * connecté ET que « Se souvenir de moi » est absent ; illisible (null) ou inconnu : rien d'inquiétant à dire. */
export function alerteEpicNonRetenue(connecte: boolean, retenue: boolean | null | undefined): boolean {
  return connecte && retenue === false;
}

/** La phrase d'alerte Epic de la page (pur, testé) : non retenue (connecté), ou expirée (pas connecté), sinon rien. */
export function phraseAlerteEpic(connecte: boolean, retenue: boolean | null | undefined, expiree: boolean): string | null {
  if (alerteEpicNonRetenue(connecte, retenue)) return PHRASE_EPIC_NON_RETENUE;
  if (!connecte && expiree) return PHRASE_EPIC_EXPIREE;
  return null;
}

/** « Se souvenir de moi » lu pour le profil OUVERT (null : pas lu, illisible, ou lu pour un autre profil). */
export function epicRetenueDuProfil(): boolean | null {
  const r = gratuits.epicRetenue;
  return r && r.profil === etat.profilOuvert?.id ? r.retenue : null;
}

/** La session Epic du profil OUVERT a expiré (vue par la vérification, jusqu'à la prochaine connexion). */
export function epicExpireeDuProfil(): boolean {
  return !!etat.profilOuvert && gratuits.epicExpiree === etat.profilOuvert.id;
}

// Amazon Prime a sa propre page depuis le lot LU1 (offres lues sur Luna : `luna.svelte.ts`).
const NOMS = { gog: 'GOG' } as const;

/** Les boutiques dont Frogtend retient si le compte est connecté (par profil). */
export type BoutiqueOfferte = 'epic' | 'gog' | 'prime' | 'psplus';

/** Ce qu'un résultat dit du compte (pur, testé) : vrai = vu connecté (le passage a pu lire la bibliothèque), faux = il
 * faut se connecter, null = on ne sait pas (erreur, captcha : on garde l'état connu). */
export function connexionApres(etatResultat: string): boolean | null {
  if (['obtenu', 'deja', 'connecte', 'faite', 'aucun', 'pas_abonne'].includes(etatResultat)) return true;
  if (etatResultat === 'connexion') return false;
  return null;
}

/** Retient, pour le profil ouvert, ce qu'un résultat dit du compte de la boutique. `profil` : celui d'AVANT l'attente ;
 * un autre profil ouvert entre-temps ne reçoit rien (revue des experts, 18/11). */
export async function noterConnexion(b: BoutiqueOfferte, etatResultat: string, profil: string | null | undefined) {
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  const v = connexionApres(etatResultat);
  if (v !== null && etat.profil.gratuits.connectes[b] !== v) await reglerProfil(`gratuits.connectes.${b}`, v);
}

/** Le message d'un passage sur GOG (pur, testé). */
export function messageRecolte(b: 'gog', r: Recolte): { texte: string; ton: 'ok' | 'alerte' | 'erreur' } {
  const n = NOMS[b];
  switch (r.etat) {
    case 'connexion':
      return { texte: `🔑 Connecte-toi à ${n} dans la fenêtre ouverte, puis réessaie.`, ton: 'alerte' };
    case 'aucun':
      return { texte: `${n} : pas de jeu offert en ce moment.`, ton: 'ok' };
    case 'pas_abonne':
      return { texte: `${n} : ce compte n’a pas accès à cette offre, rien à récupérer.`, ton: 'alerte' };
    case 'erreur':
      return { texte: `⚠ ${n} : pas pu le faire tout seul (${r.motif ?? 'raison inconnue'}) : finis dans la fenêtre ouverte.`, ton: 'alerte' };
  }
  const morceaux: string[] = [];
  if (r.obtenus.length) morceaux.push(`🎁 ${r.obtenus.length} jeu(x) récupéré(s) : ${r.obtenus.slice(0, 3).join(', ')}`);
  if (r.deja) morceaux.push(`${r.deja} déjà dans ta bibliothèque`);
  if (r.a_finir) morceaux.push(`${r.a_finir} offre(s) d’autres boutiques à finir dans la fenêtre ouverte (code à activer ou compte à relier)`);
  if (!morceaux.length) morceaux.push('rien de nouveau');
  return { texte: `${n} : ${morceaux.join(' · ')}.`, ton: r.a_finir ? 'alerte' : 'ok' };
}

export async function connexion(b: 'gog') {
  // Lot C5 : jamais pendant une lecture des jeux GOG (même compte, même navigateur), comme `recuperer`.
  if (b === 'gog' && gratuits.lectureGog) {
    toast('⏳ Frogtend lit tes jeux GOG : réessaie dans un moment.', 'alerte');
    return;
  }
  try {
    await api.gratuitsConnexion(b);
    toast(`🔑 Connecte-toi à ${NOMS[b]} dans la fenêtre qui s’ouvre, puis ferme-la. Frogtend ne voit jamais ton mot de passe.`);
  } catch (e) {
    toast(`Impossible d’ouvrir ${NOMS[b]} : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Récupérer le jeu offert de GOG. */
export async function recuperer(b: 'gog', discret = false) {
  if (gratuits.boutique) return;
  if (b === 'gog' && gratuits.lectureGog) {
    if (!discret) toast('⏳ Frogtend lit tes jeux GOG : réessaie dans un moment.', 'alerte');
    return;
  }
  gratuits.boutique = b;
  const profil = etat.profilOuvert?.id;
  try {
    const r = await api.gratuitsRecuperer(b);
    if (b === 'gog') gratuits.gogDeconnecte = r.etat === 'connexion';
    await noterConnexion(b, r.etat, profil);
    const m = messageRecolte(b, r);
    if (!discret || m.ton !== 'ok' || m.texte.includes('récupéré')) toast(m.texte, m.ton);
  } catch (e) {
    toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
  } finally {
    gratuits.boutique = null;
  }
}

/** Un jour, en secondes : la vérification automatique ne se refait pas plus souvent. */
const JOUR_S = 24 * 3600;
/** PS Plus : les jeux changent une fois par mois ; un passage par semaine suffit. */
const SEMAINE_S = 7 * JOUR_S;

export async function lireGratuits() {
  // Le compte Epic du lanceur n'est reconnu comme celui du profil que s'il a accepté « les jeux de mes comptes »
  // (lot B) : un autre membre de la famille, avec SON compte Epic, ne voit jamais « obtenu » à tort.
  gratuits.liste = await api.gratuitsListe(etat.profil.boutiquesPc.possedes === 'oui').catch(() => []);
}

/** Les profils dont le compte Epic a déjà été revérifié depuis l'ouverture de Frogtend (une fois suffit). */
const epicVerifie = new Set<string>();

/** Revérifie le VRAI état du compte Epic du profil ouvert (page cachée, aucun clic), une fois par ouverture de
 * Frogtend : « connecté » ne repose plus seulement sur un souvenir (Seb 20/11 : connecté avant que Frogtend sache le
 * retenir, il voyait encore « Se connecter »). Rien de sûr : l'état connu est gardé. */
export async function verifierEpic(o: { forcer?: boolean } = {}) {
  const profil = etat.profilOuvert?.id;
  // Lot LU2b-1 : ce qui a été lu pour un autre profil est oublié.
  if (gratuits.epicRetenue && gratuits.epicRetenue.profil !== profil) gratuits.epicRetenue = null;
  if (gratuits.epicExpiree !== null && gratuits.epicExpiree !== profil) gratuits.epicExpiree = null;
  // Le message de connexion d'un autre profil ne reste pas à l'écran.
  if (toastConnexionEpic !== null && toastConnexionEpic.profil !== profil) fermerMessageConnexionEpic();
  // `forcer` : juste après la fenêtre de connexion, l'état se relit même si ce profil a déjà été vérifié.
  if (!isTauri() || etat.pc.firehouse.simule || !profil || (!o.forcer && epicVerifie.has(profil))) return;
  const avant = etat.profil.gratuits.connectes.epic;
  const r = await api.gratuitsVerifierEpic().catch(() => null);
  const vu = r?.connecte ?? null;
  if (vu === null) return; // pas sûr, ou pas le moment : on réessaiera à la prochaine ouverture de la page
  // La personne se connecte (fenêtre ouverte) ou un jeu s'obtient pendant l'attente : leur résultat, plus récent, compte.
  if (arreterEcouteEpic !== null || gratuits.enCours !== null) return;
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  epicVerifie.add(profil);
  gratuits.epicRetenue = { profil, retenue: vu ? (r?.retenue ?? null) : null };
  if (vu) gratuits.epicExpiree = null;
  await noterConnexion('epic', vu ? 'connecte' : 'connexion', profil);
  // Seb 20/11 : une session Epic perdue se DIT (sinon les jeux offerts ne s'obtiennent plus, sans que la personne sache
  // pourquoi). Epic se souvient du compte : un clic suffit en général. Lot LU2b-1 : le toast (court) renvoie à la phrase
  // de la page, qui reste jusqu'à la prochaine connexion.
  if (sessionEpicPerdue(avant, vu) && toujoursLeMeme(profil, etat.profilOuvert?.id)) {
    gratuits.epicExpiree = profil;
    toast(MESSAGE_SESSION_EPIC_PERDUE, 'alerte');
  }
}

/** Le toast d'une session Epic perdue (lot LU2b-1) : court, il renvoie à la phrase de 🛒 Boutiques. */
export const MESSAGE_SESSION_EPIC_PERDUE =
  '🔑 Ta connexion à Epic a expiré : va dans 🛒 Boutiques, Frogtend t’y explique comment la reconnecter pour qu’elle dure.';

/** Le message à l'ouverture de la fenêtre de connexion à Epic (lot LU2b-1) : il reste affiché jusqu'à la connexion ou
 * la fermeture de la fenêtre. */
export const MESSAGE_CONNEXION_EPIC = `🔑 Connecte-toi à Epic dans la fenêtre qui s’ouvre, puis ferme-la. ${CONSEIL_SE_SOUVENIR_EPIC}`;

/** La fenêtre d'accord de « Me reconnecter » (lot LU2b-1). */
export const ACCORD_RECONNEXION_EPIC =
  'Frogtend va fermer ta connexion à Epic dans Frogtend, puis ouvrir la page de connexion d’Epic : coche « Se souvenir de moi » (« Remember me »). Tes autres boutiques (Steam, GOG, Amazon, PlayStation) restent connectées.';

/** Quand la déconnexion d'Epic n'a pas pu être prouvée (lot LU2b-1) : la page s'ouvre quand même. */
export const MESSAGE_DECONNEXION_EPIC_NON_PROUVEE =
  '⚠ Frogtend n’a pas pu vérifier que ta connexion à Epic est fermée. La page d’Epic s’ouvre quand même : si elle ne montre pas le formulaire de connexion, déconnecte-toi en haut à droite de la page, puis reconnecte-toi en cochant « Se souvenir de moi ».';

/** Vrai quand la vérification trouve déconnecté un compte Epic qui était connecté (pur, testé). */
export function sessionEpicPerdue(avant: boolean, vu: boolean | null): boolean {
  return avant && vu === false;
}

/** Le refus du cœur quand sa fenêtre cachée d'Epic (vérification) est encore là : « Me reconnecter » réessaie alors
 * une fois, après une courte attente. Le même texte que `MOTIF_EPIC_OCCUPE` de commandes.rs (test Rust). */
export const MOTIF_EPIC_OCCUPE = "Frogtend vérifie ton compte Epic en ce moment : attends quelques secondes, puis réessaie.";

/** Quand une obtention Epic tourne, ou que « Me reconnecter » est en cours (lot LU2b-1). */
export const MESSAGE_OBTENTION_EPIC_EN_COURS = '⏳ Frogtend obtient un jeu Epic en ce moment : réessaie dans un moment.';
export const MESSAGE_RECONNEXION_EPIC_EN_COURS = '⏳ Frogtend ferme ta connexion à Epic en ce moment : réessaie dans quelques secondes.';

/** « Me reconnecter » est en cours pour le profil OUVERT : les boutons d'Epic attendent (aria-disabled). */
export function reconnexionEpicEnCours(): boolean {
  return gratuits.reconnexionEpic !== null && gratuits.reconnexionEpic === etat.profilOuvert?.id;
}

/** L'écoute de la fenêtre de connexion à Epic (une seule à la fois) : « connecté », et sa fermeture. */
let arreterEcouteEpic: (() => void) | null = null;
let arreterFermetureEpic: (() => void) | null = null;
/** Le message de connexion affiché jusqu'à la connexion ou la fermeture de la fenêtre (lot LU2b-1), et son profil. */
let toastConnexionEpic: { id: number; profil: string } | null = null;
/** Le numéro de la DERNIÈRE fenêtre de connexion ouverte : la fermeture d'une ancienne (le cœur la ferme avant d'ouvrir
 * la nouvelle) porte un autre numéro et ne compte pas. */
let numeroOuvertureEpic = 0;
/** La fenêtre de ce numéro s'est déjà fermée (avant même la fin de son ouverture) : pas de message orphelin. */
let ouvertureEpicFermee: number | null = null;

function fermerMessageConnexionEpic() {
  if (toastConnexionEpic !== null) fermerToast(toastConnexionEpic.id);
  toastConnexionEpic = null;
}

function arreterEcoutesEpic() {
  arreterEcouteEpic?.();
  arreterEcouteEpic = null;
  arreterFermetureEpic?.();
  arreterFermetureEpic = null;
}

const attendre = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** Lot LU2b-1 : la fenêtre de connexion à Epic s'est fermée. Son message se ferme, puis le compte est REVÉRIFIÉ (même
 * déjà vérifié) : « Se souvenir de moi » ne change que sur ce que le navigateur montre, jamais sur une supposition.
 * `delai` : le temps que le cœur oublie la fenêtre fermée (sinon la vérification croirait la personne en train de se
 * connecter). */
export async function apresFermetureEpic(profil: string, delai = 800) {
  arreterEcoutesEpic();
  fermerMessageConnexionEpic();
  await attendre(delai);
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  await verifierEpic({ forcer: true });
}

/** La déconnexion par le cœur ; un refus « fenêtre cachée encore là » se réessaie UNE fois, après `delai`. */
async function deconnecterEpicAvecReessai(profil: string, delai: number): Promise<boolean> {
  try {
    return await api.gratuitsDeconnecterEpic(profil);
  } catch (e) {
    if (motifDuRefus(e) !== MOTIF_EPIC_OCCUPE) throw e;
    await attendre(delai);
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) throw e;
    return await api.gratuitsDeconnecterEpic(profil);
  }
}

/** Lot LU2b-1 (« Me reconnecter ») : une connexion déjà ouverte renverrait Epic droit à la boutique, sans formulaire ni
 * case « Se souvenir de moi ». Avec l'accord de la personne, Frogtend ferme donc d'abord la connexion à Epic dans le
 * navigateur DU PROFIL (seuls les cookies d'Epic ; preuve par relecture), puis ouvre la page de connexion.
 * - REFUS du cœur (rien effacé : fenêtre d'Epic ouverte, profil changé…) : le motif est dit, la page ne s'ouvre pas ;
 * - effacement tenté mais NON PROUVÉ : il le dit, et ouvre quand même la page.
 * Jamais pendant une obtention Epic. Rend vrai si la page de connexion a été demandée. */
export async function reconnecterEpic(o: { delaiReessai?: number } = {}): Promise<boolean> {
  const profil = etat.profilOuvert?.id;
  if (!profil || gratuits.reconnexionEpic !== null) return false;
  if (gratuits.enCours !== null) {
    toast(MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte');
    return false;
  }
  const oui = await confirmer('Me reconnecter à Epic', { message: ACCORD_RECONNEXION_EPIC, libelleValider: '🔑 Me reconnecter', libelleAnnuler: 'Annuler' });
  if (!oui || !toujoursLeMeme(profil, etat.profilOuvert?.id) || gratuits.reconnexionEpic !== null) return false;
  if (gratuits.enCours !== null) {
    toast(MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte');
    return false;
  }
  gratuits.reconnexionEpic = profil;
  try {
    let prouve: boolean;
    try {
      prouve = await deconnecterEpicAvecReessai(profil, o.delaiReessai ?? 2000);
    } catch (e) {
      if (toujoursLeMeme(profil, etat.profilOuvert?.id)) toast(`Impossible de fermer ta connexion à Epic : ${motifDuRefus(e)}`, 'erreur');
      return false;
    }
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return false;
    if (prouve) {
      // Preuve faite : l'ancienne connexion (et ce qu'on en savait) n'existe plus.
      if (gratuits.epicRetenue?.profil === profil) gratuits.epicRetenue = null;
      await noterConnexion('epic', 'connexion', profil);
    } else toast(MESSAGE_DECONNEXION_EPIC_NON_PROUVEE, 'alerte');
  } finally {
    gratuits.reconnexionEpic = null;
  }
  await ouvrirConnexionEpic();
  return true;
}

export async function connexionEpic() {
  // Lot LU2b-1 : pendant « Me reconnecter », la page de connexion s'ouvrira d'elle-même à la fin.
  if (gratuits.reconnexionEpic !== null) {
    toast(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
    return;
  }
  await ouvrirConnexionEpic();
}

async function ouvrirConnexionEpic() {
  const ouverture = ++numeroOuvertureEpic;
  const profil = etat.profilOuvert?.id;
  try {
    // La fenêtre dit quand la boutique montre le compte connecté, et quand elle se ferme (événements du cœur, pour CE
    // profil et CETTE ouverture seulement).
    arreterEcoutesEpic();
    fermerMessageConnexionEpic();
    if (isTauri() && profil) {
      arreterEcouteEpic = await listen<{ boutique: string; profil: string }>('gratuits-connecte', (e) => {
        if (e.payload.boutique !== 'epic' || e.payload.profil !== profil || etat.profilOuvert?.id !== profil) return;
        arreterEcouteEpic?.();
        arreterEcouteEpic = null;
        fermerMessageConnexionEpic();
        if (gratuits.epicExpiree === profil) gratuits.epicExpiree = null;
        void noterConnexion('epic', 'connecte', profil);
        toast('✅ Connecté à Epic : tu peux fermer la fenêtre.');
      });
      arreterFermetureEpic = await listen<{ profil: string; ouverture: number | null }>('gratuits-epic-fermee', (e) => {
        if (e.payload.profil !== profil || e.payload.ouverture !== ouverture || ouverture !== numeroOuvertureEpic) return;
        ouvertureEpicFermee = ouverture;
        void apresFermetureEpic(profil);
      });
    }
    await api.gratuitsConnexionEpic(ouverture);
    // Déjà fermée, une autre ouverture depuis, ou un autre profil : pas de message qui resterait seul.
    if (ouvertureEpicFermee === ouverture || ouverture !== numeroOuvertureEpic || !profil || !toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
    toastConnexionEpic = { id: toast(MESSAGE_CONNEXION_EPIC, undefined, { jusquaFermeture: true }), profil };
  } catch (e) {
    if (ouverture === numeroOuvertureEpic) arreterEcoutesEpic();
    toast(`Impossible d’ouvrir Epic : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Le message d'une tentative. */
export function messageObtention(titre: string, r: { etat: string; motif?: string }): { texte: string; ton: 'ok' | 'alerte' | 'erreur' } {
  switch (r.etat) {
    case 'obtenu':
      return { texte: `🎁 « ${titre} » est à toi !`, ton: 'ok' };
    case 'deja':
      return { texte: `✅ « ${titre} » était déjà dans ta bibliothèque Epic.`, ton: 'ok' };
    case 'connexion':
      return { texte: `🔑 Connecte-toi à Epic dans la fenêtre ouverte, puis réessaie pour « ${titre} ».`, ton: 'alerte' };
    case 'captcha':
      return { texte: `🧩 Epic demande une vérification pour « ${titre} » : fais-la dans la fenêtre, puis clique « Place Order ».`, ton: 'alerte' };
    default:
      // Le motif du script est « <étape> | <boutons vus> » : la personne ne lit que l'étape, le journal garde le reste.
      return { texte: `⚠ « ${titre} » n’a pas pu être obtenu tout seul (${r.motif?.split(' | ')[0] || 'raison inconnue'}) : finis dans la fenêtre ouverte.`, ton: 'alerte' };
  }
}

export async function connexionPlaystation() {
  try {
    await api.gratuitsConnexionPlaystation();
    toast('🔑 Clique « Se connecter » en haut du PlayStation Store, connecte-toi, puis ferme la fenêtre. Frogtend ne voit jamais ton mot de passe.');
  } catch (e) {
    toast(`Impossible d’ouvrir le PlayStation Store : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Le message d'un passage sur PS Plus. */
export function messagePsPlus(r: RecoltePsPlus): { texte: string; ton: 'ok' | 'alerte' | 'erreur' } {
  switch (r.etat) {
    case 'faite':
      if (r.ajoutes) return { texte: `🎮 PS Plus : ${r.ajoutes} jeu(x) ajouté(s) à ta bibliothèque PlayStation (${r.deja} déjà dedans).`, ton: 'ok' };
      if (r.deja) return { texte: `✅ PS Plus : rien de nouveau, les ${r.deja} jeu(x) du mois sont déjà dans ta bibliothèque.`, ton: 'ok' };
      return { texte: `⚠ PS Plus : ${r.vus} jeu(x) vus, aucun bouton « Ajouter à la bibliothèque » trouvé. Regarde le Store toi-même.`, ton: 'alerte' };
    case 'connexion':
      return { texte: '🔑 Connecte-toi au PlayStation Store dans la fenêtre ouverte, puis réessaie.', ton: 'alerte' };
    default:
      return { texte: `⚠ PS Plus n’a pas pu être fait tout seul (${r.motif}) : finis dans la fenêtre ouverte.`, ton: 'alerte' };
  }
}

/** Ajouter les jeux PS Plus du mois à la bibliothèque PlayStation (rien n'entre dans la ludothèque). */
export async function recolterPsPlus(discret = false) {
  if (gratuits.psplusEnCours) return;
  gratuits.psplusEnCours = true;
  const profil = etat.profilOuvert?.id;
  try {
    const r = await api.gratuitsPsPlus();
    await noterConnexion('psplus', r.etat, profil);
    const m = messagePsPlus(r);
    if (!discret || m.ton !== 'ok' || m.texte.includes('ajouté')) toast(m.texte, m.ton);
  } catch (e) {
    toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
  } finally {
    gratuits.psplusEnCours = false;
  }
}

/** Obtenir un jeu offert. Rend vrai si c'est fait (ou déjà fait). */
export async function obtenir(j: JeuOffert, discret = false): Promise<boolean> {
  // Lot LU2b-1 : jamais pendant « Me reconnecter » (le cœur refuse aussi).
  if (gratuits.reconnexionEpic !== null) {
    if (!discret) toast(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
    return false;
  }
  gratuits.enCours = j.slug;
  const profil = etat.profilOuvert?.id;
  try {
    const r = await api.gratuitsObtenirEpic(j.slug);
    await noterConnexion('epic', r.etat, profil);
    const m = messageObtention(j.titre, r);
    if (!discret || m.ton !== 'ok') toast(m.texte, m.ton);
    if (r.etat === 'obtenu' || r.etat === 'deja') {
      j.obtenu = true;
      return true;
    }
    return false;
  } catch (e) {
    toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    return false;
  } finally {
    gratuits.enCours = null;
  }
}

/** Obtenir tous les jeux offerts pas encore obtenus ; s'arrête dès qu'il faut l'intervention de la personne. */
export async function obtenirTout(discret = false) {
  await lireGratuits();
  let n = 0;
  for (const j of gratuits.liste.filter((x) => !x.obtenu)) {
    if (!(await obtenir(j, discret))) return;
    n++;
  }
  if (n && discret) toast(`🎁 ${n} jeu(x) offert(s) obtenu(s) sur Epic.`);
  else if (!n && !discret) toast('Rien de nouveau : tous les jeux offerts sont déjà à toi.');
}

/** À l'ouverture du profil : si la personne l'a choisi, une vérification par jour, discrète. */
export async function gratuitsAuDemarrage() {
  if (etat.pc.firehouse.simule) return;
  const g = etat.profil.gratuits;
  // Un profil déjà connecté à Epic : sa session est revérifiée à l'ouverture, pour le prévenir si elle a expiré.
  if (g.connectes.epic) await verifierEpic();
  const maintenant = Math.floor(Date.now() / 1000);
  if (g.auto && maintenant - (g.derniere ?? 0) >= JOUR_S) {
    await reglerProfil('gratuits.derniere', maintenant);
    await obtenirTout(true);
  }
  if (g.psplus && maintenant - (g.psplusDernier ?? 0) >= SEMAINE_S) {
    await reglerProfil('gratuits.psplusDernier', maintenant);
    await recolterPsPlus(true);
  }
  if (g.gog && maintenant - (g.gogDernier ?? 0) >= JOUR_S) {
    await reglerProfil('gratuits.gogDernier', maintenant);
    await recuperer('gog', true);
  }
  // Lot LU1 : le passage hebdomadaire d'Amazon Prime est NEUTRALISÉ (il relançait le script périmé de 0.36.0). Le
  // réglage `gratuits.prime` est gardé tel quel (jamais effacé) mais n'est plus JAMAIS relu : il pourrait déjà valoir
  // oui. Décision de Seb (22/12) : la récupération hebdomadaire des offres Luna (lot LU2b-4) aura une clé NEUVE,
  // éteinte par défaut.
}
