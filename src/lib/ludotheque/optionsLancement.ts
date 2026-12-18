// ZR1-d et ZR1-e (✅ Seb 18/12) : les OPTIONS DE LANCEMENT d'un jeu PC, côté interface — la logique seule (règle de
// sûreté dite AVANT l'envoi, mots de la liste, focus après un retrait, avis après ▶ Jouer). Le cœur revalide tout :
// cette règle-ci ne sert qu'à dire l'erreur tout de suite, en français.

import type { ListeOptionsLancement, OptionLancement, RisqueTriche } from '$lib/api';

/** Au plus ce nombre de caractères (le cœur dit le sien dans la liste : `longueur_max`). */
export const LONGUEUR_MAX = 64;

/** Un caractère permis : lettres sans accent, chiffres, et - _ = . : + / (le miroir de `caractere_permis` du cœur). */
const PERMIS = /^[A-Za-z0-9\-_=.:+\/]$/;

/** Pourquoi cette option n'est pas acceptée (`null` : elle l'est). Le miroir de `valider` du cœur. */
export function verifierOption(v: string, longueurMax = LONGUEUR_MAX): string | null {
  if (v.length === 0) return 'L’option est vide.';
  const cars = [...v];
  if (cars.length > longueurMax) return `Une option fait au plus ${longueurMax} caractères.`;
  const c = cars.find((x) => !PERMIS.test(x));
  if (c === undefined) return null;
  if (c === ' ' || c === '\t') return 'Une option ne contient pas d’espace : ajoute-les une par une.';
  if (c === '\n' || c === '\r') return 'Une option tient sur une seule ligne.';
  if (c === '"' || c === "'") return 'Une option ne contient pas de guillemet.';
  if (/\s|\p{Cc}/u.test(c)) return 'Une option ne contient pas de caractère invisible.';
  return `Le caractère « ${c} » n’est pas permis dans une option (seulement des lettres sans accent, des chiffres et - _ = . : + /).`;
}

/** Qui a posé l'option : « posée par toi », « posée par Léa », « posée par Frogtend ». */
export function quiAPose(o: OptionLancement): string {
  if (o.origine === 'frogtend') return 'posée par Frogtend';
  if (o.de_moi) return 'posée par toi';
  return o.auteur ? `posée par ${o.auteur}` : 'posée par un profil qui n’est plus sur ce PC';
}

/** La date d'une option (secondes depuis 1970) : « le 18/12/2026 » ; illisible : rien. */
export function dateOption(secondes: string): string {
  const n = Number(secondes);
  if (!Number.isFinite(n) || n <= 0) return '';
  const d = new Date(n * 1000);
  const deux = (x: number) => String(x).padStart(2, '0');
  return `le ${deux(d.getDate())}/${deux(d.getMonth() + 1)}/${d.getFullYear()}`;
}

/** S1 (relecture du 18/12) : l'entrée « ⌨ Options de lancement » de ⚙ Gérer n'apparaît que si le jeu a au moins une
 * option, si le mode avancé du profil est allumé, ou si le fichier est abîmé (pour pouvoir le mettre de côté). Liste
 * illisible (`null`) : l'entrée reste, sans rien affirmer (« ? »). */
export function entreeOptionsVisible(l: ListeOptionsLancement | null): boolean {
  return l === null || l.options.length > 0 || l.mode_avance || l.abime;
}

/** Le détail de l'entrée du menu ⚙ Gérer : les options (les premières), « aucune », ou « ? » quand la lecture a
 * échoué (jamais « aucune » sans le savoir). */
export function detailOptions(l: ListeOptionsLancement | null): string {
  if (!l) return '?';
  if (l.abime) return 'fichier abîmé';
  const valeurs = l.options.map((o) => o.valeur);
  if (!valeurs.length) return l.applicable ? 'aucune' : 'aucune (pas possible pour ce jeu)';
  const montrees = valeurs.slice(0, 3).join(' ');
  return valeurs.length > 3 ? `${montrees} … (${valeurs.length})` : montrees;
}

/** La ligne qui prend le focus après le retrait de la ligne `retiree` : sa voisine (celle qui prend sa place, sinon la
 * précédente) ; `null` s'il n'en reste aucune (le focus va alors au bouton suivant). */
export function ligneApresRetrait(retiree: number, restantes: number): number | null {
  if (restantes <= 0) return null;
  return Math.min(retiree, restantes - 1);
}

/** Le nom de secours du cœur pour un anti-triche sans nom : jamais dit entre parenthèses. */
const SANS_NOM = 'un anti-triche';

/** L2 : la phrase dite AVANT d'ajouter (sans bloquer), d'après le risque du cœur (`cheatengine_risque` : détection
 * locale ET Firehouse). Inconnu ou illisible (`null`) : on le dit aussi. Rien : `null`. */
export function phraseAntiTricheOption(r: RisqueTriche | null): string | null {
  if (!r || (r.inconnu && !r.anti_triche)) return '⚠ Frogtend n’a pas pu vérifier si ce jeu est protégé contre la triche : à réserver au jeu hors ligne en cas de doute.';
  if (!r.anti_triche) return null;
  const nom = r.anti_triche.trim();
  return `⚠ Ce jeu est protégé contre la triche${nom && nom !== SANS_NOM ? ` (${nom})` : ''} : une option de lancement peut y être vue comme une triche en ligne. À réserver au jeu hors ligne.`;
}

/** U4 : ce que la fenêtre dit sous son titre. */
export const PHRASE_INTRO =
  'Des mots ajoutés au démarrage du jeu (ex. -nomovies pour passer les vidéos du début). Frogtend les pose seul quand il le faut ; un connaisseur peut en ajouter.';

/** L7 : dit dès qu'il y a des options. */
export const PHRASE_GARDEES = 'Si tu retires le jeu, ses options sont gardées et reviendront s’il est réinstallé.';

/** L1 : le libellé de l'action permise à tous quand le fichier est abîmé. */
export const LIBELLE_REPARTIR = '🧹 Mettre le fichier abîmé de côté et repartir à neuf';

/** Ce que la fenêtre dit en tête : pourquoi les options ne s'appliquent pas, un fichier abîmé. */
export function phrasesEnTete(l: ListeOptionsLancement): string[] {
  const p: string[] = [];
  if (!l.applicable && l.motif) p.push(l.motif);
  if (l.abime)
    p.push('⚠ Le fichier des options de lancement de ce PC est abîmé : aucune option n’est appliquée. Tu peux le mettre de côté (il est gardé, jamais effacé) et repartir à neuf.');
  return p;
}

/** Peut-on ajouter (mode avancé allumé, options applicables, pas encore le maximum) ? */
export function ajoutPossible(l: ListeOptionsLancement): boolean {
  return l.mode_avance && l.applicable && l.options.length < l.max;
}

/** U5 : la phrase quand le mode avancé est éteint (au canapé, le profil ne se règle qu'au bureau). */
export function phraseModeAvance(canape: boolean): string {
  return `Pour ajouter tes propres options, allume 🧪 Mode avancé dans ⚙ Réglages ▸ 👤 Mon profil${canape ? ' (au bureau)' : ''}.`;
}

/** Les mots fixes des avis rendus par le cœur après ▶ Jouer (`options_lancement::AVIS_*`). */
export type AvisOptions = 'options_ignorees' | 'options_non_appliquees' | 'options_deja_lancee' | 'options_fichier_abime';

/** U3 : la phrase COURTE d'un avis (un toast recouvert par le jeu ne se lit pas long) ; `null` : mot inconnu. */
export function phraseAvisOptions(avis: string, titre: string, canape: boolean): string | null {
  const voir = canape ? '(voir Ⓨ ▸ ⚙)' : '(voir ⚙ Gérer le jeu)';
  switch (avis) {
    case 'options_non_appliquees':
      return `⌨ « ${titre} » lancé sans ses options de lancement ${voir}`;
    case 'options_ignorees':
      return `⌨ « ${titre} » lancé sans certaines de ses options de lancement ${voir}`;
    case 'options_fichier_abime':
      return `⌨ Fichier des options abîmé : « ${titre} » lancé sans elles ${voir}`;
    case 'options_deja_lancee':
      return `⌨ « ${titre} » était déjà ouvert : ses options de lancement serviront la prochaine fois`;
    default:
      return null;
  }
}

/** U2 : la question avant de retirer l'option d'un AUTRE (un autre profil, ou Frogtend) ; `null` : la mienne, sans
 * question. */
export function questionRetrait(o: OptionLancement): string | null {
  if (o.origine === 'frogtend') return `Retirer « ${o.valeur} », posée par Frogtend ? Elle vaut pour tout ce PC, et Frogtend ne la remettra pas.`;
  if (o.de_moi) return null;
  const qui = o.auteur ?? 'un profil qui n’est plus sur ce PC';
  return `Retirer « ${o.valeur} », posée par ${qui} ? Elle vaut pour tout ce PC.`;
}
