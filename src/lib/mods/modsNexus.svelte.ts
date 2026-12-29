// 🧩 M2c (04/12) : la source « Tous les mods » de la page des mods d'un jeu PC (bureau et canapé), servie PAGE PAR PAGE
// par Firehouse (contrat 1.62) — pour N'IMPORTE QUEL jeu PC. Elle lit le jeu de Nexus (la personne choisit si Firehouse
// n'est pas sûr), le savoir (préparé par l'IA ? la version du programme), les mods déjà posés par Frogtend, puis la page
// de l'onglet (Recommandés, Essentiels, Tous). La liste de TOUS les mods porte un verdict de compatibilité par mod,
// calculé en fond chez Firehouse : tant qu'il y en a « en cours », la même page est relue au plus toutes les 30 s et
// chaque verdict est mis à jour PAR mod, sans bouger ni l'ordre ni le focus ; la relecture s'arrête en quittant la page
// ou au lancement d'une partie. Une action à la fois ; après chacune, les mods posés sont relus et le focus revient à
// la ligne.
// M2d (04/12) : l'avertissement de pose du savoir (tel quel, en tête) ; un jeu dont Firehouse n'a pas encore préparé les
// mods (pas de jeu de Nexus connu, ou savoir inconnu) : « 📨 Demander à Firehouse de préparer les mods de ce jeu »
// (accord simple, rien n'est téléchargé sur le PC), puis l'avancement, relu au plus une fois par minute tant que la page
// est ouverte (la demande est gardée par le cœur pour ce profil et ce jeu : reprise à la réouverture, même après un
// redémarrage) ; à `pret`, la liste s'affiche. `pose_automatique: false` : son motif en tête, « Installer » grisé.
// 0.246.2 (vu par Seb) : le cœur refuse de relire la MÊME page de « Tous » (tri et recherche compris) moins de 30 s après
// une lecture qui avait des vérifications en cours. Donc : jamais deux lectures de la même page en route en même temps
// (une seule question, partagée) ; au retour sur un tri, une recherche ou l'onglet « Tous » lus il y a moins de 30 s, ce
// qui avait été reçu est réaffiché sans rien redemander ; la relecture des verdicts saute une page lue il y a moins de
// 30 s ; et si le cœur refuse malgré tout (« trop tôt »), rien n'est vidé ni dit comme une erreur : la liste affichée
// reste, « vérification en cours », et la page est relue d'elle-même après le délai.
// 0.246.3 (vu par Seb) : une recherche ou un tri de « Tous » en échec (Nexus ne répond pas…) ne vide JAMAIS la liste
// affichée : le motif est dit au-dessus (`erreurTous`), la liste d'avant reste, marquée provisoire ; vider la recherche
// réaffiche la liste sans recherche (gardée 30 s, sinon relue).
// MS3b (contrat 1.70 § 1) : le filtre par type de mod (`categorie`), servi par Firehouse dans les TROIS onglets. Il fait
// partie de l'état de la source : il entre dans la clé des pages en route et dans celle de la mémoire de « Tous » (une
// page filtrée ne se confond jamais avec une page sans filtre) ; le changer relit depuis la page 1 sans vider la
// recherche ; changer d'onglet le garde. Un Firehouse d'avant 1.70 (`categories` absent) : aucun filtre, rien d'envoyé.
// CL (18/12, Seb : « un cache en local et ne recharger qu'en cas de nouveauté ») : (a) les recommandés partent en même
// temps que le savoir ; « Tous » (page 1 et relectures des verdicts) n'est lu que quand il s'affiche ; (b) la PREMIÈRE
// page de chaque liste (jamais une recherche) est gardée par le cœur dans le dossier du PROFIL : à l'ouverture, elle
// s'affiche tout de suite avec sa date, puis elle est relue ; identique, rien ne bouge ; différente, elle est remplacée
// en gardant la sélection ; Firehouse injoignable, elle reste, marquée hors ligne. Tant qu'elle n'est pas relue, rien ne
// s'installe depuis elle. Le savoir n'est JAMAIS servi depuis ce cache.
import { api, estErreurCoeur, type CategorieModPc, type DemandeModsPc, type EntreeCollectionPc, type ListeModsPc, type ModInstalle, type ModPcNexus, type JeuNexusPc, type SavoirModsPc } from '$lib/api';
import { cibleDuFocus } from '$lib/contenus/mods';
import type { ChoixListe, PaginationServeur, SourceMods, VueMods } from '$lib/contenus/sourceMods';
import { choisir, confirmer, toast } from '$lib/dialogues/fenetres.svelte';
import { etat } from '$lib/etat.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { lancementImpossible, retirerModPose } from '$lib/ludotheque/jeu.svelte';
import { selectionner } from '$lib/taodbox/manette.svelte';
import { tick } from 'svelte';
import { installerModNexus } from './installNexus';
import {
  ajouterPage,
  demandeSuivie,
  detailCandidat,
  effaceListeGardee,
  empreintePage,
  firehouseInjoignable,
  ligneListeGardee,
  domaineProposeParDemande,
  libelleCandidat,
  phraseSavoirBoutique,
  incompatibleCertain,
  lignesNexus,
  majVerdicts,
  messageVersionEnTete,
  motifSansPoseDemande,
  raisonCommuneInconnue,
  estRelectureTropTot,
  ONGLETS_NEXUS,
  paquetNexus,
  PLAFOND_NEXUS,
  pourquoiVideNexus,
  RELECTURE_DEMANDE_MS,
  RELECTURE_MIN_MS,
  RELECTURE_VERDICTS_MS,
  SOUS_JEU_D_ABORD,
  sousJeuIndisponible,
  sousJeuxAProposer,
  texteAccordDemande,
  texteDemande,
  texteCorrespondance,
  texteDomainePropose,
  TRIS_NEXUS,
  VERIFICATION_EN_ATTENTE,
  type ModNexusVu,
} from './modsNexus';

/** Ce que la source garde d'un onglet. */
interface EtatOnglet {
  mods: ModPcNexus[];
  total: number | null;
  /** La position de la page suivante chez Firehouse (ce qu'il a SERVI, doublons compris : jamais redemandé). */
  suivant: number;
  /** La dernière page lue (version reconnue, vérifications en cours). */
  derniere: ListeModsPc | null;
  erreur: string | null;
  /** Les pages dont des verdicts sont encore en cours (offset → count), pour les relire. */
  aRelire: Map<number, number>;
  /** 0.246.2 : quand chaque page a été lue la dernière fois (offset → `Date.now()`), pour la garde des 30 s du cœur. */
  lues: Map<number, number>;
  /** 0.246.2 : la liste d'avant, laissée affichée pendant qu'une page refusée « trop tôt » attend (jamais de « Voir de
   * plus » dessus : elle n'est pas de ce tri ou de cette recherche). */
  provisoire?: boolean;
  /** CL-b : la page affichée vient du cache du profil (reçue à cette heure, en ms), pas encore relue chez Firehouse :
   * aucun « Installer » ni « Voir de plus » dessus, et ses verdicts « en cours » ne déclenchent aucune relecture. */
  garde?: number;
  /** CL-b : l'empreinte de la page gardée (la relecture identique ne change RIEN à l'écran). */
  empreinte?: string;
  /** CL-b : la relecture de la page gardée a échoué (Firehouse ne répond pas) : elle reste, marquée hors ligne, et elle
   * est relue toute seule ([`RELECTURE_VERDICTS_MS`]). */
  horsLigne?: boolean;
  /** Lot CL : la relecture de la page gardée a été refusée sans que ce soit une panne (quota 429, réponse inutilisable) :
   * elle reste, marquée, avec ce motif ; rien n'est relu tout seul. */
  motifGarde?: string;
}

const vide = (): EtatOnglet => ({ mods: [], total: null, suivant: 0, derniere: null, erreur: null, aRelire: new Map(), lues: new Map() });

/** 0.246.3 : dit après le motif d'une recherche ou d'un tri en échec (la liste affichée n'a pas été vidée). */
export const LISTE_D_AVANT = 'La liste ci-dessous est celle d’avant, en attendant.';

/** Lot CL (U5) : avant le retour du savoir, « Installer » attend (grisé) : ce qu'il désigne. */
export const ATTENTE_SAVOIR = '⏳ Frogtend vérifie comment poser les mods de ce jeu…';

/** Le message quand la version du jeu n'a pas pu être lue (la liste de tous les mods n'est pas demandée). */
export const SANS_VERSION =
  'Frogtend n’a pas pu lire la version de ton jeu : la liste de tous les mods compatibles n’est pas disponible. Les recommandés et les essentiels restent là.';

export class ModsNexusJeu implements SourceMods<ModNexusVu>, PaginationServeur {
  id = $state(0);
  titre = $state('');
  canape = $state(false);
  jeu = $state<JeuNexusPc | null>(null);
  savoir = $state<SavoirModsPc | null>(null);
  poses = $state<ModInstalle[]>([]);
  /** Ce qui empêche de lire (Firehouse injoignable…), dit à la place de la liste. */
  erreurJeu = $state<string | null>(null);
  /** M2d : le jeu de Nexus n'a pas pu être lu (`mods_pc_jeu_nexus` en échec) : une demande est proposée. */
  sansDomaine = $state(false);
  /** M2d : la demande gardée pour ce jeu et ce profil (`null` : aucune). */
  demande = $state<DemandeModsPc | null>(null);
  /** M2d : une demande est en train de partir. */
  demandeEnCours = $state(false);
  /** M2d : le suivi de la demande s'est arrêté (jeton refusé) : le motif. */
  erreurDemande = $state<string | null>(null);
  /** U3 (contrat 1.66) : le choix du jeu de Nexus est gardé ici mais Firehouse ne l'a pas reçu : la ligne, qui RESTE à
   * l'écran près de « Changer de jeu Nexus » (jusqu'au prochain choix ou à la fermeture). */
  correspondanceEchec = $state<string | null>(null);
  private minuterieDemande: ReturnType<typeof setTimeout> | null = null;
  /** CL-a : le savoir est revenu (lu ou en échec). Les recommandés partent EN MÊME TEMPS que lui : tant qu'il n'est pas
   * là, rien ne s'installe (son refus ou son « Firehouse ne sait pas encore » n'est pas encore connu). */
  savoirLu = $state(false);
  /** CL-b : un autre jeu de Nexus vient d'être retenu (choisi, ou préparé par Firehouse) : rien n'est montré depuis le
   * cache jusqu'à la prochaine ouverture, tout est relu. */
  private sansCache = false;
  charge = $state(false);
  onglet = $state('recommandes');
  tri = $state('endorsements');
  q = $state('');
  /** MS3b : la clé du type de mods filtré (`null` : tous les types). */
  categorie = $state<string | null>(null);
  /** MS3b : les types servis par Firehouse avec la dernière page lue (`null` : un Firehouse d'avant 1.70, ou rien lu). */
  private categoriesServies = $state<CategorieModPc[] | null>(null);
  enChargement = $state(false);
  /** L'action en cours (la clé de sa ligne), de la question à la fin. */
  action = $state<string | null>(null);
  /** Ce que le lecteur d'écran entend. */
  annonce = $state('');
  private parOnglet = $state<Record<string, EtatOnglet>>({ recommandes: vide(), essentiels: vide(), tous: vide() });

  /** Une lecture en cours (un autre jeu, profil, onglet, recherche ou tri : les réponses d'avant sont jetées). */
  private generation = 0;
  /** L'ouverture de la page pour un jeu et un profil (une action finie sur une autre ouverture ne touche à rien). */
  private ouverture = 0;
  private minuterie: ReturnType<typeof setTimeout> | null = null;
  /** 0.246.2 : une page de « Tous » refusée « trop tôt » par le cœur attend d'être relue (vrai : « vérification en cours »). */
  verificationEnAttente = $state(false);
  /** 0.246.3 : une recherche ou un tri de « Tous » en échec alors qu'une liste était affichée : le motif, dit au-dessus de
   * cette liste (gardée, provisoire). `null` : rien. */
  erreurTous = $state<string | null>(null);
  private minuterieAttente: ReturnType<typeof setTimeout> | null = null;
  /** Lot CL (U2) : la relecture automatique d'une page gardée HORS LIGNE, par onglet. */
  private relancesHorsLigne = new Map<string, ReturnType<typeof setTimeout>>();
  /** 0.246.2 : les lectures en route (même page : une seule question, partagée). */
  private enVol = new Map<string, Promise<ListeModsPc>>();
  /** 0.246.2 : ce qui a été reçu pour « Tous » par recherche et tri (réaffiché au retour dans les 30 s). */
  private memoire = new Map<string, EtatOnglet>();
  /** 0.246.2 : la liste de « Tous » affichée avant un changement de tri ou de recherche (gardée si le cœur refuse). */
  private precedente: EtatOnglet | null = null;
  private ordre: string[] = [];
  private vue: VueMods = { ordreVisible: () => this.mods.map((m) => m.cle), lieuDuFocus: () => ({ conteneur: null, secours: null }) };

  readonly onglets = ONGLETS_NEXUS;
  readonly filtres: ChoixListe[] = [];
  get serveur(): PaginationServeur {
    return this;
  }
  get domaine(): string | null {
    return this.jeu?.etat === 'pret' ? this.jeu.domaine : null;
  }
  get courant(): EtatOnglet {
    return this.parOnglet[this.onglet] ?? vide();
  }
  mods = $derived(lignesNexus(this.parOnglet[this.onglet]?.mods ?? [], this.poses, this.jeu?.etat === 'pret' ? this.jeu.domaine : null));
  /** MS1 : la version du jeu non reconnue par Firehouse, dite UNE fois en tête de la liste affichée (tous ses mods lus,
   * la version de sa dernière page) ; `null` : rien à dire. */
  get versionEnTete(): string | null {
    const e = this.parOnglet[this.onglet];
    if (!e?.derniere) return null;
    return messageVersionEnTete({ version_jeu_reconnue: e.derniere.version_jeu_reconnue, mods: e.mods });
  }
  /** MS1 : la raison commune des verdicts inconnus, dite en tête (la fiche d'un mod ne la redit pas) ; `null` : aucune. */
  get raisonEnTete(): string | null {
    const e = this.parOnglet[this.onglet];
    if (!e?.derniere || !this.versionEnTete) return null;
    return raisonCommuneInconnue({ version_jeu_reconnue: e.derniere.version_jeu_reconnue, mods: e.mods });
  }

  get paquet() {
    return paquetNexus(this.canape);
  }
  /** M2d : sans jeu de Nexus (inconnu, ou pas lu), l'état est dit dans l'en-tête, avec « 📨 Demander… » : jamais un
   * écran muet sans bouton. */
  get messageSansListe(): string | null {
    if (this.sansDomaine || this.jeu?.etat === 'inconnu') return null;
    if (this.erreurJeu) return `⚠ ${this.erreurJeu}`;
    return null;
  }
  /** Le jeu n'a pas encore ses mods chez Firehouse : pas de jeu de Nexus (inconnu, ou pas lu), ou un savoir inconnu. */
  get aPreparer(): boolean {
    if (this.sansDomaine || this.jeu?.etat === 'inconnu') return true;
    return this.jeu?.etat === 'pret' && this.savoir?.etat === 'inconnu' && !this.savoir.refus && !motifSansPoseDemande(this.demande, this.domaine);
  }
  /** « 📨 Demander… » est proposé : le jeu est à préparer, et aucune demande n'est suivie (une demande en échec peut
   * être refaite ; une demande prête dont le jeu n'a pourtant pas ses mods aussi). */
  get peutDemander(): boolean {
    return this.aPreparer && !demandeSuivie(this.demande);
  }
  /** « 🔁 Redemander à Firehouse » : Firehouse a dit que Frogtend ne pose pas seul les mods de ce jeu ; plus tard, il
   * le saura peut-être (une demande terminée est toujours renvoyée par le cœur). */
  get peutRedemander(): boolean {
    return !!motifSansPoseDemande(this.demande, this.domaine) && !demandeSuivie(this.demande);
  }
  /** Le motif en tête vient de Firehouse (`pose_automatique: false`) : une précaution, pas une erreur. */
  get motifSansPoseDeFirehouse(): boolean {
    return !!motifSansPoseDemande(this.demande, this.domaine);
  }
  /** Une demande prête sous un AUTRE jeu de Nexus que celui retenu : proposé, jamais pris en silence. */
  get domainePropose(): string | null {
    // Contrat 1.79 : jamais pour une collection (le jeu se choisit dans le sélecteur).
    return domaineProposeParDemande(this.demande, this.domaine, this.sousJeux.length > 0);
  }
  /** Ce que l'écran dit de la demande (avancement, attente de l'accord de Seb, échec) ; `null` : rien. */
  get texteDemande(): string | null {
    return texteDemande(this.demande);
  }
  /** M2d (4.42.3) : la phrase de Firehouse, TELLE QUELLE, en tête des mods du jeu (`null` : rien). */
  get avertissementPose(): string | null {
    return this.savoir?.avertissement_pose?.trim() || null;
  }
  /** Contrat 1.67 : la phrase de Firehouse d'un jeu à anti-triche (`null` : rien) — le repli du bandeau de la page
   * Mods quand le cœur (`mods_risque`) n'en a pas dit. */
  get antiTricheTexte(): string | null {
    return this.savoir?.anti_triche_texte?.trim() || null;
  }
  /** Le savoir ne permet pas de poser (inconnu, ou refusé par Frogtend), ou Firehouse a dit que Frogtend ne pose pas seul
   * les mods de ce jeu (son motif, TEL QUEL) : le motif, dit en tête. */
  get motifSansPose(): string | null {
    const d = motifSansPoseDemande(this.demande, this.domaine);
    if (d) return d;
    const s = this.savoir;
    if (!s) return null;
    if (s.refus) return `⚠ ${s.refus}`;
    if (s.etat !== 'valide' && s.etat !== 'verifie' && s.etat !== 'a_confirmer') {
      // Contrat 1.66 (U1) : la version de la boutique de ce jeu pas encore connue : NOTRE phrase (jamais le motif brut).
      const b = phraseSavoirBoutique(s);
      return b
        ? `${b} Tu peux parcourir ses mods, pas les installer.`
        : 'Firehouse ne sait pas encore poser les mods de ce jeu : tu peux les parcourir, pas les installer.';
    }
    return null;
  }
  /** MS2 (revue interface) : une action en cours dans une AUTRE source de la même page (un mod proposé par Firehouse qui
   * s'installe) : une seule installation à la fois sur la page. Branchée par la page. */
  autreAction: () => boolean = () => false;
  get bloque() {
    return lancementImpossible() || this.action !== null || this.demandeEnCours || this.autreAction();
  }
  nombre(o: string): number | null {
    return this.parOnglet[o]?.total ?? null;
  }
  /** CL-b : la ligne discrète d'une liste gardée (sa date pendant la relecture ; hors ligne, qu'on ne peut pas
   * installer) ; `null` : la liste affichée vient d'être lue chez Firehouse. */
  get ligneGardee(): string | null {
    const e = this.courant;
    return e.garde === undefined ? null : ligneListeGardee(e.garde, !!e.horsLigne, e.motifGarde);
  }
  /** Lot CL (U5) : la ligne d'état au-dessus de la liste — celle de la liste gardée, sinon, tant que le savoir n'est pas
   * revenu, que Frogtend vérifie comment poser (les « Installer » grisés la désignent) ; `null` : rien à dire. */
  get ligneEtat(): string | null {
    return this.ligneGardee ?? (this.savoirLu ? null : ATTENTE_SAVOIR);
  }
  get encore(): number {
    const c = this.courant;
    if (c.total === null || c.provisoire || c.garde !== undefined) return 0;
    return Math.max(0, c.total - c.suivant);
  }
  get auPlafond(): boolean {
    return this.courant.mods.length >= PLAFOND_NEXUS;
  }
  get recherchable(): boolean {
    return this.onglet === 'tous' && !!this.savoir?.version_exe;
  }
  get tris(): ChoixListe[] {
    return this.onglet === 'tous' && !!this.savoir?.version_exe ? TRIS_NEXUS : [];
  }
  /** Des verdicts de compatibilité encore en cours de calcul chez Firehouse (dans « Tous »). */
  get verificationsEnCours(): number {
    return this.parOnglet.tous.derniere?.verifications_en_cours ?? 0;
  }
  /** MS3b : les types de mods proposés au filtre, dans l'ordre servi (`null` : aucun filtre à proposer). */
  get categories(): ChoixListe[] | null {
    const c = this.categoriesServies;
    return c?.length ? c.map((x) => ({ cle: x.cle, libelle: x.nom?.trim() || x.cle })) : null;
  }
  /** MS3b : le nom du type filtré (`null` : aucun filtre). */
  get nomCategorie(): string | null {
    const c = this.categorie;
    return c ? (this.categories?.find((x) => x.cle === c)?.libelle ?? null) : null;
  }
  /** MS3b : le type réellement envoyé à Firehouse (jamais quand il n'en a pas servi). */
  private get categorieEnvoyee(): string | null {
    return this.categoriesServies?.length ? this.categorie : null;
  }
  /** 0.246.3 : ce que l'écran dit, au-dessus de la liste gardée, quand une recherche ou un tri de « Tous » a échoué. */
  get messageErreurTous(): string | null {
    if (this.onglet !== 'tous' || !this.erreurTous) return null;
    return `⚠ ${this.erreurTous} ${LISTE_D_AVANT}`;
  }

  dansOnglet() {
    return true;
  }
  repondAuFiltre() {
    return true;
  }
  indexRecherche() {
    return [];
  }
  pourquoiVide(o: string, _f: string | null, r: string) {
    if (this.enChargement) return 'Chargement…';
    if (o === 'tous' && this.verificationEnAttente) return VERIFICATION_EN_ATTENTE;
    if (this.jeu?.etat === 'a_choisir') return 'Choisis d’abord le jeu sur Nexus Mods (ci-dessus).';
    // Contrat 1.79 : une collection sans jeu choisi : la question seule (rien n'est lu ni deviné).
    if (this.jeu?.etat === 'a_choisir_sous_jeu') return SOUS_JEU_D_ABORD;
    // C2 : sans version parce que la boutique de ce jeu n'est pas encore connue de Firehouse : on dit CELA.
    const b = phraseSavoirBoutique(this.savoir);
    const sansVersion =
      o === 'tous' && this.savoir && !this.savoir.version_exe
        ? b
          ? `${b} La liste de tous les mods compatibles n’est donc pas disponible ; les recommandés et les essentiels restent là.`
          : SANS_VERSION
        : null;
    return pourquoiVideNexus(o, r || this.q, this.parOnglet[o]?.erreur ?? null, sansVersion, this.nomCategorie);
  }
  grise(m: ModNexusVu) {
    return !m.pose && incompatibleCertain(m.mod.compatibilite);
  }
  commandeActive(m: ModNexusVu) {
    return !this.desactivee(m);
  }
  /** La commande de la ligne est grisée : partie en cours, action en cours, ou (installer) le savoir ne permet pas de
   * poser, ou le mod ne marche certainement pas avec cette version du jeu (dit sur sa ligne). */
  desactivee(m: ModNexusVu): boolean {
    if (this.bloque) return true;
    if (m.pose) return false;
    // CL-a / CL-b : ni avant le retour du savoir, ni sur une liste gardée pas encore relue (ou hors ligne).
    if (!this.savoirLu || this.courant.garde !== undefined) return true;
    return this.motifSansPose !== null || this.domaine === null || incompatibleCertain(m.mod.compatibilite);
  }
  brancher(v: VueMods) {
    this.vue = v;
  }

  private vivante(g: number) {
    return g === this.generation;
  }

  /** Un autre jeu, ou un autre profil : tout est remis à zéro, puis lu. Contrat 1.79 : `jeu`, le jeu de Nexus déjà lu
   * (un autre jeu de la collection vient d'être choisi) — tout le reste est remis à zéro et relu pour lui. */
  ouvrir(id: number, titre: string, canape: boolean, jeu?: JeuNexusPc) {
    this.fermer();
    this.generation++;
    this.ouverture++;
    this.id = id;
    this.titre = titre;
    this.canape = canape;
    this.jeu = null;
    this.savoir = null;
    this.poses = [];
    this.erreurJeu = null;
    this.sansDomaine = false;
    this.demande = null;
    this.demandeEnCours = false;
    this.erreurDemande = null;
    this.correspondanceEchec = null;
    this.savoirLu = false;
    this.sansCache = false;
    this.onglet = 'recommandes';
    this.tri = 'endorsements';
    this.q = '';
    this.oublierCategorie();
    this.parOnglet = { recommandes: vide(), essentiels: vide(), tous: vide() };
    this.action = null;
    this.charge = false;
    // Contrat 1.79 : le jeu déjà lu reste affiché pendant la relecture (le sélecteur de la collection ne disparaît pas).
    if (jeu) this.jeu = jeu;
    void this.lireTout(this.generation, jeu);
  }

  /** Contrat 1.79 : les jeux de la collection à proposer (vide : un jeu simple, aucun sélecteur). */
  get sousJeux(): EntreeCollectionPc[] {
    return sousJeuxAProposer(this.jeu);
  }

  /** Contrat 1.79 : 🎮 un autre jeu de la collection, choisi par la personne : gardé par le cœur pour ce profil, puis
   * tout est remis à zéro et relu pour lui (comme une nouvelle ouverture). Rend le jeu de Nexus lu (`null` : rien fait). */
  async choisirSousJeu(domaine: string): Promise<JeuNexusPc | null> {
    if (this.bloque) return null;
    const e = this.sousJeux.find((x) => x.domaine === domaine);
    if (!e || sousJeuIndisponible(e)) return null;
    if (this.jeu?.etat === 'pret' && this.jeu.domaine === domaine) return this.jeu;
    const id = this.id;
    const o = this.ouverture;
    try {
      const j = await api.modsPcJeuNexus(id, domaine, e.sous_titre_fr.trim() || null);
      if (o !== this.ouverture || id !== this.id) return null;
      this.ouvrir(id, this.titre, this.canape, j);
      return j;
    } catch (x) {
      toast(`Impossible : ${motifDuRefus(x)}`, 'erreur');
      return null;
    }
  }

  /** On quitte la page : plus aucune relecture. */
  fermer() {
    if (this.minuterie) clearTimeout(this.minuterie);
    this.minuterie = null;
    this.arreterAttente();
    this.arreterSuiviDemande();
    for (const m of this.relancesHorsLigne.values()) clearTimeout(m);
    this.relancesHorsLigne.clear();
    this.enVol.clear();
    this.memoire.clear();
    this.precedente = null;
    this.erreurTous = null;
    this.generation++;
  }

  private arreterAttente() {
    if (this.minuterieAttente) clearTimeout(this.minuterieAttente);
    this.minuterieAttente = null;
    this.verificationEnAttente = false;
  }

  /** MS3b (revue du contrat) : un type envoyé, mais une page reçue SANS `categorie` à la racine : elle n'est pas filtrée
   * (Firehouse d'avant 1.70, ou filtre ignoré) — jamais montrée comme filtrée : le filtre est retiré (« 🏷 Type : Tous »,
   * étiquettes de type réaffichées). */
  private verifierFiltre(envoyee: string | null, l: ListeModsPc) {
    if (envoyee && !l.categorie && this.categorie === envoyee) this.categorie = null;
  }

  /** MS3b : un autre jeu de Nexus, ou une nouvelle ouverture : aucun filtre, aucun type connu. */
  private oublierCategorie() {
    this.categorie = null;
    this.categoriesServies = null;
  }

  /** 0.246.2 : la clé de ce qui est demandé pour « Tous » (recherche, tri et, MS3b, type de mods). */
  private cleTous(): string {
    return JSON.stringify([this.q.trim(), this.tri, this.categorieEnvoyee]);
  }

  /** 0.246.2 : une page chez Firehouse ; la même page déjà en route n'est JAMAIS redemandée (la question est partagée).
   * MS3b : le type de mods fait partie de la page (filtrée ou non : jamais confondues). */
  private lire(domaine: string, onglet: string, offset: number, count: number, q: string | null, tri: string | null, categorie: string | null): Promise<ListeModsPc> {
    const cle = JSON.stringify([this.id, domaine, onglet, offset, count, q, tri, categorie]);
    let p = this.enVol.get(cle);
    if (!p) {
      const enRoute = api.modsPcListe(this.id, domaine, onglet, offset, count, q, tri, categorie).finally(() => {
        if (this.enVol.get(cle) === enRoute) this.enVol.delete(cle);
      });
      p = enRoute;
      this.enVol.set(cle, p);
    }
    return p;
  }

  private arreterSuiviDemande() {
    if (this.minuterieDemande) clearTimeout(this.minuterieDemande);
    this.minuterieDemande = null;
  }

  /** Le jeu de Nexus, puis (s'il est connu) le savoir, les mods posés, la page de l'onglet et le total de tous. */
  private async lireTout(g: number, jeu?: JeuNexusPc) {
    const id = this.id;
    try {
      // M2d : la demande gardée pour ce jeu et ce profil (relue chez Firehouse si une minute est passée).
      const dem = await this.lireDemande();
      if (!this.vivante(g)) return;
      this.demande = dem;
      if (demandeSuivie(dem) && !this.erreurDemande) this.planifierDemande(g);
      let j: JeuNexusPc;
      try {
        j = jeu ?? (await api.modsPcJeuNexus(id));
      } catch (e) {
        // Le jeu de Nexus n'a pas pu être lu : dit, et une demande à Firehouse est proposée.
        if (this.vivante(g)) {
          this.erreurJeu = motifDuRefus(e);
          this.sansDomaine = true;
        }
        return;
      }
      if (!this.vivante(g)) return;
      this.jeu = j;
      this.sansDomaine = false;
      if (j.etat !== 'pret' || !j.domaine) {
        this.charge = true;
        return;
      }
      const d = j.domaine;
      this.savoirLu = false;
      const lireSavoir = Promise.all([
        Promise.resolve()
          .then(() => api.modsPcSavoir(id, d))
          .catch((e) => ({ erreur: motifDuRefus(e) })),
        Promise.resolve()
          .then(() => api.modsInstalles(id))
          .catch(() => [] as ModInstalle[]),
      ]).then(([savoir, poses]) => {
        if (!this.vivante(g)) return;
        this.savoir = 'erreur' in savoir ? null : savoir;
        if ('erreur' in savoir) this.erreurJeu = savoir.erreur;
        this.poses = poses;
        this.savoirLu = true;
      });
      // CL-a (18/12) : les recommandés et les essentiels n'ont besoin ni du savoir ni de la version du jeu : leur page
      // part EN MÊME TEMPS que le savoir (avant : l'un après l'autre). « Tous » a besoin de la version : après.
      const lirePremiere = this.onglet === 'tous' ? lireSavoir.then(() => (this.vivante(g) ? this.lirePage(g, 'tous', 0) : 0)) : this.lirePage(g, this.onglet, 0);
      // Lot CL (U5) : la liste se montre dès sa première page, sans attendre le savoir (« Installer » attend, grisé, avec
      // « Frogtend vérifie comment poser… »).
      void lirePremiere.then(() => {
        if (this.vivante(g)) this.charge = true;
      });
      await Promise.all([lireSavoir, lirePremiere]);
      if (!this.vivante(g)) return;
      // CL-a : « Tous » n'est plus lu à l'ouverture (ni ses relectures) : seulement quand il s'affiche. Son nombre
      // (« Tous (28 984) ») vient de sa page GARDÉE pour ce profil s'il y en a une (CL-b) ; sinon « Tous » sans nombre
      // jusqu'à sa première lecture — jamais un nombre inventé.
      if (this.onglet !== 'tous' && this.savoir?.version_exe && !this.sansCache) void this.montrerGardee(g, 'tous', d, this.paquet, this.tri, this.categorieEnvoyee);
    } catch (e) {
      if (this.vivante(g)) this.erreurJeu = motifDuRefus(e);
    } finally {
      if (this.vivante(g)) this.charge = true;
    }
  }

  /** Une page d'un onglet (offset 0 : la remplace ; sinon : l'ajoute, mods déjà affichés écartés). Rend le nombre ajouté. */
  private async lirePage(g: number, onglet: string, offset: number): Promise<number> {
    const d = this.domaine;
    if (!d) return 0;
    if (onglet === 'tous' && !this.savoir?.version_exe) return 0;
    const q = onglet === 'tous' ? this.q.trim() || null : null;
    const tri = onglet === 'tous' ? this.tri : null;
    const categorie = this.categorieEnvoyee;
    const count = this.paquet;
    // CL-b : une première page sans recherche, rien d'affiché encore : celle gardée pour ce profil s'affiche tout de
    // suite (avec sa date), pendant que la relecture part EN MÊME TEMPS (jamais après : la question part tout de suite,
    // comme avant). Une relecture revenue la première passe devant (la page gardée n'est alors pas montrée).
    const e0 = this.parOnglet[onglet];
    const gardee = offset === 0 && !q && !this.sansCache && e0.total === null && !e0.mods.length ? this.montrerGardee(g, onglet, d, count, tri, categorie) : null;
    if (onglet === this.onglet) this.enChargement = true;
    try {
      const l = await this.lire(d, onglet, offset, count, q, tri, categorie);
      if (!this.vivante(g)) return 0;
      // MS3b : les types servis (absents : un Firehouse d'avant 1.70, plus de filtre).
      if (l.categories?.length) this.categoriesServies = l.categories;
      else if (this.categoriesServies) this.oublierCategorie();
      this.verifierFiltre(categorie, l);
      const e = this.parOnglet[onglet];
      // CL-b : la page gardée, relue IDENTIQUE : rien ne bouge à l'écran (ni la liste, ni l'ordre, ni le focus) ; elle
      // devient simplement « lue » (date retirée, « Installer » permis, verdicts en cours relus comme d'habitude).
      if (offset === 0 && e.garde !== undefined && e.empreinte === empreintePage(l)) {
        e.garde = undefined;
        e.empreinte = undefined;
        e.horsLigne = false;
        e.motifGarde = undefined;
        e.erreur = null;
        e.lues = new Map([[0, Date.now()]]);
        e.aRelire = l.verifications_en_cours > 0 ? new Map([[0, count]]) : new Map();
        if (onglet === 'tous') {
          this.arreterAttente();
          this.precedente = null;
          this.erreurTous = null;
        }
        if (e.aRelire.size) this.planifierRelecture(g);
        return l.mods.length;
      }
      // CL-b : la page gardée a changé : remplacée ; la ligne qui avait la sélection la garde (ou sa voisine).
      const remplaceGardee = offset === 0 && e.garde !== undefined && onglet === this.onglet;
      const choisie = remplaceGardee ? this.ligneChoisie() : '';
      if (choisie) this.ordre = this.vue.ordreVisible();
      const { mods, ajoutes } = offset === 0 ? { mods: ajouterPage([], l.mods).mods, ajoutes: l.mods.length } : ajouterPage(e.mods, l.mods);
      const aRelire = offset === 0 ? new Map<number, number>() : new Map(e.aRelire);
      if (l.verifications_en_cours > 0) aRelire.set(offset, count);
      const lues = offset === 0 ? new Map<number, number>() : new Map(e.lues);
      lues.set(offset, Date.now());
      // Une page vide avant le total annoncé : la liste s'arrête là (jamais un « Voir de plus » qui ne ferait rien).
      const suivant = offset + l.mods.length;
      const total = l.mods.length === 0 && offset > 0 ? suivant : l.total;
      this.parOnglet[onglet] = { mods, total, suivant, derniere: l, erreur: null, aRelire, lues };
      if (onglet === 'tous') {
        this.arreterAttente();
        this.precedente = null;
        if (offset === 0) this.erreurTous = null;
      }
      if (aRelire.size) this.planifierRelecture(g);
      if (choisie) void this.rendreFocus(choisie);
      return ajoutes;
    } catch (x) {
      // CL-b : la page gardée (lue sur le disque, rapide) est d'abord montrée si elle arrive : un échec de la relecture
      // se juge ensuite (Firehouse injoignable : elle reste, hors ligne).
      if (gardee) await gardee;
      if (!this.vivante(g)) return 0;
      if (onglet === 'tous' && estRelectureTropTot(x)) {
        // 0.246.2 : le cœur garde le rythme des 30 s : rien n'est vidé ni dit comme une erreur ; la liste affichée (ou
        // celle d'avant ce tri, cette recherche) reste, et la page est relue d'elle-même après le délai.
        const e = this.parOnglet.tous;
        if (!e.mods.length && this.precedente?.mods.length)
          this.parOnglet.tous = { ...this.precedente, erreur: null, aRelire: new Map(), lues: new Map(), provisoire: true };
        this.attendrePuisRelire(g, offset);
        return 0;
      }
      // CL-b : la relecture d'une page gardée en échec. Un refus DÉFINITIF (jeton refusé, jeu inconnu ou caché à ce
      // profil) : elle s'efface (le cœur a effacé son fichier), le motif est dit comme d'habitude, et le focus qui était
      // dans la liste va à la ligne de secours (jamais perdu). Une panne passagère (réseau, 5xx) : elle reste, marquée
      // hors ligne, et elle est relue toute seule. Tout autre refus (quota 429, réponse inutilisable) : elle reste,
      // marquée, avec le motif ; rien n'est relu tout seul (le cœur ne rejoue pas ce refus).
      const eg = this.parOnglet[onglet];
      let focusARendre = false;
      if (offset === 0 && eg.garde !== undefined) {
        if (!effaceListeGardee(x)) {
          eg.horsLigne = firehouseInjoignable(x);
          eg.motifGarde = eg.horsLigne ? undefined : motifDuRefus(x);
          if (eg.horsLigne) this.relancerHorsLigne(g, onglet);
          return 0;
        }
        focusARendre = onglet === this.onglet && this.ligneChoisie() !== '';
        if (focusARendre) this.ordre = this.vue.ordreVisible();
        this.parOnglet[onglet] = vide();
      }
      // 0.246.3 : la première page d'une recherche ou d'un tri de « Tous » en échec, alors qu'une liste était affichée :
      // cette liste reste (provisoire), le motif est dit au-dessus ; jamais une liste vidée.
      if (onglet === 'tous' && offset === 0 && this.precedente?.mods.length) {
        this.parOnglet.tous = { ...this.precedente, erreur: null, aRelire: new Map(), lues: new Map(), provisoire: true };
        this.erreurTous = motifDuRefus(x);
        return 0;
      }
      this.parOnglet[onglet] = { ...this.parOnglet[onglet], erreur: motifDuRefus(x) };
      if (focusARendre) void this.rendreFocus('');
      return 0;
    } finally {
      if (this.vivante(g) && onglet === this.onglet) this.enChargement = false;
    }
  }

  /** La clé de la ligne de la liste qui a le focus (`''` : le focus n'est pas dans la liste de cette source). */
  private ligneChoisie(): string {
    const { conteneur } = this.vue.lieuDuFocus();
    const a = document.activeElement as HTMLElement | null;
    if (!conteneur || !a || !conteneur.contains(a)) return '';
    return a.closest<HTMLElement>('li[data-cle]')?.dataset.cle ?? '';
  }

  /** Lot CL (U2) : une page gardée HORS LIGNE est relue toute seule après [`RELECTURE_VERDICTS_MS`] (une seule attente
   * par onglet), tant qu'elle reste hors ligne ; jamais pendant une partie (l'attente reprend), plus rien en quittant la
   * page (`fermer`). Relue identique : rien ne bouge ; changée : remplacée, la sélection gardée. */
  private relancerHorsLigne(g: number, onglet: string) {
    if (this.relancesHorsLigne.has(onglet) || !this.vivante(g)) return;
    this.relancesHorsLigne.set(
      onglet,
      setTimeout(() => {
        this.relancesHorsLigne.delete(onglet);
        if (!this.vivante(g)) return;
        const e = this.parOnglet[onglet];
        if (!e || e.garde === undefined || !e.horsLigne) return;
        if (lancementImpossible()) {
          this.relancerHorsLigne(g, onglet);
          return;
        }
        void this.lirePage(g, onglet, 0);
      }, RELECTURE_VERDICTS_MS),
    );
  }

  /** CL-b : la première page GARDÉE pour ce profil (rien n'est demandé à Firehouse), affichée tant que rien d'autre ne
   * l'a été : sa date est dite, « Installer » et « Voir de plus » attendent sa relecture, et ses verdicts « en cours » ne
   * valent jamais comme définitifs (aucune relecture n'est programmée d'après elle). Rien de gardé, une erreur, un autre
   * profil : rien ne change. */
  private async montrerGardee(g: number, onglet: string, d: string, count: number, tri: string | null, categorie: string | null) {
    const r = await Promise.resolve()
      .then(() => api.modsPcListeGardee(this.id, d, onglet, count, tri, categorie, etat.profilOuvert?.id ?? null))
      .catch(() => null);
    if (!r?.liste || !Array.isArray(r.liste.mods) || !this.vivante(g) || this.domaine !== d) return;
    const e = this.parOnglet[onglet];
    // Une vraie lecture est déjà arrivée : elle passe toujours devant.
    if (e.total !== null || e.mods.length) return;
    const l = r.liste;
    if (l.categories?.length && !this.categoriesServies) this.categoriesServies = l.categories;
    this.parOnglet[onglet] = {
      mods: ajouterPage([], l.mods).mods,
      total: l.total,
      suivant: l.mods.length,
      derniere: l,
      erreur: null,
      aRelire: new Map(),
      lues: new Map(),
      garde: r.garde_le_ms,
      empreinte: empreintePage(l),
    };
    // La liste se montre tout de suite (sans attendre le savoir ni la relecture).
    if (onglet === this.onglet) this.charge = true;
  }

  /** Relit, au plus toutes les 30 s, les pages de « Tous » dont des verdicts sont en cours ; s'arrête en quittant la page
   * ou au lancement d'une partie. */
  private planifierRelecture(g: number) {
    if (this.minuterie || !this.vivante(g)) return;
    this.minuterie = setTimeout(() => {
      this.minuterie = null;
      void this.relireVerdicts(g);
    }, RELECTURE_VERDICTS_MS);
  }

  /** 0.246.2 : une page de « Tous » refusée « trop tôt » : relue d'elle-même après le délai (une seule attente à la fois). */
  private attendrePuisRelire(g: number, offset: number) {
    this.verificationEnAttente = true;
    if (this.minuterieAttente) return;
    this.minuterieAttente = setTimeout(() => {
      this.minuterieAttente = null;
      if (!this.vivante(g)) return;
      const e = this.parOnglet.tous;
      // La page attendue : la première (liste vide ou celle d'avant), ou la suivante de la liste affichée.
      // CL-b : une page gardée pas encore relue attend aussi sa première page.
      const page = e.provisoire || e.garde !== undefined || e.total === null ? 0 : offset === e.suivant ? offset : null;
      if (page === null) {
        this.verificationEnAttente = false;
        return;
      }
      // Pendant une partie : rien ne part ; l'attente reprend (jamais une liste vide dite « aucun mod »).
      if (lancementImpossible()) {
        this.attendrePuisRelire(g, offset);
        return;
      }
      void this.lirePage(g, 'tous', page);
    }, RELECTURE_VERDICTS_MS);
  }

  private async relireVerdicts(g: number) {
    if (!this.vivante(g) || lancementImpossible()) return;
    const d = this.domaine;
    const e = this.parOnglet.tous;
    if (!d || !e.aRelire.size) return;
    const q = this.q.trim() || null;
    for (const [offset, count] of [...e.aRelire]) {
      // 0.246.2 : une page lue il y a moins de 30 s (« Voir de plus » tout juste) attend le tour suivant.
      const lue = this.parOnglet.tous.lues.get(offset);
      if (lue !== undefined && Date.now() - lue < RELECTURE_MIN_MS) continue;
      try {
        const l = await this.lire(d, 'tous', offset, count, q, this.tri, this.categorieEnvoyee);
        if (!this.vivante(g)) return;
        this.verifierFiltre(this.categorieEnvoyee, l);
        majVerdicts(this.parOnglet.tous.mods, l.mods);
        if (l.verifications_en_cours > 0) this.parOnglet.tous.aRelire.set(offset, count);
        else this.parOnglet.tous.aRelire.delete(offset);
        this.parOnglet.tous.lues.set(offset, Date.now());
        this.parOnglet.tous.derniere = l;
      } catch {
        // Trop tôt (le cœur garde le rythme des 30 s) ou Firehouse injoignable : la page sera relue au tour suivant.
      }
    }
    if (this.vivante(g) && this.parOnglet.tous.aRelire.size) this.planifierRelecture(g);
  }

  changerOnglet(o: string) {
    if (o === this.onglet) return;
    // Une recherche en cours s'efface avec l'onglet : ses résultats aussi (jamais une liste trouvée sous un champ vide).
    if (this.q.trim()) this.oublierRecherche();
    this.onglet = o;
    const e = this.parOnglet[o];
    // Déjà lu (sans recherche) : rien à redemander ; sinon la première page. CL-b : une page seulement GARDÉE (le nombre
    // de « Tous », ou une relecture en échec) est relue.
    if (e && e.total !== null && !e.erreur && (e.garde === undefined || (!e.horsLigne && !e.motifGarde && o !== 'tous'))) return;
    // 0.246.2 : « Tous » refusé « trop tôt » attend déjà sa relecture ; ou lu il y a moins de 30 s (avant une recherche
    // oubliée) : réaffiché, rien n'est redemandé.
    if (o === 'tous' && (this.minuterieAttente || this.reprendreTous())) return;
    void this.lirePage(this.generation, o, 0);
  }

  /** 0.246.2 : « Tous » pour cette recherche et ce tri a été reçu il y a moins de 30 s : réaffiché tel quel (vrai), sans
   * rien redemander (le cœur le refuserait). */
  private reprendreTous(): boolean {
    const m = this.memoire.get(this.cleTous());
    const lu = m?.lues.get(0);
    if (!m || lu === undefined || Date.now() - lu >= RELECTURE_MIN_MS) return false;
    this.parOnglet.tous = m;
    if (m.aRelire.size) this.planifierRelecture(this.generation);
    return true;
  }

  /** 0.246.2 : « Tous » tel qu'il est affiché, gardé sous sa recherche et son tri (avant qu'ils changent). */
  private garderTous() {
    const e = this.parOnglet.tous;
    if (e.total !== null && !e.erreur && !e.provisoire && e.lues.has(0)) this.memoire.set(this.cleTous(), e);
  }

  rechercher(q: string) {
    // La même recherche n'est redemandée que si elle avait échoué (le cœur dit lui-même s'il est encore trop tôt).
    if (q.trim() === this.q.trim() && !(this.erreurTous && this.onglet === 'tous')) return;
    this.garderTous();
    this.q = q;
    // Une nouvelle recherche : les relectures et réponses d'avant sont jetées ; « Tous » relu tout de suite s'il est
    // affiché, sinon à son ouverture.
    if (this.onglet === 'tous') this.relancer();
    else this.oublierRecherche();
  }

  /** La recherche oubliée : « Tous » repart de zéro (relu à son ouverture). */
  private oublierRecherche() {
    this.garderTous();
    this.q = '';
    if (this.minuterie) clearTimeout(this.minuterie);
    this.minuterie = null;
    this.arreterAttente();
    this.precedente = null;
    this.erreurTous = null;
    this.generation++;
    this.parOnglet.tous = vide();
  }

  trier(t: string) {
    if (t === this.tri || !TRIS_NEXUS.some((x) => x.cle === t)) return;
    this.garderTous();
    this.tri = t;
    this.relancer();
  }

  /** MS3b : filtre par type de mods (`null` : tous les types), dans les trois onglets (Firehouse filtre partout).
   * L'onglet affiché repart de sa première page (les réponses d'avant sont jetées) ; les autres sont relus à leur
   * ouverture ; la recherche est GARDÉE (`q` : une recherche tapée pas encore partie, envoyée avec, en une question).
   * MS3c (relevé de MS3b) : un autre onglet dont le nombre était affiché (« ⭐ Recommandés (12) ») voit sa première page
   * relue tout de suite pour ce type : son nombre reste juste, jamais périmé ni disparu jusqu'à sa réouverture. */
  filtrerCategorie(c: string | null, q?: string) {
    if (c !== null && !this.categories?.some((x) => x.cle === c)) return;
    const nq = q !== undefined && this.onglet === 'tous' ? q : this.q;
    if (c === this.categorie && nq.trim() === this.q.trim()) return;
    this.garderTous();
    this.categorie = c;
    this.q = nq;
    const aRecompter = (['recommandes', 'essentiels'] as const).filter((o) => o !== this.onglet && this.parOnglet[o].total !== null);
    for (const o of ['recommandes', 'essentiels'] as const) if (o !== this.onglet) this.parOnglet[o] = vide();
    if (this.onglet === 'tous') {
      this.relancer();
      for (const o of aRecompter) void this.lirePage(this.generation, o, 0);
      return;
    }
    if (this.minuterie) clearTimeout(this.minuterie);
    this.minuterie = null;
    this.arreterAttente();
    this.generation++;
    this.erreurTous = null;
    this.precedente = null;
    this.parOnglet[this.onglet] = vide();
    this.parOnglet.tous = vide();
    const g = this.generation;
    void this.lirePage(g, this.onglet, 0);
    for (const o of aRecompter) void this.lirePage(g, o, 0);
    // Le total de « Tous » pour ce type, comme à l'ouverture : CL-a, jamais lu tant que « Tous » ne s'affiche pas ;
    // reçu il y a moins de 30 s, ou gardé pour ce profil (CL-b), il est dit.
    if (this.savoir?.version_exe && !this.reprendreTous() && !this.sansCache && this.domaine)
      void this.montrerGardee(g, 'tous', this.domaine, this.paquet, this.tri, this.categorieEnvoyee);
  }

  /** Repart de la première page de « Tous » (recherche ou tri changés) : les réponses d'avant sont jetées. 0.246.2 : ce
   * tri, cette recherche reçus il y a moins de 30 s sont réaffichés sans rien redemander. */
  private relancer() {
    if (this.minuterie) clearTimeout(this.minuterie);
    this.minuterie = null;
    this.arreterAttente();
    this.generation++;
    this.erreurTous = null;
    const e = this.parOnglet.tous;
    if (this.reprendreTous()) {
      this.precedente = null;
      return;
    }
    // La liste affichée est gardée de côté : si le cœur refuse « trop tôt », c'est elle qui reste à l'écran.
    if (e.mods.length) this.precedente = e;
    this.parOnglet.tous = vide();
    void this.lirePage(this.generation, 'tous', 0);
  }

  async chargerSuite(): Promise<number> {
    if (this.enChargement || this.auPlafond || this.encore <= 0) return 0;
    const o = this.onglet;
    const n = await this.lirePage(this.generation, o, this.courant.suivant);
    // Un échec de la page suivante est dit (la liste déjà là reste affichée).
    const e = this.parOnglet[o]?.erreur;
    if (e) {
      toast(`Firehouse n’a pas répondu : ${e} Réessaie.`, 'erreur');
      this.parOnglet[o] = { ...this.parOnglet[o], erreur: null };
    }
    return n;
  }

  /** Après une partie : les mods posés sont relus, la relecture des verdicts reprend. */
  async relire() {
    const g = this.generation;
    const poses = await api.modsInstalles(this.id).catch(() => null);
    if (!this.vivante(g)) return;
    if (poses) this.poses = poses;
    if (this.parOnglet.tous.aRelire.size) this.planifierRelecture(g);
  }

  /** 🔎 Le jeu de Nexus choisi par la personne (Firehouse n'était pas sûr), ou un autre (`changer`). */
  async choisirJeu(changer = false) {
    if (this.bloque) return;
    const id = this.id;
    let j = this.jeu;
    try {
      if (changer) {
        j = await api.modsPcJeuNexus(id, null, null, true);
        if (id !== this.id) return;
      }
      if (j?.etat === 'a_choisir') {
        const c = await choisir(
          '🔎 Quel jeu sur Nexus Mods ?',
          j.candidats.map((x) => ({ valeur: x, libelle: libelleCandidat(x), detail: detailCandidat(x) })),
          'Firehouse n’est pas sûr du jeu de Nexus Mods qui correspond à celui-ci : choisis-le (ou annule).',
        );
        if (!c || id !== this.id) return;
        // C4 : seul ce choix parmi les candidats proposés peut être dit à Firehouse.
        j = await api.modsPcJeuNexus(id, c.domaine, c.nom, false, true);
        if (id !== this.id) return;
        // Contrat 1.66 : ce qu'est devenu ce choix chez Firehouse (jeu Epic) : un succès en passant, un échec qui reste
        // (U3) près de « Changer de jeu Nexus ».
        const dit = texteCorrespondance(j);
        this.correspondanceEchec = dit?.dure ? dit.texte : null;
        if (dit && !dit.dure) toast(dit.texte, dit.type);
      }
      if (!j || id !== this.id) return;
      this.fermer();
      this.generation++;
      this.parOnglet = { recommandes: vide(), essentiels: vide(), tous: vide() };
      this.savoir = null;
      this.oublierCategorie();
      this.charge = false;
      // CL-b : un autre jeu de Nexus : tout est relu chez Firehouse (rien depuis le cache jusqu'à la réouverture).
      this.sansCache = true;
      await this.lireTout(this.generation, j);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** M2d : relit la demande au plus une fois par minute (le cœur tient aussi le rythme), tant que la page est ouverte ;
   * arrêtée à `pret` (la liste s'affiche) ou `echec` (le motif est dit). */
  private planifierDemande(g: number) {
    if (this.minuterieDemande || !this.vivante(g)) return;
    this.minuterieDemande = setTimeout(() => {
      this.minuterieDemande = null;
      void this.relireDemande(g);
    }, RELECTURE_DEMANDE_MS);
  }

  /** La demande gardée (relue chez Firehouse au plus une fois par minute par le cœur). Un jeton refusé : dit, et le
   * suivi s'arrête (jamais rejoué en boucle) ; toute autre erreur : rien (relue au tour suivant). */
  private async lireDemande(): Promise<DemandeModsPc | null> {
    try {
      // Contrat 1.79 : la demande de CE jeu de Nexus (une collection en a une par jeu ; `null` : celui que suit le cœur).
      return await api.modsPcDemande(this.id, etat.profilOuvert?.id ?? null, this.domaine);
    } catch (e) {
      if (estErreurCoeur(e) && e.sorte === 'jeton_refuse') this.erreurDemande = motifDuRefus(e);
      return this.demande;
    }
  }

  private async relireDemande(g: number) {
    if (!this.vivante(g)) return;
    const d = await this.lireDemande();
    if (!this.vivante(g)) return;
    if (d) this.demande = d;
    if (this.erreurDemande) return;
    if (d?.etat === 'pret') {
      // Prête sous un autre jeu de Nexus que celui retenu : proposé, jamais pris en silence.
      if (this.domainePropose) {
        await this.proposerDomaine();
        return;
      }
      this.annonce = 'Firehouse a préparé les mods de ce jeu : la liste arrive.';
      await this.relireApresDemande(g);
      return;
    }
    if (d?.etat === 'echec') this.annonce = this.texteDemande ?? '';
    if (demandeSuivie(this.demande)) this.planifierDemande(g);
  }

  /** « Firehouse a préparé « X » : l'utiliser ? » (fenêtre maison) ; oui : X est retenu pour ce profil et ce jeu, et
   * la liste est relue. */
  async proposerDomaine() {
    const d = this.demande;
    const x = this.domainePropose;
    if (!d || !x || this.bloque) return;
    const id = this.id;
    const o = this.ouverture;
    const oui = await confirmer(`📦 Utiliser les mods préparés par Firehouse ?`, { message: texteDomainePropose(d, this.domaine), libelleValider: `✅ Utiliser « ${x} »` });
    if (!oui || o !== this.ouverture || id !== this.id) return;
    try {
      const j = await api.modsPcJeuNexus(id, x, null);
      if (o !== this.ouverture || id !== this.id) return;
      this.jeu = j;
      this.annonce = 'Les mods préparés par Firehouse arrivent.';
      await this.relireApresDemande(this.generation);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** La demande est prête : le jeu de Nexus (retenu par le cœur pour ce profil et ce jeu), puis la liste. */
  private async relireApresDemande(g: number) {
    if (!this.vivante(g)) return;
    this.fermer();
    const g2 = this.generation;
    this.parOnglet = { recommandes: vide(), essentiels: vide(), tous: vide() };
    this.savoir = null;
    this.oublierCategorie();
    this.erreurJeu = null;
    this.sansDomaine = false;
    this.charge = false;
    // CL-b : les mods tout juste préparés par Firehouse : relus chez lui, jamais depuis le cache.
    this.sansCache = true;
    await this.lireTout(g2);
    if (!this.vivante(g2)) return;
    // Le bouton « Demander » a disparu : la sélection va au premier mod (sinon « ← Retour »), au canapé comme au bureau.
    await this.rendreFocus('');
  }

  /** 📨 Demande à Firehouse de préparer les mods de ce jeu (accord simple ; rien n'est téléchargé sur le PC). */
  async demander() {
    if (this.bloque || !(this.peutDemander || this.peutRedemander)) return;
    const id = this.id;
    const o = this.ouverture;
    const g = this.generation;
    const oui = await confirmer('📨 Demander les mods de ce jeu à Firehouse ?', { message: texteAccordDemande(this.titre), libelleValider: '📨 Demander' });
    if (!oui || o !== this.ouverture || id !== this.id) return;
    this.demandeEnCours = true;
    try {
      const d = await api.modsPcDemander(id, etat.profilOuvert?.id ?? null, this.domaine);
      if (o !== this.ouverture || !this.vivante(g)) return;
      this.demande = d;
      this.erreurDemande = null;
      if (d.etat === 'pret') {
        this.demandeEnCours = false;
        if (this.domainePropose) {
          await this.proposerDomaine();
          return;
        }
        this.annonce = 'Firehouse a déjà préparé les mods de ce jeu : la liste arrive.';
        await this.relireApresDemande(g);
        return;
      }
      this.annonce = this.texteDemande ?? '';
      if (demandeSuivie(d)) this.planifierDemande(g);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      if (o === this.ouverture) this.demandeEnCours = false;
    }
    if (o === this.ouverture) await this.rendreFocus('');
  }

  /** Après une action, le focus revient à la ligne du mod (ou à la suivante), jamais en haut de la page. */
  private async rendreFocus(cle: string) {
    await tick();
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const { conteneur, secours } = this.vue.lieuDuFocus();
    const lignes = [...(conteneur?.querySelectorAll<HTMLElement>('li[data-cle]') ?? [])];
    const cible = cibleDuFocus(lignes, cle, this.ordre, secours);
    if (cible) selectionner(cible);
  }

  /** Les noms des mods des listes déjà lues (un prérequis sans fiche est dit par son nom). */
  private nomsConnus(): Map<number, string> {
    const n = new Map<number, string>();
    for (const e of Object.values(this.parOnglet)) for (const m of e.mods) if (m.nom?.trim() && !n.has(m.mod_id)) n.set(m.mod_id, m.nom.trim());
    return n;
  }

  /** La commande d'une ligne : installer (accord chiffré d'abord), ou retirer un mod posé par Frogtend. */
  async agir(m: ModNexusVu) {
    if (this.desactivee(m)) return;
    const d = this.domaine;
    if (!d) return;
    const o = this.ouverture;
    const id = this.id;
    this.action = m.cle;
    this.ordre = this.vue.ordreVisible();
    try {
      if (m.pose) await retirerModPose(id, m.pose);
      else await installerModNexus(id, d, { mod_id: m.mod.mod_id, nom: m.nom, compatibilite: m.mod.compatibilite ?? null }, this.nomsConnus());
    } catch (x) {
      toast(`Impossible : ${motifDuRefus(x)}`, 'erreur');
    } finally {
      if (o === this.ouverture) {
        this.action = null;
        const poses = await api.modsInstalles(id).catch(() => null);
        if (o === this.ouverture && poses) this.poses = poses;
        // CL-b : après une installation ou un retrait, une liste encore GARDÉE (pas relue, ou hors ligne) est relue.
        if (o === this.ouverture && this.courant.garde !== undefined) void this.lirePage(this.generation, this.onglet, 0);
      }
    }
    if (o === this.ouverture) await this.rendreFocus(m.cle);
  }
}
