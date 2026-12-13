// Lot 0.261.0 (« tables Cheat Engine », étape 2 — décisions de Seb du 12/12) : les triches d'une table Cheat Engine
// ouverte, cochées depuis le menu en jeu, à la manette. Ici, la logique PURE de l'écran « 🎯 Triches de la table » (testée
// sans fenêtre) : la pile des niveaux (un écran par niveau), le fil d'Ariane, l'état montré de chaque ligne (une icône
// ET un mot, jamais la couleur seule), les parents à allumer d'abord (la même règle que le cœur), les valeurs ◀ ▶ et la
// table à ouvrir depuis le menu.
import type { EntreeCeVue, TableCeServie, TablePoseeCe } from '$lib/api';
import { estTableServie, poseesSansService, type TableServieComplete } from './tableCe';
import { elementChoisi } from '$lib/taodbox/manette.svelte';

/** Aucune table ouverte pour la partie (des mots simples : « les triches de ce jeu », jamais « table »). */
export const AUCUNE_TABLE = 'Les triches de ce jeu ne sont pas ouvertes pour cette partie.';
/** Le bouton qui les ouvre (le même parcours qu'au bureau). */
export const OUVRIR = '🧰 Ouvrir les triches de ce jeu';
/** Les noms français de cette version de la table ne sont pas connus : ceux de Cheat Engine sont montrés. */
export const NOMS_INDISPONIBLES = 'Noms français indisponibles pour cette version des triches.';
/** Les noms français sont cherchés (le menu relit). */
export const NOMS_EN_RECHERCHE = 'Recherche des noms français…';
/** Le jeu figé par Frogtend : Cheat Engine agit, mais le jeu ne tourne pas. */
export const JEU_EN_PAUSE = 'Le jeu est en pause : tes triches agiront quand tu reprendras.';
/** Cheat Engine fermé (le texte du cœur, `canal_ce::FERME`, s'il n'en a pas donné). */
export const CE_FERME = '🧰 Cheat Engine s’est fermé. Tes triches ne marchent plus : « 🧰 Ouvrir les triches de ce jeu » les remet.';
/** Aucune table posée pour ce jeu : elle s'ajoute depuis la fiche du jeu, une fois la partie finie. */
export const AUCUNE_POSEE = 'Ce jeu n’a pas encore de triches Cheat Engine : quitte la partie, puis ajoute-les depuis sa fiche ▸ 🎯 Triches et mods.';
/** Une erreur sans phrase du cœur : jamais son motif brut à l'écran. */
export const ERREUR_SIMPLE = 'Cheat Engine n’a pas pu faire cette action.';
/** Lot 0.261.1 : le parcours de l'ancien bouton « 🧰 Cheat Engine » (Cheat Engine branché sur le jeu, sans triches). */
export const OUVRIR_SEUL = '🧰 Ouvrir Cheat Engine seul';
/** Cheat Engine ouvert par Frogtend, mais sans les triches de ce jeu. */
export const CE_SANS_TRICHES = 'Cheat Engine est ouvert, sans les triches de ce jeu.';
/** Lot 0.261.1 : une valeur que Cheat Engine ne lit pas (« ?? ») : montrée ainsi, sans ◀ ▶. */
export const VALEUR_ILLISIBLE = 'valeur illisible';
/** La ligne d'un niveau qui a des valeurs illisibles (une ou plusieurs). */
export const ILLISIBLE_UNE = 'Valeur illisible : cette triche ne trouve pas ce qu’elle cherche dans le jeu.';
export const ILLISIBLES = 'Valeurs illisibles : ces triches ne trouvent pas ce qu’elles cherchent dans le jeu.';
/** Lot 0.261.1 : une valeur « ?? » pas encore confirmée illisible (moins de 60 s de jeu avec ses parents allumés). */
export const PAS_ENCORE_LISIBLE = 'Valeur pas encore lisible : joue un peu, puis reviens.';
/** Lot 0.261.2 : la même, quand le niveau n'a QUE des valeurs « ?? » et en a plusieurs (cohérent avec `ILLISIBLES`). */
export const PAS_ENCORE_LISIBLES = 'Valeurs pas encore lisibles : joue un peu, puis reviens.';
/** Son mot sur la ligne. */
export const PAS_ENCORE_LISIBLE_MOT = 'pas encore lisible';
/** La raison courte d'un refus de Cheat Engine (le même texte que le cœur, `canal_ce::raison_en_mots`). */
export const REFUSEE = 'Cheat Engine l’a refusée : essaie une autre triche';
/** Lot 0.261.1 : beaucoup d'échecs (le cœur en décide, `autre_version`) — la SEULE phrase qui parle de version du jeu. */
export const AUTRE_VERSION = '⚠ Ces triches semblent faites pour une autre version du jeu : beaucoup ne marchent pas.';

/** La pile des niveaux de l'écran : les ID des entrées ouvertes, du plus haut au plus profond (vide : la racine). */
export interface PileTableCe {
  niveaux: number[];
}

export function pileVide(): PileTableCe {
  return { niveaux: [] };
}

/** Le parent du niveau affiché (`null` : la racine). */
export function niveauCourant(p: PileTableCe): number | null {
  return p.niveaux.length ? p.niveaux[p.niveaux.length - 1] : null;
}

/** Les entrées d'un niveau, dans l'ordre de la table. Une entrée dont le parent n'est pas dans la liste (liste tronquée)
 * est montrée à la racine : jamais perdue. */
export function entreesDuNiveau(entrees: EntreeCeVue[], parent: number | null): EntreeCeVue[] {
  const ids = new Set(entrees.map((e) => e.id));
  return entrees.filter((e) => (e.parent !== null && ids.has(e.parent) ? e.parent : null) === parent);
}

/** Entrer sous l'entrée `id` (seulement si elle a des enfants) ; rend vrai si c'est fait. */
export function entrer(p: PileTableCe, entrees: EntreeCeVue[], id: number): boolean {
  const e = entrees.find((x) => x.id === id);
  if (!e || e.enfants === 0 || entreesDuNiveau(entrees, id).length === 0) return false;
  p.niveaux.push(id);
  return true;
}

/** Remonter d'un niveau : rend l'ID de l'entrée qu'on quitte (la sélection y revient), `null` à la racine. */
export function remonter(p: PileTableCe): number | null {
  return p.niveaux.pop() ?? null;
}

/** Après une relecture : une entrée de la pile disparue (autre table, entrée retirée) — on remonte jusqu'au dernier
 * niveau qui existe encore. */
export function reparerPile(p: PileTableCe, entrees: EntreeCeVue[]): void {
  const ids = new Set(entrees.filter((e) => e.enfants > 0).map((e) => e.id));
  const k = p.niveaux.findIndex((id) => !ids.has(id));
  if (k >= 0) p.niveaux.splice(k);
}

/** Le fil d'Ariane court (« Joueur ▸ Compétences ») : les `max` derniers niveaux, précédés de « … » s'il y en a plus. */
export function filAriane(entrees: EntreeCeVue[], p: PileTableCe, max = 3): string {
  const noms = p.niveaux.map((id) => entrees.find((e) => e.id === id)?.nom ?? '?');
  return noms.length > max ? ['…', ...noms.slice(-max)].join(' ▸ ') : noms.join(' ▸ ');
}

/** Une entrée qui s'active : un script, ou une valeur (figée) ; un groupe n'a que ses enfants. */
export function activable(e: EntreeCeVue): boolean {
  return e.sorte !== 'groupe';
}

/** Les scripts coupés au-dessus de `id`, du plus haut au plus proche : ils s'allument d'abord (la même règle que le
 * cœur, `canal_ce::parents_a_allumer` ; les groupes et les valeurs ne sont jamais touchés). */
export function parentsAAllumer(entrees: EntreeCeVue[], id: number): EntreeCeVue[] {
  const parId = new Map(entrees.map((e) => [e.id, e]));
  const r: EntreeCeVue[] = [];
  let courant = parId.get(id)?.parent ?? null;
  for (let n = 0; n < 64 && courant !== null; n++) {
    const p = parId.get(courant);
    if (!p) break;
    if (p.sorte === 'script' && !p.actif) r.push(p);
    courant = p.parent;
  }
  return r.reverse();
}

/** L'état montré d'une ligne : une icône ET un mot (jamais la couleur seule), et un détail court. */
export interface EtatLigneCe {
  icone: string;
  mot: string;
  detail: string | null;
}

/** Lot 0.261.1 : une valeur « ?? » ne compte comme illisible qu'au bout d'un temps de jeu (le cœur le dit :
 * `illisibles_confirmees`) ; avant, elle n'est « pas encore lisible ». */
export function illisibleConfirmee(e: EntreeCeVue, confirmees: readonly number[]): boolean {
  return e.sorte === 'valeur' && e.illisible && confirmees.includes(e.id);
}

/** L'état d'une ligne : en cours (⏳) ; parent requis (🔒 : le nom du parent est dit UNE fois, en tête du niveau —
 * `enteteParent` ; il passe avant ❔ : A allume d'abord le parent) ; valeur « ?? » (❔ « pas encore lisible », puis
 * « valeur illisible » une fois confirmée par le cœur, « · figée » si elle l'est ; la raison est dite en tête du niveau —
 * `ligneIllisibles`) ; échec (⚠ + la raison courte) ; active ou figée (✅) ; coupée ou libre (⬜). `refusees` : les
 * entrées que Cheat Engine a refusées pendant la partie (bilan du cœur), dites « pas marché » même sans échec de cette
 * visite. */
export function etatLigne(
  e: EntreeCeVue,
  entrees: EntreeCeVue[],
  enCours: number | null,
  echecs: Record<number, string>,
  refusees: readonly number[] = [],
  confirmees: readonly number[] = [],
): EtatLigneCe {
  if (enCours === e.id) return { icone: '⏳', mot: 'en cours', detail: null };
  const valeur = e.sorte === 'valeur';
  const parents = parentsAAllumer(entrees, e.id);
  if (valeur && e.illisible) {
    if (parents.length && !e.actif) return { icone: '🔒', mot: 'libre', detail: null };
    const mot = illisibleConfirmee(e, confirmees) ? VALEUR_ILLISIBLE : PAS_ENCORE_LISIBLE_MOT;
    return { icone: '❔', mot: e.actif ? `${mot} · figée` : mot, detail: null };
  }
  const echec = echecs[e.id];
  if (echec) return { icone: '⚠', mot: 'pas marché', detail: echec };
  if (e.actif) return { icone: '✅', mot: valeur ? 'figée' : 'active', detail: null };
  if (refusees.includes(e.id)) return { icone: '⚠', mot: 'pas marché', detail: null };
  if (parents.length) return { icone: '🔒', mot: valeur ? 'libre' : 'coupée', detail: null };
  return { icone: '⬜', mot: valeur ? 'libre' : 'coupée', detail: null };
}

/** La ligne d'en-tête d'un niveau sous un script coupé (dite une fois, pas sur chaque ligne) : « 🔒 Ces triches
 * s'allument avec « … » : A sur l'une d'elles l'allume d'abord. » (le script coupé le plus proche, le niveau lui-même
 * compris) ; `null` : rien à dire. */
export function enteteParent(entrees: EntreeCeVue[], niveau: number | null): string | null {
  if (niveau === null) return null;
  const n = entrees.find((e) => e.id === niveau);
  if (!n) return null;
  const coupes = [...parentsAAllumer(entrees, niveau), ...(n.sorte === 'script' && !n.actif ? [n] : [])];
  return coupes.length ? `🔒 Ces triches s’allument avec « ${coupes[coupes.length - 1].nom} » : A sur l’une d’elles l’allume d’abord.` : null;
}

/** Lot 0.261.1 : la ligne d'un niveau qui montre des valeurs « ?? » (dite UNE fois, pas sur chaque ligne) ; `null` :
 * rien à dire. Le script le plus proche au-dessus (le niveau compris) :
 * - a ÉCHOUÉ (`echoues` : refusé pendant la partie, ou échec de cette visite) : c'est LUI qui est nommé ;
 * - est seulement COUPÉ : rien ici (la ligne 🔒 de `enteteParent` le dit déjà : une seule ligne) ;
 * - est allumé (ou aucun script) : « pas encore lisible » tant que le cœur ne l'a pas confirmée (`confirmees`, au bout
 *   d'un temps de jeu), puis « illisible ».
 * Jamais « version du jeu » ici (seul `AUTRE_VERSION` en parle). */
export function ligneIllisibles(entrees: EntreeCeVue[], niveau: number | null, echoues: ReadonlySet<number>, confirmees: readonly number[] = []): string | null {
  const ill = entreesDuNiveau(entrees, niveau).filter((e) => e.sorte === 'valeur' && e.illisible);
  if (!ill.length) return null;
  const parId = new Map(entrees.map((e) => [e.id, e]));
  let courant = niveau;
  for (let n = 0; n < 64 && courant !== null; n++) {
    const p = parId.get(courant);
    if (!p) break;
    if (p.sorte === 'script') {
      if (echoues.has(p.id) && !p.actif) return `« ${p.nom} » n’a pas pu s’allumer, donc ces valeurs ne se lisent pas.`;
      if (!p.actif) return null;
      break;
    }
    courant = p.parent;
  }
  // Lot 0.261.2 (essai de Seb : 5 valeurs, la 1re lisible et figée juste sous la ligne, les 2 dernières « pas encore
  // lisible » — il a cru que la phrase parlait de la ligne figée) : seules les lignes marquées ❔ sont concernées (une
  // valeur « ?? » sous un script coupé plus haut montre 🔒, pas ❔). Si d'autres lignes les côtoient, la phrase les
  // désigne par le MOT affiché sur leur ligne (« pas encore lisible », « valeur illisible » : lu aussi par le lecteur
  // d'écran, contrairement à ❔, caché par aria-hidden ; le gris ne suffit pas : une valeur « ?? » FIGÉE n'est pas
  // grisée, A la libère) ; si le niveau n'a qu'elles, la forme courte suffit.
  const marquees = ill.filter((e) => e.actif || !parentsAAllumer(entrees, e.id).length);
  if (!marquees.length) return null;
  const melange = entreesDuNiveau(entrees, niveau).length > marquees.length;
  const pasEncore = marquees.filter((e) => !confirmees.includes(e.id));
  // Des ❔ confirmées « valeur illisible » ET d'autres pas encore (avec ou sans autres lignes) : deux phrases, chacune
  // désigne ses lignes par le MOT affiché sur la ligne (lu aussi par le lecteur d'écran, contrairement à ❔).
  const confirmeesIci = marquees.length - pasEncore.length;
  if (pasEncore.length && confirmeesIci) {
    const attendre = pasEncore.length > 1
      ? `Les ${pasEncore.length} valeurs marquées « ${PAS_ENCORE_LISIBLE_MOT} » se liront peut-être : joue un peu, puis reviens.`
      : `La valeur marquée « ${PAS_ENCORE_LISIBLE_MOT} » se lira peut-être : joue un peu, puis reviens.`;
    const perdues = confirmeesIci > 1
      ? `Les ${confirmeesIci} marquées « ${VALEUR_ILLISIBLE} » ne trouvent pas ce qu’elles cherchent dans le jeu.`
      : `Celle marquée « ${VALEUR_ILLISIBLE} » ne trouve pas ce qu’elle cherche dans le jeu.`;
    return `${attendre} ${perdues}`;
  }
  if (pasEncore.length) {
    if (!melange) return marquees.length > 1 ? PAS_ENCORE_LISIBLES : PAS_ENCORE_LISIBLE;
    return pasEncore.length > 1
      ? `Les ${pasEncore.length} valeurs marquées « ${PAS_ENCORE_LISIBLE_MOT} » se liront peut-être : joue un peu, puis reviens.`
      : `La valeur marquée « ${PAS_ENCORE_LISIBLE_MOT} » se lira peut-être : joue un peu, puis reviens.`;
  }
  if (!melange) return marquees.length > 1 ? ILLISIBLES : ILLISIBLE_UNE;
  return marquees.length > 1
    ? `Les ${marquees.length} valeurs marquées « ${VALEUR_ILLISIBLE} » ne trouvent pas ce qu’elles cherchent dans le jeu.`
    : `La valeur marquée « ${VALEUR_ILLISIBLE} » ne trouve pas ce qu’elle cherche dans le jeu.`;
}

/** Lot 0.261.2 (essai de Seb) : l'aide du bas de l'écran « 🧰 Cheat Engine » suit l'écran. Propositions, messages ou
 * lecture en cours (`liste` faux) : « Choisir : A » ; la liste des triches : « Activer ou figer : A », et les touches
 * des nombres seulement si le niveau affiché a une valeur réglable (`reglable`) ; `canape` : LB / RB au lieu de
 * « LB / RB ou Page préc. / Page suiv. » (relevé (j), essai de Seb du 13/12 : au bureau aussi, le menu en jeu se pilote
 * souvent à la manette). */
export function aideCe(liste: boolean, lignes: readonly EntreeCeVue[], canape: boolean): string {
  const revenir = 'Revenir : B ou Échap';
  if (!liste) return `Choisir : A · ${revenir}`;
  const nombres = lignes.some(reglable) ? ` · Changer un nombre : ◀ ▶ (±1), ${canape ? 'LB / RB' : 'LB / RB ou Page préc. / Page suiv.'} (±100)` : '';
  return `Activer ou figer : A${nombres} · ${revenir}`;
}

/** Une valeur réglable ◀ ▶ : un nombre lisible, sans enfants (une valeur à enfants garde la croix pour « ▸ »). */
export function reglable(e: EntreeCeVue): boolean {
  return e.sorte === 'valeur' && e.numerique && !e.illisible && e.enfants === 0;
}

/** Lot 0.261.2 : ce qu'une commande fait à un nombre — ◀ ▶ : ±1 ; LB / RB (Page préc. / Page suiv.) : ±100 ; 0 : rien
 * (haut, bas, A, B gardent la navigation). */
export function pasDeCommande(c: string): number {
  return c === 'gauche' ? -1 : c === 'droite' ? 1 : c === 'precedent' ? -100 : c === 'suivant' ? 100 : 0;
}

/** Lot 0.261.2 : Page préc. / Page suiv. du clavier = LB / RB (±100 sur une valeur) ; `null` : une autre touche. */
export function commandeDePage(touche: string): 'precedent' | 'suivant' | null {
  return touche === 'PageUp' ? 'precedent' : touche === 'PageDown' ? 'suivant' : null;
}

/** Lot 0.261.2 (essai de Seb, Batman Arkham Knight : ◀ ▶ morts à la manette, seul le clic marchait) : la valeur
 * réglable SOUS LA SÉLECTION de `liste`, lue AU MOMENT de la commande — l'élément qui a le focus s'il est dans la liste
 * (`actif`), sinon la marque `data-choisi` posée par `selectionner`. Jamais par l'événement `focus` : le menu en jeu
 * s'ouvre souvent sans le premier plan de Windows (« menu en jeu ouvert à la manette, mais sans le premier plan » au
 * journal), et une page sans le premier plan ne reçoit pas cet événement (comme elle ne dessine pas `:focus`, leçon du
 * 12/12) : la ligne n'était jamais « prise ». `null` : la sélection n'est pas une valeur réglable. */
export function valeurChoisie(liste: ParentNode | null | undefined, entrees: readonly EntreeCeVue[], actif: Element | null): EntreeCeVue | null {
  const t = elementChoisi(liste, actif)?.getAttribute('data-entree');
  if (!t) return null;
  const e = entrees.find((x) => String(x.id) === t);
  return e && reglable(e) ? e : null;
}

/** A sur cette ligne fait-il quelque chose ? Une valeur « ?? » : oui si un script au-dessus est coupé (A l'allume
 * d'abord — décision 3 de Seb ; le cœur ne la fige pas si elle reste illisible), ou si elle est figée (A la libère) ;
 * sinon non. */
export function actionnable(e: EntreeCeVue, entrees: EntreeCeVue[]): boolean {
  if (!activable(e)) return false;
  if (!(e.sorte === 'valeur' && e.illisible)) return true;
  return e.actif || parentsAAllumer(entrees, e.id).length > 0;
}

/** Ce que dit A sur une ligne qui ne fait rien (un toast neutre, la raison). */
export function raisonInactive(e: EntreeCeVue, confirmees: readonly number[]): string {
  return illisibleConfirmee(e, confirmees) ? ILLISIBLE_UNE : PAS_ENCORE_LISIBLE;
}

/** Ce qu'un lecteur d'écran dit d'une ligne de valeur (« Argent : 100, figée ») ; `attente` : le nombre pas encore
 * envoyé. */
export function etiquetteValeur(e: EntreeCeVue, attente?: string, confirmees: readonly number[] = []): string {
  if (e.illisible) return `${e.nom} : ${illisibleConfirmee(e, confirmees) ? VALEUR_ILLISIBLE : PAS_ENCORE_LISIBLE_MOT}${e.actif ? ', figée' : ''}`;
  const v = (attente ?? e.valeur ?? '').trim() || '?';
  return `${e.nom} : ${v}${attente !== undefined ? ' (pas encore envoyé)' : ''}, ${e.actif ? 'figée' : 'libre'}`;
}

/** Le libellé du bouton des enfants (« ▸ 12 triches »). */
export function libelleEnfants(n: number): string {
  return `▸ ${n} triche${n > 1 ? 's' : ''}`;
}

/** Le bouton où revenir en remontant depuis l'entrée `id` : son bouton « ▸ » s'il a aussi un bouton d'activation (deux
 * boutons sur la ligne), sinon son seul bouton. */
export function cibleRetour(entrees: EntreeCeVue[], id: number): string {
  const e = entrees.find((x) => x.id === id);
  return e && activable(e) ? `[data-sous="${id}"]` : `[data-entree="${id}"]`;
}

/** Une valeur lue dans Cheat Engine, en nombre (virgule ou point) ; `null` : pas un nombre. */
function lireNombre(v: string | null | undefined): { n: number; decimales: number } | null {
  const t = (v ?? '').trim().replace(',', '.');
  if (!/^-?\d{1,15}(\.\d{1,6})?$/.test(t)) return null;
  return { n: Number(t), decimales: t.includes('.') ? t.split('.')[1].length : 0 };
}

/** ◀ ▶ : la valeur après `pas` (±1, ±100 avec LB / RB), avec les décimales de la valeur lue ; `null` : pas un nombre
 * (elle se fige seulement), ou trop grand. Le format est celui que le cœur accepte (`canal_ce::nombre_sur`). */
export function valeurSuivante(actuelle: string | null | undefined, pas: number): string | null {
  const l = lireNombre(actuelle);
  if (!l) return null;
  const r = l.n + pas;
  const t = l.decimales ? r.toFixed(l.decimales) : String(Math.round(r));
  return /^-?\d{1,15}(\.\d{1,6})?$/.test(t) ? t : null;
}

/** Le nombre montré entre ◀ et ▶ (« 100 », « 102 … » tant qu'il n'est pas encore envoyé). Lot 0.261.1 : les flèches
 * sont des éléments à part, DANS la ligne (cliquables à la souris) — ce texte ne les porte plus. */
export function texteValeur(v: string | null | undefined, enAttente = false): string {
  return `${(v ?? '').trim() || '?'}${enAttente ? ' …' : ''}`;
}

/** Une erreur du cœur, à l'écran : sa phrase si c'est un refus (des phrases écrites pour la personne), sinon une phrase
 * simple — jamais le motif brut d'une exception (le cœur l'a noté au journal par sa sorte). */
export function messageErreurCe(e: unknown, defaut = ERREUR_SIMPLE): string {
  if (e && typeof e === 'object') {
    const o = e as Record<string, unknown>;
    if (o.sorte === 'refus' && typeof o.motif === 'string' && o.motif.trim()) return o.motif.trim();
  }
  return defaut;
}

/** Le toast d'un échec (pour un novice). Lot 0.261.1 : sans « version du jeu » (seul `AUTRE_VERSION` en parle) ; le
 * parent qui ne s'est pas allumé est nommé (`parent`) au lieu de l'entrée, qui n'a pas été essayée. */
export function messageEchec(nom: string, parent?: string | null): string {
  if (parent) return `« ${parent} » n’a pas pu s’allumer, donc « ${nom} » non plus. Tes autres triches restent actives.`;
  return `« ${nom} » n’a pas marché : ${REFUSEE}. Tes autres triches restent actives.`;
}

/** Lot 0.261.1 (essai de Seb : « le toast d'échec s'affiche en double ») : un même message pour une même entrée n'est
 * dit qu'UNE fois dans `delai` ms (relecture INTERFACE I3 : clé = entrée + texte, environ 1 s). Rend
 * `dire(id, texte, maintenant)` : vrai s'il faut l'afficher. Une nouvelle instance à chaque ouverture de l'écran. */
export function antiDoublon(delai = 1000): (id: number | null, texte: string, maintenant: number) => boolean {
  const vus = new Map<string, number>();
  return (id, texte, maintenant) => {
    for (const [t, quand] of vus) if (maintenant - quand >= delai) vus.delete(t);
    const cle = `${id ?? ''}\u0001${texte}`;
    if (vus.has(cle)) return false;
    vus.set(cle, maintenant);
    return true;
  };
}

/** Lot 0.261.1 : un second A sur la MÊME entrée arrivé juste après la fin de sa commande (moins de `delai` ms) est un
 * rebond (un même appui reçu deux fois, par le clavier de Steam puis par la manette lue par le cœur, à plus de 250 ms
 * d'écart) : il ne relance rien. `dernier` : l'entrée et l'heure de fin de la dernière commande. */
export function rebond(dernier: { id: number; fin: number } | null, id: number, maintenant: number, delai = 600): boolean {
  return !!dernier && dernier.id === id && maintenant - dernier.fin < delai;
}

/** Lot 0.261.1 : dans combien de ms relire l'écran (`null` : pas de relecture prévue). Cheat Engine qui se prépare :
 * toutes les secondes, 40 fois au plus ; les noms français EN RECHERCHE : toutes les secondes, tant que le cœur le dit
 * et 15 s au plus depuis la première fois qu'il l'a dit (`nomsDepuis`), même si une action a relu entre-temps. */
export function prochaineRelecture(o: { etat: string; nomsEnRecherche: boolean; preparations: number; nomsDepuis: number | null; maintenant: number }): number | null {
  if (o.etat === 'prepare') return o.preparations < 40 ? 1000 : null;
  if (o.etat === 'pret' && o.nomsEnRecherche && o.nomsDepuis !== null && o.maintenant - o.nomsDepuis < 15000) return 1000;
  return null;
}

/** Lot 0.261.1 : ce que propose l'écran quand les triches ne sont pas là (UNE ligne « 🧰 Cheat Engine » dans le menu,
 * qui ouvre cet écran) : le texte, et les boutons qui conviennent — « Fermer Cheat Engine » (lien coupé), « Ouvrir les
 * triches de ce jeu » (une table posée), « Ouvrir Cheat Engine seul » (Cheat Engine pas ouvert). */
export function propositionsCe(v: { etat: string; message: string | null; ce_ouvert: boolean }, tablePosee: boolean, cheatEngine: boolean): { texte: string | null; fermer: boolean; ouvrir: boolean; seul: boolean } {
  if (v.etat === 'pret' || v.etat === 'prepare') return { texte: null, fermer: false, ouvrir: false, seul: false };
  const sansTriches = v.etat === 'aucune' || v.etat === 'ferme';
  let texte: string;
  if (v.etat === 'ferme') texte = v.message ?? CE_FERME;
  else if (v.etat === 'aucune') texte = !tablePosee ? AUCUNE_POSEE : v.ce_ouvert ? CE_SANS_TRICHES : AUCUNE_TABLE;
  else texte = v.message ?? AUCUNE_TABLE;
  return {
    texte,
    fermer: v.etat === 'coupe',
    ouvrir: cheatEngine && sansTriches && tablePosee,
    seul: cheatEngine && !v.ce_ouvert,
  };
}

/** La ligne dite quand des parents ont été allumés d'abord (décision 3 de Seb : « le dire en une ligne »), avec les
 * `autres` triches allumées avec eux (moActivateChildrenAsWell). */
export function ligneAllumes(parents: string[], nom: string, autres = 0): string | null {
  const plus = autres > 0 ? ` ${autres} autre${autres > 1 ? 's' : ''} triche${autres > 1 ? 's se sont allumées' : ' s’est allumée'} avec.` : '';
  if (!parents.length) return plus ? `🔓 « ${nom} » est active.${plus}` : null;
  const p = parents.map((x) => `« ${x} »`).join(', ');
  return `🔓 ${p} ${parents.length > 1 ? 'se sont allumées' : 's’est allumée'} d’abord, puis « ${nom} ».${plus}`;
}

// --- La file des valeurs ◀ ▶ : les appuis s'additionnent (jamais « occupé » pour un second appui trop rapide), le
// nombre part 600 ms après le dernier appui, une seule commande à la fois ; A juste après ◀ ▶ envoie d'abord le nombre ;
// à la fermeture de l'écran, ce qui attend part UNE fois, sans boucle ni message. ---

/** La réponse du cœur à une valeur réglée. */
export interface ReponseValeur {
  valeur: string;
  actif: boolean;
}

export interface OptionsFileValeurs {
  /** Envoie un nombre ; `silencieux` : l'écran est fermé (aucun message). Rend la réponse, ou `null` (échec, déjà dit). */
  envoyer: (id: number, nombre: string, silencieux: boolean) => Promise<ReponseValeur | null>;
  /** Une autre commande est en route (une activation) : l'envoi attend un peu. */
  occupe: () => boolean;
  /** Les nombres en attente ont changé (pour l'affichage « 102 … »). */
  changement: (attente: Record<number, string>) => void;
  /** Après un envoi (écran ouvert) : relire. */
  apresEnvoi?: (id: number) => void;
  /** Le délai après le dernier appui (600 ms). */
  delai?: number;
}

export interface FileValeurs {
  /** ◀ ▶ : ajoute `pas` au nombre en attente (ou à `actuelle`) ; rend le nouveau nombre, `null` si ce n'est pas un nombre. */
  changer: (id: number, actuelle: string | null | undefined, pas: number) => string | null;
  /** Le nombre pas encore envoyé de `id`. */
  attente: (id: number) => string | undefined;
  /** Envoie tout de suite ce qui attend (A juste après ◀ ▶) ; rend les réponses par ID. */
  maintenant: () => Promise<Record<number, ReponseValeur | null>>;
  /** L'écran se ferme : ce qui attend part une fois, sans message, puis la file est vide. */
  fermer: () => Promise<void>;
  /** L'écran s'ouvre de nouveau. */
  ouvrir: () => void;
}

export function fileValeurs(o: OptionsFileValeurs): FileValeurs {
  const delai = o.delai ?? 600;
  let attente: Record<number, string> = {};
  let minuterie: ReturnType<typeof setTimeout> | null = null;
  let envoi: Promise<Record<number, ReponseValeur | null>> | null = null;
  let ferme = false;
  const poser = (a: Record<number, string>) => {
    attente = a;
    o.changement({ ...a });
  };
  const annuler = () => {
    if (minuterie) clearTimeout(minuterie);
    minuterie = null;
  };
  const planifier = (ms: number) => {
    annuler();
    if (!ferme) minuterie = setTimeout(() => void envoyerTout(false), ms);
  };
  async function envoyerTout(silencieux: boolean): Promise<Record<number, ReponseValeur | null>> {
    annuler();
    if (envoi) await envoi.catch(() => ({}));
    if (!silencieux && o.occupe()) {
      planifier(300);
      return {};
    }
    const p = (async () => {
      const res: Record<number, ReponseValeur | null> = {};
      let dernier: number | null = null;
      for (const [k, nombre] of Object.entries(attente)) {
        const id = Number(k);
        res[id] = await o.envoyer(id, nombre, silencieux).catch(() => null);
        if (attente[id] === nombre) {
          const { [id]: _envoye, ...reste } = attente;
          poser(reste);
        }
        dernier = id;
      }
      if (dernier !== null && !silencieux && !ferme) o.apresEnvoi?.(dernier);
      return res;
    })();
    envoi = p;
    try {
      return await p;
    } finally {
      if (envoi === p) envoi = null;
      // Changé encore pendant l'envoi : la suite part ensuite (jamais après la fermeture).
      if (!ferme && Object.keys(attente).length) planifier(300);
    }
  }
  return {
    changer(id, actuelle, pas) {
      if (ferme) return null;
      const v = valeurSuivante(attente[id] ?? actuelle, pas);
      if (v === null) return null;
      poser({ ...attente, [id]: v });
      planifier(delai);
      return v;
    },
    attente: (id) => attente[id],
    maintenant: () => envoyerTout(false),
    async fermer() {
      if (ferme) return;
      ferme = true;
      annuler();
      if (Object.keys(attente).length) await envoyerTout(true);
      else if (envoi) await envoi.catch(() => ({}));
      poser({});
    },
    ouvrir() {
      annuler();
      ferme = false;
      if (Object.keys(attente).length) poser({});
    },
  };
}

/** La table à ouvrir depuis le menu en jeu : la version servie posée et intacte, sinon une plus ancienne posée et
 * intacte (dans l'ordre servi), sinon une table posée que Firehouse ne sert plus (ou hors ligne) ; `null` : aucune. */
export function tableAOuvrir(posees: TablePoseeCe[], servies: TableCeServie[] | null): { posee: TablePoseeCe; servie: TableServieComplete | null } | null {
  const completes = (servies ?? []).filter(estTableServie);
  for (const t of completes) {
    const p = posees.find((x) => x.cle === t.cle && x.revision === t.revision && x.intacte);
    if (p) return { posee: p, servie: t };
  }
  for (const t of completes) {
    const p = posees.filter((x) => x.cle === t.cle && x.revision < t.revision && x.intacte).sort((a, b) => b.revision - a.revision)[0];
    if (p) return { posee: p, servie: t };
  }
  const sans = poseesSansService(posees, servies);
  return sans.length ? { posee: sans[0], servie: null } : null;
}
