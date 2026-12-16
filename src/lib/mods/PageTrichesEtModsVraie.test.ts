// 🎯 TM1 (revue interface) : la VRAIE page Triches embarquée dans la coquille « 🎯 Triches et mods » — elle n'a plus
// d'écouteur d'Échap à elle : un seul appui = un seul retour (jamais deux `history.back()`), y compris quand un autre
// contenu (les mods d'un jeu Switch, factices ici) est monté à côté. Aucune vraie requête : l'API est simulée.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';

const simu = vi.hoisted(() => ({
  partie: { enJeu: null as number | null },
  // TM2 : un jeu PC où Frogtend pose des mods (la coquille montre alors le bandeau anti-triche).
  possibles: false,
  /** Les lectures du trainer (revue TM2 : relu au retour sur l'onglet). */
  lecturesTrainer: 0,
  tele: { charge: true, jeux: {} as Record<number, unknown> },
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn(async () => {}), replaceState: vi.fn() }));
vi.mock('$lib/api', async (orig) => {
  const vrai = await orig<typeof import('$lib/api')>();
  // Toute lecture répond « rien » ; les triches du jeu : une liste vide (la page dit « rien pour ce jeu »).
  const api = new Proxy(
    {},
    {
      get: (_c, nom) => {
        if (nom === 'jeuTriches')
          return async () => ({ codes: [], cheat_engine: [], mods: [], maj_le: null, page_mods: null, en_ligne: { online: 'false', anticheat: 'BattlEye', source: 'pcgamingwiki' } });
        if (nom === 'modsRisque') return async () => ({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: 'Ce jeu a un anti-triche (BattlEye) : à réserver au jeu hors ligne.' });
        if (nom === 'emulateursInstalles' || nom === 'cheatengineTablesPosees') return async () => [];
        if (nom === 'cheatengineSansSauvegardeLu') return async () => false;
        if (nom === 'trainerEtat')
          return async () => {
            simu.lecturesTrainer++;
            return { etat: 'aucun', outil: null, touches: [], avertissements: [], anti_triche: [], gestes: [] };
          };
        return async () => null;
      },
    },
  );
  return { ...vrai, api };
});
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' }, profil: {}, pc: { emulateurs: [], emulateursJeux: {} } } }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({
  partie: simu.partie,
  modsPcPossibles: () => simu.possibles,
  restesModsPc: async () => false,
  jeuPcSansEmulateur: () => simu.possibles,
  lancementImpossible: () => false,
  jouer: vi.fn(),
  tablesCePossibles: () => false,
}));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu.tele }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ confirmer: vi.fn(async () => false), toast: vi.fn(), informer: vi.fn(async () => {}) }));
vi.mock('$lib/emulateurs/outils.svelte', () => ({ proposerOutils: vi.fn(async () => {}) }));
vi.mock('$lib/emulateurs/assistant.svelte', () => ({ installerParFirehouse: vi.fn(async () => null) }));
vi.mock('./cheatengine', () => ({
  brancherCheatEngine: vi.fn(),
  messageBranchement: () => '',
  ouvrirTable: vi.fn(),
  poserTable: vi.fn(),
  redemanderSansSauvegarde: vi.fn(async () => false),
}));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: vi.fn(async () => true) }));
vi.mock('./PageModsPc.svelte', async () => ({ default: (await import('./essaisPageModsPc.svelte')).default }));
vi.mock('$lib/contenus/PageMods.svelte', async () => ({ default: (await import('$lib/contenus/essaisPageMods.svelte')).default }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/triches?jeu=12'), state: {} }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageTrichesEtMods from './PageTrichesEtMods.svelte';
import { appliquer } from '$lib/taodbox/manette.svelte';

const retour = vi.spyOn(history, 'back').mockImplementation(() => {});
Element.prototype.scrollIntoView = () => {};

async function attendre() {
  for (let i = 0; i < 10; i++) {
    await tick();
    await Promise.resolve();
  }
}

beforeEach(() => {
  retour.mockClear();
  simu.tele.jeux = {};
  simu.possibles = false;
});
afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute('data-taodbox');
});

describe('la vraie page Triches dans la coquille', () => {
  it('un jeu émulé (Triches seul) : pas de second titre ni de second « ← Retour » ; un Échap = un seul retour', async () => {
    simu.tele.jeux = { 12: { titre: 'Mario', plateforme: 'Super Nintendo', installation: { dossier: 'X' } } };
    adresse.url = new URL('http://localhost/triches?jeu=12');
    render(PageTrichesEtMods);
    await attendre();
    expect(screen.getAllByRole('heading', { level: 1 }).map((h) => h.textContent)).toEqual(['🎯 Triches et mods — Mario']);
    expect(screen.getAllByRole('button', { name: '← Retour' })).toHaveLength(1);
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(retour).toHaveBeenCalledTimes(1);
  });

  it('au canapé, un jeu Switch : Mods puis Triches montés — B (la manette) = un seul retour', async () => {
    simu.tele.jeux = { 12: { titre: 'Zelda', plateforme: 'Nintendo Switch', installation: { dossier: 'X' } } };
    adresse.url = new URL('http://localhost/taodbox/triches?jeu=12');
    document.documentElement.setAttribute('data-taodbox', '');
    render(PageTrichesEtMods);
    await attendre();
    appliquer('suivant');
    await attendre();
    expect(screen.getByRole('tab', { name: '🎯 Triches' }).getAttribute('aria-selected')).toBe('true');
    // Les mods restent montés (cachés) à côté de la vraie page Triches.
    expect(document.querySelector('[aria-label="Mods Switch factices"]')?.closest('[hidden]')).toBeTruthy();
    appliquer('retour');
    await attendre();
    expect(retour).toHaveBeenCalledTimes(1);
  });

  it('TM2 : un jeu PC à anti-triche — le bandeau de la coquille, UNE fois (Triches ne répète pas son étiquette)', async () => {
    simu.possibles = true;
    simu.tele.jeux = { 12: { titre: 'Un jeu', plateforme: 'Windows', installation: { dossier: 'X' } } };
    adresse.url = new URL('http://localhost/triches?jeu=12&onglet=triches');
    render(PageTrichesEtMods);
    await attendre();
    expect(screen.getByRole('tab', { name: '🎯 Triches' }).getAttribute('aria-selected')).toBe('true');
    expect(screen.getAllByText(/BattlEye/)).toHaveLength(1);
    expect(document.querySelector('[data-anti-triche]')).toBeNull();
    // Les sections d'un jeu PC, sans « Codes de triche » ni « Mods ».
    expect([...document.querySelectorAll<HTMLElement>('[data-section]')].map((x) => x.dataset.section)).toEqual(['tables', 'cheatengine']);
  });

  it('revue TM2 : la vraie page Triches, cachée sur un autre onglet puis remontrée — son trainer relu au retour seulement', async () => {
    simu.possibles = true;
    simu.lecturesTrainer = 0;
    simu.tele.jeux = { 12: { titre: 'Un jeu', plateforme: 'Windows', installation: { dossier: 'X' } } };
    adresse.url = new URL('http://localhost/triches?jeu=12&onglet=triches');
    render(PageTrichesEtMods);
    await attendre();
    expect(simu.lecturesTrainer).toBe(1);
    await fireEvent.click(screen.getByRole('tab', { name: '🧩 Installés' }));
    await attendre();
    expect(simu.lecturesTrainer).toBe(1);
    await fireEvent.click(screen.getByRole('tab', { name: '🎯 Triches' }));
    await attendre();
    expect(simu.lecturesTrainer).toBe(2);
  });
});
