// La progression d'une installation de mod (lot 0.82.3) : un message non cliquable, avec une barre, l'étape, les
// octets, le débit et le temps restant (calculés par le cœur, événement `mod-progres`).
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { fermerToast, majProgres, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { chiffresMod, ETAPE_MOD, etapeSansCompte, pourcentMod, type ProgresMod } from './mods';

let prochain = 0;

/** Ce qu'on sait AVANT le premier événement du cœur (étape et total connus de l'écran). */
export type DepartProgres = Pick<ProgresMod, 'etape' | 'total'> & { faits?: number };

/** L'état montré pour un événement (ou pour le départ). `pourcent` vaut -1 pendant l'installeur de GOG (rien à compter :
 * barre « en cours » animée, défaut vu par Seb le 28/11 : une barre vide qui ne bouge pas). */
export function etatProgres(p: Omit<ProgresMod, 'suivi'>, approx: boolean) {
  const pourcent = etapeSansCompte(p.etape) && !(p.total > 0) ? -1 : pourcentMod({ suivi: 0, ...p });
  return { etape: ETAPE_MOD[p.etape] ?? '', chiffres: chiffresMod({ suivi: 0, ...p }, approx && p.etape === 'telechargement'), pourcent };
}

/** Ce qu'on montre d'une progression (l'étape, les chiffres, le pourcentage ; -1 : sans compte). */
export type EtatProgres = ReturnType<typeof etatProgres>;

/** Lance `travail(suivi)` en montrant sa progression ; le message et l'écoute s'arrêtent quoi qu'il arrive.
 * `approx` : le total annoncé est arrondi (Nexus). `depart` (0.227.1, défaut vu par Seb le 25/11) : l'étape et le total
 * connus d'avance, montrés tout de suite (« 0 fichier sur 2 014 ») — le cœur ne parle qu'une fois le jeu vérifié et
 * les parties à l'abri, jamais une barre muette d'ici là. MS3c : `dans` reçoit la progression à la place du message
 * (la fenêtre d'un pack la montre). */
export async function avecProgres<T>(
  message: string,
  approx: boolean,
  travail: (suivi: number) => Promise<T>,
  depart?: DepartProgres,
  surProgres?: (p: ProgresMod) => void,
  dans?: (message: string, e: EtatProgres | null) => void,
): Promise<T> {
  const suivi = ++prochain;
  let t = 0;
  // MS3c : la progression montrée DANS une fenêtre déjà ouverte (celle d'un pack), jamais un message de plus.
  if (dans) {
    const arreter = isTauri()
      ? await listen<ProgresMod>('mod-progres', (e) => {
          if (e.payload.suivi !== suivi) return;
          dans(message, etatProgres(e.payload, approx));
          surProgres?.(e.payload);
        }).catch(() => () => {})
      : () => {};
    dans(message, depart && depart.total > 0 ? etatProgres({ etape: depart.etape, total: depart.total, faits: Math.min(depart.faits ?? 0, depart.total), debit: 0 }, approx) : null);
    try {
      return await travail(suivi);
    } finally {
      arreter();
    }
  }
  // L'écoute d'abord (un échec la remplace par rien) : le message, qui ne se ferme pas au clic, n'est créé qu'ensuite.
  // `surProgres` (lot C4c-2) : l'appelant suit aussi les étapes (l'installation GOG n'est plus annulable une fois son
  // installeur lancé).
  const arreter = isTauri()
    ? await listen<ProgresMod>('mod-progres', (e) => {
        if (e.payload.suivi !== suivi) return;
        majProgres(t, etatProgres(e.payload, approx));
        surProgres?.(e.payload);
      }).catch(() => () => {})
    : () => {};
  t = toastProgres(message);
  if (depart && depart.total > 0) majProgres(t, etatProgres({ etape: depart.etape, total: depart.total, faits: Math.min(depart.faits ?? 0, depart.total), debit: 0 }, approx));
  try {
    return await travail(suivi);
  } finally {
    arreter();
    fermerToast(t);
  }
}
