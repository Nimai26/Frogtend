// 🎯 La page « Triches et mods » d'un jeu (TM1, décision de Seb 16/12 : UNE seule porte, partout) : son adresse (bureau
// ou canapé — Seb 09/12 : au canapé dès l'étape 1 des tables Cheat Engine), ses onglets selon le jeu (décidés en local,
// sans réseau), la redirection des anciennes adresses `/mods`, le retour du focus sur le bouton qui l'a ouverte (gardé
// dans le module, consommé une seule fois — le SEUL mécanisme : fiche, panneau, « ⚙ Réglages du jeu » au canapé), et
// l'unique écouteur d'Échap / B de la page (les contenus embarqués y branchent leurs gestes locaux).
import { ONGLETS_PAGE_PC } from './modsPc';

/** Les onglets de la page. `installes`, `trouver` et `packs` : les mods d'un jeu PC (une seule page de mods, gardée
 * montée) ; `mods` : les mods d'un jeu Switch ; `triches` : trainer, tables et outil Cheat Engine (jeu PC), codes de
 * triche (jeu émulé). */
export type OngletTM = 'installes' | 'trouver' | 'packs' | 'mods' | 'triches';
/** La sorte du jeu, pour ses onglets : un jeu PC où Frogtend pose des mods (`pcMods`), un jeu PC où il n'en pose pas
 * (encore) mais où restent des mods à retirer — des restes de Vortex (`pcRestes`), un jeu Switch installé, ou un autre
 * jeu (PC sans mods possibles ni restes, autre jeu émulé, jeu inconnu de ce PC). */
export type SorteTM = 'pcMods' | 'pcRestes' | 'switch' | 'autre';
/** Les trois modes de la page des mods d'un jeu PC (`PageModsPc`). */
export type ModePc = 'mes' | 'tous' | 'packs';

const MODE_DE: Partial<Record<OngletTM, ModePc>> = { installes: 'mes', trouver: 'tous', packs: 'packs' };
const ONGLET_DE: Record<ModePc, OngletTM> = { mes: 'installes', tous: 'trouver', packs: 'packs' };

/** Le mode de `PageModsPc` d'un onglet (`null` : l'onglet n'est pas un des siens). */
export function modePcDe(o: OngletTM | null): ModePc | null {
  return o ? (MODE_DE[o] ?? null) : null;
}

/** L'onglet d'un mode de `PageModsPc`. */
export function ongletDuModePc(m: ModePc): OngletTM {
  return ONGLET_DE[m];
}

/** Le libellé d'un onglet (les trois des mods d'un jeu PC : ceux de la page des mods, MS2). */
export function libelleOngletTM(o: OngletTM): string {
  const m = modePcDe(o);
  if (m) return ONGLETS_PAGE_PC.find((x) => x.cle === m)?.libelle ?? o;
  return o === 'mods' ? '🧩 Mods' : '🎯 Triches';
}

/** La sorte d'un jeu, lue en local (la liste des jeux du PC, jamais le réseau). `modsPossibles` : `modsPcPossibles` ;
 * `restesPc` : un jeu PC sans mods possibles où restent des mods de Vortex (`restesModsPc`, lu une fois avant). */
export function sorteTM(jeu: { installation?: unknown; plateforme?: string } | null | undefined, modsPossibles: boolean, restesPc = false): SorteTM {
  if (modsPossibles) return 'pcMods';
  if (jeu?.installation && jeu.plateforme === 'Nintendo Switch') return 'switch';
  if (restesPc) return 'pcRestes';
  return 'autre';
}

/** Les onglets d'un jeu, dans l'ordre (choix de Seb, 16/12 : À PLAT). Un seul onglet : pas de barre. */
export function ongletsTM(s: SorteTM): OngletTM[] {
  if (s === 'pcMods') return ['installes', 'trouver', 'packs', 'triches'];
  // Revue TM1 : le retrait des restes de Vortex (lot M1) est dans « 🧩 Installés » — jamais inaccessible.
  if (s === 'pcRestes') return ['installes', 'triches'];
  if (s === 'switch') return ['mods', 'triches'];
  return ['triches'];
}

/** L'onglet demandé par l'adresse (`?onglet=`), s'il existe pour ce jeu ; sinon `null`. */
export function ongletDemande(s: SorteTM, brut: string | null | undefined): OngletTM | null {
  return ongletsTM(s).find((o) => o === brut) ?? null;
}

/** L'onglet d'ouverture : celui de l'adresse ; Triches pendant une partie de ce jeu ; Mods pour un jeu Switch ;
 * Installés pour un jeu PC aux restes de Vortex (une urgence : le jeu peut ne plus démarrer) ; Triches seul quand il
 * n'y a rien d'autre. `null` : un jeu PC à mods, hors partie et sans onglet demandé — la page des mods
 * décide (`ouvertureModsPc` : « Trouver des mods » quand rien n'est dans le jeu, « Installés » sinon). */
export function ongletOuverture(s: SorteTM, demande: OngletTM | null, enPartieDeCeJeu: boolean): OngletTM | null {
  if (demande) return demande;
  if (s === 'pcMods') return enPartieDeCeJeu ? 'triches' : null;
  if (s === 'pcRestes') return enPartieDeCeJeu ? 'triches' : 'installes';
  if (s === 'switch') return 'mods';
  return 'triches';
}

/** `/triches?jeu=…` au bureau, `/taodbox/triches?jeu=…` au canapé (le mode Taodbox reste actif), avec l'onglet voulu. */
export function adresseTrichesEtMods(id: number, canape: boolean, onglet?: OngletTM): string {
  return `${canape ? '/taodbox' : ''}/triches?jeu=${id}${onglet ? `&onglet=${onglet}` : ''}`;
}

/** Les anciennes adresses `/mods` (et `/taodbox/mods`) : la page des mods d'un jeu PC (`sorte=pc`) → la page Triches et
 * mods (son onglet gardé s'il en avait un) ; celle d'un jeu Switch → son onglet « 🧩 Mods ». Le titre est gardé (repli
 * de la page quand la liste des jeux du PC n'est pas encore lue). */
export function adresseDepuisAncienneRouteMods(url: URL): string {
  const p = url.searchParams;
  const id = Number(p.get('jeu'));
  const canape = url.pathname.startsWith('/taodbox');
  const brut = p.get('onglet');
  const onglet = p.get('sorte') === 'pc' ? (brut && ['installes', 'trouver', 'packs', 'triches'].includes(brut) ? (brut as OngletTM) : undefined) : 'mods';
  const titre = p.get('titre');
  return `${adresseTrichesEtMods(id, canape, onglet)}${titre ? `&titre=${encodeURIComponent(titre)}` : ''}`;
}

/** L'entrée « 🎯 Triches et mods » de « ⚙ Gérer le jeu » : son détail selon le jeu ; un jeu Switch dit le nombre de
 * ses mods vu en dernier par ce profil (`nMods`, jamais attendu : `undefined` tant qu'il n'est pas lu). */
export function detailTrichesEtMods(s: SorteTM, pcSansEmulateur: boolean, nMods?: number): string {
  // TM2 : le trainer (posé là où Frogtend pose des mods), les tables et l'outil Cheat Engine sont dans « 🎯 Triches ».
  if (s === 'pcMods') return 'mods, packs, trainer, Cheat Engine, tables — pour ce jeu';
  if (s === 'pcRestes') return 'mods de Vortex à retirer, Cheat Engine, tables — pour ce jeu';
  if (s === 'switch') return `${nMods ? `mods (${nMods.toLocaleString('fr-FR')})` : 'mods'}, codes de triche — pour ce jeu`;
  // Sans mods possibles, pas de trainer (posé seulement là où Frogtend pose des mods).
  return pcSansEmulateur ? 'Cheat Engine, tables — pour ce jeu' : 'codes de triche — pour ce jeu';
}

/** Le panneau de la ludothèque montre-t-il « 🎯 Triches et mods » pendant la partie (« ⚙ Gérer le jeu » y est grisé) ?
 * Seulement pour le jeu EN COURS, installé sur ce PC, et pas importé par une autre personne (Seb 12/12). Pur. */
export function trichesPendantLaPartie(enJeuIci: boolean, surPc: { installation?: unknown; d_un_autre?: boolean | null } | null | undefined): boolean {
  return enJeuIci && !!surPc?.installation && !surPc.d_un_autre;
}

/** Hors partie (TM1) : le jeu est installé sur ce PC et n'est pas importé par une autre personne. Pur. */
export function trichesHorsPartie(surPc: { installation?: unknown; d_un_autre?: boolean | null } | null | undefined): boolean {
  return !!surPc?.installation && !surPc.d_un_autre;
}

let retour: number | null = null;

/** Retenu avant d'ouvrir la page : au retour, le bouton « 🎯 Triches et mods » de CE jeu reprend le focus. */
export function retenirRetourTriches(id: number) {
  retour = id;
}

/** Rendu une seule fois : `true` si le retour vise ce jeu. */
export function reprendreRetourTriches(id: number): boolean {
  const r = retour;
  retour = null;
  return r === id;
}

/** TM2 : ce que l'onglet Triches sait de l'anti-triche de la coquille — `bandeau` : le bandeau est affiché (pas
 * d'étiquette en plus) ; `attente` : le cœur n'a pas encore répondu (rien, pour ne pas faire clignoter) ; `aucun` : le
 * cœur a répondu « aucun anti-triche » (jamais « inconnu ») ; `libre` : pas de bandeau pour ce jeu. */
export type EtatAntiTriche = 'bandeau' | 'attente' | 'aucun' | 'libre';

/** L'état d'anti-triche donné à l'onglet Triches. Pur. */
export function etatAntiTriche(texte: string | null, lu: boolean, coeur: string | null | undefined, lit: boolean): EtatAntiTriche {
  if (texte) return 'bandeau';
  if (!lit) return 'libre';
  if (!lu) return 'attente';
  return coeur === null ? 'aucun' : 'libre';
}

/** Ce qu'un contenu embarqué dit à la coquille pour Échap / B : `occupe` (une action en route : on ne quitte pas la
 * page) et `echap` (un geste local — replier une ligne, vider la recherche — : `true` s'il a servi). */
export interface GardeEchap {
  occupe?: () => boolean;
  echap?: (e: KeyboardEvent) => boolean;
}

/** Le contexte Svelte par lequel un contenu embarqué se branche sur l'unique écouteur d'Échap de la coquille. */
export const CLE_ECHAP_TM = Symbol('echap-triches-et-mods');
export interface EchapTM {
  /** Branche une garde ; rend la fonction qui la débranche. */
  brancher: (g: GardeEchap) => () => void;
}

/** Les gardes branchées (une instance par coquille). */
export function gardesEchap() {
  const gardes: GardeEchap[] = [];
  return {
    ctx: {
      brancher(g: GardeEchap) {
        gardes.push(g);
        return () => {
          const i = gardes.indexOf(g);
          if (i >= 0) gardes.splice(i, 1);
        };
      },
    } satisfies EchapTM,
    /** Une action en route, dans n'importe quel contenu (même caché) : on ne quitte pas la page. */
    occupe: () => gardes.some((g) => g.occupe?.()),
    /** Un geste local a servi (seuls les contenus visibles le font). */
    local: (e: KeyboardEvent) => gardes.some((g) => g.echap?.(e)),
  };
}

/** Un contenu est-il à l'écran (pas dans un panneau caché de la coquille) ? */
export function estAffiche(e: Element | null | undefined): boolean {
  return !!e && e.isConnected && !e.closest('[hidden]');
}

/** Ce que la manette sait atteindre (le même choix que `taodbox/manette.svelte.ts`). */
const FOCALISABLES = 'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

/** Où rendre le focus après une action sur la ligne `ligne` (la pose d'une table…) : son premier bouton, sinon le
 * premier élément atteignable APRÈS elle dans `page`, sinon « ← Retour » (`.retour`), sinon le dernier atteignable.
 * Jamais la ligne elle-même : la manette ne la verrait pas, et la croix suivante repartirait du haut. */
export function focusApresAction(ligne: Element | null, page: ParentNode | null): HTMLElement | null {
  // Revue TM1 : jamais dans un panneau caché de la coquille (la sélection y serait invisible).
  if (!page || (page instanceof Element && page.closest('[hidden]'))) return null;
  const dans = ligne?.querySelector<HTMLElement>(FOCALISABLES);
  if (dans) return dans;
  const tous = [...page.querySelectorAll<HTMLElement>(FOCALISABLES)];
  const apres = ligne ? tous.find((e) => !!(ligne.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING)) : undefined;
  return apres ?? page.querySelector<HTMLElement>('.retour') ?? tous[tous.length - 1] ?? null;
}
