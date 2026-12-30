// 📦 M4a (04/12) : la source « Packs » de la page des mods d'un jeu PC (bureau et canapé), contrat 1.64. Elle lit le jeu
// de Nexus de ce jeu (pour ce profil), puis les packs que Firehouse montre à ce profil : ⭐ conseillés par Firehouse,
// les miens, ceux partagés par la famille (hors ligne : ceux gardés pour CE profil, sans action possible). Ses actions :
// « 📦 Installer ce pack » (accord unique, `installPack.ts`), « 📋 Copier dans mes packs », « ✏ Renommer » (au bureau :
// un champ de texte), « 👪 Partager avec la famille » (une case), « 🗑 Supprimer » (accord), « 📋 Voir ce qu'il
// contient ». Une action à la fois ; après chacune, la liste est relue et le focus revient à la ligne.
// « 💾 Garder ma sélection comme pack » (onglet « Mes mods ») : `garderSelectionCommePack`.
// MS3c (contrat 1.71) : le PACK CONSEILLÉ, adapté à la copie (`conseille`, `carte`), avec son bouton « ⭐ Installer le
// pack conseillé » (le preset au choix, puis l'accord court). Tant qu'il est « en préparation » chez Firehouse, la liste
// est relue d'elle-même après `relire_dans_s` secondes (le cœur plafonne l'attente) — jamais pour un autre jeu ou un
// autre profil : la minuterie est arrêtée à la fermeture, au changement de jeu ou de profil, et la relecture garde sa
// génération (`lecture`).
// CL-b (18/12) : à l'ouverture, les packs GARDÉS pour ce profil s'affichent tout de suite (`provisoire` : aucune action
// dessus), puis la liste est relue ; identique, rien ne bouge ; différente, elle remplace la liste gardée.
// Lot CL (revue) : la liste gardée est lue EN MÊME TEMPS que la vraie (jamais avant) ; hors ligne, la liste est relue
// toute seule (`RELECTURE_VERDICTS_MS`, jamais pendant une partie) ; un refus qui n'est pas définitif (quota…) laisse la
// liste gardée, marquée, avec son motif ; le focus qui était dans la liste n'est jamais perdu quand elle change.
import { api, type JeuNexusPc, type PackCompletModsPc, type PackModsPc } from '$lib/api';
import { cibleDuFocus } from '$lib/contenus/mods';
import type { ChoixListe, SourceMods, VueMods } from '$lib/contenus/sourceMods';
import { confirmer, demander, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { lancementImpossible } from '$lib/ludotheque/jeu.svelte';
import { seulementAuBureau } from '$lib/taodbox/canape';
import { selectionner } from '$lib/taodbox/manette.svelte';
import { tick } from 'svelte';
import { installerLesDeux, installerPack } from './installPack';
import { effaceListeGardee, RELECTURE_VERDICTS_MS } from './modsNexus';
import { carteConseille, dansOngletPack, indexRecherchePacks, lignesPacks, nomProposeSelection, ONGLETS_PACKS, packConseille, pourquoiVidePacks, texteSelectionGardee, type PackLigne } from './packs';

/** Firehouse n'a pas encore préparé les mods de ce jeu : pas de pack possible. */
export const SANS_JEU_NEXUS = 'Firehouse n’a pas encore préparé les mods de ce jeu : les packs viendront avec eux (voir « 📚 Trouver des mods »).';
/** Hors ligne : la liste gardée pour ce profil, sans action. */
export const PACKS_HORS_LIGNE =
  '📴 Firehouse ne répond pas : voici les packs vus la dernière fois. Frogtend réessaie tout seul ; pour en installer un, attends qu’il réponde.';
/** CL-b : les packs gardés pour ce profil, affichés pendant leur relecture (aucune action dessus). */
export const PACKS_PROVISOIRES = '🕘 Les packs vus la dernière fois, mise à jour en cours… Pour en installer un, attends un instant.';
/** Lot CL (U1) : sur la carte du pack conseillé, tant que la liste affichée est celle gardée (pas encore relue). */
export const CONSEILLE_PROVISOIRE = '⏳ Frogtend vérifie le pack auprès de Firehouse…';
/** Lot CL : les packs gardés restés affichés après un refus qui n'est pas définitif (quota…) : le motif, puis ceci. */
export function packsGardesApresRefus(motif: string): string {
  return `⚠ ${motif} Voici les packs vus la dernière fois, en attendant : rien ne s’installe depuis eux.`;
}
/** Un pack modifié chez Firehouse entre la lecture et le geste. */
export const PACK_CHANGE_ENTRE_TEMPS = 'Ce pack a changé chez Firehouse entre-temps : la liste est relue, recommence si besoin.';

/** Contrat 1.79 : une collection dont le jeu n'est pas encore choisi : pas de pack tant qu'il ne l'est pas. */
export const PACKS_SOUS_JEU_D_ABORD = 'Choisis d’abord le jeu de la collection (ci-dessus) : chaque jeu a ses propres packs.';

/** Le jeu de Nexus de ce jeu pour ce profil (`null` : Firehouse n'a pas encore préparé ses mods ; contrat 1.79 : une
 * collection dont le jeu n'est pas encore choisi — `collection` vrai). */
async function domaineDuJeu(id: number): Promise<{ domaine: string | null; collection: boolean }> {
  const j = await api.modsPcJeuNexus(id);
  return { domaine: j.etat === 'pret' && j.domaine ? j.domaine : null, collection: j.etat === 'a_choisir_sous_jeu' };
}

export class PacksJeu implements SourceMods<PackLigne> {
  id = $state(0);
  titre = $state('');
  domaine = $state<string | null>(null);
  /** Contrat 1.79 : le jeu de Nexus lu pour ce jeu et ce profil (sa collection pour le sélecteur de la page). */
  jeuNexus = $state<JeuNexusPc | null>(null);
  packs = $state<PackModsPc[]>([]);
  horsLigne = $state(false);
  /** CL-b : la liste affichée est celle GARDÉE pour ce profil, pas encore relue chez Firehouse (aucune action dessus). */
  provisoire = $state(false);
  /** Pourquoi il n'y a pas de liste (jeu pas préparé, erreur), ou `null`. */
  erreur = $state<string | null>(null);
  charge = $state(false);
  /** L'action en cours (la clé de sa ligne), de la question à la fin. */
  action = $state<string | null>(null);
  annonce = $state('');
  /** Le contenu des packs déjà lus (« 📋 Voir ce qu'il contient »), par identifiant. */
  contenus = $state<Record<string, PackCompletModsPc>>({});
  /** Après une installation : la page relit « Mes mods ». */
  apres: (() => unknown) | null = null;
  /** MS3c : la préparation du pack conseillé dure trop (le cœur a cessé de la faire relire) : le pack de base. */
  preparationTropLongue = $state(false);
  /** Revue contrat : une relecture est prévue (la dernière lecture a rendu `relire_dans_s`). Sans elle (hors ligne,
   * pas de délai, erreur de lecture), un pack « en préparation » ne se mettra pas à jour tout seul : le pack de base. */
  relectureProgrammee = $state(false);

  /** MS3c : le pack conseillé de la liste (`null` : aucun), et ce que dit sa carte. */
  conseille = $derived(packConseille(this.packs));
  carte = $derived(
    this.conseille ? carteConseille(this.conseille, { preparation_trop_longue: this.preparationTropLongue || !this.relectureProgrammee }) : null,
  );

  private lecture = 0;
  /** Lot CL : chaque lecture a son numéro ; la liste gardée ne s'affiche que si la vraie réponse de CETTE lecture (ou
   * d'une plus récente) n'est pas encore arrivée. */
  private demandes = 0;
  private repondue = 0;
  /** MS3c : la relecture programmée d'un pack en préparation. */
  private minuterie: ReturnType<typeof setTimeout> | null = null;
  private ordre: string[] = [];
  private vue: VueMods = { ordreVisible: () => this.mods.map((m) => m.cle), lieuDuFocus: () => ({ conteneur: null, secours: null }) };

  mods = $derived(lignesPacks(this.packs));
  readonly onglets = ONGLETS_PACKS;
  readonly filtres: ChoixListe[] = [];

  get messageSansListe(): string | null {
    return this.charge && !this.packs.length && this.erreur ? this.erreur : null;
  }
  /** Lot CL : la ligne au-dessus de la liste (`null` : rien à dire) — hors ligne, gardée pendant sa relecture, ou gardée
   * après un refus qui n'est pas définitif. Le paragraphe qui la porte est TOUJOURS là (seul son texte change). */
  get ligneListe(): string | null {
    if (this.horsLigne) return PACKS_HORS_LIGNE;
    if (!this.provisoire) return null;
    return this.erreur && this.packs.length ? packsGardesApresRefus(this.erreur) : PACKS_PROVISOIRES;
  }
  /** MS3c : une action en cours dans une AUTRE source de la même page (un mod qui s'installe depuis « Trouver des mods »,
   * où la carte du pack conseillé est aussi montrée) : une seule installation à la fois. Branchée par la page. */
  autreAction: () => boolean = () => false;
  /** Pendant une partie ou un émulateur ouvert seul, ou une action en cours : rien ne bouge. */
  get bloque() {
    return lancementImpossible() || this.action !== null || this.autreAction();
  }
  /** Rien ne s'écrit chez Firehouse hors ligne, ni sans jeu de Nexus. */
  get sansAction() {
    return this.horsLigne || this.provisoire || !this.domaine;
  }
  dansOnglet(x: PackLigne, o: string) {
    return dansOngletPack(x, o);
  }
  repondAuFiltre() {
    return true;
  }
  indexRecherche(l: PackLigne[]) {
    return indexRecherchePacks(l);
  }
  pourquoiVide(o: string, _f: string | null, r: string, total: number) {
    return pourquoiVidePacks(o, r, total);
  }
  grise() {
    return false;
  }
  commandeActive(): boolean {
    return !this.bloque && !this.sansAction;
  }
  brancher(v: VueMods) {
    this.vue = v;
  }

  /** Un autre jeu, ou un autre profil : tout est remis à zéro (jamais les packs d'un autre profil), puis relu. MS3c :
   * `domaine`, le jeu de Nexus déjà lu par la page (« Trouver des mods ») : il n'est pas relu. Contrat 1.79 : `jeu`, le
   * jeu de Nexus déjà lu (un autre jeu de la collection vient d'être choisi). */
  ouvrir(id: number, titre: string, domaine: string | null = null, jeu: JeuNexusPc | null = null) {
    this.lecture++;
    this.arreterRelecture();
    this.preparationTropLongue = false;
    this.relectureProgrammee = false;
    this.id = id;
    this.titre = titre;
    this.jeuNexus = jeu;
    this.domaine = domaine ?? (jeu?.etat === 'pret' ? jeu.domaine : null);
    this.packs = [];
    this.horsLigne = false;
    this.provisoire = false;
    this.erreur = null;
    this.action = null;
    this.annonce = '';
    this.contenus = {};
    this.charge = false;
    void this.lire(this.lecture);
  }

  /** On quitte ce jeu ou ce profil : plus rien n'est montré ni relu (jamais les packs d'un autre profil). */
  fermer() {
    this.lecture++;
    this.arreterRelecture();
    this.preparationTropLongue = false;
    this.relectureProgrammee = false;
    this.id = 0;
    this.domaine = null;
    this.jeuNexus = null;
    this.packs = [];
    this.horsLigne = false;
    this.provisoire = false;
    this.erreur = null;
    this.action = null;
    this.contenus = {};
    this.charge = false;
  }

  private vivante(g: number) {
    return g === this.lecture;
  }

  /** MS3c : plus de relecture programmée. */
  private arreterRelecture() {
    if (this.minuterie !== null) clearTimeout(this.minuterie);
    this.minuterie = null;
  }

  /** MS3c : le pack conseillé est en préparation : la liste relue dans `s` secondes, pour CETTE lecture seulement. */
  private programmerRelecture(g: number, s: number) {
    this.arreterRelecture();
    this.minuterie = setTimeout(
      () => {
        this.minuterie = null;
        if (this.vivante(g)) void this.lire(g);
      },
      Math.max(1, s) * 1000,
    );
  }

  private async lire(g: number) {
    const id = this.id;
    this.arreterRelecture();
    try {
      let d = this.domaine;
      if (!d) {
        // Le jeu de Nexus de ce jeu pour ce profil (`null` : Firehouse n'a pas encore préparé ses mods ; contrat 1.79 :
        // une collection dont le jeu n'est pas encore choisi).
        const j = await api.modsPcJeuNexus(id);
        if (!this.vivante(g)) return;
        this.jeuNexus = j;
        d = j.etat === 'pret' && j.domaine ? j.domaine : null;
      }
      this.domaine = d;
      if (!d) {
        this.packs = [];
        this.erreur = this.jeuNexus?.etat === 'a_choisir_sous_jeu' ? PACKS_SOUS_JEU_D_ABORD : SANS_JEU_NEXUS;
      } else {
        // CL-b : rien d'affiché encore : les packs gardés pour ce profil, tout de suite, lus EN MÊME TEMPS que la vraie
        // liste (jamais avant elle) ; une vraie réponse arrivée la première passe devant.
        const n = ++this.demandes;
        const gardes = this.packs.length ? null : this.montrerGardes(g, id, d, n);
        let r;
        try {
          r = await api.modsPcPacks(id, d, etat.profilOuvert?.id ?? null);
        } catch (e) {
          if (gardes) await gardes;
          throw e;
        } finally {
          this.repondue = Math.max(this.repondue, n);
        }
        if (!this.vivante(g)) return;
        // Identique à ce qui est affiché : rien n'est réaffecté (ni la liste, ni la sélection ne bougent). Changée : la
        // ligne qui avait le focus le garde (ou sa voisine).
        if (JSON.stringify(r.packs) !== JSON.stringify(this.packs)) {
          const choisie = this.ligneChoisie();
          if (choisie !== null) this.ordre = this.vue.ordreVisible();
          this.packs = r.packs;
          if (choisie !== null) void this.rendreFocus(choisie);
        }
        this.provisoire = false;
        this.horsLigne = r.hors_ligne;
        this.erreur = null;
        this.preparationTropLongue = !!r.preparation_trop_longue;
        this.relectureProgrammee = !r.hors_ligne && typeof r.relire_dans_s === 'number' && r.relire_dans_s > 0;
        if (this.relectureProgrammee) this.programmerRelecture(g, r.relire_dans_s as number);
        // Lot CL (U2) : hors ligne, la liste est relue toute seule (le texte le dit).
        else if (r.hors_ligne) this.relancerHorsLigne(g);
      }
    } catch (e) {
      if (!this.vivante(g)) return;
      // CL-b : une liste gardée jamais confirmée ne reste pas derrière un refus DÉFINITIF (jeton refusé, jeu inconnu ou
      // caché : le cœur a effacé son fichier) ; le focus qui y était va à la ligne de secours. Un autre refus (quota…) :
      // elle reste, marquée, avec le motif (`ligneListe`). Le repli hors ligne, lui, est fait par le cœur.
      if (this.provisoire && effaceListeGardee(e)) {
        const choisie = this.ligneChoisie();
        if (choisie !== null) this.ordre = this.vue.ordreVisible();
        this.packs = [];
        this.provisoire = false;
        if (choisie !== null) void this.rendreFocus('');
      }
      this.erreur = motifDuRefus(e);
      this.relectureProgrammee = false;
    }
    if (this.vivante(g)) this.charge = true;
  }

  /** Lot CL (U2) : hors ligne, la liste relue toute seule après [`RELECTURE_VERDICTS_MS`] ; pendant une partie, l'attente
   * reprend ; plus rien en quittant ce jeu ou ce profil (`fermer`, `ouvrir` : `arreterRelecture`). */
  private relancerHorsLigne(g: number) {
    this.arreterRelecture();
    this.minuterie = setTimeout(() => {
      this.minuterie = null;
      if (!this.vivante(g)) return;
      if (lancementImpossible()) this.relancerHorsLigne(g);
      else void this.lire(g);
    }, RELECTURE_VERDICTS_MS);
  }

  /** La clé de la ligne de la liste qui a le focus (`''` : le focus est dans la liste, mais pas sur une ligne ; `null` :
   * il n'est pas dans la liste de cette source). */
  private ligneChoisie(): string | null {
    const { conteneur } = this.vue.lieuDuFocus();
    const a = document.activeElement as HTMLElement | null;
    if (!conteneur || !a || !conteneur.contains(a)) return null;
    return a.closest<HTMLElement>('li[data-cle]')?.dataset.cle ?? '';
  }

  /** CL-b : les packs gardés pour ce profil (rien n'est demandé à Firehouse), montrés en attendant la relecture ; rien de
   * gardé, une erreur, un autre profil, ou la vraie réponse déjà arrivée (`n` : la lecture) : rien ne change. Le focus
   * qui était dans la liste (vide) va à sa première ligne. */
  private async montrerGardes(g: number, id: number, d: string, n: number) {
    const r = await Promise.resolve()
      .then(() => api.modsPcPacksGardes(id, d, etat.profilOuvert?.id ?? null))
      .catch(() => null);
    if (!r || !Array.isArray(r.packs) || !r.packs.length || !this.vivante(g) || this.packs.length || this.repondue >= n) return;
    const choisie = this.ligneChoisie();
    this.packs = r.packs;
    this.provisoire = true;
    this.charge = true;
    if (choisie !== null) void this.rendreFocus('');
  }

  async relire() {
    await this.lire(this.lecture);
  }

  private async rendreFocus(cle: string, rendre?: () => HTMLElement | null) {
    await tick();
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    // MS3c : la carte du pack conseillé reprend la sélection sur son bouton (s'il est là et utilisable).
    const ici = rendre?.();
    if (ici && ici.isConnected && !(ici as HTMLButtonElement).disabled) {
      selectionner(ici);
      return;
    }
    const { conteneur, secours } = this.vue.lieuDuFocus();
    const lignes = [...(conteneur?.querySelectorAll<HTMLElement>('li[data-cle]') ?? [])];
    const cible = cibleDuFocus(lignes, cle, this.ordre, secours);
    if (cible) selectionner(cible);
  }

  /** Une action à la fois : prise AVANT toute fenêtre, puis la liste relue et le focus rendu — aussi après « Annuler ». */
  private async une(cle: string, faire: (domaine: string) => Promise<unknown>, rendre?: () => HTMLElement | null) {
    if (this.bloque || this.sansAction || !this.domaine) return;
    const g = this.lecture;
    const d = this.domaine;
    this.action = cle;
    this.ordre = this.vue.ordreVisible();
    try {
      await faire(d);
    } catch (x) {
      this.annonce = '';
      toast(`Impossible : ${motifDuRefus(x)}`, 'erreur');
    } finally {
      if (this.vivante(g)) {
        this.action = null;
        await this.relire();
      }
    }
    if (this.vivante(g)) await this.rendreFocus(cle, rendre);
  }

  /** 📦 Installer ce pack (MS3c : le preset au choix s'il en propose, puis l'accord court). */
  installer(x: PackLigne) {
    return this.une(x.cle, async (d) => {
      await installerPack(this.id, d, x.pack.id, { presets: x.pack.presets_au_choix ?? null });
      // Toujours relu : des mods ont pu être posés même quand rien n'est rendu (un jeton refusé en cours de pose).
      await this.apres?.();
    });
  }

  /** Besoin 97 (contrat 1.64 § 9) : le pack que `x` complète, s'il est dans la liste lue (sinon : pas de « les deux »). */
  packComplete(x: PackLigne): PackModsPc | null {
    const c = x.pack.complete;
    return c ? (this.packs.find((p) => p.id === c) ?? null) : null;
  }

  /** 📦 Besoin 97 : « Installer les deux » — ce pack ET celui qu'il complète, en un plan commun et UN accord (chaque
   * conflit entre eux est demandé à la personne). */
  installerLesDeux(x: PackLigne) {
    const base = this.packComplete(x);
    if (!base) return Promise.resolve();
    return this.une(x.cle, async (d) => {
      await installerLesDeux(this.id, d, x.pack.id, base.id);
      await this.apres?.();
    });
  }

  /** MS3c : « ⭐ Installer le pack conseillé » (la carte en tête des Packs ou des Recommandés) ; la sélection revient
   * ensuite sur le bouton de la carte (`rendre`). */
  installerConseille(rendre?: () => HTMLElement | null) {
    const p = this.conseille;
    if (!p || this.carte?.etat === 'en_preparation') return Promise.resolve();
    return this.une(
      `conseille-${p.id}`,
      async (d) => {
        await installerPack(this.id, d, p.id, { presets: p.presets_au_choix ?? null, etiquette: 'Pack conseillé' });
        await this.apres?.();
      },
      rendre,
    );
  }

  /** 📋 Copier dans mes packs (un pack de Firehouse ou de quelqu'un d'autre ; privé, « (copie) »). */
  copier(x: PackLigne) {
    return this.une(x.cle, async (d) => {
      const p = await api.modsPcPackCopier(this.id, d, x.pack.id, etat.profilOuvert?.id ?? null);
      this.annonce = `« ${p.nom} » ajouté à tes packs.`;
      toast(`📋 « ${p.nom} » ajouté à tes packs (privé) : tu peux le renommer et le retoucher.`);
    });
  }

  /** ✏ Renommer un de mes packs (au bureau : un champ de texte ; au canapé, renvoyé à l'écran du PC). */
  renommer(x: PackLigne) {
    if (!x.pack.a_moi) return;
    return this.une(x.cle, async (d) => {
      if (await seulementAuBureau(`Renommer le pack « ${x.nom} »`)) return;
      const n = await demander('✏ Renommer le pack', { message: 'Le nouveau nom (1 à 80 caractères).', valeur: x.nom, longueurMax: 80, libelleValider: '✏ Renommer' });
      if (n === null || !n.trim() || n.trim() === x.nom) return;
      const r = await api.modsPcPackModifier(this.id, d, x.pack.id, x.pack.revision, { nom: n.trim() }, etat.profilOuvert?.id ?? null);
      if (r.etat === 'pack_change') toast(PACK_CHANGE_ENTRE_TEMPS, 'alerte');
      else toast(`✏ Pack renommé : « ${r.pack.nom} ».`);
    });
  }

  /** 👪 Partager avec la famille (ou 🔒 ne plus partager) : un bouton dont le libellé change (MS1), aussi au canapé. */
  partager(x: PackLigne) {
    if (!x.pack.a_moi) return;
    const partage = x.pack.partage === 'famille' ? 'prive' : 'famille';
    return this.une(x.cle, async (d) => {
      const r = await api.modsPcPackModifier(this.id, d, x.pack.id, x.pack.revision, { partage }, etat.profilOuvert?.id ?? null);
      if (r.etat === 'pack_change') toast(PACK_CHANGE_ENTRE_TEMPS, 'alerte');
      else toast(partage === 'famille' ? `👪 « ${x.nom} » est partagé avec la famille.` : `🔒 « ${x.nom} » n’est plus partagé : il est à toi seul.`);
    });
  }

  /** 🗑 Supprimer un de mes packs (accord ; jamais un pack de Firehouse). Les mods installés restent. */
  supprimer(x: PackLigne) {
    if (!x.pack.a_moi || x.pack.auteur.sorte !== 'personne') return;
    return this.une(x.cle, async (d) => {
      const oui = await confirmer(`🗑 Supprimer le pack « ${x.nom} » ?`, {
        message: `Le pack est retiré de Firehouse${x.pack.partage === 'famille' ? ', pour toi et pour la famille' : ''}. Les mods déjà installés restent dans le jeu.`,
        danger: true,
        libelleValider: '🗑 Supprimer le pack',
      });
      if (!oui) return;
      await api.modsPcPackSupprimer(this.id, d, x.pack.id, etat.profilOuvert?.id ?? null);
      toast(`🗑 Pack « ${x.nom} » supprimé.`);
    });
  }

  /** 📋 Ce que contient un pack : lu chez Firehouse à la demande (une action, comme les autres), ou masqué. */
  basculerContenu(x: PackLigne) {
    if (this.contenus[x.pack.id]) {
      const reste = { ...this.contenus };
      delete reste[x.pack.id];
      this.contenus = reste;
      return Promise.resolve();
    }
    return this.une(x.cle, async (d) => {
      const p = await api.modsPcPack(this.id, d, x.pack.id, etat.profilOuvert?.id ?? null);
      this.contenus = { ...this.contenus, [x.pack.id]: p };
    });
  }
}

/** 💾 « Garder ma sélection comme pack » (onglet « Mes mods ») : au bureau, le nom se tape (proposé « Mes mods <jeu>
 * <date> ») ; au canapé, le nom proposé est gardé (renommable au bureau). Privé ; le motif d'un refus de Firehouse est
 * montré. `true` : gardé. */
export async function garderSelectionCommePack(id: number, titre: string, canape: boolean): Promise<boolean> {
  try {
    const { domaine: d, collection } = await domaineDuJeu(id);
    if (!d) {
      await informer('📦 Pas encore de pack possible', collection ? PACKS_SOUS_JEU_D_ABORD : SANS_JEU_NEXUS);
      return false;
    }
    const propose = nomProposeSelection(titre);
    const explication = 'Le pack garde les mods de Nexus Mods posés par Frogtend dans ce jeu, dans l’ordre, avec leurs choix d’installation (toujours la version la plus récente qui marche avec ton jeu). Il est privé : tu pourras le partager avec la famille.';
    let nom: string | null;
    if (canape) {
      const oui = await confirmer('💾 Garder ta sélection comme pack ?', { message: `Nom : « ${propose} » (tu pourras le renommer sur l’écran du PC).\n\n${explication}`, libelleValider: '💾 Garder' });
      nom = oui ? propose : null;
    } else {
      nom = await demander('💾 Garder ma sélection comme pack', { message: `Le nom de ce pack (1 à 80 caractères).\n\n${explication}`, valeur: propose, longueurMax: 80, libelleValider: '💾 Garder' });
    }
    if (nom === null || !nom.trim()) return false;
    const r = await api.modsPcPackGarderSelection(id, d, nom.trim(), 'prive', etat.profilOuvert?.id ?? null);
    toast(texteSelectionGardee(r.pack.nom, r.pack.elements.length, r.choix_inconnus), r.choix_inconnus ? 'alerte' : undefined, r.choix_inconnus ? { jusquaFermeture: true } : {});
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}
