// 🧩 M2c : « Tous les mods » sur la page des mods d'un jeu PC (servis page par page par Firehouse, contrat 1.62) — le
// sélecteur « Mes mods | Tous les mods (total) », les onglets du serveur, « Voir N de plus » chez Firehouse (un mod déjà
// affiché écarté), la recherche ≈ 800 ms après la dernière frappe (réponses dépassées jetées), la relecture des verdicts
// PAR mod sans bouger l'ordre (arrêtée en quittant la page ou pendant une partie), le jeu de Nexus à choisir, la vignette
// (taille fixe, alt vide), et le canapé (pas de recherche, LB / RB, paquets de 25).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import lecture1 from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-tous-lecture1.json';
import recommandes from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-recommandes-4415.json';
import savoirAvert from '../../../src-tauri/fixtures/nexus162/savoir-cyberpunk-4415-avertissement-re.json';
import eldenringPresent from '../../../src-tauri/fixtures/nexus167/savoir-fictif-eldenring-present.json';
import kh2 from '../../../src-tauri/fixtures/nexus162/demande-post-kh2-pret-sans-pose.json';
import re2Post from '../../../src-tauri/fixtures/nexus162/demande-post-re2-en-preparation.json';
import re2Attente from '../../../src-tauri/fixtures/nexus162/demande-get-re2-en-attente.json';
import re2Pret from '../../../src-tauri/fixtures/nexus162/demande-get-re2-pret.json';
import survivorEchec from '../../../src-tauri/fixtures/nexus162/demande-get-survivor-echec.json';
import reco170 from '../../../src-tauri/fixtures/nexus170/mods-cyberpunk-recommandes-200.json';
import recoVisuels170 from '../../../src-tauri/fixtures/nexus170/mods-cyberpunk-recommandes-visuels-200.json';
import tousArchive170 from '../../../src-tauri/fixtures/nexus170/mods-cyberpunk-tous-q-archive-200.json';
import tousApparence170 from '../../../src-tauri/fixtures/nexus170/mods-cyberpunk-tous-q-archive-apparence-200.json';
import tousTraductions170 from '../../../src-tauri/fixtures/nexus170/mods-cyberpunk-tous-traductions-200.json';
import khCollection from '../../../src-tauri/fixtures/nexus179/jeux-nexus-kh-31851.json';
import khLocaux from '../../../src-tauri/fixtures/nexus179/locaux-kh2fm.json';
import type { EntreeCollectionPc, JeuNexusPc, ListeModsPc, ModInstalle, ModPcNexus, SavoirModsPc } from '$lib/api';

const simu = vi.hoisted(() => ({
  enPartie: false,
  tele: { charge: true, jeux: {} },
  pc: { dossierAnciensMods: '' },
  jeu: null as unknown,
  savoir: null as unknown,
  poses: [] as unknown[],
  /** MS2 : les mods proposés par Firehouse (contrat 1.19), montrés en tête des Recommandés. */
  proposes: [] as unknown[],
}));
const f = vi.hoisted(() => ({
  liste: vi.fn(),
  /** CL-b : la première page gardée pour ce profil (`null` d'office : rien de gardé). */
  gardee: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  jeuNexus: vi.fn(),
  savoir: vi.fn(),
  installer: vi.fn(async (..._a: unknown[]) => true),
  retirer: vi.fn(async (..._a: unknown[]) => true),
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  toast: vi.fn(),
  ouvrirPage: vi.fn(async (..._a: unknown[]) => {}),
  demande: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  demander: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  // Le risque du cœur (`mods_risque`) : en erreur d'office (le bandeau se replie alors sur la phrase du savoir).
  risque: vi.fn(async (..._a: unknown[]): Promise<unknown> => { throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' }; }),
  modsInstalles: vi.fn(async (..._a: unknown[]): Promise<unknown> => structuredClone(simu.poses)),
  jeuTriches: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ mods: structuredClone(simu.proposes) })),
  installerPropose: vi.fn(async (..._a: unknown[]) => true),
  /** MS3b : le clavier à la manette (fenêtre maison `saisir`), simulé : rend le texte « tapé ». */
  saisir: vi.fn(async (..._a: unknown[]): Promise<string | null> => null),
  /** Contrat 1.79 partie D : les mods locaux (aucun d'office) et le plan d'une archive (`inconnu`, comme le réel). */
  locaux: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ mods: [], garde_le_ms: null, hors_ligne: false })),
  planLocal: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ etat: 'arret', message: 'Impossible de le dire avant d’avoir vu les fichiers du mod.', cause: 'inconnu' })),
}));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
  adresseVignetteMod: (d: string, m: number, e: string, l: number) => `http://vignette.localhost/${d}/${m}/${e}?largeur=${l}`,
  api: {
    modsInstalles: (...a: unknown[]) => f.modsInstalles(...a),
    jeuTriches: (...a: unknown[]) => f.jeuTriches(...a),
    modsVortexEtat: async () => null,
    modsAnciensLire: async () => null,
    modsPcJeuNexus: (...a: unknown[]) => f.jeuNexus(...a),
    modsPcSavoir: (...a: unknown[]) => f.savoir(...a),
    modsPcListe: (...a: unknown[]) => f.liste(...a),
    modsPcListeGardee: (...a: unknown[]) => f.gardee(...a),
    modsPcDemande: (...a: unknown[]) => f.demande(...a),
    modsPcDemander: (...a: unknown[]) => f.demander(...a),
    modsRisque: (...a: unknown[]) => f.risque(...a),
    modsPcLocaux: (...a: unknown[]) => f.locaux(...a),
    modsPcLocalPlan: (...a: unknown[]) => f.planLocal(...a),
  },
}));
vi.mock('$lib/reglages/choixDossier', () => ({ choisirDossierAnciensMods: async () => null }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  choisir: (...a: unknown[]) => f.choisir(...a),
  saisir: (...a: unknown[]) => f.saisir(...a),
  informer: async () => {},
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' }, profil: {}, pc: simu.pc }, reglerPc: async () => {} }));
// TM1 : la coquille « 🎯 Triches et mods » monte la page des mods ; son onglet Triches est remplacé par une page factice.
vi.mock('./PageTriches.svelte', async () => ({ default: (await import('./essaisPageTriches.svelte')).default }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(async () => {}), replaceState: vi.fn() }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({
  lancementImpossible: () => simu.enPartie,
  partie: { enJeu: null },
  modsPcPossibles: () => true,
  restesModsPc: async () => false,
  retirerModPose: (...a: unknown[]) => f.retirer(...a),
  installerModPropose: (...a: unknown[]) => f.installerPropose(...a),
}));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu.tele }));
vi.mock('./installNexus', () => ({ installerModNexus: (...a: unknown[]) => f.installer(...a), nomParFirehouse: async () => null }));
vi.mock('$lib/web', () => ({ ouvrirPageWeb: (...a: unknown[]) => f.ouvrirPage(...a) }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/triches?jeu=12&titre=Cyberpunk') }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageTrichesEtMods from './PageTrichesEtMods.svelte';
import ChoixSousJeu from './ChoixSousJeu.svelte';
import { appliquer } from '$lib/taodbox/manette.svelte';
import { ATTENTE_SAVOIR, ModsNexusJeu } from './modsNexus.svelte';
import { estRelectureTropTot, RELECTURE_TROP_TOT, RELECTURE_VERDICTS_MS } from './modsNexus';
import { oublierDeplisGardes } from './modsLocaux.svelte';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

/** Lot CL (U5) : grisé = `disabled` ou `aria-disabled="true"` (focalisable, la manette ne le saute pas). */
const grise = (b: HTMLElement) => (b as HTMLButtonElement).disabled || b.getAttribute('aria-disabled') === 'true';

/** Le texte du refus du cœur (nexus_relais.rs, `RELECTURE_TROP_TOT`). */
const TROP_TOT_COEUR = 'La compatibilité de ces mods est encore en cours de vérification chez Firehouse : relis la page dans quelques secondes.';

Element.prototype.scrollIntoView = () => {};
vi.spyOn(history, 'back').mockImplementation(() => {});

const copie = <T>(x: T): T => JSON.parse(JSON.stringify(x));
const mod = (id: number, x: Partial<ModPcNexus> = {}): ModPcNexus => ({ mod_id: id, nom: `Mod ${id}`, endorsements: 10, telechargements: 100, fiche_fr: null, ...x });
const page = (mods: ModPcNexus[], x: Partial<ListeModsPc> = {}): ListeModsPc => ({ total: mods.length, offset: 0, count: mods.length, version_jeu_reconnue: '2.5', verifications_en_cours: 0, mods, ...x });

async function attendre() {
  for (let i = 0; i < 12; i++) {
    await tick();
    await Promise.resolve();
  }
}
async function ouvrir(canape = false) {
  adresse.url = new URL(`http://localhost${canape ? '/taodbox' : ''}/triches?jeu=12&titre=Cyberpunk`);
  if (canape) document.documentElement.setAttribute('data-taodbox', '');
  render(PageTrichesEtMods);
  await attendre();
  await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
  await attendre();
}
const lignes = () => [...document.querySelectorAll<HTMLElement>('li[data-cle]')];
/** M2d : le paragraphe d'avancement d'une demande (sélectionnable quand il n'y a plus de bouton). */
const avancement = () => document.querySelector<HTMLElement>('p[aria-live][tabindex="-1"]');
const noms = () => lignes().map((l) => l.querySelector('[data-sorte="nom"]')?.textContent?.trim());

beforeEach(() => {
  oublierDeplisGardes();
  simu.enPartie = false;
  simu.poses = [];
  simu.proposes = [];
  simu.jeu = { etat: 'pret', domaine: 'cyberpunk2077', nom: 'Cyberpunk 2077', candidats: [] } satisfies JeuNexusPc;
  simu.savoir = { etat: 'a_confirmer', refus: null, version_exe: '3.0.76', sauvegardes: 'Prudence.' } satisfies SavoirModsPc;
  for (const x of Object.values(f)) x.mockClear();
  f.jeuNexus.mockImplementation(async () => structuredClone(simu.jeu));
  f.savoir.mockImplementation(async () => structuredClone(simu.savoir));
  f.demande.mockImplementation(async () => null);
  f.demander.mockImplementation(async () => null);
  f.confirmer.mockImplementation(async () => true);
  f.modsInstalles.mockImplementation(async () => structuredClone(simu.poses));
  f.jeuTriches.mockImplementation(async () => ({ mods: structuredClone(simu.proposes) }));
  f.installerPropose.mockImplementation(async () => true);
  f.saisir.mockImplementation(async () => null);
  f.gardee.mockImplementation(async () => null);
  f.risque.mockImplementation(async (..._a: unknown[]): Promise<unknown> => { throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' }; });
  f.liste.mockImplementation(async (_id: number, _d: string, liste: string) =>
    liste === 'tous' ? copie({ ...lecture1, total: 24713 }) : liste === 'recommandes' ? copie(recommandes) : page([]),
  );
  document.documentElement.removeAttribute('data-taodbox');
});
/** TM1 : au canapé, un onglet de la liste (sous la barre du haut) se choisit à la croix, puis A (LB / RB sont à la barre
 * du haut de « 🎯 Triches et mods »). */
async function choisirSous(nom: RegExp) {
  within(screen.getByRole('tablist', { name: 'Sortes de mods' })).getByRole('tab', { name: nom }).focus();
  appliquer('valider');
  await attendre();
}

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  document.documentElement.removeAttribute('data-taodbox');
});

describe('« Tous les mods » au bureau', () => {
  it('MS2 : la barre d’onglets du haut, « 📚 Trouver des mods » (sans total) choisi, les recommandés d’abord, le total sur l’onglet « Tous » ; « 🧩 Installés » reste la liste d’avant', async () => {
    await ouvrir();
    const barre = screen.getByRole('tablist', { name: 'Triches et mods de ce jeu' });
    expect(within(barre).getAllByRole('tab').map((t) => t.textContent?.trim())).toEqual(['🧩 Installés', '📚 Trouver des mods', '📦 Packs', '🎯 Triches']);
    // MS1 (s, Seb 13/12) : le total n'est plus dans la barre, seulement sur l'onglet « 📚 Tous ».
    const sel = within(barre).getByRole('tab', { name: '📚 Trouver des mods' });
    expect(sel.getAttribute('aria-selected')).toBe('true');
    expect(sel.textContent?.trim()).toBe('📚 Trouver des mods');
    // Le contenu est le panneau de l'onglet choisi.
    const panneau = screen.getByRole('tabpanel');
    expect(sel.getAttribute('aria-controls')).toBe(panneau.id);
    expect(panneau.getAttribute('aria-labelledby')).toBe(sel.id);
    // CL-a (18/12) : « Tous » n'est plus lu à l'ouverture (seulement à son affichage) : sans page gardée, « 📚 Tous »
    // sans nombre — jamais un nombre inventé.
    expect(f.liste.mock.calls.map((c) => [c[2], c[3], c[4]])).toEqual([['recommandes', 0, 50]]);
    expect(within(screen.getByRole('tablist', { name: 'Sortes de mods' })).getAllByRole('tab').map((t) => t.textContent?.trim())).toEqual(['⭐ Recommandés (3)', '🔧 Essentiels', '📚 Tous']);
    expect(noms()).toEqual(recommandes.mods.map((m) => m.nom));
    expect(screen.getByText(/préparée par l’IA, pas encore relue par un admin/)).toBeTruthy();
    // La vignette : taille fixe, décorative, servie par le cœur (jamais l'adresse de Nexus).
    const img = lignes()[0].querySelector('img')!;
    expect(img.getAttribute('alt')).toBe('');
    expect(img.getAttribute('loading')).toBe('lazy');
    expect(img.getAttribute('src')).toBe(`http://vignette.localhost/cyberpunk2077/107/${recommandes.mods[0].image_empreinte}?largeur=160`);
    // Retour à « Installés » : la liste d'avant ; le focus reste sur l'onglet (cliqué, le navigateur le lui donne).
    screen.getByRole('tab', { name: '🧩 Installés' }).focus();
    await fireEvent.click(screen.getByRole('tab', { name: '🧩 Installés' }));
    await attendre();
    expect(screen.getByRole('tab', { name: '🧩 Installés' }).getAttribute('aria-selected')).toBe('true');
    expect(screen.getByRole('region', { name: 'Où en sont les mods' })).toBeTruthy();
    expect(document.activeElement?.textContent?.trim()).toBe('🧩 Installés');
  });

  it('MS2 : la fiche d’un mod n’a plus de « 🌐 Voir sur Nexus Mods » (bureau et canapé) ; rien ne s’ouvre dans le navigateur', async () => {
    await ouvrir();
    const fiche = screen.getByRole('complementary', { name: 'Fiche du mod' });
    expect(within(fiche).getByRole('heading', { name: recommandes.mods[0].nom })).toBeTruthy();
    expect(within(fiche).queryByRole('button', { name: /Voir sur Nexus/ })).toBeNull();
    expect(screen.queryByText(/Voir sur Nexus Mods/)).toBeNull();
    cleanup();
    await ouvrir(true);
    const nom = lignes()[0].querySelector<HTMLElement>('[data-sorte="nom"]')!;
    nom.focus();
    appliquer('valider');
    await attendre();
    expect(nom.getAttribute('aria-expanded')).toBe('true');
    expect(document.getElementById(nom.getAttribute('aria-controls')!)?.textContent).not.toContain('Voir sur Nexus');
    expect(f.ouvrirPage).not.toHaveBeenCalled();
  });

  it('un mod posé depuis « Tous les mods » apparaît en revenant sur « Mes mods » (relue ; Seb 06/12, Cyber Engine Tweaks)', async () => {
    await ouvrir();
    // La pose s'est faite pendant qu'on était sur « Tous les mods » : le disque a changé.
    simu.poses = [{ cle: 'cet-cle', mod_nom: 'Cyber Engine Tweaks', fichier: 'cet.zip', pose_le: '1', etat: 'installe', fichiers: [] }];
    await fireEvent.click(screen.getByRole('tab', { name: '🧩 Installés' }));
    await attendre();
    expect([...document.querySelectorAll('li[data-cle] [data-sorte="nom"]')].map((n) => n.textContent?.trim())).toContain('Cyber Engine Tweaks');
    simu.poses = [];
  });

  it('l’onglet « Tous » (déjà lu : pas redemandé) dit les verdicts, jamais vert pendant la vérification', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(f.liste).toHaveBeenCalledTimes(2);
    expect(noms()).toEqual(lecture1.mods.map((m) => m.nom));
    expect(within(lignes()[0]).getByText('⏳ Vérification en cours…')).toBeTruthy();
    expect(screen.queryByText('✅ Marche avec ta version')).toBeNull();
    expect(screen.getByText('⏳ Vérification de la compatibilité en cours chez Firehouse…')).toBeTruthy();
    expect(within(lignes()[1]).getByText('Pas encore de fiche en français')).toBeTruthy();
    // Les tris (au bureau).
    expect(screen.getByRole('group', { name: 'Trier' })).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Les plus téléchargés' }));
    await attendre();
    expect(f.liste.mock.calls.at(-1)?.slice(2)).toEqual(['tous', 0, 50, null, 'downloads', null]);
  });

  // Forme SIMULÉE (aucun exemple réel d'une liste servie avec `version_jeu_reconnue: null`).
  it('MS1 : version du jeu non reconnue — la raison commune dite UNE fois en tête, chaque ligne et la fiche gardent le mot court ; un ✅ : « mods marqués ❔ »', async () => {
    const inconnue = { compatible: null, certitude: null, raison: 'exe 1.6.1170 pas encore rattaché' };
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) =>
      liste === 'tous'
        ? page([mod(1, { compatibilite: inconnue }), mod(2, { compatibilite: inconnue }), mod(3, { compatibilite: { compatible: true, certitude: 'haute', raison: 'toutes versions' } })], { version_jeu_reconnue: null })
        : page([]),
    );
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(screen.getAllByText('❔ Version du jeu non reconnue : compatibilité inconnue pour les mods marqués ❔ (exe 1.6.1170 pas encore rattaché).')).toHaveLength(1);
    expect(within(lignes()[0]).getByText('❔ Compatibilité inconnue')).toBeTruthy();
    expect(within(lignes()[1]).getByText('❔ Compatibilité inconnue')).toBeTruthy();
    // La fiche (colonne de détail, mod 1) : le mot court, sans la raison redite.
    expect(document.body.textContent).not.toContain('❔ Compatibilité inconnue — ');
    expect(document.body.textContent?.split('exe 1.6.1170 pas encore rattaché').length).toBe(2);
  });

  it('« Voir 50 de plus » demande la page suivante chez Firehouse et écarte un mod déjà affiché ; le focus va au premier ajouté', async () => {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string, offset: number) => {
      if (liste !== 'tous') return page([]);
      if (offset === 0) return page([mod(1), mod(2)], { total: 5 });
      return page([mod(2), mod(3), mod(4)], { total: 5, offset });
    });
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: 'Voir 3 de plus' }));
    await attendre();
    expect(f.liste.mock.calls.at(-1)?.slice(2, 5)).toEqual(['tous', 2, 50]);
    expect(noms()).toEqual(['Mod 1', 'Mod 2', 'Mod 3', 'Mod 4']);
    expect(document.activeElement?.textContent?.trim()).toBe('Mod 3');
    // Firehouse a SERVI 5 mods (un en double) : plus rien à demander, jamais un bouton qui ne ferait rien.
    expect(screen.queryByRole('button', { name: /de plus/ })).toBeNull();
  });

  it('0.246.3 : la recherche part ≈ 800 ms après la dernière frappe, à partir de 3 caractères (une seule question)', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    vi.useFakeTimers();
    const champ = screen.getByRole('searchbox', { name: 'Chercher un mod' });
    // L'aide courte sous le champ, lue avec lui.
    expect(document.getElementById(champ.getAttribute('aria-describedby')!)?.textContent).toBe('La recherche cherche le mot entier (ex. « archive », pas « arch »).');
    const avant = f.liste.mock.calls.length;
    await fireEvent.input(champ, { target: { value: 'a' } });
    await fireEvent.input(champ, { target: { value: 'ar' } });
    // Moins de 3 caractères : rien ne part, même longtemps après.
    await vi.advanceTimersByTimeAsync(2_000);
    expect(f.liste.mock.calls.length).toBe(avant);
    await fireEvent.input(champ, { target: { value: 'arc' } });
    await vi.advanceTimersByTimeAsync(500);
    await fireEvent.input(champ, { target: { value: 'arch' } });
    await vi.advanceTimersByTimeAsync(799);
    expect(f.liste.mock.calls.length).toBe(avant);
    await vi.advanceTimersByTimeAsync(2);
    expect(f.liste.mock.calls.length).toBe(avant + 1);
    expect(f.liste.mock.calls.at(-1)?.slice(2)).toEqual(['tous', 0, 50, 'arch', 'endorsements', null]);
  });

  it('0.246.3 : Entrée lance la recherche tout de suite (jamais sous 3 caractères)', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    vi.useFakeTimers();
    const champ = screen.getByRole('searchbox', { name: 'Chercher un mod' });
    const avant = f.liste.mock.calls.length;
    await fireEvent.input(champ, { target: { value: 'ar' } });
    await fireEvent.keyDown(champ, { key: 'Enter' });
    await vi.advanceTimersByTimeAsync(0);
    expect(f.liste.mock.calls.length).toBe(avant);
    await fireEvent.input(champ, { target: { value: 'archive' } });
    await fireEvent.keyDown(champ, { key: 'Enter' });
    await vi.advanceTimersByTimeAsync(0);
    expect(f.liste.mock.calls.length).toBe(avant + 1);
    expect(f.liste.mock.calls.at(-1)?.slice(2)).toEqual(['tous', 0, 50, 'archive', 'endorsements', null]);
    // La minuterie de la frappe ne la renvoie pas une seconde fois.
    await vi.advanceTimersByTimeAsync(2_000);
    expect(f.liste.mock.calls.length).toBe(avant + 1);
  });

  it('installer et retirer : la commande de la ligne ; un mod posé par Frogtend se retire', async () => {
    simu.poses = [{ cle: 'k', mod_nom: 'CET', fichier: 'x', pose_le: '1', etat: 'installe', fichiers: [], domaine: 'cyberpunk2077', mod_id: 107 } satisfies ModInstalle];
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) => (liste === 'recommandes' ? page([mod(107, { nom: 'CET' }), mod(4198, { nom: 'ArchiveXL' })]) : page([])));
    await ouvrir();
    const [premiere, seconde] = lignes();
    expect(within(premiere).getByText('✅ Posé par Frogtend')).toBeTruthy();
    await fireEvent.click(within(seconde).getByRole('button', { name: /^⬇ Installer/ }));
    await attendre();
    expect(f.installer).toHaveBeenCalledWith(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL', compatibilite: null }, expect.any(Map));
    // M2d : les noms des listes lues accompagnent l'installation (un prérequis sans fiche est dit par son nom).
    expect((f.installer.mock.calls[0][3] as Map<number, string>).get(107)).toBe('CET');
    await fireEvent.click(within(premiere).getByRole('button', { name: /^🗑 Retirer/ }));
    await attendre();
    expect(f.retirer).toHaveBeenCalledWith(12, expect.objectContaining({ cle: 'k' }));
  });

  it('revue MS2 : une seule installation à la fois sur la page (proposé par Firehouse / mod de Nexus), et chaque liste relue après l’autre', async () => {
    const fichier = { nom: 'x.zip', taille: 2048, sha256: null, url: 'https://github.com/a/b/releases/download/v1/x.zip', licence: 'MIT', licence_libre: true, pre_version: false, depot: 'a/b', depot_deplace: false, methode: 'extraire', cible: { base: 'jeu', dossier: '' }, a_confirmer: false, consignes_url: null };
    simu.proposes = [{ nom: 'Widescreen Fix', description: 'x', fichiers: [fichier] }];
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) => (liste === 'recommandes' ? page([mod(4198, { nom: 'ArchiveXL' })]) : page([])));
    await ouvrir();
    const propose = () => screen.getByRole('button', { name: /^⬇ Installer \(2048 o\) : Widescreen Fix/ }) as HTMLButtonElement;
    const nexus = () => within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }) as HTMLButtonElement;
    expect(propose().disabled).toBe(false);
    // Un mod de Nexus s'installe : le proposé est grisé ; fini, « Installés » est relu.
    let finir: (v: boolean) => void = () => {};
    f.installer.mockImplementation(() => new Promise<boolean>((r) => (finir = r)));
    const avantMs = f.jeuTriches.mock.calls.length;
    await fireEvent.click(nexus());
    await attendre();
    expect(propose().disabled).toBe(true);
    await fireEvent.click(propose());
    expect(f.installerPropose).not.toHaveBeenCalled();
    finir(true);
    await attendre();
    expect(propose().disabled).toBe(false);
    expect(f.jeuTriches.mock.calls.length).toBeGreaterThan(avantMs);
    // Un proposé s'installe : le mod de Nexus est grisé ; fini, les mods posés vus par Nexus sont relus.
    f.installer.mockImplementation(async () => true);
    let finir2: (v: boolean) => void = () => {};
    f.installerPropose.mockImplementation(() => new Promise<boolean>((r) => (finir2 = r)));
    const avantNx = f.modsInstalles.mock.calls.length;
    await fireEvent.click(propose());
    await attendre();
    expect(grise(nexus())).toBe(true);
    finir2(true);
    await attendre();
    expect(grise(nexus())).toBe(false);
    // ms relu (1) + nx relu (1) au moins.
    expect(f.modsInstalles.mock.calls.length).toBeGreaterThanOrEqual(avantNx + 2);
  });

  it('« ⛔ Ne marche pas avec ta version » : la ligne éteinte, « Installer » grisé, son motif désigné', async () => {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) =>
      liste === 'recommandes' ? page([mod(5, { nom: 'Vieux', compatibilite: { compatible: false, certitude: 'haute', raison: 'vise la 2.1' } })]) : page([]),
    );
    await ouvrir();
    const b = within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }) as HTMLButtonElement;
    expect(grise(b)).toBe(true);
    expect(document.getElementById(b.getAttribute('aria-describedby')!)?.textContent).toContain('⛔ Ne marche pas avec ta version');
    expect(lignes()[0].classList.contains('grise')).toBe(true);
  });

  it('une recherche oubliée en changeant d’onglet : « Tous » revient sans elle (jamais ses résultats sous un champ vide)', async () => {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string, _o: number, _c: number, q: string | null) =>
      liste === 'tous' ? page([mod(q ? 2 : 1, { nom: q ? `trouvé ${q}` : 'sans recherche' })], { total: 1 }) : page([]),
    );
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    vi.useFakeTimers();
    await fireEvent.input(screen.getByRole('searchbox', { name: 'Chercher un mod' }), { target: { value: 'arc' } });
    await vi.advanceTimersByTimeAsync(850);
    vi.useRealTimers();
    await attendre();
    expect(noms()).toEqual(['trouvé arc']);
    await fireEvent.click(screen.getByRole('tab', { name: /Recommandés/ }));
    await attendre();
    const avant = f.liste.mock.calls.length;
    const maintenant = Date.now();
    // 0.246.2 : « Tous » sans recherche a été reçu il y a moins de 30 s : réaffiché, rien n'est redemandé.
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(f.liste.mock.calls.length).toBe(avant);
    expect(noms()).toEqual(['sans recherche']);
    expect((screen.getByRole('searchbox', { name: 'Chercher un mod' }) as HTMLInputElement).value).toBe('');
    // Plus de 30 s après : relu chez Firehouse (sans la recherche).
    await fireEvent.input(screen.getByRole('searchbox', { name: 'Chercher un mod' }), { target: { value: 'arc' } });
    await new Promise((r) => setTimeout(r, 850));
    await attendre();
    await fireEvent.click(screen.getByRole('tab', { name: /Recommandés/ }));
    await attendre();
    const n = f.liste.mock.calls.length;
    const horloge = vi.spyOn(Date, 'now').mockReturnValue(maintenant + 31_000);
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    horloge.mockRestore();
    expect(f.liste.mock.calls.length).toBe(n + 1);
    expect(f.liste.mock.calls.at(-1)?.slice(2)).toEqual(['tous', 0, 50, null, 'endorsements', null]);
    expect(noms()).toEqual(['sans recherche']);
  });

  it('une page suivante qui échoue est dite', async () => {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string, offset: number) => {
      if (liste !== 'tous') return page([]);
      if (offset === 0) return page([mod(1)], { total: 9 });
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: /de plus/ }));
    await attendre();
    expect(String(f.toast.mock.calls.at(-1)?.[0])).toContain('Firehouse n’a pas répondu');
    expect(noms()).toEqual(['Mod 1']);
  });

  it('un savoir inconnu : on parcourt, on n’installe pas (motif désigné par le bouton grisé)', async () => {
    simu.savoir = { etat: 'inconnu', refus: null, version_exe: null, sauvegardes: null };
    await ouvrir();
    const b = within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }) as HTMLButtonElement;
    expect(grise(b)).toBe(true);
    expect(document.getElementById(b.getAttribute('aria-describedby')!)?.textContent).toContain('pas encore poser');
    // Sans version du jeu : « Tous » n'est pas demandé, et c'est dit.
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(f.liste.mock.calls.some((c) => c[2] === 'tous')).toBe(false);
    expect(screen.getByText(/pas pu lire la version de ton jeu/)).toBeTruthy();
  });

  it('Firehouse n’est pas sûr du jeu de Nexus : la personne choisit', async () => {
    simu.jeu = { etat: 'a_choisir', domaine: null, nom: null, candidats: [{ domaine: 'xcom2', nom: 'XCOM 2', certitude: 'moyenne' }] };
    f.choisir.mockImplementation(async (_t: unknown, options: unknown) => (options as { valeur: unknown }[])[0].valeur);
    f.jeuNexus.mockImplementationOnce(async () => structuredClone(simu.jeu)).mockImplementationOnce(async () => ({ etat: 'pret', domaine: 'xcom2', nom: 'XCOM 2', candidats: [] }));
    await ouvrir();
    expect(screen.getByText('Choisis d’abord le jeu sur Nexus Mods (ci-dessus).')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Choisir le jeu sur Nexus Mods' }));
    await attendre();
    // C4 : le choix d'un candidat, seul cas dit à Firehouse.
    expect(f.jeuNexus).toHaveBeenLastCalledWith(12, 'xcom2', 'XCOM 2', false, true);
    // CL-a : « Tous » n'est plus lu tant qu'il ne s'affiche pas : la dernière lecture est celle des recommandés.
    expect(f.liste.mock.calls.at(-1)?.slice(1, 3)).toEqual(['xcom2', 'recommandes']);
  });

  it('contrat 1.66 : un candidat trouvé par le titre le dit, et le choix dit à Firehouse est annoncé en une ligne', async () => {
    simu.jeu = { etat: 'a_choisir', domaine: null, nom: null, candidats: [{ domaine: 'skyrimspecialedition', nom: 'Skyrim Special Edition', certitude: 'moyenne', par: 'titre_reduit' }] };
    f.choisir.mockImplementation(async (_t: unknown, options: unknown) => (options as { valeur: unknown }[])[0].valeur);
    f.jeuNexus
      .mockImplementationOnce(async () => structuredClone(simu.jeu))
      .mockImplementationOnce(async () => ({ etat: 'pret', domaine: 'skyrimspecialedition', nom: 'Skyrim Special Edition', candidats: [], correspondance: 'proposee', correspondance_motif: null }));
    await ouvrir();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Choisir le jeu sur Nexus Mods' }));
    await attendre();
    const options = f.choisir.mock.calls.at(-1)?.[1] as { detail?: string }[];
    expect(options[0].detail).toBe('Firehouse n’en est pas sûr : il l’a trouvé seulement d’après le nom du jeu.');
    expect(f.toast).toHaveBeenCalledWith('Firehouse a retenu ton choix.', 'ok');
    expect(screen.queryByText(/Firehouse ne l’a pas reçu/)).toBeNull();
  });

  it('contrat 1.66 (U3, U4) : un choix que Firehouse n’a pas reçu reste dit près de « Changer de jeu Nexus » ; un candidat sans nom a un libellé neutre', async () => {
    simu.jeu = { etat: 'a_choisir', domaine: null, nom: null, candidats: [{ domaine: 'skyrimspecialedition', nom: '', certitude: 'moyenne', par: 'titre_reduit' }] };
    f.choisir.mockImplementation(async (_t: unknown, options: unknown) => (options as { valeur: unknown }[])[0].valeur);
    f.jeuNexus
      .mockImplementationOnce(async () => structuredClone(simu.jeu))
      .mockImplementationOnce(async () => ({ etat: 'pret', domaine: 'skyrimspecialedition', nom: null, candidats: [], correspondance: null, correspondance_motif: 'Ton accès à Firehouse a été révoqué.' }));
    await ouvrir();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Choisir le jeu sur Nexus Mods' }));
    await attendre();
    const options = f.choisir.mock.calls.at(-1)?.[1] as { libelle: string }[];
    expect(options[0].libelle).toBe('Un jeu de Nexus Mods (sans nom)');
    const ligne = screen.getByText('Ton choix est gardé sur ce PC, mais Firehouse ne l’a pas reçu : Ton accès à Firehouse a été révoqué.');
    expect(ligne.getAttribute('role')).toBe('status');
    expect(screen.getByRole('button', { name: '🔁 Changer de jeu Nexus' })).toBeTruthy();
    expect(f.toast).not.toHaveBeenCalledWith(expect.stringContaining('ne l’a pas reçu'), expect.anything());
  });

  it('contrat 1.66 (U1, C2) : un savoir inconnu pour la boutique du jeu le dit avec notre phrase, jamais le motif brut', async () => {
    simu.savoir = { etat: 'inconnu', refus: null, version_exe: null, sauvegardes: null, avertissement_pose: null, boutique: 'gog', boutiques: ['steam'], boutique_inconnue: true } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.getAllByText(/Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu \(il le sait pour celle de Steam\)\. Tu peux parcourir ses mods, pas les installer\./).length).toBeGreaterThan(0);
    expect(screen.queryByText(/savoir établi/)).toBeNull();
    // « Tous » : la boutique, pas « version illisible ».
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(screen.getByText(/La liste de tous les mods compatibles n’est donc pas disponible/)).toBeTruthy();
    expect(screen.queryByText(/pas pu lire la version de ton jeu/)).toBeNull();
  });
});

describe('« Tous les mods » au canapé', () => {
  it('pas de recherche, paquets de 25, les sous-onglets à la croix + A (TM1 : LB / RB sont à la barre du haut)', async () => {
    await ouvrir(true);
    expect(screen.queryByRole('searchbox')).toBeNull();
    // Pas de tri servi pour les Recommandés : aucun bouton de tri (jamais un tri inventé).
    expect(screen.queryByRole('group', { name: 'Trier' })).toBeNull();
    expect(f.liste.mock.calls[0].slice(2, 5)).toEqual(['recommandes', 0, 25]);
    await choisirSous(/Essentiels/);
    expect(screen.getByRole('tab', { name: /Essentiels/ }).getAttribute('aria-selected')).toBe('true');
    expect(f.liste.mock.calls.at(-1)?.slice(2, 5)).toEqual(['essentiels', 0, 25]);
    expect(screen.getByRole('tab', { name: '📚 Trouver des mods' }).getAttribute('aria-selected')).toBe('true');
  });

  it('MS2 : rien dans le jeu — au canapé, la page s’ouvre d’elle-même sur « Trouver des mods ▸ ⭐ Recommandés », la sélection sur la première ligne', async () => {
    adresse.url = new URL('http://localhost/taodbox/triches?jeu=12&titre=Cyberpunk');
    document.documentElement.setAttribute('data-taodbox', '');
    render(PageTrichesEtMods);
    await attendre();
    await attendre();
    expect(screen.getByRole('tab', { name: '📚 Trouver des mods' }).getAttribute('aria-selected')).toBe('true');
    expect(screen.getByRole('tab', { name: /Recommandés/ }).getAttribute('aria-selected')).toBe('true');
    expect(document.activeElement).toBe(lignes()[0].querySelector('[data-sorte="nom"]'));
  });

  it('revue MS2 : au canapé, A sur « Trouver des mods » dans la barre du haut — la sélection reste sur la barre, même quand la liste arrive', async () => {
    simu.poses = [{ cle: 'k', mod_nom: 'CET', fichier: 'x', pose_le: '1', etat: 'installe', fichiers: [] } satisfies ModInstalle];
    let rendre: (x: unknown) => void = () => {};
    f.liste.mockImplementation(() => new Promise((r) => (rendre = r)));
    adresse.url = new URL('http://localhost/taodbox/triches?jeu=12&titre=Cyberpunk');
    document.documentElement.setAttribute('data-taodbox', '');
    render(PageTrichesEtMods);
    await attendre();
    expect(screen.getByRole('tab', { name: '🧩 Installés' }).getAttribute('aria-selected')).toBe('true');
    screen.getByRole('tab', { name: '📚 Trouver des mods' }).focus();
    appliquer('valider');
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    rendre(copie(recommandes));
    await attendre();
    expect(lignes().length).toBeGreaterThan(0);
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
  });

  it('MS2 (relevé v) : le tri au canapé, dans « 📚 Tous » seulement (là où Firehouse le sert) : des boutons que A choisit', async () => {
    await ouvrir(true);
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    const tri = screen.getByRole('group', { name: 'Trier' });
    const boutons = within(tri).getAllByRole('button');
    // Les tris servis par l'API (endorsements, downloads, maj) : rien d'autre.
    expect(boutons.map((b) => b.getAttribute('aria-pressed'))).toEqual(['true', 'false', 'false']);
    const telecharges = within(tri).getByRole('button', { name: 'Les plus téléchargés' });
    // Atteint à la croix (un bouton dans l'ordre de la page, jamais retiré de la tabulation), A le presse.
    expect(telecharges.tabIndex).toBe(0);
    telecharges.focus();
    appliquer('valider');
    await attendre();
    expect(f.liste.mock.calls.at(-1)?.slice(2)).toEqual(['tous', 0, 25, null, 'downloads', null]);
    expect(within(screen.getByRole('group', { name: 'Trier' })).getByRole('button', { name: 'Les plus téléchargés' }).getAttribute('aria-pressed')).toBe('true');
  });
});

describe('MS3b : la recherche au canapé (le clavier à la manette)', () => {
  const chercher = () => screen.getByRole('button', { name: '🔎 Chercher' });
  async function ouvrirTous() {
    await ouvrir(true);
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
  }

  it('seulement là où Firehouse cherche (« 📚 Tous ») ; jamais un champ de saisie', async () => {
    await ouvrir(true);
    expect(screen.queryByRole('button', { name: '🔎 Chercher' })).toBeNull();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(chercher()).toBeTruthy();
    expect(screen.queryByRole('searchbox')).toBeNull();
  });

  it('A sur « 🔎 Chercher » ouvre le clavier ; au retour la recherche part TOUT DE SUITE, le texte est dit, la sélection revient sur « Chercher »', async () => {
    await ouvrirTous();
    vi.useFakeTimers();
    f.saisir.mockImplementation(async () => 'archive');
    const avant = f.liste.mock.calls.length;
    chercher().focus();
    appliquer('valider');
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(f.saisir).toHaveBeenCalledTimes(1);
    expect(f.saisir.mock.calls[0][0]).toBe('Chercher un mod');
    expect(f.saisir.mock.calls[0][1]).toMatchObject({ valeur: '', libelleValider: 'Chercher' });
    // Sans attendre la minuterie de la frappe (800 ms) : une seule question, tout de suite.
    expect(f.liste.mock.calls.length).toBe(avant + 1);
    expect(f.liste.mock.calls.at(-1)?.slice(2)).toEqual(['tous', 0, 25, 'archive', 'endorsements', null]);
    await vi.advanceTimersByTimeAsync(2_000);
    expect(f.liste.mock.calls.length).toBe(avant + 1);
    expect(screen.getByText('Recherche : « archive »')).toBeTruthy();
    expect(document.activeElement).toBe(chercher());
    // Rouvert : le clavier reçoit la recherche actuelle.
    f.saisir.mockImplementation(async () => null);
    appliquer('valider');
    await attendre();
    expect(f.saisir.mock.calls[1][1]).toMatchObject({ valeur: 'archive' });
    // Annulé : rien ne part, rien ne change.
    expect(f.liste.mock.calls.length).toBe(avant + 1);
    expect(screen.getByText('Recherche : « archive »')).toBeTruthy();
    expect(document.activeElement).toBe(chercher());
  });

  it('« ✕ » efface la recherche : la liste sans elle, la sélection sur « Chercher »', async () => {
    await ouvrirTous();
    const sansRecherche = noms();
    f.liste.mockImplementation(async () => page([mod(1, { nom: 'Archive XL' })]));
    f.saisir.mockImplementation(async () => 'archive');
    await fireEvent.click(chercher());
    await attendre();
    expect(noms()).toEqual(['Archive XL']);
    await fireEvent.click(screen.getByRole('button', { name: 'Effacer la recherche « archive »' }));
    await attendre();
    expect(screen.queryByText(/Recherche : «/)).toBeNull();
    // « Tous » sans recherche, lu il y a moins de 30 s : réaffiché tel quel (0.246.2), jamais les résultats d'avant.
    expect(noms()).toEqual(sansRecherche);
    expect(document.activeElement).toBe(chercher());
  });

  it('trop court : rien ne part, c’est dit ; sans résultat, le message de la liste vide cite la recherche', async () => {
    await ouvrirTous();
    f.saisir.mockImplementation(async () => 'ar');
    const avant = f.liste.mock.calls.length;
    await fireEvent.click(chercher());
    await attendre();
    expect(f.liste.mock.calls.length).toBe(avant);
    expect(screen.getByText(/« ar » est trop court/)).toBeTruthy();
    f.liste.mockImplementation(async () => page([]));
    f.saisir.mockImplementation(async () => 'zzzzz');
    await fireEvent.click(chercher());
    await attendre();
    expect(screen.queryByText(/est trop court/)).toBeNull();
    expect(screen.getByText('Aucun mod ne correspond à « zzzzz » : essaie un autre mot.')).toBeTruthy();
  });
});

describe('la relecture des verdicts (source seule)', () => {
  function source() {
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    return s;
  }

  it('relue au plus toutes les 30 s, verdicts mis à jour PAR mod sans bouger l’ordre ; arrêtée en quittant ou pendant une partie', async () => {
    vi.useFakeTimers();
    let relue = false;
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) => {
      if (liste !== 'tous') return page([]);
      if (!relue) return copie({ ...lecture1, total: 3 });
      return page(
        lecture1.mods.map((m) => ({ ...(m as ModPcNexus), compatibilite: { compatible: true, certitude: 'haute', raison: 'ok' } })).reverse(),
        { total: 3, verifications_en_cours: 0 },
      );
    });
    const s = source();
    await vi.advanceTimersByTimeAsync(0);
    s.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(0);
    const ordre = s.mods.map((m) => m.cle);
    const appels = f.liste.mock.calls.length;
    relue = true;
    await vi.advanceTimersByTimeAsync(30_000);
    expect(f.liste.mock.calls.length).toBe(appels);
    await vi.advanceTimersByTimeAsync(1_100);
    expect(f.liste.mock.calls.length).toBe(appels + 1);
    expect(f.liste.mock.calls.at(-1)?.slice(2, 5)).toEqual(['tous', 0, 50]);
    expect(s.mods.map((m) => m.cle)).toEqual(ordre);
    expect(s.mods.every((m) => m.mod.compatibilite?.compatible === true)).toBe(true);
    // Plus rien en cours : plus de relecture.
    await vi.advanceTimersByTimeAsync(120_000);
    expect(f.liste.mock.calls.length).toBe(appels + 1);
  });

  it('pendant une partie : pas de relecture ; en quittant la page : plus jamais', async () => {
    vi.useFakeTimers();
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) => (liste === 'tous' ? copie({ ...lecture1, total: 3 }) : page([])));
    const s = source();
    await vi.advanceTimersByTimeAsync(0);
    s.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(0);
    const appels = f.liste.mock.calls.length;
    simu.enPartie = true;
    await vi.advanceTimersByTimeAsync(40_000);
    expect(f.liste.mock.calls.length).toBe(appels);
    // La partie finie : la relecture reprend.
    simu.enPartie = false;
    await s.relire();
    await vi.advanceTimersByTimeAsync(32_000);
    expect(f.liste.mock.calls.length).toBe(appels + 1);
    s.fermer();
    await vi.advanceTimersByTimeAsync(120_000);
    expect(f.liste.mock.calls.length).toBe(appels + 1);
  });

  it('une réponse dépassée (recherche changée) est jetée', async () => {
    const attentes: ((l: ListeModsPc) => void)[] = [];
    f.liste.mockImplementation((_id: number, _d: string, liste: string) => (liste === 'tous' ? new Promise<ListeModsPc>((ok) => attentes.push(ok)) : Promise.resolve(page([]))));
    const s = source();
    await attendre();
    s.changerOnglet('tous');
    s.rechercher('a');
    s.rechercher('ab');
    await attendre();
    // Trois questions en route (l'onglet, « a », « ab ») : la dernière répond d'abord, puis les anciennes.
    attentes.at(-1)!(page([mod(9, { nom: 'AB' })]));
    await attendre();
    for (const ok of attentes.slice(0, -1)) ok(page([mod(1, { nom: 'vieux' })]));
    await attendre();
    expect(s.mods.map((m) => m.nom)).toEqual(['AB']);
  });
});

describe('M2d : avertissement de pose et demandes à Firehouse', () => {
  const AVERT = savoirAvert.avertissement_pose as string;

  it('l’avertissement de pose du savoir, TEL QUEL, en tête (bureau et canapé)', async () => {
    simu.savoir = { etat: 'a_confirmer', refus: null, version_exe: '1.0', sauvegardes: null, avertissement_pose: AVERT } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.getByText(AVERT)).toBeTruthy();
    cleanup();
    await ouvrir(true);
    expect(screen.getByText(AVERT)).toBeTruthy();
    // `null` : rien.
    cleanup();
    simu.savoir = { etat: 'valide', refus: null, version_exe: '1.0', sauvegardes: null, avertissement_pose: null } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.queryByText(/REFramework/)).toBeNull();
  });

  it('Seb, 08/12 : la phrase du CŒUR en tête de « Tous les mods » (bureau et canapé) ; le cœur « aucun » : pas de bandeau, même si le savoir dit présent', async () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.risque.mockImplementation(async () => ({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: phrase }));
    for (const canape of [false, true]) {
      await ouvrir(canape);
      expect(screen.getByText(phrase)).toBeTruthy();
      cleanup();
    }
    // Le cœur a répondu « aucun » : le savoir de la liste ne le remplace pas.
    f.risque.mockImplementation(async () => ({ anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null }));
    simu.savoir = { etat: 'a_confirmer', refus: null, version_exe: '1.0', sauvegardes: null, avertissement_pose: null, anti_triche_texte: 'Phrase du savoir.' } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.queryByText('Phrase du savoir.')).toBeNull();
  });

  it('contrat 1.67 : le cœur EN ERREUR — repli sur la phrase du savoir, en permanence en tête (bureau et canapé) ; « aucun » : rien', async () => {
    const savoir = eldenringPresent as unknown as { anti_triche: { texte: string } };
    const phrase = savoir.anti_triche.texte;
    simu.savoir = { etat: 'a_confirmer', refus: null, version_exe: '1.0', sauvegardes: null, avertissement_pose: null, anti_triche_texte: phrase } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.getByText(phrase)).toBeTruthy();
    cleanup();
    await ouvrir(true);
    expect(screen.getByText(phrase)).toBeTruthy();
    cleanup();
    simu.savoir = { etat: 'verifie', refus: null, version_exe: '1.0', sauvegardes: null, avertissement_pose: null, anti_triche_texte: null } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.queryByText(/anti-triche/)).toBeNull();
  });

  it('un savoir « verifie » : on installe, sans la mention « préparé par l’IA »', async () => {
    simu.savoir = { etat: 'verifie', refus: null, version_exe: '1.0', sauvegardes: null, avertissement_pose: null } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.queryByText(/poser les mods de ce jeu a été préparée par l’IA/)).toBeNull();
    expect(grise(within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }))).toBe(false);
  });

  it('un jeu sans jeu de Nexus connu : « 📨 Demander… » (accord simple), puis l’avancement ; jamais deux demandes', async () => {
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demander.mockImplementation(async () => copie(re2Post));
    await ouvrir();
    expect(screen.getByText('Firehouse n’a pas encore préparé les mods de ce jeu.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '📨 Demander à Firehouse de préparer les mods de ce jeu' }));
    await attendre();
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('Rien n’est téléchargé sur ton PC');
    // Contrat 1.79 : sans jeu de Nexus connu, aucun domaine (le cœur prend celui qu'il suit).
    expect(f.demander).toHaveBeenCalledWith(12, 'seb', null);
    expect(avancement()?.textContent).toBe('⏳ Firehouse prépare les mods… environ 15 min.');
    expect(screen.queryByRole('button', { name: /Demander à Firehouse/ })).toBeNull();
    expect(f.liste).not.toHaveBeenCalled();
  });

  it('refuser l’accord : rien n’est demandé', async () => {
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.confirmer.mockImplementation(async () => false);
    await ouvrir();
    await fireEvent.click(screen.getByRole('button', { name: /Demander à Firehouse/ }));
    await attendre();
    expect(f.demander).not.toHaveBeenCalled();
  });

  it('le jeu de Nexus n’a pas pu être lu : le motif, et la demande est proposée', async () => {
    f.jeuNexus.mockImplementation(async () => {
      throw new Error('Firehouse ne trouve pas');
    });
    await ouvrir();
    expect(screen.getByRole('button', { name: /Demander à Firehouse/ })).toBeTruthy();
  });

  it('une demande gardée (Frogtend rouvert) : l’avancement repris, pas de bouton ; en échec : le motif et le bouton', async () => {
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demande.mockImplementation(async () => copie(re2Attente));
    await ouvrir();
    expect(avancement()?.textContent).toBe('⏳ Firehouse prépare les mods… environ 15 min (attente de son tour).');
    expect(screen.queryByRole('button', { name: /Demander à Firehouse/ })).toBeNull();
    cleanup();
    f.demande.mockImplementation(async () => copie(survivorEchec));
    await ouvrir();
    expect(screen.getByText('⚠ Firehouse n’a pas pu préparer les mods de ce jeu : jeu absent de Nexus (aucun jeu de ce nom).')).toBeTruthy();
    expect(screen.getByRole('button', { name: /Demander à Firehouse/ })).toBeTruthy();
    // En attente de l'accord de Seb : jamais un montant.
    cleanup();
    f.demande.mockImplementation(async () => ({ ...copie(re2Attente), etat: 'attente_accord', motif: 'budget : 3 €' }));
    await ouvrir();
    expect(screen.getByText('⏸ La préparation des mods de ce jeu est en attente de l’accord de Seb.')).toBeTruthy();
    expect(screen.queryByText(/€/)).toBeNull();
  });

  it('un savoir inconnu jamais demandé : la demande est proposée aussi', async () => {
    simu.savoir = { etat: 'inconnu', refus: null, version_exe: null, sauvegardes: null, avertissement_pose: null } satisfies SavoirModsPc;
    await ouvrir();
    expect(screen.getByRole('button', { name: /Demander à Firehouse/ })).toBeTruthy();
  });

  it('pose_automatique false (KH II Final Mix, réel) : le motif TEL QUEL en tête, « Installer » grisé, listes visibles', async () => {
    simu.jeu = { etat: 'pret', domaine: 'kingdomhearts2finalmix', nom: null, candidats: [] } satisfies JeuNexusPc;
    simu.savoir = { etat: 'inconnu', refus: null, version_exe: null, sauvegardes: null, avertissement_pose: null } satisfies SavoirModsPc;
    f.demande.mockImplementation(async () => copie(kh2));
    await ouvrir();
    const motif = screen.getByText(kh2.pose_motif);
    expect(motif).toBeTruthy();
    expect(lignes().length).toBeGreaterThan(0);
    const b = within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }) as HTMLButtonElement;
    expect(grise(b)).toBe(true);
    expect(b.getAttribute('aria-describedby')).toBe(motif.id);
    expect(screen.queryByRole('button', { name: /Demander à Firehouse/ })).toBeNull();
  });

  it('au canapé : le bouton « Demander » prend la sélection, A le presse', async () => {
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demander.mockImplementation(async () => copie(re2Post));
    await ouvrir(true);
    await attendre();
    const b = screen.getByRole('button', { name: /Demander à Firehouse/ });
    expect(document.activeElement).toBe(b);
    appliquer('valider');
    await attendre();
    expect(f.demander).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(avancement());
    expect(avancement()?.textContent).toBe('⏳ Firehouse prépare les mods… environ 15 min.');
  });
});

describe('M2d : le suivi d’une demande (source seule)', () => {
  it('relue au plus une fois par minute, page ouverte ; à « pret » la liste s’affiche ; en quittant : plus jamais', async () => {
    vi.useFakeTimers();
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demande.mockImplementation(async () => copie(re2Attente));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Resident Evil 2', false);
    await vi.advanceTimersByTimeAsync(0);
    expect(f.demande).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(60_000);
    expect(f.demande).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1_100);
    expect(f.demande).toHaveBeenCalledTimes(2);
    // Prête : le cœur a retenu le jeu de Nexus ; la liste est lue.
    f.demande.mockImplementation(async () => copie(re2Pret));
    simu.jeu = { etat: 'pret', domaine: 'residentevil22019', nom: null, candidats: [] } satisfies JeuNexusPc;
    await vi.advanceTimersByTimeAsync(61_100);
    expect(s.domaine).toBe('residentevil22019');
    expect(f.liste.mock.calls.some((c) => c[1] === 'residentevil22019')).toBe(true);
    const n = f.demande.mock.calls.length;
    await vi.advanceTimersByTimeAsync(300_000);
    expect(f.demande.mock.calls.length).toBe(n);
    // Une autre suivie, puis la page quittée : plus aucune relecture.
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demande.mockImplementation(async () => copie(re2Attente));
    s.ouvrir(13, 'Autre', false);
    await vi.advanceTimersByTimeAsync(0);
    const m = f.demande.mock.calls.length;
    s.fermer();
    await vi.advanceTimersByTimeAsync(300_000);
    expect(f.demande.mock.calls.length).toBe(m);
  });
});

describe('M2d : corrections après revue', () => {
  it('après la demande, la sélection va sur l’avancement (jamais dans le vide) ; l’annonce est dite hors de la liste', async () => {
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demander.mockImplementation(async () => copie(re2Post));
    await ouvrir();
    // Comme un vrai clic : le bouton a le focus, puis disparaît.
    const b = screen.getByRole('button', { name: /Demander à Firehouse/ });
    b.focus();
    await fireEvent.click(b);
    await attendre();
    expect(document.activeElement).toBe(avancement());
    expect(avancement()?.hasAttribute('data-focus-premier')).toBe(true);
    expect(document.querySelector('span.annonce[aria-live]')?.textContent).toBe('⏳ Firehouse prépare les mods… environ 15 min.');
  });

  it('pose_automatique false : le motif en précaution (pas en erreur) et « 🔁 Redemander à Firehouse »', async () => {
    simu.jeu = { etat: 'pret', domaine: 'kingdomhearts2finalmix', nom: null, candidats: [] } satisfies JeuNexusPc;
    simu.savoir = { etat: 'inconnu', refus: null, version_exe: null, sauvegardes: null, avertissement_pose: null } satisfies SavoirModsPc;
    f.demande.mockImplementation(async () => copie(kh2));
    f.demander.mockImplementation(async () => copie(kh2));
    await ouvrir();
    const bandeau = screen.getByText(kh2.pose_motif).closest('div')!;
    expect(bandeau.classList.contains('alerte')).toBe(true);
    expect(bandeau.classList.contains('err')).toBe(false);
    await fireEvent.click(within(bandeau).getByRole('button', { name: '🔁 Redemander à Firehouse' }));
    await attendre();
    // Contrat 1.79 : la demande de CE jeu de Nexus.
    expect(f.demander).toHaveBeenCalledWith(12, 'seb', 'kingdomhearts2finalmix');
  });

  it('besoin 72 : une demande prête sous un autre jeu de Nexus est PROPOSÉE (jeu_motif tel quel), jamais prise en silence', async () => {
    simu.jeu = { etat: 'pret', domaine: 'residentevil2', nom: 'Resident Evil 2 (1998)', candidats: [] } satisfies JeuNexusPc;
    f.demande.mockImplementation(async () => ({ ...copie(re2Pret), jeu_demande_ecarte: 'residentevil2', jeu_motif: 'L’année 2019 désigne le remake.' }));
    await ouvrir();
    expect(f.liste.mock.calls.every((c) => c[1] === 'residentevil2')).toBe(true);
    expect(screen.getByText('📦 Firehouse a préparé les mods de ce jeu sous « residentevil22019 ».')).toBeTruthy();
    expect(screen.getByText('L’année 2019 désigne le remake.')).toBeTruthy();
    f.jeuNexus.mockImplementation(async () => ({ etat: 'pret', domaine: 'residentevil22019', nom: null, candidats: [] }));
    await fireEvent.click(screen.getByRole('button', { name: '✅ Utiliser « residentevil22019 »' }));
    await attendre();
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('L’année 2019 désigne le remake.');
    expect(f.jeuNexus).toHaveBeenCalledWith(12, 'residentevil22019', null);
    expect(f.liste.mock.calls.at(-1)?.[1]).toBe('residentevil22019');
    expect(document.querySelector('span.annonce[aria-live]')?.textContent).toBe('Les mods préparés par Firehouse arrivent.');
  });

  it('refuser la proposition : rien ne change', async () => {
    simu.jeu = { etat: 'pret', domaine: 'residentevil2', nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demande.mockImplementation(async () => copie(re2Pret));
    f.confirmer.mockImplementation(async () => false);
    await ouvrir();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Utiliser « residentevil22019 »' }));
    await attendre();
    expect(f.jeuNexus).toHaveBeenCalledTimes(1);
  });

  it('un jeton refusé pendant le suivi : dit, et le suivi s’arrête', async () => {
    vi.useFakeTimers();
    simu.jeu = { etat: 'inconnu', domaine: null, nom: null, candidats: [] } satisfies JeuNexusPc;
    f.demande.mockImplementationOnce(async () => copie(re2Attente)).mockImplementation(async () => {
      throw { sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' };
    });
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Resident Evil 2', false);
    await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(61_100);
    expect(f.demande).toHaveBeenCalledTimes(2);
    expect(s.erreurDemande).toBe('Firehouse refuse le jeton de ce profil.');
    await vi.advanceTimersByTimeAsync(600_000);
    expect(f.demande).toHaveBeenCalledTimes(2);
    s.fermer();
  });
});

// 0.246.2 (vu par Seb, Cyberpunk, 28 212 mods) : changer de tri dans « Tous » vidait la liste et n'affichait que « ⚠ La
// compatibilité de ces mods est encore en cours de vérification… » — le refus du cœur quand la MÊME page de « Tous »
// (tri compris) est relue moins de 30 s après une lecture qui avait des vérifications en cours (nexus_relais.rs,
// `RELECTURE_TROP_TOT`). Le cœur est simulé ici avec SA garde, au plus près.
describe('0.246.2 : la garde des 30 s du cœur (tri, onglets, « Voir de plus »)', () => {
  /** Le cœur simulé : la même page (offset, count, q, tri) relue < 30 s après une lecture avec des vérifications en
   * cours est refusée sur place, comme `Relais::mods_tous`. */
  function coeur(reponse: (offset: number, tri: string | null) => ListeModsPc) {
    const lues = new Map<string, { t: number; enCours: boolean }>();
    const tous: string[] = [];
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string, offset: number, count: number, q: string | null, tri: string | null) => {
      if (liste !== 'tous') return liste === 'recommandes' ? copie(recommandes) : page([]);
      const cle = `${offset}|${count}|${q ?? ''}|${tri ?? ''}`;
      tous.push(cle);
      const l = lues.get(cle);
      if (l?.enCours && Date.now() - l.t < 30_000) throw { sorte: 'refus', motif: TROP_TOT_COEUR };
      const r = reponse(offset, tri);
      lues.set(cle, { t: Date.now(), enCours: r.verifications_en_cours > 0 });
      return r;
    });
    return { lues, tous };
  }
  const parTri = (offset: number, tri: string | null) =>
    page([mod(offset + 1, { nom: `${tri} ${offset + 1}` }), mod(offset + 2, { nom: `${tri} ${offset + 2}` })], { total: 6, offset, verifications_en_cours: 2 });

  it('le texte du refus est celui du cœur, mot pour mot', () => {
    const rs = readFileSync(resolve(process.cwd(), 'src-tauri/src/nexus_relais.rs'), 'utf8');
    expect(rs).toContain(`pub const RELECTURE_TROP_TOT: &str = "${TROP_TOT_COEUR}";`);
    expect(RELECTURE_TROP_TOT).toBe(TROP_TOT_COEUR);
  });

  it('aller et revenir entre les tris : jamais vidée, jamais le refus montré, rien de redemandé dans les 30 s', async () => {
    const c = coeur(parTri);
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(noms()).toEqual(['endorsements 1', 'endorsements 2']);
    await fireEvent.click(screen.getByRole('button', { name: 'Les plus téléchargés' }));
    await attendre();
    expect(noms()).toEqual(['downloads 1', 'downloads 2']);
    await fireEvent.click(screen.getByRole('button', { name: 'Les plus récents' }));
    await attendre();
    expect(noms()).toEqual(['maj 1', 'maj 2']);
    await fireEvent.click(screen.getByRole('button', { name: 'Les plus téléchargés' }));
    await attendre();
    expect(noms()).toEqual(['downloads 1', 'downloads 2']);
    await fireEvent.click(screen.getByRole('button', { name: 'Les plus appréciés' }));
    await attendre();
    expect(noms()).toEqual(['endorsements 1', 'endorsements 2']);
    expect(screen.queryByText(/⚠/)).toBeNull();
    // Chaque page n'a été demandée qu'UNE fois (le reste : ce qui avait été reçu, réaffiché).
    expect(c.tous).toEqual(['0|50||endorsements', '0|50||downloads', '0|50||maj']);
    expect(f.toast).not.toHaveBeenCalled();
  });

  it('jamais deux lectures de la même page coup sur coup : « Tous » ouvert pendant que sa première page est en route', async () => {
    const attentes: ((l: ListeModsPc) => void)[] = [];
    f.liste.mockImplementation((_id: number, _d: string, liste: string) => (liste === 'tous' ? new Promise<ListeModsPc>((ok) => attentes.push(ok)) : Promise.resolve(page([]))));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    // La première page de « Tous » est partie (le total du sélecteur) ; la personne ouvre l'onglet avant la réponse.
    s.changerOnglet('tous');
    await attendre();
    expect(f.liste.mock.calls.filter((x) => x[2] === 'tous')).toHaveLength(1);
    attentes[0](page([mod(1, { nom: 'Un' })], { total: 1, verifications_en_cours: 1 }));
    await attendre();
    expect(s.mods.map((m) => m.nom)).toEqual(['Un']);
    expect(s.courant.erreur).toBeNull();
    expect(s.enChargement).toBe(false);
    s.fermer();
  });

  it('un refus « trop tôt » (page relue juste après une autre ouverture) : pas une erreur, relu après le délai', async () => {
    vi.useFakeTimers();
    const c = coeur(parTri);
    // Une première ouverture lit « Tous » ; la page est fermée et rouverte aussitôt (autre profil revenu, liste relue…).
    const s1 = new ModsNexusJeu();
    s1.ouvrir(12, 'Cyberpunk', false);
    await vi.advanceTimersByTimeAsync(0);
    // CL-a : « Tous » n'est lu qu'à son affichage.
    s1.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(0);
    s1.fermer();
    await vi.advanceTimersByTimeAsync(5_000);
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await vi.advanceTimersByTimeAsync(0);
    s.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(0);
    expect(c.tous).toEqual(['0|50||endorsements', '0|50||endorsements']);
    // Refusé par le cœur : jamais dit comme une erreur ; « vérification en cours ».
    expect(s.courant.erreur).toBeNull();
    expect(s.pourquoiVide('tous', null, '')).not.toContain('⚠');
    expect(s.verificationEnAttente).toBe(true);
    // Relu de lui-même après le délai : la liste arrive.
    await vi.advanceTimersByTimeAsync(31_000);
    expect(s.mods.map((m) => m.nom)).toEqual(['endorsements 1', 'endorsements 2']);
    expect(s.verificationEnAttente).toBe(false);
    s.fermer();
  });

  it('un refus « trop tôt » ne vide jamais la liste déjà affichée', async () => {
    vi.useFakeTimers();
    const c = coeur(parTri);
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await vi.advanceTimersByTimeAsync(0);
    s.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(0);
    expect(s.mods.map((m) => m.nom)).toEqual(['endorsements 1', 'endorsements 2']);
    // Le cœur a déjà lu « downloads » il y a 10 s (une autre ouverture) : la page affichée reste en attendant.
    c.lues.set('0|50||downloads', { t: Date.now() - 10_000, enCours: true });
    s.trier('downloads');
    await vi.advanceTimersByTimeAsync(0);
    expect(s.courant.erreur).toBeNull();
    expect(s.mods.length).toBe(2);
    expect(s.verificationEnAttente).toBe(true);
    await vi.advanceTimersByTimeAsync(31_000);
    expect(s.mods.map((m) => m.nom)).toEqual(['downloads 1', 'downloads 2']);
    s.fermer();
  });

  it('« Voir de plus » puis la relecture des verdicts : une page lue il y a moins de 30 s n’est pas redemandée', async () => {
    vi.useFakeTimers();
    const c = coeur(parTri);
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await vi.advanceTimersByTimeAsync(0);
    s.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(20_000);
    await s.chargerSuite();
    expect(c.tous.at(-1)).toBe('2|50||endorsements');
    const avant = c.tous.length;
    // La relecture des verdicts (31 s après la première page) : la page 0, pas la page 2 (lue il y a 11 s).
    await vi.advanceTimersByTimeAsync(11_500);
    expect(c.tous.slice(avant)).toEqual(['0|50||endorsements']);
    expect(s.courant.erreur).toBeNull();
    expect(s.mods.length).toBe(4);
    // Puis la page 2 à son tour, 30 s après SA lecture.
    await vi.advanceTimersByTimeAsync(31_000);
    expect(c.tous.slice(avant)).toContain('2|50||endorsements');
    expect(f.toast).not.toHaveBeenCalled();
    s.fermer();
  });

  it('« Voir de plus » refusé « trop tôt » : pas d’erreur dite, la liste reste, la page suivante arrive après le délai', async () => {
    vi.useFakeTimers();
    const c = coeur(parTri);
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await vi.advanceTimersByTimeAsync(0);
    s.changerOnglet('tous');
    await vi.advanceTimersByTimeAsync(0);
    // Le cœur a lu cette page suivante il y a 5 s (une autre ouverture de la page).
    c.lues.set('2|50||endorsements', { t: Date.now() - 5_000, enCours: true });
    expect(await s.chargerSuite()).toBe(0);
    expect(f.toast).not.toHaveBeenCalled();
    expect(s.courant.erreur).toBeNull();
    expect(s.mods.length).toBe(2);
    expect(s.verificationEnAttente).toBe(true);
    await vi.advanceTimersByTimeAsync(31_000);
    expect(s.mods.map((m) => m.nom)).toEqual(['endorsements 1', 'endorsements 2', 'endorsements 3', 'endorsements 4']);
    expect(s.verificationEnAttente).toBe(false);
    s.fermer();
  });

  it('le refus « trop tôt » reconnu (et lui seul)', () => {
    expect(estRelectureTropTot({ sorte: 'refus', motif: TROP_TOT_COEUR })).toBe(true);
    expect(estRelectureTropTot({ sorte: 'refus', motif: 'Ce tri des mods n’existe pas.' })).toBe(false);
    expect(estRelectureTropTot({ sorte: 'reseau', motif: TROP_TOT_COEUR })).toBe(false);
    expect(estRelectureTropTot(TROP_TOT_COEUR)).toBe(false);
    expect(estRelectureTropTot(null)).toBe(false);
  });

  it('au canapé : les sous-onglets qui reviennent sur « Tous » ne redemandent rien, et une vraie erreur reste dite', async () => {
    const c = coeur(parTri);
    await ouvrir(true);
    await choisirSous(/Essentiels/);
    await choisirSous(/Tous/);
    expect(screen.getByRole('tab', { name: /Tous/ }).getAttribute('aria-selected')).toBe('true');
    await choisirSous(/Recommandés/);
    await choisirSous(/Tous/);
    expect(noms()).toEqual(['endorsements 1', 'endorsements 2']);
    expect(c.tous).toEqual(['0|25||endorsements']);
    expect(screen.queryByText(/⚠/)).toBeNull();
    // Une vraie erreur (Firehouse injoignable) sur la page suivante : dite comme avant.
    f.liste.mockImplementation(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    await fireEvent.click(screen.getByRole('button', { name: /de plus/ }));
    await attendre();
    expect(String(f.toast.mock.calls.at(-1)?.[0])).toContain('Firehouse n’a pas répondu');
  });
});

// 0.246.3 (vu par Seb, Cyberpunk) : une recherche (« archives ») a reçu un 504 de Nexus ; la liste sans recherche, qui
// marchait, a disparu derrière « Nexus Mods ne répondait pas il y a peu ». Une recherche ou un tri en échec ne vide plus
// jamais la liste affichée : le motif est dit au-dessus, la liste d'avant reste (provisoire).
describe('0.246.3 : une recherche ou un tri en échec ne vide jamais la liste', () => {
  const NEXUS_504 = { sorte: 'serveur', motif: 'Nexus Mods ne répond pas en ce moment : réessaie dans 5 min.' };
  function coeur() {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string, _o: number, _c: number, q: string | null, tri: string | null) => {
      if (liste !== 'tous') return page([]);
      if (q === 'archives' || tri === 'maj') throw NEXUS_504;
      return page([mod(1, { nom: `liste ${q ?? ''}`.trim() }), mod(2, { nom: 'deux' })], { total: 9 });
    });
  }

  it('au bureau : la recherche en échec garde la liste, le motif au-dessus ; ✕ réaffiche la liste sans recherche', async () => {
    coeur();
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(noms()).toEqual(['liste', 'deux']);
    const champ = screen.getByRole('searchbox', { name: 'Chercher un mod' });
    await fireEvent.input(champ, { target: { value: 'archives' } });
    await fireEvent.keyDown(champ, { key: 'Enter' });
    await attendre();
    expect(noms()).toEqual(['liste', 'deux']);
    // La ligne d'état de la liste gardée (lot CL) est aussi une région « status » (toujours rendue) : le message d'erreur.
    const message = screen.getAllByRole('status').find((e) => e.classList.contains('err'))!;
    expect(message.textContent).toContain('Nexus Mods ne répond pas en ce moment');
    expect(message.textContent).toContain('celle d’avant');
    // Provisoire : jamais de « Voir de plus » sur elle.
    expect(screen.queryByRole('button', { name: /de plus/ })).toBeNull();
    // ✕ (le champ vidé) : la liste sans recherche, reçue il y a moins de 30 s, réaffichée sans rien redemander.
    const avant = f.liste.mock.calls.length;
    await fireEvent.input(champ, { target: { value: '' } });
    await attendre();
    expect(f.liste.mock.calls.length).toBe(avant);
    expect(noms()).toEqual(['liste', 'deux']);
    expect(screen.getAllByRole('status').filter((e) => e.classList.contains('err'))).toHaveLength(0);
    expect(screen.getByRole('button', { name: /de plus/ })).toBeTruthy();
  });

  it('un tri en échec garde la liste ; un autre tri réussi efface le motif', async () => {
    coeur();
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    s.changerOnglet('tous');
    await attendre();
    s.trier('maj');
    await attendre();
    expect(s.mods.map((m) => m.nom)).toEqual(['liste', 'deux']);
    expect(s.courant.provisoire).toBe(true);
    expect(s.courant.erreur).toBeNull();
    expect(s.messageErreurTous).toContain('Nexus Mods ne répond pas');
    expect(s.encore).toBe(0);
    s.trier('downloads');
    await attendre();
    expect(s.messageErreurTous).toBeNull();
    expect(s.courant.provisoire).toBeFalsy();
    s.fermer();
  });

  it('la même recherche en échec peut être relancée (le cœur dit lui-même s’il est trop tôt)', async () => {
    coeur();
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    s.changerOnglet('tous');
    await attendre();
    s.rechercher('archives');
    await attendre();
    const n = f.liste.mock.calls.length;
    s.rechercher('archives');
    await attendre();
    expect(f.liste.mock.calls.length).toBe(n + 1);
    expect(s.mods.map((m) => m.nom)).toEqual(['liste', 'deux']);
    s.fermer();
  });

  it('sans liste affichée avant : le motif est dit à la place de la liste (comme avant)', async () => {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) => {
      if (liste !== 'tous') return page([]);
      throw NEXUS_504;
    });
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    s.changerOnglet('tous');
    await attendre();
    expect(s.mods).toEqual([]);
    expect(s.messageErreurTous).toBeNull();
    expect(s.pourquoiVide('tous', null, '')).toContain('Nexus Mods ne répond pas');
    s.fermer();
  });
});

describe('MS3b : le filtre par type de mods (contrat 1.70 § 1)', () => {
  /** Une page réelle de Firehouse 1.70 (relevés de Cyberpunk), sans vérification en cours (aucune relecture en fond). */
  const v170 = (x: unknown): ListeModsPc => {
    const l = copie(x) as ListeModsPc;
    return { ...l, version_jeu_reconnue: l.version_jeu_reconnue ?? '2.5', verifications_en_cours: 0 };
  };
  const NOMS_TYPES = reco170.categories.map((c) => c.nom);
  /** Les types servis TOUJOURS tous (même vides pour ce jeu) ; une catégorie inconnue du relevé : une liste vide. */
  function servir170() {
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string, _o: number, _c: number, _q: string | null, _t: string | null, categorie: string | null) => {
      if (liste === 'recommandes') return categorie ? v170({ ...recoVisuels170, categorie, mods: [] }) : v170(reco170);
      if (liste === 'tous') {
        if (categorie === 'apparence') return v170(tousApparence170);
        if (categorie) return v170({ ...tousTraductions170, categorie });
        return v170(tousArchive170);
      }
      return v170({ ...reco170, liste, total: 0, mods: [], categorie: categorie ?? null });
    });
  }
  const boutonType = (nom = 'Tous') => screen.getByRole('button', { name: `🏷 Type : ${nom}` });
  const derniere = () => f.liste.mock.calls.at(-1);
  /** MS3c : les questions sur « Tous » seulement (un changement de type relit aussi le nombre de « Recommandés »). */
  const appelsTous = () => f.liste.mock.calls.filter((c) => c[2] === 'tous');

  it('un seul bouton « 🏷 Type : Tous » ; la fenêtre maison propose « Tous les types » puis les 11 types dans l’ordre servi', async () => {
    servir170();
    await ouvrir();
    // Un bouton, jamais une rangée de puces.
    expect(screen.queryAllByRole('button', { name: /^🏷 / })).toHaveLength(1);
    f.choisir.mockImplementation(async () => null);
    await fireEvent.click(boutonType());
    await attendre();
    expect(f.choisir).toHaveBeenCalledTimes(1);
    const [titreFenetre, options] = f.choisir.mock.calls[0] as [string, { valeur: string; libelle: string; premier?: boolean }[]];
    expect(titreFenetre).toBe('🏷 Quel type de mods ?');
    expect(options.map((o) => o.libelle)).toEqual(['Tous les types', ...NOMS_TYPES]);
    expect(NOMS_TYPES).toHaveLength(11);
    // Sans filtre, le focus de la fenêtre est sur « Tous les types ».
    expect(options.filter((o) => o.premier).map((o) => o.libelle)).toEqual(['Tous les types']);
    // Annulé : rien ne part.
    expect(f.liste.mock.calls.every((c) => c[7] === null)).toBe(true);
    expect(document.activeElement).toBe(boutonType());
  });

  it('le type choisi part sur les TROIS onglets (gardé en changeant d’onglet) ; le bouton dit le type ; la sélection revient sur lui', async () => {
    servir170();
    await ouvrir();
    f.choisir.mockImplementation(async () => 'apparence');
    await fireEvent.click(boutonType());
    await attendre();
    // L'onglet affiché relu depuis la page 1 avec le type ; CL-a : « Tous » seulement quand il s'affichera.
    const apres = f.liste.mock.calls.filter((c) => c[7] === 'apparence').map((c) => [c[2], c[3], c[7]]);
    expect(apres).toEqual([['recommandes', 0, 'apparence']]);
    expect(document.activeElement).toBe(boutonType('Personnages et tenues'));
    await fireEvent.click(screen.getByRole('tab', { name: /Essentiels/ }));
    await attendre();
    expect(derniere()?.slice(2)).toEqual(['essentiels', 0, 50, null, null, 'apparence']);
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(boutonType('Personnages et tenues')).toBeTruthy();
    expect(noms()).toEqual(tousApparence170.mods.map((m) => m.nom));
    // Rouvert : le type actuel est celui que la fenêtre montre d'abord.
    f.choisir.mockImplementation(async () => null);
    await fireEvent.click(boutonType('Personnages et tenues'));
    await attendre();
    const options = f.choisir.mock.calls.at(-1)?.[1] as { libelle: string; premier?: boolean }[];
    expect(options.filter((o) => o.premier).map((o) => o.libelle)).toEqual(['Personnages et tenues']);
  });

  it('sans `categories` (Firehouse d’avant 1.70) : aucun filtre montré, jamais de `categorie` envoyée', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(screen.queryByRole('button', { name: /^🏷 Type/ })).toBeNull();
    expect(f.liste.mock.calls.length).toBeGreaterThan(0);
    expect(f.liste.mock.calls.every((c) => c[7] === null)).toBe(true);
    // La source refuse d'elle-même un type qu'elle n'a pas reçu.
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    const n = f.liste.mock.calls.length;
    expect(s.categories).toBeNull();
    s.filtrerCategorie('visuels');
    await attendre();
    expect(s.categorie).toBeNull();
    expect(f.liste.mock.calls.length).toBe(n);
    s.fermer();
  });

  it('une page filtrée ne se confond jamais avec la même page sans filtre (pages en route, mémoire de « Tous »)', async () => {
    servir170();
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    s.changerOnglet('tous');
    await attendre();
    expect(s.mods.map((m) => m.nom)).toEqual(tousArchive170.mods.map((m) => m.nom));
    // Une page sans filtre en route : la même page filtrée part quand même (jamais la question partagée).
    let fini: (l: ListeModsPc) => void = () => {};
    f.liste.mockImplementationOnce(() => new Promise<ListeModsPc>((r) => (fini = r)));
    s.trier('downloads');
    const n = appelsTous().length;
    s.filtrerCategorie('apparence');
    await attendre();
    expect(appelsTous().length).toBe(n + 1);
    expect(appelsTous().at(-1)?.slice(2)).toEqual(['tous', 0, 50, null, 'downloads', 'apparence']);
    // MS3c (relevé de MS3b) : le nombre de « Recommandés » est relu pour ce type (jamais périmé ni disparu).
    expect(derniere()?.slice(2)).toEqual(['recommandes', 0, 50, null, null, 'apparence']);
    fini(v170(tousArchive170));
    await attendre();
    // La réponse sans filtre, arrivée après : jetée.
    expect(s.mods.map((m) => m.nom)).toEqual(tousApparence170.mods.map((m) => m.nom));
    // Sans filtre puis de nouveau filtré, lus il y a moins de 30 s : chacun réaffiché tel quel, sous SA clé.
    s.trier('endorsements');
    await attendre();
    const m = appelsTous().length;
    s.filtrerCategorie(null);
    await attendre();
    expect(appelsTous().length).toBe(m);
    expect(s.mods.map((x) => x.nom)).toEqual(tousArchive170.mods.map((x) => x.nom));
    s.trier('downloads');
    await attendre();
    const k = appelsTous().length;
    s.filtrerCategorie('apparence');
    await attendre();
    expect(appelsTous().length).toBe(k);
    expect(s.mods.map((x) => x.nom)).toEqual(tousApparence170.mods.map((x) => x.nom));
    s.fermer();
  });

  it('liste vide à cause du type : le message le dit, « Voir tous les types » relance sans filtre (sélection sur « 🏷 Type »)', async () => {
    servir170();
    await ouvrir();
    f.choisir.mockImplementation(async () => 'visuels');
    await fireEvent.click(boutonType());
    await attendre();
    expect(f.liste.mock.calls.some((c) => c[2] === 'recommandes' && c[7] === 'visuels')).toBe(true);
    expect(screen.getByText('Aucun mod de type « Graphismes » ici.')).toBeTruthy();
    // Au bureau, la sélection reste sur « 🏷 Type ».
    expect(document.activeElement).toBe(boutonType('Graphismes'));
    const n = f.liste.mock.calls.length;
    await fireEvent.click(screen.getByRole('button', { name: 'Voir tous les types' }));
    await attendre();
    expect(f.liste.mock.calls.slice(n).map((c) => [c[2], c[7]])).toContainEqual(['recommandes', null]);
    expect(noms()).toEqual(reco170.mods.map((m) => m.nom));
    expect(screen.queryByRole('button', { name: 'Voir tous les types' })).toBeNull();
    expect(document.activeElement).toBe(boutonType());
  });

  it('revue du contrat : un type envoyé mais une page SANS `categorie` (filtre ignoré) n’est jamais montrée filtrée — « Tous », étiquettes réaffichées', async () => {
    // Firehouse sert les types, mais ignore le filtre : la page revient telle quelle, sans `categorie` à la racine.
    f.liste.mockImplementation(async (_id: number, _d: string, liste: string) => {
      const l = v170(liste === 'tous' ? tousArchive170 : reco170);
      delete l.categorie;
      return l;
    });
    await ouvrir();
    const types = () => lignes().map((l) => l.querySelector('.type-mod')?.textContent?.trim() ?? null);
    const avant = types();
    expect(avant.every((t) => t !== null)).toBe(true);
    f.choisir.mockImplementation(async () => 'apparence');
    await fireEvent.click(boutonType());
    await attendre();
    // Le type est bien parti…
    expect(f.liste.mock.calls.some((c) => c[7] === 'apparence')).toBe(true);
    // … mais la page n'est pas filtrée : le bouton revient à « Tous », les étiquettes restent.
    expect(boutonType()).toBeTruthy();
    expect(screen.queryByRole('button', { name: '🏷 Type : Personnages et tenues' })).toBeNull();
    expect(types()).toEqual(avant);
  });

  it('chaque ligne dit discrètement son type ; pas quand la liste est déjà filtrée par type, ni sans type servi', async () => {
    servir170();
    await ouvrir();
    const types = () => lignes().map((l) => l.querySelector('.type-mod')?.textContent?.trim() ?? null);
    expect(types()).toEqual(['🏷 Outils pour les mods', '🏷 Outils pour les mods']);
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    expect(types()).toEqual(['🏷 Outils pour les mods', '🏷 Personnages et tenues']);
    f.choisir.mockImplementation(async () => 'apparence');
    await fireEvent.click(boutonType());
    await attendre();
    expect(lignes()).toHaveLength(2);
    expect(types()).toEqual([null, null]);
    cleanup();
    // Un mod sans type servi : pas d'étiquette.
    f.liste.mockImplementation(async () => v170({ ...reco170, mods: [{ ...reco170.mods[0], categorie: null, categorie_nom: null }] }));
    await ouvrir();
    expect(lignes()).toHaveLength(1);
    expect(types()).toEqual([null]);
  });

  it('changer de type ne vide pas la recherche ; une recherche tapée en attente part AVEC le type (une seule question)', async () => {
    servir170();
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    vi.useFakeTimers();
    const champ = screen.getByRole('searchbox', { name: 'Chercher un mod' }) as HTMLInputElement;
    await fireEvent.input(champ, { target: { value: 'archive' } });
    await fireEvent.keyDown(champ, { key: 'Enter' });
    await vi.advanceTimersByTimeAsync(0);
    f.choisir.mockImplementation(async () => 'apparence');
    await fireEvent.click(boutonType());
    await vi.advanceTimersByTimeAsync(0);
    expect(appelsTous().at(-1)?.slice(2)).toEqual(['tous', 0, 50, 'archive', 'endorsements', 'apparence']);
    expect(champ.value).toBe('archive');
    // Une frappe dont la minuterie attend encore : elle part avec le nouveau type, jamais deux fois.
    await fireEvent.input(champ, { target: { value: 'armure' } });
    const n = appelsTous().length;
    f.choisir.mockImplementation(async () => 'traductions');
    await fireEvent.click(boutonType('Personnages et tenues'));
    await vi.advanceTimersByTimeAsync(0);
    expect(appelsTous().length).toBe(n + 1);
    expect(appelsTous().at(-1)?.slice(2)).toEqual(['tous', 0, 50, 'armure', 'endorsements', 'traductions']);
    await vi.advanceTimersByTimeAsync(2_000);
    expect(appelsTous().length).toBe(n + 1);
    expect(champ.value).toBe('armure');
    expect(screen.getByText('Aucun mod de type « Traductions » ne correspond à « armure » : essaie un autre mot.')).toBeTruthy();
  });

  it('MS3c (relevé de MS3b) : un type choisi depuis « Tous » garde un nombre JUSTE à « Recommandés » (relu tout de suite pour ce type)', async () => {
    servir170();
    await ouvrir();
    const reco = () => screen.getByRole('tab', { name: /Recommandés/ }).textContent?.trim() ?? '';
    expect(reco()).toContain(`(${reco170.total})`);
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    f.choisir.mockImplementation(async () => 'apparence');
    await fireEvent.click(boutonType());
    await attendre();
    // Le nombre de « Recommandés » pour ce type, sans avoir rouvert l'onglet (jamais disparu, jamais celui d'avant).
    expect(f.liste.mock.calls.some((c) => c[2] === 'recommandes' && c[7] === 'apparence')).toBe(true);
    expect(reco()).toContain(`(${recoVisuels170.total})`);
    if (recoVisuels170.total !== reco170.total) expect(reco()).not.toContain(`(${reco170.total})`);
    // Rouvert : rien n'est redemandé (sa première page est déjà là, pour ce type).
    const n = f.liste.mock.calls.length;
    await fireEvent.click(screen.getByRole('tab', { name: /Recommandés/ }));
    await attendre();
    expect(f.liste.mock.calls.length).toBe(n);
  });

  it('au canapé : A sur « 🏷 Type » ouvre la fenêtre ; après le choix la sélection revient sur lui (ou sur « Voir tous les types » si la liste est vide)', async () => {
    servir170();
    await ouvrir(true);
    f.choisir.mockImplementation(async () => 'outils');
    boutonType().focus();
    appliquer('valider');
    await attendre();
    expect(f.choisir).toHaveBeenCalledTimes(1);
    // CL-a : « Tous » n'est pas lu tant qu'il ne s'affiche pas (seulement les recommandés de ce type).
    expect(f.liste.mock.calls.filter((c) => c[7] === 'outils').map((c) => c.slice(2))).toEqual([['recommandes', 0, 25, null, null, 'outils']]);
    // Les recommandés de ce type (le relevé sert une liste vide pour un type) : « Voir tous les types » reçoit la sélection.
    const voirTous = screen.getByRole('button', { name: 'Voir tous les types' });
    expect(document.activeElement).toBe(voirTous);
    appliquer('valider');
    await attendre();
    expect(derniere()?.[7]).toBeNull();
    expect(document.activeElement).toBe(boutonType());
    // Sur « Tous », une liste filtrée non vide : la sélection reste sur « 🏷 Type », pas sur le premier mod.
    await fireEvent.click(screen.getByRole('tab', { name: /Tous/ }));
    await attendre();
    f.choisir.mockImplementation(async () => 'apparence');
    boutonType().focus();
    appliquer('valider');
    await attendre();
    expect(noms()).toEqual(tousApparence170.mods.map((m) => m.nom));
    expect(document.activeElement).toBe(boutonType('Personnages et tenues'));
  });
});

describe('CL (18/12) : moins d’attente à l’ouverture de « 📚 Trouver des mods »', () => {
  const garde = (l: ListeModsPc, ms = Date.UTC(2026, 11, 17, 13, 5)) => ({ liste: copie(l), garde_le_ms: ms });
  /** La page gardée revient du cœur avec ses clés triées (serde_json::Value) : jamais un faux « différent ». */
  const clesTriees = <T>(x: T): T => JSON.parse(JSON.stringify(x, (_k, v) => (v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, v[k]])) : v)));

  it('CL-a : les recommandés partent EN MÊME TEMPS que le savoir ; « Installer » attend le savoir', async () => {
    let savoirLu: (s: unknown) => void = () => {};
    f.savoir.mockImplementation(() => new Promise((ok) => (savoirLu = ok)));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    expect(f.liste.mock.calls.map((c) => c[2])).toEqual(['recommandes']);
    expect(s.mods.length).toBe(recommandes.mods.length);
    expect(s.desactivee(s.mods[0])).toBe(true);
    savoirLu(structuredClone(simu.savoir));
    await attendre();
    expect(s.desactivee(s.mods[0])).toBe(false);
    // CL-a : « Tous » (ni sa page 1, ni ses relectures) n'est pas lu tant qu'il ne s'affiche pas.
    expect(f.liste.mock.calls.some((c) => c[2] === 'tous')).toBe(false);
    expect(s.nombre('tous')).toBeNull();
    s.changerOnglet('tous');
    await attendre();
    expect(f.liste.mock.calls.filter((c) => c[2] === 'tous')).toHaveLength(1);
    expect(s.nombre('tous')).toBe(24713);
    s.fermer();
  });

  it('CL-b : la page gardée s’affiche tout de suite avec sa date ; relue IDENTIQUE, rien ne bouge', async () => {
    let relue: (l: ListeModsPc) => void = () => {};
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? clesTriees(garde(recommandes as unknown as ListeModsPc)) : null));
    f.liste.mockImplementation((_id: number, _d: string, liste: string) => (liste === 'recommandes' ? new Promise<ListeModsPc>((ok) => (relue = ok)) : Promise.resolve(page([]))));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    // Demandée pour CE profil, cette liste, cette taille de page.
    expect(f.gardee.mock.calls[0]).toEqual([12, 'cyberpunk2077', 'recommandes', 50, null, null, 'seb']);
    expect(s.charge).toBe(true);
    expect(s.mods.map((m) => m.nom)).toEqual(recommandes.mods.map((m) => m.nom));
    expect(s.ligneGardee).toBe(`🕘 Liste du ${new Date(Date.UTC(2026, 11, 17, 13, 5)).getDate().toString().padStart(2, '0')}/12 à ${String(new Date(Date.UTC(2026, 11, 17, 13, 5)).getHours()).padStart(2, '0')}h05, mise à jour en cours… Pour installer, attends un instant.`);
    // Rien ne s'installe depuis une page gardée pas encore relue.
    expect(s.desactivee(s.mods[0])).toBe(true);
    const avant = s.courant.mods;
    relue(copie(recommandes) as unknown as ListeModsPc);
    await attendre();
    expect(s.courant.mods).toBe(avant);
    expect(s.ligneGardee).toBeNull();
    expect(s.desactivee(s.mods[0])).toBe(false);
    s.fermer();
  });

  it('CL-b : relue DIFFÉRENTE, elle remplace la page gardée', async () => {
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Ancien' })])) : null));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    expect(s.mods.map((m) => m.nom)).toEqual(recommandes.mods.map((m) => m.nom));
    expect(s.ligneGardee).toBeNull();
    s.fermer();
  });

  it('CL-b : Firehouse injoignable, la page gardée reste, marquée hors ligne, sans installation ; un autre refus l’efface', async () => {
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Gardé' })])) : null));
    f.liste.mockImplementation(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    expect(s.mods.map((m) => m.nom)).toEqual(['Gardé']);
    expect(s.ligneGardee).toContain('📴 Firehouse ne répond pas');
    expect(s.desactivee(s.mods[0])).toBe(true);
    expect(s.courant.erreur).toBeNull();
    s.fermer();
    f.liste.mockImplementation(async () => {
      throw { sorte: 'jeton_refuse', motif: 'Ton jeton a été refusé.' };
    });
    const s2 = new ModsNexusJeu();
    s2.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    expect(s2.mods).toEqual([]);
    expect(s2.ligneGardee).toBeNull();
    expect(s2.courant.erreur).toBe('Ton jeton a été refusé.');
    s2.fermer();
  });

  it('CL-b : le nombre de « Tous » vient de sa page gardée (rien n’est lu) ; ouvert, il est relu', async () => {
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'tous' ? garde({ ...(copie(lecture1) as ListeModsPc), total: 28984 }) : null));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    expect(f.gardee.mock.calls.find((c) => c[2] === 'tous')).toEqual([12, 'cyberpunk2077', 'tous', 50, 'endorsements', null, 'seb']);
    expect(s.nombre('tous')).toBe(28984);
    expect(f.liste.mock.calls.some((c) => c[2] === 'tous')).toBe(false);
    s.changerOnglet('tous');
    await attendre();
    expect(f.liste.mock.calls.filter((c) => c[2] === 'tous')).toHaveLength(1);
    expect(s.nombre('tous')).toBe(24713);
    expect(s.ligneGardee).toBeNull();
    s.fermer();
  });

  it('CL-b : un autre jeu de Nexus choisi : rien depuis le cache, tout est relu', async () => {
    simu.jeu = { etat: 'a_choisir', domaine: null, nom: null, candidats: [{ domaine: 'xcom2', nom: 'XCOM 2', certitude: 'moyenne' }] };
    f.choisir.mockImplementation(async (_t: unknown, options: unknown) => (options as { valeur: unknown }[])[0].valeur);
    f.jeuNexus.mockImplementationOnce(async () => structuredClone(simu.jeu)).mockImplementationOnce(async () => ({ etat: 'pret', domaine: 'xcom2', nom: 'XCOM 2', candidats: [] }));
    f.gardee.mockImplementation(async () => garde(page([mod(1, { nom: 'Gardé' })])));
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    await s.choisirJeu();
    await attendre();
    expect(f.gardee).not.toHaveBeenCalled();
    expect(s.ligneGardee).toBeNull();
    expect(f.liste.mock.calls.at(-1)?.slice(1, 3)).toEqual(['xcom2', 'recommandes']);
    s.fermer();
  });

  it('CL-b : à l’écran, la date de la liste gardée est dite et les « Installer » grisés la désignent', async () => {
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Gardé' })])) : null));
    f.liste.mockImplementation(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    await ouvrir();
    expect(noms()).toEqual(['Gardé']);
    const b = within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }) as HTMLButtonElement;
    expect(grise(b)).toBe(true);
    expect(document.getElementById(b.getAttribute('aria-describedby')!)?.textContent).toContain('📴 Firehouse ne répond pas');
  });

  it('lot CL (U2) : hors ligne, la page gardée est relue toute seule (jamais pendant une partie, plus rien une fois fermée)', async () => {
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Gardé' })])) : null));
    f.liste.mockImplementation(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    vi.useFakeTimers();
    const s = new ModsNexusJeu();
    s.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    expect(s.ligneGardee).toContain('Frogtend réessaie tout seul');
    const lus = () => f.liste.mock.calls.filter((c) => c[2] === 'recommandes').length;
    expect(lus()).toBe(1);
    // Pendant une partie : rien ne part, l'attente reprend.
    simu.enPartie = true;
    await vi.advanceTimersByTimeAsync(RELECTURE_VERDICTS_MS + 10);
    expect(lus()).toBe(1);
    simu.enPartie = false;
    await vi.advanceTimersByTimeAsync(RELECTURE_VERDICTS_MS + 10);
    expect(lus()).toBe(2);
    expect(s.ligneGardee).toContain('📴');
    // Firehouse revenu : la liste relue remplace la page gardée, plus rien n'est relu tout seul.
    f.liste.mockImplementation(async () => page([mod(1, { nom: 'Gardé' }), mod(2, { nom: 'Nouveau' })]));
    await vi.advanceTimersByTimeAsync(RELECTURE_VERDICTS_MS + 10);
    expect(lus()).toBe(3);
    expect(s.mods.map((m) => m.nom)).toEqual(['Gardé', 'Nouveau']);
    expect(s.ligneGardee).toBeNull();
    await vi.advanceTimersByTimeAsync(3 * RELECTURE_VERDICTS_MS);
    expect(lus()).toBe(3);
    // Fermée hors ligne : plus aucune relecture.
    f.liste.mockImplementation(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    const s2 = new ModsNexusJeu();
    s2.ouvrir(12, 'Cyberpunk', false);
    await attendre();
    const avant = lus();
    s2.fermer();
    await vi.advanceTimersByTimeAsync(3 * RELECTURE_VERDICTS_MS);
    expect(lus()).toBe(avant);
    s.fermer();
  });

  it('lot CL (I2) : un quota (429) ou une réponse inutilisable laissent la page gardée, marquée avec le motif, jamais « hors ligne » ni relue seule', async () => {
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Gardé' })])) : null));
    for (const e of [
      { sorte: 'refus', motif: 'Nexus Mods a atteint sa limite de questions : réessaie vers 17:00.' },
      { sorte: 'inutilisable', motif: 'Firehouse a envoyé une réponse illisible.' },
    ]) {
      f.liste.mockReset();
      f.liste.mockImplementation(async () => {
        throw e;
      });
      vi.useFakeTimers();
      const s = new ModsNexusJeu();
      s.ouvrir(12, 'Cyberpunk', false);
      await attendre();
      expect(s.mods.map((m) => m.nom)).toEqual(['Gardé']);
      expect(s.ligneGardee).not.toContain('📴');
      expect(s.ligneGardee).toContain(e.motif);
      expect(s.desactivee(s.mods[0])).toBe(true);
      expect(s.courant.erreur).toBeNull();
      await vi.advanceTimersByTimeAsync(3 * RELECTURE_VERDICTS_MS);
      expect(f.liste.mock.calls.filter((c) => c[2] === 'recommandes')).toHaveLength(1);
      s.fermer();
      vi.useRealTimers();
    }
  });

  it('lot CL (U5) : avant le retour du savoir, « Installer » reste focalisable (aria-disabled) et désigne « Frogtend vérifie comment poser… »', async () => {
    let savoirLu: (s: unknown) => void = () => {};
    f.savoir.mockImplementation(() => new Promise((ok) => (savoirLu = ok)));
    await ouvrir();
    const b = within(lignes()[0]).getByRole('button', { name: /^⬇ Installer/ }) as HTMLButtonElement;
    expect(b.disabled).toBe(false);
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(document.getElementById(b.getAttribute('aria-describedby')!)?.textContent).toBe(ATTENTE_SAVOIR);
    // Le geste est refusé (rien ne s'installe).
    await fireEvent.click(b);
    await attendre();
    expect(f.installer).not.toHaveBeenCalled();
    savoirLu(structuredClone(simu.savoir));
    await attendre();
    expect(grise(b)).toBe(false);
    // U3 : la ligne reste à sa place, vide.
    const ligne = document.getElementById('mods-nx-gardee');
    expect(ligne).toBeTruthy();
    expect(ligne?.textContent).toBe('');
  });

  it('lot CL (U4) : la page gardée remplacée par une liste différente où la ligne choisie n’est plus : le focus va à sa place', async () => {
    let relue: (l: ListeModsPc) => void = () => {};
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Un' }), mod(2, { nom: 'Deux' })])) : null));
    f.liste.mockImplementation((_id: number, _d: string, liste: string) => (liste === 'recommandes' ? new Promise<ListeModsPc>((ok) => (relue = ok)) : Promise.resolve(page([]))));
    await ouvrir();
    expect(noms()).toEqual(['Un', 'Deux']);
    // La ligne choisie (« Un ») disparaît de la liste relue : le focus va à sa place (jamais perdu sur la page).
    const un = lignes()[0];
    (un.querySelector<HTMLElement>('[data-sorte="nom"]') ?? un).focus();
    expect(document.activeElement?.closest('li[data-cle]')).toBe(un);
    relue(page([mod(3, { nom: 'Trois' }), mod(2, { nom: 'Deux' })]));
    await attendre();
    expect(noms()).toEqual(['Trois', 'Deux']);
    expect(document.activeElement?.closest('li[data-cle]')).toBeTruthy();
  });

  it('lot CL (U4) : la page gardée effacée (jeton refusé) : le focus qui y était va au secours, jamais perdu', async () => {
    let relue: (l: ListeModsPc) => void = () => {};
    let refuser: (e: unknown) => void = () => {};
    f.gardee.mockImplementation(async (_id: unknown, _d: unknown, liste: unknown) => (liste === 'recommandes' ? garde(page([mod(1, { nom: 'Un' })])) : null));
    f.liste.mockImplementation((_id: number, _d: string, liste: string) =>
      liste === 'recommandes' ? new Promise<ListeModsPc>((ok, ko) => ((relue = ok), (refuser = ko))) : Promise.resolve(page([])),
    );
    await ouvrir();
    const un = lignes()[0];
    (un.querySelector<HTMLElement>('[data-sorte="nom"]') ?? un).focus();
    void relue;
    refuser({ sorte: 'jeton_refuse', motif: 'Ton jeton a été refusé.' });
    await attendre();
    expect(lignes()).toHaveLength(0);
    expect(document.activeElement).not.toBe(document.body);
    expect(document.activeElement?.isConnected).toBe(true);
  });
});

describe('1.79 A : une fiche à plusieurs jeux de Nexus (Kingdom Hearts HD 1.5+2.5, collection réelle)', () => {
  const collection = () => copie(khCollection.jeux_nexus) as EntreeCollectionPc[];
  const boutons = () => [...document.querySelectorAll<HTMLElement>('[data-sous-jeu]')];
  beforeEach(() => {
    const c = collection();
    c[3].etat = 'en_preparation';
    simu.jeu = { etat: 'a_choisir_sous_jeu', domaine: null, nom: null, candidats: [], collection: c, sous_jeu: null } satisfies JeuNexusPc;
    f.jeuNexus.mockImplementation(async (_id: number, domaine?: string | null) => {
      if (!domaine) return structuredClone(simu.jeu);
      return { ...(structuredClone(simu.jeu) as JeuNexusPc), etat: 'pret', domaine, nom: null, sous_jeu: domaine } satisfies JeuNexusPc;
    });
  });

  it('au bureau : la question seule, rien deviné ; un clic choisit le jeu et lit ses mods', async () => {
    await ouvrir();
    expect(screen.getByText('🎮 Quel jeu de la collection ?')).toBeTruthy();
    expect(boutons().map((b) => b.textContent?.trim())).toEqual([
      '🎮 Kingdom Hearts II Final Mix', '🎮 Kingdom Hearts Final Mix', '🎮 Kingdom Hearts Re:Chain of Memories', '🎮 Kingdom Hearts Birth by Sleep Final Mix',
    ]);
    expect(boutons().every((b) => b.getAttribute('aria-pressed') === 'false')).toBe(true);
    // Aucune liste lue tant que rien n'est choisi, et aucun « disabled » (la manette ne saute pas un jeu grisé).
    expect(f.liste).not.toHaveBeenCalled();
    expect(boutons().some((b) => (b as HTMLButtonElement).disabled)).toBe(false);
    const prepare = boutons()[3];
    expect(prepare.getAttribute('aria-disabled')).toBe('true');
    expect(document.getElementById(prepare.getAttribute('aria-describedby')!)?.textContent).toContain('Firehouse prépare encore ce jeu');
    await fireEvent.click(prepare);
    await attendre();
    expect(f.jeuNexus.mock.calls.some((c) => c[1])).toBe(false);
    await fireEvent.click(boutons()[1]);
    await attendre();
    expect(f.jeuNexus).toHaveBeenCalledWith(12, 'kingdomheartsfinalmix', 'Kingdom Hearts Final Mix');
    expect(boutons()[1].getAttribute('aria-pressed')).toBe('true');
    expect(f.liste.mock.calls.every((c) => c[1] === 'kingdomheartsfinalmix')).toBe(true);
    expect(f.liste).toHaveBeenCalled();
  });

  it('deux sélecteurs montés ensemble : jamais deux fois le même id (la question et les phrases désignées)', async () => {
    const entrees = collection();
    entrees[3].etat = 'en_preparation';
    const props = { entrees, choisi: null, titre: 'Kingdom Hearts HD 1.5+2.5', onchoisir: () => {} };
    render(ChoixSousJeu, { props });
    render(ChoixSousJeu, { props });
    const ids = [...document.querySelectorAll('[id]')].map((e) => e.id);
    expect(ids.length).toBe(4);
    expect(new Set(ids).size).toBe(ids.length);
    for (const g of screen.getAllByRole('group')) expect(document.getElementById(g.getAttribute('aria-labelledby')!)?.closest('section')).toBe(g.closest('section'));
  });

  it('1.79 D : les mods gardés par Firehouse du jeu choisi, relus pour un autre jeu ; au canapé, A sur « ⬆ » ouvre le parcours Nexus', async () => {
    f.locaux.mockImplementation(async (_id: unknown, d: unknown) =>
      d === 'kingdomhearts2finalmix' ? { mods: copie(khLocaux.mods).map((m) => ({ ...m, pose: false })), garde_le_ms: 1, hors_ligne: false } : { mods: [], garde_le_ms: null, hors_ligne: false },
    );
    await ouvrir(true);
    // Rien de lu tant que le jeu de la collection n'est pas choisi.
    expect(f.locaux).not.toHaveBeenCalled();
    expect(document.querySelector('[data-gardes-firehouse]')).toBeNull();
    boutons()[0].focus();
    appliquer('valider');
    await attendre();
    expect(f.locaux).toHaveBeenCalledWith(12, 'kingdomhearts2finalmix', 'seb');
    const section = document.querySelector<HTMLElement>('[data-gardes-firehouse]')!;
    // Seb (30/12) : repliée par défaut — une ligne-bouton avec le nombre, aucune ligne ; A la déplie.
    const bascule = section.querySelector<HTMLElement>('[data-gardes-basculer]')!;
    expect(bascule.getAttribute('aria-expanded')).toBe('false');
    expect(bascule.textContent).toContain('📦 Gardés par Firehouse (18)');
    expect(within(section).queryAllByText('MP Cost Reduction')).toHaveLength(0);
    bascule.focus();
    appliquer('valider');
    await attendre();
    expect(bascule.getAttribute('aria-expanded')).toBe('true');
    expect(within(section).getAllByText('MP Cost Reduction')).toHaveLength(2);
    const installer = section.querySelector<HTMLElement>('[data-local-installer="06bc9a0f9e9c331c"]')!;
    expect(installer.getAttribute('aria-disabled')).toBe('true');
    expect(grise(installer) && !(installer as HTMLButtonElement).disabled).toBe(true);
    const remplacer = section.querySelector<HTMLElement>('[data-local-remplacer="06bc9a0f9e9c331c"]')!;
    remplacer.focus();
    appliquer('valider');
    await attendre();
    expect(f.installer).toHaveBeenCalledWith(12, 'kingdomhearts2finalmix', { mod_id: 269, nom: 'MP Cost Reduction' }, new Map(), 1109);
    // B, la sélection dans la section : elle se replie, la sélection revient sur la ligne-bouton ; la page reste.
    const back = vi.mocked(history.back);
    back.mockClear();
    section.querySelector<HTMLElement>('[data-local-remplacer="06bc9a0f9e9c331c"]')!.focus();
    appliquer('retour');
    await attendre();
    expect(bascule.getAttribute('aria-expanded')).toBe('false');
    expect(document.activeElement).toBe(bascule);
    expect(back).not.toHaveBeenCalled();
    // Rouverte, puis le sous-jeu changé et revenu : le dépli de la session est gardé pour ce jeu.
    appliquer('valider');
    await attendre();
    expect(bascule.getAttribute('aria-expanded')).toBe('true');
    // Un autre jeu de la collection : sa liste à lui (vide ici), la section s'en va.
    boutons()[1].focus();
    appliquer('valider');
    await attendre();
    expect(f.locaux).toHaveBeenLastCalledWith(12, 'kingdomheartsfinalmix', 'seb');
    expect(document.querySelector('[data-gardes-firehouse]')).toBeNull();
    f.locaux.mockImplementation(async () => ({ mods: [], garde_le_ms: null, hors_ligne: false }));
  });

  it('au canapé : le premier jeu prêt prend la sélection, A le choisit', async () => {
    await ouvrir(true);
    await attendre();
    const premier = boutons()[0];
    expect(premier.hasAttribute('data-focus-premier')).toBe(true);
    premier.focus();
    appliquer('valider');
    await attendre();
    expect(f.jeuNexus).toHaveBeenCalledWith(12, 'kingdomhearts2finalmix', 'Kingdom Hearts II Final Mix');
    expect(boutons()[0].getAttribute('aria-pressed')).toBe('true');
    expect(document.activeElement?.isConnected).toBe(true);
  });
});
