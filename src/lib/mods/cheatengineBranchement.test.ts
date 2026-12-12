// 🧰 Lot « tables Cheat Engine » (07/12) : avant de brancher Cheat Engine sur le jeu, le même parcours que le trainer —
// le risque d'abord, puis les parties à l'abri (déclencheur « avant_cheatengine »), puis « Brancher quand même ? » quand
// aucune sauvegarde n'est trouvée (réponse retenue pour ce jeu). Rien sans le oui de la personne ; fenêtres maison.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { RisqueTriche } from '$lib/api';

const f = vi.hoisted(() => ({
  journal: [] as string[],
  risque: { anti_triche: null, en_ligne: null, inconnu: false } as RisqueTriche,
  abri: vi.fn(async (..._a: unknown[]): Promise<boolean> => true),
  /** `avecAbriAvant` annulé par la personne (fenêtre d'échec ▸ Annuler). */
  abriAnnule: false,
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  retenir: vi.fn(async (..._a: unknown[]): Promise<void> => {}),
  lancer: vi.fn(async (..._a: unknown[]): Promise<string> => 'branche'),
  fermer: vi.fn(async (): Promise<boolean> => true),
  toasts: [] as [string, string | undefined][],
}));

vi.mock('$lib/api', () => ({
  api: {
    cheatengineRisque: async () => {
      f.journal.push('risque');
      return f.risque;
    },
    cheatengineAbriAvant: (...a: unknown[]) => {
      f.journal.push('abri');
      return f.abri(...a);
    },
    cheatengineSansSauvegarde: async (id: number, oui: boolean) => {
      f.journal.push(`retenu sans sauvegarde ${oui}`);
      return f.retenir(id, oui);
    },
    cheatengineLancer: (...a: unknown[]) => {
      f.journal.push('lancer');
      return f.lancer(...a);
    },
    cheatengineFermer: () => {
      f.journal.push('fermer');
      return f.fermer();
    },
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (titre: string, o: { message?: string }) => {
    f.journal.push(`question ${titre}`);
    return f.confirmer(titre, o);
  },
  informer: async (titre: string) => {
    f.journal.push(`dit ${titre}`);
  },
  toast: (m: string, type?: string) => {
    f.toasts.push([m, type]);
    return 1;
  },
}));
vi.mock('$lib/parties/abriAvant', () => ({
  avecAbriAvant: async (_id: number, op: string, faire: () => Promise<unknown>, o: { jeuPc?: boolean } = {}) => {
    f.journal.push(`abri avant ${op}${o.jeuPc ? ' jeuPc' : ''}`);
    if (f.abriAnnule) return undefined;
    return faire();
  },
}));

const { preparerBranchement, brancherCheatEngine, brancherEnCours, messageBranchement, surEvenementCheatEngine, redemanderSansSauvegarde, accordCheatEngine, QUESTION_SANS_SAUVEGARDE } =
  await import('./cheatengine');

beforeEach(() => {
  f.journal = [];
  f.risque = { anti_triche: null, en_ligne: null, inconnu: false };
  f.abri.mockReset().mockResolvedValue(true);
  f.abriAnnule = false;
  f.confirmer.mockReset().mockResolvedValue(true);
  f.retenir.mockReset().mockResolvedValue(undefined);
  f.lancer.mockReset().mockResolvedValue('branche');
  f.fermer.mockReset().mockResolvedValue(true);
  f.toasts = [];
});

describe('Brancher Cheat Engine : les parties à l’abri d’abord', () => {
  it('un jeu PC sans risque : le risque, puis l’abri « avant_cheatengine », sans question', async () => {
    expect(await preparerBranchement(110, true)).toBe(false);
    expect(f.journal).toEqual(['risque', 'abri avant avant_cheatengine jeuPc', 'abri']);
  });

  it('un anti-triche (Seb, 09/12) : la question « Risque de bannissement » AVANT l’abri ; non : rien ne se lance', async () => {
    f.risque = { anti_triche: 'BattlEye', en_ligne: 'true', inconnu: false };
    expect(await preparerBranchement(110, true)).toBe(true);
    expect(f.journal).toEqual(['risque', 'question ⚠ Risque de bannissement', 'abri avant avant_cheatengine jeuPc', 'abri']);
    f.journal = [];
    f.confirmer.mockResolvedValueOnce(false);
    expect(await preparerBranchement(110, true)).toBeNull();
    expect(f.journal).toEqual(['risque', 'question ⚠ Risque de bannissement']);
  });

  it('un jeu en ligne : l’avertissement, puis l’abri ; l’accord est passé au cœur', async () => {
    f.risque = { anti_triche: null, en_ligne: 'true', inconnu: false };
    expect(await preparerBranchement(110, true)).toBe(true);
    expect(f.journal).toEqual(['risque', 'question ⚠ Risque de bannissement', 'abri avant avant_cheatengine jeuPc', 'abri']);
    // Non à l'avertissement : ni abri, ni branchement.
    f.journal = [];
    f.confirmer.mockResolvedValueOnce(false);
    expect(await preparerBranchement(110, true)).toBeNull();
    expect(f.journal).toEqual(['risque', 'question ⚠ Risque de bannissement']);
  });

  it('aucune sauvegarde trouvée : « Brancher quand même ? », la réponse retenue pour ce jeu', async () => {
    f.abri.mockResolvedValue(false);
    expect(await preparerBranchement(110, true)).toBe(false);
    expect(f.journal).toEqual(['risque', 'abri avant avant_cheatengine jeuPc', 'abri', 'question 🛟 Aucune sauvegarde à l’abri', 'retenu sans sauvegarde true']);
    // Revue 07/12 (U6) : focus sur Annuler (danger) ; la réponse retenue se dit, et comment la défaire (U4).
    expect(f.confirmer.mock.calls[0][1]).toMatchObject({ libelleValider: '🧰 Brancher quand même', danger: true });
    const message = (f.confirmer.mock.calls[0][1] as { message: string }).message;
    expect(message.startsWith(QUESTION_SANS_SAUVEGARDE)).toBe(true);
    expect(message).toContain('🛟 Me redemander pour les sauvegardes');
    // Non : rien ne se lance, rien n'est retenu.
    f.journal = [];
    f.confirmer.mockResolvedValueOnce(false);
    expect(await preparerBranchement(110, true)).toBeNull();
    expect(f.journal).not.toContain('retenu sans sauvegarde true');
  });

  it('l’abri annulé par la personne (fenêtre d’échec) : rien ne se lance', async () => {
    f.abriAnnule = true;
    expect(await preparerBranchement(110, true)).toBeNull();
    expect(f.journal).toEqual(['risque', 'abri avant avant_cheatengine jeuPc']);
  });

  it('un jeu d’émulateur : ses parties sont chez l’émulateur, pas d’abri ici', async () => {
    expect(await preparerBranchement(7, false)).toBe(false);
    expect(f.journal).toEqual(['risque']);
  });

  it('la réponse « quand même » qui ne peut pas être retenue : dit, et rien ne se lance (U4)', async () => {
    f.abri.mockResolvedValue(false);
    f.retenir.mockRejectedValueOnce({ code: 'disque', message: 'Disque plein.' });
    expect(await preparerBranchement(110, true)).toBeNull();
    expect(f.toasts).toHaveLength(1);
    expect(f.toasts[0][0]).toContain('n’a pas pu être retenue');
    expect(f.toasts[0][1]).toBe('erreur');
  });

  it('un seul libellé : « Brancher quand même » aussi après l’avertissement (U5)', async () => {
    f.risque = { anti_triche: null, en_ligne: 'true', inconnu: false };
    await accordCheatEngine(110);
    expect(f.confirmer.mock.calls[0][1]).toMatchObject({ libelleValider: '🧰 Brancher quand même', danger: true });
  });
});

describe('Après le lancement : ce qui est dit (U2, L5)', () => {
  it('branché : derrière le jeu, Alt+Tab au bureau ; au canapé, rien qui demande un clavier', () => {
    expect(messageBranchement('branche', false)).toEqual({
      texte: '🧰 Cheat Engine est branché, derrière le jeu (Alt+Tab pour l’ouvrir). Il se fermera avec lui.',
      type: 'neutre',
    });
    const canape = messageBranchement('branche', true);
    expect(canape).toEqual({
      texte: '🧰 Cheat Engine est branché, derrière le jeu. Il se fermera avec lui. Pour t’en servir, il faut l’écran du PC (souris et clavier).',
      type: 'neutre',
    });
    expect(canape.texte).not.toMatch(/Alt|Tab/);
    // « Branché » n'est dit QUE pour `branche` (jamais pour un Cheat Engine seulement ouvert ou pas branché).
    for (const autre of ['pas_branche', 'ouvert'] as const) {
      for (const c of [false, true]) expect(messageBranchement(autre, c).texte).not.toMatch(/est branché/);
    }
  });

  it('pas branché à temps : jamais « branché », une alerte', () => {
    const m = messageBranchement('pas_branche', false);
    expect(m.type).toBe('alerte');
    expect(m.texte).toContain('ne s’est pas branché');
    expect(messageBranchement('ouvert', false).texte).toContain('démarre');
  });
});

describe('Un seul branchement à la fois (U1)', () => {
  it('un second appui pendant « 🛟 Tes parties d’abord… » ne relance rien ; le menu sait qu’il est en route', async () => {
    let finir: (v: boolean) => void = () => {};
    f.abri.mockImplementationOnce(() => new Promise<boolean>((r) => (finir = r)));
    const premier = brancherCheatEngine(110, true, 'C:/CE/cheatengine.exe', false);
    await vi.waitFor(() => expect(f.journal).toContain('abri'));
    expect(brancherEnCours()).toBe(true);
    expect(await brancherCheatEngine(110, true, 'C:/CE/cheatengine.exe', false)).toBeNull();
    finir(true);
    expect(await premier).toBe('branche');
    expect(brancherEnCours()).toBe(false);
    expect(f.journal.filter((j) => j === 'lancer')).toHaveLength(1);
    expect(f.toasts.map((t) => t[0])).toEqual(['🧰 Cheat Engine est branché, derrière le jeu (Alt+Tab pour l’ouvrir). Il se fermera avec lui.']);
  });

  it('un refus du cœur : dit, et la garde est rendue', async () => {
    f.lancer.mockRejectedValueOnce({ code: 'refus', message: 'La partie a changé.' });
    expect(await brancherCheatEngine(110, true, 'C:/CE/cheatengine.exe', true)).toBeNull();
    expect(f.toasts[0][1]).toBe('erreur');
    expect(brancherEnCours()).toBe(false);
  });

  it('rien de lancé si la personne dit non', async () => {
    f.risque = { anti_triche: null, en_ligne: 'true', inconnu: false };
    f.confirmer.mockResolvedValueOnce(false);
    expect(await brancherCheatEngine(110, true, 'C:/CE/cheatengine.exe', false)).toBeNull();
    expect(f.journal).not.toContain('lancer');
  });
});

describe('Cheat Engine resté ouvert (U3, L3)', () => {
  it('une fenêtre maison avec « Fermer Cheat Engine » (focus sur Annuler), qui passe par le cœur', async () => {
    await surEvenementCheatEngine({ etat: 'reste_ouvert', message: 'Cheat Engine est resté ouvert.' });
    expect(f.confirmer.mock.calls[0][0]).toBe('🧰 Cheat Engine est resté ouvert');
    expect(f.confirmer.mock.calls[0][1]).toMatchObject({ message: 'Cheat Engine est resté ouvert.', libelleValider: '🧰 Fermer Cheat Engine', danger: true });
    expect(f.journal).toContain('fermer');
    expect(f.toasts[0][0]).toContain('fermé');
  });

  it('Annuler : rien n’est fermé ; toujours ouvert : dit ; un autre événement : rien', async () => {
    f.confirmer.mockResolvedValueOnce(false);
    await surEvenementCheatEngine({ etat: 'reste_ouvert', message: null });
    expect(f.journal).not.toContain('fermer');
    f.fermer.mockResolvedValueOnce(false);
    await surEvenementCheatEngine({ etat: 'reste_ouvert', message: null });
    expect(f.toasts[0]).toEqual(['🧰 Cheat Engine ne s’est pas fermé : ferme-le depuis sa fenêtre.', 'alerte']);
    f.confirmer.mockClear();
    await surEvenementCheatEngine({ etat: 'autre', message: 'x' });
    expect(f.confirmer).not.toHaveBeenCalled();
  });
});

describe('« 🛟 Me redemander pour les sauvegardes » (U4)', () => {
  it('oublie la réponse retenue, et le dit', async () => {
    expect(await redemanderSansSauvegarde(110)).toBe(true);
    expect(f.journal).toEqual(['retenu sans sauvegarde false']);
    expect(f.toasts[0][0]).toContain('reposée');
    f.retenir.mockRejectedValueOnce({ code: 'disque', message: 'x' });
    expect(await redemanderSansSauvegarde(110)).toBe(false);
    expect(f.toasts[1][1]).toBe('erreur');
  });
});
