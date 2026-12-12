// Le menu en jeu (✅ Seb 12/12) : le stick droit y est lu par le CŒUR (la Gamepad API n'y répond pas), qui envoie
// `menu-defiler` avec la vitesse en centièmes (positive vers le bas, courbe déjà appliquée), seulement quand elle
// change, et 0 au relâchement. La page défile dans sa propre boucle d'images tant que le stick est poussé ET que le
// menu est montré (jamais de boucle dans une fenêtre cachée).

export interface DefilementRecu {
  /** Une vitesse reçue du cœur, en centièmes (−100…100) ; 0 arrête. */
  recevoir(centiemes: number): void;
  /** La vitesse en cours (−1…1). */
  readonly vitesse: number;
  /** La boucle d'images tourne-t-elle ? */
  readonly tourne: boolean;
}

/** `defiler(vitesse, dtMs)` : celui du module de la manette ; `montre()` : le menu est-il montré ? */
export function defilementRecu(defiler: (vitesse: number, dtMs: number) => void, montre: () => boolean): DefilementRecu {
  let vitesse = 0;
  let boucle: number | null = null;
  let derniere = 0;
  const peutTourner = () => montre() && document.visibilityState !== 'hidden';

  function trame(t: number) {
    boucle = null;
    if (!vitesse || !peutTourner()) return;
    defiler(vitesse, t - derniere);
    derniere = t;
    boucle = requestAnimationFrame(trame);
  }

  return {
    recevoir(centiemes: number) {
      vitesse = Number.isFinite(centiemes) ? Math.max(-1, Math.min(1, centiemes / 100)) : 0;
      if (!vitesse) {
        if (boucle !== null) cancelAnimationFrame(boucle);
        boucle = null;
        defiler(0, 0);
      } else if (boucle === null && peutTourner()) {
        derniere = performance.now();
        boucle = requestAnimationFrame(trame);
      }
    },
    get vitesse() {
      return vitesse;
    },
    get tourne() {
      return boucle !== null;
    },
  };
}
