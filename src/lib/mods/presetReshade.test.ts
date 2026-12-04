// 🎨 M3c (04/12) : un PRESET ReShade « prêt » à l'écran (contrat 1.63 lots 3 et 3b) — fonctions pures, sur le registre
// RÉEL (reshade de D5a, extrait du lot 3b) et le plan RÉEL « Sharp and Colorful » (Skyrim SE 102004/447467). Jamais un
// nom technique hors des textes servis par Firehouse.
import { describe, expect, it } from 'vitest';
import registreD5a from '../../../src-tauri/fixtures/nexus163/registre-d5a-reshade.json';
import extrait3b from '../../../src-tauri/fixtures/nexus163/registre-3b-extrait.json';
import planSharp from '../../../src-tauri/fixtures/nexus163/plan-skyrimse-102004-447467-pret-3b.json';
import type { AvertissementModPc, ModInstalle, OutilModPc } from '$lib/api';
import { avertissementsOutils, ideeAvertissement, LIGNE_PRESET, ligneOutil, motifOutilUtilise, texteAccordOutils } from './modsNexus';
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

describe('l’accord d’un preset prêt', () => {
  it('ReShade et chaque paquet sont annoncés avec leur taille et leur place, chaque avertissement une fois', () => {
    const outils = CLES.map((c) => outilVu(c));
    const t = texteAccordOutils('Sharp and Colorful', { outils, avertissements: AV_PLAN, a_la_main: [], reglages: 1, preset: true }, new Set(), false)!;
    for (const o of outils) expect(t).toContain(ligneOutil(o));
    expect(t).toContain('ReShade, ajouté d’office (3,7 Mo, 8,7 Mo sur le disque)');
    expect(t).toContain('SweetFX by CeeJay.dk');
    // L'antivirus de ReShade et le fichier déposé du plan : une idée ; l'anti-triche de l'outil et celui du plan : une.
    expect(t.split('antivirus').length - 1).toBe(1);
    expect(t.split('anti-triche').length - 1).toBe(1);
    expect(t).toContain(LIGNE_PRESET);
    expect(t).not.toContain('active lui-même le réglage');
    expect(t).toContain('Rien n’est encore téléchargé sur ton PC.');
    // Pas de nom technique hors des textes servis (« dxgi.dll » n'apparaît que dans la phrase de Firehouse).
    for (const mot of ['PresetPath', 'ReShade.ini', 'reshade_fx', 'EffectSearchPaths', 'api']) expect(t).not.toContain(mot);
    expect(t.split('dxgi').length - 1).toBe(1);
  });

  it('les idées : l’anti-triche est une seule idée, quel que soit son texte', () => {
    expect(ideeAvertissement({ sorte: 'anti_triche', quand: 'lancement', texte: 'A.' })).toBe(ideeAvertissement({ sorte: 'anti_triche', quand: 'installation', texte: 'B.' }));
    const l = avertissementsOutils([outilVu('reshade')], AV_PLAN);
    expect(l).toHaveLength(2);
    expect(l[0]).toContain('antivirus');
    expect(l[1]).toContain('anti-triche');
  });

  it('un second preset, ReShade déjà là : pas de nouvelle question (rien de nouveau)', () => {
    const outils = ['reshade', 'reshade_shaders'].map((c) => outilVu(c, 'deja_pose'));
    expect(texteAccordOutils('Ubermut', { outils, avertissements: AV_PLAN, a_la_main: [], reglages: 1, preset: true }, new Set(), false, new Set(['antivirus', 'anti_triche']))).toBeNull();
  });
});

const manifeste = (x: Partial<ModInstalle>): ModInstalle => ({ cle: '0', mod_nom: 'M', fichier: '', pose_le: '', etat: 'installe', fichiers: [], ...x });
const outilPose = (cle: string, nom: string, requiert: string[] = []) => manifeste({ cle: `o-${cle}`, mod_nom: nom, domaine: 'skyrimspecialedition', outil: { cle, nom, version: '', revision: 'r', requiert } });
const SHADERS = outilPose('reshade_shaders', 'Effets standards de ReShade');
const SWEET = outilPose('reshade_fx_sweetfx', 'SweetFX by CeeJay.dk', ['reshade_shaders']);
const ASTRAY = outilPose('reshade_fx_astrayfx', 'AstrayFX', ['reshade_shaders']);
const RESHADE = outilPose('reshade', 'ReShade');
const PRESET = manifeste({ cle: 'p', mod_nom: 'Sharp and Colorful', domaine: 'skyrimspecialedition', mod_id: 102004, file_id: 447467, outils_requis: CLES });

describe('les outils d’un preset dans « Mes mods »', () => {
  it('les effets standards sont requis par les paquets : leur retrait attend celui des paquets', () => {
    const poses = [RESHADE, SHADERS, SWEET, ASTRAY];
    expect(outilsQuiExigent(poses, 'reshade_shaders')).toBe(2);
    expect(outilsQuiExigent(poses, 'reshade')).toBe(0);
    // Le preset retiré : ReShade et les paquets sont libres, pas encore les effets standards.
    expect(outilsLibres(poses, CLES).map((m) => m.outil!.cle)).toEqual(['reshade', 'reshade_fx_sweetfx', 'reshade_fx_astrayfx']);
    expect(outilsLibres([SHADERS], CLES).map((m) => m.outil!.cle)).toEqual(['reshade_shaders']);
  });

  it('la ligne d’un outil dit qui le retient encore, en mots simples', () => {
    const vus = modsPcVus([PRESET, RESHADE, SHADERS, SWEET], null, null);
    const shaders = vus.find((v) => v.pose?.outil?.cle === 'reshade_shaders')!;
    expect(shaders.utilisePar).toBe(2);
    expect(detailPc(shaders)).toBe('🧰 Outil · utilisé par 1 mod — Cet outil sert encore à 1 mod de ce jeu : retire-le d’abord.');
    const seul = modsPcVus([SHADERS, SWEET], null, null).find((v) => v.pose?.outil?.cle === 'reshade_shaders')!;
    expect(seul.utilisePar).toBe(1);
    expect(detailPc(seul)).toBe('🧰 Outil · Cet outil sert encore à un autre outil de ce jeu : retire-le d’abord.');
    expect(motifOutilUtilise(0, 2)).toBe('Cet outil sert encore à 2 autres outils de ce jeu : retire-les d’abord.');
  });
});
