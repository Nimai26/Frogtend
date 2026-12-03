// 🧩 M2a (03/12) : la source « mods d'un jeu PC » de la page des mods (`PageModsPc.svelte`, bureau et canapé). Elle lit
// trois choses, chacune seule (un échec n'en cache jamais une autre) : les mods posés par Frogtend (le disque, même hors
// ligne), ceux que Firehouse propose (contrat 1.19), et l'état des anciens mods de Vortex (lot M1). Ses actions sont
// celles qui existaient déjà : retirer un mod posé et installer un mod proposé (`jeu.svelte.ts`), remettre ou ranger de
// nouveau un ancien mod de Vortex (`actionsVortex.ts`). Une seule action à la fois ; après chacune, tout est relu et le
// focus revient à la ligne (ou à la suivante), jamais en haut de la page. Valable pour N'IMPORTE QUEL jeu PC.
import { api, type EtatVortex, type ModInstalle } from '$lib/api';
import { cibleDuFocus } from '$lib/contenus/mods';
import type { SourceMods, VueMods } from '$lib/contenus/sourceMods';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { installerModPropose, lancementImpossible, retirerModPose } from '$lib/ludotheque/jeu.svelte';
import { selectionner } from '$lib/taodbox/manette.svelte';
import { tick } from 'svelte';
import { actionRemettre, actionRetirerMod, actionToutRanger, actionToutRemettre, type ActionVortex } from './actionsVortex';
import type { ModJeu } from './mods';
import {
  commandePc,
  dansOngletPc,
  FILTRES_PC,
  indexRecherchePc,
  modsPcVus,
  MOTIF_RETRAIT_INTERROMPU,
  ONGLETS_PC,
  pourquoiVidePc,
  repondAuFiltrePc,
  type ModPcVu,
} from './modsPc';
import { motifVerrou, trier } from './vortex';

export class ModsPcJeu implements SourceMods<ModPcVu> {
  id = $state(0);
  titre = $state('');
  /** Le jeu peut recevoir des mods de Frogtend (sinon : seulement les anciens mods de Vortex). */
  possibles = $state(false);
  poses = $state<ModInstalle[]>([]);
  /** `null` : Firehouse n'a pas répondu (on peut retirer, pas ajouter). */
  proposes = $state<ModJeu[] | null>(null);
  vortex = $state<EtatVortex | null>(null);
  /** Les mods posés n'ont pas pu être lus (le motif du cœur). */
  erreurPoses = $state<string | null>(null);
  charge = $state(false);
  /** L'action en cours (la clé de sa ligne, ou `*` pour toute la liste), de la question à la fin. */
  action = $state<string | null>(null);
  /** Ce que le lecteur d'écran entend : l'étape, puis la fin (jamais le pourcentage). */
  annonce = $state('');

  private lecture = 0;
  private ordre: string[] = [];
  private vue: VueMods = { ordreVisible: () => this.mods.map((m) => m.cle), lieuDuFocus: () => ({ conteneur: null, secours: null }) };

  mods = $derived(modsPcVus(this.poses, this.possibles ? this.proposes : [], this.vortex));
  readonly onglets = ONGLETS_PC;
  readonly filtres = FILTRES_PC;

  get messageSansListe(): string | null {
    return null;
  }
  /** Pendant une partie ou un émulateur ouvert seul, ou une action en cours : rien ne bouge. */
  get bloque() {
    return lancementImpossible() || this.action !== null;
  }
  /** Le motif d'un verrou des anciens mods de Vortex (GOG Galaxy ou Vortex ouvert, jeu en cours), sinon `null`. */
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
    return pourquoiVidePc(o, f, r, total, this.possibles && this.proposes === null);
  }
  grise(m: ModPcVu) {
    return commandePc(m) === null;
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
    // Installer : Firehouse doit répondre (le cœur reprend le mod dans sa liste) ; ouvrir une page n'écrit rien.
    if (c === 'nexus' || c === 'page') return this.proposes === null;
    // Écrire dans le jeu (installer, retirer) : jamais quand le cœur dit que sa boutique y écrit peut-être (GOG Galaxy
    // ouvert) — il le refuserait de toute façon.
    if (c === 'installer') return this.proposes === null || this.vortex?.verrou === 'galaxy';
    return this.vortex?.verrou === 'galaxy';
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
    this.vortex = null;
    this.erreurPoses = null;
    this.action = null;
    this.annonce = '';
    this.charge = false;
    void this.lire(this.lecture);
  }

  private vivante(g: number) {
    return g === this.lecture;
  }

  /** Les trois lectures, chacune seule ; un échec garde l'ancienne valeur (jamais une liste vide par erreur). */
  private async lire(g: number) {
    const id = this.id;
    // Chaque appel passe par une promesse : un échec, même immédiat, ne casse jamais la page.
    const appel = <T>(f: () => Promise<T>) => Promise.resolve().then(f);
    const [poses, proposes, vortex] = await Promise.all([
      this.possibles
        ? appel(() => api.modsInstalles(id)).then(
            (l) => ({ l, erreur: null as string | null }),
            (e) => ({ l: null, erreur: motifDuRefus(e) }),
          )
        : Promise.resolve({ l: [] as ModInstalle[], erreur: null }),
      this.possibles
        ? appel(() => api.jeuTriches(id))
            .then((t) => (t.mods ?? []) as ModJeu[])
            .catch(() => null)
        : Promise.resolve([] as ModJeu[]),
      appel(() => api.modsVortexEtat(id)).then(
        (e) => ({ e }),
        () => null,
      ),
    ]);
    if (!this.vivante(g)) return;
    if (poses.l) this.poses = poses.l;
    this.erreurPoses = poses.erreur;
    this.proposes = proposes;
    if (vortex) this.vortex = vortex.e;
    this.charge = true;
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
