// 📦 M4a : « Installer ce pack » (contrat 1.64) sur le plan RÉEL de Skyrim SE (Firehouse 4.49.0) — UN accord, la
// préparation de chaque élément avec les routes existantes, les choix faits une fois et gardés dans le pack, le second
// accord seulement sur un conflit nouveau, la pose en UNE occupation et UN abri (outils seuls d'abord, puis les mods dans
// l'ordre, chaque élément avec `pack: true`), un élément qui échoue sauté sans arrêter les autres, le jeu toujours rendu.
// MS3c (contrat 1.71) : le preset au choix avant l'accord, l'accord COURT (fenêtre `accord`), jamais de copie du jeu
// (Seb, 15/12 : les tests de la copie dans l'accord ont été remplacés), UNE fenêtre de progression avec Annuler.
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
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  accord: vi.fn(async (..._a: unknown[]): Promise<unknown[] | null> => []),
  toastProgres: vi.fn((..._a: unknown[]) => 1),
  titres: [] as string[],
  messages: [] as string[],
  fermees: 0,
  annuler: null as null | (() => void),
  progres: vi.fn(async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>, ..._r: unknown[]) => travail(7)),
  preparer: vi.fn(),
  copieAProposer: vi.fn(async (..._a: unknown[]): Promise<number | null | false> => false),
  outilsTelecharger: vi.fn(async (..._a: unknown[]) => {}),
  abri: vi.fn(async (_id: number, _op: string, faire: () => Promise<unknown>) => {
    f.journal.push('abri');
    return faire();
  }),
  accordSteam: vi.fn(async (..._a: unknown[]): Promise<{ accepte: boolean; ligne: string | null } | null> => ({ accepte: false, ligne: null })),
  copie: vi.fn(async (..._a: unknown[]) => true),
  /** Lot LO : le lanceur de la boutique du jeu ouvert (`null` : fermé). */
  lanceur: vi.fn(async (..._a: unknown[]): Promise<string | null> => null),
}));
const simu = vi.hoisted(() => ({ jeux: {} as Record<number, unknown> }));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${Math.round(o / 1024)} Ko`,
  adresseVignetteMod: (d: string, m: number, e: string, l: number) => `http://vignette.localhost/${d}/${m}/${e}?largeur=${l}`,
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
    modsPcPreparer: (...a: unknown[]) => f.preparer(...a),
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
    lanceurDuJeuOuvert: (...a: unknown[]) => f.lanceur(...a),
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  informer: (...a: unknown[]) => f.informer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  toastProgres: (...a: unknown[]) => f.toastProgres(...a),
  fermerToast: () => {},
  choisirFomod: (...a: unknown[]) => f.fomod(...a),
  choisir: (...a: unknown[]) => f.choisir(...a),
  accord: (...a: unknown[]) => f.accord(...a),
  attente: (titre: string, o: { surAnnuler?: () => void }) => {
    f.titres.push(titre);
    f.annuler = o.surAnnuler ?? null;
    return {
      maj: (t?: string, m?: string) => {
        if (t !== undefined) f.titres.push(t);
        if (m !== undefined) f.messages.push(m);
      },
      arret: () => {},
      retablir: () => {},
      fermer: () => f.fermees++,
      enArret: () => false,
    };
  },
}));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => false }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (...a: unknown[]) => f.abri(...(a as Parameters<typeof f.abri>)) }));
vi.mock('$lib/parties/parties', () => ({ aDesEmplacements: () => true }));
vi.mock('./cheatengine', () => ({ accordModSteam: (...a: unknown[]) => f.accordSteam(...a) }));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: (...a: unknown[]) => f.copie(...a), copieAProposer: (...a: unknown[]) => f.copieAProposer(...a) }));
vi.mock('./progres.svelte', () => ({ avecProgres: (...a: unknown[]) => f.progres(...(a as Parameters<typeof f.progres>)) }));

import { CASE_MAJ_OUTILS, CHOIX_PAS_GARDES_DEUX, installerLesDeux, installerPack, TEXTE_CONFLIT_NOUVEAU, TEXTE_PACK_CHANGE, TITRE_CONFLIT_DEUX, TITRE_PRESET } from './installPack';
import { TEXTE_ARRET_APRES_POSE, TEXTE_ARRET_AVANT_POSE, VALEUR_MAJ_OUTILS } from './packs';
import packsEpic from '../../../src-tauri/fixtures/nexus171/skyrim-epic-packs-200.json';

/** L'accord court reçu par la fenêtre `accord` (n-ième appel). */
type AccordVu = { lignes: string[]; alertes: string[]; elements: { valeur: unknown; libelle: string; detail?: string; coche: boolean | null }[]; detail: string[]; libelleValider: string; focusAnnuler: boolean };
const accordVu = (i = 0) => f.accord.mock.calls[i][1] as AccordVu;
/** Tout le texte de l'accord, d'un bloc. */
const texteAccord = (i = 0) => {
  const a = accordVu(i);
  return [...a.lignes, ...a.alertes, ...a.elements.map((e) => [e.libelle, e.detail].filter(Boolean).join(' ')), ...a.detail].join('\n\n');
};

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
  // MS3c : chaque test repart des réponses par défaut (une réponse changée par un test ne fuit jamais dans le suivant).
  f.installes.mockImplementation(async () => []);
  f.telecharger.mockImplementation(async () => ({ etat: 'pret' }));
  f.obtenir.mockImplementation(async () => {});
  f.confirmer.mockImplementation(async () => true);
  f.choisir.mockImplementation(async () => null);
  f.accord.mockImplementation(async () => []);
  f.titres = [];
  f.messages = [];
  f.fermees = 0;
  f.annuler = null;
  f.abri.mockImplementation(async (_id: number, _op: string, faire: () => Promise<unknown>) => {
    f.journal.push('abri');
    return faire();
  });
  f.packPlan.mockImplementation(async () => planVu());
  f.copieAProposer.mockImplementation(async () => false);
  f.lanceur.mockImplementation(async () => null);
  f.fomod.mockImplementation(async (_t: string, o: { rappel: (c: string[]) => Promise<ReponseRappel> }) => {
    expect(await o.rappel(['c81dad3db'])).toEqual({ sorte: 'fini' });
    return ['c81dad3db'];
  });
});
afterEach(() => vi.clearAllMocks());

describe('lot LO : le lanceur de la boutique ouvert (prévenir seulement)', () => {
  it('dit en UNE ligne, à la fin des lignes, jamais en alerte : le focus reste sur « Installer », la pose se fait', async () => {
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Skyrim', boutique: { source: 'gog', cle: '1' } } } };
    f.accordSteam.mockImplementationOnce(async () => ({ accepte: true, ligne: null }));
    f.packPlan.mockImplementation(async () => planVu({ avertissements: [] }));
    f.lanceur.mockImplementation(async () => 'GOG Galaxy');
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.lanceur).toHaveBeenCalledWith(12);
    expect(accordVu().lignes.at(-1)).toBe('ℹ GOG Galaxy est ouvert : évite de mettre le jeu à jour dans GOG Galaxy pendant l’installation.');
    expect(accordVu().alertes).toEqual([]);
    expect(accordVu().focusAnnuler).toBe(false);
    expect(f.debut).toHaveBeenCalled();
  });

  it('avec une VRAIE alerte déjà là (anti-triche), la ligne ℹ reste dans les lignes, jamais dans les alertes', async () => {
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Skyrim', boutique: { source: 'steam', cle: '489830' } } } };
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.accordSteam.mockImplementationOnce(async () => ({ accepte: true, ligne: phrase }));
    f.lanceur.mockImplementation(async () => 'Steam');
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(accordVu().alertes).toContain(`🛡 ${phrase}`);
    expect(accordVu().alertes.join('\n')).not.toContain('est ouvert');
    expect(accordVu().lignes.at(-1)).toBe('ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant l’installation.');
    expect(accordVu().focusAnnuler).toBe(true);
  });

  it('Seb 30/12 — un jeu dont on ne sait rien : la note dans les lignes de l’accord du pack, jamais en alerte', async () => {
    const note = 'ℹ Frogtend ne sait pas si ce jeu se joue en ligne : dans le doute, joue hors ligne tant que le mod est là.';
    f.accordSteam.mockImplementationOnce(async () => ({ accepte: true, ligne: null, note }));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(accordVu().lignes).toContain(note);
    expect(accordVu().alertes).not.toContain(note);
    // La note n'ajoute aucune alerte : les mêmes que sans elle.
    const avec = accordVu().alertes.length;
    f.accord.mockClear();
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(accordVu().alertes).toHaveLength(avec);
  });

  it('un jeu sans boutique ne cherche pas de lanceur ; la commande en échec : l’accord sans la ligne', async () => {
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.lanceur).not.toHaveBeenCalled();
    expect(texteAccord()).not.toContain('est ouvert');
    simu.jeux = { 12: { id: 12, plateforme: 'Windows', installation: { dossier: 'D:/Skyrim', boutique: { source: 'steam', cle: '489830' } } } };
    f.accordSteam.mockImplementationOnce(async () => ({ accepte: true, ligne: null }));
    f.lanceur.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'relevé impossible' }));
    f.accord.mockClear();
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.lanceur).toHaveBeenCalledTimes(1);
    expect(texteAccord()).not.toContain('est ouvert');
  });
});

describe('installer un pack', () => {
  it('un anti-triche connu (Seb, 08/12), même hors boutique : permis, UNE ligne dans l’accord unique, l’accord passé au cœur', async () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.accordSteam.mockImplementationOnce(async () => ({ accepte: true, ligne: phrase }));
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.accordSteam).toHaveBeenCalledWith(12, false, 'skyrimspecialedition');
    expect(f.accord).toHaveBeenCalledTimes(1);
    expect(texteAccord().split('\n\n').filter((l) => l.includes('anti-triche'))).toEqual([`🛡 ${phrase}`]);
    // MS3c : une alerte, jamais repliée ; le focus d'office sur « Annuler ».
    expect(accordVu().alertes).toContain(`🛡 ${phrase}`);
    expect(accordVu().focusAnnuler).toBe(true);
    expect(f.debut.mock.calls[0][2]).toBe(true);
  });

  it('le pack réel de Skyrim : UN accord, les choix gardés dans le pack, un abri, outils d’abord, puis les mods dans l’ordre', async () => {
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    // Contrat 1.67 : le cœur revérifie le risque d'après le savoir du DOMAINE du pack.
    expect(f.debut.mock.calls[0][3]).toBe('skyrimspecialedition');
    // Un seul oui (l'accord court, UN bouton « Installer ») : aucune autre question (aucun preset proposé), une seule
    // fenêtre à la fin (le bilan).
    expect(f.accord).toHaveBeenCalledTimes(1);
    expect(f.choisir).not.toHaveBeenCalled();
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(accordVu().detail.join('\n')).toContain('🧩 À choisir une fois');
    expect(accordVu().libelleValider).toBe('⬇ Installer');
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

  it('ZR1-f1 : un mod du pack dont le plan n’a que l’avertissement `apres_pose` : « à activer » dans le bilan, son texte RÉPÉTÉ', async () => {
    const texte = 'Après la pose, il faudra aussi : ouvrir le menu MCM une fois.';
    const avant = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (i: number, d: string, modId: number, fi: number, choix: string[] | null) =>
      modId === 12604 ? pret('r12604', { avertissements: [{ sorte: 'apres_pose', quand: 'installation', texte }] }) : avant(i, d, modId, fi, choix),
    );
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(b?.aActiver).toEqual([{ nom: 'SkyUI', gestes: [texte] }]);
    expect((f.informer.mock.calls.at(-1)?.[1] as string) ?? '').toContain(texte);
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
    expect(accordVu().alertes.join('\n')).toContain('« SkyUI » ne marche sans doute pas avec ta version du jeu (vieux fichier)');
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
    expect(f.accord).not.toHaveBeenCalled();
    expect(String(f.informer.mock.calls[0][1])).toContain('Rien à installer');
    f.packPlan.mockImplementation(async () => planVu());
    f.abri.mockImplementationOnce(async () => undefined as unknown as Promise<unknown>);
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.poser).not.toHaveBeenCalled();
    expect(f.fin).not.toHaveBeenCalled();
    f.journal = [];
    f.copie.mockClear();
    f.accord.mockImplementationOnce(async () => null);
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

  it('MS3c (Seb, 15/12) : JAMAIS de copie du jeu avant un pack — un seul bouton « Installer », aucune question de copie', async () => {
    // Même quand une copie serait possible (2 Mo).
    f.copieAProposer.mockImplementation(async () => 2 * 1024 * 1024);
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.accord).toHaveBeenCalledTimes(1);
    expect(accordVu().libelleValider).toBe('⬇ Installer');
    expect(texteAccord()).not.toMatch(/[Cc]opier le jeu|sans copie/);
    expect(f.choisir).not.toHaveBeenCalled();
    expect(f.copieAProposer).not.toHaveBeenCalled();
    expect(f.copie).not.toHaveBeenCalled();
  });

  it('un outil déjà posé avec une nouvelle version : GARDÉ par défaut, une seule case dans l’accord pour le mettre à jour', async () => {
    const avecMaj = () => {
      const pl = planVu();
      pl.outils[0] = { ...pl.outils[0], etat: 'mise_a_jour', version_posee: '6.7.0' };
      return pl;
    };
    f.packPlan.mockImplementation(async () => avecMaj());
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(accordVu().elements).toContainEqual(expect.objectContaining({ valeur: VALEUR_MAJ_OUTILS, libelle: CASE_MAJ_OUTILS, coche: false }));
    expect(texteAccord()).toContain('Frogtend garde les outils déjà posés');
    // Gardé : l'outil seul n'est ni téléchargé ni posé, aucune question par outil.
    expect(f.journal.some((x) => x.startsWith('outils'))).toBe(false);
    expect(f.accord).toHaveBeenCalledTimes(1);
    expect(f.choisir).not.toHaveBeenCalled();
    // Case cochée : sa mise à jour est acceptée (une seule décision).
    f.journal = [];
    f.accord.mockImplementation(async () => [VALEUR_MAJ_OUTILS]);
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

describe('MS3c : le pack conseillé adapté à la copie (contrat 1.71)', () => {
  const presets = packsEpic.packs[0].presets_au_choix as unknown as import('$lib/api').PresetAuChoixPc[];
  const SKYUI_AU_CHOIX = 'Immersive Citizens - AI Overhaul';

  it('le preset se choisit APRÈS le clic et AVANT l’accord (aperçu, raison, « Pas de preset ») ; il part au plan ET à sa relecture', async () => {
    f.choisir.mockImplementation(async () => 25489);
    expect(await installerPack(12, 'skyrimspecialedition', 'conseille', { presets })).not.toBeNull();
    expect(f.choisir).toHaveBeenCalledTimes(1);
    const [titre, options] = f.choisir.mock.calls[0] as [string, { valeur: number; libelle: string; detail?: string; image?: string; imageAlt?: string; premier?: boolean }[]];
    expect(titre).toBe(TITRE_PRESET);
    // Revue UI : des mots de novice (« style d'image »), jamais « preset » ni « ReShade » dans la question.
    expect(TITRE_PRESET).toBe('🎨 Quel style d’image veux-tu ?');
    expect(f.choisir.mock.calls[0][2]).toMatch(/^Un style change les couleurs et la netteté du jeu/);
    expect(`${TITRE_PRESET} ${f.choisir.mock.calls[0][2]}`).not.toMatch(/preset|reshade/i);
    expect(options.map((o) => o.libelle)).toEqual(['Clearview - Realistic ReShade', 'BTS - Beautifully Textured Skyrim ReShade Preset', 'True Shades of Skyrim - ReShade', 'Garder l’image d’origine']);
    expect(options[0].detail).toBe('Un rendu réaliste et cinématographique, plus marqué.');
    expect(options[0].image).toContain('/skyrimspecialedition/1730/2694aa6bfed151a4ee1ec4bb');
    expect(options[0].imageAlt).toContain('Clearview');
    expect(options.filter((o) => o.premier).map((o) => o.valeur)).toEqual([1730]);
    expect(options.at(-1)?.image).toBeUndefined();
    // Le preset choisi : au plan, puis à la relecture du plan (SkyUI était « à obtenir »), avant l'accord.
    const plans = f.packPlan.mock.calls;
    expect(plans).toHaveLength(2);
    for (const c of plans) expect(c.slice(2)).toEqual(['conseille', 'seb', 25489]);
    expect(f.choisir.mock.invocationCallOrder[0]).toBeLessThan(f.accord.mock.invocationCallOrder[0]);
    expect(f.accordSteam.mock.invocationCallOrder[0]).toBeLessThan(f.choisir.mock.invocationCallOrder[0]);
    // « Pas de preset » : le plan sans preset.
    f.packPlan.mockClear();
    f.choisir.mockImplementation(async () => 0);
    await installerPack(12, 'skyrimspecialedition', 'conseille', { presets });
    expect(f.packPlan.mock.calls[0][4]).toBeNull();
  });

  it('Annuler (B) le choix du preset : tout est annulé, rien ne part ; une liste vide (ou absente) : aucune question', async () => {
    f.choisir.mockImplementation(async () => null);
    expect(await installerPack(12, 'skyrimspecialedition', 'conseille', { presets })).toBeNull();
    expect(f.journal).toEqual([]);
    expect(f.accord).not.toHaveBeenCalled();
    for (const vide of [[], null, undefined]) {
      f.choisir.mockClear();
      f.journal = [];
      await installerPack(12, 'skyrimspecialedition', 'conseille', { presets: vide });
      expect(f.choisir).not.toHaveBeenCalled();
      expect(f.packPlan.mock.calls.at(-1)?.[4]).toBeNull();
    }
  });

  it('avec un preset, `pack_revision` change : la révision comparée est `pack_revision_base` (jamais un faux « pack changé ») ; les choix sont gardés sur la révision de BASE', async () => {
    const avecPreset = (base: string) => planVu({ pack_revision: 'avecpreset1730', pack_revision_base: base, preset_choisi: 1730 });
    f.packPlan.mockImplementation(async () => avecPreset('f019df4d8752'));
    f.choisir.mockImplementation(async () => 1730);
    // Le pack n'est pas à moi d'ordinaire ; ici oui : ses choix sont gardés, sur la révision de base.
    const b = await installerPack(12, 'skyrimspecialedition', 'conseille', { presets });
    expect(b).not.toBeNull();
    expect(f.informer.mock.calls.some((c) => c[1] === TEXTE_PACK_CHANGE)).toBe(false);
    expect(f.noterChoix.mock.calls[0][3]).toBe('f019df4d8752');
    expect(f.journal).toContain('poser 12604');
    // Une autre révision de BASE à la relecture : le pack a vraiment changé.
    let n = 0;
    f.packPlan.mockImplementation(async () => (n++ ? avecPreset('autrerevision') : avecPreset('f019df4d8752')));
    f.journal = [];
    expect(await installerPack(12, 'skyrimspecialedition', 'conseille', { presets })).toBeNull();
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_PACK_CHANGE);
    expect(f.journal.some((x) => x.startsWith('telecharger'))).toBe(false);
  });

  it('l’accord COURT : quoi, combien, combien de temps ; l’adaptation à la copie en UNE ligne (sans doublon avec les sautés) ; le reste dans le détail', async () => {
    const ub = planVu().elements[2].mod_id;
    f.packPlan.mockImplementation(async () =>
      planVu(
        {
          adapte: {
            boutique: 'epic',
            etat: 'pret',
            motif: null,
            retires: [
              { mod_id: ub, nom: 'Ubermut preset', motif: 'déjà sauté par le plan' },
              { mod_id: 30379, nom: 'Skyrim Script Extender (SKSE64)', motif: 'Ses auteurs ne le font pas pour la version Epic Games du jeu.' },
            ],
          },
        },
        (l) => Object.assign(l[3], { remplace: { mod_id: 1, nom: 'SkyUI d’origine', motif: 'pas pour Epic' }, raison: 'La même interface, qui marche sur Epic.' }),
      ),
    );
    await installerPack(12, 'skyrimspecialedition', 'conseille');
    const a = accordVu();
    expect(a.lignes[0]).toMatch(/^⬇ 3 mods \+ ReShade/);
    expect(a.lignes[0]).toMatch(/6973 Ko à télécharger · ⏱ environ 5 min\.$/);
    expect(a.lignes[1]).toBe('🔁 Adapté à ta copie Epic Games : 1 mod remplacé par un équivalent, 1 laissé de côté.');
    expect(a.lignes[2]).toBe('⏭ 1 élément sauté sur ce PC (la raison est dans le détail) ; le reste s’installe.');
    // Sans texte des parties ni rien à en dire de plus que l'abri : la ligne de l'abri (le pack pose des mods).
    expect(a.lignes[3]).toMatch(/^💾 Tes parties sont mises à l’abri/);
    const detail = a.detail.join('\n');
    expect(detail).toContain('🔁 « SkyUI » remplace « SkyUI d’origine » : La même interface, qui marche sur Epic.');
    expect(detail).toContain('• « Skyrim Script Extender (SKSE64) » : Ses auteurs ne le font pas pour la version Epic Games du jeu.');
    expect(detail).toContain('• « Ubermut preset » : un seul preset par jeu');
    expect(detail).toContain('✅ Prêt à installer');
    expect(detail).toContain('🧰 ReShade, ajouté d’office');
    // Les avertissements qui se redemandent restent visibles (alertes) : le focus d'office sur « Annuler ».
    expect(a.alertes.length).toBeGreaterThan(0);
    expect(a.focusAnnuler).toBe(true);
    // Le pack de base (pas adapté) : une phrase, le motif seulement dans le détail.
    f.accord.mockClear();
    f.packPlan.mockImplementation(async () => planVu({ adapte: { boutique: 'gog', etat: 'indisponible', motif: 'ce jeu ne sait pas encore poser de mods sur cette copie', retires: [] } }));
    await installerPack(12, 'skyrimspecialedition', 'conseille');
    expect(accordVu().lignes[1]).toBe('🔁 Pack de base : ce qui ne marche pas sur ta copie sera sauté, avec la raison.');
    expect(accordVu().lignes.join('\n')).not.toContain('ne sait pas encore');
    expect(accordVu().detail.join('\n')).toContain('ce jeu ne sait pas encore poser de mods sur cette copie');
  });

  it('un prérequis FACULTATIF : une case DÉCOCHÉE (hors du total) ; décochée, jamais préparé ni posé ; cochée, posé ; les non posables dits sans case, une fois', async () => {
    const plan = () =>
      planVu(
        {
          prerequis_ajoutes: [{ mod_id: 555, nom: 'Textures HD', pour: [0], fichier: { file_id: 9, nom: 'textures', version: null, taille: 2048 }, facultatif: true }],
        },
        (l) => {
          const attendu = { mod_id: 777, nom: 'Vieux patch', file_id: null, taille_octets: null, besoin: 'facultatif' as const, etat: 'refuse' as const, motif: 'retiré de Nexus' };
          l[0].prerequis_attendus = [attendu];
          l[1].prerequis_attendus = [attendu];
        },
      );
    f.packPlan.mockImplementation(async () => plan());
    const base = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (...a: unknown[]) =>
      a[2] === 102004 ? pret('de455d2d', { outils: [outil('reshade', 'deja_pose')], preset: true, prerequis: [{ mod_id: 555, file_id: 9, facultatif: true }] }) : base(...(a as Parameters<typeof base>)),
    );
    f.preparer.mockImplementation(async () => ({ fichier: { file_id: 9, nom: 'textures', version: null, taille: 2048 }, prerequis: [], autres_prerequis: [], a_confirmer: false, sauvegardes: null, version_exe: null }));
    await installerPack(12, 'skyrimspecialedition', '1');
    const a = accordVu();
    expect(a.elements).toContainEqual({ valeur: 555, libelle: '« Textures HD » (+ 2 Ko)', detail: 'Facultatif : coche-le pour l’ajouter.', coche: false });
    expect(a.elements.filter((e) => e.libelle.includes('Vieux patch'))).toEqual([{ valeur: null, libelle: '⛔ « Vieux patch » : ne peut pas être posé (facultatif : le pack s’en passe).', detail: 'retiré de Nexus', coche: null }]);
    // Le total ne compte pas la case décochée.
    expect(a.lignes[0]).toContain('6973 Ko à télécharger');
    expect(f.journal).not.toContain('obtenir 555');
    expect(f.journal).not.toContain('poser 555');
    expect(f.preparer).not.toHaveBeenCalled();
    // Cochée : préparée, posée, sans nouvelle question (annoncée dans l'accord avec son fichier).
    f.journal = [];
    f.accord.mockImplementation(async () => [555]);
    await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.journal).toContain('obtenir 555');
    expect(f.journal.indexOf('poser 555')).toBeLessThan(f.journal.indexOf('poser 102004'));
    expect(f.confirmer).not.toHaveBeenCalled();
  });

  it('UNE fenêtre de progression « Pack conseillé : 3 sur 10 — nom » (jamais un message par mod), fermée avant le bilan', async () => {
    const ouverte: number[] = [];
    f.informer.mockImplementation(async () => {
      ouverte.push(f.fermees);
    });
    await installerPack(12, 'skyrimspecialedition', 'conseille', { etiquette: 'Pack conseillé' });
    expect(f.titres[0]).toBe('📦 Pack conseillé');
    // Revue UI : le titre dit la PHASE (préparation, téléchargement, installation).
    for (const t of [
      '📦 Préparation : 1 sur 3 — Sharp and Colorful ReShade preset',
      `📦 Préparation : 2 sur 3 — ${SKYUI_AU_CHOIX}`,
      '📦 Préparation : 3 sur 3 — SkyUI',
      '📦 Téléchargement : 1 sur 4 — les outils du pack',
      '📦 Téléchargement : 4 sur 4 — SkyUI',
      '📦 Installation : 1 sur 4 — les outils du pack',
      '📦 Installation : 4 sur 4 — SkyUI',
    ])
      expect(f.titres).toContain(t);
    // La ligne du dessous ne répète pas le nom (il est dans le titre) : le pack, puis l'étape et les chiffres.
    const dans = f.progres.mock.calls.at(-1)![5] as (m: string, e: { etape: string; chiffres: string } | null) => void;
    dans('Installation de « SkyUI »…', { etape: 'Pose', chiffres: '12 fichiers sur 40' });
    expect(f.messages.at(-1)).toBe('Pack conseillé\nPose · 12 fichiers sur 40');
    expect(f.messages.some((m) => m.includes('SkyUI'))).toBe(false);
    // Chaque travail montre sa progression DANS la fenêtre du pack ; le seul message est celui du plan, avant l'accord.
    expect(f.progres.mock.calls.length).toBeGreaterThan(0);
    for (const c of f.progres.mock.calls) expect(typeof c[5]).toBe('function');
    expect(f.toastProgres).toHaveBeenCalledTimes(1);
    expect(f.fermees).toBe(1);
    expect(ouverte).toEqual([1]);
  });

  it('Annuler avant toute pose : arrêt ENTRE deux mods, rien de téléchargé ni posé, et c’est dit', async () => {
    f.obtenir.mockImplementation(async (...a: unknown[]) => {
      if (a[2] === 173) f.annuler?.();
    });
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    // Le mod en cours va au bout de sa préparation (chez Firehouse), le suivant ne commence pas.
    expect(f.journal).toContain('obtenir 173');
    expect(f.journal).not.toContain('obtenir 12604');
    expect(f.journal.some((x) => x.startsWith('telecharger') || x === 'debut')).toBe(false);
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_ARRET_AVANT_POSE);
    expect(f.fermees).toBe(1);
    f.obtenir.mockImplementation(async () => {});
  });

  it('Annuler pendant la pose : le mod en cours finit, le suivant n’est pas posé ; le jeu est rendu ; le bilan dit ce qui est posé et comment le retirer', async () => {
    f.poser.mockImplementation(async (_i: number, _d: string, x: { modId: number }) => {
      if (x.modId === 173) f.annuler?.();
      return pose;
    });
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.journal).toContain('poser 173');
    expect(f.journal).not.toContain('poser 12604');
    expect(f.journal.at(-1)).toBe('fin');
    expect(b?.arrete).toBe(true);
    expect(b?.poses).toContain(SKYUI_AU_CHOIX);
    const t = String(f.informer.mock.calls.at(-1)?.[1]);
    expect(t.startsWith(TEXTE_ARRET_APRES_POSE)).toBe(true);
    expect(t).toContain('se retire depuis « 🧩 Installés »');
  });

  it('un prérequis FACULTATIF du pack qui n’a pas pu être préparé ne fait jamais sauter l’élément (un requis, si)', async () => {
    f.packPlan.mockImplementation(async () =>
      planVu({}, (l) => {
        l[0].prerequis = [12604];
        l[0].prerequis_facultatifs = [12604];
      }),
    );
    const base = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (...a: unknown[]) => (a[2] === 12604 ? { etat: 'arret', message: 'Firehouse refuse de poser ce mod.', cause: 'refuse' } : base(...(a as Parameters<typeof base>))));
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(b?.sautes).toContainEqual({ nom: 'SkyUI', motif: 'Firehouse refuse de poser ce mod.' });
    expect(b?.sautes.map((s) => s.nom)).not.toContain('Sharp and Colorful ReShade preset');
    expect(f.journal).toContain('obtenir 102004');
    expect(f.journal).toContain('poser 102004');
  });

  // ——— Revue des experts (MS3c) ———
  const SHARP = 'Sharp and Colorful ReShade preset';
  /** Sharp (102004) a besoin de SkyUI (12604), requis ou facultatif. */
  const sharpABesoinDeSkyUI = (facultatif = false) =>
    f.plan.mockImplementation(async (_i: number, _d: string, modId: number, _f: number, choix: string[] | null) => {
      if (modId === 173) return choix ? pret('27bd615c') : AU_CHOIX;
      if (modId === 102004) return pret('de455d2d', { outils: [outil('reshade', 'deja_pose')], preset: true, prerequis: [{ mod_id: 12604, file_id: null, facultatif }] });
      return pret(`r${modId}`);
    });

  it('revue lancement : un prérequis REQUIS qui échoue à la POSE (refus ou « false ») ne laisse jamais poser le mod qui en a besoin ; un facultatif, si', async () => {
    for (const [echec, facultatif] of [['leve', false], ['faux', false], ['leve', true]] as const) {
      f.journal = [];
      sharpABesoinDeSkyUI(facultatif);
      f.poser.mockImplementation(async (_i: number, _d: string, x: { modId: number }) => {
        if (x.modId !== 12604) return pose;
        if (echec === 'leve') throw { sorte: 'refus', motif: 'Le jeu est ouvert : ferme-le avant de poser un mod.' };
        return { etat: 'arret', message: 'arrêté' };
      });
      const b = await installerPack(12, 'skyrimspecialedition', '1');
      expect(f.journal.indexOf('poser 12604')).toBeGreaterThan(-1);
      if (facultatif) expect(f.journal).toContain('poser 102004');
      else {
        expect(f.journal).not.toContain('poser 102004');
        expect(b?.sautes).toContainEqual({ nom: SHARP, motif: 'il a besoin de « SkyUI », qui n’a pas pu être installé' });
      }
      expect(f.journal.at(-1)).toBe('fin');
    }
  });

  it('revue lancement : un conflit retiré après la relecture fait sauter aussi le mod qui en a besoin (jamais posé sans lui)', async () => {
    // SkyUI (à obtenir : la relecture a lieu) a besoin de Sharp, que la relecture montre en conflit.
    const base = f.plan.getMockImplementation()!;
    f.plan.mockImplementation(async (...a: unknown[]) =>
      a[2] === 12604 ? pret('r12604', { prerequis: [{ mod_id: 102004, file_id: null, facultatif: false }] }) : base(...(a as Parameters<typeof base>)),
    );
    let n = 0;
    f.packPlan.mockImplementation(async () =>
      n++ ? planVu({ pack_revision: 'a1b2c3d4e5f6' }, (l) => Object.assign(l[0], { etat: 'refuse', motif: 'même fichier que l’élément n° 4' })) : planVu(),
    );
    const b = await installerPack(12, 'skyrimspecialedition', '1');
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(f.journal).not.toContain('poser 102004');
    expect(f.journal).not.toContain('telecharger 12604');
    expect(f.journal).not.toContain('poser 12604');
    expect(b?.sautes.find((s) => s.nom === 'SkyUI')?.motif).toContain('il a besoin de « Sharp and Colorful ReShade preset »');
    expect(f.journal).toContain('poser 173');
  });

  it('revue lancement : « Annuler » pendant l’abri des parties : le jeu est rendu, rien n’est posé, et c’est dit', async () => {
    f.abri.mockImplementation(async (_id: number, _op: string, faire: () => Promise<unknown>) => {
      f.journal.push('abri');
      f.annuler?.();
      return faire();
    });
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.journal.some((x) => x.startsWith('poser') || /^outils (?!telecharger)/.test(x))).toBe(false);
    expect(f.journal.at(-1)).toBe('fin');
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_ARRET_AVANT_POSE);
  });

  it('revue lancement : un jeton refusé PENDANT la pose : le bilan de ce qui est déjà posé est montré, puis le refus est dit ; le jeu est rendu', async () => {
    f.poser.mockImplementation(async (_i: number, _d: string, x: { modId: number }) => {
      if (x.modId === 12604) throw { sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton.' };
      return pose;
    });
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.journal.at(-1)).toBe('fin');
    const bilan = String(f.informer.mock.calls.at(-1)?.[1]);
    expect(bilan).toContain(SKYUI_AU_CHOIX);
    expect(bilan).toContain('✅ Installé');
    expect(f.toast.mock.calls.at(-1)?.[0]).toContain('Firehouse refuse le jeton.');
    // Rien de posé avant le refus : aucun bilan, le refus seul.
    f.informer.mockClear();
    f.outils.mockImplementation(async () => ({ poses: [], refuses: [] }));
    f.poser.mockImplementation(async () => {
      throw { sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton.' };
    });
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    expect(f.informer).not.toHaveBeenCalled();
  });

  it('revue contrat : la relecture du plan REFUSE le preset (PRESET_PAS_PROPOSE, 400 pack_invalide) : comme un pack changé, rien n’est téléchargé ni posé ; une panne réseau : le plan accepté fait foi', async () => {
    const motif = 'Ce preset n\'est plus proposé pour ta copie : relis les packs et choisis-en un autre (ou aucun). Rien n\'est installé.';
    let n = 0;
    f.packPlan.mockImplementation(async () => {
      if (n++) throw { sorte: 'refus', motif };
      return planVu();
    });
    expect(await installerPack(12, 'skyrimspecialedition', '1')).toBeNull();
    const t = String(f.informer.mock.calls.at(-1)?.[1]);
    expect(t).toContain(TEXTE_PACK_CHANGE);
    expect(t).toContain(motif);
    expect(f.journal.some((x) => x.startsWith('telecharger') || x === 'debut')).toBe(false);
    // Une relecture impossible (réseau) : on continue avec le plan accepté.
    n = 0;
    f.journal = [];
    f.packPlan.mockImplementation(async () => {
      if (n++) throw { sorte: 'reseau', motif: 'Pas de réseau.' };
      return planVu();
    });
    expect(await installerPack(12, 'skyrimspecialedition', '1')).not.toBeNull();
    expect(f.journal).toContain('poser 12604');
  });
});

describe('Besoin 97 : « Installer les deux » (contrat 1.64 § 9)', () => {
  const AVEC = { pack_id: 'conseille', pack_revision: 'base1rev001', nom: 'Le pack conseillé' };
  const CONFLIT = { elements: [1, 3] as [number, number], mod_ids: [173, 12604] as [number, number], noms: ['Immersive', 'SkyUI'] as [string, string], raison: 'même fichier' };
  /** Le plan commun : avec un conflit (pas installable), ou sans. */
  const commun = (conflits: (typeof CONFLIT)[] = []) =>
    planVu({ avec: AVEC, conflits, installable: conflits.length === 0 }, (l) => {
      for (const c of conflits) for (const i of c.elements) Object.assign(l[i], { etat: 'conflit', motif: c.raison });
    });

  it('un conflit est DEMANDÉ, le plan relu avec le mod gardé, puis UN accord qui nomme les deux packs, et la pose', async () => {
    let n = 0;
    f.packPlan.mockImplementation(async () => (n++ ? commun() : commun([CONFLIT])));
    f.choisir.mockImplementation(async () => 12604);
    const b = await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille');
    expect(b).not.toBeNull();
    expect(f.choisir).toHaveBeenCalledTimes(1);
    expect(f.choisir.mock.calls[0][0]).toBe(TITRE_CONFLIT_DEUX);
    expect((f.choisir.mock.calls[0][1] as { valeur: number }[]).map((o) => o.valeur)).toEqual([173, 12604]);
    expect(f.choisir.mock.calls[0][2]).toContain('même fichier');
    // Le premier plan : commun, sans rien de gardé ; le second : le choix de la personne.
    expect(f.packPlan.mock.calls[0].slice(4)).toEqual([null, 'conseille', null]);
    expect(f.packPlan.mock.calls[1].slice(4)).toEqual([null, 'conseille', [12604]]);
    // La relecture après la préparation (SkyUI à obtenir) : commune, avec le même choix.
    expect(f.packPlan.mock.calls.at(-1)?.slice(4)).toEqual([null, 'conseille', [12604]]);
    expect(f.accord).toHaveBeenCalledTimes(1);
    expect(f.accord.mock.calls[0][0]).toContain('Le pack conseillé');
    expect(f.journal).toContain('poser 12604');
  });

  it('« Annuler » pendant un conflit : aucun accord, rien posé', async () => {
    f.packPlan.mockImplementation(async () => commun([CONFLIT]));
    f.choisir.mockImplementation(async () => null);
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    expect(f.accord).not.toHaveBeenCalled();
    expect(f.packPlan).toHaveBeenCalledTimes(1);
  });

  it('une valeur qui n’est aucun des deux mods du conflit : refusée, aucun accord', async () => {
    let n = 0;
    f.packPlan.mockImplementation(async () => (n++ ? commun() : commun([CONFLIT])));
    f.choisir.mockImplementation(async () => 36860);
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    // Jamais un plan relu avec un mod que la personne n'a pas pu choisir.
    expect(f.packPlan).toHaveBeenCalledTimes(1);
    expect(f.accord).not.toHaveBeenCalled();
  });

  it('un conflit NOUVEAU au-delà de ceux annoncés : arrêt propre, aucun accord', async () => {
    let n = 0;
    const autre = { ...CONFLIT, elements: [0, 2] as [number, number], mod_ids: [102004, 36860] as [number, number] };
    f.packPlan.mockImplementation(async () => (n++ ? commun([autre]) : commun([CONFLIT])));
    f.choisir.mockImplementation(async () => 173);
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    expect(f.choisir).toHaveBeenCalledTimes(1);
    expect(f.packPlan).toHaveBeenCalledTimes(2);
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_CONFLIT_NOUVEAU);
    expect(f.accord).not.toHaveBeenCalled();
  });

  it('un plan qui ne réunit pas les deux packs (sans `avec`, ou un autre) : aucun accord', async () => {
    f.packPlan.mockImplementation(async () => planVu());
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    f.packPlan.mockImplementation(async () => planVu({ avec: { ...AVEC, pack_id: 'autre' } }));
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    expect(f.accord).not.toHaveBeenCalled();
  });

  it('les choix d’installation ne sont jamais gardés dans un pack quand on installe les deux', async () => {
    f.packPlan.mockImplementation(async () => commun());
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).not.toBeNull();
    expect(f.noterChoix).not.toHaveBeenCalled();
    expect(f.toast).toHaveBeenCalledWith(CHOIX_PAS_GARDES_DEUX);
    expect(f.journal).toContain('poser 173');
  });

  it('la relecture après la préparation rend un conflit : rien téléchargé ni posé', async () => {
    let n = 0;
    f.packPlan.mockImplementation(async () => (n++ ? commun([CONFLIT]) : commun()));
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    expect(f.journal.some((x) => x.startsWith('telecharger') || x.startsWith('poser'))).toBe(false);
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_CONFLIT_NOUVEAU);
  });

  it('la relecture rend une autre révision du pack complété : rien posé, l’accord à redonner', async () => {
    let n = 0;
    f.packPlan.mockImplementation(async () => (n++ ? planVu({ avec: { ...AVEC, pack_revision: 'base1rev002' }, conflits: [] }) : commun()));
    expect(await installerLesDeux(12, 'skyrimspecialedition', '1', 'conseille')).toBeNull();
    expect(f.journal.some((x) => x.startsWith('poser'))).toBe(false);
    expect(f.informer.mock.calls.at(-1)?.[1]).toBe(TEXTE_PACK_CHANGE);
  });
});
