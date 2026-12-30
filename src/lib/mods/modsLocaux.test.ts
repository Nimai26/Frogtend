// 📦 Contrat 1.79 partie D : les mods LOCAUX gardés par Firehouse — ce qui est dit (sorte, motif, taille lisible, ligne
// hors ligne) sur la liste RÉELLE de KH II Final Mix (Firehouse 4.157.0), et le parcours d'installation : rien n'est
// demandé pour une sorte qui attend une version future, le motif du plan est dit tel quel, l'accord est chiffré, la pose
// passe `modLocal` ; « ⬆ Prendre la nouvelle version » ouvre le parcours Nexus habituel du fichier proposé.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import locauxReels from '../../../src-tauri/fixtures/nexus179/locaux-kh2fm.json';
import type { ModLocalPc, PlanModPc, PlanPretModPc } from '$lib/api';

const f = vi.hoisted(() => ({
  plan: vi.fn(),
  telecharger: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ etat: 'pret' })),
  poser: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ etat: 'pose', bilan: { ajoutes: 2, remplaces: 0, identiques: 0 } })),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  toast: vi.fn(),
  accord: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ accepte: false, ligne: null })),
  installerModNexus: vi.fn(async (..._a: unknown[]) => true),
  nomParFirehouse: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'MP Cost Reduction (Nexus)'),
  abri: vi.fn(async (_id: unknown, _op: unknown, travail: () => Promise<unknown>) => travail()),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: {
    modsPcLocalPlan: (...a: unknown[]) => f.plan(...a),
    modsPcTelecharger: (...a: unknown[]) => f.telecharger(...a),
    modsPcPoser: (...a: unknown[]) => f.poser(...a),
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  informer: (...a: unknown[]) => f.informer(...a),
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
}));
vi.mock('$lib/dialogues/messages', () => ({ motifDuRefus: (e: unknown) => (e as { motif?: string })?.motif ?? 'refusé' }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: { jeux: { 31851: { plateforme: 'Windows', installation: { boutique: { source: 'steam' } } } } } }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (id: unknown, op: unknown, travail: () => Promise<unknown>) => f.abri(id, op, travail) }));
vi.mock('$lib/parties/parties', () => ({ aDesEmplacements: () => true }));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => false }));
vi.mock('./cheatengine', () => ({ accordModSteam: (...a: unknown[]) => f.accord(...a) }));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: async () => true }));
vi.mock('./installNexus', () => ({ installerModNexus: (...a: unknown[]) => f.installerModNexus(...a), nomParFirehouse: (...a: unknown[]) => f.nomParFirehouse(...a) }));
vi.mock('./progres.svelte', () => ({ avecProgres: (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>) => travail(7) }));

import { detailLocal, etatLocal, LOCAL_EN_PREPARATION, LOCAL_PLUS_TARD, libelleSorte, ligneHorsLigneLocaux, messagePlanLocal, motifLocal, refusPlanPretLocal, texteAccordLocal } from './modsLocaux';
import { installerModLocal, prendreNouvelleVersion } from './installLocal';

const KH = 31851;
const KH2 = 'kingdomhearts2finalmix';
const MP = '06bc9a0f9e9c331c';
const reels = (): ModLocalPc[] => (locauxReels as { mods: Omit<ModLocalPc, 'pose'>[] }).mods.map((m) => ({ ...m, pose: false }));
const un = (nom: string, sorte?: string) => reels().find((m) => m.nom === nom && (!sorte || m.sorte === sorte))!;

const PLAN_INCONNU: PlanModPc = { etat: 'arret', message: 'Impossible de le dire avant d’avoir vu les fichiers du mod.', cause: 'inconnu' };
const pret = (x: Partial<PlanPretModPc> = {}): PlanPretModPc => ({
  etat: 'pret',
  revision_plan: 'r1',
  taille_decompressee: 1000,
  prerequis: [],
  compatibilite: null,
  signature: 's',
  ...x,
});

beforeEach(() => {
  for (const x of Object.values(f)) x.mockClear();
});

describe('ce qui est dit des mods locaux', () => {
  it('seule une archive prête se pose ; les autres sortes attendent une version future, sans rien demander', () => {
    const l = reels();
    expect(l).toHaveLength(18);
    expect(l.filter((m) => etatLocal(m) === 'posable').map((m) => m.nom)).toEqual(['MP Cost Reduction', 'Videos en Francais (STEAM)']);
    expect(motifLocal(un('Texture HD KH2'))).toBe(LOCAL_PLUS_TARD);
    expect(motifLocal(un('MP Cost Reduction', 'script_lua'))).toBe(LOCAL_PLUS_TARD);
    expect(motifLocal({ sorte: 'inconnue_demain', etat: 'pret', fichier: null })).toBe(LOCAL_PLUS_TARD);
    expect(motifLocal({ ...un('MP Cost Reduction', 'archive'), etat: 'en_preparation' })).toBe(LOCAL_EN_PREPARATION);
    expect(motifLocal({ ...un('MP Cost Reduction', 'archive'), fichier: null })).toBe(LOCAL_EN_PREPARATION);
    expect(motifLocal(un('MP Cost Reduction', 'archive'))).toBeNull();
    expect(['archive', 'patch_kh', 'script_lua', 'fichier', 'x'].map(libelleSorte)).toEqual(['Archive', 'Patch Kingdom Hearts', 'Script', 'Fichier', 'Autre sorte de mod']);
  });

  it('deux mods du même nom restent deux mods (leur identité est mod_local)', () => {
    const mp = reels().filter((m) => m.nom === 'MP Cost Reduction');
    expect(mp).toHaveLength(2);
    expect(new Set(mp.map((m) => m.mod_local)).size).toBe(2);
  });

  it('les tailles se lisent en Go au-delà de 2³² octets', () => {
    expect(detailLocal(un('Texture HD KH2'))).toBe('Patch Kingdom Hearts · version 3.7 · 5,1 Go');
    expect(detailLocal(un('Videos en Francais (STEAM)'))).toBe('Archive · version 1.0 · 1,5 Go');
    expect(detailLocal(un('MP Cost Reduction', 'archive'))).toBe('Archive · version 1.1 · 351 o');
    expect(detailLocal(un('Fandub'))).toBe('Patch Kingdom Hearts · 22,6 Mo');
  });

  it('le motif d’un plan arrêté est dit tel quel ; un plan prêt qui demande plus est refusé, dit', () => {
    expect(messagePlanLocal(PLAN_INCONNU)).toBe('Impossible de le dire avant d’avoir vu les fichiers du mod.');
    expect(messagePlanLocal(pret())).toBeNull();
    expect(refusPlanPretLocal(pret())).toBeNull();
    expect(refusPlanPretLocal(pret({ prerequis: [{ mod_id: 1, file_id: null }] }))).toMatch(/d’autres mods/);
    expect(messagePlanLocal({ etat: 'a_choisir', fomod: { etapes: [] } })).toMatch(/choix/);
    expect(ligneHorsLigneLocaux(Date.UTC(2026, 11, 30, 10, 0))).toMatch(/^📴 Firehouse ne répond pas : voici la liste du 30\/12 à /);
    expect(texteAccordLocal(un('Videos en Francais (STEAM)'), 'Tout fichier du jeu remplacé est gardé de côté.', null, [])).toMatch(/\(1,5 Go\)/);
  });
});

describe('le parcours d’installation d’un mod local', () => {
  it('une sorte qui attend une version future, ou un fichier en préparation : dit, sans AUCUN appel', async () => {
    expect(await installerModLocal(KH, KH2, un('Texture HD KH2'))).toBe(false);
    expect(await installerModLocal(KH, KH2, { ...un('MP Cost Reduction', 'archive'), etat: 'en_preparation', fichier: null })).toBe(false);
    expect(f.informer.mock.calls.map((c) => c[1])).toEqual([LOCAL_PLUS_TARD, LOCAL_EN_PREPARATION]);
    expect(f.plan).not.toHaveBeenCalled();
    expect(f.telecharger).not.toHaveBeenCalled();
  });

  it('le plan réel inconnu : son motif tel quel, rien n’est téléchargé', async () => {
    f.plan.mockResolvedValueOnce(PLAN_INCONNU);
    expect(await installerModLocal(KH, KH2, un('MP Cost Reduction', 'archive'))).toBe(false);
    expect(f.plan).toHaveBeenCalledWith(KH, KH2, MP, null, [], null, 'seb');
    expect(f.informer).toHaveBeenCalledWith('📦 « MP Cost Reduction »', 'Impossible de le dire avant d’avoir vu les fichiers du mod.');
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(f.telecharger).not.toHaveBeenCalled();
  });

  it('un plan prêt : accord chiffré, puis téléchargement et pose par modLocal (jamais un mod_id)', async () => {
    f.plan.mockResolvedValueOnce(pret());
    const m = un('Videos en Francais (STEAM)');
    expect(await installerModLocal(KH, KH2, m)).toBe(true);
    expect(String(f.confirmer.mock.calls[0][1] && (f.confirmer.mock.calls[0][1] as { message: string }).message)).toMatch(/1,5 Go/);
    expect(f.telecharger).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ modLocal: m.mod_local, modId: 0, fileId: 0, revisionPlan: 'r1', profil: 'seb' }), 7);
    expect(f.poser).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ modLocal: m.mod_local, modNom: m.nom, risqueAccepte: false }), 7);
    expect(f.abri).toHaveBeenCalledWith(KH, 'avant_mod', expect.any(Function));
  });

  it('Seb 30/12 — un jeu dont on ne sait rien : la note dans l’accord, sans fenêtre de plus ; le focus reste sur le oui', async () => {
    const note = 'ℹ Frogtend ne sait pas si ce jeu se joue en ligne : dans le doute, joue hors ligne tant que le mod est là.';
    f.accord.mockResolvedValueOnce({ accepte: true, ligne: null, note });
    f.plan.mockResolvedValueOnce(pret());
    const m = un('Videos en Francais (STEAM)');
    expect(await installerModLocal(KH, KH2, m)).toBe(true);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    const o = f.confirmer.mock.calls[0][1] as { message: string; focusAnnuler?: boolean };
    expect(o.message).toContain(note);
    expect(o.focusAnnuler).toBe(false);
    expect(f.poser).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ risqueAccepte: true }), 7);
  });

  it('la personne dit non : rien n’est téléchargé', async () => {
    f.plan.mockResolvedValueOnce(pret());
    f.confirmer.mockResolvedValueOnce(false);
    expect(await installerModLocal(KH, KH2, un('Videos en Francais (STEAM)'))).toBe(false);
    expect(f.telecharger).not.toHaveBeenCalled();
  });

  it('« ⬆ Prendre la nouvelle version » : le parcours Nexus habituel du fichier proposé, avec son accord', async () => {
    expect(await prendreNouvelleVersion(KH, KH2, un('MP Cost Reduction', 'archive'))).toBe(true);
    expect(f.installerModNexus).toHaveBeenCalledWith(KH, KH2, { mod_id: 269, nom: 'MP Cost Reduction (Nexus)' }, new Map(), 1109);
    // Sans proposition : rien.
    expect(await prendreNouvelleVersion(KH, KH2, un('Fandub'))).toBe(false);
    expect(f.installerModNexus).toHaveBeenCalledTimes(1);
    expect(f.telecharger).not.toHaveBeenCalled();
  });
});
