// 🧩 M2c (04/12) : « Tous les mods » d'un jeu PC, servis par Firehouse (contrat 1.62) — pour N'IMPORTE QUEL jeu PC.
// Fonctions pures : les onglets du serveur, les libellés de compatibilité et de la fiche, la ligne d'un mod, la mise à
// jour des verdicts sans bouger l'ordre, l'accord chiffré. Pour des gens qui veulent juste jouer : jamais un nom de
// fichier technique, jamais un chemin ; un verdict « en cours » n'est JAMAIS montré comme bon.
import { taille, type CompatibiliteModPc, type DemandeModsPc, type FicheModPc, type ListeModsPc, type ModInstalle, type ModPcNexus, type PreparationModPc } from '$lib/api';
import type { ChoixListe } from '$lib/contenus/sourceMods';

/** Les onglets du serveur, dans l'ordre de l'écran (LB / RB au canapé). */
export const ONGLETS_NEXUS: ChoixListe[] = [
  { cle: 'recommandes', libelle: '⭐ Recommandés' },
  { cle: 'essentiels', libelle: '🔧 Essentiels' },
  { cle: 'tous', libelle: '📚 Tous' },
];

/** Les tris de la liste de tous les mods (contrat 1.62 § 2 bis). */
export const TRIS_NEXUS: ChoixListe[] = [
  { cle: 'endorsements', libelle: 'Les plus appréciés' },
  { cle: 'downloads', libelle: 'Les plus téléchargés' },
  { cle: 'maj', libelle: 'Les plus récents' },
];

/** Au plus ce nombre de lignes chargées (au-delà : « Affine la recherche »). */
export const PLAFOND_NEXUS = 500;

/** Une page : 50 au bureau, 25 au canapé. */
export function paquetNexus(canape: boolean): number {
  return canape ? 25 : 50;
}

/** Relire une page qui avait des vérifications en cours : jamais avant 30 s (contrat), avec une marge. */
export const RELECTURE_VERDICTS_MS = 31_000;

/** Ce qu'on dit d'un verdict de compatibilité (`null` : rien à dire — une liste de recommandés sans verdict). */
export function libelleCompat(c: CompatibiliteModPc | null | undefined): string | null {
  if (!c) return null;
  if (c.en_cours) return '⏳ Vérification en cours…';
  if (c.compatible === true) return '✅ Marche avec ta version';
  if (c.compatible === false) return c.certitude === 'haute' ? '⛔ Ne marche pas avec ta version' : '⚠ Sans doute pas avec ta version';
  return '❔ Compatibilité inconnue';
}

/** Le verdict est-il un refus certain (`false` de certitude haute) ? La ligne se montre éteinte. */
export function incompatibleCertain(c: CompatibiliteModPc | null | undefined): boolean {
  return !!c && !c.en_cours && c.compatible === false && c.certitude === 'haute';
}

/** « 1 234 » à la française. */
function nombre(n: number): string {
  return n.toLocaleString('fr-FR');
}

/** Les mentions d'un mod, dans l'ordre de l'écran (sans la compatibilité, dite à part). */
export function mentionsNexus(m: ModPcNexus): string[] {
  const l: string[] = [];
  const f = m.fiche_fr;
  if (!f) l.push('Pas encore de fiche en français');
  else if (f.relecture === 'a_confirmer') l.push('🤖 Fiche préparée par l’IA, pas encore relue');
  if (f?.type === 'technique' || m.essentiel) l.push('🔧 Outil dont d’autres mods ont besoin');
  if (typeof m.endorsements === 'number') l.push(`👍 ${nombre(m.endorsements)} recommandation${m.endorsements > 1 ? 's' : ''}`);
  if (typeof m.telechargements === 'number') l.push(`⬇ ${nombre(m.telechargements)} téléchargement${m.telechargements > 1 ? 's' : ''}`);
  return l;
}

/** Le texte d'une fiche, en blocs (description, ce que ça change, prérequis), sans rien de technique. */
export function blocsFiche(f: FicheModPc | null | undefined): { titre: string; texte: string }[] {
  if (!f) return [];
  const l: { titre: string; texte: string }[] = [];
  if (f.description?.trim()) l.push({ titre: 'Ce qu’il fait', texte: f.description.trim() });
  if (f.ce_que_ca_change?.trim()) l.push({ titre: 'Ce que ça change en jouant', texte: f.ce_que_ca_change.trim() });
  const noms = [...(f.prerequis?.nexus ?? []).map((p) => p.nom), ...(f.prerequis?.dlc ?? []).map((p) => p.nom ?? ''), ...(f.prerequis?.externes ?? []).map((p) => p.nom ?? '')]
    .map((n) => n.trim())
    .filter(Boolean);
  if (noms.length) l.push({ titre: 'Il a besoin de', texte: noms.join(', ') });
  return l;
}

/** Une ligne de la liste « Tous les mods ». `cle` : sûre dans un sélecteur et un identifiant HTML, stable. */
export interface ModNexusVu {
  cle: string;
  nom: string;
  description: string;
  mod: ModPcNexus;
  /** Posé par Frogtend dans ce jeu (son manifeste) : la commande est « Retirer ». */
  pose: ModInstalle | null;
}

/** Les lignes d'une liste, avec les mods déjà posés par Frogtend (même jeu de Nexus, même numéro). Un mod en double
 * (deux pages qui se chevauchent) : une seule ligne. */
export function lignesNexus(mods: ModPcNexus[], poses: ModInstalle[], domaine: string | null): ModNexusVu[] {
  const vus = new Set<number>();
  const r: ModNexusVu[] = [];
  for (const m of mods) {
    if (vus.has(m.mod_id)) continue;
    vus.add(m.mod_id);
    const pose = poses.find((p) => p.etat === 'installe' && p.domaine === domaine && p.mod_id === m.mod_id) ?? null;
    r.push({ cle: `nx-${m.mod_id}`, nom: m.nom || `Mod ${m.mod_id}`, description: m.fiche_fr?.description?.trim() ?? '', mod: m, pose });
  }
  return r;
}

/** Ajoute une page à la liste déjà là, en écartant un `mod_id` déjà affiché (Firehouse garde la page 1 h, mais une
 * page peut glisser). Rend la liste et le nombre de mods vraiment ajoutés. */
export function ajouterPage(deja: ModPcNexus[], page: ModPcNexus[]): { mods: ModPcNexus[]; ajoutes: number } {
  const vus = new Set(deja.map((m) => m.mod_id));
  const nouveaux = page.filter((m) => !vus.has(m.mod_id) && (vus.add(m.mod_id), true));
  return { mods: [...deja, ...nouveaux], ajoutes: nouveaux.length };
}

/** Une page relue (verdicts) : chaque mod déjà affiché prend son nouveau verdict, PAR `mod_id` ; l'ordre, les autres
 * champs et les mods absents de la page relue ne bougent pas. Rend le nombre de verdicts changés. */
export function majVerdicts(mods: ModPcNexus[], relue: ModPcNexus[]): number {
  const par = new Map(relue.map((m) => [m.mod_id, m.compatibilite ?? null]));
  let n = 0;
  for (const m of mods) {
    if (!par.has(m.mod_id)) continue;
    const c = par.get(m.mod_id) ?? null;
    if (JSON.stringify(c) !== JSON.stringify(m.compatibilite ?? null)) {
      m.compatibilite = c;
      n++;
    }
  }
  return n;
}

/** Ce qu'on dit d'une liste de tous les mods quand la version du jeu n'est pas reconnue par Firehouse. */
export function messageVersion(l: Pick<ListeModsPc, 'version_jeu_reconnue'> | null): string | null {
  if (!l || l.version_jeu_reconnue) return null;
  return '❔ Version du jeu non reconnue : compatibilité inconnue pour tous.';
}

/** Pourquoi une liste est vide (jamais un écran muet). */
export function pourquoiVideNexus(onglet: string, recherche: string, erreur: string | null, sansVersion: string | null): string {
  if (erreur) return `⚠ ${erreur}`;
  if (onglet === 'tous' && sansVersion) return sansVersion;
  if (recherche.trim()) return `Aucun mod ne correspond à « ${recherche.trim()} » : essaie un autre mot.`;
  if (onglet === 'recommandes') return 'Aucun mod recommandé pour ce jeu pour l’instant.';
  if (onglet === 'essentiels') return 'Aucun mod essentiel pour ce jeu pour l’instant.';
  return 'Aucun mod pour ce jeu pour l’instant.';
}

/** Le libellé du sélecteur « Tous les mods (24 713) » (`null` : total pas encore connu). */
export function libelleTousLesMods(total: number | null): string {
  return total === null ? 'Tous les mods' : `Tous les mods (${nombre(total)})`;
}

/** La taille dite (« inconnue » sinon). */
function tailleDite(n: number | null | undefined): string {
  return typeof n === 'number' && n > 0 ? taille(n) : 'taille inconnue';
}

/** Le texte de l'accord chiffré d'un mod, AVANT tout téléchargement : ce qui sera téléchargé (le mod et ses prérequis
 * ajoutés d'office), le savoir préparé par l'IA, ce que le mod peut faire aux parties, et ce que Frogtend garde de côté
 * (`garde` : la ligne selon la boutique du jeu). */
export function texteAccordNexus(nom: string, p: PreparationModPc, garde: string): string {
  const ajoutes = p.prerequis.filter((x) => !x.deja_pose);
  const deja = p.prerequis.filter((x) => x.deja_pose);
  const total = [p.fichier.taille, ...ajoutes.map((x) => x.fichier?.taille)].reduce<number | null>((s, t) => (s === null || typeof t !== 'number' ? null : s + t), 0);
  const l: string[] = [];
  l.push(`À télécharger : « ${nom} » (${tailleDite(p.fichier.taille)})${p.fichier.version ? `, version ${p.fichier.version}` : ''}.`);
  if (ajoutes.length) {
    l.push(
      `Il a besoin de ${ajoutes.length > 1 ? 'ces outils, ajoutés d’office' : 'cet outil, ajouté d’office'} : ${ajoutes
        .map((x) => `« ${x.nom || `mod ${x.mod_id}`} » (${x.fichier ? tailleDite(x.fichier.taille) : 'pas de fichier à installer d’un clic'})`)
        .join(', ')}.`,
    );
  }
  if (deja.length) l.push(`Déjà là : ${deja.map((x) => `« ${x.nom || `mod ${x.mod_id}`} »`).join(', ')}.`);
  if (p.autres_prerequis.length) l.push(`⚠ Il demande aussi, à installer toi-même : ${p.autres_prerequis.join(', ')}.`);
  if (ajoutes.length) l.push(`En tout : ${total === null ? 'taille en partie inconnue' : taille(total)}, préparé par Firehouse puis téléchargé.`);
  l.push('La place prise dans le jeu sera connue une fois le mod préparé par Firehouse.');
  // M2d (4.42.3) : la phrase de Firehouse, TELLE QUELLE, avant la pose.
  if (p.avertissement_pose?.trim()) l.push(`⚠ ${p.avertissement_pose.trim()}`);
  if (p.a_confirmer) l.push('🤖 La façon de poser les mods de ce jeu a été préparée par l’IA, pas encore relue par un admin.');
  if (p.sauvegardes?.trim()) l.push(`💾 Tes parties : ${p.sauvegardes.trim()}`);
  l.push(garde);
  return l.join('\n\n');
}

/** Le texte de l'avertissement d'une compatibilité `false` de certitude moyenne (contournable). */
export function texteAvertissementCompat(nom: string, c: CompatibiliteModPc): string {
  const raison = c.raison?.trim();
  return `Firehouse pense que « ${nom} » ne marche sans doute pas avec ta version du jeu${raison ? ` (${raison})` : ''}. Tu peux l’installer quand même : Frogtend garde de côté tout ce qu’il remplace et peut le retirer.`;
}

/** Ce que dit le compte rendu d'une pose réussie. */
export function bilanPose(nom: string, b: { ajoutes: number; remplaces: number }, compat: CompatibiliteModPc | null): string {
  const inconnue = !compat || compat.compatible === null || compat.en_cours ? ' Compatibilité avec ta version : inconnue.' : '';
  return `🧩 « ${nom} » installé : ${b.ajoutes} fichier(s) ajouté(s), ${b.remplaces} remplacé(s) (gardés de côté).${inconnue}`;
}

/** Ce que dit le retrait quand des lignes qui allumaient le mod n'étaient déjà plus là (en français simple : leur nombre,
 * jamais leur nom technique). */
export function texteLignesAbsentes(n: number): string | null {
  if (n <= 0) return null;
  return n === 1
    ? 'Un réglage qui allumait ce mod dans le jeu avait déjà disparu (retiré par toi ou par le jeu) : rien d’autre n’a été touché.'
    : `${n} réglages qui allumaient ce mod dans le jeu avaient déjà disparu (retirés par toi ou par le jeu) : rien d’autre n’a été touché.`;
}

// ---- M2d (04/12) : les demandes de préparation des mods d'un jeu à Firehouse ----

/** Relire une demande en préparation : une fois par minute au plus (contrat), avec une marge. */
export const RELECTURE_DEMANDE_MS = 61_000;

/** Les étapes d'une préparation chez Firehouse, en mots simples (une autre : rien de plus n'est dit). */
const ETAPES_DEMANDE: Record<string, string> = {
  en_attente: 'attente de son tour',
  domaine: 'recherche du jeu sur Nexus Mods',
  candidats: 'choix des mods à proposer',
  savoir: 'apprentissage de la pose des mods',
  fiches: 'écriture des fiches en français',
  verification: 'vérification sur les mods les plus utilisés', // Firehouse 4.43.0
};

/** L'étape dite en mots simples (`null` : rien à dire). */
export function libelleEtapeDemande(etape: string | null | undefined): string | null {
  return (etape && ETAPES_DEMANDE[etape]) || null;
}

/** Ce que l'écran dit d'une demande (`null` : rien — prête, ou aucune). `attente_accord` : jamais un montant (le motif
 * de Firehouse n'est pas montré). */
export function texteDemande(d: DemandeModsPc | null | undefined): string | null {
  if (!d) return null;
  if (d.etat === 'en_preparation') {
    const n = typeof d.estimation_min === 'number' && d.estimation_min > 0 ? ` environ ${d.estimation_min} min` : '';
    const e = libelleEtapeDemande(d.etape);
    return `⏳ Firehouse prépare les mods…${n}${e ? ` (${e})` : ''}.`;
  }
  if (d.etat === 'attente_accord') return '⏸ La préparation des mods de ce jeu est en attente de l’accord de Seb.';
  if (d.etat === 'echec') {
    const m = d.motif?.trim();
    return `⚠ Firehouse n’a pas pu préparer les mods de ce jeu${m ? ` : ${m}` : ''}.`;
  }
  return null;
}

/** Une demande encore suivie chez Firehouse (relue au plus une fois par minute). */
export function demandeSuivie(d: DemandeModsPc | null | undefined): boolean {
  return d?.etat === 'en_preparation' || d?.etat === 'attente_accord';
}

/** Le texte de l'accord simple d'une demande (rien n'est téléchargé sur le PC). */
export function texteAccordDemande(titre: string): string {
  const nom = titre.trim() ? `« ${titre.trim()} »` : 'ce jeu';
  return [
    `Firehouse va chercher les mods de ${nom} sur Nexus Mods, apprendre comment les poser et écrire leurs fiches en français. Cela prend en général quelques minutes ; tu peux fermer cette page en attendant.`,
    'Rien n’est téléchargé sur ton PC : tu choisiras ensuite les mods à installer.',
  ].join('\n\n');
}

/** Le motif quand Firehouse a dit que Frogtend ne pose pas seul les mods de ce jeu (`pose_automatique: false`), TEL
 * QUEL ; `null` sinon (autre jeu de Nexus, pose permise, pas de demande). */
export function motifSansPoseDemande(d: DemandeModsPc | null | undefined, domaine: string | null): string | null {
  if (!d || d.etat !== 'pret' || !domaine || d.jeu !== domaine || d.pose_automatique !== false) return null;
  return d.pose_motif?.trim() || 'Frogtend ne sait pas encore poser seul les mods de ce jeu : l’installation se fait à la main pour l’instant.';
}

/** Le message quand un PRÉREQUIS ne se pose pas seul : le mod qui le demande est bloqué avant tout téléchargement sur le
 * PC. Un texte par cause : `a_obtenir` (Firehouse ne l'a pas encore), `refuse` (Frogtend ne sait pas l'installer
 * seul), `a_la_main` (avec le texte de Firehouse, jamais exécuté). `null` : un autre arrêt (dit tel quel). */
export function texteBlocagePrerequis(nom: string, cause: string | undefined, message: string): string | null {
  if (cause === 'a_obtenir') return `Firehouse n’a pas encore « ${nom} » : réessaie plus tard. Rien n’a été installé.`;
  if (cause === 'refuse') return `Il a besoin de « ${nom} », que Frogtend ne peut pas installer seul : rien n’a été installé.`;
  if (cause === 'a_la_main') return `Il a besoin de « ${nom} », qui s’installe à la main pour l’instant : rien n’a été installé.\n\n${message}`;
  return null;
}

/** Le message quand la préparation d'un PRÉREQUIS chez Firehouse échoue (dit au nom du mod qui le demande). */
export function texteEchecPrerequis(nom: string, motif: string): string {
  return `Il a besoin de « ${nom} », que Firehouse n’a pas pu préparer : rien n’a été installé.\n\n${motif}`;
}

/** Une demande prête dont le jeu de Nexus n'est pas celui retenu pour ce jeu (jamais remplacé en silence) : le jeu
 * proposé, sinon `null`. */
export function domaineProposeParDemande(d: DemandeModsPc | null | undefined, retenu: string | null): string | null {
  if (!d || d.etat !== 'pret' || !d.jeu || !retenu || d.jeu === retenu) return null;
  return d.jeu;
}

/** Le texte de la proposition « Firehouse a préparé « X » : l'utiliser ? », avec `jeu_motif` tel quel s'il est là. */
export function texteDomainePropose(d: DemandeModsPc, retenu: string | null): string {
  const l = [`Firehouse a préparé les mods de ce jeu sous « ${d.jeu} »${retenu ? `, alors que Frogtend utilise « ${retenu} »` : ''}.`];
  if (d.jeu_motif?.trim()) l.push(d.jeu_motif.trim());
  l.push('L’utiliser ? (Les mods déjà posés restent comme ils sont.)');
  return l.join('\n\n');
}
