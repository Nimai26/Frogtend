// 📦 Contrat 1.79 partie D (30/12) : les mods LOCAUX gardés par Firehouse — des fichiers qui ne viennent pas (ou plus)
// de Nexus Mods, d'abord le lot Kingdom Hearts de Seb. Ce module ne fait que dire (pur, testé) : la sorte d'un mod, ce
// qui l'empêche de se poser, sa taille, la ligne hors ligne, l'accord chiffré. L'identité d'un mod est son `mod_local`
// (16 hexadécimaux), jamais son nom : deux « MP Cost Reduction » restent deux lignes.
// Seule la sorte « archive » se pose aujourd'hui, et seulement par un plan prêt ; « patch_kh », « script_lua » et toute
// autre sorte attendent une version future de Frogtend (sans bouton, sans plan, sans téléchargement).
import { duree, taille, type AFaireKhPc, type EtatSuiviSteamPc, type ModLocalPc, type OuvertsKhPc, type PlanModPc, type PretKhPc, type RetraitKhPc } from '$lib/api';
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

/** Contrat 1.79 B et C : un patch de Kingdom Hearts ou un script `.lua` (posés par leur propre parcours). */
export function sorteKh(sorte: string): sorte is 'patch_kh' | 'script_lua' {
  return sorte === 'patch_kh' || sorte === 'script_lua';
}

/** `ouverts` : les sortes KH que Firehouse ouvre en servant leur outil (absent : aucune — le verrou). */
export function etatLocal(m: Pick<ModLocalPc, 'sorte' | 'etat' | 'fichier'>, ouverts?: Pick<OuvertsKhPc, 'patch_kh' | 'script_lua'> | null): EtatLocal {
  const ouverte = m.sorte === 'archive' || (sorteKh(m.sorte) && !!ouverts?.[m.sorte]);
  if (!ouverte) return 'plus_tard';
  if (m.etat !== 'pret' || !m.fichier) return 'preparation';
  return 'posable';
}

/** Ce qui empêche un mod de se poser, tel qu'il est dit (`null` : rien, une archive prête). */
export function motifLocal(m: Pick<ModLocalPc, 'sorte' | 'etat' | 'fichier'>, ouverts?: Pick<OuvertsKhPc, 'patch_kh' | 'script_lua'> | null): string | null {
  const e = etatLocal(m, ouverts);
  return e === 'plus_tard' ? LOCAL_PLUS_TARD : e === 'preparation' ? LOCAL_EN_PREPARATION : null;
}

// ---- Contrat 1.79 B et C : les patchs de Kingdom Hearts et les scripts `.lua` ----

/** Le bouton de retrait d'un patch ou d'un script posé. */
export const BOUTON_RETIRER_KH = '🗑 Retirer';
export const BOUTON_VERIFIER_STEAM = '🛠 Vérifier avec Steam';
export const BOUTON_C_EST_FINI = '✅ C’est fini';
/** Le repli des 10 minutes sans aucune trace de Steam (second oui qui dit le risque). */
export const BOUTON_CONFIRMER_QUAND_MEME = '⚠ Confirmer quand même';

/** La question de la langue (posée une fois, gardée pour ce PC). */
export const QUESTION_LANGUE = 'Les fichiers de ce jeu existent en deux langues. Lesquels faut-il modifier ? Ton choix est gardé pour ce PC.';

/** Le nom d'une langue de fichiers, en mots simples. */
export function libelleLangue(l: string): string {
  return l === 'Image/en' ? '🇬🇧 Anglais / international' : l === 'Image/dt' ? '🇯🇵 Japonais' : l;
}

/** Ce que Frogtend ne peut PAS prouver, dit honnêtement : il croit la boutique. */
export const INTEGRITE_SANS_PREUVE =
  'Frogtend ne peut pas vérifier lui-même que ces fichiers sont d’origine : il croit la vérification de la boutique. Si tu as déjà modifié le jeu à la main sans laisser la boutique le réparer, la copie sera fausse.';

/** Pourquoi la vérification est demandée (une phrase), ce que Frogtend ne peut pas prouver, puis le geste, selon la
 * boutique et l'endroit (au canapé, Frogtend passe seul à la suite quand Steam a fini). */
export function texteIntegrite(a: Extract<AFaireKhPc, { quoi: 'integrite' | 'version_changee' }>, canape = false): string {
  const pourquoi =
    a.quoi === 'integrite'
      ? 'Avant le premier patch, Frogtend garde une copie des fichiers d’origine du jeu : la boutique doit d’abord les vérifier.'
      : 'Le jeu a été mis à jour depuis la copie des fichiers d’origine : Frogtend doit en garder une nouvelle, après une vérification par la boutique.';
  const geste = a.steam_appid
    ? canape
      ? `Appuie sur « ${BOUTON_VERIFIER_STEAM} » : Frogtend suit la vérification et passe seul à la suite quand Steam a fini.`
      : `Appuie sur « ${BOUTON_VERIFIER_STEAM} » : Frogtend suit la vérification et te dit quand Steam a fini ; appuie alors sur « ${BOUTON_C_EST_FINI} ».`
    : a.epic
      ? `Dans le lanceur Epic Games : Bibliothèque, « … » sur le jeu, Gérer, puis Vérifier. Frogtend ne voit pas cette vérification : attends qu’elle finisse, puis appuie sur « ${BOUTON_C_EST_FINI} ».`
      : `Fais vérifier les fichiers du jeu par sa boutique, puis appuie sur « ${BOUTON_C_EST_FINI} ».`;
  return `${pourquoi} ${INTEGRITE_SANS_PREUVE} ${geste}`;
}

/** Le suivi de la vérification Steam, en une ligne. */
export function texteSuiviSteam(e: EtatSuiviSteamPc): string {
  switch (e.etat) {
    case 'attente':
      return e.repli_permis
        ? '⏳ Frogtend n’a vu aucune vérification de Steam depuis 10 minutes. Si elle est bien finie dans Steam, tu peux confirmer quand même.'
        : '⏳ En attente de Steam : la vérification n’a pas encore commencé.';
    case 'en_cours':
      return '⏳ Steam vérifie…';
    case 'fini':
      return '✅ Steam a fini.';
    case 'introuvable':
      return '⚠ Steam ne voit plus ce jeu : ouvre Steam, puis réessaie.';
    case 'expire':
      return '⚠ Le suivi a expiré (plus de 2 heures) : relance « 🛠 Vérifier avec Steam ».';
  }
}

/** « Annuler » arrivé après la fin du téléchargement : sans effet, et c'est dit. */
export const TROP_TARD_POUR_ANNULER = 'Trop tard pour annuler : l’installation continue.';

/** Le second oui du repli des 10 minutes : le risque, dit. */
/** Besoin 96 : les fichiers d'origine valent les empreintes de référence de Firehouse. */
export const RECONNUS_PAR_FIREHOUSE = 'Fichiers d’origine reconnus par Firehouse : pas besoin de vérifier l’intégrité.';

/** Pendant la comparaison (les fichiers d'origine sont relus en entier : plusieurs Go). */
export const COMPARAISON_EN_COURS = 'Frogtend compare les fichiers d’origine du jeu aux empreintes connues de Firehouse… (quelques minutes pour plusieurs Go)';

export const TEXTE_REPLI =
  'Frogtend n’a vu aucune trace de la vérification de Steam. Si les fichiers du jeu ne sont pas d’origine, la copie gardée sera fausse : retirer les patchs plus tard ne rendrait pas le vrai jeu. Confirme seulement si Steam a bien fini de vérifier.';

/** Une durée estimée (secondes) en minutes, simplement. */
export function texteDuree(d: { min: number; max: number } | null): string {
  if (!d || d.max <= 0) return '';
  const min = Math.max(1, Math.round(d.min / 60));
  const max = Math.max(1, Math.round(d.max / 60));
  if (d.max < 60) return 'Durée estimée : moins d’une minute.';
  return min === max ? `Durée estimée : environ ${max} minute${max > 1 ? 's' : ''}.` : `Durée estimée : de ${min} à ${max} minutes.`;
}

/** La durée d'un téléchargement au débit mesuré sur ce PC (CLAUDE.md § 2), ou ce qui en sera dit. */
export function texteDureeTelechargement(octets: number, debit: number | null): string {
  if (octets <= 0) return '';
  return debit && debit > 0 ? `Téléchargement : environ ${duree(octets / debit)} au débit mesuré sur ce PC.` : 'Téléchargement : la durée sera estimée dès son début.';
}

/** Pendant l'appel de l'outil : plus d'annulation possible, et sa durée maximale. */
export function texteSansAnnulation(d: { min: number; max: number } | null): string {
  const max = d && d.max > 0 ? Math.max(1, Math.round(d.max / 60)) : null;
  return `Une fois le téléchargement fini, l’outil travaille${max ? ` (jusqu’à ${max} minute${max > 1 ? 's' : ''})` : ''} : cette étape ne peut pas être annulée.`;
}

/** L'accord chiffré d'un patch KH ou d'un script : téléchargement (taille et durée), place du jeu et de la garde (copie
 * d'origine comprise), durée de l'outil, outil, avertissements du plan. */
export function texteAccordKh(m: Pick<ModLocalPc, 'nom'>, p: PretKhPc, debit: number | null = null): string {
  const patch = p.sorte === 'patch_kh';
  return [
    p.telechargement_octets > 0 ? `Frogtend télécharge « ${m.nom} » depuis Firehouse (${taille(p.telechargement_octets)}), puis le pose dans le jeu.` : `« ${m.nom} » est déjà sur ce PC : Frogtend le pose dans le jeu.`,
    texteDureeTelechargement(p.telechargement_octets, debit),
    patch ? `Place nécessaire sur le disque du jeu : ${taille(p.place_octets)}, copie des fichiers d’origine comprise.` : `Place nécessaire sur le disque du jeu : ${taille(p.place_octets)}.`,
    p.place_garde_octets > 0 ? `Place nécessaire sur le disque des téléchargements de Frogtend : ${taille(p.place_garde_octets)}.` : '',
    texteDuree(p.duree_estimee_s),
    p.outil ? `L’outil « ${p.outil.nom} » est installé d’abord (${taille(p.outil.taille_octets)}).` : '',
    ...p.avertissements.map((a) => `⚠ ${a}`),
    patch ? texteSansAnnulation(p.duree_estimee_s) : '',
    patch ? 'Pendant la pose, ne ferme pas Frogtend et ne lance pas le jeu. Tes parties sont mises à l’abri avant.' : 'Tes parties sont mises à l’abri avant.',
  ]
    .filter((x) => x.trim())
    .join('\n\n');
}

/** L'accord d'un retrait : ce qui sera retéléchargé (taille, durée) et la durée de l'appel de l'outil. */
export function texteAccordRetrait(r: RetraitKhPc | null, patch: boolean, debit: number | null = null): string {
  if (!patch) return 'Frogtend retire ce script du jeu. Tes parties sont gardées.';
  if (!r?.rejeu) return 'Frogtend remet les fichiers d’origine du jeu (aucun autre patch n’est posé). Tes parties sont gardées.';
  return [
    'Frogtend remet les fichiers d’origine du jeu, puis repose les autres patchs installés avec l’outil des patchs.',
    r.a_telecharger_octets > 0 ? `Il doit d’abord retélécharger leur archive depuis Firehouse : ${taille(r.a_telecharger_octets)}.` : '',
    texteDureeTelechargement(r.a_telecharger_octets, debit),
    texteDuree(r.duree_estimee_s),
    texteSansAnnulation(r.duree_estimee_s),
    'Tes parties sont gardées.',
  ]
    .filter((x) => x.trim())
    .join('\n\n');
}

/** Pendant la pose (jusqu'à 44 min pour un gros patch) : jamais un faux pourcentage. */
export function texteAttenteKh(nom: string, retrait = false): string {
  return `⏳ ${retrait ? 'Retrait' : 'Installation'} de « ${nom} » en cours… ne ferme pas Frogtend.`;
}

/** Les restes gardés de côté par les patchs (jamais vidés seuls). */
export function ligneRestesKh(o: number): string {
  return `🧹 ${taille(o)} de fichiers laissés par l’outil des patchs sont gardés de côté dans le dossier du jeu.`;
}

/** La ligne des patchs n'est plus appliquée (fichiers d'origine remis). */
export const LIGNE_A_REJOUER = '⚠ Les patchs de ce jeu ne sont plus appliqués (les fichiers d’origine ont été remis) : installe de nouveau un patch pour les reposer tous.';

/** Un geste interrompu sur les patchs (coupure) : repris à la prochaine ouverture des mods installés. */
export const LIGNE_INTERROMPUE = '⚠ Un geste sur les patchs de ce jeu a été interrompu : Frogtend le reprend en ouvrant « Installés ».';

/** Un script posé qui attend LuaBackend. */
export const SCRIPT_A_ACTIVER = '✋ À activer : LuaBackend manque dans ce jeu, le script n’est pas encore lu.';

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
