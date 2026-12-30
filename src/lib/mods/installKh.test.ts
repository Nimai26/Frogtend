// 📦 Contrat 1.79 B et C : le parcours d'installation d'un patch KH ou d'un script (fenêtres maison simulées). Fermé :
// le motif dit, rien n'est demandé ni posé. Deux langues : la question une fois, puis la préparation relue. Vérification
// due : rendue à la ligne du mod, rien n'est posé. Prêt : l'accord chiffré (téléchargement et sa durée au débit mesuré,
// place du jeu et de la garde, durée, avertissements, outil), puis la pose sous l'abri dans une fenêtre d'attente :
// « Annuler » prévient le cœur pendant le téléchargement, jamais pendant l'appel de l'outil (dit).
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ModLocalPc, PreparationKhPc } from '$lib/api';

type Fen = { maj: ReturnType<typeof vi.fn>; retablir: ReturnType<typeof vi.fn>; fermer: ReturnType<typeof vi.fn>; surAnnuler?: () => void; message?: string };
const f = vi.hoisted(() => ({
  preparer: vi.fn(),
  langue: vi.fn(async (..._a: unknown[]) => {}),
  poser: vi.fn(),
  retirer: vi.fn(),
  retraitPreparer: vi.fn(),
  integrite: vi.fn(async (..._a: unknown[]) => {}),
  reconnaitre: vi.fn(async (..._a: unknown[]) => false),
  suivre: vi.fn(async (..._a: unknown[]) => ({ etat: 'attente', secondes: 0, repli_permis: false })),
  annuler: vi.fn(async (..._a: unknown[]) => true),
  steam: vi.fn(async (..._a: unknown[]) => {}),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  choisir: vi.fn(async (..._a: unknown[]) => 'Image/dt' as string | null),
  toast: vi.fn((..._a: unknown[]) => 1),
  fen: null as Fen | null,
  progres: null as null | { surProgres?: (p: { etape: string }) => void },
  abri: vi.fn(async (_id: unknown, _q: unknown, fn: () => Promise<unknown>, _o?: unknown) => fn()),
  accord: vi.fn(async (..._a: unknown[]) => ({ accepte: false, ligne: null }) as { accepte: boolean; ligne: string | null; note?: string | null } | null),
  pendant: null as null | (() => void),
}));
vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: {
    modsPcKhPreparer: (...a: unknown[]) => f.preparer(...a),
    modsPcKhLangue: (...a: unknown[]) => f.langue(...a),
    modsPcKhPoser: (...a: unknown[]) => f.poser(...a),
    modsPcKhRetirer: (...a: unknown[]) => f.retirer(...a),
    modsPcKhRetraitPreparer: (...a: unknown[]) => f.retraitPreparer(...a),
    modsPcKhIntegrite: (...a: unknown[]) => f.integrite(...a),
    modsPcKhReconnaitre: (...a: unknown[]) => f.reconnaitre(...a),
    modsPcKhSuivreSteam: (...a: unknown[]) => f.suivre(...a),
    modsPcKhAnnuler: (...a: unknown[]) => f.annuler(...a),
    steamOuvrir: (...a: unknown[]) => f.steam(...a),
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  informer: (...a: unknown[]) => f.informer(...a),
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  choisir: (...a: unknown[]) => f.choisir(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  attente: (_t: string, o: { message?: string; surAnnuler?: () => void }) => {
    f.fen = { maj: vi.fn(), retablir: vi.fn(), fermer: vi.fn(), surAnnuler: o.surAnnuler, message: o.message };
    return f.fen;
  },
}));
vi.mock('./progres.svelte', () => ({
  avecProgres: async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>, _d: unknown, surProgres?: (p: { etape: string }) => void) => {
    f.progres = { surProgres };
    return travail(7);
  },
}));
vi.mock('$lib/dialogues/messages', () => ({ motifDuRefus: (e: unknown) => (e as { motif?: string })?.motif ?? 'refusé' }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'seb' } } }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ debitConnu: () => 10_000_000, tele: { jeux: { 31851: { plateforme: 'Windows', installation: { boutique: { source: 'steam' } } } } } }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (id: unknown, q: unknown, fn: () => Promise<unknown>, o: unknown) => f.abri(id, q, fn, o) }));
vi.mock('$lib/parties/parties', () => ({ aDesEmplacements: () => true }));
vi.mock('./cheatengine', () => ({ accordModSteam: (...a: unknown[]) => f.accord(...a) }));

import { cestFiniKh, installerModKh, retirerModKh, verifierAvecSteam } from './installKh';
import { INTEGRITE_SANS_PREUVE, RECONNUS_PAR_FIREHOUSE, libelleLangue, TEXTE_REPLI, texteAccordKh, texteDuree, texteIntegrite, texteSuiviSteam } from './modsLocaux';

const KH = 31851;
const KH2 = 'kingdomhearts2finalmix';
const M: ModLocalPc = {
  mod_local: '89238d08e12a3c09',
  nom: 'Texture HD KH2',
  description: null,
  version: '3.7',
  sorte: 'patch_kh',
  public: 'tous',
  etat: 'pret',
  fichier: { url: 'u', taille_octets: 5_100_000_000, sha256: 'a'.repeat(64) },
  remplace_par: null,
  pose: false,
} as ModLocalPc;
const PRET: PreparationKhPc = {
  etat: 'pret',
  sorte: 'patch_kh',
  revision_plan: 'r7',
  telechargement_octets: 5_200_000_000,
  place_octets: 12_000_000_000,
  place_garde_octets: 0,
  duree_estimee_s: { min: 600, max: 2640 },
  avertissements: ['Le jeu doit rester fermé.'],
  outil: { cle: 'khpcpatchmanager', nom: 'KHPCPatchManager', revision: '4', taille_octets: 30_000_000, place_octets: 60_000_000 },
  a_faire: { quoi: 'rien' },
  restes_octets: 0,
};

beforeEach(() => {
  for (const x of Object.values(f)) if (typeof x === 'function' && 'mockClear' in x) (x as ReturnType<typeof vi.fn>).mockClear();
  f.preparer.mockReset();
  f.poser.mockReset();
  f.retirer.mockReset();
  f.retraitPreparer.mockReset();
  f.confirmer.mockResolvedValue(true);
  f.choisir.mockResolvedValue('Image/dt');
  f.accord.mockResolvedValue({ accepte: false, ligne: null });
  f.integrite.mockResolvedValue(undefined);
  f.reconnaitre.mockReset();
  f.reconnaitre.mockResolvedValue(false);
  f.fen = null;
  f.progres = null;
});

describe('installerModKh', () => {
  it('fermé (outil pas servi) : le motif dit, rien n’est demandé ni posé', async () => {
    f.preparer.mockResolvedValue({ etat: 'ferme', message: 'Plus tard.' });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false });
    expect(f.informer).toHaveBeenCalledWith('📦 « Texture HD KH2 »', 'Plus tard.');
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(f.poser).not.toHaveBeenCalled();
    expect(f.abri).not.toHaveBeenCalled();
  });

  it('deux langues : la question une fois, la langue gardée, la préparation relue', async () => {
    f.preparer.mockResolvedValueOnce({ ...PRET, a_faire: { quoi: 'langue', langues: ['Image/en', 'Image/dt'] } }).mockResolvedValueOnce(PRET);
    f.poser.mockResolvedValue({ fait: true, message: null, ecran: [], a_activer: null });
    await installerModKh(KH, KH2, M);
    expect(f.choisir).toHaveBeenCalledTimes(1);
    const options = f.choisir.mock.calls[0][1] as { libelle: string }[];
    expect(options.map((o) => o.libelle)).toEqual(['🇬🇧 Anglais / international', '🇯🇵 Japonais']);
    expect(f.langue).toHaveBeenCalledWith(KH, KH2, M.mod_local, 'Image/dt', 'seb');
    expect(f.preparer).toHaveBeenCalledTimes(2);
  });

  it('langue annulée : rien n’est posé', async () => {
    f.preparer.mockResolvedValue({ ...PRET, a_faire: { quoi: 'langue', langues: ['Image/en', 'Image/dt'] } });
    f.choisir.mockResolvedValueOnce(null);
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false });
    expect(f.langue).not.toHaveBeenCalled();
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('vérification due : rendue à la ligne, rien n’est posé ni demandé', async () => {
    const a = { quoi: 'integrite', steam_appid: '2552430', epic: false } as const;
    f.preparer.mockResolvedValue({ ...PRET, a_faire: a });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false, a_faire: a });
    expect(f.confirmer).not.toHaveBeenCalled();
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('besoin 96 : fichiers reconnus par Firehouse (Steam) — dit, la préparation relue, puis l’accord comme d’habitude', async () => {
    const a = { quoi: 'integrite', steam_appid: '2552430', epic: false } as const;
    f.preparer.mockResolvedValueOnce({ ...PRET, a_faire: a }).mockResolvedValueOnce(PRET);
    f.reconnaitre.mockResolvedValue(true);
    f.poser.mockResolvedValue({ fait: true, message: null, ecran: [], a_activer: null });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: true, a_activer: null });
    expect(f.reconnaitre).toHaveBeenCalledWith(KH, KH2, M.mod_local, 'seb');
    expect(f.toast).toHaveBeenCalledWith(RECONNUS_PAR_FIREHOUSE);
    expect(RECONNUS_PAR_FIREHOUSE).toBe('Fichiers d’origine reconnus par Firehouse : pas besoin de vérifier l’intégrité.');
    expect(f.preparer).toHaveBeenCalledTimes(2);
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    expect(f.fen?.fermer).toHaveBeenCalled();
  });

  it('besoin 96 : pas reconnus, ou une erreur — la vérification reste due ; Epic : Firehouse n’est même pas interrogé', async () => {
    const a = { quoi: 'integrite', steam_appid: '2552430', epic: false } as const;
    f.preparer.mockResolvedValue({ ...PRET, a_faire: a });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false, a_faire: a });
    f.reconnaitre.mockRejectedValueOnce({ motif: 'panne' });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false, a_faire: a });
    expect(f.toast).not.toHaveBeenCalledWith(RECONNUS_PAR_FIREHOUSE);
    f.reconnaitre.mockClear();
    const e = { quoi: 'version_changee', steam_appid: null, epic: true } as const;
    f.preparer.mockResolvedValue({ ...PRET, a_faire: e });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false, a_faire: e });
    expect(f.reconnaitre).not.toHaveBeenCalled();
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('Seb 30/12 — un jeu dont on ne sait rien : la note dans l’accord, le focus sur le oui, le risque accepté par ce oui', async () => {
    const note = 'ℹ Frogtend ne sait pas si ce jeu se joue en ligne : dans le doute, joue hors ligne tant que le mod est là.';
    f.accord.mockResolvedValueOnce({ accepte: true, ligne: null, note });
    f.preparer.mockResolvedValue(PRET);
    f.poser.mockResolvedValue({ fait: true, message: null, ecran: [], a_activer: null });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: true, a_activer: null });
    const o = f.confirmer.mock.calls[0][1] as { message: string; focusAnnuler?: boolean };
    expect(o.message).toContain(note);
    expect(o.focusAnnuler).toBe(false);
    expect(f.poser).toHaveBeenCalledWith(KH, KH2, expect.objectContaining({ risqueAccepte: true }), 7);
  });

  it('prêt : accord chiffré (durée du téléchargement au débit mesuré, pas d’annulation pendant l’outil), puis la pose suivie', async () => {
    f.preparer.mockResolvedValue(PRET);
    f.poser.mockResolvedValue({ fait: true, message: null, ecran: [], a_activer: null });
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: true, a_activer: null });
    const msg = (f.confirmer.mock.calls[0][1] as { message: string }).message;
    expect(msg).toContain('copie des fichiers d’origine comprise');
    expect(msg).toContain('de 10 à 44 minutes');
    expect(msg).toContain('au débit mesuré sur ce PC');
    expect(msg).toContain('ne peut pas être annulée');
    expect(msg).toContain('⚠ Le jeu doit rester fermé.');
    expect(msg).toContain('KHPCPatchManager');
    expect(msg).not.toContain('disque des téléchargements');
    expect(f.abri).toHaveBeenCalledWith(KH, 'avant_mod', expect.any(Function), { jeuPc: true });
    expect(f.poser).toHaveBeenCalledWith(KH, KH2, { modLocal: M.mod_local, revisionPlan: 'r7', outilsAcceptes: ['khpcpatchmanager@4'], risqueAccepte: false, profil: 'seb' }, 7);
    expect(f.fen!.fermer).toHaveBeenCalled();
  });

  it('« Annuler » pendant le téléchargement prévient le cœur ; pendant l’outil, rien ne s’interrompt et c’est dit', async () => {
    f.preparer.mockResolvedValue(PRET);
    f.poser.mockImplementation(async () => {
      f.fen!.surAnnuler!();
      expect(f.annuler).toHaveBeenCalledWith(KH, 7, 'seb');
      // Le cœur n'a plus rien à arrêter (téléchargement fini) : « trop tard », dit.
      f.annuler.mockResolvedValueOnce(false);
      f.fen!.surAnnuler!();
      await Promise.resolve();
      await Promise.resolve();
      expect(f.fen!.maj).toHaveBeenLastCalledWith(undefined, expect.stringContaining('Trop tard pour annuler : l’installation continue.'));
      f.progres!.surProgres!({ etape: 'installation' });
      f.annuler.mockClear();
      f.fen!.surAnnuler!();
      expect(f.annuler).not.toHaveBeenCalled();
      expect(f.fen!.retablir).toHaveBeenCalled();
      expect(f.fen!.maj).toHaveBeenLastCalledWith(undefined, expect.stringContaining('ne peut pas être annulée'));
      expect(f.fen!.maj).toHaveBeenLastCalledWith(undefined, expect.stringContaining('Trop tard pour annuler'));
      return { fait: true, message: null, ecran: [], a_activer: null };
    });
    expect((await installerModKh(KH, KH2, M)).fait).toBe(true);
  });

  it('la garde sur un autre disque : sa place annoncée à part', () => {
    const t = texteAccordKh(M, { ...PRET, place_garde_octets: 5_200_000_000 }, null);
    expect(t).toContain('disque des téléchargements de Frogtend');
    expect(t).toContain('la durée sera estimée dès son début');
  });

  it('accord refusé : rien n’est posé', async () => {
    f.preparer.mockResolvedValue(PRET);
    f.confirmer.mockResolvedValueOnce(false);
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false });
    expect(f.poser).not.toHaveBeenCalled();
  });

  it('un échec du cœur : rendu tel quel à la ligne', async () => {
    f.preparer.mockResolvedValue(PRET);
    const e = { fait: false, message: 'L’outil des patchs a échoué.', ecran: [], a_activer: null };
    f.poser.mockResolvedValue(e);
    expect(await installerModKh(KH, KH2, M)).toEqual({ fait: false, echec: e });
  });
});

describe('gestes de la ligne', () => {
  it('« Vérifier avec Steam » : rien sans un oui ; puis le suivi ouvert AVANT la vérification de Steam', async () => {
    f.confirmer.mockResolvedValueOnce(false);
    expect(await verifierAvecSteam(KH, KH2, M.mod_local, '2552430')).toBe(false);
    expect(f.steam).not.toHaveBeenCalled();
    expect(f.suivre).not.toHaveBeenCalled();
    expect(await verifierAvecSteam(KH, KH2, M.mod_local, '2552430')).toBe(true);
    expect(f.suivre).toHaveBeenCalledWith(KH, KH2, M.mod_local, true, 'seb');
    expect(f.steam).toHaveBeenCalledWith('2552430', 'verifier');
    expect(f.suivre.mock.invocationCallOrder[0]).toBeLessThan(f.steam.mock.invocationCallOrder[0]);
  });

  it('le suivi refusé (fermé) : Steam n’est pas ouvert', async () => {
    f.suivre.mockRejectedValueOnce({ motif: 'Plus tard.' });
    expect(await verifierAvecSteam(KH, KH2, M.mod_local, '2552430')).toBe(false);
    expect(f.steam).not.toHaveBeenCalled();
  });

  it('« C’est fini » refusé par le cœur : son motif dit', async () => {
    f.integrite.mockRejectedValueOnce({ motif: 'Steam n’a pas encore vérifié le jeu.' });
    expect(await cestFiniKh(KH, KH2, M.mod_local)).toBe(false);
    expect(f.informer).toHaveBeenCalledWith('🛠 Vérification pas encore finie', 'Steam n’a pas encore vérifié le jeu.');
    expect(await cestFiniKh(KH, KH2, M.mod_local)).toBe(true);
    expect(f.integrite).toHaveBeenLastCalledWith(KH, KH2, M.mod_local, false, 'seb');
  });

  it('le repli des 10 minutes : un second oui qui dit le risque, puis `forcer`', async () => {
    f.confirmer.mockResolvedValueOnce(false);
    expect(await cestFiniKh(KH, KH2, M.mod_local, true)).toBe(false);
    expect(f.integrite).not.toHaveBeenCalled();
    expect((f.confirmer.mock.calls[0][1] as { message: string; danger: boolean }).message).toBe(TEXTE_REPLI);
    expect(await cestFiniKh(KH, KH2, M.mod_local, true)).toBe(true);
    expect(f.integrite).toHaveBeenCalledWith(KH, KH2, M.mod_local, true, 'seb');
  });

  it('retirer : la taille à retélécharger dite avant le oui ; rien sans lui ; puis accord pour CETTE taille', async () => {
    f.retraitPreparer.mockResolvedValue({ rejeu: true, a_telecharger_octets: 3_000_000_000, duree_estimee_s: { min: 60, max: 600 } });
    f.confirmer.mockResolvedValueOnce(false);
    expect(await retirerModKh(KH, KH2, { ...M, pose: true })).toEqual({ fait: false });
    const msg = (f.confirmer.mock.calls[0][1] as { message: string }).message;
    expect(msg).toContain('retélécharger');
    expect(msg).toContain('au débit mesuré sur ce PC');
    expect(f.retirer).not.toHaveBeenCalled();
    f.retirer.mockResolvedValue({ fait: true, message: null, ecran: [], a_activer: null });
    expect(await retirerModKh(KH, KH2, { ...M, pose: true })).toEqual({ fait: true, a_activer: null });
    expect(f.retirer).toHaveBeenCalledWith(KH, KH2, M.mod_local, { telechargementAccepte: 3_000_000_000, suivi: 7 }, 'seb');
  });

  it('retirer un script : aucun rejeu demandé', async () => {
    f.retirer.mockResolvedValue({ fait: true, message: null, ecran: [], a_activer: null });
    await retirerModKh(KH, KH2, { ...M, sorte: 'script_lua', pose: true });
    expect(f.retraitPreparer).not.toHaveBeenCalled();
    expect(f.retirer).toHaveBeenCalledWith(KH, KH2, M.mod_local, { telechargementAccepte: null, suivi: 7 }, 'seb');
  });
});

describe('textes', () => {
  it('langues, durée, vérification honnête, suivi', () => {
    expect(libelleLangue('Image/en')).toBe('🇬🇧 Anglais / international');
    expect(libelleLangue('Image/dt')).toBe('🇯🇵 Japonais');
    expect(texteDuree(null)).toBe('');
    expect(texteDuree({ min: 5, max: 30 })).toBe('Durée estimée : moins d’une minute.');
    expect(texteDuree({ min: 120, max: 120 })).toBe('Durée estimée : environ 2 minutes.');
    const steam = texteIntegrite({ quoi: 'integrite', steam_appid: '1', epic: false });
    expect(steam).toContain(INTEGRITE_SANS_PREUVE);
    expect(steam).toContain('C’est fini');
    expect(texteIntegrite({ quoi: 'integrite', steam_appid: '1', epic: false }, true)).not.toContain('C’est fini');
    expect(texteIntegrite({ quoi: 'version_changee', steam_appid: null, epic: true })).toContain('Epic Games');
    expect(texteSuiviSteam({ etat: 'en_cours', secondes: 3 })).toBe('⏳ Steam vérifie…');
    expect(texteSuiviSteam({ etat: 'fini' })).toBe('✅ Steam a fini.');
    expect(texteAccordKh(M, { ...PRET, outil: null, telechargement_octets: 0 })).not.toContain('L’outil «');
  });
});
