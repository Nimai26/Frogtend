// Lot C4a (décisions de Seb du 21/11) : les jeux POSSÉDÉS du compte GOG connecté dans le navigateur du profil entrent
// dans la ludothèque, « pas installés », sans GOG Galaxy — sur le modèle de Steam (lot C2) : juste après la connexion,
// à chaque ouverture de Frogtend (discret : un message seulement s'il y a du nouveau ; « connexion expirée » une fois
// par jour, jamais pendant une partie) et à la main (« 🔄 Mettre à jour mes jeux GOG »). La connexion GOG déjà faite pour
// le jeu offert VAUT ACCORD : c'est le même état de connexion (`gratuits.connectes.gog`) pour les deux usages.
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { api, type AjoutGog, type CompteGogEtat, type EtatGog, type ImportGog, type OubliGog } from '$lib/api';
import { attente, confirmer, toast, type Attente } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { partie } from '$lib/ludotheque/jeu.svelte';
import { rafraichirLudotheque } from './boutiques-pc.svelte';
import { gratuits, noterConnexion } from './gratuits.svelte';
import { annonceImport, aujourdhui, cheminActuel, direUneFoisParJour, messageExpire, stockageLocal } from './import-compte';
import { messageNouveaux, toujoursLeMeme } from './jeu-boutique';

export const gog = $state<{
  etat: EtatGog | null;
  etatProfil: string | null;
  enCours: boolean;
  connexionEnCours: boolean;
  erreur: string | null;
  expire: boolean;
  erreurProfil: string | null;
  profilImport: string | null;
  imports: number;
  partiel: boolean;
  comptes: Record<string, { expire: boolean; partiel: boolean }>;
  ajoutEnCours: boolean;
  oubliEnCours: string | null;
}>({
  etat: null,
  // Le profil pour lequel `etat` a été lu (jamais l'état d'un autre profil affiché).
  etatProfil: null,
  // Une lecture tourne (pour `profilImport` : voir `importGogEnCours`).
  enCours: false,
  // La fenêtre de connexion est en train de s'ouvrir (garde contre le double clic).
  connexionEnCours: false,
  // La dernière erreur de lecture (ligne d'état du bloc « Mon compte GOG ») et la connexion expirée, pour le profil
  // `erreurProfil` seulement ; `null` / faux après une lecture réussie.
  erreur: null,
  expire: false,
  erreurProfil: null,
  profilImport: null,
  // Le nombre de lectures GOG terminées (Taodbox relit alors ses cartes « à installer »).
  imports: 0,
  // Lot C5 : la dernière lecture (du profil `erreurProfil`) n'a pas pu lire la bibliothèque de GOG Galaxy en entier.
  partiel: false,
  // Lot C4b : l'état de la dernière lecture de chaque compte AJOUTÉ (par sa clé), pour le profil `erreurProfil`.
  comptes: {},
  // Lot C4b : « ➕ Ajouter un compte GOG » en cours ; « Oublier » en cours (la clé du compte).
  ajoutEnCours: false,
  oubliEnCours: null,
});

/** Une lecture GOG tourne-t-elle pour le profil OUVERT ? (Celle d'un autre profil ne bloque jamais ses boutons.) */
export function importGogEnCours(): boolean {
  return gog.enCours && gog.profilImport === (etat.profilOuvert?.id ?? null);
}

/** Les boutons GOG (connexion, jeu offert) attendent : une lecture des jeux, la récupération du jeu offert ou
 * l'ouverture de la fenêtre de connexion est en cours. */
export function gogOccupe(): boolean {
  return importGogEnCours() || gratuits.boutique === 'gog' || gog.connexionEnCours || gog.ajoutEnCours || gog.oubliEnCours !== null;
}

/** Le nom d'un compte GOG à l'écran (lot C4b, pur, testé) : son pseudo, sinon « Compte GOG n » — jamais son numéro. */
export function nomCompteGog(c: { nom: string; numero?: number }, place: number): string {
  // Le numéro rangé à l'arrivée du compte (stable même quand un autre compte est oublié) ; sa place à défaut.
  return c.nom.trim() ? c.nom.trim() : `Compte GOG ${c.numero && c.numero > 0 ? c.numero : place + 1}`;
}

/** « 1 jeu », « 197 jeux » (pur). */
export function nombreDeJeux(n: number): string {
  return `${n} jeu${n > 1 ? 'x' : ''}`;
}

/** La ligne d'un compte dans le bloc GOG (pur, testé) : « Seb — 197 jeux, mis à jour le 22 novembre » (le 🟣 est déjà
 * dans le titre du bloc). */
export function ligneCompteGog(c: CompteGogEtat, place: number): string {
  const quand = c.maj_le ? new Date(c.maj_le) : null;
  const date = quand && !Number.isNaN(quand.getTime()) ? `, mis à jour le ${quand.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' })}` : '';
  return `${nomCompteGog(c, place)} — ${nombreDeJeux(c.nb_jeux)}${date}`;
}

/** La connexion d'un ou plusieurs comptes GOG AJOUTÉS est perdue (lot C4b, pur, testé) : UNE phrase pour tous ;
 * « au bureau » depuis Taodbox. */
export function messageGogComptesExpires(noms: string[], chemin: string): string {
  const liste = noms.map((n) => `« ${n} »`).join(', ');
  const sujet = noms.length > 1 ? `de tes comptes GOG ${liste}` : `de ton compte GOG ${liste}`;
  const le = noms.length > 1 ? 'les' : 'le';
  if (chemin.startsWith('/taodbox')) return `🔑 La connexion ${sujet} a expiré : au bureau, dans 🛒 Boutiques, reconnecte-${le} (« ➕ Ajouter un compte GOG »).`;
  if (chemin.startsWith('/boutiques')) return `🔑 La connexion ${sujet} a expiré : reconnecte-${le} avec « ➕ Ajouter un compte GOG ».`;
  return `🔑 La connexion ${sujet} a expiré : dans 🛒 Boutiques, reconnecte-${le} (« ➕ Ajouter un compte GOG »).`;
}

/** Un seul compte ajouté expiré (pur, testé). */
export function messageGogCompteExpire(nom: string, chemin: string): string {
  return messageGogComptesExpires([nom], chemin);
}

/** Google bloque souvent la connexion dans une fenêtre intégrée (lot C4b) : la marche à suivre. */
export const MESSAGE_GOG_GOOGLE =
  'Google refuse la connexion dans cette fenêtre : définis un mot de passe pour ton compte GOG sur gog.com, puis connecte-toi avec ton adresse et ce mot de passe.';

/** La confirmation de « Oublier ce compte » (lot C4b, pur, testé). */
export function confirmationOubliGog(nom: string, profil: boolean): { titre: string; message: string } {
  const base = 'Frogtend ne lira plus les jeux de ce compte et oublie sa connexion. Tes jeux installés ne bougent pas. Tu pourras le rajouter plus tard.';
  const navigateur = ' Frogtend te déconnecte aussi de GOG dans Frogtend (pas dans GOG Galaxy) : le jeu offert ne sera plus récupéré tant que tu ne te reconnectes pas.';
  return { titre: `Oublier le compte GOG « ${nom} » ?`, message: profil ? base + navigateur : base };
}

/** Le message de fin de « Oublier ce compte » (lot C4b, pur, testé) : jamais dit sûr sans preuve du cœur. Le compte du
 * navigateur n'est plus relu par Frogtend (même si GOG garde la session) tant que la personne ne se reconnecte pas. */
export function messageOubliGog(r: OubliGog, nom: string): { texte: string; ton?: 'alerte' } {
  if (!r.secret_oublie)
    return { texte: `Compte GOG « ${nom} » oublié, mais sa connexion est restée dans le coffre de Windows (Frogtend ne s’en sert plus). Ses jeux déjà dans ta ludothèque y restent.`, ton: 'alerte' };
  if (r.profil && !r.navigateur_deconnecte)
    return {
      texte: `Compte GOG « ${nom} » oublié : Frogtend ne relit plus ses jeux. Mais GOG garde peut-être ta session dans Frogtend (le jeu offert pourrait encore arriver sur ce compte) : pour en être sûr, clique « 🔑 Se connecter à GOG », puis « Se déconnecter » sur sa page.`,
      ton: 'alerte',
    };
  return { texte: `✅ Compte GOG « ${nom} » oublié. Ses jeux déjà dans ta ludothèque y restent.` };
}

/** Le message de fin de « ➕ Ajouter un compte GOG » (lot C4b, pur, testé). */
export function messageAjoutGog(r: AjoutGog): { texte: string; ton?: 'alerte' } {
  const nom = nomCompteGog(r, Math.max(0, (r.numero ?? 1) - 1));
  // Lot C4c-3 (décision de Seb, 28/11) : « Annuler » pendant la lecture GARDE le compte avec ses jeux déjà lus.
  if (r.annule)
    return {
      texte: `Compte GOG « ${nom} » ${r.reconnexion ? 'reconnecté' : 'ajouté'}, mais la lecture de ses jeux a été arrêtée : clique « 🔄 Mettre à jour mes jeux GOG » pour la finir.`,
      ton: 'alerte',
    };
  const tete = `✅ Compte GOG « ${nom} » ${r.reconnexion ? 'reconnecté' : 'ajouté'}.`;
  const nouveaux = messageNouveaux([['gog', r.nouveaux, r.nouveaux_installes]]);
  const corps = nouveaux ? (r.galaxy ? nouveaux : sansGalaxy(nouveaux)) : 'Rien de nouveau : ses jeux sont déjà dans ta ludothèque.';
  const fin = r.partiel ? ' Sa liste complète arrivera à la prochaine mise à jour (GOG ne l’a pas donnée en entier).' : '';
  return { texte: `${tete} ${corps}${fin}`, ton: r.partiel ? 'alerte' : undefined };
}

/** Lot C4c-3 : la fenêtre d'attente, au temps de la connexion (la page de GOG est ouverte). */
export const TITRE_GOG_CONNEXION = '🔑 Connexion à GOG';
/** Lot C4c-3 : la fenêtre d'attente, au temps de la lecture. */
export const TITRE_GOG_LECTURE = '⏳ Lecture de tes jeux GOG…';
export const MESSAGE_GOG_LECTURE = 'Frogtend range tes jeux GOG dans ta ludothèque. La première fois, ça peut prendre quelques minutes.';

/** La phrase de la fenêtre d'attente pendant la connexion (pur, testé) : « ton autre compte » à l'ajout s'il y en a
 * déjà un ; le compte attendu nommé quand Frogtend connaît son pseudo (jamais un nombre). */
export function messageConnexionGog(o: { autre?: boolean; attendu?: unknown } = {}): string {
  const nom = typeof o.attendu === 'string' ? o.attendu.trim().slice(0, 40) : '';
  const compte = o.autre ? 'ton autre compte GOG' : nom ? `ton compte GOG « ${nom} »` : 'ton compte GOG';
  return `Connecte-toi à ${compte} dans la fenêtre de GOG. Frogtend ne voit jamais ton mot de passe.`;
}

/** Lot C4c-3 : la lecture arrêtée par « Annuler » (ce qui est lu reste). */
export const MESSAGE_GOG_ARRETEE = 'Lecture de tes jeux GOG arrêtée. Les jeux déjà lus restent dans ta ludothèque ; les autres arriveront à la prochaine mise à jour.';
/** Lot C4c-3 : l'ajout annulé pendant la connexion (rien n'a changé). */
export const MESSAGE_AJOUT_GOG_ANNULE = 'Ajout annulé : aucun compte GOG ajouté.';

/** La fenêtre d'attente GOG ouverte (une seule à la fois) et combien de lectures la tiennent ouverte. */
let fenetreGog: Attente | null = null;
let tenues = 0;
/** Le nombre d'annulations : une lecture qui attendait son tour ne repart pas après une annulation (file vidée). */
let annulations = 0;

/** Ouvre la fenêtre d'attente GOG (ou rejoint celle qui est ouverte) ; rend la fonction qui la rend (fermée quand plus
 * personne ne la tient). */
function tenirFenetreGog(phase: 'connexion' | 'lecture', autre = false): () => void {
  tenues++;
  // Une lecture NEUVE (demandée après « Annuler ») ne rejoint jamais une fenêtre restée en « Arrêt… » : une fenêtre neuve,
  // avec son bouton « Annuler » actif.
  if (fenetreGog?.enArret()) {
    fenetreGog.fermer();
    fenetreGog = null;
  }
  if (!fenetreGog)
    fenetreGog =
      phase === 'connexion'
        ? attente(TITRE_GOG_CONNEXION, { message: messageConnexionGog({ autre }), surAnnuler: annulerLectureGog })
        : attente(TITRE_GOG_LECTURE, { message: MESSAGE_GOG_LECTURE, surAnnuler: annulerLectureGog });
  let rendue = false;
  return () => {
    if (rendue) return;
    rendue = true;
    tenues = Math.max(0, tenues - 1);
    if (tenues === 0) {
      fenetreGog?.fermer();
      fenetreGog = null;
    }
  };
}

/** Lot C4c-3 : « Annuler » de la fenêtre d'attente GOG. La fenêtre passe en « Arrêt… », la file des lectures est vidée,
 * et le cœur arrête VRAIMENT la lecture (fenêtres de GOG fermées) ; la fenêtre se ferme quand la lecture a fini. */
export function annulerLectureGog() {
  annulations++;
  fenetreGog?.arret();
  void api.gogLectureAnnuler().catch(() => false);
}

/** La ligne quand GOG Galaxy est ouvert sur un autre compte que ceux de Frogtend (lot C4b). */
export const MESSAGE_GALAXY_AUTRE_COMPTE =
  'GOG Galaxy est ouvert sur un autre compte que ceux de Frogtend : pour installer ses jeux, change de compte dans GOG Galaxy, ou ajoute ce compte ici.';

/** Les comptes GOG à montrer : ceux du profil OUVERT seulement (jamais l'état lu pour un autre profil). */
export function comptesGogAffiches(): CompteGogEtat[] {
  return gog.etatProfil === (etat.profilOuvert?.id ?? null) ? (gog.etat?.comptes ?? []) : [];
}

/** L'état de la dernière lecture d'un compte ajouté, pour le profil ouvert seulement. */
export function etatLectureCompteGog(cle: string): { expire: boolean; partiel: boolean } | null {
  return gog.erreurProfil === (etat.profilOuvert?.id ?? null) ? (gog.comptes[cle] ?? null) : null;
}


/** La connexion du profil ouvert à GOG a-t-elle expiré (dernière lecture) ? */
export function connexionGogExpiree(): boolean {
  return gog.expire && gog.erreurProfil === (etat.profilOuvert?.id ?? null);
}

/** Le profil ouvert est-il connecté à GOG (dernier état connu, jeu offert ou lecture de ses jeux) ? */
export function connecteAGog(): boolean {
  return etat.profil.gratuits.connectes.gog === true;
}

/** La connexion du profil à GOG a expiré : dit sans alarmer, les jeux déjà importés restent. */
export const MESSAGE_GOG_EXPIRE = messageExpire('GOG', '');

/** Le message d'une connexion GOG expirée selon l'écran (« au bureau » depuis Taodbox). */
export function messageGogExpire(chemin: string): string {
  return messageExpire('GOG', chemin);
}

/** Juste après la fenêtre de connexion fermée, GOG ne montre pas le compte connecté (fenêtre fermée trop tôt). Le
 * bouton nommé est celui que le bloc affiche alors : « Me reconnecter » pour un compte déjà connu, sinon « Se
 * connecter » (pur, testé). */
export function messageGogPasConnecte(connu: boolean): string {
  return `🔑 GOG ne te montre pas connecté : clique « 🔑 ${connu ? 'Me reconnecter à GOG' : 'Se connecter à GOG'} », connecte-toi dans la fenêtre, puis ferme-la.`;
}

/** Sans GOG Galaxy sur ce PC, « ⬇ Installer » ne peut rien pour l'instant (lot C4c) : la fin du message des jeux
 * nouveaux le dit (pur, testé). */
export function sansGalaxy(texte: string): string {
  return texte.replace(/Il s’installe avec ⬇ Installer\.$/, 'Installe GOG Galaxy pour l’installer.').replace(/(Ils|Les autres) s’installent avec ⬇ Installer\.$/, 'Installe GOG Galaxy pour les installer.');
}

/** La ligne d'état quand la bibliothèque de GOG Galaxy n'a pas pu être lue en entier (pas une erreur : rien n'est
 * perdu). */
export const MESSAGE_GOG_PARTIEL = 'Liste partielle de GOG pour l’instant : clique « 🔄 Mettre à jour mes jeux GOG » (GOG peut te demander de confirmer ta connexion).';

/** La ligne d'état « liste partielle » vaut-elle pour le profil ouvert ? */
export function listeGogPartielle(): boolean {
  return gog.partiel && gog.erreurProfil === (etat.profilOuvert?.id ?? null);
}

/** La manière de lancer une lecture : à la main (bouton), juste après la connexion, ou à l'ouverture de Frogtend. */
export type ModeImportGog = 'main' | 'connexion' | 'discret';

/** Ce qu'une lecture GOG fait dire (pur, testé) : comme Steam ; juste après la connexion, « ✅ Connecté à GOG » d'abord,
 * et un compte vu déconnecté n'est pas une connexion « expirée » ; `connu` : le compte était déjà connu (le bouton
 * affiché est alors « Me reconnecter »). Sans GOG Galaxy, rien ne promet « ⬇ Installer ». */
export function annonceImportGog(r: ImportGog, mode: ModeImportGog, chemin = '', connu = false): { texte: string; ton?: 'alerte' } | null {
  const fin = (a: { texte: string; ton?: 'alerte' } | null) => (a && !r.reconnecter && !r.galaxy ? { ...a, texte: sansGalaxy(a.texte) } : a);
  if (mode === 'connexion') {
    if (r.reconnecter) return { texte: messageGogPasConnecte(connu), ton: 'alerte' };
    const a = fin(annonceImport('gog', 'GOG', r, true, chemin));
    return a && { texte: `✅ Connecté à GOG. ${a.texte}` };
  }
  return fin(annonceImport('gog', 'GOG', r, mode === 'main', chemin));
}

/** La connexion GOG expirée est-elle à dire AUJOURD'HUI à ce profil, à l'ouverture de Frogtend ? Une fois par jour. */
/** Lot C4b : `cle` = la clé d'un compte AJOUTÉ (sa propre clé « une fois par jour » : `frogtend.gogExpire.<profil>.<clé>`) ;
 * sans elle, le compte du navigateur du profil (clé d'avant, `frogtend.gogExpire.<profil>`, inchangée). */
export function direGogExpireAujourdhui(profil: string, jour: string, stockage: Pick<Storage, 'getItem' | 'setItem'> | null, cle?: string): boolean {
  return direUneFoisParJour(cleExpireGog(profil, cle), jour, stockage);
}

function cleExpireGog(profil: string, cle?: string): string {
  return cle ? `frogtend.gogExpire.${profil}.${cle}` : `frogtend.gogExpire.${profil}`;
}

/** Attend la fin de la récupération du jeu offert de GOG (au plus `plafondMs`) ; faux si le profil a changé ou si elle
 * dure trop. */
async function attendreFinRecolte(profil: string | null, gen: number, plafondMs = 6 * 60_000): Promise<boolean> {
  const fin = Date.now() + plafondMs;
  while (gratuits.boutique === 'gog') {
    // Lot C4c-3 : « Annuler » pendant l'attente : rien ne repart.
    if (Date.now() > fin || annulations !== gen || !toujoursLeMeme(profil, etat.profilOuvert?.id)) return false;
    await new Promise((ok) => setTimeout(ok, 500));
  }
  return toujoursLeMeme(profil, etat.profilOuvert?.id);
}

/** La lecture en cours (une seule promesse à la fois) et le profil pour lequel elle tourne. */
let courant: { profil: string | null; promesse: Promise<boolean> } | null = null;

/** Met à jour les jeux du compte GOG (lot C4a) : à la main ou juste après la connexion, dans une fenêtre d'attente
 * bloquante avec « Annuler » (lot C4c-3) qui reste jusqu'à la fin, même pendant l'attente d'une autre lecture ;
 * discrètement à l'ouverture de Frogtend (sans fenêtre). Une lecture déjà en cours : la discrète du même profil la
 * rejoint ; les autres attendent sa fin PUIS relancent (sauf après « Annuler »). Le profil changé pendant l'attente :
 * silence (la fenêtre se ferme quand même). Rend vrai si la liste a été mise à jour. */
export async function mettreAJourGog(mode: ModeImportGog = 'main'): Promise<boolean> {
  const tenue: { rendre: (() => void) | null } = { rendre: null };
  const montrer = () => {
    if (mode !== 'discret' && !tenue.rendre) tenue.rendre = tenirFenetreGog('lecture');
  };
  try {
    return await mettreAJourGogEnFile(mode, annulations, montrer);
  } finally {
    tenue.rendre?.();
  }
}

async function mettreAJourGogEnFile(mode: ModeImportGog, gen: number, montrer: () => void): Promise<boolean> {
  const profil = etat.profilOuvert?.id ?? null;
  if (courant) {
    if (mode === 'discret' && courant.profil === profil) return courant.promesse;
    montrer();
    await courant.promesse.catch(() => false);
    // Lot C4c-3 : « Annuler » pendant l'attente vide la file : rien ne repart seul.
    if (annulations !== gen) {
      if (mode !== 'discret' && toujoursLeMeme(profil, etat.profilOuvert?.id)) toast(MESSAGE_GOG_ARRETEE);
      return false;
    }
    return mettreAJourGogEnFile(mode, gen, montrer);
  }
  const promesse = importerConnecte(mode, profil, gen, montrer);
  courant = { profil, promesse };
  try {
    return await promesse;
  } finally {
    if (courant?.promesse === promesse) courant = null;
  }
}

/** Ce qui suit une lecture (ou une récupération du jeu offert qui a vu le compte déconnecté) : l'état, le message. */
async function conclure(r: ImportGog, mode: ModeImportGog, profil: string | null, connuAvant: boolean) {
  // Lot C4c-3 : arrêtée avant d'avoir rien lu : rien n'est su de la connexion (ni « expirée », ni erreur effacée) ;
  // seul l'arrêt est dit.
  if (arretSansLecture(r)) {
    if (mode !== 'discret') toast(MESSAGE_GOG_ARRETEE);
    return;
  }
  gog.erreurProfil = profil;
  // Lot C4b : un profil qui n'a QUE des comptes ajoutés (jamais connecté par son navigateur) : « pas connecté » n'est
  // pas une connexion expirée (sauf juste après « Se connecter », qui le dit autrement).
  const rp: ImportGog = mode !== 'connexion' && !connuAvant ? { ...r, reconnecter: false } : r;
  // « Expirée » seulement pour un compte qui était connecté (une première connexion pas finie n'a rien d'expiré).
  gog.expire = rp.reconnecter && (mode !== 'connexion' || connuAvant);
  gog.erreur = gog.expire ? messageGogExpire('/boutiques') : r.erreur ? `Mise à jour de ton compte GOG impossible : ${r.erreur}` : null;
  gog.comptes = {};
  for (const c of r.comptes ?? []) gog.comptes[c.cle] = { expire: c.reconnecter, partiel: c.partiel };
  const m = annonceConclusionGog(rp, mode, connuAvant, {
    chemin: cheminActuel(),
    enPartie: partie.enJeu !== null,
    places: new Map((gog.etat?.comptes ?? []).map((c, i) => [c.cle, i])),
    direAujourdhui: (cle?: string) => direGogExpireAujourdhui(profil ?? '', aujourdhui(), stockageLocal(), cle),
  });
  if (m) toast(m.texte, m.ton);
}

/** Le message UNIQUE d'une lecture de tous les comptes GOG (lot C4b, revue ; pur, testé) : le compte du navigateur
 * (expiré, pas connecté, erreur), les jeux nouveaux de TOUS les comptes (même quand le compte du navigateur a échoué),
 * puis les comptes ajoutés dont la connexion est perdue, réunis en une phrase. Rien n'a été lu (`lus` 0) : pas de
 * « Rien de nouveau ». À l'ouverture (discret) : jamais pendant une partie, une connexion perdue une fois par jour
 * (`direAujourdhui`, par compte), une erreur jamais. */
export function annonceConclusionGog(
  r: ImportGog,
  mode: ModeImportGog,
  connuAvant: boolean,
  o: { chemin: string; enPartie: boolean; places: Map<string, number>; direAujourdhui: (cle?: string) => boolean },
): { texte: string; ton?: 'alerte' } | null {
  const discret = mode === 'discret';
  if (discret && o.enPartie) return null;
  // Lot C4c-3 : arrêtée par « Annuler » : une seule phrase (ce qui est lu reste) ; jamais rien en lecture discrète.
  if (r.annule) return discret ? null : { texte: MESSAGE_GOG_ARRETEE };
  const morceaux: string[] = [];
  let alerte = false;
  const lu = r.lus === undefined ? !r.reconnecter && !r.erreur : r.lus > 0;
  if (r.erreur) {
    if (!discret) {
      morceaux.push(`Mise à jour de ton compte GOG impossible : ${r.erreur}`);
      alerte = true;
    }
  } else if (r.reconnecter) {
    const a = annonceImportGog(r, mode, o.chemin, connuAvant);
    if (a && (!discret || o.direAujourdhui())) {
      morceaux.push(a.texte);
      alerte = true;
    }
  }
  if (!r.erreur && !r.reconnecter) {
    const a = lu ? annonceImportGog(r, mode, o.chemin, connuAvant) : null;
    if (a) morceaux.push(a.texte);
  } else if (r.nouveaux > 0) {
    // Le compte du navigateur a échoué, mais les comptes ajoutés ont apporté des jeux : le dire aussi.
    const n = messageNouveaux([['gog', r.nouveaux, r.nouveaux_installes]]);
    if (n) morceaux.push(r.galaxy ? n : sansGalaxy(n));
  }
  const noms = (r.comptes ?? []).filter((c) => c.reconnecter && (!discret || o.direAujourdhui(c.cle))).map((c) => nomCompteGog(c, o.places.get(c.cle) ?? 0));
  if (noms.length) {
    morceaux.push(messageGogComptesExpires(noms, o.chemin));
    alerte = true;
  }
  return morceaux.length ? { texte: morceaux.join(' '), ton: alerte ? 'alerte' : undefined } : null;
}

/** Lot C4c-3 : la lecture a été arrêtée par « Annuler » avant d'avoir lu un seul compte (pur, testé). */
export function arretSansLecture(r: ImportGog): boolean {
  return r.annule === true && !r.lus;
}

/** Ce qu'une lecture apprend de la connexion du compte du navigateur (pur, testé) : `connexion` (vu déconnecté),
 * `connecte` (au moins un compte lu), ou rien (échec, ou arrêt avant toute lecture). */
export function connexionVueGog(r: ImportGog): 'connexion' | 'connecte' | null {
  if (r.erreur || arretSansLecture(r)) return null;
  if (r.reconnecter) return 'connexion';
  return r.lus === undefined || r.lus > 0 ? 'connecte' : null;
}

/** Un compte ajouté a-t-il été lu (lot C4b) ? */
function unAjouteLu(r: ImportGog): boolean {
  return (r.comptes ?? []).some((c) => !c.reconnecter && !c.partiel);
}

async function importerConnecte(mode: ModeImportGog, profil: string | null, gen: number, montrer: () => void): Promise<boolean> {
  // À l'ouverture : revérifié juste avant d'ouvrir la fenêtre cachée (une partie a pu commencer entre-temps).
  if (mode === 'discret' && partie.enJeu !== null) return false;
  const aLaMain = mode !== 'discret';
  const connuAvant = connecteAGog() || gog.etat?.connu === true;
  // Jamais en même temps que la récupération du jeu offert de GOG (même compte, même fenêtre de GOG). Juste après une
  // connexion, on ATTEND sa fin (une première connexion doit importer) ; à la main, on le dit ; au démarrage, rien.
  if (gratuits.boutique === 'gog') {
    if (mode === 'connexion') {
      montrer();
      if (!(await attendreFinRecolte(profil, gen))) {
        if (annulations !== gen && toujoursLeMeme(profil, etat.profilOuvert?.id)) toast(MESSAGE_GOG_ARRETEE);
        return false;
      }
    } else {
      if (aLaMain) toast('⏳ Frogtend récupère le jeu offert de GOG : réessaie dans un moment.', 'alerte');
      return false;
    }
  }
  // Au démarrage, la récupération du jeu offert vient de trouver le compte déconnecté (sa fenêtre est ouverte pour se
  // connecter) : c'est une connexion expirée, sans rien redemander à GOG.
  if (mode === 'discret' && gratuits.gogDeconnecte) {
    await conclure({ reconnecter: true, total: 0, nouveaux: 0, nouveaux_installes: 0, galaxy: true }, mode, profil, connuAvant);
    return false;
  }
  // Lot C4c-3 : la fenêtre d'attente (à la main et juste après la connexion), jamais en lecture discrète.
  montrer();
  // L'écoute des annonces du cœur (la fenêtre change de temps) est prête AVANT la lecture.
  if (aLaMain) await ecouterFermetures();
  gog.enCours = true;
  gog.profilImport = profil;
  gratuits.lectureGog = true;
  try {
    // La page de connexion façon Galaxy peut s'afficher quand la personne est là (« Se connecter » ou « 🔄 Mettre à jour
    // mes jeux GOG » — Seb 21/11 : sinon la lecture à la main abandonnait en silence), jamais en lecture discrète ni
    // pendant une partie.
    // Lot C4b : juste après que la personne s'est connectée elle-même, un compte du navigateur oublié est relu.
    const r = await api.gogImporterConnecte(mode !== 'discret' && partie.enJeu === null, mode === 'connexion');
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return false;
    // Un seul état de connexion GOG (jeu offert et jeux du compte) : ce que la lecture a vu le met à jour (une lecture
    // en ÉCHEC du compte du navigateur ne dit rien de sa connexion : rien n'est noté).
    // Lot C4c-3 : « connecté » seulement si un compte a été lu ; un arrêt avant toute lecture ne note rien.
    const vu = connexionVueGog(r);
    if (vu) await noterConnexion('gog', vu, profil);
    if (vu === 'connecte') gratuits.gogDeconnecte = false;
    await conclure(r, mode, profil, connuAvant);
    // Rien n'a été lu ni rangé : rien à relire.
    if (arretSansLecture(r)) return false;
    // Un arrêt voulu n'est pas une « liste partielle » (la suite viendra à la prochaine mise à jour, déjà dit).
    gog.partiel = !r.annule && !r.reconnecter && !r.erreur && r.bibliotheque_galaxy === false;
    if ((r.reconnecter || r.erreur) && !unAjouteLu(r)) {
      // Lot C4b : l'état des comptes ajoutés (connexion perdue…) se relit quand même.
      if (r.comptes?.length) await lireGog();
      return false;
    }
    gog.imports++;
    await rafraichirLudotheque();
    await lireGog();
    return true;
  } catch (err) {
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return false;
    gog.erreurProfil = profil;
    gog.expire = false;
    gog.erreur = `Mise à jour de tes jeux GOG impossible : ${motifDuRefus(err)}`;
    if (aLaMain) toast(gog.erreur, 'erreur');
    return false;
  } finally {
    gratuits.lectureGog = false;
    if (gog.profilImport === profil) {
      gog.enCours = false;
      gog.profilImport = null;
    }
  }
}

/** Oublie l'état de lecture d'un AUTRE profil que celui ouvert (`toujours` : même le sien, nouvelle ouverture). */
function oublierEtatImport(toujours: boolean) {
  if (toujours || gog.erreurProfil !== (etat.profilOuvert?.id ?? null)) {
    gog.erreur = null;
    gog.expire = false;
    gog.erreurProfil = null;
    gog.partiel = false;
    gog.comptes = {};
  }
}

export async function lireGog() {
  oublierEtatImport(false);
  const profil = etat.profilOuvert?.id ?? null;
  const e = await api.gogEtat().catch(() => null);
  // Un profil changé pendant la lecture : l'état lu n'est pas le sien.
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  gog.etat = e;
  gog.etatProfil = profil;
}

/** À chaque ouverture de Frogtend, en tâche de fond : si le profil est connecté à GOG (ou que ses jeux ont déjà été
 * lus), ses jeux possédés sont relus. Jamais pendant une partie ; appelée APRÈS la récupération du jeu offert de GOG
 * (`+layout.svelte`). `profil` : celui pour lequel elle a été demandée ; un autre profil ouvert entre-temps (elle
 * arrive en retard) : rien, pas même l'état du nouveau profil effacé. Une erreur reste dans la ligne d'état du bloc
 * GOG, sans message (seule une connexion expirée est dite, une fois par jour). */
export async function gogAuDemarrage(profil: string | null | undefined = etat.profilOuvert?.id) {
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  oublierEtatImport(true);
  void ecouterFermetures();
  if (partie.enJeu !== null) return;
  const e = await api.gogEtat().catch(() => null);
  if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return;
  gog.etat = e;
  gog.etatProfil = profil ?? null;
  // Lot C4b : aussi un profil qui n'a que des comptes ajoutés.
  if (!connecteAGog() && e?.connu !== true && !e?.comptes?.length) return;
  await mettreAJourGog('discret');
}

/** Lot LU2b-4a : l'écoute des fenêtres de GOG, posée dès l'ouverture du profil (la relecture des jeux du compte part
 * maintenant par la minuterie des jeux offerts, parfois plus tard : une fenêtre de jeu offert montrée au retour au
 * bureau doit quand même faire relire les jeux à sa fermeture). */
export function ecouterFenetresGog() {
  void ecouterFermetures();
}

/** L'annonce du cœur « fenêtre de GOG fermée par la personne » (pure, testée) : vraie seulement pour le profil qui l'a
 * ouverte, s'il est toujours ouvert. */
export function fermeturePourMoi(p: { boutique?: unknown; profil?: unknown } | null | undefined, ouvert: string | null | undefined): boolean {
  return !!p && p.boutique === 'gog' && typeof p.profil === 'string' && toujoursLeMeme(p.profil, ouvert);
}

/** Le message quand la fenêtre de connexion façon Galaxy s'affiche (GOG demande de se connecter) ; lot C4b : il nomme le
 * compte attendu quand Frogtend connaît son pseudo (pur, testé). */
export function messageGogFenetre(attendu?: unknown): string {
  const nom = typeof attendu === 'string' ? attendu.trim().slice(0, 40) : '';
  return `🔑 Connecte-toi à GOG${nom ? ` avec ton compte « ${nom} »` : ''} dans sa fenêtre (elle vient de s’ouvrir) : tes jeux arriveront ensuite.`;
}
export const MESSAGE_GOG_FENETRE = messageGogFenetre();

/** L'écoute des fenêtres de GOG fermées par la personne (connexion, ou jeu offert qui demandait de se connecter) : une
 * seule, pour toute la vie de Frogtend ; à chaque fermeture, les jeux du compte sont lus (se connecter vaut accord). */
let arreterEcoute: (() => void) | null = null;
let ecouteEnPreparation: Promise<boolean> | null = null;

/** Met l'écoute en place si elle ne l'est pas ; rend vrai si elle vient d'être créée. */
async function ecouterFermetures(): Promise<boolean> {
  if (!isTauri()) return false;
  if (arreterEcoute) return false;
  if (ecouteEnPreparation) return ecouteEnPreparation.then(() => false);
  ecouteEnPreparation = Promise.all([
    listen<{ boutique: string; profil: string }>('gratuits-ferme', (e) => {
      if (fermeturePourMoi(e.payload, etat.profilOuvert?.id)) void mettreAJourGog('connexion');
    }),
    // Lot C5 : GOG demande de se connecter dans la fenêtre de la connexion façon Galaxy, qui vient de s'afficher.
    listen<{ profil: string; compte?: string }>('gog-connexion-montree', (e) => {
      if (!fermeturePourMoi({ boutique: 'gog', profil: e.payload?.profil }, etat.profilOuvert?.id)) return;
      // Lot C4c-3 : la fenêtre d'attente passe au temps de la connexion (le compte attendu nommé) ; sans elle, un message.
      if (fenetreGog) fenetreGog.maj(TITRE_GOG_CONNEXION, messageConnexionGog({ attendu: e.payload?.compte }));
      else toast(messageGogFenetre(e.payload?.compte), 'alerte');
    }),
    // Lot C4c-3 : connecté (ou fenêtre de connexion fermée) : la fenêtre d'attente revient à la lecture.
    listen<{ profil: string }>('gog-lecture-commence', (e) => {
      if (fermeturePourMoi({ boutique: 'gog', profil: e.payload?.profil }, etat.profilOuvert?.id)) fenetreGog?.maj(TITRE_GOG_LECTURE, MESSAGE_GOG_LECTURE);
    }),
    // Lot C4b : Google refuse la connexion dans la fenêtre (navigateur intégré) : la marche à suivre.
    listen<{ profil: string }>('gog-google-refuse', (e) => {
      if (fermeturePourMoi({ boutique: 'gog', profil: e.payload?.profil }, etat.profilOuvert?.id)) toast(MESSAGE_GOG_GOOGLE, 'alerte');
    }),
  ])
    .then(([a, b, c, d]) => {
      arreterEcoute = () => {
        a();
        b();
        c();
        d();
      };
      return true;
    })
    .catch(() => false)
    .finally(() => (ecouteEnPreparation = null));
  return ecouteEnPreparation;
}

function oublierEcoute() {
  arreterEcoute?.();
  arreterEcoute = null;
}

/** Se connecter à GOG (ou se reconnecter) : sa page officielle s'ouvre ; à la fermeture de la fenêtre, Frogtend lit
 * les jeux du compte (se connecter vaut accord, Seb 21/11). Frogtend ne voit jamais le mot de passe. */
export async function connexionGog() {
  if (gogOccupe()) return;
  gog.connexionEnCours = true;
  let nouvelle = false;
  try {
    nouvelle = await ecouterFermetures();
    await api.gratuitsConnexion('gog');
    toast('🔑 Connecte-toi à GOG dans la fenêtre qui s’ouvre, puis ferme-la : tes jeux GOG entreront dans ta ludothèque. Frogtend ne voit jamais ton mot de passe.');
  } catch (err) {
    // Seule l'écoute créée par CE clic est retirée.
    if (nouvelle) oublierEcoute();
    toast(`Impossible d’ouvrir GOG : ${motifDuRefus(err)}`, 'erreur');
  } finally {
    gog.connexionEnCours = false;
  }
}

/** Lot C4b (Seb 22/11) : « ➕ Ajouter un compte GOG ». La page de connexion de GOG s'ouvre (fenêtre à part, rien n'y
 * reste) ; ses jeux entrent dans la ludothèque (se connecter vaut accord). Un compte déjà là est refusé par le cœur.
 * Rend vrai si un compte a été ajouté ou reconnecté. */
export async function ajouterCompteGog(): Promise<boolean> {
  if (gogOccupe()) return false;
  // Jamais une fenêtre de connexion par-dessus une partie.
  if (partie.enJeu !== null) {
    toast('⏳ Une partie est en cours : ajoute ton compte GOG quand elle sera finie.', 'alerte');
    return false;
  }
  const profil = etat.profilOuvert?.id ?? null;
  gog.ajoutEnCours = true;
  // Lot C4c-3 : la fenêtre d'attente, d'abord au temps de la connexion ; « Annuler » y ferme la page de GOG.
  const rendre = tenirFenetreGog('connexion', comptesGogAffiches().length > 0);
  try {
    // L'écoute des annonces du cœur (Google qui refuse la fenêtre…).
    await ecouterFermetures();
    const r = await api.gogAjouterCompte();
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return false;
    rendre();
    if (!r.fait) {
      toast(r.annule ? MESSAGE_AJOUT_GOG_ANNULE : 'Fenêtre fermée : aucun compte GOG ajouté.');
      return false;
    }
    delete gog.comptes[r.cle];
    try {
      stockageLocal()?.removeItem(cleExpireGog(profil ?? '', r.cle));
    } catch {
      // Stockage refusé : rien à retirer.
    }
    const m = messageAjoutGog(r);
    toast(m.texte, m.ton);
    // Taodbox relit ses cartes « à installer ».
    gog.imports++;
    await rafraichirLudotheque();
    await lireGog();
    return true;
  } catch (err) {
    if (toujoursLeMeme(profil, etat.profilOuvert?.id)) toast(`Impossible d’ajouter ce compte GOG : ${motifDuRefus(err)}`, 'erreur');
    return false;
  } finally {
    rendre();
    gog.ajoutEnCours = false;
  }
}

/** Lot C4b : « Oublier ce compte » GOG, après confirmation. La liste est réécrite, puis sa connexion oubliée ; le compte
 * du navigateur : Frogtend se déconnecte aussi de GOG (cookies gog.com seulement). Ses jeux restent dans la ludothèque.
 * Rend vrai si le compte a été oublié (l'appelant déplace alors le focus : sa ligne disparaît). */
export async function oublierCompteGog(c: CompteGogEtat, place: number): Promise<boolean> {
  if (gogOccupe()) return false;
  const nom = nomCompteGog(c, place);
  const q = confirmationOubliGog(nom, c.profil);
  const oui = await confirmer(q.titre, { message: q.message, libelleValider: 'Oublier', danger: true });
  if (!oui || gogOccupe()) return false;
  const profil = etat.profilOuvert?.id ?? null;
  gog.oubliEnCours = c.cle;
  try {
    const r = await api.gogOublierCompte(c.cle);
    if (!toujoursLeMeme(profil, etat.profilOuvert?.id)) return true;
    delete gog.comptes[c.cle];
    if (c.profil) {
      // Frogtend n'est plus connecté à GOG par son navigateur (jeu offert compris) : plus de « connexion expirée ».
      await noterConnexion('gog', 'connexion', profil);
      oublierEtatImport(true);
    }
    try {
      stockageLocal()?.removeItem(cleExpireGog(profil ?? '', c.profil ? undefined : c.cle));
    } catch {
      // Stockage refusé : rien à retirer.
    }
    await lireGog();
    // Taodbox relit ses cartes (les jeux restent ; leur état peut changer).
    gog.imports++;
    const m = messageOubliGog(r, nom);
    toast(m.texte, m.ton);
    return true;
  } catch (err) {
    if (toujoursLeMeme(profil, etat.profilOuvert?.id)) toast(`Impossible d’oublier ce compte GOG : ${motifDuRefus(err)}`, 'erreur');
    return false;
  } finally {
    gog.oubliEnCours = null;
  }
}
