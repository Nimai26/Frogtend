// 📦 Contrat 1.79 B et C : la section « 📦 Gardés par Firehouse » pour les patchs KH et les scripts `.lua`, sur la liste
// RÉELLE de KH II Final Mix. Le verrou d'abord : sans outil servi (registre d'aujourd'hui), ou si la lecture échoue, aucun
// bouton et le motif « plus tard » ; ouverts, « 📦 Installer » (A), « 🗑 Retirer » une fois posé, la vérification due dite
// en une phrase avec « 🛠 Vérifier avec Steam » (Steam seulement) et « ✅ C'est fini », l'échec en mots simples.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import locauxReels from '../../../src-tauri/fixtures/nexus179/locaux-kh2fm.json';
import type { LocauxPc, ModLocalPc, OuvertsKhPc } from '$lib/api';

const f = vi.hoisted(() => ({
  locaux: vi.fn(),
  plan: vi.fn(),
  ouverts: vi.fn(),
  installer: vi.fn(),
  retirer: vi.fn(),
  verifier: vi.fn(async (..._a: unknown[]) => true),
  fini: vi.fn(async (..._a: unknown[]) => true),
  suivre: vi.fn(),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: {
    modsPcLocaux: (...a: unknown[]) => f.locaux(...a),
    modsPcLocalPlan: (...a: unknown[]) => f.plan(...a),
    modsPcKhOuverts: (...a: unknown[]) => f.ouverts(...a),
    modsPcKhSuivreSteam: (...a: unknown[]) => f.suivre(...a),
  },
}));
vi.mock('$lib/dialogues/messages', () => ({ motifDuRefus: (e: unknown) => (e as { motif?: string })?.motif ?? 'refusé' }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('./installLocal', () => ({ installerModLocal: vi.fn(), prendreNouvelleVersion: vi.fn() }));
vi.mock('./installKh', () => ({
  installerModKh: (...a: unknown[]) => f.installer(...a),
  retirerModKh: (...a: unknown[]) => f.retirer(...a),
  verifierAvecSteam: (...a: unknown[]) => f.verifier(...a),
  cestFiniKh: (...a: unknown[]) => f.fini(...a),
}));

import GardesFirehouse from './GardesFirehouse.svelte';
import { ModsLocauxJeu, oublierDeplisGardes, SUIVI_STEAM_MS } from './modsLocaux.svelte';
import { BOUTON_C_EST_FINI, BOUTON_CONFIRMER_QUAND_MEME, BOUTON_VERIFIER_STEAM, LIGNE_A_REJOUER, LOCAL_PLUS_TARD, SCRIPT_A_ACTIVER } from './modsLocaux';

const KH = 31851;
const KH2 = 'kingdomhearts2finalmix';
const PATCH = '89238d08e12a3c09';
const SCRIPT = '0e3bb6ad0c159c72';
const reels = (pose: string[] = []): ModLocalPc[] =>
  (locauxReels as { mods: Omit<ModLocalPc, 'pose'>[] }).mods.map((m) => ({ ...m, pose: pose.includes(m.mod_local) }));
const liste = (pose: string[] = []): LocauxPc => ({ mods: reels(pose), garde_le_ms: Date.UTC(2026, 11, 30, 9, 0), hors_ligne: false });
const FERMES: OuvertsKhPc = { patch_kh: false, script_lua: false, patchs: 0, a_rejouer: false, interrompu: false, restes_octets: 0, a_activer: [] };
const OUVERTS: OuvertsKhPc = { ...FERMES, patch_kh: true, script_lua: true };

async function ouvrir(l: LocauxPc) {
  f.locaux.mockResolvedValue(l);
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
  f.plan.mockResolvedValue({ etat: 'arret', message: 'inconnu', cause: 'inconnu' });
  f.ouverts.mockResolvedValue(FERMES);
  f.installer.mockResolvedValue({ fait: true, a_activer: null });
  f.retirer.mockResolvedValue({ fait: true, a_activer: null });
  f.verifier.mockResolvedValue(true);
  f.fini.mockResolvedValue(true);
  f.suivre.mockResolvedValue({ etat: 'attente', secondes: 3, repli_permis: false });
});
afterEach(() => cleanup());

describe('📦 patchs KH et scripts .lua', () => {
  it('le verrou : registre d’aujourd’hui (aucun outil servi) — aucun bouton, « plus tard »', async () => {
    await ouvrir(liste());
    expect(f.ouverts).toHaveBeenCalledWith(KH, KH2, 'seb');
    for (const id of [PATCH, SCRIPT]) {
      expect(within(ligne(id)).queryByRole('button')).toBeNull();
      expect(within(ligne(id)).getByText(LOCAL_PLUS_TARD)).toBeTruthy();
    }
    expect(f.plan.mock.calls.map((c) => c[2])).not.toContain(PATCH);
  });

  it('le verrou : une lecture des sortes ouvertes qui échoue laisse tout fermé', async () => {
    f.ouverts.mockRejectedValue({ sorte: 'reseau', motif: 'coupé' });
    const lx = await ouvrir(liste());
    expect(lx.kh).toBeNull();
    expect(within(ligne(PATCH)).queryByRole('button')).toBeNull();
  });

  it('ouverts : « 📦 Installer » utilisable (aria-disabled absent, jamais disabled), A lance le parcours KH', async () => {
    f.ouverts.mockResolvedValue(OUVERTS);
    const lx = await ouvrir(liste());
    const apres = vi.fn();
    lx.apres = apres;
    const b = within(ligne(PATCH)).getByRole('button', { name: '📦 Installer : Texture HD KH2' });
    expect(b.getAttribute('aria-disabled')).toBeNull();
    expect(b.hasAttribute('disabled')).toBe(false);
    await fireEvent.click(b);
    await tick();
    await tick();
    expect(f.installer).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ mod_local: PATCH }));
    expect(apres).toHaveBeenCalledTimes(1);
  });

  it('seul le patch est ouvert : le script reste « plus tard », sans bouton', async () => {
    f.ouverts.mockResolvedValue({ ...FERMES, patch_kh: true });
    await ouvrir(liste());
    expect(within(ligne(PATCH)).getByRole('button', { name: /^📦 Installer/ })).toBeTruthy();
    expect(within(ligne(SCRIPT)).queryByRole('button')).toBeNull();
  });

  /** Ouvre la vérification due d'un patch Steam, puis « 🛠 Vérifier avec Steam » (le suivi démarre). */
  async function verificationSteam() {
    f.ouverts.mockResolvedValue(OUVERTS);
    f.installer.mockResolvedValueOnce({ fait: false, a_faire: { quoi: 'integrite', steam_appid: '2552430', epic: false } });
    const lx = await ouvrir(liste());
    await fireEvent.click(within(ligne(PATCH)).getByRole('button', { name: /^📦 Installer/ }));
    await vi.advanceTimersByTimeAsync(0);
    const bloc = () => document.querySelector<HTMLElement>(`[data-kh-integrite="${PATCH}"]`)!;
    expect(bloc().textContent).toContain('fichiers d’origine');
    expect(bloc().textContent).toContain('ne peut pas vérifier lui-même');
    await fireEvent.click(within(bloc()).getByRole('button', { name: BOUTON_VERIFIER_STEAM }));
    await vi.advanceTimersByTimeAsync(0);
    expect(f.verifier).toHaveBeenCalledWith(KH, KH2, PATCH, '2552430');
    return { lx, bloc };
  }

  it('au bureau : « C’est fini » grisé tant que Steam n’a pas fini (suivi toutes les 3 s), puis la suite', async () => {
    vi.useFakeTimers();
    try {
      f.suivre.mockResolvedValueOnce({ etat: 'en_cours', secondes: 3 }).mockResolvedValueOnce({ etat: 'fini' });
      const { bloc } = await verificationSteam();
      const fini = () => within(bloc()).getByRole('button', { name: BOUTON_C_EST_FINI });
      expect(fini().getAttribute('aria-disabled')).toBe('true');
      await fireEvent.click(fini());
      expect(f.fini).not.toHaveBeenCalled();
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS);
      expect(f.suivre).toHaveBeenCalledWith(KH, KH2, PATCH, false, 'seb');
      expect(document.querySelector(`[data-kh-suivi="${PATCH}"]`)!.textContent).toBe('⏳ Steam vérifie…');
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS);
      expect(document.querySelector(`[data-kh-suivi="${PATCH}"]`)!.textContent).toBe('✅ Steam a fini.');
      expect(f.fini).not.toHaveBeenCalled();
      expect(fini().getAttribute('aria-disabled')).toBeNull();
      await fireEvent.click(fini());
      await vi.advanceTimersByTimeAsync(0);
      expect(f.fini).toHaveBeenCalledWith(KH, KH2, PATCH, false);
      expect(f.installer).toHaveBeenCalledTimes(2);
      expect(document.querySelector(`[data-kh-integrite="${PATCH}"]`)).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it('au canapé : aucun « C’est fini » à viser ; Steam fini, Frogtend passe seul à la suite', async () => {
    vi.useFakeTimers();
    document.documentElement.setAttribute('data-taodbox', '');
    try {
      f.suivre.mockResolvedValueOnce({ etat: 'fini' });
      const { bloc } = await verificationSteam();
      expect(within(bloc()).queryByRole('button', { name: BOUTON_C_EST_FINI })).toBeNull();
      expect(bloc().textContent).toContain('passe seul à la suite');
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS);
      expect(f.fini).toHaveBeenCalledWith(KH, KH2, PATCH, false);
      expect(f.installer).toHaveBeenCalledTimes(2);
    } finally {
      document.documentElement.removeAttribute('data-taodbox');
      vi.useRealTimers();
    }
  });

  it('le repli des 10 minutes : « Confirmer quand même » jouable à la manette (canapé compris), `forcer`', async () => {
    vi.useFakeTimers();
    document.documentElement.setAttribute('data-taodbox', '');
    try {
      f.suivre.mockResolvedValue({ etat: 'attente', secondes: 600, repli_permis: true });
      const { bloc } = await verificationSteam();
      expect(within(bloc()).queryByRole('button', { name: BOUTON_CONFIRMER_QUAND_MEME })).toBeNull();
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS);
      const r = within(bloc()).getByRole('button', { name: BOUTON_CONFIRMER_QUAND_MEME });
      expect(r.hasAttribute('disabled')).toBe(false);
      await fireEvent.click(r);
      await vi.advanceTimersByTimeAsync(0);
      expect(f.fini).toHaveBeenCalledWith(KH, KH2, PATCH, true);
    } finally {
      document.documentElement.removeAttribute('data-taodbox');
      vi.useRealTimers();
    }
  });

  it('le suivi expiré (2 h) : dit, et il ne relit plus', async () => {
    vi.useFakeTimers();
    try {
      f.suivre.mockResolvedValue({ etat: 'expire' });
      await verificationSteam();
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS);
      expect(document.querySelector(`[data-kh-suivi="${PATCH}"]`)!.textContent).toContain('expiré');
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS * 3);
      expect(f.suivre).toHaveBeenCalledTimes(1);
      expect(f.fini).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });

  it('la page fermée : le suivi s’arrête', async () => {
    vi.useFakeTimers();
    try {
      const { lx } = await verificationSteam();
      lx.fermer();
      await vi.advanceTimersByTimeAsync(SUIVI_STEAM_MS * 3);
      expect(f.suivre).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });

  it('Epic : pas de bouton Steam, le geste du lanceur Epic est dit', async () => {
    f.ouverts.mockResolvedValue(OUVERTS);
    f.installer.mockResolvedValueOnce({ fait: false, a_faire: { quoi: 'version_changee', steam_appid: null, epic: true } });
    await ouvrir(liste());
    await fireEvent.click(within(ligne(PATCH)).getByRole('button', { name: /^📦 Installer/ }));
    await tick();
    await tick();
    const bloc = document.querySelector<HTMLElement>(`[data-kh-integrite="${PATCH}"]`)!;
    expect(bloc.textContent).toContain('Epic Games');
    expect(within(bloc).queryByRole('button', { name: BOUTON_VERIFIER_STEAM })).toBeNull();
    expect(within(bloc).getByRole('button', { name: BOUTON_C_EST_FINI })).toBeTruthy();
  });

  it('un échec : le motif en mots simples, et seulement les lignes d’écran rendues par le cœur', async () => {
    f.ouverts.mockResolvedValue(OUVERTS);
    f.installer.mockResolvedValueOnce({ fait: false, echec: { fait: false, message: 'L’outil des patchs a échoué.', ecran: [], a_activer: null } });
    await ouvrir(liste());
    await fireEvent.click(within(ligne(PATCH)).getByRole('button', { name: /^📦 Installer/ }));
    await tick();
    await tick();
    const e = document.querySelector<HTMLElement>(`[data-kh-echec="${PATCH}"]`)!;
    expect(e.textContent!.trim()).toBe('⚠ L’outil des patchs a échoué.');
    expect(e.querySelectorAll('.ecran')).toHaveLength(0);
  });

  it('posés : « 🗑 Retirer », le script « à activer », la ligne à rejouer et les restes', async () => {
    f.ouverts.mockResolvedValue({ ...OUVERTS, a_activer: [SCRIPT], a_rejouer: true, restes_octets: 2048 });
    await ouvrir(liste([PATCH, SCRIPT]));
    expect(within(ligne(SCRIPT)).getByText(SCRIPT_A_ACTIVER)).toBeTruthy();
    expect(screen.getByText(LIGNE_A_REJOUER)).toBeTruthy();
    expect(document.querySelector('[data-kh-restes]')!.textContent).toContain('2');
    const b = within(ligne(PATCH)).getByRole('button', { name: '🗑 Retirer : Texture HD KH2' });
    await fireEvent.click(b);
    await tick();
    expect(f.retirer).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ mod_local: PATCH }));
  });

  it('une action en cours : les gestes KH grisés (focalisables), A ne fait rien ; « ⏳ » sans pourcentage', async () => {
    f.ouverts.mockResolvedValue(OUVERTS);
    let rendre!: (v: unknown) => void;
    f.installer.mockReturnValueOnce(new Promise((r) => (rendre = r)));
    await ouvrir(liste([SCRIPT]));
    void fireEvent.click(within(ligne(PATCH)).getByRole('button', { name: /^📦 Installer/ }));
    await tick();
    const attente = document.querySelector<HTMLElement>(`[data-kh-attente="${PATCH}"]`)!;
    expect(attente.textContent).toContain('ne ferme pas Frogtend');
    expect(attente.textContent).not.toMatch(/%/);
    const r = within(ligne(SCRIPT)).getByRole('button', { name: /^🗑 Retirer/ });
    expect(r.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(r);
    expect(f.retirer).not.toHaveBeenCalled();
    rendre({ fait: true, a_activer: null });
    await tick();
  });
});
