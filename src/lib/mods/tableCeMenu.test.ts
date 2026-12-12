import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { EntreeCeVue, TableCeServie, TablePoseeCe } from '$lib/api';
import {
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
  return { id, parent, sorte, actif: false, numerique: sorte === 'valeur', valeur: sorte === 'valeur' ? '100' : null, nom, traduit: true, enfants: 0, ...o };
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
    expect(etatLigne(TABLE[3], TABLE, null, { 4: 'elle ne correspond peut-être pas à ta version du jeu' })).toMatchObject({ icone: '⚠', mot: 'pas marché' });
    expect(etatLigne(TABLE[6], TABLE, null, {})).toEqual({ icone: '✅', mot: 'active', detail: null });
    expect(etatLigne(TABLE[5], TABLE, null, {})).toEqual({ icone: '✅', mot: 'figée', detail: null });
    // Force est sous Compétences (coupé) : le plus proche est nommé.
    // Le nom du parent n'est pas répété sur chaque ligne : il est dit une fois, en tête du niveau.
    expect(etatLigne(TABLE[3], TABLE, null, {})).toEqual({ icone: '🔒', mot: 'libre', detail: null });
    expect(enteteParent(TABLE, 3)).toBe('🔒 Ces triches s’allument avec « Compétences ».');
    expect(enteteParent(TABLE, 2)).toBe('🔒 Ces triches s’allument avec « Base ».');
    expect(enteteParent(TABLE, null)).toBeNull();
    const tousAllumes = TABLE.map((x) => ({ ...x, actif: true }));
    expect(enteteParent(tousAllumes, 3)).toBeNull();
    expect(etatLigne(TABLE[0], TABLE, null, {})).toEqual({ icone: '⬜', mot: 'coupée', detail: null });
  });

  it('le message d’un échec, pour un novice', () => {
    expect(messageEchec('Invincible')).toBe(
      '« Invincible » n’a pas marché : cette triche ne correspond peut-être pas à ta version du jeu. Tes autres triches restent actives.',
    );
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
    expect(texteValeur('100')).toBe('◀ 100 ▶');
    expect(texteValeur(null)).toBe('◀ ? ▶');
    expect(texteValeur('102', true)).toBe('◀ 102 … ▶');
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
