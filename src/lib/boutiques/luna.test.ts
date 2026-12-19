// Lot LU1 : les offres d'Amazon Prime sur Luna — les sections, les libellés, la ligne d'état de chaque cas, le résumé du
// bloc Boutiques, la lecture (profil suivi, hors ligne, refus du cœur), la connexion (événements du cœur) et le retour.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { LectureLuna, ListeLuna, OffreLuna } from '$lib/api';

const { lire, gardee, connexion, toast, noter, ecoutes } = vi.hoisted(() => ({
  lire: vi.fn<() => Promise<LectureLuna>>(),
  gardee: vi.fn<() => Promise<ListeLuna | null>>(),
  connexion: vi.fn<(b: string) => Promise<void>>(),
  toast: vi.fn(),
  noter: vi.fn(),
  ecoutes: new Map<string, (e: { payload: unknown }) => void>(),
}));
const profil = { id: 'seb' as string | null };
vi.mock('$lib/api', () => ({ api: { gratuitsLunaLire: () => lire(), gratuitsLunaGardee: () => gardee(), gratuitsConnexion: (b: string) => connexion(b) } }));
vi.mock('$lib/etat.svelte', () => ({
  etat: {
    get profilOuvert() {
      return profil.id ? { id: profil.id } : null;
    },
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a) }));
vi.mock('$lib/boutiques/gratuits.svelte', () => ({ noterConnexion: (...a: unknown[]) => noter(...a) }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (nom: string, f: (e: { payload: unknown }) => void) => {
    ecoutes.set(nom, f);
    return () => ecoutes.delete(nom);
  },
}));

import {
  AGE_RELECTURE_LUNA_S,
  chargerListeLuna,
  compteARecuperer,
  connexionLue,
  connexionLuna,
  dateCourte,
  libelleBoutique,
  libelleEtat,
  ligneEtatLuna,
  lireOffresLuna,
  luna,
  relectureNecessaire,
  reprendreRetourLuna,
  resumeLuna,
  retenirRetourLuna,
  sectionsLuna,
} from '$lib/boutiques/luna.svelte';

const o = (titre: string, etat: OffreLuna['etat'], autre: Partial<OffreLuna> = {}): OffreLuna => ({ titre, image: null, boutique: 'amazon', etat, lien: null, date_limite: null, ...autre });
const LISTE: ListeLuna = {
  lu_le: 1_797_000_000,
  prime: true,
  offres: [o('Sans date', 'a_recuperer'), o('Plus tard', 'a_recuperer', { date_limite: '2027-03-01' }), o('Bientôt fini', 'a_recuperer', { date_limite: '2027-01-20' }), o('Nuage', 'jouer', { boutique: 'luna' }), o('Pris', 'recupere'), o('Douteux', 'inconnu')],
};

beforeEach(() => {
  profil.id = 'seb';
  luna.profil = null;
  luna.liste = null;
  luna.etat = 'inconnu';
  luna.motif = null;
  luna.cartes = null;
  lire.mockReset();
  gardee.mockReset();
  connexion.mockReset();
  toast.mockReset();
  noter.mockReset();
  ecoutes.clear();
  Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => true });
});

describe('les sections et les libellés', () => {
  it('à récupérer : la date limite la plus proche d’abord, puis sans date ; l’état inconnu y va aussi', () => {
    const s = sectionsLuna(LISTE);
    expect(s.aRecuperer.map((x) => x.titre)).toEqual(['Bientôt fini', 'Plus tard', 'Sans date', 'Douteux']);
    expect(s.nuage.map((x) => x.titre)).toEqual(['Nuage']);
    expect(s.recuperes.map((x) => x.titre)).toEqual(['Pris']);
    expect(sectionsLuna(null)).toEqual({ aRecuperer: [], nuage: [], recuperes: [] });
  });

  it('une pastille de boutique en texte, un état en mots simples', () => {
    expect(['amazon', 'epic', 'gog', 'legacy', 'luna', 'inconnue'].map((b) => libelleBoutique(b as OffreLuna['boutique']))).toEqual(['Amazon', 'Epic', 'GOG', 'Legacy', '☁ Luna', 'Autre boutique']);
    expect(libelleEtat('a_recuperer')).toBe('À récupérer');
    expect(libelleEtat('a_recuperer', 'epic')).toBe('À récupérer (sur ton compte Epic)');
    expect(libelleEtat('recupere')).toBe('Déjà récupéré');
    expect(libelleEtat('jouer')).toBe('À jouer en nuage sur Luna');
    expect(libelleEtat('inconnu')).toBe('État non reconnu');
    expect(dateCourte('2027-01-20', new Date(2027, 0, 1))).toBe('20 janv.');
    expect(dateCourte('2028-01-20', new Date(2027, 0, 1))).toBe('20 janv. 2028');
    expect(dateCourte('demain')).toBe('');
  });

  it('le résumé du bloc Boutiques', () => {
    expect(resumeLuna(null)).toBe('Les offres n’ont pas encore été lues sur ce profil.');
    // Le même compte que la section « À récupérer » de la page : l'état non reconnu y est, « à vérifier ».
    expect(resumeLuna(LISTE)).toMatch(/^4 jeux à récupérer, dont 1 à vérifier · lu le /);
    expect(compteARecuperer(LISTE)).toEqual({ total: sectionsLuna(LISTE).aRecuperer.length, aVerifier: 1 });
    // Pendant une lecture, le résumé le dit.
    expect(resumeLuna(null, true)).toBe('⏳ Lecture des offres en cours…');
    expect(resumeLuna(LISTE, true)).toBe('⏳ Lecture des offres en cours… (4 jeux à récupérer, dont 1 à vérifier à la dernière lecture)');
    expect(resumeLuna({ ...LISTE, offres: [o('Seul', 'a_recuperer')] })).toMatch(/^1 jeu à récupérer · lu le /);
    expect(resumeLuna({ ...LISTE, offres: [o('Pris', 'recupere')] })).toMatch(/^rien à récupérer · lu le /);
    expect(resumeLuna({ ...LISTE, prime: false, offres: [] })).toMatch(/^pas abonné à Prime · lu le /);
  });
});

describe('la ligne d’état, pour chaque cas', () => {
  it('lecture, non connecté (bureau et canapé), page changée, hors ligne, pas Prime, délai, erreur, lue', () => {
    expect(ligneEtatLuna('lecture', null, false).texte).toBe('⏳ Frogtend lit les offres sur Luna… (d’habitude moins d’une minute)');
    expect(ligneEtatLuna('lecture', null, false, null, 12).texte).toBe('⏳ Frogtend lit les offres sur Luna… (d’habitude moins d’une minute) 12 cartes vues.');
    // La fenêtre de connexion encore ouverte : un ton neutre, jamais ⛔.
    const ouverte = ligneEtatLuna('connexion_ouverte', LISTE, false);
    expect(ouverte).toMatchObject({ ton: 'neutre', connexion: false });
    expect(ouverte.texte).toMatch(/^🔑 Finis de te connecter/);
    expect(ouverte.texte).not.toContain('⛔');
    const bureau = ligneEtatLuna('deconnecte', null, false);
    expect(bureau.connexion).toBe(true);
    expect(bureau.texte).toContain('connecte-toi une fois');
    const canape = ligneEtatLuna('deconnecte', null, true);
    expect(canape.connexion).toBe(false);
    expect(canape.texte).toBe('🔑 Connecte-toi à Amazon depuis le bureau (une seule fois).');
    // Page changée, hors ligne, délai : la liste gardée reste affichée, avec sa date.
    for (const e of ['page_changee', 'hors_ligne', 'delai'] as const) {
      const l = ligneEtatLuna(e, LISTE, false);
      expect(l.texte).toMatch(/La liste lue le .* reste affichée\./);
      expect(l.ton).toBe('alerte');
      expect(l.connexion).toBe(false);
    }
    expect(ligneEtatLuna('page_changee', LISTE, false).texte).toContain('Luna a changé sa page');
    expect(ligneEtatLuna('hors_ligne', null, false).texte).toBe('📴 Pas de connexion à Internet. Aucune liste gardée pour l’instant.');
    expect(ligneEtatLuna('pas_prime', null, false).texte).toContain('pas abonné à Prime');
    expect(ligneEtatLuna('erreur', null, false, 'Termine d’abord la connexion').texte).toContain('Termine d’abord la connexion');
    // Le point final du motif n'est jamais doublé.
    expect(ligneEtatLuna('erreur', null, false, 'Frogtend lit déjà les offres.').texte).toBe('⛔ Impossible de lire les offres : Frogtend lit déjà les offres.');
    expect(ligneEtatLuna('lue', LISTE, false)).toMatchObject({ ton: 'ok' });
    expect(ligneEtatLuna('inconnu', null, false).texte).toBe('Les offres n’ont pas encore été lues.');
  });

  it('ce qu’une lecture dit du compte Amazon', () => {
    for (const e of ['lue', 'pas_prime'] as const) expect(connexionLue(e)).toBe('connecte');
    // Une page changée sans le repère du compte vu (c0) : on ne sait pas ; jamais « connecté ».
    expect(connexionLue('page_changee')).toBe('inconnu');
    expect(connexionLue('page_changee', false)).toBe('inconnu');
    expect(connexionLue('page_changee', true)).toBe('connecte');
    expect(connexionLue('connexion_ouverte')).toBe('inconnu');
    expect(connexionLue('deconnecte')).toBe('connexion');
    for (const e of ['hors_ligne', 'delai', 'erreur', 'lecture'] as const) expect(connexionLue(e)).toBe('inconnu');
  });
});

describe('la relecture à l’ouverture de la page', () => {
  it('seulement sans liste gardée, ou si elle a plus de 6 h', () => {
    expect(AGE_RELECTURE_LUNA_S).toBe(6 * 3600);
    const l = { ...LISTE, lu_le: 1_000_000 };
    expect(relectureNecessaire(null, 1_000_000)).toBe(true);
    expect(relectureNecessaire(l, 1_000_000 + 3600)).toBe(false);
    expect(relectureNecessaire(l, 1_000_000 + AGE_RELECTURE_LUNA_S)).toBe(false);
    expect(relectureNecessaire(l, 1_000_000 + AGE_RELECTURE_LUNA_S + 1)).toBe(true);
  });
});

describe('la lecture', () => {
  it('une page changée sans le repère du compte ne note jamais « connecté »', async () => {
    lire.mockResolvedValue({ etat: 'page_changee', connecte: false, liste: null });
    await lireOffresLuna();
    expect(noter).toHaveBeenCalledWith('prime', 'inconnu', 'seb');
    lire.mockResolvedValue({ etat: 'page_changee', connecte: true, liste: null });
    await lireOffresLuna();
    expect(noter).toHaveBeenLastCalledWith('prime', 'connecte', 'seb');
  });

  it('le nombre de cartes vues arrive pendant la lecture (CE profil seulement), puis s’efface', async () => {
    let fin!: (r: LectureLuna) => void;
    lire.mockReturnValue(new Promise((ok) => (fin = ok)));
    const p = lireOffresLuna();
    await vi.waitFor(() => expect(ecoutes.has('luna-progres')).toBe(true));
    ecoutes.get('luna-progres')!({ payload: { profil: 'lea', cartes: 99 } });
    expect(luna.cartes).toBe(null);
    ecoutes.get('luna-progres')!({ payload: { profil: 'seb', cartes: 7 } });
    expect(luna.cartes).toBe(7);
    fin({ etat: 'lue', connecte: true, liste: LISTE });
    await p;
    expect(luna.cartes).toBe(null);
    expect(ecoutes.has('luna-progres')).toBe(false);
  });

  it('pose « lecture », puis la liste et l’état ; retient la connexion pour CE profil', async () => {
    let fin!: (r: LectureLuna) => void;
    lire.mockReturnValue(new Promise((ok) => (fin = ok)));
    const p = lireOffresLuna();
    expect(luna.etat).toBe('lecture');
    // Une seule lecture à la fois.
    await lireOffresLuna();
    expect(lire).toHaveBeenCalledTimes(1);
    fin({ etat: 'lue', connecte: true, liste: LISTE });
    await p;
    expect(luna).toMatchObject({ profil: 'seb', etat: 'lue', liste: LISTE });
    expect(noter).toHaveBeenCalledWith('prime', 'connecte', 'seb');
  });

  it('un autre profil ouvert pendant la lecture ne voit rien de ce qui a été lu', async () => {
    let fin!: (r: LectureLuna) => void;
    lire.mockReturnValue(new Promise((ok) => (fin = ok)));
    const p = lireOffresLuna();
    profil.id = 'lea';
    fin({ etat: 'lue', connecte: true, liste: LISTE });
    await p;
    expect(luna.liste).toBeNull();
    expect(noter).not.toHaveBeenCalled();
    // Et la page du nouveau profil repart de zéro.
    gardee.mockResolvedValue(null);
    await chargerListeLuna();
    expect(luna).toMatchObject({ profil: 'lea', liste: null, etat: 'inconnu' });
  });

  it('hors ligne : rien n’est demandé au cœur', async () => {
    Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => false });
    await lireOffresLuna();
    expect(lire).not.toHaveBeenCalled();
    expect(luna.etat).toBe('hors_ligne');
  });

  it('un refus du cœur : « erreur » avec son motif ; la liste gardée reste', async () => {
    luna.profil = 'seb';
    luna.liste = LISTE;
    lire.mockRejectedValue({ sorte: 'refus', motif: 'Frogtend lit déjà les offres sur Luna : attends la fin.' });
    await lireOffresLuna();
    expect(luna.etat).toBe('erreur');
    expect(luna.motif).toContain('attends la fin');
    expect(luna.liste).toEqual(LISTE);
  });

  it('un échec garde la dernière liste rendue par le cœur (page changée, hors ligne)', async () => {
    lire.mockResolvedValue({ etat: 'page_changee', connecte: false, liste: LISTE });
    await lireOffresLuna();
    expect(luna).toMatchObject({ etat: 'page_changee', liste: LISTE });
  });

  it('la liste gardée s’affiche tout de suite, sans écraser une liste plus récente', async () => {
    gardee.mockResolvedValue(LISTE);
    await chargerListeLuna();
    expect(luna.liste).toEqual(LISTE);
    const recente = { ...LISTE, lu_le: LISTE.lu_le + 100 };
    luna.liste = recente;
    await chargerListeLuna();
    expect(luna.liste).toEqual(recente);
  });
});

describe('la connexion à Amazon', () => {
  it('ouvre la fenêtre ; « connecté » retenu pour ce profil ; la fenêtre fermée, les offres sont relues', async () => {
    connexion.mockResolvedValue();
    lire.mockResolvedValue({ etat: 'lue', connecte: true, liste: LISTE });
    await connexionLuna();
    expect(connexion).toHaveBeenCalledWith('prime');
    // Un événement d'une autre boutique ou d'un autre profil : rien.
    ecoutes.get('gratuits-connecte')!({ payload: { boutique: 'epic', profil: 'seb' } });
    ecoutes.get('gratuits-connecte')!({ payload: { boutique: 'prime', profil: 'lea' } });
    expect(noter).not.toHaveBeenCalled();
    ecoutes.get('gratuits-connecte')!({ payload: { boutique: 'prime', profil: 'seb' } });
    expect(noter).toHaveBeenCalledWith('prime', 'connecte', 'seb');
    ecoutes.get('gratuits-ferme')!({ payload: { boutique: 'gog', profil: 'seb' } });
    expect(lire).not.toHaveBeenCalled();
    ecoutes.get('gratuits-ferme')!({ payload: { boutique: 'prime', profil: 'seb' } });
    await vi.waitFor(() => expect(lire).toHaveBeenCalledTimes(1));
    // Toutes les écoutes sont retirées (connexion, puis le progrès de la lecture une fois finie).
    await vi.waitFor(() => expect(ecoutes.size).toBe(0));
  });

  it('une fenêtre qui ne s’ouvre pas : le motif est dit, l’écoute est retirée', async () => {
    connexion.mockRejectedValue({ sorte: 'refus', motif: 'Frogtend lit les offres sur Luna en ce moment' });
    await connexionLuna();
    expect(toast).toHaveBeenCalledWith(expect.stringContaining('Frogtend lit les offres sur Luna en ce moment'), 'erreur');
    expect(ecoutes.size).toBe(0);
  });
});

describe('le retour', () => {
  it('consommé une seule fois, et seulement par la bonne page', () => {
    retenirRetourLuna('taodbox');
    expect(reprendreRetourLuna('bureau')).toBe(false);
    expect(reprendreRetourLuna('taodbox')).toBe(true);
    expect(reprendreRetourLuna('taodbox')).toBe(false);
  });
});
