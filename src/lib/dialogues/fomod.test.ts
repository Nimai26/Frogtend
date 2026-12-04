// M2c : les choix d'un installateur de mod (fonctions pures), sur le plan RÉEL d'Immersive Citizens (Skyrim SE).
import { describe, expect, it } from 'vitest';
import reel from '../../../src-tauri/fixtures/nexus162/plan-skyrimse-173-292849-a-choisir.json';
import pret from '../../../src-tauri/fixtures/nexus162/plan-skyrimse-173-292849-pret-choix.json';
import { aucune, basculer, choixCoches, cochesInitiales, estRadio, etapesDeFirehouse, premierNouveau, refusFomod, rienCoche, type EtapeFomodFenetre } from './fomod';

const etapes = etapesDeFirehouse(reel.fomod.etapes);
const etape = (selection: string, ids: string[], conseilles: string[] = []): EtapeFomodFenetre => ({
  titre: `Étape ${selection}`,
  selection,
  choix: ids.map((id) => ({ id, libelle: id.toUpperCase(), description: `Description de ${id}`, conseille: conseilles.includes(id), choisi: null })),
});

describe('choix d’un installateur de mod', () => {
  it('les étapes réelles se lisent en français, radio pour « au plus une »', () => {
    expect(etapes).toHaveLength(4);
    expect(etapes[2].selection).toBe('au_plus_une');
    expect(estRadio(etapes[2])).toBe(true);
    expect(estRadio(etapes[0])).toBe(false);
    expect(etapes[0].choix[0]).toMatchObject({ id: 'c81dad3db', libelle: 'Base', conseille: false });
    expect(etapes[0].choix[0].description).toContain('Immersive Citizens');
  });

  it('coché d’office : le conseillé (un seul pour une étape radio), sinon rien ; ce que Firehouse dit choisi passe devant', () => {
    expect(cochesInitiales(etapes)).toEqual({ c81dad3db: false, c7e75abe4: false, c974f6391: false, ce7394fc6: false, c8087aa56: false });
    const une = etape('une', ['a', 'b', 'c'], ['b', 'c']);
    expect(cochesInitiales([une])).toEqual({ a: false, b: true, c: false });
    const plusieurs = etape('plusieurs', ['a', 'b'], ['a', 'b']);
    expect(cochesInitiales([plusieurs])).toEqual({ a: true, b: true });
    // Le plan prêt réel porte `choisi`.
    expect(cochesInitiales(etapesDeFirehouse(pret.fomod.etapes))).toMatchObject({ c81dad3db: true, c8087aa56: true, c974f6391: false });
    // Ce qui était déjà coché dans la fenêtre (un rappel) garde la main.
    expect(cochesInitiales([plusieurs], { a: false, b: true })).toEqual({ a: false, b: true });
  });

  it('radio : un appui en fait la seule cochée ; case : basculée ; « Aucune » vide l’étape', () => {
    const r = etape('au_plus_une', ['a', 'b']);
    let c = basculer(r, { a: true, b: false }, 'b');
    expect(c).toEqual({ a: false, b: true });
    expect(basculer(r, c, 'b')).toEqual({ a: false, b: true });
    c = aucune(r, c);
    expect(c).toEqual({ a: false, b: false });
    const k = etape('plusieurs', ['x', 'y']);
    expect(basculer(k, { x: false, y: true }, 'x')).toEqual({ x: true, y: true });
    expect(basculer(k, { x: true, y: true }, 'y')).toEqual({ x: true, y: false });
  });

  it('« Continuer » refuse en le disant : « une » sans choix, « au moins une » vide', () => {
    expect(refusFomod([etape('une', ['a', 'b'])], {})).toContain('choisis une option');
    expect(refusFomod([etape('au_moins_une', ['a'])], { a: false })).toContain('au moins une');
    expect(refusFomod([etape('une', ['a', 'b']), etape('plusieurs', ['c'])], { a: true })).toBeNull();
    // Rien de coché du tout (étapes facultatives) : permis, mais dit.
    expect(refusFomod(etapes, cochesInitiales(etapes))).toBeNull();
    expect(rienCoche(etapes, cochesInitiales(etapes))).toBe(true);
  });

  it('les choix envoyés : TOUS ceux cochés, dans l’ordre des étapes, sans doublon', () => {
    const c = { ...cochesInitiales(etapes), c8087aa56: true, c81dad3db: true };
    expect(choixCoches(etapes, c)).toEqual(['c81dad3db', 'c8087aa56']);
    expect(rienCoche(etapes, c)).toBe(false);
  });

  it('après un rappel : le focus va sur la première option de la première étape nouvelle', () => {
    const avant = [etape('une', ['a', 'b'])];
    const apres = [etape('une', ['a', 'b']), etape('plusieurs', ['c', 'd']), etape('une', ['e'])];
    expect(premierNouveau(avant, apres)).toBe('c');
    expect(premierNouveau(apres, apres)).toBeNull();
  });
});
