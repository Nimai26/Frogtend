// Une table Cheat Engine de /triche, lue sous ses deux formes (contrat 13 : un lien ; contrat 1.68 : une table servie,
// `nom`, `source` objet, `cible.plage.texte`). En attendant le lot des tables, Frogtend l'AFFICHE seulement (nom,
// version visée, origine, page d'origine) : jamais « [object Object] », jamais un titre vide.
import type { TableCeServie } from '$lib/api';

export interface TableCeAffichee {
  titre: string;
  version: string;
  origine: string;
  page: string | null;
}

const ORIGINES: Record<string, string> = { fearless: 'FearLess Revolution', depot: 'Firehouse' };

function texte(v: unknown): string {
  return typeof v === 'string' ? v.trim() : '';
}

export function tableCeAffichee(t: TableCeServie): TableCeAffichee {
  const src = t.source;
  const objet = src && typeof src === 'object' ? src : null;
  const sorte = texte(objet?.sorte);
  const auteur = texte(objet?.auteur);
  const origine = objet ? [ORIGINES[sorte] ?? sorte, auteur].filter(Boolean).join(' · ') : texte(src);
  const page = texte(t.page) || texte(objet?.url_affichee);
  return {
    titre: texte(t.titre) || texte(t.nom) || 'Table Cheat Engine',
    version: texte(t.version_jeu) || texte(t.cible?.plage?.texte),
    origine,
    // Seule une page web s'ouvre (jamais un autre schéma).
    page: /^https:\/\//i.test(page) ? page : null,
  };
}
