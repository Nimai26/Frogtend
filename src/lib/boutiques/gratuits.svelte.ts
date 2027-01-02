// Les jeux offerts (lot 9). Décision de Seb (02/10) : Frogtend essaie de les obtenir TOUT SEUL ; si ça bloque
// (connexion, captcha, page changée), la page de la boutique s'affiche et on finit soi-même. Epic pour commencer.
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type JeuOffert, type OffreGratuite, type OffresVues, type Recolte, type RecoltePsPlus, type VerificationEpic } from '$lib/api';
import { confirmer, fermerToast, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus, type TypeToast } from '$lib/dialogues/messages';
import { etat, reglerProfil } from '$lib/etat.svelte';
import { auCanape } from '$lib/taodbox/canape';
import { toujoursLeMeme } from './jeu-boutique';

export const gratuits = $state<{
  liste: JeuOffert[];
  offres: OffresVues | null;
  erreurListe: unknown;
  enCours: string | null;
  psplusEnCours: boolean;
  psplusConcept: string | null;
  boutique: 'gog' | null;
  lectureGog: boolean;
  gogDeconnecte: boolean;
  epicRetenue: { profil: string; retenue: boolean | null } | null;
  epicExpiree: string | null;
  epicConfirmable: { profil: string; valeur: boolean | null } | null;
  reconnexionEpic: string | null;
  verificationEpic: string | null;
  toutEpic: boolean;
  confirmationEpic: string | null;
  causeConfirmationEpic: { profil: string; cause: CauseConfirmationEpic } | null;
  reussiteConfirmationEpic: { profil: string; quand: number } | null;
}>({
  liste: [],
  // 0.286.0 (contrat 1.81) : toute la liste de Firehouse gardée pour le profil (Epic à venir, PS Plus, GOG).
  offres: null,
  // 0.286.0 : l'erreur de la dernière lecture quand AUCUNE liste n'a pu être montrée (null : lue).
  erreurListe: null,
  enCours: null,
  psplusEnCours: false,
  // 0.286.0 (Seb 29/12 « avoir les deux ») : le jeu PS Plus ajouté seul en ce moment, et ceux que le bilan a dits
  // « dans ta bibliothèque » (en mémoire, pour CE profil seulement).
  psplusConcept: null,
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
  // 0.281.0 (Seb 26/12) : compte vu déconnecté, « Se souvenir de moi » est-il là (Epic demandera seulement de confirmer
  // le compte, « Continuer ») ? Lu par le cœur (noms de cookies seulement) ; en mémoire, pour CE profil seulement.
  epicConfirmable: null,
  // Lot LU2b-1 : « Me reconnecter » tourne pour ce profil (déconnexion du navigateur) : les boutons d'Epic attendent.
  reconnexionEpic: null,
  // 0.281.0 : la page cachée de la vérification (ou la lecture de « Se souvenir de moi ») tourne pour ce profil (30 s au
  // plus) : la page le dit, et les boutons d'Epic attendent.
  verificationEpic: null,
  // 0.281.0 : « Tout obtenir » d'Epic tourne (un clic ou le passage automatique) : un `$state`, pour que les boutons ne
  // clignotent pas entre deux jeux.
  toutEpic: false,
  // 0.282.0 (Seb 27/12) : la confirmation automatique du compte Epic tourne pour ce profil (une minute au plus) : la page
  // le dit, et les boutons d'Epic attendent.
  confirmationEpic: null,
  // 0.282.0 : la confirmation automatique n'a pas abouti (pour CE profil) : la phrase de la page dit pourquoi.
  causeConfirmationEpic: null,
  // 0.282.0 : la confirmation automatique a réussi (pour CE profil) : une ligne discrète, jamais un message.
  reussiteConfirmationEpic: null,
});

/** Ce que Frogtend conseille pour qu'Epic garde la connexion, et le code qu'Epic peut demander (lot LU2b-1). */
export const CONSEIL_SE_SOUVENIR_EPIC =
  'Sur la page d’Epic, coche la case « Se souvenir de moi » (« Remember me ») pour rester connecté. Si Epic te demande un code (reçu par SMS, e-mail ou dans une application), tape-le toi-même sur sa page : Frogtend ne voit jamais ce code, ni ton mot de passe.';

/** La phrase près de « ✅ Connecté à Epic » quand la connexion n'est pas retenue (lot LU2b-1). */
export const PHRASE_EPIC_NON_RETENUE =
  '⚠ Epic ne gardera ta connexion que quelques heures, puis il faudra te reconnecter. Pour l’éviter, clique « Me reconnecter » et coche « Se souvenir de moi » (« Remember me ») sur la page d’Epic.';

/** La phrase de la page quand la connexion Epic du profil a expiré et qu'Epic ne se souvient pas du compte (il faudra
 * se reconnecter vraiment). */
export const PHRASE_EPIC_EXPIREE =
  '⚠ Ta connexion à Epic a expiré. Clique « Se connecter à Epic », reconnecte-toi et coche « Se souvenir de moi » (« Remember me ») sur la page d’Epic, pour qu’elle dure.';

/** 0.281.0 (Seb 26/12) : la phrase quand Epic se souvient du compte et demande seulement de le confirmer. */
export const PHRASE_EPIC_A_CONFIRMER =
  '⚠ Epic demande de confirmer que c’est bien toi. En général, c’est un clic sur ton compte (ou sur « Continuer »), sans mot de passe : clique « Confirmer mon compte Epic ».';

/** La fin de la phrase quand les jeux offerts attendent la reconnexion (case « tout seul » cochée). */
export const SUFFIXE_REPRISE_EPIC = 'Les jeux offerts reprendront tout seuls juste après.';

/** Le message gardé à l'écran pendant que la fenêtre de confirmation est ouverte (0.281.0). */
export const MESSAGE_CONFIRMATION_EPIC =
  '🔑 Sur la page d’Epic, clique sur ton compte (ou sur « Continuer »), puis ferme la fenêtre. Si Epic te demande ton mot de passe ou un code, tape-le toi-même : Frogtend ne voit jamais ni l’un ni l’autre.';

/** Le toast quand Epic demande de confirmer le compte (0.281.0) : court, il renvoie au bouton de 🛒 Boutiques. */
export const MESSAGE_EPIC_A_CONFIRMER =
  '🔑 Epic demande de confirmer ton compte : va dans 🛒 Boutiques et clique « Confirmer mon compte Epic » (en général un clic, sans mot de passe).';

/** 0.282.0 : les issues de la confirmation automatique rendues par le cœur (`epic_confirmation::ISSUES_INTERFACE`, la
 * MÊME liste fermée, test Rust). */
// 0.285.0 (Seb 29/12) : « fait_apres_connexion » : la carte n'a pas suffi, « Sign in » de la boutique (un clic) a fait la
// connexion, prouvée. Relecture : « pas_reconnecte » / « pas_reconnecte_sign_in » : la boutique ne t'a pas reconnecté
// après le clic sur la carte (sans, ou après, le clic « Sign in ») ; une cause à part, jamais « delai ».
export const ISSUES_CONFIRMATION_EPIC = [
  'confirme',
  'fait_apres_connexion',
  'defi',
  'page_inconnue',
  'plusieurs_comptes',
  'delai',
  'reporte',
  'non_tente',
  'coupe',
  'interrompu',
  'a_verifier',
  'sans_souvenir',
  'deja_connecte',
  'pas_reconnecte',
  'pas_reconnecte_sign_in',
] as const;
export type IssueConfirmationEpic = (typeof ISSUES_CONFIRMATION_EPIC)[number];
/** Les issues qui disent un échec (un message au bureau, une phrase dans la page). */
export const CAUSES_CONFIRMATION_EPIC = [
  'defi',
  'page_inconnue',
  'plusieurs_comptes',
  'delai',
  'coupe',
  'pas_reconnecte',
  'pas_reconnecte_sign_in',
] as const;
export type CauseConfirmationEpic = (typeof CAUSES_CONFIRMATION_EPIC)[number];

/** Le début de la phrase quand Frogtend n'a pas pu confirmer tout seul (page inconnue, délai). */
export const PREFIXE_ECHEC_CONFIRMATION_EPIC = '⚠ Frogtend n’a pas pu confirmer ton compte tout seul.';

/** 0.282.0 : le message (une fois, au bureau) quand la confirmation automatique n'a pas abouti, par cause. */
export const MESSAGES_ECHEC_CONFIRMATION_EPIC: Record<CauseConfirmationEpic, string> = {
  defi: '🔑 Epic demande ton mot de passe ou une vérification pour confirmer ton compte : Frogtend n’y touche pas. Va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
  page_inconnue: '🔑 Epic demande de confirmer ton compte, mais sa page n’est pas celle que Frogtend connaît : il n’a rien touché. Va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
  plusieurs_comptes: '🔑 Epic propose plusieurs comptes : Frogtend ne choisit pas à ta place. Va dans 🛒 Boutiques, clique « Confirmer mon compte Epic », puis choisis le tien.',
  delai: '🔑 Epic n’a pas répondu à temps (connexion à Internet ?). Va dans 🛒 Boutiques et clique « Confirmer mon compte Epic » : en général, un clic sur ton compte suffit.',
  coupe: '🔑 Frogtend n’a pas pu confirmer ton compte Epic tout seul, deux fois de suite : il attend que tu le fasses toi-même une fois. Va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
  pas_reconnecte: '🔑 Frogtend a cliqué sur ton compte Epic, mais Epic ne t’a pas reconnecté : va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
  pas_reconnecte_sign_in: '🔑 Frogtend a cliqué sur ton compte Epic (puis sur « Sign in »), mais Epic ne t’a pas reconnecté : va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
};

/** 0.282.0 : la phrase de la page (à la place de `PHRASE_EPIC_A_CONFIRMER`) après un échec, par cause. */
export const PHRASES_ECHEC_CONFIRMATION_EPIC: Record<CauseConfirmationEpic, string> = {
  defi: '⚠ Epic demande ton mot de passe ou une vérification. Clique « Confirmer mon compte Epic » et fais-la toi-même sur sa page : Frogtend ne voit jamais ni ton mot de passe ni ton code.',
  page_inconnue: `${PREFIXE_ECHEC_CONFIRMATION_EPIC} ${PHRASE_EPIC_A_CONFIRMER.replace(/^⚠ /, '')}`,
  plusieurs_comptes: '⚠ Epic propose plusieurs comptes. Clique « Confirmer mon compte Epic », puis clique sur le tien (sans mot de passe).',
  delai: `${PREFIXE_ECHEC_CONFIRMATION_EPIC} ${PHRASE_EPIC_A_CONFIRMER.replace(/^⚠ /, '')}`,
  coupe: '⚠ Frogtend ne confirme plus ton compte Epic tout seul (deux essais sans succès). Clique « Confirmer mon compte Epic » ; si Epic demande ton mot de passe ou un code, tape-le toi-même : Frogtend ne voit jamais ni l’un ni l’autre. Ensuite, il le refera tout seul.',
  pas_reconnecte: '⚠ Frogtend a cliqué sur ton compte Epic, mais Epic ne t’a pas reconnecté. Clique « Confirmer mon compte Epic ».',
  pas_reconnecte_sign_in: '⚠ Frogtend a cliqué sur ton compte Epic (puis sur « Sign in »), mais Epic ne t’a pas reconnecté. Clique « Confirmer mon compte Epic ».',
};

/** 0.282.0 : la ligne pendant la confirmation automatique. */
export const PHRASE_CONFIRMATION_EPIC_EN_COURS = '⏳ Frogtend confirme ton compte Epic (deux minutes au plus).';

/** Une issue reçue du cœur, lue dans la liste fermée (pur, testé) : un code inconnu compte comme « page inconnue »
 * (prudence : un échec, jamais une réussite). */
export function lireIssueConfirmationEpic(v: unknown): IssueConfirmationEpic {
  return (ISSUES_CONFIRMATION_EPIC as readonly unknown[]).includes(v) ? (v as IssueConfirmationEpic) : 'page_inconnue';
}

/** 0.282.0 : la ligne discrète après une confirmation automatique réussie (pure, testée) : « aujourd’hui à 14 h 02 »,
 * « hier à … », sinon « le 26/12 à … ». */
export function phraseReussiteConfirmationEpic(quand: number, maintenant: number): string {
  const d = new Date(quand);
  const heure = `${d.getHours()} h ${String(d.getMinutes()).padStart(2, '0')}`;
  const jour = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const ecart = Math.round((jour(new Date(maintenant)) - jour(d)) / 86_400_000);
  const quandDit =
    ecart === 0
      ? `aujourd’hui à ${heure}`
      : ecart === 1
        ? `hier à ${heure}`
        : `le ${String(d.getDate()).padStart(2, '0')}/${String(d.getMonth() + 1).padStart(2, '0')} à ${heure}`;
  return `Epic a demandé de confirmer ton compte ${quandDit} : Frogtend l’a fait tout seul.`;
}

/** Faut-il prévenir que la connexion Epic ne tiendra que quelques heures (pur, testé) ? Seulement si le compte est
 * connecté ET que « Se souvenir de moi » est absent ; illisible (null) ou inconnu : rien d'inquiétant à dire. */
export function alerteEpicNonRetenue(connecte: boolean, retenue: boolean | null | undefined): boolean {
  return connecte && retenue === false;
}

/** L'état du compte Epic tel que la page le montre (0.281.0) : un seul à la fois. */
export type EtatEpic = 'connecte' | 'a_confirmer' | 'deconnecte' | 'inconnu';

/** Ce que l'état se calcule (tout pour le profil ouvert). */
export interface EntreesEtatEpic {
  /** Le compte est retenu connecté (réglage du profil). */
  connecte: boolean;
  /** « Se souvenir de moi » lu (connecté seulement). */
  retenue: boolean | null | undefined;
  /** Le compte a été VU déconnecté (vérification, passage « Connexion », ou passage automatique suspendu). */
  vuDeconnecte: boolean;
  /** « Se souvenir de moi » présent alors que le compte n'est pas connecté (null : pas lu). */
  confirmable: boolean | null;
  /** Le passage automatique d'Epic attend une reconnexion (case « tout seul » cochée). */
  suspendu: boolean;
  /** 0.282.0 : la confirmation automatique n'a pas abouti (sa cause), ou null. */
  cause?: CauseConfirmationEpic | null;
}

/** L'état du compte Epic et SA phrase, unique (pur, testé, 0.281.0) : les deux chemins vers « déconnecté » (la
 * vérification, un passage « Connexion ») mènent ici, et la page n'a plus qu'une ligne d'alerte. */
export function etatEpic(e: EntreesEtatEpic): { etat: EtatEpic; phrase: string | null } {
  if (e.connecte) return { etat: 'connecte', phrase: alerteEpicNonRetenue(true, e.retenue) ? PHRASE_EPIC_NON_RETENUE : null };
  const suite = e.suspendu ? ` ${SUFFIXE_REPRISE_EPIC}` : '';
  if (e.vuDeconnecte && e.confirmable === true) {
    const base = e.cause ? PHRASES_ECHEC_CONFIRMATION_EPIC[e.cause] : PHRASE_EPIC_A_CONFIRMER;
    return { etat: 'a_confirmer', phrase: `${base}${suite}` };
  }
  if (e.vuDeconnecte) return { etat: 'deconnecte', phrase: `${PHRASE_EPIC_EXPIREE}${suite}` };
  return { etat: 'inconnu', phrase: null };
}

/** « Se souvenir de moi » lu (compte déconnecté) pour le profil OUVERT, ou null. */
export function epicConfirmableDuProfil(): boolean | null {
  const c = gratuits.epicConfirmable;
  return c && c.profil === etat.profilOuvert?.id ? c.valeur : null;
}

/** Le compte Epic du profil OUVERT a-t-il été vu déconnecté (vérification, passage « Connexion », suspension) ? */
export function epicVuDeconnecte(): boolean {
  const id = etat.profilOuvert?.id;
  return !!id && (gratuits.epicExpiree === id || !!etat.profil.gratuits.suspendus?.epic);
}

/** 0.281.0 : la vérification cachée du compte Epic (ou la lecture de « Se souvenir de moi ») tourne pour le profil
 * OUVERT. */
export function verificationEpicEnCoursDuProfil(): boolean {
  return gratuits.verificationEpic !== null && gratuits.verificationEpic === etat.profilOuvert?.id;
}

/** 0.281.0 : la ligne de la page pendant l'attente de la vérification (pur, testé) : le jeu qui attend, s'il y en a un. */
export function phraseAttenteEpic(verification: boolean, titre: string | null): string | null {
  if (!verification) return null;
  return titre
    ? `⏳ Frogtend vérifie ton compte Epic (30 secondes au plus), puis il obtient « ${titre} » tout seul.`
    : '⏳ Frogtend vérifie ton compte Epic (30 secondes au plus).';
}

/** L'état Epic du profil OUVERT (0.281.0). */
export function etatEpicDuProfil(): { etat: EtatEpic; phrase: string | null } {
  return etatEpic({
    connecte: etat.profil.gratuits.connectes.epic,
    retenue: epicRetenueDuProfil(),
    vuDeconnecte: epicVuDeconnecte(),
    confirmable: epicConfirmableDuProfil(),
    suspendu: phraseSuspendu('epic') !== null,
    cause: causeConfirmationEpicDuProfil(),
  });
}

/** 0.282.0 : la cause de l'échec de la confirmation automatique, pour le profil OUVERT, ou null. */
export function causeConfirmationEpicDuProfil(): CauseConfirmationEpic | null {
  const c = gratuits.causeConfirmationEpic;
  return c && c.profil === etat.profilOuvert?.id ? c.cause : null;
}

/** 0.282.0 : la confirmation automatique tourne pour le profil OUVERT. */
export function confirmationEpicEnCoursDuProfil(): boolean {
  return gratuits.confirmationEpic !== null && gratuits.confirmationEpic === etat.profilOuvert?.id;
}

/** 0.282.0 : la ligne discrète de la réussite, pour le profil OUVERT connecté, ou null. */
export function reussiteConfirmationEpicDuProfil(maintenant: number = Date.now()): string | null {
  const r = gratuits.reussiteConfirmationEpic;
  if (!r || r.profil !== etat.profilOuvert?.id || !etat.profil.gratuits.connectes.epic) return null;
  return phraseReussiteConfirmationEpic(r.quand, maintenant);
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
  if (!profil || !toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  const v = connexionApres(etatResultat);
  const avant = etat.profil.gratuits.connectes[b];
  // 0.281.0 : le compte avait été VU déconnecté (vérification, passage « Connexion », suspension) : une connexion vue
  // maintenant est une RECONNEXION.
  const reconnexion = b === 'epic' && v === true && avant === false && epicVuDeconnecte();
  if (v !== null && avant !== v) await reglerProfil(`gratuits.connectes.${b}`, v);
  // 0.281.0 : Epic vu connecté : l'expiration, « à confirmer » et son message sont oubliés ; après une reconnexion, les
  // jeux offerts en attente partent au prochain tour court (une fois par reconnexion, pas de boucle).
  if (b === 'epic' && v === true && toujoursLeMeme(profil, etat.profilOuvert?.id)) {
    if (gratuits.epicExpiree === profil) gratuits.epicExpiree = null;
    if (gratuits.epicConfirmable?.profil === profil) gratuits.epicConfirmable = null;
    expirationsDites.delete(profil);
    confirmationsTentees.delete(profil);
    if (gratuits.causeConfirmationEpic?.profil === profil) gratuits.causeConfirmationEpic = null;
    if (reconnexion) relancerApresReconnexion(profil);
  }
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
      return { texte: auCanape() ? messageConnexionAuBureau(n) : `🔑 Connecte-toi à ${n} dans la fenêtre ouverte, puis réessaie.`, ton: 'alerte' };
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
  // 0.292.0 (relecture du 30/12) : la page de GOG ne montre plus toujours sa bannière ; en programmé, la récupération
  // ne part que si Firehouse annonce un jeu offert GOG EN COURS (sinon jamais d'appel à GOG : pas de fenêtre montrée
  // un jour sans jeu offert). Liste de Firehouse pas encore lue : reporté.
  if (discret && b === 'gog') {
    // La liste GARDÉE (aucun réseau), relue ici : la chaîne ne passe pas toujours par la relecture d'Epic avant.
    try {
      gratuits.offres = (await api.gratuitsOffres?.()) ?? gratuits.offres;
    } catch {
      // Gardée telle quelle.
    }
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    if (!gratuits.offres) return 'reporte';
    if (!offresGog(gratuits.offres.offres ?? []).length) return 'fait';
  }
  const dire = parleur(discret, profil);
  gratuits.boutique = b;
  try {
    const r = await api.gratuitsRecuperer(b, profil, discret);
    // Le profil a changé pendant l'attente : rien n'est retenu ni dit (jamais à un autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    if (b === 'gog') gratuits.gogDeconnecte = r.etat === 'connexion';
    // Seb (30/12) : le jeu offert du moment récupéré, ou déjà là — sa carte dit « ✅ Dans ta bibliothèque », gardé
    // dans le profil (50 au plus).
    if (b === 'gog' && gogPrisPar(r)) {
      const cles = offresGog(gratuits.offres?.offres ?? []).map(cleOffreGog);
      if (cles.length) {
        const avant = (etat.profil.gratuits.gogBiblio ?? []).filter((c) => !cles.includes(c));
        await reglerProfil('gratuits.gogBiblio', [...avant, ...cles].slice(-PSPLUS_BIBLIO_MAX));
      }
    }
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
    { const m = texteEchecClic(e); dire(m.texte, m.ton); }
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
  if (r.etat === 'faite' || r.etat === 'aucun') return 'fait';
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

/** Relit la liste des jeux offerts (Firehouse, contrat 1.81) ; rend faux si elle n'a pas pu être lue (liste vidée). */
export async function lireGratuits(): Promise<boolean> {
  // Le compte Epic du lanceur n'est reconnu comme celui du profil que s'il a accepté « les jeux de mes comptes »
  // (lot B) : un autre membre de la famille, avec SON compte Epic, ne voit jamais « obtenu » à tort.
  let lue: boolean;
  try {
    gratuits.liste = await api.gratuitsListe(etat.profil.boutiquesPc.possedes === 'oui');
    gratuits.erreurListe = null;
    lue = true;
  } catch (e) {
    gratuits.liste = [];
    gratuits.erreurListe = e ?? 'inconnue';
    lue = false;
  }
  // 0.286.0 : la liste gardée entière (aucun réseau : `gratuits_liste` vient de la relire).
  try {
    gratuits.offres = (await api.gratuitsOffres?.()) ?? null;
  } catch {
    gratuits.offres = null;
  }
  return lue;
}

/** 0.286.0 : les offres d'Epic à venir ou mystère, montrées à part (« à venir »), sans bouton (pur, testé). */
export function offresEpicAVenir(o: OffreGratuite[]): OffreGratuite[] {
  return o.filter((x) => x.boutique === 'epic' && (x.a_venir || x.type === 'mystere'));
}

/** 0.286.0 : les jeux PS Plus du mois (essential, en cours) de la liste de Firehouse (pur, testé). */
export function jeuxDuMoisPsPlus(o: OffreGratuite[]): OffreGratuite[] {
  return o.filter((x) => x.boutique === 'psplus' && x.abonnement === 'essential' && !x.a_venir);
}

/** 0.286.0 : l'offre GOG de la liste de Firehouse, s'il y en a une en cours (pur, testé). */
export function offresGog(o: OffreGratuite[]): OffreGratuite[] {
  return o.filter((x) => x.boutique === 'gog' && !x.a_venir);
}

/** « jusqu’au 5 janvier », « jusqu’au 5 janvier environ » (`fin_approx`), « à partir du 30 décembre » (à venir), ou
 * vide (pur, testé). */
export function phraseDateOffre(o: Pick<OffreGratuite, 'debut' | 'fin' | 'fin_approx' | 'a_venir'>): string {
  const jour = (d: string) => new Date(d).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', timeZone: 'Europe/Paris' });
  if (o.a_venir && o.debut && !Number.isNaN(new Date(o.debut).getTime())) return `à partir du ${jour(o.debut)}`;
  if (!o.fin || Number.isNaN(new Date(o.fin).getTime())) return '';
  return `jusqu’au ${jour(o.fin)}${o.fin_approx ? ' environ' : ''}`;
}

/** La phrase sous les jeux offerts d'Epic quand il n'y en a aucun à récupérer (pur, testé) : la liste est lue mais vide
 * (normal, pendant le coffre par exemple), le jeton est refusé, la route n'existe pas encore, ou Firehouse est injoignable
 * sans aucune liste gardée. Null : il y a des jeux à montrer. */
export function phraseListeEpic(nombre: number, offres: OffresVues | null, erreur: unknown): string | null {
  if (nombre > 0) return null;
  if (erreur === null || erreur === undefined) return offres ? 'Pas de jeu offert Epic en ce moment.' : 'Aucun jeu offert lu pour l’instant.';
  const sorte = typeof erreur === 'object' ? (erreur as { sorte?: unknown }).sorte : undefined;
  if (sorte === 'jeton_refuse') return `🔑 ${motifDuRefus(erreur)}`;
  if (sorte === 'refus') return `⛔ Firehouse refuse cette liste à ton profil (${motifDuRefus(erreur)}).`;
  if (sorte === 'introuvable') return 'Firehouse ne propose pas encore cette liste.';
  if (sorte === 'reseau') return 'Firehouse ne répond pas, et aucune liste n’a encore été reçue (connexion à Internet ?).';
  return `La liste de Firehouse n’a pas encore pu être reçue : ${motifDuRefus(erreur)}`;
}

const NOMS_BOUTIQUES: Record<string, string> = { epic: 'Epic', gog: 'GOG', psplus: 'PS Plus', prime: 'Prime' };

/** Les sources en panne chez Firehouse dont les offres datent d'un relevé précédent : « Liste Epic du 28 décembre » (pur,
 * testé). Une source jamais relevée (Prime avant le premier envoi) n'est pas une panne à dire. */
export function sourcesEnPanne(v: OffresVues | null): string[] {
  if (!v) return [];
  return Object.entries(v.sources)
    .filter(([b, s]) => b in NOMS_BOUTIQUES && s.ok === false && !!s.releve_le && !Number.isNaN(new Date(s.releve_le).getTime()))
    .map(([b, s]) => `⚠ Liste ${NOMS_BOUTIQUES[b]} du ${new Date(s.releve_le as string).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', timeZone: 'Europe/Paris' })} (Firehouse n’a pas pu la relire depuis).`);
}

/** Le jeu PS Plus (concept) a-t-il été vu « dans ta bibliothèque » pour le profil ouvert ? */
export function psplusDansBibliotheque(concept: string | null): boolean {
  return !!concept && !!etat.profilOuvert && (etat.profil.gratuits.psplusBiblio ?? []).includes(concept);
}

/** Seb (30/12) : « 🎁 Tout obtenir » n'est mis en avant (vert) que s'il reste un jeu Epic à obtenir (pur, testé). */
export function resteAObtenir(liste: Pick<JeuOffert, 'obtenu'>[]): boolean {
  return liste.some((j) => !j.obtenu);
}

/** La clé d'un jeu offert GOG : son slug GOG, sinon son titre (pur, testé). */
export function cleOffreGog(o: OffreGratuite): string {
  return (o.ids.gog_slug ?? '').trim() || o.titre.trim();
}

/** Le jeu offert GOG a-t-il été vu récupéré (ou déjà là) pour le profil ouvert ? */
export function gogDansBibliotheque(o: OffreGratuite): boolean {
  return !!etat.profilOuvert && (etat.profil.gratuits.gogBiblio ?? []).includes(cleOffreGog(o));
}

/** Un passage GOG dit-il que le jeu offert est dans le compte (récupéré, ou déjà là) ? (pur, testé) */
export function gogPrisPar(r: Recolte): boolean {
  return r.etat === 'faite' && r.obtenus.length + r.deja >= 1;
}

/** Combien de jeux PS Plus « dans ta bibliothèque » un profil garde (les plus récents). */
export const PSPLUS_BIBLIO_MAX = 50;

/** 0.286.0 (relecture de sécurité) : le OUI ou le NON de la personne du profil au partage de la liste Prime. */
export async function reglerPartagePrime(v: 'oui' | 'non') {
  await reglerProfil('gratuits.partagePrime', v);
}

/** « Liste du 29 décembre à 17:18 » quand la dernière lecture a échoué (hors ligne), sinon null (pur, testé). */
export function phraseListeDu(v: OffresVues | null): string | null {
  if (!v || !v.echec || !v.recue_le) return null;
  const d = new Date(v.recue_le * 1000);
  const jour = d.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', timeZone: 'Europe/Paris' });
  const heure = d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit', timeZone: 'Europe/Paris' });
  return `Liste du ${jour} à ${heure} (Firehouse ne répond pas pour l’instant).`;
}

/** Les profils dont le compte Epic a déjà été revérifié depuis l'ouverture de Frogtend (une fois suffit). */
const epicVerifie = new Set<string>();
/** Lot LU2b-4a : la dernière vérification Epic PROGRAMMÉE de chaque profil (ms). Règle : une vérification programmée
 * par profil et par ouverture de Frogtend quand elle est sûre (`epicVerifie`) ; « pas sûr » (refus, réseau, page
 * illisible) ne se réessaie pas avant 6 h : 4 pages cachées par jour au plus, jamais une boucle. */
const verificationsEpic = new Map<string, number>();

/** 0.281.0 : la vérification Epic en route (une seule à la fois : 🛒 Boutiques et la minuterie ne lancent plus deux
 * pages cachées en même temps, constat du 26/12). */
let verificationEpicEnCours: Promise<void> | null = null;

/** Attend la fin de la vérification Epic en route, s'il y en a une (une obtention ne part jamais pendant elle). Un
 * rejet de la vérification ne remonte jamais à l'obtention qui attend. */
export async function attendreVerificationEpic() {
  while (verificationEpicEnCours) await verificationEpicEnCours.catch(() => {});
}

/** 0.281.0 (I4) : une lecture cachée d'Epic (vérification, « Se souvenir de moi ») devient LA lecture en route : une
 * obtention l'attend, une autre vérification aussi. */
async function seuleLectureEpic(v: Promise<void>) {
  verificationEpicEnCours = v;
  try {
    await v;
  } finally {
    if (verificationEpicEnCours === v) verificationEpicEnCours = null;
  }
}

/** Revérifie le VRAI état du compte Epic du profil ouvert (page cachée, aucun clic), une fois par ouverture de
 * Frogtend : « connecté » ne repose plus seulement sur un souvenir (Seb 20/11 : connecté avant que Frogtend sache le
 * retenir, il voyait encore « Se connecter »). Rien de sûr : l'état connu est gardé.
 * 0.281.0 (constat du 26/12) : une seule à la fois (une 2e attend la 1re et en prend le résultat ; `forcer` la refait
 * ensuite) ; jamais pendant une obtention ; un « reporté » du cœur (fenêtre d'Epic ouverte, partie) ne compte pas dans
 * les 6 h ; un résultat sûr n'est plus jeté parce qu'une obtention a commencé. */
export async function verifierEpic(o: { forcer?: boolean; programme?: boolean } = {}) {
  while (verificationEpicEnCours) {
    await verificationEpicEnCours.catch(() => {});
    if (!o.forcer) return;
  }
  await seuleLectureEpic(verifierEpicMaintenant(o));
}

async function verifierEpicMaintenant(o: { forcer?: boolean; programme?: boolean }) {
  const profil = etat.profilOuvert?.id;
  // Lot LU2b-1 : ce qui a été lu pour un autre profil est oublié.
  if (gratuits.epicRetenue && gratuits.epicRetenue.profil !== profil) gratuits.epicRetenue = null;
  if (gratuits.epicExpiree !== null && gratuits.epicExpiree !== profil) gratuits.epicExpiree = null;
  if (gratuits.epicConfirmable && gratuits.epicConfirmable.profil !== profil) gratuits.epicConfirmable = null;
  if (gratuits.causeConfirmationEpic && gratuits.causeConfirmationEpic.profil !== profil) gratuits.causeConfirmationEpic = null;
  if (gratuits.reussiteConfirmationEpic && gratuits.reussiteConfirmationEpic.profil !== profil) gratuits.reussiteConfirmationEpic = null;
  // Le message de connexion d'un autre profil ne reste pas à l'écran.
  if (toastConnexionEpic !== null && toastConnexionEpic.profil !== profil) fermerMessageConnexionEpic();
  // `forcer` : juste après la fenêtre de connexion, l'état se relit même si ce profil a déjà été vérifié.
  if (!isTauri() || etat.pc.firehouse.simule || !profil || (!o.forcer && epicVerifie.has(profil))) return;
  // 0.281.0 : une obtention (ou « Me reconnecter ») en route : son résultat dira l'état ; rien n'est compté.
  if (gratuits.enCours !== null || gratuits.toutEpic || gratuits.reconnexionEpic !== null) return;
  if (o.programme) {
    const derniere = verificationsEpic.get(profil);
    const t = Date.now();
    if (derniere !== undefined && derniere <= t && t - derniere < REESSAI_S * 1000) return;
  }
  const avant = etat.profil.gratuits.connectes.epic;
  let r: VerificationEpic | null;
  gratuits.verificationEpic = profil;
  try {
    r = await api.gratuitsVerifierEpic(o.programme === true);
  } catch (e) {
    // « Reporté » (une fenêtre d'Epic ouverte, une partie, Taodbox) : rien n'est compté, on réessaiera.
    if (motifReport(e) !== null) return;
    r = null;
  } finally {
    if (gratuits.verificationEpic === profil) gratuits.verificationEpic = null;
  }
  const vu = r?.connecte ?? null;
  if (vu === null) {
    // Un vrai « pas sûr » (page muette, réseau) : en programmé, pas de nouvel essai avant 6 h (jamais une boucle).
    if (o.programme && toujoursLeMeme(profil, etat.profilOuvert?.id)) verificationsEpic.set(profil, Date.now());
    return;
  }
  // La personne se connecte (fenêtre ouverte) pendant l'attente : son résultat, plus récent, compte.
  if (arreterEcouteEpic !== null) return;
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  epicVerifie.add(profil);
  gratuits.epicRetenue = { profil, retenue: vu ? (r?.retenue ?? null) : null };
  if (vu) {
    gratuits.epicExpiree = null;
    gratuits.epicConfirmable = null;
  } else {
    const confirmable = r?.confirmable === true;
    gratuits.epicConfirmable = { profil, valeur: confirmable };
    // 0.282.0 : vu déconnecté, la réussite d'avant ne se dit plus.
    if (gratuits.reussiteConfirmationEpic?.profil === profil) gratuits.reussiteConfirmationEpic = null;
    // « Expirée » seulement pour un compte qui l'a été : connu connecté, déjà vu déconnecté, ou dont Epic se souvient.
    if (avant || confirmable || gratuits.epicExpiree === profil || etat.profil.gratuits.suspendus?.epic) gratuits.epicExpiree = profil;
  }
  await noterConnexion('epic', vu ? 'connecte' : 'connexion', profil);
  // 0.284.0 : « pas connecté, à confirmer » : la confirmation automatique n'attend pas le tic suivant (30 min). Une
  // vérification PROGRAMMÉE vient de la chaîne (son étape « confirmation » suit aussitôt) : rien à planifier.
  if (!vu && r?.confirmable === true) relancerApresVerification(profil, o.programme === true);
  // Seb 20/11 : une session Epic perdue se DIT (sinon les jeux offerts ne s'obtiennent plus, sans que la personne sache
  // pourquoi). Lot LU2b-1 : le toast (court) renvoie à la phrase de la page, qui reste jusqu'à la prochaine connexion.
  // 0.281.0 : UN seul message par expiration (celui du passage suspendu ne s'y ajoute plus).
  if (sessionEpicPerdue(avant, vu) && toujoursLeMeme(profil, etat.profilOuvert?.id)) direExpirationEpic(profil, MESSAGE_SESSION_EPIC_PERDUE);
}

/** 0.281.0 : les profils dont l'expiration d'Epic a déjà été dite (un seul message par expiration, quel que soit le
 * chemin : vérification ou passage suspendu) ; oublié à la prochaine connexion vue. */
const expirationsDites = new Set<string>();

/** Dit l'expiration d'Epic UNE fois (au bureau seulement, jamais par-dessus une partie). « À confirmer » : le message du
 * bouton « Confirmer mon compte Epic ». */
function direExpirationEpic(profil: string, texte: string) {
  if (expirationsDites.has(profil)) return;
  // 0.282.0 (B1) : case « tout seul » cochée et Epic qui demande seulement de confirmer le compte : Frogtend va le faire
  // tout seul ; rien n'est dit tant que la confirmation automatique n'a pas été tentée (son échec le dira, une fois).
  if (etat.profil.gratuits.auto && epicConfirmableDuProfil() === true && !confirmationsTentees.has(profil)) return;
  expirationsDites.add(profil);
  toastAuBureau(profil, epicConfirmableDuProfil() === true ? MESSAGE_EPIC_A_CONFIRMER : texte, 'alerte');
}

/** 0.281.0 : « Se souvenir de moi » est-il là, pour un compte Epic vu déconnecté du profil ouvert ? Le cœur ne lit que
 * les NOMS des cookies du navigateur du profil (Epic n'est pas contacté). Une fois suffit (jusqu'à la connexion).
 * I4 : la lecture ouvre une page cachée : elle passe par la même attente que la vérification (une obtention l'attend).
 * `programme` : la garde « occupé » du cœur s'applique (chaîne, et ouverture de 🛒 Boutiques). */
export async function lireConfirmableEpic(programme: boolean) {
  const profil = etat.profilOuvert?.id;
  if (!isTauri() || etat.pc.firehouse.simule || !profil) return;
  if (etat.profil.gratuits.connectes.epic || !epicVuDeconnecte() || epicConfirmableDuProfil() !== null) return;
  if (gratuits.enCours !== null || gratuits.toutEpic || gratuits.reconnexionEpic !== null || arreterEcouteEpic !== null || verificationEpicEnCours) return;
  await seuleLectureEpic(lireConfirmableMaintenant(profil, programme));
}

async function lireConfirmableMaintenant(profil: string, programme: boolean) {
  let v: boolean | null;
  gratuits.verificationEpic = profil;
  try {
    v = await api.gratuitsEpicConfirmable(profil, programme);
  } catch {
    return;
  } finally {
    if (gratuits.verificationEpic === profil) gratuits.verificationEpic = null;
  }
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id) || etat.profil.gratuits.connectes.epic) return;
  gratuits.epicConfirmable = { profil, valeur: v };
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

/** 0.281.0 (I1) : une obtention Epic en route (un clic ou « Tout obtenir ») : la fenêtre de connexion fermerait sa page
 * (et elle, la fenêtre de connexion) : refusé, avec le message de l'obtention. Rend vrai si refusé. */
function refuserSiObtentionEpic(): boolean {
  if (gratuits.enCours === null && !gratuits.toutEpic) return false;
  toast(MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte');
  return true;
}

export async function connexionEpic() {
  // Lot LU2b-1 : pendant « Me reconnecter », la page de connexion s'ouvrira d'elle-même à la fin.
  if (gratuits.reconnexionEpic !== null) {
    toast(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
    return;
  }
  if (refuserSiObtentionEpic()) return;
  // 0.282.0 : « Changer de compte » : la réussite de la confirmation automatique ne se dit plus.
  gratuits.reussiteConfirmationEpic = null;
  await ouvrirConnexionEpic();
}

/** 0.281.0 : « 🔑 Confirmer mon compte Epic » — la fenêtre VISIBLE de connexion d'Epic (Epic y montre « Confirmez
 * votre compte »), où la personne clique elle-même « Continuer » : aucun script de clic, et jamais « Me reconnecter »
 * (qui EFFACE la connexion). La réussite passe par le chemin de la connexion (« connecté », fermeture, revérification). */
export async function confirmerCompteEpic() {
  if (gratuits.reconnexionEpic !== null) {
    toast(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
    return;
  }
  if (refuserSiObtentionEpic()) return;
  await ouvrirConnexionEpic(MESSAGE_CONFIRMATION_EPIC);
}

async function ouvrirConnexionEpic(message: string = MESSAGE_CONNEXION_EPIC) {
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
        // m9 : `noterConnexion` oublie lui-même l'expiration, APRÈS avoir reconnu une reconnexion (la relance en dépend).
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
    toastConnexionEpic = { id: toast(message, undefined, { jusquaFermeture: true }), profil };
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
/** Ce qu'un bilan PS Plus dit du compte : « faite » ne vaut connexion que si au moins une fiche a montré son bouton
 * (ajouté ou déjà là) ; sinon « inconnu » (l'état connu est gardé). */
export function etatConnexionPsPlus(r: RecoltePsPlus): string {
  if (r.etat === 'faite' && r.ajoutes + r.deja === 0) return 'inconnu';
  return r.etat;
}

export function messagePsPlus(r: RecoltePsPlus): { texte: string; ton: 'ok' | 'alerte' | 'erreur' } {
  switch (r.etat) {
    case 'faite':
      if (r.ajoutes) return { texte: `🎮 PS Plus : ${nJeux(r.ajoutes)} ${r.ajoutes > 1 ? 'ajoutés' : 'ajouté'} à ta bibliothèque PlayStation (${r.deja} déjà dedans).`, ton: 'ok' };
      if (r.deja) return { texte: `✅ PS Plus : rien de nouveau, ${r.deja > 1 ? `les ${r.deja} jeux du mois sont déjà` : 'le jeu du mois est déjà'} dans ta bibliothèque.`, ton: 'ok' };
      return { texte: `⚠ PS Plus : ${nJeux(r.vus)} ${r.vus > 1 ? 'vus' : 'vu'}, aucun bouton « Ajouter à la bibliothèque » trouvé. Es-tu connecté ? Clique « Se connecter à PlayStation », puis réessaie.`, ton: 'alerte' };
    case 'connexion':
      return { texte: auCanape() ? messageConnexionAuBureau('PlayStation') : '🔑 Connecte-toi au PlayStation Store dans la fenêtre ouverte, puis réessaie.', ton: 'alerte' };
    case 'aucun':
      return { texte: 'ℹ PS Plus : aucun jeu du mois dans la liste pour l’instant. Réessaie plus tard.', ton: 'alerte' };
    default:
      return { texte: `⚠ PS Plus n’a pas pu être fait tout seul (${r.motif}) : finis dans la fenêtre ouverte.`, ton: 'alerte' };
  }
}

/** Ajouter les jeux PS Plus du mois à la bibliothèque PlayStation (rien n'entre dans la ludothèque). `discret` : le
 * passage automatique (lot LU2b-4a, comme `recuperer`). Rend l'issue du passage. */
export async function recolterPsPlus(discret: boolean, concept: string | null = null): Promise<IssuePassage> {
  if (gratuits.psplusEnCours) return 'reporte';
  const profil = etat.profilOuvert?.id;
  if (!profil) return 'reporte';
  const dire = parleur(discret, profil);
  gratuits.psplusEnCours = true;
  gratuits.psplusConcept = concept;
  try {
    // 0.286.0 : `concept` : le bouton « Ajouter » d'UN jeu (le cœur revérifie qu'il est dans la liste de Firehouse).
    const r = concept === null ? await api.gratuitsPsPlus(profil, discret) : await api.gratuitsPsPlus(profil, discret, concept);
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    // Un seul jeu, ajouté ou déjà là : sa carte dit « Dans ta bibliothèque ».
    if (concept !== null && r.etat === 'faite' && r.ajoutes + r.deja >= 1) {
      // 0.286.2 : gardé dans le profil (oublié à la fermeture avant : Amnesia redevenait « Ajouter »).
      const avant = (etat.profil.gratuits.psplusBiblio ?? []).filter((c) => c !== concept);
      await reglerProfil('gratuits.psplusBiblio', [...avant, concept].slice(-PSPLUS_BIBLIO_MAX));
    }
    // 0.286.1 (essai de Seb, 29/12) : une fiche vue SANS aucun bouton d'ajout ni « déjà » ne prouve PAS la connexion
    // (la page d'un compte déconnecté n'a pas ce bouton) : l'état connu est gardé.
    await noterConnexion('psplus', etatConnexionPsPlus(r), profil);
    const issue = issuePsPlus(r);
    if (discret && issue === 'connexion') return issue;
    const m = messagePsPlus(r);
    if (!discret || m.ton !== 'ok' || m.texte.includes('ajouté')) dire(m.texte, m.ton);
    return issue;
  } catch (e) {
    if (discret && motifReport(e) !== null) return 'reporte';
    // Le profil a changé pendant l'attente : rien n'est dit (le refus concernait l'autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    { const m = texteEchecClic(e); dire(m.texte, m.ton); }
    return 'echec';
  } finally {
    gratuits.psplusEnCours = false;
    gratuits.psplusConcept = null;
  }
}

/** Le message quand « Tout obtenir » d'Epic tourne déjà. */
export const MESSAGE_TOUT_EPIC_EN_COURS = '⏳ Frogtend obtient déjà les jeux offerts d’Epic : attends la fin, puis réessaie.';

/** Obtenir un jeu offert. Rend vrai si c'est fait (ou déjà fait). */
export async function obtenir(j: JeuOffert, discret: boolean): Promise<boolean> {
  if (gratuits.toutEpic) {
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
    // 0.281.0 (constat du 26/12) : une vérification cachée en route : l'obtention attend sa fin (jamais les deux pages
    // d'Epic à la fois, la vérification disait alors « pas sûr »).
    await attendreVerificationEpic();
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    const r = await api.gratuitsObtenirEpic(j.slug, profil, discret);
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    const avant = etat.profil.gratuits.connectes.epic;
    await noterConnexion('epic', r.etat, profil);
    const issue = issueObtention(r.etat);
    if (issue === 'fait') j.obtenu = true;
    // 0.281.0 : « Connexion » fait passer Epic à « expiré » (la page le dit, comme après une vérification).
    // m-b : la même règle que la vérification : « expirée » seulement pour un compte qui l'a été (connu connecté, déjà
    // vu déconnecté, ou passage suspendu) ; un compte JAMAIS connecté reste « inconnu » (« Se connecter à Epic »).
    // (Epic se souvient du compte : posé après la lecture de « Se souvenir de moi », `apresConnexionDemandee`.)
    if (issue === 'connexion' && toujoursLeMeme(profil, etat.profilOuvert?.id)) {
      if (avant || gratuits.epicExpiree === profil || etat.profil.gratuits.suspendus?.epic) gratuits.epicExpiree = profil;
      if (gratuits.epicRetenue?.profil === profil) gratuits.epicRetenue = null;
    }
    if (discret && issue === 'connexion') return issue;
    // 0.281.0 : un clic qui tombe sur « Connexion » ouvre directement la fenêtre de connexion VISIBLE (Epic y montre
    // la confirmation du compte, ou son formulaire) : la personne y clique elle-même. Le cœur a fermé la page du jeu.
    if (issue === 'connexion') {
      await apresConnexionDemandee(profil);
      return issue;
    }
    const m = messageObtention(j.titre, r);
    if (!discret || m.ton !== 'ok') dire(m.texte, m.ton);
    return issue;
  } catch (e) {
    if (discret && motifReport(e) !== null) return 'reporte';
    // Le profil a changé pendant l'attente : rien n'est dit (le refus concernait l'autre profil).
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return 'reporte';
    { const m = texteEchecClic(e); dire(m.texte, m.ton); }
    return 'echec';
  } finally {
    gratuits.enCours = null;
  }
}

/** 0.281.0 : un clic tombé sur « Connexion ». I2 : « Se souvenir de moi » est relu tout de suite (le compte était vu
 * connecté : rien n'était lu), pour ouvrir la bonne fenêtre avec le bon message. L4 : la fenêtre ne s'ouvre qu'au bureau
 * libre (jamais devant un jeu qui démarre) ; sinon le message attend le retour au bureau. */
async function apresConnexionDemandee(profil: string, delaiReessai = 500) {
  let v: boolean | null = null;
  try {
    v = await api.gratuitsEpicConfirmable(profil, false);
  } catch (e) {
    // La page du jeu tout juste fermée peut encore compter comme ouverte : une seule nouvelle lecture.
    if (motifReport(e) === 'fenetre_ouverte') {
      await attendre(delaiReessai);
      v = await api.gratuitsEpicConfirmable(profil, false).catch(() => null);
    }
  }
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id) || etat.profil.gratuits.connectes.epic) return;
  gratuits.epicConfirmable = { profil, valeur: v };
  const confirmer = v === true;
  // Epic se souvient du compte : il l'a donc déjà été (« à confirmer »).
  if (confirmer) gratuits.epicExpiree = profil;
  const code = await api.passageOccupe().catch(() => 'illisible');
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  if (connexionRefuseeAuClic(auCanape(), code)) {
    // 0.287.0 : le clic vient du canapé : la personne le voit tout de suite (aucune fenêtre ne s'ouvre dans Taodbox).
    if (auCanape()) toast(messageConnexionAuBureau('Epic'), 'alerte');
    toastAuBureau(profil, confirmer ? MESSAGE_EPIC_A_CONFIRMER : MESSAGE_SESSION_EPIC_PERDUE, 'alerte');
    return;
  }
  void ouvrirConnexionEpic(confirmer ? MESSAGE_CONFIRMATION_EPIC : MESSAGE_CONNEXION_EPIC);
}

/** m-a (pur, testé) : après un CLIC tombé sur « Connexion », la fenêtre de connexion n'est refusée que pendant une
 * partie, un lancement ou Taodbox (l'écran est pris). Un serveur, un émulateur ouvert seul, un plein écran (la personne
 * clique : elle est au bureau) ou une garde illisible ne la refusent pas. */
export const OCCUPATIONS_SANS_CONNEXION = ['partie', 'lancement', 'taodbox'] as const;
export function connexionRefuseeAuClic(canape: boolean, code: string | null): boolean {
  return canape || (OCCUPATIONS_SANS_CONNEXION as readonly string[]).includes(code ?? '');
}

/** Un clic sur « Tout obtenir » quand la liste d'Epic n'a pas pu être lue. */
export const MESSAGE_LISTE_EPIC_ILLISIBLE = '⚠ La liste des jeux offerts n’a pas pu être reçue de Firehouse : réessaie plus tard.';

/** « 1 jeu offert obtenu », « 2 jeux offerts obtenus » (pur, testé). */
export function bilanEpic(n: number): string {
  return `🎁 ${n} ${n > 1 ? 'jeux offerts obtenus' : 'jeu offert obtenu'} sur Epic.`;
}

/** Obtenir tous les jeux offerts pas encore obtenus ; s'arrête dès qu'il faut l'intervention de la personne. Le profil
 * (et, en automatique, la garde) est revérifié avant CHAQUE jeu : jamais un jeu pris sur le compte d'un autre profil.
 * Rend l'issue du passage (`fait` : tout est à toi, ou rien à prendre). */
export async function obtenirTout(discret: boolean): Promise<IssuePassage> {
  if (gratuits.toutEpic) {
    if (!discret) toast(MESSAGE_TOUT_EPIC_EN_COURS, 'alerte');
    return 'reporte';
  }
  const profil = etat.profilOuvert?.id;
  if (!profil) return 'reporte';
  // Un « Obtenir » cliqué tourne : le passage automatique attend (jamais sa page coupée).
  if (discret && gratuits.enCours !== null) return 'reporte';
  gratuits.toutEpic = true;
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
    gratuits.toutEpic = false;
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

/** 0.287.0 : au canapé, une boutique qui demande quelque chose (connexion, vérification) : sa page n'est jamais montrée
 * (refus « taodbox » du cœur, `passages::sort_de_la_page`). */
export const MESSAGE_FINIR_AU_BUREAU = '🖥 La boutique n’a pas pu finir toute seule au canapé : regarde depuis le bureau, page 🛒 Boutiques.';

/** 0.287.0 : au canapé, le compte demande une connexion (aucune fenêtre ne s'ouvre dans Taodbox). */
export function messageConnexionAuBureau(nom: string): string {
  return `🔑 Connecte-toi à ${nom} depuis le bureau (page 🛒 Boutiques), puis réessaie.`;
}

/** Le message d'un clic qui a échoué (pur, testé) : le refus « taodbox » se dit en clair, le reste tel quel. */
export function texteEchecClic(e: unknown): { texte: string; ton: 'alerte' | 'erreur' } {
  return motifReport(e) === 'taodbox' ? { texte: MESSAGE_FINIR_AU_BUREAU, ton: 'alerte' } : { texte: `Impossible : ${motifDuRefus(e)}`, ton: 'erreur' };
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

/** La phrase qui RESTE dans le bloc de la boutique tant que son passage automatique est suspendu. 0.281.0 : celle d'Epic
 * n'est plus affichée (l'état d'Epic a sa phrase unique, `etatEpic`) ; seule compte sa présence (« reprendront tout
 * seuls juste après », via `phraseSuspendu('epic')`). */
export const PHRASES_SUSPENDU: Record<BoutiquePassage, string> = {
  epic: '⚠ Frogtend n’obtient plus les jeux offerts tout seul : ta connexion à Epic a expiré. Clique « Se connecter à Epic » : ça reprendra ensuite.',
  psplus: '⚠ Frogtend n’ajoute plus les jeux du mois tout seul : ta connexion au PlayStation Store a expiré. Clique « Se connecter à PlayStation », puis « Ajouter les jeux du mois » : ça reprendra ensuite.',
  gog: '⚠ Frogtend ne récupère plus le jeu offert tout seul : ta connexion à GOG a expiré. Clique « Se connecter à GOG » : ça reprendra ensuite.',
};

/** La case « tout seul » de chaque boutique (réglage du profil). */
const CASES_TOUT_SEUL: Record<BoutiquePassage, 'auto' | 'psplus' | 'gog'> = { epic: 'auto', psplus: 'psplus', gog: 'gog' };

/** La phrase de suspension pour le profil ouvert, ou null : seulement si la case « tout seul » est cochée. */
export function phraseSuspendu(b: BoutiquePassage): string | null {
  // 0.286.0 (Seb 29/12) : l'ajout automatique PS Plus est repoussé après la bêta : jamais de phrase de suspension.
  if (b === 'psplus') return null;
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
  // 0.286.0 (Seb 29/12) : l'ajout automatique PS Plus est repoussé après la bêta. Le réglage `gratuits.psplus` est
  // IGNORÉ (jamais effacé) ; seul le bouton « Ajouter les jeux du mois » reste.
  { cle: 'psplus', actif: () => false, fait: (g) => g.psplusDernier, reglage: 'gratuits.psplusDernier', periode: SEMAINE_S, lancer: () => recolterPsPlus(true) },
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
/** Le début d'un message gardé, montré au retour. 0.281.0 : juste aussi après Taodbox sans partie (l'interface ne sait
 * pas toujours si la personne jouait). */
export const PREFIXE_GARDE = 'Gardé pour ton retour au bureau : ';

/** Un message d'un passage automatique : jamais par-dessus une partie ni dans Taodbox (il attend le retour au bureau),
 * et jamais à un autre profil que `profil`, celui qui a lancé le passage (ni montré, ni gardé). */
export function toastAuBureau(profil: string | null | undefined, texte: string, ton?: TypeToast, options: { jusquaFermeture?: boolean } = {}) {
  if (!profil || !toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  if (bureauLibre()) {
    // 0.282.0 : `jusquaFermeture` seulement quand il est demandé (les autres messages gardent leur forme).
    if (options.jusquaFermeture) toast(texte, ton, { jusquaFermeture: true });
    else toast(texte, ton);
    return;
  }
  if (toastsEnAttente.length < PLAFOND_TOASTS_EN_ATTENTE) toastsEnAttente.push({ profil, texte, ton });
}

/** Montre les messages en attente (seulement ceux du profil ouvert ; ceux d'un autre sont oubliés), précédés de
 * `PREFIXE_GARDE` ; une alerte reste jusqu'à ce qu'on la ferme. */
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

/** 0.281.0 (Seb 26/12) : après une RECONNEXION à Epic (déconnecté → connecté), les jeux offerts en attente partent au
 * prochain tour court (2 min, comme le retour au bureau), seulement si la case « tout seul » d'Epic est cochée et pour
 * la minuterie de CE profil. Un seul tour planifié (il remplace le précédent) : jamais une boucle. Rend vrai si planifié. */
export function relancerApresReconnexion(profil: string): boolean {
  const m = minuterie;
  if (!m || m.profil !== profil || !toujoursLeMeme(profil, etat.profilOuvert?.id) || !etat.profil.gratuits.auto) return false;
  planifierTour(m, DELAI_REPRISE_MS);
  return true;
}

/** 0.284.0 (constat du 27/12) : au démarrage, l'étape « confirmation » passait AVANT que la vérification cachée ait vu
 * Epic déconnecté, et le clic n'était retenté qu'au tic suivant (30 min). Une vérification qui conclut « pas connecté, à
 * confirmer » planifie donc UN tour court (2 min), seulement case « tout seul » d'Epic cochée, pour la minuterie de CE
 * profil, et si la confirmation n'a pas déjà été tentée pendant cette ouverture. Un seul tour planifié (il remplace le
 * précédent) : jamais une boucle (la vérification ne se refait pas d'elle-même). Rend vrai si planifié.
 * Relecture M4 : une vérification qui vient de la chaîne (`depuisLaChaine`) ne planifie rien (l'étape suit dans la même
 * chaîne) ; une autre (🛒 Boutiques) qui finit PENDANT une chaîne ne coupe pas celle-ci : le tour part 2 min après sa fin
 * (`apresChaine`, le même mécanisme que pour un tour qui l'a trouvée en route). */
export function relancerApresVerification(profil: string, depuisLaChaine = false): boolean {
  if (depuisLaChaine || confirmationsTentees.has(profil)) return false;
  const m = minuterie;
  if (chaine && m && m.profil === profil && toujoursLeMeme(profil, etat.profilOuvert?.id) && etat.profil.gratuits.auto) {
    m.apresChaine = true;
    return true;
  }
  if (chaine) return false;
  return relancerApresReconnexion(profil);
}

/** 0.282.0 : les profils dont la confirmation automatique a été tentée pendant cette ouverture, et la date (ms) avant
 * laquelle elle n'est pas redemandée : `non_tente` et `interrompu` → 6 h ; toute autre issue (et un refus) → plus du
 * tout ; `reporte` (arrêt AVANT le clic : rien n'est pris) → rien de noté, le tour suivant la redemande. Le cœur garde,
 * lui, la règle « une fois par déconnexion » sur le disque. Oublié à la prochaine connexion vue. */
const confirmationsTentees = new Map<string, number>();

/** 0.282.0 (Seb 27/12) : l'étape « confirmation Epic » de la chaîne — la CONFIRMATION AUTOMATIQUE du compte (le cœur
 * décide et clique, une fois par déconnexion) : seulement case « tout seul » cochée, compte vu déconnecté, « Se souvenir
 * de moi » présent, bureau libre, rien d'autre d'Epic en route. Réussie : aucun message, une ligne discrète ; ratée : UN
 * message au bureau (jusqu'à ce qu'on le ferme) et la phrase de sa cause. Rend faux si le bureau n'est plus libre (la
 * chaîne s'arrête). */
async function etapeConfirmationEpic(m: Minuterie, libre: () => Promise<boolean>): Promise<boolean> {
  const g = etat.profil.gratuits;
  const prochaine = confirmationsTentees.get(m.profil);
  if (!g.auto || g.connectes.epic || !epicVuDeconnecte() || (prochaine !== undefined && Date.now() < prochaine)) return true;
  // L3 : jamais pendant une vérification cachée (ou une lecture de « Se souvenir de moi ») en route.
  if (gratuits.enCours !== null || gratuits.toutEpic || gratuits.reconnexionEpic !== null || arreterEcouteEpic !== null || verificationEpicEnCours) return true;
  if (epicConfirmableDuProfil() === null) {
    if (!(await libre())) return false;
    await lireConfirmableEpic(true);
  }
  if (epicConfirmableDuProfil() !== true || etat.profil.gratuits.connectes.epic) return true;
  if (!(await libre())) return false;
  let issue: IssueConfirmationEpic;
  gratuits.confirmationEpic = m.profil;
  try {
    issue = lireIssueConfirmationEpic(await api.gratuitsConfirmerEpic(m.profil));
  } catch (e) {
    // « Reporté » (une fenêtre d'Epic, une partie) : on réessaiera au tour suivant ; tout autre refus : pas cette fois.
    issue = motifReport(e) !== null ? 'reporte' : 'non_tente';
    if (issue === 'non_tente') confirmationsTentees.set(m.profil, Infinity);
  } finally {
    if (gratuits.confirmationEpic === m.profil) gratuits.confirmationEpic = null;
  }
  await apresConfirmationEpic(m.profil, issue);
  return true;
}

/** 0.282.0 : la réussite (aucun message) : la ligne discrète, la cause oubliée, et le chemin de toute connexion vue
 * (l'expiration oubliée, la suspension levée, les jeux offerts relancés). */
async function reussiteConfirmation(profil: string) {
  gratuits.reussiteConfirmationEpic = { profil, quand: Date.now() };
  if (gratuits.causeConfirmationEpic?.profil === profil) gratuits.causeConfirmationEpic = null;
  await noterConnexion('epic', 'connecte', profil);
}

/** 0.282.0 : ce que l'interface fait de l'issue de la confirmation automatique (testée). Jamais pour un autre profil. */
async function apresConfirmationEpic(profil: string, issue: IssueConfirmationEpic) {
  if (issue === 'reporte') return;
  const bientot = issue === 'non_tente' || issue === 'interrompu';
  if (!confirmationsTentees.has(profil)) confirmationsTentees.set(profil, bientot ? Date.now() + REESSAI_S * 1000 : Infinity);
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  if (issue === 'confirme' || issue === 'fait_apres_connexion') {
    await reussiteConfirmation(profil);
    return;
  }
  if (issue === 'a_verifier' || issue === 'pas_reconnecte' || issue === 'pas_reconnecte_sign_in') {
    // Relecture : « pas reconnecté » aussi est revérifié d'abord (la boutique a pu se tromper) ; sinon sa cause à part.
    // Relecture L1 : les cookies de connexion sont apparus mais la boutique s'est tue : la vérification tranche
    // (« connecté » : c'est la réussite). Sinon (contre-relecture), il y a eu un vrai clic et l'épisode est pris : UN
    // message d'échec, celui de la cause « delai ».
    await verifierEpic({ forcer: true, programme: true });
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
    if (etat.profil.gratuits.connectes.epic) {
      await reussiteConfirmation(profil);
      return;
    }
  }
  if (issue === 'deja_connecte') {
    // Relecture u3 : le compte est déjà connecté : la vérification le constate (aucun message « à confirmer »).
    await verifierEpic({ forcer: true, programme: true });
    return;
  }
  if (issue === 'sans_souvenir') {
    // Relecture u3 : « Se souvenir de moi » absent : Epic demandera le mot de passe ; jamais « sans mot de passe ».
    gratuits.epicConfirmable = { profil, valeur: false };
    direExpirationEpic(profil, MESSAGE_SESSION_EPIC_PERDUE);
    return;
  }
  if (issue === 'non_tente' || issue === 'interrompu') {
    // B1 : l'expiration tue jusqu'ici se dit maintenant (rien ne sera tenté tout de suite), une seule fois.
    direExpirationEpic(profil, MESSAGE_SESSION_EPIC_PERDUE);
    return;
  }
  const cause: CauseConfirmationEpic = issue === 'a_verifier' ? 'delai' : issue;
  gratuits.causeConfirmationEpic = { profil, cause };
  if (expirationsDites.has(profil)) return;
  expirationsDites.add(profil);
  toastAuBureau(profil, MESSAGES_ECHEC_CONFIRMATION_EPIC[cause], 'alerte', { jusquaFermeture: true });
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
  // 0.282.0 : Epic vu déconnecté, « Se souvenir de moi » présent : la confirmation AUTOMATIQUE du compte.
  if (!vivante() || !(await etapeConfirmationEpic(m, libre))) return;
  for (const p of PASSAGES) {
    const g = etat.profil.gratuits;
    if (!p.actif(g) || g.suspendus?.[p.cle]) continue;
    if (!passageDu(Math.floor(Date.now() / 1000), p.fait(g), g.essais?.[p.cle], p.periode)) continue;
    if (!(await libre())) return;
    // 0.281.0 (un seul message par expiration) : Epic vient d'être vu déconnecté (vérification de ce tour, ou passage
    // « Connexion ») : son passage n'ouvre pas une page de plus pour le redire, il est suspendu tout de suite.
    const issue = p.cle === 'epic' && !g.connectes.epic && gratuits.epicExpiree === m.profil ? 'connexion' : await p.lancer();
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
      if (p.cle === 'epic') direExpirationEpic(m.profil, MESSAGES_SUSPENDU.epic);
      else toastAuBureau(m.profil, MESSAGES_SUSPENDU[p.cle], 'alerte');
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

/** Les vérifications Epic oubliées, et l'écoute d'une fenêtre de connexion (tests). */
export function oublierVerificationsEpic() {
  verificationsEpic.clear();
  epicVerifie.clear();
  expirationsDites.clear();
  confirmationsTentees.clear();
  arreterEcoutesEpic();
  toastConnexionEpic = null;
}
