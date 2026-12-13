// Lot 0.261.2 : le dessin de la manette s'allume sur la ligne CHOISIE, lue sur la marque `data-choisi` (la navigation
// de la manette) ou sur le focus — jamais sur l'événement `focus`, que le menu en jeu ne reçoit pas quand il n'a pas le
// premier plan de Windows.
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import { tick } from 'svelte';
import SchemaManette from './SchemaManette.svelte';
import { marquer } from '$lib/taodbox/manette.svelte';
import type { InfosBoutons } from './boutons';

const INFOS: InfosBoutons = {
  plateforme: 'Super Nintendo Entertainment System',
  emulateur: 'retroarch',
  coeur: 'Snes9x',
  famille: 'xbox',
  personnalise: false,
  clavier: null,
  raccourcis: { combinaison: 'Select + R1', bouton_xbox: true, touche: 'Pause', etats: true },
};

afterEach(() => {
  cleanup();
  document.body.innerHTML = '';
});

/** Le bouton du dessin allumé (son groupe porte la classe « allume »), ou `null`. */
const allumes = (c: HTMLElement) => c.querySelectorAll('svg g.allume').length;

describe('SchemaManette : le dessin suit la ligne choisie (lot 0.261.2)', () => {
  it('la marque data-choisi allume le bouton, sans aucun événement focus ; elle partie, il s’éteint', async () => {
    const bloquer = (ev: Event) => ev.stopImmediatePropagation();
    window.addEventListener('focus', bloquer, true);
    window.addEventListener('focusin', bloquer, true);
    try {
      const { container } = render(SchemaManette, { props: { infos: INFOS } });
      await tick();
      expect(allumes(container)).toBe(0);
      const ligneA = container.querySelector<HTMLElement>('[data-bouton="a"]')!;
      const ligneB = container.querySelector<HTMLElement>('[data-bouton="b"]')!;
      marquer(ligneA);
      await Promise.resolve();
      await tick();
      expect(allumes(container)).toBe(1);
      // La marque passe à une autre ligne : un seul bouton allumé, le nouveau.
      marquer(ligneB);
      await Promise.resolve();
      await tick();
      expect(allumes(container)).toBe(1);
      // La marque quitte les lignes (un autre bouton de la page) : éteint.
      const dehors = document.createElement('button');
      document.body.append(dehors);
      marquer(dehors);
      await Promise.resolve();
      await tick();
      expect(allumes(container)).toBe(0);
    } finally {
      window.removeEventListener('focus', bloquer, true);
      window.removeEventListener('focusin', bloquer, true);
    }
  });

  it('le focus dans les lignes (clavier, souris) allume aussi ; le démontage retire l’observateur', async () => {
    const { container, unmount } = render(SchemaManette, { props: { infos: INFOS } });
    await tick();
    container.querySelector<HTMLElement>('[data-bouton="x"]')!.focus();
    await tick();
    expect(allumes(container)).toBe(1);
    unmount();
    // Après le démontage, une marque posée ne fait rien (aucune erreur d'un observateur resté branché).
    const b = document.createElement('button');
    document.body.append(b);
    marquer(b);
    await Promise.resolve();
  });
});
