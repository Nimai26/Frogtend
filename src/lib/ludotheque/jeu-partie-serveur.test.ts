// 🕹 SV5 : pendant la partie d'un serveur (Minecraft lancé en place), la ludothèque ne lance rien et dit pourquoi
// (▶ Jouer, son infobulle, Taodbox).
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { toast } = vi.hoisted(() => ({ toast: vi.fn() }));
vi.mock('$lib/dialogues/fenetres.svelte', async (orig) => ({ ...(await orig<object>()), toast: (...a: unknown[]) => toast(...a) }));

import { attenteEmulateurSeul, jouer, lancementImpossible, partie, refusDeLancer } from './jeu.svelte';
import { partieServeur, surEvenementPartieServeur } from '$lib/serveurs/partie-serveur.svelte';

beforeEach(() => {
  toast.mockReset();
  Object.assign(partieServeur, { cle: null, nom: null, id: null, ouverture: null });
  partie.enJeu = null;
  partie.lancement = null;
});

describe('la ludothèque pendant la partie d’un serveur', () => {
  it('rien ne se lance, et c’est dit', async () => {
    expect(lancementImpossible()).toBe(false);
    expect(refusDeLancer()).toBeNull();
    expect(attenteEmulateurSeul()).toBeNull();
    surEvenementPartieServeur({ sorte: 'debut', cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    expect(lancementImpossible()).toBe(true);
    expect(refusDeLancer()).toBe('▶ Minecraft est en cours : quitte-le d’abord, puis lance le jeu.');
    expect(attenteEmulateurSeul()).toBe('🕹 Minecraft est en cours : quitte-le pour jouer.');
    await jouer(42);
    expect(toast).toHaveBeenCalledWith('▶ Minecraft est en cours : quitte-le d’abord, puis lance le jeu.', 'alerte');
    expect(partie.lancement).toBeNull();
  });

  it('Taodbox : chaque lancement refusé dit sa raison (aucune infobulle au canapé)', async () => {
    const { readFileSync } = await import('node:fs');
    const page = readFileSync('src/routes/taodbox/+page.svelte', 'utf8');
    // Plus aucun retour muet sur `lancementImpossible()` : ils passent tous par `refuserSiImpossible()` (toast « alerte »).
    expect(page).not.toMatch(/if \(lancementImpossible\(\)\) return;/);
    expect(page).not.toMatch(/if \(lancementImpossible\(\) \|\| enGestion/);
    expect(page.match(/if \(refuserSiImpossible\(\)/g)?.length).toBe(3);
    expect(page).toMatch(/const r = refusDeLancer\(\);\s*if \(r\) toast\(r, 'alerte'\);/);
  });

  it('pendant l’ouverture (nom pas encore connu) : « une partie se lance »', async () => {
    partieServeur.ouverture = 'minecraft-hikari';
    expect(lancementImpossible()).toBe(true);
    await jouer(42);
    expect(toast).toHaveBeenCalledWith('⏳ Une partie se lance : attends un instant, puis réessaie.', 'alerte');
  });
});
