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
  informer: vi.fn(async (..._a: unknown[]) => {}),
  toast: vi.fn(),
  canape: false,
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
  toast: (...a: unknown[]) => f.toast(...a),
}));
// L'abri d'avant (fenêtre maison en cas d'échec) : ici, il lance l'opération telle quelle.
vi.mock('$lib/parties/abriAvant', () => ({
  avecAbriAvant: async (_id: number, op: string, faire: () => Promise<unknown>) => {
    f.journal.push(`abri avant ${op}`);
    return faire();
  },
}));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => f.canape }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: { id: 'p1' } } }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, t: (s: number) => Promise<unknown>) => t(1) }));

const { lignesTouches, resumeTrainer, texteAccordTrainer, texteAvantLancement, libelleInstaller, messageEvenement, nomTrainer, QUESTION_ADMIN, QUESTION_SANS_SAUVEGARDE } = await import('./trainer');
const { preparerTrainer } = await import('./trainer.svelte');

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
  });

  it('administrateur : abri des parties AVANT, puis la question maison, puis le lancement', async () => {
    f.preparer.mockResolvedValue(preparation());
    expect(await preparerTrainer(1, 'Cyberpunk 2077')).toEqual({ admin: true });
    expect(f.journal).toEqual(['preparer', 'abri avant avant_trainer', 'abri', 'question 🛡 Droits administrateur']);
    expect(f.confirmer.mock.calls.at(-1)?.[1]).toEqual({ message: QUESTION_ADMIN, libelleValider: 'Continuer' });
  });

  it('un « non » à la question de l’administrateur : rien ne se lance', async () => {
    f.preparer.mockResolvedValue(preparation());
    f.confirmer.mockResolvedValue(false);
    expect(await preparerTrainer(1, 'Cyberpunk 2077')).toBe('annule');
  });

  it('aucune sauvegarde trouvée : « Lancer quand même avec le trainer ? », puis continuer sans abri sur oui', async () => {
    f.preparer.mockResolvedValue(preparation({ admin: false }));
    f.abri.mockResolvedValue(false);
    expect(await preparerTrainer(1, 'X')).toEqual({ admin: false });
    expect(f.confirmer.mock.calls[0][1]).toEqual({ message: QUESTION_SANS_SAUVEGARDE, libelleValider: '🎯 Lancer quand même' });
    expect(f.journal).toContain('sans abri avant_trainer');
    // Non : rien ne se lance, aucun « sans abri ».
    f.journal = [];
    f.confirmer.mockResolvedValue(false);
    expect(await preparerTrainer(1, 'X')).toBe('annule');
    expect(f.journal).not.toContain('sans abri avant_trainer');
  });

  it('au canapé, un trainer administrateur est refusé AVANT (ni abri, ni question)', async () => {
    f.canape = true;
    f.preparer.mockResolvedValue(preparation());
    expect(await preparerTrainer(1, 'X')).toBe('refuse');
    expect(f.journal).toEqual(['preparer', 'dit 🎯 À lancer depuis le bureau']);
  });

  it('un refus du cœur (anti-triche sans exception, pas installé…) est dit dans une fenêtre maison', async () => {
    f.preparer.mockRejectedValue({ sorte: 'refus', motif: 'Ce jeu a un anti-triche (Easy Anti-Cheat) : le trainer n’est pas permis.' });
    expect(await preparerTrainer(1, 'X')).toBe('refuse');
    expect(f.journal).toEqual(['preparer', 'dit 🎯 Pas de trainer pour cette partie']);
  });

  it('Elden Ring avec l’exception : « Hors ligne seulement » montré avant de lancer', async () => {
    const av = planElden.avertissements.filter((a) => a.quand === 'lancement') as AvertissementModPc[];
    const p = preparation({ cle: 'trainer_2', hors_ligne: true, anti_triche: ['Easy Anti-Cheat'], avertissements: av });
    const t = texteAvantLancement(p)!;
    expect(t).toContain('Hors ligne seulement : ce jeu a un anti-triche (Easy Anti-Cheat).');
    expect(t).toContain('Pas encore essayé avec ta version');
    expect(t).not.toContain('droits d’administrateur');
    f.preparer.mockResolvedValue(p);
    expect(await preparerTrainer(1, 'Elden Ring')).toEqual({ admin: true });
    expect(f.journal[1]).toBe('question 🎯 « Elden Ring » avec le trainer');
  });

  it('Cyberpunk sans exception : l’anti-triche général n’est pas redit avant chaque lancement', () => {
    expect(texteAvantLancement(preparation())).toBeNull();
    expect(texteAvantLancement(preparation({ touches: [{ touche: 'F1', effet_fr: 'Santé infinie' }] }))).toContain('F1 → Santé infinie');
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
