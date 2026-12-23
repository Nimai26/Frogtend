// Les offres d'Amazon Prime, sur Luna (lot LU1 : LECTURE SEULE). Depuis 2026, Prime Gaming a déménagé sous Luna ;
// Frogtend lit la liste « Récupérez des jeux » dans une fenêtre CACHÉE (navigateur du profil), garde la dernière liste
// PAR PROFIL et l'affiche tout de suite, puis la relit. Décisions de Seb (19/12) : une PAGE à part (bureau
// `/boutiques/luna`, canapé `/taodbox/luna`) ; la connexion à Amazon au BUREAU seulement. Lot LU2a (20/12) :
// « Récupérer » UNE offre Amazon, ou Epic dont le compte est déjà relié (fenêtre cachée, un seul clic, succès prouvé
// par la fiche rechargée) ; pastille « Epic ? » supposée d'après l'adresse, pleine une fois confirmée. Lot LU2b-2
// (22/12) : « 🎁 Tout prendre » récupère d'un coup les offres Amazon et Epic (relié), après une annonce chiffrée, une
// par une, avec « ⏹ Arrêter » et un bilan ; la boucle vit ici (elle survit si l'on quitte la page). GOG, Legacy et le
// passage programmé viendront aux lots LU2b-3 et LU2b-4 : leurs boutons disent « bientôt ».
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type CompteursLotLuna, type EtapeLotLuna, type LectureLuna, type ListeLuna, type OffreLuna, type ResultatLuna } from '$lib/api';
import { confirmer, toast } from '$lib/dialogues/fenetres.svelte';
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
  /** Lot LU2b-2 : le passage de « Tout prendre » de CE profil (en cours, ou fini avec son bilan), `null` sans passage. */
  lot: LotLuna | null;
}>({ profil: null, liste: null, etat: 'inconnu', motif: null, cartes: null, recup: {}, recupClics: {}, derniere: null, lot: null });

/** L'âge (en secondes) au-delà duquel la liste gardée est relue toute seule à l'ouverture de la page (6 h). En deçà,
 * la liste gardée est montrée telle quelle ; « 🔄 Relire » force toujours une lecture. */
export const AGE_RELECTURE_LUNA_S = 6 * 3600;

/** La page doit-elle relire les offres toute seule à son ouverture (pur, testé) ? Oui sans liste gardée, ou si elle a
 * plus de `AGE_RELECTURE_LUNA_S`. */
export function relectureNecessaire(l: ListeLuna | null, maintenantS = Date.now() / 1000): boolean {
  return !l || maintenantS - l.lu_le > AGE_RELECTURE_LUNA_S;
}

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

/** Lot LU2b-2 (essai du 23/12, Unrailed!) : ce que dit une offre Epic récupérée. Les jeux Epic possédés ne sont lus que
 * dans le cache du lanceur Epic (`boutiques_pc::catalogue_epic`) : le jeu n'entre dans la ludothèque que quand le
 * lanceur s'est synchronisé (aucune carte n'est créée à la main). */
export const TEXTE_ENVOYE_EPIC = '✅ Envoyé à Epic : il apparaîtra dans ta ludothèque quand le lanceur Epic l’aura vu.';

/** Le résultat d'une récupération en mots simples, et son ton (pur, testé). Jamais le nom d'un compte. Epic :
 * `TEXTE_ENVOYE_EPIC`, « Envoyé à Epic » sans jamais parler de la bibliothèque Epic (règle de LU2a : Frogtend ne la
 * voit pas) ; il dit quand le jeu apparaîtra dans la ludothèque (lot LU2b-2). Après
 * un clic (`clics` > 0), jamais « rien n'a été récupéré » : seul un succès prouvé le dit, tout le reste dit que le
 * résultat n'a pas pu être vérifié. */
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
      return { texte: boutique === 'epic' ? TEXTE_ENVOYE_EPIC : '✅ Récupéré', ton: 'ok' };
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

/** Récupère UNE offre (fenêtre cachée, jamais montrée). Une seule à la fois, jamais pendant une lecture, ni pendant un
 * passage de « Tout prendre » (lot LU2b-2 : le clic manuel est refusé, la boucle a la main). Le résultat reste dans le
 * module (la page partie puis revenue le remontre) ; jamais montré à un autre profil. Rend le résultat, ou `null` si
 * rien n'est parti. */
export async function recupererOffreLuna(o: OffreLuna): Promise<EtatRecuperation | null> {
  if (lotLunaEnCours()) return null;
  return recupererUne(o, null);
}

/** Lot LU2b-2 : ce que la boucle de « Tout prendre » relève au départ : le profil du passage et le nombre d'ouvertures de
 * profil (`etat.ouvertures`). */
export type GardeLot = { profil: string; ouverture: number };

/** Le profil du passage est-il toujours là, sans aucun aller-retour (A → B → A) depuis son départ ? */
function gardeIntacte(g: GardeLot): boolean {
  return toujoursLeMeme(g.profil, etat.profilOuvert?.id) && luna.profil === g.profil && etat.ouvertures === g.ouverture;
}

/** La récupération d'une offre pour la boucle (exportée pour les tests) : refusée (`null`, rien ne part) si le profil
 * du passage a changé, même revenu (relecture sécurité : la revérification avant CHAQUE offre). */
export function recupererPourLot(o: OffreLuna, garde: GardeLot): Promise<EtatRecuperation | null> {
  return recupererUne(o, garde);
}

/** La récupération d'une offre, pour un clic (`garde` nul) ou pour la boucle de « Tout prendre » (`garde` : le profil
 * du passage, revérifié à l'entrée ; pas de toast de succès, le bilan les dira toutes). */
async function recupererUne(o: OffreLuna, garde: GardeLot | null): Promise<EtatRecuperation | null> {
  const enLot = !!garde;
  // Avant suivreLeProfil (qui oublierait tout pour un autre profil) : le passage n'agit que pour SON profil.
  if (garde && !gardeIntacte(garde)) return null;
  const p = suivreLeProfil();
  const lien = o.lien;
  if (!p || !lien || !recuperable(o)) return null;
  if (garde && p !== garde.profil) return null;
  if (luna.etat === 'lecture' || recuperationLunaEnCours()) return null;
  // Un clic manuel après un passage fini : la ligne d'état annonce désormais cette récupération, plus le bilan.
  if (!enLot && luna.lot && !luna.lot.enCours) luna.lot = null;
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
  // Un succès : la carte quitte « À récupérer » ; le toast dit lequel (pas pendant « Tout prendre » : le bilan le dit).
  if (!enLot && (r === 'recupere' || r === 'deja_recupere')) toast(`« ${o.titre} » : ${texteRecuperation(r, boutiqueApres(o, lien)).texte}`);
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
export function resumeLuna(l: ListeLuna | null, enLecture = false, enRecuperation = false, enLot = false): string {
  if (enLot) return '⏳ « Tout prendre » en cours : Frogtend récupère les offres une par une…';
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
  lot?: LigneLot | null,
): { texte: string; ton: 'neutre' | 'ok' | 'alerte'; connexion: boolean } {
  const gardee = l ? ` La liste lue ${luLe(l.lu_le)} reste affichée.` : '';
  // Lot LU2b-2 : un passage de « Tout prendre » (sa progression, puis son bilan) passe avant tout le reste.
  if (lot && e !== 'lecture') return { texte: lot.texte, ton: lot.ton, connexion: lot.connexion && !canape };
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
    // Le passage d'un autre profil : oublié (sa boucle le voit et s'arrête sans rien montrer).
    luna.lot = null;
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
  // Jamais pendant une récupération (même verrou côté cœur), ni pendant « Tout prendre » : la lecture attend son tour.
  if (!p || luna.etat === 'lecture' || recuperationLunaEnCours() || lotLunaEnCours()) return;
  if (typeof navigator !== 'undefined' && navigator.onLine === false) {
    luna.etat = 'hors_ligne';
    return;
  }
  luna.etat = 'lecture';
  luna.motif = null;
  luna.cartes = null;
  // La ligne d'état annonce désormais la lecture, plus la dernière récupération ni le bilan de « Tout prendre » (les
  // résultats restent sur leurs cartes).
  luna.derniere = null;
  luna.lot = null;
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

// ───── Lot LU2b-2 : « 🎁 Tout prendre » ─────
// Décisions de Seb (22/12) : Amazon et Epic (compte relié) seulement ; GOG, Legacy et les autres sont comptés « à faire
// à la main » (GOG viendra au lot LU2b-3), les offres Epic au compte non relié à part. Avant : une fenêtre `confirmer`
// qui annonce et chiffre ; 10 offres au plus par passage ; la liste et le lien de chaque offre sont FIGÉS au départ.
// Pendant : une offre à la fois par `recupererUne` (le même chemin que le bouton d'une carte, le même verrou côté
// cœur), le profil du passage revérifié avant chacune (aller-retour A → B → A compris) ; « ⏹ Arrêter » vaut entre deux
// offres et coupe l'offre en cours (l'annulation du cœur). Arrêt au PREMIER signal anormal, dont un clic fait sans
// preuve : on n'enchaîne jamais après. Après : un bilan détaillé dans la ligne d'état, un toast court.

/** Le plus d'offres prises par un passage (au-delà : les premières, et l'annonce le dit). */
export const PLAFOND_TOUT_PRENDRE = 10;
/** Le temps compté par offre dans l'annonce : une minute et demie au plus (le délai d'une récupération). */
export const SECONDES_PAR_OFFRE = 90;

/** Une offre du passage, FIGÉE au départ (son adresse et son titre ne changent plus). */
export type OffreDuLot = { lien: string; titre: string; boutique: 'amazon' | 'epic'; offre: OffreLuna };

/** Ce que « Tout prendre » prendrait (pur, testé). */
export type SelectionToutPrendre = {
  offres: OffreDuLot[];
  amazon: number;
  epic: number;
  /** Les offres récupérables laissées pour un prochain passage (au-delà du plafond). */
  auDela: number;
  /** Les offres Epic dont le compte Epic n'est pas relié à Amazon (Frogtend ne relie jamais de compte). */
  epicARelier: number;
  /** Les autres offres « à récupérer » que Frogtend ne sait pas récupérer (GOG, Legacy, boutique inconnue). */
  aLaMain: number;
};

/** Ce que « Tout prendre » prendrait dans la liste gardée (pur, testé) : les offres de la section « À récupérer » (date
 * limite la plus proche d'abord) que Frogtend sait récupérer (`recuperable` : la même règle que le bouton d'une
 * carte), `plafond` au plus ; les autres de la section sont comptées (Epic à relier, ou à faire à la main). Jamais une
 * offre en nuage ni déjà prise ; rien si le compte n'est pas abonné à Prime. */
export function selectionToutPrendre(l: ListeLuna | null, plafond = PLAFOND_TOUT_PRENDRE): SelectionToutPrendre {
  const section = l?.prime === false ? [] : sectionsLuna(l).aRecuperer;
  const vus = new Set<string>();
  const prenables = section.filter((o) => {
    if (!recuperable(o) || vus.has(o.lien!)) return false;
    vus.add(o.lien!);
    return true;
  });
  const offres = prenables
    .slice(0, Math.max(0, plafond))
    .map((o) => ({ lien: o.lien!, titre: o.titre, boutique: boutiqueEffective(o) as 'amazon' | 'epic', offre: { ...o } }));
  const autres = section.filter((o) => !recuperable(o));
  const epicARelier = autres.filter(epicNonRelie).length;
  return {
    offres,
    amazon: offres.filter((x) => x.boutique === 'amazon').length,
    epic: offres.filter((x) => x.boutique === 'epic').length,
    auDela: prenables.length - offres.length,
    epicARelier,
    aLaMain: autres.length - epicARelier,
  };
}

/** Les minutes annoncées pour `n` offres (une minute et demie chacune au plus, arrondi au-dessus). */
export function minutesAnnoncees(n: number): number {
  return Math.ceil((n * SECONDES_PAR_OFFRE) / 60);
}

// En français, 0 et 1 prennent le singulier (« 0 offre faite sur 5 »).
const nombre = (n: number, un: string, plusieurs: string) => `${n} ${n <= 1 ? un : plusieurs}`;

/** Ce qui reste hors du passage, en mots simples (pur, testé) : « 1 offre Epic attend que tu relies ton compte Epic à
 * Amazon ; 2 offres GOG (ou d'une autre boutique) restent à faire à la main. » ; « » s'il ne reste rien. */
export function texteHorsPassage(epicARelier: number, aLaMain: number): string {
  const parts = [
    epicARelier === 1
      ? '1 offre Epic attend que tu relies ton compte Epic à Amazon'
      : epicARelier
        ? `${epicARelier} offres Epic attendent que tu relies ton compte Epic à Amazon`
        : '',
    aLaMain === 1 ? '1 offre GOG (ou d’une autre boutique) reste à faire à la main' : aLaMain ? `${aLaMain} offres GOG (ou d’une autre boutique) restent à faire à la main` : '',
  ].filter(Boolean);
  return parts.length ? `${parts.join(' ; ')}.` : '';
}

/** L'annonce chiffrée de la fenêtre `confirmer` (pur, testé) ; `null` sans offre à prendre. */
export function annonceToutPrendre(s: SelectionToutPrendre): { titre: string; message: string; libelleValider: string } | null {
  const n = s.offres.length;
  if (!n) return null;
  const parBoutique = [s.amazon ? `${s.amazon} Amazon` : '', s.epic ? `${s.epic} Epic` : ''].filter(Boolean).join(', ');
  const lignes = [
    `${nombre(n, 'jeu à prendre', 'jeux à prendre')} (${parBoutique}), environ ${nombre(minutesAnnoncees(n), 'minute', 'minutes')}. ${n === 1 ? 'Frogtend le prend' : 'Frogtend les prend un par un'}, sans rien t’afficher.`,
  ];
  if (s.auDela)
    lignes.push(
      `Il y en a ${n + s.auDela} : Frogtend prend les ${n} premiers (la date limite la plus proche d’abord). Relance « Tout prendre » ensuite pour ${s.auDela === 1 ? 'le dernier' : `les ${s.auDela} autres`}.`,
    );
  const hors = texteHorsPassage(s.epicARelier, s.aLaMain);
  if (hors) lignes.push(`${hors} Frogtend n’y touche pas.`);
  if (s.epic) lignes.push('Les jeux Epic sont envoyés à Epic : ils apparaîtront dans ta ludothèque quand le lanceur Epic les aura vus.');
  lignes.push('Frogtend s’arrête au premier souci, et tu peux l’arrêter à tout moment avec « ⏹ Arrêter ».');
  return { titre: `🎁 Tout prendre : ${nombre(n, 'jeu', 'jeux')}`, message: lignes.join('\n'), libelleValider: `🎁 Tout prendre (${n})` };
}

/** Le toast quand « Tout prendre » n'a rien à prendre (pur, testé). */
export function messageRienAPrendre(l: ListeLuna | null, s: SelectionToutPrendre): string {
  if (!l) return 'Les offres n’ont pas encore été lues : appuie sur « 🔄 Relire » d’abord.';
  if (l.prime === false) return 'Ce compte Amazon n’est pas abonné à Prime : pas d’offre à récupérer.';
  const hors = texteHorsPassage(s.epicARelier, s.aLaMain);
  if (hors) return `🎁 Rien que Frogtend sache récupérer tout seul : ${hors}`;
  return 'Rien à récupérer pour l’instant.';
}

/** Ce qu'est devenue une offre du passage, pour le bilan. */
export type ClasseLot = 'recuperee' | 'envoyee_epic' | 'deja' | 'a_verifier' | 'epic_a_relier' | 'a_la_main' | 'echec' | 'non_tentee';

/** Le classement d'un résultat (pur, testé). Après un clic, tout ce qui n'est pas un succès prouvé est « à vérifier »
 * (jamais « rien n'a été fait »). Une offre arrêtée avant son clic est « pas essayée ». */
export function classerResultat(r: EtatRecuperation, clics: number, boutique: Boutique | null): ClasseLot {
  if (r === 'recupere') return boutique === 'epic' ? 'envoyee_epic' : 'recuperee';
  if (r === 'deja_recupere') return 'deja';
  if (clics > 0) return 'a_verifier';
  if (r === 'epic_non_relie') return 'epic_a_relier';
  if (r === 'autre_boutique') return 'a_la_main';
  if (r === 'annule' || r === 'en_cours') return 'non_tentee';
  return 'echec';
}

/** Le passage doit-il s'ARRÊTER après ce résultat (pur, testé) ? Oui au premier signal anormal : page changée (dont un
 * clic refusé par un mot interdit, une fiche non reconnue), étape inconnue (dont une boîte ou un captcha), déconnecté,
 * hors ligne, délai, refus du cœur, annulation, et TOUT clic fait sans preuve. Non pour un succès, une offre déjà
 * prise, terminée, ou d'une autre boutique (lues sur la fiche, sans clic). */
export function signalAnormal(r: EtatRecuperation, clics: number): boolean {
  if (r === 'recupere' || r === 'deja_recupere') return false;
  if (clics > 0) return true;
  return !(r === 'expiree' || r === 'epic_non_relie' || r === 'autre_boutique');
}

/** Pourquoi un passage s'est arrêté avant la fin. */
export type ArretLot = 'demande' | 'signal' | 'profil' | 'occupe';

/** Un passage de « Tout prendre ». */
export type LotLuna = {
  /** Son numéro (un par passage) : la boucle ne touche que SON passage. */
  numero: number;
  profil: string;
  /** `etat.ouvertures` au départ : un aller-retour de profil (A → B → A) l'arrête. */
  ouverture: number;
  offres: OffreDuLot[];
  amazon: number;
  epic: number;
  auDela: number;
  epicARelier: number;
  aLaMain: number;
  /** L'offre en cours (ou la dernière tentée). */
  rang: number;
  /** Ce qu'est devenue chaque offre tentée, dans l'ordre. */
  classes: ClasseLot[];
  enCours: boolean;
  arret: ArretLot | null;
  /** L'offre qui a arrêté le passage (signal anormal) et son résultat. */
  signal: { titre: string; etat: EtatRecuperation } | null;
};

/** Les compteurs d'un passage (pur, testé) : pour le bilan et le journal (des nombres seulement). */
export function compteursLot(lot: LotLuna): CompteursLotLuna {
  const n = (k: ClasseLot) => lot.classes.filter((c) => c === k).length;
  return {
    offres: lot.offres.length,
    amazon: lot.amazon,
    epic: lot.epic,
    recuperees: n('recuperee'),
    envoyees_epic: n('envoyee_epic'),
    deja: n('deja'),
    a_verifier: n('a_verifier'),
    epic_a_relier: lot.epicARelier + n('epic_a_relier'),
    a_la_main: lot.aLaMain + n('a_la_main'),
    echecs: n('echec'),
    non_tentees: n('non_tentee') + Math.max(0, lot.offres.length - lot.classes.length),
  };
}

/** Le passage a-t-il eu un souci (arrêt sur un signal, Luna occupée, une offre à vérifier ou un échec) ? */
function avecSouci(lot: LotLuna, c: CompteursLotLuna): boolean {
  return lot.arret === 'signal' || lot.arret === 'occupe' || c.a_verifier > 0 || c.echecs > 0;
}

/** Le bilan DÉTAILLÉ d'un passage fini, pour la ligne d'état (pur, testé), et son ton. */
export function bilanLot(lot: LotLuna): { texte: string; ton: 'ok' | 'warn' | 'neutre' } {
  const c = compteursLot(lot);
  const parts = [
    c.recuperees ? `${nombre(c.recuperees, 'récupérée', 'récupérées')} sur Amazon` : '',
    c.envoyees_epic ? `${nombre(c.envoyees_epic, 'envoyée', 'envoyées')} à Epic` : '',
    c.deja ? nombre(c.deja, 'déjà prise', 'déjà prises') : '',
    c.a_verifier ? `${c.a_verifier} à vérifier` : '',
    c.echecs ? nombre(c.echecs, 'échec', 'échecs') : '',
    c.non_tentees ? nombre(c.non_tentees, 'pas essayée', 'pas essayées') : '',
  ].filter(Boolean);
  const souci = avecSouci(lot, c);
  const debut =
    lot.arret === 'demande'
      ? '⏹ « Tout prendre » arrêté à ta demande'
      : lot.arret === 'signal'
        ? `⚠ « Tout prendre » s’est arrêté au premier souci (« ${lot.signal?.titre ?? '?'} »)`
        : lot.arret === 'occupe'
          ? '⚠ « Tout prendre » s’est arrêté : Luna était occupée par une autre opération'
          : lot.arret === 'profil'
            ? '⏹ « Tout prendre » arrêté : un autre profil a été ouvert'
            : souci
              ? '⚠ « Tout prendre » est fini'
              : '✅ « Tout prendre » est fini';
  let texte = `${debut} : ${parts.length ? parts.join(', ') : 'aucun jeu pris'}.`;
  if (c.a_verifier)
    texte += ` Frogtend a cliqué « Obtenir le jeu » sans pouvoir vérifier le résultat de ${c.a_verifier === 1 ? 'l’une' : `${c.a_verifier}`} d’entre elles : relis les offres pour voir si le jeu est récupéré.`;
  if (lot.arret === 'signal') texte += ' Le détail est sur la carte de cette offre.';
  const hors = texteHorsPassage(c.epic_a_relier, c.a_la_main);
  if (hors) texte += ` ${hors}`;
  if (c.envoyees_epic) texte += ' Les jeux envoyés à Epic apparaîtront dans ta ludothèque quand le lanceur Epic les aura vus.';
  if (lot.auDela && !lot.arret) texte += ` ${lot.auDela === 1 ? 'Une autre offre attend' : `${lot.auDela} autres offres attendent`} : relance « Tout prendre ».`;
  return { texte, ton: souci ? 'warn' : lot.arret ? 'neutre' : 'ok' };
}

/** Le toast COURT d'un passage fini (pur, testé) : le détail reste dans la ligne d'état. Un souci reste affiché jusqu'à
 * ce qu'on le ferme (`garder`). */
export function toastLot(lot: LotLuna): { texte: string; type: 'ok' | 'alerte' | 'neutre'; garder: boolean } {
  const c = compteursLot(lot);
  const pris = [c.recuperees ? nombre(c.recuperees, 'récupérée', 'récupérées') : '', c.envoyees_epic ? `${nombre(c.envoyees_epic, 'envoyée', 'envoyées')} à Epic` : '']
    .filter(Boolean)
    .join(', ');
  const resume = pris || 'aucun jeu pris';
  if (lot.arret === 'signal') return { texte: `⚠ Tout prendre arrêté sur « ${lot.signal?.titre ?? '?'} » : regarde la page des offres.`, type: 'alerte', garder: true };
  if (lot.arret === 'occupe') return { texte: '⚠ Tout prendre arrêté : Luna était occupée. Regarde la page des offres.', type: 'alerte', garder: true };
  if (avecSouci(lot, c))
    return { texte: `⚠ Tout prendre ${lot.arret === 'demande' ? 'arrêté' : 'fini'} (${resume}), avec des soucis : regarde la page des offres.`, type: 'alerte', garder: true };
  if (lot.arret === 'demande') return { texte: `⏹ Tout prendre arrêté : ${resume}.`, type: 'neutre', garder: false };
  return { texte: `✅ Tout prendre fini : ${resume}.`, type: 'ok', garder: false };
}

/** Ce que la ligne d'état dit d'un passage (pur, testé). */
export type LigneLot = { texte: string; ton: 'neutre' | 'ok' | 'alerte'; connexion: boolean };

/** La ligne d'état d'un passage (pur, testé) : « ⏳ 2 sur 5 : « Titre »… » pendant, le bilan après ; `null` sans
 * passage. Arrêté par une déconnexion : le bouton « 🔑 Se connecter » l'accompagne (au bureau). */
export function ligneLot(lot: LotLuna | null): LigneLot | null {
  if (!lot) return null;
  if (lot.enCours) {
    const titre = lot.offres[lot.rang]?.titre ?? '';
    if (lot.arret) return { texte: `⏹ Arrêt demandé : Frogtend arrête « ${titre} »…`, ton: 'neutre', connexion: false };
    return { texte: `⏳ ${lot.rang + 1} sur ${lot.offres.length} : « ${titre} »… (une minute et demie au plus par offre)`, ton: 'neutre', connexion: false };
  }
  const b = bilanLot(lot);
  return { texte: b.texte, ton: b.ton === 'ok' ? 'ok' : b.ton === 'warn' ? 'alerte' : 'neutre', connexion: lot.arret === 'signal' && lot.signal?.etat === 'deconnecte' };
}

/** Les offres faites d'un passage (pur, testé), pour la barre. */
export function faitesLot(lot: LotLuna | null): number {
  return lot ? Math.min(lot.classes.length, lot.offres.length) : 0;
}

/** La part faite d'un passage, de 0 à 100 (pur, testé), pour la barre. */
export function progresLot(lot: LotLuna | null): number {
  if (!lot || !lot.offres.length) return 0;
  return Math.round((faitesLot(lot) / lot.offres.length) * 100);
}

/** Ce que la barre dit au lecteur d'écran (pur, testé) : « 2 offres faites sur 5 ». */
export function texteBarreLot(lot: LotLuna | null): string {
  const n = lot?.offres.length ?? 0;
  return `${nombre(faitesLot(lot), 'offre faite', 'offres faites')} sur ${n}`;
}

/** Un passage de « Tout prendre » est-il en cours pour le profil ouvert ? */
export function lotLunaEnCours(): boolean {
  return !!luna.lot?.enCours && luna.lot.profil === (etat.profilOuvert?.id ?? null) && luna.profil === luna.lot.profil;
}

let numeroLot = 0;
/** Le verrou de la fenêtre d'annonce (un second « Tout prendre » pendant qu'elle est ouverte ne part pas). */
let annonceOuverte = false;

/** SON passage (par son numéro), ou `null` s'il a été oublié (autre profil ouvert) ou remplacé. */
function monLot(numero: number): LotLuna | null {
  return luna.lot?.numero === numero ? luna.lot : null;
}

/** Le journal d'un passage : étape et compteurs seulement (jamais un titre) ; il ne bloque jamais le passage. */
function noterLot(p: string, e: EtapeLotLuna, c: CompteursLotLuna) {
  try {
    Promise.resolve(api.gratuitsLunaLotNoter(p, e, c)).catch(() => {});
  } catch {
    // Rien : le journal est un plus.
  }
}

const ETAPE_FIN: Record<ArretLot | 'fini', EtapeLotLuna> = {
  fini: 'termine',
  demande: 'arret-demande',
  signal: 'arret-signal',
  profil: 'arret-profil',
  occupe: 'arret-occupe',
};

/** « 🎁 Tout prendre » : annonce chiffrée (fenêtre `confirmer`), puis les offres une par une, puis le bilan. Rien ne
 * part pendant une lecture, une récupération ou un autre passage (verrou). `apresAnnonce` est appelé quand la fenêtre
 * se ferme (oui ou non : la page y remet le focus). Rend quand le passage est fini (ou n'a pas eu lieu). */
export async function toutPrendreLuna(apresAnnonce?: () => void): Promise<void> {
  const p = suivreLeProfil();
  if (!p || annonceOuverte || lotLunaEnCours()) return;
  if (luna.etat === 'lecture') {
    toast('⏳ Frogtend lit les offres : attends la fin, puis réessaie.');
    return;
  }
  if (recuperationLunaEnCours()) {
    toast('⏳ Frogtend récupère déjà une offre : attends la fin, puis réessaie.');
    return;
  }
  // La liste et le lien de chaque offre sont FIGÉS ici, depuis la liste gardée : ce qui est annoncé est ce qui est fait.
  const s = selectionToutPrendre(luna.liste);
  const a = annonceToutPrendre(s);
  if (!a) {
    toast(messageRienAPrendre(luna.liste, s));
    return;
  }
  // Le profil relevé AVANT l'annonce : un aller-retour pendant la fenêtre compte aussi.
  const garde: GardeLot = { profil: p, ouverture: etat.ouvertures };
  annonceOuverte = true;
  let oui = false;
  try {
    oui = await confirmer(a.titre, { message: a.message, libelleValider: a.libelleValider, libelleAnnuler: 'Annuler' });
  } finally {
    annonceOuverte = false;
    apresAnnonce?.();
  }
  if (!oui) return;
  // Revérifié après la fenêtre : le même profil (sans aller-retour), et rien d'autre de parti entre-temps.
  if (!gardeIntacte(garde)) return;
  // (`as EtatLuna` : la fenêtre a pu durer, une lecture a pu partir pendant ce temps.)
  if ((luna.etat as EtatLuna) === 'lecture' || recuperationLunaEnCours() || lotLunaEnCours()) {
    toast('⏳ Frogtend travaille déjà sur Luna : attends la fin, puis relance « Tout prendre ».');
    return;
  }
  const numero = ++numeroLot;
  luna.derniere = null;
  luna.lot = {
    numero,
    profil: p,
    ouverture: garde.ouverture,
    offres: s.offres,
    amazon: s.amazon,
    epic: s.epic,
    auDela: s.auDela,
    epicARelier: s.epicARelier,
    aLaMain: s.aLaMain,
    rang: 0,
    classes: [],
    enCours: true,
    arret: null,
    signal: null,
  };
  noterLot(p, 'debut', compteursLot(luna.lot));
  for (let i = 0; i < s.offres.length; i++) {
    const lot = monLot(numero);
    if (!lot) return;
    if (lot.arret) break;
    // Le profil du passage, revérifié avant CHAQUE offre (aller-retour compris) : changé = arrêt, rien n'est montré.
    if (!gardeIntacte(garde)) {
      lot.arret = 'profil';
      break;
    }
    lot.rang = i;
    const x = s.offres[i];
    // L'offre telle que la liste À JOUR la connaît (une récupération précédente l'a relue) : déjà prise entre-temps,
    // elle n'est pas retentée ; sortie de la liste, elle n'est pas essayée (le cœur la refuserait).
    const actuelle = luna.liste?.offres.find((o) => o.lien === x.lien);
    if (!actuelle) {
      lot.classes.push('non_tentee');
      continue;
    }
    if (!recuperable(actuelle)) {
      lot.classes.push(actuelle.etat === 'recupere' ? 'deja' : epicNonRelie(actuelle) ? 'epic_a_relier' : 'a_la_main');
      continue;
    }
    const r = await recupererUne(actuelle, garde);
    const apres = monLot(numero);
    if (!apres) return;
    if (r === null) {
      apres.arret = gardeIntacte(garde) ? 'occupe' : 'profil';
      break;
    }
    const clics = luna.recupClics[x.lien] ?? 0;
    apres.classes.push(classerResultat(r, clics, boutiqueApres(actuelle, x.lien)));
    // « ⏹ Arrêter » pendant cette offre : on s'arrête là (son résultat est compté tel quel).
    if (apres.arret) break;
    // Le premier signal anormal arrête tout (on n'enchaîne jamais après un clic sans preuve).
    if (signalAnormal(r, clics)) {
      apres.arret = 'signal';
      apres.signal = { titre: x.titre, etat: r };
      break;
    }
  }
  const fin = monLot(numero);
  if (!fin) return;
  // Le profil a pu changer pendant la dernière offre (aller-retour compris).
  if (!fin.arret && !gardeIntacte(garde)) fin.arret = 'profil';
  fin.enCours = false;
  noterLot(p, ETAPE_FIN[fin.arret ?? 'fini'], compteursLot(fin));
  if (fin.arret === 'profil' || !gardeIntacte(garde)) return;
  const t = toastLot(fin);
  toast(t.texte, t.type, { jusquaFermeture: t.garder });
}

/** Réglages de « ⏹ Arrêter » (modifiables par les tests) : l'annulation du cœur n'existe qu'une fois la récupération
 * de l'offre partie (verrou, Luna joignable) ; on la redemande toutes les `pauseMs`, `essais` fois au plus. */
export const reglagesArretLuna = { pauseMs: 500, essais: 40 };

/** « ⏹ Arrêter » : plus aucune offre après celle en cours, et celle en cours est coupée (l'annulation du cœur : après
 * un clic, elle finit « à vérifier », jamais « rien n'a été fait »). Les relances cessent dès que le passage est fini
 * ou que l'offre n'est plus en cours (une relance tardive ne doit jamais couper un « Récupérer » fait ensuite à la
 * main). Sans effet sans passage du profil ouvert. */
export async function arreterToutPrendreLuna(): Promise<void> {
  const lot = luna.lot;
  if (!lot || !lot.enCours || lot.arret || !lotLunaEnCours()) return;
  lot.arret = 'demande';
  const { numero, profil } = lot;
  /** L'offre de ce passage encore en cours, ou `null` (passage fini, remplacé, ou entre deux offres). */
  const enCours = (): string | null => {
    const l = monLot(numero);
    const lien = l?.enCours ? l.offres[l.rang]?.lien : undefined;
    return lien && luna.recup[lien] === 'en_cours' ? lien : null;
  };
  for (let essai = 0; essai < reglagesArretLuna.essais; essai++) {
    // Entre deux offres : la boucle s'arrêtera d'elle-même avant la suivante.
    if (!enCours()) return;
    const fait = await api.gratuitsLunaRecuperationAnnuler(profil).catch(() => false);
    if (fait) return;
    await new Promise((ok) => setTimeout(ok, reglagesArretLuna.pauseMs));
  }
  // Le cœur n'a jamais pu couper l'offre : elle finit d'elle-même (1 min 30 au plus), puis le passage s'arrête.
  const l = monLot(numero);
  if (enCours() && l) toast(`⏳ Frogtend finit d’abord « ${l.offres[l.rang]?.titre ?? ''} », puis s’arrête.`);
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
