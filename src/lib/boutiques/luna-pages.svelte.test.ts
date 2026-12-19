// Lot LU1 : le bloc « 📦 Amazon Prime (Luna) » de 🛒 Boutiques (résumé, connexion, « 🎁 Voir les offres », retour du
// focus ; plus de « Prime Gaming », de « Récupérer » ni de case « tout seul »), la page du bureau et la sous-page de
// Taodbox (retour, B = Échap, connexion au bureau seulement).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureLuna, ListeLuna } from '$lib/api';

const { lire, gardee, connexion, goto } = vi.hoisted(() => ({
  lire: vi.fn<() => Promise<LectureLuna>>(),
  gardee: vi.fn<() => Promise<ListeLuna | null>>(),
  connexion: vi.fn<(b: string) => Promise<void>>(),
  goto: vi.fn(async (_: string) => {}),
}));
const connectes = $state({ prime: false });
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: { gratuitsLunaLire: () => lire(), gratuitsLunaGardee: () => gardee(), gratuitsConnexion: (b: string) => connexion(b) },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: {
    profilOuvert: { id: 'seb' },
    profil: {
      gratuits: {
        get connectes() {
          return connectes;
        },
      },
    },
  },
}));
vi.mock('$app/navigation', () => ({ goto: (a: string) => goto(a) }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: vi.fn() }));
vi.mock('$lib/taodbox/manette.svelte', () => ({ selectionner: (e: HTMLElement) => e.focus(), fenetreOuverte: () => false }));
vi.mock('$lib/boutiques/gratuits.svelte', () => ({ noterConnexion: vi.fn() }));
vi.mock('@tauri-apps/api/core', async (original) => ({ ...(await original<typeof import('@tauri-apps/api/core')>()), isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

import BlocAmazonLuna from '$lib/boutiques/BlocAmazonLuna.svelte';
import PageBureau from '../../routes/boutiques/luna/+page.svelte';
import PageTaodbox from '../../routes/taodbox/luna/+page.svelte';
import { luna, reprendreRetourLuna, retenirRetourLuna } from '$lib/boutiques/luna.svelte';

const LISTE: ListeLuna = {
  lu_le: 1_797_000_000,
  prime: true,
  offres: ['A', 'B', 'C'].map((titre) => ({ titre, image: null, boutique: 'amazon' as const, etat: 'a_recuperer' as const, lien: null, date_limite: null })),
};

async function attendre() {
  for (let i = 0; i < 6; i++) {
    await tick();
    await Promise.resolve();
  }
}

beforeEach(() => {
  luna.profil = null;
  luna.liste = null;
  luna.etat = 'inconnu';
  connectes.prime = false;
  gardee.mockReset().mockResolvedValue(LISTE);
  lire.mockReset().mockResolvedValue({ etat: 'deconnecte', connecte: false, liste: null });
  connexion.mockReset().mockResolvedValue();
  goto.mockClear();
  reprendreRetourLuna('bureau');
  reprendreRetourLuna('taodbox');
  Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => true });
});
afterEach(() => cleanup());

describe('le bloc Amazon Prime (Luna) de 🛒 Boutiques', () => {
  it('le titre, le résumé de la liste gardée, « 🔑 Se connecter » et « 🎁 Voir les offres » ; rien de l’ancien bloc', async () => {
    const { container } = render(BlocAmazonLuna);
    await attendre();
    expect(screen.getByRole('heading', { name: '📦 Amazon Prime (Luna)' })).toBeTruthy();
    expect(container.querySelector('[data-resume-luna]')!.textContent).toMatch(/^3 jeux à récupérer · lu le /);
    expect(lire).not.toHaveBeenCalled();
    expect(container.textContent).not.toContain('Prime Gaming');
    expect(container.textContent).not.toContain('code GOG');
    expect(container.querySelector('input[type="checkbox"]')).toBeNull();
    expect(screen.queryByRole('button', { name: /Récupérer/ })).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '🔑 Se connecter' }));
    expect(connexion).toHaveBeenCalledWith('prime');
    await fireEvent.click(screen.getByRole('button', { name: '🎁 Voir les offres' }));
    expect(goto).toHaveBeenCalledWith('/boutiques/luna');
  });

  it('connecté : « ✅ Connecté » et « Changer de compte »', async () => {
    connectes.prime = true;
    render(BlocAmazonLuna);
    await attendre();
    expect(screen.getByText('✅ Connecté')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Changer de compte' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: '🔑 Se connecter' })).toBeNull();
  });

  it('pendant une lecture : le résumé le dit', async () => {
    const { container } = render(BlocAmazonLuna);
    await attendre();
    luna.etat = 'lecture';
    await attendre();
    expect(container.querySelector('[data-resume-luna]')!.textContent).toMatch(/^⏳ Lecture des offres en cours… \(3 jeux à récupérer à la dernière lecture\)$/);
  });

  it('pas encore lue : le résumé le dit', async () => {
    gardee.mockResolvedValue(null);
    const { container } = render(BlocAmazonLuna);
    await attendre();
    expect(container.querySelector('[data-resume-luna]')!.textContent).toBe('Les offres n’ont pas encore été lues sur ce profil.');
  });

  it('au retour de la page des offres, le focus revient sur « 🎁 Voir les offres »', async () => {
    retenirRetourLuna('bureau');
    render(BlocAmazonLuna);
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: '🎁 Voir les offres' }));
  });
});

describe('la page des offres au bureau', () => {
  it('« ← Retour aux boutiques » ramène à 🛒 Boutiques, le retour du focus retenu ; la connexion y est proposée', async () => {
    render(PageBureau);
    await attendre();
    expect(screen.getByRole('heading', { name: '📦 Amazon Prime (Luna)' })).toBeTruthy();
    expect(screen.getByRole('button', { name: '🔑 Se connecter' })).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '← Retour aux boutiques' }));
    expect(goto).toHaveBeenCalledWith('/boutiques');
    expect(reprendreRetourLuna('bureau')).toBe(true);
  });

  it('Échap ramène aussi à 🛒 Boutiques, le focus retenu pour « 🎁 Voir les offres »', async () => {
    render(PageBureau);
    await attendre();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(goto).toHaveBeenCalledWith('/boutiques');
    expect(reprendreRetourLuna('bureau')).toBe(true);
  });
});

describe('la sous-page de Taodbox', () => {
  it('la connexion se fait au bureau (dit, sans bouton) ; B (Échap) revient, le focus retenu pour la barre', async () => {
    const arriere = vi.spyOn(history, 'back').mockImplementation(() => {});
    const { container } = render(PageTaodbox);
    await attendre();
    expect(container.querySelector('.page-luna .offres-luna.canape')).not.toBeNull();
    // La liste gardée (lue plus tôt) reste affichée en dessous, avec sa date.
    expect(screen.getByRole('status').textContent).toMatch(/^🔑 Connecte-toi à Amazon depuis le bureau \(une seule fois\)\. La liste lue le .* reste affichée\.$/);
    expect(screen.getByRole('heading', { name: '🎁 À récupérer (3)' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: '🔑 Se connecter' })).toBeNull();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(arriere).toHaveBeenCalledTimes(1);
    expect(reprendreRetourLuna('taodbox')).toBe(true);
    await fireEvent.click(screen.getByRole('button', { name: '← Retour' }));
    expect(arriere).toHaveBeenCalledTimes(2);
    arriere.mockRestore();
  });
});
