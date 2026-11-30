// 🕹 SV4 : l'état du jeu d'un serveur, relu par clé et par profil (une réponse ancienne n'écrase jamais une récente).
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { etatJeuSv } = vi.hoisted(() => ({ etatJeuSv: vi.fn<(profil: string, cle: string) => Promise<string>>() }));
vi.mock('$lib/api', () => ({
  api: { serveurEtatJeu: (p: string, c: string) => etatJeuSv(p, c) },
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ confirmer: vi.fn(), informer: vi.fn(), rejoindre: vi.fn(), toast: vi.fn() }));
vi.mock('$lib/boutiques/jeu-boutique', () => ({ messageInstallationCanape: () => '' }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ jouer: vi.fn(), lancementImpossible: () => false }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ rechargerJeuxDuPc: vi.fn() }));

import { etatJeu, etatsJeu, relireEtatJeu } from './jouer.svelte';

/** Une promesse qu'on résout quand on veut. */
function enAttente<T>() {
  let resoudre!: (v: T) => void;
  let rejeter!: (e: unknown) => void;
  const p = new Promise<T>((r, j) => {
    resoudre = r;
    rejeter = j;
  });
  return { p, resoudre, rejeter };
}

beforeEach(() => {
  etatJeuSv.mockReset();
  for (const k of Object.keys(etatsJeu)) delete etatsJeu[k];
});

describe('relireEtatJeu', () => {
  it('garde l’état lu pour CE profil seulement', async () => {
    etatJeuSv.mockResolvedValue('pret');
    await relireEtatJeu('p1', 'palworld');
    expect(etatJeu('palworld', 'p1')).toBe('pret');
    expect(etatJeu('palworld', 'p2')).toBeNull();
    expect(etatJeu('palworld', null)).toBeNull();
    expect(etatJeu('autre', 'p1')).toBeNull();
  });

  it('deux relectures croisées : la plus récente gagne, même si l’ancienne répond après', async () => {
    const ancienne = enAttente<string>();
    const recente = enAttente<string>();
    etatJeuSv.mockReturnValueOnce(ancienne.p).mockReturnValueOnce(recente.p);
    const a = relireEtatJeu('p1', 'palworld');
    const b = relireEtatJeu('p1', 'palworld');
    recente.resoudre('pret');
    await b;
    ancienne.resoudre('en_telechargement');
    await a;
    expect(etatJeu('palworld', 'p1')).toBe('pret');
  });

  it('un refus du cœur efface l’état ; une panne le garde', async () => {
    etatJeuSv.mockResolvedValue('pret');
    await relireEtatJeu('p1', 'palworld');
    etatJeuSv.mockRejectedValueOnce({ sorte: 'disque', motif: 'arrêtée' });
    await relireEtatJeu('p1', 'palworld');
    expect(etatJeu('palworld', 'p1')).toBe('pret');
    etatJeuSv.mockRejectedValueOnce({ sorte: 'refus', motif: 'plus de recette' });
    await relireEtatJeu('p1', 'palworld');
    expect(etatJeu('palworld', 'p1')).toBeNull();
  });
});
