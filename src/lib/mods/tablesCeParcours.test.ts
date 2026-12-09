// 🧰 Tables Cheat Engine de Firehouse (contrat 1.68, étape 1 du lot, 09/12) : poser une table (accord avec la taille,
// jamais sans lui) et l'ouvrir (question en français pour une table à script, puis le branchement habituel). Fenêtres
// maison seulement ; la vraie réponse de Firehouse pour Kingdom Come: Deliverance (relevé du 08/12).
import { beforeEach, describe, expect, it, vi } from 'vitest';
import kcd from '../../../src-tauri/fixtures/tables168/triche-recherche-kcd.json';
import type { TableCeServie, TablePoseeCe } from '$lib/api';
import { estTableServie, type TableServieComplete } from './tableCe';

const f = vi.hoisted(() => ({
  journal: [] as string[],
  oui: [] as boolean[],
  questions: [] as { titre: string; o: Record<string, unknown> }[],
  dits: [] as string[],
  toasts: [] as [string, string | undefined][],
  poser: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ cle: 'ce_1', revision: 1, nom: 'ce_1-r1-KingdomCome.CT', taille: 92390, script: false, ce_min: '7.5', intacte: true })),
  outils: vi.fn(async () => {}),
  lancer: vi.fn(async (..._a: unknown[]): Promise<string> => 'branche'),
}));

vi.mock('$lib/api', () => ({
  taille: (n: number) => `${Math.round(n / 1024)} Ko`,
  api: {
    cheatengineTablePoser: (...a: unknown[]) => {
      f.journal.push('poser');
      return f.poser(...a);
    },
    cheatengineRisque: async () => {
      f.journal.push('risque');
      return { anti_triche: null, en_ligne: null, inconnu: false };
    },
    cheatengineAbriAvant: async () => {
      f.journal.push('abri');
      return true;
    },
    cheatengineLancer: (...a: unknown[]) => {
      f.journal.push('lancer');
      return f.lancer(...a);
    },
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: async (titre: string, o: Record<string, unknown>) => {
    f.journal.push(`question ${titre}`);
    f.questions.push({ titre, o });
    return f.oui.shift() ?? true;
  },
  informer: async (titre: string, message: string) => {
    f.journal.push(`dit ${titre}`);
    f.dits.push(message);
  },
  toast: (m: string, type?: string) => {
    f.toasts.push([m, type]);
    return 1;
  },
}));
vi.mock('$lib/emulateurs/outils.svelte', () => ({
  proposerOutils: () => {
    f.journal.push('outils');
    return f.outils();
  },
}));
vi.mock('$lib/parties/abriAvant', () => ({
  avecAbriAvant: async (_id: number, _op: string, faire: () => Promise<unknown>) => faire(),
}));

const { poserTable, ouvrirTable } = await import('./cheatengine');

const table = (): TableServieComplete => {
  const t = structuredClone((kcd.cheat_engine as TableCeServie[])[0]);
  if (!estTableServie(t)) throw new Error('table servie attendue');
  return t;
};
const posee: TablePoseeCe = { cle: 'ce_1', revision: 1, nom: 'ce_1-r1-KingdomCome.CT', taille: 92390, script: false, ce_min: '7.5', intacte: true };
const CE = 'C:/CE/cheatengine.exe';

beforeEach(() => {
  f.journal = [];
  f.oui = [];
  f.questions = [];
  f.dits = [];
  f.toasts = [];
  f.poser.mockClear();
  f.outils.mockClear();
  f.lancer.mockReset().mockResolvedValue('branche');
});

describe('⬇ Poser une table', () => {
  it('l’accord d’abord, avec la taille ; oui : le cœur pose la table (clé, révision) et c’est dit', async () => {
    expect(await poserTable(42, table())).toEqual(posee);
    expect(f.journal).toEqual(['question ⬇ Poser cette table ?', 'poser']);
    expect(f.questions[0].o.message).toContain('« Kingdom Come: Deliverance — table » (90 Ko)');
    expect(f.questions[0].o.libelleValider).toBe('⬇ Poser');
    expect(f.poser).toHaveBeenCalledWith(42, 'ce_1', 1);
    expect(f.toasts[0][0]).toContain('Table posée');
  });

  it('non : rien n’est téléchargé', async () => {
    f.oui = [false];
    expect(await poserTable(42, table())).toBeNull();
    expect(f.journal).toEqual(['question ⬇ Poser cette table ?']);
  });

  it('une version plus récente : dite, l’ancienne reste (jamais le mot « révision »)', async () => {
    await poserTable(42, { ...table(), revision: 2 }, true);
    expect(f.questions[0].titre).toBe('⬆ Poser la version plus récente ?');
    expect(f.questions[0].o.message).toContain('L’ancienne version de la table reste à côté');
    expect(JSON.stringify(f.questions[0])).not.toContain('révision');
    expect(f.poser).toHaveBeenCalledWith(42, 'ce_1', 2);
  });

  it('un refus du cœur (409…) : dit avec son texte, rien de plus', async () => {
    f.poser.mockRejectedValueOnce({ sorte: 'conflit', motif: 'Firehouse a vu que cette table a changé sur son disque depuis son dépôt.' });
    expect(await poserTable(42, table())).toBeNull();
    expect(f.toasts[0][1]).toBe('erreur');
  });
});

describe('🧰 Ouvrir une table dans Cheat Engine', () => {
  it('sans script (KCD) : aucune question de script, le branchement avec la table posée, sans le oui du script', async () => {
    expect(await ouvrirTable(42, true, CE, posee, table(), '7.7.0.10621', false)).toBe('branche');
    expect(f.journal).toEqual(['risque', 'abri', 'lancer']);
    expect(f.lancer).toHaveBeenCalledWith(CE, 'ce_1-r1-KingdomCome.CT', true, false, false);
  });

  it('une table à script : la question en français (danger, focus sur Annuler) ; oui : ouverte avec le oui passé au cœur', async () => {
    const t = table();
    t.securite = { ...t.securite!, lua_global: true, verdict: 'relue_admin', appels_sensibles: ['executer_programme'] };
    expect(await ouvrirTable(42, true, CE, posee, t, '7.7', false)).toBe('branche');
    expect(f.journal[0]).toBe('question 🧰 Une table avec un script');
    expect(f.questions[0].o).toMatchObject({ danger: true, focusAnnuler: true, libelleValider: '🧰 Ouvrir la table' });
    expect(f.questions[0].o.message).toContain('Il peut lancer un programme ; un administrateur l’a relu et accepté.');
    expect(f.lancer).toHaveBeenCalledWith(CE, 'ce_1-r1-KingdomCome.CT', true, false, true);
  });

  it('un script trouvé dans le fichier à la pose : la question, même si Firehouse dit « pas de script »', async () => {
    expect(await ouvrirTable(42, true, CE, { ...posee, script: true }, table(), '7.7', false)).toBe('branche');
    expect(f.journal[0]).toBe('question 🧰 Une table avec un script');
    expect(f.questions[0].o.message).toContain('ouvre-la seulement si tu as confiance');
    expect(f.lancer).toHaveBeenCalledWith(CE, 'ce_1-r1-KingdomCome.CT', true, false, true);
  });

  it('non à la question du script : rien ne s’ouvre (ni risque, ni abri)', async () => {
    const t = table();
    t.securite = { ...t.securite!, lua: true };
    f.oui = [false];
    expect(await ouvrirTable(42, true, CE, posee, t, '7.7', false)).toBeNull();
    expect(f.journal).toEqual(['question 🧰 Une table avec un script']);
  });

  it('une version plus ancienne posée, ou hors ligne : elle s’ouvre quand même (sa relecture notée à la pose)', async () => {
    // Firehouse sert la version 2 ; la 1 est posée et intacte : la relecture de la 2 ne vaut pas pour elle.
    const t2 = { ...table(), revision: 2 };
    t2.securite = { ...t2.securite!, lua: true };
    expect(await ouvrirTable(42, true, CE, posee, t2, '7.7', false)).toBe('branche');
    expect(f.journal).toEqual(['risque', 'abri', 'lancer']);
    // Hors ligne (rien de servi) : pareil.
    f.journal = [];
    expect(await ouvrirTable(42, true, CE, posee, null, '7.7', false)).toBe('branche');
    expect(f.journal).toEqual(['risque', 'abri', 'lancer']);
    // Hors ligne avec un script noté : la question.
    f.journal = [];
    f.oui = [false];
    expect(await ouvrirTable(42, true, CE, { ...posee, script: true }, null, '7.7', false)).toBeNull();
    expect(f.journal).toEqual(['question 🧰 Une table avec un script']);
  });

  it('un refus servi, une table abîmée : dits, rien ne s’ouvre', async () => {
    expect(await ouvrirTable(42, true, CE, posee, { ...table(), refus: 'anti_triche' }, '7.7', false)).toBeNull();
    expect(f.dits[0]).toBe('Firehouse ne sert pas cette table : ce jeu a un anti-triche.');
    expect(await ouvrirTable(42, true, CE, { ...posee, intacte: false }, table(), '7.7', false)).toBeNull();
    expect(f.dits[1]).toContain('pose-la de nouveau');
    expect(f.journal).not.toContain('lancer');
  });

  it('Cheat Engine trop ancien : dit, avec « 🧰 Mettre à jour les outils » ; oui : la fenêtre des outils, rien ne s’ouvre', async () => {
    const t = table();
    t.securite = { ...t.securite!, ce_min: '7.8' };
    expect(await ouvrirTable(42, true, CE, posee, t, '7.7.0.10621', false)).toBeNull();
    expect(f.questions[0]).toMatchObject({ titre: '🧰 Cheat Engine est trop ancien', o: { libelleValider: '🧰 Mettre à jour les outils' } });
    expect(f.journal).toEqual(['question 🧰 Cheat Engine est trop ancien', 'outils']);
    // Non : pas de fenêtre des outils. Hors ligne : le ce_min noté à la pose.
    f.journal = [];
    f.oui = [false];
    expect(await ouvrirTable(42, true, CE, { ...posee, ce_min: '7.8' }, null, '7.7', false)).toBeNull();
    expect(f.journal).toEqual(['question 🧰 Cheat Engine est trop ancien']);
  });
});
