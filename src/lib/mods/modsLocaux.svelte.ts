// 📦 Contrat 1.79 partie D (30/12) : la source de la section « 📦 Gardés par Firehouse » de la page des mods d'un jeu PC
// (bureau et canapé, le même composant). Elle lit les mods LOCAUX du jeu de Nexus affiché (le sous-jeu choisi d'une
// collection, partie A) pour le profil ouvert — liste gardée par le cœur pour CE profil et CE jeu de Nexus, jamais dans
// un cache commun ; hors ligne, la dernière liste s'affiche et rien ne s'installe. Le plan des seules archives prêtes est
// lu (en fond, une à une) : « 📦 Installer » n'est utilisable que si ce plan est prêt ; sinon son motif est dit tel
// quel. Une action à la fois sur la page (`autreAction`).
// Contrat 1.79 B et C : les patchs de Kingdom Hearts et les scripts `.lua` suivent leur propre parcours (`installKh`),
// ouverts seulement quand Firehouse sert leur outil (`kh`, lu à chaque ouverture ; illisible : tout reste fermé).
import { api, type AFaireKhPc, type EtatSuiviSteamPc, type ModLocalPc, type OuvertsKhPc, type PlanModPc, type ResultatKhPc } from '$lib/api';
import { auCanape } from '$lib/taodbox/canape';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { retirerModPose } from '$lib/ludotheque/jeu.svelte';
import { cestFiniKh, installerModKh, retirerModKh, verifierAvecSteam } from './installKh';
import { installerModLocal, prendreNouvelleVersion } from './installLocal';
import { firehouseInjoignable } from './modsNexus';
import { etatLocal, messagePlanLocal, refusPlanPretLocal, sorteKh } from './modsLocaux';

/** Le rythme du suivi de la vérification Steam (l'appmanifest relu). */
export const SUIVI_STEAM_MS = 3_000;

/** Au plus ce nombre de plans lus en fond par liste (le lot KH n'a que deux archives). */
const PLANS_MAX = 10;

/** Seb (30/12) : la section « Gardés par Firehouse » est REPLIÉE par défaut (elle repoussait les filtres tout en bas).
 * Le dépli est gardé pour la session, par profil et par jeu (clé `cleDepliGardes`), jamais sur le disque. */
const deplisGardes = $state<Record<string, boolean>>({});

/** La clé du dépli d'une liste : le profil, la carte et le jeu de Nexus (le sous-jeu d'une collection compris). */
export function cleDepliGardes(lx: Pick<ModsLocauxJeu, 'profil' | 'id' | 'domaine'>): string {
  return `${lx.profil ?? ''}|${lx.id}|${lx.domaine ?? ''}`;
}

/** Pour les tests : oublie les déplis de la session. */
export function oublierDeplisGardes() {
  for (const k of Object.keys(deplisGardes)) delete deplisGardes[k];
}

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
  /** Contrat 1.79 B et C : les sortes KH ouvertes et l'état des patchs de ce jeu (`null` : rien d'ouvert). */
  kh = $state<OuvertsKhPc | null>(null);
  /** La vérification des fichiers due avant la pose d'un patch (`mod_local` → ce qui est à faire). */
  aFaire = $state<Record<string, Extract<AFaireKhPc, { quoi: 'integrite' | 'version_changee' }>>>({});
  /** Le dernier échec d'une pose ou d'un retrait KH (`mod_local` → le bilan du cœur). */
  echec = $state<Record<string, ResultatKhPc>>({});
  /** Le suivi de la vérification Steam ouverte (`mod_local` → son dernier état). */
  suiviSteam = $state<Record<string, EtatSuiviSteamPc>>({});
  private minuteries: Record<string, ReturnType<typeof setTimeout>> = {};
  private g = 0;

  /** Un patch KH ou un script, dont la sorte est ouverte par Firehouse. */
  estKh(m: ModLocalPc): boolean {
    return sorteKh(m.sorte) && etatLocal(m, this.kh) === 'posable';
  }

  /** La section dépliée par la personne (pour la session, ce profil et ce jeu). */
  get deplie(): boolean {
    return deplisGardes[cleDepliGardes(this)] === true;
  }
  set deplie(v: boolean) {
    deplisGardes[cleDepliGardes(this)] = v;
  }

  /** La section reste dépliée quoi qu'il arrive : une action ou une vérification Steam en cours, un geste KH à
   * faire ou interrompu, un échec à lire (jamais caché derrière un repli). */
  get deplieForce(): boolean {
    return (
      this.action !== null ||
      Object.keys(this.suiviSteam).length > 0 ||
      Object.keys(this.aFaire).length > 0 ||
      Object.keys(this.echec).length > 0 ||
      !!this.kh?.interrompu ||
      !!this.kh?.a_rejouer
    );
  }

  /** Ce qui s'affiche : déplié par la personne, ou forcé. */
  get ouverte(): boolean {
    return this.deplie || this.deplieForce;
  }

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
    if (sorteKh(m.sorte)) return this.bloque || this.horsLigne || m.pose || !this.estKh(m);
    return this.bloque || this.horsLigne || m.pose || etatLocal(m) !== 'posable' || !this.planPret(m);
  }

  /** « 🗑 Retirer », « 🛠 Vérifier avec Steam », « ✅ C'est fini » grisés : hors ligne ou une action en cours. */
  gesteKhDesactive(): boolean {
    return this.bloque || this.horsLigne;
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
      this.kh = null;
      this.aFaire = {};
      this.echec = {};
      this.suiviSteam = {};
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
    if (this.horsLigne) return;
    // Les sortes KH, seulement si la liste en porte : toute lecture refusée laisse tout fermé.
    if (this.mods.some((m) => sorteKh(m.sorte))) {
      try {
        const k = await api.modsPcKhOuverts(id, domaine, profil);
        if (g !== this.g) return;
        this.kh = k;
      } catch {
        if (g !== this.g) return;
        this.kh = null;
      }
    } else this.kh = null;
    await this.lirePlans(g);
  }

  /** Relit la liste (après une installation). */
  relire() {
    return this.ouvrir(this.id, this.domaine, this.profil);
  }

  /** On quitte la page : plus rien n'arrive. */
  fermer() {
    this.g++;
    for (const t of Object.values(this.minuteries)) clearTimeout(t);
    this.minuteries = {};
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
      if (sorteKh(m.sorte)) await this.apresKh(m, await installerModKh(this.id, d, m));
      else if (await installerModLocal(this.id, d, m)) this.apres();
    } finally {
      this.action = null;
    }
    await this.relire();
  }

  private async apresKh(m: ModLocalPc, r: Awaited<ReturnType<typeof installerModKh>>) {
    const { [m.mod_local]: _f, ...aFaire } = this.aFaire;
    const { [m.mod_local]: _e, ...echec } = this.echec;
    this.aFaire = !r.fait && r.a_faire ? { ...aFaire, [m.mod_local]: r.a_faire } : aFaire;
    this.echec = !r.fait && r.echec ? { ...echec, [m.mod_local]: r.echec } : echec;
    if (r.fait) this.apres();
  }

  /** 🗑 Retire un patch KH ou un script posé. */
  async retirer(m: ModLocalPc) {
    const d = this.domaine;
    if (!d || !m.pose || !sorteKh(m.sorte) || this.gesteKhDesactive()) return;
    this.action = m.mod_local;
    try {
      await this.apresKh(m, await retirerModKh(this.id, d, m));
    } finally {
      this.action = null;
    }
    await this.relire();
  }

  /** 🛠 Ouvre la vérification de Steam (après un oui), puis suit l'appmanifest toutes les 3 s. */
  async verifier(m: ModLocalPc) {
    const d = this.domaine;
    const appid = this.aFaire[m.mod_local]?.steam_appid;
    if (!d || !appid || this.gesteKhDesactive()) return;
    this.action = m.mod_local;
    let ouvert = false;
    try {
      ouvert = await verifierAvecSteam(this.id, d, m.mod_local, appid);
    } finally {
      this.action = null;
    }
    if (ouvert) {
      this.suiviSteam = { ...this.suiviSteam, [m.mod_local]: { etat: 'attente', secondes: 0, repli_permis: false } };
      this.suivre(m, this.g);
    }
  }

  /** Relit le suivi toutes les `SUIVI_STEAM_MS` tant que Steam n'a pas fini (et que la page est ouverte). Au canapé,
   * Steam fini : Frogtend passe seul à la suite (aucun bouton « C'est fini » à viser). */
  private suivre(m: ModLocalPc, g: number) {
    const d = this.domaine;
    if (!d) return;
    const id = this.id;
    clearTimeout(this.minuteries[m.mod_local]);
    this.minuteries[m.mod_local] = setTimeout(async () => {
      if (g !== this.g || !this.aFaire[m.mod_local]) return;
      let e: EtatSuiviSteamPc;
      try {
        e = await api.modsPcKhSuivreSteam(id, d, m.mod_local, false, this.profil);
      } catch {
        // Une relecture qui échoue : on réessaie au prochain tour (rien n'est noté pour autant).
        if (g === this.g) this.suivre(m, g);
        return;
      }
      if (g !== this.g) return;
      this.suiviSteam = { ...this.suiviSteam, [m.mod_local]: e };
      if (e.etat === 'fini') {
        if (auCanape()) await this.cestFini(m);
        return;
      }
      if (e.etat !== 'introuvable' && e.etat !== 'expire') this.suivre(m, g);
    }, SUIVI_STEAM_MS);
  }

  /** ✅ « C'est fini » (ou `forcer` : le repli des 10 minutes, second oui) : le cœur contrôle la vérification, puis
   * l'installation reprend (accord chiffré). */
  async cestFini(m: ModLocalPc, forcer = false) {
    const d = this.domaine;
    if (!d || !this.aFaire[m.mod_local] || this.gesteKhDesactive()) return;
    this.action = m.mod_local;
    let ok = false;
    try {
      ok = await cestFiniKh(this.id, d, m.mod_local, forcer);
    } finally {
      this.action = null;
    }
    if (ok) {
      const { [m.mod_local]: _f, ...reste } = this.aFaire;
      const { [m.mod_local]: _s, ...suivis } = this.suiviSteam;
      clearTimeout(this.minuteries[m.mod_local]);
      this.aFaire = reste;
      this.suiviSteam = suivis;
      await this.installer(m);
    }
  }

  /** 🗑 Retire un mod gardé (archive) posé par Frogtend, depuis sa carte (Seb, 31/12 : « il n'y a pas retirer ») : le
   * même retrait que dans « 🧩 Installés » (accord, parties à l'abri), sur le manifeste posé pour ce mod local. */
  async retirerPose(m: ModLocalPc) {
    const d = this.domaine;
    if (!d || !m.pose || sorteKh(m.sorte) || this.bloque) return;
    this.action = m.mod_local;
    try {
      const poses = await api.modsInstalles(this.id).catch(() => null);
      const inst = poses?.find((x) => x.mod_local === m.mod_local && x.domaine === d && x.etat === 'installe');
      if (!inst) {
        toast('Ce mod n’est plus noté comme posé : la liste va être relue.', 'alerte');
      } else if (await retirerModPose(this.id, inst)) this.apres();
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
