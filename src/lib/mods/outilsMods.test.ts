// 🧰 M3a (04/12) : les OUTILS de mods (contrat 1.63, lot 1) à l'écran — fonctions pures, sur le registre RÉEL D1 et le
// plan RÉEL D3 (RE4 2023 « Skip Intro Movies »). Jamais un nom de fichier technique hors du texte servi par Firehouse.
import { describe, expect, it } from 'vitest';
import registre from '../../../src-tauri/fixtures/nexus163/outils-registre-d1.json';
import planD3 from '../../../src-tauri/fixtures/nexus163/plan-re4-3169-17791-pret-outil-ini.json';
import type { ModInstalle, OutilModPc, PreparationModPc } from '$lib/api';
import {
  accordOutil,
  avertissementEnAlerte,
  avertissementsOutils,
  gesteCompare,
  gestesApresPose,
  textesApresPose,
  bilanPose,
  detailOutil,
  ideeAvertissement,
  dureeOutils,
  ideeConstruction,
  ligneConstruction,
  ligneOutil,
  motifOutilUtilise,
  phraseAvertissement,
  PHRASES_AVERTISSEMENT,
  texteAccordNexus,
  texteAccordOutils,
  texteMiseAJourOutil,
  texteReglagesLaisses,
} from './modsNexus';
import { commandePc, dansOngletPc, detailPc, modsPcVus, modsQuiExigent, modsSeulement, ONGLETS_PC, outilsLibres } from './modsPc';

/** L'outil du registre RÉEL D1, tel que le cœur le rend à l'écran (`OutilVu::de`). */
function outilVu(cle: string, etat: OutilModPc['etat'] = 'a_poser'): OutilModPc {
  const o = registre.outils.find((x) => x.cle === cle)!;
  return {
    cle: o.cle,
    nom: o.nom,
    role: o.role,
    version: o.version,
    revision: o.revision,
    taille: o.fichier.taille_octets,
    place: o.place_disque_octets,
    duree_min: o.duree_estimee_min.min,
    duree_max: o.duree_estimee_min.max,
    avertissements: o.avertissements,
    etat,
    version_posee: etat === 'a_poser' ? null : 'v1',
  };
}

const manifeste = (x: Partial<ModInstalle>): ModInstalle => ({ cle: '0', mod_nom: 'M', fichier: '', pose_le: '', etat: 'installe', fichiers: [], ...x });
const OUTIL: ModInstalle = manifeste({ cle: 'aaaa', mod_nom: 'REFramework', outil: { cle: 'reframework', nom: 'REFramework', version: 'nightly-01466', revision: '5c8f3cc7a805' }, domaine: 'residentevil42023' });
const SKIP: ModInstalle = manifeste({ cle: 'bbbb', mod_nom: 'Skip Intro Movies', domaine: 'residentevil42023', mod_id: 3169, file_id: 17791, outils_requis: ['reframework'] });

describe('les avertissements', () => {
  it('le texte de Firehouse SEUL quand il y en a un ; sinon la phrase courte de sa sorte ; inconnue : neutre', () => {
    expect(Object.keys(PHRASES_AVERTISSEMENT).sort()).toEqual(['administrateur', 'anti_triche', 'antivirus', 'apres_pose', 'dll_deposee', 'exe_patche', 'place', 'registre', 'verification_steam']);
    const d3 = planD3.avertissements[0];
    expect(phraseAvertissement(d3)).toBe(d3.texte);
    expect(phraseAvertissement({ sorte: 'registre', quand: '', texte: '' })).toBe('⚙ Il écrit un réglage de Windows.');
    expect(phraseAvertissement({ sorte: 'nouvelle_sorte', quand: '', texte: '' })).toBe('ℹ Firehouse signale une précaution pour ce mod.');
    expect(phraseAvertissement({ sorte: 'nouvelle_sorte', quand: '', texte: 'Un texte.' })).toBe('Un texte.');
  });

  it('la même idée n’est jamais dite deux fois (l’antivirus de l’outil et la DLL déposée du plan), ni ce qui l’a déjà été', () => {
    const o = outilVu('reframework');
    expect(ideeAvertissement(planD3.avertissements[0])).toBe(ideeAvertissement(o.avertissements[0]));
    const l = avertissementsOutils([o, o], [...planD3.avertissements, ...planD3.avertissements]);
    expect(l).toEqual([`⚠ ${o.avertissements[0].texte}`]);
    expect(avertissementsOutils([o], planD3.avertissements, new Set(['antivirus']))).toEqual([]);
    expect(avertissementsOutils([], [{ sorte: 'registre', quand: '', texte: '' }, { sorte: 'exe_patche', quand: '', texte: '' }])).toHaveLength(2);
  });
});

describe('un outil dit avant l’accord', () => {
  it('REFramework (registre réel) : ajouté d’office, sa taille, sa place, sa durée', () => {
    const o = outilVu('reframework');
    expect(ligneOutil(o)).toMatch(/^🧰 REFramework, ajouté d’office \(12[,.]6 Mo, 21[,.]4 Mo sur le disque\)\. Le chargeur des jeux Capcom/);
    expect(ligneOutil({ ...o, etat: 'deja_pose' })).toBe('🧰 REFramework, déjà là.');
    expect(ligneOutil({ ...o, etat: 'mise_a_jour' })).toContain('une nouvelle version existe');
    expect(dureeOutils([o])).toBe('Durée d’installation : environ 1 à 2 min.');
    expect(dureeOutils([{ ...o, duree_min: 0, duree_max: 0 }])).toBe('Durée d’installation : quelques instants.');
    expect(accordOutil(o)).toBe('reframework@5c8f3cc7a805');
    expect(texteMiseAJourOutil({ ...o, etat: 'mise_a_jour' })).toContain('Sinon, Frogtend garde celle déjà posée.');
  });

  it('l’accord du mod compte l’outil dans le total et dit ses avertissements', () => {
    const p: PreparationModPc = {
      fichier: { file_id: 17791, nom: 'Skip Intro', version: '1.0', taille: 692155 },
      prerequis: [],
      autres_prerequis: [],
      a_confirmer: false,
      sauvegardes: null,
      version_exe: null,
      outils: [outilVu('reframework')],
    };
    const t = texteAccordNexus('Skip Intro Movies', p, 'Garde.');
    expect(t).toContain('🧰 REFramework, ajouté d’office');
    expect(t).toContain('⚠ REFramework pose une DLL');
    expect(t).toMatch(/En tout : 13[,.]2 Mo/);
    // Déjà là : cité « déjà là », pas dans le total.
    const deja = texteAccordNexus('Skip Intro Movies', { ...p, outils: [outilVu('reframework', 'deja_pose')] }, 'Garde.');
    expect(deja).toContain('🧰 REFramework, déjà là.');
    expect(deja).not.toContain('En tout');
    // Une nouvelle version : citée dès ce premier accord.
    expect(texteAccordNexus('Skip', { ...p, outils: [outilVu('reframework', 'mise_a_jour')] }, 'G.')).toContain('une nouvelle version existe');
    // Les avertissements du plan « à obtenir » : dits ici, une idée une fois.
    const ao = texteAccordNexus('Skip', { ...p, avertissements: [...planD3.avertissements, { sorte: 'exe_patche', quand: '', texte: '' }] }, 'G.');
    expect(ao.split('⚠ ').length - 1).toBe(2);
    expect(ao).toContain('🛠 Le programme du jeu est modifié');
  });

  it('l’accord complémentaire du plan RÉEL D3 : seulement ce qui est NOUVEAU (un seul oui pour RE4)', () => {
    const plan = { outils: [outilVu('reframework')], avertissements: planD3.avertissements, a_la_main: planD3.a_la_main as string[], reglages: 1 };
    // L'outil annoncé, la DLL déposée et l'antivirus : rien de nouveau, pas de question.
    expect(texteAccordOutils('Skip Intro Movies', plan, new Set(['reframework']), false, new Set(['antivirus']))).toBeNull();
    expect(texteAccordOutils('Skip Intro Movies', plan, new Set(['reframework']), false)).toBeNull();
    // Pas annoncé : l'outil est dit, avec son réglage.
    const t = texteAccordOutils('Skip Intro Movies', plan, new Set(), false)!;
    expect(t).toContain('Pour que « Skip Intro Movies » marche, Frogtend installe aussi :');
    expect(t).toContain('⚙ Frogtend active lui-même le réglage');
    expect(t).toContain('Rien n’est encore téléchargé sur ton PC.');
    // Un exe modifié pas encore dit : une question ; déjà dit : aucune.
    const exe = { ...plan, avertissements: [...plan.avertissements, { sorte: 'exe_patche', quand: '', texte: 'Exe modifié.' }] };
    expect(texteAccordOutils('X', exe, new Set(['reframework']), false, new Set(['antivirus']))).toContain('⚠ Exe modifié.');
    expect(texteAccordOutils('X', exe, new Set(['reframework']), false, new Set(['antivirus', ideeAvertissement({ sorte: 'exe_patche', quand: '', texte: 'Exe modifié.' })]))).toBeNull();
    // Un geste à la main, au canapé.
    const g = texteAccordOutils('X', { outils: [], avertissements: [], a_la_main: ['Lance le jeu une fois.'], reglages: 0 }, new Set(), true)!;
    expect(g).toContain('un geste à faire toi-même, à la souris, sur l’écran du PC : Lance le jeu une fois.');
    expect(g).toContain('« posé, à activer »');
  });

  it('le compte rendu d’une pose avec un geste : « posé, à activer »', () => {
    const b = { ajoutes: 3, remplaces: 0 };
    expect(bilanPose('Skip', b, null)).toContain('installé');
    const a = bilanPose('Skip', b, null, ['Lance le jeu une fois.']);
    expect(a).toContain('« Skip » ✋ posé, à activer');
    expect(a).toContain('À faire : Lance le jeu une fois.');
  });
});

describe('« Mes mods » : la section 🧰 Outils', () => {
  it('un outil posé est une ligne à part, dans l’onglet « 🧰 Outils », jamais compté parmi les mods', () => {
    expect(ONGLETS_PC.map((o) => o.cle)).toContain('outils');
    const l = modsPcVus([OUTIL, SKIP], [], null);
    const o = l.find((x) => x.sorte === 'outil')!;
    expect(o.nom).toBe('REFramework');
    expect(o.utilisePar).toBe(1);
    expect(dansOngletPc(o, 'outils') && !dansOngletPc(o, 'poses') && dansOngletPc(o, 'tout')).toBe(true);
    expect(detailPc(o)).toBe('🧰 Outil · utilisé par 1 mod — Cet outil sert encore à 1 mod de ce jeu : retire-le d’abord.');
    expect(commandePc(o)).toBe('retirer');
    expect(modsSeulement([OUTIL, SKIP]).map((m) => m.mod_nom)).toEqual(['Skip Intro Movies']);
    // Le mod qui l'exige reste une ligne de mod.
    expect(l.find((x) => x.nom === 'Skip Intro Movies')!.sorte).toBe('pose');
  });

  it('plus aucun mod ne l’exige : il se retire (proposé après le dernier mod, jamais seul)', () => {
    expect(modsQuiExigent([OUTIL], 'reframework')).toBe(0);
    expect(detailPc(modsPcVus([OUTIL], [], null)[0])).toBe('🧰 Outil · plus utilisé par aucun mod de ce jeu');
    expect(outilsLibres([OUTIL], ['reframework']).map((m) => m.cle)).toEqual(['aaaa']);
    expect(outilsLibres([OUTIL, SKIP], ['reframework'])).toEqual([]);
    expect(detailOutil(2)).toBe('🧰 Outil · utilisé par 2 mods');
    expect(motifOutilUtilise(2)).toBe('Cet outil sert encore à 2 mods de ce jeu : retire-les d’abord.');
  });

  it('un mod qui attend un geste à la main : « posé, à activer »', () => {
    const m = manifeste({ mod_nom: 'Un mod', a_activer: ['Lance le jeu une fois.'] });
    expect(detailPc(modsPcVus([m], [], null)[0])).toBe('✋ Posé, à activer : Lance le jeu une fois.');
  });

  it('les réglages d’outil laissés au retrait se disent en nombre', () => {
    expect(texteReglagesLaisses(0)).toBeNull();
    expect(texteReglagesLaisses(1)).toContain('Un réglage d’outil');
    expect(texteReglagesLaisses(2)).toContain('2 réglages');
  });
});

// ZR1-f1 (contrat 1.63, Firehouse 4.115.1) : l'avertissement `apres_pose`, connu, répété après la pose.
describe('apres_pose', () => {
  it('ses textes (quand « installation »), chacun une fois ; avec les gestes à la main ; toujours dit en alerte avant le oui', () => {
    const a = { sorte: 'apres_pose', quand: 'installation', texte: 'Après la pose, il faudra aussi : activer le mod dans le menu du jeu.' };
    expect(textesApresPose([a, a, { sorte: 'apres_pose', quand: 'lancement', texte: 'x' }, { sorte: 'place', quand: 'installation', texte: 'y' }])).toEqual([a.texte]);
    expect(textesApresPose([{ sorte: 'apres_pose', quand: 'installation', texte: '' }])).toEqual([PHRASES_AVERTISSEMENT.apres_pose]);
    expect(textesApresPose(null)).toEqual([]);
    expect(gestesApresPose({ a_la_main: ['Cocher le mod dans Fluffy'], avertissements: [a] })).toEqual(['Cocher le mod dans Fluffy', a.texte]);
    expect(gestesApresPose({ avertissements: [a] })).toEqual([a.texte]);
    expect(gestesApresPose({ a_la_main: [], avertissements: [] })).toEqual([]);
    expect(avertissementEnAlerte(a)).toBe(true);
    expect(phraseAvertissement(a)).toBe(a.texte);
  });

  it('relecture M3 : un avertissement qui redit un geste déjà à la main (préfixe de Firehouse mis à part) n’est pas répété', () => {
    const a = { sorte: 'apres_pose', quand: 'installation', texte: 'Après la pose, il faudra aussi : activer le mod dans le menu du jeu.' };
    expect(gesteCompare(a.texte)).toBe('activer le mod dans le menu du jeu');
    expect(gestesApresPose({ a_la_main: ['Activer le mod dans le menu du jeu'], avertissements: [a] })).toEqual(['Activer le mod dans le menu du jeu']);
    expect(gestesApresPose({ a_la_main: ['activer le mod dans le menu du jeu.'], avertissements: [a] })).toEqual(['activer le mod dans le menu du jeu.']);
    // Un autre geste reste dit.
    expect(gestesApresPose({ a_la_main: ['Cocher le mod dans Fluffy'], avertissements: [a] })).toHaveLength(2);
  });
});

describe('lot 1.77 : un outil lancé pendant la pose (BodySlide) est dit avant le oui', () => {
  const construction = { outil: 'BodySlide and Outfit Studio', duree_max_s: 600, copies_octets: 12 * 1024 * 1024 };

  it('l’accord dit la fenêtre, la durée maximale et la place des copies, même quand l’outil est déjà annoncé', () => {
    const t = texteAccordOutils('Tenue', { outils: [], avertissements: [], a_la_main: [], construction }, new Set(), false)!;
    expect(t).toContain('une fenêtre « BodySlide and Outfit Studio » va s’ouvrir quelques instants sur l’écran du PC ; n’y touche pas');
    expect(t).toContain('au bout de 10 min');
    expect(t).toContain('12 Mo');
    expect(t).toContain('Rien n’est encore téléchargé sur ton PC.');
    expect(ligneConstruction({ ...construction, duree_max_s: 45, copies_octets: null })).toContain('au bout de 45 s');
    expect(ligneConstruction({ ...construction, copies_octets: null })).not.toMatch(/null|NaN|undefined/);
  });

  it('déjà dit dans ce parcours (un pack) : pas redemandé', () => {
    const dites = new Set([ideeConstruction(construction)]);
    expect(texteAccordOutils('Tenue 2', { outils: [], avertissements: [], a_la_main: [], construction }, new Set(), false, dites)).toBeNull();
  });

  it('sans outil à lancer, rien de nouveau : pas de question', () => {
    expect(texteAccordOutils('Tenue', { outils: [], avertissements: [], a_la_main: [], construction: null }, new Set(), false)).toBeNull();
  });
});
