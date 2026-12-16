// 🎯 M5a (04/12) : le TRAINER d'un jeu PC (contrat 1.63 lot 4a) — l'état de la section « 🎯 Trainer » (TM2, 16/12 : dans
// l'onglet « 🎯 Triches » de la page « 🎯 Triches et mods », bureau et canapé), son installation (accord unique), son retrait (comme tout outil du PC), le réglage « lancer le
// trainer avec le jeu », et la préparation d'un lancement « avec le trainer » (✅ Seb 04/12 : trainer administrateur
// refusé au canapé, dit AVANT ; parties à l'abri d'abord, et « Lancer quand même ? » si aucune sauvegarde n'est
// trouvée ; question maison avant CHAQUE lancement d'un trainer administrateur). Le cœur revérifie tout ; jamais une
// boîte native.
import { api, type TrainerVu } from '$lib/api';
import { choisir, confirmer, fermerToast, informer, toast, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { auCanape } from '$lib/taodbox/canape';
import { avecProgres } from './progres.svelte';
import { libelleInstaller, messageEvenement, nomTrainer, texteAccordTrainer, texteFenetreTrainer, titreRefus, trainerPose } from './trainer';

/** La section « 🎯 Trainer » d'un jeu. */
export class TrainerJeu {
  id = $state(0);
  vu = $state<TrainerVu | null>(null);
  erreur = $state<string | null>(null);
  /** Une action en cours (installation, retrait, réglage). */
  occupe = $state(false);
  private lecture = 0;

  async ouvrir(id: number) {
    this.id = id;
    this.vu = null;
    this.erreur = null;
    await this.relire();
  }

  /** Relit l'état du trainer. `garder` (TM2 : retour sur l'onglet, fin d'une partie) : une relecture ratée garde ce qui
   * est affiché (jamais un trainer posé effacé par un Firehouse injoignable) — sans erreur à l'écran. */
  async relire(garder = false) {
    const n = ++this.lecture;
    const id = this.id;
    try {
      const v = await api.trainerEtat(id);
      if (n === this.lecture) [this.vu, this.erreur] = [v, null];
    } catch (e) {
      if (n !== this.lecture) return;
      if (garder && this.vu) return;
      [this.vu, this.erreur] = [null, motifDuRefus(e)];
    }
  }

  /** Oublie le trainer affiché (le jeu n'en reçoit pas ici) ; une lecture en cours est ignorée à son retour. */
  vider() {
    this.lecture++;
    [this.vu, this.erreur] = [null, null];
  }

  /** ⬇ Installer (ou mettre à jour) le trainer : UN accord (taille, antivirus, administrateur, version, hors ligne
   * seulement), puis le téléchargement et la pose dans le dossier des outils de mods. */
  async installer(): Promise<boolean> {
    const v = this.vu;
    if (!v || v.etat !== 'pret' || !v.outil || this.occupe) return false;
    if (v.probleme_pc) {
      await informer('🎯 Trainer', v.probleme_pc);
      return false;
    }
    const oui = await confirmer(`🎯 ${libelleInstaller(v).slice(2)} ?`, { message: texteAccordTrainer(v), libelleValider: libelleInstaller(v) });
    if (!oui) return false;
    const o = v.outil;
    this.occupe = true;
    let ok = false;
    try {
      await avecProgres(`Installation de « ${nomTrainer(v)} » (ne ferme pas Frogtend)`, false, (suivi) => api.trainerInstaller(this.id, o.cle, o.revision, suivi, etat.profilOuvert?.id ?? null), {
        etape: 'telechargement',
        total: o.taille,
      });
      ok = true;
    } catch (e) {
      toast(`Le trainer n’est pas installé : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      this.occupe = false;
      await this.relire();
    }
    // MS3a : « lance-le avec… » seulement si la relecture le voit posé (une relecture ratée : la phrase simple). TM2 : le
    // trainer reste où il est (« 🎯 Triches »), le bouton juste en dessous.
    if (ok) {
      toast(
        trainerPose(this.vu)
          ? `🎯 « ${nomTrainer(v)} » installé : lance-le avec « 🎯 Jouer avec le trainer ».`
          : `🎯 « ${nomTrainer(v)} » installé.`,
        'ok',
      );
    }
    return ok;
  }

  /** 🗑 Retirer le trainer (comme tout outil du PC : refusé s'il est ouvert). */
  async retirer(): Promise<boolean> {
    const v = this.vu;
    if (!v?.outil || v.outil.etat === 'a_poser' || this.occupe) return false;
    const nom = nomTrainer(v);
    const oui = await confirmer(`🎯 Retirer « ${nom} » ?`, {
      message: 'Frogtend retire le trainer de ce PC. Ferme-le d’abord s’il est ouvert. Tes parties ne sont pas touchées.',
      libelleValider: 'Retirer le trainer',
    });
    if (!oui) return false;
    this.occupe = true;
    try {
      await api.modsOutilPcRetirer(v.outil.cle);
      toast(`🎯 « ${nom} » retiré.`);
      return true;
    } catch (e) {
      toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
      return false;
    } finally {
      this.occupe = false;
      await this.relire();
    }
  }

  /** ✅ Seb 05/12 : oublie (ou retient) la réponse « jouer quand même sans sauvegarde à mettre à l'abri » de ce jeu. */
  async basculerSansSauvegarde() {
    const v = this.vu;
    if (!v || this.occupe) return;
    this.occupe = true;
    try {
      await api.trainerSansSauvegarde(this.id, !v.sans_sauvegarde);
      this.vu = { ...v, sans_sauvegarde: !v.sans_sauvegarde };
    } catch (e) {
      toast(`Réglage pas changé : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      this.occupe = false;
    }
  }

  /** « Lancer le trainer avec le jeu » : oui ↔ non (bureau et canapé). */
  async basculerAvecLeJeu() {
    const v = this.vu;
    if (!v || this.occupe) return;
    this.occupe = true;
    try {
      await api.trainerReglage(this.id, !v.avec_le_jeu);
      this.vu = { ...v, avec_le_jeu: !v.avec_le_jeu };
    } catch (e) {
      toast(`Réglage pas changé : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      this.occupe = false;
    }
  }
}

/** Ce que rend la préparation d'un lancement avec le trainer : avec (et si Windows demandera l'autorisation), `sans`
 * (la personne joue sans le trainer), ou `annule` (rien ne se lance). */
export type PreparationLancement = { admin: boolean } | 'sans' | 'annule';

/** Avant un lancement « avec le trainer » (dans `jouer`, AVANT l'attente d'une boutique) :
 * 1. le lancement préparé par le cœur (« 🎯 Préparation du trainer… ») ; un refus : UNE fenêtre (par le réglage « avec
 *    le jeu » : « ▶ Jouer sans le trainer » / « Annuler » ; par le bouton 🎯 : le motif) ;
 * 2. l'abri des parties (« 🛟 Tes parties d'abord… »), sans question s'il réussit ; un échec : la fenêtre maison
 *    habituelle ;
 * 3. UNE fenêtre « 🎯 Jouer avec le trainer ? » : avertissements, « aucune sauvegarde » s'il y a lieu, l'autorisation
 *    de Windows d'un trainer administrateur (à CHAQUE lancement, ✅ Seb 04/12), le clavier au canapé, les touches —
 *    « 🎯 Jouer avec le trainer » / « ▶ Jouer sans le trainer » / « Annuler ». Avec, sans sauvegarde : la réponse est
 *    retenue pour ce jeu (✅ Seb 05/12). */
export async function preparerTrainer(id: number, titre: string, parReglage = false): Promise<PreparationLancement> {
  let p;
  const t = toastProgres('🎯 Préparation du trainer…');
  try {
    p = await api.trainerPreparer(id);
  } catch (e) {
    fermerToast(t);
    const m = motifDuRefus(e);
    if (parReglage) return (await confirmer(titreRefus(m), { message: m, libelleValider: '▶ Jouer sans le trainer' })) ? 'sans' : 'annule';
    await informer(titreRefus(m), m);
    return 'annule';
  }
  fermerToast(t);
  // L'abri des parties d'abord (déclencheur « avant_trainer ») : sans question s'il réussit.
  let aucune = false;
  const abri = await avecAbriAvant(
    id,
    'avant_trainer',
    async () => {
      aucune = !(await api.trainerAbriAvant(id));
      return true;
    },
    { jeuPc: true },
  );
  if (!abri) return 'annule';
  const c = await choisir<'avec' | 'sans'>(
    `🎯 « ${titre} » : jouer avec le trainer ?`,
    [
      { valeur: 'avec', libelle: '🎯 Jouer avec le trainer', premier: true },
      { valeur: 'sans', libelle: '▶ Jouer sans le trainer' },
    ],
    texteFenetreTrainer(p, { aucuneSauvegarde: aucune, canape: auCanape() }),
  );
  if (c === null) return 'annule';
  if (c === 'sans') return 'sans';
  if (aucune) await api.trainerSansSauvegarde(id, true).catch(() => {});
  return { admin: p.admin };
}

/** L'événement « trainer » du cœur (lancé, refusé par Windows, resté ouvert…), dit en un message. */
export function direEvenementTrainer(e: { jeu: number; etat: string; message: string | null }) {
  const m = messageEvenement(e);
  if (m) toast(m.texte, m.type);
}
