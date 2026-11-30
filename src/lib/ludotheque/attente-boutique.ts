// Attente des boutiques (30/11, ✅ Seb) : pendant qu'une boutique prépare un jeu (VC++, mise à jour…), Frogtend attend
// jusqu'à 20 minutes. Le cœur envoie l'événement `attente-boutique` {jeu, etat, secondes} ; ici, la fenêtre maison
// « ⏳ Steam prépare « Palworld »… 2 min 40 » avec « Arrêter d'attendre », et les refus dits à la personne.

import { api, estErreurCoeur } from '$lib/api';
import { attente, fermerToast, informer, toast, type Attente } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { messageAttenteBoutique, titreAttenteBoutique, type EtatAttenteBoutique } from '$lib/boutiques/jeu-boutique';

/** Sans signal de préparation, la fenêtre s'ouvre après ce temps (le toast suffit avant). */
export const OUVERTURE_FENETRE_S = 60;

/** Ce que le cœur envoie pendant l'attente. */
export interface EvenementAttente {
  jeu: number;
  etat: EtatAttenteBoutique;
  secondes: number;
}

interface Suivi {
  /** Le toast du lancement (« Steam lance… »), fermé avec la fenêtre. */
  toast: number | null;
  titre: string;
  nom: string;
  auCanape: boolean;
  fenetre: Attente | null;
  arretDemande: boolean;
}

const suivis = new Map<number, Suivi>();

/** L'attente de ce jeu commence (▶ Jouer d'un jeu de boutique). Rend de quoi la finir (fermer la fenêtre et le toast
 * `toastLancement`), dans le `finally` de l'appelant. `nom` : le nom de la boutique DU jeu. */
export function commencerAttenteBoutique(id: number, titre: string, nom: string, auCanape: boolean, toastLancement: number | null = null): () => void {
  suivis.set(id, { toast: toastLancement, titre, nom, auCanape, fenetre: null, arretDemande: false });
  return () => finirAttenteBoutique(id);
}

/** Ferme la fenêtre d'attente de ce jeu et son toast (sans effet si c'est déjà fait). */
export function finirAttenteBoutique(id: number) {
  const s = suivis.get(id);
  if (!s) return;
  s.fenetre?.fermer();
  if (s.toast !== null) fermerToast(s.toast);
  suivis.delete(id);
}

/** L'événement `attente-boutique` : ouvre la fenêtre quand la boutique prépare le jeu (ou après 60 s), puis la met à
 * jour. Un jeu dont l'attente n'est pas suivie ici : rien. */
export function surAttenteBoutique(e: EvenementAttente) {
  const s = suivis.get(e.jeu);
  if (!s || s.arretDemande) return;
  const titre = titreAttenteBoutique(s.nom, s.titre, e.etat, e.secondes);
  if (s.fenetre) {
    s.fenetre.maj(titre);
    return;
  }
  if (e.etat === 'attend' && e.secondes < OUVERTURE_FENETRE_S) return;
  // La fenêtre prend le relais du toast « Steam lance… » : un seul message à la fois.
  if (s.toast !== null) {
    fermerToast(s.toast);
    s.toast = null;
  }
  const fenetre = attente(titre, {
    message: messageAttenteBoutique(s.nom, s.auCanape),
    libelleAnnuler: 'Arrêter d’attendre',
    messageArret: 'Frogtend arrête d’attendre…',
    surAnnuler: () => {
      s.arretDemande = true;
      // Le refus qui suit (sorte `perimee`) est tu. Une commande qui échoue : dit, et la fenêtre redevient normale.
      api.jeuArreterAttente(e.jeu).catch((err: unknown) => {
        s.arretDemande = false;
        fenetre.retablir();
        toast(`Frogtend n’a pas pu arrêter d’attendre : ${motifDuRefus(err)}`, 'erreur');
      });
    },
  });
  s.fenetre = fenetre;
}

/** La personne a-t-elle demandé d'arrêter d'attendre ce jeu ? */
export function attenteArretee(id: number): boolean {
  return suivis.get(id)?.arretDemande ?? false;
}

/** Un refus de ▶ Jouer qui se dit autrement qu'en simple toast. Rend vrai s'il a été traité.
 * - `perimee` : TU seulement si la personne a appuyé sur « Arrêter d'attendre » pour ce jeu (`id`) ; sinon un toast
 *   « Impossible de lancer le jeu : … ».
 * - `prevenir` : une fenêtre maison qui reste ; pour un jeu de boutique dont Frogtend a cessé d'attendre, son titre dit
 *   « ⏳ « X » ne s'est pas encore ouvert ».
 * `id` : l'attente de ce jeu (fenêtre « ⏳ … » et toast) est fermée AVANT la fenêtre du refus. */
export async function direRefusDeJouer(e: unknown, titre: string, id?: number): Promise<boolean> {
  if (!estErreurCoeur(e)) return false;
  if (e.sorte !== 'perimee' && e.sorte !== 'prevenir') return false;
  // Lu AVANT de finir l'attente (qui oublie le drapeau).
  const arretee = id !== undefined && attenteArretee(id);
  const deBoutique = id !== undefined && suivis.has(id);
  if (id !== undefined) finirAttenteBoutique(id);
  if (e.sorte === 'perimee') {
    if (!arretee) toast(`Impossible de lancer le jeu : ${motifDuRefus(e)}`, 'erreur');
    return true;
  }
  await informer(deBoutique ? `⏳ « ${titre} » ne s’est pas encore ouvert` : `▶ « ${titre} » ne peut pas encore se lancer`, e.motif);
  return true;
}
