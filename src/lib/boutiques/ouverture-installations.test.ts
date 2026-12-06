// Seb 05/12 : par le chemin RÉEL (bouton « ⬇ Installer » et double-clic → ouvrirParLaBoutique → ouvrirJeuDeBoutique),
// une installation Epic ou Steam ouverte dans le lanceur est SUIVIE ; une carte déjà en cours d'installation ramène le
// lanceur (« voir »), jamais une 2e installation.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { JeuResume } from '$lib/api';

vi.mock('./installer-gog.svelte', () => ({ installerGog: vi.fn(async () => true) }));
const api = {
  boutiqueOuvrir: vi.fn(async (..._a: unknown[]) => {}),
  steamOuvrir: vi.fn(async (..._a: unknown[]) => {}),
  installationsBoutiquesSuivre: vi.fn(async (..._a: unknown[]) => {}),
  gogAvertissementInstallation: vi.fn(async () => null),
};
vi.mock('$lib/api', async (original) => ({ ...(await original<typeof import('$lib/api')>()), api }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ rechargerJeuxDuPc: async () => {}, suivreTelechargements: () => {} }));
vi.mock('$lib/ludotheque/ludotheque.svelte', () => ({ rechargerListe: async () => {}, rechargerPlateformes: async () => {} }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ partie: { enJeu: null } }));
const toast = vi.fn();
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a), choisir: vi.fn(), confirmer: vi.fn(async () => true) }));

const { ouvrirParLaBoutique } = await import('./boutiques-pc.svelte');
const { appliquer, installBoutiques } = await import('./installations-boutiques.svelte');

const carte = (o: Partial<JeuResume>): JeuResume => ({ id: -5, titre: 'Skyrim', plateforme: 'Windows', source: 'epic', boutique: 'epic', cle_boutique: 'epic_Flour', installe: false, ...o }) as JeuResume;

describe('« ⬇ Installer » un jeu Epic ou Steam', () => {
  beforeEach(() => {
    [api.boutiqueOuvrir, api.steamOuvrir, api.installationsBoutiquesSuivre, toast].forEach((f) => f.mockClear());
    appliquer({ en_cours: [], finies: [] });
    installBoutiques.finissant = {};
  });

  it('Epic : l’installation s’ouvre dans le lanceur, puis elle est suivie', async () => {
    await ouvrirParLaBoutique(carte({}));
    expect(api.boutiqueOuvrir).toHaveBeenCalledWith('epic', 'epic_Flour', 'installer');
    expect(api.installationsBoutiquesSuivre).toHaveBeenCalledWith('epic', 'epic_Flour', 'Skyrim');
  });

  it('Steam : de même, par son appid', async () => {
    await ouvrirParLaBoutique(carte({ source: 'steam', boutique: 'steam', cle_boutique: '620', titre: 'Portal 2' }));
    expect(api.steamOuvrir).toHaveBeenCalledWith('620', 'installer');
    expect(api.installationsBoutiquesSuivre).toHaveBeenCalledWith('steam', '620', 'Portal 2');
  });

  it('▶ Jouer et les autres boutiques ne sont jamais suivis', async () => {
    await ouvrirParLaBoutique(carte({ installe: true }));
    await ouvrirParLaBoutique(carte({ source: 'uplay', boutique: 'uplay', cle_boutique: 'uplay_46' }));
    expect(api.installationsBoutiquesSuivre).not.toHaveBeenCalled();
  });

  it('une carte déjà en cours d’installation : « voir » dans le lanceur, jamais une 2e installation', async () => {
    appliquer({ en_cours: [{ boutique: 'epic', cle: 'Flour', titre: 'Skyrim', fait: 1, total: 2, pourcent: 50, estimation: true, arret: false, sans_pourcentage: false, attente: false }], finies: [] });
    await ouvrirParLaBoutique(carte({}));
    expect(api.boutiqueOuvrir).toHaveBeenCalledTimes(1);
    expect(api.boutiqueOuvrir).toHaveBeenCalledWith('epic', 'Flour', 'voir');
    expect(api.installationsBoutiquesSuivre).not.toHaveBeenCalled();
  });

  it('un 2e clic juste après le 1er (le lanceur n’a encore rien commencé) : « voir », jamais une 2e installation', async () => {
    await ouvrirParLaBoutique(carte({}));
    await ouvrirParLaBoutique(carte({}));
    expect(api.boutiqueOuvrir.mock.calls).toEqual([
      ['epic', 'epic_Flour', 'installer'],
      ['epic', 'Flour', 'voir'],
    ]);
    await ouvrirParLaBoutique(carte({ source: 'steam', boutique: 'steam', cle_boutique: '620', titre: 'Portal 2' }));
    await ouvrirParLaBoutique(carte({ source: 'steam', boutique: 'steam', cle_boutique: '620', titre: 'Portal 2' }));
    expect(api.steamOuvrir).toHaveBeenCalledTimes(1);
    expect(api.boutiqueOuvrir).toHaveBeenLastCalledWith('steam', '620', 'voir');
  });

  it('une installation finie en cours de relecture : rien ne s’ouvre', async () => {
    appliquer({ en_cours: [], finies: [{ boutique: 'epic', cle: 'Flour', titre: 'Skyrim' }] });
    await ouvrirParLaBoutique(carte({}));
    expect(api.boutiqueOuvrir).not.toHaveBeenCalled();
  });

  it('un suivi qui ne démarre pas ne fait pas croire à un échec de l’installation', async () => {
    api.installationsBoutiquesSuivre.mockRejectedValueOnce(new Error('cœur absent'));
    await ouvrirParLaBoutique(carte({}));
    expect(toast).not.toHaveBeenCalled();
  });
});
