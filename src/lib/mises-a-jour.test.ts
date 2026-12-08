// La mise à jour de Frogtend au démarrage (revue du 08/12) : rien d'office au canapé ni pendant une partie ; jamais
// de redémarrage au milieu d'une installation, et une attente plafonnée.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const telecharger = vi.fn(async (_f: unknown) => {});
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/plugin-updater', () => ({
  check: async () => ({ version: '0.258.0', currentVersion: '0.257.0', body: '', downloadAndInstall: (f: unknown) => telecharger(f) }),
}));
vi.mock('@tauri-apps/plugin-process', () => ({ relaunch: vi.fn(async () => {}) }));
const confirmer = vi.fn(async (..._a: unknown[]) => true);
const toast = vi.fn((..._a: unknown[]) => 1);
vi.mock('./dialogues/fenetres.svelte', () => ({ confirmer: (...a: unknown[]) => confirmer(...a), toast: (...a: unknown[]) => toast(...a), fermerToast: vi.fn() }));
vi.mock('./dialogues/messages', () => ({ motifDuRefus: () => '' }));
const installationEmulateur = { id: null as string | null };
vi.mock('./emulateurs/assistant.svelte', () => ({ installationEmulateur }));
const lotOutils = { enCours: false };
vi.mock('./emulateurs/outils.svelte', () => ({ lotOutils }));
let canape = false;
vi.mock('./taodbox/canape', () => ({ auCanape: () => canape }));
let enPartie = false;
vi.mock('./ludotheque/jeu.svelte', () => ({ lancementImpossible: () => enPartie }));

const { verifierMiseAJour } = await import('./mises-a-jour');

beforeEach(() => {
  confirmer.mockClear();
  toast.mockClear();
  telecharger.mockClear();
  canape = false;
  enPartie = false;
  lotOutils.enCours = false;
  installationEmulateur.id = null;
});
afterEach(() => vi.useRealTimers());

describe('la mise à jour de Frogtend', () => {
  it('au démarrage, rien d’office au canapé ni pendant une partie', async () => {
    canape = true;
    expect(await verifierMiseAJour(true)).toBe('refusee');
    canape = false;
    enPartie = true;
    expect(await verifierMiseAJour(true)).toBe('refusee');
    expect(confirmer).not.toHaveBeenCalled();
    // Demandée par la personne (⚙ Options ▸ À propos) : proposée quand même.
    expect(await verifierMiseAJour(false)).toBe('installee');
    expect(confirmer).toHaveBeenCalledTimes(1);
  });

  it('attend la fin d’un lot d’outils, mais 10 min au plus : ensuite remise, sans rien télécharger', async () => {
    vi.useFakeTimers();
    lotOutils.enCours = true;
    const r = verifierMiseAJour(true);
    await vi.advanceTimersByTimeAsync(11 * 60 * 1000);
    expect(await r).toBe('refusee');
    expect(telecharger).not.toHaveBeenCalled();
    expect(String(toast.mock.calls.at(-1)?.[0])).toContain('attendra la fin de l’installation');
  });

  it('un lot qui finit pendant l’attente : la mise à jour se fait ensuite', async () => {
    vi.useFakeTimers();
    lotOutils.enCours = true;
    const r = verifierMiseAJour(true);
    await vi.advanceTimersByTimeAsync(2000);
    lotOutils.enCours = false;
    await vi.advanceTimersByTimeAsync(1000);
    expect(await r).toBe('installee');
    expect(telecharger).toHaveBeenCalledTimes(1);
  });
});
