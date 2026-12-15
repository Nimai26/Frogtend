// 🧩 La « source de mods » d'une page de mods (M2a, 03/12) : ce que la liste commune (`ListeMods.svelte`) a besoin de
// savoir d'un jeu, quelle que soit son origine — mods Switch servis par Firehouse (`PageMods.svelte`), ou mods d'un jeu
// PC (`$lib/mods/PageModsPc.svelte` : posés par Frogtend, proposés par Firehouse, anciens mods de Vortex). La liste
// commune tient les onglets, les filtres, la recherche, les paquets, le clavier, la manette et le focus ; la source dit
// QUELS mods, dans QUEL onglet, et si leur commande se prend au clavier.
import { filtrerOptions } from '$lib/dialogues/filtre';

/** Ce que la liste commune lit d'un mod (le reste est l'affaire de la source et de ses morceaux d'écran). `cle` : sûre
 * dans un sélecteur et un identifiant HTML (ni espace ni guillemet). */
export interface ModListe {
  cle: string;
  nom: string;
  description: string;
}

/** Un onglet ou un filtre : sa clé et son libellé (« Technique »). */
export interface ChoixListe {
  cle: string;
  libelle: string;
}

/** Ce que la vue dit à la source pour rendre le focus après une action : la liste AFFICHÉE et où sont les lignes. */
export interface VueMods {
  ordreVisible: () => string[];
  lieuDuFocus: () => { conteneur: ParentNode | null; secours: HTMLElement | null };
}

/** M2c (04/12) : une liste servie PAGE PAR PAGE par Firehouse (les mods de tous les jeux PC). La liste commune ne filtre
 * plus rien elle-même : l'onglet, la recherche (≈ 800 ms après la dernière frappe, `RECHERCHE_SERVEUR_MS`) et le tri partent chez Firehouse ;
 * « Voir N de plus » demande la page suivante ; au plafond (~500 lignes), « Affine la recherche ». */
export interface PaginationServeur {
  /** L'onglet affiché (la source ne garde que ses mods). */
  readonly onglet: string;
  changerOnglet(o: string): void;
  /** Le nombre de mods d'un onglet chez Firehouse (`null` : pas encore lu). */
  nombre(o: string): number | null;
  /** Combien d'autres mods attendent chez Firehouse dans cet onglet (0 : aucun). */
  readonly encore: number;
  /** Au plafond de lignes chargées : plus de « Voir de plus », « Affine la recherche ». */
  readonly auPlafond: boolean;
  /** Une page est en route. */
  readonly enChargement: boolean;
  /** La page suivante ; rend le nombre de mods ajoutés (un mod déjà affiché est écarté). */
  chargerSuite(): Promise<number>;
  /** La recherche se fait chez Firehouse dans cet onglet (sinon, pas de champ de recherche). */
  readonly recherchable: boolean;
  /** Cherche (les réponses dépassées sont jetées par la source). */
  rechercher(q: string): void;
  /** Les tris proposés dans cet onglet (vide : aucun). */
  readonly tris: ChoixListe[];
  readonly tri: string;
  trier(t: string): void;
  /** La taille d'une page (50 au bureau, 25 au canapé). */
  readonly paquet: number;
  /** MS3b (option, contrat 1.70 § 1) : les types de mods servis par Firehouse, dans l'ordre servi ; `null` ou absent :
   * aucun filtre proposé (un Firehouse d'avant 1.70). */
  readonly categories?: ChoixListe[] | null;
  /** MS3b : la clé du type filtré (`null` : tous les types). */
  readonly categorie?: string | null;
  /** MS3b : filtre la liste par type (`null` : tous), dans les trois onglets ; la recherche est gardée. `q` : une
   * recherche tapée mais pas encore partie (la minuterie de la frappe), envoyée avec, en une seule question. */
  filtrerCategorie?(c: string | null, q?: string): void;
}

/** MS3b : le bouton du filtre par type (un seul bouton, la liste des types dans la fenêtre maison `choisir`). */
export function libelleType(nom: string | null): string {
  return `🏷 Type : ${nom ?? 'Tous'}`;
}
/** MS3b : le premier choix de la fenêtre des types (retire le filtre). */
export const TOUS_LES_TYPES = 'Tous les types';
/** MS3b : le bouton sous une liste vide filtrée (retire le filtre). */
export const VOIR_TOUS_LES_TYPES = 'Voir tous les types';

export interface SourceMods<M extends ModListe> {
  /** M2c : la liste est servie page par page par Firehouse (option). */
  readonly serveur?: PaginationServeur | null;
  /** La liste a été lue (même en échec) : avant, « Chargement… ». */
  readonly charge: boolean;
  /** Ce qu'il faut dire À LA PLACE de la liste (illisible, aucun mod) ; `null` : la liste se montre. */
  readonly messageSansListe: string | null;
  readonly mods: M[];
  /** Les onglets dans l'ordre de l'écran (LB / RB au canapé) ; le premier est « Tout ». */
  readonly onglets: ChoixListe[];
  dansOnglet(m: M, onglet: string): boolean;
  /** Les filtres d'état (un seul à la fois ; le même bouton l'enlève). */
  readonly filtres: ChoixListe[];
  repondAuFiltre(m: M, filtre: string): boolean;
  /** Le texte où l'on cherche, sans majuscules ni accents (calculé une fois par lecture). */
  indexRecherche(l: M[]): { libelle: string; cle: string }[];
  /** Pourquoi la liste affichée est vide (jamais un écran muet). */
  pourquoiVide(onglet: string, filtre: string | null, recherche: string, total: number): string;
  /** La commande de la ligne se prend-elle au clavier maintenant ? (Sinon Tab va au nom.) */
  commandeActive(m: M): boolean;
  /** La ligne se montre-t-elle éteinte (nom grisé) ? */
  grise(m: M): boolean;
  /** La vue se branche (une fois) : la source rend le focus dans la liste affichée. */
  brancher(v: VueMods): void;
  /** MS2 (option) : les clés des lignes gardées par la vue (une action vient d'y être faite) : une source qui cache des
   * lignes (le passé replié) les garde dans `mods`, jamais une ligne qui disparaît sous le doigt. */
  suivreGardes?(cles: string[]): void;
  /** MS2 (option, essai de Seb du 14/12) : un compteur que la source avance quand des lignes viennent d'être cachées
   * (le passé replié) : si l'onglet choisi n'a plus aucune ligne, la vue revient sur « Tout » (jamais un onglet vide
   * « Anciens mods rangés (0) » laissé choisi). */
  readonly retourTout?: number;
}

/** Ce que reçoivent les morceaux d'écran d'une ligne (commande, fiche) : la tenue au clavier, et `garder` (la ligne
 * sur laquelle on agit reste affichée, avec son nouvel état, jusqu'au prochain changement d'onglet, de filtre ou de
 * recherche). */
export interface CtxLigne<M> {
  tab(x: M, sorte: 'nom' | 'commande'): number | undefined;
  surFocus(x: M, sorte: 'nom' | 'commande'): void;
  surTouche(e: KeyboardEvent, x: M, sorte: 'nom' | 'commande'): void;
  garder(cles: string[]): void;
}

/** Ce que reçoit le morceau d'écran des actions de la liste (« Tout télécharger », « Tout remettre »…). */
export interface CtxOutils<M> {
  /** Les mods qui répondent à l'onglet, au filtre et à la recherche. */
  repondent: M[];
  /** Un onglet, un filtre ou une recherche limite la liste. */
  partiel: boolean;
  garder(cles: string[]): void;
}

/** Les identifiants HTML d'un mod (sa clé est déjà sûre). */
export const ident = (quoi: string, x: { cle: string }) => `mod-${quoi}-${x.cle}`;

/** Le nombre de mods de chaque onglet ou filtre (calculé une fois par lecture de la liste). */
export function nombresPar<M>(l: M[], choix: ChoixListe[], dans: (m: M, cle: string) => boolean): Record<string, number> {
  const n: Record<string, number> = Object.fromEntries(choix.map((c) => [c.cle, 0]));
  for (const m of l) for (const c of choix) if (dans(m, c.cle)) n[c.cle]++;
  return n;
}

/** La liste affichée pendant que des lignes sont gardées : chaque mod reprend sa place dans `ordre` (l'ordre affiché
 * avant la première action), même si son nouvel état le rangerait ailleurs. Un mod absent de `ordre` (entré dans la
 * liste après coup) se place juste après celui qui le précède dans `l`. Sans `ordre`, `l` telle quelle. */
export function figer<M extends { cle: string }>(l: M[], ordre: string[] | null): M[] {
  if (!ordre) return l;
  const rang = new Map(ordre.map((c, i) => [c, i]));
  const r = l.filter((x) => rang.has(x.cle)).sort((a, b) => rang.get(a.cle)! - rang.get(b.cle)!);
  l.forEach((x, i) => {
    if (rang.has(x.cle)) return;
    r.splice(i ? r.indexOf(l[i - 1]) + 1 : 0, 0, x);
  });
  return r;
}

/** « Technique (12) ». */
export function libelleChoix(choix: ChoixListe[], cle: string, n: number): string {
  return `${choix.find((x) => x.cle === cle)?.libelle ?? cle} (${n.toLocaleString('fr-FR')})`;
}

/** Les clés des mods qui répondent au texte tapé (tous ses mots, comme les autres recherches de Frogtend). */
export function chercherDans(index: { libelle: string; cle: string }[], texte: string): Set<string> {
  return new Set(filtrerOptions(index, texte).map((o) => o.cle));
}

/** 0.246.3 : la recherche de Nexus Mods prend le MOT ENTIER (« archives » : 2 mods, « archive » : 2 350) — rien ne part
 * avant ce nombre de caractères. */
export const RECHERCHE_SERVEUR_MIN = 3;
/** 0.246.3 : la recherche chez Firehouse part après ce temps sans frappe (ou tout de suite sur Entrée). */
export const RECHERCHE_SERVEUR_MS = 800;
/** 0.246.3 : l'aide courte sous le champ de recherche d'une liste servie par Firehouse. */
export const AIDE_RECHERCHE_SERVEUR = 'La recherche cherche le mot entier (ex. « archive », pas « arch »).';

/** 0.246.3 : ce qu'il faut demander à Firehouse pour ce texte tapé : `''` (champ vidé : la liste sans recherche), le texte
 * (au moins `RECHERCHE_SERVEUR_MIN` caractères), ou `null` (trop court : rien ne part, la liste affichée reste). */
export function rechercheAEnvoyer(texte: string): string | null {
  const q = texte.trim();
  if (!q) return '';
  return [...q].length >= RECHERCHE_SERVEUR_MIN ? q : null;
}
