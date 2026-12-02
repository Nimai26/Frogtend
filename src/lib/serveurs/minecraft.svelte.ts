// 🕹 SV5 : jouer au Minecraft d'un serveur avec l'installation Hikari DÉJÀ présente sur ce PC (Prism Launcher posé par
// Hikari-Setup.exe), lancée EN PLACE par le cœur. L'état (absent, inconnu, installation, abîmé, prêt, déjà ouvert,
// Prism seul) est lu EN DIRECT par le cœur, gardé ici par clé de
// serveur et par profil, relu par la carte (relevé de la liste, retour sur la fenêtre, fin de partie). Le dossier de
// l'installation ne quitte jamais le cœur : l'interface ne passe que la clé du serveur.
//
// SV6 : « ⬇ Installer Minecraft Hikari » quand le cœur a PROUVÉ l'absence — la fenêtre d'accord (taille, dossier choisi
// par le cœur), puis l'installation par le cœur avec un toast de progression ; l'installation en cours vit dans ce
// module (`installHikari`) : elle survit au changement d'onglet, une seule à la fois.
//
// SV7 : « 📦 Ranger dans Frogtend » (codé mais CACHÉ : le cœur ne dit jamais `hors_frogtend` tant que son interrupteur
// est fermé) — la fenêtre `choisir` (trois choix), le rangement par le cœur sous un toast de progression, « ▶ Finir le
// rangement » / « ↩ Remettre comme avant » après une interruption, « 🗑 Effacer la copie de sécurité » après une partie
// réussie. Le même état de module (`installHikari`, `operation` = « installer » ou « ranger ») : une seule opération à
// la fois.
import { api, estErreurCoeur } from '$lib/api';
import { choisir, confirmer, informer, rejoindre, toast } from '$lib/dialogues/fenetres.svelte';
import { etat as etatApp, reglerPc } from '$lib/etat.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { lancementImpossible } from '$lib/ludotheque/jeu.svelte';
import { avecProgres } from '$lib/mods/progres.svelte';
import { gestesJeu } from './jouer.svelte';
import { partieServeur, partieServeurEnCours } from './partie-serveur.svelte';
import {
  accordInstallationMinecraft,
  aideAbime,
  avecMajuscule,
  avertissementSortieMinecraft,
  avertissementSortieRangement,
  blocageSortieRangement,
  confirmationEffacerAbri,
  fenetreMinecraft,
  fenetreRangement,
  messageAccordARedemander,
  messageInterrompu,
  messageRange,
  messageRangementEnCours,
  messageRangementSimule,
  messageRemis,
  messageRemisRate,
  RAPPEL_JAVA,
  RAPPEL_JAVA_CANAPE,
  MESSAGE_INSTALLATION_LONGUE,
  messageInstallationEnCours,
  messageInstallationSimulee,
  messageInstalle,
  messageNouvelInstalleur,
  messagePartieEnCours,
  nomHikari,
  type BilanHikari,
  type BilanRangement,
  type EtatMinecraft,
  type Serveur,
  type VueRangement,
} from './serveurs';

/** L'état de Minecraft Hikari sur ce PC, par clé de serveur (et le profil qui l'a lu). SV6 : `nouvelle` — un
 * installeur plus récent que celui de l'installation notée. SV7 : `hors` — rangé hors de Frogtend (dit par le cœur) ;
 * `rangement` — un rangement noté. */
export const etatsMinecraft = $state<
  Record<string, { profil: string; etat: EtatMinecraft; nouvelle?: boolean; hors?: boolean; rangement?: VueRangement | null; lectureRatee?: boolean }>
>({});

/** SV7 : l'état de l'installation n'a pas pu être relu (lu pour CE profil). */
export function lectureRateeMinecraft(cle: string, profil: string | null): boolean {
  const e = etatsMinecraft[cle];
  return !!(e && profil && e.profil === profil && e.lectureRatee);
}

/** Où en est l'opération : SV6 `preparation` (fenêtre), `telechargement`, `installation` ; SV7 `copie` (rien n'a encore
 * bougé : fermer est sans danger), `apres_retrait` (l'ancien dossier est retiré : jamais « Fermer quand même »). */
export type PhaseHikari = 'preparation' | 'telechargement' | 'installation' | 'copie' | 'apres_retrait';

/** SV6 : l'installation en cours (une seule à la fois ; elle survit à la carte et au changement d'onglet). `finies` :
 * compteur des installations réussies. SV7 : `operation` — « installer » ou « ranger » (le même verrou : une seule
 * opération à la fois). */
export const installHikari = $state<{ cle: string | null; nom: string; phase: PhaseHikari | null; finies: number; operation: 'installer' | 'ranger' | null }>({
  cle: null,
  nom: '',
  phase: null,
  finies: 0,
  operation: null,
});

/** SV7 : l'interrupteur du rangement, lu une fois dans le cœur (`serveur_rangement_ouvert`) : fermé, l'interface ne
 * montre rien du rangement (ni le réglage « ne plus proposer »). */
export const interrupteurRangement = $state<{ ouvert: boolean; lu: boolean }>({ ouvert: false, lu: false });

/** Lit l'interrupteur (une seule fois ; un échec le laisse fermé). */
export async function lireInterrupteurRangement(): Promise<boolean> {
  if (!interrupteurRangement.lu) {
    try {
      interrupteurRangement.ouvert = !!(await api.serveurRangementOuvert());
    } catch {
      interrupteurRangement.ouvert = false;
    }
    interrupteurRangement.lu = true;
  }
  return interrupteurRangement.ouvert;
}

/** SV6 : ce serveur est-il en train d'installer son jeu (hors fenêtre d'accord) ? */
export function enInstallationHikari(cle: string): boolean {
  return installHikari.cle === cle && installHikari.operation !== 'ranger' && installHikari.phase !== null && installHikari.phase !== 'preparation';
}

/** SV7 : ce serveur est-il en train d'être rangé (hors fenêtre) ? */
export function enRangementHikari(cle: string): boolean {
  return installHikari.cle === cle && installHikari.operation === 'ranger' && installHikari.phase !== null && installHikari.phase !== 'preparation';
}

/** SV6 : avant de quitter Frogtend pendant une installation de Minecraft Hikari (`null` : rien à dire). SV7 : pendant
 * la copie d'un rangement, la même question (rien n'aura bougé). */
export function avertissementSortieHikari(): string | null {
  if (installHikari.cle === null) return null;
  if (installHikari.operation === 'ranger') return installHikari.phase === 'copie' ? avertissementSortieRangement(installHikari.nom) : null;
  if (installHikari.phase === 'copie' || installHikari.phase === 'apres_retrait') return null;
  return avertissementSortieMinecraft(installHikari.nom, installHikari.phase);
}

/** SV7 : après le retrait de l'ancien dossier, fermer n'est PAS proposé : une information (`null` : on peut fermer). */
export function blocageSortieHikari(): string | null {
  return installHikari.cle !== null && installHikari.operation === 'ranger' && installHikari.phase === 'apres_retrait' ? blocageSortieRangement(installHikari.nom) : null;
}

/** SV7 : l'installation hors de Frogtend lue pour CE profil (jamais celle lue pour un autre). */
export function horsFrogtend(cle: string, profil: string | null): boolean {
  const e = etatsMinecraft[cle];
  return !!(e && profil && e.profil === profil && e.hors);
}

/** SV7 : le rangement noté, lu pour CE profil. */
export function rangementMinecraft(cle: string, profil: string | null): VueRangement | null {
  const e = etatsMinecraft[cle];
  return e && profil && e.profil === profil ? (e.rangement ?? null) : null;
}

/** SV7 : la personne a choisi « ne plus me le proposer » pour ce serveur (réglage de CE PC). */
export function rangementRefuse(cle: string): boolean {
  return (etatApp.pc?.rangementsRefuses ?? []).some((r) => r.cle === cle);
}

/** SV7 : « ne plus me le proposer » (vrai) ou le proposer de nouveau (faux) — un réglage de ce PC (le nom du serveur
 * est gardé avec la clé, pour le montrer dans les Réglages). */
export async function refuserRangement(cle: string, nom: string, refuse: boolean): Promise<void> {
  const l = (etatApp.pc?.rangementsRefuses ?? []).filter((r) => r.cle !== cle);
  await reglerPc('rangementsRefuses', refuse ? [...l, { cle, nom }] : l);
}

/** Un installeur plus récent que celui noté (lu pour CE profil), sinon faux. */
export function nouvelleVersionMinecraft(cle: string, profil: string | null): boolean {
  const e = etatsMinecraft[cle];
  return !!(e && profil && e.profil === profil && e.nouvelle);
}

/** L'état lu pour ce serveur et ce profil, sinon `null` (jamais l'état lu pour un autre profil). */
export function etatMinecraft(cle: string, profil: string | null): EtatMinecraft | null {
  const e = etatsMinecraft[cle];
  return e && profil && e.profil === profil ? e.etat : null;
}

/** Le numéro de la dernière relecture demandée, par clé (seule la dernière compte). */
const numeros: Record<string, number> = {};

/** Relit l'état (lecture seule). Un échec n'efface rien, sauf un refus du cœur (plus de programme jouable, autre
 * profil) : l'état part, le bloc aussi — seulement l'état lu pour CE profil. */
export async function relireEtatMinecraft(profil: string, cle: string): Promise<void> {
  const n = (numeros[cle] ?? 0) + 1;
  numeros[cle] = n;
  try {
    const etat = await api.serveurEtatMinecraft(profil, cle);
    if (numeros[cle] !== n) return;
    // L'information « nouvelle version » d'avant est gardée tant que le profil est le même (jamais un clignotement) ;
    // elle est relue ci-dessous.
    const avant = etatsMinecraft[cle]?.profil === profil ? etatsMinecraft[cle] : undefined;
    etatsMinecraft[cle] = { profil, etat, nouvelle: avant?.nouvelle ?? false, hors: avant?.hors ?? false, rangement: avant?.rangement ?? null, lectureRatee: false };
    // SV6 : installé → un installeur plus récent que celui noté ? (une information, jamais une action). SV7 : hors de
    // Frogtend ? un rangement noté (l'état « installation » le tient aussi) ?
    if (etat === 'pret' || etat === 'deja_ouvert' || etat === 'prism_seul' || etat === 'installation') {
      try {
        const i = await api.serveurMinecraftInstallation(profil, cle);
        if (numeros[cle] === n && etatsMinecraft[cle]?.profil === profil) {
          etatsMinecraft[cle].nouvelle = i.nouvelle_version;
          etatsMinecraft[cle].hors = !!i.hors_frogtend;
          etatsMinecraft[cle].rangement = i.rangement ?? null;
        }
      } catch {
        // L'information reste celle d'avant ; mais un « installation » dont on ne sait rien (démarrage après une
        // interruption) n'est jamais laissé « ⏳ » pour toujours : la carte propose « ↻ Relire ».
        if (numeros[cle] === n && etatsMinecraft[cle]?.profil === profil && etat === 'installation') etatsMinecraft[cle].lectureRatee = true;
      }
    }
  } catch (e) {
    if (numeros[cle] === n && estErreurCoeur(e) && (e.sorte === 'refus' || e.sorte === 'perimee') && etatsMinecraft[cle]?.profil === profil) delete etatsMinecraft[cle];
  }
}

/**
 * SV6 : « ⬇ Installer Minecraft Hikari » — la fenêtre d'accord (taille restante, dossier choisi par le cœur, pas de mot
 * de passe administrateur, Java à autoriser), puis l'installation par le cœur sous un toast de progression, avec le
 * dossier et l'empreinte ACCEPTÉS (autre chose : le cœur dit « accord à redemander »). Un « non » n'appelle rien ; pas
 * de place (ou autre refus du cœur) : une fenêtre, rien ne se télécharge. Un échec APRÈS l'accord : une fenêtre (la
 * personne a pu partir pendant le téléchargement). `allume` est relu À LA FIN (le serveur a pu s'allumer ou s'éteindre
 * pendant l'installation) ; `relire` relit la liste (après un nouvel installeur, AVANT de le dire). Rend l'issue,
 * `annule` ou `refus`.
 */
export async function installerMinecraft(
  profil: string,
  s: Pick<Serveur, 'cle' | 'jeu_nom' | 'programme'>,
  canape: boolean,
  allume: () => boolean,
  relire: () => Promise<unknown> | void = () => {},
): Promise<BilanHikari['issue'] | 'annule' | 'refus'> {
  const nom = nomHikari(s.jeu_nom);
  if (installHikari.cle !== null) {
    // Une seule opération à la fois (double appui, bureau et canapé).
    if (installHikari.phase !== 'preparation') toast(installHikari.operation === 'ranger' ? messageRangementEnCours(installHikari.nom) : messageInstallationEnCours(installHikari.nom), 'neutre');
    return 'annule';
  }
  if (!s.programme || gestesJeu[s.cle]) return 'annule';
  // Une partie (ou un émulateur ouvert seul, la partie d'un serveur) : le cœur refuserait ; c'est dit tout de suite.
  if (lancementImpossible() || partieServeurEnCours()) {
    toast(messagePartieEnCours(nom), 'neutre');
    return 'annule';
  }
  installHikari.cle = s.cle;
  installHikari.nom = nom;
  installHikari.phase = 'preparation';
  installHikari.operation = 'installer';
  gestesJeu[s.cle] = true;
  let relue = true;
  try {
    const prep = await api.serveurMinecraftPreparer(profil, s.cle);
    if (prep.refus) {
      await informer(`⬇ Installer ${nom}`, prep.refus);
      return 'annule';
    }
    const f = accordInstallationMinecraft(prep, s.jeu_nom, canape);
    if (!(await confirmer(f.titre, { message: f.message, libelleValider: f.libelleValider }))) return 'annule';
    // Le bouton de la carte devient « ⏳ Installation… » (état de module), pas « Un instant… ».
    delete gestesJeu[s.cle];
    installHikari.phase = 'telechargement';
    const b = await avecProgres(
      `⬇ ${nom}`,
      false,
      (suivi) => api.serveurMinecraftInstaller(profil, s.cle, prep.dossier, prep.sha256, suivi),
      { etape: 'telechargement', total: prep.taille, faits: prep.deja_recus },
      (p) => {
        if (p.etape === 'installation') installHikari.phase = 'installation';
      },
    );
    if (b.issue === 'installe') {
      installHikari.finies++;
      const a = allume();
      // Serveur éteint : le message reste jusqu'à sa fermeture (« ▶ Jouer » ne s'affiche pas encore).
      if (a) toast(messageInstalle(nom, true), 'ok');
      else toast(messageInstalle(nom, false), 'ok', { jusquaFermeture: true });
    } else if (b.issue === 'en_attente') toast(MESSAGE_INSTALLATION_LONGUE, 'neutre');
    else if (b.issue === 'accord_a_redemander') {
      // SV7 (mineur de SV6) : seul le dossier a changé — la liste relue, puis dit.
      await relire();
      toast(messageAccordARedemander('installer', nom), 'neutre', { jusquaFermeture: true });
    } else if (b.issue === 'nouvel_installeur') {
      // La liste relue D'ABORD : le prochain appui prend le nouvel installeur.
      await relire();
      toast(messageNouvelInstalleur(nom), 'neutre', { jusquaFermeture: true });
    } else toast(messageInstallationSimulee(nom), 'neutre');
    return b.issue;
  } catch (e) {
    // Le profil a changé entre-temps : rien à dire, rien à relire (la liste se relit pour le nouveau profil).
    if (estErreurCoeur(e) && e.sorte === 'perimee') {
      relue = false;
      return 'annule';
    }
    // Jamais de nouvel essai seul : la raison, et c'est tout. Après l'accord, dans une fenêtre (elle attend la personne).
    const motif = `⚠ ${avecMajuscule(motifDuRefus(e))}`;
    if (installHikari.phase === 'preparation') toast(motif, 'alerte');
    else await informer(`⬇ Installer ${nom}`, motif);
    return 'refus';
  } finally {
    delete gestesJeu[s.cle];
    // L'état relu AVANT de rendre la main : « ⬇ Installer » ne réapparaît jamais un instant après un succès (le bouton
    // « ⏳ Installation… » reste jusqu'à ce que « ▶ Jouer » le remplace) ; le focus est rendu ensuite sur le bon bouton.
    if (relue) await relireEtatMinecraft(profil, s.cle);
    installHikari.cle = null;
    installHikari.phase = null;
    installHikari.operation = null;
  }
}

/** « ❓ Comment faire » quand l'installation est abîmée : une explication, rien ne se touche. */
export async function expliquerMinecraftAbime(jeuNom: string | null | undefined): Promise<void> {
  const a = aideAbime(nomHikari(jeuNom));
  await informer(a.titre, a.message);
}

/** « ▶ Jouer » : la fenêtre « 🎮 Rejoindre » d'abord (au canapé, avec l'avertissement clavier et souris), puis le cœur
 * lance Prism Launcher en place et suit la partie (session Firehouse, temps NON compté). Rend `parti`, `annule` ou
 * `refus` (le cœur a refusé : la liste est à relire). */
export async function jouerMinecraft(profil: string, s: Pick<Serveur, 'cle' | 'nom' | 'statut' | 'jeu_nom' | 'programme'>, canape: boolean): Promise<'parti' | 'annule' | 'refus'> {
  if (!s.programme || gestesJeu[s.cle] || lancementImpossible() || partieServeurEnCours()) return 'annule';
  const f = fenetreMinecraft(s, { canape });
  // SV7 : tant qu'aucune partie n'a réussi après un rangement (la note du cœur, donc aussi après une relance), le
  // « ▶ Jouer » rappelle l'autorisation de Java (nouveau chemin pour le pare-feu) ; au canapé, jouer d'abord à l'ordinateur.
  const v = rangementMinecraft(s.cle, profil);
  const rappel = v?.etat === 'fini' && !v.abri_effacable && v.deplace !== false;
  const message = rappel ? [f.message, canape ? RAPPEL_JAVA_CANAPE : RAPPEL_JAVA].filter(Boolean).join('\n') : f.message;
  gestesJeu[s.cle] = true;
  try {
    // Rien à copier ni à taper : Minecraft rejoint le serveur tout seul (l'adresse reste sur la carte).
    const oui = await rejoindre(f.titre, { message, etapes: f.etapes, libelleValider: f.libelleValider });
    // Pendant la fenêtre : une partie a pu partir ailleurs.
    if (!oui || lancementImpossible() || partieServeurEnCours()) return 'annule';
    return await lancer(profil, s.cle, false);
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatMinecraft(profil, s.cle);
  }
}

/** « ▶ Reprendre la partie » : Minecraft est déjà ouvert mais Frogtend ne le suit pas — suivi sans rien relancer, sans
 * la fenêtre (la personne est déjà dans le jeu). */
export async function reprendreMinecraft(profil: string, s: Pick<Serveur, 'cle' | 'programme'>): Promise<'parti' | 'annule' | 'refus'> {
  if (!s.programme || gestesJeu[s.cle] || lancementImpossible() || partieServeurEnCours()) return 'annule';
  gestesJeu[s.cle] = true;
  try {
    return await lancer(profil, s.cle, true);
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatMinecraft(profil, s.cle);
  }
}

async function lancer(profil: string, cle: string, reprise: boolean): Promise<'parti' | 'annule' | 'refus'> {
  partieServeur.ouverture = cle;
  try {
    if (reprise) await api.serveurReprendreMinecraft(profil, cle);
    else await api.serveurJouerMinecraft(profil, cle);
    return 'parti';
  } catch (e) {
    // Le profil a changé entre-temps : rien à dire (la liste se relit pour le nouveau profil).
    if (estErreurCoeur(e) && e.sorte === 'perimee') return 'annule';
    toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    return 'refus';
  } finally {
    partieServeur.ouverture = null;
  }
}

// --- SV7 : ranger dans Frogtend (codé mais CACHÉ : le cœur refuse tant que son interrupteur est fermé) ---

/** Les étapes d'après le retrait de l'ancien dossier : fermer Frogtend n'est plus proposé. */
const APRES_RETRAIT = new Set(['retrait_ancien', 'installation', 'remise_affaires', 'verification_finale']);

/** Prend l'opération « ranger » (une seule à la fois) ; faux : déjà prise (dit par un toast). */
function prendreRangement(s: Pick<Serveur, 'cle' | 'jeu_nom' | 'programme'>, nom: string, phase: PhaseHikari): boolean {
  if (installHikari.cle !== null) {
    if (installHikari.phase !== 'preparation') toast(installHikari.operation === 'ranger' ? messageRangementEnCours(installHikari.nom) : messageInstallationEnCours(installHikari.nom), 'neutre');
    return false;
  }
  if (!s.programme || gestesJeu[s.cle]) return false;
  // Une partie (ou un émulateur ouvert seul, la partie d'un serveur) : le cœur refuserait ; c'est dit tout de suite.
  if (lancementImpossible() || partieServeurEnCours()) {
    toast(`⏸ Une partie est en cours : range ${nom} quand elle sera finie.`, 'neutre');
    return false;
  }
  installHikari.cle = s.cle;
  installHikari.nom = nom;
  installHikari.phase = phase;
  installHikari.operation = 'ranger';
  return true;
}

/** Rend l'opération, APRÈS avoir relu l'état (jamais un « ▶ Jouer » qui réapparaît un instant avant la fin). */
async function rendreRangement(profil: string, cle: string, relue: boolean): Promise<void> {
  if (relue) await relireEtatMinecraft(profil, cle);
  installHikari.cle = null;
  installHikari.phase = null;
  installHikari.operation = null;
}

/** Le travail du cœur, sous le toast de progression ; les étapes d'après le retrait passent la phase à `apres_retrait`. */
function avecProgresRangement(nom: string, total: number, travail: (suivi: number) => Promise<BilanRangement>): Promise<BilanRangement> {
  return avecProgres(`📦 ${nom}`, false, travail, { etape: 'telechargement', total }, (p) => {
    if (APRES_RETRAIT.has(p.etape)) installHikari.phase = 'apres_retrait';
  });
}

/** Ce que dit l'interface après un geste de rangement (le cœur a parlé). */
async function direBilan(profil: string, s: Pick<Serveur, 'cle'>, nom: string, b: BilanRangement, relire: () => Promise<unknown> | void): Promise<void> {
  switch (b.issue) {
    case 'range':
      toast(messageRange(nom), 'ok');
      break;
    case 'interrompu':
      await informer(`📦 Ranger ${nom}`, messageInterrompu(nom, b.raison));
      break;
    case 'remis':
      await informer(`↩ ${nom}`, messageRemis(nom));
      break;
    case 'remis_rate': {
      const c = await choisir(`⚠ ${nom}`, [{ valeur: 'ouvrir', libelle: '📂 Ouvrir le dossier de la copie' }, { valeur: 'fermer', libelle: 'Fermer', premier: true }], messageRemisRate(nom, b.abri), { sansAnnuler: true });
      if (c === 'ouvrir') {
        try {
          await api.serveurMinecraftOuvrirAbri(profil, s.cle);
        } catch (e) {
          toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
        }
      }
      break;
    }
    case 'accord_a_redemander':
      await relire();
      toast(messageAccordARedemander('ranger', nom), 'neutre', { jusquaFermeture: true });
      break;
    case 'nouvel_installeur':
      await relire();
      toast(messageNouvelInstalleur(nom, 'ranger'), 'neutre', { jusquaFermeture: true });
      break;
    default:
      toast(messageRangementSimule(nom), 'neutre');
  }
}

/** Une erreur du cœur : le profil changé → rien ; sinon la raison (un toast pendant la fenêtre, une fenêtre après). */
async function direErreur(e: unknown, nom: string): Promise<boolean> {
  if (estErreurCoeur(e) && e.sorte === 'perimee') return false;
  const motif = `⚠ ${avecMajuscule(motifDuRefus(e))}`;
  if (installHikari.phase === 'preparation') toast(motif, 'alerte');
  else await informer(`📦 Ranger ${nom}`, motif);
  return true;
}

/**
 * SV7 : « 📦 Ranger dans Frogtend » — la fenêtre `choisir` (ce qui va se passer, la place, l'installeur, Java), puis le
 * rangement par le cœur sous un toast de progression, avec l'ANCIEN dossier, le NOUVEAU et l'empreinte acceptés (autre
 * chose : « accord à redemander »). « Le laisser où il est (ne plus me le proposer) » : noté pour ce PC, réactivable
 * dans les Réglages. Rend l'issue, `annule` ou `refus`.
 */
export async function rangerMinecraft(
  profil: string,
  s: Pick<Serveur, 'cle' | 'jeu_nom' | 'programme'> & Partial<Pick<Serveur, 'nom'>>,
  relire: () => Promise<unknown> | void = () => {},
): Promise<BilanRangement['issue'] | 'annule' | 'refus'> {
  const nom = nomHikari(s.jeu_nom);
  if (!prendreRangement(s, nom, 'preparation')) return 'annule';
  gestesJeu[s.cle] = true;
  let relue = true;
  try {
    const prep = await api.serveurMinecraftPreparerRangement(profil, s.cle);
    if (prep.refus) {
      await informer(`📦 Ranger ${nom}`, prep.refus);
      return 'annule';
    }
    const f = fenetreRangement(prep);
    // Le focus d'office sur « Le laisser où il est » ; pas de « Annuler » en double (Échap = le laisser).
    const choix = await choisir(f.titre, f.options, f.message, { sansAnnuler: true });
    if (choix === 'ne_plus') {
      await refuserRangement(s.cle, s.nom || nom, true);
      return 'annule';
    }
    if (choix !== 'ranger') return 'annule';
    delete gestesJeu[s.cle];
    installHikari.phase = 'copie';
    const b = await avecProgresRangement(nom, prep.installeur, (suivi) => api.serveurMinecraftRanger(profil, s.cle, prep.ancien, prep.dossier, prep.sha256, suivi));
    await direBilan(profil, s, nom, b, relire);
    return b.issue;
  } catch (e) {
    relue = await direErreur(e, nom);
    return relue ? 'refus' : 'annule';
  } finally {
    delete gestesJeu[s.cle];
    await rendreRangement(profil, s.cle, relue);
  }
}

/** SV7 : « ▶ Finir le rangement » (au bureau) — le cœur reprend à l'étape notée. */
export async function finirRangement(
  profil: string,
  s: Pick<Serveur, 'cle' | 'jeu_nom' | 'programme'>,
  relire: () => Promise<unknown> | void = () => {},
): Promise<BilanRangement['issue'] | 'annule' | 'refus'> {
  const nom = nomHikari(s.jeu_nom);
  const apres = !!rangementMinecraft(s.cle, profil)?.apres_retrait;
  if (!prendreRangement(s, nom, apres ? 'apres_retrait' : 'copie')) return 'annule';
  let relue = true;
  try {
    const b = await avecProgresRangement(nom, 0, (suivi) => api.serveurMinecraftFinirRangement(profil, s.cle, suivi));
    await direBilan(profil, s, nom, b, relire);
    return b.issue;
  } catch (e) {
    relue = await direErreur(e, nom);
    return relue ? 'refus' : 'annule';
  } finally {
    await rendreRangement(profil, s.cle, relue);
  }
}

/** SV7 : « ↩ Remettre comme avant » (au bureau ; le bouton est le « oui » de la personne). */
export async function remettreRangement(
  profil: string,
  s: Pick<Serveur, 'cle' | 'jeu_nom' | 'programme'>,
  relire: () => Promise<unknown> | void = () => {},
): Promise<BilanRangement['issue'] | 'annule' | 'refus'> {
  const nom = nomHikari(s.jeu_nom);
  const apres = !!rangementMinecraft(s.cle, profil)?.apres_retrait;
  if (!prendreRangement(s, nom, apres ? 'apres_retrait' : 'copie')) return 'annule';
  let relue = true;
  try {
    const b = await avecProgresRangement(nom, 0, (suivi) => api.serveurMinecraftRemettre(profil, s.cle, suivi));
    await direBilan(profil, s, nom, b, relire);
    return b.issue;
  } catch (e) {
    relue = await direErreur(e, nom);
    return relue ? 'refus' : 'annule';
  } finally {
    await rendreRangement(profil, s.cle, relue);
  }
}

/** SV7 : « 🗑 Effacer la copie de sécurité » — après une partie réussie, et seulement sur un « oui ». */
export async function effacerAbriMinecraft(profil: string, s: Pick<Serveur, 'cle' | 'jeu_nom'>): Promise<'efface' | 'annule' | 'refus'> {
  const nom = nomHikari(s.jeu_nom);
  const v = rangementMinecraft(s.cle, profil);
  if (!v?.abri_effacable || installHikari.cle !== null || gestesJeu[s.cle]) return 'annule';
  const hors = v.hors_garde ?? 0;
  const c = confirmationEffacerAbri(nom, v.abri_octets, hors);
  gestesJeu[s.cle] = true;
  try {
    if (hors > 0) {
      // Des fichiers ne sont QUE dans la copie : on le dit, et on propose de l'ouvrir d'abord.
      const choix = await choisir(
        c.titre,
        [
          { valeur: 'garder', libelle: 'Garder la copie', premier: true },
          { valeur: 'ouvrir', libelle: '📂 Ouvrir le dossier de la copie' },
          { valeur: 'effacer', libelle: c.libelleValider },
        ],
        c.message,
        { sansAnnuler: true },
      );
      if (choix === 'ouvrir') {
        await api.serveurMinecraftOuvrirAbri(profil, s.cle);
        return 'annule';
      }
      if (choix !== 'effacer') return 'annule';
    } else if (!(await confirmer(c.titre, { message: c.message, libelleValider: c.libelleValider, danger: true }))) return 'annule';
    await api.serveurMinecraftEffacerAbri(profil, s.cle);
    toast('✅ La copie de sécurité est effacée.', 'ok');
    return 'efface';
  } catch (e) {
    if (estErreurCoeur(e) && e.sorte === 'perimee') return 'annule';
    toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    return 'refus';
  } finally {
    delete gestesJeu[s.cle];
    await relireEtatMinecraft(profil, s.cle);
  }
}
