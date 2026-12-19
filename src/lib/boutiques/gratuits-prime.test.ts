// Lot LU1 : le passage hebdomadaire d'Amazon Prime est NEUTRALISÉ à l'ouverture du profil (il relançait le script
// périmé de 0.36.0) ; le réglage `gratuits.prime` est gardé tel quel, jamais effacé. Les autres passages ne changent pas.
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { recuperer, reglages } = vi.hoisted(() => ({
  recuperer: vi.fn(async (_: string) => ({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 })),
  reglages: [] as [string, unknown][],
}));
const profil = {
  boutiquesPc: { possedes: '' },
  gratuits: { auto: false, derniere: 0, psplus: false, psplusDernier: 0, gog: true, gogDernier: 0, prime: true, primeDernier: 0, connectes: { epic: false, gog: false, prime: true, psplus: false } },
};
vi.mock('$lib/api', () => ({ api: { gratuitsRecuperer: (b: string) => recuperer(b), gratuitsListe: async () => [] } }));
vi.mock('$lib/etat.svelte', () => ({
  etat: { profil, pc: { firehouse: { simule: false } }, profilOuvert: { id: 'seb' } },
  reglerProfil: async (c: string, v: unknown) => void reglages.push([c, v]),
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: () => {} }));

const { gratuitsAuDemarrage } = await import('$lib/boutiques/gratuits.svelte');

beforeEach(() => {
  recuperer.mockClear();
  reglages.length = 0;
});

describe('gratuitsAuDemarrage (lot LU1)', () => {
  it('ne relance jamais l’ancien passage Prime, même coché ; le réglage reste coché', async () => {
    // Prime coché, jamais passé, connecté : le passage aurait dû partir ; seul celui de GOG part.
    profil.gratuits.primeDernier = 0;
    await gratuitsAuDemarrage();
    expect(recuperer.mock.calls.map((c) => c[0])).not.toContain('prime');
    expect(recuperer.mock.calls.map((c) => c[0])).toEqual(['gog']);
    expect(reglages.some(([c]) => c.startsWith('gratuits.prime'))).toBe(false);
    expect(profil.gratuits.prime).toBe(true);
  });
});
