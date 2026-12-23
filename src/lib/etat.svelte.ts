// L'état partagé de l'application : réglages (PC et profil ouvert), catalogue des skins, skin appliqué.

import { isTauri } from '@tauri-apps/api/core';
import { migrerPc, migrerProfil } from './reglages/reunions';
import { oublierToutes } from '$lib/assistant/conversations.svelte';
import { oublierNomsCourts } from '$lib/ludotheque/nomsCourts.svelte';
import { normaliserTous } from '$lib/emulateurs/choix';
import instantane from '../../docs/charte/themes.instantane.json';
import { api, estErreurCoeur, type Profil } from './api';
import { pile, toast } from './dialogues/fenetres.svelte';
import fixtureCommuns from './fixtures/communs.simule.json';
import {
  completer,
  DEFAUTS_PC,
  DEFAUTS_PROFIL,
  ecrire,
  reinitialiser,
  tailleTaodbox,
  type ReglagesPc,
  type ReglagesProfil,
} from './reglages/reglages';
import { oublierAbrisAuto } from '$lib/parties/abriAuto.svelte';
import {
  appliquerSkin,
  catalogueDepuisInstantane,
  SKIN_DE_REPLI,
  type CatalogueSkins,
  type Instantane,
} from './skins/skins';

/** Un magasin clé/valeur sur le disque (Tauri), ou en mémoire hors de Tauri (navigateur, tests). */
interface Magasin {
  lire(): Promise<unknown>;
  ecrire(valeur: unknown): Promise<void>;
}

async function magasin(fichier: string): Promise<Magasin> {
  if (!isTauri()) {
    let memoire: unknown;
    return { lire: async () => memoire, ecrire: async (v) => void (memoire = v) };
  }
  const { load } = await import('@tauri-apps/plugin-store');
  const s = await load(fichier, { autoSave: false, defaults: {} });
  return {
    lire: () => s.get('reglages'),
    async ecrire(v) {
      await s.set('reglages', v);
      await s.save();
    },
  };
}

export const etat = $state<{
  pret: boolean;
  pc: ReglagesPc;
  /** Le profil ouvert, ou `null` : on est alors sur l'écran de choix du profil. */
  profilOuvert: Profil | null;
  profil: ReglagesProfil;
  catalogue: CatalogueSkins | null;
  /** Le skin choisi par la personne dans Firehouse, s'il est connu. */
  skinFirehouse: string | null;
  skinApplique: string | null;
  /** Le skin appliqué a-t-il un fond vidéo à montrer ? */
  fondVideo: string | null;
  /** Lot LU2b-2 : le nombre d'ouvertures et de fermetures de profil depuis le démarrage. Un travail long (« Tout
   * prendre » de Luna) le relève au départ : un aller-retour A → B → A le change, même si le profil ouvert est redevenu A. */
  ouvertures: number;
}>({
  pret: false,
  pc: structuredClone(DEFAUTS_PC),
  profilOuvert: null,
  profil: structuredClone(DEFAUTS_PROFIL),
  catalogue: null,
  skinFirehouse: null,
  skinApplique: null,
  fondVideo: null,
  ouvertures: 0,
});

let magasinPc: Magasin | null = null;
let magasinProfil: Magasin | null = null;

/** L'instantané des skins : une fixture, utilisée seulement tant que Firehouse n'a pas donné les siens. */
const catalogueInstantane = () => catalogueDepuisInstantane(instantane as Instantane, fixtureCommuns.communs);

/** Applique à la page l'apparence du profil : skin, échelle, densité, animations. */
export function appliquerApparence() {
  if (!etat.catalogue) return;
  const a = etat.profil.apparence;
  etat.skinApplique = appliquerSkin(etat.catalogue, a.skin ?? etat.skinFirehouse ?? SKIN_DE_REPLI);
  const skin = etat.catalogue.themes[etat.skinApplique];
  etat.fondVideo = a.fondVideo && skin?.video_api ? etat.skinApplique : null;
  const racine = document.documentElement;
  racine.style.setProperty('--echelle', String(a.echelle));
  racine.dataset.densite = a.densite;
  // Taodbox : `--u` y dépend de la hauteur de l'écran et de cette taille (base.css).
  racine.dataset.tailleTaodbox = tailleTaodbox(a.tailleTaodbox);
  racine.dataset.animations = a.animations;
}

/** Au lancement : réglages du PC et skin de repli (aucun profil n'est encore ouvert). */
export async function demarrer() {
  magasinPc = await magasin('pc.json');
  etat.pc = completer(DEFAUTS_PC, await magasinPc.lire());
  // Avant 0.10, un seul émulateur par système : converti en liste.
  etat.pc.emulateurs = normaliserTous(etat.pc.emulateurs);
  // Premier lancement : on écrit les réglages pour que le cœur les lise.
  await magasinPc.ecrire($state.snapshot(etat.pc));
  etat.catalogue = catalogueInstantane();
  appliquerApparence();
  etat.pret = true;
  // Les vrais skins de Firehouse, sans jeton : dès l'écran « Qui joue ? ».
  await chargerSkinsFirehouse();
}

/** La fenêtre du menu en jeu : réglages du PC et apparence du profil ouvert, en LECTURE seule (elle n'écrit
 * rien : c'est la fenêtre principale qui tient les réglages). */
export async function demarrerMenuJeu() {
  etat.pc = completer(DEFAUTS_PC, await (await magasin('pc.json')).lire());
  etat.catalogue = catalogueInstantane();
  const p = await api.profilActif().catch(() => null);
  if (p) {
    etat.profil = completer(DEFAUTS_PROFIL, await (await magasin(`profils/${p.id}.json`)).lire());
    etat.profilOuvert = p;
  }
  appliquerApparence();
  etat.pret = true;
  await chargerSkinsFirehouse();
}

/** Les skins servis par Firehouse (publics). Hors ligne ou en mode simulé : ceux déjà là. */
export async function chargerSkinsFirehouse() {
  try {
    const catalogue = (await api.skins()) as CatalogueSkins | null;
    if (catalogue?.themes && Object.keys(catalogue.themes).length > 0) {
      etat.catalogue = catalogue;
      appliquerApparence();
    }
  } catch {
    // Firehouse injoignable : l'instantané reste.
  }
}

/**
 * Contrat 1.14 : les réglages faits pour un jeu sous son ANCIEN numéro (fiche réunie chez Firehouse, jeu rattaché)
 * sont copiés sous le nouveau, pour le PC et pour le profil ouvert (jamais effacés). Appelé à l'ouverture d'un profil
 * et après chaque synchronisation.
 */
export async function suivreReunions() {
  const r = await api.reunions().catch(() => [] as [number, number][]);
  if (!r.length) return;
  const pc = migrerPc($state.snapshot(etat.pc), r);
  if (pc) {
    etat.pc = pc;
    await magasinPc?.ecrire($state.snapshot(etat.pc));
  }
  if (etat.profilOuvert) {
    const p = migrerProfil($state.snapshot(etat.profil), r);
    if (p) {
      etat.profil = p;
      await magasinProfil?.ecrire($state.snapshot(etat.profil));
    }
  }
}

/** Après l'ouverture d'un profil : ses réglages, puis les skins de Firehouse et le sien. */
export async function entrerDansProfil(profil: Profil) {
  // Lot S3 : ce que les abris automatiques ont dit pour le profil d'avant n'est plus montré.
  oublierAbrisAuto();
  magasinProfil = await magasin(`profils/${profil.id}.json`);
  etat.profil = completer(DEFAUTS_PROFIL, await magasinProfil.lire());
  etat.ouvertures++;
  etat.profilOuvert = profil;
  appliquerApparence();

  await chargerSkinsFirehouse();
  try {
    const perso = await api.skinPersonnel();
    if (perso?.theme) etat.skinFirehouse = perso.theme;
    if (perso?.remplace) toast('⚠ Ton skin enregistré dans Firehouse n’existe plus : le skin Firehouse est appliqué.');
  } catch {
    // Hors ligne ou mode simulé : on garde les skins déjà là.
  }
  appliquerApparence();
  await suivreReunions();
}

/** Ferme le profil : plus rien de lui n'est affiché ni gardé en mémoire ici. */
export async function sortirDuProfil(): Promise<boolean> {
  try {
    await api.fermerProfil();
  } catch (e) {
    // Refusé par le cœur (un émulateur ouvert seul avec ce profil, ✅ Seb 17/11) : on reste dans le profil, on le dit.
    if (estErreurCoeur(e) && e.sorte === 'refus') {
      toast(`🕹 ${e.motif}`, 'alerte');
      return false;
    }
  }
  oublierToutes();
  oublierNomsCourts();
  oublierAbrisAuto();
  // Lot S3 : aucun message du profil qui part (un abri, un titre de jeu) ne reste à l'écran.
  pile.toasts = [];
  etat.ouvertures++;
  etat.profilOuvert = null;
  etat.skinFirehouse = null;
  magasinProfil = null;
  etat.profil = structuredClone(DEFAUTS_PROFIL);
  appliquerApparence();
  return true;
}

/** Remplace TOUS les réglages du profil (restauration d'une sauvegarde), complétés par les défauts. */
export async function remplacerReglagesProfil(lus: unknown) {
  etat.profil = completer(DEFAUTS_PROFIL, lus);
  appliquerApparence();
  await magasinProfil?.ecrire($state.snapshot(etat.profil));
}

/** Change un réglage du profil (`'apparence.skin'`…) et l'enregistre. */
export async function reglerProfil(chemin: string, valeur: unknown) {
  etat.profil = ecrire($state.snapshot(etat.profil), chemin, valeur);
  appliquerApparence();
  await magasinProfil?.ecrire($state.snapshot(etat.profil));
}

/** Change un réglage du PC et l'enregistre. */
export async function reglerPc(chemin: string, valeur: unknown) {
  etat.pc = ecrire($state.snapshot(etat.pc), chemin, valeur);
  await magasinPc?.ecrire($state.snapshot(etat.pc));
}

/** Remet un réglage (ou toute une portée) à sa valeur d'origine. */
export async function reinitialiserProfil(chemin?: string) {
  etat.profil = reinitialiser($state.snapshot(etat.profil), DEFAUTS_PROFIL, chemin);
  appliquerApparence();
  await magasinProfil?.ecrire($state.snapshot(etat.profil));
}

export async function reinitialiserPc(chemin?: string) {
  etat.pc = reinitialiser($state.snapshot(etat.pc), DEFAUTS_PC, chemin);
  await magasinPc?.ecrire($state.snapshot(etat.pc));
}
