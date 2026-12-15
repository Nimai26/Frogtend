// Lot LO (Seb, 15/12, « prévenir seulement, partout ») : les questions des actions sur les anciens mods de Vortex
// disent en UNE ligne ℹ que le lanceur de la boutique du jeu est ouvert (« pendant le retrait », « pendant la remise en
// état ») ; jamais lu pour un jeu sans boutique ; une lecture en échec : la question sans la ligne.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { EtatVortex, ModVortex } from '$lib/api';

const f = vi.hoisted(() => ({
  confirmer: vi.fn(async (..._a: unknown[]) => false),
  lanceur: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'Steam'),
}));
const simu = vi.hoisted(() => ({ jeux: {} as Record<number, unknown> }));

vi.mock('$lib/api', async (orig) => ({ ...(await orig<object>()), api: { lanceurDuJeuOuvert: (...a: unknown[]) => f.lanceur(...a) } }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ confirmer: (...a: unknown[]) => f.confirmer(...a), toast: vi.fn() }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: vi.fn() }));
vi.mock('./progres.svelte', () => ({ avecProgres: vi.fn() }));

import { actionRemettre, actionRetirer, actionRetirerMod, actionToutRanger, actionToutRemettre } from './actionsVortex';

const mod: ModVortex = { nom: 'ArchiveXL', source: 'a-1', fichiers: 2 };
const etat: EtatVortex = {
  present: true,
  refus: null,
  mods: [mod],
  fichiers: 2,
  octets: 1024,
  retrait: null,
  retires: [mod],
  remis: [],
  diagnostic: { version: null, version_precedente: null, refus: [], plante: null, erreurs_scripts: 0, outil_scripts: null },
  en_cause: [],
  verrou: null,
};
const message = () => (f.confirmer.mock.calls.at(-1)![1] as { message: string }).message;
const RETRAIT = 'ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant le retrait.';
const REMISE = 'ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant la remise en état.';

beforeEach(() => {
  simu.jeux = { 7: { id: 7, installation: { dossier: 'D:/Jeu', boutique: { source: 'steam', cle: '1' } } }, 8: { id: 8, installation: { dossier: 'D:/Jeu', boutique: null } } };
  f.confirmer.mockClear();
  f.lanceur.mockReset();
  f.lanceur.mockImplementation(async () => 'Steam');
});

describe('lot LO : le lanceur ouvert dans les questions de Vortex', () => {
  it('retirer, ranger : « pendant le retrait » ; remettre : « pendant la remise en état » — en dernière ligne', async () => {
    for (const a of [actionRetirer(7, etat), actionRetirerMod(7, mod), actionToutRanger(7, [mod])]) {
      await a.demander();
      expect(message().split('\n\n').at(-1)).toBe(RETRAIT);
    }
    for (const a of [actionRemettre(7, mod, null), actionToutRemettre(7, etat)]) {
      await a.demander();
      expect(message().split('\n\n').at(-1)).toBe(REMISE);
    }
    expect(f.lanceur).toHaveBeenCalledWith(7);
  });

  it('un jeu sans boutique : pas lu ; lanceur fermé ou lecture en échec : la question sans la ligne', async () => {
    await actionRetirer(8, etat).demander();
    expect(f.lanceur).not.toHaveBeenCalled();
    expect(message()).not.toContain('est ouvert');
    f.lanceur.mockImplementation(async () => null);
    await actionRemettre(7, mod, null).demander();
    expect(message()).not.toContain('est ouvert');
    f.lanceur.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'x' }));
    await actionRetirerMod(7, mod).demander();
    expect(message()).not.toContain('est ouvert');
    expect(f.confirmer).toHaveBeenCalledTimes(3);
  });
});
