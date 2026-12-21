// ZR1-f1 (✅ Seb 21/12, point 6) : un mod proposé qui demande aussi des options de lancement (`options_liees`, des
// ARGUMENTS reliés aux `options_lancement[]` servies) : une ligne par option dans le MÊME accord, une case cochée
// seulement si l'option est conseillée ; une copie qui ne s'y prête pas : « le mod sera posé, mais… » ; l'option cochée
// est posée par la MÊME commande que la fenêtre des options, APRÈS le oui et la pose du mod. Relevé réel : Cyberpunk.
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
  fenetreAccord: vi.fn(async (..._a: unknown[]): Promise<unknown[] | null> => null),
  propositions: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  poserOptions: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ options: [] })),
  canape: false,
}));
vi.mock('$lib/dialogues/fenetres.svelte', async (orig) => ({
  ...(await orig<object>()),
  choisir: (...a: unknown[]) => f.choisir(...a),
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  informer: (...a: unknown[]) => f.informer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  accord: (...a: unknown[]) => f.fenetreAccord(...a),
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
    get: (_c, nom) =>
      nom === 'modDesinstaller'
        ? f.desinstaller
        : nom === 'modInstaller'
          ? f.installer
          : nom === 'lanceurDuJeuOuvert'
            ? f.lanceur
            : nom === 'optionsLancementPropositions'
              ? f.propositions
              : nom === 'optionsLancementPoser'
                ? f.poserOptions
                : async () => null,
  });
  return { ...vrai, api };
});

import { installerModPropose } from './jeu.svelte';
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


const cyber = (etats: string[] = ['a_proposer', 'a_proposer'], phrase: string | null = null) => ({
  propositions: [
    { argument: '-skipStartScreen', titre_fr: "Passer l'écran de démarrage", pourquoi_fr: '', effets_fr: [], conseille: true, boutiques: [], version_jeu_min: null, version_jeu_max: null, source_nom: 'pcgamingwiki', source_url: null, revision: 1, etat: etats[0], motif: null, posee_le: null },
    { argument: '-modded', titre_fr: 'Charger les mods REDmod', pourquoi_fr: '', effets_fr: [], conseille: false, boutiques: [], version_jeu_min: null, version_jeu_max: null, source_nom: 'pcgamingwiki', source_url: null, revision: 1, etat: etats[1], motif: null, posee_le: null },
  ],
  phrase,
  version: null,
});

describe('options_liees dans l’accord d’un mod', () => {
  it('une ligne par option, la conseillée cochée ; le oui : le mod posé PUIS l’option cochée posée par le cœur', async () => {
    f.propositions.mockImplementation(async () => cyber());
    f.fenetreAccord.mockImplementation(async () => ['-skipStartScreen']);
    f.poserOptions.mockImplementation(async () => ({ options: [{ valeur: '-skipStartScreen' }] }));
    expect(await installerModPropose(3, propose({ options_liees: ['-skipStartScreen', '-modded'] }))).toBe(true);
    // L'accord à cases remplace la question simple (un seul oui).
    expect(f.confirmer).not.toHaveBeenCalled();
    const [titre, o] = f.fenetreAccord.mock.calls[0] as [string, { lignes: string[]; elements: { valeur: string; libelle: string; coche: boolean | null }[]; libelleValider: string }];
    expect(titre).toBe('🧩 Installer « Widescreen Fix » ?');
    expect(o.libelleValider).toBe('⬇ Télécharger et installer');
    expect(o.lignes.join('\n')).toContain('Plays in 21:9.');
    expect(o.elements.map((e) => [e.valeur, e.coche])).toEqual([
      ['-skipStartScreen', true],
      ['-modded', false],
    ]);
    expect(o.elements[0].libelle).toBe("Ce mod demande aussi l’option -skipStartScreen au lancement (Passer l'écran de démarrage)");
    // Relecture I1 : une case cochée d'office : le focus va sur « Annuler ».
    expect((o as { focusAnnuler?: boolean }).focusAnnuler).toBe(true);
    expect(f.installer).toHaveBeenCalledTimes(1);
    // Relecture I2 : le mod qui les demande est rangé avec elles.
    expect(f.poserOptions).toHaveBeenCalledWith(3, ['-skipStartScreen', '-modded'], ['-skipStartScreen'], 'Widescreen Fix');
    expect(f.installer.mock.invocationCallOrder[0]).toBeLessThan(f.poserOptions.mock.invocationCallOrder[0]);
    expect(f.toast.mock.calls.some((c) => String(c[0]).includes('Option -skipStartScreen ajoutée'))).toBe(true);
  });

  it('Annuler : ni mod ni option ; la pose du mod échoue : aucune option', async () => {
    f.propositions.mockImplementation(async () => cyber());
    f.fenetreAccord.mockImplementation(async () => null);
    expect(await installerModPropose(3, propose({ options_liees: ['-skipStartScreen'] }))).toBe(false);
    expect(f.installer).not.toHaveBeenCalled();
    expect(f.poserOptions).not.toHaveBeenCalled();
    f.fenetreAccord.mockImplementation(async () => ['-skipStartScreen']);
    f.installer.mockImplementationOnce(async () => Promise.reject({ sorte: 'refus', motif: 'non' }));
    expect(await installerModPropose(3, propose({ options_liees: ['-skipStartScreen'] }))).toBe(false);
    expect(f.poserOptions).not.toHaveBeenCalled();
  });

  it('une copie qui ne s’y prête pas (Epic) : « le mod sera posé, mais l’option ne pourra pas être ajoutée », sans case, rien envoyé au cœur', async () => {
    f.accord.mockImplementation(async () => ({ accepte: true, ligne: null }));
    f.propositions.mockImplementation(async () => cyber(['pas_pour_ta_copie', 'pas_pour_ta_copie'], 'Epic Games ne permet pas à Frogtend d’ajouter une option à ce jeu.'));
    f.fenetreAccord.mockImplementation(async () => []);
    expect(await installerModPropose(4, propose({ options_liees: ['-skipStartScreen'] }))).toBe(true);
    const o = f.fenetreAccord.mock.calls[0][1] as { elements: { libelle: string; coche: boolean | null }[] };
    expect(o.elements).toHaveLength(1);
    expect(o.elements[0].coche).toBeNull();
    expect(o.elements[0].libelle).toContain('le mod sera posé, mais l’option ne pourra pas être ajoutée');
    expect(f.installer).toHaveBeenCalledTimes(1);
    expect(f.poserOptions).not.toHaveBeenCalled();
  });

  it('relecture I1 : les pertes annoncées (effets_fr) et l’anti-triche dits en alertes, le focus sur « Annuler »', async () => {
    f.accord.mockImplementation(async () => ({ accepte: true, ligne: 'Ce jeu est protégé contre la triche (BattlEye).' }));
    const p = cyber();
    p.propositions[1] = { ...p.propositions[1], effets_fr: ['Les succès sont coupés tant que l’option est là.'] as never[] };
    f.propositions.mockImplementation(async () => p);
    f.fenetreAccord.mockImplementation(async () => []);
    expect(await installerModPropose(3, propose({ options_liees: ['-modded'] }))).toBe(true);
    const o = f.fenetreAccord.mock.calls[0][1] as { lignes: string[]; alertes: string[]; elements: { coche: boolean | null }[]; focusAnnuler: boolean };
    expect(o.elements.map((e) => e.coche)).toEqual([false]);
    expect(o.alertes).toEqual(['🛡 Ce jeu est protégé contre la triche (BattlEye).', '⚠ -modded : Les succès sont coupés tant que l’option est là.']);
    // L'anti-triche n'est pas dit deux fois.
    expect(o.lignes.some((l) => l.includes('BattlEye'))).toBe(false);
    expect(o.focusAnnuler).toBe(true);
    // Rien coché : la décochée est passée au cœur (notée « laissée de côté »), avec le mod.
    expect(f.poserOptions).toHaveBeenCalledWith(3, ['-modded'], [], 'Widescreen Fix');
  });

  it('relecture I1 : ni alerte ni case cochée : le focus reste où il était', async () => {
    f.propositions.mockImplementation(async () => cyber());
    f.fenetreAccord.mockImplementation(async () => []);
    await installerModPropose(3, propose({ options_liees: ['-modded'] }));
    const o = f.fenetreAccord.mock.calls[0][1] as { alertes: string[]; focusAnnuler: boolean };
    expect(o.alertes).toEqual([]);
    expect(o.focusAnnuler).toBe(false);
  });

  it('un mod sans options_liees : la question d’avant, les propositions ne sont pas lues', async () => {
    expect(await installerModPropose(3, propose())).toBe(true);
    expect(f.confirmer).toHaveBeenCalled();
    expect(f.fenetreAccord).not.toHaveBeenCalled();
    expect(f.propositions).not.toHaveBeenCalled();
  });
});
