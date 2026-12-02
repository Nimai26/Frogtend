// 🕹 SV5 : la partie d'un serveur (Minecraft lancé en place) vue par l'interface — l'événement « partie-serveur », les
// refus et raisons montrés ailleurs, la relecture après un rechargement (et sa course avec une fin).
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { toast, partieEtat, ecouteurs } = vi.hoisted(() => ({
  toast: vi.fn(),
  partieEtat: vi.fn<() => Promise<{ cle: string; nom: string; id: number } | null>>(),
  ecouteurs: [] as ((e: { payload: unknown }) => void)[],
}));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (_nom: string, f: (e: { payload: unknown }) => void) => {
    ecouteurs.push(f);
    return () => {};
  },
}));
vi.mock('$lib/api', () => ({ api: { serveurPartieEtat: () => partieEtat() } }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a) }));

type Module = typeof import('./partie-serveur.svelte');
let m: Module;

beforeEach(async () => {
  vi.resetModules();
  toast.mockReset();
  partieEtat.mockReset();
  partieEtat.mockResolvedValue(null);
  ecouteurs.length = 0;
  m = await import('./partie-serveur.svelte');
});

const debut = { sorte: 'debut' as const, cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 };

describe('la partie d’un serveur', () => {
  it('une fin d’une AUTRE clé est ignorée ; la bonne fin libère', () => {
    m.surEvenementPartieServeur(debut);
    m.surEvenementPartieServeur({ sorte: 'fin', cle: 'palworld', nom: 'Palworld', prism_reste: true });
    expect(m.partieServeur.cle).toBe('minecraft-hikari');
    expect(toast).not.toHaveBeenCalled();
    m.surEvenementPartieServeur({ sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: false });
    expect(m.partieServeur.cle).toBeNull();
    expect(m.partieServeurEnCours()).toBe(false);
  });

  it('Prism resté ouvert (ouvert par Frogtend) : dit à la fin ; sinon rien', () => {
    m.surEvenementPartieServeur(debut);
    m.surEvenementPartieServeur({ sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: true });
    expect(toast).toHaveBeenCalledWith('Minecraft est fermé. Tu peux fermer la fenêtre de Prism Launcher.', 'neutre');
    toast.mockReset();
    m.surEvenementPartieServeur(debut);
    m.surEvenementPartieServeur({ sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: false });
    expect(toast).not.toHaveBeenCalled();
  });

  it('les refus et raisons montrés par la ludothèque', () => {
    expect(m.refusPendantPartieServeur()).toBeNull();
    expect(m.raisonPendantPartieServeur()).toBeNull();
    // Pendant l'ouverture, le nom n'est pas encore connu.
    m.partieServeur.ouverture = 'minecraft-hikari';
    expect(m.refusPendantPartieServeur()).toBe('⏳ Une partie se lance : attends un instant, puis réessaie.');
    expect(m.raisonPendantPartieServeur()).toBe('🕹 Minecraft est en cours : quitte-le pour jouer.');
    m.partieServeur.ouverture = null;
    m.surEvenementPartieServeur(debut);
    expect(m.refusPendantPartieServeur()).toBe('▶ Minecraft est en cours : quitte-le d’abord, puis lance le jeu.');
    expect(m.raisonPendantPartieServeur()).toBe('🕹 Minecraft est en cours : quitte-le pour jouer.');
  });

  it('après un rechargement, la partie en cours est relue chez le cœur ; une seule écoute', async () => {
    partieEtat.mockResolvedValue({ cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    await m.suivrePartieServeur();
    await m.suivrePartieServeur();
    expect(ecouteurs).toHaveLength(1);
    expect(m.partieServeur.cle).toBe('minecraft-hikari');
    expect(m.partieServeur.id).toBe(-7);
    ecouteurs[0]({ payload: { sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: false } });
    expect(m.partieServeur.cle).toBeNull();
  });

  it('une fin arrivée PENDANT la relecture l’emporte : la relecture (périmée) est ignorée', async () => {
    let rendre: (v: { cle: string; nom: string; id: number } | null) => void = () => {};
    partieEtat.mockReturnValue(new Promise((r) => (rendre = r)));
    const suivi = m.suivrePartieServeur();
    await vi.waitFor(() => expect(partieEtat).toHaveBeenCalled());
    ecouteurs[0]({ payload: { sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: false } });
    rendre({ cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    await suivi;
    expect(m.partieServeur.cle).toBeNull();
  });
});
