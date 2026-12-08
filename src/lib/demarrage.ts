// La file des fenêtres du démarrage (Seb, 08/12) : une question à la fois, dans l'ordre — la mise à jour de Frogtend,
// puis la sauvegarde à restaurer et le bouton Xbox (à l'ouverture du profil), puis les OUTILS, puis les mises à jour
// des émulateurs. Chaque étape attend la fin de la précédente (sa réponse, et le travail qui suit un oui) ; une étape
// qui échoue n'arrête jamais les suivantes.

import { pile } from '$lib/dialogues/fenetres.svelte';

let queue: Promise<unknown> = Promise.resolve();

const attendre = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Ajoute une étape à la file ; elle commence quand toutes celles d'avant sont finies. */
export function enFile<T>(etape: () => Promise<T>): Promise<T | undefined> {
  const p = queue.then(etape).catch(() => undefined);
  queue = p;
  return p;
}

/** Attend qu'aucune fenêtre ne soit ouverte (une question posée hors de la file : jamais deux empilées), `max` pas
 * de `pas` ms au plus. Rend vrai si la place est libre. */
export async function pileVide(max = 1200, pas = 500): Promise<boolean> {
  for (let i = 0; pile.dialogues.length && i < max; i++) await attendre(pas);
  return pile.dialogues.length === 0;
}

/** Pose des questions l'une APRÈS l'autre (sauvegarde à restaurer, puis bouton Xbox) : chacune n'est lancée qu'à la
 * fin de la précédente, ou au bout de `plafond` ms (une longue sauvegarde automatique ne retient pas la suite
 * indéfiniment). Une question qui échoue n'arrête pas les suivantes. */
export async function attendreQuestions(questions: (() => Promise<unknown>)[], plafond = 10 * 60 * 1000): Promise<void> {
  for (const q of questions) {
    await Promise.race([
      Promise.resolve()
        .then(q)
        .catch(() => undefined),
      attendre(plafond),
    ]);
  }
}
