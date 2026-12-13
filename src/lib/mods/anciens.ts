// 🔎 M2b (03/12) : les ANCIENS mods d'un jeu PC, reconnus par les archives qu'un ancien gestionnaire (Vortex) a laissées
// dans le dossier réglé (`pc.json` ▸ `dossierAnciensMods`). Lecture seule : rien n'est téléchargé, rien n'est écrit
// dans le jeu ni dans ce dossier ; seuls les md5 partent chez Firehouse (relais Nexus, contrat 1.54). Valable pour
// N'IMPORTE QUEL jeu PC. Fonctions pures : les textes de l'accord, du bilan et des lignes ; jamais un chemin, un nom
// de fichier ni un md5 à l'écran.
import { taille, type ArchiveAncienne, type CandidatNexus, type ModVortex, type PrevisionAnciens, type ReconnaissanceAnciens } from '$lib/api';
import type { OptionChoix } from '$lib/dialogues/fenetres.svelte';
import { dureeEstimee } from '$lib/decompression/decompression';

const fr = (n: number) => n.toLocaleString('fr-FR');
const pluriel = (n: number, un: string, plusieurs: string) => `${fr(n)} ${n > 1 ? plusieurs : un}`;

/** Le numéro Nexus d'un mod rangé de Vortex, lu dans le nom de son dossier, EXACTEMENT comme le cœur
 * (`mods_vortex::nom_du_mod`) : l'horodatage final (9 chiffres ou plus) retiré, puis le premier « -<chiffres> » suivi
 * d'un « - » ou de la fin (« ArchiveXL-4198-1-21-1-1737797101 » → 4198). */
export function idNexusDeSource(source: string): number | null {
  let reste = source;
  const i = reste.lastIndexOf('-');
  if (i >= 0 && /^\d{9,}$/.test(reste.slice(i + 1))) reste = reste.slice(0, i);
  for (let k = 1; k < reste.length; k++) {
    if (reste[k] !== '-') continue;
    const m = /^(\d+)(?:-|$)/.exec(reste.slice(k + 1));
    if (m) return Number(m[1]);
  }
  return null;
}

/** Le nom d'une archive sans son extension, en minuscules (« ArchiveXL-4198-1-21-1-1737797101.zip » →
 * « archivexl-4198-1-21-1-1737797101 ») : Vortex nomme le dossier d'un mod comme son archive. */
const sansExtension = (nom: string) => nom.replace(/\.(zip|7z|rar)$/i, '').toLowerCase();

/** Les anciens mods de Vortex (rangés ou remis), indexés UNE fois : par nom exact de dossier, et par numéro Nexus. */
export interface IndexRanges {
  parNom: Map<string, ModVortex>;
  parId: Map<number, ModVortex>;
}

export function indexRanges(mods: ModVortex[]): IndexRanges {
  const parNom = new Map<string, ModVortex>();
  const parId = new Map<number, ModVortex>();
  for (const m of mods) {
    const n = m.source.toLowerCase();
    if (!parNom.has(n)) parNom.set(n, m);
    const id = idNexusDeSource(m.source);
    if (id !== null && !parId.has(id)) parId.set(id, m);
  }
  return { parNom, parId };
}

/** L'ancien mod du jeu qui correspond à une archive : d'abord par le NOM EXACT (la même archive) ; sinon, une archive
 * reconnue, par le numéro Nexus (le même mod, un autre fichier). */
export interface LienArchive {
  mod: ModVortex;
  exact: boolean;
}

export function lienArchive(a: ArchiveAncienne, index: IndexRanges): LienArchive | null {
  const exact = index.parNom.get(sansExtension(a.nom));
  if (exact) return { mod: exact, exact: true };
  if (a.etat !== 'reconnu' || a.mod_id === null) return null;
  const m = index.parId.get(a.mod_id);
  return m ? { mod: m, exact: false } : null;
}

/** Le nom d'une archive à l'écran : celui du mod sur Nexus quand il est reconnu, sinon un nom lisible tiré du fichier. */
export function nomArchive(a: ArchiveAncienne): string {
  return (a.etat === 'reconnu' && a.nom_mod?.trim()) || a.nom_lisible.trim() || 'Archive sans nom';
}

/** Ce que dit la ligne d'une archive. `lien` : l'ancien mod du jeu qui lui correspond. */
export function detailArchive(a: ArchiveAncienne, lien: LienArchive | null = null): string {
  const suite = !lien ? '' : lien.exact ? ` · c’est l’ancien mod « ${lien.mod.nom} » du jeu` : ` · même mod sur Nexus que l’ancien mod « ${lien.mod.nom} » du jeu, autre fichier`;
  if (a.etat === 'reconnu') {
    // MS1 : jamais le numéro du mod à l'écran.
    const nom = a.nom_mod?.trim() || 'un mod dont le nom n’est pas connu';
    const version = a.version ? `, version ${a.version}` : '';
    const derniere = a.version_mod && a.version_mod !== a.version ? ` (dernière version sur Nexus : ${a.version_mod})` : '';
    return `🔎 Reconnu sur Nexus : ${nom}${version}${derniere}${suite}`;
  }
  if (a.etat === 'non_reconnu') return `❔ Non reconnu sur Nexus Mods${suite}`;
  if (a.etat === 'ambigu') return `❔ Plusieurs mods de Nexus ont exactement ce fichier : impossible de savoir lequel${suite}`;
  if (a.etat === 'illisible') return `⚠ Cette archive n’a pas pu être lue sur ce PC${suite}`;
  if (a.etat === 'en_ligne') return `☁ Synchronisée par OneDrive : Frogtend ne la lit pas (rien n’est téléchargé)${suite}`;
  return `⏳ Pas encore vérifié sur Nexus Mods${suite}`;
}

/** Les nombres d'une reconnaissance, par état. */
export function comptesAnciens(r: ReconnaissanceAnciens | null) {
  const n = { total: 0, reconnu: 0, non_reconnu: 0, ambigu: 0, pas_verifie: 0, illisible: 0, en_ligne: 0 };
  for (const a of r?.archives ?? []) {
    n.total++;
    if (a.etat in n) n[a.etat]++;
  }
  return n;
}

/** Le résumé d'une reconnaissance : « 245 anciennes archives : 230 reconnues sur Nexus, 12 non reconnues ». */
export function resumeAnciens(r: ReconnaissanceAnciens | null): string {
  const n = comptesAnciens(r);
  if (!n.total) return '';
  const morceaux = [`${pluriel(n.reconnu, 'reconnue', 'reconnues')} sur Nexus`];
  if (n.non_reconnu) morceaux.push(pluriel(n.non_reconnu, 'non reconnue', 'non reconnues'));
  if (n.ambigu) morceaux.push(`${fr(n.ambigu)} avec plusieurs mods possibles`);
  if (n.pas_verifie) morceaux.push(`${fr(n.pas_verifie)} pas encore vérifiée${n.pas_verifie > 1 ? 's' : ''}`);
  if (n.en_ligne) morceaux.push(`${fr(n.en_ligne)} synchronisée${n.en_ligne > 1 ? 's' : ''} par OneDrive`);
  if (n.illisible) morceaux.push(`${fr(n.illisible)} illisible${n.illisible > 1 ? 's' : ''}`);
  return `${pluriel(n.total, 'ancienne archive', 'anciennes archives')} : ${morceaux.join(', ')}`;
}

/** « le 03/12 » : la date (heure de ce PC) d'un moment noté en secondes depuis 1970. */
export function dateCourte(secondes: string | number): string {
  const d = new Date(Number(secondes) * 1000);
  if (Number.isNaN(d.getTime())) return '';
  return `le ${String(d.getDate()).padStart(2, '0')}/${String(d.getMonth() + 1).padStart(2, '0')}`;
}

/** Pourquoi la dernière reconnaissance n'est pas allée au bout, DATÉ (une heure de reprise dite il y a longtemps ne
 * trompe personne) ; `null` : elle est allée au bout. */
export function motifIncomplet(r: ReconnaissanceAnciens | null): string | null {
  if (!r?.incomplet) return null;
  const quand = dateCourte(r.lu_le);
  return quand ? `${quand} : ${r.incomplet}` : r.incomplet;
}

/** Le bilan dit à la fin d'une reconnaissance (et ce qui l'a arrêtée, en clair). */
export function bilanAnciens(r: ReconnaissanceAnciens): string {
  const fin = r.incomplet ? ` ⚠ Pas allé au bout : ${r.incomplet}` : '';
  return `🔎 ${resumeAnciens(r) || 'Aucune ancienne archive'}.${fin}`;
}

/** Le texte de l'accord, chiffré : combien d'archives, combien de Go lus, combien de questions au plus, et ce qui part
 * (les empreintes seules). */
export function texteAccordAnciens(p: PrevisionAnciens): string {
  const lignes = [
    `Frogtend va lire ${pluriel(p.archives, 'archive', 'archives')} (${taille(p.octets)}) dans ton dossier des anciens téléchargements de mods, pour calculer l’empreinte de chacune (une signature du fichier, qui ne dit rien de son contenu).`,
  ];
  if (p.octets_a_lire < p.octets)
    lignes.push(p.octets_a_lire > 0 ? `Seuls ${taille(p.octets_a_lire)} sont à lire (le reste l’a déjà été, ou n’est pas sur ce PC) : ${dureeEstimee(p.octets_a_lire)}.` : 'Rien à relire sur le disque : les empreintes sont déjà connues.');
  else lignes.push(`Lecture : ${dureeEstimee(p.octets_a_lire)}.`);
  if (p.en_ligne > 0)
    lignes.push(`${pluriel(p.en_ligne, 'archive est synchronisée', 'archives sont synchronisées')} par OneDrive : ${p.en_ligne > 1 ? 'elles ne seront pas lues' : 'elle ne sera pas lue'} (rien n’est téléchargé).`);
  if (p.rar_7z > 0) lignes.push(`${pluriel(p.rar_7z, 'est un .rar ou un .7z', 'sont des .rar ou des .7z')} : reconnu${p.rar_7z > 1 ? 's' : ''} de la même façon, sans être ouvert${p.rar_7z > 1 ? 's' : ''}.`);
  lignes.push(
    `Seules ces empreintes partent chez Firehouse, qui les montre à Nexus Mods${p.nom_jeu ? ` (${p.nom_jeu})` : ''} : aucun nom de fichier, aucun chemin de ce PC. Au plus ${pluriel(p.questions_max, 'question', 'questions')} à Nexus Mods.`,
    'Rien n’est téléchargé, rien n’est écrit dans le jeu ni dans ce dossier. Tu peux arrêter à tout moment.',
  );
  const q = quotaInsuffisant(p);
  if (q) lignes.push(q);
  return lignes.join('\n');
}

/** Le quota restant chez Firehouse ne couvre pas toutes les questions : dit clairement (ce qui est lu est gardé), sinon
 * `null`. */
export function quotaInsuffisant(p: PrevisionAnciens): string | null {
  if (p.quota_restant === null || p.quota_restant === undefined || p.quota_restant >= p.questions_max) return null;
  const quand = p.reprise ? ` : réessaie ${p.reprise}` : '';
  return `⚠ Le quota de questions de Nexus Mods ne suffit pas pour l’instant (${pluriel(p.quota_restant, 'question restante', 'questions restantes')} pour au plus ${fr(p.questions_max)})${quand}. Frogtend s’arrêtera avant de le dépasser, en gardant ce qui est su.`;
}

/** Les jeux de Nexus proposés à la personne : son nom d'abord (jamais un nom technique en tête), puis ce que Frogtend a
 * trouvé sur ce PC pour lui ; ceux qui ont des archives en tête (le cœur les range déjà ainsi). */
export function optionsCandidats(candidats: CandidatNexus[]): OptionChoix<CandidatNexus>[] {
  return [...candidats]
    .sort((a, b) => Number(b.archives !== null) - Number(a.archives !== null))
    .map((c) => ({
      valeur: c,
      libelle: c.nom.trim() || c.domaine,
      detail: c.archives !== null ? `📁 ${pluriel(c.archives, 'ancienne archive trouvée', 'anciennes archives trouvées')}` : 'Aucun ancien téléchargement trouvé pour lui',
    }));
}

/** Pourquoi la reconnaissance ne peut pas se faire (dit dans une fenêtre), selon la prévision ; `null` : elle peut
 * (un sous-dossier à choisir n'empêche rien : la personne le choisit). */
export function empechementAnciens(p: PrevisionAnciens): { titre: string; message: string } | null {
  if (p.etat === 'sans_reglage')
    return { titre: '📁 Dossier pas choisi', message: 'Choisis d’abord le dossier des anciens téléchargements de mods (⚙ Réglages ▸ Emplacements).' };
  if (p.etat === 'inconnu')
    return { titre: '🔎 Jeu introuvable sur Nexus Mods', message: 'Firehouse ne trouve pas ce jeu sur Nexus Mods : ses anciens mods ne peuvent pas être reconnus pour l’instant.' };
  if (p.etat === 'sans_dossier' && !p.sous_dossiers.length)
    return { titre: '📁 Aucun ancien téléchargement pour ce jeu', message: 'Le dossier des anciens téléchargements de mods ne contient aucun dossier de jeu.' };
  if (p.etat === 'vide') return { titre: '📁 Aucune archive', message: 'Le dossier de ce jeu ne contient aucune archive de mod (.zip, .7z, .rar).' };
  return null;
}

/** Les sous-dossiers proposés quand aucun ne porte le nom du jeu sur Nexus : leur nom et leur nombre d'archives. */
export function optionsSousDossiers(p: PrevisionAnciens): OptionChoix<string>[] {
  return p.sous_dossiers.map((s) => ({ valeur: s.nom, libelle: `📁 ${s.nom}`, detail: s.archives ? pluriel(s.archives, 'archive', 'archives') : 'aucune archive' }));
}
