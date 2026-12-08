// Les outils GLOBAUX (Cheat Engine…) installés d'office (Seb, 08/12) : proposés au démarrage de Frogtend dans UNE seule
// fenêtre d'accord (ce qu'ils font, version, taille, dossier, durée) ; un oui = tout s'installe sans autre question.
// Ici : les décisions, sans effet de bord (testées) ; l'enchaînement est dans `outils.svelte.ts`.

import { environDuree, taille, type EmulateurInstalle, type PaquetOutil } from '$lib/api';
import { dossierParDefaut } from './pret';
import { plusRecente } from './versions';

/** Un outil installé pour tout le PC, dans le dossier des outils. */
export interface OutilGlobal {
  /** L'identifiant de Firehouse (`/emulateurs/{id}/paquet`) et du registre des émulateurs. */
  id: string;
  nom: string;
  /** À quoi il sert, en mots simples (après « : »). */
  usage: string;
}

/** LA liste des outils globaux (une seule source : réglages, démarrage, canapé, triches). */
export const OUTILS_GLOBAUX: readonly OutilGlobal[] = [
  { id: 'cheatengine', nom: 'Cheat Engine', usage: 'pour modifier des valeurs dans les jeux PC (vies, argent, munitions…)' },
];

/** Un outil global (installé dans le dossier des outils, pas avec les émulateurs) ? */
export function estOutilGlobal(id: string): boolean {
  return OUTILS_GLOBAUX.some((o) => o.id === id);
}

/** Pourquoi le proposer : il manque, une version plus récente, le même paquet republié corrigé (empreinte servie
 * différente de celle notée), ou installé avant que Frogtend note les empreintes (proposé une fois). */
export type Raison = 'manquant' | 'nouvelle' | 'corrige' | 'sans-empreinte' | 'inacheve';

export interface Proposition {
  outil: OutilGlobal;
  paquet: PaquetOutil;
  installe: EmulateurInstalle | null;
  raison: Raison;
}

/** Que proposer pour cet outil ? `null` : rien (pas de paquet servi, taille inconnue, déjà à jour, ou installé à la
 * main — Frogtend ne remplace jamais ce qu'il n'a pas installé). */
export function raisonDeProposer(paquet: PaquetOutil | null | undefined, installe: EmulateurInstalle | null | undefined): Raison | null {
  if (!paquet || !paquet.version || !(paquet.taille > 0)) return null;
  if (!installe) return 'manquant';
  if (!installe.par_frogtend) return null;
  // Une recopie interrompue : refaite, quelle que soit la version.
  if (paquet.inacheve) return 'inacheve';
  if (installe.version && plusRecente(paquet.version, installe.version)) return 'nouvelle';
  // Jamais un retour à une version plus ANCIENNE que celle installée (revue du 08/12).
  if (installe.version && plusRecente(installe.version, paquet.version)) return null;
  if (!paquet.sha256) return null;
  if (!installe.sha256) return 'sans-empreinte';
  return installe.sha256.toLowerCase() !== paquet.sha256.toLowerCase() ? 'corrige' : null;
}

/** Ce qui a été proposé quand la personne a répondu « Plus tard » (retenu par PC). */
export interface PlusTard {
  version: string;
  empreintes: Record<string, string>;
}

/** L'empreinte d'une proposition, pour reconnaître « du nouveau » (le sha256 servi, sinon la version). */
function empreinte(p: Proposition): string {
  return (p.paquet.sha256 ?? p.paquet.version).toLowerCase();
}

/** Ce que « Plus tard » retient : la version de Frogtend et l'empreinte de chaque outil proposé. */
export function memoPlusTard(l: Proposition[], versionFrogtend: string): PlusTard {
  return { version: versionFrogtend, empreintes: Object.fromEntries(l.map((p) => [p.outil.id, empreinte(p)])) };
}

/** Au démarrage, après un « Plus tard » : rien tant que Frogtend n'a pas changé de version ; ensuite, tout ce qui est à
 * proposer, s'il y a du NOUVEAU — un outil toujours manquant (PLAN : « après une mise à jour si un outil manque »), ou
 * un paquet différent de celui proposé alors. Sans « Plus tard » retenu : tout. */
export function aReproposer(l: Proposition[], memo: PlusTard | null | undefined, versionFrogtend: string): Proposition[] {
  if (!l.length) return [];
  // Une installation inachevée se repropose toujours, même après « Plus tard ».
  if (l.some((p) => p.raison === 'inacheve')) return l;
  if (!memo || !Object.keys(memo.empreintes ?? {}).length) return l;
  if (memo.version === versionFrogtend) return [];
  const nouveau = l.some((p) => p.raison === 'manquant' || memo.empreintes[p.outil.id] !== empreinte(p));
  return nouveau ? l : [];
}

/** Le dossier des outils, réglé d'office sans question : celui réglé ; sinon `Outils` à côté du dossier des
 * émulateurs ; sinon `<disque des jeux ou proposé>\Frogtend\Outils`. `''` : aucun disque connu. */
export function dossierOutilsPropose(
  regle: string | null | undefined,
  dossierEmulateurs: string | null | undefined,
  emplacementsJeux: string[],
  disque?: string | null,
  disques?: string[],
): string {
  if (regle?.trim()) return regle.trim();
  const emus = dossierEmulateurs?.trim().replace(/[\\/]+$/, '');
  if (emus) return `${emus.replace(/[\\/][^\\/]*$/, '')}\\Outils`;
  const d = dossierParDefaut(emplacementsJeux, disque, disques);
  return d ? d.replace(/\\Emulateurs$/, '\\Outils') : '';
}

/** Une ligne de la fenêtre, lisible par un novice (jamais « paquet », « sha256 » ni « outil global »). */
export function ligneProposition(p: Proposition): string {
  const quoi = `${p.outil.nom} ${p.paquet.version}`;
  const poids = taille(p.paquet.taille);
  switch (p.raison) {
    case 'manquant':
      return `• ${quoi} : ${p.outil.usage} (${poids})`;
    case 'nouvelle':
      return `• ${quoi} : nouvelle version, tu as la ${p.installe?.version ?? 'précédente'} (${poids})`;
    case 'corrige':
      return `• ${quoi} : version corrigée${p.paquet.par_firehouse ? ' par Firehouse' : ''} (${poids})`;
    case 'sans-empreinte':
      return `• ${quoi} : la version vérifiée${p.paquet.par_firehouse ? ' par Firehouse' : ''} remplace la tienne (${poids})`;
    case 'inacheve':
      return `• ${quoi} : son installation n’est pas finie, elle est refaite (${poids})`;
  }
}

/** Où retrouver le bouton « 🧰 Installer les outils » : à l'écran du PC, ou au canapé (pas d'Options en Taodbox). */
function cheminDuBouton(canape: boolean): string {
  return canape ? '« 🧰 Installer les outils », dans les réglages d’un jeu PC dans Taodbox' : '⚙ Options ▸ 📁 Emplacements ▸ « 🧰 Installer les outils »';
}

/** Le total à télécharger (octets). */
export function totalOctets(l: Proposition[]): number {
  return l.reduce((s, p) => s + p.paquet.taille, 0);
}

/** La fenêtre d'accord : titre, texte, bouton. `debit` : octets/s mesurés sur ce PC (sinon aucune durée inventée) ;
 * `canape` : ouverte au canapé (les chemins disent où retrouver le bouton en Taodbox). */
export function texteAccord(
  l: Proposition[],
  dossier: string,
  debit: number | null | undefined,
  canape = false,
): { titre: string; message: string; libelleValider: string } {
  const total = totalOctets(l);
  const neuf = l.some((p) => p.raison === 'manquant');
  const misesAJour = l.some((p) => p.raison !== 'manquant');
  const parFirehouse = l.every((p) => p.paquet.par_firehouse);
  const duree = debit && debit > 0 ? `⏱ Durée estimée : ${environDuree(total / debit)}.` : '⏱ Durée : selon ta connexion (rien n’est mesuré encore sur ce PC).';
  const modifiable = canape ? 'modifiable à l’écran du PC, dans ⚙ Options ▸ 📁 Emplacements' : 'modifiable dans ⚙ Options ▸ 📁 Emplacements';
  const message = [
    ...l.map(ligneProposition),
    '',
    ...(neuf ? [`📁 Dossier : ${dossier} (${modifiable}).`] : []),
    ...(misesAJour ? ['📁 Un outil déjà installé reste dans son dossier ; tes réglages sont gardés.'] : []),
    duree,
    parFirehouse ? '🛡 Fourni par Firehouse et vérifié avant d’être installé.' : '🛡 Téléchargé depuis sa source officielle et vérifié avant d’être installé.',
    '',
    'Un oui suffit : tout s’installe sans autre question.',
    `Plus tard : ${cheminDuBouton(canape)}.`,
  ].join('\n');
  return {
    titre: '🧰 Des outils utiles pour tes jeux',
    message,
    libelleValider: neuf ? `⬇ Tout installer (${taille(total)})` : `⬆ Tout mettre à jour (${taille(total)})`,
  };
}

/** Un outil qui n'a pas pu s'installer ; `miseAJour` : il était déjà installé (sa recopie a pu commencer). */
export interface Echec {
  nom: string;
  motif: string;
  miseAJour?: boolean;
}

/** Le compte rendu d'un lot où des outils n'ont pas pu s'installer : chacun, en mots simples, et quoi faire. */
export function texteEchecs(echecs: Echec[], canape = false): string {
  const lignes = echecs.map(({ nom, motif, miseAJour }) => {
    if (/est ouvert/i.test(motif)) return `• ${nom} est ouvert : ferme-le, puis réessaie (il n’a pas été touché).`;
    const ligne = `• ${nom} : ${motif.replace(/\.\s*$/, '')}.`;
    // Une mise à jour interrompue a pu laisser l'ancienne et la nouvelle version mêlées : dit, et reproposé.
    return miseAJour ? `${ligne} S’il avait commencé à être remplacé, ${nom} peut être incomplet : Frogtend le saura, ne le lancera pas, et te reproposera de le réinstaller.` : ligne;
  });
  return [...lignes, '', `Pour réessayer : ${cheminDuBouton(canape)}.`].join('\n');
}
