// Lot LU1 : la page des offres d'Amazon Prime (Luna), au bureau et au canapé — les trois sections et leur nombre, la
// section « déjà récupérés » repliée, le focus d'arrivée (« 🔄 Relire » pendant la lecture, puis la première carte à
// récupérer), les boutons de LU2 en aria-disabled (focalisables, « bientôt »), la ligne d'état de chaque cas, la
// connexion au bureau seulement, et les vignettes réduites.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureLuna, ListeLuna, OffreLuna } from '$lib/api';

const { lire, gardee, connexion, toast, selectionner } = vi.hoisted(() => ({
  lire: vi.fn<() => Promise<LectureLuna>>(),
  gardee: vi.fn<() => Promise<ListeLuna | null>>(),
  connexion: vi.fn<(b: string) => Promise<void>>(),
  toast: vi.fn(),
  selectionner: vi.fn((e: HTMLElement) => e.focus()),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: { gratuitsLunaLire: () => lire(), gratuitsLunaGardee: () => gardee(), gratuitsConnexion: (b: string) => connexion(b) },
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a) }));
vi.mock('$lib/taodbox/manette.svelte', () => ({ selectionner: (e: HTMLElement) => selectionner(e), fenetreOuverte: () => false }));
vi.mock('$lib/boutiques/gratuits.svelte', () => ({ noterConnexion: vi.fn() }));
vi.mock('@tauri-apps/api/core', async (original) => ({ ...(await original<typeof import('@tauri-apps/api/core')>()), isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

import OffresLuna from './OffresLuna.svelte';
import { luna } from '$lib/boutiques/luna.svelte';

const IMAGE = 'https://m.media-amazon.com/images/I/71BlCQMmcSL._FMwebp_.jpg';
const o = (titre: string, etat: OffreLuna['etat'], autre: Partial<OffreLuna> = {}): OffreLuna => ({ titre, image: null, boutique: 'amazon', etat, lien: null, date_limite: null, ...autre });
const LISTE: ListeLuna = {
  lu_le: 1_797_000_000,
  prime: true,
  offres: [
    o('Sans date', 'a_recuperer', { boutique: 'epic' }),
    o('Bientôt fini', 'a_recuperer', { image: IMAGE, date_limite: '2027-01-20' }),
    o('Un titre vraiment très long qui ne tient pas sur la carte', 'a_recuperer', { boutique: 'gog' }),
    o('Douteux', 'inconnu', { boutique: 'legacy' }),
    o('Nuage', 'jouer', { boutique: 'luna' }),
    o('Pris', 'recupere', { boutique: 'gog' }),
  ],
};

/** Une lecture qui ne finit que quand le test le dit. */
function lectureEnAttente() {
  let fin!: (r: LectureLuna) => void;
  lire.mockReturnValue(new Promise((ok) => (fin = ok)));
  return (r: LectureLuna) => fin(r);
}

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
  luna.motif = null;
  lire.mockReset();
  gardee.mockReset().mockResolvedValue(null);
  connexion.mockReset().mockResolvedValue();
  toast.mockReset();
  selectionner.mockClear();
  Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => true });
});
afterEach(() => cleanup());

describe('OffresLuna — au bureau', () => {
  it('pendant la lecture : la ligne d’état, la barre, et le focus sur « 🔄 Relire » (aria-disabled)', async () => {
    lectureEnAttente();
    const { container } = render(OffresLuna);
    await attendre();
    const statut = screen.getByRole('status');
    expect(statut.textContent).toBe('⏳ Frogtend lit les offres sur Luna… (d’habitude moins d’une minute)');
    expect(screen.getAllByRole('status')).toHaveLength(1);
    expect(container.querySelector('.bar.indeterminee')).not.toBeNull();
    const relire = screen.getByRole('button', { name: '⏳ Lecture…' });
    expect(relire.getAttribute('aria-disabled')).toBe('true');
    expect(document.activeElement).toBe(relire);
  });

  it('la liste reçue : trois sections avec leur nombre, « déjà récupérés » repliée, le focus sur la première carte à récupérer', async () => {
    const fin = lectureEnAttente();
    const { container } = render(OffresLuna);
    await attendre();
    fin({ etat: 'lue', connecte: true, liste: LISTE });
    await attendre();
    expect(screen.getByRole('heading', { name: '🎁 À récupérer (4, dont 1 à vérifier)' })).toBeTruthy();
    expect(screen.getByRole('heading', { name: '☁ Offerts ce mois-ci, à jouer en nuage (1)' })).toBeTruthy();
    expect(screen.getByText('Le catalogue complet des jeux Luna en nuage arrivera dans une prochaine version.')).toBeTruthy();
    // « Déjà récupérés » : un BOUTON replié (aria-expanded), jamais <details> (la croix n'atteint pas <summary>).
    expect(container.querySelector('details, summary')).toBeNull();
    const deplier = screen.getByRole('button', { name: '✅ Déjà récupérés (1) ▾' });
    expect(deplier.getAttribute('aria-expanded')).toBe('false');
    expect(container.querySelector('#luna-recuperes-liste')!.hasAttribute('hidden')).toBe(true);
    expect(screen.queryByText('Pris')).toBeNull();
    await fireEvent.click(deplier);
    expect(deplier.getAttribute('aria-expanded')).toBe('true');
    expect(container.querySelector('#luna-recuperes-liste')!.hasAttribute('hidden')).toBe(false);
    expect(screen.getAllByText('Pris').length).toBeGreaterThan(0);
    await fireEvent.click(deplier);
    // La date limite la plus proche d'abord ; le focus sur son bouton.
    const premier = screen.getByRole('button', { name: 'Récupérer « Bientôt fini » (bientôt)' });
    expect(document.activeElement).toBe(premier);
    expect(container.querySelector('.carte .muted:last-of-type')).toBeTruthy();
    expect(screen.getByText('⏳ jusqu’au', { exact: false }).textContent).toContain('20');
    expect(screen.getByRole('status').textContent).toMatch(/^✅ Offres lues le /);
  });

  it('chaque carte : sa pastille de boutique en texte, son titre (ellipse), un élément focalisable ; la vignette réduite', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    const { container } = render(OffresLuna);
    await attendre();
    // « Déjà récupérés » dépliée : ses cartes aussi.
    await fireEvent.click(screen.getByRole('button', { name: /^✅ Déjà récupérés/ }));
    const cartes = [...container.querySelectorAll<HTMLElement>('.carte')];
    expect(cartes).toHaveLength(6);
    for (const c of cartes) {
      expect(c.querySelector('.tag')).not.toBeNull();
      const focalisable = c.matches('[tabindex="0"]') || !!c.querySelector('button');
      expect(focalisable).toBe(true);
      expect(c.querySelector('.nom')!.getAttribute('title')).toBe(c.querySelector('.nom')!.textContent);
    }
    expect([...container.querySelectorAll('.carte .tag:first-child')].map((t) => t.textContent)).toEqual(['Amazon', 'Epic', 'GOG', 'Legacy', '☁ Luna', 'GOG']);
    // Les vignettes de Luna sont en largeur : la carte est en 16/9 (jamais rognée en 2/3).
    expect(container.querySelector('.carte .image')).not.toBeNull();
    expect(container.querySelector('.carte img')!.getAttribute('src')).toBe(`http://boutique.localhost/image/${encodeURIComponent(IMAGE)}?largeur=400`);
    expect(screen.getByText('✅ Déjà récupéré')).toBeTruthy();
    expect(screen.getByText('État non reconnu').classList.contains('warn')).toBe(true);
  });

  it('une boutique pas sûre : AUCUNE pastille de boutique (jamais « Autre boutique »)', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: { ...LISTE, offres: [o('Abriss', 'a_recuperer', { boutique: 'inconnue' }), o('Jeu Epic', 'a_recuperer', { boutique: 'epic' })] } });
    const { container } = render(OffresLuna);
    await attendre();
    const [abriss, epic] = [...container.querySelectorAll<HTMLElement>('.carte')];
    expect(abriss.querySelector('.pastilles .tag')).toBeNull();
    expect(abriss.textContent).not.toContain('Autre boutique');
    expect(epic.querySelector('.pastilles .tag')!.textContent).toBe('Epic');
  });

  it('les boutons de LU2 : présents, aria-disabled, focalisables, et disent « bientôt »', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    render(OffresLuna);
    await attendre();
    const tout = screen.getByRole('button', { name: /Tout prendre/ });
    const recuperer = screen.getAllByRole('button', { name: /^Récupérer « / });
    expect(recuperer).toHaveLength(4);
    for (const b of [tout, ...recuperer]) {
      expect(b.getAttribute('aria-disabled')).toBe('true');
      expect(b.hasAttribute('disabled')).toBe(false);
    }
    await fireEvent.click(tout);
    expect(toast).toHaveBeenCalledWith(expect.stringContaining('Bientôt'));
  });

  it('sans carte à récupérer : le focus revient sur « 🔄 Relire »', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: { ...LISTE, offres: [o('Pris', 'recupere')] } });
    render(OffresLuna);
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: '🔄 Relire' }));
    expect(screen.getByText('Rien à récupérer pour l’instant.')).toBeTruthy();
  });

  it('non connecté : « 🔑 Se connecter » ouvre la connexion à Amazon', async () => {
    lire.mockResolvedValue({ etat: 'deconnecte', connecte: false, liste: null });
    render(OffresLuna);
    await attendre();
    expect(screen.getByRole('status').textContent).toContain('Tu n’es pas connecté à Amazon');
    await fireEvent.click(screen.getByRole('button', { name: '🔑 Se connecter' }));
    expect(connexion).toHaveBeenCalledWith('prime');
  });

  it('page changée, hors ligne, délai : la liste gardée reste affichée, avec sa date', async () => {
    for (const etat of ['page_changee', 'hors_ligne', 'delai'] as const) {
      luna.profil = null;
      luna.etat = 'inconnu';
      lire.mockResolvedValue({ etat, connecte: false, liste: LISTE });
      render(OffresLuna);
      await attendre();
      expect(screen.getByRole('status').textContent).toMatch(/La liste lue le .* reste affichée\./);
      expect(screen.getByRole('heading', { name: '🎁 À récupérer (4, dont 1 à vérifier)' })).toBeTruthy();
      expect(screen.queryByRole('button', { name: '🔑 Se connecter' })).toBeNull();
      cleanup();
    }
  });

  it('pas abonné à Prime : la ligne d’état le dit, et une phrase remplace la grille « À récupérer »', async () => {
    lire.mockResolvedValue({ etat: 'pas_prime', connecte: true, liste: { lu_le: 1, prime: false, offres: [] } });
    const { container } = render(OffresLuna);
    await attendre();
    expect(screen.getByRole('status').textContent).toBe('Ce compte Amazon n’est pas abonné à Prime : pas d’offre à récupérer.');
    const section = container.querySelector('section[aria-labelledby="luna-a-recuperer"]')!;
    expect(section.querySelector('.grille')).toBeNull();
    expect(section.textContent).toContain('réservés aux membres Prime');
    expect(section.textContent).not.toContain('Aucune liste lue');
  });

  it('une liste gardée de moins de 6 h : pas de lecture à l’ouverture ; « 🔄 Relire » force la lecture', async () => {
    gardee.mockResolvedValue({ ...LISTE, lu_le: Math.floor(Date.now() / 1000) - 3600 });
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    render(OffresLuna);
    await attendre();
    expect(lire).not.toHaveBeenCalled();
    expect(screen.getByRole('heading', { name: '🎁 À récupérer (4, dont 1 à vérifier)' })).toBeTruthy();
    // Le focus va sur la première carte à récupérer, comme après une lecture.
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Récupérer « Bientôt fini » (bientôt)' }));
    await fireEvent.click(screen.getByRole('button', { name: '🔄 Relire' }));
    await attendre();
    expect(lire).toHaveBeenCalledTimes(1);
  });

  it('une liste gardée de plus de 6 h : relue à l’ouverture', async () => {
    gardee.mockResolvedValue({ ...LISTE, lu_le: Math.floor(Date.now() / 1000) - 7 * 3600 });
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    render(OffresLuna);
    await attendre();
    expect(lire).toHaveBeenCalledTimes(1);
  });

  it('hors ligne avant même de lire : rien n’est demandé au cœur, la liste gardée s’affiche', async () => {
    Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => false });
    gardee.mockResolvedValue(LISTE);
    render(OffresLuna);
    await attendre();
    expect(lire).not.toHaveBeenCalled();
    expect(screen.getByRole('status').textContent).toContain('📴 Pas de connexion à Internet.');
    expect(screen.getByRole('heading', { name: '🎁 À récupérer (4, dont 1 à vérifier)' })).toBeTruthy();
  });

  it('« 🔄 Relire » relit (et ne lance jamais deux lectures)', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    render(OffresLuna);
    await attendre();
    expect(lire).toHaveBeenCalledTimes(1);
    const fin = lectureEnAttente();
    const relire = screen.getByRole('button', { name: '🔄 Relire' });
    await fireEvent.click(relire);
    await fireEvent.click(screen.getByRole('button', { name: '⏳ Lecture…' }));
    expect(lire).toHaveBeenCalledTimes(2);
    fin({ etat: 'lue', connecte: true, liste: LISTE });
    await attendre();
  });
});

describe('OffresLuna — au canapé', () => {
  it('non connecté : la page dit de se connecter depuis le bureau, sans bouton de connexion', async () => {
    lire.mockResolvedValue({ etat: 'deconnecte', connecte: false, liste: null });
    render(OffresLuna, { canape: true });
    await attendre();
    expect(screen.getByRole('status').textContent).toBe('🔑 Connecte-toi à Amazon depuis le bureau (une seule fois).');
    expect(screen.queryByRole('button', { name: '🔑 Se connecter' })).toBeNull();
  });

  it('la sélection passe par la manette (selectionner), et les vignettes sont plus larges', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    const { container } = render(OffresLuna, { canape: true });
    await attendre();
    expect(selectionner).toHaveBeenCalled();
    expect(selectionner.mock.calls.at(-1)![0].getAttribute('aria-label')).toBe('Récupérer « Bientôt fini » (bientôt)');
    expect(container.querySelector('.carte img')!.getAttribute('src')).toContain('?largeur=400');
  });
});
