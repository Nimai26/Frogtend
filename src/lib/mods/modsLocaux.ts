// 📦 Contrat 1.79 partie D (30/12) : les mods LOCAUX gardés par Firehouse — des fichiers qui ne viennent pas (ou plus)
// de Nexus Mods, d'abord le lot Kingdom Hearts de Seb. Ce module ne fait que dire (pur, testé) : la sorte d'un mod, ce
// qui l'empêche de se poser, sa taille, la ligne hors ligne, l'accord chiffré. L'identité d'un mod est son `mod_local`
// (16 hexadécimaux), jamais son nom : deux « MP Cost Reduction » restent deux lignes.
// Seule la sorte « archive » se pose aujourd'hui, et seulement par un plan prêt ; « patch_kh », « script_lua » et toute
// autre sorte attendent une version future de Frogtend (sans bouton, sans plan, sans téléchargement).
import { taille, type ModLocalPc, type PlanModPc } from '$lib/api';
import { dateCourte } from './modsNexus';

/** Le titre de la section, au bureau comme au canapé. */
export const TITRE_GARDES = '📦 Gardés par Firehouse';

/** Une sorte que Frogtend ne pose pas encore (`patch_kh`, `script_lua`, toute autre). */
export const LOCAL_PLUS_TARD = '🕓 Ce mod s’installera dans une prochaine version de Frogtend.';

/** Le fichier n'est pas encore prêt chez Firehouse (`en_preparation`, ou pas de fichier). */
export const LOCAL_EN_PREPARATION = '⏳ Firehouse prépare ce fichier, réessaie plus tard.';

/** Un fichier de Nexus remplace ce mod (proposé par un admin) : jamais remplacé tout seul. */
export const REMPLACE_TITRE = '✨ Une version plus récente existe sur Nexus Mods';
export const BOUTON_REMPLACER = '⬆ Prendre la nouvelle version';

/** Le bouton d'une archive posable. */
export const BOUTON_INSTALLER_LOCAL = '📦 Installer';

/** Le plan d'une archive en cours de lecture. */
export const PLAN_EN_LECTURE = '⏳ Frogtend demande à Firehouse comment poser ce mod…';

/** Ce qu'un mod local peut faire aujourd'hui : se poser (par un plan prêt), attendre une version future de Frogtend,
 * ou attendre Firehouse. */
export type EtatLocal = 'posable' | 'plus_tard' | 'preparation';

export function etatLocal(m: Pick<ModLocalPc, 'sorte' | 'etat' | 'fichier'>): EtatLocal {
  if (m.sorte !== 'archive') return 'plus_tard';
  if (m.etat !== 'pret' || !m.fichier) return 'preparation';
  return 'posable';
}

/** Ce qui empêche un mod de se poser, tel qu'il est dit (`null` : rien, une archive prête). */
export function motifLocal(m: Pick<ModLocalPc, 'sorte' | 'etat' | 'fichier'>): string | null {
  const e = etatLocal(m);
  return e === 'plus_tard' ? LOCAL_PLUS_TARD : e === 'preparation' ? LOCAL_EN_PREPARATION : null;
}

/** La sorte, en français simple. */
export function libelleSorte(sorte: string): string {
  switch (sorte) {
    case 'archive':
      return 'Archive';
    case 'patch_kh':
      return 'Patch Kingdom Hearts';
    case 'script_lua':
      return 'Script';
    case 'fichier':
      return 'Fichier';
    default:
      return 'Autre sorte de mod';
  }
}

/** La ligne discrète d'un mod : sa sorte, sa version, sa taille lisible (en Go au-delà de 1 Go). */
export function detailLocal(m: Pick<ModLocalPc, 'sorte' | 'version' | 'fichier'>): string {
  const morceaux = [libelleSorte(m.sorte)];
  if (m.version?.trim()) morceaux.push(`version ${m.version.trim()}`);
  if (m.fichier && m.fichier.taille_octets > 0) morceaux.push(taille(m.fichier.taille_octets));
  return morceaux.join(' · ');
}

/** Hors ligne : la dernière liste gardée, et rien ne s'installe depuis elle. */
export function ligneHorsLigneLocaux(ms: number): string {
  return `📴 Firehouse ne répond pas : voici la liste du ${dateCourte(ms)}. Pour installer un mod, attends qu’il réponde.`;
}

/** Ce que dit un plan de mod local qui n'est pas prêt (`null` : prêt). Un plan arrêté : le motif de Firehouse tel quel
 * (le cœur l'a choisi : aujourd'hui « Impossible de le dire avant d'avoir vu les fichiers du mod. »). */
export function messagePlanLocal(p: PlanModPc): string | null {
  switch (p.etat) {
    case 'pret':
      return null;
    case 'arret':
      return p.message;
    case 'a_choisir':
      return 'Ce mod demande des choix d’installation : Frogtend ne sait pas encore les faire pour un mod gardé par Firehouse. Rien n’est installé.';
    case 'choix_invalide':
      return `Ces choix ne vont pas ensemble : ${p.detail}.`;
    case 'plan_change':
      return 'Le mod a changé chez Firehouse : relis la page avant d’installer.';
  }
}

/** Ce qu'un plan prêt demande et que Frogtend ne pose pas encore pour un mod local (prérequis, outils) : `null` si rien. */
export function refusPlanPretLocal(p: PlanModPc): string | null {
  if (p.etat !== 'pret') return null;
  if (p.prerequis.length) return 'Ce mod demande d’autres mods avant lui : Frogtend ne sait pas encore les poser pour un mod gardé par Firehouse. Rien n’est installé.';
  if (p.outils?.length) return 'Ce mod demande un outil : Frogtend ne sait pas encore le poser pour un mod gardé par Firehouse. Rien n’est installé.';
  return null;
}

/** L'accord chiffré d'un mod local : ce qui sera téléchargé (taille lisible), ce qui est gardé de côté, le reste. */
export function texteAccordLocal(m: Pick<ModLocalPc, 'nom' | 'fichier'>, garde: string, antiTriche: string | null, gestes: string[]): string {
  const t = m.fichier && m.fichier.taille_octets > 0 ? taille(m.fichier.taille_octets) : 'taille inconnue';
  return [
    `Frogtend télécharge « ${m.nom} » depuis Firehouse (${t}), puis le pose dans le jeu.`,
    garde,
    antiTriche ?? '',
    gestes.length ? `Après la pose, à faire toi-même : ${gestes.join(' ; ')}` : '',
  ]
    .filter((x) => x.trim())
    .join('\n\n');
}
