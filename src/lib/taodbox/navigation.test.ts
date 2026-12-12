import { describe, expect, it } from 'vitest';
import { directionDuStick, horsDeVue, nouveauxAppuis, pasDeDefilement, sautDeDefilement, vitesseDuStick, voisin, type Boite } from './navigation';

// Une grille 3 × 2 de cartes, et un bouton « Quitter » seul en haut à droite.
const b = (x: number, y: number): Boite => ({ x, y, l: 100, h: 140 });
const grille: Boite[] = [b(0, 100), b(120, 100), b(240, 100), b(0, 260), b(120, 260), b(240, 260), { x: 400, y: 0, l: 80, h: 30 }];

describe('voisin', () => {
  it('suit la grille', () => {
    expect(voisin(grille, 0, 'droite')).toBe(1);
    expect(voisin(grille, 1, 'bas')).toBe(4);
    expect(voisin(grille, 4, 'gauche')).toBe(3);
    expect(voisin(grille, 3, 'haut')).toBe(0);
  });

  it('n’est jamais piégée : depuis le bord, on atteint ce qui reste (le bouton seul en haut)', () => {
    expect(voisin(grille, 2, 'haut')).toBe(6);
    expect(voisin(grille, 6, 'bas')).not.toBeNull();
  });

  it('rend null quand il n’y a rien dans la direction', () => {
    expect(voisin(grille, 0, 'gauche')).toBeNull();
    expect(voisin(grille, 3, 'bas')).toBeNull();
  });
});

describe('directionDuStick', () => {
  it('ignore la zone morte et prend l’axe dominant', () => {
    expect(directionDuStick(0.2, -0.3)).toBeNull();
    expect(directionDuStick(0.9, 0.2)).toBe('droite');
    expect(directionDuStick(-0.1, -0.8)).toBe('haut');
    expect(directionDuStick(0.1, 0.95)).toBe('bas');
  });
});

describe('nouveauxAppuis', () => {
  it('ne compte qu’un bouton nouvellement enfoncé, jamais un bouton déjà tenu', () => {
    expect([...nouveauxAppuis(new Set(), new Set([0]))]).toEqual([0]);
    expect([...nouveauxAppuis(new Set([0]), new Set([0]))]).toEqual([]);
    // Select + R1 tenus à l'ouverture du menu, puis A : seul A compte.
    expect([...nouveauxAppuis(new Set([8, 5]), new Set([8, 5, 0]))]).toEqual([0]);
  });
});

describe('le stick droit fait défiler', () => {
  it('vitesseDuStick : rien dans la zone morte, une courbe au carré, le signe gardé, plafonnée à 1', () => {
    expect(vitesseDuStick(0)).toBe(0);
    expect(vitesseDuStick(0.25)).toBe(0);
    expect(vitesseDuStick(-0.2)).toBe(0);
    expect(vitesseDuStick(1)).toBe(1);
    expect(vitesseDuStick(-1)).toBe(-1);
    expect(vitesseDuStick(1.3), 'un axe qui déborde').toBe(1);
    // À mi-course au-delà de la zone morte : un quart de la vitesse.
    expect(vitesseDuStick(0.625)).toBeCloseTo(0.25);
    expect(vitesseDuStick(-0.625)).toBeCloseTo(-0.25);
    expect(vitesseDuStick(Number.NaN)).toBe(0);
  });

  it('pasDeDefilement : 1,2 hauteur par seconde à fond, trame plafonnée, fractions de pixel gardées', () => {
    // 16 ms à fond dans une zone de 500 px : 9,6 px → 9, reste 0,6.
    const a = pasDeDefilement(1, 16, 500);
    expect(a.px).toBe(9);
    expect(a.reste).toBeCloseTo(0.6);
    const b = pasDeDefilement(1, 16, 500, a.reste);
    expect(b.px).toBe(10);
    // Une trame d'une seconde (fenêtre en arrière-plan) ne fait jamais plus que 50 ms.
    expect(pasDeDefilement(1, 1000, 500).px).toBe(30);
    expect(pasDeDefilement(-1, 1000, 500).px).toBe(-30);
    // Très lentement : rien ne se perd, les fractions finissent par faire un pixel.
    let reste = 0;
    let total = 0;
    for (let i = 0; i < 100; i++) {
      const p = pasDeDefilement(0.01, 16, 500, reste);
      total += p.px;
      reste = p.reste;
    }
    expect(total).toBe(9); // 100 × 0,096 = 9,6
    expect(pasDeDefilement(1, -5, 500).px, 'une durée négative ne fait rien').toBe(0);
  });

  it('sautDeDefilement (animations réduites) : un saut tout de suite, puis après 380 ms, puis toutes les 130 ms', () => {
    let r = { sens: 0 as const, prochaine: 0 } as { sens: -1 | 0 | 1; prochaine: number };
    const sauts: number[] = [];
    for (const t of [0, 100, 379, 380, 400, 509, 510, 640]) {
      const s = sautDeDefilement(0.5, t, r);
      r = s.r;
      if (s.saut) sauts.push(t);
    }
    expect(sauts).toEqual([0, 380, 510, 640]);
    // Relâché puis poussé dans l'autre sens : un saut tout de suite, vers le haut.
    r = sautDeDefilement(0, 700, r).r;
    expect(sautDeDefilement(-0.3, 710, r).saut).toBe(-1);
  });

  it('horsDeVue : seulement un élément ENTIÈREMENT sorti du conteneur', () => {
    const c = { top: 100, bottom: 500, left: 0, right: 400 };
    expect(horsDeVue({ top: 200, bottom: 240, left: 10, right: 100 }, c)).toBe(false);
    expect(horsDeVue({ top: 80, bottom: 120, left: 10, right: 100 }, c), 'à moitié visible').toBe(false);
    expect(horsDeVue({ top: 40, bottom: 100, left: 10, right: 100 }, c), 'juste au-dessus').toBe(true);
    expect(horsDeVue({ top: 500, bottom: 540, left: 10, right: 100 }, c), 'juste en dessous').toBe(true);
    expect(horsDeVue({ top: 200, bottom: 240, left: 400, right: 450 }, c), 'à droite').toBe(true);
  });
});
