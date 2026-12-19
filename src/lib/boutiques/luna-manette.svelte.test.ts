// 0.273.1 (essai de Seb du 20/12, /taodbox/luna) : à la manette, depuis la dernière carte (« Arcadia Fallen », jeu en
// nuage), « bas » doit mener à « ✅ Déjà récupérés » ; A l'ouvre ; « bas » entre dans ses cartes ; le défilement suit
// la sélection. La VRAIE navigation de la manette (manette.svelte), sur une géométrie simulée : jsdom ne calcule aucune
// mise en page, chaque élément est posé sous le précédent (l'ordre du document), un élément caché n'a pas de boîte.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureLuna, ListeLuna, OffreLuna } from '$lib/api';

const { lire, gardee } = vi.hoisted(() => ({
  lire: vi.fn<() => Promise<LectureLuna>>(),
  gardee: vi.fn<() => Promise<ListeLuna | null>>(),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: { gratuitsLunaLire: () => lire(), gratuitsLunaGardee: () => gardee(), gratuitsConnexion: async () => {} },
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: vi.fn() }));
vi.mock('$lib/boutiques/gratuits.svelte', () => ({ noterConnexion: vi.fn() }));
vi.mock('@tauri-apps/api/core', async (original) => ({ ...(await original<typeof import('@tauri-apps/api/core')>()), isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

import OffresLuna from '$lib/boutiques/OffresLuna.svelte';
import { luna } from '$lib/boutiques/luna.svelte';
import { appliquer } from '$lib/taodbox/manette.svelte';

const o = (titre: string, etat: OffreLuna['etat'], boutique: OffreLuna['boutique'] = 'amazon'): OffreLuna => ({ titre, image: null, boutique, etat, lien: null, date_limite: null });
const LISTE: ListeLuna = {
  lu_le: 1_797_000_000,
  prime: true,
  offres: [o('Abriss', 'a_recuperer', 'epic'), o('Arcadia Fallen', 'jouer', 'luna'), o('Pris 1', 'recupere', 'gog'), o('Pris 2', 'recupere', 'epic')],
};

const proto = Element.prototype as unknown as { getBoundingClientRect: () => DOMRect; scrollIntoView: (o?: unknown) => void };
const boite = proto.getBoundingClientRect;
const defile = vi.fn();

beforeEach(() => {
  luna.profil = null;
  luna.liste = null;
  luna.etat = 'inconnu';
  luna.motif = null;
  gardee.mockReset().mockResolvedValue(null);
  lire.mockReset().mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
  Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => true });
  // Une colonne : chaque élément sous le précédent ; caché (`hidden`, ou dans un bloc caché) : aucune boîte.
  proto.getBoundingClientRect = function (this: Element) {
    if (!this.isConnected || this.closest('[hidden]')) return new DOMRect(0, 0, 0, 0);
    const i = [...document.querySelectorAll('*')].indexOf(this);
    return new DOMRect(0, i * 40, 300, 30);
  };
  defile.mockClear();
  proto.scrollIntoView = function (this: Element, opts?: unknown) {
    defile(this, opts);
  };
});
afterEach(() => {
  cleanup();
  proto.getBoundingClientRect = boite;
});

async function attendre() {
  for (let i = 0; i < 6; i++) {
    await tick();
    await Promise.resolve();
  }
}

describe('Offres Luna au canapé, à la manette', () => {
  it('depuis la dernière carte, « bas » mène à « Déjà récupérés » ; A l’ouvre ; « bas » entre dans ses cartes ; le défilement suit', async () => {
    render(OffresLuna, { canape: true });
    await attendre();
    const arcadia = document.querySelector<HTMLElement>('article[aria-label^="Arcadia Fallen"]')!;
    expect(arcadia).not.toBeNull();
    arcadia.focus();
    appliquer('bas');
    const deplier = screen.getByRole('button', { name: /^✅ Déjà récupérés \(2\)/ });
    expect(document.activeElement).toBe(deplier);
    // Le défilement suit la sélection (elle était sous le bord de l'écran).
    expect(defile).toHaveBeenLastCalledWith(deplier, { block: 'nearest', inline: 'nearest' });
    // A : la section s'ouvre ; ses cartes entrent dans la navigation.
    appliquer('valider');
    await attendre();
    expect(deplier.getAttribute('aria-expanded')).toBe('true');
    appliquer('bas');
    const pris = document.querySelector<HTMLElement>('article[aria-label^="Pris 1"]')!;
    expect(document.activeElement).toBe(pris);
    expect(defile).toHaveBeenLastCalledWith(pris, { block: 'nearest', inline: 'nearest' });
    appliquer('bas');
    expect(document.activeElement).toBe(document.querySelector('article[aria-label^="Pris 2"]'));
    // Refermée : ses cartes sortent de la navigation (« bas » depuis le bouton ne va nulle part de caché).
    deplier.focus();
    appliquer('valider');
    await attendre();
    expect(deplier.getAttribute('aria-expanded')).toBe('false');
    appliquer('bas');
    expect(document.activeElement).toBe(deplier);
  });
});
