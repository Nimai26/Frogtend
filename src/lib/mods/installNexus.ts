// 🧩 M2c (04/12) : installer un mod de N'IMPORTE QUEL jeu PC servi par Firehouse (contrat 1.62), de l'accord à la
// pose. Le parcours (le cœur revérifie chaque étape) :
//  1. le risque (tout jeu PC) : anti-triche connu = une ligne dans l'accord (Seb, 08/12) ; jeu de boutique en ligne ou
//     inconnu = la question d'avant ;
//  2. l'accord chiffré UNIQUE (le mod, ses prérequis ajoutés d'office, le savoir préparé par l'IA, les parties) ;
//  3. la copie du jeu proposée (hors boutique) ;
//  4. TOUT est préparé avant de rien poser : pour le mod et chacun de ses prérequis (récursivement), préparation chez
//     Firehouse → plan (choix de l'installateur dans la fenêtre maison) → compatibilité. Un plan qui ne se pose pas
//     arrête tout AVANT le moindre téléchargement sur le PC ;
//  5. puis la pose, prérequis d'abord (abri des parties avant chacune) ;
//  6. un nouvel accord SEULEMENT si un plan ajoute un prérequis non annoncé (ou un autre fichier que celui annoncé), ou
//     si le plan a changé chez Firehouse depuis l'accord et que ce qui sera posé est différent.
// Tout le parcours reste sous le profil de l'accord (un autre profil ouvert entre-temps : le cœur refuse). Jamais une
// boîte native ; tout se fait aussi à la manette (au canapé).
// M3a (contrat 1.63, lot 1) : un plan peut exiger des OUTILS (REFramework) et écrire un réglage (`ini_cle`). Les outils
// reconnus dans la fiche sont dans l'accord du mod ; un plan qui apporte du NOUVEAU (un outil pas annoncé, ses
// avertissements, des gestes à la main) le dit AVANT tout téléchargement sur le PC ; une mise à jour d'outil est
// proposée, jamais imposée. Ce qui est accepté (`cle@revision`) est revérifié par le cœur, qui pose outils puis mod en
// UNE occupation du jeu et UN abri des parties.
// M3b (contrat 1.63, lot 2) : un jeu confié à Fluffy Mod Manager — Fluffy (installé pour tout le PC) et le DÉPÔT de
// l'archive intacte ; les gestes à la main (lus dès le plan « a_obtenir ») sont dits dans l'accord unique, et le mod est
// « ✋ posé, à activer » après la pose. Un installateur à options sous Fluffy est refusé (avant tout téléchargement).
import { api, estErreurCoeur, taille, type CompatibiliteModPc, type FichierModPc, type PlanModPc, type PlanPretModPc, type PrerequisAttenduModPc, type PreparationModPc } from '$lib/api';
import { accord, choisir, choisirFomod, confirmer, fermerToast, informer, toast, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { auCanape } from '$lib/taodbox/canape';
import { etapesDeFirehouse, type ReponseRappel } from '$lib/dialogues/fomod';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { aDesEmplacements } from '$lib/parties/parties';
import { accordModSteam } from './cheatengine';
import { proposerCopieAvantMod } from './copieAvantMod';
import { ligneGardeFichiers, ligneParties } from './modsPc';
import {
  accordCourtNexus,
  lireLanceur,
  accordOutil,
  bilanPose,
  gestesApresPose,
  IDEE_PRESET,
  ideesDites,
  ideeConstruction,
  citer,
  deCiter,
  estRepli,
  nomOutilAffiche,
  nomPrerequis,
  REPLI_INCONNU,
  repliDansLeParcours,
  texteAccordOutils,
  texteAvertissementCompat,
  texteBlocagePrerequis,
  texteEchecPrerequis,
  texteMiseAJourOutil,
} from './modsNexus';
import { avecProgres, type DepartProgres } from './progres.svelte';

/** Ce que le parcours retient d'un mod à l'autre (le mod, puis ses prérequis). M4a : aussi celui d'un PACK
 * (`installPack.ts`), avec ses options. */
export interface Parcours {
  id: number;
  domaine: string;
  /** Le profil de l'accord : chaque appel au cœur le redit (un autre profil : refusé). */
  profil: string | null;
  /** Le risque accepté (anti-triche connu dit dans l'accord, ou jeu de boutique en ligne ou inconnu). */
  risque: boolean;
  /** Les prérequis annoncés dans un accord, avec le fichier annoncé (pas de nouvel accord pour eux). */
  annonces: Map<number, number | null>;
  /** Les mods posés par Frogtend dans ce jeu (au départ, et ceux posés pendant ce parcours). */
  poses: Set<number>;
  /** Les mods déjà préparés dans ce parcours (posés ensuite, dans l'ordre). */
  prevus: Set<number>;
  /** Les mods en cours de préparation (un prérequis qui en demanderait un en cours : refusé, jamais une boucle). */
  enCours: Set<number>;
  /** Les noms connus (fiches lues). */
  noms: Map<number, string>;
  /** M3a : les outils déjà dits à la personne (accord du mod, puis accords complémentaires). */
  outilsAnnonces: Set<string>;
  /** M3a : les mises à jour d'outil déjà décidées dans ce parcours (`true` : mettre à jour ; `false` : garder). */
  majDecidees: Map<string, boolean>;
  /** M3a : les IDÉES d'avertissement déjà dites (jamais deux fois la même). */
  ideesDites: Set<string>;
  /** M3b : les gestes à la main déjà dits (accord du mod) : jamais redemandés. */
  gestesDits: Set<string>;
  /** M3b : `frogtend` ou `fluffy` (le savoir du jeu). */
  gestionnaire: string;
  /** M4a : les choix d'un installateur faits dans la fenêtre (un élément de pack : enregistrés dans le pack). `false` :
   * on s'arrête là (le pack a changé). */
  surChoix?: (m: ModAParcourir, choix: string[]) => Promise<boolean>;
  /** M4a : la pose d'un PACK — le jeu tenu et les parties à l'abri une fois pour tout le pack (`mods_pc_pack_debut`) ;
   * le bilan est dit à la fin du pack (pas un message par mod). */
  pack?: boolean;
  /** M4a : les mods posés qui attendent un geste à la main (dits dans le bilan du pack). */
  gestesPoses?: { nom: string; gestes: string[] }[];
  /** M4a : les mods dont la compatibilité douteuse a été dite dans l'accord unique du pack (pas redemandée). */
  compatDites?: Set<number>;
  /** M4a : ce qui arrête un mod est NOTÉ (pas une fenêtre) : le bilan du pack le dit, avec la vraie raison. */
  noter?: (nom: string, motif: string) => void;
  /** M4a : la pose d'un pack tient le jeu en ce moment (`pack: true` passé au cœur). */
  packTenu?: boolean;
  /** M4a : la case « mettre aussi à jour les outils » de l'accord unique (par défaut : garder ceux déjà posés). */
  majOutils?: boolean;
  /** MS3a (contrat 1.70 § 2.3) : les prérequis FACULTATIFS que la personne n'a pas cochés : jamais préparés ni posés (le
   * plan reste valable sans eux). Un facultatif jamais annoncé est sauté aussi. */
  facultatifsNon?: Set<number>;
  /** MS3a : les prérequis facultatifs COCHÉS dans l'accord (les seuls facultatifs jamais posés). */
  facultatifsOui?: Set<number>;
  /** MS3c : la progression d'un travail (préparation, téléchargement, pose) montrée par le PACK, dans sa fenêtre unique ;
   * absente : un message de progression par travail (un mod seul). */
  progres?: <T>(message: string, travail: (suivi: number) => Promise<T>, depart: DepartProgres) => Promise<T>;
}

/** MS3c : la progression d'un travail du parcours — dans la fenêtre du pack, sinon son propre message. */
function suivre<T>(p: Parcours, message: string, travail: (suivi: number) => Promise<T>, depart: DepartProgres): Promise<T> {
  return p.progres ? p.progres(message, travail, depart) : avecProgres(message, false, travail, depart);
}

/** M3a : les outils acceptés pour un plan (`cle@revision`) et les mises à jour acceptées (clés), passés au cœur. */
export interface OutilsAcceptes {
  acceptes: string[];
  maj: string[];
}

/** Un mod à parcourir : son numéro, son nom, son fichier (le principal le plus récent, ou celui du plan). M4a : `choix`,
 * les choix d'installation déjà enregistrés (un élément de pack) : repris sans fenêtre quand Firehouse les accepte. */
export interface ModAParcourir {
  mod_id: number;
  nom: string;
  fichier: FichierModPc;
  choix?: string[] | null;
}

/** Le plan prêt et les choix qui y mènent (TOUS, cumulés ; `null` : pas d'installateur à choix). */
interface PlanChoisi {
  plan: PlanPretModPc;
  choix: string[] | null;
  ids: string[];
}

/** Un mod préparé, prêt à poser (dans l'ordre : prérequis d'abord). */
export interface APoser {
  m: ModAParcourir;
  r: PlanChoisi;
  avertissement: boolean;
  outils: OutilsAcceptes;
  /** M4a : l'archive est déjà sur le PC (téléchargée, plan relu) : la pose ne la redemande pas. */
  telecharge?: boolean;
}

/** M3a : ce qu'un plan prêt apporte de NOUVEAU (outil pas encore annoncé, avertissements, gestes à la main) est dit
 * AVANT tout téléchargement sur le PC ; une mise à jour d'outil est proposée (jamais imposée : « Garder » laisse celui
 * déjà posé). `null` : la personne a refusé — rien n'est téléchargé. */
export async function accepterOutils(p: Parcours, nom: string, plan: PlanPretModPc): Promise<OutilsAcceptes | null> {
  const texte = texteAccordOutils(nom, plan, p.outilsAnnonces, auCanape(), p.ideesDites, p.gestesDits);
  if (texte && !(await confirmer(`🧰 Avant d’installer ${citer(nom)}`, { message: texte, libelleValider: '⬇ Continuer' }))) return null;
  const outils = plan.outils ?? [];
  for (const o of outils) p.outilsAnnonces.add(o.cle);
  if (texte) for (const i of ideesDites(outils, plan.avertissements ?? [])) p.ideesDites.add(i);
  if (texte && plan.preset) p.ideesDites.add(IDEE_PRESET);
  // Lot 1.77 : l'outil lancé pendant la pose, dit une fois pour tout le parcours (un pack ne le redemande pas).
  if (texte && plan.construction) p.ideesDites.add(ideeConstruction(plan.construction));
  if (texte) for (const g of plan.a_la_main ?? []) p.gestesDits.add(g);
  const maj: string[] = [];
  for (const o of outils.filter((x) => x.etat === 'mise_a_jour')) {
    let oui = p.majDecidees.get(o.cle);
    // M4a : dans un pack, une seule décision (la case de l'accord) : jamais une question par outil.
    if (oui === undefined && p.pack) {
      oui = p.majOutils === true;
      p.majDecidees.set(o.cle, oui);
    }
    if (oui === undefined) {
      const c = await choisir<'maj' | 'garder'>(
        `🧰 Mettre à jour « ${nomOutilAffiche(o.cle, o.nom)} » ?`,
        [
          { valeur: 'maj', libelle: '⬇ Mettre à jour avec ce mod' },
          { valeur: 'garder', libelle: '✋ Garder celle déjà posée' },
        ],
        texteMiseAJourOutil(o),
      );
      // Fermer la question = « Garder » (jamais l'annulation de toute l'installation).
      oui = c === 'maj';
      p.majDecidees.set(o.cle, oui);
    }
    if (oui) maj.push(o.cle);
  }
  const acceptes = outils.filter((o) => o.etat === 'a_poser' || (o.etat === 'mise_a_jour' && maj.includes(o.cle))).map(accordOutil);
  return { acceptes, maj };
}

const ids = (etapes: { choix: { id: string }[] }[]) => etapes.flatMap((e) => e.choix.map((c) => c.id));

/** M3b : un mod à options dans un jeu confié à Fluffy. */
export const TEXTE_OPTIONS_FLUFFY = 'Ce mod propose des options d’installation : les mods de ce jeu passent par Fluffy Mod Manager, et Frogtend ne sait pas encore lui confier un mod à options. Rien n’est installé.';

/** Un plan arrêté, dit à la personne. M2d : celui d'un PRÉREQUIS (`parent` : le mod qui le demande) qui ne se pose
 * pas seul (`a_obtenir`, `refuse`, `a_la_main`) est dit au nom du mod qui le demande — rien n'a été téléchargé sur le
 * PC ni posé (l'aperçu d'un `a_obtenir` n'est jamais lu). */
async function direArret(p: Parcours, m: ModAParcourir, message: string, cause: string | undefined, parent: string | undefined) {
  const bloque = parent ? texteBlocagePrerequis(m.nom, cause, message) : null;
  await dire(p, parent ?? m.nom, bloque ?? message);
}

/** Ce qu'on dit au nom d'un mod (un arrêt, un refus) : une fenêtre maison ; M4a : dans un pack, noté (le bilan de fin
 * le dit, avec la vraie raison — jamais une fenêtre par élément). */
async function dire(p: Parcours, nom: string, message: string) {
  if (p.noter) p.noter(nom, message);
  else await informer(`🧩 ${nom}`, message);
}

/** Le plan d'un fichier, avec les choix de l'installateur faits dans la fenêtre maison (rappel à Firehouse avec TOUS les
 * choix, jamais avec une révision). `null` : arrêté (dit à la personne) ou annulé. Rien coché du tout : rien n'est
 * installé (dit). `parent` : le mod qui demande celui-ci (un prérequis). */
async function planAvecChoix(p: Parcours, m: ModAParcourir, parent?: string): Promise<PlanChoisi | null> {
  const premier = await api.modsPcPlan(p.id, p.domaine, m.mod_id, m.fichier.file_id, null, [], null, p.profil);
  if (premier.etat === 'pret') return { plan: premier, choix: null, ids: [] };
  if (premier.etat !== 'a_choisir') {
    if (premier.etat === 'arret') await direArret(p, m, premier.message, premier.cause, parent);
    else await dire(p, m.nom, 'Firehouse a répondu d’une façon inattendue : rien n’est installé.');
    return null;
  }
  // M3b : sous Fluffy, un installateur à options ne se choisit pas (Firehouse le refuse déjà : refus prudent ici aussi,
  // avant tout téléchargement sur le PC).
  if (p.gestionnaire === 'fluffy') {
    await dire(p, m.nom, TEXTE_OPTIONS_FLUFFY);
    return null;
  }
  let recus = ids(premier.fomod.etapes);
  // M4a : des choix déjà enregistrés (un élément de pack) : envoyés étape par étape (seulement ceux que Firehouse a
  // proposés jusqu'ici) ; acceptés jusqu'au plan prêt : pas de fenêtre. Sinon (étapes nouvelles sans choix enregistré,
  // choix refusés) : la fenêtre des choix, comme d'habitude.
  if (m.choix?.length) {
    for (let tour = 0; tour < 10; tour++) {
      const connus = m.choix.filter((c) => recus.includes(c));
      if (!connus.length) break;
      const q = await api.modsPcPlan(p.id, p.domaine, m.mod_id, m.fichier.file_id, connus, recus, null, p.profil);
      if (q.etat === 'pret') return { plan: q, choix: connus, ids: recus };
      if (q.etat !== 'a_choisir') break;
      const nouveaux = ids(q.fomod.etapes).filter((x) => !recus.includes(x));
      if (!nouveaux.length) break;
      recus = [...recus, ...nouveaux];
    }
    recus = ids(premier.fomod.etapes);
  }
  let pret: PlanPretModPc | null = null;
  let arret: { message: string; cause?: string } | null = null;
  const rappel = async (choix: string[]): Promise<ReponseRappel> => {
    // Rien coché : la fenêtre l'a dit (« rien ne sera installé ») ; rien n'est demandé à Firehouse.
    if (!choix.length) return { sorte: 'fini' };
    const q = await api.modsPcPlan(p.id, p.domaine, m.mod_id, m.fichier.file_id, choix, recus, null, p.profil);
    if (q.etat === 'a_choisir') {
      recus = [...new Set([...recus, ...ids(q.fomod.etapes)])];
      return { sorte: 'etapes', etapes: etapesDeFirehouse(q.fomod.etapes) };
    }
    if (q.etat === 'choix_invalide') return { sorte: 'refus', detail: `Ces choix ne vont pas ensemble : ${q.detail}.` };
    if (q.etat === 'pret') pret = q;
    else arret = q.etat === 'arret' ? { message: q.message, cause: q.cause } : { message: 'Firehouse a répondu d’une façon inattendue : rien n’est installé.' };
    return { sorte: 'fini' };
  };
  const choix = await choisirFomod(`🧩 Comment installer ${citer(m.nom)} ?`, {
    message: 'Ce mod propose des options : choisis celles que tu veux (⭐ conseillé). Rien n’est encore téléchargé sur ton PC.',
    etapes: etapesDeFirehouse(premier.fomod.etapes),
    rappel,
  });
  if (choix === null) {
    p.noter?.(m.nom, 'pas installé : tu as fermé la fenêtre des choix');
    return null;
  }
  if (!choix.length) {
    if (p.noter) p.noter(m.nom, 'pas installé : rien n’était coché dans ses choix');
    else toast(`🧩 Rien n’est coché pour ${citer(m.nom)} : rien n’est installé.`);
    return null;
  }
  if (arret) {
    const a: { message: string; cause?: string } = arret;
    await direArret(p, m, a.message, a.cause, parent);
    return null;
  }
  if (!pret) return null;
  // M4a : un élément de pack — les choix faits une fois sont gardés dans le pack (ou dits gardés pour cette fois).
  if (p.surChoix && !(await p.surChoix(m, choix))) return null;
  return { plan: pret, choix, ids: recus };
}

/** Une compatibilité douteuse (`false`, pas certaine : la certaine est arrêtée par le cœur) : l'avertissement à accepter.
 * Rend `true` si on continue. */
async function accepterCompat(nom: string, c: CompatibiliteModPc | null): Promise<boolean> {
  if (c?.compatible !== false) return true;
  return confirmer('⚠ Sans doute pas avec ta version', { message: texteAvertissementCompat(nom, c), libelleValider: 'Installer quand même', danger: true });
}

/** PRÉPARE un mod et (avant lui) ses prérequis, sans rien poser : la liste `aPoser` reçoit chacun dans l'ordre de pose.
 * `false` : arrêté (dit) ou annulé — rien n'a été téléchargé sur le PC. `parent` : le mod qui demande celui-ci. */
export async function preparer(p: Parcours, m: ModAParcourir, aPoser: APoser[], parent?: string): Promise<boolean> {
  p.enCours.add(m.mod_id);
  try {
    // Préparation chez Firehouse (rien sur le PC), avec sa progression.
    try {
      await suivre(p, `Préparation ${deCiter(m.nom)} chez Firehouse`, (suivi) => api.modsPcObtenir(p.id, p.domaine, m.mod_id, m.fichier.file_id, suivi, p.profil), {
        etape: 'obtention',
        total: m.fichier.taille ?? 0,
      });
    } catch (e) {
      // M2d : un PRÉREQUIS que Firehouse n'a pas pu préparer est dit au nom du mod qui le demande.
      if (!parent) throw e;
      await dire(p, parent, texteEchecPrerequis(m.nom, motifDuRefus(e)));
      return false;
    }
    const r = await planAvecChoix(p, m, parent);
    if (!r) return false;
    const avertissement = r.plan.compatibilite?.compatible === false;
    // M4a : une compatibilité douteuse déjà dite dans l'accord unique d'un pack n'est pas redemandée.
    if (!p.compatDites?.has(m.mod_id) && !(await accepterCompat(m.nom, r.plan.compatibilite))) {
      p.noter?.(m.nom, 'pas installé : sans doute pas compatible avec ta version (tu as dit non)');
      return false;
    }
    // M3a : les outils du plan (et ce qu'il apporte de nouveau), dits avant tout téléchargement sur le PC.
    const outils = await accepterOutils(p, m.nom, r.plan);
    if (!outils) {
      p.noter?.(m.nom, 'pas installé : tu n’as pas accepté l’outil qu’il demande');
      return false;
    }
    for (const x of r.plan.prerequis) {
      if (p.poses.has(x.mod_id) || p.prevus.has(x.mod_id)) continue;
      // MS3a : un facultatif non coché (ou jamais proposé) : le plan reste valable sans lui, il est sauté.
      if (x.facultatif && (p.facultatifsNon?.has(x.mod_id) || !p.facultatifsOui?.has(x.mod_id))) continue;
      if (p.enCours.has(x.mod_id)) {
        await dire(p, m.nom, 'Ce mod et un de ses outils se demandent l’un l’autre : Frogtend ne sait pas les poser. Rien n’est installé.');
        return false;
      }
      // Le fichier imposé par le plan, sinon le principal le plus récent.
      const prep = await api.modsPcPreparer(p.id, p.domaine, x.mod_id, x.file_id, p.profil);
      for (const y of prep.prerequis) if (y.nom && !p.noms.has(y.mod_id)) p.noms.set(y.mod_id, y.nom);
      for (const y of prep.prerequis_attendus ?? []) if (y.mod_id !== null && y.nom?.trim() && !p.noms.has(y.mod_id)) p.noms.set(y.mod_id, y.nom);
      // Le nom : de la fiche du mod, sinon des listes affichées, sinon de Firehouse (route 2), sinon une tournure sans
      // guillemets (MS1 : jamais son numéro).
      const nom = await nomDuPrerequis(p, x.mod_id);
      // MS3a : un prérequis que son plan refuse (lu AVANT tout oui pour lui) : dit au nom du mod qui le demande ; rien
      // n'est préparé pour le prérequis ni posé (le mod qui le demande, lui, est déjà préparé chez Firehouse plus haut,
      // mais rien n'est posé sur le PC). Le plan du mod (1.70) a déjà refusé tout requis qu'il savait refusé.
      if (prep.refus) {
        await dire(p, m.nom, [texteBlocagePrerequis(nom, 'refuse', prep.refus), prep.refus].filter(Boolean).join('\n\n'));
        return false;
      }
      const annonce = p.annonces.get(x.mod_id);
      // Jamais annoncé, ou annoncé avec un autre fichier : un nouvel accord, chiffré.
      if (annonce === undefined || (annonce !== null && annonce !== prep.fichier.file_id)) {
        const t = typeof prep.fichier.taille === 'number' && prep.fichier.taille > 0 ? taille(prep.fichier.taille) : 'taille inconnue';
        const oui = await confirmer(`🧩 ${citer(m.nom)} a besoin ${deCiter(nom)}`, {
          message: `Firehouse dit qu’il faut aussi ${citer(nom)} (${t}), posé avant lui. L’ajouter ? Rien n’est encore téléchargé sur ton PC.`,
          libelleValider: '⬇ Ajouter et continuer',
        });
        if (!oui) {
          p.noter?.(m.nom, estRepli(nom) ? 'pas installé : tu n’as pas accepté un autre mod dont il a besoin' : `pas installé : tu n’as pas accepté « ${nom} », dont il a besoin`);
          return false;
        }
        p.annonces.set(x.mod_id, prep.fichier.file_id);
      }
      // Sans nom, il devient « le mod dont « X » a besoin » pour la suite du parcours.
      if (!(await preparer(p, { mod_id: x.mod_id, nom: estRepli(nom) ? repliDansLeParcours(m.nom) : nom, fichier: prep.fichier }, aPoser, m.nom))) return false;
    }
    aPoser.push({ m, r, avertissement, outils });
    p.prevus.add(m.mod_id);
    return true;
  } finally {
    p.enCours.delete(m.mod_id);
  }
}

/** MS1 : les noms lus chez Firehouse (route 2), par profil, jeu de Nexus et mod (jamais le nom reçu pour un autre
 * profil) ; `null` : Firehouse ne le connaît pas (ou le cache à ce profil). Une erreur n'est pas gardée (réessayée la
 * fois suivante). */
const nomsLus = new Map<string, string | null>();

/** MS1 : le nom d'un mod que ni la fiche ni les listes n'ont nommé, demandé à Firehouse (route 2 du contrat 1.54) ;
 * `null` : inconnu, caché à ce profil, ou Firehouse injoignable (réseau, 5xx, 429 : un repli muet). Un jeton refusé ou
 * un profil changé arrête le parcours (l'erreur remonte). Sans profil connu, rien n'est gardé. */
export async function nomParFirehouse(id: number, domaine: string, modId: number, profil: string | null): Promise<string | null> {
  const cle = profil === null ? null : `${profil}|${domaine}|${modId}`;
  if (cle !== null && nomsLus.has(cle)) return nomsLus.get(cle) ?? null;
  try {
    const n = (await api.modsPcNomMod(id, domaine, modId, profil))?.trim() || null;
    if (cle !== null) nomsLus.set(cle, n);
    return n;
  } catch (e) {
    if (estErreurCoeur(e) && (e.sorte === 'jeton_refuse' || e.sorte === 'perimee')) throw e;
    return null;
  }
}

/** Au-delà de ce délai, la lecture des noms avant l'accord se montre (« Frogtend prépare l'accord… »). */
export const ATTENTE_VISIBLE_MS = 400;

/** MS1 : nomme les prérequis sans nom avant l'accord (`trouver` : listes affichées, puis Firehouse) ; une lecture qui
 * dépasse `ATTENTE_VISIBLE_MS` montre une attente, retirée à la fin. */
export async function nommerPrerequis(prerequis: { mod_id: number; nom: string }[], trouver: (modId: number) => string | null | undefined | Promise<string | null>) {
  const sansNom = prerequis.filter((y) => !y.nom?.trim());
  if (!sansNom.length) return;
  let attente: number | null = null;
  const minuterie = setTimeout(() => (attente = toastProgres('🧩 Frogtend prépare l’accord…')), ATTENTE_VISIBLE_MS);
  try {
    for (const x of sansNom) {
      const n = (await trouver(x.mod_id))?.trim();
      if (n) x.nom = n;
    }
  } finally {
    clearTimeout(minuterie);
    if (attente !== null) fermerToast(attente);
  }
}

/** MS3a : nomme les prérequis attendus sans nom (contrat 1.70), comme ceux de la fiche ; une entrée sans numéro de mod
 * garde sa tournure de repli. */
export async function nommerAttendus(attendus: PrerequisAttenduModPc[], trouver: (modId: number) => string | null | undefined | Promise<string | null>) {
  const relais = attendus.filter((x) => x.mod_id !== null && !x.nom?.trim()).map((x) => ({ mod_id: x.mod_id as number, nom: '', x }));
  await nommerPrerequis(relais, trouver);
  for (const r of relais) if (r.nom.trim()) r.x.nom = r.nom;
}

/** MS3a : ce que l'accord annonce au parcours. Avec les prérequis attendus (contrat 1.70) : les REQUIS posables et les
 * facultatifs COCHÉS (`coches`) sont annoncés (pas de nouvelle question pour eux) — sauf ceux dont Firehouse ne dit pas
 * le fichier (`file_id` nul : leur taille n'a pas été dite, la question chiffrée reviendra) ; les facultatifs non
 * cochés, refusés ou pas vérifiés ne seront jamais posés. Sans eux (Firehouse plus ancien) : les prérequis de la fiche,
 * comme avant. */
export function annoncesDeLAccord(prep: PreparationModPc, coches: (number | null)[]): Pick<Parcours, 'annonces' | 'facultatifsNon' | 'facultatifsOui'> {
  const attendus = prep.prerequis_attendus;
  if (!attendus) {
    return { annonces: new Map(prep.prerequis.filter((x) => !x.deja_pose).map((x) => [x.mod_id, x.fichier?.file_id ?? null])), facultatifsNon: new Set(), facultatifsOui: new Set() };
  }
  const annonces = new Map<number, number | null>();
  const facultatifsNon = new Set<number>();
  const facultatifsOui = new Set<number>();
  for (const x of attendus) {
    if (x.mod_id === null || x.deja_pose) continue;
    const pose = x.etat === 'posable' && (x.besoin !== 'facultatif' || coches.includes(x.mod_id));
    if (x.besoin === 'facultatif') (pose ? facultatifsOui : facultatifsNon).add(x.mod_id);
    if (pose && typeof x.file_id === 'number') annonces.set(x.mod_id, x.file_id);
  }
  return { annonces, facultatifsNon, facultatifsOui };
}

/** Pour les tests : oublie les noms lus. */
export function oublierNomsLus() {
  nomsLus.clear();
}

/** MS1 : le nom d'un prérequis — les noms connus du parcours, sinon Firehouse, sinon une tournure de repli ; un nom
 * trouvé est retenu pour la suite du parcours. */
async function nomDuPrerequis(p: Pick<Parcours, 'id' | 'domaine' | 'profil' | 'noms'>, modId: number): Promise<string> {
  const connu = p.noms.get(modId)?.trim();
  if (connu) return connu;
  const n = await nomParFirehouse(p.id, p.domaine, modId, p.profil);
  if (n) p.noms.set(modId, n);
  return nomPrerequis(n, REPLI_INCONNU);
}

/** Un plan changé depuis l'accord (409) : `true` si on continue avec lui — `x` porte alors ce plan, ses outils et son
 * avertissement (sinon dit, et arrêt). Nouvel accord seulement si ce qui sera posé diffère ; une compatibilité devenue
 * douteuse : redemandée. */
async function changerPlan(p: Parcours, x: APoser, n: PlanModPc): Promise<boolean> {
  const m = x.m;
  if (n.etat !== 'pret') {
    await dire(p, m.nom, n.etat === 'arret' ? n.message : 'Le mod a changé chez Firehouse : relance son installation pour revoir tes choix.');
    return false;
  }
  // MS3a : un facultatif non choisi ne compte pas (le plan reste valable sans lui).
  if (n.prerequis.some((y) => !y.facultatif && !p.poses.has(y.mod_id) && !p.prevus.has(y.mod_id))) {
    await dire(p, m.nom, 'Le mod a changé chez Firehouse et demande maintenant un autre outil : relance son installation.');
    return false;
  }
  if (n.signature !== x.r.plan.signature) {
    const oui = await confirmer('🔁 Le mod a changé chez Firehouse', {
      message: `Ce qui sera posé pour ${citer(m.nom)} a changé depuis ton accord. Continuer avec la nouvelle version de Firehouse ?`,
      libelleValider: '⬇ Continuer',
    });
    if (!oui) {
      p.noter?.(m.nom, 'pas installé : il a changé chez Firehouse depuis ton accord');
      return false;
    }
  }
  if (n.compatibilite?.compatible === false && !x.avertissement) {
    if (!(await accepterCompat(m.nom, n.compatibilite))) {
      p.noter?.(m.nom, 'pas installé : sans doute pas compatible avec ta version (tu as dit non)');
      return false;
    }
    x.avertissement = true;
  }
  // M3a : les outils du nouveau plan (seul ce qui n'a pas encore été dit est redemandé).
  const o = await accepterOutils(p, m.nom, n);
  if (!o) {
    p.noter?.(m.nom, 'pas installé : tu n’as pas accepté l’outil qu’il demande');
    return false;
  }
  x.outils = o;
  x.r = { ...x.r, plan: n };
  return true;
}

/** TÉLÉCHARGE l'archive d'un mod préparé sur le PC (reprise si elle y est déjà, vérifiée) et relit le plan accepté ; rien
 * n'est écrit dans le jeu. Un plan changé : relu (`changerPlan`). M4a : un pack télécharge TOUTES ses archives avant de
 * tenir le jeu. `true` : l'archive est là, `x` porte le plan accepté. */
export async function telecharger(p: Parcours, x: APoser): Promise<boolean> {
  const { m } = x;
  for (let essai = 0; essai < 3; essai++) {
    const t = await suivre(
      p,
      `Téléchargement ${deCiter(m.nom)} (ne ferme pas Frogtend)`,
      (suivi) =>
        api.modsPcTelecharger(
          p.id,
          p.domaine,
          {
            modId: m.mod_id,
            fileId: m.fichier.file_id,
            choix: x.r.choix,
            idsRecus: x.r.ids,
            revisionPlan: x.r.plan.revision_plan,
            profil: p.profil,
            outilsAcceptes: x.outils.acceptes,
            outilsMaj: x.outils.maj,
            pack: p.packTenu,
          },
          suivi,
        ),
      { etape: 'telechargement', total: m.fichier.taille ?? 0 },
    );
    if (t.etat === 'plan_change') {
      if (!(await changerPlan(p, x, t.plan))) return false;
      continue;
    }
    x.telecharge = true;
    return true;
  }
  await dire(p, m.nom, 'Le mod change sans cesse chez Firehouse : réessaie plus tard.');
  return false;
}

/** POSE un mod préparé : l'archive d'abord téléchargée sur le PC (rien n'est écrit dans le jeu ; déjà là pour un pack),
 * PUIS l'abri des parties et la pose (le choix « continuer sans abri », valable une minute, vient donc juste avant la
 * pose, jamais avant un long téléchargement). Un plan changé depuis l'accord : relu (`changerPlan`). `true` : posé. */
export async function poser(p: Parcours, x: APoser): Promise<boolean> {
  const { m } = x;
  for (let essai = 0; essai < 3; essai++) {
    // 1. L'archive sur le PC, le plan relu (un pack l'a déjà fait avant de tenir le jeu).
    if (!x.telecharge && !(await telecharger(p, x))) return false;
    // 2. L'abri des parties, puis la pose (l'archive déjà là n'est pas retéléchargée). M4a : dans un pack, le jeu est
    // déjà tenu et ses parties déjà à l'abri (une fois pour tout le pack).
    const pose = () =>
      suivre(
        p,
        `Installation ${deCiter(m.nom)} (ne ferme pas Frogtend)`,
        (suivi) =>
          api.modsPcPoser(
            p.id,
            p.domaine,
            {
              modId: m.mod_id,
              fileId: m.fichier.file_id,
              modNom: m.nom,
              fichier: m.fichier.nom,
              choix: x.r.choix,
              idsRecus: x.r.ids,
              revisionPlan: x.r.plan.revision_plan,
              avertissementAccepte: x.avertissement,
              risqueAccepte: p.risque,
              profil: p.profil,
              outilsAcceptes: x.outils.acceptes,
              outilsMaj: x.outils.maj,
              pack: p.packTenu,
            },
            suivi,
          ),
        { etape: 'pose', total: 0 },
      );
    const res = p.pack ? await pose() : await avecAbriAvant(p.id, 'avant_mod', pose, { jeuPc: aDesEmplacements(tele.jeux[p.id]?.plateforme) });
    if (res === undefined) return false;
    const plan = x.r.plan;
    if (res.etat === 'pose') {
      p.poses.add(m.mod_id);
      // M4a : dans un pack, le bilan est dit à la fin (les gestes à la main y sont réunis).
      // ZR1-f1 : les avertissements `apres_pose` sont répétés ici, avec les gestes (un plan qui n'a que cet
      // avertissement : « posé, à activer » aussi).
      const gestes = gestesApresPose(plan);
      if (p.pack) {
        // Lot 1.77 : une construction qui n'a pas abouti est dite avec les gestes, dans le bilan du pack.
        const tous = res.construction ? [res.construction, ...gestes] : gestes;
        if (tous.length) p.gestesPoses?.push({ nom: m.nom, gestes: tous });
        return true;
      }
      // M3a : un geste à la main restant : « posé, à activer », jamais « installé et actif » — dit dans une fenêtre
      // maison qui se ferme avec A à la manette (au canapé comme au bureau).
      const confie = p.gestionnaire === 'fluffy';
      // Lot 1.77 : la construction par l'outil n'a pas abouti — dit dans une fenêtre maison (A la ferme au canapé).
      if (res.construction) {
        await informer(`✋ ${citer(m.nom)} posé, à activer`, [res.construction, ...gestes].join('\n\n'));
        return true;
      }
      if (gestes.length) await informer(`✋ ${citer(m.nom)} posé, à activer`, bilanPose(m.nom, res.bilan, plan.compatibilite, gestes, auCanape(), confie));
      else toast(bilanPose(m.nom, res.bilan, plan.compatibilite, [], false, confie));
      return true;
    }
    if (!(await changerPlan(p, x, res.plan))) return false;
    // Le plan a changé : son archive est relue au tour suivant.
    x.telecharge = false;
  }
  await dire(p, m.nom, 'Le mod change sans cesse chez Firehouse : réessaie plus tard.');
  return false;
}

/** ⬇ Installe un mod de la liste « Tous les mods » (accord chiffré d'abord). `compatibilite` : le verdict de la liste,
 * dit dans l'accord s'il est douteux. `nomsConnus` : les noms des mods des listes affichées (un prérequis sans fiche
 * est dit par son nom). `fileId` (contrat 1.79 partie D, « ⬆ Prendre la nouvelle version » d'un mod gardé par
 * Firehouse) : le fichier imposé (sinon le principal le plus récent). `true` : posé. */
export async function installerModNexus(
  id: number,
  domaine: string,
  mod: { mod_id: number; nom: string; compatibilite?: CompatibiliteModPc | null },
  nomsConnus: Map<number, string> = new Map(),
  fileId: number | null = null,
): Promise<boolean> {
  const j = tele.jeux[id];
  if (!j) return false;
  const boutique = j.installation?.boutique?.source ?? null;
  // Lot LO : le lanceur de la boutique, lu tout de suite (sans l'attendre), pour la ligne ℹ de l'accord.
  const pLanceur = lireLanceur(id, boutique);
  const profil = etat.profilOuvert?.id ?? null;
  const posesIci: string[] = [];
  try {
    // MS3a : la préparation D'ABORD — elle ne fait que lire (le plan compris : rien n'est préparé chez Firehouse). Un mod
    // que son plan refuse (ou un prérequis requis refusé) : dit dans une fenêtre à un seul « OK », sans aucun accord.
    const prep = await api.modsPcPreparer(id, domaine, mod.mod_id, fileId, profil);
    if (prep.refus) {
      await informer(`🧩 ${mod.nom}`, prep.refus);
      return false;
    }
    // Tout jeu PC : le risque (un refus, sans rien préparer). Un anti-triche connu (Seb, 08/12) : permis, sa ligne dite
    // dans l'accord ; un jeu de boutique en ligne ou inconnu : la question d'avant.
    // Le savoir du domaine qui sera posé : l'écran dit ce que la pose dira.
    const a = await accordModSteam(id, !!boutique, domaine);
    if (a === null) return false;
    const risque = a.accepte;
    // MS1 : un prérequis que la fiche (ou le plan) ne nomme pas : le nom des listes affichées, sinon celui de Firehouse
    // (route 2) — l'accord ne dit jamais « mod 42731 ».
    const trouver = (m: number) => nomsConnus.get(m)?.trim() || nomParFirehouse(id, domaine, m, profil);
    await nommerPrerequis(prep.prerequis, trouver);
    await nommerAttendus(prep.prerequis_attendus ?? [], trouver);
    const douteux = mod.compatibilite && !mod.compatibilite.en_cours && mod.compatibilite.compatible === false ? `⚠ ${texteAvertissementCompat(mod.nom, mod.compatibilite)}` : '';
    // MS3a : l'accord COURT, dans sa fenêtre maison (cases des facultatifs décochées, « Voir le détail »).
    const garde = { fichiers: ligneGardeFichiers(boutique), parties: ligneParties(boutique, prep.touche_parties ?? null, prep.touche_parties_motif ?? null) };
    // Lot LO (Seb, 15/12) : le lanceur de la boutique du jeu, lu dès le début (`pLanceur`), attendu ici.
    const lanceur = await pLanceur;
    const court = accordCourtNexus(mod.nom, prep, garde, auCanape(), a.ligne, douteux, lanceur);
    // Seb (30/12) : un jeu dont on ne sait rien — une ligne discrète, jamais une alerte (le focus reste sur le oui).
    if (a.note) court.lignes.push(a.note);
    // Des alertes (anti-triche, gestes, précautions…) : le focus d'office va sur « Annuler », jamais sur le oui.
    const coches = await accord<number | null>(`🧩 Installer « ${mod.nom} » ?`, { ...court, libelleValider: '⬇ Télécharger et installer', focusAnnuler: court.alertes.length > 0 });
    if (coches === null) return false;
    if (!(await proposerCopieAvantMod(id))) return false;
    const installes = await api.modsInstalles(id).catch(() => []);
    const p: Parcours = {
      id,
      domaine,
      profil,
      risque,
      ...annoncesDeLAccord(prep, coches),
      poses: new Set([
        ...prep.prerequis.filter((x) => x.deja_pose).map((x) => x.mod_id),
        ...(prep.prerequis_attendus ?? []).filter((x) => x.deja_pose && x.mod_id !== null).map((x) => x.mod_id as number),
        ...installes.filter((x) => x.etat === 'installe' && x.domaine === domaine && typeof x.mod_id === 'number').map((x) => x.mod_id as number),
      ]),
      prevus: new Set(),
      enCours: new Set(),
      noms: new Map([
        ...nomsConnus,
        ...prep.prerequis.filter((x) => x.nom?.trim()).map((x) => [x.mod_id, x.nom] as [number, string]),
        ...(prep.prerequis_attendus ?? []).filter((x) => x.mod_id !== null && x.nom?.trim()).map((x) => [x.mod_id as number, x.nom as string] as [number, string]),
      ]),
      // M3a : les outils déjà dits dans l'accord du mod (ceux à poser, et ceux déjà là).
      outilsAnnonces: new Set((prep.outils ?? []).filter((o) => o.etat !== 'mise_a_jour').map((o) => o.cle)),
      majDecidees: new Map(),
      // M3c : la ligne du preset, dite dans ce premier accord, n'est jamais redite.
      ideesDites: new Set([...ideesDites((prep.outils ?? []).filter((o) => o.etat === 'a_poser'), prep.avertissements ?? []), ...(prep.preset ? [IDEE_PRESET] : [])]),
      // M3b : les gestes dits dans l'accord du mod (lus dès le plan « a_obtenir »).
      gestesDits: new Set(prep.a_la_main ?? []),
      gestionnaire: prep.gestionnaire ?? 'frogtend',
    };
    // 1. Tout préparer (rien n'est téléchargé sur le PC avant que TOUT soit prêt) ; 2. tout poser, prérequis d'abord.
    const aPoser: APoser[] = [];
    if (!(await preparer(p, { mod_id: mod.mod_id, nom: mod.nom, fichier: prep.fichier }, aPoser))) return false;
    for (const x of aPoser) {
      if (!(await poser(p, x))) {
        if (posesIci.length) await informer(`🧩 ${mod.nom}`, `Déjà posé${posesIci.length > 1 ? 's' : ''} pendant cette installation : ${posesIci.map(citer).join(', ')}. Le reste n’est pas installé ; tu peux le retirer depuis « 🧩 Installés ».`);
        return false;
      }
      posesIci.push(x.m.nom);
    }
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    if (posesIci.length) toast(`Déjà posé${posesIci.length > 1 ? 's' : ''} : ${posesIci.map(citer).join(', ')} ; le reste n’est pas installé.`, 'alerte');
    return false;
  }
}
