// 🎨 M3c (04/12) : un PRESET ReShade « prêt » à l'écran (contrat 1.63 lots 3 et 3b) — fonctions pures, sur le registre
// RÉEL (reshade de D5a, extrait du lot 3b) et le plan RÉEL « Sharp and Colorful » (Skyrim SE 102004/447467). Jamais un
// nom technique hors des textes servis par Firehouse.
import { describe, expect, it } from 'vitest';
import registreD5a from '../../../src-tauri/fixtures/nexus163/registre-d5a-reshade.json';
import extrait3b from '../../../src-tauri/fixtures/nexus163/registre-3b-extrait.json';
import planSharp from '../../../src-tauri/fixtures/nexus163/plan-skyrimse-102004-447467-pret-3b.json';
import type { AvertissementModPc, ModInstalle, OutilModPc, PreparationModPc } from '$lib/api';
import {
  avertissementsOutils,
  IDEE_PRESET,
  ideeAvertissement,
  LIGNE_PRESET,
  lignesOutils,
  motifOutilUtilise,
  outilsARetirerEnsemble,
  questionRetraitOutils,
  texteAccordNexus,
  texteAccordOutils,
  texteMiseAJourOutil,
} from './modsNexus';
import { detailPc, modsPcVus, outilsLibres, outilsQuiExigent } from './modsPc';

interface OutilRegistre {
  cle: string;
  nom: string;
  role: string;
  version: string | null;
  revision: string;
  fichier: { taille_octets: number };
  place_disque_octets: number;
  duree_estimee_min: { min: number; max: number };
  avertissements: AvertissementModPc[];
}

const REGISTRE: OutilRegistre[] = [registreD5a.outils[0] as OutilRegistre, ...(extrait3b as OutilRegistre[])];

/** L'outil du registre réel, tel que le cœur le rend à l'écran (`OutilVu::de`). */
function outilVu(cle: string, etat: OutilModPc['etat'] = 'a_poser'): OutilModPc {
  const o = REGISTRE.find((x) => x.cle === cle)!;
  return {
    cle: o.cle,
    nom: o.nom,
    role: o.role,
    version: o.version ?? '',
    revision: o.revision,
    taille: o.fichier.taille_octets,
    place: o.place_disque_octets,
    duree_min: o.duree_estimee_min.min,
    duree_max: o.duree_estimee_min.max,
    avertissements: o.avertissements,
    etat,
    version_posee: etat === 'a_poser' ? null : '6.8.0',
  };
}

const CLES = ['reshade', 'reshade_shaders', 'reshade_fx_sweetfx', 'reshade_fx_astrayfx'];
const AV_PLAN = planSharp.avertissements as AvertissementModPc[];


/** La préparation (premier accord) de « Sharp and Colorful » telle que le cœur la rend avec le plan prêt réel. */
function preparation(x: Partial<PreparationModPc> = {}): PreparationModPc {
  return {
    fichier: { file_id: 447467, nom: 'Sharp and Colorful', version: '1.0', taille: 1356 },
    prerequis: [],
    autres_prerequis: [],
    a_confirmer: false,
    sauvegardes: null,
    version_exe: null,
    outils: CLES.map((c) => outilVu(c)),
    avertissements: AV_PLAN,
    a_la_main: [],
    gestionnaire: 'frogtend',
    preset: true,
    outils_connus: true,
    place_mod: 1356,
    ...x,
  };
}

describe('un seul oui pour un preset', () => {
  it('le premier accord annonce ReShade, les effets et les paquets regroupés, en tout, la place, l’anti-triche et le preset', () => {
    const t = texteAccordNexus('Sharp and Colorful', preparation(), 'Frogtend garde de côté ce qu’il remplace.');
    expect(t).toContain('🧰 ReShade, ajouté d’office (3,7 Mo, 8,7 Mo sur le disque)');
    expect(t).toContain('🧰 Effets standards de ReShade, ajouté d’office');
    expect(t).toContain('🎨 Effets d’image pour ce preset (2 paquets, 463,9 Ko, 611,4 Ko sur le disque), ajoutés d’office.');
    expect(t).toMatch(/En tout : .+, préparé par Firehouse puis téléchargé\./);
    expect(t).toMatch(/Place prise sur le disque : .+ \(le mod et ses outils\)\./);
    expect(t.split('anti-triche').length - 1).toBe(1);
    expect(t.split('antivirus').length - 1).toBe(1);
    expect(t).toContain(LIGNE_PRESET);
    // Jamais le nom ni le rôle anglais d'un paquet, jamais un nom technique hors des textes servis.
    for (const mot of ['SweetFX', 'AstrayFX', 'shader collection', 'strayed', 'reshade_fx', 'PresetPath', 'ReShade.ini']) expect(t).not.toContain(mot);
  });

  it('des outils encore inconnus : pas de « En tout » ; ReShade déjà là : la ligne du preset quand même', () => {
    const inconnus = texteAccordNexus('Sharp and Colorful', preparation({ outils: [], outils_connus: false, place_mod: null }), 'G.');
    expect(inconnus).not.toContain('En tout');
    expect(inconnus).toContain('La place prise dans le jeu sera connue');
    expect(inconnus).toContain(LIGNE_PRESET);
    const deja = texteAccordNexus('Ubermut', preparation({ outils: ['reshade', 'reshade_shaders'].map((c) => outilVu(c, 'deja_pose')) }), 'G.');
    expect(deja).toContain('🧰 ReShade, déjà là.');
    expect(deja).toContain(LIGNE_PRESET);
  });

  it('la seconde question ne vient que pour un outil vraiment nouveau, sans redire le preset', () => {
    const outils = CLES.map((c) => outilVu(c));
    const dites = new Set(['antivirus', 'anti_triche', IDEE_PRESET]);
    // Tout annoncé au premier accord : aucune question.
    expect(texteAccordOutils('Sharp and Colorful', { outils, avertissements: AV_PLAN, a_la_main: [], reglages: 1, preset: true }, new Set(CLES), false, dites)).toBeNull();
    // Un paquet nouveau : la question, groupée en français, sans redire le preset.
    const t = texteAccordOutils('Sharp and Colorful', { outils, avertissements: AV_PLAN, a_la_main: [], reglages: 1, preset: true }, new Set(['reshade', 'reshade_shaders', 'reshade_fx_sweetfx']), false, dites)!;
    expect(t).toContain('🎨 Effets d’image pour ce preset (1 paquet, 345,5 Ko, 305,5 Ko sur le disque), ajouté d’office.');
    expect(t).not.toContain(LIGNE_PRESET);
    expect(t).not.toContain('AstrayFX');
    // Pas encore dit : le preset l'est dans la question.
    expect(texteAccordOutils('X', { outils, avertissements: AV_PLAN, a_la_main: [], reglages: 1, preset: true }, new Set(), false)).toContain(LIGNE_PRESET);
  });

  it('les paquets : une ligne française, jamais leur nom anglais (mise à jour comprise)', () => {
    expect(lignesOutils(['reshade_fx_sweetfx', 'reshade_fx_astrayfx'].map((c) => outilVu(c, 'deja_pose')))).toEqual(['🎨 Effets d’image pour ce preset, déjà là.']);
    const maj = texteMiseAJourOutil(outilVu('reshade_fx_sweetfx', 'mise_a_jour'));
    expect(maj).toContain('Effets d’image pour presets');
    expect(maj).not.toContain('SweetFX');
  });

  it('les idées : l’anti-triche est une seule idée, quel que soit son texte', () => {
    expect(ideeAvertissement({ sorte: 'anti_triche', quand: 'lancement', texte: 'A.' })).toBe(ideeAvertissement({ sorte: 'anti_triche', quand: 'installation', texte: 'B.' }));
    const l = avertissementsOutils([outilVu('reshade')], AV_PLAN);
    expect(l).toHaveLength(2);
    expect(l[0]).toContain('antivirus');
    expect(l[1]).toContain('anti-triche');
  });
});

const manifeste = (x: Partial<ModInstalle>): ModInstalle => ({ cle: '0', mod_nom: 'M', fichier: '', pose_le: '', etat: 'installe', fichiers: [], ...x });
const outilPose = (cle: string, nom: string, requiert: string[] = []) => manifeste({ cle: `o-${cle}`, mod_nom: nom, domaine: 'skyrimspecialedition', outil: { cle, nom, version: '', revision: 'r', requiert } });
const SHADERS = outilPose('reshade_shaders', 'Effets standards de ReShade');
const SWEET = outilPose('reshade_fx_sweetfx', 'SweetFX by CeeJay.dk', ['reshade_shaders']);
const ASTRAY = outilPose('reshade_fx_astrayfx', 'AstrayFX', ['reshade_shaders', 'reshade_fx_sweetfx']);
const RESHADE = outilPose('reshade', 'ReShade');
const PRESET = manifeste({ cle: 'p', mod_nom: 'Sharp and Colorful', domaine: 'skyrimspecialedition', mod_id: 102004, file_id: 447467, outils_requis: CLES });

describe('le retrait des outils d’un preset', () => {
  it('UNE question pour ReShade et ses effets, retirés dans l’ordre des dépendants', () => {
    const lot = outilsARetirerEnsemble([RESHADE, SHADERS, SWEET, ASTRAY], CLES);
    // AstrayFX requiert SweetFX (dépendance entre paquets) : il part avant lui ; les effets standards, puis ReShade.
    const ordre = lot.map((m) => m.outil!.cle);
    expect(ordre.indexOf('reshade_fx_astrayfx')).toBeLessThan(ordre.indexOf('reshade_fx_sweetfx'));
    expect(ordre.indexOf('reshade_fx_sweetfx')).toBeLessThan(ordre.indexOf('reshade_shaders'));
    expect(ordre).toHaveLength(4);
    const q = questionRetraitOutils(lot);
    expect(q.titre).toBe('🧰 Retirer aussi « ReShade » et ses effets d’image (4 outils) ?');
    expect(q.message).not.toContain('SweetFX');
  });

  it('jamais d’effets orphelins : un outil requis par un outil gardé reste, un mod qui l’exige le garde', () => {
    // Le preset encore posé : rien ne part.
    expect(outilsARetirerEnsemble([PRESET, RESHADE, SHADERS, SWEET], CLES)).toEqual([]);
    // Un paquet hors de ce preset (gardé) requiert les effets standards : ils restent, le reste part.
    const autre = outilPose('reshade_fx_quint', 'qUINT', ['reshade_shaders']);
    expect(outilsARetirerEnsemble([RESHADE, SHADERS, SWEET, autre], CLES).map((m) => m.outil!.cle)).toEqual(['reshade', 'reshade_fx_sweetfx']);
    // Un seul outil : la question d'avant.
    expect(questionRetraitOutils([RESHADE]).titre).toBe('🧰 Retirer aussi « ReShade » ?');
    expect(questionRetraitOutils([SWEET]).titre).toBe('🧰 Retirer aussi « Effets d’image pour presets » ?');
  });

  it('la ligne d’un outil nomme ce qui le retient : « N mods et M outils »', () => {
    const poses = [PRESET, RESHADE, SHADERS, SWEET];
    expect(outilsQuiExigent(poses, 'reshade_shaders')).toBe(1);
    expect(outilsLibres([RESHADE, SHADERS, SWEET], CLES).map((m) => m.outil!.cle)).toEqual(['reshade', 'reshade_fx_sweetfx']);
    const vus = modsPcVus(poses, null, null);
    const shaders = vus.find((v) => v.pose?.outil?.cle === 'reshade_shaders')!;
    expect(shaders.utilisePar).toBe(2);
    expect(detailPc(shaders)).toBe('🧰 Outil · utilisé par 1 mod — Cet outil sert encore à 1 mod et 1 outil de ce jeu (« Effets d’image pour presets ») : retire-les d’abord.');
    const seul = modsPcVus([SHADERS, SWEET], null, null).find((v) => v.pose?.outil?.cle === 'reshade_shaders')!;
    expect(detailPc(seul)).toBe('🧰 Outil · Cet outil sert encore à « Effets d’image pour presets » : retire-le d’abord.');
    // Un paquet posé est montré en français dans « Mes mods ».
    expect(modsPcVus([SWEET], null, null)[0].nom).toBe('Effets d’image pour presets');
    expect(motifOutilUtilise(0, ['A', 'B'])).toBe('Cet outil sert encore à 2 autres outils de ce jeu (« A », « B ») : retire-les d’abord.');
    expect(motifOutilUtilise(2)).toBe('Cet outil sert encore à 2 mods de ce jeu : retire-les d’abord.');
  });
});
