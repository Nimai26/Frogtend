// 🧩 M2a : les mods d'un jeu PC depuis « ⚙ Gérer le jeu » — l'entrée « 🎯 Triches et mods » (TM1, 16/12 : la seule)
// ouvre la PAGE des mods et des triches (bureau et canapé) pour n'importe quel jeu PC hors boutique, Steam, GOG ou Epic (les gardes du cœur), jamais pour une autre boutique ;
// et les deux actions que la page reprend de l'ancienne liste : retirer un mod posé, installer un mod proposé (le
// risque d'un jeu en ligne demandé pour TOUT jeu de boutique, GOG compris ; « à côté du programme » jamais pour lui).
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { JeuPc, ModInstalle } from '$lib/api';
import type { ModJeu } from '$lib/mods/mods';

const f = vi.hoisted(() => ({
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  goto: vi.fn(async (..._a: unknown[]) => {}),
  accord: vi.fn(async (..._a: unknown[]): Promise<{ accepte: boolean; ligne: string | null } | null> => ({ accepte: false, ligne: null })),
  copie: vi.fn(async (..._a: unknown[]) => true),
  abri: vi.fn(async (_id: number, _op: string, faire: () => Promise<unknown>) => faire()),
  desinstaller: vi.fn(async (..._a: unknown[]) => ({ gardes: [], laisses_a_la_boutique: [] })),
  installer: vi.fn(async (..._a: unknown[]) => ({ ajoutes: 2, remplaces: 1 })),
  /** Lot LO : le lanceur de la boutique du jeu ouvert (`null` : fermé). */
  lanceur: vi.fn(async (..._a: unknown[]): Promise<string | null> => null),
  canape: false,
}));
vi.mock('$lib/dialogues/fenetres.svelte', async (orig) => ({
  ...(await orig<object>()),
  choisir: (...a: unknown[]) => f.choisir(...a),
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  informer: (...a: unknown[]) => f.informer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
}));
vi.mock('$app/navigation', () => ({ goto: (...a: unknown[]) => f.goto(...a) }));
vi.mock('$lib/mods/cheatengine', async (orig) => ({ ...(await orig<object>()), accordModSteam: (...a: unknown[]) => f.accord(...a) }));
vi.mock('$lib/mods/copieAvantMod', () => ({ proposerCopieAvantMod: (...a: unknown[]) => f.copie(...a) }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: (...a: unknown[]) => f.abri(...(a as Parameters<typeof f.abri>)) }));
vi.mock('$lib/mods/progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>) => travail(7) }));
vi.mock('$lib/taodbox/canape', async (orig) => ({ ...(await orig<object>()), auCanape: () => f.canape, seulementAuBureau: async () => f.canape }));
vi.mock('$lib/api', async (orig) => {
  const vrai = await orig<typeof import('$lib/api')>();
  // Tout autre appel au cœur : une réponse vide (le menu ne doit jamais en dépendre pour les mods).
  const api = new Proxy({} as Record<string, unknown>, {
    get: (_c, nom) => (nom === 'modDesinstaller' ? f.desinstaller : nom === 'modInstaller' ? f.installer : nom === 'lanceurDuJeuOuvert' ? f.lanceur : async () => null),
  });
  return { ...vrai, api };
});

import { gererJeu, installerModPropose, modsPcPossibles, retirerModPose, tablesCePossibles } from './jeu.svelte';
import { reprendreRetourTriches } from '$lib/mods/pageTriches';
import { tele } from './telechargements.svelte';

function jeu(id: number, boutique: { source: string; cle: string } | null, x: Partial<JeuPc> = {}): JeuPc {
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
    installation: { dossier: 'X', methode: { sorte: 'aucune' }, lanceur: { programme: 'jeu.exe', arguments: [], dossier: 'X' }, fichier_du_jeu: null, installe_le: '1', boutique },
    temps_jeu: 0,
    derniere_partie: null,
    recus: 0,
    ...x,
  };
}
const fichier = { nom: 'x.zip', taille: 2048, sha256: null, url: 'https://github.com/a/b/releases/download/v1/x.zip', licence: 'MIT', licence_libre: true, pre_version: false, depot: 'a/b', depot_deplace: false, methode: 'extraire', cible: { base: 'jeu', dossier: '' }, a_confirmer: false, consignes_url: null };
const propose = (x: Partial<ModJeu> = {}): ModJeu => ({ nom: 'Widescreen Fix', description: 'Plays in 21:9.', fichiers: [fichier], ...x });
const pose: ModInstalle = { cle: 'm1', mod_nom: 'DXVK', fichier: 'dxvk.zip', pose_le: '1', etat: 'installe', fichiers: [] };

beforeEach(() => {
  for (const x of Object.values(f)) if (typeof x === 'function') x.mockClear();
  f.canape = false;
  f.confirmer.mockImplementation(async () => true);
  f.accord.mockImplementation(async () => ({ accepte: false, ligne: null }));
  f.choisir.mockImplementation(async () => null);
  tele.jeux = {
    1: jeu(1, null),
    2: jeu(2, { source: 'steam', cle: '1091500' }),
    3: jeu(3, { source: 'gog', cle: '1423049311' }),
    4: jeu(4, { source: 'epic', cle: 'abc' }),
    5: jeu(5, null, { installation: null, etat: 'telecharge' }),
    6: jeu(6, { source: 'amazon', cle: 'x' }),
  };
});

describe('les jeux PC qui peuvent recevoir des mods', () => {
  it('hors boutique, Steam, GOG et Epic ; pas une autre boutique ; pas un jeu pas installé ; pas un jeu inconnu', () => {
    expect([1, 2, 3, 4, 6, 5, 99].map(modsPcPossibles)).toEqual([true, true, true, true, false, false, false]);
  });

  it('TM1 : « ⚙ Gérer le jeu » d’un jeu GOG — UNE entrée « 🎯 Triches et mods » (mods, packs, trainer, Cheat Engine, tables), qui ouvre la page unique (bureau, puis canapé)', async () => {
    f.choisir.mockImplementation(async (_t: unknown, options: unknown) => ((options as { valeur: string }[]).some((o) => o.valeur === 'triches') ? 'triches' : null));
    await gererJeu(3);
    const options = f.choisir.mock.calls[0][1] as { valeur: string; libelle: string; detail?: string }[];
    const entrees = options.filter((o) => /Mods|Triches/.test(o.libelle));
    expect(entrees).toEqual([{ valeur: 'triches', libelle: '🎯 Triches et mods', detail: 'mods, packs, trainer, Cheat Engine, tables — pour ce jeu' }]);
    expect(f.goto).toHaveBeenCalledWith('/triches?jeu=3');
    // Au retour, le focus reviendra sur « 🎯 Triches et mods » de ce jeu (fiche ou panneau).
    expect(reprendreRetourTriches(3)).toBe(true);
    f.canape = true;
    await gererJeu(1);
    expect(f.goto).toHaveBeenLastCalledWith('/taodbox/triches?jeu=1');
  });

  it('tables Cheat Engine (1.68) : comme les mods, jamais pour un jeu d’émulateur', () => {
    tele.jeux[7] = jeu(7, null, { installation: { ...jeu(7, null).installation!, fichier_du_jeu: 'X/jeu.iso' } });
    expect([1, 2, 3, 4, 6, 5, 7, 99].map(tablesCePossibles)).toEqual([true, true, true, true, false, false, false, false]);
  });

  it('« ⚙ Gérer le jeu » : « 🎯 Triches et mods » ouvre sa page au bureau ET au canapé (Seb, 09/12), focus retenu', async () => {
    f.choisir.mockImplementation(async (_t: unknown, options: unknown) => ((options as { valeur: string }[]).some((o) => o.valeur === 'triches') ? 'triches' : null));
    await gererJeu(2);
    expect(f.goto).toHaveBeenLastCalledWith('/triches?jeu=2');
    expect(reprendreRetourTriches(2)).toBe(true);
    expect(reprendreRetourTriches(2)).toBe(false);
    f.canape = true;
    await gererJeu(1);
    expect(f.goto).toHaveBeenLastCalledWith('/taodbox/triches?jeu=1');
    // Au canapé : rien de retenu (pas de fiche où revenir).
    expect(reprendreRetourTriches(1)).toBe(false);
  });

  it('un jeu d’une boutique que le cœur n’accepte pas encore : « 🎯 Triches et mods » sans mods (Cheat Engine, tables)', async () => {
    await gererJeu(6);
    const options = f.choisir.mock.calls[0][1] as { valeur: string; libelle: string; detail?: string }[];
    expect(options.filter((o) => /Mods|Triches/.test(o.libelle))).toEqual([{ valeur: 'triches', libelle: '🎯 Triches et mods', detail: 'Cheat Engine, tables — pour ce jeu' }]);
  });

  it('TM1 : un jeu d’émulateur installé — « 🎯 Triches et mods » (codes de triche) ; un jeu pas installé : aucune entrée', async () => {
    tele.jeux[8] = jeu(8, null, { plateforme: 'Super Nintendo', installation: { ...jeu(8, null).installation!, fichier_du_jeu: 'X/jeu.sfc' } });
    await gererJeu(8);
    const options = f.choisir.mock.calls[0][1] as { valeur: string; libelle: string; detail?: string }[];
    expect(options.filter((o) => /Mods|Triches/.test(o.libelle))).toEqual([{ valeur: 'triches', libelle: '🎯 Triches et mods', detail: 'codes de triche — pour ce jeu' }]);
    f.choisir.mockClear();
    await gererJeu(5);
    expect((f.choisir.mock.calls[0][1] as { valeur: string }[]).some((o) => o.valeur === 'triches')).toBe(false);
  });
});

describe('retirer un mod posé', () => {
  it('confirmation, parties à l’abri, puis le cœur ; « Annuler » ne fait rien', async () => {
    expect(await retirerModPose(3, pose)).toBe(true);
    expect(f.confirmer.mock.calls[0][0]).toBe('🧩 Retirer « DXVK » ?');
    expect(f.abri).toHaveBeenCalledWith(3, 'avant_mod', expect.any(Function), { jeuPc: true });
    expect(f.desinstaller).toHaveBeenCalledWith(3, 'm1');
    f.desinstaller.mockClear();
    f.confirmer.mockImplementation(async () => false);
    expect(await retirerModPose(3, pose)).toBe(false);
    expect(f.desinstaller).not.toHaveBeenCalled();
  });
  it('lot LO : GOG Galaxy ouvert, dit en une ligne (retrait ; « Remettre le jeu comme avant » : remise en état), le retrait se fait', async () => {
    f.lanceur.mockImplementation(async () => 'GOG Galaxy');
    expect(await retirerModPose(3, pose)).toBe(true);
    expect(f.lanceur).toHaveBeenCalledWith(3);
    expect((f.confirmer.mock.calls.at(-1)![1] as { message: string }).message.split('\n\n').at(-1)).toBe(
      'ℹ GOG Galaxy est ouvert : évite de mettre le jeu à jour dans GOG Galaxy pendant le retrait.',
    );
    expect(f.desinstaller).toHaveBeenCalledWith(3, 'm1');
    await retirerModPose(3, { ...pose, etat: 'interrompu' } as ModInstalle);
    expect((f.confirmer.mock.calls.at(-1)![1] as { message: string }).message.split('\n\n').at(-1)).toBe(
      'ℹ GOG Galaxy est ouvert : évite de mettre le jeu à jour dans GOG Galaxy pendant la remise en état.',
    );
    // Un jeu sans boutique : pas lu ; lanceur fermé : rien.
    f.lanceur.mockClear();
    await retirerModPose(1, pose);
    expect(f.lanceur).not.toHaveBeenCalled();
    expect((f.confirmer.mock.calls.at(-1)![1] as { message: string }).message).not.toContain('est ouvert');
    f.lanceur.mockImplementation(async () => null);
  });
  it('M2c : un mod posé d’après Firehouse dit ce que son retrait fait aux parties ; les réglages absents : leur nombre, en français simple', async () => {
    f.desinstaller.mockImplementationOnce(async () => ({ gardes: [], laisses_a_la_boutique: [], lignes_absentes: ['*Immersive Citizens - ELE patch.esp'] }) as never);
    const nexus: ModInstalle = { ...pose, mod_nom: 'Immersive Citizens', domaine: 'skyrimspecialedition', mod_id: 173, sauvegardes: 'Retirer un mod de contenu peut casser une partie en cours.' };
    expect(await retirerModPose(3, nexus)).toBe(true);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('💾 Tes parties : Retirer un mod de contenu');
    const dits = f.toast.mock.calls.map((c) => String(c[0]));
    expect(dits.some((t) => t.includes('Un réglage qui allumait ce mod'))).toBe(true);
    // Jamais le nom technique de la ligne.
    expect(dits.some((t) => t.includes('.esp'))).toBe(false);
    // Un mod d'avant (sans texte des parties) : le message d'avant, inchangé.
    f.confirmer.mockClear();
    await retirerModPose(3, pose);
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).not.toContain('💾');
  });
  it('M3b : un mod confié à Fluffy — le geste d’abord, puis un OUI explicite ; jamais d’abri ni de retrait sans ce oui', async () => {
    const confie: ModInstalle = {
      ...pose,
      mod_nom: 'Skip Intro Movies',
      domaine: 'residentevil42023',
      mod_id: 3169,
      outils_requis: ['fluffy'],
      archive_deposee: { outil: 'fluffy', dossier_outil: 'X:/o/fluffy', racine: 'Games/RE4R', chemin: 'Games/RE4R/Mods/a.zip', nom: 'a.zip', sha256: '0'.repeat(64) },
      indice_actif: true,
    };
    f.canape = true;
    expect(await retirerModPose(3, confie)).toBe(true);
    const [titreGeste, geste] = f.informer.mock.calls[0];
    expect(titreGeste).toBe('✋ D’abord, dans Fluffy Mod Manager');
    expect(String(geste)).toContain('désactive « Skip Intro Movies » dans Fluffy');
    expect(String(geste)).toContain('à la souris, sur l’écran du PC');
    expect(String(geste)).toContain('Fluffy semble encore l’avoir activé');
    expect(f.confirmer.mock.calls[0][0]).toBe('✋ As-tu désactivé « Skip Intro Movies » dans Fluffy ?');
    expect((f.confirmer.mock.calls[0][1] as { message: string }).message).toContain('Sinon le jeu garde des fichiers modifiés.');
    expect(f.desinstaller).toHaveBeenCalledWith(3, 'm1', true);
    expect(f.abri).not.toHaveBeenCalled();
    // « Non » : rien n'est retiré.
    f.desinstaller.mockClear();
    f.confirmer.mockImplementation(async () => false);
    expect(await retirerModPose(3, confie)).toBe(false);
    expect(f.desinstaller).not.toHaveBeenCalled();
    // Une archive changée depuis : gardée, et dit.
    f.confirmer.mockImplementation(async () => true);
    f.desinstaller.mockImplementationOnce(async () => ({ gardes: [], laisses_a_la_boutique: [], archive_changee: true }) as never);
    await retirerModPose(3, confie);
    expect(f.toast.mock.calls.some((c) => String(c[0]).includes('gardée telle quelle'))).toBe(true);
  });
});

describe('retirer un mod d’un jeu Epic', () => {
  it('après une mise à jour d’Epic : le geste « Vérifier » d’Epic est seulement dit (aucune adresse, aucun Steam)', async () => {
    expect(await retirerModPose(4, { ...pose, steam_mis_a_jour: true })).toBe(true);
    const [titre, texte] = f.informer.mock.calls[0];
    expect(titre).toBe('🛠 Si le jeu ne démarre plus');
    expect(String(texte)).toContain('Gérer ▸ Vérifier');
    // Un fichier laissé à la boutique suffit aussi.
    f.informer.mockClear();
    f.desinstaller.mockImplementationOnce(async () => ({ gardes: [], laisses_a_la_boutique: ['data.pak'] }) as never);
    await retirerModPose(4, pose);
    expect(f.informer).toHaveBeenCalledTimes(1);
    // Ni mise à jour ni fichier laissé : rien à dire.
    f.informer.mockClear();
    await retirerModPose(4, pose);
    expect(f.informer).not.toHaveBeenCalled();
  });
});

describe('installer un mod proposé', () => {
  it('un jeu GOG : le risque d’un jeu en ligne est demandé d’abord, puis passé au cœur', async () => {
    f.accord.mockImplementation(async () => ({ accepte: true, ligne: null }));
    expect(await installerModPropose(3, propose())).toBe(true);
    expect(f.accord).toHaveBeenCalledWith(3, true);
    expect(f.installer).toHaveBeenCalledWith(3, 'Widescreen Fix', 'x.zip', false, 7, true);
    // Le message ne parle pas de Steam pour un jeu GOG.
    const message = (f.confirmer.mock.calls.at(-1)![1] as { message: string }).message;
    expect(message).not.toMatch(/Steam/);
    expect(message).toMatch(/sa boutique/);
  });

  it('un mod « à confirmer » au canapé : « au bureau seulement » AVANT le risque (rien n’est lu ni demandé)', async () => {
    f.canape = true;
    expect(await installerModPropose(3, propose({ fichiers: [{ ...fichier, a_confirmer: true }] }))).toBe(false);
    expect(f.accord).not.toHaveBeenCalled();
    expect(f.choisir).not.toHaveBeenCalled();
    expect(f.installer).not.toHaveBeenCalled();
  });

  it('un refus (dossier trop grand) : rien n’est installé', async () => {
    f.accord.mockImplementation(async () => null);
    expect(await installerModPropose(2, propose())).toBe(false);
    expect(f.installer).not.toHaveBeenCalled();
  });

  it('un anti-triche connu (Seb, 08/12), jeu hors boutique : permis, UNE ligne dans l’accord, l’accord passé au cœur', async () => {
    const phrase = 'Ce jeu a un anti-triche (Easy Anti-Cheat) : les mods sont à réserver au jeu hors ligne.';
    f.accord.mockImplementation(async () => ({ accepte: true, ligne: phrase }));
    expect(await installerModPropose(1, propose())).toBe(true);
    expect(f.accord).toHaveBeenCalledWith(1, false);
    const message = (f.confirmer.mock.calls.at(-1)![1] as { message: string }).message;
    expect(message.split('\n\n').filter((l) => l.includes('anti-triche'))).toEqual([`🛡 ${phrase}`]);
    expect(f.installer).toHaveBeenCalledWith(1, 'Widescreen Fix', 'x.zip', false, 7, true);
  });

  it('un jeu hors boutique : le risque lu sans question de boutique ; « à côté du programme » proposé pour un mod à confirmer', async () => {
    f.choisir.mockImplementation(async () => 'programme');
    const m = propose({ fichiers: [{ ...fichier, a_confirmer: true }] });
    expect(await installerModPropose(1, m)).toBe(true);
    expect(f.accord).toHaveBeenCalledWith(1, false);
    expect((f.choisir.mock.calls[0][1] as { valeur: string }[]).map((o) => o.valeur)).toEqual(['page', 'racine', 'programme']);
    expect(f.installer).toHaveBeenCalledWith(1, 'Widescreen Fix', 'x.zip', true, 7, false);
  });

  it('un jeu de boutique (GOG) : jamais « à côté du programme » (la boutique le lance)', async () => {
    f.choisir.mockImplementation(async () => 'racine');
    await installerModPropose(3, propose({ fichiers: [{ ...fichier, a_confirmer: true }] }));
    expect((f.choisir.mock.calls[0][1] as { valeur: string }[]).map((o) => o.valeur)).toEqual(['page', 'racine']);
  });

  it('lot LO : GOG Galaxy ouvert, dit en une ligne dans l’accord ; on installe quand même ; jeu sans boutique : pas cherché', async () => {
    f.lanceur.mockImplementation(async () => 'GOG Galaxy');
    expect(await installerModPropose(3, propose())).toBe(true);
    expect(f.lanceur).toHaveBeenCalledWith(3);
    const message = (f.confirmer.mock.calls.at(-1)![1] as { message: string }).message;
    expect(message.split('\n\n').at(-1)).toBe('ℹ GOG Galaxy est ouvert : évite de mettre le jeu à jour dans GOG Galaxy pendant l’installation.');
    expect(f.installer).toHaveBeenCalled();
    f.lanceur.mockClear();
    expect(await installerModPropose(1, propose())).toBe(true);
    expect(f.lanceur).not.toHaveBeenCalled();
    // La commande en échec : l'accord sans la ligne.
    f.lanceur.mockImplementation(async () => Promise.reject({ sorte: 'disque', motif: 'x' }));
    expect(await installerModPropose(3, propose())).toBe(true);
    expect((f.confirmer.mock.calls.at(-1)![1] as { message: string }).message).not.toContain('est ouvert');
    f.lanceur.mockImplementation(async () => null);
  });

  it('« Annuler » l’accord chiffré : rien n’est installé', async () => {
    f.confirmer.mockImplementation(async () => false);
    expect(await installerModPropose(1, propose())).toBe(false);
    expect(f.installer).not.toHaveBeenCalled();
  });
});
