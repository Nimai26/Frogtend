// ZR2 (contrat 1.76, besoin 93 ; ✅ Seb 22/12) : les RÉGLAGES CONSEILLÉS d'un jeu PC, côté interface — la logique seule
// (entrée du menu ⚙ Gérer, mots de chaque état, accord unique à cases, question avant de remettre comme avant celui d'un
// autre). Le cœur relit et revérifie tout : rien ici ne décide de ce qui est écrit. Au bureau ET au canapé : aucun
// chemin `C:\` (le cœur dit le lieu en mots), aucune saisie.

import type { BilanReglages, LigneReglage, PropositionReglage, ReglagesConseilles } from '$lib/api';
import { jourMois } from './optionsLancement';

/** Un réglage que l'accord peut appliquer (à proposer, ou laissé de côté avant : décoché). */
export function estProposable(x: PropositionReglage): boolean {
  return x.etat === 'a_proposer' || x.etat === 'refusee';
}

/** Un réglage posé par Frogtend (toujours en place, ou changé depuis). */
export function estPose(x: PropositionReglage): boolean {
  return x.etat === 'posee' || x.etat === 'change_depuis';
}

/** Les réglages que l'accord montre avec une case. */
export function proposables(r: ReglagesConseilles | null | undefined): PropositionReglage[] {
  return (r?.propositions ?? []).filter(estProposable);
}

/** L'entrée « 🔧 Réglages conseillés » de ⚙ Gérer : visible s'il y a au moins un réglage proposable, posé, ou qui attend
 * le premier lancement du jeu (ou si le fichier des réglages posés est abîmé). Lecture échouée (`null`) : l'entrée reste,
 * sans rien affirmer (« ? »). */
export function entreeReglagesVisible(r: ReglagesConseilles | null): boolean {
  if (r === null) return true;
  return r.abime || r.propositions.some((x) => estProposable(x) || estPose(x) || x.etat === 'dossier_absent' || x.etat === 'impossible');
}

const pluriel = (n: number, mot: string) => `${n} ${mot}${n > 1 ? 's' : ''}`;

/** Le détail de l'entrée : « 2 conseillés » (seulement les ⭐ conseillés à proposer), sinon « 1 au choix » ;
 * « 1 appliqué » ; « ? » quand la lecture a échoué (jamais « aucun » sans le savoir). */
export function detailReglages(r: ReglagesConseilles | null): string {
  if (!r) return '?';
  if (r.abime) return 'fichier abîmé';
  const aProposer = r.propositions.filter((x) => x.etat === 'a_proposer');
  const conseilles = aProposer.filter((x) => x.conseille).length;
  const auChoix = aProposer.length - conseilles;
  const p = r.propositions.filter(estPose).length;
  const proposes = conseilles ? pluriel(conseilles, 'conseillé') : auChoix ? `${auChoix} au choix` : '';
  const morceaux = [proposes, p ? pluriel(p, 'appliqué') : ''].filter(Boolean);
  if (morceaux.length) return morceaux.join(' · ');
  if (r.propositions.some((x) => x.etat === 'dossier_absent')) return 'lance le jeu une fois';
  const refuses = r.propositions.filter((x) => x.etat === 'refusee').length;
  if (refuses) return `${refuses} laissé${refuses > 1 ? 's' : ''} de côté`;
  // Seulement des réglages qui ne peuvent pas s'appliquer ici : pourquoi (le premier motif).
  const impossible = r.propositions.find((x) => x.etat === 'impossible');
  if (impossible) return impossible.motif ?? 'ne peut pas s’appliquer ici';
  return 'aucun à proposer';
}

/** « ⭐ conseillé » ou « au choix », EN MOTS (jamais une couleur seule). */
export function libelleConseil(x: PropositionReglage): string {
  return x.conseille ? '⭐ conseillé' : 'au choix';
}

/** La source en mots (« source : PCGamingWiki ») et la version vérifiée (« vérifié sur GOG v1.04 ») ; jamais une adresse. */
export function libelleSource(x: PropositionReglage): string {
  return [x.source_nom?.trim() ? `source : ${x.source_nom.trim()}` : '', x.verifie_sur?.trim() ? `vérifié sur ${x.verifie_sur.trim()}` : ''].filter(Boolean).join(' · ');
}

/** Qui a appliqué un réglage posé : rien (moi), « par Léa », « par un profil qui n'est plus sur ce PC ». */
function parQui(x: PropositionReglage): string {
  if (x.de_moi) return '';
  return x.auteur ? ` par ${x.auteur}` : ' par un profil qui n’est plus sur ce PC';
}

/** « plus conseillé par Firehouse » pour un réglage appliqué que Firehouse ne sert plus (rien quand Firehouse ne répond
 * pas : on ne sait pas). */
function plusServi(x: PropositionReglage, injoignable: boolean): string {
  return x.plus_servi && !injoignable ? ' — plus conseillé par Firehouse' : '';
}

/** Ce que la ligne dit de son état (`''` : à proposer, sans rien de plus). `injoignable` : Firehouse n'a pas répondu. */
export function libelleEtat(x: PropositionReglage, injoignable = false): string {
  const jour = jourMois(x.posee_le);
  switch (x.etat) {
    case 'posee':
      return `✅ appliqué${jour ? ` le ${jour}` : ''}${parQui(x)}${plusServi(x, injoignable)}`;
    case 'change_depuis':
      return `✏ appliqué${jour ? ` le ${jour}` : ''}${parQui(x)}, puis changé depuis : « Remettre comme avant » ne touchera pas à ce qui a changé${plusServi(x, injoignable)}`;
    case 'refusee':
      return 'tu l’as laissé de côté (tu peux le reprendre)';
    case 'pas_pour_ta_copie':
      // Une phrase (pas installé, émulateur) se dit telle quelle ; un nom de boutique entre parenthèses.
      if (x.motif?.trim().endsWith('.')) return x.motif.trim();
      return x.motif ? `Pas pour ta copie (${x.motif})` : 'Pas pour ta copie';
    case 'pas_pour_ta_version':
      return x.motif && x.motif !== 'inconnue' ? `Pas pour ta version (${x.motif})` : 'Frogtend ne connaît pas la version de ton jeu';
    case 'dossier_absent':
      return '📂 Lance le jeu une fois : son dossier de réglages n’existe pas encore';
    case 'deja_ainsi':
      return '✅ ton jeu est déjà réglé ainsi';
    case 'pas_encore_gere':
      return 'pas encore géré par Frogtend';
    case 'impossible':
      return x.motif ? `⚠ ${x.motif}` : '⚠ Frogtend ne peut pas appliquer ce réglage ici';
    default:
      return x.motif ? `⚠ ${x.motif}` : '';
  }
}

/** La ligne n'est pas proposable ici (copie, version, pas encore géré, dossier absent) : estompée, sans focus. */
export function reglageGrise(x: PropositionReglage): boolean {
  return x.etat === 'pas_pour_ta_copie' || x.etat === 'pas_pour_ta_version' || x.etat === 'pas_encore_gere' || x.etat === 'dossier_absent' || x.etat === 'impossible';
}

/** La mention d'un réglage appliqué dont Firehouse sert une version plus récente (`null` : rien à dire). */
export function mentionMiseAJour(x: PropositionReglage): string | null {
  return x.mise_a_jour && estPose(x) ? '🔄 Firehouse a mis à jour ce réglage : remets-le comme avant, puis réapplique-le.' : null;
}

/** Une ligne du détail : « Fichier : Skyrim.ini (Mes documents ▸ My Games ▸ …) — ligne sIntroSequence : aujourd'hui « 1 »
 * → « 0 » » ; « absente », « le fichier sera créé ». Jamais un chemin `C:\`. */
export function ligneDetail(l: LigneReglage): string {
  const avant = l.actuelle === null ? 'absente' : `« ${l.actuelle} »`;
  const section = l.section ? ` (section ${l.section})` : '';
  return `Fichier : ${l.fichier} (${l.lieu}) — ligne ${l.cle}${section} : aujourd’hui ${avant} → « ${l.valeur} »${l.fichier_present ? '' : ' ; le fichier sera créé'}`;
}

/** La phrase des réglages rangés dans « Mes documents » (ils valent pour tout ce compte Windows). */
export const PHRASE_DOCUMENTS = '💻 Certains de ces réglages sont rangés dans « Mes documents » : ils valent pour tout ce compte Windows, quel que soit le profil Frogtend.';

/** L'accord UNIQUE à cases (conseillés à proposer pré-cochés ; un laissé de côté avant : décoché). Les effets annoncés,
 * l'anti-triche et « Mes documents » y sont dits en alertes ; le fichier et la valeur avant → après sont dans
 * « 📋 Voir le détail » ; le focus d'office va sur « Annuler ». */
export function accordReglages(titreJeu: string, r: ReglagesConseilles) {
  const liste = proposables(r);
  const alertes: string[] = [];
  if (r.anti_triche) alertes.push(r.anti_triche);
  for (const x of liste) if (x.effets_fr.length) alertes.push(`⚠ ${x.titre_fr} : ${x.effets_fr.join(' ; ')}`);
  if (liste.some((x) => x.lignes.some((l) => l.documents))) alertes.push(PHRASE_DOCUMENTS);
  for (const x of liste) for (const l of x.lignes) if (l.probleme) alertes.push(`⚠ ${x.titre_fr} : ${l.probleme}`);
  return {
    /** Les réglages montrés avec une case, et la révision montrée : le oui porte sur ce contenu-là. */
    montres: liste.map((x) => [x.cle_reglage, x.revision] as [string, number]),
    titre: '🔧 Réglages conseillés par Firehouse',
    lignes: [`Appliquer ces réglages à « ${titreJeu} » ? Une copie de chaque fichier est gardée, et tu pourras tout remettre comme avant ici.`],
    alertes,
    elements: liste.map((x) => ({
      valeur: x.cle_reglage,
      libelle: x.titre_fr,
      detail: [libelleConseil(x), x.etat === 'refusee' ? 'laissé de côté avant' : ''].filter(Boolean).join(' · '),
      coche: x.etat === 'a_proposer' && x.conseille,
    })),
    detail: liste.flatMap((x) => x.lignes.map((l) => `${x.titre_fr} — ${ligneDetail(l)}`)),
    libelleValider: '✅ Appliquer',
    focusAnnuler: true,
    libelleGroupe: 'Les réglages à appliquer',
  };
}

/** La question avant de remettre comme avant le réglage appliqué par un AUTRE profil ; `null` : le mien, sans question. */
export function questionRetrait(x: PropositionReglage): string | null {
  if (x.de_moi) return null;
  const qui = x.auteur ?? 'un profil qui n’est plus sur ce PC';
  const portee = x.lignes.some((l) => l.documents) ? 'tout ce compte Windows' : 'tout ce PC';
  return `Remettre comme avant « ${x.titre_fr} », appliqué par ${qui} ? Il vaut pour ${portee}.`;
}

/** Ce que la fenêtre dit après une pose ou un retrait (`null` : rien de notable). */
export function phraseBilan(b: BilanReglages | null | undefined, sorte: 'pose' | 'retrait'): string | null {
  if (!b) return null;
  const p: string[] = [];
  const n = (k: number, un: string, plusieurs: string) => (k > 1 ? plusieurs.replace('#', String(k)) : un);
  if (sorte === 'pose') {
    if (b.posees) p.push(`✅ ${pluriel(b.posees, 'réglage')} ${b.posees > 1 ? 'appliqués' : 'appliqué'}.`);
    if (b.refusees) p.push(n(b.refusees, '1 réglage laissé de côté : il ne sera reproposé que s’il change.', '# réglages laissés de côté : ils ne seront reproposés que s’ils changent.'));
    if (b.changees) p.push(n(b.changees, '1 réglage a changé chez Firehouse depuis ton accord : relis-le avant de l’appliquer.', '# réglages ont changé chez Firehouse depuis ton accord : relis-les avant de les appliquer.'));
    if (b.impossibles) p.push(n(b.impossibles, '⚠ 1 réglage n’a pas pu être appliqué : rien n’y est fait.', '⚠ # réglages n’ont pas pu être appliqués : rien n’y est fait.'));
    if (b.ecartees) p.push(n(b.ecartees, '1 réglage n’était plus proposé : rien n’y est fait.', '# réglages n’étaient plus proposés : rien n’y est fait.'));
  } else {
    if (b.remises) p.push(`↩ ${pluriel(b.remises, 'ligne')} remise${b.remises > 1 ? 's' : ''} comme avant.`);
    if (b.laissees) p.push(n(b.laissees, '1 ligne avait changé depuis : Frogtend n’y a pas touché.', '# lignes avaient changé depuis : Frogtend n’y a pas touché.'));
    if (b.gardees_mod) p.push(n(b.gardees_mod, '1 ligne est gardée : un mod installé en a besoin.', '# lignes sont gardées : un mod installé en a besoin.'));
  }
  return p.length ? p.join(' ') : null;
}

/** Ce que la fenêtre dit sous son titre. */
export const PHRASE_INTRO =
  'Des lignes des fichiers de réglages du jeu, conseillées par des sites de référence et relues par Firehouse (passer les vidéos du début…). Rien n’est changé sans ton oui, et tout se remet comme avant d’ici.';

/** Firehouse n'a pas répondu à temps : dit en une ligne discrète (jamais en silence). */
export const PHRASE_INJOIGNABLE = 'Firehouse ne répond pas : ses réglages conseillés reviendront plus tard. Ceux déjà appliqués restent ici, et se remettent comme avant.';

/** Firehouse a refusé le jeton de ce profil (401). */
export const PHRASE_JETON = 'Firehouse a refusé le jeton de ce profil : ses réglages conseillés reviendront quand il sera renouvelé. Ceux déjà appliqués restent ici, et se remettent comme avant.';

/** La lecture des réglages a échoué entièrement (même ceux de ce PC). */
export const PHRASE_ILLISIBLE = 'Frogtend n’a pas pu lire les réglages de ce jeu : réessaie dans un instant.';

/** Ce que la fenêtre dit quand Firehouse n'a pas servi la liste (`null` : il l'a servie). */
export function phraseInjoignable(r: ReglagesConseilles | null, injoignable: boolean): string | null {
  if (!r) return injoignable ? PHRASE_INJOIGNABLE : PHRASE_ILLISIBLE;
  if (r.jeton_refuse) return PHRASE_JETON;
  // Pas une panne du réseau (jeu inconnu de Firehouse pour ce profil, erreur sur ce PC) : le vrai motif.
  if (r.motif_injoignable) return r.motif_injoignable;
  return r.injoignable ? PHRASE_INJOIGNABLE : null;
}

/** Le fichier des réglages posés est abîmé : rien n'est posé ni retiré. */
export const PHRASE_ABIME =
  '⚠ Le fichier des réglages appliqués à ce jeu est abîmé : Frogtend n’applique ni ne remet plus rien, et les mods qui touchent ces fichiers attendent. « Mettre ce fichier de côté » le range à part (jamais effacé) pour repartir à neuf.';

/** La question avant de mettre de côté le fichier abîmé (ce qui reste dans le jeu est dit). */
export const QUESTION_DE_COTE =
  'Mettre de côté le fichier abîmé des réglages appliqués ? Il est gardé à part, jamais effacé. Les réglages déjà appliqués restent dans les fichiers du jeu : Frogtend ne pourra plus les remettre comme avant tout seul (une copie de chaque fichier d’avant reste gardée).';

export const LIBELLE_DE_COTE = '🗂 Mettre ce fichier de côté';

/** Les libellés des boutons. */
export const LIBELLE_APPLIQUER = '✅ Appliquer des réglages…';
export const LIBELLE_REMETTRE = '↩ Remettre comme avant';
