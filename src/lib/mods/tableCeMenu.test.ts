import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { EntreeCeVue, TableCeServie, TablePoseeCe } from '$lib/api';
import {
  actionnable,
  antiDoublon,
  PAS_ENCORE_LISIBLE,
  raisonInactive,
  rebond,
  AUCUNE_POSEE,
  AUCUNE_TABLE,
  AUTRE_VERSION,
  CE_FERME,
  CE_SANS_TRICHES,
  ILLISIBLE_UNE,
  ILLISIBLES,
  ligneIllisibles,
  OUVRIR_SEUL,
  prochaineRelecture,
  propositionsCe,
  reglable,
  activable,
  cibleRetour,
  enteteParent,
  entreesDuNiveau,
  etiquetteValeur,
  fileValeurs,
  messageErreurCe,
  entrer,
  etatLigne,
  filAriane,
  libelleEnfants,
  ligneAllumes,
  messageEchec,
  niveauCourant,
  parentsAAllumer,
  pileVide,
  remonter,
  reparerPile,
  tableAOuvrir,
  texteValeur,
  valeurSuivante,
} from './tableCeMenu';

function e(id: number, parent: number | null, sorte: EntreeCeVue['sorte'], nom: string, o: Partial<EntreeCeVue> = {}): EntreeCeVue {
  return { id, parent, sorte, actif: false, numerique: sorte === 'valeur', valeur: sorte === 'valeur' ? '100' : null, illisible: false, nom, traduit: true, enfants: 0, ...o };
}

// Une table à 4 niveaux, comme celle de KCD (Base ▸ Joueur ▸ Compétences ▸ Force).
const TABLE: EntreeCeVue[] = [
  e(1, null, 'script', 'Base', { enfants: 2 }),
  e(2, 1, 'groupe', 'Joueur', { enfants: 2 }),
  e(3, 2, 'script', 'Compétences', { enfants: 1 }),
  e(4, 3, 'valeur', 'Force'),
  e(5, 2, 'script', 'Invincible'),
  e(6, 1, 'valeur', 'Argent', { actif: true }),
  e(7, null, 'script', 'Vol', { actif: true }),
];

describe('La pile des niveaux (un écran par niveau)', () => {
  it('entre sous une entrée qui a des enfants, remonte en rendant celle qu’on quitte', () => {
    const p = pileVide();
    expect(niveauCourant(p)).toBeNull();
    expect(entreesDuNiveau(TABLE, null).map((x) => x.id)).toEqual([1, 7]);
    expect(entrer(p, TABLE, 1)).toBe(true);
    expect(entrer(p, TABLE, 2)).toBe(true);
    expect(entrer(p, TABLE, 3)).toBe(true);
    expect(niveauCourant(p)).toBe(3);
    expect(entreesDuNiveau(TABLE, 3).map((x) => x.nom)).toEqual(['Force']);
    // Une entrée sans enfants : on n'y entre pas.
    expect(entrer(p, TABLE, 4)).toBe(false);
    expect(p.niveaux).toEqual([1, 2, 3]);
    expect(remonter(p)).toBe(3);
    expect(remonter(p)).toBe(2);
    expect(remonter(p)).toBe(1);
    expect(remonter(p)).toBeNull();
    expect(remonter(p)).toBeNull();
  });

  it('une liste tronquée : l’entrée dont le parent manque reste visible à la racine', () => {
    const l = [e(10, 999, 'script', 'Orpheline'), e(11, null, 'script', 'Racine')];
    expect(entreesDuNiveau(l, null).map((x) => x.id)).toEqual([10, 11]);
  });

  it('après une relecture, un niveau disparu fait remonter jusqu’au dernier qui existe', () => {
    const p = { niveaux: [1, 2, 3] };
    reparerPile(p, TABLE.filter((x) => x.id !== 2));
    expect(p.niveaux).toEqual([1]);
    const q = { niveaux: [1, 2] };
    reparerPile(q, TABLE);
    expect(q.niveaux).toEqual([1, 2]);
  });

  it('le fil d’Ariane est court', () => {
    expect(filAriane(TABLE, pileVide())).toBe('');
    expect(filAriane(TABLE, { niveaux: [1, 2] })).toBe('Base ▸ Joueur');
    expect(filAriane(TABLE, { niveaux: [1, 2, 3] }, 2)).toBe('… ▸ Joueur ▸ Compétences');
  });

  it('remonter revient sur le bouton « ▸ » d’une ligne à deux boutons, sinon sur son seul bouton', () => {
    expect(cibleRetour(TABLE, 1)).toBe('[data-sous="1"]');
    expect(cibleRetour(TABLE, 2)).toBe('[data-entree="2"]');
    expect(activable(TABLE[1])).toBe(false);
    expect(libelleEnfants(12)).toBe('▸ 12 triches');
    expect(libelleEnfants(1)).toBe('▸ 1 triche');
  });
});

describe('Parent d’abord (décision 3 de Seb)', () => {
  it('les scripts coupés au-dessus, du plus haut au plus proche ; les groupes jamais', () => {
    expect(parentsAAllumer(TABLE, 4).map((x) => x.id)).toEqual([1, 3]);
    expect(parentsAAllumer(TABLE, 1)).toEqual([]);
    expect(parentsAAllumer(TABLE, 99)).toEqual([]);
    const allume = TABLE.map((x) => (x.id === 1 ? { ...x, actif: true } : x));
    expect(parentsAAllumer(allume, 4).map((x) => x.id)).toEqual([3]);
  });

  it('la ligne qui le dit, en une phrase', () => {
    expect(ligneAllumes([], 'Force')).toBeNull();
    expect(ligneAllumes(['Base'], 'Force')).toBe('🔓 « Base » s’est allumée d’abord, puis « Force ».');
    expect(ligneAllumes(['Base', 'Compétences'], 'Force')).toContain('se sont allumées');
    // Un parent qui allume ses enfants (moActivateChildrenAsWell) : combien d'autres, en une ligne.
    expect(ligneAllumes(['Base'], 'Force', 3)).toBe('🔓 « Base » s’est allumée d’abord, puis « Force ». 3 autres triches se sont allumées avec.');
    expect(ligneAllumes([], 'Base', 1)).toBe('🔓 « Base » est active. 1 autre triche s’est allumée avec.');
  });
});

describe('L’état d’une ligne : une icône et un mot, jamais la couleur seule', () => {
  it('en cours, échec, active, figée, parent requis, coupée', () => {
    expect(etatLigne(TABLE[3], TABLE, 4, {})).toEqual({ icone: '⏳', mot: 'en cours', detail: null });
    expect(etatLigne(TABLE[3], TABLE, null, { 4: 'Cheat Engine l’a refusée' })).toMatchObject({ icone: '⚠', mot: 'pas marché' });
    expect(etatLigne(TABLE[6], TABLE, null, {})).toEqual({ icone: '✅', mot: 'active', detail: null });
    expect(etatLigne(TABLE[5], TABLE, null, {})).toEqual({ icone: '✅', mot: 'figée', detail: null });
    // Force est sous Compétences (coupé) : le plus proche est nommé.
    // Le nom du parent n'est pas répété sur chaque ligne : il est dit une fois, en tête du niveau.
    expect(etatLigne(TABLE[3], TABLE, null, {})).toEqual({ icone: '🔒', mot: 'libre', detail: null });
    expect(enteteParent(TABLE, 3)).toBe('🔒 Ces triches s’allument avec « Compétences » : A sur l’une d’elles l’allume d’abord.');
    expect(enteteParent(TABLE, 2)).toBe('🔒 Ces triches s’allument avec « Base » : A sur l’une d’elles l’allume d’abord.');
    expect(enteteParent(TABLE, null)).toBeNull();
    const tousAllumes = TABLE.map((x) => ({ ...x, actif: true }));
    expect(enteteParent(tousAllumes, 3)).toBeNull();
    expect(etatLigne(TABLE[0], TABLE, null, {})).toEqual({ icone: '⬜', mot: 'coupée', detail: null });
  });

  it('le message d’un échec, pour un novice (lot 0.261.1 : jamais « version du jeu », le parent nommé)', () => {
    expect(messageEchec('Invincible')).toBe('« Invincible » n’a pas marché : Cheat Engine l’a refusée : essaie une autre triche. Tes autres triches restent actives.');
    expect(messageEchec('Health', 'stats')).toBe('« stats » n’a pas pu s’allumer, donc « Health » non plus. Tes autres triches restent actives.');
    expect(messageEchec('x')).not.toContain('version');
    expect(messageEchec('x', 'y')).not.toContain('version');
  });

  it('une entrée refusée pendant la partie (bilan du cœur) reste « pas marché » à la visite suivante, sauf allumée', () => {
    expect(etatLigne(TABLE[0], TABLE, null, {}, [1])).toEqual({ icone: '⚠', mot: 'pas marché', detail: null });
    expect(etatLigne(TABLE[6], TABLE, null, {}, [7])).toEqual({ icone: '✅', mot: 'active', detail: null });
  });
});

describe('Une valeur « ?? » (lot 0.261.1, essai de Seb : « ◀ ?? ▶ »)', () => {
  // KCD : « pc coords » (script) allumé, ses valeurs « ?? » ; « stats » (script) coupé, sa valeur « ?? » ; une valeur
  // « ?? » à la racine, sans script au-dessus ; une valeur figée devenue « ?? ».
  const KCD: EntreeCeVue[] = [
    e(1, null, 'script', 'pc coords', { enfants: 2, actif: true }),
    e(2, 1, 'valeur', 'x', { valeur: '??', illisible: true }),
    e(3, 1, 'valeur', 'Inventory Count', { valeur: '??', illisible: true }),
    e(4, null, 'script', 'stats', { enfants: 1 }),
    e(5, 4, 'valeur', 'Health', { valeur: '??', illisible: true }),
    e(6, null, 'valeur', 'Or', { valeur: '??', illisible: true }),
    e(7, null, 'valeur', 'Argent'),
    e(8, null, 'valeur', 'Munitions', { valeur: '??', illisible: true, actif: true }),
  ];

  it('« pas encore lisible » puis « valeur illisible » (confirmée par le cœur), sans flèches ; A ne tente rien', () => {
    expect(etatLigne(KCD[1], KCD, null, {})).toEqual({ icone: '❔', mot: 'pas encore lisible', detail: null });
    expect(etatLigne(KCD[1], KCD, null, {}, [], [2])).toEqual({ icone: '❔', mot: 'valeur illisible', detail: null });
    // Même après un échec noté : l'état de la valeur d'abord.
    expect(etatLigne(KCD[1], KCD, null, { 2: 'pas encore lisible' }, [], [2]).mot).toBe('valeur illisible');
    expect(reglable(KCD[1])).toBe(false);
    expect(actionnable(KCD[1], KCD)).toBe(false);
    expect(reglable(KCD[6]) && actionnable(KCD[6], KCD)).toBe(true);
    expect(actionnable(KCD[0], KCD)).toBe(true);
    expect(etiquetteValeur(KCD[1])).toBe('x : pas encore lisible');
    expect(etiquetteValeur(KCD[1], undefined, [2])).toBe('x : valeur illisible');
    expect(etiquetteValeur(KCD[1])).not.toContain('??');
    // A sur une ligne qui ne fait rien : la raison, en toast neutre.
    expect(raisonInactive(KCD[1], [])).toBe(PAS_ENCORE_LISIBLE);
    expect(raisonInactive(KCD[1], [2])).toBe(ILLISIBLE_UNE);
  });

  it('B1 : A sur « Health » sous « stats » coupé reste permis (le parent s’allume d’abord), et 🔒 passe avant ❔', () => {
    expect(actionnable(KCD[4], KCD)).toBe(true);
    expect(parentsAAllumer(KCD, 5).map((x) => x.nom)).toEqual(['stats']);
    expect(etatLigne(KCD[4], KCD, null, {})).toEqual({ icone: '🔒', mot: 'libre', detail: null });
    // « stats » allumé : plus de 🔒, la valeur dit son état.
    const allume = KCD.map((x) => (x.id === 4 ? { ...x, actif: true } : x));
    expect(actionnable(allume[4], allume)).toBe(false);
    expect(etatLigne(allume[4], allume, null, {}).icone).toBe('❔');
  });

  it('I1 : une valeur FIGÉE devenue « ?? » se libère toujours (A permis), « valeur illisible · figée »', () => {
    expect(actionnable(KCD[7], KCD)).toBe(true);
    expect(etatLigne(KCD[7], KCD, null, {}, [], [8])).toEqual({ icone: '❔', mot: 'valeur illisible · figée', detail: null });
    expect(etatLigne(KCD[7], KCD, null, {})).toEqual({ icone: '❔', mot: 'pas encore lisible · figée', detail: null });
    expect(etiquetteValeur(KCD[7], undefined, [8])).toBe('Munitions : valeur illisible, figée');
  });

  it('la raison dite une fois en tête du niveau : le parent qui a échoué, sinon « pas encore », puis « illisible »', () => {
    // Sous « pc coords » allumé, avant les 60 s : « pas encore lisible » ; après (confirmées) : illisibles (pluriel).
    expect(ligneIllisibles(KCD, 1, new Set())).toBe(PAS_ENCORE_LISIBLE);
    expect(PAS_ENCORE_LISIBLE).toBe('Valeur pas encore lisible : joue un peu, puis reviens.');
    expect(ligneIllisibles(KCD, 1, new Set(), [2])).toBe(PAS_ENCORE_LISIBLE);
    expect(ligneIllisibles(KCD, 1, new Set(), [2, 3])).toBe(ILLISIBLES);
    // Sous « stats » refusé (resté coupé) : c'est lui qui est nommé.
    expect(ligneIllisibles(KCD, 4, new Set([4]))).toBe('« stats » n’a pas pu s’allumer, donc ces valeurs ne se lisent pas.');
    // Sous « stats » seulement coupé : rien ici, la ligne 🔒 le dit déjà (une seule ligne, m4).
    expect(ligneIllisibles(KCD, 4, new Set())).toBeNull();
    expect(enteteParent(KCD, 4)).toBe('🔒 Ces triches s’allument avec « stats » : A sur l’une d’elles l’allume d’abord.');
    // À la racine : sans script au-dessus.
    expect(ligneIllisibles([KCD[5]], null, new Set(), [6])).toBe(ILLISIBLE_UNE);
    expect(ILLISIBLE_UNE).toBe('Valeur illisible : cette triche ne trouve pas ce qu’elle cherche dans le jeu.');
    // Aucune valeur « ?? » au niveau : rien.
    expect(ligneIllisibles(TABLE, 3, new Set())).toBeNull();
    // Jamais « version du jeu » sur une ligne : seul le message d'ensemble en parle.
    for (const t of [ligneIllisibles(KCD, 1, new Set()), ligneIllisibles(KCD, 4, new Set([4])), ILLISIBLE_UNE, PAS_ENCORE_LISIBLE]) expect(t).not.toContain('version');
    expect(AUTRE_VERSION).toBe('⚠ Ces triches semblent faites pour une autre version du jeu : beaucoup ne marchent pas.');
  });
});

describe('Un toast d’échec ne sort qu’une fois (lot 0.261.1)', () => {
  it('la même entrée et le même texte, en moins d’1 s, ne sont dits qu’une fois', () => {
    const dire = antiDoublon();
    expect(dire(4, '« A » n’a pas marché', 1000)).toBe(true);
    expect(dire(4, '« A » n’a pas marché', 1500)).toBe(false);
    expect(dire(5, '« A » n’a pas marché', 1500)).toBe(true); // une autre entrée
    expect(dire(4, '« B » n’a pas marché', 1600)).toBe(true); // un autre texte
    expect(dire(4, '« A » n’a pas marché', 2000)).toBe(true); // 1 s plus tard
    // Une nouvelle instance (écran rouvert) repart de zéro.
    expect(antiDoublon()(4, '« A » n’a pas marché', 2001)).toBe(true);
  });

  it('un A qui rebondit sur la même entrée juste après sa commande ne relance rien', () => {
    expect(rebond(null, 4, 1000)).toBe(false);
    expect(rebond({ id: 4, fin: 1000 }, 4, 1300)).toBe(true);
    expect(rebond({ id: 4, fin: 1000 }, 5, 1300)).toBe(false);
    expect(rebond({ id: 4, fin: 1000 }, 4, 1600)).toBe(false);
  });
});

describe('Les relectures de l’écran (lot 0.261.1 : les noms français basculent seuls)', () => {
  const o = (x: Partial<Parameters<typeof prochaineRelecture>[0]>) => prochaineRelecture({ etat: 'pret', nomsEnRecherche: false, preparations: 0, nomsDepuis: null, maintenant: 0, ...x });
  it('toutes les secondes tant que les noms sont cherchés, 15 s au plus ; Cheat Engine qui se prépare, 40 fois au plus', () => {
    expect(o({})).toBeNull();
    // La recherche dure plus de 6 s (l'ancienne relecture unique ne suffisait pas) : relu chaque seconde jusqu'à 15 s.
    for (const t of [0, 1000, 6000, 7000, 14999]) expect(o({ nomsEnRecherche: true, nomsDepuis: 0, maintenant: t })).toBe(1000);
    expect(o({ nomsEnRecherche: true, nomsDepuis: 0, maintenant: 15000 })).toBeNull();
    // Les noms sont arrivés (le cœur ne dit plus « en recherche ») : plus de relecture.
    expect(o({ nomsEnRecherche: false, nomsDepuis: 0, maintenant: 2000 })).toBeNull();
    expect(o({ etat: 'prepare', preparations: 39 })).toBe(1000);
    expect(o({ etat: 'prepare', preparations: 40 })).toBeNull();
    expect(o({ etat: 'ferme', nomsEnRecherche: true, nomsDepuis: 0 })).toBeNull();
  });
});

describe('Une seule ligne « 🧰 Cheat Engine » : l’écran propose ce qui convient (lot 0.261.1)', () => {
  const v = (etat: string, ce_ouvert: boolean, message: string | null = null) => ({ etat, ce_ouvert, message });
  it('Cheat Engine fermé : « Ouvrir les triches » si une table est posée, et « Ouvrir Cheat Engine seul »', () => {
    expect(propositionsCe(v('aucune', false), true, true)).toEqual({ texte: AUCUNE_TABLE, fermer: false, ouvrir: true, seul: true });
    expect(propositionsCe(v('aucune', false), false, true)).toEqual({ texte: AUCUNE_POSEE, fermer: false, ouvrir: false, seul: true });
    expect(propositionsCe(v('ferme', false, 'msg'), true, true)).toEqual({ texte: 'msg', fermer: false, ouvrir: true, seul: true });
    expect(propositionsCe(v('ferme', false), false, true).texte).toBe(CE_FERME);
  });
  it('Cheat Engine ouvert sans triches : pas de « seul » ; lien coupé : « Fermer » ; sans Cheat Engine : rien', () => {
    expect(propositionsCe(v('aucune', true), true, true)).toEqual({ texte: CE_SANS_TRICHES, fermer: false, ouvrir: true, seul: false });
    expect(propositionsCe(v('aucune', true), false, true)).toEqual({ texte: AUCUNE_POSEE, fermer: false, ouvrir: false, seul: false });
    expect(propositionsCe(v('coupe', true, 'coupé'), true, true)).toEqual({ texte: 'coupé', fermer: true, ouvrir: false, seul: false });
    expect(propositionsCe(v('sans_canal', true, 'x'), true, true)).toMatchObject({ ouvrir: false, seul: false });
    expect(propositionsCe(v('aucune', false), true, false)).toMatchObject({ ouvrir: false, seul: false });
    expect(propositionsCe(v('pret', true), true, true)).toEqual({ texte: null, fermer: false, ouvrir: false, seul: false });
    expect(OUVRIR_SEUL).toBe('🧰 Ouvrir Cheat Engine seul');
  });
});

describe('Les valeurs ◀ ▶ (±1, LB / RB ±100)', () => {
  it('garde les décimales lues et ne rend que des nombres que le cœur accepte', () => {
    expect(valeurSuivante('100', 1)).toBe('101');
    expect(valeurSuivante('100', -100)).toBe('0');
    expect(valeurSuivante('0', -1)).toBe('-1');
    expect(valeurSuivante(' 98.5 ', 1)).toBe('99.5');
    expect(valeurSuivante('98,25', 100)).toBe('198.25');
    // Pas un nombre (une valeur texte se fige seulement), ou trop grand une fois changé.
    for (const v of ['', '??', 'abc', '1e5', null, undefined, '999999999999999']) {
      expect(valeurSuivante(v, 1)).toBeNull();
    }
    // Lot 0.261.1 : le nombre seul (les flèches sont à part, dans la ligne, autour de lui).
    expect(texteValeur('100')).toBe('100');
    expect(texteValeur(null)).toBe('?');
    expect(texteValeur('102', true)).toBe('102 …');
    // Un lecteur d'écran : le nom, le nombre, figée ou libre (jamais « pressé »).
    expect(etiquetteValeur(TABLE[5])).toBe('Argent : 100, figée');
    expect(etiquetteValeur(TABLE[3], '102')).toBe('Force : 102 (pas encore envoyé), libre');
  });
});

describe('Les erreurs à l’écran : jamais un motif brut', () => {
  it('la phrase d’un refus du cœur, sinon une phrase simple', () => {
    expect(messageErreurCe({ sorte: 'refus', motif: 'Cheat Engine met du temps à répondre.' })).toBe('Cheat Engine met du temps à répondre.');
    expect(messageErreurCe({ sorte: 'disque', motif: 'os error 5 at C:\\x' })).toBe('Cheat Engine n’a pas pu faire cette action.');
    expect(messageErreurCe(new Error('TypeError: undefined'), 'Autre.')).toBe('Autre.');
    expect(messageErreurCe(null)).toBe('Cheat Engine n’a pas pu faire cette action.');
  });
});

describe('La file des valeurs ◀ ▶', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  function essai(occupe = () => false) {
    const envois: [number, string, boolean][] = [];
    const vus: Record<number, string>[] = [];
    const relus: number[] = [];
    let repondre: ((r: { valeur: string; actif: boolean } | null) => void) | null = null;
    let lent = false;
    const f = fileValeurs({
      envoyer: (id, nombre, silencieux) => {
        envois.push([id, nombre, silencieux]);
        if (lent) return new Promise((r) => (repondre = r));
        return Promise.resolve({ valeur: nombre, actif: id === 6 });
      },
      occupe,
      changement: (a) => vus.push(a),
      apresEnvoi: (id) => relus.push(id),
    });
    return { f, envois, vus, relus, lent: () => (lent = true), repondre: (v: { valeur: string; actif: boolean } | null) => repondre?.(v) };
  }

  it('les appuis s’additionnent et partent 600 ms après le dernier, en une seule commande', async () => {
    const t = essai();
    expect(t.f.changer(4, '100', 1)).toBe('101');
    await vi.advanceTimersByTimeAsync(400);
    expect(t.f.changer(4, '100', 100)).toBe('201');
    expect(t.f.attente(4)).toBe('201');
    await vi.advanceTimersByTimeAsync(599);
    expect(t.envois).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(t.envois).toEqual([[4, '201', false]]);
    expect(t.f.attente(4)).toBeUndefined();
    expect(t.relus).toEqual([4]);
    // Pas un nombre : rien en attente.
    expect(t.f.changer(4, 'abc', 1)).toBeNull();
  });

  it('un appui pendant l’envoi s’ajoute au nombre envoyé et part ensuite (jamais « occupé »)', async () => {
    const t = essai();
    t.lent();
    t.f.changer(4, '100', 1);
    await vi.advanceTimersByTimeAsync(600);
    expect(t.envois).toEqual([[4, '101', false]]);
    expect(t.f.changer(4, '100', 1)).toBe('102');
    t.repondre({ valeur: '101', actif: false });
    await vi.advanceTimersByTimeAsync(0);
    expect(t.f.attente(4)).toBe('102');
    await vi.advanceTimersByTimeAsync(300);
    expect(t.envois.map((e) => e[1])).toEqual(['101', '102']);
  });

  it('une activation en route : l’envoi attend', async () => {
    let occupe = true;
    const t = essai(() => occupe);
    t.f.changer(4, '100', 1);
    await vi.advanceTimersByTimeAsync(600);
    expect(t.envois).toEqual([]);
    occupe = false;
    await vi.advanceTimersByTimeAsync(300);
    expect(t.envois).toEqual([[4, '101', false]]);
  });

  it('A juste après ◀ ▶ : le nombre part tout de suite, et sa réponse est rendue', async () => {
    const t = essai();
    t.f.changer(6, '100', -1);
    const r = await t.f.maintenant();
    expect(r).toEqual({ 6: { valeur: '99', actif: true } });
    await vi.advanceTimersByTimeAsync(1000);
    expect(t.envois).toEqual([[6, '99', false]]);
  });

  it('à la fermeture : ce qui attend part une fois, sans message ni boucle, puis plus rien', async () => {
    const t = essai();
    t.f.changer(4, '100', 1);
    await t.f.fermer();
    expect(t.envois).toEqual([[4, '101', true]]);
    expect(t.relus).toEqual([]);
    expect(t.vus.at(-1)).toEqual({});
    expect(t.f.changer(4, '100', 1)).toBeNull();
    await vi.advanceTimersByTimeAsync(5000);
    expect(t.envois.length).toBe(1);
    await t.f.fermer();
    expect(t.envois.length).toBe(1);
    t.f.ouvrir();
    expect(t.f.changer(4, '100', 1)).toBe('101');
  });
});

describe('La table à ouvrir depuis le menu', () => {
  const posee = (cle: string, revision: number, intacte = true): TablePoseeCe => ({ cle, revision, nom: `${cle}-r${revision}-x.CT`, taille: 10, script: false, ce_min: null, intacte });
  const servie = (cle: string, revision: number): TableCeServie => ({ cle, revision, nom_fichier: 'x.CT', taille: 10, sha256: 'a'.repeat(64) });

  it('la version servie posée, sinon une plus ancienne intacte, sinon une table plus servie ; jamais une abîmée', () => {
    expect(tableAOuvrir([posee('ce_1', 2), posee('ce_1', 1)], [servie('ce_1', 2)])?.posee.revision).toBe(2);
    const ancienne = tableAOuvrir([posee('ce_1', 1)], [servie('ce_1', 2)]);
    expect(ancienne?.posee.revision).toBe(1);
    expect(ancienne?.servie?.revision).toBe(2);
    expect(tableAOuvrir([posee('ce_1', 2, false), posee('ce_1', 1)], [servie('ce_1', 2)])?.posee.revision).toBe(1);
    // Hors ligne (liste illisible) : la plus récente posée intacte, sans table servie.
    expect(tableAOuvrir([posee('ce_3', 1), posee('ce_3', 4)], null)).toEqual({ posee: posee('ce_3', 4), servie: null });
    expect(tableAOuvrir([posee('ce_1', 1, false)], null)).toBeNull();
    expect(tableAOuvrir([], [servie('ce_1', 1)])).toBeNull();
  });
});
