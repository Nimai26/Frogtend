// 🕹 La liste des serveurs (contrat 1.56, SV1) : les cartes selon les données (noms seulement s'ils sont servis), le mot
// de passe masqué puis affiché, la copie, le hors-ligne, la relecture qui garde les données, le 401 qui arrête tout, et
// aucun relevé pendant une partie. SV2 : les boutons selon les données, l'envoi (« ⏳ Envoi… », double appui), le toast
// puis la relecture, le motif du refus, le résultat inconnu, le 401, le focus rendu, la vue détruite pendant l'envoi.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureServeurs, ResultatDemande, ResultatGeste, Serveur } from './serveurs';

const { lister, toast, partie, demanderSv, gesteSv, demanderFenetre, choisirFenetre, etat } = vi.hoisted(() => ({
  lister: vi.fn<() => Promise<LectureServeurs>>(),
  toast: vi.fn(),
  partie: { enJeu: null as number | null },
  demanderSv: vi.fn<(profil: string, cle: string) => Promise<ResultatDemande>>(),
  gesteSv: vi.fn<(profil: string, id: number, geste: string, motif: string | null) => Promise<ResultatGeste>>(),
  demanderFenetre: vi.fn<(titre: string, o?: unknown) => Promise<string | null>>(),
  choisirFenetre: vi.fn<(titre: string, options: { valeur: unknown; libelle: string }[], message?: string) => Promise<unknown>>(),
  etat: { profilOuvert: { id: 'p1' } as { id: string } | null },
}));
vi.mock('$lib/api', () => ({
  api: {
    serveursLister: () => lister(),
    serveurDemander: (p: string, c: string) => demanderSv(p, c),
    serveurDemandeGeste: (p: string, i: number, g: string, m: string | null = null) => gesteSv(p, i, g, m),
  },
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  toast: (...a: unknown[]) => toast(...a),
  demander: (t: string, o?: unknown) => demanderFenetre(t, o),
  choisir: (t: string, o: { valeur: unknown; libelle: string }[], m?: string) => choisirFenetre(t, o, m),
}));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ partie }));
vi.mock('$lib/etat.svelte', () => ({ etat }));
// jsdom n'a pas `scrollIntoView` : la sélection manette se réduit ici au focus (et sa marque).
vi.mock('$lib/taodbox/manette.svelte', () => ({
  selectionner: (e: HTMLElement) => {
    e.setAttribute('data-choisi', '');
    e.focus();
  },
}));

import ListeServeurs from './ListeServeurs.svelte';

const serveur = (x: Partial<Serveur> = {}): Serveur => ({
  cle: 'minecraft-hikari',
  nom: 'Hikari no Sekai',
  jeu: 'minecraft',
  jeu_nom: 'Minecraft',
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
  jeu: 'palworld',
  jeu_nom: 'Palworld',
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
  demanderSv.mockReset();
  gesteSv.mockReset();
  demanderFenetre.mockReset();
  choisirFenetre.mockReset();
  partie.enJeu = null;
  etat.profilOuvert = { id: 'p1' };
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

  it('au canapé, chaque carte est atteinte par la croix ; au bureau, non (focalisable seulement par le code)', async () => {
    lister.mockResolvedValue(ok([serveur({ caracteristiques: [], adresse: null })]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(document.querySelector('article.serveur')?.getAttribute('tabindex')).toBe('0');
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('article.serveur')?.getAttribute('tabindex')).toBe('-1');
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

describe('SV2 : demander, valider, refuser, annuler', () => {
  const droits = (demander: boolean, valider: boolean) => ({ voir: true, demander, valider, piloter: false });
  /** Palworld éteint, rien en attente, vu par un mineur. */
  const ETEINT = { ...PALWORLD, demande: null, droits: droits(true, false) };
  const MIENNE = { ...ETEINT, demande: { id: 1, cree_le: null, mienne: true, demandeur: null } };
  const D_AUTRE = { ...ETEINT, demande: { id: 1, cree_le: null, mienne: false, demandeur: 'zoe' }, droits: droits(true, true) };
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  /** Une promesse qu'on résout quand on veut. */
  function enAttente<T>() {
    let resoudre!: (v: T) => void;
    let rejeter!: (e: unknown) => void;
    const p = new Promise<T>((r, j) => {
      resoudre = r;
      rejeter = j;
    });
    return { p, resoudre, rejeter };
  }

  it('demander : « ⏳ Envoi… » sans double envoi, le toast, la liste relue, et le focus sur le bouton qui remplace', async () => {
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    const b = bouton('▶ Demander à l’allumer')!;
    expect(b.classList.contains('primary')).toBe(true);
    b.focus();
    const envoi = enAttente<ResultatDemande>();
    demanderSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(b);
    await attendre();
    expect(b.textContent?.trim()).toBe('⏳ Envoi…');
    expect(b.getAttribute('aria-busy')).toBe('true');
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(b.hasAttribute('disabled')).toBe(false);
    await fireEvent.click(b);
    expect(demanderSv).toHaveBeenCalledTimes(1);
    expect(demanderSv).toHaveBeenCalledWith('p1', 'palworld');
    // La réponse ; la relecture montre la demande : « Annuler ma demande » prend le focus.
    lister.mockResolvedValueOnce(ok([MIENNE]));
    envoi.resoudre({ demarre: false, demande: 1, deja: false, motif: 'demande envoyée' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Demande envoyée : elle doit être acceptée avant que le serveur s’allume.', 'ok');
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).toContain('⏳ Tu as demandé le démarrage');
    const annuler = bouton('Annuler ma demande')!;
    expect(annuler.classList.contains('primary')).toBe(false);
    expect(document.activeElement).toBe(annuler);
  });

  it('un 2e appui entre la réponse et la liste relue ne renvoie rien', async () => {
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    demanderSv.mockResolvedValue({ demarre: false, demande: 1, deja: false, motif: null });
    const relecture = enAttente<LectureServeurs>();
    lister.mockReturnValueOnce(relecture.p);
    const b = bouton('▶ Demander à l’allumer')!;
    await fireEvent.click(b);
    await attendre();
    // La réponse est là, la liste pas encore : le bouton montre l'état d'avant, toujours gardé.
    expect(demanderSv).toHaveBeenCalledTimes(1);
    expect(lister).toHaveBeenCalledTimes(2);
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    await attendre();
    expect(demanderSv).toHaveBeenCalledTimes(1);
    relecture.resoudre(ok([MIENNE]));
    await attendre();
    expect(bouton('Annuler ma demande')?.hasAttribute('aria-disabled')).toBe(false);
  });

  it('la garde ne tient jamais plus de 15 s si la relecture traîne', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    demanderSv.mockResolvedValue({ demarre: false, demande: 1, deja: false, motif: null });
    lister.mockReturnValueOnce(new Promise(() => {}));
    const b = bouton('▶ Demander à l’allumer')!;
    await fireEvent.click(b);
    await vi.advanceTimersByTimeAsync(14_000);
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await vi.advanceTimersByTimeAsync(1_500);
    await attendre();
    expect(b.hasAttribute('aria-disabled')).toBe(false);
    expect(b.textContent?.trim()).toBe('▶ Demander à l’allumer');
  });

  it('le profil changé pendant la fenêtre du motif : rien ne part', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    const fenetre = enAttente<string | null>();
    demanderFenetre.mockReturnValueOnce(fenetre.p);
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    // Un autre profil a lu la liste entre-temps.
    etat.profilOuvert = { id: 'p2' };
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    fenetre.resoudre('pas ce soir');
    await attendre();
    expect(gesteSv).not.toHaveBeenCalled();
  });

  it('annuler : « Demande annulée » ; le bouton disparu, le focus va sur la carte', async () => {
    lister.mockResolvedValueOnce(ok([MIENNE]));
    render(ListeServeurs);
    await attendre();
    gesteSv.mockResolvedValueOnce({ etat: null });
    lister.mockResolvedValueOnce(ok([{ ...ETEINT, droits: droits(false, false) }]));
    bouton('Annuler ma demande')!.focus();
    await fireEvent.click(bouton('Annuler ma demande')!);
    await attendre();
    expect(gesteSv).toHaveBeenCalledWith('p1', 1, 'annuler', null);
    expect(toast).toHaveBeenCalledWith('Demande annulée', 'neutre');
    expect(document.querySelectorAll('.actions button').length).toBe(0);
    expect(document.activeElement).toBe(document.querySelector('article.serveur'));
  });

  it('un valideur : « Accepter et allumer » puis « Refuser » ; accepter force le relevé de 20 s', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(texte()).toContain('⏳ Démarrage demandé par zoe');
    expect([...document.querySelectorAll('.actions button')].map((b) => b.textContent?.trim())).toEqual(['✅ Accepter et allumer', '✖ Refuser']);
    gesteSv.mockResolvedValueOnce({ etat: 'demarree' });
    await fireEvent.click(bouton('✅ Accepter et allumer')!);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(gesteSv).toHaveBeenCalledWith('p1', 1, 'valider', null);
    expect(toast).toHaveBeenCalledWith('✅ Le serveur s’allume (environ une minute)', 'ok');
    expect(lister).toHaveBeenCalledTimes(2);
    // Aucun statut « demarre » dans la liste relue, mais le relevé rapide est forcé : 20 s.
    await vi.advanceTimersByTimeAsync(20_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
  });

  it('refuser au bureau : annuler la fenêtre ne refuse pas ; vide = sans motif ; un motif est coupé à 300', async () => {
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs);
    await attendre();
    demanderFenetre.mockResolvedValueOnce(null);
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(demanderFenetre).toHaveBeenCalledWith('✖ Refuser la demande', {
      message: 'Un mot pour expliquer (facultatif, 300 caractères au plus) : il sera montré à la personne qui a demandé.',
      libelleValider: 'Refuser',
      longueurMax: 300,
    });
    expect(gesteSv).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(bouton('✖ Refuser'));
    demanderFenetre.mockResolvedValueOnce('');
    gesteSv.mockResolvedValue({ etat: 'refusee' });
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(gesteSv).toHaveBeenLastCalledWith('p1', 1, 'refuser', null);
    expect(toast).toHaveBeenCalledWith('Demande refusée', 'neutre');
    demanderFenetre.mockResolvedValueOnce('x'.repeat(400));
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(gesteSv).toHaveBeenLastCalledWith('p1', 1, 'refuser', 'x'.repeat(300));
  });

  it('refuser au canapé : des motifs tout faits, et « Ne pas refuser »', async () => {
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs, { canape: true });
    await attendre();
    choisirFenetre.mockResolvedValueOnce('Pas maintenant');
    gesteSv.mockResolvedValue({ etat: 'refusee' });
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(choisirFenetre.mock.calls[0][1].map((o) => o.libelle)).toEqual(['Ne pas refuser', 'Refuser sans motif', 'Pas maintenant', 'Il est trop tard']);
    expect(gesteSv).toHaveBeenCalledWith('p1', 1, 'refuser', 'Pas maintenant');
    expect(demanderFenetre).not.toHaveBeenCalled();
    choisirFenetre.mockResolvedValueOnce(null);
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(gesteSv).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(bouton('✖ Refuser'));
    expect(document.activeElement?.hasAttribute('data-choisi')).toBe(true);
  });

  it('un relevé ordinaire qui retire le bouton qui avait le focus : le focus reste dans la carte (manette)', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([D_AUTRE]));
    render(ListeServeurs, { canape: true });
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    bouton('✖ Refuser')!.focus();
    // Un autre valideur a déjà accepté : la demande a disparu.
    lister.mockResolvedValueOnce(ok([{ ...D_AUTRE, demande: null, statut: 'demarre', droits: droits(false, true) }]));
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(bouton('✖ Refuser')).toBeNull();
    expect(document.activeElement).toBe(document.querySelector('article.serveur'));
    expect(document.activeElement?.hasAttribute('data-choisi')).toBe(true);
  });

  it('un demandeur sans droit de valider : seulement la ligne, aucun bouton', async () => {
    lister.mockResolvedValue(ok([{ ...D_AUTRE, droits: droits(true, false) }]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('⏳ Démarrage demandé');
    expect(document.querySelectorAll('.actions button').length).toBe(0);
  });

  it('un résultat inconnu, un refus servi : dit, puis la liste relue ; jamais renvoyé', async () => {
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    demanderSv.mockRejectedValueOnce({ sorte: 'reseau', motif: 'Je ne sais pas si c’est parti : la liste est relue.' });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Je ne sais pas si c’est parti : la liste est relue.', 'alerte');
    expect(demanderSv).toHaveBeenCalledTimes(1);
    expect(lister).toHaveBeenCalledTimes(2);
    demanderSv.mockRejectedValueOnce({ sorte: 'refus', motif: 'le serveur tourne déjà' });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await attendre();
    expect(toast).toHaveBeenLastCalledWith('⚠ Le serveur tourne déjà', 'alerte');
    expect(lister).toHaveBeenCalledTimes(3);
  });

  it('un 401 sur une action : dit une fois, plus aucun relevé, plus aucun bouton', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    demanderSv.mockRejectedValueOnce({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast.mock.calls[0][0]).toContain('refuse le jeton');
    expect(bouton('▶ Demander à l’allumer')).toBeNull();
    await vi.advanceTimersByTimeAsync(30 * 60_000);
    expect(lister).toHaveBeenCalledTimes(1);
  });

  it('hors ligne : aucun bouton, la ligne « les boutons reviennent »', async () => {
    lister.mockResolvedValue({ etat: 'hors_ligne', vue_le: Math.floor(Date.now() / 1000) - 600, serveurs: [ETEINT] });
    render(ListeServeurs);
    await attendre();
    expect(document.querySelectorAll('.actions button').length).toBe(0);
    expect(texte()).toContain('Les boutons reviennent quand Firehouse répond.');
  });

  it('sans profil connu : aucun bouton', async () => {
    etat.profilOuvert = null;
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Demander à l’allumer')).toBeNull();
  });

  it('la vue détruite pendant l’envoi (B au canapé) : rien à l’arrivée de la réponse', async () => {
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs, { canape: true });
    await attendre();
    const envoi = enAttente<ResultatDemande>();
    demanderSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await attendre();
    cleanup();
    envoi.resoudre({ demarre: true, demande: null, deja: false, motif: 'démarrage lancé' });
    await attendre();
    expect(toast).not.toHaveBeenCalled();
    expect(lister).toHaveBeenCalledTimes(1);
  });

  it('une relecture déjà en cours : refaite juste après le geste', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    // Le relevé suivant (60 s) reste en route pendant le geste.
    const releve = enAttente<LectureServeurs>();
    lister.mockReturnValueOnce(releve.p);
    await vi.advanceTimersByTimeAsync(60_000);
    expect(lister).toHaveBeenCalledTimes(2);
    demanderSv.mockResolvedValueOnce({ demarre: false, demande: 1, deja: false, motif: null });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    lister.mockResolvedValueOnce(ok([MIENNE]));
    releve.resoudre(ok([ETEINT]));
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
    expect(texte()).toContain('⏳ Tu as demandé le démarrage');
  });

  it('le nom du jeu servi (bandeau) et la dernière demande refusée', async () => {
    lister.mockResolvedValue(
      ok([{ ...ETEINT, jeu_nom: 'Palworld (Steam)', derniere_demande: { id: 7, etat: 'refusee', motif: 'pas ce soir', traite_le: null } }]),
    );
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('.bandeau')?.textContent).toBe('Palworld (Steam)');
    expect(texte()).toContain('✖ Ta demande n’a pas été acceptée : pas ce soir');
  });
});
