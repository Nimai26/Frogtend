// Lot M1 (✅ Seb 25/11), mis en commun en M2a (03/12) : les actions sur les anciens mods de Vortex, partagées par le
// bloc « 🧩 Mods » (`BlocModsVortex`, retrait et reprise) et la page des mods d'un jeu PC (remettre, ranger de nouveau,
// tout remettre, tout ranger). Chaque action = la QUESTION (rien ne bouge avant le oui) puis le TRAVAIL (parties à
// l'abri d'abord, puis la progression, puis le cœur, puis le toast). Le cœur n'a pas changé : mêmes appels, mêmes
// garde-fous. `annoncer` : ce que le lecteur d'écran entend (l'étape, puis la fin ; jamais le pourcentage).
import { api, taille, type EtatVortex, type ModVortex } from '$lib/api';
import { confirmer, toast } from '$lib/dialogues/fenetres.svelte';
import { tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { ligneLanceur, lireLanceur, type OperationLanceur } from './modsNexus';
import { avecProgres, type DepartProgres } from './progres.svelte';
import {
  messageApresRemise,
  messageApresRetraitMod,
  messageApresToutRanger,
  messageRemise,
  messageRetrait,
  messageRetraitMod,
  messageToutRanger,
  messageToutRemettre,
  retraitModComplet,
  titreRetrait,
  titreRetraitMod,
  toastRetrait,
} from './vortex';

export interface ActionVortex {
  demander: () => Promise<boolean>;
  faire: (annoncer: (t: string) => void) => Promise<void>;
}

/** Une opération : les parties à l'abri d'abord (la personne choisit si c'est impossible), puis la progression. */
function operer<T>(id: number, message: string, faire: (suivi: number) => Promise<T>, depart?: DepartProgres): Promise<T | undefined> {
  return avecAbriAvant(id, 'avant_mod', () => avecProgres(message, false, faire, depart), { jeuPc: true });
}

export const fichiersDe = (l: ModVortex[]) => l.reduce((n, m) => n + m.fichiers, 0);

/** Lot LO (Seb, 15/12, « prévenir seulement, partout ») : le message de la question, suivi de la ligne ℹ quand le
 * lanceur de la boutique du jeu est ouvert (lu au clic, jamais pour un jeu sans boutique ; une erreur : rien). Jamais
 * une alerte, jamais un refus. */
export async function messageAvecLanceur(id: number, message: string, operation: OperationLanceur): Promise<string> {
  const l = ligneLanceur(await lireLanceur(id, tele.jeux[id]?.installation?.boutique?.source), operation);
  return l ? `${message}\n\n${l}` : message;
}

/** 🧹 Retirer tous les mods posés par Vortex (confirmation « danger »). */
export function actionRetirer(id: number, vu: EtatVortex): ActionVortex {
  return {
    demander: async () => confirmer(titreRetrait(vu), { message: await messageAvecLanceur(id, messageRetrait(vu, taille), 'retrait'), danger: true, libelleValider: '🧹 Retirer les mods' }),
    faire: async (annoncer) => {
      annoncer('Retrait des mods de Vortex en cours.');
      const b = await operer(id, '🧹 Retrait des mods de Vortex (ne ferme pas Frogtend)', (s) => api.modsVortexRetirer(id, s), { etape: 'verification', total: fichiersDe(vu.mods) });
      if (b === undefined) return annoncer('');
      toast(toastRetrait(b), 'ok');
      annoncer('Mods retirés.');
    },
  };
}

/** ▶ Reprendre un retrait interrompu (sans question : la personne avait déjà dit oui). */
export function actionReprendre(id: number, retrait: NonNullable<EtatVortex['retrait']>): ActionVortex {
  // La barre part du vrai compte : les fichiers déjà rangés avant la coupure.
  const depart: DepartProgres = { etape: 'retrait', total: retrait.total - retrait.laisses, faits: Math.max(0, retrait.faits - retrait.laisses) };
  return {
    demander: async () => true,
    faire: async (annoncer) => {
      annoncer('Reprise du retrait des mods.');
      const b = await operer(id, '🧹 Retrait des mods de Vortex (ne ferme pas Frogtend)', (s) => api.modsVortexReprendre(id, s), depart);
      if (b === undefined) return annoncer('');
      toast(toastRetrait(b), 'ok');
      annoncer('Mods retirés.');
    },
  };
}

/** ↩ Remettre UN mod rangé dans le jeu. */
export function actionRemettre(id: number, m: ModVortex, version: string | null): ActionVortex {
  return {
    demander: async () => confirmer(`↩ Remettre « ${m.nom} » ?`, { message: await messageAvecLanceur(id, messageRemise(m, version), 'remise'), libelleValider: '↩ Remettre' }),
    faire: async (annoncer) => {
      annoncer(`Remise de ${m.nom}.`);
      const b = await operer(id, `↩ Remise de « ${m.nom} » (ne ferme pas Frogtend)`, (s) => api.modsVortexRemettre(id, m.source, s), { etape: 'remise', total: m.fichiers });
      if (b === undefined) return annoncer('');
      toast(messageApresRemise(b, m.nom), b.places_prises || b.changes ? 'alerte' : 'ok');
      annoncer('Mod remis.');
    },
  };
}

/** ↩ Tout remettre comme avant (tous les mods rangés, ou ce qu'un retrait interrompu avait déjà rangé). */
export function actionToutRemettre(id: number, e: EtatVortex): ActionVortex {
  const n = e.retires.length;
  const interrompu = !!e.retrait?.en_cours;
  const version = e.diagnostic.version ?? null;
  const depart: DepartProgres = { etape: 'remise', total: fichiersDe(e.retires) };
  return {
    demander: async () =>
      confirmer('↩ Tout remettre comme avant ?', { message: await messageAvecLanceur(id, messageToutRemettre(interrompu, n, version), 'remise'), libelleValider: '↩ Tout remettre' }),
    faire: async (annoncer) => {
      annoncer('Remise des mods en cours.');
      const b = await operer(id, '↩ Remise des mods dans le jeu (ne ferme pas Frogtend)', (s) => api.modsVortexToutRemettre(id, s), depart);
      if (b === undefined) return annoncer('');
      toast(messageApresRemise(b, null), b.places_prises || b.changes ? 'alerte' : 'ok');
      annoncer('Mods remis.');
    },
  };
}

/** 🧹 Ranger de nouveau UN mod remis (« 🧩 Dans le jeu »). */
export function actionRetirerMod(id: number, m: ModVortex): ActionVortex {
  return {
    demander: async () => confirmer(titreRetraitMod(m), { message: await messageAvecLanceur(id, messageRetraitMod(m), 'retrait'), danger: true, libelleValider: '🧹 Ranger' }),
    faire: async (annoncer) => {
      annoncer(`Rangement de ${m.nom}.`);
      const b = await operer(id, `🧹 Rangement de « ${m.nom} » (ne ferme pas Frogtend)`, (s) => api.modsVortexRetirerMod(id, m.source, s), { etape: 'retrait', total: m.fichiers });
      if (b === undefined) return annoncer('');
      toast(messageApresRetraitMod(b, m.nom), retraitModComplet(b) ? 'ok' : 'alerte');
      annoncer('Mod rangé.');
    },
  };
}

/** 🧹 « Tout ranger de nouveau » : chaque mod remis (sans le dépôt de Vortex, plus de retrait global possible). */
export function actionToutRanger(id: number, remis: ModVortex[]): ActionVortex {
  const n = remis.length;
  const total = fichiersDe(remis);
  return {
    demander: async () =>
      confirmer(n === 1 ? '🧹 Ranger de nouveau le mod remis ?' : `🧹 Ranger de nouveau les ${n.toLocaleString('fr-FR')} mods remis ?`, {
        message: await messageAvecLanceur(id, messageToutRanger(n), 'retrait'),
        danger: true,
        libelleValider: '🧹 Tout ranger',
      }),
    faire: async (annoncer) => {
      annoncer('Rangement des mods remis en cours.');
      const b = await operer(id, '🧹 Rangement des mods remis (ne ferme pas Frogtend)', (s) => api.modsVortexToutRanger(id, s), { etape: 'retrait', total });
      if (b === undefined) return annoncer('');
      toast(messageApresToutRanger(b), retraitModComplet(b) ? 'ok' : 'alerte');
      annoncer('Mods rangés.');
    },
  };
}
