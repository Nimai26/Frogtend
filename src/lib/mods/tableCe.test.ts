import { describe, expect, it } from 'vitest';
import { tableCeAffichee } from './tableCe';

describe('une table Cheat Engine de /triche', () => {
  it('se lit sous la forme du contrat 13 (un lien)', () => {
    expect(tableCeAffichee({ titre: 'Table', version_jeu: '1.2', source: 'FearLess', page: 'https://exemple.org/t' })).toEqual({
      titre: 'Table',
      version: '1.2',
      origine: 'FearLess',
      page: 'https://exemple.org/t',
    });
  });

  it('se lit sous la forme du contrat 1.68, sans jamais « [object Object] »', () => {
    const a = tableCeAffichee({
      nom: 'Elden Ring — table de Hexinton',
      source: { sorte: 'fearless', url_affichee: 'https://fearlessrevolution.com/viewtopic.php?t=1', auteur: 'Hexinton' },
      cible: { plage: { texte: 'v1.16.1' } },
    });
    expect(a).toEqual({
      titre: 'Elden Ring — table de Hexinton',
      version: 'v1.16.1',
      origine: 'FearLess Revolution · Hexinton',
      page: 'https://fearlessrevolution.com/viewtopic.php?t=1',
    });
  });

  it('a toujours un titre, et n’ouvre qu’une page https', () => {
    const a = tableCeAffichee({ source: { sorte: 'depot', url_affichee: 'file:///C:/x' }, cible: null });
    expect(a).toEqual({ titre: 'Table Cheat Engine', version: '', origine: 'Firehouse', page: null });
    expect(tableCeAffichee({ page: 'javascript:alert(1)' }).page).toBeNull();
  });
});
