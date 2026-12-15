// 🧩 MS3a : « Un seul oui, court et vrai » — l'accord COURT d'un mod seul (contrat 1.70, besoins 87-89), la durée en
// secondes, la garde des fichiers et ce qui est dit des parties. Les tailles suivent les réponses de Firehouse 4.100.1
// (14/12) : `octets_a_transferer` compte le mod et ses outils, jamais les prérequis.
import { describe, expect, it } from 'vitest';
import type { OutilModPc, PlanPackPc, PreparationModPc } from '$lib/api';
import { accordCourtNexus, dureeDite, dureeOutils, ligneLanceur, texteAccordNexus } from './modsNexus';
import { ligneGardeDeCote, ligneGardeFichiers, ligneParties } from './modsPc';
import { ligneTotaux } from './packs';

const Mo = 1048576;
const base = (x: Partial<PreparationModPc> = {}): PreparationModPc => ({
  fichier: { file_id: 447467, nom: 'Sharp', version: '1.0', taille: 1 * Mo },
  prerequis: [],
  autres_prerequis: [],
  a_confirmer: true,
  sauvegardes: 'Les mods de contenu laissent des traces dans les sauvegardes.',
  version_exe: '1.6',
  ...x,
});
const garde = { fichiers: 'GARDE DES FICHIERS', parties: 'PARTIES PRUDENTES' };
const outil = (cle: string, x: Partial<OutilModPc> = {}): OutilModPc => ({
  cle,
  nom: cle === 'reshade' ? 'ReShade' : cle,
  role: '',
  version: '6.8',
  revision: 'r',
  taille: 2 * Mo,
  place: 3 * Mo,
  duree_min: 1,
  duree_max: 1,
  avertissements: [],
  etat: 'a_poser',
  version_posee: null,
  ...x,
});
/** Le preset du § 5 (SkyUI requis posable, « Ciel joli » facultatif posable, SKSE facultatif refusé, un inconnu). */
const preset = (x: Partial<PreparationModPc> = {}) =>
  base({
    preset: true,
    outils: [outil('reshade', { avertissements: [{ sorte: 'dll_deposee', quand: 'installation', texte: '' }] }), outil('reshade_fx_sweetfx')],
    prerequis_attendus: [
      { mod_id: 12604, nom: 'SkyUI', file_id: 35407, taille_octets: 5 * Mo, besoin: 'requis', etat: 'posable', motif: null },
      { mod_id: 31001, nom: 'Ciel joli', file_id: 9, taille_octets: 1234, besoin: 'facultatif', etat: 'posable', motif: null },
      { mod_id: 31000, nom: 'Skyrim Script Extender (SKSE64)', file_id: null, taille_octets: null, besoin: 'facultatif', etat: 'refuse', motif: 'SKSE n’existe pas pour Epic.' },
      { mod_id: 31002, nom: null, file_id: null, taille_octets: null, besoin: 'requis', etat: 'inconnu', motif: null },
      { mod_id: 77, nom: 'Déjà là', file_id: 1, taille_octets: 1, besoin: 'requis', etat: 'posable', motif: null, deja_pose: true },
    ],
    touche_parties: false,
    touche_parties_motif: 'Un préréglage ReShade ne change que l’image.',
    duree_s: { min: 3, max: 25 },
    octets_a_transferer: 4_210_000,
    ...x,
  });

describe('MS3a : la durée dite en secondes', () => {
  it('quelques secondes, moins d’une minute, environ N à M min (jamais 0 min)', () => {
    expect(dureeDite({ min: 0, max: 5 })).toBe('quelques secondes');
    expect(dureeDite({ min: 3, max: 25 })).toBe('moins d’une minute');
    expect(dureeDite({ min: 120, max: 240 })).toBe('environ 2 à 4 min');
    expect(dureeDite({ min: 10, max: 90 })).toBe('environ 1 à 2 min');
    expect(dureeDite({ min: 60, max: 60 })).toBe('environ 1 min');
    // Dans l'ordre, même servie à l'envers.
    expect(dureeDite({ min: 240, max: 120 })).toBe('environ 2 à 4 min');
  });

  it('les outils : en secondes quand CHACUN la sert, sinon le repli en minutes', () => {
    const a = outil('a', { duree_s_min: 0, duree_s_max: 5 });
    const b = outil('b', { duree_s_min: 1, duree_s_max: 4 });
    expect(dureeOutils([a, b])).toBe('Durée d’installation : moins d’une minute.');
    expect(dureeOutils([a])).toBe('Durée d’installation : quelques secondes.');
    // Un seul outil sans secondes : les minutes (1.63) pour tous.
    expect(dureeOutils([a, outil('c', { duree_min: 1, duree_max: 2 })])).toBe('Durée d’installation : environ 2 à 3 min.');
  });

  it('un pack : la durée du pack entier en secondes quand elle est servie, sinon les minutes', () => {
    const plan = { taille_totale_octets: 4 * Mo, place_disque_octets: null, duree_min: 5, duree_max: 5, prerequis_ajoutes: [] } as unknown as PlanPackPc;
    expect(ligneTotaux(plan)).toContain('environ 5 min');
    expect(ligneTotaux({ ...plan, duree_s: { min: 4, max: 21 } })).toContain('moins d’une minute');
    expect(ligneTotaux({ ...plan, duree_s: { min: 4, max: 21 } })).not.toContain('5 min');
  });
});

describe('MS3a (w) : la garde des fichiers, et les parties selon ce que le mod y touche', () => {
  it('la garde des fichiers est toujours dite ; les parties : motif (true), rien (false), prudente (null)', () => {
    expect(ligneGardeFichiers('steam')).toMatch(/gardés de côté.*mise à jour de Steam/);
    expect(ligneGardeFichiers('steam')).not.toMatch(/parties/);
    expect(ligneParties('steam', false)).toBe('');
    // true : le motif, puis l'abri au CONDITIONNEL (il n'est fait que si Frogtend connaît les emplacements).
    expect(ligneParties('gog', true, 'Il ajoute des quêtes.')).toBe('Il ajoute des quêtes. Tes parties sont mises à l’abri quand Frogtend sait où elles sont.');
    expect(ligneParties('steam', true, null)).toBe('Ce mod entre dans tes parties. Les parties que Steam garde pour son nuage sont mises à l’abri.');
    for (const b of ['steam', 'gog', null]) expect(ligneParties(b, true, 'M.')).not.toMatch(/abri avant/);
    expect(ligneParties('steam', null)).toMatch(/nuage/);
    expect(ligneParties(null)).toMatch(/jeu installé par Frogtend/);
    // La phrase d'avant, gardée par défaut (packs, liens, mods du jeu).
    expect(ligneGardeDeCote('steam')).toBe(`${ligneGardeFichiers('steam')} ${ligneParties('steam')}`);
    expect(ligneGardeDeCote('epic', false)).toBe(ligneGardeFichiers('epic'));
  });
});

describe('MS3a : l’accord court d’un mod seul', () => {
  it('3 ou 4 lignes : le mod, ce qui est transféré et la durée ; avec (par leur NOM) ; pas de « parties » pour false', () => {
    const a = accordCourtNexus('Sharp and Colorful', preset(), garde);
    expect(a.lignes).toEqual(['⬇ « Sharp and Colorful » : 9 Mo à télécharger · ⏱ moins d’une minute (sans les mods ajoutés).', '🧩 Avec : « SkyUI », ReShade, Effets d’image pour presets.']);
    expect(a.lignes.join(' ')).not.toMatch(/12604|mod \d/);
  });

  it('les facultatifs posables : des cases DÉCOCHÉES, avec nom et taille ; refusés et pas vérifiés : dits, sans case', () => {
    const a = accordCourtNexus('Sharp and Colorful', preset(), garde);
    expect(a.elements).toEqual([
      { valeur: 31001, libelle: '« Ciel joli » (+ 1,2 Ko)', detail: 'Facultatif : coche-le pour l’ajouter.', coche: false },
      { valeur: null, libelle: '⛔ « Skyrim Script Extender (SKSE64) » : ne peut pas être posé (facultatif : le mod s’en passe).', detail: 'SKSE n’existe pas pour Epic.', coche: null },
      { valeur: null, libelle: '❔ un autre mod dont il a besoin : pas vérifié par Firehouse.', detail: 'S’il en a besoin, Frogtend te le demandera avant de le poser.', coche: null },
    ]);
    // « pas vérifié » n'est jamais un refus.
    expect(a.elements[2].libelle).not.toMatch(/refus|ne peut pas/);
  });

  it('ce qui ne se cache jamais : anti-triche, compatibilité douteuse, gestes, avertissement de pose, précautions à redemander, à installer soi-même', () => {
    const p = preset({
      a_la_main: ['Coche le mod dans Fluffy.'],
      avertissement_pose: 'Désactive le nuage avant.',
      avertissements: [{ sorte: 'exe_patche', quand: 'pose', texte: '' }],
      autres_prerequis: ['Dawnguard'],
    });
    const a = accordCourtNexus('Sharp', p, garde, true, 'Ce jeu a un anti-triche.', '⚠ Sans doute pas avec ta version.');
    const t = a.alertes.join('\n');
    for (const x of ['🛡 Ce jeu a un anti-triche.', '⚠ Sans doute pas avec ta version.', 'Coche le mod dans Fluffy.', 'à la souris', '⚠ Désactive le nuage avant.', 'Le programme du jeu est modifié', 'Dawnguard']) expect(t).toContain(x);
    for (const x of a.alertes) expect(a.detail).not.toContain(x);
    // L'antivirus (et le fichier déposé, même idée) : en ALERTE, jamais replié dans le détail.
    expect(t).toContain('Un fichier est ajouté au dossier du jeu');
    expect(a.detail.join('\n')).not.toContain('Un fichier est ajouté au dossier du jeu');
  });

  it('une sorte inconnue de Frogtend avec un texte de Firehouse : en alerte ; une sorte connue sans risque (place) : dans le détail', () => {
    const p = preset({
      outils: [],
      avertissements: [
        { sorte: 'nouvelle_sorte', quand: 'pose', texte: 'Ferme le lanceur avant.' },
        { sorte: 'antivirus', quand: 'installation', texte: '' },
        { sorte: 'place', quand: 'pose', texte: '' },
      ],
    });
    const a = accordCourtNexus('Sharp', p, garde);
    expect(a.alertes).toContain('⚠ Ferme le lanceur avant.');
    expect(a.alertes.join('\n')).toContain('antivirus');
    expect(a.detail.join('\n')).toContain('Il prend de la place');
    expect(a.alertes.join('\n')).not.toContain('Il prend de la place');
  });

  it('le détail : la garde des fichiers, l’IA, la place, le preset, les mods ajoutés d’office (« ce mod », jamais « outil »), déjà là', () => {
    const d = accordCourtNexus('Sharp', preset({ place_mod: 1356 }), garde).detail.join('\n');
    expect(d).toContain('GARDE DES FICHIERS');
    expect(d).toContain('🤖');
    expect(d).toContain('Place prise sur le disque');
    expect(d).toContain('Frogtend choisit lui-même ce preset');
    expect(d).toContain('ce mod, ajouté d’office : « SkyUI » (5 Mo)');
    expect(d).toContain('Déjà là : « Déjà là »');
    expect(d).toContain('En tout : 9 Mo');
    expect(d).not.toContain('Au plus');
    expect(d).not.toMatch(/cet outil, ajouté d’office/);
  });

  it('la taille servie (Firehouse 4.100.1) : mod et outils + les requis posables ; « au plus » quand un outil est déjà là', () => {
    // Le plan réel du mod 272 : 5 942 670 octets (mod) + USSEP requis posable (184 202 573) = 181,3 Mo.
    const ussep = base({
      fichier: { file_id: 850671, nom: 'P', version: '1', taille: 5_000_000 },
      prerequis_attendus: [{ mod_id: 266, nom: 'Unofficial Skyrim Special Edition Patch - USSEP', file_id: 850248, taille_octets: 184_202_573, besoin: 'requis', etat: 'posable', motif: null }],
      octets_a_transferer: 5_942_670,
      octets_prerequis: 184_202_573,
      duree_s: { min: 1, max: 13 },
    });
    expect(accordCourtNexus('Mod 272', ussep, garde).lignes[0]).toBe('⬇ « Mod 272 » : 181,3 Mo à télécharger · ⏱ moins d’une minute (sans les mods ajoutés).');
    // Sans mod ajouté : la durée telle quelle.
    expect(accordCourtNexus('Mod 272', { ...ussep, prerequis_attendus: [] }, garde).lignes[0]).toBe('⬇ « Mod 272 » : 5,7 Mo à télécharger · ⏱ moins d’une minute.');
    // ReShade déjà posé : Firehouse le compte quand même, d'où « au plus », expliqué dans le détail.
    const a = accordCourtNexus('Sharp', preset({ outils: [outil('reshade', { etat: 'deja_pose' }), outil('reshade_fx_sweetfx')] }), garde);
    expect(a.lignes[0]).toBe('⬇ « Sharp » : au plus 9 Mo à télécharger · ⏱ moins d’une minute (sans les mods ajoutés).');
    expect(a.detail.join('\n')).toContain('« Au plus » : un outil déjà là est compté quand même');
    // Essai de Seb (15/12) : le détail redit la durée de la tête, pas « environ 4 min » des outils en minutes.
    const sharp = accordCourtNexus('Sharp', preset({ prerequis_attendus: [], outils: [outil('reshade', { duree_min: 1, duree_max: 4 })] }), garde);
    expect(sharp.lignes[0]).toContain('⏱ moins d’une minute.');
    expect(sharp.detail).toContain('⏱ Durée d’installation : moins d’une minute.');
    expect(sharp.detail.join('\n')).not.toMatch(/\d min/);
    // Un requis de taille inconnue : la taille calculée d'avant (jamais une somme fausse).
    const inconnu = preset({ prerequis_attendus: [{ mod_id: 1, nom: 'X', file_id: null, taille_octets: null, besoin: 'requis', etat: 'posable', motif: null }] });
    expect(accordCourtNexus('Sharp', inconnu, garde).lignes[0]).toMatch(/taille en partie inconnue/);
  });

  it('les parties : le motif servi (true), la phrase prudente avec le texte du jeu (absent), rien pour un preset sans clé', () => {
    const vrai = accordCourtNexus('Q', base({ touche_parties: true, touche_parties_motif: 'Il entre dans tes parties.' }), { fichiers: 'G', parties: 'Il entre dans tes parties. Elles sont mises à l’abri avant.' });
    expect(vrai.lignes.at(-1)).toBe('💾 Il entre dans tes parties. Elles sont mises à l’abri avant.');
    const absent = accordCourtNexus('Q', base(), garde);
    expect(absent.lignes.at(-1)).toBe('💾 Tes parties : Les mods de contenu laissent des traces dans les sauvegardes. PARTIES PRUDENTES');
    // Une seule mention : la phrase de l'abri reprend par « Elles sont… ».
    const seule = accordCourtNexus('Q', base(), { fichiers: 'G', parties: 'Tes parties sont mises à l’abri quand Frogtend sait où elles sont.' });
    expect(seule.lignes.at(-1)).toBe('💾 Tes parties : Les mods de contenu laissent des traces dans les sauvegardes. Elles sont mises à l’abri quand Frogtend sait où elles sont.');
    const presetAncien = accordCourtNexus('Q', base({ preset: true }), garde);
    expect(presetAncien.lignes.at(-1)).toBe('💾 PARTIES PRUDENTES');
    expect(accordCourtNexus('Q', base({ touche_parties: false }), garde).lignes.join(' ')).not.toContain('💾');
  });

  it('un Firehouse d’avant 1.70 : les prérequis de la fiche, la taille calculée, la durée des outils', () => {
    const p = base({
      prerequis: [{ mod_id: 2380, nom: 'RED4ext', essentiel: true, deja_pose: false, fichier: { file_id: 1, nom: 'R', version: null, taille: 1 * Mo } }],
      outils: [outil('reshade')],
    });
    const a = accordCourtNexus('ArchiveXL', p, garde);
    expect(a.lignes[0]).toBe('⬇ « ArchiveXL » : 4 Mo à télécharger · ⏱ environ 1 min (sans les mods ajoutés).');
    expect(a.lignes[1]).toBe('🧩 Avec : « RED4ext », ReShade.');
    expect(a.elements).toEqual([]);
    // Le texte entier (ancien appel) garde tout, dans un ordre lisible.
    expect(texteAccordNexus('ArchiveXL', p, 'G')).toContain('ajouté d’office : « RED4ext » (1 Mo)');
  });
});

describe('lot LO : le lanceur de la boutique ouvert, dans l’accord d’un mod seul', () => {
  it('une ligne ℹ à la fin des lignes (après les parties), jamais une alerte ; `null` : rien', () => {
    const a = accordCourtNexus('Sharp', base(), garde, false, null, '', 'Epic Games Launcher');
    expect(a.lignes.at(-1)).toBe('ℹ Epic Games Launcher est ouvert : évite de mettre le jeu à jour dans Epic Games Launcher pendant l’installation.');
    expect(a.lignes.at(-2)).toMatch(/^💾 /);
    expect(a.alertes).toEqual([]);
    expect(a.lignes.join('\n')).not.toContain('⚠');
    const sans = accordCourtNexus('Sharp', base(), garde, false, null, '', null);
    expect(sans.lignes).toEqual(a.lignes.slice(0, -1));
    expect([...sans.lignes, ...sans.alertes].join('\n')).not.toContain('est ouvert');
  });

  it('une VRAIE alerte déjà là (anti-triche) : la ligne ℹ reste dans les lignes, jamais dans les alertes', () => {
    const a = accordCourtNexus('Sharp', base(), garde, false, 'Ce jeu a un anti-triche.', '', 'Steam');
    expect(a.alertes).toEqual(['🛡 Ce jeu a un anti-triche.']);
    expect(a.lignes.at(-1)).toBe('ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant l’installation.');
  });

  it('la même ligne pour un retrait, une remise en état ; rien sans lanceur', () => {
    expect(ligneLanceur('GOG Galaxy', 'retrait')).toBe('ℹ GOG Galaxy est ouvert : évite de mettre le jeu à jour dans GOG Galaxy pendant le retrait.');
    expect(ligneLanceur('Steam', 'remise')).toBe('ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant la remise en état.');
    expect(ligneLanceur(null, 'retrait')).toBe('');
    expect(ligneLanceur('  ')).toBe('');
  });
});
