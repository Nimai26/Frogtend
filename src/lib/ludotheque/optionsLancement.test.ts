// ZR1-d/e (✅ Seb 18/12) : la logique des options de lancement côté interface — la règle dite AVANT l'envoi (miroir
// de celle du cœur), les mots de la liste, le détail du menu ⚙ Gérer, le focus après un retrait, l'anti-triche.
import { describe, expect, it } from 'vitest';
import type { ListeOptionsLancement, OptionLancement, RisqueTriche } from '$lib/api';
import {
  ajoutPossible,
  dateOption,
  detailOptions,
  entreeOptionsVisible,
  ligneApresRetrait,
  phraseAntiTricheOption,
  phraseAvisOptions,
  phraseModeAvance,
  phrasesEnTete,
  questionRetrait,
  quiAPose,
  verifierOption,
} from './optionsLancement';

const option = (x: Partial<OptionLancement> = {}): OptionLancement => ({ valeur: '-nomovies', origine: 'personne', auteur: 'Seb', de_moi: true, date: '1797000000', valide: true, ...x });
const liste = (x: Partial<ListeOptionsLancement> = {}): ListeOptionsLancement => ({ options: [], applicable: true, motif: null, mode_avance: true, abime: false, max: 8, longueur_max: 64, ...x });

describe('la règle d’une option, dite avant l’envoi', () => {
  it('accepte les jetons sûrs (lettres sans accent, chiffres, - _ = . : + /), 1 à 64 caractères', () => {
    for (const v of ['-nomovies', '-dx11', '+set', 'fs_game=mod', '/nosplash', '-config:C:/x', 'a', 'x'.repeat(64)]) expect(verifierOption(v), v).toBeNull();
  });
  it('refuse le reste, en français', () => {
    expect(verifierOption('')).toBe('L’option est vide.');
    expect(verifierOption('x'.repeat(65))).toContain('au plus 64');
    expect(verifierOption('-a b')).toContain('espace');
    expect(verifierOption('a\nb')).toContain('une seule ligne');
    expect(verifierOption('"x"')).toContain('guillemet');
    expect(verifierOption('a\u0007b')).toContain('invisible');
    for (const c of ['%', '&', '|', '^', '<', '>', 'é', '\\', ';', '$', '`', '*', '?', '!', '(', ',']) expect(verifierOption(`a${c}b`), c).toContain(`« ${c} »`);
  });
  it('compte les caractères, pas les octets (le plafond du cœur)', () => {
    expect(verifierOption('a'.repeat(10), 9)).toContain('au plus 9');
  });
});

describe('les mots de la liste', () => {
  it('qui l’a posée : toi, un prénom, Frogtend, ou un profil parti', () => {
    expect(quiAPose(option())).toBe('posée par toi');
    expect(quiAPose(option({ de_moi: false, auteur: 'Léa' }))).toBe('posée par Léa');
    expect(quiAPose(option({ origine: 'frogtend', auteur: null, de_moi: false }))).toBe('posée par Frogtend');
    expect(quiAPose(option({ de_moi: false, auteur: null }))).toBe('posée par un profil qui n’est plus sur ce PC');
  });
  it('la date en jour/mois/année ; illisible : rien', () => {
    const s = String(Math.floor(new Date(2026, 11, 18, 12).getTime() / 1000));
    expect(dateOption(s)).toBe('le 18/12/2026');
    expect(dateOption('abc')).toBe('');
    expect(dateOption('0')).toBe('');
  });
  it('le détail de ⚙ Gérer : « aucune » ou les options ; une lecture qui a échoué : « ? », jamais « aucune »', () => {
    expect(detailOptions(null)).toBe('?');
    expect(detailOptions(liste({ abime: true }))).toBe('fichier abîmé');
    expect(detailOptions(liste())).toBe('aucune');
    expect(detailOptions(liste({ applicable: false, motif: 'x' }))).toBe('aucune (pas possible pour ce jeu)');
    expect(detailOptions(liste({ options: [option(), option({ valeur: '-dx11' })] }))).toBe('-nomovies -dx11');
    const cinq = ['-a', '-b', '-c', '-d', '-e'].map((valeur) => option({ valeur }));
    expect(detailOptions(liste({ options: cinq }))).toBe('-a -b -c … (5)');
  });
  it('en tête : le motif quand elles ne s’appliquent pas, et un fichier abîmé', () => {
    expect(phrasesEnTete(liste())).toEqual([]);
    expect(phrasesEnTete(liste({ applicable: false, motif: 'Epic Games ne permet pas à Frogtend d’ajouter une option à ce jeu.' }))).toEqual(['Epic Games ne permet pas à Frogtend d’ajouter une option à ce jeu.']);
    const abime = phrasesEnTete(liste({ abime: true }))[0];
    expect(abime).toContain('abîmé');
    expect(abime).toContain('jamais effacé');
    expect(abime).not.toContain('prochain ajout');
  });
  it('ajouter : mode avancé allumé, applicable, et moins de 8', () => {
    expect(ajoutPossible(liste())).toBe(true);
    expect(ajoutPossible(liste({ mode_avance: false }))).toBe(false);
    expect(ajoutPossible(liste({ applicable: false }))).toBe(false);
    expect(ajoutPossible(liste({ options: Array.from({ length: 8 }, (_, k) => option({ valeur: `-o${k}` })) }))).toBe(false);
  });
});

describe('le focus après un retrait et l’anti-triche', () => {
  it('la ligne voisine (celle qui prend sa place, sinon la précédente), sinon aucune', () => {
    expect(ligneApresRetrait(0, 2)).toBe(0);
    expect(ligneApresRetrait(2, 2)).toBe(1);
    expect(ligneApresRetrait(0, 0)).toBeNull();
  });
  it('L2 : le risque croisé du cœur — un anti-triche connu est dit (sans bloquer) ; inconnu ou illisible : dit aussi', () => {
    const r = (x: Partial<RisqueTriche>): RisqueTriche => ({ anti_triche: null, en_ligne: null, inconnu: false, ...x });
    expect(phraseAntiTricheOption(r({ anti_triche: 'Easy Anti-Cheat' }))).toBe(
      '⚠ Ce jeu est protégé contre la triche (Easy Anti-Cheat) : une option de lancement peut y être vue comme une triche en ligne. À réserver au jeu hors ligne.',
    );
    expect(phraseAntiTricheOption(r({ anti_triche: 'un anti-triche' }))).toContain('contre la triche :');
    expect(phraseAntiTricheOption(r({}))).toBeNull();
    expect(phraseAntiTricheOption(r({ en_ligne: 'Steam' }))).toBeNull();
    expect(phraseAntiTricheOption(r({ inconnu: true }))).toContain('Frogtend n’a pas pu vérifier si ce jeu est protégé contre la triche');
    expect(phraseAntiTricheOption(null)).toContain('Frogtend n’a pas pu vérifier si ce jeu est protégé contre la triche');
  });
});

describe('relecture du 18/12', () => {
  it('S1 : l’entrée de ⚙ Gérer n’apparaît que si le jeu a des options, le mode avancé allumé, ou le fichier abîmé', () => {
    expect(entreeOptionsVisible(liste({ mode_avance: false }))).toBe(false);
    expect(entreeOptionsVisible(liste({ mode_avance: true }))).toBe(true);
    expect(entreeOptionsVisible(liste({ mode_avance: false, options: [option()] }))).toBe(true);
    expect(entreeOptionsVisible(liste({ mode_avance: false, abime: true }))).toBe(true);
    expect(entreeOptionsVisible(null)).toBe(true);
  });
  it('U5 : la phrase du mode avancé dit où l’allumer (au canapé : au bureau)', () => {
    expect(phraseModeAvance(false)).toBe('Pour ajouter tes propres options, allume 🧪 Mode avancé dans ⚙ Réglages ▸ 👤 Mon profil.');
    expect(phraseModeAvance(true)).toBe('Pour ajouter tes propres options, allume 🧪 Mode avancé dans ⚙ Réglages ▸ 👤 Mon profil (au bureau).');
  });
  it('U3 : l’avis après ▶ Jouer, en une phrase courte (bureau / canapé) ; un mot inconnu : rien', () => {
    expect(phraseAvisOptions('options_non_appliquees', 'Dune', false)).toBe('⌨ « Dune » lancé sans ses options de lancement (voir ⚙ Gérer le jeu)');
    expect(phraseAvisOptions('options_non_appliquees', 'Dune', true)).toBe('⌨ « Dune » lancé sans ses options de lancement (voir Ⓨ ▸ ⚙)');
    expect(phraseAvisOptions('options_ignorees', 'Dune', false)).toContain('sans certaines');
    expect(phraseAvisOptions('options_fichier_abime', 'Dune', false)).toContain('abîmé');
    expect(phraseAvisOptions('options_deja_lancee', 'Dune', false)).toContain('déjà ouvert');
    expect(phraseAvisOptions('galaxy', 'Dune', false)).toBeNull();
  });
  it('U2 : retirer l’option d’un autre pose une question courte ; la mienne, non', () => {
    expect(questionRetrait(option())).toBeNull();
    expect(questionRetrait(option({ valeur: '-x', de_moi: false, auteur: 'Léa' }))).toBe('Retirer « -x », posée par Léa ? Elle vaut pour tout ce PC.');
    const fr = questionRetrait(option({ valeur: '-x', origine: 'frogtend', auteur: null, de_moi: false }));
    expect(fr).toContain('posée par Frogtend');
    expect(fr).toContain('ne la remettra pas');
  });
});
