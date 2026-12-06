// Le suivi d'une installation faite par Epic Games ou Steam (Seb, 05/12) : après « ⬇ Installer », le lanceur
// installe ; Frogtend montre la progression (panneau, grille, Taodbox), puis le jeu passe en « ▶ Jouer » tout seul.
// UNE seule source d'état côté interface : ce module, nourri par l'événement `installations-boutiques` du cœur (un fil
// qui relit toutes les 5 s, en lecture seule). Rien ici n'est dans la page TÉLÉCHARGEMENTS (file Firehouse seulement).
import { listen } from '@tauri-apps/api/event';
import { isTauri } from '@tauri-apps/api/core';
import { api, taille, type EtatInstallationsBoutiques, type InstallationBoutique } from '$lib/api';
import { toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { partie } from '$lib/ludotheque/jeu.svelte';
import { rechargerListe, rechargerPlateformes } from '$lib/ludotheque/ludotheque.svelte';
import { rechargerJeuxDuPc } from '$lib/ludotheque/telechargements.svelte';

/** Ce qu'une carte montre : une installation suivie, ou (`finie`) une installation terminée dont la relecture des
 * boutiques n'a pas encore rendu la carte jouable (« ✅ Installé, mise à jour… », sans bouton d'installation). */
export type SuiviCarte = InstallationBoutique & { finie?: boolean };

/** Les installations suivies montrées (clé « epic:<AppName> », « steam:<appid> ») ; `finissant` : celles qui viennent
 * de finir, jusqu'à la fin de la relecture ; `finies` : compteur des installations terminées (Taodbox relit alors ses
 * cartes). */
export const installBoutiques = $state<{ liste: Record<string, InstallationBoutique>; finissant: Record<string, string>; finies: number }>({
  liste: {},
  finissant: {},
  finies: 0,
});

/** Les boutiques dont l'installation se suit. */
export type BoutiqueSuivie = 'epic' | 'steam';

/** La clé de suivi d'une carte (la clé perd son préfixe « epic_ » / « steam_ ») ; `null` : boutique non suivie. Pur. */
export function cleSuivi(boutique: string | null | undefined, cle: string | null | undefined): string | null {
  if ((boutique !== 'epic' && boutique !== 'steam') || !cle) return null;
  const k = cle.startsWith(`${boutique}_`) ? cle.slice(boutique.length + 1) : cle;
  return k ? `${boutique}:${k}` : null;
}

/** La boutique suivie d'une carte de la ludothèque PAS installée (Steam : `source` steam ; Epic : carte Epic lue sur ce
 * PC), avec sa clé ; `null` sinon. Pur. */
export function boutiqueSuivieDe(j: { source?: string | null; boutique?: string | null; cle_boutique?: string | null; installe?: boolean | null }): { boutique: BoutiqueSuivie; cle: string } | null {
  if (j.installe || !j.cle_boutique) return null;
  if (j.source === 'steam') return { boutique: 'steam', cle: j.cle_boutique };
  if (j.source === 'epic' && j.boutique === 'epic') return { boutique: 'epic', cle: j.cle_boutique };
  return null;
}

/** Ce que montre la clé `k` : l'installation suivie, ou une installation finie en attente de relecture. */
function suiviDeCle(k: string | null): SuiviCarte | null {
  if (!k) return null;
  const titre = installBoutiques.finissant[k];
  if (titre !== undefined) {
    const [boutique, cle] = k.split(':') as [BoutiqueSuivie, string];
    return { boutique, cle, titre, fait: 0, total: 0, pourcent: 100, estimation: false, arret: false, sans_pourcentage: false, attente: false, finie: true };
  }
  return installBoutiques.liste[k] ?? null;
}

/** L'installation suivie d'une carte de la ludothèque (panneau, grille) ; `null` : rien en cours. */
export function installationDe(j: { source?: string | null; boutique?: string | null; cle_boutique?: string | null; installe?: boolean | null }): SuiviCarte | null {
  const b = boutiqueSuivieDe(j);
  return suiviDeCle(b && cleSuivi(b.boutique, b.cle));
}

/** L'installation suivie d'une carte « à installer » de Taodbox (`boutique`, clé « epic_… » / « steam_… »). */
export function installationCarte(c: { boutique: string; cle: string }): SuiviCarte | null {
  return suiviDeCle(cleSuivi(c.boutique, c.cle));
}

/** Le nom du lanceur (« Epic Games », « Steam »). */
export function nomLanceur(b: string): string {
  return b === 'epic' ? 'Epic Games' : 'Steam';
}

/** Ce que l'interface dit d'une installation (pur, testé) : la ligne d'état, le détail en `.muted` (vide : rien), et
 * s'il y a une barre d'avancement à montrer. */
export function libellesInstallation(i: SuiviCarte): { etat: string; detail: string; barre: boolean } {
  if (i.finie) return { etat: '✅ Installé, mise à jour…', detail: '', barre: false };
  if (i.attente) return { etat: `⏳ ${nomLanceur(i.boutique)} s’ouvre : valide l’installation dans sa fenêtre`, detail: '', barre: false };
  if (i.arret) return { etat: '⏸ L’installation ne bouge plus depuis une minute', detail: `Elle est peut-être en pause dans ${nomLanceur(i.boutique)}.`, barre: !i.sans_pourcentage };
  const qui = i.boutique === 'epic' ? 'Epic' : 'Steam';
  // Steam travaille (ses fichiers bougent) mais son total est introuvable : jamais un pourcentage inventé (06/12).
  if (i.sans_pourcentage) return { etat: `⬇ ${qui} télécharge le jeu…`, detail: i.total > 0 ? `${taille(i.total)} à télécharger` : '', barre: false };
  const quantite = i.total > 0 ? `${taille(i.fait)} sur ${taille(i.total)}` : taille(i.fait);
  return i.estimation
    ? { etat: `⬇ ${qui} installe le jeu : environ ${i.pourcent} %`, detail: `${quantite} (estimation)`, barre: true }
    : { etat: `⬇ ${qui} installe le jeu : ${i.pourcent} %`, detail: quantite, barre: true };
}

/** La pastille d'une carte (Taodbox, grille) pendant l'installation (pur). */
export function pastilleInstallation(i: SuiviCarte): string {
  if (i.finie) return '✅ Installé';
  if (i.attente) return '⏳ À valider';
  if (i.arret) return '⏸ En pause ?';
  return i.sans_pourcentage ? '⬇ Téléchargement…' : `⬇ ${i.estimation ? '~' : ''}${i.pourcent} %`;
}

/** Au canapé, A sur une carte en cours d'installation : le lanceur revient au premier plan (pur). */
export function messageVoirCanape(b: string): string {
  return `${nomLanceur(b)} s’ouvre sur son installation (il peut demander la souris ; ⊞/Guide pour revenir à Frogtend).`;
}

/** Le toast d'une installation finie (ton de telechargements.svelte.ts). */
export function messageFin(titre: string): string {
  return `✅ « ${titre || 'Le jeu'} » est installé : ▶ Jouer.`;
}

/** Applique un état reçu du cœur (testé) : les installations montrées, et les finies gardées dans `finissant` jusqu'à
 * la fin de la relecture (jamais un retour à « ⬇ Installer » entre-temps) ; rend les clés des finies. */
export function appliquer(e: EtatInstallationsBoutiques): string[] {
  const liste: Record<string, InstallationBoutique> = {};
  for (const i of e.en_cours) {
    const k = cleSuivi(i.boutique, i.cle);
    if (k) liste[k] = i;
  }
  const finies: string[] = [];
  for (const f of e.finies) {
    const k = cleSuivi(f.boutique, f.cle);
    if (!k) continue;
    installBoutiques.finissant[k] = f.titre;
    finies.push(k);
  }
  installBoutiques.liste = liste;
  return finies;
}

/** Après « ⬇ Installer » (Epic, Steam) : le cœur suit ce que le lanceur va faire. La carte passe AUSSITÔT « en
 * attente » (un 2e clic ramène le lanceur, jamais une 2e installation). Jamais bloquant ni bruyant. */
export async function suivreInstallation(boutique: string, cle: string, titre: string): Promise<void> {
  const k = cleSuivi(boutique, cle);
  if (!k) return;
  if (!installBoutiques.liste[k]) {
    installBoutiques.liste[k] = { boutique: boutique as BoutiqueSuivie, cle: k.slice(boutique.length + 1), titre, fait: 0, total: 0, pourcent: 0, estimation: boutique === 'epic', arret: false, sans_pourcentage: false, attente: true };
  }
  try {
    await api.installationsBoutiquesSuivre(boutique, cle, titre);
  } catch {
    // Le suivi n'a pas pu commencer : l'installation, elle, est partie ; la carte deviendra jouable à la relecture.
  }
}

/** « Voir dans Epic Games / Steam » : ramène le lanceur, sans JAMAIS relancer l'installation. */
export async function voirDansLeLanceur(i: Pick<InstallationBoutique, 'boutique' | 'cle'>): Promise<void> {
  try {
    await api.boutiqueOuvrir(i.boutique, i.cle, 'voir');
  } catch (e) {
    toast(motifDuRefus(e), 'erreur');
  }
}

/** Une installation finie : les boutiques de ce PC sont relues — TOUJOURS, même si leur relecture automatique est
 * coupée (c'est une fin réelle) — puis les jeux du PC, la grille et la barre des systèmes ; Taodbox relit ensuite ses
 * cartes (`finies`). Rend faux si le profil a changé entre-temps. */
async function relireApresInstallation(profil: string): Promise<boolean> {
  try {
    await api.boutiquesRelirePc(etat.profil.boutiquesPc.possedes === 'oui');
  } catch {
    // Lecture impossible : la carte reste « ⬇ Installer » jusqu'à la prochaine relecture des boutiques.
  }
  if (profil !== etat.profilOuvert?.id) return false;
  await rechargerJeuxDuPc().catch(() => {});
  await rechargerListe().catch(() => {});
  await rechargerPlateformes().catch(() => {});
  installBoutiques.finies++;
  return true;
}

async function surEtat(e: { payload: EtatInstallationsBoutiques }) {
  const finies = appliquer(e.payload);
  if (!finies.length) return;
  const profil = etat.profilOuvert?.id;
  const titres = finies.map((k) => installBoutiques.finissant[k] ?? '');
  const memeProfil = !!profil && (await relireApresInstallation(profil));
  for (const k of finies) delete installBoutiques.finissant[k];
  // Jamais de toast par-dessus une partie (comme `boutiquesAuDemarrage`) : la carte, elle, est déjà jouable.
  if (memeProfil && partie.enJeu === null) for (const t of titres) toast(messageFin(t));
}

let ecoute: (() => void) | null = null;
let generation = 0;
let enJeu = false;
let actifEnvoye: boolean | null = null;

/** Fenêtre visible et aucune partie : le suivi relit ; sinon il se tait (relecture immédiate au retour). */
function envoyerActivite() {
  const actif = !enJeu && !(typeof document !== 'undefined' && document.hidden);
  if (actif === actifEnvoye) return;
  actifEnvoye = actif;
  void api.installationsBoutiquesActif(actif).catch(() => {});
}

function surVisibilite() {
  envoyerActivite();
}

/** Une partie commence ou finit (layout) : pendant une partie, rien n'est relu. */
export function reglerPartieInstallations(partieEnCours: boolean) {
  enJeu = partieEnCours;
  envoyerActivite();
}

/** À l'ouverture d'un profil : écoute l'événement (une fois), puis cherche les installations déjà en cours. */
export async function demarrerSuiviInstallations(): Promise<void> {
  if (!isTauri() || ecoute) return;
  const g = ++generation;
  const arret = await listen<EtatInstallationsBoutiques>('installations-boutiques', (e) => {
    if (g === generation) void surEtat(e);
  });
  if (g !== generation) {
    arret();
    return;
  }
  ecoute = arret;
  if (typeof document !== 'undefined') document.addEventListener('visibilitychange', surVisibilite);
  actifEnvoye = null;
  envoyerActivite();
  const l = await api.installationsBoutiquesEtat().catch(() => [] as InstallationBoutique[]);
  if (g !== generation) return;
  appliquer({ en_cours: l, finies: [] });
  // Un changement de profil pendant la recherche : le cœur ignore ces candidates (génération lue avant ses lectures),
  // et un état envoyé pour l'ancien profil n'est plus appliqué (`g === generation` dans l'écoute).
  await api.installationsBoutiquesChercher().catch(() => {});
}

/** Changement ou fermeture de profil : plus rien n'est suivi ni montré. */
export function arreterSuiviInstallations() {
  generation++;
  ecoute?.();
  ecoute = null;
  if (typeof document !== 'undefined') document.removeEventListener('visibilitychange', surVisibilite);
  installBoutiques.liste = {};
  installBoutiques.finissant = {};
  if (isTauri()) void api.installationsBoutiquesOublier().catch(() => {});
}
