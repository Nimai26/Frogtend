// 🧩 M2a (03/12) : la source « mods d'un jeu PC » de la page des mods (`PageModsPc.svelte`, bureau et canapé). Elle lit
// trois choses, chacune seule (un échec n'en cache jamais une autre) : les mods posés par Frogtend (le disque, même hors
// ligne), ceux que Firehouse propose (contrat 1.19), et l'état des anciens mods de Vortex (lot M1). Ses actions sont
// celles qui existaient déjà : retirer un mod posé et installer un mod proposé (`jeu.svelte.ts`), remettre ou ranger de
// nouveau un ancien mod de Vortex (`actionsVortex.ts`). Une seule action à la fois ; après chacune, tout est relu et le
// focus revient à la ligne (ou à la suivante), jamais en haut de la page. Valable pour N'IMPORTE QUEL jeu PC.
// M2b (03/12) : une quatrième lecture, les anciennes archives de mods reconnues sur Nexus (gardées pour le profil,
// lisibles hors ligne), et « 🔎 Reconnaître mes anciens mods » (accord chiffré, lecture seule).
// 06/12 (Seb : « la description du mod manque ») : un mod de Nexus posé avant que sa fiche française soit notée au
// manifeste (ou dont la fiche notée n'est pas pour tous) a sa fiche lue chez Firehouse APRÈS la liste (jamais
// bloquante), une fois par mod et par profil pour la session ; toutes appliquées d'un coup à la fin (la liste ne bouge
// pas sous la main) ; hors ligne, rien (sans erreur), et la boucle s'arrête à la première erreur. Le manifeste n'est
// jamais réécrit pour elle.
import { api, type EtatVortex, type ModInstalle, type ReconnaissanceAnciens } from '$lib/api';
import { cibleDuFocus } from '$lib/contenus/mods';
import type { SourceMods, VueMods } from '$lib/contenus/sourceMods';
import { choisir, confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { etat, reglerPc } from '$lib/etat.svelte';
import { choisirDossierAnciensMods } from '$lib/reglages/choixDossier';
import { motifDuRefus } from '$lib/dialogues/messages';
import { installerModPropose, lancementImpossible, retirerModPose } from '$lib/ludotheque/jeu.svelte';
import { selectionner } from '$lib/taodbox/manette.svelte';
import { tick } from 'svelte';
import { actionRemettre, actionRetirerMod, actionToutRanger, actionToutRemettre, type ActionVortex } from './actionsVortex';
import { bilanAnciens, empechementAnciens, optionsCandidats, optionsSousDossiers, texteAccordAnciens } from './anciens';
import type { ModJeu } from './mods';
import { avecProgres } from './progres.svelte';
import {
  commandePc,
  dansOngletPc,
  FILTRES_PC,
  indexRecherchePc,
  lignesATrouver,
  lignesInstalles,
  modsPcVus,
  MOTIF_RETRAIT_INTERROMPU,
  ONGLETS_PC,
  pourquoiVidePc,
  repondAuFiltrePc,
  cleFiche,
  ficheCourte,
  fichesAManquer,
  type FicheCourte,
  type FichesLues,
  type ModPcVu,
} from './modsPc';
import { motifVerrou, trier } from './vortex';

/** Les fiches françaises déjà lues chez Firehouse, par profil puis par mod (`null` : Firehouse n'en a pas), pour la
 * session : jamais redemandées à chaque relecture, jamais montrées à un autre profil. */
const fichesDeLaSession = new Map<string, Map<string, FicheCourte | null>>();
/** Une lecture qui a échoué (hors ligne) : l'heure, pour ne la retenter qu'après un moment. */
const echecsFiches = new Map<string, number>();
/** Le délai avant de retenter une fiche qui n'a pas pu être lue (Firehouse injoignable). */
export const REESSAI_FICHE_MS = 5 * 60 * 1000;

/** Oublie les fiches gardées pour la session (les tests). */
export function oublierFichesDeLaSession() {
  fichesDeLaSession.clear();
  echecsFiches.clear();
}

/** Deux listes de fiches identiques (mêmes clés, mêmes fiches) : rien à changer à l'écran. */
function memesFiches(a: FichesLues, b: FichesLues): boolean {
  if (a.size !== b.size) return false;
  for (const [k, v] of b) if (!a.has(k) || a.get(k) !== v) return false;
  return true;
}

export class ModsPcJeu implements SourceMods<ModPcVu> {
  id = $state(0);
  titre = $state('');
  /** Le jeu peut recevoir des mods de Frogtend (sinon : seulement les anciens mods de Vortex). */
  possibles = $state(false);
  poses = $state<ModInstalle[]>([]);
  /** `null` : Firehouse n'a pas répondu (on peut retirer, pas ajouter). */
  proposes = $state<ModJeu[] | null>(null);
  /** TM2 : la page « mods et correctifs » du jeu (PCGamingWiki…) servie par Firehouse avec les mods proposés (`null` :
   * aucune, ou Firehouse n'a pas répondu) — en pied de « 📚 Trouver des mods », au bureau seulement. */
  pageMods = $state<string | null>(null);
  vortex = $state<EtatVortex | null>(null);
  /** M2b : la dernière reconnaissance des anciennes archives de ce jeu, pour ce profil (`null` : jamais faite). */
  anciens = $state<ReconnaissanceAnciens | null>(null);
  /** Les mods posés n'ont pas pu être lus (le motif du cœur). */
  erreurPoses = $state<string | null>(null);
  charge = $state(false);
  /** L'action en cours (la clé de sa ligne, ou `*` pour toute la liste), de la question à la fin. */
  action = $state<string | null>(null);
  /** M2b : la lecture des anciennes archives est en cours (« ⏹ Arrêter » se montre). */
  enLecture = $state(false);
  /** Ce que le lecteur d'écran entend : l'étape, puis la fin (jamais le pourcentage). */
  annonce = $state('');
  /** Les fiches françaises lues chez Firehouse pour les mods posés sans fiche notée (pour ce profil). */
  fiches = $state<FichesLues>(new Map());

  private lecture = 0;
  private ordre: string[] = [];
  private vue: VueMods = { ordreVisible: () => this.mods.map((m) => m.cle), lieuDuFocus: () => ({ conteneur: null, secours: null }) };

  /** MS2 : la section « 🕰 Anciens mods » (rangés, anciennes archives) est dépliée : leurs lignes sont dans la liste.
   * Repliée d'office (un autre jeu, un autre profil) ; rien n'est jamais effacé pour autant. */
  passeDeplie = $state(false);
  /** MS2 (essai de Seb du 14/12) : avance à chaque repli du passé (voir `SourceMods.retourTout`). */
  retourTout = $state(0);
  /** Toutes les lignes (posés, remis, proposés, rangés, archives), dans l'ordre de l'écran. */
  private toutes = $derived(modsPcVus(this.poses, this.possibles ? this.proposes : [], this.vortex, this.anciens, this.fiches));
  /** MS2 : « 🧩 Installés » — ce qui est dans le jeu, et le passé seulement section dépliée. */
  /** MS2 (revue interface) : les lignes gardées par la vue (une action vient d'y être faite), jamais cachées. */
  gardees = $state<string[]>([]);
  mods = $derived(lignesInstalles(this.toutes, this.passeDeplie, this.gardees));
  suivreGardes(cles: string[]) {
    if (cles.length !== this.gardees.length || cles.some((c, i) => c !== this.gardees[i])) this.gardees = [...cles];
  }
  /** MS2 : les mods proposés par Firehouse, montrés dans « 📚 Trouver des mods » (sans les liens « Sur Nexus Mods »). */
  aTrouver = $derived(lignesATrouver(this.toutes));
  readonly onglets = ONGLETS_PC;
  readonly filtres = FILTRES_PC;

  get messageSansListe(): string | null {
    return null;
  }
  /** Pendant une partie ou un émulateur ouvert seul, ou une action en cours : rien ne bouge. */
  /** MS2 (revue interface) : une action en cours dans une AUTRE source de la même page (un mod de Nexus qui s'installe) :
   * une seule installation à la fois sur la page. Branchée par la page. */
  autreAction: () => boolean = () => false;
  get bloque() {
    return lancementImpossible() || this.action !== null || this.autreAction();
  }
  /** Le motif d'un verrou des anciens mods de Vortex (Vortex ouvert, jeu en cours ; jamais GOG Galaxy), sinon `null`. */
  get verrouVortex(): string | null {
    return motifVerrou(this.vortex?.verrou ?? (lancementImpossible() ? 'partie' : null), false);
  }
  /** Le retrait de Vortex est interrompu : seules la reprise et « Tout remettre » ont un sens (le bloc de Vortex). */
  get retraitInterrompu() {
    return !!this.vortex?.retrait?.en_cours;
  }
  /** Le motif dit en tête de la liste, que les commandes grisées désignent (`aria-describedby`), sinon `null`. */
  get motifLignes(): string | null {
    return this.verrouVortex ?? (this.retraitInterrompu ? MOTIF_RETRAIT_INTERROMPU : null);
  }
  /** Pourquoi la commande de cette ligne est grisée, quand c'est un verrou ou un retrait interrompu (sinon `null` :
   * une action en cours, Firehouse injoignable — dits ailleurs). */
  motifDe(m: ModPcVu): string | null {
    if (!this.desactivee(m)) return null;
    // Lot LO : le verrou n'est plus jamais GOG Galaxy (partie ou Vortex ouvert seulement).
    if (this.verrouVortex) return this.verrouVortex;
    const c = commandePc(m);
    return this.retraitInterrompu && (c === 'ranger' || c === 'remettre') ? MOTIF_RETRAIT_INTERROMPU : null;
  }

  dansOnglet(m: ModPcVu, o: string) {
    return dansOngletPc(m, o);
  }
  repondAuFiltre(m: ModPcVu, f: string) {
    return repondAuFiltrePc(m, f);
  }
  indexRecherche(l: ModPcVu[]) {
    return indexRecherchePc(l);
  }
  pourquoiVide(o: string, f: string | null, r: string, total: number) {
    return pourquoiVidePc(o, f, r, total, this.possibles && this.proposes === null, this.possibles);
  }
  grise(m: ModPcVu) {
    // Une ancienne archive n'a pas de commande (lecture seule), mais elle n'est jamais « éteinte » pour autant.
    return commandePc(m) === null && m.sorte !== 'archive';
  }
  /** La commande se prend-elle au clavier maintenant ? */
  commandeActive(m: ModPcVu): boolean {
    return !this.desactivee(m);
  }
  /** La commande de cette ligne est-elle grisée maintenant ? */
  desactivee(m: ModPcVu): boolean {
    const c = commandePc(m);
    if (c === null || this.bloque) return true;
    if (c === 'ranger' || c === 'remettre') return this.verrouVortex !== null || this.retraitInterrompu;
    // M3a : un outil encore exigé par un mod posé ne se retire pas (le cœur le refuserait).
    if (c === 'retirer' && m.sorte === 'outil' && (m.utilisePar ?? 0) > 0) return true;
    // Installer : Firehouse doit répondre (le cœur reprend le mod dans sa liste) ; ouvrir une page n'écrit rien.
    if (c === 'nexus' || c === 'page') return this.proposes === null;
    // Installer : lot LO (Seb, 15/12, « prévenir seulement ») — GOG Galaxy ouvert ne grise plus une pose (l'accord le
    // dit en une ligne).
    if (c === 'installer') return this.proposes === null;
    // Retirer, réparer : lot LO (Seb, 15/12, « prévenir seulement, partout ») — plus jamais grisés pour GOG Galaxy.
    return false;
  }
  brancher(v: VueMods) {
    this.vue = v;
  }

  /** Un autre jeu, ou un autre profil : tout est remis à zéro, puis relu en tâche de fond. */
  ouvrir(id: number, titre: string, possibles: boolean) {
    this.lecture++;
    this.id = id;
    this.titre = titre;
    this.possibles = possibles;
    this.poses = [];
    this.proposes = null;
    this.pageMods = null;
    this.vortex = null;
    this.anciens = null;
    this.fiches = new Map();
    this.passeDeplie = false;
    this.gardees = [];
    this.erreurPoses = null;
    this.action = null;
    this.annonce = '';
    this.charge = false;
    void this.lire(this.lecture);
  }

  private vivante(g: number) {
    return g === this.lecture;
  }

  /** Les quatre lectures, chacune seule ; un échec garde l'ancienne valeur (jamais une liste vide par erreur). */
  private async lire(g: number) {
    const id = this.id;
    // Chaque appel passe par une promesse : un échec, même immédiat, ne casse jamais la page.
    const appel = <T>(f: () => Promise<T>) => Promise.resolve().then(f);
    const [poses, proposes, vortex, anciens] = await Promise.all([
      this.possibles
        ? appel(() => api.modsInstalles(id)).then(
            (l) => ({ l, erreur: null as string | null }),
            (e) => ({ l: null, erreur: motifDuRefus(e) }),
          )
        : Promise.resolve({ l: [] as ModInstalle[], erreur: null }),
      this.possibles
        ? appel(() => api.jeuTriches(id))
            .then((t) => ({ l: (t.mods ?? []) as ModJeu[], page: t.page_mods ?? null }))
            .catch(() => null)
        : Promise.resolve({ l: [] as ModJeu[], page: null as string | null }),
      appel(() => api.modsVortexEtat(id)).then(
        (e) => ({ e }),
        () => null,
      ),
      appel(() => api.modsAnciensLire(id)).then(
        (r) => ({ r }),
        () => null,
      ),
    ]);
    if (!this.vivante(g)) return;
    if (poses.l) this.poses = poses.l;
    this.erreurPoses = poses.erreur;
    this.proposes = proposes?.l ?? null;
    // Firehouse injoignable : la page déjà connue reste (jamais un lien qui disparaît par erreur).
    if (proposes) this.pageMods = proposes.page;
    if (vortex) this.vortex = vortex.e;
    if (anciens) this.anciens = anciens.r;
    this.charge = true;
    // La liste est montrée : les fiches qui manquent arrivent ensuite, sans la retenir.
    void this.lireFiches(g);
  }

  /** Les fiches françaises des mods de Nexus posés sans fiche notée pour tous : celles déjà lues pendant la session
   * tout de suite, les autres demandées à Firehouse une à une (jamais toutes d'un coup), puis montrées TOUTES ENSEMBLE à
   * la fin. La première erreur (hors ligne, délai) arrête la boucle sans rien dire ; les restantes seront retentées
   * après `REESSAI_FICHE_MS`. Une fiche pas encore écrite est retentée de même ; seule une fiche inconnue de Firehouse
   * (`null`) est gardée comme « aucune ». Un autre profil, un autre jeu ou la page quittée : rien n'est rangé. */
  private async lireFiches(g: number) {
    const profil = etat.profilOuvert?.id ?? '';
    const id = this.id;
    let connues = fichesDeLaSession.get(profil);
    if (!connues) fichesDeLaSession.set(profil, (connues = new Map()));
    const lesConnues = connues;
    const memeLecture = () => this.vivante(g) && (etat.profilOuvert?.id ?? '') === profil;
    const appliquer = () => {
      if (!memeLecture()) return;
      const m = new Map<string, FicheCourte | null>();
      // Les mods posés À CET INSTANT (une relecture a pu en changer la liste pendant une demande).
      for (const n of fichesAManquer(this.poses)) {
        const k = cleFiche(n.domaine, n.modId);
        if (lesConnues.has(k)) m.set(k, lesConnues.get(k) ?? null);
      }
      // Rien de changé : rien n'est réaffecté (ni la liste ni l'index de recherche ne sont recalculés).
      if (!memesFiches(this.fiches, m)) this.fiches = m;
    };
    appliquer();
    const marque = (k: string) => `${profil}|${k}`;
    const maintenant = Date.now();
    const aLire = fichesAManquer(this.poses).filter((n) => {
      const k = cleFiche(n.domaine, n.modId);
      const e = echecsFiches.get(marque(k));
      return !lesConnues.has(k) && (e === undefined || maintenant - e >= REESSAI_FICHE_MS);
    });
    if (!aLire.length) return;
    // Notées avant les demandes : une relecture pendant qu'elles sont en route ne les redemande pas.
    for (const n of aLire) echecsFiches.set(marque(cleFiche(n.domaine, n.modId)), maintenant);
    for (const n of aLire) {
      if (!memeLecture()) return;
      const k = cleFiche(n.domaine, n.modId);
      let f;
      try {
        f = await api.modsPcFiche(id, n.domaine, n.modId, profil || null);
      } catch {
        // Hors ligne, délai, profil changé : on s'arrête là, sans rien dire (les restantes : retentées plus tard).
        break;
      }
      // Reçue pour un profil qui n'est plus ouvert (ou la page quittée) : jamais rangée.
      if (!memeLecture()) return;
      const c = ficheCourte(f);
      if (f === null || c) {
        lesConnues.set(k, c);
        echecsFiches.delete(marque(k));
      }
      // Sinon (fiche pas encore écrite) : la marque reste, retentée après le délai.
    }
    appliquer();
  }

  /** La page est quittée : les lectures en route s'arrêtent (rien n'est plus demandé ni montré). */
  fermer() {
    this.lecture++;
  }

  /** Relit tout (après une action). */
  async relire() {
    await this.lire(this.lecture);
  }

  /** Après une action, l'élément qui avait le focus a pu disparaître : il revient à la ligne du mod (ou à la suivante
   * dans la liste AFFICHÉE, sinon à « ← Retour »), jamais en haut de la page. */
  private async rendreFocus(cle: string) {
    await tick();
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const { conteneur, secours } = this.vue.lieuDuFocus();
    const lignes = [...(conteneur?.querySelectorAll<HTMLElement>('li[data-cle]') ?? [])];
    const cible = cibleDuFocus(lignes, cle, this.ordre, secours);
    if (cible) selectionner(cible);
  }

  /** Une action à la fois : prise AVANT toute fenêtre (un double appui n'ouvre jamais deux fenêtres), puis tout est
   * relu et le focus rendu — aussi après « Annuler ». */
  private async une(cle: string, faire: () => Promise<unknown>) {
    if (this.bloque) return;
    const g = this.lecture;
    this.action = cle;
    this.ordre = this.vue.ordreVisible();
    try {
      await faire();
    } catch (x) {
      this.annonce = '';
      toast(`Impossible : ${motifDuRefus(x)}`, 'erreur');
    } finally {
      if (this.vivante(g)) {
        this.action = null;
        await this.relire();
      }
    }
    if (this.vivante(g)) await this.rendreFocus(cle);
  }

  /** Une action sur les anciens mods de Vortex : la question, puis le travail (`actionsVortex.ts`). */
  private vortexAction(cle: string, a: ActionVortex) {
    return this.une(cle, async () => {
      if (!(await a.demander())) return;
      await a.faire((t) => (this.annonce = t));
    });
  }

  /** La commande d'une ligne. */
  agir(m: ModPcVu) {
    if (this.desactivee(m)) return;
    const c = commandePc(m);
    const id = this.id;
    if (c === 'retirer' || c === 'reparer') return this.une(m.cle, () => retirerModPose(id, m.pose!));
    if (c === 'installer' || c === 'nexus' || c === 'page') return this.une(m.cle, () => installerModPropose(id, m.propose!));
    if (c === 'remettre') return this.vortexAction(m.cle, actionRemettre(id, m.vortex!, this.vortex?.diagnostic.version ?? null));
    if (c === 'ranger') return this.vortexAction(m.cle, actionRetirerMod(id, m.vortex!));
  }

  /** 🗂 Au canapé (M2b, règle « tout réglage d'un jeu aussi au canapé ») : le dossier se choisit à la manette, parmi
   * ceux que le cœur trouve seul en lecture seule (le dossier déjà réglé, le dossier standard de Vortex), ou « Plus
   * tard, au bureau ». Rend le dossier réglé, ou `null`. */
  private async dossierAuCanape(): Promise<string | null> {
    const l = await api.modsAnciensDossiersProposes().catch(() => [] as string[]);
    if (!l.length) {
      await informer('🗂 Dossier pas trouvé', 'Frogtend ne trouve pas seul de dossier d’anciens téléchargements de mods : choisis-le sur le bureau (⚙ Réglages ▸ Emplacements).');
      return null;
    }
    const c = await choisir<string>(
      '🗂 Le dossier des anciens téléchargements de mods',
      [...l.map((d) => ({ valeur: d, libelle: `📁 ${d}`, detail: 'Frogtend ne fait que le lire' })), { valeur: '', libelle: '⏭ Plus tard, au bureau' }],
      'Où sont les archives des mods téléchargés autrefois ?',
    );
    if (!c) return null;
    await reglerPc('dossierAnciensMods', c);
    toast(`✅ Dossier des anciens téléchargements de mods : ${c}. Frogtend ne fait que le lire.`);
    return c;
  }

  /** 🔎 M2b : reconnaître les anciens mods du jeu par les archives du dossier réglé. Le dossier d'abord (au canapé : une
   * liste à la manette), le jeu de Nexus (choisi par la personne si Firehouse n'est pas sûr ; `changer` : redemandé),
   * le sous-dossier (choisi par la personne s'il ne porte pas le nom du jeu), puis l'accord chiffré, puis la lecture
   * (« ⏹ Arrêter » possible) et la reconnaissance avec leur progression. Rien n'est téléchargé ni écrit dans le jeu.
   * Le focus revient au bouton « 🔎 Reconnaître » (fini ou annulé). */
  async reconnaitre(canape: boolean, changer = false) {
    const id = this.id;
    await this.une('reconnaitre', async () => {
      if (!etat.pc.dossierAnciensMods) {
        const d = canape ? await this.dossierAuCanape() : await choisirDossierAnciensMods();
        if (!d) return;
      }
      let p = await api.modsAnciensPrevoir(id, null, null, changer);
      let nomJeu = p.nom_jeu;
      if (p.etat === 'a_choisir') {
        const c = await choisir('🔎 Quel jeu sur Nexus Mods ?', optionsCandidats(p.candidats), 'Firehouse n’est pas sûr du jeu de Nexus Mods qui correspond à celui-ci : choisis-le (ou annule).');
        if (!c) return;
        nomJeu = c.nom || null;
        p = await api.modsAnciensPrevoir(id, c.domaine);
      }
      if (p.etat === 'sans_dossier' && p.sous_dossiers.length) {
        const s = await choisir<string>(
          '📁 Quel dossier pour ce jeu ?',
          optionsSousDossiers(p),
          'Aucun dossier ne porte le nom de ce jeu sur Nexus Mods : choisis celui où sont ses anciens téléchargements (ou annule).',
        );
        if (!s) return;
        p = await api.modsAnciensPrevoir(id, p.domaine, s);
      }
      const empeche = empechementAnciens(p);
      if (empeche) {
        await informer(empeche.titre, empeche.message);
        return;
      }
      const oui = await confirmer('🔎 Reconnaître tes anciens mods ?', { message: texteAccordAnciens({ ...p, nom_jeu: p.nom_jeu ?? nomJeu }), libelleValider: '🔎 Reconnaître' });
      if (!oui) return;
      this.annonce = 'Lecture des anciennes archives…';
      this.enLecture = true;
      let r;
      try {
        r = await avecProgres('🔎 Reconnaissance des anciens mods', false, (suivi) => api.modsAnciensReconnaitre(id, p.domaine!, p.sous_dossier, p.nom_jeu ?? nomJeu, suivi), {
          etape: 'lecture',
          total: p.octets_a_lire,
        });
      } finally {
        this.enLecture = false;
      }
      if (id !== this.id) return;
      this.anciens = r;
      const bilan = bilanAnciens(r);
      this.annonce = bilan;
      toast(bilan, r.incomplet ? 'alerte' : undefined, r.incomplet ? { jusquaFermeture: true } : {});
    });
    if (id !== this.id) return;
    await tick();
    const b = document.querySelector<HTMLElement>('[data-cle="reconnaitre"]');
    if (b?.isConnected) selectionner(b);
  }

  /** ⏹ Arrête la lecture des anciennes archives (au morceau suivant ; les empreintes déjà calculées sont gardées). */
  async arreterLecture() {
    if (!this.enLecture) return;
    this.annonce = 'Arrêt de la lecture…';
    await api.modsAnciensArreter(this.id).catch(() => false);
  }

  /** « 🧹 Tout ranger de nouveau » : sans le dépôt de Vortex (plus de retrait global), chaque mod remis. */
  get peutToutRanger() {
    const e = this.vortex;
    return !!e && !e.present && !e.retrait?.en_cours && (e.remis?.length ?? 0) > 0;
  }
  get peutToutRemettre() {
    const e = this.vortex;
    return !!e && !e.retrait?.en_cours && e.retires.length > 0;
  }
  toutRanger() {
    if (!this.peutToutRanger || this.verrouVortex) return;
    return this.vortexAction('*', actionToutRanger(this.id, trier(this.vortex!.remis ?? [])));
  }
  toutRemettre() {
    if (!this.peutToutRemettre || this.verrouVortex) return;
    return this.vortexAction('*', actionToutRemettre(this.id, this.vortex!));
  }
}
