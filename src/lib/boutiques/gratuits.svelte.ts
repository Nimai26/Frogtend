// Les jeux offerts (lot 9). Décision de Seb (02/10) : Frogtend essaie de les obtenir TOUT SEUL ; si ça bloque
// (connexion, captcha, page changée), la page de la boutique s'affiche et on finit soi-même. Epic pour commencer.
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type JeuOffert, type Recolte, type RecoltePsPlus } from '$lib/api';
import { toast } from '$lib/dialogues/fenetres.svelte';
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
});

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
export async function verifierEpic() {
  const profil = etat.profilOuvert?.id;
  if (!isTauri() || etat.pc.firehouse.simule || !profil || epicVerifie.has(profil)) return;
  const avant = etat.profil.gratuits.connectes.epic;
  const vu = await api.gratuitsVerifierEpic().catch(() => null);
  if (vu === null) return; // pas sûr, ou pas le moment : on réessaiera à la prochaine ouverture de la page
  // La personne se connecte (fenêtre ouverte) ou un jeu s'obtient pendant l'attente : leur résultat, plus récent, compte.
  if (arreterEcouteEpic !== null || gratuits.enCours !== null) return;
  epicVerifie.add(profil);
  await noterConnexion('epic', vu ? 'connecte' : 'connexion', profil);
  // Seb 20/11 : une session Epic perdue se DIT (sinon les jeux offerts ne s'obtiennent plus, sans que la personne sache
  // pourquoi). Epic se souvient du compte : un clic suffit en général.
  if (sessionEpicPerdue(avant, vu) && toujoursLeMeme(profil, etat.profilOuvert?.id))
    toast('🔑 Ta connexion à Epic a expiré : dans 🛒 Boutiques, clique « Se connecter à Epic » (en général, un clic sur ton compte suffit).', 'alerte');
}

/** Vrai quand la vérification trouve déconnecté un compte Epic qui était connecté (pur, testé). */
export function sessionEpicPerdue(avant: boolean, vu: boolean | null): boolean {
  return avant && vu === false;
}

/** L'écoute de la fenêtre de connexion à Epic (une seule à la fois). */
let arreterEcouteEpic: (() => void) | null = null;

export async function connexionEpic() {
  try {
    // La fenêtre dit quand la boutique montre le compte connecté (événement du cœur, pour CE profil seulement).
    arreterEcouteEpic?.();
    arreterEcouteEpic = null;
    const profil = etat.profilOuvert?.id;
    if (isTauri() && profil)
      arreterEcouteEpic = await listen<{ boutique: string; profil: string }>('gratuits-connecte', (e) => {
        if (e.payload.boutique !== 'epic' || e.payload.profil !== profil || etat.profilOuvert?.id !== profil) return;
        arreterEcouteEpic?.();
        arreterEcouteEpic = null;
        void noterConnexion('epic', 'connecte', profil);
        toast('✅ Connecté à Epic : tu peux fermer la fenêtre.');
      });
    await api.gratuitsConnexionEpic();
    toast('🔑 Connecte-toi à Epic dans la fenêtre qui s’ouvre, puis ferme-la. Frogtend ne voit jamais ton mot de passe.');
  } catch (e) {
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
  // réglage `gratuits.prime` est gardé tel quel (jamais effacé) : il reviendra avec la récupération, au lot LU2.
}
