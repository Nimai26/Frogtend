// 📦 M4a : « Installer ce pack » (contrat 1.64) sur le plan RÉEL de Skyrim SE (Firehouse 4.49.0) — UN accord, la
// préparation de chaque élément avec les routes existantes, les choix faits une fois et gardés dans le pack, le second
// accord seulement sur un conflit nouveau, la pose en UNE occupation et UN abri (outils seuls d'abord, puis les mods dans
// l'ordre, chaque élément avec `pack: true`), un élément qui échoue sauté sans arrêter les autres, le jeu toujours rendu.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ElementPlanPackPc, OutilModPc, PackModsPc, PlanModPc, PlanPackPc } from '$lib/api';
import type { ReponseRappel } from '$lib/dialogues/fomod';
import planReel from '../../../src-tauri/fixtures/nexus164/pack-1-plan-200.json';
import pack1 from '../../../src-tauri/fixtures/nexus164/pack-1-200.json';

const f = vi.hoisted(() => ({
  journal: [] as string[],
  packPlan: vi.fn(),
  noterChoix: vi.fn(),
  obtenir: vi.fn(async (..._a: unknown[]) => {}),
  plan: vi.fn(),
  telecharger: vi.fn(async (..._a: unknown[]) => ({ etat: 'pret' })),
  poser: vi.fn(),
  outils: vi.fn(async (..._a: unknown[]): Promise<{ poses: string[]; refuses: { cle: string; motif: string }[] }> => ({ poses: ['reshade'], refuses: [] })),
  debut: vi.fn(async (..._a: unknown[]) => {}),
  fin: vi.fn(async (..._a: unknown[]) => true),
  installes: vi.fn(async (..._a: unknown[]) => [] as unknown[]),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  fomod: vi.fn(),
  choisir: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'tout'),
  copieAProposer: vi.fn(async (..._a: unknown[]): Promise<number | null | false> => false),
  outilsTelecharger: vi.fn(async (..._a: unknown[]) => {}),
  abri: vi.fn(async (_id: number, _op: string, faire: () => Promise<unknown>) => {
    f.journal.push('abri');
    return faire();
  }),
  accordSteam: vi.fn(async (..._a: unknown[]): Promise<{ accepte: boolean; ligne: string | null } | null> => ({ accepte: false, ligne: null })),
  copie: vi.fn(async (..._a: unknown[]) => true),
}));
const simu = vi.hoisted(() => ({ jeux: {} as Record<number, unknown> }));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${Math.round(o / 1024)} Ko`,
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e,
  api: {
    modsPcPackOutilsTelecharger: (...a: unknown[]) => {
      f.journal.push(`outils telecharger ${(a[2] as string[]).join(',')}`);
      return f.outilsTelecharger(...a);
    },
    modsPcPackPlan: (...a: unknown[]) => {
      f.journal.push('plan du pack');
      return f.packPlan(...a);
    },
    modsPcPackNoterChoix: (...a: unknown[]) => {
      f.journal.push(`choix gardés ${a[4]}`);
      return f.noterChoix(...a);
    },
    modsPcObtenir: (...a: unknown[]) => {
      f.journal.push(`obtenir ${a[2]}`);
      return f.obtenir(...a);
    },
    modsPcPlan: (...a: unknown[]) => f.plan(...a),
    modsPcPreparer: vi.fn(),
    modsPcTelecharger: (...a: unknown[]) => {
      f.journal.push(`telecharger ${(a[2] as { modId: number }).modId}`);
      return f.telecharger(...a);
    },
    modsPcPoser: (...a: unknown[]) => {
      f.journal.push(`poser ${(a[2] as { modId: number }).modId}`);
      return f.poser(...a);
    },
    modsPcPackOutils: (...a: unknown[]) => {
      f.journal.push(`outils ${(a[2] as string[]).join(',')}`);
      return f.outils(...a);
    },
    modsPcPackDebut: (...a: unknown[]) => {
      f.journal.push('debut');
      return f.debut(...a);
    },
    modsPcPackFin: (...a: unknown[]) => {
      f.journal.push('fin');
      return f.fin(...a);
    },
    modsInstalles: (...a: unknown[]) => f.installes(...a),
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  informer: (...a: unknown[]) => f.informer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  toastProgres: () => 1,
  fermerToast: () => {},
  choisirFomod: (...a: unknown[]) => f.fomod(...a),
  choisir: (...a: unknown[]) => f.choisir(...a),
}));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => false }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (...a: unknown[]) => f.abri(...(a as Parameters<typeof f.abri>)) }));
vi.mock('$lib/parties/parties', () => ({ aDesEmplacements: () => true }));
vi.mock('./cheatengine', () => ({ accordModSteam: (...a: unknown[]) => f.accordSteam(...a) }));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: (...a: unknown[]) => f.copie(...a), copieAProposer: (...a: unknown[]) => f.copieAProposer(...a) }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>) => travail(7) }));

import { CASE_MAJ_OUTILS, installerPack, TEXTE_PACK_CHANGE } from './installPack';

const outil = (cle: string, etat: OutilModPc['etat']): OutilModPc => ({
  cle,
  nom: cle === 'reshade' ? 'ReShade' : cle,
  role: '',
  version: '6.8.0',
  revision: 'r1',
  taille: 1024,
  place: 2048,
  duree_min: 1,
  duree_max: 1,
  avertissements: [],
  etat,
  version_posee: null,
});

/** Le plan réel du pack 1, complété comme le cœur le complète. */
function planVu(x: Partial<PlanPackPc> = {}, maj: (l: ElementPlanPackPc[]) => void = () => {}): PlanPackPc {
  const r = planReel as unknown as Record<string, unknown> & { elements: Record<string, unknown>[] };
  const elements = r.elements.map((e) => ({
    index: e.index,
    sorte: e.sorte,
    mod_id: e.mod_id ?? null,
    cle: e.cle ?? null,
    nom: e.nom,
    etat: e.etat,
    motif: e.motif ?? null,
    revision_plan: e.revision_plan ?? null,
    file_id_retenu: e.file_id_retenu ?? null,
    taille_octets: e.taille_octets ?? null,
    taille_decompressee: null,
    outils: e.outils ?? [],
    outils_attendus: [],
    avertissements: e.avertissements ?? [],
    a_la_main: [],
    // Les prérequis de Sharp (hors du pack) sont déjà posés dans ce scénario : le plan les ignore.
    prerequis: [],
    compatibilite: null,
    deja_pose: false,
    choix: null,
    file_id_epingle: null,
  })) as unknown as ElementPlanPackPc[];
  maj(elements);
  return {
    pack: { ...(pack1.pack as unknown as PackModsPc), revision: r.pack_revision as string, a_moi: true, elements: [] },
    pack_revision: r.pack_revision as string,
    elements,
    outils: ['reshade', 'reshade_shaders', 'reshade_fx_sweetfx', 'reshade_fx_astrayfx'].map((c) => outil(c, 'a_poser')),
    outils_inconnus: [],
    prerequis_ajoutes: [],
    prerequis_dans_le_pack: [],
    taille_totale_octets: r.taille_totale_octets as number,
    place_disque_octets: r.place_disque_octets as number,
    duree_min: 5,
    duree_max: 5,
    avertissements: r.avertissements as PlanPackPc['avertissements'],
    a_la_main: [],
    installable: true,
    version_pack: null,
    version_ici: '1.6.1170.0',
    version_reconnue: null,
    gestionnaire: 'frogtend',
    a_confirmer: false,
    sauvegardes: null,
    avertissement_pose: null,
    ...x,
  };
}

const pret = (revision: string, x: Partial<Extract<PlanModPc, { etat: 'pret' }>> = {}): PlanModPc => ({
  etat: 'pret',
  revision_plan: revision,
  taille_decompressee: 1000,
  prerequis: [],
  compatibilite: null,
  signature: `sig-${revision}`,
  outils: [],
  avertissements: [],
  a_la_main: [],
  ...x,
});
const AU_CHOIX: PlanModPc = { etat: 'a_choisir', fomod: { etapes: [{ titre_fr: 'Options', selection: 'une', choix: [{ id: 'c81dad3db', libelle_fr: 'Tout', conseille: true }] }] } };
const pose = { etat: 'pose', bilan: { ajoutes: 2, remplaces: 0, identiques: 0 } };

beforeEach(() => {
  simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Skyrim', boutique: null } } };
  f.journal = [];
  f.packPlan.mockImplementation(async () => planVu());
  f.outils.mockImplementation(async () => ({ poses: ['reshade'], refuses: [] }));
  f.noterChoix.mockImplementation(async () => ({ etat: 'fait', pack: { ...pack1.pack, revision: 'a1b2c3d4e5f6' } }));
  f.plan.mockImplementation(async (_i: number, _d: string, modId: number, _f: number, choix: string[] | null) => {
    if (modId === 173) return choix ? pret('27bd615c') : AU_CHOIX;
    if (modId === 102004) return pret('de455d2d', { outils: [outil('reshade', 'deja_pose')], preset: true });
    return pret(`r${modId}`);
  });
  f.poser.mockImplementation(async () => pose);
  f.choisir.mockImplementation(async () => 'tout');
  f.copieAProposer.mockImplementation(async () => false);
  f.fomod.mockImplementation(async (_t: string, o: { rappel: (c: string[]) => Promise<ReponseRappel> }) => {
    expect(await o.rappel(['c81dad3db'])).toEqual({ sorte: 'fini' });
    return ['c81dad3db'];
  });
});
afterEach(() => vi.clearAllMocks());

describe('installer un pack', () => {
  it('un anti-triche connu (Seb, 08/12), même hors boutique : permis, UNE ligne dans l’accord unique, l’accord passé au cœur', async () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.accordSteam.mockImplementationOnce(async () => ({ accepte: true, ligne: phrase }));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.accordSteam).toHaveBeenCalledWith(12, false, 'skyrimspecialedition');
    expect(f.choisir).toHaveBeenCalledTimes(1);
    expect(String(f.choisir.mock.calls[0][2]).split('\n\n').filter((l) => l.includes('anti-triche'))).toEqual([`🛡 ${phrase}`]);
    expect(f.debut.mock.calls[0][2]).toBe(true);
  });

  it('le pack réel de Skyrim : UN accord, les choix gardés dans le pack, un abri, outils d’abord, puis les mods dans l’ordre', async () => {
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    // Contrat 1.67 : le cœur revérifie le risque d'après le savoir du DOMAINE du pack.
    expect(f.debut.mock.calls[0][3]).toBe('skyrimspecialedition');
    // Un seul oui (l'accord unique, avec ses boutons) : aucune autre question, une seule fenêtre à la fin (le bilan).
    expect(f.choisir).toHaveBeenCalledTimes(1);
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(String(f.choisir.mock.calls[0][2])).toContain('🧩 À choisir une fois');
    expect((f.choisir.mock.calls[0][1] as { libelle: string }[]).map((o) => o.libelle)).toEqual(['⬇ Tout installer']);
    expect(f.informer).toHaveBeenCalledTimes(1);
    expect(f.journal).toEqual([
      'plan du pack',
      'obtenir 102004',
      'obtenir 173',
      'choix gardés 1',
      'obtenir 12604',
      // SkyUI était « à obtenir » : le plan du pack est relu (même révision, créée par Frogtend : pas de question).
      'plan du pack',
      // TOUTES les archives avant de tenir le jeu.
      'outils telecharger reshade',
      'telecharger 102004',
      'telecharger 173',
      'telecharger 12604',
      'abri',
      'debut',
      'outils reshade',
      'poser 102004',
      'poser 173',
      'poser 12604',
      'fin',
    ]);
    expect(f.fin.mock.calls[0]).toEqual([12, 'seb']);
    // Les téléchargements AVANT le début (le jeu pas encore tenu) ; les poses dans le pack.
    for (const c of f.telecharger.mock.calls) expect((c[2] as { pack?: boolean }).pack).toBeFalsy();
    // Les choix gardés dans le pack : la révision LUE, l'élément n° 1 (index), le mod 173.
    expect(f.noterChoix.mock.calls[0].slice(2)).toEqual(['1', 'f019df4d8752', 1, 173, ['c81dad3db'], 'seb']);
    // Chaque pose : dans le pack (le jeu tenu, ses parties déjà à l'abri).
    for (const c of f.poser.mock.calls) expect(c[2]).toMatchObject({ pack: true, profil: 'seb' });
    expect(f.poser.mock.calls[1][2]).toMatchObject({ modId: 173, choix: ['c81dad3db'], revisionPlan: '27bd615c' });
    // L'outil seul du pack : accepté à sa révision.
    expect(f.outils.mock.calls[0].slice(2, 5)).toEqual([['reshade'], ['reshade@r1'], []]);
    expect(b).toEqual({
      poses: ['ReShade', 'Sharp and Colorful ReShade preset', 'Immersive Citizens - AI Overhaul', 'SkyUI'],
      deja: [],
      sautes: [{ nom: 'Ubermut preset', motif: "un seul preset par jeu (déjà l'élément n° 1)" }],
      aActiver: [],
    });
    expect((f.informer.mock.calls.at(-1)?.[1] as string) ?? '').toContain('⏭ Sauté');
  });

  it('des choix déjà gardés dans le pack : aucune fenêtre de choix, rien à réenregistrer', async () => {
    f.packPlan.mockImplementation(async () => planVu({}, (l) => (l[1].choix = ['c81dad3db'])));
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.fomod).not.toHaveBeenCalled();
    expect(f.noterChoix).not.toHaveBeenCalled();
    expect(f.plan.mock.calls.find((c) => c[2] === 173 && c[4])?.slice(4, 6)).toEqual([['c81dad3db'], ['c81dad3db']]);
    expect(f.poser.mock.calls.find((c) => (c[2] as { modId: number }).modId === 173)?.[2]).toMatchObject({ choix: ['c81dad3db'] });
  });

  it('le pack change chez Firehouse pendant les choix : arrêt, rien téléchargé ni posé, l’accord à redonner', async () => {
    f.noterChoix.mockImplementation(async () => ({ etat: 'pack_change', detail: 'le pack a changé', pack: pack1.pack }));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_PACK_CHANGE);
    expect(f.telecharger).not.toHaveBeenCalled();
    expect(f.debut).not.toHaveBeenCalled();
  });

  it('relu après la préparation avec une AUTRE révision : arrêt avant tout téléchargement', async () => {
    let n = 0;
    f.packPlan.mockImplementation(async () => (n++ ? planVu({ pack_revision: 'autrerevision' }) : planVu()));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_PACK_CHANGE);
    expect(f.telecharger).not.toHaveBeenCalled();
  });

  it('un conflit NOUVEAU après la préparation : le seul second accord ; accepté, l’élément est sauté et le reste posé', async () => {
    let n = 0;
    f.packPlan.mockImplementation(async () =>
      n++ ? planVu({ pack_revision: 'a1b2c3d4e5f6' }, (l) => Object.assign(l[3], { etat: 'refuse', motif: 'même fichier que l’élément n° 1' })) : planVu(),
    );
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(f.confirmer.mock.calls[0][1]).toMatchObject({ libelleValider: '⬇ Continuer sans eux' });
    expect(f.journal).not.toContain('poser 12604');
    expect(b?.sautes).toContainEqual({ nom: 'SkyUI', motif: 'même fichier que l’élément n° 1' });
    // Refusé : rien n'est posé.
    f.journal = [];
    n = 0;
    f.confirmer.mockImplementation(async (t: unknown) => !String(t).startsWith('⚠'));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.journal.some((x) => x.startsWith('poser'))).toBe(false);
  });

  it('un plan prêt qui apporte un outil PAS annoncé : la seconde question ; refusée, cet élément seul est sauté', async () => {
    const base = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (...a: unknown[]) => (a[2] === 12604 ? pret('r12604', { outils: [outil('reframework', 'a_poser')] }) : base(...(a as Parameters<typeof base>))));
    f.confirmer.mockImplementation(async (t: unknown) => !String(t).startsWith('🧰'));
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(String(f.confirmer.mock.calls[0][0])).toBe('🧰 Avant d’installer « SkyUI »');
    expect(f.journal).not.toContain('poser 12604');
    expect(f.journal).toContain('poser 173');
    expect(b?.sautes.map((s) => s.nom)).toContain('SkyUI');
  });

  it('une compatibilité douteuse dite dans l’accord unique n’est pas redemandée ; acceptée, elle est passée au cœur', async () => {
    const douteuse = { compatible: false, certitude: 'moyenne', raison: 'vieux fichier' };
    f.packPlan.mockImplementation(async () => planVu({}, (l) => (l[3].compatibilite = douteuse)));
    const base = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (...a: unknown[]) => (a[2] === 12604 ? pret('r12604', { compatibilite: douteuse }) : base(...(a as Parameters<typeof base>))));
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(String(f.choisir.mock.calls[0][2])).toContain('« SkyUI » ne marche sans doute pas avec ta version du jeu (vieux fichier)');
    expect(f.poser.mock.calls.find((c) => (c[2] as { modId: number }).modId === 12604)?.[2]).toMatchObject({ avertissementAccepte: true });
  });

  it('un élément qui échoue à la pose est sauté avec sa raison, les autres continuent, le jeu est rendu', async () => {
    f.poser.mockImplementation(async (_i: number, _d: string, p: { modId: number }) => {
      if (p.modId === 173) throw { sorte: 'refus', motif: 'Le jeu est ouvert : ferme-le avant de poser un mod.' };
      return pose;
    });
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.journal).toContain('poser 12604');
    expect(f.journal.at(-1)).toBe('fin');
    expect(b?.sautes.map((s) => s.nom)).toContain('Immersive Citizens - AI Overhaul');
    expect(b?.poses).toContain('SkyUI');
  });

  it('un trainer du pack refusé par le cœur (jeu à anti-triche, Seb 08/12) : dit dans le bilan, les mods continuent', async () => {
    const motif = 'Ce jeu a un anti-triche (BattlEye) : le trainer n’est pas permis. Rien n’est installé ni lancé.';
    f.outils.mockImplementation(async () => ({ poses: [], refuses: [{ cle: 'reshade', motif }] }));
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(b?.sautes).toContainEqual({ nom: 'ReShade', motif });
    expect(b?.poses).not.toContain('ReShade');
    expect(b?.deja).not.toContain('ReShade');
    expect(f.journal).toContain('poser 102004');
    expect(f.fin).toHaveBeenCalledTimes(1);
  });

  it('les outils seuls en échec sont dits, les mods continuent ; une erreur imprévue rend quand même le jeu', async () => {
    f.outils.mockImplementation(async () => {
      throw { sorte: 'refus', motif: 'ReShade n’est proposé que pour les jeux 64 bits.' };
    });
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(b?.sautes).toContainEqual({ nom: 'ReShade', motif: 'ReShade n’est proposé que pour les jeux 64 bits.' });
    expect(f.journal).toContain('poser 102004');
    expect(f.fin).toHaveBeenCalledTimes(1);
  });

  it('rien à installer : dit, aucune question ; l’abri refusé : rien n’est posé ; « Annuler » à l’accord : rien', async () => {
    f.packPlan.mockImplementation(async () => planVu({ installable: false }));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.choisir).not.toHaveBeenCalled();
    expect(String(f.informer.mock.calls[0][1])).toContain('Rien à installer');
    f.packPlan.mockImplementation(async () => planVu());
    f.abri.mockImplementationOnce(async () => undefined as unknown as Promise<unknown>);
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.poser).not.toHaveBeenCalled();
    expect(f.fin).not.toHaveBeenCalled();
    f.journal = [];
    f.copie.mockClear();
    f.choisir.mockImplementationOnce(async () => null);
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.journal).toEqual(['plan du pack']);
    expect(f.copie).not.toHaveBeenCalled();
  });

  it('un pack qui n’est pas à moi : les choix servent pour cette fois (dit), rien n’est écrit dans le pack', async () => {
    f.packPlan.mockImplementation(async () => {
      const p = planVu();
      p.pack.a_moi = false;
      return p;
    });
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.noterChoix).not.toHaveBeenCalled();
    expect(f.toast.mock.calls.some((c) => String(c[0]).includes('copie-le dans tes packs'))).toBe(true);
    expect(f.journal).toContain('poser 173');
  });

  it('la copie du jeu se décide DANS l’accord (trois boutons) : aucune autre question', async () => {
    f.copieAProposer.mockImplementation(async () => 2 * 1024 * 1024);
    f.choisir.mockImplementation(async () => 'copier');
    await installerPack(12, 'skyrimspecialedition', '1');
    const options = (f.choisir.mock.calls[0][1] as { libelle: string; premier?: boolean }[]).map((o) => o.libelle);
    expect(options).toEqual(['⬇ Copier le jeu puis tout installer (2048 Ko)', '⬇ Tout installer sans copie']);
    expect(f.copie.mock.calls[0]).toEqual([12, 'copier']);
    f.copie.mockClear();
    f.choisir.mockImplementation(async () => 'sans_copie');
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.copie.mock.calls[0]).toEqual([12, 'sans_copie']);
  });

  it('un outil déjà posé avec une nouvelle version : GARDÉ par défaut, une seule case dans l’accord pour le mettre à jour', async () => {
    const avecMaj = () => {
      const pl = planVu();
      pl.outils[0] = { ...pl.outils[0], etat: 'mise_a_jour', version_posee: '6.7.0' };
      return pl;
    };
    f.packPlan.mockImplementation(async () => avecMaj());
    await installerPack(12, 'skyrimspecialedition', '1');
    const o = f.choisir.mock.calls[0][3] as { case?: { libelle: string; coche: boolean } };
    expect(o.case).toMatchObject({ libelle: CASE_MAJ_OUTILS, coche: false });
    expect(String(f.choisir.mock.calls[0][2])).toContain('Frogtend garde les outils déjà posés');
    // Gardé : l'outil seul n'est ni téléchargé ni posé, aucune question par outil.
    expect(f.journal.some((x) => x.startsWith('outils'))).toBe(false);
    expect(f.choisir).toHaveBeenCalledTimes(1);
    // Case cochée : sa mise à jour est acceptée (une seule décision).
    f.journal = [];
    f.choisir.mockImplementation(async (...a: unknown[]) => {
      (a[3] as { case: { changer: (v: boolean) => void } }).case.changer(true);
      return 'tout';
    });
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.outilsTelecharger.mock.calls[0].slice(2, 5)).toEqual([['reshade'], ['reshade@r1'], ['reshade']]);
    expect(f.outils.mock.calls.at(-1)?.slice(2, 5)).toEqual([['reshade'], ['reshade@r1'], ['reshade']]);
  });

  it('un élément arrêté pendant la préparation : pas de fenêtre, sa VRAIE raison dans le bilan ; ceux qui en ont besoin sautés aussi', async () => {
    f.packPlan.mockImplementation(async () => planVu({}, (l) => (l[0].prerequis = [12604])));
    const base = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (...a: unknown[]) =>
      a[2] === 12604 ? { etat: 'arret', message: 'Firehouse refuse de poser ce mod. Il est trop vieux.', cause: 'refuse' } : base(...(a as Parameters<typeof base>)),
    );
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    // Une seule fenêtre : le bilan.
    expect(f.informer).toHaveBeenCalledTimes(1);
    expect(b?.sautes).toContainEqual({ nom: 'SkyUI', motif: 'Firehouse refuse de poser ce mod. Il est trop vieux.' });
    // Sharp avait besoin de SkyUI (élément du pack) : sauté sans question, sans rien préparer.
    expect(b?.sautes).toContainEqual({ nom: 'Sharp and Colorful ReShade preset', motif: 'il a besoin de « SkyUI », qui n’a pas pu être préparé' });
    expect(f.journal).not.toContain('obtenir 102004');
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(f.journal).toContain('poser 173');
  });

  it('un téléchargement en échec : l’élément sauté avec sa raison, AVANT de tenir le jeu ; un jeton refusé n’est jamais avalé', async () => {
    f.telecharger.mockImplementation(async (...a: unknown[]) => {
      if ((a[2] as { modId: number }).modId === 12604) throw { sorte: 'reseau', motif: 'Pas de réseau.' };
      return { etat: 'pret' };
    });
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(b?.sautes).toContainEqual({ nom: 'SkyUI', motif: 'Pas de réseau.' });
    expect(f.journal).not.toContain('poser 12604');
    expect(f.journal.indexOf('telecharger 12604')).toBeLessThan(f.journal.indexOf('debut'));
    // Un jeton refusé à la relecture du plan : dit (refusé), jamais pris pour « relecture impossible ».
    f.telecharger.mockImplementation(async () => ({ etat: 'pret' }));
    let n = 0;
    f.packPlan.mockImplementation(async () => {
      if (n++) throw { sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton.' };
      return planVu();
    });
    f.journal = [];
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.journal).not.toContain('debut');
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('Firehouse refuse le jeton.');
  });

  it('MS3a : un prérequis FACULTATIF pas reçu ne fait jamais sauter le preset ; un requis pas reçu, si', async () => {
    for (const facultatif of [true, false]) {
      f.journal = [];
      f.plan.mockImplementation(async (_i: number, _d: string, modId: number, _f: number, choix: string[] | null) => {
        if (modId === 173) return choix ? pret('27bd615c') : AU_CHOIX;
        if (modId === 102004) return pret('de455d2d', { outils: [outil('reshade', 'deja_pose')], preset: true, prerequis: [{ mod_id: 12604, file_id: null, facultatif }] });
        return pret(`r${modId}`);
      });
      f.telecharger.mockImplementation(async (...a: unknown[]) => {
        if ((a[2] as { modId: number }).modId === 12604) throw { sorte: 'reseau', motif: 'Pas de réseau.' };
        return { etat: 'pret' };
      });
      const b = await installerPack(12, 'skyrimspecialedition', '1');
      expect(b?.sautes).toContainEqual({ nom: 'SkyUI', motif: 'Pas de réseau.' });
      if (facultatif) expect(f.journal).toContain('poser 102004');
      else expect(f.journal).not.toContain('poser 102004');
    }
  });

  it('un mod déjà posé par Frogtend n’est ni préparé ni reposé ; un jeu de boutique : le risque d’abord', async () => {
    f.packPlan.mockImplementation(async () => planVu({}, (l) => (l[3].deja_pose = true)));
    f.installes.mockImplementation(async () => [{ etat: 'installe', domaine: 'skyrimspecialedition', mod_id: 12604 }]);
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.journal).not.toContain('obtenir 12604');
    expect(f.journal).not.toContain('poser 12604');
    expect(b?.deja).toEqual(['SkyUI']);
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/S', boutique: { source: 'steam' } } } };
    f.accordSteam.mockImplementationOnce(async () => null);
    f.journal = [];
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.journal).toEqual([]);
  });
});
