// 📦 Contrat 1.79 partie D (30/12) : la source de la section « 📦 Gardés par Firehouse » de la page des mods d'un jeu PC
// (bureau et canapé, le même composant). Elle lit les mods LOCAUX du jeu de Nexus affiché (le sous-jeu choisi d'une
// collection, partie A) pour le profil ouvert — liste gardée par le cœur pour CE profil et CE jeu de Nexus, jamais dans
// un cache commun ; hors ligne, la dernière liste s'affiche et rien ne s'installe. Le plan des seules archives prêtes est
// lu (en fond, une à une) : « 📦 Installer » n'est utilisable que si ce plan est prêt ; sinon son motif est dit tel
// quel. Une action à la fois sur la page (`autreAction`).
import { api, type ModLocalPc, type PlanModPc } from '$lib/api';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { installerModLocal, prendreNouvelleVersion } from './installLocal';
import { firehouseInjoignable } from './modsNexus';
import { etatLocal, messagePlanLocal, refusPlanPretLocal } from './modsLocaux';

/** Au plus ce nombre de plans lus en fond par liste (le lot KH n'a que deux archives). */
const PLANS_MAX = 10;

export class ModsLocauxJeu {
  id = $state(0);
  domaine = $state<string | null>(null);
  /** Le profil de la liste affichée : jamais la liste d'un autre profil. */
  profil = $state<string | null>(null);
  mods = $state<ModLocalPc[]>([]);
  horsLigne = $state(false);
  gardeLe = $state<number | null>(null);
  /** Le motif d'une lecture refusée qui n'est PAS une panne (jeton refusé, réponse illisible…) : dit tel quel, la liste
   * vidée (jamais « hors ligne » à tort). */
  erreur = $state<string | null>(null);
  /** Le plan lu de chaque archive prête (`mod_local` → plan, ou le motif d'une lecture refusée). */
  plans = $state<Record<string, PlanModPc | { erreur: string }>>({});
  /** L'action en cours (`mod_local`) : une seule à la fois. */
  action = $state<string | null>(null);
  /** Une autre action de la page est en cours (un mod de Nexus, un pack…). */
  autreAction: () => boolean = () => false;
  /** Après une installation : la page relit « Installés ». */
  apres: () => void = () => {};
  private g = 0;

  get bloque(): boolean {
    return this.action !== null || this.autreAction();
  }

  /** Ce que dit le plan d'une archive prête (`null` : prêt, ou pas encore lu). */
  motifPlan(m: ModLocalPc): string | null {
    const p = this.plans[m.mod_local];
    if (!p) return null;
    if ('erreur' in p) return p.erreur;
    return messagePlanLocal(p) ?? refusPlanPretLocal(p);
  }

  /** Le plan de cette archive est-il prêt (et posable par Frogtend) ? */
  planPret(m: ModLocalPc): boolean {
    const p = this.plans[m.mod_local];
    return !!p && !('erreur' in p) && p.etat === 'pret' && refusPlanPretLocal(p) === null;
  }

  /** « 📦 Installer » grisé (mais focalisable) : hors ligne, une action en cours, déjà posé, ou plan pas prêt. */
  desactivee(m: ModLocalPc): boolean {
    return this.bloque || this.horsLigne || m.pose || etatLocal(m) !== 'posable' || !this.planPret(m);
  }

  /** « ⬆ Prendre la nouvelle version » grisé : hors ligne, ou une action en cours. */
  remplacementDesactive(): boolean {
    return this.bloque || this.horsLigne;
  }

  /** Lit la liste du jeu de Nexus `domaine` (rien sans jeu de Nexus) ; une lecture plus ancienne encore en route est oubliée. */
  async ouvrir(id: number, domaine: string | null, profil: string | null = etat.profilOuvert?.id ?? null) {
    const g = ++this.g;
    // Un autre jeu (ou un autre jeu de la collection), un autre profil : tout repart de zéro. Une relecture du même
    // garde la liste affichée jusqu'à la réponse (la sélection reste sur sa ligne : les lignes sont rangées par
    // `mod_local`).
    if (id !== this.id || domaine !== this.domaine || profil !== this.profil) {
      this.mods = [];
      this.plans = {};
      this.horsLigne = false;
      this.gardeLe = null;
      this.erreur = null;
    }
    this.id = id;
    this.domaine = domaine;
    this.profil = profil;
    if (!domaine) {
      this.mods = [];
      this.erreur = null;
      return;
    }
    try {
      const l = await api.modsPcLocaux(id, domaine, profil);
      if (g !== this.g) return;
      this.mods = l.mods;
      this.horsLigne = l.hors_ligne;
      this.gardeLe = l.garde_le_ms;
      this.erreur = null;
    } catch (e) {
      if (g !== this.g) return;
      // Une vraie panne (réseau, Firehouse qui ne répond pas) : la liste affichée reste, marquée hors ligne (rien ne
      // s'installe depuis elle) ; sans liste, la section ne s'affiche pas (« Trouver des mods » dit déjà l'état).
      if (firehouseInjoignable(e)) {
        if (this.mods.length) this.horsLigne = true;
        return;
      }
      // Tout autre refus : la liste n'est plus prise pour vraie, et le motif exact est dit.
      this.mods = [];
      this.plans = {};
      this.horsLigne = false;
      this.erreur = motifDuRefus(e);
      return;
    }
    if (!this.horsLigne) await this.lirePlans(g);
  }

  /** Relit la liste (après une installation). */
  relire() {
    return this.ouvrir(this.id, this.domaine, this.profil);
  }

  /** On quitte la page : plus rien n'arrive. */
  fermer() {
    this.g++;
  }

  private async lirePlans(g: number) {
    const d = this.domaine;
    if (!d) return;
    for (const m of this.mods.filter((x) => etatLocal(x) === 'posable' && !x.pose).slice(0, PLANS_MAX)) {
      try {
        const p = await api.modsPcLocalPlan(this.id, d, m.mod_local, null, [], null, this.profil);
        if (g !== this.g) return;
        this.plans = { ...this.plans, [m.mod_local]: p };
      } catch (e) {
        if (g !== this.g) return;
        this.plans = { ...this.plans, [m.mod_local]: { erreur: motifDuRefus(e) } };
      }
    }
  }

  async installer(m: ModLocalPc) {
    const d = this.domaine;
    if (!d || this.desactivee(m)) return;
    this.action = m.mod_local;
    try {
      if (await installerModLocal(this.id, d, m)) this.apres();
    } finally {
      this.action = null;
    }
    await this.relire();
  }

  async prendreNouvelle(m: ModLocalPc) {
    const d = this.domaine;
    if (!d || !m.remplace_par || this.remplacementDesactive()) return;
    this.action = m.mod_local;
    try {
      if (await prendreNouvelleVersion(this.id, d, m)) this.apres();
    } finally {
      this.action = null;
    }
  }
}
