// 🕹 SV3 (admin) : éteindre ou redémarrer un serveur. La réponse de Firehouse n'arrive qu'à la FIN du geste (10 à 50 s,
// plusieurs minutes au pire) : le geste vit ICI, dans un état de module, et SURVIT à la vue (B au canapé, un autre
// onglet au bureau). La carte lit `pilotages` pour montrer « Il s'arrête… » et ne pas proposer un 2e geste ; au retour
// dans la vue, l'état en cours est montré. À la réponse : le toast (carte détruite ou non ; rien si le profil a changé),
// puis la liste est relue si elle est montée (relevé rapide forcé après un redémarrage), et l'entrée n'est retirée
// qu'après une VRAIE lecture de la liste (2 min au plus) : jusque-là, la liste dirait encore l'état d'AVANT.
//
// Rangé par CLÉ seule : un geste lancé par un profil bloque aussi les autres profils de ce PC et leur montre la
// pastille (aucune donnée privée : le geste et la clé du serveur).
import { api, estErreurCoeur } from '$lib/api';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { ATTENTE_LECTURE_MAX_MS, ATTENTE_RELECTURE_MS, avecMajuscule, demarrageLance, messageApresGeste, type GestePilotage } from './serveurs';

/** Les gestes en cours, par clé de serveur, avec le profil qui les a lancés. */
export const pilotages = $state<Record<string, { geste: GestePilotage; profil: string; n: number }>>({});

/** Le numéro du dernier geste lancé : une fin ne retire que SON entrée. */
let numero = 0;

/** Le geste en cours sur ce serveur, quel que soit le profil qui l'a lancé. */
export function pilotageEnCours(cle: string): GestePilotage | null {
  return pilotages[cle]?.geste ?? null;
}

/** Le refus d'un 2e geste (ici, ou par le verrou du cœur). */
export const DEJA_EN_COURS = '⚠ Un geste est déjà en cours sur ce serveur.';

/** Ce que la liste montée prête au geste : relire (vrai si une VRAIE lecture a eu lieu), et le traitement d'un 401
 * (dit une fois, plus aucun relevé). */
export interface BranchementListe {
  relire: (o?: { demarrage?: boolean }) => Promise<boolean> | boolean;
  jetonRefuse: (motif: string) => void;
}

const branchements: BranchementListe[] = [];

/** La liste montée se branche (le dernier branché sert) ; rend de quoi se débrancher. */
export function brancherListe(b: BranchementListe): () => void {
  branchements.push(b);
  return () => {
    const i = branchements.indexOf(b);
    if (i >= 0) branchements.splice(i, 1);
  };
}

const liste = () => branchements[branchements.length - 1] ?? null;

/** Les gestes finis qui attendent la prochaine lecture réussie de la liste. */
let attenteLecture: (() => void)[] = [];

/** Appelé par la liste à chaque lecture RÉUSSIE (état du jour). */
export function listeLue() {
  const a = attenteLecture;
  attenteLecture = [];
  for (const r of a) r();
}

/** Attend `p`, `ms` au plus ; rend ce qu'elle a donné, sinon `null`. */
async function auPlus<T>(p: Promise<T>, ms: number): Promise<T | null> {
  let minuteur: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([p, new Promise<null>((r) => (minuteur = setTimeout(() => r(null), ms)))]);
  } finally {
    clearTimeout(minuteur);
  }
}

/**
 * Lance un geste de pilotage (déjà CONFIRMÉ par la personne). Un geste déjà en cours sur ce serveur (quel que soit le
 * profil) : rien n'est envoyé, et c'est dit. La promesse `fin` se résout à la fin de tout (réponse, toast, relecture).
 */
export function piloter(profil: string, cle: string, geste: GestePilotage): { lance: boolean; fin: Promise<void> } {
  if (pilotages[cle]) {
    toast(DEJA_EN_COURS, 'alerte');
    return { lance: false, fin: Promise.resolve() };
  }
  const n = ++numero;
  pilotages[cle] = { geste, profil, n };
  return { lance: true, fin: suivre(profil, cle, geste, n) };
}

async function suivre(profil: string, cle: string, geste: GestePilotage, n: number) {
  let demarrage = false;
  let relire = true;
  try {
    const r = await api.serveurPiloter(profil, cle, geste);
    demarrage = demarrageLance(geste, r);
    toast(messageApresGeste(geste, r), 'ok');
  } catch (e) {
    if (estErreurCoeur(e) && e.sorte === 'perimee') {
      // Le profil a changé : silence (la liste se relit d'elle-même, pour le nouveau profil).
    } else if (estErreurCoeur(e) && e.sorte === 'jeton_refuse') {
      relire = false;
      const l = liste();
      if (l) l.jetonRefuse(e.motif);
      else toast(`⛔ ${e.motif}`, 'erreur');
    } else {
      // Tout autre refus est DIT (dont le verrou du cœur : « Un geste est déjà en cours sur ce serveur. »).
      toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    }
  }
  try {
    if (!relire) return;
    // La prochaine lecture réussie, inscrite AVANT la relecture (celle-ci peut l'être).
    let lue!: () => void;
    const prochaine = new Promise<void>((r) => (lue = r));
    attenteLecture.push(lue);
    const l = liste();
    // Liste montée : relue tout de suite (15 s au plus). Vrai si elle a vraiment lu.
    const relue = l ? await auPlus(Promise.resolve(l.relire({ demarrage })).catch(() => false), ATTENTE_RELECTURE_MS) : false;
    // Liste en pause (page cachée, partie en cours) ou absente : l'état local reste jusqu'à une vraie lecture, 2 min au
    // plus (au retour dans la vue, la liste lit d'abord, et l'entrée part alors).
    if (relue !== true) await auPlus(prochaine, ATTENTE_LECTURE_MAX_MS);
    attenteLecture = attenteLecture.filter((r) => r !== lue);
  } finally {
    if (pilotages[cle]?.n === n) delete pilotages[cle];
  }
}
