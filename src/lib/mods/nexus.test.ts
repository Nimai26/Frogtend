// 🧩 M2a : un mod de Nexus pour un jeu de boutique. Le cœur exige l'accord de risque (jeu en ligne) pour Steam ET GOG,
// et Frogtend ne connaît pas le programme d'un jeu de boutique : pour tout jeu de boutique, le risque est demandé
// d'abord, puis passé au cœur, et « à côté du programme » n'est jamais proposé. Hors boutique : ni l'un ni l'autre.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { InfosNexus, LienNexus } from './nexus.svelte';

const f = vi.hoisted(() => ({
  liens: [] as LienNexus[],
  infos: null as unknown,
  choisir: vi.fn(async (..._a: unknown[]): Promise<unknown> => 'racine'),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  accord: vi.fn(async (..._a: unknown[]): Promise<{ accepte: boolean; ligne: string | null } | null> => ({ accepte: true, ligne: null })),
  installer: vi.fn(async (..._a: unknown[]) => ({ ajoutes: 1, remplaces: 0, identiques: 0 })),
}));
vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  api: {
    nexusLiens: async () => f.liens,
    nexusLienInfos: async () => f.infos,
    nexusOublierLien: async () => {},
    nexusEtat: async () => ({ cle_enregistree: true }),
    nexusInstaller: (...a: unknown[]) => f.installer(...a),
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  choisir: (...a: unknown[]) => f.choisir(...a),
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  demander: vi.fn(),
  informer: vi.fn(async () => {}),
  toast: vi.fn(),
}));
vi.mock('./cheatengine', () => ({ accordModSteam: (...a: unknown[]) => f.accord(...a) }));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: async () => true }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, t: (s: number) => Promise<unknown>) => t(9) }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: async (_i: number, _o: string, faire: () => Promise<unknown>) => faire() }));
vi.mock('$lib/web', () => ({ ouvrirPageWeb: vi.fn() }));

import { traiterLiensNexus } from './nexus.svelte';

let n = 0;
function lien(infos: Partial<InfosNexus>) {
  n++;
  f.liens = [{ n, jeu_id: 3, mod_nom: 'Un mod', domaine: 'unjeu', mod_id: 1, fichier_id: 2 }];
  f.infos = { jeu_id: 3, titre: 'Un jeu', mod_nom: 'Un mod', fichier: 'a.zip', taille_ko: 10, pris_en_charge: true, expire: false, steam: false, ...infos };
}
const options = () => (f.choisir.mock.calls[0][1] as { valeur: string }[]).map((o) => o.valeur);

beforeEach(() => {
  f.choisir.mockClear();
  f.confirmer.mockClear();
  f.accord.mockClear();
  f.installer.mockClear();
});

describe('un mod de Nexus selon la boutique du jeu', () => {
  it('un jeu GOG : le risque demandé puis passé au cœur ; jamais « à côté du programme » ; aucun mot de Steam', async () => {
    lien({ boutique: 'gog' });
    await traiterLiensNexus();
    expect(f.accord).toHaveBeenCalledWith(3, true);
    expect(options()).toEqual(['racine', 'page']);
    expect(f.installer).toHaveBeenCalledWith(n, false, 9, true);
    const message = (f.confirmer.mock.calls.at(-1)![1] as { message: string }).message;
    expect(message).not.toMatch(/Steam/);
    expect(message).toMatch(/sa boutique/);
  });

  it('un jeu Steam (même d’un cœur plus ancien qui ne dit que `steam`) : comme avant', async () => {
    lien({ steam: true });
    await traiterLiensNexus();
    expect(f.accord).toHaveBeenCalledWith(3, true);
    expect(options()).toEqual(['racine', 'page']);
  });

  it('hors boutique : le risque lu comme un jeu hors boutique (aucune question), « à côté du programme » proposé', async () => {
    f.accord.mockImplementationOnce(async () => ({ accepte: false, ligne: null }));
    lien({ boutique: null });
    await traiterLiensNexus();
    expect(f.accord).toHaveBeenCalledWith(3, false);
    expect(options()).toEqual(['racine', 'programme', 'page']);
    expect(f.installer).toHaveBeenCalledWith(n, false, 9, false);
  });

  it('un anti-triche connu (Seb, 08/12), même hors boutique : permis, la phrase dans l’accord, l’accord passé au cœur', async () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    f.accord.mockImplementationOnce(async () => ({ accepte: true, ligne: phrase }));
    lien({ boutique: null });
    await traiterLiensNexus();
    const message = (f.confirmer.mock.calls.at(-1)![1] as { message: string }).message;
    expect(message.split('\n\n').filter((l) => l.includes('anti-triche'))).toEqual([`🛡 ${phrase}`]);
    expect(f.installer).toHaveBeenCalledWith(n, false, 9, true);
  });

  it('un refus (dossier trop grand) : rien n’est installé', async () => {
    f.accord.mockImplementationOnce(async () => null);
    lien({ boutique: 'gog' });
    await traiterLiensNexus();
    expect(f.installer).not.toHaveBeenCalled();
  });
});
