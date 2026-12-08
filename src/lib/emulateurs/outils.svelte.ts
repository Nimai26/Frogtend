// Les outils globaux installés d'office (Seb, 08/12) : au démarrage (file des fenêtres, une fois par session), depuis
// ⚙ Options ▸ 📁 Emplacements, depuis les réglages de Taodbox et depuis la page des triches — toujours la MÊME fenêtre
// d'accord. Un oui : le dossier des outils est réglé (s'il ne l'était pas) et tout s'installe, l'un après l'autre, sans
// autre question ; un seul message suit le lot, un seul compte rendu dit ce qui a raté.

import { isTauri } from '@tauri-apps/api/core';
import { api } from '$lib/api';
import { confirmer, fermerToast, informer, toast, toastProgres } from '$lib/dialogues/fenetres.svelte';
import { etat, reglerPc } from '$lib/etat.svelte';
import { auCanape } from '$lib/taodbox/canape';
import { lancementImpossible } from '$lib/ludotheque/jeu.svelte';
import { debitConnu } from '$lib/ludotheque/telechargements.svelte';
import { pileVide } from '$lib/demarrage';
import { installationEmulateur, installerOutilSilencieux } from './assistant.svelte';
import { aReproposer, dossierOutilsPropose, memoPlusTard, OUTILS_GLOBAUX, raisonDeProposer, texteAccord, texteEchecs, type Echec, type Proposition } from './outils';

/** Un lot d'outils en cours (du oui jusqu'au compte rendu) : la mise à jour de Frogtend l'attend (jamais de redémarrage
 * au milieu), et la fenêtre ne se rouvre pas pendant ce temps. */
export const lotOutils = $state<{ enCours: boolean }>({ enCours: false });

const attendre = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** La version de Frogtend (pour « Plus tard ») ; `''` si elle ne se lit pas. */
async function versionFrogtend(): Promise<string> {
  try {
    const { getVersion } = await import('@tauri-apps/api/app');
    return await getVersion();
  } catch {
    return '';
  }
}

/** Ce qu'il y a à proposer (`servis` : combien d'outils Firehouse sert en ce moment ; 0 = hors ligne, mode simulé,
 * jeton refusé ou rien de déposé). `null` : la liste des installés ne se lit pas. */
export async function lirePropositions(): Promise<{ propositions: Proposition[]; servis: number } | null> {
  const installes = await Promise.resolve()
    .then(() => api.emulateursInstalles())
    .catch(() => null);
  if (!installes) return null;
  const propositions: Proposition[] = [];
  let servis = 0;
  for (const outil of OUTILS_GLOBAUX) {
    const paquet = await Promise.resolve()
      .then(() => api.outilPaquet(outil.id))
      .catch(() => null);
    if (!paquet) continue;
    servis++;
    const installe = installes.find((e) => e.id === outil.id) ?? null;
    const raison = raisonDeProposer(paquet, installe);
    if (raison) propositions.push({ outil, paquet, installe, raison });
  }
  return { propositions, servis };
}

/** Le dossier des outils (réglé d'office) et son refus éventuel par la règle des dossiers (`motif`). */
async function dossierPourLesOutils(): Promise<{ dossier: string; motif: string | null }> {
  const p = etat.pc.dossierOutils || etat.pc.dossierEmulateurs ? null : await api.dossierJeuxPropose().catch(() => null);
  const dossier = dossierOutilsPropose(etat.pc.dossierOutils, etat.pc.dossierEmulateurs, etat.pc.emplacements.defaut, p?.disque, p?.disques);
  if (!dossier) return { dossier, motif: 'Frogtend ne trouve aucun disque où installer les outils : règle un dossier dans ⚙ Options ▸ 📁 Emplacements (à l’écran du PC).' };
  const refus = await api.dossierJeuxRefus(dossier, 'outils').catch(() => null);
  return { dossier, motif: refus ? `${refus} (⚙ Options ▸ 📁 Emplacements)` : null };
}

/** La personne a répondu à la fenêtre ouverte à la demande pendant cette session : celle du démarrage, qui attendait
 * sa place, ne s'ouvre plus. */
let reponduALaDemande = false;

const PLUS_TARD_VIDE = { version: '', empreintes: {} };

/**
 * La fenêtre d'accord, puis le lot. `auDemarrage` : rien n'est dit si rien ne peut être proposé (le dossier refusé, aucun
 * disque), et « Plus tard » est retenu ; à la demande, tout est dit et rien n'est retenu. Rend vrai si TOUT ce qui était
 * proposé s'est installé.
 */
async function proposer(l: Proposition[], version: string, auDemarrage: boolean): Promise<boolean> {
  const neuf = l.some((p) => p.raison === 'manquant');
  let dossier = etat.pc.dossierOutils;
  // Un outil neuf, ou une mise à jour sans dossier des outils réglé (programme disparu, réglage effacé) : le dossier
  // proposé d'office.
  if (neuf || !dossier) {
    const d = await dossierPourLesOutils();
    if (d.motif) {
      if (!auDemarrage) await informer('📁 Pas de dossier pour les outils', d.motif);
      return false;
    }
    dossier = d.dossier;
  }
  const canape = auCanape();
  const t = texteAccord(l, dossier, debitConnu(), canape);
  const oui = await confirmer(t.titre, {
    message: t.message,
    libelleValider: t.libelleValider,
    libelleAnnuler: 'Plus tard',
    // Au canapé, un A appuyé par habitude ne vaut jamais un oui.
    focusAnnuler: canape,
  });
  if (!auDemarrage) reponduALaDemande = true;
  if (!oui) {
    // Retenu seulement au démarrage, et seulement si la version de Frogtend est connue (sinon rien n'est retenu).
    if (auDemarrage && version) await reglerPc('outilsPlusTard', memoPlusTard(l, version));
    return false;
  }
  // Un oui efface un ancien « Plus tard ».
  if (Object.keys(etat.pc.outilsPlusTard?.empreintes ?? {}).length || etat.pc.outilsPlusTard?.version) await reglerPc('outilsPlusTard', PLUS_TARD_VIDE);
  // Réglé APRÈS le oui (dit dans l'accord), jamais avant.
  if (!etat.pc.dossierOutils) await reglerPc('dossierOutils', dossier);
  return installerLot(l, dossier, canape);
}

/** Installe chaque outil accepté, l'un après l'autre, sans aucune question ; un compte rendu unique à la fin. */
export async function installerLot(l: Proposition[], dossier: string, canape = false): Promise<boolean> {
  lotOutils.enCours = true;
  const echecs: Echec[] = [];
  const message = toastProgres(`🧰 Outil 1 sur ${l.length} : ${l[0]?.outil.nom ?? ''}…`);
  try {
    for (const [i, p] of l.entries()) {
      const miseAJour = p.installe !== null;
      // Une autre installation en cours (« Prêt à jouer ») : on attend qu'elle finisse (10 min au plus).
      for (let k = 0; installationEmulateur.id !== null && k < 1200; k++) await attendre(500);
      if (installationEmulateur.id !== null) {
        echecs.push({ nom: p.outil.nom, motif: 'une autre installation est encore en cours' });
        continue;
      }
      const titre = `🧰 Outil ${i + 1} sur ${l.length} : ${p.outil.nom} ${p.paquet.version}`;
      const r = await installerOutilSilencieux(p.outil.id, p.outil.nom, dossier, titre, p.paquet.taille, message, p.paquet.sha256);
      if (!r.ok) echecs.push({ nom: p.outil.nom, motif: r.motif, miseAJour });
    }
  } finally {
    fermerToast(message);
    lotOutils.enCours = false;
  }
  if (echecs.length) {
    await informer(echecs.length === l.length ? '⚠ Les outils ne sont pas installés' : '⚠ Un outil n’est pas installé', texteEchecs(echecs, canape));
    return false;
  }
  toast(l.length === 1 ? `✅ ${l[0].outil.nom} est prêt.` : `✅ ${l.length} outils sont prêts.`);
  return true;
}

let demandeeAuDemarrage = false;

/** Ce qu'il reste à proposer au démarrage (après « Plus tard » : seulement après une nouvelle version de Frogtend,
 * s'il y a du nouveau) ; `null` : rien. */
async function aProposerAuDemarrage(version: string): Promise<Proposition[] | null> {
  const lu = await lirePropositions();
  if (!lu?.propositions.length) return null;
  const l = aReproposer(lu.propositions, etat.pc.outilsPlusTard, version);
  return l.length ? l : null;
}

/** Au démarrage (dans la file des fenêtres, profil ouvert) : une fois par session ; rien en mode simulé, au canapé,
 * pendant une partie ; hors ligne, rien n'est proposé ni noté. Après l'attente de sa place, tout est revérifié : un lot
 * lancé entre-temps, une réponse déjà donnée à la demande, un autre profil, et ce qu'il reste à proposer. */
export async function outilsAuDemarrage(): Promise<void> {
  if (demandeeAuDemarrage || !isTauri() || etat.pc.firehouse.simule || auCanape() || lancementImpossible() || lotOutils.enCours) return;
  demandeeAuDemarrage = true;
  const profil = etat.profilOuvert?.id;
  if (!profil) return;
  const version = await versionFrogtend();
  if (!(await aProposerAuDemarrage(version))) return;
  if (!(await pileVide())) return;
  if (lotOutils.enCours || reponduALaDemande || etat.profilOuvert?.id !== profil || auCanape() || lancementImpossible()) return;
  const l = await aProposerAuDemarrage(version);
  if (!l) return;
  await proposer(l, version, true);
}

/** Le bouton « 🧰 Installer les outils » est en cours (réglages du bureau, de Taodbox) : `aria-disabled`. */
export const boutonOutils = $state<{ occupe: boolean }>({ occupe: false });

/** Le clic sur « 🧰 Installer les outils » : un second clic pendant que le premier travaille ne fait rien (`null`) ;
 * sinon, l'issue de `proposerOutils`. */
export async function installerLesOutils(): Promise<boolean | null> {
  if (boutonOutils.occupe) return null;
  boutonOutils.occupe = true;
  try {
    return await proposerOutils();
  } finally {
    boutonOutils.occupe = false;
  }
}

/** « 🧰 Installer les outils » (réglages du bureau, de Taodbox, page des triches) : la même fenêtre, à la demande ;
 * dit aussi quand tout est à jour ou que Firehouse ne répond pas. Rend vrai si tout ce qui était proposé s'est installé
 * (ou s'il n'y avait rien à faire). */
export async function proposerOutils(): Promise<boolean> {
  if (lotOutils.enCours) {
    toast('⏳ Les outils sont déjà en cours d’installation.', 'neutre');
    return false;
  }
  const lu = await lirePropositions();
  if (!lu || !lu.servis) {
    await informer('🧰 Outils indisponibles', 'Firehouse ne répond pas, ou ne propose aucun outil pour l’instant. Réessaie plus tard (une connexion à Internet est nécessaire).');
    return false;
  }
  if (!lu.propositions.length) {
    await informer('✅ Tes outils sont à jour', 'Tous les outils proposés par Firehouse sont installés, dans leur dernière version.');
    return true;
  }
  return proposer(lu.propositions, await versionFrogtend(), false);
}

