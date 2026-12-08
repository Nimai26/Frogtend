// Le mode silencieux de l'installation d'un outil (Seb, 08/12) : aucune fenêtre, aucun message d'erreur ; l'issue est
// rendue à l'appelant, qui dit tout à la fin du lot. Le message du lot est repris, jamais fermé par l'outil.
import { beforeEach, describe, expect, it, vi } from 'vitest';

let reponse: () => Promise<unknown> = async () => ({ sorte: 'installe', emulateur: { id: 'cheatengine' } });
const installerFirehouse = vi.fn((..._a: unknown[]) => reponse());
vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  api: { emulateurInstallerFirehouse: (...a: unknown[]) => installerFirehouse(...a) },
}));
const fenetres = {
  confirmer: vi.fn(),
  choisir: vi.fn(),
  demander: vi.fn(),
  informer: vi.fn(),
  toast: vi.fn(),
  toastProgres: vi.fn(() => 99),
  majProgres: vi.fn(),
  fermerToast: vi.fn(),
  pile: { dialogues: [] as unknown[], toasts: [{ id: 7, message: 'avant', type: 'neutre' }] as { id: number; message: string; type: string }[] },
};
vi.mock('$lib/dialogues/fenetres.svelte', () => fenetres);
vi.mock('$lib/dialogues/messages', () => ({ motifDuRefus: (e: unknown) => String((e as { motif?: string }).motif ?? e) }));
vi.mock('$lib/etat.svelte', () => ({ etat: { pc: {} }, reglerPc: vi.fn() }));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => false, seulementAuBureau: async () => false }));
vi.mock('$lib/ludotheque/ludotheque.svelte', () => ({ nomAffiche: (s: string) => s }));
vi.mock('$lib/sauvegarde.svelte', () => ({ proposerRemplacements: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => false }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }));

const { installerOutilSilencieux, installationEmulateur } = await import('./assistant.svelte');

beforeEach(() => {
  for (const f of Object.values(fenetres)) if (typeof f === 'function') (f as ReturnType<typeof vi.fn>).mockClear();
  installerFirehouse.mockClear();
});

describe('l’installation silencieuse d’un outil', () => {
  it('installé : rend l’outil, sans aucune fenêtre ni message, dans le message du lot (repris, pas fermé)', async () => {
    const r = await installerOutilSilencieux('cheatengine', 'Cheat Engine', 'E:\\Outils', '🧰 Outil 1 sur 1 : Cheat Engine 7.7', 41956164, 7, 'abc');
    expect(r).toEqual({ ok: true, emulateur: { id: 'cheatengine' } });
    // L'empreinte de l'accord est transmise : le cœur refuse un paquet republié entre-temps.
    expect(installerFirehouse).toHaveBeenCalledWith('cheatengine', 'Cheat Engine', 'E:\\Outils', 'abc');
    expect(fenetres.pile.toasts[0].message).toBe('🧰 Outil 1 sur 1 : Cheat Engine 7.7');
    expect(fenetres.toastProgres).not.toHaveBeenCalled();
    expect(fenetres.fermerToast).not.toHaveBeenCalled();
    for (const f of [fenetres.confirmer, fenetres.choisir, fenetres.informer, fenetres.toast]) expect(f).not.toHaveBeenCalled();
    expect(installationEmulateur.id).toBeNull();
  });

  it('plusieurs programmes : un échec rendu, jamais une question', async () => {
    reponse = async () => ({ sorte: 'a_choisir', dossier: 'E:\\Outils\\X', version: '1', candidats: ['a.exe', 'b.exe'] });
    const r = await installerOutilSilencieux('x', 'X', 'E:\\Outils', 'X', 10, 7);
    expect(r.ok).toBe(false);
    expect(fenetres.choisir).not.toHaveBeenCalled();
  });

  it('un refus du cœur (outil ouvert, hors ligne…) : son motif rendu, sans message, l’installation libérée', async () => {
    reponse = async () => {
      throw { sorte: 'refus', motif: 'Cheat Engine est ouvert : ferme-le, puis recommence.' };
    };
    const r = await installerOutilSilencieux('cheatengine', 'Cheat Engine', 'E:\\Outils', 'CE', 10);
    expect(r).toEqual({ ok: false, motif: 'Cheat Engine est ouvert : ferme-le, puis recommence.' });
    expect(fenetres.toast).not.toHaveBeenCalled();
    // Sans message de lot : le sien, fermé à la fin.
    expect(fenetres.toastProgres).toHaveBeenCalledTimes(1);
    expect(fenetres.fermerToast).toHaveBeenCalledWith(99);
    expect(installationEmulateur.id).toBeNull();
  });
});
