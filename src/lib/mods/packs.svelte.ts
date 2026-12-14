// 📦 M4a (04/12) : la source « Packs » de la page des mods d'un jeu PC (bureau et canapé), contrat 1.64. Elle lit le jeu
// de Nexus de ce jeu (pour ce profil), puis les packs que Firehouse montre à ce profil : ⭐ conseillés par Firehouse,
// les miens, ceux partagés par la famille (hors ligne : ceux gardés pour CE profil, sans action possible). Ses actions :
// « 📦 Installer ce pack » (accord unique, `installPack.ts`), « 📋 Copier dans mes packs », « ✏ Renommer » (au bureau :
// un champ de texte), « 👪 Partager avec la famille » (une case), « 🗑 Supprimer » (accord), « 📋 Voir ce qu'il
// contient ». Une action à la fois ; après chacune, la liste est relue et le focus revient à la ligne.
// « 💾 Garder ma sélection comme pack » (onglet « Mes mods ») : `garderSelectionCommePack`.
import { api, type PackCompletModsPc, type PackModsPc } from '$lib/api';
import { cibleDuFocus } from '$lib/contenus/mods';
import type { ChoixListe, SourceMods, VueMods } from '$lib/contenus/sourceMods';
import { confirmer, demander, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { lancementImpossible } from '$lib/ludotheque/jeu.svelte';
import { seulementAuBureau } from '$lib/taodbox/canape';
import { selectionner } from '$lib/taodbox/manette.svelte';
import { tick } from 'svelte';
import { installerPack } from './installPack';
import { dansOngletPack, indexRecherchePacks, lignesPacks, nomProposeSelection, ONGLETS_PACKS, pourquoiVidePacks, texteSelectionGardee, type PackLigne } from './packs';

/** Firehouse n'a pas encore préparé les mods de ce jeu : pas de pack possible. */
export const SANS_JEU_NEXUS = 'Firehouse n’a pas encore préparé les mods de ce jeu : les packs viendront avec eux (voir « 📚 Trouver des mods »).';
/** Hors ligne : la liste gardée pour ce profil, sans action. */
export const PACKS_HORS_LIGNE = '📴 Firehouse ne répond pas : voici les packs vus la dernière fois. Pour en installer un, attends que Firehouse réponde.';
/** Un pack modifié chez Firehouse entre la lecture et le geste. */
export const PACK_CHANGE_ENTRE_TEMPS = 'Ce pack a changé chez Firehouse entre-temps : la liste est relue, recommence si besoin.';

/** Le jeu de Nexus de ce jeu pour ce profil (`null` : Firehouse n'a pas encore préparé ses mods). */
async function domaineDuJeu(id: number): Promise<string | null> {
  const j = await api.modsPcJeuNexus(id);
  return j.etat === 'pret' && j.domaine ? j.domaine : null;
}

export class PacksJeu implements SourceMods<PackLigne> {
  id = $state(0);
  titre = $state('');
  domaine = $state<string | null>(null);
  packs = $state<PackModsPc[]>([]);
  horsLigne = $state(false);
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

  private lecture = 0;
  private ordre: string[] = [];
  private vue: VueMods = { ordreVisible: () => this.mods.map((m) => m.cle), lieuDuFocus: () => ({ conteneur: null, secours: null }) };

  mods = $derived(lignesPacks(this.packs));
  readonly onglets = ONGLETS_PACKS;
  readonly filtres: ChoixListe[] = [];

  get messageSansListe(): string | null {
    return this.charge && !this.packs.length && this.erreur ? this.erreur : null;
  }
  /** Pendant une partie ou un émulateur ouvert seul, ou une action en cours : rien ne bouge. */
  get bloque() {
    return lancementImpossible() || this.action !== null;
  }
  /** Rien ne s'écrit chez Firehouse hors ligne, ni sans jeu de Nexus. */
  get sansAction() {
    return this.horsLigne || !this.domaine;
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

  /** Un autre jeu, ou un autre profil : tout est remis à zéro (jamais les packs d'un autre profil), puis relu. */
  ouvrir(id: number, titre: string) {
    this.lecture++;
    this.id = id;
    this.titre = titre;
    this.domaine = null;
    this.packs = [];
    this.horsLigne = false;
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
    this.id = 0;
    this.domaine = null;
    this.packs = [];
    this.horsLigne = false;
    this.erreur = null;
    this.action = null;
    this.contenus = {};
    this.charge = false;
  }

  private vivante(g: number) {
    return g === this.lecture;
  }

  private async lire(g: number) {
    const id = this.id;
    try {
      const d = this.domaine ?? (await domaineDuJeu(id));
      if (!this.vivante(g)) return;
      this.domaine = d;
      if (!d) {
        this.packs = [];
        this.erreur = SANS_JEU_NEXUS;
      } else {
        const r = await api.modsPcPacks(id, d, etat.profilOuvert?.id ?? null);
        if (!this.vivante(g)) return;
        this.packs = r.packs;
        this.horsLigne = r.hors_ligne;
        this.erreur = null;
      }
    } catch (e) {
      if (!this.vivante(g)) return;
      this.erreur = motifDuRefus(e);
    }
    if (this.vivante(g)) this.charge = true;
  }

  async relire() {
    await this.lire(this.lecture);
  }

  private async rendreFocus(cle: string) {
    await tick();
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const { conteneur, secours } = this.vue.lieuDuFocus();
    const lignes = [...(conteneur?.querySelectorAll<HTMLElement>('li[data-cle]') ?? [])];
    const cible = cibleDuFocus(lignes, cle, this.ordre, secours);
    if (cible) selectionner(cible);
  }

  /** Une action à la fois : prise AVANT toute fenêtre, puis la liste relue et le focus rendu — aussi après « Annuler ». */
  private async une(cle: string, faire: (domaine: string) => Promise<unknown>) {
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
    if (this.vivante(g)) await this.rendreFocus(cle);
  }

  /** 📦 Installer ce pack (accord unique d'abord). */
  installer(x: PackLigne) {
    return this.une(x.cle, async (d) => {
      const b = await installerPack(this.id, d, x.pack.id);
      if (b) await this.apres?.();
    });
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
    const d = await domaineDuJeu(id);
    if (!d) {
      await informer('📦 Pas encore de pack possible', SANS_JEU_NEXUS);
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
