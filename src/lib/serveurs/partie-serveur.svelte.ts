// 🕹 SV5 : la partie d'un SERVEUR suivie par Frogtend (Minecraft Hikari lancé en place par Prism Launcher). Le cœur
// la tient sous le verrou d'un émulateur ouvert seul (aucune autre partie pendant ce temps) et l'annonce par
// l'événement « partie-serveur » (début, fin). Cet état est À PART de celui des émulateurs : la carte du serveur dit
// « ▶ En cours » (jamais « ⏸ Un émulateur est ouvert »), les autres cartes « ⏸ Une autre partie est en cours ».
// Aucun chemin, aucune adresse ici : la clé du serveur, le nom du jeu, l'id de la partie.
import { listen } from '@tauri-apps/api/event';
import { isTauri } from '@tauri-apps/api/core';
import { api } from '$lib/api';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { messageFinMinecraft } from './serveurs';

/** La partie de serveur en cours (`cle` : sa clé, sinon `null`) ; `ouverture` : la clé dont le lancement est demandé
 * (« ⏳ Un instant… », aucun autre lancement pendant ce temps). */
export const partieServeur = $state<{ cle: string | null; nom: string | null; id: number | null; ouverture: string | null }>({
  cle: null,
  nom: null,
  id: null,
  ouverture: null,
});

/** Une partie de serveur est en cours (ou se lance) : aucun autre lancement. */
export function partieServeurEnCours(): boolean {
  return partieServeur.cle !== null || partieServeur.ouverture !== null;
}

/** Le refus de ▶ Jouer (ludothèque) pendant une partie de serveur, sinon `null`. */
export function refusPendantPartieServeur(): string | null {
  if (!partieServeurEnCours()) return null;
  // Pendant l'ouverture, le nom n'est pas encore connu (il arrive avec l'événement de début).
  if (partieServeur.nom === null) return '⏳ Une partie se lance : attends un instant, puis réessaie.';
  return `▶ ${partieServeur.nom} est en cours : quitte-le d’abord, puis lance le jeu.`;
}

/** Pourquoi ▶ Jouer attend (infobulle et ligne sous le bouton grisé de la ludothèque), sinon `null`. */
export function raisonPendantPartieServeur(): string | null {
  if (!partieServeurEnCours()) return null;
  return `🕹 ${partieServeur.nom ?? 'Minecraft'} est en cours : quitte-le pour jouer.`;
}

/** L'événement du cœur (`commandes::EvenementPartieServeur`). */
export type EvenementPartieServeur = { sorte: 'debut'; cle: string; nom: string; id: number } | { sorte: 'fin'; cle: string; nom: string; prism_reste: boolean };

/** Le début ou la fin d'une partie de serveur. À la fin : Prism resté ouvert (ouvert par Frogtend) → on le dit ; la
 * carte relit l'état (transition « occupé → libre »). */
export function surEvenementPartieServeur(e: EvenementPartieServeur) {
  evenements++;
  if (e.sorte === 'debut') {
    partieServeur.cle = e.cle;
    partieServeur.nom = e.nom;
    partieServeur.id = e.id;
    return;
  }
  if (partieServeur.cle !== null && partieServeur.cle !== e.cle) return;
  partieServeur.cle = null;
  partieServeur.nom = null;
  partieServeur.id = null;
  if (e.prism_reste) toast(messageFinMinecraft(e.nom), 'neutre');
}

let ecoute = false;

/** Le nombre d'événements reçus : une relecture commencée AVANT un événement est périmée (jamais appliquée). */
let evenements = 0;

/** Écoute les parties de serveur (une seule fois), après avoir relu l'état du cœur (après un rechargement, la partie
 * en cours reste connue). */
export async function suivrePartieServeur() {
  if (ecoute || !isTauri()) return;
  ecoute = true;
  await listen<EvenementPartieServeur>('partie-serveur', (e) => surEvenementPartieServeur(e.payload));
  const vus = evenements;
  const p = await api.serveurPartieEtat().catch(() => null);
  // Un début ou une fin arrivé pendant la relecture dit l'état le plus récent : la relecture est ignorée.
  if (p && evenements === vus) surEvenementPartieServeur({ sorte: 'debut', ...p });
}
