// Les réglages de Frogtend. Rien en dur : chaque valeur a un défaut ici et se change dans l'interface,
// avec un retour possible au réglage d'origine.
//
// Deux portées :
// - le PC (adresse de Firehouse, emplacements de jeux…) : les disques et le réseau appartiennent à la machine ;
// - le profil (apparence, ludothèque, commandes…) : chaque personne a les siens.

import type { EmulateursSysteme } from '$lib/emulateurs/choix';

export const ADRESSE_FIREHOUSE_PAR_DEFAUT = 'https://jeux.hikari-no-sekai.fr';

export interface ReglagesPc {
  /** Où ranger les jeux sur CE PC : un ou plusieurs dossiers par système, dans l'ordre de préférence. */
  emplacements: {
    /** Pour les systèmes qui n'ont pas les leurs. */
    defaut: string[];
    /** Par système (nom LaunchBox). */
    systemes: Record<string, string[]>;
  };
  /** Les émulateurs de chaque système (nom LaunchBox) : plusieurs possibles, un par défaut. */
  emulateurs: Record<string, EmulateursSysteme>;
  /** L'émulateur par défaut d'un jeu (identifiant du jeu → clé), s'il diffère de celui du système. */
  emulateursJeux: Record<string, string>;
  /** Où Frogtend installe les émulateurs (vide : demandé à la première installation). */
  dossierEmulateurs: string;
  /** La personne a été prévenue de la question du pare-feu Windows pour RetroArch (une fois par PC, décision de Seb
   * du 16/10). */
  avertiPareFeuRetroArch: boolean;
  /** La question « couper le bouton Xbox qui ouvre la Game Bar ? » a été posée (une fois par PC, ✅ Seb 28/10). */
  questionGameBar: boolean;
  /** La dernière recherche des mises à jour d'émulateurs au démarrage (secondes) : une fois par jour et par PC. */
  majEmulateursDerniere: number;
  /** Où Frogtend installe Cheat Engine et les autres outils (règle « pas de pieuvre ») ; vide : demandé la 1re fois. */
  dossierOutils: string;
  /** « Plus tard » répondu à la fenêtre des outils (Seb, 08/12) : la version de Frogtend d'alors et les empreintes des
   * paquets proposés (par outil). Reproposé seulement après une nouvelle version de Frogtend, s'il y a du nouveau. */
  outilsPlusTard: { version: string; empreintes: Record<string, string> };
  /** Où Frogtend copie les parties avant de retirer un jeu (abris) ; vide : demandé quand il le faut. */
  dossierAbris: string;
  /** Où Frogtend range les captures d'écran de TOUS les jeux (`<dossier>\<Système>\<jeu>\<date>.png`, ✅ Seb 04/11) ;
   * vide : chaque émulateur les garde dans son propre dossier. */
  dossierCaptures: string;
  /** M2b (03/12) : le dossier des anciens téléchargements de mods laissé par un ancien gestionnaire (Vortex : un
   * sous-dossier par jeu de Nexus, `cyberpunk2077`…). Frogtend ne fait que le LISTER et le LIRE (jamais d'écriture) ;
   * vide : pas choisi. */
  dossierAnciensMods: string;
  /** M3b (contrat 1.63 lot 2) : où Frogtend installe les outils de mods pour tout le PC (Fluffy Mod Manager), chacun dans
   * son sous-dossier ; vide : le dossier proposé d'office sous les données de Frogtend. Jamais un lien ni un dossier
   * OneDrive « en ligne seulement » (le cœur le revérifie). */
  dossierOutilsMods: string;
  /** Les anciens dossiers d'abris où il reste des abris (un déplacement incomplet) : toujours lus, jamais écrits. */
  anciensDossiersAbris: string[];
  /** La place au plus des images gardées pour chaque profil (jaquettes, visuels, consoles), en Go : au-delà, les moins
   * vues partent après une synchronisation (jamais celles des jeux du PC ni un document). */
  plafondImagesGo: number;
  /** Au-delà de cette taille de parties NOUVELLES (en Mo), une sauvegarde demande avant d'envoyer, et une sauvegarde
   * automatique attend que la personne la lance elle-même. */
  seuilSauvegardeMo: number;
  /** Le dossier du pack MAME (contrat 1.33) ; vide : proposé d'office. */
  dossierPackMame: string;
  /** La liste MAME (le MAME.xml des métadonnées de LaunchBox) pour l'import « MAME Arcade Full Set » ; vide : demandée. */
  listeMame: string;
  /** Le menu universel en jeu. */
  menuJeu: {
    /** La touche du clavier qui l'ouvre pendant une partie (nom compris par Tauri : « Pause », « ScrollLock »…). */
    touche: string;
    /** La combinaison de la manette qui l'ouvre, tenue 1 s (Seb, 04/10 : « Select + R1 », bien moins courante en jeu
     * que Select + Start). Lue par le cœur au début de chaque partie. */
    manette: string;
    /** Après « Quitter le jeu » : les secondes laissées à l'émulateur pour se fermer seul avant que Frogtend l'arrête
     * (seulement s'il n'a plus de fenêtre). */
    delaiQuitter: number;
    /** Les raccourcis de sauvegarde rapide à la manette, menu fermé : Vue + LT tenus 0,5 s = sauver, Vue + RT tenus 1 s
     * = charger, dans l'emplacement choisi (✅ Seb 28/10 ; actifs d'office). Lu par le cœur au début de chaque partie. */
    raccourcisEtats: boolean;
    /** Le bouton Xbox (ou PS / Home) ouvre aussi le menu, d'un appui court ; menu ouvert, il rend la main au jeu (✅ Seb
     * 28/10, « en plus de Vue + RB »). Seulement si la Game Bar de Windows ne le prend pas. Lu à chaque partie. */
    boutonXbox: boolean;
    /** Les raccourcis réglés (✅ Seb 15/11, ⚡ Raccourcis en jeu) : absents = ceux d'origine (`reglages/raccourcis.ts`). */
    sauverManette?: string;
    chargerManette?: string;
    sauverClavier?: string;
    chargerClavier?: string;
  };
  /** Les envois de mises à jour et DLC Switch à Firehouse (lot 7, ✅ Seb 17/11) : le débit montant utilisé, la moitié
   * du débit mesuré d'office (la connexion reste utilisable), ou sans limite. Lu par le cœur à chaque morceau. */
  envoisFirehouse: { debit: 'moitie' | 'sans_limite' };
  firehouse: {
    adresse: string;
    /** Mode simulé : des exemples, sans connexion à Firehouse (essais, démonstration, travail hors ligne). */
    simule: boolean;
  };
  /** Les réunions de fiches (contrat 1.14, « ancien>nouveau ») dont les réglages ont déjà été copiés : jamais deux fois. */
  reunionsSuivies: string[];
  /** SV7 (✅ Seb) : les serveurs (clés) dont le jeu installé hors de Frogtend ne doit plus être proposé au rangement
   * (« Le laisser où il est (ne plus me le proposer) ») ; réactivable dans les Réglages, au bureau et au canapé. */
  rangementsRefuses: { cle: string; nom: string }[];
}

/** Comment on joue à un jeu : réglage d'office, clavier et souris, ou un réglage de manette de référence. */
export interface CommandesJeu {
  mode: 'auto' | 'clavier' | 'reference';
  genre?: string;
  reference?: string;
}

export interface ReglagesProfil {
  apparence: {
    /** `null` = le skin choisi dans Firehouse. */
    skin: string | null;
    /** Échelle globale du texte et des tailles (1 = 100 %). */
    echelle: number;
    densite: 'compacte' | 'aeree';
    animations: 'normales' | 'reduites';
    /** Le fond vidéo du skin `firehouse`. */
    fondVideo: boolean;
    /** La taille de Taodbox (Seb 19/11 : « tout est beaucoup trop gros ») : tout y est calculé d'après la hauteur de
     * l'écran, puis ×0,8 (petite), ×1 (moyenne) ou ×1,25 (grande). Réglable à la manette dans Taodbox. */
    tailleTaodbox: TailleTaodbox;
  };
  /** La sauvegarde du profil chez Firehouse. */
  sauvegarde: {
    auto: 'apres_partie' | 'quotidienne' | 'manuelle';
  };
  /** Les parties des jeux PC (lot S3, Seb 23/11) : `abriApresPartie` — les mettre à l'abri sur ce PC après chaque
   * partie (allumé d'office ; lu aussi par le cœur dans ce fichier). L'abri AVANT un retrait, une réinstallation ou un
   * mod ne se coupe jamais. Lot S7 (Seb 24/11) : `rattrapage` — rattraper à l'ouverture du profil les parties jouées
   * HORS de Frogtend (allumé d'office, séparé de l'abri après une partie ; lu aussi par le cœur). */
  parties: { abriApresPartie: boolean; rattrapage: boolean };
  /** Les mises à jour et DLC Switch que Firehouse n'a pas (lot 7, ✅ Seb 17/11) : les lui envoyer TOUT SEUL, sans
   * redemander (la case « À l'avenir, envoyer tout seul » de l'accord ; désactivable dans les options). */
  envoisFirehouse: { auto: boolean };
  /** Les mods Switch servis par Firehouse (✅ Seb 18/11, choix 1a) : une NOUVELLE RÉVISION d'un mod déjà installé se
   * télécharge TOUTE SEULE, sans redemander (la case « À l'avenir, mettre à jour tout seul » ; désactivable). */
  modsSwitch: { auto: boolean };
  /** ZR1-e (✅ Seb 18/12) : le MODE AVANCÉ de la personne (éteint d'office) — Frogtend règle tout seul pour le novice ;
   * allumé, on peut ajouter ses propres options de lancement aux jeux. Lu aussi par le cœur dans ce fichier
   * (`options_lancement::mode_avance_allume`) : l'ajout y est refusé s'il est éteint. */
  avance: { actif: boolean };
  ludotheque: {
    /** Largeur d'une jaquette dans la grille, en pixels (à l'échelle 1). */
    tailleJaquette: number;
    /** L'image des jeux dans la grille et dans Taodbox (lot Médias) : jaquette, boîte en relief, cartouche… */
    visuel: 'jaquette' | 'boite_3d' | 'cartouche' | 'ecran_titre' | 'capture';
    /** La ligne sous le titre d'une carte. */
    sousTitre: 'developpeur' | 'editeur' | 'annee' | 'plateforme' | 'rien';
    tri: 'titre' | 'annee' | 'annee_desc';
    panneauPlateformes: boolean;
    panneauDetails: boolean;
    /** Plateformes masquées dans la liste de gauche. */
    plateformesMasquees: string[];
    /** Taodbox : le fond du jeu choisi derrière la grille et son logo au-dessus (lot Médias, M3). */
    fondsTaodbox: boolean;
  };
  /** Les jeux offerts des boutiques (lot 9). */
  gratuits: {
    /** Les obtenir tout seul (une fois par jour, quand Frogtend est ouvert ; jamais pendant une partie ni dans Taodbox). */
    auto: boolean;
    /** Dernière vérification automatique (secondes depuis 1970). */
    derniere: number;
    /** PS Plus (optionnel, demande de Seb) : ajouter tout seul les jeux du mois à mon compte PlayStation. */
    psplus: boolean;
    /** Dernier passage automatique sur PS Plus (secondes depuis 1970). */
    psplusDernier: number;
    /** GOG (jeu offert du moment) : le récupérer tout seul, une fois par jour. */
    gog: boolean;
    gogDernier: number;
    /** Amazon Prime : récupérer tout seul les jeux offerts aux membres Prime, une fois par semaine. Lot LU1 : gardé,
     * mais sans effet (case masquée, passage neutralisé) jusqu'à la récupération sur Luna (lot LU2). */
    prime: boolean;
    primeDernier: number;
    /** Le compte de chaque boutique vu connecté (18/11) : vrai après une connexion repérée ou un passage réussi,
     * faux quand un passage a demandé de se connecter. Il décide « 🔑 Se connecter » ou « ✅ Connecté ». */
    connectes: { epic: boolean; gog: boolean; prime: boolean; psplus: boolean };
    /** Lot LU2b-4a : le dernier échec MUET d'un passage automatique (secondes depuis 1970 ; 0 : aucun). Gardé dans le
     * profil : rouvrir Frogtend ne réessaie pas avant 6 h. */
    essais: { epic: number; psplus: number; gog: number };
    /** Lot LU2b-4a : le passage automatique de la boutique est suspendu (le compte a été trouvé déconnecté) jusqu'à
     * une connexion repérée. Aucune page ne s'ouvre seule ; une phrase reste dans le bloc de 🛒 Boutiques. */
    suspendus: { epic: boolean; psplus: boolean; gog: boolean };
    /** 0.286.0 (relecture de sécurité) : la personne accepte-t-elle de partager avec Firehouse la liste des offres Prime
     * lue sur Luna (titres, images, dates, liens ; rien de son compte) ? `''` jamais demandé (aucun envoi), `'oui'`,
     * `'non'`. Lu aussi par le cœur (`offres_gratuites::partage_prime_accepte`). */
    partagePrime: '' | 'oui' | 'non';
    /** 0.286.2 (essai de Seb, 29/12) : les jeux PS Plus (identifiants de concept) vus « dans ta bibliothèque » par
     * ce profil, gardés d'une ouverture à l'autre (50 au plus, les plus récents). */
    psplusBiblio: string[];
    /** 0.294.0 (Seb, 30/12) : les jeux offerts GOG (slug GOG, sinon titre) vus récupérés ou « déjà dans ta
     * bibliothèque » par ce profil (50 au plus, les plus récents) : leur carte dit « ✅ Dans ta bibliothèque ». */
    gogBiblio: string[];
  };
  /** L'import automatique (lot A, ✅ Seb 18/11) : les jeux INSTALLÉS des boutiques de ce PC entrent seuls dans la
   * ludothèque, relus à chaque ouverture du profil (coché d'office ; ⚙ Options ▸ Comptes). `possedes` (lot B, ✅ Seb
   * 18/11) : les jeux POSSÉDÉS des comptes ouverts sur ce PC n'entrent qu'avec l'accord du profil, demandé une fois :
   * `''` jamais demandé, `'oui'`, `'non'`. */
  boutiquesPc: { auto: boolean; possedes: '' | 'oui' | 'non' };
  /** Les commandes choisies jeu par jeu (identifiant du jeu → choix). Absent : automatique. */
  commandes: Record<string, CommandesJeu>;
  /** Les jeux PC figés pendant le menu en jeu (identifiants ; Seb, 05/10 : option par jeu, désactivée d'office). */
  figer: string[];
  /** Le plein écran au lancement, jeu par jeu (identifiant → `fenetre` ou `touche:F4`) ; absent : rien. */
  pleinEcran: Record<string, string>;
  /** Manette → clavier, jeu par jeu (identifiant → bouton → touche) ; absent : le jeu lit la manette lui-même. */
  clavier: Record<string, Record<string, string>>;
  /** Manette → clavier : les jeux où une touche tenue ne se répète PAS (identifiants ; répétition d'office, 19/10). */
  sansRepetition: string[];
  /** Les réunions de fiches (contrat 1.14, « ancien>nouveau ») dont les réglages ont déjà été copiés : jamais deux fois. */
  reunionsSuivies: string[];
  /** L'effet d'image de RetroArch (lot 4a/4b, ✅ Seb 28/10 : par jeu ou par console) : identifiant d'un effet du cœur
   * (`EFFETS_IMAGE`) ou `aucun`. Le jeu passe devant sa console ; absent : rien. */
  image: { consoles: Record<string, string>; jeux: Record<string, string> };
  /** Le compteur d'images par seconde de l'émulateur (✅ Seb 08/11 : un choix par personne, pour tous ses jeux), changé
   * depuis le menu en jeu : `affichees`, `cachees`, ou `''` (jamais choisi : le réglage de l'émulateur est gardé). */
  imagesParSeconde: '' | 'affichees' | 'cachees';
}

export const DEFAUTS_PC: ReglagesPc = {
  emplacements: { defaut: [], systemes: {} },
  emulateurs: {},
  emulateursJeux: {},
  dossierEmulateurs: '',
  avertiPareFeuRetroArch: false,
  questionGameBar: false,
  majEmulateursDerniere: 0,
  dossierOutils: '',
  outilsPlusTard: { version: '', empreintes: {} },
  dossierAbris: '',
  dossierCaptures: '',
  dossierAnciensMods: '',
  dossierOutilsMods: '',
  anciensDossiersAbris: [],
  plafondImagesGo: 2,
  seuilSauvegardeMo: 200,
  dossierPackMame: '',
  listeMame: '',
  menuJeu: { touche: 'Pause', manette: 'Select + R1', delaiQuitter: 10, raccourcisEtats: true, boutonXbox: true },
  envoisFirehouse: { debit: 'moitie' },
  firehouse: { adresse: ADRESSE_FIREHOUSE_PAR_DEFAUT, simule: false },
  reunionsSuivies: [],
  rangementsRefuses: [],
};

export const DEFAUTS_PROFIL: ReglagesProfil = {
  apparence: { skin: null, echelle: 1, densite: 'aeree', animations: 'normales', fondVideo: true, tailleTaodbox: 'petite' },
  sauvegarde: { auto: 'apres_partie' },
  parties: { abriApresPartie: true, rattrapage: true },
  envoisFirehouse: { auto: false },
  modsSwitch: { auto: false },
  avance: { actif: false },
  ludotheque: {
    tailleJaquette: 170,
    visuel: 'jaquette',
    sousTitre: 'developpeur',
    tri: 'titre',
    panneauPlateformes: true,
    panneauDetails: true,
    plateformesMasquees: [],
    fondsTaodbox: true,
  },
  gratuits: { auto: false, derniere: 0, psplus: false, psplusDernier: 0, gog: false, gogDernier: 0, prime: false, primeDernier: 0, connectes: { epic: false, gog: false, prime: false, psplus: false }, essais: { epic: 0, psplus: 0, gog: 0 }, suspendus: { epic: false, psplus: false, gog: false }, partagePrime: '', psplusBiblio: [], gogBiblio: [] },
  boutiquesPc: { auto: true, possedes: '' },
  commandes: {},
  figer: [],
  pleinEcran: {},
  clavier: {},
  sansRepetition: [],
  reunionsSuivies: [],
  image: { consoles: {}, jeux: {} },
  imagesParSeconde: '',
};

/** Le choix du compteur d'images par seconde, tel que le cœur l'attend (`undefined` : jamais choisi). */
export function choixImagesParSeconde(v: unknown): boolean | undefined {
  return v === 'affichees' ? true : v === 'cachees' ? false : undefined;
}

export const TAILLE_JAQUETTE_MIN = 110;
export const TAILLE_JAQUETTE_MAX = 320;

export type TailleTaodbox = 'petite' | 'moyenne' | 'grande';
export const TAILLES_TAODBOX: readonly TailleTaodbox[] = ['petite', 'moyenne', 'grande'];
export const LIBELLES_TAILLE_TAODBOX: Record<TailleTaodbox, string> = { petite: 'Petite', moyenne: 'Moyenne', grande: 'Grande' };

/** Une taille de Taodbox lue sur le disque : une valeur inconnue donne « petite », la taille d'office (✅ Seb 19/11). */
export function tailleTaodbox(v: unknown): TailleTaodbox {
  return TAILLES_TAODBOX.includes(v as TailleTaodbox) ? (v as TailleTaodbox) : 'petite';
}

/** La taille suivante, en boucle (le bouton de Taodbox, un appui de A à chaque fois). */
export function tailleTaodboxSuivante(v: unknown): TailleTaodbox {
  const i = TAILLES_TAODBOX.indexOf(tailleTaodbox(v));
  return TAILLES_TAODBOX[(i + 1) % TAILLES_TAODBOX.length];
}

export const ECHELLE_MIN = 0.75;
export const ECHELLE_MAX = 2.5;

type Objet = Record<string, unknown>;
const estObjet = (x: unknown): x is Objet => typeof x === 'object' && x !== null && !Array.isArray(x);

/**
 * Complète des réglages lus sur le disque avec les défauts : une clé absente, ou d'un autre type que le défaut,
 * prend la valeur par défaut. Les clés inconnues sont ignorées. (Un fichier d'une ancienne version reste lisible.)
 */
export function completer<T>(defauts: T, lus: unknown): T {
  if (Array.isArray(defauts)) return (Array.isArray(lus) ? lus : defauts) as T;
  // Un objet VIDE par défaut est un dictionnaire libre (ex. emplacements par système) : on garde ce qui est lu.
  if (estObjet(defauts) && Object.keys(defauts).length === 0) return (estObjet(lus) ? lus : defauts) as T;
  if (!estObjet(defauts)) {
    // Un défaut `null` est un texte facultatif (le skin, par exemple).
    if (defauts === null) return (typeof lus === 'string' ? lus : null) as T;
    return (typeof lus === typeof defauts ? lus : defauts) as T;
  }
  const source = estObjet(lus) ? lus : {};
  const resultat: Objet = {};
  for (const [cle, defaut] of Object.entries(defauts)) {
    resultat[cle] = completer(defaut, source[cle]);
  }
  return resultat as T;
}

/** Lit une valeur par son chemin : `lire(r, 'apparence.skin')`. */
export function lire(reglages: unknown, chemin: string): unknown {
  return chemin.split('.').reduce<unknown>((o, k) => (estObjet(o) ? o[k] : undefined), reglages);
}

/** Rend une copie où la valeur du chemin est remplacée. */
export function ecrire<T>(reglages: T, chemin: string, valeur: unknown): T {
  const [tete, ...reste] = chemin.split('.');
  const o = (estObjet(reglages) ? reglages : {}) as Objet;
  return { ...o, [tete]: reste.length === 0 ? valeur : ecrire(o[tete], reste.join('.'), valeur) } as T;
}

/** Remet un chemin (ou tout, sans chemin) à sa valeur d'origine. */
export function reinitialiser<T>(reglages: T, defauts: T, chemin?: string): T {
  if (!chemin) return structuredClone(defauts);
  return ecrire(reglages, chemin, structuredClone(lire(defauts, chemin)));
}

/**
 * Vrai pour une machine du réseau local : 10/8, 172.16/12, 192.168/16, 127/8, `localhost`, un nom en `.local`.
 * Frogtend est aussi installé hors de la maison : tout le reste passe par Internet.
 */
export function estAdresseLocale(hote: string): boolean {
  const h = hote.toLowerCase().replace(/^\[|\]$/g, '');
  if (h === 'localhost' || h === '::1' || h.endsWith('.local')) return true;
  const ip = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(h);
  if (!ip) return false;
  const [a, b] = [Number(ip[1]), Number(ip[2])];
  return a === 10 || a === 127 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168);
}

/**
 * Une adresse de Firehouse acceptable. HTTPS obligatoire hors du réseau local : le HTTP clair n'est permis que
 * vers une machine de la maison (le jeton circulerait sinon en clair sur Internet).
 * Rend l'adresse nettoyée, ou un motif de refus.
 */
export function verifierAdresse(texte: string): { adresse: string } | { refus: string } {
  const t = texte.trim().replace(/\/+$/, '');
  let url: URL;
  try {
    url = new URL(t);
  } catch {
    return { refus: `ce n’est pas une adresse web (exemple : ${ADRESSE_FIREHOUSE_PAR_DEFAUT})` };
  }
  if (url.protocol !== 'https:' && url.protocol !== 'http:') {
    return { refus: 'l’adresse doit commencer par https:// (ou http:// pour une machine de la maison)' };
  }
  if (url.protocol === 'http:' && !estAdresseLocale(url.hostname)) {
    return { refus: 'hors du réseau de la maison, l’adresse doit être en https:// (sinon ton jeton passerait en clair)' };
  }
  return { adresse: t };
}
