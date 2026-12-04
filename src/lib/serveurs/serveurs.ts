// 🕹 Les serveurs de jeux de la maison (contrat 1.56, lot Serveurs SV1 « Voir ») : les textes montrés et la cadence du
// relevé, en fonctions pures (testées). Ce que chacun voit (noms des joueurs, demandeur) est décidé par Firehouse : la
// DONNÉE décide, jamais le grade local.

/** Un serveur tel que le cœur le rend (`serveurs::Serveur`). */
export interface Serveur {
  cle: string;
  nom: string;
  /** La clé du jeu (« minecraft »). */
  jeu: string;
  /** Le nom du jeu à MONTRER (« Minecraft ») : servi par Firehouse, sinon la clé avec sa majuscule — calculé par le
   * cœur (`serveurs::nom_du_jeu`, la seule règle). */
  jeu_nom: string;
  description: string;
  /** Le chemin d'une image servie par l'API, sinon `null` (un bandeau au nom du jeu). */
  image: string | null;
  /** 4.41.5 : l'empreinte de l'image (24 hexa), gardée alors sur le PC par profil ; `null`/absente : pas gardée. */
  image_empreinte?: string | null;
  statut: 'en_ligne' | 'demarre' | 'arrete' | 'injoignable' | 'inconnu' | string;
  /** Secondes UTC. */
  depuis: number | null;
  version: string | null;
  motd: string | null;
  /** Dans l'ordre servi : `[[libellé, valeur], …]`. */
  caracteristiques: [string, string][];
  /** Absent hors ligne (jamais gardé sur le disque). */
  mot_de_passe: string | null;
  /** Un mot de passe est-il servi ? (gardé hors ligne, sans le secret) */
  a_mot_de_passe: boolean;
  /** Toujours l'adresse extérieure (elle marche aussi à la maison). */
  adresse: string | null;
  joueurs: { nombre: number | null; max: number | null; noms: string[] | null };
  demande: { id: number | null; cree_le: number | null; mienne: boolean; demandeur: string | null } | null;
  /** 4.17.0 : la dernière demande TRAITÉE de la personne (son auteur seul, moins de 24 h) ; jamais gardée hors ligne.
   * `motif` borné par le cœur, `null` si vide. */
  derniere_demande?: { id: number | null; etat: 'refusee' | 'echec' | 'demarree' | 'annulee' | string; motif: string | null; traite_le: number | null } | null;
  droits: { voir: boolean; demander: boolean; valider: boolean; piloter: boolean };
  /** SV4 : la révision de la recette du client (lue par le cœur seulement). */
  recette?: string | null;
  /** Besoin 67 : la révision des textes de la recette (lue par le cœur seulement ; absente d'une liste plus ancienne). */
  recette_textes?: string | null;
  /** SV4 : de quoi jouer au jeu de ce serveur (recette de forme Palworld), sinon `null`. */
  jouer?: JeuServeur | null;
  /** SV5 : de quoi jouer par un programme déjà installé sur ce PC (forme Minecraft : Prism Launcher lancé en place),
   * sinon `null`. */
  programme?: ProgrammeServeur | null;
  /** SV4 : la recette servie sort du contrat connu : refusée en entier (une ligne neutre, aucun bouton). */
  recette_hors_contrat?: boolean;
}

/** SV4 : de quoi jouer au jeu d'un serveur (`serveurs::JeuServeur`) — tout vient de la recette de Firehouse, jamais
 * écrit en dur (ni le nom du jeu, ni son numéro Steam). */
export interface JeuServeur {
  /** Le nom du jeu (« Palworld »). */
  jeu: string;
  /** « steam » (la seule boutique de SV4). */
  boutique: string;
  appid: string;
  /** L'adresse à taper dans le jeu (« hôte:port », vérifiée par le cœur). */
  adresse: string;
  /** Ce qu'il faut faire à la main dans le jeu (texte servi, borné), s'il est servi. */
  a_la_main: string | null;
  /** L'id LOCAL du jeu dans la ludothèque de ce PC, calculé par le cœur depuis la recette (01/12) ; absent : inconnu. */
  id_jeu?: number | null;
}

/** SV5 : de quoi jouer par un programme déjà installé (`serveurs::ProgrammeServeur`). Le dossier n'y est jamais : il
 * reste dans le cœur. */
export interface ProgrammeServeur {
  programme: string;
  arguments: string[];
  appid_existant: string | null;
  version_installeur: string;
  /** L'id de la partie (`id_boutique("serveur", cle)`), calculé par le cœur. */
  id_jeu?: number | null;
  /** SV6 : l'installeur (vérifiés par le cœur ; absents d'une liste ancienne). */
  sha256?: string;
  taille?: number;
  /** SV6 (besoin 69) : la taille installée en octets, si Firehouse la sert. */
  taille_installee?: number | null;
  /** SV6 : ce que le jeu télécharge encore au 1er lancement (« ≈ 1,2 Go »), tiré du texte servi. */
  taille_typique?: string | null;
}

/** SV6 : la fenêtre d'accord d'une installation (`serveurs_installation::PreparationHikari`). */
export interface PreparationHikari {
  nom: string;
  taille: number;
  taille_installee: number | null;
  taille_typique: string | null;
  /** Le dossier choisi par le cœur (montré à la personne, jamais journalisé), renvoyé avec le « oui ». */
  dossier: string;
  /** L'empreinte de l'installeur annoncé, renvoyée avec le « oui » (autre chose : l'accord est à redemander). */
  sha256: string;
  libre: number | null;
  deja_recus: number;
  /** Pourquoi rien ne se fera (pas de place, dossier pas vide…) : dit dans une fenêtre, rien ne se télécharge. */
  refus: string | null;
}

/** SV6 : ce qu'une installation a donné. */
export interface BilanHikari {
  /** SV7 (mineur de SV6) : `accord_a_redemander` — le même installeur, mais le dossier des jeux a changé depuis le oui. */
  issue: 'installe' | 'en_attente' | 'nouvel_installeur' | 'accord_a_redemander' | 'simule';
}

/** SV7 : un rangement noté par le cœur (`serveurs_rangement::VueRangement`). `en_cours` : ce Frogtend y travaille ;
 * `interrompu` : « ▶ Finir le rangement » / « ↩ Remettre comme avant » ; `fini` : la copie de sécurité est gardée. */
export interface VueRangement {
  etat: 'en_cours' | 'interrompu' | 'fini';
  /** L'ancienne installation est déjà retirée : jamais « Fermer quand même ». */
  apres_retrait: boolean;
  abri_octets: number;
  /** Une partie a réussi depuis : « 🗑 Effacer la copie de sécurité » est proposé. */
  abri_effacable: boolean;
  /** Le jeu a changé de dossier (pas un retour arrière) : la première partie demandera d'autoriser Java. */
  deplace?: boolean;
  /** Les fichiers qui ne sont QUE dans la copie (une autre instance de Prism…) : dit avant d'effacer. */
  hors_garde?: number;
}

/** SV7 : l'état de l'installation pour la carte (`serveurs_installation::EtatInstallationHikari`). */
export interface EtatInstallationHikari {
  en_cours: boolean;
  nouvelle_version: boolean;
  /** L'installation est rangée HORS de Frogtend et la recette sait la ranger (toujours faux tant que c'est caché). */
  hors_frogtend?: boolean;
  rangement?: VueRangement | null;
}

/** SV7 : la fenêtre « 📦 Ranger … dans Frogtend ? » (`serveurs_rangement::PreparationRangement`). */
export interface PreparationRangement {
  nom: string;
  /** Le nouveau dossier (montré, jamais journalisé), renvoyé avec le « oui ». */
  dossier: string;
  /** L'ancien dossier (jamais montré), renvoyé avec le « oui » : l'accord vaut pour lui. */
  ancien: string;
  sha256: string;
  besoin: number;
  /** « D: ». */
  lecteur: string;
  libre: number | null;
  /** Ce qui reste à télécharger de l'installeur. */
  installeur: number;
  /** La durée estimée par le cœur, en minutes. */
  minutes: number;
  refus: string | null;
}

/** SV7 : ce qu'un geste de rangement a donné (`serveurs_rangement::BilanRangement`). */
export interface BilanRangement {
  issue: 'range' | 'interrompu' | 'accord_a_redemander' | 'nouvel_installeur' | 'remis' | 'remis_rate' | 'simule';
  /** Le dossier de la copie de sécurité (`remis_rate` : à montrer, « Ne supprime pas ce dossier »). */
  abri: string | null;
  /** Pourquoi c'est interrompu (sans chemin). */
  raison: string | null;
}

/** Une lecture (`serveurs::Lecture`). */
export interface LectureServeurs {
  etat: 'ok' | 'hors_ligne' | 'injoignable';
  /** Secondes UTC de la liste montrée. */
  vue_le: number | null;
  serveurs: Serveur[];
}

/** Le statut en mots simples, et le ton de son étiquette (`.tag ok/warn/err`, ou neutre). Un statut inconnu : neutre,
 * jamais vert. `vuLe` (secondes UTC) : l'état est ANCIEN (hors ligne, relecture ratée) → ton neutre et « (vu à HH:MM) ». */
export function statutAffiche(statut: string, vuLe: number | null = null): { texte: string; ton: '' | 'ok' | 'warn' | 'err' } {
  const s = statutDuJour(statut);
  return vuLe === null ? s : { texte: `${s.texte} (vu à ${heureMinute(vuLe)})`, ton: '' };
}

function statutDuJour(statut: string): { texte: string; ton: '' | 'ok' | 'warn' | 'err' } {
  switch (statut) {
    case 'en_ligne':
      return { texte: 'Allumé', ton: 'ok' };
    case 'demarre':
      return { texte: 'Il démarre…', ton: 'warn' };
    case 'arrete':
      return { texte: 'Éteint', ton: '' };
    case 'injoignable':
      return { texte: 'Ne répond pas', ton: 'err' };
    default:
      return { texte: 'État inconnu', ton: '' };
  }
}

/** « depuis 2 h » (secondes UTC ; `maintenant` en millisecondes). Rien si la date manque. */
export function depuisTexte(depuis: number | null, maintenant: number): string {
  if (depuis === null || !Number.isFinite(depuis)) return '';
  const s = Math.max(0, Math.floor(maintenant / 1000 - depuis));
  if (s < 60) return 'depuis moins d’une minute';
  const min = Math.floor(s / 60);
  if (min < 60) return `depuis ${min} min`;
  const h = Math.floor(min / 60);
  if (h < 24) return `depuis ${h} h`;
  const j = Math.floor(h / 24);
  return `depuis ${j} jour${j > 1 ? 's' : ''}`;
}

/** « 👥 3 joueurs sur 20 » ; rien si le nombre n'est pas servi. */
export function joueursTexte(j: Serveur['joueurs']): string {
  if (j.nombre === null || j.nombre === undefined) return '';
  const n = `${j.nombre} joueur${j.nombre > 1 ? 's' : ''}`;
  return j.max !== null && j.max !== undefined ? `👥 ${n} sur ${j.max}` : `👥 ${n}`;
}

/** Les noms des joueurs, SEULEMENT s'ils sont servis (et non vides). */
export function nomsTexte(j: Serveur['joueurs']): string {
  return j.noms && j.noms.length ? `En jeu : ${j.noms.join(', ')}` : '';
}

/** Une demande de démarrage en attente (lecture seule en SV1) ; « par X » seulement si le demandeur est servi. */
export function demandeTexte(d: Serveur['demande']): string {
  if (!d) return '';
  if (d.mienne) return '⏳ Tu as demandé le démarrage';
  return d.demandeur ? `⏳ Démarrage demandé par ${d.demandeur}` : '⏳ Démarrage demandé';
}

/** 4.17.0 : ce qu'est devenue la dernière demande de la personne — seulement sans demande en attente, si l'état est du
 * jour (`vuLe` nul) et si le serveur n'est pas allumé ou en train de démarrer depuis (la ligne serait sans objet).
 * Refusée ou échouée : une ligne (avec le motif s'il y en a un, sinon un point final) ; démarrée, annulée, ou un état
 * inconnu : rien (le statut du serveur suffit). */
export function derniereDemandeTexte(s: Pick<Serveur, 'statut' | 'demande' | 'derniere_demande'>, vuLe: number | null): string {
  const d = s.derniere_demande;
  if (!d || s.demande || vuLe !== null || s.statut === 'en_ligne' || s.statut === 'demarre') return '';
  const motif = d.motif?.trim() ?? '';
  const phrase = d.etat === 'refusee' ? '✖ Ta demande n’a pas été acceptée' : d.etat === 'echec' ? '⚠ Le serveur n’a pas pu démarrer' : '';
  if (!phrase) return '';
  return motif ? `${phrase} : ${motif}` : `${phrase}.`;
}

/** L'adresse de l'image d'un serveur, servie par le cœur (protocole `serveur`), ou `null` sans image servie par l'API.
 * L'empreinte (si servie) entre dans l'adresse : une image changée chez Firehouse change l'adresse, et la page la relit
 * (le cœur ne lit que `largeur`). */
export function adresseImageServeur(s: Pick<Serveur, 'cle' | 'image' | 'image_empreinte'>, largeur: number): string | null {
  if (!s.image) return null;
  const empreinte = s.image_empreinte ? `&empreinte=${encodeURIComponent(s.image_empreinte)}` : '';
  return `http://serveur.localhost/${encodeURIComponent(s.cle)}?largeur=${Math.round(largeur)}${empreinte}`;
}

const heureMinute = (secondes: number) =>
  new Date(secondes * 1000).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });

/** La ligne d'état au-dessus des cartes : rien quand tout va bien. `erreurRelecture` : la dernière relecture a échoué
 * (les données d'avant restent montrées). */
export function etatAffiche(l: LectureServeurs | null, erreurRelecture: boolean, maintenant: number): string {
  if (!l) return '';
  if (l.etat === 'injoignable') return 'Pas de connexion : l’état des serveurs n’est pas disponible pour l’instant.';
  if (l.etat === 'hors_ligne') return `📴 Firehouse ne répond pas : état vu à ${l.vue_le !== null ? heureMinute(l.vue_le) : '?'}.`;
  if (erreurRelecture && l.vue_le !== null) {
    const min = Math.max(1, Math.round((maintenant / 1000 - l.vue_le) / 60));
    return `⚠ État d’il y a ${min} min.`;
  }
  return '';
}

/** Les délais du relevé (conseil de Firehouse, complément du 29/11). */
export const RELEVE = { normal: 60_000, demarrage: 20_000, rapideMax: 5 * 60_000, plafond: 5 * 60_000 } as const;

/** Le délai avant le prochain relevé : 60 s ; 20 s tant qu'un serveur démarre, pendant 5 min au plus (`rapideDepuis` :
 * le début du relevé rapide, en ms, rendu pour le tour suivant) ; après des échecs réseau, le délai double à chaque
 * fois (plafond 5 min). */
export function prochainReleve(o: { demarrage: boolean; echecs: number; rapideDepuis: number | null; maintenant: number }): {
  delai: number;
  rapideDepuis: number | null;
} {
  if (o.echecs > 0) {
    return { delai: Math.min(RELEVE.normal * 2 ** Math.min(o.echecs, 10), RELEVE.plafond), rapideDepuis: o.rapideDepuis };
  }
  if (!o.demarrage) return { delai: RELEVE.normal, rapideDepuis: null };
  const debut = o.rapideDepuis ?? o.maintenant;
  const rapide = o.maintenant - debut < RELEVE.rapideMax;
  return { delai: rapide ? RELEVE.demarrage : RELEVE.normal, rapideDepuis: debut };
}

/** Le repli de la copie : un champ caché, sélectionné, et la commande « copier » du navigateur. Vrai si c'est fait. */
export function copierParUnChamp(texte: string): boolean {
  if (typeof document === 'undefined' || typeof document.execCommand !== 'function') return false;
  const champ = document.createElement('textarea');
  champ.value = texte;
  champ.setAttribute('readonly', '');
  champ.setAttribute('aria-hidden', 'true');
  champ.style.position = 'fixed';
  champ.style.opacity = '0';
  champ.style.pointerEvents = 'none';
  const avant = document.activeElement as HTMLElement | null;
  document.body.appendChild(champ);
  try {
    champ.select();
    return document.execCommand('copy');
  } catch {
    return false;
  } finally {
    champ.remove();
    avant?.focus?.({ preventScroll: true });
  }
}

/** Copie un texte dans le presse-papiers (jamais journalisé) : celui du navigateur, sinon le repli ; rend vrai si c'est
 * fait. */
export async function copier(
  texte: string,
  presse: Pick<Clipboard, 'writeText'> | null | undefined = globalThis.navigator?.clipboard,
  repli: (texte: string) => boolean = copierParUnChamp,
): Promise<boolean> {
  if (presse) {
    try {
      await presse.writeText(texte);
      return true;
    } catch {
      // Refusé (permission de la page) : le repli.
    }
  }
  return repli(texte);
}

// --- SV2 : demander, valider, refuser, annuler un démarrage (contrat 1.56, besoin 64) ---

/** Ce que rend « demander » (`serveurs::ResultatDemande`). */
export interface ResultatDemande {
  /** Avancé ou admin : le démarrage est lancé tout de suite. */
  demarre: boolean;
  demande: number | null;
  /** Une demande était déjà en attente : `motif` le dit. */
  deja: boolean;
  motif: string | null;
}

/** Ce que rend un geste sur une demande (`serveurs::ResultatGeste`). */
export interface ResultatGeste {
  etat: string | null;
}

/** SV3 : ce que rend un pilotage réussi (`serveurs::ResultatPilotage`) : le geste confirmé par Firehouse. */
export interface ResultatPilotage {
  geste: string;
}

/** SV3 (admin) : éteindre ou redémarrer. « Allumer » reste le `demander` de SV2 (jamais `demarrer`). */
export type GestePilotage = 'arreter' | 'redemarrer';

export type GesteServeur = 'demander' | 'annuler' | 'valider' | 'refuser' | GestePilotage;

/** Un geste de pilotage ? (Ils ont leur propre chemin : confirmation, état qui survit à la vue.) */
export function estPilotage(g: GesteServeur): g is GestePilotage {
  return g === 'arreter' || g === 'redemarrer';
}

/** Un bouton de la rangée d'actions d'une carte. */
export interface ActionServeur {
  geste: GesteServeur;
  libelle: string;
  /** `btn primary` (sinon `btn` simple). */
  primaire: boolean;
  /** `btn danger` (Éteindre). */
  danger?: boolean;
}

/** SV3 : un serveur peut-il être éteint ou redémarré ? (Arrêter un serveur arrêté répond 200 sans erreur : la DONNÉE
 * décide, jamais un essai.) */
export function pilotable(s: Pick<Serveur, 'statut' | 'droits'>): boolean {
  return s.droits.piloter && (s.statut === 'en_ligne' || s.statut === 'demarre');
}

/** SV3 : la pastille montrée pendant un geste (à la place du statut servi, qui dit encore l'état d'avant). */
export function statutPendantGeste(geste: GestePilotage): { texte: string; ton: 'warn' } {
  return geste === 'arreter'
    ? { texte: '⏹ Il s’arrête… (jusqu’à une minute)', ton: 'warn' }
    : { texte: '🔄 Il redémarre… (une minute ou deux)', ton: 'warn' };
}

/** SV3 : la fenêtre de confirmation. Le nombre de joueurs connectés s'il est servi ; les pseudos seulement s'ils sont
 * servis et non vides (la DONNÉE décide, jamais le grade local). */
export function confirmationPilotage(
  geste: GestePilotage,
  s: Pick<Serveur, 'nom' | 'joueurs'>,
): { titre: string; message: string; libelleValider: string } {
  const j = s.joueurs;
  const noms = j.noms && j.noms.length ? j.noms : null;
  const quand = geste === 'arreter' ? 'avant l’arrêt' : 'avant le redémarrage';
  const prevenus = `Les joueurs connectés sont prévenus en jeu quelques secondes avant ; le monde est sauvegardé ${quand}.`;
  let message: string;
  if (j.nombre === null || j.nombre === undefined) message = prevenus;
  else if (j.nombre === 0) message = `Personne n’est connecté. Le monde est sauvegardé ${quand}.`;
  else {
    const n = `${j.nombre} joueur${j.nombre > 1 ? 's' : ''} connecté${j.nombre > 1 ? 's' : ''}`;
    message = `${noms ? `${n} : ${noms.join(', ')}.` : `${n}.`}\n${prevenus}`;
  }
  return geste === 'arreter'
    ? { titre: `⏹ Éteindre ${s.nom} ?`, message, libelleValider: 'Éteindre' }
    : { titre: `🔄 Redémarrer ${s.nom} ?`, message, libelleValider: 'Redémarrer' };
}

/** La plus longue attente de la relecture après un geste, avant de rendre les boutons (SV2) ou de retirer l'état local
 * d'un pilotage (SV3) : la carte ne reste jamais bloquée. */
export const ATTENTE_RELECTURE_MS = 15_000;

/** SV3 : une liste en pause (page cachée, partie en cours) n'a rien lu : l'état local d'un pilotage reste jusqu'à la
 * prochaine VRAIE lecture, pas plus de 2 min. */
export const ATTENTE_LECTURE_MAX_MS = 2 * 60_000;

/** La ligne montrée à la place des boutons quand l'état est ancien (hors ligne, relecture ratée). */
export const ACTION_HORS_LIGNE = 'Les boutons reviennent quand Firehouse répond.';

/**
 * Les actions d'une carte, selon la DONNÉE servie (jamais le grade local) — le même ordre au bureau et au canapé.
 * `vuLe` non nul (état ancien) : aucun bouton ; `horsLigne` vrai si une action serait possible.
 */
export function actionsServeur(
  s: Pick<Serveur, 'statut' | 'demande' | 'droits'>,
  vuLe: number | null,
  /** SV3 : un geste de pilotage en cours sur ce serveur : ni Éteindre ni Redémarrer (la pastille le dit). */
  pilotageEnCours: GestePilotage | null = null,
): { actions: ActionServeur[]; horsLigne: boolean } {
  const actions: ActionServeur[] = [];
  const d = s.demande;
  if (d) {
    if (d.id !== null && d.id !== undefined) {
      if (d.mienne) actions.push({ geste: 'annuler', libelle: 'Annuler ma demande', primaire: false });
      else if (s.droits.valider) {
        actions.push({ geste: 'valider', libelle: '✅ Accepter et allumer', primaire: true });
        actions.push({ geste: 'refuser', libelle: '✖ Refuser', primaire: false });
      }
    }
  } else if (s.statut === 'arrete' && s.droits.demander) {
    actions.push({ geste: 'demander', libelle: s.droits.valider ? '▶ Allumer le serveur' : '▶ Demander à l’allumer', primaire: true });
  }
  // SV3 : « Éteindre » EN DERNIER (le plus lourd), jamais pendant un geste déjà en cours.
  if (pilotageEnCours === null && pilotable(s)) {
    actions.push({ geste: 'redemarrer', libelle: '🔄 Redémarrer', primaire: false });
    actions.push({ geste: 'arreter', libelle: '⏹ Éteindre', primaire: false, danger: true });
  }
  if (vuLe !== null) return { actions: [], horsLigne: actions.length > 0 };
  return { actions, horsLigne: false };
}

/** Le libellé d'un bouton pendant l'envoi. */
export const LIBELLE_ENVOI = '⏳ Envoi…';

/** Le texte servi avec sa majuscule (Firehouse écrit « le serveur tourne déjà »). */
export function avecMajuscule(t: string): string {
  const x = t.trim();
  return x ? x.charAt(0).toLocaleUpperCase('fr') + x.slice(1) : x;
}

/** Le toast après un geste réussi. */
export function messageApresGeste(geste: GesteServeur, r: ResultatDemande | ResultatGeste | ResultatPilotage): string {
  switch (geste) {
    case 'demander': {
      const d = r as ResultatDemande;
      if (d.demarre) return '✅ Le serveur s’allume (environ une minute)';
      if (d.deja) return d.motif ? avecMajuscule(d.motif) : 'Une demande est déjà en attente';
      return '✅ Demande envoyée : elle doit être acceptée avant que le serveur s’allume.';
    }
    case 'valider':
      return '✅ Le serveur s’allume (environ une minute)';
    case 'refuser':
      return 'Demande refusée';
    case 'annuler':
      return 'Demande annulée';
    case 'arreter':
      return '✅ Serveur éteint.';
    case 'redemarrer':
      return '✅ Le serveur redémarre (environ une minute).';
  }
}

/** Un démarrage vient-il d'être lancé ? (Le relevé rapide de 20 s est alors forcé.) Un redémarrage réussi aussi. */
export function demarrageLance(geste: GesteServeur, r: ResultatDemande | ResultatGeste | ResultatPilotage): boolean {
  return geste === 'valider' || geste === 'redemarrer' || (geste === 'demander' && (r as ResultatDemande).demarre);
}

/** Le motif d'un refus : 300 caractères au plus (Firehouse coupe aussi). */
export const MOTIF_MAX = 300;

/** Le motif saisi au bureau : `null` = on ne refuse PAS ; `""` = refuser sans motif ; sinon coupé à 300 caractères. */
export function motifDeRefus(saisie: string | null): string | null {
  if (saisie === null) return null;
  return [...saisie.trim()].slice(0, MOTIF_MAX).join('').trim();
}

/** Au canapé (pas de clavier virtuel) : une sortie « Ne pas refuser » (`null`) EN PREMIER — c'est elle qui a le focus à
 * l'ouverture : un double appui sur A ne refuse jamais —, puis des motifs tout faits. */
export const MOTIFS_CANAPE: { valeur: string | null; libelle: string }[] = [
  { valeur: null, libelle: 'Ne pas refuser' },
  { valeur: '', libelle: 'Refuser sans motif' },
  { valeur: 'Pas maintenant', libelle: 'Pas maintenant' },
  { valeur: 'Il est trop tard', libelle: 'Il est trop tard' },
];

/** Taodbox : Échap (ou B) dans la vue des serveurs ramène à la grille — sauf si une fenêtre maison est ouverte (elle se
 * ferme d'abord). */
export function echapQuitteLesServeurs(touche: string, vueServeurs: boolean, fenetreOuverte: boolean): boolean {
  return touche === 'Escape' && vueServeurs && !fenetreOuverte;
}

// --- SV4 : « 🎮 Pour jouer » (recette de forme Palworld : Steam installe, Steam lance) ---

/** L'état du jeu sur ce PC (`boutiques::EtatAppSteam`, liste fermée). */
export type EtatJeu = 'steam_absent' | 'pas_installe' | 'en_telechargement' | 'mise_a_jour' | 'pret' | 'deja_ouvert';

/** Un bouton du bloc « Pour jouer ». `aide` : « Comment faire » sans Steam ; `attente` : Steam installe ; `en_cours` :
 * le jeu (« ▶ En cours ») est déjà ouvert et suivi par Frogtend ; `autre_partie` : une AUTRE partie est suivie (« ⏸ Une
 * autre partie est en cours », 01/12) ; `emulateur_ouvert` : aucune partie, mais un émulateur est ouvert seul (01/12) ; `reprendre` : le jeu est
 * ouvert mais Frogtend ne le suit pas (attente des boutiques, 30/11) — il est rattrapé. */
export type GesteJeu =
  | 'installer'
  | 'jouer'
  | 'aide'
  | 'attente'
  | 'en_cours'
  | 'autre_partie'
  | 'emulateur_ouvert'
  | 'reprendre'
  | 'prism_seul'
  /** SV6 : Minecraft Hikari s'installe (bouton inactif ; un appui explique). */
  | 'installation_en_cours'
  /** SV7 : « 📦 Ranger dans Frogtend » (secondaire, jamais au canapé). */
  | 'ranger'
  /** SV7 : le rangement en cours (bouton inactif ; un appui explique). */
  | 'rangement_en_cours'
  /** SV7 : rangement interrompu (au bureau seulement). */
  | 'finir_rangement'
  | 'remettre'
  /** SV7 : après une partie réussie, sur un « oui ». */
  | 'effacer_abri'
  /** SV7 : l'état de l'installation n'a pas pu être relu (jamais « ⏳ Installation… » pour toujours). */
  | 'relire_etat';

export interface BoutonJeu {
  geste: GesteJeu;
  libelle: string;
  /** `btn primary` : UN SEUL sur toute la carte (jamais si la rangée du serveur en a déjà un). */
  primaire: boolean;
  /** `aria-disabled` (jamais `disabled` : la manette doit pouvoir l'atteindre ; un appui explique). */
  inactif: boolean;
}

/** Ce que voit la carte d'un serveur : la partie de SON jeu, une autre partie, un émulateur ouvert seul, ou rien. */
export type PartieVue = 'ce_jeu' | 'autre' | 'emulateur' | null;

/**
 * La partie vue par la carte d'un serveur (01/12) : « ▶ En cours » ne se dit que si la partie suivie (ou qui se lance)
 * est le jeu de CE serveur — `idJeu`, l'id local du jeu calculé par le cœur depuis la recette (`jouer.id_jeu`), le même
 * d'où que la partie ait été lancée (carte du serveur ou ludothèque). Aucune partie mais un lancement impossible
 * (`impossible`) : un émulateur ouvert seul. Toute autre partie : « une autre ».
 */
export function partieVueDuServeur(
  idJeu: number | null | undefined,
  partie: { enJeu: number | null; lancement: number | null },
  impossible: boolean,
  /** SV5 : la partie d'un SERVEUR suivie par Frogtend (Minecraft lancé en place) — `cle` : celle de cette carte,
   * `enCours` : la clé du serveur en partie, sinon `null`. Elle passe avant tout le reste (ce n'est jamais « un
   * émulateur »). */
  serveur?: { cle: string; enCours: string | null },
): PartieVue {
  if (serveur && serveur.enCours !== null) return serveur.enCours === serveur.cle ? 'ce_jeu' : 'autre';
  if (!impossible) return null;
  const courant = partie.enJeu ?? partie.lancement;
  if (courant === null) return 'emulateur';
  return idJeu != null && courant === idJeu ? 'ce_jeu' : 'autre';
}

/** Le bouton inactif d'une carte pendant une partie (ou un émulateur ouvert seul) ; un appui explique. */
function boutonPartie(p: Exclude<PartieVue, null>): BoutonJeu {
  if (p === 'emulateur') return { geste: 'emulateur_ouvert', libelle: '⏸ Un émulateur est ouvert', primaire: false, inactif: true };
  if (p === 'ce_jeu') return { geste: 'en_cours', libelle: '▶ En cours', primaire: false, inactif: true };
  return { geste: 'autre_partie', libelle: '⏸ Une autre partie est en cours', primaire: false, inactif: true };
}

/** La ligne quand la recette sort du contrat connu (rien ne se devine). */
export const RECETTE_HORS_CONTRAT = 'Frogtend ne sait pas encore préparer ce jeu : rejoins le serveur depuis le jeu lui-même.';

/**
 * Le bloc « 🎮 Pour jouer » d'une carte, selon la DONNÉE (recette servie, état du jeu sur ce PC) ; `null` : pas de bloc.
 * - État ancien (`vuLe`), pas de recette de SV4 (Minecraft), état du jeu pas encore lu : pas de bloc.
 * - Jouer seulement sur un serveur ALLUMÉ (principal) ou qui DÉMARRE (jamais principal) ; jamais sur un serveur éteint
 *   (le bouton principal y reste « Demander / Allumer »).
 * - Installer : principal seulement sur un serveur allumé.
 * - `primaireAilleurs` : la rangée du serveur a déjà son bouton principal → aucun ici.
 */
export function blocJouer(o: {
  s: Pick<Serveur, 'statut' | 'jouer' | 'recette_hors_contrat' | 'jeu_nom'>;
  etat: EtatJeu | null;
  vuLe: number | null;
  /** Une partie est en cours (ou se lance) dans Frogtend : celle du jeu de CE serveur (« ▶ En cours ») ou une autre
   * (« ⏸ Une autre partie est en cours ») ; `null` : aucune (voir `partieVueDuServeur`). */
  partie: PartieVue;
  primaireAilleurs: boolean;
}): { ligne: string; boutons: BoutonJeu[] } | null {
  const { s, etat, vuLe } = o;
  if (vuLe !== null) return null;
  if (!s.jouer) return s.recette_hors_contrat ? { ligne: RECETTE_HORS_CONTRAT, boutons: [] } : null;
  if (etat === null) return null;
  const jeu = s.jouer.jeu || s.jeu_nom;
  const allume = s.statut === 'en_ligne';
  const jouable = allume || s.statut === 'demarre';
  const principal = allume && !o.primaireAilleurs;
  const bouton = (geste: GesteJeu, libelle: string, primaire = false, inactif = false): BoutonJeu => ({ geste, libelle, primaire, inactif });
  switch (etat) {
    case 'steam_absent':
      return { ligne: `⚠ Il faut Steam pour jouer à ${jeu}`, boutons: [bouton('aide', '❓ Comment faire')] };
    case 'pas_installe':
      return { ligne: '', boutons: [bouton('installer', `⬇ Installer ${jeu}`, principal)] };
    case 'en_telechargement':
      return { ligne: '', boutons: [bouton('attente', `⏳ Steam installe ${jeu}…`, false, true)] };
    case 'deja_ouvert':
      // Ouvert mais pas suivi par Frogtend (lancé ailleurs, ou Frogtend a cessé d'attendre) : repris, sans « Comment
      // rejoindre » ; « ▶ En cours » seulement quand Frogtend suit vraiment la partie de CE jeu (01/12).
      if (!jouable) return null;
      if (o.partie) return { ligne: '', boutons: [boutonPartie(o.partie)] };
      return { ligne: '', boutons: [bouton('reprendre', '▶ Reprendre la partie', principal)] };
    case 'pret':
    case 'mise_a_jour': {
      if (!jouable) return null;
      if (o.partie) return { ligne: '', boutons: [boutonPartie(o.partie)] };
      return { ligne: '', boutons: [bouton('jouer', etat === 'pret' ? '▶ Jouer' : '▶ Jouer (Steam fera d’abord une mise à jour)', principal)] };
    }
    default:
      return null;
  }
}

/** Une étape de la fenêtre « Comment rejoindre » : un texte, et une valeur montrée EN GRAND (adresse, mot de passe). */
export interface EtapeRejoindre {
  texte: string;
  valeur?: string;
}

/**
 * La fenêtre « Comment rejoindre », ouverte par « ▶ Jouer » AVANT le lancement (au canapé, le jeu cache la carte). Le
 * mot de passe y est EN CLAIR, au bureau comme au canapé (✅ Seb 30/11) — il vient de la liste EN MÉMOIRE, jamais du
 * disque ni d'une commande. Le texte `a_la_main` servi (borné par le cœur) est repris tel quel.
 */
export function fenetreRejoindre(
  s: Pick<Serveur, 'nom' | 'statut' | 'mot_de_passe' | 'jeu_nom'>,
  j: JeuServeur,
  o: { canape: boolean; miseAJour: boolean },
): { titre: string; message: string; etapes: EtapeRejoindre[]; libelleValider: string } {
  const jeu = j.jeu || s.jeu_nom;
  const lancer = `▶ Lancer ${jeu}`;
  const infos: string[] = [];
  if (s.statut === 'demarre') infos.push('Le serveur démarre : il sera prêt dans une minute environ.');
  if (o.miseAJour) infos.push('Steam fera d’abord une mise à jour : ça peut prendre quelques minutes.');
  const etapes: EtapeRejoindre[] = [
    { texte: `${o.canape ? 'Appuie' : 'Clique'} sur « ${lancer} » : ${jeu} s’ouvre par Steam.` },
    { texte: j.a_la_main?.trim() ? avecPoint(avecMajuscule(j.a_la_main)) : `Dans ${jeu}, choisis de rejoindre une partie multijoueur.` },
    { texte: 'Tape l’adresse :', valeur: j.adresse },
  ];
  if (s.mot_de_passe) etapes.push({ texte: 'Puis le mot de passe :', valeur: s.mot_de_passe });
  return { titre: `🎮 Rejoindre ${s.nom}`, message: infos.join('\n'), etapes, libelleValider: lancer };
}

/** Un texte servi avec un point final (sauf s'il finit déjà par une ponctuation). */
function avecPoint(t: string): string {
  return /[.!?…]$/.test(t) ? t : `${t}.`;
}

/** La fenêtre « Comment faire » quand Steam manque (rien ne se télécharge : ✅ Seb 30/11). */
export function aideSteam(jeu: string): { titre: string; message: string } {
  return {
    titre: `❓ Il faut Steam pour jouer à ${jeu}`,
    message: `Demande à un adulte d’installer Steam et de s’y connecter.\nEnsuite, reviens ici : le bouton pour installer ${jeu} apparaîtra.`,
  };
}

/** La confirmation avant d'installer : Steam dit lui-même la taille (au canapé, comment revenir à Frogtend). */
export function confirmationInstallation(jeu: string, canape: boolean, messageCanape: string): { titre: string; message: string; libelleValider: string } {
  const base = `Steam va t’indiquer la taille et te demander de confirmer.`;
  return { titre: `⬇ Installer ${jeu} ?`, message: canape ? `${base}\n${messageCanape}` : base, libelleValider: '⬇ Installer' };
}

/** Le toast d'un appui sur un bouton inactif du bloc. */
export function messageBoutonInactif(geste: GesteJeu, jeu: string): string {
  if (geste === 'attente') return `⏳ Steam installe ${jeu} : regarde sa fenêtre Téléchargements.`;
  if (geste === 'emulateur_ouvert') return `⏸ Un émulateur est ouvert : ferme-le pour jouer à ${jeu}.`;
  if (geste === 'autre_partie') return `⏸ Une autre partie est en cours : quitte-la pour jouer à ${jeu}.`;
  if (geste === 'prism_seul') return PRISM_SEUL;
  return `▶ ${jeu} est déjà en cours.`;
}

// --- SV5 : Minecraft Hikari déjà installé sur ce PC (Prism Launcher), lancé EN PLACE ---

/** L'état de Minecraft Hikari sur ce PC (`serveurs_minecraft::EtatHikari`, liste fermée). SV6 : `absent` = absence
 * PROUVÉE (seul état qui propose « ⬇ Installer ») ; `inconnu` = on ne peut pas le savoir ; `installation` = une
 * installation par Frogtend est en cours sur ce PC. */
export type EtatMinecraft = 'absent' | 'inconnu' | 'installation' | 'abime' | 'pret' | 'deja_ouvert' | 'prism_seul';

/** SV6 : le nom montré — le nom du jeu servi (`jeu_nom`), suivi de « Hikari » (le même que le cœur, `nom_hikari`). */
export function nomHikari(jeuNom: string | null | undefined): string {
  return `${jeuNom?.trim() || 'Minecraft'} Hikari`;
}

/** SV6 (état `inconnu`) : Frogtend ne peut pas savoir si le jeu est là (pas de détection servie, registre muet) : une
 * ligne, sans bouton. */
export function ligneInconnu(nom: string): string {
  return `Frogtend ne peut pas vérifier si ${nom} est sur ce PC.`;
}

/** Installé mais abîmé : la ligne, et « ❓ Comment faire ». */
export function ligneAbime(nom: string): string {
  return `⚠ ${nom} est abîmé sur ce PC.`;
}

/** La fenêtre « ❓ Comment faire » d'une installation abîmée. */
export function aideAbime(nom: string): { titre: string; message: string } {
  return { titre: '❓ Comment faire', message: `Demande à un adulte de réinstaller ${nom}. Bientôt, Frogtend pourra le réinstaller sans rien perdre.` };
}

/** SV6 : la ligne d'un installeur plus récent que celui de l'installation notée (une information, aucun bouton). */
export function ligneNouvelleVersion(nom: string): string {
  return `Une nouvelle version de ${nom} existe ; Frogtend saura bientôt la poser. Tu peux jouer avec la tienne.`;
}

/** SV6 : le bouton inactif pendant l'installation, et le toast d'un appui. */
export function libelleInstallationEnCours(nom: string): string {
  return `⏳ Installation de ${nom}…`;
}
export function messageInstallationEnCours(nom: string): string {
  return `⏳ ${nom} s’installe : attends la fin.`;
}

/** SV6 : « ⬇ Installer » pendant une autre partie (le cœur refuserait aussi). */
export function messagePartieEnCours(nom: string): string {
  return `⏸ Une partie est en cours : installe ${nom} quand elle sera finie.`;
}

/**
 * SV6 : la fenêtre d'accord de « ⬇ Installer » (bouton « ⬇ Installer »). Le dossier choisi par le cœur PEUT être montré
 * ici (jamais au journal). Ce qui reste à télécharger (une reprise : « déjà commencé »), la place que le jeu prendra
 * (taille installée servie, besoin 69) ou, à défaut, la taille typique à garder libre. Au canapé, l'autorisation de
 * Java se donne à la souris.
 */
export function accordInstallationMinecraft(
  p: Pick<PreparationHikari, 'nom' | 'taille' | 'taille_typique' | 'taille_installee' | 'dossier' | 'deja_recus'>,
  jeuNom: string,
  canape: boolean,
): { titre: string; message: string; libelleValider: string } {
  const jeu = jeuNom.trim() || 'Minecraft';
  const deja = Math.min(Math.max(p.deja_recus ?? 0, 0), p.taille);
  const reste = p.taille - deja;
  const lignes = [`Frogtend téléchargera son installeur depuis Firehouse : ${tailleLisible(reste)}${deja > 0 ? ' (déjà commencé)' : ''}.`];
  const typique = p.taille_typique?.trim();
  if (typique) lignes.push(`Au premier lancement, ${jeu} télécharge encore ${typique} (Java, le jeu, le pack du serveur).`);
  if (p.taille_installee && p.taille_installee > 0) lignes.push(`Une fois installé, ${jeu} prend environ ${tailleLisible(p.taille_installee)}.`);
  else if (typique) lignes.push(`La place pour le jeu n’est pas encore connue : garde au moins ${typique.replace(/^≈\s*/, '')} libres.`);
  lignes.push(`Il ira dans ${p.dossier}.`);
  lignes.push('Rien à faire pendant l’installation, et pas de mot de passe administrateur.');
  lignes.push(
    `La première fois que tu joueras, Windows pourra demander d’autoriser Java : choisis « Autoriser »${canape ? ' (à la souris ; ⊞/Guide pour revenir à Frogtend)' : ''}.`,
  );
  return { titre: `⬇ Installer ${p.nom} ?`, message: lignes.join('\n'), libelleValider: '⬇ Installer' };
}

/** SV6 : le toast d'une installation réussie (serveur éteint : « ▶ Jouer » viendra quand il sera allumé). */
export function messageInstalle(nom: string, allume: boolean): string {
  return allume ? `✅ ${nom} est installé.` : `✅ ${nom} est installé. « ▶ Jouer » apparaîtra quand le serveur sera allumé.`;
}

/** SV6 : les autres issues d'une installation (sans erreur). */
export const MESSAGE_INSTALLATION_LONGUE = '⏳ L’installation prend plus de temps que prévu : Frogtend vérifiera plus tard.';
/** Le VRAI libellé du bouton cité dans un message (« ⬇ Installer Minecraft Hikari », « 📦 Ranger dans Frogtend »). */
function libelleBouton(geste: 'installer' | 'ranger', nom: string): string {
  return geste === 'installer' ? `⬇ Installer ${nom}` : '📦 Ranger dans Frogtend';
}
export function messageNouvelInstalleur(nom: string, geste: 'installer' | 'ranger' = 'installer'): string {
  return `Firehouse propose un nouvel installeur de ${nom} : appuie de nouveau sur « ${libelleBouton(geste, nom)} ».`;
}
/** SV7 (mineur de SV6) : le même installeur, mais le dossier des jeux a changé depuis le « oui ». */
export function messageAccordARedemander(geste: 'installer' | 'ranger', nom: string): string {
  return `Le dossier des jeux a changé depuis ton accord : appuie de nouveau sur « ${libelleBouton(geste, nom)} » pour voir le nouveau.`;
}
export function messageInstallationSimulee(nom: string): string {
  return `Mode simulé : l’installation de ${nom} a été jouée, rien n’a été téléchargé ni installé.`;
}

/** SV6 : avant de quitter Frogtend pendant une installation (`null` : rien en cours, ou seulement la fenêtre d'accord). */
export function avertissementSortieMinecraft(nom: string, phase: 'preparation' | 'telechargement' | 'installation' | null): string | null {
  if (phase === 'telechargement') return `« ${nom} » est en train de se télécharger : rien ne sera installé, ⬇ Installer reprendra où il en était.`;
  if (phase === 'installation') return `« ${nom} » est en train de s’installer : laisse-le finir avant de fermer.`;
  return null;
}

/** Une taille lisible (« 28,9 Mo ») — la même que `api::taille`, recopiée ici pour garder ce module pur. */
function tailleLisible(octets: number): string {
  const unites = ['o', 'Ko', 'Mo', 'Go', 'To'];
  let v = octets;
  let u = 0;
  while (v >= 1024 && u < unites.length - 1) {
    v /= 1024;
    u++;
  }
  return `${v.toLocaleString('fr-FR', { maximumFractionDigits: u === 0 ? 0 : 1 })} ${unites[u]}`;
}
/** Prism Launcher ouvert seul (sans Minecraft) : Frogtend ne le ferme jamais lui-même. */
export const PRISM_SEUL = 'Prism Launcher est déjà ouvert : ferme-le, puis relance.';

/** Le toast de fin d'une partie de Minecraft quand Prism, ouvert par Frogtend, est resté ouvert (Frogtend ne le ferme
 * jamais). */
export function messageFinMinecraft(nom: string): string {
  return `${nom} est fermé. Tu peux fermer la fenêtre de Prism Launcher.`;
}

/**
 * Le bloc « 🎮 Pour jouer » d'une carte dont la recette est un PROGRAMME (Minecraft), selon l'état lu sur ce PC ;
 * `null` : pas de bloc (état ancien, pas de programme, état pas encore lu). Jouer seulement sur un serveur ALLUMÉ
 * (principal) ou qui DÉMARRE ; rien sur un serveur éteint. La partie de CE serveur : « ▶ En cours » ; une autre :
 * « ⏸ Une autre partie est en cours » (jamais « Un émulateur est ouvert » pour Minecraft : `partieVueDuServeur`).
 */
export function blocMinecraft(o: {
  s: Pick<Serveur, 'statut' | 'programme'> & Partial<Pick<Serveur, 'jeu_nom'>>;
  etat: EtatMinecraft | null;
  vuLe: number | null;
  partie: PartieVue;
  primaireAilleurs: boolean;
  /** SV6 : une installation lancée depuis cette interface est en cours (état de module : il survit à la carte). */
  installation?: boolean;
  /** SV6 : un installeur plus récent que celui de l'installation notée (une ligne, sans bouton). */
  nouvelleVersion?: boolean;
  /** SV7 : l'installation est rangée hors de Frogtend (le cœur le dit ; faux tant que c'est caché). */
  horsFrogtend?: boolean;
  /** SV7 : la personne a choisi « ne plus me le proposer » (réglage de ce PC). */
  nePlusProposer?: boolean;
  /** SV7 : un rangement noté par le cœur. */
  rangement?: VueRangement | null;
  /** SV7 : un rangement lancé depuis cette interface est en cours (état de module). */
  rangementEnCours?: boolean;
  /** SV7 : au canapé, jamais de bouton de rangement (une ligne d'information seulement). */
  canape?: boolean;
  /** SV7 : l'état de l'installation n'a pas pu être relu (« ↻ Relire » plutôt qu'un « ⏳ » pour toujours). */
  lectureRatee?: boolean;
  /** SV7 (I-a) : l'interrupteur du rangement ; fermé, une note d'avant le retrait n'offre que « ↩ Remettre ». */
  rangementOuvert?: boolean;
}): { ligne: string; boutons: BoutonJeu[] } | null {
  const { s, etat, vuLe } = o;
  if (vuLe !== null || !s.programme || etat === null) return null;
  const nom = nomHikari(s.jeu_nom);
  const allume = s.statut === 'en_ligne';
  const jouable = allume || s.statut === 'demarre';
  const principal = allume && !o.primaireAilleurs;
  const bouton = (geste: GesteJeu, libelle: string, primaire = false, inactif = false): BoutonJeu => ({ geste, libelle, primaire, inactif });
  // SV7 : pendant un rangement, rien d'autre (« ▶ Jouer » fermé) : un bouton inactif qui explique.
  if (o.rangementEnCours || o.rangement?.etat === 'en_cours') return { ligne: '', boutons: [bouton('rangement_en_cours', libelleRangementEnCours(nom), false, true)] };
  // SV7 : interrompu APRÈS le retrait — au bureau, finir ou remettre ; au canapé, la ligne seule (et pas de « ▶ Jouer »).
  if (o.rangement?.etat === 'interrompu' && o.rangement.apres_retrait) {
    if (o.canape) return { ligne: ligneRangementInterrompuCanape(nom), boutons: [] };
    return { ligne: ligneRangementInterrompu(nom), boutons: [bouton('finir_rangement', '▶ Finir le rangement', !o.primaireAilleurs), bouton('remettre', '↩ Remettre comme avant')] };
  }
  // SV7 (interface 3) : interrompu AVANT le retrait — rien n'a bougé : « ▶ Jouer » reste, finir ou remettre en secondaire.
  if (o.rangement?.etat === 'interrompu') {
    const base = blocMinecraftSv6(o, etat, nom, jouable, principal, bouton) ?? { ligne: '', boutons: [] };
    if (o.canape) return { ligne: [ligneRangementInterrompuCanape(nom), base.ligne].filter(Boolean).join('\n'), boutons: base.boutons };
    const remettre = bouton('remettre', '↩ Remettre comme avant');
    const suite = o.partie ? [] : o.rangementOuvert === false ? [remettre] : [bouton('finir_rangement', '▶ Finir le rangement'), remettre];
    return { ligne: [ligneRangementInterrompu(nom), base.ligne].filter(Boolean).join('\n'), boutons: [...base.boutons, ...suite] };
  }
  // SV7 : l'état n'a pas pu être relu après une interruption : jamais un « ⏳ Installation… » affiché pour toujours.
  if (etat === 'installation' && o.lectureRatee && !o.installation) return { ligne: `⚠ Frogtend n’a pas pu relire l’état de ${nom}.`, boutons: [bouton('relire_etat', '↻ Relire')] };
  // SV6 : pendant une installation, rien d'autre (même serveur éteint) : un bouton inactif qui explique.
  if (o.installation || etat === 'installation') return { ligne: '', boutons: [bouton('installation_en_cours', libelleInstallationEnCours(nom), false, true)] };
  // SV7 : installée hors de Frogtend (et pas « ne plus proposer ») — la ligne, et au bureau « 📦 Ranger dans Frogtend »
  // en bouton SECONDAIRE (« ▶ Jouer » reste le principal) ; serveur allumé ou non ; jamais pendant une partie.
  const hors = !!o.horsFrogtend && !o.nePlusProposer && (etat === 'pret' || etat === 'deja_ouvert' || etat === 'prism_seul');
  const ranger = hors && !o.canape && !o.partie && etat === 'pret' ? [bouton('ranger', '📦 Ranger dans Frogtend')] : [];
  // Jamais la ligne « Tu peux jouer comme ça, ou le ranger » sans son bouton (pendant une partie, jeu ouvert…).
  const ligneHors = hors ? (o.canape ? ligneHorsFrogtendCanape(nom) : ranger.length ? ligneHorsFrogtend(nom) : '') : '';
  // SV7 : après une partie réussie, effacer la copie de sécurité (au bureau, sur un « oui »).
  const effacer = o.rangement?.etat === 'fini' && o.rangement.abri_effacable && !o.canape && !o.partie ? [bouton('effacer_abri', libelleEffacerAbri(o.rangement.abri_octets))] : [];
  if ((hors || effacer.length) && !jouable && (etat === 'pret' || etat === 'deja_ouvert' || etat === 'prism_seul')) {
    return { ligne: ligneHors, boutons: [...ranger, ...effacer] };
  }
  const avecSv7 = (r: { ligne: string; boutons: BoutonJeu[] } | null) =>
    r && (hors || effacer.length) ? { ligne: [ligneHors, r.ligne].filter(Boolean).join('\n'), boutons: [...r.boutons, ...ranger, ...effacer] } : r;
  return avecSv7(blocMinecraftSv6(o, etat, nom, jouable, principal, bouton));
}

/** Le bloc de SV5/SV6 (sans le rangement de SV7). */
function blocMinecraftSv6(
  o: { partie: PartieVue; nouvelleVersion?: boolean },
  etat: EtatMinecraft,
  nom: string,
  jouable: boolean,
  principal: boolean,
  bouton: (geste: GesteJeu, libelle: string, primaire?: boolean, inactif?: boolean) => BoutonJeu,
): { ligne: string; boutons: BoutonJeu[] } | null {
  switch (etat) {
    case 'absent':
      // SV6 : l'absence est PROUVÉE par le cœur : « ⬇ Installer », aussi serveur éteint (principal seulement allumé) ;
      // pendant une partie, le bouton de la partie (comme « ▶ Jouer »).
      if (o.partie) return { ligne: '', boutons: [boutonPartie(o.partie)] };
      return { ligne: '', boutons: [bouton('installer', `⬇ Installer ${nom}`, principal)] };
    case 'inconnu':
      return { ligne: ligneInconnu(nom), boutons: [] };
    case 'abime':
      return { ligne: ligneAbime(nom), boutons: [bouton('aide', '❓ Comment faire')] };
    case 'pret':
    case 'deja_ouvert':
    case 'prism_seul': {
      if (!jouable) return null;
      const info = o.nouvelleVersion ? ligneNouvelleVersion(nom) : '';
      if (o.partie) return { ligne: info, boutons: [boutonPartie(o.partie)] };
      if (etat === 'pret') return { ligne: info, boutons: [bouton('jouer', '▶ Jouer', principal)] };
      if (etat === 'deja_ouvert') return { ligne: info, boutons: [bouton('reprendre', '▶ Reprendre la partie', principal)] };
      return { ligne: PRISM_SEUL, boutons: [bouton('prism_seul', '▶ Jouer', false, true)] };
    }
    default:
      return null;
  }
}

/**
 * La fenêtre « 🎮 Rejoindre » de Minecraft, ouverte par « ▶ Jouer » AVANT le lancement : Minecraft rejoint le serveur
 * tout seul (rien à taper, rien à copier : l'adresse reste sur la carte). Au canapé (✅ Seb 02/12), la même fenêtre
 * dit en plus que Minecraft se joue au clavier et à la souris, et comment revenir à Frogtend.
 */
export function fenetreMinecraft(
  s: Pick<Serveur, 'nom' | 'statut' | 'jeu_nom'>,
  o: { canape: boolean },
): { titre: string; message: string; etapes: EtapeRejoindre[]; libelleValider: string } {
  const jeu = s.jeu_nom || 'Minecraft';
  const lancer = `▶ Lancer ${jeu}`;
  const infos: string[] = [];
  if (s.statut === 'demarre') infos.push('Le serveur démarre : il sera prêt dans une minute environ.');
  if (o.canape) infos.push(`🖱 ${jeu} se joue au clavier et à la souris. Appuie sur ⊞/Guide pour revenir à Frogtend.`);
  const etapes: EtapeRejoindre[] = [
    { texte: `${o.canape ? 'Appuie' : 'Clique'} sur « ${lancer} » : ${jeu} s’ouvre et rejoint le serveur tout seul.` },
    { texte: 'Il se met d’abord à jour : ça peut prendre une minute.' },
    { texte: 'La première fois, Prism Launcher te demande ton compte Microsoft : connecte-toi dans sa fenêtre.' },
  ];
  return { titre: `🎮 Rejoindre ${s.nom}`, message: infos.join('\n'), etapes, libelleValider: lancer };
}

/** Le libellé d'un bouton du bloc pendant un geste (fenêtre ouverte, Steam relu, lancement). */
export const LIBELLE_UN_INSTANT = '⏳ Un instant…';

/** La relecture de l'état du jeu pendant que Steam l'installe (tant que la carte est visible). */
export const RELECTURE_ETAT_JEU_MS = 5_000;

// --- SV7 : ranger une installation Minecraft Hikari existante dans Frogtend (codé mais CACHÉ côté cœur) ---

/** SV7 : la ligne d'une installation rangée hors de Frogtend (au bureau, avec « 📦 Ranger dans Frogtend »). */
export function ligneHorsFrogtend(nom: string): string {
  return `${nom} est rangé hors de Frogtend. Tu peux jouer comme ça, ou le ranger avec tes autres jeux.`;
}

/** SV7 : la même, au canapé (jamais de bouton : le pare-feu se règle à la souris). */
export function ligneHorsFrogtendCanape(nom: string): string {
  return `${nom} est rangé hors de Frogtend : pour le ranger, ouvre Frogtend sur l’ordinateur.`;
}

/** SV7 : un rangement interrompu (Frogtend fermé, échec après le retrait de l'ancien dossier). */
export function ligneRangementInterrompu(nom: string): string {
  return `⚠ Le rangement de ${nom} a été interrompu. Tes affaires sont en sécurité.`;
}

/** SV7 : la même, au canapé (finir ou remettre se fait à l'ordinateur). */
export function ligneRangementInterrompuCanape(nom: string): string {
  return `⚠ Le rangement de ${nom} a été interrompu. Tes affaires sont en sécurité : pour le finir, ouvre Frogtend sur l’ordinateur.`;
}

/** SV7 : le titre de la fenêtre qui refuse la fermeture (après le retrait de l'ancien dossier). */
export const TITRE_ATTENDS_LA_FIN = '⏳ Attends la fin';

/** SV7 : le bouton inactif pendant le rangement, et le toast d'un appui. */
export function libelleRangementEnCours(nom: string): string {
  return `⏳ Rangement de ${nom}…`;
}
export function messageRangementEnCours(nom: string): string {
  return `⏳ ${nom} est en train d’être rangé : attends la fin.`;
}

/** SV7 : le bouton qui efface la copie de sécurité (après une partie réussie). */
export function libelleEffacerAbri(octets: number): string {
  return `🗑 Effacer la copie de sécurité (${tailleLisible(octets)})`;
}

/** SV7 : le choix de la fenêtre « 📦 Ranger … dans Frogtend ? ». */
export type ChoixRangement = 'ranger' | 'laisser' | 'ne_plus';

/** SV7 : la fenêtre `choisir` du rangement — ce qui va se passer, la place, l'installeur, le pare-feu — et ses trois
 * choix. Le nouveau dossier PEUT être montré (jamais au journal) ; l'ancien, jamais. */
export function fenetreRangement(p: Pick<PreparationRangement, 'nom' | 'dossier' | 'besoin' | 'lecteur' | 'installeur' | 'minutes'>): {
  titre: string;
  message: string;
  options: { valeur: ChoixRangement; libelle: string; premier?: boolean }[];
} {
  const lignes = [
    `Frogtend va déplacer ${p.nom} dans ${p.dossier}.`,
    'Tu gardes ta connexion Microsoft, tes mondes, tes cartes, tes captures et tes réglages ; le reste de l’ancien dossier reste dans la copie de sécurité.',
    `Il faut ${tailleLisible(p.besoin)} libres sur ${p.lecteur} : une copie de sécurité est faite d’abord ; après ta prochaine partie, Frogtend te proposera de l’effacer.`,
  ];
  if (p.installeur > 0) lignes.push(`Frogtend téléchargera aussi l’installeur depuis Firehouse : ${tailleLisible(p.installeur)}.`);
  const minutes = Math.max(1, Math.round(p.minutes || 1));
  lignes.push(
    `Ça prend environ ${minutes} minute${minutes > 1 ? 's' : ''} : ne ferme pas Frogtend et ne joue pas pendant ce temps.`,
    'Les raccourcis du Bureau et du menu Démarrer continueront de marcher.',
    '⚠ La première fois que tu joueras ensuite, Windows demandera d’autoriser Java : choisis « Autoriser ». Il peut demander le mot de passe d’un adulte (administrateur). Si personne ne l’a, laisse Minecraft où il est.',
  );
  return {
    titre: `📦 Ranger ${p.nom} dans Frogtend ?`,
    message: lignes.join('\n'),
    options: [
      { valeur: 'ranger', libelle: '📦 Ranger dans Frogtend' },
      { valeur: 'laisser', libelle: 'Le laisser où il est', premier: true },
      { valeur: 'ne_plus', libelle: 'Le laisser où il est (ne plus me le proposer)' },
    ],
  };
}

/** SV7 : la fin d'un rangement réussi (le rappel de Java viendra au premier « ▶ Jouer »). */
export function messageRange(nom: string): string {
  return `✅ ${nom} est rangé dans Frogtend.`;
}

/** SV7 : le rappel au premier « ▶ Jouer » après un rangement (une ligne de la fenêtre « 🎮 Rejoindre ») — déduit de la
 * note du cœur (rangé, pas encore de partie réussie), donc gardé après une relance de Frogtend. */
export const RAPPEL_JAVA = '⚠ Windows va demander d’autoriser Java : choisis « Autoriser » (il peut demander le mot de passe d’un adulte).';
/** SV7 : le même rappel au canapé (l'autorisation se donne à la souris). */
export const RAPPEL_JAVA_CANAPE = 'Fais ta première partie depuis l’ordinateur : Windows y demandera d’autoriser Java.';

/** SV7 : « ↩ Remettre comme avant » réussi, après un clic volontaire. */
export function messageRemis(nom: string): string {
  return `${nom} est revenu à sa place : tu peux jouer comme avant. Rien n’a été perdu.`;
}

/** SV7 : le retour arrière impossible — la copie reste, et son dossier est dit (sans dossier connu : une variante). */
export function messageRemisRate(nom: string, dossier: string | null): string {
  const ou = dossier?.trim() ? `dans ${dossier.trim()}. Ne supprime pas ce dossier.` : 'dans la copie de sécurité de Frogtend.';
  return `⚠ ${nom} n’a pas pu être rangé. Tes mondes, tes cartes et ta connexion sont gardés ${ou} Demande de l’aide à la personne qui s’occupe de Frogtend.`;
}

/** SV7 : un rangement interrompu (après le retrait), dit dans une fenêtre. */
export function messageInterrompu(nom: string, raison: string | null): string {
  return [raison?.trim(), ligneRangementInterrompu(nom), 'Tu peux « ▶ Finir le rangement » ou « ↩ Remettre comme avant » depuis sa carte.'].filter(Boolean).join('\n');
}

export function messageRangementSimule(nom: string): string {
  return `Mode simulé : le rangement de ${nom} a été joué, rien n’a été copié, retiré ni installé.`;
}

/** SV7 : à la fermeture pendant la copie (rien n'a encore bougé : on peut fermer). */
export function avertissementSortieRangement(nom: string): string {
  return `« ${nom} » est en train d’être copié : si tu fermes, ton jeu ne bouge pas ; au prochain démarrage, Frogtend te proposera de finir ou de tout remettre comme avant.`;
}

/** SV7 : à la fermeture APRÈS le retrait de l'ancien dossier : jamais « Fermer quand même », une simple information. */
export function blocageSortieRangement(nom: string): string {
  return `${nom} est à moitié rangé : laisse-le finir.`;
}

/** SV7 : la confirmation avant d'effacer la copie de sécurité (après une partie réussie). Jamais « n'est plus utile » :
 * des fichiers peuvent n'être QUE dans la copie (`horsGarde`) — alors on le dit, et on propose de l'ouvrir. */
export function confirmationEffacerAbri(nom: string, octets: number, horsGarde = 0): { titre: string; message: string; libelleValider: string } {
  const lignes = [`Ta partie de ${nom} a bien marché depuis le rangement : tu peux effacer sa copie de sécurité (${tailleLisible(octets)}).`];
  if (horsGarde > 0) lignes.push(`${horsGarde} fichier${horsGarde > 1 ? 's ne sont' : ' n’est'} que dans la copie (par exemple une autre instance de Prism).`);
  return { titre: '🗑 Effacer la copie de sécurité ?', message: lignes.join('\n'), libelleValider: '🗑 Effacer' };
}
