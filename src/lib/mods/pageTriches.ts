// 🎯 La page « Triches et mods » d'un jeu : son adresse (bureau ou canapé — Seb 09/12 : au canapé dès l'étape 1 des
// tables Cheat Engine) et le retour du focus sur le bouton qui l'a ouverte (modèle `contenus/pageMods.ts` : gardé dans
// le module, consommé une seule fois).

/** `/triches?jeu=…` au bureau, `/taodbox/triches?jeu=…` au canapé (le mode Taodbox reste actif). */
export function adressePageTriches(id: number, canape: boolean): string {
  return `${canape ? '/taodbox' : ''}/triches?jeu=${id}`;
}

/** Le panneau de la ludothèque montre-t-il « 🎯 Triches et mods » pendant la partie (« ⚙ Gérer le jeu » y est grisé) ?
 * Seulement pour le jeu EN COURS, installé sur ce PC, et pas importé par une autre personne (Seb 12/12). Pur. */
export function trichesPendantLaPartie(enJeuIci: boolean, surPc: { installation?: unknown; d_un_autre?: boolean | null } | null | undefined): boolean {
  return enJeuIci && !!surPc?.installation && !surPc.d_un_autre;
}

let retour: number | null = null;

/** Retenu avant d'ouvrir la page : au retour, le bouton « 🎯 Triches » de CE jeu reprend le focus. */
export function retenirRetourTriches(id: number) {
  retour = id;
}

/** Rendu une seule fois : `true` si le retour vise ce jeu. */
export function reprendreRetourTriches(id: number): boolean {
  const r = retour;
  retour = null;
  return r === id;
}

/** Ce que la manette sait atteindre (le même choix que `taodbox/manette.svelte.ts`). */
const FOCALISABLES = 'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

/** Où rendre le focus après une action sur la ligne `ligne` (la pose d'une table…) : son premier bouton, sinon le
 * premier élément atteignable APRÈS elle dans `page`, sinon « ← Retour » (`.retour`), sinon le dernier atteignable.
 * Jamais la ligne elle-même : la manette ne la verrait pas, et la croix suivante repartirait du haut. */
export function focusApresAction(ligne: Element | null, page: ParentNode | null): HTMLElement | null {
  if (!page) return null;
  const dans = ligne?.querySelector<HTMLElement>(FOCALISABLES);
  if (dans) return dans;
  const tous = [...page.querySelectorAll<HTMLElement>(FOCALISABLES)];
  const apres = ligne ? tous.find((e) => !!(ligne.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING)) : undefined;
  return apres ?? page.querySelector<HTMLElement>('.retour') ?? tous[tous.length - 1] ?? null;
}
