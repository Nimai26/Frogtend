// 📦 M4a (04/12) : « Installer ce pack » (contrat 1.64). Seb : « je dis je veux ce pack et hop, c'est prêt », et ne dire
// oui que quand ça coûte. Le parcours (le cœur revérifie chaque étape) :
//  1. le risque (tout jeu PC) : anti-triche connu = une ligne dans l'accord unique (Seb, 08/12) ; jeu de boutique en
//     ligne ou inconnu = la question d'avant ;
//  2. le plan du pack (calculé par Firehouse pour la version de ce PC, de la MÊME révision que le pack) → UN accord qui
//     dit tout : prêts, à préparer, à choisir une fois, déjà là, sautés avec leur motif, ajoutés d'office, outils (ceux
//     déjà posés sont GARDÉS ; une seule case « mettre aussi à jour les outils »), avertissements réunis, gestes à la
//     main, version différente, totaux — et la copie du jeu, décidée DANS cet accord (trois boutons : copier puis tout
//     installer, tout installer sans copie, annuler) ; un pack qui n'a rien à installer ici : dit, rien de plus ;
//  3. TOUT est préparé avant de rien poser, avec le parcours d'un mod seul (`installNexus.ts`) : préparation chez
//     Firehouse, plan, choix d'un installateur (repris du pack quand ils y sont ; sinon faits une fois et ENREGISTRÉS dans
//     le pack), outils. Ce qui arrête un élément est NOTÉ (jamais une fenêtre par élément) : il est sauté avec sa vraie
//     raison, jamais le pack ; un élément dont un prérequis du pack n'a pas pu être préparé est sauté aussi. Un
//     prérequis qui est aussi un élément du pack passe avant celui qui le demande ; chaque mod est posé une fois ;
//  4. un SECOND accord seulement si un plan prêt apporte un outil pas annoncé, ou si le plan du pack relu après la
//     préparation montre un conflit NOUVEAU ; un pack changé chez Firehouse (autre révision) : arrêt, à relancer ;
//  5. TOUTES les archives (mods et outils seuls) téléchargées sur le PC, rien n'est écrit dans le jeu ;
//  6. la pose en UNE occupation du jeu et UN abri des parties (`mods_pc_pack_debut` … `mods_pc_pack_fin`, rendu quoi qu'il
//     arrive) : les outils seuls d'abord, puis les mods dans l'ordre ; un élément qui échoue est sauté, les autres
//     continuent ;
//  7. UNE fenêtre à la fin : le bilan (installés, déjà là, sautés avec leur raison, gestes à faire à la main).
// Jamais une boîte native ; tout se fait aussi à la manette (au canapé).
import { api, estErreurCoeur, taille, type ElementPlanPackPc, type ModInstalle, type OutilModPc, type PlanPackPc } from '$lib/api';
import { choisir, confirmer, fermerToast, informer, toast, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { aDesEmplacements } from '$lib/parties/parties';
import { auCanape } from '$lib/taodbox/canape';
import { accordModSteam } from './cheatengine';
import { copieAProposer, proposerCopieAvantMod } from './copieAvantMod';
import { poser, preparer, telecharger, type APoser, type ModAParcourir, type Parcours } from './installNexus';
import { accordOutil, deCiter, ideesDites, nomOutilAffiche, nomPrerequis, REPLI_ELEMENT_PACK, REPLI_INCONNU } from './modsNexus';
import { ligneGardeDeCote } from './modsPc';
import { avecProgres } from './progres.svelte';
import { compatDouteuses, conflitsNouveaux, elementsSautes, ordreDePose, texteAccordPack, texteBilanPack, texteConflitsNouveaux, texteRienAInstaller, type BilanPack } from './packs';

/** Le pack a changé chez Firehouse pendant l'installation (une autre révision) : l'accord est à redonner. */
export const TEXTE_PACK_CHANGE = 'Le pack a changé chez Firehouse pendant l’installation : relance-la pour revoir ce qui sera posé. Rien n’a été téléchargé sur ton PC.';
/** La case de l'accord unique quand des outils déjà posés ont une nouvelle version. */
export const CASE_MAJ_OUTILS = 'Mettre aussi à jour les outils déjà posés';

// MS1 : un mod sans nom n'est jamais dit par son numéro.
const nomElement = (e: ElementPlanPackPc) => e.nom?.trim() || (e.mod_id ? REPLI_ELEMENT_PACK : (e.cle ?? 'élément'));
const jetonRefuse = (e: unknown) => estErreurCoeur(e) && e.sorte === 'jeton_refuse';

/** Ce que la personne a décidé dans l'accord unique. */
interface Accord {
  copie: 'copier' | 'sans_copie' | null;
  majOutils: boolean;
}

/** L'accord unique : trois boutons (copier puis tout installer / tout installer sans copie / annuler — un jeu de
 * boutique ou une copie déjà décidée : « tout installer » seul), et la case des mises à jour d'outils s'il y en a.
 * `antiTriche` : la phrase d'un jeu à anti-triche, dite dans l'accord (`null` : aucune). `null` : annulé. */
async function demanderAccord(id: number, plan: PlanPackPc, boutique: string | null, antiTriche: string | null): Promise<Accord | null> {
  const copie = await copieAProposer(id);
  const misesAJour = plan.outils.some((o) => o.etat === 'mise_a_jour');
  let majOutils = false;
  const message = texteAccordPack(plan, ligneGardeDeCote(boutique), auCanape(), antiTriche);
  const options: { valeur: 'copier' | 'sans_copie' | 'tout'; libelle: string; detail?: string; premier?: boolean }[] =
    copie === false
      ? [{ valeur: 'tout', libelle: '⬇ Tout installer', premier: true }]
      : [
          { valeur: 'copier', libelle: `⬇ Copier le jeu puis tout installer${copie !== null ? ` (${taille(copie)})` : ''}`, detail: 'Conseillé : un mod peut abîmer le jeu.', premier: true },
          { valeur: 'sans_copie', libelle: '⬇ Tout installer sans copie', detail: 'Si un mod abîme le jeu, il faudra le réinstaller.' },
        ];
  const c = await choisir(`📦 Installer « ${plan.pack.nom} » ?`, options, message, misesAJour ? { case: { libelle: CASE_MAJ_OUTILS, coche: false, changer: (v) => (majOutils = v) } } : {});
  if (c === null) return null;
  return { copie: c === 'tout' ? null : c, majOutils };
}

/** 📦 Installe un pack (accord unique d'abord). Rend le bilan, ou `null` (rien d'installé : annulé, refusé, rien à faire). */
export async function installerPack(id: number, domaine: string, packId: string): Promise<BilanPack | null> {
  const j = tele.jeux[id];
  if (!j) return null;
  const boutique = j.installation?.boutique?.source ?? null;
  const profil = etat.profilOuvert?.id ?? null;
  try {
    // 1. Tout jeu PC : le risque D'ABORD (un refus : rien n'est lu). Un anti-triche connu (Seb, 08/12) : permis, sa
    // ligne dite dans l'accord unique ; un jeu de boutique en ligne ou inconnu : la question d'avant.
    // Le savoir du domaine du pack : l'écran dit ce que la pose dira.
    const a = await accordModSteam(id, !!boutique, domaine);
    if (a === null) return null;
    const risque = a.accepte;
    // 2. Le plan du pack (Firehouse peut mettre un moment à le calculer).
    const attente = toastProgres('📦 Firehouse prépare le plan du pack…');
    let plan: PlanPackPc;
    try {
      plan = await api.modsPcPackPlan(id, domaine, packId, profil);
    } finally {
      fermerToast(attente);
    }
    if (!plan.installable) {
      await informer(`📦 ${plan.pack.nom}`, texteRienAInstaller(plan));
      return null;
    }
    const accord = await demanderAccord(id, plan, boutique, a.ligne);
    if (!accord) return null;
    // La copie du jeu, décidée dans l'accord (aucune question de plus).
    if (!(await proposerCopieAvantMod(id, accord.copie ?? undefined))) return null;
    return await installerPackAccepte(id, domaine, packId, plan, profil, risque, accord.majOutils);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return null;
  }
}

/** La suite, une fois l'accord unique donné : préparer, télécharger, puis poser en une occupation et un abri, puis le
 * bilan. */
async function installerPackAccepte(
  id: number,
  domaine: string,
  packId: string,
  plan: PlanPackPc,
  profil: string | null,
  risque: boolean,
  majOutils: boolean,
): Promise<BilanPack | null> {
  const nomPack = plan.pack.nom;
  const installes: ModInstalle[] = await api.modsInstalles(id).catch(() => []);
  // Les révisions du pack que la personne a acceptées : celle du PLAN, et celles que Frogtend crée lui-même en gardant
  // des choix dans le pack (jamais une révision d'un autre).
  let revision = plan.pack_revision;
  const acceptees = new Set([plan.pack_revision]);
  let packChange = false;
  let choixNonGardesDits = false;
  /** Ce qui a arrêté l'élément en cours (noté par le parcours, jamais une fenêtre). */
  let motifNote: string | null = null;
  const bilan: BilanPack = { poses: [], deja: plan.elements.filter((e) => e.deja_pose).map(nomElement), sautes: elementsSautes(plan), aActiver: [] };
  const sauter = (nom: string, motif: string) => bilan.sautes.push({ nom, motif });
  const outilsAPoser = plan.outils.filter((o) => o.etat === 'a_poser');
  const p: Parcours = {
    id,
    domaine,
    profil,
    risque,
    // Les mods ajoutés d'office, annoncés dans l'accord unique avec leur fichier : pas de nouvel accord pour eux.
    annonces: new Map(plan.prerequis_ajoutes.map((x) => [x.mod_id, x.fichier?.file_id ?? null] as [number, number | null])),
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
    // Les choix faits une fois pour un élément du pack : gardés dans le pack (un pack qui n'est pas à moi : pour cette fois).
    surChoix: async (m: ModAParcourir, choix: string[]) => {
      const e = plan.elements.find((x) => x.sorte === 'mod' && x.mod_id === m.mod_id);
      if (!e) return true;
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
        packChange = true;
        return false;
      } catch (x) {
        if (jetonRefuse(x)) throw x;
        toast(`Les choix ${deCiter(m.nom)} n’ont pas pu être gardés dans le pack (${motifDuRefus(x)}) : ils servent pour cette installation.`, 'alerte');
        return true;
      }
    },
  };
  // 3. Tout préparer, dans l'ordre de pose (rien n'est téléchargé sur le PC avant que tout soit prêt).
  const ordre = ordreDePose(plan);
  const aPoser: APoser[] = [];
  /** Les mods du pack qui n'ont pas pu être préparés (ceux qui en ont besoin sont sautés aussi). */
  const echoues = new Map<number, string>();
  let aObtenu = false;
  for (const e of ordre.filter((x) => x.sorte === 'mod')) {
    if (e.mod_id === null || e.file_id_retenu === null) continue;
    // Chaque mod une seule fois (un prérequis déjà préparé, ou déjà posé).
    if (p.poses.has(e.mod_id) || p.prevus.has(e.mod_id)) continue;
    const m: ModAParcourir = { mod_id: e.mod_id, nom: nomElement(e), fichier: { file_id: e.file_id_retenu, nom: nomElement(e), version: null, taille: e.taille_octets }, choix: e.choix };
    // Un prérequis du pack qui n'a pas pu être préparé : celui-ci est sauté (aucune nouvelle question).
    const manque = e.prerequis.find((x) => echoues.has(x));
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
    if (packChange) {
      await informer(`📦 ${nomPack}`, TEXTE_PACK_CHANGE);
      return null;
    }
    if (!ok) {
      // Ce qui avait été préparé pour lui (ses prérequis) n'est pas posé non plus.
      for (const x of aPoser.splice(avant)) p.prevus.delete(x.m.mod_id);
      sauter(m.nom, motifNote ?? 'pas préparé (arrêté ou annulé)');
      echoues.set(e.mod_id, m.nom);
      continue;
    }
    if (e.etat === 'a_obtenir') aObtenu = true;
  }
  // 4. Après la préparation chez Firehouse, le plan du pack relu : un pack changé (accord à redonner), ou un conflit
  // nouveau (seconde question). Une relecture impossible : le plan accepté fait foi (sauf un jeton refusé, dit).
  if (aObtenu) {
    const relu = await api.modsPcPackPlan(id, domaine, packId, profil).catch((x) => {
      if (jetonRefuse(x)) throw x;
      return null;
    });
    if (relu && !acceptees.has(relu.pack_revision)) {
      await informer(`📦 ${nomPack}`, TEXTE_PACK_CHANGE);
      return null;
    }
    const c = relu ? conflitsNouveaux(plan, relu) : [];
    if (c.length) {
      if (!(await confirmer(`⚠ ${nomPack} : un conflit est apparu`, { message: texteConflitsNouveaux(c), libelleValider: '⬇ Continuer sans eux' }))) return null;
      for (const x of c) {
        const modId = plan.elements.find((e) => e.index === x.index)?.mod_id;
        const i = aPoser.findIndex((a) => a.m.mod_id === modId);
        if (i >= 0) aPoser.splice(i, 1);
        sauter(x.nom, x.motif);
      }
    }
  }
  // Les outils posés seuls (`{sorte: "outil"}`) : une mise à jour seulement si la case de l'accord est cochée.
  const outilsSeuls = ordre.filter((e) => e.sorte === 'outil' && e.cle).map((e) => plan.outils.find((o) => o.cle === e.cle)).filter((o): o is OutilModPc => !!o);
  const maj = majOutils ? outilsSeuls.filter((o) => o.etat === 'mise_a_jour').map((o) => o.cle) : [];
  let outilsAFaire = outilsSeuls.filter((o) => o.etat === 'a_poser' || maj.includes(o.cle));
  // 5. TOUTES les archives sur le PC avant de tenir le jeu (rien n'est écrit dans le jeu).
  if (outilsAFaire.length) {
    try {
      await avecProgres(
        'Téléchargement des outils du pack (ne ferme pas Frogtend)',
        false,
        (suivi) => api.modsPcPackOutilsTelecharger(id, domaine, outilsAFaire.map((o) => o.cle), outilsAFaire.map(accordOutil), maj, suivi, profil),
        { etape: 'telechargement', total: outilsAFaire.reduce((s, o) => s + (o.taille || 0), 0) },
      );
    } catch (x) {
      if (jetonRefuse(x)) throw x;
      for (const o of outilsAFaire) sauter(nomOutilAffiche(o.cle, o.nom), motifDuRefus(x));
      outilsAFaire = [];
    }
  }
  const telecharges: APoser[] = [];
  const pasRecus = new Set<number>();
  for (const x of aPoser) {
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
  if (!telecharges.length && !outilsAFaire.length) {
    await informer(`📦 « ${nomPack} »`, texteBilanPack(bilan, auCanape(), plan.gestionnaire));
    return bilan;
  }
  // 6. La pose : UNE occupation du jeu et UN abri des parties pour tout le pack (la personne choisit si l'abri échoue).
  const j = tele.jeux[id];
  const debut = await avecAbriAvant(id, 'avant_mod', () => api.modsPcPackDebut(id, profil, risque, domaine).then(() => true), { jeuPc: aDesEmplacements(j?.plateforme) });
  if (debut === undefined) return null;
  p.packTenu = true;
  try {
    if (outilsAFaire.length) {
      try {
        const r = await avecProgres(
          'Installation des outils du pack (ne ferme pas Frogtend)',
          false,
          (suivi) => api.modsPcPackOutils(id, domaine, outilsAFaire.map((o) => o.cle), outilsAFaire.map(accordOutil), maj, suivi, profil),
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
      motifNote = null;
      try {
        if (await poser(p, x)) bilan.poses.push(x.m.nom);
        else sauter(x.m.nom, motifNote ?? 'pas installé (arrêté)');
      } catch (e) {
        if (jetonRefuse(e)) throw e;
        sauter(x.m.nom, motifDuRefus(e));
      }
    }
  } finally {
    // Le jeu est rendu, quoi qu'il arrive.
    p.packTenu = false;
    await api.modsPcPackFin(id, profil).catch(() => false);
  }
  // 7. Le bilan : la seule fenêtre de fin.
  bilan.aActiver = p.gestesPoses ?? [];
  await informer(`📦 « ${nomPack} »`, texteBilanPack(bilan, auCanape(), plan.gestionnaire));
  return bilan;
}
