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
import type { PackModsPc } from '$lib/api';

const simu = vi.hoisted(() => ({ enPartie: false, horsLigne: false, poses: [] as unknown[] }));
const f = vi.hoisted(() => ({
  packs: vi.fn(),
  installer: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ poses: ['SkyUI'], deja: [], sautes: [], aActiver: [] })),
  copier: vi.fn(async (..._a: unknown[]) => ({ ...pack1.pack, id: '3', nom: 'Exemple (copie)', a_moi: true })),
  modifier: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ etat: 'fait', pack: pack1.pack })),
  supprimer: vi.fn(async (..._a: unknown[]) => {}),
  pack: vi.fn(async (..._a: unknown[]) => ({ ...pack1.pack, a_moi: true })),
  garder: vi.fn(async (..._a: unknown[]) => ({ pack: { ...pack1.pack, a_moi: true }, choix_inconnus: 1 })),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  demander: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'Mon pack'),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  risque: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null })),
}));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  estErreurCoeur: () => false,
  adresseVignetteMod: () => '',
  api: {
    modsInstalles: async () => structuredClone(simu.poses),
    jeuTriches: async () => ({ mods: [] }),
    modsVortexEtat: async () => null,
    modsAnciensLire: async () => null,
    modsPcJeuNexus: async () => ({ etat: 'pret', domaine: 'skyrimspecialedition', nom: 'Skyrim Special Edition', candidats: [] }),
    modsPcPacks: (...a: unknown[]) => f.packs(...a),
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
vi.mock('$lib/ludotheque/jeu.svelte', () => ({
  lancementImpossible: () => simu.enPartie,
  modsPcPossibles: () => true,
  retirerModPose: async () => true,
  installerModPropose: async () => true,
}));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: { charge: true, jeux: {} } }));
vi.mock('./installPack', () => ({ installerPack: (...a: unknown[]) => f.installer(...a) }));
vi.mock('$lib/web', () => ({ ouvrirPageWeb: async () => {} }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/mods?jeu=12&titre=Skyrim&sorte=pc') }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageModsPc from './PageModsPc.svelte';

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
  adresse.url = new URL(`http://localhost${canape ? '/taodbox' : ''}/mods?jeu=12&titre=Skyrim&sorte=pc`);
  if (canape) document.documentElement.setAttribute('data-taodbox', '');
  render(PageModsPc);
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
  it('Seb, 08/12 : un jeu à anti-triche — la phrase du cœur en tête de l’onglet Packs, au bureau comme au canapé', async () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.risque.mockImplementation(async () => ({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: phrase }));
    for (const canape of [false, true]) {
      await ouvrir(canape);
      expect(screen.getByLabelText('Les packs de mods de ce jeu').textContent).toContain(phrase);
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
    expect(f.installer.mock.calls[0]).toEqual([12, 'skyrimspecialedition', '9']);
  });

  it('un pack de Firehouse ou d’un autre : « Copier dans mes packs », jamais « Supprimer » ni « Renommer »', async () => {
    await ouvrir();
    // Le premier pack (⭐) est dans la colonne de détail.
    expect(screen.getByRole('heading', { name: '⭐ Conseillé par Firehouse' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: '🗑 Supprimer' })).toBeNull();
    expect(screen.queryByRole('button', { name: '✏ Renommer' })).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier dans mes packs' }));
    await attendre();
    expect(f.copier.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 'conseille', 'seb']);
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('ajouté à tes packs');
    expect(f.packs).toHaveBeenCalledTimes(2);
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
    expect(b.disabled).toBe(true);
    expect(b.getAttribute('aria-describedby')).toBe('mods-pk-motif');
  });

  it('« 💾 Garder ma sélection comme pack » dans « Mes mods » : le nom se tape (proposé), privé, le refus montré', async () => {
    simu.poses = [{ cle: 'a', mod_nom: 'SkyUI', etat: 'installe', domaine: 'skyrimspecialedition', mod_id: 12604 }];
    adresse.url = new URL('http://localhost/mods?jeu=12&titre=Skyrim&sorte=pc');
    render(PageModsPc);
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
    adresse.url = new URL('http://localhost/taodbox/mods?jeu=12&titre=Skyrim&sorte=pc');
    document.documentElement.setAttribute('data-taodbox', '');
    render(PageModsPc);
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '💾 Garder ma sélection comme pack' }));
    await attendre();
    expect(f.demander).not.toHaveBeenCalled();
    expect(String((f.confirmer.mock.calls[0][1] as { message: string }).message)).toContain('Nom : « Mes mods Skyrim');
    expect(f.garder.mock.calls[0][2]).toMatch(/^Mes mods Skyrim /);
  });
});
