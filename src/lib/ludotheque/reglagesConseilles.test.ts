// ZR2 (contrat 1.76, ✅ Seb 22/12) : la logique des réglages conseillés côté interface — l'entrée de ⚙ Gérer (visible,
// absente, « ? »), les mots de chaque état, l'accord UNIQUE à cases (conseillés pré-cochés, laissés de côté décochés,
// focus sur « Annuler », alertes, détail sans chemin, révisions montrées), la question avant de remettre celui d'un
// autre, le bilan, Firehouse muet ou jeton refusé.
import { describe, expect, it } from 'vitest';
import type { BilanReglages, EtatReglage, LigneReglage, PropositionReglage, ReglagesConseilles } from '$lib/api';
import {
  accordReglages,
  detailReglages,
  entreeReglagesVisible,
  libelleEtat,
  libelleSource,
  ligneDetail,
  mentionMiseAJour,
  PHRASE_DOCUMENTS,
  PHRASE_ILLISIBLE,
  PHRASE_INJOIGNABLE,
  PHRASE_INTRO,
  PHRASE_JETON,
  phraseBilan,
  phraseInjoignable,
  proposables,
  questionRetrait,
  reglageGrise,
} from './reglagesConseilles';

const ligne = (x: Partial<LigneReglage> = {}): LigneReglage => ({
  fichier: 'Skyrim.ini',
  lieu: 'Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC',
  section: 'General',
  cle: 'sIntroSequence',
  valeur: '0',
  actuelle: '1',
  fichier_present: true,
  dossier_present: true,
  documents: true,
  probleme: null,
  ...x,
});

/** Un réglage comme le cœur le rend (relevé Skyrim SE du 22/12). */
const reglage = (cle: string, etat: EtatReglage, x: Partial<PropositionReglage> = {}): PropositionReglage => ({
  cle_reglage: cle,
  titre_fr: cle === 'skyrim.sintrosequence' ? "Passer les vidéos d'introduction" : 'Continuer à afficher le jeu quand on change de fenêtre',
  pourquoi_fr: 'Le jeu va directement au menu.',
  effets_fr: [],
  conseille: cle === 'skyrim.sintrosequence',
  verifie_sur: null,
  source_nom: 'PCGamingWiki',
  revision: 2,
  etat,
  motif: null,
  lignes: [ligne()],
  posee_le: null,
  auteur: null,
  de_moi: false,
  plus_servi: false,
  mise_a_jour: false,
  ...x,
});

const reglages = (p: PropositionReglage[], x: Partial<ReglagesConseilles> = {}): ReglagesConseilles => ({
  propositions: p,
  anti_triche: null,
  abime: false,
  bilan: null,
  injoignable: false,
  jeton_refuse: false,
  motif_injoignable: null,
  ...x,
});
const bilan = (x: Partial<BilanReglages>): BilanReglages => ({ posees: 0, refusees: 0, ecartees: 0, remises: 0, laissees: 0, changees: 0, impossibles: 0, gardees_mod: 0, ...x });

describe('l’entrée « 🔧 Réglages conseillés » de ⚙ Gérer', () => {
  it('visible avec un réglage proposable, appliqué ou en attente du premier lancement ; absente sinon ; « ? » si la lecture a échoué', () => {
    expect(entreeReglagesVisible(null)).toBe(true);
    expect(detailReglages(null)).toBe('?');
    expect(entreeReglagesVisible(reglages([]))).toBe(false);
    expect(entreeReglagesVisible(reglages([reglage('a', 'pas_pour_ta_copie'), reglage('b', 'deja_ainsi'), reglage('c', 'pas_encore_gere')]))).toBe(false);
    // Seulement des réglages impossibles ici : l'entrée, avec le motif (on sait pourquoi rien ne s'applique).
    const imp = reglages([reglage('d', 'impossible', { motif: 'Un fichier de réglages de ce jeu est en lecture seule.' })]);
    expect(entreeReglagesVisible(imp)).toBe(true);
    expect(detailReglages(imp)).toBe('Un fichier de réglages de ce jeu est en lecture seule.');
    for (const e of ['a_proposer', 'refusee', 'posee', 'change_depuis', 'dossier_absent'] as EtatReglage[]) expect(entreeReglagesVisible(reglages([reglage('a', e)]))).toBe(true);
    expect(entreeReglagesVisible(reglages([], { abime: true }))).toBe(true);
    // Hors ligne : seulement les réglages appliqués (lus sur ce PC) ; aucun : pas d'entrée (jamais « ? » partout).
    expect(entreeReglagesVisible(reglages([], { injoignable: true }))).toBe(false);
    expect(entreeReglagesVisible(reglages([reglage('a', 'posee', { plus_servi: true })], { injoignable: true }))).toBe(true);
  });

  it('le détail compte seulement les ⭐ conseillés (sinon « au choix ») ; pluriels justes', () => {
    expect(detailReglages(reglages([reglage('skyrim.sintrosequence', 'a_proposer'), reglage('b', 'a_proposer')]))).toBe('1 conseillé');
    expect(detailReglages(reglages([reglage('b', 'a_proposer'), reglage('c', 'a_proposer')]))).toBe('2 au choix');
    expect(detailReglages(reglages([reglage('a', 'a_proposer', { conseille: true }), reglage('b', 'a_proposer', { conseille: true })]))).toBe('2 conseillés');
    expect(detailReglages(reglages([reglage('a', 'posee')]))).toBe('1 appliqué');
    expect(detailReglages(reglages([reglage('skyrim.sintrosequence', 'a_proposer'), reglage('b', 'change_depuis')]))).toBe('1 conseillé · 1 appliqué');
    expect(detailReglages(reglages([reglage('a', 'dossier_absent')]))).toBe('lance le jeu une fois');
    expect(detailReglages(reglages([reglage('a', 'refusee')]))).toBe('1 laissé de côté');
    expect(detailReglages(reglages([reglage('a', 'refusee'), reglage('b', 'refusee')]))).toBe('2 laissés de côté');
    expect(detailReglages(reglages([], { abime: true }))).toBe('fichier abîmé');
  });
});

describe('les mots de chaque état', () => {
  it('chaque état est dit en mots ; les lignes pas proposables ici sont estompées', () => {
    expect(libelleEtat(reglage('a', 'posee', { posee_le: '1797000000', de_moi: true }))).toMatch(/^✅ appliqué le \d\d\/\d\d$/);
    expect(libelleEtat(reglage('a', 'posee', { posee_le: '1797000000', auteur: 'Léa' }))).toMatch(/par Léa$/);
    expect(libelleEtat(reglage('a', 'posee'))).toContain('par un profil qui n’est plus sur ce PC');
    expect(libelleEtat(reglage('a', 'change_depuis', { de_moi: true }))).toContain('ne touchera pas à ce qui a changé');
    expect(libelleEtat(reglage('a', 'refusee'))).toContain('laissé de côté');
    expect(libelleEtat(reglage('a', 'pas_pour_ta_copie', { motif: 'Firehouse' }))).toBe('Pas pour ta copie (Firehouse)');
    // Un jeu pas installé : la phrase seule (jamais « Pas pour ta copie (Installe d'abord…) »).
    expect(libelleEtat(reglage('a', 'pas_pour_ta_copie', { motif: 'Installe d’abord le jeu : ses réglages conseillés serviront ensuite.' }))).toBe('Installe d’abord le jeu : ses réglages conseillés serviront ensuite.');
    expect(libelleEtat(reglage('a', 'pas_pour_ta_version', { motif: 'inconnue' }))).toBe('Frogtend ne connaît pas la version de ton jeu');
    expect(libelleEtat(reglage('a', 'pas_pour_ta_version', { motif: '1.5' }))).toBe('Pas pour ta version (1.5)');
    expect(libelleEtat(reglage('a', 'dossier_absent'))).toContain('Lance le jeu une fois');
    expect(libelleEtat(reglage('a', 'deja_ainsi'))).toContain('déjà réglé ainsi');
    expect(libelleEtat(reglage('a', 'pas_encore_gere'))).toContain('pas encore géré');
    expect(libelleEtat(reglage('a', 'impossible', { motif: 'Un fichier de réglages de ce jeu est en lecture seule.' }))).toBe('⚠ Un fichier de réglages de ce jeu est en lecture seule.');
    expect(libelleEtat(reglage('a', 'a_proposer'))).toBe('');
    expect((['pas_pour_ta_copie', 'pas_pour_ta_version', 'pas_encore_gere', 'dossier_absent', 'impossible'] as EtatReglage[]).every((e) => reglageGrise(reglage('a', e)))).toBe(true);
    expect(reglageGrise(reglage('a', 'a_proposer'))).toBe(false);
  });

  it('un réglage appliqué que Firehouse ne sert plus : « plus conseillé » (rien quand Firehouse est muet) ; une version plus récente : la mention', () => {
    expect(libelleEtat(reglage('a', 'posee', { de_moi: true, plus_servi: true }))).toBe('✅ appliqué — plus conseillé par Firehouse');
    expect(libelleEtat(reglage('a', 'posee', { de_moi: true, plus_servi: true }), true)).toBe('✅ appliqué');
    expect(libelleEtat(reglage('a', 'change_depuis', { de_moi: true, plus_servi: true }))).toContain('plus conseillé par Firehouse');
    expect(mentionMiseAJour(reglage('a', 'posee', { mise_a_jour: true }))).toBe('🔄 Firehouse a mis à jour ce réglage : remets-le comme avant, puis réapplique-le.');
    expect(mentionMiseAJour(reglage('a', 'posee'))).toBeNull();
    expect(mentionMiseAJour(reglage('a', 'a_proposer', { mise_a_jour: true }))).toBeNull();
  });

  it('la source en mots, jamais une adresse ; « vérifié sur » seulement s’il est servi ; l’intro ne nomme aucune source en dur', () => {
    expect(libelleSource(reglage('a', 'a_proposer'))).toBe('source : PCGamingWiki');
    expect(libelleSource(reglage('a', 'a_proposer', { verifie_sur: 'GOG v1.04' }))).toBe('source : PCGamingWiki · vérifié sur GOG v1.04');
    expect(libelleSource(reglage('a', 'a_proposer', { source_nom: null }))).toBe('');
    expect(PHRASE_INTRO).not.toContain('PCGamingWiki');
  });

  it('Firehouse muet, jeton refusé, lecture impossible : chacun sa phrase', () => {
    expect(phraseInjoignable(reglages([]), false)).toBeNull();
    expect(phraseInjoignable(reglages([], { injoignable: true }), true)).toBe(PHRASE_INJOIGNABLE);
    expect(phraseInjoignable(reglages([], { injoignable: true, jeton_refuse: true }), true)).toBe(PHRASE_JETON);
    expect(phraseInjoignable(null, true)).toBe(PHRASE_INJOIGNABLE);
    expect(phraseInjoignable(null, false)).toBe(PHRASE_ILLISIBLE);
    // Pas une panne du réseau : le vrai motif (jeu inconnu de Firehouse pour ce profil, erreur sur ce PC).
    expect(phraseInjoignable(reglages([], { injoignable: true, motif_injoignable: 'Ce jeu n’est pas connu de Firehouse pour ton profil.' }), true)).toBe('Ce jeu n’est pas connu de Firehouse pour ton profil.');
    expect(PHRASE_JETON).toContain('refusé le jeton');
  });
});

describe('l’accord unique', () => {
  it('conseillés à proposer pré-cochés, au choix et laissés de côté décochés ; focus sur « Annuler » ; le groupe nommé ; les révisions montrées', () => {
    const r = reglages([
      reglage('skyrim.sintrosequence', 'a_proposer'),
      reglage('skyrim.balwaysactive', 'a_proposer', { revision: 3 }),
      reglage('x', 'refusee', { conseille: true }),
      reglage('y', 'posee'),
      reglage('z', 'impossible', { conseille: true }),
    ]);
    const a = accordReglages('Skyrim', r);
    expect(a.elements.map((e) => [e.valeur, e.coche])).toEqual([
      ['skyrim.sintrosequence', true],
      ['skyrim.balwaysactive', false],
      ['x', false],
    ]);
    expect(a.montres).toEqual([
      ['skyrim.sintrosequence', 2],
      ['skyrim.balwaysactive', 3],
      ['x', 2],
    ]);
    expect(a.elements[2].detail).toContain('laissé de côté avant');
    expect(a.elements[0].detail).toBe('⭐ conseillé');
    expect(a.focusAnnuler).toBe(true);
    expect(a.libelleGroupe).toBe('Les réglages à appliquer');
    expect(a.lignes[0]).toContain('« Skyrim »');
    expect(proposables(r).map((x) => x.cle_reglage)).toEqual(['skyrim.sintrosequence', 'skyrim.balwaysactive', 'x']);
  });

  it('les alertes : anti-triche, effets, « Mes documents » (tout ce compte Windows)', () => {
    const r = reglages([reglage('skyrim.sintrosequence', 'a_proposer', { effets_fr: ['Démarrage plus rapide.'] }), reglage('b', 'a_proposer', { lignes: [ligne({ documents: false, lieu: 'dossier du jeu ▸ engine' })] })], {
      anti_triche: '⚠ Ce jeu a un anti-triche (BattlEye) : …',
    });
    const a = accordReglages('Skyrim', r);
    expect(a.alertes[0]).toContain('BattlEye');
    expect(a.alertes).toContain("⚠ Passer les vidéos d'introduction : Démarrage plus rapide.");
    expect(a.alertes).toContain(PHRASE_DOCUMENTS);
    // Sans ligne dans « Mes documents » : pas de phrase « compte Windows ».
    expect(accordReglages('X', reglages([reglage('b', 'a_proposer', { lignes: [ligne({ documents: false })] })])).alertes).not.toContain(PHRASE_DOCUMENTS);
  });

  it('le détail : fichier, lieu en mots, valeur avant → après, « absente », « le fichier sera créé » — jamais un chemin C:\\', () => {
    expect(ligneDetail(ligne())).toBe('Fichier : Skyrim.ini (Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC) — ligne sIntroSequence (section General) : aujourd’hui « 1 » → « 0 »');
    expect(ligneDetail(ligne({ actuelle: null, fichier_present: false, section: null }))).toBe(
      'Fichier : Skyrim.ini (Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC) — ligne sIntroSequence : aujourd’hui absente → « 0 » ; le fichier sera créé',
    );
    const a = accordReglages('Skyrim', reglages([reglage('skyrim.sintrosequence', 'a_proposer')]));
    expect(a.detail).toHaveLength(1);
    expect(a.detail.join('\n')).not.toMatch(/[A-Z]:\\/);
  });
});

describe('remettre comme avant', () => {
  it('celui d’un autre profil : une question (portée dite) ; le mien : aucune', () => {
    expect(questionRetrait(reglage('a', 'posee', { de_moi: true }))).toBeNull();
    expect(questionRetrait(reglage('skyrim.sintrosequence', 'posee', { auteur: 'Léa' }))).toBe("Remettre comme avant « Passer les vidéos d'introduction », appliqué par Léa ? Il vaut pour tout ce compte Windows.");
    expect(questionRetrait(reglage('a', 'posee', { lignes: [ligne({ documents: false })] }))).toContain('appliqué par un profil qui n’est plus sur ce PC ? Il vaut pour tout ce PC.');
  });

  it('le bilan : appliqués, laissés de côté, changés depuis l’accord, impossibles, écartés ; remises, changées depuis, gardées pour un mod', () => {
    expect(phraseBilan(null, 'pose')).toBeNull();
    expect(phraseBilan(bilan({ posees: 2, ecartees: 1 }), 'pose')).toBe('✅ 2 réglages appliqués. 1 réglage n’était plus proposé : rien n’y est fait.');
    expect(phraseBilan(bilan({ refusees: 1 }), 'pose')).toBe('1 réglage laissé de côté : il ne sera reproposé que s’il change.');
    expect(phraseBilan(bilan({ refusees: 2 }), 'pose')).toBe('2 réglages laissés de côté : ils ne seront reproposés que s’ils changent.');
    expect(phraseBilan(bilan({ changees: 1 }), 'pose')).toBe('1 réglage a changé chez Firehouse depuis ton accord : relis-le avant de l’appliquer.');
    expect(phraseBilan(bilan({ posees: 1, impossibles: 1 }), 'pose')).toBe('✅ 1 réglage appliqué. ⚠ 1 réglage n’a pas pu être appliqué : rien n’y est fait.');
    expect(phraseBilan(bilan({}), 'pose')).toBeNull();
    expect(phraseBilan(bilan({ remises: 1, laissees: 1 }), 'retrait')).toBe('↩ 1 ligne remise comme avant. 1 ligne avait changé depuis : Frogtend n’y a pas touché.');
    expect(phraseBilan(bilan({ gardees_mod: 2 }), 'retrait')).toBe('2 lignes sont gardées : un mod installé en a besoin.');
  });
});
