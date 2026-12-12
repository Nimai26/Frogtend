// Lot 0.261.0 (« tables Cheat Engine », étape 2 — décisions de Seb du 12/12) : les triches d'une table Cheat Engine
// ouverte, cochées depuis le menu en jeu, à la manette. Ici, la logique PURE de l'écran « 🎯 Triches de la table » (testée
// sans fenêtre) : la pile des niveaux (un écran par niveau), le fil d'Ariane, l'état montré de chaque ligne (une icône
// ET un mot, jamais la couleur seule), les parents à allumer d'abord (la même règle que le cœur), les valeurs ◀ ▶ et la
// table à ouvrir depuis le menu.
import type { EntreeCeVue, TableCeServie, TablePoseeCe } from '$lib/api';
import { estTableServie, poseesSansService, type TableServieComplete } from './tableCe';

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

/** L'état d'une ligne : en cours (⏳), échec (⚠ + la raison courte), active ou figée (✅), parent requis (🔒 : le nom
 * du parent est dit UNE fois, en tête de l'écran — `enteteParent`), coupée ou libre (⬜). */
export function etatLigne(e: EntreeCeVue, entrees: EntreeCeVue[], enCours: number | null, echecs: Record<number, string>): EtatLigneCe {
  if (enCours === e.id) return { icone: '⏳', mot: 'en cours', detail: null };
  const echec = echecs[e.id];
  if (echec) return { icone: '⚠', mot: 'pas marché', detail: echec };
  const valeur = e.sorte === 'valeur';
  if (e.actif) return { icone: '✅', mot: valeur ? 'figée' : 'active', detail: null };
  const parents = parentsAAllumer(entrees, e.id);
  if (parents.length) return { icone: '🔒', mot: valeur ? 'libre' : 'coupée', detail: null };
  return { icone: '⬜', mot: valeur ? 'libre' : 'coupée', detail: null };
}

/** La ligne d'en-tête d'un niveau sous un script coupé (dite une fois, pas sur chaque ligne) : « 🔒 Ces triches
 * s'allument avec « … » » (le script coupé le plus proche, le niveau lui-même compris) ; `null` : rien à dire. */
export function enteteParent(entrees: EntreeCeVue[], niveau: number | null): string | null {
  if (niveau === null) return null;
  const n = entrees.find((e) => e.id === niveau);
  if (!n) return null;
  const coupes = [...parentsAAllumer(entrees, niveau), ...(n.sorte === 'script' && !n.actif ? [n] : [])];
  return coupes.length ? `🔒 Ces triches s’allument avec « ${coupes[coupes.length - 1].nom} ».` : null;
}

/** Ce qu'un lecteur d'écran dit d'une ligne de valeur (« Argent : 100, figée ») ; `attente` : le nombre pas encore
 * envoyé. */
export function etiquetteValeur(e: EntreeCeVue, attente?: string): string {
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

/** « ◀ 100 ▶ » ; « ◀ 102 … ▶ » tant que le nombre n'est pas encore envoyé. */
export function texteValeur(v: string | null | undefined, enAttente = false): string {
  return `◀ ${(v ?? '').trim() || '?'}${enAttente ? ' …' : ''} ▶`;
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

/** Le toast d'un échec (pour un novice). */
export function messageEchec(nom: string): string {
  return `« ${nom} » n’a pas marché : cette triche ne correspond peut-être pas à ta version du jeu. Tes autres triches restent actives.`;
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
