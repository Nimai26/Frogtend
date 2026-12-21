// ZR1-d et ZR1-e (✅ Seb 18/12) : les OPTIONS DE LANCEMENT d'un jeu PC, côté interface — la logique seule (règle de
// sûreté dite AVANT l'envoi, mots de la liste, focus après un retrait, avis après ▶ Jouer). Le cœur revalide tout :
// cette règle-ci ne sert qu'à dire l'erreur tout de suite, en français.

import type { ListeOptionsLancement, OptionLancement, PropositionLancement, PropositionsLancement, RisqueTriche } from '$lib/api';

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

/** Qui a posé l'option : « posée par toi », « posée par Léa », « posée par Frogtend » ; ZR1-f1 : « posée par Frogtend
 * (proposée par Firehouse, le 21/12) ». */
export function quiAPose(o: OptionLancement): string {
  if (o.origine === 'frogtend') {
    if (!o.proposee_par_firehouse) return 'posée par Frogtend';
    const jour = jourMois(o.date);
    return `posée par Frogtend (proposée par Firehouse${jour ? `, le ${jour}` : ''})`;
  }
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

/** La date d'une option (secondes depuis 1970) en « JJ/MM » ; illisible : rien. */
export function jourMois(secondes: string | null | undefined): string {
  const n = Number(secondes);
  if (!Number.isFinite(n) || n <= 0) return '';
  const d = new Date(n * 1000);
  const deux = (x: number) => String(x).padStart(2, '0');
  return `${deux(d.getDate())}/${deux(d.getMonth() + 1)}`;
}

/** ZR1-f1 : une proposition que l'accord peut ajouter (à proposer, ou refusée avant : décochée). */
export function estProposable(x: PropositionLancement): boolean {
  return x.etat === 'a_proposer' || x.etat === 'refusee';
}

/** ZR1-f1 : les propositions que l'accord montre avec une case. */
export function proposables(p: PropositionsLancement | null | undefined): PropositionLancement[] {
  return (p?.propositions ?? []).filter(estProposable);
}

/** ZR1-f1 : combien d'options Firehouse propose (pas encore ajoutées, jamais refusées). */
export function nombreProposees(p: PropositionsLancement | null | undefined): number {
  return (p?.propositions ?? []).filter((x) => x.etat === 'a_proposer').length;
}

/** S1 (relecture du 18/12) : l'entrée « ⌨ Options de lancement » de ⚙ Gérer n'apparaît que si le jeu a au moins une
 * option, si le mode avancé du profil est allumé, ou si le fichier est abîmé (pour pouvoir le mettre de côté) ; ZR1-f1 :
 * AUSSI si Firehouse propose au moins une option applicable à cette copie. Liste illisible (`null`) : l'entrée reste,
 * sans rien affirmer (« ? »). */
export function entreeOptionsVisible(l: ListeOptionsLancement | null, p: PropositionsLancement | null = null): boolean {
  return l === null || l.options.length > 0 || l.mode_avance || l.abime || proposables(p).length > 0;
}

/** Le détail de l'entrée du menu ⚙ Gérer : les options (les premières), « aucune », ou « ? » quand la lecture a
 * échoué (jamais « aucune » sans le savoir) ; ZR1-f1 : « 1 proposée » quand Firehouse en propose. */
export function detailOptions(l: ListeOptionsLancement | null, p: PropositionsLancement | null = null): string {
  if (!l) return '?';
  if (l.abime) return 'fichier abîmé';
  const n = nombreProposees(p);
  const proposees = n ? `${n} proposée${n > 1 ? 's' : ''}` : '';
  const valeurs = l.options.map((o) => o.valeur);
  if (!valeurs.length) return proposees || (l.applicable ? 'aucune' : 'aucune (pas possible pour ce jeu)');
  const montrees = valeurs.slice(0, 3).join(' ');
  const options = valeurs.length > 3 ? `${montrees} … (${valeurs.length})` : montrees;
  return proposees ? `${options} · ${proposees}` : options;
}

/** ZR1-f1 : « ⭐ conseillée » ou « au choix », EN MOTS (jamais une couleur seule). */
export function libelleConseil(x: PropositionLancement): string {
  return x.conseille ? '⭐ conseillée' : 'au choix';
}

/** ZR1-f1 : ce que la ligne dit de son état (`''` : à proposer, rien de plus). */
export function libelleEtatProposition(x: PropositionLancement): string {
  switch (x.etat) {
    case 'posee': {
      const jour = jourMois(x.posee_le);
      return `✅ ajoutée au démarrage${jour ? ` le ${jour}` : ''}`;
    }
    case 'refusee':
      return 'tu l’as laissée de côté (tu peux la reprendre)';
    case 'pas_pour_ta_copie':
      return x.motif ? `Pas pour ta copie (${x.motif})` : 'Pas pour ta copie';
    case 'pas_pour_ta_version':
      // Relecture M1 : une version inconnue est dite comme telle (pas « (inconnue) »).
      return x.motif ? `Pas pour ta version (${x.motif})` : 'Frogtend ne connaît pas la version de ton jeu';
    default:
      return '';
  }
}

/** ZR1-f1 : la ligne n'est pas pour cette copie ou cette version (grisée, sans focus). */
export function propositionGrisee(x: PropositionLancement): boolean {
  return x.etat === 'pas_pour_ta_copie' || x.etat === 'pas_pour_ta_version';
}

/** ZR1-f1 : la source d'une proposition, en mots (« pcgamingwiki ») ; rien : `''`. */
export function libelleSource(x: PropositionLancement): string {
  return x.source_nom?.trim() ? `source : ${x.source_nom.trim()}` : '';
}

/** Relecture I3 : Firehouse n'a pas répondu à temps ; la fenêtre le dit en une ligne discrète (jamais en silence). */
export const PHRASE_PROPOSITIONS_INJOIGNABLES = 'Firehouse ne répond pas : ses options proposées reviendront plus tard.';

/** Le libellé du bouton qui ouvre l'accord des propositions. */
export const LIBELLE_AJOUTER_PROPOSEES = '✅ Ajouter au lancement…';

/** ZR1-f1 : l'accord UNIQUE à cases des options proposées (conseillées à proposer pré-cochées ; une refusée avant :
 * décochée). Les pertes annoncées (`effets_fr`) et l'anti-triche y sont dits en alertes ; le focus d'office va sur
 * « Annuler » (jamais sur « Ajouter » ni sur une case). */
export function accordPropositions(titreJeu: string, p: PropositionsLancement, antiTriche: string | null) {
  const liste = proposables(p);
  const alertes: string[] = [];
  if (antiTriche) alertes.push(antiTriche);
  for (const x of liste) if (x.effets_fr.length) alertes.push(`⚠ ${x.argument} : ${x.effets_fr.join(' ; ')}`);
  return {
    titre: '⌨ Options proposées par Firehouse',
    lignes: [`Ajouter ces options au démarrage de « ${titreJeu} » ? Tu pourras les retirer ici.`],
    alertes,
    elements: liste.map((x) => ({
      valeur: x.argument,
      // Relecture M2 : le titre en français d'abord, l'argument ensuite.
      libelle: `${x.titre_fr} (${x.argument})`,
      detail: [libelleConseil(x), x.etat === 'refusee' ? 'laissée de côté avant' : ''].filter(Boolean).join(' · '),
      coche: x.etat === 'a_proposer' && x.conseille,
    })),
    libelleValider: '✅ Ajouter',
    focusAnnuler: true,
  };
}

/** ZR1-f1 (point 6) : dans l'accord d'un mod qui porte `options_liees`, une ligne par option demandée — avec une case
 * (cochée seulement si l'option est conseillée) quand elle peut être ajoutée à cette copie, sinon une ligne qui dit que
 * le mod sera posé sans elle. `proposees` : les options montrées avec une case (passées au cœur avec les cochées).
 * `alertes` : les pertes annoncées (`effets_fr`) des options à case, comme dans `accordPropositions` ; `focusAnnuler` :
 * vrai dès qu'une alerte est dite ou qu'une case est cochée d'office (le focus ne tombe jamais sur « Installer »). */
export function elementsOptionsLiees(liees: readonly string[] | null | undefined, p: PropositionsLancement | null) {
  const elements: { valeur: string; libelle: string; detail?: string; coche: boolean | null }[] = [];
  const proposees: string[] = [];
  const alertes: string[] = [];
  const vues = new Set<string>();
  for (const brut of liees ?? []) {
    const a = typeof brut === 'string' ? brut.trim() : '';
    if (!a || vues.has(a.toLowerCase())) continue;
    vues.add(a.toLowerCase());
    const x = (p?.propositions ?? []).find((y) => y.argument.toLowerCase() === a.toLowerCase());
    const debut = `Ce mod demande aussi l’option ${x?.argument ?? a} au lancement${x ? ` (${x.titre_fr})` : ''}`;
    if (x && estProposable(x)) {
      elements.push({ valeur: x.argument, libelle: debut, detail: libelleConseil(x), coche: x.etat === 'a_proposer' && x.conseille });
      proposees.push(x.argument);
      if (x.effets_fr.length) alertes.push(`⚠ ${x.argument} : ${x.effets_fr.join(' ; ')}`);
    } else if (x?.etat === 'posee') {
      elements.push({ valeur: x.argument, libelle: `${debut} : elle y est déjà.`, coche: null });
    } else {
      elements.push({ valeur: a, libelle: `${debut} : le mod sera posé, mais l’option ne pourra pas être ajoutée.`, detail: p?.phrase ?? undefined, coche: null });
    }
  }
  return { elements, proposees, alertes, focusAnnuler: alertes.length > 0 || elements.some((e) => e.coche === true) };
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
  'Des mots ajoutés au démarrage du jeu (ex. -nomovies pour passer les vidéos du début). Firehouse en propose ; aucune n’est ajoutée sans ton oui. Un connaisseur peut en ajouter.';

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
  if (o.origine === 'frogtend')
    return `Retirer « ${o.valeur} », posée par Frogtend ? Elle vaut pour tout ce PC, et Frogtend ne la remettra pas${o.proposee_par_firehouse ? ' (Firehouse ne la reproposera que si elle change)' : ''}.`;
  if (o.de_moi) return null;
  const qui = o.auteur ?? 'un profil qui n’est plus sur ce PC';
  return `Retirer « ${o.valeur} », posée par ${qui} ? Elle vaut pour tout ce PC.`;
}
