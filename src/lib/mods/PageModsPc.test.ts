// 🧩 M2a : la page des mods d'un jeu PC (la liste commune des mods, source « jeu PC ») — au bureau et au canapé, pour
// n'importe quel jeu PC : les mods posés par Frogtend (retirer), ceux que Firehouse propose (installer), les anciens mods
// de Vortex (ranger de nouveau, remettre), une action à la fois, la ligne gardée, le focus jamais en haut, les verrous
// (partie en cours, GOG Galaxy ouvert) dits à hauteur des boutons, LB / RB et A / B au canapé.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { ArchiveAncienne, EtatVortex, ModInstalle, ModVortex, PrevisionAnciens, ReconnaissanceAnciens } from '$lib/api';
import type { ModJeu } from './mods';

const simu = vi.hoisted(() => ({
  poses: [] as ModInstalle[],
  proposes: [] as ModJeu[] | null,
  vortex: null as EtatVortex | null,
  possibles: true,
  enPartie: false,
  // Lot LO : `jeux` (vide : jeu sans boutique) — les questions de Vortex y lisent la boutique du jeu.
  tele: { charge: true, jeux: {} as Record<number, unknown> },
  pc: { dossierAnciensMods: '' },
  anciens: null as ReconnaissanceAnciens | null,
  // TM2 : la page « mods et correctifs » servie avec les mods proposés (contrat 13 : `page_mods`).
  pageMods: null as string | null,
}));
const f = vi.hoisted(() => ({
  modsInstalles: vi.fn(),
  jeuTriches: vi.fn(),
  modsVortexEtat: vi.fn(),
  remettre: vi.fn(async (..._a: unknown[]) => ({ remis: 3, places_prises: 0, changes: 0, deploiement_remis: false })),
  retirerMod: vi.fn(async (..._a: unknown[]) => ({ ranges: 3, changes: 0, partis: 0, places_prises: 0, erreurs: 0, coinces: 0, mods: 1 })),
  toutRanger: vi.fn(async (..._a: unknown[]) => ({ ranges: 5, changes: 0, partis: 0, places_prises: 0, erreurs: 0, coinces: 0, mods: 2 })),
  toutRemettre: vi.fn(async (..._a: unknown[]) => ({ remis: 9, places_prises: 0, changes: 0, deploiement_remis: true })),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  toast: vi.fn(),
  retirerModPose: vi.fn(async (..._a: unknown[]) => true),
  installerModPropose: vi.fn(async (..._a: unknown[]) => true),
  abri: vi.fn(async (_id: number, _op: string, faire: () => Promise<unknown>) => faire()),
  anciensLire: vi.fn(),
  anciensPrevoir: vi.fn(),
  anciensReconnaitre: vi.fn(),
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  choisirDossier: vi.fn(async () => null as string | null),
  arreter: vi.fn(async (..._a: unknown[]) => true),
  dossiersProposes: vi.fn(async () => [] as string[]),
  reglerPc: vi.fn(async (..._a: unknown[]) => {}),
  modsPcFiche: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  modsRisque: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null })),
  // MS2 : « Trouver des mods » (servi par Firehouse) — ici sans jeu de Nexus connu (la liste servie est testée à part,
  // PageModsNexus.test.ts) : seuls comptent l'onglet d'ouverture et les mods proposés par Firehouse (contrat 1.19).
  jeuNexus: vi.fn(async (..._a: unknown[]): Promise<unknown> => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' })),
  savoirNx: vi.fn(async (..._a: unknown[]): Promise<unknown> => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' })),
  copieAvantMod: vi.fn(async (..._a: unknown[]) => true),
  openUrl: vi.fn(async (..._a: unknown[]) => {}),
}));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: (...a: unknown[]) => f.copieAvantMod(...a) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: (...a: unknown[]) => f.openUrl(...a) }));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e,
  api: {
    modsInstalles: (...a: unknown[]) => f.modsInstalles(...a),
    jeuTriches: (...a: unknown[]) => f.jeuTriches(...a),
    modsVortexEtat: (...a: unknown[]) => f.modsVortexEtat(...a),
    modsVortexRemettre: (...a: unknown[]) => f.remettre(...a),
    modsVortexRetirerMod: (...a: unknown[]) => f.retirerMod(...a),
    modsVortexToutRanger: (...a: unknown[]) => f.toutRanger(...a),
    modsVortexToutRemettre: (...a: unknown[]) => f.toutRemettre(...a),
    modsAnciensLire: (...a: unknown[]) => f.anciensLire(...a),
    modsAnciensPrevoir: (...a: unknown[]) => f.anciensPrevoir(...a),
    modsAnciensReconnaitre: (...a: unknown[]) => f.anciensReconnaitre(...a),
    modsAnciensArreter: (...a: unknown[]) => f.arreter(...a),
    modsAnciensDossiersProposes: () => f.dossiersProposes(),
    modsPcFiche: (...a: unknown[]) => f.modsPcFiche(...a),
    modsRisque: (...a: unknown[]) => f.modsRisque(...a),
    modsPcJeuNexus: (...a: unknown[]) => f.jeuNexus(...a),
    modsPcDemande: async () => null,
    modsPcSavoir: (...a: unknown[]) => f.savoirNx(...a),
    modsPcListe: async () => ({ total: 0, offset: 0, count: 0, version_jeu_reconnue: null, verifications_en_cours: 0, mods: [] }),
  },
}));
vi.mock('$lib/reglages/choixDossier', () => ({ choisirDossierAnciensMods: () => f.choisirDossier() }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  choisir: (...a: unknown[]) => f.choisir(...a),
  informer: (...a: unknown[]) => f.informer(...a),
}));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' }, profil: {}, pc: simu.pc }, reglerPc: (...a: unknown[]) => f.reglerPc(...a) }));
// TM1 : la coquille « 🎯 Triches et mods » monte la page des mods ; son onglet Triches est remplacé par une page factice.
vi.mock('./PageTriches.svelte', async () => ({ default: (await import('./essaisPageTriches.svelte')).default }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(async () => {}), replaceState: vi.fn() }));
vi.mock('$lib/ludotheque/jeu.svelte', async () => {
  const { partieSimulee, jeuSimule } = await import('./essaisPartie.svelte');
  return {
  lancementImpossible: () => simu.enPartie || partieSimulee.enCours,
  partie: { enJeu: null },
  modsPcPossibles: () => simu.possibles && jeuSimule.possibles,
  // Revue TM1 : un jeu sans mods possibles garde « 🧩 Installés » quand il reste des mods de Vortex.
  restesModsPc: async () => !(simu.possibles && jeuSimule.possibles) && !!simu.vortex && (await import('./vortex')).blocVortexVisible(simu.vortex),
  retirerModPose: (...a: unknown[]) => f.retirerModPose(...a),
  installerModPropose: (...a: unknown[]) => f.installerModPropose(...a),
  };
});
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu.tele }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (...a: unknown[]) => f.abri(...(a as Parameters<typeof f.abri>)) }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>) => travail(42) }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/triches?jeu=12&titre=Un%20jeu') }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageTrichesEtMods from './PageTrichesEtMods.svelte';
import { jeuSimule, partieSimulee } from './essaisPartie.svelte';
import { oublierFichesDeLaSession, REESSAI_FICHE_MS } from './modsPc.svelte';
import { etat } from '$lib/etat.svelte';
import { appliquer } from '$lib/taodbox/manette.svelte';

const retour = vi.spyOn(history, 'back').mockImplementation(() => {});
Element.prototype.scrollIntoView = () => {};

const pose = (nom: string, x: Partial<ModInstalle> = {}): ModInstalle => ({ cle: `${nom}-cle`, mod_nom: nom, fichier: 'a.zip', pose_le: '1', etat: 'installe', fichiers: [], ...x });
const fichier = { nom: 'x.zip', taille: 2048, sha256: null, url: 'https://github.com/a/b/releases/download/v1/x.zip', licence: 'MIT', licence_libre: true, pre_version: false, depot: 'a/b', depot_deplace: false, methode: 'extraire', cible: { base: 'jeu', dossier: '' }, a_confirmer: false, consignes_url: null };
const propose = (nom: string, x: Partial<ModJeu> = {}): ModJeu => ({ nom, description: `${nom} makes the game better.`, fichiers: [fichier], ...x });
const vm = (nom: string, fichiers = 3): ModVortex => ({ source: `${nom}-1-1`, nom, fichiers });
function vortex(x: Partial<EtatVortex> = {}): EtatVortex {
  return {
    present: false,
    refus: null,
    mods: [],
    fichiers: 0,
    octets: 0,
    retrait: null,
    retires: [],
    remis: [],
    diagnostic: { version: '1.0', version_precedente: null, refus: [], plante: null, erreurs_scripts: 0, outil_scripts: null },
    en_cause: [],
    verrou: null,
    ...x,
  };
}

async function attendre() {
  for (let i = 0; i < 10; i++) {
    await tick();
    await Promise.resolve();
  }
}
async function ouvrir(canape = false) {
  adresse.url = new URL(`http://localhost${canape ? '/taodbox' : ''}/triches?jeu=12&titre=Un%20jeu`);
  if (canape) document.documentElement.setAttribute('data-taodbox', '');
  render(PageTrichesEtMods);
  await attendre();
}
const lignes = () => [...document.querySelectorAll<HTMLElement>('li[data-cle]')];
const nomsAffiches = () => lignes().map((l) => l.querySelector('[data-sorte="nom"]')?.textContent?.trim());
const ligneDe = (nom: string) => lignes().find((l) => l.querySelector('[data-sorte="nom"]')?.textContent?.trim() === nom)!;
/** MS2 : les onglets de la liste (« Sortes de mods »), sans la barre du haut. */
const sousOnglets = () => within(screen.getByRole('tablist', { name: 'Sortes de mods' })).getAllByRole('tab').map((t) => t.textContent?.trim());
/** MS2 : le bouton de la section repliée du passé (Vortex, anciens téléchargements). */
const boutonPasse = () => screen.getByRole('button', { name: /^(🕰 Anciens mods|🗂 Retrouver des mods téléchargés autrefois)/ });
/** MS2 : déplie la section « 🕰 Anciens mods » (rangés, anciennes archives, Reconnaître, Tout ranger / remettre). */
async function deplierPasse() {
  if (boutonPasse().getAttribute('aria-expanded') !== 'true') await fireEvent.click(boutonPasse());
  await attendre();
}

beforeEach(() => {
  simu.poses = [pose('DXVK')];
  simu.proposes = [propose('Widescreen Fix')];
  simu.vortex = vortex({ remis: [vm('Remis A')], retires: [vm('Rangé B'), vm('Rangé C', 12)] });
  simu.possibles = true;
  simu.enPartie = false;
  simu.tele.charge = true;
  simu.tele.jeux = {};
  partieSimulee.enCours = false;
  jeuSimule.possibles = true;
  for (const x of Object.values(f)) x.mockClear();
  f.jeuNexus.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' }));
  f.modsInstalles.mockImplementation(async () => structuredClone(simu.poses));
  f.jeuTriches.mockImplementation(async () => (simu.proposes === null ? Promise.reject({ sorte: 'reseau', motif: 'injoignable' }) : { mods: structuredClone(simu.proposes), page_mods: simu.pageMods }));
  f.modsVortexEtat.mockImplementation(async () => structuredClone(simu.vortex));
  f.confirmer.mockImplementation(async () => true);
  f.retirerModPose.mockImplementation(async () => true);
  simu.pc.dossierAnciensMods = '';
  simu.anciens = null;
  simu.pageMods = null;
  f.copieAvantMod.mockImplementation(async () => true);
  f.anciensLire.mockImplementation(async () => structuredClone(simu.anciens));
  f.choisir.mockImplementation(async () => null);
  f.modsPcFiche.mockImplementation(async () => null);
  oublierFichesDeLaSession();
  (etat.profilOuvert as { id: string }).id = 'seb';
  retour.mockClear();
  document.documentElement.removeAttribute('data-taodbox');
});
afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute('data-taodbox');
});

describe('le bandeau d’un jeu à anti-triche (Seb, 08/12)', () => {
  const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
  const risque = (t: string | null) => ({ anti_triche: t ? 'BattlEye' : null, en_ligne: null, inconnu: false, anti_triche_texte: t });

  it('la phrase du cœur, en tête de « Mes mods », au bureau comme au canapé (jamais un élément à focaliser)', async () => {
    f.modsRisque.mockImplementation(async () => risque(phrase));
    for (const canape of [false, true]) {
      await ouvrir(canape);
      const p = screen.getByText(phrase);
      expect(p.closest('[tabindex]')).toBeNull();
      expect(f.modsRisque).toHaveBeenCalledWith(12);
      cleanup();
    }
    f.modsRisque.mockImplementation(async () => risque(null));
  });

  it('aucun anti-triche, ou le cœur en erreur : pas de bandeau, la liste quand même', async () => {
    f.modsRisque.mockImplementationOnce(async () => risque(null));
    await ouvrir();
    expect(screen.queryByText(/anti-triche/)).toBeNull();
    cleanup();
    f.modsRisque.mockImplementationOnce(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    await ouvrir();
    expect(screen.queryByText(/anti-triche/)).toBeNull();
    expect(lignes().length).toBeGreaterThan(0);
  });

  it('un jeu où les mods ne sont pas possibles : le risque n’est pas lu', async () => {
    simu.possibles = false;
    f.modsRisque.mockClear();
    await ouvrir();
    expect(f.modsRisque).not.toHaveBeenCalled();
  });
});

describe('la page des mods d’un jeu PC, au bureau', () => {
  it('le titre, le résumé, les onglets par origine (un onglet vide ne se montre pas), une commande par ligne', async () => {
    await ouvrir();
    // TM1 : un seul titre et un seul « ← Retour », ceux de la page « 🎯 Triches et mods ».
    expect(screen.getAllByRole('heading', { level: 1 }).map((h) => h.textContent)).toEqual(['🎯 Triches et mods — Un jeu']);
    expect(screen.getAllByRole('button', { name: '← Retour' })).toHaveLength(1);
    // MS2 : « Installés » ne montre que ce qui est DANS le jeu ; le passé est replié en bas (avec ses nombres).
    expect(screen.getByText('1 mod posé par Frogtend · 1 ancien mod remis dans le jeu')).toBeTruthy();
    expect(screen.getByRole('tab', { name: '🧩 Installés' }).getAttribute('aria-selected')).toBe('true');
    expect(sousOnglets()).toEqual(['Tout (2)', '✅ Posés par Frogtend (1)', '🧩 Anciens mods remis (1)']);
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    expect(within(ligneDe('DXVK')).getByRole('button', { name: /^🗑 Retirer/ })).toBeTruthy();
    expect(within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ })).toBeTruthy();
    // La fiche du premier mod, à droite.
    expect(within(screen.getByRole('complementary', { name: 'Fiche du mod' })).getByRole('heading', { name: 'DXVK' })).toBeTruthy();
    expect(boutonPasse().textContent?.trim()).toBe('🕰 Anciens mods (Vortex, anciens téléchargements) : 2 rangés ▾');
    // Revue interface : « Tout ranger de nouveau » agit sur les mods REMIS (dans le jeu) : visible hors du passé ;
    // « Tout remettre » (les rangés) seulement section dépliée.
    expect(screen.getByRole('button', { name: '🧹 Tout ranger de nouveau (1)' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: /Tout remettre/ })).toBeNull();
    await deplierPasse();
    expect(sousOnglets()).toEqual(['Tout (4)', '✅ Posés par Frogtend (1)', '🧩 Anciens mods remis (1)', '📦 Anciens mods rangés (2)']);
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A', 'Rangé B', 'Rangé C']);
    expect(within(ligneDe('Rangé C')).getByText('📦 Ancien mod de Vortex, rangé à part dans le dossier du jeu (12 fichiers)')).toBeTruthy();
    // « Tout ranger » et « Tout remettre » : la liste entière des anciens mods, dans la section dépliée.
    expect(screen.getByRole('button', { name: '🧹 Tout ranger de nouveau (1)' })).toBeTruthy();
    expect(screen.getByRole('button', { name: '↩ Tout remettre comme avant (2)' })).toBeTruthy();
  });

  it('« Retirer » un mod posé : l’action de toujours, puis tout est relu ; la ligne reste et garde le focus', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: '✅ Posés par Frogtend (1)' }));
    const b = within(ligneDe('DXVK')).getByRole('button', { name: /^🗑 Retirer/ });
    b.focus();
    f.retirerModPose.mockImplementation(async () => {
      simu.poses = [];
      return true;
    });
    await fireEvent.click(b);
    await attendre();
    expect(f.retirerModPose).toHaveBeenCalledWith(12, expect.objectContaining({ cle: 'DXVK-cle', mod_nom: 'DXVK' }));
    expect(f.modsInstalles).toHaveBeenCalledTimes(2);
    // Plus posé : il disparaît de la liste relue (il n'est plus un mod de ce jeu) ; le focus n'est jamais en haut.
    expect(document.activeElement).not.toBe(document.body);
    expect(document.activeElement?.textContent).toBe('← Retour');
  });

  it('une action garde sa ligne dans l’onglet, même si elle change d’onglet ; le focus revient à sa commande', async () => {
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('tab', { name: '📦 Anciens mods rangés (2)' }));
    const b = within(ligneDe('Rangé B')).getByRole('button', { name: /^↩ Remettre/ });
    b.focus();
    f.remettre.mockImplementation(async () => {
      simu.vortex = vortex({ remis: [vm('Remis A'), vm('Rangé B')], retires: [vm('Rangé C', 12)] });
      return { remis: 3, places_prises: 0, changes: 0, deploiement_remis: false };
    });
    await fireEvent.click(b);
    await attendre();
    expect(f.confirmer.mock.calls[0][0]).toBe('↩ Remettre « Rangé B » ?');
    expect(f.abri).toHaveBeenCalledWith(12, 'avant_mod', expect.any(Function), { jeuPc: true });
    expect(f.remettre).toHaveBeenCalledWith(12, 'Rangé B-1-1', 42);
    // « Rangé B » est maintenant remis (autre onglet) : sa ligne reste affichée ici, avec sa nouvelle commande.
    expect(nomsAffiches()).toEqual(['Rangé B', 'Rangé C']);
    const ici = document.activeElement as HTMLElement;
    expect(ici.closest('li')).toBe(ligneDe('Rangé B'));
    expect(ici.textContent).toBe('🧹 Ranger');
    // Au prochain changement d'onglet, la ligne s'en va.
    await fireEvent.click(screen.getByRole('tab', { name: 'Tout (4)' }));
    await fireEvent.click(screen.getByRole('tab', { name: '📦 Anciens mods rangés (1)' }));
    expect(nomsAffiches()).toEqual(['Rangé C']);
  });

  it('« Ranger » un mod remis : confirmation, parties à l’abri, puis le cœur', async () => {
    await ouvrir();
    await fireEvent.click(within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }));
    await attendre();
    expect(f.confirmer.mock.calls[0][0]).toBe('🧹 Ranger « Remis A » ?');
    expect((f.confirmer.mock.calls[0][1] as { libelleValider: string }).libelleValider).toBe('🧹 Ranger');
    expect((f.confirmer.mock.calls[0][1] as { danger: boolean }).danger).toBe(true);
    expect(f.retirerMod).toHaveBeenCalledWith(12, 'Remis A-1-1', 42);
  });

  it('essai de Seb (0.241.0) : « Ranger » le mod remis en tête de « Tout » : la ligne garde sa place et le focus', async () => {
    simu.poses = [];
    simu.vortex = vortex({ remis: [vm('Remis A')], retires: [vm('Rangé B'), vm('Rangé C', 12), vm('Rangé D')] });
    await ouvrir();
    await deplierPasse();
    expect(screen.getByRole('tab', { name: 'Tout (4)' }).getAttribute('aria-selected')).toBe('true');
    const avant = nomsAffiches();
    expect(avant).toEqual(['Remis A', 'Rangé B', 'Rangé C', 'Rangé D']);
    const b = within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ });
    b.focus();
    f.retirerMod.mockImplementation(async () => {
      simu.vortex = vortex({ remis: [], retires: [vm('Rangé B'), vm('Rangé C', 12), vm('Rangé D'), vm('Remis A')] });
      return { ranges: 3, changes: 0, partis: 0, places_prises: 0, erreurs: 0, coinces: 0, mods: 1 };
    });
    await fireEvent.click(b);
    await attendre();
    expect(f.retirerMod).toHaveBeenCalledWith(12, 'Remis A-1-1', 42);
    // Rangé, il irait avec les rangés (en dernier) : il reste en tête, à la même place, et garde le focus.
    expect(nomsAffiches()).toEqual(avant);
    const ici = document.activeElement as HTMLElement;
    expect(ici.closest('li')).toBe(lignes()[0]);
    expect(ici.closest('li')).toBe(ligneDe('Remis A'));
    expect(ici.textContent).toBe('↩ Remettre');
    // Un autre onglet puis « Tout » de nouveau : la liste reprend son ordre (le mod rangé avec les rangés).
    await fireEvent.click(screen.getByRole('tab', { name: '📦 Anciens mods rangés (4)' }));
    await fireEvent.click(screen.getByRole('tab', { name: 'Tout (4)' }));
    expect(nomsAffiches()).toEqual(['Rangé B', 'Rangé C', 'Rangé D', 'Remis A']);
  });

  it('« Annuler » : rien n’est fait, et le focus reste à la ligne', async () => {
    f.confirmer.mockImplementation(async () => false);
    await ouvrir();
    const b = within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ });
    b.focus();
    await fireEvent.click(b);
    await attendre();
    expect(f.retirerMod).not.toHaveBeenCalled();
    expect((document.activeElement as HTMLElement).closest('li')).toBe(ligneDe('Remis A'));
  });

  it('« Installer » un mod proposé (MS2 : dans « Trouver des mods ») : l’action de toujours (accord chiffré dans jeu.svelte)', async () => {
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' }));
    await attendre();
    expect(f.installerModPropose).toHaveBeenCalledWith(12, expect.objectContaining({ nom: 'Widescreen Fix' }));
  });

  it('une action à la fois : pendant une action, les autres commandes sont grisées', async () => {
    let finir: (v: boolean) => void = () => {};
    f.retirerModPose.mockImplementation(() => new Promise<boolean>((r) => (finir = r)));
    await ouvrir();
    await fireEvent.click(within(ligneDe('DXVK')).getByRole('button', { name: /^🗑 Retirer/ }));
    await attendre();
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }));
    expect(f.retirerMod).not.toHaveBeenCalled();
    finir(false);
    await attendre();
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(false);
  });

  it('pendant une partie : rien ne change, et c’est dit à hauteur des boutons', async () => {
    simu.enPartie = true;
    await ouvrir();
    const motif = screen.getByText(/Le jeu est en cours/);
    for (const b of lignes().map((l) => l.querySelector<HTMLButtonElement>('[data-commande]')!)) {
      expect(b.disabled).toBe(true);
      expect(b.getAttribute('aria-describedby')).toBe(motif.id);
    }
  });

  it('Vortex ouvert : « Ranger » est grisé (le mod de Frogtend reste libre), « C’est fait, revérifier »', async () => {
    simu.vortex = vortex({ remis: [vm('Remis A')], verrou: 'vortex' });
    await ouvrir();
    expect(screen.getByText(/Ferme Vortex d’abord/)).toBeTruthy();
    expect((within(ligneDe('DXVK')).getByRole('button', { name: /^🗑 Retirer/ }) as HTMLButtonElement).disabled).toBe(false);
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(true);
    simu.vortex = vortex({ remis: [vm('Remis A')] });
    await fireEvent.click(screen.getByRole('button', { name: '🔁 C’est fait, revérifier' }));
    await attendre();
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(false);
  });

  it('lot LO (Seb, 15/12) : GOG Galaxy ouvert ne bloque plus rien — aucun bandeau « Ferme GOG Galaxy », Installer, Retirer et Ranger actifs', async () => {
    // Un cœur d'avant le lot LO dirait encore « galaxy » : l'écran ne le traite plus comme un verrou.
    simu.vortex = vortex({ remis: [vm('Remis A')], verrou: 'galaxy' as never });
    await ouvrir();
    expect(document.body.textContent).not.toContain('Galaxy');
    expect((within(ligneDe('DXVK')).getByRole('button', { name: /^🗑 Retirer/ }) as HTMLButtonElement).disabled).toBe(false);
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(false);
    for (const e of document.querySelectorAll('[aria-describedby]'))
      for (const id of e.getAttribute('aria-describedby')!.split(' ')) expect(document.getElementById(id)?.textContent ?? '').not.toContain('Galaxy');
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    const b = screen.getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' }) as HTMLButtonElement;
    expect(b.disabled).toBe(false);
    await fireEvent.click(b);
    await attendre();
    expect(f.installerModPropose).toHaveBeenCalledWith(12, expect.objectContaining({ nom: 'Widescreen Fix' }));
  });

  it('Firehouse injoignable : les mods posés et les anciens mods restent ; rien à ajouter, et c’est dit', async () => {
    simu.proposes = null;
    await ouvrir();
    expect(screen.getByText('📴 Firehouse ne répond pas : tu peux retirer un mod, pas en ajouter.')).toBeTruthy();
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    await deplierPasse();
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A', 'Rangé B', 'Rangé C']);
  });

  it('revue TM1 : Vortex présent, boutique non acceptée — « 🧩 Installés · 🎯 Triches », le bloc du retrait visible ; les mods posés ne sont pas lus', async () => {
    simu.possibles = false;
    simu.vortex = vortex({ present: true, mods: [vm('Posé V')], fichiers: 3, octets: 10 });
    simu.tele.jeux = { 12: { titre: 'Un jeu', plateforme: 'Windows', installation: { dossier: 'X' } } };
    await ouvrir();
    const barre = screen.getByRole('tablist', { name: 'Triches et mods de ce jeu' });
    expect(within(barre).getAllByRole('tab').map((t) => t.textContent?.trim())).toEqual(['🧩 Installés', '🎯 Triches']);
    expect(within(barre).getByRole('tab', { name: '🧩 Installés' }).getAttribute('aria-selected')).toBe('true');
    expect(screen.getByRole('button', { name: /Mods : 1 mod posé par Vortex/ })).toBeTruthy();
    expect(screen.getByText('Frogtend ne sait pas encore poser de mods dans ce jeu (sa boutique, ou un jeu lancé par un émulateur).')).toBeTruthy();
    expect(f.modsInstalles).not.toHaveBeenCalled();
  });

  it('TM1 : une boutique pas encore acceptée et rien de Vortex — « 🎯 Triches » seul, sans barre ; rien n’est lu pour les mods', async () => {
    simu.possibles = false;
    simu.vortex = null;
    await ouvrir();
    expect(f.modsInstalles).not.toHaveBeenCalled();
    expect(screen.queryByRole('tablist', { name: 'Triches et mods de ce jeu' })).toBeNull();
    expect(screen.getByRole('region', { name: 'Triches factices' })).toBeTruthy();
    expect(lignes()).toHaveLength(0);
  });

  it('Vortex encore là : le bloc du retrait (lot M1) en tête, sans les listes en double ; « Tout remettre » n’est pas proposé ici', async () => {
    simu.vortex = vortex({ present: true, mods: [vm('Posé V')], fichiers: 3, octets: 10 });
    await ouvrir();
    expect(screen.getByRole('button', { name: /Mods : 1 mod posé par Vortex/ })).toBeTruthy();
    expect(screen.queryByRole('button', { name: /Tout remettre/ })).toBeNull();
  });

  it('Vortex encore là sans mod connu, ou un refus du cœur : le bloc du lot M1 est montré aussi', async () => {
    simu.vortex = vortex({ present: true });
    const { unmount } = render(PageTrichesEtMods);
    await attendre();
    expect(screen.getByRole('button', { name: /Mods : des mods posés par Vortex/ })).toBeTruthy();
    unmount();
    simu.vortex = vortex({ retires: [vm('Rangé B')], refus: 'Le jeu a changé de dossier : rien n’est retiré.' });
    render(PageTrichesEtMods);
    await attendre();
    expect(screen.getByText('Le jeu a changé de dossier : rien n’est retiré.')).toBeTruthy();
  });

  it('le bilan du retrait de Vortex : atteignable, replié d’office', async () => {
    simu.vortex = vortex({ retires: [vm('Rangé B')], retrait: { en_cours: false, faits: 3, total: 4, laisses: 1, laisses_rompus: 1, sauvegardes_vortex: 0 } });
    await ouvrir();
    // MS2 : dans la section repliée du passé.
    expect(screen.queryByRole('button', { name: /Ce que le retrait de Vortex a fait/ })).toBeNull();
    await deplierPasse();
    const b = screen.getByRole('button', { name: /Ce que le retrait de Vortex a fait/ });
    expect(b.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByText('✅ 1 mod retiré.')).toBeNull();
    await fireEvent.click(b);
    expect(b.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByText('✅ 1 mod retiré.')).toBeTruthy();
    expect(screen.getByText('1 fichier laissé tel quel : il ne menait plus nulle part.')).toBeTruthy();
  });

  it('un retrait interrompu : « Remettre » et « Ranger » grisés, et il est dit pourquoi', async () => {
    simu.vortex = vortex({ remis: [vm('Remis A')], retires: [vm('Rangé B')], retrait: { en_cours: true, faits: 1, total: 4, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } });
    await ouvrir();
    await deplierPasse();
    const b = within(ligneDe('Rangé B')).getByRole('button', { name: /^↩ Remettre/ }) as HTMLButtonElement;
    expect(b.disabled).toBe(true);
    expect(document.getElementById(b.getAttribute('aria-describedby')!)?.textContent).toMatch(/retrait des mods de Vortex a été interrompu/);
    // Le mod posé par Frogtend reste libre.
    expect((within(ligneDe('DXVK')).getByRole('button', { name: /^🗑 Retirer/ }) as HTMLButtonElement).disabled).toBe(false);
    expect(screen.getByRole('button', { name: /Reprendre le retrait/ })).toBeTruthy();
  });

  it('chaque aria-describedby vise un élément présent, même avec le bloc du lot M1 en tête', async () => {
    simu.vortex = vortex({ present: true, mods: [vm('Posé V')], remis: [vm('Remis A')], verrou: 'vortex' });
    await ouvrir();
    for (const e of document.querySelectorAll('[aria-describedby]'))
      for (const id of e.getAttribute('aria-describedby')!.split(' ')) expect(document.getElementById(id)).toBeTruthy();
    expect(within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }).getAttribute('aria-describedby')).toBe('mods-pc-motif');
  });

  it('« C’est fait, revérifier » du bloc du lot M1 relit aussi la page (Vortex fermé : les lignes se rallument)', async () => {
    simu.vortex = vortex({ present: true, mods: [vm('Posé V')], remis: [vm('Remis A')], verrou: 'vortex' });
    await ouvrir();
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(true);
    simu.vortex = vortex({ present: true, mods: [vm('Posé V')], remis: [vm('Remis A')] });
    const avant = f.modsInstalles.mock.calls.length;
    await fireEvent.click(screen.getByRole('button', { name: '🔁 C’est fait, revérifier' }));
    await attendre();
    expect(f.modsInstalles.mock.calls.length).toBeGreaterThan(avant);
    expect((within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }) as HTMLButtonElement).disabled).toBe(false);
  });

  it('le bouton de ligne dit le nom du mod (lecteur d’écran)', async () => {
    await ouvrir();
    expect(within(ligneDe('Remis A')).getByRole('button', { name: '🧹 Ranger : Remis A' })).toBeTruthy();
  });

  it('Firehouse injoignable et aucun mod : la liste vide le dit', async () => {
    simu.poses = [];
    simu.proposes = null;
    simu.vortex = null;
    await ouvrir();
    expect(screen.getByText(/Firehouse ne répond pas : tu peux retirer un mod, pas en ajouter \(aucun/)).toBeTruthy();
  });

  it('la liste des jeux du PC pas encore lue : rien n’est affirmé sur le jeu', async () => {
    simu.possibles = false;
    simu.tele.charge = false;
    await ouvrir();
    expect(screen.queryByText(/ne sait pas encore poser de mods/)).toBeNull();
  });

  it('une partie finie : tout est relu (pas pendant la partie)', async () => {
    await ouvrir();
    const avant = f.modsVortexEtat.mock.calls.length;
    partieSimulee.enCours = true;
    await attendre();
    expect(f.modsVortexEtat.mock.calls.length).toBe(avant);
    partieSimulee.enCours = false;
    await attendre();
    expect(f.modsVortexEtat.mock.calls.length).toBe(avant + 1);
    // « Installés » à l'ouverture puis après la partie ; CL-a : « Trouver des mods », ouvert en fond dès l'ouverture
    // (sans onglet imposé), relit aussi ses mods posés après la partie.
    expect(f.modsInstalles.mock.calls.length).toBe(3);
  });

  it('« Tout ranger de nouveau » : confirmation (danger), puis le cœur', async () => {
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🧹 Tout ranger de nouveau (1)' }));
    await attendre();
    expect(f.confirmer.mock.calls[0][0]).toBe('🧹 Ranger de nouveau le mod remis ?');
    expect(f.toutRanger).toHaveBeenCalledWith(12, 42);
  });

  it('« Tout remettre comme avant » : confirmation, puis le cœur', async () => {
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '↩ Tout remettre comme avant (2)' }));
    await attendre();
    expect(f.confirmer.mock.calls[0][0]).toBe('↩ Tout remettre comme avant ?');
    expect(f.toutRemettre).toHaveBeenCalledWith(12, 42);
  });

  it('la recherche porte sur le nom et ce que le mod fait ; Échap vide le champ, puis revient', async () => {
    await ouvrir();
    const champ = screen.getByRole('searchbox', { name: 'Chercher un mod' });
    await fireEvent.input(champ, { target: { value: 'remis' } });
    expect(nomsAffiches()).toEqual(['Remis A']);
    await fireEvent.keyDown(champ, { key: 'Escape' });
    expect(nomsAffiches()).toHaveLength(2);
    expect(retour).not.toHaveBeenCalled();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(retour).toHaveBeenCalledTimes(1);
  });

  it('le filtre « ⚠ À regarder » : une installation interrompue, dite sur sa ligne', async () => {
    simu.poses = [pose('DXVK'), pose('Ancien', { etat: 'en_cours' })];
    await ouvrir();
    await fireEvent.click(screen.getByRole('button', { name: '⚠ À regarder (1)' }));
    expect(nomsAffiches()).toEqual(['Ancien']);
    expect(within(ligneDe('Ancien')).getByRole('button', { name: /^↩ Remettre le jeu comme avant/ })).toBeTruthy();
  });

  it('par paquets de 50 au bureau', async () => {
    simu.vortex = vortex({ retires: Array.from({ length: 60 }, (_, i) => vm(`Mod ${String(i).padStart(2, '0')}`)) });
    await ouvrir();
    await deplierPasse();
    expect(lignes()).toHaveLength(50);
    expect(screen.getByRole('button', { name: 'Voir 11 de plus' })).toBeTruthy();
  });
});

describe('la page des mods d’un jeu PC, au canapé', () => {
  it('pas de recherche, la sélection sur le premier mod ; TM1 : LB / RB parcourent la barre du haut (en boucle), les sortes de mods à la croix + A', async () => {
    await ouvrir(true);
    expect(screen.queryByRole('searchbox')).toBeNull();
    expect(document.activeElement?.textContent?.trim()).toBe('DXVK');
    const haut = () => screen.getByRole('tablist', { name: 'Triches et mods de ce jeu' });
    const choisiHaut = () => within(haut()).getByRole('tab', { selected: true }).textContent?.trim();
    appliquer('precedent');
    await attendre();
    // En boucle : avant « Installés », « Triches » (monté à ce premier passage), la sélection sur l'onglet.
    expect(choisiHaut()).toBe('🎯 Triches');
    expect(document.activeElement).toBe(within(haut()).getByRole('tab', { name: '🎯 Triches' }));
    expect(screen.getByRole('region', { name: 'Triches factices' })).toBeTruthy();
    appliquer('suivant');
    await attendre();
    expect(choisiHaut()).toBe('🧩 Installés');
    // Les sortes de mods n'ont pas bougé ; elles se choisissent à la croix, puis A.
    expect(screen.getByRole('tab', { name: 'Tout (2)' }).getAttribute('aria-selected')).toBe('true');
    screen.getByRole('tab', { name: '🧩 Anciens mods remis (1)' }).focus();
    appliquer('valider');
    await attendre();
    expect(nomsAffiches()).toEqual(['Remis A']);
  });

  it('un retrait interrompu : « ▶ Reprendre le retrait » prend la sélection (pas la première ligne)', async () => {
    simu.vortex = vortex({ retires: [vm('Rangé B')], retrait: { en_cours: true, faits: 1, total: 4, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } });
    await ouvrir(true);
    await attendre();
    expect(document.activeElement?.textContent?.trim()).toBe('▶ Reprendre le retrait');
  });

  it('A sur le nom déplie la fiche ; B la replie, puis B revient', async () => {
    await ouvrir(true);
    const nom = ligneDe('DXVK').querySelector<HTMLElement>('[data-sorte="nom"]')!;
    nom.focus();
    appliquer('valider');
    await attendre();
    expect(nom.getAttribute('aria-expanded')).toBe('true');
    expect(document.getElementById(nom.getAttribute('aria-controls')!)?.textContent).toContain('Frogtend a gardé de côté les fichiers du jeu qu’il remplace');
    appliquer('retour');
    await attendre();
    expect(nom.getAttribute('aria-expanded')).toBe('false');
    expect(retour).not.toHaveBeenCalled();
    appliquer('retour');
    expect(retour).toHaveBeenCalledTimes(1);
  });

  it('A sur une commande agit (ici : ranger un mod remis)', async () => {
    await ouvrir(true);
    within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ }).focus();
    appliquer('valider');
    await attendre();
    expect(f.retirerMod).toHaveBeenCalledWith(12, 'Remis A-1-1', 42);
  });
});

// 🔎 M2b (03/12) : les anciennes archives de mods (laissées par Vortex), reconnues sur Nexus par le relais de Firehouse
// (contrat 1.54). Exemples tirés des relevés réels du contrat (Cyber Engine Tweaks 107, v1.38.1, fichier 168615,
// 34 868 963 octets) et d'un autre jeu (XCOM 2, exemple inventé) : rien n'est propre à un jeu.
const archive = (nom: string, x: Partial<ArchiveAncienne> = {}): ArchiveAncienne => ({
  nom: `${nom}.zip`,
  // Comme le cœur (`nom_lisible`) : sans le numéro Nexus ni ce qui suit.
  nom_lisible: nom.replace(/-\d.*$/, ''),
  taille: 1000,
  modifie: 1,
  md5: null,
  etat: 'non_reconnu',
  mod_id: null,
  file_id: null,
  nom_mod: null,
  version: null,
  version_mod: null,
  categorie: null,
  adulte: false,
  candidats: 0,
  ...x,
});
const reconnaissance = (archives: ArchiveAncienne[], incomplet: string | null = null): ReconnaissanceAnciens => ({ domaine: 'cyberpunk2077', nom_jeu: 'Cyberpunk 2077', lu_le: '1', archives, incomplet });
const prevision = (x: Partial<PrevisionAnciens> = {}): PrevisionAnciens => ({
  etat: 'pret',
  domaine: 'cyberpunk2077',
  nom_jeu: 'Cyberpunk 2077',
  sous_dossier: null,
  candidats: [],
  sous_dossiers: [],
  en_ligne: 0,
  questions_max: 288,
  quota_restant: 1990,
  reprise: 'vers 17:00',
  archives: 287,
  octets: 6_080_000_000,
  octets_a_lire: 6_080_000_000,
  rar_7z: 42,
  ...x,
});
const CET = archive('Cyber Engine Tweaks-107-1-38-1-1761213600', { taille: 34_868_963, etat: 'reconnu', mod_id: 107, file_id: 168615, nom_mod: 'Cyber Engine Tweaks', version_mod: '1.38.1' });

describe('les anciens téléchargements de mods (M2b)', () => {
  it('la reconnaissance gardée se montre, hors ligne aussi : reconnu (nom, version), non reconnu, lien avec le mod rangé', async () => {
    simu.proposes = null;
    simu.vortex = vortex({ retires: [{ source: 'Cyber Engine Tweaks-107-1-38-1-1761213600', nom: 'Cyber Engine Tweaks', fichiers: 30 }] });
    simu.anciens = reconnaissance([CET, archive('Vieux mod-999-1')]);
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    await ouvrir();
    await deplierPasse();
    expect(f.anciensLire).toHaveBeenCalledWith(12);
    await fireEvent.click(screen.getByRole('tab', { name: '🗂 Anciens téléchargements (2)' }));
    expect(nomsAffiches()).toEqual(['Cyber Engine Tweaks', 'Vieux mod']);
    expect(within(ligneDe('Cyber Engine Tweaks')).getByText('🔎 Reconnu sur Nexus : Cyber Engine Tweaks (dernière version sur Nexus : 1.38.1) · c’est l’ancien mod « Cyber Engine Tweaks » du jeu')).toBeTruthy();
    expect(within(ligneDe('Vieux mod')).getByText('❔ Non reconnu sur Nexus Mods')).toBeTruthy();
    // Aucune commande sur une archive (lecture seule), et la ligne n'est pas éteinte.
    expect(ligneDe('Vieux mod').querySelector('[data-commande]')).toBeNull();
    expect(ligneDe('Vieux mod').classList.contains('grise')).toBe(false);
    expect(screen.getByText('🗂 2 anciennes archives : 1 reconnue sur Nexus, 1 non reconnue.')).toBeTruthy();
    // Jamais un nom de fichier ni un md5 à l'écran.
    expect(document.body.textContent).not.toContain('.zip');
    // Le filtre des non reconnus.
    await fireEvent.click(screen.getByRole('button', { name: '❔ Non reconnus sur Nexus (1)' }));
    expect(nomsAffiches()).toEqual(['Vieux mod']);
  });

  it('dossier pas choisi : « Reconnaître » le demande d’abord (au bureau, le sélecteur maison) ; annulé, rien ne se fait', async () => {
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.choisirDossier).toHaveBeenCalledTimes(1);
    expect(f.anciensPrevoir).not.toHaveBeenCalled();
    // Le focus revient au bouton.
    expect(document.activeElement?.getAttribute('data-cle')).toBe('reconnaitre');
  });

  it('« Reconnaître » : accord chiffré (archives, Go, rien de téléchargé), progression, puis la liste et le bilan', async () => {
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async () => prevision());
    f.anciensReconnaitre.mockImplementation(async () => {
      simu.anciens = reconnaissance([CET, archive('Vieux mod-999-1')]);
      return structuredClone(simu.anciens);
    });
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.anciensPrevoir).toHaveBeenCalledWith(12, null, null, false);
    const [titre, o] = f.confirmer.mock.calls[0] as [string, { message: string }];
    expect(titre).toBe('🔎 Reconnaître tes anciens mods ?');
    expect(o.message).toContain('287 archives (6080000000 o)');
    expect(o.message).toContain('42 sont des .rar ou des .7z');
    expect(o.message).toContain('Rien n’est téléchargé');
    expect(o.message).toContain('aucun nom de fichier, aucun chemin');
    expect(o.message).toContain('Au plus 288 questions');
    expect(f.anciensReconnaitre).toHaveBeenCalledWith(12, 'cyberpunk2077', null, 'Cyberpunk 2077', 42);
    expect(f.toast).toHaveBeenCalledWith('🔎 2 anciennes archives : 1 reconnue sur Nexus, 1 non reconnue.', undefined, {});
    expect(nomsAffiches()).toContain('Cyber Engine Tweaks');
    expect(document.activeElement?.getAttribute('data-cle')).toBe('reconnaitre');
    // Une reconnaissance faite : « Changer de jeu Nexus » redemande le jeu (le cache n'est pas relu pour lui).
    f.confirmer.mockImplementation(async () => false);
    await fireEvent.click(screen.getByRole('button', { name: '🔁 Changer de jeu Nexus' }));
    await attendre();
    expect(f.anciensPrevoir).toHaveBeenLastCalledWith(12, null, null, true);
  });

  it('« Annuler » l’accord : rien n’est lu ni envoyé', async () => {
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async () => prevision());
    f.confirmer.mockImplementation(async () => false);
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.anciensReconnaitre).not.toHaveBeenCalled();
  });

  it('Firehouse pas sûr du jeu : la personne choisit (jamais Frogtend) ; un autre jeu (XCOM 2)', async () => {
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async (_id: unknown, d: unknown) =>
      d === null
        ? prevision({ etat: 'a_choisir', domaine: null, nom_jeu: null, candidats: [{ domaine: 'xcom2', nom: 'XCOM 2', certitude: 'moyenne', archives: 3 }] })
        : prevision({ domaine: 'xcom2', nom_jeu: null, archives: 3, octets: 3000, octets_a_lire: 0, rar_7z: 0 }),
    );
    f.choisir.mockImplementation(async (...a: unknown[]) => (a[1] as { valeur: unknown }[])[0].valeur);
    f.anciensReconnaitre.mockImplementation(async () => reconnaissance([]));
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.anciensPrevoir).toHaveBeenLastCalledWith(12, 'xcom2');
    // Le nom du jeu en tête, jamais le nom technique.
    expect((f.choisir.mock.calls[0][1] as { libelle: string }[])[0].libelle).toBe('XCOM 2');
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('les empreintes sont déjà connues');
    expect(f.anciensReconnaitre).toHaveBeenCalledWith(12, 'xcom2', null, 'XCOM 2', 42);
  });

  it('aucun dossier au nom du jeu : la personne choisit parmi ceux présents (cas réel « xcom2-wotc ») ; aucun : dit, rien n’est lu', async () => {
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async (_id: unknown, _d: unknown, s: unknown) =>
      s ? prevision({ domaine: 'xcom2', sous_dossier: 'xcom2-wotc', archives: 40 }) : prevision({ etat: 'sans_dossier', domaine: 'xcom2', archives: 0, sous_dossiers: [{ nom: 'xcom2-wotc', archives: 40 }] }),
    );
    f.choisir.mockImplementation(async () => 'xcom2-wotc');
    f.anciensReconnaitre.mockImplementation(async () => reconnaissance([]));
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.anciensPrevoir).toHaveBeenLastCalledWith(12, 'xcom2', 'xcom2-wotc');
    expect(f.anciensReconnaitre).toHaveBeenCalledWith(12, 'xcom2', 'xcom2-wotc', 'Cyberpunk 2077', 42);
    cleanup();
    f.anciensReconnaitre.mockClear();
    f.confirmer.mockClear();
    f.anciensPrevoir.mockImplementation(async () => prevision({ etat: 'sans_dossier', archives: 0 }));
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.informer).toHaveBeenCalledWith('📁 Aucun ancien téléchargement pour ce jeu', expect.any(String));
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(f.anciensReconnaitre).not.toHaveBeenCalled();
  });

  it('« ⏹ Arrêter » pendant la lecture : il prend la sélection, et demande l’arrêt au cœur', async () => {
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async () => prevision());
    let finir: (r: ReconnaissanceAnciens) => void = () => {};
    f.anciensReconnaitre.mockImplementation(() => new Promise((ok) => (finir = ok)));
    await ouvrir(true);
    await deplierPasse();
    screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }).focus();
    appliquer('valider');
    await attendre();
    const arreter = screen.getByRole('button', { name: '⏹ Arrêter la lecture' });
    expect(document.activeElement).toBe(arreter);
    appliquer('valider');
    await attendre();
    expect(f.arreter).toHaveBeenCalledWith(12);
    // Le cœur garde la reconnaissance (relue après l'action) et la rend.
    simu.anciens = reconnaissance([CET], 'Lecture arrêtée par toi : les empreintes déjà calculées sont gardées, rien n’a été demandé à Nexus.');
    finir(structuredClone(simu.anciens));
    await attendre();
    expect(screen.queryByRole('button', { name: '⏹ Arrêter la lecture' })).toBeNull();
    expect(screen.getByText(/pas allée au bout, le \d\d\/\d\d : Lecture arrêtée par toi/)).toBeTruthy();
  });

  it('le quota de Nexus atteint : dit en clair avec l’heure de reprise (erreur du cœur), et une reconnaissance pas finie le reste à l’écran', async () => {
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async () => prevision());
    f.anciensReconnaitre.mockImplementation(async () => Promise.reject({ sorte: 'refus', motif: 'Nexus Mods a atteint sa limite de questions : réessaie vers 17:00. Frogtend ne redemande rien avant.' }));
    await ouvrir();
    await deplierPasse();
    await fireEvent.click(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }));
    await attendre();
    expect(f.toast).toHaveBeenCalledWith(expect.stringContaining('réessaie vers 17:00'), 'erreur');
    cleanup();
    simu.anciens = reconnaissance([CET], 'Nexus Mods est coupé dans Firehouse pour l’instant (choix d’un admin). Frogtend ne réessaie pas seul.');
    await ouvrir();
    await deplierPasse();
    expect(screen.getByText(/La dernière reconnaissance n’est pas allée au bout, le \d\d\/\d\d : Nexus Mods est coupé/)).toBeTruthy();
  });

  it('au canapé : le dossier se choisit dans une liste à la manette, puis « Reconnaître » à la manette', async () => {
    f.dossiersProposes.mockImplementation(async () => ['C:/Users/x/AppData/Roaming/Vortex/downloads']);
    f.choisir.mockImplementation(async (...a: unknown[]) => {
      const l = a[1] as { valeur: string; libelle: string }[];
      expect(l.map((x) => x.libelle)).toEqual(['📁 C:/Users/x/AppData/Roaming/Vortex/downloads', '⏭ Plus tard, au bureau']);
      return '';
    });
    await ouvrir(true);
    await deplierPasse();
    screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }).focus();
    appliquer('valider');
    await attendre();
    expect(f.choisirDossier).not.toHaveBeenCalled();
    expect(f.reglerPc).not.toHaveBeenCalled();
    expect(f.anciensPrevoir).not.toHaveBeenCalled();
    cleanup();
    simu.pc.dossierAnciensMods = 'Z:/Anciens';
    f.anciensPrevoir.mockImplementation(async () => prevision());
    f.anciensReconnaitre.mockImplementation(async () => reconnaissance([CET]));
    await ouvrir(true);
    await deplierPasse();
    screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' }).focus();
    appliquer('valider');
    await attendre();
    expect(f.anciensReconnaitre).toHaveBeenCalledWith(12, 'cyberpunk2077', null, 'Cyberpunk 2077', 42);
  });
});

describe('la fiche française d’un mod posé (06/12, Seb : « la description du mod manque »)', () => {
  // La fiche RÉELLE servie par Firehouse (fixtures/nexus162/fiche-cyberpunk-4198-pret.json), réduite à ses textes.
  const ficheReelle = {
    etat: 'pret',
    description: 'C’est un outil technique qui sert de « brique de base » à beaucoup d’autres mods.',
    ce_que_ca_change: 'Rien de visible directement en jouant.',
    relecture: 'a_confirmer',
  };
  // Cyber Engine Tweaks chez Seb : posé avant que la fiche soit notée au manifeste.
  const cet = () => pose('Cyber Engine Tweaks', { domaine: 'cyberpunk2077', mod_id: 107, file_id: 168615 });
  const panneau = () => screen.getByRole('complementary', { name: 'Fiche du mod' });

  it('posé sans fiche notée : la liste d’abord, puis la fiche lue chez Firehouse sur la ligne et dans le panneau', async () => {
    simu.poses = [cet()];
    let rendre: (x: unknown) => void = () => {};
    f.modsPcFiche.mockImplementation(() => new Promise((r) => (rendre = r)));
    await ouvrir();
    // La liste est là sans attendre la fiche.
    expect(nomsAffiches()).toContain('Cyber Engine Tweaks');
    expect(within(ligneDe('Cyber Engine Tweaks')).getByText('✅ Posé par Frogtend')).toBeTruthy();
    // Demandée pour le profil ouvert (le cœur la refuse s'il a changé).
    expect(f.modsPcFiche).toHaveBeenCalledWith(12, 'cyberpunk2077', 107, 'seb');
    rendre(structuredClone(ficheReelle));
    await attendre();
    expect(within(ligneDe('Cyber Engine Tweaks')).getByText(ficheReelle.description)).toBeTruthy();
    const p = panneau();
    expect(p.textContent).toContain(`Ce qu’il fait : ${ficheReelle.description}`);
    expect(p.textContent).toContain(`Ce que ça change en jouant : ${ficheReelle.ce_que_ca_change}`);
    expect(p.textContent).toContain('✅ Posé par Frogtend');
    expect(p.textContent).toContain('Frogtend a gardé de côté les fichiers du jeu qu’il remplace');
    expect(p.textContent).not.toContain('en anglais');
  });

  it('une seule demande pour deux relectures (après une action, puis en revenant sur la page)', async () => {
    simu.poses = [cet()];
    f.modsPcFiche.mockImplementation(async () => structuredClone(ficheReelle));
    await ouvrir();
    await fireEvent.click(within(ligneDe('Cyber Engine Tweaks')).getByRole('button', { name: /^🗑 Retirer/ }));
    await attendre();
    expect(f.modsInstalles).toHaveBeenCalledTimes(2);
    cleanup();
    await ouvrir();
    expect(f.modsInstalles).toHaveBeenCalledTimes(3);
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
    expect(panneau().textContent).toContain(`Ce qu’il fait : ${ficheReelle.description}`);
  });

  it('la fiche notée à la pose : montrée sans rien demander à Firehouse (hors ligne aussi)', async () => {
    simu.poses = [pose('Cyber Engine Tweaks', { domaine: 'cyberpunk2077', mod_id: 107, fiche_fr: { description: 'Noté à la pose.', ce_que_ca_change: null, public: 'tous' } })];
    simu.proposes = null;
    await ouvrir();
    expect(f.modsPcFiche).not.toHaveBeenCalled();
    expect(panneau().textContent).toContain('Ce qu’il fait : Noté à la pose.');
    expect(panneau().textContent).not.toContain('Ce que ça change');
  });

  it('hors ligne : rien de plus, sans erreur visible ; la ligne et le panneau restent', async () => {
    simu.poses = [cet()];
    simu.proposes = null;
    f.modsPcFiche.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' }));
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
    expect(document.body.textContent).not.toContain('Firehouse ne répond pas.');
    expect(f.toast).not.toHaveBeenCalled();
    expect(panneau().textContent).toContain('✅ Posé par Frogtend');
    expect(panneau().textContent).not.toContain('Ce qu’il fait');
    // Une relecture tout de suite ne la redemande pas (retentée plus tard seulement).
    cleanup();
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
  });

  it('une fiche notée qui n’est pas pour tous : jamais montrée d’office, relue pour ce profil (inconnue : rien)', async () => {
    simu.poses = [pose('Mod réservé', { domaine: 'cyberpunk2077', mod_id: 999, fiche_fr: { description: 'Texte réservé.', ce_que_ca_change: null, public: 'adulte' } })];
    f.modsPcFiche.mockImplementation(async () => null);
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledWith(12, 'cyberpunk2077', 999, 'seb');
    expect(document.body.textContent).not.toContain('Texte réservé.');
  });

  it('les fiches arrivent toutes ensemble : la liste ne bouge pas à chaque fiche reçue', async () => {
    simu.poses = [cet(), pose('Autre', { domaine: 'cyberpunk2077', mod_id: 4198 })];
    const attentes: ((x: unknown) => void)[] = [];
    f.modsPcFiche.mockImplementation(() => new Promise((r) => attentes.push(r)));
    await ouvrir();
    attentes[0](structuredClone(ficheReelle));
    await attendre();
    expect(within(ligneDe('Cyber Engine Tweaks')).queryByText(ficheReelle.description)).toBeNull();
    attentes[1]({ ...structuredClone(ficheReelle), description: 'Le second.' });
    await attendre();
    expect(within(ligneDe('Cyber Engine Tweaks')).getByText(ficheReelle.description)).toBeTruthy();
    expect(within(ligneDe('Autre')).getByText('Le second.')).toBeTruthy();
  });

  it('la première erreur réseau arrête les lectures (les autres : plus tard)', async () => {
    simu.poses = [cet(), pose('Autre', { domaine: 'cyberpunk2077', mod_id: 4198 })];
    f.modsPcFiche.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' }));
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
    cleanup();
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
  });

  it('la page quittée pendant les lectures : la boucle s’arrête, rien de plus n’est demandé', async () => {
    simu.poses = [cet(), pose('Autre', { domaine: 'cyberpunk2077', mod_id: 4198 })];
    let rendre: (x: unknown) => void = () => {};
    f.modsPcFiche.mockImplementation(() => new Promise((r) => (rendre = r)));
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
    cleanup();
    rendre(structuredClone(ficheReelle));
    await attendre();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(1);
  });

  it('le profil change pendant une lecture : la fiche reçue n’est rangée pour personne', async () => {
    simu.poses = [cet()];
    let rendre: (x: unknown) => void = () => {};
    f.modsPcFiche.mockImplementation(() => new Promise((r) => (rendre = r)));
    await ouvrir();
    (etat.profilOuvert as { id: string }).id = 'lea';
    rendre(structuredClone(ficheReelle));
    await attendre();
    expect(panneau().textContent).not.toContain('Ce qu’il fait');
    cleanup();
    // De retour sous Seb (plus tard) : elle n'a pas été gardée, elle est redemandée pour lui.
    // (la marque « en route » n'est retentée qu'après le délai : le temps passe)
    const plusTard = Date.now() + REESSAI_FICHE_MS + 1;
    const horloge = vi.spyOn(Date, 'now').mockReturnValue(plusTard);
    (etat.profilOuvert as { id: string }).id = 'seb';
    f.modsPcFiche.mockImplementation(async () => structuredClone(ficheReelle));
    await ouvrir();
    expect(f.modsPcFiche).toHaveBeenCalledTimes(2);
    expect(f.modsPcFiche).toHaveBeenLastCalledWith(12, 'cyberpunk2077', 107, 'seb');
    expect(panneau().textContent).toContain(`Ce qu’il fait : ${ficheReelle.description}`);
    horloge.mockRestore();
  });

  it('au canapé : la ligne dépliée montre la même fiche', async () => {
    simu.poses = [cet()];
    f.modsPcFiche.mockImplementation(async () => structuredClone(ficheReelle));
    await ouvrir(true);
    const nom = ligneDe('Cyber Engine Tweaks').querySelector<HTMLElement>('[data-sorte="nom"]')!;
    nom.focus();
    appliquer('valider');
    await attendre();
    const t = document.getElementById(nom.getAttribute('aria-controls')!)?.textContent ?? '';
    expect(t).toContain(`Ce qu’il fait : ${ficheReelle.description}`);
    expect(t).toContain(`Ce que ça change en jouant : ${ficheReelle.ce_que_ca_change}`);
  });
});

// 🧩 MS2 « L'écran d'arrivée » (décision de Seb, 13/12) : la barre d'onglets du haut, l'onglet d'ouverture, « Installés »
// = ce qui est dans le jeu, les mods proposés par Firehouse dans « Trouver des mods », le passé de Vortex replié en bas,
// l'urgence en tête.
describe('MS2 : l’écran d’arrivée', () => {
  const barre = () => screen.queryByRole('tablist', { name: 'Triches et mods de ce jeu' });
  const choisi = () => barre()?.querySelector('[role="tab"][aria-selected="true"]')?.textContent?.trim();
  /** Les mods proposés par Firehouse, montrés dans « Trouver des mods ». */
  const proposes = () => screen.queryByRole('region', { name: /^⬇ Proposés par Firehouse/ });

  it('rien dans le jeu : ouverture sur « 📚 Trouver des mods ▸ ⭐ Recommandés », les proposés d’un clic en tête ; « Chargement… » avant', async () => {
    simu.poses = [];
    simu.vortex = null;
    let rendre: (x: unknown) => void = () => {};
    f.modsInstalles.mockImplementation(() => new Promise((r) => (rendre = r)));
    render(PageTrichesEtMods);
    await attendre();
    // Avant la décision : la barre (Triches s'atteint déjà ; « Installés » porte la sélection d'office, pour Tab — revue
    // TM1), ni liste ; « Chargement… ».
    expect(barre()).toBeTruthy();
    expect(choisi()).toBe('🧩 Installés');
    expect(screen.getByText('Chargement…')).toBeTruthy();
    rendre([]);
    await attendre();
    expect(choisi()).toBe('📚 Trouver des mods');
    expect(screen.getByRole('tab', { name: /Recommandés/ }).getAttribute('aria-selected')).toBe('true');
    expect(within(proposes()!).getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' })).toBeTruthy();
    expect(within(proposes()!).getByText('S’installe d’un clic (2048 o)')).toBeTruthy();
  });

  it('l’ouverture sur « 🧩 Installés » : un mod posé, un ancien mod remis, Firehouse injoignable, mods posés illisibles, urgence de Vortex', async () => {
    const cas: [string, () => void][] = [
      ['un mod posé', () => {}],
      ['un ancien mod remis', () => (simu.poses = [])],
      ['Firehouse injoignable', () => ((simu.poses = []), (simu.vortex = null), (simu.proposes = null))],
      ['mods posés illisibles', () => ((simu.poses = []), (simu.vortex = null), f.modsInstalles.mockImplementation(async () => Promise.reject({ sorte: 'refus', motif: 'Le disque ne répond pas.' })))],
      ['Vortex encore là', () => ((simu.poses = []), (simu.vortex = vortex({ present: true, mods: [vm('Posé V')] })))],
    ];
    for (const [nom, preparer] of cas) {
      preparer();
      await ouvrir();
      expect(choisi(), nom).toBe('🧩 Installés');
      expect(screen.getByRole('region', { name: 'Où en sont les mods' }), nom).toBeTruthy();
      cleanup();
      simu.poses = [pose('DXVK')];
      simu.proposes = [propose('Widescreen Fix')];
      simu.vortex = vortex({ remis: [vm('Remis A')], retires: [vm('Rangé B'), vm('Rangé C', 12)] });
      f.modsInstalles.mockImplementation(async () => structuredClone(simu.poses));
    }
  });

  it('TM1 : un jeu où Frogtend ne pose pas de mods — pas de barre, « 🎯 Triches » seul (aucun panneau d’onglet)', async () => {
    simu.possibles = false;
    await ouvrir();
    expect(barre()).toBeNull();
    expect(screen.queryByRole('tabpanel')).toBeNull();
    expect(screen.queryByRole('region', { name: 'Où en sont les mods' })).toBeNull();
    expect(screen.getByRole('region', { name: 'Triches factices' })).toBeTruthy();
  });

  it('la barre du haut : de vrais onglets, le panneau de l’onglet choisi, flèches au bureau ; jamais rien sur le focus seul', async () => {
    await ouvrir();
    const onglets = within(barre()!).getAllByRole('tab');
    expect(onglets.map((t) => t.textContent?.trim())).toEqual(['🧩 Installés', '📚 Trouver des mods', '📦 Packs', '🎯 Triches']);
    expect(onglets.map((t) => t.getAttribute('data-tm'))).toEqual(['installes', 'trouver', 'packs', 'triches']);
    // Seul l'onglet choisi reçoit Tab ; il commande le panneau.
    expect(onglets.map((t) => t.tabIndex)).toEqual([0, -1, -1, -1]);
    const panneau = screen.getByRole('tabpanel');
    expect(onglets[0].getAttribute('aria-controls')).toBe(panneau.id);
    expect(panneau.getAttribute('aria-labelledby')).toBe(onglets[0].id);
    // Le focus seul ne change rien (leçon 13/12).
    onglets[1].focus();
    await attendre();
    expect(choisi()).toBe('🧩 Installés');
    // Flèche droite : l'onglet suivant est choisi et garde le focus.
    onglets[0].focus();
    await fireEvent.keyDown(onglets[0], { key: 'ArrowRight' });
    await attendre();
    expect(choisi()).toBe('📚 Trouver des mods');
    expect(document.activeElement?.textContent?.trim()).toBe('📚 Trouver des mods');
  });

  it('un choix de la personne n’est jamais défait : une relecture (fin de partie) garde l’onglet choisi', async () => {
    simu.poses = [];
    simu.vortex = null;
    await ouvrir();
    expect(choisi()).toBe('📚 Trouver des mods');
    await fireEvent.click(screen.getByRole('tab', { name: '🧩 Installés' }));
    await attendre();
    expect(choisi()).toBe('🧩 Installés');
    partieSimulee.enCours = true;
    await attendre();
    partieSimulee.enCours = false;
    await attendre();
    expect(choisi()).toBe('🧩 Installés');
  });

  it('« Installés » ne montre que ce qui est dans le jeu ; les proposés (d’un clic, refusés) sont dans « Trouver des mods », jamais une simple page (ZR1-c) ni les liens « Sur Nexus Mods »', async () => {
    simu.proposes = [
      propose('Widescreen Fix'),
      propose('Page du mod', { fichiers: [], page: 'https://example.org/mod' }),
      propose('Refusé', { fichiers: [], refus: 'anti_triche', page: 'https://example.org' }),
      propose('Sur Nexus', { fichiers: [], url: 'https://www.nexusmods.com/witcher3/mods/1021' }),
    ];
    await ouvrir();
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    expect(document.body.textContent).not.toContain('Widescreen Fix');
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    const r = proposes()!;
    expect(within(r).getByRole('heading').textContent).toBe('⬇ Proposés par Firehouse (2)');
    expect([...r.querySelectorAll('li strong')].map((x) => x.textContent)).toEqual(['Widescreen Fix', 'Refusé']);
    expect(within(r).getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' })).toBeTruthy();
    // ZR1-c : plus de « réglage à faire » en anglais avec « 🔗 Voir la page ».
    expect(within(r).queryByRole('button', { name: /Voir la page/ })).toBeNull();
    expect(document.body.textContent).not.toContain('Page du mod');
    // Un refus : son motif, aucun bouton.
    const refuse = [...r.querySelectorAll('li')].find((l) => l.textContent?.includes('Refusé'))!;
    expect(refuse.querySelector('button')).toBeNull();
    expect(refuse.textContent).toMatch(/protégé contre la triche/);
    // Jamais « Sur Nexus Mods : s'installe après Mod Manager Download » (ni ici ni ailleurs).
    expect(document.body.textContent).not.toMatch(/Sur Nexus Mods|Mod Manager Download|Sur Nexus/);
    // Posé d'un clic : il quitte « Trouver des mods », et la sélection n'est jamais perdue.
    const b = within(r).getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' });
    b.focus();
    f.installerModPropose.mockImplementation(async () => {
      simu.poses = [pose('DXVK'), pose('Widescreen Fix')];
      return true;
    });
    await fireEvent.click(b);
    await attendre();
    expect([...proposes()!.querySelectorAll('li strong')].map((x) => x.textContent)).toEqual(['Refusé']);
    // Plus aucun bouton dans la liste (le refus n'en a pas) : la sélection revient sur l'onglet, jamais perdue.
    expect(document.activeElement?.getAttribute('data-tm')).toBe('trouver');
    f.installerModPropose.mockImplementation(async () => true);
  });

  it('le passé de Vortex : replié en bas (aria-expanded, contenu caché), déplié au clic (la sélection sur la première ancienne ligne), rien n’est effacé', async () => {
    simu.anciens = reconnaissance([CET]);
    await ouvrir();
    const b = boutonPasse();
    expect(b.tagName).toBe('BUTTON');
    expect(b.getAttribute('aria-expanded')).toBe('false');
    // Revue interface : il commande la zone des anciens réglages ET la liste (où les lignes du passé s'ajoutent).
    const [idZone, idListe] = b.getAttribute('aria-controls')!.split(' ');
    const zone = document.getElementById(idZone)!;
    expect(zone.hidden).toBe(true);
    expect(document.getElementById(idListe)).toBe(document.querySelector('ul[aria-label="Mods"]'));
    expect(b.textContent?.trim()).toBe('🕰 Anciens mods (Vortex, anciens téléchargements) : 2 rangés · 1 ancien téléchargement ▾');
    // Replié : ni les lignes rangées, ni les archives, ni « Reconnaître », ni « Tout ranger ».
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    expect(screen.queryByRole('button', { name: '🔎 Reconnaître mes anciens mods' })).toBeNull();
    expect(screen.queryByRole('button', { name: /Tout remettre/ })).toBeNull();
    // Il vient après la liste (en bas).
    expect(document.querySelector('ul[aria-label="Mods"]')!.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    b.focus();
    await fireEvent.click(b);
    await attendre();
    expect(b.getAttribute('aria-expanded')).toBe('true');
    expect(zone.hidden).toBe(false);
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A', 'Rangé B', 'Rangé C', 'Cyber Engine Tweaks']);
    expect(screen.getByRole('button', { name: '🔎 Reconnaître mes anciens mods' })).toBeTruthy();
    expect(document.activeElement?.textContent?.trim()).toBe('Rangé B');
    // Replié de nouveau : les lignes partent de l'écran, rien n'est demandé au cœur (rien n'est effacé).
    await fireEvent.click(b);
    await attendre();
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    expect(f.retirerMod).not.toHaveBeenCalled();
    expect(f.toutRanger).not.toHaveBeenCalled();
    expect(f.remettre).not.toHaveBeenCalled();
  });

  it('essai de Seb (14/12) : l’onglet « Anciens mods rangés » choisi puis le passé replié : retour sur « Tout », jamais un onglet vide laissé choisi', async () => {
    simu.anciens = reconnaissance([CET]);
    await ouvrir();
    const b = boutonPasse();
    await fireEvent.click(b);
    await attendre();
    const sortes = within(screen.getByRole('tablist', { name: 'Sortes de mods' }));
    await fireEvent.click(sortes.getByRole('tab', { name: /Anciens mods rangés/ }));
    await attendre();
    expect(nomsAffiches()).toEqual(['Rangé B', 'Rangé C']);
    await fireEvent.click(b);
    await attendre();
    expect(sortes.queryByRole('tab', { name: /Anciens mods rangés/ })).toBeNull();
    expect(sortes.getByRole('tab', { selected: true }).textContent).toMatch(/^Tout/);
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    expect(screen.queryByText(/Aucun mod dans/)).toBeNull();
  });

  it('l’urgence reste EN TÊTE, au-dessus de la liste, le passé replié : Vortex encore là, un retrait interrompu', async () => {
    simu.vortex = vortex({ present: true, mods: [vm('Posé V')], retires: [vm('Rangé B')] });
    await ouvrir();
    const bloc = screen.getByRole('button', { name: /Mods : 1 mod posé par Vortex/ });
    expect(bloc.compareDocumentPosition(document.querySelector('ul[aria-label="Mods"]')!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(boutonPasse().getAttribute('aria-expanded')).toBe('false');
    cleanup();
    simu.poses = [];
    simu.vortex = vortex({ retires: [vm('Rangé B')], retrait: { en_cours: true, faits: 1, total: 4, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } });
    await ouvrir();
    expect(choisi()).toBe('🧩 Installés');
    expect(screen.getByRole('button', { name: /Reprendre le retrait/ })).toBeTruthy();
    expect(boutonPasse().getAttribute('aria-expanded')).toBe('false');
  });

  it('au canapé : la barre du haut s’atteint (aucun onglet retiré de la croix) et A choisit l’onglet ; les lignes d’aide le disent', async () => {
    await ouvrir(true);
    const onglets = within(barre()!).getAllByRole('tab');
    for (const t of onglets) expect(t.hasAttribute('tabindex')).toBe(false);
    expect(screen.getByRole('contentinfo').textContent).toMatch(/la barre du haut/);
    onglets[1].focus();
    appliquer('valider');
    await attendre();
    expect(choisi()).toBe('📚 Trouver des mods');
    expect(screen.getByRole('contentinfo').textContent).toMatch(/les sortes de mods et le tri/);
    // La section repliée se déplie aussi à la manette (A).
    within(barre()!).getByRole('tab', { name: '🧩 Installés' }).focus();
    appliquer('valider');
    await attendre();
    boutonPasse().focus();
    appliquer('valider');
    await attendre();
    expect(boutonPasse().getAttribute('aria-expanded')).toBe('true');
    expect(document.activeElement?.textContent?.trim()).toBe('Rangé B');
  });
});

// 🧩 Revue de l'expert interface (MS2, 13/12) : chaque correction a son test.
describe('MS2 : les corrections de la revue interface', () => {
  const proposes = () => screen.queryByRole('region', { name: /^⬇ Proposés par Firehouse/ });

  it('les proposés de Firehouse restent visibles quand Nexus charge, puis quand son savoir ne peut pas être lu (motif dessous)', async () => {
    simu.poses = [];
    simu.vortex = null;
    let rendre: (x: unknown) => void = () => {};
    f.jeuNexus.mockImplementation(() => new Promise((r) => (rendre = r)));
    await ouvrir();
    expect(screen.getByText('Chargement…')).toBeTruthy();
    expect(within(proposes()!).getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' })).toBeTruthy();
    rendre({ etat: 'pret', domaine: 'cyberpunk2077', nom: 'Cyberpunk 2077', candidats: [] });
    await attendre();
    // Le savoir n'a pas pu être lu : le motif à la place de la liste de Nexus, les proposés toujours là, au-dessus.
    const motif = screen.getByText('⚠ Firehouse ne répond pas.');
    expect(proposes()).toBeTruthy();
    expect(proposes()!.compareDocumentPosition(motif) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it('au canapé, ouverture sur « Trouver des mods » avec des proposés : la sélection sur le premier proposé', async () => {
    simu.poses = [];
    simu.vortex = null;
    await ouvrir(true);
    expect(document.activeElement).toBe(screen.getByRole('button', { name: '⬇ Installer (2048 o) : Widescreen Fix' }));
  });

  it('au canapé, A sur un onglet du haut : la sélection reste sur la barre (la nouvelle liste ne la reprend pas)', async () => {
    await ouvrir(true);
    expect(document.activeElement?.textContent?.trim()).toBe('DXVK');
    screen.getByRole('tab', { name: '📚 Trouver des mods' }).focus();
    appliquer('valider');
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    screen.getByRole('tab', { name: '🧩 Installés' }).focus();
    appliquer('valider');
    await attendre();
    expect(document.activeElement).toBe(screen.getByRole('tab', { name: '🧩 Installés' }));
  });

  it('TM1 : le jeu devient modifiable avant tout choix — l’ouverture est reprise : la barre, « Chargement… », puis « Installés » et la sélection (canapé)', async () => {
    jeuSimule.possibles = false;
    await ouvrir(true);
    expect(screen.queryByRole('tablist', { name: 'Triches et mods de ce jeu' })).toBeNull();
    expect(screen.getByRole('region', { name: 'Triches factices' })).toBeTruthy();
    let rendre: (x: unknown) => void = () => {};
    f.modsInstalles.mockImplementation(() => new Promise((r) => (rendre = r)));
    jeuSimule.possibles = true;
    await attendre();
    expect(screen.getByText('Chargement…')).toBeTruthy();
    expect(screen.getByRole('tablist', { name: 'Triches et mods de ce jeu' })).toBeTruthy();
    rendre([pose('DXVK')]);
    await attendre();
    expect(screen.getByRole('tab', { name: '🧩 Installés' }).getAttribute('aria-selected')).toBe('true');
    expect(document.activeElement?.textContent?.trim()).toBe('DXVK');
  });

  it('un ancien mod remis puis « 🧹 Rangé », passé replié : sa ligne reste sous le doigt (avec « ↩ Remettre ») jusqu’au prochain changement d’onglet', async () => {
    await ouvrir();
    expect(boutonPasse().getAttribute('aria-expanded')).toBe('false');
    const b = within(ligneDe('Remis A')).getByRole('button', { name: /^🧹 Ranger/ });
    b.focus();
    f.retirerMod.mockImplementation(async () => {
      simu.vortex = vortex({ remis: [], retires: [vm('Rangé B'), vm('Rangé C', 12), vm('Remis A')] });
      return { ranges: 3, changes: 0, partis: 0, places_prises: 0, erreurs: 0, coinces: 0, mods: 1 };
    });
    await fireEvent.click(b);
    await attendre();
    expect(nomsAffiches()).toEqual(['DXVK', 'Remis A']);
    expect((document.activeElement as HTMLElement).closest('li')).toBe(ligneDe('Remis A'));
    expect(document.activeElement?.textContent).toBe('↩ Remettre');
    await fireEvent.click(screen.getByRole('tab', { name: /^✅ Posés par Frogtend/ }));
    await fireEvent.click(screen.getByRole('tab', { name: /^Tout/ }));
    expect(nomsAffiches()).toEqual(['DXVK']);
  });

  it('« 🧹 Tout ranger de nouveau » (les mods remis, dans le jeu) hors du passé ; sans rien de rangé, le bouton du passé parle à un novice', async () => {
    simu.vortex = vortex({ remis: [vm('Remis A')] });
    await ouvrir();
    expect(screen.getByRole('button', { name: '🧹 Tout ranger de nouveau (1)' })).toBeTruthy();
    expect(boutonPasse().textContent?.trim()).toBe('🗂 Retrouver des mods téléchargés autrefois ▾');
  });
});

describe('TM2 : plus de trainer ici, le lien PCGamingWiki en pied de « Trouver des mods »', () => {
  const lien = () => screen.queryByRole('button', { name: '🌐 Plus de mods et correctifs (PCGamingWiki)' });

  it('au bureau : le lien en pied de « 📚 Trouver des mods » (pas dans Installés) ; la copie du jeu proposée, puis la page', async () => {
    simu.pageMods = 'https://www.pcgamingwiki.com/wiki/Un_jeu';
    await ouvrir();
    expect(lien()).toBeNull();
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    await fireEvent.click(lien()!);
    await attendre();
    expect(f.copieAvantMod).toHaveBeenCalledWith(12);
    expect(f.openUrl).toHaveBeenCalledWith('https://www.pcgamingwiki.com/wiki/Un_jeu');
    // La copie refusée : la page ne s'ouvre pas.
    f.openUrl.mockClear();
    f.copieAvantMod.mockImplementation(async () => false);
    await fireEvent.click(lien()!);
    await attendre();
    expect(f.openUrl).not.toHaveBeenCalled();
  });

  it('au canapé : jamais le lien (le navigateur passerait derrière la télé) ; sans page servie : rien', async () => {
    simu.pageMods = 'https://www.pcgamingwiki.com/wiki/Un_jeu';
    await ouvrir(true);
    appliquer('suivant');
    await attendre();
    expect(screen.getByRole('tab', { name: '📚 Trouver des mods' }).getAttribute('aria-selected')).toBe('true');
    // La liste de « Trouver » est bien affichée (son état, rendu dans la même branche que le pied) : le lien manque
    // parce qu'on est au canapé, pas parce que la liste n'est pas là.
    const etatNx = document.querySelector('[aria-label="Où en sont les mods de Nexus Mods"]');
    expect(etatNx && !etatNx.closest('[hidden]')).toBeTruthy();
    expect(lien()).toBeNull();
    cleanup();
    document.documentElement.removeAttribute('data-taodbox');
    simu.pageMods = null;
    await ouvrir();
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    expect(lien()).toBeNull();
  });

  it('ni dans « Installés » ni dans « Trouver des mods » : aucun trainer', async () => {
    await ouvrir();
    expect(document.body.textContent).not.toMatch(/[Tt]rainer/);
    await fireEvent.click(screen.getByRole('tab', { name: '📚 Trouver des mods' }));
    await attendre();
    expect(document.body.textContent).not.toMatch(/[Tt]rainer/);
  });
});
