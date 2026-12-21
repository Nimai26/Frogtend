// ZR1-d/e (✅ Seb 18/12) : l'entrée « ⌨ Options de lancement » du menu ⚙ Gérer le jeu — pour un jeu PC (pas émulé),
// au bureau ET au canapé (le menu Y du jeu), avec son détail (« aucune » ou les options), et la fenêtre maison qu'elle
// ouvre (anti-triche lu seulement quand on peut ajouter). Le profil : « 🧪 Mode avancé » éteint d'office.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { JeuPc, ListeOptionsLancement, PropositionLancement, PropositionsLancement, RisqueTriche } from '$lib/api';

const f = vi.hoisted(() => ({
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  fenetre: vi.fn(async (..._a: unknown[]) => null),
  toast: vi.fn(),
  lister: vi.fn(async (_id: number): Promise<ListeOptionsLancement | null> => null),
  antiTriche: vi.fn(async (_id: number): Promise<RisqueTriche | null> => null),
  retirer: vi.fn(async (..._a: unknown[]) => null),
  ajouter: vi.fn(async (..._a: unknown[]) => null),
  repartir: vi.fn(async (..._a: unknown[]) => null),
  propositions: vi.fn(async (_id: number): Promise<PropositionsLancement | null> => null),
  poser: vi.fn(async (..._a: unknown[]) => null),
  canape: false,
}));
vi.mock('$lib/dialogues/fenetres.svelte', async (orig) => ({
  ...(await orig<object>()),
  choisir: (...a: unknown[]) => f.choisir(...a),
  optionsLancement: (...a: unknown[]) => f.fenetre(...a),
  toast: (...a: unknown[]) => f.toast(...a),
}));
vi.mock('$app/navigation', () => ({ goto: async () => {} }));
vi.mock('$lib/taodbox/canape', async (orig) => ({ ...(await orig<object>()), auCanape: () => f.canape, seulementAuBureau: async () => f.canape }));
vi.mock('$lib/api', async (orig) => {
  const vrai = await orig<typeof import('$lib/api')>();
  const propres: Record<string, unknown> = {
    optionsLancement: (id: number) => f.lister(id),
    cheatengineRisque: (id: number) => f.antiTriche(id),
    optionsLancementRetirer: (...a: unknown[]) => f.retirer(...a),
    optionsLancementAjouter: (...a: unknown[]) => f.ajouter(...a),
    optionsLancementRepartir: (...a: unknown[]) => f.repartir(...a),
    optionsLancementPropositions: (id: number) => f.propositions(id),
    optionsLancementPoser: (...a: unknown[]) => f.poser(...a),
  };
  // Tout autre appel au cœur : une réponse vide.
  const api = new Proxy({} as Record<string, unknown>, { get: (_c, nom) => propres[nom as string] ?? (async () => null) });
  return { ...vrai, api };
});

import { direAvisOptions, gererJeu, oublierPropositionsMuettes, ouvrirOptionsLancement, redireAvisOptions } from './jeu.svelte';
import { tele } from './telechargements.svelte';
import { DEFAUTS_PROFIL, completer } from '$lib/reglages/reglages';

function jeu(id: number, x: Partial<JeuPc['installation'] & object> = {}, boutique: { source: string; cle: string } | null = null): JeuPc {
  return {
    id,
    version: 1,
    titre: `Jeu ${id}`,
    plateforme: 'Windows',
    dossier: 'X',
    etat: 'telecharge',
    total: 0,
    fichiers: [],
    message: null,
    ajoute_le: '1',
    ajoute_par: 'seb',
    installation: { dossier: 'X', methode: { sorte: 'aucune' }, lanceur: { programme: 'jeu.exe', arguments: [], dossier: 'X' }, fichier_du_jeu: null, installe_le: '1', boutique, ...x },
    temps_jeu: 0,
    derniere_partie: null,
    recus: 0,
  };
}
const liste = (x: Partial<ListeOptionsLancement> = {}): ListeOptionsLancement => ({ options: [], applicable: true, motif: null, mode_avance: false, abime: false, max: 8, longueur_max: 64, ...x });
const entree = () => (f.choisir.mock.calls.at(-1)![1] as { valeur: string; libelle: string; detail?: string }[]).find((o) => o.valeur === 'optionsLancement');

beforeEach(() => {
  for (const x of Object.values(f)) if (typeof x === 'function') x.mockClear();
  f.canape = false;
  oublierPropositionsMuettes();
  f.lister.mockImplementation(async () => null);
  f.propositions.mockImplementation(async () => null);
  f.antiTriche.mockImplementation(async () => null);
  f.choisir.mockImplementation(async () => null);
  tele.jeux = { 1: jeu(1), 2: jeu(2, { lanceur: null, fichier_du_jeu: 'jeu.sfc' }), 3: jeu(3, { lanceur: null }, { source: 'epic', cle: 'a' }) };
});

describe('⚙ Gérer le jeu ▸ ⌨ Options de lancement', () => {
  it('S1 : un jeu PC sans option, mode avancé éteint : PAS d’entrée ; allumé : l’entrée (« aucune ») ; avec des options : elles', async () => {
    f.lister.mockImplementation(async () => liste());
    await gererJeu(1);
    expect(entree()).toBeUndefined();
    f.lister.mockImplementation(async () => liste({ mode_avance: true }));
    await gererJeu(1);
    expect(entree()).toEqual({ valeur: 'optionsLancement', libelle: '⌨ Options de lancement', detail: 'aucune' });
    f.lister.mockImplementation(async () => liste({ options: [{ valeur: '-nomovies', origine: 'personne', auteur: 'Seb', de_moi: true, date: '1', valide: true }] }));
    await gererJeu(1);
    expect(entree()?.detail).toBe('-nomovies');
    // Le fichier abîmé : l'entrée, pour que chacun puisse le mettre de côté.
    f.lister.mockImplementation(async () => liste({ abime: true }));
    await gererJeu(1);
    expect(entree()?.detail).toBe('fichier abîmé');
  });

  it('S1 : la lecture des options échoue : l’entrée reste, avec « ? » (jamais « aucune »)', async () => {
    f.lister.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'x' }));
    await gererJeu(1);
    expect(entree()?.detail).toBe('?');
  });

  it('un jeu de boutique aussi (la fenêtre dira pourquoi elles ne s’appliquent pas) ; jamais un jeu émulé', async () => {
    f.lister.mockImplementation(async () => liste({ mode_avance: true, applicable: false, motif: 'Epic…' }));
    await gererJeu(3);
    expect(entree()).toBeTruthy();
    await gererJeu(2);
    expect(entree()).toBeUndefined();
  });

  it('au canapé aussi (le menu Y du jeu)', async () => {
    f.canape = true;
    f.lister.mockImplementation(async () => liste({ mode_avance: true }));
    await gererJeu(1);
    expect(entree()).toBeTruthy();
  });

  it('le choix ouvre la fenêtre maison ; l’anti-triche n’est lu que si l’on peut ajouter', async () => {
    f.choisir.mockImplementation(async () => 'optionsLancement');
    f.lister.mockImplementation(async () => liste({ options: [{ valeur: '-a', origine: 'personne', auteur: 'Seb', de_moi: true, date: '1', valide: true }] }));
    await gererJeu(1);
    expect(f.fenetre).toHaveBeenCalledTimes(1);
    const [titre, o] = f.fenetre.mock.calls[0] as [
      string,
      { liste: ListeOptionsLancement; antiTriche: string | null; canape: boolean; retirer: (v: string) => unknown; ajouter: (v: string) => unknown; repartir: () => unknown },
    ];
    expect(titre).toBe('⌨ Options de lancement de « Jeu 1 »');
    expect(o.canape).toBe(false);
    expect(o.antiTriche).toBeNull();
    expect(f.antiTriche).not.toHaveBeenCalled();
    // Retirer et ajouter passent par le cœur, pour CE jeu.
    await o.retirer('-a');
    await o.ajouter('-b');
    await o.repartir();
    expect(f.retirer).toHaveBeenCalledWith(1, '-a');
    expect(f.ajouter).toHaveBeenCalledWith(1, '-b');
    expect(f.repartir).toHaveBeenCalledWith(1);
  });

  it('mode avancé allumé : l’anti-triche du jeu est dit avant d’ajouter ; au canapé, la fenêtre le sait', async () => {
    f.canape = true;
    f.lister.mockImplementation(async () => liste({ mode_avance: true }));
    f.antiTriche.mockImplementation(async () => ({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false }));
    await ouvrirOptionsLancement(1);
    const o = f.fenetre.mock.calls[0][1] as { antiTriche: string | null; canape: boolean };
    expect(o.antiTriche).toContain('(BattlEye)');
    expect(o.canape).toBe(true);
    // L2 : le risque illisible est dit aussi (sans bloquer).
    f.antiTriche.mockImplementation(async () => Promise.reject(new Error('x')));
    await ouvrirOptionsLancement(1);
    expect((f.fenetre.mock.calls[1][1] as { antiTriche: string }).antiTriche).toContain('n’a pas pu vérifier');
  });

  it('U3 : l’avis après ▶ Jouer est un toast court « erreur », redit une fois au retour de la partie', () => {
    direAvisOptions(1, 'options_non_appliquees');
    expect(f.toast).toHaveBeenLastCalledWith('⌨ « Jeu 1 » lancé sans ses options de lancement (voir ⚙ Gérer le jeu)', 'erreur');
    direAvisOptions(1, 'options_non_appliquees');
    direAvisOptions(1, 'galaxy');
    expect(f.toast).toHaveBeenCalledTimes(2);
    f.toast.mockClear();
    redireAvisOptions(1);
    expect(f.toast.mock.calls).toEqual([['⌨ « Jeu 1 » lancé sans ses options de lancement (voir ⚙ Gérer le jeu)', 'erreur']]);
    redireAvisOptions(1);
    expect(f.toast).toHaveBeenCalledTimes(1);
    f.canape = true;
    direAvisOptions(1, 'options_fichier_abime');
    expect(f.toast).toHaveBeenLastCalledWith('⌨ Fichier des options abîmé : « Jeu 1 » lancé sans elles (voir Ⓨ ▸ ⚙)', 'erreur');
  });

  it('la liste illisible : un refus dit, pas de fenêtre', async () => {
    f.lister.mockImplementation(async () => Promise.reject({ sorte: 'introuvable', motif: 'Ce jeu n’est pas sur ce PC.' }));
    await ouvrirOptionsLancement(1);
    expect(f.fenetre).not.toHaveBeenCalled();
    expect(f.toast).toHaveBeenCalledWith('Refusé : Ce jeu n’est pas sur ce PC.', 'erreur');
  });
});

describe('🧪 Mode avancé du profil', () => {
  it('éteint d’office, gardé quand il est allumé', () => {
    expect(DEFAUTS_PROFIL.avance.actif).toBe(false);
    expect(completer(DEFAUTS_PROFIL, {}).avance.actif).toBe(false);
    expect(completer(DEFAUTS_PROFIL, { avance: { actif: true } }).avance.actif).toBe(true);
    expect(completer(DEFAUTS_PROFIL, { avance: { actif: 'oui' } }).avance.actif).toBe(false);
  });
});

// ZR1-f1 (✅ Seb 21/12) : l'entrée et la fenêtre avec les options PROPOSÉES par Firehouse (AoE IV, relevé réel du 21/12).
const nomovies = (x: Partial<PropositionLancement> = {}): PropositionLancement => ({
  argument: '-nomovies',
  titre_fr: "Passer les vidéos d'introduction",
  pourquoi_fr: 'Le jeu démarre directement sans les vidéos d’intro.',
  effets_fr: [],
  conseille: true,
  boutiques: [],
  version_jeu_min: null,
  version_jeu_max: null,
  source_nom: 'pcgamingwiki',
  source_url: 'https://www.pcgamingwiki.com/wiki/Age_of_Empires_IV#Skip_intro_video',
  revision: 1,
  etat: 'a_proposer',
  motif: null,
  posee_le: null,
  ...x,
});

describe('ZR1-f1 : ⌨ Options de lancement avec les propositions de Firehouse', () => {
  it('l’entrée apparaît AUSSI s’il y a une proposition applicable, avec « 1 proposée » ; Epic (pas pour ta copie) : rien de plus', async () => {
    f.lister.mockImplementation(async () => liste());
    f.propositions.mockImplementation(async () => ({ propositions: [nomovies()], phrase: null, version: null }));
    await gererJeu(1);
    expect(entree()).toEqual({ valeur: 'optionsLancement', libelle: '⌨ Options de lancement', detail: '1 proposée' });
    expect(f.propositions).toHaveBeenCalledWith(1);
    f.propositions.mockImplementation(async () => ({ propositions: [nomovies({ etat: 'pas_pour_ta_copie', motif: 'Epic Games' })], phrase: 'Epic Games ne permet pas…', version: null }));
    await gererJeu(1);
    expect(entree()).toBeUndefined();
    // Firehouse injoignable : les règles d'avant.
    f.propositions.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'x' }));
    await gererJeu(1);
    expect(entree()).toBeUndefined();
  });

  it('la fenêtre reçoit les propositions, le titre du jeu, l’anti-triche POUR l’accord (même mode avancé éteint), et pose par le cœur pour CE jeu', async () => {
    f.lister.mockImplementation(async () => liste());
    f.propositions.mockImplementation(async () => ({ propositions: [nomovies()], phrase: null, version: null }));
    f.antiTriche.mockImplementation(async () => ({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false }));
    await ouvrirOptionsLancement(1);
    const o = f.fenetre.mock.calls[0][1] as {
      antiTriche: string | null;
      antiTricheAccord: string | null;
      titreJeu: string;
      propositions: PropositionsLancement;
      poser: (p: string[], c: string[]) => Promise<unknown>;
      relirePropositions: () => Promise<unknown>;
    };
    expect(o.titreJeu).toBe('Jeu 1');
    expect(o.propositions.propositions[0].argument).toBe('-nomovies');
    expect(o.antiTriche).toBeNull();
    expect(o.antiTricheAccord).toContain('BattlEye');
    await o.poser(['-nomovies'], ['-nomovies']);
    expect(f.poser).toHaveBeenCalledWith(1, ['-nomovies'], ['-nomovies']);
    await o.relirePropositions();
    expect(f.propositions).toHaveBeenCalledTimes(2);
    // Rien à proposer : l'anti-triche n'est pas lu (comme avant).
    f.fenetre.mockClear();
    f.antiTriche.mockClear();
    f.propositions.mockImplementation(async () => ({ propositions: [nomovies({ etat: 'posee' })], phrase: null, version: null }));
    await ouvrirOptionsLancement(1);
    expect(f.antiTriche).not.toHaveBeenCalled();
    expect((f.fenetre.mock.calls[0][1] as { propositionsInjoignables: boolean }).propositionsInjoignables).toBe(false);
  });

  it('relecture M5 : une réponse à temps annule la minuterie (rien ne traîne derrière)', async () => {
    vi.useFakeTimers();
    try {
      f.lister.mockImplementation(async () => liste());
      f.propositions.mockImplementation(async () => ({ propositions: [nomovies()], phrase: null, version: null }));
      await gererJeu(1);
      expect(vi.getTimerCount()).toBe(0);
    } finally {
      vi.useRealTimers();
    }
  });

  it('relecture I2/I3 : Firehouse muet, la fenêtre s’ouvre au bout de 2 s sans la section, et le sait', async () => {
    vi.useFakeTimers();
    try {
      f.lister.mockImplementation(async () => liste());
      f.propositions.mockImplementation(() => new Promise(() => {}));
      const ouverte = ouvrirOptionsLancement(1);
      await vi.advanceTimersByTimeAsync(1999);
      expect(f.fenetre).not.toHaveBeenCalled();
      await vi.advanceTimersByTimeAsync(1);
      await ouverte;
      const o = f.fenetre.mock.calls[0][1] as { propositions: unknown; propositionsInjoignables: boolean };
      expect(o.propositions).toBeNull();
      expect(o.propositionsInjoignables).toBe(true);
    } finally {
      vi.useRealTimers();
    }
  });

  it('relecture (délai de ⚙ Gérer) : un échec est retenu pour la séance ; la fenêtre, elle, relit, et une réponse efface la marque', async () => {
    vi.useFakeTimers();
    try {
      f.lister.mockImplementation(async () => liste());
      f.propositions.mockImplementation(() => new Promise(() => {}));
      const g = gererJeu(1);
      await vi.advanceTimersByTimeAsync(2000);
      await g;
      expect(f.propositions).toHaveBeenCalledTimes(1);
      // Deuxième ouverture : plus d'attente, Firehouse n'est pas redemandé.
      await gererJeu(1);
      expect(f.propositions).toHaveBeenCalledTimes(1);
      // Un autre jeu, lui, est demandé.
      tele.jeux[4] = jeu(4);
      f.propositions.mockImplementation(async () => null);
      await gererJeu(4);
      expect(f.propositions).toHaveBeenCalledTimes(2);
      // La fenêtre relit toujours ; sa réponse efface la marque : ⚙ Gérer redemande.
      f.propositions.mockImplementation(async () => ({ propositions: [nomovies()], phrase: null, version: null }));
      await ouvrirOptionsLancement(1);
      expect(f.propositions).toHaveBeenCalledTimes(3);
      await gererJeu(1);
      expect(f.propositions).toHaveBeenCalledTimes(4);
      expect(entree()?.detail).toBe('1 proposée');
    } finally {
      vi.useRealTimers();
    }
  });
});
