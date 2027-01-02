// Brancher Cheat Engine sur un jeu : un anti-triche connu (Seb, 09/12 : plus un refus), un jeu en ligne ou un jeu dont
// on ne sait rien (Seb, 21/10), seulement après la question « ⚠ Risque de bannissement » et le oui de la personne. Le
// risque se calcule comme celui des mods (savoir 1.67 lu : Cyberpunk « aucun » = plus de question). Le cœur revérifie.
// Les TRAINERS ne changent pas (toujours refusés sur un jeu à anti-triche).
// Les MODS (Seb, 08/12) : un anti-triche connu ne les refuse plus — une ligne dans l'accord de pose (voir
// `decisionModSteam`).
// Les TABLES servies par Firehouse (contrat 1.68, 09/12) : `poserTable` (accord avec la taille), `ouvrirTable`
// (question en français pour une table à script, puis le même branchement).
import { api, estErreurCoeur, taille, type IssueCheatEngine, type RisqueTriche, type TablePoseeCe } from '$lib/api';
import { confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { CE_TROP_ANCIEN, ceTropAncienPour, questionScript, SCRIPT_INCONNU, TABLE_ABIMEE, tableCeAffichee, texteRefusTable, type TableServieComplete } from './tableCe';

/** Aucune sauvegarde trouvée à mettre à l'abri (le texte du cœur, `cheatengine::QUESTION_SANS_SAUVEGARDE`). */
export const QUESTION_SANS_SAUVEGARDE =
  'Frogtend n’a trouvé aucune sauvegarde à mettre à l’abri pour ce jeu. Brancher Cheat Engine quand même ?';

export type DecisionCheatEngine =
  | { sorte: 'libre' }
  | { sorte: 'refus'; titre: string; message: string }
  | { sorte: 'avertir'; titre: string; message: string }
  /** Seb, 02/01 (« oui si possible pour moins d'avertissement ») : un jeu dont on ne sait RIEN — plus de fenêtre, une
   * note discrète (toast d'information) ; le branchement vaut acceptation du risque. */
  | { sorte: 'note'; ligne: string };

/** Seb (02/01) : la note discrète de Cheat Engine quand on ne sait pas si le jeu se joue en ligne. */
export const NOTE_RISQUE_INCONNU_CE = 'ℹ Frogtend ne sait pas si ce jeu se joue en ligne : dans le doute, triche hors ligne.';

/** Ce qu'on dit à la personne d'après le risque rendu par le cœur (Seb, 09/12 : un anti-triche connu pose la question
 * « ⚠ Risque de bannissement », comme pour les mods, avec la phrase propre à Cheat Engine). Un refus du cœur (aucun
 * aujourd'hui) : dit tel quel. */
export function decisionCheatEngine(r: RisqueTriche): DecisionCheatEngine {
  if (r.refus?.trim()) return { sorte: 'refus', titre: '🧰 Pas de Cheat Engine pour ce jeu', message: r.refus.trim() };
  if (r.anti_triche)
    return {
      sorte: 'avertir',
      titre: '⚠ Risque de bannissement',
      message: `${phraseAntiTriche(r, 'triche')} Si l’anti-triche voit Cheat Engine, ton compte peut être bloqué pour de bon. Si tu continues, joue seul.`,
    };
  if (r.en_ligne)
    return {
      sorte: 'avertir',
      titre: '⚠ Risque de bannissement',
      message: 'Ce jeu se joue aussi en ligne. Tricher dans un jeu en ligne peut faire bannir ton compte. Si tu continues, joue seul, hors ligne.',
    };
  // Seb, 02/01 : un risque INCONNU n'ouvre plus de fenêtre (comme les mods depuis le 30/12) : une note discrète.
  if (r.inconnu) return { sorte: 'note', ligne: NOTE_RISQUE_INCONNU_CE };
  return { sorte: 'libre' };
}

/** Ce qu'on dit à la personne avant un MOD ou un PACK PC (propre aux mods : Cheat Engine garde sa décision). */
export type DecisionMod =
  | { sorte: 'libre' }
  | { sorte: 'refus'; titre: string; message: string }
  | { sorte: 'avertir'; titre: string; message: string }
  /** Seb, 08/12 : un anti-triche connu — permis, sans fenêtre de plus : `ligne` est dite dans l'accord de pose. */
  | { sorte: 'anti_triche'; ligne: string }
  /** Seb, 30/12 : un jeu de boutique dont on ne sait RIEN — plus de fenêtre « Risque de bannissement » (perturbante pour
   * les débutants) : une ligne discrète dans l'accord de pose (`ligne`, jamais en alerte). */
  | { sorte: 'note'; ligne: string };

/** Seb (30/12) : la ligne discrète de l'accord d'un mod quand on ne sait pas si le jeu se joue en ligne. */
export const NOTE_RISQUE_INCONNU = 'ℹ Frogtend ne sait pas si ce jeu se joue en ligne : dans le doute, joue hors ligne tant que le mod est là.';

/** Le nom de secours du cœur pour un anti-triche sans nom (`ANTI_TRICHE_SANS_NOM`) : jamais dit entre parenthèses. */
const SANS_NOM = 'un anti-triche';

/** La phrase d'un jeu à anti-triche : celle du cœur ; seulement s'il n'en a pas dit, le même texte que lui
 * (`phrase_anti_triche_pour` : « les mods sont… » pour un mod, « la triche est… » pour Cheat Engine). */
function phraseAntiTriche(r: RisqueTriche, sujet: 'mods' | 'triche' = 'mods'): string {
  const t = r.anti_triche_texte?.trim();
  if (t) return t;
  const noms = r.anti_triche?.trim();
  const suite = sujet === 'mods' ? 'les mods sont à réserver au jeu hors ligne.' : 'la triche est à réserver au jeu hors ligne.';
  return noms && noms !== SANS_NOM ? `Ce jeu a un anti-triche (${noms}) : ${suite}` : `Ce jeu a un anti-triche : ${suite}`;
}

/** Le risque d'un MOD dans un jeu PC (lot B3 ; contrat 1.67 : le cœur, `mods_risque`, a déjà tenu compte du savoir du
 * jeu). `boutique` : un jeu de boutique — seul à poser la question d'un jeu en ligne ou inconnu.
 * - un refus du cœur (aucun aujourd'hui : un dossier trop grand pose la question, Seb 08/12) : dit tel quel, AVANT ;
 * - un anti-triche connu (Seb, 08/12) : permis, la phrase du cœur (`anti_triche_texte`) dans l'accord de pose — une
 *   seule ligne, même si le jeu se joue aussi en ligne ;
 * - un jeu de boutique qui se joue en ligne (CONNU) : « Risque de bannissement », comme avant ;
 * - un jeu de boutique dont on ne sait rien (Seb, 30/12 : « virer le plus possible ces avertissements ») : plus de
 *   fenêtre, une ligne discrète dans l'accord (`NOTE_RISQUE_INCONNU`) ; hors boutique, rien. */
export function decisionModSteam(r: RisqueTriche, boutique: boolean): DecisionMod {
  if (r.refus?.trim()) return { sorte: 'refus', titre: '🧩 Pas de mod pour ce jeu', message: r.refus.trim() };
  if (r.anti_triche) return { sorte: 'anti_triche', ligne: phraseAntiTriche(r) };
  if (boutique && r.en_ligne)
    return {
      sorte: 'avertir',
      titre: '⚠ Risque de bannissement',
      message: 'Ce jeu se joue aussi en ligne. Un mod dans un jeu en ligne peut faire bannir ton compte. Si tu continues, joue seul, hors ligne, tant que le mod est là.',
    };
  if (boutique && r.inconnu) return { sorte: 'note', ligne: NOTE_RISQUE_INCONNU };
  return { sorte: 'libre' };
}

/** Ce que l'accord d'un mod passe au cœur (`accepte`) et la ligne anti-triche à dire dans l'accord de pose (`ligne`,
 * `null` : aucune ; dite en ALERTE). `note` (Seb, 30/12) : la ligne discrète d'un jeu dont on ne sait rien, dite parmi
 * les lignes ordinaires de l'accord (jamais en alerte, le focus reste sur le oui) ; le oui de l'accord vaut alors
 * l'acceptation du risque (`accepte`, comme le « Continuer quand même » d'avant). */
export interface AccordMod {
  accepte: boolean;
  ligne: string | null;
  note: string | null;
}

/** Avant un mod dans un jeu PC (de boutique ou non) : `null` = on n'installe pas ; sinon l'accord à passer au cœur et
 * la ligne anti-triche de l'accord de pose. Le risque illisible : pour un jeu de boutique, « inconnu » (la ligne
 * discrète) ; hors boutique, libre et sans ligne (le cœur revérifie à la pose). Un jeton refusé (401) : dit, et rien ne
 * s'installe. Un anti-triche : `accepte` vaut le oui donné dans l'accord de pose, qui porte la ligne. `domaine` : le
 * domaine de Nexus qui sera posé (« Tous les mods », packs) — l'écran lit alors le même savoir que la pose. */
export async function accordModSteam(id: number, boutique: boolean, domaine: string | null = null): Promise<AccordMod | null> {
  let r: RisqueTriche;
  try {
    r = await api.modsRisque(id, domaine);
  } catch (e) {
    if (estErreurCoeur(e) && e.sorte === 'jeton_refuse') {
      toast(motifDuRefus(e), 'erreur');
      return null;
    }
    r = { anti_triche: null, en_ligne: null, inconnu: boutique };
  }
  const d = decisionModSteam(r, boutique);
  if (d.sorte === 'refus') {
    await informer(d.titre, d.message);
    return null;
  }
  if (d.sorte === 'anti_triche') return { accepte: true, ligne: d.ligne, note: null };
  if (d.sorte === 'note') return { accepte: true, ligne: null, note: d.ligne };
  if (d.sorte === 'avertir')
    return (await confirmer(d.titre, { message: d.message, libelleValider: 'Continuer quand même', danger: true })) ? { accepte: true, ligne: null, note: null } : null;
  return { accepte: false, ligne: null, note: null };
}

/** Avant de brancher Cheat Engine sur le jeu `id` : `null` = on ne lance pas ; sinon l'accord à passer au cœur. Si le
 * risque n'a pas pu être lu, c'est « inconnu » : depuis le 02/01 (Seb), une note discrète, sans fenêtre (le cœur
 * revérifie). Un anti-triche connu ou un jeu en ligne : la question « ⚠ Risque de bannissement » (Seb, 09/12). */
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
  if (d.sorte === 'note') {
    // Le clic sur « Brancher » vaut acceptation du risque inconnu (le cœur l'exige) ; la note est dite sans bloquer.
    toast(d.ligne, 'neutre');
    return true;
  }
  return false;
}

/** Avant de brancher Cheat Engine sur le jeu `id` (bureau et canapé : le même parcours que le trainer, à la manette
 * comme à la souris — que des fenêtres maison) :
 * 1. le risque (`accordCheatEngine` : anti-triche ou en ligne = « ⚠ Risque de bannissement » ; inconnu = une note) ;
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

/** Une table POSÉE à ouvrir avec Cheat Engine : son nom posé, et le oui à la question de son script. */
export interface TableAOuvrir {
  nom: string;
  scriptAccepte: boolean;
}

/** 🧰 Brancher Cheat Engine (`programme`) sur la partie en cours du jeu `id`, UNE fois à la fois : le parcours
 * `preparerBranchement`, puis le lancement (avec la `table` posée, s'il y en a une), puis le message
 * (`messageBranchement`). Rend l'issue, ou `null` (rien de lancé, refus dit, ou un branchement déjà en route). */
export async function brancherCheatEngine(id: number, jeuPc: boolean, programme: string, canape: boolean, table?: TableAOuvrir): Promise<IssueCheatEngine | null> {
  if (branchementEnCours) return null;
  branchementEnCours = true;
  try {
    const accepte = await preparerBranchement(id, jeuPc);
    if (accepte === null) return null;
    const issue = table
      ? await api.cheatengineLancer(programme, table.nom, true, accepte, table.scriptAccepte)
      : await api.cheatengineLancer(programme, undefined, true, accepte);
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

/** ⬇ Poser une table servie (contrat 1.68) pour le jeu `id` : l'accord d'abord, avec sa taille (jamais de téléchargement
 * sans lui), puis le cœur la relit chez Firehouse, la télécharge et vérifie taille et empreinte. Une version plus
 * récente se pose À CÔTÉ de l'ancienne (jamais effacée) ; une table abîmée se repose (l'abîmée est mise de côté). Rend la table posée, ou `null` (non, refus ou échec : dit). */
export async function poserTable(id: number, t: TableServieComplete, nouvelleRevision = false): Promise<TablePoseeCe | null> {
  const titre = tableCeAffichee(t).titre;
  const oui = await confirmer(nouvelleRevision ? '⬆ Poser la version plus récente ?' : '⬇ Poser cette table ?', {
    message: [
      `« ${titre} » (${taille(t.taille)}) sera téléchargée depuis Firehouse et rangée avec le jeu. Le jeu lui-même n’est pas modifié.`,
      nouvelleRevision ? 'L’ancienne version de la table reste à côté : rien n’est effacé.' : '',
      'Elle s’ouvre ensuite dans Cheat Engine pendant une partie de ce jeu.',
    ]
      .filter(Boolean)
      .join('\n'),
    libelleValider: nouvelleRevision ? '⬆ Poser la version plus récente' : '⬇ Poser',
  });
  if (!oui) return null;
  try {
    const p = await api.cheatengineTablePoser(id, t.cle, t.revision);
    toast(`✅ Table posée : « ${titre} ».`);
    return p;
  } catch (e) {
    toast(`La table n’est pas posée : ${motifDuRefus(e)}`, 'erreur');
    return null;
  }
}

/** 🧰 Ouvrir une table POSÉE (`posee` : la version servie, ou une plus ancienne gardée, ou une table que Firehouse ne
 * sert plus — y compris hors ligne) dans Cheat Engine, branché sur la partie en cours du jeu `id` (fenêtres maison
 * seulement) :
 * - un refus servi, une table abîmée sur le disque : dits, rien ne s'ouvre ;
 * - un Cheat Engine trop ancien : dit, avec « 🧰 Mettre à jour les outils » (la fenêtre des outils du démarrage) ;
 * - une table à script (notée à la pose, OU dite par Firehouse) : LA question en français (focus sur Annuler) — non :
 *   rien ne s'ouvre ; oui : Cheat Engine charge la table sans SA question anglaise ;
 * - puis le branchement habituel (risque, parties à l'abri). Le cœur relit la table juste avant de la donner.
 * `servie` : la table servie de même clé (sa relecture et son refus), `null` si Firehouse ne l'a pas dite. */
export async function ouvrirTable(
  id: number,
  jeuPc: boolean,
  programme: string,
  posee: TablePoseeCe,
  servie: TableServieComplete | null,
  versionCe: string | null,
  canape: boolean,
): Promise<IssueCheatEngine | null> {
  const refus = typeof servie?.refus === 'string' && servie.refus.trim() ? texteRefusTable(servie.refus) : null;
  if (refus) {
    await informer('🧰 Cette table ne s’ouvre pas', refus);
    return null;
  }
  if (!posee.intacte) {
    await informer('🧰 Cette table ne s’ouvre pas', TABLE_ABIMEE);
    return null;
  }
  // La version demandée : celle de la version servie si c'est la même, sinon celle notée à la pose.
  const memeVersion = servie && servie.revision === posee.revision ? servie : null;
  const ceMin = memeVersion?.securite?.ce_min ?? posee.ce_min;
  if (ceTropAncienPour(ceMin, versionCe)) {
    const maj = await confirmer('🧰 Cheat Engine est trop ancien', { message: CE_TROP_ANCIEN, libelleValider: '🧰 Mettre à jour les outils' });
    if (maj) {
      const { proposerOutils } = await import('$lib/emulateurs/outils.svelte');
      await proposerOutils();
    }
    return null;
  }
  let scriptAccepte = false;
  const servieScript = memeVersion ? questionScript(memeVersion.securite) : null;
  const question = servieScript ?? (posee.script ? SCRIPT_INCONNU : null);
  if (question) {
    scriptAccepte = await confirmer('🧰 Une table avec un script', {
      message: `${question}\n\nL’ouvrir dans Cheat Engine ?`,
      libelleValider: '🧰 Ouvrir la table',
      danger: true,
      focusAnnuler: true,
    });
    if (!scriptAccepte) return null;
  }
  return brancherCheatEngine(id, jeuPc, programme, canape, { nom: posee.nom, scriptAccepte });
}
