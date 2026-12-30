// Lot LU1 : le passage hebdomadaire d'Amazon Prime est NEUTRALISÉ à l'ouverture du profil (il relançait le script
// périmé de 0.36.0) ; le réglage `gratuits.prime` est gardé tel quel, jamais effacé. Les autres passages ne changent pas.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const { recuperer, reglages } = vi.hoisted(() => ({
  recuperer: vi.fn(async (_: string) => ({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 })),
  reglages: [] as [string, unknown][],
}));
const profil = {
  boutiquesPc: { possedes: '' },
  gratuits: { auto: false, derniere: 0, psplus: false, psplusDernier: 0, gog: true, gogDernier: 0, prime: true, primeDernier: 0, connectes: { epic: false, gog: false, prime: true, psplus: false }, essais: { epic: 0, psplus: 0, gog: 0 }, suspendus: { epic: false, psplus: false, gog: false } },
};
vi.mock('$lib/api', () => ({
  api: { gratuitsRecuperer: (b: string) => recuperer(b), gratuitsListe: async () => [], passageOccupe: async () => null,
    // 0.292.0 : un passage GOG programmé ne part que si Firehouse annonce un jeu offert GOG en cours.
    gratuitsOffres: async () => ({ offres: [{ boutique: 'gog', a_venir: false }], releve_le: null, recue_le: 0, echec: false, sources: {} }) },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: { profil, pc: { firehouse: { simule: false } }, profilOuvert: { id: 'seb' } },
  reglerProfil: async (c: string, v: unknown) => void reglages.push([c, v]),
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: () => {} }));

const { arreterMinuterieGratuits, demarrerMinuterieGratuits, tourMaintenant } = await import('$lib/boutiques/gratuits.svelte');

/** Lot LU2b-4a : l'ancien « à l'ouverture du profil » est le premier tour de la minuterie des passages. */
async function gratuitsAuDemarrage() {
  demarrerMinuterieGratuits('seb');
  await tourMaintenant();
  arreterMinuterieGratuits();
}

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

  it('lot LU2b-2 : l’ancienne clé `gratuits.prime` (et `primeDernier`) n’est relue NULLE PART dans le code', () => {
    // Elle pourrait déjà valoir oui : la récupération hebdomadaire (lot LU2b-4) aura une clé neuve (décision de Seb,
    // 22/12). Seules sa déclaration et sa valeur par défaut (reglages.ts) la nomment ; les commentaires ne comptent pas.
    const racine = resolve(process.cwd(), 'src');
    const fichiers: string[] = [];
    const parcourir = (d: string) => {
      for (const n of readdirSync(d, { withFileTypes: true })) {
        const p = join(d, n.name);
        if (n.isDirectory()) parcourir(p);
        else if (/\.(ts|svelte)$/.test(n.name) && !/\.test\.ts$/.test(n.name) && !p.endsWith(join('reglages', 'reglages.ts'))) fichiers.push(p);
      }
    };
    parcourir(racine);
    expect(fichiers.length).toBeGreaterThan(100);
    const fautifs = fichiers.filter((f) => {
      const code = readFileSync(f, 'utf8')
        .replace(/\/\*[\s\S]*?\*\//g, '')
        .replace(/<!--[\s\S]*?-->/g, '')
        .split('\n')
        .map((l) => l.replace(/(^|[^:])\/\/.*$/, '$1'))
        .join('\n');
      return /gratuits\??\.prime\b|primeDernier|\bg\??\.prime\b|'gratuits\.prime/.test(code);
    });
    expect(fautifs).toEqual([]);
    // La déclaration elle-même reste (le réglage n'est jamais effacé).
    expect(readFileSync(join(racine, 'lib', 'reglages', 'reglages.ts'), 'utf8')).toContain('primeDernier: number;');
  });
});
