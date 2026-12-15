// Contrat 1.69 : les fiches des jeux PC de boutique (`origine`, `boutiques`, `possesseurs`). Fonctions pures, testées.
// Une fiche `boutique` est possédée dans une boutique (Epic, Steam, GOG…) et n'a AUCUNE version chez Firehouse :
// rien à mettre dans la ludothèque ni à télécharger ; elle reste demandable (« 📨 Demander une copie à Firehouse »).
import type { LigneBoutique, Possesseur } from '$lib/api';
import { nomPlateforme } from '$lib/boutiques/galaxy.svelte';

/** Une fiche `boutique` : seul `origine` le dit, JAMAIS `versions: 0` (un jeu en attente a aussi 0 version). */
export function estFicheBoutique(f: { origine?: string | null } | null | undefined): boolean {
  return f?.origine === 'boutique';
}

/** Le nom lisible d'une boutique (`epic` → « Epic Games »). */
export function nomBoutique(source: string | null | undefined): string {
  return nomPlateforme((source ?? '').toLowerCase());
}

/** « 🛒 Dans ta bibliothèque Epic Games » (plusieurs : « Epic Games et Steam ») ; vide si le profil ne possède pas le
 * jeu (`boutiques` vide ou absent). Chaque boutique une seule fois. */
export function libelleDansTaBibliotheque(boutiques: LigneBoutique[] | null | undefined): string {
  const noms = [...new Set((boutiques ?? []).map((b) => nomBoutique(b.source)))];
  if (noms.length === 0) return '';
  const liste = noms.length === 1 ? noms[0] : `${noms.slice(0, -1).join(', ')} et ${noms[noms.length - 1]}`;
  return `🛒 Dans ta bibliothèque ${liste}`;
}

/** Le texte du bouton de demande d'une copie (contrat 1.69 § 3). */
export const DEMANDER_UNE_COPIE = '📨 Demander une copie à Firehouse';

/** Ce que montre une fiche `boutique` à la place de « ➕ Mettre dans ma ludothèque » : le jeu est dans une boutique
 * du profil, ou une copie peut être demandée (seulement si la fiche a un `launchbox_id` : `POST /demandes` en a besoin),
 * sinon rien. */
export function actionFicheBoutique(f: {
  boutiques?: LigneBoutique[] | null;
  launchbox_id?: number | null;
}): { sorte: 'possede'; texte: string } | { sorte: 'demander'; texte: string; launchbox_id: number } | { sorte: 'rien' } {
  const possede = libelleDansTaBibliotheque(f.boutiques);
  if (possede) return { sorte: 'possede', texte: possede };
  if (typeof f.launchbox_id === 'number' && f.launchbox_id > 0) return { sorte: 'demander', texte: DEMANDER_UNE_COPIE, launchbox_id: f.launchbox_id };
  return { sorte: 'rien' };
}

/** « toi (Epic Games) · sebastien (Steam) · aussi chez quelqu’un d’autre (GOG) ». Les règles du contrat 1.69 § 4 :
 * un admin lit les noms ; un autre grade lit ses lignes (`moi: true`) et, pour les autres, seulement la boutique (une
 * ligne PAR BOUTIQUE, sans nom : le nombre de personnes n'est donc pas connu). `moi` : le nom du compte du profil, pour
 * dire « toi » aussi dans la forme admin (qui ne porte pas `moi`). Rien n'est journalisé ici. */
export function libellePossesseurs(possesseurs: Possesseur[] | null | undefined, moi?: string | null): string {
  const parNom = new Map<string, Set<string>>();
  const anonymes = new Set<string>();
  const ajouter = (cle: string, b: string) => {
    if (!parNom.has(cle)) parNom.set(cle, new Set());
    parNom.get(cle)!.add(b);
  };
  for (const p of possesseurs ?? []) {
    const b = nomBoutique(p.boutique);
    const nom = (p.username ?? '').trim();
    if (p.moi || (moi && nom && nom === moi)) ajouter('toi', b);
    else if (nom) ajouter(nom, b);
    else anonymes.add(b);
  }
  const morceaux: string[] = [];
  // « toi » d'abord, puis les noms (admin) dans l'ordre reçu.
  const cles = [...parNom.keys()].sort((a, b) => (a === 'toi' ? -1 : b === 'toi' ? 1 : 0));
  for (const c of cles) morceaux.push(`${c} (${[...parNom.get(c)!].join(', ')})`);
  if (anonymes.size) morceaux.push(`aussi chez quelqu’un d’autre (${[...anonymes].join(', ')})`);
  return morceaux.join(' · ');
}
