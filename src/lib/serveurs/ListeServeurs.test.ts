// 🕹 La liste des serveurs (contrat 1.56, SV1) : les cartes selon les données (noms seulement s'ils sont servis), le mot
// de passe masqué puis affiché, la copie, le hors-ligne, la relecture qui garde les données, le 401 qui arrête tout, et
// aucun relevé pendant une partie.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureServeurs, Serveur } from './serveurs';

const { lister, toast, partie } = vi.hoisted(() => ({
  lister: vi.fn<() => Promise<LectureServeurs>>(),
  toast: vi.fn(),
  partie: { enJeu: null as number | null },
}));
vi.mock('$lib/api', () => ({
  api: { serveursLister: () => lister() },
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a) }));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ partie }));

import ListeServeurs from './ListeServeurs.svelte';

const serveur = (x: Partial<Serveur> = {}): Serveur => ({
  cle: 'minecraft-hikari',
  nom: 'Hikari no Sekai',
  jeu: 'Minecraft',
  description: '',
  image: null,
  statut: 'en_ligne',
  depuis: Math.floor(Date.now() / 1000) - 2 * 3600,
  version: '26.3',
  motd: 'Bienvenue',
  caracteristiques: [
    ['Version', '26.3 (Fabric)'],
    ['Mode', 'survie'],
  ],
  mot_de_passe: null,
  a_mot_de_passe: false,
  adresse: 'mc1.hikari-no-sekai.fr:25565',
  joueurs: { nombre: 0, max: 20, noms: null },
  demande: null,
  droits: { voir: true, demander: false, valider: false, piloter: false },
  ...x,
});
const PALWORLD = serveur({
  cle: 'palworld',
  nom: 'Palworld',
  jeu: 'Palworld',
  statut: 'arrete',
  motd: null,
  caracteristiques: [],
  mot_de_passe: 'Pal-Secret-42',
  a_mot_de_passe: true,
  adresse: 'pal-1.ecto1.me:8211',
  joueurs: { nombre: null, max: null, noms: null },
  demande: { id: 4, cree_le: null, mienne: false, demandeur: null },
});
const ok = (serveurs: Serveur[]): LectureServeurs => ({ etat: 'ok', vue_le: Math.floor(Date.now() / 1000), serveurs });

async function attendre() {
  for (let i = 0; i < 8; i++) {
    await tick();
    await Promise.resolve();
  }
}
const texte = () => document.body.textContent ?? '';

beforeEach(() => {
  lister.mockReset();
  toast.mockReset();
  partie.enJeu = null;
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe('la liste des serveurs', () => {
  it('montre chaque carte selon ses données, sans jamais un mot technique', async () => {
    lister.mockResolvedValue(ok([serveur(), PALWORLD]));
    render(ListeServeurs);
    await attendre();
    const t = texte();
    expect(t).toContain('Hikari no Sekai');
    expect(t).toContain('Allumé');
    expect(t).toContain('depuis 2 h');
    expect(t).toContain('👥 0 joueur sur 20');
    expect(t).toContain('« Bienvenue »');
    expect(t).toContain('mc1.hikari-no-sekai.fr:25565');
    expect(t).toContain('Éteint');
    expect(t).toContain('⏳ Démarrage demandé');
    expect(t).not.toContain('par ');
    expect(t).not.toContain('En jeu');
    for (const mot of ['recette', 'revision', 'motd', 'sha256', 'en_ligne', 'arrete']) expect(t).not.toContain(mot);
    // Les caractéristiques, repliées, dans l'ordre.
    const details = document.querySelector('details')!;
    expect(details.open).toBe(false);
    expect([...details.querySelectorAll('dt')].map((d) => d.textContent)).toEqual(['Version', 'Mode']);
    // Pas d'image servie par l'API : un bandeau au nom du jeu, jamais une image cassée.
    expect(document.querySelector('img')).toBeNull();
    expect(document.querySelector('.bandeau')?.textContent).toBe('Minecraft');
  });

  it('les noms des joueurs et le demandeur seulement quand Firehouse les sert ; ma demande dite comme la mienne', async () => {
    lister.mockResolvedValue(
      ok([
        serveur({ joueurs: { nombre: 2, max: 20, noms: ['Seb', 'Léa'] } }),
        { ...PALWORLD, demande: { id: 4, cree_le: null, mienne: false, demandeur: 'Léa' } },
        serveur({ cle: 'autre', nom: 'Autre', demande: { id: 5, cree_le: null, mienne: true, demandeur: null } }),
      ]),
    );
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('En jeu : Seb, Léa');
    expect(texte()).toContain('⏳ Démarrage demandé par Léa');
    expect(texte()).toContain('⏳ Tu as demandé le démarrage');
  });

  it('le mot de passe est masqué, s’affiche, se copie (le toast ne le répète pas)', async () => {
    const writeText = vi.fn(async () => {});
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
    lister.mockResolvedValue(ok([PALWORLD]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('••••••');
    expect(texte()).not.toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '👁 Afficher' }));
    expect(texte()).toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '🙈 Cacher' }));
    expect(texte()).not.toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier' }));
    await attendre();
    expect(writeText).toHaveBeenCalledWith('Pal-Secret-42');
    expect(toast).toHaveBeenCalledWith('✅ Copié');
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier l’adresse' }));
    await attendre();
    expect(writeText).toHaveBeenLastCalledWith('pal-1.ecto1.me:8211');
    expect(JSON.stringify(toast.mock.calls)).not.toContain('Pal-Secret');
  });

  it('au canapé : rien à copier, le mot de passe derrière « Afficher »', async () => {
    lister.mockResolvedValue(ok([PALWORLD]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(screen.queryByRole('button', { name: /Copier/ })).toBeNull();
    expect(screen.getByRole('button', { name: '👁 Afficher' })).toBeTruthy();
    expect(document.querySelector('.serveur.canape')).not.toBeNull();
    // Le résumé des caractéristiques est atteint par la croix (focalisable).
    cleanup();
    lister.mockResolvedValue(ok([serveur()]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(document.querySelector('summary')?.getAttribute('tabindex')).toBe('0');
  });

  it('hors ligne : la dernière liste avec son heure ; sans cache : indisponible', async () => {
    lister.mockResolvedValue({ etat: 'hors_ligne', vue_le: Math.floor(Date.now() / 1000) - 600, serveurs: [serveur()] });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toMatch(/📴 Firehouse ne répond pas : état vu à \d\d:\d\d\./);
    expect(texte()).toContain('Hikari no Sekai');
    cleanup();
    lister.mockResolvedValue({ etat: 'injoignable', vue_le: null, serveurs: [] });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('Pas de connexion : l’état des serveurs n’est pas disponible pour l’instant.');
  });

  it('une relecture ratée garde les cartes (« État d’il y a N min ») ; un 401 est dit une fois et arrête les relevés', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([PALWORLD]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(1);
    // Firehouse ne répond plus : les cartes restent (avec le mot de passe de la lecture d'avant), marquées.
    lister.mockResolvedValueOnce({ etat: 'hors_ligne', vue_le: 1, serveurs: [] });
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).toContain('Palworld');
    expect(texte()).toMatch(/⚠ État d’il y a \d+ min\./);
    // Échec : 120 s avant le suivant (doublement).
    lister.mockRejectedValue({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    await vi.advanceTimersByTimeAsync(119_000);
    expect(lister).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(1_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast.mock.calls[0][0]).toContain('refuse le jeton');
    await vi.advanceTimersByTimeAsync(30 * 60_000);
    expect(lister).toHaveBeenCalledTimes(3);
    expect(toast).toHaveBeenCalledTimes(1);
  });

  it('rien pendant une partie ; 20 s pendant un démarrage', async () => {
    vi.useFakeTimers();
    partie.enJeu = 7;
    lister.mockResolvedValue(ok([serveur({ statut: 'demarre' })]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(5 * 60_000);
    expect(lister).not.toHaveBeenCalled();
    expect(texte()).toContain('Lecture des serveurs…');
    partie.enJeu = null;
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(1);
    expect(texte()).toContain('Il démarre…');
    await vi.advanceTimersByTimeAsync(20_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
  });

  it('un état ancien n’est jamais en vert ni « depuis » ; hors ligne, le mot de passe est annoncé sans être montré', async () => {
    const vue = Math.floor(Date.now() / 1000) - 600;
    lister.mockResolvedValue({
      etat: 'hors_ligne',
      vue_le: vue,
      serveurs: [serveur(), { ...PALWORLD, mot_de_passe: null }],
    });
    render(ListeServeurs);
    await attendre();
    const tag = document.querySelector('.serveur .tag')!;
    expect(tag.classList.contains('ok')).toBe(false);
    expect(tag.textContent).toMatch(/^Allumé \(vu à \d\d:\d\d\)$/);
    expect(texte()).not.toContain('depuis');
    expect(texte()).toContain('Mot de passe : visible quand Firehouse répond');
    expect(screen.queryByRole('button', { name: '👁 Afficher' })).toBeNull();
    // En ligne, la même carte : en vert, « depuis ».
    cleanup();
    lister.mockResolvedValue(ok([serveur()]));
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('.serveur .tag')!.classList.contains('ok')).toBe(true);
    expect(texte()).toContain('depuis 2 h');
  });

  it('si aucune copie ne marche : le mot de passe est montré et sélectionné, pour le copier à la main', async () => {
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: async () => Promise.reject(new Error('refus')) }, configurable: true });
    Object.defineProperty(document, 'execCommand', { value: () => false, configurable: true });
    lister.mockResolvedValue(ok([PALWORLD]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).not.toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier' }));
    await attendre();
    expect(texte()).toContain('Pal-Secret-42');
    expect(getSelection()?.toString()).toBe('Pal-Secret-42');
    expect(toast).toHaveBeenCalledWith('⚠ Copie impossible : sélectionne le texte et copie-le à la main.', 'alerte');
    expect(JSON.stringify(toast.mock.calls)).not.toContain('Pal-Secret');
  });

  it('au canapé, chaque carte est atteinte par la croix ; au bureau, non', async () => {
    lister.mockResolvedValue(ok([serveur({ caracteristiques: [], adresse: null })]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(document.querySelector('article.serveur')?.getAttribute('tabindex')).toBe('0');
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('article.serveur')?.hasAttribute('tabindex')).toBe(false);
  });

  it('un 401 sans carte à l’écran : le motif dans la page, sans toast, même après un aller-retour', async () => {
    lister.mockRejectedValue({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('Firehouse refuse le jeton de ce profil.');
    expect(toast).not.toHaveBeenCalled();
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(toast).not.toHaveBeenCalled();
  });

  it('un profil ou un jeton changé pendant la lecture : plus rien de ce qui était montré', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([PALWORLD]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(texte()).toContain('Palworld');
    lister.mockRejectedValueOnce({ sorte: 'perimee', motif: 'changé' });
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(texte()).not.toContain('Palworld');
    expect(toast).not.toHaveBeenCalled();
  });

  it('un 404 dit que Firehouse ne propose pas encore de serveurs', async () => {
    lister.mockRejectedValue({ sorte: 'introuvable', motif: 'Firehouse ne propose pas encore de serveurs.' });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('Firehouse ne propose pas encore de serveurs.');
    expect(toast).not.toHaveBeenCalled();
  });
});
