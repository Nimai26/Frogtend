// M2c : « Tous les mods » d'un jeu PC (fonctions pures), sur les réponses RÉELLES de Firehouse (04/12).
import { describe, expect, it } from 'vitest';
import lecture1 from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-tous-lecture1.json';
import relue from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-tous-relue-compatibilites.json';
import recommandes from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-recommandes-4415.json';
import fiche from '../../../src-tauri/fixtures/nexus162/fiche-cyberpunk-4198-pret-image-4415.json';
import type { ModInstalle, ModPcNexus, PreparationModPc } from '$lib/api';
import {
  ajouterPage,
  bilanPose,
  blocsFiche,
  incompatibleCertain,
  libelleCompat,
  libelleTousLesMods,
  lignesNexus,
  majVerdicts,
  mentionsNexus,
  messageVersion,
  pourquoiVideNexus,
  texteAccordNexus,
  texteAvertissementCompat,
  texteLignesAbsentes,
} from './modsNexus';
import { chiffresMod, ETAPE_MOD } from './mods';

const copie = <T>(x: T): T => JSON.parse(JSON.stringify(x));
const mods1 = () => copie(lecture1.mods) as ModPcNexus[];
/** La relecture réelle (verdicts par numéro de mod), mise sous la forme d'une page relue. */
const pageRelue = (): ModPcNexus[] => mods1().map((m) => ({ ...m, compatibilite: (relue as Record<string, ModPcNexus['compatibilite']>)[String(m.mod_id)] ?? m.compatibilite }));

describe('libellés de compatibilité (jamais vert tant que c’est en cours)', () => {
  it('chaque verdict a sa phrase', () => {
    expect(libelleCompat({ compatible: null, certitude: null, raison: 'x', en_cours: true })).toBe('⏳ Vérification en cours…');
    expect(libelleCompat({ compatible: true, certitude: 'haute', raison: null })).toBe('✅ Marche avec ta version');
    expect(libelleCompat({ compatible: false, certitude: 'haute', raison: null })).toBe('⛔ Ne marche pas avec ta version');
    expect(libelleCompat({ compatible: false, certitude: 'moyenne', raison: null })).toBe('⚠ Sans doute pas avec ta version');
    expect(libelleCompat({ compatible: null, certitude: null, raison: null })).toBe('❔ Compatibilité inconnue');
    expect(libelleCompat(null)).toBeNull();
    // `en_cours` passe toujours devant (même un `true` qui traînerait).
    expect(libelleCompat({ compatible: true, certitude: 'haute', raison: null, en_cours: true })).toBe('⏳ Vérification en cours…');
    expect(incompatibleCertain({ compatible: false, certitude: 'haute', raison: null })).toBe(true);
    expect(incompatibleCertain({ compatible: false, certitude: 'moyenne', raison: null })).toBe(false);
  });

  it('les mentions d’un mod réel : fiche de l’IA, outil, recommandations, téléchargements', () => {
    const [cet, redscript] = mods1();
    expect(mentionsNexus(cet)).toEqual([
      '🤖 Fiche préparée par l’IA, pas encore relue',
      '🔧 Outil dont d’autres mods ont besoin',
      `👍 ${(251003).toLocaleString('fr-FR')} recommandations`,
      `⬇ ${(20752350).toLocaleString('fr-FR')} téléchargements`,
    ]);
    expect(mentionsNexus(redscript)[0]).toBe('Pas encore de fiche en français');
    // Jamais un nom de fichier technique dans une mention.
    for (const m of mods1()) for (const t of mentionsNexus(m)) expect(t).not.toMatch(/\.(esp|esm|txt|xml)\b|plugins|FOMOD/i);
  });

  it('la fiche réelle d’ArchiveXL : ce qu’il fait, ce que ça change, ce dont il a besoin', () => {
    const b = blocsFiche(fiche);
    expect(b.map((x) => x.titre)).toEqual(['Ce qu’il fait', 'Ce que ça change en jouant', 'Il a besoin de']);
    expect(b[2].texte).toBe('RED4ext');
    expect(blocsFiche(null)).toEqual([]);
  });
});

describe('les lignes et les pages', () => {
  it('un mod posé par Frogtend (même domaine, même numéro) a sa pose ; un mod en double : une ligne', () => {
    const pose: ModInstalle = { cle: 'k', mod_nom: 'CET', fichier: 'x', pose_le: '1', etat: 'installe', fichiers: [], domaine: 'cyberpunk2077', mod_id: 107 };
    const autre: ModInstalle = { ...pose, domaine: 'xcom2' };
    const l = lignesNexus([...mods1(), mods1()[0]], [pose, autre], 'cyberpunk2077');
    expect(l.map((x) => x.cle)).toEqual(['nx-107', 'nx-1511', `nx-${lecture1.mods[2].mod_id}`]);
    expect(l[0].pose).toBe(pose);
    expect(l[1].pose).toBeNull();
    expect(l[0].description).toContain('Cadre technique');
  });

  it('« Voir de plus » : un mod déjà affiché est écarté', () => {
    const { mods, ajoutes } = ajouterPage(mods1().slice(0, 2), mods1().slice(1));
    expect(mods.map((m) => m.mod_id)).toEqual(mods1().map((m) => m.mod_id));
    expect(ajoutes).toBe(1);
  });

  it('une page relue met à jour chaque verdict PAR mod, sans bouger l’ordre', () => {
    const l = mods1();
    const ordre = l.map((m) => m.mod_id);
    const r = pageRelue().reverse();
    const n = majVerdicts(l, r);
    expect(n).toBe(3);
    expect(l.map((m) => m.mod_id)).toEqual(ordre);
    expect(l.every((m) => m.compatibilite?.compatible === true && !m.compatibilite.en_cours)).toBe(true);
    expect(libelleCompat(l[0].compatibilite)).toBe('✅ Marche avec ta version');
    // Relue une seconde fois à l'identique : rien ne change.
    expect(majVerdicts(l, r)).toBe(0);
    // Un mod absent de la page relue garde son verdict.
    const seul = mods1();
    majVerdicts(seul, []);
    expect(seul).toEqual(mods1());
  });

  it('les listes réelles de recommandés portent leur vignette sous l’empreinte', () => {
    expect(recommandes.mods[0].image_empreinte).toMatch(/^[0-9a-f]{24}$/);
  });

  it('les messages : version non reconnue, liste vide, total du sélecteur', () => {
    expect(messageVersion({ version_jeu_reconnue: null })).toBe('❔ Version du jeu non reconnue : compatibilité inconnue pour tous.');
    expect(messageVersion({ version_jeu_reconnue: '2.5' })).toBeNull();
    expect(pourquoiVideNexus('recommandes', '', null, null)).toContain('recommandé');
    expect(pourquoiVideNexus('tous', '', null, 'sans version')).toBe('sans version');
    expect(pourquoiVideNexus('tous', 'arc', null, null)).toContain('« arc »');
    expect(pourquoiVideNexus('tous', '', 'Firehouse ne répond pas', null)).toBe('⚠ Firehouse ne répond pas');
    expect(libelleTousLesMods(null)).toBe('Tous les mods');
    expect(libelleTousLesMods(24713)).toBe(`Tous les mods (${(24713).toLocaleString('fr-FR')})`);
  });
});

describe('accord et comptes rendus', () => {
  const prep: PreparationModPc = {
    fichier: { file_id: 184341, nom: 'ArchiveXL', version: '1.20', taille: 3 * 1048576 },
    prerequis: [
      { mod_id: 2380, nom: 'RED4ext', essentiel: true, deja_pose: false, fichier: { file_id: 176919, nom: 'RED4ext', version: null, taille: 1048576 } },
      { mod_id: 107, nom: 'Cyber Engine Tweaks', essentiel: true, deja_pose: true, fichier: null },
    ],
    autres_prerequis: [],
    a_confirmer: true,
    sauvegardes: 'Les mods de contenu laissent des traces dans les sauvegardes.',
    version_exe: '3.0',
  };

  it('l’accord chiffre le mod et ses prérequis ajoutés d’office, dit l’IA et les parties', () => {
    const t = texteAccordNexus('ArchiveXL', prep, 'Tout est gardé de côté.');
    expect(t).toContain('« ArchiveXL » (3 Mo');
    expect(t).toContain('ajouté d’office : « RED4ext » (1 Mo');
    expect(t).toContain('Déjà là : « Cyber Engine Tweaks »');
    expect(t).toContain('En tout : 4 Mo');
    expect(t).toContain('🤖');
    expect(t).toContain('💾 Tes parties : Les mods de contenu');
    expect(t).toContain('Tout est gardé de côté.');
    // Sans prérequis ni IA ni parties : seulement le mod.
    const simple = texteAccordNexus('CET', { ...prep, prerequis: [], a_confirmer: false, sauvegardes: null }, 'g');
    expect(simple).not.toContain('🤖');
    expect(simple).not.toContain('En tout');
  });

  it('l’avertissement, le bilan et les lignes absentes, en français simple', () => {
    expect(texteAvertissementCompat('X', { compatible: false, certitude: 'moyenne', raison: 'fondation' })).toContain('(fondation)');
    expect(bilanPose('X', { ajoutes: 2, remplaces: 1 }, null)).toContain('Compatibilité avec ta version : inconnue.');
    expect(bilanPose('X', { ajoutes: 2, remplaces: 1 }, { compatible: true, certitude: 'haute', raison: null })).not.toContain('inconnue');
    expect(texteLignesAbsentes(0)).toBeNull();
    expect(texteLignesAbsentes(1)).toContain('Un réglage');
    expect(texteLignesAbsentes(2)).toContain('2 réglages');
  });

  it('les étapes nouvelles de la progression', () => {
    expect(ETAPE_MOD.obtention).toBe('Préparation chez Firehouse');
    expect(ETAPE_MOD.activation).toBe('Allumage dans le jeu');
    expect(chiffresMod({ suivi: 1, etape: 'activation', faits: 1, total: 2, debit: 0 })).toBe('');
    expect(chiffresMod({ suivi: 1, etape: 'obtention', faits: 0, total: 0, debit: 0 })).not.toContain('NaN');
  });
});
