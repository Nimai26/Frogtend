// Les jeux offerts (lot 9). Décision de Seb (02/10) : Frogtend essaie de les obtenir TOUT SEUL ; si ça bloque
// (connexion, captcha, page changée), la page de la boutique s'affiche et on finit soi-même. Epic pour commencer.
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type JeuOffert, type Recolte, type RecoltePsPlus } from '$lib/api';
import { confirmer, fermerToast, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus, type TypeToast } from '$lib/dialogues/messages';
import { etat, reglerProfil } from '$lib/etat.svelte';
import { auCanape } from '$lib/taodbox/canape';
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
  // Lot LU2b-4a : un passage automatique suspendu (compte trouvé déconnecté) reprend dès qu'une connexion est repérée.
  if (v === true && b !== 'prime' && etat.profil.gratuits.suspendus?.[b] && toujoursLeMeme(profil, etat.profilOuvert?.id)) {
    await reglerProfil(`gratuits.suspendus.${b}`, false);
  }
}

/** « 1 jeu », « 2 jeux » (pur, testé). */
export function nJeux(n: number): string {
  return `${n} ${n > 1 ? 'jeux' : 'jeu'}`;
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
  if (r.obtenus.length) morceaux.push(`🎁 ${nJeux(r.obtenus.length)} ${r.obtenus.length > 1 ? 'récupérés' : 'récupéré'} : ${r.obtenus.slice(0, 3).join(', ')}`);
  if (r.deja) morceaux.push(`${r.deja} déjà dans ta bibliothèque`);
  if (r.a_finir) morceaux.push(`${r.a_finir} ${r.a_finir > 1 ? 'offres' : 'offre'} d’autres boutiques à finir dans la fenêtre ouverte (code à activer ou compte à relier)`);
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

/** Récupérer le jeu offert de GOG. `discret` : le passage AUTOMATIQUE (programmé) — le cœur le refuse pendant un jeu,
 * Taodbox ou un plein écran (lot LU2b-4a), ses messages attendent le retour au bureau. Rend l'issue du passage. */
export async function recuperer(b: 'gog', discret: boolean): Promise<IssuePassage> {
  if (gratuits.boutique) return 'reporte';
  if (b === 'gog' && gratuits.lectureGog) {
    if (!discret) toast('⏳ Frogtend lit tes jeux GOG : réessaie dans un moment.', 'alerte');
    return 'reporte';
  }
  const profil = etat.profilOuvert?.id;
  if (!profil) return 'reporte';
  const dire = parleur(discret, profil);
  gratuits.boutique = b;
  try {
    const r = await api.gratuitsRecuperer(b, profil, discret);
    // Le profil a changé pendant l'attente : rien n'est retenu ni dit (jamais à un autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    if (b === 'gog') gratuits.gogDeconnecte = r.etat === 'connexion';
    await noterConnexion(b, r.etat, profil);
    const issue = issueRecolte(r);
    // En programmé, une connexion expirée n'ouvre aucune page : la chaîne le dit une fois (MESSAGES_SUSPENDU).
    if (discret && issue === 'connexion') return issue;
    const m = messageRecolte(b, r);
    if (!discret || m.ton !== 'ok' || m.texte.includes('récupéré')) dire(m.texte, m.ton);
    return issue;
  } catch (e) {
    if (discret && motifReport(e) !== null) return 'reporte';
    // Le profil a changé pendant l'attente : rien n'est dit (le refus concernait l'autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    dire(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    return 'echec';
  } finally {
    gratuits.boutique = null;
  }
}

/** Un passage GOG est-il ABOUTI (pur, testé) ? Fini sans rien à finir, ou rien à prendre (le cœur ferme alors la page). */
export function recolteAboutie(r: Recolte): boolean {
  return (r.etat === 'faite' && !r.a_finir) || r.etat === 'aucun' || r.etat === 'pas_abonne';
}

/** Ce qu'a donné un passage (lot LU2b-4a) :
 * - `fait` : abouti (la date se note) ;
 * - `montre` : la page s'est montrée pour finir soi-même (la date se note aussi : pas de nouvelle fenêtre avant la
 *   période normale, un jour ou une semaine) ;
 * - `connexion` : le compte est déconnecté (en programmé, aucune page : le passage de la boutique est suspendu) ;
 * - `echec` : un échec muet (réseau, liste illisible) : réessai au plus tôt 6 h après, la chaîne s'arrête ;
 * - `reporte` : une partie, Taodbox, un plein écran ou un autre profil : rien n'est noté. */
export type IssuePassage = 'fait' | 'montre' | 'connexion' | 'echec' | 'reporte';

/** L'issue d'un passage GOG (pur, testé ; comme le cœur, qui ferme la page seulement si c'est abouti). */
export function issueRecolte(r: Recolte): IssuePassage {
  if (r.etat === 'connexion') return 'connexion';
  return recolteAboutie(r) ? 'fait' : 'montre';
}

/** L'issue d'un passage PS Plus (pur, testé) : une erreur montre la page. */
export function issuePsPlus(r: RecoltePsPlus): IssuePassage {
  if (r.etat === 'faite') return 'fait';
  return r.etat === 'connexion' ? 'connexion' : 'montre';
}

/** L'issue d'une obtention Epic (pur, testé) : tout autre état (captcha, erreur) montre la page. */
export function issueObtention(etatResultat: string): IssuePassage {
  if (etatResultat === 'obtenu' || etatResultat === 'deja') return 'fait';
  return etatResultat === 'connexion' ? 'connexion' : 'montre';
}

/** Qui parle : un clic, tout de suite ; un passage automatique, par `toastAuBureau` (jamais par-dessus une partie, et
 * seulement au profil qui l'a lancé). */
function parleur(discret: boolean, profil: string): (texte: string, ton?: TypeToast) => void {
  return discret ? (texte, ton) => toastAuBureau(profil, texte, ton) : (texte, ton) => toast(texte, ton);
}

/** Relit la liste des jeux offerts d'Epic ; rend faux si elle n'a pas pu être lue (liste vidée). */
export async function lireGratuits(): Promise<boolean> {
  // Le compte Epic du lanceur n'est reconnu comme celui du profil que s'il a accepté « les jeux de mes comptes »
  // (lot B) : un autre membre de la famille, avec SON compte Epic, ne voit jamais « obtenu » à tort.
  try {
    gratuits.liste = await api.gratuitsListe(etat.profil.boutiquesPc.possedes === 'oui');
    return true;
  } catch {
    gratuits.liste = [];
    return false;
  }
}

/** Les profils dont le compte Epic a déjà été revérifié depuis l'ouverture de Frogtend (une fois suffit). */
const epicVerifie = new Set<string>();
/** Lot LU2b-4a : la dernière vérification Epic PROGRAMMÉE de chaque profil (ms). Règle : une vérification programmée
 * par profil et par ouverture de Frogtend quand elle est sûre (`epicVerifie`) ; « pas sûr » (refus, réseau, page
 * illisible) ne se réessaie pas avant 6 h : 4 pages cachées par jour au plus, jamais une boucle. */
const verificationsEpic = new Map<string, number>();

/** Revérifie le VRAI état du compte Epic du profil ouvert (page cachée, aucun clic), une fois par ouverture de
 * Frogtend : « connecté » ne repose plus seulement sur un souvenir (Seb 20/11 : connecté avant que Frogtend sache le
 * retenir, il voyait encore « Se connecter »). Rien de sûr : l'état connu est gardé. */
export async function verifierEpic(o: { forcer?: boolean; programme?: boolean } = {}) {
  const profil = etat.profilOuvert?.id;
  // Lot LU2b-1 : ce qui a été lu pour un autre profil est oublié.
  if (gratuits.epicRetenue && gratuits.epicRetenue.profil !== profil) gratuits.epicRetenue = null;
  if (gratuits.epicExpiree !== null && gratuits.epicExpiree !== profil) gratuits.epicExpiree = null;
  // Le message de connexion d'un autre profil ne reste pas à l'écran.
  if (toastConnexionEpic !== null && toastConnexionEpic.profil !== profil) fermerMessageConnexionEpic();
  // `forcer` : juste après la fenêtre de connexion, l'état se relit même si ce profil a déjà été vérifié.
  if (!isTauri() || etat.pc.firehouse.simule || !profil || (!o.forcer && epicVerifie.has(profil))) return;
  if (o.programme) {
    const derniere = verificationsEpic.get(profil);
    const t = Date.now();
    if (derniere !== undefined && derniere <= t && t - derniere < REESSAI_S * 1000) return;
    verificationsEpic.set(profil, t);
  }
  const avant = etat.profil.gratuits.connectes.epic;
  // Lot LU2b-4a : programmée (chaîne des passages), le cœur répond « pas sûr » pendant un jeu, Taodbox ou un plein écran.
  const r = await api.gratuitsVerifierEpic(o.programme === true).catch(() => null);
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
    // Lot LU2b-4a (IDEES:337) : jamais par-dessus une partie ni dans Taodbox (le toast renvoie à 🛒 Boutiques, au bureau).
    toastAuBureau(profil, MESSAGE_SESSION_EPIC_PERDUE, 'alerte');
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
      if (r.ajoutes) return { texte: `🎮 PS Plus : ${nJeux(r.ajoutes)} ${r.ajoutes > 1 ? 'ajoutés' : 'ajouté'} à ta bibliothèque PlayStation (${r.deja} déjà dedans).`, ton: 'ok' };
      if (r.deja) return { texte: `✅ PS Plus : rien de nouveau, ${r.deja > 1 ? `les ${r.deja} jeux du mois sont déjà` : 'le jeu du mois est déjà'} dans ta bibliothèque.`, ton: 'ok' };
      return { texte: `⚠ PS Plus : ${nJeux(r.vus)} ${r.vus > 1 ? 'vus' : 'vu'}, aucun bouton « Ajouter à la bibliothèque » trouvé. Regarde le Store toi-même.`, ton: 'alerte' };
    case 'connexion':
      return { texte: '🔑 Connecte-toi au PlayStation Store dans la fenêtre ouverte, puis réessaie.', ton: 'alerte' };
    default:
      return { texte: `⚠ PS Plus n’a pas pu être fait tout seul (${r.motif}) : finis dans la fenêtre ouverte.`, ton: 'alerte' };
  }
}

/** Ajouter les jeux PS Plus du mois à la bibliothèque PlayStation (rien n'entre dans la ludothèque). `discret` : le
 * passage automatique (lot LU2b-4a, comme `recuperer`). Rend l'issue du passage. */
export async function recolterPsPlus(discret: boolean): Promise<IssuePassage> {
  if (gratuits.psplusEnCours) return 'reporte';
  const profil = etat.profilOuvert?.id;
  if (!profil) return 'reporte';
  const dire = parleur(discret, profil);
  gratuits.psplusEnCours = true;
  try {
    const r = await api.gratuitsPsPlus(profil, discret);
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    await noterConnexion('psplus', r.etat, profil);
    const issue = issuePsPlus(r);
    if (discret && issue === 'connexion') return issue;
    const m = messagePsPlus(r);
    if (!discret || m.ton !== 'ok' || m.texte.includes('ajouté')) dire(m.texte, m.ton);
    return issue;
  } catch (e) {
    if (discret && motifReport(e) !== null) return 'reporte';
    // Le profil a changé pendant l'attente : rien n'est dit (le refus concernait l'autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    dire(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    return 'echec';
  } finally {
    gratuits.psplusEnCours = false;
  }
}

/** « Tout obtenir » d'Epic tourne (un clic ou le passage automatique) : un second attend. */
let toutEpicEnCours = false;
/** Le message quand « Tout obtenir » d'Epic tourne déjà. */
export const MESSAGE_TOUT_EPIC_EN_COURS = '⏳ Frogtend obtient déjà les jeux offerts d’Epic : attends la fin, puis réessaie.';

/** Obtenir un jeu offert. Rend vrai si c'est fait (ou déjà fait). */
export async function obtenir(j: JeuOffert, discret: boolean): Promise<boolean> {
  if (toutEpicEnCours) {
    if (!discret) toast(MESSAGE_TOUT_EPIC_EN_COURS, 'alerte');
    return false;
  }
  const profil = etat.profilOuvert?.id;
  if (!profil) return false;
  return (await obtenirUn(j, discret, profil)) === 'fait';
}

/** Une obtention Epic et son issue. `profil` : celui qui a lancé (le cœur refuse s'il n'est plus ouvert). */
async function obtenirUn(j: JeuOffert, discret: boolean, profil: string): Promise<IssuePassage> {
  // Lot LU2b-1 : jamais pendant « Me reconnecter » (le cœur refuse aussi).
  if (gratuits.reconnexionEpic !== null) {
    if (!discret) toast(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
    return 'reporte';
  }
  // Lot LU2b-4a (N1) : un « Obtenir » déjà en route (un clic, ou la chaîne) : jamais un second par-dessus.
  if (gratuits.enCours !== null) {
    if (!discret) toast(MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte');
    return 'reporte';
  }
  const dire = parleur(discret, profil);
  gratuits.enCours = j.slug;
  try {
    const r = await api.gratuitsObtenirEpic(j.slug, profil, discret);
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    await noterConnexion('epic', r.etat, profil);
    const issue = issueObtention(r.etat);
    if (issue === 'fait') j.obtenu = true;
    if (discret && issue === 'connexion') return issue;
    const m = messageObtention(j.titre, r);
    if (!discret || m.ton !== 'ok') dire(m.texte, m.ton);
    return issue;
  } catch (e) {
    if (discret && motifReport(e) !== null) return 'reporte';
    // Le profil a changé pendant l'attente : rien n'est dit (le refus concernait l'autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    dire(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    return 'echec';
  } finally {
    gratuits.enCours = null;
  }
}

/** Un clic sur « Tout obtenir » quand la liste d'Epic n'a pas pu être lue. */
export const MESSAGE_LISTE_EPIC_ILLISIBLE = '⚠ La liste des jeux offerts d’Epic n’a pas pu être lue (connexion à Internet ?) : réessaie plus tard.';

/** « 1 jeu offert obtenu », « 2 jeux offerts obtenus » (pur, testé). */
export function bilanEpic(n: number): string {
  return `🎁 ${n} ${n > 1 ? 'jeux offerts obtenus' : 'jeu offert obtenu'} sur Epic.`;
}

/** Obtenir tous les jeux offerts pas encore obtenus ; s'arrête dès qu'il faut l'intervention de la personne. Le profil
 * (et, en automatique, la garde) est revérifié avant CHAQUE jeu : jamais un jeu pris sur le compte d'un autre profil.
 * Rend l'issue du passage (`fait` : tout est à toi, ou rien à prendre). */
export async function obtenirTout(discret: boolean): Promise<IssuePassage> {
  if (toutEpicEnCours) {
    if (!discret) toast(MESSAGE_TOUT_EPIC_EN_COURS, 'alerte');
    return 'reporte';
  }
  const profil = etat.profilOuvert?.id;
  if (!profil) return 'reporte';
  // Un « Obtenir » cliqué tourne : le passage automatique attend (jamais sa page coupée).
  if (discret && gratuits.enCours !== null) return 'reporte';
  toutEpicEnCours = true;
  let n = 0;
  const bilan = () => {
    if (n && discret) toastAuBureau(profil, bilanEpic(n));
  };
  try {
    if (!(await lireGratuits())) {
      if (!discret) toast(MESSAGE_LISTE_EPIC_ILLISIBLE, 'alerte');
      return 'echec';
    }
    for (const j of gratuits.liste.filter((x) => !x.obtenu)) {
      if (!toujoursLeMeme(profil, etat.profilOuvert?.id) || (discret && !bureauLibre())) {
        bilan();
        return 'reporte';
      }
      const issue = await obtenirUn(j, discret, profil);
      if (issue !== 'fait') {
        bilan();
        return issue;
      }
      n++;
    }
    bilan();
    if (!n && !discret) toast('Rien de nouveau : tous les jeux offerts sont déjà à toi.');
    return 'fait';
  } finally {
    toutEpicEnCours = false;
  }
}

// ───────────────────────────── Lot LU2b-4a : les passages automatiques ─────────────────────────────
// Seb 23/12 : « jamais pendant un jeu ni dans Taodbox ». Une SEULE minuterie (un tour toutes les 30 min, qui compare
// l'heure aux dates gardées), une SEULE chaîne (Epic, PS Plus, GOG l'un après l'autre : ils partagent le navigateur du
// profil), la date notée seulement après un passage qui a abouti ou montré sa page. Le cœur reste juge
// (`passage_occupe`, le refus des commandes en programmé, le profil et la garde relus avant chaque page) ; l'interface
// ajoute ce qu'elle seule voit (l'URL de Taodbox, une partie qui se prépare).

/** Le début du motif d'un refus « reporté » du cœur (`passages::PREFIXE_REPORT`, test Rust). */
export const PREFIXE_REPORT = 'passage-reporte:';
/** Les motifs de la garde du cœur (`passages::CODES_OCCUPATION`, liste fermée, test Rust). */
export const CODES_OCCUPE = ['partie', 'lancement', 'emulateur_seul', 'serveur', 'taodbox', 'plein_ecran'] as const;
/** Les autres motifs « reporté » du cœur (`passages::MOTIFS_REPORT_AUTRES`, test Rust) : le profil a changé, ou une
 * fenêtre de la boutique est déjà ouverte (un passage programmé ne la ferme jamais). */
export const MOTIFS_REPORT_AUTRES = ['profil', 'fenetre_ouverte'] as const;

/** Le code du motif d'un refus « reporté » du cœur (un motif de la garde, ou `profil` : le profil a changé), ou null
 * (un autre refus). Un code hors de la liste fermée compte quand même comme reporté (prudence : rien n'est noté). Pur,
 * testé. */
export function motifReport(e: unknown): string | null {
  const m = motifDuRefus(e);
  if (!m.startsWith(PREFIXE_REPORT)) return null;
  const code = m.slice(PREFIXE_REPORT.length);
  return (MOTIFS_REPORT_AUTRES as readonly string[]).includes(code) || (CODES_OCCUPE as readonly string[]).includes(code) ? code : 'inconnu';
}

/** Un jour, en secondes. */
export const JOUR_S = 24 * 3600;
/** PS Plus : les jeux changent une fois par mois ; un passage par semaine suffit. */
export const SEMAINE_S = 7 * JOUR_S;
/** Après un échec muet (réseau) : pas de nouvel essai avant 6 h (jamais une boucle). */
export const REESSAI_S = 6 * 3600;
/** Un tour de la minuterie toutes les 30 min. */
export const PERIODE_TOUR_MS = 30 * 60_000;
/** Après une partie, la sortie de Taodbox ou une sortie de veille : un tour 2 min plus tard (le réseau revient, la
 * personne relance peut-être un jeu). */
export const DELAI_REPRISE_MS = 2 * 60_000;
/** À l'ouverture du profil : le premier tour 10 s plus tard (le démarrage d'abord, et `--taodbox` a pris sa page). */
export const DELAI_PREMIER_TOUR_MS = 10_000;

/** Un passage est-il dû (pur, testé) ? `fait` : la date du dernier passage ABOUTI (ou qui a montré sa page) ; `essai` :
 * celle du dernier échec muet (gardée dans le profil). Un échec de moins de 6 h attend ; une date dans le futur
 * (horloge reculée) vaut « à faire ». */
export function passageDu(maintenant: number, fait: number | undefined, essai: number | undefined, periode: number): boolean {
  if (essai !== undefined && essai <= maintenant && maintenant - essai < REESSAI_S) return false;
  const f = fait ?? 0;
  if (f > maintenant) return true;
  return maintenant - f >= periode;
}

/** Les boutiques des passages automatiques. */
export type BoutiquePassage = 'epic' | 'psplus' | 'gog';

/** Le message, une fois, quand un passage automatique trouve le compte déconnecté (aucune page ne s'ouvre). */
export const MESSAGES_SUSPENDU: Record<BoutiquePassage, string> = {
  epic: '🔑 Ta connexion à Epic a expiré : Frogtend n’obtient plus les jeux offerts tout seul. Va dans 🛒 Boutiques pour te reconnecter.',
  psplus: '🔑 Ta connexion au PlayStation Store a expiré : Frogtend n’ajoute plus les jeux du mois tout seul. Va dans 🛒 Boutiques pour te reconnecter.',
  gog: '🔑 Ta connexion à GOG a expiré : Frogtend ne récupère plus le jeu offert tout seul. Va dans 🛒 Boutiques pour te reconnecter.',
};

/** La phrase qui RESTE dans le bloc de la boutique tant que son passage automatique est suspendu. */
export const PHRASES_SUSPENDU: Record<BoutiquePassage, string> = {
  epic: '⚠ Frogtend n’obtient plus les jeux offerts tout seul : ta connexion à Epic a expiré. Clique « Se connecter à Epic » : ça reprendra ensuite.',
  psplus: '⚠ Frogtend n’ajoute plus les jeux du mois tout seul : ta connexion au PlayStation Store a expiré. Clique « Se connecter à PlayStation », puis « Ajouter les jeux du mois » : ça reprendra ensuite.',
  gog: '⚠ Frogtend ne récupère plus le jeu offert tout seul : ta connexion à GOG a expiré. Clique « Se connecter à GOG » : ça reprendra ensuite.',
};

/** La case « tout seul » de chaque boutique (réglage du profil). */
const CASES_TOUT_SEUL: Record<BoutiquePassage, 'auto' | 'psplus' | 'gog'> = { epic: 'auto', psplus: 'psplus', gog: 'gog' };

/** La phrase de suspension pour le profil ouvert, ou null : seulement si la case « tout seul » est cochée. */
export function phraseSuspendu(b: BoutiquePassage): string | null {
  const g = etat.profil.gratuits;
  return g[CASES_TOUT_SEUL[b]] && g.suspendus?.[b] ? PHRASES_SUSPENDU[b] : null;
}

/** Coche ou décoche « tout seul » ; décocher oublie aussi la suspension (elle repartirait de zéro au prochain essai). */
export async function reglerToutSeul(b: BoutiquePassage, v: boolean) {
  await reglerProfil(`gratuits.${CASES_TOUT_SEUL[b]}`, v);
  if (!v && etat.profil.gratuits.suspendus?.[b]) await reglerProfil(`gratuits.suspendus.${b}`, false);
}

/** Les passages de la chaîne, dans l'ordre. Lot LU2b-4b : la récupération de la semaine des offres Luna s'ajoutera
 * ICI (même chaîne : même dossier de navigateur du profil). */
const PASSAGES: {
  cle: BoutiquePassage;
  actif: (g: typeof etat.profil.gratuits) => boolean;
  fait: (g: typeof etat.profil.gratuits) => number | undefined;
  reglage: 'gratuits.derniere' | 'gratuits.psplusDernier' | 'gratuits.gogDernier';
  periode: number;
  lancer: () => Promise<IssuePassage>;
}[] = [
  { cle: 'epic', actif: (g) => g.auto, fait: (g) => g.derniere, reglage: 'gratuits.derniere', periode: JOUR_S, lancer: () => obtenirTout(true) },
  { cle: 'psplus', actif: (g) => g.psplus, fait: (g) => g.psplusDernier, reglage: 'gratuits.psplusDernier', periode: SEMAINE_S, lancer: () => recolterPsPlus(true) },
  { cle: 'gog', actif: (g) => g.gog, fait: (g) => g.gogDernier, reglage: 'gratuits.gogDernier', periode: JOUR_S, lancer: () => recuperer('gog', true) },
];

interface Minuterie {
  profil: string;
  intervalle: ReturnType<typeof setInterval> | null;
  tour: ReturnType<typeof setTimeout> | null;
  dernierTic: number;
  /** Un tour a trouvé la chaîne déjà en route (celle d'un profil d'avant) : il repart à la fin de celle-ci. */
  apresChaine: boolean;
  /** Les jeux du compte GOG ont été relus pour cette ouverture du profil. */
  gogLu: boolean;
  /** La relecture des jeux du compte GOG (`gogAuDemarrage`, passée par +layout.svelte : gog.svelte.ts importe ce
   * module, pas d'import circulaire). */
  lireGog: ((profil: string) => Promise<void>) | null;
}

/** La seule minuterie (variable de module, REMPLACÉE à chaque ouverture de profil, arrêtée à la sortie). */
let minuterie: Minuterie | null = null;
/** La chaîne en route (une seule à la fois, quel que soit le profil). */
let chaine: Promise<void> | null = null;

/** Ce que seule l'interface voit (posé par +layout.svelte) : vrai quand l'écran est occupé (Taodbox par son URL, partie,
 * lancement, émulateur seul, serveur). */
let occupeCoteInterface: () => boolean = () => false;
export function poserGardeInterface(occupe: () => boolean) {
  occupeCoteInterface = occupe;
}

/** Le bureau est-il libre côté interface (ni Taodbox, ni partie) ? Une erreur : non. */
export function bureauLibre(): boolean {
  try {
    return !auCanape() && !occupeCoteInterface();
  } catch {
    return false;
  }
}

/** Les messages gardés pendant une partie ou Taodbox, montrés au retour au bureau (au profil qui les a reçus). */
const toastsEnAttente: { profil: string; texte: string; ton?: TypeToast }[] = [];
const PLAFOND_TOASTS_EN_ATTENTE = 20;
/** Le début d'un message gardé, montré au retour. */
export const PREFIXE_GARDE = 'Pendant ta partie : ';

/** Un message d'un passage automatique : jamais par-dessus une partie ni dans Taodbox (il attend le retour au bureau),
 * et jamais à un autre profil que `profil`, celui qui a lancé le passage (ni montré, ni gardé). */
export function toastAuBureau(profil: string | null | undefined, texte: string, ton?: TypeToast) {
  if (!profil || !toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  if (bureauLibre()) {
    toast(texte, ton);
    return;
  }
  if (toastsEnAttente.length < PLAFOND_TOASTS_EN_ATTENTE) toastsEnAttente.push({ profil, texte, ton });
}

/** Montre les messages en attente (seulement ceux du profil ouvert ; ceux d'un autre sont oubliés), précédés de
 * « Pendant ta partie : » ; une alerte reste jusqu'à ce qu'on la ferme. */
export function montrerToastsEnAttente() {
  if (!bureauLibre()) return;
  const ouvert = etat.profilOuvert?.id;
  for (const t of toastsEnAttente.splice(0)) {
    if (!toujoursLeMeme(t.profil, ouvert)) continue;
    const reste = t.ton === 'alerte' || t.ton === 'erreur';
    toast(`${PREFIXE_GARDE}${t.texte}`, t.ton, { jusquaFermeture: reste });
  }
}

/** Les messages en attente (tests). */
export function nombreToastsEnAttente(): number {
  return toastsEnAttente.length;
}

/** Démarre LA minuterie des passages pour ce profil (une précédente est arrêtée) ; rien en mode simulé. `lireGog` : la
 * relecture des jeux du compte GOG, une fois par ouverture, après le jeu offert de GOG. */
export function demarrerMinuterieGratuits(profil: string, o: { lireGog?: (profil: string) => Promise<void> } = {}) {
  arreterMinuterieGratuits();
  if (etat.pc.firehouse.simule) return;
  const m: Minuterie = { profil, intervalle: null, tour: null, dernierTic: Date.now(), apresChaine: false, gogLu: false, lireGog: o.lireGog ?? null };
  minuterie = m;
  m.intervalle = setInterval(() => tic(m), PERIODE_TOUR_MS);
  planifierTour(m, DELAI_PREMIER_TOUR_MS);
}

/** Arrête la minuterie (changement ou sortie du profil) ; la chaîne en route s'arrête à sa prochaine étape. */
export function arreterMinuterieGratuits() {
  const m = minuterie;
  minuterie = null;
  if (m) {
    if (m.intervalle !== null) clearInterval(m.intervalle);
    if (m.tour !== null) clearTimeout(m.tour);
  }
  toastsEnAttente.length = 0;
}

/** Une minuterie tourne-t-elle, et pour quel profil (tests) ? */
export function profilDeLaMinuterie(): string | null {
  return minuterie?.profil ?? null;
}

/** Au-delà de ce retard d'un tic, c'est une sortie de veille (le tic dormait). */
export const SEUIL_VEILLE_MS = PERIODE_TOUR_MS + DELAI_REPRISE_MS;

/** Le tic de 30 min. Un écart plus long (sortie de veille) ou négatif (horloge reculée) : attendre 2 min. */
function tic(m: Minuterie) {
  if (minuterie !== m) return;
  const t = Date.now();
  const ecart = t - m.dernierTic;
  m.dernierTic = t;
  if (ecart > SEUIL_VEILLE_MS || ecart < 0) {
    planifierTour(m, DELAI_REPRISE_MS);
    return;
  }
  void tourGratuits(m);
}

function planifierTour(m: Minuterie, delai: number) {
  if (m.tour !== null) clearTimeout(m.tour);
  m.tour = setTimeout(() => {
    m.tour = null;
    if (minuterie === m) void tourGratuits(m);
  }, delai);
}

/** Au retour au bureau (fin d'une partie, sortie de Taodbox) : les messages gardés se montrent, et un tour part 2 min
 * plus tard (un passage reporté repart alors). */
export function retourAuBureauGratuits() {
  montrerToastsEnAttente();
  const m = minuterie;
  if (m) planifierTour(m, DELAI_REPRISE_MS);
}

/** Pour +layout.svelte : suit l'état « occupé » de l'écran et signale le RETOUR au bureau (occupé → libre, un profil
 * ouvert). Rend la fonction à appeler à chaque changement. */
export function suiviRetourAuBureau(): (occupe: boolean, profilOuvert: boolean) => void {
  let avant = false;
  return (occupe, profilOuvert) => {
    if (avant && !occupe && profilOuvert) retourAuBureauGratuits();
    avant = occupe;
  };
}

/** Pour +layout.svelte : la minuterie du profil, seulement quand le démarrage est fini (`--taodbox` a pris sa page) et
 * qu'un profil est ouvert. Rend son arrêt (nettoyage de l'effet), ou null. */
export function minuterieDuProfil(demarrageFini: boolean, profil: string | null, o: { lireGog?: (profil: string) => Promise<void> } = {}): (() => void) | null {
  if (!demarrageFini || !profil) return null;
  demarrerMinuterieGratuits(profil, o);
  return arreterMinuterieGratuits;
}

/** Un tour, tout de suite, pour la minuterie en place (rend quand la chaîne est finie ; tests). */
export function tourMaintenant(): Promise<void> {
  const m = minuterie;
  return m ? tourGratuits(m) : Promise.resolve();
}

function tourGratuits(m: Minuterie): Promise<void> {
  if (chaine) {
    m.apresChaine = true;
    return chaine;
  }
  const c = chaineGratuits(m)
    .catch(() => {})
    .finally(() => {
      chaine = null;
      const n = minuterie;
      if (n && n.apresChaine) {
        n.apresChaine = false;
        planifierTour(n, DELAI_REPRISE_MS);
      }
    });
  chaine = c;
  return c;
}

/** La chaîne d'un tour : la garde (interface puis cœur) avant CHAQUE étape, l'un après l'autre. Un écran occupé : le
 * tour s'arrête, sans rien noter ; il repart au retour au bureau (`retourAuBureauGratuits`) ou au tic suivant. */
async function chaineGratuits(m: Minuterie): Promise<void> {
  const vivante = () => minuterie === m && toujoursLeMeme(m.profil, etat.profilOuvert?.id);
  const libre = async (): Promise<boolean> => {
    if (!vivante() || etat.pc.firehouse.simule || !bureauLibre()) return false;
    const code = await api.passageOccupe().catch(() => null);
    return vivante() && code === null;
  };
  if (!(await libre())) return;
  // Ce qui attendait (un message) se montre d'abord.
  montrerToastsEnAttente();
  // Un profil déjà connecté à Epic : sa session est revérifiée (une fois par ouverture ; « pas sûr » : pas avant 6 h).
  if (etat.profil.gratuits.connectes.epic) await verifierEpic({ programme: true });
  for (const p of PASSAGES) {
    const g = etat.profil.gratuits;
    if (!p.actif(g) || g.suspendus?.[p.cle]) continue;
    if (!passageDu(Math.floor(Date.now() / 1000), p.fait(g), g.essais?.[p.cle], p.periode)) continue;
    if (!(await libre())) return;
    const issue = await p.lancer();
    const fin = Math.floor(Date.now() / 1000);
    if (issue === 'reporte') return;
    // Le profil a changé pendant le passage : rien n'est noté (jamais dans les réglages d'un autre).
    if (!vivante()) return;
    if (issue === 'fait' || issue === 'montre') {
      await reglerProfil(p.reglage, fin);
      if (g.essais?.[p.cle]) await reglerProfil(`gratuits.essais.${p.cle}`, 0);
    } else if (issue === 'connexion') {
      // Suspendu jusqu'à une connexion repérée (`noterConnexion`) : un message une seule fois (une boutique suspendue
      // est sautée plus haut), et une phrase qui reste dans son bloc de 🛒 Boutiques.
      await reglerProfil(`gratuits.suspendus.${p.cle}`, true);
      toastAuBureau(m.profil, MESSAGES_SUSPENDU[p.cle], 'alerte');
    } else {
      // Un échec muet (réseau, liste illisible) : gardé dans le profil (une réouverture de Frogtend ne réessaie pas
      // aussitôt), et la chaîne s'arrête (hors ligne, les suivants échoueraient aussi).
      await reglerProfil(`gratuits.essais.${p.cle}`, fin);
      return;
    }
  }
  // Lot C4a : les jeux du compte GOG, relus APRÈS le jeu offert de GOG (même compte, même fenêtre), une fois par
  // ouverture du profil. Comme tout passage automatique, jamais dans Taodbox (décision de Seb, 23/12) : ils le sont au
  // retour au bureau.
  if (!m.gogLu && m.lireGog) {
    if (!(await libre())) return;
    m.gogLu = true;
    await m.lireGog(m.profil);
  }
}

/** Les vérifications Epic oubliées (tests). */
export function oublierVerificationsEpic() {
  verificationsEpic.clear();
  epicVerifie.clear();
}
