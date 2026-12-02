// 🕹 SV5 : jouer au Minecraft d'un serveur avec l'installation Hikari DÉJÀ présente sur ce PC (Prism Launcher posé par
// Hikari-Setup.exe), lancée EN PLACE par le cœur. L'état (absent, inconnu, installation, abîmé, prêt, déjà ouvert,
// Prism seul) est lu EN DIRECT par le cœur, gardé ici par clé de
// serveur et par profil, relu par la carte (relevé de la liste, retour sur la fenêtre, fin de partie). Le dossier de
// l'installation ne quitte jamais le cœur : l'interface ne passe que la clé du serveur.
//
// SV6 : « ⬇ Installer Minecraft Hikari » quand le cœur a PROUVÉ l'absence — la fenêtre d'accord (taille, dossier choisi
// par le cœur), puis l'installation par le cœur avec un toast de progression ; l'installation en cours vit dans ce
// module (`installHikari`) : elle survit au changement d'onglet, une seule à la fois.
import { api, estErreurCoeur } from '$lib/api';
import { confirmer, informer, rejoindre, toast } from '$lib/dialogues/fenetres.svelte';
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
  fenetreMinecraft,
  MESSAGE_INSTALLATION_LONGUE,
  messageInstallationEnCours,
  messageInstallationSimulee,
  messageInstalle,
  messageNouvelInstalleur,
  messagePartieEnCours,
  nomHikari,
  type EtatMinecraft,
  type Serveur,
} from './serveurs';

/** L'état de Minecraft Hikari sur ce PC, par clé de serveur (et le profil qui l'a lu). SV6 : `nouvelle` — un
 * installeur plus récent que celui de l'installation notée. */
export const etatsMinecraft = $state<Record<string, { profil: string; etat: EtatMinecraft; nouvelle?: boolean }>>({});

/** SV6 : l'installation en cours (une seule à la fois ; elle survit à la carte et au changement d'onglet). `phase` :
 * `preparation` (fenêtre d'accord), `telechargement`, `installation` (l'installeur travaille). `finies` : compteur des
 * installations réussies. */
export const installHikari = $state<{ cle: string | null; nom: string; phase: 'preparation' | 'telechargement' | 'installation' | null; finies: number }>({
  cle: null,
  nom: '',
  phase: null,
  finies: 0,
});

/** SV6 : ce serveur est-il en train d'installer son jeu (hors fenêtre d'accord) ? */
export function enInstallationHikari(cle: string): boolean {
  return installHikari.cle === cle && installHikari.phase !== null && installHikari.phase !== 'preparation';
}

/** SV6 : avant de quitter Frogtend pendant une installation de Minecraft Hikari (`null` : rien à dire). */
export function avertissementSortieHikari(): string | null {
  return installHikari.cle === null ? null : avertissementSortieMinecraft(installHikari.nom, installHikari.phase);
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
    const avant = etatsMinecraft[cle];
    etatsMinecraft[cle] = { profil, etat, nouvelle: avant?.profil === profil ? avant.nouvelle : false };
    // SV6 : installé → un installeur plus récent que celui noté ? (une information, jamais une action).
    if (etat === 'pret' || etat === 'deja_ouvert' || etat === 'prism_seul') {
      try {
        const i = await api.serveurMinecraftInstallation(profil, cle);
        if (numeros[cle] === n && etatsMinecraft[cle]?.profil === profil) etatsMinecraft[cle].nouvelle = i.nouvelle_version;
      } catch {
        // Rien à dire : l'information reste celle d'avant.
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
): Promise<'installe' | 'en_attente' | 'nouvel_installeur' | 'simule' | 'annule' | 'refus'> {
  const nom = nomHikari(s.jeu_nom);
  if (installHikari.cle !== null) {
    // Une seule installation à la fois (double appui, bureau et canapé).
    if (installHikari.phase !== 'preparation') toast(messageInstallationEnCours(installHikari.nom), 'neutre');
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
    else if (b.issue === 'nouvel_installeur') {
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
  gestesJeu[s.cle] = true;
  try {
    // Rien à copier ni à taper : Minecraft rejoint le serveur tout seul (l'adresse reste sur la carte).
    const oui = await rejoindre(f.titre, { message: f.message, etapes: f.etapes, libelleValider: f.libelleValider });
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
