// ZR2 (contrat 1.76, ✅ Seb 22/12) : l'entrée « 🔧 Réglages conseillés » du menu ⚙ Gérer le jeu — pour un jeu PC (pas
// émulé), au bureau ET au canapé (le menu Y du jeu), juste sous les options de lancement, lue dans la même attente bornée
// (2 s) ; et la fenêtre maison qu'elle ouvre : appliquer des réglages cochés = les parties à l'abri d'abord
// (`avant_reglage`) ; seulement des laissés de côté = appel direct, sans abri ; remettre comme avant = l'abri d'abord.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { JeuPc, PropositionReglage, ReglagesConseilles } from '$lib/api';

const f = vi.hoisted(() => ({
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  fenetre: vi.fn(async (..._a: unknown[]) => null),
  lireReglages: vi.fn(async (_id: number, _horsLigne?: boolean): Promise<ReglagesConseilles | null> => null),
  options: vi.fn(async (_id: number): Promise<unknown> => null),
  deCote: vi.fn(async (_id: number): Promise<unknown> => null),
  poser: vi.fn(async (..._a: unknown[]) => null),
  retirer: vi.fn(async (..._a: unknown[]) => null),
  abri: vi.fn(async (_id: number, _op: string, faire: () => Promise<unknown>, _o?: unknown) => faire()),
  canape: false,
}));
vi.mock('$lib/dialogues/fenetres.svelte', async (orig) => ({
  ...(await orig<object>()),
  choisir: (...a: unknown[]) => f.choisir(...a),
  reglagesConseilles: (...a: unknown[]) => f.fenetre(...a),
  toast: () => {},
}));
vi.mock('$app/navigation', () => ({ goto: async () => {} }));
vi.mock('$lib/taodbox/canape', async (orig) => ({ ...(await orig<object>()), auCanape: () => f.canape, seulementAuBureau: async () => f.canape }));
vi.mock('$lib/parties/abriAvant', async (orig) => ({
  ...(await orig<object>()),
  avecAbriAvant: (id: number, op: string, faire: () => Promise<unknown>, o?: unknown) => f.abri(id, op, faire, o),
}));
vi.mock('$lib/api', async (orig) => {
  const vrai = await orig<typeof import('$lib/api')>();
  const propres: Record<string, unknown> = {
    reglagesConseilles: (id: number, horsLigne?: boolean) => f.lireReglages(id, horsLigne),
    optionsLancementPropositions: (id: number) => f.options(id),
    reglagesConseillesMettreDeCote: (id: number) => f.deCote(id),
    reglagesConseillesPoser: (...a: unknown[]) => f.poser(...a),
    reglagesConseillesRetirer: (...a: unknown[]) => f.retirer(...a),
  };
  // Tout autre appel au cœur : une réponse vide.
  const api = new Proxy({} as Record<string, unknown>, { get: (_c, nom) => propres[nom as string] ?? (async () => null) });
  return { ...vrai, api };
});

import { gererJeu, oublierPropositionsMuettes, ouvrirReglagesConseilles } from './jeu.svelte';
import { tele } from './telechargements.svelte';

function jeu(id: number, x: Partial<JeuPc['installation'] & object> = {}): JeuPc {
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
    installation: { dossier: 'X', methode: { sorte: 'aucune' }, lanceur: { programme: 'jeu.exe', arguments: [], dossier: 'X' }, fichier_du_jeu: null, installe_le: '1', boutique: null, ...x },
    temps_jeu: 0,
    derniere_partie: null,
    recus: 0,
  };
}

const reglage = (cle: string, etat: PropositionReglage['etat'], x: Partial<PropositionReglage> = {}): PropositionReglage => ({
  cle_reglage: cle,
  titre_fr: cle,
  pourquoi_fr: '',
  effets_fr: [],
  conseille: true,
  verifie_sur: null,
  source_nom: 'PCGamingWiki',
  revision: 1,
  etat,
  motif: null,
  lignes: [],
  posee_le: null,
  auteur: null,
  de_moi: true,
  plus_servi: false,
  mise_a_jour: false,
  ...x,
});
const reglages = (p: PropositionReglage[], x: Partial<ReglagesConseilles> = {}): ReglagesConseilles => ({
  propositions: p,
  anti_triche: null,
  abime: false,
  bilan: null,
  injoignable: false,
  jeton_refuse: false,
  motif_injoignable: null,
  ...x,
});
const entree = () => (f.choisir.mock.calls.at(-1)![1] as { valeur: string; libelle: string; detail?: string }[]).find((o) => o.valeur === 'reglagesConseilles');
const valeurs = () => (f.choisir.mock.calls.at(-1)![1] as { valeur: string }[]).map((o) => o.valeur);

beforeEach(() => {
  for (const x of Object.values(f)) if (typeof x === 'function') x.mockClear();
  f.canape = false;
  oublierPropositionsMuettes();
  f.lireReglages.mockImplementation(async () => null);
  f.choisir.mockImplementation(async () => null);
  tele.jeux = { 1: jeu(1), 2: jeu(2, { lanceur: null, fichier_du_jeu: 'jeu.sfc' }) };
});

describe('⚙ Gérer le jeu ▸ 🔧 Réglages conseillés', () => {
  it('visible avec un réglage à proposer (« 1 conseillé »), absente sans rien de proposable, « ? » si la lecture échoue', async () => {
    f.lireReglages.mockImplementation(async () => reglages([reglage('a', 'a_proposer')]));
    await gererJeu(1);
    expect(entree()).toEqual({ valeur: 'reglagesConseilles', libelle: '🔧 Réglages conseillés', detail: '1 conseillé' });
    f.lireReglages.mockImplementation(async () => reglages([reglage('a', 'pas_pour_ta_copie')]));
    await gererJeu(1);
    expect(entree()).toBeUndefined();
    f.lireReglages.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'x' }));
    oublierPropositionsMuettes();
    await gererJeu(1);
    expect(entree()?.detail).toBe('?');
  });

  it('Firehouse muet : le cœur rend les réglages déjà appliqués ; la séance ne redemande plus Firehouse (`horsLigne`) ; pas de réponse à temps : relus sur ce PC', async () => {
    const appliques = reglages([reglage('a', 'posee', { plus_servi: true })], { injoignable: true });
    f.lireReglages.mockImplementation(async () => appliques);
    await gererJeu(1);
    expect(f.lireReglages.mock.calls.map((c) => c[1])).toEqual([undefined]);
    expect(entree()?.detail).toBe('1 appliqué');
    f.lireReglages.mockClear();
    await gererJeu(1);
    expect(f.lireReglages.mock.calls.map((c) => c[1])).toEqual([true]);
    expect(entree()?.detail).toBe('1 appliqué');
    // Hors ligne, aucun réglage appliqué : pas d'entrée (jamais « ? » sur chaque jeu PC).
    f.lireReglages.mockImplementation(async () => reglages([], { injoignable: true }));
    await gererJeu(1);
    expect(entree()).toBeUndefined();
    // La réponse ne vient pas (lecture qui échoue) : les réglages de ce PC seulement.
    oublierPropositionsMuettes();
    f.lireReglages.mockClear();
    f.lireReglages.mockImplementation(async (_id, horsLigne) => (horsLigne ? appliques : Promise.reject({ sorte: 'reseau', motif: 'x' })));
    await gererJeu(1);
    expect(f.lireReglages.mock.calls.map((c) => c[1])).toEqual([undefined, true]);
    expect(entree()?.detail).toBe('1 appliqué');
  });

  it('les options et les réglages sont bornés À PART : une réponse des réglages n’efface pas l’échec des options', async () => {
    f.options.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'x' }));
    f.lireReglages.mockImplementation(async () => reglages([reglage('a', 'a_proposer')]));
    await gererJeu(1);
    expect(f.options).toHaveBeenCalledTimes(1);
    await gererJeu(1);
    expect(f.options).toHaveBeenCalledTimes(1);
    expect(f.lireReglages).toHaveBeenCalledTimes(2);
  });

  it('juste sous les options de lancement quand elles sont là ; jamais pour un jeu émulé', async () => {
    f.lireReglages.mockImplementation(async () => reglages([reglage('a', 'posee')]));
    await gererJeu(1);
    expect(entree()?.detail).toBe('1 appliqué');
    const v = valeurs();
    const i = v.indexOf('reglagesConseilles');
    // Les options lues `null` (proxy) : leur entrée est là (« ? ») ; les réglages viennent juste dessous.
    expect(v[i - 1]).toBe('optionsLancement');
    await gererJeu(2);
    expect(entree()).toBeUndefined();
  });

  it('au canapé aussi (le menu Y du jeu), et la fenêtre le sait', async () => {
    f.canape = true;
    f.lireReglages.mockImplementation(async () => reglages([reglage('a', 'a_proposer')]));
    f.choisir.mockImplementation(async () => 'reglagesConseilles');
    await gererJeu(1);
    expect(entree()).toBeTruthy();
    expect(f.fenetre).toHaveBeenCalledTimes(1);
    expect((f.fenetre.mock.calls[0][1] as { canape: boolean }).canape).toBe(true);
  });
});

describe('la fenêtre des réglages conseillés', () => {
  type Options = {
    reglages: ReglagesConseilles | null;
    injoignable: boolean;
    titreJeu: string;
    poser: (p: [string, number][], c: string[]) => Promise<unknown>;
    retirer: (cle: string) => Promise<unknown>;
    relire: () => Promise<unknown>;
    mettreDeCote: () => Promise<unknown>;
  };

  it('s’ouvre avec les réglages relus ; Firehouse muet : injoignable, avec les réglages appliqués lus sur ce PC', async () => {
    f.lireReglages.mockImplementation(async () => reglages([reglage('a', 'a_proposer')]));
    await ouvrirReglagesConseilles(1);
    const [titre, o] = f.fenetre.mock.calls[0] as [string, Options];
    expect(titre).toBe('🔧 Réglages conseillés de « Jeu 1 »');
    expect(o.injoignable).toBe(false);
    expect(o.titreJeu).toBe('Jeu 1');
    const appliques = reglages([reglage('a', 'posee', { plus_servi: true })], { injoignable: true });
    f.lireReglages.mockImplementation(async (_id, horsLigne) => (horsLigne ? appliques : null));
    await ouvrirReglagesConseilles(1);
    expect((f.fenetre.mock.calls[1][1] as Options).injoignable).toBe(true);
    expect((f.fenetre.mock.calls[1][1] as Options).reglages).toEqual(appliques);
    // Même ce PC ne répond pas : la fenêtre s'ouvre quand même et le dit (« illisible », jamais « Firehouse ne répond pas »).
    f.lireReglages.mockImplementation(async () => null);
    await ouvrirReglagesConseilles(1);
    expect((f.fenetre.mock.calls[2][1] as Options).reglages).toBeNull();
    expect((f.fenetre.mock.calls[2][1] as Options).injoignable).toBe(false);
  });

  it('appliquer des cochés : les parties à l’abri d’abord (avant_reglage, jeu PC) ; seulement des laissés de côté : sans abri', async () => {
    await ouvrirReglagesConseilles(1);
    const o = f.fenetre.mock.calls[0][1] as Options;
    await o.poser(
      [
        ['a', 1],
        ['b', 1],
      ],
      ['a'],
    );
    expect(f.abri).toHaveBeenCalledTimes(1);
    expect(f.abri.mock.calls[0][0]).toBe(1);
    expect(f.abri.mock.calls[0][1]).toBe('avant_reglage');
    expect(f.abri.mock.calls[0][3]).toEqual({ jeuPc: true });
    expect(f.poser).toHaveBeenCalledWith(
      1,
      [
        ['a', 1],
        ['b', 1],
      ],
      ['a'],
    );
    await o.poser([['a', 1]], []);
    expect(f.abri).toHaveBeenCalledTimes(1);
    expect(f.poser).toHaveBeenLastCalledWith(1, [['a', 1]], []);
  });

  it('remettre comme avant : l’abri d’abord, pour CE réglage de CE jeu ; relire passe par le cœur', async () => {
    await ouvrirReglagesConseilles(1);
    const o = f.fenetre.mock.calls[0][1] as Options;
    await o.retirer('skyrim.sintrosequence');
    expect(f.abri.mock.calls[0][1]).toBe('avant_reglage');
    expect(f.retirer).toHaveBeenCalledWith(1, 'skyrim.sintrosequence');
    f.lireReglages.mockClear();
    f.lireReglages.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'x' }));
    expect(await o.relire()).toBeNull();
    expect(f.lireReglages.mock.calls).toEqual([
      [1, undefined],
      [1, true],
    ]);
    // Le fichier abîmé se met de côté par le cœur, pour CE jeu.
    await o.mettreDeCote();
    expect(f.deCote).toHaveBeenCalledWith(1);
  });
});
