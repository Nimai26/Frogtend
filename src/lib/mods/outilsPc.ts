// 🧰 M3b (04/12) : les outils de mods installés pour TOUT LE PC (contrat 1.63 lot 2 : Fluffy Mod Manager). Ils vont dans
// le dossier des outils de mods RÉGLÉ (⚙ Réglages ▸ Emplacements, au canapé aussi), chacun dans son sous-dossier ; le
// dossier proposé d'office est sous les données de Frogtend. Le cœur revérifie tout (jamais un lien, jamais un dossier
// OneDrive « en ligne seulement », un outil ne se retire pas tant qu'un mod lui est confié). Jamais une boîte native ;
// jamais un nom de fichier technique à l'écran.
import { api, type OutilPcVu, type OutilsPcEtat } from '$lib/api';
import { choisir, confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { reglerPc } from '$lib/etat.svelte';
import { demanderUnDossier } from '$lib/reglages/choixDossier';

/** Le réglage (`pc.json`). */
export const REGLAGE_OUTILS_MODS = 'dossierOutilsMods';

/** Ce que dit la ligne d'un outil installé pour tout le PC. */
export function detailOutilPc(o: Pick<OutilPcVu, 'utilise_par' | 'ailleurs' | 'interrompu' | 'version'>): string {
  if (o.interrompu) return '⚠ Installation interrompue : « Retirer » remet son dossier comme avant (ses réglages restent).';
  if (o.ailleurs) return '📁 Installé dans l’ancien dossier des outils : Frogtend n’y touche plus.';
  const v = o.version?.trim() ? `version ${o.version.trim()} · ` : '';
  if (o.utilise_par > 0) return `${v}${o.utilise_par} mod${o.utilise_par > 1 ? 's lui sont confiés' : ' lui est confié'} : il ne se retire qu’après eux.`;
  return `${v}plus aucun mod ne lui est confié.`;
}

/** Le retrait d'un outil du PC est-il possible maintenant ? (le cœur le revérifie) ; une installation interrompue se
 * retire aussi (elle remet le dossier de l'outil comme avant). */
export function outilPcRetirable(o: Pick<OutilPcVu, 'utilise_par' | 'ailleurs' | 'interrompu'>): boolean {
  return o.utilise_par === 0 && !o.ailleurs;
}

/** Pourquoi le dossier ne peut pas changer : des outils y sont installés (ils ne suivent pas : il faudrait les retirer
 * d'abord). `null` : il peut changer. */
export function motifDossierFige(e: Pick<OutilsPcEtat, 'outils'> | null): string | null {
  const l = (e?.outils ?? []).filter((o) => !o.ailleurs);
  if (!l.length) return null;
  return `${l.map((o) => `« ${o.nom} »`).join(', ')} ${l.length > 1 ? 'sont installés' : 'est installé'} dans ce dossier : retire-${l.length > 1 ? 'les' : 'le'} d’abord pour changer de dossier.`;
}

/** 📂 Au bureau : choisir le dossier des outils de mods (le sélecteur de Windows ou un chemin tapé), revérifié par le cœur
 * avant d'être réglé. Rend le dossier réglé, ou `null`. */
export async function choisirDossierOutilsMods(e: OutilsPcEtat | null): Promise<string | null> {
  const fige = motifDossierFige(e);
  if (fige) {
    await informer('🧰 Le dossier des outils de mods', fige);
    return null;
  }
  const c = await demanderUnDossier('🧰 Le dossier des outils de mods', 'Où installer les outils de mods pour tout le PC (par exemple Fluffy Mod Manager) ?', e?.propose ?? 'D:\\Outils de mods');
  if (!c) return null;
  return regler(c);
}

/** Règle un dossier après l'avoir fait revérifier par le cœur (refus dit dans une fenêtre maison). */
async function regler(c: string): Promise<string | null> {
  const refus = await api.modsOutilsPcRefus(c).catch((x) => motifDuRefus(x));
  if (refus) {
    await informer('🧰 Choisis un autre dossier', refus);
    return null;
  }
  await reglerPc(REGLAGE_OUTILS_MODS, c);
  toast(`✅ Dossier des outils de mods : ${c}.`);
  return c;
}

/** ↩ Revenir au dossier proposé d'office (sous les données de Frogtend). */
export async function revenirAuDossierPropose(e: OutilsPcEtat | null): Promise<boolean> {
  const fige = motifDossierFige(e);
  if (fige) {
    await informer('🧰 Le dossier des outils de mods', fige);
    return false;
  }
  await reglerPc(REGLAGE_OUTILS_MODS, '');
  toast('✅ Les outils de mods iront dans le dossier proposé par Frogtend.');
  return true;
}

/** 🎮 Au canapé (règle « tout réglage aussi au canapé ») : le dossier se choisit à la manette, entre le dossier proposé
 * d'office et celui déjà réglé ; un autre dossier se choisit au bureau. Rend le dossier réglé, ou `null`. */
export async function choisirDossierOutilsModsAuCanape(e: OutilsPcEtat | null): Promise<string | null> {
  const fige = motifDossierFige(e);
  if (fige) {
    await informer('🧰 Le dossier des outils de mods', fige);
    return null;
  }
  if (!e) return null;
  const options = [{ valeur: e.propose, libelle: `📁 ${e.propose}`, detail: 'proposé par Frogtend (conseillé)' }];
  if (e.regle && e.dossier !== e.propose) options.push({ valeur: e.dossier, libelle: `📁 ${e.dossier}`, detail: 'celui choisi jusqu’ici' });
  options.push({ valeur: '', libelle: '⏭ Un autre dossier : plus tard, au bureau', detail: '⚙ Réglages ▸ Emplacements' });
  const c = await choisir<string>('🧰 Le dossier des outils de mods', options, 'Où installer les outils de mods pour tout le PC ?');
  if (!c) return null;
  if (c === e.propose) return (await revenirAuDossierPropose(e)) ? c : null;
  return regler(c);
}

/** 🗑 Retire un outil installé pour tout le PC, après un oui (refusé par le cœur tant qu'un mod lui est confié, ou s'il est
 * ouvert). Son dossier reste, avec ses réglages et les mods qu'on lui a confiés. `true` : retiré. */
export async function retirerOutilPc(o: Pick<OutilPcVu, 'cle' | 'nom' | 'utilise_par' | 'ailleurs' | 'interrompu'>): Promise<boolean> {
  if (!outilPcRetirable(o)) {
    await informer(`🧰 ${o.nom}`, detailOutilPc({ ...o, version: '' }));
    return false;
  }
  const oui = await confirmer(`🧰 Retirer « ${o.nom} » ?`, {
    message: 'Frogtend retire les fichiers qu’il a installés pour cet outil. Ses réglages et les mods qu’on lui a confiés restent dans son dossier (rien d’autre n’est touché). Ferme-le d’abord s’il est ouvert.',
    libelleValider: 'Retirer l’outil',
  });
  if (!oui) return false;
  try {
    const r = await api.modsOutilPcRetirer(o.cle);
    toast(`🧰 « ${o.nom} » retiré${r.gardes.length ? ` ; ${r.gardes.length} fichier(s) modifié(s) depuis, gardé(s) de côté` : ''}. Son dossier reste.`);
    return true;
  } catch (x) {
    toast(`Refusé : ${motifDuRefus(x)}`, 'erreur');
    return false;
  }
}
