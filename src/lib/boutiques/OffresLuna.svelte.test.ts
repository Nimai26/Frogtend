// Lot LU1 : la page des offres d'Amazon Prime (Luna), au bureau et au canapé — les trois sections et leur nombre, la
// section « déjà récupérés » repliée, le focus d'arrivée (« 🔄 Relire » pendant la lecture, puis la première carte à
// récupérer), les boutons de LU2 en aria-disabled (focalisables, « bientôt »), la ligne d'état de chaque cas, la
// connexion au bureau seulement, et les vignettes réduites.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureLuna, ListeLuna, OffreLuna, RecuperationLuna } from '$lib/api';

const { lire, gardee, connexion, toast, selectionner, recuperer, annuler, confirmer } = vi.hoisted(() => ({
  recuperer: vi.fn<(p: string, l: string) => Promise<RecuperationLuna>>(),
  annuler: vi.fn<(p: string) => Promise<boolean>>(),
  confirmer: vi.fn<(t: string, o?: unknown) => Promise<boolean>>(),
  lire: vi.fn<() => Promise<LectureLuna>>(),
  gardee: vi.fn<() => Promise<ListeLuna | null>>(),
  connexion: vi.fn<(b: string) => Promise<void>>(),
  toast: vi.fn(),
  selectionner: vi.fn((e: HTMLElement) => e.focus()),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: {
    gratuitsLunaLire: () => lire(),
    gratuitsLunaGardee: () => gardee(),
    gratuitsConnexion: (b: string) => connexion(b),
    gratuitsLunaRecuperer: (p: string, l: string) => recuperer(p, l),
    gratuitsLunaRecuperationAnnuler: (p: string) => annuler(p),
    gratuitsLunaLotNoter: async () => {},
  },
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' }, ouvertures: 1 } }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a), confirmer: (t: string, o?: unknown) => confirmer(t, o) }));
vi.mock('$lib/taodbox/manette.svelte', () => ({ selectionner: (e: HTMLElement) => selectionner(e), fenetreOuverte: () => false }));
vi.mock('$lib/boutiques/gratuits.svelte', () => ({ noterConnexion: vi.fn() }));
vi.mock('@tauri-apps/api/core', async (original) => ({ ...(await original<typeof import('@tauri-apps/api/core')>()), isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

import OffresLuna from './OffresLuna.svelte';
import { luna, toutPrendreLuna as luna_toutPrendre } from '$lib/boutiques/luna.svelte';

const IMAGE = 'https://m.media-amazon.com/images/I/71BlCQMmcSL._FMwebp_.jpg';
const UUID = '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b';
const lienDe = (titre: string) => `https://luna.amazon.fr/claims/${titre.toLowerCase().replace(/[^a-z0-9]+/g, '-')}/dp/amzn1.pg.item.${UUID}`;
const o = (titre: string, etat: OffreLuna['etat'], autre: Partial<OffreLuna> = {}): OffreLuna => ({
  titre,
  image: null,
  boutique: 'amazon',
  etat,
  lien: lienDe(titre),
  date_limite: null,
  ...autre,
});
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
  luna.recup = {};
  luna.recupClics = {};
  luna.derniere = null;
  luna.lot = null;
  recuperer.mockReset();
  annuler.mockReset().mockResolvedValue(true);
  confirmer.mockReset().mockResolvedValue(true);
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
    const premier = screen.getByRole('button', { name: 'Récupérer « Bientôt fini »' });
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

  it('« Récupérer » actif pour Amazon et Epic ; GOG et Legacy en aria-disabled qui disent « bientôt » ; « Tout prendre » compte les offres', async () => {
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    render(OffresLuna);
    await attendre();
    const tout = screen.getByRole('button', { name: /Tout prendre/ });
    const recuperer = screen.getAllByRole('button', { name: /^Récupérer « / });
    expect(recuperer).toHaveLength(4);
    const actifs = recuperer.filter((b) => b.getAttribute('aria-disabled') === 'false').map((b) => b.getAttribute('aria-label'));
    expect(actifs).toEqual(['Récupérer « Bientôt fini »', 'Récupérer « Sans date »']);
    const gog = screen.getByRole('button', { name: 'Récupérer « Un titre vraiment très long qui ne tient pas sur la carte » (GOG, bientôt)' });
    const legacy = screen.getByRole('button', { name: 'Récupérer « Douteux » (Legacy, bientôt)' });
    for (const b of [tout, gog, legacy, ...recuperer]) expect(b.hasAttribute('disabled')).toBe(false);
    for (const b of [gog, legacy]) expect(b.getAttribute('aria-disabled')).toBe('true');
    // Lot LU2b-2 : « Tout prendre » prendrait les 2 offres Amazon et Epic.
    expect(tout.textContent!.trim()).toBe('🎁 Tout prendre (2)');
    expect(tout.getAttribute('aria-disabled')).toBe('false');
    expect(gog.textContent).toContain('GOG : bientôt');
    await fireEvent.click(gog);
    expect(toast).toHaveBeenLastCalledWith(expect.stringContaining('Les offres GOG arrivent'));
    expect(screen.getAllByRole('button', { name: /^Récupérer « / })).toHaveLength(4);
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
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Récupérer « Bientôt fini »' }));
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
    expect(selectionner.mock.calls.at(-1)![0].getAttribute('aria-label')).toBe('Récupérer « Bientôt fini »');
    expect(container.querySelector('.carte img')!.getAttribute('src')).toContain('?largeur=400');
  });
});

describe('OffresLuna — récupérer une offre (lot LU2a)', () => {
  const A = o('Jeu A', 'a_recuperer', { boutique: 'inconnue', boutique_supposee: 'epic' });
  const B = o('Jeu B', 'a_recuperer', { boutique: 'inconnue', boutique_supposee: 'amazon' });
  const C = o('Jeu C', 'a_recuperer', { boutique: 'inconnue', boutique_supposee: 'gog' });
  const LISTE2: ListeLuna = { lu_le: Math.floor(Date.now() / 1000), prime: true, offres: [A, B, C] };

  /** Une récupération qui ne finit que quand le test le dit. */
  function recuperationEnAttente() {
    let fin!: (r: RecuperationLuna) => void;
    recuperer.mockReturnValue(new Promise((ok) => (fin = ok)));
    return (r: RecuperationLuna) => fin(r);
  }

  it('la pastille : « Epic ? » en pointillés (supposée), pleine une fois confirmée ; rien sans indice', async () => {
    const confirme = { ...B, titre: 'Jeu D', lien: lienDe('Jeu D'), boutique_confirmee: 'amazon' as const };
    const sans = o('Jeu E', 'a_recuperer', { boutique: 'inconnue' });
    gardee.mockResolvedValue({ ...LISTE2, offres: [A, confirme, sans] });
    const { container } = render(OffresLuna);
    await attendre();
    const [a, d, e] = [...container.querySelectorAll<HTMLElement>('.carte')];
    const pa = a.querySelector('.pastilles .tag')!;
    expect(pa.textContent).toBe('Epic ?');
    expect(pa.classList.contains('suppose')).toBe(true);
    // « Epic ? » est caché au lecteur d'écran, qui lit le texte masqué à la place.
    expect(pa.getAttribute('aria-hidden')).toBe('true');
    expect(a.querySelector('.pastilles .texte-masque')!.textContent).toBe('Epic (boutique supposée d’après l’adresse)');
    const pd = d.querySelector('.pastilles .tag')!;
    expect(pd.textContent).toBe('Amazon');
    expect(pd.classList.contains('suppose')).toBe(false);
    expect(pd.hasAttribute('aria-hidden')).toBe(false);
    expect(d.querySelector('.texte-masque')).toBeNull();
    expect(e.querySelector('.pastilles .tag')).toBeNull();
  });

  it('« ⏳ Récupération… » sur place (aria-disabled, jamais disabled), puis la carte part et le focus va au suivant', async () => {
    gardee.mockResolvedValue(LISTE2);
    render(OffresLuna);
    await attendre();
    const bouton = screen.getByRole('button', { name: 'Récupérer « Jeu A »' });
    bouton.focus();
    const fin = recuperationEnAttente();
    await fireEvent.click(bouton);
    await attendre();
    expect(recuperer).toHaveBeenCalledWith('seb', A.lien);
    const enCours = screen.getByRole('button', { name: 'Récupération de « Jeu A » en cours' });
    expect(enCours.textContent!.trim()).toBe('⏳ Récupération…');
    expect(enCours.getAttribute('aria-disabled')).toBe('true');
    expect(enCours.hasAttribute('disabled')).toBe(false);
    // La ligne d'état l'annonce (role=status).
    expect(screen.getByRole('status').textContent).toBe('⏳ Récupération de « Jeu A »… (une minute et demie au plus)');
    // Les autres attendent (gardien) : un clic ne lance rien.
    const autre = screen.getByRole('button', { name: 'Récupérer « Jeu B »' });
    expect(autre.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(autre);
    await fireEvent.click(enCours);
    expect(recuperer).toHaveBeenCalledTimes(1);
    // « Relire » attend aussi.
    await fireEvent.click(screen.getByRole('button', { name: '🔄 Relire' }));
    expect(lire).not.toHaveBeenCalled();
    fin({ resultat: 'recupere', boutique: 'epic', clics: 1, liste: { ...LISTE2, offres: [{ ...A, etat: 'recupere', boutique_confirmee: 'epic' }, B, C] } });
    await attendre();
    expect(screen.queryByRole('button', { name: /« Jeu A »/ })).toBeNull();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Récupérer « Jeu B »' }));
    expect(toast).toHaveBeenCalledWith('« Jeu A » : ✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.');
    expect(screen.getByRole('status').textContent).toBe('« Jeu A » : ✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.');
    expect(screen.getByRole('heading', { name: '🎁 À récupérer (2)' })).toBeTruthy();
  });

  it('la dernière carte récupérée : le focus va sur « 🔄 Relire »', async () => {
    gardee.mockResolvedValue({ ...LISTE2, offres: [B] });
    render(OffresLuna);
    await attendre();
    recuperer.mockResolvedValue({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: { ...LISTE2, offres: [{ ...B, etat: 'recupere' }] } });
    await fireEvent.click(screen.getByRole('button', { name: 'Récupérer « Jeu B »' }));
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: '🔄 Relire' }));
    expect(toast).toHaveBeenCalledWith('« Jeu B » : ✅ Récupéré');
  });

  it('les états par carte : Epic pas relié, étape inconnue, page changée (la carte reste, le bouton aussi)', async () => {
    gardee.mockResolvedValue(LISTE2);
    const { container } = render(OffresLuna);
    await attendre();
    recuperer.mockResolvedValueOnce({ resultat: 'epic_non_relie', boutique: 'epic', clics: 0, liste: { ...LISTE2, offres: [{ ...A, boutique_confirmee: 'epic', epic_non_relie: true }, B, C] } });
    await fireEvent.click(screen.getByRole('button', { name: 'Récupérer « Jeu A »' }));
    await attendre();
    const carteA = [...container.querySelectorAll<HTMLElement>('.carte')].find((c) => c.textContent!.includes('Jeu A'))!;
    expect(carteA.textContent).toContain('Ce jeu se récupère sur Epic');
    expect(carteA.querySelector('.pastilles .tag')!.textContent).toBe('Epic');
    expect(carteA.querySelector('a[href]')).toBeNull();
    // Epic non relié : le bouton devient « 🎁 Sur Epic » en aria-disabled ; un clic explique, rien ne part.
    const surEpic = screen.getByRole('button', { name: 'Récupérer « Jeu A » (sur Epic, compte non relié)' });
    expect(surEpic.getAttribute('aria-disabled')).toBe('true');
    expect(surEpic.textContent!.replace(/\s+/g, ' ').trim()).toBe('🎁 Sur Epic');
    await fireEvent.click(surEpic);
    expect(toast).toHaveBeenLastCalledWith(expect.stringContaining('Frogtend ne relie jamais de compte'));
    expect(recuperer).toHaveBeenCalledTimes(1);
    // Après UN clic sans preuve : jamais « rien n'a été récupéré ».
    recuperer.mockResolvedValueOnce({ resultat: 'etape_inconnue', boutique: 'amazon', clics: 1, liste: null });
    await fireEvent.click(screen.getByRole('button', { name: 'Récupérer « Jeu B »' }));
    await attendre();
    const carteB = [...container.querySelectorAll<HTMLElement>('.carte')].find((c) => c.textContent!.includes('Jeu B'))!;
    const etatB = carteB.querySelector('.etat-recup')!;
    // Une phrase entière : un paragraphe, jamais une pastille.
    expect(etatB.tagName).toBe('P');
    expect(etatB.classList.contains('tag')).toBe(false);
    expect(etatB.textContent).toBe('⚠ Frogtend a cliqué « Obtenir le jeu » mais n’a pas pu vérifier le résultat : relis les offres pour voir si le jeu est récupéré.');
    expect(etatB.classList.contains('warn')).toBe(true);
    expect(screen.getByRole('status').textContent).toContain('« Jeu B » : ⚠ Frogtend a cliqué « Obtenir le jeu »');
    expect(screen.getByRole('button', { name: 'Récupérer « Jeu B »' }).getAttribute('aria-disabled')).toBe('false');
    // Sans clic (page non reconnue) : « rien n'a été récupéré ».
    recuperer.mockResolvedValueOnce({ resultat: 'page_changee', boutique: null, clics: 0, liste: null });
    await fireEvent.click(screen.getByRole('button', { name: 'Récupérer « Jeu B »' }));
    await attendre();
    expect(carteB.querySelector('.etat-recup')!.textContent).toBe('⚠ Frogtend ne reconnaît pas la page de cette offre : rien n’a été récupéré.');
    expect(container.querySelector('details, summary')).toBeNull();
  });

  it('la page quittée pendant la récupération (Ⓑ/Échap) : elle continue, et la page revenue la remontre', async () => {
    gardee.mockResolvedValue(LISTE2);
    const premiere = render(OffresLuna);
    await attendre();
    const fin = recuperationEnAttente();
    await fireEvent.click(screen.getByRole('button', { name: 'Récupérer « Jeu B »' }));
    await attendre();
    premiere.unmount();
    render(OffresLuna);
    await attendre();
    // Pas de relecture pendant la récupération ; l'état est remontré.
    expect(lire).not.toHaveBeenCalled();
    expect(screen.getByRole('button', { name: 'Récupération de « Jeu B » en cours' }).getAttribute('aria-disabled')).toBe('true');
    fin({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: { ...LISTE2, offres: [A, { ...B, etat: 'recupere' }, C] } });
    await attendre();
    expect(screen.queryByRole('button', { name: /« Jeu B »/ })).toBeNull();
    expect(recuperer).toHaveBeenCalledTimes(1);
  });

  it('au canapé : la sélection passe par la manette après un succès', async () => {
    gardee.mockResolvedValue(LISTE2);
    render(OffresLuna, { canape: true });
    await attendre();
    recuperer.mockResolvedValue({ resultat: 'recupere', boutique: 'epic', clics: 1, liste: { ...LISTE2, offres: [{ ...A, etat: 'recupere' }, B, C] } });
    selectionner.mockClear();
    const a = screen.getByRole('button', { name: 'Récupérer « Jeu A »' });
    a.focus();
    await fireEvent.click(a);
    await attendre();
    expect(selectionner.mock.calls.at(-1)![0].getAttribute('aria-label')).toBe('Récupérer « Jeu B »');
  });
});

describe('OffresLuna — « Tout prendre » (lot LU2b-2)', () => {
  const A = o('Jeu A', 'a_recuperer', { boutique: 'amazon' });
  const B = o('Jeu B', 'a_recuperer', { boutique: 'epic' });
  const C = o('Jeu C', 'a_recuperer', { boutique: 'gog' });
  const LISTE3: ListeLuna = { lu_le: Math.floor(Date.now() / 1000), prime: true, offres: [A, B, C] };

  function recuperationEnAttente() {
    let fin!: (r: RecuperationLuna) => void;
    recuperer.mockImplementationOnce(() => new Promise((ok) => (fin = ok)));
    return (r: RecuperationLuna) => fin(r);
  }

  for (const canape of [false, true]) {
    it(`${canape ? 'au canapé' : 'au bureau'} : le MÊME bouton devient « ⏹ Arrêter » et garde le focus ; progression et barre ; cartes et « Relire » refusés ; puis le bilan`, async () => {
      gardee.mockResolvedValue(LISTE3);
      render(OffresLuna, { canape });
      await attendre();
      const bouton = screen.getByRole('button', { name: '🎁 Tout prendre (2)' });
      bouton.focus();
      const fin = recuperationEnAttente();
      await fireEvent.click(bouton);
      await attendre();
      expect(confirmer).toHaveBeenCalledWith('🎁 Tout prendre : 2 jeux', expect.objectContaining({ libelleValider: '🎁 Tout prendre (2)' }));
      // Le même élément, en « ⏹ Arrêter », toujours focalisé (jamais `disabled`).
      expect(bouton.textContent!.trim()).toBe('⏹ Arrêter');
      expect(bouton.getAttribute('aria-disabled')).toBe('false');
      expect(bouton.hasAttribute('disabled')).toBe(false);
      expect(document.activeElement).toBe(bouton);
      if (canape) expect(selectionner).toHaveBeenLastCalledWith(bouton);
      expect(screen.getByRole('status').textContent).toBe('⏳ 1 sur 2 : « Jeu A »… (une minute et demie au plus par offre)');
      const barre = screen.getByRole('progressbar', { name: 'Tout prendre' });
      expect(barre.getAttribute('aria-valuemax')).toBe('2');
      expect(barre.getAttribute('aria-valuenow')).toBe('0');
      expect(barre.getAttribute('aria-valuetext')).toBe('0 offre faite sur 2');
      // Un clic manuel sur une carte : refusé (aria-disabled + gardien), rien ne part.
      const carteB = screen.getByRole('button', { name: 'Récupérer « Jeu B »' });
      expect(carteB.getAttribute('aria-disabled')).toBe('true');
      await fireEvent.click(carteB);
      expect(toast).toHaveBeenLastCalledWith('⏳ Frogtend prend les offres une par une : attends la fin, ou appuie sur « ⏹ Arrêter ».');
      const relire = screen.getByRole('button', { name: '🔄 Relire' });
      expect(relire.getAttribute('aria-disabled')).toBe('true');
      await fireEvent.click(relire);
      expect(lire).not.toHaveBeenCalled();
      expect(recuperer).toHaveBeenCalledTimes(1);
      // La première finit : la deuxième part, la barre avance.
      const fin2 = recuperationEnAttente();
      fin({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: { ...LISTE3, offres: [{ ...A, etat: 'recupere' }, B, C] } });
      await attendre();
      expect(screen.getByRole('status').textContent).toBe('⏳ 2 sur 2 : « Jeu B »… (une minute et demie au plus par offre)');
      expect(screen.getByRole('progressbar', { name: 'Tout prendre' }).getAttribute('aria-valuenow')).toBe('1');
      expect(screen.getByRole('progressbar', { name: 'Tout prendre' }).getAttribute('aria-valuetext')).toBe('1 offre faite sur 2');
      fin2({ resultat: 'recupere', boutique: 'epic', clics: 1, liste: { ...LISTE3, offres: [{ ...A, etat: 'recupere' }, { ...B, etat: 'recupere' }, C] } });
      await attendre();
      // Le bilan : détaillé dans la ligne d'état (ton « ok »), COURT dans le toast ; le bouton redevient « Tout prendre », focus gardé.
      const bilan =
        '✅ « Tout prendre » est fini : 1 récupérée sur Amazon, 1 envoyée à Epic. 1 offre GOG (ou d’une autre boutique) reste à faire à la main. Les jeux envoyés à Epic apparaîtront dans ta ludothèque quand le lanceur Epic les aura vus.';
      expect(screen.getByRole('status').textContent).toBe(bilan);
      expect(screen.getByRole('status').closest('.ligne-etat')!.classList.contains('ok')).toBe(true);
      expect(toast).toHaveBeenLastCalledWith('✅ Tout prendre fini : 1 récupérée, 1 envoyée à Epic.', 'ok', { jusquaFermeture: false });
      expect(screen.queryByRole('progressbar')).toBeNull();
      expect(bouton.isConnected).toBe(true);
      expect(bouton.textContent!.trim()).toBe('🎁 Tout prendre');
      expect(bouton.getAttribute('aria-disabled')).toBe('true');
      expect(document.activeElement).toBe(bouton);
    });
  }

  it('« ⏹ Arrêter » coupe l’offre en cours ; « ⏳ Arrêt… » le temps qu’elle s’arrête ; rien d’autre ne part', async () => {
    gardee.mockResolvedValue(LISTE3);
    render(OffresLuna);
    await attendre();
    const bouton = screen.getByRole('button', { name: '🎁 Tout prendre (2)' });
    const fin = recuperationEnAttente();
    await fireEvent.click(bouton);
    await attendre();
    await fireEvent.click(bouton);
    await attendre();
    expect(annuler).toHaveBeenCalledWith('seb');
    expect(bouton.textContent!.trim()).toBe('⏳ Arrêt…');
    expect(bouton.getAttribute('aria-disabled')).toBe('true');
    expect(screen.getByRole('status').textContent).toBe('⏹ Arrêt demandé : Frogtend arrête « Jeu A »…');
    fin({ resultat: 'annule', boutique: null, clics: 0, liste: null });
    await attendre();
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(screen.getByRole('status').textContent).toBe('⏹ « Tout prendre » arrêté à ta demande : 2 pas essayées. 1 offre GOG (ou d’une autre boutique) reste à faire à la main.');
  });

  for (const canape of [false, true]) {
    it(`${canape ? 'au canapé' : 'au bureau'} : revenue sur la page pendant le passage, le focus va sur « ⏹ Arrêter », jamais sur une carte refusée`, async () => {
      gardee.mockResolvedValue(LISTE3);
      luna.profil = 'seb';
      luna.liste = LISTE3;
      luna.etat = 'lue';
      const fin = recuperationEnAttente();
      const passage = luna_toutPrendre();
      await attendre();
      expect(luna.lot?.enCours).toBe(true);
      render(OffresLuna, { canape });
      await attendre();
      const bouton = document.querySelector<HTMLElement>('[data-tout-prendre]')!;
      expect(bouton.textContent!.trim()).toBe('⏹ Arrêter');
      expect(document.activeElement).toBe(bouton);
      if (canape) expect(selectionner).toHaveBeenLastCalledWith(bouton);
      expect(selectionner.mock.calls.some(([e]) => e.getAttribute('aria-disabled') === 'true')).toBe(false);
      expect(lire).not.toHaveBeenCalled();
      recuperer.mockResolvedValue({ resultat: 'recupere', boutique: 'epic', clics: 1, liste: null });
      fin({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: null });
      await passage;
    });
  }

  it('une carte qui quitte « À récupérer » pendant le passage, avec le focus dessus : le focus revient sur « ⏹ Arrêter »', async () => {
    gardee.mockResolvedValue(LISTE3);
    render(OffresLuna);
    await attendre();
    const bouton = screen.getByRole('button', { name: '🎁 Tout prendre (2)' });
    const fin = recuperationEnAttente();
    await fireEvent.click(bouton);
    await attendre();
    // La personne est allée lire la carte de « Jeu A » (focalisable, refusée).
    const carteA = screen.getByRole('button', { name: 'Récupération de « Jeu A » en cours' });
    carteA.focus();
    expect(document.activeElement).toBe(carteA);
    const fin2 = recuperationEnAttente();
    fin({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: { ...LISTE3, offres: [{ ...A, etat: 'recupere' }, B, C] } });
    await attendre();
    expect(carteA.isConnected).toBe(false);
    expect(document.activeElement).toBe(bouton);
    expect(bouton.textContent!.trim()).toBe('⏹ Arrêter');
    fin2({ resultat: 'recupere', boutique: 'epic', clics: 1, liste: null });
    await attendre();
  });

  it('« Annuler » dans l’annonce : rien ne part, le focus revient sur le bouton', async () => {
    gardee.mockResolvedValue(LISTE3);
    render(OffresLuna);
    await attendre();
    const bouton = screen.getByRole('button', { name: '🎁 Tout prendre (2)' });
    confirmer.mockResolvedValue(false);
    screen.getByRole('button', { name: '🔄 Relire' }).focus();
    await fireEvent.click(bouton);
    await attendre();
    expect(recuperer).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(bouton);
    expect(bouton.textContent!.trim()).toBe('🎁 Tout prendre (2)');
  });
});
