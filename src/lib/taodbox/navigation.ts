// Taodbox (lot 5) : la navigation à la croix suit la géométrie de l'écran (charte § 7) et n'est jamais piégée.

export type Direction = 'haut' | 'bas' | 'gauche' | 'droite';

export interface Boite {
  x: number;
  y: number;
  l: number;
  h: number;
}

const centre = (b: Boite) => ({ x: b.x + b.l / 2, y: b.y + b.h / 2 });

/** L'élément le plus proche dans une direction (indice dans `boites`), ou `null` s'il n'y en a pas. On privilégie
 * ce qui est bien aligné : la distance perpendiculaire compte trois fois plus. */
export function voisin(boites: Boite[], courant: number, d: Direction): number | null {
  const c = centre(boites[courant]);
  let meilleur: number | null = null;
  let score = Infinity;
  boites.forEach((b, i) => {
    if (i === courant) return;
    const p = centre(b);
    const dx = p.x - c.x;
    const dy = p.y - c.y;
    const avant = d === 'droite' ? dx : d === 'gauche' ? -dx : d === 'bas' ? dy : -dy;
    if (avant <= 1) return; // pas dans cette direction
    const cote = d === 'droite' || d === 'gauche' ? Math.abs(dy) : Math.abs(dx);
    const s = avant + 3 * cote;
    if (s < score) {
      score = s;
      meilleur = i;
    }
  });
  return meilleur;
}

/** La direction d'un stick (axes −1…1) ou `null` dans la zone morte. */
export function directionDuStick(x: number, y: number, zoneMorte = 0.5): Direction | null {
  if (Math.abs(x) < zoneMorte && Math.abs(y) < zoneMorte) return null;
  if (Math.abs(x) > Math.abs(y)) return x > 0 ? 'droite' : 'gauche';
  return y > 0 ? 'bas' : 'haut';
}

/** Ce qu'une manette (ou le cœur, qui lit la manette pendant une partie) demande à l'interface. */
export type Commande = Direction | 'valider' | 'retour' | 'precedent' | 'suivant';

/**
 * Les boutons qui viennent d'être enfoncés : pas tenus au tour précédent. Un bouton déjà tenu quand la lecture
 * commence (par exemple la combinaison qui vient d'ouvrir le menu) ne compte qu'une fois relâché puis ré-enfoncé.
 */
export function nouveauxAppuis(avant: ReadonlySet<number>, maintenant: ReadonlySet<number>): Set<number> {
  return new Set([...maintenant].filter((b) => !avant.has(b)));
}

// --- Le stick DROIT fait défiler la page ou la fenêtre (✅ Seb 12/12) : pour atteindre ce qui n'a pas de bouton (le
// haut d'une page de texte). Il ne déplace jamais la sélection.

/** La vitesse d'un axe de stick (−1…1, positif vers le BAS) : 0 dans la zone morte, puis une courbe douce (au carré,
 * pour viser lentement du bout du pouce), plafonnée à 1, avec le signe de l'axe. */
export function vitesseDuStick(v: number, zoneMorte = 0.25): number {
  const a = Math.abs(v);
  if (!(a > zoneMorte)) return 0;
  const n = Math.min(1, (a - zoneMorte) / (1 - zoneMorte));
  return Math.sign(v) * n * n;
}

/** À fond, on parcourt 1,2 hauteur de la zone par seconde. */
export const DEFILEMENT_MAX = 1.2;
/** Une trame plus longue (fenêtre en arrière-plan, ralentissement) ne fait jamais faire un grand saut. */
export const TRAME_MAX = 50;

/** Les pixels entiers à défiler pendant `dtMs` à cette vitesse (−1…1) dans une zone haute de `hauteur`, et le reste
 * (les fractions de pixel, gardées pour la trame suivante : à petite vitesse, rien ne se perd). */
export function pasDeDefilement(vitesse: number, dtMs: number, hauteur: number, reste = 0): { px: number; reste: number } {
  const dt = Math.max(0, Math.min(TRAME_MAX, dtMs));
  const total = reste + (vitesse * DEFILEMENT_MAX * hauteur * dt) / 1000;
  const px = Math.trunc(total);
  return { px, reste: total - px };
}

/** Animations réduites (`prefers-reduced-motion`) : des sauts de 40 % de la hauteur, répétés comme la croix tenue. */
export const SAUT_REDUIT = 0.4;
export interface Repetition {
  sens: -1 | 0 | 1;
  prochaine: number;
}

/** Faut-il sauter maintenant (`t` en ms) ? Un premier saut dès qu'on pousse, puis après 380 ms, puis toutes les 130 ms
 * (comme la croix) ; rend le sens du saut (0 : rien) et la répétition à garder. */
export function sautDeDefilement(vitesse: number, t: number, r: Repetition): { saut: -1 | 0 | 1; r: Repetition } {
  const sens = (vitesse > 0 ? 1 : vitesse < 0 ? -1 : 0) as -1 | 0 | 1;
  if (sens === 0) return { saut: 0, r: { sens: 0, prochaine: 0 } };
  if (sens !== r.sens) return { saut: sens, r: { sens, prochaine: t + 380 } };
  if (t >= r.prochaine) return { saut: sens, r: { sens, prochaine: t + 130 } };
  return { saut: 0, r };
}

/** Un rectangle (celui de `getBoundingClientRect`). */
export interface Rect {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

/** L'élément est-il ENTIÈREMENT hors de la partie visible du conteneur ? (À moitié visible, il est encore sous les
 * yeux.) */
export function horsDeVue(e: Rect, c: Rect): boolean {
  return e.bottom <= c.top || e.top >= c.bottom || e.right <= c.left || e.left >= c.right;
}
