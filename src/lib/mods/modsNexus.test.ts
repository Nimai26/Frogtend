// M2c : « Tous les mods » d'un jeu PC (fonctions pures), sur les réponses RÉELLES de Firehouse (04/12).
import { describe, expect, it } from 'vitest';
import lecture1 from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-tous-lecture1.json';
import relue from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-tous-relue-compatibilites.json';
import recommandes from '../../../src-tauri/fixtures/nexus162/mods-cyberpunk-recommandes-4415.json';
import fiche from '../../../src-tauri/fixtures/nexus162/fiche-cyberpunk-4198-pret-image-4415.json';
import type { EntreeCollectionPc, ModInstalle, ModPcNexus, PreparationModPc } from '$lib/api';
import savoirEpic from '../../../src-tauri/fixtures/nexus166/savoir-skyrimse-epic.json';
import jeuxTitreReduit from '../../../src-tauri/fixtures/nexus166/jeux-titre-reduit.json';
import {
  ajouterPage,
  bilanPose,
  blocsFiche,
  detailCandidat,
  libelleCandidat,
  phraseSavoirBoutique,
  texteCorrespondance,
  incompatibleCertain,
  libelleCompat,
  LIBELLE_TROUVER_DES_MODS,
  lignesNexus,
  majVerdicts,
  mentionsNexus,
  messageVersion,
  messageVersionEnTete,
  nomPrerequis,
  pourquoiVideNexus,
  raisonCommuneInconnue,
  raisonCompatDansFiche,
  citer,
  dateCourte,
  deCiter,
  empreintePage,
  effaceListeGardee,
  firehouseInjoignable,
  ligneListeGardee,
  REPLI_INCONNU,
  repliDansLeParcours,
  texteAccordNexus,
  texteAvertissementCompat,
  texteLignesAbsentes,
} from './modsNexus';
import re4Pret from '../../../src-tauri/fixtures/nexus162/demande-post-re4-pret.json';
import kh2 from '../../../src-tauri/fixtures/nexus162/demande-post-kh2-pret-sans-pose.json';
import re2Post from '../../../src-tauri/fixtures/nexus162/demande-post-re2-en-preparation.json';
import re2Attente from '../../../src-tauri/fixtures/nexus162/demande-get-re2-en-attente.json';
import survivorEchec from '../../../src-tauri/fixtures/nexus162/demande-get-survivor-echec.json';
import type { DemandeModsPc } from '$lib/api';
import {
  demandeSuivie,
  libelleEtapeDemande,
  motifSansPoseDemande,
  texteAccordDemande,
  domaineProposeParDemande,
  texteBlocagePrerequis,
  texteDemande,
  texteDomainePropose,
  texteEchecPrerequis,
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
    // MS1 (s) : le sélecteur ne dit plus de total.
    expect(LIBELLE_TROUVER_DES_MODS).toBe('📚 Trouver des mods');
  });

  // Forme SIMULÉE : aucun exemple réel d'une liste servie avec `version_jeu_reconnue: null` (ni de la raison d'un verdict
  // inconnu dans ce cas) n'existe dans les fixtures.
  it('MS1 : la version non reconnue dite une fois en tête ; la fiche ne redit que la raison dite en tête', () => {
    type C = ModPcNexus['compatibilite'];
    const inconnue = (raison: string | null): C => ({ compatible: null, certitude: null, raison });
    const m = (id: number, c: C | null) => ({ mod_id: id, nom: `M${id}`, compatibilite: c }) as ModPcNexus;
    const commune = 'version 1.6.1170 inconnue';
    const tous = { version_jeu_reconnue: null, mods: [m(1, inconnue(commune)), m(2, inconnue(commune))] };
    // Une raison commune : « version du jeu non reconnue » et la raison, une fois, pour tous.
    expect(raisonCommuneInconnue(tous)).toBe(commune);
    expect(messageVersionEnTete(tous)).toBe(`❔ Version du jeu non reconnue : compatibilité inconnue pour tous (${commune}).`);
    // Un mod ✅ dans la liste (règle indépendante de la version) : jamais « pour tous ».
    const avecSur = { version_jeu_reconnue: null, mods: [...tous.mods, m(3, { compatible: true, certitude: 'haute', raison: 'marche avec toutes les versions' })] };
    expect(messageVersionEnTete(avecSur)).toBe(`❔ Version du jeu non reconnue : compatibilité inconnue pour les mods marqués ❔ (${commune}).`);
    // Des raisons différentes (ou aucune) : sans raison en tête.
    const diff = { version_jeu_reconnue: null, mods: [m(1, inconnue('a')), m(2, inconnue('b'))] };
    expect(raisonCommuneInconnue(diff)).toBeNull();
    expect(messageVersionEnTete(diff)).toBe('❔ Version du jeu non reconnue : compatibilité inconnue pour tous.');
    expect(messageVersionEnTete({ version_jeu_reconnue: null, mods: [m(1, inconnue(null))] })).toBe('❔ Version du jeu non reconnue : compatibilité inconnue pour tous.');
    // Essai de Seb (14/12) : la raison servie qui redit « version du jeu non reconnue : … » n'est pas répétée.
    const redite = "version du jeu non reconnue : seules les règles indépendantes de la version s'appliquent";
    expect(messageVersionEnTete({ version_jeu_reconnue: null, mods: [m(1, inconnue(redite)), m(2, inconnue(redite))] })).toBe(
      "❔ Version du jeu non reconnue : compatibilité inconnue pour tous (seules les règles indépendantes de la version s'appliquent).",
    );
    expect(messageVersionEnTete({ version_jeu_reconnue: null, mods: [m(1, inconnue('Version du jeu non reconnue')), m(2, inconnue('Version du jeu non reconnue'))] })).toBe(
      '❔ Version du jeu non reconnue : compatibilité inconnue pour tous.',
    );
    // Version reconnue, aucun verdict (recommandés), ou aucun verdict inconnu : rien en tête.
    expect(messageVersionEnTete({ version_jeu_reconnue: '2.5', mods: [m(1, inconnue('x'))] })).toBeNull();
    expect(messageVersionEnTete({ version_jeu_reconnue: null, mods: [m(1, null)] })).toBeNull();
    expect(messageVersionEnTete({ version_jeu_reconnue: null, mods: [m(3, { compatible: false, certitude: 'haute', raison: 'x' })] })).toBeNull();
    expect(messageVersionEnTete(null)).toBeNull();
    // La fiche : seule la raison EXACTEMENT dite en tête est tue ; une autre raison reste dite.
    expect(raisonCompatDansFiche(inconnue(commune), commune)).toBeNull();
    expect(raisonCompatDansFiche(inconnue('a'), null)).toBe('a');
    expect(raisonCompatDansFiche(inconnue('a'), commune)).toBe('a');
    expect(raisonCompatDansFiche({ compatible: false, certitude: 'haute', raison: commune }, commune)).toBe(commune);
    expect(raisonCompatDansFiche({ compatible: true, certitude: 'haute', raison: 'x', en_cours: true }, null)).toBeNull();
  });

  it('MS1 : un mod sans nom n’est jamais un numéro ni un faux nom entre guillemets', () => {
    expect(nomPrerequis('ArchiveXL')).toBe('ArchiveXL');
    expect(nomPrerequis('  ')).toBe('un autre mod dont il a besoin');
    expect(nomPrerequis(null, REPLI_INCONNU)).toBe('un autre mod (son nom n’est pas connu)');
    expect(citer('ArchiveXL')).toBe('« ArchiveXL »');
    expect(citer(nomPrerequis(''))).toBe('un autre mod dont il a besoin');
    expect(deCiter('ArchiveXL')).toBe('de « ArchiveXL »');
    expect(deCiter(REPLI_INCONNU)).toBe('d’un autre mod (son nom n’est pas connu)');
    const p = repliDansLeParcours('Sharp and Colorful');
    expect(p).toBe('le mod dont « Sharp and Colorful » a besoin');
    expect(citer(p)).toBe(p);
    expect(deCiter(p)).toBe('du mod dont « Sharp and Colorful » a besoin');
    // Les messages d'un prérequis sans nom, dits au nom du mod qui le demande.
    expect(texteBlocagePrerequis(p, 'refuse', 'x')).toBe('Il a besoin d’un autre mod (son nom n’est pas connu), que Frogtend ne peut pas installer seul : rien n’a été installé.');
    expect(texteEchecPrerequis(p, 'Nexus Mods ne répond pas.')).toBe('Il a besoin d’un autre mod (son nom n’est pas connu), que Firehouse n’a pas pu préparer : rien n’a été installé.\n\nNexus Mods ne répond pas.');
    expect(bilanPose(p, { ajoutes: 1, remplaces: 0 }, null)).toMatch(/^🧩 le mod dont « Sharp and Colorful » a besoin installé/);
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
    expect(simple).not.toContain('Frogtend ne sait pas encore installer');
  });

  it('MS1 (k) : un preset ReShade (connu avant le oui) ne dit pas « 💾 Tes parties » ; un prérequis sans nom n’est jamais un numéro', () => {
    const preset = texteAccordNexus('Sharp and Colorful', { ...prep, preset: true }, 'g');
    expect(preset).not.toContain('💾 Tes parties');
    expect(texteAccordNexus('ArchiveXL', { ...prep, preset: false }, 'g')).toContain('💾 Tes parties : Les mods de contenu laissent des traces dans les sauvegardes.');
    const sansNom = texteAccordNexus('ArchiveXL', { ...prep, prerequis: [{ ...prep.prerequis[0], mod_id: 42731, nom: '' }, { ...prep.prerequis[1], nom: ' ' }] }, 'g');
    // Sans guillemets, suivi de sa taille (deux prérequis sans nom restent distinguables).
    expect(sansNom).toContain('ajouté d’office : un autre mod dont il a besoin (1 Mo)');
    expect(sansNom).toContain('Déjà là : un autre mod (son nom n’est pas connu).');
    expect(sansNom).not.toContain('« un autre');
    expect(sansNom).not.toMatch(/mod 42731|mod 107/);
  });

  it('contrat 1.66 : aucun avertissement générique de chargeur dans l’accord d’un mod posable (Firehouse refuse les mods qui en dépendent)', () => {
    const nom = savoirEpic.chargeurs[0].nom.split('(')[0].trim();
    for (const canape of [false, true]) {
      const t = texteAccordNexus('USSEP', { ...prep, chargeurs_hors_frogtend: [nom] }, 'g', canape);
      expect(t).not.toContain('Frogtend ne sait pas encore installer');
      expect(t).not.toContain('il ne marchera pas');
    }
  });

  it('contrat 1.66 (U1) : notre phrase pour la boutique du jeu, jamais le motif brut', () => {
    const base = { etat: 'inconnu', refus: null, version_exe: null, sauvegardes: null };
    expect(phraseSavoirBoutique({ ...base, boutique: 'gog', boutique_inconnue: true, boutiques: ['steam'] })).toBe(
      'Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu (il le sait pour celle de Steam).',
    );
    expect(phraseSavoirBoutique({ ...base, boutique: 'epic', boutique_inconnue: true, boutiques: ['steam', 'gog', 'xboxone'] })).toBe(
      'Firehouse ne sait pas encore poser les mods de la version Epic Games de ce jeu (il le sait pour celles de Steam, de GOG et de Xbox).',
    );
    expect(phraseSavoirBoutique({ ...base, boutique: 'gog', boutique_inconnue: true })).toBe('Firehouse ne sait pas encore poser les mods de la version GOG de ce jeu.');
    expect(phraseSavoirBoutique({ ...base, boutique: 'uplay', boutique_inconnue: true, trop_ancien: true })).toBe('Firehouse est trop ancien pour la boutique de ce jeu.');
    expect(phraseSavoirBoutique({ ...base, boutique: 'gog' })).toBeNull();
    expect(phraseSavoirBoutique(base)).toBeNull();
  });

  it('contrat 1.66 : un candidat trouvé par le titre le dit, et le choix dit à Firehouse se résume en une ligne', () => {
    const [a] = jeuxTitreReduit.jeux;
    expect(detailCandidat(a)).toBe('Firehouse n’en est pas sûr : il l’a trouvé seulement d’après le nom du jeu.');
    expect(detailCandidat({ certitude: 'moyenne', par: 'fiche' })).toBe('Firehouse n’en est pas sûr.');
    expect(detailCandidat({ certitude: 'moyenne' })).toBe('Firehouse n’en est pas sûr.');
    expect(detailCandidat({ certitude: 'haute', par: 'titre' })).toBeUndefined();
    expect(libelleCandidat({ nom: ' Skyrim ' })).toBe('Skyrim');
    expect(libelleCandidat({ nom: '' })).toBe('Un jeu de Nexus Mods (sans nom)');
    expect(texteCorrespondance({ correspondance: 'proposee' })).toEqual({ texte: 'Firehouse a retenu ton choix.', type: 'ok', dure: false });
    expect(texteCorrespondance({ correspondance: 'etablie' })?.texte).toBe('Firehouse a retenu ton choix.');
    const echec = texteCorrespondance({ correspondance: null, correspondance_motif: 'Ce jeu est déjà relié à un autre jeu de Nexus Mods dans Firehouse.' });
    expect(echec?.type).toBe('alerte');
    expect(echec?.dure).toBe(true);
    expect(echec?.texte).toContain('gardé sur ce PC');
    expect(texteCorrespondance({})).toBeNull();
    expect(texteCorrespondance(null)).toBeNull();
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

/** Une réponse réelle telle que le cœur la rend (les champs absents du POST valent `null`). */
const dem = (x: object): DemandeModsPc => ({ jeu: null, etape: null, estimation_min: null, motif: null, pose_automatique: null, pose_motif: null, ...(x as Partial<DemandeModsPc>) }) as DemandeModsPc;

describe('M2d : les demandes à Firehouse', () => {
  it('l’avancement : « Firehouse prépare les mods… environ N min » et l’étape en mots simples', () => {
    expect(texteDemande(dem(re2Post))).toBe('⏳ Firehouse prépare les mods… environ 15 min.');
    expect(texteDemande(dem(re2Attente))).toBe('⏳ Firehouse prépare les mods… environ 15 min (attente de son tour).');
    for (const [e, l] of [
      ['domaine', 'recherche du jeu sur Nexus Mods'],
      ['candidats', 'choix des mods à proposer'],
      ['savoir', 'apprentissage de la pose des mods'],
      ['fiches', 'écriture des fiches en français'],
      ['verification', 'vérification sur les mods les plus utilisés'],
    ])
      expect(libelleEtapeDemande(e)).toBe(l);
    expect(libelleEtapeDemande('inconnue')).toBeNull();
    expect(texteDemande(dem({ ...re2Attente, etape: 'autre', estimation_min: null }))).toBe('⏳ Firehouse prépare les mods….');
    expect(demandeSuivie(dem(re2Attente))).toBe(true);
  });

  it('attente de l’accord de Seb : jamais un montant (le motif de Firehouse n’est pas montré) ; échec : le motif', () => {
    const a = dem({ demande_id: 5, etat: 'attente_accord', motif: 'en attente de l’accord de Seb (budget 12 €)' });
    expect(texteDemande(a)).toBe('⏸ La préparation des mods de ce jeu est en attente de l’accord de Seb.');
    expect(demandeSuivie(a)).toBe(true);
    expect(texteDemande(dem(survivorEchec))).toBe('⚠ Firehouse n’a pas pu préparer les mods de ce jeu : jeu absent de Nexus (aucun jeu de ce nom).');
    expect(demandeSuivie(dem(survivorEchec))).toBe(false);
    expect(texteDemande(dem(re4Pret))).toBeNull();
    expect(texteDemande(null)).toBeNull();
  });

  it('pose_automatique false (KH II Final Mix) : le motif de Firehouse TEL QUEL, pour CE jeu de Nexus seulement', () => {
    expect(motifSansPoseDemande(dem(kh2), 'kingdomhearts2finalmix')).toBe(kh2.pose_motif);
    expect(motifSansPoseDemande(dem(kh2), 'residentevil42023')).toBeNull();
    expect(motifSansPoseDemande(dem(re4Pret), 'residentevil42023')).toBeNull();
    expect(motifSansPoseDemande(null, 'x')).toBeNull();
  });

  it('l’accord simple d’une demande : rien n’est téléchargé sur le PC', () => {
    const t = texteAccordDemande('Resident Evil 2');
    expect(t).toContain('« Resident Evil 2 »');
    expect(t).toContain('Rien n’est téléchargé sur ton PC');
  });

  it('un prérequis qui ne se pose pas seul : un texte par cause ; un autre arrêt : rien (dit tel quel)', () => {
    expect(texteBlocagePrerequis('Fluffy Mod Manager', 'a_obtenir', 'x')).toBe('Firehouse n’a pas encore « Fluffy Mod Manager » : réessaie plus tard. Rien n’a été installé.');
    expect(texteBlocagePrerequis('Fluffy Mod Manager', 'refuse', 'x')).toBe('Il a besoin de « Fluffy Mod Manager », que Frogtend ne peut pas installer seul : rien n’a été installé.');
    expect(texteBlocagePrerequis('Fluffy Mod Manager', 'a_la_main', 'Copier.')).toBe(
      'Il a besoin de « Fluffy Mod Manager », qui s’installe à la main pour l’instant : rien n’a été installé.\n\nCopier.',
    );
    expect(texteEchecPrerequis('Fluffy Mod Manager', 'Nexus Mods ne répond pas.')).toBe(
      'Il a besoin de « Fluffy Mod Manager », que Firehouse n’a pas pu préparer : rien n’a été installé.\n\nNexus Mods ne répond pas.',
    );
    expect(texteBlocagePrerequis('X', 'incompatible', 'x')).toBeNull();
    expect(texteBlocagePrerequis('X', undefined, 'x')).toBeNull();
  });

  it('besoin 72 : une demande prête sous un AUTRE jeu de Nexus est proposée (jeu_motif tel quel), jamais prise en silence', () => {
    const d = dem({ ...re4Pret, jeu: 'residentevil22019', jeu_demande_ecarte: 'residentevil2', jeu_motif: 'L’année 2019 désigne le remake.' });
    expect(domaineProposeParDemande(d, 'residentevil2')).toBe('residentevil22019');
    expect(domaineProposeParDemande(d, 'residentevil22019')).toBeNull();
    expect(domaineProposeParDemande(d, null)).toBeNull();
    expect(domaineProposeParDemande(dem(re2Attente), 'x')).toBeNull();
    const t = texteDomainePropose(d, 'residentevil2');
    expect(t).toContain('« residentevil22019 »');
    expect(t).toContain('L’année 2019 désigne le remake.');
    // Sans jeu_motif (réponses réelles actuelles) : rien de plus.
    expect(texteDomainePropose(dem(re4Pret), 'residentevil2').split('\n\n')).toHaveLength(2);
  });
});

describe('CL-b : les premières pages gardées (fonctions pures)', () => {
  it('l’empreinte ne dépend que du contenu, jamais de l’ordre des clés', () => {
    const lue = copie(recommandes);
    // La page gardée revient du cœur aux clés triées (serde_json::Value).
    const gardee = JSON.parse(JSON.stringify(lue, (_k, v) => (v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.keys(v).sort().reverse().map((k) => [k, v[k]])) : v)));
    expect(empreintePage(gardee)).toBe(empreintePage(lue));
    const changee = copie(recommandes);
    changee.mods[0].endorsements = (changee.mods[0].endorsements ?? 0) + 1;
    expect(empreintePage(changee)).not.toBe(empreintePage(lue));
    // L'ordre des mods compte (une liste réordonnée est différente).
    const deux = copie(recommandes);
    deux.mods.push({ ...deux.mods[0], mod_id: 999, nom: 'Autre' });
    const inversee = copie(deux);
    inversee.mods.reverse();
    expect(empreintePage(inversee)).not.toBe(empreintePage(deux));
  });

  it('la date est dite à l’heure du PC, « JJ/MM à HHhMM » ; hors ligne, que rien ne s’installe', () => {
    const ms = new Date(2026, 11, 7, 9, 5).getTime();
    expect(dateCourte(ms)).toBe('07/12 à 09h05');
    expect(ligneListeGardee(ms, false)).toBe('🕘 Liste du 07/12 à 09h05, mise à jour en cours… Pour installer, attends un instant.');
    expect(ligneListeGardee(ms, true)).toBe(
      '📴 Firehouse ne répond pas : voici la liste du 07/12 à 09h05. Frogtend réessaie tout seul ; pour installer un mod, attends qu’il réponde.',
    );
    // Lot CL : relecture refusée sans panne (quota…) : le motif, puis la date ; hors ligne passe devant.
    expect(ligneListeGardee(ms, false, 'Nexus Mods a atteint sa limite.')).toBe(
      '⚠ Nexus Mods a atteint sa limite. Voici la liste du 07/12 à 09h05, en attendant : rien ne s’installe depuis elle.',
    );
    expect(ligneListeGardee(ms, true, 'x')).toContain('📴');
  });

  it('lot CL : seuls un jeton refusé et un jeu inconnu ou caché effacent la liste gardée', () => {
    expect(effaceListeGardee({ sorte: 'jeton_refuse', motif: 'x' })).toBe(true);
    expect(effaceListeGardee({ sorte: 'introuvable', motif: 'x' })).toBe(true);
    for (const s of ['reseau', 'serveur', 'refus', 'inutilisable', 'perimee']) expect(effaceListeGardee({ sorte: s, motif: 'x' })).toBe(false);
    expect(effaceListeGardee(null)).toBe(false);
  });

  it('seuls le réseau coupé et un Firehouse en panne gardent la liste (la vraie forme d’erreur du cœur)', () => {
    expect(firehouseInjoignable({ sorte: 'reseau', motif: 'x' })).toBe(true);
    expect(firehouseInjoignable({ sorte: 'serveur', motif: 'x' })).toBe(true);
    for (const s of ['jeton_refuse', 'introuvable', 'refus', 'inutilisable', 'perimee']) expect(firehouseInjoignable({ sorte: s, motif: 'x' })).toBe(false);
    expect(firehouseInjoignable(null)).toBe(false);
    expect(firehouseInjoignable('reseau')).toBe(false);
  });
});

describe('1.79 A : le choix du jeu d’une collection (fonctions pures)', async () => {
  const kh = (await import('../../../src-tauri/fixtures/nexus179/jeux-nexus-kh-31851.json')).default.jeux_nexus as EntreeCollectionPc[];
  const m = await import('./modsNexus');
  it('deux jeux au moins font une collection ; un seul (Arkham Knight réel) n’en est pas une', () => {
    expect(m.sousJeuxAProposer({ etat: 'a_choisir_sous_jeu', domaine: null, nom: null, candidats: [], collection: kh })).toHaveLength(4);
    expect(m.sousJeuxAProposer({ etat: 'pret', domaine: 'batmanarkhamknight', nom: null, candidats: [], collection: [{ ...kh[0], domaine: 'batmanarkhamknight' }] })).toEqual([]);
    expect(m.sousJeuxAProposer(null)).toEqual([]);
  });
  it('le libellé : le sous-titre de Firehouse, sinon le titre de la fiche et le rang', () => {
    expect(m.libelleSousJeu(kh[1], 1, 'Kingdom Hearts HD 1.5+2.5')).toBe('Kingdom Hearts Final Mix');
    expect(m.libelleSousJeu({ ...kh[1], sous_titre_fr: '' }, 1, 'Kingdom Hearts HD 1.5+2.5')).toBe('Kingdom Hearts HD 1.5+2.5 (2)');
    expect(m.sousJeuIndisponible(kh[0])).toBe(false);
    expect(m.sousJeuIndisponible({ ...kh[0], etat: 'en_preparation' })).toBe(true);
  });
  it('besoin 72 : le dialogue « l’utiliser ? » jamais pour une collection', () => {
    const d = { etat: 'pret', jeu: 'kingdomheartsfinalmix' } as Parameters<typeof m.domaineProposeParDemande>[0];
    expect(m.domaineProposeParDemande(d, 'kingdomhearts2finalmix')).toBe('kingdomheartsfinalmix');
    expect(m.domaineProposeParDemande(d, 'kingdomhearts2finalmix', true)).toBeNull();
  });
});
