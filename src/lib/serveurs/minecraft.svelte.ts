// 🕹 SV5 : jouer au Minecraft d'un serveur avec l'installation Hikari DÉJÀ présente sur ce PC (Prism Launcher posé par
// Hikari-Setup.exe), lancée EN PLACE par le cœur. Pas d'installation ici (SV6) : rien d'installé → une ligne, sans
// bouton. L'état (absent, abîmé, prêt, déjà ouvert, Prism seul) est lu EN DIRECT par le cœur, gardé ici par clé de
// serveur et par profil, relu par la carte (relevé de la liste, retour sur la fenêtre, fin de partie). Le dossier de
// l'installation ne quitte jamais le cœur : l'interface ne passe que la clé du serveur.
import { api, estErreurCoeur } from '$lib/api';
import { informer, rejoindre, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { lancementImpossible } from '$lib/ludotheque/jeu.svelte';
import { gestesJeu } from './jouer.svelte';
import { partieServeur, partieServeurEnCours } from './partie-serveur.svelte';
import { AIDE_MINECRAFT_ABIME, avecMajuscule, fenetreMinecraft, type EtatMinecraft, type Serveur } from './serveurs';

/** L'état de Minecraft Hikari sur ce PC, par clé de serveur (et le profil qui l'a lu). */
export const etatsMinecraft = $state<Record<string, { profil: string; etat: EtatMinecraft }>>({});

/** L'état lu pour ce serveur et ce profil, sinon `null` (jamais l'état lu pour un autre profil). */
export function etatMinecraft(cle: string, profil: string | null): EtatMinecraft | null {
  const e = etatsMinecraft[cle];
  return e && profil && e.profil === profil ? e.etat : null;
}

/** Le numéro de la dernière relecture demandée, par clé (seule la dernière compte). */
const numeros: Record<string, number> = {};

/** Relit l'état (lecture seule). Un échec n'efface rien, sauf un refus du cœur (plus de programme jouable, autre
 * profil) : l'état part, le bloc aussi. */
export async function relireEtatMinecraft(profil: string, cle: string): Promise<void> {
  const n = (numeros[cle] ?? 0) + 1;
  numeros[cle] = n;
  try {
    const etat = await api.serveurEtatMinecraft(profil, cle);
    if (numeros[cle] === n) etatsMinecraft[cle] = { profil, etat };
  } catch (e) {
    if (numeros[cle] === n && estErreurCoeur(e) && (e.sorte === 'refus' || e.sorte === 'perimee')) delete etatsMinecraft[cle];
  }
}

/** « ❓ Comment faire » quand l'installation est abîmée : une explication, rien ne se touche. */
export async function expliquerMinecraftAbime(): Promise<void> {
  await informer(AIDE_MINECRAFT_ABIME.titre, AIDE_MINECRAFT_ABIME.message);
}

/** « ▶ Jouer » : la fenêtre « 🎮 Rejoindre » d'abord (au canapé, avec l'avertissement clavier et souris), puis le cœur
 * lance Prism Launcher en place et suit la partie (session Firehouse, temps NON compté). Rend `parti`, `annule` ou
 * `refus` (le cœur a refusé : la liste est à relire). */
export async function jouerMinecraft(profil: string, s: Pick<Serveur, 'cle' | 'nom' | 'statut' | 'jeu_nom' | 'programme'>, canape: boolean): Promise<'parti' | 'annule' | 'refus'> {
  if (!s.programme || gestesJeu[s.cle] || lancementImpossible() || partieServeurEnCours()) return 'annule';
  const f = fenetreMinecraft(s, { canape });
  gestesJeu[s.cle] = true;
  try {
    // Rien à copier ni à taper : Minecraft rejoint le serveur tout seul (l'adresse reste sur la carte).
    const oui = await rejoindre(f.titre, { message: f.message, etapes: f.etapes, libelleValider: f.libelleValider });
    // Pendant la fenêtre : une partie a pu partir ailleurs.
    if (!oui || lancementImpossible() || partieServeurEnCours()) return 'annule';
    return await lancer(profil, s.cle, false);
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatMinecraft(profil, s.cle);
  }
}

/** « ▶ Reprendre la partie » : Minecraft est déjà ouvert mais Frogtend ne le suit pas — suivi sans rien relancer, sans
 * la fenêtre (la personne est déjà dans le jeu). */
export async function reprendreMinecraft(profil: string, s: Pick<Serveur, 'cle' | 'programme'>): Promise<'parti' | 'annule' | 'refus'> {
  if (!s.programme || gestesJeu[s.cle] || lancementImpossible() || partieServeurEnCours()) return 'annule';
  gestesJeu[s.cle] = true;
  try {
    return await lancer(profil, s.cle, true);
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatMinecraft(profil, s.cle);
  }
}

async function lancer(profil: string, cle: string, reprise: boolean): Promise<'parti' | 'annule' | 'refus'> {
  partieServeur.ouverture = cle;
  try {
    if (reprise) await api.serveurReprendreMinecraft(profil, cle);
    else await api.serveurJouerMinecraft(profil, cle);
    return 'parti';
  } catch (e) {
    // Le profil a changé entre-temps : rien à dire (la liste se relit pour le nouveau profil).
    if (estErreurCoeur(e) && e.sorte === 'perimee') return 'annule';
    toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    return 'refus';
  } finally {
    partieServeur.ouverture = null;
  }
}
