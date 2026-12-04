// 🧰 M3b (04/12) : Fluffy Mod Manager et `deposer_archive` à l'écran (contrat 1.63, lot 2) — fonctions pures, sur les
// exemples RÉELS D4a (entrée fluffy du registre), D4c (plan sous Fluffy) et le plan a_obtenir complet. Jamais un nom de
// fichier technique hors des textes servis par Firehouse.
import { describe, expect, it, vi } from 'vitest';
import fluffyD4a from '../../../src-tauri/fixtures/nexus163/outil-fluffy-d4a.json';
import planD4c from '../../../src-tauri/fixtures/nexus163/plan-re4-3169-17791-fluffy-d4c.json';
import aObtenir from '../../../src-tauri/fixtures/nexus163/plan-re4-5138-19410-a-obtenir.json';
import type { ModInstalle, OutilModPc, OutilPcVu, OutilsPcEtat, PreparationModPc } from '$lib/api';

vi.mock('$lib/api', async (orig) => ({ ...(await orig<typeof import('$lib/api')>()), api: {} }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ choisir: vi.fn(), confirmer: vi.fn(), informer: vi.fn(), toast: vi.fn() }));
vi.mock('$lib/etat.svelte', () => ({ reglerPc: vi.fn(), etat: { pc: {} } }));
vi.mock('$lib/reglages/choixDossier', () => ({ demanderUnDossier: vi.fn() }));

const { avertissementsOutils, bilanPose, questionRetraitConfie, texteAccordNexus, texteAccordOutils, texteGesteRetraitConfie, texteGestes, texteRetraitConfie, LIGNE_GARDE_FLUFFY } = await import('./modsNexus');
const { detailPc, modsPcVus } = await import('./modsPc');
const { detailOutilPc, motifDossierFige, outilPcRetirable } = await import('./outilsPc');

/** Fluffy (D4a) tel que le cœur le rend à l'écran (`OutilVu::de`). */
function fluffyVu(etat: OutilModPc['etat'] = 'a_poser'): OutilModPc {
  const o = fluffyD4a;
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
    version_posee: null,
  };
}

const GESTE = planD4c.a_la_main[0].geste_court;

/** L'accord d'un mod sous Fluffy (D4c lu dès son état prêt : Fluffy, ses avertissements, son geste). */
function prepFluffy(): PreparationModPc {
  return {
    fichier: { file_id: 17791, nom: 'Skip Intro Movies', version: '1.0', taille: 400_000 },
    prerequis: [],
    autres_prerequis: [],
    a_confirmer: false,
    sauvegardes: null,
    version_exe: null,
    avertissement_pose: 'Les mods de ce jeu passent par Fluffy : Frogtend les y dépose, puis il faut les activer dans Fluffy.',
    outils: [fluffyVu()],
    avertissements: planD4c.avertissements,
    a_la_main: [GESTE],
    gestionnaire: 'fluffy',
  };
}

describe('l’accord unique d’un mod confié à Fluffy', () => {
  it('dit Fluffy, ses avertissements une fois par idée, le geste AVANT le oui et ce que Frogtend ne touche pas', () => {
    const t = texteAccordNexus('Skip Intro Movies', prepFluffy(), 'GARDE DE CÔTÉ');
    expect(t).toContain('🧰 Fluffy Mod Manager, ajouté d’office');
    expect(t).toContain("Fluffy peut demander les droits d'administrateur quand on l'ouvre.");
    // Le même texte servi par l'outil ET par le plan : dit une fois ; le 3e avertissement de D4c (même sorte, autre
    // texte) est dit aussi.
    expect(t.match(/vérification des fichiers du jeu par la boutique/g)?.length).toBe(1);
    expect(t.match(/droits d'administrateur/g)?.length).toBe(1);
    expect(t).toContain('Avant une mise à jour du jeu, désactive tous ses mods dans Fluffy, puis réactive-les après');
    expect(t).toContain(`✋ Après l’installation, il restera un geste à faire toi-même : ${GESTE}`);
    expect(t).toContain('« posé, à activer »');
    expect(t).toContain(LIGNE_GARDE_FLUFFY);
    expect(t).not.toContain('GARDE DE CÔTÉ');
    // Au canapé : à la souris, sur l'écran du PC.
    expect(texteAccordNexus('Skip Intro Movies', prepFluffy(), 'G', true)).toContain('à faire toi-même, à la souris, sur l’écran du PC');
  });

  it('un geste déjà dit ne rouvre pas de question ; un nouveau geste, si', async () => {
    const plan = { outils: [fluffyVu()], avertissements: planD4c.avertissements, a_la_main: [GESTE], reglages: 0 };
    const annonces = new Set(['fluffy']);
    // Ce que l'accord du mod a déjà dit (ses idées, comme le parcours les note).
    const { ideesDites } = await import('./modsNexus');
    const dites = new Set(ideesDites([fluffyVu()], planD4c.avertissements));
    expect(texteAccordOutils('X', plan, annonces, false, dites, new Set([GESTE]))).toBeNull();
    const t = texteAccordOutils('X', plan, annonces, true, dites, new Set());
    expect(t).toContain(GESTE);
    expect(t).toContain('à la souris, sur l’écran du PC');
  });

  it('l’idée d’un avertissement : antivirus et fichier déposé ensemble ; sinon la sorte et son texte nettoyé', async () => {
    const { ideeAvertissement } = await import('./modsNexus');
    expect(ideeAvertissement({ sorte: 'dll_deposee', quand: '', texte: 'A' })).toBe(ideeAvertissement({ sorte: 'antivirus', quand: '', texte: 'B' }));
    expect(ideeAvertissement({ sorte: 'administrateur', quand: '', texte: 'Fluffy peut  demander l’accord.' })).toBe(
      ideeAvertissement({ sorte: 'administrateur', quand: '', texte: "fluffy peut demander l'accord" }),
    );
    expect(ideeAvertissement(planD4c.avertissements[1])).not.toBe(ideeAvertissement(planD4c.avertissements[2]));
    expect(ideeAvertissement({ sorte: 'place', quand: '', texte: '' })).toBe('place');
  });

  it('les avertissements de Fluffy sont typés (administrateur au lancement, vérification à l’installation)', () => {
    const l = avertissementsOutils([fluffyVu()], []);
    expect(l).toHaveLength(2);
    expect(texteGestes([], false)).toEqual([]);
  });

  it('le plan a_obtenir complet porte ses avertissements attendus et aucun geste', () => {
    expect(aObtenir.avertissements).toHaveLength(1);
    expect(aObtenir.a_la_main).toEqual([]);
  });
});

describe('après la pose : « ✋ posé, à activer »', () => {
  it('jamais « installé » ; déposé chez Fluffy, rien changé au jeu ; au canapé, à la souris', () => {
    const b = bilanPose('Skip Intro Movies', { ajoutes: 1, remplaces: 0 }, null, [GESTE], true, true);
    expect(b).toContain('✋ posé, à activer');
    expect(b).toContain('déposé chez Fluffy Mod Manager, rien n’a été changé dans le jeu');
    expect(b).toContain(`À faire à la souris, sur l’écran du PC : ${GESTE}`);
    expect(b).not.toContain('installé');
    expect(bilanPose('X', { ajoutes: 1, remplaces: 0 }, null, [GESTE])).not.toContain('à la souris');
  });
});

/** Un mod confié à Fluffy, tel que le cœur le rend (`mods_installes`). */
function confie(indice = false): ModInstalle {
  return {
    cle: 'a1b2c3d4e5f60718',
    mod_nom: 'Skip Intro Movies',
    fichier: 'Skip Intro Movies',
    pose_le: '2026-12-04T10:00:00+01:00',
    etat: 'installe',
    fichiers: [],
    domaine: 'residentevil42023',
    mod_id: 3169,
    file_id: 17791,
    outils_requis: ['fluffy'],
    a_activer: [GESTE],
    archive_deposee: { outil: 'fluffy', dossier_outil: 'X:/outils/fluffy', racine: 'Games/RE4R', chemin: 'Games/RE4R/Mods/a.zip', nom: 'a.zip', sha256: '0'.repeat(64) },
    indice_actif: indice,
  };
}

/** Fluffy installé pour tout le PC, montré avec les outils du jeu. */
function fluffyPose(utilise: number): ModInstalle {
  return {
    cle: 'f1f2f3f4f5f6f7f8',
    mod_nom: 'Fluffy Mod Manager',
    fichier: 'Fluffy.zip',
    pose_le: '2026-12-04T10:00:00+01:00',
    etat: 'installe',
    fichiers: [],
    outil: { cle: 'fluffy', nom: 'Fluffy Mod Manager', version: '3.020', revision: '216c0d7b4356', portee: 'pc' },
    utilise_par_pc: utilise,
  };
}

describe('« Mes mods » : un mod confié et Fluffy', () => {
  it('un mod confié dit le geste (et l’indice de Fluffy, jamais une preuve), jamais un nom de fichier', () => {
    const [l] = modsPcVus([confie()], [], null);
    expect(detailPc(l)).toBe(`✋ Confié à Fluffy, à activer : ${GESTE} · Avant une mise à jour du jeu : désactive ses mods dans Fluffy`);
    const [l2] = modsPcVus([confie(true)], [], null);
    expect(detailPc(l2)).toBe('✅ Confié à Fluffy, activé dans Fluffy (indice) · Avant une mise à jour du jeu : désactive ses mods dans Fluffy');
    expect(detailPc(l2)).not.toContain('a.zip');
  });

  it('Fluffy compte les mods qui lui sont confiés dans TOUS les jeux (dit par le cœur)', () => {
    const l = modsPcVus([confie(), fluffyPose(3)], [], null);
    const f = l.find((x) => x.sorte === 'outil')!;
    expect(f.utilisePar).toBe(3);
    expect(detailPc(f)).toContain('Outil pour tout le PC · 3 mods lui sont confiés (tous jeux)');
    const libre = modsPcVus([fluffyPose(0)], [], null)[0];
    expect(detailPc(libre)).toBe('🧰 Outil pour tout le PC · plus aucun mod ne lui est confié');
  });
});

describe('les textes du retrait d’un mod confié', () => {
  it('le geste d’abord (au canapé : à la souris), puis la question exacte', () => {
    const g = texteGesteRetraitConfie('Skip Intro Movies', true, true);
    expect(g).toContain('désactive « Skip Intro Movies » dans Fluffy');
    expect(g).toContain('à la souris, sur l’écran du PC');
    expect(g).toContain('Fluffy semble encore l’avoir activé');
    expect(texteGesteRetraitConfie('X', false, false)).not.toContain('semble');
    const q = questionRetraitConfie('Skip Intro Movies');
    expect(q.titre).toBe('✋ As-tu désactivé « Skip Intro Movies » dans Fluffy ?');
    expect(q.message.startsWith('Sinon le jeu garde des fichiers modifiés.')).toBe(true);
  });

  it('une archive changée est gardée et dite ; absente, dite aussi', () => {
    expect(texteRetraitConfie('X', { archive_changee: true })).toContain('gardée telle quelle');
    expect(texteRetraitConfie('X', { archive_absente: true })).toContain('n’était déjà plus');
    expect(texteRetraitConfie('X', {})).toContain('n’est plus chez Fluffy');
  });
});

describe('les outils installés pour tout le PC (Réglages ▸ Emplacements)', () => {
  const o = (x: Partial<OutilPcVu> = {}): OutilPcVu => ({ cle: 'fluffy', manifeste: 'f1', nom: 'Fluffy Mod Manager', version: '3.020', pose_le: '', utilise_par: 0, ailleurs: false, interrompu: false, ...x });

  it('se retire seulement quand plus aucun mod ne lui est confié, dans son dossier actuel', () => {
    expect(outilPcRetirable(o())).toBe(true);
    expect(outilPcRetirable(o({ utilise_par: 1 }))).toBe(false);
    expect(outilPcRetirable(o({ ailleurs: true }))).toBe(false);
    expect(outilPcRetirable(o({ interrompu: true }))).toBe(true);
    expect(detailOutilPc(o({ interrompu: true }))).toContain('« Retirer » remet son dossier comme avant');
    expect(detailOutilPc(o({ utilise_par: 2 }))).toBe('version 3.020 · 2 mods lui sont confiés : il ne se retire qu’après eux.');
    expect(detailOutilPc(o())).toBe('version 3.020 · plus aucun mod ne lui est confié.');
    expect(detailOutilPc(o({ ailleurs: true }))).toContain('ancien dossier');
    expect(detailOutilPc({ ...o({ modifie: true }), nom: 'Fluffy Mod Manager' })).toContain('« Fluffy Mod Manager » s’est mis à jour tout seul');
    expect(detailOutilPc(o({ registre_abime: true }))).toContain('registre des mods confiés est abîmé');
  });

  it('le dossier ne change pas tant qu’un outil y est installé', () => {
    expect(motifDossierFige(null)).toBeNull();
    expect(motifDossierFige({ outils: [] })).toBeNull();
    expect(motifDossierFige({ outils: [o()] })).toBe('« Fluffy Mod Manager » est installé dans ce dossier : retire-le d’abord pour changer de dossier.');
    expect(motifDossierFige({ outils: [o({ ailleurs: true })] })).toBeNull();
  });
});

describe('le dossier des outils de mods au canapé', () => {
  it('à la manette : le dossier proposé ou celui choisi, un autre au bureau ; figé tant qu’un outil y est installé', async () => {
    const fen = await import('$lib/dialogues/fenetres.svelte');
    const etat = await import('$lib/etat.svelte');
    const { choisirDossierOutilsModsAuCanape } = await import('./outilsPc');
    const e: OutilsPcEtat = { dossier: 'E:/Outils', propose: 'C:/Donnees/outils-mods', regle: true, refus: null, outils: [] };
    vi.mocked(fen.choisir).mockResolvedValueOnce('C:/Donnees/outils-mods');
    expect(await choisirDossierOutilsModsAuCanape(e)).toBe('C:/Donnees/outils-mods');
    const options = vi.mocked(fen.choisir).mock.calls[0][1] as { valeur: string }[];
    expect(options.map((o) => o.valeur)).toEqual(['C:/Donnees/outils-mods', 'E:/Outils', '']);
    // Revenir au dossier proposé : le réglage est vidé (le cœur reprend le dossier proposé).
    expect(vi.mocked(etat.reglerPc)).toHaveBeenCalledWith('dossierOutilsMods', '');
    // « Plus tard, au bureau » : rien ne change.
    vi.mocked(etat.reglerPc).mockClear();
    vi.mocked(fen.choisir).mockResolvedValueOnce('');
    expect(await choisirDossierOutilsModsAuCanape(e)).toBeNull();
    expect(vi.mocked(etat.reglerPc)).not.toHaveBeenCalled();
    // Un outil installé dans ce dossier : dit, rien n'est proposé.
    vi.mocked(fen.choisir).mockClear();
    const fige = { ...e, outils: [{ cle: 'fluffy', manifeste: 'f', nom: 'Fluffy Mod Manager', version: '', pose_le: '', utilise_par: 0, ailleurs: false, interrompu: false }] };
    expect(await choisirDossierOutilsModsAuCanape(fige)).toBeNull();
    expect(vi.mocked(fen.choisir)).not.toHaveBeenCalled();
    expect(vi.mocked(fen.informer)).toHaveBeenCalled();
  });
});
