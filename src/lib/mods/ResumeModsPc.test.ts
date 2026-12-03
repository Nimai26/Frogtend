// 🧩 M2a : le résumé des mods d'un jeu PC (fiche au bureau, « Réglages du jeu » au canapé) — « N mods posés par
// Frogtend · N anciens mods rangés », ce qui ne peut pas attendre, et « 🧩 Gérer les mods » qui ouvre la page.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { EtatVortex, ModVortex } from '$lib/api';

const simu = vi.hoisted(() => ({ possibles: true, poses: 2, vortex: null as EtatVortex | null, canape: false }));
const f = vi.hoisted(() => ({ goto: vi.fn(async (..._a: unknown[]) => {}), modsInstalles: vi.fn(), modsVortexEtat: vi.fn() }));
vi.mock('$app/navigation', () => ({ goto: (...a: unknown[]) => f.goto(...a) }));
vi.mock('$lib/api', () => ({
  api: {
    modsInstalles: (...a: unknown[]) => f.modsInstalles(...a),
    modsVortexEtat: (...a: unknown[]) => f.modsVortexEtat(...a),
  },
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ lancementImpossible: () => false, modsPcPossibles: () => simu.possibles }));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => simu.canape }));

import ResumeModsPc from './ResumeModsPc.svelte';
import { reprendreRetourMods, retenirRetourMods } from '$lib/contenus/pageMods';

Element.prototype.scrollIntoView = () => {};

const vm = (nom: string): ModVortex => ({ source: `${nom}-1`, nom, fichiers: 2 });
function vortex(x: Partial<EtatVortex> = {}): EtatVortex {
  return {
    present: false,
    refus: null,
    mods: [],
    fichiers: 0,
    octets: 0,
    retrait: null,
    retires: [],
    remis: [],
    diagnostic: { version: null, version_precedente: null, refus: [], plante: null, erreurs_scripts: 0, outil_scripts: null },
    en_cause: [],
    verrou: null,
    ...x,
  };
}
async function attendre() {
  for (let i = 0; i < 8; i++) {
    await tick();
    await Promise.resolve();
  }
}

beforeEach(() => {
  simu.possibles = true;
  simu.poses = 2;
  simu.vortex = null;
  simu.canape = false;
  f.goto.mockClear();
  reprendreRetourMods(0);
  f.modsInstalles.mockReset().mockImplementation(async () => Array.from({ length: simu.poses }, (_, i) => ({ cle: `m${i}` })));
  f.modsVortexEtat.mockReset().mockImplementation(async () => simu.vortex);
});
afterEach(cleanup);

describe('le résumé des mods d’un jeu PC', () => {
  it('un résumé et « Gérer les mods », qui ouvre la page du jeu (bureau)', async () => {
    simu.vortex = vortex({ retires: [vm('A'), vm('B')] });
    render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    expect(screen.getByText('2 mods posés par Frogtend · 2 anciens mods rangés')).toBeTruthy();
    // Jamais la longue liste ni le bilan du retrait dans la bande.
    expect(screen.queryByRole('list')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '🧩 Gérer les mods' }));
    expect(f.goto).toHaveBeenCalledWith('/mods?jeu=5&titre=Un%20jeu&sorte=pc');
  });

  it('au canapé : la page des mods sous /taodbox', async () => {
    simu.canape = true;
    render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '🧩 Gérer les mods' }));
    expect(f.goto).toHaveBeenCalledWith('/taodbox/mods?jeu=5&titre=Un%20jeu&sorte=pc');
  });

  it('ce qui ne peut pas attendre est dit (un retrait interrompu)', async () => {
    simu.vortex = vortex({ retires: [vm('A')], retrait: { en_cours: true, faits: 1, total: 4, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } });
    render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    expect(screen.getByText('⚠ Le retrait des mods de Vortex a été interrompu.')).toBeTruthy();
  });

  it('une boutique pas encore acceptée : seulement s’il y a d’anciens mods de Vortex, sans lire les mods posés', async () => {
    simu.possibles = false;
    const { unmount } = render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    expect(screen.queryByRole('button', { name: '🧩 Gérer les mods' })).toBeNull();
    expect(f.modsInstalles).not.toHaveBeenCalled();
    unmount();
    simu.vortex = vortex({ remis: [vm('A')] });
    render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    expect(screen.getByText('Aucun mod posé par Frogtend · 1 ancien mod remis dans le jeu')).toBeTruthy();
  });

  it('au retour de la page des mods, le focus revient sur « Gérer les mods » (une seule fois)', async () => {
    retenirRetourMods(5);
    render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: '🧩 Gérer les mods' }));
  });

  it('les mods posés illisibles : dit, le bouton reste', async () => {
    f.modsInstalles.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'x' }));
    render(ResumeModsPc, { id: 5, titre: 'Un jeu' });
    await attendre();
    expect(screen.getByText('les mods posés n’ont pas pu être lus')).toBeTruthy();
    expect(screen.getByRole('button', { name: '🧩 Gérer les mods' })).toBeTruthy();
  });
});
