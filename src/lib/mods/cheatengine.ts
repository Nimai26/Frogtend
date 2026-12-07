// Brancher Cheat Engine sur un jeu (Seb, 21/10) : jamais avec un anti-triche connu ; un jeu en ligne, ou un jeu de
// boutique dont on ne sait rien, seulement après un avertissement et le oui de la personne. Le cœur revérifie.
import { api, estErreurCoeur, type IssueCheatEngine, type RisqueTriche } from '$lib/api';
import { confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { avecAbriAvant } from '$lib/parties/abriAvant';

/** Aucune sauvegarde trouvée à mettre à l'abri (le texte du cœur, `cheatengine::QUESTION_SANS_SAUVEGARDE`). */
export const QUESTION_SANS_SAUVEGARDE =
  'Frogtend n’a trouvé aucune sauvegarde à mettre à l’abri pour ce jeu. Brancher Cheat Engine quand même ?';

export type DecisionCheatEngine =
  | { sorte: 'libre' }
  | { sorte: 'refus'; titre: string; message: string }
  | { sorte: 'avertir'; titre: string; message: string };

/** Ce qu'on dit à la personne d'après le risque rendu par le cœur. */
export function decisionCheatEngine(r: RisqueTriche): DecisionCheatEngine {
  if (r.anti_triche)
    return {
      sorte: 'refus',
      titre: '🧰 Cheat Engine n’est pas permis pour ce jeu',
      message: `Ce jeu est protégé par un anti-triche (${r.anti_triche}). S’il voit Cheat Engine, ton compte peut être bloqué pour de bon. Frogtend ne le lancera donc pas sur ce jeu.`,
    };
  if (r.en_ligne || r.inconnu)
    return {
      sorte: 'avertir',
      titre: '⚠ Risque de bannissement',
      message: `${r.en_ligne ? 'Ce jeu se joue aussi en ligne.' : 'Frogtend ne sait pas si ce jeu se joue en ligne ou s’il a un anti-triche.'} Tricher dans un jeu en ligne peut faire bannir ton compte. Si tu continues, joue seul, hors ligne.`,
    };
  return { sorte: 'libre' };
}

/** Le même risque pour un MOD dans un jeu Steam (lot B3 : même règle que Cheat Engine). Contrat 1.67 : le cœur
 * (`mods_risque`) a déjà tenu compte du savoir du jeu ; un refus dit en plus la phrase de Firehouse quand il y en a une. */
export function decisionModSteam(r: RisqueTriche): DecisionCheatEngine {
  // Le refus que la pose dirait de toute façon (dossier trop grand pour être inspecté) : dit tel quel, AVANT.
  if (r.refus?.trim()) return { sorte: 'refus', titre: '🧩 Pas de mod pour ce jeu', message: r.refus.trim() };
  if (r.anti_triche) {
    const phrase = r.anti_triche_texte?.trim();
    return {
      sorte: 'refus',
      titre: '🧩 Pas de mod pour ce jeu',
      message: `Ce jeu est protégé par un anti-triche (${r.anti_triche}). Un mod peut faire bloquer ton compte pour de bon : Frogtend n’en installera pas.${phrase ? ` ${phrase}` : ''}`,
    };
  }
  if (r.en_ligne || r.inconnu)
    return {
      sorte: 'avertir',
      titre: '⚠ Risque de bannissement',
      message: `${r.en_ligne ? 'Ce jeu se joue aussi en ligne.' : 'Frogtend ne sait pas si ce jeu se joue en ligne ou s’il a un anti-triche.'} Un mod dans un jeu en ligne peut faire bannir ton compte. Si tu continues, joue seul, hors ligne, tant que le mod est là.`,
    };
  return { sorte: 'libre' };
}

/** Avant un mod dans un jeu Steam : `null` = on n'installe pas ; sinon l'accord à passer au cœur. Le risque illisible :
 * « inconnu » (la question d'avant) ; un jeton refusé (401) : dit, et rien ne s'installe. */
export async function accordModSteam(id: number): Promise<boolean | null> {
  let r: RisqueTriche;
  try {
    r = await api.modsRisque(id);
  } catch (e) {
    if (estErreurCoeur(e) && e.sorte === 'jeton_refuse') {
      toast(motifDuRefus(e), 'erreur');
      return null;
    }
    r = { anti_triche: null, en_ligne: null, inconnu: true };
  }
  const d = decisionModSteam(r);
  if (d.sorte === 'refus') {
    await informer(d.titre, d.message);
    return null;
  }
  if (d.sorte === 'avertir') return (await confirmer(d.titre, { message: d.message, libelleValider: 'Continuer quand même', danger: true })) ? true : null;
  return false;
}

/** Avant de brancher Cheat Engine sur le jeu `id` : `null` = on ne lance pas ; sinon l'accord à passer au cœur. Si le
 * risque n'a pas pu être lu, c'est « inconnu » : l'avertissement est posé (le cœur revérifie un anti-triche). */
export async function accordCheatEngine(id: number): Promise<boolean | null> {
  let r: RisqueTriche;
  try {
    r = await api.cheatengineRisque(id);
  } catch {
    r = { anti_triche: null, en_ligne: null, inconnu: true };
  }
  const d = decisionCheatEngine(r);
  if (d.sorte === 'refus') {
    await informer(d.titre, d.message);
    return null;
  }
  if (d.sorte === 'avertir') {
    return (await confirmer(d.titre, { message: d.message, libelleValider: '🧰 Brancher quand même', danger: true })) ? true : null;
  }
  return false;
}

/** Avant de brancher Cheat Engine sur le jeu `id` (bureau et canapé : le même parcours que le trainer, à la manette
 * comme à la souris — que des fenêtres maison) :
 * 1. le risque (`accordCheatEngine` : anti-triche = refus ; en ligne ou inconnu = avertissement) ;
 * 2. les parties à l'abri (« 🛟 Tes parties d'abord… », déclencheur `avant_cheatengine`), sans question si elles le
 *    sont ; un échec : la fenêtre maison habituelle (Réessayer, Continuer sans abri, Annuler) ;
 * 3. aucune sauvegarde trouvée : « Brancher Cheat Engine quand même ? » (focus sur Annuler ; la réponse est retenue
 *    pour ce jeu, et se défait par « 🛟 Me redemander pour les sauvegardes » dans 🎯 Triches et mods). Si elle ne peut
 *    pas être retenue, c'est dit et rien ne se lance (le cœur refuserait sans elle).
 * `jeuPc` : un jeu PC (« Windows ») — un jeu d'émulateur garde ses parties chez l'émulateur.
 * Rend l'accord à passer au cœur (`cheatengineLancer`), ou `null` : rien ne se lance. */
export async function preparerBranchement(id: number, jeuPc: boolean): Promise<boolean | null> {
  const accepte = await accordCheatEngine(id);
  if (accepte === null) return null;
  if (!jeuPc) return accepte;
  let aucune = false;
  const abri = await avecAbriAvant(
    id,
    'avant_cheatengine',
    async () => {
      aucune = !(await api.cheatengineAbriAvant(id));
      return true;
    },
    { jeuPc: true },
  );
  if (!abri) return null;
  if (aucune) {
    const oui = await confirmer('🛟 Aucune sauvegarde à l’abri', {
      message: `${QUESTION_SANS_SAUVEGARDE}\n\nTa réponse sera retenue pour ce jeu (« 🛟 Me redemander pour les sauvegardes » dans 🎯 Triches et mods pour la défaire).`,
      libelleValider: '🧰 Brancher quand même',
      danger: true,
    });
    if (!oui) return null;
    try {
      await api.cheatengineSansSauvegarde(id, true);
    } catch (e) {
      toast(`🛟 Ta réponse n’a pas pu être retenue (${motifDuRefus(e)}) : Cheat Engine n’est pas branché.`, 'erreur');
      return null;
    }
  }
  return accepte;
}

export type { IssueCheatEngine };

/** Le message après le lancement (revue 07/12, U2) : « branché » seulement si le script s'est branché à temps (L5).
 * Au canapé, rien qui demande un clavier (pas d'Alt+Tab). */
export function messageBranchement(issue: IssueCheatEngine, canape: boolean): { texte: string; type: 'neutre' | 'alerte' } {
  if (issue === 'branche')
    return {
      texte: canape
        ? '🧰 Cheat Engine est branché, derrière le jeu. Il se fermera avec lui. Pour t’en servir, il faut l’écran du PC (souris et clavier).'
        : '🧰 Cheat Engine est branché, derrière le jeu (Alt+Tab pour l’ouvrir). Il se fermera avec lui.',
      type: 'neutre',
    };
  if (issue === 'pas_branche')
    return {
      texte: '🧰 Cheat Engine s’est ouvert, mais il ne s’est pas branché sur le jeu (il a mis trop de temps à démarrer). Ferme-le, puis relance « 🧰 Cheat Engine ».',
      type: 'alerte',
    };
  return { texte: '🧰 Cheat Engine démarre, avec tes réglages à toi. Ils seront rangés dans ton profil à sa fermeture.', type: 'neutre' };
}

let branchementEnCours = false;

/** Un branchement est-il en route (risque, « 🛟 Tes parties d'abord… », lancement) ? Le menu en jeu ne se referme pas
 * pendant ce temps (B, bouton Xbox), et un second appui ne relance rien (revue 07/12, U1). */
export function brancherEnCours(): boolean {
  return branchementEnCours;
}

/** 🧰 Brancher Cheat Engine (`programme`) sur la partie en cours du jeu `id`, UNE fois à la fois : le parcours
 * `preparerBranchement`, puis le lancement, puis le message (`messageBranchement`). Rend l'issue, ou `null` (rien de
 * lancé, refus dit, ou un branchement déjà en route). */
export async function brancherCheatEngine(id: number, jeuPc: boolean, programme: string, canape: boolean): Promise<IssueCheatEngine | null> {
  if (branchementEnCours) return null;
  branchementEnCours = true;
  try {
    const accepte = await preparerBranchement(id, jeuPc);
    if (accepte === null) return null;
    const issue = await api.cheatengineLancer(programme, undefined, true, accepte);
    const m = messageBranchement(issue, canape);
    toast(m.texte, m.type);
    return issue;
  } catch (e) {
    toast(`Impossible de brancher Cheat Engine : ${motifDuRefus(e)}`, 'erreur');
    return null;
  } finally {
    branchementEnCours = false;
  }
}

let fermetureProposee = false;

/** L'événement « cheatengine » du cœur : resté ouvert après la partie (jamais tué en fin de partie, L3) → une fenêtre
 * maison (souris ou manette) avec « 🧰 Fermer Cheat Engine », qui passe par le cœur (son job, jamais son nom). Focus
 * sur Annuler : le fermer de force perd une table pas enregistrée. Une seule fenêtre à la fois. */
export async function surEvenementCheatEngine(e: { etat: string; message: string | null }): Promise<void> {
  if (e.etat !== 'reste_ouvert' || fermetureProposee) return;
  fermetureProposee = true;
  try {
    const oui = await confirmer('🧰 Cheat Engine est resté ouvert', {
      message: e.message ?? 'Cheat Engine est resté ouvert après la partie.',
      libelleValider: '🧰 Fermer Cheat Engine',
      danger: true,
    });
    if (!oui) return;
    const tous = await api.cheatengineFermer();
    toast(tous ? '🧰 Cheat Engine est fermé.' : '🧰 Cheat Engine ne s’est pas fermé : ferme-le depuis sa fenêtre.', tous ? 'neutre' : 'alerte');
  } catch (err) {
    toast(`Impossible de fermer Cheat Engine : ${motifDuRefus(err)}`, 'erreur');
  } finally {
    fermetureProposee = false;
  }
}

/** 🛟 « Me redemander pour les sauvegardes » : oublie la réponse « brancher quand même sans sauvegarde » retenue pour
 * ce jeu (U4). Rend vrai si c'est fait (dit en toast). */
export async function redemanderSansSauvegarde(id: number): Promise<boolean> {
  try {
    await api.cheatengineSansSauvegarde(id, false);
    toast('🛟 La question des sauvegardes sera reposée au prochain branchement de Cheat Engine.');
    return true;
  } catch (e) {
    toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}
