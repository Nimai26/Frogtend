// 📦 M4a : les textes et l'ordre d'un PACK (contrat 1.64), sur le plan RÉEL de Skyrim SE (Firehouse 4.49.0, 04/12) —
// pret, a_choisir, refuse, a_obtenir et un outil — et les packs réels de la liste.
import { describe, expect, it, vi } from 'vitest';
import type { ElementPlanPackPc, OutilModPc, PackModsPc, PlanPackPc } from '$lib/api';
import planReel from '../../../src-tauri/fixtures/nexus164/pack-1-plan-200.json';
import packsReels from '../../../src-tauri/fixtures/nexus164/packs-200.json';
import pack1 from '../../../src-tauri/fixtures/nexus164/pack-1-200.json';
import skyrimEpic from '../../../src-tauri/fixtures/nexus171/skyrim-epic-packs-200.json';

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${Math.round(o / 1024)} Ko`,
  adresseVignetteMod: (d: string, m: number, e: string, l: number) => `http://vignette.localhost/${d}/${m}/${e}?largeur=${l}`,
}));

import {
  accordCourtPack,
  carteConseille,
  optionsPresets,
  TEXTE_ARRET_APRES_POSE,
  TEXTE_ARRET_AVANT_POSE,
  auteurDit,
  conflitsNouveaux,
  elementsSautes,
  indexRecherchePacks,
  lignePack,
  lignesPacks,
  ligneVersion,
  nomProposeSelection,
  ordreDePose,
  packPoseDesMods,
  pourquoiVidePacks,
  texteAccordPack,
  texteBilanPack,
  texteRienAInstaller,
  texteSelectionGardee,
} from './packs';

/** Le pack réel tel que le cœur le rend (`a_moi` en plus). */
const packVu = (p: Record<string, unknown>, a_moi: boolean) => ({ ...p, a_moi }) as unknown as PackModsPc;

const outil = (cle: string, etat: OutilModPc['etat'], x: Partial<OutilModPc> = {}): OutilModPc => ({
  cle,
  nom: cle === 'reshade' ? 'ReShade' : cle === 'reshade_shaders' ? 'Effets standards' : cle,
  role: '',
  version: '6.8.0',
  revision: 'r1',
  taille: 1024 * 100,
  place: 1024 * 200,
  duree_min: 1,
  duree_max: 2,
  avertissements: [],
  etat,
  version_posee: null,
  ...x,
});

/** Le plan réel, complété comme le cœur le complète (`deja_pose`, choix et fichier épinglé lus dans le pack). */
function planVu(x: Partial<PlanPackPc> = {}, deja: number[] = []): PlanPackPc {
  const r = planReel as unknown as Record<string, unknown> & { elements: Record<string, unknown>[] };
  const elements = r.elements.map((e) => ({
    index: e.index,
    sorte: e.sorte,
    mod_id: e.mod_id ?? null,
    cle: e.cle ?? null,
    nom: e.nom,
    etat: e.etat,
    motif: e.motif ?? null,
    revision_plan: e.revision_plan ?? null,
    file_id_retenu: e.file_id_retenu ?? null,
    taille_octets: e.taille_octets ?? null,
    taille_decompressee: e.taille_decompressee ?? null,
    outils: e.outils ?? [],
    outils_attendus: [],
    avertissements: e.avertissements ?? [],
    a_la_main: [],
    prerequis: e.prerequis ?? [],
    compatibilite: null,
    deja_pose: deja.includes(e.index as number),
    choix: null,
    file_id_epingle: null,
  })) as unknown as ElementPlanPackPc[];
  return {
    pack: { ...(pack1.pack as unknown as PackModsPc), a_moi: true, elements: [] },
    pack_revision: r.pack_revision as string,
    elements,
    outils: [outil('reshade', 'a_poser'), outil('reshade_shaders', 'a_poser'), outil('reshade_fx_sweetfx', 'a_poser'), outil('reshade_fx_astrayfx', 'a_poser')],
    outils_inconnus: [],
    prerequis_ajoutes: [],
    prerequis_dans_le_pack: [],
    taille_totale_octets: r.taille_totale_octets as number,
    place_disque_octets: r.place_disque_octets as number,
    duree_min: 5,
    duree_max: 5,
    avertissements: r.avertissements as PlanPackPc['avertissements'],
    a_la_main: [],
    installable: true,
    version_pack: null,
    version_ici: '1.6.1170.0',
    version_reconnue: null,
    gestionnaire: 'frogtend',
    a_confirmer: false,
    sauvegardes: null,
    avertissement_pose: null,
    ...x,
  };
}

describe('la liste des packs', () => {
  it('⭐ Firehouse, puis les miens, puis ceux de la famille, avec leur auteur', () => {
    const conseille = packVu({ ...packsReels.packs[0], id: 'conseille', nom: '⭐ Conseillé par Firehouse', auteur: { sorte: 'firehouse' } }, false);
    const famille = packVu({ ...packsReels.packs[0], id: '9', auteur: { sorte: 'personne', username: 'flip', nom_affiche: 'Flip' } }, false);
    const l = lignesPacks([packVu(packsReels.packs[0], true), packVu(packsReels.packs[1], true), famille, conseille]);
    expect(l.map((x) => [x.pack.id, x.origine])).toEqual([
      ['conseille', 'firehouse'],
      ['2', 'miens'],
      ['1', 'miens'],
      ['9', 'famille'],
    ]);
    expect(auteurDit(conseille)).toBe('⭐ Conseillé par Firehouse');
    expect(auteurDit(packVu(packsReels.packs[0], true))).toBe('📦 À toi, partagé avec la famille');
    expect(auteurDit(packVu(packsReels.packs[1], true))).toBe('📦 À toi (privé)');
    expect(auteurDit(famille)).toBe('👪 Par Flip');
    // MS1 (n, Seb 13/12) : qui l'a fait et combien, UNE fois (sous-ligne), jamais en description repliée en plus.
    expect(l.every((x) => x.description === '')).toBe(true);
    expect(lignePack(l[2].pack)).toBe('📦 À toi (privé) · 5 éléments');
    // Le pack de Firehouse s'appelle « ⭐ Conseillé par Firehouse » : son auteur n'est pas redit.
    expect(lignePack({ ...conseille, nb_elements: 17 })).toBe('17 éléments');
    expect(lignePack({ ...conseille, nom: 'Conseillé par Firehouse (copie)', a_moi: true, auteur: { sorte: 'personne', username: 'seb' }, partage: 'prive', nb_elements: 17 })).toBe('📦 À toi (privé) · 17 éléments');
    expect(lignePack(famille)).toMatch(/^👪 Par Flip · /);
    // La recherche garde l'auteur, même quand la carte ne le redit pas.
    const idx = indexRecherchePacks(l);
    expect(idx[0].libelle).toContain('⭐ Conseillé par Firehouse ⭐ Conseillé par Firehouse');
    expect(idx[3].libelle).toContain('👪 Par Flip');
    // Une clé sûre dans un sélecteur, quel que soit l'identifiant servi.
    expect(lignesPacks([packVu({ ...packsReels.packs[0], id: 'a b"c' }, true)])[0].cle).toBe('pack-a_b_c');
  });

  it('une liste vide dit pourquoi, et le nom proposé tient en 80 caractères', () => {
    expect(pourquoiVidePacks('firehouse', '', 0)).toContain('ne conseille pas encore');
    expect(pourquoiVidePacks('miens', '', 0)).toContain('💾 Garder ma sélection comme pack');
    expect(pourquoiVidePacks('tout', 'xyz', 3)).toContain('recherche');
    expect(nomProposeSelection('The Elder Scrolls V: Skyrim Special Edition', new Date(2026, 11, 4))).toBe('Mes mods The Elder Scrolls V: Skyrim Special Edition 04/12/2026');
    const long = nomProposeSelection('x'.repeat(200), new Date(2026, 11, 4));
    expect(long.length).toBe(80);
    expect(long.endsWith(' 04/12/2026')).toBe(true);
    expect(texteSelectionGardee('Mes mods', 4, 0)).toContain('4 éléments, privé');
    expect(texteSelectionGardee('Mes mods', 1, 2)).toContain('2 mods ont été posés avant');
  });
});

describe('l’accord unique d’un pack (plan réel de Skyrim SE)', () => {
  it('dit tout en une fois : prêts, à préparer, à choisir une fois, sautés avec leur motif, outils regroupés, totaux', () => {
    const t = texteAccordPack(planVu(), 'Frogtend garde de côté ce qu’il remplace.');
    expect(t).toContain('✅ Prêt à installer : « Sharp and Colorful ReShade preset » (1 Ko)');
    expect(t).toContain('⬇ Préparé d’abord par Firehouse : « SkyUI » (2630 Ko)');
    expect(t).toContain('🧩 À choisir une fois : « Immersive Citizens - AI Overhaul »');
    expect(t).toContain('il sera gardé dans le pack');
    expect(t).toContain('• « Ubermut preset » : un seul preset par jeu (déjà l\'élément n° 1)');
    // Les outils : ReShade, ses effets standards, et les deux paquets d'effets regroupés en UNE ligne française.
    expect(t).toContain('🧰 ReShade, ajouté d’office');
    expect(t).toContain('🎨 Effets d’image pour ce preset (2 paquets');
    expect(t).not.toContain('reshade_fx_');
    // Les avertissements réunis : chaque idée une fois (fichier déposé = antivirus ; anti-triche).
    expect(t.match(/antivirus/g)?.length).toBe(1);
    expect(t.match(/anti-triche/g)?.length).toBe(1);
    expect(t).toContain('En tout : 6973 Ko préparé par Firehouse puis téléchargé, 16151 Ko sur le disque, environ 5 min.');
    expect(t.endsWith('Rien n’est encore téléchargé sur ton PC.')).toBe(true);
    // Le même accord au canapé : pas de jargon de clavier, rien de plus.
    expect(texteAccordPack(planVu(), 'g', true)).not.toContain('clic droit');
    expect(t).not.toContain('Frogtend ne sait pas encore installer');
  });

  it('Seb, 08/12 : jeu à anti-triche — le trainer fourni par le pack est dit refusé avant le oui (pas sans anti-triche, pas s’il est déjà là)', () => {
    const phrase = 'Ce jeu a un anti-triche (BattlEye) : les mods sont à réserver au jeu hors ligne.';
    const ligne = 'Le trainer de ce pack ne sera pas installé : ce jeu a un anti-triche.';
    const avecTrainer = (etat: OutilModPc['etat']) => planVu({ outils: [outil('reshade', 'a_poser'), outil('trainer_1', etat, { trainer: true })] });
    for (const canape of [false, true]) {
      const t = texteAccordPack(avecTrainer('a_poser'), 'g', canape, phrase);
      expect(t).toContain(`🛡 ${phrase}`);
      expect(t.match(new RegExp(ligne, 'g'))?.length).toBe(1);
      expect(texteAccordPack(avecTrainer('mise_a_jour'), 'g', canape, phrase)).toContain(ligne);
      expect(texteAccordPack(avecTrainer('deja_pose'), 'g', canape, phrase)).not.toContain(ligne);
      // Sans anti-triche : rien de dit (le trainer est posé) ; sans trainer : rien non plus.
      expect(texteAccordPack(avecTrainer('a_poser'), 'g', canape)).not.toContain(ligne);
      expect(texteAccordPack(planVu(), 'g', canape, phrase)).not.toContain(ligne);
    }
  });

  it('contrat 1.66 : pas de « ce pack a besoin de SKSE64 » (les éléments qui en dépendent sont refusés un par un, avec leur motif)', () => {
    for (const canape of [false, true]) {
      const t = texteAccordPack(planVu({ chargeurs_hors_frogtend: ['SKSE64'] }), 'g', canape);
      expect(t).not.toContain('Frogtend ne sait pas encore installer');
      expect(t).not.toContain('Ce pack a besoin de SKSE64');
    }
  });

  it('déjà là, version différente, ajoutés d’office, prérequis sans fichier, pack d’un autre, gestes à la main', () => {
    const plan = planVu(
      {
        version_pack: '1.6.640.0',
        pack: { ...(pack1.pack as unknown as PackModsPc), a_moi: false, elements: [] },
        prerequis_ajoutes: [
          { mod_id: 42731, nom: 'SKSE Helper', pour: [0], fichier: { file_id: 1, nom: 'SKSE Helper', version: null, taille: 2048 } },
          { mod_id: 86492, nom: 'Sans fichier', pour: [0], fichier: null },
        ],
        a_la_main: [{ geste_court: 'Active le preset dans ReShade' }].map((g) => g.geste_court),
      },
      [3],
    );
    const t = texteAccordPack(plan, 'g', true);
    expect(t).toContain('✔ Déjà là (pas réinstallé) : « SkyUI »');
    expect(t).not.toContain('Préparé d’abord par Firehouse');
    expect(t).toContain('🔁 Ce pack a été composé pour la version 1.6.640.0 du jeu ; tu as la 1.6.1170.0.');
    expect(t).toContain('➕ Ajouté d’office (des mods du pack en ont besoin) : « SKSE Helper » (2 Ko)');
    expect(t).toContain('⛔ « Sharp and Colorful ReShade preset » demande « Sans fichier », qui ne s’installe pas d’un clic : il sera sauté.');
    expect(t).toContain('copie le pack dans tes packs pour le garder');
    expect(t).toContain('à la souris, sur l’écran du PC');
    // Le total de Firehouse, plus le mod ajouté d'office (2 Ko) ; celui sans fichier ne compte pas (il est sauté).
    expect(t).toContain('En tout : 6975 Ko préparé');
    const inconnu = planVu({ prerequis_ajoutes: [{ mod_id: 1, nom: 'X', pour: [0], fichier: { file_id: 1, nom: 'X', version: null, taille: null } }] });
    expect(texteAccordPack(inconnu, 'g')).toContain('En tout : au moins');
    expect(ligneVersion({ version_pack: '2.5', version_ici: '2.5' })).toBeNull();
    expect(ligneVersion({ version_pack: null, version_ici: '2.5' })).toBeNull();
  });

  it('un pack sans rien à installer le dit, avec ce qui est déjà là et ce qui est sauté', () => {
    const t = texteRienAInstaller(planVu({ installable: false }, [0, 1, 3, 4]));
    expect(t).toContain('Rien à installer');
    expect(t).toContain('✔ Déjà là');
    expect(t).toContain('« Ubermut preset »');
  });
});

describe('l’ordre de pose et le second accord', () => {
  it('l’ordre du pack, un prérequis du pack avant celui qui le demande, chaque mod une fois, sans les sautés', () => {
    const plan = planVu();
    expect(ordreDePose(plan).map((e) => e.index)).toEqual([0, 1, 3, 4]);
    // SkyUI (index 3) est un prérequis de Sharp (index 0) : il passe avant lui.
    plan.elements[0].prerequis = [42731, 12604];
    expect(ordreDePose(plan).map((e) => e.index)).toEqual([3, 0, 1, 4]);
    // Deux prérequis l'un de l'autre : aucune boucle, chacun une fois.
    plan.elements[3].prerequis = [102004];
    expect(ordreDePose(plan).map((e) => e.index).sort()).toEqual([0, 1, 3, 4]);
    // Le même mod deux fois dans le pack : posé une fois.
    const deux = planVu();
    deux.elements.push({ ...deux.elements[3], index: 5 });
    expect(ordreDePose(deux).filter((e) => e.mod_id === 12604)).toHaveLength(1);
    // Déjà posé : pas dans l'ordre.
    expect(ordreDePose(planVu({}, [3])).map((e) => e.index)).toEqual([0, 1, 4]);
  });

  it('seul un conflit NOUVEAU après la préparation est redemandé', () => {
    const avant = planVu();
    expect(conflitsNouveaux(avant, planVu())).toEqual([]);
    const apres = planVu();
    apres.elements[3] = { ...apres.elements[3], etat: 'refuse', motif: 'même fichier que l’élément n° 1' };
    expect(conflitsNouveaux(avant, apres)).toEqual([{ index: 3, nom: 'SkyUI', motif: 'même fichier que l’élément n° 1' }]);
    // L'élément déjà refusé au premier plan n'est pas « nouveau ».
    expect(conflitsNouveaux(avant, apres).some((c) => c.index === 2)).toBe(false);
    expect(elementsSautes(avant)).toEqual([{ nom: 'Ubermut preset', motif: 'un seul preset par jeu (déjà l\'élément n° 1)' }]);
  });

  it('le bilan dit les installés, les déjà là, les sautés avec leur raison et les gestes à faire', () => {
    const t = texteBilanPack({ poses: ['ReShade', 'SkyUI'], deja: ['Address Library'], sautes: [{ nom: 'Ubermut preset', motif: 'un seul preset par jeu' }], aActiver: [{ nom: 'SkyUI', gestes: ['Active-le dans le menu'] }] }, true);
    expect(t).toContain('✅ Installés : « ReShade », « SkyUI »');
    expect(t).toContain('✔ Déjà là : « Address Library »');
    expect(t).toContain('• « Ubermut preset » : un seul preset par jeu');
    expect(t).toContain('✋ À faire toi-même, à la souris, sur l’écran du PC');
    expect(t).toContain('posés, à activer');
    expect(texteBilanPack({ poses: [], deja: [], sautes: [], aActiver: [] })).toContain('Rien de nouveau');
    // Sous Fluffy, rien n'est « gardé de côté » (Frogtend dépose les mods chez Fluffy).
    const fluffy = texteBilanPack({ poses: ['Skip Intro'], deja: [], sautes: [], aActiver: [] }, false, 'fluffy');
    expect(fluffy).not.toContain('gardé de côté');
    expect(fluffy).toContain('déposés chez Fluffy Mod Manager');
  });

  it('une nouvelle version d’un outil déjà posé : l’accord dit qu’il est gardé par défaut', () => {
    const plan = planVu();
    expect(texteAccordPack(plan, 'g')).not.toContain('garde les outils déjà posés');
    plan.outils[0] = { ...plan.outils[0], etat: 'mise_a_jour', version_posee: '6.7.0' };
    expect(texteAccordPack(plan, 'g')).toContain('Par défaut, Frogtend garde les outils déjà posés');
  });
});

describe('MS1 (k) : « 💾 Tes parties » dans l’accord d’un pack', () => {
  const texte = 'Un mod qui ajoute un .esp entre dans les sauvegardes.';
  it('dit tant que le pack pose au moins un mod', () => {
    const plan = planVu({ sauvegardes: texte });
    expect(packPoseDesMods(plan)).toBe(true);
    expect(texteAccordPack(plan, 'g')).toContain(`💾 Tes parties : ${texte}`);
  });

  it('pas dit quand le pack ne pose que des outils (tous ses mods déjà là ou sautés)', () => {
    // Les mods 0, 1 et 3 déjà posés ; le 2 refusé (sauté) ; seul l'outil (4) est à installer.
    const plan = planVu({ sauvegardes: texte }, [0, 1, 3]);
    expect(packPoseDesMods(plan)).toBe(false);
    expect(texteAccordPack(plan, 'g')).not.toContain('💾 Tes parties');
    // Un prérequis ajouté d'office (un mod) suffit à le redire.
    const avecPrerequis = planVu({ sauvegardes: texte, prerequis_ajoutes: [{ mod_id: 1, nom: 'SKSE', pour: [0], fichier: { file_id: 9, nom: 'f', version: null, taille: 1024 } }] }, [0, 1, 3]);
    expect(packPoseDesMods(avecPrerequis)).toBe(true);
    expect(texteAccordPack(avecPrerequis, 'g')).toContain('💾 Tes parties');
  });
});

describe('MS1 : un mod sans nom dans l’accord d’un pack', () => {
  it('jamais « mod 42731 », jamais entre guillemets ; deux prérequis sans nom distingués par leur taille', () => {
    const plan = planVu({
      prerequis_ajoutes: [
        { mod_id: 42731, nom: '', pour: [0], fichier: { file_id: 1, nom: 'f', version: null, taille: 2048 } },
        { mod_id: 43158, nom: ' ', pour: [0], fichier: { file_id: 2, nom: 'g', version: null, taille: 4096 } },
        { mod_id: 86492, nom: '', pour: [0], fichier: null },
      ],
    });
    const t = texteAccordPack(plan, 'g');
    expect(t).not.toMatch(/mod 42731|mod 43158|mod 86492|« un /);
    expect(t).toContain('➕ Ajoutés d’office (des mods du pack en ont besoin) : un autre mod dont il a besoin (2 Ko), un autre mod dont il a besoin (4 Ko).');
    expect(t).toContain('demande un autre mod (son nom n’est pas connu), qui ne s’installe pas d’un clic');
  });
});

describe('MS3c (revue) : le bilan après un arrêt', () => {
  it('rien de posé : « rien n’a été posé dans le jeu » (jamais « le reste n’est pas installé ») ; des mods posés : comment les retirer', () => {
    const rien = texteBilanPack({ poses: [], deja: [], sautes: [], aActiver: [], arrete: true });
    expect(rien).toContain(TEXTE_ARRET_AVANT_POSE);
    expect(rien).not.toContain(TEXTE_ARRET_APRES_POSE);
    expect(rien).not.toContain('Rien de nouveau');
    const posés = texteBilanPack({ poses: ['SkyUI'], deja: [], sautes: [], aActiver: [], arrete: true });
    expect(posés).toContain(TEXTE_ARRET_APRES_POSE);
    expect(posés).toContain('« 🧩 Installés ▸ Retirer »');
  });
});

describe('MS3c (revue UI) : « style d’image » pour les novices (jamais « preset » ni « ReShade » hors des noms servis)', () => {
  const sansJargon = (t: string, noms: string[] = []) => {
    const reste = noms.reduce((x, n) => x.split(n).join(''), t);
    expect(reste).not.toMatch(/preset|reshade/i);
  };

  it('le choix : le nom servi de chaque preset gardé tel quel ; « Garder l’image d’origine » ; l’aperçu dit « style »', () => {
    const presets = skyrimEpic.packs[0].presets_au_choix as unknown as import('$lib/api').PresetAuChoixPc[];
    const o = optionsPresets(presets, 'skyrimspecialedition');
    const noms = presets.map((x) => x.nom);
    expect(o.map((x) => x.libelle)).toEqual([...noms, 'Garder l’image d’origine']);
    expect(o[0].imageAlt).toBe(`Aperçu du style « ${noms[0]} »`);
    for (const x of o) sansJargon([x.libelle, x.detail ?? '', x.imageAlt ?? ''].join(' '), [...noms, ...presets.map((y) => y.raison ?? '')].filter((n): n is string => !!n));
    expect(optionsPresets([{ ...presets[0], nom: '' }], 'skyrimspecialedition')[0].libelle).toBe('Style n° 1');
  });

  it('la carte : « 3 styles d’image au choix (ou aucun) »', () => {
    const p = { ...skyrimEpic.packs[0], a_moi: false } as unknown as PackModsPc;
    const c = carteConseille(p, { preparation_trop_longue: false });
    expect(c.lignes).toContain('🎨 3 styles d’image au choix (ou aucun).');
    sansJargon(c.lignes.slice(1).join('\n') + c.phrase);
  });

  it('l’accord : « + un style d’image (« X ») », jamais « ReShade (preset « X ») »', () => {
    const plan = planVu({ outils: [outil('reshade', 'a_poser'), outil('reshade_shaders', 'a_poser')] });
    Object.assign(plan.elements[0], { preset_choisi: true });
    const l1 = accordCourtPack(plan, { fichiers: '', parties: '' }).lignes[0];
    expect(l1).toContain(' + un style d’image (« Sharp and Colorful ReShade preset »)');
    sansJargon(l1, ['Sharp and Colorful ReShade preset']);
  });
});

describe('lot LO : le lanceur de la boutique ouvert, dans l’accord d’un pack', () => {
  it('une ligne ℹ à la fin des lignes, jamais une alerte ; `null` : rien', () => {
    const plan = planVu({ avertissements: [] });
    const a = accordCourtPack(plan, { fichiers: '', parties: '' }, false, null, 'Steam');
    expect(a.lignes.at(-1)).toBe('ℹ Steam est ouvert : évite de mettre le jeu à jour dans Steam pendant l’installation.');
    expect(a.alertes.join('\n')).not.toContain('est ouvert');
    const sans = accordCourtPack(plan, { fichiers: '', parties: '' }, false, null, null);
    expect(sans.lignes).toEqual(a.lignes.slice(0, -1));
    expect(sans.alertes).toEqual(a.alertes);
  });
});
