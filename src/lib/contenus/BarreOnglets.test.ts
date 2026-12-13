// 🗂 MS2 (13/12) : la barre d'onglets commune (extraite de `ListeMods`), seule — le modèle ARIA au bureau (flèches en
// boucle, Début / Fin, seul l'onglet choisi reçoit Tab), la croix et A au canapé (aucune touche lue, aucun onglet retiré
// de la navigation), le panneau commandé par l'onglet choisi, l'allure « grande » de la barre du haut.
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import BarreOnglets from './BarreOnglets.svelte';

const onglets = [
  { cle: 'a', libelle: 'Alpha' },
  { cle: 'b', libelle: 'Bêta' },
  { cle: 'c', libelle: 'Gamma' },
];

afterEach(() => cleanup());

describe('la barre d’onglets commune', () => {
  it('au bureau : un tablist nommé, seul l’onglet choisi reçoit Tab, les flèches choisissent en boucle (Début / Fin aussi)', async () => {
    const choisir = vi.fn();
    render(BarreOnglets, { props: { onglets, choisi: 'a', etiquette: 'Sortes', canape: false, choisir } });
    expect(screen.getByRole('tablist', { name: 'Sortes' })).toBeTruthy();
    const t = screen.getAllByRole('tab');
    expect(t.map((x) => x.tabIndex)).toEqual([0, -1, -1]);
    expect(t.map((x) => x.getAttribute('data-onglet'))).toEqual(['a', 'b', 'c']);
    expect(t[0].getAttribute('aria-selected')).toBe('true');
    await fireEvent.keyDown(t[0], { key: 'ArrowLeft' });
    expect(choisir).toHaveBeenLastCalledWith('c');
    await fireEvent.keyDown(t[0], { key: 'ArrowRight' });
    expect(choisir).toHaveBeenLastCalledWith('b');
    await tick();
    await tick();
    expect(document.activeElement).toBe(t[1]);
    await fireEvent.keyDown(t[0], { key: 'End' });
    expect(choisir).toHaveBeenLastCalledWith('c');
    await fireEvent.keyDown(t[0], { key: 'Home' });
    expect(choisir).toHaveBeenLastCalledWith('a');
    // Une autre touche : rien.
    choisir.mockClear();
    await fireEvent.keyDown(t[0], { key: 'ArrowDown' });
    expect(choisir).not.toHaveBeenCalled();
    // Un clic choisit ; le focus seul ne choisit jamais (leçon 13/12).
    t[2].focus();
    expect(choisir).not.toHaveBeenCalled();
    await fireEvent.click(t[2]);
    expect(choisir).toHaveBeenLastCalledWith('c');
  });

  it('au canapé : aucun onglet retiré de la croix, les flèches ne sont pas lues (la croix navigue), un clic (A) choisit', async () => {
    const choisir = vi.fn();
    render(BarreOnglets, { props: { onglets, choisi: 'b', etiquette: 'Sortes', canape: true, choisir } });
    const t = screen.getAllByRole('tab');
    for (const x of t) expect(x.hasAttribute('tabindex')).toBe(false);
    await fireEvent.keyDown(t[1], { key: 'ArrowRight' });
    expect(choisir).not.toHaveBeenCalled();
    await fireEvent.click(t[0]);
    expect(choisir).toHaveBeenCalledWith('a');
  });

  it('la barre du haut : un autre attribut de clé, des identifiants, le panneau commandé par l’onglet choisi seulement, l’allure d’onglets', () => {
    render(BarreOnglets, {
      props: { onglets, choisi: 'b', etiquette: 'Mods de ce jeu', canape: false, choisir: () => {}, attribut: 'mode', prefixeId: 'haut', idPanneau: 'panneau', grande: true },
    });
    const t = screen.getAllByRole('tab');
    expect(t.map((x) => x.getAttribute('data-mode'))).toEqual(['a', 'b', 'c']);
    expect(t.map((x) => x.id)).toEqual(['haut-onglet-a', 'haut-onglet-b', 'haut-onglet-c']);
    expect(t.map((x) => x.getAttribute('aria-controls'))).toEqual([null, 'panneau', null]);
    expect(screen.getByRole('tablist').classList.contains('grande')).toBe(true);
    for (const x of t) expect(x.classList.contains('onglet')).toBe(true);
  });

  it('le libellé d’un onglet peut être calculé (son nombre)', () => {
    render(BarreOnglets, { props: { onglets, choisi: 'a', etiquette: 'Sortes', canape: false, choisir: () => {}, libelle: (o: { libelle: string }) => `${o.libelle} (2)` } });
    expect(screen.getAllByRole('tab').map((x) => x.textContent?.trim())).toEqual(['Alpha (2)', 'Bêta (2)', 'Gamma (2)']);
  });
});
