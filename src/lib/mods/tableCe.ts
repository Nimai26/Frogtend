// Une table Cheat Engine de /triche, lue sous ses deux formes (contrat 13 : un lien ; contrat 1.68 : une table servie,
// `nom`, `source` objet, `cible.plage.texte`) : jamais « [object Object] », jamais un titre vide. Une table SERVIE
// (1.68, lot « tables Cheat Engine » étape 1, 09/12) se pose et s'ouvre : son état (posée, nouvelle révision, refus,
// avertissements, version de Cheat Engine) et la question d'une table à script se calculent ici, sans jargon.
import type { SecuriteTableCe, TableCeServie, TablePoseeCe } from '$lib/api';

export interface TableCeAffichee {
  titre: string;
  version: string;
  origine: string;
  page: string | null;
}

const ORIGINES: Record<string, string> = { fearless: 'FearLess Revolution', depot: 'Firehouse' };

function texte(v: unknown): string {
  return typeof v === 'string' ? v.trim() : '';
}

export function tableCeAffichee(t: TableCeServie): TableCeAffichee {
  const src = t.source;
  const objet = src && typeof src === 'object' ? src : null;
  const sorte = texte(objet?.sorte);
  const auteur = texte(objet?.auteur);
  const origine = objet ? [ORIGINES[sorte] ?? sorte, auteur].filter(Boolean).join(' · ') : texte(src);
  const page = texte(t.page) || texte(objet?.url_affichee);
  return {
    titre: texte(t.titre) || texte(t.nom) || 'Table Cheat Engine',
    version: texte(t.version_jeu) || texte(t.cible?.plage?.texte),
    origine,
    // Seule une page web s'ouvre (jamais un autre schéma).
    page: /^https:\/\//i.test(page) ? page : null,
  };
}

/** Une table servie (contrat 1.68) : tout ce qu'il faut pour la poser est là. */
export type TableServieComplete = TableCeServie & { cle: string; revision: number; nom_fichier: string; taille: number; sha256: string };

export function estTableServie(t: TableCeServie): t is TableServieComplete {
  return (
    typeof t.cle === 'string' &&
    t.cle.trim() !== '' &&
    typeof t.revision === 'number' &&
    t.revision > 0 &&
    typeof t.nom_fichier === 'string' &&
    t.nom_fichier !== '' &&
    typeof t.taille === 'number' &&
    t.taille > 0 &&
    typeof t.sha256 === 'string'
  );
}

/** La version de Cheat Engine `installee` est-elle au moins `min` ? Champ par champ, en nombres, les champs manquants
 * valant 0 (« 7.5 » = 7.5.0.0 ≤ 7.7.0.10621 ; contrat 1.68, précision c — le même calcul que le cœur,
 * `tables_ce::version_au_moins`). `null` : une des deux illisible. */
export function versionAuMoins(installee: string, min: string): boolean | null {
  const lire = (v: string) => {
    const l = v.trim().split('.').map((p) => (/^\d+$/.test(p.trim()) ? Number(p.trim()) : NaN));
    return l.some((n) => Number.isNaN(n)) ? null : l;
  };
  const a = lire(installee);
  const b = lire(min);
  if (!a || !b) return null;
  const n = Math.max(a.length, b.length);
  for (let i = 0; i < n; i++) {
    const x = a[i] ?? 0;
    const y = b[i] ?? 0;
    if (x !== y) return x > y;
  }
  return true;
}

/** Le texte d'un refus servi (`refus`) — le même que le cœur (`tables_ce::texte_refus`) ; un code inconnu n'est jamais
 * montré brut. (Firehouse 4.67.0 ne sert plus `anti_triche` : un avertissement à la place.) */
export function texteRefusTable(refus: string): string {
  return refus.trim() === 'anti_triche' ? 'Firehouse ne sert pas cette table : ce jeu a un anti-triche.' : 'Firehouse ne sert pas cette table.';
}

/** Le texte d'une entrée de table : sa traduction, sinon (`null`, vide) sa description telle quelle. */
export function texteEntree(e: { description: string; description_fr: string | null }): string {
  return e.description_fr?.trim() || e.description;
}

/** L'avertissement montré quand Firehouse ne sait pas pour quelle version de Cheat Engine la table est faite. */
export const VERSION_CE_INCONNUE = 'On ne sait pas pour quelle version de Cheat Engine cette table a été faite : elle peut ne pas s’ouvrir.';

/** Le Cheat Engine installé est trop ancien pour cette table. */
export const CE_TROP_ANCIEN = 'Cette table demande une version plus récente de Cheat Engine : installe d’abord la mise à jour des outils.';

/** Une table posée qui a changé sur le disque depuis sa pose. */
export const TABLE_ABIMEE = 'Cette table a changé sur le disque depuis que Frogtend l’a posée : pose-la de nouveau.';

/** Ce que l'écran 🎯 Triches et mods montre d'une table servie. */
export interface EtatTableCe {
  /** Posée à la version servie (intacte ou non : voir `abimee`). */
  posee: TablePoseeCe | null;
  /** La posée à la version servie a changé sur le disque : « ⬇ Poser de nouveau ». */
  abimee: boolean;
  /** La plus récente version PLUS ANCIENNE posée et intacte (jamais effacée ; elle s'ouvre). */
  ancienne: TablePoseeCe | null;
  /** Une version plus ancienne est posée, pas celle servie : « une version plus récente de la table est prête ». */
  nouvelleRevision: boolean;
  /** Le refus servi, en texte (ni pose ni ouverture). */
  refus: string | null;
  /** Les avertissements à dire (textes servis, puis les nôtres). */
  avertissements: string[];
  /** Le Cheat Engine installé est trop ancien (connu seulement si sa version et `ce_min` le sont). */
  ceTropAncien: boolean;
  /** La table peut lancer un script à l'ouverture (question avant). Sans relecture servie : oui, par prudence. */
  script: boolean;
  /** Une table d'un jeu d'émulateur (pas encore posée par Frogtend). */
  emule: boolean;
}

/** Le Cheat Engine installé (`versionCe`) est-il trop ancien pour `ceMin` ? (L'une des deux inconnue : non.) */
export function ceTropAncienPour(ceMin: string | null | undefined, versionCe: string | null): boolean {
  const m = ceMin?.trim();
  return !!m && !!versionCe && versionAuMoins(versionCe, m) === false;
}

/** Une sécurité servie dit-elle « pas de script » sans doute possible ? */
function sansScript(s: SecuriteTableCe | null | undefined): boolean {
  return !!s && s.lua === false && s.lua_global === false;
}

/** L'état d'une table servie d'après les tables posées pour ce jeu et la version de Cheat Engine installée. */
export function etatTableCe(t: TableServieComplete, posees: TablePoseeCe[], versionCe: string | null): EtatTableCe {
  const miennes = posees.filter((p) => p.cle === t.cle);
  const posee = miennes.find((p) => p.revision === t.revision) ?? null;
  const ancienne = miennes.filter((p) => p.revision < t.revision && p.intacte).sort((a, b) => b.revision - a.revision)[0] ?? null;
  const refus = typeof t.refus === 'string' && t.refus.trim() ? texteRefusTable(t.refus) : null;
  const servis = (t.avertissements ?? []).filter((a) => a && typeof a.texte === 'string' && a.texte.trim());
  const avertissements = servis.map((a) => a.texte.trim());
  const ceMin = t.securite?.ce_min?.trim() || null;
  if (!ceMin && !servis.some((a) => a.sorte === 'version')) avertissements.push(VERSION_CE_INCONNUE);
  const ceTropAncien = ceTropAncienPour(ceMin, versionCe);
  if (ceTropAncien) avertissements.push(CE_TROP_ANCIEN);
  if (posee && !posee.intacte) avertissements.push(TABLE_ABIMEE);
  return {
    posee,
    abimee: !!posee && !posee.intacte,
    ancienne,
    nouvelleRevision: !posee && !!ancienne,
    refus,
    avertissements,
    ceTropAncien,
    script: !sansScript(t.securite) || !!posee?.script,
    emule: !!t.cible?.emule,
  };
}

/** Les tables posées dont la clé n'est pas (ou plus) servie — ou toutes quand la liste de Firehouse n'a pas pu être
 * lue (hors ligne) : la plus récente version intacte de chaque clé, qui s'ouvre quand même. */
export function poseesSansService(posees: TablePoseeCe[], servies: TableCeServie[] | null): TablePoseeCe[] {
  const cles = new Set((servies ?? []).filter(estTableServie).map((t) => t.cle));
  const parCle = new Map<string, TablePoseeCe>();
  for (const p of posees) {
    if (!p.intacte || cles.has(p.cle)) continue;
    const d = parCle.get(p.cle);
    if (!d || p.revision > d.revision) parCle.set(p.cle, p);
  }
  return [...parCle.values()].sort((a, b) => a.cle.localeCompare(b.cle));
}

/** Ce que peut faire un script, en mots simples (`appels_sensibles`, liste fermée ; un mot inconnu est tu). */
const APPELS: Record<string, string> = {
  executer_programme: 'lancer un programme',
  fichiers: 'écrire ou effacer des fichiers',
  reseau: 'aller sur Internet',
  charger_code: 'charger d’autres morceaux de programme',
  dll: 'ajouter du code dans le jeu',
};

export function appelsEnMots(appels: string[] | null | undefined): string[] {
  return [...new Set((appels ?? []).map((a) => APPELS[a]).filter((m): m is string => !!m))];
}

const DEBUT_SCRIPT = 'Cette table contient un script : un petit programme qui se lance avec elle.';
/** Un script dont Firehouse n'a rien dit (relecture absente, ou trouvé dans le fichier par Frogtend). */
export const SCRIPT_INCONNU = `${DEBUT_SCRIPT} Firehouse n’a pas dit ce qu’il fait : ouvre-la seulement si tu as confiance.`;

/** La question à poser avant d'ouvrir une table à script (en français, sans jargon), d'après la relecture servie ;
 * `null` : la relecture dit « pas de script » (le fichier posé peut quand même en avoir un : `SCRIPT_INCONNU`). */
export function questionScript(securite: SecuriteTableCe | null | undefined): string | null {
  if (sansScript(securite)) return null;
  if (!securite) return SCRIPT_INCONNU;
  if (securite.verdict === 'relue_admin') {
    const mots = appelsEnMots(securite.appels_sensibles);
    const peut = mots.length ? mots.join(', ') : 'faire plus qu’une triche ordinaire';
    return `${DEBUT_SCRIPT} Il peut ${peut} ; un administrateur l’a relu et accepté.`;
  }
  if (securite.verdict === 'sure') return `${DEBUT_SCRIPT} Firehouse l’a relu : rien de risqué.`;
  return SCRIPT_INCONNU;
}
