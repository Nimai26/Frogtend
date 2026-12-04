// 📦 M4a (04/12) : « Installer ce pack » (contrat 1.64). Seb : « je dis je veux ce pack et hop, c'est prêt », et ne dire
// oui que quand ça coûte. Le parcours (le cœur revérifie chaque étape) :
//  1. le risque d'un jeu de boutique en ligne (anti-triche : refus) ;
//  2. le plan du pack (calculé par Firehouse pour la version de ce PC) → UN accord qui dit tout : prêts, à préparer, à
//     choisir une fois, déjà là, sautés avec leur motif, ajoutés d'office, outils, avertissements réunis, gestes à la
//     main, version différente, totaux ; un pack qui n'a rien à installer ici : dit, rien de plus ;
//  3. la copie du jeu proposée (hors boutique) ;
//  4. TOUT est préparé avant de rien poser, avec le parcours d'un mod seul (`installNexus.ts`) : préparation chez
//     Firehouse, plan, choix d'un installateur (repris du pack quand ils y sont ; sinon faits une fois et ENREGISTRÉS dans
//     le pack), outils. Un élément qui ne se prépare pas est sauté (dit), jamais le pack. Un prérequis qui est aussi un
//     élément du pack passe avant celui qui le demande (l'élément du pack fait foi) ; chaque mod est posé une fois ;
//  5. un SECOND accord seulement si un plan prêt apporte un outil pas annoncé (le parcours d'un mod le demande déjà), ou
//     si le plan du pack relu après la préparation montre un conflit NOUVEAU ; un pack changé chez Firehouse (autre
//     révision) : arrêt, à relancer (l'accord redemandé) ;
//  6. la pose en UNE occupation du jeu et UN abri des parties (`mods_pc_pack_debut` … `mods_pc_pack_fin`, rendu quoi qu'il
//     arrive) : les outils seuls d'abord, puis les mods dans l'ordre ; un élément qui échoue est sauté (dit dans le
//     bilan), les autres continuent ;
//  7. le bilan : installés, déjà là, sautés avec leur raison, gestes à faire à la main.
// Jamais une boîte native ; tout se fait aussi à la manette (au canapé).
import { api, type ElementPlanPackPc, type ModInstalle, type OutilModPc, type PlanPackPc } from '$lib/api';
import { choisir, confirmer, fermerToast, informer, toast, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { aDesEmplacements } from '$lib/parties/parties';
import { auCanape } from '$lib/taodbox/canape';
import { accordModSteam } from './cheatengine';
import { proposerCopieAvantMod } from './copieAvantMod';
import { poser, preparer, type APoser, type ModAParcourir, type Parcours } from './installNexus';
import { accordOutil, ideesDites, nomOutilAffiche, texteMiseAJourOutil } from './modsNexus';
import { ligneGardeDeCote } from './modsPc';
import { avecProgres } from './progres.svelte';
import { compatDouteuses, conflitsNouveaux, elementsSautes, ordreDePose, texteAccordPack, texteBilanPack, texteConflitsNouveaux, texteRienAInstaller, type BilanPack } from './packs';

/** Le pack a changé chez Firehouse pendant l'installation (une autre révision) : l'accord est à redonner. */
export const TEXTE_PACK_CHANGE = 'Le pack a changé chez Firehouse pendant l’installation : relance-la pour revoir ce qui sera posé. Rien n’a été téléchargé sur ton PC.';

const nomElement = (e: ElementPlanPackPc) => e.nom?.trim() || (e.mod_id ? `mod ${e.mod_id}` : (e.cle ?? 'élément'));

/** 📦 Installe un pack (accord unique d'abord). Rend le bilan, ou `null` (rien d'installé : annulé, refusé, rien à faire). */
export async function installerPack(id: number, domaine: string, packId: string): Promise<BilanPack | null> {
  const j = tele.jeux[id];
  if (!j) return null;
  const boutique = j.installation?.boutique?.source ?? null;
  const profil = etat.profilOuvert?.id ?? null;
  try {
    // 1. Un jeu de boutique : le risque d'un jeu en ligne D'ABORD (un anti-triche connu : refus, rien n'est lu).
    let risque = false;
    if (boutique) {
      const a = await accordModSteam(id);
      if (a === null) return null;
      risque = a;
    }
    // 2. Le plan du pack (Firehouse peut mettre un moment à le calculer).
    const attente = toastProgres('📦 Firehouse prépare le plan du pack…');
    let plan: PlanPackPc;
    try {
      plan = await api.modsPcPackPlan(id, domaine, packId, profil);
    } finally {
      fermerToast(attente);
    }
    const nomPack = plan.pack.nom;
    if (!plan.installable) {
      await informer(`📦 ${nomPack}`, texteRienAInstaller(plan));
      return null;
    }
    if (!(await confirmer(`📦 Installer « ${nomPack} » ?`, { message: texteAccordPack(plan, ligneGardeDeCote(boutique), auCanape()), libelleValider: '⬇ Tout installer' }))) return null;
    // 3. La copie du jeu proposée (hors boutique).
    if (!(await proposerCopieAvantMod(id))) return null;
    return await installerPackAccepte(id, domaine, packId, plan, profil, risque);
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return null;
  }
}

/** La suite, une fois l'accord unique donné : préparer, puis poser en une occupation et un abri, puis le bilan. */
async function installerPackAccepte(id: number, domaine: string, packId: string, plan: PlanPackPc, profil: string | null, risque: boolean): Promise<BilanPack | null> {
  const nomPack = plan.pack.nom;
  const installes: ModInstalle[] = await api.modsInstalles(id).catch(() => []);
  // Les révisions du pack que la personne a acceptées : celle du plan, et celles que Frogtend crée lui-même en gardant
  // des choix dans le pack (jamais une révision d'un autre).
  let revision = plan.pack.revision;
  const acceptees = new Set([plan.pack_revision, plan.pack.revision]);
  let packChange = false;
  let choixNonGardesDits = false;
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
      ...plan.prerequis_ajoutes.map((x) => [x.mod_id, x.nom] as [number, string]),
      ...plan.elements.filter((e) => e.mod_id !== null && e.nom?.trim()).map((e) => [e.mod_id as number, e.nom] as [number, string]),
    ]),
    // Tout ce que l'accord unique a dit : outils, avertissements (chaque idée), gestes à la main.
    outilsAnnonces: new Set(plan.outils.filter((o) => o.etat !== 'mise_a_jour').map((o) => o.cle)),
    majDecidees: new Map(),
    ideesDites: new Set(ideesDites(outilsAPoser, plan.avertissements)),
    gestesDits: new Set(plan.a_la_main),
    gestionnaire: plan.gestionnaire,
    pack: true,
    gestesPoses: [],
    compatDites: new Set(compatDouteuses(plan).map((e) => e.mod_id as number)),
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
          toast(`🧩 Choix de « ${m.nom} » gardés dans le pack : la prochaine fois, plus de question.`);
          return true;
        }
        packChange = true;
        return false;
      } catch (x) {
        toast(`Les choix de « ${m.nom} » n’ont pas pu être gardés dans le pack (${motifDuRefus(x)}) : ils servent pour cette installation.`, 'alerte');
        return true;
      }
    },
  };
  // 4. Tout préparer, dans l'ordre de pose (rien n'est téléchargé sur le PC avant que tout soit prêt).
  const ordre = ordreDePose(plan);
  const aPoser: APoser[] = [];
  let aObtenu = false;
  for (const e of ordre.filter((x) => x.sorte === 'mod')) {
    if (e.mod_id === null || e.file_id_retenu === null) continue;
    // Chaque mod une seule fois (un prérequis déjà préparé, ou déjà posé).
    if (p.poses.has(e.mod_id) || p.prevus.has(e.mod_id)) continue;
    const m: ModAParcourir = { mod_id: e.mod_id, nom: nomElement(e), fichier: { file_id: e.file_id_retenu, nom: nomElement(e), version: null, taille: e.taille_octets }, choix: e.choix };
    const avant = aPoser.length;
    let ok = false;
    let motif = 'pas préparé (arrêté ou annulé)';
    try {
      ok = await preparer(p, m, aPoser);
    } catch (x) {
      motif = motifDuRefus(x);
    }
    if (packChange) {
      await informer(`📦 ${nomPack}`, TEXTE_PACK_CHANGE);
      return null;
    }
    if (!ok) {
      // Ce qui avait été préparé pour lui (ses prérequis) n'est pas posé non plus.
      for (const x of aPoser.splice(avant)) p.prevus.delete(x.m.mod_id);
      sauter(m.nom, motif);
      continue;
    }
    if (e.etat === 'a_obtenir') aObtenu = true;
  }
  // 5. Après la préparation chez Firehouse, le plan du pack relu : un pack changé (accord à redonner), ou un conflit
  // nouveau (seconde question). Une relecture impossible : le plan accepté fait foi.
  if (aObtenu) {
    const relu = await api.modsPcPackPlan(id, domaine, packId, profil).catch(() => null);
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
  // Les outils posés seuls (`{sorte: "outil"}`) : une mise à jour proposée, jamais imposée.
  const outilsSeuls = ordre.filter((e) => e.sorte === 'outil' && e.cle).map((e) => plan.outils.find((o) => o.cle === e.cle)).filter((o): o is OutilModPc => !!o);
  const maj: string[] = [];
  for (const o of outilsSeuls.filter((x) => x.etat === 'mise_a_jour')) {
    const c = await choisir<'maj' | 'garder'>(
      `🧰 Mettre à jour « ${nomOutilAffiche(o.cle, o.nom)} » ?`,
      [
        { valeur: 'maj', libelle: '⬇ Mettre à jour avec ce pack' },
        { valeur: 'garder', libelle: '✋ Garder celle déjà posée' },
      ],
      texteMiseAJourOutil(o),
    );
    if (c === 'maj') maj.push(o.cle);
  }
  const outilsAFaire = outilsSeuls.filter((o) => o.etat === 'a_poser' || maj.includes(o.cle));
  if (!aPoser.length && !outilsAFaire.length) {
    await informer(`📦 ${nomPack}`, texteBilanPack(bilan, auCanape()));
    return bilan;
  }
  // 6. La pose : UNE occupation du jeu et UN abri des parties pour tout le pack (la personne choisit si l'abri échoue).
  const j = tele.jeux[id];
  const debut = await avecAbriAvant(id, 'avant_mod', () => api.modsPcPackDebut(id, profil, risque).then(() => true), { jeuPc: aDesEmplacements(j?.plateforme) });
  if (debut === undefined) return null;
  try {
    if (outilsAFaire.length) {
      try {
        const poses = await avecProgres(
          'Installation des outils du pack (ne ferme pas Frogtend)',
          false,
          (suivi) => api.modsPcPackOutils(id, domaine, outilsAFaire.map((o) => o.cle), outilsAFaire.map(accordOutil), maj, suivi, profil),
          { etape: 'pose', total: 0 },
        );
        for (const o of outilsAFaire) (poses.includes(o.cle) ? bilan.poses : bilan.deja).push(nomOutilAffiche(o.cle, o.nom));
      } catch (x) {
        // Les outils d'abord ; un échec est dit, les mods continuent (chacun pose aussi les outils qu'il exige).
        for (const o of outilsAFaire) sauter(nomOutilAffiche(o.cle, o.nom), motifDuRefus(x));
      }
    }
    for (const x of aPoser) {
      try {
        if (await poser(p, x)) bilan.poses.push(x.m.nom);
        else sauter(x.m.nom, 'pas installé (arrêté)');
      } catch (e) {
        sauter(x.m.nom, motifDuRefus(e));
      }
    }
  } finally {
    // Le jeu est rendu, quoi qu'il arrive.
    await api.modsPcPackFin(id).catch(() => false);
  }
  // 7. Le bilan.
  bilan.aActiver = p.gestesPoses ?? [];
  await informer(`📦 « ${nomPack} »`, texteBilanPack(bilan, auCanape()));
  return bilan;
}
