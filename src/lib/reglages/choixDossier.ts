// Le choix d'un dossier (M2b, 03/12) : la même façon que les emplacements des jeux — le sélecteur de Windows, ou un
// chemin tapé à la main —, dans les fenêtres de Frogtend (jamais une boîte native pour la question elle-même). À la
// souris et au clavier seulement : au canapé, le sélecteur de Windows n'est pas pilotable à la manette.
import { api } from '$lib/api';
import { choisir, demander, toast } from '$lib/dialogues/fenetres.svelte';
import { etat, reglerPc } from '$lib/etat.svelte';
import { isTauri } from '@tauri-apps/api/core';

/** Demande un dossier : `null` si la personne annule. `exemple` : le chemin proposé quand on le tape. */
export async function demanderUnDossier(titre: string, question: string, exemple: string): Promise<string | null> {
  const facon = await choisir(titre, [
    { valeur: 'parcourir', libelle: '📂 Choisir un dossier', detail: 'avec l’explorateur de Windows' },
    { valeur: 'taper', libelle: '✏ Taper le chemin', detail: `par exemple ${exemple}` },
  ]);
  if (facon === 'parcourir' && isTauri()) return (await api.parcourir({ dossier: true, titre: question }))?.trim() || null;
  if (facon === 'taper') return (await demander('✏ Chemin du dossier', { valeur: exemple }))?.trim() || null;
  return null;
}

/** 🗂 Le dossier des anciens téléchargements de mods (M2b) : lu seulement, jamais écrit. Rend le dossier réglé, ou
 * `null` si la personne a annulé. */
export async function choisirDossierAnciensMods(): Promise<string | null> {
  const c = await demanderUnDossier(
    '🗂 Le dossier des anciens téléchargements de mods',
    'Où sont les archives des mods téléchargés autrefois (par exemple par Vortex) ?',
    'D:\\Modding\\Telechargements',
  );
  if (!c) return null;
  await reglerPc('dossierAnciensMods', c);
  toast(`✅ Dossier des anciens téléchargements de mods : ${c}. Frogtend ne fait que le lire, il n’y écrit jamais rien.`);
  return etat.pc.dossierAnciensMods || c;
}
