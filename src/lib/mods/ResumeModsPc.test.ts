// 🧩 M2a : le résumé des mods d'un jeu PC (fiche au bureau, « Réglages du jeu » au canapé) — « N mods posés par
// Frogtend · N anciens mods rangés », ce qui ne peut pas attendre (TM1, 16/12 : plus de bouton, la page s'ouvre par
// « 🎯 Triches et mods »).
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
  f.modsInstalles.mockReset().mockImplementation(async () => Array.from({ length: simu.poses }, (_, i) => ({ cle: `m${i}` })));
  f.modsVortexEtat.mockReset().mockImplementation(async () => simu.vortex);
});
afterEach(cleanup);

describe('le résumé des mods d’un jeu PC', () => {
  it('un résumé en texte seul (TM1 : la page s’ouvre par « 🎯 Triches et mods », le bouton du panneau ou des Réglages du jeu)', async () => {
    simu.vortex = vortex({ retires: [vm('A'), vm('B')] });
    render(ResumeModsPc, { id: 5 });
    await attendre();
    expect(screen.getByText('2 mods posés par Frogtend · 2 anciens mods rangés')).toBeTruthy();
    // Jamais la longue liste ni le bilan du retrait dans la bande ; plus aucun bouton.
    expect(screen.queryByRole('list')).toBeNull();
    expect(screen.queryAllByRole('button')).toHaveLength(0);
    expect(f.goto).not.toHaveBeenCalled();
  });

  it('ce qui ne peut pas attendre est dit (un retrait interrompu)', async () => {
    simu.vortex = vortex({ retires: [vm('A')], retrait: { en_cours: true, faits: 1, total: 4, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } });
    render(ResumeModsPc, { id: 5 });
    await attendre();
    expect(screen.getByText('⚠ Le retrait des mods de Vortex a été interrompu.')).toBeTruthy();
  });

  it('une boutique pas encore acceptée : seulement s’il y a d’anciens mods de Vortex, sans lire les mods posés', async () => {
    simu.possibles = false;
    const { unmount } = render(ResumeModsPc, { id: 5 });
    await attendre();
    expect(screen.queryByText(/Mods :/)).toBeNull();
    expect(f.modsInstalles).not.toHaveBeenCalled();
    unmount();
    simu.vortex = vortex({ remis: [vm('A')] });
    render(ResumeModsPc, { id: 5 });
    await attendre();
    expect(screen.getByText('Aucun mod posé par Frogtend · 1 ancien mod remis dans le jeu')).toBeTruthy();
  });

  it('les mods posés illisibles : dit', async () => {
    f.modsInstalles.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'x' }));
    render(ResumeModsPc, { id: 5 });
    await attendre();
    expect(screen.getByText('les mods posés n’ont pas pu être lus')).toBeTruthy();
  });
});
