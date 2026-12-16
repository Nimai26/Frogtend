// 🎯 M5a (04/12, contrat 1.63 lot 4a) : les trainers FLiNG, sur les exemples RÉELS (Cyberpunk 2077 `trainer_1`, Elden Ring
// `trainer_2` avec l'exception « hors ligne seulement ») — ce qui se dit (verdict, touches, accord unique, avant le
// lancement) et la préparation d'un lancement (✅ Seb 04/12 : refus au canapé d'un trainer administrateur, abri des
// parties d'abord, « Lancer quand même ? » sans sauvegarde, question avant CHAQUE lancement d'un administrateur).
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { AvertissementModPc, OutilModPc, PreparationTrainer, TrainerVu } from '$lib/api';
import registre from '../../../src-tauri/fixtures/nexus163/trainers/registre-trainers-extrait.json';
import planCyberpunk from '../../../src-tauri/fixtures/nexus163/trainers/plan-trainer_1-cyberpunk2077-pret.json';
import planElden from '../../../src-tauri/fixtures/nexus163/trainers/plan-trainer_2-eldenring-pret-exception.json';

const f = vi.hoisted(() => ({
  journal: [] as string[],
  preparer: vi.fn(),
  abri: vi.fn(async (..._a: unknown[]): Promise<boolean> => true),
  sansAbri: vi.fn(async (..._a: unknown[]) => {}),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  choisir: vi.fn(async (..._a: unknown[]): Promise<string | null> => 'avec'),
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  canape: false,
  /** MS3a : la relecture du trainer (`trainer_etat`) et son installation. */
  etat: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  installerT: vi.fn(async (..._a: unknown[]) => {}),
}));

vi.mock('$lib/api', () => ({
  taille: (o: number) => `${Math.round(o / 1024)} Ko`,
  api: {
    trainerPreparer: (...a: unknown[]) => {
      f.journal.push('preparer');
      return f.preparer(...a);
    },
    trainerAbriAvant: (...a: unknown[]) => {
      f.journal.push('abri');
      return f.abri(...a);
    },
    partiesContinuerSansAbri: (...a: unknown[]) => {
      f.journal.push(`sans abri ${a[1]}`);
      return f.sansAbri(...a);
    },
    trainerEtat: (...a: unknown[]) => f.etat(...a),
    trainerInstaller: (...a: unknown[]) => f.installerT(...a),
    trainerSansSauvegarde: async (_id: number, oui: boolean) => {
      if (oui) f.journal.push('retenu sans sauvegarde');
    },
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (titre: string, o: { message?: string }) => {
    f.journal.push(`question ${titre}`);
    return f.confirmer(titre, o);
  },
  informer: (titre: string, m: string) => {
    f.journal.push(`dit ${titre}`);
    return f.informer(titre, m);
  },
  choisir: (titre: string, ...a: unknown[]) => {
    f.journal.push(`fenetre ${titre}`);
    return f.choisir(titre, ...a);
  },
  toast: (...a: unknown[]) => f.toast(...a),
  toastProgres: (m: string) => {
    f.journal.push(`toast ${m}`);
    return 1;
  },
  fermerToast: () => {},
}));
// L'abri d'avant (fenêtre maison en cas d'échec) : ici, il lance l'opération telle quelle.
vi.mock('$lib/parties/abriAvant', () => ({
  avecAbriAvant: async (_id: number, op: string, faire: () => Promise<unknown>, o: { jeuPc?: boolean } = {}) => {
    f.journal.push(`abri avant ${op}${o.jeuPc ? ' jeuPc' : ''}`);
    return faire();
  },
}));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => f.canape }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'p1' } } }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, t: (s: number) => Promise<unknown>) => t(1) }));

const { lignesTouches, resumeTrainer, texteAccordTrainer, texteFenetreTrainer, libelleInstaller, ligneHorsLigne, messageEvenement, nomTrainer, CLAVIER_AU_CANAPE, LIGNE_ADMIN, LIGNE_SANS_SAUVEGARDE, SANS_TOUCHES } = await import('./trainer');
const { preparerTrainer, TrainerJeu } = await import('./trainer.svelte');
const { trainerPose, SANS_JEU_NEXUS } = await import('./trainer');

type Entree = (typeof registre)[number];

/** L'outil tel que le cœur le montre (`OutilVu::de`), depuis l'entrée RÉELLE du registre. */
function outil(e: Entree, etat: OutilModPc['etat'] = 'a_poser'): OutilModPc {
  return {
    cle: e.cle,
    nom: e.nom,
    role: e.role,
    version: e.version,
    revision: e.revision,
    taille: e.fichier.taille_octets,
    place: e.place_disque_octets,
    duree_min: e.duree_estimee_min.min,
    duree_max: e.duree_estimee_min.max,
    avertissements: e.avertissements,
    etat,
    version_posee: etat === 'a_poser' ? null : 'v2.0-v2.5',
  };
}

/** Ce que `construire_vu` rend pour Cyberpunk (plage qui couvre, administrateur, pas d'exception). */
function cyberpunk(etat: OutilModPc['etat'] = 'a_poser'): TrainerVu {
  return {
    etat: 'pret',
    message: null,
    domaine: 'cyberpunk2077',
    outil: outil(registre[0], etat),
    verdict: 'plage_couvre',
    verdict_mots: 'Sa plage de versions couvre ta version du jeu',
    plage: 'v2.0-v2.5',
    options: 46,
    admin: true,
    hors_ligne: false,
    anti_triche: [],
    touches: [],
    avertissements: planCyberpunk.avertissements as AvertissementModPc[],
    gestes: [],
    page: registre[0].source.url_affichee,
    probleme_pc: null,
    avec_le_jeu: false,
    refuse_au_canape: true,
    sans_sauvegarde: false,
  };
}

/** Elden Ring avec l'exception « hors ligne seulement » (plan réel). */
function elden(): TrainerVu {
  return {
    ...cyberpunk(),
    domaine: 'eldenring',
    outil: outil(registre[1]),
    verdict: 'non_confirme',
    verdict_mots: 'Pas encore essayé avec ta version du jeu',
    plage: 'v1.02-v1.16.1',
    options: 35,
    hors_ligne: true,
    anti_triche: planElden.anti_triche,
    avertissements: planElden.avertissements as AvertissementModPc[],
  };
}

function preparation(p: Partial<PreparationTrainer> = {}): PreparationTrainer {
  return { cle: 'trainer_1', nom: 'Trainer FLiNG (46 options)', admin: true, hors_ligne: false, anti_triche: [], touches: [], avertissements: planCyberpunk.avertissements.filter((a) => a.quand === 'lancement') as AvertissementModPc[], ...p };
}

describe('ce que dit la section 🎯 Trainer', () => {
  it('Cyberpunk réel : son verdict en mots simples, sa plage, l’administrateur', () => {
    const v = cyberpunk();
    expect(nomTrainer(v)).toBe('Trainer FLiNG (46 options)');
    const r = resumeTrainer(v);
    expect(r[0]).toBe('🟢 Sa plage de versions couvre ta version du jeu (fait pour v2.0-v2.5).');
    expect(r.some((l) => l.includes('Pas encore installé'))).toBe(true);
    expect(r.some((l) => l.includes('droits administrateur'))).toBe(true);
    expect(r.some((l) => l.includes('Hors ligne seulement'))).toBe(false);
    expect(libelleInstaller(v)).toBe('⬇ Installer le trainer');
    expect(libelleInstaller(cyberpunk('mise_a_jour'))).toBe('⬆ Mettre à jour le trainer');
    expect(resumeTrainer(cyberpunk('deja_pose')).some((l) => l.includes('Installé sur ce PC'))).toBe(true);
  });

  it('Elden Ring réel : « hors ligne seulement » et « pas encore essayé avec ta version »', () => {
    const r = resumeTrainer(elden());
    expect(r[0]).toContain('🟡 Pas encore essayé avec ta version du jeu');
    expect(r.some((l) => l.includes('Hors ligne seulement') && l.includes('Easy Anti-Cheat'))).toBe(true);
    // ✅ Seb 05/12 : la réponse « jouer quand même sans sauvegarde » retenue se voit (et se change dans la page).
    expect(resumeTrainer({ ...elden(), sans_sauvegarde: true }).some((l) => l.includes('réponse « jouer quand même » est retenue'))).toBe(true);
  });

  it('les touches : « touche → effet », les lignes vides écartées', () => {
    expect(lignesTouches([{ touche: 'F1', effet_fr: 'Santé infinie' }, { touche: ' ', effet_fr: 'x' }, { touche: 'F2', effet_fr: 'Argent infini' }])).toEqual(['F1 → Santé infinie', 'F2 → Argent infini']);
    expect(lignesTouches([])).toEqual([]);
  });
});

describe('l’accord UNIQUE de l’installation', () => {
  it('Cyberpunk : taille, antivirus, anti-triche, administrateur, jamais un nom de fichier', () => {
    const t = texteAccordTrainer(cyberpunk());
    expect(t).toContain('Frogtend installe « Trainer FLiNG (46 options) » pour tout le PC, dans le dossier des outils de mods (985 Ko à télécharger, 1814 Ko sur le disque).');
    expect(t).toContain('⚠ Un trainer modifie la mémoire du jeu : un antivirus peut le signaler à tort.');
    expect(t).toContain('Jamais en ligne');
    expect(t).toContain('Avant chaque lancement, Frogtend te posera la question, puis Windows');
    expect(t).toContain('Rien n’est encore téléchargé sur ton PC.');
    expect(t).not.toMatch(/\.exe|\.zip/);
  });

  it('Elden Ring : « Hors ligne seulement » dit (une seule fois l’idée de l’anti-triche) et la version', () => {
    const t = texteAccordTrainer(elden());
    expect(t).toContain('Hors ligne seulement : ce jeu a un anti-triche (Easy Anti-Cheat).');
    expect(t).not.toContain('Jamais en ligne : un trainer se joue seul');
    // Le texte de Firehouse tel quel (son apostrophe droite), une seule fois.
    expect(t).toContain("Pas encore essayé avec ta version du jeu : s'il ne marche pas, Frogtend le dira.");
    expect(t.match(/ne marche pas, Frogtend le dira/g)?.length).toBe(1);
  });

  it('un trainer fait pour une version plus ancienne le dit', () => {
    const t = texteAccordTrainer({ ...cyberpunk(), verdict: 'trop_ancien', verdict_mots: 'Fait pour une version plus ancienne du jeu' });
    expect(t).toContain('⚠ Fait pour une version plus ancienne du jeu : il peut ne pas marcher.');
  });
});

describe('avant un lancement avec le trainer', () => {
  beforeEach(() => {
    f.journal = [];
    f.canape = false;
    f.preparer.mockReset();
    f.abri.mockReset();
    f.abri.mockResolvedValue(true);
    f.confirmer.mockReset();
    f.confirmer.mockResolvedValue(true);
    f.choisir.mockReset();
    f.choisir.mockResolvedValue('avec');
  });

  it('l’abri d’abord, sans question s’il réussit, puis UNE fenêtre qui porte l’autorisation de Windows', async () => {
    f.preparer.mockResolvedValue(preparation());
    expect(await preparerTrainer(1, 'Cyberpunk 2077')).toEqual({ admin: true });
    expect(f.journal).toEqual(['toast 🎯 Préparation du trainer…', 'preparer', 'abri avant avant_trainer jeuPc', 'abri', 'fenetre 🎯 « Cyberpunk 2077 » : jouer avec le trainer ?']);
    const [, options, message] = f.choisir.mock.calls[0] as [string, { valeur: string; libelle: string }[], string];
    expect(options.map((o) => o.libelle)).toEqual(['🎯 Jouer avec le trainer', '▶ Jouer sans le trainer']);
    expect(message).toContain(LIGNE_ADMIN);
    expect(message).not.toContain(LIGNE_SANS_SAUVEGARDE);
    expect(message).toContain(SANS_TOUCHES);
    expect(f.journal).not.toContain('retenu sans sauvegarde');
  });

  it('« Jouer sans le trainer » et « Annuler »', async () => {
    f.preparer.mockResolvedValue(preparation());
    f.choisir.mockResolvedValue('sans');
    expect(await preparerTrainer(1, 'X')).toBe('sans');
    f.choisir.mockResolvedValue(null);
    expect(await preparerTrainer(1, 'X')).toBe('annule');
  });

  it('aucune sauvegarde trouvée : dit dans la même fenêtre ; « Jouer avec le trainer » retient la réponse pour ce jeu', async () => {
    f.preparer.mockResolvedValue(preparation({ admin: false }));
    f.abri.mockResolvedValue(false);
    expect(await preparerTrainer(1, 'X')).toEqual({ admin: false });
    const message = f.choisir.mock.calls[0][2] as string;
    expect(message).toContain('Frogtend n’a trouvé aucune sauvegarde');
    expect(message).not.toContain(LIGNE_ADMIN);
    expect(f.journal).toContain('retenu sans sauvegarde');
    // Sans le trainer : rien n'est retenu.
    f.journal = [];
    f.choisir.mockResolvedValue('sans');
    expect(await preparerTrainer(1, 'X')).toBe('sans');
    expect(f.journal).not.toContain('retenu sans sauvegarde');
  });

  it('un refus par le bouton 🎯 est dit ; par le réglage « avec le jeu », UNE fenêtre propose de jouer sans', async () => {
    f.preparer.mockRejectedValue({ sorte: 'refus', motif: 'Ce jeu a un anti-triche (Easy Anti-Cheat) : le trainer n’est pas permis.' });
    expect(await preparerTrainer(1, 'X')).toBe('annule');
    expect(f.journal).toContain('dit 🎯 Le trainer ne part pas');
    f.journal = [];
    expect(await preparerTrainer(1, 'X', true)).toBe('sans');
    expect(f.journal).toEqual(['toast 🎯 Préparation du trainer…', 'preparer', 'question 🎯 Le trainer ne part pas']);
    expect(f.confirmer.mock.calls[0][1]).toEqual({ message: 'Ce jeu a un anti-triche (Easy Anti-Cheat) : le trainer n’est pas permis.', libelleValider: '▶ Jouer sans le trainer' });
    f.confirmer.mockResolvedValue(false);
    expect(await preparerTrainer(1, 'X', true)).toBe('annule');
  });

  it('au canapé, un trainer administrateur (refusé par le cœur) : « À lancer depuis le bureau », et le clavier dit', async () => {
    f.preparer.mockRejectedValue({ sorte: 'refus', motif: 'Ce trainer demande une autorisation de Windows qu’on ne donne pas à la manette : lance-le depuis le bureau.' });
    expect(await preparerTrainer(1, 'X', true)).toBe('sans');
    expect(f.journal).toContain('question 🎯 À lancer depuis le bureau');
    // Un trainer sans administrateur au canapé : le clavier est dit avant.
    f.canape = true;
    f.preparer.mockResolvedValue(preparation({ admin: false }));
    await preparerTrainer(1, 'X');
    expect(f.choisir.mock.calls.at(-1)?.[2]).toContain(CLAVIER_AU_CANAPE);
  });

  it('Elden Ring avec l’exception : « Hors ligne seulement » et la version, dans la fenêtre', () => {
    const av = planElden.avertissements.filter((a) => a.quand === 'lancement') as AvertissementModPc[];
    const p = preparation({ cle: 'trainer_2', hors_ligne: true, anti_triche: ['Easy Anti-Cheat'], avertissements: av });
    const t = texteFenetreTrainer(p, { aucuneSauvegarde: false, canape: false });
    expect(t).toContain('Hors ligne seulement : ce jeu a un anti-triche (Easy Anti-Cheat).');
    expect(t).toContain('Pas encore essayé avec ta version');
    expect(t).not.toContain('droits d\'administrateur : Windows posera');
    expect(t).toContain(LIGNE_ADMIN);
    // Cyberpunk sans exception : l'anti-triche général n'est pas redit avant chaque lancement ; les touches oui.
    const c = texteFenetreTrainer(preparation({ touches: [{ touche: 'F1', effet_fr: 'Santé infinie' }] }), { aucuneSauvegarde: false, canape: false });
    expect(c).not.toContain('Jamais en ligne');
    expect(c).toContain('F1 → Santé infinie');
  });

  it('« hors ligne seulement » se dit en mots qui expliquent quoi faire', () => {
    const l = ligneHorsLigne(['Easy Anti-Cheat']);
    expect(l).toContain('coupe Internet');
    expect(l).toContain('sans son anti-triche');
  });
});

describe('les événements « trainer » de la partie', () => {
  it('chacun se dit en un message, sans jamais un chemin', () => {
    expect(messageEvenement({ etat: 'lance', message: null })?.type).toBe('neutre');
    expect(messageEvenement({ etat: 'refuse', message: 'Autorisation refusée : le jeu continue sans le trainer.' })).toEqual({ texte: 'Autorisation refusée : le jeu continue sans le trainer.', type: 'alerte' });
    expect(messageEvenement({ etat: 'reste_ouvert', message: null })?.texte).toBe('Le trainer est resté ouvert : ferme-le.');
    expect(messageEvenement({ etat: 'fenetre', message: null })?.type).toBe('erreur');
    expect(messageEvenement({ etat: 'autre', message: null })).toBeNull();
  });
});

describe('MS3a (y) : posé ou pas, et ce que dit l’installation', () => {
  it('un seul juge de « posé » : à jour ou nouvelle version proposée ; à poser, sans outil ou rien lu : non', () => {
    expect(trainerPose(cyberpunk('deja_pose'))).toBe(true);
    expect(trainerPose(cyberpunk('mise_a_jour'))).toBe(true);
    expect(trainerPose(cyberpunk('a_poser'))).toBe(false);
    expect(trainerPose({ outil: null })).toBe(false);
    expect(trainerPose(null)).toBe(false);
    expect(SANS_JEU_NEXUS).toBe('Le trainer sera proposé ici une fois le jeu de Nexus Mods choisi, dans « 📚 Trouver des mods ».');
  });

  it('installé et relu posé : « lance-le avec 🎯 Jouer avec le trainer » (TM2 : il reste dans Triches) ; relecture ratée : la phrase simple', async () => {
    for (const [relu, attendu] of [
      [cyberpunk('deja_pose'), '🎯 « Trainer FLiNG (46 options) » installé : lance-le avec « 🎯 Jouer avec le trainer ».'],
      [null, '🎯 « Trainer FLiNG (46 options) » installé.'],
    ] as const) {
      f.toast.mockClear();
      const t = new TrainerJeu();
      t.vu = cyberpunk();
      f.etat.mockImplementation(async () => {
        if (relu === null) throw new Error('hors ligne');
        return relu;
      });
      expect(await t.installer()).toBe(true);
      expect(f.toast).toHaveBeenCalledWith(attendu, 'ok');
    }
  });
});

describe('revue TM2 : une relecture ratée', () => {
  it('avec `garder` : le trainer affiché reste, sans erreur ; sans `garder` : effacé, le motif dit ; `vider` ignore une lecture en route', async () => {
    const t = new TrainerJeu();
    t.vu = cyberpunk('deja_pose');
    f.etat.mockImplementation(async () => Promise.reject(new Error('hors ligne')));
    await t.relire(true);
    expect(t.vu?.outil?.etat).toBe('deja_pose');
    expect(t.erreur).toBeNull();
    await t.relire();
    expect(t.vu).toBeNull();
    expect(t.erreur).toBeTruthy();
    let finir: (v: unknown) => void = () => {};
    f.etat.mockImplementation(() => new Promise((r) => (finir = r)));
    const lecture = t.relire();
    t.vider();
    finir(cyberpunk('deja_pose'));
    await lecture;
    expect(t.vu).toBeNull();
    expect(t.erreur).toBeNull();
  });
});
