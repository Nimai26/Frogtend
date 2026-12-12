// Le menu en jeu : la vitesse du stick droit arrive du cœur ; la page défile dans sa propre boucle d'images.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { defilementRecu } from './defilementRecu';

describe('le défilement reçu du cœur (menu en jeu)', () => {
  let images: FrameRequestCallback[] = [];
  let annulees = 0;
  let maintenant = 0;
  let cache = false;

  beforeEach(() => {
    images = [];
    annulees = 0;
    maintenant = 1000;
    cache = false;
    vi.stubGlobal('requestAnimationFrame', (f: FrameRequestCallback) => (images.push(f), images.length));
    vi.stubGlobal('cancelAnimationFrame', () => {
      annulees++;
      images = [];
    });
    vi.spyOn(performance, 'now').mockImplementation(() => maintenant);
    vi.spyOn(document, 'visibilityState', 'get').mockImplementation(() => (cache ? 'hidden' : 'visible'));
  });
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  function image() {
    maintenant += 16;
    const f = images.shift();
    f?.(maintenant);
  }

  it('défile à chaque image tant que la vitesse n’est pas nulle, s’arrête sur 0', () => {
    const appels: [number, number][] = [];
    const d = defilementRecu((v, dt) => appels.push([v, dt]), () => true);
    d.recevoir(50);
    expect(d.vitesse).toBe(0.5);
    expect(d.tourne).toBe(true);
    image();
    image();
    expect(appels).toEqual([
      [0.5, 16],
      [0.5, 16],
    ]);
    d.recevoir(-100);
    image();
    expect(appels.at(-1)).toEqual([-1, 16]);
    expect(images, 'une seule boucle à la fois').toHaveLength(1);
    d.recevoir(0);
    expect(d.tourne).toBe(false);
    expect(annulees).toBe(1);
    expect(appels.at(-1), 'le relâchement est transmis (fractions et répétition oubliées)').toEqual([0, 0]);
    image();
    expect(appels).toHaveLength(4);
  });

  it('une valeur hors bornes est plafonnée ; une valeur absurde arrête', () => {
    const d = defilementRecu(() => {}, () => true);
    d.recevoir(250);
    expect(d.vitesse).toBe(1);
    d.recevoir(Number.NaN);
    expect(d.vitesse).toBe(0);
    expect(d.tourne).toBe(false);
  });

  it('le menu caché (menu-jeu-cache, ou fenêtre cachée) : la boucle ne repart pas', () => {
    let montre = true;
    const appels: number[] = [];
    const d = defilementRecu((v) => appels.push(v), () => montre);
    d.recevoir(40);
    image();
    expect(appels).toEqual([0.4]);
    montre = false; // le menu se cache pendant le défilement
    image();
    expect(d.tourne, 'la boucle s’arrête d’elle-même').toBe(false);
    expect(appels).toEqual([0.4]);
    d.recevoir(60);
    expect(d.tourne, 'menu caché : on ne relance pas').toBe(false);
    montre = true;
    cache = true; // fenêtre montrée mais document caché
    d.recevoir(70);
    expect(d.tourne).toBe(false);
    cache = false;
    d.recevoir(0); // menu-jeu-cache : remis à zéro
    expect(d.vitesse).toBe(0);
  });
});
