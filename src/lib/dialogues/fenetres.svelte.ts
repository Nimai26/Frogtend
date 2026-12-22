// Les outils maison (charte § 4) : Confirmer, Demander, Choisir, Informer, Toast — et « Appuie sur une touche », et
// (MS3b) « Saisir » au clavier à la manette.
// Aucune fenêtre native : ces fonctions ouvrent des fenêtres propres à l'application et rendent une promesse.

import { deduireTypeToast, dureeToast, type TypeToast } from './messages';
import { cochesInitiales, type EtapeFomodFenetre, type ReponseRappel } from './fomod';
import { TOUCHE_DEPART } from './clavier';
import type { ListeOptionsLancement, PropositionsLancement, ReglagesConseilles } from '$lib/api';

export interface OptionChoix<T = string> {
  valeur: T;
  libelle: string;
  detail?: string;
  /** SV7 : le focus va d'office sur ce choix (le plus prudent : « Le laisser où il est »), à la souris comme à la manette. */
  premier?: boolean;
  /** MS3c : une vignette (l'aperçu d'un preset), de taille fixe ; introuvable : cachée. `imageAlt` : sa description. */
  image?: string;
  imageAlt?: string;
}

interface Base {
  id: number;
  titre: string;
  message?: string;
}

export type Dialogue =
  | (Base & {
      sorte: 'confirmer';
      libelleValider: string;
      danger: boolean;
      /** Le bouton qui refuse (« Plus tard ») ; absent : « Annuler ». */
      libelleAnnuler?: string;
      /** Le focus va d'office sur le refus (au canapé : un A appuyé par habitude ne vaut jamais un oui). */
      focusAnnuler?: boolean;
      fermer: (r: boolean) => void;
    })
  | (Base & {
      sorte: 'demander';
      valeur: string;
      multiligne: boolean;
      /** Saisie masquée (code PIN, jeton) : rien ne s'affiche en clair. */
      masque: boolean;
      libelleValider: string;
      /** Nombre de caractères au plus (`maxlength`) ; absent : aucune limite. */
      longueurMax?: number;
      fermer: (r: string | null) => void;
    })
  | (Base & {
      /** MS3b : le CLAVIER À LA MANETTE (disposition ABC, `clavier.ts`). Le texte et le curseur vivent ici ; `touche` : la
       * touche qui reçoit Tab (focus en roulement) ; `colonne` : la colonne retenue pour haut / bas. */
      sorte: 'clavier';
      texte: string;
      curseur: number;
      max?: number;
      aide?: string;
      libelleValider: string;
      touche: number;
      colonne: number | null;
      /** Relecture du 18/12 : la grille étendue (« ⇧ Maj » et = . : _ + /), pour une option de lancement. */
      etendu: boolean;
      /** La bascule « ⇧ Maj » est allumée (les lettres tapées en majuscules). */
      majuscules: boolean;
      fermer: (r: string | null) => void;
    })
  | (Base & {
      sorte: 'choisir';
      options: OptionChoix<unknown>[];
      /** SV7 : pas de bouton « Annuler » (un des choix dit déjà « ne rien faire ») ; Échap ferme quand même (`null`). */
      sansAnnuler?: boolean;
      /** M4a : une case au-dessus des choix (« mettre aussi à jour les outils ») ; son état est rendu par `changer`. */
      case?: { libelle: string; coche: boolean; changer: (v: boolean) => void };
      fermer: (r: unknown | null) => void;
    })
  | (Base & {
      sorte: 'cocher';
      options: OptionChoix<unknown>[];
      /** Cochées à l'ouverture (même ordre que `options`). */
      coches: boolean[];
      /** Une ligne qui résume ce qui est coché (le poids total…), recalculée à chaque case. */
      resume?: (valeurs: unknown[]) => string;
      /** Pourquoi ce qui est coché ne peut pas être validé (dit dans la fenêtre, validation impossible), ou `null`. */
      refus?: (valeurs: unknown[]) => string | null;
      libelleValider: string;
      /** « Tout cocher » et « Tout décocher » au-dessus de la liste (une longue liste : les mods d'un onglet…). */
      toutCocher?: boolean;
      fermer: (r: unknown[] | null) => void;
    })
  | (Base & { sorte: 'informer'; fermer: () => void })
  | (Base & {
      /** MS3a : l'accord unique COURT d'un mod — quelques lignes, les alertes (jamais repliées), des éléments (cases
       * `role=checkbox`, décochées par défaut ; ou des lignes sans case), un seul bouton « 📋 Voir le détail »
       * (`aria-expanded`, qui garde le focus) et « Valider » / « Annuler ». Valider n'est jamais grisé : rien coché est
       * un choix valable. Rend les valeurs cochées. */
      sorte: 'accord';
      lignes: string[];
      alertes: string[];
      elements: ElementFenetreAccord[];
      detail: string[];
      /** Le détail est déplié. */
      ouvert: boolean;
      libelleValider: string;
      /** Le focus d'office va sur « Annuler » (des alertes à lire avant de dire oui), sinon sur Valider. */
      focusAnnuler: boolean;
      /** ZR2 : le nom (lu par le lecteur d'écran) du groupe de cases ; d'office « Ce qui peut venir avec ». */
      libelleGroupe: string;
      fermer: (r: unknown[] | null) => void;
    })
  | (Base & {
      /** M2c : les choix d'un installateur de mod. Un groupe par étape (radio ou cases, `role` + `aria-checked`, jamais
       * d'`input` natif), la description toujours visible, ⭐ conseillé ; « Continuer ▸ » rappelle Firehouse avec TOUS
       * les choix : des étapes nouvelles s'ajoutent dessous (le focus va sur leur premier choix), un refus se dit dans
       * la fenêtre (qui reste ouverte), fini la ferme avec les choix. */
      sorte: 'fomod';
      etapes: EtapeFomodFenetre[];
      coches: Record<string, boolean>;
      /** Un rappel à Firehouse est en cours : les boutons sont `aria-disabled` (jamais `disabled` : le focus reste). */
      enRappel: boolean;
      refus: string | null;
      /** Après un rappel : l'option qui prend le focus (la première de la première étape nouvelle). */
      focusSur: string | null;
      rappel: (choix: string[]) => Promise<ReponseRappel>;
      fermer: (r: string[] | null) => void;
    })
  | (Base & {
      /** SV4 : « Comment rejoindre » un serveur — des étapes numérotées, des valeurs EN GRAND (adresse, mot de passe),
       * « Lancer » (focalisé d'office) et « Annuler » ; au bureau, un bouton de copie qui ne ferme pas la fenêtre. */
      sorte: 'rejoindre';
      etapes: EtapeFenetre[];
      libelleValider: string;
      copier?: { libelle: string; action: () => void };
      fermer: (r: boolean) => void;
    })
  | (Base & {
      sorte: 'conflit';
      /** « Sur ce PC », puis « Chez Firehouse » : des lignes déjà mises en mots (jamais un chemin). */
      colonnes: [ColonneConflit, ColonneConflit];
      fermer: (r: ChoixConflit) => void;
    })
  | (Base & {
      sorte: 'cestToi';
      fermer: (r: ReponseCestToi) => void;
    })
  | (Base & {
      sorte: 'touche';
      /** Pourquoi une touche n'est pas possible (`null` : acceptée). */
      verifier: (t: ToucheLue) => string | null;
      fermer: (r: ToucheLue | 'liste' | 'rien' | null) => void;
    })
  | (Base & {
      /** ZR1-d/e (✅ Seb 18/12) : les OPTIONS DE LANCEMENT d'un jeu PC — la liste (valeur, qui l'a posée, date) avec
       * « 🗑 Retirer » par ligne ; en tête, pourquoi elles ne s'appliquent pas ; mode avancé allumé : un champ et
       * « ➕ Ajouter » (erreur dite AVANT l'envoi ; le cœur revalide), l'anti-triche du jeu dit avant (sans bloquer).
       * `retirer` / `ajouter` rendent la liste relue par le cœur ; `refus` : ce qu'il a refusé ; `enCours` : un appel
       * part (boutons `aria-disabled`, jamais `disabled` : le focus reste). Fermée par « Fermer » ou Échap. */
      sorte: 'optionsLancement';
      liste: ListeOptionsLancement;
      antiTriche: string | null;
      canape: boolean;
      refus: string | null;
      enCours: boolean;
      retirer: (valeur: string) => Promise<ListeOptionsLancement>;
      ajouter: (valeur: string) => Promise<ListeOptionsLancement>;
      /** L1 : met le fichier abîmé de côté (gardé) et repart à neuf ; permis à tous. */
      repartir: () => Promise<ListeOptionsLancement>;
      /** ZR1-f1 : les options proposées par Firehouse (`null` : pas lues, Firehouse injoignable) et le titre du jeu (dit
       * dans l'accord). */
      propositions: PropositionsLancement | null;
      titreJeu: string;
      /** ZR1-f1 : l'anti-triche du jeu, dit DANS l'accord des propositions (`null` : rien à dire). */
      antiTricheAccord: string | null;
      /** ZR1-f1 : pose (après le oui) les cochées parmi les montrées ; rend la liste relue. */
      poser: (proposees: string[], choisies: string[]) => Promise<ListeOptionsLancement>;
      /** ZR1-f1 : relit les propositions (après une pose ou un retrait). */
      relirePropositions: () => Promise<PropositionsLancement | null>;
      /** Relecture I3 : Firehouse n'a pas répondu à temps (la section des propositions n'est pas montrée : dit). */
      propositionsInjoignables: boolean;
      fermer: (r: null) => void;
    })
  | (Base & {
      /** ZR2 (contrat 1.76, ✅ Seb 22/12) : les RÉGLAGES CONSEILLÉS d'un jeu PC — par ligne le titre, le pourquoi, les
       * effets (toujours visibles), « ⭐ conseillé » / « au choix », la source en mots et l'état ; « ✅ Appliquer des
       * réglages… » ouvre UN accord à cases ; « ↩ Remettre comme avant » par ligne appliquée (celle d'un autre profil :
       * une question d'abord). `poser` / `retirer` rendent les réglages relus (`undefined` : l'abri des parties a été
       * annulé, rien n'est fait). Fermée par « Fermer » ou Échap ; le focus d'arrivée est sur « Fermer ». */
      sorte: 'reglagesConseilles';
      reglages: ReglagesConseilles | null;
      /** Firehouse n'a pas répondu à temps (dit en une ligne). */
      injoignable: boolean;
      titreJeu: string;
      canape: boolean;
      refus: string | null;
      /** Ce que la dernière pose ou le dernier retrait a fait, en une phrase. */
      info: string | null;
      enCours: boolean;
      /** `proposees` : les réglages montrés avec une case et la révision montrée (le oui porte sur ce contenu). */
      poser: (proposees: [string, number][], choisies: string[]) => Promise<ReglagesConseilles | undefined>;
      retirer: (cleReglage: string) => Promise<ReglagesConseilles | undefined>;
      relire: () => Promise<ReglagesConseilles | null>;
      /** Met de côté le fichier abîmé des réglages appliqués (renommé, jamais effacé). */
      mettreDeCote: () => Promise<ReglagesConseilles | null>;
      fermer: (r: null) => void;
    })
  | (Base & {
      /** Lot C4c-3 : un travail qui bloque (lecture d'un compte GOG), une barre animée et un seul bouton « Annuler ».
       * Elle ne se ferme que par le programme (`fermer`), jamais au clic sur le voile. */
      sorte: 'attente';
      /** « Annuler » a été appuyé (ou `arret()`) : « Arrêt… », la fenêtre attend que le travail s'arrête. */
      enArret: boolean;
      /** L'heure d'ouverture (ms) : « Annuler » est ignoré pendant `GRACE_ATTENTE_MS` (un appui qui a ouvert la fenêtre). */
      ouverteA: number;
      surAnnuler?: () => void;
      /** Le libellé du bouton (« Annuler » par défaut ; « Arrêter d'attendre » pour l'attente d'une boutique). */
      libelleAnnuler?: string;
      /** La phrase pendant l'arrêt (`MESSAGE_ARRET_ATTENTE` par défaut). */
      messageArret?: string;
      fermer: () => void;
    });

/** MS3a : un élément de la fenêtre « accord » : une case (`coche` booléen) ou une ligne sans case (`coche: null`). */
export interface ElementFenetreAccord {
  valeur: unknown;
  libelle: string;
  detail?: string;
  coche: boolean | null;
}

/** Lot C4c-3 : « Annuler » d'une fenêtre d'attente est ignoré pendant ce temps après son ouverture. */
export const GRACE_ATTENTE_MS = 500;

/** La phrase d'une fenêtre d'attente pendant l'arrêt. */
export const MESSAGE_ARRET_ATTENTE = 'Frogtend s’arrête proprement, un instant…';

/** Ce que rend `attente` : la mettre à jour, la passer en « Arrêt… », la fermer. */
export interface Attente {
  /** Change le titre et (ou) la phrase ; pendant l'arrêt, la phrase de l'arrêt reste. */
  maj: (titre?: string, message?: string) => void;
  /** Passe en « Arrêt… » (sans appeler `surAnnuler`). */
  arret: () => void;
  /** Revient à l'état normal (l'arrêt demandé n'a pas pu être transmis) : le bouton redevient utilisable. */
  retablir: () => void;
  fermer: () => void;
  /** « Annuler » a été appuyé (ou `arret()`). */
  enArret: () => boolean;
}

/** Une colonne de la fenêtre de conflit (lot S5). `recente` : le badge « ⭐ la plus récente », seulement quand c'est sûr. */
export interface ColonneConflit {
  titre: string;
  lignes: string[];
  recente: boolean;
}

/** Le choix d'un conflit : garder la partie de ce PC, reprendre celle de Firehouse, ou décider plus tard. */
export type ChoixConflit = 'ici' | 'firehouse' | 'plus_tard';

/** Lot S7 : la réponse à « C'est toi qui as joué ? ». */
export type ReponseCestToi = 'oui' | 'non' | 'plus_tard';

/** Une touche appuyée : sa place (`code`) et ce qu'elle affiche (`key`). */
export interface ToucheLue {
  code: string;
  key: string;
}

export interface Toast {
  id: number;
  message: string;
  type: TypeToast;
  /** Un travail en cours (lot 0.82.3) : l'étape (seule annoncée), les chiffres et le pourcentage ; jamais fermé au
   * clic. */
  progres?: { etape: string; chiffres: string; pourcent: number };
}

let compteur = 0;

/** La pile des fenêtres ouvertes ; seule celle du dessus (la dernière) écoute le clavier. */
export const pile = $state<{ dialogues: Dialogue[]; toasts: Toast[] }>({ dialogues: [], toasts: [] });

/** Retire une fenêtre de la pile. Revue UI (MS3c) : la fenêtre d'attente qui redevient celle du dessus (un installateur,
 * un abri ou un conflit empilé fermé) repart avec son délai de 0,5 s — l'appui qui a fermé l'autre n'arrête rien. */
function retirer(id: number) {
  const dessus = pile.dialogues.at(-1);
  pile.dialogues = pile.dialogues.filter((d) => d.id !== id);
  const nouveau = pile.dialogues.at(-1);
  if (dessus?.id === id && nouveau?.sorte === 'attente') nouveau.ouverteA = Date.now();
}

function ouvrir<R>(fabrique: (id: number, fermer: (r: R) => void) => Dialogue): Promise<R> {
  return new Promise<R>((resoudre) => {
    const id = ++compteur;
    const fermer = (r: R) => {
      retirer(id);
      resoudre(r);
    };
    pile.dialogues.push(fabrique(id, fermer));
  });
}

/** Avant une action irréversible. Rend `true` si la personne confirme. */
export function confirmer(
  titre: string,
  options: { message?: string; libelleValider?: string; danger?: boolean; libelleAnnuler?: string; focusAnnuler?: boolean } = {},
): Promise<boolean> {
  const danger = options.danger ?? false;
  return ouvrir<boolean>((id, fermer) => ({
    id,
    sorte: 'confirmer',
    titre,
    message: options.message,
    danger,
    libelleValider: options.libelleValider ?? (danger ? 'Supprimer' : 'Confirmer'),
    libelleAnnuler: options.libelleAnnuler,
    focusAnnuler: options.focusAnnuler,
    fermer,
  }));
}

/** Saisir un texte. Rend le texte, ou `null` si la personne annule. */
export function demander(
  titre: string,
  options: { message?: string; valeur?: string; multiligne?: boolean; masque?: boolean; libelleValider?: string; longueurMax?: number } = {},
): Promise<string | null> {
  return ouvrir<string | null>((id, fermer) => ({
    id,
    sorte: 'demander',
    titre,
    message: options.message,
    valeur: options.valeur ?? '',
    multiligne: options.multiligne ?? false,
    masque: options.masque ?? false,
    libelleValider: options.libelleValider ?? 'Valider',
    longueurMax: options.longueurMax,
    fermer,
  }));
}

/** MS3b : saisir un texte au CLAVIER À LA MANETTE (au canapé : une recherche…). Disposition ABC, minuscules seulement ;
 * le clavier physique marche aussi (taper, Entrée valide, Échap annule). À la manette : la croix dans la grille (en
 * boucle), A tape, B efface une lettre puis, texte vide, ferme ; LB / RB déplacent le curseur ; Y : espace ; Start
 * valide. `etendu` (relecture du 18/12) : la bascule « ⇧ Maj » et les signes = . : _ + / en plus. Rend le texte, ou
 * `null` si la personne annule. */
export function saisir(
  titre: string,
  o: { message?: string; valeur?: string; max?: number; aide?: string; libelleValider?: string; etendu?: boolean } = {},
): Promise<string | null> {
  const valeur = o.max !== undefined ? [...(o.valeur ?? '')].slice(0, o.max).join('') : (o.valeur ?? '');
  return ouvrir<string | null>((id, fermer) => ({
    id,
    sorte: 'clavier',
    titre,
    message: o.message,
    texte: valeur,
    curseur: [...valeur].length,
    max: o.max,
    aide: o.aide,
    libelleValider: o.libelleValider ?? 'Valider',
    touche: TOUCHE_DEPART,
    colonne: null,
    etendu: o.etendu ?? false,
    majuscules: false,
    fermer,
  }));
}

/** Un choix dans une liste. Rend la valeur choisie, ou `null`. */
export function choisir<T>(
  titre: string,
  options: OptionChoix<T>[],
  message?: string,
  o: { sansAnnuler?: boolean; case?: { libelle: string; coche: boolean; changer: (v: boolean) => void } } = {},
): Promise<T | null> {
  return ouvrir<T | null>((id, fermer) => ({
    id,
    sorte: 'choisir',
    titre,
    message,
    options: options as OptionChoix<unknown>[],
    sansAnnuler: o.sansAnnuler,
    case: o.case ? { ...o.case } : undefined,
    fermer: fermer as (r: unknown | null) => void,
  }));
}

/** Plusieurs choix dans une liste (cases à cocher : A ou Entrée coche / décoche). Rend les valeurs cochées (au moins
 * une), ou `null`. */
export function cocher<T>(
  titre: string,
  options: OptionChoix<T>[],
  o: { message?: string; coches?: boolean[]; resume?: (valeurs: T[]) => string; refus?: (valeurs: T[]) => string | null; libelleValider?: string; toutCocher?: boolean } = {},
): Promise<T[] | null> {
  return ouvrir<T[] | null>((id, fermer) => ({
    id,
    sorte: 'cocher',
    titre,
    message: o.message,
    options: options as OptionChoix<unknown>[],
    coches: options.map((_, i) => o.coches?.[i] ?? false),
    resume: o.resume as ((valeurs: unknown[]) => string) | undefined,
    refus: o.refus as ((valeurs: unknown[]) => string | null) | undefined,
    libelleValider: o.libelleValider ?? 'Valider',
    toutCocher: o.toutCocher,
    fermer: fermer as (r: unknown[] | null) => void,
  }));
}

/** M2c : les choix d'un installateur de mod (fenêtre maison, même au canapé : la croix, A coche, B annule). `rappel`
 * reçoit TOUS les choix cochés et dit la suite. Rend les choix quand c'est fini, ou `null` (annulé). */
export function choisirFomod(
  titre: string,
  o: { message?: string; etapes: EtapeFomodFenetre[]; rappel: (choix: string[]) => Promise<ReponseRappel> },
): Promise<string[] | null> {
  return ouvrir<string[] | null>((id, fermer) => ({
    id,
    sorte: 'fomod',
    titre,
    message: o.message,
    etapes: o.etapes,
    coches: cochesInitiales(o.etapes),
    enRappel: false,
    refus: null,
    focusSur: null,
    rappel: o.rappel,
    fermer,
  }));
}

/** MS3a : l'accord unique COURT (fenêtre maison, même au canapé : la croix, A coche ou déplie, B annule). Les cases
 * reçues décochées le restent tant que la personne n'y touche pas. Rend les valeurs cochées (éventuellement aucune) quand
 * elle valide, `null` si elle annule. */
export function accord<T>(
  titre: string,
  o: {
    lignes: string[];
    alertes?: string[];
    elements?: { valeur: T; libelle: string; detail?: string; coche: boolean | null }[];
    detail?: string[];
    libelleValider: string;
    focusAnnuler?: boolean;
    libelleGroupe?: string;
  },
): Promise<T[] | null> {
  return ouvrir<T[] | null>((id, fermer) => ({
    id,
    sorte: 'accord',
    titre,
    lignes: o.lignes,
    alertes: o.alertes ?? [],
    elements: (o.elements ?? []).map((e) => ({ ...e })),
    detail: o.detail ?? [],
    ouvert: false,
    libelleValider: o.libelleValider,
    focusAnnuler: o.focusAnnuler ?? false,
    libelleGroupe: o.libelleGroupe ?? 'Ce qui peut venir avec',
    fermer: fermer as (r: unknown[] | null) => void,
  }));
}

/** Les valeurs cochées d'une fenêtre « accord ». */
export function valeursAccord(d: Extract<Dialogue, { sorte: 'accord' }>): unknown[] {
  return d.elements.filter((e) => e.coche === true).map((e) => e.valeur);
}

/** ZR1-d/e : la fenêtre des options de lancement d'un jeu (elle reste ouverte pendant les retraits et ajouts). Rend
 * `null` à la fermeture. */
export function optionsLancement(
  titre: string,
  o: {
    liste: ListeOptionsLancement;
    antiTriche?: string | null;
    canape?: boolean;
    retirer: (valeur: string) => Promise<ListeOptionsLancement>;
    ajouter: (valeur: string) => Promise<ListeOptionsLancement>;
    repartir: () => Promise<ListeOptionsLancement>;
    propositions?: PropositionsLancement | null;
    titreJeu?: string;
    antiTricheAccord?: string | null;
    poser?: (proposees: string[], choisies: string[]) => Promise<ListeOptionsLancement>;
    relirePropositions?: () => Promise<PropositionsLancement | null>;
    propositionsInjoignables?: boolean;
  },
): Promise<null> {
  return ouvrir<null>((id, fermer) => ({
    id,
    sorte: 'optionsLancement',
    titre,
    liste: o.liste,
    antiTriche: o.antiTriche ?? null,
    canape: o.canape ?? false,
    refus: null,
    enCours: false,
    retirer: o.retirer,
    ajouter: o.ajouter,
    repartir: o.repartir,
    propositions: o.propositions ?? null,
    titreJeu: o.titreJeu ?? 'ce jeu',
    antiTricheAccord: o.antiTricheAccord ?? null,
    poser: o.poser ?? (async () => o.liste),
    relirePropositions: o.relirePropositions ?? (async () => o.propositions ?? null),
    propositionsInjoignables: o.propositionsInjoignables ?? false,
    fermer,
  }));
}

/** ZR2 : la fenêtre des réglages conseillés d'un jeu (elle reste ouverte pendant les poses et retraits). Rend `null` à
 * la fermeture. */
export function reglagesConseilles(
  titre: string,
  o: {
    reglages: ReglagesConseilles | null;
    injoignable?: boolean;
    titreJeu?: string;
    canape?: boolean;
    poser: (proposees: [string, number][], choisies: string[]) => Promise<ReglagesConseilles | undefined>;
    retirer: (cleReglage: string) => Promise<ReglagesConseilles | undefined>;
    relire: () => Promise<ReglagesConseilles | null>;
    mettreDeCote?: () => Promise<ReglagesConseilles | null>;
  },
): Promise<null> {
  return ouvrir<null>((id, fermer) => ({
    id,
    sorte: 'reglagesConseilles',
    titre,
    reglages: o.reglages,
    injoignable: o.injoignable ?? false,
    titreJeu: o.titreJeu ?? 'ce jeu',
    canape: o.canape ?? false,
    refus: null,
    info: null,
    enCours: false,
    poser: o.poser,
    retirer: o.retirer,
    relire: o.relire,
    mettreDeCote: o.mettreDeCote ?? (async () => o.reglages),
    fermer,
  }));
}

/** Un message qu'il faut avoir lu : un seul bouton « OK ». */
export function informer(titre: string, message?: string): Promise<void> {
  return ouvrir<void>((id, fermer) => ({ id, sorte: 'informer', titre, message, fermer: () => fermer() }));
}

/** Une étape d'une fenêtre « Rejoindre » : un texte, et une valeur montrée en grand (police à chasse fixe). */
export interface EtapeFenetre {
  texte: string;
  valeur?: string;
}

/** SV4 : « Comment rejoindre » — des étapes, des valeurs en grand, « Lancer » (focalisé d'office) et « Annuler ».
 * `copier` (au bureau) : un bouton qui agit SANS fermer la fenêtre. Rend vrai si la personne lance ; Échap ou B :
 * faux. */
export function rejoindre(
  titre: string,
  o: { message?: string; etapes: EtapeFenetre[]; libelleValider: string; copier?: { libelle: string; action: () => void } },
): Promise<boolean> {
  return ouvrir<boolean>((id, fermer) => ({
    id,
    sorte: 'rejoindre',
    titre,
    message: o.message || undefined,
    etapes: o.etapes,
    libelleValider: o.libelleValider,
    copier: o.copier,
    fermer,
  }));
}

/** Lot S5 : une partie de ce PC différente de celle de Firehouse. Deux colonnes, trois boutons ; « Garder celle de ce
 * PC » a le focus d'office (deux appuis sur A ne remplacent jamais une partie) ; Échap ou B : « Décider plus tard ». */
export function deciderConflit(titre: string, o: { message?: string; ici: ColonneConflit; firehouse: ColonneConflit }): Promise<ChoixConflit> {
  return ouvrir<ChoixConflit>((id, fermer) => ({ id, sorte: 'conflit', titre, message: o.message, colonnes: [o.ici, o.firehouse], fermer }));
}

/** Lot S7 : « 🛟 C'est toi qui as joué à … ? » — « Oui, c'est moi », « Non », « Décider plus tard ». « Décider plus
 * tard » a le focus d'office (deux appuis sur A ne décident jamais pour quelqu'un d'autre) ; Échap ou B : « Décider plus
 * tard ». */
export function demanderSiCestToi(titre: string, o: { message?: string } = {}): Promise<ReponseCestToi> {
  return ouvrir<ReponseCestToi>((id, fermer) => ({ id, sorte: 'cestToi', titre, message: o.message, fermer }));
}

/** « Appuie sur la touche voulue » : TOUTES les touches sont prises (Échap et Tab compris) ; la touche est rendue à son
 * relâchement (jamais une touche encore tenue qui validerait la fenêtre suivante). Rend la touche, `'liste'` (choisir
 * dans la liste), `'rien'` (aucune touche) ou `null` (annulé, à la souris). */
export function attendreTouche(titre: string, options: { message?: string; verifier: (t: ToucheLue) => string | null }): Promise<ToucheLue | 'liste' | 'rien' | null> {
  return ouvrir<ToucheLue | 'liste' | 'rien' | null>((id, fermer) => ({ id, sorte: 'touche', titre, message: options.message, verifier: options.verifier, fermer }));
}

/** Lot C4c-3 : une fenêtre BLOQUANTE pendant un travail (barre animée, un seul bouton « Annuler », focalisé d'office).
 * Annuler (bouton, Entrée, A, Échap, B) appelle `surAnnuler` et passe en « Arrêt… » ; ignoré pendant 0,5 s après
 * l'ouverture. Le clic sur le voile est sans effet. Elle ne se ferme que par `fermer()` (le `finally` de l'appelant). */
export function attente(titre: string, o: { message?: string; surAnnuler?: () => void; libelleAnnuler?: string; messageArret?: string } = {}): Attente {
  const id = ++compteur;
  const trouver = () => pile.dialogues.find((d): d is Extract<Dialogue, { sorte: 'attente' }> => d.id === id && d.sorte === 'attente');
  const fermer = () => retirer(id);
  pile.dialogues.push({
    id,
    sorte: 'attente',
    titre,
    message: o.message,
    enArret: false,
    ouverteA: Date.now(),
    surAnnuler: o.surAnnuler,
    libelleAnnuler: o.libelleAnnuler,
    messageArret: o.messageArret,
    fermer,
  });
  return {
    maj(t, m) {
      const d = trouver();
      if (!d) return;
      if (t !== undefined) d.titre = t;
      if (m !== undefined) d.message = m;
    },
    arret() {
      const d = trouver();
      if (d) d.enArret = true;
    },
    retablir() {
      const d = trouver();
      if (d) d.enArret = false;
    },
    fermer,
    enArret: () => trouver()?.enArret ?? false,
  };
}

/** Un compte rendu bref, qui ne bloque rien. Le type se déduit du message s'il n'est pas donné. */
export function toast(message: string, type?: TypeToast, options: { jusquaFermeture?: boolean } = {}): number {
  const id = ++compteur;
  const t = type ?? deduireTypeToast(message);
  pile.toasts.push({ id, message, type: t });
  // Une attente (« Installation… ») reste affichée jusqu'à `fermerToast` : jamais un écran vide pendant le travail.
  if (!options.jusquaFermeture) setTimeout(() => fermerToast(id), dureeToast(t));
  return id;
}

/** Un message de travail en cours, avec une barre : reste jusqu'à `fermerToast`, ne se ferme pas au clic. */
export function toastProgres(message: string): number {
  const id = ++compteur;
  pile.toasts.push({ id, message, type: 'neutre', progres: { etape: '', chiffres: '', pourcent: 0 } });
  return id;
}

/** Met à jour un message de progression (sans effet s'il est déjà fermé). */
export function majProgres(id: number, progres: { etape: string; chiffres: string; pourcent: number }) {
  const t = pile.toasts.find((x) => x.id === id);
  if (t) t.progres = progres;
}

export function fermerToast(id: number) {
  pile.toasts = pile.toasts.filter((t) => t.id !== id);
}

/** Annule la fenêtre du dessus (Échap, bouton B de la manette, clic sur le voile). Une fenêtre d'attente ne se ferme
 * pas : elle passe en « Arrêt… » et prévient son travail (une seule fois, jamais dans la 1re demi-seconde). */
export function annulerDessus() {
  const d = pile.dialogues.at(-1);
  if (!d) return false;
  // ZR2 : pendant une pose ou un retrait de réglages, la fenêtre reste ouverte (Échap, voile, « Fermer », B) : son bilan
  // doit être lu.
  if (d.sorte === 'reglagesConseilles' && d.enCours) return true;
  if (d.sorte === 'attente') {
    if (d.enArret || Date.now() - d.ouverteA < GRACE_ATTENTE_MS) return true;
    d.enArret = true;
    d.surAnnuler?.();
  } else if (d.sorte === 'confirmer' || d.sorte === 'rejoindre') d.fermer(false);
  else if (d.sorte === 'informer') d.fermer();
  else if (d.sorte === 'conflit') d.fermer('plus_tard');
  else if (d.sorte === 'cestToi') d.fermer('plus_tard');
  else d.fermer(null);
  return true;
}
