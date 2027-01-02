// 📦 Contrat 1.79 partie D : la section « 📦 Gardés par Firehouse » (le même composant au bureau et au canapé) sur la
// liste RÉELLE de KH II Final Mix — une ligne par mod_local (deux « MP Cost Reduction »), « 🕓 » sans bouton pour les
// patchs et scripts, l'archive grisée (aria-disabled, jamais disabled) avec le motif du plan tel quel, « ✨ » et « ⬆ »
// pour `remplace_par`, la liste gardée hors ligne (rien ne s'installe, aucun plan lu), un plan prêt qui permet A.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import locauxReels from '../../../src-tauri/fixtures/nexus179/locaux-kh2fm.json';
import type { LocauxPc, ModLocalPc, PlanModPc } from '$lib/api';

const f = vi.hoisted(() => ({
  locaux: vi.fn(),
  plan: vi.fn(),
  installer: vi.fn(async (..._a: unknown[]) => true),
  nouvelle: vi.fn(async (..._a: unknown[]) => true),
  installes: vi.fn(async (..._a: unknown[]): Promise<unknown[]> => []),
  retirerPose: vi.fn(async (..._a: unknown[]) => true),
  toast: vi.fn(),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: { modsPcLocaux: (...a: unknown[]) => f.locaux(...a), modsPcLocalPlan: (...a: unknown[]) => f.plan(...a), modsInstalles: (...a: unknown[]) => f.installes(...a) },
}));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ retirerModPose: (...a: unknown[]) => f.retirerPose(...a) }));
vi.mock('$lib/dialogues/fenetres.svelte', async (original) => ({ ...(await original<typeof import('$lib/dialogues/fenetres.svelte')>()), toast: (...a: unknown[]) => f.toast(...a) }));
vi.mock('$lib/dialogues/messages', () => ({ motifDuRefus: (e: unknown) => (e as { motif?: string })?.motif ?? 'refusé' }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('./installLocal', () => ({ installerModLocal: (...a: unknown[]) => f.installer(...a), prendreNouvelleVersion: (...a: unknown[]) => f.nouvelle(...a) }));

import GardesFirehouse from './GardesFirehouse.svelte';
import { ModsLocauxJeu, oublierDeplisGardes } from './modsLocaux.svelte';
import { LOCAL_PLUS_TARD } from './modsLocaux';

const KH = 31851;
const KH2 = 'kingdomhearts2finalmix';
const MP = '06bc9a0f9e9c331c';
const VIDEOS = '40d758c44473e745';
const INCONNU: PlanModPc = { etat: 'arret', message: 'Impossible de le dire avant d’avoir vu les fichiers du mod.', cause: 'inconnu' };
const reels = (): ModLocalPc[] => (locauxReels as { mods: Omit<ModLocalPc, 'pose'>[] }).mods.map((m) => ({ ...m, pose: false }));
const liste = (x: Partial<LocauxPc> = {}): LocauxPc => ({ mods: reels(), garde_le_ms: Date.UTC(2026, 11, 30, 9, 0), hors_ligne: false, ...x });

async function ouvrir(l: LocauxPc) {
  f.locaux.mockResolvedValueOnce(l);
  const lx = new ModsLocauxJeu();
  render(GardesFirehouse, { lx });
  await lx.ouvrir(KH, KH2);
  // Seb (30/12) : la section est repliée par défaut ; ces essais regardent son contenu, dépliée.
  lx.deplie = true;
  await tick();
  return lx;
}
const ligne = (id: string) => document.querySelector<HTMLElement>(`li[data-local="${id}"]`)!;

beforeEach(() => {
  oublierDeplisGardes();
  for (const x of Object.values(f)) x.mockReset();
  f.plan.mockResolvedValue(INCONNU);
  f.installer.mockResolvedValue(true);
  f.nouvelle.mockResolvedValue(true);
  f.installes.mockResolvedValue([]);
  f.retirerPose.mockResolvedValue(true);
});
afterEach(() => cleanup());

describe('📦 Gardés par Firehouse', () => {
  it('Seb 30/12 : repliée par défaut, dépliée d’un clic, gardée par jeu pour la session ; forcée pendant une action', async () => {
    f.locaux.mockResolvedValue(liste());
    const lx = new ModsLocauxJeu();
    render(GardesFirehouse, { lx });
    await lx.ouvrir(KH, KH2);
    await tick();
    const b = () => document.querySelector<HTMLElement>('[data-gardes-basculer]')!;
    // Le titre garde son nom exact (la flèche n'est pas lue) ; aucune ligne tant que c'est replié.
    expect(screen.getByRole('heading', { name: '📦 Gardés par Firehouse (18)' })).toBeTruthy();
    expect(b().getAttribute('aria-expanded')).toBe('false');
    expect(document.querySelectorAll('li[data-local]')).toHaveLength(0);
    await fireEvent.click(b());
    expect(b().getAttribute('aria-expanded')).toBe('true');
    expect(document.querySelectorAll('li[data-local]')).toHaveLength(18);
    // Un autre jeu de Nexus : replié (son dépli à lui) ; revenu sur KH II : déplié (la session s'en souvient).
    await lx.ouvrir(KH, 'kingdomheartsfinalmix');
    await tick();
    expect(b().getAttribute('aria-expanded')).toBe('false');
    await lx.ouvrir(KH, KH2);
    await tick();
    expect(b().getAttribute('aria-expanded')).toBe('true');
    // Repliée par la personne, puis une action en cours : dépliée de force, la ligne-bouton grisée (jamais disabled).
    await fireEvent.click(b());
    expect(b().getAttribute('aria-expanded')).toBe('false');
    lx.action = MP;
    await tick();
    expect(b().getAttribute('aria-expanded')).toBe('true');
    expect(b().getAttribute('aria-disabled')).toBe('true');
    expect((b() as HTMLButtonElement).disabled).toBe(false);
    await fireEvent.click(b());
    expect(document.querySelectorAll('li[data-local]')).toHaveLength(18);
    lx.action = null;
    await tick();
    expect(b().getAttribute('aria-expanded')).toBe('false');
    expect(lx.deplie).toBe(false);
  });

  it('une ligne par mod_local : deux « MP Cost Reduction », les patchs et scripts sans bouton', async () => {
    await ouvrir(liste());
    expect(f.locaux).toHaveBeenCalledWith(KH, KH2, 'seb');
    expect(screen.getByRole('heading', { name: '📦 Gardés par Firehouse (18)' })).toBeTruthy();
    expect(document.querySelectorAll('li[data-local]')).toHaveLength(18);
    expect(screen.getAllByText('MP Cost Reduction')).toHaveLength(2);
    const script = ligne('ba512b3b32b266fa');
    expect(within(script).queryByRole('button')).toBeNull();
    expect(within(script).getByText(LOCAL_PLUS_TARD)).toBeTruthy();
    const hd = ligne('89238d08e12a3c09');
    expect(within(hd).getByText('Patch Kingdom Hearts · version 3.7 · 5,1 Go')).toBeTruthy();
    expect(within(hd).queryByRole('button')).toBeNull();
    // Seules les deux archives prêtes ont leur plan lu, une à une.
    expect(f.plan.mock.calls.map((c) => c[2])).toEqual([MP, VIDEOS]);
  });

  it('le plan inconnu : l’archive grisée mais focalisable, son motif tel quel ; A ne fait rien', async () => {
    await ouvrir(liste());
    const b = within(ligne(MP)).getByRole('button', { name: '📦 Installer : MP Cost Reduction' });
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(b.hasAttribute('disabled')).toBe(false);
    const motif = document.getElementById(b.getAttribute('aria-describedby')!)!;
    expect(motif.textContent).toBe('Impossible de le dire avant d’avoir vu les fichiers du mod.');
    await fireEvent.click(b);
    expect(f.installer).not.toHaveBeenCalled();
  });

  it('remplace_par : « ✨ » et « ⬆ Prendre la nouvelle version », qui ouvre le parcours Nexus (jamais tout seul)', async () => {
    const lx = await ouvrir(liste());
    const l = ligne(MP);
    expect(within(l).getByText('✨ Une version plus récente existe sur Nexus Mods')).toBeTruthy();
    expect(f.nouvelle).not.toHaveBeenCalled();
    await fireEvent.click(within(l).getByRole('button', { name: '⬆ Prendre la nouvelle version : MP Cost Reduction' }));
    await tick();
    expect(f.nouvelle).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ mod_local: MP, remplace_par: expect.objectContaining({ mod_id: 269, file_id: 1109 }) }));
    expect(lx.action).toBeNull();
    // Une seule proposition dans la liste réelle.
    expect(screen.getAllByRole('button', { name: /^⬆/ })).toHaveLength(1);
  });

  it('hors ligne : la liste gardée, marquée ; aucun plan lu, rien ne s’installe', async () => {
    await ouvrir(liste({ hors_ligne: true }));
    expect(screen.getByText(/^📴 Firehouse ne répond pas : voici la liste du 30\/12/)).toBeTruthy();
    expect(f.plan).not.toHaveBeenCalled();
    for (const b of [within(ligne(MP)).getByRole('button', { name: /^📦 Installer/ }), within(ligne(MP)).getByRole('button', { name: /^⬆/ })]) {
      expect(b.getAttribute('aria-disabled')).toBe('true');
      expect(b.getAttribute('aria-describedby')).toBe('mods-gardes-hors-ligne');
      await fireEvent.click(b);
    }
    expect(f.installer).not.toHaveBeenCalled();
    expect(f.nouvelle).not.toHaveBeenCalled();
  });

  it('un plan prêt : « 📦 Installer » utilisable, puis la liste relue', async () => {
    f.plan.mockImplementation(async (_i: unknown, _d: unknown, m: unknown) =>
      m === VIDEOS ? { etat: 'pret', revision_plan: 'r1', taille_decompressee: 1, prerequis: [], compatibilite: null, signature: 's' } : INCONNU,
    );
    const lx = await ouvrir(liste());
    const apres = vi.fn();
    lx.apres = apres;
    const b = within(ligne(VIDEOS)).getByRole('button', { name: '📦 Installer : Videos en Francais (STEAM)' });
    expect(b.getAttribute('aria-disabled')).toBeNull();
    f.locaux.mockResolvedValueOnce(liste());
    await fireEvent.click(b);
    await tick();
    await tick();
    expect(f.installer).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ mod_local: VIDEOS }));
    expect(apres).toHaveBeenCalledTimes(1);
    expect(f.locaux).toHaveBeenCalledTimes(2);
  });

  it('Seb 31/12 : une archive gardée POSÉE a « 🗑 Retirer » sur sa carte — le retrait de « Installés », sur SON manifeste', async () => {
    const l = liste();
    l.mods = l.mods.map((m) => (m.mod_local === MP && m.sorte === 'archive' ? { ...m, pose: true } : m));
    const lx = await ouvrir(l);
    const apres = vi.fn();
    lx.apres = apres;
    const mp = { cle: 'm-90e0', mod_local: MP, domaine: KH2, etat: 'installe', mod_nom: 'MP Cost Reduction' };
    // Un autre jeu, ou un manifeste interrompu du même mod : jamais pris pour lui.
    f.installes.mockResolvedValue([{ ...mp, cle: 'autre', domaine: 'kingdomheartsfinalmix' }, { ...mp, cle: 'coupe', etat: 'interrompu' }, mp]);
    const b = within(ligne(MP)).getByRole('button', { name: '🗑 Retirer : MP Cost Reduction' });
    expect(b.getAttribute('aria-disabled')).toBeNull();
    // (La relecture rend encore la liste « posé », pour l'essai suivant.)
    f.locaux.mockResolvedValueOnce(l);
    await fireEvent.click(b);
    await tick();
    await tick();
    expect(f.retirerPose).toHaveBeenCalledTimes(1);
    expect(f.retirerPose).toHaveBeenCalledWith(KH, expect.objectContaining({ cle: 'm-90e0' }));
    expect(apres).toHaveBeenCalledTimes(1);
    expect(f.locaux).toHaveBeenCalledTimes(2);
    // Plus noté comme posé : rien n'est retiré, c'est dit, la liste relue.
    f.retirerPose.mockClear();
    f.installes.mockResolvedValue([]);
    f.locaux.mockResolvedValueOnce(l);
    await fireEvent.click(within(ligne(MP)).getByRole('button', { name: '🗑 Retirer : MP Cost Reduction' }));
    await tick();
    await tick();
    expect(f.retirerPose).not.toHaveBeenCalled();
    expect(f.toast).toHaveBeenCalledWith('Ce mod n’est plus noté comme posé : la liste va être relue.', 'alerte');
  });

  it('pas de jeu de Nexus, ou une liste vide (404 effacé par le cœur) : aucune section', async () => {
    const lx = new ModsLocauxJeu();
    render(GardesFirehouse, { lx });
    await lx.ouvrir(KH, null);
    await tick();
    expect(f.locaux).not.toHaveBeenCalled();
    f.locaux.mockResolvedValueOnce(liste({ mods: [], garde_le_ms: null }));
    await lx.ouvrir(KH, KH2);
    await tick();
    expect(document.querySelector('[data-gardes-firehouse]')).toBeNull();
  });

  it('une relecture refusée qui n’est pas une panne : la liste vidée, le motif exact, jamais « 📴 hors ligne »', async () => {
    const lx = await ouvrir(liste());
    f.locaux.mockRejectedValueOnce({ sorte: 'inutilisable', motif: 'Firehouse a répondu une liste illisible.' });
    await lx.relire();
    await tick();
    expect(lx.mods).toEqual([]);
    expect(lx.horsLigne).toBe(false);
    expect(document.getElementById('mods-gardes-hors-ligne')).toBeNull();
    expect(document.querySelectorAll('li[data-local]')).toHaveLength(0);
    expect(document.querySelector('[data-gardes-erreur]')!.textContent).toBe('⚠ Firehouse a répondu une liste illisible.');
    expect(document.body.textContent).not.toContain('📴');
  });

  it('une vraie panne réseau à la relecture : la liste gardée reste, marquée hors ligne', async () => {
    const lx = await ouvrir(liste());
    f.locaux.mockRejectedValueOnce({ sorte: 'reseau', motif: 'coupé' });
    await lx.relire();
    await tick();
    expect(lx.mods).toHaveLength(18);
    expect(lx.horsLigne).toBe(true);
    expect(lx.erreur).toBeNull();
    expect(document.getElementById('mods-gardes-hors-ligne')!.textContent).toContain('📴');
  });

  it('un autre profil : la liste du précédent vidée aussitôt, relue pour le nouveau', async () => {
    const lx = await ouvrir(liste());
    let rendre!: (l: LocauxPc) => void;
    f.locaux.mockReturnValueOnce(new Promise<LocauxPc>((r) => (rendre = r)));
    const lecture = lx.ouvrir(KH, KH2, 'lea');
    await tick();
    expect(lx.mods).toEqual([]);
    expect(document.querySelector('[data-gardes-firehouse]')).toBeNull();
    expect(f.locaux).toHaveBeenLastCalledWith(KH, KH2, 'lea');
    rendre(liste({ mods: reels().slice(0, 2) }));
    await lecture;
    expect(lx.mods).toHaveLength(2);
    expect(lx.profil).toBe('lea');
  });
});
