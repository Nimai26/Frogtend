// 🧩 M2a : les petites fonctions de la liste commune des mods (nombres par onglet ou filtre, libellés, recherche).
import { describe, expect, it } from 'vitest';
import { AIDE_RECHERCHE_SERVEUR, chercherDans, figer, ident, libelleChoix, nombresPar, RECHERCHE_SERVEUR_MIN, RECHERCHE_SERVEUR_MS, rechercheAEnvoyer } from './sourceMods';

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

  it('figer : chaque mod garde sa place d’avant l’action ; un nouveau venu suit son voisin ; sans ordre, rien ne bouge', () => {
    const m = (cle: string) => ({ cle });
    const [a, b, c, d, e] = ['a', 'b', 'c', 'd', 'e'].map(m);
    // « a » (remis, en tête) est rangé : son nouvel état le classerait après « c ».
    expect(figer([b, c, a], ['a', 'b', 'c']).map((x) => x.cle)).toEqual(['a', 'b', 'c']);
    // « d » entre dans la liste après coup : juste après « b », qui le précède.
    expect(figer([b, d, c, a], ['a', 'b', 'c']).map((x) => x.cle)).toEqual(['a', 'b', 'd', 'c']);
    // Un nouveau venu en tête reste en tête ; un mod disparu ne laisse pas de trou.
    expect(figer([e, c, a], ['a', 'b', 'c']).map((x) => x.cle)).toEqual(['e', 'a', 'c']);
    const l = [b, a];
    expect(figer(l, null)).toBe(l);
  });
});

describe('0.246.3 : la recherche chez Firehouse', () => {
  it('ne part qu’à partir de 3 caractères ; un champ vidé redemande la liste sans recherche', () => {
    expect(rechercheAEnvoyer('')).toBe('');
    expect(rechercheAEnvoyer('   ')).toBe('');
    expect(rechercheAEnvoyer('a')).toBeNull();
    expect(rechercheAEnvoyer(' ar ')).toBeNull();
    expect(rechercheAEnvoyer('arc')).toBe('arc');
    expect(rechercheAEnvoyer('  archive ')).toBe('archive');
    expect(rechercheAEnvoyer('é€')).toBeNull();
  });
  it('attend 800 ms sans frappe et dit que le mot est pris entier', () => {
    expect(RECHERCHE_SERVEUR_MIN).toBe(3);
    expect(RECHERCHE_SERVEUR_MS).toBe(800);
    expect(AIDE_RECHERCHE_SERVEUR).toBe('La recherche cherche le mot entier (ex. « archive », pas « arch »).');
  });
});
