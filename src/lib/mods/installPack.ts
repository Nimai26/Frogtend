// 📦 M4a (04/12) : « Installer ce pack » (contrat 1.64). Seb : « je dis je veux ce pack et hop, c'est prêt », et ne dire
// oui que quand ça coûte. Le parcours (le cœur revérifie chaque étape) :
//  1. le risque (tout jeu PC) : anti-triche connu = une ligne dans l'accord unique (Seb, 08/12) ; jeu de boutique en
//     ligne ou inconnu = la question d'avant ;
//  2. MS3c (contrat 1.71) : le PRESET au choix, quand le pack (le conseillé, adapté à la copie) en propose — une fenêtre
//     `choisir` avec l'aperçu de chacun et « Garder l'image d'origine » ; annuler n'envoie rien ;
//  3. le plan du pack (calculé par Firehouse pour la version et la copie de ce PC, avec le preset choisi, de la MÊME
//     révision que le pack) → UN accord COURT (MS3c, forme de MS3a) : quoi, combien, combien de temps, l'adaptation à la
//     copie, les sautés, les parties si besoin ; les alertes toujours visibles ; les facultatifs en cases DÉCOCHÉES ; la
//     case « mettre aussi à jour les outils » ; tout le reste dans « 📋 Voir le détail ». Un seul bouton « ⬇ Installer » :
//     décision de Seb (15/12), JAMAIS de copie du jeu avant un pack ; un pack qui n'a rien à installer ici : dit ;
//  4. TOUT est préparé avant de rien poser, avec le parcours d'un mod seul (`installNexus.ts`) : préparation chez
//     Firehouse, plan, choix d'un installateur (repris du pack quand ils y sont ; sinon faits une fois et ENREGISTRÉS dans
//     le pack), outils. Ce qui arrête un élément est NOTÉ (jamais une fenêtre par élément) : il est sauté avec sa vraie
//     raison, jamais le pack ; un élément dont un prérequis REQUIS du pack n'a pas pu être préparé est sauté aussi. Un
//     prérequis qui est aussi un élément du pack passe avant celui qui le demande ; chaque mod est posé une fois ;
//  5. un SECOND accord seulement si un plan prêt apporte un outil pas annoncé, ou si le plan du pack relu après la
//     préparation montre un conflit NOUVEAU ; un pack changé chez Firehouse (autre révision de BASE, jamais celle du
//     preset) : arrêt, à relancer ;
//  6. TOUTES les archives (mods et outils seuls) téléchargées sur le PC, rien n'est écrit dans le jeu ;
//  7. la pose en UNE occupation du jeu et UN abri des parties (`mods_pc_pack_debut` … `mods_pc_pack_fin`, rendu quoi qu'il
//     arrive) : les outils seuls d'abord, puis les mods dans l'ordre ; un élément qui échoue est sauté, les autres
//     continuent ;
//  8. UNE fenêtre à la fin : le bilan (installés, déjà là, sautés avec leur raison, gestes à faire à la main).
// MS3c : de l'accord au bilan, UNE fenêtre de progression (« Pack conseillé : 3 sur 10 — SkyUI ») avec « Annuler », qui
// s'arrête ENTRE deux mods (jamais au milieu d'une pose) — au lieu d'un message par mod.
// Jamais une boîte native ; tout se fait aussi à la manette (au canapé).
import { api, estErreurCoeur, type ConflitPackPc, type ElementPlanPackPc, type ModInstalle, type OutilModPc, type PlanPackPc, type PresetAuChoixPc } from '$lib/api';
import { accord, attente, choisir, confirmer, fermerToast, informer, toast, toastProgres, type Attente } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { aDesEmplacements } from '$lib/parties/parties';
import { auCanape } from '$lib/taodbox/canape';
import { accordModSteam } from './cheatengine';
import { poser, preparer, telecharger, type APoser, type ModAParcourir, type Parcours } from './installNexus';
import { accordOutil, deCiter, ideesDites, lireLanceur, nomOutilAffiche, nomPrerequis, REPLI_ELEMENT_PACK, REPLI_INCONNU } from './modsNexus';
import { ligneGardeFichiers, ligneParties } from './modsPc';
import { avecProgres } from './progres.svelte';
import {
  accordCourtPack,
  compatDouteuses,
  conflitsNouveaux,
  elementsSautes,
  optionsPresets,
  ordreDePose,
  SANS_PRESET,
  texteBilanPack,
  texteConflitsNouveaux,
  texteRienAInstaller,
  TEXTE_ARRET_AVANT_POSE,
  VALEUR_MAJ_OUTILS,
  type BilanPack,
} from './packs';

export { CASE_MAJ_OUTILS } from './packs';

/** Le pack a changé chez Firehouse pendant l'installation (une autre révision) : l'accord est à redonner. */
export const TEXTE_PACK_CHANGE = 'Le pack a changé chez Firehouse pendant l’installation : relance-la pour revoir ce qui sera posé. Rien n’a été téléchargé sur ton PC.';
/** MS3c : la question du preset (avant l'accord). */
export const TITRE_PRESET = '🎨 Quel style d’image veux-tu ?';
export const TEXTE_PRESET = 'Un style change les couleurs et la netteté du jeu. Choisis celui qui te plaît, ou garde l’image d’origine. Rien n’est encore téléchargé sur ton PC.';
/** Besoin 97 (Seb, 30/12 : « me demander à chaque fois ») : la question d'un conflit entre les deux packs. */
export const TITRE_CONFLIT_DEUX = '⚖ Deux mods ne vont pas ensemble';
/** Besoin 97 : un conflit apparu APRÈS les choix de la personne (ou plus de conflits qu'annoncé) : arrêt propre. */
export const TEXTE_CONFLIT_NOUVEAU = 'Un nouveau conflit est apparu entre les deux packs : relance « Installer les deux » pour choisir. Rien n’a été téléchargé sur ton PC.';
/** Besoin 97 : les choix d'installation d'un plan commun ne sont pas gardés dans un pack (ses numéros sont ceux du plan). */
export const CHOIX_PAS_GARDES_DEUX = '🧩 Tes choix servent pour cette installation (ils ne sont pas gardés dans les packs quand tu installes les deux).';

/** Besoin 97 : le texte d'un conflit — les deux mods, la raison, et ce que veut dire garder l'un. */
export function texteConflitDeux(c: ConflitPackPc): string {
  const [a, b] = c.noms.map((n) => n?.trim() || REPLI_ELEMENT_PACK);
  return [
    `${citerNom(a)} et ${citerNom(b)} ne peuvent pas être installés ensemble${c.raison?.trim() ? ` (${c.raison.trim()})` : ''}.`,
    'Choisis celui que tu gardes : l’autre sera sauté. Rien n’est encore téléchargé sur ton PC.',
  ].join('\n\n');
}

/** Besoin 97 : les deux choix d'un conflit (garder l'un ou l'autre), le premier en tête. */
export function optionsConflitDeux(c: ConflitPackPc): { valeur: number; libelle: string; premier?: boolean }[] {
  return c.mod_ids.map((m, i) => ({ valeur: m, libelle: `Garder ${citerNom(c.noms[i]?.trim() || REPLI_ELEMENT_PACK)}`, premier: i === 0 }));
}

const citerNom = (n: string) => `« ${n} »`;

/** Besoin 97 : un plan commun — le pack complété et les mods gardés après un conflit. */
interface Deux {
  avec: string;
  garder: number[];
}

/** MS3c : la phrase de la fenêtre de progression pendant l'arrêt demandé. */
export const MESSAGE_ARRET_PACK = 'Frogtend s’arrête après le mod en cours, un instant…';

// MS1 : un mod sans nom n'est jamais dit par son numéro.
const nomElement = (e: ElementPlanPackPc) => e.nom?.trim() || (e.mod_id ? REPLI_ELEMENT_PACK : (e.cle ?? 'élément'));
const jetonRefuse = (e: unknown) => estErreurCoeur(e) && e.sorte === 'jeton_refuse';
/** MS3c : la révision du pack SANS le preset (celle du pack lu ; `pack_revision` d'un Firehouse plus ancien). */
const revisionBase = (p: Pick<PlanPackPc, 'pack_revision' | 'pack_revision_base'>) => p.pack_revision_base || p.pack_revision;

/** Ce que la personne a décidé dans l'accord. */
interface Accord {
  majOutils: boolean;
  /** Les prérequis facultatifs cochés (posés), et ceux laissés décochés (jamais préparés ni posés). */
  facultatifsOui: Set<number>;
  facultatifsNon: Set<number>;
}

/** MS3c : ce que l'écran sait du pack avant de l'installer. */
export interface OptionsPack {
  /** Les presets proposés par le pack lu (`presets_au_choix`) : choisis APRÈS le clic, AVANT l'accord. */
  presets?: PresetAuChoixPc[] | null;
  /** Le nom de la fenêtre de progression (« Pack conseillé ») ; absent : le nom du pack. */
  etiquette?: string;
}

/** L'accord COURT (MS3c) : un seul bouton « ⬇ Installer » (jamais de copie du jeu, Seb 15/12), les cases des facultatifs
 * et de la mise à jour des outils, décochées. Des alertes : le focus d'office sur « Annuler ». `null` : annulé. */
async function demanderAccord(plan: PlanPackPc, boutique: string | null, antiTriche: string | null, pLanceur: Promise<string | null>, note: string | null = null, titre: string | null = null): Promise<Accord | null> {
  const garde = { fichiers: ligneGardeFichiers(boutique), parties: ligneParties(boutique) };
  // Lot LO (Seb, 15/12) : le lanceur de la boutique du jeu, lu dès le début d'`installerPack`, attendu ici.
  const lanceur = await pLanceur;
  const court = accordCourtPack(plan, garde, auCanape(), antiTriche, lanceur);
  // Seb (30/12) : un jeu dont on ne sait rien — une ligne discrète, jamais une alerte (le focus reste sur le oui).
  if (note) court.lignes.push(note);
  const coches = await accord<number | null>(titre ?? `📦 Installer « ${plan.pack.nom} » ?`, { ...court, libelleValider: '⬇ Installer', focusAnnuler: court.alertes.length > 0 });
  if (coches === null) return null;
  const oui = new Set(coches.filter((x): x is number => typeof x === 'number' && x > 0));
  const non = new Set(plan.prerequis_ajoutes.filter((x) => x.facultatif && !oui.has(x.mod_id)).map((x) => x.mod_id));
  return { majOutils: coches.includes(VALEUR_MAJ_OUTILS), facultatifsOui: oui, facultatifsNon: non };
}

/** 📦 Installe un pack (accord unique d'abord). Rend le bilan, ou `null` (rien d'installé : annulé, refusé, rien à faire). */
export async function installerPack(id: number, domaine: string, packId: string, o: OptionsPack = {}): Promise<BilanPack | null> {
  const j = tele.jeux[id];
  if (!j) return null;
  const boutique = j.installation?.boutique?.source ?? null;
  // Lot LO : le lanceur de la boutique, lu tout de suite (sans l'attendre), pour la ligne ℹ de l'accord.
  const pLanceur = lireLanceur(id, boutique);
  const profil = etat.profilOuvert?.id ?? null;
  try {
    // 1. Tout jeu PC : le risque D'ABORD (un refus : rien n'est lu). Un anti-triche connu (Seb, 08/12) : permis, sa
    // ligne dite dans l'accord unique ; un jeu de boutique en ligne ou inconnu : la question d'avant.
    // Le savoir du domaine du pack : l'écran dit ce que la pose dira.
    const a = await accordModSteam(id, !!boutique, domaine);
    if (a === null) return null;
    const risque = a.accepte;
    // 2. MS3c : le preset, quand le pack en propose (aucune question sinon). Annuler (B) : tout est annulé, rien ne part.
    let preset: number | null = null;
    const options = optionsPresets(o.presets, domaine);
    if (options.length) {
      const c = await choisir<number>(TITRE_PRESET, options, TEXTE_PRESET);
      if (c === null) return null;
      preset = c === SANS_PRESET ? null : c;
    }
    // 3. Le plan du pack, avec le preset (Firehouse peut mettre un moment à le calculer).
    const t = toastProgres('📦 Firehouse prépare le plan du pack…');
    let plan: PlanPackPc;
    try {
      plan = await api.modsPcPackPlan(id, domaine, packId, profil, preset);
    } finally {
      fermerToast(t);
    }
    if (!plan.installable) {
      await informer(`📦 ${plan.pack.nom}`, texteRienAInstaller(plan));
      return null;
    }
    const accordDonne = await demanderAccord(plan, boutique, a.ligne, pLanceur, a.note);
    if (!accordDonne) return null;
    return await installerPackAccepte(id, domaine, packId, plan, profil, risque, accordDonne, preset, o.etiquette?.trim() || plan.pack.nom);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return null;
  }
}

/** 📦 Besoin 97 (contrat 1.64 § 9) : « Installer les deux » — le pack `packId` et le pack qu'il complète (`avec`), en UN
 * plan commun calculé par Firehouse et UN accord. Chaque conflit entre les deux packs est DEMANDÉ à la personne (Seb,
 * 30/12 : « me demander à chaque fois ») ; le plan est relu avec les mods gardés, au plus autant de fois qu'il y avait de
 * conflits (un conflit de plus : arrêt propre). Puis le parcours d'un pack, sans rien en retirer. Sans preset : le plan
 * commun se calcule sur les packs tels quels. Rend le bilan, ou `null` (rien d'installé). */
export async function installerLesDeux(id: number, domaine: string, packId: string, avec: string, o: OptionsPack = {}): Promise<BilanPack | null> {
  const j = tele.jeux[id];
  if (!j) return null;
  const boutique = j.installation?.boutique?.source ?? null;
  const pLanceur = lireLanceur(id, boutique);
  const profil = etat.profilOuvert?.id ?? null;
  try {
    const a = await accordModSteam(id, !!boutique, domaine);
    if (a === null) return null;
    const garder: number[] = [];
    const lirePlan = async () => {
      const t = toastProgres('📦 Firehouse prépare le plan des deux packs…');
      try {
        return await api.modsPcPackPlan(id, domaine, packId, profil, null, avec, garder.length ? [...garder] : null);
      } finally {
        fermerToast(t);
      }
    };
    let plan = await lirePlan();
    // Jamais un plan qui ne réunit pas les deux packs demandés (le cœur le vérifie aussi).
    if (plan.avec?.pack_id !== avec) {
      await informer(`📦 ${plan.pack.nom}`, TEXTE_CONFLIT_NOUVEAU);
      return null;
    }
    const permis = plan.conflits?.length ?? 0;
    let tranches = 0;
    while (plan.conflits?.length) {
      if (tranches + plan.conflits.length > permis) {
        await informer(`📦 ${plan.pack.nom}`, TEXTE_CONFLIT_NOUVEAU);
        return null;
      }
      for (const c of plan.conflits) {
        const garde = await choisir<number>(TITRE_CONFLIT_DEUX, optionsConflitDeux(c), texteConflitDeux(c));
        if (garde === null) return null;
        // Seulement l'un des deux mods du conflit (jamais une autre valeur).
        if (!c.mod_ids.includes(garde)) return null;
        garder.push(garde);
        tranches++;
      }
      plan = await lirePlan();
      if (plan.avec?.pack_id !== avec) {
        await informer(`📦 ${plan.pack.nom}`, TEXTE_CONFLIT_NOUVEAU);
        return null;
      }
    }
    if (!plan.installable) {
      await informer(`📦 ${plan.pack.nom}`, texteRienAInstaller(plan));
      return null;
    }
    const titre = `📦 Installer « ${plan.pack.nom} » et « ${plan.avec.nom} » ?`;
    const accordDonne = await demanderAccord(plan, boutique, a.ligne, pLanceur, a.note, titre);
    if (!accordDonne) return null;
    return await installerPackAccepte(id, domaine, packId, plan, profil, a.accepte, accordDonne, null, o.etiquette?.trim() || `${plan.pack.nom} + ${plan.avec.nom}`, { avec, garder });
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return null;
  }
}

/** Où en est la fenêtre de progression ; `arret` : « Annuler » demandé (on s'arrête entre deux mods). */
interface SuiviPack {
  arret: boolean;
  phase: PhasePack;
  i: number;
  n: number;
  nom: string;
}

/** Ce que rend le travail fait sous la fenêtre de progression : le bilan (ou rien), et ce qu'il reste à dire. */
interface Issue {
  bilan: BilanPack | null;
  dire: { titre: string; texte: string } | null;
  /** Une erreur à relancer APRÈS le bilan (un jeton refusé pendant la pose, quand des mods sont déjà posés). */
  erreur?: unknown;
}

/** La suite, une fois l'accord donné : UNE fenêtre de progression (« 3 sur 10 », Annuler entre deux mods), puis la
 * fenêtre de fin (le bilan, ou pourquoi rien n'a été posé), une fois la progression fermée. */
async function installerPackAccepte(
  id: number,
  domaine: string,
  packId: string,
  plan: PlanPackPc,
  profil: string | null,
  risque: boolean,
  accordDonne: Accord,
  preset: number | null,
  etiquette: string,
  deux: Deux | null = null,
): Promise<BilanPack | null> {
  const suivi: SuiviPack = { arret: false, phase: 'Préparation', i: 0, n: 0, nom: '' };
  const fen = attente(`📦 ${etiquette}`, { message: 'Frogtend prépare l’installation…', surAnnuler: () => (suivi.arret = true), messageArret: MESSAGE_ARRET_PACK });
  let issue: Issue;
  try {
    issue = await travailPack(id, domaine, packId, plan, profil, risque, accordDonne, preset, etiquette, fen, suivi, deux);
  } finally {
    fen.fermer();
  }
  if (issue.dire) await informer(issue.dire.titre, issue.dire.texte);
  // Un jeton refusé pendant la pose : le bilan de ce qui est déjà posé d'abord, puis le refus (dit par `installerPack`).
  if (issue.erreur !== undefined) throw issue.erreur;
  return issue.bilan;
}

/** Préparer, télécharger, puis poser en une occupation et un abri ; la fenêtre `fen` dit où on en est. */
async function travailPack(
  id: number,
  domaine: string,
  packId: string,
  plan: PlanPackPc,
  profil: string | null,
  risque: boolean,
  accordDonne: Accord,
  preset: number | null,
  etiquette: string,
  fen: Attente,
  suivi: SuiviPack,
  deux: Deux | null = null,
): Promise<Issue> {
  const { majOutils } = accordDonne;
  const nomPack = plan.pack.nom;
  const titreFin = `📦 « ${nomPack} »`;
  const arreteAvantPose = (): Issue => ({ bilan: null, dire: { titre: titreFin, texte: TEXTE_ARRET_AVANT_POSE } });
  const packChange = (motif?: string): Issue => ({ bilan: null, dire: { titre: `📦 ${nomPack}`, texte: motif ? `${TEXTE_PACK_CHANGE}\n\n${motif}` : TEXTE_PACK_CHANGE } });
  /** « Téléchargement : 3 sur 10 — SkyUI » : la phase et l'élément en cours ; la ligne du dessous dit le pack. */
  const etape = (phase: PhasePack, i: number, n: number, nom: string) => {
    Object.assign(suivi, { phase, i, n, nom });
    fen.maj(titreProgres(phase, i, n, nom), etiquette);
  };
  const installes: ModInstalle[] = await api.modsInstalles(id).catch(() => []);
  // Les révisions DE BASE du pack que la personne a acceptées (MS3c : jamais celle du preset) : celle du PLAN, et celles
  // que Frogtend crée lui-même en gardant des choix dans le pack (jamais une révision d'un autre).
  let revision = revisionBase(plan);
  const acceptees = new Set([revision]);
  let change = false;
  let choixNonGardesDits = false;
  /** Ce qui a arrêté l'élément en cours (noté par le parcours, jamais une fenêtre). */
  let motifNote: string | null = null;
  const bilan: BilanPack = { poses: [], deja: plan.elements.filter((e) => e.deja_pose).map(nomElement), sautes: elementsSautes(plan), aActiver: [] };
  const sauter = (nom: string, motif: string) => bilan.sautes.push({ nom, motif });
  const outilsAPoser = plan.outils.filter((o) => o.etat === 'a_poser');
  // MS3c : un prérequis facultatif laissé décoché n'est jamais annoncé (ni préparé, ni posé).
  const ajoutes = plan.prerequis_ajoutes.filter((x) => !x.facultatif || accordDonne.facultatifsOui.has(x.mod_id));
  const p: Parcours = {
    id,
    domaine,
    profil,
    risque,
    // Les mods ajoutés d'office (et les facultatifs cochés), annoncés dans l'accord avec leur fichier : pas de nouvel
    // accord pour eux.
    annonces: new Map(ajoutes.map((x) => [x.mod_id, x.fichier?.file_id ?? null] as [number, number | null])),
    facultatifsOui: accordDonne.facultatifsOui,
    facultatifsNon: accordDonne.facultatifsNon,
    poses: new Set(installes.filter((x) => x.etat === 'installe' && x.domaine === domaine && typeof x.mod_id === 'number').map((x) => x.mod_id as number)),
    prevus: new Set(),
    enCours: new Set(),
    noms: new Map([
      // MS1 : un nom vide (Firehouse ne l'a pas donné) n'entre pas : le parcours le demandera à Firehouse (route 2).
      ...plan.prerequis_ajoutes.filter((x) => x.nom?.trim()).map((x) => [x.mod_id, x.nom] as [number, string]),
      ...plan.elements.filter((e) => e.mod_id !== null && e.nom?.trim()).map((e) => [e.mod_id as number, e.nom] as [number, string]),
    ]),
    // Tout ce que l'accord unique a dit : outils (y compris ceux qui ont une nouvelle version), avertissements (chaque
    // idée), gestes à la main.
    outilsAnnonces: new Set(plan.outils.map((o) => o.cle)),
    majDecidees: new Map(plan.outils.filter((o) => o.etat === 'mise_a_jour').map((o) => [o.cle, majOutils] as [string, boolean])),
    majOutils,
    ideesDites: new Set(ideesDites(outilsAPoser, plan.avertissements)),
    gestesDits: new Set(plan.a_la_main),
    gestionnaire: plan.gestionnaire,
    pack: true,
    packTenu: false,
    gestesPoses: [],
    compatDites: new Set(compatDouteuses(plan).map((e) => e.mod_id as number)),
    noter: (_nom: string, motif: string) => {
      motifNote = motif;
    },
    // MS3c : chaque travail (préparation, téléchargement, pose) se montre dans la fenêtre du pack, jamais un message de plus.
    progres: (message, travail, depart) =>
      // Le titre dit la phase et le mod ; la ligne du dessous ne répète pas son nom : le pack, l'étape et les chiffres.
      avecProgres(message, false, travail, depart, undefined, (_m, e) =>
        fen.maj(titreProgres(suivi.phase, suivi.i, suivi.n, suivi.nom), [etiquette, e ? [e.etape, e.chiffres].filter(Boolean).join(' · ') : ''].filter(Boolean).join('\n')),
      ),
    // Les choix faits une fois pour un élément du pack : gardés dans le pack (un pack qui n'est pas à moi : pour cette fois).
    surChoix: async (m: ModAParcourir, choix: string[]) => {
      const e = plan.elements.find((x) => x.sorte === 'mod' && x.mod_id === m.mod_id);
      if (!e) return true;
      // Besoin 97 : dans un plan commun, les numéros sont ceux du plan, pas d'un pack : rien n'est gardé dans un pack.
      if (deux) {
        if (!choixNonGardesDits) toast(CHOIX_PAS_GARDES_DEUX);
        choixNonGardesDits = true;
        return true;
      }
      if (!plan.pack.a_moi) {
        if (!choixNonGardesDits) toast('🧩 Ce pack n’est pas à toi : tes choix servent pour cette installation (📋 copie-le dans tes packs pour les garder).');
        choixNonGardesDits = true;
        return true;
      }
      try {
        const r = await api.modsPcPackNoterChoix(id, domaine, packId, revision, e.index, m.mod_id, choix, profil);
        if (r.etat === 'fait') {
          revision = r.pack.revision;
          acceptees.add(r.pack.revision);
          toast(`🧩 Choix ${deCiter(m.nom)} gardés dans le pack : la prochaine fois, plus de question.`);
          return true;
        }
        change = true;
        return false;
      } catch (x) {
        if (jetonRefuse(x)) throw x;
        toast(`Les choix ${deCiter(m.nom)} n’ont pas pu être gardés dans le pack (${motifDuRefus(x)}) : ils servent pour cette installation.`, 'alerte');
        return true;
      }
    },
  };
  // 4. Tout préparer, dans l'ordre de pose (rien n'est téléchargé sur le PC avant que tout soit prêt).
  const ordre = ordreDePose(plan);
  const aPoser: APoser[] = [];
  /** Les mods du pack qui n'ont pas pu être préparés (ceux qui en ont REQUIS sont sautés aussi). */
  const echoues = new Map<number, string>();
  let aObtenu = false;
  const aPreparer = ordre.filter((x) => x.sorte === 'mod' && x.mod_id !== null && x.file_id_retenu !== null);
  for (const [k, e] of aPreparer.entries()) {
    // MS3c : « Annuler » s'arrête entre deux mods ; rien n'est encore posé.
    if (suivi.arret) return arreteAvantPose();
    if (e.mod_id === null || e.file_id_retenu === null) continue;
    // Chaque mod une seule fois (un prérequis déjà préparé, ou déjà posé).
    if (p.poses.has(e.mod_id) || p.prevus.has(e.mod_id)) continue;
    const m: ModAParcourir = { mod_id: e.mod_id, nom: nomElement(e), fichier: { file_id: e.file_id_retenu, nom: nomElement(e), version: null, taille: e.taille_octets }, choix: e.choix };
    etape('Préparation', k + 1, aPreparer.length, m.nom);
    // Un prérequis REQUIS du pack qui n'a pas pu être préparé : celui-ci est sauté (aucune nouvelle question). MS3c : un
    // FACULTATIF qui a échoué ne fait jamais sauter l'élément (il se pose sans lui).
    const facultatifs = new Set(e.prerequis_facultatifs ?? []);
    const manque = e.prerequis.find((x) => !facultatifs.has(x) && echoues.has(x));
    if (manque !== undefined) {
      sauter(m.nom, `il a besoin ${deCiter(echoues.get(manque) ?? REPLI_INCONNU)}, qui n’a pas pu être préparé`);
      echoues.set(e.mod_id, m.nom);
      continue;
    }
    const avant = aPoser.length;
    let ok = false;
    motifNote = null;
    try {
      ok = await preparer(p, m, aPoser);
    } catch (x) {
      if (jetonRefuse(x)) throw x;
      motifNote = motifDuRefus(x);
    }
    if (change) return packChange();
    if (!ok) {
      // Ce qui avait été préparé pour lui (ses prérequis) n'est pas posé non plus.
      for (const x of aPoser.splice(avant)) p.prevus.delete(x.m.mod_id);
      sauter(m.nom, motifNote ?? 'pas préparé (arrêté ou annulé)');
      echoues.set(e.mod_id, m.nom);
      continue;
    }
    if (e.etat === 'a_obtenir') aObtenu = true;
  }
  if (suivi.arret) return arreteAvantPose();
  /** Les mods qui ne seront pas posés (pas reçus, retirés pour un conflit) : ceux qui en ont REQUIS sont sautés aussi. */
  const pasRecus = new Set<number>();
  // 5. Après la préparation chez Firehouse, le plan du pack relu (avec le MÊME preset) : un pack changé (accord à
  // redonner : sa révision de BASE a changé), ou un conflit nouveau (seconde question). Une relecture impossible : le
  // plan accepté fait foi (sauf un jeton refusé, dit).
  if (aObtenu) {
    fen.maj(`📦 ${etiquette}`, 'Firehouse revérifie le pack…');
    let refus: string | null = null;
    // Besoin 97 : un plan commun est relu COMMUN, avec les mêmes mods gardés.
    const relu = await (deux ? api.modsPcPackPlan(id, domaine, packId, profil, preset, deux.avec, deux.garder.length ? [...deux.garder] : null) : api.modsPcPackPlan(id, domaine, packId, profil, preset)).catch((x) => {
      if (jetonRefuse(x)) throw x;
      // Revue contrat : un REFUS (le preset n'est plus proposé — 400 `pack_invalide` —, le pack refusé) n'est jamais
      // avalé : comme un pack changé, rien n'est posé et l'accord est à redonner. Une panne (réseau…) : le plan fait foi.
      if (estErreurCoeur(x) && (x.sorte === 'refus' || x.sorte === 'conflit')) refus = motifDuRefus(x);
      return null;
    });
    if (refus !== null) return packChange(refus);
    if (relu && !acceptees.has(revisionBase(relu))) return packChange();
    // Besoin 97 : le pack complété a changé (ou n'est plus réuni), ou un conflit NOUVEAU entre les deux packs : rien
    // n'est téléchargé, la personne relance pour choisir.
    if (relu && deux && (relu.avec?.pack_id !== deux.avec || relu.avec?.pack_revision !== plan.avec?.pack_revision)) return packChange();
    if (relu?.conflits?.length) return { bilan: null, dire: { titre: titreFin, texte: TEXTE_CONFLIT_NOUVEAU } };
    const c = relu ? conflitsNouveaux(plan, relu) : [];
    if (c.length) {
      if (!(await confirmer(`⚠ ${nomPack} : un conflit est apparu`, { message: texteConflitsNouveaux(c), libelleValider: '⬇ Continuer sans eux' }))) return { bilan: null, dire: null };
      for (const x of c) {
        const modId = plan.elements.find((e) => e.index === x.index)?.mod_id;
        const i = aPoser.findIndex((a) => a.m.mod_id === modId);
        if (i >= 0) aPoser.splice(i, 1);
        // Revue lancement : retiré, il ne sera pas posé ; ceux qui en ont besoin (requis) sont sautés aussi.
        if (typeof modId === 'number') pasRecus.add(modId);
        sauter(x.nom, x.motif);
      }
    }
  }
  // Les outils posés seuls (`{sorte: "outil"}`) : une mise à jour seulement si la case de l'accord est cochée.
  const outilsSeuls = ordre.filter((e) => e.sorte === 'outil' && e.cle).map((e) => plan.outils.find((o) => o.cle === e.cle)).filter((o): o is OutilModPc => !!o);
  const maj = majOutils ? outilsSeuls.filter((o) => o.etat === 'mise_a_jour').map((o) => o.cle) : [];
  let outilsAFaire = outilsSeuls.filter((o) => o.etat === 'a_poser' || maj.includes(o.cle));
  const NOM_OUTILS = 'les outils du pack';
  // 6. TOUTES les archives sur le PC avant de tenir le jeu (rien n'est écrit dans le jeu).
  const aTelecharger = (outilsAFaire.length ? 1 : 0) + aPoser.length;
  let k = 0;
  if (outilsAFaire.length) {
    if (suivi.arret) return arreteAvantPose();
    etape('Téléchargement', ++k, aTelecharger, NOM_OUTILS);
    try {
      await p.progres!(
        'Téléchargement des outils du pack (ne ferme pas Frogtend)',
        (s) => api.modsPcPackOutilsTelecharger(id, domaine, outilsAFaire.map((o) => o.cle), outilsAFaire.map(accordOutil), maj, s, profil),
        { etape: 'telechargement', total: outilsAFaire.reduce((s, o) => s + (o.taille || 0), 0) },
      );
    } catch (x) {
      if (jetonRefuse(x)) throw x;
      for (const o of outilsAFaire) sauter(nomOutilAffiche(o.cle, o.nom), motifDuRefus(x));
      outilsAFaire = [];
    }
  }
  const telecharges: APoser[] = [];
  for (const x of aPoser) {
    if (suivi.arret) return arreteAvantPose();
    etape('Téléchargement', ++k, aTelecharger, x.m.nom);
    // Un prérequis REQUIS (préparé pour lui) qui n'est pas arrivé : celui-ci ne se posera pas. MS3a : un facultatif coché
    // mais pas reçu ne fait jamais sauter le mod (un preset se pose sans lui).
    const manque = x.r.plan.prerequis.find((y) => !y.facultatif && pasRecus.has(y.mod_id));
    if (manque) {
      sauter(x.m.nom, `il a besoin ${deCiter(nomPrerequis(p.noms.get(manque.mod_id), REPLI_INCONNU))}, qui n’a pas pu être téléchargé`);
      pasRecus.add(x.m.mod_id);
      continue;
    }
    motifNote = null;
    let ok = false;
    try {
      ok = await telecharger(p, x);
    } catch (e) {
      if (jetonRefuse(e)) throw e;
      motifNote = motifDuRefus(e);
    }
    if (ok) telecharges.push(x);
    else {
      sauter(x.m.nom, motifNote ?? 'pas téléchargé');
      pasRecus.add(x.m.mod_id);
    }
  }
  if (suivi.arret) return arreteAvantPose();
  if (!telecharges.length && !outilsAFaire.length) return { bilan, dire: { titre: titreFin, texte: texteBilanPack(bilan, auCanape(), plan.gestionnaire) } };
  // 7. La pose : UNE occupation du jeu et UN abri des parties pour tout le pack (la personne choisit si l'abri échoue).
  fen.maj(`📦 ${etiquette}`, 'Tes parties sont mises à l’abri avant la pose…');
  const j = tele.jeux[id];
  const debut = await avecAbriAvant(id, 'avant_mod', () => api.modsPcPackDebut(id, profil, risque, domaine).then(() => true), { jeuPc: aDesEmplacements(j?.plateforme) });
  if (debut === undefined) return { bilan: null, dire: null };
  // Revue lancement : « Annuler » pendant l'abri des parties : le jeu est rendu, rien n'est posé.
  if (suivi.arret) {
    await api.modsPcPackFin(id, profil).catch(() => false);
    return arreteAvantPose();
  }
  p.packTenu = true;
  const aPoserIci = (outilsAFaire.length ? 1 : 0) + telecharges.length;
  k = 0;
  /** Les mods qui ne sont pas posés : ceux qui en ont REQUIS ne se posent jamais sans eux (revue lancement). */
  const pasPoses = new Set(pasRecus);
  /** Un jeton refusé pendant la pose : dit APRÈS le bilan de ce qui est déjà posé. */
  let refusJeton: unknown = undefined;
  try {
    if (suivi.arret) bilan.arrete = true;
    else if (outilsAFaire.length) {
      etape('Installation', ++k, aPoserIci, NOM_OUTILS);
      try {
        const r = await p.progres!(
          'Installation des outils du pack (ne ferme pas Frogtend)',
          (s) => api.modsPcPackOutils(id, domaine, outilsAFaire.map((o) => o.cle), outilsAFaire.map(accordOutil), maj, s, profil),
          { etape: 'pose', total: 0 },
        );
        // Seb, 08/12 : un trainer dans un jeu à anti-triche est refusé par le cœur — dit dans le bilan, jamais tu.
        const refuses = new Map(r.refuses.map((x) => [x.cle, x.motif]));
        for (const o of outilsAFaire) {
          const nom = nomOutilAffiche(o.cle, o.nom);
          const motif = refuses.get(o.cle);
          if (motif) sauter(nom, motif);
          else (r.poses.includes(o.cle) ? bilan.poses : bilan.deja).push(nom);
        }
      } catch (x) {
        if (jetonRefuse(x)) throw x;
        // Les outils d'abord ; un échec est dit, les mods continuent (chacun pose aussi les outils qu'il exige).
        for (const o of outilsAFaire) sauter(nomOutilAffiche(o.cle, o.nom), motifDuRefus(x));
      }
    }
    for (const x of telecharges) {
      // MS3c : « Annuler » s'arrête entre deux mods ; le bilan dit ce qui est posé et comment le retirer.
      if (suivi.arret) {
        bilan.arrete = true;
        break;
      }
      etape('Installation', ++k, aPoserIci, x.m.nom);
      // Un prérequis REQUIS qui n'a pas pu être posé : celui-ci ne se pose jamais sans lui (un facultatif, si).
      const manque = x.r.plan.prerequis.find((y) => !y.facultatif && pasPoses.has(y.mod_id));
      if (manque) {
        sauter(x.m.nom, `il a besoin ${deCiter(nomPrerequis(p.noms.get(manque.mod_id), REPLI_INCONNU))}, qui n’a pas pu être installé`);
        pasPoses.add(x.m.mod_id);
        continue;
      }
      motifNote = null;
      try {
        if (await poser(p, x)) bilan.poses.push(x.m.nom);
        else {
          sauter(x.m.nom, motifNote ?? 'pas installé (arrêté)');
          pasPoses.add(x.m.mod_id);
        }
      } catch (e) {
        if (jetonRefuse(e)) {
          // Le reste n'est pas posé ; le bilan de ce qui l'est déjà est montré avant le refus.
          refusJeton = e;
          break;
        }
        sauter(x.m.nom, motifDuRefus(e));
        pasPoses.add(x.m.mod_id);
      }
    }
  } finally {
    // Le jeu est rendu, quoi qu'il arrive.
    p.packTenu = false;
    await api.modsPcPackFin(id, profil).catch(() => false);
  }
  // 8. Le bilan : la seule fenêtre de fin.
  bilan.aActiver = p.gestesPoses ?? [];
  if (refusJeton !== undefined) {
    // Rien de posé : le refus seul ; sinon le bilan de ce qui est posé, puis le refus.
    if (!bilan.poses.length) throw refusJeton;
    return { bilan: null, dire: { titre: titreFin, texte: texteBilanPack(bilan, auCanape(), plan.gestionnaire) }, erreur: refusJeton };
  }
  return { bilan, dire: { titre: titreFin, texte: texteBilanPack(bilan, auCanape(), plan.gestionnaire) } };
}

/** La phase d'un pack en cours, dite dans le titre de la fenêtre de progression. */
export type PhasePack = 'Préparation' | 'Téléchargement' | 'Installation';

/** MS3c : le titre de la fenêtre de progression (« 📦 Téléchargement : 3 sur 10 — SkyUI » : la phase, où on en est). */
export function titreProgres(phase: PhasePack, i: number, n: number, nom: string): string {
  return n > 0 && i > 0 ? `📦 ${phase} : ${i} sur ${n} — ${nom}` : `📦 ${phase}`;
}
