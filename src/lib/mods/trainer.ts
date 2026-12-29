// 🎯 M5a (04/12) : les TRAINERS FLiNG d'un jeu PC (contrat 1.63 lot 4a, exemples réels Cyberpunk 2077 et Elden Ring) —
// ce qui se dit, sans rien lancer : le verdict en mots simples, les touches, l'accord UNIQUE de l'installation (taille,
// antivirus, administrateur, version, « hors ligne seulement »), et ce qui se dit avant un lancement (✅ Seb 04/12 :
// question avant chaque lancement d'un trainer administrateur ; aucune sauvegarde trouvée → « Lancer quand même ? » ;
// trainer administrateur refusé au canapé). Jamais un chemin ni un nom de fichier technique.
import { taille, type AvertissementModPc, type PreparationTrainer, type ToucheTrainer, type TrainerVu } from '$lib/api';
import { ideeAvertissement, phraseAvertissement } from './modsNexus';

/** Aucune sauvegarde trouvée à mettre à l'abri (✅ Seb 04/12) : dit dans la fenêtre unique d'avant le lancement ; la
 * réponse « Jouer avec le trainer » est RETENUE pour ce jeu (✅ Seb 05/12). */
export const LIGNE_SANS_SAUVEGARDE = '🛟 Frogtend n’a trouvé aucune sauvegarde à mettre à l’abri pour ce jeu : ta partie n’aura pas de copie avant le trainer. Ta réponse sera retenue pour ce jeu (tu peux la changer dans sa page 🎯 Triches et mods).';
/** Un trainer administrateur : l'autorisation de Windows, dite à CHAQUE lancement (✅ Seb 04/12). */
export const LIGNE_ADMIN = '🛡 Ce trainer demande les droits administrateur : Windows va te demander une autorisation. Réponds Oui pour qu’il démarre.';
/** Au canapé : les options d'un trainer se pressent au clavier. */
export const CLAVIER_AU_CANAPE = '⌨ Ses options s’activent au clavier : garde un clavier près de toi.';
/** Le message de la section quand le jeu de Nexus n'est pas encore connu (TM2 : la section est dans « 🎯 Triches », le jeu
 * de Nexus se choisit dans « 📚 Trouver des mods »). */
export const SANS_JEU_NEXUS = 'Le trainer sera proposé ici une fois le jeu de Nexus Mods choisi, dans « 📚 Trouver des mods ».';
/** TM2 : Firehouse propose plusieurs jeux de Nexus Mods : la personne choisit (jamais Frogtend), dans « Trouver des mods ». */
export const NEXUS_A_CHOISIR = 'Firehouse n’est pas sûr du jeu de Nexus Mods qui correspond à celui-ci : choisis-le, et le trainer sera proposé ici.';
/** Contrat 1.79 (A) : une fiche à plusieurs jeux de Nexus, pas encore choisi par ce profil (jamais deviné). */
export const NEXUS_SOUS_JEU_A_CHOISIR = 'Ce jeu en contient plusieurs : choisis le tien dans « 📚 Trouver des mods », et son trainer sera proposé ici.';
/** TM2 : Firehouse ne connaît pas ce jeu sur Nexus Mods : une phrase finale (rien à faire). */
export const NEXUS_INCONNU = 'Firehouse ne connaît pas ce jeu sur Nexus Mods : pas de trainer pour l’instant.';
/** Au canapé, un trainer administrateur est refusé, dit AVANT. */
export const REFUS_CANAPE = 'Ce trainer demande une autorisation de Windows qu’on ne donne pas à la manette : lance-le depuis le bureau.';
/** Le rappel des touches, quand Firehouse n'en sert aucune (exemples réels du 04/12). */
export const SANS_TOUCHES = 'Les touches du trainer s’affichent dans sa propre fenêtre (Alt+Tab pour la voir ; chez FLiNG, surtout le pavé numérique, seul ou avec Ctrl ou Alt) ; Firehouse ne les a pas encore traduites.';

/** MS3a (y) : le trainer est-il posé sur ce PC (à jour, ou une nouvelle version proposée) ? (TM2 : seul juge de « 🎯 Jouer
 * avec le trainer » et du message après l'installation.) */
export function trainerPose(v: Pick<TrainerVu, 'outil'> | null | undefined): boolean {
  return !!v?.outil && (v.outil.etat === 'deja_pose' || v.outil.etat === 'mise_a_jour');
}

/** Le nom montré d'un trainer (« Trainer FLiNG (46 options) ») : celui de Firehouse, sinon un nom simple. */
export function nomTrainer(v: Pick<TrainerVu, 'outil' | 'options'>): string {
  const n = v.outil?.nom?.trim();
  if (n) return n;
  return v.options ? `Trainer (${v.options} options)` : 'Trainer';
}

/** Une ligne par touche : « F1 → Santé infinie ». */
export function lignesTouches(t: ToucheTrainer[]): string[] {
  return t.filter((x) => x.touche?.trim() && x.effet_fr?.trim()).map((x) => `${x.touche.trim()} → ${x.effet_fr.trim()}`);
}

/** Ce que dit la section « 🎯 Trainer » d'un trainer prêt : son verdict, sa plage, son état sur ce PC. */
export function resumeTrainer(v: TrainerVu): string[] {
  const l: string[] = [];
  if (v.verdict_mots) l.push(`${v.verdict === 'confirme' ? '✅' : v.verdict === 'plage_couvre' ? '🟢' : '🟡'} ${v.verdict_mots}${v.plage ? ` (fait pour ${v.plage})` : ''}.`);
  const o = v.outil;
  if (o?.etat === 'deja_pose') l.push('🧰 Installé sur ce PC, dans le dossier des outils de mods.');
  else if (o?.etat === 'mise_a_jour') l.push(`🧰 Une nouvelle version existe${o.version_posee ? ` ; tu as « ${o.version_posee} »` : ''}.`);
  else if (o) l.push(`🧰 Pas encore installé (${taille(o.taille)} à télécharger).`);
  if (v.admin) l.push('🛡 Il demande les droits administrateur : Frogtend te le redemandera avant chaque lancement, puis Windows.');
  if (v.hors_ligne) l.push(ligneHorsLigne(v.anti_triche));
  if (v.sans_sauvegarde) l.push('🛟 Aucune sauvegarde à mettre à l’abri pour ce jeu : ta réponse « jouer quand même » est retenue.');
  return l;
}

/** « Hors ligne seulement », dit simplement : ce qu'il faut faire, et pourquoi. */
export function ligneHorsLigne(antiTriche: string[]): string {
  const nom = antiTriche.length ? ` (${antiTriche.join(', ')})` : '';
  return `📴 Hors ligne seulement : ce jeu a un anti-triche${nom}. Avant de jouer avec le trainer, coupe Internet (ou choisis le mode hors ligne du jeu) et lance le jeu sans son anti-triche : en ligne, ton compte pourrait être banni.`;
}

/** La sorte `version` d'un avertissement (« pas encore essayé avec ta version »), ou le verdict qui la remplace. */
function ligneVersion(v: TrainerVu): string | null {
  if (v.avertissements.some((a) => a.sorte === 'version')) return null;
  if (v.verdict === 'non_confirme') return '⚠ Pas encore essayé avec ta version du jeu : s’il ne marche pas, Frogtend le dira.';
  if (v.verdict === 'trop_ancien') return '⚠ Fait pour une version plus ancienne du jeu : il peut ne pas marcher.';
  return null;
}

/** Les avertissements de l'outil et du plan, en phrases, chaque idée une fois (« hors ligne seulement » d'abord). */
export function avertissementsTrainer(v: TrainerVu): string[] {
  const tous: AvertissementModPc[] = [...(v.outil?.avertissements ?? []), ...v.avertissements];
  // Une exception « hors ligne seulement » : sa phrase (celle du plan) passe devant la phrase générale de l'outil.
  const ordonnes = v.hors_ligne ? [...v.avertissements.filter((a) => a.sorte === 'anti_triche'), ...tous] : tous;
  const vus = new Set<string>();
  const r: string[] = [];
  for (const a of ordonnes) {
    const idee = ideeAvertissement(a);
    if (vus.has(idee)) continue;
    vus.add(idee);
    r.push(`⚠ ${phraseAvertissement(a)}`);
  }
  const ver = ligneVersion(v);
  if (ver) r.push(ver);
  return r;
}

/** Le texte de l'accord UNIQUE d'installation (ou de mise à jour) du trainer, AVANT tout téléchargement. */
export function texteAccordTrainer(v: TrainerVu): string {
  const o = v.outil;
  const l: string[] = [];
  const nom = nomTrainer(v);
  if (o) {
    const t = `${taille(o.taille)} à télécharger${o.place > 0 ? `, ${taille(o.place)} sur le disque` : ''}`;
    l.push(o.etat === 'mise_a_jour' ? `Frogtend met à jour « ${nom} » (${t}).` : `Frogtend installe « ${nom} » pour tout le PC, dans le dossier des outils de mods (${t}).`);
  }
  if (v.verdict_mots) l.push(`${v.verdict_mots}${v.plage ? ` (fait pour ${v.plage})` : ''}.`);
  l.push(...avertissementsTrainer(v));
  // L'administrateur : ce que fait Frogtend (la question avant CHAQUE lancement), en plus de l'avertissement servi.
  if (v.admin) l.push('🛡 Avant chaque lancement, Frogtend te posera la question, puis Windows.');
  const touches = lignesTouches(v.touches);
  if (touches.length) l.push(['🎮 Ses touches :', ...touches].join('\n'));
  l.push('Il ne se lance jamais tout seul : seulement avec « 🎯 Jouer avec le trainer », ou si tu le règles pour qu’il parte avec le jeu.');
  l.push('Rien n’est encore téléchargé sur ton PC.');
  return l.join('\n\n');
}

/** Le libellé du bouton d'installation. */
export function libelleInstaller(v: Pick<TrainerVu, 'outil'>): string {
  return v.outil?.etat === 'mise_a_jour' ? '⬆ Mettre à jour le trainer' : '⬇ Installer le trainer';
}

/** Le message de la fenêtre UNIQUE d'avant un lancement avec le trainer (« 🎯 Jouer avec le trainer ? ») : les
 * avertissements de lancement (hors ligne seulement d'abord), « aucune sauvegarde » s'il y a lieu, l'autorisation de
 * Windows d'un trainer administrateur (à CHAQUE lancement), le clavier au canapé, puis les touches. L'avertissement
 * `administrateur` servi est porté par la ligne de l'autorisation. */
export function texteFenetreTrainer(p: PreparationTrainer, o: { aucuneSauvegarde: boolean; canape: boolean }): string {
  const av = p.avertissements.filter((a) => a.sorte !== 'administrateur' && (p.hors_ligne || a.sorte !== 'anti_triche'));
  const l: string[] = av.map((a) => `⚠ ${phraseAvertissement(a)}`);
  if (o.aucuneSauvegarde) l.push(LIGNE_SANS_SAUVEGARDE);
  if (p.admin) l.push(LIGNE_ADMIN);
  if (o.canape) l.push(CLAVIER_AU_CANAPE);
  const touches = lignesTouches(p.touches);
  l.push(touches.length ? ['🎮 Ses touches (aussi dans le menu en jeu, page 🎯 Trainer) :', ...touches].join('\n') : `🎮 ${SANS_TOUCHES}`);
  return l.join('\n\n');
}

/** Le titre d'un refus de lancement avec le trainer (au canapé, un trainer administrateur : « à lancer depuis le bureau »). */
export function titreRefus(motif: string): string {
  return /depuis le bureau/.test(motif) ? '🎯 À lancer depuis le bureau' : '🎯 Le trainer ne part pas';
}

/** Le message d'un événement « trainer » du cœur (lancé, refusé par Windows, impossible, resté ouvert). */
export function messageEvenement(e: { etat: string; message: string | null }): { texte: string; type: 'neutre' | 'alerte' | 'erreur' } | null {
  switch (e.etat) {
    case 'lance':
      return { texte: '🎯 Trainer lancé : active ses options avec ses touches (pense-bête dans le menu en jeu, page 🎯).', type: 'neutre' };
    case 'refuse':
      return { texte: e.message ?? 'Autorisation refusée : le jeu continue sans le trainer.', type: 'alerte' };
    case 'reste_ouvert':
      return { texte: e.message ?? 'Le trainer est resté ouvert : ferme-le.', type: 'alerte' };
    case 'impossible':
    case 'fenetre':
      return { texte: e.message ?? 'Le trainer n’a pas été lancé : le jeu continue sans lui.', type: 'erreur' };
    default:
      return null;
  }
}
