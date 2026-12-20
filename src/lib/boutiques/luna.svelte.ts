// Les offres d'Amazon Prime, sur Luna (lot LU1 : LECTURE SEULE). Depuis 2026, Prime Gaming a déménagé sous Luna ;
// Frogtend lit la liste « Récupérez des jeux » dans une fenêtre CACHÉE (navigateur du profil), garde la dernière liste
// PAR PROFIL et l'affiche tout de suite, puis la relit. Décisions de Seb (19/12) : une PAGE à part (bureau
// `/boutiques/luna`, canapé `/taodbox/luna`) ; la connexion à Amazon au BUREAU seulement. Lot LU2a (20/12) :
// « Récupérer » UNE offre Amazon, ou Epic dont le compte est déjà relié (fenêtre cachée, un seul clic, succès prouvé
// par la fiche rechargée) ; pastille « Epic ? » supposée d'après l'adresse, pleine une fois confirmée. GOG, Legacy,
// « Tout prendre » et le passage programmé viendront au lot LU2b : leurs boutons disent « bientôt ».
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type LectureLuna, type ListeLuna, type OffreLuna, type ResultatLuna } from '$lib/api';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { noterConnexion } from '$lib/boutiques/gratuits.svelte';
import { toujoursLeMeme } from './jeu-boutique';

/** Ce que la ligne d'état dit. `inconnu` : rien de lu pendant cette ouverture de Frogtend ; `erreur` : le cœur a refusé. */
export type EtatLuna = 'inconnu' | 'lecture' | LectureLuna['etat'] | 'erreur';

/** Lot LU2a : où en est la récupération d'une offre (par son adresse) : en cours, ou son dernier résultat. */
export type EtatRecuperation = 'en_cours' | ResultatLuna | 'erreur';

export const luna = $state<{
  /** Le profil à qui appartiennent `liste` et `etat` (jamais montrés à un autre profil). */
  profil: string | null;
  liste: ListeLuna | null;
  etat: EtatLuna;
  /** Le motif d'un refus du cœur (`erreur`). */
  motif: string | null;
  /** Pendant une lecture : le nombre de cartes vues jusqu'ici (progrès de la page), `null` avant le premier. */
  cartes: number | null;
  /** Lot LU2a : les récupérations de CE profil, par adresse d'offre (gardées dans le module : la page partie puis
   * revenue les remontre). */
  recup: Record<string, EtatRecuperation>;
  /** Le nombre de clics faits sur « Obtenir le jeu » par la dernière récupération de chaque offre (0 ou 1). */
  recupClics: Record<string, number>;
  /** La dernière récupération lancée (adresse et titre), annoncée par la ligne d'état ; oubliée par une relecture. */
  derniere: { lien: string; titre: string; boutique: 'amazon' | 'epic' | 'gog' | 'legacy' | null } | null;
}>({ profil: null, liste: null, etat: 'inconnu', motif: null, cartes: null, recup: {}, recupClics: {}, derniere: null });

/** L'âge (en secondes) au-delà duquel la liste gardée est relue toute seule à l'ouverture de la page (6 h). En deçà,
 * la liste gardée est montrée telle quelle ; « 🔄 Relire » force toujours une lecture. */
export const AGE_RELECTURE_LUNA_S = 6 * 3600;

/** La page doit-elle relire les offres toute seule à son ouverture (pur, testé) ? Oui sans liste gardée, ou si elle a
 * plus de `AGE_RELECTURE_LUNA_S`. */
export function relectureNecessaire(l: ListeLuna | null, maintenantS = Date.now() / 1000): boolean {
  return !l || maintenantS - l.lu_le > AGE_RELECTURE_LUNA_S;
}

/** Le texte « bientôt » de « Tout prendre » (lot LU2b). */
export const MESSAGE_BIENTOT = '⏳ Bientôt : « Tout prendre » arrivera dans une prochaine version. Pour l’instant, récupère les offres une par une.';

/** Les trois sections de la page (pur, testé) : à récupérer (date limite la plus proche d'abord, puis sans date), à
 * jouer en nuage, déjà récupérés. Une offre d'état inconnu va avec « à récupérer » (Frogtend ne sait pas qu'elle est
 * prise). */
export function sectionsLuna(l: ListeLuna | null): { aRecuperer: OffreLuna[]; nuage: OffreLuna[]; recuperes: OffreLuna[] } {
  const offres = l?.offres ?? [];
  const parDate = (a: OffreLuna, b: OffreLuna) =>
    (a.date_limite ?? '9999').localeCompare(b.date_limite ?? '9999') || (a.etat === 'a_recuperer' ? 0 : 1) - (b.etat === 'a_recuperer' ? 0 : 1);
  return {
    aRecuperer: offres.filter((o) => o.etat === 'a_recuperer' || o.etat === 'inconnu').sort(parDate),
    nuage: offres.filter((o) => o.etat === 'jouer'),
    recuperes: offres.filter((o) => o.etat === 'recupere'),
  };
}

/** La pastille de boutique d'une offre (texte, aucun logo copié d'Amazon). Une boutique pas sûre n'a AUCUNE pastille
 * (« », plutôt qu'une pastille fausse : décision du 20/12, la pastille de Luna est dessinée dans l'image). */
export function libelleBoutique(b: OffreLuna['boutique']): string {
  return ({ amazon: 'Amazon', epic: 'Epic', gog: 'GOG', legacy: 'Legacy', luna: '☁ Luna' } as Record<string, string>)[b] ?? '';
}

// ───── Lot LU2a : la boutique d'une offre et la récupération ─────

type Boutique = 'amazon' | 'epic' | 'gog' | 'legacy';
const BOUTIQUES: readonly string[] = ['amazon', 'epic', 'gog', 'legacy'];
const NOMS: Record<Boutique, string> = { amazon: 'Amazon', epic: 'Epic', gog: 'GOG', legacy: 'Legacy' };

/** La boutique qui décide du bouton (pur, testé) : la CONFIRMÉE sur la fiche, sinon celle lue sur la carte (sûre),
 * sinon la supposée d'après l'adresse ; `null` sans indice (la même règle que le cœur, `boutique_effective`). */
export function boutiqueEffective(o: OffreLuna): Boutique | null {
  if (o.boutique_confirmee && BOUTIQUES.includes(o.boutique_confirmee)) return o.boutique_confirmee;
  if (BOUTIQUES.includes(o.boutique)) return o.boutique as Boutique;
  return o.boutique_supposee && BOUTIQUES.includes(o.boutique_supposee) ? o.boutique_supposee : null;
}

/** La pastille de boutique (pur, testé) : pleine quand elle est sûre (confirmée sur la fiche, ou lue sur la carte),
 * « Epic ? » en pointillés quand elle n'est que SUPPOSÉE d'après l'adresse, rien sans indice. */
export function pastilleBoutique(o: OffreLuna): { texte: string; supposee: boolean; masque: string | null } | null {
  if (o.boutique_confirmee && BOUTIQUES.includes(o.boutique_confirmee)) return { texte: NOMS[o.boutique_confirmee], supposee: false, masque: null };
  const sure = libelleBoutique(o.boutique);
  if (sure) return { texte: sure, supposee: false, masque: null };
  if (o.boutique_supposee && BOUTIQUES.includes(o.boutique_supposee)) {
    const nom = NOMS[o.boutique_supposee];
    // « Epic ? » est caché au lecteur d'écran (aria-hidden) : il lit ce texte masqué à la place.
    return { texte: `${nom} ?`, supposee: true, masque: `${nom} (boutique supposée d’après l’adresse)` };
  }
  return null;
}

/** Une offre Epic dont le compte Epic n'est pas relié à Amazon (vu sur sa fiche) : Frogtend ne relie jamais de compte. */
function epicNonRelie(o: OffreLuna): boolean {
  return !!o.epic_non_relie && boutiqueEffective(o) === 'epic';
}

/** Frogtend sait-il récupérer cette offre (pur, testé) ? À récupérer (ou d'état non reconnu), avec une adresse, et
 * d'une boutique Amazon ou Epic (sûre ou supposée : la fiche la confirme avant tout clic) — jamais une offre Epic dont
 * le compte n'est pas relié (le cœur la refuse aussi). */
export function recuperable(o: OffreLuna): boolean {
  const b = boutiqueEffective(o);
  return (o.etat === 'a_recuperer' || o.etat === 'inconnu') && !!o.lien && (b === 'amazon' || b === 'epic') && !epicNonRelie(o);
}

/** Le texte du bouton d'une offre que Frogtend ne récupère pas (pur, testé ; l'emoji 🎁 est à part, dans le bouton). */
export function texteNonRecuperable(o: OffreLuna): string {
  if (epicNonRelie(o)) return 'Sur Epic';
  const b = boutiqueEffective(o);
  return b === 'gog' ? 'GOG : bientôt' : b === 'legacy' ? 'Legacy : bientôt' : 'Bientôt';
}

/** Le nom accessible de ce bouton (pur, testé) : « Récupérer « X » (GOG, bientôt) ». */
export function ariaNonRecuperable(o: OffreLuna): string {
  const b = boutiqueEffective(o);
  const pourquoi = epicNonRelie(o) ? 'sur Epic, compte non relié' : b === 'gog' || b === 'legacy' ? `${NOMS[b]}, bientôt` : 'bientôt';
  return `Récupérer « ${o.titre} » (${pourquoi})`;
}

/** Ce que dit le toast au clic sur ce bouton (pur, testé). */
export function messageNonRecuperable(o: OffreLuna): string {
  if (epicNonRelie(o))
    return '🎁 Ce jeu se récupère sur Epic, et ton compte Epic n’est pas relié à Amazon. Frogtend ne relie jamais de compte à ta place : il ne récupère donc pas ce jeu.';
  const b = boutiqueEffective(o);
  if (b === 'gog' || b === 'legacy')
    return `⏳ Les offres ${NOMS[b]} arrivent dans une prochaine version de Frogtend. Pour l’instant, Frogtend ne les récupère pas.`;
  if (!o.lien) return 'Frogtend n’a pas trouvé l’adresse de cette offre : relis les offres, puis réessaie.';
  return '⏳ Frogtend ne sait pas encore de quelle boutique vient cette offre : il ne la récupère pas pour l’instant.';
}

/** Le texte d'une récupération qui a CLIQUÉ sans pouvoir prouver le résultat (relecture I2). */
export const TEXTE_CLIC_SANS_PREUVE =
  'Frogtend a cliqué « Obtenir le jeu » mais n’a pas pu vérifier le résultat : relis les offres pour voir si le jeu est récupéré.';

/** Le résultat d'une récupération en mots simples, et son ton (pur, testé). Jamais le nom d'un compte. Epic : « Envoyé
 * à Epic », jamais « dans ta bibliothèque » (Frogtend ne le voit pas). Après un clic (`clics` > 0), jamais « rien n'a
 * été récupéré » : seul un succès prouvé le dit, tout le reste dit que le résultat n'a pas pu être vérifié. */
export function texteRecuperation(
  r: EtatRecuperation,
  boutique: Boutique | null,
  canape = false,
  clics = 0,
): { texte: string; ton: 'ok' | 'warn' | 'neutre' } {
  if (clics > 0 && r !== 'en_cours' && r !== 'recupere' && r !== 'deja_recupere') return { texte: `⚠ ${TEXTE_CLIC_SANS_PREUVE}`, ton: 'warn' };
  switch (r) {
    case 'en_cours':
      return { texte: '⏳ Récupération…', ton: 'neutre' };
    case 'recupere':
      return { texte: boutique === 'epic' ? '✅ Envoyé à Epic' : '✅ Récupéré', ton: 'ok' };
    case 'deja_recupere':
      return { texte: '✅ Déjà récupéré', ton: 'ok' };
    case 'epic_non_relie':
      return { texte: 'Ce jeu se récupère sur Epic', ton: 'neutre' };
    case 'autre_boutique':
      return { texte: `Cette offre se récupère sur ${boutique ? NOMS[boutique] : 'une autre boutique'} : Frogtend ne sait pas encore le faire. Rien n’a été récupéré.`, ton: 'warn' };
    case 'expiree':
      return { texte: '⌛ Cette offre est terminée.', ton: 'warn' };
    case 'deconnecte':
      return { texte: canape ? '🔑 Connecte-toi à Amazon depuis le bureau : rien n’a été récupéré.' : '🔑 Tu n’es pas connecté à Amazon : rien n’a été récupéré.', ton: 'warn' };
    case 'page_changee':
      return { texte: '⚠ Frogtend ne reconnaît pas la page de cette offre : rien n’a été récupéré.', ton: 'warn' };
    case 'etape_inconnue':
      return { texte: '⚠ Luna a demandé une étape que Frogtend ne connaît pas encore : rien n’a été récupéré.', ton: 'warn' };
    case 'delai':
      return { texte: '⚠ Luna n’a pas répondu à temps : rien n’a été récupéré, réessaie dans un moment.', ton: 'warn' };
    case 'annule':
      return { texte: 'Récupération arrêtée : rien n’a été récupéré.', ton: 'neutre' };
    case 'hors_ligne':
      return { texte: '📴 Pas de connexion à Internet : rien n’a été récupéré.', ton: 'warn' };
    default:
      return { texte: '⛔ La récupération n’a pas pu se faire.', ton: 'warn' };
  }
}

/** La boutique d'une offre après sa récupération : celle de la liste à jour (confirmée), sinon celle d'avant. */
function boutiqueApres(o: OffreLuna, lien: string): Boutique | null {
  const a_jour = luna.liste?.offres.find((x) => x.lien === lien);
  return boutiqueEffective(a_jour ?? o);
}

/** Une récupération est-elle en cours pour le profil ouvert ? */
export function recuperationLunaEnCours(): boolean {
  return luna.profil === (etat.profilOuvert?.id ?? null) && Object.values(luna.recup).includes('en_cours');
}

/** Récupère UNE offre (fenêtre cachée, jamais montrée). Une seule à la fois, jamais pendant une lecture. Le résultat
 * reste dans le module (la page partie puis revenue le remontre) ; jamais montré à un autre profil. Rend le résultat,
 * ou `null` si rien n'est parti. */
export async function recupererOffreLuna(o: OffreLuna): Promise<EtatRecuperation | null> {
  const p = suivreLeProfil();
  const lien = o.lien;
  if (!p || !lien || !recuperable(o)) return null;
  if (luna.etat === 'lecture' || recuperationLunaEnCours()) return null;
  luna.recup = { ...luna.recup, [lien]: 'en_cours' };
  luna.recupClics = { ...luna.recupClics, [lien]: 0 };
  luna.derniere = { lien, titre: o.titre, boutique: boutiqueEffective(o) };
  /** Relecture I6 : une sortie anticipée (autre profil ouvert) n'oublie jamais « en cours » derrière elle (sinon le
   * profil, revenu, resterait bloqué) ; rien n'est montré à l'autre profil. */
  const oublier = () => {
    if (luna.profil !== p) return;
    const { [lien]: _r, ...recup } = luna.recup;
    luna.recup = recup;
    if (luna.derniere?.lien === lien) luna.derniere = null;
  };
  let r: EtatRecuperation;
  let clics = 0;
  try {
    const x = await api.gratuitsLunaRecuperer(p, lien);
    // Un autre profil ouvert entre-temps : rien ne lui est montré.
    if (!toujoursLeMeme(p, etat.profilOuvert?.id) || luna.profil !== p) {
      oublier();
      return null;
    }
    if (x.liste) luna.liste = x.liste;
    r = x.resultat;
    clics = x.clics > 0 ? 1 : 0;
  } catch (e) {
    if (!toujoursLeMeme(p, etat.profilOuvert?.id) || luna.profil !== p) {
      oublier();
      return null;
    }
    r = 'erreur';
    toast(`⛔ Impossible de récupérer cette offre : ${motifDuRefus(e)}`, 'erreur');
  }
  luna.recup = { ...luna.recup, [lien]: r };
  luna.recupClics = { ...luna.recupClics, [lien]: clics };
  // Un succès : la carte quitte « À récupérer » ; le toast dit lequel.
  if (r === 'recupere' || r === 'deja_recupere') toast(`${texteRecuperation(r, boutiqueApres(o, lien)).texte} : « ${o.titre} »`);
  if (r === 'deconnecte') await noterConnexion('prime', 'connexion', p);
  return r;
}

/** L'état d'une offre, en mots simples. */
export function libelleEtat(e: OffreLuna['etat'], b?: OffreLuna['boutique']): string {
  switch (e) {
    case 'a_recuperer':
      return b === 'epic' ? 'À récupérer (sur ton compte Epic)' : b === 'gog' ? 'À récupérer (sur ton compte GOG)' : 'À récupérer';
    case 'recupere':
      return 'Déjà récupéré';
    case 'jouer':
      return 'À jouer en nuage sur Luna';
    default:
      return 'État non reconnu';
  }
}

/** « 20 janv. » ou « 20 janv. 2028 » (une autre année), d'après AAAA-MM-JJ ; « » si la date est illisible. */
export function dateCourte(iso: string | null | undefined, maintenant = new Date()): string {
  const x = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso ?? '');
  if (!x) return '';
  const d = new Date(Number(x[1]), Number(x[2]) - 1, Number(x[3]));
  const autreAnnee = d.getFullYear() !== maintenant.getFullYear();
  return d.toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', ...(autreAnnee ? { year: 'numeric' } : {}) });
}

/** « le 19 déc. à 14:05 » d'après des secondes depuis 1970. */
export function luLe(secondes: number): string {
  const d = new Date(secondes * 1000);
  return `le ${d.toLocaleDateString('fr-FR', { day: 'numeric', month: 'short' })} à ${d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })}`;
}

/** Le compte de la section « À récupérer », LE MÊME dans le bloc et dans la page (pur, testé) : toutes ses offres,
 * dont celles d'état non reconnu (« à vérifier »). */
export function compteARecuperer(l: ListeLuna | null): { total: number; aVerifier: number } {
  const a = sectionsLuna(l).aRecuperer;
  return { total: a.length, aVerifier: a.filter((o) => o.etat === 'inconnu').length };
}

/** « 3 jeux à récupérer, dont 1 à vérifier » (pur, testé). */
export function texteARecuperer(l: ListeLuna | null): string {
  const { total, aVerifier } = compteARecuperer(l);
  const combien = total === 0 ? 'rien à récupérer' : total === 1 ? '1 jeu à récupérer' : `${total} jeux à récupérer`;
  return aVerifier ? `${combien}, dont ${aVerifier} à vérifier` : combien;
}

/** Le résumé du bloc de la page Boutiques (pur, testé) : « 3 jeux à récupérer · lu le … », ou la lecture ou la
 * récupération en cours. */
export function resumeLuna(l: ListeLuna | null, enLecture = false, enRecuperation = false): string {
  if (enRecuperation) return l ? `⏳ Récupération d’une offre en cours… (${texteARecuperer(l)} à la dernière lecture)` : '⏳ Récupération d’une offre en cours…';
  if (enLecture) return l ? `⏳ Lecture des offres en cours… (${texteARecuperer(l)} à la dernière lecture)` : '⏳ Lecture des offres en cours…';
  if (!l) return 'Les offres n’ont pas encore été lues sur ce profil.';
  const combien = l.prime === false ? 'pas abonné à Prime' : texteARecuperer(l);
  return `${combien} · lu ${luLe(l.lu_le)}`;
}

/** La dernière récupération, telle que la ligne d'état l'annonce (lecteur d'écran compris). */
export type RecupAnnoncee = { titre: string; etat: EtatRecuperation; boutique: Boutique | null; clics: number };

/** La dernière récupération du profil ouvert, pour la ligne d'état ; `null` sans récupération à annoncer. */
export function recupAnnoncee(): RecupAnnoncee | null {
  const d = luna.derniere;
  if (!d || luna.profil !== (etat.profilOuvert?.id ?? null)) return null;
  const e = luna.recup[d.lien];
  if (!e) return null;
  // La boutique confirmée par la liste à jour, sinon celle d'avant la récupération.
  const offre = luna.liste?.offres.find((x) => x.lien === d.lien);
  return { titre: d.titre, etat: e, boutique: offre ? boutiqueEffective(offre) : d.boutique, clics: luna.recupClics[d.lien] ?? 0 };
}

/** La ligne d'état de la page (pur, testé) : le texte, son ton, et si le bouton « 🔑 Se connecter » l'accompagne. Une
 * récupération (en cours, puis son résultat) s'y annonce, la ligne étant `role="status"`. */
export function ligneEtatLuna(
  e: EtatLuna,
  l: ListeLuna | null,
  canape: boolean,
  motif?: string | null,
  cartes?: number | null,
  recup?: RecupAnnoncee | null,
): { texte: string; ton: 'neutre' | 'ok' | 'alerte'; connexion: boolean } {
  const gardee = l ? ` La liste lue ${luLe(l.lu_le)} reste affichée.` : '';
  if (recup && e !== 'lecture') {
    if (recup.etat === 'en_cours') return { texte: `⏳ Récupération de « ${recup.titre} »… (une minute et demie au plus)`, ton: 'neutre', connexion: false };
    const t = texteRecuperation(recup.etat, recup.boutique, canape, recup.clics);
    return { texte: `« ${recup.titre} » : ${t.texte}`, ton: t.ton === 'ok' ? 'ok' : t.ton === 'warn' ? 'alerte' : 'neutre', connexion: recup.etat === 'deconnecte' && !canape };
  }
  switch (e) {
    case 'lecture': {
      const vues = cartes ? ` ${cartes === 1 ? '1 carte vue' : `${cartes} cartes vues`}.` : '';
      return { texte: `⏳ Frogtend lit les offres sur Luna… (d’habitude moins d’une minute)${vues}`, ton: 'neutre', connexion: false };
    }
    case 'connexion_ouverte':
      return { texte: `🔑 Finis de te connecter dans la fenêtre d’Amazon, puis ferme-la : Frogtend lira les offres ensuite.${gardee}`, ton: 'neutre', connexion: false };
    case 'deconnecte':
      return canape
        ? { texte: `🔑 Connecte-toi à Amazon depuis le bureau (une seule fois).${gardee}`, ton: 'alerte', connexion: false }
        : { texte: `🔑 Tu n’es pas connecté à Amazon : connecte-toi une fois, Frogtend lira ensuite les offres tout seul.${gardee}`, ton: 'alerte', connexion: true };
    case 'page_changee':
      return { texte: `⚠ Luna a changé sa page : Frogtend n’arrive plus à lire les offres pour l’instant.${gardee}`, ton: 'alerte', connexion: false };
    case 'hors_ligne':
      return { texte: `📴 Pas de connexion à Internet.${gardee || ' Aucune liste gardée pour l’instant.'}`, ton: 'alerte', connexion: false };
    case 'pas_prime':
      return { texte: 'Ce compte Amazon n’est pas abonné à Prime : pas d’offre à récupérer.', ton: 'alerte', connexion: false };
    case 'delai':
      return { texte: `⚠ Luna n’a pas répondu à temps : réessaie dans un moment.${gardee}`, ton: 'alerte', connexion: false };
    case 'erreur':
      return { texte: `⛔ Impossible de lire les offres : ${(motif || 'raison inconnue').trim().replace(/[.\s]+$/, '')}.${gardee}`, ton: 'alerte', connexion: false };
    case 'lue':
      return { texte: l ? `✅ Offres lues ${luLe(l.lu_le)}.` : '✅ Offres lues.', ton: 'ok', connexion: false };
    default:
      return { texte: l ? `Liste lue ${luLe(l.lu_le)}.` : 'Les offres n’ont pas encore été lues.', ton: 'neutre', connexion: false };
  }
}

/** Ce qu'une lecture dit du compte Amazon, dans les mots de `noterConnexion` (pur, testé). Une page changée ne dit
 * « connecté » que si le script a VU le repère du compte connecté (`connecte`) ; sinon on ne sait pas. */
export function connexionLue(e: EtatLuna, connecte = false): string {
  if (e === 'lue' || e === 'pas_prime') return 'connecte';
  if (e === 'page_changee') return connecte ? 'connecte' : 'inconnu';
  if (e === 'deconnecte') return 'connexion';
  return 'inconnu';
}

/** Le profil ouvert a-t-il changé depuis la dernière lecture ? Alors l'état d'un autre profil est oublié. */
function suivreLeProfil(): string | null {
  const p = etat.profilOuvert?.id ?? null;
  if (luna.profil !== p) {
    luna.profil = p;
    luna.liste = null;
    luna.etat = 'inconnu';
    luna.motif = null;
    luna.cartes = null;
    luna.recup = {};
    luna.recupClics = {};
    luna.derniere = null;
  }
  return p;
}

/** La liste gardée du profil ouvert, affichée tout de suite (sans réseau). */
export async function chargerListeLuna() {
  const p = suivreLeProfil();
  if (!p || !isTauri()) return;
  const l = await api.gratuitsLunaGardee().catch(() => null);
  if (!toujoursLeMeme(p, etat.profilOuvert?.id) || luna.profil !== p) return;
  // Une lecture finie entre-temps a déjà posé une liste plus récente.
  if (l && (!luna.liste || luna.liste.lu_le < l.lu_le)) luna.liste = l;
}

/** Une lecture est en cours (pour le profil ouvert). */
export function lectureLunaEnCours(): boolean {
  return luna.etat === 'lecture' && luna.profil === (etat.profilOuvert?.id ?? null);
}

/** Relit les offres sur Luna (fenêtre cachée, jamais montrée). Une seule lecture à la fois. */
export async function lireOffresLuna() {
  const p = suivreLeProfil();
  // Jamais pendant une récupération (même verrou côté cœur) : la lecture attend son tour.
  if (!p || luna.etat === 'lecture' || recuperationLunaEnCours()) return;
  if (typeof navigator !== 'undefined' && navigator.onLine === false) {
    luna.etat = 'hors_ligne';
    return;
  }
  luna.etat = 'lecture';
  luna.motif = null;
  luna.cartes = null;
  // La ligne d'état annonce désormais la lecture, plus la dernière récupération (son résultat reste sur sa carte).
  luna.derniere = null;
  // La demande part tout de suite ; l'écoute du nombre de cartes vues (ligne d'attente, CE profil seulement) ensuite.
  const appel = api.gratuitsLunaLire();
  let finProgres: (() => void) | null = null;
  try {
    if (isTauri()) {
      finProgres = await listen<{ profil: string; cartes: number }>('luna-progres', (e) => {
        if (e.payload.profil === p && luna.profil === p && luna.etat === 'lecture' && Number.isInteger(e.payload.cartes)) luna.cartes = e.payload.cartes;
      }).catch(() => null);
    }
    const r = await appel;
    // Un autre profil ouvert pendant la lecture : rien de ce qui a été lu ne lui est montré.
    if (!toujoursLeMeme(p, etat.profilOuvert?.id) || luna.profil !== p) return;
    luna.liste = r.liste ?? luna.liste;
    luna.etat = r.etat;
    await noterConnexion('prime', connexionLue(r.etat, r.connecte), p);
  } catch (e) {
    if (luna.profil !== p) return;
    luna.etat = 'erreur';
    luna.motif = motifDuRefus(e);
  } finally {
    finProgres?.();
    if (luna.profil === p) luna.cartes = null;
  }
}

/** L'écoute de la fenêtre de connexion à Amazon (une seule à la fois). */
let arreterEcoute: (() => void) | null = null;

/** Se connecter à Amazon (au bureau seulement) : la page officielle s'ouvre ; Frogtend ne voit jamais le mot de passe.
 * Quand Luna montre le compte connecté, le profil le retient ; quand la personne ferme la fenêtre, les offres sont
 * relues. */
export async function connexionLuna() {
  const p = etat.profilOuvert?.id;
  try {
    arreterEcoute?.();
    arreterEcoute = null;
    if (isTauri() && p) {
      const fins = await Promise.all([
        listen<{ boutique: string; profil: string }>('gratuits-connecte', (e) => {
          if (e.payload.boutique !== 'prime' || !toujoursLeMeme(e.payload.profil, etat.profilOuvert?.id) || e.payload.profil !== p) return;
          void noterConnexion('prime', 'connecte', p);
          toast('✅ Connecté à Amazon : tu peux fermer la fenêtre, Frogtend lira les offres ensuite.');
        }),
        listen<{ boutique: string; profil: string }>('gratuits-ferme', (e) => {
          if (e.payload.boutique !== 'prime' || e.payload.profil !== p) return;
          arreterEcoute?.();
          arreterEcoute = null;
          if (toujoursLeMeme(p, etat.profilOuvert?.id)) void lireOffresLuna();
        }),
      ]);
      arreterEcoute = () => fins.forEach((f) => f());
    }
    await api.gratuitsConnexion('prime');
    toast('🔑 Connecte-toi à Amazon dans la fenêtre qui s’ouvre, puis ferme-la. Frogtend ne voit jamais ton mot de passe.');
  } catch (e) {
    arreterEcoute?.();
    arreterEcoute = null;
    toast(`Impossible d’ouvrir Amazon : ${motifDuRefus(e)}`, 'erreur');
  }
}

/** Le retour de la page des offres : le focus revient sur le bouton qui l'a ouverte (« 🎁 Voir les offres » au bureau,
 * « 🎁 Offres Prime » dans Taodbox). Gardé dans le module (la page d'origine est recréée au retour), consommé une fois. */
let retour: 'bureau' | 'taodbox' | null = null;
export function retenirRetourLuna(d: 'bureau' | 'taodbox') {
  retour = d;
}
export function reprendreRetourLuna(d: 'bureau' | 'taodbox'): boolean {
  const r = retour === d;
  if (r) retour = null;
  return r;
}
