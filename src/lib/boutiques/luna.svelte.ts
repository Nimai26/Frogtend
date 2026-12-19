// Les offres d'Amazon Prime, sur Luna (lot LU1 : LECTURE SEULE). Depuis 2026, Prime Gaming a déménagé sous Luna ;
// Frogtend lit la liste « Récupérez des jeux » dans une fenêtre CACHÉE (navigateur du profil), garde la dernière liste
// PAR PROFIL et l'affiche tout de suite, puis la relit. Décisions de Seb (19/12) : une PAGE à part (bureau
// `/boutiques/luna`, canapé `/taodbox/luna`) ; la connexion à Amazon au BUREAU seulement. La récupération (un clic,
// « Tout prendre », le passage programmé) viendra au lot LU2 : ses boutons sont déjà là, désactivés.
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type LectureLuna, type ListeLuna, type OffreLuna } from '$lib/api';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { noterConnexion } from '$lib/boutiques/gratuits.svelte';
import { toujoursLeMeme } from './jeu-boutique';

/** Ce que la ligne d'état dit. `inconnu` : rien de lu pendant cette ouverture de Frogtend ; `erreur` : le cœur a refusé. */
export type EtatLuna = 'inconnu' | 'lecture' | LectureLuna['etat'] | 'erreur';

export const luna = $state<{
  /** Le profil à qui appartiennent `liste` et `etat` (jamais montrés à un autre profil). */
  profil: string | null;
  liste: ListeLuna | null;
  etat: EtatLuna;
  /** Le motif d'un refus du cœur (`erreur`). */
  motif: string | null;
  /** Pendant une lecture : le nombre de cartes vues jusqu'ici (progrès de la page), `null` avant le premier. */
  cartes: number | null;
}>({ profil: null, liste: null, etat: 'inconnu', motif: null, cartes: null });

/** L'âge (en secondes) au-delà duquel la liste gardée est relue toute seule à l'ouverture de la page (6 h). En deçà,
 * la liste gardée est montrée telle quelle ; « 🔄 Relire » force toujours une lecture. */
export const AGE_RELECTURE_LUNA_S = 6 * 3600;

/** La page doit-elle relire les offres toute seule à son ouverture (pur, testé) ? Oui sans liste gardée, ou si elle a
 * plus de `AGE_RELECTURE_LUNA_S`. */
export function relectureNecessaire(l: ListeLuna | null, maintenantS = Date.now() / 1000): boolean {
  return !l || maintenantS - l.lu_le > AGE_RELECTURE_LUNA_S;
}

/** Le texte « bientôt » des boutons de LU2. */
export const MESSAGE_BIENTOT = '⏳ Bientôt : Frogtend saura récupérer les offres tout seul dans une prochaine version. Pour l’instant, il les affiche.';

/** Les trois sections de la page (pur, testé) : à récupérer (date limite la plus proche d'abord, puis sans date), à
 * jouer en nuage, déjà récupérés. Une offre d'état inconnu va avec « à récupérer » (Frogtend ne sait pas qu'elle est
 * prise). */
export function sectionsLuna(l: ListeLuna | null): { aRecuperer: OffreLuna[]; nuage: OffreLuna[]; recuperes: OffreLuna[] } {
  const offres = l?.offres ?? [];
  const parDate = (a: OffreLuna, b: OffreLuna) =>
    (a.date_limite ?? '9999').localeCompare(b.date_limite ?? '9999') || (a.etat === 'a_recuperer' ? 0 : 1) - (b.etat === 'a_recuperer' ? 0 : 1);
  return {
    aRecuperer: offres.filter((o) => o.etat === 'a_recuperer' || o.etat === 'inconnu').sort(parDate),
    nuage: offres.filter((o) => o.etat === 'jouer'),
    recuperes: offres.filter((o) => o.etat === 'recupere'),
  };
}

/** La pastille de boutique d'une offre (texte, aucun logo copié d'Amazon). Une boutique pas sûre n'a AUCUNE pastille
 * (« », plutôt qu'une pastille fausse : décision du 20/12, la pastille de Luna est dessinée dans l'image). */
export function libelleBoutique(b: OffreLuna['boutique']): string {
  return ({ amazon: 'Amazon', epic: 'Epic', gog: 'GOG', legacy: 'Legacy', luna: '☁ Luna' } as Record<string, string>)[b] ?? '';
}

/** L'état d'une offre, en mots simples. */
export function libelleEtat(e: OffreLuna['etat'], b?: OffreLuna['boutique']): string {
  switch (e) {
    case 'a_recuperer':
      return b === 'epic' ? 'À récupérer (sur ton compte Epic)' : b === 'gog' ? 'À récupérer (sur ton compte GOG)' : 'À récupérer';
    case 'recupere':
      return 'Déjà récupéré';
    case 'jouer':
      return 'À jouer en nuage sur Luna';
    default:
      return 'État non reconnu';
  }
}

/** « 20 janv. » ou « 20 janv. 2028 » (une autre année), d'après AAAA-MM-JJ ; « » si la date est illisible. */
export function dateCourte(iso: string | null | undefined, maintenant = new Date()): string {
  const x = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso ?? '');
  if (!x) return '';
  const d = new Date(Number(x[1]), Number(x[2]) - 1, Number(x[3]));
  const autreAnnee = d.getFullYear() !== maintenant.getFullYear();
  return d.toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', ...(autreAnnee ? { year: 'numeric' } : {}) });
}

/** « le 19 déc. à 14:05 » d'après des secondes depuis 1970. */
export function luLe(secondes: number): string {
  const d = new Date(secondes * 1000);
  return `le ${d.toLocaleDateString('fr-FR', { day: 'numeric', month: 'short' })} à ${d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })}`;
}

/** Le compte de la section « À récupérer », LE MÊME dans le bloc et dans la page (pur, testé) : toutes ses offres,
 * dont celles d'état non reconnu (« à vérifier »). */
export function compteARecuperer(l: ListeLuna | null): { total: number; aVerifier: number } {
  const a = sectionsLuna(l).aRecuperer;
  return { total: a.length, aVerifier: a.filter((o) => o.etat === 'inconnu').length };
}

/** « 3 jeux à récupérer, dont 1 à vérifier » (pur, testé). */
export function texteARecuperer(l: ListeLuna | null): string {
  const { total, aVerifier } = compteARecuperer(l);
  const combien = total === 0 ? 'rien à récupérer' : total === 1 ? '1 jeu à récupérer' : `${total} jeux à récupérer`;
  return aVerifier ? `${combien}, dont ${aVerifier} à vérifier` : combien;
}

/** Le résumé du bloc de la page Boutiques (pur, testé) : « 3 jeux à récupérer · lu le … », ou la lecture en cours. */
export function resumeLuna(l: ListeLuna | null, enLecture = false): string {
  if (enLecture) return l ? `⏳ Lecture des offres en cours… (${texteARecuperer(l)} à la dernière lecture)` : '⏳ Lecture des offres en cours…';
  if (!l) return 'Les offres n’ont pas encore été lues sur ce profil.';
  const combien = l.prime === false ? 'pas abonné à Prime' : texteARecuperer(l);
  return `${combien} · lu ${luLe(l.lu_le)}`;
}

/** La ligne d'état de la page (pur, testé) : le texte, son ton, et si le bouton « 🔑 Se connecter » l'accompagne. */
export function ligneEtatLuna(
  e: EtatLuna,
  l: ListeLuna | null,
  canape: boolean,
  motif?: string | null,
  cartes?: number | null,
): { texte: string; ton: 'neutre' | 'ok' | 'alerte'; connexion: boolean } {
  const gardee = l ? ` La liste lue ${luLe(l.lu_le)} reste affichée.` : '';
  switch (e) {
    case 'lecture': {
      const vues = cartes ? ` ${cartes === 1 ? '1 carte vue' : `${cartes} cartes vues`}.` : '';
      return { texte: `⏳ Frogtend lit les offres sur Luna… (d’habitude moins d’une minute)${vues}`, ton: 'neutre', connexion: false };
    }
    case 'connexion_ouverte':
      return { texte: `🔑 Finis de te connecter dans la fenêtre d’Amazon, puis ferme-la : Frogtend lira les offres ensuite.${gardee}`, ton: 'neutre', connexion: false };
    case 'deconnecte':
      return canape
        ? { texte: `🔑 Connecte-toi à Amazon depuis le bureau (une seule fois).${gardee}`, ton: 'alerte', connexion: false }
        : { texte: `🔑 Tu n’es pas connecté à Amazon : connecte-toi une fois, Frogtend lira ensuite les offres tout seul.${gardee}`, ton: 'alerte', connexion: true };
    case 'page_changee':
      return { texte: `⚠ Luna a changé sa page : Frogtend n’arrive plus à lire les offres pour l’instant.${gardee}`, ton: 'alerte', connexion: false };
    case 'hors_ligne':
      return { texte: `📴 Pas de connexion à Internet.${gardee || ' Aucune liste gardée pour l’instant.'}`, ton: 'alerte', connexion: false };
    case 'pas_prime':
      return { texte: 'Ce compte Amazon n’est pas abonné à Prime : pas d’offre à récupérer.', ton: 'alerte', connexion: false };
    case 'delai':
      return { texte: `⚠ Luna n’a pas répondu à temps : réessaie dans un moment.${gardee}`, ton: 'alerte', connexion: false };
    case 'erreur':
      return { texte: `⛔ Impossible de lire les offres : ${(motif || 'raison inconnue').trim().replace(/[.\s]+$/, '')}.${gardee}`, ton: 'alerte', connexion: false };
    case 'lue':
      return { texte: l ? `✅ Offres lues ${luLe(l.lu_le)}.` : '✅ Offres lues.', ton: 'ok', connexion: false };
    default:
      return { texte: l ? `Liste lue ${luLe(l.lu_le)}.` : 'Les offres n’ont pas encore été lues.', ton: 'neutre', connexion: false };
  }
}

/** Ce qu'une lecture dit du compte Amazon, dans les mots de `noterConnexion` (pur, testé). Une page changée ne dit
 * « connecté » que si le script a VU le repère du compte connecté (`connecte`) ; sinon on ne sait pas. */
export function connexionLue(e: EtatLuna, connecte = false): string {
  if (e === 'lue' || e === 'pas_prime') return 'connecte';
  if (e === 'page_changee') return connecte ? 'connecte' : 'inconnu';
  if (e === 'deconnecte') return 'connexion';
  return 'inconnu';
}

/** Le profil ouvert a-t-il changé depuis la dernière lecture ? Alors l'état d'un autre profil est oublié. */
function suivreLeProfil(): string | null {
  const p = etat.profilOuvert?.id ?? null;
  if (luna.profil !== p) {
    luna.profil = p;
    luna.liste = null;
    luna.etat = 'inconnu';
    luna.motif = null;
    luna.cartes = null;
  }
  return p;
}

/** La liste gardée du profil ouvert, affichée tout de suite (sans réseau). */
export async function chargerListeLuna() {
  const p = suivreLeProfil();
  if (!p || !isTauri()) return;
  const l = await api.gratuitsLunaGardee().catch(() => null);
  if (!toujoursLeMeme(p, etat.profilOuvert?.id) || luna.profil !== p) return;
  // Une lecture finie entre-temps a déjà posé une liste plus récente.
  if (l && (!luna.liste || luna.liste.lu_le < l.lu_le)) luna.liste = l;
}

/** Une lecture est en cours (pour le profil ouvert). */
export function lectureLunaEnCours(): boolean {
  return luna.etat === 'lecture' && luna.profil === (etat.profilOuvert?.id ?? null);
}

/** Relit les offres sur Luna (fenêtre cachée, jamais montrée). Une seule lecture à la fois. */
export async function lireOffresLuna() {
  const p = suivreLeProfil();
  if (!p || luna.etat === 'lecture') return;
  if (typeof navigator !== 'undefined' && navigator.onLine === false) {
    luna.etat = 'hors_ligne';
    return;
  }
  luna.etat = 'lecture';
  luna.motif = null;
  luna.cartes = null;
  // La demande part tout de suite ; l'écoute du nombre de cartes vues (ligne d'attente, CE profil seulement) ensuite.
  const appel = api.gratuitsLunaLire();
  let finProgres: (() => void) | null = null;
  try {
    if (isTauri()) {
      finProgres = await listen<{ profil: string; cartes: number }>('luna-progres', (e) => {
        if (e.payload.profil === p && luna.profil === p && luna.etat === 'lecture' && Number.isInteger(e.payload.cartes)) luna.cartes = e.payload.cartes;
      }).catch(() => null);
    }
    const r = await appel;
    // Un autre profil ouvert pendant la lecture : rien de ce qui a été lu ne lui est montré.
    if (!toujoursLeMeme(p, etat.profilOuvert?.id) || luna.profil !== p) return;
    luna.liste = r.liste ?? luna.liste;
    luna.etat = r.etat;
    await noterConnexion('prime', connexionLue(r.etat, r.connecte), p);
  } catch (e) {
    if (luna.profil !== p) return;
    luna.etat = 'erreur';
    luna.motif = motifDuRefus(e);
  } finally {
    finProgres?.();
    if (luna.profil === p) luna.cartes = null;
  }
}

/** L'écoute de la fenêtre de connexion à Amazon (une seule à la fois). */
let arreterEcoute: (() => void) | null = null;

/** Se connecter à Amazon (au bureau seulement) : la page officielle s'ouvre ; Frogtend ne voit jamais le mot de passe.
 * Quand Luna montre le compte connecté, le profil le retient ; quand la personne ferme la fenêtre, les offres sont
 * relues. */
export async function connexionLuna() {
  const p = etat.profilOuvert?.id;
  try {
    arreterEcoute?.();
    arreterEcoute = null;
    if (isTauri() && p) {
      const fins = await Promise.all([
        listen<{ boutique: string; profil: string }>('gratuits-connecte', (e) => {
          if (e.payload.boutique !== 'prime' || !toujoursLeMeme(e.payload.profil, etat.profilOuvert?.id) || e.payload.profil !== p) return;
          void noterConnexion('prime', 'connecte', p);
          toast('✅ Connecté à Amazon : tu peux fermer la fenêtre, Frogtend lira les offres ensuite.');
        }),
        listen<{ boutique: string; profil: string }>('gratuits-ferme', (e) => {
          if (e.payload.boutique !== 'prime' || e.payload.profil !== p) return;
          arreterEcoute?.();
          arreterEcoute = null;
          if (toujoursLeMeme(p, etat.profilOuvert?.id)) void lireOffresLuna();
        }),
      ]);
      arreterEcoute = () => fins.forEach((f) => f());
    }
    await api.gratuitsConnexion('prime');
    toast('🔑 Connecte-toi à Amazon dans la fenêtre qui s’ouvre, puis ferme-la. Frogtend ne voit jamais ton mot de passe.');
  } catch (e) {
    arreterEcoute?.();
    arreterEcoute = null;
    toast(`Impossible d’ouvrir Amazon : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Le retour de la page des offres : le focus revient sur le bouton qui l'a ouverte (« 🎁 Voir les offres » au bureau,
 * « 🎁 Offres Prime » dans Taodbox). Gardé dans le module (la page d'origine est recréée au retour), consommé une fois. */
let retour: 'bureau' | 'taodbox' | null = null;
export function retenirRetourLuna(d: 'bureau' | 'taodbox') {
  retour = d;
}
export function reprendreRetourLuna(d: 'bureau' | 'taodbox'): boolean {
  const r = retour === d;
  if (r) retour = null;
  return r;
}
