// Taodbox (lot 5) et menu en jeu (lot OSD) : la manette pilote les écrans de Frogtend (choix du profil, fenêtres
// maison, ludothèque, menu en jeu…). La croix et le stick gauche déplacent le focus selon la géométrie, A valide,
// B fait Échap (charte § 7). Une seule façon d'agir pour toutes les sources : `appliquer(commande)` — la manette lue
// par l'API Gamepad (fenêtre au premier plan), les flèches du clavier, et le cœur de Frogtend (manette lue pendant
// une partie, étape 3 de l'OSD).
import {
  directionDuStick,
  horsDeVue,
  nouveauxAppuis,
  pasDeDefilement,
  SAUT_REDUIT,
  sautDeDefilement,
  vitesseDuStick,
  voisin,
  type Commande,
  type Direction,
  type Rect,
  type Repetition,
} from './navigation';

export const taodbox = $state({ actif: false, manettes: 0 });

const FOCALISABLES = 'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

/** Les fenêtres maison (`confirmer` a le rôle `alertdialog`, les autres `dialog`). */
const FENETRES_MAISON = '[role="dialog"], [role="alertdialog"]';

/** Une fenêtre maison est-elle ouverte ? (Elle a alors la main : Échap/B la ferment, la croix reste dedans.) */
export function fenetreOuverte(): boolean {
  return !!document.querySelector(FENETRES_MAISON);
}

/** La zone où le focus peut aller : la fenêtre maison du dessus s'il y en a une, sinon la page. */
function zone(): ParentNode {
  const d = document.querySelectorAll(FENETRES_MAISON);
  return d.length ? d[d.length - 1] : document;
}

function visibles(): HTMLElement[] {
  return [...zone().querySelectorAll<HTMLElement>(FOCALISABLES)].filter((e) => {
    const r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== 'hidden';
  });
}

/**
 * Sélectionne un élément : le focus, et la marque `data-choisi` (visible même quand la fenêtre n'a pas le premier
 * plan, où le navigateur n'affiche pas `:focus` — le menu en jeu reçoit alors la manette du cœur quand même).
 */
export function selectionner(e: HTMLElement | null | undefined) {
  if (!e) return;
  // Une nouvelle sélection, sous les yeux : le défilement du stick qui l'avait laissée derrière ne compte plus.
  defileDepuisSelection = null;
  marquer(e);
  // `focusVisible` : le contour s'affiche même si la dernière action était un clic (Chromium ne montre
  // `:focus-visible` d'un focus posé par le code qu'après une touche du clavier ; essai de Seb, 29/10 : à la manette,
  // rien ne semblait bouger avant d'avoir tapé une flèche). Un filet CSS (`[data-choisi]`) le double.
  e.focus({ preventScroll: true, focusVisible: true } as FocusOptions);
  e.scrollIntoView({ block: 'nearest', inline: 'nearest' });
}

/** La marque seule (`data-choisi`), sans toucher au focus : une seule à la fois dans le document. Les fenêtres maison
 * la posent sur leur élément de départ et la font suivre le focus (`retenirFocus`). */
export function marquer(e: HTMLElement) {
  document.querySelectorAll('[data-choisi]').forEach((x) => x !== e && x.removeAttribute('data-choisi'));
  e.setAttribute('data-choisi', '');
}

/** Le point de départ de la manette : l'élément qui a le focus ; sinon (focus perdu sur la page après un clic, ou au
 * retour d'une autre fenêtre) l'élément choisi en dernier s'il est encore là. Un focus resté HORS de la fenêtre maison
 * ouverte (derrière son voile) ne compte pas : A ne clique jamais un bouton caché (essai de Seb, 12/12). */
function courant(l: HTMLElement[]): HTMLElement | null {
  const a = document.activeElement as HTMLElement | null;
  const z = zone();
  if (a && a !== document.body && a !== document.documentElement && (z === document || (z as Element).contains(a))) return a;
  const choisi = l.find((e) => e.hasAttribute('data-choisi'));
  return choisi ?? null;
}

/** Déplace le focus dans une direction (ou sur le premier élément s'il n'y en a pas). */
export function deplacer(d: Direction) {
  const l = visibles();
  if (!l.length) return;
  const c = courant(l);
  // La sélection est sortie de la vue (le stick droit a fait défiler) : la croix repart de ce qu'on voit, jamais d'un
  // bouton loin de là (la page sauterait en arrière).
  if (c && sortieParLeStick(c)) {
    const r = repriseVisible(l, c, d);
    if (r) {
      selectionner(r);
      return;
    }
  }
  if (c && c !== document.activeElement) {
    // Le focus était perdu : on le rend d'abord à l'élément choisi (aucun saut vers le haut de la page).
    selectionner(c);
    return;
  }
  const i = c ? l.indexOf(c) : -1;
  if (i < 0) {
    selectionner(l[0]);
    return;
  }
  const boites = l.map((e) => {
    const r = e.getBoundingClientRect();
    return { x: r.left, y: r.top, l: r.width, h: r.height };
  });
  const n = voisin(boites, i, d);
  if (n !== null) selectionner(l[n]);
  // Dans une fenêtre maison du menu en jeu faite d'UNE rangée de boutons (« Annuler · Quitter ») : haut / bas, le
  // précédent / le suivant, en boucle (essai de Seb, 12/12 : la croix ne bougeait rien dans « ⏹ Quitter le jeu ? »).
  // Une fenêtre avec une liste au-dessus de ses boutons garde la boucle verticale ci-dessous.
  else if (enBoucle && fenetreOuverte() && (d === 'haut' || d === 'bas') && boites.every((b) => Math.abs(b.y - boites[i].y) < 1))
    selectionner(l[(i + (d === 'bas' ? 1 : -1) + l.length) % l.length]);
  // Le menu en jeu boucle (✅ Seb 30/10) : en haut, « haut » va au dernier élément ; en bas, « bas » au premier.
  else if (enBoucle && (d === 'haut' || d === 'bas')) selectionner(boucler(l, boites, d));
}

/** Le menu en jeu se parcourt en boucle verticale (réglé par `demarrerManette`). */
let enBoucle = false;

/** L'élément où l'on arrive en sortant par le haut (le plus bas) ou par le bas (le plus haut) de la liste. */
function boucler(l: HTMLElement[], boites: { x: number; y: number; l: number; h: number }[], d: 'haut' | 'bas'): HTMLElement {
  let k = 0;
  for (let j = 1; j < l.length; j++) {
    const plusBas = boites[j].y > boites[k].y;
    if (d === 'haut' ? plusBas : boites[j].y < boites[k].y) k = j;
  }
  return l[k];
}

function touche(cle: string) {
  const cible = (document.activeElement as HTMLElement) ?? document.body;
  const e = new KeyboardEvent('keydown', { key: cle, bubbles: true, cancelable: true });
  fabriquees.add(e);
  cible.dispatchEvent(e);
}

// --- Les doublons. Un autre programme peut transformer la MÊME manette en touches du clavier (Steam ouvert : sa
// « configuration bureau » fait croix → flèches, A → Entrée, B → Échap ; essai de Seb, 28/10 : la croix sautait un
// élément sur deux, « Options du jeu » s'ouvrait et validait aussitôt sa 1re option). Un appui arrivé par les DEUX
// voies à moins de `DOUBLON` ms ne compte qu'une fois ; chaque paire est consommée (deux appuis rapides restent deux).
const DOUBLON = 250;
/** Nos propres touches (l'Échap du B…) : jamais prises pour un doublon. */
const fabriquees = new WeakSet<Event>();
type Recu = { c: Commande; t: number };
let parLaManette: Recu[] = [];
let parLeClavier: Recu[] = [];
/** Les touches dont l'appui a été écarté : leur relâchement (et leur répétition) l'est aussi (Espace clique au relâché). */
const ecartees = new Set<string>();

function commandeDeTouche(e: KeyboardEvent): Commande | null {
  const dirs: Record<string, Commande> = { ArrowUp: 'haut', ArrowDown: 'bas', ArrowLeft: 'gauche', ArrowRight: 'droite', Enter: 'valider', ' ': 'valider', Escape: 'retour' };
  return dirs[e.key] ?? null;
}

/** Retire de `l` un appui de la même commande reçu il y a moins de `DOUBLON` ms : `true` s'il y en avait un. */
function consommer(l: Recu[], c: Commande, t: number): boolean {
  const i = l.findIndex((r) => r.c === c && t - r.t <= DOUBLON);
  if (i >= 0) l.splice(i, 1);
  return i >= 0;
}

const recents = (l: Recu[], t: number) => l.filter((r) => t - r.t <= DOUBLON);

/** La fenêtre perd le focus : les relâchements attendus n'arriveront pas ici. */
function oublierEcartees() {
  ecartees.clear();
}

/** Une commande venue de la MANETTE (lue par Frogtend ou par son cœur) : ignorée si la même vient d'arriver par le
 * clavier (fabriquée par un autre programme depuis le même appui). */
export function appliquerManette(c: Commande) {
  const t = performance.now();
  parLeClavier = recents(parLeClavier, t);
  if (consommer(parLeClavier, c, t)) return;
  parLaManette = [...recents(parLaManette, t), { c, t }];
  appliquer(c);
}

/** Avant tout autre écouteur (capture sur la fenêtre) : une touche qui double un appui de la manette est écartée
 * (ni navigation, ni clic natif d'un bouton). Un vrai clavier seul n'est jamais touché. */
function filtrerDoublons(e: KeyboardEvent) {
  if (fabriquees.has(e)) return;
  const id = e.code || e.key;
  // Échap, Entrée ou Espace TENUS (Steam répète la touche quand on tient B ou A) : une seule action, jamais deux
  // retours ou deux validations (essai de Seb, 28/10 : B tenu fermait les Options puis le menu). Les flèches gardent
  // leur répétition.
  if (e.type === 'keydown' && e.repeat && (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ')) {
    e.preventDefault();
    e.stopImmediatePropagation();
    return;
  }
  if (e.type === 'keyup' || e.repeat) {
    if (ecartees.has(id)) {
      if (e.type === 'keyup') ecartees.delete(id);
      e.preventDefault();
      e.stopImmediatePropagation();
    }
    return;
  }
  // Un nouvel appui de cette touche : un relâchement jamais reçu (la fenêtre a perdu le focus) ne la garde pas écartée.
  ecartees.delete(id);
  const c = commandeDeTouche(e);
  if (!c) return;
  const t = performance.now();
  parLaManette = recents(parLaManette, t);
  if (consommer(parLaManette, c, t)) {
    ecartees.add(id);
    e.preventDefault();
    e.stopImmediatePropagation();
    return;
  }
  parLeClavier = [...recents(parLeClavier, t), { c, t }];
}

/** Une case à cocher ou un bouton radio (pur, testé) : A les clique au lieu d'envoyer Entrée. */
export function estCaseACocher(e: Element): boolean {
  return e.tagName === 'INPUT' && ['checkbox', 'radio'].includes((e as HTMLInputElement).type);
}

/** A : valider l'élément qui a le focus. */
function valider() {
  const l = visibles();
  const e = courant(l);
  if (!e) {
    selectionner(l[0]);
    return;
  }
  // Une sélection entièrement hors de vue (après un défilement au stick droit) : A la ramène sous les yeux, SANS
  // cliquer — on n'appuie jamais sur un bouton qu'on ne voit pas.
  if (sortieParLeStick(e)) {
    selectionner(e);
    return;
  }
  if (e !== document.activeElement) selectionner(e);
  // 0.287.1 (essai de Seb, 29/12 : la case « tout seul » de 🛒 Boutiques ne changeait pas) : une case à cocher ou un
  // bouton radio ne réagit pas à Entrée : A les clique (comme la souris) ; les autres champs reçoivent Entrée.
  if (estCaseACocher(e)) e.click();
  else if (e.tagName === 'INPUT' || e.tagName === 'SELECT') touche('Enter');
  else e.click();
}

/** Ce qui a pris la main (le lecteur du livret…) : il reçoit les commandes avant la navigation, et rend `true`
 * s'il s'en est servi. Le dernier arrivé passe en premier ; une fenêtre maison ouverte par-dessus reste prioritaire. */
type Preneur = (c: Commande) => boolean;
/** `defiler` : la zone que le stick droit fait défiler chez ce preneur (le lecteur du livret : sa page). Sans elle, le
 * stick droit ne fait rien tant qu'il a la main (une visionneuse, un lecteur de musique : rien à défiler). */
interface OptionsPreneur {
  defiler?: () => HTMLElement | null | undefined;
}
const preneurs: { p: Preneur; options: OptionsPreneur }[] = [];

/** Lot 0.261.2 : l'élément choisi DANS `zone`, lu au moment d'une commande — `actif` (le focus) s'il y est, sinon la
 * marque `data-choisi` posée par `selectionner`. Un preneur lit la sélection ainsi, jamais par l'événement `focus` : le
 * menu en jeu s'ouvre souvent sans le premier plan de Windows, et une page sans le premier plan ne reçoit pas cet
 * événement (essai de Seb, 13/12 : ◀ ▶ morts à la manette, la croix haut / bas marchait). */
export function elementChoisi(zone: ParentNode | null | undefined, actif: Element | null): Element | null {
  if (!zone) return null;
  if (actif && actif !== document.body && actif !== document.documentElement && (zone === document || (zone as Node).contains(actif))) return actif;
  return zone.querySelector('[data-choisi]');
}

/** Lot 0.261.2 : le preneur d'une ligne réglée à gauche / droite (l'emplacement de sauvegarde du menu en jeu) : il ne
 * prend la croix gauche / droite que si `ligne` est la sélection courante au moment de la commande (`elementChoisi`),
 * et laisse tout le reste (haut, bas, A, B, les autres lignes) à la navigation. */
export function preneurGaucheDroite(ligne: Element, changer: (sens: 1 | -1) => void): Preneur {
  return (c) => {
    if (c !== 'gauche' && c !== 'droite') return false;
    if (!ligne.isConnected || elementChoisi(document, document.activeElement) !== ligne) return false;
    changer(c === 'droite' ? 1 : -1);
    return true;
  };
}

/** MS3b : ce qu'une fenêtre maison peut prendre de la manette — la navigation, plus Start et Y (qu'aucun autre écran ne
 * reçoit : un lecteur qui a pris la main ne voit jamais une commande qu'il ne connaît pas). */
export type CommandeFenetre = Commande | 'start' | 'y';
type PreneurFenetre = (c: CommandeFenetre) => boolean;
const preneursFenetre: { fenetre: Element; p: PreneurFenetre }[] = [];

/** MS3b : une fenêtre maison (le clavier à la manette) prend la main TANT QU'ELLE EST AU-DESSUS : elle reçoit les
 * commandes avant la navigation (B efface, LB / RB déplacent le curseur…) et rend `true` si elle s'en est servie ; une
 * autre fenêtre ouverte par-dessus la lui reprend. Rend la fonction qui la rend. */
export function prendreLaFenetre(fenetre: Element, p: PreneurFenetre): () => void {
  const entree = { fenetre, p };
  preneursFenetre.push(entree);
  return () => {
    const i = preneursFenetre.lastIndexOf(entree);
    if (i >= 0) preneursFenetre.splice(i, 1);
  };
}

/** Le preneur de la fenêtre maison du dessus, s'il y en a un, essaie la commande. */
function parLaFenetre(c: CommandeFenetre): boolean {
  if (!preneursFenetre.length) return false;
  const z = zone();
  if (z === document) return false;
  for (let i = preneursFenetre.length - 1; i >= 0; i--) if (preneursFenetre[i].fenetre === z) return preneursFenetre[i].p(c);
  return false;
}

/** MS3b : Start (bouton 9) — seulement pour une fenêtre maison qui le prend (le clavier : valider) ; ailleurs, rien.
 * Rend `true` s'il a servi. */
export function appuiStart(): boolean {
  return parLaFenetre('start');
}

/** Prend la main ; rend la fonction qui la rend. */
export function prendreLaMain(p: Preneur, options: OptionsPreneur = {}): () => void {
  const entree = { p, options };
  preneurs.push(entree);
  return () => {
    const i = preneurs.lastIndexOf(entree);
    if (i >= 0) preneurs.splice(i, 1);
  };
}

// --- Le stick DROIT fait défiler (✅ Seb 12/12 : sur 🎯 Triches et mods au canapé, la croix allait de bouton en
// bouton et le haut de la page ne s'atteignait plus). Il ne touche JAMAIS au focus ni à la marque `data-choisi`.

/** Un élément qui défile vraiment : `overflow-y: auto | scroll`, et un contenu plus haut que lui. */
function defilable(e: Element): e is HTMLElement {
  // Le débordement d'abord (rare) : le style calculé n'est lu que pour ce qui déborde (le repli parcourt la zone).
  if (!(e instanceof HTMLElement) || e.scrollHeight <= e.clientHeight + 1) return false;
  const o = getComputedStyle(e).overflowY;
  return o === 'auto' || o === 'scroll';
}

/** Le premier ancêtre (ou l'élément lui-même) qui défile vraiment, sans sortir de `borne` (une fenêtre maison). */
function ancetreDefilant(depart: Element | null, borne: Element | null): HTMLElement | null {
  for (let e = depart; e; e = e.parentElement) {
    if (borne && !borne.contains(e)) return null;
    if (defilable(e)) return e;
    if (e === borne) return null;
  }
  return null;
}

/**
 * Ce que le stick droit fait défiler, dans la zone de la manette (la fenêtre maison du dessus, sinon la page) : depuis
 * la sélection, le premier ancêtre qui défile vraiment ; sinon (pas de sélection, ou rien qui défile autour d'elle :
 * les boutons sous le texte d'une astuce dans le menu en jeu) la boîte de la fenêtre, sinon le contenu de la page
 * (`main`), sinon le premier élément de la zone qui défile.
 */
export function conteneurDefilant(depart: Element | null, z: ParentNode = zone()): HTMLElement | null {
  const borne = z === document ? null : (z as Element);
  const a = ancetreDefilant(depart, borne);
  if (a) return a;
  const principal = borne ?? document.querySelector('main');
  if (principal && defilable(principal)) return principal;
  for (const e of z.querySelectorAll('*')) if (defilable(e)) return e;
  return null;
}

/** La sélection, sans rien mesurer (le stick tourne à chaque image) : le focus dans la zone, sinon la marque. */
function selectionDans(z: ParentNode): Element | null {
  const a = document.activeElement;
  if (a && a !== document.body && a !== document.documentElement && (z === document || (z as Element).contains(a))) return a;
  return z.querySelector('[data-choisi]');
}

/** La partie visible autour d'un élément : celle de son conteneur qui défile (rognée par l'écran), sinon l'écran. */
function vueDe(e: Element): Rect {
  const ecran = { top: 0, bottom: window.innerHeight, left: 0, right: window.innerWidth };
  const c = ancetreDefilant(e.parentElement, null);
  if (!c) return ecran;
  const r = c.getBoundingClientRect();
  return { top: Math.max(r.top, 0), bottom: Math.min(r.bottom, ecran.bottom), left: Math.max(r.left, 0), right: Math.min(r.right, ecran.right) };
}

/** Un élément absent de la page, ou entièrement sorti de sa vue (le conteneur qui le fait défiler, sinon l'écran) : un
 * preneur de la croix (◀ ▶ d'une valeur) n'agit pas sur lui. Un élément sans taille ne se juge pas (visible). */
export function elementHorsDeVue(e: Element | null | undefined): boolean {
  if (!e || !e.isConnected) return true;
  const r = e.getBoundingClientRect();
  if (r.width === 0 && r.height === 0) return false;
  return horsDeVue(r, vueDe(e));
}

/** Ce que le stick droit a fait défiler depuis la dernière sélection (`null` : rien). Seul ce défilement-là peut
 * mettre la sélection « hors de vue » : la molette, un lecteur en `position: fixed` ou les flèches du clavier gardent
 * leur comportement d'avant. */
let defileDepuisSelection: HTMLElement | null = null;

/** La sélection a-t-elle quitté la vue parce que le stick droit a fait défiler SON conteneur ? Un élément sans taille
 * ne se juge pas. */
function sortieParLeStick(e: Element): boolean {
  if (!defileDepuisSelection || !defileDepuisSelection.contains(e)) return false;
  const r = e.getBoundingClientRect();
  if (r.width === 0 && r.height === 0) return false;
  return horsDeVue(r, vueDe(e));
}

/** D'où la croix repart quand la sélection est hors de vue : l'élément VISIBLE (dans la même vue) le plus près du bord
 * d'où l'on vient — « bas » : le premier en haut ; « haut » : le dernier en bas ; gauche / droite : le plus proche. À
 * égalité de hauteur (une rangée de jaquettes), le plus proche de la sélection sur le côté. */
function repriseVisible(l: HTMLElement[], c: HTMLElement, d: Direction): HTMLElement | null {
  const vue = vueDe(c);
  const vus = l.map((e) => ({ e, r: e.getBoundingClientRect() })).filter(({ r }) => !horsDeVue(r, vue));
  if (!vus.length) return null;
  const rc = c.getBoundingClientRect();
  const cx = rc.left + rc.width / 2;
  const cy = rc.top + rc.height / 2;
  const ecart = (r: DOMRect) => Math.abs(r.left + r.width / 2 - cx);
  const note = ({ r }: { r: DOMRect }) =>
    d === 'bas' ? r.top : d === 'haut' ? -r.bottom : Math.hypot(r.left + r.width / 2 - cx, r.top + r.height / 2 - cy);
  const meilleur = (m: { e: HTMLElement; r: DOMRect }, x: { e: HTMLElement; r: DOMRect }) => {
    const n = note(x) - note(m);
    if (Math.abs(n) >= 1) return n < 0 ? x : m;
    return ecart(x.r) < ecart(m.r) ? x : m;
  };
  return vus.reduce(meilleur).e;
}

/** Animations réduites : le réglage de Windows (`prefers-reduced-motion`) OU celui de Frogtend (Apparence). */
function animationsReduites(): boolean {
  if (document.documentElement.dataset.animations === 'reduites') return true;
  return typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/** Sans animation : `behavior: 'instant'` passe outre un `scroll-behavior: smooth` (jamais d'animation par image). */
function poserDefilement(e: HTMLElement, top: number) {
  if (typeof e.scrollTo === 'function') e.scrollTo({ top, behavior: 'instant' });
  else e.scrollTop = top;
}

let resteDefilement = 0;
let dernierDefile: HTMLElement | null = null;
let repetitionDefilement: Repetition = { sens: 0, prochaine: 0 };
/** Le conteneur retenu pour ce coup de stick, et la sélection d'où il a été cherché : tant que le stick reste poussé
 * et que la sélection ne change pas, on ne le recherche pas à chaque image. */
let cibleRetenue: { cible: HTMLElement; depuis: Element | null } | null = null;

/** Le conteneur que le stick fait défiler, hors d'un preneur : retenu pendant le coup de stick. */
function cibleDuStick(): HTMLElement | null {
  const z = zone();
  const depuis = selectionDans(z);
  if (cibleRetenue && cibleRetenue.depuis === depuis && cibleRetenue.cible.isConnected) return cibleRetenue.cible;
  const cible = conteneurDefilant(depuis, z);
  cibleRetenue = cible ? { cible, depuis } : null;
  return cible;
}

/**
 * Le stick droit : défile à cette vitesse (−1…1, positive vers le BAS, courbe déjà appliquée) pendant `dtMs`. Une
 * fenêtre maison ouverte défile (sa boîte) ; sinon un lecteur qui a pris la main avec l'option `defiler` décide (sa
 * zone, ou rien) ; sinon la zone autour de la sélection. Animations réduites : des sauts de 40 %, répétés comme la
 * croix. Vitesse 0 : le stick est relâché (les fractions de pixel, la répétition et la cible s'oublient).
 */
export function defiler(vitesse: number, dtMs: number) {
  if (!vitesse) {
    resteDefilement = 0;
    repetitionDefilement = { sens: 0, prochaine: 0 };
    cibleRetenue = null;
    return;
  }
  const p = preneurs[preneurs.length - 1];
  const parLePreneur = p && !fenetreOuverte() && p.options.defiler !== undefined;
  const cible = parLePreneur ? p.options.defiler!() : cibleDuStick();
  if (!cible) return;
  if (cible !== dernierDefile) {
    dernierDefile = cible;
    resteDefilement = 0;
  }
  let px: number;
  if (animationsReduites()) {
    const s = sautDeDefilement(vitesse, performance.now(), repetitionDefilement);
    repetitionDefilement = s.r;
    px = Math.round(s.saut * SAUT_REDUIT * cible.clientHeight);
  } else {
    const r = pasDeDefilement(vitesse, dtMs, cible.clientHeight, resteDefilement);
    resteDefilement = r.reste;
    px = r.px;
  }
  if (px) {
    poserDefilement(cible, cible.scrollTop + px);
    defileDepuisSelection = cible;
  }
}

/** LB / RB dans un lecteur (livret, musique, vidéo, images) : le bouton précédent / suivant de sa barre, en boucle
 * (la croix y reste au contenu : pages, piste, volume — essai de Seb, 28/10 : les boutons étaient inaccessibles). */
export function parcourir(conteneur: ParentNode | null | undefined, sens: 1 | -1) {
  if (!conteneur) return;
  const l = [...conteneur.querySelectorAll<HTMLElement>(FOCALISABLES)];
  if (!l.length) return;
  const i = l.indexOf(document.activeElement as HTMLElement);
  selectionner(l[i < 0 ? (sens > 0 ? 0 : l.length - 1) : (i + sens + l.length) % l.length]);
}

/** Une commande, quelle que soit sa source (manette, clavier, cœur de Frogtend). */
export function appliquer(c: Commande) {
  // MS3b : la fenêtre maison du dessus qui a pris la main d'abord (le clavier à la manette).
  if (parLaFenetre(c)) return;
  const p = preneurs[preneurs.length - 1];
  if (p && !fenetreOuverte() && p.p(c)) return;
  // LB / RB : seulement pour un lecteur qui les prend ; ailleurs, rien (jamais un déplacement ni un retour).
  if (c === 'precedent' || c === 'suivant') return;
  if (c === 'valider') valider();
  else if (c === 'retour') touche('Escape');
  else deplacer(c);
}

/** Y : « ⚙ Gérer le jeu » (✅ Seb 19/10), comme la touche Menu (≣) du clavier. Hors des commandes de navigation : un
 * lecteur qui a pris la main se fermerait sur une commande inconnue ; rien non plus par-dessus une fenêtre. Rend
 * `true` si la touche a été envoyée. */
export function appuiY(): boolean {
  // MS3b : une fenêtre maison qui prend Y (le clavier à la manette : une espace).
  if (parLaFenetre('y')) return true;
  if (fenetreOuverte() || preneurs.length) return false;
  // Focus perdu (après un clic) : la touche irait à la page, pas à la carte choisie.
  const c = courant(visibles());
  if (c && c !== document.activeElement) selectionner(c);
  touche('ContextMenu');
  return true;
}

// Boutons de la disposition standard (W3C) : 0 = A, 1 = B, 3 = Y, 4 / 5 = LB / RB, 9 = Start, 12–15 = croix.
const A = 0;
const B = 1;
const Y = 3;
const LB = 4;
const RB = 5;
const START = 9;
const CROIX: [number, Direction][] = [
  [12, 'haut'],
  [13, 'bas'],
  [14, 'gauche'],
  [15, 'droite'],
];

let boucle: number | null = null;
let avant = new Set<number>();
let direction: Direction | null = null;
let prochaine = 0;
/** L'heure de la lecture précédente (pour la durée d'une trame du défilement). */
let derniereLecture: number | null = null;

function manettes(): Gamepad[] {
  return navigator.getGamepads ? [...navigator.getGamepads()].filter((p): p is Gamepad => !!p) : [];
}

function appuyes(pads: Gamepad[]): Set<number> {
  const l = new Set<number>();
  for (const p of pads) p.buttons.forEach((b, i) => b.pressed && l.add(i));
  return l;
}

function lire() {
  const pads = manettes();
  taodbox.manettes = pads.length;
  const maintenant = appuyes(pads);
  // Une fenêtre qui n'a pas le premier plan ignore la manette (le menu en jeu caché, la fenêtre principale pendant
  // que le menu est ouvert) : un même A n'agit jamais dans deux fenêtres.
  const t = performance.now();
  const dt = derniereLecture === null ? 0 : t - derniereLecture;
  derniereLecture = t;
  if (!document.hasFocus()) {
    avant = maintenant;
    direction = null;
    defiler(0, 0);
    boucle = requestAnimationFrame(lire);
    return;
  }
  // Le stick droit (axes 2 et 3 de la disposition STANDARD seulement : ailleurs, on ne sait pas quel axe c'est) : le
  // plus poussé de toutes les manettes ; Y positif vers le bas, comme le défilement.
  let ry = 0;
  for (const p of pads) {
    const y = p.mapping === 'standard' ? (p.axes[3] ?? 0) : 0;
    if (Math.abs(y) > Math.abs(ry)) ry = y;
  }
  defiler(vitesseDuStick(ry), dt);
  let d: Direction | null = null;
  for (const p of pads) {
    for (const [i, dir] of CROIX) if (p.buttons[i]?.pressed) d = dir;
    d ??= directionDuStick(p.axes[0] ?? 0, p.axes[1] ?? 0);
  }
  const nouveaux = nouveauxAppuis(avant, maintenant);
  if (nouveaux.has(A)) appliquerManette('valider');
  if (nouveaux.has(B)) appliquerManette('retour');
  if (nouveaux.has(Y)) appuiY();
  if (nouveaux.has(LB)) appliquerManette('precedent');
  if (nouveaux.has(RB)) appliquerManette('suivant');
  // MS3b : Start n'agit que dans une fenêtre maison qui le prend (le clavier : valider) ; ailleurs, rien.
  if (nouveaux.has(START)) appuiStart();
  // Direction : un premier pas, puis la répétition après une pause (comme une touche tenue).
  if (d && d !== direction) {
    appliquerManette(d);
    prochaine = t + 380;
  } else if (d && t >= prochaine) {
    appliquerManette(d);
    prochaine = t + 130;
  }
  direction = d;
  avant = maintenant;
  boucle = requestAnimationFrame(lire);
}

/** Flèches du clavier : la même navigation géométrique (sauf dans un champ de saisie). */
function fleches(e: KeyboardEvent) {
  const dirs: Record<string, Direction> = { ArrowUp: 'haut', ArrowDown: 'bas', ArrowLeft: 'gauche', ArrowRight: 'droite' };
  const d = dirs[e.key];
  const cible = e.target as HTMLElement;
  if (!d || cible.tagName === 'INPUT' || cible.tagName === 'TEXTAREA' || cible.tagName === 'SELECT') return;
  e.preventDefault();
  appliquer(d);
}

/** `manette: false` : seulement les flèches du clavier (le menu en jeu reçoit la manette du cœur de Frogtend). */
export function demarrerManette(options: { manette?: boolean; boucle?: boolean } = {}) {
  if (taodbox.actif) return;
  taodbox.actif = true;
  enBoucle = options.boucle === true;
  // Les boutons déjà tenus au démarrage (la combinaison qui vient d'ouvrir le menu…) ne comptent pas.
  avant = appuyes(manettes());
  direction = null;
  derniereLecture = null;
  defiler(0, 0);
  parLaManette = [];
  parLeClavier = [];
  ecartees.clear();
  window.addEventListener('keydown', filtrerDoublons, true);
  window.addEventListener('keyup', filtrerDoublons, true);
  window.addEventListener('blur', oublierEcartees);
  window.addEventListener('keydown', fleches);
  if (options.manette !== false) boucle = requestAnimationFrame(lire);
}

export function arreterManette() {
  taodbox.actif = false;
  enBoucle = false;
  window.removeEventListener('keydown', filtrerDoublons, true);
  window.removeEventListener('keyup', filtrerDoublons, true);
  window.removeEventListener('blur', oublierEcartees);
  window.removeEventListener('keydown', fleches);
  if (boucle !== null) cancelAnimationFrame(boucle);
  boucle = null;
  derniereLecture = null;
  defiler(0, 0);
  defileDepuisSelection = null;
}
