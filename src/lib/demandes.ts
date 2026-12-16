// Demander un jeu absent (lot 6) : ce qu'on montre pour un résultat de la recherche.
import type { LigneBoutique, ResultatRecherche } from '$lib/api';
import { DEMANDER_UNE_COPIE, libelleDansTaBibliotheque } from '$lib/ludotheque/origine';

/** Le jeu peut-il être demandé, et sinon pourquoi. `demandes` : les jeux déjà demandés pendant cette visite.
 * `bouton` : le texte du bouton quand il est demandable.
 * Contrat 1.69 : un jeu possédé dans une boutique (`deja.origine === 'boutique'`) n'est PAS dans le Catalogue Firehouse.
 * `deja` ne dit pas QUI le possède : `boutiquesDuProfil` (les `boutiques` des fiches gardées dans le cache du profil,
 * par numéro de fiche) le dit. À ce profil : sa boutique, sans demande ; sinon : un jeu demandable neutre (une copie
 * se demande, avec un `launchbox_id`), sans jamais dire que quelqu'un d'autre l'a (décision de Seb, 16/12). */
export function etatDemande(
  r: ResultatRecherche,
  demandes: number[],
  boutiquesDuProfil: Record<string, LigneBoutique[]> = {},
): { texte: string; demandable: boolean; bouton: string } {
  const bouton = '📨 Demander';
  if (demandes.includes(r.launchbox_id)) return { texte: '📨 Demandé', demandable: false, bouton };
  if (!r.deja) return { texte: '', demandable: true, bouton };
  if (r.deja.statut === 'possede' && r.deja.origine === 'boutique') {
    const a_moi = libelleDansTaBibliotheque(boutiquesDuProfil[String(r.deja.id)]);
    if (a_moi) return { texte: a_moi, demandable: false, bouton };
    return { texte: '', demandable: r.launchbox_id > 0, bouton: DEMANDER_UNE_COPIE };
  }
  if (r.deja.statut === 'possede') return { texte: '✅ Déjà dans le Catalogue Firehouse', demandable: false, bouton };
  return { texte: '⏳ Déjà demandé : Firehouse le cherche', demandable: false, bouton };
}

/** Les fiches `boutique` d'une liste de résultats (pour lire leurs `boutiques` dans le cache du profil). */
export function fichesBoutiqueDe(resultats: ResultatRecherche[]): number[] {
  return [...new Set(resultats.filter((r) => r.deja?.origine === 'boutique').map((r) => r.deja!.id))];
}
