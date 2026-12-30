// Les appels au cœur de Frogtend (Rust). Le jeton ne passe jamais par ici : seul le cœur le connaît.

import { invoke, isTauri } from '@tauri-apps/api/core';
import type { ActionProposee } from '$lib/assistant/actions';
import type { CommandesJeu } from '$lib/reglages/reglages';
import type { InfosJeu } from '$lib/ludotheque/infos';
import type { ModJeu } from '$lib/mods/mods';
import type { InfosBoutons } from '$lib/manette/boutons';

/** Lot C4c-2 : un jeu ou un DLC GOG dans l'accord, sa taille ANNONCÉE par GOG (arrondie). */
export interface ElementGogVu {
  id: string;
  titre: string;
  taille: number;
}

/** Lot C4c-2 : la préparation d'une installation GOG (`gog_installation_preparer`). */
export interface PreparationGog {
  titre: string;
  en_francais: boolean;
  langue_installeur: string;
  dossier: string;
  jeu: ElementGogVu | null;
  dlcs: ElementGogVu[];
  libre: number | null;
  deja_recus: number;
  marge: number;
  refus: string | null;
  galaxy: boolean;
  /** GOG Galaxy peut aider : seulement quand GOG n'a pas d'installeur hors ligne pour Windows. */
  galaxy_peut_aider: boolean;
  /** Installé pendant que Frogtend était fermé : il reste à le vérifier et le rendre jouable (rien à télécharger). */
  rattrapage: boolean;
}

/** Lot C4c-2 : ce que l'installation a donné (`pause` : arrêtée pendant le téléchargement, rien d'installé). */
export interface BilanInstallationGog {
  pause: boolean;
  titre: string;
  dlcs_installes: string[];
  dlcs_echoues: [string, string][];
  /** Les octets des installeurs gardés (DLC en échec). */
  installeurs_gardes: number;
  /** Frogtend n'a pas pu écrire dans le dossier du jeu (droits). */
  dossier_protege: boolean;
  /** Le jeu avait été installé pendant que Frogtend était fermé : vérifié et rendu jouable. */
  rattrape: boolean;
}

export interface Profil {
  id: string;
  nom: string;
  protege: boolean;
  a_un_jeton?: boolean;
}

/** Une image d'un système (contrat 1.28) et ses CRÉDITS (`licence` null : rien à créditer, LaunchBox). */
export interface ImageSysteme {
  id: number;
  empreinte: string;
  largeur?: number;
  hauteur?: number;
  source?: string;
  licence?: string | null;
  auteur?: string | null;
  url_source?: string | null;
}

/** La fiche d'un système (contrat 1.28), telle que Firehouse l'a donnée au profil. */
export interface FicheSysteme {
  nom: string;
  nom_affiche?: string;
  fabricant?: string | null;
  date_sortie?: string | null;
  description_fr?: string | null;
  description_source?: string | null;
  description_licence?: string | null;
  images?: Partial<Record<'logo' | 'banniere' | 'fond' | 'appareil' | 'icone', ImageSysteme | null>>;
}

/** L'adresse d'une image d'un système (servie par le cœur pour le profil ouvert) ; l'empreinte change l'adresse quand
 * l'image change. */
export function adresseImageSysteme(nom: string, sorte: string, largeur: number, empreinte: string): string {
  const l = Math.min(1000, Math.max(100, Math.ceil(largeur / 100) * 100));
  return `http://systeme.localhost/${sorte}?plateforme=${encodeURIComponent(nom)}&largeur=${l}&e=${encodeURIComponent(empreinte.slice(0, 16))}`;
}

export interface Plateforme {
  /** Le nom LaunchBox : la CLÉ partout (filtres, réglages par système, chemins). */
  nom: string;
  jeux: number;
  /** Le nom court choisi par Seb (contrat 1.27 : « Mega Drive ») — AFFICHAGE seulement. */
  nom_affiche?: string;
  /** L'empreinte de l'icône monochrome du système (contrat 1.28), s'il en a une. */
  icone?: string;
}

/** Contrat 1.69 : d'où vient une fiche (liste fermée). */
export type Origine = 'firehouse' | 'boutique';

/** Contrat 1.69 : une ligne de `boutiques` (la boutique et l'id du jeu DANS elle : appid Steam, AppName Epic, id GOG). */
export interface LigneBoutique {
  source: string;
  id: string;
}

/** Contrat 1.69 : un possesseur d'une fiche. Un admin lit les noms ; un autre grade lit `{boutique}`, plus `moi: true`
 * et son `username` sur ses propres lignes. */
export interface Possesseur {
  boutique?: string | null;
  username?: string | null;
  moi?: boolean;
  compte_boutique?: string | null;
  depuis?: string | null;
}

export interface JeuResume {
  id: number;
  titre: string;
  annee: number | null;
  plateforme: string;
  genres: string[];
  developpeur: string | null;
  editeur: string | null;
  statut: string | null;
  /** Firehouse a-t-il une jaquette pour ce jeu ? */
  jaquette?: boolean | null;
  /** Change quand la jaquette change. */
  jaquette_empreinte?: string | null;
  /** Nombre de versions rangées dans Firehouse. */
  versions?: number | null;
  /** Les visuels du jeu par type, avec leurs dimensions d'origine (contrat 1.6) ; absent = pas encore relu. */
  images?: Record<string, { largeur?: number | null; hauteur?: number | null }> | null;
  /** Contrat 1.69 : `firehouse` (Firehouse a, ou aura, les fichiers) ou `boutique` (possédé dans une boutique, aucune
   * version chez Firehouse) ; absent : serveur d'avant. Jamais déduit de `versions` (voir `estFicheBoutique`). */
  origine?: Origine | string | null;
  /** Contrat 1.69 : les lignes de la bibliothèque de CE profil pour ce jeu (`[]` s'il ne le possède pas). */
  boutiques?: LigneBoutique[] | null;
  // Jeux des boutiques de la personne (lot 9 : id négatif, plateforme « Windows »).
  // Lot A (18/11) : aussi les boutiques lues sur ce PC (`epic`, `gog`, `uplay`, `amazon`, `xboxone`, `battlenet`).
  source?: 'steam' | 'galaxy' | 'local' | 'epic' | 'gog' | 'uplay' | 'amazon' | 'xboxone' | 'battlenet';
  /** Succès (obtenus, total) d'un jeu de boutique, quand la source les donne (GOG Galaxy). */
  succes?: [number, number] | null;
  boutique?: string;
  cle_boutique?: string;
  installe?: boolean;
  image?: string | null;
  minutes?: number;
  /** A6c : un jeu possédé sur plusieurs boutiques, réuni en une carte (la maîtresse d'abord). */
  copies?: { id: number; boutique: string; cle: string; installe: boolean; minutes: number }[] | null;
}

export interface Liste {
  jeux: JeuResume[];
  total: number;
  total_ludotheque: number;
}

/** Où en est un jeu du PC. */
export type EtatJeuPc = 'attente' | 'en_cours' | 'pause' | 'telecharge' | 'erreur';

export interface JeuPc {
  id: number;
  version: number;
  titre: string;
  plateforme: string;
  dossier: string;
  etat: EtatJeuPc;
  total: number;
  /** `version` : la version (carte e-Reader) d'où vient ce fichier, si ce n'est pas celle de la ligne. */
  fichiers: { n: number; nom: string; taille: number; version?: number; sha1?: string }[];
  message: string | null;
  ajoute_le: string;
  ajoute_par: string;
  /** `null` tant que le jeu n'est pas installé. */
  installation: Installation | null;
  /** Temps de jeu cumulé, en secondes. */
  temps_jeu: number;
  derniere_partie: string | null;
  /** Octets déjà sur le disque. */
  recus: number;
  /** La fiche de Firehouse que montre ce jeu pour ce profil (un jeu importé relié : contrat 1.21). */
  fiche?: number | null;
  /** Importé par une autre personne de ce PC : on peut seulement y jouer (✅ Seb 20/10). */
  d_un_autre?: boolean;
  /** Le titre de la fiche reliée (à montrer à la place de celui du fichier). */
  titre_fiche?: string | null;
}

export interface Lanceur {
  programme: string;
  arguments: string[];
  dossier: string;
}

export type Methode =
  | { sorte: 'installeur'; fichier: string; format: string }
  | { sorte: 'installeur_guide'; fichier: string }
  | { sorte: 'archive'; fichier: string; format: string }
  | { sorte: 'aucune' };

export type NatureVersion = 'pret_a_jouer' | 'rom' | 'image_disque' | 'repack' | 'installeur_origine' | 'non_dite';

export interface Installation {
  dossier: string;
  methode: Methode;
  lanceur: Lanceur | null;
  fichier_du_jeu: string | null;
  installe_le: string;
  /** Les versions d'un jeu importé (fr, eu, us/en, autres), absentes s'il n'y en a qu'une. */
  versions?: import('$lib/ludotheque/versions').VersionLocale[];
  /** Un jeu d'une boutique (Steam…), lancé par elle ; Frogtend n'écrit jamais dans son dossier. */
  boutique?: { source: string; cle: string } | null;
  /** Les fichiers que Frogtend a décompressés à côté des fichiers reçus (absent s'il n'y en a pas). */
  extraits?: string[];
}

export interface Preparation {
  nature: NatureVersion;
  methode: Methode;
  destination: string;
  notes: string | null;
  titre: string;
}

export interface Candidat {
  lanceur: Lanceur;
  relatif: string;
  note: number;
}

export interface Abri {
  dossier: string;
  fichiers: number;
  octets: number;
  /** Un jeu installé AILLEURS qui reste installé : son dossier (son désinstalleur, seulement après un oui). */
  reste_installe?: string | null;
}

export interface EmulateurInstalle {
  id: string;
  nom: string;
  version: string | null;
  dossier: string;
  programme: string;
  par_frogtend: boolean;
  installe_le: string;
  /** L'empreinte (sha256, minuscules) du paquet servi par Firehouse, vérifiée et notée à l'installation (Seb, 08/12) ;
   * absente : inconnue (installé avant, à la main, ou sans empreinte servie). */
  sha256?: string | null;
}

export interface Paquet {
  version: string;
  url: string;
  taille: number | null;
}

/** Le paquet d'un outil global (Cheat Engine…) servi par Firehouse, lu avant l'accord (`outil_paquet`). */
export interface PaquetOutil {
  version: string;
  taille: number;
  sha256: string | null;
  /** Le NOM du programme dans le paquet (`cheatengine-x86_64.exe`). */
  programme: string | null;
  /** Servi par Firehouse lui-même (et non par un site officiel). */
  par_firehouse: boolean;
  /** L'outil déjà installé a une recopie interrompue : à refaire, quoi qu'il arrive. */
  inacheve?: boolean;
}

export interface EtatRetroArch {
  coeur: string | null;
  coeur_present: boolean;
  dossier_bios: string;
  bios_manquants: string[];
}

/** Un patch d'un jeu PS3 (contrat 1.18), et s'il est activé dans RPCS3. */
export interface PatchPs3 {
  hash: string;
  description: string;
  titre: string;
  auteur: string;
  notes: string;
  /** Contrat 1.20 : la traduction de Firehouse (`null` : pas encore traduite ; `''` : texte d'origine vide). */
  description_fr?: string | null;
  notes_fr?: string | null;
  actif: boolean;
}

/** Les patchs d'un jeu PS3 et la liste des patchs de RPCS3 (présente, à jour, sa taille). */
export interface PatchsPs3 {
  numero: string | null;
  version: string | null;
  patchs: PatchPs3[];
  liste_presente: boolean;
  liste_a_jour: boolean;
  taille_liste: number;
  /** Firehouse injoignable : seules les retouches actives (pour les désactiver). */
  hors_ligne: boolean;
}

/** Un mod installé dans un jeu (son manifeste). */
export interface ModInstalle {
  cle: string;
  mod_nom: string;
  fichier: string;
  /** D'où vient le mod (`nexus/<jeu>/<numéro>` pour un mod de Nexus). Jamais montré. */
  depot?: string;
  pose_le: string;
  etat: string;
  fichiers: { chemin: string; sorte: string }[];
  /** Un jeu Steam : Steam a mis le jeu à jour depuis la pose (le mod a pu être défait). */
  steam_mis_a_jour?: boolean;
  /** M2c : un mod de Nexus posé par Frogtend d'après Firehouse (contrat 1.62) — son jeu de Nexus et son numéro. */
  domaine?: string | null;
  mod_id?: number | null;
  file_id?: number | null;
  /** Contrat 1.79 partie D : un mod LOCAL gardé par Firehouse (16 hexadécimaux) ; alors `mod_id` est absent. */
  mod_local?: string | null;
  /** M2c : ce que retirer un mod peut faire aux parties (noté à la pose : lisible hors ligne). */
  sauvegardes?: string | null;
  /** M3a (contrat 1.63) : ce manifeste est celui d'un OUTIL posé par Frogtend (REFramework…), pas d'un mod. */
  outil?: { cle: string; nom: string; version: string; revision: string; portee?: string; /** M3c : les outils dont il a besoin. */ requiert?: string[] } | null;
  /** M3a : les outils (clés du registre) que ce mod exige. */
  outils_requis?: string[];
  /** M3a : les gestes à faire à la main (le mod est « posé, à activer »). */
  a_activer?: string[];
  /** M3b : un mod CONFIÉ à un gestionnaire de mods (Fluffy) : son archive déposée intacte chez lui. */
  archive_deposee?: ArchiveDeposee | null;
  /** M3b : un outil installé pour tout le PC (Fluffy) : le nombre de mods encore confiés à lui, tous jeux confondus. */
  utilise_par_pc?: number;
  /** M3b : le nom de l'archive figure encore dans un fichier de Fluffy : un INDICE (« Fluffy semble encore l'avoir
   * activé »), jamais une preuve. */
  indice_actif?: boolean;
  /** La fiche française du mod de Nexus notée à la pose (« Ce qu'il fait », « Ce que ça change en jouant »), du texte
   * simple et court, seulement de public `tous` (le manifeste est commun à tous les profils du PC). Absente (posé avant
   * la 0.253.0, fiche réservée) : la fiche est lue chez Firehouse pour le profil ouvert, à l'affichage. */
  fiche_fr?: Pick<FicheModPc, 'description' | 'ce_que_ca_change' | 'public'> | null;
}

/** M3b (contrat 1.63 lot 2) : l'archive d'un mod déposée chez un outil (Fluffy). Jamais montrée telle quelle. */
export interface ArchiveDeposee {
  outil: string;
  dossier_outil: string;
  racine: string;
  chemin: string;
  nom: string;
  sha256: string;
}

/** M3b : un outil installé pour tout le PC (Fluffy Mod Manager). */
export interface OutilPcVu {
  cle: string;
  manifeste: string;
  nom: string;
  version: string;
  pose_le: string;
  /** Le nombre de mods encore confiés à cet outil (tous les jeux) : son retrait est refusé tant qu'il y en a. */
  utilise_par: number;
  /** Installé dans un autre dossier que celui réglé aujourd'hui (rien n'y est touché). */
  ailleurs: boolean;
  interrompu: boolean;
  /** Un de ses fichiers a changé depuis la pose (il s'est mis à jour tout seul). */
  modifie?: boolean;
  /** Le registre des mods confiés aux outils est abîmé : à écarter (à l'abri) avant tout retrait. */
  registre_abime?: boolean;
}

/** M3b : le dossier des outils de mods (réglé, sinon proposé) et les outils installés pour tout le PC. */
export interface OutilsPcEtat {
  dossier: string;
  propose: string;
  regle: boolean;
  /** Pourquoi ce dossier ne convient pas (lien, « en ligne seulement »…), sinon `null`. */
  refus: string | null;
  outils: OutilPcVu[];
}

/** Ce que rend le retrait d'un mod (ou d'un outil). */
export interface RetraitModPc {
  gardes: string[];
  laisses_a_la_boutique: string[];
  lignes_absentes?: string[];
  ini_laissees?: number;
  /** M3b : un mod confié à Fluffy — son archive avait changé depuis le dépôt : gardée telle quelle. */
  archive_changee?: boolean;
  /** M3b : un mod confié à Fluffy — son archive n'y était déjà plus. */
  archive_absente?: boolean;
}

/** M3a (contrat 1.63) : un avertissement de Firehouse (sorte fermée ; inconnue : vide, phrase neutre) et son texte. */
export interface AvertissementModPc {
  sorte: string;
  quand: string;
  texte: string;
}

/** M3a (contrat 1.63) : un outil de mods (REFramework…) dit avant l'accord. `etat` : `a_poser`, `deja_pose` (même
 * révision) ou `mise_a_jour` (une autre révision est posée : proposée, jamais imposée). */
export interface OutilModPc {
  cle: string;
  nom: string;
  role: string;
  version: string;
  revision: string;
  /** En octets : l'archive à télécharger, puis la place prise dans le jeu. */
  taille: number;
  place: number;
  duree_min: number;
  duree_max: number;
  /** MS3a (contrat 1.70 § 4) : la durée en SECONDES quand Firehouse la sert (absente : repli sur les minutes). */
  duree_s_min?: number | null;
  duree_s_max?: number | null;
  avertissements: AvertissementModPc[];
  etat: 'a_poser' | 'deja_pose' | 'mise_a_jour';
  version_posee: string | null;
  /** Un trainer (Seb, 08/12 : refusé dans un jeu à anti-triche ; l'accord d'un pack le dit). */
  trainer?: boolean;
}

/** M5a (contrat 1.63 lot 4a) : une touche d'un trainer et son effet, en français. */
export interface ToucheTrainer {
  touche: string;
  effet_fr: string;
}

/** M5a : le trainer FLiNG d'un jeu PC, tel que l'écran le montre (`sans_jeu_nexus`, `aucun`, `refuse` avec `message`, ou
 * `pret`). */
export interface TrainerVu {
  etat: 'sans_jeu_nexus' | 'aucun' | 'refuse' | 'pret';
  message: string | null;
  domaine: string | null;
  /** Le trainer retenu par Firehouse, comme un outil (taille, avertissements, état sur ce PC). */
  outil: OutilModPc | null;
  verdict: string | null;
  /** Le verdict en mots simples (« Sa plage de versions couvre ta version du jeu »). */
  verdict_mots: string | null;
  plage: string | null;
  options: number | null;
  admin: boolean;
  /** L'exception « hors ligne seulement » posée par un admin. */
  hors_ligne: boolean;
  anti_triche: string[];
  touches: ToucheTrainer[];
  avertissements: AvertissementModPc[];
  gestes: string[];
  page: string | null;
  /** Ce que le PC refuse (bits du jeu, .NET Framework absent) : rien ne s'installe ni ne se lance. */
  probleme_pc: string | null;
  avec_le_jeu: boolean;
  refuse_au_canape: boolean;
  /** ✅ Seb 05/12 : « aucune sauvegarde à mettre à l'abri » — la réponse « jouer quand même » retenue pour ce jeu. */
  sans_sauvegarde: boolean;
}

/** M5a : ce qu'il faut dire AVANT un lancement avec le trainer (les questions maison). */
export interface PreparationTrainer {
  cle: string;
  nom: string;
  admin: boolean;
  hors_ligne: boolean;
  anti_triche: string[];
  touches: ToucheTrainer[];
  avertissements: AvertissementModPc[];
}

/** Contrat 1.79 : un jeu de Nexus d'une fiche à plusieurs jeux (une collection), recontrôlé par le cœur. */
export interface EntreeCollectionPc {
  domaine: string;
  /** Texte simple, 80 caractères au plus ; `""` : pas nommé (l'écran prend le titre de la fiche et l'ordre). */
  sous_titre_fr: string;
  exe: { racine: string; chemin: string } | null;
  principal: boolean;
  etat: 'en_preparation' | 'pret' | 'attente_accord' | 'echec';
}

/** M2c : le jeu de Nexus Mods d'un jeu du PC (`a_choisir` : la personne choisit parmi `candidats`). Contrat 1.79 :
 * `a_choisir_sous_jeu` — une fiche à plusieurs jeux sans jeu choisi pour ce profil : la question seule, rien deviné. */
export interface JeuNexusPc {
  etat: 'pret' | 'a_choisir' | 'inconnu' | 'a_choisir_sous_jeu';
  domaine: string | null;
  nom: string | null;
  /** Contrat 1.79 : les jeux de la fiche (vide : un jeu simple). Le sélecteur ne se montre qu'à partir de deux. */
  collection?: EntreeCollectionPc[];
  /** Contrat 1.79 : le jeu de la collection choisi par ce profil (`null` : pas encore choisi). */
  sous_jeu?: string | null;
  /** Contrat 1.66 : `par` dit comment Firehouse l'a trouvé (`titre`, `titre_reduit` : seulement par le titre). */
  candidats: { domaine: string; nom: string; certitude: string; par?: string | null }[];
  /** Contrat 1.66 : le choix de la personne (jeu Epic) dit à Firehouse — `proposee` ou `etablie`. */
  correspondance?: 'proposee' | 'etablie' | null;
  /** Contrat 1.66 : pourquoi ce choix n'a pas pu être dit à Firehouse (il reste retenu sur ce PC). */
  correspondance_motif?: string | null;
}

/** M2c : ce que Firehouse sait des mods d'un jeu (`valide`, `verifie` : comme valide ; `a_confirmer` : préparé par
 * l'IA, pas encore relu). */
export interface SavoirModsPc {
  etat: string;
  /** Frogtend ne sait pas suivre ce savoir : le motif (aucun mod ne se pose). */
  refus: string | null;
  /** La version du programme du jeu ; `null` : pas de liste de tous les mods. */
  version_exe: string | null;
  sauvegardes: string | null;
  /** M2d : la phrase de Firehouse à montrer TELLE QUELLE en tête des mods et avant la pose (`null` : rien). */
  avertissement_pose?: string | null;
  /** Contrat 1.66 : la boutique demandée (celle du jeu installé). */
  boutique?: string | null;
  /** Contrat 1.66 : les boutiques dont Firehouse connaît déjà le savoir (liste fermée). */
  boutiques?: string[];
  /** Contrat 1.66 : le savoir est inconnu pour la BOUTIQUE de ce jeu (l'écran le dit avec sa propre phrase ; le motif
   * brut de Firehouse n'est jamais envoyé). */
  boutique_inconnue?: boolean;
  /** Contrat 1.66 : Firehouse est trop ancien pour la boutique de ce jeu. */
  trop_ancien?: boolean;
  /** Contrat 1.66 : le nom court des chargeurs que Frogtend ne sait pas installer (« SKSE64 »). */
  chargeurs_hors_frogtend?: string[];
  /** Contrat 1.67 : la phrase de Firehouse quand le jeu a un anti-triche, montrée en permanence en tête de la page Mods
   * (`null` : aucun, inconnu ou pas dit). */
  anti_triche_texte?: string | null;
}

/** M2d : une demande de préparation des mods d'un jeu à Firehouse (contrat 1.62, « à la demande »). */
export interface DemandeModsPc {
  demande_id: number;
  etat: 'en_preparation' | 'pret' | 'attente_accord' | 'echec';
  jeu: string | null;
  etape: string | null;
  estimation_min: number | null;
  motif: string | null;
  pose_automatique: boolean | null;
  pose_motif: string | null;
  /** Besoin 72 (facultatif) : le jeu de Nexus envoyé que Firehouse a écarté. */
  jeu_demande_ecarte?: string | null;
  /** Besoin 72 (facultatif) : pourquoi Firehouse a choisi `jeu` (montré tel quel). */
  jeu_motif?: string | null;
  /** Contrat 1.79 : les jeux de la fiche, recontrôlés par le cœur (absent : un jeu simple). */
  jeux_nexus?: EntreeCollectionPc[] | null;
}

/** M2c : le verdict de compatibilité d'un mod avec la version du jeu (`en_cours` : pas encore calculé, JAMAIS
 * « compatible »). */
export interface CompatibiliteModPc {
  compatible: boolean | null;
  certitude: string | null;
  raison: string | null;
  en_cours?: boolean;
}

/** M2c : la fiche française d'un mod (forme 1.46). */
export interface FicheModPc {
  etat?: string | null;
  description?: string | null;
  type?: string | null;
  interet?: number | null;
  public?: string | null;
  prerequis?: { nexus: { mod_id: number; nom: string; essentiel: boolean }[]; dlc: { nom?: string }[]; externes: { nom?: string; url?: string }[] } | null;
  ce_que_ca_change?: string | null;
  certitude?: string | null;
  relecture?: string | null;
}

/** M2c : un mod d'une liste (recommandés, essentiels, tous). */
export interface ModPcNexus {
  mod_id: number;
  nom: string;
  auteur?: string | null;
  version?: string | null;
  maj_le?: string | null;
  image?: string | null;
  image_empreinte?: string | null;
  endorsements?: number | null;
  telechargements?: number | null;
  fiche_fr?: FicheModPc | null;
  compatibilite?: CompatibiliteModPc | null;
  liste?: string | null;
  essentiel?: boolean | null;
  adulte?: boolean | null;
  /** MS3b (contrat 1.70 § 1) : la clé de la catégorie du mod (absente d'un Firehouse d'avant 1.70). */
  categorie?: string | null;
  /** MS3b : son nom en français (« Personnages et tenues »). */
  categorie_nom?: string | null;
}

/** MS3b (contrat 1.70 § 1) : une catégorie de mods servie par Firehouse (`cle`, et son `nom` en français). */
export interface CategorieModPc {
  cle: string;
  nom: string;
}

/** M2c : une page d'une liste de mods. */
export interface ListeModsPc {
  total: number;
  offset: number;
  count: number;
  version_jeu_reconnue: string | null;
  verifications_en_cours: number;
  /** MS3b (contrat 1.70 § 1) : les 11 catégories, TOUJOURS toutes (même celles que le jeu n'a pas) ; `null` ou absent :
   * un Firehouse d'avant 1.70 (aucun filtre à proposer). */
  categories?: CategorieModPc[] | null;
  /** MS3b : la clé de la catégorie filtrée (`null` : aucun filtre). */
  categorie?: string | null;
  mods: ModPcNexus[];
}

/** M2c : un fichier de mod dit avant l'accord (le nom donné par l'auteur, jamais un nom de fichier technique). */
export interface FichierModPc {
  file_id: number;
  nom: string;
  version: string | null;
  taille: number | null;
}

/** MS3a (contrat 1.70 § 2.1) : un prérequis connu AVANT le oui. `besoin` : `requis` ou `facultatif` ; `etat` :
 * `posable`, `refuse` (avec son `motif`) ou `inconnu` (« pas vérifié », jamais un refus). */
export interface PrerequisAttenduModPc {
  mod_id: number | null;
  nom: string | null;
  file_id: number | null;
  taille_octets: number | null;
  besoin: 'requis' | 'facultatif';
  etat: 'posable' | 'refuse' | 'inconnu';
  motif: string | null;
  /** Déjà posé par Frogtend dans ce jeu. */
  deja_pose?: boolean;
}

/** MS3a : les clés du contrat 1.70 d'un mod seul, portées par la préparation et le plan prêt (toutes facultatives :
 * absentes = un Firehouse plus ancien, comportement d'avant). */
export interface Cles170ModPc {
  /** Absent ou `null` : pas servi (la liste de la fiche vaut) ; sinon elle la REMPLACE. */
  prerequis_attendus?: PrerequisAttenduModPc[] | null;
  /** `true` : le mod touche aux parties (motif servi) ; `false` : sûr que non ; `null`/absent : on ne sait pas. */
  touche_parties?: boolean | null;
  touche_parties_motif?: string | null;
  /** En SECONDES. */
  duree_s?: { min: number; max: number } | null;
  /** L'archive et les outils du plan (un outil déjà posé compté quand même), SANS les prérequis (Firehouse 4.100.1). */
  octets_a_transferer?: number | null;
  /** La somme des tailles connues des prérequis posables (facultatifs compris), 0 si aucun (Firehouse 4.100.1). */
  octets_prerequis?: number | null;
}

/** M2c : l'accord chiffré d'un mod, avant tout téléchargement. */
export interface PreparationModPc extends Cles170ModPc {
  /** MS3a : le plan lu avant le oui refuse le mod : la phrase, dite SANS bouton d'accord (rien n'est préparé). */
  refus?: string | null;
  fichier: FichierModPc;
  prerequis: { mod_id: number; nom: string; essentiel: boolean; deja_pose: boolean; fichier: FichierModPc | null }[];
  autres_prerequis: string[];
  a_confirmer: boolean;
  sauvegardes: string | null;
  version_exe: string | null;
  /** M2d : l'avertissement de pose du savoir, montré tel quel dans l'accord. */
  avertissement_pose?: string | null;
  /** Contrat 1.66 : le nom court des chargeurs que Frogtend ne sait pas installer, dits dans l'accord. */
  chargeurs_hors_frogtend?: string[];
  /** M3a : les prérequis de la fiche qui sont des OUTILS du registre, ajoutés d'office. */
  outils?: OutilModPc[];
  /** M3a : les avertissements du plan, lus dès son état « a_obtenir » (dits dans ce premier accord). */
  avertissements?: AvertissementModPc[];
  /** M3b : les gestes à la main du plan, lus dès son état « a_obtenir » (dits AVANT le oui, dans ce premier accord). */
  a_la_main?: string[];
  /** M3b : `frogtend` (Frogtend pose lui-même) ou `fluffy` (Frogtend dépose chez Fluffy, la personne y active). */
  gestionnaire?: string;
  /** M3c : le mod est un PRESET ReShade (lu dès ce premier accord). */
  preset?: boolean;
  /** M3c : tous les outils exigés sont connus dès ce premier accord (`false` : l'écran ne dit pas « En tout »). */
  outils_connus?: boolean;
  /** M3c : la place du mod décompressé (plan prêt), en octets. */
  place_mod?: number | null;
}

/** M2c : une étape des choix d'un installateur de mod. */
export interface EtapeFomodPc {
  titre_fr: string;
  selection: string;
  choix: { id: string; libelle_fr: string; description_fr?: string | null; conseille: boolean; choisi?: boolean | null }[];
}

/** M2c : un plan prêt (à poser une fois l'archive téléchargée). */
export interface PlanPretModPc extends Cles170ModPc {
  etat: 'pret';
  revision_plan: string;
  taille_decompressee: number | null;
  /** MS3a : `facultatif` (contrat 1.70 § 2.3) : décochable, le plan reste valable sans lui (absent : requis). */
  prerequis: { mod_id: number; file_id: number | null; facultatif?: boolean }[];
  compatibilite: CompatibiliteModPc | null;
  signature: string;
  /** M3a : les outils exigés par le plan (`installer_outil`). */
  outils?: OutilModPc[];
  /** M3a : les avertissements du plan. */
  avertissements?: AvertissementModPc[];
  /** M3a : les gestes à faire à la main après la pose (dits AVANT le oui) : le mod sera « posé, à activer ». */
  a_la_main?: string[];
  /** M3a : le nombre de réglages d'outil écrits (`ini_cle`). */
  reglages?: number;
  /** M3c (contrat 1.63 lot 3) : le mod est un PRESET ReShade (Frogtend le choisit lui-même ; un seul à la fois). */
  preset?: boolean;
  /** Lot 1.77 : l'outil lancé pendant la pose (BodySlide) — dit dans l'accord ; `null` : aucun. */
  construction?: ConstructionModPc | null;
}

/** Lot 1.77 : l'outil lancé pendant la pose : son nom, sa durée maximale (s), la place de ses copies (octets). */
export interface ConstructionModPc {
  outil: string;
  duree_max_s: number;
  copies_octets: number | null;
}

/** M2c : le plan d'un fichier de mod, tel que le cœur le rend. */
export type PlanModPc =
  | PlanPretModPc
  | { etat: 'a_choisir'; fomod: { etapes: EtapeFomodPc[]; complet?: boolean | null; traduction?: string | null } }
  | { etat: 'arret'; message: string; /** M2d : `a_obtenir`, `refuse`, `a_la_main`, `inconnu`, `autre`, `illisible`, `incompatible`. */ cause?: string }
  | { etat: 'choix_invalide'; detail: string }
  | { etat: 'plan_change'; detail: string; nouveau: PlanModPc };

/** Contrat 1.79 partie D : un mod LOCAL gardé par Firehouse (le lot Kingdom Hearts de Seb), tel que le cœur le rend. */
export interface ModLocalPc {
  /** L'identité du mod (16 hexadécimaux) : deux mods du même nom restent deux mods. */
  mod_local: string;
  nom: string;
  version: string | null;
  /** `archive` (seule sorte posable aujourd'hui), `patch_kh`, `script_lua`, `fichier`, ou une autre. */
  sorte: string;
  /** `tous` ou `reserve`. */
  public: string;
  /** `pret` ou `en_preparation`. */
  etat: string;
  fichier: { url: string; taille_octets: number; sha256: string } | null;
  /** Le fichier de Nexus qui le remplace (proposé, jamais suivi seul). */
  remplace_par: { mod_id: number; file_id: number; raison: string | null } | null;
  /** Posé par Frogtend dans ce jeu. */
  pose: boolean;
}

/** Contrat 1.79 B et C : ce qui reste à faire par la personne avant la pose d'un patch de Kingdom Hearts. */
export type AFaireKhPc =
  | { quoi: 'rien' }
  /** Les deux langues conviennent : la question est posée une fois, puis gardée pour ce PC. */
  | { quoi: 'langue'; langues: string[] }
  /** Avant la première copie des fichiers d'origine : « Vérifier l'intégrité » (Steam : son numéro ; Epic : son lanceur). */
  | { quoi: 'integrite'; steam_appid: string | null; epic: boolean }
  /** Le jeu a été mis à jour depuis la copie : la même vérification. */
  | { quoi: 'version_changee'; steam_appid: string | null; epic: boolean };

/** Contrat 1.79 B et C : un patch KH ou un script prêt pour l'accord. */
export interface PretKhPc {
  sorte: string;
  revision_plan: string;
  /** Ce qui sera téléchargé (l'archive, et l'outil s'il est à installer). */
  telechargement_octets: number;
  /** La place disque nécessaire sur le disque du JEU, copie des fichiers d'origine comprise. */
  place_octets: number;
  /** La place sur le disque où va l'archive (la garde), quand ce n'est pas celui du jeu ; sinon 0. */
  place_garde_octets: number;
  duree_estimee_s: { min: number; max: number } | null;
  avertissements: string[];
  outil: { cle: string; nom: string; revision: string; taille_octets: number; place_octets: number } | null;
  a_faire: AFaireKhPc;
  /** Les octets gardés de côté par les patchs de ce jeu (jamais vidés seuls). */
  restes_octets: number;
}

/** Contrat 1.79 B et C : la préparation — fermée (le motif tel quel) tant que Firehouse ne sert pas l'outil, ou prête. */
export type PreparationKhPc = { etat: 'ferme'; message: string } | ({ etat: 'pret' } & PretKhPc);

/** Contrat 1.79 B et C : le bilan d'une pose ou d'un retrait. `ecran` : jamais rempli pour un patch réservé. */
export interface ResultatKhPc {
  fait: boolean;
  message: string | null;
  ecran: string[];
  a_activer: string | null;
}

/** Contrat 1.79 B : le suivi de la vérification Steam (appmanifest relu toutes les 3 s). */
export type EtatSuiviSteamPc =
  | { etat: 'attente'; secondes: number; repli_permis: boolean }
  | { etat: 'en_cours'; secondes: number }
  | { etat: 'fini' }
  | { etat: 'introuvable' }
  /** Plus de 2 heures : à relancer. */
  | { etat: 'expire' };

/** Contrat 1.79 B : ce que demande le retrait d'un patch avant le oui. */
export interface RetraitKhPc {
  rejeu: boolean;
  a_telecharger_octets: number;
  duree_estimee_s: { min: number; max: number } | null;
}

/** Contrat 1.79 B et C : les sortes KH ouvertes par le registre du moment, et l'état des patchs de ce jeu sur ce PC. */
export interface OuvertsKhPc {
  patch_kh: boolean;
  script_lua: boolean;
  patchs: number;
  a_rejouer: boolean;
  interrompu: boolean;
  restes_octets: number;
  /** Les `mod_local` des scripts posés qui attendent LuaBackend. */
  a_activer: string[];
}

/** Contrat 1.79 partie D : la liste des mods locaux d'un jeu de Nexus (la dernière gardée si Firehouse ne répond pas). */
export interface LocauxPc {
  mods: ModLocalPc[];
  garde_le_ms: number | null;
  hors_ligne: boolean;
}

/** M2c : ce que rend une pose (posée, ou le plan a changé depuis l'accord). */
export type ResultatPoseModPc =
  | {
      etat: 'pose';
      bilan: { ajoutes: number; remplaces: number; identiques: number };
      /** Lot 1.77 : la construction par l'outil n'a pas abouti (le mod est posé, à activer) : le message. */
      construction?: string | null;
    }
  | { etat: 'plan_change'; plan: PlanModPc };

// ---- M4a (04/12) : les PACKS de mods d'un jeu PC (contrat 1.64) ----

/** M4a : un pack (sans ses éléments) ; `a_moi` : renommer, partager et supprimer sont proposés. */
export interface PackModsPc {
  id: string;
  nom: string;
  jeu: string;
  /** `personne` (pseudo, nom affiché), `firehouse` (⭐ Conseillé), ou `autre`. */
  auteur: { sorte: string; username?: string | null; nom_affiche?: string | null };
  partage: 'prive' | 'famille';
  adulte: boolean;
  version_jeu: { affichee: string | null; exe: string | null } | null;
  revision: string;
  cree_le: string | null;
  maj_le: string | null;
  nb_elements: number;
  a_moi: boolean;
  /** MS3c (contrat 1.71 § 2) : la préparation du pack conseillé pour la boutique de la copie (`null`/absent : pas servie,
   * comme avant). */
  adapte?: AdaptePackPc | null;
  /** MS3c : les presets ReShade au choix (au plus 3, dans l'ordre servi) ; `null`/absent : pas servis ; vide tant que
   * `adapte.etat` n'est pas `pret`. */
  presets_au_choix?: PresetAuChoixPc[] | null;
  /** Besoin 97 (contrat 1.64 § 9 a) : l'identifiant du pack que celui-ci COMPLÈTE (« ⭐ Conseillé (admins) » complète
   * « ⭐ Conseillé ») ; `null`/absent : aucun. */
  complete?: string | null;
}

/** MS3c : un mod retiré du pack adapté (aucun équivalent pour cette copie), avec sa raison en phrase. */
export interface RetireAdaptePc {
  mod_id: number | null;
  nom: string | null;
  motif: string | null;
}

/** MS3c (contrat 1.71 § 2) : `adapte` du pack conseillé — `pret` (adapté), `en_preparation` (pack de base, à relire) ou
 * `indisponible` (pack de base ; `motif` jamais montré brut en tête). */
export interface AdaptePackPc {
  boutique: string | null;
  etat: 'pret' | 'en_preparation' | 'indisponible';
  motif: string | null;
  retires: RetireAdaptePc[];
}

/** MS3c : un preset ReShade proposé (vignette par `adresseVignetteMod(jeu, mod_id, image_empreinte)`). */
export interface PresetAuChoixPc {
  mod_id: number;
  nom: string | null;
  endorsements: number | null;
  raison: string | null;
  image: string | null;
  image_empreinte: string | null;
}

/** MS3c : le mod qu'un élément REMPLAÇANT du pack adapté remplace, et pourquoi. */
export interface RemplacePackPc {
  mod_id: number | null;
  nom: string | null;
  motif: string | null;
}

/** M4a : un élément d'un pack, dans l'ordre de pose. `inconnue` : une sorte que Frogtend ne connaît pas (sautée). */
export interface ElementPackModsPc {
  sorte: 'mod' | 'outil' | 'inconnue';
  mod_id: number | null;
  /** `null` : « le fichier principal le plus récent compatible ». */
  file_id: number | null;
  choix: string[] | null;
  nom: string | null;
  cle: string | null;
  /** MS3c : un remplaçant du pack adapté (absent : pas un remplaçant). */
  remplace?: RemplacePackPc;
  /** MS3c : la phrase du remplaçant pour la personne. */
  raison?: string;
}

/** M4a : un pack complet. MS3c : `relire_dans_s` et `preparation_trop_longue` comme pour la liste (absents : rien). */
export interface PackCompletModsPc extends PackModsPc {
  elements: ElementPackModsPc[];
  relire_dans_s?: number | null;
  preparation_trop_longue?: boolean;
}

/** CL-b : une première page de mods gardée pour ce profil (`mods_pc_liste_gardee`), telle qu'elle avait été reçue. */
export interface ListeModsGardee {
  liste: ListeModsPc;
  /** Quand elle a été reçue (millisecondes depuis 1970). */
  garde_le_ms: number;
}

/** M4a : la liste des packs d'un jeu (`hors_ligne` : celle gardée pour ce profil, Firehouse n'a pas répondu). MS3c :
 * `boutique` (celle de la copie, envoyée à Firehouse), `relire_dans_s` (le pack conseillé est en préparation : relire la
 * liste dans ce nombre de secondes), `preparation_trop_longue` (plus de relecture : le pack de base est montré). */
export interface PacksModsPc {
  packs: PackModsPc[];
  hors_ligne: boolean;
  boutique?: string | null;
  relire_dans_s?: number | null;
  preparation_trop_longue?: boolean;
}

/** M4a : une modification (faite, ou refusée : le pack a changé chez Firehouse, le voici). */
export type ModificationPackPc = { etat: 'fait'; pack: Omit<PackCompletModsPc, 'a_moi'> } | { etat: 'pack_change'; detail: string; pack: Omit<PackCompletModsPc, 'a_moi'> };

/** M4a : un élément du plan d'un pack. */
export interface ElementPlanPackPc {
  index: number;
  sorte: 'mod' | 'outil' | 'inconnue';
  mod_id: number | null;
  cle: string | null;
  nom: string;
  /** Besoin 97 : `conflit` — en conflit avec un élément de l'autre pack (plan commun), à trancher par la personne. */
  etat: 'pret' | 'a_obtenir' | 'a_choisir' | 'refuse' | 'incompatible' | 'conflit';
  motif: string | null;
  revision_plan: string | null;
  file_id_retenu: number | null;
  taille_octets: number | null;
  taille_decompressee: number | null;
  outils: string[];
  outils_attendus: string[];
  avertissements: AvertissementModPc[];
  a_la_main: string[];
  prerequis: number[];
  compatibilite: CompatibiliteModPc | null;
  /** Déjà posé par Frogtend dans ce jeu : pas reposé. */
  deja_pose: boolean;
  /** Les choix d'installation enregistrés dans le pack. */
  choix: string[] | null;
  file_id_epingle: number | null;
  /** MS3c : ceux de `prerequis` qui sont FACULTATIFS (décochés d'abord). */
  prerequis_facultatifs?: number[];
  /** MS3c : les prérequis attendus de cet élément (forme du contrat 1.70, comme pour un mod seul) ; `null` : pas servis. */
  prerequis_attendus?: PrerequisAttenduModPc[] | null;
  /** MS3c : l'élément est le preset choisi (posé en dernier). */
  preset_choisi?: boolean;
  /** MS3c : un remplaçant du pack adapté (le mod remplacé, et pourquoi). */
  remplace?: RemplacePackPc;
  raison?: string;
  /** Besoin 97 : le ou les packs d'où vient l'élément (plan commun) ; vide/absent : un plan simple. */
  packs?: string[];
}

/** Besoin 97 (contrat 1.64 § 9 c) : un conflit entre deux éléments des deux packs (leurs numéros, mods et noms). */
export interface ConflitPackPc {
  elements: [number, number];
  mod_ids: [number, number];
  noms: [string, string];
  raison: string;
}

/** M4a : le plan d'un pack pour ce PC — l'accord unique. */
export interface PlanPackPc {
  pack: PackCompletModsPc;
  pack_revision: string;
  /** MS3c : la révision du pack SANS le preset (celle à comparer au pack lu, et entre deux plans) ; absente : `pack_revision`. */
  pack_revision_base?: string;
  /** MS3c : le preset choisi, repris par le plan (`null` : sans preset). */
  preset_choisi?: number | null;
  /** MS3c : la préparation du pack pour la copie (écho du plan). */
  adapte?: AdaptePackPc | null;
  elements: ElementPlanPackPc[];
  outils: OutilModPc[];
  outils_inconnus: string[];
  /** MS3c : `facultatif` vrai : une case DÉCOCHÉE d'abord, posée seulement si la personne la coche. */
  prerequis_ajoutes: { mod_id: number; nom: string; pour: number[]; fichier: FichierModPc | null; facultatif?: boolean }[];
  prerequis_dans_le_pack: { mod_id: number; index: number }[];
  taille_totale_octets: number | null;
  place_disque_octets: number | null;
  duree_min: number | null;
  duree_max: number | null;
  /** MS3a (contrat 1.70 § 4) : la durée du pack entier en SECONDES (absente : repli sur les minutes). */
  duree_s?: { min: number; max: number } | null;
  octets_a_transferer?: number | null;
  avertissements: AvertissementModPc[];
  a_la_main: string[];
  installable: boolean;
  version_pack: string | null;
  version_ici: string | null;
  version_reconnue: string | null;
  gestionnaire: string;
  a_confirmer: boolean;
  sauvegardes: string | null;
  avertissement_pose: string | null;
  /** Contrat 1.66 : le nom court des chargeurs que Frogtend ne sait pas installer, dits dans l'accord. */
  chargeurs_hors_frogtend?: string[];
  /** Besoin 97 : le pack complété d'un plan commun (`null`/absent : un plan simple). */
  avec?: { pack_id: string; pack_revision: string; nom: string } | null;
  /** Besoin 97 : les conflits entre les deux packs, à trancher (vide/absent : aucun). */
  conflits?: ConflitPackPc[];
}

/** Lot M1 : un mod posé par Vortex — `source` (son dossier dans le dépôt de Vortex) est la clé, jamais montrée. */
export interface ModVortex {
  source: string;
  nom: string;
  fichiers: number;
}

/** Lot M1 : ce que les journaux du jeu et de ses outils de mods disent (aucun chemin). */
export interface DiagnosticVortex {
  version: string | null;
  version_precedente: string | null;
  refus: { outil: string; version_attendue: string | null }[];
  plante: { chargeur: string; greffon: string } | null;
  erreurs_scripts: number;
  outil_scripts: string | null;
}

/** Lot M1 : l'état des mods de Vortex d'un jeu (`mods_vortex_etat`). */
export interface EtatVortex {
  present: boolean;
  refus: string | null;
  mods: ModVortex[];
  /** Les fichiers PROUVÉS (ceux qu'un retrait rangerait) et leur poids (`octets`). */
  fichiers: number;
  octets: number;
  retrait: { en_cours: boolean; faits: number; total: number; laisses: number; laisses_rompus: number; sauvegardes_vortex: number } | null;
  retires: ModVortex[];
  /** 0.227.1 : les mods REMIS dans le jeu par Frogtend (partie « 🧩 Dans le jeu »), avec leur nombre de fichiers remis. */
  remis: ModVortex[];
  diagnostic: DiagnosticVortex;
  /** Les `source` des mods que le diagnostic désigne. */
  en_cause: string[];
  /** `partie` (le jeu tourne ou est occupé) ou `vortex` (Vortex ouvert) : rien ne peut se faire maintenant. Lot LO : plus
   * de verrou pour GOG Galaxy (prévenir seulement). */
  verrou: 'partie' | 'vortex' | null;
}

/** M2b (03/12) : ce que Nexus Mods (par le relais de Firehouse, contrat 1.54) dit d'une ancienne archive de mod. */
export type EtatArchiveAncienne = 'reconnu' | 'non_reconnu' | 'ambigu' | 'pas_verifie' | 'illisible' | 'en_ligne';

/** Une ancienne archive de mod (laissée par Vortex) : `nom` est le nom du fichier (jamais un chemin), la clé ; jamais
 * montré tel quel (`nom_lisible`, ou le nom du mod sur Nexus). */
export interface ArchiveAncienne {
  nom: string;
  nom_lisible: string;
  taille: number;
  modifie: number;
  md5: string | null;
  etat: EtatArchiveAncienne;
  mod_id: number | null;
  file_id: number | null;
  /** Le nom du fichier sur Nexus (gardé pour M2c ; jamais montré). */
  nom_fichier?: string | null;
  nom_mod: string | null;
  /** La version de CE fichier (pas demandée en M2b : quota). */
  version: string | null;
  /** La dernière version du mod sur Nexus. */
  version_mod: string | null;
  categorie: string | null;
  adulte: boolean;
  /** `ambigu` : le nombre de mods différents qui ont ce md5. */
  candidats: number;
}

/** La reconnaissance des anciens mods d'un jeu, gardée pour le profil ouvert (lisible hors ligne). */
export interface ReconnaissanceAnciens {
  domaine: string;
  nom_jeu: string | null;
  /** Le sous-dossier lu quand il ne porte pas le nom du jeu sur Nexus (choisi par la personne). */
  sous_dossier?: string | null;
  /** Secondes depuis 1970. */
  lu_le: string;
  archives: ArchiveAncienne[];
  /** Pourquoi elle n'est pas allée au bout (quota, Nexus coupé, Firehouse injoignable). */
  incomplet: string | null;
}

export interface JeuNexus {
  domaine: string;
  nom: string;
  game_id: number | null;
  certitude: string;
}

/** Un jeu de Nexus proposé (Firehouse n'en est pas sûr) : `archives`, celles du sous-dossier à son nom sur ce PC. */
export interface CandidatNexus {
  domaine: string;
  nom: string;
  certitude: string;
  archives: number | null;
}

/** Ce qu'une reconnaissance lirait, dit avant l'accord. */
export interface PrevisionAnciens {
  etat: 'sans_reglage' | 'a_choisir' | 'inconnu' | 'sans_dossier' | 'vide' | 'pret';
  domaine: string | null;
  nom_jeu: string | null;
  sous_dossier: string | null;
  candidats: CandidatNexus[];
  /** `sans_dossier` : les sous-dossiers présents (noms seulement) et leur nombre d'archives. */
  sous_dossiers: { nom: string; archives: number }[];
  archives: number;
  octets: number;
  octets_a_lire: number;
  rar_7z: number;
  /** Les archives synchronisées par OneDrive : jamais lues. */
  en_ligne: number;
  /** Au plus ce nombre de questions à Nexus (par Firehouse). */
  questions_max: number;
  /** Le plus petit quota restant chez Firehouse (heure ou jour) ; `null` : pas dit. */
  quota_restant: number | null;
  /** L'heure de reprise de ce quota, lisible (« vers 17:00 »). */
  reprise: string | null;
}

export interface BilanRetraitVortex {
  deplaces: number;
  laisses: number;
  laisses_rompus: number;
  mods: number;
  octets: number;
  dossiers_retires: number;
  sauvegardes_vortex: number;
  deploiement_range: boolean;
}

export interface BilanRemiseVortex {
  remis: number;
  places_prises: number;
  changes: number;
  /** Windows a refusé le renommage pour une autre raison (0.227.1). */
  erreurs?: number;
  deploiement_remis: boolean;
}

/** 0.227.1 : ce que le retrait d'UN mod remis a fait. */
export interface BilanRetraitModVortex {
  ranges: number;
  /** Plus ceux que Frogtend avait remis (changés, remplacés, lien sur le chemin). */
  changes: number;
  /** Effacés depuis la remise (ils ne bloquent plus le mod). */
  partis: number;
  places_prises: number;
  /** Windows a refusé le renommage pour une autre raison. */
  erreurs: number;
  /** Partis à part sans être reconnus : proposés à la remise. */
  coinces: number;
  /** Les mods dont au moins un fichier a été rangé. */
  mods: number;
}

export interface EmulateurRecommande {
  nom: string;
  site: string;
  recommande: boolean;
  ligne_de_commande: string;
  extensions: string[];
  bios: string;
  // Contrat 14 (Firehouse, 02/10) : absents tant que Firehouse ne les sert pas.
  id?: string;
  site_officiel?: string;
  telechargement?: { type: 'github' | 'forgejo' | 'gitlab' | 'direct' | 'page'; url?: string | null; format?: string };
  programme?: string;
  forks?: (EmulateurRecommande & { actif?: boolean; note?: string })[];
}

/** Un BIOS ou firmware du conseil (contrat 1.8–1.11, relevés réels du 16/10). Seul `conseil.bios` fait foi (jamais la
 * chaîne `bios` d'une ligne LaunchBox). */
export interface BiosConseil {
  fichier: string;
  type: 'fichier' | 'dossier' | 'motif' | 'installation' | 'archive';
  racine: 'system_retroarch' | 'dossier_emulateur' | 'installation_par_l_emulateur' | string;
  chemin?: string;
  facultatif?: boolean;
  /** Une clé gardée au coffre (keys.txt de la Wii U) : jamais servie, Frogtend dit qu'elle manque. Les clés Switch
   * sont servies depuis le contrat 1.38 (`disponible`, sous `user/keys/`). */
  coffre?: boolean;
  note?: string;
  disponible?: boolean;
  sha1?: string;
  taille?: number;
  url?: string;
  /** Type `motif` : les fichiers servis (`null` est lu comme une liste vide). */
  fichiers?: { nom: string; sha1: string; taille: number; url: string }[] | null;
  /** La version (un firmware, contrat 1.38), quand Firehouse la connaît. */
  version?: string;
}

/** Un cœur RetroArch servi par Firehouse (contrat 1.12). */
export interface PaquetCoeur {
  url: string;
  sha256: string;
  taille: number;
  version: string;
  source: string;
}

/** Le conseil de la maison pour un système (contrat 1.8) : il PRIME sur la liste LaunchBox ; `null` = aucun conseil
 * (jamais deviné). */
export interface Conseil {
  plateforme: string;
  /** L'id de l'émulateur dans les sources de Firehouse (« retroarch », « pcsx2 », « dosbox_staging »…). */
  emulateur: string;
  coeur: string | null;
  /** SA ligne de commande (« -L "cores\snes9x_libretro.dll" "%rom%" ») ; depuis le contrat 1.16, COMPLÈTE aussi pour un
   * émulateur autonome (« -b -e "%rom%" »), avec `%rom%`, `%rom_nom%`, `%rom_dossier%` ; vide = non fournie. */
  ligne_de_commande: string;
  /** Contrat 1.41 : une alternative décrit SES fichiers système (`bios`) et SA ligne (`commande`) ; `null` (ou
   * absent) = non décrits : jamais ceux du conseil (Ryubing : ses clés vont dans `portable/system/`, pas dans le
   * `user/keys/` d'Eden ; sa ligne `-f "%rom%"`, jamais `-g`). */
  alternatives: { nom: string; emulateur: string | null; coeur: string | null; quand: string; site: string; paquet?: PaquetCoeur | null; bios?: BiosConseil[] | null; commande?: string | null }[];
  bios: BiosConseil[];
  paquet?: PaquetCoeur | null;
  version_attendue: string | null;
  note: string;
  origine: string;
  maj_le: string;
}

/** Ce que Frogtend a fait des fichiers système (BIOS) d'une console (`bios_poser`). */
export interface BilanBios {
  poses: string[];
  deja: string[];
  a_poser: string[];
  cles: string[];
  firmwares: string[];
  echecs: string[];
}

/** Ce que devient l'installation d'un émulateur décrit par Firehouse. */
export type InstallationFirehouse =
  | { sorte: 'installe'; emulateur: EmulateurInstalle }
  | { sorte: 'a_choisir'; dossier: string; version: string; candidats: string[]; sha256?: string | null };

/** Contrat 1.68 : la cible d'une table servie (`cible`) ; `null` partout = inconnue. */
export interface CibleTableCe {
  plage?: { texte?: string | null; min?: string | null; max?: string | null; ouverte?: boolean | null } | null;
  /** Les versions du jeu où un « lancement_ok » a été reçu (vide au départ). */
  version_exe?: string[] | null;
  processus?: string | null;
  bits?: number | null;
  /** Un jeu émulé seulement, sinon `null`. */
  emule?: { emulateur: string | null; coeur: string | null; serial: string | null; region: string | null; extension_memoire: string | null } | null;
}

/** Contrat 1.68 : la relecture de la table par Firehouse (`securite`). */
export interface SecuriteTableCe {
  table_version: number | null;
  /** La version de Cheat Engine qui l'écrit (« 7.5 ») ; `null` : inconnue (avertissement `version`). */
  ce_min: string | null;
  /** Du script quelque part dans la table. */
  lua: boolean | null;
  /** Un script de table, exécuté à l'ouverture. */
  lua_global: boolean | null;
  /** Liste fermée : `executer_programme`, `fichiers`, `reseau`, `charger_code`, `dll`. */
  appels_sensibles: string[] | null;
  /** `sure` | `relue_admin` (`refusee` n'est jamais servie). */
  verdict: string | null;
  motif: string | null;
}

/** Contrat 1.68 : une entrée de la table, à plat. */
export interface EntreeTableCe {
  id: number;
  parent: number | null;
  /** `script` | `valeur` | `groupe`. */
  type: string;
  description: string;
  description_fr: string | null;
  touche: string | null;
  enfants: boolean;
  valeurs_proposees: { valeur: string; texte: string | null; texte_fr: string | null }[];
}

/** Contrat 1.68 : d'où vient la table. */
export interface SourceTableCe {
  sorte?: string;
  url_affichee?: string | null;
  auteur?: string | null;
  publie_le?: string | null;
}

/** Une entrée de `cheat_engine[]` : la forme du contrat 13 (un lien) ou celle du 1.68 (une table servie, relevé réel du
 * 08/12 : `src-tauri/fixtures/tables168/`). Rien n'est supposé : chaque champ peut manquer (`estTableServie`). */
export interface TableCeServie {
  // Contrat 13 (un lien).
  titre?: string;
  version_jeu?: string;
  page?: string;
  fichier?: string | null;
  // Contrat 1.68 (une table servie).
  cle?: string;
  revision?: number;
  nom?: string;
  nom_fichier?: string;
  taille?: number;
  sha256?: string;
  url?: string;
  cible?: CibleTableCe | null;
  securite?: SecuriteTableCe | null;
  /** La clé 1.67 du jeu PC ; `null` pour un jeu émulé. */
  anti_triche?: { etat: string; liste: string[]; texte: string | null } | null;
  /** `null`, ou un motif (`anti_triche`) : ni posée ni ouverte. */
  refus?: string | null;
  /** `sorte` en liste fermée : `anti_triche`, `version`, `lua`, `emulateur`. */
  avertissements?: { sorte: string; texte: string }[];
  source?: string | SourceTableCe | null;
  entrees?: EntreeTableCe[];
  retours?: { lancement_ok: number; lancement_plante: number } | null;
}

/** Une table posée par Frogtend dans le dossier des tables du jeu (`cheatengine_tables_posees`). */
export interface TablePoseeCe {
  cle: string;
  revision: number;
  /** Le nom du fichier posé (`<cle>-r<revision>-<nom_fichier>`). */
  nom: string;
  taille: number;
  /** La table peut lancer un script (noté à la pose : Firehouse, OU un script trouvé dans le fichier). */
  script: boolean;
  /** La version de Cheat Engine demandée, notée à la pose (`null` : inconnue). */
  ce_min: string | null;
  /** La taille puis l'empreinte du fichier sont encore celles notées à la pose. */
  intacte: boolean;
}

/** Les triches et mods d'un jeu (contrat 13). */
export interface TrichesJeu {
  codes: { cle: string; emulateur: string; format: string; titre: string; nb_codes?: number; source?: string; correspondance?: string; confiance?: number; nom_fichier?: string }[];
  /** Contrat 13 (lien) OU 1.68 (table servie : `nom`, `source` objet, `cible.plage`) — lu par `src/lib/mods/tableCe.ts`. */
  cheat_engine: TableCeServie[];
  /** Contrat 1.19 : fichiers, refus, liens cités (`src/lib/mods/mods.ts`). */
  mods: (ModJeu & { auteur?: string; version?: string; source?: string; maj_le?: string })[];
  maj_le: string | null;
  /** Ce que Firehouse ne sait pas encore fournir (par exemple les tables Cheat Engine). */
  note?: string | null;
  /** La page des mods du jeu (PCGamingWiki…). */
  page_mods?: string | null;
  /** Jeu en ligne et anti-triche d'après PCGamingWiki (relevé réel du 21/10, pas encore au contrat) : `null` = inconnu. */
  en_ligne?: { online: string | null; anticheat: string | null; anticheats?: string[]; source?: string; lu_le?: string } | null;
}

/** La fiche d'un jeu de boutique (lot D : boutique Steam en français, sinon GOG Galaxy). */
export interface FicheBoutique {
  source: 'steam' | 'galaxy';
  resume: string | null;
  en_anglais: boolean;
  genres: string[];
  developpeurs: string[];
  editeurs: string[];
  annee: number | null;
  sortie: string | null;
  fond: string | null;
  captures: [string, string][];
}

/** Ce que Frogtend mettrait à l'abri des parties d'un jeu Steam (`nuage_steam_apercu`). */
export interface ApercuNuage {
  fichiers: number;
  octets: number;
  introuvables: number;
  en_ligne_seulement: number;
  en_attente: number;
  modifies: number;
  hors_nuage: number;
  emplacements_illisibles: number;
  deja: boolean;
  gros: boolean;
}

/** Un emplacement de parties d'un jeu PC tel qu'il est sur CE PC (`parties_emplacements`, lot S1). */
export interface EmplacementVu {
  /** Son rang dans le cache du profil. */
  n: number;
  /** Le dossier résolu sur ce PC (à l'écran seulement) ; `null` : rien à montrer. */
  dossier: string | null;
  /** Seulement les fichiers de ce nom ou de ce motif. */
  filtre: string | null;
  nature: 'dossier' | 'fichier' | 'motif' | string;
  /** `firehouse` (PCGamingWiki), `moteur`, `manifeste`, `personne`. */
  origine: string;
  os: string;
  /** La source de Firehouse (contrat 1.48 : `ludusavi`, `pcgamingwiki`) ; `null` avant la 1.48. */
  source: string | null;
  /** Lot S6, origine `moteur` : le nom du moteur d'après les références de Firehouse (« Unity »). */
  moteur?: string | null;
  nuage_boutique: boolean;
  /** Frogtend sait lire ce chemin sur ce PC. */
  lisible: boolean;
  existe: boolean;
  fichiers: number;
  octets: number;
  /** Parmi `fichiers`, ceux qui sont seulement dans le nuage (OneDrive « en ligne seulement »), pas sur ce PC. */
  en_ligne: number;
  /** Trop de fichiers, de dossiers, ou trop profond pour un dossier de parties : pas comptés. */
  trop: boolean;
  /** Le dossier existe mais ne se lit pas : pas compté. */
  illisible: boolean;
}

/** « 📁 Où sont mes parties » d'un jeu PC (`parties_emplacements`, lot S1). */
export interface PartiesVues {
  firehouse: 'inconnu' | 'vide' | 'lu';
  lu_le: string | null;
  hors_ligne: boolean;
  motif: string | null;
  /** Le jeton de ce profil a été refusé : plus de demande pendant cette session. */
  jeton_refuse: boolean;
  moteur: { nom: string; preuve: string } | null;
  /** D'où Firehouse le tient et par quoi il a reconnu le jeu (contrat 1.48). */
  source: string | null;
  reconnu_par: string | null;
  /** Les systèmes dont Firehouse connaît des emplacements qui ne valent pas pour ce jeu (« Steam » pour un jeu Epic). */
  autres_systemes: string[];
  emplacements: EmplacementVu[];
}

/** Un emplacement de parties qui ne sera pas (ou n'a pas été) copié dans l'abri (lot S2) : son dossier sur ce PC, la
 * raison. */
export interface EchecAbriVu {
  dossier: string;
  raison: string;
}

/** Ce que « 🛟 Mettre mes parties à l'abri » copierait (`parties_abri_apercu`, lot S2), annoncé avant. */
export interface ApercuAbriParties {
  fichiers: number;
  octets: number;
  /** Les emplacements qui seront copiés. */
  emplacements: number;
  echecs: EchecAbriVu[];
  /** Fichiers OneDrive « en ligne seulement » : jamais lus pour l'annonce ; copiés seulement si la personne choisit
   * de les télécharger. */
  en_ligne_seulement: number;
  /** Leur taille : ce qu'il faudrait télécharger. */
  octets_en_ligne: number;
  /** Le dernier abri de ce profil contient déjà exactement ces fichiers (jamais quand il y en a en ligne). */
  deja: boolean;
  /** Plus de 2 Go sans les fichiers en ligne : la personne confirme. */
  gros: boolean;
  /** Plus de 2 Go AVEC les fichiers en ligne. */
  gros_avec_nuage: boolean;
  /** Le nom du profil qui sera propriétaire de l'abri (celui ouvert). */
  profil: string;
}

/** Ce que « 🛟 Mettre mes parties à l'abri » a fait (`parties_abriter`, lot S2). */
export interface AbriPartiesFait {
  /** La date de l'abri (secondes) ; `null` : rien de neuf, pas de copie. */
  date: string | null;
  fichiers: number;
  octets: number;
  emplacements: number;
  echecs: EchecAbriVu[];
  en_ligne_seulement: number;
  /** Fichiers téléchargés depuis OneDrive puis mis à l'abri. */
  telecharges: number;
  deja: boolean;
}

/** La progression d'un téléchargement depuis OneDrive pendant un abri (`parties-abri-progres`). */
export interface ProgresAbri {
  jeu: number;
  faits: number;
  total: number;
}

/** Un abri des parties d'un jeu (`parties_abris`, lot S2) : seulement ceux du profil ouvert, et les anciens sans
 * propriétaire connu. */
export interface AbriVu {
  /** Secondes depuis 1970. */
  date: string;
  fichiers: number;
  octets: number;
  /** `emplacements` (fait à la main), `nuage-steam` (parties d'un jeu Steam), `retrait` (avant un retrait). */
  sorte: string;
  /** Fait par ce profil ; `false` : un ancien abri, sans propriétaire connu. */
  a_moi: boolean;
  echecs: number;
  en_ligne_seulement: number;
  /** Fichiers d'un ancien abri Steam pris hors du nuage, dont le chemin d'origine n'a pas été gardé. */
  sans_origine: number;
  /** Lot S3 : ce qui a fait faire un abri de sorte `emplacements` (`main`, `apres_partie`, `avant_retrait`,
   * `avant_reinstallation`, `avant_mise_a_jour`, `avant_mod`, lot S7 : `rattrapage`) ; vide pour les autres sortes (et
   * absent avant le S3). */
  declencheur?: string;
  /** Lot S7 : un abri rattrapé qui attend « C'est toi qui as joué ? » (jamais envoyé avant). */
  a_confirmer?: boolean;
  /** Lot S7 : la personne a dit « Non » : gardé sur ce PC, jamais envoyé. */
  pas_a_moi?: boolean;
}

/** Lot S7 : un tour de RATTRAPAGE des parties jouées hors de Frogtend, à l'ouverture du profil (événement
 * `parties-rattrapage`) : des numéros de jeux, jamais un titre ni un chemin. */
export interface BilanRattrapage {
  profil: string;
  /** Les jeux dont un abri a été écrit pendant ce tour. */
  rattrapes: number[];
  /** Tous les jeux de ce profil dont un abri rattrapé attend « C'est toi qui as joué ? ». */
  a_confirmer: number[];
}

/** Ce qu'a fait un abri AUTOMATIQUE des parties d'un jeu PC (lot S3, événement `parties-abri-auto`) : des numéros et
 * des nombres, jamais un titre ni un chemin. */
export interface BilanAbriAuto {
  jeu: number;
  /** L'identifiant du profil propriétaire (celui qui jouait) : l'interface l'ignore si ce n'est plus le sien. */
  profil: string;
  declencheur: string;
  etat: 'en_cours' | 'fait' | 'rien_de_neuf' | 'aucun' | 'inconnu' | 'en_ligne' | 'trop_gros' | 'echec' | 'attente_depassee';
  fichiers: number;
  octets: number;
  en_ligne: number;
  octets_en_ligne: number;
  echecs: number;
  /** Pourquoi, pour un échec (sans chemin ni titre). */
  motif: string | null;
}

/** Ce que rend `cheatengine_lancer` : branché (accusé du canal reçu : le jeu ouvert et la table chargée), ouvert mais
 * PAS branché (fichier de lancement pas lu à temps), ouvert sans accusé du canal (lot 0.261.0), ou ouvert sans jeu. */
export type IssueCheatEngine = 'branche' | 'pas_branche' | 'ouvert';

/** Lot 0.261.0 : une entrée de la table ouverte, relue dans Cheat Engine (`table_ce_etat`). */
export interface EntreeCeVue {
  id: number;
  parent: number | null;
  sorte: 'script' | 'valeur' | 'groupe';
  /** Activée (script) ou figée (valeur), relu dans Cheat Engine. */
  actif: boolean;
  /** Une valeur qui se règle à la manette (un nombre, d'après le type lu dans Cheat Engine). */
  numerique: boolean;
  valeur: string | null;
  /** Lot 0.261.1 : la valeur ne se lit pas (« ?? » dans Cheat Engine) — dit par le cœur, jamais deviné ici. */
  illisible: boolean;
  /** Le nom français noté pour cette version de la table si l'entrée concorde, sinon celui de Cheat Engine. */
  nom: string;
  traduit: boolean;
  /** Le nombre d'entrées juste sous elle. */
  enfants: number;
}

/** Lot 0.261.0 : la table ouverte pour la partie en cours, vue par le menu en jeu. */
export interface TableCeVue {
  /** `aucune` (aucune table ouverte), `prepare` (Cheat Engine démarre : relire bientôt), `sans_canal` (ses triches ne
   * se règlent pas d'ici : `message`), `coupe` (le lien s'est coupé, Cheat Engine vit encore : le fermer, puis rouvrir),
   * `ferme` (Cheat Engine fermé : `message`), `pret`. */
  etat: 'aucune' | 'prepare' | 'sans_canal' | 'coupe' | 'ferme' | 'pret';
  message: string | null;
  /** Au moins une triche montrée porte son nom français (de CETTE version de la table). */
  noms_fr: boolean;
  /** Les noms français sont cherchés chez Firehouse (vrai tant que la recherche n'a pas fini) : relire. */
  noms_en_recherche: boolean;
  tronquee: boolean;
  entrees: EntreeCeVue[];
  /** Lot 0.261.1 : un Cheat Engine lancé par Frogtend vit pour cette partie (sinon : « Ouvrir Cheat Engine seul »). */
  ce_ouvert: boolean;
  /** Lot 0.261.1 : le bilan de la partie — les ID refusés par Cheat Engine, ce qui a été essayé, ce qui a échoué. */
  refusees: number[];
  essais: number;
  echecs: number;
  /** Beaucoup d'échecs : « ⚠ Ces triches semblent faites pour une autre version du jeu… » en tête de l'écran. */
  autre_version: boolean;
  /** Lot 0.261.1 : les valeurs « ?? » confirmées illisibles (60 s de jeu avec leurs parents allumés) ; les autres « ?? »
   * sont « pas encore lisibles ». */
  illisibles_confirmees: number[];
}

/** Lot 0.261.0 : ce que devient une activation (état RELU dans Cheat Engine). */
export interface ActivationCe {
  actif: boolean;
  /** Un script encore en route : relire la liste. */
  en_cours: boolean;
  /** Les scripts parents allumés d'abord (ID). */
  allumes: number[];
  /** L'échec en mots simples, sinon `null`. */
  echec: string | null;
  /** La phrase à dire au lieu du message d'échec habituel (un parent qui démarre encore). */
  conseil: string | null;
  /** Les AUTRES triches allumées avec ses parents (moActivateChildrenAsWell). */
  autres: number;
  /** Lot 0.261.1 : le script parent qui ne s'est pas allumé (nommé à l'écran). */
  parent_echoue: number | null;
}

/** Le risque de brancher Cheat Engine sur un jeu (`cheatengine_risque`). */
export interface RisqueTriche {
  anti_triche: string | null;
  en_ligne: string | null;
  inconnu: boolean;
  /** Contrat 1.67 : la phrase d'un jeu à anti-triche, toujours remplie quand `anti_triche` est connu. Mods : celle de
   * Firehouse, sinon celle du cœur — dite dans l'accord de pose et en tête de la page Mods (Seb, 08/12). Cheat Engine
   * (Seb, 09/12) : toujours la sienne (« la triche est à réserver au jeu hors ligne »), dite dans la question. */
  anti_triche_texte?: string | null;
  /** Contrat 1.67 (mods seulement) : un refus du cœur, dit tel quel AVANT la pose (celle-ci le dirait de toute façon). */
  refus?: string | null;
}

export interface EmplacementPropose {
  chemin: string;
  /** `null` : dossier introuvable. */
  libre: number | null;
  assez: boolean;
}

/** Ce que la file de téléchargements envoie à l'interface. */
export type EvenementTelechargement =
  | { sorte: 'progres'; jeu: number; recus: number; total: number; debit: number; fichier: string }
  | { sorte: 'etat'; jeu: number; etat: EtatJeuPc; message: string | null }
  /** Une version AJOUTÉE à un jeu du PC (la ligne du jeu, elle, ne change pas : il reste jouable). */
  | { sorte: 'version'; jeu: number; version: number; etat: EtatJeuPc; message: string | null }
  | { sorte: 'progres_version'; jeu: number; version: number; recus: number; total: number; debit: number };

export interface Filtre {
  plateforme?: string | null;
  texte?: string | null;
  genre?: string | null;
  tri?: 'titre' | 'annee' | 'annee_desc';
  /** Vrai : seulement les jeux du PC (« Ma ludothèque ») ; faux : tout le catalogue Firehouse. */
  ludotheque?: boolean;
  limite?: number;
  decalage?: number;
  /** Une boutique (`steam`, `gog`, `epic`…, ou `firehouse`). */
  boutique?: string | null;
  /** Installé sur ce PC (vrai) ou pas (faux). */
  installe?: boolean | null;
}

export interface FichierVersion {
  nom: string;
  taille: number;
}

export interface Version {
  telechargement_id: number;
  nom: string;
  qualite: string;
  type_source?: string;
  range_le?: string;
  fichiers: FichierVersion[];
  notes?: string;
  notes_origine?: string;
  notes_a_traduire?: boolean;
}

export interface Annexe {
  i: number;
  cle: string;
  type: string;
  titre: string;
  taille: number;
  texte: boolean;
}

/** Un document lisible d'une annexe-fichier (son archive décompressée à côté d'elle) : un PDF ou un texte. */
export interface DocumentAnnexe {
  /** Son numéro dans la liste de l'annexe : c'est lui qu'on redemande, jamais un chemin. */
  n: number;
  nom: string;
  titre: string;
  sorte: 'pdf' | 'texte';
  taille: number;
  pages: number | null;
}

/** Un document d'un jeu (contrat 1.7) : livret (PDF), musique (MP3), vidéos (MP4). */
export interface DocumentJeu {
  id: number;
  type: 'livret' | 'musique' | 'video' | 'video_theme';
  langue: string;
  format: string;
  taille: number;
  pages: number | null;
  duree_s: number | null;
  /** Déjà sur le PC : rien à télécharger au clic. */
  garde?: boolean;
}

export interface Fiche {
  id: number;
  titre: string;
  titre_en?: string;
  annee?: number | null;
  statut?: string;
  resume?: string;
  genres?: string[];
  plateforme?: string;
  /** Contrat 1.27 : le nom court de la plateforme — affichage seulement (`plateforme` reste la clé). */
  plateforme_affichee?: string;
  developpeur?: string | null;
  editeur?: string | null;
  joueurs?: string | null;
  cooperatif?: boolean;
  launchbox_id?: number;
  versions?: Version[];
  annexes?: Annexe[];
  /** Contrat 1.15 : date de sortie, type, classement d'âge, note… (au détail seulement). */
  infos?: InfosJeu | null;
  /** Contrat 1.69 : voir `JeuResume.origine`. */
  origine?: Origine | string | null;
  /** Contrat 1.69 : les lignes de la bibliothèque de CE profil pour ce jeu. */
  boutiques?: LigneBoutique[] | null;
  /** Contrat 1.69 : qui possède le jeu dans une boutique (noms seulement pour un admin, ou `moi`). */
  possesseurs?: Possesseur[] | null;
}

export interface BilanSynchro {
  jeux: number;
  plateformes: number;
  pages: number;
  simule: boolean;
  /** `complete` (tout relu) ou `increment` (seulement ce qui a changé). */
  mode: 'complete' | 'increment';
  recus: number;
  retires: number;
  /** Jeux du PC rattachés à leur nouvelle fiche pendant cette synchronisation (contrat 1.14) : [ancien, nouveau]. */
  rattaches?: [number, number][];
  /** La lecture s'est arrêtée au plafond de pages (catalogue peut-être incomplet : aucun ménage). */
  tronque?: boolean;
  /** Le ménage des caches d'images (lot Médias M4). */
  menage?: { elements: number; octets: number };
}

/** Qui porte un jeton, d'après Firehouse (`/moi`). */
export interface Compte {
  ok?: boolean;
  username?: string;
  nom?: string;
  grade?: string;
  via?: string;
  api?: { version?: string; firehouse?: string };
}

/** « Seb (admin) ». */
export const libelleCompte = (c: Compte | null | undefined) =>
  c ? `${c.nom || c.username || '?'}${c.grade ? ` (${c.grade})` : ''}` : '';

/** Une erreur renvoyée par le cœur : une sorte, et un motif déjà rédigé pour une personne non experte. */
export interface ErreurCoeur {
  sorte:
    | 'jeton_refuse'
    | 'introuvable'
    | 'conflit'
    | 'refus'
    | 'plage'
    | 'serveur'
    | 'reseau'
    /** Lot CL : Firehouse a répondu, mais sa réponse ne sert pas (illisible) ou dit un refus que Frogtend ne rejoue pas
     * seul (Nexus coupé, clé refusée) : jamais « hors ligne » (listes de mods PC seulement). */
    | 'inutilisable'
    | 'coffre'
    | 'pin'
    | 'profil'
    | 'reglage'
    | 'version'
    | 'disque'
    | 'fusionne'
    /** Une opération d'une session remplacée (profil ou jeton changé pendant qu'elle tournait) : rien à montrer. */
    | 'perimee'
    /** Refusé avant d'agir : le motif s'explique dans une fenêtre (image Xbox que xemu ne lit pas…). */
    | 'prevenir'
    /** Une carte e-Reader dont la cartouche (`cartouche`) n'est pas sur ce PC : proposer de l'y mettre. */
    | 'cartouche_absente'
    /** Lot S3 : les parties n'ont pas pu être mises à l'abri AVANT l'opération (qui ne s'est pas faite). */
    | 'abri_impossible'
    /** Lot S4 : l'espace de la personne chez Firehouse est plein (507, ou place vérifiée avant d'envoyer). */
    | 'plein';
  motif: string;
  /** Pour `plein` : ce qui manque (octets), quand c'est connu. */
  manque_octets?: number;
  /** Pour `fusionne` (contrat 1.14) : la fiche où celle-ci a été réunie. */
  nouveau?: number;
  /** Pour `cartouche_absente` : la fiche de la cartouche e-Reader qui lit la carte. */
  cartouche?: number;
  /** Pour `abri_impossible` : `onedrive`, `trop_gros`, `inconnu` (Frogtend ne sait pas encore où sont les parties) ou
   * `echec` ; `en_cours` (incident du 06/12) : la copie continue, « ⏳ Attendre encore ». */
  cause?: 'onedrive' | 'trop_gros' | 'inconnu' | 'echec' | 'en_cours';
  /** Pour `abri_impossible` : l'opération arrêtée (`avant_retrait`, `avant_reinstallation`, `avant_mise_a_jour`,
   * `avant_mod`). */
  operation?: string;
  fichiers_en_ligne?: number;
  octets_en_ligne?: number;
  octets?: number;
}

export function estErreurCoeur(e: unknown): e is ErreurCoeur {
  return typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e;
}

function appeler<T>(commande: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    return Promise.reject({ sorte: 'serveur', motif: 'Cette fonction n’existe que dans l’application Frogtend.' });
  }
  return invoke<T>(commande, args);
}

/** Un jeu de la base LaunchBox de Firehouse (`/recherche`, relevé le 30/09). */
export interface ResultatRecherche {
  launchbox_id: number;
  titre: string;
  titre_fr: string;
  plateforme: string;
  annee: number | null;
  genres: string[];
  developpeur: string;
  jaquette: string;
  /** Déjà connu de Firehouse : possédé, ou en cours de recherche. Contrat 1.69 : `origine` (`boutique` = possédé dans
   * une boutique seulement, toujours demandable) ; `null` pour un jeu sans fiche. */
  deja: { id: number; statut: string; origine?: Origine | string | null } | null;
}

/** Un jeu possédé dans une boutique (lot 9). */
export interface JeuBoutique {
  id: string;
  nom: string;
  minutes: number;
  derniere: number;
  installe: boolean;
  /** La boutique d'origine pour les jeux venus de GOG Galaxy (« gog », « epic »…). */
  plateforme?: string;
  /** La jaquette (adresse publique), quand la source la donne. */
  image?: string | null;
  /** Le dossier d'installation sur ce PC (le jeu est alors un jeu du PC : lancé et suivi par Frogtend). */
  dossier?: string | null;
}

/** Le bilan d'un passage sur GOG. */
export interface Recolte {
  etat: 'faite' | 'connexion' | 'aucun' | 'pas_abonne' | 'erreur';
  obtenus: string[];
  deja: number;
  a_finir: number;
  motif?: string | null;
}

/** Une offre d'Amazon Prime lue sur Luna (lot LU1). */
export interface OffreLuna {
  titre: string;
  /** La vignette (adresse m.media-amazon.com de forme stricte), ou rien. */
  image: string | null;
  boutique: 'amazon' | 'epic' | 'gog' | 'legacy' | 'luna' | 'inconnue';
  etat: 'a_recuperer' | 'recupere' | 'jouer' | 'inconnu';
  /** La fiche de l'offre sur Luna, ou rien. */
  lien: string | null;
  /** AAAA-MM-JJ, si la carte la montre. */
  date_limite: string | null;
  /** Lot LU2a : la boutique SUPPOSÉE d'après l'adresse de l'offre (un indice, jamais une preuve). */
  boutique_supposee?: 'amazon' | 'epic' | 'gog' | 'legacy' | null;
  /** Lot LU2a : la boutique CONFIRMÉE sur la fiche de l'offre (au moment de la récupérer). */
  boutique_confirmee?: 'amazon' | 'epic' | 'gog' | 'legacy' | null;
  /** Lot LU2a : la fiche a dit « compte Epic pas relié » (le jeu se récupère sur Epic). */
  epic_non_relie?: boolean;
}

/** Lot LU2a : le résultat d'une récupération d'offre Luna. */
export type ResultatLuna =
  | 'recupere'
  | 'deja_recupere'
  | 'epic_non_relie'
  | 'autre_boutique'
  | 'expiree'
  | 'deconnecte'
  | 'page_changee'
  | 'etape_inconnue'
  | 'delai'
  | 'annule'
  | 'hors_ligne';

/** Lot LU2a : ce qu'une récupération a donné. */
export interface RecuperationLuna {
  resultat: ResultatLuna;
  /** La boutique confirmée par la fiche, si elle a été lue. */
  boutique: 'amazon' | 'epic' | 'gog' | 'legacy' | null;
  /** Le nombre de clics faits sur « Obtenir le jeu » (0 ou 1) : après un clic, l'interface ne dit jamais « rien n'a été fait ». */
  clics: number;
  /** La liste gardée du profil, mise à jour pour cette offre (ou telle quelle). */
  liste: ListeLuna | null;
}

/** Lot LU2b-2 : l'étape d'un passage de « Tout prendre » notée au journal (liste fermée, la même que le cœur :
 * `luna_action::ETAPES_LOT_LUNA`, comparée par un test Rust). */
export type EtapeLotLuna = 'debut' | 'termine' | 'arret-demande' | 'arret-signal' | 'arret-profil' | 'arret-occupe';

/** Lot LU2b-2 : les compteurs d'un passage de « Tout prendre » pour le journal (des nombres seulement ; les mêmes clés
 * que `luna_action::CompteursLotLuna`, comparées par un test Rust). */
export interface CompteursLotLuna {
  offres: number;
  amazon: number;
  epic: number;
  recuperees: number;
  envoyees_epic: number;
  deja: number;
  a_verifier: number;
  epic_a_relier: number;
  a_la_main: number;
  echecs: number;
  non_tentees: number;
}

/** La dernière liste des offres lue pour le profil ouvert (gardée sous son dossier). */
export interface ListeLuna {
  /** Secondes depuis 1970. */
  lu_le: number;
  /** Abonné à Prime : vrai, faux, ou `null` si la page ne permettait pas de le dire. */
  prime: boolean | null;
  offres: OffreLuna[];
}

/** Le résultat d'une lecture des offres sur Luna. */
export interface LectureLuna {
  /** `connexion_ouverte` : la fenêtre de connexion à Amazon est encore ouverte, rien n'est lu. */
  etat: 'lue' | 'pas_prime' | 'deconnecte' | 'page_changee' | 'hors_ligne' | 'delai' | 'connexion_ouverte';
  /** La page a montré le repère d'un compte connecté (jamais deviné : faux quand on ne sait pas). */
  connecte: boolean;
  /** La liste gardée : la nouvelle si la lecture a réussi, sinon la dernière (ou rien). */
  liste: ListeLuna | null;
}

/** Le bilan d'un passage sur les jeux PS Plus du mois. */
export type RecoltePsPlus =
  | { etat: 'faite'; ajoutes: number; deja: number; vus: number }
  | { etat: 'connexion' }
  | { etat: 'erreur'; motif: string }
  /** 0.286.0 : la liste de Firehouse n'a aucun jeu du mois à ajouter (aucune page ouverte). */
  | { etat: 'aucun' };

/** Un jeu offert en ce moment (lot 9 ; Epic, d'après la liste de Firehouse depuis 0.286.0). */
export interface JeuOffert {
  boutique: string;
  titre: string;
  slug: string;
  fin: string;
  image: string | null;
  /** 0.286.0 : la clé de la jaquette servie par Firehouse (`adresseJaquetteOffre`). */
  jaquette?: string | null;
  obtenu: boolean;
}

/** 0.286.0 (contrat 1.81) : une offre de la liste de Firehouse, revalidée par le cœur. */
export interface OffreGratuite {
  boutique: 'epic' | 'gog' | 'psplus' | 'prime';
  titre: string;
  ids: { epic_slug: string | null; epic_namespace: string | null; gog_slug: string | null; ps_concept_id: string | null };
  url: string | null;
  debut: string | null;
  fin: string | null;
  fin_approx: boolean;
  /** La clé de la jaquette (24 hexadécimaux). */
  jaquette: string | null;
  type: 'jeu' | 'dlc' | 'mystere';
  recuperation: 'compte' | 'luna' | 'code' | null;
  boutique_cible: string | null;
  abonnement: string | null;
  plateformes: string[];
  a_venir: boolean;
  coffre: boolean;
}

/** 0.286.0 : la liste gardée pour le profil ; `echec` : la dernière lecture a échoué (« liste du <date> »). */
export interface OffresVues {
  offres: OffreGratuite[];
  releve_le: string | null;
  /** Secondes depuis 1970. */
  recue_le: number;
  echec: boolean;
  sources: Record<string, { ok: boolean; erreur: string | null; releve_le: string | null }>;
}

/** Lot LU2b-1 : la vérification du compte Epic du profil. `connecte` : vrai, faux, null si pas sûr ; `retenue` (connecté
 * seulement) : la connexion a « Se souvenir de moi » (vrai), ne dure que quelques heures (faux), ou illisible (null). */
export type VerificationEpic = { connecte: boolean | null; retenue: boolean | null; confirmable: boolean };

/** Le compte Steam du profil (jamais la clé : seulement si elle est enregistrée). */
export interface EtatSteam {
  compte: string | null;
  cle_enregistree: boolean;
  nb_jeux: number;
  maj_le: string | null;
  steam_installe: boolean;
  /** Connecté par la page officielle de Steam (lot C1) : son steamid est connu. */
  connecte: boolean;
  /** La clé d'API rangée est celle d'un AUTRE compte que celui connecté (l'import par la clé est refusé). */
  cle_autre_compte: boolean;
}

/** Ce que « Oublier ma connexion Steam » a fait (lot C3) : le compte est toujours oublié ; la déconnexion de Steam
 * dans le navigateur du profil n'est vraie que prouvée par le cœur. */
export interface OubliSteam {
  navigateur_deconnecte: boolean;
}

/** Ce qu'un import Steam par la connexion a donné (lot C2) ; le jeton d'accès ne quitte jamais le cœur. */
export interface ImportSteam {
  /** La connexion à Steam ne vaut plus : « reconnecte-toi » (les jeux déjà importés restent). */
  reconnecter: boolean;
  total: number;
  /** Les cartes nouvelles dans la ludothèque, et combien sont installées. */
  nouveaux: number;
  nouveaux_installes: number;
}

/** Ce qu'une lecture des jeux du compte GOG a donné (lot C4a) : la même forme que Steam ; rien du compte ne quitte le
 * cœur (ni numéro, ni nom, ni cookie). */
export interface ImportGog extends ImportSteam {
  /** GOG Galaxy est installé sur ce PC (sans lui, « ⬇ Installer » ne peut rien pour l'instant). */
  galaxy: boolean;
  /** Lot C5 : la bibliothèque de GOG Galaxy a été lue en entier (sinon : liste partielle, nouvel essai plus tard). */
  bibliotheque_galaxy?: boolean;
  /** Lot C4b : ce que la lecture a donné pour chaque compte AJOUTÉ (le compte du navigateur : les champs ci-dessus). */
  comptes?: ResultatCompteGog[];
  /** Lot C4b : la lecture du compte du navigateur a échoué (message), alors que des comptes ajoutés ont été lus. */
  erreur?: string | null;
  /** Lot C4b : combien de comptes ont été lus (0 : rien n'a été lu). */
  lus?: number;
  /** Lot C4c-3 : la personne a arrêté la lecture ; ce qui a été lu est rangé, la suite à la prochaine mise à jour. */
  annule?: boolean;
}

/** Ce que la lecture d'un compte GOG ajouté a donné (lot C4b). */
export interface ResultatCompteGog {
  cle: string;
  /** Le pseudo GOG (vide : « Compte GOG n »). */
  nom: string;
  /** Le n de « Compte GOG n », rangé. */
  numero?: number;
  /** Sa connexion est perdue : « ➕ Ajouter un compte GOG » le reconnecte. */
  reconnecter: boolean;
  /** Sa bibliothèque n'a pas pu être lue pour l'instant (ses jeux restent). */
  partiel: boolean;
}

/** Un compte GOG du profil (lot C4b) : jamais son numéro à l'écran (le pseudo, sinon « Compte GOG n »). */
export interface CompteGogEtat {
  cle: string;
  nom: string;
  /** Le compte de la session gog.com de Frogtend (celui du jeu offert). */
  profil: boolean;
  /** Le n de « Compte GOG n », rangé. */
  numero?: number;
  nb_jeux: number;
  maj_le: string | null;
  /** Un compte ajouté dont la connexion est perdue. */
  reconnecter: boolean;
}

/** Ce que Frogtend sait des comptes GOG du profil (lots C4a, C4b). */
export interface EtatGog {
  /** Le compte du navigateur du profil a déjà été lu. */
  connu: boolean;
  /** Les jeux de tous les comptes réunis (une carte par jeu). */
  nb_jeux: number;
  maj_le: string | null;
  /** Lot C4b : tous les comptes, celui du navigateur d'abord. */
  comptes?: CompteGogEtat[];
  /** Lot C4b : GOG Galaxy est ouvert sur un autre compte que ceux de Frogtend (seulement si c'est sûr). */
  galaxy_autre_compte?: boolean;
  /** Lot C4b : le compte du navigateur a été oublié (sa session n'est plus relue avant « 🔑 Se connecter à GOG »). */
  navigateur_oublie?: boolean;
}

/** Ce que « ➕ Ajouter un compte GOG » a donné (lot C4b) ; `fait` faux : fenêtre fermée sans connexion. */
export interface AjoutGog {
  fait: boolean;
  cle: string;
  nom: string;
  numero: number;
  /** C'est le seul compte GOG du profil. */
  premier: boolean;
  reconnexion: boolean;
  jeux: number;
  partiel: boolean;
  nouveaux: number;
  nouveaux_installes: number;
  galaxy: boolean;
  /** Lot C4c-3 : « Annuler » : pendant la connexion (`fait` faux, rien n'a changé), ou pendant la lecture (`fait` vrai :
   * le compte est gardé avec ses jeux déjà lus). */
  annule?: boolean;
}

/** Ce que « Oublier ce compte » GOG a fait (lot C4b). */
export interface OubliGog {
  /** C'était le compte du navigateur du profil. */
  profil: boolean;
  /** Sa connexion a bien quitté le coffre de Windows. */
  secret_oublie: boolean;
  /** Compte du navigateur : déconnexion de GOG dans Frogtend PROUVÉE. */
  navigateur_deconnecte: boolean;
}

/** Une boutique telle que ce PC la voit (import automatique, lot A). */
/** Une installation faite par Epic ou Steam, suivie par Frogtend (Seb, 05/12). */
export interface InstallationBoutique {
  boutique: 'epic' | 'steam';
  /** La clé sans préfixe (AppName Epic, appid Steam). */
  cle: string;
  titre: string;
  fait: number;
  total: number;
  /** Plafonné à 99 tant que ce n'est pas fini. */
  pourcent: number;
  /** Epic : taille du dossier / taille finale. Steam : morceaux reçus / leur total (estimation), ou son acf. */
  estimation: boolean;
  /** Aucune croissance depuis une minute. */
  arret: boolean;
  /** Le lanceur travaille, mais aucun pourcentage n'est sûr (Steam sans total de morceaux) : pas de barre. */
  sans_pourcentage: boolean;
  /** Cliquée, mais le lanceur n'a encore rien commencé de visible (sa fenêtre attend la personne). */
  attente: boolean;
}

/** L'événement `installations-boutiques` : les installations montrées, et celles qui viennent de finir. */
export interface EtatInstallationsBoutiques {
  en_cours: InstallationBoutique[];
  finies: { boutique: string; cle: string; titre: string }[];
}

export interface EtatBoutiquePc {
  boutique: string;
  nom: string;
  /** Le lanceur est là (Jouer, Installer). */
  lanceur: boolean;
  /** Ses jeux installés ont pu être lus. */
  lu: boolean;
  installes: number;
  /** Ses jeux POSSÉDÉS, installés compris (lot B : Epic, Ubisoft) ; `null` : pas lus pour cette boutique. */
  possedes?: number | null;
}

/** La relecture des boutiques de ce PC à l'ouverture d'un profil : (boutique, nombre de jeux NOUVEAUX, dont
 * installés). */
export interface ReleveBoutiques {
  boutiques: EtatBoutiquePc[];
  nouveaux: [string, number, number][];
}

/** Ce que montre le menu en jeu. */
export interface EtatMenuJeu {
  /** Les réglages changés en jeu qui ne valent qu'au prochain lancement (vide : rien à relancer). */
  a_relancer: string[];
  /** « Relancer » possible (un émulateur, jamais un jeu PC). */
  relancer_possible: boolean;
  /** « Sauver puis relancer » : seulement si la sauvegarde rapide est vérifiée avant de quitter. */
  sauver_avant: boolean;
  jeu: number;
  titre: string;
  plateforme: string;
  emulateur: string | null;
  /** `reset`, `disque`, `sauver`, `charger` : ce que l'émulateur sait faire depuis le menu. */
  actions: string[];
  /** Le jeu se met-il en pause quand le menu s'ouvre ? */
  en_pause: boolean;
  /** Ouvert en Taodbox (télé) : le menu est à l'échelle ×2. */
  taodbox: boolean;
  /** La fiche Firehouse du jeu pour ce profil (un import relié : celle de Firehouse), pour son fond. */
  fiche: number | null;
  /** L'emplacement de sauvegarde rapide choisi (RetroArch, MAME) ; `null` : celui de l'émulateur. */
  emplacement: number | null;
  /** Les triches du jeu activables depuis le menu (RetroArch hors mode hardcore) ; `[]` : aucune posée ; `null` :
   * pas de triches depuis le menu. */
  triches: { titre: string; active: boolean }[] | null;
  /** Les triches changent tout de suite (RetroArch) ; sinon (BigPEmu) le choix vaut au prochain lancement. */
  triches_en_direct: boolean;
  /** La partie du jeu est déjà à l'abri pour cette partie (la mise en garde a été lue). */
  abri_triches: boolean;
  /** RPCS3 a refusé une sauvegarde rapide faute de son « mode compatible ». */
  refus_etat: boolean;
  /** L'échec d'un raccourci de sauvegarde rapide (menu fermé), dit une fois à l'ouverture. */
  message: string | null;
  /** Les effets d'image (`null` : pas d'écran) : RetroArch les change tout de suite (`en_direct`) ; BigPEmu au
   * prochain lancement. */
  effets: { presents: string[]; actuel: string | null; de_la_personne: boolean; en_direct: boolean } | null;
  /** Les images par seconde : affichées (`null` : inconnu) ; la bascule se voit-elle tout de suite (sinon : à la
   * prochaine partie). `null` : pas d'entrée. */
  fps: { affiche: boolean | null; en_direct: boolean } | null;
  /** M5a : les touches du trainer, seulement quand un trainer tourne pour cette partie (la page « 🎯 Trainer ») ; `[]` :
   * il tourne sans touches servies ; `null` (ou absent) : pas de trainer. */
  trainer?: ToucheTrainer[] | null;
}

/** Un réglage de manette de référence (livré avec Frogtend, ou repris sur ce PC). */
export interface ReferenceManette {
  emulateur: string;
  /** `Wiimote`, `GCPad` (Dolphin) ou `Pad` (DuckStation, PCSX2). */
  genre: string;
  nom: string;
  livree: boolean;
}

/** Peut-on figer un jeu pendant le menu ? (`aucun` : oui ; un anti-triche, ou `inconnu` — trop de fichiers pour le savoir — : non.) */
export type VerificationFiger = { sorte: 'aucun' } | { sorte: 'anti_triche'; nom: string } | { sorte: 'inconnu' };

/** ZR1-d/e : une option de lancement d'un jeu PC (rangée pour le PC ; `auteur` : le prénom, `null` pour Frogtend ou un
 * profil qui n'est plus sur ce PC). `valide` faux : elle n'est pas sûre et sera ignorée au lancement. */
export interface OptionLancement {
  valeur: string;
  origine: 'personne' | 'frogtend';
  auteur: string | null;
  de_moi: boolean;
  /** Secondes depuis 1970. */
  date: string;
  valide: boolean;
  /** ZR1-f1 : une option de Frogtend proposée par Firehouse (posée après le oui de la personne). */
  proposee_par_firehouse?: boolean;
}

/** ZR1-f1 : l'état d'une option proposée par Firehouse, sur ce PC (`options_lancement::EtatProposition`). */
export type EtatProposition = 'a_proposer' | 'posee' | 'refusee' | 'pas_pour_ta_copie' | 'pas_pour_ta_version';

/** ZR1-f1 : une option de lancement servie par Firehouse (contrat 1.74), relue par le cœur (règle stricte 1.62), et
 * son état. Les textes viennent du `/triche` du profil ouvert (jamais du fichier du PC). */
export interface PropositionLancement {
  argument: string;
  titre_fr: string;
  pourquoi_fr: string;
  effets_fr: string[];
  conseille: boolean;
  boutiques: string[];
  version_jeu_min: string | null;
  version_jeu_max: string | null;
  source_nom: string | null;
  source_url: string | null;
  revision: number;
  etat: EtatProposition;
  /** `pas_pour_ta_copie` : le nom de la copie (« Epic Games ») ; `pas_pour_ta_version` : la version (« 1.2 »,
   * « inconnue »). */
  motif: string | null;
  /** `posee` : la date de la pose (secondes depuis 1970). */
  posee_le: string | null;
}

/** ZR1-f1 : les propositions de Firehouse pour un jeu (`phrase` : la copie ne reçoit aucune option, et pourquoi). */
export interface PropositionsLancement {
  propositions: PropositionLancement[];
  phrase: string | null;
  version: string | null;
}

/** ZR2 (contrat 1.76) : l'état d'un réglage conseillé par Firehouse, sur ce PC (`reglages_conseilles::EtatReglage`, test
 * croisé côté cœur : l'ordre et les noms doivent rester ceux-ci). */
export type EtatReglage = 'a_proposer' | 'posee' | 'refusee' | 'pas_pour_ta_copie' | 'pas_pour_ta_version' | 'dossier_absent' | 'deja_ainsi' | 'change_depuis' | 'pas_encore_gere' | 'impossible';

/** ZR2 : une ligne d'un réglage, telle que le détail de l'accord la montre (jamais un chemin `C:\`). */
export interface LigneReglage {
  /** Le nom du fichier (« Skyrim.ini »). */
  fichier: string;
  /** Où il est, en mots (« Mes documents ▸ My Games ▸ Skyrim Special Edition EPIC »). */
  lieu: string;
  section: string | null;
  cle: string;
  valeur: string;
  /** La valeur aujourd'hui (`null` : ligne ou fichier absent). */
  actuelle: string | null;
  fichier_present: boolean;
  dossier_present: boolean;
  /** Dans « Mes documents » : vaut pour tout ce compte Windows. */
  documents: boolean;
  /** Le fichier ne peut pas être changé (lecture seule, illisible…) : pourquoi. */
  probleme: string | null;
}

/** ZR2 : un réglage conseillé par Firehouse et son état. */
export interface PropositionReglage {
  cle_reglage: string;
  titre_fr: string;
  pourquoi_fr: string;
  effets_fr: string[];
  conseille: boolean;
  verifie_sur: string | null;
  source_nom: string | null;
  revision: number;
  etat: EtatReglage;
  motif: string | null;
  lignes: LigneReglage[];
  posee_le: string | null;
  /** Posé : le prénom de qui l'a posé (`null` : un profil qui n'est plus sur ce PC). */
  auteur: string | null;
  de_moi: boolean;
  /** Posé, mais Firehouse ne le sert pas (plus conseillé, ou injoignable) : listé pour pouvoir le remettre comme avant. */
  plus_servi: boolean;
  /** Posé, et Firehouse en sert une version plus récente : « remets-le comme avant puis réapplique-le ». */
  mise_a_jour: boolean;
}

/** ZR2 : ce qu'une pose ou un retrait a fait. */
export interface BilanReglages {
  posees: number;
  refusees: number;
  ecartees: number;
  remises: number;
  laissees: number;
  /** Pose : cochés que Firehouse a changés depuis l'accord (écartés, à relire). */
  changees: number;
  /** Pose : cochés qui n'ont pas pu être appliqués (les autres l'ont été). */
  impossibles: number;
  /** Retrait : lignes gardées parce qu'un mod installé en a besoin. */
  gardees_mod: number;
}

/** ZR2 : les réglages conseillés d'un jeu (`anti_triche` : la phrase à dire dans l'accord ; `abime` : le fichier des
 * réglages posés est abîmé, rien n'est posé ni retiré). */
export interface ReglagesConseilles {
  propositions: PropositionReglage[];
  anti_triche: string | null;
  abime: boolean;
  bilan: BilanReglages | null;
  /** Firehouse n'a pas répondu : seuls les réglages appliqués sont listés. */
  injoignable: boolean;
  /** Firehouse a refusé le jeton de ce profil : seuls les réglages appliqués sont listés. */
  jeton_refuse: boolean;
  /** Pas de liste pour une autre raison qu'une panne du réseau (jeu inconnu de Firehouse, erreur sur ce PC) : pourquoi. */
  motif_injoignable: string | null;
}

/** ZR1-d/e : les options de lancement d'un jeu, si elles PEUVENT s'appliquer (sinon `motif`), et le mode avancé. */
export interface ListeOptionsLancement {
  options: OptionLancement[];
  applicable: boolean;
  motif: string | null;
  mode_avance: boolean;
  abime: boolean;
  max: number;
  longueur_max: number;
}

/** Une partie restaurée en double (dite UNE fois) : sa copie, et la partie en place, gardée. */
export interface ConflitRestaure {
  cle: string;
  etiquette: string;
  copie: string;
  cible: string;
}

/** Lot S5 : ce qu'une restauration (ou la reprise d'un jeu) téléchargerait, annoncé avant le oui. */
export interface ApercuRestauration {
  fichiers: number;
  octets: number;
  /** Les jeux (visibles de ce profil) dont des parties sont dans la sauvegarde. */
  jeux: number;
}

/** Lot S5 : ce que la pose des parties PC restaurées a fait (des nombres d'emplacements, sauf `fichiers`). */
export interface BilanReprise {
  jeux: number;
  posees: number;
  fichiers: number;
  deja_la: number;
  non_installes: number;
  non_resolues: number;
  identifiants: number;
  en_cours: number;
  conflits: number;
  partielles: number;
  /** Copies téléchargées pas entières (reprise coupée) : à reprendre. */
  incompletes?: number;
  /** La reprise d'un jeu : le sel de ce PC diffère de celui de Firehouse. */
  sel_ecart?: boolean;
}

/** Un côté d'un conflit : date (secondes, `null` : inconnue), taille, nombre de fichiers — jamais un chemin. */
export interface CoteConflit {
  date: number | null;
  octets: number;
  fichiers: number;
}

/** Lot S5 : une partie PC de Firehouse différente de celle de ce PC (jamais écrasée sans le choix de la personne). */
export interface ConflitEmplacement {
  jeu: number;
  cle: string;
  titre: string;
  ici: CoteConflit;
  firehouse: CoteConflit;
  partiel: boolean;
}

/** Ce qu'une repose de parties restaurées a fait. */
export interface Reposes {
  reposes: number;
  deja_la: number;
  conflits: string[];
  a_remplacer: ConflitRestaure[];
}

/** Mods Switch (contrat 1.44, ✅ Seb 18/11) : un mod vu sur la fiche (`mods_switch_lister`). */
export interface ModSwitchVu {
  cle: string;
  nom: string;
  description: string;
  auteur: string;
  licence: string;
  source: string;
  revision: number;
  revision_rangee: number | null;
  etat: 'pas_telecharge' | 'telecharge' | 'revision_dispo' | 'incompatible';
  /** `pas_verifie` : jamais grisé ; `incompatible` : grisé, `raison` à montrer, jamais posé. */
  compat: 'compatible' | 'pas_verifie' | 'incompatible';
  raison: string | null;
  allume: boolean;
  /** Taille de l'archive servie, en octets (à montrer avant l'accord). */
  taille: number;
  /** L'empreinte de l'archive : rendue telle quelle dans l'accord (le cœur refuse si le contenu a changé). */
  sha256: string;
  conflits: string[];
  /** Non vide : jamais posé seul (« réglage d'émulateur requis »). */
  reglage_requis: string;
  touche_sauvegardes: boolean | null;
  contenu: { exefs: boolean; romfs: boolean; cheats: boolean };
  emulateurs_essayes: string[];
  /** Faux : rangé sur ce PC, Firehouse ne le sert plus. */
  servi: boolean;
  /** Contrat 1.46 (fiche écrite par l'IA de Firehouse ; `null` tant qu'elle n'est pas écrite) : la sorte du mod. */
  type: 'technique' | 'contenu' | 'cosmetique' | 'triche' | 'autre' | null;
  /** 1 à 5 (5 : utile à tous) ; la liste arrive triée du plus intéressant au moins intéressant. */
  interet: number | null;
  /** Contrat 1.55 : les musiques du jeu que ce mod remplace (non vide : un mod « de musique », dont la musique vient du
   * fichier de musique commun fabriqué par Firehouse). Jamais montrées telles quelles. */
  amorces?: string[];
}

/** Contrat 1.55 : ce que la dernière partie a fait du fichier de musique commun (« !Firehouse - musiques »). */
export interface MusiquesPosees {
  /** Combien de mods de musique étaient actifs. */
  actives: number;
  /** Le fichier commun était en place pour cette partie. */
  en_place: boolean;
  /** Pourquoi il ne l'était pas (mots simples). */
  raison: string | null;
  fait?: string;
}

/** La liste des mods Switch d'un jeu. `etat` : ok | hors_ligne (`vue_le` : date de la dernière liste lue) | injoignable | rien. */
export interface ModsSwitch {
  etat: 'ok' | 'hors_ligne' | 'injoignable' | 'rien';
  vue_le: string | null;
  tid_base: string | null;
  version_servie: { version: number | null; version_affichee: string | null; build_id: string | null } | null;
  version_connue: boolean;
  mods: ModSwitchVu[];
  remarque: string | null;
  /** Ce que la dernière pose dans un émulateur a dit (`quand` : secondes depuis 1970 ; une raison par mod pas posé ou
   * par souci), ou `null`. */
  derniere_pose: { quand: string; emulateur: string; raisons: string[]; musiques?: MusiquesPosees | null } | null;
  /** Contrat 1.55 : les musiques des mods de ce profil avant la partie (combien ; pourquoi elles ne seront pas posées si
   * la version ne va pas ; la taille du dernier fichier de musique connu, pour l'accord). */
  musiques?: {
    actives: number;
    raison: string | null;
    taille_connue: number | null;
    /** La dernière partie avait EXACTEMENT ces mods de musique : sa ligne vaut encore. */
    meme_ensemble?: boolean;
    /** Aucun oui noté pour ce choix et cette version : le bouton « 🎵 Préparer les musiques » se montre. */
    a_preparer?: boolean;
  } | null;
}

/** Où en sont les téléchargements de mods Switch d'un jeu. */
export interface SuiviModsSwitch {
  actif: boolean;
  en_cours: string | null;
  recus: number;
  total: number;
  faits: number;
  a_faire: number;
  erreurs: string[];
  arret: string | null;
}

export const api = {
  profils: () => appeler<Profil[]>('profils_lister'),
  creerProfil: (nom: string, pin: string | null, jeton: string | null) =>
    appeler<Profil & { compte: Compte | null }>('profil_creer', { nom, pin, jeton }),
  compte: () => appeler<Compte>('profil_compte'),
  ouvrirProfil: (id: string, pin: string | null) => appeler<Profil>('profil_ouvrir', { id, pin }),
  fermerProfil: () => appeler<void>('profil_fermer'),
  profilActif: () => appeler<Profil | null>('profil_actif'),
  changerJeton: (jeton: string) => appeler<Compte | null>('profil_changer_jeton', { jeton }),
  reconnecter: () => appeler<void>('profil_reconnecter'),
  changerPin: (ancien: string | null, nouveau: string | null) => appeler<void>('profil_changer_pin', { ancien, nouveau }),
  renommerProfil: (nom: string) => appeler<Profil>('profil_renommer', { nom }),
  supprimerProfil: (id: string, pin: string | null) => appeler<void>('profil_supprimer', { id, pin }),

  synchroniser: () => appeler<BilanSynchro>('ludotheque_synchroniser'),
  /** Les jeux du PC rattachés à une fiche réunie (contrat 1.14) : [ancien, nouveau]. */
  reunions: () => appeler<[number, number][]>('jeux_reunions'),
  synchroniseeLe: () => appeler<string | null>('ludotheque_synchronisee_le'),
  plateformes: (locale: boolean) => appeler<Plateforme[]>('ludotheque_plateformes', { locale }),
  /** La fiche d'un système (contrat 1.28) ; `null` : pas encore reçue. */
  plateformeFiche: (nom: string) => appeler<FicheSysteme | null>('plateforme_fiche', { nom }),
  genres: (plateforme: string | null, locale: boolean) => appeler<string[]>('ludotheque_genres', { plateforme, locale }),
  lister: (filtre: Filtre) => appeler<Liste>('ludotheque_lister', { filtre }),
  auHasard: (plateforme: string | null, locale: boolean) =>
    appeler<JeuResume | null>('ludotheque_au_hasard', { plateforme, locale }),
  /** `reunie_dans` : la fiche demandée a été réunie à celle-ci chez Firehouse (contrat 1.14). */
  fiche: (id: number) => appeler<{ fiche: Fiche; hors_ligne: boolean; locale: boolean; reunie_dans?: number }>('ludotheque_fiche', { id }),
  /** Les infos d'un jeu du PC relues en direct (contrat 1.15) ; `null` : caché, inconnu, ou rien de gardé hors ligne. */
  infosJeu: (id: number) => appeler<InfosJeu | null>('ludotheque_infos', { id }),
  annexeTexte: (id: number, i: number, cle: string) =>
    appeler<{ ok?: boolean; titre?: string; texte?: string }>('ludotheque_annexe_texte', { id, i, cle }),

  skins: () => appeler<unknown | null>('skins_obtenir'),
  skinPersonnel: () => appeler<{ theme?: string; remplace?: boolean } | null>('skin_personnel'),
  enregistrerSkin: (nom: string) => appeler<void>('skin_enregistrer', { nom }),

  jeuxDuPc: () => appeler<JeuPc[]>('jeux_du_pc'),
  proposerEmplacements: (plateforme: string, taille: number) =>
    appeler<EmplacementPropose[]>('emplacements_proposer', { plateforme, taille }),
  /** Retire (ou annule) UNE version ajoutée d'un jeu (jamais la version d'origine, jamais les parties). */
  retirerVersion: (id: number, version: number) => appeler<JeuPc>('jeu_retirer_version', { id, version }),
  /** Les versions ajoutées d'un jeu du PC et où elles en sont. */
  versionsAjoutees: (id: number) =>
    appeler<{ version: number; etat: 'attente' | 'en_cours' | 'pause' | 'telecharge' | 'erreur'; message: string | null }[]>('jeu_versions_ajoutees', { id }),
  /** Retire UNE carte d'un jeu e-Reader (jamais la dernière, jamais les parties). */
  retirerCarte: (id: number, version: number) => appeler<JeuPc>('jeu_retirer_carte', { id, version }),
  /** `autres` : d'autres versions (régions) du même jeu, sur la même ligne — ROM ou images disque seulement. */
  ajouterJeu: (id: number, version: number, emplacement: string, autres: number[] = []) =>
    appeler<Omit<JeuPc, 'recus'>>('jeu_ajouter', { id, version, emplacement, autres }),
  pause: (id: number) => appeler<void>('telechargement_pause', { id }),
  reprendre: (id: number) => appeler<void>('telechargement_reprendre', { id }),
  annuler: (id: number) => appeler<void>('telechargement_annuler', { id }),
  /** Les documents lisibles (PDF, textes) d'une annexe-fichier ; son archive est décompressée à côté la 1re fois. */
  annexeDocuments: (id: number, i: number) => appeler<DocumentAnnexe[]>('annexe_documents', { id, i }),
  annexeTexteExtrait: (id: number, i: number, n: number) => appeler<{ titre: string; texte: string }>('annexe_texte_extrait', { id, i, n }),
  documents: (id: number) => appeler<DocumentJeu[]>('documents_jeu', { id }),
  /** Tous les visuels d'un jeu (galerie de la fiche, contrat 1.6). */
  medias: (id: number) => appeler<import('./ludotheque/galerie').MediaJeu[]>('medias_jeu', { id }),
  /** Télécharge le livret s'il n'est pas sur le PC (le clic vaut accord, taille montrée), rend son nombre de pages. */
  ouvrirLivret: (id: number, doc: number) => appeler<number>('livret_ouvrir', { id, doc }),
  /** Télécharge une musique ou une vidéo si elle n'est pas sur le PC (le clic vaut accord, taille montrée). */
  preparerDocument: (id: number, doc: number) => appeler<DocumentJeu>('document_preparer', { id, doc }),
  /** Arrête le téléchargement d'un document (ce qui est reçu est gardé pour la reprise). */
  arreterDocument: (id: number, doc: number) => appeler<void>('document_arreter', { id, doc }),
  /** Hors ligne : les fiches des jeux importés reliés lues à l'avance (150 au plus par passage). */
  prelireFichesReliees: () => appeler<number>('fiches_reliees_prelire'),
  /** Contrat 1.33 : le pack MAME (dossier proposé ou choisi, annonce chiffrée, réception, arrêt). */
  packMameAnnonce: (dossier: string | null, avecChd: boolean) =>
    appeler<[string, import('$lib/import/packMame').AnnoncePack]>('pack_mame_annonce', { dossier, avecChd }),
  /** `maj` : la version ANNONCÉE, quand la personne a accepté la mise à jour (refusé si Firehouse a changé depuis). */
  packMameLancer: (dossier: string, avecChd: boolean, maj: string | null = null) =>
    appeler<{ recus: number; octets: number; laisses: [string, string][]; arret: string | null }>('pack_mame_lancer', { dossier, avecChd, maj }),
  packMameArreter: () => appeler<void>('pack_mame_arreter'),
  packMameLudotheque: (dossier: string) =>
    appeler<{ jeux: number; versions: number; deja: number; sans_fiche: number }>('pack_mame_ludotheque', { dossier }),
  /** Contrat 1.32 : identifier les jeux importés sans fiche. `annonce` : [à envoyer, déjà cherchés, lots]. */
  identificationAnnonce: () => appeler<[number, number, number]>('identification_annonce'),
  identificationLancer: (tout = false) =>
    appeler<{ envoyes: number; exacts: number; probables: number; inconnus: number; motif?: string | null }>('identification_lancer', { tout }),
  identificationAChoisir: () => appeler<import('$lib/import/identification').AChoisir[]>('identification_a_choisir'),
  identificationChoisir: (jeu: number, launchboxId: number) => appeler<void>('identification_choisir', { jeu, launchboxId }),
  identificationEcarter: (jeu: number) => appeler<void>('identification_ecarter', { jeu }),
  ficheBase: (jeu: number) => appeler<import('$lib/import/identification').FicheBase | null>('jeu_fiche_base', { jeu }),
  /** Ce qu'une sauvegarde enverrait : taille de toutes les parties, celle de la dernière sauvegarde ; lot S4 : ce qui
   * partira vraiment, la place utilisée et le plafond chez Firehouse (`null` : pas lus). Rien n'est écrit. */
  sauvegardeEstimer: () => appeler<import('./sauvegardeTaille').EstimationSauvegarde>('sauvegarde_estimer'),
  /** Lot S4 : la place utilisée chez Firehouse (tous profils et PC de la personne) et le plafond ; `null` : inconnus. */
  sauvegardePlace: () => appeler<{ utilise: number; quota: number } | null>('sauvegarde_place'),
  /** `ecarter` : la personne a choisi de REMPLACER une sauvegarde existante qu'elle n'a pas restaurée. */
  /** Lot S4 : `plafondAuto` (une sauvegarde automatique) : au-delà de ces octets à envoyer vraiment, le cœur n'envoie
   * rien (refus « remise à plus tard ») — il vérifie aussi lui-même la place chez Firehouse. */
  sauvegarder: (ecarter = false, plafondAuto: number | null = null) =>
    appeler<import('./sauvegarde.svelte').BilanSauvegarde>('sauvegarde_lancer', { ecarter, plafondAuto }),
  derniereSauvegarde: () => appeler<import('./sauvegarde.svelte').BilanSauvegarde | null>('sauvegarde_derniere'),
  restaurationListe: () =>
    appeler<{ profil: string; pc: string; derniere: { date?: string; fichiers?: number; taille?: number } | null; octets: number; a_moi: boolean }[]>(
      'restauration_liste',
    ),
  restaurationPreparer: (profil: string, pc: string) =>
    appeler<[{ configuration: Record<string, any>; bibliotheque: { jeux?: any[] }; fichiers: number; taille: number; sel?: string }, Reposes]>(
      'restauration_preparer',
      { profil, pc },
    ),
  espaceLibre: (chemin: string) => appeler<number | null>('espace_libre', { chemin }),
  /** Le dossier des jeux proposé quand rien n'est réglé : `<disque fixe le plus libre>\Frogtend\Jeux` (rien n'est créé). */
  dossierJeuxPropose: () => appeler<{ chemin: string; disque: string; libre: number; disques: string[]; externe: boolean } | null>('dossier_jeux_propose'),
  /** Crée le dossier PROPOSÉ (seul celui-là est admis par le cœur), après le oui de la personne. */
  dossierJeuxCreer: (chemin: string) => appeler<string>('dossier_jeux_creer', { chemin }),
  /** Ce que le cœur dit de chaque version d'une fiche avant qu'on coche (cochable, région, fichiers). */
  versionsAvis: (fiche: unknown) => appeler<import('$lib/ludotheque/versions').AvisVersion[]>('versions_avis', { fiche }),
  /** Le bouton Xbox ouvre-t-il la Game Bar de Windows ? (`null` : hors de Windows.) */
  gameBarBouton: () => appeler<boolean | null>('game_bar_bouton'),
  /** Change CE seul réglage de Windows, après le oui de la personne. */
  gameBarBoutonRegler: (actif: boolean) => appeler<void>('game_bar_bouton_regler', { actif }),
  /** Pourquoi ce dossier ne convient pas pour ranger des jeux (racine d'un disque, Windows, Documents…), ou `null`. */
  dossierJeuxRefus: (chemin: string, sorte?: 'emulateurs' | 'outils' | 'abris' | 'captures') =>
    appeler<string | null>('dossier_jeux_refus', { chemin, sorte: sorte ?? null }),
  /** Repose les parties d'émulateurs restaurées qui attendaient un émulateur absent (jamais par-dessus une autre). */
  restaurationReposerEmulateurs: () => appeler<Reposes>('restauration_reposer_emulateurs'),
  /** Les captures d'écran restaurées, remises dans le dossier des captures réglé (sinon elles attendent). */
  restaurationReposerCaptures: () => appeler<{ reposees: number; en_attente: number }>('restauration_reposer_captures'),
  /** Remplace la partie en place par sa copie restaurée (sa partie actuelle mise à l'abri d'abord) ; rend l'abri. */
  restaurationRemplacer: (cle: string) => appeler<string>('restauration_remplacer', { cle }),
  /** Les parties restaurées encore en double (une proposition fermée sans répondre n'est jamais perdue). */
  restaurationConflits: () => appeler<ConflitRestaure[]>('restauration_conflits'),
  /** Lot S5 : ce qu'une restauration complète téléchargerait (fichiers, taille, jeux), annoncé avant le oui. */
  restaurationApercu: (profil: string, pc: string) => appeler<ApercuRestauration>('restauration_apercu', { profil, pc }),
  /** Lot S5 : après une restauration complète, pose d'office ce qui manque des parties PC (jamais par-dessus une autre). */
  restaurationPoserPartiesPc: () => appeler<BilanReprise>('restauration_poser_parties_pc'),
  /** Lot S5 : ce que « 📥 Reprendre mes parties de Firehouse » téléchargerait pour ce jeu. */
  partiesRepriseApercu: (id: number, profil: string, pc: string) => appeler<ApercuRestauration>('parties_reprise_apercu', { id, profil, pc }),
  /** Lot S5 : télécharge SEULEMENT les parties PC de ce jeu, puis pose ce qui manque (`parties-reprise-progres`). */
  partiesReprendre: (id: number, profil: string, pc: string) => appeler<BilanReprise>('parties_reprendre', { id, profil, pc }),
  /** Lot S5 : les parties PC de Firehouse en conflit avec celles de ce PC (`id` : seulement ce jeu). */
  partiesConflits: (id: number | null = null) => appeler<ConflitEmplacement[]>('parties_conflits', { id }),
  /** Lot S5 : `garder` (celle de ce PC) ou `reprendre` (celle de Firehouse, la sienne à l'abri d'abord). */
  partiesConflitRegler: (jeu: number, cle: string, choix: 'garder' | 'reprendre') => appeler<boolean>('parties_conflit_regler', { jeu, cle, choix }),

  preparerInstallation: (id: number) => appeler<Preparation>('installation_preparer', { id }),
  /** `suivi` : l'avancement de la décompression arrive par « mod-progres » sous ce numéro (voir `avecProgres`). */
  installer: (id: number, automatique: boolean, suivi: number | null = null) => appeler<Installation>('installation_lancer', { id, automatique, suivi }),
  installeAilleurs: (id: number, dossier: string) => appeler<Installation>('installation_ailleurs', { id, dossier }),
  /** Défait la note d'une installation qui n'a rien écrit (méthode « aucune », sans lanceur) : rien n'est effacé. */
  installationAnnuler: (id: number) => appeler<void>('installation_annuler', { id }),
  /** L'installation est-elle à refaire (prise pour un jeu PC alors qu'il se joue par un émulateur, 0.229.1) ? */
  installationRefaisable: (id: number) => appeler<boolean>('installation_refaisable', { id }),
  candidatsLancement: (id: number) => appeler<Candidat[]>('lancement_candidats', { id }),
  choisirLanceur: (id: number, lanceur: Lanceur) => appeler<void>('lanceur_choisir', { id, lanceur }),
  rpcs3InstallerMicrologiciel: (programme: string, pup: string) => appeler<string>('rpcs3_installer_micrologiciel', { programme, pup }),
  rpcs3Micrologiciel: (programme: string) => appeler<string | null>('rpcs3_micrologiciel', { programme }),
  taodboxLance: () => appeler<boolean>('taodbox_lance'),
  /** Garde à l'avance fonds et logos des jeux du PC pour Taodbox hors ligne : le nombre de jeux prêts. */
  prechargerTaodbox: () => appeler<number>('taodbox_precharger'),
  /** Contrat 1.69 : la fiche de Firehouse d'une carte de boutique du PC (id négatif) ; `null` sans fiche. */
  ficheDeLaCarte: (id: number) => appeler<number | null>('carte_fiche_firehouse', { id }),
  /** Contrat 1.69 : les cartes de boutique du PC reliées à une fiche (vide : pas encore rangé sur ce PC). */
  ficheCartesDuPc: (fiche: number) => appeler<JeuResume[]>('fiche_cartes_du_pc', { fiche }),
  /** Contrat 1.69 : les `boutiques` de CE profil pour des fiches gardées dans son cache (une fiche absente : non gardée). */
  fichesBoutiquesDuProfil: (ids: number[]) => appeler<Record<string, LigneBoutique[]>>('fiches_boutiques_du_profil', { ids }),
  assistant: (question: string, mediaId: number | null, historique: { role: string; content: string }[]) =>
    appeler<{ ok?: boolean; texte?: string; actions_proposees?: ActionProposee[] }>('assistant_demander', { question, mediaId, historique }),
  assistantJournal: (action: string, decision: string) => appeler<void>('assistant_journal', { action, decision }),
  rechercherJeu: (texte: string) => appeler<{ ok?: boolean; resultats?: ResultatRecherche[] }>('jeu_rechercher', { texte }),
  demanderJeu: (launchboxId: number) => appeler<void>('jeu_demander', { launchboxId }),
  menuJeuEtat: () => appeler<EtatMenuJeu | null>('menu_jeu_etat'),
  menuJeuReprendre: () => appeler<void>('menu_jeu_reprendre'),
  menuJeuAction: (action: string) => appeler<void>('menu_jeu_action', { action }),
  /** Change l'emplacement de sauvegarde rapide choisi (−1 ou +1) ; rend le nouveau. */
  menuJeuEmplacement: (sens: number) => appeler<number | null>('menu_jeu_emplacement', { sens }),
  /** Les sauvegardes rapides du jeu en cours : [emplacement, date en secondes ou null si vide]. */
  menuJeuEmplacements: () => appeler<[number, number | null][]>('menu_jeu_emplacements'),
  menuJeuTriche: (index: number) => appeler<void>('menu_jeu_triche', { index }),
  /** BigPEmu : une triche est cochée pour ce jeu (rappel sous ▶ Jouer : sa fenêtre de triches attend A puis B). */
  bigpemuTrichesCochees: (id: number) => appeler<boolean>('bigpemu_triches_cochees', { id }),
  /** Change l'effet d'image en jeu (RetroArch) : `aucun` ou un identifiant d'effet. */
  menuJeuEffet: (effet: string) => appeler<void>('menu_jeu_effet', { effet }),
  /** Le compteur d'images par seconde pour les prochaines parties (émulateur qui ne bascule pas en jeu). */
  menuJeuFps: (afficher: boolean) => appeler<void>('menu_jeu_fps', { afficher }),
  /** Les boutons d'un jeu du PC, ou (`null`) de la partie en cours (lot 4d). */
  boutonsDuJeu: (id: number | null, wiimoteChoisie: string | null = null) => appeler<InfosBoutons | null>('boutons_du_jeu', { id, wiimoteChoisie }),
  /** La fenêtre du menu en jeu, agrandie pour l'écran des boutons (puis rendue à sa taille). */
  menuJeuAgrandir: (grand: boolean) => appeler<void>('menu_jeu_agrandir', { grand }),
  /** Un PDF lu dans le menu au bureau : la fenêtre prend 90 % de la hauteur de l'écran, puis reprend sa taille. */
  menuJeuLecture: (lecture: boolean) => appeler<void>('menu_jeu_lecture', { lecture }),
  menuJeuQuitter: () => appeler<number>('menu_jeu_quitter'),
  /** Relancer le jeu (✅ Seb 15/11) : une sauvegarde rapide d'abord si `sauver`, puis Quitter ; la fenêtre principale
   * le relance à la fin de la partie. */
  menuJeuRelancer: (jeu: number, sauver: boolean, recharger: boolean) => appeler<number>('menu_jeu_relancer', { jeu, sauver, recharger }),
  /** Plus aucun rechargement en attente (relance ratée, ou lancement à la main). */
  menuJeuOublierRechargement: () => appeler<void>('menu_jeu_oublier_rechargement'),
  /** Attente des boutiques (30/11) : « Arrêter d'attendre » l'ouverture d'un jeu de boutique (`jouer` rend alors une
   * erreur `perimee`, tue). */
  jeuArreterAttente: (id: number) => appeler<void>('jeu_arreter_attente', { id }),
  jouer: (
    id: number,
    commandes?: CommandesJeu,
    emulateur?: string,
    version?: string,
    figer?: boolean,
    pleinEcran?: string,
    clavier?: Record<string, string>,
    repeterTouches = true,
    carte?: number,
    image?: string,
    fps?: boolean,
    trainer = false,
    trainerAdmin = false,
  ) =>
    appeler<void>('jeu_jouer', {
      id,
      commandes: commandes ?? null,
      emulateur: emulateur ?? null,
      version: version ?? null,
      figer: figer ?? false,
      pleinEcran: pleinEcran ?? null,
      clavier: clavier && Object.keys(clavier).length ? clavier : null,
      repeterTouches,
      carte: carte ?? null,
      image: image ?? null,
      fps: fps ?? null,
      // M5a : « avec le trainer » (lancement préparé par `trainerPreparer`) ; `trainerAdmin` : le oui à la question.
      trainer,
      trainerAdmin,
    }),
  /** « ▶ Ouvrir l'émulateur seul » (✅ Seb 17/11) : l'émulateur `cle` du système, ouvert sans jeu avec le profil de la
   * personne ; rend son nom. Sa fermeture arrive par l'événement « emulateur-seul ». */
  emulateurOuvrirSeul: (plateforme: string, cle: string) => appeler<string>('emulateur_ouvrir_seul', { plateforme, cle }),
  /** Le nom de l'émulateur ouvert seul en ce moment (relu après un rechargement), ou `null`. */
  emulateurSeulEtat: () => appeler<string | null>('emulateur_seul_etat'),
  /** Des parties à l'abri à remettre dans ce jeu réinstallé (lot 3). */
  /** Le mode compatible des sauvegardes rapides d'un jeu PS3 : [actif, réglé pour ce jeu] ; `null` : sans objet. */
  rpcs3EtatsCompatibles: (id: number) => appeler<[boolean, boolean] | null>('rpcs3_etats_compatibles', { id }),
  rpcs3ReglerEtatsCompatibles: (id: number, actif: boolean) => appeler<void>('rpcs3_regler_etats_compatibles', { id, actif }),
  partiesAbriAReposer: (id: number) => appeler<{ date: string; fichiers: number; octets: number; gardes: number } | null>('parties_abri_a_reposer', { id }),
  partiesAbriReposer: (id: number) => appeler<number>('parties_abri_reposer', { id }),
  partiesAbriIgnorer: (id: number, date: string) => appeler<void>('parties_abri_ignorer', { id, date }),
  /** Un jeu PS3 qui sera long à démarrer (RPCS3 compile) : la phrase à dire avant de jouer. */
  jeuCompilationPs3: (id: number, emulateur?: string, version?: string) =>
    appeler<string | null>('jeu_compilation_ps3', { id, emulateur: emulateur ?? null, version: version ?? null }),
  /** Les effets d'image d'un RetroArch (lot 4a/4b). */
  effetsImage: (programme: string, jeu?: number) =>
    appeler<{ impossible: string | null; effets: { id: string; present: boolean }[] }>('effets_image', { programme, jeu: jeu ?? null }),
  pleinEcranSuggestion: (id: number) => appeler<string | null>('jeu_plein_ecran_suggestion', { id }),
  jeuAntiTriche: (id: number) => appeler<VerificationFiger>('jeu_anti_triche', { id }),
  /** ZR1-d/e : les options de lancement d'un jeu PC (lister, ajouter en mode avancé, retirer). */
  optionsLancement: (id: number) => appeler<ListeOptionsLancement>('options_lancement_lister', { id }),
  optionsLancementAjouter: (id: number, valeur: string) => appeler<ListeOptionsLancement>('options_lancement_ajouter', { id, valeur }),
  optionsLancementRetirer: (id: number, valeur: string) => appeler<ListeOptionsLancement>('options_lancement_retirer', { id, valeur }),
  /** Met le fichier abîmé des options de ce PC de côté (gardé, jamais effacé) et repart à neuf ; permis à tous. */
  optionsLancementRepartir: (id: number) => appeler<ListeOptionsLancement>('options_lancement_repartir', { id }),
  /** ZR1-f1 : les options proposées par Firehouse pour ce jeu, avec leur état (rien n'est écrit). */
  optionsLancementPropositions: (id: number) => appeler<PropositionsLancement>('options_lancement_propositions', { id }),
  /** ZR1-f1 : après le oui, pose les options cochées (`choisies`) parmi celles montrées avec une case (`proposees`) ; le
   * cœur revérifie tout (une décochée est notée refusée). */
  /** `modLie` : le nom du mod qui a demandé ces options (rangé avec elles, relecture I2) ; rien : la fenêtre des options. */
  optionsLancementPoser: (id: number, proposees: string[], choisies: string[], modLie: string | null = null) =>
    appeler<ListeOptionsLancement>('options_lancement_poser', { id, proposees, choisies, modLie }),
  /** ZR2 : les réglages conseillés par Firehouse pour ce jeu, avec leur état (rien n'est écrit). */
  reglagesConseilles: (id: number, horsLigne = false) => appeler<ReglagesConseilles>('reglages_conseilles', { id, horsLigne }),
  /** ZR2 : après le oui, pose les réglages cochés (`choisies`) parmi ceux montrés (`proposees`) ; le cœur relit tout
   * (un décoché est noté « laissé de côté ») et met d'abord les parties à l'abri (`avant_reglage`). */
  reglagesConseillesPoser: (id: number, proposees: [string, number][], choisies: string[]) => appeler<ReglagesConseilles>('reglages_conseilles_poser', { id, proposees, choisies }),
  /** ZR2 : remet comme avant un réglage posé (chaque ligne seulement si sa valeur est encore celle de Frogtend). */
  reglagesConseillesRetirer: (id: number, cleReglage: string) => appeler<ReglagesConseilles>('reglages_conseilles_retirer', { id, cleReglage }),
  /** ZR2 : met de côté le fichier ABÎMÉ des réglages appliqués d'un jeu (renommé, jamais effacé), pour repartir à neuf. */
  reglagesConseillesMettreDeCote: (id: number) => appeler<ReglagesConseilles>('reglages_conseilles_mettre_de_cote', { id }),
  biosPoser: (plateforme: string, programme: string) => appeler<BilanBios>('bios_poser', { plateforme, programme }),
  firmwareServi: (plateforme: string) => appeler<BiosConseil | null>('firmware_servi', { plateforme }),
  rpcs3MicrologicielServi: (programme: string) => appeler<string>('rpcs3_micrologiciel_servi', { programme }),
  /** Vita3K : les fichiers du firmware de la Vita servis par Firehouse qui manquent encore (vide : rien à faire). */
  vita3kFirmwareManquant: (programme: string) => appeler<BiosConseil[]>('vita3k_firmware_manquant', { programme }),
  /** Vita3K : installe ces fichiers (accord déjà donné) ; rend le nombre installé. */
  vita3kFirmwareServi: (programme: string) => appeler<number>('vita3k_firmware_servi', { programme }),
  /** Eden (et sa famille) ou Ryubing (`portable\system\prod.keys`, `registered\`) : portable, clés posées (prod.keys),
   * firmware déjà là. */
  edenFirmware: (programme: string) =>
    appeler<{ portable: boolean; cles: boolean; firmware: boolean; version: string | null; de_frogtend: boolean }>('eden_firmware', { programme }),
  /** Le firmware Switch servi par Firehouse, posé dans un Eden (ou un Ryubing : celui de SON alternative, contrat 1.41)
   * fermé, portable, avec ses clés et SANS firmware (rend le nombre de fichiers posés ; progression : événement
   * « emulateur », id « eden-firmware »). */
  edenFirmwareServi: (programme: string, remplacer = false) => appeler<number>('eden_firmware_servi', { programme, remplacer }),
  choisirVersion: (id: number, chemin: string) => appeler<void>('jeu_choisir_version', { id, chemin }),
  referencesManette: (id: string) => appeler<ReferenceManette[]>('references_manette', { id }),
  profilsManetteEmulateur: (id: string, programme: string) =>
    appeler<{ genre: string; nom: string; chemin: string }[]>('profils_manette_emulateur', { id, programme }),
  referenceReprendre: (id: string, programme: string, genre: string, chemin: string, nom: string) =>
    appeler<ReferenceManette>('reference_reprendre', { id, programme, genre, chemin, nom }),
  mettreALAbri: (id: number) => appeler<Abri>('parties_abri', { id }),
  retirer: (id: number) => appeler<Abri>('jeu_retirer', { id }),
  /** Image et fluidité d'un jeu PS3 dans RPCS3 : `null` = pas un jeu PS3 lancé par RPCS3 ; `numero` absent = disque
   * illisible (archive à décompresser…). */
  rpcs3Image: (id: number) =>
    appeler<{ numero: string | null; valeurs: [string, string][]; par_jeu: string[]; cache_coupe: boolean } | null>('rpcs3_image', { id }),
  /** Règle pour CE jeu les réglages donnés ; `vide` : revenir aux valeurs de RPCS3. */
  rpcs3ReglerImage: (id: number, valeurs: [string, string][], vide = false) =>
    appeler<void>('rpcs3_regler_image', { id, valeurs, vide }),
  /** Les patchs d'un jeu PS3 (contrat 1.18) ; `null` : pas un jeu PS3 lancé par RPCS3. */
  rpcs3Patchs: (id: number) => appeler<PatchsPs3 | null>('rpcs3_patchs', { id }),
  /** Active ou désactive un patch ; `liste` : la personne a accepté d'installer la liste des patchs de RPCS3. */
  rpcs3PatchRegler: (id: number, p: PatchPs3, actif: boolean, liste = false) =>
    appeler<void>('rpcs3_patch_regler', { id, hash: p.hash, description: p.description, titre: p.titre, actif, liste }),
  /** La fenêtre de choix de Windows, ouverte PAR LE CŒUR (durcissement) : il retient le chemin choisi, seul admis
   * ensuite par les commandes sensibles. `null` : fenêtre fermée. */
  parcourir: (options: { dossier?: boolean; titre: string; extensions?: string[] }) =>
    appeler<string | null>('parcourir', { dossier: options.dossier ?? false, titre: options.titre, extensions: options.extensions ?? null }),
  /** Le désinstalleur d'un jeu retiré qui restait installé ailleurs (proposé par le retrait, une fois). */
  desinstallerReste: (dossier: string) => appeler<number>('jeu_desinstaller_reste', { dossier }),
  emulateursInstalles: () => appeler<EmulateurInstalle[]>('emulateurs_installes'),
  emulateurFiche: (nom: string) =>
    appeler<{ id: string; nom: string; ligne: string; installable: boolean } | null>('emulateur_fiche', { nom }),
  emulateurDerniereVersion: (id: string) => appeler<Paquet>('emulateur_derniere_version', { id }),
  emulateurInstaller: (id: string, dossier: string) => appeler<EmulateurInstalle>('emulateur_installer', { id, dossier }),
  /** `sha256` : l'empreinte vérifiée rendue par `emulateurInstallerFirehouse` (« plusieurs programmes »), notée avec. */
  emulateurAdopter: (id: string, programme: string, nom?: string, version?: string, sha256?: string | null) =>
    appeler<EmulateurInstalle>('emulateur_adopter', { id, programme, nom: nom ?? null, version: version ?? null, sha256: sha256 ?? null }),
  /** `sha256` : l'empreinte montrée dans l'accord ; le cœur refuse si Firehouse sert autre chose entre-temps. */
  emulateurInstallerFirehouse: (id: string, nom: string, dossier: string, sha256?: string | null) =>
    appeler<InstallationFirehouse>('emulateur_installer_firehouse', { id, nom, dossier, sha256: sha256 ?? null }),
  /** Le paquet d'un outil global servi par Firehouse (version, taille, empreinte) ; `null` : hors ligne, mode simulé,
   * jeton refusé, rien de déposé ou taille inconnue — rien à proposer. */
  outilPaquet: (id: string) => appeler<PaquetOutil | null>('outil_paquet', { id }),
  /** `possedes` : le profil a accepté les jeux de ses comptes (lot B) ; un jeu offert déjà dans le compte Epic du
   * lanceur est alors « obtenu » sans clic. */
  gratuitsListe: (possedes = false) => appeler<JeuOffert[]>('gratuits_liste', { possedes }),
  gratuitsOffres: () => appeler<OffresVues | null>('gratuits_offres'),
  /** `ouverture` (lot LU2b-1) : le numéro de cette fenêtre, rendu dans l'événement `gratuits-epic-fermee`. */
  gratuitsConnexionEpic: (ouverture: number) => appeler<void>('gratuits_connexion_epic', { ouverture }),
  /** Le vrai état du compte Epic du profil (page cachée) : connecté vrai, faux, ou null si pas sûr ; et, connecté, si
   * la connexion est retenue (« Se souvenir de moi ») : vrai, faux, ou null si illisible (lot LU2b-1). */
  /** `programme` (lot LU2b-4a), OBLIGATOIRE : vrai pour un passage automatique (« pas sûr » pendant un jeu). */
  gratuitsVerifierEpic: (programme: boolean) => appeler<VerificationEpic>('gratuits_verifier_epic', { programme }),
  /** Lot LU2b-1 (« Me reconnecter ») : ferme la connexion à Epic dans le navigateur du profil (seuls les cookies
   * d'Epic) ; vrai seulement prouvé par relecture. */
  gratuitsDeconnecterEpic: (profil: string) => appeler<boolean>('gratuits_deconnecter_epic', { profil }),
  // 0.281.0 : « Se souvenir de moi » d'Epic présent (noms de cookies seulement, Epic n'est pas contacté), ou null.
  gratuitsEpicConfirmable: (profil: string, programme: boolean) => appeler<boolean | null>('gratuits_epic_confirmable', { profil, programme }),
  // 0.282.0 : la confirmation AUTOMATIQUE du compte Epic (« Ravis de vous retrouver », un clic sur la carte du compte ;
  // programmée seulement). Rend un code de `ISSUES_CONFIRMATION_EPIC` (gratuits.svelte.ts).
  gratuitsConfirmerEpic: (profil: string) => appeler<string>('gratuits_confirmer_epic', { profil }),
  gratuitsConnexion: (boutique: 'gog' | 'prime') => appeler<void>('gratuits_connexion', { boutique }),
  /** `profil` : celui qui lance (refusé s'il n'est plus ouvert) ; `programme` (lot LU2b-4a), OBLIGATOIRE : vrai pour un
   * passage automatique, refusé par le cœur pendant un jeu, Taodbox ou un plein écran. */
  gratuitsRecuperer: (boutique: 'gog', profil: string, programme: boolean) => appeler<Recolte>('gratuits_recuperer', { boutique, profil, programme }),
  /** Lot LU2b-4a : la garde des passages programmés (partie, lancement, émulateur seul, serveur, Taodbox, plein écran
   * de Windows) : le code du motif, ou null si rien n'occupe l'écran. */
  passageOccupe: () => appeler<string | null>('passage_occupe'),
  /** Lot LU1 : lit les offres d'Amazon Prime sur Luna (fenêtre cachée, lecture seule, 10 à 30 s). */
  gratuitsLunaLire: () => appeler<LectureLuna>('gratuits_luna_lire'),
  /** Lot LU1 : la dernière liste des offres gardée pour le profil ouvert (sans réseau). */
  gratuitsLunaGardee: () => appeler<ListeLuna | null>('gratuits_luna_gardee'),
  /** Lot LU2a : récupère UNE offre de la liste gardée du profil (fenêtre cachée, 10 à 90 s). */
  gratuitsLunaRecuperer: (profil: string, lien: string) => appeler<RecuperationLuna>('gratuits_luna_recuperer', { profil, lien }),
  /** Lot LU2a : demande l'arrêt de la récupération en cours (`false` : rien en cours). */
  gratuitsLunaRecuperationAnnuler: (profil: string) => appeler<boolean>('gratuits_luna_recuperation_annuler', { profil }),
  /** Lot LU2b-2 : note au journal le début ou la fin d'un passage de « Tout prendre » (étape et compteurs seulement). */
  gratuitsLunaLotNoter: (profil: string, etape: EtapeLotLuna, compteurs: CompteursLotLuna) => appeler<void>('gratuits_luna_lot_noter', { profil, etape, compteurs }),
  gratuitsConnexionPlaystation: () => appeler<void>('gratuits_connexion_playstation'),
  /** `profil` et `programme` : comme `gratuitsRecuperer`. */
  gratuitsPsPlus: (profil: string, programme: boolean, concept: string | null = null) => appeler<RecoltePsPlus>('gratuits_psplus', { profil, programme, concept }),
  /** `profil` et `programme` : comme `gratuitsRecuperer`. */
  gratuitsObtenirEpic: (slug: string, profil: string, programme: boolean) => appeler<{ etat: string; motif?: string }>('gratuits_obtenir_epic', { slug, profil, programme }),
  /** L'icône du lanceur d'une boutique installé sur ce PC (`data:image/png;base64,…`), `null` : la pastille garde son texte. */
  boutiqueIcone: (boutique: string) => appeler<string | null>('boutique_icone', { boutique }),
  galaxyEtat: () => appeler<{ galaxy_installe: boolean; nb_jeux: number; maj_le: string | null }>('boutique_galaxy_etat'),
  galaxyJeux: () => appeler<JeuBoutique[]>('boutique_galaxy_jeux'),
  galaxyImporter: () => appeler<JeuBoutique[]>('boutique_galaxy_importer'),
  galaxyOuvrir: (cle: string) => appeler<void>('boutique_galaxy_ouvrir', { cle }),
  steamEtat: () => appeler<EtatSteam>('boutique_steam_etat'),
  steamRegler: (compte: string, cle?: string) => appeler<EtatSteam>('boutique_steam_regler', { compte, cle: cle ?? null }),
  steamOublier: () => appeler<OubliSteam>('boutique_steam_oublier'),
  steamConnexion: () => appeler<void>('boutique_steam_connexion'),
  steamJeux: () => appeler<JeuBoutique[]>('boutique_steam_jeux'),
  steamImporter: () => appeler<JeuBoutique[]>('boutique_steam_importer'),
  /** Lot C2 : les jeux possédés du compte connecté par la page, sans clé d'API. */
  steamImporterConnecte: () => appeler<ImportSteam>('boutique_steam_importer_connecte'),
  steamOuvrir: (appid: string, action: 'jouer' | 'installer' | 'verifier') => appeler<void>('boutique_steam_ouvrir', { appid, action }),
  /** Lot C4a : ce que Frogtend sait du compte GOG du profil (sans rien du compte). */
  gogEtat: () => appeler<EtatGog>('boutique_gog_etat'),
  /** Lot C4a : les jeux possédés du compte GOG connecté dans le navigateur du profil (jeux cachés compris). */
  /** Lot C5 : `montrer` (juste après « Se connecter à GOG ») : la page de connexion façon Galaxy peut s'afficher. */
  /** Lot C4b : `reconnexion` : la personne vient de se connecter elle-même (un compte du navigateur oublié est relu). */
  gogImporterConnecte: (montrer = false, reconnexion = false) => appeler<ImportGog>('boutique_gog_importer_connecte', { montrer, reconnexion }),
  /** Lot C4b : avant d'installer un jeu GOG, l'avertissement « GOG Galaxy est sur un autre compte » (ou `null`). */
  gogAvertissementInstallation: (cle: string) => appeler<string | null>('boutique_gog_avertissement_installation', { cle }),
  /** Lot C4c-2 : ce que la fenêtre d'accord montre avant d'installer un jeu GOG sans Galaxy (fiche publique de GOG). */
  gogInstallationPreparer: (cle: string) => appeler<PreparationGog>('gog_installation_preparer', { cle }),
  /** Lot C4c-2 : installe le jeu et les DLC cochés par l'installeur hors ligne officiel (progression `mod-progres`). */
  gogInstaller: (cle: string, dlcs: string[], suivi: number) => appeler<BilanInstallationGog>('gog_installer', { cle, dlcs, suivi }),
  /** Lot C4c-2 : arrête l'installation pendant son téléchargement (`false` : rien en cours). */
  gogInstallationAnnuler: (cle: string) => appeler<boolean>('gog_installation_annuler', { cle }),
  /** Lot C4b : « ➕ Ajouter un compte GOG » (fenêtre de connexion de GOG, montrée, navigation privée). */
  gogAjouterCompte: () => appeler<AjoutGog>('boutique_gog_ajouter_compte'),
  /** Lot C4c-3 : « Annuler » de la fenêtre d'attente d'une lecture (ou d'un ajout) de compte GOG ; `false` : rien en cours. */
  gogLectureAnnuler: () => appeler<boolean>('boutique_gog_lecture_annuler'),
  /** Lot C4b : « Oublier ce compte » GOG (ses jeux restent dans la ludothèque). */
  gogOublierCompte: (cle: string) => appeler<OubliGog>('boutique_gog_oublier_compte', { cle }),
  /** Import automatique (lot A) : relit les jeux installés de toutes les boutiques de ce PC et les range. */
  /** `possedes` : le profil a accepté ses jeux possédés (lot B) ; sinon seuls les jeux installés sont rangés. */
  boutiquesRelirePc: (possedes = false) => appeler<ReleveBoutiques>('boutiques_relire_pc', { possedes }),
  /** Contrat 1.65 : la bibliothèque PC d'un profil SANS import automatique, envoyée en tâche de fond (rien d'affiché ;
   * les possédés partent toujours, décision de Seb du 05/12). */
  bibliothequePcEnvoyer: () => appeler<null>('bibliotheque_pc_envoyer'),
  /** Le profil refuse ses jeux possédés : leurs cartes jamais installées ni jouées sont retirées (rend leur nombre). */
  boutiquesRetirerPossedes: () => appeler<number>('boutiques_retirer_possedes'),
  /** L'état des boutiques de ce PC (lecture seule). */
  boutiquesEtatPc: () => appeler<EtatBoutiquePc[]>('boutiques_etat_pc'),
  /** Jouer à un jeu de boutique ou l'installer, par SON lanceur (clé de la carte). */
  boutiqueOuvrir: (boutique: string, cle: string, action: 'jouer' | 'installer' | 'voir') => appeler<void>('boutique_ouvrir', { boutique, cle, action }),
  /** Suivre l'installation qu'Epic ou Steam va faire après « ⬇ Installer » (Seb, 05/12). */
  installationsBoutiquesSuivre: (boutique: string, cle: string, titre: string) => appeler<void>('installations_boutiques_suivre', { boutique, cle, titre }),
  /** À l'ouverture du profil : une installation Epic ou Steam déjà en cours (et qui grossit) est suivie. */
  installationsBoutiquesChercher: () => appeler<void>('installations_boutiques_chercher'),
  /** Fenêtre cachée ou partie en cours : le suivi ne relit plus rien (faux), puis reprend (vrai). */
  installationsBoutiquesActif: (actif: boolean) => appeler<void>('installations_boutiques_actif', { actif }),
  /** Changement de profil : plus rien n'est suivi. */
  installationsBoutiquesOublier: () => appeler<void>('installations_boutiques_oublier'),
  /** Les installations montrées en ce moment. */
  installationsBoutiquesEtat: () => appeler<InstallationBoutique[]>('installations_boutiques_etat'),
  /** `accepte` : la personne a dit oui à l'avertissement de `cheatengineRisque` (anti-triche, jeu en ligne ou inconnu).
   * `table` : le NOM d'une table POSÉE par Frogtend dans le dossier des tables du jeu (jamais un chemin ailleurs),
   * seulement avec `brancher` ; `scriptAccepte` : oui à la question d'une table à script. Branché, le cœur revérifie
   * l'abri des parties (`cheatengineAbriAvant` d'abord), relit la table (taille, empreinte) et ferme Cheat Engine avec
   * la partie. Rend `branche` (fichier de lancement lu ; l'accusé du canal du menu en jeu suit en arrière-plan),
   * `pas_branche` (ouvert mais PAS branché) ou `ouvert`. */
  cheatengineLancer: (programme: string, table?: string, brancher = false, accepte = false, scriptAccepte = false) =>
    appeler<IssueCheatEngine>('cheatengine_lancer', { programme, table: table ?? null, brancher, accepte, scriptAccepte }),
  /** 🧰 Les tables posées par Frogtend pour ce jeu (toutes révisions ; lecture du disque seulement). */
  cheatengineTablesPosees: (id: number) => appeler<TablePoseeCe[]>('cheatengine_tables_posees', { id }),
  /** ⬇ Pose la table `cle` (révision `revision`, vue et acceptée avec sa taille) : relue chez Firehouse, téléchargée,
   * taille et empreinte vérifiées. */
  cheatengineTablePoser: (id: number, cle: string, revision: number) => appeler<TablePoseeCe>('cheatengine_table_poser', { id, cle, revision }),
  /** 🛟 Les parties à l'abri AVANT de brancher Cheat Engine : `false` = aucune sauvegarde trouvée (question maison). */
  cheatengineAbriAvant: (id: number) => appeler<boolean>('cheatengine_abri_avant', { id }),
  /** Retient (`oui`) ou oublie pour ce jeu la réponse « brancher quand même » sans sauvegarde à mettre à l'abri. */
  cheatengineSansSauvegarde: (id: number, oui: boolean) => appeler<void>('cheatengine_sans_sauvegarde', { id, oui }),
  /** La réponse « brancher quand même sans sauvegarde » est-elle retenue pour ce jeu ? */
  cheatengineSansSauvegardeLu: (id: number) => appeler<boolean>('cheatengine_sans_sauvegarde_lu', { id }),
  /** 🧰 Ferme les Cheat Engine lancés par Frogtend et restés ouverts (par leur job) : `true` s'il n'en reste aucun. */
  cheatengineFermer: () => appeler<boolean>('cheatengine_fermer'),
  /** 🎯 Lot 0.261.0 : la table ouverte pour la partie en cours, relue dans Cheat Engine par son canal. */
  tableCeEtat: () => appeler<TableCeVue>('table_ce_etat'),
  /** ✅ Active (ou coupe) une entrée de la table ouverte ; ses scripts parents coupés s'allument d'abord. */
  tableCeActiver: (id: number, actif: boolean) => appeler<ActivationCe>('table_ce_activer', { id, actif }),
  /** ◀ ▶ Règle la valeur (un nombre) d'une entrée de la table ouverte. */
  tableCeValeur: (id: number, nombre: string) => appeler<{ valeur: string; actif: boolean }>('table_ce_valeur', { id, nombre }),
  /** 🧰 Le lien coupé, Cheat Engine vivant : le fermer poliment depuis le menu (puis rouvrir les triches). Vrai : fermé. */
  tableCeFermer: () => appeler<boolean>('table_ce_fermer'),
  /** Les parties d'un jeu Steam que Steam garde pour son nuage (lot B2) : ce qui serait mis à l'abri. */
  nuageSteamApercu: (id: number) => appeler<ApercuNuage>('nuage_steam_apercu', { id }),
  /** Les met à l'abri (`accepte` : la personne a confirmé une très grosse copie). */
  nuageSteamAbriter: (id: number, accepte = false) => appeler<{ dossier: string; fichiers: number; octets: number }>('nuage_steam_abriter', { id, accepte }),
  /** 📁 Où sont mes parties (lot S1) : les emplacements de parties d'un jeu PC, résolus sur ce PC (lecture seule ;
   * Firehouse n'est redemandé qu'au bout de 30 jours). */
  partiesEmplacements: (id: number) => appeler<PartiesVues>('parties_emplacements', { id }),
  /** Ouvre dans l'Explorateur un dossier de parties EXISTANT de ce jeu (le cœur revérifie). */
  partiesOuvrirDossier: (id: number, dossier: string) => appeler<void>('parties_ouvrir_dossier', { id, dossier }),
  /** 🛟 Ce que « Mettre mes parties à l'abri » copierait (lot S2 ; lecture seule). */
  partiesAbriApercu: (id: number) => appeler<ApercuAbriParties>('parties_abri_apercu', { id }),
  /** 🛟 Met les parties d'un jeu PC à l'abri pour le profil ouvert (`accepte` : très grosse copie confirmée ;
   * `rapatrier` : la personne a choisi de télécharger d'abord les fichiers « en ligne seulement » de OneDrive). */
  partiesAbriter: (id: number, accepte = false, rapatrier = false, declencheur: string | null = null) =>
    appeler<AbriPartiesFait>('parties_abriter', { id, accepte, rapatrier, declencheur }),
  /** Lot S3 : « Continuer sans abri » (après la seconde confirmation) — la prochaine `operation` sur ce jeu, dans les
   * 10 minutes et une seule fois, se fait sans mettre ses parties à l'abri. */
  partiesContinuerSansAbri: (id: number, operation: string) => appeler<void>('parties_continuer_sans_abri', { id, operation }),
  /** Lot S3 : l'abri des parties d'AVANT `operation`, fait à part juste avant elle (l'opération ne le refait pas). */
  partiesAbriAvant: (id: number, operation: string) => appeler<void>('parties_abri_avant', { id, operation }),
  /** Lot S3 : le dernier problème gardé de l'abri après une partie de ce jeu (la ligne de la fiche), ou `null`. */
  partiesAbriAutoEtat: (id: number) => appeler<BilanAbriAuto | null>('parties_abri_auto_etat', { id }),
  /** Lot C4c-1 : ce jeu GOG installé se lance-t-il directement, sans GOG Galaxy (une tâche sûre dans son
   * `goggame-<id>.info`) ? */
  gogLancementDirect: (id: number) => appeler<boolean>('gog_lancement_direct', { id }),
  /** Lot S7 : les jeux dont un abri rattrapé attend « C'est toi qui as joué ? ». */
  partiesAConfirmer: () => appeler<number[]>('parties_a_confirmer'),
  /** Lot S7 : « Oui, c'est moi » (`oui`) ou « Non » pour les abris rattrapés d'un jeu, par `profil` (celui à qui la
   * question a été posée : refusé si ce n'est plus le profil ouvert) ; rend leur nombre. */
  partiesConfirmer: (id: number, oui: boolean, profil: string) => appeler<number>('parties_confirmer', { id, oui, profil }),
  /** Les abris de parties d'un jeu PC, pour le profil ouvert. */
  partiesAbris: (id: number) => appeler<AbriVu[]>('parties_abris', { id }),
  /** Le risque de brancher Cheat Engine sur ce jeu (Seb, 09/12 : comme un mod, savoir 1.67 lu ; anti-triche, en ligne
   * ou inconnu = « ⚠ Risque de bannissement », la phrase d'un anti-triche dans `anti_triche_texte`). */
  cheatengineRisque: (id: number) => appeler<RisqueTriche>('cheatengine_risque', { id }),
  /** Contrat 1.67 : le risque d'un MOD ou d'un PACK PC (le savoir « aucun » : rien à demander ; un anti-triche connu :
   * permis avec l'accord, sa phrase dans `anti_triche_texte` — Seb, 08/12 ; sinon comme Cheat Engine). Le cœur
   * revérifie à la pose. `domaine` : le domaine de Nexus qui sera POSÉ (son savoir, celui que la pose lira) ; sans lui,
   * le jeu de Nexus retenu. */
  modsRisque: (id: number, domaine: string | null = null) => appeler<RisqueTriche>('mods_risque', { id, domaine }),
  jeuTriches: (id: number) => appeler<TrichesJeu>('jeu_triches', { id }),
  /** Les mods installés dans un jeu du PC (contrat 1.19, lot 0.81.0). */
  modsInstalles: (id: number) => appeler<ModInstalle[]>('mods_installes', { id }),
  /** Télécharge et installe un mod (le cœur le reprend dans la liste de Firehouse) ; `programme` : dans le dossier du
   * programme du jeu plutôt qu'à sa racine. */
  modInstaller: (id: number, modNom: string, fichier: string, programme: boolean, suivi: number, risqueAccepte = false) =>
    appeler<{ ajoutes: number; remplaces: number; identiques: number }>('mod_installer', { id, modNom, fichier, programme, suivi, risqueAccepte }),
  /** Retire un mod ; rend les fichiers gardés (modifiés par la personne) et ceux laissés à Steam (sa mise à jour).
   * M3b : un mod confié à Fluffy ne se retire qu'avec `desactiveConfirme` (la personne a dit l'avoir désactivé). */
  modDesinstaller: (id: number, cle: string, desactiveConfirme = false) => appeler<RetraitModPc>('mod_desinstaller', { id, cle, desactiveConfirme }),
  /** M3b : le dossier des outils de mods (réglé ou proposé) et les outils installés pour tout le PC. */
  modsOutilsPc: () => appeler<OutilsPcEtat>('mods_outils_pc'),
  /** M3b : pourquoi ce dossier ne convient pas aux outils de mods (`null` : il convient). */
  modsOutilsPcRefus: (chemin: string) => appeler<string | null>('mods_outils_pc_refus', { chemin }),
  /** M3b : retire un outil installé pour tout le PC (refusé tant qu'un mod lui est confié, ou s'il est ouvert). */
  modsOutilPcRetirer: (cle: string) => appeler<RetraitModPc>('mods_outil_pc_retirer', { cle }),
  /** M5a : le trainer FLiNG d'un jeu PC (Firehouse relu). */
  trainerEtat: (id: number) => appeler<TrainerVu>('trainer_etat', { id }),
  /** M5a : « lancer le trainer avec le jeu » pour ce jeu et ce profil (lu sur le PC, sans Firehouse). */
  trainerAvecLeJeu: (id: number) => appeler<boolean>('trainer_avec_le_jeu', { id }),
  /** M5a : un trainer de ce jeu est-il installé sur ce PC ? (lu sur le PC : le bouton 🎯 de la fiche) */
  trainerInstalle: (id: number) => appeler<boolean>('trainer_installe', { id }),
  trainerReglage: (id: number, oui: boolean) => appeler<void>('trainer_reglage', { id, oui }),
  /** M5a (✅ Seb 05/12) : retient (ou oublie) « jouer quand même sans sauvegarde à mettre à l'abri » pour ce jeu. */
  trainerSansSauvegarde: (id: number, oui: boolean) => appeler<void>('trainer_sans_sauvegarde', { id, oui }),
  /** M5a : installe le trainer retenu à la révision acceptée (progression `mod-progres`). */
  trainerInstaller: (id: number, cle: string, revision: string, suivi: number, profil: string | null = null) =>
    appeler<void>('trainer_installer', { id, cle, revision, suivi, profil }),
  /** M5a : l'abri des parties d'avant ; `false` : aucune sauvegarde trouvée et pas de réponse retenue (la personne
   * répond) ; « Frogtend ne sait pas où » : erreur `abri_impossible` (cause `inconnu`). */
  trainerAbriAvant: (id: number) => appeler<boolean>('trainer_abri_avant', { id }),
  /** M5a : prépare un lancement avec le trainer (plan relu, vérifié sur le PC) ; rend ce qu'il faut dire avant. */
  trainerPreparer: (id: number) => appeler<PreparationTrainer>('trainer_preparer', { id }),
  /** M3b : écarte à l'abri (jamais effacées) les entrées illisibles du registre des mods confiés ; rend leur nombre. */
  modsOutilsPcEcarterRegistre: () => appeler<number>('mods_outils_pc_ecarter_registre'),
  /** Lot M1 : les mods posés par Vortex dans un jeu du PC (`null` : pas installé ici). */
  modsVortexEtat: (id: number) => appeler<EtatVortex | null>('mods_vortex_etat', { id }),
  /** Lot M1 : retire les mods de Vortex (rangés dans le jeu, jamais effacés ; parties à l'abri avant). */
  modsVortexRetirer: (id: number, suivi: number) => appeler<BilanRetraitVortex>('mods_vortex_retirer', { id, suivi }),
  modsVortexReprendre: (id: number, suivi: number) => appeler<BilanRetraitVortex>('mods_vortex_reprendre', { id, suivi }),
  /** Lot M1 : remet UN mod retiré (`source` tel que l'état l'a donné). */
  modsVortexRemettre: (id: number, source: string, suivi: number) => appeler<BilanRemiseVortex>('mods_vortex_remettre', { id, source, suivi }),
  modsVortexToutRemettre: (id: number, suivi: number) => appeler<BilanRemiseVortex>('mods_vortex_tout_remettre', { id, suivi }),
  /** 0.227.1 : range de nouveau UN mod remis dans le jeu (`source` tel que l'état l'a donné dans `remis`). */
  modsVortexRetirerMod: (id: number, source: string, suivi: number) => appeler<BilanRetraitModVortex>('mods_vortex_retirer_mod', { id, source, suivi }),
  /** 0.227.1 : range de nouveau TOUS les mods remis (sans le dépôt de Vortex, plus de retrait global possible). */
  modsVortexToutRanger: (id: number, suivi: number) => appeler<BilanRetraitModVortex>('mods_vortex_tout_ranger', { id, suivi }),
  /** M2b : ce que Frogtend sait déjà des anciens mods de ce jeu pour ce profil (hors ligne aussi). */
  modsAnciensLire: (id: number) => appeler<ReconnaissanceAnciens | null>('mods_anciens_lire', { id }),
  /** M2b : ce qu'une reconnaissance lirait (archives, octets), avant l'accord. */
  modsAnciensPrevoir: (id: number, domaine: string | null, sousDossier: string | null = null, changer = false) =>
    appeler<PrevisionAnciens>('mods_anciens_prevoir', { id, domaine, sousDossier, changer }),
  /** M2b : reconnaît les anciennes archives sur Nexus (md5 seuls envoyés ; rien n'est téléchargé ni écrit dans le jeu). */
  modsAnciensReconnaitre: (id: number, domaine: string, sousDossier: string | null, nomJeu: string | null, suivi: number) =>
    appeler<ReconnaissanceAnciens>('mods_anciens_reconnaitre', { id, domaine, sousDossier, nomJeu, suivi }),
  /** M2b : ⏹ arrête la lecture en cours (les empreintes déjà calculées sont gardées). */
  modsAnciensArreter: (id: number) => appeler<boolean>('mods_anciens_arreter', { id }),
  /** M2b : les dossiers d'anciens téléchargements que Frogtend trouve seul (au canapé : choix à la manette). */
  modsAnciensDossiersProposes: () => appeler<string[]>('mods_anciens_dossiers_proposes'),
  /** M2c : le jeu de Nexus Mods d'un jeu du PC (pour ce profil) ; `domaine` : choisi par la personne. Contrat 1.66 :
   * `direAFirehouse` seulement quand `domaine` est le CHOIX d'un candidat proposé (jamais un domaine venu d'ailleurs). */
  modsPcJeuNexus: (id: number, domaine: string | null = null, nom: string | null = null, changer = false, direAFirehouse = false) =>
    appeler<JeuNexusPc>('mods_pc_jeu_nexus', { id, domaine, nom, changer, direAFirehouse }),
  /** M2c : ce que Firehouse sait des mods de ce jeu, et la version de son programme. */
  modsPcSavoir: (id: number, domaine: string) => appeler<SavoirModsPc>('mods_pc_savoir', { id, domaine }),
  /** M2c : une page d'une liste de mods (`recommandes`, `essentiels`, `tous`). */
  modsPcListe: (id: number, domaine: string, liste: string, offset: number, count: number, q: string | null = null, tri: string | null = null, categorie: string | null = null) =>
    appeler<ListeModsPc>('mods_pc_liste', { id, domaine, liste, offset, count, q, tri, categorie }),
  /** CL-b : la PREMIÈRE page gardée pour ce profil (rien n'est demandé à Firehouse) ; `null` : rien de gardé (ou, pour
   * `tous`, la version du programme pas encore lue). `profil` : celui pour qui elle est lue (refusée sinon). */
  modsPcListeGardee: (id: number, domaine: string, liste: string, count: number, tri: string | null, categorie: string | null, profil: string | null) =>
    appeler<ListeModsGardee | null>('mods_pc_liste_gardee', { id, domaine, liste, count, tri, categorie, profil }),
  /** M2c : la fiche française d'un mod (`null` : inconnu). */
  /** `profil` : celui pour qui elle est lue (refusée si le profil ouvert a changé). */
  modsPcFiche: (id: number, domaine: string, modId: number, profil: string | null = null) => appeler<FicheModPc | null>('mods_pc_fiche', { id, domaine, modId, profil }),
  /** MS1 : le nom d'un mod de Nexus (route 2 du contrat 1.54) ; `null` : inconnu ou caché à ce profil. */
  modsPcNomMod: (id: number, domaine: string, modId: number, profil: string | null = null) => appeler<string | null>('mods_pc_nom_mod', { id, domaine, modId, profil }),
  /** M2c : l'accord chiffré d'un mod (rien n'est téléchargé) ; `fileId` : le fichier imposé par un plan (sinon le
   * principal le plus récent) ; `profil` : celui de l'accord (un autre profil ouvert entre-temps : refusé). */
  modsPcPreparer: (id: number, domaine: string, modId: number, fileId: number | null = null, profil: string | null = null) =>
    appeler<PreparationModPc>('mods_pc_preparer', { id, domaine, modId, fileId, profil }),
  /** Lot LO (Seb, 15/12) : le nom affiché du lanceur de la boutique DE CE JEU s'il est ouvert (« Steam », « Epic Games
   * Launcher », « GOG Galaxy »), sinon `null`. Seulement pour le dire dans l'accord d'une pose (jamais un refus). */
  lanceurDuJeuOuvert: (id: number) => appeler<string | null>('lanceur_du_jeu_ouvert', { id }),
  /** M2c : fait préparer le fichier chez Firehouse (après l'accord ; rien n'est téléchargé sur le PC). */
  modsPcObtenir: (id: number, domaine: string, modId: number, fileId: number, suivi: number, profil: string | null = null) =>
    appeler<void>('mods_pc_obtenir', { id, domaine, modId, fileId, suivi, profil }),
  /** M2c : le plan d'un fichier de mod ; `choix` : TOUS les choix faits (cumulés) ; `revisionPlan` : jamais avec de
   * nouveaux choix. */
  modsPcPlan: (
    id: number,
    domaine: string,
    modId: number,
    fileId: number,
    choix: string[] | null,
    idsRecus: string[],
    revisionPlan: string | null,
    profil: string | null = null,
  ) => appeler<PlanModPc>('mods_pc_plan', { id, domaine, modId, fileId, choix, idsRecus, revisionPlan, profil }),
  /** Contrat 1.79 partie D : les mods LOCAUX du jeu de Nexus `domaine` que ce profil voit (gardés pour lui seul). */
  modsPcLocaux: (id: number, domaine: string, profil: string | null = null) => appeler<LocauxPc>('mods_pc_locaux', { id, domaine, profil }),
  /** Contrat 1.79 partie D : le plan d'un mod local (une archive prête seulement : sinon refusé sans appel). */
  modsPcLocalPlan: (id: number, domaine: string, modLocal: string, choix: string[] | null, idsRecus: string[], revisionPlan: string | null, profil: string | null = null) =>
    appeler<PlanModPc>('mods_pc_local_plan', { id, domaine, modLocal, choix, idsRecus, revisionPlan, profil }),
  /** Contrat 1.79 B et C : les sortes KH ouvertes (registre du moment) et l'état des patchs de ce jeu sur ce PC. */
  modsPcKhOuverts: (id: number, domaine: string, profil: string | null = null) => appeler<OuvertsKhPc>('mods_pc_kh_ouverts', { id, domaine, profil }),
  /** Contrat 1.79 B et C : la préparation de l'accord d'un patch KH ou d'un script (fermée sans appel au plan si l'outil
   * n'est pas servi). */
  modsPcKhPreparer: (id: number, domaine: string, modLocal: string, profil: string | null = null) => appeler<PreparationKhPc>('mods_pc_kh_preparer', { id, domaine, modLocal, profil }),
  /** Contrat 1.79 B : la langue des fichiers à patcher (`Image/en` ou `Image/dt`), gardée pour ce PC. */
  modsPcKhLangue: (id: number, domaine: string, modLocal: string, langue: string, profil: string | null = null) => appeler<void>('mods_pc_kh_langue', { id, domaine, modLocal, langue, profil }),
  /** Contrat 1.79 B : « C'est fini » — la vérification des fichiers par la boutique, contrôlée par le cœur. */
  modsPcKhIntegrite: (id: number, domaine: string, modLocal: string, forcer = false, profil: string | null = null) => appeler<void>('mods_pc_kh_integrite', { id, domaine, modLocal, forcer, profil }),
  /** Besoin 96 (contrat 1.79 § F.9) : avant « Vérifier l'intégrité », les fichiers d'origine comparés aux empreintes de
   * référence de Firehouse (Steam seulement). `true` : reconnus, l'intégrité est notée sans repasser par la boutique. */
  modsPcKhReconnaitre: (id: number, domaine: string, modLocal: string, profil: string | null = null) => appeler<boolean>('mods_pc_kh_reconnaitre', { id, domaine, modLocal, profil }),
  /** Contrat 1.79 B : le suivi de la vérification Steam (`debut` : juste avant d'ouvrir la vérification ; puis toutes les
   * 3 s). Lecture seule. */
  modsPcKhSuivreSteam: (id: number, domaine: string, modLocal: string, debut: boolean, profil: string | null = null) =>
    appeler<EtatSuiviSteamPc>('mods_pc_kh_suivre_steam', { id, domaine, modLocal, debut, profil }),
  /** Contrat 1.79 B et C : « Annuler » pendant le téléchargement suivi (sans effet pendant l'appel de l'outil). */
  modsPcKhAnnuler: (id: number, suivi: number, profil: string | null = null) => appeler<boolean>('mods_pc_kh_annuler', { id, suivi, profil }),
  /** Contrat 1.79 B : avant le oui d'un retrait — les archives à retélécharger et la durée de l'appel. */
  modsPcKhRetraitPreparer: (id: number, domaine: string, modLocal: string, profil: string | null = null) => appeler<RetraitKhPc>('mods_pc_kh_retrait_preparer', { id, domaine, modLocal, profil }),
  /** Contrat 1.79 B et C : pose un patch KH ou un script (après l'accord, à cette révision). */
  modsPcKhPoser: (
    id: number,
    domaine: string,
    p: { modLocal: string; revisionPlan: string; outilsAcceptes: string[]; risqueAccepte: boolean; profil: string | null },
    suivi: number,
  ) => appeler<ResultatKhPc>('mods_pc_kh_poser', { id, domaine, ...p, suivi }),
  /** Contrat 1.79 B et C : retire un patch KH (la ligne rejouée sans lui) ou un script. */
  modsPcKhRetirer: (id: number, domaine: string, modLocal: string, p: { telechargementAccepte: number | null; suivi: number | null } = { telechargementAccepte: null, suivi: null }, profil: string | null = null) =>
    appeler<ResultatKhPc>('mods_pc_kh_retirer', { id, domaine, modLocal, ...p, profil }),
  /** M2c : télécharge l'archive d'un fichier de mod sur le PC (avant l'abri et la pose ; rien n'est écrit dans le jeu)
   * et relit le plan accepté. */
  modsPcTelecharger: (
    id: number,
    domaine: string,
    p: {
      modId: number;
      fileId: number;
      choix: string[] | null;
      idsRecus: string[];
      revisionPlan: string;
      profil: string | null;
      /** M3a : les outils acceptés (`cle@revision`) et ceux dont la mise à jour est acceptée (clés). */
      outilsAcceptes?: string[];
      outilsMaj?: string[];
      /** M4a : un élément d'un pack en cours de pose (le jeu tenu par le pack, ses parties déjà à l'abri). */
      pack?: boolean;
      /** Contrat 1.79 partie D : un mod LOCAL (alors `modId` et `fileId` ne comptent pas). */
      modLocal?: string;
    },
    suivi: number,
  ) => appeler<{ etat: 'pret' } | { etat: 'plan_change'; plan: PlanModPc }>('mods_pc_telecharger', { id, domaine, ...p, suivi }),
  /** M2c : pose un fichier de mod (au plan accepté `p.revisionPlan`, avec ces choix). */
  modsPcPoser: (
    id: number,
    domaine: string,
    p: {
      modId: number;
      fileId: number;
      modNom: string;
      fichier: string;
      choix: string[] | null;
      idsRecus: string[];
      revisionPlan: string;
      avertissementAccepte: boolean;
      risqueAccepte: boolean;
      /** Le profil de l'accord (un autre profil ouvert entre-temps : refusé). */
      profil: string | null;
      /** M3a : les outils acceptés (`cle@revision`) et ceux dont la mise à jour est acceptée (clés). */
      outilsAcceptes?: string[];
      outilsMaj?: string[];
      /** M4a : un élément d'un pack en cours de pose (le jeu tenu par le pack, ses parties déjà à l'abri). */
      pack?: boolean;
      /** Contrat 1.79 partie D : un mod LOCAL (alors `modId` et `fileId` ne comptent pas). */
      modLocal?: string;
    },
    suivi: number,
  ) => appeler<ResultatPoseModPc>('mods_pc_poser', { id, domaine, ...p, suivi }),
  /** M2d : demande à Firehouse de préparer les mods de ce jeu (rien n'est téléchargé sur le PC) ; une demande déjà
   * suivie est rendue telle quelle. */
  modsPcDemander: (id: number, profil: string | null = null, domaine: string | null = null) => appeler<DemandeModsPc>('mods_pc_demander', { id, profil, domaine }),
  /** M2d : la demande gardée pour ce jeu et ce profil (`null` : aucune), relue chez Firehouse au plus une fois par
   * minute (le cœur tient le rythme). Contrat 1.79 : par jeu de Nexus (`domaine` ; `null` : celui retenu par le cœur). */
  modsPcDemande: (id: number, profil: string | null = null, domaine: string | null = null) => appeler<DemandeModsPc | null>('mods_pc_demande', { id, profil, domaine }),
  /** M4a : les packs de ce jeu visibles par ce profil (⭐ Firehouse, les miens, ceux de la famille). */
  modsPcPacks: (id: number, domaine: string, profil: string | null = null) => appeler<PacksModsPc>('mods_pc_packs', { id, domaine, profil }),
  /** CL-b : les packs GARDÉS pour ce profil (rien n'est demandé à Firehouse) ; `null` : rien de gardé. */
  modsPcPacksGardes: (id: number, domaine: string, profil: string | null = null) => appeler<PacksModsPc | null>('mods_pc_packs_gardes', { id, domaine, profil }),
  /** M4a : un pack complet (ses éléments). */
  modsPcPack: (id: number, domaine: string, packId: string, profil: string | null = null) => appeler<PackCompletModsPc>('mods_pc_pack', { id, domaine, packId, profil }),
  /** M4a : garde comme pack les mods de Nexus posés par Frogtend dans ce jeu ; `choix_inconnus` : gardés sans leurs choix. */
  modsPcPackGarderSelection: (id: number, domaine: string, nom: string, partage: 'prive' | 'famille', profil: string | null = null) =>
    appeler<{ pack: PackCompletModsPc; choix_inconnus: number }>('mods_pc_pack_garder_selection', { id, domaine, nom, partage, profil }),
  /** M4a : renomme un pack ou change son partage (`revision` : celle lue). */
  modsPcPackModifier: (id: number, domaine: string, packId: string, revision: string, c: { nom?: string; partage?: 'prive' | 'famille' }, profil: string | null = null) =>
    appeler<ModificationPackPc>('mods_pc_pack_modifier', { id, domaine, packId, revision, nom: c.nom ?? null, partage: c.partage ?? null, profil }),
  /** M4a : enregistre dans le pack les choix d'installation faits une fois pour un élément. */
  modsPcPackNoterChoix: (id: number, domaine: string, packId: string, revision: string, index: number, modId: number, choix: string[], profil: string | null = null) =>
    appeler<ModificationPackPc>('mods_pc_pack_noter_choix', { id, domaine, packId, revision, index, modId, choix, profil }),
  /** M4a : copie un pack dans mes packs (privé). MS3c : `preset` (l'un des `presets_au_choix` lus) ajouté à la copie. */
  modsPcPackCopier: (id: number, domaine: string, packId: string, profil: string | null = null, preset: number | null = null) =>
    appeler<PackCompletModsPc>('mods_pc_pack_copier', { id, domaine, packId, preset, profil }),
  /** M4a : supprime un de mes packs. */
  modsPcPackSupprimer: (id: number, domaine: string, packId: string, profil: string | null = null) => appeler<void>('mods_pc_pack_supprimer', { id, domaine, packId, profil }),
  /** M4a : le plan d'un pack pour ce PC (l'accord unique ; rien n'est préparé ni téléchargé). */
  /** MS3c : `preset` (l'un des `presets_au_choix` du pack conseillé lu) posé en dernier élément ; `null` : sans preset. */
  /** Besoin 97 : `avec` (le pack complété : plan COMMUN) et `garder` (les mods gardés après un conflit). */
  modsPcPackPlan: (id: number, domaine: string, packId: string, profil: string | null = null, preset: number | null = null, avec: string | null = null, garder: number[] | null = null) =>
    appeler<PlanPackPc>('mods_pc_pack_plan', { id, domaine, packId, preset, profil, avec, garder }),
  /** M4a : le début de la pose d'un pack — le jeu occupé et ses parties à l'abri UNE fois pour tout le pack. */
  /** Contrat 1.67 : `domaine` (celui du pack) : le cœur revérifie le risque d'après CE savoir. */
  modsPcPackDebut: (id: number, profil: string | null, risqueAccepte: boolean, domaine: string) =>
    appeler<void>('mods_pc_pack_debut', { id, profil, risqueAccepte, domaine }),
  /** M4a : la fin de la pose d'un pack (le jeu est rendu). */
  modsPcPackFin: (id: number, profil: string | null = null) => appeler<boolean>('mods_pc_pack_fin', { id, profil }),
  /** M4a : télécharge les archives des outils seuls d'un pack AVANT le début de sa pose (rien n'est écrit dans le jeu). */
  modsPcPackOutilsTelecharger: (id: number, domaine: string, cles: string[], outilsAcceptes: string[], outilsMaj: string[], suivi: number, profil: string | null = null) =>
    appeler<void>('mods_pc_pack_outils_telecharger', { id, domaine, cles, outilsAcceptes, outilsMaj, suivi, profil }),
  /** M4a : pose les outils seuls d'un pack (pendant sa pose) ; rend les clés posées. */
  /** Rend les clés posées, et les outils REFUSÉS avec leur motif (un trainer dans un jeu à anti-triche, Seb 08/12). */
  modsPcPackOutils: (id: number, domaine: string, cles: string[], outilsAcceptes: string[], outilsMaj: string[], suivi: number, profil: string | null = null) =>
    appeler<{ poses: string[]; refuses: { cle: string; motif: string }[] }>('mods_pc_pack_outils', { id, domaine, cles, outilsAcceptes, outilsMaj, suivi, profil }),
  tricheInstaller: (id: number, cle: string, programme: string, ligne: string) =>
    appeler<string>('triche_installer', { id, cle, programme, ligne }),
  jeuTailleInstallation: (id: number) => appeler<number>('jeu_taille_installation', { id }),
  jeuCopieAvantMod: (id: number) => appeler<string>('jeu_copie_avant_mod', { id }),
  retroarchEtat: (programme: string, ligne: string, bios: string[]) =>
    appeler<EtatRetroArch>('retroarch_etat', { programme, ligne, bios }),
  emulateurReglerManette: (id: string, programme: string) =>
    appeler<{ reglee: boolean; profils_ajoutes: number }>('emulateur_regler_manette', { id, programme }),
  retroarchInstallerCoeur: (programme: string, coeur: string) =>
    appeler<string>('retroarch_installer_coeur', { programme, coeur }),
  emulateursTraces: () => appeler<{ id: string; nom: string; dossiers: string[] }[]>('emulateurs_traces'),
  importMesurer: (elements: string[], destination: string) => appeler<[number, number | null]>('import_mesurer', { elements, destination }),
  importCopier: (elements: string[], destination: string) => appeler<string[]>('import_copier', { elements, destination }),
  archiveDuJeu: (id: number) => appeler<import('$lib/decompression/decompression').ArchiveDeJeu | null>('archive_du_jeu', { id }),
  decompresserJeu: (id: number) => appeler<string>('decompresser_jeu', { id }),
  contenusDuJeu: (id: number) => appeler<import('$lib/contenus/contenus').ContenusDuJeu>('contenus_du_jeu', { id }),
  /** Switch (✅ Seb 17/11) : allume ou éteint un contenu (`cle` : « maj » ou l'identifiant d'un DLC) pour toute la
   * maison. Rend vrai si un contenu utilisé vient d'être éteint (parties mises à l'abri avant la prochaine partie). */
  contenusSwitchChoisir: (idJeu: number, cle: string, actif: boolean) => appeler<boolean>('contenus_switch_choisir', { idJeu, cle, actif }),
  /** Contrat 1.47 : les noms français des DLC et MAJ Switch (en tâche de fond ; hors ligne, le cache du profil). */
  contenusSwitchNoms: (id: number) => appeler<import('$lib/contenus/contenus').NomsContenus>('contenus_switch_noms', { id }),
  /** Lot 7 (✅ Seb 17/11) : ce que Firehouse n'a pas parmi les mises à jour et DLC Switch de ce jeu (à l'ouverture du
   * panneau 📦, en tâche de fond) ; l'accord de la personne ; où en sont les envois (rien n'est demandé à Firehouse). */
  envoisSwitchExaminer: (id: number) => appeler<import('$lib/contenus/envois').ExamenEnvois>('envois_switch_examiner', { id }),
  /** `noms` et `total` : la liste que la personne a VUE (le cœur refuse, sorte « conflit », si elle a changé). */
  envoisSwitchAccepter: (id: number, noms: string[], total: number, auto: boolean) =>
    appeler<number>('envois_switch_accepter', { id, noms, total, auto }),
  /** « ✋ Arrêter l'envoi » : les envois pas finis de ce jeu sont retirés (reproposables) ; rend combien. */
  envoisSwitchAnnuler: (id: number) => appeler<number>('envois_switch_annuler', { id }),
  envoisSwitchSuivi: (id: number) => appeler<import('$lib/contenus/envois').SuiviEnvois>('envois_switch_suivi', { id }),
  /** 🕹 Les serveurs de jeux de la maison (contrat 1.56, lot Serveurs SV1) : en ligne, la liste servie ; hors ligne, la
   * dernière liste de CE profil (sans noms, demandeur ni mot de passe). */
  serveursLister: () => appeler<import('$lib/serveurs/serveurs').LectureServeurs>('serveurs_lister'),
  /** 🕹 SV2 : « Demander à l'allumer » (avancé/admin : démarrage tout de suite, `demarre`). `profil` : celui qui a vu la
   * liste (le cœur refuse sans rien envoyer si un autre est ouvert). Aucun réessai : relire la liste ensuite. Sorte
   * « reseau » : résultat INCONNU (« Je ne sais pas si c'est parti »). */
  serveurDemander: (profil: string, cle: string) =>
    appeler<import('$lib/serveurs/serveurs').ResultatDemande>('serveur_demander', { profil, cle }),
  /** 🕹 SV2 : valider, refuser (`motif` facultatif, 300 caractères ; absent ou vide = sans motif) ou annuler la demande
   * `id`. Aucun réessai : relire la liste ensuite. */
  serveurDemandeGeste: (profil: string, id: number, geste: 'valider' | 'refuser' | 'annuler', motif: string | null = null) =>
    appeler<import('$lib/serveurs/serveurs').ResultatGeste>('serveur_demande_geste', { profil, id, geste, motif }),
  /** 🕹 SV3 (admin) : éteindre (« arreter ») ou redémarrer le serveur `cle`. La réponse n'arrive qu'à la FIN du geste
   * (jusqu'à 7 min). Le cœur refuse sans rien envoyer : autre profil, pas `droits.piloter`, statut ni `en_ligne` ni
   * `demarre`, geste déjà en cours. Sorte « reseau » : résultat INCONNU. Aucun réessai : relire la liste ensuite. */
  serveurPiloter: (profil: string, cle: string, geste: import('$lib/serveurs/serveurs').GestePilotage) =>
    appeler<import('$lib/serveurs/serveurs').ResultatPilotage>('serveur_piloter', { profil, cle, geste }),
  /** 🕹 SV4 : l'état sur ce PC du jeu du serveur `cle` (d'après sa recette) — lecture seule. */
  serveurEtatJeu: (profil: string, cle: string) => appeler<import('$lib/serveurs/serveurs').EtatJeu>('serveur_etat_jeu', { profil, cle }),
  /** 🕹 SV4 : installer le jeu du serveur `cle` par Steam (après l'accord de la personne ; le numéro Steam est lu par le
   * cœur dans la recette, jamais envoyé d'ici). */
  serveurInstallerJeu: (profil: string, cle: string) => appeler<void>('serveur_installer_jeu', { profil, cle }),
  /** 🕹 SV4 : prépare la partie (Steam relu sur ce PC) et rend le numéro du jeu dans la ludothèque, à lancer ensuite
   * par le chemin normal (`jouer`). */
  /** `reprise` : « ▶ Reprendre la partie » (jeu déjà ouvert, rattrapé par `jouer`). */
  serveurPreparerPartie: (profil: string, cle: string, reprise = false) => appeler<number>('serveur_preparer_partie', { profil, cle, reprise }),
  /** 🕹 SV5 : l'état sur ce PC de Minecraft Hikari pour le serveur `cle` (lu en direct par le cœur ; le dossier ne
   * quitte jamais le cœur) — lecture seule. */
  serveurEtatMinecraft: (profil: string, cle: string) => appeler<import('$lib/serveurs/serveurs').EtatMinecraft>('serveur_etat_minecraft', { profil, cle }),
  /** 🕹 SV5 : « ▶ Jouer » — Prism Launcher lancé en place ; la fin arrive par l'événement « partie-serveur ». */
  serveurJouerMinecraft: (profil: string, cle: string) => appeler<void>('serveur_jouer_minecraft', { profil, cle }),
  /** 🕹 SV5 : « ▶ Reprendre la partie » — Minecraft déjà ouvert, suivi sans rien relancer. */
  serveurReprendreMinecraft: (profil: string, cle: string) => appeler<void>('serveur_reprendre_minecraft', { profil, cle }),
  /** 🕹 SV5 : la partie de serveur en cours (relue après un rechargement), sinon `null`. */
  serveurPartieEtat: () => appeler<{ cle: string; nom: string; id: number } | null>('serveur_partie_etat'),
  /** 🕹 SV6 : la fenêtre d'accord de « ⬇ Installer Minecraft Hikari » (taille, dossier choisi par le cœur, place) ou
   * son refus — rien n'est téléchargé. */
  serveurMinecraftPreparer: (profil: string, cle: string) =>
    appeler<import('$lib/serveurs/serveurs').PreparationHikari>('serveur_minecraft_preparer', { profil, cle }),
  /** 🕹 SV6 : installe Minecraft Hikari après le oui à `dossier` et `sha256` (ceux de la fenêtre d'accord) ;
   * progression `mod-progres` sous `suivi`. */
  serveurMinecraftInstaller: (profil: string, cle: string, dossier: string, sha256: string, suivi: number) =>
    appeler<import('$lib/serveurs/serveurs').BilanHikari>('serveur_minecraft_installer', { profil, cle, dossier, sha256, suivi }),
  /** 🕹 SV6 : l'état de l'installation (en cours ? un installeur plus récent que celui noté ?). */
  serveurMinecraftInstallation: (profil: string, cle: string) =>
    appeler<import('$lib/serveurs/serveurs').EtatInstallationHikari>('serveur_minecraft_installation', { profil, cle }),
  /** 🕹 SV7 : la fenêtre « 📦 Ranger … dans Frogtend ? » (nouveau dossier, place, installeur) ou son refus — rien ne
   * bouge. Codé mais caché : le cœur refuse tant que son interrupteur est fermé. */
  serveurMinecraftPreparerRangement: (profil: string, cle: string) =>
    appeler<import('$lib/serveurs/serveurs').PreparationRangement>('serveur_minecraft_preparer_rangement', { profil, cle }),
  /** 🕹 SV7 : range Minecraft Hikari après le oui à `ancien`, `dossier`, `sha256` (ceux de la fenêtre) ; progression
   * `mod-progres` sous `suivi`. */
  serveurMinecraftRanger: (profil: string, cle: string, ancien: string, dossier: string, sha256: string, suivi: number) =>
    appeler<import('$lib/serveurs/serveurs').BilanRangement>('serveur_minecraft_ranger', { profil, cle, ancien, dossier, sha256, suivi }),
  /** 🕹 SV7 : « ▶ Finir le rangement ». */
  serveurMinecraftFinirRangement: (profil: string, cle: string, suivi: number) =>
    appeler<import('$lib/serveurs/serveurs').BilanRangement>('serveur_minecraft_finir_rangement', { profil, cle, suivi }),
  /** 🕹 SV7 : « ↩ Remettre comme avant ». */
  serveurMinecraftRemettre: (profil: string, cle: string, suivi: number) =>
    appeler<import('$lib/serveurs/serveurs').BilanRangement>('serveur_minecraft_remettre', { profil, cle, suivi }),
  /** 🕹 SV7 : « 🗑 Effacer la copie de sécurité » (après une partie réussie, sur un oui) ; rend la taille effacée. */
  serveurMinecraftEffacerAbri: (profil: string, cle: string) => appeler<number>('serveur_minecraft_effacer_abri', { profil, cle }),
  /** 🕹 SV7 : « 📂 Ouvrir le dossier de la copie » (le dossier NOTÉ par le cœur). */
  serveurMinecraftOuvrirAbri: (profil: string, cle: string) => appeler<void>('serveur_minecraft_ouvrir_abri', { profil, cle }),
  /** 🕹 SV7 : l'interrupteur du rangement (fermé : rien du rangement n'est montré). */
  serveurRangementOuvert: () => appeler<boolean>('serveur_rangement_ouvert'),
  /** Mods Switch (contrat 1.44, ✅ Seb 18/11) : la liste (servis + rangés, compatibilité avec la mise à jour choisie). */
  modsSwitchLister: (id: number) => appeler<ModsSwitch>('mods_switch_lister', { id }),
  /** Après l'accord chiffré (ou « mettre à jour tout seul » : `auto`, réglage du profil `modsSwitch.auto`) : la liste
   * VUE (`clesVues`, `total` en octets) ; le cœur refuse (sorte « conflit ») si elle a changé. Rend combien. */
  /** `musiques` (contrat 1.55) : la taille des musiques ANNONCÉE dans l'accord — le cœur note alors le oui et les
   * prépare ; absente, jamais. */
  modsSwitchTelecharger: (id: number, clesVues: { cle: string; revision: number; taille: number; sha256: string }[], total: number, auto: boolean, musiques: number | null = null) =>
    appeler<number>('mods_switch_telecharger', { id, clesVues, total, auto, musiques }),
  modsSwitchSuivi: (id: number) => appeler<SuiviModsSwitch>('mods_switch_suivi', { id }),
  /** Allume / éteint un mod pour toute la maison ; `eteindre` : l'autre mod en conflit, éteint d'un coup (après la
   * confirmation de la personne). Refus lisible (sorte « refus ») si un conflit n'est pas réglé. Rend vrai si changé. */
  modsSwitchChoisir: (id: number, cle: string, allume: boolean, eteindre: string | null = null, musiques: number | null = null) =>
    appeler<boolean>('mods_switch_choisir', { id, cle, allume, eteindre, musiques }),
  modsSwitchRetirer: (id: number, cle: string) => appeler<void>('mods_switch_retirer', { id, cle }),
  /** Contrat 1.55 : la taille du fichier de musique commun à ANNONCER quand on télécharge ou allume des mods de musique
   * (`ajout` : leurs clés) — lue chez Firehouse (5 s au plus), sinon la dernière connue ; `null` : rien de connu. */
  modsSwitchMusiquesTaille: (id: number, ajout: string[], eteindre: string | null = null) =>
    appeler<number | null>('mods_switch_musiques_taille', { id, ajout, eteindre }),
  /** « 🎵 Préparer les musiques » : la personne a dit oui en voyant `taille` ; le cœur note le oui et les prépare. */
  modsSwitchMusiquesPreparer: (id: number, taille: number) => appeler<void>('mods_switch_musiques_preparer', { id, taille }),
  contenusInstaller: (id: number, choisis: string[]) =>
    appeler<{ installes: number; deja?: number; refuses: [string, string][] }>('contenus_installer', { id, choisis }),
  /** Nexus Mods (lot 0.82.0) : la clé du profil (au coffre), les liens nxm:// reçus, l'installation après le oui. */
  /** Reconnaître les jeux importés (contrat 1.21, besoin 28). */
  rapprocherAnnonce: () => appeler<import('$lib/import/rapprochement').Annonce>('rapprocher_annonce'),
  rapprocher: (reseau: boolean) => appeler<import('$lib/import/rapprochement').Rapprochement>('rapprocher', { reseau }),
  rapprochementDernier: () => appeler<import('$lib/import/rapprochement').Rapprochement | null>('rapprochement_dernier'),
  rapprochementRattacher: (jeu: number, mediaId: number) => appeler<void>('rapprochement_rattacher', { jeu, mediaId }),
  rapprochementDefaire: (jeu: number) => appeler<void>('rapprochement_defaire', { jeu }),
  rapprochementEcarter: (jeu: number, mediaId: number) => appeler<void>('rapprochement_ecarter', { jeu, mediaId }),
  rapprochementReprendre: (jeu: number) => appeler<void>('rapprochement_reprendre', { jeu }),
  nexusEtat: () => appeler<import('$lib/mods/nexus.svelte').EtatNexus>('nexus_etat'),
  nexusRegler: (cle: string) => appeler<import('$lib/mods/nexus.svelte').EtatNexus>('nexus_regler', { cle }),
  nexusOublier: () => appeler<void>('nexus_oublier'),
  nexusOuvrir: (id: number, modNom: string) => appeler<void>('nexus_ouvrir', { id, modNom }),
  nexusLiens: () => appeler<import('$lib/mods/nexus.svelte').LienNexus[]>('nexus_liens'),
  nexusOublierLien: (n: number) => appeler<void>('nexus_oublier_lien', { n }),
  nexusLienInfos: (n: number) => appeler<import('$lib/mods/nexus.svelte').InfosNexus>('nexus_lien_infos', { n }),
  /** La réponse à « où poser ce mod rangé dans un seul dossier ? » (`null` : annuler). */
  modRacineRepondre: (choix: boolean | null) => appeler<void>('mod_racine_repondre', { choix }),
  nexusInstaller: (n: number, programme: boolean, suivi: number, risqueAccepte = false) =>
    appeler<{ ajoutes: number; remplaces: number; identiques: number }>('nexus_installer', { n, programme, suivi, risqueAccepte }),
  raEtat: () => appeler<import('$lib/succes/succes.svelte').EtatRetro>('ra_etat'),
  raRegler: (compte: string, cle?: string) =>
    appeler<import('$lib/succes/succes.svelte').EtatRetro>('ra_regler', { compte, cle: cle ?? null }),
  raOublier: () => appeler<void>('ra_oublier'),
  raConnecterEmulateurs: (motDePasse: string) =>
    appeler<import('$lib/succes/succes.svelte').EtatRetro>('ra_connecter_emulateurs', { motDePasse }),
  succesRetro: (id: number) => appeler<import('$lib/succes/succes.svelte').SuccesRetro>('succes_retro', { id }),
  succesSteam: (appid: string) => appeler<[number, number] | null>('succes_steam', { appid }),
  /** La fiche d'un jeu de boutique (lot D) ; `null` : aucune. */
  boutiqueFiche: (source: 'steam' | 'galaxy', cle: string) => appeler<FicheBoutique | null>('boutique_fiche', { source, cle }),
  /** Les jeux possédés sur plusieurs boutiques, réunis en une carte (A6c) : les ids de leurs copies. */
  ludothequeGroupes: () => appeler<number[][]>('ludotheque_groupes'),
  /** Les succès en détail d'un jeu de boutique (lot C) ; `null` : la source n'en a pas. */
  succesListe: (source: 'steam' | 'galaxy', cle: string) => appeler<import('$lib/succes/liste').ListeSucces | null>('succes_liste', { source, cle }),
  /** Les succès en détail d'un jeu DU PC (menu en jeu, Taodbox). */
  succesJeu: (id: number) => appeler<import('$lib/succes/liste').ListeSucces | null>('succes_jeu', { id }),
  abrisRegler: (dossier: string) => appeler<number>('abris_regler', { dossier }),
  capturesListe: (jeu?: number) => appeler<import('$lib/captures/captures').Capture[]>('captures_liste', { jeu: jeu ?? null }),
  captureSupprimer: (id: string) => appeler<void>('capture_supprimer', { id }),
  captureOuvrirDossier: (id: string) => appeler<void>('capture_ouvrir_dossier', { id }),
  captureFond: (id: string, actif: boolean) => appeler<void>('capture_fond', { id, actif }),
  emulateurDeplacer: (id: string, base: string) => appeler<{ ancien: string; nouveau: string; renomme: boolean }>('emulateur_deplacer', { id, base }),
  dossierRetirerSiVide: (chemin: string) => appeler<boolean>('dossier_retirer_si_vide', { chemin }),
  dossierContenu: (sorte: 'abris' | 'captures' | 'tout', chemin: string) => appeler<{ fichiers: number; octets: number }>('dossier_contenu', { sorte, chemin }),
  dossierDeplacerContenu: (sorte: 'abris' | 'captures', ancien: string, nouveau: string) =>
    appeler<{ deplaces: number; octets: number; laisses: string[] }>('dossier_deplacer_contenu', { sorte, ancien, nouveau }),
  importTypesFichiers: (dossier: string, recursif: boolean) => appeler<[string, number][]>('import_types_fichiers', { dossier, recursif }),
  importChercherRoms: (dossier: string, extensions: string[], recursif: boolean) =>
    appeler<{ roms: import('$lib/import/local').RomTrouvee[]; contenus: number }>('import_chercher_roms', { dossier, extensions, recursif }),
  importChercherMame: (dossier: string, liste: string | null, options: import('$lib/import/local').OptionsMame) =>
    appeler<import('$lib/import/local').TriMame>('import_chercher_mame', { dossier, liste, options }),
  importInstallerDos: (dosbox: string, source: string, destination: string, titre: string) =>
    appeler<string[]>('import_installer_dos', { dosbox, source, destination, titre }),
  importArgumentsJeuDos: (destination: string, programme: string) =>
    appeler<string[]>('import_arguments_jeu_dos', { destination, programme }),
  importChercherDos: (dossier: string) => appeler<import('$lib/import/local').JeuDosTrouve[]>('import_chercher_dos', { dossier }),
  importAjouter: (jeux: import('$lib/import/local').JeuAImporter[]) =>
    appeler<import('$lib/import/local').BilanImport>('import_ajouter', { jeux }),
  emulateursRecommandes: (plateforme: string) =>
    appeler<{ emulateurs?: EmulateurRecommande[]; conseil?: Conseil | null }>('emulateurs_recommandes', { plateforme }),
};

/**
 * L'adresse d'une jaquette du profil ouvert (servie par le cœur, jamais par Internet directement).
 * `largeur` (en pixels affichés) : une miniature suffit, arrondie à la centaine supérieure (100 à 1000).
 */
export function adresseJaquette(id: number, largeur?: number): string {
  // Sous Windows, les protocoles propres à l'application s'écrivent http://<nom>.localhost/.
  if (!largeur) return `http://jaquette.localhost/${id}`;
  const l = Math.min(1000, Math.max(100, Math.ceil(largeur / 100) * 100));
  return `http://jaquette.localhost/${id}?largeur=${l}`;
}

/** M2c : la vignette d'un mod de jeu PC (servie par le cœur pour le profil ouvert, gardée sous son empreinte ; jamais
 * une adresse de Nexus). `largeur` : 160, 320 ou 640. */
export function adresseVignetteMod(domaine: string, modId: number, empreinte: string, largeur: 160 | 320 | 640 = 160): string {
  return `http://vignette.localhost/${encodeURIComponent(domaine)}/${modId}/${encodeURIComponent(empreinte)}?largeur=${largeur}`;
}

/** UNE image précise de la galerie d'un jeu, en miniature (100 à 1 000 px), sans repli. */
export function adresseMedia(jeu: number, media: number, largeur: number): string {
  const l = Math.min(1000, Math.max(100, Math.ceil(largeur / 100) * 100));
  return `http://jaquette.localhost/${jeu}?media=${media}&largeur=${l}`;
}

/** Un visuel d'un jeu (boîte en relief, cartouche…) en miniature ; le cœur se replie sur la jaquette si le jeu ne
 * l'a pas. */
export function adresseVisuel(id: number, sorte: string, largeur?: number): string {
  const l = Math.min(1000, Math.max(100, Math.ceil((largeur ?? 1000) / 100) * 100));
  return `http://jaquette.localhost/${id}?visuel=${sorte},jaquette&largeur=${l}`;
}

/** Une page d'un livret déjà sur le PC (page 0 = la première), rendue en image par Windows à une largeur arrondie
 * aux 200 px supérieurs (entre 200 et 2 400) : quelques tailles seulement, l'image se redimensionne ensuite. */
export function adressePageLivret(jeu: number, doc: number, page: number, largeur: number): string {
  const l = Math.min(2400, Math.max(200, Math.ceil(largeur / 200) * 200));
  return `http://document.localhost/${jeu}/${doc}/${page}?largeur=${l}`;
}

/** Une page du PDF `n` d'une annexe-fichier `i` (son archive déjà décompressée), même arrondi que le livret. */
export function adressePageAnnexe(jeu: number, i: number, n: number, page: number, largeur: number): string {
  const l = Math.min(2400, Math.max(200, Math.ceil(largeur / 200) * 200));
  return `http://document.localhost/annexe/${jeu}/${i}/${n}/${page}?largeur=${l}`;
}

/** Une musique ou une vidéo d'un jeu déjà sur le PC, servie par morceaux par le cœur. */
export function adresseDocument(jeu: number, doc: number): string {
  return `http://document.localhost/${jeu}/${doc}/fichier`;
}

/** Le fond du menu en jeu : le premier visuel que Firehouse a pour ce jeu (fond, sinon capture, sinon écran titre),
 * servi et gardé par le cœur pour le profil ouvert, en 1 000 px au plus. */
export function adresseFondDuJeu(id: number): string {
  // `choisi` d'abord : une capture que la personne a choisie comme fond (son profil, ✅ Seb 06/11).
  return `http://jaquette.localhost/${id}?visuel=choisi,fond,capture,ecran_titre&largeur=1000`;
}

/** Le logo d'un jeu (Taodbox), SANS repli sur la jaquette : rien s'il n'en a pas. 600 px suffisent au bandeau. */
export function adresseLogoDuJeu(id: number): string {
  return `http://jaquette.localhost/${id}?visuel=logo&largeur=600`;
}

/** La jaquette officielle d'un jeu de boutique (servie et gardée en cache par le cœur). */
export const adresseImageBoutique = (boutique: string, id: string) => `http://boutique.localhost/${boutique}/${encodeURIComponent(id)}`;

/** 0.286.0 : la jaquette d'un jeu offert, servie par Firehouse (avec le jeton du profil ouvert). */
export const adresseJaquetteOffre = (cle: string) => `http://boutique.localhost/offre/${encodeURIComponent(cle)}`;

/** Une image publique de boutique (GOG, Steam), servie et gardée en cache par le cœur. */
export const adresseImageParUrl = (url: string, largeur?: LargeurImage) =>
  `http://boutique.localhost/image/${encodeURIComponent(url)}${largeur ? `?largeur=${largeur}` : ''}`;
/** Les largeurs d'image réduite que le cœur accepte (`boutiques::LARGEURS_PERMISES`). */
export type LargeurImage = 200 | 300 | 400 | 600;

/** L'adresse de la vidéo de fond d'un skin (servie par le cœur, gardée pour ce PC). */
export const adresseFond = (skin: string) => `http://fond.localhost/${encodeURIComponent(skin)}`;

/** Une durée lisible : « 3 min », « 1 h 20 ». */
export function duree(secondes: number): string {
  if (!Number.isFinite(secondes) || secondes < 0) return '—';
  if (secondes < 60) return 'moins d’une minute';
  const min = Math.round(secondes / 60);
  if (min < 60) return `${min} min`;
  const h = Math.floor(min / 60);
  return `${h} h ${String(min % 60).padStart(2, '0')}`;
}

/** Une durée ESTIMÉE : « environ 3 min », mais « moins d’une minute » tout court (jamais « environ moins d’… »). */
export function environDuree(secondes: number): string {
  const d = duree(secondes);
  return Number.isFinite(secondes) && secondes >= 60 ? `environ ${d}` : d;
}

/** « 237 887 038 » octets → « 226,9 Mo ». */
export function taille(octets: number): string {
  const unites = ['o', 'Ko', 'Mo', 'Go', 'To'];
  let v = octets;
  let u = 0;
  while (v >= 1024 && u < unites.length - 1) {
    v /= 1024;
    u++;
  }
  return `${v.toLocaleString('fr-FR', { maximumFractionDigits: u === 0 ? 0 : 1 })} ${unites[u]}`;
}
