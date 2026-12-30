// 🧩 M2c : installer un mod de n'importe quel jeu PC servi par Firehouse — l'accord chiffré UNIQUE, les prérequis posés
// AVANT, les choix de l'installateur (TOUS les choix au rappel, jamais de révision avec de nouveaux choix), l'arrêt
// AVANT tout téléchargement, la compatibilité douteuse à accepter, le plan changé depuis l'accord.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PlanModPc, PreparationModPc } from '$lib/api';
import type { ReponseRappel } from '$lib/dialogues/fomod';

const f = vi.hoisted(() => ({
  preparer: vi.fn(),
  nomMod: vi.fn(async (..._a: unknown[]): Promise<string | null> => null),
  /** Lot LO : le lanceur de la boutique du jeu ouvert (`null` : fermé). */
  lanceur: vi.fn(async (..._a: unknown[]): Promise<string | null> => null),
  attente: vi.fn((..._a: unknown[]) => 1),
  obtenir: vi.fn(async (..._a: unknown[]) => {}),
  plan: vi.fn(),
  poser: vi.fn(),
  telecharger: vi.fn(),
  ordre: [] as string[],
  installes: vi.fn(async (..._a: unknown[]) => [] as unknown[]),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  fomod: vi.fn(),
  accordSteam: vi.fn(async (..._a: unknown[]): Promise<{ accepte: boolean; ligne: string | null; note?: string | null } | null> => ({ accepte: false, ligne: null })),
  copie: vi.fn(async (..._a: unknown[]) => true),
  abri: vi.fn(async (_id: number, _op: string, faire: () => Promise<unknown>) => {
    f.ordre.push('abri');
    return faire();
  }),
  journal: [] as string[],
  choisir: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'garder'),
  canape: false,
  /** MS3a : les accords COURTS ouverts (fenêtre « accord ») et les cases que la personne coche (par défaut : aucune). */
  accords: [] as { lignes: string[]; alertes?: string[]; focusAnnuler?: boolean; elements?: { valeur: unknown; libelle: string; detail?: string; coche: boolean | null }[]; detail?: string[] }[],
  cochesAccord: [] as number[],
}));
const simu = vi.hoisted(() => ({ jeux: {} as Record<number, unknown> }));

vi.mock('$lib/api', () => ({
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
  taille: (o: number) => `${Math.round(o / 1048576)} Mo`,
  api: {
    modsPcPreparer: (...a: unknown[]) => f.preparer(...a),
    modsPcObtenir: (...a: unknown[]) => {
      f.journal.push(`obtenir ${a[2]}`);
      return f.obtenir(...a);
    },
    modsPcPlan: (...a: unknown[]) => {
      f.journal.push(`plan ${a[2]}`);
      return f.plan(...a);
    },
    modsPcTelecharger: (...a: unknown[]) => {
      f.ordre.push('telecharger');
      return f.telecharger(...a);
    },
    modsPcPoser: (...a: unknown[]) => {
      f.journal.push(`poser ${(a[2] as { modId: number }).modId}`);
      return f.poser(...a);
    },
    modsInstalles: (...a: unknown[]) => f.installes(...a),
    modsPcNomMod: (...a: unknown[]) => f.nomMod(...a),
    lanceurDuJeuOuvert: (...a: unknown[]) => f.lanceur(...a),
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  // MS3a : l'accord court passe par `f.confirmer` avec son texte ENTIER (lignes, alertes, éléments, détail) : les tests
  // gardent leur intention (« dit dans l'accord », « un seul oui ») ; il rend les cases cochées (`f.cochesAccord`).
  accord: async (titre: string, o: (typeof f.accords)[number] & { libelleValider: string }) => {
    f.accords.push(o);
    const message = [...o.lignes, ...(o.alertes ?? []), ...(o.elements ?? []).map((e) => [e.libelle, e.detail].filter(Boolean).join(' ')), ...(o.detail ?? [])].join('\n\n');
    return (await f.confirmer(titre, { message, libelleValider: o.libelleValider })) ? [...f.cochesAccord] : null;
  },
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  informer: (...a: unknown[]) => f.informer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  choisirFomod: (...a: unknown[]) => f.fomod(...a),
  choisir: (...a: unknown[]) => f.choisir(...a),
  toastProgres: (...a: unknown[]) => f.attente(...a),
  fermerToast: () => {},
}));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => f.canape }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (...a: unknown[]) => f.abri(...(a as Parameters<typeof f.abri>)) }));
vi.mock('$lib/parties/parties', () => ({ aDesEmplacements: () => true }));
vi.mock('./cheatengine', () => ({ accordModSteam: (...a: unknown[]) => f.accordSteam(...a) }));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: (...a: unknown[]) => f.copie(...a) }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>) => travail(7) }));

import { annoncesDeLAccord, installerModNexus, nomParFirehouse, oublierNomsLus } from './installNexus';

const fichier = (file_id: number, taille = 1048576) => ({ file_id, nom: `Fichier ${file_id}`, version: '1.0', taille });
const prep = (mod: number, file: number, prerequis: PreparationModPc['prerequis'] = []): PreparationModPc => ({
  fichier: fichier(file),
  prerequis,
  autres_prerequis: [],
  a_confirmer: true,
  sauvegardes: 'Attention aux parties.',
  version_exe: '3.0',
});
const pret = (revision: string, x: Partial<Extract<PlanModPc, { etat: 'pret' }>> = {}): PlanModPc => ({
  etat: 'pret',
  revision_plan: revision,
  taille_decompressee: 1000,
  prerequis: [],
  compatibilite: { compatible: true, certitude: 'haute', raison: null },
  signature: `sig-${revision}`,
  ...x,
});
const pose = { etat: 'pose', bilan: { ajoutes: 3, remplaces: 0, identiques: 0 } };

beforeEach(() => {
  simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Jeu', boutique: null } } };
  f.journal = [];
  f.ordre = [];
  f.accords = [];
  f.cochesAccord = [];
  for (const x of Object.values(f)) if (typeof x === 'function' && 'mockClear' in x) (x as ReturnType<typeof vi.fn>).mockClear();
  f.confirmer.mockImplementation(async () => true);
  f.poser.mockImplementation(async () => pose);
  f.telecharger.mockImplementation(async () => ({ etat: 'pret' }));
  f.installes.mockImplementation(async () => []);
  f.accordSteam.mockImplementation(async () => ({ accepte: false, ligne: null }));
  f.nomMod.mockImplementation(async () => null);
  f.lanceur.mockImplementation(async () => null);
  oublierNomsLus();
});
afterEach(() => vi.clearAllMocks());

describe('installer un mod servi par Firehouse', () => {
  it('un mod simple : accord chiffré, préparation chez Firehouse, plan, pose avec la révision acceptée', async () => {
    f.preparer.mockResolvedValue(prep(107, 168615));
    f.plan.mockResolvedValue(pret('8df12a08'));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'Cyber Engine Tweaks' })).toBe(true);
    expect(f.journal).toEqual(['obtenir 107', 'plan 107', 'poser 107']);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    const accord = f.confirmer.mock.calls[0][1] as { message: string };
    expect(accord.message).toContain('🤖');
    expect(accord.message).toContain('Attention aux parties.');
    // Le premier plan : sans choix ni révision ; la pose : la révision acceptée, aucun choix.
    expect(f.plan.mock.calls[0].slice(4)).toEqual([null, [], null, 'seb']);
    expect(f.poser.mock.calls[0][2]).toMatchObject({ modId: 107, fileId: 168615, revisionPlan: '8df12a08', choix: null, avertissementAccepte: false, risqueAccepte: false, profil: 'seb' });
    // Tout le parcours sous le profil de l'accord.
    expect(f.preparer.mock.calls[0]).toEqual([12, 'cyberpunk2077', 107, null, 'seb']);
    expect(f.obtenir.mock.calls[0].at(-1)).toBe('seb');
    expect(f.copie).toHaveBeenCalledWith(12);
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('installé');
  });

  it('un prérequis annoncé (RED4ext pour ArchiveXL) est posé AVANT, sans nouvel accord', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) =>
      mod === 4198 ? prep(4198, 184341, [{ mod_id: 2380, nom: 'RED4ext', essentiel: true, deja_pose: false, fichier: fichier(176919) }]) : prep(2380, 176919),
    );
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 4198 ? pret('7d73287e', { prerequis: [{ mod_id: 2380, file_id: null }] }) : pret('aa000001')));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL' })).toBe(true);
    expect(f.journal).toEqual(['obtenir 4198', 'plan 4198', 'obtenir 2380', 'plan 2380', 'poser 2380', 'poser 4198']);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('« RED4ext »');
  });

  it('un prérequis déjà posé par Frogtend n’est pas reposé', async () => {
    f.preparer.mockResolvedValue(prep(4198, 184341, [{ mod_id: 2380, nom: 'RED4ext', essentiel: true, deja_pose: true, fichier: null }]));
    f.plan.mockResolvedValue(pret('7d73287e', { prerequis: [{ mod_id: 2380, file_id: null }] }));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL' })).toBe(true);
    expect(f.journal).toEqual(['obtenir 4198', 'plan 4198', 'poser 4198']);
  });

  it('un prérequis JAMAIS annoncé : un nouvel accord ; refusé, rien n’est posé', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => prep(mod, mod * 10));
    f.plan.mockResolvedValue(pret('7d73287e', { prerequis: [{ mod_id: 2380, file_id: null }] }));
    f.confirmer.mockImplementationOnce(async () => true).mockImplementationOnce(async () => false);
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL' })).toBe(false);
    expect(f.confirmer).toHaveBeenCalledTimes(2);
    // Sans nom (ni fiche, ni liste, ni Firehouse) : une tournure, jamais « mod 2380 ».
    expect(f.confirmer.mock.calls[1][0]).toBe('🧩 « ArchiveXL » a besoin d’un autre mod (son nom n’est pas connu)');
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('un plan arrêté (à la main) : le texte affiché, rien n’est téléchargé sur le PC', async () => {
    f.preparer.mockResolvedValue(prep(40313, 1));
    f.plan.mockResolvedValue({ etat: 'arret', message: 'Ce mod s’installe à la main : Frogtend ne le pose pas. Copier le dossier.' });
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 40313, nom: 'Un mod' })).toBe(false);
    expect(f.informer.mock.calls[0][1]).toContain('Copier le dossier');
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('les choix de l’installateur : TOUS les choix au rappel, sans révision ; la pose avec ces choix', async () => {
    f.preparer.mockResolvedValue(prep(173, 292849));
    const etapes = [{ titre_fr: 'Options', selection: 'plusieurs', choix: [{ id: 'c81dad3db', libelle_fr: 'Base', conseille: false }] }];
    f.plan
      .mockResolvedValueOnce({ etat: 'a_choisir', fomod: { etapes } })
      .mockResolvedValueOnce({ etat: 'choix_invalide', detail: 'une seule option' })
      .mockResolvedValueOnce(pret('46c4574d'));
    f.fomod.mockImplementation(async (_t: string, o: { rappel: (c: string[]) => Promise<ReponseRappel>; etapes: { titre: string }[] }) => {
      expect(o.etapes[0].titre).toBe('Options');
      expect(await o.rappel(['c81dad3db'])).toEqual({ sorte: 'refus', detail: 'Ces choix ne vont pas ensemble : une seule option.' });
      expect(await o.rappel(['c81dad3db'])).toEqual({ sorte: 'fini' });
      return ['c81dad3db'];
    });
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 173, nom: 'Immersive Citizens' })).toBe(true);
    expect(f.plan.mock.calls[1].slice(4)).toEqual([['c81dad3db'], ['c81dad3db'], null, 'seb']);
    expect(f.poser.mock.calls[0][2]).toMatchObject({ choix: ['c81dad3db'], idsRecus: ['c81dad3db'], revisionPlan: '46c4574d' });
  });

  it('rien coché du tout : rien n’est demandé à Firehouse, rien n’est posé (dit)', async () => {
    f.preparer.mockResolvedValue(prep(173, 292849));
    f.plan.mockResolvedValue({ etat: 'a_choisir', fomod: { etapes: [{ titre_fr: 'O', selection: 'plusieurs', choix: [{ id: 'a', libelle_fr: 'A', conseille: false }] }] } });
    f.fomod.mockImplementation(async (_t: string, o: { rappel: (c: string[]) => Promise<ReponseRappel> }) => {
      expect(await o.rappel([])).toEqual({ sorte: 'fini' });
      return [];
    });
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 173, nom: 'X' })).toBe(false);
    expect(f.plan).toHaveBeenCalledTimes(1);
    expect(f.poser).not.toHaveBeenCalled();
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('rien n’est installé');
  });

  it('TOUT est préparé avant de rien poser : un prérequis arrêté = rien de posé (ni lui, ni les autres)', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) =>
      mod === 1
        ? prep(1, 10, [
            { mod_id: 2, nom: 'A', essentiel: true, deja_pose: false, fichier: fichier(20) },
            { mod_id: 3, nom: 'B', essentiel: true, deja_pose: false, fichier: fichier(30) },
          ])
        : prep(mod, mod * 10),
    );
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) =>
      mod === 1 ? pret('m1', { prerequis: [{ mod_id: 2, file_id: null }, { mod_id: 3, file_id: null }] }) : mod === 2 ? pret('m2') : { etat: 'arret', message: 'À la main.' },
    );
    expect(await installerModNexus(12, 'jeu', { mod_id: 1, nom: 'Principal' })).toBe(false);
    expect(f.poser).not.toHaveBeenCalled();
    expect(f.informer.mock.calls[0][1]).toBe('À la main.');
  });

  it('une pose qui échoue en route dit ce qui est déjà posé', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) =>
      mod === 1 ? prep(1, 10, [{ mod_id: 2, nom: 'Outil', essentiel: true, deja_pose: false, fichier: fichier(20) }]) : prep(mod, mod * 10),
    );
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 1 ? pret('m1', { prerequis: [{ mod_id: 2, file_id: null }] }) : pret('m2')));
    f.poser.mockImplementationOnce(async () => pose).mockImplementationOnce(async () => ({ etat: 'plan_change', plan: { etat: 'arret', message: 'Refusé.' } }));
    expect(await installerModNexus(12, 'jeu', { mod_id: 1, nom: 'Principal' })).toBe(false);
    expect(f.informer.mock.calls.at(-1)?.[1]).toContain('« Outil »');
  });

  it('un prérequis imposé avec un autre fichier que celui annoncé : un nouvel accord', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number, fileId: number | null) =>
      mod === 1 ? prep(1, 10, [{ mod_id: 2, nom: 'Outil', essentiel: true, deja_pose: false, fichier: fichier(20) }]) : prep(2, fileId ?? 20),
    );
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 1 ? pret('m1', { prerequis: [{ mod_id: 2, file_id: 21 }] }) : pret('m2')));
    expect(await installerModNexus(12, 'jeu', { mod_id: 1, nom: 'Principal' })).toBe(true);
    expect(f.preparer.mock.calls[1]).toEqual([12, 'jeu', 2, 21, 'seb']);
    expect(f.confirmer).toHaveBeenCalledTimes(2);
    expect(f.poser.mock.calls[0][2]).toMatchObject({ modId: 2, fileId: 21 });
  });

  it('après un plan changé, une compatibilité devenue douteuse est redemandée', async () => {
    f.preparer.mockResolvedValue(prep(78, 2256));
    f.plan.mockResolvedValue(pret('a1'));
    f.poser
      .mockResolvedValueOnce({ etat: 'plan_change', plan: pret('a2', { signature: 'sig-a1', compatibilite: { compatible: false, certitude: 'moyenne', raison: 'r' } }) })
      .mockResolvedValueOnce(pose);
    expect(await installerModNexus(12, 'xcom2', { mod_id: 78, nom: 'Mod' })).toBe(true);
    expect(f.confirmer.mock.calls[1][0]).toContain('Sans doute pas');
    expect(f.poser.mock.calls[1][2]).toMatchObject({ revisionPlan: 'a2', avertissementAccepte: true });
  });

  it('un verdict douteux de la liste est dit dès l’accord', async () => {
    f.preparer.mockResolvedValue(prep(4198, 1));
    f.plan.mockResolvedValue(pret('r1'));
    await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL', compatibilite: { compatible: false, certitude: 'moyenne', raison: 'fondation' } });
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('ne marche sans doute pas');
  });

  it('l’archive est téléchargée AVANT l’abri des parties (le choix « continuer sans abri » vient juste avant la pose)', async () => {
    f.preparer.mockResolvedValue(prep(107, 168615));
    f.plan.mockResolvedValue(pret('8df12a08'));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'CET' })).toBe(true);
    expect(f.ordre).toEqual(['telecharger', 'abri']);
    expect(f.telecharger.mock.calls[0][2]).toEqual({ modId: 107, fileId: 168615, choix: null, idsRecus: [], revisionPlan: '8df12a08', profil: 'seb', outilsAcceptes: [], outilsMaj: [] });
  });

  it('un plan changé vu au téléchargement : mêmes actions → continué avec la nouvelle révision, sans question', async () => {
    f.preparer.mockResolvedValue(prep(78, 2256));
    f.plan.mockResolvedValue(pret('a1'));
    f.telecharger.mockResolvedValueOnce({ etat: 'plan_change', plan: pret('a2', { signature: 'sig-a1' }) }).mockResolvedValueOnce({ etat: 'pret' });
    expect(await installerModNexus(12, 'xcom2', { mod_id: 78, nom: 'Mod' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(f.poser.mock.calls[0][2]).toMatchObject({ revisionPlan: 'a2' });
    expect(f.ordre).toEqual(['telecharger', 'telecharger', 'abri']);
  });

  it('les choix annulés : rien n’est posé', async () => {
    f.preparer.mockResolvedValue(prep(173, 292849));
    f.plan.mockResolvedValue({ etat: 'a_choisir', fomod: { etapes: [{ titre_fr: 'O', selection: 'une', choix: [{ id: 'a', libelle_fr: 'A', conseille: true }] }] } });
    f.fomod.mockResolvedValue(null);
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 173, nom: 'X' })).toBe(false);
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('compatibilité douteuse (false, moyenne) : un avertissement à accepter, passé au cœur', async () => {
    f.preparer.mockResolvedValue(prep(4198, 1));
    f.plan.mockResolvedValue(pret('r1', { compatibilite: { compatible: false, certitude: 'moyenne', raison: 'fondation' } }));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL' })).toBe(true);
    expect(f.confirmer.mock.calls[1][0]).toContain('Sans doute pas');
    expect(f.poser.mock.calls[0][2]).toMatchObject({ avertissementAccepte: true });
    // Refusé : rien n'est posé.
    f.poser.mockClear();
    f.confirmer.mockImplementationOnce(async () => true).mockImplementationOnce(async () => false);
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL' })).toBe(false);
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('le plan a changé depuis l’accord : mêmes actions → reposé sans question ; autres actions → nouvel accord', async () => {
    f.preparer.mockResolvedValue(prep(78, 2256));
    f.plan.mockResolvedValue(pret('a1'));
    f.poser.mockResolvedValueOnce({ etat: 'plan_change', plan: pret('a2', { signature: 'sig-a1' }) }).mockResolvedValueOnce(pose);
    expect(await installerModNexus(12, 'xcom2', { mod_id: 78, nom: 'Mod XCOM' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(f.poser.mock.calls.map((c) => (c[2] as { revisionPlan: string }).revisionPlan)).toEqual(['a1', 'a2']);
    // Des actions différentes : redemandé.
    f.confirmer.mockClear();
    f.poser.mockReset();
    f.poser.mockResolvedValueOnce({ etat: 'plan_change', plan: pret('a3') }).mockResolvedValueOnce(pose);
    expect(await installerModNexus(12, 'xcom2', { mod_id: 78, nom: 'Mod XCOM' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(2);
    expect(f.confirmer.mock.calls[1][0]).toContain('a changé');
  });

  it('un jeu de boutique : le risque d’un jeu en ligne avant l’accord (refus : rien n’est préparé chez Firehouse)', async () => {
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Jeu', boutique: { source: 'gog', cle: '1' } } } };
    f.preparer.mockResolvedValue(prep(107, 1));
    f.accordSteam.mockResolvedValueOnce(null);
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'CET' })).toBe(false);
    // MS3a : la préparation ne fait que LIRE (avant le risque) ; rien n'est préparé chez Firehouse, aucun accord.
    expect(f.journal).toEqual([]);
    expect(f.confirmer).not.toHaveBeenCalled();
    f.accordSteam.mockResolvedValueOnce({ accepte: true, ligne: null });
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'CET' })).toBe(true);
    expect(f.poser.mock.calls[0][2]).toMatchObject({ risqueAccepte: true });
  });

  it('un anti-triche connu (Seb, 08/12), même hors boutique : permis, UNE ligne dans l’accord (l’avertissement « anti_triche » des outils n’est pas redit)', async () => {
    const phrase = 'Ce jeu a un anti-triche (Easy Anti-Cheat) : les mods sont à réserver au jeu hors ligne.';
    f.accordSteam.mockResolvedValueOnce({ accepte: true, ligne: phrase });
    f.preparer.mockResolvedValue({ ...prep(107, 1), avertissements: [{ sorte: 'anti_triche', quand: 'pose', texte: '' }] });
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'CET' })).toBe(true);
    // Le savoir du domaine qui sera posé : l'écran dit ce que la pose dira.
    expect(f.accordSteam).toHaveBeenCalledWith(12, false, 'cyberpunk2077');
    const accord = (f.confirmer.mock.calls[0][1] as { message: string }).message;
    expect(accord.split('\n').filter((l) => l.includes('anti-triche'))).toEqual([`🛡 ${phrase}`]);
    expect(f.poser.mock.calls[0][2]).toMatchObject({ risqueAccepte: true });
  });

  it('Seb 30/12 — un jeu dont on ne sait rien : la note dans les LIGNES de l’accord, jamais en alerte (le focus reste sur le oui)', async () => {
    const note = 'ℹ Frogtend ne sait pas si ce jeu se joue en ligne : dans le doute, joue hors ligne tant que le mod est là.';
    f.accordSteam.mockResolvedValueOnce({ accepte: true, ligne: null, note });
    f.preparer.mockResolvedValue(prep(107, 1));
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'CET' })).toBe(true);
    expect(f.accords[0].lignes).toContain(note);
    expect(f.accords[0].alertes ?? []).not.toContain(note);
    expect(f.accords[0].focusAnnuler).toBe(false);
    // Le oui de l'accord vaut l'acceptation du risque (comme le « Continuer quand même » d'avant).
    expect(f.poser.mock.calls[0][2]).toMatchObject({ risqueAccepte: true });
  });

  it('une erreur du cœur est dite, jamais muette', async () => {
    f.preparer.mockRejectedValue(new Error('Firehouse ne répond pas'));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 107, nom: 'CET' })).toBe(false);
    expect(f.toast.mock.calls[0][0]).toContain('Refusé');
  });
  // M2d : le plan réel de RE4 « Skip Intro Movies » (3169/17791) demande Fluffy Mod Manager (nexus:14, fichier
  // principal) ; le plan réel de Fluffy est `a_obtenir` (+ `apercu`, jamais utilisé), puis `refuse` une fois obtenu.
  // Le cœur rend ces arrêts avec leur `cause` (texte de `texte_arret`).
  const PLAN_FLUFFY_A_OBTENIR: PlanModPc = { etat: 'arret', cause: 'a_obtenir', message: 'Firehouse n\'a pas encore ce fichier : il faut d\'abord le lui faire obtenir.' };
  const PLAN_FLUFFY_REFUSE: PlanModPc = { etat: 'arret', cause: 'refuse', message: 'Firehouse refuse de poser ce mod.' };
  const prepRe4 = (nom: string) => prep(3169, 17791, [{ mod_id: 14, nom, essentiel: false, deja_pose: false, fichier: fichier(6737, 22 * 1048576) }]);
  const planRe4 = (mod: number, fluffy: PlanModPc) => (mod === 3169 ? pret('c0c847b4', { prerequis: [{ mod_id: 14, file_id: null }] }) : fluffy);

  for (const [cas, fluffy] of [
    ['a_obtenir', PLAN_FLUFFY_A_OBTENIR],
    ['refuse', PLAN_FLUFFY_REFUSE],
  ] as const) {
    it(`un prérequis qui s’installe à la main (Fluffy, ${cas}) bloque le mod AVANT tout téléchargement sur le PC`, async () => {
      f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 3169 ? prepRe4('Fluffy Mod Manager') : prep(14, 6737)));
      f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => planRe4(mod, fluffy));
      expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
      // Préparé chez Firehouse seulement (obtenir, plan) : rien téléchargé sur le PC, rien posé.
      expect(f.journal).toEqual(['obtenir 3169', 'plan 3169', 'obtenir 14', 'plan 14']);
      expect(f.telecharger).not.toHaveBeenCalled();
      expect(f.poser).not.toHaveBeenCalled();
      expect(f.abri).not.toHaveBeenCalled();
      expect(f.informer.mock.calls[0][0]).toBe('🧩 Skip Intro Movies');
      expect(f.informer.mock.calls[0][1]).toBe(
        cas === 'a_obtenir'
          ? 'Firehouse n’a pas encore « Fluffy Mod Manager » : réessaie plus tard. Rien n’a été installé.'
          : 'Il a besoin de « Fluffy Mod Manager », que Frogtend ne peut pas installer seul : rien n’a été installé.',
      );
    });
  }

  it('un prérequis « à la main » : le message dit aussi le texte de Firehouse (jamais exécuté)', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 3169 ? prepRe4('Fluffy Mod Manager') : prep(14, 6737)));
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) =>
      planRe4(mod, { etat: 'arret', cause: 'a_la_main', message: 'Ce mod s\'installe à la main : Frogtend ne le pose pas. Lancer l’outil.' }),
    );
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
    expect(f.informer.mock.calls[0][1]).toBe('Il a besoin de « Fluffy Mod Manager », qui s’installe à la main pour l’instant : rien n’a été installé.\n\nCe mod s\'installe à la main : Frogtend ne le pose pas. Lancer l’outil.');
    expect(f.telecharger).not.toHaveBeenCalled();
  });

  it('le nom du prérequis : la fiche, sinon les listes affichées, sinon Firehouse (route 2), sinon une tournure sans guillemets (MS1 : jamais « mod N »)', async () => {
    // Fiche sans nom pour lui : le nom des listes.
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 3169 ? prepRe4('') : prep(14, 6737)));
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => planRe4(mod, PLAN_FLUFFY_REFUSE));
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' }, new Map([[14, 'Fluffy (liste)']]))).toBe(false);
    expect(f.informer.mock.calls[0][1]).toContain('« Fluffy (liste) »');
    expect(f.nomMod).not.toHaveBeenCalled();
    // Ni fiche, ni liste : le nom servi par Firehouse (route 2), demandé une seule fois pour ce profil.
    f.informer.mockClear();
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 3169 ? prep(3169, 17791) : prep(14, 6737)));
    f.nomMod.mockImplementation(async () => 'Fluffy Mod Manager');
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
    expect(f.informer.mock.calls[0][1]).toContain('« Fluffy Mod Manager »');
    expect(f.nomMod.mock.calls[0]).toEqual([12, 'residentevil42023', 14, 'seb']);
    // Firehouse injoignable (ou le mod caché à ce profil) : une tournure sans guillemets, jamais le numéro.
    oublierNomsLus();
    f.informer.mockClear();
    f.nomMod.mockImplementation(async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
    expect(f.informer.mock.calls[0][1]).toContain('Il a besoin d’un autre mod (son nom n’est pas connu), que Frogtend ne peut pas installer seul');
    expect(f.informer.mock.calls[0][1]).not.toContain('« un autre');
    expect(f.informer.mock.calls[0][1]).not.toContain('mod 14');
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('MS1 : un prérequis que la fiche ne nomme pas est dit dans l’accord sous le nom servi par Firehouse (route 2)', async () => {
    f.preparer.mockImplementation(async () => prep(102004, 447467, [{ mod_id: 42731, nom: '', essentiel: false, deja_pose: false, fichier: fichier(5) }]));
    f.nomMod.mockImplementation(async () => 'Azurite Weathers and Seasons');
    f.confirmer.mockImplementation(async () => false);
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 102004, nom: 'Sharp and Colorful' })).toBe(false);
    const message = String((f.confirmer.mock.calls[0][1] as { message: string }).message);
    expect(message).toContain('« Azurite Weathers and Seasons »');
    expect(message).not.toContain('42731');
    expect(f.nomMod.mock.calls[0]).toEqual([12, 'skyrimspecialedition', 42731, 'seb']);
  });

  it('MS1 : la route 2 — jeton refusé ou profil changé arrêtent ; réseau, 5xx, 429 : repli muet ; sans profil, rien n’est gardé', async () => {
    for (const sorte of ['jeton_refuse', 'perimee']) {
      f.nomMod.mockImplementationOnce(async () => {
        throw { sorte, motif: 'x' };
      });
      await expect(nomParFirehouse(12, 'skyrimspecialedition', 1, 'seb')).rejects.toMatchObject({ sorte });
    }
    for (const sorte of ['reseau', 'serveur']) {
      f.nomMod.mockImplementationOnce(async () => {
        throw { sorte, motif: 'x' };
      });
      expect(await nomParFirehouse(12, 'skyrimspecialedition', 1, 'seb')).toBeNull();
    }
    // Gardé pour un profil : une seule question.
    f.nomMod.mockClear();
    f.nomMod.mockImplementation(async () => 'Azurite');
    expect(await nomParFirehouse(12, 'skyrimspecialedition', 2, 'seb')).toBe('Azurite');
    expect(await nomParFirehouse(12, 'skyrimspecialedition', 2, 'seb')).toBe('Azurite');
    expect(f.nomMod).toHaveBeenCalledTimes(1);
    // Jamais pour un autre profil, ni sans profil.
    await nomParFirehouse(12, 'skyrimspecialedition', 2, 'flip');
    await nomParFirehouse(12, 'skyrimspecialedition', 2, null);
    await nomParFirehouse(12, 'skyrimspecialedition', 2, null);
    expect(f.nomMod).toHaveBeenCalledTimes(4);
  });

  it('MS1 : une lecture des noms qui dure se montre (« Frogtend prépare l’accord… »)', async () => {
    vi.useFakeTimers();
    try {
      f.preparer.mockImplementation(async () => prep(102004, 447467, [{ mod_id: 42731, nom: '', essentiel: false, deja_pose: false, fichier: fichier(5) }]));
      let finir: (n: string) => void = () => {};
      f.nomMod.mockImplementation(() => new Promise<string>((r) => (finir = r)));
      f.confirmer.mockImplementation(async () => false);
      const fin = installerModNexus(12, 'skyrimspecialedition', { mod_id: 102004, nom: 'Sharp and Colorful' });
      await vi.advanceTimersByTimeAsync(450);
      expect(f.attente).toHaveBeenCalledWith('🧩 Frogtend prépare l’accord…');
      finir('Azurite');
      await vi.runAllTimersAsync();
      expect(await fin).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it('la préparation du prérequis échoue chez Firehouse : dit au nom du mod qui le demande, rien téléchargé', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 3169 ? prepRe4('Fluffy Mod Manager') : prep(14, 6737)));
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => planRe4(mod, PLAN_FLUFFY_REFUSE));
    f.obtenir.mockImplementation(async (...a: unknown[]) => {
      if (a[2] === 14) throw new Error('Nexus Mods ne répond pas.');
    });
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
    expect(f.informer.mock.calls[0][0]).toBe('🧩 Skip Intro Movies');
    expect(f.informer.mock.calls[0][1]).toMatch(/^Il a besoin de « Fluffy Mod Manager », que Firehouse n’a pas pu préparer : rien n’a été installé\./);
    expect(f.toast).not.toHaveBeenCalled();
    expect(f.telecharger).not.toHaveBeenCalled();
    f.obtenir.mockImplementation(async () => {});
  });

  it('le mod demandé lui-même arrêté (pas un prérequis) : le message de Firehouse tel quel', async () => {
    f.preparer.mockResolvedValue(prep(14, 6737));
    f.plan.mockResolvedValue(PLAN_FLUFFY_REFUSE);
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 14, nom: 'Fluffy Mod Manager' })).toBe(false);
    expect(f.informer.mock.calls[0]).toEqual(['🧩 Fluffy Mod Manager', 'Firehouse refuse de poser ce mod.']);
  });

  it('l’avertissement de pose du savoir est dit tel quel dans l’accord', async () => {
    const phrase = 'Les mods de ce jeu qui remplacent des fichiers (dossier natives/) n\'ont d\'effet que si REFramework est installé.';
    f.preparer.mockResolvedValue({ ...prep(107, 1), avertissement_pose: phrase });
    f.plan.mockResolvedValue(pret('r'));
    await installerModNexus(12, 'residentevil42023', { mod_id: 107, nom: 'Un mod' });
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain(`⚠ ${phrase}`);
  });

  // M3a (contrat 1.63, lot 1) : le plan RÉEL D3 de RE4 « Skip Intro Movies » (installer_outil reframework, ini_cle,
  // poser_mod) et l'outil REFramework du registre RÉEL D1, tels que le cœur les rend à l'écran.
  const REFRAMEWORK = {
    cle: 'reframework',
    nom: 'REFramework',
    role: 'Le chargeur des jeux Capcom (RE Engine) : il lit les scripts et les fichiers posés à côté du jeu.',
    version: 'nightly-01466 (03/12/2026)',
    revision: '5c8f3cc7a805',
    taille: 13159999,
    place: 22421504,
    duree_min: 1,
    duree_max: 2,
    avertissements: [{ quand: 'installation', sorte: 'antivirus', texte: 'REFramework pose une DLL (dinput8.dll) dans le dossier du jeu : un antivirus peut la signaler à tort.' }],
    etat: 'a_poser' as const,
    version_posee: null,
  };
  const AV_D3 = [
    { sorte: 'dll_deposee', quand: 'installation', texte: 'Frogtend dépose dinput8.dll (REFramework) dans le dossier du jeu : un antivirus peut la signaler à tort. Elle est retirée avec l’outil.' },
  ];
  const planD3 = (x: Partial<Extract<PlanModPc, { etat: 'pret' }>> = {}) => pret('9a5c84bd', { outils: [REFRAMEWORK], avertissements: AV_D3, a_la_main: [], reglages: 1, ...x });

  it('RE4 : UN SEUL oui — REFramework et son avertissement dans l’accord, le « fichier déposé » du plan ne redemande rien', async () => {
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [REFRAMEWORK] });
    f.plan.mockResolvedValue(planD3());
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    const accord = (f.confirmer.mock.calls[0][1] as { message: string }).message;
    expect(accord).toContain('🧰 REFramework, ajouté d’office (13 Mo, 21 Mo sur le disque).');
    // Le texte de Firehouse SEUL (jamais doublé d'une phrase de Frogtend).
    expect(accord).toContain('⚠ REFramework pose une DLL (dinput8.dll) dans le dossier du jeu : un antivirus peut la signaler à tort.');
    expect(accord).not.toContain('🛡');
    expect(accord).toContain('Durée d’installation : environ 1 à 2 min.');
    expect(f.telecharger.mock.calls[0][2]).toMatchObject({ outilsAcceptes: ['reframework@5c8f3cc7a805'], outilsMaj: [] });
    expect(f.poser.mock.calls[0][2]).toMatchObject({ outilsAcceptes: ['reframework@5c8f3cc7a805'], outilsMaj: [] });
  });

  it('les avertissements du plan « à obtenir » entrent dans le premier accord', async () => {
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [REFRAMEWORK], avertissements: [{ sorte: 'exe_patche', quand: 'installation', texte: 'Le programme du jeu est modifié.' }] });
    f.plan.mockResolvedValue(planD3({ avertissements: [...AV_D3, { sorte: 'exe_patche', quand: 'installation', texte: 'Le programme du jeu est modifié.' }] }));
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('⚠ Le programme du jeu est modifié.');
    // Déjà dit : pas de seconde question.
    expect(f.confirmer).toHaveBeenCalledTimes(1);
  });

  it('un exe modifié (ou un réglage de Windows, l’administrateur) pas encore dit : une seconde question', async () => {
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [REFRAMEWORK] });
    f.plan.mockResolvedValue(planD3({ avertissements: [...AV_D3, { sorte: 'registre', quand: 'installation', texte: '' }] }));
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(2);
    const avant = (f.confirmer.mock.calls[1][1] as { message: string }).message;
    expect(avant).toContain('⚙ Il écrit un réglage de Windows.');
    // L'idée « antivirus » déjà dite n'est pas redite.
    expect(avant).not.toContain('dinput8');
  });

  it('un outil que la fiche ne disait pas : annoncé avant tout téléchargement ; refusé, rien n’est téléchargé', async () => {
    f.preparer.mockResolvedValue(prep(3169, 17791));
    f.plan.mockResolvedValue(planD3());
    f.confirmer.mockImplementationOnce(async () => true).mockImplementationOnce(async () => false);
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
    const avant = (f.confirmer.mock.calls[1][1] as { message: string }).message;
    expect(avant).toContain('🧰 REFramework, ajouté d’office');
    // L'antivirus de l'outil et la DLL déposée du plan : une seule idée, dite une fois.
    expect(avant.split('⚠').length - 1).toBe(1);
    expect(f.telecharger).not.toHaveBeenCalled();
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('un outil déjà posé est cité « déjà là » ; rien de nouveau : pas de seconde question, rien à accepter', async () => {
    const deja = { ...REFRAMEWORK, etat: 'deja_pose' as const, version_posee: 'nightly-01466 (03/12/2026)' };
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [deja] });
    f.plan.mockResolvedValue(planD3({ outils: [deja] }));
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('🧰 REFramework, déjà là.');
    expect(f.poser.mock.calls[0][2]).toMatchObject({ outilsAcceptes: [], outilsMaj: [] });
  });

  it('une nouvelle version d’un outil posé : citée dès le premier accord, proposée, jamais imposée ; fermer = garder', async () => {
    const maj = { ...REFRAMEWORK, etat: 'mise_a_jour' as const, version_posee: 'v1' };
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [maj] });
    f.plan.mockResolvedValue(planD3({ outils: [maj], avertissements: [] }));
    f.choisir.mockResolvedValueOnce('garder');
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('🧰 REFramework : une nouvelle version existe');
    expect(f.choisir.mock.calls[0][0]).toBe('🧰 Mettre à jour « REFramework » ?');
    expect(f.poser.mock.calls[0][2]).toMatchObject({ outilsAcceptes: [], outilsMaj: [] });
    f.choisir.mockResolvedValueOnce('maj');
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect(f.poser.mock.calls[1][2]).toMatchObject({ outilsAcceptes: ['reframework@5c8f3cc7a805'], outilsMaj: ['reframework'] });
    // Question fermée : « Garder », l'installation continue.
    f.choisir.mockResolvedValueOnce(null);
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect(f.poser.mock.calls[2][2]).toMatchObject({ outilsAcceptes: [], outilsMaj: [] });
  });

  it('un geste à la main : dit AVANT le oui (au canapé : à la souris, sur l’écran du PC) ; « posé, à activer » dans une fenêtre qui se ferme avec A', async () => {
    f.canape = true;
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [REFRAMEWORK] });
    f.plan.mockResolvedValue(planD3({ a_la_main: ['Dans Fluffy, coche le mod puis clique Install'] }));
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    const avant = (f.confirmer.mock.calls[1][1] as { message: string }).message;
    expect(avant).toContain('à la souris, sur l’écran du PC : Dans Fluffy, coche le mod puis clique Install');
    expect(avant).toContain('« posé, à activer »');
    const [titre, texte] = f.informer.mock.calls.at(-1)!;
    expect(titre).toBe('✋ « Skip Intro Movies » posé, à activer');
    expect(texte).toContain('À faire à la souris, sur l’écran du PC : Dans Fluffy');
    expect(f.toast.mock.calls.some((c) => String(c[0]).includes('posé'))).toBe(false);
    f.canape = false;
  });

  it('ZR1-f1 : un plan qui n’a QUE l’avertissement `apres_pose` (contrat 1.63, Firehouse 4.115.1) : dit en alerte avant le oui, puis RÉPÉTÉ après la pose, « ✋ posé, à activer »', async () => {
    const apres = { sorte: 'apres_pose', quand: 'installation', texte: 'Après la pose, il faudra aussi : ouvrir le jeu une fois pour qu’il crée son dossier de mods.' };
    f.preparer.mockResolvedValue({ ...prep(3169, 17791), outils: [REFRAMEWORK], avertissements: [apres] });
    f.plan.mockResolvedValue(planD3({ avertissements: [...AV_D3, apres], a_la_main: [] }));
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain(apres.texte);
    const [titre, texte] = f.informer.mock.calls.at(-1)!;
    expect(titre).toBe('✋ « Skip Intro Movies » posé, à activer');
    expect(texte).toContain(apres.texte);
    expect(f.toast.mock.calls.some((c) => String(c[0]).includes('installé'))).toBe(false);
  });
});

// M3b (contrat 1.63 lot 2) : un jeu confié à Fluffy Mod Manager (D4a, D4c réels).
describe('installer un mod confié à Fluffy', () => {
  const FLUFFY = {
    cle: 'fluffy',
    nom: 'Fluffy Mod Manager',
    role: 'Le gestionnaire de mods des jeux Capcom : il pose et retire lui-même les mods qu’on lui confie.',
    version: '3.020',
    revision: '216c0d7b4356',
    taille: 22178964,
    place: 24832671,
    duree_min: 1,
    duree_max: 2,
    avertissements: [
      { quand: 'lancement', sorte: 'administrateur', texte: 'Fluffy peut demander les droits d’administrateur quand on l’ouvre.' },
      { quand: 'installation', sorte: 'verification_steam', texte: 'Une vérification des fichiers du jeu par la boutique, ou une mise à jour du jeu, défait les mods posés par Fluffy.' },
    ],
    etat: 'a_poser' as const,
    version_posee: null,
  };
  const GESTE = 'Ouvrir Fluffy Mod Manager et activer « Skip Intro Movies for RE4R »';
  const AV_D4C = [
    ...FLUFFY.avertissements,
    { sorte: 'verification_steam', quand: 'installation', texte: 'Avant une mise à jour du jeu, désactive tous ses mods dans Fluffy, puis réactive-les après.' },
  ];
  const prepFluffy = (): PreparationModPc => ({ ...prep(3169, 17791), outils: [FLUFFY], avertissements: AV_D4C, a_la_main: [GESTE], gestionnaire: 'fluffy' });
  const planD4c = () => pret('40245d1a', { outils: [FLUFFY], avertissements: AV_D4C, a_la_main: [GESTE], reglages: 0 });

  it('UN SEUL oui : Fluffy, ses avertissements et le geste dits avant ; après la pose, « ✋ posé, à activer », déposé chez Fluffy', async () => {
    f.preparer.mockResolvedValue(prepFluffy());
    f.plan.mockResolvedValue(planD4c());
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    const accord = (f.confirmer.mock.calls[0][1] as { message: string }).message;
    expect(accord).toContain('🧰 Fluffy Mod Manager, ajouté d’office');
    expect(accord).toContain(`il restera un geste à faire toi-même : ${GESTE}`);
    expect(accord).toContain('Frogtend ne touche pas aux fichiers du jeu');
    expect(f.poser.mock.calls[0][2]).toMatchObject({ outilsAcceptes: ['fluffy@216c0d7b4356'] });
    const [titre, texte] = f.informer.mock.calls.at(-1)!;
    expect(titre).toBe('✋ « Skip Intro Movies » posé, à activer');
    expect(texte).toContain('déposé chez Fluffy Mod Manager, rien n’a été changé dans le jeu');
    expect(texte).toContain(`À faire : ${GESTE}`);
  });

  it('un installateur à options sous Fluffy : refusé AVANT tout téléchargement', async () => {
    f.preparer.mockResolvedValue(prepFluffy());
    f.plan.mockResolvedValue({ etat: 'a_choisir', fomod: { etapes: [{ titre_fr: 'Options', selection: 'une', choix: [{ id: 'a', libelle_fr: 'A', conseille: true }] }] } });
    expect(await installerModNexus(12, 'residentevil42023', { mod_id: 3169, nom: 'Skip Intro Movies' })).toBe(false);
    expect(f.fomod).not.toHaveBeenCalled();
    expect(f.telecharger).not.toHaveBeenCalled();
    expect(f.poser).not.toHaveBeenCalled();
    expect(String(f.informer.mock.calls.at(-1)?.[1])).toContain('options d’installation');
  });
});

describe('MS3a : un seul oui, court et vrai (contrat 1.70)', () => {
  const attendu = (mod_id: number, nom: string, besoin: 'requis' | 'facultatif', etat: 'posable' | 'refuse' | 'inconnu', motif: string | null = null) => ({
    mod_id,
    nom,
    file_id: etat === 'posable' ? mod_id + 1 : null,
    taille_octets: etat === 'posable' ? 2 * 1048576 : null,
    besoin,
    etat,
    motif,
  });
  /** Un preset (d'après le plan réel du 14/12, un requis ajouté) : SkyUI requis (posable), « Ciel joli » facultatif (posable), SKSE facultatif (refusé). */
  const prepPreset = (): PreparationModPc => ({
    ...prep(102004, 447467),
    sauvegardes: 'Les mods de contenu laissent des traces dans les sauvegardes.',
    preset: true,
    prerequis_attendus: [
      attendu(12604, 'SkyUI', 'requis', 'posable'),
      attendu(31001, 'Ciel joli', 'facultatif', 'posable'),
      attendu(31000, 'SKSE64', 'facultatif', 'refuse', 'Pas sur Epic.'),
    ],
    touche_parties: false,
    touche_parties_motif: 'Un préréglage ReShade ne change que l’image.',
    duree_s: { min: 3, max: 25 },
    octets_a_transferer: 4_210_000,
  });
  const planPreset = async (_id: number, _d: string, mod: number) =>
    mod === 102004
      ? pret('c170', {
          prerequis: [
            { mod_id: 12604, file_id: null },
            { mod_id: 31001, file_id: null, facultatif: true },
          ],
        })
      : pret(`p${mod}`);

  it('un mod que son plan refuse : dit AVANT le oui (un seul OK), sans risque demandé, rien préparé chez Firehouse', async () => {
    f.preparer.mockResolvedValue({ ...prep(5, 6), refus: 'Firehouse refuse de poser ce mod. Ce mod a besoin d’un autre mod « SkyUI » qui ne peut pas être posé.' });
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 5, nom: 'Mod Epic' })).toBe(false);
    expect(f.informer).toHaveBeenCalledTimes(1);
    expect(f.informer.mock.calls[0]).toEqual(['🧩 Mod Epic', expect.stringContaining('« SkyUI »')]);
    expect(f.accordSteam).not.toHaveBeenCalled();
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(f.journal).toEqual([]);
  });

  it('les facultatifs décochés par défaut ne sont ni préparés ni posés ; le requis annoncé ne redemande rien', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 102004 ? prepPreset() : prep(mod, mod + 1)));
    f.plan.mockImplementation(planPreset);
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 102004, nom: 'Sharp and Colorful' })).toBe(true);
    expect(f.journal).toEqual(['obtenir 102004', 'plan 102004', 'obtenir 12604', 'plan 12604', 'poser 12604', 'poser 102004']);
    // UN seul oui : le requis annoncé dans l'accord n'ouvre pas de seconde fenêtre.
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    const a = f.accords[0];
    expect(a.lignes.length).toBeLessThanOrEqual(4);
    // 3 à 25 secondes servies : « moins d’une minute » ; la taille servie (mod et outils) + SkyUI requis (2 Mo).
    // La durée servie ne compte pas SkyUI (Q4) : dit.
    expect(a.lignes[0]).toBe('⬇ « Sharp and Colorful » : 6 Mo à télécharger · ⏱ moins d’une minute (sans les mods ajoutés).');
    expect(a.lignes.join('\n')).toContain('« SkyUI »');
    // touche_parties: false → rien des parties dans les lignes ; l'abri, lui, est QUAND MÊME fait avant chaque pose.
    expect(a.lignes.join('\n')).not.toMatch(/parties/);
    expect(f.abri).toHaveBeenCalledTimes(2);
    for (const c of f.abri.mock.calls) expect(c[1]).toBe('avant_mod');
    expect(a.elements).toEqual([
      expect.objectContaining({ valeur: 31001, coche: false }),
      expect.objectContaining({ valeur: null, coche: null, detail: 'Pas sur Epic.' }),
    ]);
  });

  it('un facultatif coché est préparé et posé avant le mod, sans seconde question', async () => {
    f.cochesAccord = [31001];
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 102004 ? prepPreset() : prep(mod, mod + 1)));
    f.plan.mockImplementation(planPreset);
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 102004, nom: 'Sharp and Colorful' })).toBe(true);
    expect(f.journal).toEqual(['obtenir 102004', 'plan 102004', 'obtenir 12604', 'plan 12604', 'obtenir 31001', 'plan 31001', 'poser 12604', 'poser 31001', 'poser 102004']);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
  });

  it('un prérequis que son plan refuse : dit au nom du mod, RIEN n’est préparé pour lui ni posé', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) =>
      mod === 4198
        ? prep(4198, 184341, [{ mod_id: 2380, nom: 'RED4ext', essentiel: true, deja_pose: false, fichier: fichier(176919) }])
        : { ...prep(2380, 176919), refus: 'Firehouse refuse de poser ce mod. Pas pour ce jeu.' },
    );
    f.plan.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 4198 ? pret('7d73287e', { prerequis: [{ mod_id: 2380, file_id: null }] }) : pret('aa000001')));
    expect(await installerModNexus(12, 'cyberpunk2077', { mod_id: 4198, nom: 'ArchiveXL' })).toBe(false);
    expect(f.journal).toEqual(['obtenir 4198', 'plan 4198']);
    expect(f.poser).not.toHaveBeenCalled();
    expect(String(f.informer.mock.calls.at(-1)?.[1])).toContain('Pas pour ce jeu.');
    expect(f.informer.mock.calls.at(-1)?.[0]).toBe('🧩 ArchiveXL');
  });

  it('un plan changé (409) qui garde un facultatif non choisi continue sans question', async () => {
    f.preparer.mockImplementation(async (_id: number, _d: string, mod: number) => (mod === 102004 ? prepPreset() : prep(mod, mod + 1)));
    f.plan.mockImplementation(planPreset);
    const nouveau = pret('c171', { signature: 'sig-c170', prerequis: [{ mod_id: 12604, file_id: null }, { mod_id: 31001, file_id: null, facultatif: true }] });
    f.telecharger.mockImplementation(async (_id: number, _d: string, o: { modId: number; revisionPlan: string }) =>
      o.modId === 102004 && o.revisionPlan === 'c170' ? { etat: 'plan_change', plan: nouveau } : { etat: 'pret' },
    );
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 102004, nom: 'Sharp and Colorful' })).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(f.poser.mock.calls.at(-1)?.[2]).toMatchObject({ modId: 102004, revisionPlan: 'c171' });
  });

  it('touche_parties : le motif servi (true), la phrase prudente d’avant (absent)', async () => {
    f.preparer.mockResolvedValue({ ...prep(1, 2), touche_parties: true, touche_parties_motif: 'Ce mod ajoute des quêtes : tes parties le gardent.' });
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Quêtes' })).toBe(true);
    // L'abri dit au CONDITIONNEL : il n'est fait que si Frogtend sait où sont les parties.
    expect(f.accords[0].lignes.join('\n')).toContain('💾 Ce mod ajoute des quêtes : tes parties le gardent. Tes parties sont mises à l’abri quand Frogtend sait où elles sont (jeu installé par Frogtend).');
    expect(f.accords[0].lignes.join('\n')).not.toContain('mises à l’abri avant');
    f.accords = [];
    f.preparer.mockResolvedValue(prep(1, 2));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Quêtes' })).toBe(true);
    // Une seule mention de « Tes parties ».
    expect(f.accords[0].lignes.join('\n')).toContain('💾 Tes parties : Attention aux parties. Elles sont mises à l’abri quand Frogtend sait où elles sont (jeu installé par Frogtend).');
    expect(f.accords[0].lignes.join('\n').match(/Tes parties/g)).toHaveLength(1);
    // L'abri, lui, est TOUJOURS fait (sauvegardes sacrées).
    expect(f.abri).toHaveBeenCalledTimes(2);
  });
});

describe('MS3a : relecture des experts (14/12)', () => {
  it('des alertes : le focus d’office va sur « Annuler » ; sans alerte, sur le oui', async () => {
    f.preparer.mockResolvedValue({ ...prep(1, 2), avertissement_pose: 'Désactive le nuage avant.' });
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Q' })).toBe(true);
    expect(f.accords[0].focusAnnuler).toBe(true);
    f.accords = [];
    f.preparer.mockResolvedValue(prep(1, 2));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Q' })).toBe(true);
    expect(f.accords[0].alertes).toEqual([]);
    expect(f.accords[0].focusAnnuler).toBe(false);
  });

  it('lot LO : le lanceur de la boutique ouvert est dit en UNE ligne, jamais en alerte (le focus reste sur le oui)', async () => {
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Jeu', boutique: { source: 'steam', cle: '489830' } } } };
    f.accordSteam.mockResolvedValue({ accepte: true, ligne: null });
    f.lanceur.mockResolvedValue('Steam');
    f.preparer.mockResolvedValue(prep(1, 2));
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Q' })).toBe(true);
    expect(f.lanceur).toHaveBeenCalledWith(12);
    const ligne = 'ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant l’installation.';
    expect(f.accords[0].lignes.at(-1)).toBe(ligne);
    expect(f.accords[0].alertes).toEqual([]);
    expect(f.accords[0].focusAnnuler).toBe(false);
    expect(f.poser).toHaveBeenCalled();
  });

  it('lot LO : avec une VRAIE alerte déjà là, la ligne ℹ reste dans les lignes (le focus sur « Annuler » vient de l’alerte seule)', async () => {
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Jeu', boutique: { source: 'epic', cle: 'x' } } } };
    f.accordSteam.mockResolvedValue({ accepte: true, ligne: null });
    f.lanceur.mockResolvedValue('Epic Games Launcher');
    f.preparer.mockResolvedValue({ ...prep(1, 2), avertissement_pose: 'Désactive le nuage avant.' });
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Q' })).toBe(true);
    expect(f.accords[0].alertes).toEqual(['⚠ Désactive le nuage avant.']);
    expect(f.accords[0].lignes.at(-1)).toBe('ℹ Epic Games Launcher est ouvert : évite de mettre le jeu à jour dans Epic Games Launcher pendant l’installation.');
    expect(f.accords[0].focusAnnuler).toBe(true);
  });

  it('lot LO : un jeu sans boutique ne cherche pas de lanceur ; la commande en échec : l’accord sans la ligne', async () => {
    f.preparer.mockResolvedValue(prep(1, 2));
    f.plan.mockResolvedValue(pret('r'));
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Q' })).toBe(true);
    expect(f.lanceur).not.toHaveBeenCalled();
    expect(f.accords[0].lignes.join('\n')).not.toContain('est ouvert');
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Jeu', boutique: { source: 'epic', cle: 'x' } } } };
    f.accordSteam.mockResolvedValue({ accepte: true, ligne: null });
    f.lanceur.mockRejectedValue({ sorte: 'disque', motif: 'relevé impossible' });
    f.accords = [];
    expect(await installerModNexus(12, 'skyrimspecialedition', { mod_id: 1, nom: 'Q' })).toBe(true);
    expect(f.lanceur).toHaveBeenCalledTimes(1);
    expect(f.accords[0].lignes.join('\n')).not.toContain('est ouvert');
  });

  it('un attendu posable sans fichier dit (file_id nul) n’est pas annoncé : sa question chiffrée reviendra', () => {
    const a = (mod_id: number, besoin: 'requis' | 'facultatif', file_id: number | null) => ({ mod_id, nom: 'X', file_id, taille_octets: null, besoin, etat: 'posable' as const, motif: null });
    const r = annoncesDeLAccord({ ...prep(1, 2), prerequis_attendus: [a(10, 'requis', 5), a(11, 'requis', null), a(12, 'facultatif', null), a(13, 'facultatif', 7)] }, [12]);
    expect([...r.annonces]).toEqual([[10, 5]]);
    // Le facultatif coché sans fichier reste VOULU (il sera préparé, avec sa question) ; le non coché ne l'est jamais.
    expect([...(r.facultatifsOui ?? [])]).toEqual([12]);
    expect([...(r.facultatifsNon ?? [])]).toEqual([13]);
  });
});
