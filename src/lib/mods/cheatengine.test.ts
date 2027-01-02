import { describe, expect, it } from 'vitest';
import gta from '../../../src-tauri/fixtures/simule/triche-steam-gta5.json';
import xcom from '../../../src-tauri/fixtures/simule/triche-steam-xcom2.json';
import { decisionCheatEngine, decisionModSteam, NOTE_RISQUE_INCONNU_CE } from './cheatengine';

describe('Un mod dans un jeu PC (lot B3 ; Seb, 08/12)', () => {
  it('un anti-triche : permis avec sa ligne (une seule, même en ligne) ; jeu de boutique en ligne : avertir ; inconnu (Seb 30/12) : une note ; sans risque : libre', () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    expect(decisionModSteam({ anti_triche: gta.en_ligne.anticheat, en_ligne: 'true', inconnu: false, anti_triche_texte: phrase }, true)).toEqual({ sorte: 'anti_triche', ligne: phrase });
    expect(decisionModSteam({ anti_triche: null, en_ligne: xcom.en_ligne.online, inconnu: false }, true).sorte).toBe('avertir');
    expect(decisionModSteam({ anti_triche: null, en_ligne: null, inconnu: true }, true).sorte).toBe('note');
    // En ligne ET inconnu : le risque connu l'emporte (la fenêtre).
    expect(decisionModSteam({ anti_triche: null, en_ligne: 'true', inconnu: true }, true).sorte).toBe('avertir');
    expect(decisionModSteam({ anti_triche: null, en_ligne: null, inconnu: true }, false).sorte).toBe('libre');
    expect(decisionModSteam({ anti_triche: null, en_ligne: null, inconnu: false }, true).sorte).toBe('libre');
  });
  it('un anti-triche sans phrase du cœur : jamais une ligne vide — la phrase avec les noms, sans parenthèses sans nom', () => {
    expect(decisionModSteam({ anti_triche: 'BattlEye', en_ligne: null, inconnu: false, anti_triche_texte: null }, true)).toEqual({
      sorte: 'anti_triche',
      ligne: 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.',
    });
    expect(decisionModSteam({ anti_triche: 'un anti-triche', en_ligne: null, inconnu: false, anti_triche_texte: '  ' }, false)).toEqual({
      sorte: 'anti_triche',
      ligne: 'Ce jeu a un anti-triche : les mods sont à réserver au jeu hors ligne.',
    });
  });
  it('la phrase de repli est MOT POUR MOT celle du cœur (`phrase_anti_triche`, src-tauri/src/commandes.rs)', () => {
    // Recopiées du cœur : si l'une change, ce test le dit.
    const coeur = (noms: string | null) =>
      noms ? `Ce jeu a un anti-triche (${noms}) : les mods sont à réserver au jeu hors ligne.` : 'Ce jeu a un anti-triche : les mods sont à réserver au jeu hors ligne.';
    const repli = (anti_triche: string) => {
      const d = decisionModSteam({ anti_triche, en_ligne: null, inconnu: false, anti_triche_texte: null }, false);
      return d.sorte === 'anti_triche' ? d.ligne : null;
    };
    expect(repli('BattlEye')).toBe(coeur('BattlEye'));
    expect(repli('BattlEye')).toBe('Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.');
    expect(repli('un anti-triche')).toBe(coeur(null));
    expect(repli('un anti-triche')).toBe('Ce jeu a un anti-triche : les mods sont à réserver au jeu hors ligne.');
  });
  it('hors boutique : en ligne ou inconnu ne posent aucune question ; un anti-triche, sa ligne', () => {
    expect(decisionModSteam({ anti_triche: null, en_ligne: xcom.en_ligne.online, inconnu: false }, false).sorte).toBe('libre');
    expect(decisionModSteam({ anti_triche: null, en_ligne: null, inconnu: true }, false).sorte).toBe('libre');
    expect(decisionModSteam({ anti_triche: 'Easy Anti-Cheat', en_ligne: null, inconnu: false, anti_triche_texte: 'La phrase.' }, false)).toEqual({ sorte: 'anti_triche', ligne: 'La phrase.' });
  });
});

describe('Cheat Engine sur un jeu (Seb, 21/10 ; 09/12)', () => {
  it('un anti-triche n’est plus un refus : « ⚠ Risque de bannissement », avec la phrase propre à Cheat Engine', () => {
    // Le cœur reprend `en_ligne.anticheat` des relevés réels (GTA V : BattlEye) et rend sa phrase.
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : la triche est à réserver au jeu hors ligne.';
    const d = decisionCheatEngine({ anti_triche: gta.en_ligne.anticheat, en_ligne: gta.en_ligne.online, inconnu: false, anti_triche_texte: phrase });
    expect(d.sorte).toBe('avertir');
    expect(d.sorte === 'avertir' && d.titre).toBe('⚠ Risque de bannissement');
    expect(d.sorte === 'avertir' && d.message).toBe(
      `${phrase} Si l’anti-triche voit Cheat Engine, ton compte peut être bloqué pour de bon. Si tu continues, joue seul.`,
    );
  });
  it('sans phrase du cœur : la même que lui (`phrase_anti_triche_pour`, sujet « triche »), jamais de parenthèses vides', () => {
    const coeur = (noms: string | null) =>
      noms ? `Ce jeu a un anti-triche (${noms}) : la triche est à réserver au jeu hors ligne.` : 'Ce jeu a un anti-triche : la triche est à réserver au jeu hors ligne.';
    const msg = (anti_triche: string) => {
      const d = decisionCheatEngine({ anti_triche, en_ligne: null, inconnu: false, anti_triche_texte: null });
      return d.sorte === 'avertir' ? d.message : '';
    };
    expect(msg('BattlEye').startsWith(coeur('BattlEye'))).toBe(true);
    expect(msg('un anti-triche').startsWith(coeur(null))).toBe(true);
    expect(msg('un anti-triche')).not.toContain('()');
    expect(msg('BattlEye')).not.toContain('mods');
  });
  it('un refus du cœur se dit tel quel', () => {
    expect(decisionCheatEngine({ anti_triche: null, en_ligne: null, inconnu: false, refus: 'Non.' })).toEqual({ sorte: 'refus', titre: '🧰 Pas de Cheat Engine pour ce jeu', message: 'Non.' });
  });
  it('avertit pour un jeu en ligne ; inconnu (Seb 02/01) : une note, plus de fenêtre ; en ligne ET inconnu : la fenêtre', () => {
    const d = decisionCheatEngine({ anti_triche: null, en_ligne: xcom.en_ligne.online, inconnu: false });
    expect(d.sorte).toBe('avertir');
    expect(d.sorte === 'avertir' && d.message).toContain('se joue aussi en ligne');
    expect(decisionCheatEngine({ anti_triche: null, en_ligne: null, inconnu: true })).toEqual({ sorte: 'note', ligne: NOTE_RISQUE_INCONNU_CE });
    expect(decisionCheatEngine({ anti_triche: null, en_ligne: 'true', inconnu: true }).sorte).toBe('avertir');
    expect(decisionCheatEngine({ anti_triche: 'BattlEye', en_ligne: null, inconnu: true }).sorte).toBe('avertir');
  });
  it('laisse faire un jeu sans risque connu', () => {
    expect(decisionCheatEngine({ anti_triche: null, en_ligne: null, inconnu: false }).sorte).toBe('libre');
  });
});
