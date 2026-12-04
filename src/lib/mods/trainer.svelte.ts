// 🎯 M5a (04/12) : le TRAINER d'un jeu PC (contrat 1.63 lot 4a) — l'état de la section « 🎯 Trainer » de la page Mods
// (bureau et canapé), son installation (accord unique), son retrait (comme tout outil du PC), le réglage « lancer le
// trainer avec le jeu », et la préparation d'un lancement « avec le trainer » (✅ Seb 04/12 : trainer administrateur
// refusé au canapé, dit AVANT ; parties à l'abri d'abord, et « Lancer quand même ? » si aucune sauvegarde n'est
// trouvée ; question maison avant CHAQUE lancement d'un trainer administrateur). Le cœur revérifie tout ; jamais une
// boîte native.
import { api, type TrainerVu } from '$lib/api';
import { confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { auCanape } from '$lib/taodbox/canape';
import { avecProgres } from './progres.svelte';
import { libelleInstaller, messageEvenement, nomTrainer, QUESTION_ADMIN, QUESTION_SANS_SAUVEGARDE, REFUS_CANAPE, texteAccordTrainer, texteAvantLancement } from './trainer';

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

  async relire() {
    const n = ++this.lecture;
    const id = this.id;
    try {
      const v = await api.trainerEtat(id);
      if (n === this.lecture) [this.vu, this.erreur] = [v, null];
    } catch (e) {
      if (n === this.lecture) [this.vu, this.erreur] = [null, motifDuRefus(e)];
    }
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
    try {
      await avecProgres(`Installation de « ${nomTrainer(v)} » (ne ferme pas Frogtend)`, false, (suivi) => api.trainerInstaller(this.id, o.cle, o.revision, suivi, etat.profilOuvert?.id ?? null), {
        etape: 'telechargement',
        total: o.taille,
      });
      toast(`🎯 « ${nomTrainer(v)} » installé. Lance-le avec « 🎯 Jouer avec le trainer ».`, 'ok');
      return true;
    } catch (e) {
      toast(`Le trainer n’est pas installé : ${motifDuRefus(e)}`, 'erreur');
      return false;
    } finally {
      this.occupe = false;
      await this.relire();
    }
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

/** Ce que rend la préparation d'un lancement avec le trainer. */
export type PreparationLancement = { admin: boolean } | 'annule' | 'refuse';

/** Avant un lancement « avec le trainer » : le lancement préparé par le cœur (refus dit dans une fenêtre maison), les
 * avertissements de lancement (hors ligne seulement…), l'abri des parties (aucune sauvegarde trouvée : « Lancer quand
 * même ? »), puis, pour un trainer administrateur, la question maison (avant CHAQUE lancement). */
export async function preparerTrainer(id: number, titre: string): Promise<PreparationLancement> {
  let p;
  try {
    p = await api.trainerPreparer(id);
  } catch (e) {
    const m = motifDuRefus(e);
    await informer('🎯 Pas de trainer pour cette partie', m);
    return 'refuse';
  }
  // Au canapé, un trainer administrateur est refusé AVANT tout (le cœur le refuse aussi).
  if (p.admin && auCanape()) {
    await informer('🎯 À lancer depuis le bureau', REFUS_CANAPE);
    return 'refuse';
  }
  const avant = texteAvantLancement(p);
  if (avant && !(await confirmer(`🎯 « ${titre} » avec le trainer`, { message: avant, libelleValider: '🎯 Continuer' }))) return 'annule';
  // L'abri des parties d'abord (déclencheur « avant_trainer ») ; un échec : la fenêtre maison habituelle.
  const abri = await avecAbriAvant(id, 'avant_trainer', async () => {
    if (await api.trainerAbriAvant(id)) return true;
    const oui = await confirmer('🛟 Aucune sauvegarde trouvée', { message: QUESTION_SANS_SAUVEGARDE, libelleValider: '🎯 Lancer quand même' });
    if (!oui) return false;
    await api.partiesContinuerSansAbri(id, 'avant_trainer');
    return true;
  });
  if (!abri) return 'annule';
  if (p.admin && !(await confirmer('🛡 Droits administrateur', { message: QUESTION_ADMIN, libelleValider: 'Continuer' }))) return 'annule';
  return { admin: p.admin };
}

/** L'événement « trainer » du cœur (lancé, refusé par Windows, resté ouvert…), dit en un message. */
export function direEvenementTrainer(e: { jeu: number; etat: string; message: string | null }) {
  const m = messageEvenement(e);
  if (m) toast(m.texte, m.type);
}
