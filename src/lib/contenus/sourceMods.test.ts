// 🧩 M2a : les petites fonctions de la liste commune des mods (nombres par onglet ou filtre, libellés, recherche).
import { describe, expect, it } from 'vitest';
import { chercherDans, ident, libelleChoix, nombresPar } from './sourceMods';

const CHOIX = [
  { cle: 'tout', libelle: 'Tout' },
  { cle: 'pairs', libelle: 'Pairs' },
];

describe('la liste commune des mods', () => {
  it('le nombre de mods de chaque onglet, et son libellé à la française', () => {
    const n = nombresPar([1, 2, 3, 4], CHOIX, (m, c) => c === 'tout' || m % 2 === 0);
    expect(n).toEqual({ tout: 4, pairs: 2 });
    expect(libelleChoix(CHOIX, 'pairs', 1234)).toBe(`Pairs (${(1234).toLocaleString('fr-FR')})`);
    expect(libelleChoix(CHOIX, 'inconnu', 0)).toBe('inconnu (0)');
  });

  it('la recherche : tous les mots, sans majuscules ni accents', () => {
    const index = [
      { libelle: 'Écran large 21:9', cle: 'a' },
      { libelle: 'Couleurs vives', cle: 'b' },
    ];
    expect([...chercherDans(index, 'ECRAN')]).toEqual(['a']);
    expect([...chercherDans(index, 'couleurs ecran')]).toEqual([]);
    expect(chercherDans(index, '').size).toBe(2);
  });

  it('les identifiants HTML d’un mod', () => {
    expect(ident('fiche', { cle: 'fr-0123' })).toBe('mod-fiche-fr-0123');
  });
});
