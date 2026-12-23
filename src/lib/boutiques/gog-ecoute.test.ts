// Lot LU2b-4a : l'écoute des fenêtres de GOG est posée dès l'ouverture du profil (la relecture des jeux du compte part
// par la minuterie des jeux offerts, parfois plus tard), une seule fois.
import { describe, expect, it, vi } from 'vitest';

const { ecoutes, poses } = vi.hoisted(() => ({ ecoutes: new Set<string>(), poses: { n: 0 } }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (nom: string) => {
    ecoutes.add(nom);
    poses.n++;
    return () => ecoutes.delete(nom);
  },
}));
vi.mock('$lib/api', () => ({ api: {} }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: () => 0, fermerToast: () => {}, confirmer: async () => false, attente: () => ({}) }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ partie: { enJeu: null } }));
vi.mock('./boutiques-pc.svelte', () => ({ rafraichirLudotheque: () => {} }));
vi.mock('./gratuits.svelte', () => ({ gratuits: {}, noterConnexion: async () => {} }));

const { ecouterFenetresGog } = await import('./gog.svelte');

describe('ecouterFenetresGog', () => {
  it('écoute la fermeture des fenêtres de GOG, une seule fois même appelée deux fois', async () => {
    ecouterFenetresGog();
    ecouterFenetresGog();
    await new Promise((ok) => setTimeout(ok, 0));
    expect(ecoutes.has('gratuits-ferme')).toBe(true);
    expect(ecoutes.has('gog-connexion-montree')).toBe(true);
    // Quatre annonces écoutées, pas huit.
    expect(poses.n).toBe(4);
  });
});
