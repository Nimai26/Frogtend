// Les mises à jour de Frogtend : vérifiées au démarrage, installées SEULEMENT après accord.

import { isTauri } from '@tauri-apps/api/core';
import { confirmer, fermerToast, toast } from './dialogues/fenetres.svelte';
import { installationEmulateur } from './emulateurs/assistant.svelte';
import { lotOutils } from './emulateurs/outils.svelte';
import { motifDuRefus } from './dialogues/messages';
import { auCanape } from './taodbox/canape';
import { lancementImpossible } from './ludotheque/jeu.svelte';

/** L'attente d'une installation en cours avant de mettre Frogtend à jour : 1 200 pas de 500 ms (10 min). */
const ATTENTE_MAX_PAS = 1200;

export type ResultatVerification = 'a-jour' | 'installee' | 'refusee' | 'indisponible' | 'erreur';

/**
 * Cherche une nouvelle version. S'il y en a une, la propose ; ne télécharge et n'installe qu'après un oui.
 * `silencieux` : au démarrage, on ne dit rien quand tout est à jour ou que la vérification échoue.
 */
export async function verifierMiseAJour(silencieux = false): Promise<ResultatVerification> {
  if (!isTauri()) return 'indisponible';
  try {
    const { check } = await import('@tauri-apps/plugin-updater');
    const maj = await check();
    if (!maj) {
      if (!silencieux) toast('✅ Frogtend est à jour.');
      return 'a-jour';
    }
    // Rien d'office au canapé ni pendant une partie (revue du 08/12) : la question reviendra au prochain démarrage.
    if (silencieux && (auCanape() || lancementImpossible())) return 'refusee';

    const oui = await confirmer(`⬆ Frogtend ${maj.version} est disponible`, {
      message:
        `Tu as la version ${maj.currentVersion}.` +
        (maj.body ? `\n\n${maj.body}` : '') +
        '\n\nFrogtend va télécharger la mise à jour, l’installer, puis redémarrer.',
      libelleValider: '⬇ Mettre à jour',
    });
    if (!oui) return 'refusee';
    // Un émulateur en pleine mise à jour (proposée au démarrage), ou un lot d'outils (Cheat Engine…) : Frogtend ne
    // redémarre qu'après eux.
    const occupe = () => installationEmulateur.id !== null || lotOutils.enCours;
    if (occupe()) {
      const attente = toast('⏳ Frogtend se mettra à jour après l’installation en cours.', 'neutre', { jusquaFermeture: true });
      // 10 min au plus : ensuite la mise à jour de Frogtend est remise (jamais un redémarrage au milieu d'une
      // installation).
      for (let i = 0; occupe() && i < ATTENTE_MAX_PAS; i++) await new Promise((r) => setTimeout(r, 500));
      fermerToast(attente);
      if (occupe()) {
        toast('⏳ La mise à jour de Frogtend attendra la fin de l’installation : elle te sera reproposée au prochain démarrage (ou ⚙ Options ▸ À propos).', 'neutre');
        return 'refusee';
      }
    }

    let recu = 0;
    let total = 0;
    await maj.downloadAndInstall((e) => {
      if (e.event === 'Started') total = e.data.contentLength ?? 0;
      else if (e.event === 'Progress') recu += e.data.chunkLength;
    });
    // Vérifier le résultat, pas le retour : on annonce les octets reçus.
    toast(`✅ Mise à jour installée (${(recu / 1e6).toFixed(1)} Mo${total ? ` sur ${(total / 1e6).toFixed(1)}` : ''}). Redémarrage…`);
    const { relaunch } = await import('@tauri-apps/plugin-process');
    await relaunch();
    return 'installee';
  } catch (e) {
    if (!silencieux) toast(`Impossible de vérifier les mises à jour : ${motifDuRefus(e)}`, 'erreur');
    return 'erreur';
  }
}
