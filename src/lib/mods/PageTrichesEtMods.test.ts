// 🎯 TM1 (décision de Seb, 16/12) : la page unique « 🎯 Triches et mods » — la coquille seule (ses contenus remplacés
// par des pages factices ; les vrais contenus embarqués sont testés dans PageModsPc / PageModsNexus / PagePacks /
// PageMods.test.ts) : les onglets selon le jeu, l'onglet d'ouverture (adresse, partie en cours, décision de la page des
// mods), le montage au premier passage, `?onglet=` remplacé sans historique, un seul Échap → un seul retour, jamais
// pendant une action, LB / RB au canapé.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';

const simu = vi.hoisted(() => ({
  possibles: true,
  restes: false,
  partie: { enJeu: null as number | null },
  antiTriche: null as string | null,
  tele: { charge: true, jeux: {} as Record<number, unknown> },
}));
const nav = vi.hoisted(() => ({ goto: vi.fn(async () => {}), replaceState: vi.fn() }));
vi.mock('$app/navigation', () => nav);
vi.mock('$lib/api', () => ({ api: { modsRisque: async () => ({ anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: simu.antiTriche }) } }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ partie: simu.partie, modsPcPossibles: () => simu.possibles, restesModsPc: async () => simu.restes }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu.tele }));
vi.mock('./PageModsPc.svelte', async () => ({ default: (await import('./essaisPageModsPc.svelte')).default }));
vi.mock('./PageTriches.svelte', async () => ({ default: (await import('./essaisPageTriches.svelte')).default }));
vi.mock('$lib/contenus/PageMods.svelte', async () => ({ default: (await import('$lib/contenus/essaisPageMods.svelte')).default }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/triches?jeu=12'), state: {} as Record<string, unknown> }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageTrichesEtMods from './PageTrichesEtMods.svelte';
import { appliquer } from '$lib/taodbox/manette.svelte';

const retour = vi.spyOn(history, 'back').mockImplementation(() => {});
Element.prototype.scrollIntoView = () => {};
const essais = globalThis as { essaisDecisionModsPc?: string; essaisTrichesOccupe?: boolean };

async function attendre() {
  for (let i = 0; i < 10; i++) {
    await tick();
    await Promise.resolve();
  }
}
async function ouvrir(suite = '', canape = false) {
  adresse.url = new URL(`http://localhost${canape ? '/taodbox' : ''}/triches?jeu=12&titre=Un%20jeu${suite}`);
  if (canape) document.documentElement.setAttribute('data-taodbox', '');
  render(PageTrichesEtMods);
  await attendre();
}
const barre = () => screen.queryByRole('tablist', { name: 'Triches et mods de ce jeu' });
const onglets = () => within(barre()!).getAllByRole('tab').map((t) => t.textContent?.trim());
const choisi = () => barre()?.querySelector('[role="tab"][aria-selected="true"]')?.textContent?.trim();
// Cachés compris (un contenu déjà monté reste dans la page, `hidden`).
const mods = () => document.querySelector('[aria-label="Mods factices"]');
const triches = () => document.querySelector('[aria-label="Triches factices"]');
const modsSwitch = () => document.querySelector('[aria-label="Mods Switch factices"]');
const visible = (e: Element | null) => !!e && !e.closest('[hidden]');

beforeEach(() => {
  simu.possibles = true;
  simu.restes = false;
  simu.antiTriche = null;
  adresse.state = {};
  simu.partie.enJeu = null;
  simu.tele.charge = true;
  simu.tele.jeux = {};
  essais.essaisDecisionModsPc = 'tous';
  essais.essaisTrichesOccupe = false;
  retour.mockClear();
  nav.replaceState.mockClear();
});
afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute('data-taodbox');
});

describe('les onglets selon le jeu', () => {
  it('un jeu PC où Frogtend pose des mods : à plat, Installés · Trouver des mods · Packs · Triches ; la page des mods décide (Trouver)', async () => {
    await ouvrir();
    expect(onglets()).toEqual(['🧩 Installés', '📚 Trouver des mods', '📦 Packs', '🎯 Triches']);
    expect(choisi()).toBe('📚 Trouver des mods');
    expect(visible(mods())).toBe(true);
    // Triches n'est pas monté tant qu'on n'y est pas passé.
    expect(triches()).toBeNull();
    // Le titre : celui de la liste des jeux du PC, sinon `?titre=`.
    expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('🎯 Triches et mods — Un jeu');
  });

  it('un jeu Switch installé : 🧩 Mods · 🎯 Triches, Mods d’abord', async () => {
    simu.possibles = false;
    simu.tele.jeux = { 12: { titre: 'Zelda', plateforme: 'Nintendo Switch', installation: { dossier: 'X' } } };
    await ouvrir();
    expect(onglets()).toEqual(['🧩 Mods', '🎯 Triches']);
    expect(choisi()).toBe('🧩 Mods');
    expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('🎯 Triches et mods — Zelda');
    // La page des mods Switch (pas celle d'un jeu PC), seule montée ; Triches au premier passage.
    expect(visible(modsSwitch())).toBe(true);
    expect(modsSwitch()!.getAttribute('data-titre')).toBe('Zelda');
    expect(mods()).toBeNull();
    expect(triches()).toBeNull();
    await fireEvent.click(screen.getByRole('tab', { name: '🎯 Triches' }));
    await attendre();
    expect(visible(triches())).toBe(true);
    expect(visible(modsSwitch())).toBe(false);
  });

  it('revue TM1 : un jeu PC sans mods possibles mais aux restes de Vortex — 🧩 Installés · 🎯 Triches, Installés d’abord', async () => {
    simu.possibles = false;
    simu.restes = true;
    essais.essaisDecisionModsPc = 'tous';
    simu.tele.jeux = { 12: { titre: 'Un jeu', plateforme: 'Windows', installation: { dossier: 'X' } } };
    await ouvrir();
    expect(onglets()).toEqual(['🧩 Installés', '🎯 Triches']);
    expect(choisi()).toBe('🧩 Installés');
    // La décision de la page des mods (« Trouver ») ne s'applique pas : il n'y a que « Installés ».
    expect(mods()!.getAttribute('data-mode')).toBe('mes');
    await fireEvent.click(screen.getByRole('tab', { name: '🎯 Triches' }));
    await attendre();
    expect(visible(triches())).toBe(true);
    // TM2 : plus de bouton « 🧩 Voir, installer ou retirer les mods » dans Triches (la section Mods est partie).
    expect(screen.queryByRole('button', { name: /Voir, installer ou retirer les mods/ })).toBeNull();
    cleanup();
    // Sans restes : Triches seul.
    simu.restes = false;
    await ouvrir();
    expect(barre()).toBeNull();
    expect(visible(triches())).toBe(true);
  });

  it('un autre jeu (émulé, PC sans mods possibles, inconnu) : 🎯 Triches seul, sans barre, avec le focus d’arrivée', async () => {
    simu.possibles = false;
    simu.tele.jeux = { 12: { titre: 'Mario', plateforme: 'Super Nintendo', installation: { dossier: 'X' } } };
    await ouvrir();
    expect(barre()).toBeNull();
    expect(visible(triches())).toBe(true);
    expect(triches()!.hasAttribute('data-focus-arrivee')).toBe(true);
    expect(mods()).toBeNull();
  });

  it('la liste des jeux du PC pas encore lue : « Chargement… », rien d’affirmé', async () => {
    simu.tele.charge = false;
    await ouvrir();
    expect(screen.getByText('Chargement…')).toBeTruthy();
    expect(barre()).toBeNull();
    expect(mods()).toBeNull();
  });
});

describe('l’onglet d’ouverture', () => {
  it('pendant une partie de ce jeu : Triches (focus d’arrivée), la page des mods n’est pas montée', async () => {
    simu.partie.enJeu = 12;
    await ouvrir();
    expect(choisi()).toBe('🎯 Triches');
    expect(triches()!.hasAttribute('data-focus-arrivee')).toBe(true);
    expect(mods()).toBeNull();
  });

  it('?onglet=packs : un choix jamais défait par la décision de la page des mods ; un onglet inconnu est ignoré', async () => {
    await ouvrir('&onglet=packs');
    expect(choisi()).toBe('📦 Packs');
    expect(mods()!.getAttribute('data-mode')).toBe('packs');
    cleanup();
    await ouvrir('&onglet=mods');
    expect(choisi()).toBe('📚 Trouver des mods');
  });

  it('l’onglet retenu dans l’état de l’historique (`replaceState`) passe avant l’adresse', async () => {
    adresse.state = { onglet: 'triches' };
    await ouvrir('&onglet=packs');
    expect(choisi()).toBe('🎯 Triches');
  });

  it('un onglet choisi avant la décision de la page des mods : la décision ne passe pas par-dessus', async () => {
    essais.essaisDecisionModsPc = undefined;
    await ouvrir();
    // Pendant la décision, la barre reste atteignable à Tab : « Installés » porte la sélection d'office.
    expect(choisi()).toBe('🧩 Installés');
    expect(screen.getByRole('tab', { name: '🧩 Installés' }).getAttribute('tabindex')).toBe('0');
    await fireEvent.click(screen.getByRole('tab', { name: '📦 Packs' }));
    await attendre();
    expect(choisi()).toBe('📦 Packs');
    expect(mods()!.getAttribute('data-mode')).toBe('packs');
  });
});

describe('changer d’onglet', () => {
  it('Triches monté au premier passage (sans focus d’arrivée), la page des mods gardée cachée ; `?onglet=` remplacé, sans historique', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: '🎯 Triches' }));
    await attendre();
    expect(visible(triches())).toBe(true);
    expect(triches()!.hasAttribute('data-focus-arrivee')).toBe(false);
    expect(mods()).toBeTruthy();
    expect(visible(mods())).toBe(false);
    expect(nav.replaceState).toHaveBeenLastCalledWith(expect.objectContaining({ href: 'http://localhost/triches?jeu=12&titre=Un+jeu&onglet=triches' }), { onglet: 'triches' });
    expect(nav.goto).not.toHaveBeenCalled();
    // Le panneau de l'onglet choisi : relié à son onglet.
    const t = screen.getByRole('tab', { name: '🎯 Triches' });
    expect(screen.getByRole('tabpanel').getAttribute('aria-labelledby')).toBe(t.id);
    expect(t.getAttribute('aria-controls')).toBe(screen.getByRole('tabpanel').id);
    // TM2 : Triches sait s'il est à l'écran (le trainer est relu à son retour) ; caché sur un autre onglet.
    expect(triches()!.hasAttribute('data-actif')).toBe(true);
    await fireEvent.click(screen.getByRole('tab', { name: '🧩 Installés' }));
    await attendre();
    expect(choisi()).toBe('🧩 Installés');
    expect(mods()!.getAttribute('data-mode')).toBe('mes');
    expect(triches()!.hasAttribute('data-actif')).toBe(false);
  });

  it('au canapé : LB / RB parcourent la barre du haut en boucle, la sélection sur l’onglet', async () => {
    await ouvrir('', true);
    appliquer('suivant');
    await attendre();
    expect(choisi()).toBe('📦 Packs');
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: '📦 Packs' }));
    appliquer('suivant');
    appliquer('suivant');
    await attendre();
    expect(choisi()).toBe('🧩 Installés');
    appliquer('precedent');
    await attendre();
    expect(choisi()).toBe('🎯 Triches');
  });
});

describe('TM2 : un seul anti-triche', () => {
  it('le bandeau de la coquille est dit à Triches (qui ne répète pas son étiquette) ; sans bandeau, rien de dit', async () => {
    simu.antiTriche = 'Ce jeu a un anti-triche (BattlEye) : la triche est à réserver au jeu hors ligne.';
    await ouvrir('&onglet=triches');
    expect(screen.getAllByText(/BattlEye/)).toHaveLength(1);
    expect(triches()!.getAttribute('data-anti-triche')).toBe('bandeau');
    cleanup();
    // Le cœur a répondu « aucun » : dit à Triches (jamais « inconnu » là-bas).
    simu.antiTriche = null;
    await ouvrir('&onglet=triches');
    expect(triches()!.getAttribute('data-anti-triche')).toBe('aucun');
    cleanup();
    // Un jeu sans mods possibles : pas de bandeau du tout, Triches dit l'anti-triche lui-même.
    simu.possibles = false;
    await ouvrir();
    expect(triches()!.getAttribute('data-anti-triche')).toBe('libre');
  });

  it('revue TM2 : « 📚 Choisir le jeu dans « Trouver des mods » » de Triches mène à l’onglet, la sélection dessus ; sans cet onglet, pas de bouton', async () => {
    await ouvrir('&onglet=triches');
    await fireEvent.click(screen.getByRole('button', { name: '📚 Choisir le jeu dans « Trouver des mods »' }));
    await attendre();
    expect(choisi()).toBe('📚 Trouver des mods');
    expect(mods()!.getAttribute('data-mode')).toBe('tous');
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    cleanup();
    simu.possibles = false;
    await ouvrir();
    expect(screen.queryByRole('button', { name: /Choisir le jeu/ })).toBeNull();
  });
});

describe('Échap / B : un seul écouteur', () => {
  it('un seul appui → un seul retour (jamais deux, même avec plusieurs contenus montés) ; « ← Retour » pareil', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: '🎯 Triches' }));
    await attendre();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(retour).toHaveBeenCalledTimes(1);
    await fireEvent.click(screen.getByRole('button', { name: '← Retour' }));
    expect(retour).toHaveBeenCalledTimes(2);
  });

  it('jamais pendant une action en route (même dans un onglet caché), ni par-dessus une fenêtre maison', async () => {
    simu.partie.enJeu = 12;
    await ouvrir('', true);
    essais.essaisTrichesOccupe = true;
    appliquer('retour');
    await fireEvent.click(screen.getByRole('button', { name: '← Retour' }));
    // L'action continue pendant qu'on regarde un autre onglet : toujours pas de retour.
    appliquer('suivant');
    await attendre();
    appliquer('retour');
    expect(retour).not.toHaveBeenCalled();
    essais.essaisTrichesOccupe = false;
    const d = document.createElement('div');
    d.setAttribute('role', 'dialog');
    document.body.append(d);
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(retour).not.toHaveBeenCalled();
    d.remove();
    appliquer('retour');
    expect(retour).toHaveBeenCalledTimes(1);
  });
});
