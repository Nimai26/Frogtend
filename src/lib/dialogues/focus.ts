// Retenir le focus dans une fenêtre et le rendre à l'élément d'origine en la fermant (charte § 4 :
// « à faire mieux que Firehouse », indispensable à la manette).

const FOCALISABLES =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export function focalisables(conteneur: HTMLElement): HTMLElement[] {
  return Array.from(conteneur.querySelectorAll<HTMLElement>(FOCALISABLES));
}

/** L'élément marqué `data-premier` (« Annuler » d'une action dangereuse : deux appuis sur A ne doivent pas quitter un
 * jeu par erreur), sinon le premier champ de saisie, sinon le bouton de validation, sinon le premier focalisable. */
export function premierFocus(conteneur: HTMLElement): HTMLElement | null {
  return (
    conteneur.querySelector<HTMLElement>('[data-premier]') ??
    conteneur.querySelector<HTMLElement>('input:not([disabled]), textarea:not([disabled]), select:not([disabled])') ??
    conteneur.querySelector<HTMLElement>('[data-valider]') ??
    focalisables(conteneur)[0] ??
    null
  );
}

/** Action Svelte : `use:retenirFocus`, ou `use:retenirFocus={{ marquer }}` pour une fenêtre maison pilotée à la
 * manette : la marque de la sélection (`data-choisi`) est posée sur l'élément de départ et suit le focus, car une
 * fenêtre sans le premier plan de Windows (le menu en jeu) ne dessine ni `:focus` ni `:focus-visible` (essai de Seb,
 * 12/12 : rien ne se voyait dans « ⏹ Quitter le jeu ? »). En fermant, la marque revient là où elle était. */
export function retenirFocus(noeud: HTMLElement, options: { marquer?: (e: HTMLElement) => void } = {}) {
  const origine = document.activeElement as HTMLElement | null;
  const marquer = options.marquer;
  const marqueAvant = document.querySelector<HTMLElement>('[data-choisi]');
  const cible = premierFocus(noeud);
  if (cible) {
    // Contour visible même après un clic (sinon la manette semble ne rien faire dans la fenêtre).
    cible.focus({ focusVisible: true } as FocusOptions);
    if (cible instanceof HTMLInputElement || cible instanceof HTMLTextAreaElement) cible.select();
    marquer?.(cible);
  }

  // La marque suit le focus (Tab, clic, champ de saisie) : jamais deux sélections visibles.
  function surFocus(e: FocusEvent) {
    if (marquer && e.target instanceof HTMLElement && noeud.contains(e.target)) marquer(e.target);
  }

  function surTouche(e: KeyboardEvent) {
    if (e.key !== 'Tab') return;
    const liste = focalisables(noeud);
    if (liste.length === 0) {
      e.preventDefault();
      return;
    }
    const premier = liste[0];
    const dernier = liste[liste.length - 1];
    if (e.shiftKey && document.activeElement === premier) {
      e.preventDefault();
      dernier.focus();
    } else if (!e.shiftKey && document.activeElement === dernier) {
      e.preventDefault();
      premier.focus();
    }
  }

  noeud.addEventListener('keydown', surTouche);
  noeud.addEventListener('focusin', surFocus);
  return {
    destroy() {
      noeud.removeEventListener('keydown', surTouche);
      noeud.removeEventListener('focusin', surFocus);
      if (origine && origine.isConnected) origine.focus();
      // La marque revient avec le focus (l'élément d'origine, là où il retourne ; sinon la marque d'avant) : jamais le
      // focus et la marque sur deux éléments différents ; rien si la page en a déjà choisi un autre.
      const retour = origine && origine.isConnected && origine !== document.body && origine !== document.documentElement ? origine : marqueAvant;
      if (marquer && retour?.isConnected) {
        const ailleurs = [...document.querySelectorAll('[data-choisi]')].some((x) => !noeud.contains(x));
        if (!ailleurs) marquer(retour);
      }
    },
  };
}
