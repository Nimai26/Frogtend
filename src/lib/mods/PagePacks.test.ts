// 📦 M4a : l'onglet « 📦 Packs » de la page des mods d'un jeu PC (contrat 1.64), au bureau et au canapé, sur les packs
// RÉELS de Skyrim SE (+ un pack ⭐ de Firehouse et un pack de la famille, de la forme décrite par Firehouse) : la liste
// groupée (⭐, les miens, la famille) avec l'auteur et le nombre d'éléments, « 📦 Installer ce pack », « 📋 Copier dans
// mes packs » (pas à moi), « ✏ Renommer » (au bureau seulement), « 👪 Partager avec la famille » (une case),
// « 🗑 Supprimer » (accord ; jamais sur un pack de Firehouse), hors ligne (rien ne s'écrit), et « 💾 Garder ma sélection
// comme pack » dans « Mes mods » (au canapé : le nom proposé).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import packsReels from '../../../src-tauri/fixtures/nexus164/packs-200.json';
import pack1 from '../../../src-tauri/fixtures/nexus164/pack-1-200.json';
import skyrimEpic from '../../../src-tauri/fixtures/nexus171/skyrim-epic-packs-200.json';
import skyrimGogPrep from '../../../src-tauri/fixtures/nexus171/skyrim-gog-packs-en-preparation-200.json';
import skyrimGogIndispo from '../../../src-tauri/fixtures/nexus171/skyrim-gog-packs-indisponible-200.json';
import type { PackModsPc } from '$lib/api';

const simu = vi.hoisted(() => ({ enPartie: false, horsLigne: false, poses: [] as unknown[] }));
const f = vi.hoisted(() => ({
  packs: vi.fn(),
  /** CL-b : les packs gardés pour ce profil (`null` d'office : rien de gardé). */
  gardes: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  installer: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ poses: ['SkyUI'], deja: [], sautes: [], aActiver: [] })),
  /** Besoin 97 : « Installer les deux ». */
  lesDeux: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  copier: vi.fn(async (..._a: unknown[]) => ({ ...pack1.pack, id: '3', nom: 'Exemple (copie)', a_moi: true })),
  modifier: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ etat: 'fait', pack: pack1.pack })),
  supprimer: vi.fn(async (..._a: unknown[]) => {}),
  pack: vi.fn(async (..._a: unknown[]) => ({ ...pack1.pack, a_moi: true })),
  garder: vi.fn(async (..._a: unknown[]) => ({ pack: { ...pack1.pack, a_moi: true }, choix_inconnus: 1 })),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  demander: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'Mon pack'),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  installes: vi.fn(async (..._a: unknown[]): Promise<unknown> => structuredClone(simu.poses)),
  risque: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null })),
}));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  estErreurCoeur: () => false,
  adresseVignetteMod: () => '',
  api: {
    modsInstalles: (...a: unknown[]) => f.installes(...a),
    jeuTriches: async () => ({ mods: [] }),
    modsVortexEtat: async () => null,
    modsAnciensLire: async () => null,
    modsPcJeuNexus: async () => ({ etat: 'pret', domaine: 'skyrimspecialedition', nom: 'Skyrim Special Edition', candidats: [] }),
    modsPcPacks: (...a: unknown[]) => f.packs(...a),
    modsPcPacksGardes: (...a: unknown[]) => f.gardes(...a),
    modsPcPack: (...a: unknown[]) => f.pack(...a),
    modsPcPackCopier: (...a: unknown[]) => f.copier(...a),
    modsPcPackModifier: (...a: unknown[]) => f.modifier(...a),
    modsPcPackSupprimer: (...a: unknown[]) => f.supprimer(...a),
    modsPcPackGarderSelection: (...a: unknown[]) => f.garder(...a),
    modsRisque: (...a: unknown[]) => f.risque(...a),
  },
}));
vi.mock('$lib/reglages/choixDossier', () => ({ choisirDossierAnciensMods: async () => null }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  demander: (...a: unknown[]) => f.demander(...a),
  informer: (...a: unknown[]) => f.informer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  choisir: async () => null,
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' }, profil: {}, pc: { dossierAnciensMods: '' } }, reglerPc: async () => {} }));
// TM1 : la coquille « 🎯 Triches et mods » monte la page des mods ; son onglet Triches est remplacé par une page factice.
vi.mock('./PageTriches.svelte', async () => ({ default: (await import('./essaisPageTriches.svelte')).default }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(async () => {}), replaceState: vi.fn() }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({
  lancementImpossible: () => simu.enPartie,
  partie: { enJeu: null },
  modsPcPossibles: () => true,
  restesModsPc: async () => false,
  retirerModPose: async () => true,
  installerModPropose: async () => true,
}));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: { charge: true, jeux: {} } }));
vi.mock('./installPack', () => ({ installerPack: (...a: unknown[]) => f.installer(...a), installerLesDeux: (...a: unknown[]) => f.lesDeux(...a) }));
vi.mock('$lib/web', () => ({ ouvrirPageWeb: async () => {} }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/triches?jeu=12&titre=Skyrim') }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageTrichesEtMods from './PageTrichesEtMods.svelte';
import { CONSEILLE_PROVISOIRE } from './packs.svelte';
import { RELECTURE_VERDICTS_MS } from './modsNexus';

/** Lot CL (U5) : grisé = `disabled` ou `aria-disabled="true"` (focalisable, la manette ne le saute pas). */
const grise = (b: HTMLElement) => (b as HTMLButtonElement).disabled || b.getAttribute('aria-disabled') === 'true';

Element.prototype.scrollIntoView = () => {};
vi.spyOn(history, 'back').mockImplementation(() => {});

const conseille = { ...packsReels.packs[0], id: 'conseille', nom: '⭐ Conseillé par Firehouse', auteur: { sorte: 'firehouse' }, nb_elements: 7, a_moi: false };
const famille = { ...packsReels.packs[0], id: '9', nom: 'Le pack de Flip', auteur: { sorte: 'personne', username: 'flip', nom_affiche: 'Flip' }, a_moi: false };
const liste = (): PackModsPc[] => [{ ...packsReels.packs[0], a_moi: true }, { ...packsReels.packs[1], a_moi: true }, famille, conseille] as unknown as PackModsPc[];

async function attendre() {
  for (let i = 0; i < 12; i++) {
    await tick();
    await Promise.resolve();
  }
}
async function ouvrir(canape = false) {
  adresse.url = new URL(`http://localhost${canape ? '/taodbox' : ''}/triches?jeu=12&titre=Skyrim`);
  if (canape) document.documentElement.setAttribute('data-taodbox', '');
  render(PageTrichesEtMods);
  await attendre();
  await fireEvent.click(screen.getByRole('tab', { name: '📦 Packs' }));
  await attendre();
}
const lignes = () => [...document.querySelectorAll<HTMLElement>('li[data-cle]')];
const noms = () => lignes().map((l) => l.querySelector('[data-sorte="nom"]')?.textContent?.trim());
/** Au canapé, la fiche est dans la ligne dépliée : A sur le nom. */
async function deplier(i: number) {
  await fireEvent.click(lignes()[i].querySelector<HTMLElement>('[data-sorte="nom"]')!);
  await attendre();
}

beforeEach(() => {
  simu.enPartie = false;
  simu.poses = [];
  for (const x of Object.values(f)) x.mockClear();
  f.packs.mockImplementation(async () => ({ packs: liste(), hors_ligne: simu.horsLigne }));
  f.gardes.mockImplementation(async () => null);
  f.confirmer.mockImplementation(async () => true);
  f.demander.mockImplementation(async () => 'Mon pack');
  simu.horsLigne = false;
  document.documentElement.removeAttribute('data-taodbox');
});
afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute('data-taodbox');
});

describe('« 📦 Packs » au bureau', () => {
  it('Seb, 08/12 : un jeu à anti-triche — la phrase du cœur en tête de la page (TM1 : au-dessus de la barre, onglet Packs compris), au bureau comme au canapé', async () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.risque.mockImplementation(async () => ({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: phrase }));
    for (const canape of [false, true]) {
      await ouvrir(canape);
      expect(screen.getByLabelText('Les packs de mods de ce jeu')).toBeTruthy();
      const p = screen.getByText(phrase);
      expect(p.compareDocumentPosition(screen.getByRole('tablist', { name: 'Triches et mods de ce jeu' })) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      cleanup();
    }
    f.risque.mockImplementation(async () => ({ anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null }));
  });

  it('⭐ Firehouse, puis les miens, puis la famille, avec l’auteur et le nombre d’éléments ; les onglets', async () => {
    await ouvrir();
    expect(screen.getByRole('tab', { name: '📦 Packs' }).getAttribute('aria-selected')).toBe('true');
    expect(f.packs.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 'seb']);
    expect(noms()).toEqual(['⭐ Conseillé par Firehouse', 'Exemple partagé (Claude, à supprimer)', 'Exemple Skyrim (Claude, à supprimer)', 'Le pack de Flip']);
    // MS1 (n, Seb 13/12) : le pack de Firehouse ne redit pas son auteur (son nom le dit) ; une seule ligne par carte.
    expect(lignes()[0].textContent).not.toContain('⭐ Conseillé par Firehouse · ');
    expect(lignes()[0].querySelector('.muted')?.textContent?.trim()).toBe('7 éléments');
    expect(lignes()[0].textContent?.split('Conseillé par Firehouse').length).toBe(2);
    expect(lignes()[3].textContent).toContain('👪 Par Flip');
    for (const l of lignes()) expect(l.querySelector('.description.replie')).toBeNull();
    // Le détail (colonne de droite) le dit une fois.
    const detail = screen.getByRole('heading', { name: '⭐ Conseillé par Firehouse' }).parentElement!;
    expect(detail.textContent?.split('7 éléments').length).toBe(2);
    expect(within(screen.getByRole('tablist', { name: 'Sortes de mods' })).getAllByRole('tab').map((t) => t.textContent?.trim())).toEqual(['Tous (4)', '⭐ Conseillés (1)', '📦 Mes packs (2)', '👪 Famille (1)']);
  });

  it('« Installer ce pack » passe à l’installation (accord unique), puis « Mes mods » est relu', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('button', { name: '📦 Installer ce pack : Le pack de Flip' }));
    await attendre();
    // MS3c : les presets proposés par le pack lu passent à l'installation (aucun ici).
    expect(f.installer.mock.calls[0]).toEqual([12, 'skyrimspecialedition', '9', { presets: null }]);
  });

  it('un pack de Firehouse ou d’un autre : « Copier dans mes packs », jamais « Supprimer » ni « Renommer »', async () => {
    await ouvrir();
    // Le premier pack (⭐) est dans la colonne de détail.
    expect(screen.getByRole('heading', { name: '⭐ Conseillé par Firehouse' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: '🗑 Supprimer' })).toBeNull();
    expect(screen.queryByRole('button', { name: '✏ Renommer' })).toBeNull();
    const lus = f.packs.mock.calls.length;
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier dans mes packs' }));
    await attendre();
    expect(f.copier.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 'conseille', 'seb']);
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('ajouté à tes packs');
    // La liste relue une fois après la copie.
    expect(f.packs).toHaveBeenCalledTimes(lus + 1);
  });

  it('un de mes packs : renommer (champ maison), partager (une case), supprimer (accord), voir son contenu', async () => {
    await ouvrir();
    // Choisir « Exemple Skyrim » (le mien, privé) : sa fiche passe dans la colonne de détail.
    await fireEvent.click(lignes()[2].querySelector<HTMLElement>('[data-sorte="nom"]')!);
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '✏ Renommer' }));
    await attendre();
    expect(f.demander.mock.calls[0][1]).toMatchObject({ valeur: 'Exemple Skyrim (Claude, à supprimer)', longueurMax: 80 });
    expect(f.modifier.mock.calls[0]).toEqual([12, 'skyrimspecialedition', '1', 'be29c528f083', { nom: 'Mon pack' }, 'seb']);
    // MS1 (o) : un bouton dont le libellé dit ce qu'il fera ; l'état présent est dans son nom (lecteur d'écran).
    const caseP = screen.getByRole('button', { name: '👪 Partager avec la famille : ce pack est privé' });
    expect(caseP.textContent?.trim()).toBe('👪 Partager avec la famille');
    expect(caseP.getAttribute('role')).toBeNull();
    caseP.focus();
    await fireEvent.click(caseP);
    await attendre();
    expect(f.modifier.mock.calls[1][4]).toEqual({ partage: 'famille' });
    // Le pack a changé entre-temps : dit, la liste relue.
    f.modifier.mockImplementationOnce(async () => ({ etat: 'pack_change', detail: 'x', pack: pack1.pack }));
    await fireEvent.click(screen.getByRole('button', { name: /^👪 Partager avec la famille/ }));
    await attendre();
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('a changé chez Firehouse');
    const voir = screen.getByRole('button', { name: '📋 Voir ce qu’il contient' });
    voir.focus();
    await fireEvent.click(voir);
    await attendre();
    expect(screen.getByRole('list', { name: /Ce que contient/ }).textContent).toContain('🧰 reshade');
    // Le même bouton, devenu « Masquer le contenu », garde le focus ; il replie la liste.
    const masquer = screen.getByRole('button', { name: '📋 Masquer le contenu' });
    expect(masquer.getAttribute('aria-expanded')).toBe('true');
    expect(document.activeElement).toBe(masquer);
    await fireEvent.click(masquer);
    await attendre();
    expect(screen.queryByRole('list', { name: /Ce que contient/ })).toBeNull();
    expect(document.activeElement?.textContent?.trim()).toBe('📋 Voir ce qu’il contient');
    await fireEvent.click(screen.getByRole('button', { name: '🗑 Supprimer' }));
    await attendre();
    expect(f.confirmer.mock.calls.at(-1)?.[1]).toMatchObject({ danger: true });
    expect(f.supprimer.mock.calls[0]).toEqual([12, 'skyrimspecialedition', '1', 'seb']);
  });

  it('MS1 (o) : un pack partagé dit « 🔒 Ne plus partager » ; le même bouton change de libellé et garde la sélection', async () => {
    await ouvrir();
    // « Exemple partagé » (le mien, partagé avec la famille) dans la colonne de détail.
    await fireEvent.click(lignes()[1].querySelector<HTMLElement>('[data-sorte="nom"]')!);
    await attendre();
    const b = screen.getByRole('button', { name: '🔒 Ne plus partager : ce pack est partagé avec la famille' });
    expect(b.textContent?.trim()).toBe('🔒 Ne plus partager');
    // Firehouse l'a rendu privé : la liste relue le dit.
    f.packs.mockImplementation(async () => ({ packs: liste().map((p) => (p.id === packsReels.packs[0].id ? { ...p, partage: 'prive' } : p)), hors_ligne: false }));
    b.focus();
    await fireEvent.click(b);
    await attendre();
    expect(f.modifier.mock.calls[0][4]).toEqual({ partage: 'prive' });
    const apres = screen.getByRole('button', { name: '👪 Partager avec la famille : ce pack est privé' });
    expect(apres).toBe(b);
    expect(apres.textContent?.trim()).toBe('👪 Partager avec la famille');
    expect(document.activeElement).toBe(b);
  });

  it('hors ligne : la liste gardée de ce profil, sans aucune action possible (motif en tête)', async () => {
    simu.horsLigne = true;
    await ouvrir();
    expect(screen.getByText(/Firehouse ne répond pas : voici les packs vus la dernière fois/)).toBeTruthy();
    const b = screen.getByRole('button', { name: '📦 Installer ce pack : Le pack de Flip' }) as HTMLButtonElement;
    expect(grise(b)).toBe(true);
    expect(b.getAttribute('aria-describedby')).toBe('mods-pk-motif');
  });

  it('CL-b : les packs gardés de ce profil s’affichent tout de suite, sans action (motif en tête), puis la liste relue les remplace', async () => {
    let relue: (r: unknown) => void = () => {};
    f.gardes.mockImplementation(async () => ({ packs: [famille], hors_ligne: false, boutique: null, relire_dans_s: null, preparation_trop_longue: false }));
    f.packs.mockImplementation(() => new Promise((ok) => (relue = ok)));
    await ouvrir();
    expect(f.gardes).toHaveBeenCalledWith(12, 'skyrimspecialedition', 'seb');
    expect(noms()).toEqual(['Le pack de Flip']);
    expect(screen.getByText(/Les packs vus la dernière fois, mise à jour en cours/)).toBeTruthy();
    const b = screen.getByRole('button', { name: '📦 Installer ce pack : Le pack de Flip' }) as HTMLButtonElement;
    expect(grise(b)).toBe(true);
    expect(b.getAttribute('aria-describedby')).toBe('mods-pk-motif');
    relue({ packs: liste(), hors_ligne: false });
    await attendre();
    expect(noms()).toHaveLength(4);
    expect(screen.queryByText(/Les packs vus la dernière fois/)).toBeNull();
    expect(grise(screen.getByRole('button', { name: '📦 Installer ce pack : Le pack de Flip' }))).toBe(false);
  });

  it('CL-b : relue IDENTIQUE, la liste n’est pas réaffectée (rien ne bouge) ; un refus efface les packs gardés', async () => {
    f.gardes.mockImplementation(async () => ({ packs: liste(), hors_ligne: false, boutique: null, relire_dans_s: null, preparation_trop_longue: false }));
    await ouvrir();
    const ligne = lignes()[0];
    expect(screen.queryByText(/Les packs vus la dernière fois/)).toBeNull();
    expect(lignes()[0]).toBe(ligne);
    cleanup();
    f.packs.mockImplementation(async () => {
      throw { sorte: 'jeton_refuse', motif: 'Ton jeton a été refusé.' };
    });
    await ouvrir();
    expect(lignes()).toHaveLength(0);
  });

  it('lot CL : la liste gardée est lue EN MÊME TEMPS que la vraie (jamais avant elle) ; une vraie réponse arrivée la première passe devant', async () => {
    let gardesLus: (r: unknown) => void = () => {};
    f.gardes.mockImplementation(() => new Promise((ok) => (gardesLus = ok)));
    await ouvrir();
    // Le cache n'a pas répondu : la vraie liste est déjà demandée, et montrée.
    expect(f.packs).toHaveBeenCalled();
    expect(noms()).toHaveLength(4);
    // Le cache répond après : rien ne change (jamais une liste gardée par-dessus la vraie).
    gardesLus({ packs: [famille], hors_ligne: false, boutique: null, relire_dans_s: null, preparation_trop_longue: false });
    await attendre();
    expect(noms()).toHaveLength(4);
    expect(document.getElementById('mods-pk-motif')?.textContent).toBe('');
  });

  it('lot CL (U2, U3) : hors ligne, la liste est relue toute seule (jamais pendant une partie, plus rien une fois quittée) ; la ligne d’état reste à sa place', async () => {
    vi.useFakeTimers();
    simu.horsLigne = true;
    await ouvrir();
    const ligne = document.getElementById('mods-pk-motif');
    expect(ligne?.textContent).toContain('Frogtend réessaie tout seul');
    const lus = () => f.packs.mock.calls.length;
    const avant = lus();
    simu.enPartie = true;
    await vi.advanceTimersByTimeAsync(RELECTURE_VERDICTS_MS + 10);
    expect(lus()).toBe(avant);
    simu.enPartie = false;
    simu.horsLigne = false;
    await vi.advanceTimersByTimeAsync(RELECTURE_VERDICTS_MS + 10);
    expect(lus()).toBeGreaterThan(avant);
    await attendre();
    // Revenu en ligne : la MÊME ligne (jamais remontée), vide ; plus de relecture toute seule.
    expect(document.getElementById('mods-pk-motif')).toBe(ligne);
    expect(ligne?.textContent).toBe('');
    const apres = lus();
    await vi.advanceTimersByTimeAsync(3 * RELECTURE_VERDICTS_MS);
    expect(lus()).toBe(apres);
    // Quittée hors ligne : plus rien.
    cleanup();
    simu.horsLigne = true;
    await ouvrir();
    const n = lus();
    cleanup();
    await vi.advanceTimersByTimeAsync(3 * RELECTURE_VERDICTS_MS);
    expect(lus()).toBe(n);
    vi.useRealTimers();
  });

  it('lot CL (I2) : un quota (429) sur la relecture laisse les packs gardés, marqués avec le motif, sans action', async () => {
    f.gardes.mockImplementation(async () => ({ packs: [famille], hors_ligne: false, boutique: null, relire_dans_s: null, preparation_trop_longue: false }));
    f.packs.mockImplementation(async () => {
      throw { sorte: 'refus', motif: 'Nexus Mods a atteint sa limite de questions : réessaie vers 17:00.' };
    });
    await ouvrir();
    expect(noms()).toEqual(['Le pack de Flip']);
    expect(document.getElementById('mods-pk-motif')?.textContent).toContain('réessaie vers 17:00');
    expect(document.getElementById('mods-pk-motif')?.textContent).toContain('rien ne s’installe');
    const b = screen.getByRole('button', { name: '📦 Installer ce pack : Le pack de Flip' }) as HTMLButtonElement;
    expect(b.disabled).toBe(false);
    expect(grise(b)).toBe(true);
    expect(b.getAttribute('aria-describedby')).toBe('mods-pk-motif');
    // Le geste est refusé (rien ne s'installe).
    await fireEvent.click(b);
    await attendre();
    expect(f.confirmer).not.toHaveBeenCalled();
  });

  it('lot CL (U4) : les packs gardés effacés (jeton refusé) : le focus qui y était n’est jamais perdu', async () => {
    let refuser: (e: unknown) => void = () => {};
    f.gardes.mockImplementation(async () => ({ packs: [famille], hors_ligne: false, boutique: null, relire_dans_s: null, preparation_trop_longue: false }));
    f.packs.mockImplementation(() => new Promise((_ok, ko) => (refuser = ko)));
    await ouvrir();
    const l = lignes()[0];
    (l.querySelector<HTMLElement>('[data-sorte="nom"]') ?? l).focus();
    refuser({ sorte: 'jeton_refuse', motif: 'Ton jeton a été refusé.' });
    await attendre();
    expect(lignes()).toHaveLength(0);
    expect(document.activeElement).not.toBe(document.body);
    expect(document.activeElement?.isConnected).toBe(true);
  });

  it('« 💾 Garder ma sélection comme pack » dans « Mes mods » : le nom se tape (proposé), privé, le refus montré', async () => {
    simu.poses = [{ cle: 'a', mod_nom: 'SkyUI', etat: 'installe', domaine: 'skyrimspecialedition', mod_id: 12604 }];
    adresse.url = new URL('http://localhost/triches?jeu=12&titre=Skyrim');
    render(PageTrichesEtMods);
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '💾 Garder ma sélection comme pack' }));
    await attendre();
    expect(String(f.demander.mock.calls[0][1] && (f.demander.mock.calls[0][1] as { valeur: string }).valeur)).toMatch(/^Mes mods Skyrim \d\d\/\d\d\/\d{4}$/);
    expect(f.garder.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 'Mon pack', 'prive', 'seb']);
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('choix d’installation');
    // 400 pack_invalide : le motif de Firehouse est montré.
    f.garder.mockImplementationOnce(async () => {
      throw { sorte: 'refus', motif: 'Firehouse refuse ce pack : choix inconnu' };
    });
    await fireEvent.click(screen.getByRole('button', { name: '💾 Garder ma sélection comme pack' }));
    await attendre();
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('Firehouse refuse ce pack : choix inconnu');
  });
});

describe('« 📦 Packs » au canapé', () => {
  it('installer, copier et partager à la manette ; « Renommer » n’est pas proposé (un champ de texte)', async () => {
    await ouvrir(true);
    await deplier(2);
    expect(screen.queryByRole('button', { name: '✏ Renommer' })).toBeNull();
    expect(screen.getByRole('button', { name: '👪 Partager avec la famille : ce pack est privé' })).toBeTruthy();
    expect(screen.getByText(/Pour renommer un de tes packs, passe par l’écran du PC/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '📦 Installer ce pack : Exemple Skyrim (Claude, à supprimer)' }));
    await attendre();
    expect(f.installer).toHaveBeenCalledTimes(1);
  });

  it('« Garder ma sélection » : le nom proposé, un seul « oui » (pas de champ de texte)', async () => {
    simu.poses = [{ cle: 'a', mod_nom: 'SkyUI', etat: 'installe', domaine: 'skyrimspecialedition', mod_id: 12604 }];
    adresse.url = new URL('http://localhost/taodbox/triches?jeu=12&titre=Skyrim');
    document.documentElement.setAttribute('data-taodbox', '');
    render(PageTrichesEtMods);
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '💾 Garder ma sélection comme pack' }));
    await attendre();
    expect(f.demander).not.toHaveBeenCalled();
    expect(String((f.confirmer.mock.calls[0][1] as { message: string }).message)).toContain('Nom : « Mes mods Skyrim');
    expect(f.garder.mock.calls[0][2]).toMatch(/^Mes mods Skyrim /);
  });
});

describe('MS3c : la carte « ⭐ Pack conseillé pour ta copie » (contrat 1.71, relevés réels)', () => {
  /** La liste telle que le cœur la rend (`PacksVus`), depuis un relevé réel de Firehouse. */
  const vus = (r: { packs: unknown[]; boutique: string }, x: Record<string, unknown> = {}) => ({
    packs: [...(r.packs as Record<string, unknown>[]).map((p) => ({ ...p, a_moi: false })), { ...packsReels.packs[0], a_moi: true }],
    hors_ligne: false,
    boutique: r.boutique,
    relire_dans_s: null,
    preparation_trop_longue: false,
    ...x,
  });
  const carte = () => screen.getByRole('region', { name: '⭐ Pack conseillé pour ta copie' });
  const bouton = () => within(carte()).getByRole('button', { name: '⭐ Installer le pack conseillé' }) as HTMLButtonElement;
  afterEach(() => vi.useRealTimers());

  it('prêt (Skyrim, copie Epic) : en tête des Packs avec ses retirés et ses presets, UN bouton ; les presets passent à l’installation ; la sélection revient sur le bouton', async () => {
    f.packs.mockImplementation(async () => vus(skyrimEpic));
    await ouvrir();
    expect(carte().textContent).toContain('✅ Prêt pour ta copie Epic Games.');
    expect(carte().textContent).toContain('7 mods laissés de côté');
    expect(carte().textContent).toContain('3 styles d’image au choix');
    // Jamais le motif brut d'un retiré sur la carte (il est dit dans l'accord).
    expect(carte().textContent).not.toContain('SKSE64');
    expect(within(carte()).getAllByRole('button')).toHaveLength(1);
    expect(grise(bouton())).toBe(false);
    bouton().focus();
    await fireEvent.click(bouton());
    await attendre();
    expect(f.installer.mock.calls[0].slice(0, 3)).toEqual([12, 'skyrimspecialedition', 'conseille']);
    expect(f.installer.mock.calls[0][3]).toEqual({ presets: skyrimEpic.packs[0].presets_au_choix, etiquette: 'Pack conseillé' });
    expect(document.activeElement).toBe(bouton());
  });

  it('la version compacte en tête de « Trouver des mods ▸ ⭐ Recommandés » (au bureau comme au canapé) : la phrase et le bouton, sans le détail', async () => {
    f.packs.mockImplementation(async () => vus(skyrimEpic));
    for (const canape of [false, true]) {
      adresse.url = new URL(`http://localhost${canape ? '/taodbox' : ''}/triches?jeu=12&titre=Skyrim`);
      if (canape) document.documentElement.setAttribute('data-taodbox', '');
      render(PageTrichesEtMods);
      await attendre();
      // Rien n'est posé : la page s'ouvre sur « Trouver des mods ▸ ⭐ Recommandés ».
      expect(screen.getByRole('tab', { name: '📚 Trouver des mods' }).getAttribute('aria-selected')).toBe('true');
      expect(carte().textContent).toContain('✅ Prêt pour ta copie Epic Games.');
      expect(carte().textContent).not.toContain('laissés de côté');
      await fireEvent.click(bouton());
      await attendre();
      expect(f.installer.mock.calls.at(-1)?.[2]).toBe('conseille');
      cleanup();
      document.documentElement.removeAttribute('data-taodbox');
    }
  });

  it('en préparation : « ⏳ Firehouse prépare… », bouton grisé avec son motif ; relu après `relire_dans_s`, puis prêt ; plus aucune relecture une fois la page quittée', async () => {
    vi.useFakeTimers();
    let n = 0;
    f.packs.mockImplementation(async () => (n++ < 2 ? vus(skyrimGogPrep, { relire_dans_s: 5 }) : vus(skyrimEpic)));
    await ouvrir();
    expect(carte().textContent).toContain('⏳ Firehouse prépare le pack pour ta copie…');
    expect(grise(bouton())).toBe(true);
    expect(document.getElementById(bouton().getAttribute('aria-describedby')!)?.textContent).toContain('cette page se met à jour toute seule');
    const avant = f.packs.mock.calls.length;
    await vi.advanceTimersByTimeAsync(4_000);
    expect(f.packs.mock.calls.length).toBe(avant);
    await vi.advanceTimersByTimeAsync(1_500);
    await attendre();
    expect(f.packs.mock.calls.length).toBe(avant + 1);
    expect(f.packs.mock.calls.at(-1)).toEqual([12, 'skyrimspecialedition', 'seb']);
    expect(carte().textContent).toContain('✅ Prêt pour ta copie Epic Games.');
    expect(grise(bouton())).toBe(false);
    // Toujours en préparation, puis la page quittée : la minuterie est arrêtée.
    n = 0;
    f.packs.mockImplementation(async () => vus(skyrimGogPrep, { relire_dans_s: 5 }));
    cleanup();
    await ouvrir();
    const lus = f.packs.mock.calls.length;
    cleanup();
    await vi.advanceTimersByTimeAsync(30_000);
    expect(f.packs.mock.calls.length).toBe(lus);
  });

  it('indisponible, ou préparation trop longue : le pack de base en une phrase (jamais le motif brut), installable, plus de relecture', async () => {
    vi.useFakeTimers();
    for (const r of [vus(skyrimGogIndispo), vus(skyrimGogPrep, { preparation_trop_longue: true })]) {
      f.packs.mockImplementation(async () => r);
      await ouvrir();
      expect(carte().textContent).toContain('Pack de base : ce qui ne marche pas sur ta copie sera sauté, avec la raison.');
      expect(carte().textContent).not.toContain('ce jeu ne sait pas encore poser');
      expect(carte().textContent).not.toContain('⏳');
      expect(grise(bouton())).toBe(false);
      const lus = f.packs.mock.calls.length;
      await vi.advanceTimersByTimeAsync(30_000);
      expect(f.packs.mock.calls.length).toBe(lus);
      cleanup();
    }
  });

  it('lot CL (U1) : dans « Trouver des mods », la carte d’un pack conseillé GARDÉ (pas encore relu) est grisée et dit pourquoi', async () => {
    f.gardes.mockImplementation(async () => vus(skyrimEpic));
    f.packs.mockImplementation(() => new Promise(() => {}));
    adresse.url = new URL('http://localhost/triches?jeu=12&titre=Skyrim');
    render(PageTrichesEtMods);
    await attendre();
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    expect(bouton().disabled).toBe(false);
    expect(grise(bouton())).toBe(true);
    expect(document.getElementById(bouton().getAttribute('aria-describedby')!)?.textContent).toBe(CONSEILLE_PROVISOIRE);
  });

  it('sans pack conseillé, ou hors ligne : aucune carte dans les Recommandés ; hors ligne, la carte des Packs est grisée avec le motif', async () => {
    f.packs.mockImplementation(async () => ({ packs: liste().filter((p) => p.id !== 'conseille'), hors_ligne: false }));
    await ouvrir();
    expect(screen.queryByRole('region', { name: '⭐ Pack conseillé pour ta copie' })).toBeNull();
    cleanup();
    f.packs.mockImplementation(async () => vus(skyrimEpic, { hors_ligne: true }));
    render(PageTrichesEtMods);
    await attendre();
    expect(screen.queryByRole('region', { name: '⭐ Pack conseillé pour ta copie' })).toBeNull();
    await fireEvent.click(screen.getByRole('tab', { name: '📦 Packs' }));
    await attendre();
    expect(grise(bouton())).toBe(true);
    expect(bouton().getAttribute('aria-describedby')).toBe('mods-pk-motif');
  });

  it('revue contrat : « en préparation » sans relecture prévue (hors ligne, pas de délai, relecture en erreur) : jamais « se met à jour toute seule » ; hors ligne, le motif hors ligne', async () => {
    vi.useFakeTimers();
    // Hors ligne : bouton grisé, son motif est celui de la page (hors ligne).
    f.packs.mockImplementation(async () => vus(skyrimGogPrep, { hors_ligne: true }));
    await ouvrir();
    expect(carte().textContent).not.toContain('⏳');
    expect(carte().textContent).not.toContain('toute seule');
    expect(grise(bouton())).toBe(true);
    expect(bouton().getAttribute('aria-describedby')).toBe('mods-pk-motif');
    cleanup();
    // En ligne, sans délai de relecture : le pack de base, installable.
    f.packs.mockImplementation(async () => vus(skyrimGogPrep));
    await ouvrir();
    expect(carte().textContent).toContain('Pack de base');
    expect(carte().textContent).not.toContain('toute seule');
    expect(grise(bouton())).toBe(false);
    cleanup();
    // La relecture prévue échoue : plus rien ne se mettra à jour tout seul, le pack de base.
    let n = 0;
    f.packs.mockImplementation(async () => {
      // Les deux lectures de l'ouverture (Recommandés, puis Packs), puis la relecture prévue.
      if (n++ >= 2) throw { sorte: 'reseau', motif: 'Pas de réseau.' };
      return vus(skyrimGogPrep, { relire_dans_s: 5 });
    });
    await ouvrir();
    expect(carte().textContent).toContain('⏳');
    await vi.advanceTimersByTimeAsync(6_000);
    await attendre();
    expect(n).toBe(3);
    expect(carte().textContent).not.toContain('⏳');
    expect(carte().textContent).not.toContain('toute seule');
  });

  it('revue UI : pendant l’installation, le bouton garde la sélection (aria-disabled, jamais `disabled`) ; un 2e clic ne relance rien', async () => {
    f.packs.mockImplementation(async () => vus(skyrimEpic));
    let finir = () => {};
    f.installer.mockImplementationOnce(() => new Promise((r) => (finir = () => r(null))));
    await ouvrir();
    bouton().focus();
    await fireEvent.click(bouton());
    await attendre();
    expect(f.installer).toHaveBeenCalledTimes(1);
    expect(bouton().disabled).toBe(false);
    expect(bouton().getAttribute('aria-disabled')).toBe('true');
    expect(document.activeElement).toBe(bouton());
    await fireEvent.click(bouton());
    await attendre();
    expect(f.installer).toHaveBeenCalledTimes(1);
    finir();
    await attendre();
    expect(bouton().getAttribute('aria-disabled')).toBeNull();
    expect(document.activeElement).toBe(bouton());
  });

  it('revue UI : après le pack conseillé installé depuis les Recommandés, « Mes mods » ET les Recommandés sont relus', async () => {
    f.packs.mockImplementation(async () => vus(skyrimEpic));
    render(PageTrichesEtMods);
    await attendre();
    expect(screen.getByRole('tab', { name: '📚 Trouver des mods' }).getAttribute('aria-selected')).toBe('true');
    const avant = f.installes.mock.calls.length;
    await fireEvent.click(bouton());
    await attendre();
    expect(f.installer).toHaveBeenCalledTimes(1);
    // Une lecture pour « Mes mods », une pour les Recommandés.
    expect(f.installes.mock.calls.length - avant).toBe(2);
  });
});

describe('Besoin 97 : « 📦 Installer les deux »', () => {
  const admin = { ...packsReels.packs[0], id: 'conseille_admin', nom: '⭐ Conseillé (admins)', auteur: { sorte: 'firehouse' }, a_moi: false, complete: 'conseille' };
  const NOM = '📦 Installer les deux : « ⭐ Conseillé (admins) » et « ⭐ Conseillé par Firehouse »';

  it('au bureau (Seb 31/12) : le bouton SUR LA LIGNE du pack qui en complète un autre, seulement, et il installe les deux', async () => {
    f.packs.mockImplementation(async () => ({ packs: [...liste(), admin], hors_ligne: false }));
    await ouvrir();
    // Sur sa ligne, sans rien choisir d'abord ; aucun autre pack ne porte le bouton.
    const i = noms().indexOf('⭐ Conseillé (admins)');
    const tous = [...document.querySelectorAll('[data-les-deux]')];
    expect(tous).toHaveLength(1);
    expect(lignes()[i].contains(tous[0])).toBe(true);
    const b = within(lignes()[i]).getByRole('button', { name: NOM });
    expect(b.hasAttribute('disabled')).toBe(false);
    await fireEvent.click(b);
    await attendre();
    expect(f.lesDeux.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 'conseille_admin', 'conseille']);
    expect(f.installer).not.toHaveBeenCalled();
  });

  it('Seb 31/12 : la fiche du pack garde « 📦 Installer ce pack seul », qui n’installe que lui', async () => {
    f.packs.mockImplementation(async () => ({ packs: [...liste(), admin], hors_ligne: false }));
    await ouvrir();
    const i = noms().indexOf('⭐ Conseillé (admins)');
    await fireEvent.click(lignes()[i].querySelector<HTMLElement>('[data-sorte="nom"]')!);
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '📦 Installer ce pack seul : ⭐ Conseillé (admins)' }));
    await attendre();
    expect(f.installer).toHaveBeenCalledTimes(1);
    expect(f.lesDeux).not.toHaveBeenCalled();
  });

  it('le pack complété absent de la liste (invisible) : pas de bouton', async () => {
    f.packs.mockImplementation(async () => ({ packs: [...liste().filter((p) => p.id !== 'conseille'), admin], hors_ligne: false }));
    await ouvrir();
    const i = noms().indexOf('⭐ Conseillé (admins)');
    await fireEvent.click(lignes()[i].querySelector<HTMLElement>('[data-sorte="nom"]')!);
    await attendre();
    expect(screen.queryByRole('button', { name: /Installer les deux/ })).toBeNull();
  });

  it('au canapé : le même bouton dans la ligne dépliée (A)', async () => {
    f.packs.mockImplementation(async () => ({ packs: [...liste(), admin], hors_ligne: false }));
    await ouvrir(true);
    await deplier(noms().indexOf('⭐ Conseillé (admins)'));
    await fireEvent.click(screen.getByRole('button', { name: NOM }));
    await attendre();
    expect(f.lesDeux.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 'conseille_admin', 'conseille']);
  });

  it('hors ligne : le bouton est grisé (aria-disabled) et ne fait rien', async () => {
    simu.horsLigne = true;
    f.packs.mockImplementation(async () => ({ packs: [...liste(), admin], hors_ligne: true }));
    await ouvrir();
    const i = noms().indexOf('⭐ Conseillé (admins)');
    await fireEvent.click(lignes()[i].querySelector<HTMLElement>('[data-sorte="nom"]')!);
    await attendre();
    const b = screen.getByRole('button', { name: NOM });
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    await attendre();
    expect(f.lesDeux).not.toHaveBeenCalled();
  });
});
