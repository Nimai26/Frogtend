// Les outils installés d'office (Seb, 08/12) : que proposer, « Plus tard », le dossier réglé d'office, les textes.
import { describe, expect, it } from 'vitest';
import type { EmulateurInstalle, PaquetOutil } from '$lib/api';
import { aReproposer, dossierOutilsPropose, estOutilGlobal, ligneProposition, memoPlusTard, OUTILS_GLOBAUX, raisonDeProposer, texteAccord, texteEchecs, type Proposition } from './outils';

const SHA_08_12 = 'fcd8c009'.repeat(8);
const SHA_AVANT = 'a'.repeat(64);
const servi = (o: Partial<PaquetOutil> = {}): PaquetOutil => ({
  version: '7.7.0.10621',
  taille: 41956164,
  sha256: SHA_08_12,
  programme: 'cheatengine-x86_64.exe',
  par_firehouse: true,
  ...o,
});
const installe = (o: Partial<EmulateurInstalle> = {}): EmulateurInstalle => ({
  id: 'cheatengine',
  nom: 'Cheat Engine',
  version: '7.7.0.10621',
  dossier: 'E:\\Frogtend\\Outils\\Cheat Engine',
  programme: 'E:\\Frogtend\\Outils\\Cheat Engine\\cheatengine-x86_64.exe',
  par_frogtend: true,
  installe_le: '1',
  sha256: SHA_08_12,
  ...o,
});
const CE = OUTILS_GLOBAUX[0];
const prop = (raison: Proposition['raison'], o: Partial<PaquetOutil> = {}, i: EmulateurInstalle | null = null): Proposition => ({ outil: CE, paquet: servi(o), installe: i, raison });

describe('la liste des outils globaux', () => {
  it('ne contient aujourd’hui que Cheat Engine, reconnu comme outil', () => {
    expect(OUTILS_GLOBAUX.map((o) => o.id)).toEqual(['cheatengine']);
    expect(estOutilGlobal('cheatengine')).toBe(true);
    expect(estOutilGlobal('retroarch')).toBe(false);
  });
});

describe('que proposer', () => {
  it('un outil manquant', () => {
    expect(raisonDeProposer(servi(), null)).toBe('manquant');
  });
  it('un paquet republié à version égale (empreinte servie différente : CE corrigé le 08/12)', () => {
    expect(raisonDeProposer(servi(), installe({ sha256: SHA_AVANT }))).toBe('corrige');
    expect(raisonDeProposer(servi({ sha256: SHA_08_12.toUpperCase() }), installe())).toBeNull();
  });
  it('un outil installé avant que Frogtend note les empreintes : proposé (une fois, voir « Plus tard »)', () => {
    expect(raisonDeProposer(servi(), installe({ sha256: undefined }))).toBe('sans-empreinte');
    expect(raisonDeProposer(servi(), installe({ sha256: null }))).toBe('sans-empreinte');
  });
  it('une version plus récente', () => {
    expect(raisonDeProposer(servi({ version: '7.8' }), installe({ version: '7.7.0.10621' }))).toBe('nouvelle');
  });
  it('jamais un retour à une version plus ancienne (installée 7.8, servie 7.7 : rien, même empreinte différente)', () => {
    expect(raisonDeProposer(servi({ version: '7.7' }), installe({ version: '7.8', sha256: SHA_AVANT }))).toBeNull();
    expect(raisonDeProposer(servi({ version: '7.7' }), installe({ version: '7.8', sha256: null }))).toBeNull();
  });
  it('une recopie interrompue : refaite quelle que soit la version, et reproposée même après « Plus tard »', () => {
    expect(raisonDeProposer(servi({ inacheve: true }), installe())).toBe('inacheve');
    const l = [prop('inacheve', { inacheve: true }, installe())];
    expect(aReproposer(l, memoPlusTard(l, '0.257.0'), '0.257.0')).toHaveLength(1);
  });
  it('rien : à jour, taille inconnue, rien de servi, ou installé à la main', () => {
    expect(raisonDeProposer(servi(), installe())).toBeNull();
    expect(raisonDeProposer(servi({ taille: 0 }), null)).toBeNull();
    expect(raisonDeProposer(null, null)).toBeNull();
    expect(raisonDeProposer(servi(), installe({ par_frogtend: false, version: null, sha256: null }))).toBeNull();
    // Sans empreinte servie : seule la version compte.
    expect(raisonDeProposer(servi({ sha256: null }), installe({ sha256: null }))).toBeNull();
  });
});

describe('« Plus tard »', () => {
  const v1 = '0.257.0';
  it('sans réponse retenue : tout est proposé', () => {
    expect(aReproposer([prop('manquant')], undefined, v1)).toHaveLength(1);
    expect(aReproposer([prop('manquant')], { version: '', empreintes: {} }, v1)).toHaveLength(1);
  });
  it('rien de reproposé tant que Frogtend n’a pas changé de version', () => {
    const memo = memoPlusTard([prop('manquant')], v1);
    expect(memo).toEqual({ version: v1, empreintes: { cheatengine: SHA_08_12 } });
    expect(aReproposer([prop('manquant')], memo, v1)).toEqual([]);
    // Même avec un paquet nouveau : la même version de Frogtend ne repose jamais la question.
    expect(aReproposer([prop('corrige', { sha256: SHA_AVANT })], memo, v1)).toEqual([]);
  });
  it('après une nouvelle version de Frogtend : seulement s’il y a du nouveau', () => {
    const memoMaj = memoPlusTard([prop('corrige', {}, installe({ sha256: SHA_AVANT }))], v1);
    // Le même paquet que celui refusé : rien.
    expect(aReproposer([prop('corrige', {}, installe({ sha256: SHA_AVANT }))], memoMaj, '0.258.0')).toEqual([]);
    // Un paquet différent : reproposé.
    expect(aReproposer([prop('corrige', { sha256: 'b'.repeat(64) })], memoMaj, '0.258.0')).toHaveLength(1);
    // Un outil toujours manquant (PLAN : « après une mise à jour si un outil manque ») : reproposé.
    const memoManquant = memoPlusTard([prop('manquant')], v1);
    expect(aReproposer([prop('manquant')], memoManquant, '0.258.0')).toHaveLength(1);
  });
  it('« installé sans empreinte » refusé une fois n’est plus reproposé pour le même paquet', () => {
    const l = [prop('sans-empreinte', {}, installe({ sha256: null }))];
    const memo = memoPlusTard(l, v1);
    expect(aReproposer(l, memo, '0.258.0')).toEqual([]);
  });
});

describe('le dossier des outils, réglé d’office', () => {
  it('celui réglé, sinon à côté des émulateurs, sinon sur le disque des jeux ou proposé', () => {
    expect(dossierOutilsPropose('F:\\Outils', 'E:\\Frogtend\\Emulateurs', [])).toBe('F:\\Outils');
    expect(dossierOutilsPropose('', 'E:\\Frogtend\\Emulateurs', [])).toBe('E:\\Frogtend\\Outils');
    expect(dossierOutilsPropose('', 'E:\\Frogtend\\Emulateurs\\', [])).toBe('E:\\Frogtend\\Outils');
    expect(dossierOutilsPropose('', '', ['D:\\Jeux'], 'E:\\', ['D:\\', 'E:\\'])).toBe('D:\\Frogtend\\Outils');
    expect(dossierOutilsPropose('', '', [], 'E:\\', ['E:\\'])).toBe('E:\\Frogtend\\Outils');
    expect(dossierOutilsPropose('', '', [], null, [])).toBe('');
  });
});

describe('les textes', () => {
  it('la fenêtre dit ce qu’il fait, sa version, sa taille, le dossier, la durée, et jamais de mot technique', () => {
    const t = texteAccord([prop('manquant')], 'E:\\Frogtend\\Outils', 1048576);
    expect(t.titre).toBe('🧰 Des outils utiles pour tes jeux');
    expect(t.message).toContain('• Cheat Engine 7.7.0.10621 : pour modifier des valeurs dans les jeux PC');
    expect(t.message).toContain('40 Mo');
    expect(t.message).toContain('E:\\Frogtend\\Outils (modifiable dans ⚙ Options ▸ 📁 Emplacements)');
    expect(t.message).toContain('Durée estimée : moins d’une minute');
    expect(t.message).toContain('Fourni par Firehouse');
    expect(t.libelleValider).toBe('⬇ Tout installer (40 Mo)');
    expect(t.message).not.toMatch(/paquet|sha256|outil global|source officielle/i);
  });
  it('sans débit mesuré, aucune durée inventée ; une mise à jour seule se dit « mettre à jour »', () => {
    const t = texteAccord([prop('corrige', {}, installe({ sha256: SHA_AVANT }))], '', null);
    expect(t.message).toContain('Durée : selon ta connexion');
    expect(t.message).toContain('version corrigée par Firehouse');
    expect(t.message).not.toContain('📁 Dossier :');
    expect(t.libelleValider).toBe('⬆ Tout mettre à jour (40 Mo)');
  });
  it('une ligne par raison', () => {
    expect(ligneProposition(prop('nouvelle', { version: '7.8' }, installe()))).toContain('nouvelle version, tu as la 7.7.0.10621');
    expect(ligneProposition(prop('sans-empreinte', {}, installe({ sha256: null })))).toBe('• Cheat Engine 7.7.0.10621 : la version vérifiée par Firehouse remplace la tienne (40 Mo)');
    expect(ligneProposition(prop('inacheve', {}, installe()))).toContain('son installation n’est pas finie');
  });
  it('au canapé, les chemins disent où retrouver le bouton dans Taodbox', () => {
    const t = texteAccord([prop('manquant')], 'E:\\Frogtend\\Outils', null, true);
    expect(t.message).toContain('Plus tard : « 🧰 Installer les outils », dans les réglages d’un jeu PC dans Taodbox.');
    expect(t.message).not.toContain('Plus tard : ⚙ Options');
    const e = texteEchecs([{ nom: 'Cheat Engine', motif: 'Impossible de joindre Firehouse.' }], true);
    expect(e).toContain('Pour réessayer : « 🧰 Installer les outils », dans les réglages d’un jeu PC dans Taodbox.');
  });
  it('une mise à jour ratée dit que l’outil peut être incomplet', () => {
    const e = texteEchecs([{ nom: 'Cheat Engine', motif: 'Coupure réseau.', miseAJour: true }]);
    expect(e).toContain('Cheat Engine peut être incomplet');
    expect(texteEchecs([{ nom: 'Cheat Engine', motif: 'Coupure réseau.' }])).not.toContain('incomplet');
  });
  it('le compte rendu des échecs dit quoi faire, et « ferme-le » pour un outil ouvert', () => {
    const t = texteEchecs([
      { nom: 'Cheat Engine', motif: 'Cheat Engine est ouvert : ferme-le, puis recommence.' },
      { nom: 'Autre', motif: 'Impossible de joindre Firehouse.' },
    ]);
    expect(t).toContain('• Cheat Engine est ouvert : ferme-le, puis réessaie');
    expect(t).toContain('• Autre : Impossible de joindre Firehouse.');
    expect(t).toContain('🧰 Installer les outils');
  });
});
