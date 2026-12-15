// MS3b : le CLAVIER À LA MANETTE (fenêtre maison `saisir`). Disposition ABC (✅ Seb 15/12 : l'ordre alphabétique, pas
// l'AZERTY), dix colonnes, minuscules seulement (une recherche n'en a pas besoin). Ici, la logique seule (disposition,
// déplacement dans la grille, texte et curseur) : l'affichage est dans `Dialogues.svelte`.

/** Une touche de la grille : un caractère, ou l'une des trois commandes. `largeur` : en colonnes (sur dix). */
export type Touche =
  | { sorte: 'car'; car: string; libelle: string; nom?: string; rangee: number; colonne: number; largeur: number }
  | { sorte: 'effacer' | 'espace' | 'valider'; libelle: string; nom: string; rangee: number; colonne: number; largeur: number };

/** Le nom dit au lecteur d'écran des caractères qui ne se lisent pas seuls. */
const NOMS: Record<string, string> = {
  é: 'e accent aigu',
  è: 'e accent grave',
  ê: 'e accent circonflexe',
  à: 'a accent grave',
  ç: 'c cédille',
  ô: 'o accent circonflexe',
  î: 'i accent circonflexe',
  ù: 'u accent grave',
  "'": 'apostrophe',
  '-': 'tiret',
};

function rangeeDeCaracteres(rangee: number, cars: string[]): Touche[] {
  return cars.map((car, colonne) => ({ sorte: 'car', car, libelle: car, nom: NOMS[car], rangee, colonne, largeur: 1 }));
}

/** La grille, rangée après rangée (chaque rangée fait dix colonnes). `libelleValider` : le texte du bouton ✓. */
export function disposition(libelleValider = 'Valider'): Touche[] {
  return [
    ...rangeeDeCaracteres(0, [...'1234567890']),
    ...rangeeDeCaracteres(1, [...'abcdefghij']),
    ...rangeeDeCaracteres(2, [...'klmnopqrst']),
    ...rangeeDeCaracteres(3, [...'uvwxyzéèàç']),
    ...rangeeDeCaracteres(4, ["'", '-', 'ê', 'ô', 'î', 'ù']),
    { sorte: 'effacer', libelle: '⌫ Effacer', nom: 'Effacer', rangee: 4, colonne: 6, largeur: 4 },
    { sorte: 'espace', libelle: 'Espace', nom: 'Espace', rangee: 5, colonne: 0, largeur: 6 },
    { sorte: 'valider', libelle: `✓ ${libelleValider}`, nom: libelleValider, rangee: 5, colonne: 6, largeur: 4 },
  ];
}

/** La touche choisie à l'ouverture : « a ». */
export const TOUCHE_DEPART = 10;

const NB_RANGEES = 6;

/** La croix dans la grille, en boucle. `colonneVisee` : la colonne d'où l'on vient (haut / bas d'une touche large ramène
 * à la même colonne) ; rend la touche d'arrivée et la colonne à retenir. */
export function voisinTouche(
  touches: Touche[],
  i: number,
  d: 'haut' | 'bas' | 'gauche' | 'droite',
  colonneVisee: number | null = null,
): { index: number; colonne: number | null } {
  const t = touches[i];
  if (d === 'gauche' || d === 'droite') {
    const rangee = touches.map((x, k) => ({ x, k })).filter(({ x }) => x.rangee === t.rangee);
    const p = rangee.findIndex(({ k }) => k === i);
    const n = rangee[(p + (d === 'droite' ? 1 : -1) + rangee.length) % rangee.length];
    return { index: n.k, colonne: null };
  }
  // Haut / bas : la colonne retenue si la touche actuelle la couvre encore, sinon sa première colonne.
  const c = colonneVisee !== null && colonneVisee >= t.colonne && colonneVisee < t.colonne + t.largeur ? colonneVisee : t.colonne;
  const r = (t.rangee + (d === 'bas' ? 1 : -1) + NB_RANGEES) % NB_RANGEES;
  const k = touches.findIndex((x) => x.rangee === r && c >= x.colonne && c < x.colonne + x.largeur);
  return { index: k < 0 ? i : k, colonne: c };
}

/** Le texte saisi et la place du curseur (en caractères, jamais au milieu d'un caractère composé de deux unités). */
export interface Saisie {
  texte: string;
  curseur: number;
}

const car = (t: string) => [...t];

/** Ajoute au curseur (coupé à `max` caractères s'il y en a un). */
export function inserer(s: Saisie, ajout: string, max?: number): Saisie {
  const l = car(s.texte);
  let a = car(ajout);
  if (max !== undefined) a = a.slice(0, Math.max(0, max - l.length));
  if (!a.length) return s;
  const c = Math.min(Math.max(s.curseur, 0), l.length);
  l.splice(c, 0, ...a);
  return { texte: l.join(''), curseur: c + a.length };
}

/** Retour arrière : le caractère avant le curseur. */
export function effacerAvant(s: Saisie): Saisie {
  const l = car(s.texte);
  const c = Math.min(s.curseur, l.length);
  if (c <= 0) return s;
  l.splice(c - 1, 1);
  return { texte: l.join(''), curseur: c - 1 };
}

/** Suppr : le caractère après le curseur. */
export function effacerApres(s: Saisie): Saisie {
  const l = car(s.texte);
  const c = Math.min(s.curseur, l.length);
  if (c >= l.length) return s;
  l.splice(c, 1);
  return { texte: l.join(''), curseur: c };
}

/** B de la manette (et « ⌫ Effacer ») : toujours une lettre de moins tant qu'il y en a — celle avant le curseur, ou
 * celle après s'il est tout au début. */
export function effacerUne(s: Saisie): Saisie {
  return s.curseur > 0 ? effacerAvant(s) : effacerApres(s);
}

/** Le curseur avancé ou reculé (sans sortir du texte) ; `'debut'` / `'fin'` : aux bouts. */
export function deplacerCurseur(s: Saisie, sens: 1 | -1 | 'debut' | 'fin'): Saisie {
  const n = car(s.texte).length;
  const c = sens === 'debut' ? 0 : sens === 'fin' ? n : s.curseur + sens;
  return { texte: s.texte, curseur: Math.min(Math.max(c, 0), n) };
}

/** Le texte de part et d'autre du curseur (pour l'afficher). */
export function autourDuCurseur(s: Saisie): [string, string] {
  const l = car(s.texte);
  return [l.slice(0, s.curseur).join(''), l.slice(s.curseur).join('')];
}

/** Longueur en caractères. */
export const longueur = (t: string) => car(t).length;
