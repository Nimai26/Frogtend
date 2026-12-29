// 🧩 M2c (04/12) : « Tous les mods » d'un jeu PC, servis par Firehouse (contrat 1.62) — pour N'IMPORTE QUEL jeu PC.
// Fonctions pures : les onglets du serveur, les libellés de compatibilité et de la fiche, la ligne d'un mod, la mise à
// jour des verdicts sans bouger l'ordre, l'accord chiffré. Pour des gens qui veulent juste jouer : jamais un nom de
// fichier technique, jamais un chemin ; un verdict « en cours » n'est JAMAIS montré comme bon.
import {
  api,
  taille,
  type AvertissementModPc,
  type CompatibiliteModPc,
  type ConstructionModPc,
  type DemandeModsPc,
  type EntreeCollectionPc,
  type FicheModPc,
  type JeuNexusPc,
  type ListeModsPc,
  type ModInstalle,
  type ModPcNexus,
  type OutilModPc,
  type PlanPretModPc,
  type PreparationModPc,
  type SavoirModsPc,
} from '$lib/api';
import { nomBoutique } from '$lib/boutiques/jeu-boutique';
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

/** La garde du cœur : la MÊME page de « Tous » (tri et recherche compris) n'est pas relue moins de 30 s après une lecture
 * qui avait des vérifications en cours (nexus_relais.rs, `RELECTURE_MIN_S`). */
export const RELECTURE_MIN_MS = 30_000;

/** Le refus du cœur quand la même page de « Tous » est relue trop tôt (nexus_relais.rs, `RELECTURE_TROP_TOT`, mot pour
 * mot) : jamais une erreur à montrer (0.246.2), la page est simplement relue après le délai. */
export const RELECTURE_TROP_TOT =
  'La compatibilité de ces mods est encore en cours de vérification chez Firehouse : relis la page dans quelques secondes.';

/** Ce refus-là (et seulement lui) : `{sorte: 'refus', motif: RELECTURE_TROP_TOT}`. */
export function estRelectureTropTot(e: unknown): boolean {
  if (typeof e !== 'object' || e === null) return false;
  const x = e as { sorte?: unknown; motif?: unknown };
  return x.sorte === 'refus' && typeof x.motif === 'string' && x.motif.trim() === RELECTURE_TROP_TOT;
}

// --- CL-b (18/12) : les premières pages gardées par profil (affichées tout de suite, puis relues) ---

/** L'empreinte d'une page de mods, pour savoir si la relecture a changé quelque chose : le texte JSON aux clés TRIÉES
 * (la page gardée revient du cœur avec ses clés dans l'ordre alphabétique, la page lue dans l'ordre de la structure :
 * seul le contenu compte). */
export function empreintePage(l: unknown): string {
  const trier = (v: unknown): unknown => {
    if (Array.isArray(v)) return v.map(trier);
    if (v && typeof v === 'object') {
      const o = v as Record<string, unknown>;
      return Object.fromEntries(
        Object.keys(o)
          .sort()
          .filter((k) => o[k] !== undefined)
          .map((k) => [k, trier(o[k])]),
      );
    }
    return v;
  };
  return JSON.stringify(trier(l));
}

/** « 18/12 à 14h05 » (heure du PC). */
export function dateCourte(ms: number): string {
  const d = new Date(ms);
  const p = (n: number) => String(n).padStart(2, '0');
  return `${p(d.getDate())}/${p(d.getMonth() + 1)} à ${p(d.getHours())}h${p(d.getMinutes())}`;
}

/** La ligne discrète au-dessus d'une liste gardée : sa date, pendant la relecture ; hors ligne, que Frogtend réessaie
 * seul et que rien ne s'installe ; relecture refusée (`motif` : quota, réponse inutilisable…), le motif puis la date. */
export function ligneListeGardee(ms: number, horsLigne: boolean, motif?: string | null): string {
  if (horsLigne)
    return `📴 Firehouse ne répond pas : voici la liste du ${dateCourte(ms)}. Frogtend réessaie tout seul ; pour installer un mod, attends qu’il réponde.`;
  if (motif) return `⚠ ${motif} Voici la liste du ${dateCourte(ms)}, en attendant : rien ne s’installe depuis elle.`;
  return `🕘 Liste du ${dateCourte(ms)}, mise à jour en cours… Pour installer, attends un instant.`;
}

/** Une vraie panne passagère (réseau coupé, Firehouse ou Nexus qui ne répondent pas : 5xx) : la liste gardée reste,
 * marquée hors ligne, et elle est relue toute seule. Le cœur rend `inutilisable` pour une réponse reçue mais illisible
 * ou un refus qu'il ne rejoue pas seul (nexus_relais.rs, `panne_passagere`) : jamais « hors ligne ». */
export function firehouseInjoignable(e: unknown): boolean {
  if (typeof e !== 'object' || e === null) return false;
  const s = (e as { sorte?: unknown }).sorte;
  return s === 'reseau' || s === 'serveur';
}

/** Un refus DÉFINITIF de la liste (jeton refusé, jeu inconnu ou caché à ce profil) : la liste gardée s'efface (le cœur
 * a effacé son fichier). Tout autre échec (panne, quota 429, réponse inutilisable) la laisse affichée, marquée. */
export function effaceListeGardee(e: unknown): boolean {
  if (typeof e !== 'object' || e === null) return false;
  const s = (e as { sorte?: unknown }).sorte;
  return s === 'jeton_refuse' || s === 'introuvable';
}

/** Ce que l'écran dit pendant qu'une page refusée « trop tôt » attend d'être relue (jamais une erreur). */
export const VERIFICATION_EN_ATTENTE = '⏳ Firehouse vérifie encore la compatibilité de ces mods : la liste arrive dans quelques secondes.';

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
    r.push({ cle: `nx-${m.mod_id}`, nom: m.nom?.trim() || 'Mod sans nom', description: m.fiche_fr?.description?.trim() ?? '', mod: m, pose });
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

/** Un verdict « ❔ Compatibilité inconnue » (ni vrai, ni faux, ni en cours). */
function compatInconnue(c: CompatibiliteModPc | null | undefined): boolean {
  return !!c && !c.en_cours && c.compatible !== true && c.compatible !== false;
}

/** MS1 : la version du jeu n'est pas reconnue et TOUS les verdicts inconnus de la liste portent la même raison : cette
 * raison (dite une fois en tête) ; `null` sinon. */
export function raisonCommuneInconnue(l: Pick<ListeModsPc, 'version_jeu_reconnue' | 'mods'> | null): string | null {
  if (!l || l.version_jeu_reconnue) return null;
  const raisons = new Set(l.mods.filter((m) => compatInconnue(m.compatibilite)).map((m) => m.compatibilite?.raison?.trim() ?? ''));
  const [r] = [...raisons];
  return raisons.size === 1 && r ? r : null;
}

/** MS1 (Seb 13/12) : la version du jeu n'est pas reconnue (`version_jeu_reconnue: null`) et des mods de la liste ont un
 * verdict : « version du jeu non reconnue » (texte servi 1.62 § 2 bis) est dit UNE fois en tête, avec la raison commune
 * des verdicts inconnus quand ils en ont une ; « pour tous » seulement si aucun mod n'a de verdict sûr (des règles
 * indépendantes de la version peuvent en donner un) — sinon « pour les mods marqués ❔ ». Chaque ligne garde le mot
 * court. `null` : rien à dire en tête. */
export function messageVersionEnTete(l: Pick<ListeModsPc, 'version_jeu_reconnue' | 'mods'> | null): string | null {
  if (!l || l.version_jeu_reconnue || !l.mods.some((m) => compatInconnue(m.compatibilite))) return null;
  const certains = l.mods.some((m) => !!m.compatibilite && !m.compatibilite.en_cours && (m.compatibilite.compatible === true || m.compatibilite.compatible === false));
  // Essai de Seb (14/12, Cyberpunk) : la raison servie redit souvent « version du jeu non reconnue : … » : ce début,
  // déjà dit en tête, n'est pas répété entre parenthèses.
  const r = raisonCommuneInconnue(l)?.replace(/^version du jeu non reconnue\s*[:,.]?\s*/i, '').trim();
  return `❔ Version du jeu non reconnue : compatibilité inconnue ${certains ? 'pour les mods marqués ❔' : 'pour tous'}${r ? ` (${r})` : ''}.`;
}

/** MS1 : la raison d'un verdict à dire dans la fiche d'un mod — pas pendant une vérification, ni quand c'est EXACTEMENT
 * la raison déjà dite en tête (`raisonEnTete`) pour un verdict inconnu ; une autre raison reste dite. */
export function raisonCompatDansFiche(c: CompatibiliteModPc | null | undefined, raisonEnTete: string | null): string | null {
  if (!c || c.en_cours || !c.raison?.trim()) return null;
  if (raisonEnTete && compatInconnue(c) && c.raison.trim() === raisonEnTete.trim()) return null;
  return c.raison.trim();
}

/** Pourquoi une liste est vide (jamais un écran muet). MS3b : `type`, le nom du type de mods filtré (`null` : aucun
 * filtre) — la liste vide le dit (Firehouse sert toujours les 11 types, même ceux que le jeu n'a pas). */
export function pourquoiVideNexus(onglet: string, recherche: string, erreur: string | null, sansVersion: string | null, type: string | null = null): string {
  if (erreur) return `⚠ ${erreur}`;
  if (onglet === 'tous' && sansVersion) return sansVersion;
  if (recherche.trim() && type) return `Aucun mod de type « ${type} » ne correspond à « ${recherche.trim()} » : essaie un autre mot.`;
  if (type) return `Aucun mod de type « ${type} » ici.`;
  if (recherche.trim()) return `Aucun mod ne correspond à « ${recherche.trim()} » : essaie un autre mot.`;
  if (onglet === 'recommandes') return 'Aucun mod recommandé pour ce jeu pour l’instant.';
  if (onglet === 'essentiels') return 'Aucun mod essentiel pour ce jeu pour l’instant.';
  return 'Aucun mod pour ce jeu pour l’instant.';
}

/** MS1 (s, Seb 13/12 : « Tous les mods (28 717) », « c'est de la folie ») : le libellé du sélecteur, sans total (le
 * total ne reste que sur l'onglet « 📚 Tous », à l'intérieur). */
export const LIBELLE_TROUVER_DES_MODS = '📚 Trouver des mods';

// ---- MS1 (Seb 13/12) : un mod sans nom connu n'est jamais dit par son numéro (« mod 42731 »), ni comme un nom ----
// Un REPLI est une tournure (« un autre mod dont il a besoin ») : retenue ici pour être dite SANS guillemets par
// `citer` et `deCiter`, la seule façon de citer un mod qui peut ne pas avoir de nom.
const replis = new Set<string>();

/** Retient une tournure de repli (dite sans guillemets) et la rend. */
export function repliMod(t: string): string {
  replis.add(t.trim());
  return t.trim();
}

/** Un prérequis sans nom, dans un accord (suivi de sa taille : deux prérequis sans nom restent distinguables). */
export const REPLI_PREREQUIS = repliMod('un autre mod dont il a besoin');
/** Un mod sans nom, quand rien d'autre n'est connu de lui. */
export const REPLI_INCONNU = repliMod('un autre mod (son nom n’est pas connu)');
/** Un élément d'un pack sans nom. */
export const REPLI_ELEMENT_PACK = repliMod('un mod du pack (son nom n’est pas connu)');

/** Ce nom est-il une tournure de repli (pas un vrai nom) ? */
export function estRepli(n: string): boolean {
  return replis.has(n.trim());
}

/** « « Nom » », ou la tournure de repli telle quelle (jamais entre guillemets). */
export function citer(n: string): string {
  return estRepli(n) ? n.trim() : `« ${n.trim()} »`;
}

/** « de « Nom » », ou la tournure avec son article contracté (« d’un autre mod… », « du mod dont… »). */
export function deCiter(n: string): string {
  const t = n.trim();
  if (!estRepli(t)) return `de « ${t} »`;
  if (t.startsWith('le ')) return `du ${t.slice(3)}`;
  if (/^une? /.test(t)) return `d’${t}`;
  return `de ${t}`;
}

/** Le nom d'un prérequis, ou une tournure de repli (jamais un numéro). */
export function nomPrerequis(nom: string | null | undefined, repli: string = REPLI_PREREQUIS): string {
  return nom?.trim() || repliMod(repli);
}

/** Dans le parcours d'installation, un prérequis sans nom est « le mod dont « X » a besoin ». */
export function repliDansLeParcours(parent: string): string {
  return repliMod(`le mod dont ${citer(parent)} a besoin`);
}

/** La taille dite (« inconnue » sinon). */
export function tailleDite(n: number | null | undefined): string {
  return typeof n === 'number' && n > 0 ? taille(n) : 'taille inconnue';
}

/** Contrat 1.66 : ce qui est dit sous un jeu de Nexus proposé (« pas sûr », et « d'après le nom du jeu » quand
 * Firehouse ne l'a trouvé que par le titre) ; une certitude haute : rien. */
export function detailCandidat(c: { certitude: string; par?: string | null }): string | undefined {
  if (c.certitude !== 'moyenne') return undefined;
  const parTitre = c.par === 'titre' || c.par === 'titre_reduit';
  return parTitre ? 'Firehouse n’en est pas sûr : il l’a trouvé seulement d’après le nom du jeu.' : 'Firehouse n’en est pas sûr.';
}

/** U4 : le nom d'un jeu de Nexus proposé ; sans nom : un libellé neutre (jamais le domaine brut). */
export function libelleCandidat(c: { nom?: string | null }): string {
  return c.nom?.trim() || 'Un jeu de Nexus Mods (sans nom)';
}

/** Contrat 1.66 : ce qu'est devenu le choix de la personne (jeu Epic) chez Firehouse ; `null` : rien n'a été dit à
 * Firehouse. Un échec est une ligne qui RESTE à l'écran (`dure`), près de « Changer de jeu Nexus ». */
export function texteCorrespondance(
  j: { correspondance?: string | null; correspondance_motif?: string | null } | null | undefined,
): { texte: string; type: 'ok' | 'alerte'; dure: boolean } | null {
  if (!j) return null;
  if (j.correspondance === 'etablie' || j.correspondance === 'proposee') return { texte: 'Firehouse a retenu ton choix.', type: 'ok', dure: false };
  const m = j.correspondance_motif?.trim();
  return m ? { texte: `Ton choix est gardé sur ce PC, mais Firehouse ne l’a pas reçu : ${m}`, type: 'alerte', dure: true } : null;
}

/** U1 : NOTRE phrase pour un savoir inconnu dans la boutique du jeu (jamais le motif brut de Firehouse) ; `null` : un
 * autre cas. `boutiques` : celles dont Firehouse connaît le savoir (la parenthèse ; vide : omise). */
export function phraseSavoirBoutique(s: SavoirModsPc | null | undefined): string | null {
  const b = s?.boutique;
  if (!s || !b) return null;
  if (s.trop_ancien) return 'Firehouse est trop ancien pour la boutique de ce jeu.';
  if (!s.boutique_inconnue) return null;
  const autres = (s.boutiques ?? []).filter((x) => x !== b).map((x) => nomBoutique(x)).filter((x) => x !== 'sa boutique');
  const parenthese =
    autres.length === 0
      ? ''
      : autres.length === 1
        ? ` (il le sait pour celle de ${autres[0]})`
        : ` (il le sait pour celles de ${autres.slice(0, -1).join(', de ')} et de ${autres[autres.length - 1]})`;
  return `Firehouse ne sait pas encore poser les mods de la version ${nomBoutique(b)} de ce jeu${parenthese}.`;
}

/** M3b : les gestes à faire à la main après la pose, dits AVANT le oui (au canapé : à la souris, sur l'écran du PC). */
export function texteGestes(gestes: string[], canape: boolean): string[] {
  if (!gestes.length) return [];
  return [
    `✋ Après l’installation, il restera ${gestes.length > 1 ? 'des gestes' : 'un geste'} à faire toi-même${canape ? ', à la souris, sur l’écran du PC' : ''} : ${gestes.join(' ; ')}`,
    'Le mod sera « posé, à activer » tant que ce n’est pas fait.',
  ];
}

/** M3b : ce que Frogtend fait d'un mod confié à Fluffy, dit avant le oui (à la place de ce qu'il garde de côté). */
export const LIGNE_GARDE_FLUFFY =
  'Frogtend ne touche pas aux fichiers du jeu : il dépose le mod, intact, chez Fluffy Mod Manager, qui le pose quand tu l’actives. Tes parties sont mises à l’abri avant.';

/** Le texte de l'accord chiffré d'un mod, AVANT tout téléchargement : ce qui sera téléchargé (le mod et ses prérequis
 * ajoutés d'office), le savoir préparé par l'IA, ce que le mod peut faire aux parties, et ce que Frogtend garde de côté
 * (`garde` : la ligne selon la boutique du jeu). M3b : les gestes à la main (lus dès le plan « a_obtenir ») y sont dits,
 * au canapé « à la souris, sur l'écran du PC » ; un jeu confié à Fluffy dit qu'il ne touche pas au jeu. `antiTriche` :
 * la phrase d'un jeu à anti-triche (Seb, 08/12), en UNE ligne — l'avertissement « anti_triche » des outils n'est alors
 * pas redit. */
export function texteAccordNexus(nom: string, p: PreparationModPc, garde: string, canape = false, antiTriche: string | null = null): string {
  const a = accordCourtNexus(nom, p, { fichiers: garde, parties: '' }, canape, antiTriche);
  return [...a.lignes, ...a.alertes, ...a.elements.map((e) => [e.libelle, e.detail].filter(Boolean).join(' ')), ...a.detail].join('\n\n');
}

/** MS3a : un élément de l'accord court, sous ses lignes : une CASE (un prérequis facultatif posable, décochée par
 * défaut ; `valeur` : son numéro de mod) ou une ligne sans case (`coche: null` : un prérequis refusé ou pas vérifié, dit
 * avec son motif — « pas vérifié » n'est jamais un refus). */
export interface ElementAccord {
  valeur: number | null;
  libelle: string;
  detail?: string;
  coche: boolean | null;
}

/** MS3a : l'accord unique d'un mod seul, COURT. `lignes` : 3 ou 4 (le mod, sa taille et sa durée ; ce qui vient avec ;
 * les parties, seulement si le mod y touche ou qu'on ne sait pas) ; `alertes` : ce qui ne se cache JAMAIS (anti-triche,
 * compatibilité douteuse, gestes à la main, avertissement de pose, précautions à redemander, ce qui reste à installer
 * soi-même) ; `elements` : les prérequis facultatifs (cases décochées), refusés ou pas vérifiés ; `detail` : tout le
 * reste, derrière « 📋 Voir le détail ». */
export interface AccordCourt {
  lignes: string[];
  alertes: string[];
  elements: ElementAccord[];
  detail: string[];
}

/** MS3a : la garde dite dans l'accord — celle des fichiers (toujours, dans le détail) et ce qui est dit des parties
 * (`ligneParties` ; vide : rien à ajouter). */
export interface GardeDite {
  fichiers: string;
  parties: string;
}

/** MS3a : l'accord COURT d'un mod seul, AVANT tout téléchargement. Les prérequis attendus du plan (contrat 1.70), quand
 * Firehouse les sert, remplacent ceux de la fiche : les REQUIS posables viennent « avec » (par leur NOM), les
 * facultatifs posables sont des cases décochées, les refusés et les « pas vérifiés » sont dits avec leur motif. La
 * taille est celle que Firehouse annonce (`octets_a_transferer`), sinon celle calculée ; la durée, en secondes
 * (`duree_s`), sinon celle des outils. Les parties : le motif servi (`touche_parties: true`), rien (`false`), sinon la
 * phrase prudente d'avant (avec le texte des parties du jeu, sauf pour un preset). `douteux` : la compatibilité
 * douteuse de la liste, dite en alerte. */
export function accordCourtNexus(
  nom: string,
  p: PreparationModPc,
  garde: GardeDite,
  canape = false,
  antiTriche: string | null = null,
  douteux = '',
  lanceur: string | null = null,
): AccordCourt {
  const attendus = p.prerequis_attendus ?? null;
  // Les mods ajoutés d'office : les attendus REQUIS posables pas encore posés, sinon ceux de la fiche.
  const requis: { nom: string; taille: number | null | undefined }[] = attendus
    ? attendus.filter((x) => x.besoin !== 'facultatif' && x.etat === 'posable' && !x.deja_pose).map((x) => ({ nom: x.nom ?? '', taille: x.taille_octets }))
    : p.prerequis.filter((x) => !x.deja_pose).map((x) => ({ nom: x.nom, taille: x.fichier?.taille }));
  const deja = attendus ? attendus.filter((x) => x.etat === 'posable' && x.deja_pose).map((x) => x.nom ?? '') : p.prerequis.filter((x) => x.deja_pose).map((x) => x.nom);
  // M3a : tous les outils sont cités dans le détail (à poser, nouvelle version proposée, déjà là) ; seuls ceux à poser comptent.
  const tous = p.outils ?? [];
  const outils = tous.filter((o) => o.etat === 'a_poser');
  const calcule = [p.fichier.taille, ...requis.map((x) => x.taille), ...outils.map((o) => o.taille)].reduce<number | null>(
    (s, t) => (s === null || typeof t !== 'number' ? null : s + t),
    0,
  );
  const extras = requis.length > 0 || outils.length > 0;
  // Contrat 1.70 (Firehouse 4.100.1, Q4) : `octets_a_transferer` compte l'archive et TOUS les outils du plan (même déjà
  // posés : un « au plus » quand l'un d'eux est déjà là), JAMAIS les prérequis : on y ajoute les requis posables pas
  // encore posés ; un facultatif coché dit sa taille sur sa case (« + … »).
  const sommeRequis = requis.reduce<number | null>((s, x) => (s === null || typeof x.taille !== 'number' ? null : s + x.taille), 0);
  const servi = typeof p.octets_a_transferer === 'number' && p.octets_a_transferer > 0 && sommeRequis !== null ? p.octets_a_transferer + sommeRequis : null;
  const auPlus = servi !== null && tous.some((o) => o.etat !== 'a_poser') ? 'au plus ' : '';
  // M3c : un total seulement quand tous les outils sont connus (sinon une seconde question les dira).
  const total = servi !== null ? `${auPlus}${taille(servi)}` : !extras ? tailleDite(p.fichier.taille) : p.outils_connus !== false && calcule !== null ? taille(calcule) : 'taille en partie inconnue';
  // La durée servie (ou celle des outils) ne compte jamais les prérequis (Q4) : dit quand des mods s'ajoutent.
  const dureeBrute = p.duree_s ? dureeDite(p.duree_s) : outils.length ? dureeOutilsDite(outils) : null;
  const duree = dureeBrute && requis.length ? `${dureeBrute} (sans les mods ajoutés)` : dureeBrute;

  // 1. Le mod, ce qui sera transféré, la durée. 2. Ce qui vient avec. 3. Les parties.
  const aTelecharger = /inconnue/.test(total) ? total : `${total} à télécharger`;
  const lignes = [`⬇ ${citer(nom)} : ${aTelecharger}${duree ? ` · ⏱ ${duree}` : ''}.`];
  const avec = [...requis.map((x) => citer(nomPrerequis(x.nom))), ...new Set(outils.map((o) => nomOutilAffiche(o.cle, o.nom)))];
  if (avec.length) lignes.push(`🧩 Avec : ${avec.join(', ')}.`);
  if (p.touche_parties === true) lignes.push(`💾 ${garde.parties || p.touche_parties_motif?.trim() || 'Ce mod entre dans tes parties.'}`);
  else if (p.touche_parties !== false) {
    // MS1 (k, Seb 13/12) : le texte des parties du JEU n'est pas dit pour un preset ReShade.
    // Une seule mention de « Tes parties » : avec le texte du jeu, la phrase de l'abri reprend par « Elles sont… ».
    const jeu = p.sauvegardes?.trim() && !p.preset ? `Tes parties : ${p.sauvegardes.trim()}` : '';
    const abri = jeu ? garde.parties.replace(/^Tes parties sont/, 'Elles sont') : garde.parties;
    const l3 = [jeu, abri].filter(Boolean).join(' ');
    if (l3) lignes.push(`💾 ${l3}`);
  }
  // Lot LO (Seb, 15/12) : le lanceur de la boutique du jeu est ouvert — dit en une ligne, jamais en alerte (le focus
  // reste sur le oui : on installe quand même).
  const lLanceur = ligneLanceur(lanceur);
  if (lLanceur) lignes.push(lLanceur);

  // Les alertes, jamais repliées.
  const alertes: string[] = [];
  const ligneAnti = ligneAntiTriche(antiTriche);
  if (ligneAnti) alertes.push(ligneAnti);
  if (douteux) alertes.push(douteux);
  alertes.push(...texteGestes(p.a_la_main ?? [], canape));
  // M2d (4.42.3) : la phrase de Firehouse, TELLE QUELLE, avant la pose.
  if (p.avertissement_pose?.trim()) alertes.push(`⚠ ${p.avertissement_pose.trim()}`);
  // Les avertissements des outils à poser et du plan, chaque idée une fois : en ALERTE ceux qui se redemandent
  // (programme modifié, registre, administrateur), l'anti-triche, l'antivirus (et le fichier déposé, même idée) et toute
  // sorte inconnue qui porte un texte de Firehouse ; les autres (place, vérification Steam…) dans le détail.
  const vus = new Set(ligneAnti ? ['anti_triche'] : []);
  const autresAv: string[] = [];
  for (const a of [...outils.flatMap((o) => o.avertissements), ...(p.avertissements ?? [])]) {
    const idee = ideeAvertissement(a);
    if (vus.has(idee)) continue;
    vus.add(idee);
    (avertissementEnAlerte(a) ? alertes : autresAv).push(`⚠ ${phraseAvertissement(a)}`);
  }
  if (p.autres_prerequis.length) alertes.push(`⚠ Il demande aussi, à installer toi-même : ${p.autres_prerequis.join(', ')}.`);

  // Les prérequis attendus qui ne viennent pas d'office.
  const elements: ElementAccord[] = [];
  for (const x of attendus ?? []) {
    const n = citer(nomPrerequis(x.nom));
    const facultatif = x.besoin === 'facultatif';
    if (x.etat === 'posable' && facultatif && !x.deja_pose && x.mod_id !== null) {
      elements.push({ valeur: x.mod_id, libelle: `${n} (+ ${tailleDite(x.taille_octets)})`, detail: 'Facultatif : coche-le pour l’ajouter.', coche: false });
    } else if (x.etat === 'refuse') {
      elements.push({ valeur: null, libelle: `⛔ ${n} : ne peut pas être posé${facultatif ? ' (facultatif : le mod s’en passe)' : ''}.`, detail: x.motif ?? undefined, coche: null });
    } else if (x.etat === 'inconnu') {
      const suite = facultatif ? undefined : 'S’il en a besoin, Frogtend te le demandera avant de le poser.';
      elements.push({ valeur: null, libelle: `❔ ${n} : pas vérifié par Firehouse${facultatif ? ' (facultatif)' : ''}.`, detail: x.motif ?? suite, coche: null });
    }
  }

  // Le détail, replié.
  const detail: string[] = [];
  detail.push(`À télécharger : « ${nom} » (${tailleDite(p.fichier.taille)})${p.fichier.version ? `, version ${p.fichier.version}` : ''}.`);
  if (requis.length) {
    detail.push(
      `Il a besoin de ${requis.length > 1 ? 'ces mods, ajoutés d’office' : 'ce mod, ajouté d’office'} : ${requis.map((x) => `${citer(nomPrerequis(x.nom))} (${tailleDite(x.taille)})`).join(', ')}.`,
    );
  }
  // M3c : les paquets d'effets d'un preset regroupés en UNE ligne française.
  detail.push(...lignesOutils(tous));
  detail.push(...autresAv);
  // Essai de Seb (15/12) : la MÊME durée qu'en tête (celle du plan en secondes), jamais celle des outils seuls en minutes.
  if (outils.length && duree) detail.push(`⏱ Durée d’installation : ${duree}.`);
  if (deja.length) detail.push(`Déjà là : ${deja.map((x) => citer(nomPrerequis(x, REPLI_INCONNU))).join(', ')}.`);
  if (extras && p.outils_connus !== false) detail.push(`En tout : ${servi !== null ? `${auPlus}${taille(servi)}` : calcule === null ? 'taille en partie inconnue' : taille(calcule)}, préparé par Firehouse puis téléchargé.`);
  if (auPlus) detail.push('« Au plus » : un outil déjà là est compté quand même, il ne sera pas retéléchargé.');
  if (typeof p.place_mod === 'number' && p.place_mod > 0 && p.outils_connus !== false) {
    const place = p.place_mod + outils.reduce((s, o) => s + (o.place || 0), 0);
    detail.push(`Place prise sur le disque : ${taille(place)}${outils.length ? ' (le mod et ses outils)' : ''}.`);
  } else detail.push('La place prise dans le jeu sera connue une fois le mod préparé par Firehouse.');
  // M3c : un preset : Frogtend le choisit lui-même (dit même si ReShade est déjà là).
  if (p.preset) detail.push(LIGNE_PRESET);
  if (p.a_confirmer) detail.push('🤖 La façon de poser les mods de ce jeu a été préparée par l’IA, pas encore relue par un admin.');
  // Contrat 1.66 (Firehouse 4.60.3) : un mod qui a besoin d'un chargeur non servi (SKSE64 Epic) est REFUSÉ par son
  // plan, avec son motif ; un mod posable n'en a pas besoin : aucun avertissement générique ici (essai de Seb, 07/12).
  detail.push(p.gestionnaire === 'fluffy' ? LIGNE_GARDE_FLUFFY : garde.fichiers);
  return { lignes, alertes, elements, detail };
}

/** Le texte de l'avertissement d'une compatibilité `false` de certitude moyenne (contournable). */
export function texteAvertissementCompat(nom: string, c: CompatibiliteModPc): string {
  const raison = c.raison?.trim();
  return `Firehouse pense que ${citer(nom)} ne marche sans doute pas avec ta version du jeu${raison ? ` (${raison})` : ''}. Tu peux l’installer quand même : Frogtend garde de côté tout ce qu’il remplace et peut le retirer.`;
}

/** Ce que dit le compte rendu d'une pose réussie. M3a : un mod qui attend un geste à la main est « posé, à activer »
 * (jamais « installé et actif »), avec le geste. */
export function bilanPose(nom: string, b: { ajoutes: number; remplaces: number }, compat: CompatibiliteModPc | null, gestes: string[] = [], canape = false, confie = false): string {
  const inconnue = !compat || compat.compatible === null || compat.en_cours ? ' Compatibilité avec ta version : inconnue.' : '';
  const etat = gestes.length ? '✋ posé, à activer' : 'installé';
  const reste = gestes.length ? ` À faire${canape ? ' à la souris, sur l’écran du PC' : ''} : ${gestes.join(' ; ')}` : '';
  // M3b : un mod confié à Fluffy : son archive est déposée chez lui (rien n'est posé dans le jeu par Frogtend).
  if (confie) return `🧩 ${citer(nom)} ${etat} : déposé chez Fluffy Mod Manager, rien n’a été changé dans le jeu.${inconnue}${reste}`;
  return `🧩 ${citer(nom)} ${etat} : ${b.ajoutes} fichier(s) ajouté(s), ${b.remplaces} remplacé(s) (gardés de côté).${inconnue}${reste}`;
}

// ---- M3a (04/12) : les OUTILS de mods (contrat 1.63, lot 1) ----

/** Une phrase courte par sorte d'avertissement (liste fermée du contrat) ; une sorte inconnue : une phrase neutre. */
export const PHRASES_AVERTISSEMENT: Record<string, string> = {
  antivirus: '🛡 Un antivirus peut le signaler à tort.',
  administrateur: '🔑 Windows peut demander une autorisation d’administrateur.',
  verification_steam: '🔁 Une vérification des fichiers par Steam peut défaire ce mod.',
  place: '💽 Il prend de la place sur le disque.',
  registre: '⚙ Il écrit un réglage de Windows.',
  dll_deposee: '🧩 Un fichier est ajouté au dossier du jeu pour charger les mods.',
  exe_patche: '🛠 Le programme du jeu est modifié (l’original est gardé de côté).',
  // M3c (contrat 1.63 lot 3) : la sorte ajoutée à la liste commune.
  anti_triche: '🎮 Dans un jeu en ligne, l’anti-triche peut le refuser : à réserver au jeu hors ligne.',
  // ZR1-f1 (contrat 1.63, Firehouse 4.115.1) : un geste à faire APRÈS la pose (son texte est répété après la pose).
  apres_pose: '✋ Après la pose, il restera un geste à faire à la main.',
};

/** ZR1-f1 : les textes des avertissements `apres_pose` d'un plan (quand `installation`, « Après la pose, il faudra
 * aussi : … »), chacun une fois, à RÉPÉTER après la pose (fenêtre « ✋ posé, à activer » et bilan d'un pack). Sans
 * texte : la phrase courte de la sorte. */
export function textesApresPose(l: readonly AvertissementModPc[] | null | undefined): string[] {
  const r: string[] = [];
  for (const a of l ?? []) {
    if (a.sorte !== 'apres_pose' || (a.quand && a.quand !== 'installation')) continue;
    const t = a.texte?.trim() || PHRASES_AVERTISSEMENT.apres_pose;
    if (!r.includes(t)) r.push(t);
  }
  return r;
}

/** ZR1-f1 : ce qui reste à faire à la main après la pose d'un plan : ses gestes (`a_la_main`), puis ses avertissements
 * `apres_pose`. Non vide : le mod est « ✋ posé, à activer », même sans geste. */
export function gestesApresPose(plan: { a_la_main?: string[] | null; avertissements?: AvertissementModPc[] | null }): string[] {
  const r = [...(plan.a_la_main ?? [])];
  // Relecture M3 : un avertissement qui redit un geste déjà dans `a_la_main` (préfixe de Firehouse mis à part) n'est
  // pas répété.
  const vus = new Set(r.map(gesteCompare));
  for (const t of textesApresPose(plan.avertissements)) {
    const c = gesteCompare(t);
    if (vus.has(c)) continue;
    vus.add(c);
    r.push(t);
  }
  return r;
}

/** Le texte d'un geste tel qu'on le compare : sans le préfixe « Après la pose, il faudra aussi : » de Firehouse, sans
 * le point final ni les espaces, sans la casse. */
export function gesteCompare(t: string): string {
  return t
    .trim()
    .replace(/^après la pose, il faudra aussi\s*:\s*/i, '')
    .replace(/[.\s]+$/, '')
    .toLowerCase();
}

/** Lot LO (Seb, 15/12) : ce que fait l'opération dont on demande l'accord, dans la ligne du lanceur ouvert. */
export type OperationLanceur = 'installation' | 'retrait' | 'remise';
const PENDANT: Record<OperationLanceur, string> = { installation: 'l’installation', retrait: 'le retrait', remise: 'la remise en état' };

/** Lot LO (Seb, 15/12) : la ligne de l'accord d'une opération dans le jeu (pose, retrait, remise en état) quand le
 * lanceur de la boutique du jeu est ouvert (`lanceur` : son nom affiché, lu par `lanceur_du_jeu_ouvert`) ; `''` : rien
 * à dire. Une information (ℹ), jamais une alerte : on peut continuer quand même, et Frogtend ne ferme jamais un
 * lanceur. */
export function ligneLanceur(lanceur: string | null | undefined, operation: OperationLanceur = 'installation'): string {
  const n = lanceur?.trim();
  return n ? `ℹ ${n} est ouvert : évite de mettre le jeu à jour dans ${n} pendant ${PENDANT[operation]}.` : '';
}

/** Lot LO : la lecture du lanceur ouvert, LANCÉE tout de suite (sans l'attendre) et attendue au moment de l'accord.
 * Jamais pour un jeu sans boutique ; une erreur (même immédiate) : `null`, l'accord s'affiche sans la ligne. */
export function lireLanceur(id: number, boutique: string | null | undefined): Promise<string | null> {
  return boutique ? Promise.resolve().then(() => api.lanceurDuJeuOuvert(id)).catch(() => null) : Promise.resolve(null);
}

/** La phrase d'un jeu à anti-triche (fabriquée par le cœur, `anti_triche_texte`) telle que l'accord de pose la dit
 * (Seb, 08/12 ; `''` : aucune). */
export function ligneAntiTriche(phrase: string | null | undefined): string {
  const t = phrase?.trim();
  return t ? `🛡 ${t}` : '';
}

/** La phrase d'un avertissement : le texte de Firehouse SEUL quand il y en a un ; sinon la phrase courte de sa sorte
 * (inconnue : une phrase neutre). */
export function phraseAvertissement(a: AvertissementModPc): string {
  const texte = a.texte?.trim();
  if (texte) return texte;
  return PHRASES_AVERTISSEMENT[a.sorte] ?? 'ℹ Firehouse signale une précaution pour ce mod.';
}

/** Un texte nettoyé pour comparer deux avertissements : minuscules, apostrophes unifiées, blancs réduits, sans
 * ponctuation finale. */
function texteNet(t: string | undefined): string {
  return (t ?? '')
    .toLowerCase()
    .replace(/[’‘`]/g, "'")
    .replace(/\s+/g, ' ')
    .replace(/[\s.!…]+$/u, '')
    .trim();
}

/** L'IDÉE d'un avertissement, pour ne jamais la dire deux fois : un fichier déposé et l'antivirus qui peut le signaler
 * sont la même idée ; toute autre sorte AVEC un texte : la sorte et son texte nettoyé (le même texte servi par l'outil et
 * par le plan n'est dit qu'une fois, mais deux textes différents de la même sorte sont dits tous les deux — D4c : « Avant
 * une mise à jour du jeu… ») ; sans texte : la sorte. */
export function ideeAvertissement(a: AvertissementModPc): string {
  if (a.sorte === 'antivirus' || a.sorte === 'dll_deposee') return 'antivirus';
  // M3c : l'anti-triche (celui de l'outil et celui du plan) est UNE idée, quel que soit son texte.
  if (a.sorte === 'anti_triche') return 'anti_triche';
  const t = texteNet(a.texte);
  if (t) return `${a.sorte || 'texte'}:${t}`;
  return a.sorte && PHRASES_AVERTISSEMENT[a.sorte] ? a.sorte : 'texte:';
}

/** MS3a (relecture des experts, 14/12) : un avertissement dit en ALERTE dans l'accord court, jamais replié dans le
 * détail : une sorte à redemander, l'anti-triche, l'antivirus (et le fichier déposé, même idée), ou une sorte inconnue
 * de Frogtend qui porte un texte de Firehouse. */
export function avertissementEnAlerte(a: AvertissementModPc): boolean {
  // ZR1-f1 : `apres_pose` (connue depuis le contrat 1.63 de Firehouse 4.115.1) reste dite en alerte avant le oui, comme
  // quand elle était une sorte inconnue avec un texte.
  if (SORTES_A_REDEMANDER.includes(a.sorte) || a.sorte === 'anti_triche' || a.sorte === 'apres_pose' || ideeAvertissement(a) === 'antivirus') return true;
  return !PHRASES_AVERTISSEMENT[a.sorte] && !!a.texte?.trim();
}

/** Les sortes qui demandent une question même quand tous les outils ont déjà été acceptés. */
export const SORTES_A_REDEMANDER: readonly string[] = ['exe_patche', 'registre', 'administrateur'];

/** Les avertissements des outils et du plan, en phrases, chaque IDÉE une fois — sans celles déjà dites (`dejaDites`). */
export function avertissementsOutils(outils: OutilModPc[], plan: AvertissementModPc[], dejaDites: Set<string> = new Set()): string[] {
  const vus = new Set(dejaDites);
  const r: string[] = [];
  for (const a of [...outils.flatMap((o) => o.avertissements), ...plan]) {
    const idee = ideeAvertissement(a);
    if (vus.has(idee)) continue;
    vus.add(idee);
    r.push(`⚠ ${phraseAvertissement(a)}`);
  }
  return r;
}

/** Les idées des avertissements (outils et plan) : ce qui a été dit. */
export function ideesDites(outils: OutilModPc[], plan: AvertissementModPc[]): string[] {
  return [...outils.flatMap((o) => o.avertissements), ...plan].map(ideeAvertissement);
}

/** « 🧰 REFramework, ajouté d'office (13 Mo, 22 Mo sur le disque) » ; déjà là ; ou une nouvelle version proposée. */
export function ligneOutil(o: OutilModPc): string {
  if (estPaquetEffets(o.cle)) return lignesOutils([o])[0];
  if (o.etat === 'deja_pose') return `🧰 ${o.nom}, déjà là.`;
  const t = `${tailleDite(o.taille)}${o.place > 0 ? `, ${taille(o.place)} sur le disque` : ''}`;
  if (o.etat === 'mise_a_jour') return `🧰 ${o.nom} : une nouvelle version existe (${t})${o.version_posee ? ` ; tu as « ${o.version_posee} »` : ''}.`;
  return `🧰 ${o.nom}, ajouté d’office (${t}).${o.role?.trim() ? ` ${o.role.trim()}` : ''}`;
}

/** M3c : un paquet d'effets ReShade (clé du registre `reshade_fx_…`) : son nom et son rôle (anglais, ceux du dépôt) ne
 * sont jamais montrés. */
export function estPaquetEffets(cle: string): boolean {
  return cle.startsWith('reshade_fx_');
}

/** M3c : un outil de la famille des effets d'image (les effets standards, les paquets). */
export function estEffetsImage(cle: string): boolean {
  return cle === 'reshade_shaders' || estPaquetEffets(cle);
}

/** M3c : le nom d'un outil tel qu'on le dit (un paquet d'effets : en français, jamais son nom anglais). */
export function nomOutilAffiche(cle: string, nom: string): string {
  return estPaquetEffets(cle) ? 'Effets d’image pour presets' : nom;
}

/** M3c : les lignes des outils : une par outil, sauf les paquets d'effets d'un preset, regroupés en UNE ligne française
 * (« 🎨 Effets d'image pour ce preset (2 paquets, 463,9 Ko) »). */
export function lignesOutils(outils: OutilModPc[]): string[] {
  const l = outils.filter((o) => !estPaquetEffets(o.cle)).map(ligneOutil);
  const paquets = outils.filter((o) => estPaquetEffets(o.cle));
  if (!paquets.length) return l;
  const nouveaux = paquets.filter((o) => o.etat !== 'deja_pose');
  if (!nouveaux.length) {
    l.push('🎨 Effets d’image pour ce preset, déjà là.');
    return l;
  }
  const t = nouveaux.reduce((s, o) => s + (o.taille || 0), 0);
  const place = nouveaux.reduce((s, o) => s + (o.place || 0), 0);
  const n = nouveaux.length;
  l.push(`🎨 Effets d’image pour ce preset (${n} paquet${n > 1 ? 's' : ''}, ${tailleDite(t)}${place > 0 ? `, ${taille(place)} sur le disque` : ''}), ajouté${n > 1 ? 's' : ''} d’office.`);
  return l;
}

/** MS3a (contrat 1.70 § 4) : une durée servie en SECONDES, dite simplement : « quelques secondes » (5 s au plus),
 * « moins d’une minute », « environ 2 à 4 min » (arrondi à la minute, jamais 0 min). */
export function dureeDite(d: { min: number; max: number }): string {
  const [min, max] = [Math.max(0, Math.min(d.min, d.max)), Math.max(0, d.min, d.max)];
  if (max <= 5) return 'quelques secondes';
  if (max < 60) return 'moins d’une minute';
  const [a, b] = [Math.max(1, Math.round(min / 60)), Math.max(1, Math.round(max / 60))];
  return a < b ? `environ ${a} à ${b} min` : `environ ${b} min`;
}

/** La durée d'installation des outils : en secondes quand Firehouse la sert pour CHACUN (MS3a), sinon en minutes
 * (« environ 1 à 2 min », repli sur `duree_estimee_min`). */
export function dureeOutils(outils: OutilModPc[]): string {
  return `Durée d’installation : ${dureeOutilsDite(outils)}.`;
}

/** MS3a : la durée des outils, seule (« quelques secondes », « environ 1 à 2 min », « quelques instants »). */
export function dureeOutilsDite(outils: OutilModPc[]): string {
  if (outils.length && outils.every((o) => typeof o.duree_s_max === 'number')) {
    const s = outils.reduce((x, o) => ({ min: x.min + (o.duree_s_min ?? 0), max: x.max + (o.duree_s_max ?? 0) }), { min: 0, max: 0 });
    return dureeDite(s);
  }
  const min = outils.reduce((s, o) => s + (o.duree_min || 0), 0);
  const max = outils.reduce((s, o) => s + (o.duree_max || 0), 0);
  if (max <= 0) return 'quelques instants';
  return min > 0 && min < max ? `environ ${min} à ${max} min` : `environ ${max} min`;
}

/** Ce que la personne accepte pour un outil : `cle@revision` (revérifié par le cœur à la pose). */
export function accordOutil(o: OutilModPc): string {
  return `${o.cle}@${o.revision}`;
}

/** Le texte de l'accord complémentaire d'un plan prêt, AVANT tout téléchargement sur le PC — seulement s'il apporte du
 * nouveau : un outil à poser pas encore annoncé (`annonces` : clés déjà dites dans l'accord du mod), les avertissements
 * du plan, les gestes à la main (le mod sera « posé, à activer » ; au canapé : à faire à la souris, sur l'écran du PC).
 * `null` : rien de nouveau, pas de question. Une mise à jour d'outil se demande à part (`texteMiseAJourOutil`). */
export function texteAccordOutils(
  nom: string,
  plan: Pick<PlanPretModPc, 'outils' | 'avertissements' | 'a_la_main' | 'reglages' | 'preset' | 'construction'>,
  annonces: Set<string>,
  canape: boolean,
  dejaDites: Set<string> = new Set(),
  gestesDits: Set<string> = new Set(),
): string | null {
  const nouveaux = (plan.outils ?? []).filter((o) => o.etat === 'a_poser' && !annonces.has(o.cle));
  const avPlan = plan.avertissements ?? [];
  // M3b : un geste déjà dit dans l'accord du mod (lu dès le plan « a_obtenir ») ne rouvre pas de question.
  const gestes = (plan.a_la_main ?? []).filter((g) => !gestesDits.has(g));
  // Un seul oui : un avertissement « fichier déposé » ou « antivirus » ne rouvre pas de question quand tous les outils
  // ont été annoncés ; seuls un outil nouveau, un exe modifié, un réglage de Windows, l'administrateur (pas encore
  // dits) ou des gestes à la main en rouvrent une.
  const importants = avPlan.filter((a) => SORTES_A_REDEMANDER.includes(a.sorte) && !dejaDites.has(ideeAvertissement(a)));
  // Lot 1.77 : un outil lancé pendant la pose est TOUJOURS dit avant le oui (une fenêtre va s'ouvrir sur l'écran du PC).
  // Dite une fois par parcours (un pack ne la redemande pas à chaque mod).
  const construction = plan.construction && !dejaDites.has(ideeConstruction(plan.construction)) ? plan.construction : null;
  if (!nouveaux.length && !importants.length && !gestes.length && !construction) return null;
  const l: string[] = [];
  if (nouveaux.length) {
    l.push(`Pour que ${citer(nom)} marche, Frogtend installe aussi :`);
    l.push(...lignesOutils(nouveaux));
    l.push(`⏱ ${dureeOutils(nouveaux)}`);
  }
  const av = avertissementsOutils(nouveaux, avPlan, dejaDites);
  if (av.length) l.push(av.join('\n'));
  // M3c : un preset : Frogtend le choisit lui-même (un seul à la fois par jeu) — pas redit s'il l'a été au premier accord.
  if (plan.preset && !dejaDites.has(IDEE_PRESET)) l.push(LIGNE_PRESET);
  else if ((plan.reglages ?? 0) > 0 && (plan.outils ?? []).length) l.push('⚙ Frogtend active lui-même le réglage de l’outil qui permet au mod de marcher ; il le remet comme avant au retrait.');
  if (construction) l.push(ligneConstruction(construction));
  l.push(...texteGestes(gestes, canape));
  l.push('Rien n’est encore téléchargé sur ton PC.');
  return l.join('\n\n');
}

/** Lot 1.77 : l'« idée » de la ligne d'un outil lancé pendant la pose (dite une seule fois par parcours). */
export function ideeConstruction(c: ConstructionModPc): string {
  return `construction:${c.outil}`;
}

/** Lot 1.77 : la durée dite simplement (« 10 min », « 45 s »). */
function dureeMax(s: number): string {
  if (s >= 60) return `${Math.ceil(s / 60)} min`;
  return `${Math.max(1, Math.round(s))} s`;
}

/** Lot 1.77 : ce que l'accord dit de l'outil lancé pendant la pose (fenêtre, durée maximale, place des copies). */
export function ligneConstruction(c: ConstructionModPc): string {
  const l = [
    `🪟 Pendant l’installation, une fenêtre « ${c.outil} » va s’ouvrir quelques instants sur l’écran du PC ; n’y touche pas.`,
    `Si elle n’a pas fini au bout de ${dureeMax(c.duree_max_s)}, Frogtend l’arrête et défait ce qu’elle a fait.`,
  ];
  if (c.copies_octets && c.copies_octets > 0) l.push(`Avant, Frogtend garde une copie des fichiers qu’elle peut réécrire (${taille(c.copies_octets)} sur ton disque), pour les remettre au retrait du mod.`);
  else l.push('Avant, Frogtend garde une copie des fichiers qu’elle peut réécrire, pour les remettre au retrait du mod.');
  return l.join(' ');
}

/** M3c : l'« idée » de la ligne du preset, notée quand elle a été dite (jamais deux fois). */
export const IDEE_PRESET = 'preset';

/** M3c : ce que Frogtend fait d'un preset, dit avant le oui. */
export const LIGNE_PRESET = '🎨 Frogtend choisit lui-même ce preset pour le jeu et remet le réglage d’avant au retrait. Un seul preset à la fois : pour en changer, retire d’abord celui-ci.';

/** Le texte de la proposition de mise à jour d'un outil déjà posé (jamais imposée : « Garder » laisse l'actuel). */
export function texteMiseAJourOutil(o: OutilModPc): string {
  return [
    `Une nouvelle version de « ${nomOutilAffiche(o.cle, o.nom)} » existe${o.version ? ` (${o.version})` : ''}${o.version_posee ? ` ; ce jeu a « ${o.version_posee} »` : ''}.`,
    `La mettre à jour avec ce mod ? (${tailleDite(o.taille)} à télécharger.) Sinon, Frogtend garde celle déjà posée.`,
  ].join('\n\n');
}

/** Un outil posé : « 🧰 Outil · utilisé par 2 mods » (ou « plus utilisé par aucun mod »). */
export function detailOutil(utilisePar: number): string {
  if (utilisePar <= 0) return '🧰 Outil · plus utilisé par aucun mod de ce jeu';
  return `🧰 Outil · utilisé par ${utilisePar} mod${utilisePar > 1 ? 's' : ''}`;
}

/** Pourquoi le retrait d'un outil est grisé : des mods posés l'exigent encore. M3c : ou d'autres outils posés le
 * requièrent (`outils` : leurs noms tels qu'on les dit, ex. les effets standards requis par un paquet d'effets) —
 * nommés, et « N mods et M outils » quand il y a les deux. */
export function motifOutilUtilise(utilisePar: number, outils: string[] = []): string {
  const m = outils.length;
  const noms = [...new Set(outils)].map((n) => `« ${n} »`).join(', ');
  const mods = `${utilisePar} mod${utilisePar > 1 ? 's' : ''}`;
  if (m && utilisePar > 0) return `Cet outil sert encore à ${mods} et ${m} outil${m > 1 ? 's' : ''} de ce jeu (${noms}) : retire-les d’abord.`;
  if (m > 1) return `Cet outil sert encore à ${m} autres outils de ce jeu (${noms}) : retire-les d’abord.`;
  if (m === 1) return `Cet outil sert encore à ${noms} : retire-le d’abord.`;
  return `Cet outil sert encore à ${mods} de ce jeu : retire-${utilisePar > 1 ? 'les' : 'le'} d’abord.`;
}

/** M3c : les outils à retirer ENSEMBLE après le retrait d'un mod (ceux de `cles`, posés, qu'aucun mod n'exige plus, et
 * qu'aucun outil GARDÉ ne requiert), dans l'ordre des dépendants : un outil ne part qu'après ceux qui le requièrent (les
 * paquets, puis les effets standards, puis ReShade). Jamais d'effets laissés orphelins. */
export function outilsARetirerEnsemble(poses: ModInstalle[], cles: string[]): ModInstalle[] {
  const reste = poses.filter((m) => !m.outil || m.etat !== 'installe' || !cles.includes(m.outil.cle) || poses.some((x) => !x.outil && (x.outils_requis ?? []).includes(m.outil!.cle)));
  let lot = poses.filter((m) => !reste.includes(m));
  // Un outil requis par un outil gardé reste aussi (jusqu'à ce que plus rien ne bouge).
  for (;;) {
    const garde = poses.filter((m) => !lot.includes(m));
    const suivant = lot.filter((m) => !garde.some((x) => x.outil && x.outil.cle !== m.outil!.cle && (x.outil.requiert ?? []).includes(m.outil!.cle)));
    if (suivant.length === lot.length) break;
    lot = suivant;
  }
  // L'ordre : d'abord ceux qu'aucun outil restant du lot ne requiert.
  const ordre: ModInstalle[] = [];
  let restants = [...lot];
  while (restants.length) {
    const libres = restants.filter((m) => !restants.some((x) => x !== m && (x.outil!.requiert ?? []).includes(m.outil!.cle)));
    const pris = libres.length ? libres : [restants[0]];
    ordre.push(...pris);
    restants = restants.filter((m) => !pris.includes(m));
  }
  return ordre;
}

/** M3c : UNE question pour retirer les outils libérés : « Retirer aussi « ReShade » et ses effets d'image (4 outils) ? ». */
export function questionRetraitOutils(lot: ModInstalle[]): { titre: string; message: string } {
  if (lot.length === 1) {
    const o = lot[0];
    return {
      titre: `🧰 Retirer aussi « ${nomOutilAffiche(o.outil!.cle, o.mod_nom)} » ?`,
      message: 'Plus aucun mod de ce jeu ne se sert de cet outil. Le retirer aussi ? Sinon, il reste dans le jeu, prêt pour un prochain mod.',
    };
  }
  const n = lot.length;
  const principaux = lot.filter((o) => !estEffetsImage(o.outil!.cle));
  const effets = n - principaux.length;
  const titre =
    principaux.length === 1 && effets > 0
      ? `🧰 Retirer aussi « ${principaux[0].mod_nom} » et ses effets d’image (${n} outils) ?`
      : principaux.length === 0
        ? `🧰 Retirer aussi les effets d’image (${n} outils) ?`
        : `🧰 Retirer aussi ces ${n} outils ?`;
  const noms = [...new Set(lot.map((o) => nomOutilAffiche(o.outil!.cle, o.mod_nom)))].map((x) => `« ${x} »`).join(', ');
  return { titre, message: `${noms}.\n\nPlus aucun mod de ce jeu ne s’en sert. Les retirer aussi ? Sinon, ils restent dans le jeu, prêts pour un prochain mod.` };
}

/** Ce que dit le retrait quand des lignes qui allumaient le mod n'étaient déjà plus là (en français simple : leur nombre,
 * jamais leur nom technique). */
export function texteLignesAbsentes(n: number): string | null {
  if (n <= 0) return null;
  return n === 1
    ? 'Un réglage qui allumait ce mod dans le jeu avait déjà disparu (retiré par toi ou par le jeu) : rien d’autre n’a été touché.'
    : `${n} réglages qui allumaient ce mod dans le jeu avaient déjà disparu (retirés par toi ou par le jeu) : rien d’autre n’a été touché.`;
}

/** M3a : ce que dit le retrait quand des réglages d'outil écrits par Frogtend avaient été changés ou retirés entre-temps
 * (par toi ou par l'outil) : rien n'y a été touché. Leur nombre, jamais un nom technique. */
export function texteReglagesLaisses(n: number): string | null {
  if (n <= 0) return null;
  return n === 1
    ? 'Un réglage d’outil posé par Frogtend avait été changé ou retiré entre-temps (par toi ou par l’outil) : Frogtend n’y a pas touché.'
    : `${n} réglages d’outil posés par Frogtend avaient été changés ou retirés entre-temps (par toi ou par l’outil) : Frogtend n’y a pas touché.`;
}

// ---- M3b (04/12) : le retrait d'un mod confié à Fluffy (contrat 1.63 lot 2, « Règles Fluffy convenues ») ----

/** Le geste montré AVANT la question (au canapé : à la souris, sur l'écran du PC), avec l'indice de `installed.ini`
 * quand il y en a un (jamais une preuve). */
export function texteGesteRetraitConfie(nom: string, canape: boolean, indice: boolean): string {
  const l = [`Ouvre Fluffy Mod Manager${canape ? ', à la souris, sur l’écran du PC' : ''}, désactive « ${nom} » dans Fluffy, puis ferme Fluffy.`];
  if (indice) l.push('⚠ Fluffy semble encore l’avoir activé (ce n’est qu’un indice : Frogtend ne peut pas en être sûr).');
  l.push('Frogtend ne retire jamais un mod à la place de Fluffy.');
  return l.join('\n\n');
}

/** La question : un OUI explicite avant de retirer l'archive déposée. */
export function questionRetraitConfie(nom: string): { titre: string; message: string } {
  return {
    titre: `✋ As-tu désactivé « ${nom} » dans Fluffy ?`,
    message: 'Sinon le jeu garde des fichiers modifiés. Frogtend retire seulement l’archive qu’il avait déposée chez Fluffy ; rien d’autre n’est touché.',
  };
}

/** Le compte rendu du retrait d'un mod confié à Fluffy. */
export function texteRetraitConfie(nom: string, r: { archive_changee?: boolean; archive_absente?: boolean }): string {
  if (r.archive_changee) return `🧩 « ${nom} » retiré de Frogtend ; son archive chez Fluffy avait changé depuis : elle est gardée telle quelle.`;
  if (r.archive_absente) return `🧩 « ${nom} » retiré ; son archive n’était déjà plus chez Fluffy.`;
  return `🧩 « ${nom} » retiré : son archive n’est plus chez Fluffy.`;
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
  // Dit au nom du mod qui le demande : un prérequis sans nom y est « un autre mod (son nom n'est pas connu) ».
  const n = estRepli(nom) ? REPLI_INCONNU : nom;
  if (cause === 'a_obtenir') return `Firehouse n’a pas encore ${citer(n)} : réessaie plus tard. Rien n’a été installé.`;
  if (cause === 'refuse') return `Il a besoin ${deCiter(n)}, que Frogtend ne peut pas installer seul : rien n’a été installé.`;
  if (cause === 'a_la_main') return `Il a besoin ${deCiter(n)}, qui s’installe à la main pour l’instant : rien n’a été installé.\n\n${message}`;
  return null;
}

/** Le message quand la préparation d'un PRÉREQUIS chez Firehouse échoue (dit au nom du mod qui le demande). */
export function texteEchecPrerequis(nom: string, motif: string): string {
  return `Il a besoin ${deCiter(estRepli(nom) ? REPLI_INCONNU : nom)}, que Firehouse n’a pas pu préparer : rien n’a été installé.\n\n${motif}`;
}

/** Une demande prête dont le jeu de Nexus n'est pas celui retenu pour ce jeu (jamais remplacé en silence) : le jeu
 * proposé, sinon `null`. */
export function domaineProposeParDemande(d: DemandeModsPc | null | undefined, retenu: string | null, collection = false): string | null {
  // Contrat 1.79 : une fiche à plusieurs jeux n'a JAMAIS ce dialogue (le jeu se choisit dans le sélecteur de la page).
  if (collection) return null;
  if (!d || d.etat !== 'pret' || !d.jeu || !retenu || d.jeu === retenu) return null;
  return d.jeu;
}

// ---------------------------------------------------------------------------------------------------------------
// Contrat 1.79 (partie A) : une fiche à PLUSIEURS jeux de Nexus (Kingdom Hearts HD 1.5+2.5 ReMIX : quatre jeux, chacun
// ses mods). La personne choisit le sien dans un sélecteur (bureau et canapé, le même) ; rien n'est deviné.
// ---------------------------------------------------------------------------------------------------------------

/** La question du sélecteur. */
export const QUESTION_SOUS_JEU = '🎮 Quel jeu de la collection ?';
/** Ce que la question explique. */
export const EXPLICATION_SOUS_JEU = 'Les mods ne sont pas les mêmes pour chaque jeu : choisis celui que tu veux modifier.';
/** Un jeu de la collection que Firehouse prépare encore. */
export const SOUS_JEU_EN_PREPARATION = '⏳ Firehouse prépare encore ce jeu.';
/** Pas de liste tant que le jeu de la collection n'est pas choisi. */
export const SOUS_JEU_D_ABORD = 'Choisis d’abord le jeu de la collection (ci-dessus).';

/** Les jeux de la collection à proposer : seulement à partir de deux (un jeu simple n'a pas de sélecteur). */
export function sousJeuxAProposer(j: JeuNexusPc | null | undefined): EntreeCollectionPc[] {
  const c = j?.collection ?? [];
  return c.length > 1 ? c : [];
}

/** Le nom d'un jeu de la collection : son sous-titre, sinon le titre de la fiche suivi de sa place (« … (2) »). */
export function libelleSousJeu(e: EntreeCollectionPc, i: number, titre: string): string {
  const s = e.sous_titre_fr?.trim();
  if (s) return s;
  const t = titre.trim() || 'Jeu';
  return `${t} (${i + 1})`;
}

/** Un jeu de la collection qui ne peut pas encore être choisi (Firehouse le prépare encore, ou il est en attente). */
export function sousJeuIndisponible(e: EntreeCollectionPc): boolean {
  return e.etat !== 'pret';
}

/** Le texte de la proposition « Firehouse a préparé « X » : l'utiliser ? », avec `jeu_motif` tel quel s'il est là. */
export function texteDomainePropose(d: DemandeModsPc, retenu: string | null): string {
  const l = [`Firehouse a préparé les mods de ce jeu sous « ${d.jeu} »${retenu ? `, alors que Frogtend utilise « ${retenu} »` : ''}.`];
  if (d.jeu_motif?.trim()) l.push(d.jeu_motif.trim());
  l.push('L’utiliser ? (Les mods déjà posés restent comme ils sont.)');
  return l.join('\n\n');
}
