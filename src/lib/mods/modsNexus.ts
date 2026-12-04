// 🧩 M2c (04/12) : « Tous les mods » d'un jeu PC, servis par Firehouse (contrat 1.62) — pour N'IMPORTE QUEL jeu PC.
// Fonctions pures : les onglets du serveur, les libellés de compatibilité et de la fiche, la ligne d'un mod, la mise à
// jour des verdicts sans bouger l'ordre, l'accord chiffré. Pour des gens qui veulent juste jouer : jamais un nom de
// fichier technique, jamais un chemin ; un verdict « en cours » n'est JAMAIS montré comme bon.
import {
  taille,
  type AvertissementModPc,
  type CompatibiliteModPc,
  type DemandeModsPc,
  type FicheModPc,
  type ListeModsPc,
  type ModInstalle,
  type ModPcNexus,
  type OutilModPc,
  type PlanPretModPc,
  type PreparationModPc,
} from '$lib/api';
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
 * au canapé « à la souris, sur l'écran du PC » ; un jeu confié à Fluffy dit qu'il ne touche pas au jeu. */
export function texteAccordNexus(nom: string, p: PreparationModPc, garde: string, canape = false): string {
  const ajoutes = p.prerequis.filter((x) => !x.deja_pose);
  const deja = p.prerequis.filter((x) => x.deja_pose);
  // M3a : les outils (REFramework…) reconnus parmi les prérequis de la fiche : ajoutés d'office, comptés dans le total.
  // M3a : tous les outils sont cités (à poser, nouvelle version proposée, déjà là) ; seuls ceux à poser comptent.
  const tous = p.outils ?? [];
  const outils = tous.filter((o) => o.etat === 'a_poser');
  const total = [p.fichier.taille, ...ajoutes.map((x) => x.fichier?.taille), ...outils.map((o) => o.taille)].reduce<number | null>(
    (s, t) => (s === null || typeof t !== 'number' ? null : s + t),
    0,
  );
  const l: string[] = [];
  l.push(`À télécharger : « ${nom} » (${tailleDite(p.fichier.taille)})${p.fichier.version ? `, version ${p.fichier.version}` : ''}.`);
  for (const o of tous) l.push(ligneOutil(o));
  // Les avertissements des outils à poser et ceux du plan (lus dès son état « a_obtenir »), chaque idée une fois.
  const av = avertissementsOutils(outils, p.avertissements ?? []);
  if (av.length) l.push(av.join('\n'));
  if (outils.length) l.push(`⏱ ${dureeOutils(outils)}`);
  if (ajoutes.length) {
    l.push(
      `Il a besoin de ${ajoutes.length > 1 ? 'ces outils, ajoutés d’office' : 'cet outil, ajouté d’office'} : ${ajoutes
        .map((x) => `« ${x.nom || `mod ${x.mod_id}`} » (${x.fichier ? tailleDite(x.fichier.taille) : 'pas de fichier à installer d’un clic'})`)
        .join(', ')}.`,
    );
  }
  if (deja.length) l.push(`Déjà là : ${deja.map((x) => `« ${x.nom || `mod ${x.mod_id}`} »`).join(', ')}.`);
  if (p.autres_prerequis.length) l.push(`⚠ Il demande aussi, à installer toi-même : ${p.autres_prerequis.join(', ')}.`);
  if (ajoutes.length || outils.length) l.push(`En tout : ${total === null ? 'taille en partie inconnue' : taille(total)}, préparé par Firehouse puis téléchargé.`);
  l.push('La place prise dans le jeu sera connue une fois le mod préparé par Firehouse.');
  // M2d (4.42.3) : la phrase de Firehouse, TELLE QUELLE, avant la pose.
  if (p.avertissement_pose?.trim()) l.push(`⚠ ${p.avertissement_pose.trim()}`);
  l.push(...texteGestes(p.a_la_main ?? [], canape));
  if (p.a_confirmer) l.push('🤖 La façon de poser les mods de ce jeu a été préparée par l’IA, pas encore relue par un admin.');
  if (p.sauvegardes?.trim()) l.push(`💾 Tes parties : ${p.sauvegardes.trim()}`);
  l.push(p.gestionnaire === 'fluffy' ? LIGNE_GARDE_FLUFFY : garde);
  return l.join('\n\n');
}

/** Le texte de l'avertissement d'une compatibilité `false` de certitude moyenne (contournable). */
export function texteAvertissementCompat(nom: string, c: CompatibiliteModPc): string {
  const raison = c.raison?.trim();
  return `Firehouse pense que « ${nom} » ne marche sans doute pas avec ta version du jeu${raison ? ` (${raison})` : ''}. Tu peux l’installer quand même : Frogtend garde de côté tout ce qu’il remplace et peut le retirer.`;
}

/** Ce que dit le compte rendu d'une pose réussie. M3a : un mod qui attend un geste à la main est « posé, à activer »
 * (jamais « installé et actif »), avec le geste. */
export function bilanPose(nom: string, b: { ajoutes: number; remplaces: number }, compat: CompatibiliteModPc | null, gestes: string[] = [], canape = false, confie = false): string {
  const inconnue = !compat || compat.compatible === null || compat.en_cours ? ' Compatibilité avec ta version : inconnue.' : '';
  const etat = gestes.length ? '✋ posé, à activer' : 'installé';
  const reste = gestes.length ? ` À faire${canape ? ' à la souris, sur l’écran du PC' : ''} : ${gestes.join(' ; ')}` : '';
  // M3b : un mod confié à Fluffy : son archive est déposée chez lui (rien n'est posé dans le jeu par Frogtend).
  if (confie) return `🧩 « ${nom} » ${etat} : déposé chez Fluffy Mod Manager, rien n’a été changé dans le jeu.${inconnue}${reste}`;
  return `🧩 « ${nom} » ${etat} : ${b.ajoutes} fichier(s) ajouté(s), ${b.remplaces} remplacé(s) (gardés de côté).${inconnue}${reste}`;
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
  anti_triche: '🎮 Dans un jeu en ligne, l’anti-triche peut le refuser : à réserver aux jeux en solo.',
};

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
  if (o.etat === 'deja_pose') return `🧰 ${o.nom}, déjà là.`;
  const t = `${tailleDite(o.taille)}${o.place > 0 ? `, ${taille(o.place)} sur le disque` : ''}`;
  if (o.etat === 'mise_a_jour') return `🧰 ${o.nom} : une nouvelle version existe (${t})${o.version_posee ? ` ; tu as « ${o.version_posee} »` : ''}.`;
  return `🧰 ${o.nom}, ajouté d’office (${t}).${o.role?.trim() ? ` ${o.role.trim()}` : ''}`;
}

/** La durée d'installation des outils, dite en minutes (« environ 1 à 2 min »). */
export function dureeOutils(outils: OutilModPc[]): string {
  const min = outils.reduce((s, o) => s + (o.duree_min || 0), 0);
  const max = outils.reduce((s, o) => s + (o.duree_max || 0), 0);
  if (max <= 0) return 'Durée d’installation : quelques instants.';
  return min > 0 && min < max ? `Durée d’installation : environ ${min} à ${max} min.` : `Durée d’installation : environ ${max} min.`;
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
  plan: Pick<PlanPretModPc, 'outils' | 'avertissements' | 'a_la_main' | 'reglages' | 'preset'>,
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
  if (!nouveaux.length && !importants.length && !gestes.length) return null;
  const l: string[] = [];
  if (nouveaux.length) {
    l.push(`Pour que « ${nom} » marche, Frogtend installe aussi :`);
    for (const o of nouveaux) l.push(ligneOutil(o));
    l.push(`⏱ ${dureeOutils(nouveaux)}`);
  }
  const av = avertissementsOutils(nouveaux, avPlan, dejaDites);
  if (av.length) l.push(av.join('\n'));
  // M3c : un preset : Frogtend le choisit lui-même (un seul à la fois par jeu).
  if (plan.preset) l.push(LIGNE_PRESET);
  else if ((plan.reglages ?? 0) > 0 && (plan.outils ?? []).length) l.push('⚙ Frogtend active lui-même le réglage de l’outil qui permet au mod de marcher ; il le remet comme avant au retrait.');
  l.push(...texteGestes(gestes, canape));
  l.push('Rien n’est encore téléchargé sur ton PC.');
  return l.join('\n\n');
}

/** M3c : ce que Frogtend fait d'un preset, dit avant le oui. */
export const LIGNE_PRESET = '🎨 Frogtend choisit lui-même ce preset pour le jeu et remet le réglage d’avant au retrait. Un seul preset à la fois : pour en changer, retire d’abord celui-ci.';

/** Le texte de la proposition de mise à jour d'un outil déjà posé (jamais imposée : « Garder » laisse l'actuel). */
export function texteMiseAJourOutil(o: OutilModPc): string {
  return [
    `Une nouvelle version de « ${o.nom} » existe${o.version ? ` (${o.version})` : ''}${o.version_posee ? ` ; ce jeu a « ${o.version_posee} »` : ''}.`,
    `La mettre à jour avec ce mod ? (${tailleDite(o.taille)} à télécharger.) Sinon, Frogtend garde celle déjà posée.`,
  ].join('\n\n');
}

/** Un outil posé : « 🧰 Outil · utilisé par 2 mods » (ou « plus utilisé par aucun mod »). */
export function detailOutil(utilisePar: number): string {
  if (utilisePar <= 0) return '🧰 Outil · plus utilisé par aucun mod de ce jeu';
  return `🧰 Outil · utilisé par ${utilisePar} mod${utilisePar > 1 ? 's' : ''}`;
}

/** Pourquoi le retrait d'un outil est grisé : des mods posés l'exigent encore. M3c : ou d'autres outils posés le
 * requièrent (`parOutils`, ex. les effets standards requis par un paquet d'effets). */
export function motifOutilUtilise(utilisePar: number, parOutils = 0): string {
  if (utilisePar <= 0 && parOutils > 0) return `Cet outil sert encore à ${parOutils > 1 ? `${parOutils} autres outils` : 'un autre outil'} de ce jeu : retire-${parOutils > 1 ? 'les' : 'le'} d’abord.`;
  return `Cet outil sert encore à ${utilisePar} mod${utilisePar > 1 ? 's' : ''} de ce jeu : retire-${utilisePar > 1 ? 'les' : 'le'} d’abord.`;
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
