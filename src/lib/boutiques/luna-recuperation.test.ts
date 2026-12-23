// Lot LU2a : la récupération d'une offre Luna dans le module — la pastille supposée ou pleine, la boutique qui décide
// du bouton, les offres que Frogtend sait récupérer (Amazon, Epic), les textes de chaque résultat (Epic : « Envoyé à
// Epic : il apparaîtra… quand le lanceur Epic l'aura vu », jamais « bibliothèque »), l'état par offre gardé dans le
// module, une seule récupération à la fois, et rien pour un autre profil.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ListeLuna, OffreLuna, RecuperationLuna } from '$lib/api';

const { recuperer, toast, noter } = vi.hoisted(() => ({
  recuperer: vi.fn<(p: string, l: string) => Promise<RecuperationLuna>>(),
  toast: vi.fn(),
  noter: vi.fn(),
}));
const profil = { id: 'seb' as string | null };
vi.mock('$lib/api', () => ({ api: { gratuitsLunaRecuperer: (p: string, l: string) => recuperer(p, l) } }));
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
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));

import {
  ariaNonRecuperable,
  boutiqueEffective,
  ligneEtatLuna,
  lireOffresLuna,
  recupAnnoncee,
  resumeLuna,
  TEXTE_CLIC_SANS_PREUVE,
  luna,
  messageNonRecuperable,
  pastilleBoutique,
  recuperable,
  recuperationLunaEnCours,
  recupererOffreLuna,
  texteNonRecuperable,
  texteRecuperation,
} from './luna.svelte';

const UUID = '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b';
const lien = (nom: string) => `https://luna.amazon.fr/claims/${nom}/dp/amzn1.pg.item.${UUID}`;
const o = (titre: string, autre: Partial<OffreLuna> = {}): OffreLuna => ({
  titre,
  image: null,
  boutique: 'inconnue',
  etat: 'a_recuperer',
  lien: lien(titre.toLowerCase().replace(/[^a-z0-9]+/g, '-')),
  date_limite: null,
  boutique_supposee: null,
  boutique_confirmee: null,
  epic_non_relie: false,
  ...autre,
});

beforeEach(() => {
  profil.id = 'seb';
  luna.profil = 'seb';
  luna.liste = null;
  luna.etat = 'inconnu';
  luna.motif = null;
  luna.cartes = null;
  luna.recup = {};
  luna.recupClics = {};
  luna.derniere = null;
  recuperer.mockReset();
  toast.mockReset();
  noter.mockReset();
});

describe('la pastille de boutique', () => {
  it('supposée d’après l’adresse : « Epic ? » avec son texte masqué ; pleine une fois confirmée ; rien sans indice', () => {
    expect(pastilleBoutique(o('A', { boutique_supposee: 'epic' }))).toEqual({ texte: 'Epic ?', supposee: true, masque: 'Epic (boutique supposée d’après l’adresse)' });
    expect(pastilleBoutique(o('A', { boutique_supposee: 'amazon' }))!.texte).toBe('Amazon ?');
    expect(pastilleBoutique(o('A', { boutique_supposee: 'epic', boutique_confirmee: 'epic' }))).toEqual({ texte: 'Epic', supposee: false, masque: null });
    // Lue sur la carte (sûre) : pleine.
    expect(pastilleBoutique(o('A', { boutique: 'gog', boutique_supposee: 'epic' }))).toEqual({ texte: 'GOG', supposee: false, masque: null });
    expect(pastilleBoutique(o('A'))).toBeNull();
  });

  it('la boutique qui décide : confirmée, puis sûre, puis supposée', () => {
    expect(boutiqueEffective(o('A', { boutique_supposee: 'epic' }))).toBe('epic');
    expect(boutiqueEffective(o('A', { boutique: 'amazon', boutique_supposee: 'epic' }))).toBe('amazon');
    expect(boutiqueEffective(o('A', { boutique: 'amazon', boutique_confirmee: 'gog' }))).toBe('gog');
    expect(boutiqueEffective(o('A', { boutique: 'luna' }))).toBeNull();
  });
});

describe('ce que Frogtend sait récupérer', () => {
  it('Amazon et Epic (sûre ou supposée) à récupérer, avec une adresse ; jamais GOG, Legacy, inconnue, nuage ou déjà pris', () => {
    expect(recuperable(o('A', { boutique: 'amazon' }))).toBe(true);
    expect(recuperable(o('A', { boutique_supposee: 'epic' }))).toBe(true);
    expect(recuperable(o('A', { boutique_supposee: 'amazon', etat: 'inconnu' }))).toBe(true);
    expect(recuperable(o('A', { boutique_supposee: 'gog' }))).toBe(false);
    expect(recuperable(o('A', { boutique_supposee: 'legacy' }))).toBe(false);
    expect(recuperable(o('A'))).toBe(false);
    expect(recuperable(o('A', { boutique: 'amazon', etat: 'recupere' }))).toBe(false);
    expect(recuperable(o('A', { boutique: 'luna', etat: 'jouer' }))).toBe(false);
    expect(recuperable(o('A', { boutique: 'amazon', lien: null }))).toBe(false);
    // Supposée Epic, mais la fiche a confirmé GOG : plus récupérable.
    expect(recuperable(o('A', { boutique_supposee: 'epic', boutique_confirmee: 'gog' }))).toBe(false);
    // Epic dont le compte n'est pas relié : jamais récupérable (Frogtend ne relie jamais de compte).
    expect(recuperable(o('A', { boutique_supposee: 'epic', epic_non_relie: true }))).toBe(false);
    expect(recuperable(o('A', { boutique_confirmee: 'epic', epic_non_relie: true }))).toBe(false);
  });

  it('les autres disent clairement pourquoi', () => {
    expect(texteNonRecuperable(o('A', { boutique_supposee: 'gog' }))).toBe('GOG : bientôt');
    expect(texteNonRecuperable(o('A', { boutique_supposee: 'legacy' }))).toBe('Legacy : bientôt');
    expect(texteNonRecuperable(o('A'))).toBe('Bientôt');
    expect(messageNonRecuperable(o('A', { boutique_supposee: 'gog' }))).toContain('Les offres GOG arrivent');
    expect(messageNonRecuperable(o('A'))).toContain('de quelle boutique');
    // Epic non relié : « 🎁 Sur Epic », et le toast explique sans rien promettre.
    const nr = o('Coma', { boutique_confirmee: 'epic', epic_non_relie: true });
    expect(texteNonRecuperable(nr)).toBe('Sur Epic');
    expect(messageNonRecuperable(nr)).toContain('Frogtend ne relie jamais de compte');
    // Le nom accessible : « Récupérer « X » (GOG, bientôt) ».
    expect(ariaNonRecuperable(o('Jeu', { boutique_supposee: 'gog' }))).toBe('Récupérer « Jeu » (GOG, bientôt)');
    expect(ariaNonRecuperable(o('Jeu', { boutique_supposee: 'legacy' }))).toBe('Récupérer « Jeu » (Legacy, bientôt)');
    expect(ariaNonRecuperable(o('Jeu'))).toBe('Récupérer « Jeu » (bientôt)');
    expect(ariaNonRecuperable(nr)).toBe('Récupérer « Coma » (sur Epic, compte non relié)');
  });
});

describe('les textes des résultats', () => {
  it('Epic : « Envoyé à Epic », et quand il apparaîtra, jamais « bibliothèque » ; Amazon : « Récupéré » ; sans clic : « rien n’a été récupéré »', () => {
    expect(texteRecuperation('recupere', 'epic')).toEqual({ texte: '✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.', ton: 'ok' });
    expect(texteRecuperation('recupere', 'amazon')).toEqual({ texte: '✅ Récupéré', ton: 'ok' });
    expect(texteRecuperation('etape_inconnue', 'epic').texte).toBe('⚠ Luna a demandé une étape que Frogtend ne connaît pas encore : rien n’a été récupéré.');
    expect(texteRecuperation('epic_non_relie', 'epic').texte).toBe('Ce jeu se récupère sur Epic');
    expect(texteRecuperation('deconnecte', null, true).texte).toContain('depuis le bureau');
    expect(texteRecuperation('en_cours', null).texte).toBe('⏳ Récupération…');
    for (const r of ['recupere', 'deja_recupere', 'epic_non_relie', 'autre_boutique', 'expiree', 'deconnecte', 'page_changee', 'etape_inconnue', 'delai', 'annule', 'hors_ligne', 'erreur'] as const) {
      const t = texteRecuperation(r, 'epic').texte;
      // Jamais « bibliothèque », succès compris (règle de LU2a : Frogtend ne la voit pas).
      expect(t, r).not.toMatch(/biblioth/i);
      expect(t.length, r).toBeGreaterThan(0);
      expect(t, r).not.toContain('rien n’a été fait');
    }
  });

  it('après un clic : jamais « rien n’a été récupéré » ; « cliqué, résultat non vérifié » sauf un succès prouvé (relecture I2)', () => {
    for (const r of ['etape_inconnue', 'page_changee', 'delai', 'annule', 'deconnecte', 'erreur'] as const) {
      expect(texteRecuperation(r, 'amazon', false, 1), r).toEqual({ texte: `⚠ ${TEXTE_CLIC_SANS_PREUVE}`, ton: 'warn' });
    }
    expect(TEXTE_CLIC_SANS_PREUVE).toBe('Frogtend a cliqué « Obtenir le jeu » mais n’a pas pu vérifier le résultat : relis les offres pour voir si le jeu est récupéré.');
    expect(texteRecuperation('recupere', 'epic', false, 1).texte).toBe('✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.');
    expect(texteRecuperation('etape_inconnue', 'amazon', false, 0).texte).toContain('rien n’a été récupéré');
  });
});

describe('la ligne d’état et le résumé annoncent la récupération', () => {
  it('« ⏳ Récupération de « X »… », puis son résultat (role=status) ; une lecture reprend la ligne', async () => {
    const offre = o('Arcadia', { boutique: 'amazon' });
    let fin!: (r: RecuperationLuna) => void;
    recuperer.mockReturnValue(new Promise((ok) => (fin = ok)));
    const appel = recupererOffreLuna(offre);
    expect(recupAnnoncee()).toEqual({ titre: 'Arcadia', etat: 'en_cours', boutique: 'amazon', clics: 0 });
    expect(ligneEtatLuna('lue', null, false, null, null, recupAnnoncee()).texte).toBe('⏳ Récupération de « Arcadia »… (une minute et demie au plus)');
    fin({ resultat: 'etape_inconnue', boutique: 'amazon', clics: 1, liste: null });
    await appel;
    const l = ligneEtatLuna('lue', null, false, null, null, recupAnnoncee());
    expect(l).toEqual({ texte: `« Arcadia » : ⚠ ${TEXTE_CLIC_SANS_PREUVE}`, ton: 'alerte', connexion: false });
    // Pendant une lecture : la lecture d'abord.
    expect(ligneEtatLuna('lecture', null, false, null, null, recupAnnoncee()).texte).toContain('lit les offres');
    // Déconnecté (sans clic) au bureau : le bouton de connexion l'accompagne.
    expect(ligneEtatLuna('lue', null, false, null, null, { titre: 'X', etat: 'deconnecte', boutique: null, clics: 0 }).connexion).toBe(true);
    expect(ligneEtatLuna('lue', null, true, null, null, { titre: 'X', etat: 'deconnecte', boutique: null, clics: 0 }).connexion).toBe(false);
  });

  it('le résumé du bloc dit qu’une récupération est en cours', () => {
    expect(resumeLuna(null, false, true)).toBe('⏳ Récupération d’une offre en cours…');
    expect(resumeLuna({ lu_le: 1, prime: true, offres: [o('A', { boutique: 'amazon' })] }, false, true)).toBe('⏳ Récupération d’une offre en cours… (1 jeu à récupérer à la dernière lecture)');
  });

  it('une relecture oublie l’annonce de la dernière récupération', async () => {
    luna.derniere = { lien: 'x', titre: 'X', boutique: 'amazon' };
    luna.recup = { x: 'recupere' };
    expect(recupAnnoncee()).not.toBeNull();
    luna.etat = 'lecture'; // une lecture déjà en cours : rien ne part, l'annonce reste
    await lireOffresLuna();
    expect(luna.derniere).not.toBeNull();
  });
});

describe('la récupération dans le module', () => {
  it('« en cours » pendant l’appel, puis le résultat et la liste à jour ; un toast nomme le jeu', async () => {
    const offre = o('Arcadia', { boutique_supposee: 'epic' });
    const apres: ListeLuna = { lu_le: 1, prime: true, offres: [{ ...offre, etat: 'recupere', boutique_confirmee: 'epic' }] };
    let fin!: (r: RecuperationLuna) => void;
    recuperer.mockReturnValue(new Promise((ok) => (fin = ok)));
    const appel = recupererOffreLuna(offre);
    expect(recuperer).toHaveBeenCalledWith('seb', offre.lien);
    expect(luna.recup[offre.lien!]).toBe('en_cours');
    expect(recuperationLunaEnCours()).toBe(true);
    // Une seconde demande pendant ce temps : rien ne part.
    expect(await recupererOffreLuna(o('Autre', { boutique: 'amazon' }))).toBeNull();
    expect(recuperer).toHaveBeenCalledTimes(1);
    fin({ resultat: 'recupere', boutique: 'epic', clics: 1, liste: apres });
    expect(await appel).toBe('recupere');
    expect(luna.recup[offre.lien!]).toBe('recupere');
    expect(luna.liste).toEqual(apres);
    expect(toast).toHaveBeenCalledWith('« Arcadia » : ✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.');
    expect(recuperationLunaEnCours()).toBe(false);
  });

  it('jamais pendant une lecture, ni pour une offre que Frogtend ne sait pas récupérer', async () => {
    luna.etat = 'lecture';
    expect(await recupererOffreLuna(o('A', { boutique: 'amazon' }))).toBeNull();
    luna.etat = 'lue';
    expect(await recupererOffreLuna(o('A', { boutique_supposee: 'gog' }))).toBeNull();
    expect(recuperer).not.toHaveBeenCalled();
  });

  it('un autre profil ouvert pendant la récupération ne voit rien', async () => {
    const offre = o('A', { boutique: 'amazon' });
    let fin!: (r: RecuperationLuna) => void;
    recuperer.mockReturnValue(new Promise((ok) => (fin = ok)));
    const appel = recupererOffreLuna(offre);
    profil.id = 'lea';
    fin({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: { lu_le: 9, prime: true, offres: [] } });
    expect(await appel).toBeNull();
    expect(luna.liste).toBeNull();
    expect(toast).not.toHaveBeenCalled();
  });

  it('relecture I6 : revenu sur le premier profil, il n’est jamais bloqué par un « en cours » oublié', async () => {
    const offre = o('A', { boutique: 'amazon' });
    let fin!: (r: RecuperationLuna) => void;
    recuperer.mockReturnValue(new Promise((ok) => (fin = ok)));
    const appel = recupererOffreLuna(offre);
    profil.id = 'lea'; // Léa ouvre son profil (sa page n'a encore rien chargé : le module est toujours à Seb)
    fin({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: null });
    expect(await appel).toBeNull();
    profil.id = 'seb'; // retour sur Seb
    expect(luna.recup[offre.lien!]).toBeUndefined();
    expect(luna.derniere).toBeNull();
    expect(recuperationLunaEnCours()).toBe(false);
    // Une erreur du cœur pendant que Léa est ouverte : aucun toast pour elle, rien d'oublié « en cours ».
    recuperer.mockReturnValue(Promise.reject({ sorte: 'refus', motif: 'non' }));
    const b = o('B', { boutique: 'amazon' });
    const appel2 = recupererOffreLuna(b);
    profil.id = 'lea';
    expect(await appel2).toBeNull();
    expect(toast).not.toHaveBeenCalled();
    profil.id = 'seb';
    expect(luna.recup[b.lien!]).toBeUndefined();
    expect(recuperationLunaEnCours()).toBe(false);
    // Et une nouvelle récupération repart.
    recuperer.mockResolvedValue({ resultat: 'recupere', boutique: 'amazon', clics: 1, liste: null });
    expect(await recupererOffreLuna(offre)).toBe('recupere');
  });

  it('déconnecté : la connexion du profil est notée ; un refus du cœur : « erreur » et un toast', async () => {
    recuperer.mockResolvedValue({ resultat: 'deconnecte', boutique: null, clics: 0, liste: null });
    expect(await recupererOffreLuna(o('A', { boutique: 'amazon' }))).toBe('deconnecte');
    expect(noter).toHaveBeenCalledWith('prime', 'connexion', 'seb');
    recuperer.mockRejectedValue({ sorte: 'refus', motif: 'Cette offre n’est plus dans la liste' });
    expect(await recupererOffreLuna(o('B', { boutique: 'amazon' }))).toBe('erreur');
    expect(toast).toHaveBeenCalledWith(expect.stringContaining('Cette offre n’est plus dans la liste'), 'erreur');
  });
});
