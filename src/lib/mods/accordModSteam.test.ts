// Contrat 1.67 (07/12) : avant un mod ou un pack PC, l'écran suit le risque rendu par le CŒUR (`mods_risque`), qui a
// déjà lu l'anti-triche du savoir du jeu : « aucun » (Cyberpunk 2077) = plus de question ; « présent » = permis, la
// phrase dans l'accord de pose (Seb, 08/12) ; « inconnu » ou rien = la question d'avant. Cheat Engine reste sur `cheatengine_risque`, inchangé.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { RisqueTriche } from '$lib/api';
import eldenring from '../../../src-tauri/fixtures/nexus167/savoir-fictif-eldenring-present.json';

const PHRASE = (eldenring as unknown as { anti_triche: { texte: string } }).anti_triche.texte;

const f = vi.hoisted(() => ({
  journal: [] as string[],
  mods: null as RisqueTriche | null,
  erreur: null as unknown,
  toasts: [] as string[],
  ce: { anti_triche: null, en_ligne: null, inconnu: true } as RisqueTriche,
  messages: [] as string[],
  oui: true,
}));

vi.mock('$lib/api', () => ({
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
  api: {
    modsRisque: async (_id: number, domaine?: string | null) => {
      f.journal.push(domaine ? `mods_risque ${domaine}` : 'mods_risque');
      if (f.erreur) throw f.erreur;
      if (!f.mods) throw new Error('hors ligne');
      return f.mods;
    },
    cheatengineRisque: async () => {
      f.journal.push('cheatengine_risque');
      return f.ce;
    },
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: async (titre: string, o: { message?: string }) => {
    f.journal.push(`question ${titre}`);
    f.messages.push(o.message ?? '');
    return f.oui;
  },
  informer: async (titre: string, message: string) => {
    f.journal.push(`dit ${titre}`);
    f.messages.push(message);
  },
  toast: (m: string) => {
    f.toasts.push(m);
    return 1;
  },
}));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: async () => undefined }));

import { accordCheatEngine, accordModSteam, decisionModSteam, NOTE_RISQUE_INCONNU, NOTE_RISQUE_INCONNU_CE } from './cheatengine';

beforeEach(() => {
  f.journal = [];
  f.messages = [];
  f.oui = true;
  f.mods = null;
  f.erreur = null;
  f.toasts = [];
  f.ce = { anti_triche: null, en_ligne: null, inconnu: true };
});

describe('Contrat 1.67 : l’anti-triche du savoir avant un mod PC', () => {
  it('Cyberpunk 2077 (« aucun ») : aucune question, la pose est libre', async () => {
    f.mods = { anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null };
    expect(await accordModSteam(12, true)).toEqual({ accepte: false, ligne: null, note: null });
    expect(f.journal).toEqual(['mods_risque']);
  });

  it('Seb 30/12 — XCOM 2 (« inconnu ») ou Firehouse d’avant 1.67 (jeu de boutique) : AUCUNE fenêtre, la ligne discrète pour l’accord', async () => {
    f.mods = { anti_triche: null, en_ligne: null, inconnu: true, anti_triche_texte: null };
    expect(await accordModSteam(12, true)).toEqual({ accepte: true, ligne: null, note: NOTE_RISQUE_INCONNU });
    expect(f.journal).toEqual(['mods_risque']);
    // Sans le cœur (erreur) : inconnu, la même ligne, aucune fenêtre (le « non » de la fenêtre d'avant n'existe plus).
    f.journal = [];
    f.mods = null;
    f.oui = false;
    expect(await accordModSteam(12, true)).toEqual({ accepte: true, ligne: null, note: NOTE_RISQUE_INCONNU });
    expect(f.journal).toEqual(['mods_risque']);
    expect(NOTE_RISQUE_INCONNU.startsWith('ℹ')).toBe(true);
  });

  it('hors boutique (Seb, 08/12) : inconnu, en ligne ou le cœur illisible ne posent aucune question', async () => {
    f.mods = { anti_triche: null, en_ligne: 'true', inconnu: true, anti_triche_texte: null };
    expect(await accordModSteam(12, false)).toEqual({ accepte: false, ligne: null, note: null });
    f.mods = null;
    expect(await accordModSteam(12, false)).toEqual({ accepte: false, ligne: null, note: null });
    expect(f.journal).toEqual(['mods_risque', 'mods_risque']);
  });

  it('un jeton refusé (401) : dit, aucune question, rien ne s’installe ; une autre erreur : inconnu, la ligne discrète', async () => {
    f.erreur = { sorte: 'jeton_refuse', motif: 'Firehouse ne reconnaît plus cet appareil.' };
    expect(await accordModSteam(12, true)).toBeNull();
    expect(f.journal).toEqual(['mods_risque']);
    expect(f.toasts).toEqual(['Firehouse ne reconnaît plus cet appareil.']);
    f.journal = [];
    f.erreur = { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    expect(await accordModSteam(12, true)).toEqual({ accepte: true, ligne: null, note: NOTE_RISQUE_INCONNU });
    expect(f.journal).toEqual(['mods_risque']);
    // Hors boutique, le 401 est dit aussi.
    f.erreur = { sorte: 'jeton_refuse', motif: 'Firehouse ne reconnaît plus cet appareil.' };
    expect(await accordModSteam(12, false)).toBeNull();
  });

  it('« présent » (Seb, 08/12) : permis, aucune fenêtre de plus, la phrase pour l’accord de pose — même si le jeu se joue en ligne', async () => {
    for (const boutique of [true, false]) {
      f.journal = [];
      f.mods = { anti_triche: 'Easy Anti-Cheat', en_ligne: 'true', inconnu: false, anti_triche_texte: PHRASE };
      expect(await accordModSteam(12, boutique)).toEqual({ accepte: true, ligne: PHRASE, note: null });
      expect(f.journal).toEqual(['mods_risque']);
    }
  });

  it('le domaine qui sera posé : le cœur lit SON savoir (l’écran dit ce que la pose dira)', async () => {
    f.mods = { anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: null };
    expect(await accordModSteam(12, false, 'eldenring')).toEqual({ accepte: true, ligne: 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.', note: null });
    expect(f.journal).toEqual(['mods_risque eldenring']);
  });

  it('un anti-triche trouvé dans le dossier du jeu : la phrase du cœur, telle quelle', () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    expect(decisionModSteam({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: phrase }, false)).toEqual({ sorte: 'anti_triche', ligne: phrase });
  });

  it('un dossier trop grand pour être inspecté : le refus de la pose, dit AVANT, tel quel (aucune question)', async () => {
    const refus = 'Ce jeu a trop de fichiers pour vérifier qu’aucun anti-triche ne le protège : dans le doute, Frogtend n’y installe pas de mod.';
    f.mods = { anti_triche: null, en_ligne: null, inconnu: true, anti_triche_texte: null, refus };
    expect(await accordModSteam(12, true)).toBeNull();
    expect(f.journal).toEqual(['mods_risque', 'dit 🧩 Pas de mod pour ce jeu']);
    expect(f.messages).toEqual([refus]);
  });

  it('un jeu en ligne selon Firehouse malgré « aucun » (le cœur garde la question) : la fenêtre reste (risque CONNU)', async () => {
    f.mods = { anti_triche: null, en_ligne: 'true', inconnu: false, anti_triche_texte: null };
    expect(await accordModSteam(12, true)).toEqual({ accepte: true, ligne: null, note: null });
    expect(f.journal).toEqual(['mods_risque', 'question ⚠ Risque de bannissement']);
    expect(f.messages[0]).toContain('se joue aussi en ligne');
  });

  it('Cheat Engine : l’écran suit SON risque (`cheatengine_risque`) — inconnu pour lui (Seb 02/01) : aucune fenêtre, une note, accepté', async () => {
    f.mods = { anti_triche: null, en_ligne: null, inconnu: false, anti_triche_texte: null };
    expect(await accordCheatEngine(12)).toBe(true);
    expect(f.journal).toEqual(['cheatengine_risque']);
    expect(f.toasts).toEqual([NOTE_RISQUE_INCONNU_CE]);
  });

  it('Cheat Engine : un jeu en ligne garde la question ; non : rien ne se branche', async () => {
    f.ce = { anti_triche: null, en_ligne: 'true', inconnu: false };
    f.oui = false;
    expect(await accordCheatEngine(12)).toBeNull();
    expect(f.journal).toEqual(['cheatengine_risque', 'question ⚠ Risque de bannissement']);
    expect(f.toasts).toEqual([]);
  });

  it('Cheat Engine : un anti-triche n’est plus un refus (Seb, 09/12) — la question, avec sa phrase ; non : rien', async () => {
    f.ce = { anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: 'Ce jeu a un anti-triche (BattlEye) : la triche est à réserver au jeu hors ligne.' };
    expect(await accordCheatEngine(12)).toBe(true);
    expect(f.journal).toEqual(['cheatengine_risque', 'question ⚠ Risque de bannissement']);
    expect(f.messages[0]).toContain('Ce jeu a un anti-triche (BattlEye) : la triche est à réserver au jeu hors ligne.');
    f.oui = false;
    expect(await accordCheatEngine(12)).toBeNull();
  });
});
