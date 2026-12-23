// Lot LU2b-2 : « 🎁 Tout prendre » des offres Luna, dans le module — la sélection (Amazon et Epic relié, 10 au plus,
// liste figée ; Epic à relier et autres boutiques comptés à part), l'annonce chiffrée, le classement du bilan, le toast
// court, l'arrêt au PREMIER signal anormal (dont un clic sans preuve), le profil revérifié avant chaque offre
// (aller-retour A → B → A compris), « ⏹ Arrêter » entre deux offres et pendant une offre (et ses relances), le clic
// manuel refusé pendant la boucle, le verrou, le numéro de passage, et le journal (des nombres seulement).
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { CompteursLotLuna, EtapeLotLuna, ListeLuna, OffreLuna, RecuperationLuna } from '$lib/api';

const { recuperer, annuler, noterLot, toast, confirmer } = vi.hoisted(() => ({
  recuperer: vi.fn<(p: string, l: string) => Promise<RecuperationLuna>>(),
  annuler: vi.fn<(p: string) => Promise<boolean>>(),
  noterLot: vi.fn<(p: string, e: EtapeLotLuna, c: CompteursLotLuna) => Promise<void>>(),
  toast: vi.fn(),
  confirmer: vi.fn<(t: string, o?: Record<string, unknown>) => Promise<boolean>>(),
}));
const profil = { id: 'seb' as string | null, ouvertures: 1 };
vi.mock('$lib/api', () => ({
  api: {
    gratuitsLunaRecuperer: (p: string, l: string) => recuperer(p, l),
    gratuitsLunaRecuperationAnnuler: (p: string) => annuler(p),
    gratuitsLunaLotNoter: (p: string, e: EtapeLotLuna, c: CompteursLotLuna) => noterLot(p, e, c),
  },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: {
    get profilOuvert() {
      return profil.id ? { id: profil.id } : null;
    },
    get ouvertures() {
      return profil.ouvertures;
    },
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a), confirmer: (t: string, o?: Record<string, unknown>) => confirmer(t, o) }));
vi.mock('$lib/boutiques/gratuits.svelte', () => ({ noterConnexion: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

import {
  annonceToutPrendre,
  arreterToutPrendreLuna,
  bilanLot,
  classerResultat,
  compteursLot,
  ligneEtatLuna,
  ligneLot,
  lireOffresLuna,
  lotLunaEnCours,
  luna,
  messageRienAPrendre,
  minutesAnnoncees,
  progresLot,
  recupererOffreLuna,
  recupererPourLot,
  reglagesArretLuna,
  selectionToutPrendre,
  signalAnormal,
  TEXTE_ENVOYE_EPIC,
  texteBarreLot,
  texteHorsPassage,
  texteRecuperation,
  toastLot,
  toutPrendreLuna,
  type LotLuna,
} from './luna.svelte';

const UUID = '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b';
const lien = (nom: string) => `https://luna.amazon.fr/claims/${nom}/dp/amzn1.pg.item.${UUID}`;
const o = (titre: string, autre: Partial<OffreLuna> = {}): OffreLuna => ({
  titre,
  image: null,
  boutique: 'amazon',
  etat: 'a_recuperer',
  lien: lien(titre.toLowerCase().replace(/[^a-z0-9]+/g, '-')),
  date_limite: null,
  boutique_supposee: null,
  boutique_confirmee: null,
  epic_non_relie: false,
  ...autre,
});
const liste = (offres: OffreLuna[]): ListeLuna => ({ lu_le: 1, prime: true, offres });
const ok = (r: Partial<RecuperationLuna> = {}): RecuperationLuna => ({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: null, ...r });

/** Une récupération qui ne finit que quand le test le dit. */
function enAttente() {
  let fin!: (r: RecuperationLuna) => void;
  recuperer.mockImplementationOnce(() => new Promise((v) => (fin = v)));
  return (r: RecuperationLuna) => fin(r);
}

async function attendre() {
  for (let i = 0; i < 10; i++) await Promise.resolve();
}

beforeEach(() => {
  profil.id = 'seb';
  profil.ouvertures = 1;
  luna.profil = 'seb';
  luna.liste = null;
  luna.etat = 'lue';
  luna.motif = null;
  luna.cartes = null;
  luna.recup = {};
  luna.recupClics = {};
  luna.derniere = null;
  luna.lot = null;
  recuperer.mockReset();
  annuler.mockReset().mockResolvedValue(true);
  noterLot.mockReset().mockResolvedValue();
  toast.mockReset();
  confirmer.mockReset().mockResolvedValue(true);
  reglagesArretLuna.pauseMs = 1;
  reglagesArretLuna.essais = 40;
});

describe('la sélection de « Tout prendre »', () => {
  it('Amazon et Epic relié de « À récupérer », date limite d’abord, 10 au plus ; Epic non relié à part ; GOG, Legacy, inconnue = à la main ; jamais le nuage ni le déjà pris', () => {
    const douze = Array.from({ length: 12 }, (_, i) => o(`Jeu ${String(i + 1).padStart(2, '0')}`, i % 3 === 0 ? { boutique: 'inconnue', boutique_supposee: 'epic' } : {}));
    const l = liste([
      ...douze,
      o('Bientôt fini', { date_limite: '2027-01-02' }),
      o('Gog', { boutique: 'gog' }),
      o('Legacy', { boutique: 'legacy' }),
      o('Sans boutique', { boutique: 'inconnue' }),
      o('Epic pas relié', { boutique: 'epic', epic_non_relie: true }),
      o('Nuage', { boutique: 'luna', etat: 'jouer' }),
      o('Pris', { etat: 'recupere' }),
    ]);
    const s = selectionToutPrendre(l);
    expect(s.offres).toHaveLength(10);
    expect(s.offres[0].titre).toBe('Bientôt fini');
    expect(s.offres.map((x) => x.titre)).not.toContain('Nuage');
    expect(s.offres.every((x) => x.boutique === 'amazon' || x.boutique === 'epic')).toBe(true);
    expect(s.amazon + s.epic).toBe(10);
    expect(s.auDela).toBe(3);
    expect(s.epicARelier).toBe(1);
    expect(s.aLaMain).toBe(3);
    // Le plafond se règle (mais 10 par défaut).
    expect(selectionToutPrendre(l, 2).offres).toHaveLength(2);
    expect(selectionToutPrendre(l, 2).auDela).toBe(11);
  });

  it('la liste est FIGÉE au départ : la changer ensuite ne change pas la sélection', () => {
    const a = o('A');
    const s = selectionToutPrendre(liste([a]));
    a.lien = lien('autre');
    a.titre = 'Changé';
    expect(s.offres[0]).toMatchObject({ lien: lien('a'), titre: 'A', boutique: 'amazon' });
    expect(s.offres[0].offre.lien).toBe(lien('a'));
  });

  it('rien sans liste, sans Prime, ou sans offre récupérable', () => {
    expect(selectionToutPrendre(null).offres).toEqual([]);
    expect(selectionToutPrendre({ ...liste([o('A')]), prime: false }).offres).toEqual([]);
    const s = selectionToutPrendre(liste([o('Gog', { boutique: 'gog' })]));
    expect(annonceToutPrendre(s)).toBeNull();
    expect(messageRienAPrendre(null, s)).toBe('Les offres n’ont pas encore été lues : appuie sur « 🔄 Relire » d’abord.');
    expect(messageRienAPrendre({ ...liste([]), prime: false }, s)).toContain('pas abonné à Prime');
    expect(messageRienAPrendre(liste([o('Gog', { boutique: 'gog' })]), s)).toBe('🎁 Rien que Frogtend sache récupérer tout seul : 1 offre GOG (ou d’une autre boutique) reste à faire à la main.');
    const epic = selectionToutPrendre(liste([o('E', { boutique: 'epic', epic_non_relie: true })]));
    expect(messageRienAPrendre(liste([]), epic)).toBe('🎁 Rien que Frogtend sache récupérer tout seul : 1 offre Epic attend que tu relies ton compte Epic à Amazon.');
    expect(messageRienAPrendre(liste([]), selectionToutPrendre(liste([])))).toBe('Rien à récupérer pour l’instant.');
  });

  it('ce qui reste hors du passage : les offres Epic à relier, puis les autres boutiques', () => {
    expect(texteHorsPassage(0, 0)).toBe('');
    expect(texteHorsPassage(2, 3)).toBe(
      '2 offres Epic attendent que tu relies ton compte Epic à Amazon ; 3 offres GOG (ou d’une autre boutique) restent à faire à la main.',
    );
    expect(texteHorsPassage(1, 0)).toBe('1 offre Epic attend que tu relies ton compte Epic à Amazon.');
  });
});

describe('l’annonce chiffrée', () => {
  it('« N jeux à prendre (x Amazon, y Epic), environ M minutes », ce qui reste hors du passage, Epic, et « ⏹ Arrêter »', () => {
    const s = selectionToutPrendre(liste([o('A'), o('B'), o('C', { boutique: 'epic' }), o('Gog', { boutique: 'gog' }), o('E', { boutique: 'epic', epic_non_relie: true })]));
    expect(minutesAnnoncees(3)).toBe(5);
    expect(minutesAnnoncees(1)).toBe(2);
    expect(minutesAnnoncees(10)).toBe(15);
    expect(annonceToutPrendre(s)).toEqual({
      titre: '🎁 Tout prendre : 3 jeux',
      libelleValider: '🎁 Tout prendre (3)',
      message: [
        '3 jeux à prendre (2 Amazon, 1 Epic), environ 5 minutes. Frogtend les prend un par un, sans rien t’afficher.',
        '1 offre Epic attend que tu relies ton compte Epic à Amazon ; 1 offre GOG (ou d’une autre boutique) reste à faire à la main. Frogtend n’y touche pas.',
        'Les jeux Epic sont envoyés à Epic : ils apparaîtront dans ta ludothèque quand le lanceur Epic les aura vus.',
        'Frogtend s’arrête au premier souci, et tu peux l’arrêter à tout moment avec « ⏹ Arrêter ».',
      ].join('\n'),
    });
    expect(annonceToutPrendre(s)!.message).not.toMatch(/biblioth/i);
  });

  it('au-delà du plafond : les 10 premiers, et le dire', () => {
    const s = selectionToutPrendre(liste(Array.from({ length: 13 }, (_, i) => o(`J${i}`))));
    const a = annonceToutPrendre(s)!;
    expect(a.titre).toBe('🎁 Tout prendre : 10 jeux');
    expect(a.message).toContain('10 jeux à prendre (10 Amazon), environ 15 minutes.');
    expect(a.message).toContain('Il y en a 13 : Frogtend prend les 10 premiers (la date limite la plus proche d’abord). Relance « Tout prendre » ensuite pour les 3 autres.');
    expect(a.message).not.toContain('Epic');
    const une = annonceToutPrendre(selectionToutPrendre(liste([o('A')])))!;
    expect(une.message.split('\n')[0]).toBe('1 jeu à prendre (1 Amazon), environ 2 minutes. Frogtend le prend, sans rien t’afficher.');
  });
});

describe('le classement et l’arrêt au premier signal anormal', () => {
  it('chaque résultat a sa classe ; après un clic, tout ce qui n’est pas prouvé est « à vérifier »', () => {
    expect(classerResultat('recupere', 1, 'amazon')).toBe('recuperee');
    expect(classerResultat('recupere', 1, 'epic')).toBe('envoyee_epic');
    expect(classerResultat('deja_recupere', 0, 'epic')).toBe('deja');
    expect(classerResultat('epic_non_relie', 0, 'epic')).toBe('epic_a_relier');
    expect(classerResultat('autre_boutique', 0, 'gog')).toBe('a_la_main');
    expect(classerResultat('annule', 0, 'amazon')).toBe('non_tentee');
    for (const r of ['expiree', 'deconnecte', 'page_changee', 'etape_inconnue', 'delai', 'hors_ligne', 'erreur'] as const) {
      expect(classerResultat(r, 0, 'amazon'), r).toBe('echec');
    }
    for (const r of ['etape_inconnue', 'page_changee', 'delai', 'annule', 'deconnecte', 'erreur'] as const) {
      expect(classerResultat(r, 1, 'amazon'), r).toBe('a_verifier');
    }
  });

  it('s’arrête sur page changée, étape inconnue, déconnecté, hors ligne, délai, erreur, annulé, et TOUT clic sans preuve', () => {
    for (const r of ['recupere', 'deja_recupere', 'expiree', 'epic_non_relie', 'autre_boutique'] as const) expect(signalAnormal(r, 0), r).toBe(false);
    expect(signalAnormal('recupere', 1)).toBe(false);
    for (const r of ['page_changee', 'etape_inconnue', 'deconnecte', 'hors_ligne', 'delai', 'erreur', 'annule'] as const) expect(signalAnormal(r, 0), r).toBe(true);
    // Un clic fait sans preuve : on n'enchaîne jamais après, même sur un résultat d'ordinaire bénin.
    for (const r of ['etape_inconnue', 'expiree', 'epic_non_relie', 'autre_boutique'] as const) expect(signalAnormal(r, 1), r).toBe(true);
  });
});

describe('le bilan', () => {
  const lot = (autre: Partial<LotLuna>): LotLuna => ({
    numero: 1,
    profil: 'seb',
    ouverture: 1,
    offres: ['A', 'B', 'C', 'D', 'E'].map((t) => ({ lien: lien(t), titre: t, boutique: 'amazon' as const, offre: o(t) })),
    amazon: 4,
    epic: 1,
    auDela: 0,
    epicARelier: 1,
    aLaMain: 2,
    rang: 0,
    classes: [],
    enCours: false,
    arret: null,
    signal: null,
    ...autre,
  });

  it('détaillé dans la ligne d’état : récupérées, envoyées à Epic, à vérifier, pas essayées, puis Epic à relier et à la main ; jamais « rien n’a été fait »', () => {
    const l = lot({ classes: ['recuperee', 'envoyee_epic', 'a_verifier'], arret: 'signal', signal: { titre: 'C', etat: 'etape_inconnue' }, rang: 2 });
    expect(compteursLot(l)).toEqual({ offres: 5, amazon: 4, epic: 1, recuperees: 1, envoyees_epic: 1, deja: 0, a_verifier: 1, epic_a_relier: 1, a_la_main: 2, echecs: 0, non_tentees: 2 });
    const b = bilanLot(l);
    expect(b.ton).toBe('warn');
    expect(b.texte).toBe(
      '⚠ « Tout prendre » s’est arrêté au premier souci (« C ») : 1 récupérée sur Amazon, 1 envoyée à Epic, 1 à vérifier, 2 pas essayées. ' +
        'Frogtend a cliqué « Obtenir le jeu » sans pouvoir vérifier le résultat de l’une d’entre elles : relis les offres pour voir si le jeu est récupéré. ' +
        'Le détail est sur la carte de cette offre. ' +
        '1 offre Epic attend que tu relies ton compte Epic à Amazon ; 2 offres GOG (ou d’une autre boutique) restent à faire à la main. ' +
        'Les jeux envoyés à Epic apparaîtront dans ta ludothèque quand le lanceur Epic les aura vus.',
    );
    expect(b.texte).not.toContain('rien n’a été');
    expect(b.texte).not.toMatch(/biblioth/i);
    // Le toast, lui, est COURT et reste affiché (souci).
    expect(toastLot(l)).toEqual({ texte: '⚠ Tout prendre arrêté sur « C » : regarde la page des offres.', type: 'alerte', garder: true });
    // Une offre Epic à relier vue sur sa fiche pendant le passage s'ajoute aux autres.
    expect(compteursLot(lot({ classes: ['epic_a_relier'] })).epic_a_relier).toBe(2);
  });

  it('fini sans souci : ✅ ; arrêté à la demande : ⏹ ; au-delà du plafond : « relance » ; aucun jeu pris', () => {
    const fini = lot({ classes: ['recuperee', 'recuperee', 'deja', 'recuperee', 'recuperee'], aLaMain: 0, epicARelier: 0, auDela: 3 });
    expect(bilanLot(fini)).toEqual({ texte: '✅ « Tout prendre » est fini : 4 récupérées sur Amazon, 1 déjà prise. 3 autres offres attendent : relance « Tout prendre ».', ton: 'ok' });
    expect(toastLot(fini)).toEqual({ texte: '✅ Tout prendre fini : 4 récupérées.', type: 'ok', garder: false });
    const arrete = lot({ classes: ['recuperee', 'non_tentee'], aLaMain: 0, epicARelier: 0, arret: 'demande' });
    expect(bilanLot(arrete)).toEqual({ texte: '⏹ « Tout prendre » arrêté à ta demande : 1 récupérée sur Amazon, 4 pas essayées.', ton: 'neutre' });
    expect(toastLot(arrete)).toEqual({ texte: '⏹ Tout prendre arrêté : 1 récupérée.', type: 'neutre', garder: false });
    const occupe = lot({ classes: ['echec'], aLaMain: 0, epicARelier: 0, arret: 'occupe' });
    expect(bilanLot(occupe).texte).toContain('Luna était occupée');
    expect(toastLot(occupe)).toEqual({ texte: '⚠ Tout prendre arrêté : Luna était occupée. Regarde la page des offres.', type: 'alerte', garder: true });
    const echec = lot({ offres: [], classes: [], aLaMain: 0, epicARelier: 0 });
    expect(bilanLot(echec).texte).toBe('✅ « Tout prendre » est fini : aucun jeu pris.');
    const souci = lot({ classes: ['echec', 'envoyee_epic'], aLaMain: 0, epicARelier: 0 });
    expect(toastLot(souci)).toEqual({ texte: '⚠ Tout prendre fini (1 envoyée à Epic), avec des soucis : regarde la page des offres.', type: 'alerte', garder: true });
  });

  it('la ligne d’état : « ⏳ 2 sur 5 : « B »… » et la barre pendant ; le bilan après ; « Se connecter » si l’arrêt vient d’une déconnexion', () => {
    const pendant = lot({ enCours: true, rang: 1, classes: ['recuperee'] });
    expect(ligneLot(pendant)).toEqual({ texte: '⏳ 2 sur 5 : « B »… (une minute et demie au plus par offre)', ton: 'neutre', connexion: false });
    expect(progresLot(pendant)).toBe(20);
    expect(texteBarreLot(pendant)).toBe('1 offre faite sur 5');
    expect(texteBarreLot({ ...pendant, classes: ['recuperee', 'deja'] })).toBe('2 offres faites sur 5');
    expect(ligneLot({ ...pendant, arret: 'demande' })!.texte).toBe('⏹ Arrêt demandé : Frogtend arrête « B »…');
    // La ligne d'état de la page : le passage d'abord (avant une récupération annoncée), sauf pendant une lecture.
    const l = ligneEtatLuna('lue', null, false, null, null, { titre: 'X', etat: 'recupere', boutique: 'amazon', clics: 1 }, ligneLot(pendant));
    expect(l.texte).toBe('⏳ 2 sur 5 : « B »… (une minute et demie au plus par offre)');
    const deco = ligneLot(lot({ classes: ['echec'], arret: 'signal', signal: { titre: 'A', etat: 'deconnecte' } }))!;
    expect(deco.connexion).toBe(true);
    expect(ligneEtatLuna('lue', null, false, null, null, null, deco).connexion).toBe(true);
    expect(ligneEtatLuna('lue', null, true, null, null, null, deco).connexion).toBe(false);
    expect(ligneLot(null)).toBeNull();
    expect(progresLot(null)).toBe(0);
  });

  it('Epic récupéré : « Envoyé à Epic », il apparaîtra quand le lanceur Epic l’aura vu (jamais « bibliothèque »)', () => {
    expect(TEXTE_ENVOYE_EPIC).toBe('✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.');
    expect(texteRecuperation('recupere', 'epic')).toEqual({ texte: TEXTE_ENVOYE_EPIC, ton: 'ok' });
  });
});

describe('le passage, offre par offre', () => {
  const A = o('A');
  const B = o('B', { boutique: 'epic' });
  const C = o('C');

  it('l’annonce d’abord ; puis les offres figées une par une, sans toast par offre ; le bilan (ligne détaillée + toast court) ; le journal', async () => {
    luna.liste = liste([A, B, C, o('Gog', { boutique: 'gog' })]);
    recuperer.mockResolvedValueOnce(ok()).mockResolvedValueOnce(ok({ boutique: 'epic' })).mockResolvedValueOnce(ok({ resultat: 'deja_recupere', clics: 0 }));
    const apres = vi.fn();
    await toutPrendreLuna(apres);
    expect(confirmer).toHaveBeenCalledTimes(1);
    expect(confirmer.mock.calls[0][0]).toBe('🎁 Tout prendre : 3 jeux');
    expect(confirmer.mock.calls[0][1]).toMatchObject({ libelleValider: '🎁 Tout prendre (3)', libelleAnnuler: 'Annuler' });
    expect(apres).toHaveBeenCalledTimes(1);
    expect(recuperer.mock.calls).toEqual([
      ['seb', A.lien],
      ['seb', B.lien],
      ['seb', C.lien],
    ]);
    expect(luna.lot).toMatchObject({ enCours: false, arret: null, classes: ['recuperee', 'envoyee_epic', 'deja'] });
    expect(lotLunaEnCours()).toBe(false);
    // Un seul toast, court : le bilan (aucun toast « Récupéré » par offre).
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast.mock.calls[0]).toEqual(['✅ Tout prendre fini : 1 récupérée, 1 envoyée à Epic.', 'ok', { jusquaFermeture: false }]);
    // Le détail est dans la ligne d'état.
    const ligne = ligneEtatLuna('lue', null, false, null, null, null, ligneLot(luna.lot));
    expect(ligne.ton).toBe('ok');
    expect(ligne.texte).toBe(
      '✅ « Tout prendre » est fini : 1 récupérée sur Amazon, 1 envoyée à Epic, 1 déjà prise. 1 offre GOG (ou d’une autre boutique) reste à faire à la main. Les jeux envoyés à Epic apparaîtront dans ta ludothèque quand le lanceur Epic les aura vus.',
    );
    // Le journal : début et fin, des nombres seulement (jamais un titre).
    expect(noterLot.mock.calls.map((c) => c[1])).toEqual(['debut', 'termine']);
    expect(noterLot.mock.calls[1][2]).toEqual({ offres: 3, amazon: 2, epic: 1, recuperees: 1, envoyees_epic: 1, deja: 1, a_verifier: 0, epic_a_relier: 0, a_la_main: 1, echecs: 0, non_tentees: 0 });
    expect(JSON.stringify(noterLot.mock.calls)).not.toMatch(/"A"|"B"|"C"|Gog/);
  });

  it('« Annuler » dans l’annonce : rien ne part', async () => {
    luna.liste = liste([A]);
    confirmer.mockResolvedValue(false);
    await toutPrendreLuna();
    expect(recuperer).not.toHaveBeenCalled();
    expect(luna.lot).toBeNull();
    expect(noterLot).not.toHaveBeenCalled();
  });

  it('s’arrête au PREMIER signal anormal : un clic sans preuve, et la suite n’est jamais tentée ; le toast reste affiché', async () => {
    luna.liste = liste([A, B, C]);
    recuperer.mockResolvedValueOnce(ok()).mockResolvedValueOnce(ok({ resultat: 'etape_inconnue', boutique: 'epic', clics: 1 }));
    await toutPrendreLuna();
    expect(recuperer).toHaveBeenCalledTimes(2);
    expect(luna.lot).toMatchObject({ arret: 'signal', signal: { titre: 'B', etat: 'etape_inconnue' }, classes: ['recuperee', 'a_verifier'] });
    expect(toast.mock.calls.at(-1)).toEqual(['⚠ Tout prendre arrêté sur « B » : regarde la page des offres.', 'alerte', { jusquaFermeture: true }]);
    expect(ligneLot(luna.lot)!.texte).toContain('⚠ « Tout prendre » s’est arrêté au premier souci (« B ») : 1 récupérée sur Amazon, 1 à vérifier, 1 pas essayée.');
    expect(noterLot.mock.calls.at(-1)![1]).toBe('arret-signal');
  });

  it('s’arrête aussi sur une page changée (mot interdit, fiche non reconnue), une déconnexion, hors ligne, sans clic', async () => {
    for (const resultat of ['page_changee', 'deconnecte', 'hors_ligne', 'etape_inconnue', 'delai'] as const) {
      luna.lot = null;
      luna.recup = {};
      luna.liste = liste([A, B]);
      recuperer.mockReset().mockResolvedValueOnce(ok({ resultat, clics: 0 }));
      await toutPrendreLuna();
      expect(recuperer, resultat).toHaveBeenCalledTimes(1);
      expect(luna.lot!.arret, resultat).toBe('signal');
      expect(luna.lot!.classes, resultat).toEqual(['echec']);
    }
    // Un refus du cœur (erreur) aussi.
    luna.lot = null;
    luna.recup = {};
    recuperer.mockReset().mockRejectedValueOnce({ sorte: 'refus', motif: 'non' });
    await toutPrendreLuna();
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(luna.lot!.signal).toEqual({ titre: 'A', etat: 'erreur' });
  });

  it('continue après une offre terminée, d’une autre boutique, ou Epic non relié (lues sur la fiche, sans clic)', async () => {
    const D = o('D');
    luna.liste = liste([A, B, C, D]);
    recuperer
      .mockResolvedValueOnce(ok({ resultat: 'expiree', clics: 0 }))
      .mockResolvedValueOnce(ok({ resultat: 'epic_non_relie', boutique: 'epic', clics: 0 }))
      .mockResolvedValueOnce(ok({ resultat: 'autre_boutique', boutique: 'gog', clics: 0 }))
      .mockResolvedValueOnce(ok());
    await toutPrendreLuna();
    expect(recuperer).toHaveBeenCalledTimes(4);
    expect(luna.lot!.classes).toEqual(['echec', 'epic_a_relier', 'a_la_main', 'recuperee']);
    expect(luna.lot!.arret).toBeNull();
  });

  it('une offre déjà prise entre-temps (liste à jour) n’est pas retentée', async () => {
    luna.liste = liste([A, B, C]);
    recuperer.mockResolvedValueOnce(ok({ liste: liste([{ ...A, etat: 'recupere' }, { ...B, etat: 'recupere' }, C]) })).mockResolvedValueOnce(ok());
    await toutPrendreLuna();
    expect(recuperer.mock.calls.map((c) => c[1])).toEqual([A.lien, C.lien]);
    expect(luna.lot!.classes).toEqual(['recuperee', 'deja', 'recuperee']);
  });

  it('le profil est revérifié avant CHAQUE offre : changé, tout s’arrête et rien n’est montré à l’autre', async () => {
    luna.liste = liste([A, B, C]);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    expect(recuperer).toHaveBeenCalledTimes(1);
    profil.id = 'lea';
    fin(ok());
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(toast).not.toHaveBeenCalled();
    expect(noterLot.mock.calls.at(-1)![1]).toBe('arret-profil');
    // Un autre profil ouvert PENDANT l'annonce : rien ne part après le oui.
    profil.id = 'seb';
    luna.lot = null;
    recuperer.mockReset();
    confirmer.mockImplementationOnce(async () => {
      profil.id = 'lea';
      return true;
    });
    await toutPrendreLuna();
    expect(recuperer).not.toHaveBeenCalled();
    expect(luna.lot).toBeNull();
  });

  it('un aller-retour de profil (A → B → A) pendant une offre arrête le passage, même revenu sur A', async () => {
    luna.liste = liste([A, B, C]);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    // Léa ouvre son profil, puis Seb revient : le profil ouvert est redevenu « seb », mais deux ouvertures ont eu lieu.
    profil.ouvertures += 2;
    fin(ok());
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(luna.lot!.arret).toBe('profil');
    expect(toast).not.toHaveBeenCalled();
    // Pendant l'annonce aussi.
    luna.lot = null;
    recuperer.mockReset();
    confirmer.mockImplementationOnce(async () => {
      profil.ouvertures += 2;
      return true;
    });
    await toutPrendreLuna();
    expect(recuperer).not.toHaveBeenCalled();
    expect(luna.lot).toBeNull();
    // Pendant la DERNIÈRE offre : arrêté aussi, sans bilan pour personne.
    luna.lot = null;
    luna.liste = liste([A]);
    const fin2 = enAttente();
    const p2 = toutPrendreLuna();
    await attendre();
    profil.ouvertures += 2;
    fin2(ok());
    await p2;
    expect(luna.lot!.arret).toBe('profil');
    expect(toast).not.toHaveBeenCalled();
  });

  it('la récupération de la boucle refuse d’entrer si le profil du passage a changé (même revenu) : rien ne part', async () => {
    luna.liste = liste([A]);
    expect(await recupererPourLot(A, { profil: 'lea', ouverture: 1 })).toBeNull();
    expect(await recupererPourLot(A, { profil: 'seb', ouverture: 0 })).toBeNull();
    profil.id = 'lea';
    expect(await recupererPourLot(A, { profil: 'seb', ouverture: 1 })).toBeNull();
    expect(recuperer).not.toHaveBeenCalled();
    // Le module n'a rien oublié pour autant (le refus vient AVANT suivreLeProfil).
    expect(luna.profil).toBe('seb');
    profil.id = 'seb';
    recuperer.mockResolvedValue(ok());
    expect(await recupererPourLot(A, { profil: 'seb', ouverture: 1 })).toBe('recupere');
  });

  it('« Luna occupée » : une récupération refusée sans changement de profil arrête le passage', async () => {
    luna.liste = liste([A, B, C]);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    // Une lecture partie entre-temps (par un autre chemin) : l'offre suivante ne peut pas partir.
    luna.etat = 'lecture';
    fin(ok());
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(luna.lot).toMatchObject({ arret: 'occupe', classes: ['recuperee'] });
    expect(toast.mock.calls.at(-1)).toEqual(['⚠ Tout prendre arrêté : Luna était occupée. Regarde la page des offres.', 'alerte', { jusquaFermeture: true }]);
    expect(noterLot.mock.calls.at(-1)![1]).toBe('arret-occupe');
  });

  it('« ⏹ Arrêter » PENDANT une offre : l’annulation du cœur la coupe ; plus aucune offre ensuite', async () => {
    luna.liste = liste([A, B, C]);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    expect(lotLunaEnCours()).toBe(true);
    await arreterToutPrendreLuna();
    expect(annuler).toHaveBeenCalledWith('seb');
    expect(luna.lot!.arret).toBe('demande');
    expect(ligneLot(luna.lot)!.texte).toBe('⏹ Arrêt demandé : Frogtend arrête « A »…');
    fin(ok({ resultat: 'annule', clics: 0 }));
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(luna.lot).toMatchObject({ enCours: false, arret: 'demande', classes: ['non_tentee'] });
    expect(ligneLot(luna.lot)!.texte).toBe('⏹ « Tout prendre » arrêté à ta demande : 3 pas essayées.');
    expect(toast.mock.calls.at(-1)![0]).toBe('⏹ Tout prendre arrêté : aucun jeu pris.');
    expect(noterLot.mock.calls.at(-1)![1]).toBe('arret-demande');
    // Coupée APRÈS son clic : « à vérifier », jamais « rien n'a été fait ».
    luna.lot = null;
    luna.recup = {};
    const fin2 = enAttente();
    const p2 = toutPrendreLuna();
    await attendre();
    await arreterToutPrendreLuna();
    fin2(ok({ resultat: 'etape_inconnue', clics: 1 }));
    await p2;
    expect(luna.lot!.classes).toEqual(['a_verifier']);
    expect(ligneLot(luna.lot)!.texte).toContain('1 à vérifier');
    expect(toast.mock.calls.at(-1)).toEqual(['⚠ Tout prendre arrêté (aucun jeu pris), avec des soucis : regarde la page des offres.', 'alerte', { jusquaFermeture: true }]);
  });

  it('« ⏹ Arrêter » redemande l’annulation tant que le cœur ne l’a pas encore ouverte', async () => {
    luna.liste = liste([A, B]);
    annuler.mockReset().mockResolvedValueOnce(false).mockResolvedValueOnce(false).mockResolvedValueOnce(true);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    await arreterToutPrendreLuna();
    expect(annuler).toHaveBeenCalledTimes(3);
    fin(ok({ resultat: 'annule', clics: 0 }));
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
  });

  it('les relances cessent dès que le passage est fini (jamais une relance tardive sur un « Récupérer » fait ensuite)', async () => {
    luna.liste = liste([A, B]);
    annuler.mockReset().mockResolvedValue(false);
    reglagesArretLuna.pauseMs = 5;
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    const arret = arreterToutPrendreLuna();
    fin(ok());
    await passage;
    await arret;
    const appels = annuler.mock.calls.length;
    expect(appels).toBeLessThan(5);
    // Un « Récupérer » manuel de la même offre ensuite : plus aucune annulation n'est envoyée.
    luna.liste = liste([A]);
    luna.recup = {};
    const finManuel = enAttente();
    const manuel = recupererOffreLuna(A);
    await new Promise((v) => setTimeout(v, 30));
    expect(annuler.mock.calls.length).toBe(appels);
    finManuel(ok());
    expect(await manuel).toBe('recupere');
    expect(toast).not.toHaveBeenCalledWith(expect.stringContaining('finit d’abord'));
  });

  it('l’annulation jamais acceptée après toutes les relances : « Frogtend finit d’abord « X », puis s’arrête »', async () => {
    luna.liste = liste([A, B]);
    annuler.mockReset().mockResolvedValue(false);
    reglagesArretLuna.essais = 2;
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    await arreterToutPrendreLuna();
    expect(annuler).toHaveBeenCalledTimes(2);
    expect(toast).toHaveBeenLastCalledWith('⏳ Frogtend finit d’abord « A », puis s’arrête.');
    fin(ok());
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
  });

  it('« ⏹ Arrêter » ENTRE deux offres : l’offre en cours finit (son résultat compte), la suivante ne part pas', async () => {
    luna.liste = liste([A, B, C]);
    // Le cœur n'avait plus rien à couper (l'offre finissait) : l'arrêt vaut pour la suite.
    annuler.mockReset().mockResolvedValue(false);
    reglagesArretLuna.essais = 1;
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    await arreterToutPrendreLuna();
    fin(ok());
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(1);
    expect(luna.lot).toMatchObject({ arret: 'demande', classes: ['recuperee'] });
    expect(ligneLot(luna.lot)!.texte).toBe('⏹ « Tout prendre » arrêté à ta demande : 1 récupérée sur Amazon, 2 pas essayées.');
    expect(toast.mock.calls.at(-1)![0]).toBe('⏹ Tout prendre arrêté : 1 récupérée.');
    // Sans passage : sans effet.
    annuler.mockClear();
    await arreterToutPrendreLuna();
    expect(annuler).not.toHaveBeenCalled();
  });

  it('pendant le passage : le clic manuel « Récupérer », la relecture et un second « Tout prendre » sont refusés (verrou)', async () => {
    const D = o('D');
    luna.liste = liste([A, B, D]);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    // Le clic manuel sur une AUTRE carte : refusé, rien ne part.
    expect(await recupererOffreLuna(D)).toBeNull();
    // Même entre deux offres (aucune « en cours ») : la boucle a la main.
    luna.recup = {};
    expect(await recupererOffreLuna(D)).toBeNull();
    expect(recuperer).toHaveBeenCalledTimes(1);
    // Ni relecture, ni second passage.
    await lireOffresLuna();
    expect(luna.etat).toBe('lue');
    await toutPrendreLuna();
    expect(confirmer).toHaveBeenCalledTimes(1);
    luna.recup = { [A.lien!]: 'en_cours' };
    recuperer.mockResolvedValue(ok());
    fin(ok());
    await passage;
    expect(recuperer).toHaveBeenCalledTimes(3);
    // Le passage fini : le clic manuel repart, et la ligne d'état annonce désormais cette récupération.
    luna.liste = liste([D]);
    expect(await recupererOffreLuna(D)).toBe('recupere');
    expect(luna.lot).toBeNull();
  });

  it('« en cours » ne vaut que pour le profil du passage', async () => {
    luna.liste = liste([A]);
    const fin = enAttente();
    const passage = toutPrendreLuna();
    await attendre();
    expect(lotLunaEnCours()).toBe(true);
    profil.id = 'lea';
    expect(lotLunaEnCours()).toBe(false);
    profil.id = 'seb';
    expect(lotLunaEnCours()).toBe(true);
    luna.profil = 'lea';
    expect(lotLunaEnCours()).toBe(false);
    luna.profil = 'seb';
    fin(ok());
    await passage;
    expect(lotLunaEnCours()).toBe(false);
  });

  it('le numéro de passage : une boucle ancienne ne touche jamais un passage neuf', async () => {
    luna.liste = liste([A, B]);
    const fin1 = enAttente();
    const p1 = toutPrendreLuna();
    await attendre();
    // Le module a tout oublié (un autre profil ouvert puis refermé, par exemple), et un nouveau passage part.
    luna.lot = null;
    luna.recup = {};
    const fin2 = enAttente();
    const p2 = toutPrendreLuna();
    await attendre();
    const neuf = luna.lot!;
    expect(neuf.enCours).toBe(true);
    // La première boucle reçoit sa réponse : elle s'arrête sans toucher au passage neuf.
    fin1(ok());
    await p1;
    expect(luna.lot).toBe(neuf);
    expect(luna.lot).toMatchObject({ enCours: true, arret: null, classes: [] });
    expect(toast).not.toHaveBeenCalled();
    recuperer.mockResolvedValue(ok());
    fin2(ok());
    await p2;
    expect(luna.lot).toMatchObject({ enCours: false, classes: ['recuperee', 'envoyee_epic'] });
    expect(toast).toHaveBeenCalledTimes(1);
  });

  it('le verrou tient aussi pendant l’annonce, et rien ne part pendant une lecture ou une récupération', async () => {
    luna.liste = liste([A]);
    let repondre!: (v: boolean) => void;
    confirmer.mockReturnValueOnce(new Promise((v) => (repondre = v)));
    const passage = toutPrendreLuna();
    await toutPrendreLuna();
    expect(confirmer).toHaveBeenCalledTimes(1);
    repondre(false);
    await passage;
    luna.etat = 'lecture';
    await toutPrendreLuna();
    expect(toast).toHaveBeenLastCalledWith('⏳ Frogtend lit les offres : attends la fin, puis réessaie.');
    luna.etat = 'lue';
    luna.recup = { x: 'en_cours' };
    await toutPrendreLuna();
    expect(toast).toHaveBeenLastCalledWith('⏳ Frogtend récupère déjà une offre : attends la fin, puis réessaie.');
    expect(confirmer).toHaveBeenCalledTimes(1);
    // Une lecture partie PENDANT l'annonce : rien ne part après le oui.
    luna.recup = {};
    confirmer.mockImplementationOnce(async () => {
      luna.etat = 'lecture';
      return true;
    });
    await toutPrendreLuna();
    expect(recuperer).not.toHaveBeenCalled();
    expect(toast).toHaveBeenLastCalledWith('⏳ Frogtend travaille déjà sur Luna : attends la fin, puis relance « Tout prendre ».');
  });

  it('rien à prendre : un toast l’explique, aucune fenêtre', async () => {
    luna.liste = liste([o('Gog', { boutique: 'gog' })]);
    await toutPrendreLuna();
    expect(confirmer).not.toHaveBeenCalled();
    expect(toast).toHaveBeenCalledWith(expect.stringContaining('à faire à la main'));
  });
});
